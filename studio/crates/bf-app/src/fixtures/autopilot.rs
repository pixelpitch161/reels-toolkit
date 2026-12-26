//! View models of the autopilot's screens (UR3, Task 8 of the autopilot plan): the plan before Start, a run that
//! finds, a run's summary and the review wall. Each is built by hand from the desk's fixture (the sample request list
//! and its pairs' health), as the run would leave it; the run's own state code does not make them.
//!
//! Every handle here is an invented sample (`fixtures::requests::SAMPLE`), never a real commenter's.

use std::path::PathBuf;

use bf_core::fightfile::Game;

use super::{desk, drawers};
use crate::model::View;
use crate::model::autopilot::{PairShow, Run, RunPair, Stage, Trust, When, card_key, first_ticked, plan_rows};
use crate::model::history::{RequestLink, VideoFacts};
use crate::model::story;
use crate::seam::sample;
use crate::state::ViewModel;
use crate::state::review::WallSlot;

/// The run's id in the run fixtures.
pub const RUN: u64 = 1;
/// When the fixtures' run started: 9:12 PM on the sample clock's day (`drawers::NOW` is 9:00 PM UTC).
pub const STARTED: u64 = drawers::NOW + 12 * 60;

/// A show from the house rules.
fn show(venue: &str, mood: &str, rematch: bool) -> PairShow {
    PairShow {
        venue: venue.to_string(),
        mood: mood.to_string(),
        theme: "big_top".to_string(),
        bars: 34,
        rematch,
        game: Game::Boxing,
        bar: Default::default(),
        dive: None,
    }
}

fn pair_of(a: &str, b: &str) -> [String; 2] {
    [a.to_string(), b.to_string()]
}

/// The title card of `fighters` as the engine draws it for the plan (the sample's VS card in their colours).
fn card(vm: &ViewModel, fighters: &[String; 2]) -> crate::model::take::Frame {
    let roster = vm.roster.as_ref().expect("the sample roster");
    let entry = |n: &str| roster.fighters.iter().find(|f| f.name == n).expect("a sample fighter");
    let [a, b] = [entry(&fighters[0]), entry(&fighters[1])];
    sample::title_card([a.color, b.color], [&a.mask, &b.mask])
}

/// Autopilot before Start: the sample request list's open requests, the first three Fair ones ticked (Alto Sax vs
/// French Horn, Euphonium vs French Horn, Flute vs Tuba), Piano vs Organ added by hand, each pair's show from the
/// house rules and its title card come; Find fights, I pick; Tonight at 2:00 AM; the PC says when it is idle.
pub fn plan() -> ViewModel {
    let mut vm = desk::vm();
    vm.view = View::Autopilot;
    let rows = plan_rows(&vm.requests.rows, &vm.history, |_| Game::Boxing, |r, _| vm.health_of(r));
    let ticked = first_ticked(&rows, vm.autopilot.book.usual.count);
    let plan = &mut vm.autopilot.plan;
    plan.rows = rows;
    plan.ticked = ticked.into_iter().collect();
    plan.added = vec![pair_of("PIANO", "ORGAN")];
    plan.shows = vec![
        show("jazz_club", "purple", false),
        show("colosseum", "purple", true),
        show("main_event", "purple", true),
        show("concert_hall", "purple", false),
    ];
    vm.autopilot.idle_known = true;
    let pairs = vm.autopilot.plan.pairs();
    for (pair, show) in pairs.iter().zip(vm.autopilot.plan.shows.clone()) {
        let frame = card(&vm, &pair.fighters);
        vm.autopilot.cards.insert(card_key(&pair.fighters, &show), frame);
    }
    vm.status = format!("{} pairs ticked · nothing runs until you press Start", pairs.len());
    vm
}

/// The request link of the sample list's `fight`.
fn link(vm: &ViewModel, fight: &str) -> RequestLink {
    let row = &vm.requests.rows[drawers::row_of(vm, fight)];
    RequestLink {
        fight: fight.to_string(),
        handles: row.asks.iter().map(|a| a.handle.clone()).collect(),
        people: row.people,
        comment: row.example.clone(),
    }
}

/// A pair of the run, waiting.
fn run_pair(vm: &ViewModel, fighters: [String; 2], fight: Option<&str>, show: PairShow) -> RunPair {
    RunPair {
        fighters,
        request: fight.map(|f| link(vm, f)),
        show,
        uneven: None,
        stage: Stage::Waiting,
        handicap: None,
        one_lead_change: false,
        draft: None,
        order: Vec::new(),
        shown: 0,
        post_day: None,
        fixed: Vec::new(),
    }
}

