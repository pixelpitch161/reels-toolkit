//! The To post drawer and the post panel (Task 13), drawn in a harness the size of the drawer's body.

use bf_app::fixtures::drawers::{self, PostIds};
use bf_app::model::requests::{RequestState, state_of};
use bf_app::screens::post;
use bf_app::seam::Command;
use bf_app::state::Action;
use bf_app::state::post::{PostCopy, to_post};
use egui::accesskit::{Role, Toggled};
use egui::{OutputCommand, Rect};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::gpu;
use crate::requests::{BODY, BODY_MIN, Slot, slot_harness};

fn drawer<'a>(size: (f32, f32)) -> (Harness<'a, Slot>, PostIds) {
    let (vm, ids) = drawers::to_post();
    (slot_harness(size, vm, post::show), ids)
}

fn has(harness: &Harness<'_, Slot>, text: &str) -> bool {
    harness.query_all_by_label(text).next().is_some()
}

/// The buttons named `label`, top to bottom.
fn buttons(harness: &Harness<'_, Slot>, label: &str) -> Vec<Rect> {
    let mut rects: Vec<Rect> = harness
        .query_all_by_label(label)
        .filter(|n| n.accesskit_node().role() == Role::Button)
        .map(|n| n.rect())
        .collect();
    rects.sort_by(|a, b| a.min.y.total_cmp(&b.min.y));
    rects
}

