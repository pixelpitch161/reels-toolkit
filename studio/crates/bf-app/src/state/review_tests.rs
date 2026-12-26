//! The review wall's state tests (`review.rs`): a run built straight into the book, then `dispatch` and `apply`.

use super::review::{WallAction, WallCmd};
use super::tests::{
    checking, count, go, health_checks, horn_trombone, is_stop_health, picture, quiet, ready, sent, story_with,
};
use super::*;
use crate::model::autopilot::{PairShow, Run, RunPair, Stage, Trust, When};
use crate::model::queue::Hold;
use crate::model::take::TransportAction;
use crate::seam::WallTake;

/// A pair of FLUTE vs TROMBONE at `stage`, with the desk's draft as its fight and `order` as its fits.
fn pair(s: &AppState, stage: Stage, order: &[u64]) -> RunPair {
    RunPair {
        fighters: s.vm.draft.fighters.clone(),
        request: None,
        show: PairShow {
            venue: bf_core::fightfile::VENUES[1].to_string(),
            mood: bf_core::fightfile::VENUE_MOODS[0].to_string(),
            theme: s.vm.draft.theme.clone(),
            bars: s.vm.draft.bars,
            rematch: false,
            game: bf_core::fightfile::Game::Boxing,
            bar: Default::default(),
            dive: None,
        },
        uneven: None,
        stage,
        handicap: Some([1.0, 1.0]),
        one_lead_change: false,
        draft: Some(s.vm.draft.clone()),
        order: order.to_vec(),
        shown: 0,
        post_day: None,
        fixed: Vec::new(),
    }
}

/// A ready app with a run of these pairs in its book.
fn with_run(pairs: impl FnOnce(&AppState) -> Vec<RunPair>) -> AppState {
    let mut s = ready();
    let pairs = pairs(&s);
    s.vm.autopilot.book.run = Some(Run {
        id: 1,
        version: crate::version::VERSION.to_string(),
        trust: Trust::FindIPick,
        when: When::Now,
        hold_at: None,
        started: 0,
        pairs,
    });
    s
}

/// Three pairs: Searching, OnWall (seeds 11 to 17), OnWall (seeds 21 to 23).
fn three() -> AppState {
    with_run(|s| {
        vec![
            pair(s, Stage::Searching { fits: 3, checked: 100 }, &[]),
            pair(s, Stage::OnWall, &[11, 12, 13, 14, 15, 16, 17]),
            pair(s, Stage::OnWall, &[21, 22, 23]),
        ]
    })
}

fn stage(s: &AppState, i: usize) -> Stage {
    s.vm.autopilot.book.run.as_ref().unwrap().pairs[i].stage.clone()
}

/// The wall's own commands among `effects`, in order.
fn wall(effects: &[Effect]) -> Vec<WallCmd> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::Wall(c) => Some(c.clone()),
            _ => None,
        })
        .collect()
}

/// The takes of the last `WallTakes` among `effects`.
fn wall_takes(effects: &[Effect]) -> Vec<WallTake> {
    sent(effects)
        .into_iter()
        .filter_map(|c| match c {
            Command::WallTakes { takes } => Some(takes),
            _ => None,
        })
        .next_back()
        .expect("a WallTakes")
}

/// An `Enqueue`'s seed, fighters, run and hold.
type Queued = (Option<u64>, [String; 2], Option<u64>, Option<Hold>);

/// Each `Enqueue` among `effects`.
fn enqueued(effects: &[Effect]) -> Vec<Queued> {
    sent(effects)
        .into_iter()
        .filter_map(|c| match c {
            Command::Enqueue { draft, facts, hold, .. } => {
                Some((draft.seed, draft.fighters, facts.and_then(|f| f.run), hold))
            }
            _ => None,
        })
        .collect()
}

fn seeds(takes: &[WallTake]) -> Vec<Option<u64>> {
    takes.iter().map(|t| t.draft.seed).collect()
}

fn slot_seeds(s: &AppState) -> Vec<u64> {
    s.vm.review.slots.iter().map(|w| w.seed).collect()
}

fn act(s: &mut AppState, a: WallAction) -> Vec<Effect> {
    s.dispatch(Action::Wall(a))
}

