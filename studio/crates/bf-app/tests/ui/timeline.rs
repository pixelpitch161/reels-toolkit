//! The stage column (the preview and its caption) and the story timeline (the transport row, the lanes, the
//! playhead, scrubbing and the keys).

use std::sync::Arc;

use bf_app::app::BfApp;
use bf_app::fixtures::base;
use bf_app::fixtures::desk as fixture;
use bf_app::model::View;
use bf_app::model::desk::RecipeRow;
use bf_app::model::story::AbilityMark;
use bf_app::model::story::highlights;
use bf_app::model::take::{Frame, SoundState, TransportAction};
use bf_app::screens::{stage, timeline};
use bf_app::seam::sample;
use bf_app::state::{Action, ViewModel};
use bf_app::theme::{FAINT, ON_LIGHT, TEXT, TEXT_STRONG};
use bf_app::widgets::{fields, ribbon};
use egui::accesskit::Role;
use egui::accesskit::Toggled;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, pos2};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use egui_kittest::{Harness, SnapshotResults};

use crate::common::{MIN, REF, app_harness, gpu, pixels, widget_harness};
use crate::desk::{Desk, harness as desk_harness, layout as desk_layout};

const EMPTY: &str = "The fight's story appears here once you pick a seed.";
const TITLE_CARD: &str = "Title card, also saved as the cover image";
const ABILITIES: [&str; 5] = [
    "Flutter tongue",
    "Sad trombone",
    "Power slide",
    "Snake dance",
    "Pedal tone",
];

/// At the reference size the app shows the desk, whose timeline is 330 to 1440, 696 to 876: the lanes start after
/// the 120 wide name column and fill the rest of it.
const LANES_LEFT: f32 = 450.0;
const LANES_W: f32 = 990.0;
/// Under the timeline's 1 px top line the transport row is 30 tall, then Highlights (28 tall), and the story's
/// three lanes (30, 61 and 30 tall) from 755.
const STORY_TOP: f32 = 755.0;
/// A y inside each of the three lanes.
const LANE_YS: [u32; 3] = [770, 815, 861];
/// A y in the lead ribbon's lane.
const LEADS_Y: f32 = 815.0;

/// The point on the lead ribbon at `t` seconds.
fn on_lanes(t: f32) -> Pos2 {
    pos2(ribbon::x_of(t, LANES_LEFT, LANES_W), LEADS_Y)
}

/// The app showing `vm` as it is.
fn showing<'a>(size: (f32, f32), vm: ViewModel) -> Harness<'a, BfApp> {
    app_harness(size, move |cc| BfApp::showing(cc, vm))
}

/// A plain picture of one colour, 360 x 640.
fn plain(value: u8) -> Frame {
    Frame {
        w: 360,
        h: 640,
        rgb: Arc::from(vec![value; 360 * 640 * 3]),
    }
}

/// The transport actions logged so far.
fn transport(harness: &Harness<'_, BfApp>) -> Vec<TransportAction> {
    harness
        .state()
        .log
        .iter()
        .filter_map(|a| match a {
            Action::Transport(t) => Some(t.clone()),
            _ => None,
        })
        .collect()
}

fn press(harness: &Harness<'_, BfApp>, at: Pos2) {
    harness.event(Event::PointerMoved(at));
    harness.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
}

fn release(harness: &Harness<'_, BfApp>, at: Pos2) {
    harness.event(Event::PointerMoved(at));
    harness.event(Event::PointerButton {
        pos: at,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
}

fn is_disabled(harness: &Harness<'_, BfApp>, label: &str) -> bool {
    harness.get_by_label(label).accesskit_node().is_disabled()
}

/// The time a scrub action carries, if it is one.
fn scrub_time(action: &TransportAction) -> Option<f32> {
    match action {
        TransportAction::ScrubTo(t) => Some(*t),
        _ => None,
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Before a seed is picked
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn the_empty_state_says_what_to_do() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::vm());
    harness.run();
    assert!(harness.query_by_label(EMPTY).is_some());
    for label in ["Play", "Loop", "Safe zone"] {
        assert!(is_disabled(&harness, label), "{label} is disabled");
    }
    assert!(harness.query_by_label("0:00.00 / 1:01.00").is_some());
    assert!(
        harness.query_by_label("Story timeline").is_none(),
        "nothing to scrub yet"
    );
    harness.get_by_label("Play").click();
    harness.get_by_label("Loop").click();
    harness.run();
    assert!(harness.state().log.is_empty(), "disabled controls do nothing");
}

#[test]
fn the_title_card_caption() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::vm());
    harness.run();
    let caption = harness.get_by_label(TITLE_CARD).rect();
    let stage = harness.state().layout.stage;
    assert!(stage.contains_rect(caption), "{caption:?} inside {stage:?}");
}

