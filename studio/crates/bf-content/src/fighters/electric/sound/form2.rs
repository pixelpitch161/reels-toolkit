//! ELECTRIC's second form, THE ONE WHO NEVER LOOKS BACK (`docs/studio/2026-12-23-electric-rework-design.md`), heard.
//!
//! **The empty half beat** is the fighter: before every thunder of its there is nothing at all, not the band, not the hiss of
//! the fuse, not the last thunder's tail. The ear waits for it, then it comes on the beat. (Once in a fight, early, it does not
//! come: a lonely kick drum fell for it, and there is nothing for a whole bar.)
//!
//! **The thunder** is one chord, root, fifth and octave through a stack of amps, and air that tears and rolls. A bigger bolt is
//! not louder but deeper: the one waited for four beats has the chord alone, two beats put a note under it, one beat a full one,
//! and the long one a second guitar an octave down.
//!
//! **While it waits**, its plank stands in the enemy (TOCK), the fuse hisses in sixteenths and the palm of its hand is on the
//! strings: a short chug on each beat, shorter and shorter. Its written tune rests from the catch until the thunder is over.
//!
//! **DISTORTION** does it to the sound too: from the CLICK on whatever the enemy plays is clipped square, until it is round
//! again. **TAPPING**: each foot is a note tapped on the neck, and one pulled off after it. **GUITAR SMASH**: the lights take the
//! band with them; four chugs, and three that only the crowd stamps; six open strings at once, the same six one by one as they
//! pull the ring shut, a beat of nothing, the clap; each lamp brings a quarter of the band back.
//!
//! Everything is placed once the band and the tunes are in the mix ([`ElectricSound::fight_form2`]), what comes after the K.O.
//! once the last bars are ([`ElectricSound::after_form2`]). When what happens is in [`bf_core::thunder`].

use std::cell::RefCell;
use std::collections::BTreeMap;

use bf_core::dmath;
use bf_core::event::Event;
use bf_core::py::round_nd;
use bf_core::thunder::{cube, dud, ends, legs, smash};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::MusicCtx;
use bf_sound::synth::{self, FILTER_O};
use bf_sound::traits::{Played, Sound};
use bf_sound::voice::engine2::amp::{self, Amp};
use bf_sound::voice::engine2::play::{Bend, Mute, Play, Technique};

use super::things;
use super::{ElectricSound, MusicError, Samples, bad, zap};

/// The half beat before a thunder.
const NOTHING: f64 = 0.5;
/// How hard a thunder is pressed together, so that it is loud and not only high.
const DENSE: f64 = 2.8;
/// The Composed arrangement's band stands higher against the effects than Classic's: so much louder is everything here.
const COMPOSED: f64 = 1.55;
/// How quickly everything is gone, and there again, seconds.
const GOES: f64 = 0.012;
const COMES: f64 = 0.004;

/// How loud its things are on the effects' bus (their loudest sample).
mod loud {
    /// The thunder, by its size ([`super::Stage`]).
    pub const THUNDER: [f64; 5] = [0.95, 1.05, 1.12, 1.25, 1.4];
    /// One that hits nobody.
    pub const EMPTY: f64 = 0.62;
    pub const CHUG: f64 = 0.34;
    pub const FUSE: f64 = 0.085;
    pub const TOCK: f64 = 1.0;
    pub const HUM: f64 = 0.14;
    pub const CLANK: f64 = 1.1;
    pub const WHUMP: f64 = 0.95;
    pub const CLICK: f64 = 1.0;
    pub const TAP: f64 = 0.80;
    pub const STRING: f64 = 0.36;
}

/// Its notes in dropped D, over the lowest root: the six open strings, the lowest last.
const OPEN: [i32; 6] = [26, 21, 17, 12, 7, 0];
/// TAPPING: the step of the scale of each foot, from an octave up down to the root.
const TAPS: [usize; 8] = [8, 5, 7, 4, 5, 3, 4, 1];
/// What it taps, bored, on the enemy it sits on.
const BORED: [usize; 4] = [8, 10, 8, 5];

/// How big a thunder is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Stage {
    Four,
    Two,
    One,
    Long,
    /// GUITAR SMASH's clap, and the one behind its back when it has won.
    Clap,
}

impl Stage {
    fn of(wait: i64, long: bool) -> Stage {
        match (wait, long) {
            (_, true) => Stage::Long,
            (4, _) => Stage::Four,
            (2, _) => Stage::Two,
            _ => Stage::One,
        }
    }

    /// How long it is, seconds; how hard it tears; how much it rolls; how much of the note under it there is.
    fn make(self) -> (f64, f64, f64, f64) {
        match self {
            Stage::Four => (1.5, 0.45, 0.65, 0.0),
            Stage::Two => (1.3, 0.6, 0.6, 0.5),
            Stage::One => (1.1, 0.75, 0.6, 0.9),
            Stage::Long => (2.0, 0.8, 0.9, 1.0),
            Stage::Clap => (2.6, 0.85, 1.0, 1.0),
        }
    }

    fn loud(self) -> f64 {
        loud::THUNDER[self as usize]
    }
}

/// Who gives way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Who {
    /// Its own written tune.
    Tune,
    /// The band and both tunes; the effects go on.
    Music,
    /// Everything there is.
    All,
}

/// From `a` to `z` they play `to` times as loud; they take `go` seconds to get there and `back` to come back.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    who: Who,
    a: f64,
    z: f64,
    to: f64,
    go: f64,
    back: f64,
}

impl Dip {
    fn gain(&self, t: f64) -> f64 {
        let down = ((t - self.a + self.go) / self.go.max(1e-6)).clamp(0.0, 1.0);
        let up = ((t - self.z) / self.back.max(1e-6)).clamp(0.0, 1.0);
        1.0 - (1.0 - self.to) * (down - up).max(0.0)
    }
}

/// What the enemy sounds like from `a` to `z`: under a steel box, or clipped square.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Change {
    a: f64,
    z: f64,
    square: bool,
    /// It is itself that is in there.
    own: bool,
}

/// The fight as the ear has it: who gives way when, and to whom something is done.
#[derive(Debug, Default)]
struct Plan {
    dips: Vec<Dip>,
    changes: Vec<Change>,
}

/// Its own events, in order.
struct Mine<'a>(Vec<&'a Event>);

