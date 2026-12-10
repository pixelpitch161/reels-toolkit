//! BASS TRUMPET, a new fighter on the try-out workbench (brainstorm of Dec 10, 2026): a developer fighter until its
//! move set is picked. Its standard attack is the pick of round 1b, SW22 **chain blade** (a variation on BB1, the
//! sword motif): the three rising notes of the motif, one a beat, each pay out a third of a chain from the bell;
//! the blade on the chain's end whirls round the horn without ever stopping and cuts whatever it passes; on the
//! bar's last beat it reels the chain back in. Its footwork keeps the enemy a chain's length away and drifts round
//! it. No specials yet: its unlocks never come and its low-HP special is the dummy's (nothing).
//!
//! The pair rule `lab` picks the theme the picture draws (`SW22S` polished steel, `SW22T` storm, `SW22B` bronze
//! age, `SW22E` ember; steel when none) and may scale its damage (`SWD<n>`: times n/10, for tuning).
//!
//! The blade's angle is the horn's facing (the chain hangs from the bell), a pure function of the fight's time, so
//! the picture reads it off the ball. Events (its own): `bt_note` (which note, chain from, chain to, seconds it
//! takes, theme, blade angle, how far the enemy is), `bt_reel` (chain from, chain to, seconds, theme, blade angle), `bt_hit` (x, y,
//! blade angle, theme). Hits: `chain`. The blade's angle at any time is the last event's angle plus
//! [`omega`] times the time since.

use bf_core::dmath;
use bf_core::event::Value;

use super::blocks::View;
use super::{Want, clamp, unit};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// The fighter.
pub const NAME: &str = "BASS TRUMPET";

/// The chain's length (from the horn's centre to the blade's grip) when it is reeled in, and after the third note.
pub const CHAIN_MIN: f64 = 0.75;
pub const CHAIN_MAX: f64 = 2.15;
/// The blade, from the grip to its point.
pub const BLADE: f64 = 0.95;
/// Beats a note takes to pay out its third of the chain, and the reel-in at the bar's end.
const GROW: f64 = 0.3;
const REEL: f64 = 0.45;
/// Beats a whole turn of the blade takes (it always turns the same way).
pub const TURN_BEATS: f64 = 1.5;
/// A cut: its damage and its knock (along the blade's way).
const DMG_CUT: f64 = 4.4;
const KNOCK: f64 = 0.7;
/// Its footwork: how far inside the blade's point it keeps the enemy's centre.
const HOLD: f64 = 0.55;
/// How far ahead round the circle (radians) its spot is, and how many spots it weighs.
const AHEAD: f64 = 0.55;
const SPOTS: usize = 24;

/// What a BASS TRUMPET remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The fight's time its blade started turning, and its angle then.
    t0: f64,
    phi0: f64,
    /// The chain: from, to, when the change started and how long it takes.
    from: f64,
    to: f64,
    t_change: f64,
    secs: f64,
    /// When the bar's reel-in is due (none until the third note).
    reel_at: Option<f64>,
    /// When its last cut landed.
    t_cut: f64,
    /// The theme (0 steel, 1 storm, 2 bronze, 3 ember) and the damage knob.
    theme: i64,
    dmg_x: f64,
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

fn ang(v: V2) -> f64 {
    dmath::atan2(v[1], v[0])
}

/// Whether fighter `k` is a BASS TRUMPET.
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// How fast the blade turns, radians a second.
pub fn omega(beat: f64) -> f64 {
    dmath::TAU / (TURN_BEATS * beat)
}

/// The chain's length at `t`, from a change that started at `t0` and takes `secs`.
pub fn chain_at(from: f64, to: f64, t0: f64, secs: f64, t: f64) -> f64 {
    let u = clamp((t - t0) / secs.max(1e-6), 0.0, 1.0);
    from + (to - from) * u * u * (3.0 - 2.0 * u)
}

/// The first step of a fight.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.btrumpet[k].ready {
        return;
    }
    let theme = if super::lab::has(f, "SW22T") {
        1
    } else if super::lab::has(f, "SW22B") {
        2
    } else if super::lab::has(f, "SW22E") {
        3
    } else {
        0
    };
    let dmg_x = f
        .rules
        .lab
        .iter()
        .find_map(|c| c.strip_prefix("SWD").and_then(|n| n.parse::<f64>().ok()))
        .map_or(1.0, |n| n / 10.0);
    let (t, th) = (f.t, f.balls[k].th);
    let s = &mut f.brain.btrumpet[k];
    s.ready = true;
    s.t0 = t;
    s.phi0 = th;
    s.from = CHAIN_MIN;
    s.to = CHAIN_MIN;
    s.t_change = t;
    s.secs = 1.0;
    s.t_cut = f64::NEG_INFINITY;
    s.theme = theme;
    s.dmg_x = dmg_x;
}

/// The chain's length now.
fn chain(s: &State, t: f64) -> f64 {
    chain_at(s.from, s.to, s.t_change, s.secs, t)
}

