//! ALTO CLARINET's part. Its fight is a tune: two notes lead into every WHACK (a slap on its low root), and each seat
//! has a figure that climbs the scale a note further than the last and lands when it throws them out: the folding chair
//! on the third, the office chair on the fifth, the recliner on the seventh, the sofa on the octave. So a promotion is
//! heard, 3 5 7 8. A seat's noises are its own (`foley`), and stay out of the clarinet's way.
//!
//! MUSICAL CHAIRS is the old round it is played to, in the song's own scale, twice as many notes each beat; ALTO! cuts the
//! whole band off before the last one, a shoe squeaks in the hole, and "pop goes the weasel" is the chair going.
//! CHAIR REACTION climbs a step for each chair that goes over while the chairs land lower and lower, shakes on the note
//! under the octave as the giant one teeters, and crashes on it. FIRST CHAIR walks down on its four legs, and when it
//! snaps shut the band stops: for three beats there is nothing but the alto clarinet, on its own, five quiet notes with
//! the last left hanging. Nobody has ever let it finish: when it wins, it does.
//!
//! (The composer writes its line under Composed; the line rests where the figures and the specials sound.)

use bf_core::event::Event;
use bf_core::harmony::HarmonyError;
use bf_core::py::{py_max, round_nd};
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::music::{MusicCtx, MusicError};
use bf_sound::synth;
use bf_sound::traits::{Bed, Played, Sound};
use bf_sound::voice::engine2::play::{Bend, Mute, Play, Swell, Technique, Vibrato};

pub(crate) mod foley;

/// The name the part's errors carry.
const H: &str = "ALTO CLARINET";

/// The lowest its low root goes (F sharp 2 up to F 3), and the top of the notes it is asked for.
const LOW: i32 = 42;
const TOP: i32 = 82;
/// The seats' figures, in steps of the scale: the notes a sixteenth apart that lead into the throw, and the note on it.
const FIGURE: [(&[i32], i32); 4] = [(&[1], 3), (&[1, 3], 5), (&[1, 3, 5], 7), (&[1, 3, 5, 6, 7], 8)];
/// Where the sofa's figure lands, in turn, so three sofas running are not one tune three times.
const SOFA: [i32; 3] = [8, 5, 3];
/// MUSICAL CHAIRS' round: beat, step, beats held; it is cut off before the step the ear waits for.
const ROUND: [(f64, i32, f64); 12] = [
    (0.0, 1, 0.6),
    (0.75, 1, 0.2),
    (1.0, 2, 0.6),
    (1.75, 2, 0.2),
    (2.0, 3, 0.2),
    (2.25, 5, 0.2),
    (2.5, 3, 0.2),
    (2.75, 1, 0.2),
    (3.0, 1, 0.11),
    (3.125, 2, 0.11),
    (3.25, 3, 0.11),
    (3.375, 4, 0.11),
];
/// FIRST CHAIR's solo: beat (from the start; the picture draws each note there), step, beats held.
const SOLO: [(f64, i32, f64); 5] = [
    (4.35, -2, 0.5),
    (4.9, 3, 0.52),
    (5.4, 2, 0.48),
    (5.9, 1, 0.48),
    (6.4, 0, 0.5),
];
/// The beats at which the shut-in enemy kicks (the picture's).
const KICKS: [f64; 4] = [4.65, 5.2, 5.75, 6.5];
/// How loud its noises are, all together.
const FX: f64 = 1.35;
/// How loud the band still is in a silence.
const HUSH: f64 = 0.0;

fn bad(e: HarmonyError) -> MusicError {
    MusicError::new(H, e.to_string())
}

/// A seed from a time, so two sounds of one kind are not the same samples.
fn seed_at(t: f64) -> u64 {
    (py_max(0.0, t) * 1000.0) as u64 % 9973
}

/// How a note is played.
#[derive(Clone, Copy, Debug, PartialEq)]
enum How {
    Plain,
    /// Hard, with an accent.
    Hard,
    /// Short, stopped by the tongue.
    Dry,
    Soft,
    Slap,
    Growl,
    Flutter,
    Shake,
    Subtone,
    Click,
    /// Slurred out of the note given.
    Slur(i32),
    /// The solo: swelling a little, with a late, slow vibrato.
    Sung(Option<i32>),
    /// Sliding this many cents over the note.
    Slide(f64),
}

/// The band's silences: `(from, to)`: from ALTO! to the grab, and from FIRST CHAIR's snap until it springs open.
fn silences(ev: &[&Event], beat: f64, t_ko: f64) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for (i, e) in ev.iter().enumerate() {
        let until = |kinds: [&str; 2]| {
            (ev[i + 1..].iter())
                .find(|n| kinds.contains(&n.kind.as_str()))
                .map_or(t_ko, |n| n.t)
        };
        match e.kind.as_str() {
            "ac_alto" => out.push((e.t, until(["ac_mend", "ac_mend"]).min(e.t + 0.5 * beat))),
            "ac_snap" => out.push((e.t, until(["ac_spring", "ac_gend"]))),
            _ => {}
        }
    }
    out.retain(|w| w.1 > w.0 + 0.05);
    out
}

