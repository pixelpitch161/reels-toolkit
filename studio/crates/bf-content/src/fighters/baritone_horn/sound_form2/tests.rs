//! The part as it is written, checked without a sound: fights by hand, with the events of the design at the design's times.

use bf_core::event::{Event, Value};

use super::tune::tests::harmony;
use super::tune::{Key, REFRAIN};
use super::{ALONE, By, Cue, Facts, Plan, SAME, THIRD, Who, written};

/// A beat of these fights.
const Q: f64 = 0.45;

fn facts(key: &str, mode: &str) -> Facts {
    Facts {
        key: Key::of(&harmony(key, mode).0),
        q: Q,
        t_ko: 1e3,
        won: true,
        foe: (55, 88),
        drum: false,
        pan: -0.35,
    }
}

fn e(t: f64, kind: &str, rest: &[f64]) -> Event {
    let mut fields = vec![Value::Int(0)];
    fields.extend(rest.iter().map(|&x| Value::Float(x)));
    Event {
        t,
        kind: kind.into(),
        fields,
    }
}

/// A pass with its LOCK at `t`: rung, kind (0 called, 1 a link, 2 not), how (0 lands, 1 runs past, 2 at HIM).
fn pass(t: f64, rung: i64, kind: i64, how: i64) -> Vec<Event> {
    let at = |b: f64| t + b * Q;
    let r = rung as f64;
    let mut out = Vec::new();
    if kind == 0 {
        let c = [2, 1, 1, 4, 1, 1, 4, 1, 1, 4, 1, 1][(rung - 1) as usize];
        out.push(e(t - c as f64 * Q, "bh_call", &[t, c as f64, r, 0.0, 0.0]));
    }
    let mut lock = vec![r, kind as f64];
    lock.extend([0.0; 12]);
    lock.extend([
        f64::from(u8::from(rung == 5)),
        0.5,
        at(0.25),
        at(1.0),
        at(1.5),
        at(2.0),
        how as f64,
    ]);
    out.push(e(t, "bh_lock", &lock));
    out.push(e(at(0.25), "bh_go", &[0.0, 0.0]));
    if how == 2 {
        out.push(e(at(1.0), "bh_toss", &[0.0, 0.0, 1.0, 1.0, at(3.0)]));
        out.push(e(at(3.0), "bh_land", &[1.0, 1.0]));
        return out;
    }
    out.push(e(at(1.0), "bh_cloth", &[0.0, 0.0]));
    if how == 0 {
        out.push(e(at(1.5), "bh_yank", &[0.0, 0.0, 1.0, 0.0, r]));
    }
    let post = f64::from(u8::from(rung == 5));
    out.push(e(at(2.0), "bh_crash", &[0.0, 0.0, 1.0, 0.0, post, r, kind as f64]));
    out.push(e(at(2.25), "bh_free", &[0.0, 0.0]));
    out.push(e(at(3.0), "bh_ole", &[r, r]));
    out
}

/// A special from `t`: its start, and `(beat, what, number)`.
fn scene(t: f64, name: &str, did: &[(f64, &str, i64)]) -> Vec<Event> {
    let mut out = vec![e(t, &format!("{name}_start"), &[t])];
    for &(b, what, n) in did {
        out.push(e(t + b * Q, &format!("{name}_{what}"), &[n as f64]));
    }
    out
}

fn point(t: f64) -> Vec<Event> {
    let did = [
        (1.0, "go", 0),
        (1.75, "whisk", 0),
        (2.0, "thunk", 0),
        (3.0, "tap", 0),
        (3.5, "tap", 1),
        (3.75, "tap", 2),
        (4.0, "crack", 0),
        (4.5, "rotor", 0),
        (5.5, "snap", 0),
        (6.0, "bonk", 0),
        (6.5, "half", 0),
        (7.0, "end", 0),
    ];
    scene(t, "bhp", &did)
}