/// The sample engine's fits in the wall's order.
fn found() -> Vec<u64> {
    story::different_order(&sample::stories())
}

/// The run's three pairs as the plan gave them: Flute vs Tuba, Alto Sax vs French Horn, Euphonium vs French Horn.
fn three(vm: &ViewModel) -> Vec<RunPair> {
    vec![
        run_pair(
            vm,
            pair_of("FLUTE", "TUBA"),
            Some("Flute vs Tuba"),
            show("main_event", "purple", true),
        ),
        run_pair(
            vm,
            pair_of("ALTO SAX", "HORN"),
            Some("Alto Sax vs French Horn"),
            show("jazz_club", "purple", false),
        ),
        run_pair(
            vm,
            pair_of("EUPHONIUM", "HORN"),
            Some("Euphonium vs French Horn"),
            show("colosseum", "purple", true),
        ),
    ]
}

/// The run's cards, as the plan asked for them.
fn cards_of(vm: &mut ViewModel) {
    let pairs = vm
        .autopilot
        .book
        .run
        .as_ref()
        .map(|r| r.pairs.clone())
        .unwrap_or_default();
    for p in pairs {
        let frame = card(vm, &p.fighters);
        vm.autopilot.cards.insert(card_key(&p.fighters, &p.show), frame);
    }
}

/// A run started at [`STARTED`] with `pairs`, `trust`, Tonight at 2:00 AM.
fn run(pairs: Vec<RunPair>, trust: Trust) -> Run {
    Run {
        id: RUN,
        version: crate::version::VERSION.to_string(),
        trust,
        when: When::TONIGHT,
        hold_at: Some(STARTED + 5 * 3_600 - 12 * 60),
        started: STARTED,
        pairs,
    }
}

/// Autopilot while the run finds: Flute vs Tuba found (14 fits, on the wall), Alto Sax vs French Horn balancing
/// (step 18 of 29), Euphonium vs French Horn waiting.
pub fn running() -> ViewModel {
    let mut vm = desk::vm();
    vm.view = View::Autopilot;
    vm.autopilot.idle_known = true;
    let mut pairs = three(&vm);
    pairs[0].stage = Stage::OnWall;
    pairs[0].handicap = Some([0.42, 0.56]);
    pairs[0].order = found();
    pairs[1].stage = Stage::Balancing { done: 18, total: 29 };
    vm.autopilot.book.run = Some(run(pairs, Trust::FindIPick));
    // its three fights made ready to watch
    vm.review
        .takes
        .insert(0, crate::state::review::PairTakes { asked: 3, come: 3 });
    vm.autopilot.book.next_run = RUN + 1;
    cards_of(&mut vm);
    vm.status = "Running, pair 2 of 3 · it runs on the free cores while you use the desk".to_string();
    vm
}

/// The day of `drawers::NOW` on this PC's clock: the fixtures' "today".
pub fn today() -> chrono::NaiveDate {
    crate::screens::autopilot::day_at(drawers::NOW)
}

/// The ids of [`summary`]'s three videos in the history.
pub struct SummaryIds {
    pub flute_tuba: u64,
    pub alto_horn: u64,
    pub euphonium_horn: u64,
}

/// Autopilot once the run ended (Ready to post): three videos made with their posting days (today, tomorrow and
/// the day after; Flute vs Tuba already ticked Uploaded), the checks' fixes for two of them, and Flute vs French Horn
/// with no fit.
pub fn summary() -> (ViewModel, SummaryIds) {
    let mut vm = desk::vm();
    vm.view = View::Autopilot;
    vm.autopilot.idle_known = true;
    let mut pairs = three(&vm);
    let mut uneven = run_pair(
        &vm,
        pair_of("FLUTE", "HORN"),
        Some("Flute vs French Horn"),
        show("barn_dance", "purple", false),
    );
    uneven.uneven = Some((1, 0.63));
    uneven.stage = Stage::NoFit {
        reason: "No fight fits: the lead changed hands only once in 8,192 seeds.".to_string(),
    };
    pairs.push(uneven);
    let today = today();
    let order = found();
    let stories = sample::stories();
    let mut ids = Vec::new();
    for (i, p) in pairs.iter_mut().take(3).enumerate() {
        let seed = order[i];
        let story = stories.iter().find(|s| s.seed == seed).expect("a sample fit");
        let stem = format!("{}_{seed}", crate::wording::folder_stem(&p.fighters));
        let folder = drawers::videos().join(&stem);
        let day = today + chrono::Days::new(i as u64);
        let winner = story.winner.map(|w| p.fighters[w].clone());
        let made = STARTED + 5 * 3_600 + i as u64 * 300;
        let id = vm.history.record(p.fighters.clone(), seed, winner, made);
        vm.history.set_video(
            id,
            VideoFacts {
                game: p.show.game,
                page: None,
                venue: p.show.venue.clone(),
                mood: (p.show.venue == "main_event").then(|| p.show.mood.clone()),
                folder: Some(folder.clone()),
                winner_hp: Some(story.winner_hp),
                t_ko: story.t_ko,
                lead_changes: Some(story.lead_changes),
                tags: story::tags(story).iter().map(|t| t.words().to_string()).collect(),
                request: p.request.clone(),
                run: Some(RUN),
                post_day: Some(day),
            },
        );
        p.order = order.clone();
        p.stage = Stage::Done {
            job: 40 + i as u64,
            folder,
        };
        p.post_day = Some(day);
        ids.push(id);
    }
    pairs[0].fixed = vec!["Lowered a sound peak at 0:49.9.".to_string()];
    pairs[2].fixed = vec!["Moved the WHO WINS? text clear of the safe zone.".to_string()];
    vm.history.set_uploaded(ids[0], true);
    vm.autopilot.book.run = Some(run(pairs, Trust::ReadyToPost));
    vm.autopilot.book.next_run = RUN + 1;
    cards_of(&mut vm);
    vm.status = "The run is done: 3 videos made".to_string();
    let ids = SummaryIds {
        flute_tuba: ids[0],
        alto_horn: ids[1],
        euphonium_horn: ids[2],
    };
    (vm, ids)
}

