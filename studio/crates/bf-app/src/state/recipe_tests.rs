//! State tests of the recipe, the fight cards and More, and the Queue drawer (Tasks 9, 10 and 14).

#[allow(unused_imports)]
use super::tests::*;
use super::*;
use crate::model::desk::RightPanel;
use crate::model::draft::ShowChoices;
use crate::model::history::{FightDetails, VideoFacts};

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
