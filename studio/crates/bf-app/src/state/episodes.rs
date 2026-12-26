//! Episodes as the state keeps them (Task 15): the filter, the search and the selected row, the one Uploaded tick,
//! reopening, Rematch, Post, Show file and Delete after asking once.
//!
//! - The game chips list only one game's videos (the Mode column), or every game's; with Stage Dive chosen, its match
//!   chips list only one kind of match. The selection closes when they hide it.
//! - A history row's tick is the history's own (`SetUploaded`, `history.rs`); a folder the history has no row for is
//!   recorded from its fight file (`History::record_with`) with its folder, then ticked, and saved.
//! - Reopen opens the row's fight file as the Library's Reopen does (`Action::Reopen` of its folder); a row with no
//!   video on disk has nothing to reopen.
//! - Rematch starts a new draft of the same pair in the same game (`AppState::request_draft`, as picking them
//!   would), a Stage Dive in the same kind of match (`rematch_match`). Reopen is offered only for a video on disk
//!   whose fight file can be reopened ([`why_not_reopen`]).
//! - Post opens To post on the row's video, only when it is in To post ([`why_not_post`]): else the drawer would
//!   show another video.
//! - Delete asks first. A row with its video on disk asks the engine to delete the folder (`Command::DeleteVideo`,
//!   which deletes only what a render leaves there) and waits: only once the engine says the folder is gone
//!   (`Event::VideoDeleted` with no problem) do the history row (as the Matchups tab's Delete did) and the
//!   Library's entry go; a refusal keeps both as they were and says why in a notice. A row with no video on disk
//!   loses its history row at once.

use std::path::PathBuf;

use bf_core::fightfile::Game;

use super::{Action, AppState, Effect, ViewModel};
use crate::model::Notice;
use crate::model::desk::Drawer;
use crate::model::draft::{DiveDraft, Kind, Start};
use crate::model::episodes::{EpisodeFilter, EpisodeKey, EpisodeRow, ModeFilter, episodes, listed};
use crate::model::history::{DiveMatch, VideoFacts};
use crate::model::stages::StageChoice;
use crate::seam::Command;

/// Why Reopen is held back: the video is not on disk.
pub const REOPEN_NOT_ON_DISK: &str = "This fight's video is not on disk, so there is no file to reopen.";
/// Why Reopen is held back: the video's folder has no fight file (and no problem of its own).
pub const NO_FIGHT_FILE: &str = "This video has no fight file, so it cannot be reopened.";
/// Why Post is held back: the video is ticked Uploaded.
pub const POST_UPLOADED: &str = "This video is ticked Uploaded, so it is not in To post.";
/// Why Post is held back: the video is not on disk.
pub const POST_NOT_ON_DISK: &str = "This fight's video is not on disk, so it is not in To post.";
/// Why Post is held back: a folder the history has no row for.
pub const POST_NO_ROW: &str = "This video is not in the app's history, so it is not in To post.";

/// Why the row's fight cannot be reopened, in words; `None` when it can (its video is on disk, with a fight file
/// and no problem: what `Action::Reopen` opens).
pub fn why_not_reopen(vm: &ViewModel, row: &EpisodeRow) -> Option<String> {
    let entry = row
        .folder
        .as_ref()
        .and_then(|f| vm.library.entries.iter().find(|e| &e.folder == f));
    match entry {
        None => Some(REOPEN_NOT_ON_DISK.to_string()),
        Some(e) => match (&e.problem, &e.fight_path) {
            (Some(problem), _) => Some(problem.clone()),
            (None, None) => Some(NO_FIGHT_FILE.to_string()),
            (None, Some(_)) => None,
        },
    }
}

/// Why the row's video cannot be posted, in words; `None` when it is in To post (`post::to_post`).
pub fn why_not_post(vm: &ViewModel, row: &EpisodeRow) -> Option<&'static str> {
    let Some(id) = row.id else {
        return Some(POST_NO_ROW);
    };
    if super::post::to_post(&vm.history, &vm.library.entries).contains(&id) {
        None
    } else if row.uploaded {
        Some(POST_UPLOADED)
    } else {
        Some(POST_NOT_ON_DISK)
    }
}

/// A rematch's Stage Dive match: the kind and the numbers of the video it rematches, its stage (`stage`, when that still
/// is there) and the kind's own start. A team is one instrument again, and a Free For All's others are the draft's.
fn rematch_match(d: &mut DiveDraft, dive: &DiveMatch, stage: Option<StageChoice>) {
    d.kind = dive.kind;
    match dive.kind {
        Kind::Teams => d.a_side = dive.heads.first().copied().unwrap_or(d.a_side),
        Kind::FreeForAll => d.players = u8::try_from(dive.heads.len()).unwrap_or(u8::MAX),
        Kind::Duel => {}
    }
    d.stage = stage.unwrap_or_else(|| d.stage.clone());
    d.start_from(Start::usual(d.kind), 0);
}

