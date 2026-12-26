//! The matchup history: every distinct fight the app has made (and the episodes made before it existed), kept
//! between runs in `config/history.toml` (`store::history`).
//!
//! One row is one fight: the same fighters on the same sides with the same seed, tempo, theme and handicap is the
//! same fight, so rendering it again moves its date on instead of adding a row. The same seed at another tempo,
//! theme or handicap is another video, so it gets a row (and an uploaded tick) of its own (the owner, Nov 23, 2026).
//! A row made before 1.8.2 knows only the fighters and the seed; a fight with those is taken as that row, as before,
//! and the row then learns the rest. A pairing ignores sides: Flute vs Trombone and Trombone vs Flute are one
//! pairing. The roster chips count uploaded fights only.
//!
//! Since the desk (2026-12-13) a row made by a render also keeps its video's facts ([`VideoFacts`]): the arena, the
//! story, the folder and the request it answered, which the newest render of that fight replaces. Its one uploaded
//! tick is the only tick there is: To post and Episodes both show it.
//!
//! Since Bar Fight a row knows its game ([`FightRecord::game`]; a row that names none is boxing): a Bar Fight is
//! never the same fight as a boxing one, and a rematch is the same pairing in the same game.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use bf_core::fightfile::{BarSettings, FightFile, Game};
use serde::{Deserialize, Serialize};

use crate::model::draft::{DiveDraft, Kind, is_default, match_words};

/// One fight made.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FightRecord {
    /// The row's own number, never reused.
    pub id: u64,
    /// The roster names, left then right ("BASS CLARINET").
    pub fighters: [String; 2],
    /// The seed; missing for an old episode whose seed is not known.
    #[serde(default)]
    pub seed: Option<u64>,
    /// The winner's roster name; missing when not known.
    #[serde(default)]
    pub winner: Option<String>,
    /// When it was made, in seconds since 1970 UTC.
    pub made: u64,
    /// The owner ticked it as uploaded.
    #[serde(default)]
    pub uploaded: bool,
    /// The tempo, theme and handicap it was made with; missing in a row made before 1.8.2.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<FightDetails>,
    /// What its newest video holds; missing in a row made before the desk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<VideoFacts>,
}

/// What one video holds beyond its fight (theme, tempo and handicap stay in [`FightDetails`]).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoFacts {
    /// The game it was made in; left out of a boxing video's facts.
    #[serde(default, skip_serializing_if = "is_default")]
    pub game: Game,
    /// A Bar Fight's page (balls a side, cover, note heads); none for a boxing video and for one made before it was
    /// kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<BarSettings>,
    /// The arena (a `picture.venue` word).
    pub venue: String,
    /// The Main Event's mood; none in the other arenas.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mood: Option<String>,
    /// The video's own folder, once it is done.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folder: Option<PathBuf>,
    /// The winner's shown HP left at the K.O.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub winner_hp: Option<f64>,
    /// The K.O., in seconds of the video.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub t_ko: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead_changes: Option<u32>,
    /// The story tags, in words ("Photo finish").
    #[serde(default)]
    pub tags: Vec<String>,
    /// The request it answers, if it was started from one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request: Option<RequestLink>,
    /// The autopilot run that made it, if one did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run: Option<u64>,
    /// The day it is to be posted (an autopilot run that was Ready to post), kept as "2026-12-16".
    #[serde(
        default,
        with = "crate::model::autopilot::opt_day",
        skip_serializing_if = "Option::is_none"
    )]
    pub post_day: Option<chrono::NaiveDate>,
}

/// The request a video answers: the request list's row, who asked and what they said.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RequestLink {
    /// The request row's fight ("French Horn vs Trombone").
    pub fight: String,
    #[serde(default)]
    pub handles: Vec<String>,
    /// How many people asked.
    #[serde(default)]
    pub people: u32,
    #[serde(default)]
    pub comment: String,
}

/// What else makes a fight with the same fighters and seed another video.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FightDetails {
    /// The fight file's `tempo_bpm`.
    pub tempo_bpm: f64,
    /// The theme's id (the fight file's `music.theme`).
    pub theme: String,
    /// The fight file's handicap, left then right.
    pub handicap: Vec<f64>,
    /// The fight file's game; left out of a boxing fight's details (a fight kept before the game was is boxing).
    #[serde(default, skip_serializing_if = "is_default")]
    pub game: Game,
    /// A Stage Dive's match: its kind and each side's head count (Task 23c). Left out of every other fight's details,
    /// so a history saved before it is saved as it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dive: Option<DiveMatch>,
}

/// A Stage Dive's match as the history keeps it: the kind, each side's head count and the stage. Episodes' Mode column
/// says the first two ("Stage Dive · Teams 3 v 3"), and a rematch keeps them all.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiveMatch {
    #[serde(deserialize_with = "kind_of_word")]
    pub kind: Kind,
    /// Each side's head count, in side order (a Free For All's one each).
    pub heads: Vec<u8>,
    /// The name of the stage it was on; empty in a video of the first Stage Dive.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stage: String,
    /// Everybody's roster name, side after side (2026-12-25): whose win or loss it is. Empty in a row made before the
    /// history kept them, until the fight file beside its video tells them ([`History::learn_sides`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sides: Vec<Vec<String>>,
}

/// A kind of fight as the history has it: the first Stage Dive's squads and pairs were teams too.
fn kind_of_word<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Kind, D::Error> {
    let word = String::deserialize(d)?;
    match word.as_str() {
        "squads" | "pairs" => Ok(Kind::Teams),
        word => Kind::from_word(word).ok_or_else(|| serde::de::Error::custom(format!("no kind of fight is {word:?}"))),
    }
}

impl DiveMatch {
    /// "Teams 3 v 3", "One on one", "Free For All of 4" (`draft::match_words`).
    pub fn words(&self) -> String {
        match_words(self.kind, &self.heads)
    }

