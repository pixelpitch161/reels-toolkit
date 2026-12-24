//! From a fight to its soundtrack: `kit.music.main()` without the file writing.
//!
//! [`build_soundtrack`] is what the render job and the app call: it checks the fight file against what this app
//! has ([`validate`]), derives the show from the recording, gathers the theme's bed and the two fighters' voices
//! and parts ([`SoundBuild`]), runs the score and masters it. Everything a fight file or a recording can do
//! wrong comes back as a [`ContentError`]; so does a panic inside the sound code, which is caught here (the
//! synthesis panics where Python raises, and a caller must never be taken down by a soundtrack). Catching needs
//! unwinding: the workspace's profiles must not set `panic = "abort"`. The panic's own message still goes to
//! stderr through the panic hook before the error comes back.

use std::any::Any;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use bf_core::fightfile::FightFile;
use bf_core::recording::Recording;
use bf_core::roster::FighterCfg;
use bf_core::show::Show;
use bf_sound::master::{Levels, MASTER_CEILING, Soundtrack, master};
use bf_sound::mix::Mix;
use bf_sound::music::layers::cues;
use bf_sound::music::signal::StorySignal;
use bf_sound::music::{MusicCtx, MusicError, fighter_bus};
use bf_sound::score::score;
use bf_sound::traits::{Bed, Sound};
use bf_sound::voice::Voice;
use bf_sound::{heard, polish};

use bf_core::fightfile::is_extra_line;
use bf_sound::master::BUS;

use crate::error::ContentError;
use crate::fighters;
use crate::registry::{name_status, roster};
use crate::themes::{self, Theme};
use crate::{composed_parts, composer2, levels_table};

/// The theme a fight file names, or the error that it is none.
pub(crate) fn theme_of(ff: &FightFile) -> Result<&'static Theme, ContentError> {
    themes::theme(&ff.music.theme)
        .ok_or_else(|| ContentError::field("music.theme", format!("{:?} is not a theme", ff.music.theme)))
}

/// What fighter `k` of a fight brings to its soundtrack: its roster entry, its instrument voice and its part.
pub(crate) struct Player {
    pub(crate) cfg: &'static FighterCfg,
    pub(crate) voice: Arc<dyn Voice>,
    pub(crate) part: Box<dyn Sound>,
}

/// The roster entry, voice and part of the fighter `name` on side `k` of the fight file `ff`, or the error that
/// one of them is not in this app. The voice must be the one the roster entry names (its `pp`): another would
/// play the part on the wrong instrument.
pub(crate) fn player(name: &str, k: usize, ff: &FightFile) -> Result<Player, ContentError> {
    let missing = || ContentError::field(format!("fighters[{k}]"), format!("{name} has no part in the score yet"));
    let cfg = roster().iter().find(|f| f.name == name).ok_or_else(missing)?;
    let voice = fighters::voice(name).ok_or_else(missing)?;
    let part = fighters::sound(name, k, ff).ok_or_else(missing)?;
    if voice.name() != cfg.pp {
        return Err(ContentError::field(
            format!("fighters[{k}]"),
            format!(
                "{name}'s voice is {:?}, but the roster says it plays {:?}",
                voice.name(),
                cfg.pp
            ),
        ));
    }
    Ok(Player { cfg, voice, part })
}

/// Whether this app can make the soundtrack of the fight `ff`, before any recording is read: everything
/// `FightFile::validate` checks (with the registry's fighter names, the themes' arrangements included), then
/// that its theme exists and is ported, that every voice its bed plays is ported, that its options fit the theme's schema, that each fighter has its roster
/// entry, voice and part in the score here, that the theme's bed has every hook a fighter's part calls (ruling
/// M3-R2: the kit itself would crash on that pair under that theme), that every `music.lines` key is a fighter or
/// an extra line one of them declares, that every `music.mix` bus is one the fight has (the theme's, a fighter's,
/// or a shared one), and that no title-hits list is empty (every part plays the first and the last of its title
/// hits on the VS card). Every chord the harmony parses has a voicing (the voicing rule replaces milestone 1's
/// list of allowed chords). [`build_soundtrack`] calls this first; what it can still refuse after this depends on
/// the recording.
///
/// # Errors
/// The first problem found, as `field: what is wrong` (`music.theme: "polka" is not a theme`,
/// `music.theme: Heist has no boom (a big drum hit), which the TROMBONE's part plays; pick another theme`,
/// `fighters[0]: PIANO has no part in the score yet`, `music.title_hits.FLUTE: the title hits are an empty list`).
pub fn validate(ff: &FightFile) -> Result<(), ContentError> {
    ff.validate(&name_status)?;
    validate_with(ff, theme_of(ff)?)
}