impl<'a> Mine<'a> {
    fn of(ctx: &'a MusicCtx, k: usize) -> Mine<'a> {
        Mine(
            ctx.rec
                .events
                .iter()
                .take_while(|e| e.t <= ctx.show.t_ko + 0.01)
                .filter(|e| e.who() == Some(k) && e.kind != "el_pose")
                .filter(|e| ["el_", "ela_", "elb_", "elc_"].iter().any(|p| e.kind.starts_with(p)))
                .collect(),
        )
    }

    /// The first of `kinds` after event `i`.
    fn next(&self, i: usize, kinds: &[&str]) -> Option<&'a Event> {
        self.0[i + 1..]
            .iter()
            .find(|e| kinds.contains(&e.kind.as_str()))
            .copied()
    }

    /// The event `kind` of bolt `n` after event `i`.
    fn bolt(&self, i: usize, kind: &str, n: i64) -> Option<&'a Event> {
        self.0[i + 1..].iter().find(|e| e.kind == kind && e.i(3) == n).copied()
    }
}

impl Plan {
    fn of(mine: &Mine, beat: f64, t_ko: f64) -> Plan {
        let mut p = Plan::default();
        for (i, e) in mine.0.iter().enumerate() {
            let t = e.t;
            let at = |b: f64| t + b * beat;
            match e.kind.as_str() {
                "el_catch" => {
                    let over = mine.bolt(i, "el_thunder", e.i(3)).map_or(t_ko, |q| q.t + 0.75 * beat);
                    p.dip(Who::Tune, t, over, 0.0, 0.06, 0.12);
                }
                "el_dud" => {
                    let late = mine
                        .bolt(i, "el_thunder", e.i(3))
                        .map_or(at(dud::LATE), |q| q.t)
                        .min(t_ko);
                    p.nothing(at(-NOTHING), late);
                }
                "el_thunder" => {
                    p.nothing(at(-NOTHING), t);
                    p.under(t, if e.i(7) != 0 { 1.6 } else { 0.8 } * beat, beat);
                }
                "ela_mark" => {
                    let end = mine.next(i, &["ela_pop", "ela_round", "ela_off"]).map_or(t_ko, |q| q.t);
                    p.dip(Who::Tune, t, end, 0.0, 0.06, 0.1);
                }
                "ela_clank" => {
                    p.under(t, 0.5 * beat, beat);
                    let end = mine.next(i, &["ela_pop", "ela_round", "ela_off"]).map_or(t_ko, |q| q.t);
                    let own = e.i(5) == 0;
                    let at = |b: f64| (t + (b - cube::CLANK) * beat).min(end);
                    let (inside, square) = if own {
                        (at(cube::ITSELF), at(cube::SQUARE))
                    } else {
                        (t, at(cube::CLICK))
                    };
                    p.changes.push(Change {
                        a: inside,
                        z: square,
                        square: false,
                        own,
                    });
                    p.changes.push(Change {
                        a: square,
                        z: end,
                        square: true,
                        own,
                    });
                }
                "ela_click" => p.nothing(at(-0.25), t),
                "ela_pop" => p.under(t, 0.5 * beat, beat),
                "elb_rise" => {
                    let end = mine.next(i, &["elb_up", "elb_off"]).map_or(t_ko, |q| q.t);
                    p.dip(Who::Tune, t, end, 0.0, 0.06, 0.1);
                    if let Some(s) = mine.next(i, &["elb_sit", "elb_off"]).filter(|q| q.kind == "elb_sit") {
                        p.nothing(s.t - (legs::SITS - legs::HUSH) * beat, s.t);
                        p.under(s.t, 0.7 * beat, beat);
                    }
                }
                "elc_dark" => {
                    let end = mine.next(i, &["elc_end"]).map_or(t_ko, |q| q.t);
                    p.dip(Who::Tune, t, end, 0.0, 0.05, 0.2);
                    // the lights take the band with them, and a lamp brings back a quarter of it each
                    p.dip(Who::Music, t + 0.085, at(smash::LAMPS[0]), 0.0, 0.05, 0.02);
                    for (j, q) in smash::LAMPS.windows(2).enumerate() {
                        p.dip(Who::Music, at(q[0]), at(q[1]), 0.25 * (j + 1) as f64, 0.0, 0.0);
                    }
                    if mine.next(i, &["elc_smash"]).is_some() {
                        p.nothing(at(smash::SMASH - NOTHING), at(smash::SMASH));
                    }
                    if mine.next(i, &["elc_clap"]).is_some() {
                        p.nothing(at(smash::HUSH), at(smash::CLAP));
                    }
                }
                _ => {}
            }
        }
        for d in &mut p.dips {
            d.z = d.z.min(t_ko);
        }
        p.dips.retain(|d| d.z > d.a);
        p.changes.retain(|c| c.z > c.a + 0.02);
        p
    }

    fn dip(&mut self, who: Who, a: f64, z: f64, to: f64, go: f64, back: f64) {
        self.dips.push(Dip {
            who,
            a,
            z,
            to,
            go,
            back,
        });
    }

    /// Nothing at all.
    fn nothing(&mut self, a: f64, z: f64) {
        self.dip(Who::All, a, z, 0.0, GOES, COMES);
    }

    /// The band under something big at `t`, for `secs`.
    fn under(&mut self, t: f64, secs: f64, beat: f64) {
        self.dip(Who::Music, t, t + secs, 0.45, 0.0, 0.8 * beat);
    }

    /// Whatever sounds from `t` on is cut at the next nothing.
    fn cut(&self, t: f64) -> f64 {
        self.dips
            .iter()
            .filter(|d| d.who == Who::All && d.a > t + 1e-6)
            .map(|d| d.a)
            .fold(f64::INFINITY, f64::min)
    }

    /// Everybody in the mix gives way; `own` is its tune's bus.
    fn hush(&self, mix: &mut Mix, own: &str) {
        let names: Vec<String> = mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in &names {
            let b = mix.gives_way(name);
            for d in self.dips.iter().filter(|d| match d.who {
                Who::Tune => name == own,
                Who::Music => name != "fx",
                Who::All => true,
            }) {
                let i0 = ((d.a - d.go).max(0.0) * SRF) as usize;
                let i1 = (((d.z + d.back).max(0.0) * SRF) as usize).min(b.len());
                for (i, s) in b.iter_mut().enumerate().take(i1).skip(i0) {
                    let g = d.gain(i as f64 / SRF);
                    s[0] *= g;
                    s[1] *= g;
                }
            }
        }
    }
}