#[test]
fn the_caption_follows_the_take() {
    let vm = base::vm();
    assert_eq!(stage::caption(&vm), TITLE_CARD);

    let mut loading = base::vm();
    loading.draft.seed = Some(5627);
    loading.take.loading = true;
    assert_eq!(stage::caption(&loading), "Drawing seed 5627");

    let mut failed = base::with_take();
    failed.take.story = None;
    failed.take.problem = Some("This seed could not be fought.".to_string());
    assert_eq!(stage::caption(&failed), "This seed could not be fought.");

    let mut take = base::with_take();
    assert_eq!(stage::caption(&take), "Seed 18433, the real picture and sound");
    take.view = View::Episodes;
    assert_eq!(stage::caption(&take), "Seed 18433, the real picture and sound");
}

#[test]
fn space_does_nothing_without_a_take() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::vm());
    harness.run();
    for key in [Key::Space, Key::ArrowLeft, Key::ArrowRight] {
        harness.key_press(key);
        harness.run();
    }
    assert!(harness.state().log.is_empty(), "{:?}", harness.state().log);
}

// ---------------------------------------------------------------------------------------------------------------
// With a take
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn the_time_reads_the_frame() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    assert!(harness.query_by_label("0:31.40 / 1:01.00").is_some());
    assert!(!is_disabled(&harness, "Play"));
    assert!(
        harness.query_by_label("Drag anywhere on the story to scrub").is_none(),
        "the shell's hint is gone"
    );
    let node = harness.get_by_label("Story timeline");
    assert_eq!(node.accesskit_node().role(), Role::Slider);
    let value = node.accesskit_node().numeric_value().expect("a value in seconds");
    assert!((value - 31.4).abs() < 1e-3, "{value}");
}

#[test]
fn the_sound_says_when_it_is_not_ready() {
    let _gpu = gpu();
    let building = "Building the sound";
    let silent = "No sound device was found, so the preview is silent.";
    let mut harness = showing(REF, base::with_take());
    harness.run();
    assert!(harness.query_by_label(building).is_none());
    assert!(harness.query_by_label(silent).is_none());
    drop(harness);
    for (sound, line) in [(SoundState::Building, building), (SoundState::NoDevice, silent)] {
        let mut vm = base::with_take();
        vm.transport.sound = sound;
        vm.status = String::new();
        let mut harness = showing(REF, vm);
        harness.run();
        assert!(harness.query_by_label(line).is_some(), "{sound:?}");
    }
}

#[test]
fn the_lanes_are_named() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    for name in ["Flute", "Who leads", "Trombone"] {
        let in_names = harness
            .query_all_by_label(name)
            .any(|n| n.rect().max.x <= LANES_LEFT && n.rect().min.y >= STORY_TOP);
        assert!(in_names, "{name} names a lane");
    }
    for name in ABILITIES {
        assert!(harness.query_by_label(name).is_some(), "{name}");
    }
    let snake = harness.get_by_label("Snake dance").rect();
    let want = ribbon::x_of(30.62, LANES_LEFT, LANES_W) + 7.0;
    assert!((snake.min.x - want).abs() <= 2.0, "{} against {want}", snake.min.x);
    assert!(snake.max.y <= STORY_TOP + 30.0, "Flute's ability is in the top lane");
    let pedal = harness.get_by_label("Pedal tone").rect();
    assert!(
        pedal.min.y >= STORY_TOP + 91.0,
        "Trombone's ability is in the bottom lane"
    );
    assert!(
        harness.query_by_label("K.O. window").is_none(),
        "the desk does not name the shell's K.O. window"
    );
}

#[test]
fn the_playhead_is_at_the_frame() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    let x = ribbon::x_of(31.4, LANES_LEFT, LANES_W) as u32;
    let at: Vec<(u32, u32)> = LANE_YS.iter().map(|&y| (x, y)).collect();
    let white = [TEXT_STRONG.r(), TEXT_STRONG.g(), TEXT_STRONG.b()];
    for (got, y) in pixels(&mut harness, &at).into_iter().zip(LANE_YS) {
        assert_eq!(got, white, "the playhead at ({x}, {y})");
    }
    // One pixel wide: the columns beside it are not white in the top lane.
    let beside = pixels(&mut harness, &[(x - 2, LANE_YS[0]), (x + 2, LANE_YS[0])]);
    assert!(beside.iter().all(|&p| p != white), "{beside:?}");
}

