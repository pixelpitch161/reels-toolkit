//! Request health (UF24): whether a requested pair can make a good video, from a balance run of it in the
//! background, kept per pair, per game and per app version.

use bf_core::fightfile::{BarSettings, Game};
use serde::{Deserialize, Serialize};

use crate::model::balance::BalanceStats;
use crate::model::draft::is_default;
use crate::model::requests::{AskedKind, Extra, Pair, RequestRow};
use crate::model::shortlist::ko_window;

/// How a request's pair would do as a video, in the words the desk shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Health {
    /// Not checked under this app version yet.
    Unchecked,
    /// Its check runs now.
    Checking,
    /// At the best handicap each side wins 40 to 60% of the test fights; `left_share` is the left fighter's.
    Fair { left_share: f64 },
    /// A Stage Dive Free For All's check: the fighter who wins the least wins `least` of the test fights, the one who
    /// wins the most `most`.
    FairAll { least: f64, most: f64 },
    /// A Stage Dive on the autopilot's plan: the app makes it fair on its stage when it finds its fights, or takes
    /// another stage.
    MadeFair,
    /// At the best handicap fighter `side` still wins more than 60% of them, `share` of them.
    Uneven { side: usize, share: f64 },
    /// No test fight fits the story, or the check could not finish: why, in words.
    CantMake { reason: String },
    /// A name the app has no fighter for.
    NotInApp { name: String },
}

/// Fair, Uneven or Can't make, from the figures of a check in `game`: Can't make when no test fight fits (the reason
/// in words), Fair when the left fighter wins 40 to 60% (`BalanceStats::in_range`), else Uneven for the side that
/// wins more.
pub fn judge(stats: &BalanceStats, game: Game) -> Health {
    if !stats.fit_rate.is_finite() || stats.fit_rate <= 0.0 {
        Health::CantMake {
            reason: reason(stats, game),
        }
    } else if stats.in_range() {
        Health::Fair {
            left_share: stats.win_share,
        }
    } else if stats.win_share > 0.60 {
        Health::Uneven {
            side: 0,
            share: stats.win_share,
        }
    } else {
        Health::Uneven {
            side: 1,
            share: 1.0 - stats.win_share,
        }
    }
}

/// Why no test fight in `game` fits, the first that applies: too many fights with no K.O. (a quarter or more), too
/// few lead changes for the story (fewer than 2 on average), else the K.O.s fall outside the story's window. A Bar
/// Fight whose K.O.s fall in its own window (their median inside `ko_window`) fails on its own rules instead: every ball
/// shoots before it pops, and each side fires its LV2 and its LV3 (`bf_story::bar`'s verdict).
pub fn reason(stats: &BalanceStats, game: Game) -> String {
    let bar = game == Game::BarFight;
    let (from, to) = ko_window(game);
    if stats.no_ko_share >= 0.25 {
        format!("{}% of test fights end with no K.O.", percent(stats.no_ko_share))
    } else if stats.lead_changes_mean < 2.0 {
        format!(
            "Test fights average {:.1} lead changes; the story needs 2.",
            stats.lead_changes_mean
        )
    } else if bar && (from..=to).contains(&stats.ko_median) {
        "No test fight has every ball shoot and both sides fire their LV2 and LV3.".to_string()
    } else {
        format!("No test fight ends between {from} and {to} s.")
    }
}

/// A share (0 to 1) as a whole percent.
fn percent(share: f64) -> i64 {
    (share * 100.0).round() as i64
}

