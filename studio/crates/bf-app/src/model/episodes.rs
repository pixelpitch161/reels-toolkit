//! Episodes (Task 15): every fight made, joined with the video folders on disk, and their filters.
//!
//! The history's rows come first, newest first: a row whose video names its folder keeps it; a row with no folder
//! (made before the desk, or before its render finished) takes a Library folder of the same title and seed that no
//! other row claims. A Library folder no row claims becomes a row of its own with no id: ticking it Uploaded records
//! it in the history from its fight file (`LibraryEntry::fight`). The 27 episodes from before the app stay as rows.
//! Each row knows its game (Mode): a row that names none is boxing.

use std::collections::BTreeSet;
use std::path::PathBuf;

use bf_core::fightfile::Game;

use crate::model::draft::{Kind, game_name};
use crate::model::history::{DiveMatch, History};
use crate::model::library::LibraryEntry;
use crate::wording;

/// One row of Episodes.
#[derive(Clone, Debug, PartialEq)]
pub struct EpisodeRow {
    /// The history row; `None` for a folder the history has no row for.
    pub id: Option<u64>,
    /// The roster names, left then right.
    pub fighters: [String; 2],
    /// "Flute vs Tuba".
    pub title: String,
    /// The game it was made in (the Mode column).
    pub game: Game,
    /// A Stage Dive's match, when known (the Mode column says it after the game).
    pub dive: Option<DiveMatch>,
    /// The winner's roster name.
    pub winner: Option<String>,
    /// The winner's shown HP left at the K.O.
    pub winner_hp: Option<f64>,
    pub seed: Option<u64>,
    /// The arena (a `picture.venue` word).
    pub venue: Option<String>,
    /// The theme's id.
    pub theme: Option<String>,
    /// When it was made, in seconds since 1970 UTC.
    pub made: u64,
    /// How many people asked for it, when it answered a request.
    pub asked: Option<u32>,
    pub uploaded: bool,
    /// Its video's folder, when it has one.
    pub folder: Option<PathBuf>,
}

/// Which rows Episodes lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EpisodeFilter {
    #[default]
    All,
    /// Not ticked Uploaded yet (what is left of US11).
    NotUploaded,
    /// Made for a request.
    AskedFor,
    /// Made in the last 7 days.
    ThisWeek,
}

impl EpisodeFilter {
    pub const ALL: [EpisodeFilter; 4] = [
        EpisodeFilter::All,
        EpisodeFilter::NotUploaded,
        EpisodeFilter::AskedFor,
        EpisodeFilter::ThisWeek,
    ];

    /// The chip's words.
    pub fn words(self) -> &'static str {
        match self {
            EpisodeFilter::All => "All",
            EpisodeFilter::NotUploaded => "Not uploaded",
            EpisodeFilter::AskedFor => "Asked for",
            EpisodeFilter::ThisWeek => "This week",
        }
    }

    /// Whether `row` is listed under this filter at `now` (seconds since 1970 UTC).
    pub fn keeps(self, row: &EpisodeRow, now: u64) -> bool {
        match self {
            EpisodeFilter::All => true,
            EpisodeFilter::NotUploaded => !row.uploaded,
            EpisodeFilter::AskedFor => row.asked.is_some(),
            EpisodeFilter::ThisWeek => row.made + WEEK > now,
        }
    }
}

/// Seven days, in seconds.
pub const WEEK: u64 = 7 * 86_400;

/// Which row of Episodes: a history row, or a folder the history has no row for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EpisodeKey {
    Fight(u64),
    Folder(PathBuf),
}

impl EpisodeRow {
    /// The Mode column's words: the game's name, and a Stage Dive's match after it ("Stage Dive · Teams 3 v 3").
    pub fn mode_words(&self) -> String {
        match (self.game, &self.dive) {
            (Game::StageDive, Some(d)) => format!("{} · {}", game_name(self.game), d.words()),
            (game, _) => game_name(game).to_string(),
        }
    }

    /// The row's key.
    pub fn key(&self) -> EpisodeKey {
        match (self.id, &self.folder) {
            (Some(id), _) => EpisodeKey::Fight(id),
            (None, Some(folder)) => EpisodeKey::Folder(folder.clone()),
            (None, None) => EpisodeKey::Fight(u64::MAX),
        }
    }
}