/// Episodes' own state.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct EpisodesView {
    pub filter: EpisodeFilter,
    /// Only the videos of this game; every game's when none.
    pub game: Option<Game>,
    /// With the game Stage Dive: only this kind of match; every kind when none.
    pub kind: Option<Kind>,
    pub search: String,
    pub selected: Option<EpisodeKey>,
    /// The selected row's Delete is being asked about.
    pub asking_delete: bool,
    /// The video folders the engine was asked to delete, each with its history row, waiting for its answer.
    pub deleting: Vec<(PathBuf, Option<u64>)>,
}

impl EpisodesView {
    /// The game and match chips as one filter.
    pub fn mode(&self) -> ModeFilter {
        ModeFilter {
            game: self.game,
            kind: self.kind,
        }
    }
}

impl AppState {
    /// The row of Episodes with `key`.
    fn episode(&self, key: &EpisodeKey) -> Option<EpisodeRow> {
        episodes(&self.vm.history, &self.vm.library.entries)
            .into_iter()
            .find(|r| &r.key() == key)
    }

    /// Closes the selection when the filter or search hides it.
    fn keep_episode_listed(&mut self) {
        let rows = episodes(&self.vm.history, &self.vm.library.entries);
        let view = &self.vm.episodes;
        let shown = listed(
            &rows,
            view.filter,
            view.mode(),
            &view.search,
            &self.vm.history,
            self.clock.now(),
        );
        if let Some(key) = &view.selected
            && !shown.iter().any(|r| &r.key() == key)
        {
            self.vm.episodes.selected = None;
            self.vm.episodes.asking_delete = false;
        }
    }

    pub(super) fn episodes_action(&mut self, action: Action, fx: &mut Vec<Effect>) {
        match action {
            Action::EpisodeSearch(text) => {
                self.vm.episodes.search = text;
                self.keep_episode_listed();
            }
            Action::FilterEpisodeGame(game) => {
                self.vm.episodes.game = game;
                // the match chips are Stage Dive's
                if game != Some(Game::StageDive) {
                    self.vm.episodes.kind = None;
                }
                self.keep_episode_listed();
            }
            Action::FilterEpisodeKind(kind) => {
                if self.vm.episodes.game == Some(Game::StageDive) {
                    self.vm.episodes.kind = kind;
                    self.keep_episode_listed();
                }
            }
            Action::FilterEpisodes(filter) => {
                self.vm.episodes.filter = filter;
                self.keep_episode_listed();
            }
            Action::SelectEpisode(key) => {
                if self.episode(&key).is_some() && self.vm.episodes.selected.as_ref() != Some(&key) {
                    self.vm.episodes.selected = Some(key);
                    self.vm.episodes.asking_delete = false;
                }
            }
            Action::TickEpisode { key, uploaded } => self.tick_episode(key, uploaded, fx),
            Action::ReopenEpisode(key) => {
                if let Some(folder) = self.episode(&key).and_then(|r| r.folder) {
                    self.queue_action(Action::Reopen(folder), fx);
                }
            }
            Action::RematchEpisode(key) => {
                if let Some(row) = self.episode(&key)
                    && row.fighters[0] != row.fighters[1]
                    && self.vm.roster.is_some()
                {
                    let mut draft = self.request_draft(&row.fighters, row.game);
                    if let Some(dive) = &row.dive {
                        let d = &mut draft.dive;
                        rematch_match(d, dive, self.vm.stages.called(&dive.stage));
                        d.fill_up(&draft.fighters, &self.pool(), draft.music_seed);
                        d.settle(draft.music_seed);
                        self.new_stage(d);
                    }
                    // The new fight shows on the desk, nothing over it.
                    self.go(crate::model::View::Desk, fx);
                    self.vm.desk.drawer = None;
                    self.open_draft(draft, fx);
                }
            }
            Action::PostEpisode(id) => {
                // only a video in To post: the drawer would show another one
                if super::post::to_post(&self.vm.history, &self.vm.library.entries).contains(&id) {
                    self.vm.post.selected = Some(id);
                    self.go(crate::model::View::Desk, fx);
                    self.vm.desk.drawer = Some(Drawer::ToPost);
                }
            }
            Action::ShowEpisodeFile(key) => {
                let entry = self
                    .episode(&key)
                    .and_then(|r| r.folder)
                    .and_then(|folder| self.vm.library.entries.iter().find(|e| e.folder == folder));
                if let Some(entry) = entry {
                    fx.push(Effect::Send(Command::RevealFile {
                        path: super::post::video_file(entry),
                    }));
                }
            }
            Action::AskDeleteEpisode => {
                let selected = self.vm.episodes.selected.clone();
                self.vm.episodes.asking_delete = selected.is_some_and(|k| self.episode(&k).is_some());
            }
            Action::KeepEpisode => self.vm.episodes.asking_delete = false,
            Action::DeleteEpisode(key) => self.delete_episode(key, fx),
            _ => {}
        }
    }