/// [`validate`]'s checks after the fight file's own, under `theme`.
pub(crate) fn validate_with(ff: &FightFile, theme: &Theme) -> Result<(), ContentError> {
    if !theme.ported {
        return Err(themes::not_ported(theme.name));
    }
    theme.bed_voices()?;
    let options = theme.options_of(ff)?;
    let bed = theme.bed(&ff.music.arrangement, &options)?;
    let mut players = Vec::new();
    for (k, name) in ff.fighters.iter().enumerate() {
        players.push(player(name, k, ff)?);
    }
    for (name, p) in ff.fighters.iter().zip(&players) {
        if let Some(&hook) = p.part.bed_calls().iter().find(|h| !bed.has(**h)) {
            return Err(ContentError::field(
                "music.theme",
                format!(
                    "{} has no {} ({}), which the {name}'s part plays; pick another theme",
                    theme.display(),
                    hook.name(),
                    hook.what()
                ),
            ));
        }
    }
    for key in ff.music.lines.keys() {
        let declared =
            ff.fighters.iter().zip(&players).any(|(name, p)| {
                key == name || (is_extra_line(key, name) && p.part.extra_lines().contains(&key.as_str()))
            });
        if !declared {
            let owner = ff.fighters.iter().find(|name| is_extra_line(key, name));
            let why = match owner {
                Some(name) => format!("the {name}'s part reads no line {key:?}"),
                None => format!("{key} is not one of the fighters"),
            };
            return Err(ContentError::field(format!("music.lines.{key}"), why));
        }
    }
    if !ff.music.mix.is_empty() {
        let mut buses: Vec<String> = bed.buses().iter().map(|(b, _)| b.to_string()).collect();
        buses.extend(BUS.iter().map(|(b, _)| b.to_string()));
        buses.extend(ff.fighters.iter().map(|name| bus_beside(bed.as_ref(), ff, name)));
        buses.sort();
        buses.dedup();
        for bus in ff.music.mix.keys() {
            if !buses.contains(bus) {
                return Err(ContentError::field(
                    format!("music.mix.{bus}"),
                    format!("no bus {bus:?} in this fight (it has: {})", buses.join(", ")),
                ));
            }
        }
    }
    for (name, hits) in &ff.music.title_hits {
        if hits.is_empty() {
            return Err(ContentError::field(
                format!("music.title_hits.{name}"),
                "the title hits are an empty list",
            ));
        }
    }
    Ok(())
}

/// The buses the two fighters of the fight file `ff` play on, left corner first, as its soundtrack is built (the
/// [`Sound::bus`] of each part): what finds a fighter among the buses of a mix or the stems of a soundtrack without
/// the recording.
///
/// # Errors
/// The fight file names a theme or an arrangement this app does not have, or options that do not fit it, or not two
/// fighters.
pub fn fighter_buses(ff: &FightFile) -> Result<[String; 2], ContentError> {
    let bed = theme_bed(theme_of(ff)?, ff)?;
    let [a, b] = ff.fighters.as_slice() else {
        return Err(ContentError::field("fighters", "a fight has two fighters"));
    };
    Ok([a, b].map(|name| bus_beside(bed.as_ref(), ff, name)))
}

/// The bus the fighter `name` plays on beside the fight file's `bed` ([`MusicCtx::bus_of`]).
fn bus_beside(bed: &dyn Bed, ff: &FightFile, name: &str) -> String {
    if ff.music.arrangement == themes::COMPOSED {
        fighter_bus(name, bed.buses().iter().map(|(bus, _)| *bus))
    } else {
        name.to_lowercase()
    }
}

/// The bed of the fight file's arrangement of `theme` for its options, or the error that the theme has no such
/// arrangement or options that fit.
fn theme_bed(theme: &Theme, ff: &FightFile) -> Result<Box<dyn Bed>, ContentError> {
    theme.bed(&ff.music.arrangement, &theme.options_of(ff)?)
}

/// What a soundtrack is built from: the music context of the fight (`kit.music`'s module state: the run, the
/// timeline, the two voices, the note cache and the noise stream), the theme's bed and the two fighters' parts.
///
/// [`build_soundtrack`] makes one and runs it; the parity tests and the timings use the steps one by one. A
/// build makes one soundtrack: the notes it has synthesised stay cached and the noise stream stays where the
/// score left it, so a second [`SoundBuild::score`] on the same build gives other FLUTE notes (as a second
/// `kit.music.score()` in one interpreter does).
pub struct SoundBuild<'a> {
    /// The music context.
    pub ctx: MusicCtx<'a>,
    /// The theme's bed, in the fight file's arrangement.
    pub bed: Box<dyn Bed>,
    /// The two fighters' parts, left corner first.
    pub sounds: [Box<dyn Sound>; 2],
}

