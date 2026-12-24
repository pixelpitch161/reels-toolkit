//! The draft: everything the owner has chosen for the fight being made.

use bf_core::fightfile::{BarSettings, DiveSettings, FREE_FOR_ALL, Game, OWN_STAGE, TEAM};
use bf_core::rng::Generator;
pub use bf_dive::lineup::{Kind, Start};
use bf_dive::lineup::{dice, formation};
use bf_dive::stage::{Sq, Stage, StageMap};
use serde::{Deserialize, Serialize};

use super::stages::{self, OwnStage, StageChoice};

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
    /// Stage Dive's match: its kind, who fights, the stage and how the fighters start. The draft keeps them whatever
    /// its game, as it keeps `bar`; only a Stage Dive's fight file carries them (`convert::build`). Saved only when they
    /// are not the defaults, so a draft saved before Stage Dive is saved as it was.
    #[serde(default, deserialize_with = "dive_or_new", skip_serializing_if = "is_default")]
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

/// The start called `word` in a saved draft.
fn start_of_word<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Start, D::Error> {
    let word = String::deserialize(d)?;
    Start::from_word(&word).ok_or_else(|| serde::de::Error::custom(format!("no start is called {word:?}")))
}

/// A saved Stage Dive as it was; one that this version can't read (the first Stage Dive's) as a new one.
fn dive_or_new<'de, D: serde::Deserializer<'de>>(d: D) -> Result<DiveDraft, D::Error> {
    Ok(DiveDraft::deserialize(d).unwrap_or_default())
}

/// A Stage Dive's match: the kind of fight, who fights beside the pair, the stage, where everyone starts, and the two
/// dials the app turns by itself (Pace and Home, `bf_dive::dial`).
///
/// A match numbers its fighters side after side ([`DiveDraft::lineup`]); a "spot" is such a number. The pair
/// ([`Draft::fighters`]) are the first fighters of the first two sides.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DiveDraft {
    pub kind: Kind,
    /// Teams: how many fighters a side has, 2 to 4, the same number on both.
    pub a_side: u8,
    /// Free For All: how many fight, 3 to 6.
    pub players: u8,
    /// Teams: each side's fighters behind its first one. An empty name is one more of the first one, so a team of one
    /// instrument stays one when another is picked for it.
    pub mates: [Vec<String>; 2],
    /// Free For All: the fighters after the pair. An empty name is a spot nobody has yet.
    pub others: Vec<String>,
    pub stage: StageChoice,
    #[serde(deserialize_with = "start_of_word")]
    pub start: Start,
    /// Where everyone starts, by spot, when that comes from the dice or was moved by hand; empty for the others.
    pub squares: Vec<[u8; 2]>,
    /// How hard everybody hits, so that the fight ends on time; 0 while the app has not set it.
    pub pace: f64,
    /// How hard each side hits, so that the stage doesn't decide the fight; empty while the app has not set it.
    pub home: Vec<f64>,
}

impl Default for DiveDraft {
    /// Three a side, each side one instrument, on the plain square.
    fn default() -> DiveDraft {
        DiveDraft {
            kind: Kind::Teams,
            a_side: 3,
            players: 4,
            mates: [Vec::new(), Vec::new()],
            others: Vec::new(),
            stage: StageChoice::Plain,
            start: Start::Line,
            squares: Vec::new(),
            pace: 0.0,
            home: Vec::new(),
        }
    }
}

impl DiveDraft {
    /// How many fighters each side has.
    pub fn counts(&self) -> Vec<usize> {
        let between = |n: u8, (least, most): (usize, usize)| usize::from(n).clamp(least, most);
        match self.kind {
            Kind::Duel => vec![1, 1],
            Kind::Teams => vec![between(self.a_side, TEAM); 2],
            Kind::FreeForAll => vec![1; between(self.players, FREE_FOR_ALL)],
        }
    }

    /// How many fight.
    pub fn heads(&self) -> usize {
        self.counts().iter().sum()
    }

    /// Which side spot `spot` is on.
    pub fn side_of(&self, spot: usize) -> usize {
        match self.kind {
            Kind::Duel | Kind::FreeForAll => spot,
            Kind::Teams => spot / self.counts()[0],
        }
    }

