//! Bar Fight's band (design section 7, and `r09-sound.md` 3.2 of the better version): the layers of a Composed bed
//! under a match of two-bar turns ([`Bed::play_bar_fight`]).
//!
//! The band plays the groove of the fight and makes room for the blows: it leaves each blow's own instant to the blow's
//! kit and its strike ([`crate::music::late`]) with the bass alone under it, and is back on the next eighth. It plays
//! through the breath before a blow, but for the hardest specials' ([`BarTurn::breath`]); it stops a bar long only once a
//! side at the most ([`BarScore::choose_events`]), and it rests a beat after a pop. In the last turns all its layers are
//! in.
//!
//! [`Bed::play_bar_fight`]: crate::traits::Bed::play_bar_fight

use super::{BarPlan, CLAP, CRASH, KICK, LayerKind, LayeredBed, SNARE, Section, band_hit};
use crate::mix::Mix;
use crate::music::bar::{BarScore, BarTurn, Breath, SEAM_IN, What, wound_down};
use crate::music::{MusicCtx, MusicError};
use crate::traits::{Bed, Played};

/// How near to a blow the band leaves out its own note, seconds: closer than this two strokes are heard as one that is
/// played badly (a swinging band's off-beat eighth beside a hit on the straight one).
const NEAR: f64 = 0.09;
/// How near a note is written to a blow to be on it, seconds.
const ON: f64 = 1e-3;
/// The shortest a cut note may be, seconds: under it, it is a click.
const LEAST: f64 = 0.03;
/// How loud the bass's own octave below it plays in the last turns, against it.
const OCTAVE: f64 = 0.7;

/// What a stretch of the band's part leaves free for the match.
#[derive(Clone, Debug, Default)]
struct Free {
    /// The empty beats of the pops: no note is written in one and none rings into one.
    rests: Vec<(f64, f64)>,
    /// The breaths before the blows in which the band lets go, each with whether the kit goes on in it, quietly.
    breaths: Vec<(f64, f64, bool)>,
    /// The blows: the kit's own strokes by them are the blow's.
    blows: Vec<f64>,
    /// The eighth after a turn's first blow, which the chords leave to the strike.
    strikes: Vec<(f64, f64)>,
}

impl Free {
    /// What is left of the note `midi` of a layer of kind `kind` written at `at` (its place on the groove's swung grid),
    /// sounding at `t` (where the groove's push moves it) for `dur` seconds: when it starts and how long it is held,
    /// or none of it. Where it is written decides, so a push takes no note into a rest or out of one.
    fn leaves(&self, kind: LayerKind, midi: i32, at: f64, t: f64, dur: f64) -> Option<(f64, f64)> {
        let inside = |a: f64, b: f64| a - 1e-6 <= at && at < b - 1e-6;
        let (mut t, mut dur) = (t, dur);
        for &(a, b) in &self.rests {
            if inside(a, b) {
                return None;
            }
            if at < a {
                dur = dur.min(a - t);
            }
        }
        for &(a, b, kit) in &self.breaths {
            if inside(a, b) {
                let quiet = !kind.tonal() && ![KICK, SNARE, CLAP, CRASH].contains(&midi);
                if !(kit && quiet) {
                    return None;
                }
            } else if at < a && kind.tonal() {
                dur = dur.min(a - t);
            }
        }
        for &b in &self.blows {
            let on = (at - b).abs() < ON;
            if (t - b).abs() < NEAR && (!on || !kind.tonal()) {
                return None;
            }
        }
        if matches!(kind, LayerKind::Comp | LayerKind::Pad | LayerKind::Arp)
            && let Some(&(_, b)) = self.strikes.iter().find(|&&(a, b)| inside(a, b))
        {
            (t, dur) = (b, t + dur - b);
        }
        (dur >= LEAST).then_some((t, dur))
    }
}

