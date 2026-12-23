//! UKULELE's part, form 2, THE JUMPING FLEA: MY DOG HAS FLEAS, the tune every ukulele is tuned to, as a fight.
//!
//! The standard attack is the tune, one open string a beat: G it leaps, C it bites, E the enemy's leg comes up (and the
//! string is stopped, so the leg stands there in silence), A the enemy kicks itself. The tune never changes; the chords go on
//! under it. Then a bar of strumming, every stroke where the picture has it. FETCH! takes the A away twice: where it belongs
//! nothing happens and a nose goes into the ropes. FLEA CIRCUS puts the tune into circus trousers, and after a cannon the
//! whole ring can hear there is one harmonic, a beat late: minus one. BLESS YOU plays it at half speed for a nose as big as a
//! door, and leaves the last note out until nobody can stand it: the enemy plays it. All it won or lost with is the same four
//! notes again ([`finale::plays`]).
//!
//! The band gives way ([`Dip`]) where a joke is a silence. Its own notes are as loud as the notes of a written tune times
//! their gain ([`Desk::say`]); wood, iron, rope and powder go to the shared effects.

use bf_core::event::Event;
use bf_core::harmony::parse_chord;
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::loudest;
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::Played;
use bf_sound::voice::engine2::play::Technique;

use super::look::flea::finale::{self, Note};

mod noises;
mod strings;

use strings::Four;

/// The name the part's errors carry.
const H: &str = "UKULELE";
/// The open strings, G C E A: *my dog has fleas*.
const GCEA: Four = [67.0, 60.0, 64.0, 69.0];
/// How loud a note of its tune is on its bus over its loudest stretch of [`EAR`] seconds: 1 as a gain here.
const NOTE: f64 = 0.062;
const EAR: f64 = 0.15;
/// The most one of its own sounds may peak at on its bus.
const PEAK: f64 = 0.8;
/// How low the band goes in its silences, and the enemy's own notes with it.
const HUSH: f64 = 0.06;
const FOE: f64 = 0.3;

/// Whether the UKULELE on side `k` is the flea: only the rework's brain says what it does this way.
pub(super) fn is_flea(ctx: &MusicCtx, k: usize) -> bool {
    ctx.rec.events.iter().any(|e| e.kind == "uk_pose" && e.who() == Some(k))
}

/// How many half steps the whole ukulele is tuned up or down for a fight in `key`: C6 (or A minor 7, the same four strings)
/// becomes the key's own, by as little as it can.
fn tuning(key: i32, minor: bool) -> i32 {
    let by = (key - if minor { 9 } else { 0 }).rem_euclid(12);
    if by > 6 { by - 12 } else { by }
}

/// A seed from an event's time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// The band gives way from `a` to `z`, down to `to`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Dip {
    a: f64,
    z: f64,
    to: f64,
    /// How low the enemy's own notes go at the most.
    foe: f64,
    /// How long it takes to go, and to come back, in seconds.
    go: f64,
    back: f64,
}

impl Dip {
    /// A silence before something that has to be loud: gone at once, and back with the blow.
    fn before(a: f64, z: f64, to: f64) -> Dip {
        Dip {
            a,
            z,
            to,
            foe: FOE,
            go: 0.05,
            back: 0.02,
        }
    }

    fn gain(&self, t: f64) -> f64 {
        let down = ((t - self.a) / self.go.max(1e-6)).clamp(0.0, 1.0);
        let up = ((t - self.z) / self.back.max(1e-6)).clamp(0.0, 1.0);
        1.0 - (1.0 - self.to) * (down - up).max(0.0)
    }
}

/// One of its specials: its events, when it began, and when it was over (or broken off, or the fight was).
struct Special<'a> {
    of: Vec<&'a Event>,
    t0: f64,
    end: f64,
}

impl Special<'_> {
    fn at(&self, kind: &str) -> Option<f64> {
        self.of.iter().find(|e| e.kind == kind).map(|e| e.t)
    }

    /// When the `n`th event of `kind` was.
    fn nth(&self, kind: &str, n: usize) -> Option<f64> {
        self.of.iter().filter(|e| e.kind == kind).nth(n).map(|e| e.t)
    }
}

/// Where its sounds go.
struct Desk<'a, 'b> {
    ctx: &'a MusicCtx<'b>,
    mix: &'a mut Mix,
    k: usize,
    bus: String,
    pan: f64,
    beat: f64,
    /// When the fight is over: nothing new starts then.
    over: f64,
    open: Four,
}

