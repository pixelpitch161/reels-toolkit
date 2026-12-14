//! Episodes as the state keeps them (Task 15): the filter, the search and the selected row, the one Uploaded tick,
//! reopening, Rematch, Post, Show file and Delete after asking once.
//!
//! - A history row's tick is the history's own (`SetUploaded`, `history.rs`); a folder the history has no row for is
//!   recorded from its fight file (`History::record_with`) with its folder, then ticked, and saved.
//! - Reopen opens the row's fight file as the Library's Reopen does (`Action::Reopen` of its folder); a row with no
//!   video on disk has nothing to reopen.
//! - Rematch starts a new draft of the same pair (`AppState::request_draft`, as picking them would).
//! - Post opens To post on the row's video.
//! - Delete asks first; then the history row goes (as the Matchups tab's Delete did) and its video folder is deleted
//!   (`Command::DeleteVideo`, which deletes only what a render leaves there) and leaves the Library's list.

use super::{Action, AppState, Effect};
use crate::model::desk::Drawer;
use crate::model::episodes::{EpisodeFilter, EpisodeKey, EpisodeRow, episodes, listed};
use crate::model::history::VideoFacts;
use crate::seam::Command;

/// Episodes' own state.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct EpisodesView {
    pub filter: EpisodeFilter,
    pub search: String,
    pub selected: Option<EpisodeKey>,
    /// The selected row's Delete is being asked about.
    pub asking_delete: bool,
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
        let shown = listed(&rows, view.filter, &view.search, &self.vm.history, self.clock.now());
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
                    let draft = self.request_draft(&row.fighters);
                    // The new fight shows on the desk, nothing over it.
                    self.go(crate::model::View::Desk, fx);
                    self.vm.desk.drawer = None;
                    self.open_draft(draft, fx);
                }
            }
            Action::PostEpisode(id) => {
                if self.vm.history.fight(id).is_some() {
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
                    venue: fight.venue.clone(),
                    mood: fight.mood.clone(),
                    folder: Some(folder.clone()),
                    winner_hp: None,
                    t_ko: None,
                    lead_changes: None,
                    tags: Vec::new(),
                    request: None,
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

    /// Delete, once asked: the history row (saved) and the video folder (`DeleteVideo`), which leaves the Library.
    fn delete_episode(&mut self, key: EpisodeKey, fx: &mut Vec<Effect>) {
        let Some(row) = self.episode(&key) else {
            return;
        };
        if let Some(id) = row.id
            && self.vm.history.delete(id)
        {
            fx.push(Effect::SaveHistory(self.vm.history.clone()));
        }
        if let Some(folder) = row.folder
            && self.vm.library.entries.iter().any(|e| e.folder == folder)
        {
            self.vm.library.entries.retain(|e| e.folder != folder);
            self.vm.library.covers.remove(&folder);
            fx.push(Effect::Send(Command::DeleteVideo { folder }));
        }
        if self.vm.episodes.selected.as_ref() == Some(&key) {
            self.vm.episodes.selected = None;
        }
        self.vm.episodes.asking_delete = false;
    }
}