impl LayeredBed {
    /// What the band plays in bar `bar` of the fight: the groove of the fight, all its layers in the last turns (`loud`
    /// over 0), with the theme's fill where the lead changes hands (`lead`).
    fn turn_plan(&self, bar: usize, loud: u8, lead: bool) -> BarPlan {
        let mut plan = self.plan(Section::Fight, bar);
        if loud > 0 {
            plan.layers = self
                .table
                .final_exchange
                .iter()
                .filter(|(_, d)| *d > 0)
                .map(|&(n, d)| (self.index(n), d))
                .collect();
        }
        if lead {
            for n in self.table.fill {
                let i = self.index(n);
                if !plan.layers.iter().any(|(j, _)| *j == i) {
                    plan.layers.push((i, 2));
                }
                plan.fill.push(i);
            }
        }
        plan
    }

    /// Bar `bar` as `plan` says, in the groove's feel, leaving `free` what is not the band's. No note starts sooner than
    /// [`SEAM_IN`], where the video loops. With `deep` the bass also plays an octave down.
    fn play_fight_bar(
        &self,
        ctx: &MusicCtx,
        mix: &mut Mix,
        bar: usize,
        plan: &BarPlan,
        free: &Free,
        deep: bool,
    ) -> Played {
        let grid = &ctx.show.grid;
        let t0 = grid.bar_t(bar as f64);
        let chord = ctx.harmony.chord_at(t0 + 1e-6).to_string();
        for &(i, density) in &plan.layers {
            let layer = &self.layers[i];
            let tones = self.tones(ctx, layer, &chord)?;
            let notes = self.groove_hits(i, density, &tones, plan.fill.contains(&i), bar);
            for (n, h) in notes.into_iter().enumerate() {
                let (t, vel) = self.felt(ctx, t0, bar, i, n, &h);
                let at = t0 + self.swung(h.s16) * grid.s16;
                let Some((t, dur)) = free.leaves(layer.kind, h.midi, at, t.max(SEAM_IN), h.len * grid.s16) else {
                    continue;
                };
                self.play_note(ctx, mix, i, (t, h.midi, dur, vel), None)?;
                if deep && layer.kind == LayerKind::Bass && h.midi - 12 >= 24 {
                    self.play_note(ctx, mix, i, (t, h.midi - 12, dur, vel * OCTAVE), None)?;
                }
            }
        }
        Ok(())
    }

    /// The theme's band hit at `t`, on the layers that play boxing's (the table's `ability`), but for the kit's: the
    /// blow has its own.
    fn hit_with(&self, ctx: &MusicCtx, mix: &mut Mix, t: f64) -> Played {
        let chord = ctx.harmony.chord_at(t + 1e-6).to_string();
        for name in self.table.ability {
            let i = self.index(name);
            let layer = &self.layers[i];
            if !layer.kind.tonal() {
                continue;
            }
            for h in band_hit(layer.kind, &self.tones(ctx, layer, &chord)?, 0) {
                self.play_note(ctx, mix, i, (t, h.midi, h.len * ctx.show.grid.s16, h.vel), None)?;
            }
        }
        Ok(())
    }

    /// The band's part of the whole match: the groove from the first blow to the K.O. ([`Free`] of the blows), wound
    /// down at the K.O. with everything else, the victory's layers for the two victory bars and the fight's groove
    /// again up to the last bar, which is boxing's last bar ([`Bed::last_bars`]: the build into 0:00).
    pub(super) fn play_match(&self, ctx: &MusicCtx, mix: &mut Mix, score: &BarScore) -> Played {
        let grid = &ctx.show.grid;
        if (grid.bar - score.bar).abs() > 1e-9 || grid.n_bars != score.n_bars {
            return Err(MusicError::new(
                "bar fight",
                format!(
                    "the match has {} bars of {:.4} s, the show {} of {:.4} s",
                    score.n_bars, score.bar, grid.n_bars, grid.bar
                ),
            ));
        }
        let free = self.free(score);
        let last = score.n_bars.saturating_sub(1);
        let turn_of = |bar: usize| -> Option<&BarTurn> {
            let mut turns = score.turns.iter();
            turns.find(|t| t.aim_bar == bar || t.hit_bar() == bar)
        };
        // the band waits for the first blow: the opening belongs to the balls' notes
        for bar in 1..last {
            let (t0, t1) = (grid.bar_t(bar as f64), grid.bar_t(bar as f64 + 1.0));
            if score.ko.is_some_and(|(ko, _)| t0 > ko + 1e-6) {
                break;
            }
            let turn = turn_of(bar);
            if turn.is_some_and(|t| t.event && t.aim_bar == bar) {
                continue;
            }
            let loud = turn.map_or(0, |t| t.loud);
            let lead = score
                .moments
                .iter()
                .any(|m| m.what == What::Lead && t0 - 1e-6 <= m.t && m.t < t1 - 1e-6);
            let plan = self.turn_plan(bar, loud, lead);
            self.play_fight_bar(ctx, mix, bar, &plan, &free, loud > 1)?;
        }
        for turn in score.turns.iter().filter(|t| t.special()) {
            self.hit_with(ctx, mix, grid.bar_t(turn.hit_bar() as f64))?;
        }
        if score.ko.is_some() {
            let mut buses: Vec<&str> = self.buses.iter().map(|(bus, _)| *bus).collect();
            if !buses.contains(&"fx") {
                buses.push("fx");
            }
            for bus in buses {
                if let Some(stopped) = mix.bus(bus).and_then(|x| wound_down(x, score)) {
                    *mix.bus_mut(bus) = stopped;
                }
            }
            if let Some(v) = score.victory {
                for bar in v..last {
                    let section = if bar < v + 2 { Section::Victory } else { Section::Fight };
                    self.play_fight_bar(ctx, mix, bar, &self.plan(section, bar), &Free::default(), false)?;
                }
            }
        }
        self.last_bars(ctx, mix)
    }

