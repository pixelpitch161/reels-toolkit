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
    pub pair: Pair,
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
    /// The game the people ask for, the one their request starts in: a Bar Fight where any ask, the example comment or the
    /// notes name it, else Boxing (nobody asks for that by name).
    pub fn asked_game(&self) -> Game {
        let mut texts = [&self.example, &self.notes]
            .into_iter()
            .chain(self.asks.iter().map(|a| &a.said));
        if texts.any(|text| names_bar_fight(text)) {
            Game::BarFight
        } else {
            Game::Boxing
        }
    }
}

/// Whether `text` names a bar fight: its two words side by side or written as one, in any case, however they are joined
/// ("Bar Fight!", "bar-fight", "#barfight").
fn names_bar_fight(text: &str) -> bool {
    let (first, second) = ("bar", "fight");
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
    let halves = split_fight(&fight);
    // a fighter the sheet writes by its roster name is listed by its shown name ("Drums vs Voice" is "Drums vs Mic")
    let fight = as_shown(&fight);
    let pair = match &halves {
        None => Pair::Missing(fight.clone()),
        Some((a, b)) => match (roster_name(a, roster), roster_name(b, roster)) {
            (Some(a), Some(b)) => Pair::Fighters([a, b]),
            (None, _) => Pair::Missing(a.clone()),
            (_, None) => Pair::Missing(b.clone()),
        },
    };
    let side_of = |pick: &str| -> Option<usize> {
        let (a, b) = halves.as_ref()?;
        // (a name that is no fighter's is none, and two of those are not the same one)
        let fighter = roster_name(pick, roster);
        let named =
            |half: &str| squeeze(half) == squeeze(pick) || (fighter.is_some() && fighter == roster_name(half, roster));
        if named(a) {
            Some(0)
        } else if named(b) {
            Some(1)
        } else {
            None
        }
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
/// name, in title case ("Drums vs Mic", "French Horn vs Trombone"); unchanged when no name needs it.
pub fn as_shown(fight: &str) -> String {
    let Some((a, b)) = split_fight(fight) else {
        return fight.to_string();
    };
    let shown = |half: &str| {
        bf_core::roster::SHOWN_NAMES
            .iter()
            .find(|(roster, _)| squeeze(roster) == squeeze(half))
            .map(|(_, shown)| title_case(shown))
    };
    match (shown(&a), shown(&b)) {
        (None, None) => fight.to_string(),
        (sa, sb) => format!("{} vs {}", sa.unwrap_or(a), sb.unwrap_or(b)),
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
        for said in [
            "flute vs tuba",
            "guitar fight",
            "a fight at the bar",
            "raise the bar",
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