/// Every fight made, newest first: the history's rows, each with its video folder, then the folders no row claims.
pub fn episodes(history: &History, library: &[LibraryEntry]) -> Vec<EpisodeRow> {
    let mut claimed: BTreeSet<PathBuf> = history
        .fights
        .iter()
        .filter_map(|f| f.video.as_ref()?.folder.clone())
        .collect();
    let mut rows = Vec::new();
    for f in history.newest_first() {
        let title = wording::versus(&f.fighters);
        let video = f.video.as_ref();
        let folder = video.and_then(|v| v.folder.clone()).or_else(|| {
            let found = library
                .iter()
                .find(|e| !claimed.contains(&e.folder) && e.seed == f.seed && e.title == title)?;
            claimed.insert(found.folder.clone());
            Some(found.folder.clone())
        });
        rows.push(EpisodeRow {
            id: Some(f.id),
            fighters: f.fighters.clone(),
            title,
            game: f.game(),
            dive: f.details.as_ref().and_then(|d| d.dive.clone()),
            winner: f.winner.clone(),
            winner_hp: video.and_then(|v| v.winner_hp),
            seed: f.seed,
            venue: video.map(|v| v.venue.clone()),
            theme: f.details.as_ref().map(|d| d.theme.clone()),
            made: f.made,
            asked: video.and_then(|v| v.request.as_ref()).map(|r| r.people),
            uploaded: f.uploaded,
            folder,
        });
    }
    for e in library.iter().filter(|e| !claimed.contains(&e.folder)) {
        let fighters = e.fight.as_ref().map_or_else(
            || {
                let (a, b) = crate::model::requests::split_fight(&e.title).unwrap_or((e.title.clone(), String::new()));
                [a.to_uppercase(), b.to_uppercase()]
            },
            |f| f.fighters.clone(),
        );
        rows.push(EpisodeRow {
            id: None,
            title: e.title.clone(),
            fighters,
            game: e.fight.as_ref().map_or(Game::Boxing, |f| f.details.game),
            dive: e.fight.as_ref().and_then(|f| f.details.dive.clone()),
            winner: None,
            winner_hp: None,
            seed: e.seed,
            venue: e.fight.as_ref().map(|f| f.venue.clone()),
            theme: e.fight.as_ref().map(|f| f.details.theme.clone()),
            made: e.modified,
            asked: None,
            uploaded: false,
            folder: Some(e.folder.clone()),
        });
    }
    rows.sort_by(|a, b| b.made.cmp(&a.made).then(b.id.cmp(&a.id)));
    rows
}

/// The letters of a game's name that the search needs before it takes them for the game: fewer would keep every row of
/// that game under a fighter's first letters.
const GAME_LETTERS: usize = 3;

/// Whether `row` matches the search `needle` (any case): a part of a fighter's roster or shown name or of the
/// title, the seed's digits, the game as the Mode column names it ("bar fight", from three letters on, so that "bar"
/// finds it and "b" does not), a part of the name of a move of a Bar Fight's fighters ("oompah"), or a part of a handle
/// that asked for it (with or without its "@"). An empty search matches every row.
pub fn matches_search(row: &EpisodeRow, needle: &str, history: &History) -> bool {
    let needle = needle.trim().to_lowercase();
    if needle.is_empty() {
        return true;
    }
    let bare = needle.trim_start_matches('@');
    let names = row
        .fighters
        .iter()
        .flat_map(|n| [n.to_lowercase(), wording::display_name(n).to_lowercase()])
        .chain([row.title.to_lowercase()]);
    if names.into_iter().any(|n| n.contains(&needle)) {
        return true;
    }
    if row.seed.is_some_and(|s| s.to_string().contains(&needle)) {
        return true;
    }
    if needle.len() >= GAME_LETTERS && game_name(row.game).to_lowercase().starts_with(&needle) {
        return true;
    }
    if needle.len() >= GAME_LETTERS && row.game == Game::BarFight {
        let kits = row.fighters.iter().filter_map(|name| bf_barfight::kit::kit(name));
        let mut moves = kits.flat_map(|kit| kit.specials.iter().map(|s| s.name).chain([kit.attack.name]));
        if moves.any(|name| name.to_lowercase().contains(&needle)) {
            return true;
        }
    }
    let handles = row
        .id
        .and_then(|id| history.fight(id))
        .and_then(|f| f.video.as_ref())
        .and_then(|v| v.request.as_ref())
        .map(|r| r.handles.clone())
        .unwrap_or_default();
    !bare.is_empty()
        && handles
            .iter()
            .any(|h| h.to_lowercase().trim_start_matches('@').contains(bare))
}

/// Which game's videos Episodes lists (the game chips), and for Stage Dive which kind of match (its match chips).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModeFilter {
    /// Only this game's videos; every game's when none.
    pub game: Option<Game>,
    /// With the game Stage Dive: only this kind of match; every kind when none.
    pub kind: Option<Kind>,
}

impl ModeFilter {
    /// Whether `row` is listed: its game is the one chosen (any when none), and with Stage Dive chosen with a kind,
    /// its match is of that kind.
    pub fn keeps(self, row: &EpisodeRow) -> bool {
        let kind_of = || row.dive.as_ref().map(|d| d.kind);
        self.game.is_none_or(|g| row.game == g)
            && (self.game != Some(Game::StageDive) || self.kind.is_none_or(|k| kind_of() == Some(k)))
    }
}

