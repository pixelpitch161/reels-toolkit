//! The fight request list (UF1): `requests.json` as the spreadsheet update writes it to the request branch on
//! GitHub, read into rows the desk can start; and whether each request has been made, or made and posted, as the
//! history says.
//!
//! The file (format 1; fields the app does not know are ignored):
//!
//! ```json
//! { "format": 1, "updated": "2026-12-13T03:00:00Z",
//!   "requests": [ { "fight": "Flute vs Tuba", "kind": "Rematch", "people": 3,
//!                   "asks": [ { "platform": "YT", "handle": "@sample_one", "said": "...", "pick": "Tuba" } ],
//!                   "last_asked": "2026-11-08", "example": "...", "notes": "" } ] }
//! ```
//!
//! It is read leniently: a row that cannot be read (no `fight`, a count in words) is left out and counted, any
//! `kind` the app does not know reads as New, and the rows keep the file's order (the sheet's: most asked first).
//! Only text that is not that JSON at all is refused, in a sentence.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use bf_core::fightfile::Game;
use serde::Deserialize;

use crate::model::history::{FightRecord, History};
use crate::model::roster::Roster;
use crate::model::stages::spoken;

/// What kind of request a row is: the sheet's Kind column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RequestKind {
    /// A pair not made yet.
    New,
    /// A pair made before, asked for again.
    Rematch,
    /// A fighter the app does not have yet.
    NotInApp,
    /// Not a one-on-one fight (a boss fight, a tournament).
    OtherIdea,
}

impl RequestKind {
    /// The sheet's word for it; any other word reads as New.
    pub fn from_sheet(word: &str) -> RequestKind {
        match squeeze(word).as_str() {
            "rematch" => RequestKind::Rematch,
            "not in app yet" | "not in the app yet" => RequestKind::NotInApp,
            "other idea" | "other ideas" => RequestKind::OtherIdea,
            _ => RequestKind::New,
        }
    }
}

/// The two fighters a request names, as the roster knows them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pair {
    /// Their roster names, in the order the request names them.
    Fighters([String; 2]),
    /// The first name the roster lacks, as the request writes it (the whole fight when it does not name two).
    Missing(String),
}

/// What a request's fight asks for (`split_match`): the names as it writes them, and what it says of a Stage Dive.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Asked {
    /// Each side's names, in its order. "Flute and Tuba", with nothing between the sides, is one side of two.
    pub sides: Vec<Vec<String>>,
    /// How many fighters a side it wants ("3 v 3", "3 tubas vs 3 flutes").
    pub a_side: Option<u8>,
    /// It says "free for all".
    pub free_for_all: bool,
    /// The ready stage it names ("on the twin islands"), by key.
    pub stage: Option<&'static str>,
}

impl Asked {
    /// Every name, in the order the fight writes them.
    pub fn names(&self) -> Vec<&str> {
        self.sides.iter().flatten().map(String::as_str).collect()
    }

    /// Its two sides when it is two teams, or two fighters with a number a side.
    fn teams(&self) -> Option<[&[String]; 2]> {
        match self.sides.as_slice() {
            [a, b] if a.len() == b.len() && !self.free_for_all && (a.len() > 1 || self.a_side.is_some()) => {
                Some([a, b])
            }
            [both] if both.len() == 2 && !self.free_for_all && self.a_side.is_some() => Some([&both[..1], &both[1..]]),
            _ => None,
        }
    }

    /// The pair key: for two teams the first of each, else the first two names. Two teams that begin with the same
    /// instrument begin with another of theirs, as a fight file wants two different ones.
    pub fn pair(&self) -> [&str; 2] {
        let names = self.names();
        match self.teams() {
            Some([a, b]) => {
                let other = |side: &[String], than: &str| side.iter().position(|n| squeeze(n) != squeeze(than));
                match (other(b, &a[0]), other(a, &b[0])) {
                    (Some(i), _) => [&a[0], &b[i]],
                    (None, Some(i)) => [&a[i], &b[0]],
                    (None, None) => [&a[0], &b[0]],
                }
            }
            None => [names[0], names[1]],
        }
    }

    /// Each name with the corner a pick of it means: a team's names their side, many fighters' only the pair's.
    fn corners(&self) -> Vec<(&str, usize)> {
        match self.teams() {
            Some([left, right]) => (left.iter().map(|n| (n.as_str(), 0)))
                .chain(right.iter().map(|n| (n.as_str(), 1)))
                .collect(),
            None => {
                let [a, b] = self.pair();
                vec![(a, 0), (b, 1)]
            }
        }
    }

    /// What it asks for beyond its pair, each name as `known` has it.
    fn extra(&self, known: impl Fn(&str) -> String) -> Extra {
        let [left, right] = self.pair();
        let fight = match self.teams() {
            Some([a, _]) if a.len() == 1 && self.a_side == Some(1) => AskedKind::Duel,
            Some([a, b]) => {
                // everybody but the first one, once each
                let mates = |side: &[String], first: &str| -> Vec<String> {
                    let at = side.iter().position(|n| n == first);
                    let rest = side.iter().enumerate().filter(|(i, _)| Some(*i) != at);
                    rest.map(|(_, n)| known(n)).collect()
                };
                let named = u8::try_from(a.len()).unwrap_or(u8::MAX);
                AskedKind::Teams {
                    a_side: named.max(self.a_side.unwrap_or(0)),
                    mates: [mates(a, left), mates(b, right)],
                }
            }
            None if self.free_for_all || self.names().len() > 2 => {
                AskedKind::FreeForAll(self.names()[2..].iter().map(|n| known(n)).collect())
            }
            None => AskedKind::Any,
        };
        Extra {
            fight,
            stage: self.stage,
        }
    }
}

/// The Stage Dive a request asks for beyond its pair; nothing for a plain pair. Its names are roster names, or a name as
/// the request writes it when the roster lacks it (the row is then Missing it).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Extra {
    pub fight: AskedKind,
    /// The ready stage it names, by key.
    pub stage: Option<&'static str>,
}

/// The kind of fight a request asks for.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum AskedKind {
    /// It says nothing about it: two fighters.
    #[default]
    Any,
    /// "1 v 1".
    Duel,
    /// Two teams of `a_side`: each side's fighters behind its first one, as far as it names them.
    Teams { a_side: u8, mates: [Vec<String>; 2] },
    /// Everyone for themselves: the third on. None when it names only two and says "free for all".
    FreeForAll(Vec<String>),
}

impl Extra {
    /// It asks for no Stage Dive: a plain pair.
    pub fn is_none(&self) -> bool {
        *self == Extra::default()
    }

    /// Everybody it names beyond the pair, in the fight's order.
    pub fn names(&self) -> Vec<String> {
        match &self.fight {
            AskedKind::Any | AskedKind::Duel => Vec::new(),
            AskedKind::Teams { mates, .. } => mates.concat(),
            AskedKind::FreeForAll(others) => others.clone(),
        }
    }
}

