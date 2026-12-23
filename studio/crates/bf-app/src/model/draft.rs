//! The draft: everything the owner has chosen for the fight being made.

use bf_core::fightfile::{BarSettings, DiveSettings, Game};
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
    /// The game (Bar Fight, 2026-12-17): Boxing in every draft saved before Bar Fight. Saved only when it is not
    /// Boxing, so a boxing draft is saved as it was before.
    #[serde(default, skip_serializing_if = "is_default")]
    pub game: Game,
    /// Bar Fight's balls a side, cover and mix. The draft keeps them whatever its game, so flipping back to Bar Fight
    /// brings them back; a boxing fight file carries the defaults (`convert::build`, ruling R10). Saved only when they
    /// are not the defaults.
    #[serde(default, skip_serializing_if = "is_default")]
    pub bar: BarSettings,
    /// Stage Dive's match: its kind, how many, who fills the places and how the fighters start. The draft keeps them
    /// whatever its game, as it keeps `bar`; only a Stage Dive's fight file carries them (`convert::build`). Saved
    /// only when they are not the defaults, so a draft saved before Stage Dive is saved as it was.
    #[serde(default, skip_serializing_if = "is_default")]
    pub dive: DiveDraft,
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

/// The kinds of a Stage Dive (design 5.1), as the setup sheet names them: one on one (best of three), squads, mixed
/// pairs and a Free For All. Each is the [`bf_core::fightfile::DIVE_KINDS`] word of its name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// One fighter a side, best of three rounds.
    Duel,
    /// One instrument a side, 2 to 4 of it (three by default).
    #[default]
    Squads,
    /// Two different instruments a side: the pair lead and a place each holds their partner.
    Pairs,
    /// 3 to 6 fighters, each for itself: the pair and a place for each of the others.
    FreeForAll,
}

impl Kind {
    /// Every kind, in the setup sheet's order (the autopilot's match chip lists them so).
    pub const ALL: [Kind; 4] = [Kind::Duel, Kind::Squads, Kind::Pairs, Kind::FreeForAll];

    /// The kind's word in a fight file (`stage_dive.kind`).
    pub fn word(self) -> &'static str {
        match self {
            Kind::Duel => "duel",
            Kind::Squads => "squads",
            Kind::Pairs => "pairs",
            Kind::FreeForAll => "free_for_all",
        }
    }

    /// The kind a fight-file word names, if any.
    pub fn from_word(word: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.word() == word)
    }
}

/// One of the extra places of mixed pairs or a Free For All (design 8.3): the fighter in it, if one is set, and
/// whether a lock keeps it when an auto option fills the places.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    /// The fighter's roster name; `None` while the place says Add.
    pub name: Option<String>,
    /// Set by hand and kept when Auto fills the others (XF2).
    pub locked: bool,
}

/// Who fills the extra places (design 8.3): the owner by hand (XF1), or an auto option (XF2, XF3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fill {
    /// Each empty place says Add, and the owner picks.
    #[default]
    Hand,
    /// Auto: fairest, each place the fighter that makes the fight fairest.
    Fairest,
    /// Auto: same family, each requested fighter bringing a partner from its own family.
    SameFamily,
}

/// How the fighters start (design 5.3): a preset formation, the dice's roll, or squares set by hand. The dice and
/// by hand hold their squares, `[column, row]` fighter by fighter, side by side, as a fight file writes them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Start {
    /// Each side in a line down its own half (two sides).
    #[default]
    Line,
    /// Both sides up at the middle, face to face (two sides).
    Wall,
    /// One out front, the rest behind on the wings (two sides).
    Arrow,
    /// Spaced evenly round the stage (a Free For All).
    Ring,
    /// The dice's roll.
    Dice(Vec<[u8; 2]>),
    /// Squares set by hand on the setup sheet's map.
    Hand(Vec<[u8; 2]>),
}

impl Start {
    /// The start's word in a fight file (`stage_dive.start`) and its squares (none for a preset's own).
    pub fn word_and_squares(&self) -> (&'static str, &[[u8; 2]]) {
        match self {
            Start::Line => ("line", &[]),
            Start::Wall => ("wall", &[]),
            Start::Arrow => ("arrow", &[]),
            Start::Ring => ("ring", &[]),
            Start::Dice(squares) => ("dice", squares),
            Start::Hand(squares) => ("hand", squares),
        }
    }

