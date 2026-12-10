//! ALTO SAX's second special (its level 3 slot, today ALTISSIMO), try-out AU13, Satellite: Aedan's pick from the
//! ascension variations (AT30). It rises off the floor, circles the ring high over the ropes like a satellite and
//! pours a column of light down on them from wherever it is: the column's foot chases them and burns on every 16th,
//! and thumps on every beat. Then it flies to a spot clear of them and drops, with a ring of force out from where it
//! lands. While it is up it is airborne: nothing clashes with it, and this step flies it.
//!
//! It runs when the fight's `lab` rule names `AU13` (or a themed `AU13S` satellite, `AU13M` moon, `AU13D` drone,
//! `AU13P` planetarium) beside the standard attack's code; the theme is the picture's only.
//!
//! Events: `au_sat` (its timetable), `au_col` (30 a second: where it is and the column's foot), `au_burn` (a 16th's
//! burn caught them), `au_pulse` (a beat's thump), `au_land` (it lands).

use super::{fv, iv};
use crate::brain::{clamp, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};
use bf_core::dmath;

/// Damage, in points of 100.
const DMG_BURN: f64 = 0.7;
const DMG_PULSE: f64 = 2.2;
const DMG_LAND: f64 = 8.0;
/// The column's foot: its radius and how fast it chases them (units a beat).
const COL_R: f64 = 0.55;
const CHASE: f64 = 1.45;
/// How high it flies, and how fast it circles (radians a beat).
pub const LIFT: f64 = 2.5;
const OMEGA: f64 = 0.9;
/// The landing ring's reach, and how far clear of them it lands.
const LAND_R: f64 = 2.3;
const CLEAR: f64 = 2.3;
/// In beats from the start: up, the column on and off, the orbit's end, down, the end.
const RISE: f64 = 1.0;
const COL0: f64 = 1.5;
const COL1: f64 = 6.75;
const ORB1: f64 = 7.0;
const DOWN0: f64 = 7.25;
const LAND: f64 = 8.0;
const END: f64 = 8.75;

#[derive(Clone, Debug, Default)]
pub struct Sat {
    pub on: bool,
    t0: f64,
    p0: V2,
    th0: f64,
    turn: f64,
    ro: f64,
    foot: V2,
    home: Option<(V2, V2)>,
    landed: bool,
    k16: i64,
    t_fx: f64,
}

/// This fight's theme for the satellite, if its `lab` rule names it.
pub fn theme(f: &Fight) -> Option<i64> {
    f.rules.lab.iter().find_map(|c| match c.as_str() {
        "AU13" | "AU13S" => Some(0),
        "AU13M" => Some(1),
        "AU13D" => Some(2),
        "AU13P" => Some(3),
        _ => None,
    })
}

/// Whether the try-out takes this special.
pub fn takes(f: &Fight, k: usize, kind: &AbilityKind) -> bool {
    super::on(f, k) && matches!(kind, AbilityKind::Altissimo) && theme(f).is_some()
}

fn ring_pt(ro: f64, th: f64) -> V2 {
    [ro * dmath::cos(th), ro * dmath::sin(th)]
}

