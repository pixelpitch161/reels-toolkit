//! State tests of the desk frame and the timeline (Tasks 8 and 11).

use super::tests::*;
use super::*;
use crate::model::take::{TransportAction, TransportView};
use crate::seam::sample;

/// Only a take whose sound brought the lanes' own sounds can play one alone; one opened again after a newer take has
/// the mix only (`engine/takes.rs` keeps the newest take's).
#[test]
fn a_lane_is_heard_alone_only_when_its_sound_came() {
    let mut s = ready();
    let sound = |take, stems: Vec<(String, std::sync::Arc<[[f32; 2]]>)>| Event::TakeSound {
        take,
        audio: crate::model::take::AudioTake { stems, ..quiet() },
        music: sample::music(),
    };
    let take = take_of(&s.dispatch(Action::SelectSeed(18433)));
    s.apply(picture(take, sample::story(18433)));
    assert!(!s.vm.take.lanes_alone, "no sound yet");
    s.apply(sound(
        take,
        vec![("Flute".to_string(), std::sync::Arc::from(vec![[0.0; 2]; 4]))],
    ));
    assert!(s.vm.take.lanes_alone);
    let take = take_of(&s.dispatch(Action::SelectSeed(5627)));
    assert!(!s.vm.take.lanes_alone, "another take");
    s.apply(picture(take, sample::story(5627)));
    s.apply(sound(take, Vec::new()));
    assert!(!s.vm.take.lanes_alone, "the mix only");
}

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
