//! The user guide (`packaging/guide/index.html`): its pictures, its quoted labels, its length and its wording.

#[allow(dead_code, reason = "the guide uses only the drawing lock and the harness builders")]
#[path = "ui/common.rs"]
mod common;
#[allow(dead_code, reason = "the guide uses only the wording rule and the fixtures' texts")]
#[path = "ui/wording.rs"]
mod wording;

use std::collections::BTreeSet;
use std::path::PathBuf;

use bf_app::model::desk::{Drawer, RecipeRow, RightPanel};
use bf_app::model::episodes::EpisodeKey;
use bf_app::state::ViewModel;
use common::gpu;

/// Episodes' region at the reference window: between the toolbar (40) and the status bar (24).
const EPISODES: (f32, f32) = (1440.0, 900.0 - 40.0 - 24.0);

fn guide_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../packaging/guide")
}

fn page() -> String {
    std::fs::read_to_string(guide_dir().join("index.html")).expect("the guide's page")
}

/// Every piece of `html` between `open` and the next `close`.
fn between<'h>(html: &'h str, open: &str, close: &str) -> Vec<&'h str> {
    let mut found = Vec::new();
    let mut rest = html;
    while let Some(at) = rest.find(open) {
        let after = &rest[at + open.len()..];
        let Some(end) = after.find(close) else { break };
        found.push(&after[..end]);
        rest = &after[end + close.len()..];
    }
    found
}