impl<'a> SoundBuild<'a> {
    /// The build of the fight `rec` under the fight file `ff`, whose show is `show` (`Show::new(rec, ff)`).
    ///
    /// It does not run [`validate`] (the tests build fight files outside the theme's voicings), but refuses in
    /// the same words what it cannot build at all.
    ///
    /// The two parts are made as the kit makes them, after the bed and before the score: [`Sound::made`] for the
    /// left corner, then the right, stopping at the first error.
    ///
    /// # Errors
    /// The fight file names a theme or an arrangement this app does not have, or a fighter whose voice or part
    /// is not ported, or a voice the theme's bed plays that is not; or the music context cannot be made (see
    /// [`MusicCtx::new`]); or a part reports an error as it is made.
    pub fn new(show: &'a Show, rec: &'a Recording, ff: &'a FightFile) -> Result<SoundBuild<'a>, ContentError> {
        SoundBuild::unmade(show, rec, ff)?.made()
    }

    /// The build of [`SoundBuild::new`] with side `silent` (0 or 1) the kit's base `Sound`, which plays nothing: a
    /// fighter's sound gate, whose other side is a silent stand-in. As the kit's harness does (ruling M3-R49), both
    /// real parts are made first (their [`Sound::made`], left then right: a level the stand-in's fighter measures
    /// stays measured, and its draws stay drawn), and only then does the stand-in take its side.
    ///
    /// # Errors
    /// As [`SoundBuild::new`].
    ///
    /// # Panics
    /// `silent` is not 0 or 1.
    pub fn with_stand_in(
        show: &'a Show,
        rec: &'a Recording,
        ff: &'a FightFile,
        silent: usize,
    ) -> Result<SoundBuild<'a>, ContentError> {
        assert!(silent < 2, "a side is 0 or 1, not {silent}");
        let mut build = SoundBuild::new(show, rec, ff)?;
        build.sounds[silent] = Box::new(bf_sound::traits::BaseSound { k: silent });
        Ok(build)
    }

    /// The build before its parts are made.
    fn unmade(show: &'a Show, rec: &'a Recording, ff: &'a FightFile) -> Result<SoundBuild<'a>, ContentError> {
        let theme = theme_of(ff)?;
        let composed = ff.music.arrangement == themes::COMPOSED;
        // the classic bed is made first, as it always was; the composed one needs the story signal of the context
        let classic = if composed { None } else { Some(theme_bed(theme, ff)?) };
        let [a, b] = [player(&show.names[0], 0, ff)?, player(&show.names[1], 1, ff)?];
        let mut voices = theme.bed_voices()?;
        // the voices a part plays besides its own (VIOLA's crush: the CELLO), when nobody in the fight plays them
        for name in show.names.iter().flat_map(|n| crate::fighters::part_voices(n)) {
            let played = a.cfg.pp == *name || b.cfg.pp == *name || voices.iter().any(|v| v.name() == *name);
            if !played && let Some(v) = crate::fighters::voice(name) {
                voices.push(v);
            }
        }
        let mut ctx = MusicCtx::new(show, rec, ff, [a.cfg, b.cfg], [a.voice, b.voice], voices)?;
        let bed = match classic {
            Some(bed) => bed,
            None => compose_into(theme, &mut ctx)?,
        };
        Ok(SoundBuild {
            ctx,
            bed,
            sounds: [a.part, b.part],
        })
    }

    /// The build with both parts made (`make_parts`).
    fn made(self) -> Result<SoundBuild<'a>, ContentError> {
        make_parts(&self.ctx, [self.sounds[0].as_ref(), self.sounds[1].as_ref()])?;
        Ok(self)
    }

