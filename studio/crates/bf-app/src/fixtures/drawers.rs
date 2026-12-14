//! View models of the Requests drawer, To post and Episodes (Tasks 12, 13 and 15).
//!
//! Every handle here is an invented sample (`fixtures::requests::SAMPLE`), never a real commenter's.

use super::desk;
use crate::model::desk::Drawer;
use crate::model::history::{History, RequestLink, VideoFacts};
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
