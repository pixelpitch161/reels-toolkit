//! The part on made-up fights: what each event is worth, and that nothing that can happen to a fight breaks it.

use std::path::{Path, PathBuf};

use bf_core::event::{Event, Value};
use bf_core::grid::Grid;
use bf_core::harmony::{Harmony, chords_for, scale};
use bf_core::recording::Recording;

use super::super::when::When;
use super::*;

mod scenes;

use self::scenes::{bar, event, everybody, grandma, open_eyes, party, your_turn};

const LOOP: [&str; 8] = ["Dm", "Dm", "Gm", "Gm", "Bb7", "A7", "Dm", "A7"];

/// A fight in D minor at 140.
fn harmony() -> (Harmony, Grid) {
    let g = Grid::new(140.0);
    let s = |x: &[&str]| x.iter().map(|c| (*c).to_string()).collect::<Vec<_>>();
    let chords = chords_for(&s(&["Dm", "A7"]), &s(&LOOP), &s(&["Bb7", "A7"]), g.n_bars);
    let h = Harmony::new(&g, "D", scale("harmonic minor").unwrap(), chords, Some(s(&LOOP)), 2).unwrap();
    (h, g)
}

fn plan_in(harmony: &Harmony, g: &Grid, t_ko: f64, events: &[Event]) -> (Vec<Cue>, Vec<Dip>) {
    let mine: Vec<&Event> = events
        .iter()
        .filter(|e| e.t <= t_ko + 0.01 && !matches!(e.kind.as_str(), "mb_pose" | "mbb_fly" | "mbc_star"))
        .collect();
    let plan = Plan::new(harmony, g.beat, t_ko, -0.12).all(&mine).unwrap();
    (plan.cues, plan.dips)
}

fn plan_to(t_ko: f64, events: &[Event]) -> (Vec<Cue>, Vec<Dip>) {
    let (h, g) = harmony();
    plan_in(&h, &g, t_ko, events)
}

/// The bars called `what`: when each is struck, and how.
fn notes(cues: &[Cue], what: &str) -> Vec<(f64, Play)> {
    cues.iter()
        .filter(|c| c.what == what)
        .filter_map(|c| match &c.make {
            Make::Bar(p) => Some((c.t, (**p).clone())),
            Make::Foley(_) => None,
        })
        .collect()
}

fn count(cues: &[Cue], what: &str) -> usize {
    cues.iter().filter(|c| c.what == what).count()
}

fn is_chord_tone(h: &Harmony, t: f64, midi: f64) -> bool {
    h.chord_pcs(h.chord_at(t + 1e-4))
        .unwrap()
        .contains(&(midi as i32).rem_euclid(12))
}

#[test]
fn a_bar_is_a_line_of_the_tune_and_the_enemy_is_its_last_note() {
    let (h, g) = harmony();
    // (a bar of the attack begins on beat 1 or 3 of one of the song's)
    for half in 4..60 {
        let t = 2.0 * f64::from(half) * g.beat;
        let whack = t + 3.0 * g.beat;
        let (cues, dips) = plan_to(60.0, &bar(0, t, g.beat, 3.0, 1, 1));
        let run = notes(&cues, "run");
        assert_eq!(run.len(), 9);
        for (i, (at, _)) in run.iter().enumerate() {
            assert!((at - t - i as f64 * g.beat / 3.0).abs() < 1e-6, "note {i} at {at}");
        }
        let last = notes(&cues, "whack");
        assert!(last.len() >= 2);
        for (at, p) in &last {
            assert!((at - whack).abs() < 1e-6);
            assert!(
                is_chord_tone(&h, whack, p.midi),
                "{} over {}",
                p.midi,
                h.chord_at(whack)
            );
            assert_eq!(p.mallet, Some(Mallet::HardYarn));
        }
        assert_eq!(count(&cues, "cone"), 1);
        // the band plays on, and holds its breath for the last moment
        assert!(dips.len() == 1 && !dips[0].hush && dips[0].to > 0.3);
        assert!((dips[0].z - whack).abs() < 1e-6 && dips[0].a > whack - 1.5 * g.beat);
    }
}