    /// The bed alone: the build of the fight `rec` under `ff` with both parts the kit's base `Sound` (silent) and
    /// the two fighters' instrument voices given (`voices`, left corner first). A theme's gate passes stand-ins for
    /// fighters whose voices are not in this app yet: the bed alone plays no fighter's voice. The fighters' roster
    /// entries, the theme and its own voices are this app's.
    ///
    /// # Errors
    /// As [`SoundBuild::new`], but for the fighters' voices and parts.
    pub fn bed_alone(
        show: &'a Show,
        rec: &'a Recording,
        ff: &'a FightFile,
        voices: [Arc<dyn Voice>; 2],
    ) -> Result<SoundBuild<'a>, ContentError> {
        let theme = theme_of(ff)?;
        let bed = theme_bed(theme, ff)?;
        let cfg = |k: usize| {
            roster().iter().find(|f| f.name == show.names[k]).ok_or_else(|| {
                ContentError::field(
                    format!("fighters[{k}]"),
                    format!("{} is not in the roster", show.names[k]),
                )
            })
        };
        let ctx = MusicCtx::new(show, rec, ff, [cfg(0)?, cfg(1)?], voices, theme.bed_voices()?)?;
        SoundBuild {
            ctx,
            bed,
            sounds: [
                Box::new(bf_sound::traits::BaseSound { k: 0 }),
                Box::new(bf_sound::traits::BaseSound { k: 1 }),
            ],
        }
        .made()
    }

    /// `kit.music.score()`: the whole soundtrack as a mix, before the master.
    ///
    /// # Errors
    /// What the bed or a part reports (see `bf_sound::music`). The synthesis may also panic where Python
    /// raises; [`build_soundtrack`] catches that.
    pub fn score(&self) -> Result<Mix, ContentError> {
        Ok(score(
            &self.ctx,
            self.bed.as_ref(),
            [self.sounds[0].as_ref(), self.sounds[1].as_ref()],
        )?)
    }

    /// The bus levels of the master: the two parts' buses, the shared ones, the bed's, then the fight file's
    /// `music.mix` (the kit's `MIX`).
    pub fn levels(&self) -> Levels {
        let mix: Vec<(&str, (f64, f64))> = self
            .ctx
            .ff
            .music
            .mix
            .iter()
            .map(|(bus, level)| (bus.as_str(), *level))
            .collect();
        Levels::of(
            &self.ctx,
            [self.sounds[0].as_ref(), self.sounds[1].as_ref()],
            self.bed.as_ref(),
            &mix,
        )
    }

    /// `kit.music.master(mix)`: the mix mastered: the soundtrack and its stems. Under the Composed arrangement
    /// the mix and polish of the sound upgrade ([`bf_sound::polish`]) take the Classic master's place.
    pub fn master(&self, mix: &Mix) -> Soundtrack {
        match self.plan(None) {
            Some(plan) => polish::master(mix, &self.levels(), &plan).0,
            None => master(mix, &self.levels(), self.bed.as_ref(), MASTER_CEILING),
        }
    }

    /// The master of a Bar Fight's `mix`, with what it lays on late (`bf_sound::polish::blows`). `None` under Classic,
    /// which has no Bar Fight.
    pub fn master_late(&self, mix: &Mix, late: &polish::Late) -> Option<Soundtrack> {
        self.plan(None)
            .map(|plan| polish::master_late(mix, &self.levels(), &plan, late).0)
    }

    /// The Composed master with what it did (each fighter's trim, the loudness reached); `None` under Classic.
    pub fn master_report(&self, mix: &Mix) -> Option<(Soundtrack, polish::Report)> {
        self.plan(None)
            .map(|plan| polish::master_detail(mix, &self.levels(), &plan, true))
    }

    /// What the Composed master is told about this fight (`None` under Classic): the two fighters' buses, their
    /// saved levels and kinds, a Voice Engine 2 fighter's place in the stereo picture and own room, the stretch from FIGHT! to the K.O. and the winner. `kinds` gives each fighter's
    /// `(low, piercing)` in place of the level table's, with no saved level (the calibration run measures them
    /// itself).
    pub fn plan(&self, kinds: Option<[(bool, bool); 2]>) -> Option<polish::Plan> {
        self.ctx.polish.as_ref()?;
        let show = self.ctx.show;
        let part = |k: usize| {
            let saved = levels_table::of(&show.names[k]);
            let (low, piercing) = match kinds {
                Some(kinds) => kinds[k],
                None => (saved.is_some_and(|s| s.low()), saved.is_some_and(|s| s.piercing())),
            };
            polish::Part {
                bus: self.sounds[k].bus(&self.ctx),
                saved: if kinds.is_some() { None } else { saved.map(|s| s.gain) },
                low,
                piercing,
                space: self.ctx.engine2_of(&self.ctx.cfg[k].pp).map(|i| i.space),
            }
        };
        Some(polish::Plan {
            parts: [part(0), part(1)],
            window: (show.grid.t_fight, show.t_ko),
            winner: show.win,
            bass_room: self.ctx.polish.as_ref().is_some_and(|p| p.hand_bass),
            band_lows: self.bed.band_lows().iter().map(|b| b.to_string()).collect(),
            band_level: self.ctx.ff.music.band_level.unwrap_or(0.0),
            fighter_levels: [0, 1].map(|k| self.ctx.ff.music.tuning.get(&show.names[k]).map_or(0.0, |t| t.level)),
            band_room: self.bed.band_room(),
            band_rigs: self
                .bed
                .band_rigs()
                .iter()
                .map(|(b, sp)| (b.to_string(), *sp))
                .collect(),
            others: Vec::new(),
            still: Vec::new(),
            hold_peaks: false,
        })
    }
}

