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

use bf_core::fightfile::Game;
use serde::Deserialize;

use crate::model::history::History;
use crate::model::roster::Roster;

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

/// What a request's fight asks for (`split_match`): the names as it writes them, in its order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Asked {
    /// Two fighters: "Flute vs Tuba", "Flute and Tuba".
    Pair(String, String),
    /// Two teams of two: "Flute and Tuba vs Horn and Clarinet" (mixed pairs).
    Teams([String; 2], [String; 2]),
    /// Three or more fighters in any other arrangement (a Free For All).
    Many(Vec<String>),
}

impl Asked {
    /// Every name, in the order the fight writes them.
    pub fn names(&self) -> Vec<&str> {
        match self {
            Asked::Pair(a, b) => vec![a, b],
            Asked::Teams(left, right) => left.iter().chain(right).map(String::as_str).collect(),
            Asked::Many(names) => names.iter().map(String::as_str).collect(),
        }
    }

    /// The pair key: the first two names, for two teams their two leads.
    pub fn pair(&self) -> [&str; 2] {
        match self {
            Asked::Pair(a, b) => [a, b],
            Asked::Teams(left, right) => [&left[0], &right[0]],
            Asked::Many(names) => [&names[0], &names[1]],
        }
    }

    /// Each name with the corner a pick of it means: a team's names their side, many fighters' only the pair's.
    fn corners(&self) -> Vec<(&str, usize)> {
        match self {
            Asked::Teams(left, right) => (left.iter().map(|n| (n.as_str(), 0)))
                .chain(right.iter().map(|n| (n.as_str(), 1)))
                .collect(),
            Asked::Pair(..) | Asked::Many(_) => {
                let [a, b] = self.pair();
                vec![(a, 0), (b, 1)]
            }
        }
    }
}

/// The fighters a request names beyond its pair: roster names, or a name as the request writes it when the roster
/// lacks it (the row is then Missing it).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Extra {
    /// A plain pair request.
    #[default]
    None,
    /// Two teams: the left lead's partner, then the right lead's (mixed pairs' places, in order).
    Partners([String; 2]),
    /// Many fighters: the third on (a Free For All's places, in order).
    Others(Vec<String>),
}