/// The special fires: it starts to rise. False when this try-out does not take it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !takes(f, k, &ab.kind) {
        return false;
    }
    if f.brain.alto[k].sat.on {
        return true;
    }
    let o = 1 - k;
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    // the orbit runs just outside the ropes' line, so from the camera it is over the ring's edge, never over them
    let ro = a + 0.1;
    // up from where it stands, round the way that passes over them first
    let th0 = if geom::norm(me) > 0.3 {
        dmath::atan2(me[1], me[0])
    } else {
        dmath::atan2(-foe[1], -foe[0])
    };
    let th_f = dmath::atan2(foe[1], foe[0]);
    let turn = if geom::wrap(th_f - th0) >= 0.0 { 1.0 } else { -1.0 };
    let theme = theme(f).unwrap_or(0);
    f.ev(
        "au_sat",
        k as i64,
        vec![
            iv(theme),
            fv(t + RISE * beat),
            fv(t + COL0 * beat),
            fv(t + COL1 * beat),
            fv(t + ORB1 * beat),
            fv(t + DOWN0 * beat),
            fv(t + LAND * beat),
            fv(t + END * beat),
            fv(LIFT),
            fv(COL_R),
            fv(ro),
        ],
    );
    f.balls[k].air = true;
    f.brain.alto[k].sat = Sat {
        on: true,
        t0: t,
        p0: me,
        th0,
        turn,
        ro,
        foot: geom::add(me, geom::scale(geom::sub(foe, me), 0.5)),
        home: None,
        landed: false,
        k16: -1,
        t_fx: t,
    };
    true
}

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = clamp((x - a) / (b - a), 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The satellite's step: flies it, runs the column, lands it. Returns where it looks (the column's foot), or None
/// when nothing is running.
pub fn step(f: &mut Fight, k: usize, sat: &mut Sat, dt: f64) -> Option<V2> {
    if !sat.on {
        return None;
    }
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let foe = f.balls[o].p;
    let ro = radius(f, o);
    let held = f.balls[o].held;
    let u = (t - sat.t0) / beat;
    let k16 = (t / (beat / 4.0)).floor() as i64;
    let tick = k16 != sat.k16;
    sat.k16 = k16;
    let orbit = |v: f64| ring_pt(sat.ro, sat.th0 + sat.turn * OMEGA * (v - RISE).max(0.0));
    // ---- where it is: up onto the orbit, round it, then over to a spot clear of them and down
    let p = if u < RISE {
        let s = ss(0.0, RISE, u);
        geom::add(sat.p0, geom::scale(geom::sub(orbit(RISE), sat.p0), s))
    } else if u < ORB1 {
        orbit(u)
    } else {
        let lim = f.rules.a - radius(f, k) - 0.3;
        let (from, to) = *sat.home.get_or_insert_with(|| {
            let from = orbit(ORB1);
            let th = dmath::atan2(from[1], from[0]);
            let mut best: Option<(f64, V2)> = None;
            for j in 0..25 {
                let a = th + (j as f64 - 12.0) * 0.12;
                let q = ring_pt(lim, a);
                let dq = geom::norm(geom::sub(q, foe));
                let cost = geom::norm(geom::sub(q, from)) + if dq < CLEAR { 10.0 + (CLEAR - dq) } else { 0.0 };
                if best.is_none_or(|b| cost < b.0) {
                    best = Some((cost, q));
                }
            }
            (from, best.map_or(from, |b| b.1))
        });
        let s = ss(ORB1, LAND - 0.15, u);
        geom::add(from, geom::scale(geom::sub(to, from), s))
    };
    if !sat.landed {
        let b = &mut f.balls[k];
        let d = geom::sub(p, b.p);
        if geom::norm(d) > 1e-6 {
            b.v = geom::scale(unit(d), f.rules.v);
        }
        b.p = p;
    }
    let mut look = None;
    // ---- the column: its foot chases them, burns on every 16th, thumps on every beat
    if (COL0..COL1).contains(&u) {
        let to = geom::sub(foe, sat.foot);
        let n = geom::norm(to);
        let step = CHASE / beat * dt;
        sat.foot = if n <= step {
            foe
        } else {
            geom::add(sat.foot, geom::scale(to, step / n))
        };
        look = Some(sat.foot);
        if tick {
            let near = geom::norm(geom::sub(foe, sat.foot)) < COL_R + ro && !held;
            if near && f.damage(k, o, DMG_BURN, "column", foe, 0) {
                f.ev("au_burn", k as i64, vec![fv(foe[0]), fv(foe[1])]);
            }
            if k16.rem_euclid(4) == 0 {
                let hit = near && f.damage(k, o, DMG_PULSE, "pulse", foe, 0);
                if hit {
                    let away = geom::sub(foe, sat.foot);
                    let nd = geom::norm(away);
                    let dir = if nd > 1e-6 {
                        geom::scale(away, 1.0 / nd)
                    } else {
                        unit(geom::sub(foe, p))
                    };
                    f.knock(o, dir, 1.3);
                }
                f.ev(
                    "au_pulse",
                    k as i64,
                    vec![fv(sat.foot[0]), fv(sat.foot[1]), iv(i64::from(hit))],
                );
            }
        }
    } else if u < COL0 {
        // the foot waits under them, out of sight, until the column comes on
        sat.foot = geom::add(sat.foot, geom::scale(geom::sub(foe, sat.foot), 0.05));
    }
    if t >= sat.t_fx {
        sat.t_fx = t + 1.0 / 30.0 - 1e-9;
        f.ev(
            "au_col",
            k as i64,
            vec![fv(p[0]), fv(p[1]), fv(sat.foot[0]), fv(sat.foot[1])],
        );
    }
    // ---- it lands: a ring of force out from where it drops
    if !sat.landed && u >= LAND {
        sat.landed = true;
        f.balls[k].air = false;
        let gap = geom::norm(geom::sub(foe, p));
        let hit = !held && gap < LAND_R + ro;
        if hit && f.damage(k, o, DMG_LAND, "landing", foe, 0) {
            let dir = if gap > 1e-6 {
                geom::scale(geom::sub(foe, p), 1.0 / gap)
            } else {
                [1.0, 0.0]
            };
            f.knock(o, dir, 2.2);
            let b = &mut f.balls[o];
            b.stun = b.stun.max(0.5 * beat);
        }
        f.ev("au_land", k as i64, vec![fv(p[0]), fv(p[1]), iv(i64::from(hit))]);
        look = Some(foe);
    }
    if u >= END {
        sat.on = false;
    }
    look
}
