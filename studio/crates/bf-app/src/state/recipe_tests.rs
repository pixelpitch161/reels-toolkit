//! State tests of the recipe, the fight cards and More, and the Queue drawer (Tasks 9, 10 and 14).

#[allow(unused_imports)]
use super::tests::*;
use super::*;
use crate::model::desk::RightPanel;
use crate::model::draft::ShowChoices;
use crate::model::history::{FightDetails, VideoFacts};
use crate::seam::sample;

/// The desk's fixture as a state: the sample request list, FLUTE vs TROMBONE.
fn desk() -> AppState {
    AppState::showing(crate::fixtures::desk::vm())
}

/// Records an uploaded FLUTE vs TUBA fight won by Flute in the Colosseum, in `theme`, made at `made`.
fn uploaded_flute_tuba(s: &mut AppState, theme: &str, venue: &str, made: u64) {
    let pair = ["FLUTE".to_string(), "TUBA".to_string()];
    let details = FightDetails {
        tempo_bpm: 130.0,
        theme: theme.to_string(),
        handicap: vec![1.0, 1.0],
    };
    let id =
        s.vm.history
            .record_with(pair, 7 + made, Some(details), Some("FLUTE".to_string()), made);
    s.vm.history.set_video(
        id,
        VideoFacts {
            venue: venue.to_string(),
            mood: None,
            folder: None,
            winner_hp: Some(4.0),
            t_ko: Some(50.8),
            lead_changes: Some(4),
            tags: Vec::new(),
            request: None,
            run: None,
            post_day: None,
        },
    );
    s.vm.history.set_uploaded(id, true);
}

/// A second theme in the sample roster (which has only `big_top`): a copy named "sea_shanty".
fn other_theme(s: &mut AppState) -> String {
    let roster = s.vm.roster.as_mut().expect("a roster");
    let mut theme = roster.themes[0].clone();
    theme.name = "sea_shanty".to_string();
    roster.themes.push(theme);
    "sea_shanty".to_string()
}

#[test]
fn a_rematch_keeps_the_last_arena_and_theme() {
    let mut s = desk();
    let start_theme = s.vm.draft.theme.clone();
    let theme = other_theme(&mut s);
    // an older uploaded fight in the Main Event, the newest in the Colosseum
    uploaded_flute_tuba(&mut s, &start_theme, "main_event", 1);
    uploaded_flute_tuba(&mut s, &theme, "colosseum", 2);
    s.vm.settings.rematch_text = false;
    assert_eq!(s.vm.last_time(), None, "Flute vs Trombone was never uploaded");

    // starting it from the request list
    let row =
        s.vm.requests
            .rows
            .iter()
            .position(|r| r.fight == "Flute vs Tuba")
            .expect("the sample list asks for Flute vs Tuba");
    s.dispatch(Action::StartRequest(row));
    let d = &s.vm.draft;
    assert_eq!(d.fighters, ["FLUTE".to_string(), "TUBA".to_string()]);
    assert_eq!((d.venue.as_str(), d.theme.as_str()), ("colosseum", theme.as_str()));
    assert!(
        s.vm.show_choices().rematch_text,
        "REMATCH on, though Settings' default is off"
    );
    assert_eq!(s.vm.last_time().as_deref(), Some("Last time: Flute won, in Colosseum"));

    // starting it from the fighters, the other way round
    let mut s = desk();
    other_theme(&mut s);
    uploaded_flute_tuba(&mut s, &theme, "colosseum", 2);
    s.dispatch(pick(0, "TUBA"));
    s.dispatch(pick(1, "FLUTE"));
    let d = &s.vm.draft;
    assert_eq!(d.fighters, ["TUBA".to_string(), "FLUTE".to_string()]);
    assert_eq!((d.venue.as_str(), d.theme.as_str()), ("colosseum", theme.as_str()));
    assert!(s.vm.show_choices().rematch_text);

    // a pair never uploaded keeps the arena it had and Settings' choices
    s.dispatch(pick(1, "TROMBONE"));
    assert_eq!(s.vm.draft.show, None);
    assert_eq!(s.vm.last_time(), None);
}

