//! The wording rules of section 11, checked over every fixture of every screen: sentence case, no retired fighter,
//! no vague button.

use bf_app::app::BfApp;
use bf_app::fixtures::{
    autopilot, balance, base, desk, drawers, library, matchup, music, recipe, render, seeds, settings,
};
use bf_app::model::View;
use bf_app::model::desk::{Drawer, RecipeRow, RightPanel};
use bf_app::model::shortlist::SearchState;
use bf_app::state::ViewModel;
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};

use crate::common::{REF, app_harness, gpu, wgpu_setup};

/// Words that keep their capital letter anywhere in a line: first three that the interface reference and the plan
/// use and the brief's list left out (named in the task report), then the brief's list. "LU" (loudness units, "0.4 LU under
/// the fight"), "HUD" ("Captions and HUD clear of the apps' buttons"), the toolbar button "Update" and the seed
/// search's button "Stop" ("runs until you press Stop"). Then the programs and places the update and removal texts
/// name (plan M6, Task 13): "Git" and "Rust" ("because Git (or Rust) is not installed") and the Start menu ("its Start menu and desktop shortcuts").
/// A name of two words or more lets each of its words keep its capitals ("BAR FIGHT", "Bar Fight", "STAGE DIVE").
const NAMES: [&str; 51] = [
    "LU",
    "HUD",
    "Update",
    "Stop",
    "Git",
    "Rust",
    "Start",
    "BALLFIGHT",
    "Studio",
    "K.O.",
    "HP",
    "PC",
    "Instagram",
    "TikTok",
    "Shorts",
    "LV2",
    "LV3",
    "LOW",
    "Match-up",
    "Balance",
    "Seeds",
    "Music",
    "Render",
    "Library",
    "Settings",
    "Queue",
    "Matchups",
    "REMATCH",
    "WHO",
    "WINS?",
    "VS",
    // The desk's places (Task 16), the platforms' short names in "@handle (YT): words", the YouTube platform's own
    // name, and "French", the first word of French Horn, which is drawn alone as "French horn" for a fighter the
    // sample roster lacks.
    "Episodes",
    "Requests",
    "YT",
    "IG",
    "TT",
    "YouTube",
    "French",
    // The autopilot's two views (UR3) and the To post tick, named mid-sentence ("Open Autopilot", "tick Uploaded").
    "Autopilot",
    "Review",
    "Uploaded",
    // Times of day ("2:00 AM", "6 PM") and the trust dial's "Find fights, I pick".
    "AM",
    "PM",
    "I",
    // The second game (Bar Fight design 8.6): "BAR FIGHT" on the line-up card and in titles, "Bar Fight" in the app.
    "BAR FIGHT",
    "Bar Fight",
    // The third game (Stage Dive design 8.7): "STAGE DIVE" on the line-up card and in titles, "Stage Dive" in the app.
    "STAGE DIVE",
    "Stage Dive",
    // The first game by its name, beside the others ("Boxing only for now"), and the recipe rows that a line sends the
    // owner to ("set the Mode to Boxing", "Type a name in Fighters to find one").
    "Boxing",
    "Mode",
    "Fighters",
];

/// The arenas' names as the Match-up's "Arena" dropdown shows them (2026-12-09): names, like the fighters' and
/// themes', so "Main Event" keeps its capitals.
const ARENAS: [&str; 14] = [
    "Original",
    "Main Event",
    "Concert Hall",
    "Rock Festival",
    "Neon Grid",
    "Jazz Club",
    "Fiesta Plaza",
    "Barn Dance",
    "Friday Night Lights",
    "Colosseum",
    "Warehouse Cage",
    "Cathedral",
    "Ice Rink",
    "Main Event Remaster",
];

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// The days as the Requests drawer dates a request ("last Tue 8 Dec").
const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// Every fixture view model of the screens (Tasks 17 to 24, and Settings' update and removal states of milestone 6
/// Task 13), with a name for the failure message.
pub(crate) fn fixtures() -> Vec<(&'static str, ViewModel)> {
    let mut all = screens();
    all.extend(settings::each_update_state());
    all.push(("settings asking to remove", settings::asking_removal()));
    all.push(("settings after a removal", settings::removed()));
    all
}