    /// What the match leaves the band out of.
    fn free(&self, score: &BarScore) -> Free {
        let eighth = score.bar / 8.0;
        let mut free = Free {
            rests: score.rests(),
            blows: score.blows().map(|(_, b)| b.t).collect(),
            ..Free::default()
        };
        for turn in &score.turns {
            let one = turn.hit_bar() as f64 * score.bar;
            let Some(first) = turn.blows.iter().find(|b| b.t > one - 1e-6) else {
                continue;
            };
            let ko = turn.blows.iter().any(|b| score.is_ko(b.t));
            match turn.breath(ko) {
                Breath::PlaysOn => {}
                hush => free.breaths.push((one - eighth, one, hush == Breath::Hats)),
            }
            // (at the K.O. everybody plays)
            if !ko {
                free.strikes.push((first.t, first.t + eighth));
            }
        }
        free.breaths
            .extend(score.last_breath().map(|(from, to)| (from, to, false)));
        free
    }

    /// The kit's own kick and snare, one stroke each ([`Bed::drummer`]); none in a band without a kit.
    pub(super) fn kick_and_snare(&self, ctx: &MusicCtx) -> Result<Vec<Vec<f64>>, MusicError> {
        let Some(layer) = self.layers.iter().find(|l| l.kind == LayerKind::Drums) else {
            return Ok(Vec::new());
        };
        let long = 2.0 * ctx.show.grid.s16;
        [(KICK, 1.0), (SNARE, 0.9)]
            .into_iter()
            .map(|(midi, vel)| layer.inst.strike(ctx, midi, long, vel))
            .collect()
    }