    /// Whether this is the match `other`: a row that does not know everybody is the one of the same kind, numbers and
    /// stage.
    fn same(&self, other: &DiveMatch) -> bool {
        let DiveMatch {
            kind,
            heads,
            stage,
            sides,
        } = self;
        (kind, heads, stage) == (&other.kind, &other.heads, &other.stage)
            && (sides.is_empty() || other.sides.is_empty() || *sides == other.sides)
    }
}

impl FightDetails {
    /// Whether these are the details of the same fight as `other` ([`DiveMatch::same`] for a Stage Dive's match).
    fn same(&self, other: &FightDetails) -> bool {
        let FightDetails {
            tempo_bpm,
            theme,
            handicap,
            game,
            dive,
        } = self;
        (tempo_bpm, theme, handicap, game) == (&other.tempo_bpm, &other.theme, &other.handicap, &other.game)
            && match (dive, &other.dive) {
                (Some(a), Some(b)) => a.same(b),
                (a, b) => a == b,
            }
    }

    /// Whether they are a Stage Dive's that do not say who was in it.
    fn lack_sides(&self) -> bool {
        self.dive.as_ref().is_some_and(|dive| dive.sides.is_empty())
    }

    /// The details of fight file `ff`: its tempo, theme, handicap and game, and a Stage Dive's match.
    pub fn of(ff: &FightFile) -> FightDetails {
        FightDetails {
            tempo_bpm: ff.tempo_bpm,
            theme: ff.music.theme.clone(),
            handicap: ff.handicap.clone(),
            game: ff.game,
            dive: (ff.game == Game::StageDive).then(|| DiveMatch {
                kind: Kind::from_word(&ff.dive.kind).unwrap_or(Kind::Teams),
                heads: (ff.dive.sides.iter())
                    .map(|side| u8::try_from(side.len()).unwrap_or(u8::MAX))
                    .collect(),
                stage: DiveDraft::of(&ff.dive).stage.name().to_string(),
                sides: ff.dive.sides.clone(),
            }),
        }
    }
}

/// The roster name of the winner of fight file `ff` whose winning side is `side`: a Stage Dive's side's first
/// fighter (a Free For All's on whatever side it is), else the
/// fighter on that side of `fighters`; `None` for a side the fight does not have.
pub fn winner_name(ff: Option<&FightFile>, fighters: &[String; 2], side: usize) -> Option<String> {
    match ff {
        Some(ff) if ff.game == Game::StageDive => ff.dive.sides.get(side)?.first().cloned(),
        _ => fighters.get(side).cloned(),
    }
}

impl FightRecord {
    /// A Stage Dive's kind of match, when its details know it.
    pub fn kind(&self) -> Option<Kind> {
        self.details.as_ref()?.dive.as_ref().map(|d| d.kind)
    }

    /// The game it was made in: its details' (else its video's), and boxing for a row that knows neither.
    pub fn game(&self) -> Game {
        match (&self.details, &self.video) {
            (Some(details), _) => details.game,
            (None, Some(video)) => video.game,
            (None, None) => Game::Boxing,
        }
    }

    /// A Bar Fight's page: its newest video's, and the game's own start for a video made before it was kept. None for
    /// boxing.
    pub fn page(&self) -> Option<BarSettings> {
        (self.game() == Game::BarFight).then(|| {
            self.video
                .as_ref()
                .and_then(|video| video.page)
                .unwrap_or(BarSettings::DEFAULT)
        })
    }

    /// How many of each fighter it had: a Bar Fight's balls a side, and one in boxing.
    pub fn balls(&self) -> usize {
        self.page().map_or(1, |page| usize::from(page.balls))
    }

    /// Whether `fighter` won it; `None` where it was not in it, or nobody knows who won. In a Stage Dive everybody on the
    /// winner's side has won and everybody else has lost; a row that does not know everybody ([`DiveMatch::sides`])
    /// tells it of its pair and its winner.
    pub fn won(&self, fighter: &str) -> Option<bool> {
        let winner = self.winner.as_deref()?;
        let dive = self.details.as_ref().and_then(|d| d.dive.as_ref());
        let sides = dive.map_or(&[][..], |d| &d.sides);
        if sides.is_empty() {
            let there = winner == fighter || self.fighters.iter().any(|f| f == fighter);
            return there.then_some(winner == fighter);
        }
        let on = |side: &Vec<String>| side.iter().any(|f| f == fighter);
        let won = (sides.iter()).any(|side| side.first().is_some_and(|lead| lead == winner) && on(side));
        sides.iter().any(on).then_some(won)
    }

    /// Whether this row is the fight `fighters` with `seed` and `details` (made again): the same fighters on the
    /// same sides, the same seed, and the same details where both know them; a row or a fight that knows none is
    /// that fight in its game (a Bar Fight is never a boxing row).
    fn is_fight(&self, fighters: &[String; 2], seed: u64, details: Option<&FightDetails>) -> bool {
        self.fighters == *fighters
            && self.seed == Some(seed)
            && match (&self.details, details) {
                (Some(a), Some(b)) => a.same(b),
                (None, Some(b)) => self.game() == b.game,
                (_, None) => true,
            }
    }
}

/// Every fight made, in the order they were first made.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct History {
    #[serde(default)]
    pub fights: Vec<FightRecord>,
    /// The id the next new row gets.
    #[serde(default)]
    pub next_id: u64,
}

impl History {
    /// Notes that the fight `fighters` (left, right) with `seed` was made at `made`, won by `winner`, with no
    /// details known: [`History::record_with`] with none.
    pub fn record(&mut self, fighters: [String; 2], seed: u64, winner: Option<String>, made: u64) -> u64 {
        self.record_with(fighters, seed, None, winner, made)
    }