/// A fighter's level as the calibration run measures it (`ballfight levels`): the left fighter of the fight
/// `rec` under `ff`, which is the reference fight (a Composed theme, the fighter against the target dummy).
///
/// The fighter's bus at its part's own gain gives the rumble and piercing shares between FIGHT! and the K.O.;
/// with the treatments those call for, the gain is the one that puts it [`polish::OVER_BAND`] dB over the band.
/// A kind the fighter's row `kept` gives it stays, with the share that gave it, and so does its treatment: that is
/// how every mix treats the fighter.
///
/// # Errors
/// As [`build_soundtrack`]; or the fight is not under the Composed arrangement, or the fighter never sounds.
pub fn measure_level(
    rec: &Recording,
    ff: &FightFile,
    kept: Option<levels_table::Saved>,
) -> Result<(String, levels_table::Saved), ContentError> {
    validate(ff)?;
    let show = Show::new(rec, ff)?;
    let measured = catch_unwind(AssertUnwindSafe(|| -> Result<levels_table::Saved, ContentError> {
        let build = SoundBuild::new(&show, rec, ff)?;
        let mix = build.score()?;
        let levels = build.levels();
        let refuse = |why: &str| ContentError::Sound(format!("the level of {}: {why}", show.names[0]));
        let plain = build
            .plan(Some([(false, false); 2]))
            .ok_or_else(|| refuse("the fight is not under the Composed arrangement"))?;
        let (from, to) = plain.window;
        let bus = plain.parts[0].bus.clone();
        let hand = levels.get(&bus).map_or(1.0, |(gain, _)| gain);
        let raw = mix.bus(&bus).ok_or_else(|| refuse("its part played nothing"))?;
        let fight = heard::span(raw, from, to);
        let (rumble, piercing) = (heard::share(fight, heard::RUMBLE), heard::share(fight, heard::PIERCING));
        let mut saved = levels_table::Saved {
            gain: hand,
            rumble,
            piercing,
        };
        if let Some(kept) = kept {
            if kept.low() && !saved.low() {
                saved.rumble = kept.rumble;
            }
            if kept.piercing() && !saved.piercing() {
                saved.piercing = kept.piercing;
            }
        }
        let plan = build
            .plan(Some([(saved.low(), saved.piercing()), (false, false)]))
            .expect("a plan, as before");
        let buses = polish::treated(&mix, &levels, &plan);
        let band = polish::band(&buses, &plan);
        let over = heard::over_band(&buses[&bus], &band, from, to)
            .ok_or_else(|| refuse("it never sounds between FIGHT! and the K.O."))?;
        Ok(levels_table::Saved {
            gain: hand * heard::gain(polish::OVER_BAND - over),
            ..saved
        })
    }));
    match measured {
        Ok(result) => result.map(|saved| (show.names[0].clone(), saved)),
        Err(payload) => Err(ContentError::Sound(panic_text(payload))),
    }
}

/// The composed arrangement of `ctx`'s fight under `theme`: the story signal is read from the context, the theme's
/// layered bed listens to the signal's cues with the music seed, and Composer 2 writes the part of every fighter
/// with an idiom sheet. A pinned fighter (`music.pinned`) keeps the fight file's line and solo as written, and the
/// written part keeps clear of that line.
///
/// # Errors
/// The signal cannot be read from the run, or the theme's bed refuses.
fn compose_into(theme: &Theme, ctx: &mut MusicCtx) -> Result<Box<dyn Bed>, ContentError> {
    let ff = ctx.ff;
    let signal = StorySignal::from(ctx)?;
    let seed = ff.music.music_seed;
    let style = composed_parts::style_of(ff.music.melody_style.as_deref());
    // What the parts and the master read of the upgrade (sound upgrade, 2026-11-25): Composed only.
    let bass = ctx
        .show
        .names
        .iter()
        .find(|n| ff.music.roles.get(*n).map(String::as_str) == Some("bass"))
        .cloned();
    ctx.polish = Some(composed_parts::polish(&ctx.show.names, style, bass.as_deref()));
    let bed = theme.bed_with(themes::COMPOSED, &theme.options_of(ff)?, cues(&signal), seed)?;
    // a fighter never plays on a bus of the band
    if let Some(polish) = &mut ctx.polish {
        polish.band = bed.buses().iter().map(|(bus, _)| (*bus).to_string()).collect();
    }
    // Composer 2: the fighters it has idiom sheets for get their parts written, in the band's swing
    composer2::write_score(theme.name, ctx, &|s| bed.swung(s))?;
    Ok(bed)
}

/// The kit making the two parts (`kit/music.py`: `SOUNDS = [FIGHTER_MODULES.sound(NAMES[k], M, k) for k in (0,
/// 1)]`, after the bed and before `score()`): each part's [`Sound::made`], the left corner first, stopping at the
/// first error (Python raises out of that `__init__`).
///
/// # Errors
/// What a part's `made` reports.
pub(crate) fn make_parts(ctx: &MusicCtx, sounds: [&dyn Sound; 2]) -> Result<(), MusicError> {
    for s in sounds {
        s.made(ctx)?;
    }
    Ok(())
}

/// What a caught panic said.
pub(crate) fn panic_text(payload: Box<dyn Any + Send>) -> String {
    match payload.downcast::<String>() {
        Ok(text) => *text,
        Err(payload) => match payload.downcast::<&'static str>() {
            Ok(text) => (*text).to_string(),
            Err(_) => "the sound code stopped without a message".to_string(),
        },
    }
}