fn love(t: f64) -> Vec<Event> {
    let did = [
        (0.0, "thump", 0),
        (0.333, "thump", 1),
        (0.667, "thump", 2),
        (1.0, "look", 0),
        (1.2, "clonk", 0),
        (1.5, "wreath", 0),
        (2.0, "heart", 0),
        (2.5, "heart", 1),
        (3.0, "bolt", 0),
        (4.0, "hoof", 0),
        (4.5, "hoof", 1),
        (5.0, "slurp", 0),
        (6.0, "wiggle", 0),
        (6.5, "wiggle", 1),
        (7.0, "sit", 0),
        (8.0, "up", 0),
        (8.5, "moo", 0),
        (9.0, "end", 0),
    ];
    scene(t, "bhl", &did)
}

fn rose(t: f64) -> Vec<Event> {
    let did = [
        (0.0, "rag", 0),
        (1.0, "yank", 0),
        (2.0, "over", 0),
        (3.0, "down", 0),
        (4.0, "ram", 0),
        (5.0, "spin", 0),
        (6.0, "bud", 0),
        (8.0, "bloom", 0),
        (9.0, "shut", 0),
        (9.25, "spit", 0),
        (9.5, "post", 0),
        (9.5, "ole", 0),
        (10.5, "end", 0),
    ];
    scene(t, "bhr", &did)
}

fn write(f: Facts, events: &[Event]) -> Plan {
    let mine: Vec<&Event> = events.iter().filter(|e| e.t <= f.t_ko + SAME).collect();
    written(f, &mine, &[])
}

fn midi(c: &Cue) -> i32 {
    match &c.by {
        By::Horn(p) | By::Band(_, p) | By::Foe(p, _) => p.midi as i32,
        _ => panic!("{} has no note", c.what),
    }
}

/// How long a cue sounds: its own length (a note rings on a little), or up to where it is stopped.
fn over(c: &Cue) -> f64 {
    let secs = match &c.by {
        By::Horn(p) | By::Band(_, p) => p.dur + 0.2,
        By::Foe(p, _) => p.dur + 0.35,
        By::Thing(x) => x.len() as f64 / bf_sound::SRF,
        By::Stands(x) => x.len() as f64 / bf_sound::SRF,
    };
    (c.t + secs).min(c.stop)
}

fn named<'a>(p: &'a Plan, what: &'a str) -> impl Iterator<Item = &'a Cue> {
    p.cues.iter().filter(move |c| c.what == what)
}

/// What is left of `who` at `t`.
fn left(p: &Plan, who: Who, t: f64) -> f64 {
    let dips = p.dips.iter().filter(|d| d.who == who);
    dips.map(|d| d.gain(t)).fold(1.0, f64::min)
}

/// One bar of the refrain a pass, in its order, on the grid from LOCK; and its last note is the enemy's, on the crash.
#[test]
fn a_pass_is_a_bar_and_the_enemy_has_the_last_note() {
    for (key, mode) in [("D", "harmonic minor"), ("F", "major"), ("A", "dorian")] {
        let f = facts(key, mode);
        for (n, rung) in [1, 2, 3, 4, 5, 7, 8, 6].into_iter().enumerate() {
            // `n` passes before it, so that this is bar `n`
            let mut events: Vec<Event> = (0..n).flat_map(|j| pass(10.0 * (j + 1) as f64, 2, 0, 0)).collect();
            let t = 10.0 * (n + 1) as f64;
            events.extend(pass(t, rung, 0, 0));
            let p = write(f, &events);
            let bar = &REFRAIN[n % 4];
            let tune: Vec<&Cue> = named(&p, "tune").filter(|c| c.t >= t).collect();
            assert_eq!(tune.len(), bar.notes.len(), "rung {rung}");
            for (c, note) in tune.iter().zip(bar.notes) {
                assert!((c.t - t - note.0 * Q).abs() < 1e-9);
                assert_eq!(midi(c), f.key.at(note.1));
                assert!(c.stop <= t + 2.0 * Q + 1e-9, "the horn is out of the way of the crash");
            }
            let owed: Vec<&Cue> = named(&p, "owed").filter(|c| c.t >= t).collect();
            assert_eq!(owed.len(), 1);
            assert!((owed[0].t - t - 2.0 * Q).abs() < 1e-9);
            assert_eq!(
                (midi(owed[0]) - f.key.at(bar.owed)).rem_euclid(12),
                0,
                "{key} {mode} {n}"
            );
            assert!((55..=88).contains(&midi(owed[0])), "on its own instrument");
            assert_eq!(named(&p, "clap").filter(|c| c.t >= t).count(), 1);
        }
    }
}