/// One side of a bus under a steel box: only its lows come out, and they boom.
fn boxed(x: &[f64]) -> Vec<f64> {
    synth::bp(x, 90.0, 420.0, FILTER_O).iter().map(|v| 1.4 * v).collect()
}

/// `x` clipped square at its own pitch, as loud as it was.
fn squared(x: &[f64]) -> Vec<f64> {
    let top = synth::hp(x, 200.0, FILTER_O);
    let level = |x: &[f64]| (x.iter().map(|v| v * v).sum::<f64>() / x.len().max(1) as f64).sqrt();
    let was = level(x);
    if was < 1e-6 {
        return x.to_vec();
    }
    let drive = 6.0 / was;
    let y: Vec<f64> = top.iter().map(|v| dmath::tanh(drive * v)).collect();
    let y = synth::lp(&y, 3800.0, FILTER_O);
    // (a square wave sounds louder than it is)
    let g = 0.85 * was / level(&y).max(1e-9);
    y.iter().map(|v| v * g).collect()
}

/// Bus `name` from `a` to `z` through `f`.
fn change(mix: &mut Mix, name: &str, a: f64, z: f64, f: impl Fn(&[f64]) -> Vec<f64>) {
    if !mix.bus_names().contains(&name) {
        return;
    }
    let b = mix.bus_mut(name);
    let (i0, i1) = (
        ((a.max(0.0) * SRF) as usize).min(b.len()),
        ((z.max(0.0) * SRF) as usize).min(b.len()),
    );
    let fade = 0.008 * SRF;
    for c in 0..2 {
        let x: Vec<f64> = b[i0..i1].iter().map(|s| s[c]).collect();
        if x.is_empty() {
            return;
        }
        let y = f(&x);
        for (i, (s, y)) in b[i0..i1].iter_mut().zip(y).enumerate() {
            let k = (i as f64 / fade).min((i1 - i0 - i) as f64 / fade).clamp(0.0, 1.0);
            s[c] += (y - s[c]) * k;
        }
    }
}

/// Its hands on the strings, and where what they do is put.
struct Desk<'a, 'b> {
    ctx: &'a MusicCtx<'b>,
    mix: &'a mut Mix,
    me: &'a ElectricSound,
    plan: &'a Plan,
    beat: f64,
    /// Nothing new starts after this.
    end: f64,
    gain: f64,
    /// The thunders it has made, by size and root.
    made: RefCell<BTreeMap<(Stage, i32), Vec<f64>>>,
}

/// `x` through the stack, driven `drive` times as hard as its loudest sample at 1 would.
fn stack(x: &[f64], drive: f64) -> Vec<f64> {
    let x: Vec<f64> = things::full(x.to_vec()).iter().map(|v| v * drive).collect();
    things::full(amp::run(&x, &Amp::HIGH_GAIN, SRF))
}

/// `x` for `secs`, and let go within `fade`.
fn upto(mut x: Vec<f64>, secs: f64, fade: f64) -> Vec<f64> {
    x.truncate(things::samples(secs));
    let n = x.len();
    let f = (things::samples(fade)).clamp(1, n.max(1));
    for (i, v) in x.iter_mut().enumerate().skip(n.saturating_sub(f)) {
        let u = (n - i) as f64 / f as f64;
        *v *= u * u;
    }
    x
}

/// Where a thing on the floor at `p` is heard: left and right as the picture has it.
fn place(p: [f64; 2]) -> f64 {
    let right = [std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2];
    ((p[0] * right[0] + p[1] * right[1]) / 4.5).clamp(-0.55, 0.55)
}

impl Desk<'_, '_> {
    /// The root it is tuned to at `t`: the chord's, round the low D.
    fn root(&self, t: f64) -> Result<i32, MusicError> {
        let h = &self.ctx.harmony;
        h.root_above(h.chord_at(t.max(0.0)), 33).map_err(bad)
    }

    /// Step `n` (1 to 10) of the song's scale over the root at `t`.
    fn step(&self, t: f64, n: usize) -> Result<i32, MusicError> {
        let r = self.root(t)?;
        let h = &self.ctx.harmony;
        let mut s = [r, r + 2, r + 3, r + 5, r + 7, r + 8, r + 10];
        let up = h.scale_notes(r, r + 11, Some(h.chord_at(t.max(0.0)))).map_err(bad)?;
        if up.len() == 7 {
            s.copy_from_slice(&up);
        }
        let n = n.max(1) - 1;
        Ok(s[n % 7] + 12 * (n / 7) as i32)
    }

    /// One string, as the pickup has it.
    fn string(&self, m: i32, dur: f64, how: Technique, mute: Mute, bend: Option<Bend>) -> Samples {
        let play = Play {
            technique: how,
            mute,
            bend,
            ..Play::plain(f64::from(m), round_nd(dur, 3), 0.9)
        };
        let pp = &self.ctx.cfg[self.me.k].pp;
        Ok(self.ctx.note_played(pp, &play, round_nd(dur + 0.3, 2))?.to_vec())
    }

    /// Several at once through one stack, `spread` seconds apart: each `(note, how loud)`.
    fn chord(&self, ms: &[(i32, f64)], spread: f64, dur: f64, mute: Mute, drive: f64) -> Samples {
        let mut parts = Vec::new();
        for (j, &(m, g)) in ms.iter().enumerate().filter(|(_, (_, g))| *g > 0.0) {
            parts.push((
                j as f64 * spread,
                g,
                things::full(self.string(m, dur, Technique::Picked, mute, None)?),
            ));
        }
        Ok(stack(&things::together(&parts), drive))
    }

