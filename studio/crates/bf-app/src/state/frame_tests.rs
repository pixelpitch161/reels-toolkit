//! State tests of the desk frame and the timeline (Tasks 8 and 11).

use super::tests::*;
use super::*;
use crate::model::take::{TransportAction, TransportView};
use crate::seam::sample;

#[test]
fn a_new_take_ends_the_solo() {
    let mut s = ready();
    let take = take_of(&s.dispatch(Action::SelectSeed(18433)));
    s.apply(picture(take, sample::story(18433)));
    let fx = s.dispatch(Action::Transport(TransportAction::Solo(Some("Flute".to_string()))));
    assert!(
        fx.iter().any(|e| matches!(
            e,
            Effect::Player(PlayerCmd::Transport(TransportAction::Solo(Some(lane)))) if lane == "Flute"
        )),
        "{fx:?}"
    );
    s.player_view(
        TransportView {
            solo: Some("Flute".to_string()),
            ..s.vm.transport.clone()
        },
        None,
    );
    let take = take_of(&s.dispatch(Action::SelectSeed(5627)));
    s.apply(picture(take, sample::story(5627)));
    assert_eq!(s.vm.transport.solo, None);
}