    /// Notes that the fight `fighters` (left, right) with `seed` and `details` was made at `made`, won by `winner`.
    /// A row of the same fight (the same fighters and seed, and the same details where both know them) has its
    /// date and winner moved on, learns the details it lacked and keeps its uploaded tick; otherwise a new row is
    /// added, not uploaded. Returns the row's id.
    pub fn record_with(
        &mut self,
        fighters: [String; 2],
        seed: u64,
        details: Option<FightDetails>,
        winner: Option<String>,
        made: u64,
    ) -> u64 {
        if let Some(row) = (self.fights.iter_mut()).find(|row| row.is_fight(&fighters, seed, details.as_ref())) {
            row.made = made;
            row.winner = winner;
            if row.details.as_ref().is_none_or(FightDetails::lack_sides) {
                row.details = details.or(row.details.take());
            }
            return row.id;
        }
        // Never reuse an id still in the list, even if a hand-edited file has `next_id` too low.
        let id = self
            .fights
            .iter()
            .map(|row| row.id.saturating_add(1))
            .max()
            .unwrap_or(0)
            .max(self.next_id);
        self.fights.push(FightRecord {
            id,
            fighters,
            seed: Some(seed),
            winner,
            made,
            uploaded: false,
            details,
            video: None,
        });
        self.next_id = id.saturating_add(1);
        id
    }

    /// Ticks or unticks a row. False when there is no row `id`.
    pub fn set_uploaded(&mut self, id: u64, uploaded: bool) -> bool {
        match self.fights.iter_mut().find(|row| row.id == id) {
            Some(row) => {
                row.uploaded = uploaded;
                true
            }
            None => false,
        }
    }

    /// Keeps `facts` as row `id`'s video, in place of any older one. Facts that name no request, no run or no
    /// posting day keep the ones the older facts named: a fight opened from its file names none, and rendering it
    /// again is still the video made for that request, by that run, for that day. False when there is no row `id`.
    pub fn set_video(&mut self, id: u64, mut facts: VideoFacts) -> bool {
        match self.fights.iter_mut().find(|row| row.id == id) {
            Some(row) => {
                if let Some(old) = row.video.take() {
                    facts.request = facts.request.or(old.request);
                    facts.run = facts.run.or(old.run);
                    facts.post_day = facts.post_day.or(old.post_day);
                }
                row.video = Some(facts);
                true
            }
            None => false,
        }
    }