    /// The thunder over root `r`.
    fn thunder(&self, stage: Stage, r: i32) -> Samples {
        if let Some(x) = self.made.borrow().get(&(stage, r)) {
            return Ok(x.clone());
        }
        let (secs, crack, roll, under) = stage.make();
        let own = [(r - 12, 0.8 * under), (r, 1.0), (r + 7, 0.9), (r + 12, 0.8)];
        let die = |x: Vec<f64>| {
            let n = x.len().max(1) as f64;
            x.iter()
                .enumerate()
                .map(|(i, v)| v * dmath::pow(1.0 - i as f64 / n, 1.6))
                .collect::<Vec<f64>>()
        };
        let mut parts = vec![
            (
                0.0,
                0.9,
                die(upto(self.chord(&own, 0.004, secs, Mute::Open, 9.0)?, secs, 0.1)),
            ),
            (0.0, 1.0, things::air(secs, crack, roll, 700 + stage as u64)),
        ];
        if stage >= Stage::Long {
            // a second guitar, an octave down
            let low = [(r - 12, 1.0), (r - 5, 0.8), (r, 0.7)];
            parts.push((
                0.012,
                0.7,
                die(upto(self.chord(&low, 0.006, secs, Mute::Open, 9.0)?, secs, 0.1)),
            ));
        }
        if under > 0.0 {
            let f = synth::mtof(f64::from(r - 12));
            parts.push((0.0, 0.55 * under, things::sub(0.8 * secs, f)));
        }
        let x: Vec<f64> = things::together(&parts)
            .iter()
            .map(|v| dmath::tanh(DENSE * v))
            .collect();
        let x = things::full(x);
        self.made.borrow_mut().insert((stage, r), x.clone());
        Ok(x)
    }

    /// The palm on the strings: `secs` of the chord, and with the octave below it if `low`.
    fn chug(&self, t: f64, secs: f64, low: f64) -> Samples {
        let r = self.root(t)?;
        let x = self.chord(&[(r - 12, low), (r, 1.0), (r + 7, 0.6)], 0.002, secs, Mute::Muted, 6.0)?;
        Ok(upto(x, secs, 0.03))
    }

    /// `x` at `t`, its loudest sample at `gain`, heard at `pan`; it is over when there is nothing.
    fn put(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        self.held(x, t, gain, pan, f64::INFINITY);
    }

    /// The same, let go at `until`.
    fn held(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64, until: f64) {
        if t > self.end || x.is_empty() {
            return;
        }
        let room = self.plan.cut(t).min(until) - t;
        if room <= 0.003 {
            return;
        }
        let long = x.len() as f64 / SRF;
        let x = if long > room { upto(x, room, GOES) } else { x };
        self.place(x, t, gain, pan);
    }

    /// The same, whether there is nothing or not.
    fn place(&mut self, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        self.mix.place("fx", &Sig::Mono(x), t, self.gain * gain, pan);
    }
}

/// WAIT FOR IT: the bolts.
fn bolts(d: &mut Desk, mine: &Mine, i: usize) -> Played {
    let e = mine.0[i];
    let (t, beat) = (e.t, d.beat);
    let seed = 100 + 17 * i as u64;
    match e.kind.as_str() {
        "el_catch" => {
            // the plug is touched; the string is touched at its middle
            let me = 0.6 * d.me.pan();
            d.put(things::tick(seed), t, 0.30, me);
            d.held(things::hum(beat), t, loud::HUM, me, e.f(6));
            let r = d.root(t)?;
            let x = d.string(r + 12, 1.6 * beat, Technique::Harmonic(2), Mute::Open, None)?;
            d.put(stack(&x, 1.2), t, 0.12, me);
        }
        "el_aim" if e.i(4) != 0 => {
            // (it goes over its shoulder and is in the air until it lands)
            let lands = mine.bolt(i, "el_plant", e.i(3)).map_or(t + 0.5 * beat, |q| q.t);
            let secs = (lands - t).clamp(0.08, 0.6);
            d.put(things::fwip(secs, seed), t, 0.22, 0.0);
        }
        "el_plant" => {
            let (n, how) = (e.i(3), e.i(4));
            let pan = place([e.f(5), e.f(6)]);
            let on = how == 1 || how == 2;
            d.put(things::tock(seed), t, loud::TOCK * if on { 1.0 } else { 0.7 }, pan);
            if how == 2 {
                d.put(zap(0.09, seed, 5200.0, 900.0)?, t, 0.16, pan);
            }
            let silent = mine.bolt(i, "el_dud", n).or(mine.bolt(i, "el_thunder", n));
            let due = silent.map_or(e.f(7), |q| q.t);
            let burns = due - NOTHING * beat - t;
            if burns > 0.05 {
                d.put(things::fuse(burns, beat, seed), t, loud::FUSE, pan);
            }
            // its palm: a chug on each beat, shorter and shorter
            for j in 1..=6u32 {
                let at = due - f64::from(j) * beat;
                if at < t + 0.3 * beat {
                    break;
                }
                let secs = [0.08, 0.13, 0.18][(j as usize - 1).min(2)];
                let x = d.chug(at, secs, 0.0)?;
                d.put(x, at, loud::CHUG, 0.6 * d.me.pan());
            }
        }
        "el_dud" => {
            // the drummer fell for it; and for a whole bar there is only what it does itself
            let at = |b: f64| t + b * beat;
            let inside = |d: &mut Desk, x: Vec<f64>, b: f64, g: f64, pan: f64| {
                if at(b) <= d.end {
                    d.place(x, at(b), g, pan);
                }
            };
            let pan = place([e.f(4), e.f(5)]);
            inside(d, things::kick(), 0.0, 0.50, 0.0);
            for (j, b) in dud::STEPS.into_iter().enumerate() {
                inside(d, things::boot(seed + j as u64), b, 0.26, 0.5 * pan);
            }
            inside(d, things::tock(seed + 5), dud::KNOCK, 0.62, pan);
            // it looks for its glasses, and has them
            for (b, g) in [(dud::FALLEN, 0.30), (dud::ON, 0.26)] {
                inside(d, things::glasses(seed + 7), b, g, 0.5 * pan);
            }
        }
        "el_thunder" if e.i(12) != 0 => {
            // the corner post takes it
            d.put(things::clank(seed), t + 0.02, 0.42, place([e.f(4), e.f(5)]));
        }
        _ => {}
    }
    Ok(())
}

