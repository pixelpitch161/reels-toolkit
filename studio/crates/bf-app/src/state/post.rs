//! The To post list and the post panel as the state keeps them (Task 13): copy and show-file actions, replies.
//!
//! - To post lists the history rows whose video folder is on disk (among the Library's last scan) and that are not
//!   ticked Uploaded, newest first ([`to_post`]). The panel shows the one picked (`SelectPost`), else the first.
//! - The screen copies a text itself (egui's clipboard) and pushes `PostCopied`: the state marks it "Copied" and asks
//!   for the video file to be shown selected in its folder (`Command::RevealFile`), ready to drag into the upload
//!   page: only on the video's first copy while To post stays open, so one video opens one File Explorer window.
//!   "Show file" (`ShowPostFile`) only shows it, each time. A reply copied is only marked.
//! - The one Uploaded tick is `SetUploaded` (the history's own, `history.rs`): the video leaves To post, Episodes
//!   shows it ticked and its request is Done (`model::requests::state_of`).

use std::path::PathBuf;

use bf_core::fightfile::Game;

use super::{AppState, Effect};
use crate::model::history::{FightRecord, History};
use crate::model::library::LibraryEntry;
use crate::model::requests::{Answers, RequestKind, RequestState, can_start};
use crate::seam::Command;
use crate::state::ViewModel;

/// What was copied from the post panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PostCopy {
    YoutubeTitle,
    YoutubeDescription,
    Instagram,
    Tiktok,
    /// The reply to the n-th person who asked (in the video's request's order).
    Reply(usize),
}

/// The To post drawer's own state.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct PostView {
    /// The video the panel shows (a history row's id); the first of To post when it is not on the list.
    pub selected: Option<u64>,
    /// The last thing copied, and for which video: its button says "Copied".
    pub copied: Option<(u64, PostCopy)>,
    /// The videos whose file has been shown since To post opened: a copy shows a video's file only the first time,
    /// so the four copies of one video open one File Explorer window. Emptied whenever To post is not open on the
    /// desk after an action (`AppState::dispatch`).
    pub file_shown: std::collections::BTreeSet<u64>,
}

/// The library entry of a history row's video: the one in the row's video folder.
pub fn entry_of<'a>(row: &FightRecord, library: &'a [LibraryEntry]) -> Option<&'a LibraryEntry> {
    let folder = row.video.as_ref()?.folder.as_ref()?;
    library.iter().find(|e| &e.folder == folder)
}

/// The history rows of videos still to post: a folder on disk and not ticked Uploaded, newest first.
pub fn to_post(history: &History, library: &[LibraryEntry]) -> Vec<u64> {
    history
        .newest_first()
        .into_iter()
        .filter(|row| !row.uploaded && entry_of(row, library).is_some())
        .map(|row| row.id)
        .collect()
}

/// The video the panel shows: the one picked while it is still to post, else the first.
pub fn shown(vm: &ViewModel) -> Option<u64> {
    let list = to_post(&vm.history, &vm.library.entries);
    vm.post
        .selected
        .filter(|id| list.contains(id))
        .or_else(|| list.first().copied())
}

/// The video file of a library entry: the fight file's name with ".mp4", else "{folder name}.mp4" in its folder.
pub fn video_file(entry: &LibraryEntry) -> PathBuf {
    match &entry.fight_path {
        Some(fight) => fight.with_extension("mp4"),
        None => {
            let name = entry
                .folder
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            entry.folder.join(format!("{name}.mp4"))
        }
    }
}

/// The replies for the people who asked for row `id`'s video: "@handle your Flute vs Tuba rematch is up!" (a request
/// that is not a rematch: "... fight is up!"; a Bar Fight and a Stage Dive say so, "... bar fight rematch is up!"), each
/// with the platform they asked on when the request list knows it.
pub fn replies(vm: &ViewModel, id: u64) -> Vec<(String, Option<String>)> {
    let Some((row, link)) = vm
        .history
        .fight(id)
        .and_then(|r| Some((r, r.video.as_ref()?.request.as_ref()?)))
    else {
        return Vec::new();
    };
    let same = |a: &str, b: &str| a.trim().eq_ignore_ascii_case(b.trim());
    let request = vm.requests.rows.iter().find(|r| same(&r.fight, &link.fight));
    let rematch = request.is_some_and(|r| r.kind == RequestKind::Rematch);
    let what = match (row.game(), rematch) {
        (Game::Boxing, true) => "rematch",
        (Game::Boxing, false) => "fight",
        (Game::BarFight, true) => "bar fight rematch",
        (Game::BarFight, false) => "bar fight",
        (Game::StageDive, true) => "stage dive rematch",
        (Game::StageDive, false) => "stage dive",
    };
    let pair = crate::wording::pair(&row.fighters);
    link.handles
        .iter()
        .map(|h| h.trim())
        .filter(|h| !h.is_empty())
        .map(|h| {
            let handle = if h.starts_with('@') {
                h.to_string()
            } else {
                format!("@{h}")
            };
            let platform = request
                .and_then(|r| {
                    r.asks
                        .iter()
                        .find(|a| same(a.handle.trim_start_matches('@'), &handle[1..]))
                })
                .map(|a| a.platform.clone())
                .filter(|p| !p.is_empty());
            (format!("{handle} your {pair} {what} is up!"), platform)
        })
        .collect()
}

/// The request N starts (`AppState::next_request`): the first in the list's order that is open, that can start
/// (`can_start`) and that this version's health check does not call Can't make. A Stage Dive request (two teams, three
/// or more fighters) is taken only on a Stage Dive desk, so boxing and Bar Fight take requests as before (ruling 66).
pub fn next_request(vm: &ViewModel) -> Option<usize> {
    let dive_desk = vm.draft.game == Game::StageDive;
    let answers = Answers::of(&vm.history);
    vm.requests.rows.iter().position(|row| {
        (dive_desk || row.extra.is_none())
            && can_start(row, vm.roster.as_ref())
            && answers.state_of(row) == RequestState::Open
            && !matches!(vm.health_of(row), crate::model::health::Health::CantMake { .. })
    })
}

impl AppState {
    /// `SelectPost(id)`: the panel shows row `id` when it is to post.
    pub(super) fn select_post(&mut self, id: u64) {
        if to_post(&self.vm.history, &self.vm.library.entries).contains(&id) {
            self.vm.post.selected = Some(id);
        }
    }

    /// `PostCopied { id, what }`: marks it copied; a caption or title also shows the video file, the first time
    /// for that video while To post is open.
    pub(super) fn post_copied(&mut self, id: u64, what: PostCopy, fx: &mut Vec<Effect>) {
        if self.vm.history.fight(id).is_none() {
            return;
        }
        self.vm.post.copied = Some((id, what));
        if !matches!(what, PostCopy::Reply(_)) && !self.vm.post.file_shown.contains(&id) {
            self.show_post_file(id, fx);
        }
    }

    /// `ShowPostFile(id)`: the video file of row `id` selected in its folder, each time it is asked for.
    pub(super) fn show_post_file(&mut self, id: u64, fx: &mut Vec<Effect>) {
        let Some(row) = self.vm.history.fight(id) else {
            return;
        };
        if let Some(entry) = entry_of(row, &self.vm.library.entries) {
            fx.push(Effect::Send(Command::RevealFile {
                path: video_file(entry),
            }));
            self.vm.post.file_shown.insert(id);
        }
    }
}
