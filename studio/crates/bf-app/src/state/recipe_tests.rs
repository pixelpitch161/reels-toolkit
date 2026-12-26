//! State tests of the recipe, the fight cards and More, and the Queue drawer (Tasks 9, 10 and 14).

#[allow(unused_imports)]
use super::tests::*;
use super::*;
use bf_core::fightfile::{BarSettings, Game};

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
        game: bf_core::fightfile::Game::Boxing,
        tempo_bpm: 130.0,
        theme: theme.to_string(),
        handicap: vec![1.0, 1.0],
        dive: None,
    };
    let id =
        s.vm.history
            .record_with(pair, 7 + made, Some(details), Some("FLUTE".to_string()), made);
    s.vm.history.set_video(
        id,
        VideoFacts {
            game: bf_core::fightfile::Game::Boxing,
            page: None,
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

/// Settings' "Bar Fight": what a new Bar Fight starts with, whichever way it is started (the Mode row, a request, another
/// pair, the day's first roster). The fight on the desk keeps its page, and a rematch takes the first video's.
#[test]
fn a_new_bar_fight_starts_as_settings_say() {
    let mut s = desk();
    let bar = |s: &AppState| (s.vm.draft.game, s.vm.draft.bar);
    let mine = BarSettings {
        balls: 2,
        cover: 0.25,
        mix: 0.9,
    };
    s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!(bar(&s), (Game::BarFight, BarSettings::DEFAULT));
    // out of range and off the steps: kept in range, on a twentieth, and saved once
    let fx = s.dispatch(Action::SetBarStart(BarSettings {
        balls: 9,
        cover: 0.2501,
        mix: 7.0,
    }));
    let saved = |fx: &[Effect]| fx.iter().filter(|f| matches!(f, Effect::SaveSettings(_))).count();
    let fitted = BarSettings {
        balls: 4,
        cover: 0.25,
        mix: 1.0,
    };
    assert_eq!((s.vm.settings.bar, saved(&fx)), (fitted, 1), "{fx:?}");
    assert_eq!(saved(&s.dispatch(Action::SetBarStart(fitted))), 0, "nothing changed");
    s.dispatch(Action::SetBarStart(mine));
    assert_eq!(
        bar(&s),
        (Game::BarFight, BarSettings::DEFAULT),
        "the desk keeps its own"
    );

    // another pair
    s.dispatch(pick(1, "TUBA"));
    assert_eq!(bar(&s), (Game::BarFight, mine));
    // a request
    let mut s = desk();
    s.dispatch(Action::SetBarStart(mine));
    let row = (s.vm.requests.rows.iter()).position(|r| r.fight == "Flute vs Tuba");
    let row = row.expect("the sample list asks for Flute vs Tuba");
    s.dispatch(Action::StartRequestIn(row, Game::BarFight));
    assert_eq!(bar(&s), (Game::BarFight, mine));
    // the Mode row, after the first roster and after Settings changed under a boxing pair
    let mut s = AppState::new(tests::settings(), crate::model::queue::Queue::new(), Vec::new(), 8).0;
    s.vm.settings.bar = mine;
    s.apply(Event::Roster(sample::roster()));
    let later = BarSettings { balls: 1, ..mine };
    s.dispatch(Action::SetBarStart(later));
    s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!(bar(&s), (Game::BarFight, later));

    // a rematch: the first video's page, by the Mode row too
    let mut s = desk();
    s.dispatch(Action::SetBarStart(mine));
    let first = BarSettings {
        balls: 4,
        cover: 0.95,
        mix: 0.1,
    };
    let theme = s.vm.draft.theme.clone();
    uploaded_flute_tuba(&mut s, &theme, "main_event", 3);
    let row = s.vm.history.fights.last_mut().expect("the row");
    row.details.as_mut().expect("its details").game = Game::BarFight;
    let video = row.video.as_mut().expect("its video");
    (video.game, video.page) = (Game::BarFight, Some(first));
    s.dispatch(pick(1, "TUBA"));
    assert_eq!(s.vm.draft.game, Game::Boxing);
    s.dispatch(Action::SetGame(Game::BarFight));
    assert_eq!(bar(&s), (Game::BarFight, first));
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

/// The Page row's preview on screen: the seed it is the page of, and its shade (each page a test makes is one shade,
/// so a failure prints no picture).
fn page_shown(s: &AppState) -> Option<(u64, u8)> {
    (s.vm.pictures.page.as_ref()).map(|page| (page.seed, page.frame.rgb[0]))
}

/// A page of one `shade`.
fn page(shade: u8) -> Frame {
    Frame {
        rgb: vec![shade; 360 * 320 * 3].into(),
        ..small(360, 320)
    }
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
    // The page preview follows the drag: asked for at each step, the step before's drawing stopped.
    let asks = picture_asks(&s.dispatch(Action::PageWanted));
    assert!(
        matches!(&asks[..], [Command::PagePreview { r#gen, draft, seed: 1 }]
            if *r#gen == s.vm.pictures.r#gen && draft.bar.cover == 0.7),
        "{asks:?}"
    );
    let fx = s.dispatch(bar(3, 0.75, 0.5, false));
    assert_eq!(picture_asks(&fx), [Command::StopPictures]);
    assert_eq!(work(&fx), 0, "{fx:?}");
    // A page the step before's drawing finished still comes, and shows until the step's own comes.
    s.apply(Event::PagePreview {
        r#gen: s.vm.pictures.r#gen - 1,
        seed: 1,
        frame: page(2),
    });
    assert_eq!(page_shown(&s), Some((1, 2)));
    assert!(
        !s.vm.pictures.page_is_current(s.vm.draft.seed),
        "the step's own is still wanted"
    );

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

/// Ruling R45: Cover and Mix are set in twentieths, so the fight file says `cover = 0.3`, not the slider's
/// 0.30000000000000004, and a share set on the desk is the same fight as a file's. Every position of the Page row's
/// sliders writes a short decimal; a share that was not moved (Balls a side pressed with a file's 0.33) stays as it
/// is.
#[test]
fn every_page_slider_position_writes_a_short_decimal() {
    let short = |text: &str| text.split_once('.').is_some_and(|(_, decimals)| decimals.len() <= 2);
    let mut s = ready();
    s.dispatch(Action::SetGame(Game::BarFight));
    // what the sliders give, pixel by pixel along a travel 200 wide, in twentieths as they move
    let mut shares: Vec<f64> = (0..=200)
        .map(|x| crate::widgets::slider::value_at(x as f32, (0.0, 1.0), 0.05, 0.0, 200.0))
        .collect();
    shares.dedup();
    assert_eq!(shares.len(), 21, "{shares:?}");
    assert!(
        shares.iter().any(|v| !short(&format!("{v:?}"))),
        "the slider's own values are not all short: {shares:?}"
    );
    let written = |s: &AppState, key: &str| {
        let mut draft = s.vm.draft.clone();
        draft.seed = Some(9120);
        let toml = crate::engine::convert::fight_file(&draft)
            .expect("a fight file")
            .to_toml();
        (toml.lines())
            .find_map(|line| line.strip_prefix(key).map(str::to_string))
            .expect(key)
    };
    for (k, &share) in shares.iter().enumerate() {
        s.dispatch(bar(3, share, share, true));
        for key in ["cover = ", "mix = "] {
            let text = written(&s, key);
            assert!(short(&text), "{key}{text}, set at {share:?}");
            assert_eq!(
                text.parse::<f64>(),
                Ok(k as f64 / 20.0),
                "{key}{text}, set at {share:?}"
            );
        }
    }
    // a file's share, not moved
    s.vm.draft.bar.cover = 0.33;
    s.dispatch(bar(2, 0.33, 0.5, true));
    assert_eq!(
        s.vm.draft.bar,
        BarSettings {
            balls: 2,
            cover: 0.33,
            mix: 0.5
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
    s.apply(Event::PagePreview {
        r#gen: s.vm.pictures.r#gen,
        seed: 1,
        frame: page(1),
    });
    assert_eq!(page_shown(&s), Some((1, 1)));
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
    s.apply(Event::PagePreview {
        r#gen: s.vm.pictures.r#gen,
        seed: 1,
        frame: page(7),
    });
    assert_eq!(page_shown(&s), Some((1, 1)), "a late page of seed 1 is not kept");
    s.apply(Event::PagePreview {
        r#gen: s.vm.pictures.r#gen,
        seed: fit,
        frame: page(2),
    });
    assert_eq!(page_shown(&s), Some((fit, 2)));

    // A new fight keeps the page on screen until its own comes; the next one's first fit is drawn.
    s.dispatch(bar(2, 0.5, 0.5, true));
    assert_eq!(page_shown(&s), Some((fit, 2)));
    assert!(!s.vm.pictures.page_is_current(s.vm.draft.seed), "asked for again");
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

/// A Cover or Mix slider dragged (design 8.2: the page preview changes as you drag). Each step is a new fight whose
/// page is drawn again, and the page on screen stays until a newer one comes: a page the engine finished for an
/// earlier step after a newer one was asked shows while nothing newer has come, and the newest replaces it; an older
/// one never does. No arena changes the page. Another pair's page is another: the page goes, and a late one of the
/// pair before never shows.
#[test]
fn a_held_step_keeps_the_page_shown() {
    let mut s = ready();
    s.dispatch(Action::SetGame(Game::BarFight));
    described(&mut s);
    s.dispatch(Action::PageWanted);
    s.apply(Event::PagePreview {
        r#gen: s.vm.pictures.r#gen,
        seed: 1,
        frame: page(1),
    });
    assert!(s.vm.pictures.page_is_current(s.vm.draft.seed));

    // The slider held: each step a new fight, whose page is asked for; the page shown stays meanwhile.
    s.dispatch(bar(3, 0.55, 0.5, false));
    assert_eq!(page_shown(&s), Some((1, 1)), "the page stays on screen");
    assert!(
        !s.vm.pictures.page_is_current(s.vm.draft.seed),
        "the step's own is wanted"
    );
    let asks = picture_asks(&s.dispatch(Action::PageWanted));
    let first = s.vm.pictures.r#gen;
    assert!(
        matches!(&asks[..], [Command::PagePreview { r#gen, draft, seed: 1 }]
            if *r#gen == first && draft.bar.cover == 0.55),
        "{asks:?}"
    );
    s.dispatch(bar(3, 0.6, 0.5, false));
    s.dispatch(Action::PageWanted);
    s.dispatch(bar(3, 0.65, 0.5, false));
    let asks = picture_asks(&s.dispatch(Action::PageWanted));
    let last = s.vm.pictures.r#gen;
    assert!(
        matches!(&asks[..], [Command::PagePreview { r#gen, draft, seed: 1 }]
            if *r#gen == last && draft.bar.cover == 0.65),
        "{asks:?}"
    );
    assert_eq!(page_shown(&s), Some((1, 1)));

    // The first step's page comes (the engine sends a page it finished after a newer one was asked): newer than the
    // one shown, it shows while the newest is drawn.
    s.apply(Event::PagePreview {
        r#gen: first,
        seed: 1,
        frame: page(2),
    });
    assert_eq!(page_shown(&s), Some((1, 2)), "a page a step or two behind");
    assert!(
        !s.vm.pictures.page_is_current(s.vm.draft.seed),
        "the newest is still wanted"
    );
    // The newest comes and replaces it; a page of an earlier step coming after it does not.
    s.apply(Event::PagePreview {
        r#gen: last,
        seed: 1,
        frame: page(3),
    });
    assert_eq!(page_shown(&s), Some((1, 3)), "the newest page");
    assert!(s.vm.pictures.page_is_current(s.vm.draft.seed));
    s.apply(Event::PagePreview {
        r#gen: last - 1,
        seed: 1,
        frame: page(4),
    });
    assert_eq!(page_shown(&s), Some((1, 3)), "an older page after the newest");

    // Let go where it was: the same fight, its page shown; Balance starts and nothing is drawn again.
    let fx = s.dispatch(bar(3, 0.65, 0.5, true));
    assert_eq!((count(&fx, is_auto_balance), s.vm.pictures.r#gen), (1, last), "{fx:?}");
    assert!(picture_asks(&s.dispatch(Action::PageWanted)).is_empty());

    // A new arena: the page is still the fight's.
    s.dispatch(Action::SetVenue("ice_rink".to_string()));
    assert_eq!(page_shown(&s), Some((1, 3)));
    assert!(
        s.vm.pictures.page_is_current(s.vm.draft.seed),
        "no arena changes the page"
    );
    assert!(picture_asks(&s.dispatch(Action::PageWanted)).is_empty());

    // Another pair: the page goes, and a late one of the pair before never shows.
    let before = s.vm.pictures.r#gen;
    s.dispatch(pick(1, "TUBA"));
    assert_eq!(page_shown(&s), None, "the pair before's page");
    s.apply(Event::PagePreview {
        r#gen: before,
        seed: 1,
        frame: page(5),
    });
    assert_eq!(page_shown(&s), None, "a late page of the pair before");
}

/// The desk's Balance row judges its numbers in the draft's game: a Bar Fight whose K.O.s fall in the window and whose
/// lead changes are there names its own rules when no test fight fits (final review C, Minor 1); boxing names the
/// window, as before.
#[test]
fn the_balance_row_reads_its_numbers_in_the_drafts_game() {
    let mut s = ready();
    s.vm.balance.stats = Some(crate::model::balance::BalanceStats {
        fit_rate: 0.0,
        ..sample::stats()
    });
    let reason = |s: &AppState| match s.vm.pair_health() {
        crate::model::health::Health::CantMake { reason } => reason,
        other => panic!("{other:?}"),
    };
    assert_eq!(reason(&s), "No test fight ends between 49 and 53 s.");
    s.vm.draft.game = bf_core::fightfile::Game::BarFight;
    assert_eq!(
        reason(&s),
        "No test fight has every ball shoot and both sides fire their LV2 and LV3."
    );
}

/// A health check speaks of the desk's Bar Fight only when it was made with its balls a side on its page: for any other
/// the pair is not measured yet, and the desk can say that it knows the pair from elsewhere. In both orders of the two.
#[test]
fn a_check_of_another_page_is_not_this_ones() {
    use crate::model::health::{Health, HealthRow, page_words};
    use bf_core::fightfile::{BarSettings, Game};
    let mut s = ready();
    let pair = s.vm.draft.fighters.clone();
    let [a, b] = pair.clone();
    s.vm.draft.game = Game::BarFight;
    s.vm.balance.stats = None;
    s.vm.balance.running = None;
    let here = s.vm.draft.bar;
    let row = |pair: [String; 2], bar: BarSettings| HealthRow {
        pair,
        game: Game::BarFight,
        version: s.vm.health.version.clone(),
        handicap: [1.0, 1.0],
        stats: crate::model::balance::BalanceStats {
            win_share: 0.44,
            ..sample::stats()
        },
        failed: None,
        checked: 100,
        fed: format!("{}, 34 bars", page_words(bar)),
        dive: None,
        shares: Vec::new(),
    };
    let elsewhere = [
        BarSettings { balls: 1, ..here },
        BarSettings { cover: 0.95, ..here },
        BarSettings { mix: 0.1, ..here },
    ];
    let (rows, flipped): (Vec<_>, Vec<_>) = (elsewhere.iter())
        .map(|&bar| (row(pair.clone(), bar), row([b.clone(), a.clone()], bar)))
        .unzip();
    let (own, own_flipped) = (row(pair.clone(), here), row([b.clone(), a.clone()], here));
    assert!(!s.vm.measured_elsewhere(), "nothing is known of the pair");
    for other in rows.into_iter().chain(flipped) {
        s.vm.health.book = Default::default();
        s.vm.health.book.put(other.clone());
        assert_eq!(s.vm.pair_health(), Health::Unchecked, "{}", other.fed);
        assert!(s.vm.measured_elsewhere(), "{}", other.fed);
        // boxing has no page, and knows nothing of a Bar Fight's check
        s.vm.draft.game = Game::Boxing;
        assert!(!s.vm.measured_elsewhere());
        s.vm.draft.game = Game::BarFight;
    }
    for (row, left_share) in [(own, 0.44), (own_flipped, 0.56)] {
        s.vm.health.book = Default::default();
        s.vm.health.book.put(row);
        let Health::Fair { left_share: share } = s.vm.pair_health() else {
            panic!("this page's check counts: {:?}", s.vm.pair_health());
        };
        assert!((share - left_share).abs() < 1e-9, "{share}");
        assert!(!s.vm.measured_elsewhere());
    }
}