    /// The start a fight file's word and squares name. A preset whose squares were moved (it holds squares of its
    /// own) starts from those squares, as by hand; an unknown word is Line.
    pub fn of(word: &str, squares: &[[u8; 2]]) -> Start {
        match (word, squares.is_empty()) {
            ("dice", _) => Start::Dice(squares.to_vec()),
            ("hand", _) | (_, false) => Start::Hand(squares.to_vec()),
            ("wall", true) => Start::Wall,
            ("arrow", true) => Start::Arrow,
            ("ring", true) => Start::Ring,
            _ => Start::Line,
        }
    }
}

/// A start as the setup sheet's Start buttons name it (design 8.2): a preset or the dice. Squares moved by hand on the
/// sheet's map remember the one they came from (`DiveDraft::moved_from`, ruling 60).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartChoice {
    Line,
    Wall,
    Arrow,
    Ring,
    Dice,
}

impl StartChoice {
    /// The starts two sides choose from (ruling 9): Line, Wall, Arrow and the dice.
    pub const TWO_SIDES: [StartChoice; 4] = [
        StartChoice::Line,
        StartChoice::Wall,
        StartChoice::Arrow,
        StartChoice::Dice,
    ];
    /// The starts a Free For All chooses from (ruling 9): Ring and the dice.
    pub const FREE_FOR_ALL: [StartChoice; 2] = [StartChoice::Ring, StartChoice::Dice];

    /// The start's shown name: "Line", ..., "Dice".
    pub fn name(self) -> &'static str {
        match self {
            StartChoice::Line => "Line",
            StartChoice::Wall => "Wall",
            StartChoice::Arrow => "Arrow",
            StartChoice::Ring => "Ring",
            StartChoice::Dice => "Dice",
        }
    }

    /// The starts `kind` chooses from, in the sheet's order.
    pub fn of_kind(kind: Kind) -> &'static [StartChoice] {
        match kind {
            Kind::FreeForAll => &StartChoice::FREE_FOR_ALL,
            Kind::Duel | Kind::Squads | Kind::Pairs => &StartChoice::TWO_SIDES,
        }
    }

    /// The preset's formation (`None` for the dice).
    fn formation(self) -> Option<bf_stagedive::lineup::Formation> {
        use bf_stagedive::lineup::Formation;
        match self {
            StartChoice::Line => Some(Formation::Line),
            StartChoice::Wall => Some(Formation::Wall),
            StartChoice::Arrow => Some(Formation::Arrow),
            StartChoice::Ring => Some(Formation::Ring),
            StartChoice::Dice => None,
        }
    }
}

/// A Stage Dive's match as the desk sets it up (design 8.2): the draft's `fighters` are the pair, who lead the first
/// two sides.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiveDraft {
    /// The kind of match.
    pub kind: Kind,
    /// Each squad side's head count, left then right (2 to 4).
    pub counts: [u8; 2],
    /// A Free For All's head count, the pair included (3 to 6).
    pub players: u8,
    /// The extra places, in order: mixed pairs' partners (the left fighter's, then the right's), or a Free For
    /// All's third fighter on. Only as many as the kind needs are used; the rest are kept for a change back.
    pub places: Vec<Place>,
    /// Who fills the places.
    pub fill: Fill,
    /// The stage's side in squares (5 to 8); `None` is Auto, the side for the head count.
    pub stage: Option<u8>,
    /// How the fighters start.
    pub start: Start,
    /// The start squares set by hand on the sheet's map came from (ruling 60): the Match row says "Arrow, moved".
    /// `None` for any other start; choosing a start again clears it. Saved only when set, so a draft saved before it
    /// is saved as it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved_from: Option<StartChoice>,
}

impl Default for DiveDraft {
    /// Squads of three a side (a Free For All of four), the places filled by hand, the stage on Auto, from Line.
    fn default() -> DiveDraft {
        DiveDraft {
            kind: Kind::Squads,
            counts: [3, 3],
            players: 4,
            places: Vec::new(),
            fill: Fill::Hand,
            stage: None,
            start: Start::Line,
            moved_from: None,
        }
    }
}

impl DiveDraft {
    /// How many extra places the kind uses: a partner a side in mixed pairs, everyone but the pair in a Free For
    /// All, none otherwise.
    pub fn place_count(&self) -> usize {
        match self.kind {
            Kind::Duel | Kind::Squads => 0,
            Kind::Pairs => 2,
            Kind::FreeForAll => usize::from(self.players).saturating_sub(2),
        }
    }

