//! The BASS TRUMPET's low special on the try-out workbench, SPLITTING THE ANVIL (try-out AV1, "three cracks", a
//! variation on LW14): once it has its feet again after the hit that brought it this low (at most [`WAIT_MAX`]
//! seconds), a giant anvil drops in front of it, between it and the enemy ([`AHEAD`]), and it stands at
//! the anvil while its blade whirls up to full speed; the first time the spinning blade comes round to the anvil
//! after it has landed, that one blow splits it (and the blade bounces back the other way, as off the enemy). Three
//! equal cracks of fire run out from the split anvil toward the enemy, fanned [`FAN`] apart, and [`CRACK`] beats
//! later each bursts at its end: the middle one, aimed where they will be, first and biggest, a hit that throws them
//! (always flying, so a rope they reach is a slam); the two side ones, smaller, a moment after ([`SIDE_LAG`]). One
//! burst at most lands. Until the blow the blade neither throws nor cuts; after it, it is free again and the horn
//! goes back to its footwork. While the anvil is under way its other specials wait, and it waits for them.
//!
//! Events: `ba_drop` (anvil x, z, way x, z, seconds it falls, theme) when it starts; `ba_land` (x, z, theme) as it
//! lands; `ba_split` (anvil x, z, the
//! three crack ends x, z: middle, left, right, seconds the cracks run, theme) at the blow; `ba_burst` (x, z, which
//! (0 middle, 1 left, 2 right), whether it landed, theme) at each crack's end; `ba_end`. Hits: `anvil`. The theme
//! is the picture's only (0 ember, 1 black iron, 2 gold, 3 ice), from the pair rule `lab` (`AV1E`, `AV1B`, `AV1G`,
//! `AV1I`; ember when none).

use super::super::tells::{self, Shape};
use super::super::{clamp, unit};
use super::{Phase as Blade, SPIN, State, ang, dirv, fv, iv, spin_from, spin_now};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The special's name, as the roster gives it to the low slot.
pub const NAME: &str = "SPLITTING THE ANVIL";
/// How far in front of it (toward the enemy) the anvil lands, from its centre; how far from the anvil's middle its
/// landing shoves an enemy standing there (a shove, no damage), and how hard.
pub const AHEAD: f64 = 1.4;
const SHOVE: f64 = 1.0;
const SHOVE_K: f64 = 0.7;
/// Seconds the anvil takes to fall.
pub const DROP: f64 = 0.45;
/// The longest the anvil waits for it to stop flying (seconds).
const WAIT_MAX: f64 = 1.5;
/// After it lands, the soonest the blow comes (seconds); the latest, in beats after the anvil landed.
const SETTLE: f64 = 0.1;
const BLOW_MAX: f64 = 3.0;
/// The farthest from the anvil's middle it can be for its spinning blade to strike it.
const REACH: f64 = 2.2;
/// How far apart (radians) the side cracks fan from the middle one.
pub const FAN: f64 = 0.42;
/// Beats the cracks take to run to their ends (a crack that took a whole beat gave nearly everyone time to step
/// out of its burst).
const CRACK: f64 = 0.5;
/// Seconds after the cracks reach their ends each one bursts: the middle, the left, the right.
pub const SIDE_LAG: [f64; 3] = [0.0, 0.08, 0.16];
/// Each burst's reach from its middle (the enemy's centre within it and half its body), its damage and its knock.
pub const BURST_R: [f64; 3] = [1.15, 0.9, 0.9];
const DMG: [f64; 3] = [18.0, 7.0, 7.0];
const KNOCK: [f64; 3] = [1.6, 1.0, 1.0];
/// The shortest and longest a crack runs.
const LEN_MIN: f64 = 2.0;
const LEN_MAX: f64 = 6.0;
/// How much of the enemy's way over the cracks' run the middle crack aims ahead.
const LEAD: f64 = 0.7;

/// An anvil under way.
#[derive(Clone, Copy, Debug, Default)]
pub struct Anvil {
    /// Waiting for it to stop flying before the anvil falls (since `t0`).
    waiting: bool,
    /// When it began to fall, where it lands, and the way it faces (toward them as it fell).
    t0: f64,
    at: V2,
    way: V2,
    theme: i64,
    /// The blow: when, the crack ends (middle, left, right), and seconds the cracks run.
    t_split: Option<f64>,
    ends: [V2; 3],
    crack: f64,
    /// Whether it has landed; which bursts have come, and whether one landed.
    down: bool,
    done: [bool; 3],
    hit: bool,
}