/// Every screen's own fixture view models.
fn screens() -> Vec<(&'static str, ViewModel)> {
    vec![
        ("base", base::vm()),
        ("base with a take", base::with_take()),
        ("match-up", matchup::vm()),
        ("balance", balance::vm()),
        ("balance running", balance::running()),
        ("seeds", seeds::vm()),
        ("seeds idle", seeds::empty(SearchState::Idle)),
        ("seeds searching", seeds::empty(SearchState::Searching)),
        ("seeds stopped", seeds::empty(SearchState::Stopped)),
        ("seeds full", seeds::empty(SearchState::Full)),
        ("music", music::vm()),
        ("music without a seed", music::no_seed()),
        ("render", render::vm()),
        ("library", library::vm()),
        ("library empty", library::empty()),
        ("library missing", library::missing()),
        ("settings", settings::vm()),
        ("desk", desk::vm()),
        ("desk, waiting", desk::waiting()),
        ("desk with a take", desk::with_take()),
        ("desk without moves", desk::without_moves()),
        ("requests", drawers::requests()),
        ("requests open", drawers::requests_open("Flute vs Tuba")),
        (
            "requests without moves",
            with_drawer(desk::without_moves(), Drawer::Requests),
        ),
        ("to post", drawers::to_post().0),
        ("queue", with_drawer(recipe::queue(), Drawer::Queue)),
        ("episodes", in_view(drawers::episodes().0, View::Episodes)),
        ("balance more", with_more(balance::vm(), RecipeRow::Balance)),
        ("fighters more", with_more(matchup::vm(), RecipeRow::Fighters)),
        ("music more", with_more(music::vm(), RecipeRow::Music)),
        ("autopilot plan", autopilot::plan()),
        ("autopilot plan with its rules", editing_rules(autopilot::plan())),
        ("autopilot running", autopilot::running()),
        ("autopilot summary", autopilot::summary().0),
        ("review", autopilot::wall()),
    ]
}

fn with_drawer(mut vm: ViewModel, drawer: Drawer) -> ViewModel {
    vm.desk.drawer = Some(drawer);
    vm
}

fn in_view(mut vm: ViewModel, view: View) -> ViewModel {
    vm.view = view;
    vm
}

/// The plan with the house rules table open.
fn editing_rules(mut vm: ViewModel) -> ViewModel {
    vm.autopilot.plan.editing_rules = true;
    vm
}

/// The desk with `row`'s More panel open.
fn with_more(mut vm: ViewModel, row: RecipeRow) -> ViewModel {
    vm.desk.open = Some(row);
    vm.desk.right = RightPanel::More(row);
    vm
}

/// The shell showing `vm` as it is, settled.
pub(crate) fn showing<'a>(vm: ViewModel) -> Harness<'a, BfApp> {
    let mut harness = app_harness(REF, move |cc| BfApp::showing(cc, vm));
    harness.run();
    harness
}

/// A screen drawn the way the desk frame calls its slots.
pub(crate) type Slot = fn(&mut egui::Ui, &ViewModel, &mut Vec<bf_app::state::Action>);

/// `slot` showing `vm` as it is in a region of `size`, settled; what it pushes is dropped.
pub(crate) fn slot_showing<'a>(size: (f32, f32), vm: ViewModel, slot: Slot) -> Harness<'a, ViewModel> {
    let mut harness = Harness::builder()
        .with_size(egui::Vec2::new(size.0, size.1))
        .with_pixels_per_point(1.0)
        .with_render_cursor(false)
        .wgpu_setup(wgpu_setup())
        .with_context_setup(bf_app::theme::install)
        .build_ui_state(
            move |ui, vm: &mut ViewModel| {
                let ctx = ui.ctx().clone();
                let mut root = egui::Ui::new(
                    ctx.clone(),
                    egui::Id::unique("slot root"),
                    egui::UiBuilder::new().max_rect(ctx.content_rect()),
                );
                slot(&mut root, vm, &mut Vec::new());
            },
            vm,
        );
    harness.run();
    harness
}