    /// Fills in who was in the Stage Dives made before the history kept it ([`DiveMatch::sides`]), where `told` (what a
    /// row's own fight file says of it) knows. Whether anything changed.
    pub fn learn_sides<'a>(&mut self, told: impl Fn(&FightRecord) -> Option<&'a FightDetails>) -> bool {
        let mut learned = false;
        for row in &mut self.fights {
            let Some(details) = &row.details else { continue };
            if details.lack_sides()
                && let Some(told) = told(row)
                && !told.lack_sides()
                && details.same(told)
            {
                row.details = Some(told.clone());
                learned = true;
            }
        }
        learned
    }

    /// Removes a row. False when there is no row `id`.
    pub fn delete(&mut self, id: u64) -> bool {
        let before = self.fights.len();
        self.fights.retain(|row| row.id != id);
        self.fights.len() != before
    }

    /// The row with `id`.
    pub fn fight(&self, id: u64) -> Option<&FightRecord> {
        self.fights.iter().find(|row| row.id == id)
    }

    /// The rows, newest made first (a tie: the higher id first).
    pub fn newest_first(&self) -> Vec<&FightRecord> {
        let mut rows: Vec<&FightRecord> = self.fights.iter().collect();
        rows.sort_by(|a, b| b.made.cmp(&a.made).then(b.id.cmp(&a.id)));
        rows
    }

    /// For every opponent `fighter` has an uploaded fight with (on either side), how many.
    pub fn uploaded_counts(&self, fighter: &str) -> BTreeMap<String, u32> {
        let mut counts = BTreeMap::new();
        for row in self.fights.iter().filter(|row| row.uploaded) {
            let [left, right] = &row.fighters;
            let opponent = if left == fighter {
                right
            } else if right == fighter {
                left
            } else {
                continue;
            };
            *counts.entry(opponent.clone()).or_insert(0) += 1;
        }
        counts
    }

    /// Whether the fight `fighters` with `seed` and `details` is a rematch: the same pairing (either sides) has a
    /// fight in the same game (`details`' game; boxing when none is known) and, for a Stage Dive, the same kind ticked as uploaded that is not this same
    /// fight (a row of the same fighters, sides and seed, and the same details where both know them, is this fight
    /// made again).
    pub fn is_rematch(&self, fighters: &[String; 2], seed: u64, details: Option<&FightDetails>) -> bool {
        self.is_rematch_with(fighters, seed, details, &|_| false)
    }

    /// [`History::is_rematch`], counting as well the fights not ticked yet that `waiting` says are videos made and
    /// still to post (a batch's earlier fights), as [`History::tally_with`] does.
    pub fn is_rematch_with(
        &self,
        fighters: &[String; 2],
        seed: u64,
        details: Option<&FightDetails>,
        waiting: &dyn Fn(&FightRecord) -> bool,
    ) -> bool {
        fn pair(f: &[String; 2]) -> [&str; 2] {
            let (a, b) = (f[0].as_str(), f[1].as_str());
            if a <= b { [a, b] } else { [b, a] }
        }
        let game = details.map_or(Game::Boxing, |d| d.game);
        let kind = details.and_then(|d| d.dive.as_ref()).map(|d| d.kind);
        self.counted(Some((fighters, seed, details)), waiting)
            .any(|row| pair(&row.fighters) == pair(fighters) && row.game() == game && row.kind() == kind)
    }

    /// How many times the pairing `fighters` (either sides) has met before in `game`: the fights a card counts for the
    /// fight `this` (seed, details), as [`History::is_rematch_with`] does, but a Stage Dive of any kind counts. A
    /// video's folder is named by it (`bf_export::video_name`).
    pub fn met_before(
        &self,
        fighters: &[String; 2],
        game: Game,
        this: Option<(u64, Option<&FightDetails>)>,
        waiting: &dyn Fn(&FightRecord) -> bool,
    ) -> u32 {
        let [a, b] = fighters;
        let met = |row: &FightRecord| {
            let [left, right] = &row.fighters;
            row.game() == game && ((left == a && right == b) || (left == b && right == a))
        };
        let waiting = |row: &FightRecord| met(row) && waiting(row);
        let this = this.map(|(seed, details)| (fighters, seed, details));
        let count = self.counted(this, &waiting).filter(|row| met(row)).count();
        u32::try_from(count).unwrap_or(u32::MAX)
    }

    /// A fighter's wins and losses over the fights ticked as uploaded whose winner is known: the intro card's
    /// record. It is the fighter's, not a game's: its boxing fights, its Bar Fights and its Stage Dives, on whatever
    /// side and spot of them ([`FightRecord::won`]), count together. `this`
    /// (fighters, seed, details) is the fight being made, which does not count when it is already a row (the same rule
    /// as `is_rematch`), so making a video again never changes its own card.
    pub fn tally(&self, fighter: &str, this: Option<(&[String; 2], u64, Option<&FightDetails>)>) -> [u32; 2] {
        self.tally_with(fighter, this, &|_| false)
    }

    /// [`History::tally`], counting as well the fights not ticked yet that `waiting` says are videos made and still
    /// to post: a batch's earlier fights, so a fighter's later videos in the batch carry their results (the owner,
    /// Dec 18, 2026: the records were wrong within a batch until each video was ticked uploaded). Of those, only the
    /// ones made before this fight's own row (when it has one) count, so making a video again never changes its
    /// own card.
    pub fn tally_with(
        &self,
        fighter: &str,
        this: Option<(&[String; 2], u64, Option<&FightDetails>)>,
        waiting: &dyn Fn(&FightRecord) -> bool,
    ) -> [u32; 2] {
        let mut record = [0, 0];
        for row in self.counted(this, waiting) {
            if let Some(won) = row.won(fighter) {
                record[usize::from(!won)] += 1;
            }
        }
        record
    }

    /// The rows a card counts for the fight `this`: the ones ticked as uploaded, and the ones `waiting` says are
    /// still to post that were made before `this` was first made (all of them when it is no row yet); never `this`
    /// itself.
    fn counted<'a>(
        &'a self,
        this: Option<(&'a [String; 2], u64, Option<&'a FightDetails>)>,
        waiting: &'a dyn Fn(&FightRecord) -> bool,
    ) -> impl Iterator<Item = &'a FightRecord> + 'a {
        let same = move |row: &FightRecord| {
            this.is_some_and(|(fighters, seed, details)| row.is_fight(fighters, seed, details))
        };
        // rows are kept in the order they were first made, so "before this" is "earlier in the list"
        let at = self.fights.iter().position(&same).unwrap_or(self.fights.len());
        self.fights
            .iter()
            .enumerate()
            .filter(move |&(i, row)| !same(row) && (row.uploaded || (i < at && waiting(row))))
            .map(|(_, row)| row)
    }

    /// Whether the pairing `fighters` (either sides) has any fight in `game` (a Stage Dive's of `kind`) ticked as
    /// uploaded: the preview card's rematch, before a seed is chosen (a rematch is the same pair in the same game and
    /// kind). `kind` is `None` outside Stage Dive.
    pub fn has_uploaded(&self, fighters: &[String; 2], game: Game, kind: Option<Kind>) -> bool {
        self.fights.iter().any(|row| {
            row.uploaded
                && row.game() == game
                && row.kind() == kind
                && (row.fighters == *fighters || (row.fighters[0] == fighters[1] && row.fighters[1] == fighters[0]))
        })
    }

    /// (fights, distinct pairings ignoring sides, fights not uploaded).
    pub fn summary(&self) -> (usize, usize, usize) {
        let pairings: BTreeSet<[&str; 2]> = self
            .fights
            .iter()
            .map(|row| {
                let (a, b) = (row.fighters[0].as_str(), row.fighters[1].as_str());
                if a <= b { [a, b] } else { [b, a] }
            })
            .collect();
        let not_uploaded = self.fights.iter().filter(|row| !row.uploaded).count();
        (self.fights.len(), pairings.len(), not_uploaded)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(a: &str, b: &str) -> [String; 2] {
        [a.to_string(), b.to_string()]
    }

    /// A video's facts in `venue`; the handle is an invented sample.
    fn facts(venue: &str, mood: Option<&str>) -> VideoFacts {
        VideoFacts {
            game: bf_core::fightfile::Game::Boxing,
            page: None,
            venue: venue.to_string(),
            mood: mood.map(str::to_string),
            folder: Some(std::path::PathBuf::from("Videos").join("Flute vs Tuba 3")),
            winner_hp: Some(4.0),
            t_ko: Some(50.8),
            lead_changes: Some(4),
            tags: vec!["Photo finish".to_string()],
            request: Some(RequestLink {
                fight: "Flute vs Tuba".to_string(),
                handles: vec!["@sample_viewer".to_string()],
                people: 3,
                comment: "sample: tuba all the way".to_string(),
            }),
            run: None,
            post_day: None,
        }
    }

    #[test]
    fn a_videos_run_and_posting_day_round_trip() {
        let mut h = History::default();
        let id = h.record(pair("FLUTE", "TUBA"), 3, None, 1_765_700_000);
        let other = h.record(pair("CORNET", "TRUMPET"), 9, None, 1_765_700_100);
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 17);
        h.set_video(
            id,
            VideoFacts {
                run: Some(2),
                post_day: day,
                ..facts("jazz_club", None)
            },
        );
        h.set_video(other, facts("ice_rink", None));
        let text = toml::to_string(&h).unwrap();
        assert_eq!(text.matches("post_day = \"2026-12-17\"").count(), 1, "{text}");
        assert_eq!(text.matches("run = 2").count(), 1, "{text}");
        let back: History = toml::from_str(&text).unwrap();
        assert_eq!(back, h);
        assert_eq!(
            back.fight(id).and_then(|f| f.video.as_ref()).and_then(|v| v.post_day),
            day
        );
        assert_eq!(
            back.fight(other).and_then(|f| f.video.as_ref()).and_then(|v| v.run),
            None
        );
        assert_eq!(VideoFacts::default().venue, "");
    }

    #[test]
    fn the_same_fight_again_keeps_one_row_and_its_tick() {
        let mut h = History::default();
        let details = || {
            Some(FightDetails {
                game: bf_core::fightfile::Game::Boxing,
                tempo_bpm: 120.0,
                theme: "big_top".to_string(),
                handicap: vec![1.0, 0.42],
                dive: None,
            })
        };
        let id = h.record_with(pair("FLUTE", "TUBA"), 890, details(), Some("FLUTE".to_string()), 100);
        assert!(h.set_video(id, facts("ice_rink", None)));
        assert!(h.set_uploaded(id, true));
        let again = h.record_with(pair("FLUTE", "TUBA"), 890, details(), Some("FLUTE".to_string()), 200);
        assert_eq!(again, id);
        assert!(h.set_video(again, facts("main_event", Some("red_hot"))));
        assert_eq!(h.fights.len(), 1);
        let row = h.fight(id).expect("the row");
        assert!(row.uploaded, "the tick stays");
        assert_eq!(row.made, 200);
        assert_eq!(
            row.video,
            Some(facts("main_event", Some("red_hot"))),
            "the facts follow the newest video"
        );
        assert!(!h.set_video(99, facts("original", None)), "no such row");
    }

    #[test]
    fn the_same_fight_again_keeps_its_run_and_posting_day() {
        let mut h = History::default();
        let id = h.record(pair("FLUTE", "TUBA"), 3, None, 100);
        let day = chrono::NaiveDate::from_ymd_opt(2026, 12, 17);
        let made = VideoFacts {
            run: Some(2),
            post_day: day,
            ..facts("jazz_club", None)
        };
        assert!(h.set_video(id, made));
        // made again from the desk: no run, no day
        assert!(h.set_video(id, facts("ice_rink", None)));
        let v = h.fight(id).and_then(|f| f.video.clone()).unwrap();
        assert_eq!((v.run, v.post_day, v.venue.as_str()), (Some(2), day, "ice_rink"));
        // made again by another run, for another day: the new ones
        let later = chrono::NaiveDate::from_ymd_opt(2026, 12, 20);
        let again = VideoFacts {
            run: Some(5),
            post_day: later,
            ..facts("ice_rink", None)
        };
        assert!(h.set_video(id, again));
        let v = h.fight(id).and_then(|f| f.video.clone()).unwrap();
        assert_eq!((v.run, v.post_day), (Some(5), later));
    }

    #[test]
    fn old_rows_load_without_a_video() {
        let old = "next_id = 1\n\n[[fights]]\nid = 0\nfighters = [\"FLUTE\", \"TUBA\"]\nseed = 890\nmade = 100\nuploaded = true\n";
        let h: History = toml::from_str(old).expect("an old history");
        assert_eq!(h.fights[0].video, None);
        assert!(
            !toml::to_string(&h).expect("written").contains("video"),
            "nothing new is written for it"
        );
        // a row with its video goes out and comes back whole
        let mut h = h;
        assert!(h.set_video(0, facts("main_event", Some("red_hot"))));
        let back: History = toml::from_str(&toml::to_string(&h).expect("written")).expect("read back");
        assert_eq!(back, h);
    }

    #[test]
    fn recording_a_new_fight_adds_a_row() {
        let mut h = History::default();
        let id = h.record(pair("FLUTE", "TROMBONE"), 2210, Some("FLUTE".to_string()), 100);
        assert_eq!(id, 0);
        assert_eq!(h.fights.len(), 1);
        assert!(!h.fights[0].uploaded);
        assert_eq!(h.fights[0].seed, Some(2210));
        assert_eq!(h.next_id, 1);
    }

    #[test]
    fn the_same_fighters_and_seed_update_the_row() {
        let mut h = History::default();
        let id = h.record(pair("FLUTE", "TROMBONE"), 2210, Some("FLUTE".to_string()), 100);
        assert!(h.set_uploaded(id, true));
        let again = h.record(pair("FLUTE", "TROMBONE"), 2210, Some("TROMBONE".to_string()), 200);
        assert_eq!(again, id);
        assert_eq!(h.fights.len(), 1);
        assert_eq!(h.fights[0].made, 200);
        assert_eq!(h.fights[0].winner.as_deref(), Some("TROMBONE"));
        assert!(h.fights[0].uploaded);
    }

    #[test]
    fn a_new_seed_or_swapped_sides_is_a_new_row() {
        let mut h = History::default();
        h.record(pair("FLUTE", "TROMBONE"), 2210, None, 100);
        h.record(pair("FLUTE", "TROMBONE"), 2211, None, 100);
        assert_eq!(h.fights.len(), 2);
        h.record(pair("TROMBONE", "FLUTE"), 2210, None, 100);
        assert_eq!(h.fights.len(), 3);
        assert_eq!(h.next_id, 3);
    }

    fn details(bpm: f64, theme: &str, handicap: [f64; 2]) -> Option<FightDetails> {
        Some(FightDetails {
            game: bf_core::fightfile::Game::Boxing,
            tempo_bpm: bpm,
            theme: theme.to_string(),
            handicap: handicap.to_vec(),
            dive: None,
        })
    }

    /// The owner, Nov 23, 2026: the same seed at another tempo, theme or handicap is another video, with its own
    /// row and tick; a row made before the details were kept is still the same fight, and learns them.
    #[test]
    fn another_tempo_theme_or_handicap_is_a_new_row() {
        let mut h = History::default();
        let first = h.record_with(
            pair("FLUTE", "TROMBONE"),
            1,
            details(120.0, "hot_jazz", [1.0, 1.0]),
            None,
            100,
        );
        h.set_uploaded(first, true);
        let tempo = h.record_with(
            pair("FLUTE", "TROMBONE"),
            1,
            details(132.0, "hot_jazz", [1.0, 1.0]),
            None,
            200,
        );
        let theme = h.record_with(
            pair("FLUTE", "TROMBONE"),
            1,
            details(120.0, "mambo", [1.0, 1.0]),
            None,
            300,
        );
        let handicap = h.record_with(
            pair("FLUTE", "TROMBONE"),
            1,
            details(120.0, "hot_jazz", [1.1, 1.0]),
            None,
            400,
        );
        assert_eq!(h.fights.len(), 4);
        assert!(first != tempo && tempo != theme && theme != handicap);
        assert!(
            h.fights[0].uploaded && !h.fights[1].uploaded,
            "each video has its own tick"
        );
        // the same details again: the same row
        let again = h.record_with(
            pair("FLUTE", "TROMBONE"),
            1,
            details(132.0, "hot_jazz", [1.0, 1.0]),
            None,
            500,
        );
        assert_eq!(again, tempo);
        assert_eq!(h.fights.len(), 4);
        // a row from before 1.8.2 (no details) is the same fight, and learns them
        let mut old = History::default();
        let id = old.record(pair("FLUTE", "TROMBONE"), 7, None, 100);
        old.set_uploaded(id, true);
        let found = old.record_with(
            pair("FLUTE", "TROMBONE"),
            7,
            details(120.0, "hot_jazz", [1.0, 1.0]),
            None,
            200,
        );
        assert_eq!(found, id);
        assert_eq!(old.fights[0].details, details(120.0, "hot_jazz", [1.0, 1.0]));
        assert!(old.fights[0].uploaded);
    }

    #[test]
    fn a_new_row_never_takes_an_id_in_use() {
        let mut h = History::default();
        h.record(pair("FLUTE", "TROMBONE"), 1, None, 100);
        h.record(pair("FLUTE", "TROMBONE"), 2, None, 100);
        h.next_id = 0;
        assert_eq!(h.record(pair("FLUTE", "TROMBONE"), 3, None, 100), 2);
    }

    fn three_rows() -> History {
        let mut h = History::default();
        let a = h.record(pair("FLUTE", "TROMBONE"), 1, None, 100);
        let b = h.record(pair("TROMBONE", "FLUTE"), 2, None, 100);
        h.record(pair("FLUTE", "TUBA"), 3, None, 100);
        h.set_uploaded(a, true);
        h.set_uploaded(b, true);
        h
    }

    #[test]
    fn counts_use_uploaded_fights_only_and_ignore_sides() {
        let h = three_rows();
        let flute: BTreeMap<String, u32> = [("TROMBONE".to_string(), 2)].into();
        let trombone: BTreeMap<String, u32> = [("FLUTE".to_string(), 2)].into();
        assert_eq!(h.uploaded_counts("FLUTE"), flute);
        assert_eq!(h.uploaded_counts("TROMBONE"), trombone);
        assert!(h.uploaded_counts("TUBA").is_empty());
    }

    #[test]
    fn summary_counts_fights_pairings_and_not_uploaded() {
        assert_eq!(three_rows().summary(), (3, 2, 1));
        assert_eq!(History::default().summary(), (0, 0, 0));
    }

    #[test]
    fn newest_first_orders_by_made_then_id() {
        let mut h = History::default();
        h.record(pair("A", "B"), 1, None, 100);
        h.record(pair("A", "B"), 2, None, 300);
        h.record(pair("A", "B"), 3, None, 300);
        let order: Vec<u64> = h.newest_first().iter().map(|row| row.id).collect();
        assert_eq!(order, vec![2, 1, 0]);
    }

    #[test]
    fn delete_and_set_uploaded_report_missing_ids() {
        let mut h = three_rows();
        assert!(!h.set_uploaded(99, true));
        assert!(!h.delete(99));
        assert!(h.delete(0));
        assert_eq!(h.fights.len(), 2);
        assert!(h.fight(0).is_none());
    }

    #[test]
    fn a_tally_counts_uploaded_fights_with_a_winner_and_not_this_fight() {
        let mut h = History::default();
        let a = h.record(pair("FLUTE", "TROMBONE"), 7, Some("FLUTE".to_string()), 100);
        let b = h.record(pair("TROMBONE", "FLUTE"), 8, Some("TROMBONE".to_string()), 100);
        let c = h.record(pair("FLUTE", "TUBA"), 9, Some("FLUTE".to_string()), 100);
        h.record(pair("FLUTE", "HARP"), 10, Some("HARP".to_string()), 100);
        let e = h.record(pair("FLUTE", "CELLO"), 11, None, 100);
        assert_eq!(h.tally("FLUTE", None), [0, 0], "nothing uploaded yet");
        for id in [a, b, c, e] {
            h.set_uploaded(id, true);
        }
        assert_eq!(
            h.tally("FLUTE", None),
            [2, 1],
            "the unticked loss and the unknown winner do not count"
        );
        assert_eq!(h.tally("TROMBONE", None), [1, 1]);
        assert_eq!(h.tally("OBOE", None), [0, 0]);
        let this = pair("FLUTE", "TROMBONE");
        assert_eq!(
            h.tally("FLUTE", Some((&this, 7, None))),
            [1, 1],
            "this same fight is not on its own card"
        );
        assert_eq!(h.tally("FLUTE", Some((&this, 99, None))), [2, 1]);
    }

    /// A batch: the videos made and still to post count on the cards of the fights made after them (the owner,
    /// Dec 18, 2026), never on their own card nor on one made before them.
    #[test]
    fn a_tally_counts_the_videos_still_to_post_made_before_this_fight() {
        let mut h = History::default();
        let old = h.record(pair("FLUTE", "TUBA"), 1, Some("FLUTE".to_string()), 100);
        h.set_uploaded(old, true);
        let first = h.record(pair("FLUTE", "TROMBONE"), 7, Some("TROMBONE".to_string()), 200);
        let second = h.record(pair("FLUTE", "HARP"), 8, Some("FLUTE".to_string()), 300);
        // a video made and deleted again (not to post) never counts
        h.record(pair("FLUTE", "OBOE"), 9, Some("OBOE".to_string()), 250);
        let to_post = |row: &FightRecord| row.id == first || row.id == second;
        assert_eq!(h.tally("FLUTE", None), [1, 0], "uploaded only");
        assert_eq!(
            h.tally_with("FLUTE", None, &to_post),
            [2, 1],
            "a new fight counts the batch"
        );
        let harp = pair("FLUTE", "HARP");
        assert_eq!(
            h.tally_with("FLUTE", Some((&harp, 8, None)), &to_post),
            [1, 1],
            "the second video counts the first, not itself"
        );
        let trombone = pair("FLUTE", "TROMBONE");
        assert_eq!(
            h.tally_with("FLUTE", Some((&trombone, 7, None)), &to_post),
            [1, 0],
            "the first made again does not count the second"
        );
        // REMATCH the same way
        assert!(!h.is_rematch(&pair("TROMBONE", "FLUTE"), 70, None));
        assert!(h.is_rematch_with(&pair("TROMBONE", "FLUTE"), 70, None, &to_post));
        assert!(
            !h.is_rematch_with(&trombone, 7, None, &to_post),
            "not a rematch of itself"
        );
    }

    /// A record is the fighter's, over both games: a batch's earlier videos count whichever game they are, as the
    /// uploaded ones do. REMATCH still needs a video of the same game.
    #[test]
    fn a_batch_of_both_games_is_one_record() {
        let in_game = |game: Game| FightDetails {
            game,
            ..details(120.0, "big_top", [1.0, 1.0]).unwrap()
        };
        let (boxing, bar) = (in_game(Game::Boxing), in_game(Game::BarFight));
        let names = pair("FLUTE", "TROMBONE");
        let mut h = History::default();
        h.record_with(names.clone(), 7, Some(boxing.clone()), Some("FLUTE".to_string()), 100);
        h.record_with(names.clone(), 7, Some(bar.clone()), Some("TROMBONE".to_string()), 200);
        let to_post = |_: &FightRecord| true;
        assert_eq!(h.tally_with("FLUTE", None, &to_post), [1, 1]);
        // the Bar Fight of the boxing fight's seed is another fight: it counts that one, never itself
        assert_eq!(h.tally_with("FLUTE", Some((&names, 7, Some(&bar))), &to_post), [1, 0]);
        assert_eq!(
            h.tally_with("FLUTE", Some((&names, 7, Some(&boxing))), &to_post),
            [0, 0]
        );
        // a boxing video of the pair makes no Bar Fight a rematch; an earlier Bar Fight does
        assert!(!h.is_rematch_with(&names, 7, Some(&bar), &to_post));
        assert!(h.is_rematch_with(&names, 9, Some(&bar), &to_post));
    }

    /// A Stage Dive's details of `kind` between `sides`.
    fn dive(kind: Kind, sides: &[&[&str]]) -> FightDetails {
        let names = |side: &&[&str]| side.iter().map(|n| n.to_string()).collect();
        FightDetails {
            game: Game::StageDive,
            dive: Some(DiveMatch {
                kind,
                heads: sides.iter().map(|s| s.len() as u8).collect(),
                stage: "The pit".to_string(),
                sides: sides.iter().map(names).collect(),
            }),
            ..details(118.0, "jazz", [1.0, 1.0]).expect("details")
        }
    }

    #[test]
    fn everybody_in_a_stage_dive_wins_or_loses() {
        let mut h = History::default();
        let mut made = |pair: [String; 2], seed, details: FightDetails, winner: &str| {
            let id = h.record_with(pair, seed, Some(details), Some(winner.to_string()), seed);
            h.set_uploaded(id, true);
        };
        // the Tuba's team wins: its mate with it; one on both sides has won; a Free For All has one winner
        let teams = dive(Kind::Teams, &[&["FLUTE", "OBOE", "HARP"], &["TUBA", "HORN", "HARP"]]);
        made(pair("FLUTE", "TUBA"), 1, teams, "TUBA");
        let all = dive(Kind::FreeForAll, &[&["FLUTE"], &["TUBA"], &["OBOE"], &["HORN"]]);
        made(pair("FLUTE", "TUBA"), 2, all, "OBOE");
        // three of one instrument are one fighter with one fight
        made(
            pair("FLUTE", "TUBA"),
            3,
            dive(Kind::Teams, &[&["FLUTE"; 3], &["TUBA"; 3]]),
            "FLUTE",
        );
        let tally = |f: &str| h.tally(f, None);
        assert_eq!(["FLUTE", "TUBA"].map(tally), [[1, 2], [1, 2]]);
        assert_eq!(["OBOE", "HORN", "HARP"].map(tally), [[1, 1], [1, 1], [1, 0]]);
        assert_eq!(tally("CELLO"), [0, 0]);
    }

    /// A Stage Dive's row made before the history kept everybody's names loads, is still the same fight, and learns them
    /// from its fight file, or as its video is made again.
    #[test]
    fn a_row_from_before_learns_who_was_in_it() {
        let whole = dive(Kind::Teams, &[&["FLUTE", "OBOE"], &["TUBA", "HORN"]]);
        let mut h = History::default();
        let id = h.record_with(pair("FLUTE", "TUBA"), 1, Some(whole.clone()), Some("TUBA".into()), 1);
        h.set_uploaded(id, true);
        let text = toml::to_string(&h).unwrap();
        let sides = "sides = [[\"FLUTE\", \"OBOE\"], [\"TUBA\", \"HORN\"]]\n";
        assert!(text.contains(sides), "{text}");
        let before: History = toml::from_str(&text.replace(sides, "")).unwrap();
        assert!(!toml::to_string(&before).unwrap().contains("sides"));
        assert_eq!(before.tally("TUBA", None), [1, 0]);
        assert_eq!(["OBOE", "HORN"].map(|f| before.tally(f, None)), [[0, 0]; 2]);
        // another match of the same numbers is not it, and a file that does not know them either teaches nothing
        let mut learned = before.clone();
        let other = dive(Kind::FreeForAll, &[&["FLUTE"], &["TUBA"], &["OBOE"], &["HORN"]]);
        assert!(!learned.learn_sides(|_| Some(&other)));
        let blank = before.fights[0].details.clone().unwrap();
        assert!(!learned.learn_sides(|_| Some(&blank)) && !learned.learn_sides(|_| None));
        assert!(learned.learn_sides(|_| Some(&whole)));
        assert_eq!(learned, h);
        assert!(!learned.learn_sides(|_| Some(&whole)), "once");
        let mut again = before;
        again.record_with(pair("FLUTE", "TUBA"), 1, Some(whole), Some("TUBA".into()), 1);
        assert_eq!(again, h, "one row, which knows them now");
    }

    #[test]
    fn a_rematch_is_another_uploaded_fight_of_the_pairing() {
        let names = |a: &str, b: &str| [a.to_string(), b.to_string()];
        let mut h = History::default();
        let first = h.record(names("FLUTE", "TROMBONE"), 7, None, 1);
        assert!(
            !h.is_rematch(&names("FLUTE", "TROMBONE"), 9, None),
            "nothing uploaded yet"
        );
        h.set_uploaded(first, true);
        assert!(h.is_rematch(&names("FLUTE", "TROMBONE"), 9, None), "another seed");
        assert!(h.is_rematch(&names("TROMBONE", "FLUTE"), 7, None), "the sides swapped");
        assert!(
            !h.is_rematch(&names("FLUTE", "TROMBONE"), 7, None),
            "the same fight again"
        );
        assert!(!h.is_rematch(&names("FLUTE", "TUBA"), 9, None), "another pairing");
    }

    #[test]
    fn rematch_same_game() {
        use bf_core::fightfile::Game;
        let in_game = |game: Game| FightDetails {
            game,
            ..details(120.0, "big_top", [1.0, 1.0]).unwrap()
        };
        let (boxing, bar) = (in_game(Game::Boxing), in_game(Game::BarFight));
        let mut h = History::default();
        let flute = pair("FLUTE", "TROMBONE");
        let swapped = pair("TROMBONE", "FLUTE");
        let id = h.record_with(flute.clone(), 7, Some(boxing.clone()), Some("FLUTE".to_string()), 100);
        h.set_uploaded(id, true);
        // A boxing video of the pair: a boxing fight of it is a rematch, a Bar Fight is not.
        assert!(h.is_rematch(&swapped, 9, Some(&boxing)));
        assert!(!h.is_rematch(&swapped, 9, Some(&bar)));
        assert!(h.has_uploaded(&flute, Game::Boxing, None));
        assert!(!h.has_uploaded(&swapped, Game::BarFight, None));
        // The same seed as a Bar Fight is another fight, with its own row.
        let bar_id = h.record_with(flute.clone(), 7, Some(bar.clone()), Some("TROMBONE".to_string()), 200);
        assert_ne!(bar_id, id);
        assert_eq!(h.fight(bar_id).map(FightRecord::game), Some(Game::BarFight));
        assert!(!h.is_rematch(&flute, 9, Some(&bar)), "not uploaded yet");
        h.set_uploaded(bar_id, true);
        assert!(h.is_rematch(&swapped, 9, Some(&bar)));
        assert!(!h.is_rematch(&flute, 7, Some(&bar)), "the same fight again");
        assert!(h.has_uploaded(&swapped, Game::BarFight, None));
        // A row made before the details were kept is boxing: a Bar Fight is never taken as it.
        let old = h.record(pair("OBOE", "BASSOON"), 5, None, 50);
        h.set_uploaded(old, true);
        assert_eq!(h.fight(old).map(FightRecord::game), Some(Game::Boxing));
        let new = h.record_with(pair("OBOE", "BASSOON"), 5, Some(bar.clone()), None, 300);
        assert_ne!(new, old, "a Bar Fight of the old row's seed is a new row");
        assert!(
            !h.is_rematch(&pair("OBOE", "BASSOON"), 5, Some(&boxing)),
            "the old row is that fight"
        );
        assert!(
            !h.is_rematch(&pair("OBOE", "BASSOON"), 6, Some(&bar)),
            "no uploaded Bar Fight of the pair"
        );
        // A boxing record keeps no game key: the history file reads as before.
        let text = toml::to_string(&h).unwrap();
        assert_eq!(text.matches("game = \"bar_fight\"").count(), 2, "{text}");
        assert!(!text.contains("game = \"boxing\""));
        assert_eq!(toml::from_str::<History>(&text).unwrap(), h);
    }
}
