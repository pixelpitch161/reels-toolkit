#![allow(clippy::collapsible_if, clippy::too_many_lines)]
//! VIOLIN's rework, round 2: its three specials, built on the rope bowing Aedan picked (`BA1`). A VIOLIN in a form
//! past its merged one, in a fight whose `lab` rule names `BA1` and one of these codes, fires that idea in place of
//! the special it has today. Nothing here is the VIOLIN's form 2 yet: the picks are built from this.
//!
//! PIZZICATO (plucked, not bowed):
//! - `BP1` the slingshot: it runs back into a rope, the rope catches it and fires it at the enemy.
//! - `BP2` pizzicato volley: five plucks on the rope, five bright notes thrown at the enemy.
//! - `BP3` the snap: a pluck so hard it races round all four ropes, and each rope slaps inward as it passes.
//!
//! TREMOLO (the bow shivering on one string):
//! - `BT1` tremolo storm: a short stretch of rope sawn sixteen times a beat, every stroke a ripple across the ring.
//! - `BT2` double stop: two strokes round a corner without lifting the bow; both notes leave together as an L.
//! - `BT3` the ringing floor: the ring floor rings like a violin's top plate; sand gathers on the still lines, and
//!   wherever the floor swings, it throws.
//!
//! SCREECH (the low-hit-point special):
//! - `BS1` all four strings: one lap of the ring on the bow, then all four ropes sound at once and close on the
//!   middle.
//! - `BS2` the string snaps: it bows too hard, the top rope breaks, and both ends lash across the ring.
//! - `BS3` the crushing bow: a whole-rope stroke at full weight; the wave carries the enemy to the far rope.

use bf_core::dmath;

use super::blocks::View;
use super::lab::has;
use super::tells::{self, Shape};
use super::violin::{self, Lab, fv, iv, launch, throw_to_rope};
use super::{Want, clamp, lead, unit};
use crate::abilities;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_SLING: f64 = 8.0;
const DMG_SLING_ROPE: f64 = 3.0;
const DMG_NOTE: f64 = 2.4;
const DMG_SLAP: f64 = 6.5;
const DMG_TREM: f64 = 0.8;
const DMG_DSTOP: f64 = 5.5;
const DMG_PLATE: f64 = 2.6;
const DMG_LAP: f64 = 5.0;
const DMG_MEET: f64 = 6.0;
const DMG_WHIP: f64 = 8.0;
const DMG_CRUSH: f64 = 4.0;
const DMG_BITE: f64 = 1.4;

/// BP1: the run back into the rope, and the flight out of it.
const RUN_SPEED: f64 = 8.0;
pub const SLING_SPEED: f64 = 12.0;
/// BP2: the notes.
pub const NOTE_SPEED: f64 = 11.0;
pub const NOTE_R: f64 = 0.2;
/// BP3: how fast the snap runs round the ropes, and how far in from its rope a slap reaches.
pub const SNAP_SPEED: f64 = 14.0;
const SLAP_REACH: f64 = 0.85;
/// BT1: the ripples.
pub const TREM_SPEED: f64 = 6.5;
const TREM_HALF: f64 = 0.75;
/// BT3: how strongly the floor must swing under the enemy to throw it (of the pattern's largest swing).
pub const PLATE_HOT: f64 = 0.3;
/// The floor's patterns, in turn: (n, m) of `cos(n pi x) cos(m pi y) - cos(m pi x) cos(n pi y)`.
pub const MODES: [(i64, i64); 6] = [(1, 2), (1, 3), (2, 3), (1, 4), (2, 5), (3, 4)];
/// BS1: the four waves' speed, and how close to the middle their meeting reaches.
pub const LAP_SPEED: f64 = 3.6;
const MEET_R: f64 = 1.2;
/// BS2: the whips swing this far into the ring, out and back, each way in this long.
pub const WHIP_SWING: f64 = 1.5;
pub const WHIP_T: f64 = 0.5;
/// BS3: the crushing wave's speed.
const CRUSH_SPEED: f64 = 3.2;

/// A move that has the Violin's body. `ph` 0 is the walk to where it starts.
#[derive(Clone, Copy, Debug)]
enum Mv {
    /// Fired, waiting for the body: `code` 1 to 3 PIZZICATO, 4 and 5 TREMOLO, 7 to 9 SCREECH.
    Pending {
        code: u8,
    },
    Sling {
        ph: u8,
        ax: usize,
        side: f64,
        t0: f64,
        aim: V2,
    },
    Volley {
        ph: u8,
        ax: usize,
        side: f64,
        at: f64,
        t0: f64,
        n: i64,
    },
    Snap {
        ph: u8,
        ax: usize,
        side: f64,
        at: f64,
        t0: f64,
    },
    Trem {
        ph: u8,
        ax: usize,
        side: f64,
        t0: f64,
        dur: f64,
        c: f64,
    },
    DStop {
        ph: u8,
        round: i64,
        until: f64,
        t0: f64,
        legs: [(usize, f64, f64, f64); 2],
    },
    Lap {
        ph: u8,
        leg: usize,
        t0: f64,
        start: usize,
    },
    Break {
        ph: u8,
        ax: usize,
        side: f64,
        at: f64,
        t0: f64,
    },
    Crush {
        ph: u8,
        ax: usize,
        side: f64,
        t0: f64,
        s0: f64,
    },
}

#[derive(Clone, Copy, Debug)]
struct Note {
    id: i64,
    p: V2,
    v: V2,
}

#[derive(Clone, Copy, Debug)]
struct Pulse {
    s0: f64,
    t0: f64,
    prev: f64,
    hit: bool,
}

#[derive(Clone, Copy, Debug)]
struct Plate {
    t0: f64,
    until: f64,
    j: i64,
    fire_at: f64,
    mode: (i64, i64),
}