impl<'a, 'b> Desk<'a, 'b> {
    fn new(ctx: &'a MusicCtx<'b>, mix: &'a mut Mix, k: usize, bus: &str) -> Desk<'a, 'b> {
        let h = &ctx.harmony;
        let minor = h.scale.contains(&3) && !h.scale.contains(&4);
        let by = f64::from(tuning(h.key_pc, minor));
        Desk {
            ctx,
            mix,
            k,
            bus: bus.to_string(),
            pan: if k == 0 { -0.2 } else { 0.2 },
            beat: ctx.show.grid.beat,
            over: f64::MAX,
            open: GCEA.map(|m| m + by),
        }
    }

    /// `x` on its own bus at `t`, `gain` times as loud as a note of a written tune.
    fn say(&mut self, x: Vec<f64>, t: f64, gain: f64) {
        let bus = self.bus.clone();
        self.say_on(&bus, x, t, gain, self.pan);
    }

    fn say_on(&mut self, bus: &str, x: Vec<f64>, t: f64, gain: f64, pan: f64) {
        let loud = loudest(&x, EAR);
        if t > self.over + 0.01 || loud < 1e-9 {
            return;
        }
        let peak = x.iter().fold(0.0f64, |p, v| p.max(v.abs()));
        let g = (gain * NOTE / loud).min(PEAK / peak);
        self.mix.place(bus, &Sig::Mono(x), t, g, pan);
    }

    /// `x` on the shared effects at `t`.
    fn fx(&mut self, x: Vec<f64>, t: f64, gain: f64) {
        if t <= self.over + 0.01 {
            self.mix.place("fx", &Sig::Mono(x), t, gain, self.pan);
        }
    }

    /// A long effect, stopped at `end`.
    fn fx_until(&mut self, x: Vec<f64>, t: f64, gain: f64, end: f64) {
        let x = strings::upto(x, end.min(self.over) - t, 0.04);
        if !x.is_empty() {
            self.fx(x, t, gain);
        }
    }

    /// The chord at `t` under the hand: on each string the first of its notes from the open one up.
    fn shape(&self, t: f64) -> Result<Four, MusicError> {
        let ch = parse_chord(self.ctx.harmony.chord_at(t.max(0.0))).map_err(|e| MusicError::new(H, e.to_string()))?;
        let pcs = ch.pcs();
        Ok(self.open.map(|o| {
            let o = o as i32;
            f64::from((o..o + 12).find(|m| pcs.contains(&m.rem_euclid(12))).unwrap_or(o))
        }))
    }

    /// Its home chord with the hand on it (C 0003, or A minor 2000), and the one that leads there politely (F 2010, D minor
    /// 2210): amen.
    fn amen(&self) -> (Four, Four) {
        let minor = self.ctx.harmony.scale.contains(&3) && !self.ctx.harmony.scale.contains(&4);
        let held = |f: Four| [0, 1, 2, 3].map(|j| self.open[j] + f[j]);
        if minor {
            (held([2.0, 2.0, 1.0, 0.0]), held([2.0, 0.0, 0.0, 0.0]))
        } else {
            (held([2.0, 0.0, 1.0, 0.0]), held([0.0, 0.0, 0.0, 3.0]))
        }
    }

    /// Open string `j`, plucked.
    fn string(&mut self, j: usize, t: f64, hard: f64, ring: f64, gain: f64) {
        let how = if hard > 0.6 {
            Technique::Nails
        } else {
            Technique::Fingers
        };
        let x = strings::pick(self.open[j], j, hard, ring, how, seed_at(t));
        self.say(x, t, gain);
    }

    /// The fourth note: the string, and the thumb on the wood under it.
    fn fleas(&mut self, t: f64, ring: f64, gain: f64) {
        self.string(3, t, 1.0, ring, gain);
        self.fx(noises::knock(0.9, seed_at(t)), t, 0.30 * gain);
    }

    /// The fourth note as large as this instrument gets: all four strings and the flat of the hand.
    fn all_four(&mut self, t: f64, ring: f64, gain: f64) {
        let x = strings::roll(&self.open.clone(), 1.0, 0.011, false, ring, seed_at(t));
        self.say(x, t, gain);
        self.fx(noises::knock(1.0, seed_at(t)), t, 0.30 * gain);
    }

    fn chunk(&mut self, t: f64, gain: f64) -> Played {
        let c = self.shape(t)?;
        self.say(strings::chunk(&c, 0.95, seed_at(t)), t, 0.75 * gain);
        self.fx(noises::knock(0.35, seed_at(t)), t, 0.16 * gain);
        Ok(())
    }