/// The wall's pictures and sounds for every slot shown.
fn answer_all(s: &mut AppState) -> Vec<Effect> {
    let mut fx = Vec::new();
    for slot in s.vm.review.slots.clone() {
        fx.extend(s.apply(picture(slot.take, story_with(slot.seed, 3.0, Some(0)))));
        fx.extend(s.apply(Event::TakeSound {
            take: slot.take,
            audio: quiet(),
            music: MusicView {
                checks: Vec::new(),
                lanes: Vec::new(),
                markers: Vec::new(),
            },
        }));
    }
    fx
}

#[test]
fn the_wall_shows_the_first_pair_waiting() {
    let mut s = three();
    let fx = go(&mut s, View::Review);
    assert_eq!(s.vm.review.pair, Some(1), "the first OnWall pair in run order");
    assert_eq!(slot_seeds(&s), [11, 12, 13]);
    assert_eq!(s.vm.review.heard, 0);
    let takes = wall_takes(&fx);
    assert_eq!(
        seeds(&takes),
        [Some(11), Some(12), Some(13), Some(21), Some(22), Some(23)],
        "its three and the next pair's first three"
    );
    let ids: std::collections::BTreeSet<_> = takes.iter().map(|t| t.take).collect();
    assert_eq!(ids.len(), 6, "each its own take");
    assert!(takes.iter().all(|t| s.wall_owns(t.take)));
    assert_eq!(takes[0].draft.fighters, s.vm.draft.fighters);
    assert_eq!(s.vm.review.slots[0].take, takes[0].take);
    // No pair on the wall: the first Skipped shows.
    let mut s = with_run(|s| {
        vec![
            pair(s, Stage::Picked { seed: 4 }, &[4, 5, 6]),
            pair(s, Stage::Skipped, &[31, 32]),
        ]
    });
    go(&mut s, View::Review);
    assert_eq!(s.vm.review.pair, Some(1));
    assert_eq!(slot_seeds(&s), [31, 32], "fewer when fewer fit");
    // No run: nothing shows and nothing is asked.
    let mut s = ready();
    let fx = go(&mut s, View::Review);
    assert_eq!(s.vm.review.pair, None);
    assert!(sent(&fx).is_empty());
}

#[test]
fn takes_load_into_their_slots() {
    let mut s = three();
    // The desk's own take, asked before the wall's.
    let desk = s.dispatch(Action::SelectSeed(7));
    let desk_take = super::tests::take_of(&desk);
    go(&mut s, View::Review);
    let slot = s.vm.review.slots[1].clone();
    assert_ne!(slot.take, desk_take);
    assert!(!s.wall_owns(desk_take));
    let fx = s.apply(picture(slot.take, story_with(12, 3.0, Some(1))));
    assert!(
        fx.iter().all(|e| !matches!(e, Effect::Player(_))),
        "the desk's player is not told"
    );
    assert!(
        matches!(&wall(&fx)[..], [WallCmd::Load { slot: 1, take, moments: Some(_), .. }] if *take == slot.take),
        "{fx:?}"
    );
    assert_eq!(s.vm.review.slots[1].story.as_ref().map(|t| t.seed), Some(12));
    assert_eq!(s.vm.take.story, None, "the desk's take is untouched");
    let fx = s.apply(Event::TakeSound {
        take: slot.take,
        audio: quiet(),
        music: MusicView {
            checks: Vec::new(),
            lanes: Vec::new(),
            markers: Vec::new(),
        },
    });
    assert!(matches!(&wall(&fx)[..], [WallCmd::Sound { slot: 1, .. }]), "{fx:?}");
    assert!(fx.iter().all(|e| !matches!(e, Effect::Player(_))));
    let fx = s.apply(Event::TakeFailed {
        take: s.vm.review.slots[2].take,
        problem: "Seed 13 could not be made.".to_string(),
    });
    assert!(wall(&fx).is_empty());
    assert_eq!(
        s.vm.review.slots[2].problem.as_deref(),
        Some("Seed 13 could not be made.")
    );
    assert_eq!(s.vm.take.problem, None);
    // The desk's take still reaches the desk, not the wall.
    let fx = s.apply(picture(desk_take, story_with(7, 3.0, Some(0))));
    assert!(wall(&fx).is_empty());
    assert!(fx.iter().any(|e| matches!(e, Effect::Player(PlayerCmd::Load { .. }))));
    assert_eq!(s.vm.take.story.as_ref().map(|t| t.seed), Some(7));
}