/// One person's ask.
#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
    /// "YT", "IG" or "TT".
    pub platform: String,
    pub handle: String,
    /// Their whole comment.
    pub said: String,
    /// The side (0 left, 1 right) they said would win, when they said and it is one of the two.
    pub pick: Option<usize>,
}

/// One row of the request list.
#[derive(Clone, Debug, PartialEq)]
pub struct RequestRow {
    /// As the sheet writes it: "French Horn vs Trombone".
    pub fight: String,
    pub kind: RequestKind,
    /// The pair: the queue's and the history's key (for two teams their leads, for many fighters the first two).
    pub pair: Pair,
    /// The Stage Dive it asks for beyond its pair, if it does.
    pub extra: Extra,
    /// How many people asked.
    pub people: u32,
    pub asks: Vec<Ask>,
    /// The date of the newest ask, as the sheet writes it ("2026-12-08").
    pub last_asked: String,
    /// The sheet's example comment.
    pub example: String,
    pub notes: String,
}

impl RequestRow {
    /// The game the people ask for, the one their request starts in: Stage Dive for one that only it can make (teams, a
    /// Free For All, a stage); else a Bar Fight, then a Stage Dive, where any ask, the example comment or the notes name it;
    /// else Boxing (nobody asks for that by name).
    pub fn asked_game(&self) -> Game {
        if !self.extra.is_none() {
            return Game::StageDive;
        }
        let texts = || {
            [&self.example, &self.notes]
                .into_iter()
                .chain(self.asks.iter().map(|a| &a.said))
        };
        if texts().any(|text| names_game(text, "bar", "fight")) {
            Game::BarFight
        } else if texts().any(|text| names_game(text, "stage", "dive")) {
            Game::StageDive
        } else {
            Game::Boxing
        }
    }
}

/// Whether `text` names the game of the two words `first` and `second`: side by side or written as one, in any case,
/// however they are joined ("Bar Fight!", "bar-fight", "#barfight").
fn names_game(text: &str, first: &str, second: &str) -> bool {
    let text = text.to_lowercase();
    let words: Vec<&str> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let as_one = |w: &&str| w.strip_prefix(first).is_some_and(|rest| rest.starts_with(second));
    words.iter().any(as_one) || words.windows(2).any(|w| w[0] == first && w[1].starts_with(second))
}

/// Whether a request has been answered (`state_of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestState {
    Open,
    /// A video was made for it (the history row `fight_id`) and not ticked as uploaded.
    Made {
        fight_id: u64,
    },
    /// A video made for it was ticked as uploaded.
    Done {
        fight_id: u64,
    },
}

/// Why text that came as the request list is refused.
pub const NOT_THE_LIST: &str = "The request file is not a request list this version can read.";

#[derive(Deserialize)]
struct FileIn {
    requests: Vec<serde_json::Value>,
}

// Every field may be missing or null (a spreadsheet's empty cell): both read as the field's default.
#[derive(Deserialize, Default)]
#[serde(default)]
struct RowIn {
    fight: Option<String>,
    #[serde(deserialize_with = "or_default")]
    kind: String,
    people: Option<u32>,
    #[serde(deserialize_with = "or_default")]
    asks: Vec<AskIn>,
    #[serde(deserialize_with = "or_default")]
    last_asked: String,
    #[serde(deserialize_with = "or_default")]
    example: String,
    #[serde(deserialize_with = "or_default")]
    notes: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct AskIn {
    #[serde(deserialize_with = "or_default")]
    platform: String,
    #[serde(deserialize_with = "or_default")]
    handle: String,
    #[serde(deserialize_with = "or_default")]
    said: String,
    pick: Option<String>,
}

/// A field's value, or its default when it is null.
fn or_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

/// Whether `json` is the request list at all, with no roster: `parse_requests`' one refusal.
pub fn check_list(json: &str) -> Result<(), String> {
    serde_json::from_str::<FileIn>(json)
        .map(|_| ())
        .map_err(|_| NOT_THE_LIST.to_string())
}

/// The rows of `json` as `roster` knows their fighters, and how many rows were left out; `Err` (a sentence) only
/// when the text is not the list at all.
pub fn parse_requests(json: &str, roster: &Roster) -> Result<(Vec<RequestRow>, usize), String> {
    let file: FileIn = serde_json::from_str(json).map_err(|_| NOT_THE_LIST.to_string())?;
    let mut rows = Vec::new();
    let mut skipped = 0;
    for value in file.requests {
        let row = serde_json::from_value::<RowIn>(value)
            .ok()
            .and_then(|r| row_from(r, roster));
        match row {
            Some(row) => rows.push(row),
            None => skipped += 1,
        }
    }
    Ok((rows, skipped))
}

/// A row as read, with its fighters found in `roster`; `None` for a row with no fight.
fn row_from(r: RowIn, roster: &Roster) -> Option<RequestRow> {
    let fight = r.fight.map(|f| f.trim().to_string()).filter(|f| !f.is_empty())?;
    let asked = split_match(&fight);
    // a fighter the sheet writes by its roster name is listed by its shown name ("Drums vs Voice" is "Drums vs Mic")
    let fight = as_shown(&fight);
    let known = |name: &str| roster_name(name, roster).unwrap_or_else(|| name.to_string());
    let (pair, extra) = match &asked {
        None => (Pair::Missing(fight.clone()), Extra::default()),
        Some(asked) => {
            let missing = asked.names().into_iter().find(|n| roster_name(n, roster).is_none());
            let pair = match missing {
                Some(name) => Pair::Missing(name.to_string()),
                None => Pair::Fighters(asked.pair().map(known)),
            };
            (pair, asked.extra(known))
        }
    };
    let side_of = |pick: &str| -> Option<usize> {
        // (a name that is no fighter's is none, and two of those are not the same one)
        let fighter = roster_name(pick, roster);
        let named =
            |half: &str| squeeze(half) == squeeze(pick) || (fighter.is_some() && fighter == roster_name(half, roster));
        let corners = asked.as_ref()?.corners();
        corners.into_iter().find(|(name, _)| named(name)).map(|(_, side)| side)
    };
    let asks: Vec<Ask> = r
        .asks
        .into_iter()
        .map(|a| Ask {
            pick: a.pick.as_deref().and_then(side_of),
            platform: a.platform.trim().to_string(),
            handle: a.handle.trim().to_string(),
            said: a.said,
        })
        .collect();
    Some(RequestRow {
        people: r.people.unwrap_or(asks.len() as u32),
        kind: RequestKind::from_sheet(&r.kind),
        fight,
        pair,
        extra,
        asks,
        last_asked: r.last_asked.trim().to_string(),
        example: r.example,
        notes: r.notes,
    })
}

/// The two names of a fight: split at "vs", "vs.", "v" or "v." standing between spaces, in any case.
pub fn split_fight(fight: &str) -> Option<(String, String)> {
    let words: Vec<&str> = fight.split_whitespace().collect();
    let at = words.iter().position(|w| is_versus(&w.to_lowercase()))?;
    if at == 0 || at + 1 >= words.len() {
        return None;
    }
    Some((words[..at].join(" "), words[at + 1..].join(" ")))
}

/// `text` with a space on each side of every ",", "&", "+", ":" and bracket, so each is a word of its own.
fn spaced(text: &str) -> String {
    text.chars()
        .flat_map(|c| match c {
            ',' | '&' | '+' | ':' | '(' | ')' => vec![' ', c, ' '],
            _ => vec![c],
        })
        .collect()
}

/// What stands between two sides, in lower case.
fn is_versus(word: &str) -> bool {
    matches!(word, "vs" | "vs." | "v" | "v.")
}

/// What people write for a Free For All, word by word.
const EVERYONE_ALONE: [&[&str]; 5] = [
    &["free", "for", "all"],
    &["free-for-all"],
    &["ffa"],
    &["battle", "royale"],
    &["battle", "royal"],
];

/// "3v3" and "3vs3": how many a side.
fn both_counts(word: &str) -> Option<u8> {
    let at = word.find(|c: char| !c.is_ascii_digit())?;
    let (a, rest) = word.split_at(at);
    let b = ["vs", "v", "x"].into_iter().find_map(|mid| rest.strip_prefix(mid))?;
    (a == b).then(|| a.parse().ok()).flatten().filter(|n| *n > 0)
}

/// Takes "3 v 3", "3v3", "3 vs 3" and "3 on 3" out of `words`.
fn take_counts(words: &mut Vec<&str>) -> Option<u8> {
    let low: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    if let Some((i, n)) = low.iter().enumerate().find_map(|(i, w)| Some((i, both_counts(w)?))) {
        words.remove(i);
        return Some(n);
    }
    let three = |w: &[String]| {
        let n: u8 = w[0].parse().ok().filter(|n| *n > 0)?;
        ((is_versus(&w[1]) || matches!(w[1].as_str(), "on" | "x")) && w[0] == w[2]).then_some(n)
    };
    let (i, n) = low.windows(3).enumerate().find_map(|(i, w)| Some((i, three(w)?)))?;
    words.drain(i..i + 3);
    Some(n)
}

/// Takes "free for all" out of `words`, with the "with" or "between" after it.
fn take_free_for_all(words: &mut Vec<&str>) -> bool {
    let low: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    let found = EVERYONE_ALONE.iter().find_map(|phrase| {
        let at = low
            .windows(phrase.len())
            .position(|w| w.iter().zip(*phrase).all(|(w, p)| w == p))?;
        Some((at, at + phrase.len()))
    });
    let Some((from, mut to)) = found else {
        return false;
    };
    to += usize::from(
        low.get(to)
            .is_some_and(|w| matches!(w.as_str(), "with" | "between" | "of")),
    );
    words.drain(from..to);
    true
}

/// Takes "on the twin islands" out of `words`, when that is a ready stage's name ([`spoken`]).
fn take_stage(words: &mut Vec<&str>) -> Option<&'static str> {
    let place = |w: &str| matches!(w.to_lowercase().as_str(), "on" | "in" | "at" | "over");
    let (from, to, key) = (0..words.len()).filter(|&i| place(words[i])).find_map(|i| {
        (i + 2..=words.len())
            .rev()
            .find_map(|end| Some((i, end, spoken(&words[i + 1..end].join(" "))?)))
    })?;
    words.drain(from..to);
    Some(key)
}