#[test]
fn clicking_the_story_scrubs() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    let at = on_lanes(30.5);
    press(&harness, at);
    harness.run();
    release(&harness, at);
    harness.run();
    let log = transport(&harness);
    assert_eq!(log.len(), 2, "{log:?}");
    let t = scrub_time(&log[0]).expect("a scrub");
    assert!((t - 30.5).abs() < 0.05, "{t}");
    assert_eq!(log[1], TransportAction::ScrubEnd);

    // A press and its release in the same frame is a scrub too.
    press(&harness, at);
    release(&harness, at);
    harness.run();
    let log = transport(&harness);
    assert_eq!(log.len(), 4, "{log:?}");
    assert!(scrub_time(&log[2]).is_some_and(|t| (t - 30.5).abs() < 0.05));
    assert_eq!(log[3], TransportAction::ScrubEnd);
}

#[test]
fn dragging_scrubs_while_it_moves_and_ends_once_outside() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    press(&harness, on_lanes(30.5));
    harness.run();
    harness.event(Event::PointerMoved(on_lanes(40.0)));
    harness.run();
    // Held still: no new scrub.
    harness.run();
    // Out of the window's top half and released there: the scrub ends, kept inside the take.
    harness.event(Event::PointerMoved(pos2(-50.0, 400.0)));
    harness.run();
    release(&harness, pos2(-50.0, 400.0));
    harness.run();
    harness.run();
    let log = transport(&harness);
    let times: Vec<f32> = log.iter().filter_map(scrub_time).collect();
    assert_eq!(times.len(), 3, "{log:?}");
    assert!((times[0] - 30.5).abs() < 0.05);
    let want = 40.0;
    assert!((times[1] - want).abs() < 0.05, "{} against {want}", times[1]);
    assert_eq!(times[2], 0.0, "left of the lanes is the start");
    assert_eq!(log.last(), Some(&TransportAction::ScrubEnd));
    assert_eq!(log.iter().filter(|a| **a == TransportAction::ScrubEnd).count(), 1);
}

#[test]
fn losing_the_window_ends_a_scrub() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    let at = on_lanes(30.5);
    press(&harness, at);
    harness.run();
    harness.input_mut().focused = false;
    harness.event(Event::WindowFocused(false));
    harness.run();
    let ended = transport(&harness);
    assert_eq!(ended.last(), Some(&TransportAction::ScrubEnd), "{ended:?}");
    // Back in the window with the button still held: no scrub starts by itself, and the release ends nothing more.
    harness.input_mut().focused = true;
    harness.event(Event::WindowFocused(true));
    harness.run();
    harness.event(Event::PointerMoved(on_lanes(40.0)));
    harness.run();
    release(&harness, on_lanes(40.0));
    harness.run();
    assert_eq!(transport(&harness), ended);
}

#[test]
fn space_plays_and_pauses() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(transport(&harness), vec![TransportAction::PlayPause]);
    harness.get_by_label("Play").click();
    harness.run();
    assert_eq!(
        transport(&harness),
        vec![TransportAction::PlayPause, TransportAction::PlayPause]
    );
}

#[test]
fn the_button_says_pause_while_playing() {
    let _gpu = gpu();
    let mut vm = base::with_take();
    vm.transport.playing = true;
    let mut harness = showing(REF, vm);
    harness.run();
    assert!(harness.query_by_label("Pause").is_some());
    assert!(harness.query_by_label("Play").is_none());
}

#[test]
fn arrows_step_a_frame() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    harness.key_press(Key::ArrowLeft);
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    // Ctrl and an arrow is not a step.
    harness.key_press_modifiers(Modifiers::CTRL, Key::ArrowRight);
    harness.run();
    assert_eq!(
        transport(&harness),
        vec![TransportAction::Step(-1), TransportAction::Step(1)]
    );
    // With the story timeline itself focused the arrows still step, and the keyboard stays on it.
    harness.get_by_label("Story timeline").focus();
    harness.run();
    harness.key_press(Key::ArrowRight);
    harness.run();
    assert_eq!(transport(&harness).last(), Some(&TransportAction::Step(1)));
    assert!(harness.get_by_label("Story timeline").is_focused());
}