    /// The fighters in the places the kind uses, in order (`None` for a place that says Add).
    pub fn places_in_use(&self) -> Vec<Option<&str>> {
        (0..self.place_count())
            .map(|i| self.places.get(i).and_then(|p| p.name.as_deref()))
            .collect()
    }

    /// The fight file's settings for this match of `pair`: the sides from the kind, the pair, the places and the
    /// counts, the stage (0 for Auto), the Square shape, and the start's word and squares. A place that says Add is
    /// an empty name, which `convert::build` refuses before the file is checked.
    pub fn settings(&self, pair: &[String; 2]) -> DiveSettings {
        let places: Vec<String> = (self.places_in_use().into_iter())
            .map(|name| name.unwrap_or_default().to_string())
            .collect();
        let place = |i: usize| places[i].clone();
        let [a, b] = pair.clone();
        let sides = match self.kind {
            Kind::Duel => vec![vec![a], vec![b]],
            Kind::Squads => vec![
                vec![a; usize::from(self.counts[0])],
                vec![b; usize::from(self.counts[1])],
            ],
            Kind::Pairs => vec![vec![a, place(0)], vec![b, place(1)]],
            Kind::FreeForAll => [a, b]
                .into_iter()
                .chain(places.iter().cloned())
                .map(|name| vec![name])
                .collect(),
        };
        let (start, squares) = self.start.word_and_squares();
        DiveSettings {
            kind: self.kind.word().to_string(),
            sides,
            stage: self.stage.unwrap_or(0),
            start: start.to_string(),
            squares: squares.to_vec(),
            ..DiveSettings::default()
        }
    }

    /// The pair changes corners (`swap_sides`), and what belongs to a side goes with its fighter: a squad's counts,
    /// mixed pairs' partners (with their locks), and the dice's or the hand's squares, the two sides' blocks swapped
    /// and each square mirrored left to right, so each side keeps its formation on its new corner. A Free For All
    /// is not cornered: its places stay, and the pair's two squares swap as they are, each fighter where it stood.
    /// A preset start needs nothing; squares that are not one a fighter are left as they are.
    pub fn swap_sides(&mut self) {
        // the sides as they stand, before the swap
        let settings = self.settings(&Default::default());
        let side = settings.stage_side();
        let heads = settings.heads();
        let [left, right] = [0, 1].map(|i| settings.sides.get(i).map_or(0, Vec::len));
        self.counts.swap(0, 1);
        if self.kind == Kind::Pairs {
            if self.places.len() < 2 {
                self.places.resize(2, Place::default());
            }
            self.places.swap(0, 1);
        }
        let (Start::Dice(squares) | Start::Hand(squares)) = &mut self.start else {
            return;
        };
        if squares.len() != heads {
            return;
        }
        if self.kind == Kind::FreeForAll {
            squares.swap(0, 1);
            return;
        }
        let mirror = |[column, row]: [u8; 2]| [side.saturating_sub(1).saturating_sub(column), row];
        *squares = (squares[left..left + right].iter())
            .chain(&squares[..left])
            .map(|&sq| mirror(sq))
            .collect();
    }

    /// The draft of a fight file's settings: the kind, a squad's counts, a Free For All's head count, the places
    /// from the sides beyond the pair (as set by hand), the stage and the start. What the kind does not use keeps
    /// its default.
    pub fn of(settings: &DiveSettings) -> DiveDraft {
        let kind = Kind::from_word(&settings.kind).unwrap_or_default();
        let sides = &settings.sides;
        let count = |i: usize| sides.get(i).map_or(0, |s| u8::try_from(s.len()).unwrap_or(u8::MAX));
        let names: Vec<&String> = match kind {
            Kind::Duel | Kind::Squads => Vec::new(),
            Kind::Pairs => sides.iter().take(2).filter_map(|s| s.get(1)).collect(),
            Kind::FreeForAll => sides.iter().skip(2).filter_map(|s| s.first()).collect(),
        };
        let usual = DiveDraft::default();
        DiveDraft {
            kind,
            counts: if kind == Kind::Squads {
                [count(0), count(1)]
            } else {
                usual.counts
            },
            players: if kind == Kind::FreeForAll {
                u8::try_from(sides.len()).unwrap_or(u8::MAX)
            } else {
                usual.players
            },
            places: names
                .into_iter()
                .map(|name| Place {
                    name: Some(name.clone()),
                    locked: false,
                })
                .collect(),
            fill: Fill::Hand,
            stage: (settings.stage != 0).then_some(settings.stage),
            start: Start::of(&settings.start, &settings.squares),
            moved_from: None,
        }
    }