/// Clicks at `at` and returns the text copied in the frames that follow.
fn click_and_copy(harness: &mut Harness<'_, Slot>, at: egui::Pos2) -> Option<String> {
    harness.hover_at(at);
    harness.step();
    harness.drag_at(at);
    harness.step();
    // the release alone (`drop_at` also sends the pointer away, a second frame whose output would hide the copy)
    harness.event(egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    harness.step();
    let copied = harness.output().platform_output.commands.iter().find_map(|c| match c {
        OutputCommand::CopyText(text) => Some(text.clone()),
        _ => None,
    });
    harness.run();
    copied
}

#[test]
fn to_post_lists_unticked_videos_newest_first() {
    let _gpu = gpu();
    let (harness, _) = drawer(BODY);
    assert!(has(&harness, "To post"));
    assert!(has(&harness, "2 videos not marked uploaded yet"));
    let mut items: Vec<(String, f32)> = harness
        .query_all_by_role(Role::Button)
        .filter_map(|n| {
            let l = n.accesskit_node().label()?;
            l.ends_with(", to post").then(|| (l, n.rect().min.y))
        })
        .collect();
    items.sort_by(|a, b| a.1.total_cmp(&b.1));
    let items: Vec<String> = items.into_iter().map(|i| i.0).collect();
    assert_eq!(items, ["Flute vs Tuba, to post", "Tuba vs Euphonium, to post"]);
    // the run's video shows its posting day where the others say when they rendered
    assert!(has(&harness, "Post today, 6 PM") && has(&harness, "Rendered 1 day ago"));
    // the newest is open in the panel
    assert!(has(&harness, "flute_vs_tuba_890"));
    assert_eq!(harness.unnamed_widgets(), Vec::<String>::new());
}

#[test]
fn copy_caption_copies_and_shows_the_file() {
    let _gpu = gpu();
    let (mut harness, ids) = drawer(BODY);
    let captions = buttons(&harness, "Copy caption");
    assert_eq!(captions.len(), 2, "Instagram, then TikTok");
    let copied = click_and_copy(&mut harness, captions[0].center());
    let texts = drawers::post_texts("Flute vs Tuba");
    assert_eq!(copied.as_deref(), Some(texts.instagram.as_str()));
    assert_eq!(
        harness.state().log,
        [Action::PostCopied {
            id: ids.flute_tuba,
            what: PostCopy::Instagram
        }]
    );
    assert!(has(&harness, "Copied"));
    // the state shows the video file
    let file = drawers::videos()
        .join("flute_vs_tuba_890")
        .join("flute_vs_tuba_890.mp4");
    let fx = harness.state_mut().state.dispatch(Action::ShowPostFile(ids.flute_tuba));
    assert!(fx.iter().any(|e| matches!(e,
        bf_app::state::Effect::Send(Command::RevealFile { path }) if *path == file)));
    // YouTube's two boxes
    let title = buttons(&harness, "Copy title")[0];
    assert_eq!(
        click_and_copy(&mut harness, title.center()).as_deref(),
        Some(texts.youtube_title.as_str())
    );
    let description = buttons(&harness, "Copy description")[0];
    assert_eq!(
        click_and_copy(&mut harness, description.center()).as_deref(),
        Some(texts.youtube_description.as_str())
    );
    let tiktok = buttons(&harness, "Copy caption")[1];
    assert_eq!(
        click_and_copy(&mut harness, tiktok.center()).as_deref(),
        Some(texts.tiktok.as_str())
    );
    harness.get_by_label("Tuba vs Euphonium, to post").click();
    harness.run();
    assert_eq!(
        harness.state().log.last(),
        Some(&Action::SelectPost(ids.tuba_euphonium))
    );
    assert!(has(&harness, "tuba_vs_euphonium_2207"));
    assert_eq!(buttons(&harness, "Show file").len(), 3);
}

#[test]
fn ticking_uploaded_takes_it_off_to_post_and_makes_the_request_done() {
    let _gpu = gpu();
    let (mut harness, ids) = drawer(BODY);
    let tick = harness.get_by_role_and_label(Role::CheckBox, post::UPLOADED);
    assert_eq!(tick.accesskit_node().role(), Role::CheckBox);
    assert_eq!(tick.accesskit_node().toggled(), Some(Toggled::False));
    tick.click();
    harness.run();
    assert_eq!(
        harness.state().log,
        [Action::SetUploaded {
            id: ids.flute_tuba,
            uploaded: true
        }]
    );
    let vm = &harness.state().state.vm;
    assert_eq!(to_post(&vm.history, &vm.library.entries), [ids.tuba_euphonium]);
    let row = &vm.requests.rows[drawers::row_of(vm, "Flute vs Tuba")];
    assert!(matches!(state_of(row, &vm.history), RequestState::Done { .. }));
    assert!(has(&harness, "1 video not marked uploaded yet"));
    assert!(has(&harness, "tuba_vs_euphonium_2207"), "the next video is shown");
}

#[test]
fn replies_name_each_handle() {
    let _gpu = gpu();
    let (mut harness, ids) = drawer(BODY);
    assert!(has(&harness, "Tell the people who asked"));
    for handle in ["@sample_tubatime", "@sample_windy", "@sample_oompah"] {
        assert!(
            has(&harness, &format!("{handle} your Flute vs Tuba rematch is up!")),
            "{handle}"
        );
    }
    let copies = buttons(&harness, "Copy reply");
    assert_eq!(copies.len(), 3);
    assert_eq!(
        click_and_copy(&mut harness, copies[1].center()).as_deref(),
        Some("@sample_windy your Flute vs Tuba rematch is up!")
    );
    assert_eq!(
        harness.state().log,
        [Action::PostCopied {
            id: ids.flute_tuba,
            what: PostCopy::Reply(1)
        }]
    );
    assert!(has(&harness, post::POST_YOURSELF));
    // the next request and N
    assert!(has(&harness, "Next request:"));
    assert!(
        has(&harness, "Flute vs French Horn"),
        "the first open request that is not Can't make"
    );
    harness.get_by_label("Start it").click();
    harness.run();
    assert_eq!(harness.state().log.last(), Some(&Action::NextRequest));
    // the other video: nobody asked
    let (mut harness, ids) = drawer(BODY);
    harness
        .state_mut()
        .state
        .dispatch(Action::SelectPost(ids.tuba_euphonium));
    harness.run();
    assert!(has(&harness, post::NOBODY_ASKED));
}

#[test]
fn every_control_is_reachable_at_the_smallest_window() {
    let _gpu = gpu();
    let (harness, _) = drawer(BODY_MIN);
    let start = harness.get_by_label("Start it").rect();
    assert!(start.max.y <= BODY_MIN.1 && start.max.x <= BODY_MIN.0, "{start:?}");
}

#[test]
fn nothing_to_post_says_so() {
    let _gpu = gpu();
    let mut vm = drawers::requests();
    vm.desk.drawer = Some(bf_app::model::desk::Drawer::ToPost);
    let harness = slot_harness(BODY, vm, post::show);
    assert!(has(&harness, post::EMPTY));
    assert!(has(&harness, "0 videos not marked uploaded yet"));
}

#[test]
fn to_post_shows_posting_days() {
    let _gpu = gpu();
    let (harness, _) = drawer(BODY);
    assert!(
        has(&harness, "Post today, 6 PM"),
        "Flute vs Tuba's day, at the rules' hour"
    );
    assert!(!has(&harness, "Rendered 2 minutes ago"), "the day is under it instead");
    // the rules' hour, and a day that has passed
    let (mut vm, ids) = drawers::to_post();
    vm.autopilot.book.rules.post.hour = 20;
    let today = bf_app::fixtures::autopilot::today();
    let mut facts = vm.history.fight(ids.tuba_euphonium).unwrap().video.clone().unwrap();
    facts.post_day = today.checked_sub_days(chrono::Days::new(1));
    vm.history.set_video(ids.tuba_euphonium, facts);
    let harness = slot_harness(BODY, vm, post::show);
    assert!(has(&harness, "Post today, 8 PM"));
    let due = bf_app::model::autopilot::post_words(today - chrono::Days::new(1), 20, today);
    assert!(due.starts_with("Was due "), "{due}");
    assert!(has(&harness, &due));
}

#[test]
fn post_drawer_matches() {
    let _gpu = gpu();
    let (mut harness, _) = drawer(BODY);
    harness.snapshot("post_drawer_810x836");
}