#[test]
fn the_keys_leave_a_text_field_alone() {
    let _gpu = gpu();
    let vm = base::with_take();
    let mut text = String::new();
    let mut out = Vec::new();
    let mut harness = widget_harness((1440.0, 200.0), |ui| {
        fields::text_line(ui, "Caption", &mut text, "Write a caption", 200.0);
        timeline::show(ui, &vm, &mut out);
    });
    harness.run();
    harness.get_by_label("Caption").click();
    harness.run();
    harness.key_press(Key::Space);
    harness.event(Event::Text(" ".to_string()));
    harness.key_press(Key::ArrowLeft);
    harness.key_press(Key::Num3);
    harness.run();
    drop(harness);
    assert!(out.is_empty(), "{out:?}");
    assert_eq!(text, " ");
}

#[test]
fn space_presses_a_focused_button_and_nothing_else() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    harness.get_by_label("Loop").focus();
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(
        transport(&harness),
        vec![TransportAction::SetLoop(false)],
        "Space pressed Loop, and did not also play"
    );
}

#[test]
fn loop_and_safe_zone_toggle() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    let node = harness.get_by_label("Loop");
    assert_eq!(node.accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    let rect = node.rect();
    // Loop is on: inverted, with its label in ON_LIGHT glyph pixels inside the fill.
    let at: Vec<(u32, u32)> = (rect.min.x as u32 + 8..rect.max.x as u32 - 8)
        .flat_map(|x| (rect.min.y as u32 + 6..rect.max.y as u32 - 6).map(move |y| (x, y)))
        .collect();
    let dark = [ON_LIGHT.r(), ON_LIGHT.g(), ON_LIGHT.b()];
    assert!(pixels(&mut harness, &at).contains(&dark), "ON_LIGHT glyphs on the fill");
    harness.get_by_label("Loop").click();
    harness.run();
    harness.get_by_label("Safe zone").click();
    harness.run();
    assert_eq!(
        transport(&harness),
        vec![TransportAction::SetLoop(false), TransportAction::SetSafeZone(true)]
    );
}

#[test]
fn the_story_timeline_shows_its_focus() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    // The ring and its gap take the 4 px just inside the lanes, so no clip cuts them; this pixel is left of FIGHT!,
    // in the upper half of the ribbon lane: plain panel until the ring is drawn there.
    let ring = (LANES_LEFT as u32 + 1, 800);
    let white = [TEXT_STRONG.r(), TEXT_STRONG.g(), TEXT_STRONG.b()];
    assert_ne!(pixels(&mut harness, &[ring])[0], white);
    harness.get_by_label("Story timeline").focus();
    harness.run();
    assert_eq!(pixels(&mut harness, &[ring])[0], white, "the ring is inside the lanes");
}

// ---------------------------------------------------------------------------------------------------------------
// The preview
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn the_preview_is_338x600_at_the_reference_size() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.state_mut().show_frame(plain(255));
    harness.run();
    let preview = harness.get_by_label("Preview").rect();
    assert!((preview.width() - 338.0).abs() <= 1.0, "{preview:?}");
    assert_eq!(preview.height(), 600.0);
    let stage = harness.state().layout.stage;
    assert!(stage.contains_rect(preview));
    assert!((preview.center().x - stage.center().x).abs() <= 0.5, "centred");
    let caption = harness.get_by_label("Seed 18433, the real picture and sound").rect();
    assert!(
        caption.min.y >= preview.max.y + 8.0 - 0.5,
        "8 below the picture: {caption:?}"
    );
    assert!(stage.contains_rect(caption));
}

#[test]
fn it_fits_at_the_minimum_size() {
    let _gpu = gpu();
    let mut harness = showing(MIN, base::with_take());
    harness.state_mut().show_frame(plain(255));
    harness.run();
    let preview = harness.get_by_label("Preview").rect();
    // The desk's stage at 1280 x 800: 500 tall, 9:16.
    assert_eq!(preview.height(), 500.0);
    assert!((preview.width() - 281.0).abs() <= 1.0, "{preview:?}");
    let layout = harness.state().layout;
    assert!(layout.stage.contains_rect(preview), "{preview:?} in {:?}", layout.stage);
    let caption = harness.get_by_label("Seed 18433, the real picture and sound").rect();
    assert!(layout.stage.contains_rect(caption), "{caption:?}");
    // The whole transport row can still be reached.
    for label in ["Play", "Loop", "Safe zone", "Story timeline"] {
        let r = harness.get_by_label(label).rect();
        assert!(layout.timeline.contains_rect(r), "{label} at {r:?}");
    }
}

