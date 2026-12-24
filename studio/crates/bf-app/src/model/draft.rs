//! The draft: everything the owner has chosen for the fight being made.

use serde::{Deserialize, Serialize};

/// The caption text for each platform.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CaptionTexts {
    pub instagram: String,
    pub tiktok: String,
    pub shorts: String,
}

/// One fighter's tuning on the Music screen (a `music.tuning` row): its Volume, "How showy", "How busy", "Backing
/// hits" and "Backing hit limit". Only Composed plays it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FighterTuning {
    /// The fighter's roster name.
    pub fighter: String,
    /// How many dB louder (above 0) or quieter (below 0) the fighter stands in the mix than usual, -6 to +6.
    pub level: f64,
    /// Its playing plainer (-1), as the composer wrote it (0) or showier (+1).
    pub showy: i32,
    /// Its tune sparser (-1), as the composer wrote it (0) or busier (+1).
    pub busy: i32,
    /// How many dB louder (above 0) or quieter (below 0) its backing hits are than the backing level, -6 to +6.
    #[serde(default)]
    pub hits: f64,
    /// Its backing hits' note limit: at most one added note in this many sixteenths (8, 4, 2 or 1).
    #[serde(default = "usual_limit")]
    pub limit: u8,
}

fn usual_limit() -> u8 {
    bf_core::fightfile::HIT_LIMIT
}

impl Default for FighterTuning {
    fn default() -> Self {
        FighterTuning {
            fighter: String::new(),
            level: 0.0,
            showy: 0,
            busy: 0,
            hits: 0.0,
            limit: usual_limit(),
        }
    }
}

impl FighterTuning {
    /// Whether this is the usual tuning: nothing a fight file needs to say.
    pub fn is_usual(&self) -> bool {
        self.level == 0.0 && self.showy == 0 && self.busy == 0 && self.hits == 0.0 && self.limit == usual_limit()
    }
}

/// The viewer request a fight answers: the opening credits them, shows their comment, and the K.O. answers their
/// pick. Everything is optional; an empty request shows nothing.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Request {
    /// The handles as typed, separated by commas or spaces ("@bandkid_22, @tbone.tina").
    pub by: String,
    /// Their comment, as typed.
    pub comment: String,
    /// The fighter (0 or 1) they said would win, if they said.
    pub pick: Option<usize>,
    /// How many people asked for this fight, if known.
    pub count: Option<u32>,
    /// The request list's row this fight was started from ("French Horn vs Trombone"), if any.
    #[serde(default)]
    pub fight: Option<String>,
}

impl Request {
    /// The handles, one each, in the order typed.
    pub fn handles(&self) -> Vec<String> {
        self.by
            .split([',', ' ', ';'])
            .map(str::trim)
            .filter(|h| !h.is_empty())
            .map(str::to_string)
            .collect()
    }
}