    /// The one Uploaded tick of a row: the history's own; a folder with no row is recorded from its fight file first.
    fn tick_episode(&mut self, key: EpisodeKey, uploaded: bool, fx: &mut Vec<Effect>) {
        match key {
            EpisodeKey::Fight(id) => self.history_action(Action::SetUploaded { id, uploaded }, fx),
            EpisodeKey::Folder(folder) => {
                let Some(entry) = self.vm.library.entries.iter().find(|e| e.folder == folder) else {
                    return;
                };
                let (Some(fight), Some(seed)) = (entry.fight.clone(), entry.seed) else {
                    return;
                };
                let id = self.vm.history.record_with(
                    fight.fighters.clone(),
                    seed,
                    Some(fight.details.clone()),
                    None,
                    entry.modified,
                );
                let facts = VideoFacts {
                    game: fight.details.game,
                    page: fight.page,
                    venue: fight.venue.clone(),
                    mood: fight.mood.clone(),
                    folder: Some(folder.clone()),
                    winner_hp: None,
                    t_ko: None,
                    lead_changes: None,
                    tags: Vec::new(),
                    request: None,
                    run: None,
                    post_day: None,
                };
                // a row of the same fight already there keeps its own video facts
                if self.vm.history.fight(id).is_some_and(|f| f.video.is_none()) {
                    self.vm.history.set_video(id, facts);
                }
                self.vm.history.set_uploaded(id, uploaded);
                if self.vm.episodes.selected == Some(EpisodeKey::Folder(folder)) {
                    self.vm.episodes.selected = Some(EpisodeKey::Fight(id));
                }
                fx.push(Effect::SaveHistory(self.vm.history.clone()));
            }
        }
    }

    /// Delete, once asked: a row with its video on disk asks the engine to delete the folder and waits for its
    /// answer ([`Self::video_deleted`]); a row with none loses its history row (saved) at once.
    fn delete_episode(&mut self, key: EpisodeKey, fx: &mut Vec<Effect>) {
        let Some(row) = self.episode(&key) else {
            return;
        };
        self.vm.episodes.asking_delete = false;
        let on_disk = row
            .folder
            .filter(|folder| self.vm.library.entries.iter().any(|e| &e.folder == folder));
        if let Some(folder) = on_disk {
            self.vm.episodes.deleting.retain(|(f, _)| f != &folder);
            self.vm.episodes.deleting.push((folder.clone(), row.id));
            fx.push(Effect::Send(Command::DeleteVideo { folder }));
            return;
        }
        if let Some(id) = row.id
            && self.vm.history.delete(id)
        {
            fx.push(Effect::SaveHistory(self.vm.history.clone()));
        }
        if self.vm.episodes.selected.as_ref() == Some(&key) {
            self.vm.episodes.selected = None;
        }
    }

    /// The engine's answer to Delete: gone, then the history row (saved) and the Library's entry go; else the row
    /// stays as it was and the notice says why.
    pub(super) fn video_deleted(&mut self, folder: PathBuf, problem: Option<String>, fx: &mut Vec<Effect>) {
        let waiting = self.vm.episodes.deleting.iter().position(|(f, _)| f == &folder);
        let id = waiting.and_then(|i| self.vm.episodes.deleting.remove(i).1);
        if let Some(text) = problem {
            self.vm.notices.push(Notice { text });
            return;
        }
        if let Some(id) = id
            && self.vm.history.delete(id)
        {
            fx.push(Effect::SaveHistory(self.vm.history.clone()));
        }
        let lib = &mut self.vm.library;
        lib.entries.retain(|e| e.folder != folder);
        lib.covers.remove(&folder);
        if lib.selected.as_ref() == Some(&folder) {
            lib.selected = None;
        }
        let gone = match &self.vm.episodes.selected {
            Some(EpisodeKey::Fight(selected)) => id == Some(*selected),
            Some(EpisodeKey::Folder(selected)) => selected == &folder,
            None => false,
        };
        if gone {
            self.vm.episodes.selected = None;
            self.vm.episodes.asking_delete = false;
        }
    }
}