#[test]
fn no_picture_draws_the_empty_stage() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    assert!(harness.query_by_label("Preview").is_none());
    let stage = harness.state().layout.stage;
    let middle = (stage.center().x as u32, stage.center().y as u32);
    assert_eq!(pixels(&mut harness, &[middle])[0], [0x2b, 0x2b, 0x2b], "STAGE");
}

#[test]
fn the_safe_zone_shades_the_outside() {
    let _gpu = gpu();
    let mut vm = base::with_take();
    vm.transport.safe_zone = true;
    let mut harness = showing(REF, vm);
    harness.state_mut().show_frame(plain(255));
    harness.run();
    let preview = harness.get_by_label("Preview").rect();
    let internal = |x: f32, y: f32| ((preview.min.x + x) as u32, (preview.min.y + y) as u32);
    let got = pixels(
        &mut harness,
        &[internal(10.0, 10.0), internal(180.0, 300.0), internal(320.0, 400.0)],
    );
    assert!(got[0].iter().all(|&c| c < 200), "outside is shaded: {:?}", got[0]);
    assert_eq!(got[1], [255; 3], "inside is not");
    assert!(
        got[2].iter().all(|&c| c < 200),
        "the buttons' corner is shaded: {:?}",
        got[2]
    );
    drop(harness);

    let mut harness = showing(REF, base::with_take());
    harness.state_mut().show_frame(plain(255));
    harness.run();
    let preview = harness.get_by_label("Preview").rect();
    let corner = ((preview.min.x + 10.0) as u32, (preview.min.y + 10.0) as u32);
    assert_eq!(
        pixels(&mut harness, &[corner])[0],
        [255; 3],
        "the toggle off shades nothing"
    );
}

#[test]
fn nothing_is_unnamed() {
    let _gpu = gpu();
    for vm in [base::vm(), base::with_take()] {
        let mut harness = showing(REF, vm);
        harness.state_mut().show_frame(plain(255));
        harness.run();
        assert_eq!(harness.unnamed_widgets(), Vec::<String>::new());
    }
}

#[test]
fn the_timeline_matches() {
    let _gpu = gpu();
    // The shell's empty timeline picture is retired with the shell (Task 16); the desk pictures it in desk_*.
    let mut results = SnapshotResults::new();
    // The story on the desk (Task 11): the stage and the desk's timeline; the regions other lanes draw are masked.
    let mut harness = desk_harness(REF, fixture::with_take());
    let frame = sample::frames(harness.state().state.vm.colors()).draw(942);
    harness.state_mut().picture = Some(frame);
    harness.run();
    harness.run();
    let l = desk_layout(&harness);
    for region in [l.toolbar, l.recipe, l.right, l.status] {
        harness.mask(region);
    }
    harness.snapshot("timeline_story");
    results.extend_harness(&mut harness);
    drop(harness);
    results.unwrap();
}

// ---------------------------------------------------------------------------------------------------------------
// The desk's timeline (Task 11): Highlights, the music lanes, Theatre
// ---------------------------------------------------------------------------------------------------------------

/// On the desk at the reference size: the timeline is 330 to 1440, 696 to 876; its lanes start 120 into it, and
/// the story under the 1 px line and the 30 tall transport row starts at 727, the Highlights lane first (28 tall).
const DESK_LANES_LEFT: f32 = 450.0;
const DESK_LANES_W: f32 = 990.0;
const DESK_STORY_TOP: f32 = 727.0;
const HIGHLIGHTS_MID: u32 = 741;