/// From LOCK the band is down to a third, on the crash there is nobody at all, and a beat after LOCK + 2 all is as it was.
#[test]
fn everybody_gives_way() {
    let p = write(facts("D", "minor"), &pass(10.0, 3, 0, 0));
    let at = |b: f64| 10.0 + b * Q;
    assert_eq!(left(&p, Who::Band, at(-1.0)), 1.0);
    for b in [0.4, 1.0, 1.9] {
        assert!((left(&p, Who::Band, at(b)) - THIRD).abs() < 1e-9, "{b}");
        assert!(left(&p, Who::Foe, at(b)) < 0.11 && left(&p, Who::Own, at(b)) < 1e-9);
        assert_eq!(left(&p, Who::Fx, at(b)), 1.0);
    }
    for who in [Who::Band, Who::Foe, Who::Own, Who::Fx] {
        for b in [2.0, 2.1, 2.0 + 0.9 * ALONE] {
            assert!(left(&p, who, at(b)) < 1e-9, "{who:?} {b}");
        }
        assert_eq!(left(&p, who, at(3.0)), 1.0, "{who:?}");
    }
}

/// What the enemy does before LOCK is beside the beat; the castanets are on it.
#[test]
fn two_wills_until_lock() {
    for rung in [1, 2, 4] {
        let p = write(facts("D", "minor"), &pass(10.0, rung, 0, 0));
        let off = |c: &Cue| {
            let s16 = (c.t - 10.0) / (Q / 4.0);
            (s16 - s16.round()).abs()
        };
        let before = |what| named(&p, what).filter(|c| c.t < 9.999).map(off).collect::<Vec<_>>();
        let (scrapes, clicks) = (before("scrape"), before("castanet"));
        assert!(scrapes.len() == 2 && scrapes.iter().all(|&x| x > 0.15), "{scrapes:?}");
        assert!(clicks.len() >= 3 && clicks.iter().all(|&x| x < 1e-6));
    }
}

/// A drop owes the same bar again; a link has the next one; what gets HIM is the end of the phrase, and then it begins again.
#[test]
fn the_phrase_goes_on_where_it_was() {
    let f = facts("D", "minor");
    let mut events = pass(10.0, 1, 0, 0);
    let mut dropped = pass(20.0, 2, 0, 0);
    dropped.truncate(1);
    dropped.push(e(20.0 - 0.45 * Q, "bh_drop", &[0.0]));
    events.extend(dropped);
    events.extend(pass(30.0, 2, 0, 0));
    events.extend(pass(30.0 + 2.0 * Q, 8, 1, 0));
    events.extend(pass(40.0, 12, 0, 2));
    events.extend(pass(50.0, 1, 0, 0));
    let p = write(f, &events);
    // (the last short note of a bar tells which it is)
    let ends = |t: f64| {
        let last = named(&p, "tune").filter(|c| c.t >= t && c.t < t + 1.9 * Q).last();
        midi(last.expect("a tune"))
    };
    let of = |bar: usize| f.key.at(REFRAIN[bar].notes[REFRAIN[bar].notes.len() - 1].1);
    assert_eq!(named(&p, "cough").filter(|c| c.t < 30.0).count(), 4);
    assert_eq!(named(&p, "tune").filter(|c| (15.0..25.0).contains(&c.t)).count(), 0);
    assert_eq!([ends(10.0), ends(30.0), ends(30.0 + 2.0 * Q)], [of(0), of(1), of(2)]);
    assert_eq!(ends(50.0), of(0));
    let his = named(&p, "his own").next().expect("his own note");
    assert_eq!((his.t, midi(his)), (40.0 + Q, f.key.at(-2)));
}

