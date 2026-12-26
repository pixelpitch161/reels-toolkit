//! The fight file (Task 7): the whole recipe of one video, as a small TOML file (design spec section 4, "The fight
//! file"). It mirrors an episode config of the Python kit field for field (`projects/ballfight/kit/episode.py` lists
//! what each one means): `FIGHTERS` is `fighters`, `DMG_SIDE` `handicap`, `RULES` `pair_rules`, `BPM` `tempo_bpm`,
//! `MOOD` `music.theme`, `CHORDS[:2]` `music.chords_intro`, `LOOP` `music.chord_loop`, `LINES`, `SOLO`, `TITLE_HITS`
//! and `ROLES` the `music` tables, `SHARD_SEED` and `FX_SEED` `[picture]`, `CAPTION` and `TAGS` `[captions]`, and
//! `SERIES` `series_tag`. Format 2 (milestone 3) adds what the kit's other episode configs use: a 4- or 8-chord
//! `LOOP`, the bars after the last whole loop (`CHORDS[2 + n * len(LOOP):]`, `music.chords_tail`), `MIX`
//! (`music.mix`), the theme's options (`TRAILER`, `DRUMLINE`, `PLUGGED`: `music.theme_options`, checked against the
//! theme's schema by the content registry), the title card's opt-ins (`TITLE_LINES`, `TITLE_BALLS`, `MIDDLE`:
//! `[picture]`) and a chord in a solo (the kit's `SOLO` entry whose note is a tuple of notes, which ACOUSTIC strums:
//! `[beat, [note, note, ...], beats]` beside the plain `[beat, note, beats]`; see [`SoloNote`] and [`SOLO_CHORDS`]).
//!
//! [`FightFile::parse`] reads the text and checks every value; [`FightFile::to_toml`] writes the canonical text: a
//! fixed order of keys and sections, map entries sorted by name, and every float in Rust's shortest text that reads
//! back to the same bits, so the same fight file always gives the same bytes and `parse(to_toml(f)) == f`.
//!
//! Errors are one line, `field: what is wrong`, and nothing here panics on any input text.
//!
//! An old episode's timeline has no place in a fight file: FIGHT! on another bar than 2, a per-fight roster pin and
//! an episode without the VS card are no setting of any format, and a file that names one (`fight_bar`, `roster`,
//! `vs_card`) is refused with the reason in [`OLD_TIMELINE`] (milestone 4: the older episodes become fight files
//! with the series-standard beat sheet and today's roster).
//!
//! The format number: a file without `format` is refused ("missing"); `format = 0` is refused (formats start at 1); a
//! format above [`FIGHT_FORMAT`] is refused with "this app reads fight files up to format 2" before anything else in
//! the file is looked at, since a newer file may hold settings this app does not know. A format 1 file (milestones 1
//! and 2) reads with what format 1 could not say at its defaults (no tail, no mix overrides, no theme options, no
//! title opt-ins, no chord in a solo), and a setting that format 2 added is refused in it. Reading never writes: a
//! format 1 file stays as it is on disk. The fight it reads to is a format 2 fight ([`FightFile::format`] is
//! [`FIGHT_FORMAT`]), which [`FightFile::to_toml`] writes as format 2.
//!
//! The game (Bar Fight, 2026-12-17; `docs/studio/2026-12-17-bar-fight-design.md`): `game` says which [`Game`] the
//! file holds, boxing when it says none, and a Bar Fight's `[bar_fight]` table holds its [`BarSettings`] (balls a
//! side, cover and mix). Both are format 2 settings, written only for a Bar Fight, so every boxing file reads and
//! writes as it did; a `[bar_fight]` table in a boxing file is refused. Stage Dive (2026-12-17;
//! `docs/studio/2026-12-23-stage-dive-full-health-design.md`) is the third game: its `[stage_dive]` table holds its
//! [`DiveSettings`] (the kind of fight, the sides, the stage, the start and its dials), written only for a Stage Dive;
//! its `fighters` are the pair, the first two sides' first fighters. `dive.rs` holds its settings and checks.
//!
//! This file holds the types and the checks; `read.rs` is the TOML reader, `write.rs` the canonical writer, `key.rs`
//! the search key, `tests.rs` the tests.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::event::Value;
use crate::grid::Grid;
use crate::harmony;

mod dive;
mod key;
mod read;
mod write;

#[cfg(test)]
mod tests;

pub use dive::{DIAL, DIVE_KINDS, DIVE_STARTS, DiveSettings, FREE_FOR_ALL, OWN_STAGE, PLAIN_STAGE, TEAM};

/// The newest fight-file format this app reads and writes (it reads 1 and 2, and writes 2).
pub const FIGHT_FORMAT: u32 = 2;

/// The two retired fighters: never offered, never ported, never accepted in a fight file.
pub const RETIRED: [&str; 2] = ["GUITAR", "SAX"];

/// The arenas this app has (`ring` in version one).
pub const ARENAS: [&str; 1] = ["ring"];

/// The arrangements this app has: `classic` (the theme's ported bed and the fighters' own lines, the default when a
/// file gives none) and `composed` (milestone 5: the theme's layered bed with composed lines and solos).
pub const ARRANGEMENTS: [&str; 2] = ["classic", "composed"];

/// The fight effects this app has: `classic` (the series' look, the default when a file gives none, so every
/// earlier video draws as it did) and `bold` (the upgraded attack visuals of 2026-11-24: readable weapons, hit
/// sizes, wind-up warnings, status marks and a side banner for each fighter's special move).
pub const EFFECTS: [&str; 2] = ["classic", "bold"];

/// The arenas a fight can be drawn in (the arenas of 2026-12-09, `docs/studio/2026-12-09-arenas-design.md`):
/// `original` (the arena of every fight made before them, the default when a file gives none), the twelve venues and
/// the remaster of the Main Event (2026-12-24). Only the picture reads it; the fight is the same in every one.
pub const VENUES: [&str; 14] = [
    "original",
    "main_event",
    "concert_hall",
    "rock_festival",
    "neon_grid",
    "jazz_club",
    "fiesta_plaza",
    "barn_dance",
    "friday_night_lights",
    "colosseum",
    "warehouse_cage",
    "cathedral",
    "ice_rink",
    "remaster",
];