impl From<Option<Game>> for ModeFilter {
    /// One game's videos (every kind of a Stage Dive's), or every game's.
    fn from(game: Option<Game>) -> ModeFilter {
        ModeFilter { game, kind: None }
    }
}

/// The rows under `filter` in `mode` (every game when none chosen) that match `search`, in order.
pub fn listed<'a>(
    rows: &'a [EpisodeRow],
    filter: EpisodeFilter,
    mode: impl Into<ModeFilter>,
    search: &str,
    history: &History,
    now: u64,
) -> Vec<&'a EpisodeRow> {
    let mode = mode.into();
    rows.iter()
        .filter(|r| filter.keeps(r, now) && mode.keeps(r) && matches_search(r, search, history))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::drawers::{self, NOW};

    #[test]
    fn episodes_join_history_and_folders() {
        let (vm, ids) = drawers::episodes();
        let rows = episodes(&vm.history, &vm.library.entries);
        assert_eq!(rows.len(), vm.history.fights.len() + 1, "one folder no row claims");
        let flute = rows.iter().find(|r| r.id == Some(ids.flute_tuba)).unwrap();
        assert_eq!(flute.folder, Some(drawers::videos().join("flute_vs_tuba_890")));
        assert_eq!(flute.asked, Some(3));
        assert_eq!(flute.winner_hp, Some(4.0));
        assert_eq!(flute.venue.as_deref(), Some("main_event"));
        // an old row takes the folder of its title and seed
        let old = rows.iter().find(|r| r.id == Some(ids.old_with_folder)).unwrap();
        assert_eq!(old.folder, Some(drawers::videos().join("tuba_vs_flute_514")));
        // the folder nobody claims
        let orphan = rows.iter().find(|r| r.id.is_none()).unwrap();
        assert_eq!(orphan.title, "Oboe vs Bassoon");
        assert_eq!(orphan.fighters, ["OBOE".to_string(), "BASSOON".to_string()]);
        assert_eq!(
            orphan.key(),
            EpisodeKey::Folder(drawers::videos().join("oboe_vs_bassoon_662"))
        );
        // newest first
        assert!(rows.windows(2).all(|w| w[0].made >= w[1].made));
        assert_eq!(rows[0].id, Some(ids.flute_tuba));
    }

    #[test]
    fn the_filters_and_the_search() {
        let (vm, ids) = drawers::episodes();
        let rows = episodes(&vm.history, &vm.library.entries);
        let h = &vm.history;
        let ids_of = |f: EpisodeFilter, s: &str| -> Vec<Option<u64>> {
            listed(&rows, f, None, s, h, NOW).iter().map(|r| r.id).collect()
        };
        assert_eq!(
            ids_of(EpisodeFilter::NotUploaded, ""),
            [Some(ids.flute_tuba), Some(ids.tuba_euphonium), None]
        );
        assert_eq!(ids_of(EpisodeFilter::AskedFor, ""), [Some(ids.flute_tuba)]);
        assert_eq!(ids_of(EpisodeFilter::ThisWeek, "").len(), 4);
        assert_eq!(ids_of(EpisodeFilter::All, "tuba vs euph"), [Some(ids.tuba_euphonium)]);
        assert_eq!(ids_of(EpisodeFilter::All, "2207"), [Some(ids.tuba_euphonium)]);
        assert_eq!(ids_of(EpisodeFilter::All, "@sample_windy"), [Some(ids.flute_tuba)]);
        assert_eq!(ids_of(EpisodeFilter::All, "windy"), [Some(ids.flute_tuba)]);
        assert!(ids_of(EpisodeFilter::All, "kazoo").is_empty());
    }

    #[test]
    fn the_search_knows_the_mode_column() {
        let (vm, _) = drawers::episodes();
        let mut rows = episodes(&vm.history, &vm.library.entries);
        for (i, row) in rows.iter_mut().enumerate() {
            row.game = if i == 0 { Game::BarFight } else { Game::Boxing };
        }
        let found = |s: &str| listed(&rows, EpisodeFilter::All, None, s, &vm.history, NOW).len();
        assert_eq!(found("bar fight"), 1, "its whole name");
        assert_eq!(found("Bar"), 3, "its first letters, and the two with a bari sax");
        assert_eq!(found("boxing"), rows.len() - 1);
        assert_eq!(found("fight"), 0, "both games are fights: the word finds neither");
        // a Bar Fight is found by its fighters' moves too, a boxing fight is not
        let kit = bf_barfight::kit::kit(&rows[0].fighters[0]).expect("its moves");
        for name in kit.specials.iter().map(|s| s.name).chain([kit.attack.name]) {
            assert_eq!(found(name), 1, "{name}");
        }
    }
}