/// The soundtrack of the fight `rec` under the fight file `ff`: the master and every bus after it, each
/// `bf_sound::NA` frames long (`kit.music.main()`'s `audio.wav` and stems, before they are written).
///
/// The same recording and fight file give the same samples on every PC and with any number of threads: the
/// notes are made one at a time, in the score's order.
///
/// # Errors
/// - [`ContentError::FightFile`]: what [`validate`] refuses (a fighter whose part is not ported among it).
/// - [`ContentError::Show`]: the fight has no K.O., or the recording is not this fight file's fight.
/// - [`ContentError::Sound`]: the recording lacks something the score reads, or holds values the sound code
///   cannot use (a panic inside it is caught and reported here too).
pub fn build_soundtrack(rec: &Recording, ff: &FightFile) -> Result<Soundtrack, ContentError> {
    build_soundtrack_played(rec, ff).map(|(st, _)| st)
}

/// The ordinary notes each fighter sounded in a soundtrack, `(seconds, note)` in time order, by fighter.
pub type PlayedNotes = std::collections::BTreeMap<String, Vec<(f64, i32)>>;

/// [`build_soundtrack`], and with it the ordinary notes each fighter sounded (`MusicCtx::played`: under the
/// Composed arrangement the notes its part took from its line; no notes under Classic).
///
/// # Errors
/// As [`build_soundtrack`].
pub fn build_soundtrack_played(rec: &Recording, ff: &FightFile) -> Result<(Soundtrack, PlayedNotes), ContentError> {
    validate(ff)?;
    let show = Show::new(rec, ff)?;
    let built = catch_unwind(AssertUnwindSafe(
        || -> Result<(Soundtrack, PlayedNotes), ContentError> {
            let build = SoundBuild::new(&show, rec, ff)?;
            let mix = build.score()?;
            let mut played = PlayedNotes::new();
            for name in &show.names {
                played.insert(name.clone(), build.ctx.played(name)?);
            }
            Ok((build.master(&mix), played))
        },
    ));
    match built {
        Ok(result) => result,
        Err(payload) => Err(ContentError::Sound(panic_text(payload))),
    }
}

#[cfg(test)]
mod tests {
    use bf_sound::music::MusicCtx;
    use bf_sound::traits::{BedHook, Played, no_hook};

    use super::*;
    use crate::ThemeCard;
    use crate::themes::{Theme, ThemeOptions};

    fn episode() -> FightFile {
        FightFile::parse(include_str!("../../../fights/flute_vs_trombone.toml")).expect("the episode")
    }

    /// A bed with no boom, as `dark_disco` and `heist` are: its sections play nothing.
    struct NoBoom;

    impl Bed for NoBoom {
        fn hooks(&self) -> &'static [BedHook] {
            &[BedHook::Hit]
        }
        fn buses(&self) -> &[(&'static str, (f64, f64))] {
            &[("drums", (1.3, 0.1)), ("pad", (0.7, 0.35))]
        }
        fn reverb(&self) -> (f64, f64, f64) {
            (2.0, 0.5, 0.2)
        }
        fn comp(&self) -> (f64, f64) {
            (0.15, 0.62)
        }
        fn roar_gain(&self) -> f64 {
            0.15
        }
        fn doors_gain(&self) -> f64 {
            0.4
        }
        fn landing(&self) -> (f64, f64) {
            (0.07, 0.05)
        }
        fn pop(&self) -> (f64, f64, f64) {
            (95.0, 100.0, 0.1)
        }
        fn boom(&self, _: &MusicCtx, _: &mut Mix, _: f64, _: f64) -> Played {
            no_hook(BedHook::Boom)
        }
        fn hit(&self, _: &MusicCtx, _: &mut Mix, _: f64, _: &str, _: f64, _: f64) -> Played {
            Ok(())
        }
        fn clash(&self, _: &MusicCtx, _: &mut Mix, _: f64) -> Played {
            Ok(())
        }
        fn title(&self, _: &MusicCtx, _: &mut Mix, _: [f64; 3]) -> Played {
            Ok(())
        }
        fn vs(&self, _: &MusicCtx, _: &mut Mix, _: f64) -> Played {
            Ok(())
        }
        fn title_rest(&self, _: &MusicCtx, _: &mut Mix) -> Played {
            Ok(())
        }
        fn count_in(&self, _: &MusicCtx, _: &mut Mix) -> Played {
            Ok(())
        }
        fn fight_start(&self, _: &MusicCtx, _: &mut Mix) -> Played {
            Ok(())
        }
        fn fight(&self, _: &MusicCtx, _: &mut Mix, _: usize) -> Played {
            Ok(())
        }
        fn ko(&self, _: &MusicCtx, _: &mut Mix) -> Played {
            Ok(())
        }
        fn stinger(&self, _: &MusicCtx, _: &mut Mix, _: f64) -> Played {
            Ok(())
        }
        fn after_ko(&self, _: &MusicCtx, _: &mut Mix, _: usize, _: f64, _: f64) -> Played {
            Ok(())
        }
        fn victory(&self, _: &MusicCtx, _: &mut Mix, _: usize) -> Played {
            Ok(())
        }
        fn last_bars(&self, _: &MusicCtx, _: &mut Mix) -> Played {
            Ok(())
        }
    }

    fn no_boom(_: &ThemeOptions) -> Result<Box<dyn Bed>, ContentError> {
        Ok(Box::new(NoBoom))
    }