/// The health as one line: "Fair · Flute 47% / Tuba 53%", "Fair · each 21% to 29%" (a Stage Dive Free For All),
/// "Uneven · Tuba wins 63%", "Can't make · {reason}",
/// "Not in the app · Xylophone", "Checking", "Not checked yet". `names` are the two fighters' shown names.
pub fn line(h: &Health, names: [&str; 2]) -> String {
    match h {
        Health::Unchecked => "Not checked yet".to_string(),
        Health::Checking => "Checking".to_string(),
        Health::Fair { left_share } => {
            let left = percent(*left_share);
            format!("Fair · {} {left}% / {} {}%", names[0], names[1], 100 - left)
        }
        Health::FairAll { least, most } if percent(*least) == percent(*most) => {
            format!("Fair · each {}%", percent(*least))
        }
        Health::FairAll { least, most } => format!("Fair · each {}% to {}%", percent(*least), percent(*most)),
        Health::MadeFair => "The app makes it fair".to_string(),
        Health::Uneven { side, share } => format!("Uneven · {} wins {}%", names[(*side).min(1)], percent(*share)),
        Health::CantMake { reason } => format!("Can't make · {reason}"),
        Health::NotInApp { name } => format!("Not in the app · {name}"),
    }
}

/// One pair's last check in one game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HealthRow {
    /// The two fighters' roster names, in the request's order.
    pub pair: [String; 2],
    /// The game it was checked in (a Bar Fight on the page that `fed` names). Left out of a boxing row.
    #[serde(default, skip_serializing_if = "is_default")]
    pub game: Game,
    /// The app version that checked it.
    pub version: String,
    /// The handicap the check found.
    pub handicap: [f64; 2],
    /// The figures of the check's 3,000 test fights at that handicap.
    pub stats: BalanceStats,
    /// Why the check could not finish, when it could not: the pair is then Can't make with these words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed: Option<String>,
    /// When it was checked, in seconds since 1970 UTC.
    pub checked: u64,
    /// What fed the checked fight apart from the pair and the handicap, in words ("34 bars"): a request whose draft
    /// is fed the same way takes the check's figures as its balance.
    #[serde(default)]
    pub fed: String,
    /// A Stage Dive request's check: its match beyond the pair ([`dive_key`]); `None` for a pair's own check. Saved only
    /// when set, so a book saved before reads as it was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dive: Option<String>,
    /// A Stage Dive request's fair check: each side's share of the test matches (a Free For All's fighter by
    /// fighter). Saved only when there are some.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shares: Vec<f64>,
}

/// A Bar Fight's balls a side and page as [`HealthRow::fed`] names them, before the bars: "Bar Fight, 3 a side, cover 0.5,
/// mix 0.5".
pub fn page_words(bar: BarSettings) -> String {
    let BarSettings { balls, cover, mix } = bar;
    format!("Bar Fight, {balls} a side, cover {cover}, mix {mix}")
}

impl HealthRow {
    /// Whether the check says how a fight on the page `bar` stands: a boxing one always, a Bar Fight's only when it was
    /// made with these balls a side on this page. (Its tempo may differ: a page is what changes who wins.)
    pub fn is_of(&self, bar: BarSettings) -> bool {
        let rest = self.fed.strip_prefix(&page_words(bar));
        self.game != Game::BarFight || rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(','))
    }
}

/// Every pair's last check: one row per pair and game, the newest.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct HealthBook {
    #[serde(default)]
    pub rows: Vec<HealthRow>,
}

impl HealthBook {
    /// The pair's boxing row when `version` checked it (the pair in its order): its own check, never a Stage Dive
    /// request's.
    pub fn get(&self, pair: &[String; 2], version: &str) -> Option<&HealthRow> {
        self.get_in(pair, Game::Boxing, version)
    }

    /// The pair's row in `game` when `version` checked it (the pair in its order): its own check, never a Stage Dive
    /// request's.
    pub fn get_in(&self, pair: &[String; 2], game: Game, version: &str) -> Option<&HealthRow> {
        (self.rows.iter()).find(|r| &r.pair == pair && r.game == game && r.dive.is_none() && r.version == version)
    }

    /// The row of the pair's Stage Dive match `dive` ([`dive_key`]) when `version` checked it.
    pub fn get_match(&self, pair: &[String; 2], dive: &str, version: &str) -> Option<&HealthRow> {
        (self.rows.iter()).find(|r| {
            &r.pair == pair && r.game == Game::StageDive && r.dive.as_deref() == Some(dive) && r.version == version
        })
    }