#[derive(Clone, Copy, Debug)]
struct Whips {
    ax: usize,
    side: f64,
    at: f64,
    t0: f64,
    /// Which whip has hit on which swing (whip, swing).
    hit: [[bool; 2]; 2],
    hits: i64,
    restrung: bool,
}

/// One VIOLIN's round-2 state.
#[derive(Clone, Debug, Default)]
pub struct Sp {
    mv: Option<Mv>,
    goal: Option<V2>,
    t_goal: f64,
    k16: i64,
    next_id: i64,
    notes: Vec<Note>,
    pulse: Option<Pulse>,
    plate: Option<Plate>,
    meet: Option<f64>,
    whips: Option<Whips>,
    dur: f64,
}

/// Whether fighter `k` is a VIOLIN with `BA1` and round 2 on.
pub fn on(f: &Fight, k: usize) -> bool {
    violin::on(f, k) && violin::which(f) == 1
}

/// Whether fighter `k`'s special of kind `kind` is one of this round's try-outs.
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    if !on(f, k) {
        return false;
    }
    let codes: &[&str] = match kind {
        AbilityKind::Arc => &["BP1", "BP2", "BP3"],
        AbilityKind::Haste => &["BT1", "BT2", "BT3"],
        AbilityKind::Wave => &["BS1", "BS2", "BS3"],
        _ => &[],
    };
    codes.iter().any(|c| has(f, c))
}

fn lim(f: &Fight) -> f64 {
    f.rules.a - f.rules.r
}

/// The point on rope `ax`/`side` at `along`, where a ball's centre sits against it.
fn on_rope(ax: usize, side: f64, along: f64, lim: f64) -> V2 {
    let mut q = [0.0; 2];
    q[ax] = side * lim;
    q[1 - ax] = along;
    q
}

/// The rope behind the Violin, on the axis it is nearest to, so what it plays crosses toward the enemy.
fn rope_behind(me: V2, foe: V2, lim: f64) -> (usize, f64) {
    let mut best = (f64::MAX, 0, 1.0);
    for ax in 0..2 {
        let side = if foe[ax] >= me[ax] { -1.0 } else { 1.0 };
        let travel = (side * lim - me[ax]).abs();
        let gap = (foe[ax] - side * lim).abs();
        if gap < 2.2 {
            continue;
        }
        if travel < best.0 {
            best = (travel, ax, side);
        }
    }
    if best.0 == f64::MAX {
        let ax = if foe[0].abs() > foe[1].abs() { 0 } else { 1 };
        let side = if foe[ax] >= 0.0 { -1.0 } else { 1.0 };
        return (ax, side);
    }
    (best.1, best.2)
}

/// The rope nearest `p`.
fn rope_nearest(p: V2) -> (usize, f64) {
    let ax = if p[0].abs() >= p[1].abs() { 0 } else { 1 };
    (ax, if p[ax] >= 0.0 { 1.0 } else { -1.0 })
}

/// How far round the ropes a rope point is, from the corner at (-a, -a), going round counter-clockwise; the whole
/// way round is `8a`.
pub fn perim(ax: usize, side: f64, along: f64, a: f64) -> f64 {
    let along = clamp(along, -a, a);
    match (ax, side > 0.0) {
        (1, false) => along + a,
        (0, true) => 2.0 * a + along + a,
        (1, true) => 4.0 * a + (a - along),
        _ => 6.0 * a + (a - along),
    }
}

/// The rope point `s` round the ropes ([`perim`]), and its rope.
pub fn perim_pt(s: f64, a: f64) -> (V2, usize, f64) {
    let s = s.rem_euclid(8.0 * a);
    let l = 2.0 * a;
    if s < l {
        ([s - a, -a], 1, -1.0)
    } else if s < 2.0 * l {
        ([a, s - l - a], 0, 1.0)
    } else if s < 3.0 * l {
        ([a - (s - 2.0 * l), a], 1, 1.0)
    } else {
        ([-a, a - (s - 3.0 * l)], 0, -1.0)
    }
}

/// The floor's swing at `p` for pattern `(n, m)`, from -1 to 1.
pub fn plate_amp(p: V2, mode: (i64, i64), a: f64) -> f64 {
    let x = (p[0] + a) / (2.0 * a);
    let y = (p[1] + a) / (2.0 * a);
    let (n, m) = (mode.0 as f64 * dmath::PI, mode.1 as f64 * dmath::PI);
    0.5 * (dmath::cos(n * x) * dmath::cos(m * y) - dmath::cos(m * x) * dmath::cos(n * y))
}

/// The corners, counter-clockwise from (-lim, -lim).
fn corners(lim: f64) -> [V2; 4] {
    [[-lim, -lim], [lim, -lim], [lim, lim], [-lim, lim]]
}

/// A leg of the lap from corner `i` to corner `i + 1`: its rope and its two ends along it.
fn leg(i: usize, lim: f64) -> (usize, f64, f64, f64) {
    let cs = corners(lim);
    let (p0, p1) = (cs[i % 4], cs[(i + 1) % 4]);
    if (p0[1] - p1[1]).abs() < 1e-9 {
        (1, p0[1].signum(), p0[0], p1[0])
    } else {
        (0, p0[0].signum(), p0[1], p1[1])
    }
}

