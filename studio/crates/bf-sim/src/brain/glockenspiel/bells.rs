//! MAGIC BELLS, the GLOCKENSPIEL's level 2 special: in The Magic Flute (1791) Papageno's glockenspiel makes the villain's men
//! dance off the stage. It strikes three bells; with each of the first two a red shoe slaps down beside the enemy, with the
//! third they clamp shut under it. Then the enemy has to dance: [`STEPS`] stamps, one a beat, each hotter than the last, along
//! a route to a rope, up onto the rope, where it teeters for a beat, and off it. The Glockenspiel dances the same steps beside
//! it, its partner. Last, the empty shoes walk back and kick the enemy where it lies.
//!
//! The enemy is taken hold of at the first bell, so the special waits until nothing else has hold of it ([`super::taken`]).
//!
//! Events: `gm_start` (when, the beat, its own x, z, where the enemy steps back to x, z, the bells' frame x, z); `gm_clamp` (when it started, the
//! enemy's spot on beats 1 to 6 (six x, z, the last on the rope), the rope's way out x, z, where it falls x, z, the partner's
//! spot on beats 1 to 6 (six x, z), where the shoes kick from x, z, where the partner watches the kick from x, z); `gm_step` (which stamp, x, z, the foot (0 left, 1 right), 1
//! if it hurt); `gm_edge` (x, z); `gm_fall` (x, z, 1 if it hurt); `gm_kick` (x, z, the way x, z, 1 if it hurt); `gm_break`;
//! `gm_end`. Hits: `stamp`, `ropefall`, `kick`.

use bf_core::dmath;
use bf_core::event::Value;

use super::{D, TUNE, U, carry, ease, fv, inside, iv, land, mix, place, release, stand, torn};
use crate::brain::{perp, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to unlock 1.
pub const NAME: &str = "MAGIC BELLS";
/// Beats from the start at which each bell rings (and its shoe comes down; the third clamps them).
pub const BELL: [f64; 3] = [0.0, 0.5, 1.0];
/// The stamps: how many, and the beat of the first.
pub const STEPS: usize = 4;
pub const FIRST: f64 = 2.0;
/// On the rope; off it; the kick, which ends it.
pub const EDGE: f64 = 6.0;
pub const FALL: f64 = 7.0;
pub const KICK: f64 = 8.0;
/// How far apart the partners dance.
const APART: f64 = 2.15;
/// How far from the fallen enemy the partner stands for the kick.
const WATCH: f64 = 2.1;
/// How far from it the enemy is made to stand for the shoes, so that they show; the beats it has to step back there.
const ROOM: f64 = 2.05;
const BACK: f64 = 0.45;
/// How far to either side of the straight way the steps go, and how far in from the rope the enemy falls.
const SWAY: f64 = 0.32;
const OFF_ROPE: f64 = 0.75;
/// Damage: a stamp, the fall off the rope, the kick; the kick's knock.
const DMG_STAMP: f64 = 2.2 * TUNE;
const DMG_FALL: f64 = 7.0 * TUNE;
const DMG_KICK: f64 = 2.5 * TUNE;
const KNOCK_KICK: f64 = 1.2;
/// Seconds the enemy stays where it is as the shoe meets it, before it flies.
const STOP: f64 = 0.07;

/// The dance, laid out: spots on beats 1 to 6 for the enemy and its partner, the rope's way out, the fall.
#[derive(Clone, Copy, Debug)]
pub struct Route {
    pub foe: [V2; 6],
    pub partner: [V2; 6],
    pub out: V2,
    pub fall: V2,
    pub kick: V2,
    /// Where the partner goes while the enemy teeters: beside the shoes' way, two units off.
    pub watch: V2,
}

/// A MAGIC BELLS under way.
#[derive(Clone, Debug)]
pub struct Bells {
    t0: f64,
    /// Where the two stood, and the dance.
    me: V2,
    foe: V2,
    route: Route,
    clamped: bool,
    stamped: usize,
    edged: bool,
    fell: bool,
}

/// Whether one of fighter `k` is under way.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.glock[k].bells.is_some()
}