    /// Keeps `row` as its pair's row in its game (and a Stage Dive request's as its match's), in place of the one
    /// before.
    pub fn put(&mut self, row: HealthRow) {
        match (self.rows.iter_mut()).find(|r| r.pair == row.pair && r.game == row.game && r.dive == row.dive) {
            Some(old) => *old = row,
            None => self.rows.push(row),
        }
    }
}

/// The game a plain pair's health is checked and shown in on a desk in `desk`: the desk's own, but boxing on a Stage
/// Dive desk (a pair's own check is boxing's there; a Stage Dive request is checked as its match, [`dive_key`]).
pub fn checked_game(desk: Game) -> Game {
    match desk {
        Game::StageDive => Game::Boxing,
        other => other,
    }
}

/// A Stage Dive request's match beyond its pair, as the health book keys it: "teams of 3: OBOE | HARP", "free_for_all:
/// TUBA, HARP", "duel", and with a stage "on twin" after it; `None` for a plain pair.
pub fn dive_key(extra: &Extra) -> Option<String> {
    let fight = match &extra.fight {
        AskedKind::Any => None,
        AskedKind::Duel => Some("duel".to_string()),
        AskedKind::Teams { a_side, mates } => {
            let [left, right] = mates.each_ref().map(|side| side.join(", "));
            Some(format!("teams of {a_side}: {left} | {right}"))
        }
        AskedKind::FreeForAll(others) => Some(format!("free_for_all: {}", others.join(", "))),
    };
    let words: Vec<String> = fight
        .into_iter()
        .chain(extra.stage.map(|key| format!("on {key}")))
        .collect();
    (!words.is_empty()).then(|| words.join(" "))
}

/// The health of the pair's Stage Dive match `dive` (a [`dive_key`]): Checking while its check
/// runs (`running`), Can't make with the words of a check that could not finish or of a match that isn't fair, Fair
/// from its shares, else Not checked yet.
pub fn match_health(
    pair: &[String; 2],
    dive: &str,
    book: &HealthBook,
    running: Option<(&[String; 2], Game, Option<&str>)>,
    version: &str,
) -> Health {
    if running == Some((pair, Game::StageDive, Some(dive))) {
        return Health::Checking;
    }
    match book.get_match(pair, dive, version) {
        Some(HealthRow {
            failed: Some(words), ..
        }) => Health::CantMake { reason: words.clone() },
        Some(r) => judge_dive(r),
        None => Health::Unchecked,
    }
}

/// A fair Stage Dive match from its shares: two sides as Fair with the left side's share, a Free For All
/// as Fair from the least to the most a fighter wins.
pub fn fair_dive(shares: &[f64]) -> Health {
    match shares {
        [left, _] => Health::Fair { left_share: *left },
        _ => Health::FairAll {
            least: shares.iter().copied().fold(f64::INFINITY, f64::min),
            most: shares.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        },
    }
}

/// A Stage Dive request's fair check ([`fair_dive`]); a row with no shares (a check answered the pair's way) is
/// judged by its figures.
fn judge_dive(row: &HealthRow) -> Health {
    if row.shares.is_empty() {
        judge(&row.stats, row.game)
    } else {
        fair_dive(&row.shares)
    }
}