/// The moods (`purple` the default) of the arenas that have some: see [`venue_moods`].
pub const VENUE_MOODS: [&str; 7] = [
    "purple",
    "red_hot",
    "ice_blue",
    "black_gold",
    "classic_boxing",
    "winter_gala",
    "emerald",
];

/// The moods the arena `venue` can be drawn in, `purple` first; none for an arena without moods. The Main Event and its
/// remaster share the first five, and each has a sixth of its own.
pub fn venue_moods(venue: &str) -> &'static [&'static str] {
    const MAIN: [&str; 6] = [
        "purple",
        "red_hot",
        "ice_blue",
        "black_gold",
        "classic_boxing",
        "winter_gala",
    ];
    const REMASTER: [&str; 6] = [
        "purple",
        "red_hot",
        "ice_blue",
        "black_gold",
        "classic_boxing",
        "emerald",
    ];
    match venue {
        "main_event" => &MAIN,
        "remaster" => &REMASTER,
        _ => &[],
    }
}

/// The newest edition of the fight rework's ground rules (`rework` in the pair rules): what a fight made today is
/// fought under. An edition is frozen once it has shipped, so that every fight made under it replays as it was; what
/// each one changed is in `docs/studio/HANDOFF.md`, "The fight rework: ground rules".
pub const REWORK: i64 = 2;

/// Whether the value of a fight's `rework` rule turns the fight rework's ground rules on: any edition there is.
pub fn is_rework(rule: Option<&Value>) -> bool {
    matches!(rule, Some(Value::Int(1..=REWORK)))
}

/// How many fighters a fight has.
pub const FIGHTERS: usize = 2;

/// The bars before the chord loop: the title card (bar 0) and the count-in (bar 1); the loop starts on FIGHT!.
pub const INTRO_BARS: usize = 2;

/// The lengths a chord loop may have, in bars (the kit's `LOOP`s are 4 or 8 chords).
pub const LOOP_LENGTHS: [usize; 2] = [4, 8];

/// The most chords the tail may hold (the kit's configs have 0 to 6 bars after their last whole loop).
pub const TAIL_MAX: usize = 8;
/// The most the Band slider moves the band against the fighters, in dB, either way (`music.band_level`).
pub const BAND_LEVEL: f64 = 6.0;

/// The most a fighter's Volume slider moves it against the usual mix, in dB, either way (`music.tuning`).
pub const FIGHTER_LEVEL: f64 = 6.0;
/// The most steps a fighter's "How showy" and "How busy" settings take, either way (`music.tuning`).
pub const TUNING_STEPS: i32 = 1;
/// The most a fighter's "Backing hits" slider moves the notes its hits add while it backs, in dB, either way
/// (`music.tuning`).
pub const HITS_LEVEL: f64 = 6.0;
/// The note limits a fighter's backing hits may have: one added note in so many sixteenths (a half note, a quarter,
/// an eighth, every hit), the Music screen's "Backing hit limit", in its order (`music.tuning`).
pub const HIT_LIMITS: [u8; 4] = [8, 4, 2, 1];
/// The usual note limit: one added note an eighth note.
pub const HIT_LIMIT: u8 = 2;

/// The tempos a fight file may ask for, in beats a minute (both ends included).
pub const TEMPO_RANGE: (f64, f64) = (30.0, 300.0);

/// The shatter seed when the file gives none (the kit's `SHARD_SEED` default).
pub const SHARD_SEED: u64 = 271;

/// How a rest is written in a `music.lines` list (Python's `None`).
pub const REST: &str = "rest";

/// The largest bus gain `music.mix` takes (the kit's configs go up to 2.7).
pub const MIX_GAIN_MAX: f64 = 10.0;

/// The largest reverb send `music.mix` takes (the kit's configs go up to 0.45; 1 is all of it).
pub const MIX_SEND_MAX: f64 = 1.0;

/// The fighters whose part can play a chord in its solo ([`SoloNote::Chord`]): the kit's ACOUSTIC strums one
/// (`acoustic.py` `solo`: "a tuple is a strum (up on the off-beats), a number a picked note"). Every other kit
/// part turns the entry's note into a number (`int(m)`, `round(m, 3)`, `m < 24`, `m > hi`, `np.clip(m, ...)`, or
/// ORGAN's `kind_, r = m` for its own `(chord name, root)` pairs) and stops with a `TypeError` or `ValueError` on
/// a tuple of notes, so `validate` refuses a chord in any other fighter's solo.
pub const SOLO_CHORDS: [&str; 1] = ["ACOUSTIC"];

/// What an old episode's timeline could ask for and a fight file cannot (milestone 4, Review Focus 6): the Studio
/// has one beat sheet (the VS card on bar 0, the count-in on bar 1, FIGHT! on bar 2) and one roster. None of these
/// is a setting of any format, so a file that names one is refused with this one-line reason and the value found,
/// instead of "unknown setting" (the kit's `FIGHT_BAR`, a per-episode roster pin like #40's `steer`, an episode
/// without the VS card). Each is the setting's path in the file and why.
pub const OLD_TIMELINE: [(&str, &str); 4] = [
    (
        "fight_bar",
        "FIGHT! is on bar 2 in every fight (the VS card on bar 0, the count-in on bar 1); an old episode's FIGHT! bar \
         is not a setting",
    ),
    (
        "roster",
        "every fight uses today's roster; a fight file cannot pin a fighter's numbers",
    ),
    (
        "vs_card",
        "every fight opens on the VS card (bar 0); it cannot be left out",
    ),
    (
        "picture.vs_card",
        "every fight opens on the VS card (bar 0); it cannot be left out",
    ),
];

/// How [`Middle::Divider`] is written (the kit's word for it).
pub const MIDDLE_DIVIDER: &str = "divider";

/// The largest seed a TOML file can hold (TOML integers are signed 64-bit).
const SEED_MAX: u64 = i64::MAX as u64;

