//! The picture of a rework fight (`rework` in the pair rules): the hit points a person sees are times ten, and
//! the wind-up of a telegraphed attack is drawn. A fight without the rule draws as before.

use std::sync::{Arc, LazyLock};

use bf_content::build_picture;
use bf_core::event::Value;
use bf_core::fightfile::FightFile;
use bf_core::recording::Recording;
use bf_picture::ring::Picture;
use bf_sim::Setup;
use bf_testdata::repo_root;

/// TRUMPET against TROMBONE in the bold look under the rework rules: the first seed with a K.O. and a tell.
static FIGHT: LazyLock<(FightFile, Recording)> = LazyLock::new(|| {
    let path = repo_root().join("studio/fights/trumpet_vs_trombone.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut ff = FightFile::parse(&text).expect("the fight file parses");
    ff.picture.effects = "bold".into();
    ff.pair_rules.insert("rework".into(), Value::Int(1));
    let base = bf_sim::setup_from(&ff, bf_content::roster(), 0).expect("a set-up");
    let rec = (1..40)
        .map(|seed| bf_sim::run(&Setup { seed, ..base.clone() }, true).expect("the fight runs"))
        .find(|rec| rec.t_ko.is_some() && rec.events.iter().any(|e| e.kind == "tell"))
        .expect("a seed with a K.O. and a tell");
    (ff, rec)
});

fn picture(rec: Recording) -> Picture {
    build_picture(Arc::new(rec), &FIGHT.0).expect("the picture builds")
}

/// The hit-point numbers the HUD notes on frame `f`.
fn hud_numbers(pic: &Picture, f: usize) -> Vec<String> {
    let (_, log, _) = pic.frame_reported(f);
    log.boxes
        .iter()
        .filter(|b| !b.info.is_empty() && b.info.chars().all(|c| c.is_ascii_digit()))
        .map(|b| b.info.clone())
        .collect()
}

#[test]
fn a_rework_fight_shows_a_thousand_hit_points_and_an_older_one_a_hundred() {
    let (ff, rec) = &*FIGHT;
    assert!(ff.reworked() && ff.hp_shown() == 10.0);
    // the first frame of the fight: nobody is hurt yet
    let first_hit = rec.events.iter().find(|e| e.kind == "hit").expect("a hit").t;
    let f = (first_hit * f64::from(rec.fps)) as usize - 2;
    let numbers = hud_numbers(&picture(rec.clone()), f);
    assert!(numbers.iter().filter(|n| *n == "1000").count() >= 2, "{numbers:?}");
    // the same fight read as an older recording (no rule): today's numbers
    let mut older = rec.clone();
    older.rules.remove("rework");
    let numbers = hud_numbers(&picture(older), f);
    assert!(numbers.iter().filter(|n| *n == "100").count() >= 2, "{numbers:?}");
    assert!(!numbers.iter().any(|n| n == "1000"), "{numbers:?}");
}

#[test]
fn the_wind_up_of_a_tell_is_drawn() {
    let (_, rec) = &*FIGHT;
    let tell = rec.events.iter().find(|e| e.kind == "tell").expect("a tell");
    let secs = tell.f(3).max(0.1);
    let f = ((tell.t + secs * 0.5) * f64::from(rec.fps)) as usize;
    let (with, _, _) = picture(rec.clone()).frame_reported(f);
    let mut bare = rec.clone();
    bare.events.retain(|e| e.kind != "tell");
    let (without, _, _) = picture(bare).frame_reported(f);
    assert_eq!((with.w, with.h), (without.w, without.h));
    let changed = with.data.iter().zip(&without.data).filter(|(a, b)| a != b).count();
    assert!(changed > 200, "only {changed} bytes of frame {f} differ");
}

/// `left` against `right` in the bold look as a new fight, each in its newest form: the first seed with a K.O.
fn newest(left: &str, right: &str) -> (FightFile, Recording) {
    let mut ff = bf_content::starter(left, right).expect("a starter");
    ff.picture.effects = "bold".into();
    let form = |n: &str| Value::Int(bf_sim::brain::starter::latest_form(n));
    ff.pair_rules.insert("rework".into(), Value::Int(1));
    ff.pair_rules
        .insert("forms".into(), Value::List(vec![form(left), form(right)]));
    let base = bf_sim::setup_from(&ff, bf_content::roster(), 0).expect("a set-up");
    let rec = (1..60)
        .map(|seed| bf_sim::run(&Setup { seed, ..base.clone() }, true).expect("the fight runs"))
        .find(|rec| rec.t_ko.is_some())
        .unwrap_or_else(|| panic!("{left} v {right}: a seed with a K.O."));
    ff.seed = Some(rec.seed);
    (ff, rec)
}

/// Every edition of the ground rules is drawn the same way: what differs is the fight, not how it looks. (TUBA, FLUTE
/// and EUPHONIUM draw their second form by the rules, the others by what the engine sends.)
#[test]
fn the_second_edition_of_the_ground_rules_is_drawn_as_the_first() {
    for name in ["TUBA", "FLUTE", "EUPHONIUM"] {
        let (ff, rec) = newest(name, "TRUMPET");
        let with = |rule: &str, v: Value| {
            let mut rec = rec.clone();
            rec.rules.insert(rule.into(), v);
            build_picture(Arc::new(rec), &ff).expect("the picture builds")
        };
        let first = with("rework", Value::Int(1));
        let second = with("rework", Value::Int(2));
        let plain = with("forms", Value::List(vec![Value::Int(1), Value::Int(1)]));
        // just after what only its second form does, through the fight
        let own: Vec<f64> = rec
            .events
            .iter()
            .filter(|e| e.kind.starts_with("fx_") && e.who() == Some(0))
            .map(|e| e.t)
            .collect();
        assert!(own.len() >= 6, "{name}: only {} moves of its form", own.len());
        let mut shows = 0;
        for i in 0..6 {
            let f = ((own[i * (own.len() - 1) / 5] + 0.12) * f64::from(rec.fps)) as usize;
            let [a, b, c] = [&first, &second, &plain].map(|p| p.frame_reported(f).0);
            assert!(a.data == b.data, "{name}: frame {f} differs between the editions");
            shows += usize::from(a.data != c.data);
        }
        assert!(shows > 0, "{name}: none of the frames shows its second form");
    }
}