    static NO_BOOM_CARD: ThemeCard = ThemeCard {
        display: "Heist",
        text: "",
        key: "D",
        scale: "minor",
        chord_loops: &[],
        presets: &[],
        bars: (24, 42),
    };

    /// A ported theme whose bed has no boom (a stand-in for `heist`).
    static NO_BOOM: Theme = Theme {
        name: "heist",
        ported: true,
        card: &NO_BOOM_CARD,
        options: &[],
        voices: &[],
        own_voice: crate::themes::no_own_voice,
        classic: no_boom,
        composed: None,
    };

    /// Review Focus 1 (ruling M3-R2): the TROMBONE's PEDAL TONE calls `bed.boom` without asking, so the kit would
    /// crash on this fight mid-soundtrack. It is refused in words, before any recording is read.
    #[test]
    fn a_theme_without_a_hook_a_fighter_plays_is_refused() {
        let mut ff = episode();
        ff.music.theme = "heist".into();
        assert_eq!(
            validate_with(&ff, &NO_BOOM).unwrap_err().to_string(),
            "music.theme: Heist has no boom (a big drum hit), which the TROMBONE's part plays; pick another theme"
        );
        // the same theme under two fighters that never call it is fine (FLUTE calls no hook)
        assert!(crate::fighters::sound("FLUTE", 0, &ff).unwrap().bed_calls().is_empty());
        // the real heist (Task 34) is refused in the same words
        assert_eq!(
            validate(&ff).unwrap_err().to_string(),
            "music.theme: Heist has no boom (a big drum hit), which the TROMBONE's part plays; pick another theme"
        );
        // the big top has a boom
        assert_eq!(validate(&episode()), Ok(()));
    }

    #[test]
    fn lines_and_mix_name_what_the_fight_has() {
        let mut ff = episode();
        // an extra line nobody declares
        let line = ff.music.lines["FLUTE"].clone();
        ff.music.lines.insert("FLUTE THEME".into(), line);
        assert_eq!(
            validate(&ff).unwrap_err().to_string(),
            r#"music.lines.FLUTE THEME: the FLUTE's part reads no line "FLUTE THEME""#
        );
        // a mix bus of the bed, of a fighter, or a shared one
        let mut ff = episode();
        for bus in ["calliope", "drums", "glock", "trombone", "flute", "solo", "fx"] {
            ff.music.mix.insert(bus.into(), (1.0, 0.1));
        }
        assert_eq!(validate(&ff), Ok(()));
        ff.music.mix.insert("pad".into(), (1.0, 0.1));
        assert_eq!(
            validate(&ff).unwrap_err().to_string(),
            r#"music.mix.pad: no bus "pad" in this fight (it has: calliope, drums, flute, fx, glock, solo, trombone)"#
        );
        // an option the big top does not have
        let mut ff = episode();
        ff.music
            .theme_options
            .insert("sequel".into(), bf_core::fightfile::OptionValue::Bool(true));
        assert_eq!(
            validate(&ff).unwrap_err().to_string(),
            r#"music.theme_options.sequel: big_top has no option "sequel" (it has none)"#
        );
    }

    /// The master takes the fight file's `MIX` as the kit's `levels.update(T.MIX)`: a bus already listed keeps its
    /// place and takes the new numbers.
    #[test]
    fn the_mix_reaches_the_master() {
        let rec = bf_core::recording::Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec"))
            .expect("the recording");
        let mut ff = episode();
        let show = Show::new(&rec, &ff).expect("a show");
        let plain = SoundBuild::new(&show, &rec, &ff).unwrap().levels();
        ff.music.mix.insert("trombone".into(), (2.3, 0.2));
        let build = SoundBuild::new(&show, &rec, &ff).unwrap();
        let mixed = build.levels();
        assert_eq!(mixed.get("trombone"), Some((2.3, 0.2)));
        let order = |l: &Levels| l.iter().map(|(b, _)| b.to_string()).collect::<Vec<_>>();
        assert_eq!(order(&mixed), order(&plain));
        for (bus, level) in plain.iter().filter(|(b, _)| *b != "trombone") {
            assert_eq!(mixed.get(bus), Some(level), "{bus}");
        }
    }