#[test]
fn whoever_is_not_hit_is_not_a_note() {
    let (_, g) = harmony();
    let t = 5.0 * g.bar;
    for what in [0, 4] {
        let (cues, _) = plan_to(60.0, &bar(0, t, g.beat, 3.0, what, 0));
        assert_eq!(notes(&cues, "run").len(), 9);
        assert!(notes(&cues, "whack").is_empty(), "the tune has no last note");
        assert!(
            notes(&cues, "tok")
                .iter()
                .all(|(_, p)| p.technique == Technique::DeadStroke)
        );
        assert!(count(&cues, "tok") > 0);
    }
    // the post is one: BOING
    let (cues, _) = plan_to(60.0, &bar(0, t, g.beat, 3.0, 3, 0));
    assert!(count(&cues, "boing") > 6 && count(&cues, "twang") >= 2);
}

#[test]
fn a_whack_that_comes_early_cuts_the_line_short() {
    let (h, g) = harmony();
    let t = 5.0 * g.bar;
    // on two: found by the spin. The line still ends on its last note
    let (cues, _) = plan_to(60.0, &bar(0, t, g.beat, 2.0, 1, 1));
    assert_eq!(notes(&cues, "run").len(), 6);
    let (at, p) = &notes(&cues, "whack")[0];
    assert!((at - t - 2.0 * g.beat).abs() < 1e-6 && is_chord_tone(&h, *at, p.midi));
    // between two beats: the backswing
    let (cues, _) = plan_to(60.0, &bar(0, t, g.beat, 7.0 / 3.0, 7, 0));
    assert_eq!(notes(&cues, "run").len(), 7);
    // broken off: nothing after it
    let mut events = bar(0, t, g.beat, 3.0, 1, 1);
    events.retain(|e| e.t < t + 1.4 * g.beat);
    events.push(event(t + 1.4 * g.beat, "mb_off", &[]));
    let (cues, _) = plan_to(60.0, &events);
    assert_eq!(notes(&cues, "run").len(), 5);
    assert_eq!(count(&cues, "whack"), 0);
}

#[test]
fn more_hands_and_never_a_higher_note() {
    let (_, g) = harmony();
    let (cues, _) = plan_to(60.0, &party(2.0 * g.bar, g.beat, false));
    let start = |what: &str| cues.iter().find(|c| c.what == what).map(|c| c.t).unwrap();
    assert!(start("run") < start("thirds") && start("thirds") < start("bass"));
    for what in ["run", "thirds", "whack", "da", "dum", "cucaracha", "dale", "clap"] {
        for (t, p) in notes(&cues, what) {
            let click = p.technique == Technique::Shaft;
            assert!(click || (36.0..=83.0).contains(&p.midi), "{what} at {t}: {}", p.midi);
        }
    }
}

#[test]
fn the_enemy_supplies_the_claps_and_the_last_ones_come_late() {
    let (_, g) = harmony();
    let t = 4.0 * g.bar;
    let at = |b: f64| t + b * g.beat;
    let (cues, dips) = plan_to(60.0, &your_turn(t, g.beat, false, false));
    let dums: Vec<f64> = notes(&cues, "dum").iter().step_by(2).map(|n| n.0).collect();
    assert_eq!(dums.len(), 6);
    for (got, b) in dums.iter().zip([3.0, 4.0, 5.0, 7.0, 8.0, 9.0]) {
        assert!((got - at(b)).abs() < 1e-6);
    }
    // each has its little hop, a third of a beat before, and both have a body of wood
    for ((da, _), dum) in notes(&cues, "da").iter().step_by(2).zip(&dums) {
        assert!((dum - da - g.beat / 3.0).abs() < 1e-6);
    }
    let claps = notes(&cues, "clap");
    assert!(claps.iter().any(|c| (c.0 - at(6.0)).abs() < 1e-6) && claps.iter().any(|c| (c.0 - at(6.5)).abs() < 1e-6));
    // blindfolded it has less to say; a breath before each clap, then nearly a beat of nearly nothing, and from behind
    let blind = dips[0];
    assert!(blind.to == 1.0 && blind.foe < 0.5 && (blind.z - at(10.0)).abs() < 1e-6);
    let breaths: Vec<f64> = dips[1..].iter().map(|d| d.z).collect();
    assert_eq!(breaths.len(), 3);
    for (z, b) in breaths.iter().zip([6.0, 6.5, 10.0]) {
        assert!((z - at(b)).abs() < 1e-6);
    }
    assert!(dips[3].a > at(9.0) && dips[3].a < at(9.4) && dips[3].foe < 0.1 && !dips[3].hush);
    assert!((notes(&cues, "bonk")[0].0 - at(10.0)).abs() < 1e-6);
    // the short one, and the one that wraps a post
    let (cues, _) = plan_to(60.0, &your_turn(t, g.beat, true, false));
    assert_eq!((count(&cues, "clap"), notes(&cues, "dum").len()), (0, 2));
    let (cues, _) = plan_to(60.0, &your_turn(t, g.beat, false, true));
    assert!(count(&cues, "springs") > 0 && (notes(&cues, "bonk")[0].0 - at(4.5)).abs() < 1e-6);
}