/// Lays out the dance: from the enemy at `foe` to one of the four ropes, across the screen rather than toward the camera, far
/// enough for five hops; the partner, from `me`, dances on the enemy's far side from the camera (the prints and the shoes show),
/// both inside `lim`.
pub fn layout(foe: V2, me: V2, lim: f64) -> Route {
    let mut best: Option<(f64, V2, V2)> = None;
    for out in [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
        for i in 0..9 {
            let s = (f64::from(i) / 4.0 - 1.0) * (lim - 0.7);
            let q = if out[0] == 0.0 {
                [s, out[1] * lim]
            } else {
                [out[0] * lim, s]
            };
            let run = geom::sub(q, foe);
            let len = geom::norm(run);
            if len < 1.6 {
                continue;
            }
            let way = geom::div(run, len);
            let toward = geom::dot(way, D).max(0.0);
            // across the screen, about three and a half long, off the partner
            let cost = (len - 3.4).abs() + 1.2 * toward + 0.5 * (1.5 - geom::norm(geom::sub(q, me))).max(0.0);
            if best.as_ref().is_none_or(|b| cost < b.0) {
                best = Some((cost, q, out));
            }
        }
    }
    let (_, edge, out) = best.unwrap_or((0.0, [lim, 0.0], [1.0, 0.0]));
    let side = perp(unit(geom::sub(edge, foe)));
    let spots: [V2; 6] = std::array::from_fn(|i| {
        if i == 0 {
            return foe;
        }
        if i == 5 {
            return edge;
        }
        let sway = if i % 2 == 1 { SWAY } else { -SWAY };
        inside(geom::add(mix(foe, edge, i as f64 / 5.0), geom::scale(side, sway)), lim)
    });
    let fall = geom::sub(edge, geom::scale(out, OFF_ROPE));
    let mut partner = [me; 6];
    for i in 1..6 {
        let before = partner[i - 1];
        let mut pick: Option<(f64, V2)> = None;
        for j in 0..32 {
            let th = dmath::TAU * f64::from(j) / 32.0;
            let w = [dmath::cos(th), dmath::sin(th)];
            for r in [APART, APART - 0.35, APART + 0.4] {
                let q = geom::add(spots[i], geom::scale(w, r));
                if q[0].abs() > lim || q[1].abs() > lim {
                    continue;
                }
                let cost = 0.9 * geom::dot(w, D) + 0.45 * geom::norm(geom::sub(q, before)) + 0.8 * (r - APART).abs();
                if pick.is_none_or(|(c, _)| cost < c) {
                    pick = Some((cost, q));
                }
            }
        }
        partner[i] = pick.map_or(before, |(_, q)| q);
    }
    // aside while the shoes kick: off the way they send it, near where it danced last
    let mut watch: Option<(f64, V2)> = None;
    for j in 0..32 {
        let th = dmath::TAU * f64::from(j) / 32.0;
        let w = [dmath::cos(th), dmath::sin(th)];
        for r in [WATCH, WATCH + 0.4] {
            let q = geom::add(fall, geom::scale(w, r));
            if q[0].abs() > lim || q[1].abs() > lim || geom::dot(w, out) < -0.55 {
                continue;
            }
            let cost = geom::norm(geom::sub(q, partner[5])) + 0.5 * geom::dot(w, D).max(0.0);
            if watch.is_none_or(|(c, _)| cost < c) {
                watch = Some((cost, q));
            }
        }
    }
    Route {
        foe: spots,
        partner,
        out,
        fall,
        // the shoes come from the rope they stood on
        kick: geom::add(fall, geom::scale(out, 0.9)),
        watch: watch.map_or(partner[5], |(_, q)| q),
    }
}

/// Where an enemy at `foe` steps back to from the first bell: a little way off `me`, straight back or as near to it as `lim` lets it.
fn back(foe: V2, me: V2, lim: f64) -> V2 {
    let gap = geom::sub(foe, me);
    if geom::norm(gap) >= ROOM {
        return foe;
    }
    let w = unit(gap);
    let mut best = (geom::norm(gap), foe);
    for turn in [0.0, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5] {
        let (c, s) = (dmath::cos(turn), dmath::sin(turn));
        let way = [w[0] * c - w[1] * s, w[0] * s + w[1] * c];
        let q = inside(geom::add(me, geom::scale(way, ROOM)), lim);
        let far = geom::norm(geom::sub(q, me));
        if far > best.0 + 0.05 {
            best = (far, q);
        }
    }
    best.1
}

/// Where someone who hops from spot to spot, one a beat from beat 1, is at `b` beats: each hop takes the second half of its
/// beat and lands on the next.
fn hop(spots: &[V2; 6], b: f64) -> V2 {
    let i = (b - 1.0).floor();
    if i < 0.0 {
        return spots[0];
    }
    let n = i as usize;
    if n >= 5 {
        return spots[5];
    }
    mix(spots[n], spots[n + 1], ease((b - 1.0 - i - 0.42) / 0.58))
}