/// "3 Tubas" -> 3 and "Tubas": a name with how many of it.
fn counted(name: &str) -> (Option<u8>, &str) {
    let split = name
        .split_once(' ')
        .and_then(|(n, rest)| Some((n.parse().ok().filter(|n| *n > 1)?, rest)));
    split.map_or((None, name), |(n, rest)| (Some(n), rest))
}

/// What a fight asks for: its names, split at "vs", "vs.", "v" or "v." between spaces (as `split_fight`) and joined by
/// "and", "&", "+" or ",", in any case and spacing; and what it says of a Stage Dive, in any order: how many a side ("3 v
/// 3", or "3 tubas vs 3 flutes"), "free for all", and a ready stage ("on the twin islands"). Two names are a pair; "vs"
/// between two sides with as many names each is two teams; three or more names in any other arrangement (a 2 v 1, three
/// sides, a list) are a Free For All. `None` for fewer than two names, or a side with none.
pub fn split_match(text: &str) -> Option<Asked> {
    let spaced = spaced(text);
    let mut words: Vec<&str> = spaced.split_whitespace().collect();
    let mut a_side = take_counts(&mut words);
    let free_for_all = take_free_for_all(&mut words);
    let stage = take_stage(&mut words);
    let mut sides: Vec<Vec<String>> = vec![Vec::new()];
    let mut name: Vec<&str> = Vec::new();
    let end_name = |name: &mut Vec<&str>, sides: &mut Vec<Vec<String>>| {
        if !name.is_empty() {
            sides.last_mut().expect("a side").push(name.join(" "));
            name.clear();
        }
    };
    for word in words {
        match word.to_lowercase().as_str() {
            low if is_versus(low) => {
                end_name(&mut name, &mut sides);
                sides.push(Vec::new());
            }
            "and" | "&" | "+" | "," | ":" | "(" | ")" => end_name(&mut name, &mut sides),
            _ => name.push(word),
        }
    }
    end_name(&mut name, &mut sides);
    if let [a, b] = sides.as_mut_slice()
        && let ([one], [other]) = (a.as_mut_slice(), b.as_mut_slice())
        && let ((Some(n), left), (Some(m), right)) = (counted(one), counted(other))
        && n == m
    {
        a_side = a_side.or(Some(n));
        (*one, *other) = (left.to_string(), right.to_string());
    }
    let (names, empty) = (sides.concat().len(), sides.iter().any(Vec::is_empty));
    (names >= 2 && !empty).then_some(Asked {
        sides,
        a_side,
        free_for_all,
        stage,
    })
}

/// Why a Stage Dive request cannot be started, in a sentence: more fighters than a team or a Free For All holds, two
/// teams of one and the same instrument, somebody in a Free For All twice, or fighters that Stage Dive has no moves for
/// (by `roster`, in the words of the request's health). `None` when it can, and for a plain pair.
pub fn dive_refusal(row: &RequestRow, roster: Option<&Roster>) -> Option<String> {
    let Pair::Fighters(pair) = &row.pair else {
        return None;
    };
    if row.extra.is_none() {
        return None;
    }
    let names = [pair, row.extra.names().as_slice()].concat();
    match &row.extra.fight {
        AskedKind::Any | AskedKind::Duel => {}
        AskedKind::Teams { a_side, .. } => {
            let most = bf_core::fightfile::TEAM.1;
            if usize::from(*a_side) > most {
                return Some(format!(
                    "A team has {most} fighters at most, and this request wants {a_side}."
                ));
            }
            if pair[0] == pair[1] {
                return Some("Both teams would be the same instrument.".to_string());
            }
        }
        AskedKind::FreeForAll(_) => {
            let most = bf_core::fightfile::FREE_FOR_ALL.1;
            if names.len() > most {
                return Some(format!(
                    "A Free For All has {most} fighters at most, and this request names {}.",
                    names.len()
                ));
            }
            if let Some(twice) = names
                .iter()
                .enumerate()
                .find(|(i, n)| names[..*i].contains(n))
                .map(|(_, n)| n)
            {
                let who = crate::wording::display_name(twice);
                return Some(format!("{who} is in this Free For All twice."));
            }
        }
    }
    crate::wording::left_out_by_name(&roster?.without_moves(&names, Game::StageDive), Game::StageDive)
}