    /// Which of the pair stands on spot `spot`, if one of them does.
    pub fn lead_at(&self, spot: usize) -> Option<usize> {
        match self.kind {
            Kind::Duel | Kind::FreeForAll => (spot < 2).then_some(spot),
            Kind::Teams => {
                let a = self.counts()[0];
                (spot < 2 * a && spot.is_multiple_of(a)).then_some(spot / a)
            }
        }
    }

    /// Each side's fighters (roster names); a Free For All's spot nobody has yet is an empty name.
    pub fn lineup(&self, pair: &[String; 2]) -> Vec<Vec<String>> {
        let counts = self.counts();
        match self.kind {
            Kind::Duel => pair.iter().map(|name| vec![name.clone()]).collect(),
            Kind::Teams => (pair.iter().zip(&self.mates))
                .map(|(lead, mates)| {
                    let mate = |i: usize| mates.get(i).filter(|m| !m.is_empty()).unwrap_or(lead).clone();
                    std::iter::once(lead.clone())
                        .chain((0..counts[0] - 1).map(mate))
                        .collect()
                })
                .collect(),
            Kind::FreeForAll => (pair.iter().cloned())
                .chain((0..counts.len() - 2).map(|i| self.others.get(i).cloned().unwrap_or_default()))
                .map(|name| vec![name])
                .collect(),
        }
    }

    /// Everybody who fights, by spot.
    pub fn everyone(&self, pair: &[String; 2]) -> Vec<String> {
        self.lineup(pair).concat()
    }

    /// Puts `name` on `spot`, whoever is there already going to where `name` was in a Free For All, where nobody is in it
    /// twice. The first fighters of both sides are the pair, which a fight file wants to be two instruments: where that
    /// takes it, another one of a mixed team goes first. `false`, and nothing changes, when both teams would be all one
    /// and the same instrument.
    pub fn put(&mut self, pair: &mut [String; 2], spot: usize, name: &str) -> bool {
        self.sides_with(pair, spot, name)
            .map(|sides| self.take_sides(pair, &sides))
            .is_some()
    }

    /// Everyone's side with `name` on `spot` ([`DiveDraft::put`]).
    fn sides_with(&self, pair: &[String; 2], spot: usize, name: &str) -> Option<Vec<Vec<String>>> {
        let mut sides = self.lineup(pair);
        let (side, i) = (self.side_of(spot), spot - self.first_of(self.side_of(spot)));
        let was = sides.get(side)?.get(i)?.clone();
        if self.kind == Kind::Teams {
            sides[side][i] = name.to_string();
            let lead = sides[side][0].clone();
            if sides[1 - side][0] == lead {
                let other = |s: usize| sides[s].iter().position(|n| *n != lead).map(|i| (s, i));
                let (s, i) = other(side).or_else(|| other(1 - side))?;
                sides[s].swap(0, i);
            }
        } else {
            match sides.iter().position(|s| s[0] == name) {
                // (a spot nobody has yet can't be handed to one of the pair)
                Some(there) if was.is_empty() && there < 2 => return None,
                Some(there) => sides.swap(side, there),
                None => sides[side][0] = name.to_string(),
            }
        }
        Some(sides)
    }

    /// The fighters of `sides` from now on, the first of the first two as the pair.
    fn take_sides(&mut self, pair: &mut [String; 2], sides: &[Vec<String>]) {
        *pair = [sides[0][0].clone(), sides[1][0].clone()];
        match self.kind {
            Kind::Duel => {}
            Kind::Teams => {
                for (mates, side) in self.mates.iter_mut().zip(sides) {
                    let more = mates.split_off((side.len() - 1).min(mates.len()));
                    *mates = mates_of(side, more);
                }
            }
            Kind::FreeForAll => {
                let more = self.others.split_off((sides.len() - 2).min(self.others.len()));
                self.others = sides[2..].concat().into_iter().chain(more).collect();
            }
        }
        self.undial();
    }

    /// The first spot of `side`.
    pub fn first_of(&self, side: usize) -> usize {
        self.counts().iter().take(side).sum()
    }

    /// Another pair fights: its own instruments on both teams, and others beside it in a Free For All.
    pub fn new_pair(&mut self, pair: &[String; 2], pool: &[String], roll: u64) {
        self.mates = [Vec::new(), Vec::new()];
        self.others.clear();
        self.fill_up(pair, pool, roll);
        self.undial();
    }

    /// The whole of `side` one instrument: its first fighter's.
    pub fn all_one(&mut self, side: usize) {
        if let Some(mates) = self.mates.get_mut(side) {
            mates.clear();
        }
        self.undial();
    }