impl Extra {
    /// The names, in the places' order; none for a plain pair.
    pub fn names(&self) -> &[String] {
        match self {
            Extra::None => &[],
            Extra::Partners(partners) => partners,
            Extra::Others(others) => others,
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
    /// The fighters a Stage Dive request names beyond its pair (Task 23a).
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
        None => (Pair::Missing(fight.clone()), Extra::None),
        Some(asked) => {
            let missing = asked.names().into_iter().find(|n| roster_name(n, roster).is_none());
            let pair = match missing {
                Some(name) => Pair::Missing(name.to_string()),
                None => Pair::Fighters(asked.pair().map(known)),
            };
            let extra = match asked {
                Asked::Pair(..) => Extra::None,
                Asked::Teams(left, right) => Extra::Partners([known(&left[1]), known(&right[1])]),
                Asked::Many(names) => Extra::Others(names[2..].iter().map(|n| known(n)).collect()),
            };
            (pair, extra)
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
    let at = words
        .iter()
        .position(|w| matches!(w.to_lowercase().as_str(), "vs" | "vs." | "v" | "v."))?;
    if at == 0 || at + 1 >= words.len() {
        return None;
    }
    Some((words[..at].join(" "), words[at + 1..].join(" ")))
}

/// `text` with a space on each side of every ",", "&" and "+", so each is a word of its own.
fn spaced(text: &str) -> String {
    text.chars()
        .flat_map(|c| match c {
            ',' | '&' | '+' => vec![' ', c, ' '],
            _ => vec![c],
        })
        .collect()
}

/// What a fight asks for (Task 23a): its names, split at "vs", "vs.", "v" or "v." between spaces (as `split_fight`)
/// and joined by "and", "&", "+" or ",", in any case and spacing. Two names are a pair; "vs" between two sides of
/// exactly two names each is two teams; three or more names in any other arrangement (a 2 v 1, three sides, a
/// list) are many. `None` for fewer than two names, or a side with none.
pub fn split_match(text: &str) -> Option<Asked> {
    let spaced = spaced(text);
    let mut sides: Vec<Vec<String>> = vec![Vec::new()];
    let mut name: Vec<&str> = Vec::new();
    let end_name = |name: &mut Vec<&str>, sides: &mut Vec<Vec<String>>| {
        if !name.is_empty() {
            sides.last_mut().expect("a side").push(name.join(" "));
            name.clear();
        }
    };
    for word in spaced.split_whitespace() {
        match word.to_lowercase().as_str() {
            "vs" | "vs." | "v" | "v." => {
                end_name(&mut name, &mut sides);
                sides.push(Vec::new());
            }
            "and" | "&" | "+" | "," => end_name(&mut name, &mut sides),
            _ => name.push(word),
        }
    }
    end_name(&mut name, &mut sides);
    if sides.iter().any(Vec::is_empty) {
        return None;
    }
    let teams = matches!(sides.as_slice(), [left, right] if left.len() == 2 && right.len() == 2);
    let mut names = sides.concat();
    match names.len() {
        0 | 1 => None,
        2 => {
            let b = names.pop()?;
            let a = names.pop()?;
            Some(Asked::Pair(a, b))
        }
        _ if teams => {
            let [left, right]: [Vec<String>; 2] = sides.try_into().ok()?;
            Some(Asked::Teams(left.try_into().ok()?, right.try_into().ok()?))
        }
        _ => Some(Asked::Many(names)),
    }
}

/// Why a Stage Dive request (one naming two teams or three or more fighters, all in the app) cannot be started, in
/// a sentence: a team with one instrument twice, two teams led by one instrument (ruling 66), more fighters than a
/// Free For All holds, or fighters that Stage Dive has no moves for (by `roster`, in the words of the request's
/// health). `None` when it can, and for any other row.
pub fn dive_refusal(row: &RequestRow, roster: Option<&Roster>) -> Option<String> {
    let Pair::Fighters(pair) = &row.pair else {
        return None;
    };
    if row.extra == Extra::None {
        return None;
    }
    let shown = crate::wording::display_name;
    if let Extra::Partners(partners) = &row.extra {
        // mixed pairs: two different instruments a team, and two different leads for the fight file's first pair
        if let Some(twice) = (0..2).find(|&side| pair[side] == partners[side]) {
            return Some(format!(
                "{} is on one team twice, and a mixed pair is two different instruments.",
                shown(&pair[twice])
            ));
        }
        if pair[0] == pair[1] {
            return Some(format!(
                "Both teams are led by {}, and the two leads must be different instruments.",
                shown(&pair[0])
            ));
        }
    }
    let names = [pair, row.extra.names()].concat();
    let most = bf_core::fightfile::FREE_FOR_ALL.1;
    if names.len() > most {
        return Some(format!(
            "A Stage Dive holds {most} fighters at most, and this request names {}.",
            names.len()
        ));
    }
    crate::wording::left_out_by_name(&roster?.without_moves(&names, Game::StageDive), Game::StageDive)
}

/// Whether `row` can be started: its pair is two different fighters in the app and, for a Stage Dive request,
/// `dive_refusal` has nothing against it.
pub fn can_start(row: &RequestRow, roster: Option<&Roster>) -> bool {
    matches!(&row.pair, Pair::Fighters(p) if p[0] != p[1]) && dive_refusal(row, roster).is_none()
}

/// The roster name of the fighter `name` stands for: its roster name, its name as listed or as shown ("French
/// Horn" for HORN), in any case, with hyphens and spaces alike. Only a fighter that is ready to fight.
pub fn roster_name(name: &str, roster: &Roster) -> Option<String> {
    let want = squeeze(name);
    if want.is_empty() {
        return None;
    }
    roster
        .fighters
        .iter()
        .filter(|f| f.available)
        .find(|f| {
            squeeze(&f.name) == want
                || squeeze(&f.display) == want
                || squeeze(bf_core::roster::shown_name(&f.name)) == want
        })
        .map(|f| f.name.clone())
}

/// `fight` ("Drums vs Voice") with each fighter written by a roster name that is shown otherwise written by its shown
/// name, in title case ("Drums vs Mic", "French Horn and Tuba vs Trombone and Mic"); unchanged when no name needs it,
/// and when it names no two fighters ([`split_match`], whose words between the names these are).
pub fn as_shown(fight: &str) -> String {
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
            "vs" | "vs." | "v" | "v." => "vs",
            "and" | "&" | "+" | "," => word,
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
        words.join(" ").replace(" ,", ",")
    } else {
        fight.to_string()
    }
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

/// Whether `row` has been made, or made and posted: Done when a history row made for it (its video's request names
/// the same fight, in any case) is ticked as uploaded, Made when one is not; the newest such row is named. A video
/// answers the row only when it was made on or after the day of the row's newest ask (this PC's day), so people
/// asking for the same pair again later reopen it; a row with no date it can read is answered by any such video.
pub fn state_of(row: &RequestRow, history: &History) -> RequestState {
    // (a video made while the sheet wrote "Drums vs Voice" answers the row "Drums vs Mic")
    let want = squeeze(&as_shown(&row.fight));
    let asked = chrono::NaiveDate::parse_from_str(row.last_asked.trim(), "%Y-%m-%d").ok();
    let made = history.fights.iter().filter(|f| {
        f.video
            .as_ref()
            .and_then(|v| v.request.as_ref())
            .is_some_and(|r| squeeze(&as_shown(&r.fight)) == want)
            && asked.is_none_or(|asked| day_of(f.made).is_none_or(|made| made >= asked))
    });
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
                extra: Extra::None,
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

    #[test]
    fn names_match_shown_or_roster_names_in_any_case() {
        let r = sample::roster();
        for name in ["french horn", "FRENCH HORN", "Horn", "horn", " French  Horn "] {
            assert_eq!(roster_name(name, &r).as_deref(), Some("HORN"), "{name}");
        }
        assert_eq!(roster_name("bari-sax", &r).as_deref(), Some("BARI SAX"));
        assert_eq!(roster_name("Bass clarinet", &r).as_deref(), Some("BASS CLARINET"));
        assert_eq!(roster_name("Vibraphone", &r), None);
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
            {"fight":"Marimba vs Vibraphone","kind":"Not in app yet","people":3},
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
                "Marimba vs Vibraphone",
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
        assert_eq!(rows[1].pair, Pair::Missing("Vibraphone".to_string()));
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

    fn many(names: &[&str]) -> Asked {
        Asked::Many(names.iter().map(|n| s(n)).collect())
    }

    #[test]
    fn split_match_reads_teams_and_many() {
        let pair = Asked::Pair(s("Flute"), s("Tuba"));
        // Every separator reads as today's splitter reads "vs", in any case and spacing.
        for text in [
            "Flute vs Tuba",
            "flute VS. Tuba",
            "Flute v Tuba",
            "Flute V. Tuba",
            "Flute and Tuba",
            "Flute AND Tuba",
            "Flute & Tuba",
            "Flute&Tuba",
            "Flute + Tuba",
            "Flute+Tuba",
            "Flute, Tuba",
            "Flute,Tuba",
            "  Flute   ,  Tuba ",
        ] {
            let want = if text.trim().starts_with("flute") {
                Asked::Pair(s("flute"), s("Tuba"))
            } else {
                pair.clone()
            };
            assert_eq!(split_match(text), Some(want), "{text}");
        }
        assert_eq!(
            split_match("  French   Horn   vs   Bari  Sax "),
            Some(Asked::Pair(s("French Horn"), s("Bari Sax")))
        );
        // Two sides of exactly two names each: teams.
        let teams = Asked::Teams([s("Flute"), s("Tuba")], [s("French Horn"), s("Clarinet")]);
        for text in [
            "Flute and Tuba vs French Horn and Clarinet",
            "Flute & Tuba VS French Horn + Clarinet",
            "Flute, Tuba v. French Horn, Clarinet",
            "Flute+Tuba vs French Horn&Clarinet",
        ] {
            assert_eq!(split_match(text), Some(teams.clone()), "{text}");
        }
        // Three or more names in any other arrangement: many, in order.
        let three = many(&["Flute", "Tuba", "Horn"]);
        for text in [
            "Flute, Tuba and Horn",
            "Flute, Tuba, and Horn",
            "Flute & Tuba + Horn",
            "Flute vs Tuba vs Horn",
            "Flute and Tuba vs Horn",
            "Flute vs Tuba and Horn",
        ] {
            assert_eq!(split_match(text), Some(three.clone()), "{text}");
        }
        assert_eq!(
            split_match("Flute, Tuba, Horn, Clarinet"),
            Some(many(&["Flute", "Tuba", "Horn", "Clarinet"])),
            "four names with no vs are no teams"
        );
        assert_eq!(
            split_match("Flute and Tuba and Oboe vs Horn and Clarinet"),
            Some(many(&["Flute", "Tuba", "Oboe", "Horn", "Clarinet"])),
            "three against two"
        );
        assert_eq!(
            split_match("Flute and Tuba vs Horn and Clarinet vs Oboe and Piano"),
            Some(many(&["Flute", "Tuba", "Horn", "Clarinet", "Oboe", "Piano"])),
            "three sides"
        );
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
        assert_eq!(rows[2].extra, Extra::None, "two names joined by and are a plain pair");
    }

    #[test]
    fn a_team_request_keeps_its_leads_as_the_pair_and_its_partners() {
        let json = r#"{"requests":[{"fight":"Flute and Tuba vs French Horn & Clarinet","kind":"Other idea",
            "asks":[{"handle":"@sample_one","pick":"Clarinet"},{"handle":"@sample_two","pick":"tuba"},
                    {"handle":"@sample_three","pick":"Flute and Tuba"}]}]}"#;
        let (rows, _) = parse_requests(json, &sample::roster()).unwrap();
        let row = &rows[0];
        assert_eq!(row.kind, RequestKind::OtherIdea, "the sheet's kind as it is");
        assert_eq!(row.pair, Pair::Fighters([s("FLUTE"), s("HORN")]), "the two leads");
        assert_eq!(row.extra, Extra::Partners([s("TUBA"), s("CLARINET")]));
        let picks: Vec<Option<usize>> = row.asks.iter().map(|a| a.pick).collect();
        assert_eq!(picks, [Some(1), Some(0), None], "a pick of a partner is its side");
    }

    #[test]
    fn a_many_request_keeps_its_first_two_as_the_pair_and_the_others() {
        let json = r#"{"requests":[{"fight":"Flute, Tuba, French Horn and Clarinet","kind":"New",
            "asks":[{"handle":"@sample_one","pick":"Tuba"},{"handle":"@sample_two","pick":"Clarinet"}]}]}"#;
        let (rows, _) = parse_requests(json, &sample::roster()).unwrap();
        let row = &rows[0];
        assert_eq!(row.pair, Pair::Fighters([s("FLUTE"), s("TUBA")]));
        assert_eq!(row.extra, Extra::Others(vec![s("HORN"), s("CLARINET")]));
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
        let json = r#"{"requests":[
            {"fight":"Flute, Tuba, Horn, Oboe, Piano, Organ and Harp"},
            {"fight":"Flute and Kazoo vs Horn and Tuba"},
            {"fight":"Flute, Tuba, Horn, Oboe, Piano and Organ"},
            {"fight":"Flute vs Kazoo"}
        ]}"#;
        let (rows, _) = parse_requests(json, &roster).unwrap();
        let refusal = |row: &RequestRow| dive_refusal(row, Some(&roster));
        assert_eq!(
            refusal(&rows[0]).as_deref(),
            Some("A Stage Dive holds 6 fighters at most, and this request names 7.")
        );
        assert_eq!(
            refusal(&rows[1]).as_deref(),
            Some("Kazoo has no Stage Dive moves yet."),
            "in the words of its health, whoever it is on the team"
        );
        assert!(!can_start(&rows[1], Some(&roster)));
        assert_eq!(refusal(&rows[2]), None, "six is a Free For All");
        assert_eq!(refusal(&rows[3]), None, "a plain pair is no Stage Dive request");
        assert!(can_start(&rows[3], Some(&roster)));
    }

    /// The most a Stage Dive holds is the fight file's, not a number of the sentence's own.
    #[test]
    fn the_refusal_counts_from_the_free_for_all() {
        let most = bf_core::fightfile::FREE_FOR_ALL.1;
        let names: Vec<String> = sample::roster().fighters[..most + 1]
            .iter()
            .map(|f| f.display.clone())
            .collect();
        let json = format!(r#"{{"requests":[{{"fight":"{}"}}]}}"#, names.join(", "));
        let (rows, _) = parse_requests(&json, &sample::roster()).unwrap();
        assert_eq!(
            dive_refusal(&rows[0], Some(&sample::roster())),
            Some(format!(
                "A Stage Dive holds {most} fighters at most, and this request names {}.",
                most + 1
            ))
        );
    }

    /// A team request that names one instrument twice on a side, or whose two leads are one instrument, is refused
    /// in a sentence of its own (ruling 66); the same instrument on both teams, not as both leads, is fine.
    #[test]
    fn a_team_request_with_one_instrument_twice_says_why() {
        let json = r#"{"requests":[
            {"fight":"Flute and Flute vs Tuba and Horn"},
            {"fight":"Flute and Tuba vs Horn and horn"},
            {"fight":"Flute and Tuba vs Flute and Horn"},
            {"fight":"Flute and Tuba vs Tuba and Flute"}
        ]}"#;
        let roster = sample::roster();
        let (rows, _) = parse_requests(json, &roster).unwrap();
        let refusal = |row: &RequestRow| dive_refusal(row, Some(&roster));
        assert_eq!(
            refusal(&rows[0]).as_deref(),
            Some("Flute is on one team twice, and a mixed pair is two different instruments.")
        );
        assert_eq!(
            refusal(&rows[1]).as_deref(),
            Some("French horn is on one team twice, and a mixed pair is two different instruments.")
        );
        assert_eq!(
            refusal(&rows[2]).as_deref(),
            Some("Both teams are led by Flute, and the two leads must be different instruments.")
        );
        assert!(!can_start(&rows[2], Some(&roster)));
        assert_eq!(refusal(&rows[3]), None, "one instrument on each team");
        assert!(can_start(&rows[3], Some(&roster)));
    }

    /// A pick is the corner it names. One that names no fighter of the fight is no pick, also when the fight's other
    /// half is not in the app either.
    #[test]
    fn a_pick_that_names_neither_fighter_is_no_pick() {
        let json = r#"{"requests":[{"fight":"Flute vs Vibraphone","asks":[
            {"handle":"@sample_one","pick":"Kazoo"},
            {"handle":"@sample_two","pick":"vibraphone"},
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
