//! The Music screen's controls column (interface reference, section 5.4), now in the desk's Music More panel (Task
//! 16), and the loudness lines; the arrangement lanes are the desk timeline's (`timeline.rs`).

use bf_app::app::BfApp;
use bf_app::engine::{self, EngineConfig, content, convert};
use bf_app::fixtures::music;
use bf_app::model::desk::RecipeRow;
use bf_app::model::queue::Queue;
use bf_app::model::take::CheckLine;
use bf_app::model::{EncodeChoice, Settings, View};
use bf_app::screens::music::{AUTO_STYLE_LINE, BACKING_HITS_LINE, BAND_LINE, band_words};
use bf_app::seam::{Command, Event};
use bf_app::state::{Action, AppState, ViewModel};
use bf_app::store::Paths;
use egui::accesskit::{Role, Toggled};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{REF, app_harness, gpu};

const FIRST_LOOP: &str = "Em  Am  B7  Em  C  Am  B7  B7";
const SECOND_LOOP: &str = "Em  C  Am  B7  Em  C  Am  B7";
const FAILING: &str = "The opening is 2.1 dB quieter than the ending, and the limit is 1.5 dB.";

/// The shell showing `vm` as it is.
fn showing<'a>(size: (f32, f32), vm: ViewModel) -> Harness<'a, BfApp> {
    let mut harness = app_harness(size, move |cc| BfApp::showing(cc, more(vm)));
    harness.run();
    harness
}

fn has(harness: &Harness<'_, BfApp>, text: &str) -> bool {
    harness.query_all_by_label(text).next().is_some()
}