/// `html` without its tags, its entities read.
fn plain(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.replace("&nbsp;", " ")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// The page's body, without its style.
fn body(html: &str) -> &str {
    between(html, "<body>", "</body>").first().copied().expect("a body")
}

#[test]
fn every_picture_exists() {
    let html = page();
    let used: BTreeSet<String> = between(&html, "<img src=\"", "\"")
        .into_iter()
        .map(str::to_string)
        .collect();
    assert!(!used.is_empty(), "the guide shows pictures");
    for src in &used {
        assert!(src.starts_with("pictures/"), "{src} is in pictures/");
        assert!(guide_dir().join(src).is_file(), "{src} is a file");
    }
    for entry in std::fs::read_dir(guide_dir().join("pictures")).expect("the pictures folder") {
        let name = format!("pictures/{}", entry.unwrap().file_name().to_string_lossy());
        assert!(used.contains(&name), "{name} is used by the guide");
    }
}

/// The desk in the states the guide describes: each recipe row of each game open, each More, the roster, the fight
/// cards with a take, each drawer (a request open, a video to post, the queue with a stopped video).
fn desk_states() -> Vec<ViewModel> {
    use bf_app::fixtures::{desk, drawers, recipe};
    let mut all = Vec::new();
    for game in bf_app::model::draft::GAMES {
        for &row in RecipeRow::rows(game) {
            for mut vm in [recipe::cards(), recipe::asked(3, 40)] {
                vm.draft.game = game;
                vm.desk.open = Some(row);
                all.push(vm);
            }
        }
    }
    // a Bar Fight whose page was just changed: "Undo"
    let mut new_page = recipe::cards();
    new_page.draft.game = bf_core::fightfile::Game::BarFight;
    new_page.desk.page_before = Some(new_page.draft.bar);
    all.push(new_page);
    for row in [
        RecipeRow::Balance,
        RecipeRow::Fighters,
        RecipeRow::Music,
        RecipeRow::Caption,
    ] {
        let mut vm = recipe::uneven();
        vm.desk.right = RightPanel::More(row);
        all.push(vm);
    }
    // the output folder missing: its words and "Create folder" in the Caption row's More and at the foot
    let mut missing = recipe::vm();
    missing.folder = bf_app::model::library::FolderState::Missing;
    missing.desk.right = RightPanel::More(RecipeRow::Caption);
    all.push(missing);
    let mut roster = recipe::vm();
    roster.desk.open = Some(RecipeRow::Fighters);
    roster.desk.right = RightPanel::Roster { side: 1 };
    all.push(roster);
    all.push(desk::with_take());
    all.push(drawers::requests_open("Flute vs Tuba"));
    // a request whose comments ask for a bar fight
    let mut bar = drawers::requests_open("Flute vs Tuba");
    let at = drawers::row_of(&bar, "Flute vs Tuba");
    for ask in &mut bar.requests.rows[at].asks {
        ask.said.push_str(" in a bar fight");
    }
    all.push(bar);
    all.push(drawers::requests_done());
    all.push(drawers::to_post().0);
    let mut queue = recipe::queue();
    queue.desk.drawer = Some(Drawer::Queue);
    all.push(queue);
    all
}

#[test]
fn every_quoted_label_is_in_the_app() {
    let _gpu = gpu();
    let html = page();
    let quoted: BTreeSet<String> = between(&html, "<b class=\"ui\">", "</b>")
        .into_iter()
        .map(|q| plain(q).trim().to_string())
        .collect();
    assert!(quoted.len() > 20, "the guide quotes the app ({})", quoted.len());
    let mut shown = BTreeSet::new();
    // The desk in each state the guide describes.
    for vm in desk_states() {
        shown.extend(wording::texts(&wording::desk_showing(vm)));
    }
    // Episodes, with a fight selected and with its Delete asked about.
    let (mut episodes, ids) = bf_app::fixtures::drawers::episodes();
    episodes.episodes.selected = Some(EpisodeKey::Fight(ids.flute_tuba));
    let mut deleting = episodes.clone();
    deleting.episodes.asking_delete = true;
    for vm in [episodes, deleting] {
        shown.extend(wording::texts(&wording::slot_showing(
            EPISODES,
            vm,
            bf_app::screens::episodes::show,
        )));
    }
    // Settings in each of its states (updates and removal).
    use bf_app::fixtures::settings;
    let settings = settings::each_update_state().into_iter().map(|(_, vm)| vm).chain([
        settings::vm(),
        settings::asking_removal(),
        settings::removed(),
    ]);
    for vm in settings {
        shown.extend(wording::texts(&wording::showing(vm)));
    }
    // Autopilot: the plan (and its house rules), a run running, its summary, and the review wall.
    use bf_app::fixtures::autopilot;
    let mut rules = autopilot::plan();
    rules.autopilot.plan.editing_rules = true;
    for vm in [
        autopilot::plan(),
        rules,
        autopilot::running(),
        autopilot::summary().0,
        autopilot::wall(),
    ] {
        shown.extend(wording::texts(&wording::showing(vm)));
    }
    // Stage Dive: its setup sheet and its stage menu, over the desk.
    use bf_app::fixtures::dive;
    for vm in [dive::teams(), dive::stages()] {
        shown.extend(wording::texts(&wording::showing(vm)));
    }
    let missing: Vec<&String> = quoted
        .iter()
        .filter(|q| !shown.iter().any(|t| t.contains(q.as_str())))
        .collect();
    assert!(missing.is_empty(), "quoted but not in the app: {missing:?}");
}

/// The page is about the desk: the seven steps of making a video, the drawers, Episodes, Settings and the keys,
/// with the desk's pictures, and nothing of the old five-step screens.
#[test]
fn the_guide_is_about_the_desk() {
    let html = page();
    let headings: Vec<String> = between(&html, "<h2", "</h2>")
        .into_iter()
        .map(|h| plain(&h[h.find('>').map_or(0, |i| i + 1)..]).trim().to_string())
        .collect();
    for name in [
        "1. Request",
        "2. Match-up",
        "3. Balance",
        "4. Seed",
        "5. Music",
        "6. Render",
        "7. Post",
        "The desk",
        "The drawers",
        "Episodes",
        "Settings",
        "Updating",
        "Keys",
        "The autopilot",
        "Stage Dive",
    ] {
        assert!(headings.iter().any(|h| h == name), "a section {name:?} in {headings:?}");
    }
    let pictures: Vec<&str> = between(&html, "<img src=\"pictures/", "\"");
    for file in [
        "1-request.png",
        "2-matchup.png",
        "3-balance.png",
        "4-seed.png",
        "5-music.png",
        "6-render.png",
        "7-post.png",
        "episodes.png",
        "settings.png",
        "update-ready.png",
        "failed-job.png",
        "autopilot.png",
        "review.png",
        "summary.png",
    ] {
        assert!(pictures.contains(&file), "the guide shows {file}");
    }
    assert_eq!(
        pictures.len(),
        14,
        "the desk's eleven pictures and the autopilot's three: {pictures:?}"
    );
    let text = plain(body(&html));
    for old in ["five steps", "the Library", "Matchups", "Search seeds", "Go to render"] {
        assert!(!text.contains(old), "the old page's {old:?}");
    }
    // the keys card names every key of the desk
    for key in ["R", "P", "Q", "N", "H", "F", "S", "Enter", "Ctrl+Enter", "Esc"] {
        assert!(
            html.contains(&format!("<td class=\"key\">{key}</td>")),
            "the keys card has {key}"
        );
    }
}

#[test]
fn no_command_lines() {
    let html = page();
    for tag in ["<code", "<pre", "<kbd", "<script"] {
        assert!(!html.contains(tag), "no {tag}");
    }
    let text = plain(body(&html)).to_lowercase();
    let words: Vec<&str> = text
        .split(|c: char| !(c.is_alphanumeric() || c == '.' || c == '-'))
        .filter(|w| !w.is_empty())
        .collect();
    for bad in ["cargo", "git", "powershell", "cmd"] {
        assert!(!words.iter().any(|w| w.trim_end_matches('.') == bad), "no {bad:?}");
    }
    for (i, w) in words.iter().enumerate() {
        if w.ends_with(".exe") {
            let next = words.get(i + 1).copied().unwrap_or("");
            assert!(!next.starts_with('-') && !next.starts_with('/'), "{w} {next}");
        }
    }
    assert!(
        !text.contains(".exe -") && !text.contains(".exe /"),
        "no option after an .exe"
    );
}

#[test]
fn the_guide_is_short() {
    let html = page();
    let words = plain(body(&html)).split_whitespace().count();
    // (1,850 for Boxing, 300 for the second game's section and 150 for the third's)
    assert!(words <= 2300, "{words} words");
}

#[test]
fn the_wording_rule() {
    let html = page();
    let names = wording::name_words(&bf_app::fixtures::base::vm());
    let mut bad = Vec::new();
    for level in ["h1", "h2", "h3"] {
        for heading in between(&html, &format!("<{level}>"), &format!("</{level}>")) {
            let text = plain(heading);
            let broke = wording::breaks(text.trim(), &names);
            if !broke.is_empty() {
                bad.push(format!("{text:?}: {broke:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The section of `html` under the heading with `id`, up to the next heading, as plain words.
fn section(html: &str, id: &str) -> String {
    let start = html
        .find(&format!("<h2 id=\"{id}\">"))
        .unwrap_or_else(|| panic!("a section {id:?}"));
    let rest = &html[start + 4..];
    let words = plain(&rest[..rest.find("<h2").unwrap_or(rest.len())]);
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The autopilot's section says what the run does: the three settings of how far it may go, the three times it
/// renders, the wall's keys, and that desk videos go first.
#[test]
fn the_guide_says_what_the_autopilot_does() {
    let html = page();
    let autopilot = section(&html, "autopilot");
    for words in [
        "Find fights, I pick",
        "Render the best",
        "Ready to post",
        "Now",
        "When the PC is idle",
        "Tonight",
        "Start the run",
        "Start by itself",
        "Make it anyway",
        "go first",
    ] {
        assert!(autopilot.contains(words), "{words:?} in: {autopilot}");
    }
    for key in ["1, 2, 3", "Left, Right", "M", "H", "X", "Space"] {
        assert!(
            html.contains(&format!("<td class=\"key\">{key}</td>")),
            "the wall's keys have {key}"
        );
    }
}

/// The guide says what the desk does now: the Requests chips filter the list (they do not sort it), Updating names
/// the toolbar's Update button, and a missing output folder is created from the Caption row's More.
#[test]
fn the_guide_says_what_the_desk_does_now() {
    let html = page();
    let request = section(&html, "request");
    assert!(!request.contains("sort the list"), "the chips filter: {request}");
    assert!(request.contains("filter the list"), "{request}");
    let updating = section(&html, "updating");
    assert!(
        updating.contains("Update button") && updating.contains("toolbar"),
        "{updating}"
    );
    let wrong = section(&html, "wrong");
    for words in ["Create folder", "Change folder", "Caption", "More"] {
        assert!(wrong.contains(words), "{words:?} in: {wrong}");
    }
}