/// Nobody plays home before the K.O. but the bar that begins on it.
#[test]
fn home_is_kept_for_the_end() {
    let f = facts("D", "minor");
    let mut events: Vec<Event> = (0..8).flat_map(|j| pass(10.0 + 5.0 * j as f64, 6, 0, 0)).collect();
    events.extend(point(60.0));
    events.extend(love(70.0));
    events.extend(rose(80.0));
    let p = write(f, &events);
    for c in &p.cues {
        if matches!(c.what, "tune" | "owed" | "grace" | "second") && midi(c).rem_euclid(12) == f.key.home % 12 {
            let bar_four = [25.0, 45.0].iter().any(|t| (c.t - t).abs() < 1e-9);
            assert!(bar_four || c.what == "second", "{} at {}", c.what, c.t);
        }
    }
}

/// The two beats of nothing are nothing: whatever has been played has ended, and all the rest is turned off.
#[test]
fn the_rose_opens_in_silence() {
    let p = write(facts("D", "minor"), &rose(10.0));
    let at = |b: f64| 10.0 + b * Q;
    for c in &p.cues {
        let (from, to) = (c.t, over(c));
        assert!(to < at(6.05) || from > at(7.9), "{} from {from} to {to}", c.what);
    }
    for who in [Who::Band, Who::Foe, Who::Own, Who::Fx] {
        for b in [0.2, 3.0, 6.5, 7.9, 9.0, 9.7] {
            assert!(left(&p, who, at(b)) < 1e-9, "{who:?} {b}");
        }
        assert_eq!(left(&p, who, at(11.0)), 1.0);
    }
    // the box is alone, in major, and the third is everybody's, on the beat
    let major = facts("D", "minor").key.major();
    let bloom: Vec<&Cue> = named(&p, "bloom").filter(|c| matches!(c.by, By::Horn(_))).collect();
    assert_eq!((bloom[0].t, midi(bloom[0])), (at(8.0), major.at(3)));
    let owed: Vec<(f64, i32)> = named(&p, "owed")
        .map(|c| (c.t, (midi(c) - major.home).rem_euclid(12)))
        .collect();
    assert_eq!(owed, [(at(8.0), 4), (at(9.5), 7)]);
}

/// The taps are the bar, the rotor has the next, and one BONK pays; the bull is sat on where the Habanera has its third.
#[test]
fn the_specials_owe_it_too() {
    let f = facts("D", "minor");
    let p = write(f, &[point(10.0), love(20.0), pass(40.0, 2, 0, 0)].concat());
    let at = |t: f64, b: f64| t + b * Q;
    assert_eq!(named(&p, "tap").count(), 3);
    let owed: Vec<(f64, i32)> = named(&p, "owed")
        .map(|c| (c.t, (midi(c) - f.key.home).rem_euclid(12)))
        .collect();
    assert_eq!(owed[..2], [(at(10.0, 6.0), 3), (at(20.0, 7.0), 3)]);
    let song: Vec<i32> = named(&p, "habanera").map(|c| midi(c) - f.key.home).collect();
    assert_eq!(song.len(), 9);
    assert!(song.windows(2).all(|w| w[1] <= w[0]), "{song:?}");
    // the bars 1 and 2 were in the special
    let next = named(&p, "tune").filter(|c| c.t < 41.0).last().map(midi);
    assert_eq!(next, Some(f.key.at(REFRAIN[2].notes[2].1)));
}