    /// One stroke of a strummed bar: 0 down, 1 up, 2 a chunk, 3 the hand lies on the strings.
    fn stroke(&mut self, kind: i64, t: f64, ring: f64, gain: f64) -> Played {
        let c = self.shape(t)?;
        match kind {
            0 => self.say(strings::roll(&c, 0.85, 0.013, false, ring, seed_at(t)), t, 0.95 * gain),
            1 => self.say(
                strings::roll(&c, 0.6, 0.010, true, 0.7 * ring, seed_at(t)),
                t,
                0.62 * gain,
            ),
            2 => self.chunk(t, 0.9 * gain)?,
            _ => {}
        }
        Ok(())
    }

    /// The note `midi` in the enemy's own voice, in the octave its instrument has it in.
    fn enemy(&mut self, midi: f64, t: f64, dur: f64, gain: f64) -> Played {
        let foe = 1 - self.k;
        let pp = self.ctx.cfg[foe].pp.clone();
        let x = self.ctx.note(&pp, midi, dur, round_nd(dur + 0.3, 2), 0.8)?.to_vec();
        let bus = self.ctx.bus_of(&self.ctx.show.names[foe]);
        self.say_on(&bus, x, t, gain, -self.pan);
        Ok(())
    }

    /// Everything gives way through `dips`: the band all the way, the enemy's own notes down to [`FOE`], what it says itself
    /// and the effects not at all.
    fn hush(&mut self, dips: &[Dip]) {
        let foe = self.ctx.bus_of(&self.ctx.show.names[1 - self.k]);
        let names: Vec<String> = self.mix.bus_names().iter().map(|s| (*s).to_string()).collect();
        for name in names.iter().filter(|n| **n != self.bus && *n != "fx") {
            let b = self.mix.bus_mut(name);
            for d in dips {
                let floor = if *name == foe { d.foe } else { 0.0 };
                let d = Dip {
                    to: d.to.max(floor),
                    ..*d
                };
                let i0 = (d.a.max(0.0) * SRF) as usize;
                let i1 = (((d.z + d.back) * SRF).max(0.0) as usize).min(b.len());
                for (i, s) in b.iter_mut().enumerate().take(i1).skip(i0) {
                    let g = d.gain(i as f64 / SRF);
                    s[0] *= g;
                    s[1] *= g;
                }
            }
        }
    }
}

/// `m` in the octave where `register` has it: the nearest, or the one that sticks out the least.
fn within(m: f64, (lo, hi): (i32, i32)) -> f64 {
    let out = |x: f64| (f64::from(lo) - x).max(0.0) + (x - f64::from(hi)).max(0.0);
    (0..=5)
        .flat_map(|k| [-12.0 * f64::from(k), 12.0 * f64::from(k)])
        .fold(m, |best, by| if out(m + by) < out(best) - 1e-9 { m + by } else { best })
}

/// What it did in the fight, in order.
fn mine<'a>(ctx: &'a MusicCtx, k: usize) -> Vec<&'a Event> {
    ctx.rec
        .events
        .iter()
        .take_while(|e| e.t <= ctx.show.t_ko + 0.01)
        .filter(|e| {
            e.who() == Some(k)
                && ["uk_", "ukf_", "ukc_", "ukb_"].iter().any(|p| e.kind.starts_with(p))
                && e.kind != "uk_pose"
        })
        .collect()
}

/// Its specials, each with its own events.
fn specials<'a>(mine: &[&'a Event], t_ko: f64) -> Vec<Special<'a>> {
    let mut all: Vec<Special> = Vec::new();
    for e in mine {
        let Some((_, what)) = e.kind.split_once('_') else {
            continue;
        };
        if e.kind.starts_with("uk_") {
            continue;
        }
        if what == "start" {
            all.push(Special {
                of: Vec::new(),
                t0: e.t,
                end: t_ko,
            });
        }
        if let Some(s) = all.last_mut() {
            s.of.push(e);
            if what == "end" {
                s.end = e.t.min(t_ko);
            }
        }
    }
    all
}

// ------------------------------------------------------------------ the fight