/// The great blows. No silence of anybody's may swallow them, so they come when everything else is in the mix.
fn great(d: &mut Desk, e: &Event, seed: u64) -> Played {
    let t = e.t;
    match e.kind.as_str() {
        "el_thunder" => {
            let pan = 0.4 * place([e.f(4), e.f(5)]);
            let stage = Stage::of(e.i(6), e.i(7) != 0);
            let on = e.i(9) != 0 || e.i(10) != 0;
            let mut x = d.thunder(stage, d.root(t)?)?;
            if e.i(11) != 0 {
                // (only when it goes wrong) the whole thing sags by a half tone
                x = bend_down(&x);
            }
            d.put(x, t, stage.loud() * if on { 1.0 } else { loud::EMPTY }, pan);
        }
        "elb_sit" if e.i(5) != 0 => {
            let x = d.thunder(Stage::One, d.root(t)?)?;
            d.put(x, t, 0.9 * Stage::One.loud(), 0.5 * place([e.f(3), e.f(4)]));
        }
        "elc_smash" => {
            let r = d.root(t)?;
            let six: Vec<(i32, f64)> = OPEN.iter().rev().map(|&m| (r + m, 1.0)).collect();
            let x = d.chord(&six, 0.006, 3.5 * d.beat, Mute::Open, 9.0)?;
            let n = x.len() as f64;
            let x: Vec<f64> = x
                .iter()
                .enumerate()
                .map(|(i, v)| v * dmath::pow(1.0 - i as f64 / n, 1.3))
                .collect();
            let f = synth::mtof(f64::from(r - 12));
            let x = things::together(&[
                (0.0, 0.9, x),
                (0.0, 1.0, things::splinters(seed)),
                (0.0, 0.7, things::sub(1.2, f)),
                (0.0, 0.5, things::air(1.8, 0.6, 0.6, seed)),
            ]);
            let x = things::full(x.iter().map(|v| dmath::tanh(2.2 * v)).collect());
            d.put(x, t, 1.2, 0.0);
        }
        "elc_clap" => {
            let x = d.thunder(Stage::Clap, d.root(t)?)?;
            d.put(x, t, Stage::Clap.loud(), 0.0);
        }
        _ => {}
    }
    Ok(())
}

/// `x` down by a half tone in its first quarter second and up again: a whammy bar.
fn bend_down(x: &[f64]) -> Vec<f64> {
    let mut at = 0.0;
    let mut out = Vec::with_capacity(x.len());
    while let Some(w) = x.get(at as usize..at as usize + 2) {
        let u = at - (at as usize) as f64;
        out.push(w[0] + (w[1] - w[0]) * u);
        let t = out.len() as f64 / SRF;
        let dip = (t / 0.12).min(1.0) * (1.0 - ((t - 0.25) / 0.3).clamp(0.0, 1.0));
        at += dmath::pow(2.0, -1.2 * dip / 12.0);
    }
    out
}

/// DISTORTION: the box, the switch, the cube.
fn boxes(d: &mut Desk, mine: &Mine, i: usize) -> Played {
    let e = mine.0[i];
    let (t, beat) = (e.t, d.beat);
    let seed = 5000 + 17 * i as u64;
    let at = |from: f64, b: f64| t + (b - from) * beat;
    match e.kind.as_str() {
        "ela_mark" => {
            let clank = mine.next(i, &["ela_clank", "ela_off"]).map_or(t + beat, |q| q.t);
            d.held(things::hum(clank - t), t, loud::HUM, 0.0, clank);
            d.put(things::fwip((clank - t).max(0.1), seed), t, 0.20, 0.0);
        }
        "ela_lock" => d.put(things::tick(seed), t, 0.25, place([e.f(3), e.f(4)])),
        "ela_clank" => {
            let pan = place([e.f(3), e.f(4)]);
            d.put(things::clank(seed), t, loud::CLANK, pan);
            let end = mine
                .next(i, &["ela_click", "ela_round", "ela_off"])
                .map_or(d.end, |q| q.t);
            let inside = |d: &mut Desk, x: Vec<f64>, b: f64, g: f64| {
                if at(cube::CLANK, b) < end {
                    d.put(x, at(cube::CLANK, b), g, pan);
                }
            };
            if e.i(5) != 0 {
                // somebody is in there; and somebody lands on it
                inside(d, things::knock(150.0, 0.03, seed + 1), 1.55, 0.30);
                inside(d, things::knock(132.0, 0.03, seed + 2), 1.85, 0.34);
                inside(d, things::knock(260.0, 0.05, seed + 3), cube::ON, 0.40);
            } else {
                inside(d, things::creak(0.7 * beat, 330.0, seed + 4), cube::TILTS, 0.16);
                inside(d, things::boot(seed + 5), cube::UNDER, 0.22);
            }
        }
        "ela_click" => {
            let pan = place([e.f(3), e.f(4)]);
            d.put(things::click(seed), t, loud::CLICK, pan);
            d.put(things::fwip(0.4 * beat, seed), at(cube::CLICK, cube::OFF), 0.18, pan);
            // bare, and square: it tries to roll
            if at(cube::CLICK, cube::PLOP) < d.end {
                d.put(things::whump(0.1, seed), at(cube::CLICK, cube::PLOP), 0.30, pan);
            }
            let x = d.square(at(cube::CLICK, cube::BARE), 1, 0.35 * beat)?;
            d.put(x, at(cube::CLICK, cube::BARE), 0.20, pan);
        }
        "ela_edge" => {
            let pan = place([e.f(4), e.f(5)]);
            let n = e.i(3).clamp(1, 6) as usize;
            d.put(
                things::whump(0.3 + 0.12 * n as f64, seed),
                t,
                loud::WHUMP * (0.7 + 0.06 * n as f64),
                pan,
            );
            // each edge a step of the chord higher
            let x = d.square(t, [1, 3, 5, 8, 10, 12][n - 1], 0.3 * beat)?;
            d.put(x, t, 0.42, pan);
        }
        "ela_pop" => {
            let pan = place([e.f(3), e.f(4)]);
            d.put(things::pop(seed), t + 0.02, 0.50, pan);
            let r = d.root(t)?;
            let x = d.chord(
                &[(r - 12, 0.7), (r, 1.0), (r + 7, 0.9), (r + 12, 0.8)],
                0.004,
                1.2 * beat,
                Mute::Open,
                9.0,
            )?;
            d.put(upto(x, 1.4 * beat, 0.5 * beat), t, 0.50, 0.3 * pan);
        }
        "ela_self" => d.put(things::clank(seed), t, loud::CLANK, place([e.f(3), e.f(4)])),
        "ela_whump" => {
            let pan = place([e.f(3), e.f(4)]);
            d.put(things::whump(0.6, seed), t, 0.8 * loud::WHUMP, pan);
            // the same riff, but square
            let r = d.root(t)? + if e.i(5) == 0 { 0 } else { -2 };
            let f = synth::mtof(f64::from(r));
            let x: Vec<f64> = synth::square(f, things::samples(0.4 * beat), 0.5);
            let x = things::full(synth::lp(&x, 2600.0, FILTER_O));
            d.put(upto(x, 0.4 * beat, 0.05), t, 0.26, pan);
        }
        "ela_round" => d.put(things::pop(seed), t, 0.45, place([e.f(3), e.f(4)])),
        "ela_off" => {
            d.put(things::click(seed), t, 0.30, 0.0);
            d.put(things::knock(430.0, 0.04, seed + 1), t + 0.12, 0.25, 0.0);
        }
        _ => {}
    }
    Ok(())
}

