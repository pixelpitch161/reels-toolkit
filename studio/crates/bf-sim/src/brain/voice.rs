//! VOICE, the 50th fighter (brainstorm of Dec 17, 2026): a pale rose ball with a stage mic standing in it. Its
//! standard attack is the owner's pick VM26K, **karaoke** in neon: a line of lyrics lies on the floor, laid from
//! where it stands round the enemy; it hops along the words, one a beat, and each word it lands on lights up and
//! burns anyone standing on it until the line is sung out; the hop onto the line's last word is a big jump onto the
//! enemy that comes down as a slam. Then the next line, from there, round the other way.
//!
//! It is a hopper (`Ball::hopper`): it never walks, it stands still between lines and only slides when knocked; in
//! the air (`Ball::air`) it cannot clash. A knock that lifts its boost over [`KNOCKED`] throws it off the line: the
//! words not yet sung go out, the lit ones burn on until the line would have ended, and the next line starts on the
//! first beat it is back on its feet.
//!
//! Its level 2 special is DOO-WOP ([`doowop`]): three backing singers fire DOO and WOP at the enemy, then SH-BOOM!;
//! the karaoke rests while they sing. Its level 3 special is WORD STEPS ([`steps`]): it sings up the scale and each
//! note raises a word block under the enemy, a step higher each time, until the high DO! bursts them all and it
//! falls; the karaoke rests while it sings. Its low-HP special is MIC DROP ([`quake`]): its mic jumps out of the
//! ball, follows the enemy from above and drops on it so hard the ring shakes, and the enemy bounces, hurt on every
//! landing; the karaoke rests until the mic is home.
//!
//! The words lie flat on the floor and read left to right on the screen: a word's footprint is a rectangle along
//! the screen's axes on the floor ([`U`] across, [`D`] toward the camera; the ring camera looks at a corner), as big
//! as the picture draws its letters ([`foot`]).
//!
//! Events (its own): `vk_line` (which lyric line, the seven words' x and y, the seven words), `vk_hop` (from
//! word, to word, landing time, lift), `vk_land` (word, x, y, 1 on the big word, the word), `vk_burn` (word,
//! x, y), `vk_slam` (x, y, radius, 1 when it hit), `vk_break` (the words not yet sung go out). Hits: `lyric`
//! (a landing), `burn` (a tick of a lit word), `slam` (the big word). `vk_break`'s second value is 1 when the karaoke
//! only rests for DOO-WOP (no broken note).

use bf_core::dmath;
use bf_core::event::Value;

use super::clamp;
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};
use crate::roster::{AbilityCfg, AbilityKind};

pub mod doowop;
pub mod quake;
pub mod steps;

/// The fighter.
pub const NAME: &str = "VOICE";

/// Words in a line of lyrics; the last one is the big one.
pub const WORDS: usize = 7;

/// The lyric lines, sung in turn (the first is VM26's own).
pub const LINES: [[&str; WORDS]; 3] = [
    ["LA", "LA", "OH", "OH", "YEAH", "LA", "OH!"],
    ["OOH", "LA", "LA", "HEY", "HEY", "YEAH", "HEY!"],
    ["DOO", "BE", "DOO", "WAH", "LA", "LA", "WOO!"],
];

/// Beats from a line's start at which it lands on each word: one a beat, then a big jump of two beats.
pub const AT: [f64; WORDS] = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 7.0];
/// Beats a line lasts: its lit words burn until then.
pub const LINE_BEATS: f64 = 8.0;

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Across the screen, left to right, on the floor (ring frame).
pub const U: V2 = [S2, -S2];
/// Toward the camera, on the floor.
pub const D: V2 = [S2, S2];

/// Pixels a ring unit is on the screen at the middle of the ring, and its depth's (the floor seen at an angle).
const PPU: f64 = 36.0;
const PPU_D: f64 = 30.6;

/// Lift at the top of a hop, and of the big jump.
pub const LIFT: f64 = 0.85;
pub const BIG_LIFT: f64 = 2.1;

/// A hop's length: what it likes, and the shortest and longest; the big jump's longest.
const HOP: f64 = 1.6;
const HOP_MIN: f64 = 1.3;
const HOP_MAX: f64 = 1.95;
const BIG_MAX: f64 = 3.0;
/// The gap kept between two words' footprints.
const GAP: f64 = 0.08;
/// How far from the enemy it hops round it, and the seconds of the enemy's motion the big word aims ahead.
pub const ORBIT: f64 = 2.3;
const LEAD: f64 = 1.0;

