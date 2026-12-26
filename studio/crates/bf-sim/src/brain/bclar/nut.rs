//! TOUGH NUT, the Bass Clarinet's level 3 special: a wooden nutcracker soldier as big as a house rises behind the top corner
//! post, and it kicks the enemy between his teeth. His lever is a see-saw, and the ballerina jumps on it: CRACK, CRACK, the
//! enemy flies up out of the picture, nothing, one tooth falls, and CRACK as the enemy comes back down. He spits it across the
//! ring. Sometimes he needs two bites only.
//!
//! If the enemy cannot be held, he bites the corner post.
//!
//! Events: `bcn_start` (when, how many bites, the foot of the corner x, y, which time this is); `bcn_kick` (the enemy x, y, the
//! way x, y, the Bass Clarinet x, y, when it is in the teeth); `bcn_teeth` (x, y); `bcn_crack` (which, 1 if it is the last, x, y);
//! `bcn_out` (when it falls back in); `bcn_spit` (where it lands x, y, when); `bcn_miss`; `bcn_end`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{D2, Foe, U2, bv, carry_me, dist, fv, inside, iv, lerp, over, release, set_down, smooth, take_whole};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beats of the bar it starts on.
pub const STARTS: [i64; 2] = [0, 2];
/// Beats from the start: the kick, the enemy is between his teeth, the bites when there are three, and when there are two; he
/// spits it out so long after the last, and it flies so long.
pub const KICK: f64 = 3.0;
pub const TEETH: f64 = 4.0;
const THREE: [f64; 3] = [5.0, 6.0, 8.0];
const TWO: [f64; 2] = [5.0, 6.0];
const SPITS: f64 = 0.5;
const FLIES: f64 = 1.0;
/// He bites the post, and it is over.
const MISSED: f64 = 5.5;
/// How often he needs two bites only.
const SHORT: f64 = 0.35;
/// How far from the enemy it kicks.
const REACH: f64 = 2.0;

const DMG_TEETH: f64 = 2.0;
const DMG_BITES: [f64; 2] = [3.0, 4.0];
const DMG_LAST: f64 = 10.0;
const DMG_LAST_OF_TWO: f64 = 12.0;
const DMG_SPAT: f64 = 2.5;

/// One under way.
#[derive(Clone, Debug)]
pub struct Nut {
    t0: f64,
    bites: usize,
    /// The foot of the corner post, as near as a ball gets.
    foot: V2,
    kicked: Option<bool>,
    /// Where the two were at the kick.
    foe: V2,
    me: V2,
    /// Where he spits it to.
    to: V2,
    done: usize,
}

impl Nut {
    /// When the bites are, in beats.
    fn cracks(&self) -> &'static [f64] {
        if self.bites == 2 { &TWO } else { &THREE }
    }
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = super::on_beat(f, k);
    let bites = if f.rng.uniform(0.0, 1.0) < SHORT { 2 } else { 3 };
    let lim = f.rules.a - radius(f, 1 - k);
    let foot = [-lim, -lim];
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let s = &mut f.brain.bclar[k];
    s.nuts += 1;
    let nth = s.nuts;
    s.out = 0.0;
    s.nut = Some(Nut {
        t0,
        bites,
        foot,
        kicked: None,
        foe,
        me,
        to: foe,
        done: 0,
    });
    super::super::accordion::unfold(f, 1 - k);
    f.ev(
        "bcn_start",
        k as i64,
        vec![fv(t0), iv(bites as i64), fv(foot[0]), fv(foot[1]), iv(nth)],
    );
}