/// Its part from FIGHT! to the K.O.
pub(super) fn play(ctx: &MusicCtx, mix: &mut Mix, k: usize, bus: &str) -> Played {
    let mine = mine(ctx, k);
    let mut d = Desk::new(ctx, mix, k, bus);
    d.over = ctx.show.t_ko;
    for e in &mine {
        standard(&mut d, e)?;
    }
    for s in specials(&mine, ctx.show.t_ko) {
        match s.of[0].kind.as_str() {
            "ukf_start" => fetch(&mut d, &s)?,
            "ukc_start" => circus(&mut d, &s)?,
            "ukb_start" => sneeze(&mut d, &s)?,
            _ => {}
        }
    }
    Ok(())
}

/// The band's silences, and what the enemy cannot help doing in the longest.
pub(super) fn give_way(ctx: &MusicCtx, mix: &mut Mix, k: usize, bus: &str) -> Played {
    let mine = mine(ctx, k);
    let mut d = Desk::new(ctx, mix, k, bus);
    let beat = d.beat;
    let mut all = Vec::new();
    let specials = specials(&mine, ctx.show.t_ko);
    for s in &specials {
        let dips = match s.of[0].kind.as_str() {
            "ukf_start" => fetch_dips(s, beat),
            "ukc_start" => circus_dips(s, beat),
            _ => sneeze_dips(s, beat),
        };
        all.extend(
            dips.into_iter()
                .map(|x| Dip { z: x.z.min(s.end), ..x })
                .filter(|x| x.z > x.a + 0.05),
        );
    }
    d.hush(&all);
    // and in the longest of them nobody can stand it, the enemy least of all: it plays the note itself
    d.over = ctx.show.t_ko;
    for t in specials.iter().filter_map(|s| s.at("ukb_toot")) {
        let m = within(d.open[3], ctx.voices[1 - k].register());
        d.enemy(m, t, 0.12, 0.6)?;
    }
    Ok(())
}

/// MY DOG HAS FLEAS, and the bar of strumming.
fn standard(d: &mut Desk, e: &Event) -> Played {
    let beat = d.beat;
    let t = d.ctx.q16(e.t);
    match e.kind.as_str() {
        // MY: it leaps
        "uk_leap" if e.i(10) == 0 => d.string(0, t, 0.8, 0.95 * beat, 0.95),
        // DOG: it bites
        "uk_bite" => {
            let half = e.i(6) != 0;
            d.string(1, t, 0.8, if half { 0.45 } else { 0.95 } * beat, 1.0);
            d.fx(noises::knock(0.15, seed_at(t)), t, 0.12);
        }
        // HAS: the leg comes up, and hangs there without a sound
        "uk_cock" => d.string(2, t, 0.72, 0.42 * beat, 0.95),
        // FLEAS
        "uk_kick" => {
            let soft = if e.i(12) != 0 { 0.75 } else { 1.0 };
            match (e.i(7), e.i(8)) {
                (1, 0) => d.string(3, t, 0.85, 0.35 * beat, 1.05 * soft),
                (1, _) => d.all_four(t, 0.9 * beat, 1.35 * soft),
                _ => d.fleas(t, 0.8 * beat, 1.35 * soft),
            }
        }
        // on its back the dog plays on by itself, all paws
        "uk_pedal" => match e.i(3) {
            0 => {}
            4 => {
                d.chunk(t, 1.1)?;
                d.fx(noises::plop(160.0, 520.0, 0.09), t, 0.30);
            }
            n => {
                let j = if n % 2 == 0 { 3 } else { 1 };
                d.say(strings::muted(d.open[j], j, 0.8, seed_at(t)), t, 0.8);
                d.fx(noises::knock(0.3, seed_at(t)), t, 0.16);
            }
        },
        // the free hop after a miss is quiet; thrown off, the tune stops where it was
        "uk_miss" => d.say(strings::muted(d.open[1], 1, 0.7, seed_at(t)), t, 0.6),
        "uk_off" => d.chunk(t, 1.0)?,
        "uk_strum" => {
            let first = if e.i(3) == 0 { 1.08 } else { 1.0 };
            d.stroke(e.i(4), t, 0.75 * beat, first)?;
        }
        _ => {}
    }
    Ok(())
}

// ------------------------------------------------------------------ FETCH!