#[test]
fn the_sound_follows_the_pointer() {
    let mut s = three();
    let fx = go(&mut s, View::Review);
    assert!(
        wall(&fx).contains(&WallCmd::Listen(Some(0))),
        "the first, until the pointer moves"
    );
    let fx = act(&mut s, WallAction::Listen(2));
    assert_eq!(s.vm.review.heard, 2);
    assert_eq!(wall(&fx), [WallCmd::Listen(Some(2))]);
    assert!(
        wall(&act(&mut s, WallAction::Listen(2))).is_empty(),
        "the same slot again"
    );
    act(&mut s, WallAction::ListenStep(1));
    assert_eq!(s.vm.review.heard, 0, "Right from the last wraps to the first");
    let fx = act(&mut s, WallAction::ListenStep(-1));
    assert_eq!(s.vm.review.heard, 2, "Left from the first wraps to the last");
    assert_eq!(wall(&fx), [WallCmd::Listen(Some(2))]);
    assert!(wall(&act(&mut s, WallAction::Listen(5))).is_empty(), "no such slot");
    assert_eq!(s.vm.review.heard, 2);
}

#[test]
fn a_pick_queues_and_brings_the_next_pair() {
    let mut s = three();
    go(&mut s, View::Review);
    // A slot whose picture has not come cannot be picked.
    act(&mut s, WallAction::Pick(1));
    assert_eq!(stage(&s, 1), Stage::OnWall);
    answer_all(&mut s);
    act(&mut s, WallAction::Listen(2));
    let fx = act(&mut s, WallAction::Pick(1));
    assert_eq!(stage(&s, 1), Stage::Picked { seed: 12 });
    // The pick joins the queue once, as the run's video (`autopilot_pick`), with no hold for a run of When Now.
    assert_eq!(enqueued(&fx), [(Some(12), s.vm.draft.fighters.clone(), Some(1), None)]);
    assert_eq!(s.vm.review.pair, Some(2), "the next pair");
    assert_eq!(slot_seeds(&s), [21, 22, 23]);
    assert_eq!(s.vm.review.heard, 0);
    assert_eq!(seeds(&wall_takes(&fx)), [Some(21), Some(22), Some(23)]);
    // The last pair picked: the wall is empty and its takes silenced.
    answer_all(&mut s);
    let fx = act(&mut s, WallAction::Pick(0));
    assert_eq!(stage(&s, 2), Stage::Picked { seed: 21 });
    assert_eq!(s.vm.review.pair, None);
    assert!(s.vm.review.slots.is_empty());
    assert!(wall_takes(&fx).is_empty());
    assert!(wall(&fx).contains(&WallCmd::Clear));
}

#[test]
fn more_shows_the_next_three() {
    let mut s = three();
    go(&mut s, View::Review);
    let first: Vec<_> = s.vm.review.slots.iter().map(|w| w.take).collect();
    let fx = act(&mut s, WallAction::More);
    assert_eq!(slot_seeds(&s), [14, 15, 16]);
    assert_eq!(s.vm.autopilot.book.run.as_ref().unwrap().pairs[1].shown, 3);
    assert_eq!(seeds(&wall_takes(&fx))[..3], [Some(14), Some(15), Some(16)]);
    assert!(s.vm.review.slots.iter().all(|w| !first.contains(&w.take)), "new takes");
    act(&mut s, WallAction::More);
    assert_eq!(slot_seeds(&s), [17]);
    // After the last three, back to the first three (their takes made again).
    let fx = act(&mut s, WallAction::More);
    assert_eq!(slot_seeds(&s), [11, 12, 13]);
    assert_eq!(s.vm.autopilot.book.run.as_ref().unwrap().pairs[1].shown, 0);
    assert_eq!(seeds(&wall_takes(&fx))[..3], [Some(11), Some(12), Some(13)]);
}