/// One fight: everything that makes its video.
#[derive(Clone, Debug, PartialEq)]
pub struct FightFile {
    /// The fight-file format: [`FIGHT_FORMAT`] for a file read from text (an older file reads as this format's
    /// fight) and for every file this app makes; `validate` refuses a newer one.
    pub format: u32,
    /// The version of the app that wrote the file.
    pub app_version: String,
    /// The game (format 2, `game`; Bar Fight, 2026-12-17): Boxing when a file gives none, so every fight made
    /// before Bar Fight is the boxing it was. Written only for a Bar Fight or a Stage Dive.
    pub game: Game,
    /// A Bar Fight's settings (format 2, the `[bar_fight]` table): the defaults ([`BarSettings::DEFAULT`]) where a
    /// file gives none. Only a Bar Fight has them: a boxing file's `[bar_fight]` table is refused, and a boxing
    /// fight's are never written, checked or part of its search key (they read back as the defaults).
    pub bar: BarSettings,
    /// A Stage Dive's settings (format 2, the `[stage_dive]` table; Stage Dive, 2026-12-17): the defaults
    /// ([`DiveSettings::default`]) where a file gives none. Only a Stage Dive has them: another game's
    /// `[stage_dive]` table is refused, and its settings are never written, checked or part of its search key.
    pub dive: DiveSettings,
    /// The fighters, left corner (screen left) first.
    pub fighters: Vec<String>,
    /// The arena (`ring`).
    pub arena: String,
    /// Each fighter's damage handicap, in fighter order (the kit's `DMG_SIDE`; default 1.0 each, which is what no
    /// handicap does).
    pub handicap: Vec<f64>,
    /// The damage scale both share (default 1.0).
    pub dmg_scale: f64,
    /// Opt-in engine rules for this pair, such as `swat_cobras = true` (default none).
    pub pair_rules: BTreeMap<String, Value>,
    /// The base tempo; the grid snaps it so a whole number of bars fills 61 s.
    pub tempo_bpm: f64,
    /// The chosen fight (`None` until one is picked).
    pub seed: Option<u64>,
    /// The music settings.
    pub music: Music,
    /// The picture's own seeds and the title card's opt-ins.
    pub picture: PictureSeeds,
    /// The post texts.
    pub captions: Captions,
    /// An old episode's "BALLFIGHT #N" tag (new fights leave it out).
    pub series_tag: Option<String>,
}

/// The games this app makes (`docs/studio/2026-12-17-bar-fight-design.md`): boxing, two balls in the ring; Bar
/// Fight, teams of balls of one instrument a side trading two-bar turns of shots on a page of music; and Stage Dive,
/// fighters on a festival stage taking one-bar turns, a walk and a hit each. In JSON (a saved draft, a match record) a game
/// is its fight-file word, [`Game::word`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Game {
    /// Two balls in the ring: every fight made before Bar Fight.
    #[default]
    Boxing,
    /// Teams of balls trading two-bar turns of shots on a page of music.
    BarFight,
    /// Fighters on a festival stage of any shape, one at a time a walk and a hit on the big beat; at zero health into
    /// the crowd (`docs/studio/2026-12-23-stage-dive-full-health-design.md`).
    StageDive,
}

impl Game {
    /// The game's word in a fight file (`game = "bar_fight"`).
    pub fn word(self) -> &'static str {
        match self {
            Game::Boxing => "boxing",
            Game::BarFight => "bar_fight",
            Game::StageDive => "stage_dive",
        }
    }

    /// The game a fight file's word names, or `None` for a word that is no game.
    pub fn from_word(word: &str) -> Option<Game> {
        match word {
            "boxing" => Some(Game::Boxing),
            "bar_fight" => Some(Game::BarFight),
            "stage_dive" => Some(Game::StageDive),
            _ => None,
        }
    }
}

/// A Bar Fight's settings (the `[bar_fight]` table): the desk's Balls a side, and its Page row's Cover and Mix
/// sliders (design section 8.2).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BarSettings {
    /// Balls a side, both sides the same, from [`BALLS`]'s low to its high; each side's 1000 HP is split over them.
    pub balls: u8,
    /// How much cover the page has, from 0 (a few notes) to 1 (lots).
    pub cover: f64,
    /// The cover's two kinds, from 0 (all big notes) to 1 (all note heads).
    pub mix: f64,
}

impl BarSettings {
    /// A Bar Fight's settings where its file gives none: 3 balls a side, cover and mix halfway.
    pub const DEFAULT: BarSettings = BarSettings {
        balls: 3,
        cover: 0.5,
        mix: 0.5,
    };
}

impl Default for BarSettings {
    /// [`BarSettings::DEFAULT`], so a draft or record that holds no Bar Fight settings reads with the fight file's.
    fn default() -> BarSettings {
        BarSettings::DEFAULT
    }
}

/// How many balls a side a Bar Fight may have (both ends included): one a side is a duel.
pub const BALLS: (u8, u8) = (1, 4);