fn fetch(d: &mut Desk, s: &Special) -> Played {
    let (t0, beat) = (s.t0, d.beat);
    let b = move |n: f64| t0 + n * beat;
    let first = s.at("ukf_fake").is_some();
    let bonk = s.at("ukf_bonk");
    let until = bonk.unwrap_or(s.end);
    // the stick goes up, wags, swings: G, C, E
    for (j, t) in [b(0.0), b(1.0), b(2.0)].into_iter().enumerate() {
        if t < until - 0.05 {
            d.string(j, t, 0.8, if j == 2 { 0.5 } else { 0.95 } * beat, 1.0);
        }
    }
    // and nothing. (Somebody's nose is in the ropes.)
    if let Some(t) = s.nth("ukf_crash", 0) {
        d.fx_until(noises::creak(0.5 * beat, 11), t + 0.05, 0.42, until);
    }
    if first && s.nth("ukf_fake", 1).is_some() {
        // the smallest twitch there is
        for (j, n) in [4.0, 4.5, 5.0].into_iter().enumerate() {
            if b(n) < until - 0.05 {
                d.string(j, b(n), 0.32, 0.4 * beat, 0.5);
            }
        }
    }
    if let Some(t) = s.nth("ukf_crash", 1) {
        // DONG: an iron post, and the lowest note the enemy has
        d.fx(noises::post(3), t, 0.42);
        let low = f64::from(d.ctx.voices[1 - d.k].register().0);
        d.enemy(low, t, 0.4, 1.3)?;
    }
    if let (true, Some(t)) = (first, s.at("ukf_throw")) {
        // the stick turns over in the air
        for n in [0.0, 0.5] {
            d.fx(noises::nail(31 + n as u64), t + n * beat, 0.42);
        }
    }
    if let Some(t) = bonk {
        d.all_four(t, 1.6 * beat, 1.6);
        d.fx(noises::bonk(7), t, 0.62);
    }
    Ok(())
}

fn fetch_dips(s: &Special, beat: f64) -> Vec<Dip> {
    let mut dips = Vec::new();
    let b = |n: f64| s.t0 + n * beat;
    if s.nth("ukf_fake", 0).is_some() {
        // where the A belongs
        dips.push(Dip {
            a: b(2.55),
            z: b(3.9),
            to: HUSH,
            foe: FOE,
            go: 0.06,
            back: 0.05,
        });
    }
    if let (Some(_), Some(t)) = (s.nth("ukf_fake", 1), s.nth("ukf_crash", 1)) {
        dips.push(Dip::before(b(5.4), t - 0.02, HUSH));
    }
    if let Some(t) = s.at("ukf_bonk") {
        dips.push(Dip::before(t - 0.62 * beat, t - 0.02, 0.2));
    }
    dips
}

// ------------------------------------------------------------------ FLEA CIRCUS

