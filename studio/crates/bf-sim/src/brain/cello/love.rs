//! LOVE AT FIRST SHOT, the Cello's level 2 special: it pushes a heart on to the point of its arrow and lets go from the
//! hip. The enemy falls in love with a corner post, which opens its eyes. It skips over, and the post slaps it away; it
//! takes a longer run, and bounces off; it takes the longest run of all, and the post leans out of the way. Over the
//! corner it goes, out of the ring. It climbs back in, and its heart cracks and drops on its head.
//!
//! An enemy that cannot be held when the arrow arrives does not fall in love: the post does, and kisses whoever is
//! nearer.
//!
//! Events: `cea_start` (when, the post: 0 top, 1 right, 2 bottom, 3 left, the spot at its foot x, y, the way into the
//! ring x, y, when the arrow arrives); `cea_heart` (x, y: the enemy is in love); `cea_hit` (0 the slap, 1 the bounce, x,
//! y); `cea_lean` (when it leans out of the way, when it stands again); `cea_out` (when the enemy flies over the corner,
//! when it is back in, the way out x, y); `cea_plonk` (x, y); `cea_kiss` (on whom: 0 the enemy, 1 the Cello, 2 nobody,
//! when, x, y); `cea_end`. Hits: `slap`, `bonk`, `heart`, `kiss`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{Foe, carry_me, clamp, fv, iv, lerp, over, release, set_down, smooth, take_whole};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beats of the bar it starts on.
pub const STARTS: [i64; 2] = [0, 2];
/// Beats from the start: the arrow arrives, the slap, the bounce, the enemy is at the corner a third time, it starts to
/// climb back, the heart is on its head, it is over.
pub const HEART: f64 = 0.5;
pub const SLAP: f64 = 2.0;
pub const BONK: f64 = 4.0;
pub const OVER: f64 = 5.75;
pub const CLIMB: f64 = 7.0;
pub const PLONK: f64 = 8.0;
const END: f64 = 8.5;
/// The kiss, when the post is the one in love, and the end of that.
pub const KISS: f64 = 3.0;
const KISSED: f64 = 4.5;
/// How far the post reaches with its lips.
const LIPS: f64 = 3.2;

const DMG_SLAP: f64 = 3.0;
const DMG_BONK: f64 = 3.5;
const DMG_HEART: f64 = 6.0;
const DMG_KISS: f64 = 5.0;

/// The four posts: the top one, the right one, the bottom one, the left one (ring frame).
pub const POSTS: [V2; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

/// One under way.
#[derive(Clone, Debug)]
pub struct Love {
    t0: f64,
    post: usize,
    /// The way from the post into the ring.
    m: V2,
    /// Where the enemy was when it fell in love, and where the Cello was.
    from: V2,
    me: V2,
    in_love: Option<bool>,
    /// Whom the post kisses after a miss: 0 the enemy, 1 the Cello, 2 nobody.
    kissed: i64,
    done: usize,
}

impl Love {
    /// The foot of the post, as near as a ball gets.
    fn foot(&self, lim: f64) -> V2 {
        geom::scale(POSTS[self.post], 0.98 * lim)
    }
}

/// Starts it: the post is the nearest one; the top one counts as nearer than it is, as the camera sees all of it and of the
/// enemy's flight there.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = super::on_beat(f, k);
    let foe = f.balls[1 - k].p;
    let lim = f.rules.a - radius(f, 1 - k);
    let mut post = 0;
    let mut least = f64::MAX;
    for (i, c) in POSTS.iter().enumerate() {
        let far = geom::norm(geom::sub(geom::scale(*c, lim), foe)) + [0.0, 3.2, 3.4, 3.2][i];
        if far < least {
            (least, post) = (far, i);
        }
    }
    let m = geom::scale(POSTS[post], -std::f64::consts::FRAC_1_SQRT_2);
    let love = Love {
        t0,
        post,
        m,
        from: foe,
        me: f.balls[k].p,
        in_love: None,
        kissed: 2,
        done: 0,
    };
    let foot = love.foot(lim);
    let beat = f.rules.beat;
    f.brain.cello[k].love = Some(love);
    f.ev(
        "cea_start",
        k as i64,
        vec![
            fv(t0),
            iv(post as i64),
            fv(foot[0]),
            fv(foot[1]),
            fv(m[0]),
            fv(m[1]),
            fv(t0 + HEART * beat),
        ],
    );
}

