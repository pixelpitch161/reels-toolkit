//! View models of the Requests drawer, To post and Episodes (Tasks 12, 13 and 15).
//!
//! Every handle here is an invented sample (`fixtures::requests::SAMPLE`), never a real commenter's.

use std::path::PathBuf;

use super::desk;
use crate::model::desk::Drawer;
use crate::model::history::{History, RequestLink, VideoFacts};
use crate::model::library::{FolderFight, LibraryEntry, PostTexts};
use crate::seam::sample;
use crate::state::ViewModel;

/// "Now" in the drawer fixtures: three hours after the sample list was fetched (`desk::FETCHED`).
pub const NOW: u64 = desk::FETCHED + 3 * 3_600;

/// Why the sample's last fetch failed.
pub const FETCH_FAILED: &str = "The request list could not be fetched: no network.";

/// A comment long enough to wrap twice in the drawer at the smallest window.
pub const LONG_COMMENT: &str = "Tuba flattens the flute this time, I have been waiting since the first one and the \
    flute only won because the tuba missed every special in the last ten seconds, so run it back with the new arena \
    and the crowd going wild for the low brass please";

/// The desk with the Requests drawer open on the sample list, nothing selected.
pub fn requests() -> ViewModel {
    let mut vm = desk::vm();
    vm.desk.drawer = Some(Drawer::Requests);
    vm
}

/// The row of the sample list whose fight is `fight`.
pub fn row_of(vm: &ViewModel, fight: &str) -> usize {
    vm.requests
        .rows
        .iter()
        .position(|r| r.fight == fight)
        .unwrap_or_else(|| panic!("the sample list has {fight}"))
}

/// The Requests drawer with the request `fight` open.
pub fn requests_open(fight: &str) -> ViewModel {
    let mut vm = requests();
    vm.requests.selected = Some(row_of(&vm, fight));
    vm
}

/// The Requests drawer after a failed refresh: the copy fetched at `desk::FETCHED` still shown.
pub fn requests_failed() -> ViewModel {
    let mut vm = requests();
    vm.requests.problem = Some(FETCH_FAILED.to_string());
    vm
}

/// Flute vs Tuba open, its first ask's comment [`LONG_COMMENT`].
pub fn requests_long_comment() -> ViewModel {
    let mut vm = requests_open("Flute vs Tuba");
    let i = row_of(&vm, "Flute vs Tuba");
    vm.requests.rows[i].asks[0].said = LONG_COMMENT.to_string();
    vm
}

/// A video made for the request `fight`, `uploaded` or not, made at `made` (its pair as the sample roster names it).
pub fn made_for(history: &mut History, pair: [&str; 2], fight: &str, seed: u64, made: u64, uploaded: bool) -> u64 {
    let id = history.record(pair.map(str::to_string), seed, Some(pair[1].to_string()), made);
    history.set_video(
        id,
        VideoFacts {
            game: bf_core::fightfile::Game::Boxing,
            page: None,
            venue: "concert_hall".to_string(),
            mood: None,
            folder: None,
            winner_hp: Some(38.0),
            t_ko: Some(50.2),
            lead_changes: Some(3),
            tags: Vec::new(),
            request: Some(RequestLink {
                fight: fight.to_string(),
                handles: vec!["@sample_tubatime".to_string()],
                people: 3,
                comment: String::new(),
            }),
            run: None,
            post_day: None,
        },
    );
    history.set_uploaded(id, uploaded);
    id
}

/// The Requests drawer once Flute vs Tuba was made and ticked Uploaded (Done) and Alto Sax vs Clarinet made (Made).
pub fn requests_done() -> ViewModel {
    let mut vm = requests();
    made_for(
        &mut vm.history,
        ["FLUTE", "TUBA"],
        "Flute vs Tuba",
        890,
        desk::FETCHED - 86_400,
        true,
    );
    made_for(
        &mut vm.history,
        ["ALTO SAX", "CLARINET"],
        "Alto Sax vs Clarinet",
        4410,
        desk::FETCHED - 3_600,
        false,
    );
    vm
}

/// The output folder of the post fixtures.
pub fn videos() -> PathBuf {
    PathBuf::from("Videos").join("BALLFIGHT")
}