impl Desk<'_, '_> {
    /// A note of the enemy's own instrument, clipped square: step `n` of the scale, in the middle of its register.
    fn square(&self, t: f64, n: usize, secs: f64) -> Samples {
        let foe = 1 - self.me.k;
        let (lo, hi) = self.ctx.voices[foe].register();
        let mut m = self.step(t, n)?;
        while m < (lo + hi) / 2 - 6 {
            m += 12;
        }
        let play = Play::plain(f64::from(m), round_nd(secs, 3), 0.9);
        let pp = &self.ctx.cfg[foe].pp;
        let x = self.ctx.note_played(pp, &play, round_nd(secs + 0.1, 2))?.to_vec();
        Ok(things::full(squared(&things::full(x))))
    }
}

/// TAPPING: the two legs.
fn taps(d: &mut Desk, mine: &Mine, i: usize) -> Played {
    let e = mine.0[i];
    let (t, beat) = (e.t, d.beat);
    let seed = 9000 + 17 * i as u64;
    match e.kind.as_str() {
        "elb_rise" => {
            // up on two bent strings
            let r = d.root(t)?;
            let from = t + legs::RISES * beat;
            let secs = (legs::RISEN - legs::RISES) * beat;
            for (j, m) in [r, r + 7].into_iter().enumerate() {
                let up = Bend {
                    cents: 1200.0,
                    at: 0.02,
                    over: 0.9 * secs,
                };
                let x = stack(&d.string(m, secs, Technique::Picked, Mute::Open, Some(up))?, 6.0);
                d.put(upto(x, secs, 0.04), from, 0.26, 0.5 * (2.0 * j as f64 - 1.0));
            }
            d.put(zap(0.3, seed, 700.0, 6000.0)?, from, 0.16, 0.0);
        }
        "elb_tap" => {
            let n = (e.i(6).clamp(0, 7)) as usize;
            let pan = place([e.f(4), e.f(5)]);
            let hit = e.i(7) != 0;
            let up = if n < 6 { 12 } else { 0 };
            let m = d.step(t, TAPS[n])? + up;
            let x = stack(&d.string(m, 0.45 * beat, Technique::Tapped, Mute::Open, None)?, 7.0);
            d.put(
                upto(x, 0.5 * beat, 0.05),
                t,
                loud::TAP * if hit { 1.2 } else { 1.0 },
                0.6 * pan,
            );
            // and one pulled off
            let off = d.step(t, TAPS[n].saturating_sub(2).max(1))? + up;
            let x = stack(&d.string(off, 0.2 * beat, Technique::Hammer, Mute::Open, None)?, 5.0);
            d.put(upto(x, 0.24 * beat, 0.04), t + 0.25 * beat, 0.14, 0.6 * pan);
            // the bolt it stands on
            d.put(zap(0.10, seed, 6500.0, 350.0)?, t, if hit { 0.30 } else { 0.18 }, pan);
            if hit {
                d.put(things::whump(0.0, seed), t, 0.34, pan);
            }
        }
        "elb_sit" => {
            let pan = 0.5 * place([e.f(3), e.f(4)]);
            if e.i(5) == 0 {
                // on nothing but the floor
                let x = d.chug(t, 0.2, 1.0)?;
                d.put(x, t, 0.60, pan);
                d.put(things::whump(0.7, seed), t, 0.80, pan);
                return Ok(());
            }
            for (j, n) in BORED.into_iter().enumerate() {
                let at = t + (0.5 + 0.25 * j as f64) * beat;
                let m = d.step(at, n)? + 12;
                let x = stack(&d.string(m, 0.2 * beat, Technique::Tapped, Mute::Open, None)?, 1.5);
                d.put(upto(x, 0.24 * beat, 0.03), at, 0.26, pan);
            }
        }
        "elb_up" => d.put(things::fwip(0.4 * beat, seed), t, 0.16, 0.0),
        "elb_off" => d.put(zap(0.25, seed, 5000.0, 160.0)?, t, 0.25, 0.0),
        _ => {}
    }
    Ok(())
}