/// The music of a fight.
#[derive(Clone, Debug, PartialEq)]
pub struct Music {
    /// The theme (the kit's mood), such as `big_top`.
    pub theme: String,
    /// The arrangement: `classic` (the default when a file gives none) or `composed`.
    pub arrangement: String,
    /// The fighters whose lines and solos are kept as written under the `composed` arrangement (format 2, optional:
    /// none when a file gives none). Every other fighter plays the composer's line and solo there.
    pub pinned: Vec<String>,
    /// The key's note name, such as `E`.
    pub key: String,
    /// The scale's name (default `minor`, as in the kit).
    pub scale: String,
    /// The chords of bars 0 and 1.
    pub chords_intro: Vec<String>,
    /// The chord loop from FIGHT! on: 4 or 8 chords (the kit's `LOOP`).
    pub chord_loop: Vec<String>,
    /// The bars after the last whole loop, 0 to [`TAIL_MAX`] chords (format 2; a format 1 file has none). The song
    /// is the intro, the loop repeated (the last repeat may stop part-way), then the tail: see
    /// [`crate::harmony::chords_for`].
    pub chords_tail: Vec<String>,
    /// The composer's seed.
    pub music_seed: u64,
    /// The melody style of the `composed` arrangement (format 2, optional: `signature`, `climbing`, `riff`, `runs`,
    /// `broken_chords` or `anchor`). A file without one plays `signature`, as does a word this app does not know;
    /// the `classic` arrangement has no styles.
    pub melody_style: Option<String>,
    /// How much louder the band plays against the fighters than the `composed` master's default, in dB (format 2,
    /// optional: the Music screen's Band slider, [`BAND_LEVEL`] at most either way). A file without one plays the
    /// default; the `classic` arrangement ignores it.
    pub band_level: Option<f64>,
    /// Whether the fighter without the tune plays quiet notes on its own hits and moves under the `composed`
    /// arrangement, and every hit on its own turn gets a note (format 2, optional: the Music screen's "Backing hits"
    /// switch). A file without it plays them; the `classic` arrangement ignores it.
    pub backing_hits: bool,
    /// Who plays what (`bass`, `melody`, ...), by fighter.
    pub roles: BTreeMap<String, String>,
    /// Hand-written lines over the loop (8 notes a bar = 8ths, 4 = beats), by fighter, or by an extra line a
    /// fighter declares (its name, a space and more, such as `HORN THEME`); `None` is a rest. A line has the same
    /// whole number of notes for every bar of the loop.
    pub lines: BTreeMap<String, Vec<Option<i32>>>,
    /// Victory solos as `(beat, note or chord, beats)`, by fighter. Only a fighter of [`SOLO_CHORDS`] may have a
    /// chord in its solo.
    pub solos: BTreeMap<String, Vec<(f64, SoloNote, f64)>>,
    /// The notes each fighter plays as its name slams in.
    pub title_hits: BTreeMap<String, Vec<i32>>,
    /// The kit's `MIX` (format 2): a bus's `(gain, reverb send)` in the master instead of its own, by bus name.
    /// Which buses exist (the theme's, the fighters', the shared ones) is the content registry's to check. The kit
    /// applies its `MIX` in the config's order, but only buses that already have a level are named in it, and those
    /// keep their place: a sorted map gives the same master.
    pub mix: BTreeMap<String, (f64, f64)>,
    /// The theme's options by the theme's own names (format 2), such as `sequel = true` for the kit's
    /// `TRAILER = dict(sequel=True)`: each is true or false, a number or a text. The theme's schema is checked by
    /// the content registry.
    pub theme_options: BTreeMap<String, OptionValue>,
    /// Each fighter's tuning under the `composed` arrangement, by fighter (format 2, optional: the Music screen's
    /// Volume, "How showy" and "How busy"). A fighter without one plays as the composer and the mix leave it; the
    /// `classic` arrangement ignores it.
    pub tuning: BTreeMap<String, Tuning>,
}

/// A fighter's tuning after the composer has written its part ([`Music::tuning`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    /// How much louder the fighter stands in the mix than usual, in dB ([`FIGHTER_LEVEL`] at most either way).
    pub level: f64,
    /// How showy its playing is: steps later (under 0) or earlier (over 0) on the technique ramp, [`TUNING_STEPS`]
    /// at most either way.
    pub showy: i32,
    /// How busy its tune is: steps sparser (under 0) or busier (over 0), [`TUNING_STEPS`] at most either way.
    pub busy: i32,
    /// How much louder the notes its hits add while it backs are than usual, in dB ([`HITS_LEVEL`] at most either
    /// way).
    pub hits: f64,
    /// Its backing hits' note limit: one added note in so many sixteenths, one of [`HIT_LIMITS`].
    pub limit: u8,
}

impl Default for Tuning {
    fn default() -> Tuning {
        Tuning {
            level: 0.0,
            showy: 0,
            busy: 0,
            hits: 0.0,
            limit: HIT_LIMIT,
        }
    }
}

impl Tuning {
    /// Whether this is the usual tuning: nothing a fight file needs to say.
    pub fn is_usual(&self) -> bool {
        *self == Tuning::default()
    }
}

/// A theme option's value: true or false, a number or a text (there is no "no value": TOML has none to write, so
/// an option is either given or left out).
#[derive(Clone, Debug)]
pub enum OptionValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
}

impl PartialEq for OptionValue {
    /// Bit-exact: `Float`s compare by their bits (as [`Value`] does).
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (OptionValue::Bool(a), OptionValue::Bool(b)) => a == b,
            (OptionValue::Int(a), OptionValue::Int(b)) => a == b,
            (OptionValue::Float(a), OptionValue::Float(b)) => a.to_bits() == b.to_bits(),
            (OptionValue::Str(a), OptionValue::Str(b)) => a == b,
            _ => false,
        }
    }
}

/// What one entry of a solo plays: one note (the kit's number, written `[beat, note, beats]`) or a chord (the kit's
/// tuple of notes, written `[beat, [note, note, ...], beats]`, in the config's order: low string first for a
/// strum).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SoloNote {
    /// One MIDI note.
    Note(i32),
    /// Several MIDI notes played together (at least one).
    Chord(Vec<i32>),
}

impl SoloNote {
    /// The entry's notes: the one note, or the chord's in order.
    pub fn notes(&self) -> &[i32] {
        match self {
            SoloNote::Note(n) => std::slice::from_ref(n),
            SoloNote::Chord(ns) => ns,
        }
    }

    /// The single note, or `None` for a chord.
    pub fn single(&self) -> Option<i32> {
        match self {
            SoloNote::Note(n) => Some(*n),
            SoloNote::Chord(_) => None,
        }
    }
}

impl From<i32> for SoloNote {
    fn from(n: i32) -> SoloNote {
        SoloNote::Note(n)
    }
}

/// A solo of single notes, `(beat, midi note, beats)` each, as solo entries (the kit's sketch, `default_solo`, and
/// most fighters' solos are these).
pub fn solo_of_notes(notes: &[(f64, i32, f64)]) -> Vec<(f64, SoloNote, f64)> {
    notes.iter().map(|&(b, n, d)| (b, SoloNote::Note(n), d)).collect()
}