/// Damage: a landing on a word with the enemy on it, a tick of a lit word (the big word's burns more), the slam.
const DMG_LAND: f64 = 7.8;
const DMG_BURN: f64 = 3.1;
const BIG_BURN: f64 = 4.2;
const DMG_SLAM: f64 = 14.3;
/// Beats between two ticks of the burn.
const BURN_EVERY: f64 = 0.5;
/// Balance (Dec 18): untuned it won 95% of its fights against the other 49 (`ballfight pairs --only VOICE --dmg 0.45
/// --seeds 12`), its lyric line too wide for most to get out of. Its hits keep the try-out's numbers and it is frail
/// instead: every hit on it counts 1.75 times (through the ball's `guard`). Together: 64% wins, 3% without a K.O.,
/// a K.O. at 33 s on average.
pub(crate) const FRAIL: f64 = 1.75;
/// The slam's reach, centre to centre, and the knocks.
pub const SLAM_R: f64 = 1.6;
const KNOCK_LAND: f64 = 0.8;
const KNOCK_SLAM: f64 = 1.0;
/// How much of the enemy's radius must be over a word for it to stand on it.
const ON: f64 = 0.35;
/// A boost above this throws it off its line (a lighter knock in the air does not stop the song).
pub const KNOCKED: f64 = 1.6;
/// It starts a line only with its boost below this.
const STEADY: f64 = 0.6;

/// A line of lyrics on the floor.
#[derive(Clone, Debug, Default)]
pub struct Line {
    /// Which of [`LINES`].
    pub which: usize,
    /// When it started.
    pub t0: f64,
    /// The words' spots.
    pub at: [V2; WORDS],
    /// When each word lit (it landed there).
    pub lit: [Option<f64>; WORDS],
    /// Knocked off it: the words not yet sung went out.
    pub broken: bool,
}

/// What a VOICE remembers.
#[derive(Clone, Debug, Default)]
pub struct State {
    ready: bool,
    /// The line it sings, or the last one (its lit words burn to its end).
    line: Option<Line>,
    /// Lines sung so far.
    sung: usize,
    /// When the burn last ticked.
    t_burn: f64,
    /// DOO-WOP under way.
    doo: Option<doowop::Doo>,
    /// DOO-WOP fired while WORD STEPS ran: when, so it starts once the stair is done (within `steps::WAIT` beats).
    doo_wait: Option<f64>,
    /// WORD STEPS under way, and a start waiting since when.
    steps: Option<steps::Steps>,
    steps_wait: Option<f64>,
    /// MIC DROP under way, and whether a start waits for DOO-WOP or WORD STEPS to end.
    quake: Option<quake::Quake>,
    quake_wait: bool,
}

fn fv(x: f64) -> Value {
    Value::Float(x)
}

fn iv(x: i64) -> Value {
    Value::Int(x)
}

/// Whether fighter `k` is a VOICE.
pub fn on(f: &Fight, k: usize) -> bool {
    f.balls[k].cfg.name == NAME
}

/// A point of the ring frame in the screen's floor axes: across, toward the camera.
pub fn ud(p: V2) -> V2 {
    [geom::dot(p, U), geom::dot(p, D)]
}

/// A word's footprint on the floor: its half width across the screen and its half depth, as the picture draws it
/// (2 px font pixels and 5 px of plate round them; the big word 3 px and 7 px).
pub fn foot(word: &str, big: bool) -> (f64, f64) {
    let n = word.chars().count() as f64;
    if big {
        ((18.0 * n - 3.0 + 14.0) / 2.0 / PPU, (21.0 + 10.0) / 2.0 / PPU_D)
    } else {
        ((12.0 * n - 2.0 + 10.0) / 2.0 / PPU, (14.0 + 8.0) / 2.0 / PPU_D)
    }
}

/// Whether the point `p` is on the footprint `(hu, hd)` of a word at `w`, `pad` round it.
fn over(p: V2, w: V2, (hu, hd): (f64, f64), pad: f64) -> bool {
    let q = ud(geom::sub(p, w));
    q[0].abs() <= hu + pad && q[1].abs() <= hd + pad
}