#[test]
fn the_band_is_out_while_grandma_takes_her_time() {
    let (_, g) = harmony();
    let t = 4.0 * g.bar;
    let at = |b: f64| t + b * g.beat;
    let (cues, dips) = plan_to(60.0, &grandma(t, g.beat, false));
    let d = dips[0];
    assert_eq!(dips.len(), 2);
    assert!((dips[1].a - at(8.0)).abs() < 1e-6 && (dips[1].z - at(9.0)).abs() < 1e-6);
    assert_eq!(
        (dips[1].to, dips[1].foe, dips[1].own),
        (0.0, 0.0, 0.0),
        "nothing at all"
    );
    assert!((d.a - at(2.0)).abs() < 0.03 && (d.z - at(10.4)).abs() < 0.05);
    assert!(d.hush && d.to == 0.0 && d.foe < 0.1);
    let inside: Vec<&Cue> = cues.iter().filter(|c| c.t > d.a + 1e-6 && c.t < d.z - 1e-6).collect();
    assert!(inside.iter().all(|c| c.out == Out::Alone));
    // a line of two beats that has no last note
    assert_eq!(notes(&cues, "run").len(), 6);
    assert!(notes(&cues, "whack").is_empty());
    // four chords of four, in the key: A minor's, G's, F's and E's places in D minor
    let lament = notes(&cues, "lament");
    assert_eq!(lament.len(), 16);
    let roots: Vec<i32> = lament
        .iter()
        .step_by(4)
        .map(|(_, p)| (p.midi as i32).rem_euclid(12))
        .collect();
    assert_eq!(roots, [2, 0, 10, 9]);
    assert!(
        lament.iter().all(|(t, p)| t + p.dur <= at(8.0) + 1e-6),
        "and none into the beat she waits"
    );
    // and in that one there is only the camera
    let waits: Vec<&str> = inside
        .iter()
        .filter(|c| c.t >= at(8.0) - 1e-6 && c.t < at(9.0) - 1e-6)
        .map(|c| c.what)
        .collect();
    assert_eq!(waits, ["films"; 2]);
    // the answer: the chord they all led to
    let bonk = notes(&cues, "bonk");
    assert_eq!(bonk.len(), 4);
    assert!(bonk.iter().all(|(t, _)| (t - at(9.0)).abs() < 1e-6));
    assert!(
        bonk.iter()
            .all(|(_, p)| [2, 9].contains(&(p.midi as i32).rem_euclid(12)))
    );
    assert_eq!(count(&cues, "cones"), 3);
}