/// The control with `label` and `role`.
fn by_role<'t, 'h>(harness: &'t Harness<'h, BfApp>, label: &'t str, role: Role) -> egui_kittest::Node<'t> {
    harness
        .query_all_by_label(label)
        .find(|n| n.accesskit_node().role() == role)
        .unwrap_or_else(|| panic!("a {role:?} named {label}"))
}

/// Whether the open theme dropdown offers `label`: hovers each of its groups in turn, leaving open the first one
/// that lists it.
fn theme_offered(harness: &mut Harness<'_, BfApp>, label: &str) -> bool {
    let groups: Vec<String> = harness
        .query_all_by_role(Role::MenuItem)
        .filter_map(|n| n.accesskit_node().label())
        .collect();
    groups.iter().any(|group| {
        harness
            .query_all_by_label(group)
            .find(|n| n.accesskit_node().role() == Role::MenuItem)
            .expect("the group")
            .hover();
        harness.run();
        harness
            .query_all_by_label(label)
            .any(|n| n.accesskit_node().role() == Role::ListBoxOption)
    })
}

/// The Music fixture with the sample FLUTE's card able to play bass, so both fighters can (only then is "Who plays
/// bass" asked, Task 60).
fn both_play_bass() -> ViewModel {
    let mut vm = music::vm();
    let roster = vm.roster.as_mut().unwrap();
    let flute = roster.fighters.iter_mut().find(|f| f.name == "FLUTE").unwrap();
    flute.card.as_mut().unwrap().can_play_bass = true;
    vm
}

/// With a fighter that cannot play bass the parts are shown as the fight file writes them, read-only.
#[test]
fn the_flute_cannot_take_the_bass() {
    let _gpu = gpu();
    let mut harness = showing(REF, music::vm());
    assert!(!harness.query_all_by_role(Role::RadioButton).any(|n| {
        let label = n.accesskit_node().label().unwrap_or_default();
        label == "Flute" || label == "Trombone"
    }));
    assert!(has(&harness, "Flute plays the melody."));
    harness.get_by_label("Trombone plays the bass.").click();
    harness.run();
    assert!(harness.state().log.is_empty(), "{:?}", harness.state().log);
}

#[test]
fn a_fighter_that_can_take_the_bass_is_pushed() {
    let _gpu = gpu();
    let mut harness = showing(REF, both_play_bass());
    assert!(has(&harness, "Who plays bass"));
    assert!(has(&harness, "The other fighter takes the melody."));
    let trombone = by_role(&harness, "Trombone", Role::RadioButton);
    assert_eq!(
        trombone.accesskit_node().toggled(),
        Some(Toggled::True),
        "the chosen one"
    );
    trombone.click();
    harness.run();
    assert!(harness.state().log.is_empty(), "the chosen one is not asked for again");
    let flute = by_role(&harness, "Flute", Role::RadioButton);
    assert!(!flute.accesskit_node().is_disabled());
    flute.click();
    harness.run();
    assert_eq!(harness.state().log, vec![Action::SetBass(0)]);
    // the parts follow: the FLUTE takes the bass, the TROMBONE the melody
    assert!(has(&harness, "Flute plays the bass."));
    assert!(has(&harness, "Trombone plays the melody."));
}

#[test]
fn choosing_a_chord_loop_pushes() {
    let _gpu = gpu();
    let mut harness = showing(REF, music::vm());
    let first = harness.get_by_label(FIRST_LOOP);
    assert_eq!(first.accesskit_node().toggled(), Some(Toggled::True), "the chosen loop");
    first.click();
    harness.run();
    assert!(harness.state().log.is_empty(), "the chosen loop is not asked for again");
    harness.get_by_label(SECOND_LOOP).click();
    harness.run();
    assert_eq!(harness.state().log, vec![Action::SetChordLoop(1)]);
    assert_eq!(
        harness.get_by_label(SECOND_LOOP).accesskit_node().toggled(),
        Some(Toggled::True),
        "the state took it"
    );
}

#[test]
fn choosing_a_theme_pushes() {
    let _gpu = gpu();
    let mut vm = music::vm();
    let roster = vm.roster.as_mut().unwrap();
    let mut other = roster.themes[0].clone();
    other.name = "dark_disco".to_string();
    other.display = "Dark disco".to_string();
    roster.themes.push(other);
    let mut harness = showing(REF, vm);
    by_role(&harness, "Theme", Role::ComboBox).click();
    harness.run();
    assert!(theme_offered(&mut harness, "Dark disco"));
    by_role(&harness, "Dark disco", Role::ListBoxOption).click();
    harness.run();
    assert_eq!(harness.state().log, vec![Action::SetTheme("dark_disco".to_string())]);
}

/// Ruling M3-R2: a theme whose music lacks a hit one of the pair's parts plays is not offered for that pair, on
/// the Music screen or on Match-up; the same theme is offered to a pair it does not refuse.
#[test]
fn a_theme_the_pair_cannot_play_is_not_offered() {
    let _gpu = gpu();
    let with_themes = |mut vm: ViewModel| {
        let roster = vm.roster.as_mut().unwrap();
        let mut refusing = roster.themes[0].clone();
        refusing.name = "heist".to_string();
        refusing.display = "Heist".to_string();
        refusing.refuses = vec!["TROMBONE".to_string(), "TUBA".to_string()];
        let mut open = roster.themes[0].clone();
        open.name = "mambo".to_string();
        open.display = "Mambo".to_string();
        roster.themes.extend([refusing, open]);
        vm
    };
    for (vm, step) in [
        (with_themes(music::vm()), "Music"),
        (with_themes(bf_app::fixtures::matchup::vm()), "Match-up"),
    ] {
        assert_eq!(vm.draft.fighters[1], "TROMBONE", "{step}");
        let mut harness = showing(REF, vm);
        by_role(&harness, "Theme", Role::ComboBox).click();
        harness.run();
        assert!(
            theme_offered(&mut harness, "Mambo"),
            "{step}: a theme the pair can play is offered"
        );
        assert!(
            !theme_offered(&mut harness, "Heist"),
            "{step}: a theme that refuses the TROMBONE is not offered"
        );
    }
    // without the TROMBONE (or the TUBA) in the pair, the same theme is offered
    let mut vm = with_themes(music::vm());
    vm.draft.fighters[1] = "OBOE".to_string();
    let mut harness = showing(REF, vm);
    by_role(&harness, "Theme", Role::ComboBox).click();
    harness.run();
    assert!(theme_offered(&mut harness, "Heist"));
    by_role(&harness, "Heist", Role::ListBoxOption).click();
    harness.run();
    assert_eq!(harness.state().log, vec![Action::SetTheme("heist".to_string())]);
}

/// Task 8: a failing take says so in its levels line, with the reason.
#[test]
fn a_failing_take_shows_its_reason() {
    let _gpu = gpu();
    let mut vm = music::vm();
    vm.take.music.as_mut().unwrap().checks[0] = CheckLine {
        title: "Loudness".to_string(),
        pass: false,
        note: FAILING.to_string(),
    };
    let harness = showing(REF, vm);
    assert!(has(&harness, &format!("Levels: Loudness fails. {FAILING}")));
    assert!(!has(&harness, "Levels: pass"));
}

#[test]
fn the_switch_sets_the_arrangement() {
    let _gpu = gpu();
    let mut harness = showing(REF, music::vm());
    let classic = by_role(&harness, "Classic", Role::RadioButton);
    assert_eq!(classic.accesskit_node().toggled(), Some(Toggled::True));
    classic.click();
    harness.run();
    assert!(harness.state().log.is_empty(), "the chosen one is not asked for again");
    by_role(&harness, "Composed", Role::RadioButton).click();
    harness.run();
    assert_eq!(
        harness.state().log,
        vec![Action::SetArrangement("composed".to_string())]
    );
    let state = &harness.state().state.vm;
    assert_eq!(state.draft.arrangement.as_deref(), Some("composed"));
    let ff = convert::fight_file(&state.draft).expect("a fight file");
    assert_eq!(ff.music.arrangement, "composed");
    assert!(has(
        &harness,
        "The band follows the fight, and each fighter gets a line written for this take."
    ));
    assert!(
        !by_role(&harness, "Music seed", Role::TextInput)
            .accesskit_node()
            .is_disabled()
    );
}

/// The Melody style menu shows only on Composed: Auto first, naming the style it picked, then the theme's styles;
/// picking one asks for it and it reaches the fight file.
#[test]
fn the_melody_style_menu_is_composed_only() {
    let _gpu = gpu();
    let harness = showing(REF, music::vm());
    assert!(!has(&harness, "Melody style"));
    drop(harness);
    let vm = music::composed();
    let auto = bf_content::composer::pick_style(&vm.draft.theme, vm.draft.music_seed);
    let mut harness = showing(REF, vm);
    let auto_name = format!("Auto ({})", auto.title());
    assert_eq!(
        by_role(&harness, "Melody style", Role::ComboBox).value().as_deref(),
        Some(auto_name.as_str())
    );
    assert!(has(&harness, AUTO_STYLE_LINE));
    by_role(&harness, "Melody style", Role::ComboBox).scroll_to_me();
    harness.run();
    by_role(&harness, "Melody style", Role::ComboBox).click();
    harness.run();
    by_role(&harness, "Climbing", Role::ListBoxOption).click();
    harness.run();
    assert_eq!(
        harness.state().log,
        vec![Action::SetMelodyStyle(Some("climbing".to_string()))]
    );
    let draft = &harness.state().state.vm.draft;
    assert_eq!(draft.melody_style.as_deref(), Some("climbing"));
    let ff = convert::fight_file(draft).expect("a fight file");
    assert_eq!(ff.music.melody_style.as_deref(), Some("climbing"));
    assert!(!has(&harness, AUTO_STYLE_LINE), "the Auto line goes with Auto");
}

/// The Band slider shows only on Composed, at the usual mix in the middle. A drag shows the level it would set
/// and asks for it once, when it is let go of; it reaches the fight file. An arrow key moves it half a dB.
#[test]
fn the_band_slider_is_composed_only_and_asks_once_on_release() {
    let _gpu = gpu();
    let harness = showing(REF, music::vm());
    assert!(
        harness
            .query_all_by_label("Band")
            .all(|n| n.accesskit_node().role() != Role::Slider),
        "no Band slider on Classic"
    );
    assert!(!has(&harness, BAND_LINE));
    drop(harness);
    let mut harness = showing(REF, music::composed());
    by_role(&harness, "Band", Role::Slider).scroll_to_me();
    harness.run();
    assert!(has(&harness, BAND_LINE));
    assert!(has(&harness, "Usual"), "the middle is the usual mix");
    let slider = by_role(&harness, "Band", Role::Slider).rect();
    let y = slider.center().y;
    harness.drag_at(egui::pos2(slider.center().x, y));
    harness.run();
    harness.hover_at(egui::pos2(slider.min.x + 0.6 * slider.width(), y));
    harness.run();
    harness.hover_at(egui::pos2(slider.min.x + 0.75 * slider.width(), y));
    harness.run();
    assert!(
        harness.state().log.is_empty(),
        "nothing is asked for while it is dragged"
    );
    let shown: Vec<String> = ["+2.5 dB", "+3 dB", "+3.5 dB"]
        .into_iter()
        .filter(|w| has(&harness, w))
        .map(str::to_string)
        .collect();
    assert_eq!(shown.len(), 1, "the dragged level is shown: {shown:?}");
    harness.drop_at(egui::pos2(slider.min.x + 0.75 * slider.width(), y));
    harness.run();
    let asked: Vec<f64> = harness
        .state()
        .log
        .iter()
        .filter_map(|a| match a {
            Action::SetBandLevel(level) => Some(*level),
            _ => None,
        })
        .collect();
    assert_eq!(asked.len(), 1, "asked once: {:?}", harness.state().log);
    assert!(
        (2.5..=3.5).contains(&asked[0]),
        "three quarters of -6 to +6: {}",
        asked[0]
    );
    assert!(has(&harness, &band_words(asked[0])), "the level stays shown");
    let draft = &harness.state().state.vm.draft;
    assert_eq!(draft.band_level, Some(asked[0]));
    let ff = convert::fight_file(draft).expect("a fight file");
    assert_eq!(ff.music.band_level, Some(asked[0]));

    by_role(&harness, "Band", Role::Slider).focus();
    harness.run();
    harness.key_press(egui::Key::ArrowRight);
    harness.run();
    assert_eq!(
        harness.state().log.last(),
        Some(&Action::SetBandLevel(asked[0] + 0.5)),
        "an arrow key moves it half a dB"
    );
}

/// The Backing hits switch sits under Band on Composed, on by default. A fighter the composer writes has a Backing
/// hits slider and a Backing hit limit menu (one per eighth note chosen), both greyed while the switch is off.
#[test]
fn the_backing_hits_switch_and_tuning() {
    let _gpu = gpu();
    let harness = showing(REF, music::vm());
    assert!(!has(&harness, "Backing hits"), "none on Classic");
    drop(harness);
    let mut vm = music::composed();
    vm.draft.fighters = ["TRUMPET".to_string(), "CLARINET".to_string()];
    let mut harness = showing(REF, vm.clone());
    let switch = by_role(&harness, "Backing hits", Role::Switch);
    let band = by_role(&harness, "Band", Role::Slider);
    assert!(switch.rect().min.y > band.rect().max.y, "under Band");
    assert!(has(&harness, BACKING_HITS_LINE));
    by_role(&harness, "TRUMPET backing hits", Role::Slider).scroll_to_me();
    harness.run();
    let menu = by_role(&harness, "TRUMPET backing hit limit", Role::ComboBox);
    assert_eq!(menu.value().as_deref(), Some("1 per eighth note"));
    assert!(!menu.accesskit_node().is_disabled());
    by_role(&harness, "TRUMPET backing hits", Role::Slider).focus();
    harness.run();
    harness.key_press(egui::Key::ArrowLeft);
    harness.run();
    assert_eq!(
        harness.state().log,
        vec![Action::SetTuning {
            side: 0,
            level: 0.0,
            showy: 0,
            busy: 0,
            hits: -0.5,
            limit: 2,
        }]
    );
    let ff = convert::fight_file(&harness.state().state.vm.draft).expect("a fight file");
    assert!(
        ff.to_toml()
            .contains("TRUMPET = { level = 0.0, showy = 0, busy = 0, hits = -0.5 }")
    );
    by_role(&harness, "Backing hits", Role::Switch).scroll_to_me();
    harness.run();
    by_role(&harness, "Backing hits", Role::Switch).click();
    harness.run();
    assert_eq!(harness.state().log.last(), Some(&Action::SetBackingHits(false)));
    assert!(!harness.state().state.vm.backing_hits());
    let ff = convert::fight_file(&harness.state().state.vm.draft).expect("a fight file");
    assert!(ff.to_toml().contains("backing_hits = false"));
    drop(harness);

    // switched off: the slider and the menu are greyed
    vm.draft.backing_hits = Some(false);
    let mut harness = showing(REF, vm);
    by_role(&harness, "CLARINET backing hits", Role::Slider).scroll_to_me();
    harness.run();
    for side in ["TRUMPET", "CLARINET"] {
        assert!(
            by_role(&harness, &format!("{side} backing hits"), Role::Slider)
                .accesskit_node()
                .is_disabled()
        );
        assert!(
            by_role(&harness, &format!("{side} backing hit limit"), Role::ComboBox)
                .accesskit_node()
                .is_disabled()
        );
    }
    assert_eq!(
        by_role(&harness, "Backing hits", Role::Switch)
            .accesskit_node()
            .toggled(),
        Some(Toggled::False)
    );
}

#[test]
fn each_fighter_can_keep_its_line() {
    let _gpu = gpu();
    let mut harness = showing(REF, music::composed());
    let flute = "Keep Flute's line as written";
    let trombone = "Keep Trombone's line as written";
    assert_eq!(
        harness.get_by_label(trombone).accesskit_node().toggled(),
        Some(Toggled::True)
    );
    assert_eq!(
        harness.get_by_label(flute).accesskit_node().toggled(),
        Some(Toggled::False)
    );
    harness.get_by_label(flute).scroll_to_me();
    harness.run();
    harness.get_by_label(flute).click();
    harness.run();
    assert_eq!(harness.state().log, vec![Action::SetPinned { side: 0, keep: true }]);
    let draft = &harness.state().state.vm.draft;
    assert_eq!(draft.pinned, Some(vec!["TROMBONE".to_string(), "FLUTE".to_string()]));
    let ff = convert::fight_file(draft).expect("a fight file");
    assert_eq!(ff.music.pinned, ["TROMBONE", "FLUTE"]);
    // on Classic there is nothing to keep
    let harness = showing(REF, music::vm());
    assert!(!has(&harness, flute) && !has(&harness, trombone));
}

#[test]
fn nothing_is_unnamed() {
    let _gpu = gpu();
    let mut building = music::vm();
    building.take.music = None;
    for vm in [music::vm(), music::no_seed(), building] {
        let harness = showing(REF, vm);
        assert_eq!(harness.unnamed_widgets(), Vec::<String>::new());
    }
}

/// The text a node shows: a label's value, any other node's name.
fn text_of(node: &egui_kittest::Node<'_>) -> String {
    let node = node.accesskit_node();
    let text = if node.role() == Role::Label {
        node.value()
    } else {
        node.label()
    };
    text.unwrap_or_default()
}

#[test]
fn no_text_says_nan() {
    let _gpu = gpu();
    let mut vm = music::vm();
    let m = vm.take.music.as_mut().unwrap();
    m.lanes[0].clips.push((f32::NAN, 20.0));
    m.lanes[1].clips.push((5.0, f32::INFINITY));
    m.markers.push((f32::NAN, "Lost".to_string()));
    m.markers.push((f32::NEG_INFINITY, "Gone".to_string()));
    let harness = showing(REF, vm);
    let mut read = 0;
    for node in harness.root().children_recursive() {
        let text = text_of(&node);
        read += usize::from(!text.is_empty());
        assert!(!text.contains("NaN") && !text.contains("inf"), "{text}");
    }
    assert!(read > 50, "the texts were read: {read}");
    assert!(
        !has(&harness, "Lost") && !has(&harness, "Gone"),
        "markers with no time are left out"
    );
}

// ---------------------------------------------------------------------------------------------------------------
// The whole kit (milestone 3, Task 60): real pairs, their themes, options and parts
// ---------------------------------------------------------------------------------------------------------------

/// The app's state with the engine's roster and `pair`'s kit fight file opened, described by the engine, on
/// the desk with `row` open; with `take`, the real take of the file's own seed (its picture's story and its sound's lanes and checks).
pub fn kit_vm(pair: &str, row: Option<RecipeRow>, take: bool) -> ViewModel {
    let (_, ff) = bf_content::kit_pair_fights()
        .into_iter()
        .find(|(p, _)| *p == pair)
        .unwrap_or_else(|| panic!("{pair}"));
    let toml = ff.to_toml();
    let draft = convert::draft_of(ff, &toml);
    let settings = Settings {
        output_folder: std::path::PathBuf::from("Videos").join("BALLFIGHT"),
        workers: 7,
        encode: EncodeChoice::Best,
        search_stop: bf_app::model::SearchStop::Fits1000,
        frame_rate: bf_app::model::FrameRate::Fps30,
        rematch_text: true,
        intro: Default::default(),
        number_size: 100,
        bar: Default::default(),
    };
    let (mut state, _) = AppState::new(settings, Queue::new(), Vec::new(), 8);
    state.apply(Event::Roster(content::roster()));
    // the draft and the engine's description of it laid in as the state would hold them (applying them would begin
    // a new generation, which clears the seed)
    let mut vm = state.vm;
    vm.draft = draft.clone();
    let Event::FightInfo {
        pair_rules,
        problem,
        music,
        ..
    } = content::describe(1, &draft)
    else {
        panic!("{pair}: not a description");
    };
    assert_eq!(problem, None, "{pair}");
    vm.pair_rules = pair_rules;
    vm.pair_music = music;
    vm.view = View::Desk;
    vm.desk.open = row;
    if take {
        let root = std::env::temp_dir().join(format!("bf-app kit take {pair} {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let config = EngineConfig {
            workers: 4,
            paths: Paths::under(&root),
            clip: None,
            search_limit: None,
            search_stop: Some(200),
        };
        let engine = engine::spawn(std::sync::Arc::new(|| {}), config);
        engine.send(Command::LoadTake {
            take: 1,
            draft,
            rematch: false,
            intro: bf_app::seam::IntroPlan::default(),
            number_size: 1.0,
        });
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(180);
        while vm.take.music.is_none() {
            assert!(std::time::Instant::now() < deadline, "{pair}: no take in 180 s");
            while let Some(e) = engine.poll() {
                match e {
                    Event::TakePicture { story, .. } => vm.take.story = Some(story),
                    Event::TakeSound { music, .. } => vm.take.music = Some(music),
                    Event::TakeFailed { problem, .. } => panic!("{pair}: {problem}"),
                    _ => {}
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        engine.send(Command::Shutdown);
        drop(engine);
        let _ = std::fs::remove_dir_all(&root);
    }
    // the status line as the state words it for such a draft
    vm.status = match (take, vm.draft.seed) {
        (true, Some(seed)) => format!("Seed {seed} is ready"),
        _ => format!("{}, not balanced yet", bf_app::wording::versus(&vm.draft.fighters)),
    };
    vm
}

/// The Music screen of a kit pair: its theme's chord loops, its theme options read-only and its parts as the kit
/// writes them; "Who plays bass" only where both fighters' cards can play bass.
#[test]
fn kit_pairs_show_their_options_and_parts() {
    let _gpu = gpu();
    for (pair, options, parts, bass) in [
        (
            "electric_vs_acoustic",
            &["Plugged: Electric"][..],
            ["Electric plays the riff.", "Acoustic plays the rhythm."],
            false,
        ),
        (
            "cello_vs_contrabass",
            &[][..],
            ["Cello plays the melody.", "Contrabass plays the bass."],
            false,
        ),
        (
            "bassdrum_vs_tuba",
            &["No bass drums", "Bass drums back after the K.O."][..],
            ["Bass drum plays the drums.", "Tuba plays the bass."],
            false,
        ),
        (
            "horn_vs_trombone_rematch",
            &["The sequel"][..],
            ["French horn plays the melody.", "Trombone plays the riff."],
            false,
        ),
        (
            "trombone_vs_tuba",
            &[][..],
            ["Trombone plays the riff.", "Tuba plays the bass."],
            true,
        ),
    ] {
        let vm = kit_vm(pair, Some(RecipeRow::Music), false);
        let theme = vm.theme().expect("an offered theme").clone();
        let (key, scale) = vm.key_scale().expect("a key");
        let ff = convert::fight_file(&vm.draft).expect("a fight file");
        assert_eq!(
            (key.as_str(), scale.as_str()),
            (ff.music.key.as_str(), ff.music.scale.as_str()),
            "{pair}"
        );
        let harness = showing(REF, vm);
        assert_eq!(
            by_role(&harness, "Key", Role::ComboBox).value().as_deref(),
            Some(key.as_str()),
            "{pair}"
        );
        assert!(has(&harness, &format!("{scale}, from the theme")), "{pair}");
        for words in options.iter().chain(&parts) {
            assert!(has(&harness, words), "{pair}: {words}");
        }
        assert_eq!(has(&harness, "Theme options"), !options.is_empty(), "{pair}");
        assert_eq!(has(&harness, "Who plays bass"), bass, "{pair}");
        for chords in &theme.chord_loops {
            let label = chords.join("  ");
            assert!(
                harness
                    .query_all_by_label(&label)
                    .any(|n| n.accesskit_node().role() == Role::Button),
                "{pair}: {label}"
            );
        }
        assert_eq!(
            by_role(&harness, "Theme", Role::ComboBox).value().as_deref(),
            Some(theme.display.as_str()),
            "{pair}"
        );
        assert_eq!(harness.unnamed_widgets(), Vec::<String>::new(), "{pair}");
    }
}

/// Where both can play bass the parts swap: the TUBA's bass goes to the TROMBONE, which then plays it, and the
/// TUBA takes the TROMBONE's riff.
#[test]
fn the_bass_moves_between_two_who_can_play_it() {
    let _gpu = gpu();
    let mut harness = showing(REF, kit_vm("trombone_vs_tuba", Some(RecipeRow::Music), false));
    by_role(&harness, "Trombone", Role::RadioButton).click();
    harness.run();
    assert_eq!(harness.state().log, vec![Action::SetBass(0)]);
    assert!(has(&harness, "Trombone plays the bass."));
    // the TUBA has no riff of its own: it plays the TROMBONE's part as its top line, and is said to
    assert!(has(&harness, "Tuba plays the top line."));
    assert!(has(&harness, "The other fighter takes the top line."));
    assert!(!has(&harness, "Tuba plays the riff."));
}

/// The desk with this piece's More panel open (Task 16: the step screen is retired, its controls live there).
fn more(mut vm: ViewModel) -> ViewModel {
    use bf_app::model::desk::{RecipeRow, RightPanel};
    vm.desk.open = Some(RecipeRow::Music);
    vm.desk.right = RightPanel::More(RecipeRow::Music);
    vm
}