/// W3: M goes round, so a fight liked among the first three comes back; with three fits or fewer it does nothing.
#[test]
fn more_goes_back_to_the_first_three() {
    let mut s = with_run(|s| vec![pair(s, Stage::OnWall, &[11, 12, 13, 14, 15, 16])]);
    go(&mut s, View::Review);
    act(&mut s, WallAction::More);
    assert_eq!(slot_seeds(&s), [14, 15, 16]);
    act(&mut s, WallAction::More);
    assert_eq!(slot_seeds(&s), [11, 12, 13], "the first three again");
    // Three fits: nothing to show more of.
    let mut s = with_run(|s| vec![pair(s, Stage::OnWall, &[11, 12, 13])]);
    go(&mut s, View::Review);
    let fx = act(&mut s, WallAction::More);
    assert!(
        fx.iter().all(|e| !matches!(e, Effect::Wall(_) | Effect::Send(_))),
        "{fx:?}"
    );
    assert_eq!(slot_seeds(&s), [11, 12, 13]);
}

/// W2: the next pair is made ready while the current one shows: a pair reaching the wall gets its takes asked,
/// and the shown pair's takes and the players are left as they are.
#[test]
fn a_pair_reaching_the_wall_is_made_ready_ahead() {
    let mut s = with_run(|s| {
        vec![
            pair(s, Stage::OnWall, &[11, 12, 13]),
            pair(s, Stage::Searching { fits: 3, checked: 100 }, &[]),
        ]
    });
    let fx = go(&mut s, View::Review);
    assert_eq!(seeds(&wall_takes(&fx)), [Some(11), Some(12), Some(13)]);
    let mine: Vec<_> = s.vm.review.slots.iter().map(|w| w.take).collect();
    let run = s.vm.autopilot.book.run.as_mut().unwrap();
    run.pairs[1].stage = Stage::OnWall;
    run.pairs[1].order = vec![21, 22, 23];
    let mut fx = Vec::new();
    s.wall_tick(&mut fx);
    let takes = wall_takes(&fx);
    assert_eq!(
        seeds(&takes),
        [Some(11), Some(12), Some(13), Some(21), Some(22), Some(23)]
    );
    assert_eq!(
        takes[..3].iter().map(|t| t.take).collect::<Vec<_>>(),
        mine,
        "pair 0's takes kept"
    );
    assert!(wall(&fx).is_empty(), "the players are left alone: {fx:?}");
    assert_eq!(s.vm.review.slots.iter().map(|w| w.take).collect::<Vec<_>>(), mine);
    // Nothing changed: nothing asked again.
    let mut fx = Vec::new();
    s.wall_tick(&mut fx);
    assert!(sent(&fx).is_empty(), "{fx:?}");
}

/// W2: a run makes its pairs ready to watch with Review closed; nothing plays until Review opens, and then what
/// came shows at once.
#[test]
fn a_run_makes_its_pairs_ready_with_review_closed() {
    let searching = Stage::Searching { fits: 3, checked: 100 };
    let mut s = with_run(|s| {
        vec![
            pair(s, searching.clone(), &[]),
            pair(s, searching.clone(), &[]),
            pair(s, searching.clone(), &[]),
        ]
    });
    go(&mut s, View::Autopilot);
    let found = |s: &mut AppState, i: usize, order: &[u64]| {
        let p = &mut s.vm.autopilot.book.run.as_mut().unwrap().pairs[i];
        p.stage = Stage::OnWall;
        p.order = order.to_vec();
    };
    found(&mut s, 0, &[11, 12, 13]);
    let mut fx = Vec::new();
    s.wall_tick(&mut fx);
    let first = wall_takes(&fx);
    assert_eq!(seeds(&first), [Some(11), Some(12), Some(13)]);
    assert!(wall(&fx).is_empty(), "nothing into the players: {fx:?}");
    found(&mut s, 1, &[21, 22, 23]);
    let mut fx = Vec::new();
    s.wall_tick(&mut fx);
    let takes = wall_takes(&fx);
    assert_eq!(
        seeds(&takes),
        [Some(11), Some(12), Some(13), Some(21), Some(22), Some(23)]
    );
    assert_eq!(takes[0].take, first[0].take, "kept");
    assert!(wall(&fx).is_empty(), "{fx:?}");
    // The third pair is beyond the next: not yet.
    found(&mut s, 2, &[31, 32, 33]);
    let mut fx = Vec::new();
    s.wall_tick(&mut fx);
    assert!(sent(&fx).is_empty(), "{fx:?}");
    // A picture and a sound come: kept, nothing loaded or heard.
    let take = takes[0].take;
    let mut fx = s.apply(picture(take, story_with(11, 3.0, Some(0))));
    fx.extend(s.apply(Event::TakeSound {
        take,
        audio: quiet(),
        music: MusicView {
            checks: Vec::new(),
            lanes: Vec::new(),
            markers: Vec::new(),
        },
    }));
    assert!(
        fx.iter().all(|e| !matches!(e, Effect::Wall(_) | Effect::Player(_))),
        "{fx:?}"
    );
    // Review opens: the pair shows with what came, at once, and nothing is asked again.
    let fx = go(&mut s, View::Review);
    assert_eq!(s.vm.review.pair, Some(0));
    assert_eq!(s.vm.review.slots[0].story.as_ref().map(|t| t.seed), Some(11));
    let cmds = wall(&fx);
    assert!(
        cmds.iter()
            .any(|c| matches!(c, WallCmd::Load { slot: 0, take: t, .. } if *t == take)),
        "{cmds:?}"
    );
    assert!(
        cmds.iter().any(|c| matches!(c, WallCmd::Sound { slot: 0, .. })),
        "{cmds:?}"
    );
    assert!(cmds.contains(&WallCmd::Listen(Some(0))), "{cmds:?}");
    assert!(cmds.contains(&WallCmd::Pause(false)), "{cmds:?}");
    assert!(sent(&fx).is_empty(), "{fx:?}");
}