/// The band's gain at `t` round a silence: gone in 12 ms, back at once.
fn hush_gain(t: f64, (a, b): (f64, f64)) -> f64 {
    if t < a || t >= b {
        return 1.0;
    }
    let back = ((b - t) / 0.004).min(1.0);
    1.0 - (1.0 - HUSH) * ((t - a) / 0.012).min(1.0) * back
}

/// ALTO CLARINET's part.
#[derive(Clone, Copy, Debug)]
pub struct AltoClarinetSound {
    k: usize,
}

impl AltoClarinetSound {
    /// The part of the fighter on side `k` (0 is the left corner).
    pub fn new(k: usize) -> AltoClarinetSound {
        AltoClarinetSound { k }
    }

    fn pan(&self) -> f64 {
        if self.k == 0 { -0.13 } else { 0.13 }
    }

    /// Its own events up to the K.O.
    fn mine<'a>(&self, ctx: &'a MusicCtx) -> Vec<&'a Event> {
        let t_ko = ctx.show.t_ko;
        (ctx.rec.events.iter())
            .take_while(|e| e.t <= t_ko + 0.01)
            .filter(|e| e.who() == Some(self.k) && e.kind.starts_with("ac_"))
            .collect()
    }

    /// Step `n` of the scale over the chord at `t`: 1 is its root near the bottom of the instrument, 8 the octave, 0
    /// the note that leads into 1, -2 the fifth below. The leading note is always a half step under.
    fn step(&self, ctx: &MusicCtx, t: f64, n: i32) -> Result<i32, MusicError> {
        // (a hit on the bar line belongs to the bar it opens, however its time was rounded)
        let ch = ctx.harmony.chord_at(t + 0.02);
        let root = ctx.harmony.root_above(ch, LOW).map_err(bad)?;
        let (oct, i) = ((n - 1).div_euclid(7), (n - 1).rem_euclid(7) as usize);
        let up = ctx.harmony.scale_notes(root, root + 11, Some(ch)).map_err(bad)?;
        let m = match (i, up.len()) {
            (0, _) => root,
            (6, _) => root + 11,
            (_, 7) => up[i],
            // a scale of another size: the major scale with the chord's own third
            _ => {
                let minor = ctx.harmony.chord_pcs(ch).map_err(bad)?.contains(&((root + 3) % 12));
                root + [0, 2, if minor { 3 } else { 4 }, 5, 7, 9][i]
            }
        };
        Ok(m + 12 * oct)
    }

    /// One note, `secs` long, played `how`.
    fn note(&self, ctx: &MusicCtx, m: i32, secs: f64, vel: f64, how: How) -> Result<Vec<f64>, MusicError> {
        let mut m = m;
        while m > TOP {
            m -= 12;
        }
        while m < LOW {
            m += 12;
        }
        let dur = round_nd(py_max(0.05, secs), 3);
        let base = Play::plain(f64::from(m), dur, round_nd(vel, 2));
        let tech = |technique| Play { technique, ..base };
        let play = match how {
            How::Plain => base,
            How::Hard => Play { accent: 0.9, ..base },
            How::Dry => Play {
                mute: Mute::Choked,
                accent: 0.2,
                ..base
            },
            How::Soft => tech(Technique::SoftTongue),
            How::Slap => tech(Technique::Slap),
            How::Growl => Play {
                accent: 0.6,
                ..tech(Technique::Growl)
            },
            How::Flutter => tech(Technique::Flutter),
            How::Shake => tech(Technique::Shake),
            How::Subtone => tech(Technique::Subtone),
            How::Click => tech(Technique::KeyClick),
            How::Slur(from) => Play {
                slur_from: Some(f64::from(from)),
                ..base
            },
            How::Sung(from) => Play {
                slur_from: from.map(f64::from),
                swell: Some(Swell {
                    from: 0.55,
                    to: 1.0,
                    over: round_nd(0.6 * dur, 3),
                }),
                vibrato: Some(Vibrato {
                    cents: 14.0,
                    hz: 5.0,
                    wait: round_nd(0.35 * dur, 3),
                }),
                ..base
            },
            How::Slide(cents) => Play {
                bend: Some(Bend {
                    cents,
                    at: round_nd(0.15 * dur, 3),
                    over: round_nd(0.8 * dur, 3),
                }),
                accent: 0.4,
                ..base
            },
        };
        let x = ctx.note_played(&ctx.cfg[self.k].pp, &play, round_nd(dur + 0.25, 3))?;
        Ok(x.to_vec())
    }

    /// The seventh over the chord at `t` as a note to land on: the chord's own if it has one, else the scale's (the
    /// leading note only leads).
    fn seventh(&self, ctx: &MusicCtx, t: f64) -> Result<i32, MusicError> {
        let ch = ctx.harmony.chord_at(t + 0.02);
        let root = ctx.harmony.root_above(ch, LOW).map_err(bad)?;
        let pcs = ctx.harmony.chord_pcs(ch).map_err(bad)?;
        if let Some(n) = [10, 11].into_iter().find(|n| pcs.contains(&((root + n) % 12))) {
            return Ok(root + n);
        }
        let up = ctx.harmony.scale_notes(root, root + 11, Some(ch)).map_err(bad)?;
        Ok(if up.len() == 7 { up[6] } else { root + 10 })
    }

    /// A step of the scale at `t`, placed on `bus`.
    #[allow(clippy::too_many_arguments)]
    fn say(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str, t: f64, n: i32, secs: f64, how: How, g: f64) -> Played {
        self.say_over(ctx, mix, bus, t, t, n, secs, how, g)
    }

    /// The same, a step of the scale over the chord at `over`: the notes of one figure are all over the chord it lands
    /// on, and a tune is over its own.
    #[allow(clippy::too_many_arguments)]
    fn say_over(
        &self,
        ctx: &MusicCtx,
        mix: &mut Mix,
        bus: &str,
        over: f64,
        t: f64,
        n: i32,
        secs: f64,
        how: How,
        g: f64,
    ) -> Played {
        let m = self.step(ctx, over, n)?;
        let x = self.note(
            ctx,
            m,
            secs,
            if g > 0.33 || matches!(how, How::Hard | How::Slap | How::Growl) {
                0.95
            } else {
                0.7
            },
            how,
        )?;
        mix.place(bus, &Sig::Mono(x), t, g, self.pan());
        Ok(())
    }

    fn fx(&self, mix: &mut Mix, x: Vec<f64>, t: f64, g: f64) {
        mix.place("fx", &Sig::Mono(x), t, FX * g, self.pan());
    }

    /// The figure of seat `seat` into the throw at `t`; `n` counts the sofas so far.
    fn figure(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str, t: f64, seat: usize, n: usize) -> Played {
        let s16 = ctx.show.grid.s16;
        let (lead, mut land) = FIGURE[seat];
        if seat == 3 {
            land = SOFA[n % 3] + if n.is_multiple_of(3) { 0 } else { 7 };
        }
        let tq = ctx.q16(t);
        let mut last = None;
        for (j, &d) in lead.iter().enumerate() {
            let at = tq - (lead.len() - j) as f64 * s16;
            let m = self.step(ctx, tq, d + 7)?;
            let how = match (seat, last) {
                (0, _) | (_, None) => How::Dry,
                (3, _) => How::Growl,
                (_, Some(p)) => How::Slur(p),
            };
            let x = self.note(ctx, m, 0.95 * s16, 0.7, how)?;
            mix.place(bus, &Sig::Mono(x), at, 0.26 + 0.02 * j as f64, self.pan());
            last = Some(m);
        }
        let (secs, how) = [
            (1.2 * s16, How::Slap),
            (2.5 * s16, How::Flutter),
            (3.0 * s16, How::Plain),
            (3.5 * s16, How::Growl),
        ][seat];
        let m = if seat == 2 {
            self.seventh(ctx, tq)? + 12
        } else {
            self.step(ctx, tq, land + 7)?
        };
        let x = self.note(ctx, m, secs, 0.95, how)?;
        mix.place(bus, &Sig::Mono(x), tq, 0.46, self.pan());
        Ok(())
    }

    /// The seat's own noise as it throws them out at `t`.
    fn throw_out(&self, mix: &mut Mix, seat: usize, t: f64, beat: f64) {
        let seed = seed_at(t);
        match seat {
            0 => {
                self.fx(mix, foley::snap(1.0, seed), t, 0.16);
                self.fx(mix, foley::spring(3), t + 0.03, 0.04);
            }
            1 => {
                let roll = 0.75 * beat;
                self.fx(mix, foley::castors(roll, seed), t - roll, 0.07);
                self.fx(mix, foley::clank(1500.0, 0.12), t, 0.1);
            }
            2 => {
                self.fx(mix, foley::creak(0.8 * beat, 22.0, 48.0), t - 1.3 * beat, 0.05);
                self.fx(mix, foley::snap(1.6, seed), t, 0.15);
                self.fx(mix, synth::whoosh(0.35, 600.0, 3400.0, true, seed), t, 0.06);
            }
            _ => {
                self.fx(mix, foley::whump(seed), t, 0.2);
                self.fx(mix, foley::spring(6), t + 0.02, 0.06);
            }
        }
    }

    /// The seat meeting them (or the floor): steel for the two chairs with frames, padding for the two without.
    fn seat_hits(&self, mix: &mut Mix, seat: usize, t: f64) {
        let seed = seed_at(t);
        self.fx(mix, synth::thud(0.2, 120.0, 46.0, seed), t, 0.2);
        match seat {
            0 => self.fx(mix, foley::clank(1720.0, 0.16), t, 0.13),
            1 => {
                self.fx(mix, foley::clank(1320.0, 0.14), t, 0.1);
                self.fx(mix, foley::castors(0.22, seed), t + 0.03, 0.04);
            }
            _ => self.fx(mix, foley::whump(seed), t, 0.2),
        }
    }

    /// MUSICAL CHAIRS from `t0`, until `end`.
    fn round(&self, ctx: &MusicCtx, mix: &mut Mix, bus: &str, t0: f64, end: f64) -> Played {
        let beat = ctx.show.grid.beat;
        for (i, (b, d, held)) in ROUND.into_iter().enumerate() {
            let t = t0 + b * beat;
            if t >= end - 0.02 {
                break;
            }
            let how = if i < 4 { How::Plain } else { How::Dry };
            // the tune is in the song's own key whatever the band is on, so it is the same tune every time
            self.say_over(ctx, mix, bus, 0.0, t, d + 7, held * beat, how, 0.34 + 0.008 * i as f64)?;
            // under it, an accordion's oom-pah on its own low notes: every beat, then every half
            if b.fract() == 0.0 {
                self.say(
                    ctx,
                    mix,
                    bus,
                    t,
                    if (b as i32) % 2 == 0 { 1 } else { -2 },
                    0.2 * beat,
                    How::Slap,
                    0.12,
                )?;
            }
        }
        // feet: two a beat, four, then eight
        let mut b = 0.0;
        while t0 + b * beat < end.min(t0 + 3.45 * beat) {
            self.fx(mix, foley::tink(), t0 + b * beat, 0.025 + 0.01 * b);
            b += if b < 2.0 {
                0.5
            } else if b < 3.0 {
                0.25
            } else {
                0.125
            };
        }
        Ok(())
    }

    /// FIRST CHAIR's solo and the noises inside the shut chair, all on the solo bus: the rest of the band is silent.
    fn alone(&self, ctx: &MusicCtx, mix: &mut Mix, t0: f64, end: f64) -> Played {
        let beat = ctx.show.grid.beat;
        let mut last = None;
        for (i, (b, d, held)) in SOLO.into_iter().enumerate() {
            let t = t0 + b * beat;
            if t >= end - 0.05 {
                break;
            }
            let m = self.step(ctx, t0 + 4.35 * beat, d + 7)?;
            let secs = (held * beat).min(end - t);
            let x = self.note(ctx, m, secs, [0.45, 0.7, 0.62, 0.55, 0.45][i], How::Sung(last))?;
            mix.place("solo", &Sig::Mono(x), t, [0.34, 0.45, 0.41, 0.38, 0.34][i], 0.0);
            last = Some(m);
        }
        for (i, b) in KICKS.into_iter().enumerate() {
            let t = t0 + b * beat;
            if t < end - 0.05 {
                let x = synth::thud(0.07, 210.0, 90.0, seed_at(t));
                mix.place("solo", &Sig::Mono(x), t, 0.03 + 0.008 * i as f64, -self.pan());
                mix.place("solo", &Sig::Mono(foley::tink()), t, 0.014, -self.pan());
            }
        }
        Ok(())
    }

    /// Every bus but the solo's falls silent in each of its silences.
    fn hush(&self, ctx: &MusicCtx, mix: &mut Mix) {
        let quiet = silences(&self.mine(ctx), ctx.show.grid.beat, ctx.show.t_ko);
        if quiet.is_empty() {
            return;
        }
        let names: Vec<String> = mix.bus_names().iter().map(|s| s.to_string()).collect();
        for name in names.iter().filter(|n| *n != "solo") {
            let b = mix.gives_way(name);
            for &w in &quiet {
                let (i0, i1) = ((w.0 * SRF) as usize, ((w.1 * SRF) as usize).min(b.len()));
                for (i, s) in b.iter_mut().enumerate().take(i1).skip(i0) {
                    let g = hush_gain(i as f64 / SRF, w);
                    s[0] *= g;
                    s[1] *= g;
                }
            }
        }
    }
}