/// The fight being made: a thin layer of choices over a fight file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Draft {
    /// Roster names, left then right ("FLUTE", "TROMBONE").
    pub fighters: [String; 2],
    /// The theme's own name ("big_top").
    pub theme: String,
    /// The tempo, as the number of bars that fill 61 s.
    pub bars: u32,
    /// Each fighter's damage multiplier, left then right.
    pub handicap: [f64; 2],
    /// The chosen seed, if one is.
    pub seed: Option<u64>,
    /// Which of the theme's chord loops plays.
    pub chord_loop: usize,
    /// Which fighter (0 or 1) plays bass, if either can.
    pub bass: Option<usize>,
    pub music_seed: u64,
    /// The arrangement the owner picked on the Music screen (`classic` or `composed`); `None` plays the fight file's
    /// own.
    #[serde(default)]
    pub arrangement: Option<String>,
    /// The melody style the owner picked on the Music screen (a `music.melody_style` word, such as `runs`); `None`
    /// is Auto: the theme and the music seed choose one (`bf_content::composer::pick_style`). Only Composed plays it.
    #[serde(default)]
    pub melody_style: Option<String>,
    /// The Music screen's "Band" slider: how many dB louder (above 0) or quieter (below 0) the band sits under the
    /// fighters than the usual mix (a `music.band_level`, -6 to +6); `None` is the usual mix. Only Composed plays it.
    #[serde(default)]
    pub band_level: Option<f64>,
    /// The Music screen's "Backing hits" switch: `Some(false)` when the owner (or the fight file) turned them off;
    /// `None` plays them. Only Composed plays them.
    #[serde(default)]
    pub backing_hits: Option<bool>,
    /// The Music screen's tuning of each fighter, for the fighters that have one (the usual tuning is not held).
    #[serde(default)]
    pub tuning: Vec<FighterTuning>,
    /// The fighters (roster names) whose lines and solos are kept as written under Composed, when the owner has
    /// said; `None` keeps the fight file's own list.
    #[serde(default)]
    pub pinned: Option<Vec<String>>,
    pub captions: CaptionTexts,
    /// The owner has typed in a caption, so drafted captions no longer replace it.
    pub captions_edited: bool,
    /// Who asked for this fight (the Match-up screen's "Request" row); empty when nobody did.
    #[serde(default)]
    pub request: Request,
    /// The arena (the Match-up screen's "Arena" row; 2026-12-09): a `picture.venue` word. A new fight starts in the
    /// Main Event; a draft opened from a file keeps the file's (`original` for every fight made before the arenas).
    #[serde(default = "new_venue")]
    pub venue: String,
    /// The Main Event's mood (a `picture.venue_mood` word, `purple` the usual).
    #[serde(default = "new_venue_mood")]
    pub venue_mood: String,
    /// The fight file this draft was opened from, as TOML.
    pub base: Option<String>,
    /// This video's show choices (the desk's Show section); `None` takes Settings' (the defaults).
    #[serde(default)]
    pub show: Option<ShowChoices>,
}

/// What a video shows beyond its fight, chosen per video in the Show section; Settings keeps the defaults. None of
/// them changes the fight, so changing one never starts a balance or a search.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShowChoices {
    /// REMATCH in place of VS on a rematch's card.
    pub rematch_text: bool,
    /// The intro card's switches.
    pub intro: super::IntroCard,
    /// The damage numbers' size, in percent (50 to 150, steps of 5).
    pub number_size: u32,
    pub frame_rate: super::FrameRate,
}

impl ShowChoices {
    /// Settings' choices: what a video shows until its own are chosen.
    pub fn of(settings: &super::Settings) -> ShowChoices {
        ShowChoices {
            rematch_text: settings.rematch_text,
            intro: settings.intro,
            number_size: settings.number_size,
            frame_rate: settings.frame_rate,
        }
    }
}

/// The arena every new fight starts in: the Main Event (design choice AC2, 2026-12-09).
pub fn new_venue() -> String {
    bf_core::fightfile::VENUES[1].to_string()
}

/// The arenas' shown names, in [`bf_core::fightfile::VENUES`]' order.
pub const VENUE_NAMES: [&str; 14] = [
    "Original",
    "Main Event",
    "Concert Hall",
    "Rock Festival",
    "Neon Grid",
    "Jazz Club",
    "Fiesta Plaza",
    "Barn Dance",
    "Friday Night Lights",
    "Colosseum",
    "Warehouse Cage",
    "Cathedral",
    "Ice Rink",
    "Main Event Remaster",
];