fn circus(d: &mut Desk, s: &Special) -> Played {
    let beat = d.beat;
    let b = |n: f64| s.t0 + n * beat;
    let (boom, fire) = (s.at("ukc_boom"), s.at("ukc_fire"));
    let first = boom.or(fire).unwrap_or(s.end);
    let hides = s.at("ukc_panic");
    if boom.is_some_and(|t| t > b(2.5)) || (boom.is_none() && hides.is_none()) {
        // the tune in circus trousers, over fingertips and the big drum
        let run = [
            (0.0, 0, 0.0),
            (0.5, 0, -1.0),
            (0.75, 0, 0.0),
            (1.0, 1, 0.0),
            (1.5, 1, 2.0),
            (1.75, 1, 3.0),
            (2.0, 2, 0.0),
            (2.5, 2, -1.0),
            (2.75, 2, 0.0),
        ];
        for (n, j, by) in run {
            if b(n) < first - 0.05 {
                let hard = if n.fract() == 0.0 { 0.9 } else { 0.7 };
                let x = strings::pick(d.open[j] + by, j, hard, 0.3 * beat, Technique::Nails, seed_at(b(n)));
                d.say(x, b(n), if n.fract() == 0.0 { 1.05 } else { 0.85 });
            }
        }
        for i in 0..12u32 {
            let t = b(0.25 * f64::from(i));
            if t < first - 0.05 {
                d.fx(noises::knock(0.05, 60 + u64::from(i)), t, 0.14 + 0.016 * f64::from(i));
            }
        }
        for n in [0.0, 1.0, 2.0] {
            if b(n) < first - 0.05 {
                d.fx(noises::drum(0.7, 5), b(n), 0.34);
            }
        }
    } else {
        // everybody knows the act by now: two notes and a drum
        for (j, n) in [0.0, 1.0].into_iter().enumerate() {
            if b(n) < first.min(hides.unwrap_or(f64::MAX)) - 0.05 {
                d.string(j, b(n), 0.85, 0.9 * beat, 1.0);
                d.fx(noises::drum(0.7, 5), b(n), 0.34);
            }
        }
    }
    if let Some(t) = boom {
        d.fx(noises::boom(3), t, 1.8);
        d.fx(noises::knock(1.0, 4), t, 0.3);
    }
    if let Some(t) = s.at("ukc_land") {
        // MINUS ONE: the A at last, as one harmonic, a beat late
        d.say(strings::harmonic(d.open[3], 3, 0.55, 1.6 * beat), t, 0.55);
    }
    if let (Some(t), None) = (s.at("ukc_rise"), hides) {
        // the glass comes down to it: something very small holds a note
        let end = s.at("ukc_lens").unwrap_or(s.end);
        let x = strings::tremolo(d.open[1], 1, (end - t).max(0.1), beat / 6.0, 0.18, 0.34, 71);
        d.say(x, t, 0.5);
    }
    if let Some(t) = s.at("ukc_lens") {
        // ta-DAA
        let c = d.shape(t)?;
        let step = if s.at("ukc_hup").is_some_and(|h| h - t < 0.7 * beat) {
            0.25
        } else {
            0.5
        };
        d.say(strings::roll(&c, 0.7, 0.008, true, 0.2 * beat, 72), t, 0.75);
        d.say(
            strings::roll(&c, 1.0, 0.02, false, 0.9 * step * 2.0 * beat, 73),
            t + step * beat,
            1.15,
        );
    }
    if let Some(t) = s.at("ukc_hup") {
        d.string(1, t, 0.9, 0.3 * beat, 0.95);
        d.string(0, t, 0.9, 0.3 * beat, 0.8);
        d.chunk(t + 0.5 * beat, 0.8)?;
    }
    if let Some(t) = s.at("ukc_toss") {
        for n in 0..3u32 {
            d.fx(noises::nail(80 + u64::from(n)), t + f64::from(n) * beat / 3.0, 0.45);
        }
    }
    let inside = s.at("ukc_in");
    if let Some(t) = hides {
        // four paws on a wooden floor, and in it goes
        let end = inside.unwrap_or(s.end);
        let n = ((end - t) / (0.125 * beat)).floor().max(0.0) as u64;
        for i in 0..n {
            let at = t + 0.125 * beat * i as f64;
            d.fx(noises::nail(90 + i), at, if i % 2 == 0 { 0.42 } else { 0.26 });
        }
    }
    if let Some(t) = inside {
        d.fx(noises::plop(240.0, 88.0, 0.17), t, 0.42);
        let lit = s.at("ukc_fuse").unwrap_or(t + 0.25 * beat);
        if let Some(f) = fire.filter(|f| *f > lit + 0.1) {
            d.fx_until(noises::fizz(f - lit, 9), lit, 0.4, f - 0.01);
        }
    }
    if let Some(t) = s.at("ukc_look") {
        d.say(strings::harmonic(d.open[3], 3, 0.5, 0.9 * beat), t, 0.45);
    }
    if let Some(t) = fire {
        // and now the A is a real one
        d.fx(noises::boom(8), t, 2.0);
        d.all_four(t, 2.2 * beat, 1.7);
    }
    Ok(())
}

fn circus_dips(s: &Special, beat: f64) -> Vec<Dip> {
    let mut dips = Vec::new();
    if let Some(t) = s.at("ukc_boom") {
        let z = s.at("ukc_rise").unwrap_or(t + 2.9 * beat);
        dips.push(Dip {
            a: t + 0.4 * beat,
            z: z - 0.1,
            to: HUSH,
            foe: FOE,
            go: 0.12,
            back: 0.12,
        });
    }
    if let Some(t) = s.at("ukc_fire") {
        let quiet = s.at("ukc_look").unwrap_or(t - 1.15 * beat).max(t - 2.5 * beat);
        dips.push(Dip::before(quiet, t - 0.02, HUSH));
    }
    dips
}

// ------------------------------------------------------------------ BLESS YOU