/// GUITAR SMASH.
fn smashes(d: &mut Desk, mine: &Mine, i: usize) -> Played {
    let e = mine.0[i];
    let (t, beat) = (e.t, d.beat);
    let seed = 13000 + 17 * i as u64;
    let side = 0.7 * d.me.pan();
    match e.kind.as_str() {
        "elc_dark" => {
            d.put(things::relay(seed), t, 0.70, 0.0);
            // (somewhere an amp is still on)
            d.held(
                things::hum((smash::NOTHING) * beat),
                t + 0.2,
                0.045,
                0.0,
                t + smash::NOTHING * beat,
            );
        }
        "elc_chug" => {
            // the plank alone; the strings; and what is under them
            let (secs, low, g) = match e.i(3) {
                1 => (0.05, 0.0, 0.0),
                2 => (0.18, 0.0, 0.36),
                3 => (0.18, 0.7, 0.50),
                _ => (0.20, 1.0, 0.66),
            };
            d.put(things::boot(seed), t, 0.30, side);
            if g > 0.0 {
                let x = d.chug(t, secs, low)?;
                d.put(x, t, g, side);
            } else {
                d.put(things::tock(seed), t, 0.30, side);
            }
        }
        "elc_nothing" => {
            // the crowd stamps what it leaves out
            for (j, g) in [0.34, 0.42, 0.52].into_iter().enumerate() {
                let at = t + j as f64 * beat;
                if at <= d.end {
                    d.put(things::stamp(seed + 50 * j as u64), at, g, 0.0);
                }
            }
        }
        "elc_off" => d.put(things::glasses(seed), t + 0.1 * beat, 0.30, side),
        "elc_looks" => {
            d.put(things::creak(0.45 * beat, 210.0, seed), t, 0.30, 0.0);
            // the lowest string goes slack as the enemy drops
            let down = Bend {
                cents: -1000.0,
                at: 0.0,
                over: 0.9 * beat,
            };
            let at = t + (smash::DROPS - smash::LOOKS) * beat;
            let m = d.root(at)? + 12;
            let x = stack(
                &d.string(m, 1.1 * beat, Technique::Picked, Mute::Open, Some(down))?,
                2.0,
            );
            if at <= d.end {
                d.put(upto(x, 1.2 * beat, 0.3 * beat), at, 0.34, 0.0);
            }
        }
        "elc_string" => {
            // its six strings, the thinnest first, and each rings until the hush
            let j = (e.i(3).clamp(0, 5)) as usize;
            let r = d.root(t)?;
            let left = (smash::HUSH - smash::STRINGS - smash::STRING * j as f64) * beat;
            let x = stack(&d.string(r + OPEN[j], left, Technique::Picked, Mute::Open, None)?, 3.0);
            let pan = 0.35 - 0.14 * j as f64;
            d.put(upto(x, left, 0.05), t, loud::STRING, pan);
            d.put(things::fwip(0.12, seed), t, 0.14, pan);
            d.put(things::whump(0.0, seed), t + 0.02, 0.26, 0.0);
        }
        "elc_out" => {
            let at = |b: f64| t + (b - smash::OUT) * beat;
            let r = d.root(t)?;
            let x = d.string(r + 24, 0.3, Technique::Harmonic(2), Mute::Open, None)?;
            d.put(stack(&x, 1.0), t, 0.26, 0.0);
            let down = at(smash::DOWN);
            if down <= d.end {
                d.put(things::whump(0.3, seed), down, 0.44, 0.0);
            }
            for (j, b) in smash::LAMPS.into_iter().enumerate() {
                if at(b) <= d.end {
                    d.put(
                        things::knock(330.0, 0.02, seed + j as u64),
                        at(b),
                        0.30,
                        [-0.4, 0.4, -0.2, 0.2][j],
                    );
                }
            }
            if at(smash::GLASSES) <= d.end {
                d.put(things::glasses(seed + 9), at(smash::GLASSES), 0.24, side);
            }
        }
        _ => {}
    }
    Ok(())
}

impl ElectricSound {
    /// Whether this is the one who never looks back.
    pub(super) fn second_form(&self, ctx: &MusicCtx) -> bool {
        ctx.rec.form(self.k) >= 2
    }

    fn desk<'a, 'b>(&'a self, ctx: &'a MusicCtx<'b>, mix: &'a mut Mix, plan: &'a Plan, end: f64) -> Desk<'a, 'b> {
        Desk {
            ctx,
            mix,
            me: self,
            plan,
            beat: ctx.show.grid.beat,
            end,
            gain: if ctx.composed_on() { COMPOSED } else { 1.0 },
            made: RefCell::default(),
        }
    }

    /// Its name on the VS card: the wall of amps behind it.
    pub(super) fn title_form2(&self, ctx: &MusicCtx, mix: &mut Mix, t: f64) -> Played {
        let plan = Plan::default();
        let mut d = self.desk(ctx, mix, &plan, f64::MAX);
        let x = d.thunder(Stage::Two, d.root(0.0)?)?;
        d.place(x, t, 0.60, 0.6 * self.pan());
        Ok(())
    }

    /// The count-in: its palm on 3, 2 and 1, shorter and shorter.
    pub(super) fn count_in_form2(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let plan = Plan::default();
        let mut d = self.desk(ctx, mix, &plan, f64::MAX);
        for ((t, _), secs) in ctx.show.grid.count.into_iter().zip([0.18, 0.13, 0.08]) {
            let x = d.chug(t, secs, 0.0)?;
            d.put(x, t, 0.42, 0.6 * self.pan());
        }
        Ok(())
    }

    /// What gives way for it in the fight, and all it does there.
    pub(super) fn fight_form2(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let mine = Mine::of(ctx, self.k);
        let beat = ctx.show.grid.beat;
        let plan = Plan::of(&mine, beat, ctx.show.t_ko);
        let own = self.bus(ctx);
        let foe = ctx.bus_of(&ctx.show.names[1 - self.k]);
        for c in &plan.changes {
            let name = if c.own { &own } else { &foe };
            change(mix, name, c.a, c.z, if c.square { squared } else { boxed });
        }
        plan.hush(mix, &own);
        let mut d = self.desk(ctx, mix, &plan, ctx.show.t_ko + 0.01);
        for i in 0..mine.0.len() {
            bolts(&mut d, &mine, i)?;
            boxes(&mut d, &mine, i)?;
            taps(&mut d, &mine, i)?;
            smashes(&mut d, &mine, i)?;
        }
        Ok(())
    }

    /// It has lost: every string of it goes slack at once, and the plug comes out.
    pub(super) fn fall_apart_form2(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let t = ctx.show.t_hs;
        let plan = Plan::default();
        let mut d = self.desk(ctx, mix, &plan, f64::MAX);
        let r = d.root(t)?;
        let mut parts = Vec::new();
        for (j, m) in OPEN.into_iter().rev().enumerate() {
            let down = Bend {
                cents: -900.0 - 130.0 * ((j * 5) % 6) as f64,
                at: 0.03,
                over: 0.7 + 0.05 * ((j * 7) % 6) as f64,
            };
            let x = d.string(r + m, 1.1, Technique::Picked, Mute::Open, Some(down))?;
            parts.push((0.012 * j as f64, 1.0, things::full(x)));
        }
        let x = stack(&things::together(&parts), 6.0);
        d.put(upto(x, 1.1, 0.5), t, 0.55, 0.0);
        d.put(things::splinters(77), t, 0.70, 0.0);
        d.put(things::click(78), t + 1.1, 0.30, 0.0);
        d.put(things::hum(0.35), t + 1.1, 0.12, 0.0);
        Ok(())
    }