/// `fire`'s branch for this round's try-outs: starts the move, and says whether it took the special.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    let mut sp = std::mem::take(&mut f.brain.violin2[k]);
    let t = f.t;
    let dur = if matches!(ab.kind, AbilityKind::Haste) {
        abilities::ab_dur(f, ab)
    } else {
        3.0
    };
    if has(f, "BT3") && matches!(ab.kind, AbilityKind::Haste) {
        // the floor rings; the Violin goes on bowing
        if sp.plate.is_none() {
            sp.plate = Some(Plate {
                t0: t,
                until: t + dur,
                j: -1,
                fire_at: f64::MAX,
                mode: MODES[0],
            });
            f.ev("vl_plate_on", k as i64, vec![fv(dur)]);
        }
    } else if sp.mv.is_none() {
        let pick = |kind: &AbilityKind, codes: [&str; 3]| -> u8 {
            if std::mem::discriminant(kind) != std::mem::discriminant(&ab.kind) {
                return 0;
            }
            codes.iter().position(|c| has(f, c)).map_or(0, |i| i as u8 + 1)
        };
        let p = pick(&AbilityKind::Arc, ["BP1", "BP2", "BP3"]);
        let h = pick(&AbilityKind::Haste, ["BT1", "BT2", "BT3"]);
        let w = pick(&AbilityKind::Wave, ["BS1", "BS2", "BS3"]);
        let code = if p > 0 {
            p
        } else if h > 0 {
            3 + h
        } else {
            6 + w
        };
        sp.mv = Some(Mv::Pending { code });
        sp.dur = dur;
    }
    f.brain.violin2[k] = sp;
    true
}

/// The plan for move `code`, made when the Violin's body is free: the move, and where it walks to first.
fn plan(f: &Fight, k: usize, code: u8, dur: f64) -> (Option<Mv>, Option<V2>) {
    let t = f.t;
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let lim = lim(f);
    let (ax, side) = rope_behind(me, foe, lim);
    let along = clamp(me[1 - ax], -lim + 0.4, lim - 0.4);
    match code {
        1 => (
            Some(Mv::Sling {
                ph: 0,
                ax,
                side,
                t0: t,
                aim: [0.0; 2],
            }),
            None,
        ),
        2 => (
            Some(Mv::Volley {
                ph: 0,
                ax,
                side,
                at: along,
                t0: t,
                n: 0,
            }),
            Some(on_rope(ax, side, along, lim)),
        ),
        3 => {
            let (ax, side) = rope_nearest(me);
            let at = clamp(me[1 - ax], -lim + 0.3, lim - 0.3);
            (
                Some(Mv::Snap {
                    ph: 0,
                    ax,
                    side,
                    at,
                    t0: t,
                }),
                Some(on_rope(ax, side, at, lim)),
            )
        }
        4 => (
            Some(Mv::Trem {
                ph: 0,
                ax,
                side,
                t0: t,
                dur,
                c: along,
            }),
            Some(on_rope(ax, side, along, lim)),
        ),
        5 => {
            let legs = dstop_legs(me, foe, lim);
            (
                Some(Mv::DStop {
                    ph: 0,
                    round: 0,
                    until: t + dur + 0.5,
                    t0: t,
                    legs,
                }),
                Some(on_rope(legs[0].0, legs[0].1, legs[0].2, lim)),
            )
        }
        7 => {
            // the corner nearest it starts the lap
            let cs = corners(lim);
            let start = (0..4)
                .min_by(|&i, &j| geom::norm(geom::sub(cs[i], me)).total_cmp(&geom::norm(geom::sub(cs[j], me))))
                .unwrap_or(0);
            (
                Some(Mv::Lap {
                    ph: 0,
                    leg: 0,
                    t0: t,
                    start,
                }),
                Some(cs[start]),
            )
        }
        8 => {
            let at = clamp(me[1 - ax], -1.0, 1.0);
            (
                Some(Mv::Break {
                    ph: 0,
                    ax,
                    side,
                    at,
                    t0: t,
                }),
                Some(on_rope(ax, side, at, lim)),
            )
        }
        9 => {
            let s0 = if me[1 - ax] >= 0.0 { lim } else { -lim };
            (
                Some(Mv::Crush {
                    ph: 0,
                    ax,
                    side,
                    t0: t,
                    s0,
                }),
                Some(on_rope(ax, side, s0, lim)),
            )
        }
        _ => (None, None),
    }
}

/// The rope the double stop plays from the corner it picks: the corner near the Violin and far from the enemy, and
/// the two legs, the first toward the corner, the second away from it.
fn dstop_legs(me: V2, foe: V2, lim: f64) -> [(usize, f64, f64, f64); 2] {
    let cs = corners(lim);
    let c = cs
        .into_iter()
        .min_by(|p, q| {
            let sp = geom::norm(geom::sub(*p, me)) - geom::norm(geom::sub(*p, foe));
            let sq = geom::norm(geom::sub(*q, me)) - geom::norm(geom::sub(*q, foe));
            sp.total_cmp(&sq)
        })
        .unwrap_or(cs[0]);
    let (sx, sy) = (c[0].signum(), c[1].signum());
    let run = 3.0_f64.min(2.0 * lim);
    // rope x = sx (ax 0) runs along y; rope y = sy (ax 1) runs along x
    let a_leg = (0, sx, sy * lim - sy * run, sy * lim);
    let b_leg = (1, sy, sx * lim, sx * lim - sx * run);
    let a_start = on_rope(0, sx, a_leg.2, lim);
    let b_start = on_rope(1, sy, sx * lim - sx * run, lim);
    if geom::norm(geom::sub(a_start, me)) <= geom::norm(geom::sub(b_start, me)) {
        [a_leg, b_leg]
    } else {
        [
            (1, sy, sx * lim - sx * run, sx * lim),
            (0, sx, sy * lim, sy * lim - sy * run),
        ]
    }
}

fn stroke_ev(f: &mut Fight, k: usize, l: (usize, f64, f64, f64), dur: f64) {
    f.ev(
        "vl_stroke",
        k as i64,
        vec![iv(l.0 as i64), fv(l.1), fv(l.2), fv(l.3), fv(dur)],
    );
}

/// Where the Violin is on a leg `l` at `q` (0 to 1), scripted, with the bow along the rope.
fn ride(f: &mut Fight, k: usize, lab: &mut Lab, l: (usize, f64, f64, f64), q: f64, lim: f64, dur: f64) {
    let along = l.2 + (l.3 - l.2) * clamp(q, 0.0, 1.0);
    let b = &mut f.balls[k];
    b.p = on_rope(l.0, l.1, along, lim);
    let mut v = [0.0; 2];
    v[1 - l.0] = (l.3 - l.2).signum() * (l.3 - l.2).abs() / dur.max(1e-6);
    b.v = v;
    b.boost = 0.0;
    lab.th = if l.3 > l.2 { 0.0 } else { dmath::PI } + if l.0 == 0 { dmath::PI / 2.0 } else { 0.0 };
}