/// W5: a new run's pair is never shown an earlier run's take, even of the same seed.
#[test]
fn a_new_run_forgets_the_old_runs_takes() {
    let mut s = with_run(|s| vec![pair(s, Stage::OnWall, &[11, 12, 13])]);
    go(&mut s, View::Review);
    let old: Vec<_> = s.vm.review.slots.iter().map(|w| w.take).collect();
    s.apply(picture(old[1], story_with(12, 3.0, Some(0))));
    let others = ["TUBA".to_string(), "FLUTE".to_string()];
    let mut p = pair(&s, Stage::OnWall, &[12, 40, 41]);
    p.fighters = others.clone();
    p.draft.as_mut().unwrap().fighters = others.clone();
    s.vm.autopilot.book.run = Some(Run {
        id: 2,
        version: crate::version::VERSION.to_string(),
        trust: Trust::FindIPick,
        when: When::Now,
        hold_at: None,
        started: 0,
        pairs: vec![p],
    });
    let mut fx = Vec::new();
    s.wall_tick(&mut fx);
    let takes = wall_takes(&fx);
    assert_eq!(seeds(&takes), [Some(12), Some(40), Some(41)]);
    assert!(takes.iter().all(|t| !old.contains(&t.take)), "none reused");
    assert!(takes.iter().all(|t| t.draft.fighters == others));
    assert!(
        s.vm.review.slots.iter().all(|w| w.story.is_none()),
        "nothing of run 1 shows"
    );
    assert!(old.iter().all(|&t| !s.wall_owns(t)), "run 1's takes are not the wall's");
}

#[test]
fn skip_brings_the_pair_back_after_the_others() {
    let mut s = with_run(|s| {
        vec![
            pair(s, Stage::OnWall, &[11, 12, 13]),
            pair(s, Stage::OnWall, &[21, 22, 23]),
            pair(s, Stage::OnWall, &[31, 32, 33]),
        ]
    });
    go(&mut s, View::Review);
    assert_eq!(s.vm.review.pair, Some(0));
    act(&mut s, WallAction::Skip);
    assert_eq!(stage(&s, 0), Stage::Skipped);
    assert_eq!(s.vm.review.pair, Some(1));
    act(&mut s, WallAction::Skip);
    assert_eq!(s.vm.review.pair, Some(2));
    act(&mut s, WallAction::Skip);
    assert_eq!(s.vm.review.pair, Some(0), "back after the others");
    act(&mut s, WallAction::Skip);
    assert_eq!(s.vm.review.pair, Some(1), "skipped again: the next skipped one");
    // A lone pair skipped stays.
    let mut s = with_run(|s| vec![pair(s, Stage::OnWall, &[11])]);
    go(&mut s, View::Review);
    act(&mut s, WallAction::Skip);
    assert_eq!(s.vm.review.pair, Some(0));
    assert_eq!(stage(&s, 0), Stage::Skipped);
}