/// Whenever a move is broken off, whatever is not a blow stops there, and everybody is back.
#[test]
fn a_move_may_be_broken_off_anywhere() {
    let f = facts("G", "major");
    let moves: [(&str, Vec<Event>, f64); 8] = [
        ("bh_off", pass(20.0, 1, 0, 0), 4.0),
        ("bh_off", pass(20.0, 7, 0, 0), 4.0),
        ("bh_off", pass(20.0, 10, 0, 0), 4.0),
        ("bh_off", pass(20.0, 9, 2, 0), 4.0),
        ("bh_off", pass(20.0, 11, 0, 0), 4.0),
        ("bhp_off", point(20.0), 7.0),
        ("bhl_off", love(20.0), 9.0),
        ("bhr_off", rose(20.0), 10.5),
    ];
    for (kind, all, beats) in moves {
        let from = all[0].t;
        for j in 1..(3.0 * (beats + 2.0)) as usize {
            let off = from + j as f64 * Q / 3.0 + 0.003;
            let mut events: Vec<Event> = all.iter().filter(|e| e.t < off).cloned().collect();
            let done = events.iter().any(|e| e.kind == "bh_crash");
            events.push(e(off, kind, &[]));
            let p = write(f, &events);
            if done {
                // (a pass is over with its crash)
                continue;
            }
            for c in &p.cues {
                assert!(c.t < off || c.what == "cough", "{kind} {}: {} at {}", off, c.what, c.t);
                assert!(
                    c.stop <= off || c.stop.is_infinite() || c.what == "cough",
                    "{kind} {off}: {} stops at {}",
                    c.what,
                    c.stop
                );
            }
            for who in [Who::Band, Who::Foe, Who::Own, Who::Fx] {
                assert_eq!(left(&p, who, off + 0.5), 1.0, "{kind} {off}: {who:?}");
            }
        }
    }
}

/// The K.O. may be anywhere: nothing begins after it. The crash that is it owes nothing, and home is played once.
#[test]
fn the_fight_may_end_anywhere() {
    let all = [pass(10.0, 6, 0, 0), point(20.0), love(30.0), rose(40.0)].concat();
    for j in 0..40 {
        let mut f = facts("D", "minor");
        (f.t_ko, f.won) = (9.0 + 0.91 * f64::from(j), j % 2 == 0);
        let p = write(f, &all);
        for c in &p.cues {
            assert!(c.t <= f.t_ko + SAME, "{} at {}", c.what, c.t);
            assert!(c.stop <= f.t_ko || c.stop.is_infinite());
        }
        assert!(p.dips.iter().all(|d| d.z <= f.t_ko));
    }
    for (events, t) in [
        (pass(10.0, 5, 0, 0), 10.0 + 2.0 * Q),
        (point(10.0), 10.0 + 6.0 * Q),
        (love(10.0), 10.0 + 7.0 * Q),
        (rose(10.0), 10.0 + 9.5 * Q),
    ] {
        let mut f = facts("D", "minor");
        f.t_ko = t;
        let p = write(f, &events);
        assert_eq!(named(&p, "owed").filter(|c| (c.t - t).abs() < SAME).count(), 0);
        f.won = false;
        assert_eq!(
            named(&write(f, &events), "owed")
                .filter(|c| (c.t - t).abs() < SAME)
                .count(),
            1
        );
    }
    // home, with the major third in a minor fight, and over in time
    let f = facts("D", "minor");
    for end in [10.4, 11.3, 12.0] {
        let mut p = Plan::new(f);
        super::home(&mut p, 10.0, end);
        let third = named(&p, "major")
            .map(|c| (midi(c) - f.key.home).rem_euclid(12))
            .collect::<Vec<_>>();
        assert!(third.contains(&4) && !third.contains(&3));
        assert!(p.cues.iter().all(|c| match &c.by {
            By::Horn(n) | By::Band(_, n) | By::Foe(n, _) => c.t + n.dur <= end + 0.02,
            _ => true,
        }));
    }
}