#[test]
fn show_choices_are_per_video_with_settings_as_defaults() {
    let mut s = ready();
    let defaults = ShowChoices::of(&s.vm.settings);
    assert_eq!(s.vm.show_choices(), defaults, "Settings' until the video has its own");
    let generation = s.generation();
    let mine = ShowChoices {
        rematch_text: false,
        number_size: 122,
        frame_rate: crate::model::FrameRate::Fps60,
        intro: crate::model::IntroCard {
            together: true,
            question: false,
            records: true,
        },
    };
    let fx = s.dispatch(Action::SetShow(mine));
    let asked = sent(&fx);
    assert!(
        !asked
            .iter()
            .any(|c| is_auto_balance(c) || is_measure(c) || is_start_search(c)),
        "a show choice starts no work: {asked:?}"
    );
    assert_eq!(s.generation(), generation);
    let kept = s.vm.show_choices();
    assert_eq!(kept.number_size, 120, "kept on a step of 5");
    assert_eq!(s.vm.settings, settings(), "Settings keep their defaults");
    // a change of Settings does not change this video's
    s.dispatch(Action::SetNumberSize(50));
    assert_eq!(s.vm.show_choices().number_size, 120);

    // the take reads the video's
    s.vm.shortlist = sample_list();
    let fx = s.dispatch(Action::SelectSeed(sample_list().rows[0].seed));
    let number = sent(&fx).into_iter().find_map(|c| match c {
        Command::LoadTake { number_size, .. } => Some(number_size),
        _ => None,
    });
    assert_eq!(number, Some(1.2));

    // the job reads the video's, else Settings' as they stand when it starts
    use bf_core::fightfile::FightFile;
    let mut draft = s.vm.draft.clone();
    draft.seed = Some(9120);
    let ff = crate::engine::convert::fight_file(&draft).expect("a fight file");
    let spec = crate::model::queue::JobSpec {
        title: "Flute vs Trombone".to_string(),
        colors: [[0; 3]; 2],
        theme: "Big top".to_string(),
        seed: 9120,
        fight_toml: ff.to_toml(),
        out_root: std::path::PathBuf::from("out"),
        fighters: Some(draft.fighters.clone()),
        facts: None,
        show: Some(kept),
        hold: None,
    };
    let made = FightFile::parse(&s.job_fight_toml(&spec)).expect("the job's fight file");
    assert_eq!(made.picture.number_size, 1.2);
    let o = made.picture.opening.expect("an opening");
    assert!(!o.question && o.together);
    let none = crate::model::queue::JobSpec { show: None, ..spec };
    let made = FightFile::parse(&s.job_fight_toml(&none)).expect("the job's fight file");
    assert_eq!(made.picture.number_size, 0.5, "Settings' as they stand");

    // a new pair is a new video: Settings' again
    s.dispatch(pick(1, "TUBA"));
    assert_eq!(s.vm.draft.show, None);
}

#[test]
fn the_find_field_and_the_corner_change_only_the_right_panel() {
    let mut s = ready();
    let fx = s.dispatch(Action::ChangeCorner(Some(1)));
    assert!(sent(&fx).is_empty());
    assert_eq!(s.vm.desk.right, RightPanel::Roster { side: 1 });
    s.dispatch(Action::SetFind("tub".to_string()));
    assert_eq!(s.vm.desk.find, "tub");
    s.dispatch(Action::ChangeCorner(None));
    assert_eq!((s.vm.desk.right, s.vm.desk.find.as_str()), (RightPanel::Cards, ""));
}

/// A Bar Fight's settings in `bar` changed by the Page row's sliders or the Fighters row's Balls a side: held while
/// `released` is false.
fn bar(balls: u8, cover: f64, mix: f64, released: bool) -> Action {
    Action::SetBarSettings {
        bar: BarSettings { balls, cover, mix },
        released,
    }
}

/// The balances, measurements and searches among `fx`.
fn work(fx: &[Effect]) -> usize {
    count(fx, is_auto_balance) + count(fx, is_measure) + count(fx, is_start_search)
}