    /// Three rising notes of the chord at `t` on the highest of the band's tonal layers ([`Bed::rising`]).
    pub(super) fn three_rising(&self, ctx: &MusicCtx, t: f64, dur: f64) -> Result<Vec<Vec<f64>>, MusicError> {
        let tonal = self
            .layers
            .iter()
            .filter(|l| l.kind.tonal() && l.kind != LayerKind::Bass);
        let Some(layer) = tonal.max_by_key(|l| l.range.1) else {
            return Ok(Vec::new());
        };
        let chord = ctx.harmony.chord_at(t + 1e-6).to_string();
        let tones = self.tones(ctx, layer, &chord)?;
        tones[tones.len().saturating_sub(3)..]
            .iter()
            .map(|&m| layer.inst.strike(ctx, m, dur, 0.9))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::super::{ArrangementTable, HAT, Instrument, Layer};
    use super::*;
    use crate::music::Samples;
    use crate::music::bar::Blow;
    use crate::music::testkit::{TestBed, context, episode};

    /// An instrument whose every note is four samples of its MIDI note, whatever its length and strength: where notes
    /// start, a bus's sample is the sum of their notes.
    struct Midi;

    impl Instrument for Midi {
        fn strike(&self, _: &MusicCtx, midi: i32, _: f64, _: f64) -> Samples {
            Ok(vec![f64::from(midi); 4])
        }
    }

    const TABLE: ArrangementTable = ArrangementTable {
        fight: &[("drums", 2), ("bass", 1)],
        fill: &["drums"],
        breakdown: &[("bass", 1)],
        final_exchange: &[("drums", 3), ("bass", 3)],
        ability: &["drums"],
        victory: &[("bass", 2)],
        build: &[("drums", 3)],
    };

    /// A kit and a bass on [`Midi`] notes, with the few milliseconds of push every theme's groove has.
    fn bed() -> LayeredBed {
        let layer = |name: &'static str, kind: LayerKind| Layer {
            name,
            kind,
            inst: Arc::new(Midi),
            bus: name,
            bus_mix: (1.0, 0.1),
            gain: 1.0,
            pan: 0.0,
            range: (36, 60),
        };
        let layers = vec![layer("drums", LayerKind::Drums), layer("bass", LayerKind::Bass)];
        LayeredBed::new(Box::new(TestBed::new((2.0, 0.5, 0.2))), layers, TABLE, Vec::new(), 7)
            .and_then(|bed| bed.with_groove(&crate::music::groove::STRAIGHT))
            .unwrap()
    }

    /// The band's part of a match with the one turn `turn`, which aims in bar 3.
    fn band(ctx: &MusicCtx, turn: BarTurn, ko: Option<f64>) -> Mix {
        let grid = &ctx.show.grid;
        let score = BarScore {
            bar: grid.bar,
            n_bars: grid.n_bars,
            lineup: vec![0, 1],
            turns: vec![BarTurn { aim_bar: 3, ..turn }],
            ko: ko.map(|t| (t, 0)),
            victory: ko.map(|_| 6),
            ..BarScore::default()
        };
        let mut mix = Mix::new(grid.dur + crate::score::MIX_ROOM);
        bed().play_match(ctx, &mut mix, &score).unwrap();
        mix
    }

    /// The notes that start on bus `bus` from `t0` up to `t1`: each start, seconds, and the sum of the notes that start
    /// there.
    fn onsets(mix: &Mix, bus: &str, t0: f64, t1: f64) -> Vec<(f64, i32)> {
        let x = mix.bus(bus).unwrap_or_default();
        // a centred note's share in the left channel
        let unit = bf_core::dmath::cos(bf_core::dmath::PI / 4.0);
        let at = |t: f64| ((t * crate::SRF).round() as usize).clamp(1, x.len().max(1));
        (at(t0)..at(t1))
            .filter(|&i| x[i][0] != 0.0 && x[i - 1][0] == 0.0)
            .map(|i| (i as f64 / crate::SRF, (x[i][0] / unit).round() as i32))
            .collect()
    }

    /// The most the groove moves a note, seconds, and a millisecond more.
    fn push() -> f64 {
        crate::music::groove::STRAIGHT.push_ms / 1000.0 + 1e-3
    }

    /// A shot's blow at `t`; it pops a ball or not.
    fn blow(t: f64, pops: u8) -> Vec<Blow> {
        vec![Blow {
            t,
            pops,
            ..Blow::default()
        }]
    }