/// The picture's theme for the anvil, from the pair rule `lab`.
fn theme(f: &Fight) -> i64 {
    let has = |c: &str| super::super::lab::has(f, c);
    if has("AV1B") {
        1
    } else if has("AV1G") {
        2
    } else if has("AV1I") {
        3
    } else {
        0
    }
}

/// `p` held inside the square of half-size `lim`.
fn inside(p: V2, lim: f64) -> V2 {
    [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
}

/// Starts the anvil: it falls in front of it, and the blade whirls up to full speed.
pub fn start(f: &mut Fight, k: usize) {
    // the hit that brought it this low has usually sent it flying: the anvil waits until it has its feet again
    f.brain.btrumpet[k].anvil = Some(Anvil {
        t0: f.t,
        waiting: true,
        ..Anvil::default()
    });
}

/// The anvil falls, in front of where it stands now, toward the enemy; the blade whirls up to full speed.
fn drop(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let t = f.t;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let to = geom::sub(foe, me);
    let way = if geom::norm(to) > 1e-6 {
        unit(to)
    } else {
        dirv(f.balls[k].th)
    };
    let at = inside(geom::add(me, geom::scale(way, AHEAD)), f.rules.a - 0.35);
    let th = theme(f);
    f.brain.btrumpet[k].anvil = Some(Anvil {
        t0: t,
        at,
        way,
        theme: th,
        ..Anvil::default()
    });
    f.ev(
        "ba_drop",
        k as i64,
        vec![fv(at[0]), fv(at[1]), fv(way[0]), fv(way[1]), fv(DROP), iv(th)],
    );
    let s = &f.brain.btrumpet[k];
    if s.phase == Blade::Spin {
        let (phi, w) = spin_now(s, t);
        spin_from(f, k, t, phi, w, SPIN[3], 0.3);
    }
}

/// Whether the anvil is waiting for the blow (the blade neither throws nor cuts, and the notes do not change its
/// spin).
pub fn busy(s: &State) -> bool {
    s.anvil.is_some_and(|a| a.t_split.is_none())
}

/// Whether the low special must wait: its other specials are under way (a BASS TRUMPET's only).
pub fn holds(f: &Fight, k: usize) -> bool {
    super::on(f, k) && {
        let s = &f.brain.btrumpet[k];
        s.ride.is_some() || s.charge.is_some()
    }
}

/// While it waits for the blow, where it goes and how fast (`None`: no anvil, or the blow has come): it stands at
/// its spot behind the anvil, and if it was knocked off the spot it comes back to it.
pub fn stand(s: &State, me: V2) -> Option<(V2, f64)> {
    let a = s.anvil.as_ref()?;
    if a.waiting || a.t_split.is_some() {
        return None;
    }
    let spot = geom::sub(a.at, geom::scale(a.way, AHEAD));
    let to = geom::sub(spot, me);
    let gap = geom::norm(to);
    if gap > 0.25 {
        Some((unit(to), clamp(gap * 1.5, 0.3, 1.3)))
    } else {
        Some((unit(geom::sub(a.at, me)), 0.0))
    }
}

/// The blow: the anvil splits, the cracks set off toward them, and the blade bounces back the other way.
fn split(f: &mut Fight, k: usize, av: &mut Anvil) {
    let o = 1 - k;
    let t = f.t;
    let lim = f.rules.a - 0.3;
    let crack = CRACK * f.rules.beat;
    let foe = f.balls[o].p;
    let ahead = super::super::lead(f, av.at, o, crack);
    let aim = inside(geom::add(foe, geom::scale(ahead, LEAD)), lim);
    let q = geom::sub(aim, av.at);
    let th = if geom::norm(q) > 1e-6 { ang(q) } else { ang(av.way) };
    let len = clamp(geom::norm(q) + 0.2, LEN_MIN, LEN_MAX);
    for (i, off) in [0.0, FAN, -FAN].into_iter().enumerate() {
        av.ends[i] = inside(geom::add(av.at, geom::scale(dirv(th + off), len)), lim);
    }
    av.t_split = Some(t);
    av.crack = crack;
    let e = av.ends;
    let data = vec![
        fv(av.at[0]),
        fv(av.at[1]),
        fv(e[0][0]),
        fv(e[0][1]),
        fv(e[1][0]),
        fv(e[1][1]),
        fv(e[2][0]),
        fv(e[2][1]),
        fv(crack),
        iv(av.theme),
    ];
    f.ev("ba_split", k as i64, data);
    for (i, &c) in e.iter().enumerate() {
        tells::publish(f, k, Shape::Circle { c, r: BURST_R[i] }, t + crack + SIDE_LAG[i]);
    }
    let s = &f.brain.btrumpet[k];
    if s.phase == Blade::Spin {
        let (phi, w) = spin_now(s, t);
        let lv = s.level;
        f.brain.btrumpet[k].sgn = -s.sgn;
        spin_from(f, k, t, phi, 0.6 * w, SPIN[lv], 0.35);
    }
}

/// Crack `i` bursts at its end: a hit if they stand in it (and none has landed yet).
fn burst(f: &mut Fight, k: usize, av: &mut Anvil, i: usize) {
    let o = 1 - k;
    let p = av.ends[i];
    let foe = f.balls[o].p;
    let reach = BURST_R[i] + 0.5 * radius(f, o);
    let mut landed = false;
    if !av.hit && !f.balls[o].held && geom::norm(geom::sub(foe, p)) < reach {
        let dmg = DMG[i] * f.brain.btrumpet[k].dmg_x;
        if f.damage(k, o, dmg, "anvil", p, i as i64) {
            landed = true;
            av.hit = true;
            if i == 0 {
                // the middle burst always throws them, so a rope they reach is a slam
                f.brain.pacing.t_flown[o] = f64::NEG_INFINITY;
            }
            let away = geom::add(unit(geom::sub(p, av.at)), geom::scale(unit(geom::sub(foe, p)), 0.6));
            f.knock(o, away, KNOCK[i]);
        }
    }
    f.ev(
        "ba_burst",
        k as i64,
        vec![fv(p[0]), fv(p[1]), iv(i as i64), iv(i64::from(landed)), iv(av.theme)],
    );
}

/// The anvil's step: it falls, waits for the blade to come round to it, splits; the cracks run and burst.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut av) = f.brain.btrumpet[k].anvil else {
        return;
    };
    let t = f.t;
    if av.waiting {
        if super::super::in_control(f, k) || t - av.t0 >= WAIT_MAX - 1e-9 {
            drop(f, k);
        }
        return;
    }
    match av.t_split {
        None => {
            let tau = t - av.t0;
            if !av.down && tau >= DROP - 1e-9 {
                av.down = true;
                let data = vec![fv(av.at[0]), fv(av.at[1]), iv(av.theme)];
                f.ev("ba_land", k as i64, data);
                // an enemy where it lands is shoved off
                let o = 1 - k;
                let off = geom::sub(f.balls[o].p, av.at);
                if geom::norm(off) < SHOVE + radius(f, o) && !f.balls[o].held {
                    let away = if geom::norm(off) > 1e-6 { off } else { av.way };
                    f.knock(o, away, SHOVE_K);
                }
            }
            let mut now = tau >= DROP + BLOW_MAX * f.rules.beat - 1e-9;
            let s = &f.brain.btrumpet[k];
            if tau >= DROP + SETTLE - 1e-9 && s.phase == Blade::Spin {
                // the spinning blade comes round to the anvil: the blow
                let (phi, w) = spin_now(s, t);
                let off = geom::sub(av.at, f.balls[k].p);
                let rel = geom::wrap(ang(off) - phi) * s.sgn;
                if geom::norm(off) < REACH && rel <= 0.0 && rel > -(w * dt + 0.05) {
                    now = true;
                }
            }
            if now {
                split(f, k, &mut av);
            }
        }
        Some(ts) => {
            for (i, lag) in SIDE_LAG.into_iter().enumerate() {
                if !av.done[i] && t - ts >= av.crack + lag - 1e-9 {
                    av.done[i] = true;
                    burst(f, k, &mut av, i);
                }
            }
            if av.done.iter().all(|&d| d) {
                f.ev("ba_end", k as i64, vec![]);
                f.brain.btrumpet[k].anvil = None;
                return;
            }
        }
    }
    f.brain.btrumpet[k].anvil = Some(av);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_core::dmath;

    #[test]
    fn the_side_cracks_are_as_long_as_the_middle_one() {
        let at = [0.0, 0.0];
        let len = 3.0;
        let ends: Vec<V2> = [0.0, FAN, -FAN]
            .into_iter()
            .map(|off| geom::add(at, geom::scale(dirv(0.3 + off), len)))
            .collect();
        for e in &ends {
            assert!((geom::norm(*e) - len).abs() < 1e-9);
        }
        assert!(dmath::cos(FAN) > 0.9);
    }
}