    /// Whether `side` is one instrument.
    pub fn is_one(&self, pair: &[String; 2], side: usize) -> bool {
        let sides = self.lineup(pair);
        sides.get(side).is_some_and(|s| s.iter().all(|name| name == &s[0]))
    }

    /// Gives every spot of a Free For All that nobody has yet a fighter: first the teams' own, then others of `pool`
    /// (roster names) by the dice, nobody twice while there are enough.
    pub fn fill_up(&mut self, pair: &[String; 2], pool: &[String], roll: u64) {
        if self.kind != Kind::FreeForAll {
            return;
        }
        let mut dice = Generator::new(roll);
        let spots = self.counts().len() - 2;
        self.others.resize(spots.max(self.others.len()), String::new());
        for i in 0..spots {
            if !self.others[i].is_empty() {
                continue;
            }
            let there = |name: &String| pair.contains(name) || self.others[..spots].contains(name);
            let mate = self.mates.iter().flatten().find(|m| !m.is_empty() && !there(m));
            let free: Vec<&String> = pool.iter().filter(|name| !there(name)).collect();
            let name = match mate {
                Some(mate) => mate.clone(),
                None if !free.is_empty() => free[dice.choice_index(free.len())].clone(),
                None => pair[i % 2].clone(),
            };
            self.others[i] = name;
        }
    }

    /// The fight file's settings of this match with the pair `pair`.
    pub fn settings(&self, pair: &[String; 2]) -> DiveSettings {
        let own = match &self.stage {
            StageChoice::Own(own) => own.clone(),
            _ => OwnStage::default(),
        };
        let kept = matches!(self.start, Start::Dice | Start::Hand);
        DiveSettings {
            kind: self.kind.word().to_string(),
            sides: self.lineup(pair),
            stage: self.stage.word().to_string(),
            name: own.name,
            map: own.rows,
            start: self.start.word().to_string(),
            squares: if kept { self.squares.clone() } else { Vec::new() },
            pace: self.pace,
            home: self.home.clone(),
        }
    }

    /// The match of a fight file's settings, whose pair is [`DiveSettings::pair`]. What its kind does not use is as in
    /// a new one.
    pub fn of(settings: &DiveSettings) -> DiveDraft {
        let mut d = DiveDraft {
            kind: Kind::from_word(&settings.kind).unwrap_or(Kind::Teams),
            stage: if settings.stage == OWN_STAGE {
                StageChoice::Own(OwnStage {
                    name: settings.name.clone(),
                    rows: settings.map.clone(),
                })
            } else {
                StageChoice::of_key(&settings.stage)
            },
            start: Start::from_word(&settings.start).unwrap_or(Start::Line),
            squares: settings.squares.clone(),
            pace: settings.pace,
            home: settings.home.clone(),
            ..DiveDraft::default()
        };
        let count = |n: usize| u8::try_from(n).unwrap_or(u8::MAX);
        match d.kind {
            Kind::Duel => {}
            Kind::Teams => {
                d.a_side = settings.sides.first().map_or(d.a_side, |s| count(s.len()));
                for (mates, side) in d.mates.iter_mut().zip(&settings.sides) {
                    *mates = mates_of(side, Vec::new());
                }
            }
            Kind::FreeForAll => {
                d.players = count(settings.sides.len());
                d.others = settings.sides.iter().skip(2).flatten().cloned().collect();
            }
        }
        d
    }

    /// The shape of its stage; or why it has none, in words.
    pub fn map(&self) -> Result<StageMap, String> {
        self.stage.map(self.heads())
    }

    /// Where everyone starts, by spot; none when the stage has no room for them.
    pub fn places(&self) -> Option<Vec<[u8; 2]>> {
        if matches!(self.start, Start::Dice | Start::Hand) {
            return (self.squares.len() == self.heads()).then(|| self.squares.clone());
        }
        let stage = Stage::new(self.map().ok()?);
        Some(of_squares(&formation(&stage, &self.counts(), self.start)?))
    }

    /// Everyone starts `start`'s way; the dice are rolled from `roll`. Moved by hand is where they stand now.
    pub fn start_from(&mut self, start: Start, roll: u64) {
        self.squares = match start {
            Start::Dice => {
                let stage = self.map().map(Stage::new);
                let rolled = stage
                    .ok()
                    .and_then(|s| dice(&s, &self.counts(), &mut Generator::new(roll)));
                rolled.map_or_else(Vec::new, |s| of_squares(&s))
            }
            Start::Hand => self.places().unwrap_or_default(),
            _ => Vec::new(),
        };
        self.start = start;
        self.undial();
    }