/// The picture's seeds and the title card's opt-ins.
#[derive(Clone, Debug, PartialEq)]
pub struct PictureSeeds {
    /// The shatter seed (default 271).
    pub shard_seed: u64,
    /// The particle seed; `None` takes the kit's default, see [`FightFile::fx_seed`].
    pub fx_seed: Option<u64>,
    /// The kit's `TITLE_LINES` (format 2): a fighter's name on the VS card as two stacked lines, by fighter.
    pub title_lines: BTreeMap<String, (String, String)>,
    /// The kit's `TITLE_BALLS` (format 2): the VS card's two big balls as `[cx, cy, r]`, left corner first, moved
    /// to make room for a two-line name. `None` keeps the card's own.
    pub title_balls: Option<[[f64; 3]; 2]>,
    /// The kit's `MIDDLE` (format 2): another word instead of VS, and how it is turned. `None` is VS.
    pub middle: Option<(String, Middle)>,
    /// The fight effects (format 2): one of [`EFFECTS`]; `classic` when a file gives none.
    pub effects: String,
    /// The bold hit effects (format 2, `hit_fx`): the damage numbers, the HP ring on each ball, the white flash,
    /// the HUD jolt, the crowd's camera flashes and the K.O. blow. On by default; they show only with the bold
    /// effects ([`FightFile::hit_fx`]).
    pub hit_fx: bool,
    /// The colour designs (format 2, `designs`; 2026-12-09): the number of the colour design each fighter wears,
    /// left corner first. 0 is the instrument as it always was, 1 its first design. Both 0 when a file gives
    /// none, so every fight made before the designs is drawn as it was. Which designs a fighter has is the
    /// content's to say (`bf_content::designs`).
    pub designs: [u32; 2],
    /// The arena the fight is drawn in (format 2, `venue`; 2026-12-09): one of [`VENUES`], `original` when a file
    /// gives none, so every fight made before the arenas is drawn as it was.
    pub venue: String,
    /// The arena's mood (format 2, `venue_mood`): one of [`VENUE_MOODS`], `purple` when a file gives none. An arena that
    /// does not have it is drawn in `purple` ([`venue_moods`]).
    pub venue_mood: String,
    /// The size of the hit numbers (format 2, `number_size`; 2026-12-10): every damage number, combo count, CRIT!
    /// and ROPE SLAM but the K.O. blow's, as a share of their own size, from [`NUMBER_SIZE`]'s low to its high.
    /// 1.0 when a file gives none, so every fight made before it is drawn as it was. Set from the app's Settings.
    pub number_size: f64,
    /// The opening's hooks (format 2, `opening` and the keys beside it): who asked for the fight, the question in
    /// the countdown, the teams and the records. `None` is the opening of every fight made before them; they show
    /// only with the bold effects ([`FightFile::opening`]).
    pub opening: Option<Opening>,
}

/// The range of `picture.number_size`: half to one and a half times the numbers' own size.
pub const NUMBER_SIZE: (f64, f64) = (0.5, 1.5);

/// The words `picture.opening` may list: both names on beat 1 with VS on beat 3, and the question in the countdown.
pub const OPENING_PARTS: [&str; 2] = ["together", "question"];

/// The opening's hooks (the intro card hooks, 2026-12-09; `docs/studio/2026-12-09-intro-card-hooks-design.md`).
/// The picture draws only what is here: the app fills it in when a render starts.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Opening {
    /// `opening` lists `together`: both names slam on beat 1, each fighter's block on beat 2, VS on beat 3.
    pub together: bool,
    /// `opening` lists `question`: WHO WINS? and the two answers above the ring during the countdown.
    pub question: bool,
    /// `requested_by`: the handles of the people who asked for the fight, the first one first.
    pub requested_by: Vec<String>,
    /// `request_comment`: the first requester's comment, one line; empty for none.
    pub comment: String,
    /// `request_pick`: the fighter the first requester backs.
    pub pick: Option<String>,
    /// `request_count`: how many people asked in all; 0 when not given.
    pub count: u32,
    /// `teams`: each fighter's section as the card names it ("WOODWINDS"), left corner first.
    pub teams: Option<[String; 2]>,
    /// `records`: each fighter's wins and losses, left corner first; in a Stage Dive everybody's, side after side as
    /// `stage_dive.sides` lists them.
    pub records: Option<Vec<[u32; 2]>>,
}

impl Opening {
    /// Which fighter (0 or 1) the requester backs, if the pick is one of `fighters`.
    pub fn pick_side(&self, fighters: &[String]) -> Option<usize> {
        let pick = self.pick.as_ref()?;
        fighters.iter().take(2).position(|f| f == pick)
    }
}

/// How the title card's middle word is turned (the second value of the kit's `MIDDLE`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Middle {
    /// Along the card's diagonal divider (`'divider'`).
    Divider,
    /// Turned this many degrees.
    Degrees(f64),
}

/// The post texts.
#[derive(Clone, Debug, PartialEq)]
pub struct Captions {
    /// The post caption.
    pub caption: String,
    /// Instagram's tags.
    pub instagram: String,
    /// TikTok's tags.
    pub tiktok: String,
    /// YouTube Shorts' title, description and tags (three texts, or none).
    pub shorts: Vec<String>,
}

/// What the content registry says about a fighter name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameStatus {
    Known,
    Unknown,
    Retired,
}

/// A fight file this app cannot use: the field, and what is wrong with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FightFileError {
    /// The field, as a path such as `music.chord_loop[2]` (or `line N` for text that is not TOML).
    pub field: String,
    /// What is wrong, in one line.
    pub message: String,
}

impl fmt::Display for FightFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.field, self.message)
    }
}

impl std::error::Error for FightFileError {}

fn err(field: impl Into<String>, message: impl Into<String>) -> FightFileError {
    FightFileError {
        field: field.into(),
        message: message.into(),
    }
}

impl FightFile {
    /// Every check [`FightFile::parse`] makes, plus the fighter names against the registry: `names` says whether a
    /// name is in the roster, unknown, or retired. For a fight file built in code as well as one read from text.
    pub fn validate(&self, names: &dyn Fn(&str) -> NameStatus) -> Result<(), FightFileError> {
        self.check(Some(names))
    }

    /// The bar and beat grid at this fight's tempo.
    pub fn grid(&self) -> Grid {
        Grid::new(self.tempo_bpm)
    }

    /// One chord per bar of `n_bars`: the intro, the loop repeated (the last repeat may stop part-way), then the
    /// tail ([`harmony::chords_for`] of this fight's chords).
    pub fn chords(&self, n_bars: usize) -> Vec<String> {
        let m = &self.music;
        harmony::chords_for(&m.chords_intro, &m.chord_loop, &m.chords_tail, n_bars)
    }

    /// Whether the fight runs under the fight rework's ground rules, whichever edition ([`is_rework`]).
    pub fn reworked(&self) -> bool {
        is_rework(self.pair_rules.get("rework"))
    }