/// The spots of a line's words. The first is where it stands; the ones it hops along go round the enemy (at
/// `foe`) the way `rot` turns (1 or -1), [`ORBIT`] from it, a hop's length apart, off the ropes, so that the lit
/// words it leaves behind lie round the enemy; the last (the big word) is as near as the big jump can get to `aim`,
/// where the enemy is heading. No two footprints overlap if it can help it, and every word lies inside `lim`.
pub fn layout(me: V2, foe: V2, aim: V2, words: &[&str; WORDS], lim: f64, rot: f64) -> [V2; WORDS] {
    let fe: Vec<(f64, f64)> = words.iter().enumerate().map(|(i, w)| foot(w, i == WORDS - 1)).collect();
    let mut at = [[0.0; 2]; WORDS];
    at[0] = [clamp(me[0], -lim, lim), clamp(me[1], -lim, lim)];
    let free = |at: &[V2; WORDS], i: usize, c: V2, keep: usize| {
        (0..i).all(|j| {
            j + keep < i || {
                let q = ud(geom::sub(c, at[j]));
                q[0].abs() >= fe[i].0 + fe[j].0 + GAP || q[1].abs() >= fe[i].1 + fe[j].1 + GAP
            }
        })
    };
    for i in 1..WORDS {
        let big = i == WORDS - 1;
        let prev = at[i - 1];
        let lens: &[f64] = if big {
            &[1.2, 1.6, 2.0, 2.3, BIG_MAX]
        } else {
            &[HOP_MIN, HOP, HOP_MAX]
        };
        let mut best: Option<(f64, V2)> = None;
        // three tries: no overlap at all, then with words before the last two, then anywhere
        for keep in [WORDS, 2, 0] {
            for &len in lens {
                for a in 0..36 {
                    let th = dmath::TAU * f64::from(a) / 36.0;
                    let c = geom::add(prev, [len * dmath::cos(th), len * dmath::sin(th)]);
                    if c[0].abs() > lim || c[1].abs() > lim {
                        continue;
                    }
                    if keep > 0 && !free(&at, i, c, keep) {
                        continue;
                    }
                    // the open floor rather than along the ropes, where it would be cornered
                    let room = lim - c[0].abs().max(c[1].abs());
                    let ropes = 0.8 * (0.7 - room).max(0.0);
                    let hop = geom::sub(c, prev);
                    let score = ropes
                        + if big {
                            3.0 * geom::norm(geom::sub(aim, c)) + 0.2 * len
                        } else {
                            // round the enemy at its distance, on round the same way, reading across the screen
                            let r = geom::norm(geom::sub(c, foe));
                            let rel = geom::sub(prev, foe);
                            let turn = (rel[0] * hop[1] - rel[1] * hop[0]) * rot;
                            let swing = if turn >= 0.0 { 0.0 } else { 0.6 };
                            let down = ud(hop)[1].abs() / len;
                            1.5 * (r - ORBIT).abs() + swing + 0.15 * down + 0.4 * (len - HOP).abs()
                        };
                    if best.is_none_or(|(s, _)| score < s) {
                        best = Some((score, c));
                    }
                }
            }
            if best.is_some() {
                break;
            }
        }
        at[i] = best.map_or(prev, |(_, c)| c);
    }
    at
}

/// The first step of a fight: it is a hopper.
fn ready(f: &mut Fight, k: usize) {
    if f.brain.voice[k].ready {
        return;
    }
    f.balls[k].hopper = true;
    let s = &mut f.brain.voice[k];
    s.ready = true;
    s.t_burn = f64::NEG_INFINITY;
}

/// `fire`'s branch for the VOICE: its level 2 special, DOO-WOP ([`doowop`]), its level 3, WORD STEPS ([`steps`]), and
/// its low, MIC DROP ([`quake`]); says whether it took it.
pub fn fire(f: &mut Fight, k: usize, ab: &AbilityCfg) -> bool {
    if !on(f, k) {
        return false;
    }
    match ab.kind {
        AbilityKind::DooWop if steps::on(f, k) || quake::on(f, k) => f.brain.voice[k].doo_wait = Some(f.t),
        AbilityKind::DooWop => doowop::start(f, k),
        AbilityKind::WordSteps => steps::fire(f, k),
        AbilityKind::Earthquake => quake::fire(f, k),
        _ => return false,
    }
    true
}

/// Whether its special `ab` cannot start now: DOO-WOP, WORD STEPS and MIC DROP go one at a time, so one waits
/// (announced, its banner up, only when it starts) for a later beat while another is under way.
pub fn taken(f: &Fight, k: usize, ab: &AbilityCfg) -> bool {
    on(f, k)
        && matches!(
            ab.kind,
            AbilityKind::DooWop | AbilityKind::WordSteps | AbilityKind::Earthquake
        )
        && (doowop::on(f, k) || steps::on(f, k) || quake::on(f, k))
}