    /// Each side's head count, in side order: a Free For All's sides are one each.
    pub fn side_counts(&self) -> Vec<u8> {
        match self.kind {
            Kind::Duel => vec![1, 1],
            Kind::Squads => self.counts.to_vec(),
            Kind::Pairs => vec![2, 2],
            Kind::FreeForAll => vec![1; usize::from(self.players)],
        }
    }

    /// The stage's side in squares: the one set, else Auto's for the head count (design 5.2).
    pub fn stage_side(&self) -> u8 {
        self.settings(&Default::default()).stage_side()
    }

    /// The side fighter `fighter` (in line-up order) is on, for two sides: 0 or 1. `None` in a Free For All, where
    /// each is for itself, and for a fighter the match does not have.
    pub fn side_of(&self, fighter: usize) -> Option<u8> {
        let counts = self.side_counts();
        let heads: usize = counts.iter().map(|&c| usize::from(c)).sum();
        if self.kind == Kind::FreeForAll || fighter >= heads {
            return None;
        }
        Some(u8::from(fighter >= usize::from(counts[0])))
    }

    /// The start as the sheet's Start buttons show it: the preset or the dice, or for squares moved by hand the
    /// start they came from (`None` for squares set by hand from nothing the sheet knows).
    pub fn choice(&self) -> Option<StartChoice> {
        match &self.start {
            Start::Line => Some(StartChoice::Line),
            Start::Wall => Some(StartChoice::Wall),
            Start::Arrow => Some(StartChoice::Arrow),
            Start::Ring => Some(StartChoice::Ring),
            Start::Dice(_) => Some(StartChoice::Dice),
            Start::Hand(_) => self.moved_from,
        }
    }

    /// The square each fighter starts on, `[column, row]` in line-up order: the dice's or the hand's when there is
    /// one a fighter, else the preset's for the head count and the stage (`bf_stagedive::lineup::formation`; Line for
    /// squares that no longer fit).
    pub fn squares(&self) -> Vec<[u8; 2]> {
        let counts = self.side_counts();
        let heads: usize = counts.iter().map(|&c| usize::from(c)).sum();
        if let Start::Dice(squares) | Start::Hand(squares) = &self.start
            && squares.len() == heads
        {
            return squares.clone();
        }
        let formation = match &self.start {
            Start::Wall => StartChoice::Wall,
            Start::Arrow => StartChoice::Arrow,
            Start::Ring => StartChoice::Ring,
            _ => StartChoice::Line,
        };
        let formation = formation.formation().unwrap_or(bf_stagedive::lineup::Formation::Line);
        bf_stagedive::lineup::formation(self.stage_side(), &counts, formation)
            .into_iter()
            .map(|sq| [sq.c.max(0) as u8, sq.r.max(0) as u8])
            .collect()
    }

    /// Starts from `choice`: the preset, or a roll of the dice drawn from `roll` (each fighter on a random square of
    /// its own half off the edges, mirrored; a Free For All's never next to each other: `bf_stagedive::lineup::dice`).
    /// A start the kind does not have (ruling 9) is the kind's own: Line, or Ring for a Free For All. The start moved
    /// from is forgotten.
    pub fn start_from(&mut self, choice: StartChoice, roll: u64) {
        let choice = if StartChoice::of_kind(self.kind).contains(&choice) {
            choice
        } else {
            StartChoice::of_kind(self.kind)[0]
        };
        self.moved_from = None;
        self.start = match choice {
            StartChoice::Line => Start::Line,
            StartChoice::Wall => Start::Wall,
            StartChoice::Arrow => Start::Arrow,
            StartChoice::Ring => Start::Ring,
            StartChoice::Dice => {
                let mut rng = bf_core::rng::Generator::new(roll);
                let squares = bf_stagedive::lineup::dice(self.stage_side(), &self.side_counts(), &mut rng);
                Start::Dice(
                    squares
                        .into_iter()
                        .map(|sq| [sq.c.max(0) as u8, sq.r.max(0) as u8])
                        .collect(),
                )
            }
        };
    }

