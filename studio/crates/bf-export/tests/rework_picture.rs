//! The picture of a rework fight (`rework` in the pair rules): the hit points a person sees are times ten, and
//! the wind-up of a telegraphed attack is drawn. A fight without the rule draws as before.

use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

use bf_content::build_picture;
use bf_core::event::Value;
use bf_core::fightfile::FightFile;
use bf_core::recording::Recording;
use bf_picture::bold::hits::NumKind;
use bf_picture::ring::Picture;
use bf_picture::scene::{R_BALL, to_world};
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
    in_forms(left, right, [left, right].map(bf_sim::brain::starter::latest_form))
}

/// As [`newest`], with the fighters in the forms `forms`.
fn in_forms(left: &str, right: &str, forms: [i64; 2]) -> (FightFile, Recording) {
    let mut ff = bf_content::starter(left, right).expect("a starter");
    ff.picture.effects = "bold".into();
    ff.pair_rules.insert("rework".into(), Value::Int(1));
    ff.pair_rules
        .insert("forms".into(), Value::List(forms.map(Value::Int).to_vec()));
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

/// A number of the hits keeps its place beside its ball, and glides when it has to make room: it does not stand on one
/// side of the ball in one frame and on the other in the next. (Review of 2026-12-16: one number in three did, some of
/// them back and forth, whenever the two balls passed each other.)
#[test]
fn a_hits_number_does_not_jump_between_two_frames() {
    for (left, right) in [("SOPRILLO SAX", "SOUSAPHONE"), ("BASS DRUM", "CELLO"), ("TUBA", "OBOE")] {
        // the BASS DRUM and the CELLO as they were when this pair was picked: in their second forms they land a dozen
        // hits in all, each shown, which is too few for this test
        let (ff, rec) = if left == "BASS DRUM" {
            in_forms(left, right, [1, 1])
        } else {
            newest(left, right)
        };
        let pic = build_picture(Arc::new(rec), &ff).expect("the picture builds");
        let ctx = pic.ctx();
        // the numbers of frame `f`, each with its box and its ball's place on the screen
        let at = |f: usize| {
            let t = f as f64 / 30.0;
            let cam = ctx.camera(t);
            let ball = |j: usize| {
                let b = ctx.fighter(ctx.hit_fx.nums[j].vic, ctx.fx_clock(t));
                cam.wp(&[to_world(b.p[0], b.p[1], R_BALL + b.lift)])[0]
            };
            ctx.numbers_at(t)
                .into_iter()
                .map(|(j, b)| (j, b, ball(j)))
                .collect::<Vec<_>>()
        };
        // how far a number jumped: on the screen and away from its ball, which went `d` (a fast ball takes its number
        // along, and one carried against a banner stays there). Its edges went `a` and `b`: one that only grows has
        // not moved
        let least = |a: f64, b: f64| if a.abs() < b.abs() { a } else { b };
        let jump = |a: f64, b: f64, d: f64| {
            let (there, aside) = (least(a, b), least(a - d, b - d));
            if there * aside > 0.0 {
                least(there, aside).abs()
            } else {
                0.0
            }
        };
        let mut seen = 0;
        let mut last = at(0);
        for f in 1..pic.nf() {
            let now = at(f);
            for &(j, n, ball) in &now {
                let Some(&(_, was, ball0)) = last.iter().find(|l| l.0 == j) else {
                    continue;
                };
                seen += 1;
                let x = jump(n.0 - was.0, n.2 - was.2, ball.0 - ball0.0);
                let y = jump(n.1 - was.1, n.3 - was.3, ball.1 - ball0.1);
                assert!(
                    x <= 40.0 && y <= 40.0,
                    "{left} v {right}: number {j} jumps {x:.0} x {y:.0} pixels into frame {f}"
                );
            }
            last = now;
        }
        assert!(seen > 300, "{left} v {right}: only {seen} frames of numbers");
    }
}

/// Two numbers of the hits do not stay on top of each other, and the K.O. number leaves the word "K.O." at the top of
/// the picture free. (Review of 2026-12-16: a number with no room above another one was pushed back on top of it, so
/// the CRIT!s of a ball at the top edge could not be read; and where the loser fell near the top, in one fight of
/// five, its number stood on the word.)
#[test]
fn the_numbers_of_the_hits_cover_neither_each_other_nor_the_word_ko() {
    let area = |b: (f64, f64, f64, f64)| (b.2 - b.0).max(0.0) * (b.3 - b.1).max(0.0);
    let both = |a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)| {
        area((a.0.max(b.0), a.1.max(b.1), a.2.min(b.2), a.3.min(b.3)))
    };
    let mut seen_ko = 0;
    for (left, right) in [
        ("PICCOLO", "SNARE DRUM"),
        ("HARP", "BASS SAX"),
        ("SUB-CONTRABASS SAX", "SYNTH"),
        ("PIANO", "VIOLIN"),
    ] {
        let (ff, rec) = newest(left, right);
        let pic = build_picture(Arc::new(rec), &ff).expect("the picture builds");
        let ctx = pic.ctx();
        // for how many frames on end two numbers have covered a fifth of the smaller one
        let mut runs: BTreeMap<(usize, usize), usize> = BTreeMap::new();
        for f in 0..pic.nf() {
            let now = ctx.numbers_at(f as f64 / 30.0);
            for (i, &(j, a)) in now.iter().enumerate() {
                for &(k, b) in &now[..i] {
                    let run = runs.entry((k, j)).or_default();
                    *run = if both(a, b) > 0.2 * area(a).min(area(b)) {
                        *run + 1
                    } else {
                        0
                    };
                    // one may pass over the other, within a glide
                    assert!(
                        *run <= 8,
                        "{left} v {right}: number {j} stays on number {k} up to frame {f}"
                    );
                }
                if ctx.hit_fx.nums[j].kind == NumKind::Ko {
                    seen_ko += 1;
                    // the word as the captions draw it
                    assert_eq!(
                        both(a, (146.0, 100.0, 215.0, 121.0)),
                        0.0,
                        "{left} v {right}: the K.O. number stands on the word K.O. in frame {f}"
                    );
                }
            }
        }
    }
    assert!(seen_ko > 100, "only {seen_ko} frames of K.O. numbers");
}

/// A DODGE or a BLOCK from right before the K.O. gives way to the K.O. number as the other numbers do. (The fight's
/// clock stands still for the freeze, and the word stayed up with it, over the K.O. number.)
#[test]
fn a_dodge_from_right_before_the_ko_gives_way_to_it() {
    let (ff, rec) = newest("SOPRANO SAX", "HORN");
    let t_ko = rec.t_ko.expect("a K.O.");
    let pic = build_picture(Arc::new(rec), &ff).expect("the picture builds");
    let showing = |t: f64| pic.ctx().tags_at(t).iter().filter(|tag| tag.3 > 0.0).count();
    assert_eq!(
        showing(t_ko - 0.01),
        1,
        "this fight has no DODGE right before its K.O. any more: the test needs another one"
    );
    assert_eq!(showing(t_ko + 0.11), 0);
}
