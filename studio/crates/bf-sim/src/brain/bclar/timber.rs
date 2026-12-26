//! TIMBER, the Bass Clarinet's low special, once in a fight: the lights go down to one spot, and a Christmas tree in a pot
//! grows in the middle of the ring in three jumps with the ballerina on its tip, as the star. A red ribbon catches the enemy;
//! the ballerina whirls, the tree with it, and the enemy on the ribbon hits the four ropes, twice round. Then it stops dead,
//! the ribbon winds up on the trunk, and the tree leans, slowly, and falls: to the left or to the right of the picture, the
//! enemy under its tip.
//!
//! It waits a few beats for an enemy that cannot be held. If the ribbon still finds nobody it throws the baubles, and the tree
//! falls anyway, to the side the enemy is on.
//!
//! Events: `bct_start` (when, the side it will fall to: 1 right, -1 left); `bct_wait` (the new start); `bct_grow` (which: 1 to 3);
//! `bct_catch` (1 if the ribbon has it, x, y); `bct_rope` (which, x, y, which rope); `bct_bauble` (which, from x, y, to x, y, when
//! it lands); `bct_thwack` (x, y); `bct_lean` (the side); `bct_crash` (where the tip is x, y, 1 if the enemy is under it);
//! `bct_end`.

use bf_core::dmath::{PI, TAU};
use bf_core::event::Value;

use super::{D2, Foe, U2, bv, carry_me, dirv, dist, fv, inside, iv, lerp, over, release, set_down, smooth, take_whole};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The beats of the bar it starts on: the crash is then on a first or a third beat.
pub const STARTS: [i64; 2] = [0, 2];
/// Beats from the start: the jumps of the tree, the ribbon, the ropes, the trunk, the crash, it is over.
const GROWS: [f64; 3] = [1.0, 2.0, 3.0];
pub const RIBBON: f64 = 4.0;
const ROPES: [f64; 8] = [6.0, 7.0, 8.0, 9.0, 10.0, 10.5, 11.0, 11.5];
pub const TRUNK: f64 = 12.0;
pub const CRASH: f64 = 14.0;
const OVER: f64 = 15.0;
/// How many beats it waits for its enemy, and when it throws the baubles.
const WAITS: i64 = 4;
const BAUBLES: [f64; 6] = [6.0, 7.0, 8.0, 9.0, 10.0, 11.0];
/// How wide the tree is after each jump, and how near to the trunk the ribbon winds the enemy.
const SKIRT: [f64; 3] = [0.75, 1.05, 1.35];
const WOUND: f64 = 0.8;
/// How far from the middle the enemy lies under the tip, and how near the tip has to come down to hit it.
const TIP: f64 = 2.3;
const LANE: f64 = 1.5;
/// The share of a hit it takes meanwhile.
pub const GUARD: f64 = 0.3;

const DMG_ROPE: f64 = 0.8;
const DMG_TRUNK: f64 = 3.5;
const DMG_CRASH: f64 = 15.0;
const DMG_BAUBLE: f64 = 1.2;
const DMG_ANYWAY: f64 = 11.0;

/// One under way.
#[derive(Clone, Debug)]
pub struct Timber {
    t0: f64,
    side: f64,
    waited: i64,
    caught: Option<bool>,
    /// Where it stood when it began; where the enemy was when the ribbon had it, and the angle there.
    me: V2,
    foe: V2,
    a0: f64,
    /// Which way round, and the angle of the first rope.
    sense: f64,
    first: f64,
    to: V2,
    done: usize,
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = super::on_beat(f, k);
    let side = if f.rng.uniform(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 };
    let me = f.balls[k].p;
    let s = &mut f.brain.bclar[k];
    s.out = 0.0;
    s.timber = Some(Timber {
        t0,
        side,
        waited: 0,
        caught: None,
        me,
        foe: me,
        a0: 0.0,
        sense: 1.0,
        first: 0.0,
        to: geom::scale(U2, TIP * side),
        done: 0,
    });
    super::super::accordion::unfold(f, 1 - k);
    f.ev("bct_start", k as i64, vec![fv(t0), iv(side as i64)]);
}

fn end(f: &mut Fight, k: usize, way: V2, boost: f64) {
    release(f, k, way, boost);
    set_down(f, k);
    f.brain.bclar[k].timber = None;
    over(f, k, 0.75);
    f.ev("bct_end", k as i64, Vec::<Value>::new());
}