#[test]
fn a_slipper_comes_nearer_and_nearer() {
    let (_, g) = harmony();
    let t = 4.0 * g.bar;
    let (cues, dips) = plan_to(60.0, &grandma(t, g.beat, true));
    let slap = t + 10.0 * g.beat;
    assert_eq!(dips.len(), 1);
    assert!((dips[0].z - slap).abs() < 1e-6 && dips[0].hush);
    let near: Vec<&Cue> = cues.iter().filter(|c| c.what == "nears").collect();
    assert!(near.len() > 12 && near.iter().all(|c| c.t < slap));
    let bars = notes(&cues, "nears");
    assert!(
        bars.windows(3)
            .step_by(2)
            .all(|w| (w[2].1.midi - w[0].1.midi).abs() == 1.0)
    );
    assert!(near[0].gain < near[near.len() - 3].gain);
    assert_eq!(count(&cues, "slap"), 5);
}

#[test]
fn the_song_never_gets_to_its_last_note_until_the_ring_is_bare() {
    let (h, g) = harmony();
    let t = 6.0 * g.bar;
    let at = |b: f64| t + b * g.beat;
    let (cues, dips) = plan_to(60.0, &everybody(t, g.beat));
    // two voices, ten syllables, none on a blow or after the CRACK
    let dale = notes(&cues, "dale");
    assert_eq!(dale.len(), 20);
    assert!(
        dale.iter()
            .all(|(t, _)| *t < at(8.0) && [4.0, 6.0].iter().all(|b| (t - at(*b)).abs() > 0.01))
    );
    // silence, but for one sweet and feet that are still far away
    let hush = dips.iter().find(|d| d.hush).unwrap();
    assert!((hush.a - at(10.0)).abs() < 1e-6 && (hush.z - at(11.0)).abs() < 1e-6);
    let inside: Vec<&Cue> = cues
        .iter()
        .filter(|c| c.t >= hush.a - 1e-6 && c.t < hush.z - 1e-6)
        .collect();
    assert!(inside.iter().all(|c| c.out == Out::Alone));
    assert!(inside.iter().any(|c| c.what == "one"));
    // the children's tune is cut off
    let tune = notes(&cues, "cucaracha");
    assert!(tune.iter().all(|(t, _)| *t < at(13.0)));
    assert!(tune.iter().any(|(t, _)| (t - at(11.0)).abs() < 1e-6));
    // and there it is, very small: the chord's root
    let last = notes(&cues, "last");
    assert_eq!(last.len(), 1);
    assert!((last[0].0 - at(13.5)).abs() < 1e-6);
    let ch = h.chord_at(last[0].0 + 1e-4);
    assert_eq!((last[0].1.midi as i32).rem_euclid(12), h.chord_pcs(ch).unwrap()[0]);
}

#[test]
fn afterwards_every_whack_is_the_long_note_of_the_cucaracha() {
    let (h, g) = harmony();
    let mut events = Vec::new();
    for n in 0..12 {
        events.extend(open_eyes(n, 5.0 * g.bar + 2.0 * n as f64 * g.beat, g.beat));
    }
    let (cues, _) = plan_to(60.0, &events);
    for n in 0..12 {
        let whack = 5.0 * g.bar + (2.0 * n as f64 + 1.0) * g.beat;
        let struck: Vec<_> = notes(&cues, "whack")
            .into_iter()
            .filter(|(t, _)| (t - whack).abs() < 1e-6)
            .collect();
        assert!(struck.len() >= 3 && struck.iter().all(|(t, p)| is_chord_tone(&h, *t, p.midi)));
        let before = notes(&cues, "run")
            .iter()
            .filter(|(t, _)| *t < whack - 1e-6 && *t > whack - 0.8 * g.beat)
            .count();
        assert_eq!(before, 3, "three short ones before whack {n}");
    }
}

#[test]
fn there_are_at_most_four_sweets_a_beat() {
    let (_, g) = harmony();
    let (cues, _) = plan_to(60.0, &party(2.0 * g.bar, g.beat, false));
    let mut at: Vec<i64> = notes(&cues, "sweet")
        .iter()
        .map(|(t, _)| (4.0 * t / g.beat).round() as i64)
        .collect();
    let n = at.len();
    assert!(n > 12);
    at.dedup();
    assert_eq!(at.len(), n);
}