/// A request's health in `game`: Not in the app for a name the roster lacks, Checking while its check runs
/// (`running`: the pair, the game and the Stage Dive match, [`dive_key`], being checked), the judgement of its row
/// in that game for `version` (Can't make with the words of a check that could not finish, or of a Stage Dive match
/// that isn't fair), else Not checked yet: a Bar Fight checked with other balls a side or on another page than `bar`
/// says nothing of this one. A Stage Dive request (two teams, many fighters) has its own row, its match's, whatever
/// `game` is; a pair's request its pair's in `game`.
pub fn health_in(
    row: &RequestRow,
    book: &HealthBook,
    running: Option<(&[String; 2], Game, Option<&str>)>,
    version: &str,
    game: Game,
    bar: BarSettings,
) -> Health {
    let pair = match &row.pair {
        Pair::Fighters(pair) => pair,
        Pair::Missing(name) => return Health::NotInApp { name: name.clone() },
    };
    if let Some(dive) = dive_key(&row.extra) {
        return match_health(pair, &dive, book, running, version);
    }
    if running == Some((pair, game, None)) {
        return Health::Checking;
    }
    match book.get_in(pair, game, version).filter(|row| row.is_of(bar)) {
        Some(HealthRow {
            failed: Some(words), ..
        }) => Health::CantMake { reason: words.clone() },
        Some(r) => judge(&r.stats, game),
        None => Health::Unchecked,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seam::sample;

    fn stats(win_share: f64, fit_rate: f64) -> BalanceStats {
        BalanceStats {
            win_share,
            fit_rate,
            ..sample::stats()
        }
    }

    #[test]
    fn judge_splits_fair_uneven_and_cant_make() {
        let judge = |s: &BalanceStats| judge(s, Game::Boxing);
        assert_eq!(judge(&stats(0.47, 0.06)), Health::Fair { left_share: 0.47 });
        assert_eq!(judge(&stats(0.40, 0.06)), Health::Fair { left_share: 0.40 });
        assert_eq!(judge(&stats(0.60, 0.06)), Health::Fair { left_share: 0.60 });
        assert_eq!(judge(&stats(0.63, 0.06)), Health::Uneven { side: 0, share: 0.63 });
        match judge(&stats(0.26, 0.06)) {
            Health::Uneven { side, share } => {
                assert_eq!(side, 1);
                assert!((share - 0.74).abs() < 1e-9, "{share}");
            }
            other => panic!("{other:?}"),
        }
        let none_fit = stats(0.47, 0.0);
        assert_eq!(
            judge(&none_fit),
            Health::CantMake {
                reason: reason(&none_fit, Game::Boxing)
            }
        );
    }

    #[test]
    fn reasons_read_plainly() {
        let reason = |s: &BalanceStats| reason(s, Game::Boxing);
        let mut s = stats(0.5, 0.0);
        s.no_ko_share = 0.41;
        s.lead_changes_mean = 1.2;
        assert_eq!(reason(&s), "41% of test fights end with no K.O.");
        s.no_ko_share = 0.10;
        assert_eq!(reason(&s), "Test fights average 1.2 lead changes; the story needs 2.");
        s.lead_changes_mean = 3.4;
        assert_eq!(reason(&s), "No test fight ends between 49 and 53 s.");
        let names = ["Flute", "Tuba"];
        assert_eq!(
            line(&Health::Fair { left_share: 0.47 }, names),
            "Fair · Flute 47% / Tuba 53%"
        );
        assert_eq!(
            line(&Health::Uneven { side: 1, share: 0.632 }, names),
            "Uneven · Tuba wins 63%"
        );
        assert_eq!(
            line(
                &Health::CantMake {
                    reason: "41% of test fights end with no K.O.".to_string()
                },
                names
            ),
            "Can't make · 41% of test fights end with no K.O."
        );
        assert_eq!(
            line(
                &Health::NotInApp {
                    name: "Xylophone".to_string()
                },
                names
            ),
            "Not in the app · Xylophone"
        );
        assert_eq!(line(&Health::Checking, names), "Checking");
        assert_eq!(line(&Health::Unchecked, names), "Not checked yet");
    }

    /// A Bar Fight whose K.O.s fall in the window and whose lead changes are there can still fit no test fight: it
    /// fails on its own rules, every ball shooting before it pops and both sides firing their LV2 and LV3 (final review
    /// C, Minor 1). Its Can't make says so, not the window; boxing's words stay as they were.
    #[test]
    fn a_bar_fight_names_its_own_rules() {
        let own = "No test fight has every ball shoot and both sides fire their LV2 and LV3.";
        let window = "No test fight ends between 49 and 53 s.";
        let mut s = stats(0.5, 0.0);
        s.no_ko_share = 0.10;
        s.lead_changes_mean = 3.4;
        for median in [49.0, 50.6, 53.0] {
            s.ko_median = median;
            assert_eq!(reason(&s, Game::BarFight), own, "{median}");
            assert_eq!(reason(&s, Game::Boxing), window, "{median}");
        }
        assert_eq!(
            judge(&s, Game::BarFight),
            Health::CantMake {
                reason: own.to_string()
            }
        );
        // K.O.s outside its window: the window's words, with its own times.
        let window = "No test fight ends between 48.5 and 53.5 s.";
        for median in [47.2, 53.6, f64::NAN] {
            s.ko_median = median;
            assert_eq!(reason(&s, Game::BarFight), window, "{median}");
        }
        // Too few lead changes, too few K.O.s: the same words in both games.
        s.ko_median = 50.6;
        s.lead_changes_mean = 1.2;
        let few = "Test fights average 1.2 lead changes; the story needs 2.";
        assert_eq!(
            (reason(&s, Game::BarFight), reason(&s, Game::Boxing)),
            (few.into(), few.into())
        );
        s.no_ko_share = 0.41;
        let no_ko = "41% of test fights end with no K.O.";
        assert_eq!(
            (reason(&s, Game::BarFight), reason(&s, Game::Boxing)),
            (no_ko.into(), no_ko.into())
        );

        // The request list and the plan read a Bar Fight row's check in its game.
        use crate::model::requests::parse_requests;
        let (rows, _) = parse_requests(r#"{"requests":[{"fight":"Flute vs Tuba"}]}"#, &sample::roster()).unwrap();
        let mut book = HealthBook::default();
        let mut row = HealthRow {
            pair: ["FLUTE".to_string(), "TUBA".to_string()],
            game: Game::BarFight,
            version: "1.25.0".to_string(),
            handicap: [1.0, 1.0],
            stats: stats(0.5, 0.0),
            failed: None,
            checked: 100,
            fed: page_words(BarSettings::DEFAULT),
            dive: None,
            shares: Vec::new(),
        };
        row.stats.lead_changes_mean = 3.4;
        book.put(row);
        assert_eq!(
            health_in(&rows[0], &book, None, "1.25.0", Game::BarFight, BarSettings::DEFAULT),
            Health::CantMake {
                reason: own.to_string()
            }
        );
    }

    #[test]
    fn the_book_keeps_one_row_per_pair() {
        let pair = ["FLUTE".to_string(), "TUBA".to_string()];
        let row = |version: &str, win: f64| HealthRow {
            pair: pair.clone(),
            game: Game::Boxing,
            version: version.to_string(),
            handicap: [1.0, 0.42],
            stats: stats(win, 0.06),
            failed: None,
            checked: 100,
            fed: "34".to_string(),
            dive: None,
            shares: Vec::new(),
        };
        let mut book = HealthBook::default();
        book.put(row("1.25.0", 0.47));
        assert_eq!(book.get(&pair, "1.25.0").map(|r| r.stats.win_share), Some(0.47));
        assert_eq!(
            book.get(&pair, "1.26.0"),
            None,
            "another version's row is not this one's"
        );
        book.put(row("1.26.0", 0.52));
        assert_eq!(book.rows.len(), 1);
        assert_eq!(book.get(&pair, "1.26.0").map(|r| r.stats.win_share), Some(0.52));
        let other = ["TUBA".to_string(), "FLUTE".to_string()];
        assert_eq!(book.get(&other, "1.26.0"), None, "the pair is in its order");
    }

    #[test]
    fn a_request_shows_its_pairs_health() {
        use crate::model::requests::parse_requests;
        let (rows, _) = parse_requests(
            r#"{"requests":[{"fight":"Flute vs Tuba"},{"fight":"Marimba vs Xylophone"}]}"#,
            &sample::roster(),
        )
        .unwrap();
        let pair = ["FLUTE".to_string(), "TUBA".to_string()];
        let mut book = HealthBook::default();
        let health_of = |row: &RequestRow, book: &HealthBook, running: Option<&[String; 2]>, version: &str| {
            health_in(
                row,
                book,
                running.map(|p| (p, Game::Boxing, None)),
                version,
                Game::Boxing,
                BarSettings::DEFAULT,
            )
        };
        assert_eq!(health_of(&rows[0], &book, None, "1.25.0"), Health::Unchecked);
        assert_eq!(health_of(&rows[0], &book, Some(&pair), "1.25.0"), Health::Checking);
        assert_eq!(
            health_of(&rows[1], &book, None, "1.25.0"),
            Health::NotInApp {
                name: "Marimba".to_string()
            },
            "the first name the roster lacks"
        );
        book.put(HealthRow {
            pair: pair.clone(),
            game: Game::Boxing,
            version: "1.25.0".to_string(),
            handicap: [1.0, 1.0],
            stats: stats(0.5, 0.0),
            failed: Some("The balance could not finish: the fight broke off.".to_string()),
            checked: 5,
            fed: String::new(),
            dive: None,
            shares: Vec::new(),
        });
        assert_eq!(
            health_of(&rows[0], &book, None, "1.25.0"),
            Health::CantMake {
                reason: "The balance could not finish: the fight broke off.".to_string()
            }
        );
        assert_eq!(health_of(&rows[0], &book, None, "1.26.0"), Health::Unchecked);
    }

    #[test]
    fn the_book_keeps_a_row_per_game() {
        use crate::model::requests::parse_requests;
        let (rows, _) = parse_requests(r#"{"requests":[{"fight":"Flute vs Tuba"}]}"#, &sample::roster()).unwrap();
        let pair = ["FLUTE".to_string(), "TUBA".to_string()];
        let row = |game: Game, win: f64| HealthRow {
            pair: pair.clone(),
            game,
            version: "1.25.0".to_string(),
            handicap: [1.0, 0.42],
            stats: stats(win, 0.06),
            failed: None,
            checked: 100,
            fed: format!("{}, 34 bars", page_words(BarSettings::DEFAULT)),
            dive: None,
            shares: Vec::new(),
        };
        let mut book = HealthBook::default();
        book.put(row(Game::Boxing, 0.47));
        assert_eq!(
            health_in(&rows[0], &book, None, "1.25.0", Game::BarFight, BarSettings::DEFAULT),
            Health::Unchecked
        );
        book.put(row(Game::BarFight, 0.7));
        book.put(row(Game::BarFight, 0.52));
        assert_eq!(book.rows.len(), 2, "one row per pair and game");
        assert_eq!(book.get(&pair, "1.25.0").map(|r| r.stats.win_share), Some(0.47));
        assert_eq!(
            health_in(&rows[0], &book, None, "1.25.0", Game::BarFight, BarSettings::DEFAULT),
            Health::Fair { left_share: 0.52 }
        );
        let running = Some((&pair, Game::BarFight, None));
        assert_eq!(
            health_in(&rows[0], &book, running, "1.25.0", Game::BarFight, BarSettings::DEFAULT),
            Health::Checking
        );
        assert_eq!(
            health_in(&rows[0], &book, running, "1.25.0", Game::Boxing, BarSettings::DEFAULT),
            Health::Fair { left_share: 0.47 },
            "a Bar Fight check leaves the boxing health as it was"
        );
        let text = toml::to_string(&book).unwrap();
        assert_eq!(text.matches("game = \"bar_fight\"").count(), 1, "{text}");
        assert!(
            !text.contains("game = \"boxing\""),
            "a boxing row is saved as before: {text}"
        );
        assert_eq!(toml::from_str::<HealthBook>(&text).unwrap(), book);
    }
}