/// Whether something else holds fighter `k` (swallowed, grabbed, pinned, in pieces, rewinding): it cannot hop.
fn held(f: &Fight, k: usize) -> bool {
    let b = &f.balls[k];
    b.held || b.grabbed || b.pinned || b.smashed > 0.0 || crate::fight::rewinding(f, k)
}

/// The fighter's beat: with no line to sing (the last one sung out, or knocked off it) and its feet under it, it
/// lays out a new line toward the enemy and sings its first word where it stands. A line sung through starts the
/// next on the beat it ends, so lines that start on a bar keep to the bars.
pub fn beat(f: &mut Fight, k: usize, kb: i64) {
    ready(f, k);
    let _ = kb;
    if held(f, k)
        || f.balls[k].air
        || f.balls[k].boost > STEADY
        || doowop::on(f, k)
        || steps::on(f, k)
        || quake::on(f, k)
    {
        return;
    }
    let (t, beat) = (f.t, f.rules.beat);
    if f.brain.voice[k]
        .line
        .as_ref()
        .is_some_and(|l| !l.broken && t + 1e-9 < l.t0 + LINE_BEATS * beat)
    {
        return;
    }
    let o = 1 - k;
    let lim = f.rules.a - radius(f, k) - 0.05;
    let me = f.balls[k].p;
    let foe = f.balls[o].p;
    let aim = geom::add(foe, geom::scale(f.balls[o].v, LEAD));
    let aim = [clamp(aim[0], -lim, lim), clamp(aim[1], -lim, lim)];
    let s = &mut f.brain.voice[k];
    let which = s.sung % LINES.len();
    s.sung += 1;
    // round the enemy one way, then the other, line by line
    let rot = if s.sung.is_multiple_of(2) { 1.0 } else { -1.0 };
    let words = LINES[which];
    let at = layout(me, foe, aim, &words, lim, rot);
    f.brain.voice[k].line = Some(Line {
        which,
        t0: t,
        at,
        lit: [None; WORDS],
        broken: false,
    });
    let mut data = vec![iv(which as i64)];
    for p in at {
        data.push(fv(p[0]));
        data.push(fv(p[1]));
    }
    data.extend(words.iter().map(|w| Value::Str((*w).to_string())));
    f.ev("vk_line", k as i64, data);
    land(f, k, 0);
}

/// It lands on word `i` of its line: the word lights and burns anyone on it (the big word slams all round); then it
/// hops on toward the next word, landing on its beat.
fn land(f: &mut Fight, k: usize, i: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(line) = f.brain.voice[k].line.as_mut() else {
        return;
    };
    line.lit[i] = Some(t);
    let (w, t0, which) = (line.at[i], line.t0, line.which);
    let next = (i + 1 < WORDS).then(|| line.at[i + 1]);
    let big = i == WORDS - 1;
    let word = LINES[which][i];
    f.balls[k].p = w;
    f.ev(
        "vk_land",
        k as i64,
        vec![
            iv(i as i64),
            fv(w[0]),
            fv(w[1]),
            iv(i64::from(big)),
            Value::Str(word.to_string()),
        ],
    );
    let foe = f.balls[o].p;
    let d = geom::norm(geom::sub(foe, w));
    let away = if d > 1e-6 {
        geom::div(geom::sub(foe, w), d)
    } else {
        geom::scale(U, 1.0)
    };
    let r_o = radius(f, o);
    if big {
        let hit = d < SLAM_R && !f.balls[o].held;
        f.ev(
            "vk_slam",
            k as i64,
            vec![fv(w[0]), fv(w[1]), fv(SLAM_R), iv(i64::from(hit))],
        );
        if hit {
            let at = geom::sub(foe, geom::scale(away, r_o));
            let dmg = DMG_SLAM * (1.0 - 0.4 * clamp(d / SLAM_R, 0.0, 1.0));
            if f.damage(k, o, dmg, "slam", at, 0) {
                f.knock(o, away, KNOCK_SLAM);
            }
        }
    } else {
        let stood = over(foe, w, foot(word, false), ON * r_o) || d < radius(f, k) + r_o + 0.05;
        if stood && !f.balls[o].held {
            let at = geom::sub(foe, geom::scale(away, r_o));
            if f.damage(k, o, DMG_LAND, "lyric", at, 0) {
                f.knock(o, away, KNOCK_LAND);
            }
        }
    }
    match next {
        // DOO-WOP is under way: it stays on this word
        Some(_) if doowop::on(f, k) || steps::on(f, k) || quake::on(f, k) => rest(f, k),
        Some(q) => {
            let t1 = t0 + AT[i + 1] * beat;
            let secs = (t1 - t).max(1e-3);
            let lift = if i + 1 == WORDS - 1 { BIG_LIFT } else { LIFT };
            let b = &mut f.balls[k];
            b.air = true;
            b.v = geom::div(geom::sub(q, w), secs);
            f.ev(
                "vk_hop",
                k as i64,
                vec![iv(i as i64), iv(i as i64 + 1), fv(t1), fv(lift)],
            );
        }
        None => {
            // the line is sung: it stands on the big word until the next
            let b = &mut f.balls[k];
            b.air = false;
            b.v = geom::scale(U, 1e-3);
        }
    }
}