    /// The band plays on up to an ordinary blow and an LV2; before an LV3 the hats alone go on; and at the blow itself the
    /// kit is the blow's own. Where the match stands still it stops a bar long.
    #[test]
    fn the_band_makes_room_for_the_blow() {
        let ep = episode();
        let (ctx, _) = context(&ep);
        let grid = &ctx.show.grid;
        let (aim, one, eighth) = (grid.bar_t(3.0), grid.bar_t(4.0), grid.bar / 8.0);
        let turn = |level: u8, event: bool| BarTurn {
            level: Some(level),
            event,
            blows: blow(one, 0),
            ..BarTurn::default()
        };
        let plays = |mix: &Mix, t0: f64, t1: f64| -> Vec<i32> {
            let all = ["drums", "bass"].map(|bus| onsets(mix, bus, t0 - push(), t1 - push()));
            all.into_iter().flatten().map(|(_, m)| m).collect()
        };
        let all = [turn(0, false), turn(1, false), turn(2, false), turn(3, true)];
        let [shot, special, hard, stops] = all.map(|t| band(&ctx, t, None));
        let before = |mix: &Mix| plays(mix, one - eighth, one);
        let lost = band(&ctx, BarTurn::default(), None);
        for mix in [&shot, &special] {
            assert_eq!(before(mix), before(&lost), "the groove goes on");
        }
        let breaths = |turn: BarTurn| {
            let score = BarScore {
                bar: grid.bar,
                turns: vec![BarTurn { aim_bar: 3, ..turn }],
                ..BarScore::default()
            };
            bed().free(&score).breaths
        };
        assert!(breaths(turn(0, false)).is_empty() && breaths(turn(1, false)).is_empty());
        assert_eq!(breaths(turn(2, false)), [(one - eighth, one, true)]);
        assert_eq!(breaths(turn(3, true)), [(one - eighth, one, false)]);
        assert!(before(&hard).iter().all(|&m| m == HAT), "{:?}", before(&hard));
        assert!(before(&stops).is_empty());
        for (mix, what) in [(&shot, "a shot"), (&special, "an LV2"), (&hard, "an LV3")] {
            assert!(
                !plays(mix, aim, one - eighth).is_empty(),
                "{what}: no groove under its aim"
            );
            let kit = onsets(mix, "drums", one - push(), one + eighth - push());
            assert!(kit.is_empty(), "{what}: the band's kit plays in the blow, {kit:?}");
            assert!(
                !plays(mix, one + eighth, one + grid.bar).is_empty(),
                "{what}: the band is not back"
            );
        }
        assert!(plays(&stops, aim, one).is_empty(), "the band does not stop");
        assert!(
            plays(&shot, 0.0, grid.bar).is_empty(),
            "the band plays under the opening"
        );
    }

    /// The beat after a pop is empty: no note of the band is written in it, and around it the band plays what it would
    /// have played.
    #[test]
    fn the_beat_after_a_pop_is_empty() {
        let ep = episode();
        let (ctx, _) = context(&ep);
        let grid = &ctx.show.grid;
        let one = grid.bar_t(4.0);
        let turn = |pops: u8| BarTurn {
            level: Some(0),
            blows: blow(one, pops),
            ..BarTurn::default()
        };
        let (popped, whole) = (band(&ctx, turn(1), None), band(&ctx, turn(0), None));
        let (a, b) = (one + grid.beat - push(), one + 2.0 * grid.beat - push());
        for bus in ["drums", "bass"] {
            let around = |mix: &Mix| {
                let mut notes = onsets(mix, bus, grid.bar_t(2.0), a);
                notes.extend(onsets(mix, bus, b, grid.bar_t(6.0)));
                notes
            };
            assert!(
                onsets(&popped, bus, a, b).is_empty(),
                "the {bus} plays in the empty beat"
            );
            assert_eq!(around(&popped), around(&whole), "the {bus} around it");
        }
        assert!(!onsets(&whole, "drums", a, b).is_empty(), "nothing to leave out");
    }

    /// At the K.O. the band winds down within a beat after the blow is held an eighth, and nothing of it plays until the
    /// victory.
    #[test]
    fn the_band_winds_down_at_the_ko() {
        let ep = episode();
        let (ctx, _) = context(&ep);
        let grid = &ctx.show.grid;
        let one = grid.bar_t(4.0);
        let turn = BarTurn {
            level: Some(0),
            blows: blow(one, 1),
            ..BarTurn::default()
        };
        let mix = band(&ctx, turn, Some(one));
        // (the groove's push may start the victory a little early)
        let [from, to] = [one + 1.5 * grid.beat, grid.bar_t(6.0) - push()].map(|t| (t * crate::SRF) as usize);
        for bus in ["drums", "bass"] {
            let x = mix.bus(bus).unwrap();
            assert!(x[from + 2..to].iter().all(|f| f[0].abs() < 1e-9), "the {bus} goes on");
        }
        assert!(
            !onsets(&mix, "bass", grid.bar_t(6.0) - push(), grid.bar_t(7.0)).is_empty(),
            "no victory"
        );
    }
}