/// Whether `row` can be started: its pair is two different fighters in the app and, for a Stage Dive request,
/// `dive_refusal` has nothing against it.
pub fn can_start(row: &RequestRow, roster: Option<&Roster>) -> bool {
    matches!(&row.pair, Pair::Fighters(p) if p[0] != p[1]) && dive_refusal(row, roster).is_none()
}

/// The roster name of the fighter `name` stands for: its roster name, its name as listed or as shown ("French
/// Horn" for HORN), in any case, with hyphens and spaces alike, or that with an "s" ("Tubas"). Only a fighter that is
/// ready to fight.
pub fn roster_name(name: &str, roster: &Roster) -> Option<String> {
    let want = squeeze(name);
    if want.is_empty() {
        return None;
    }
    let called = |want: &str| {
        (roster.fighters.iter().filter(|f| f.available)).find(|f| {
            squeeze(&f.name) == want
                || squeeze(&f.display) == want
                || squeeze(bf_core::roster::shown_name(&f.name)) == want
        })
    };
    (called(&want).or_else(|| called(want.strip_suffix('s')?))).map(|f| f.name.clone())
}

/// `fight` ("Drums vs Voice") with each fighter written by a roster name that is shown otherwise written by its shown
/// name, in title case ("Drums vs Mic", "French Horn and Tuba vs Trombone and Mic"); unchanged when no name needs it,
/// and when it names no two fighters ([`split_match`], whose words between the names these are).
pub fn as_shown(fight: &str) -> String {
    #[cfg(test)]
    FIGHTS_READ.set(FIGHTS_READ.get() + 1);
    if split_match(fight).is_none() {
        return fight.to_string();
    }
    let shown = |name: &str| {
        bf_core::roster::SHOWN_NAMES
            .iter()
            .find(|(roster, _)| squeeze(roster) == squeeze(name))
            .map(|(_, shown)| title_case(shown))
    };
    let spaced = spaced(fight);
    let mut out: Vec<String> = Vec::new();
    let mut name: Vec<&str> = Vec::new();
    let mut renamed = false;
    // (a last "," ends the last name; it is not written)
    for word in spaced.split_whitespace().chain([","]) {
        let between = match word.to_lowercase().as_str() {
            low if is_versus(low) => "vs",
            "and" | "&" | "+" | "," | ":" | "(" | ")" | "on" | "in" | "at" => word,
            _ => {
                name.push(word);
                continue;
            }
        };
        let written = name.join(" ");
        name.clear();
        let new = shown(&written);
        renamed |= new.is_some();
        out.push(new.unwrap_or(written));
        out.push(between.to_string());
    }
    out.pop();
    if renamed {
        let words: Vec<String> = out.into_iter().filter(|w| !w.is_empty()).collect();
        (words.join(" ").replace(" ,", ",").replace(" :", ":").replace("( ", "(")).replace(" )", ")")
    } else {
        fight.to_string()
    }
}