    /// Fighter `k`'s form in a fight of this file, as the engine's rules give it ([`crate::recording::Recording::form`]).
    pub fn form(&self, k: usize) -> i64 {
        if !self.reworked() {
            return 0;
        }
        match self.pair_rules.get("forms") {
            Some(Value::List(forms)) => match forms.get(k) {
                Some(Value::Int(f)) => *f,
                _ => 1,
            },
            _ => 1,
        }
    }

    /// What every hit-point figure a person sees is multiplied by: 10 for a rework fight (1000 HP, the engine
    /// keeps its own units), else 1.
    pub fn hp_shown(&self) -> f64 {
        if self.reworked() { 10.0 } else { 1.0 }
    }

    /// Whether the fight is drawn with the `bold` effects ([`EFFECTS`]).
    pub fn bold(&self) -> bool {
        self.picture.effects == EFFECTS[1]
    }

    /// The opening's hooks, if the file has them and the fight is drawn with the bold effects.
    pub fn opening(&self) -> Option<&Opening> {
        self.picture.opening.as_ref().filter(|_| self.bold())
    }

    /// Whether the fight is drawn with the bold hit effects: the bold effects, and `picture.hit_fx` not false.
    pub fn hit_fx(&self) -> bool {
        self.bold() && self.picture.hit_fx
    }

    /// The particle seed: `picture.fx_seed`, or the kit's default, the sum of the fighter names' character codes
    /// modulo 1000 (`sum(map(ord, a + b)) % 1000`).
    pub fn fx_seed(&self) -> u64 {
        self.picture.fx_seed.unwrap_or_else(|| {
            self.fighters
                .iter()
                .flat_map(|n| n.chars())
                .map(|c| u64::from(u32::from(c)))
                .sum::<u64>()
                % 1000
        })
    }

    /// The checks of `parse` and `validate`, in a fixed order (the first problem found is reported).
    fn check(&self, names: Option<&dyn Fn(&str) -> NameStatus>) -> Result<(), FightFileError> {
        if self.format == 0 {
            return Err(err("format", "0 is not a fight file format (they start at 1)"));
        }
        if self.format > FIGHT_FORMAT {
            return Err(err(
                "format",
                format!(
                    "this app reads fight files up to format {FIGHT_FORMAT} (this file is format {})",
                    self.format
                ),
            ));
        }
        if self.fighters.len() != FIGHTERS {
            return Err(err(
                "fighters",
                format!("{FIGHTERS} fighters needed, found {}", self.fighters.len()),
            ));
        }
        for (i, name) in self.fighters.iter().enumerate() {
            let field = format!("fighters[{i}]");
            let status = names.map(|f| f(name));
            if RETIRED.contains(&name.as_str()) || status == Some(NameStatus::Retired) {
                return Err(err(field, format!("{name:?} is retired")));
            }
            if let Some(j) = self.fighters[..i].iter().position(|m| m == name) {
                return Err(err(field, format!("{name:?} is already fighters[{j}]")));
            }
            if status == Some(NameStatus::Unknown) {
                return Err(err(field, format!("{name:?} is not in the roster")));
            }
        }
        if !ARENAS.contains(&self.arena.as_str()) {
            return Err(err(
                "arena",
                format!("{:?} is not an arena (this app has: {})", self.arena, ARENAS.join(", ")),
            ));
        }
        if self.handicap.len() != self.fighters.len() {
            return Err(err(
                "handicap",
                format!(
                    "{} numbers needed (one per fighter), found {}",
                    self.fighters.len(),
                    self.handicap.len()
                ),
            ));
        }
        for (i, &h) in self.handicap.iter().enumerate() {
            above_zero(h, &format!("handicap[{i}]"))?;
        }
        above_zero(self.dmg_scale, "dmg_scale")?;
        for (k, v) in &self.pair_rules {
            if has_null(v) {
                return Err(err(path("pair_rules", k), "has no value (TOML cannot write one)"));
            }
        }
        if self.game == Game::BarFight {
            self.bar.check()?;
        }
        if self.game == Game::StageDive {
            self.dive.check(&self.fighters, names)?;
        }
        let (lo, hi) = TEMPO_RANGE;
        if !(lo..=hi).contains(&self.tempo_bpm) {
            return Err(err(
                "tempo_bpm",
                format!("must be from {lo} to {hi}, found {:?}", self.tempo_bpm),
            ));
        }
        let seeds = [
            ("seed", self.seed),
            ("music.music_seed", Some(self.music.music_seed)),
            ("picture.shard_seed", Some(self.picture.shard_seed)),
            ("picture.fx_seed", self.picture.fx_seed),
        ];
        for (field, seed) in seeds {
            if let Some(s) = seed.filter(|&s| s > SEED_MAX) {
                return Err(err(field, format!("must be at most {SEED_MAX}, found {s}")));
            }
        }
        self.music.check(&self.fighters)?;
        self.picture.check(&self.fighters)?;
        self.check_records()?;
        let n = self.captions.shorts.len();
        if n != 0 && n != 3 {
            return Err(err(
                "captions.shorts",
                format!("3 texts needed (title, description, tags), found {n}"),
            ));
        }
        Ok(())
    }

    /// The opening's records are one for each fighter. A Stage Dive of more than two may have only its pair's: files made
    /// before its card showed them do.
    fn check_records(&self) -> Result<(), FightFileError> {
        let Some(records) = self.picture.opening.as_ref().and_then(|o| o.records.as_ref()) else {
            return Ok(());
        };
        let all = match self.game {
            Game::StageDive => self.dive.heads(),
            Game::Boxing | Game::BarFight => FIGHTERS,
        };
        if records.len() == all || records.len() == FIGHTERS {
            return Ok(());
        }
        Err(err(
            "picture.records",
            format!("{all} records needed (one per fighter), found {}", records.len()),
        ))
    }
}