fn sneeze(d: &mut Desk, s: &Special) -> Played {
    let beat = d.beat;
    let after = |t: f64| t < s.end + 0.01;
    d.chunk(s.t0, 1.1)?;
    if let Some(t) = s.at("ukb_tick") {
        // something out there in the dark has been touched
        d.fx(noises::nail(3), t, 0.6);
    }
    if let Some(t) = s.at("ukb_rise") {
        let end = s.at("ukb_nose").unwrap_or(s.end);
        d.fx_until(noises::creak((end - t).max(0.2) * 0.92, 17), t, 0.45, end);
    }
    if let Some(t) = s.at("ukb_nose") {
        // MY
        d.string(0, t, 0.7, 1.7 * beat, 1.0);
        d.fx(noises::knock(0.1, 18), t, 0.1);
    }
    let every = beat / 6.0;
    let (one, two) = (s.nth("ukb_ah", 0), s.nth("ukb_ah", 1));
    let lull = s.at("ukb_lull");
    if let Some(t) = one {
        // DOG, as long as there is air
        let z = two.unwrap_or(s.end);
        d.say(
            strings::tremolo(d.open[1], 1, (z - t - 0.04).max(0.1), every, 0.22, 0.6, 41),
            t,
            0.95,
        );
        d.fx_until(noises::gasp((z - t) * 0.86, 42), t, 0.32, z);
    }
    if let Some(t) = two {
        // HAS, and there it stops
        let z = lull.unwrap_or(s.end);
        d.say(
            strings::tremolo(d.open[2], 2, (z - t).max(0.1), every, 0.5, 1.0, 43),
            t,
            1.35,
        );
        d.fx_until(noises::gasp(z - t, 44), t, 0.6, z);
    }
    if let Some(t) = s.at("ukb_choo") {
        d.fx(noises::choo(2), t, 1.9);
        d.fx(noises::boom(12), t, 1.0);
        d.all_four(t, 2.4 * beat, 1.8);
    }
    if let Some(t) = s.at("ukb_bless").filter(|t| after(*t)) {
        let (f, c) = d.amen();
        d.say(strings::roll(&f, 0.7, 0.03, false, 0.9 * beat, 51), t, 1.0);
        if after(t + beat - 0.1) {
            d.say(strings::roll(&c, 0.55, 0.04, false, 1.6 * beat, 52), t + beat, 0.85);
        }
    }
    Ok(())
}

fn sneeze_dips(s: &Special, beat: f64) -> Vec<Dip> {
    let mut dips = Vec::new();
    let choo = s.at("ukb_choo");
    dips.push(Dip {
        a: s.t0 + 0.1 * beat,
        z: choo.unwrap_or(s.end) - 0.02,
        to: HUSH,
        foe: FOE,
        go: 0.3,
        back: if choo.is_some() { 0.02 } else { 0.3 },
    });
    if let (Some(t), Some(z)) = (s.at("ukb_lull"), choo) {
        // where the A belongs there is nothing at all
        dips.push(Dip {
            a: t,
            z: z - 0.02,
            to: HUSH,
            foe: 0.0,
            go: 0.08,
            back: 0.02,
        });
    }
    if let Some(t) = s.at("ukb_bless") {
        dips.push(Dip {
            a: t - 0.1,
            z: t + 1.7 * beat,
            to: 0.35,
            foe: FOE,
            go: 0.1,
            back: 0.5,
        });
    }
    dips
}

// ------------------------------------------------------------------ before and after

/// Its name on the card: all four at once, and the thumb.
pub(super) fn title_blast(ctx: &MusicCtx, mix: &mut Mix, k: usize, bus: &str, t: f64) -> Played {
    let mut d = Desk::new(ctx, mix, k, bus);
    // (a frame late: the video loops from a quiet end to here, and a pop on its first sample is a step)
    let t = t + 0.03;
    d.all_four(t, 0.9, 1.35);
    let c = d.open;
    d.say(strings::roll(&c, 0.6, 0.008, true, 0.3, 2), t + 0.5 * d.beat, 0.6);
    Ok(())
}

/// 3, 2, 1, FIGHT: my, dog, has, fleas.
pub(super) fn count_in(ctx: &MusicCtx, mix: &mut Mix, k: usize, bus: &str) -> Played {
    let mut d = Desk::new(ctx, mix, k, bus);
    for (j, (t, _)) in ctx.show.grid.count.iter().take(3).enumerate() {
        d.string(j, *t, 0.8, 0.9 * d.beat, 0.95);
    }
    Ok(())
}

/// It lost: all four strings, and then the peg slips: the A goes down to the E and stays there.
pub(super) fn fall_apart(ctx: &MusicCtx, mix: &mut Mix, k: usize) -> Played {
    let t = ctx.show.t_hs;
    let mut d = Desk::new(ctx, mix, k, "solo");
    let x = strings::roll(&d.open.clone(), 0.9, 0.05, false, 0.5 * d.beat, 61);
    d.say(x, t, 1.0);
    let x = strings::slack(d.open[3], 3, 0.95, 0.25 * d.beat, 1.1 * d.beat, 5.0);
    d.say(x, t + 0.5 * d.beat, 1.1);
    d.fx(noises::knock(0.8, 62), t, 0.3);
    d.fx(noises::creak(0.9 * d.beat, 63), t + 0.75 * d.beat, 0.1);
    Ok(())
}