    /// Moves the fighter of `spot` to the square `to`, whoever stands there to where it was. `false`, and nothing
    /// moves, when there is no floor.
    pub fn move_to(&mut self, spot: usize, to: [u8; 2]) -> bool {
        let (Ok(map), Some(mut squares)) = (self.map(), self.places()) else {
            return false;
        };
        let at = |x: u8| i8::try_from(x).unwrap_or(-1);
        if spot >= squares.len() || squares[spot] == to || !map.on(Sq::new(at(to[0]), at(to[1]))) {
            return false;
        }
        if let Some(there) = squares.iter().position(|&s| s == to) {
            squares[there] = squares[spot];
        }
        squares[spot] = to;
        self.squares = squares;
        self.start = Start::Hand;
        self.undial();
        true
    }

    /// After another kind, number or stage: the start stays when everyone still has a square of floor that way; else
    /// the dice are rolled again from `roll`, and a start by hand or one of another kind gives way to the usual one.
    pub fn settle(&mut self, roll: u64) {
        let kept = |d: &DiveDraft| match (d.start, d.map()) {
            (Start::Hand, Ok(map)) => {
                let at = |x: u8| i8::try_from(x).unwrap_or(-1);
                let on = d.squares.iter().all(|&[c, r]| map.on(Sq::new(at(c), at(r))));
                on && d.squares.len() == d.heads()
            }
            (Start::Dice, _) => false,
            (start, _) => start.fits(d.kind),
        };
        if !kept(self) {
            let start = if self.start == Start::Dice {
                Start::Dice
            } else {
                Start::usual(self.kind)
            };
            self.start_from(start, roll);
        }
        self.undial();
    }

    /// The match has changed: the app has to set its dials again.
    pub fn undial(&mut self) {
        self.pace = 0.0;
        self.home = Vec::new();
    }

    /// The pair changes sides, and each side's team with it.
    pub fn swap_sides(&mut self) {
        self.mates.swap(0, 1);
        self.undial();
    }

    /// The match in one line, as the Match row has it: "Teams 3 v 3 · The big field · likes Euphonium".
    pub fn summary(&self, pair: &[String; 2]) -> String {
        let mut words = vec![self.words(), self.stage.name().to_string()];
        words.extend(self.liked(pair).map(|who| format!("likes {who}")));
        words.join(" · ")
    }

    /// Which of the fighters in this match its stage helps the most, by name; none when it helps none of them more
    /// than others.
    pub fn liked(&self, pair: &[String; 2]) -> Option<String> {
        let everyone = self.everyone(pair);
        let names: Vec<String> = (stages::liked(&self.stage).iter())
            .filter(|key| everyone.iter().any(|name| name == *key))
            .map(|key| crate::wording::display_name(key))
            .collect();
        (!names.is_empty()).then(|| crate::wording::list(&names.iter().map(String::as_str).collect::<Vec<_>>()))
    }

    /// The kind of fight and how many: "One on one", "Teams 3 v 3", "Free For All of 4".
    pub fn words(&self) -> String {
        let heads: Vec<u8> = self
            .counts()
            .iter()
            .map(|&n| u8::try_from(n).unwrap_or(u8::MAX))
            .collect();
        match_words(self.kind, &heads)
    }

    /// Why this match can't be fought, in words that say what to change; `None` when it can.
    pub fn trouble(&self, pair: &[String; 2]) -> Option<String> {
        if self.everyone(pair).iter().any(String::is_empty) {
            return Some(crate::wording::EVERY_SPOT.to_string());
        }
        let map = match self.map() {
            Ok(map) => map,
            Err(why) => return Some(crate::wording::sentence(&why)),
        };
        if map.squares().len() * 2 < self.heads() * 5 {
            return Some(format!("This stage is too small for {}.", self.fight_words()));
        }
        if let Err(why) = map.check(self.heads()) {
            return Some(crate::wording::sentence(&why.0));
        }
        let nowhere = self.places().is_none();
        nowhere.then(|| "This stage has too little room to start on.".to_string())
    }