impl Music {
    fn check(&self, fighters: &[String]) -> Result<(), FightFileError> {
        if !ARRANGEMENTS.contains(&self.arrangement.as_str()) {
            return Err(err(
                "music.arrangement",
                format!(
                    "{:?} is not an arrangement (this app has: {})",
                    self.arrangement,
                    ARRANGEMENTS.join(", ")
                ),
            ));
        }
        for name in &self.pinned {
            if !fighters.iter().any(|f| f == name) {
                return Err(err("music.pinned", format!("{name:?} is not one of the fighters")));
            }
        }
        if let Some(level) = self.band_level
            && !(-BAND_LEVEL..=BAND_LEVEL).contains(&level)
        {
            return Err(err(
                "music.band_level",
                format!("{level} dB is outside -{BAND_LEVEL} to +{BAND_LEVEL}"),
            ));
        }
        harmony::pitch_class(&self.key).map_err(|e| err("music.key", e.to_string()))?;
        harmony::scale(&self.scale).map_err(|e| err("music.scale", e.to_string()))?;
        if self.chords_intro.len() != INTRO_BARS {
            return Err(err(
                "music.chords_intro",
                format!(
                    "{INTRO_BARS} chords needed (the title card and the count-in), found {}",
                    self.chords_intro.len()
                ),
            ));
        }
        if !LOOP_LENGTHS.contains(&self.chord_loop.len()) {
            let [a, b] = LOOP_LENGTHS;
            return Err(err(
                "music.chord_loop",
                format!("{a} or {b} chords needed, found {}", self.chord_loop.len()),
            ));
        }
        if self.chords_tail.len() > TAIL_MAX {
            return Err(err(
                "music.chords_tail",
                format!(
                    "at most {TAIL_MAX} chords (the bars after the last whole loop), found {}",
                    self.chords_tail.len()
                ),
            ));
        }
        let lists = [
            ("music.chords_intro", &self.chords_intro),
            ("music.chord_loop", &self.chord_loop),
            ("music.chords_tail", &self.chords_tail),
        ];
        for (field, chords) in lists {
            for (i, c) in chords.iter().enumerate() {
                harmony::parse_chord(c).map_err(|e| err(format!("{field}[{i}]"), e.to_string()))?;
            }
        }
        let fighting = |table: &str, name: &str| {
            if fighters.iter().any(|f| f == name) {
                Ok(())
            } else {
                Err(err(path(table, name), format!("{name} is not one of the fighters")))
            }
        };
        for name in self.roles.keys() {
            fighting("music.roles", name)?;
        }
        let bars = self.chord_loop.len();
        for (name, line) in &self.lines {
            let field = path("music.lines", name);
            if !fighters.iter().any(|f| f == name || is_extra_line(name, f)) {
                return Err(err(
                    field,
                    format!(
                        "{name} is not one of the fighters (an extra line is named after its fighter, such as \
                         \"HORN THEME\")"
                    ),
                ));
            }
            check_line(name, line, bars)?;
        }
        for (name, solo) in &self.solos {
            fighting("music.solos", name)?;
            let field = path("music.solos", name);
            for (i, (beat, note, beats)) in solo.iter().enumerate() {
                let (beat, beats) = (*beat, *beats);
                let f = format!("{field}[{i}]");
                if !beat.is_finite() || beat < 0.0 {
                    return Err(err(f, format!("the beat must be 0 or more, found {beat:?}")));
                }
                if let SoloNote::Chord(notes) = note {
                    if !SOLO_CHORDS.contains(&name.as_str()) {
                        return Err(err(
                            f,
                            format!(
                                "a chord, but {name}'s solo plays one note at a time (the kit's {name} part stops \
                                 on a chord; only {} can strum one)",
                                SOLO_CHORDS.join(", ")
                            ),
                        ));
                    }
                    if notes.is_empty() {
                        return Err(err(f, "a chord needs at least one note"));
                    }
                }
                match note {
                    SoloNote::Note(n) => check_midi(*n, &f)?,
                    SoloNote::Chord(ns) => {
                        for (j, &n) in ns.iter().enumerate() {
                            check_chord_note(n, j, &f)?;
                        }
                    }
                }
                if !beats.is_finite() || beats <= 0.0 {
                    return Err(err(f, format!("the length must be above 0, found {beats:?}")));
                }
            }
        }
        for (name, hits) in &self.title_hits {
            fighting("music.title_hits", name)?;
            for (i, &n) in hits.iter().enumerate() {
                check_midi(n, &format!("{}[{i}]", path("music.title_hits", name)))?;
            }
        }
        for (name, t) in &self.tuning {
            fighting("music.tuning", name)?;
            let field = path("music.tuning", name);
            if !(-FIGHTER_LEVEL..=FIGHTER_LEVEL).contains(&t.level) {
                return Err(err(
                    field,
                    format!(
                        "the level {} dB is outside -{FIGHTER_LEVEL} to +{FIGHTER_LEVEL}",
                        t.level
                    ),
                ));
            }
            if !(-HITS_LEVEL..=HITS_LEVEL).contains(&t.hits) {
                return Err(err(
                    field,
                    format!(
                        "the backing hits' level {} dB is outside -{HITS_LEVEL} to +{HITS_LEVEL}",
                        t.hits
                    ),
                ));
            }
            if !HIT_LIMITS.contains(&t.limit) {
                return Err(err(
                    field,
                    format!("limit = {} is not one of {HIT_LIMITS:?} (sixteenths)", t.limit),
                ));
            }
            for (what, steps) in [("showy", t.showy), ("busy", t.busy)] {
                if steps.abs() > TUNING_STEPS {
                    return Err(err(
                        field,
                        format!("{what} = {steps} is outside -{TUNING_STEPS} to +{TUNING_STEPS}"),
                    ));
                }
            }
        }
        for (bus, &(gain, send)) in &self.mix {
            let field = path("music.mix", bus);
            if bus.is_empty() {
                return Err(err(field, "a bus needs a name"));
            }
            for (what, x, most) in [("gain", gain, MIX_GAIN_MAX), ("reverb send", send, MIX_SEND_MAX)] {
                if !x.is_finite() || x < 0.0 {
                    return Err(err(field, format!("the {what} must be 0 or more, found {x:?}")));
                }
                if x > most {
                    return Err(err(field, format!("the {what} must be at most {most:?}, found {x:?}")));
                }
            }
        }
        for (key, v) in &self.theme_options {
            let field = path("music.theme_options", key);
            if let OptionValue::Float(x) = v
                && !x.is_finite()
            {
                return Err(err(field, format!("must be a finite number, found {x:?}")));
            }
        }
        Ok(())
    }
}