/// The whole desk (toolbar, recipe, stage, right panel, timeline, status bar and any drawer) showing `vm` at the
/// reference window, settled.
pub(crate) fn desk_showing<'a>(vm: ViewModel) -> Harness<'a, ViewModel> {
    slot_showing(REF, vm, |ui, vm, out| {
        bf_app::screens::desk::show(ui, vm, None, None, [None, None, None], out);
    })
}

/// Whether a node is the caption text box, or a line of text inside it: what is typed there is the series' own.
fn is_caption_box(node: &egui_kittest::Node<'_>) -> bool {
    let mut at = Some(*node);
    while let Some(n) = at {
        let a = n.accesskit_node();
        if matches!(a.role(), Role::MultilineTextInput | Role::TextInput)
            && a.label()
                .is_some_and(|l| l.starts_with("Text and tags for ") || l.starts_with("Caption for "))
        {
            return true;
        }
        at = n.parent();
    }
    false
}

/// Every accessible name and every text on screen (a label keeps its text in its value), except what is typed in
/// the caption box.
pub(crate) fn texts<S>(harness: &Harness<'_, S>) -> Vec<String> {
    harness
        .query_all_by(|_| true)
        .flat_map(|n| {
            let value = if is_caption_box(&n) {
                None
            } else {
                n.accesskit_node().value()
            };
            [n.accesskit_node().label(), value]
        })
        .flatten()
        .filter(|t| !t.is_empty())
        .collect()
}

/// The words of the fighters' and themes' names as shown.
pub(crate) fn name_words(vm: &ViewModel) -> Vec<String> {
    let roster = vm.roster.as_ref().expect("every fixture has the roster");
    roster
        .fighters
        .iter()
        .map(|f| f.display.as_str())
        .chain(roster.themes.iter().map(|t| t.display.as_str()))
        .chain(ARENAS)
        .chain(bf_app::model::draft::MOOD_NAMES)
        // A request's fight is named as the request list names it ("Bari Sax vs Trumpet").
        .chain(vm.requests.rows.iter().map(|r| r.fight.as_str()))
        .flat_map(str::split_whitespace)
        .map(str::to_string)
        .collect()
}

/// A note or chord name: `[A-G]`, an optional `#` or `b`, an optional `m`, `7`, `m7` or `maj7`, an optional octave
/// digit.
fn is_note(word: &str) -> bool {
    let mut chars = word.chars();
    if !chars.next().is_some_and(|c| ('A'..='G').contains(&c)) {
        return false;
    }
    let mut rest = chars.as_str();
    rest = rest.strip_prefix(['#', 'b']).unwrap_or(rest);
    for quality in ["maj7", "m7", "m", "7"] {
        if let Some(after) = rest.strip_prefix(quality) {
            rest = after;
            break;
        }
    }
    rest.is_empty() || (rest.len() == 1 && rest.chars().all(|c| c.is_ascii_digit()))
}

/// The capitalised words of `text` that break the sentence-case rule. After its first word, a word may start with
/// a capital only if it follows ". ", ": " or the desk's " · ", holds a digit, a backslash or an underscore, is a
/// note or chord name, one of `NAMES`, a three-letter month or day, or a word of `names` (the fighters', themes',
/// arenas', moods' and requested fights' names as shown).
pub(crate) fn breaks(text: &str, names: &[String]) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut bad = Vec::new();
    for pair in words.windows(2) {
        let (before, word) = (pair[0], pair[1]);
        // Quotes and brackets around a word are not part of it.
        let core = word.trim_start_matches(['"', '\'', '(', '[', '\u{201c}', '\u{2018}']);
        if !core.chars().next().is_some_and(char::is_uppercase) {
            continue;
        }
        // A sentence, a label's value, or a part after the desk's " · " starts afresh.
        if before.ends_with('.') || before.ends_with(':') || before == "\u{b7}" {
            continue;
        }
        // a number, a path (either separator) or a file stem
        if core
            .chars()
            .any(|c| c.is_ascii_digit() || c == '\\' || c == '/' || c == '_')
        {
            continue;
        }
        let bare = core.trim_end_matches([
            ',', '.', ':', ';', ')', ']', '"', '\'', '?', '!', '\u{201d}', '\u{2019}',
        ]);
        let bare = bare.strip_suffix("'s").unwrap_or(bare);
        let allowed = |w: &str| {
            is_note(w)
                || NAMES.iter().flat_map(|n| n.split_whitespace()).any(|n| n == w)
                || MONTHS.contains(&w)
                || DAYS.contains(&w)
                || names.iter().any(|n| n == w)
        };
        // "K.O." keeps its points; "Flute," and "Flute's" are the name.
        if allowed(core) || allowed(bare) || allowed(core.trim_end_matches([',', ';', ')'])) {
            continue;
        }
        bad.push(word.to_string());
    }
    bad
}