/// The string bites the enemy where the Violin bows it, on the sixteenth `tick`.
fn bite(f: &mut Fight, k: usize, l: (usize, f64, f64, f64), along: f64) {
    let o = 1 - k;
    if f.balls[o].held {
        return;
    }
    let a = f.rules.a;
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    let (lo, hi) = (l.2.min(along), l.2.max(along));
    let off = (foe[l.0] - l.1 * a).abs();
    let sd = foe[1 - l.0];
    if off < ro + 0.3 && sd > lo - ro && sd < hi + ro {
        f.damage(k, o, DMG_BITE, "string", foe, 0);
    }
}

/// The step, from the Violin's own (`BA1` on). `Some(pose)` while a move has its body: its own stroke waits.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64, lab: &mut Lab) -> Option<(i64, f64)> {
    if !on(f, k) {
        return None;
    }
    let mut sp = std::mem::take(&mut f.brain.violin2[k]);
    let o = 1 - k;
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let lim = lim(f);
    let k16 = (t / (beat / 4.0)).floor() as i64;
    let tick = k16 != sp.k16;
    sp.k16 = k16;
    let ro = radius(f, o);
    let r = f.rules.r;

    // ---- what runs on its own: the notes, the snap, the ringing floor, the meeting, the whips
    let mut keep = Vec::new();
    for mut nt in std::mem::take(&mut sp.notes) {
        nt.p = geom::add(nt.p, geom::scale(nt.v, dt));
        let foe = f.balls[o].p;
        if geom::norm(geom::sub(foe, nt.p)) < ro + NOTE_R && !f.balls[o].held {
            if f.damage(k, o, DMG_NOTE, "note", nt.p, 0) {
                f.knock(o, nt.v, 1.3);
            }
            f.ev("vl_note_hit", k as i64, vec![iv(nt.id), fv(nt.p[0]), fv(nt.p[1])]);
            continue;
        }
        if nt.p[0].abs() > a - NOTE_R || nt.p[1].abs() > a - NOTE_R {
            f.ev("vl_note_end", k as i64, vec![iv(nt.id), fv(nt.p[0]), fv(nt.p[1])]);
            continue;
        }
        keep.push(nt);
    }
    sp.notes = keep;

    if let Some(mut pl) = sp.pulse {
        let half = 4.0 * a;
        let d = ((t - pl.t0) * SNAP_SPEED).min(half);
        let foe = f.balls[o].p;
        let (fax, fside) = rope_nearest(foe);
        let fs = perim(fax, fside, foe[1 - fax], a);
        let off = a - foe[fax].abs();
        if !pl.hit && !f.balls[o].held && off < ro + SLAP_REACH {
            let step = d - pl.prev;
            let fwd = (fs - (pl.s0 + pl.prev)).rem_euclid(8.0 * a);
            let back = ((pl.s0 - pl.prev) - fs).rem_euclid(8.0 * a);
            if fwd <= step || back <= step {
                pl.hit = true;
                let mut inward = [0.0; 2];
                inward[fax] = -fside;
                if f.damage(k, o, DMG_SLAP, "slap", foe, 0) {
                    f.knock(o, inward, 2.6);
                }
                f.ev(
                    "vl_slap",
                    k as i64,
                    vec![fv(foe[0]), fv(foe[1]), iv(fax as i64), fv(fside)],
                );
            }
        }
        pl.prev = d;
        if d >= half {
            let (q, max, mside) = perim_pt(pl.s0 + half, a);
            f.ev("vl_snap_meet", k as i64, vec![fv(q[0]), fv(q[1])]);
            if !pl.hit && !f.balls[o].held && geom::norm(geom::sub(foe, q)) < 1.7 {
                let mut inward = [0.0; 2];
                inward[max] = -mside;
                if f.damage(k, o, DMG_SLAP, "slap", foe, 0) {
                    f.knock(o, inward, 2.6);
                }
                f.ev(
                    "vl_slap",
                    k as i64,
                    vec![fv(foe[0]), fv(foe[1]), iv(max as i64), fv(mside)],
                );
            }
            sp.pulse = None;
        } else {
            sp.pulse = Some(pl);
        }
    }

    if let Some(mut pl) = sp.plate {
        let j = ((t - pl.t0) / beat).floor() as i64;
        if j != pl.j && t < pl.until {
            pl.j = j;
            pl.mode = MODES[(j.max(0) as usize) % MODES.len()];
            pl.fire_at = pl.t0 + (j as f64 + 0.5) * beat;
            f.ev(
                "vl_plate",
                k as i64,
                vec![iv(pl.mode.0), iv(pl.mode.1), fv(pl.fire_at), fv(beat)],
            );
        }
        if t >= pl.fire_at {
            pl.fire_at = f64::MAX;
            let foe = f.balls[o].p;
            let amp = plate_amp(foe, pl.mode, a);
            f.ev("vl_plate_jump", k as i64, vec![iv(pl.mode.0), iv(pl.mode.1)]);
            if amp.abs() > PLATE_HOT && !f.balls[o].held {
                // thrown up the slope of the swing, away from the still line
                let e = 0.05;
                let gx = plate_amp([foe[0] + e, foe[1]], pl.mode, a).abs() - amp.abs();
                let gy = plate_amp([foe[0], foe[1] + e], pl.mode, a).abs() - amp.abs();
                let dir = if gx.abs() + gy.abs() > 1e-9 {
                    [gx, gy]
                } else {
                    geom::sub(foe, f.balls[k].p)
                };
                if f.damage(k, o, DMG_PLATE, "plate", foe, 0) {
                    f.knock(o, dir, 1.6);
                }
                f.ev("vl_plate_hit", k as i64, vec![fv(foe[0]), fv(foe[1])]);
            }
        }
        sp.plate = if t < pl.until + 0.5 * beat { Some(pl) } else { None };
        if sp.plate.is_none() {
            f.ev("vl_plate_off", k as i64, vec![]);
        }
    }

    if let Some(tm) = sp.meet {
        if t >= tm {
            sp.meet = None;
            let foe = f.balls[o].p;
            f.ev("vl_meet", k as i64, vec![fv(0.0), fv(0.0)]);
            if geom::norm(foe) < MEET_R + ro && !f.balls[o].held {
                let away = if geom::norm(foe) > 1e-6 {
                    foe
                } else {
                    geom::sub(foe, f.balls[k].p)
                };
                if f.damage(k, o, DMG_MEET, "wave", foe, 0) {
                    f.knock(o, away, 2.8);
                }
                f.ev("vl_meet_hit", k as i64, vec![fv(foe[0]), fv(foe[1])]);
            }
        }
    }

    if let Some(mut wh) = sp.whips {
        let age = t - wh.t0;
        if age <= 2.0 * WHIP_T {
            for (i, anchor) in [-a, a].into_iter().enumerate() {
                let (base, len, u) = whip(wh.ax, wh.side, wh.at, anchor, age, a);
                let swing = usize::from(age > WHIP_T);
                if wh.hit[i][swing] || wh.hits >= 2 || f.balls[o].held {
                    continue;
                }
                let foe = f.balls[o].p;
                let rel = geom::sub(foe, base);
                let along = clamp(geom::dot(rel, u), 0.0, len);
                let near = geom::add(base, geom::scale(u, along));
                if geom::norm(geom::sub(foe, near)) < ro + 0.14 {
                    wh.hit[i][swing] = true;
                    wh.hits += 1;
                    // the lash throws along the way the whip is going
                    let (_, _, u2) = whip(wh.ax, wh.side, wh.at, anchor, age + 0.02, a);
                    let push = geom::sub(u2, u);
                    let push = if geom::norm(push) > 1e-9 {
                        push
                    } else {
                        geom::sub(foe, base)
                    };
                    if f.damage(k, o, DMG_WHIP, "whip", foe, 0) {
                        f.knock(o, push, 2.6);
                    }
                    f.ev("vl_whip_hit", k as i64, vec![fv(foe[0]), fv(foe[1])]);
                }
            }
        } else if !wh.restrung && age > 2.0 * WHIP_T + 0.15 {
            wh.restrung = true;
            f.ev("vl_restring", k as i64, vec![iv(wh.ax as i64), fv(wh.side)]);
        }
        sp.whips = if age < 2.0 * WHIP_T + 0.6 { Some(wh) } else { None };
    }

    // ---- the move that has the body; it waits for a stroke under way to finish
    let Some(mv) = sp.mv else {
        f.brain.violin2[k] = sp;
        return None;
    };
    if lab.stroke.is_some() {
        f.brain.violin2[k] = sp;
        return None;
    }
    lab.goal = None;
    let mv = if let Mv::Pending { code } = mv {
        let (mv, goal) = plan(f, k, code, sp.dur);
        sp.goal = goal;
        sp.t_goal = t;
        match mv {
            Some(mv) => mv,
            None => {
                sp.mv = None;
                f.brain.violin2[k] = sp;
                return None;
            }
        }
    } else {
        mv
    };
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    // the walk to the start: done when it is there, or after a beat and a half
    let arrived = |sp: &Sp| {
        sp.goal
            .is_none_or(|g| geom::norm(geom::sub(g, me)) < 0.3 || t - sp.t_goal > 1.5 * beat)
    };
    let mut pose = (0_i64, 0.0_f64);
    let mut next: Option<Mv> = Some(mv);
    match mv {
        // ---- BP1 the slingshot
        Mv::Pending { .. } => {}
        Mv::Sling { ph, ax, side, t0, aim } => match ph {
            0 => {
                // the wind-up: its back to the rope, stepping off it for a run
                let wind = 0.5 * beat;
                if t - t0 < 1e-9 {
                    f.ev("vl_sling_wind", k as i64, vec![iv(ax as i64), fv(side), fv(wind)]);
                }
                let room = 1.5;
                let b = &mut f.balls[k];
                let want_ax = side * (lim - room);
                if (side * lim - b.p[ax]).abs() < room {
                    let step = 3.0 * dt;
                    b.p[ax] += clamp(want_ax - b.p[ax], -step, step);
                }
                b.v = [0.0; 2];
                lab.th = if ax == 0 {
                    if side > 0.0 { 0.0 } else { dmath::PI }
                } else if side > 0.0 {
                    dmath::PI / 2.0
                } else {
                    -dmath::PI / 2.0
                };
                pose = (7, clamp((t - t0) / wind, 0.0, 1.0));
                if t - t0 >= wind {
                    next = Some(Mv::Sling {
                        ph: 1,
                        ax,
                        side,
                        t0: t,
                        aim,
                    });
                }
            }
            1 => {
                // the run back into the rope
                let b = &mut f.balls[k];
                b.p[ax] += side * RUN_SPEED * dt;
                let mut v = [0.0; 2];
                v[ax] = side * RUN_SPEED;
                b.v = v;
                pose = (7, 1.0);
                if side * b.p[ax] >= lim || t - t0 > 1.0 {
                    b.p[ax] = side * lim;
                    let p = b.p;
                    // the rope catches it and gives (a rope event: the picture bows the rope) and fires it back
                    f.ev(
                        "rope",
                        k as i64,
                        vec![iv(ax as i64), iv(side as i64), fv(p[0]), fv(p[1]), fv(6.0)],
                    );
                    let secs = geom::norm(geom::sub(foe, p)) / SLING_SPEED;
                    let tgt = geom::add(foe, lead(f, p, o, secs));
                    let mut u = unit(geom::sub(tgt, p));
                    // never back into the rope it left
                    if u[ax] * side > -0.25 {
                        u[ax] = -side * 0.25;
                        u = unit(u);
                    }
                    f.ev(
                        "vl_sling",
                        k as i64,
                        vec![fv(p[0]), fv(p[1]), fv(u[0]), fv(u[1]), fv(SLING_SPEED)],
                    );
                    tells::publish(
                        f,
                        k,
                        Shape::Line {
                            p0: p,
                            u,
                            len: 2.0 * a,
                            half: r + 0.2,
                        },
                        t + 0.25,
                    );
                    lab.th = dmath::atan2(u[1], u[0]);
                    next = Some(Mv::Sling {
                        ph: 2,
                        ax,
                        side,
                        t0: t,
                        aim: u,
                    });
                }
            }
            _ => {
                // the flight
                let u = aim;
                let b = &mut f.balls[k];
                b.p = geom::add(b.p, geom::scale(u, SLING_SPEED * dt));
                b.v = geom::scale(u, SLING_SPEED);
                b.boost = 0.0;
                let p = b.p;
                lab.th = dmath::atan2(u[1], u[0]);
                pose = (7, 2.0);
                if geom::norm(geom::sub(foe, p)) < r + ro + 0.05 && !f.balls[o].held {
                    if f.damage(k, o, DMG_SLING, "sling", foe, 0) {
                        throw_to_rope(f, k, u, 3.2, DMG_SLING_ROPE);
                    }
                    f.ev("vl_sling_hit", k as i64, vec![fv(foe[0]), fv(foe[1])]);
                    let b = &mut f.balls[k];
                    b.v = geom::scale(u, -f.rules.v);
                    next = None;
                } else if p[0].abs() >= lim || p[1].abs() >= lim || t - t0 > 1.0 {
                    let b = &mut f.balls[k];
                    let (wax, wside) = if p[0].abs() - lim >= p[1].abs() - lim {
                        (0, p[0].signum())
                    } else {
                        (1, p[1].signum())
                    };
                    b.p = [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)];
                    let mut v = b.v;
                    v[wax] = -v[wax];
                    b.v = geom::scale(unit(v), f.rules.v);
                    let p = b.p;
                    f.ev(
                        "rope",
                        k as i64,
                        vec![iv(wax as i64), iv(wside as i64), fv(p[0]), fv(p[1]), fv(4.0)],
                    );
                    f.ev("vl_sling_land", k as i64, vec![fv(p[0]), fv(p[1])]);
                    next = None;
                }
            }
        },
        // ---- BP2 pizzicato volley
        Mv::Volley {
            ph,
            ax,
            side,
            at,
            t0,
            n,
        } => {
            if ph == 0 {
                if arrived(&sp) {
                    let gap = 0.5 * beat;
                    f.ev("vl_volley", k as i64, vec![iv(ax as i64), fv(side), fv(at), fv(gap)]);
                    next = Some(Mv::Volley {
                        ph: 1,
                        ax,
                        side,
                        at,
                        t0: t,
                        n: 0,
                    });
                    sp.goal = None;
                }
            } else {
                let gap = 0.5 * beat;
                let along_of = |i: i64| clamp(at + (i as f64 - 2.0) * 0.3, -lim, lim);
                let q = clamp((t - t0) / gap, 0.0, 4.0);
                let i0 = q.floor() as i64;
                let fr = q - i0 as f64;
                let along = along_of(i0) + (along_of((i0 + 1).min(4)) - along_of(i0)) * fr;
                let b = &mut f.balls[k];
                b.p = on_rope(ax, side, along, lim);
                b.v = [0.0; 2];
                let to = geom::sub(foe, b.p);
                lab.th = dmath::atan2(to[1], to[0]);
                pose = (8, q);
                let mut n = n;
                if n < 5 && t - t0 >= n as f64 * gap - 1e-9 {
                    let al = along_of(n);
                    let mut contact = [0.0; 2];
                    contact[ax] = side * a;
                    contact[1 - ax] = al;
                    f.ev(
                        "vl_pluck",
                        k as i64,
                        vec![iv(n), fv(contact[0]), fv(contact[1]), iv(ax as i64), fv(side)],
                    );
                    let mut start = contact;
                    start[ax] = side * (a - 0.25);
                    let secs = geom::norm(geom::sub(foe, start)) / NOTE_SPEED;
                    let tgt = geom::add(foe, lead(f, start, o, secs));
                    let base = dmath::atan2(tgt[1] - start[1], tgt[0] - start[0]);
                    let th = base + (n as f64 - 2.0) * 0.06;
                    let v = [dmath::cos(th) * NOTE_SPEED, dmath::sin(th) * NOTE_SPEED];
                    sp.next_id += 1;
                    let id = sp.next_id;
                    sp.notes.push(Note { id, p: start, v });
                    f.ev(
                        "vl_note",
                        k as i64,
                        vec![iv(id), fv(start[0]), fv(start[1]), fv(v[0]), fv(v[1])],
                    );
                    n += 1;
                }
                next = if n >= 5 && t - t0 > 4.5 * gap {
                    None
                } else {
                    Some(Mv::Volley {
                        ph: 1,
                        ax,
                        side,
                        at,
                        t0,
                        n,
                    })
                };
            }
        }
        // ---- BP3 the snap
        Mv::Snap { ph, ax, side, at, t0 } => {
            if ph == 0 {
                if arrived(&sp) {
                    let wind = 0.5 * beat;
                    f.ev(
                        "vl_snap_wind",
                        k as i64,
                        vec![iv(ax as i64), fv(side), fv(at), fv(wind)],
                    );
                    next = Some(Mv::Snap {
                        ph: 1,
                        ax,
                        side,
                        at,
                        t0: t,
                    });
                    sp.goal = None;
                }
            } else {
                let wind = 0.5 * beat;
                let b = &mut f.balls[k];
                b.p = on_rope(ax, side, at, lim);
                b.v = [0.0; 2];
                let mut inward = [0.0; 2];
                inward[ax] = -side;
                lab.th = dmath::atan2(inward[1], inward[0]);
                pose = (8, clamp((t - t0) / wind, 0.0, 1.0));
                if t - t0 >= wind {
                    let s0 = perim(ax, side, at, a);
                    f.ev("vl_snap", k as i64, vec![fv(s0), fv(SNAP_SPEED)]);
                    sp.pulse = Some(Pulse {
                        s0,
                        t0: t,
                        prev: 0.0,
                        hit: false,
                    });
                    next = None;
                }
            }
        }
        // ---- BT1 tremolo storm
        Mv::Trem {
            ph,
            ax,
            side,
            t0,
            dur,
            c,
        } => {
            if ph == 0 {
                if arrived(&sp) {
                    let c = clamp(me[1 - ax], -lim + 0.4, lim - 0.4);
                    f.ev("vl_trem", k as i64, vec![iv(ax as i64), fv(side), fv(c), fv(dur)]);
                    next = Some(Mv::Trem {
                        ph: 1,
                        ax,
                        side,
                        t0: t,
                        dur,
                        c,
                    });
                    sp.goal = None;
                }
            } else {
                // the stretch it saws follows the enemy along the rope
                let want_c = clamp(foe[1 - ax], -lim + 0.4, lim - 0.4);
                let c = c + clamp(want_c - c, -2.4 * dt, 2.4 * dt);
                let saw = 0.22 * dmath::sin(dmath::TAU * (t - t0) * 4.0 / beat);
                let along = c + saw;
                let b = &mut f.balls[k];
                b.p = on_rope(ax, side, along, lim);
                b.v = [0.0; 2];
                b.boost = 0.0;
                lab.th = if ax == 0 { dmath::PI / 2.0 } else { 0.0 };
                pose = (9, saw / 0.22);
                if tick {
                    launch(
                        f,
                        k,
                        lab,
                        ax,
                        side,
                        c - TREM_HALF,
                        c + TREM_HALF,
                        TREM_SPEED,
                        DMG_TREM,
                        1,
                    );
                    if k16 % 2 == 0 {
                        bite(f, k, (ax, side, c - 0.3, c + 0.3), c + 0.3);
                    }
                }
                if t - t0 >= dur {
                    f.ev("vl_trem_end", k as i64, vec![]);
                    next = None;
                } else {
                    next = Some(Mv::Trem {
                        ph: 1,
                        ax,
                        side,
                        t0,
                        dur,
                        c,
                    });
                }
            }
        }
        // ---- BT2 double stop
        Mv::DStop {
            ph,
            round,
            until,
            t0,
            legs,
        } => match ph {
            0 => {
                if sp.goal.is_none() {
                    // the second round: a new corner
                    let legs = dstop_legs(me, foe, lim);
                    sp.goal = Some(on_rope(legs[0].0, legs[0].1, legs[0].2, lim));
                    sp.t_goal = t;
                    next = Some(Mv::DStop {
                        ph: 0,
                        round,
                        until,
                        t0,
                        legs,
                    });
                } else if arrived(&sp) {
                    sp.goal = None;
                    let dur = 0.6 * beat;
                    stroke_ev(f, k, legs[0], dur);
                    next = Some(Mv::DStop {
                        ph: 1,
                        round,
                        until,
                        t0: t,
                        legs,
                    });
                }
            }
            1 | 2 => {
                let dur = 0.6 * beat;
                let l = legs[(ph - 1) as usize];
                let q = (t - t0) / dur;
                ride(f, k, lab, l, q, lim, dur);
                pose = (1, clamp(q, 0.0, 1.0));
                if tick && k16 % 2 == 0 {
                    let along = l.2 + (l.3 - l.2) * clamp(q, 0.0, 1.0);
                    bite(f, k, l, along);
                }
                if q >= 1.0 {
                    if ph == 1 {
                        let c = on_rope(l.0, l.1, l.3, lim);
                        f.ev("vl_dstop", k as i64, vec![fv(c[0]), fv(c[1])]);
                        stroke_ev(f, k, legs[1], dur);
                        next = Some(Mv::DStop {
                            ph: 2,
                            round,
                            until,
                            t0: t,
                            legs,
                        });
                    } else {
                        // both notes leave at once
                        for l in legs {
                            let (lo, hi) = (l.2.min(l.3), l.2.max(l.3));
                            launch(f, k, lab, l.0, l.1, lo, hi, violin::WAVE_SPEED, DMG_DSTOP, 0);
                        }
                        next = if round == 0 && t + 1.5 * beat < until {
                            Some(Mv::DStop {
                                ph: 0,
                                round: 1,
                                until,
                                t0: t,
                                legs,
                            })
                        } else {
                            None
                        };
                    }
                }
            }
            _ => next = None,
        },
        // ---- BS1 all four strings
        Mv::Lap { ph, leg: i, t0, start } => {
            if ph == 0 {
                if arrived(&sp) {
                    sp.goal = None;
                    let dur = 0.75 * beat;
                    f.ev("vl_lap", k as i64, vec![iv(start as i64), fv(4.0 * dur)]);
                    stroke_ev(f, k, leg(start, lim), dur);
                    next = Some(Mv::Lap {
                        ph: 1,
                        leg: 0,
                        t0: t,
                        start,
                    });
                }
            } else {
                let dur = 0.75 * beat;
                let l = leg(start + i, lim);
                let q = (t - t0) / dur;
                ride(f, k, lab, l, q, lim, dur);
                pose = (1, clamp(q, 0.0, 1.0));
                if tick && k16 % 2 == 0 {
                    let along = l.2 + (l.3 - l.2) * clamp(q, 0.0, 1.0);
                    bite(f, k, l, along);
                }
                if q >= 1.0 {
                    if i < 3 {
                        stroke_ev(f, k, leg(start + i + 1, lim), dur);
                        next = Some(Mv::Lap {
                            ph: 1,
                            leg: i + 1,
                            t0: t,
                            start,
                        });
                    } else {
                        for j in 0..4 {
                            let l = leg(j, lim);
                            launch(f, k, lab, l.0, l.1, -a, a, LAP_SPEED, DMG_LAP, 2);
                        }
                        let tm = t + a / LAP_SPEED;
                        sp.meet = Some(tm);
                        f.ev("vl_close", k as i64, vec![fv(tm)]);
                        next = None;
                    }
                }
            }
        }
        // ---- BS2 the string snaps
        Mv::Break { ph, ax, side, at, t0 } => match ph {
            0 => {
                if arrived(&sp) {
                    sp.goal = None;
                    let dur = beat;
                    f.ev("vl_crush", k as i64, vec![iv(ax as i64), fv(side), fv(at), fv(dur)]);
                    next = Some(Mv::Break {
                        ph: 1,
                        ax,
                        side,
                        at,
                        t0: t,
                    });
                }
            }
            1 => {
                let dur = beat;
                let saw = 0.14 * dmath::sin(dmath::TAU * (t - t0) * 3.0 / beat);
                let b = &mut f.balls[k];
                b.p = on_rope(ax, side, at + saw, lim);
                b.v = [0.0; 2];
                lab.th = if ax == 0 { dmath::PI / 2.0 } else { 0.0 };
                pose = (9, saw / 0.14);
                if tick && k16 % 2 == 0 {
                    bite(f, k, (ax, side, at - 0.4, at + 0.4), at + 0.4);
                }
                if t - t0 >= dur {
                    f.ev("vl_break", k as i64, vec![iv(ax as i64), fv(side), fv(at)]);
                    sp.whips = Some(Whips {
                        ax,
                        side,
                        at,
                        t0: t,
                        hit: [[false; 2]; 2],
                        hits: 0,
                        restrung: false,
                    });
                    next = Some(Mv::Break {
                        ph: 2,
                        ax,
                        side,
                        at,
                        t0: t,
                    });
                }
            }
            _ => {
                // it holds on while the ends lash
                let b = &mut f.balls[k];
                b.p = on_rope(ax, side, at, lim);
                b.v = [0.0; 2];
                pose = (0, 0.0);
                if t - t0 >= 2.0 * WHIP_T {
                    next = None;
                }
            }
        },
        // ---- BS3 the crushing bow
        Mv::Crush { ph, ax, side, t0, s0 } => {
            if ph == 0 {
                if arrived(&sp) {
                    sp.goal = None;
                    let dur = 2.0 * beat;
                    let s0 = clamp(me[1 - ax], -lim, lim);
                    let s1 = -s0.signum() * lim;
                    f.ev("vl_press", k as i64, vec![iv(ax as i64), fv(side), fv(dur)]);
                    stroke_ev(f, k, (ax, side, s0, s1), dur);
                    next = Some(Mv::Crush {
                        ph: 1,
                        ax,
                        side,
                        t0: t,
                        s0,
                    });
                }
            } else {
                let dur = 2.0 * beat;
                let s1 = -s0.signum() * lim;
                let l = (ax, side, s0, s1);
                let q = (t - t0) / dur;
                ride(f, k, lab, l, q, lim, dur);
                pose = (1, clamp(q, 0.0, 1.0));
                if tick && k16 % 2 == 0 {
                    let along = s0 + (s1 - s0) * clamp(q, 0.0, 1.0);
                    bite(f, k, l, along);
                }
                if q >= 1.0 {
                    launch(f, k, lab, ax, side, -a, a, CRUSH_SPEED, DMG_CRUSH, 3);
                    next = None;
                }
            }
        }
    }
    if next.is_none() {
        lab.next = t + 0.5 * beat;
        sp.goal = None;
    }
    sp.mv = next;
    f.brain.violin2[k] = sp;
    Some(pose)
}