/// The K.O. can come at any moment, a move can be broken off, an event can lack its numbers: every time there is a part, and
/// nothing in it comes after the K.O. or is a note the instrument does not have.
#[test]
fn whatever_happens_there_is_a_part() {
    let (h, g) = harmony();
    let events = party(2.0 * g.bar, g.beat, false);
    let check = |t_ko: f64, events: &[Event]| {
        let (cues, dips) = plan_in(&h, &g, t_ko, events);
        for c in &cues {
            assert!(
                c.t.is_finite() && (0.0..=t_ko + 0.01).contains(&c.t),
                "{} at {}",
                c.what,
                c.t
            );
            assert!(
                c.gain.is_finite() && (0.0..=3.0).contains(&c.gain),
                "{}: {}",
                c.what,
                c.gain
            );
            assert!((-1.0..=1.0).contains(&c.pan));
            let Make::Bar(p) = &c.make else { continue };
            assert!(
                (36.0..=96.0).contains(&p.midi) && p.dur >= 0.05 && p.dur < 5.0,
                "{}",
                c.what
            );
        }
        assert!(dips.iter().all(|d| d.z > d.a && d.z - d.a < 12.0 * g.beat));
    };
    for i in 0..90 {
        check(4.0 + 0.6 * f64::from(i), &events);
    }
    // broken off after any of its events, and the next bar begins
    for i in (0..events.len()).step_by(3) {
        let mut some: Vec<Event> = events[..i].to_vec();
        let t = some.last().map_or(5.0, |e| e.t) + 0.1;
        some.push(event(t, "mb_off", &[]));
        some.extend(bar(9, t + 0.4, g.beat, 3.0, 1, 2));
        check(60.0, &some);
    }
    // and with numbers missing, or words in their place
    for keep in 0..6 {
        let mut bare = events.clone();
        for e in &mut bare {
            e.fields.truncate(1 + keep);
        }
        check(60.0, &bare);
    }
    let mut words = events;
    for e in &mut words {
        for v in e.fields.iter_mut().skip(1) {
            *v = Value::Str("?".into());
        }
    }
    check(60.0, &words);
}

/// A whack that comes with the K.O. is heard, though its beat is a hair later.
#[test]
fn the_last_whack_of_the_fight_is_heard() {
    let (_, g) = harmony();
    let t = 7.0 * g.bar;
    let mut events = bar(0, t, g.beat, 3.0, 1, 1);
    let ko = t + 3.0 * g.beat - 0.02;
    for e in &mut events {
        e.t = e.t.min(ko);
    }
    let (cues, _) = plan_to(ko, &events);
    assert!(notes(&cues, "whack").len() >= 2 && cues.iter().all(|c| c.t <= ko + 0.01));
}

/// The winner's solo joins in after the Dad's turn, and waits no longer than it has to.
#[test]
fn the_solo_waits_for_the_last_note() {
    let ff = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fights/flute_vs_trombone.toml");
    let ff = bf_core::fightfile::FightFile::parse(&std::fs::read_to_string(ff).unwrap()).unwrap();
    let mut show = Show::placeholder(&ff);
    let bar = show.grid.bar;
    for i in 0..300 {
        show.t_ko = 15.0 + 0.13 * f64::from(i);
        show.t_hs = show.t_ko + 0.35;
        show.t_solo = show.grid.next_bar(show.t_ko + 1.6);
        let n = solo_waits(&show);
        let begins = |n: usize| show.t_solo + n as f64 * bar;
        assert!(n <= 2 && begins(n) > free_from(&show));
        assert!(n == 0 || begins(n - 1) <= free_from(&show));
    }
}