#[test]
fn the_highlights_lane_matches_the_moments() {
    let _gpu = gpu();
    let vm = fixture::with_take();
    let story = vm.take.story.clone().expect("a story");
    let moments = highlights(&story);
    assert!(moments.len() >= 2, "{moments:?}");
    let playhead = ribbon::x_of(31.4, DESK_LANES_LEFT, DESK_LANES_W);
    let x = |t: f32| ribbon::x_of(t, DESK_LANES_LEFT, DESK_LANES_W);
    // Where a bar must be (the middle of each moment) and where none may be (the middle of each gap of 1 s or more),
    // away from the playhead.
    let bars: Vec<u32> = moments
        .iter()
        .map(|&(a, b)| x((a + b) / 2.0))
        .filter(|m| (m - playhead).abs() > 3.0)
        .map(|m| m as u32)
        .collect();
    let gaps: Vec<u32> = moments
        .windows(2)
        .filter(|w| w[1].0 - w[0].1 >= 1.0)
        .map(|w| x((w[0].1 + w[1].0) / 2.0))
        .filter(|m| (m - playhead).abs() > 3.0)
        .map(|m| m as u32)
        .collect();
    assert!(!bars.is_empty() && !gaps.is_empty());

    for on in [false, true] {
        let mut vm = vm.clone();
        vm.transport.highlights = on;
        let mut harness = desk_harness(REF, vm);
        harness.run();
        assert_eq!(desk_layout(&harness).timeline.min.y + 31.0, DESK_STORY_TOP);
        let name = harness
            .query_all_by_label("Highlights")
            .find(|n| n.rect().max.x <= DESK_LANES_LEFT && n.rect().min.y >= DESK_STORY_TOP)
            .expect("the lane is named");
        assert!(name.rect().max.y <= DESK_STORY_TOP + 28.0);
        let bar = if on { TEXT } else { FAINT };
        let at: Vec<(u32, u32)> = bars.iter().chain(&gaps).map(|&x| (x, HIGHLIGHTS_MID)).collect();
        let seen = pixels(&mut harness, &at);
        let want = [bar.r(), bar.g(), bar.b()];
        for (i, (px, at)) in seen.iter().zip(&at).enumerate() {
            if i < bars.len() {
                assert_eq!(*px, want, "a bar at {at:?}");
            } else {
                assert_ne!(*px, want, "no bar at {at:?}");
            }
        }
        // The transport says what Highlights play while they are on.
        let length: f32 = moments.iter().map(|(a, b)| b - a).sum();
        let line = format!(
            "Highlights: {} moments, {:.1} s of {:.1} s",
            moments.len(),
            length,
            story.t_ko.expect("a K.O.")
        );
        assert_eq!(harness.query_by_label(&line).is_some(), on, "{line}");
        assert_eq!(
            harness
                .query_all_by_label("Highlights")
                .find(|n| n.accesskit_node().role() == Role::Button)
                .expect("the Highlights button")
                .accesskit_node()
                .toggled()
                .map(|t| t == Toggled::True),
            Some(on)
        );
        if !on {
            harness
                .query_all_by_label("Highlights")
                .find(|n| n.accesskit_node().role() == Role::Button)
                .expect("the Highlights button")
                .click();
            harness.run();
            assert_eq!(harness.state().log, [Action::ToggleHighlights]);
        }
    }
}

#[test]
fn music_open_shows_the_lanes() {
    let _gpu = gpu();
    let mut vm = fixture::with_take();
    vm.desk.open = Some(RecipeRow::Music);
    let lanes: Vec<String> = vm
        .take
        .music
        .as_ref()
        .expect("music")
        .lanes
        .iter()
        .map(|l| l.name.clone())
        .collect();
    let mut harness = desk_harness(REF, vm.clone());
    harness.run();
    let l = desk_layout(&harness);
    assert_eq!(l.timeline, Rect::from_min_max(pos2(330.0, 576.0), pos2(1440.0, 876.0)));
    assert_eq!(l.stage.max.y, 576.0);
    let music_top = 576.0 + 31.0 + 149.0;
    let lane_button = |h: &Harness<'_, Desk>, name: &str| {
        h.query_all_by_label(name)
            .find(|n| n.accesskit_node().role() == Role::Button)
            .map(|n| (n.rect(), n.accesskit_node().toggled().map(|t| t == Toggled::True)))
    };
    let (first, selected) = lane_button(&harness, &lanes[0]).expect("the first lane");
    assert!(first.min.y >= music_top && first.max.x <= DESK_LANES_LEFT, "{first:?}");
    assert_eq!(selected, Some(false));
    for name in &lanes {
        assert!(lane_button(&harness, name).is_some(), "{name} has its lane");
    }
    // The story lanes keep their place above.
    assert!(harness.query_by_label("Who leads").is_some());

    // Clicking a lane's name plays it alone; clicking it again plays the mix.
    harness
        .query_all_by_label(&lanes[0])
        .find(|n| n.accesskit_node().role() == Role::Button)
        .expect("the first lane")
        .click();
    harness.run();
    assert_eq!(
        harness.state().log,
        [Action::Transport(TransportAction::Solo(Some(lanes[0].clone())))]
    );
    drop(harness);
    vm.transport.solo = Some(lanes[0].clone());
    let mut harness = desk_harness(REF, vm);
    harness.run();
    assert_eq!(lane_button(&harness, &lanes[0]).expect("the lane").1, Some(true));
    harness
        .query_all_by_label(&lanes[0])
        .find(|n| n.accesskit_node().role() == Role::Button)
        .expect("the first lane")
        .click();
    harness.run();
    assert_eq!(harness.state().log, [Action::Transport(TransportAction::Solo(None))]);

    // Closed again, the timeline is 180 tall with no music lanes.
    harness.state_mut().state.dispatch(Action::OpenRow(None));
    harness.run();
    harness.run();
    assert_eq!(desk_layout(&harness).timeline.height(), 180.0);
    assert!(lane_button(&harness, &lanes[lanes.len() - 1]).is_none());
}