#[test]
fn space_and_h_reach_all_three() {
    let mut s = three();
    go(&mut s, View::Review);
    answer_all(&mut s);
    let fx = act(&mut s, WallAction::PauseAll);
    assert!(s.vm.review.paused);
    assert_eq!(wall(&fx), [WallCmd::Pause(true)]);
    let fx = act(&mut s, WallAction::PauseAll);
    assert!(!s.vm.review.paused);
    assert_eq!(wall(&fx), [WallCmd::Pause(false)]);
    // Highlights loop from the start (the design); H shows the whole fights, and H again the highlights.
    assert!(s.vm.review.highlights);
    let fx = act(&mut s, WallAction::Highlights);
    assert!(!s.vm.review.highlights);
    assert!(
        wall(&fx)
            .iter()
            .all(|c| matches!(c, WallCmd::Moments { moments: None, .. }))
    );
    assert_eq!(wall(&fx).len(), 3);
    let fx = act(&mut s, WallAction::Highlights);
    assert!(s.vm.review.highlights);
    let moments: Vec<_> = wall(&fx)
        .into_iter()
        .map(|c| match c {
            WallCmd::Moments { slot, moments } => (slot, moments.is_some_and(|m| !m.is_empty())),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(moments, [(0, true), (1, true), (2, true)]);
    // With Highlights on, a picture that comes loads with its moments.
    let fx = act(&mut s, WallAction::More);
    assert!(
        wall(&fx).iter().all(|c| !matches!(c, WallCmd::Load { .. })),
        "nothing here yet"
    );
    let take = s.vm.review.slots[0].take;
    let fx = s.apply(picture(take, story_with(14, 3.0, Some(0))));
    assert!(matches!(
        &wall(&fx)[..],
        [WallCmd::Load {
            slot: 0,
            moments: Some(_),
            ..
        }]
    ));
}

/// The design: each fight on the wall loops its highlights from the start; H shows the whole fight.
#[test]
fn the_wall_loops_highlights_from_the_start() {
    let mut s = three();
    go(&mut s, View::Review);
    assert!(s.vm.review.highlights);
    let take = s.vm.review.slots[0].take;
    let fx = s.apply(picture(take, story_with(11, 3.0, Some(0))));
    assert!(
        matches!(&wall(&fx)[..], [WallCmd::Load { slot: 0, moments: Some(m), .. }] if !m.is_empty()),
        "{fx:?}"
    );
}

#[test]
fn leaving_review_pauses_the_wall() {
    let mut s = three();
    go(&mut s, View::Review);
    let fx = go(&mut s, View::Desk);
    let cmds = wall(&fx);
    assert!(cmds.contains(&WallCmd::Pause(true)), "{cmds:?}");
    assert!(cmds.contains(&WallCmd::Listen(None)), "{cmds:?}");
    // Coming back plays the same pair again, heard as it was.
    act(&mut s, WallAction::Listen(1));
    let before = s.vm.review.slots.clone();
    let fx = go(&mut s, View::Review);
    assert_eq!(s.vm.review.slots, before);
    let cmds = wall(&fx);
    assert!(cmds.contains(&WallCmd::Pause(false)), "{cmds:?}");
    assert!(cmds.contains(&WallCmd::Listen(Some(1))), "{cmds:?}");
    assert!(sent(&fx).is_empty(), "no takes asked again");
}

/// The desk can also take over by itself: a fight asked for from the queue that opens while Review is up. The wall
/// pauses and goes silent as when the owner leaves it, so the two never play over one another.
#[test]
fn a_fight_that_opens_over_review_pauses_the_wall() {
    let mut s = three();
    let id = s.vm.queue.add(crate::model::queue::JobSpec {
        title: "Tuba vs Bass drum".to_string(),
        colors: [[1, 2, 3], [4, 5, 6]],
        theme: "Big top".to_string(),
        seed: 9120,
        fight_toml: "seed = 9120\n".to_string(),
        out_root: s.vm.settings.output_folder.clone(),
        fighters: None,
        facts: None,
        show: None,
        hold: None,
    });
    s.dispatch(Action::Queue(QueueAction::OpenIn { id, row: None }));
    go(&mut s, View::Review);
    let draft = Draft {
        seed: Some(9120),
        ..s.vm.draft.clone()
    };
    let fx = s.apply(Event::FightOpened {
        draft: Box::new(draft),
        title: "Flute vs Trombone, seed 9120".to_string(),
    });
    assert_eq!(s.vm.view, View::Desk);
    let cmds = wall(&fx);
    assert!(cmds.contains(&WallCmd::Pause(true)), "{cmds:?}");
    assert!(cmds.contains(&WallCmd::Listen(None)), "{cmds:?}");
}

#[test]
fn opening_review_pauses_the_desk_preview() {
    let mut s = three();
    let mut playing = super::tests::transport(10, SoundState::Ready);
    playing.playing = true;
    s.player_view(playing, None);
    let fx = go(&mut s, View::Review);
    assert!(
        fx.iter()
            .any(|e| matches!(e, Effect::Player(PlayerCmd::Transport(TransportAction::PlayPause)))),
        "{fx:?}"
    );
    // A paused desk preview is left alone.
    let mut s = three();
    s.player_view(super::tests::transport(10, SoundState::Ready), None);
    let fx = go(&mut s, View::Review);
    assert!(fx.iter().all(|e| !matches!(e, Effect::Player(_))), "{fx:?}");
}

/// The wall's fights play as the desk's preview does: the engine is told to give way (`wall_playing`), and the health
/// check waits until the wall is paused or left.
#[test]
fn a_playing_wall_stops_the_health_check() {
    let (mut s, _) = checking();
    let on_wall = with_run(|s| vec![pair(s, Stage::OnWall, &[11, 12, 13])]);
    s.vm.autopilot.book.run = on_wall.vm.autopilot.book.run;
    go(&mut s, View::Review);
    assert!(!s.wall_playing(), "no fight has come yet");
    assert_eq!(s.vm.health.running, Some(horn_trombone()));
    let fx = answer_all(&mut s);
    assert!(s.wall_playing());
    assert_eq!(count(&fx, is_stop_health), 1);
    let fx = s.apply(Event::HealthStopped { pair: horn_trombone() });
    assert!(health_checks(&fx).is_empty(), "not while the wall plays");
    // Paused, it goes on.
    let fx = act(&mut s, WallAction::PauseAll);
    assert!(!s.wall_playing());
    assert_eq!(health_checks(&fx), [horn_trombone()]);
    // Played again, it stops; left, it goes on.
    let fx = act(&mut s, WallAction::PauseAll);
    assert_eq!((s.wall_playing(), count(&fx, is_stop_health)), (true, 1));
    s.apply(Event::HealthStopped { pair: horn_trombone() });
    let fx = go(&mut s, View::Episodes);
    assert!(!s.wall_playing());
    assert_eq!(health_checks(&fx), [horn_trombone()]);
}

#[test]
fn stills_show_the_card_frames() {
    let mut s = three();
    go(&mut s, View::Review);
    answer_all(&mut s);
    act(&mut s, WallAction::Listen(1));
    let fx = act(&mut s, WallAction::Stills);
    assert!(s.vm.review.stills);
    let stills: Vec<_> = wall(&fx)
        .into_iter()
        .map(|c| match c {
            WallCmd::Stills { slot, times } => (slot, times),
            other => panic!("{other:?}"),
        })
        .collect();
    let times = |seed| crate::model::story::card_times(&story_with(seed, 3.0, Some(0))).unwrap();
    assert_eq!(stills, [(0, times(11)), (2, times(13))], "the muted ones only");
    assert!(wall(&act(&mut s, WallAction::Stills)).is_empty(), "once");
    // Hearing another: it plays again and the one left shows its stills.
    let fx = act(&mut s, WallAction::Listen(0));
    let cmds = wall(&fx);
    assert!(
        cmds.iter().any(|c| matches!(c, WallCmd::Load { slot: 0, .. })),
        "{cmds:?}"
    );
    assert!(
        cmds.contains(&WallCmd::Stills {
            slot: 1,
            times: times(12)
        }),
        "{cmds:?}"
    );
    // Until the next pair.
    answer_all(&mut s);
    act(&mut s, WallAction::Pick(0));
    assert!(!s.vm.review.stills);
}