/// Review: the run's Flute vs Tuba on the wall with the first three of its fits (their takes made), the first one
/// heard, highlights on; Alto Sax vs French Horn ready next; Euphonium vs French Horn being found.
pub fn wall() -> ViewModel {
    let mut vm = desk::vm();
    vm.view = View::Review;
    vm.autopilot.idle_known = true;
    let mut pairs = three(&vm);
    let order = found();
    pairs[0].stage = Stage::OnWall;
    pairs[0].order = order.clone();
    pairs[1].stage = Stage::OnWall;
    pairs[1].order = order.clone();
    pairs[2].stage = Stage::Searching { fits: 12, checked: 610 };
    vm.autopilot.book.run = Some(run(pairs, Trust::FindIPick));
    vm.autopilot.book.next_run = RUN + 1;
    let stories = sample::stories();
    vm.review.pair = Some(0);
    vm.review.slots = order
        .iter()
        .take(3)
        .enumerate()
        .map(|(i, &seed)| WallSlot {
            seed,
            take: 101 + i as u64,
            story: stories.iter().find(|s| s.seed == seed).cloned(),
            problem: None,
        })
        .collect();
    vm.review.heard = 0;
    vm.review.highlights = true;
    vm.status = "Pick with 1, 2 or 3 · 2 pairs wait on the wall".to_string();
    vm
}

/// A sample picture for a wall slot's player (the sample take's first frame in the pair's colours).
pub fn wall_frame(vm: &ViewModel, slot: usize) -> crate::model::take::Frame {
    let colors = vm
        .autopilot
        .book
        .run
        .as_ref()
        .and_then(|r| r.pairs.first())
        .and_then(|p| {
            let roster = vm.roster.as_ref()?;
            let c = |n: &str| roster.fighters.iter().find(|f| f.name == n).map(|f| f.color);
            Some([c(&p.fighters[0])?, c(&p.fighters[1])?])
        })
        .unwrap_or([[0x80; 3]; 2]);
    crate::model::take::FrameSource::draw(sample::frames(colors).as_ref(), 30 * (12 + 9 * slot as u32))
}

/// Where the output folder is in these fixtures.
pub fn videos() -> PathBuf {
    drawers::videos()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::autopilot::Phase;

    #[test]
    fn the_autopilot_fixtures_hold_what_they_say() {
        let vm = plan();
        let pairs = vm.autopilot.plan.pairs();
        let fights: Vec<String> = pairs.iter().map(|p| p.fighters.join(" vs ")).collect();
        assert_eq!(
            fights,
            [
                "ALTO SAX vs HORN",
                "EUPHONIUM vs HORN",
                "FLUTE vs TUBA",
                "PIANO vs ORGAN"
            ]
        );
        assert_eq!(vm.autopilot.plan.shows.len(), pairs.len());
        assert_eq!(vm.autopilot.cards.len(), pairs.len());
        assert_eq!(running().autopilot.book.run.unwrap().phase(), Phase::Finding);
        assert_eq!(summary().0.autopilot.book.run.unwrap().phase(), Phase::Ended);
        let wall = wall();
        assert_eq!(wall.review.slots.len(), 3);
        assert_eq!(wall.autopilot.book.run.unwrap().waiting(), 2);
    }
}