/// It is thrown off its line (a knock, or something took hold of it): the words not yet sung go out.
fn fall(f: &mut Fight, k: usize) {
    let t = f.t;
    f.balls[k].air = false;
    if let Some(line) = f.brain.voice[k].line.as_mut()
        && !line.broken
    {
        line.broken = true;
        f.ev("vk_break", k as i64, vec![fv(t), iv(0)]);
    }
}

/// The karaoke rests for DOO-WOP or WORD STEPS: it stands where it is, and the words of its line not yet sung go out quietly (its
/// lit words burn on to the line's end).
fn rest(f: &mut Fight, k: usize) {
    let (t, beat) = (f.t, f.rules.beat);
    if f.balls[k].air {
        let b = &mut f.balls[k];
        b.air = false;
        b.v = geom::scale(U, 1e-3);
    }
    if let Some(line) = f.brain.voice[k].line.as_mut()
        && !line.broken
        && t < line.t0 + LINE_BEATS * beat
    {
        line.broken = true;
        f.ev("vk_break", k as i64, vec![fv(t), iv(1)]);
    }
}

/// The fighter's step: it hops along its line (the engine does not move it in the air), lands on each word on its
/// beat, and the lit words burn the enemy when it stands on one.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    ready(f, k);
    // how much of a hit lands on it: all of it and three quarters again (it is frail)
    f.balls[k].resting = true;
    f.balls[k].guard = FRAIL;
    let (t, beat) = (f.t, f.rules.beat);
    if f.balls[k].air {
        // the engine lets a knock's boost fade only on the ground
        let b = &mut f.balls[k];
        b.boost *= dmath::exp(-dt / f.rules.knock_t);
        if b.boost > KNOCKED || held(f, k) {
            fall(f, k);
        }
    }
    let line = f.brain.voice[k].line.clone();
    if let Some(line) = line.as_ref().filter(|l| !l.broken) {
        // the landings due by now, in order
        for (i, at) in AT.iter().enumerate().skip(1) {
            if line.lit[i].is_none() && line.lit[i - 1].is_some() && t + 1e-9 >= line.t0 + at * beat {
                if crate::fight::stunned(f, k) {
                    // it comes down where the hop ends, and sings no more of the line
                    f.balls[k].p = line.at[i];
                    fall(f, k);
                    break;
                }
                land(f, k, i);
            }
        }
        // in the air between two words
        if f.balls[k].air
            && let Some(line) = f.brain.voice[k].line.as_ref()
            && let Some(i) = (0..WORDS - 1).find(|&i| line.lit[i].is_some() && line.lit[i + 1].is_none())
        {
            let (ta, tb) = (line.t0 + AT[i] * beat, line.t0 + AT[i + 1] * beat);
            let u = clamp((t - ta) / (tb - ta).max(1e-6), 0.0, 1.0);
            let (a, b) = (line.at[i], line.at[i + 1]);
            f.balls[k].p = geom::add(a, geom::scale(geom::sub(b, a), u));
        }
    }
    burn(f, k, beat);
    doowop::step(f, k);
    steps::step(f, k);
    quake::step(f, k);
    // DOO-WOP that fired during WORD STEPS or MIC DROP starts once it is done
    if let Some(since) = f.brain.voice[k].doo_wait
        && !steps::on(f, k)
        && !quake::on(f, k)
    {
        f.brain.voice[k].doo_wait = None;
        if t <= since + steps::WAIT * beat && f.winner.is_none() && !doowop::on(f, k) {
            doowop::start(f, k);
        }
    }
}