impl Sound for AltoClarinetSound {
    fn k(&self) -> usize {
        self.k
    }

    fn bus_gain(&self) -> f64 {
        1.2
    }

    fn send(&self) -> f64 {
        0.24
    }

    fn band(&self) -> (f64, f64) {
        (90.0, 4200.0)
    }

    /// A chair opens, and it sits down on its low note.
    fn title_blast(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t: f64) -> Played {
        let bus = self.bus(ctx);
        let (s16, seed) = (ctx.show.grid.s16, seed_at(t));
        self.fx(mix, foley::snap(1.0, seed), t, 0.14);
        for (j, d) in [1, 3, 5].into_iter().enumerate() {
            self.say(ctx, mix, &bus, t + j as f64 * s16, d + 7, 0.9 * s16, How::Dry, 0.2)?;
        }
        self.say(ctx, mix, &bus, t + 3.0 * s16, 8, 5.0 * s16, How::Hard, 0.28)?;
        self.say(ctx, mix, &bus, t + 3.0 * s16, 1, 5.0 * s16, How::Growl, 0.24)
    }

    /// The count, on slapped fifths; then the two notes that lead into the fight.
    fn count_in(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let grid = &ctx.show.grid;
        for (tc, _) in grid.count.iter().take(3) {
            self.say(ctx, mix, &bus, *tc, -2, 0.3 * grid.beat, How::Slap, 0.24)?;
        }
        for (j, d) in [5, 7].into_iter().enumerate() {
            let t = grid.t_fight - (2 - j) as f64 * grid.s16;
            self.say_over(ctx, mix, &bus, grid.t_fight, t, d, grid.s16, How::Soft, 0.18)?;
        }
        Ok(())
    }