/// The order the app shows the arenas in, as places in [`VENUE_NAMES`]: the remaster beside the Main Event it is made of.
pub const VENUES_SHOWN: [usize; 14] = [0, 1, 13, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

/// The moods' shown names, in [`bf_core::fightfile::VENUE_MOODS`]' order.
pub const MOOD_NAMES: [&str; 7] = [
    "Purple",
    "Red hot",
    "Ice blue",
    "Black and gold",
    "Classic boxing",
    "Winter gala",
    "Emerald",
];

/// An arena's shown name ("Main Event"); the word itself for one this version does not know.
pub fn venue_name(word: &str) -> String {
    bf_core::fightfile::VENUES
        .iter()
        .position(|v| *v == word)
        .map_or_else(|| word.to_string(), |i| VENUE_NAMES[i].to_string())
}

/// A mood's shown name ("Purple"); the word itself for one this version does not know.
pub fn mood_name(word: &str) -> String {
    bf_core::fightfile::VENUE_MOODS
        .iter()
        .position(|v| *v == word)
        .map_or_else(|| word.to_string(), |i| MOOD_NAMES[i].to_string())
}

/// The mood the arena `venue` is drawn in when `mood` is asked for: its usual one for a mood of another arena, none
/// when it has no moods.
pub fn mood_in(venue: &str, mood: &str) -> Option<String> {
    let own = bf_core::fightfile::venue_moods(venue);
    let usual = own.first()?;
    Some(own.iter().find(|m| **m == mood).unwrap_or(usual).to_string())
}

/// The Main Event's usual mood.
pub fn new_venue_mood() -> String {
    bf_core::fightfile::VENUE_MOODS[0].to_string()
}

impl Draft {
    /// The tempo in beats per minute: `bars` whole bars of four beats in 61 s, snapped by the engine's own rule
    /// (`bf_core::grid::loop_bpm`), so the app and the engine always agree on it.
    pub fn tempo_bpm(&self) -> f64 {
        bf_core::grid::loop_bpm(self.bars as f64 * 4.0 * 60.0 / 61.0, 61.0, 4)
    }
}

/// The tempo of `bars` bars, by the draft's own rule.
pub fn tempo_of(draft: &Draft, bars: u32) -> f64 {
    Draft { bars, ..draft.clone() }.tempo_bpm()
}

/// The bar count in `range` whose tempo is nearest `bpm` (the lower one on a tie).
pub fn nearest_bars(draft: &Draft, range: (u32, u32), bpm: f64) -> u32 {
    (range.0..=range.1)
        .min_by(|&a, &b| {
            let (da, db) = ((tempo_of(draft, a) - bpm).abs(), (tempo_of(draft, b) - bpm).abs());
            da.total_cmp(&db)
        })
        .unwrap_or(draft.bars)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draft(bars: u32) -> Draft {
        Draft {
            fighters: ["FLUTE".to_string(), "TROMBONE".to_string()],
            theme: "big_top".to_string(),
            bars,
            handicap: [1.0, 1.0],
            seed: None,
            chord_loop: 0,
            bass: Some(1),
            music_seed: 1,
            captions: CaptionTexts {
                instagram: String::new(),
                tiktok: String::new(),
                shorts: String::new(),
            },
            captions_edited: false,
            request: Default::default(),
            arrangement: None,
            melody_style: None,
            band_level: None,
            backing_hits: None,
            tuning: Vec::new(),
            pinned: None,
            venue: new_venue(),
            venue_mood: new_venue_mood(),
            base: None,
            show: None,
        }
    }

    #[test]
    fn a_typed_tempo_picks_the_nearest_bar_count() {
        let draft = draft(34);
        assert_eq!(nearest_bars(&draft, (24, 42), 125.0), 32);
        assert_eq!(nearest_bars(&draft, (24, 42), draft.tempo_bpm()), 34);
        assert_eq!(nearest_bars(&draft, (24, 42), 300.0), 42);
        assert_eq!(nearest_bars(&draft, (24, 42), 1.0), 24);
        assert_eq!(nearest_bars(&draft, (34, 34), 1.0), 34);
    }

    #[test]
    fn tempo_snaps_to_whole_bars() {
        assert!((draft(34).tempo_bpm() - 133.770_491_803_278_7).abs() < 1e-12);
        assert_eq!(draft(24).tempo_bpm(), 24.0 * 4.0 * 60.0 / 61.0);
    }
}