    /// Its great blows ([`great`]), and what comes after the K.O., over whatever the winner plays (`bf_core::thunder::ends`).
    pub(super) fn after_form2(&self, ctx: &MusicCtx, mix: &mut Mix) -> Played {
        let grid = &ctx.show.grid;
        let (hs, beat, till) = (ctx.show.t_hs, grid.beat, grid.t_reassemble);
        let mine = Mine::of(ctx, self.k);
        let fight = Plan::of(&mine, beat, ctx.show.t_ko);
        let mut d = self.desk(ctx, mix, &fight, ctx.show.t_ko + 0.01);
        for (i, e) in mine.0.iter().enumerate() {
            great(&mut d, e, 17_000 + 17 * i as u64)?;
        }
        let mut plan = Plan::default();
        if ctx.show.win != self.k {
            // its glasses go up, and come down on the winner; far away, somebody else waits for it
            let l = ends::Lost::of(hs, beat, till);
            let mut d = self.desk(ctx, mix, &plan, f64::MAX);
            d.put(things::whistle(l.gone - l.up, 700.0, 2600.0), l.up, 0.10, 0.0);
            d.put(things::whistle(l.lands - l.back, 2600.0, 800.0), l.back, 0.12, 0.0);
            d.put(things::glasses(91), l.lands, 0.50, 0.0);
            let far = synth::lp(&d.thunder(Stage::Clap, d.root(l.roll)?)?, 260.0, FILTER_O);
            // (it has far to go: no crack left, only the roll)
            let far: Vec<f64> = far
                .iter()
                .enumerate()
                .map(|(i, v)| v * (i as f64 / SRF / 0.35).min(1.0))
                .collect();
            d.put(things::full(far), l.roll, 0.34, 0.2);
            return Ok(());
        }
        let w = ends::Won::of(hs, beat, till);
        plan.nothing(w.boom - NOTHING * beat, w.boom);
        plan.under(w.boom, 1.5 * beat, beat);
        plan.hush(mix, "");
        let mut d = self.desk(ctx, mix, &plan, f64::MAX);
        d.put(
            things::fuse(w.boom - NOTHING * beat - hs, beat, 92),
            hs,
            1.6 * loud::FUSE,
            0.0,
        );
        for j in 0..ends::STEPS {
            let t = w.walks + j as f64 * beat;
            if t < w.boom - NOTHING * beat - 0.01 {
                let foot = if j % 2 == 0 { 0.12 } else { -0.12 };
                d.put(things::boot(93 + j as u64), t, 0.42, foot);
            }
        }
        let x = d.thunder(Stage::Clap, d.root(w.boom)?)?;
        d.put(x, w.boom, Stage::Clap.loud(), 0.0);
        if let Some([_, _, falls]) = w.looks {
            // and one last plank
            d.put(things::tock(97), falls, 0.62, 0.0);
            d.put(things::glasses(98), falls + 0.05, 0.30, 0.0);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use bf_core::event::Value;

    use super::*;

    fn ev(t: f64, kind: &str, fields: &[f64], whole: &[usize]) -> Event {
        let mut f = vec![Value::Int(0)];
        f.extend(fields.iter().enumerate().map(|(i, x)| {
            if whole.contains(&i) {
                Value::Int(*x as i64)
            } else {
                Value::Float(*x)
            }
        }));
        Event {
            t,
            kind: kind.into(),
            fields: f,
        }
    }

    fn at(p: &Plan, who: &[Who], t: f64) -> f64 {
        p.dips
            .iter()
            .filter(|d| who.contains(&d.who))
            .map(|d| d.gain(t))
            .product()
    }

    #[test]
    fn there_is_nothing_for_half_a_beat_before_a_thunder() {
        let beat = 0.4;
        let events = [
            ev(4.0, "el_catch", &[1.0, 2.0, 0.0, 4.4, 5.2], &[0, 1, 2]),
            ev(4.4, "el_plant", &[1.0, 1.0, 0.0, 0.0, 5.2, 2.1], &[0, 1]),
            ev(
                5.2,
                "el_thunder",
                &[1.0, 0.0, 0.0, 2.0, 0.0, 2.1, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
                &[0, 3, 4, 6, 7, 8, 9, 10],
            ),
        ];
        let p = Plan::of(&Mine(events.iter().collect()), beat, 30.0);
        assert_eq!(at(&p, &[Who::All], 5.0), 0.0);
        assert_eq!(at(&p, &[Who::All], 5.199), 0.0);
        assert_eq!(at(&p, &[Who::All], 5.21), 1.0);
        assert_eq!(at(&p, &[Who::All], 4.9), 1.0);
        // its own tune rests all the while; the band does not
        assert_eq!(at(&p, &[Who::Tune], 4.6), 0.0);
        assert_eq!(at(&p, &[Who::Music], 4.6), 1.0);
        // and what sounds is cut there
        assert!((p.cut(4.4) - 5.0).abs() < 1e-9);
        assert_eq!(p.cut(5.2), f64::INFINITY);
    }

    #[test]
    fn a_lamp_brings_back_a_quarter_of_the_band() {
        let beat = 0.4;
        let events = [ev(10.0, "elc_dark", &[0.0; 4], &[])];
        let p = Plan::of(&Mine(events.iter().collect()), beat, 60.0);
        let band = |b: f64| at(&p, &[Who::Music], 10.0 + b * beat);
        assert_eq!(band(3.0), 0.0);
        for (b, g) in [(17.25, 0.25), (17.75, 0.5), (18.25, 0.75), (18.75, 1.0)] {
            assert!((band(b) - g).abs() < 1e-9, "{b}: {}", band(b));
        }
    }

    #[test]
    fn square_is_as_loud_as_it_was_and_has_corners() {
        let x: Vec<f64> = (0..24_000)
            .map(|i| 0.1 * dmath::sin(dmath::TAU * 300.0 * i as f64 / SRF))
            .collect();
        let y = squared(&x);
        let level = |x: &[f64]| (x.iter().map(|v| v * v).sum::<f64>() / x.len() as f64).sqrt();
        assert!((level(&y) / level(&x) - 0.85).abs() < 0.02);
        // a square wave spends its time at its top
        let peak = y[8000..16_000].iter().fold(0.0f64, |m, v| m.max(v.abs()));
        assert!(level(&y[8000..16_000]) > 0.78 * peak);
    }
}