/// Starts it: the bells are up, the enemy stops at the first.
pub fn start(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let lim = f.rules.a - radius(f, o) - 0.02;
    let (me, stood) = (f.balls[k].p, f.balls[o].p);
    let foe = back(stood, me, lim);
    let route = layout(foe, me, lim);
    // the bells stand on its far side from the enemy, a little up the screen, inside the ropes
    let away = if geom::dot(geom::sub(me, foe), U) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let frame = inside(
        geom::add(me, geom::add(geom::scale(U, 0.9 * away), geom::scale(D, -1.1))),
        f.rules.a - 0.8,
    );
    carry(f, o, stood);
    place(f, k, me);
    f.brain.glock[k].bells = Some(Bells {
        t0: t,
        me,
        foe: stood,
        route,
        clamped: false,
        stamped: 0,
        edged: false,
        fell: false,
    });
    f.ev(
        "gm_start",
        k as i64,
        vec![
            fv(t),
            fv(beat),
            fv(me[0]),
            fv(me[1]),
            fv(foe[0]),
            fv(foe[1]),
            fv(frame[0]),
            fv(frame[1]),
        ],
    );
}

/// It stops: the enemy is let go where it is, the Glockenspiel stands.
fn stop(f: &mut Fight, k: usize, why: &str) {
    if f.balls[1 - k].held {
        release(f, 1 - k, D);
    }
    stand(f, k);
    f.ev(why, k as i64, Vec::<Value>::new());
}

/// Its step.
pub fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut s) = f.brain.glock[k].bells.take() else {
        return;
    };
    if torn(f, k) {
        stop(f, k, "gm_break");
        return;
    }
    let b = (t - s.t0) / beat + 1e-9;
    let r = s.route;
    if !s.clamped && b >= BELL[2] {
        s.clamped = true;
        let mut data = vec![fv(s.t0)];
        for p in r.foe {
            data.extend([fv(p[0]), fv(p[1])]);
        }
        data.extend([fv(r.out[0]), fv(r.out[1]), fv(r.fall[0]), fv(r.fall[1])]);
        for p in r.partner {
            data.extend([fv(p[0]), fv(p[1])]);
        }
        data.extend([fv(r.kick[0]), fv(r.kick[1]), fv(r.watch[0]), fv(r.watch[1])]);
        f.ev("gm_clamp", k as i64, data);
    }
    // the dance: both hop from spot to spot
    let foe = if b < BACK {
        mix(s.foe, r.foe[0], ease(b / BACK))
    } else if b >= FALL {
        r.fall
    } else if b >= EDGE {
        // it leans back over the ring, further and further, and goes
        mix(r.foe[5], r.fall, ease((b - FALL + 0.4) / 0.4))
    } else {
        hop(&r.foe, b)
    };
    carry(f, o, foe);
    let mine = if b < 1.0 {
        s.me
    } else if b < EDGE {
        hop(&r.partner, b)
    } else {
        mix(r.partner[5], r.watch, ease((b - EDGE - 0.15) / 0.7))
    };
    place(f, k, mine);
    while s.stamped < STEPS && b >= FIRST + s.stamped as f64 {
        let i = s.stamped;
        s.stamped += 1;
        let p = r.foe[i + 1];
        let hurt = land(f, k, DMG_STAMP, "stamp", p);
        f.ev(
            "gm_step",
            k as i64,
            vec![
                iv(i as i64),
                fv(p[0]),
                fv(p[1]),
                iv((i % 2) as i64),
                iv(i64::from(hurt)),
            ],
        );
        if f.winner.is_some() || f.balls[o].hp <= 0.0 {
            stop(f, k, "gm_end");
            return;
        }
    }
    if !s.edged && b >= EDGE {
        s.edged = true;
        let p = r.foe[5];
        f.ev("gm_edge", k as i64, vec![fv(p[0]), fv(p[1])]);
    }
    if !s.fell && b >= FALL {
        s.fell = true;
        let hurt = land(f, k, DMG_FALL, "ropefall", r.fall);
        f.balls[o].boost = 0.0;
        f.ev(
            "gm_fall",
            k as i64,
            vec![fv(r.fall[0]), fv(r.fall[1]), iv(i64::from(hurt))],
        );
        if f.winner.is_some() || f.balls[o].hp <= 0.0 {
            stop(f, k, "gm_end");
            return;
        }
    }
    if b >= KICK {
        let way = geom::scale(r.out, -1.0);
        release(f, o, way);
        stand(f, k);
        let hurt = land(f, k, DMG_KICK, "kick", r.fall);
        if hurt {
            f.knock(o, way, KNOCK_KICK);
            let b = &mut f.balls[o];
            b.stun = b.stun.max(STOP);
        }
        f.ev(
            "gm_kick",
            k as i64,
            vec![
                fv(r.fall[0]),
                fv(r.fall[1]),
                fv(way[0]),
                fv(way[1]),
                iv(i64::from(hurt)),
            ],
        );
        f.ev("gm_end", k as i64, Vec::<Value>::new());
        return;
    }
    f.brain.glock[k].bells = Some(s);
}