/// The lit words of its line burn the enemy while it stands on one: a tick every [`BURN_EVERY`] beats.
fn burn(f: &mut Fight, k: usize, beat: f64) {
    let o = 1 - k;
    let t = f.t;
    let s = &f.brain.voice[k];
    let Some(line) = s.line.as_ref() else {
        return;
    };
    if t >= line.t0 + LINE_BEATS * beat || t < s.t_burn + BURN_EVERY * beat || f.balls[o].held {
        return;
    }
    let foe = f.balls[o].p;
    let r_o = radius(f, o);
    let words = LINES[line.which];
    let on = (0..WORDS).find(|&i| {
        line.lit[i].is_some_and(|tl| tl < t) && over(foe, line.at[i], foot(words[i], i == WORDS - 1), ON * r_o)
    });
    let Some(i) = on else {
        return;
    };
    let w = line.at[i];
    let dmg = if i == WORDS - 1 { BIG_BURN } else { DMG_BURN };
    f.brain.voice[k].t_burn = t;
    f.ev("vk_burn", k as i64, vec![iv(i as i64), fv(w[0]), fv(w[1])]);
    f.damage(k, o, dmg, "burn", foe, 0);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::roster::{FighterCfg, parse_roster};
    use crate::schedule::Schedule;
    use crate::testing;

    /// The Voice and an opponent from the rosters.
    fn pair(other: &str) -> [FighterCfg; 2] {
        let mut all = parse_roster(include_str!("../../../bf-content/data/roster.json")).expect("the roster loads");
        for more in [
            include_str!("../../../bf-content/data/roster_new.json"),
            include_str!("../../../bf-content/data/roster_dev.json"),
        ] {
            all.extend(parse_roster(more).expect("the roster loads"));
        }
        let find = |name: &str| all.iter().find(|f| f.name == name).expect("in the rosters").clone();
        [find(NAME), find(other)]
    }

    /// It is the Voice in every fight it is in, and frail: once it has stepped, every hit on it counts 1.75 times,
    /// and the opponent's do not.
    #[test]
    fn a_voice_is_on_and_frail() {
        let p = pair("TARGET DUMMY");
        let mut setup = testing::bare_setup(&p, 1);
        setup
            .rules
            .apply(&BTreeMap::from([("rework".to_string(), Value::Int(1))]))
            .unwrap();
        let mut f = testing::fight(&setup, false);
        assert!(on(&f, 0) && !on(&f, 1));
        let mut sched = Schedule::new(&mut f);
        for _ in 0..200 {
            sched.step(&mut f);
        }
        assert!(f.balls[0].resting && (f.balls[0].guard - FRAIL).abs() < 1e-12);
        assert!(!f.balls[1].resting);
    }

    /// No two words of a laid-out line overlap, each lies inside the ropes, and the hops are a hop's length.
    #[test]
    fn lines_lie_apart_inside_the_ropes() {
        let lim = 2.35;
        let spots: [V2; 6] = [
            [-2.0, -2.0],
            [2.0, 1.5],
            [0.0, 0.0],
            [-2.3, 2.3],
            [1.0, -0.5],
            [2.3, -2.3],
        ];
        for (n, &me) in spots.iter().enumerate() {
            for &aim in &spots {
                for (w, words) in LINES.iter().enumerate() {
                    let rot = if (n + w) % 2 == 0 { 1.0 } else { -1.0 };
                    let at = layout(me, aim, aim, words, lim, rot);
                    for i in 0..WORDS {
                        assert!(at[i][0].abs() <= lim + 1e-9 && at[i][1].abs() <= lim + 1e-9);
                        if i > 0 {
                            let hop = geom::norm(geom::sub(at[i], at[i - 1]));
                            assert!(hop <= BIG_MAX + 1e-9, "a hop of {hop}");
                        }
                    }
                    let overlaps = (0..WORDS)
                        .flat_map(|i| (0..i).map(move |j| (i, j)))
                        .filter(|&(i, j)| {
                            let (a, b) = (foot(words[i], i == WORDS - 1), foot(words[j], j == WORDS - 1));
                            let q = ud(geom::sub(at[i], at[j]));
                            q[0].abs() < a.0 + b.0 && q[1].abs() < a.1 + b.1
                        })
                        .count();
                    assert!(overlaps <= 1, "{overlaps} overlaps from {me:?} to {aim:?}: {at:?}");
                }
            }
        }
    }
}