fn end(f: &mut Fight, k: usize, way: V2, boost: f64) {
    release(f, k, way, boost);
    set_down(f, k);
    f.brain.bclar[k].nut = None;
    over(f, k, 0.5);
    f.ev("bcn_end", k as i64, Vec::<Value>::new());
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let Some(mut n) = f.brain.bclar[k].nut.clone() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let s = (t - n.t0) / beat;
    if super::lost(f, k) || (n.kicked == Some(true) && super::gripped(f, o)) {
        let way = geom::sub(f.balls[o].p, f.balls[k].p);
        end(f, k, way, 0.0);
        return;
    }
    if s < KICK {
        // it goes beside the enemy, a little nearer to the camera: from there its leg throws the enemy up to him, and it hides
        // nobody
        let (me, foe) = (f.balls[k].p, f.balls[o].p);
        let side = if geom::dot(foe, U2) > 0.4 { -1.0 } else { 1.0 };
        let away = super::unit(geom::add(geom::scale(U2, side), geom::scale(D2, 0.35)));
        let to = geom::add(foe, geom::scale(away, REACH));
        let left = ((KICK - 0.15 - s) * beat).max(f.rules.dt);
        super::glide(f, k, to, (dist(to, me) / left).clamp(0.5, 7.5));
        let me = f.balls[k].p;
        super::swing(f, k, super::angle(geom::sub(foe, me)), 10.0);
        let b = &mut f.brain.bclar[k];
        b.out = smooth((s - KICK + 0.5) / 0.5);
        b.sole = (dist(foe, me) - super::SOLE).clamp(0.9, 1.9);
        f.brain.bclar[k].nut = Some(n);
        return;
    }
    if n.kicked.is_none() {
        let (me, foe) = (f.balls[k].p, f.balls[o].p);
        let yes = super::free(f, k) && f.balls[o].shield <= 0.0 && !super::heavy_feet(f, o) && dist(me, foe) < 2.9;
        n.kicked = Some(yes);
        (n.me, n.foe) = (me, foe);
        if yes {
            super::hands_off(f, o);
            f.balls[o].boost = 0.0;
            take_whole(f, k, foe);
            f.brain.bclar[k].foe_does = Foe::Jaw;
            let way = super::unit(geom::sub(n.foot, foe));
            f.ev(
                "bcn_kick",
                k as i64,
                vec![
                    fv(foe[0]),
                    fv(foe[1]),
                    fv(way[0]),
                    fv(way[1]),
                    fv(me[0]),
                    fv(me[1]),
                    fv(n.t0 + TEETH * beat),
                ],
            );
            super::blow(f, k, DMG_TEETH, "toe", foe, true);
        } else {
            f.ev("bcn_miss", k as i64, Vec::<Value>::new());
        }
    }
    f.brain.bclar[k].out = 1.0 - smooth((s - KICK - 0.5) / 0.3);
    if n.kicked == Some(false) {
        let me = n.me;
        carry_me(f, k, me);
        if s + 1e-9 >= MISSED {
            let way = geom::sub(f.balls[o].p, me);
            end(f, k, way, 0.0);
        } else {
            f.brain.bclar[k].nut = Some(n);
        }
        return;
    }
    // it jumps to his lever: beside the corner, along the right rope
    let lever = inside([n.foot[0] + 1.9, n.foot[1]], f.rules.a - radius(f, k));
    let cracks = n.cracks();
    let last = cracks[cracks.len() - 1];
    let back = last + SPITS;
    let me = if s < back {
        lerp(n.me, lever, smooth((s - KICK - 0.1) / 0.9))
    } else {
        lerp(lever, [lever[0], 0.6], smooth((s - back) / FLIES))
    };
    carry_me(f, k, me);
    if s < TEETH {
        let u = s - KICK;
        f.brain.bclar[k].foe_z = 1.6 * u + 0.8 * dmath::sin(PI * u);
        take_whole(f, k, lerp(n.foe, n.foot, u));
    } else if s < back {
        f.brain.bclar[k].foe_z = 1.6;
        take_whole(f, k, n.foot);
    }
    if n.done == 0 && s + 1e-9 >= TEETH {
        n.done = 1;
        f.ev("bcn_teeth", k as i64, vec![fv(n.foot[0]), fv(n.foot[1])]);
        super::blow(f, k, DMG_TEETH, "teeth", n.foot, true);
    }
    while n.done >= 1 && n.done <= cracks.len() && s + 1e-9 >= cracks[n.done - 1] {
        let i = n.done - 1;
        n.done += 1;
        let is_last = i + 1 == cracks.len();
        f.ev(
            "bcn_crack",
            k as i64,
            vec![iv(i as i64), bv(is_last), fv(n.foot[0]), fv(n.foot[1])],
        );
        let dmg = match (is_last, n.bites) {
            (true, 2) => DMG_LAST_OF_TWO,
            (true, _) => DMG_LAST,
            _ => DMG_BITES[i.min(1)],
        } * super::sway(f, if is_last { super::SWAY } else { 0.1 });
        super::blow(f, k, dmg, "crack", n.foot, !is_last);
        if is_last {
            f.brain.bclar[k].t_hit = t;
            f.brain.bclar[k].foe_does = Foe::Jaw;
        } else if n.bites == 3 && i == 1 {
            f.brain.bclar[k].foe_does = Foe::Up;
            f.ev("bcn_out", k as i64, vec![fv(n.t0 + last * beat)]);
        }
        if f.winner.is_some() {
            f.brain.bclar[k].nut = Some(n);
            return;
        }
    }
    if s + 1e-9 >= back {
        if n.done == cracks.len() + 1 {
            n.done += 1;
            // across the ring, to the side the ballerina is not on
            let lim = f.rules.a - radius(f, o);
            n.to = inside([-0.4, 0.75 * lim], lim);
            f.ev(
                "bcn_spit",
                k as i64,
                vec![fv(n.to[0]), fv(n.to[1]), fv(n.t0 + (back + FLIES) * beat)],
            );
            f.brain.bclar[k].foe_does = Foe::Flies;
        }
        let u = ((s - back) / FLIES).clamp(0.0, 1.0);
        f.brain.bclar[k].foe_z = 1.6 * (1.0 - u) + 1.3 * dmath::sin(PI * u);
        take_whole(f, k, lerp(n.foot, n.to, u));
        if u >= 1.0 {
            super::blow(f, k, DMG_SPAT, "spat", n.to, false);
            if f.winner.is_none() {
                let way = geom::sub(n.to, n.foot);
                end(f, k, way, 0.7);
                let b = &mut f.balls[o];
                b.stun = b.stun.max(0.3 * beat);
            }
            return;
        }
    }
    f.brain.bclar[k].nut = Some(n);
}