    #[allow(clippy::too_many_lines)]
    fn play(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        let bus = self.bus(ctx);
        let grid = &ctx.show.grid;
        let (beat, s16, t_ko) = (grid.beat, grid.s16, ctx.show.t_ko);
        let mine = self.mine(ctx);
        // the first of `kinds` after event `i`
        let next = |i: usize, kinds: &[&str]| (mine[i + 1..].iter()).find(|n| kinds.contains(&n.kind.as_str()));
        // its line when the composer does not write one: the root and the fifth, off the beat
        if !ctx.writes(self.name(ctx)) {
            let mut n = 0usize;
            while grid.t_fight + n as f64 * beat < t_ko {
                let t = grid.t_fight + n as f64 * beat;
                self.say(
                    ctx,
                    mix,
                    &bus,
                    t,
                    if n.is_multiple_of(2) { 1 } else { -2 },
                    0.5 * beat,
                    How::Soft,
                    0.12,
                )?;
                self.say(ctx, mix, &bus, t + 0.5 * beat, 5, 0.3 * beat, How::Soft, 0.09)?;
                n += 1;
            }
        }
        // the last of `kind` before event `i`, plus so many beats: when a special's last or first hit is
        let since = |i: usize, kind: &str, beats: f64| {
            let from = mine[..i].iter().rev().find(|n| n.kind == kind);
            from.map_or(mine[i].t, |n| n.t + beats * beat)
        };
        let crash = |i: usize| since(i, "ac_row", 7.0);
        let (mut winds, mut sofas) = (0usize, 0usize);
        for (i, e) in mine.iter().enumerate() {
            let t = e.t;
            let tq = ctx.q16(t);
            let seed = seed_at(t);
            let seat = match e.kind.as_str() {
                "ac_whack" | "ac_plop" | "ac_out" => e.i(3).clamp(0, 3) as usize,
                _ => 0,
            };
            match e.kind.as_str() {
                // ---- the standard attack
                "ac_wind" => {
                    // promoted: the new plate on its chain
                    if e.i(6) == 1 {
                        self.fx(mix, foley::tink(), t, 0.09);
                        self.fx(mix, foley::tink(), t + 0.07, 0.06);
                    }
                    self.fx(
                        mix,
                        synth::whoosh(0.4 * beat, 300.0, 1500.0, true, seed),
                        t + 0.55 * beat,
                        0.05,
                    );
                    if let Some(w) = next(i, &["ac_whack", "ac_off"]).filter(|w| w.kind == "ac_whack") {
                        let to = ctx.q16(w.t);
                        let lead = if winds.is_multiple_of(2) { [-2, 0] } else { [3, 2] };
                        for (j, d) in lead.into_iter().enumerate() {
                            let at = to - (2 - j) as f64 * s16;
                            self.say_over(ctx, mix, &bus, to, at, d + 7, 0.95 * s16, How::Soft, 0.3)?;
                        }
                        winds += 1;
                    }
                }
                "ac_throw" => self.fx(mix, synth::whoosh(0.3, 500.0, 2600.0, false, seed), t, 0.07),
                "ac_whack" => {
                    if e.i(8) == 1 {
                        self.seat_hits(mix, seat, t);
                        self.say(ctx, mix, &bus, tq, 1, 0.33 * beat, How::Slap, 0.44)?;
                        self.say(ctx, mix, &bus, tq, 8, 0.33 * beat, How::Hard, 0.35)?;
                    } else {
                        // a miss: a shrug, under its breath
                        self.fx(mix, synth::thud(0.1, 150.0, 60.0, seed), t, 0.07);
                        self.say(ctx, mix, &bus, tq + s16, 6, s16, How::Subtone, 0.14)?;
                        self.say(ctx, mix, &bus, tq + 2.0 * s16, 5, 2.0 * s16, How::Subtone, 0.12)?;
                    }
                }
                "ac_plop" => {
                    self.fx(mix, foley::whump(seed), t, if seat < 2 { 0.1 } else { 0.18 });
                    if seat == 2 {
                        self.fx(mix, synth::whoosh(0.4, 1800.0, 5000.0, false, seed), t + 0.05, 0.03);
                    }
                    self.say(ctx, mix, &bus, tq, -2, 0.35 * beat, How::Soft, 0.32)?;
                    if let Some(o) = next(i, &["ac_out", "ac_shut", "ac_off"]).filter(|o| o.kind == "ac_out") {
                        self.figure(ctx, mix, &bus, o.t, seat, sofas)?;
                        sofas += usize::from(seat == 3);
                    }
                }
                "ac_out" => self.throw_out(mix, seat, t, beat),
                "ac_shut" => self.fx(mix, foley::snap(1.0, seed), t, 0.08),
                // ---- MUSICAL CHAIRS
                "ac_music" => {
                    let end = next(i, &["ac_mend", "ac_alto"]).map_or(t_ko, |n| n.t);
                    self.round(ctx, mix, &bus, t, end)?;
                }
                "ac_alto" => {
                    // everything stops: a clap, and one shoe that did not
                    let left = next(i, &["ac_mend"]).map_or(t_ko, |n| n.t) - t;
                    mix.place("solo", &Sig::Mono(synth::clap()), t, 0.2, 0.0);
                    mix.place("solo", &Sig::Mono(foley::snap(2.2, seed)), t, 0.22, 0.0);
                    if left > 0.5 * beat {
                        let x = foley::squeak(0.13, 1900.0, 2700.0);
                        mix.place("solo", &Sig::Mono(x), t + 0.22 * beat, 0.05, -self.pan());
                    }
                    // pop! goes the weasel
                    let (pop, goes, the) = (t + 0.5 * beat, t + beat, t + 1.25 * beat);
                    if left > 0.55 * beat {
                        self.fx(mix, synth::pluck(72.0, 0.12), pop, 0.2);
                        self.say_over(ctx, mix, &bus, 0.0, pop, 13, 0.4 * beat, How::Slap, 0.38)?;
                        self.say_over(ctx, mix, &bus, 0.0, pop, 13, 0.4 * beat, How::Hard, 0.32)?;
                    }
                    if left > 1.3 * beat {
                        self.say_over(ctx, mix, &bus, 0.0, goes, 9, 0.22 * beat, How::Dry, 0.3)?;
                        self.say_over(ctx, mix, &bus, 0.0, the, 11, 0.22 * beat, How::Dry, 0.3)?;
                    }
                }
                "ac_whip" => self.fx(mix, synth::whoosh(0.3, 700.0, 4200.0, true, seed), t, 0.12),
                "ac_whump" | "ac_boot" => {
                    self.fx(mix, foley::whump(seed), t, 0.32);
                    if e.kind == "ac_boot" {
                        self.fx(mix, synth::thud(0.08, 420.0, 180.0, seed), t, 0.14);
                    }
                    self.say(ctx, mix, &bus, tq, 3, 0.8 * beat, How::Growl, 0.3)?;
                    self.say(ctx, mix, &bus, tq, 10, 0.5 * beat, How::Hard, 0.18)?;
                }
                "ac_clang" => {
                    self.fx(mix, foley::clank(1420.0, 0.4), t, 0.2);
                    self.fx(mix, synth::thud(0.3, 110.0, 38.0, seed), t, 0.24);
                    self.say(ctx, mix, &bus, tq, 1, 0.5 * beat, How::Slap, 0.36)?;
                    self.say(ctx, mix, &bus, tq, 8, 0.7 * beat, How::Hard, 0.26)?;
                }
                // ---- CHAIR REACTION
                "ac_row" => {
                    let end = next(i, &["ac_rend"]).map_or(t_ko, |n| n.t);
                    for (j, b) in [0.0, 0.17, 0.33, 0.5, 0.67, 0.83, 1.0, 1.17, 1.33]
                        .into_iter()
                        .enumerate()
                    {
                        let at = t + b * beat;
                        if at < end {
                            self.fx(
                                mix,
                                foley::clank(2500.0 - 170.0 * j as f64, 0.07),
                                at,
                                0.05 + 0.006 * j as f64,
                            );
                            self.say(ctx, mix, &bus, at, 15 - j as i32, 0.12 * beat, How::Click, 0.26)?;
                        }
                    }
                }
                "ac_tip" => {
                    let n = e.i(3).clamp(0, 8);
                    let u = n as f64 / 8.0;
                    let land = t + 0.5 * beat;
                    // (one climb, so all of it is over the chord it crashes on)
                    let over = crash(i);
                    self.say_over(
                        ctx,
                        mix,
                        &bus,
                        over,
                        tq,
                        6 + n as i32,
                        0.24 * beat,
                        How::Plain,
                        0.16 + 0.14 * u,
                    )?;
                    self.fx(
                        mix,
                        foley::clank(2300.0 - 1300.0 * u, 0.1 + 0.12 * u),
                        land,
                        0.07 + 0.09 * u,
                    );
                    self.fx(
                        mix,
                        synth::thud(0.12 + 0.2 * u, 190.0 - 100.0 * u, 80.0 - 40.0 * u, seed),
                        land,
                        0.08 + 0.16 * u,
                    );
                }
                // the giant one teeters: the note under the octave, shaking
                "ac_lean" => {
                    self.say_over(ctx, mix, &bus, crash(i), tq, 14, 0.42 * beat, How::Shake, 0.26)?;
                    self.fx(mix, foley::creak(0.42 * beat, 30.0, 14.0), t, 0.08);
                }
                "ac_crash" => {
                    self.fx(mix, synth::thud(0.8, 80.0, 26.0, seed), t, 0.36);
                    self.fx(mix, synth::crash(0.9), t, 0.07);
                    self.fx(mix, foley::snap(4.0, seed), t, 0.22);
                    self.say(ctx, mix, &bus, tq, 1, 0.4 * beat, How::Slap, 0.38)?;
                    self.say(ctx, mix, &bus, tq, 1, 1.2 * beat, How::Growl, 0.3)?;
                    self.say(ctx, mix, &bus, tq, 15, 0.8 * beat, How::Hard, 0.22)?;
                }
                // the chairs get up again one by one and drop back into the floor (the picture's times)
                "ac_rend" => {
                    let from = (t - since(i, "ac_row", 0.0)).min(7.45 * beat) + since(i, "ac_row", 0.0);
                    for j in 0..9 {
                        let at = from + (0.22 + 0.07 * f64::from(j)) * beat;
                        if at < t_ko {
                            self.fx(mix, foley::clank(2500.0 - 170.0 * f64::from(j), 0.05), at, 0.035);
                        }
                    }
                }
                // ---- FIRST CHAIR: down it comes, leg by leg
                "ac_leg" => {
                    let n = e.i(3).clamp(0, 3);
                    let g = 1.0 + 0.2 * n as f64;
                    self.fx(mix, synth::thud(0.3, 95.0 - 9.0 * n as f64, 32.0, seed), t, 0.22 * g);
                    self.fx(mix, foley::clank(1250.0 - 110.0 * n as f64, 0.2), t, 0.08 * g);
                    let over = since(i, "ac_giant", 1.0);
                    self.say_over(ctx, mix, &bus, over, tq, 8 - n as i32, 0.4 * beat, How::Slap, 0.28 * g)?;
                    self.say_over(ctx, mix, &bus, over, tq, 1, 0.45 * beat, How::Growl, 0.2 * g)?;
                    // it has all four down, and it creaks
                    if n == 3
                        && let Some(s) = next(i, &["ac_snap", "ac_gend"]).filter(|s| s.kind == "ac_snap")
                    {
                        self.fx(mix, foley::creak(0.5 * beat, 26.0, 52.0), s.t - 0.62 * beat, 0.12);
                    }
                }
                // it shuts, and there is nobody else left
                "ac_snap" => {
                    mix.place("solo", &Sig::Mono(foley::snap(3.0, seed)), t, 0.3, 0.0);
                    mix.place("solo", &Sig::Mono(synth::thud(0.12, 110.0, 45.0, seed)), t, 0.34, 0.0);
                    let end = next(i, &["ac_spring", "ac_gend"]).map_or(t_ko, |n| n.t);
                    self.alone(ctx, mix, t - 4.0 * beat, end)?;
                }
                // boioing, and the glass cuts it dead
                "ac_spring" => {
                    self.fx(mix, foley::snap(3.0, seed), t, 0.2);
                    self.fx(mix, foley::spring(6), t, 0.12);
                    self.fx(mix, synth::kick(1.0, 0.4, 120.0, 36.0), t, 0.3);
                    let m = self.step(ctx, tq, 5)?;
                    let x = self.note(ctx, m, 0.46 * beat, 1.0, How::Slide(1200.0))?;
                    mix.place(&bus, &Sig::Mono(x), tq, 0.32, self.pan());
                    self.say(ctx, mix, &bus, tq, 1, 0.45 * beat, How::Growl, 0.28)?;
                }
                "ac_splat" => {
                    self.fx(mix, synth::thud(0.14, 260.0, 70.0, seed), t, 0.3);
                    self.fx(mix, foley::snap(0.6, seed), t, 0.12);
                    for (j, m) in [103.0, 108.0, 98.0].into_iter().enumerate() {
                        self.fx(mix, synth::chime(m, 0.3), t + 0.02 * j as f64, 0.035);
                    }
                    // down the glass, three squeaks; behind it the chair folds itself up and is gone
                    let end = next(i, &["ac_thud", "ac_gend"]).map_or(t_ko, |n| n.t);
                    let folds = t + 1.42 * beat;
                    if folds < end {
                        self.fx(mix, foley::snap(2.2, seed), folds, 0.09);
                        self.fx(mix, synth::whoosh(0.5 * beat, 500.0, 3600.0, true, seed), folds, 0.06);
                    }
                    for (j, b) in [0.55, 1.15, 1.75].into_iter().enumerate() {
                        let at = t + b * beat;
                        if at < end - 0.1 {
                            let f = 2500.0 - 330.0 * j as f64;
                            self.fx(mix, foley::squeak(0.36 * beat, f, 0.72 * f), at, 0.055);
                            let m = self.step(ctx, t, [18, 17, 15][j])?;
                            let x = self.note(ctx, m, 0.34 * beat, 0.6, How::Slide(-350.0))?;
                            mix.place(&bus, &Sig::Mono(x), at, 0.14, self.pan());
                        }
                    }
                }
                "ac_thud" => {
                    self.fx(mix, synth::thud(0.7, 78.0, 26.0, seed), t, 0.36);
                    self.fx(mix, synth::crash(0.6), t, 0.05);
                    self.say(ctx, mix, &bus, tq, 1, 0.5 * beat, How::Slap, 0.38)?;
                    self.say(ctx, mix, &bus, tq, 8, 0.4 * beat, How::Hard, 0.22)?;
                }
                // it has sat down again: two keys and one quiet note
                "ac_gend" if e.i(3) == 0 => {
                    self.say(ctx, mix, &bus, tq, 8, 0.1, How::Click, 0.24)?;
                    self.say(ctx, mix, &bus, tq + s16, 8, 0.8 * beat, How::Subtone, 0.18)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Its last chair: three notes down, the chair folds up and falls on its face. (Every part has played by now, so the
    /// silences are cut in here.)
    fn fall_apart(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix) -> Played {
        self.hush(ctx, mix);
        let bus = self.bus(ctx);
        let t = ctx.show.t_hs;
        for (j, d) in [5, 3, 0].into_iter().enumerate() {
            let how = if j == 2 { How::Slide(-300.0) } else { How::Soft };
            self.say(
                ctx,
                mix,
                &bus,
                t + 0.2 * j as f64,
                d + 7,
                [0.18, 0.18, 0.6][j],
                how,
                0.22,
            )?;
        }
        self.fx(mix, foley::tink(), t + 0.1, 0.07);
        self.fx(mix, foley::snap(1.0, 7), t + 1.2, 0.14);
        self.fx(mix, foley::creak(0.3, 40.0, 18.0), t + 1.5, 0.04);
        self.fx(mix, foley::clank(1250.0, 0.3), t + 1.85, 0.12);
        self.fx(mix, synth::thud(0.16, 130.0, 55.0, 11), t + 1.85, 0.14);
        Ok(())
    }

    /// It finishes its solo at last: the same five notes, and the one that was missing. (The silences are cut in first.)
    fn stinger(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, _: f64) -> Played {
        self.hush(ctx, mix);
        let (s16, t) = (ctx.show.grid.s16, ctx.show.t_hs);
        // five notes and a long last one, over before its victory solo begins
        let unit = ((ctx.show.t_solo - t) / 9.0).min(2.0 * s16);
        let from = ctx.show.t_solo - 9.0 * unit;
        let mut last = None;
        for (j, d) in [-2, 3, 2, 1, 0, 1].into_iter().enumerate() {
            let m = self.step(ctx, 0.0, d + 7)?;
            let (secs, g) = if j == 5 {
                (4.0 * unit, 0.42)
            } else {
                (0.95 * unit, 0.36)
            };
            let x = self.note(ctx, m, secs, 0.9, How::Sung(last))?;
            mix.place("solo", &Sig::Mono(x), from + j as f64 * unit, g, 0.0);
            last = Some(m);
        }
        // the chair skids in under it, it sits; the others land round it
        self.fx(mix, foley::squeak(0.3, 1500.0, 2100.0), t + 1.3, 0.04);
        self.fx(mix, foley::clank(1720.0, 0.14), t + 1.62, 0.1);
        self.fx(mix, foley::whump(5), t + 2.0, 0.2);
        for (j, at) in [2.45, 2.75, 3.1].into_iter().enumerate() {
            self.fx(mix, foley::whump(6 + j as u64), t + at, 0.14);
        }
        self.fx(mix, foley::castors(0.18, 4), t + 2.47, 0.04);
        self.fx(mix, foley::spring(4), t + 3.12, 0.03);
        Ok(())
    }

    /// The solo, on its own register (the composer's player plays it under Composed).
    fn solo(&self, ctx: &MusicCtx, _: &dyn Bed, mix: &mut Mix, t0: f64) -> Played {
        if ctx.writes(self.name(ctx)) {
            return Ok(());
        }
        let grid = &ctx.show.grid;
        for (bt, m, d) in ctx.solo(self.name(ctx))? {
            let ts = t0 + bt * grid.beat;
            if ts > grid.t_reassemble - 0.05 {
                break;
            }
            let x = self.note(ctx, m, 0.95 * d * grid.beat, 0.9, How::Plain)?;
            mix.place("solo", &Sig::Mono(x), ts, 0.4, 0.0);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_band_stops_at_once_and_is_back_at_once() {
        let w = (2.0, 3.0);
        assert_eq!((hush_gain(1.99, w), hush_gain(3.0, w)), (1.0, 1.0));
        assert!(hush_gain(2.05, w) < 1e-9 && hush_gain(2.9, w) < 1e-9);
    }

    #[test]
    fn each_seat_climbs_a_step_further() {
        let lands: Vec<i32> = FIGURE.iter().map(|f| f.1).collect();
        assert_eq!(lands, [3, 5, 7, 8]);
        assert!(FIGURE.windows(2).all(|w| w[0].0.len() < w[1].0.len()));
        assert!(SOLO.iter().all(|n| n.0 >= 4.0 && n.0 + n.2 <= 7.0));
    }
}