/// Pushes the enemy out of the tree's skirt, and out from behind the tree to the nearer side, where the camera sees it.
fn clears(f: &mut Fight, o: usize, r: f64) {
    if super::gone(f, o) || f.balls[o].carried {
        return;
    }
    let p = f.balls[o].p;
    let d = geom::norm(p);
    let least = r + radius(f, o);
    if d < least {
        let u = if d > 1e-6 { geom::scale(p, 1.0 / d) } else { D2 };
        let step = (least - d).min(9.0 * f.rules.dt);
        let lim = f.rules.a - radius(f, o);
        f.balls[o].p = inside(geom::add(p, geom::scale(u, step)), lim);
    }
    let p = f.balls[o].p;
    let (across, deep) = (geom::dot(p, U2), geom::dot(p, D2));
    let least = r + radius(f, o) + 0.5;
    if deep < 0.5 && across.abs() < least {
        let side = if across >= 0.0 { 1.0 } else { -1.0 };
        let step = (least - across.abs()).min(6.0 * f.rules.dt);
        let lim = f.rules.a - radius(f, o);
        f.balls[o].p = inside(geom::add(p, geom::scale(U2, side * step)), lim);
    }
}

/// The angle and the distance from the trunk of the enemy on the ribbon, `s` beats after the start.
fn round(w: &Timber, s: f64, lim: f64) -> (f64, f64) {
    let quarter = 0.5 * PI * w.sense;
    // quarters done since the first rope
    let laps = if s < ROPES[4] {
        (s - ROPES[0]).max(0.0)
    } else {
        4.0 + 2.0 * (s - ROPES[4]).min(1.75)
    };
    let r0 = geom::norm(w.foe).max(0.8);
    if s < ROPES[0] {
        // it stretches first, and then it goes
        let u = ((s - RIBBON - 1.0) / (ROPES[0] - RIBBON - 1.0)).clamp(0.0, 1.0);
        let turn = w.first - w.a0;
        (w.a0 + turn * u * u, r0 + (lim - r0) * smooth(u))
    } else if s < ROPES[7] {
        (w.first + quarter * laps, lim)
    } else {
        // the ribbon winds up
        let u = ((s - ROPES[7]) / (TRUNK - ROPES[7])).clamp(0.0, 1.0);
        let a = w.first + quarter * 7.0;
        // it ends in front of the trunk, where the camera sees it
        let front = 0.25 * PI + 0.35 * w.side;
        let mut turn = geom::wrap(front - a) * w.sense;
        if turn < 0.0 {
            turn += TAU;
        }
        (a + w.sense * turn * u, lim + (WOUND - lim) * u * u)
    }
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let Some(mut w) = f.brain.bclar[k].timber.clone() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let mut s = (t - w.t0) / beat;
    if super::lost(f, k) || (w.caught == Some(true) && super::gripped(f, o)) {
        let way = geom::sub(f.balls[o].p, f.balls[k].p);
        end(f, k, way, 0.0);
        return;
    }
    carry_me(f, k, lerp(w.me, [0.0, 0.0], smooth(s / 0.6)));
    let foe_lim = f.rules.a - radius(f, o);
    let grown = GROWS.iter().filter(|g| s + 1e-9 >= **g).count();
    if grown > 0 && w.caught != Some(true) && s < CRASH {
        clears(f, o, SKIRT[grown - 1] - 0.4);
    }
    while w.done < 3 && s + 1e-9 >= GROWS[w.done] {
        w.done += 1;
        f.ev("bct_grow", k as i64, vec![iv(w.done as i64)]);
    }
    if w.caught.is_none() && s + 1e-9 >= RIBBON {
        let foe = f.balls[o].p;
        let yes = super::free(f, k) && f.balls[o].shield <= 0.0 && !super::heavy_feet(f, o);
        if !yes && w.waited < WAITS {
            w.waited += 1;
            w.t0 += beat;
            s -= 1.0;
            let t0 = w.t0;
            f.ev("bct_wait", k as i64, vec![fv(t0)]);
        } else {
            w.caught = Some(yes);
            w.foe = foe;
            w.a0 = super::angle(foe);
            if yes {
                super::hands_off(f, o);
                f.balls[o].boost = 0.0;
                take_whole(f, k, foe);
                f.brain.bclar[k].foe_does = Foe::Ribbon;
                // the way round it is already going, and at least a quarter of the way to the first rope
                let v = f.balls[o].v;
                w.sense = if foe[0] * v[1] - foe[1] * v[0] >= 0.0 {
                    1.0
                } else {
                    -1.0
                };
                let quarter = 0.5 * PI;
                let turned = w.a0 * w.sense / quarter;
                w.first = ((turned + 0.6).ceil() * quarter) * w.sense;
            }
            f.ev("bct_catch", k as i64, vec![bv(yes), fv(foe[0]), fv(foe[1])]);
        }
    }
    match w.caught {
        Some(true) => caught(f, k, &mut w, s, foe_lim),
        Some(false) => loose(f, k, &mut w, s, foe_lim),
        None => {}
    }
    if f.brain.bclar[k].timber.is_some() {
        f.brain.bclar[k].timber = Some(w);
    }
}