#[test]
fn the_rule_bites() {
    let names = vec!["Flute".to_string(), "Big".to_string(), "top".to_string()];
    assert!(breaks("Search seeds", &names).is_empty());
    assert_eq!(breaks("Search Seeds now and Then", &names), ["Then"]);
    assert_eq!(breaks("Use the Output folder", &names), ["Output"]);
    assert_eq!(breaks("Pick a fight, Then go on", &names), ["Then"]);
    for fine in [
        "Flute wins at 49.1 s. Trombone is close",
        "Theme: Big top",
        "Plays Em Am B7 C#m7 Gmaj7 A4 Bb in the loop",
        "Saves to Videos\\BALLFIGHT\\flute_vs_trombone\\",
        "Made on Nov 10, 2026 with BALLFIGHT Studio",
        "Open it in Music to see the K.O. and the HP left on this PC",
        "Seed 18433 is ready",
        "The Flute's cobras",
        "Text and tags for TikTok",
        "Made as Bar Fight, the Flute's BAR FIGHT",
    ] {
        assert!(breaks(fine, &names).is_empty(), "{fine}: {:?}", breaks(fine, &names));
    }
}

#[test]
fn sentence_case_everywhere() {
    let _gpu = gpu();
    let mut problems = Vec::new();
    for (name, vm) in fixtures() {
        let words = name_words(&vm);
        let harness = showing(vm);
        let all = texts(&harness);
        assert!(all.len() > 20, "{name}: the screen's texts were read ({})", all.len());
        for text in all {
            let bad = breaks(&text, &words);
            if !bad.is_empty() {
                problems.push(format!("{name}: {text:?} has {bad:?}"));
            }
        }
    }
    problems.sort();
    problems.dedup();
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn no_button_is_vague() {
    let _gpu = gpu();
    for (name, vm) in fixtures() {
        let harness = showing(vm);
        let buttons: Vec<String> = harness
            .query_all_by_role(Role::Button)
            .filter_map(|n| n.accesskit_node().label())
            .collect();
        assert!(!buttons.is_empty(), "{name}: the buttons were read");
        for label in buttons {
            assert!(
                !["OK", "Yes", "No", "Submit", "Apply"].contains(&label.trim()),
                "{name}: the button {label:?} does not say what happens"
            );
        }
    }
}

/// Texts the start-up shows a person outside any screen (message boxes and start-up notices), which no fixture holds.
fn start_up_texts() -> Vec<String> {
    use bf_app::update::swap;
    vec![
        swap::FINISH_WORDS.to_string(),
        swap::NOT_STAGED.to_string(),
        swap::RESUME_FAILED.to_string(),
        swap::RESTART_FAILED.to_string(),
        swap::UPDATE_BUSY.to_string(),
        swap::lock_unusable("the folder cannot be written to"),
    ]
}

#[test]
fn the_start_up_texts_are_in_sentence_case() {
    for text in start_up_texts() {
        assert!(breaks(&text, &[]).is_empty(), "{text:?} has {:?}", breaks(&text, &[]));
        assert!(text.ends_with('.'), "{text:?} is a whole sentence");
        let first = text.trim_start_matches('-').chars().next().unwrap();
        assert!(first.is_uppercase() || text.starts_with("--"), "{text:?}");
    }
}

/// The update, removal and Settings texts of milestone 6 (Task 13) that no fixture shows on its own: the update
/// engine's sentences (Task 12), the refusals, and the encoder's missing line. Folder paths are the made-up
/// install's, whose words hold a backslash.
fn upkeep_texts() -> Vec<String> {
    use bf_app::screens::settings as screen;
    use bf_app::state::upkeep;
    use bf_app::update;
    vec![
        update::NO_TOOLS.to_string(),
        update::RENDERING.to_string(),
        update::ANOTHER_COPY.to_string(),
        update::check_failed("git could not reach the repository"),
        update::build_failed("0.6.1", "0.6.0", "error: could not compile the app"),
        update::stage_failed("0.6.1", "0.6.0", "the disk is full"),
        update::check_staged_failed("0.6.1", "0.6.0", "the new program named another version"),
        update::swap_failed("0.6.1", "0.6.0"),
        update::restart_failed("it could not be started"),
        upkeep::NOT_INSTALLED.to_string(),
        upkeep::NOTHING_TO_REMOVE.to_string(),
        upkeep::REMOVE_RENDERING.to_string(),
        upkeep::WAIT_FOR_BUILD.to_string(),
        upkeep::CHECKING.to_string(),
        upkeep::UP_TO_DATE.to_string(),
        upkeep::LOOKING_AT_REMOVAL.to_string(),
        upkeep::REMOVING.to_string(),
        upkeep::available("0.6.1"),
        upkeep::building("0.6.1", 754),
        upkeep::ready("0.6.1"),
        screen::FFMPEG_MISSING.to_string(),
        screen::ENCODING_NOTE.to_string(),
        screen::REPORTS_SOMEWHERE.to_string(),
        screen::NO_REPORTS_FOLDER.to_string(),
        screen::NO_GUIDE.to_string(),
        upkeep::CLOSING.to_string(),
        upkeep::NOT_REMOVED.to_string(),
        bf_app::seam::upkeep::SAMPLE_KEPT.to_string(),
        bf_app::seam::upkeep::NO_FOLDERS.to_string(),
        bf_app::seam::upkeep::NO_PLAN.to_string(),
        // The reports line, its folder a made-up one (a path is words with a backslash).
        screen::reports_line(&bf_app::fixtures::settings::reports()),
        // A removal plan refused for an install that is not there (Task 11's words, nothing on the PC is touched).
        removal_refused(),
    ]
    .into_iter()
    .chain(bf_app::seam::upkeep::sample_removal_words())
    .chain(bf_app::seam::upkeep::sample_removed_words())
    .collect()
}

#[test]
fn the_update_texts_are_in_sentence_case() {
    let texts = upkeep_texts();
    assert!(texts.len() > 25);
    for text in texts {
        assert!(breaks(&text, &[]).is_empty(), "{text:?} has {:?}", breaks(&text, &[]));
        assert!(text.ends_with('.'), "{text:?} is a whole sentence");
        assert!(
            text.chars().next().is_some_and(char::is_uppercase) || text.starts_with("ffmpeg "),
            "{text:?}"
        );
        assert!(
            !text.contains("NaN") && !text.contains("Some(") && !text.contains("Err("),
            "{text:?}"
        );
    }
    // The rule bites on these words too.
    assert_eq!(breaks("Ask for Rust and Cargo", &[]), ["Cargo"]);
}

/// Task 11's refusal for a made-up install that is not on this PC, as Settings would show it.
fn removal_refused() -> String {
    let layout = bf_pack::install::Layout::under(std::path::Path::new(r"C:\Users\owner\AppData\Local\Not here"));
    let refused = bf_pack::remove::removal_plan(&layout).expect_err("nothing is there");
    bf_app::seam::upkeep::without_os_errors(&refused.to_string())
}

/// The guide's page.
fn guide_page() -> String {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/guide/index.html");
    std::fs::read_to_string(path).expect("the guide's page")
}

/// Words that say a check stops a video, or that a check keeps it from being saved: on screen, in the guide and in
/// the app's own comments. The checks fix what they find and let every video through
/// (`bf_export::checks::never_stop`), so none of these can be true.
const CHECK_STOPS: [&str; 6] = [
    "stops that video",
    "would stop there",
    "would stop at",
    "nothing would be saved",
    "only saved when every check passes",
    "a check stops",
];

/// The forbidden words `text` holds, and "stopped at the ... check" (a job's headline naming a check that stopped
/// it).
fn says_a_check_stops(text: &str) -> Vec<String> {
    let text = text.to_lowercase();
    let mut said: Vec<String> = CHECK_STOPS
        .iter()
        .filter(|w| text.contains(*w))
        .map(|w| w.to_string())
        .collect();
    for (at, _) in text.match_indices("stopped at the ") {
        let rest = &text[at..];
        let clause = &rest[..rest.find(['.', ',', '<', '"']).unwrap_or(rest.len())];
        if clause.contains("check") {
            said.push(clause.to_string());
        }
    }
    said
}

/// US1: the checks fix what they find and say so; nothing on screen, in the guide or in the app's comments says a
/// failed check stops a video or that nothing would be saved because of one. The Queue drawer's checks header says
/// the new words.
#[test]
fn no_words_say_a_check_stops_a_video() {
    let _gpu = gpu();
    let mut queue = bf_app::fixtures::recipe::queue();
    queue.desk.drawer = Some(bf_app::model::desk::Drawer::Queue);
    let shown = texts(&desk_showing(queue));
    assert!(
        shown
            .iter()
            .any(|t| t == "The checks fix what they find and say so here."),
        "the Queue drawer's checks header"
    );
    assert_eq!(
        bf_app::screens::render::CHECKS_NOTE,
        "The checks fix what they find and say so here."
    );
    let mut all = shown;
    for (_, vm) in fixtures() {
        all.extend(texts(&showing(vm)));
    }
    // a take whose soundtrack fails a check (the sample engine's can): its words on the desk and as the reason
    // "Add to queue" waits
    let mut failing = bf_app::fixtures::base::with_take();
    let music = failing.take.music.as_mut().expect("the take has its music");
    music.checks[0].pass = false;
    let words = failing.failed_take_words().expect("the take fails a check");
    all.push(words);
    all.extend(bf_app::state::queue_run::why_not_add(&failing));
    all.extend(texts(&desk_showing(failing)));
    let said: Vec<(&String, Vec<String>)> = all
        .iter()
        .map(|t| (t, says_a_check_stops(t)))
        .filter(|(_, s)| !s.is_empty())
        .collect();
    assert!(said.is_empty(), "on screen: {said:?}");
    let page = says_a_check_stops(&guide_page());
    assert!(page.is_empty(), "the guide says: {page:?}");
    // the app's own comments, which the next change is made from
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut in_code = Vec::new();
    let mut dirs = vec![src];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("the source folder").flatten() {
            let path = entry.path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).expect("a source file");
                // a comment's line break must not hide the words: lines are joined, the comment marks dropped
                let joined = text
                    .lines()
                    .map(|l| {
                        l.trim()
                            .trim_start_matches("//!")
                            .trim_start_matches("///")
                            .trim_start_matches("//")
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                let joined = joined.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
                for w in CHECK_STOPS {
                    if joined.contains(w) {
                        in_code.push(format!("{}: {w}", path.display()));
                    }
                }
            }
        }
    }
    assert!(in_code.is_empty(), "the app's code says: {in_code:?}");
    // the rule bites
    assert!(!says_a_check_stops("Stopped at the loudness check").is_empty());
    assert!(says_a_check_stops("The output folder cannot be used").is_empty());
}

/// Matchups became Episodes: no words on screen send the owner to a screen that is gone.
#[test]
fn no_words_name_a_gone_screen() {
    let _gpu = gpu();
    let note = bf_app::screens::settings::REMATCH_NOTE;
    assert!(!note.contains("Matchups") && note.contains("Episodes"), "{note}");
    assert!(!note.contains("either sides"), "{note}");
    let shown = texts(&showing(settings::vm()));
    let gone: Vec<&String> = shown.iter().filter(|t| t.contains("Matchups")).collect();
    assert!(gone.is_empty(), "Settings says: {gone:?}");
}