/// The Page row's sliders and the Fighters row's Balls a side (design 8.2): a Bar Fight's settings feed its fight.
/// While a slider is held each step is a new fight (the old one's work stops, and the page preview is drawn again for
/// it) but nothing is balanced, measured or searched; letting go starts Balance, then Find fights, for the settings let
/// go at. Balls a side starts them at once. Settings out of range are kept in range.
#[test]
fn slider_release_reruns() {
    let mut s = ready();
    s.dispatch(Action::SetGame(Game::BarFight));
    searching(&mut s);
    let start = s.generation();

    // The Cover slider dragged: each step a new fight, nothing started.
    let fx = s.dispatch(bar(3, 0.6, 0.5, false));
    assert_eq!(
        s.vm.draft.bar,
        BarSettings {
            balls: 3,
            cover: 0.6,
            mix: 0.5
        }
    );
    assert_eq!(s.generation(), start + 1);
    assert_eq!(count(&fx, |c| matches!(c, Command::StopSearch)), 1, "{fx:?}");
    assert_eq!(work(&fx), 0, "{fx:?}");
    let fx = s.dispatch(bar(3, 0.7, 0.5, false));
    assert_eq!((s.generation(), work(&fx)), (start + 2, 0), "{fx:?}");
    // The page preview follows the drag: asked for the step shown, and dropped at the next step.
    let asks = picture_asks(&s.dispatch(Action::PageWanted));
    assert!(
        matches!(&asks[..], [Command::PagePreview { r#gen, draft, seed: 1 }]
            if *r#gen == s.vm.pictures.r#gen && draft.bar.cover == 0.7),
        "{asks:?}"
    );
    let fx = s.dispatch(bar(3, 0.75, 0.5, false));
    assert_eq!(picture_asks(&fx), [Command::StopPictures]);
    assert_eq!(work(&fx), 0, "{fx:?}");
    // An answer for the step before comes too late.
    s.apply(Event::PagePreview {
        r#gen: s.vm.pictures.r#gen - 1,
        seed: 1,
        frame: small(360, 320),
    });
    assert_eq!(s.vm.pictures.page, None);

    // Let go: Balance runs for the page let go at, then Find fights.
    let fx = s.dispatch(bar(3, 0.75, 0.5, true));
    assert_eq!(s.generation(), start + 3, "the fight of the last step");
    let asked: Vec<Command> = sent(&fx).into_iter().filter(is_auto_balance).collect();
    assert!(
        matches!(&asked[..], [Command::AutoBalance { r#gen, draft }]
            if *r#gen == s.generation() && draft.bar.cover == 0.75),
        "{fx:?}"
    );
    let fx = s.apply(Event::Balanced {
        r#gen: s.generation(),
        handicap: [1.0, 1.0],
        stats: sample::stats(),
    });
    let asked: Vec<Command> = sent(&fx).into_iter().filter(is_start_search).collect();
    assert!(
        matches!(&asked[..], [Command::StartSearch { draft, .. }] if draft.bar.cover == 0.75),
        "{fx:?}"
    );

    // The Mix slider clicked once (changed and let go in one frame): a new fight, balanced at once.
    let fx = s.dispatch(bar(3, 0.75, 0.2, true));
    assert_eq!((s.generation(), count(&fx, is_auto_balance)), (start + 4, 1), "{fx:?}");
    // Balls a side: one press, balanced at once.
    let fx = s.dispatch(bar(1, 0.75, 0.2, true));
    assert_eq!(s.vm.draft.bar.balls, 1);
    assert_eq!((s.generation(), count(&fx, is_auto_balance)), (start + 5, 1), "{fx:?}");
    // The same settings again: nothing.
    let fx = s.dispatch(bar(1, 0.75, 0.2, true));
    assert!(sent(&fx).is_empty(), "{fx:?}");
    // Kept in range: 1 to 4 balls a side, cover and mix 0 to 1; a value that is not a number changes nothing.
    s.dispatch(bar(9, 1.5, f64::NAN, true));
    assert_eq!(
        s.vm.draft.bar,
        BarSettings {
            balls: 4,
            cover: 1.0,
            mix: 0.2
        }
    );
    s.dispatch(bar(0, -0.5, f64::INFINITY, true));
    assert_eq!(
        s.vm.draft.bar,
        BarSettings {
            balls: 1,
            cover: 0.0,
            mix: 1.0
        }
    );
}

/// The Page row's preview (design 8.2): asked for once per pictures' generation, once the fighters are described,
/// of the selected seed, else the first fit, else seed 1; asked for again when another seed is selected. A boxing
/// fight has no page.
#[test]
fn the_page_preview_is_asked_for_once_per_generation() {
    let is_page = |c: &Command| matches!(c, Command::PagePreview { .. });
    let mut s = ready();
    described(&mut s);
    assert_eq!(count(&s.dispatch(Action::PageWanted), is_page), 0, "boxing");
    s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!(
        count(&s.dispatch(Action::PageWanted), is_page),
        0,
        "not before the description"
    );
    described(&mut s);
    let asks = picture_asks(&s.dispatch(Action::PageWanted));
    assert!(
        matches!(&asks[..], [Command::PagePreview { r#gen, draft, seed: 1 }]
            if *r#gen == s.vm.pictures.r#gen && draft.game == Game::BarFight),
        "no seed yet: seed 1, {asks:?}"
    );
    assert_eq!(count(&s.dispatch(Action::PageWanted), is_page), 0, "once");
    let page = small(360, 320);
    s.apply(Event::PagePreview {
        r#gen: s.vm.pictures.r#gen,
        seed: 1,
        frame: page.clone(),
    });
    assert_eq!(s.vm.pictures.page, Some((1, page.clone())));
    assert_eq!(count(&s.dispatch(Action::PageWanted), is_page), 0, "drawn");

    // A list's first fit, at the next fight; a seed selected is drawn again, and only its page is kept.
    let balanced = Event::Balanced {
        r#gen: s.generation(),
        handicap: s.vm.draft.handicap,
        stats: sample::stats(),
    };
    s.apply(balanced);
    s.apply(Event::Shortlist {
        r#gen: s.generation(),
        list: sample_list(),
    });
    let fit =
        s.vm.shortlist
            .rows
            .iter()
            .find(|r| r.fits)
            .map(|r| r.seed)
            .expect("a fit");
    assert_eq!(
        count(&s.dispatch(Action::PageWanted), is_page),
        0,
        "the page shown stays"
    );
    s.dispatch(Action::SelectSeed(fit));
    let asks = picture_asks(&s.dispatch(Action::PageWanted));
    assert!(
        matches!(&asks[..], [Command::PagePreview { seed, .. }] if *seed == fit),
        "{asks:?}"
    );
    let late = Frame {
        rgb: vec![7; 360 * 320 * 3].into(),
        ..small(360, 320)
    };
    s.apply(Event::PagePreview {
        r#gen: s.vm.pictures.r#gen,
        seed: 1,
        frame: late,
    });
    assert_eq!(s.vm.pictures.page, Some((1, page)), "a late page of seed 1 is not kept");
    let other = small(360, 320);
    s.apply(Event::PagePreview {
        r#gen: s.vm.pictures.r#gen,
        seed: fit,
        frame: other.clone(),
    });
    assert_eq!(s.vm.pictures.page, Some((fit, other)));

    // A new fight forgets the page; the next one's first fit is drawn.
    s.dispatch(bar(2, 0.5, 0.5, true));
    assert_eq!(s.vm.pictures.page, None);
    searching(&mut s);
    s.apply(Event::Shortlist {
        r#gen: s.generation(),
        list: sample_list(),
    });
    let asks = picture_asks(&s.dispatch(Action::PageWanted));
    assert!(
        matches!(&asks[..], [Command::PagePreview { seed, draft, .. }] if *seed == fit && draft.bar.balls == 2),
        "{asks:?}"
    );
}