#[test]
fn it_wins_and_is_the_last_note_itself() {
    let (h, g) = harmony();
    for i in 0..200 {
        let w = When::new(&g, 20.0 + 0.17 * f64::from(i));
        let mut plan = Plan::new(&h, g.beat, f64::MAX, 0.0);
        plan.won(&w).unwrap();
        let bonk = notes(&plan.cues, "bonk");
        assert!((3..=4).contains(&bonk.len()) && bonk.iter().all(|(t, _)| (t - w.bonk).abs() < 1e-9));
        assert!(bonk.iter().all(|(t, p)| is_chord_tone(&h, *t, p.midi)));
        let tiptoe = notes(&plan.cues, "tiptoe");
        assert!(tiptoe.iter().all(|(t, _)| *t > w.t_hs && *t < w.bonk));
        if !w.quick {
            assert_eq!(tiptoe.len(), 16);
            // and before it a beat in which nobody moves
            assert!(tiptoe.iter().all(|(t, _)| *t < w.bonk - g.beat - 1e-6));
        }
        let mut plan = Plan::new(&h, g.beat, f64::MAX, 0.0);
        plan.lost(&w).unwrap();
        assert!(notes(&plan.cues, "one").iter().all(|(t, _)| *t == w.takes_one()));
        let mut plan = Plan::new(&h, g.beat, f64::MAX, 0.0);
        plan.card(2.0 * g.beat).unwrap();
        assert!(plan.cues.iter().all(|c| c.t > 0.0));
    }
}

/// Classic has one bar and one stroke: every way of striking it still sounds, and stops.
#[test]
fn classics_bar_is_struck_every_way() {
    let rings = |x: &[f64]| {
        x.iter()
            .enumerate()
            .filter(|(_, v)| v.abs() > 0.05)
            .map(|(i, _)| i)
            .max()
            .unwrap()
    };
    let plain = classic(&tone(60, 0.5, 0.9));
    let still = classic(&dead(60, 0.9));
    let click = classic(&shaft(60, 0.9));
    let rolled = classic(&roll(60, 0.8, 0.6, 0.2, 1.0));
    assert!(rings(&click) < rings(&still) && rings(&still) < rings(&plain));
    assert!(rings(&rolled) > (0.7 * SRF) as usize);
    let mut x = plain.clone();
    damped(&mut x, 0.1);
    assert!(x.len() < (0.14 * SRF) as usize && x.last().unwrap().abs() < 1e-3);
    damped(&mut x, 9.0);
    damped(&mut x, -1.0);
    assert!(x.len() <= (0.04 * SRF) as usize);
}

#[test]
fn the_band_gives_way_and_comes_back() {
    let d = Dip {
        a: 1.0,
        z: 2.0,
        to: 0.2,
        foe: 0.5,
        own: 1.0,
        hush: false,
        goes: GOES,
    };
    assert_eq!(d.gain(0.99, d.to), 1.0);
    assert!((d.gain(1.5, d.to) - 0.2).abs() < 1e-9 && (d.gain(1.5, d.foe) - 0.5).abs() < 1e-9);
    assert!((d.gain(2.0, d.to) - 1.0).abs() < 1e-9);
}

/// For the ear and the meter, not a check: `PARTY_WAVS=<folder>` writes every sound of the party into it and prints its
/// levels; `PARTY_REC=<in.bfrec>,<out.bfrec>` puts a made-up evening of the second form into a real fight of the first, to be
/// played with `ballfight sound --rec`. `PARTY_HOW` may name what is different: `wins` (the Marimba has won it), `miss` (its
/// moves miss), `late` (the fight begins eight bars into the evening).
/// Writes what the part does in a recorded fight (in D minor at 140) beside its file, a line a sound.
fn print_cues(path: &Path) {
    let rec = Recording::read(path).unwrap();
    let k = rec.events.iter().find(|e| e.kind == "mb_pose").and_then(Event::who);
    let mine: Vec<Event> = rec
        .events
        .iter()
        .filter(|e| e.kind.starts_with("mb") && e.who() == k)
        .cloned()
        .collect();
    let (cues, dips) = plan_to(rec.t_ko.unwrap(), &mine);
    let mut lines: Vec<String> = cues
        .iter()
        .map(|c| {
            let note = match &c.make {
                Make::Bar(p) => format!("{:.0}\t{:.3}", p.midi, p.dur),
                Make::Foley(x) => format!("-\t{:.3}", x.len() as f64 / SRF),
            };
            format!(
                "{:.4}\t{}\t{note}\t{:.3}\t{:?}\t{:.4}",
                c.t, c.what, c.gain, c.out, c.until
            )
        })
        .collect();
    lines.extend(dips.iter().map(|d| {
        format!(
            "{:.4}\tDIP\t-\t{:.3}\t{:.3}\t{:?}\t{:.4}",
            d.a,
            d.z - d.a,
            d.to,
            d.hush,
            d.z
        )
    }));
    std::fs::write(path.with_extension("cues"), lines.join("\n")).unwrap();
}

