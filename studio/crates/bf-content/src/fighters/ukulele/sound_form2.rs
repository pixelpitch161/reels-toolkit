//! UKULELE's part, form 2, IT SURFS EVERYTHING: a wave a bar, and the ukulele strums what the water does.
//!
//! The larger the wave, the lower the note and the longer the silence before it lands: the small one is on its way in the
//! strumming, the axe takes a rest in the air, and over the falls there is one low string, sixteen to the bar, louder and
//! louder, then a beat of nothing at all, and all of it at once. A cymbal is water here and nothing else is. FACEPALM lets a
//! string down four half steps and takes the band away until the coconuts have come; FLOOR IS LAVA has a riff, and the enemy
//! has to play it itself while it is ridden; HANG TEN is a line of an old waltz-slow farewell from Hawaii, played tenderly and
//! then as a surf band would, and its last note is when the enemy comes back down ([`moves`]).
//!
//! The band gives way ([`Dip`]) where a joke is a silence. Its own notes are as loud as the notes of a written tune times
//! their gain ([`Desk::say`]); water, wood, stone and drums go to the shared effects.

use bf_core::harmony::parse_chord;
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::player::loudest;
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::Played;
use bf_sound::voice::engine2::play::Technique;

mod moves;
mod noises;
mod strings;

use super::look::form2::finale;
use super::look::form2::story::Story;
use strings::Four;

/// The name the part's errors carry.
const H: &str = "UKULELE";
/// The open strings, G C E A.
const GCEA: Four = [67.0, 60.0, 64.0, 69.0];
/// How loud a note of its tune is on its bus over its loudest stretch of [`EAR`] seconds: 1 as a gain here.
const NOTE: f64 = 0.062;
const EAR: f64 = 0.15;
/// The most one of its own sounds may peak at on its bus.
const PEAK: f64 = 0.8;
/// How low the band goes in its silences, and the enemy's own notes with it.
const HUSH: f64 = 0.06;
const FOE: f64 = 0.3;