    /// A band's flute and a FLUTE are two players: under Composed the fighter has a bus of its own beside the
    /// band's, so the mix levels, treats and measures the two apart. On one bus it took the band's drum kit for the
    /// DRUMS' own strokes and turned them down with it, by 3 to 14 dB (review of 2026-12-16). The Classic mix is the
    /// kit's, which plays both on one.
    #[test]
    fn a_fighter_is_not_on_the_bands_bus() {
        let rec = bf_core::recording::Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec"))
            .expect("the recording");
        let mut ff = episode();
        ff.music.theme = "samurai_duel".into();
        ff.music.arrangement = themes::COMPOSED.into();
        let show = Show::new(&rec, &ff).expect("a show");
        let build = SoundBuild::new(&show, &rec, &ff).unwrap();
        let band: Vec<(&str, (f64, f64))> = build.bed.buses().to_vec();
        let (_, bands_flute) = *band.iter().find(|(b, _)| *b == "flute").expect("the band has a flute");
        let flute = build.sounds[0].bus(&build.ctx);
        assert!(
            band.iter().all(|(b, _)| *b != flute),
            "the FLUTE is on the band's own bus {flute:?}"
        );
        // a fighter the band has no bus of plays where it always did
        assert_eq!(build.sounds[1].bus(&build.ctx), "trombone");
        // each at its own level, and the master measures the fighter's own notes
        let levels = build.levels();
        assert_eq!(levels.get("flute"), Some(bands_flute));
        let own = (build.sounds[0].bus_gain(), build.sounds[0].send());
        assert_eq!(levels.get(&flute), Some(own));
        assert_eq!(build.plan(None).expect("a plan").parts[0].bus, flute);
        let mix = build.score().unwrap();
        for bus in ["flute", flute.as_str()] {
            let x = mix.bus(bus).unwrap_or_else(|| panic!("no bus {bus:?}"));
            assert!(x.iter().any(|f| f[0] != 0.0), "{bus:?} is silent");
        }
        ff.music.arrangement = themes::CLASSIC.into();
        let show = Show::new(&rec, &ff).expect("a show");
        let build = SoundBuild::new(&show, &rec, &ff).unwrap();
        assert_eq!(build.sounds[0].bus(&build.ctx), "flute");
    }

    /// Every fighter under every theme: under Composed its bus is no bus of the band, nor one the master shares out
    /// (the solo, the effects); under Classic it is the fighter's name. [`fighter_buses`] gives them from the fight
    /// file alone, as the build does.
    #[test]
    fn every_fighter_has_its_own_bus_under_every_theme() {
        let rec = bf_core::recording::Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec"))
            .expect("the recording");
        for theme in themes::all_themes() {
            let mut ff = episode();
            ff.music.theme = theme.name.into();
            ff.music.theme_options.clear();
            for arrangement in [themes::CLASSIC, themes::COMPOSED] {
                ff.music.arrangement = arrangement.into();
                let bed = theme_bed(theme, &ff).unwrap_or_else(|e| panic!("{}: {e}", theme.name));
                for fighter in roster() {
                    let mut ff = ff.clone();
                    ff.fighters[0] = fighter.name.clone();
                    let [bus, _] = fighter_buses(&ff).unwrap();
                    if arrangement == themes::CLASSIC {
                        assert_eq!(bus, fighter.name.to_lowercase(), "{}", theme.name);
                        continue;
                    }
                    let taken = bed.buses().iter().chain(&BUS).any(|(b, _)| *b == bus);
                    assert!(!taken, "{} under {} is on {bus:?}", fighter.name, theme.name);
                }
                let show = Show::new(&rec, &ff).expect("a show");
                let build = SoundBuild::new(&show, &rec, &ff).unwrap_or_else(|e| panic!("{}: {e}", theme.name));
                let built = [0, 1].map(|k| build.sounds[k].bus(&build.ctx));
                assert_eq!(fighter_buses(&ff).unwrap(), built, "{} {arrangement}", theme.name);
            }
        }
    }

    /// A part that notes when it is made, and refuses to be made when `refuse` is set.
    struct Noting {
        k: usize,
        log: Arc<std::sync::Mutex<Vec<usize>>>,
        refuse: bool,
    }

    impl Sound for Noting {
        fn k(&self) -> usize {
            self.k
        }
        fn made(&self, _: &MusicCtx) -> Played {
            self.log.lock().unwrap().push(self.k);
            if self.refuse {
                return Err(bf_sound::music::MusicError::new("made", "refused"));
            }
            Ok(())
        }
    }

    /// The kit makes the left part, then the right (`SOUNDS = [... for k in (0, 1)]`), and an error in the left
    /// one's `__init__` stops it before the right one is made.
    #[test]
    fn parts_are_made_left_then_right() {
        let rec = bf_core::recording::Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec"))
            .expect("the recording");
        let ff = episode();
        let show = Show::new(&rec, &ff).expect("a show");
        let build = SoundBuild::new(&show, &rec, &ff).unwrap();
        let log = Arc::new(std::sync::Mutex::new(Vec::new()));
        let part = |k, refuse| Noting {
            k,
            log: log.clone(),
            refuse,
        };
        let (a, b) = (part(0, false), part(1, false));
        make_parts(&build.ctx, [&a, &b]).unwrap();
        assert_eq!(*log.lock().unwrap(), [0, 1]);
        log.lock().unwrap().clear();
        let (a, b) = (part(0, true), part(1, false));
        assert_eq!(
            make_parts(&build.ctx, [&a, &b]).unwrap_err().to_string(),
            "made: refused"
        );
        assert_eq!(*log.lock().unwrap(), [0]);
    }
}