/// How far from the post's foot the enemy is `s` beats after the start, and how high.
fn along(s: f64, first: f64) -> (f64, f64) {
    let hop = |h: f64| h * dmath::sin(PI * 2.0 * s).abs();
    if s < SLAP {
        // skipping over, a skip every half beat
        let u = clamp((s - HEART) / (SLAP - HEART), 0.0, 1.0);
        (first * (1.0 - u * u * (1.5 - 0.5 * u)), hop(0.45))
    } else if s < SLAP + 0.5 {
        let u = (s - SLAP) / 0.5;
        (1.2 * (1.0 - (1.0 - u) * (1.0 - u)), 0.35 * dmath::sin(PI * u))
    } else if s < 3.0 {
        (1.2 + 0.9 * smooth((s - SLAP - 0.5) / 0.5), hop(0.2))
    } else if s < BONK {
        let u = s - 3.0;
        (2.1 * (1.0 - u * u), hop(0.35))
    } else if s < BONK + 0.4 {
        let u = (s - BONK) / 0.4;
        (1.5 * (1.0 - (1.0 - u) * (1.0 - u)), 0.6 * dmath::sin(PI * u))
    } else if s < 5.0 {
        (1.5 + 1.3 * smooth((s - BONK - 0.4) / 0.6), hop(0.2))
    } else if s < OVER {
        let u = (s - 5.0) / (OVER - 5.0);
        (2.8 * (1.0 - u * u), hop(0.25))
    } else if s < CLIMB {
        (0.0, 0.0)
    } else if s < PLONK - 0.25 {
        let u = (s - CLIMB) / (PLONK - 0.25 - CLIMB);
        (0.85 * smooth(u), 0.5 * dmath::sin(PI * u))
    } else {
        (0.85, 0.0)
    }
}