    /// Moves fighter `fighter` (in line-up order) to square `to`, when it may go there: on the stage, not where
    /// another fighter stands, and for two sides inside its own side's half (never the middle column of an odd
    /// stage); a Free For All's anywhere. The start becomes by hand and remembers the start it came from (ruling
    /// 60). Whether it moved.
    pub fn move_fighter(&mut self, fighter: usize, to: [u8; 2]) -> bool {
        let mut squares = self.squares();
        let n = self.stage_side();
        if fighter >= squares.len() || to.iter().any(|&x| x >= n) || squares.contains(&to) {
            return false;
        }
        if let Some(side) = self.side_of(fighter) {
            let stage = bf_stagedive::stage::Stage { n };
            let sq = bf_stagedive::stage::Sq::new(to[0] as i8, to[1] as i8);
            if stage.half_of(sq) != Some(side) {
                return false;
            }
        }
        let from = self.choice();
        squares[fighter] = to;
        self.start = Start::Hand(squares);
        self.moved_from = from;
        true
    }

    /// The match in one line, as the Match row sums it up: "Squads 3 v 3 · 7 × 7 · Arrow, moved".
    pub fn summary(&self) -> String {
        let kind = self.match_words();
        let n = self.stage_side();
        let start = match (&self.start, self.moved_from) {
            (Start::Hand(_), Some(from)) => format!("{}, moved", from.name()),
            (Start::Hand(_), None) => "By hand".to_string(),
            _ => self.choice().map_or("Line", StartChoice::name).to_string(),
        };
        format!("{kind} · {n} × {n} · {start}")
    }

    /// The kind and its head count in words, as the Match row and Episodes' Mode column say them (`match_words`).
    pub fn match_words(&self) -> String {
        match_words(self.kind, &self.side_counts())
    }

    /// Puts `places` (one name for each place the kind uses, in order: what an auto fill gave) in the places, each
    /// keeping its lock.
    pub fn put_places(&mut self, places: &[String]) {
        if self.places.len() < places.len() {
            self.places.resize(places.len(), Place::default());
        }
        for (place, name) in self.places.iter_mut().zip(places) {
            place.name = Some(name.clone());
        }
    }

    /// A match the autopilot makes (design 8.6): squads of three a side (a Free For All of four), the extra places
    /// left for `fill` to fill, the stage on Auto, the fighters on the dice rolled from `roll`.
    pub fn rolled(kind: Kind, fill: Fill, roll: u64) -> DiveDraft {
        let mut d = DiveDraft {
            kind,
            fill,
            ..DiveDraft::default()
        };
        d.start_from(StartChoice::Dice, roll);
        d
    }
}

/// A Stage Dive's kind and head count in words, from each side's head count (`heads`): "1 v 1", "Squads 3 v 3",
/// "Pairs 2 v 2", "Free for all of 4".
pub fn match_words(kind: Kind, heads: &[u8]) -> String {
    let head = |i: usize| heads.get(i).copied().unwrap_or(0);
    match kind {
        Kind::Duel => "1 v 1".to_string(),
        Kind::Squads => format!("Squads {} v {}", head(0), head(1)),
        Kind::Pairs => "Pairs 2 v 2".to_string(),
        Kind::FreeForAll => format!("Free for all of {}", heads.len()),
    }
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
pub const VENUE_NAMES: [&str; 13] = [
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
];

/// The Main Event's moods' shown names, in [`bf_core::fightfile::VENUE_MOODS`]' order.
pub const MOOD_NAMES: [&str; 5] = ["Purple", "Red hot", "Ice blue", "Black and gold", "Classic boxing"];

/// An arena's shown name ("Main Event"); the word itself for one this version does not know.
pub fn venue_name(word: &str) -> String {
    bf_core::fightfile::VENUES
        .iter()
        .position(|v| *v == word)
        .map_or_else(|| word.to_string(), |i| VENUE_NAMES[i].to_string())
}

/// A Main Event mood's shown name ("Purple"); the word itself for one this version does not know.
pub fn mood_name(word: &str) -> String {
    bf_core::fightfile::VENUE_MOODS
        .iter()
        .position(|v| *v == word)
        .map_or_else(|| word.to_string(), |i| MOOD_NAMES[i].to_string())
}

/// The Main Event's usual mood.
pub fn new_venue_mood() -> String {
    bf_core::fightfile::VENUE_MOODS[0].to_string()
}

/// The games the recipe's Mode row offers, in its order. A new game is one more entry here, and one more arm in each
/// `match` on [`Game`] (its name, its recipe rows, the bars it is played at, ...).
pub const GAMES: [Game; 3] = [Game::Boxing, Game::BarFight, Game::StageDive];

/// A game's shown name: "Boxing", "Bar Fight", "Stage Dive".
pub fn game_name(game: Game) -> &'static str {
    match game {
        Game::Boxing => "Boxing",
        Game::BarFight => "Bar Fight",
        Game::StageDive => "Stage Dive",
    }
}