#[cfg(test)]
thread_local! {
    /// Tests: how many fights' words `as_shown` has read on this thread.
    pub(crate) static FIGHTS_READ: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// "FRENCH HORN" -> "French Horn".
fn title_case(name: &str) -> String {
    name.split_whitespace()
        .map(|w| {
            let lower = w.to_lowercase();
            let mut c = lower.chars();
            c.next()
                .map_or_else(String::new, |f| f.to_uppercase().chain(c).collect())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// `text` lower case, hyphens as spaces, one space between words.
fn squeeze(text: &str) -> String {
    text.to_lowercase()
        .replace('-', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// What a request's fight and a video's request are matched by: the fight as shown, in any case and spacing. Each
/// fight's words are read once and kept, as the desk asks for every request's on every frame.
fn fight_key(fight: &str) -> Rc<str> {
    /// More fights than any list and history hold: past it the kept keys are dropped and read again.
    const KEPT: usize = 10_000;
    thread_local! {
        static KEYS: RefCell<HashMap<String, Rc<str>>> = RefCell::default();
    }
    KEYS.with_borrow_mut(|keys| {
        if let Some(key) = keys.get(fight) {
            return key.clone();
        }
        if keys.len() >= KEPT {
            keys.clear();
        }
        let key: Rc<str> = squeeze(&as_shown(fight)).into();
        keys.insert(fight.to_string(), key.clone());
        key
    })
}

/// The history's videos by the request they were made for: how a whole list's requests are looked up ([`Self::state_of`])
/// without going through the history for each.
pub struct Answers<'a>(HashMap<Rc<str>, Vec<&'a FightRecord>>);

impl<'a> Answers<'a> {
    pub fn of(history: &'a History) -> Answers<'a> {
        let mut by_fight: HashMap<Rc<str>, Vec<&FightRecord>> = HashMap::new();
        for f in &history.fights {
            if let Some(request) = f.video.as_ref().and_then(|v| v.request.as_ref()) {
                // (a video made while the sheet wrote "Drums vs Voice" answers the row "Drums vs Mic")
                by_fight.entry(fight_key(&request.fight)).or_default().push(f);
            }
        }
        Answers(by_fight)
    }

    /// Whether `row` has been made, or made and posted: Done when a history row made for it (its video's request names
    /// the same fight, in any case) is ticked as uploaded, Made when one is not; the newest such row is named. A video
    /// answers the row only when it was made on or after the day of the row's newest ask (this PC's day), so people
    /// asking for the same pair again later reopen it; a row with no date it can read is answered by any such video.
    pub fn state_of(&self, row: &RequestRow) -> RequestState {
        let Some(videos) = self.0.get(&fight_key(&row.fight)) else {
            return RequestState::Open;
        };
        let asked = chrono::NaiveDate::parse_from_str(row.last_asked.trim(), "%Y-%m-%d").ok();
        let made =
            (videos.iter()).filter(|f| asked.is_none_or(|asked| day_of(f.made).is_none_or(|made| made >= asked)));
        let newest = |uploaded: bool| {
            made.clone()
                .filter(|f| !uploaded || f.uploaded)
                .max_by_key(|f| (f.made, f.id))
                .map(|f| f.id)
        };
        if let Some(fight_id) = newest(true) {
            RequestState::Done { fight_id }
        } else if let Some(fight_id) = newest(false) {
            RequestState::Made { fight_id }
        } else {
            RequestState::Open
        }
    }
}

/// [`Answers::state_of`] for one row; for a whole list make the [`Answers`] once.
pub fn state_of(row: &RequestRow, history: &History) -> RequestState {
    Answers::of(history).state_of(row)
}

/// The day `secs` (seconds since 1970 UTC) falls on, on this PC's clock.
fn day_of(secs: u64) -> Option<chrono::NaiveDate> {
    use chrono::TimeZone as _;
    let secs = i64::try_from(secs).ok()?;
    chrono::Local.timestamp_opt(secs, 0).earliest().map(|t| t.date_naive())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::history::{RequestLink, VideoFacts};
    use crate::seam::sample;

    /// The sample roster with a MARIMBA, as the real one has.
    fn with_marimba() -> Roster {
        let mut r = sample::roster();
        let mut m = r.fighters[0].clone();
        m.name = "MARIMBA".to_string();
        m.display = "Marimba".to_string();
        r.fighters.push(m);
        r
    }

    #[test]
    fn a_sheet_row_becomes_a_request() {
        let json = r#"{"format":1,"updated":"2026-12-13T03:00:00Z","requests":[
            {"fight":"Flute vs Tuba","kind":"Rematch","people":3,
             "asks":[{"platform":"YT","handle":"@sample_one","said":"Tuba flattens it this time","pick":"Tuba"},
                     {"platform":"TT","handle":"@sample_two","said":"rematch please"}],
             "last_asked":"2026-11-08","example":"Tuba flattens it this time","notes":"Made once"}]}"#;
        let (rows, skipped) = parse_requests(json, &sample::roster()).unwrap();
        assert_eq!(skipped, 0);
        assert_eq!(
            rows,
            vec![RequestRow {
                fight: "Flute vs Tuba".to_string(),
                kind: RequestKind::Rematch,
                pair: Pair::Fighters(["FLUTE".to_string(), "TUBA".to_string()]),
                extra: Extra::default(),
                people: 3,
                asks: vec![
                    Ask {
                        platform: "YT".to_string(),
                        handle: "@sample_one".to_string(),
                        said: "Tuba flattens it this time".to_string(),
                        pick: Some(1),
                    },
                    Ask {
                        platform: "TT".to_string(),
                        handle: "@sample_two".to_string(),
                        said: "rematch please".to_string(),
                        pick: None,
                    },
                ],
                last_asked: "2026-11-08".to_string(),
                example: "Tuba flattens it this time".to_string(),
                notes: "Made once".to_string(),
            }]
        );
    }

    /// The game the comments name, in any case and however it is written, in an ask, the example or the notes; Boxing where
    /// nobody names one.
    #[test]
    fn a_request_asks_for_the_game_its_comments_name() {
        let row = |asks: &[&str], example: &str, notes: &str| {
            let asks: Vec<_> = asks.iter().map(|said| serde_json::json!({ "said": said })).collect();
            let row = serde_json::json!({ "fight": "Flute vs Tuba", "asks": asks, "example": example, "notes": notes });
            let list = serde_json::json!({ "requests": [row] }).to_string();
            let (mut rows, _) = parse_requests(&list, &sample::roster()).unwrap();
            rows.remove(0).asked_game()
        };
        for said in [
            "next Bar Fight: flute vs tuba!",
            "bar-fight pls",
            "#BARFIGHT",
            "more barfights",
            "a bar  fight",
        ] {
            assert_eq!(row(&["rematch", said], "", ""), Game::BarFight, "{said}");
            assert_eq!(row(&["rematch"], said, ""), Game::BarFight, "{said}");
            assert_eq!(row(&["rematch"], "", said), Game::BarFight, "{said}");
        }
        for said in ["stage dive flute vs tuba", "#StageDive", "one more stage-dive!"] {
            assert_eq!(row(&["rematch", said], "", ""), Game::StageDive, "{said}");
        }
        for said in [
            "flute vs tuba",
            "guitar fight",
            "a fight at the bar",
            "raise the bar",
            "dive off the stage",
            "",
        ] {
            assert_eq!(row(&[said], said, said), Game::Boxing, "{said}");
        }
    }

    #[test]
    fn names_match_shown_or_roster_names_in_any_case() {
        let r = sample::roster();
        for name in ["french horn", "FRENCH HORN", "Horn", "horn", " French  Horn "] {
            assert_eq!(roster_name(name, &r).as_deref(), Some("HORN"), "{name}");
        }
        assert_eq!(roster_name("bari-sax", &r).as_deref(), Some("BARI SAX"));
        assert_eq!(roster_name("Bass clarinet", &r).as_deref(), Some("BASS CLARINET"));
        assert_eq!(roster_name("Xylophone", &r), None);
        assert_eq!(roster_name("Sax", &r), None, "the retired sax is no fighter");
        assert_eq!(roster_name("", &r), None);
        // A fighter the roster shows disabled is not one to fight with.
        let mut off = r.clone();
        off.fighters.iter_mut().find(|f| f.name == "TUBA").unwrap().available = false;
        assert_eq!(roster_name("Tuba", &off), None);
    }

    #[test]
    fn fights_are_listed_by_the_shown_names() {
        assert_eq!(as_shown("Drums vs Voice"), "Drums vs Mic");
        assert_eq!(as_shown("voice v Tuba"), "Mic vs Tuba");
        assert_eq!(as_shown("Horn vs Trombone"), "French Horn vs Trombone");
        assert_eq!(as_shown("French Horn vs Trombone"), "French Horn vs Trombone");
        assert_eq!(
            as_shown("Bari Sax v. Tuba"),
            "Bari Sax v. Tuba",
            "no renamed fighter: as written"
        );
        assert_eq!(as_shown("Battle royale"), "Battle royale");
        // two teams and many fighters too, the words between them as written
        assert_eq!(
            as_shown("Horn & Tuba vs. Flute and voice"),
            "French Horn & Tuba vs Flute and Mic"
        );
        assert_eq!(as_shown("Voice, Tuba, Horn"), "Mic, Tuba, French Horn");
        assert_eq!(as_shown("Tuba, Flute,and Cello"), "Tuba, Flute,and Cello");
        assert_eq!(as_shown("Voice"), "Voice", "one name is no fight");
        // a video made while the sheet wrote the roster name still answers the row
        let (rows, _) = parse_requests(r#"{"requests":[{"fight":"Horn vs Trombone"}]}"#, &sample::roster()).unwrap();
        assert_eq!(rows[0].fight, "French Horn vs Trombone");
        let mut h = History::default();
        let id = h.record(["HORN".to_string(), "TROMBONE".to_string()], 5, None, 100);
        h.set_video(
            id,
            VideoFacts {
                game: bf_core::fightfile::Game::Boxing,
                page: None,
                venue: "original".to_string(),
                mood: None,
                folder: None,
                winner_hp: None,
                t_ko: None,
                lead_changes: None,
                tags: Vec::new(),
                request: Some(RequestLink {
                    fight: "horn vs trombone".to_string(),
                    handles: Vec::new(),
                    people: 1,
                    comment: String::new(),
                }),
                run: None,
                post_day: None,
            },
        );
        assert_eq!(state_of(&rows[0], &h), RequestState::Made { fight_id: id });
    }

    #[test]
    fn odd_rows_load_leniently() {
        let json = r#"{"format":1,"extra":true,"requests":[
            {"fight":"Bari Sax v. Tuba","kind":"Remix","people":2,"colour":"red",
             "asks":[{"platform":"IG","handle":"@sample_three","said":"bari wins","pick":"bari sax"}]},
            {"kind":"New","people":1},
            {"fight":"  ","kind":"New"},
            {"fight":"Marimba vs Xylophone","kind":"Not in app yet","people":3},
            {"fight":"Everyone vs the band director","kind":"Other idea"},
            {"fight":"Flute vs Tuba","people":"three"},
            {"fight":"Battle royale","kind":"other ideas"}
        ]}"#;
        let (rows, skipped) = parse_requests(json, &with_marimba()).unwrap();
        assert_eq!(skipped, 3, "two rows with no fight, one whose count is words");
        let fights: Vec<&str> = rows.iter().map(|r| r.fight.as_str()).collect();
        assert_eq!(
            fights,
            [
                "Bari Sax v. Tuba",
                "Marimba vs Xylophone",
                "Everyone vs the band director",
                "Battle royale"
            ],
            "the file's order"
        );
        assert_eq!(rows[0].kind, RequestKind::New, "an unknown kind reads as New");
        assert_eq!(
            rows[0].pair,
            Pair::Fighters(["BARI SAX".to_string(), "TUBA".to_string()])
        );
        assert_eq!(rows[0].asks[0].pick, Some(0));
        assert_eq!(rows[1].kind, RequestKind::NotInApp);
        assert_eq!(rows[1].pair, Pair::Missing("Xylophone".to_string()));
        assert_eq!(rows[2].kind, RequestKind::OtherIdea);
        assert_eq!(rows[2].pair, Pair::Missing("Everyone".to_string()));
        assert_eq!(rows[2].people, 0, "no count and no asks");
        assert_eq!(rows[3].kind, RequestKind::OtherIdea);
        assert_eq!(rows[3].pair, Pair::Missing("Battle royale".to_string()));
        assert_eq!(
            split_fight("flute VS. tuba"),
            Some(("flute".to_string(), "tuba".to_string()))
        );
        assert_eq!(
            split_fight("French Horn v Trombone"),
            Some(("French Horn".to_string(), "Trombone".to_string()))
        );
        assert_eq!(split_fight("vs Tuba"), None);
        assert_eq!(split_fight("Tuba vs"), None);
        assert_eq!(split_fight("Flute versus Tuba"), None);
    }

    fn s(text: &str) -> String {
        text.to_string()
    }

    /// What a fight of these sides asks for, with nothing said of a Stage Dive.
    fn asked(sides: &[&[&str]]) -> Asked {
        Asked {
            sides: sides.iter().map(|side| side.iter().map(|n| s(n)).collect()).collect(),
            ..Asked::default()
        }
    }

    #[test]
    fn split_match_reads_the_sides() {
        // Every separator reads as today's splitter reads "vs", in any case and spacing.
        for text in [
            "Flute vs Tuba",
            "Flute VS. Tuba",
            "Flute v Tuba",
            "Flute V. Tuba",
            "  Flute   vs  Tuba ",
        ] {
            assert_eq!(split_match(text), Some(asked(&[&["Flute"], &["Tuba"]])), "{text}");
        }
        for text in [
            "Flute and Tuba",
            "Flute AND Tuba",
            "Flute & Tuba",
            "Flute&Tuba",
            "Flute + Tuba",
            "Flute+Tuba",
            "Flute, Tuba",
            "  Flute   ,  Tuba ",
        ] {
            let read = split_match(text).unwrap();
            assert_eq!(read, asked(&[&["Flute", "Tuba"]]), "{text}");
            assert_eq!(read.pair(), ["Flute", "Tuba"], "{text}");
        }
        assert_eq!(
            split_match("  French   Horn   vs   Bari  Sax "),
            Some(asked(&[&["French Horn"], &["Bari Sax"]]))
        );
        let teams = asked(&[&["Flute", "Tuba"], &["French Horn", "Clarinet"]]);
        for text in [
            "Flute and Tuba vs French Horn and Clarinet",
            "Flute & Tuba VS French Horn + Clarinet",
            "Flute, Tuba v. French Horn, Clarinet",
            "Flute+Tuba vs French Horn&Clarinet",
        ] {
            assert_eq!(split_match(text), Some(teams.clone()), "{text}");
        }
        // Not a match: one name, or a side with no names.
        for text in [
            "",
            "Battle royale",
            "Flute and",
            ", Flute",
            "vs Tuba",
            "Tuba vs",
            "Flute and Tuba vs",
            "Flute versus Tuba",
            "3 v 3",
            "Tuba on the twin islands",
        ] {
            assert_eq!(split_match(text), None, "{text}");
        }
        // A name that is no fighter's leaves the row Missing that name, the first in the fight's order.
        let json = r#"{"requests":[
            {"fight":"Flute and Kazoo vs Horn and Theremin"},
            {"fight":"Flute, Tuba and Kazoo"},
            {"fight":"Flute and Tuba"}
        ]}"#;
        let (rows, _) = parse_requests(json, &sample::roster()).unwrap();
        assert_eq!(rows[0].pair, Pair::Missing(s("Kazoo")));
        assert_eq!(rows[1].pair, Pair::Missing(s("Kazoo")));
        assert_eq!(rows[2].pair, Pair::Fighters([s("FLUTE"), s("TUBA")]));
        assert!(rows[2].extra.is_none(), "two names joined by and are a plain pair");
    }

    /// The pair and what else each of these fights asks for, by the sample roster.
    fn read(fight: &str) -> ([String; 2], Extra) {
        let json = serde_json::json!({ "requests": [{ "fight": fight }] }).to_string();
        let (rows, _) = parse_requests(&json, &sample::roster()).unwrap();
        match &rows[0].pair {
            Pair::Fighters(pair) => (pair.clone(), rows[0].extra.clone()),
            Pair::Missing(name) => panic!("{fight}: {name} is missing"),
        }
    }

    fn teams(a_side: u8, mates: [&[&str]; 2]) -> AskedKind {
        AskedKind::Teams {
            a_side,
            mates: mates.map(|side| side.iter().map(|n| s(n)).collect()),
        }
    }

    fn alone(others: &[&str]) -> AskedKind {
        AskedKind::FreeForAll(others.iter().map(|n| s(n)).collect())
    }

    /// A stage, a number a side and "free for all" are read wherever they stand, in everyday spellings.
    #[test]
    fn a_comment_can_name_a_stage_teams_and_a_free_for_all() {
        let flute_tuba = [s("FLUTE"), s("TUBA")];
        let on = |stage: &'static str, fight: AskedKind| Extra {
            fight,
            stage: Some(stage),
        };
        let off = |fight: AskedKind| Extra { fight, stage: None };
        for (fight, extra) in [
            ("Flute vs Tuba", Extra::default()),
            ("Flute vs Tuba on the twin islands", on("twin", AskedKind::Any)),
            (
                "Flute vs Tuba on Twin Islands, side by side",
                on("wide", AskedKind::Any),
            ),
            ("Flute vs Tuba in the pit", on("pit", AskedKind::Any)),
            ("Flute vs Tuba (at the club)", on("club", AskedKind::Any)),
            ("Flute on the S-bend vs Tuba", on("sbend", AskedKind::Any)),
            ("Flute vs Tuba 3 v 3", off(teams(3, [&[], &[]]))),
            ("Flute vs Tuba 4v4 on the big field", on("field", teams(4, [&[], &[]]))),
            ("2 vs 2: Flute vs Tuba", off(teams(2, [&[], &[]]))),
            ("3 flutes vs 3 tubas", off(teams(3, [&[], &[]]))),
            (
                "3 flutes vs 3 tubas on the catwalk stage",
                on("catwalk", teams(3, [&[], &[]])),
            ),
            ("Flute vs Tuba 1 v 1", off(AskedKind::Duel)),
            ("Flute vs Tuba free for all", off(alone(&[]))),
            ("Flute, Tuba and Horn", off(alone(&["HORN"]))),
            ("Free for all: Flute, Tuba, Horn, Oboe", off(alone(&["HORN", "OBOE"]))),
            (
                "FFA with Flute, Tuba and Horn in the mosh pit",
                on("pit", alone(&["HORN"])),
            ),
            ("Flute vs Tuba vs Horn battle royale", off(alone(&["HORN"]))),
            ("Flute and Tuba free for all", off(alone(&[]))),
            // uneven sides are out: everyone fights alone
            ("Flute vs Tuba and Horn", off(alone(&["HORN"]))),
            ("Flute, Tuba, Horn and Oboe free-for-all", off(alone(&["HORN", "OBOE"]))),
        ] {
            assert_eq!(read(fight), (flute_tuba.clone(), extra), "{fight}");
        }
        // (a list of four with nothing between them is no two teams)
        assert_eq!(read("Flute, Tuba, Horn, Oboe").1, off(alone(&["HORN", "OBOE"])));
        assert_eq!(
            read("Flute, Oboe and Harp vs Tuba, Horn and Cello on the alley"),
            (
                flute_tuba,
                on("alley", teams(3, [&["OBOE", "HARP"], &["HORN", "CELLO"]]))
            )
        );
        // a place nobody knows stays in the name, so the row says what it could not read
        let json = r#"{"requests":[{"fight":"Flute vs Tuba on the moon"}]}"#;
        let (rows, _) = parse_requests(json, &sample::roster()).unwrap();
        assert_eq!(rows[0].pair, Pair::Missing(s("Tuba on the moon")));
        assert_eq!(
            as_shown("Voice vs Horn on the twin islands"),
            "Mic vs French Horn on the twin islands"
        );
    }

    #[test]
    fn a_team_request_keeps_its_first_ones_as_the_pair() {
        let json = r#"{"requests":[{"fight":"Flute and Tuba vs French Horn & Clarinet","kind":"Other idea",
            "asks":[{"handle":"@sample_one","pick":"Clarinet"},{"handle":"@sample_two","pick":"tuba"},
                    {"handle":"@sample_three","pick":"Flute and Tuba"}]}]}"#;
        let (rows, _) = parse_requests(json, &sample::roster()).unwrap();
        let row = &rows[0];
        assert_eq!(row.kind, RequestKind::OtherIdea, "the sheet's kind as it is");
        assert_eq!(row.pair, Pair::Fighters([s("FLUTE"), s("HORN")]), "the two first ones");
        assert_eq!(row.extra.fight, teams(2, [&["TUBA"], &["CLARINET"]]));
        let picks: Vec<Option<usize>> = row.asks.iter().map(|a| a.pick).collect();
        assert_eq!(picks, [Some(1), Some(0), None], "a pick of a teammate is its side");
        // both teams begin with a Flute: the fight file wants two different first ones
        assert_eq!(
            read("Flute and Tuba vs Flute and Horn"),
            (
                [s("FLUTE"), s("HORN")],
                Extra {
                    fight: teams(2, [&["TUBA"], &["FLUTE"]]),
                    stage: None
                }
            )
        );
        assert_eq!(read("Flute and Tuba vs Flute and Flute").0, [s("TUBA"), s("FLUTE")]);
    }

    #[test]
    fn a_many_request_keeps_its_first_two_as_the_pair() {
        let json = r#"{"requests":[{"fight":"Flute, Tuba, French Horn and Clarinet","kind":"New",
            "asks":[{"handle":"@sample_one","pick":"Tuba"},{"handle":"@sample_two","pick":"Clarinet"}]}]}"#;
        let (rows, _) = parse_requests(json, &sample::roster()).unwrap();
        let row = &rows[0];
        assert_eq!(row.pair, Pair::Fighters([s("FLUTE"), s("TUBA")]));
        assert_eq!(row.extra.fight, alone(&["HORN", "CLARINET"]));
        let picks: Vec<Option<usize>> = row.asks.iter().map(|a| a.pick).collect();
        assert_eq!(picks, [Some(1), None], "only the pair are corners");
        // The pair key still reads the history by the fight as written.
        assert_eq!(state_of(row, &History::default()), RequestState::Open);
    }

    #[test]
    fn a_stage_dive_request_says_why_it_cannot_start() {
        let mut roster = sample::roster();
        let mut kazoo = roster.fighters[0].clone();
        kazoo.name = s("KAZOO");
        kazoo.display = s("Kazoo");
        kazoo.moves = vec![Game::Boxing, Game::BarFight];
        roster.fighters.push(kazoo);
        let refusal = |fight: &str| {
            let json = serde_json::json!({ "requests": [{ "fight": fight }] }).to_string();
            let (rows, _) = parse_requests(&json, &roster).unwrap();
            let why = dive_refusal(&rows[0], Some(&roster));
            assert_eq!(can_start(&rows[0], Some(&roster)), why.is_none(), "{fight}");
            why
        };
        for (fight, why) in [
            (
                "Flute, Tuba, Horn, Oboe, Piano, Organ and Harp",
                Some("A Free For All has 6 fighters at most, and this request names 7."),
            ),
            ("Flute, Tuba, Horn, Oboe, Piano and Organ", None),
            ("Flute vs Tuba vs Flute", Some("Flute is in this Free For All twice.")),
            (
                "Flute vs Tuba 5 v 5",
                Some("A team has 4 fighters at most, and this request wants 5."),
            ),
            (
                "Flute and Flute vs Flute and Flute",
                Some("Both teams would be the same instrument."),
            ),
            ("Flute and Flute vs Tuba and Horn", None),
            // in the words of its health, whoever it is on the team
            (
                "Flute and Kazoo vs Horn and Tuba",
                Some("Kazoo has no Stage Dive moves yet."),
            ),
            ("Flute vs Kazoo in the pit", Some("Kazoo has no Stage Dive moves yet.")),
            // a plain pair is no Stage Dive request
            ("Flute vs Kazoo", None),
        ] {
            assert_eq!(refusal(fight).as_deref(), why, "{fight}");
        }
    }

    /// A pick is the corner it names. One that names no fighter of the fight is no pick, also when the fight's other
    /// half is not in the app either.
    #[test]
    fn a_pick_that_names_neither_fighter_is_no_pick() {
        let json = r#"{"requests":[{"fight":"Flute vs Xylophone","asks":[
            {"handle":"@sample_one","pick":"Kazoo"},
            {"handle":"@sample_two","pick":"xylophone"},
            {"handle":"@sample_three","pick":"FLUTE"},
            {"handle":"@sample_four","pick":""}
        ]}]}"#;
        let (rows, _) = parse_requests(json, &sample::roster()).unwrap();
        let picks: Vec<Option<usize>> = rows[0].asks.iter().map(|a| a.pick).collect();
        assert_eq!(picks, [None, Some(1), Some(0), None]);
    }

    #[test]
    fn nulls_read_as_missing() {
        // A spreadsheet's empty cells come as null: the row stays, the field reads as if it were not there.
        let json = r#"{"requests":[
            {"fight":"Flute vs Tuba","kind":null,"people":null,"last_asked":null,"example":null,"notes":null,
             "asks":[{"platform":null,"handle":"@sample_one","said":null,"pick":null},
                     {"platform":"TT","handle":null,"said":"tuba","pick":"Tuba"}]},
            {"fight":"Flute vs Clarinet","asks":null},
            {"fight":null,"kind":"New"}
        ]}"#;
        let (rows, skipped) = parse_requests(json, &sample::roster()).unwrap();
        assert_eq!(skipped, 1, "only the row with no fight");
        let fights: Vec<&str> = rows.iter().map(|r| r.fight.as_str()).collect();
        assert_eq!(fights, ["Flute vs Tuba", "Flute vs Clarinet"]);
        let flute_tuba = &rows[0];
        assert_eq!(flute_tuba.kind, RequestKind::New);
        assert_eq!(flute_tuba.people, 2, "no count: the asks");
        assert_eq!(
            (
                flute_tuba.last_asked.as_str(),
                flute_tuba.example.as_str(),
                flute_tuba.notes.as_str()
            ),
            ("", "", "")
        );
        assert_eq!(
            flute_tuba.asks,
            vec![
                Ask {
                    platform: String::new(),
                    handle: "@sample_one".to_string(),
                    said: String::new(),
                    pick: None,
                },
                Ask {
                    platform: "TT".to_string(),
                    handle: String::new(),
                    said: "tuba".to_string(),
                    pick: Some(1),
                },
            ]
        );
        assert!(rows[1].asks.is_empty());
    }

    #[test]
    fn text_that_is_not_the_list_is_a_sentence() {
        let r = sample::roster();
        for text in [
            "",
            "<html>Not found</html>",
            "[1, 2]",
            "{\"format\":1}",
            "{\"requests\":5}",
        ] {
            let err = parse_requests(text, &r).unwrap_err();
            assert_eq!(err, NOT_THE_LIST, "{text}");
            assert_eq!(check_list(text), Err(NOT_THE_LIST.to_string()), "{text}");
        }
        assert_eq!(check_list("{\"requests\":[{\"fight\":\"Flute vs Tuba\"}]}"), Ok(()));
        assert!(NOT_THE_LIST.starts_with(char::is_uppercase) && NOT_THE_LIST.ends_with('.'));
        assert_eq!(parse_requests("{\"requests\":[]}", &r), Ok((Vec::new(), 0)));
    }

    #[test]
    fn a_request_is_made_then_done() {
        let (rows, _) = parse_requests(
            r#"{"requests":[{"fight":"Flute vs Tuba","people":3}]}"#,
            &sample::roster(),
        )
        .unwrap();
        let row = &rows[0];
        let mut h = History::default();
        assert_eq!(state_of(row, &h), RequestState::Open);
        let id = h.record(["FLUTE".to_string(), "TUBA".to_string()], 5, None, 100);
        assert_eq!(
            state_of(row, &h),
            RequestState::Open,
            "a fight of the pair made for no request"
        );
        let facts = VideoFacts {
            game: bf_core::fightfile::Game::Boxing,
            page: None,
            venue: "original".to_string(),
            mood: None,
            folder: None,
            winner_hp: None,
            t_ko: None,
            lead_changes: None,
            tags: Vec::new(),
            request: Some(RequestLink {
                fight: "flute VS tuba".to_string(),
                handles: Vec::new(),
                people: 3,
                comment: String::new(),
            }),
            run: None,
            post_day: None,
        };
        h.set_video(id, facts);
        assert_eq!(state_of(row, &h), RequestState::Made { fight_id: id });
        h.set_uploaded(id, true);
        assert_eq!(state_of(row, &h), RequestState::Done { fight_id: id });
    }

    /// Noon of `day` in December 2026 on this PC's clock, in seconds since 1970.
    fn december(day: u32) -> u64 {
        use chrono::TimeZone as _;
        let noon = chrono::Local
            .with_ymd_and_hms(2026, 12, day, 12, 0, 0)
            .single()
            .unwrap();
        u64::try_from(noon.timestamp()).unwrap()
    }

    #[test]
    fn a_video_made_before_the_newest_ask_does_not_answer_it() {
        let json = r#"{"requests":[{"fight":"Flute vs Tuba","people":3,"last_asked":"2026-12-08"},
                                   {"fight":"Flute vs Tuba","people":1}]}"#;
        let (rows, _) = parse_requests(json, &sample::roster()).unwrap();
        let (dated, undated) = (&rows[0], &rows[1]);
        let mut h = History::default();
        let link = |h: &mut History, seed: u64, made: u64| {
            let id = h.record(["FLUTE".to_string(), "TUBA".to_string()], seed, None, made);
            h.set_video(
                id,
                VideoFacts {
                    game: bf_core::fightfile::Game::Boxing,
                    page: None,
                    venue: "original".to_string(),
                    mood: None,
                    folder: None,
                    winner_hp: None,
                    t_ko: None,
                    lead_changes: None,
                    tags: Vec::new(),
                    request: Some(RequestLink {
                        fight: "Flute vs Tuba".to_string(),
                        handles: Vec::new(),
                        people: 3,
                        comment: String::new(),
                    }),
                    run: None,
                    post_day: None,
                },
            );
            h.set_uploaded(id, true);
            id
        };
        // Made and posted the day before people asked again: the new ask is open.
        let old = link(&mut h, 1, december(7));
        assert_eq!(state_of(dated, &h), RequestState::Open);
        assert_eq!(
            state_of(undated, &h),
            RequestState::Done { fight_id: old },
            "no date: as before"
        );
        // Made on the day of the newest ask: it answers it.
        let new = link(&mut h, 2, december(8));
        h.set_uploaded(new, false);
        assert_eq!(state_of(dated, &h), RequestState::Made { fight_id: new });
        h.set_uploaded(new, true);
        assert_eq!(state_of(dated, &h), RequestState::Done { fight_id: new });
    }
}
