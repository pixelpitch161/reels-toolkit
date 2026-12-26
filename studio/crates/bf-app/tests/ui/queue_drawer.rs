//! The Queue drawer (Task 14): the render queue as today, in a drawer's body (810 wide; 836 tall at the reference
//! window, 736 at the smallest). The desk's keys go through `screens::desk::keys` first, as the app does.

use bf_app::fixtures::recipe;
use bf_app::model::desk::Drawer;
use bf_app::screens::queue_drawer;
use bf_app::state::{Action, QueueAction, ViewModel};
use egui::{Key, Ui};
use egui_kittest::kittest::Queryable as _;

use crate::common::gpu;
use crate::recipe::{DRAWER, DRAWER_MIN, has, slot_harness};

/// The drawer's body while the Queue drawer is open, nothing otherwise (the desk frame's part).
fn drawer(ui: &mut Ui, vm: &ViewModel, out: &mut Vec<Action>) {
    if vm.desk.drawer == Some(Drawer::Queue) {
        queue_drawer::show(ui, vm, out);
    }
}

#[test]
fn q_opens_the_queue_with_its_controls() {
    let _gpu = gpu();
    for size in [DRAWER, DRAWER_MIN] {
        let mut harness = slot_harness(size, recipe::queue(), drawer);
        harness.run();
        assert!(!has(&harness, "Pause queue"), "closed");
        harness.key_press(Key::Q);
        harness.run();
        assert_eq!(harness.state().state.vm.desk.drawer, Some(Drawer::Queue));
        for name in [
            "Queue",
            "Pause queue",
            "Tuba vs Bass drum",
            "Alto sax vs Tenor sax",
            "Oboe vs Bassoon",
        ] {
            assert!(
                harness.query_all_by_label_contains(name).next().is_some(),
                "{name} at {size:?}"
            );
        }
        harness.get_by_label("Pause queue").click();
        harness.run();
        assert!(harness.state().log.contains(&Action::Queue(QueueAction::Pause)));
        assert!(has(&harness, "Resume queue"), "paused, it offers resume");
        harness.key_press(Key::Q);
        harness.run();
        assert_eq!(harness.state().state.vm.desk.drawer, None, "Q closes it again");
    }
}

#[test]
fn check_lines_wrap() {
    let _gpu = gpu();
    let mut vm = recipe::queue();
    vm.desk.drawer = Some(Drawer::Queue);
    let mut harness = slot_harness(DRAWER_MIN, vm, drawer);
    harness.run();
    let note = harness.get_by_label(recipe::LONG_NOTE);
    let rect = note.rect();
    assert!(rect.max.x <= DRAWER_MIN.0, "inside the check list: {rect:?}");
    assert!(rect.height() > 24.0, "the note takes more than one line: {rect:?}");
    // the line after it starts below the whole note
    let next = harness.get_by_label("Fighters above the music").rect();
    assert!(next.min.y >= rect.max.y, "{next:?} under {rect:?}");
}