/// A take that has only its mix (one opened again after a newer one): its lanes are shown, and their buttons do not
/// light up as if one were heard alone.
#[test]
fn lanes_with_only_the_mix_are_no_buttons_to_press() {
    let _gpu = gpu();
    let mut vm = fixture::with_take();
    vm.desk.open = Some(RecipeRow::Music);
    vm.take.lanes_alone = false;
    let name = vm.take.music.as_ref().expect("music").lanes[0].name.clone();
    let mut harness = desk_harness(REF, vm);
    harness.run();
    let lane = harness
        .query_all_by_label(&name)
        .find(|n| n.accesskit_node().role() == Role::Button)
        .expect("the first lane");
    assert!(lane.accesskit_node().is_disabled());
    lane.click();
    harness.run();
    assert_eq!(harness.state().log, []);
}

#[test]
fn theatre_fills_the_window() {
    let _gpu = gpu();
    let mut vm = fixture::with_take();
    vm.desk.theatre = true;
    let mut harness = desk_harness(REF, vm);
    harness.state_mut().picture = Some(plain(200));
    harness.run();
    harness.run();
    let l = desk_layout(&harness);
    assert_eq!(l.stage, Rect::from_min_max(pos2(0.0, 40.0), pos2(1440.0, 845.0)));
    assert_eq!(l.timeline, Rect::from_min_max(pos2(0.0, 845.0), pos2(1440.0, 876.0)));
    assert_eq!((l.recipe, l.right), (Rect::NOTHING, Rect::NOTHING));
    let video = harness.get_by_label("Preview").rect();
    assert!(video.height() > 700.0 && l.stage.contains_rect(video), "{video:?}");
    assert!(
        harness.query_by_label("Story timeline").is_none(),
        "the transport row alone"
    );
    let theatre = harness
        .query_all_by_label("Theatre")
        .find(|n| n.accesskit_node().role() == Role::Button)
        .expect("the Theatre button");
    assert_eq!(
        theatre.accesskit_node().toggled().map(|t| t == Toggled::True),
        Some(true)
    );
    theatre.click();
    harness.run();
    assert_eq!(harness.state().log, [Action::Theatre(false)]);
    harness.run();
    assert_eq!(desk_layout(&harness).stage.width(), 440.0);
}

// ---------------------------------------------------------------------------------------------------------------
// Follow-up: Enter, Tab, a take cleared mid-drag, unusable marks, a disabled parent
// ---------------------------------------------------------------------------------------------------------------

#[test]
fn enter_on_the_focused_timeline_does_not_scrub() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    // A real click first, so the pointer's last place is on the lanes.
    let at = on_lanes(30.5);
    press(&harness, at);
    harness.run();
    release(&harness, at);
    harness.run();
    let before = transport(&harness);
    assert_eq!(before.len(), 2, "{before:?}");
    harness.get_by_label("Story timeline").focus();
    harness.run();
    harness.key_press(Key::Enter);
    harness.run();
    assert_eq!(transport(&harness), before, "Enter is not a click of the pointer");
}

#[test]
fn escape_after_tab_gives_space_back_to_the_transport() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    assert!(
        harness.ctx.memory(|m| m.focused()).is_some(),
        "a toolbar button has the keyboard"
    );
    harness.key_press(Key::Escape);
    harness.run();
    assert!(harness.ctx.memory(|m| m.focused()).is_none());
    harness.key_press(Key::Space);
    harness.run();
    // Esc is also the desk's own key (it closes what is open; here nothing is), then Space plays.
    assert_eq!(
        harness.state().log,
        vec![Action::Escape, Action::Transport(TransportAction::PlayPause)]
    );
}