#[test]
#[ignore = "writes files, for listening"]
fn made_up_things_to_listen_to() {
    if let Some(dir) = std::env::var_os("PARTY_WAVS").map(PathBuf::from) {
        for (name, x) in foley::tests::all() {
            let n = x.len() as f64;
            let rms = |x: &[f64]| 10.0 * bf_core::dmath::log10(x.iter().map(|v| v * v).sum::<f64>() / n + 1e-12);
            let bands: Vec<String> = [
                (20.0, 150.0),
                (150.0, 500.0),
                (500.0, 2000.0),
                (2000.0, 6000.0),
                (6000.0, 16_000.0),
            ]
            .iter()
            .map(|(lo, hi)| format!("{:6.1}", rms(&synth::bp(&x, *lo, *hi, 2))))
            .collect();
            println!("{name:12} {:5.2} s {:6.1} dB | {}", n / SRF, rms(&x), bands.join(" "));
            let mut bytes = Vec::new();
            for v in &x {
                bytes.extend(((v * 32_000.0) as i16).to_le_bytes());
            }
            std::fs::write(dir.join(format!("{name}.raw")), bytes).unwrap();
        }
    }
    for path in std::env::var("PARTY_CUES").unwrap_or_default().split(',') {
        if !path.is_empty() {
            print_cues(&PathBuf::from(path));
        }
    }
    let Ok(paths) = std::env::var("PARTY_REC") else { return };
    let (from, to) = paths.split_once(',').unwrap();
    let mut rec = Recording::read(&PathBuf::from(from)).unwrap();
    let beat = match &rec.rules["beat"] {
        Value::Float(b) => *b,
        _ => panic!("no beat"),
    };
    let t_ko = rec.t_ko.unwrap();
    // nothing of the first form's is left, and none of its blows
    let theirs = |e: &Event| e.who() != Some(0) || matches!(e.kind.as_str(), "ko" | "rope" | "setup" | "level");
    rec.events.retain(theirs);
    let how = std::env::var("PARTY_HOW").unwrap_or_default();
    let mut mine = party(8.0 * beat, beat, how.contains("miss"));
    if how.contains("late") {
        let by = 32.0 * beat;
        // (the numbers that are times go back with it)
        for e in &mut mine {
            e.t -= by;
            for v in &mut e.fields {
                if let Value::Float(x) = v
                    && *x > 8.0 * beat
                {
                    *x -= by;
                }
            }
        }
        mine.retain(|e| e.t >= 8.0 * beat - 1e-6);
    }
    let blows: Vec<Event> = mine
        .iter()
        .filter_map(|e| {
            let kind = match e.kind.as_str() {
                "mb_whack" if matches!(int(e, 5), 1 | 2 | 6..=12) => "whack",
                "mba_bonk" => "own_head",
                "mbb_bonk" => "grandma",
                "mbc_bowl" => "star",
                _ => return None,
            };
            let mut fields = vec![
                Value::Int(0),
                Value::Int(1),
                Value::Float(20.0),
                Value::Float(0.5),
                Value::Float(0.5),
            ];
            fields.extend([Value::Str(kind.into()), Value::Int(0)]);
            Some(Event {
                t: e.t,
                kind: "hit".into(),
                fields,
            })
        })
        .collect();
    let pose = event(8.0 * beat, "mb_pose", &[1.0; 16]);
    mine.extend(blows);
    mine.push(pose);
    rec.events.extend(mine.into_iter().filter(|e| e.t <= t_ko));
    rec.events.sort_by(|a, b| a.t.total_cmp(&b.t));
    rec.rules
        .insert("forms".into(), Value::List(vec![Value::Int(2), Value::Int(1)]));
    if how.contains("wins") {
        rec.winner = Some(0);
    }
    rec.write(&PathBuf::from(to)).unwrap();
}