/// The check every `music.lines` entry goes through (the fight file's own check calls it): a line named `name`
/// over a chord loop of `loop_len` chords holds at least one note a bar, the same whole number of notes for every
/// bar, and only MIDI notes (0 to 127) or rests. The kit's `line_at` reads `len(line) // len(LOOP)` notes a bar,
/// so a shorter line would divide by zero there; spare notes it never plays are refused here.
///
/// # Errors
/// `music.lines.<name>` (or `music.lines.<name>[i]` for a note), with what is wrong.
pub fn check_line(name: &str, line: &[Option<i32>], loop_len: usize) -> Result<(), FightFileError> {
    let field = path("music.lines", name);
    let bars = loop_len.max(1);
    if line.len() < bars {
        return Err(err(
            field,
            format!("at least {bars} notes needed (one a bar), found {}", line.len()),
        ));
    }
    if !line.len().is_multiple_of(bars) {
        return Err(err(
            field,
            format!(
                "{} notes do not fit the {bars}-chord loop (every bar needs the same number of notes)",
                line.len()
            ),
        ));
    }
    for (i, n) in line.iter().enumerate() {
        if let Some(n) = n {
            check_midi(*n, &format!("{field}[{i}]"))?;
        }
    }
    Ok(())
}

/// Whether `line` names an extra line of the fighter `fighter`: its name, a space, and at least one more letter
/// (`HORN THEME` is the HORN's).
pub fn is_extra_line(line: &str, fighter: &str) -> bool {
    line.strip_prefix(fighter)
        .and_then(|rest| rest.strip_prefix(' '))
        .is_some_and(|word| !word.trim().is_empty())
}

impl PictureSeeds {
    fn check(&self, fighters: &[String]) -> Result<(), FightFileError> {
        if !EFFECTS.contains(&self.effects.as_str()) {
            return Err(err(
                "picture.effects",
                format!("must be one of {}, found {:?}", EFFECTS.join(", "), self.effects),
            ));
        }
        if !VENUES.contains(&self.venue.as_str()) {
            return Err(err(
                "picture.venue",
                format!("must be one of {}, found {:?}", VENUES.join(", "), self.venue),
            ));
        }
        if !(NUMBER_SIZE.0..=NUMBER_SIZE.1).contains(&self.number_size) {
            return Err(err(
                "picture.number_size",
                format!(
                    "must be from {} to {}, found {}",
                    NUMBER_SIZE.0, NUMBER_SIZE.1, self.number_size
                ),
            ));
        }
        if !VENUE_MOODS.contains(&self.venue_mood.as_str()) {
            return Err(err(
                "picture.venue_mood",
                format!("must be one of {}, found {:?}", VENUE_MOODS.join(", "), self.venue_mood),
            ));
        }
        for (name, (a, b)) in &self.title_lines {
            let field = path("picture.title_lines", name);
            if !fighters.iter().any(|f| f == name) {
                return Err(err(field, format!("{name} is not one of the fighters")));
            }
            if a.trim().is_empty() || b.trim().is_empty() {
                return Err(err(field, "both lines need a text"));
            }
        }
        if let Some(balls) = &self.title_balls {
            for (i, &[cx, cy, r]) in balls.iter().enumerate() {
                let field = format!("picture.title_balls[{i}]");
                if !(cx.is_finite() && cy.is_finite()) {
                    return Err(err(field, "the centre must be two finite numbers"));
                }
                if !r.is_finite() || r <= 0.0 {
                    return Err(err(field, format!("the radius must be above 0, found {r:?}")));
                }
            }
        }
        if let Some((word, turn)) = &self.middle {
            if word.trim().is_empty() {
                return Err(err("picture.middle", "the word needs a text"));
            }
            if let Middle::Degrees(d) = turn
                && !d.is_finite()
            {
                return Err(err(
                    "picture.middle",
                    format!("the angle must be a finite number, found {d:?}"),
                ));
            }
        }
        if let Some(o) = &self.opening {
            if let Some(pick) = &o.pick
                && !fighters.iter().any(|f| f == pick)
            {
                return Err(err(
                    "picture.request_pick",
                    format!("{pick} is not one of the fighters"),
                ));
            }
            if o.requested_by.iter().any(|h| h.trim().is_empty()) {
                return Err(err("picture.requested_by", "every handle needs a text"));
            }
            if let Some(teams) = &o.teams
                && teams.iter().any(|t| t.trim().is_empty())
            {
                return Err(err("picture.teams", "both teams need a text"));
            }
        }
        Ok(())
    }
}

impl BarSettings {
    fn check(&self) -> Result<(), FightFileError> {
        if !(BALLS.0..=BALLS.1).contains(&self.balls) {
            return Err(balls_outside(self.balls));
        }
        for (field, x) in [("bar_fight.cover", self.cover), ("bar_fight.mix", self.mix)] {
            if !(0.0..=1.0).contains(&x) {
                return Err(err(field, format!("must be from 0 to 1, found {x:?}")));
            }
        }
        Ok(())
    }
}

/// The error for `n` balls a side, a number outside [`BALLS`] (the reader's too, for one no `u8` holds).
fn balls_outside(n: impl fmt::Display) -> FightFileError {
    let (lo, hi) = BALLS;
    err(
        "bar_fight.balls",
        format!("must be from {lo} to {hi} balls a side, found {n}"),
    )
}

fn path(prefix: &str, key: &str) -> String {
    if prefix.is_empty() {
        key.to_string()
    } else {
        format!("{prefix}.{key}")
    }
}

fn check_midi(n: i32, field: &str) -> Result<(), FightFileError> {
    if (0..=127).contains(&n) {
        Ok(())
    } else {
        Err(err(field, format!("{n} is not a MIDI note (0 to 127)")))
    }
}

/// Note `j` of a chord in a solo is a MIDI note (the field is the solo entry's; the message says which note).
fn check_chord_note(n: i32, j: usize, field: &str) -> Result<(), FightFileError> {
    if (0..=127).contains(&n) {
        Ok(())
    } else {
        Err(err(
            field,
            format!("note {} of the chord: {n} is not a MIDI note (0 to 127)", j + 1),
        ))
    }
}

fn above_zero(x: f64, field: &str) -> Result<(), FightFileError> {
    if x.is_nan() || x <= 0.0 {
        return Err(err(field, format!("must be above 0, found {x:?}")));
    }
    if !x.is_finite() {
        return Err(err(field, format!("must be a finite number, found {x:?}")));
    }
    Ok(())
}

fn has_null(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::List(l) => l.iter().any(has_null),
        _ => false,
    }
}
