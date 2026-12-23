#![allow(clippy::collapsible_if, clippy::too_many_lines)]
//! The VIOLIN's three specials in its second form, built on the rope bowing (see [`super`]).
//!
//! - **PIZZICATO, the slingshot**: it turns its back, runs into the rope behind it, and the rope catches it and
//!   fires it at the enemy at 12 units a second. A hit rams for 80 and throws the enemy into the ropes (30 more if
//!   they hit one). The run-up is a beat of warning, and the line is set the moment the rope lets go.
//! - **TREMOLO, the tremolo storm**: for its length it saws a short stretch of rope sixteen times a beat; every stroke
//!   peels off a narrow ripple, 8 each with a light push. It slides along the rope to keep level with the enemy.
//! - **SCREECH, all four strings** (the low-HP move): it runs to the nearest corner and rides one lap of the ring on
//!   the bow in three beats, each rope a string. When the lap closes, all four ropes sound at once: four walls close
//!   on the middle, 50 each, and where they meet they clash for 60 more.
//!
//! Events: `vl_sling_wind` (axis, side, seconds), `rope`, `vl_sling` (x, z, heading x, z, speed), `vl_sling_hit`
//! (x, z), `vl_sling_land` (x, z); `vl_trem` (axis, side, centre, seconds), `vl_trem_end`; `vl_lap` (the corner it
//! starts from, seconds), `vl_stroke`, `vl_close` (when the walls meet), `vl_meet` (x, z), `vl_meet_hit` (x, z).
//! Hits: `sling`, `string`, `wave`; the slingshot's rope counts as the flick's (`flick_rope`). The numbers above are
//! before the re-balance ([`super::TUNE`]).

use bf_core::dmath;

use super::super::blocks::View;
use super::super::tells::{self, Shape};
use super::super::{Want, clamp, lead, unit};
use super::{State as Lab, TUNE, fv, iv, launch, on, throw_to_rope};
use crate::abilities;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

/// Damage, in points of 100 (a fight of 1000 shows ten times these).
const DMG_SLING: f64 = 8.0 * TUNE;
const DMG_SLING_ROPE: f64 = 3.0 * TUNE;
const DMG_TREM: f64 = 0.8 * TUNE;
const DMG_LAP: f64 = 5.0 * TUNE;
const DMG_MEET: f64 = 6.0 * TUNE;
const DMG_BITE: f64 = 1.4 * TUNE;

/// PIZZICATO: the run back into the rope, and the flight out of it.
const RUN_SPEED: f64 = 8.0;
pub const SLING_SPEED: f64 = 12.0;
/// TREMOLO: the ripples.
pub const TREM_SPEED: f64 = 6.5;
const TREM_HALF: f64 = 0.75;
/// SCREECH: the four waves' speed, and how close to the middle their meeting reaches.
pub const LAP_SPEED: f64 = 3.6;
const MEET_R: f64 = 1.2;

/// A move that has the Violin's body. `ph` 0 is the walk to where it starts.
#[derive(Clone, Copy, Debug)]
enum Mv {
    /// Fired, waiting for the body: `code` 1 PIZZICATO, 4 TREMOLO, 7 SCREECH.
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
    Trem {
        ph: u8,
        ax: usize,
        side: f64,
        t0: f64,
        dur: f64,
        c: f64,
    },
    Lap {
        ph: u8,
        leg: usize,
        t0: f64,
        start: usize,
    },
}

/// One VIOLIN's specials.
#[derive(Clone, Debug, Default)]
pub struct Sp {
    mv: Option<Mv>,
    goal: Option<V2>,
    t_goal: f64,
    k16: i64,
    meet: Option<f64>,
    dur: f64,
}

impl Sp {
    /// A special has the body, or waits for it: another cannot start until it is done.
    pub(crate) fn going(&self) -> bool {
        self.mv.is_some()
    }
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

/// Starts the special (the form's `fire` checked it takes it).
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    let mut sp = std::mem::take(&mut f.brain.violin_sp[k]);
    let dur = if matches!(ab.kind, AbilityKind::Haste) {
        abilities::ab_dur(f, ab)
    } else {
        3.0
    };
    if sp.mv.is_none() {
        let code = match ab.kind {
            AbilityKind::Arc => 1,
            AbilityKind::Haste => 4,
            _ => 7,
        };
        sp.mv = Some(Mv::Pending { code });
        sp.dur = dur;
    }
    f.brain.violin_sp[k] = sp;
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
        _ => (None, None),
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

/// The step, from the Violin's own . `Some(pose)` while a move has its body: its own stroke waits.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64, lab: &mut Lab) -> Option<(i64, f64)> {
    if !on(f, k) {
        return None;
    }
    let mut sp = std::mem::take(&mut f.brain.violin_sp[k]);
    let o = 1 - k;
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let lim = lim(f);
    let k16 = (t / (beat / 4.0)).floor() as i64;
    let tick = k16 != sp.k16;
    sp.k16 = k16;
    let ro = radius(f, o);
    let r = f.rules.r;

    // ---- what runs on its own: SCREECH's meeting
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

    // ---- the move that has the body; it waits for a stroke under way to finish
    let Some(mv) = sp.mv else {
        f.brain.violin_sp[k] = sp;
        return None;
    };
    if lab.stroke.is_some() {
        f.brain.violin_sp[k] = sp;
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
                f.brain.violin_sp[k] = sp;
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
    }
    if next.is_none() {
        lab.next = t + 0.5 * beat;
        sp.goal = None;
    }
    sp.mv = next;
    f.brain.violin_sp[k] = sp;
    Some(pose)
}

/// How it moves while a move has its body.
pub fn want(f: &Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let sp = &f.brain.violin_sp[k];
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
        let fast = matches!(mv, Mv::Lap { .. });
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