/// The fighter's beat: the first three beats of every bar are the motif's three notes, each paying out a third of
/// the chain; the reel-in comes at the end of the fourth.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let which = kb.rem_euclid(4);
    if which > 2 {
        return;
    }
    let (t, beat) = (f.t, f.rules.beat);
    let s = &mut f.brain.btrumpet[k];
    let phi = s.phi0 + omega(beat) * (t - s.t0);
    let now = chain(s, t);
    let to = CHAIN_MIN + (CHAIN_MAX - CHAIN_MIN) * (which + 1) as f64 / 3.0;
    s.from = now;
    s.to = to;
    s.t_change = t;
    s.secs = GROW * beat;
    s.reel_at = (which == 2).then_some(t + (2.0 - REEL) * beat);
    let theme = s.theme;
    let gap = geom::norm(geom::sub(f.balls[1 - k].p, f.balls[k].p));
    let data = vec![iv(which), fv(now), fv(to), fv(GROW * beat), iv(theme), fv(phi), fv(gap)];
    f.ev("bt_note", k as i64, data);
}

/// The fighter's step: the blade turns (the horn faces it), the chain pays out or reels in, and a blade that
/// sweeps over the enemy cuts it.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    // no specials yet: its unlocks never come
    f.balls[k].ready = [None, None];
    let w = omega(beat);
    let mut s = std::mem::take(&mut f.brain.btrumpet[k]);
    if let Some(at) = s.reel_at
        && t + 1e-9 >= at
    {
        s.reel_at = None;
        let now = chain(&s, t);
        s.from = now;
        s.to = CHAIN_MIN;
        s.t_change = t;
        s.secs = REEL * beat;
        let phi = s.phi0 + w * (t - s.t0);
        f.ev(
            "bt_reel",
            k as i64,
            vec![fv(now), fv(CHAIN_MIN), fv(REEL * beat), iv(s.theme), fv(phi)],
        );
    }
    let phi = s.phi0 + w * (t - s.t0);
    f.balls[k].th = phi.rem_euclid(dmath::TAU);
    // the blade's sweep over this step
    let l = chain(&s, t);
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let q = geom::sub(foe, me);
    let d = geom::norm(q);
    let r_o = radius(f, o);
    let reach = l + BLADE;
    let swept = w * dt;
    if d > 1e-6 && d - 0.8 * r_o <= reach && d + 0.8 * r_o >= l && !f.balls[o].held {
        let wide = dmath::asin((0.7 * r_o / d).min(1.0));
        let rel = geom::wrap(ang(q) - (phi - swept));
        let once = t > s.t_cut + 0.5 * TURN_BEATS * beat;
        if rel > -wide && rel < swept + wide && once {
            s.t_cut = t;
            let at = foe;
            let tang = [-dmath::sin(phi), dmath::cos(phi)];
            let data = vec![fv(at[0]), fv(at[1]), fv(phi), iv(s.theme)];
            f.ev("bt_hit", k as i64, data);
            if f.damage(k, o, DMG_CUT * s.dmg_x, "chain", at, 0) {
                let away = geom::add(geom::scale(tang, 0.6), unit(q));
                f.knock(o, away, KNOCK);
            }
        }
    }
    f.brain.btrumpet[k] = s;
}

/// What a BASS TRUMPET wants for this step (`None`: the fighter is not one): a spot on the circle a chain's length
/// round the enemy, a little ahead of where it is now along its strafing hand, kept inside the ropes. So it drifts
/// round them at the blade's reach and slips along the circle, not back into the ropes, when they close in.
pub fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    if !on(f, k) {
        return None;
    }
    let d = CHAIN_MAX + BLADE - HOLD;
    let b = ang(geom::sub(v.me, v.foe));
    let side = if v.tg[1] * -v.u[0] - v.tg[0] * -v.u[1] >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let aim = b + side * AHEAD;
    let mut best: Option<(f64, V2)> = None;
    for i in 0..SPOTS {
        let a = aim + dmath::TAU * i as f64 / SPOTS as f64;
        let raw = geom::add(v.foe, geom::scale([dmath::cos(a), dmath::sin(a)], d));
        let spot = [clamp(raw[0], -v.lim, v.lim), clamp(raw[1], -v.lim, v.lim)];
        let score = geom::wrap(a - aim).abs() + 3.0 * geom::norm(geom::sub(raw, spot));
        if best.is_none_or(|(s, _)| score < s) {
            best = Some((score, spot));
        }
    }
    let spot = best.map_or(v.me, |(_, q)| q);
    let to = geom::sub(spot, v.me);
    let gap = geom::norm(to);
    let dir = if gap > 0.05 { unit(to) } else { v.tg };
    Some(Want {
        dir,
        pace: clamp(0.4 + gap * 0.9, 0.4, 1.3),
        turn: 540.0,
        accel: 8.0,
        ropes: true,
    })
}