#[test]
fn tab_reaches_play_loop_and_safe_zone() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    let mut reached = [false; 3];
    for _ in 0..40 {
        harness.key_press(Key::Tab);
        harness.run();
        for (i, label) in ["Play", "Loop", "Safe zone"].into_iter().enumerate() {
            reached[i] |= harness.get_by_label(label).is_focused();
        }
    }
    assert_eq!(reached, [true; 3], "Play, Loop and Safe zone");
    assert!(
        harness.state().log.iter().all(|a| !matches!(a, Action::Transport(_))),
        "Tab presses nothing: {:?}",
        harness.state().log
    );
}

#[test]
fn a_take_cleared_mid_drag_ends_the_scrub_once() {
    let _gpu = gpu();
    let mut harness = showing(REF, base::with_take());
    harness.run();
    let at = on_lanes(30.5);
    press(&harness, at);
    harness.run();
    harness.state_mut().state.vm.take.story = None;
    harness.run();
    harness.run();
    release(&harness, at);
    harness.run();
    let log = transport(&harness);
    assert!(scrub_time(&log[0]).is_some(), "{log:?}");
    assert_eq!(
        log.iter().filter(|a| **a == TransportAction::ScrubEnd).count(),
        1,
        "{log:?}"
    );
    assert_eq!(log.last(), Some(&TransportAction::ScrubEnd));
    assert!(harness.query_by_label(EMPTY).is_some());
}

#[test]
fn marks_without_a_usable_time_are_skipped() {
    let _gpu = gpu();
    let mut vm = base::with_take();
    let story = vm.take.story.as_mut().expect("a story");
    for (t, who, name) in [
        (f32::NAN, 0, "Not a time"),
        (-3.0, 1, "Before the start"),
        (70.0, 0, "After the end"),
    ] {
        story.firsts.push(AbilityMark {
            t,
            who,
            name: name.to_string(),
        });
    }
    let mut harness = showing(REF, vm);
    harness.run();
    for name in ["Not a time", "Before the start", "After the end"] {
        assert!(harness.query_by_label(name).is_none(), "{name} is not drawn");
    }
    for name in ABILITIES {
        assert!(harness.query_by_label(name).is_some(), "{name} is still drawn");
    }
    // Snake dance still runs up to the lane's end: the skipped marks do not cut it short.
    let snake = harness.get_by_label("Snake dance").rect();
    assert!(snake.width() > 40.0, "{snake:?}");
}

#[test]
fn inside_a_disabled_parent_nothing_takes_input() {
    let _gpu = gpu();
    let vm = base::with_take();
    let mut out = Vec::new();
    let mut texture: Option<egui::TextureHandle> = None;
    let mut harness = widget_harness((1440.0, 900.0), |ui| {
        let texture = texture.get_or_insert_with(|| {
            let image = egui::ColorImage::from_rgb([360, 640], &vec![255; 360 * 640 * 3]);
            ui.ctx()
                .load_texture("test preview", image, egui::TextureOptions::NEAREST)
        });
        ui.add_enabled_ui(false, |ui| {
            let (top, bottom) = ui.max_rect().split_top_bottom_at_y(700.0);
            ui.scope_builder(egui::UiBuilder::new().max_rect(top), |ui| {
                stage::show(ui, &vm, Some(texture))
            });
            ui.scope_builder(egui::UiBuilder::new().max_rect(bottom), |ui| {
                timeline::show(ui, &vm, &mut out)
            });
        });
    });
    harness.run();
    assert!(harness.get_by_label("Story timeline").accesskit_node().is_disabled());
    assert!(harness.get_by_label("Preview").accesskit_node().is_disabled());
    let lanes = harness.get_by_label("Story timeline").rect();
    harness.event(Event::PointerMoved(lanes.center()));
    harness.event(Event::PointerButton {
        pos: lanes.center(),
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    harness.run();
    harness.event(Event::PointerButton {
        pos: lanes.center(),
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    harness.key_press(Key::Space);
    harness.key_press(Key::ArrowRight);
    harness.run();
    drop(harness);
    assert!(out.is_empty(), "{out:?}");
}
