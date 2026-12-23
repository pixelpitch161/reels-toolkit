//! Bar Fight's band (design section 7, and `r09-sound.md` 3.2 of the better version): the layers of a Composed bed
//! under a match of two-bar turns ([`Bed::play_bar_fight`]).
//!
//! The band makes room for the blows: it plays the groove of the fight, lets go in the breath before each, leaves the
//! blow's own instant to the blow's kit and its strike ([`crate::music::late`]) with the bass alone under it, and is
//! back on the next eighth. It stops for a side's first special of each level and for every last resort, and it rests
//! a beat after a pop. In the last turns all its layers are in.
//!
//! [`Bed::play_bar_fight`]: crate::traits::Bed::play_bar_fight

use super::{
    BarPlan, CLAP, CRASH, KICK, LayerKind, LayeredBed, SNARE, Section, band_hit,
};
use crate::mix::Mix;
use crate::music::bar::{BarScore, BarTurn, SEAM_IN, What, wound_down};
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
    /// The breaths before the blows, each with whether the kit goes on in it, quietly.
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
            free.breaths.push((one - eighth, one, !turn.special() && !ko));
            // (at the K.O. everybody plays)
            if !ko {
                free.strikes.push((first.t, first.t + eighth));
            }
        }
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