/// Whether the UKULELE on side `k` surfs: only the rework's brain says what it does this way.
pub(super) fn surfs(ctx: &MusicCtx, k: usize) -> bool {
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

    /// The tonic of the tune it knows (a major one: in a minor key, its relative's), as low as its lowest string lets the tune
    /// go: a fourth under it.
    fn tonic(&self) -> f64 {
        let h = &self.ctx.harmony;
        let minor = h.scale.contains(&3) && !h.scale.contains(&4);
        let pc = (h.key_pc + if minor { 3 } else { 0 }).rem_euclid(12);
        let from = self.open[1] as i32 + 5;
        f64::from((from..from + 12).find(|m| m.rem_euclid(12) == pc).unwrap_or(from))
    }

    /// The string that has `midi` nearest to its open end.
    fn on(&self, midi: f64) -> usize {
        (0..4)
            .filter(|&j| self.open[j] <= midi + 0.01)
            .max_by(|&a, &b| self.open[a].total_cmp(&self.open[b]))
            .unwrap_or(1)
    }

    /// One note, wherever the hand finds it.
    fn note(&mut self, midi: f64, t: f64, hard: f64, ring: f64, gain: f64) {
        let how = if hard > 0.6 {
            Technique::Nails
        } else {
            Technique::Fingers
        };
        let x = strings::pick(midi, self.on(midi), hard, ring, how, seed_at(t));
        self.say(x, t, gain);
    }

    /// A stroke down over the chord of the moment, `up` a stroke up.
    fn stroke(&mut self, up: bool, t: f64, ring: f64, gain: f64) -> Played {
        let c = self.shape(t)?;
        let (hard, gap, g) = if up { (0.6, 0.010, 0.62) } else { (0.85, 0.013, 0.95) };
        self.say(strings::roll(&c, hard, gap, up, ring, seed_at(t)), t, g * gain);
        Ok(())
    }

    /// Four fingers one after another over the strings: a stroke as wide as it gets.
    fn fan(&mut self, c: &Four, t: f64, ring: f64, gain: f64) {
        let mut x = Vec::new();
        for i in 0..4u32 {
            let y = strings::roll(
                c,
                0.7 + 0.1 * f64::from(i),
                0.006,
                false,
                ring,
                seed_at(t) + u64::from(i),
            );
            strings::add(&mut x, &y, 0.018 * f64::from(i), 0.45 + 0.18 * f64::from(i));
        }
        self.say(x, t, gain);
    }

    fn chunk(&mut self, c: &Four, t: f64, gain: f64) {
        self.say(strings::chunk(c, 0.95, seed_at(t)), t, 0.75 * gain);
        self.fx(noises::knock(0.35, seed_at(t)), t, 0.16 * gain);
    }

    /// The bass under it, an octave and more below its lowest string.
    fn bass(&mut self, midi: f64, t: f64, secs: f64, gain: f64) {
        let mut m = midi;
        while m > 45.0 {
            m -= 12.0;
        }
        self.fx(synth::bass(m, secs), t, 0.16 * gain);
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
            let b = self.mix.gives_way(name);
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

/// Everything it did, up to the K.O.
fn story(ctx: &MusicCtx, k: usize) -> Story {
    Story::of(ctx.rec, k).closed(ctx.show.t_ko)
}

// ------------------------------------------------------------------ the fight

/// Its part from FIGHT! to the K.O.
pub(super) fn play(ctx: &MusicCtx, mix: &mut Mix, k: usize, bus: &str) -> Played {
    let s = story(ctx, k);
    let mut d = Desk::new(ctx, mix, k, bus);
    d.over = ctx.show.t_ko;
    for w in &s.surfs {
        moves::wave(&mut d, w)?;
    }
    for w in &s.wipes {
        moves::wipeout(&mut d, w);
    }
    for p in &s.palms {
        moves::palm(&mut d, p)?;
    }
    for l in &s.lavas {
        moves::lava(&mut d, l)?;
    }
    if let Some(t) = &s.tube {
        moves::tube(&mut d, t)?;
    }
    Ok(())
}

/// The band's silences, and what the enemy's own instrument has to play in them.
pub(super) fn give_way(ctx: &MusicCtx, mix: &mut Mix, k: usize, bus: &str) -> Played {
    let s = story(ctx, k);
    let mut d = Desk::new(ctx, mix, k, bus);
    let t_ko = ctx.show.t_ko;
    let dips: Vec<Dip> = moves::silences(&s)
        .into_iter()
        .filter(|x| x.a < t_ko)
        .map(|x| Dip { z: x.z.min(t_ko), ..x })
        .collect();
    d.hush(&dips);
    d.over = t_ko;
    for l in &s.lavas {
        moves::ridden(&mut d, l)?;
    }
    if let Some(t) = &s.tube {
        moves::slides_off(&mut d, t)?;
    }
    Ok(())
}

// ------------------------------------------------------------------ before and after

/// The tune of HANG TEN, in half steps from its tonic: (beat, how far, how long).
type Line = [(f64, f64, f64)];
/// Its first line, two bars; and its last, a bar, whose end is the tonic on the next one.
const FIRST: [&Line; 2] = [
    &[(0.0, -3.0, 1.0), (1.0, 0.0, 1.0), (2.0, 5.0, 1.0), (3.0, -3.0, 1.0)],
    &[(0.0, -5.0, 1.0), (1.0, 0.0, 1.0), (2.0, 4.0, 2.0)],
];
const LAST: &Line = &[
    (0.0, -1.0, 1.0),
    (1.0, 0.0, 1.0),
    (2.0, 4.0, 0.5),
    (2.5, 2.0, 0.5),
    (3.0, -1.0, 1.0),
];

/// Its name on the card: all four strings at once, and the water it comes on.
pub(super) fn title_blast(ctx: &MusicCtx, mix: &mut Mix, k: usize, bus: &str, t: f64) -> Played {
    let mut d = Desk::new(ctx, mix, k, bus);
    // (a frame late: the video loops from a quiet end to here, and a pop on its first sample is a step)
    let t = t + 0.03;
    let c = d.open;
    d.fan(&c, t, 0.9, 1.35);
    d.fx(noises::knock(0.9, 1), t, 0.3);
    d.fx(noises::breaks(0.45, 2), t + 0.02, 0.34);
    d.say(strings::roll(&c, 0.6, 0.008, true, 0.3, 2), t + 0.5 * d.beat, 0.6);
    Ok(())
}

/// 3, 2, 1, FIGHT: it paddles.
pub(super) fn count_in(ctx: &MusicCtx, mix: &mut Mix, k: usize, bus: &str) -> Played {
    let mut d = Desk::new(ctx, mix, k, bus);
    let beat = d.beat;
    for (j, (t, _)) in ctx.show.grid.count.iter().take(3).enumerate() {
        let g = 0.8 + 0.1 * j as f64;
        d.stroke(false, *t, 0.45 * beat, g)?;
        d.stroke(true, *t + 0.5 * beat, 0.4 * beat, g)?;
        d.fx(noises::spray(0.16, 20 + j as u64), *t, 0.10 * g);
    }
    Ok(())
}

/// It lost: the tune's last line, and the board breaks before the end of it. Then the crab gets on one half: one tap, one note.
pub(super) fn fall_apart(ctx: &MusicCtx, mix: &mut Mix, k: usize) -> Played {
    let t = ctx.show.t_hs;
    let mut d = Desk::new(ctx, mix, k, "solo");
    let [crack, lie, on, out] = finale::breaks(&ctx.show.grid, t);
    let home = d.tonic();
    d.fx(noises::breaks(0.6, 61), t, 0.5);
    d.note(home, t, 0.5, 0.45 * d.beat, 0.9);
    let x = strings::upto(
        strings::pick(home - 1.0, d.on(home - 1.0), 0.5, 1.2, Technique::Fingers, 62),
        crack - t - 0.5 * d.beat,
        0.01,
    );
    d.say(x, t + 0.5 * d.beat, 0.9);
    d.fx(noises::creak(0.8 * d.beat, 63), crack - 0.8 * d.beat, 0.22);
    d.fx(noises::snap(64), crack, 0.8);
    d.fx(noises::knock(0.9, 65), lie, 0.4);
    d.fx(noises::knock(0.6, 66), lie + 0.12, 0.26);
    d.fx(noises::nail(67), on, 0.4);
    d.say(strings::harmonic(home, d.on(home), 0.5, 1.2 * d.beat), on, 0.6);
    d.fx(noises::surge(0.9 * d.beat, 0.1, 68), on + 0.2, 0.10);
    d.fx(noises::breaks(0.0, 69), out, 0.16);
    Ok(())
}

/// It won: its open strings on its name, slowly, one after another.
pub(super) fn stinger(ctx: &MusicCtx, mix: &mut Mix, k: usize, tw: f64) -> Played {
    let mut d = Desk::new(ctx, mix, k, "solo");
    let c = d.open;
    d.say(strings::roll(&c, 0.9, 0.05, false, 1.3, 64), tw, 1.4);
    d.fx(noises::knock(0.6, 65), tw, 0.18);
    Ok(())
}

/// What it plays for the evening, bar after bar: the first line, as long as there is time, and the last.
fn evening(bars: usize) -> Vec<(f64, f64, f64)> {
    let mut all = Vec::new();
    for n in 0..bars {
        let row = if n + 1 == bars { LAST } else { FIRST[n % 2] };
        all.extend(row.iter().map(|&(b, by, long)| (4.0 * n as f64 + b, by, long)));
    }
    if bars > 0 {
        all.push((4.0 * bars as f64, 0.0, 3.0));
    }
    all
}

/// It has won, and there is a swell a bar left in the sea, and one tune.
pub(super) fn solo(ctx: &MusicCtx, mix: &mut Mix, k: usize, t0: f64) -> Played {
    let mut d = Desk::new(ctx, mix, k, "solo");
    let grid = &ctx.show.grid;
    let beat = d.beat;
    let bars = ((grid.t_reassemble - t0) / grid.bar + 0.01).floor().max(0.0) as usize;
    let home = d.tonic();
    for (b, by, long) in evening(bars) {
        let t = t0 + b * beat;
        d.note(home + by, t, 0.62, (0.97 * long * beat).min(1.4), 1.45);
        if b % 4.0 == 0.0 {
            // (a low string under every bar, and all of them under the last note)
            let low = if by == 0.0 { home } else { home + 5.0 };
            d.bass(low, t, 1.6 * beat, 0.6);
        }
    }
    if bars > 0 {
        let c = d.open;
        d.say(
            strings::roll(&c, 0.6, 0.06, false, 1.4, 71),
            t0 + bars as f64 * grid.bar,
            1.0,
        );
    }
    for (n, t) in finale::swells(grid, t0).into_iter().enumerate() {
        d.fx(noises::surge(1.2 * beat, 0.25, 72 + n as u64), t - 1.1 * beat, 0.13);
        d.fx(noises::breaks(0.05, 82 + n as u64), t + 0.1 * beat, 0.10);
    }
    Ok(())
}

/// Its pieces fly home up the strings.
pub(super) fn reassemble(ctx: &MusicCtx, mix: &mut Mix, k: usize) -> Played {
    let mut d = Desk::new(ctx, mix, k, "solo");
    let grid = &ctx.show.grid;
    let run = [1, 2, 0, 3]
        .into_iter()
        .map(|j| (j, 0.0))
        .chain([1, 2, 0, 3].into_iter().map(|j| (j, 12.0)));
    for (i, (j, up)) in run.enumerate() {
        let t = ctx.q16(grid.t_reassemble + (grid.t_glide - grid.t_reassemble) * i as f64 / 8.0);
        let x = strings::pick(d.open[j] + up, j, 0.7, 0.2, Technique::Nails, 110 + i as u64);
        d.say(x, t, 0.75);
    }
    d.fx(noises::knock(0.5, 120), grid.t_glide, 0.2);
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

    /// However long the evening is, it ends with the last line, on the tonic, where the next bar begins.
    #[test]
    fn the_evening_ends_on_its_last_note() {
        assert!(evening(0).is_empty());
        for bars in 1..=5 {
            let e = evening(bars);
            assert_eq!(e.last().copied(), Some((4.0 * bars as f64, 0.0, 3.0)));
            let last: Vec<f64> = e[e.len() - 6..].iter().map(|n| n.1).collect();
            assert_eq!(last, [-1.0, 0.0, 4.0, 2.0, -1.0, 0.0]);
            assert!(
                e.windows(2).all(|w| (w[0].0 + w[0].2 - w[1].0).abs() < 1e-9),
                "no holes"
            );
        }
    }
}