fn end(f: &mut Fight, k: usize, way: V2, boost: f64) {
    release(f, k, way, boost);
    set_down(f, k);
    f.brain.cello[k].love = None;
    over(f, k, 0.9);
    f.ev("cea_end", k as i64, Vec::<Value>::new());
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let Some(mut l) = f.brain.cello[k].love.clone() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let s = (t - l.t0) / beat;
    let lim = f.rules.a - radius(f, o);
    let foot = l.foot(lim);
    if super::lost(f, k) || (l.in_love == Some(true) && super::gripped(f, o)) {
        end(f, k, l.m, 0.0);
        return;
    }
    if l.in_love.is_none() {
        l.me = f.balls[k].p;
        let foe = f.balls[o].p;
        let me = l.me;
        let far = geom::norm(geom::sub(foe, me));
        carry_me(f, k, me);
        // the heart is on the arrow for its short way
        let q = clamp((s - 0.15) / (HEART - 0.15), 0.0, 1.0);
        let a = super::angle(geom::sub(foe, me));
        f.brain.cello[k].arrow = (if s < 0.15 { 1 } else { 2 }, lerp(me, foe, 0.2 + 0.8 * q), a);
        f.brain.cello[k].open = 0.35;
        if s + 1e-9 < HEART {
            f.brain.cello[k].love = Some(l);
            return;
        }
        let yes = super::free(f, k) && f.balls[o].shield <= 0.0 && far < 7.0;
        l.in_love = Some(yes);
        l.from = foe;
        f.brain.cello[k].arrow.0 = 0;
        if yes {
            super::hands_off(f, o);
            f.balls[o].boost = 0.0;
            take_whole(f, k, foe);
            f.ev("cea_heart", k as i64, vec![fv(foe[0]), fv(foe[1])]);
        } else {
            let near = |p: V2| geom::norm(geom::sub(p, foot));
            let whom = if near(foe) < LIPS + 1.0 && !super::gone(f, o) {
                0
            } else if near(me) < LIPS {
                1
            } else {
                2
            };
            l.kissed = whom;
            f.ev(
                "cea_kiss",
                k as i64,
                vec![iv(whom), fv(l.t0 + KISS * beat), fv(foe[0]), fv(foe[1])],
            );
        }
    }
    if l.in_love == Some(false) {
        if l.done == 0 && s + 1e-9 >= KISS {
            l.done = 1;
            let foe = f.balls[o].p;
            if l.kissed == 0 && !super::gone(f, o) {
                super::blow(f, k, DMG_KISS, "kiss", foe, false);
            } else if l.kissed == 1 {
                let b = &mut f.balls[k];
                b.stun = b.stun.max(0.8 * beat);
            }
        }
        f.brain.cello[k].love = Some(l);
        if s >= KISSED {
            let m = geom::sub(f.balls[o].p, f.balls[k].p);
            end(f, k, m, 0.0);
        }
        return;
    }
    // the Cello strolls to where it can see it, beside the way
    let side = {
        let n = super::super::perp(l.m);
        if geom::dot(n, geom::sub(l.me, foot)) >= 0.0 {
            n
        } else {
            geom::scale(n, -1.0)
        }
    };
    let watch = geom::add(foot, geom::add(geom::scale(l.m, 2.3), geom::scale(side, 2.3)));
    let me = lerp(l.me, watch, smooth((s - HEART) / 2.0));
    carry_me(f, k, me);
    f.brain.cello[k].me_z = if s < HEART + 2.0 {
        0.1 * dmath::sin(PI * 2.0 * s).abs()
    } else {
        0.0
    };
    f.brain.cello[k].open = 0.35 * (1.0 - smooth((s - HEART) / 0.5));
    // the enemy
    let start = geom::sub(l.from, foot);
    let first = geom::norm(start);
    let (d, z) = along(s, first);
    let way = if s < SLAP && first > 1e-6 {
        geom::scale(start, 1.0 / first)
    } else {
        l.m
    };
    let p = geom::add(foot, geom::scale(way, d));
    f.brain.cello[k].foe_z = z;
    f.brain.cello[k].foe_does = if (OVER..CLIMB).contains(&s) {
        Foe::Outside
    } else if s >= CLIMB {
        Foe::Climbs
    } else if (SLAP..SLAP + 0.5).contains(&s) || (BONK..BONK + 0.4).contains(&s) {
        Foe::Slapped
    } else {
        Foe::Skips
    };
    take_whole(f, k, p);
    let marks = [SLAP, BONK, OVER - 0.35, OVER, PLONK];
    while l.done < marks.len() && s + 1e-9 >= marks[l.done] {
        match l.done {
            0 => {
                f.ev("cea_hit", k as i64, vec![iv(0), fv(p[0]), fv(p[1])]);
                super::blow(f, k, DMG_SLAP, "slap", p, true);
            }
            1 => {
                f.ev("cea_hit", k as i64, vec![iv(1), fv(p[0]), fv(p[1])]);
                super::blow(f, k, DMG_BONK, "bonk", p, true);
            }
            2 => f.ev("cea_lean", k as i64, vec![fv(t), fv(l.t0 + (OVER + 0.6) * beat)]),
            3 => f.ev(
                "cea_out",
                k as i64,
                vec![
                    fv(l.t0 + OVER * beat),
                    fv(l.t0 + CLIMB * beat),
                    fv(-l.m[0]),
                    fv(-l.m[1]),
                ],
            ),
            _ => {
                f.ev("cea_plonk", k as i64, vec![fv(p[0]), fv(p[1])]);
                let dmg = DMG_HEART * super::sway(f, super::SWAY);
                super::blow(f, k, dmg, "heart", p, false);
            }
        }
        l.done += 1;
    }
    let m = l.m;
    f.brain.cello[k].love = Some(l);
    if s + 1e-9 >= END {
        end(f, k, m, 0.4);
    }
}