    /// The fight in the middle of a sentence: "a one on one", "a 4 v 4", "a Free For All of 6".
    pub fn fight_words(&self) -> String {
        match self.kind {
            Kind::Duel => "a one on one".to_string(),
            Kind::Teams => format!("a {0} v {0}", self.counts()[0]),
            Kind::FreeForAll => format!("a Free For All of {}", self.heads()),
        }
    }
}

/// The fighters of `side` behind its first one as [`DiveDraft::mates`] has them, with `more` beyond the team's number: one
/// that is another of the first is an empty name, and there are none at the end.
fn mates_of(side: &[String], more: Vec<String>) -> Vec<String> {
    let mate = |name: &String| if *name == side[0] { String::new() } else { name.clone() };
    let mut mates: Vec<String> = side.iter().skip(1).map(mate).chain(more).collect();
    while mates.last().is_some_and(String::is_empty) {
        mates.pop();
    }
    mates
}

/// Squares as a fight file has them.
fn of_squares(squares: &[Sq]) -> Vec<[u8; 2]> {
    let at = |x: i8| u8::try_from(x).unwrap_or(0);
    squares.iter().map(|s| [at(s.c), at(s.r)]).collect()
}

/// A Stage Dive's kind of fight in words, with how many fighters each side has (`heads`): "One on one",
/// "Teams 3 v 3", "Free For All of 4".
pub fn match_words(kind: Kind, heads: &[u8]) -> String {
    let head = |i: usize| heads.get(i).copied().unwrap_or(0);
    match kind {
        Kind::Duel => "One on one".to_string(),
        Kind::Teams => format!("Teams {} v {}", head(0), head(1)),
        Kind::FreeForAll => format!("Free For All of {}", heads.len()),
    }
}

/// A kind of fight's name, as the desk's buttons have it.
pub fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Duel => "One on one",
        Kind::Teams => "Teams",
        Kind::FreeForAll => "Free For All",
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

/// The games the app makes, in the order its switches show them. A new game is one more entry here, and one more arm in
/// each `match` on [`Game`] (its name, its recipe rows, the bars it is played at, ...).
pub const GAMES: [Game; 3] = [Game::Boxing, Game::BarFight, Game::StageDive];

/// The games the app's switches offer (the recipe's Mode row, an autopilot row, the episodes' chips). A game that is in
/// the code before it is ready is left out here and nowhere else, as Bar Fight was while only Stage Dive was in the
/// build branch (Dec 23, 2026); on Bar Fight's own branch it is offered.
pub const OFFERED: [Game; 3] = [Game::Boxing, Game::BarFight, Game::StageDive];

/// What a switch shows while it stands at `current`: the games offered ([`OFFERED`]), and `current` itself if it is not
/// one of them (a fight file of a game left out, opened on the desk), so the switch never stands at nothing.
pub fn offered(current: Game) -> Vec<Game> {
    let mut games = GAMES.to_vec();
    games.retain(|game| OFFERED.contains(game) || *game == current);
    games
}

/// A game's shown name: "Boxing", "Bar Fight", "Stage Dive".
pub fn game_name(game: Game) -> &'static str {
    match game {
        Game::Boxing => "Boxing",
        Game::BarFight => "Bar Fight",
        Game::StageDive => "Stage Dive",
    }
}