/// It won: its home chord on its name.
pub(super) fn stinger(ctx: &MusicCtx, mix: &mut Mix, k: usize, tw: f64) -> Played {
    let mut d = Desk::new(ctx, mix, k, "solo");
    let c = d.amen().1;
    d.say(strings::roll(&c, 0.95, 0.018, false, 1.2, 64), tw, 1.5);
    d.fx(noises::knock(0.9, 65), tw, 0.25);
    Ok(())
}

/// It plays its tune to a sleeping dog, and waits for the last note, and the dog plays that.
pub(super) fn solo(ctx: &MusicCtx, mix: &mut Mix, k: usize, t0: f64) -> Played {
    let mut d = Desk::new(ctx, mix, k, "solo");
    let beat = d.beat;
    for (t, what) in finale::plays(&ctx.show.grid, t0) {
        match what {
            Note::Tune(j) => d.string(j, t, 0.8, if j == 2 { 0.7 } else { 0.95 } * beat, 1.5),
            Note::Thump => {
                d.string(3, t, 0.9, 1.0 * beat, 1.5);
                d.fx(noises::paw(66), t, 0.62);
            }
            Note::Down => d.stroke(0, t, 0.75 * beat, 1.35)?,
            Note::Up => d.stroke(1, t, 0.75 * beat, 1.35)?,
            Note::Chunk => d.stroke(2, t, 0.0, 1.35)?,
            Note::Stop => {}
        }
    }
    Ok(())
}

/// It lost, and there is a very small thing left: three hops, minus one; and every bar from now on somebody kicks himself.
/// Then its pieces fly home up the strings.
pub(super) fn reassemble(ctx: &MusicCtx, mix: &mut Mix, k: usize) -> Played {
    let mut d = Desk::new(ctx, mix, k, "solo");
    let grid = &ctx.show.grid;
    if let Some(land) = finale::comes_back(grid, ctx.show.t_solo) {
        for n in 0..3u32 {
            d.fx(noises::nail(100 + u64::from(n)), land - f64::from(3 - n) * d.beat, 0.4);
        }
        d.say(strings::harmonic(d.open[3], 3, 0.6, 1.4 * d.beat), land, 0.8);
        let mut bar = land;
        while bar + 3.6 * d.beat < grid.t_reassemble {
            for n in [3.0, 3.5] {
                let t = bar + n * d.beat;
                d.fx(noises::knock(0.7, seed_at(t)), t, 0.3);
            }
            bar += grid.bar;
        }
    }
    let run = [1, 2, 0, 3]
        .into_iter()
        .map(|j| (j, 0.0))
        .chain([1, 2, 0, 3].into_iter().map(|j| (j, 12.0)));
    for (i, (j, up)) in run.enumerate() {
        let t = ctx.q16(grid.t_reassemble + (grid.t_glide - grid.t_reassemble) * i as f64 / 8.0);
        let x = strings::pick(d.open[j] + up, j, 0.7, 0.2, Technique::Nails, 110 + i as u64);
        d.say(x, t, 0.75);
    }
    d.fx(synth::thud(0.12, 200.0, 90.0, 4), grid.t_glide, 0.12);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_tuned_to_the_fights_key_by_as_little_as_it_can() {
        assert_eq!(tuning(0, false), 0);
        assert_eq!(tuning(9, true), 0);
        assert_eq!((tuning(2, false), tuning(11, false)), (2, -1));
        for key in 0..12 {
            for minor in [false, true] {
                let by = tuning(key, minor);
                assert!((-5..=6).contains(&by), "{key} {minor}: {by}");
                let home = if minor { 9 } else { 0 };
                assert_eq!((home + by).rem_euclid(12), key);
            }
        }
    }

    #[test]
    fn the_enemy_plays_it_where_its_instrument_can() {
        assert_eq!(within(69.0, (60, 90)), 69.0);
        assert_eq!(within(69.0, (28, 50)), 45.0);
        assert_eq!(within(69.0, (74, 100)), 81.0);
    }

    #[test]
    fn a_silence_is_there_until_the_blow() {
        let d = Dip::before(10.0, 10.4, 0.1);
        assert!((d.gain(9.99) - 1.0).abs() < 1e-9);
        assert!((d.gain(10.2) - 0.1).abs() < 1e-9);
        assert!((d.gain(10.43) - 1.0).abs() < 1e-9);
    }
}