/// Whether `value` is its type's default (a field left out when it is saved: a draft's, a boxing record's game).
pub(crate) fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// The tempo of `bars` whole bars of four beats in 61 s, snapped by the engine's own rule (`bf_core::grid::loop_bpm`).
fn bars_bpm(bars: u32) -> f64 {
    bf_core::grid::loop_bpm(bars as f64 * 4.0 * 60.0 / 61.0, 61.0, 4)
}

impl Draft {
    /// Everyone who fights when the draft is played as `game` (roster names, the pair first): in a Stage Dive also who
    /// is in the places its kind uses, where one that says Add is nobody. Whether a game has moves for a draft is asked
    /// of them all.
    pub fn everyone_in(&self, game: Game) -> Vec<String> {
        let mut names = self.fighters.to_vec();
        if game == Game::StageDive {
            names.extend(self.dive.places_in_use().into_iter().flatten().map(str::to_string));
        }
        names
    }

    /// A Stage Dive's kind of match; `None` in the other games (what a rematch keeps beside the pair and the game).
    pub fn dive_kind(&self) -> Option<Kind> {
        (self.game == Game::StageDive).then_some(self.dive.kind)
    }

    /// The tempo in beats per minute: [`Draft::game_bars`] whole bars of four beats in 61 s, snapped by the engine's
    /// own rule (`bf_core::grid::loop_bpm`), so the app and the engine always agree on it.
    pub fn tempo_bpm(&self) -> f64 {
        bars_bpm(self.game_bars())
    }

    /// The bar count the draft's game is played at: `bars`, but never 25 in a Bar Fight or a Stage Dive, whose
    /// two-bar turns put no push or hit of 25 bars in the K.O. window; there 25 is played at 24 or 26 bars
    /// (`bf_core::turns::fit_bars` at the 25-bar tempo), as the game plays a fight file of that tempo.
    pub fn game_bars(&self) -> u32 {
        played_bars(self.game, self.bars)
    }
}

/// The bar count `game` is played at when the desk asks for `bars` ([`Draft::game_bars`]): `bars`, but a Bar Fight's
/// or a Stage Dive's 25 is 26 (both turn games share the two-bar turn grid and its 25-bar rule).
pub fn played_bars(game: Game, bars: u32) -> u32 {
    match game {
        Game::Boxing => bars,
        Game::BarFight | Game::StageDive => bf_core::turns::fit_bars(bars, bars_bpm(bars)),
    }
}

/// The tempo of `bars` bars, by the draft's own rule.
pub fn tempo_of(draft: &Draft, bars: u32) -> f64 {
    game_tempo(draft.game, bars)
}

/// The tempo of `bars` bars in `game` (a Bar Fight's 25 bars are played at 26: [`played_bars`]).
pub fn game_tempo(game: Game, bars: u32) -> f64 {
    bars_bpm(played_bars(game, bars))
}

/// The bar count in `range` whose tempo is nearest `bpm` (the lower one on a tie), among those the draft's game is
/// played at (a Bar Fight or a Stage Dive is never 25 bars: [`Draft::game_bars`]).
pub fn nearest_bars(draft: &Draft, range: (u32, u32), bpm: f64) -> u32 {
    (range.0..=range.1)
        .filter(|&bars| played_bars(draft.game, bars) == bars)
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
            game: Game::Boxing,
            bar: BarSettings::DEFAULT,
            dive: DiveDraft::default(),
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

    /// Ruling 60: the start squares moved by hand came from is saved only when set, so a draft without it is saved as
    /// it was, and it reads back.
    #[test]
    fn the_start_moved_from_is_saved_only_when_set() {
        let mut d = draft(34);
        d.game = Game::StageDive;
        let toml = toml::to_string(&d).expect("a draft");
        assert!(!toml.contains("moved_from"), "{toml}");
        d.dive.start = Start::Hand(vec![[1, 1], [5, 1]]);
        d.dive.kind = Kind::Duel;
        d.dive.moved_from = Some(StartChoice::Arrow);
        let toml = toml::to_string(&d).expect("a draft");
        assert!(toml.contains("moved_from = \"arrow\""), "{toml}");
        assert_eq!(toml::from_str::<Draft>(&toml).expect("read back"), d);
    }

    #[test]
    fn tempo_snaps_to_whole_bars() {
        assert!((draft(34).tempo_bpm() - 133.770_491_803_278_7).abs() < 1e-12);
        assert_eq!(draft(24).tempo_bpm(), 24.0 * 4.0 * 60.0 / 61.0);
    }
}