/// The post texts of a sample video `title`.
pub fn post_texts(title: &str) -> PostTexts {
    PostTexts {
        youtube_title: format!("{title}, the rematch"),
        youtube_description: format!("{title}: two instruments fight to the music.\n\n#shorts #ballfight"),
        instagram: format!(
            "The rematch you asked for. Comment the next match-up\n\n#ballfight #{}\n",
            "brass"
        ),
        tiktok: "The rematch you asked for. Comment the next match-up\n\n#fyp #ballfight\n".to_string(),
    }
}

/// A rendered video of `pair` (shown names) with `seed` made at `made`: its history row's video folder and its
/// Library entry and cover. Returns the row's id.
pub fn rendered(vm: &mut ViewModel, pair: [&str; 2], seed: u64, made: u64, uploaded: bool, on_disk: bool) -> u64 {
    let names = pair.map(|p| p.to_uppercase());
    let stem = format!("{}_{seed}", crate::wording::folder_stem(&names));
    let folder = videos().join(&stem);
    let id = vm.history.record(names.clone(), seed, Some(names[0].clone()), made);
    let title = format!("{} vs {}", pair[0], pair[1]);
    vm.history.set_video(
        id,
        VideoFacts {
            game: bf_core::fightfile::Game::Boxing,
            page: None,
            venue: "main_event".to_string(),
            mood: Some("purple".to_string()),
            folder: Some(folder.clone()),
            winner_hp: Some(4.0),
            t_ko: Some(50.8),
            lead_changes: Some(4),
            tags: vec!["Photo finish".to_string(), "Back and forth".to_string()],
            request: None,
            run: None,
            post_day: None,
        },
    );
    vm.history.set_uploaded(id, uploaded);
    if on_disk {
        let colors = [0, 1].map(|i| {
            vm.roster
                .as_ref()
                .and_then(|r| r.fighters.iter().find(|f| f.name == names[i]).map(|f| f.color))
                .unwrap_or([0x80; 3])
        });
        vm.library.entries.push(LibraryEntry {
            folder: folder.clone(),
            title: title.clone(),
            colors,
            seed: Some(seed),
            modified: made,
            fight_path: Some(folder.join(format!("{stem}.toml"))),
            problem: None,
            post: Some(post_texts(&title)),
            fight: None,
        });
        vm.library.covers.insert(folder, sample::cover(colors));
    }
    id
}

/// The ids of [`to_post`]'s videos: Flute vs Tuba (2 minutes old, for the request Flute vs Tuba asked by three
/// people), Tuba vs Euphonium (yesterday), Alto sax vs Clarinet (uploaded) and Bari sax vs Trumpet (not on disk).
pub struct PostIds {
    pub flute_tuba: u64,
    pub tuba_euphonium: u64,
    pub uploaded: u64,
    pub gone: u64,
}

/// The desk with To post open: two videos to post, newest first (Flute vs Tuba from an autopilot run, to be posted
/// today at 6 PM), one uploaded and one whose folder is gone.
pub fn to_post() -> (ViewModel, PostIds) {
    let mut vm = desk::vm();
    vm.desk.drawer = Some(Drawer::ToPost);
    let uploaded = rendered(&mut vm, ["Alto sax", "Clarinet"], 4410, NOW - 3 * 86_400, true, true);
    let gone = rendered(&mut vm, ["Bari sax", "Trumpet"], 77, NOW - 2 * 86_400, false, false);
    let tuba_euphonium = rendered(&mut vm, ["Tuba", "Euphonium"], 2207, NOW - 86_400, false, true);
    let flute_tuba = rendered(&mut vm, ["Flute", "Tuba"], 890, NOW - 120, false, true);
    let handles = vm.requests.rows[row_of(&vm, "Flute vs Tuba")]
        .asks
        .iter()
        .map(|a| a.handle.clone())
        .collect();
    let mut facts = vm.history.fight(flute_tuba).unwrap().video.clone().unwrap();
    facts.request = Some(RequestLink {
        fight: "Flute vs Tuba".to_string(),
        handles,
        people: 3,
        comment: "Tuba flattens the flute this time".to_string(),
    });
    // an autopilot run's video, Ready to post: its posting day is today (`NOW`'s day)
    facts.run = Some(1);
    facts.post_day = Some(super::autopilot::today());
    vm.history.set_video(flute_tuba, facts);
    let ids = PostIds {
        flute_tuba,
        tuba_euphonium,
        uploaded,
        gone,
    };
    (vm, ids)
}