/// A broken end of the rope, `age` after the snap: where it is fixed (the corner at `anchor` along the rope), how
/// long it is, and which way it points. It swings `WHIP_SWING` into the ring and back.
pub fn whip(ax: usize, side: f64, at: f64, anchor: f64, age: f64, a: f64) -> (V2, f64, V2) {
    let mut base = [0.0; 2];
    base[ax] = side * a;
    base[1 - ax] = anchor;
    let len = (at - anchor).abs();
    let mut along = [0.0; 2];
    along[1 - ax] = (at - anchor).signum();
    let mut inward = [0.0; 2];
    inward[ax] = -side;
    let ease = |x: f64| {
        let x = clamp(x, 0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let phi = if age < WHIP_T {
        WHIP_SWING * ease(age / WHIP_T)
    } else {
        WHIP_SWING * (1.0 - ease((age - WHIP_T) / WHIP_T))
    };
    let u = geom::add(
        geom::scale(along, dmath::cos(phi)),
        geom::scale(inward, dmath::sin(phi)),
    );
    (base, len, u)
}

/// How it moves while a move has its body.
pub fn want(f: &Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let sp = &f.brain.violin2[k];
    let mv = sp.mv?;
    if f.brain.violin[k].stroke.is_some() {
        return None;
    }
    let stand = Want {
        dir: v.u,
        pace: 0.0,
        turn: 720.0,
        accel: 30.0,
        ropes: true,
    };
    if let Some(g) = sp.goal {
        let d = geom::sub(g, v.me);
        let fast = matches!(mv, Mv::Lap { .. } | Mv::DStop { .. });
        return Some(Want {
            dir: unit(d),
            pace: clamp(geom::norm(d) / 0.5, 0.3, if fast { 1.6 } else { 1.3 }),
            turn: 540.0,
            accel: 16.0,
            ropes: false,
        });
    }
    Some(stand)
}