/// What a line about a fight begins with, so that it says its game: "Bar Fight · ", and nothing for Boxing, whose lines
/// stay as they were.
pub fn game_prefix(game: Game) -> String {
    match game {
        Game::Boxing => String::new(),
        other => format!("{} · ", game_name(other)),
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
    /// Everyone who fights when the draft is played as `game` (roster names): in a Stage Dive everybody in the match,
    /// where a spot nobody has yet is nobody. Whether a game has moves for a draft is asked of them all.
    pub fn everyone_in(&self, game: Game) -> Vec<String> {
        if game != Game::StageDive {
            return self.fighters.to_vec();
        }
        let mut names = self.dive.everyone(&self.fighters);
        names.retain(|name| !name.is_empty());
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

    /// The bar count the draft's game is played at: `bars`, but in a Bar Fight a count at which only one side could land
    /// the K.O. moves by a bar where that lets both (`bf_barfight::time::fit_bars` at the count's own tempo), as the game
    /// plays a fight file of that tempo.
    pub fn game_bars(&self) -> u32 {
        played_bars(self.game, self.bars)
    }
}

/// The bar count `game` is played at when the desk asks for `bars` ([`Draft::game_bars`]): `bars`, but a Bar Fight's
/// 30 is 31 (its two-bar turns ask for it; a Stage Dive's turns are one bar long and need nothing of the kind).
pub fn played_bars(game: Game, bars: u32) -> u32 {
    match game {
        Game::Boxing | Game::StageDive => bars,
        Game::BarFight => bf_barfight::time::fit_bars(bars, bars_bpm(bars)),
    }
}

/// The tempo of `bars` bars, by the draft's own rule.
pub fn tempo_of(draft: &Draft, bars: u32) -> f64 {
    game_tempo(draft.game, bars)
}

/// The tempo of `bars` bars in `game` (a Bar Fight's 30 bars are played at 31: [`played_bars`]).
pub fn game_tempo(game: Game, bars: u32) -> f64 {
    bars_bpm(played_bars(game, bars))
}

/// The bar count in `range` whose tempo is nearest `bpm` (the lower one on a tie); in a Bar Fight the count a file of
/// the tempo `bpm` is played at (`bf_barfight::time::fit_bars`), kept in `range`.
pub fn nearest_bars(draft: &Draft, range: (u32, u32), bpm: f64) -> u32 {
    let near = (range.0..=range.1).min_by(|&a, &b| {
        let (da, db) = ((bars_bpm(a) - bpm).abs(), (bars_bpm(b) - bpm).abs());
        da.total_cmp(&db)
    });
    match (near, draft.game) {
        (None, _) => draft.bars,
        (Some(bars), Game::Boxing | Game::StageDive) => bars,
        (Some(bars), Game::BarFight) => bf_barfight::time::fit_bars(bars, bpm).clamp(range.0, range.1),
    }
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

    fn pair(a: &str, b: &str) -> [String; 2] {
        [a.to_string(), b.to_string()]
    }

    fn names(all: &[&str]) -> Vec<String> {
        all.iter().map(|n| (*n).to_string()).collect()
    }

    /// Every kind of fight on every ready stage and one of the user's own, dialled or not, survives a fight file and a
    /// saved draft.
    #[test]
    fn every_match_survives_a_fight_file_and_a_save() {
        let mut leads = pair("FLUTE", "TUBA");
        let own = StageChoice::Own(OwnStage {
            name: "Two rooms".to_string(),
            rows: names(&["#####", "#####", ".=.=.", "#####", "#####"]),
        });
        let mut stages: Vec<StageChoice> = stages::MENU.iter().map(|(key, _)| StageChoice::of_key(key)).collect();
        stages.push(own);
        for stage in stages {
            for kind in Kind::ALL {
                let mut d = DiveDraft {
                    kind,
                    stage: stage.clone(),
                    ..DiveDraft::default()
                };
                match kind {
                    Kind::Duel => {}
                    Kind::Teams => {
                        d.a_side = 2;
                        assert!(d.put(&mut leads, 1, "OBOE"));
                    }
                    Kind::FreeForAll => d.others = names(&["OBOE", "HARP"]),
                }
                d.settle(5);
                for start in Start::ALL.into_iter().filter(|s| s.fits(kind)) {
                    d.start_from(start, 7);
                    d.pace = 1.25;
                    d.home = vec![1.0; d.counts().len()];
                    assert_eq!(d.trouble(&leads), None, "{kind:?} {start:?} on {}", stage.name());
                    let settings = d.settings(&leads);
                    assert_eq!(settings.pair().map(|p| p.map(str::to_string)), Some(leads.clone()));
                    assert_eq!(DiveDraft::of(&settings), d, "{kind:?} {start:?} on {}", stage.name());
                    let mut whole = draft(34);
                    whole.game = Game::StageDive;
                    whole.dive = d.clone();
                    let toml = toml::to_string(&whole).expect("a draft");
                    assert_eq!(toml::from_str::<Draft>(&toml).expect("read back"), whole);
                }
            }
        }
    }

    /// A draft saved with the first Stage Dive's match, which this version can't read, keeps everything else.
    #[test]
    fn an_old_match_reads_as_a_new_one() {
        let mut d = draft(34);
        d.game = Game::StageDive;
        let toml = toml::to_string(&d).expect("a draft");
        assert!(!toml.contains("[dive]"), "a new match is not saved: {toml}");
        let old = format!("{toml}\n[dive]\nkind = \"squads\"\ncounts = [3, 2]\nstart = \"ring\"\n");
        assert_eq!(toml::from_str::<Draft>(&old).expect("the rest"), d);
    }

    #[test]
    fn a_team_follows_its_first_fighter() {
        let mut d = DiveDraft::default();
        let mut leads = pair("FLUTE", "TUBA");
        assert_eq!(d.lineup(&leads), [names(&["FLUTE"; 3]), names(&["TUBA"; 3])]);
        d.put(&mut leads, 2, "HARP");
        d.put(&mut leads, 5, "TUBA");
        assert_eq!(
            d.lineup(&leads),
            [names(&["FLUTE", "FLUTE", "HARP"]), names(&["TUBA"; 3])]
        );
        assert!(!d.is_one(&leads, 0) && d.is_one(&leads, 1));
        // another first fighter: whoever was not picked by hand goes with it
        let leads = pair("OBOE", "CELLO");
        assert_eq!(
            d.lineup(&leads),
            [names(&["OBOE", "OBOE", "HARP"]), names(&["CELLO"; 3])]
        );
        d.all_one(0);
        assert!(d.is_one(&leads, 0));
        assert_eq!([0, 1, 3, 5].map(|s| d.lead_at(s)), [Some(0), None, Some(1), None]);
        assert_eq!([0, 2, 3, 5].map(|s| d.side_of(s)), [0, 0, 1, 1]);
    }

    /// Another kind keeps the fighters: a Free For All takes the teams' own first, and each kind finds its line-up again.
    #[test]
    fn another_kind_keeps_the_fighters() {
        let mut leads = pair("FLUTE", "TUBA");
        let pool = names(&["FLUTE", "TUBA", "OBOE", "HARP", "CELLO", "PIANO", "ORGAN"]);
        let mut d = DiveDraft::default();
        d.put(&mut leads, 1, "HARP");
        d.put(&mut leads, 4, "CELLO");
        let teams = d.lineup(&leads);
        d.kind = Kind::FreeForAll;
        d.players = 6;
        d.fill_up(&leads, &pool, 3);
        d.settle(3);
        let all = d.everyone(&leads);
        assert_eq!(all[..4], names(&["FLUTE", "TUBA", "HARP", "CELLO"]));
        assert_eq!(
            all.iter().collect::<std::collections::BTreeSet<_>>().len(),
            6,
            "nobody twice: {all:?}"
        );
        assert_eq!(d.start, Start::Apart);
        d.kind = Kind::Teams;
        d.settle(3);
        assert_eq!(d.lineup(&leads), teams);
        assert_eq!(d.start, Start::Line);
        d.kind = Kind::FreeForAll;
        assert_eq!(d.everyone(&leads), all);
        d.kind = Kind::Duel;
        assert_eq!(d.everyone(&leads), names(&["FLUTE", "TUBA"]));
    }

    /// Any spot can take any fighter; the two first ones stay two instruments, as a fight file wants them.
    #[test]
    fn a_pick_goes_on_its_spot() {
        let mut leads = pair("FLUTE", "TUBA");
        let mut d = DiveDraft::default();
        // the first one of a team alone: the others stay
        assert!(d.put(&mut leads, 0, "OBOE"));
        assert_eq!(
            d.lineup(&leads),
            [names(&["OBOE", "FLUTE", "FLUTE"]), names(&["TUBA"; 3])]
        );
        // the other team's instrument as the first: one who differs goes before it
        assert!(d.put(&mut leads, 0, "TUBA"));
        assert_eq!(
            d.lineup(&leads),
            [names(&["FLUTE", "TUBA", "FLUTE"]), names(&["TUBA"; 3])]
        );
        d.all_one(0);
        let mut both = pair("FLUTE", "TUBA");
        d.a_side = 2;
        assert!(d.put(&mut both, 1, "TUBA"));
        let before = (both.clone(), d.clone());
        assert!(!d.put(&mut both, 0, "TUBA"), "both teams would be all Tuba");
        assert_eq!((both, d), before);

        // nobody is in a Free For All twice: the two change places, the pair's too
        let mut leads = pair("FLUTE", "TUBA");
        let mut d = DiveDraft {
            kind: Kind::FreeForAll,
            others: names(&["OBOE", "HARP"]),
            ..DiveDraft::default()
        };
        assert!(d.put(&mut leads, 3, "FLUTE"));
        assert_eq!(d.everyone(&leads), names(&["HARP", "TUBA", "OBOE", "FLUTE"]));
        assert_eq!(leads, pair("HARP", "TUBA"));
        assert!(d.put(&mut leads, 2, "CELLO"));
        assert_eq!(d.everyone(&leads), names(&["HARP", "TUBA", "CELLO", "FLUTE"]));
        d.kind = Kind::Duel;
        assert!(d.put(&mut leads, 0, "TUBA"));
        assert_eq!(leads, pair("TUBA", "HARP"));
    }

    #[test]
    fn a_fighter_only_goes_where_there_is_floor() {
        let leads = pair("FLUTE", "TUBA");
        let mut d = DiveDraft {
            kind: Kind::Duel,
            stage: StageChoice::of_key("twin"),
            ..DiveDraft::default()
        };
        let map = d.map().unwrap();
        let start = d.places().unwrap();
        let gap = (0..map.h())
            .flat_map(|r| (0..map.w()).map(move |c| [c, r]))
            .find(|&[c, r]| !map.on(Sq::new(c as i8, r as i8)))
            .expect("the twin islands have a gap");
        for off in [gap, [map.w(), 0], [255, 255]] {
            assert!(!d.move_to(0, off), "{off:?}");
        }
        assert_eq!(
            (d.start, d.places()),
            (Start::Line, Some(start.clone())),
            "nothing moved"
        );
        d.pace = 1.4;
        // onto the other's square: they change places, and the dials are set again
        assert!(d.move_to(0, start[1]));
        assert_eq!(d.places(), Some(vec![start[1], start[0]]));
        assert_eq!((d.start, d.pace), (Start::Hand, 0.0));
        assert_eq!(d.trouble(&leads), None);
        // another stage without that floor: back to the usual start
        d.stage = StageChoice::of_key("field");
        let far = d.map().unwrap();
        assert!(d.move_to(0, [far.w() - 1, far.h() - 1]));
        d.stage = StageChoice::of_key("club");
        d.settle(1);
        assert_eq!(d.start, Start::Line);
    }

    #[test]
    fn the_row_says_the_match_in_one_line() {
        let leads = pair("FLUTE", "EUPHONIUM");
        let mut d = DiveDraft {
            stage: StageChoice::of_key("field"),
            ..DiveDraft::default()
        };
        assert!(
            d.summary(&leads).starts_with("Teams 3 v 3 · The big field"),
            "{}",
            d.summary(&leads)
        );
        let liked = stages::liked(&d.stage)[0];
        let leads = pair(liked, "KAZOO");
        assert!(
            d.summary(&leads)
                .ends_with(&format!("likes {}", crate::wording::display_name(liked))),
            "{}",
            d.summary(&leads)
        );
        d.kind = Kind::Duel;
        d.stage = StageChoice::Plain;
        assert!(
            d.summary(&pair("NOBODY", "NONE"))
                .ends_with("One on one · The plain square")
        );
        d.kind = Kind::FreeForAll;
        assert_eq!(d.words(), "Free For All of 4");
    }

    #[test]
    fn trouble_is_said_in_plain_words() {
        let leads = pair("FLUTE", "TUBA");
        let mut d = DiveDraft {
            a_side: 4,
            stage: StageChoice::of_key("club"),
            ..DiveDraft::default()
        };
        assert_eq!(
            d.trouble(&leads).as_deref(),
            Some("This stage is too small for a 4 v 4.")
        );
        d.a_side = 3;
        assert_eq!(d.trouble(&leads), None);
        d.stage = StageChoice::of_key("volcano");
        assert_eq!(
            d.trouble(&leads).as_deref(),
            Some("There is no stage called \"volcano\".")
        );
        d.stage = StageChoice::Own(OwnStage {
            name: "Apart".to_string(),
            rows: names(&["####", "####", "....", "####", "####"]),
        });
        assert_eq!(
            d.trouble(&leads).as_deref(),
            Some("Not everyone could reach everyone: join the islands with a bridge.")
        );
        d.stage = StageChoice::Plain;
        d.kind = Kind::FreeForAll;
        assert_eq!(d.trouble(&leads).as_deref(), Some("Pick a fighter for every spot."));
    }

    #[test]
    fn tempo_snaps_to_whole_bars() {
        assert!((draft(34).tempo_bpm() - 133.770_491_803_278_7).abs() < 1e-12);
        assert_eq!(draft(24).tempo_bpm(), 24.0 * 4.0 * 60.0 / 61.0);
    }
}