/// With the enemy on the ribbon.
fn caught(f: &mut Fight, k: usize, w: &mut Timber, s: f64, lim: f64) {
    let o = 1 - k;
    if s < TRUNK {
        let (a, r) = round(w, s, lim);
        let p = inside(geom::scale(dirv(a), r), lim);
        take_whole(f, k, p);
        f.brain.bclar[k].foe_z = if s > 5.0 { 0.55 * smooth((s - 5.0) / 0.8) } else { 0.0 };
        while w.done < 3 + ROPES.len() && s + 1e-9 >= ROPES[w.done - 3] {
            let i = w.done - 3;
            w.done += 1;
            let at = geom::scale(dirv(w.first + 0.5 * PI * w.sense * i as f64), lim);
            let wall = if at[0].abs() > at[1].abs() {
                if at[0] > 0.0 { 0 } else { 2 }
            } else if at[1] > 0.0 {
                1
            } else {
                3
            };
            f.ev("bct_rope", k as i64, vec![iv(i as i64), fv(at[0]), fv(at[1]), iv(wall)]);
            super::blow(f, k, DMG_ROPE, "ribbon", at, true);
        }
        return;
    }
    let at = geom::scale(dirv(round(w, TRUNK, lim).0), WOUND);
    if w.done == 11 {
        w.done = 12;
        f.brain.bclar[k].foe_does = Foe::Trunk;
        f.brain.bclar[k].foe_z = 0.0;
        f.ev("bct_thwack", k as i64, vec![fv(at[0]), fv(at[1])]);
        super::blow(f, k, DMG_TRUNK, "thwack", at, true);
        f.ev("bct_lean", k as i64, vec![iv(w.side as i64)]);
    }
    if s < CRASH {
        // it reels away from the trunk, straight to where the tip will come down
        let u = smooth((s - TRUNK - 0.6) / 1.1);
        take_whole(f, k, lerp(at, w.to, u));
        if s > TRUNK + 1.0 {
            f.brain.bclar[k].foe_does = Foe::Under;
        }
        return;
    }
    take_whole(f, k, w.to);
    if w.done == 12 {
        w.done = 13;
        crash(f, k, w, true, DMG_CRASH);
        if f.winner.is_some() {
            return;
        }
    }
    if s + 1e-9 >= OVER {
        let way = geom::scale(w.to, -1.0);
        end(f, k, way, 0.4);
        let beat = f.rules.beat;
        let b = &mut f.balls[o];
        b.stun = b.stun.max(0.6 * beat);
    }
}

fn crash(f: &mut Fight, k: usize, w: &Timber, under: bool, dmg: f64) {
    f.ev("bct_crash", k as i64, vec![fv(w.to[0]), fv(w.to[1]), bv(under)]);
    if under {
        let dmg = dmg * super::sway(f, super::SWAY);
        let at = f.balls[1 - k].p;
        super::blow(f, k, dmg, "timber", at, false);
    }
    f.brain.bclar[k].t_hit = f.t;
}

/// With nobody on it.
fn loose(f: &mut Fight, k: usize, w: &mut Timber, s: f64, lim: f64) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    while w.done < 3 + BAUBLES.len() && s + 1e-9 >= BAUBLES[w.done - 3] {
        let i = w.done - 3;
        w.done += 1;
        let foe = f.balls[o].p;
        let at = inside(
            geom::add(foe, geom::scale(super::super::lead(f, [0.0, 0.0], o, 0.8 * beat), 1.0)),
            lim,
        );
        f.ev(
            "bct_bauble",
            k as i64,
            vec![iv(i as i64), fv(0.0), fv(0.0), fv(at[0]), fv(at[1]), fv(t + 0.8 * beat)],
        );
        w.foe = at;
    }
    // each lands 0.8 beats after it was thrown
    let thrown = (w.done - 3).min(BAUBLES.len());
    if thrown > 0 {
        let lands = BAUBLES[thrown - 1] + 0.8;
        let dt = f.rules.dt / beat;
        if s + 1e-9 >= lands && s - dt + 1e-9 < lands {
            let foe = f.balls[o].p;
            if dist(foe, w.foe) < 0.95 && !super::gone(f, o) {
                super::blow(f, k, DMG_BAUBLE, "bauble", foe, true);
            }
        }
    }
    if w.done == 3 + BAUBLES.len() && s + 1e-9 >= TRUNK {
        w.done += 1;
        // it falls to the side the enemy is on
        w.side = if geom::dot(f.balls[o].p, U2) >= 0.0 { 1.0 } else { -1.0 };
        w.to = geom::scale(U2, TIP * w.side);
        f.ev("bct_lean", k as i64, vec![iv(w.side as i64)]);
    }
    if w.done == 4 + BAUBLES.len() && s + 1e-9 >= CRASH {
        w.done += 1;
        let foe = f.balls[o].p;
        let under = super::nearest(foe, geom::scale(w.to, 0.35), w.to) < LANE && !super::gone(f, o);
        crash(f, k, w, under, DMG_ANYWAY);
        if f.winner.is_some() {
            return;
        }
    }
    if s + 1e-9 >= OVER {
        let way = geom::sub(f.balls[o].p, f.balls[k].p);
        end(f, k, way, 0.0);
    }
}