/// The ids of [`episodes`]' rows.
pub struct EpisodeIds {
    pub flute_tuba: u64,
    pub tuba_euphonium: u64,
    pub uploaded: u64,
    /// The starter's Tuba vs Flute (seed 514), whose folder the Library holds.
    pub old_with_folder: u64,
}

/// Episodes: the 27 episodes from before the app (all uploaded), Flute vs Tuba an hour ago for the request Flute vs
/// Tuba (3 asked, not uploaded), Tuba vs Euphonium yesterday (not uploaded), Alto sax vs Clarinet three days ago
/// (uploaded); the Library holds their folders, a folder for the old Tuba vs Flute (seed 514) and Oboe vs Bassoon
/// (seed 662, two days ago), a folder the history has no row for.
pub fn episodes() -> (ViewModel, EpisodeIds) {
    let mut vm = desk::vm();
    vm.history = crate::store::history::starter();
    let uploaded = rendered(&mut vm, ["Alto sax", "Clarinet"], 4410, NOW - 3 * 86_400, true, true);
    let tuba_euphonium = rendered(&mut vm, ["Tuba", "Euphonium"], 2207, NOW - 86_400, false, true);
    let flute_tuba = rendered(&mut vm, ["Flute", "Tuba"], 890, NOW - 3_600, false, true);
    let handles = vm.requests.rows[row_of(&vm, "Flute vs Tuba")]
        .asks
        .iter()
        .map(|a| a.handle.clone())
        .collect();
    let mut facts = vm.history.fight(flute_tuba).unwrap().video.clone().unwrap();
    facts.request = Some(RequestLink {
        fight: "Flute vs Tuba".to_string(),
        handles,
        people: 3,
        comment: "Tuba flattens the flute this time".to_string(),
    });
    vm.history.set_video(flute_tuba, facts);
    let old_with_folder = 3;
    assert_eq!(
        vm.history.fight(3).map(|f| f.seed),
        Some(Some(514)),
        "the starter's Tuba vs Flute"
    );
    for (title, names, seed, made, fight) in [
        (
            "Tuba vs Flute",
            ["TUBA", "FLUTE"],
            514,
            vm.history.fight(3).unwrap().made,
            false,
        ),
        ("Oboe vs Bassoon", ["OBOE", "BASSOON"], 662, NOW - 2 * 86_400, true),
    ] {
        let names = names.map(str::to_string);
        let stem = format!("{}_{seed}", crate::wording::folder_stem(&names));
        let folder = videos().join(&stem);
        vm.library.entries.push(LibraryEntry {
            folder: folder.clone(),
            title: title.to_string(),
            colors: [[0x80; 3]; 2],
            seed: Some(seed),
            modified: made,
            fight_path: Some(folder.join(format!("{stem}.toml"))),
            problem: None,
            post: Some(post_texts(title)),
            fight: fight.then(|| FolderFight {
                fighters: names.clone(),
                details: crate::model::history::FightDetails {
                    tempo_bpm: 120.0,
                    theme: "big_top".to_string(),
                    handicap: vec![1.0, 1.0],
                    game: bf_core::fightfile::Game::Boxing,
                    dive: None,
                },
                page: None,
                venue: "jazz_club".to_string(),
                mood: None,
            }),
        });
        vm.library.covers.insert(folder, sample::cover([[0x80; 3], [0x60; 3]]));
    }
    let ids = EpisodeIds {
        flute_tuba,
        tuba_euphonium,
        uploaded,
        old_with_folder,
    };
    (vm, ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::requests::{RequestState, state_of};

    #[test]
    fn the_drawer_fixtures_hold_what_they_say() {
        let vm = requests_done();
        let row = |f: &str| &vm.requests.rows[row_of(&vm, f)];
        assert!(matches!(
            state_of(row("Flute vs Tuba"), &vm.history),
            RequestState::Done { .. }
        ));
        assert!(matches!(
            state_of(row("Alto Sax vs Clarinet"), &vm.history),
            RequestState::Made { .. }
        ));
        assert_eq!(requests_open("Flute vs Tuba").requests.selected, Some(4));
        assert!(requests_failed().requests.problem.is_some());
    }
}
