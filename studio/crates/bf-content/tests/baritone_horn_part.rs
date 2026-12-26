//! The BARITONE HORN's second form in the ear, played into a mix: passes and specials written here on the example episode's
//! grid (the events' contents: the design of 2026-12-23), whole, broken off, ended by the K.O., and with times that make no
//! sense. What it writes down, note by note, is checked beside the part itself (`fighters/baritone_horn/sound_form2/tests.rs`).

mod common;

use bf_content::SoundBuild;
use bf_content::fighters::baritone_horn::BaritoneHornSound;
use bf_core::event::{Event, Value};
use bf_core::show::Show;
use bf_sound::SRF;
use bf_sound::mix::Mix;
use bf_sound::traits::Sound;

use common::EPISODE;

/// `(beats from its start, kind, data)`; a time in the data is in beats too.
#[derive(Clone, Copy)]
enum D {
    At(f64),
    X(f64),
}
use D::{At, X};

type Move = Vec<(f64, String, Vec<D>)>;

/// A pass with a call of two beats: its rung, and 0 (it lands) or 2 (it is HIM).
fn pass(rung: f64, how: f64) -> Move {
    let mut lock = vec![X(rung), X(0.0)];
    lock.extend([X(0.0); 12]);
    lock.extend([X(0.0), X(0.5), At(2.25), At(3.0), At(3.5), At(4.0), X(how)]);
    let mut m = vec![
        (0.0, "bh_call", vec![At(2.0), X(2.0), X(rung)]),
        (2.0, "bh_lock", lock),
        (2.25, "bh_go", vec![]),
    ];
    if how == 2.0 {
        m.push((3.0, "bh_toss", vec![X(0.0), X(0.0), X(1.0), X(1.0), At(5.0)]));
    } else {
        m.push((3.0, "bh_cloth", vec![]));
        m.push((3.5, "bh_yank", vec![]));
        m.push((4.0, "bh_crash", vec![X(0.0), X(0.0), X(1.0), X(0.0), X(1.0), X(rung)]));
        m.push((5.0, "bh_ole", vec![X(rung), X(1.0)]));
    }
    m.into_iter().map(|(at, k, d)| (at, k.to_string(), d)).collect()
}

fn scene(name: &str, did: &[(f64, &str, f64)]) -> Move {
    let mut m = vec![(0.0, format!("{name}_start"), vec![At(0.0)])];
    m.extend(
        did.iter()
            .map(|&(at, what, n)| (at, format!("{name}_{what}"), vec![X(n)])),
    );
    m
}

fn moves() -> Vec<(&'static str, Move, &'static str)> {
    let point = [
        (1.0, "go", 0.0),
        (1.75, "whisk", 0.0),
        (2.0, "thunk", 0.0),
        (3.0, "tap", 0.0),
        (4.0, "crack", 0.0),
        (4.5, "rotor", 0.0),
        (5.5, "snap", 0.0),
        (6.0, "bonk", 0.0),
        (6.5, "half", 0.0),
    ];
    let love = [
        (0.0, "thump", 0.0),
        (0.67, "thump", 2.0),
        (1.0, "look", 0.0),
        (1.2, "clonk", 0.0),
        (2.0, "heart", 0.0),
        (3.0, "bolt", 0.0),
        (4.0, "hoof", 0.0),
        (5.0, "slurp", 0.0),
        (6.0, "wiggle", 0.0),
        (7.0, "sit", 0.0),
        (8.0, "up", 0.0),
        (8.5, "moo", 0.0),
    ];
    vec![
        ("the first pass", pass(1.0, 0.0), "bh_off"),
        ("the seventh pass", pass(7.0, 0.0), "bh_off"),
        ("the cow's bell has it", pass(11.0, 0.0), "bh_off"),
        ("it gets HIM", pass(12.0, 2.0), "bh_off"),
        ("POINT TAKEN", scene("bhp", &point), "bhp_off"),
        ("LOVE AT FIRST SIGHT", scene("bhl", &love), "bhl_off"),
        ("THE ROSE", rose(), "bhr_off"),
    ]
}

fn rose() -> Move {
    let did = [
        (0.0, "rag", 0.0),
        (1.0, "yank", 0.0),
        (2.0, "over", 0.0),
        (3.0, "down", 0.0),
        (4.0, "ram", 0.0),
        (5.0, "spin", 0.0),
        (6.0, "bud", 0.0),
        (8.0, "bloom", 0.0),
        (9.0, "shut", 0.0),
        (9.25, "spit", 0.0),
        (9.5, "post", 0.0),
        (9.5, "ole", 0.0),
    ];
    scene("bhr", &did)
}

fn top(x: &[[f64; 2]], a: f64, b: f64) -> f64 {
    let at = |t: f64| ((t.max(0.0) * SRF) as usize).min(x.len());
    let span = &x[at(a)..at(b).max(at(a))];
    span.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()))
}

/// What the fighter on side `k` plays for `m`, begun `t0` seconds into the video over a band of steady noise: its own bus, the
/// enemy's, the effects, the band. With `off` (a kind and a time in beats) the move is broken off there.
fn played(m: &Move, t0: f64, k: usize, off: Option<(&str, f64)>) -> [Vec<[f64; 2]>; 4] {
    let ep = &*EPISODE;
    let show = Show::new(&ep.rec, &ep.ff).unwrap();
    let beat = show.grid.beat;
    let mut rec = ep.rec.clone();
    let mut say = |at: f64, kind: &str, data: &[D]| {
        let mut fields = vec![Value::Int(k as i64)];
        fields.extend(data.iter().map(|d| match d {
            At(b) => Value::Float(t0 + b * beat),
            X(x) => Value::Float(*x),
        }));
        rec.events.push(Event {
            t: t0 + at * beat,
            kind: kind.into(),
            fields,
        });
    };
    // (that he has a second form at all)
    say(0.0, "bh_pose", &[]);
    let cut = off.map_or(f64::MAX, |o| o.1);
    for (at, kind, data) in m.iter().filter(|e| e.0 <= cut) {
        say(*at, kind, data);
    }
    if let Some((kind, at)) = off {
        say(at, kind, &[]);
    }
    rec.events.sort_by(|a, b| a.t.total_cmp(&b.t));
    let b = SoundBuild::new(&show, &rec, &ep.ff).unwrap();
    let part = BaritoneHornSound::new(k);
    let foe = b.ctx.bus_of(&show.names[1 - k]);
    let mut mix = Mix::new(show.grid.dur + 4.0);
    let n = ((show.grid.dur + 4.0) * SRF) as usize;
    mix.place("band", &bf_sound::mix::Sig::Mono(vec![0.25; n]), 0.0, 1.0, 0.0);
    part.give_way(&b.ctx, &mut mix).unwrap();
    let own = part.bus(&b.ctx);
    [own.as_str(), foe.as_str(), "fx", "band"].map(|name| mix.bus(name).map_or_else(Vec::new, |x| x.to_vec()))
}

/// Every move, whole, in both corners: numbers, heard, not over full scale, nothing before it, and gone three seconds after.
#[test]
fn every_move_is_played() {
    let beat = EPISODE.ff.grid().beat;
    for (i, (what, m, _)) in moves().into_iter().enumerate() {
        let t0 = 12.0;
        let [own, foe, fx, _] = played(&m, t0, i % 2, None);
        for (bus, x) in [("own", &own), ("the enemy's", &foe), ("fx", &fx)] {
            assert!(x.iter().flatten().all(|v| v.is_finite()), "{what}: {bus}");
            let peak = top(x, 0.0, f64::MAX);
            assert!((0.01..1.3).contains(&peak), "{what}: {bus} peaks at {peak}");
            // (a box is wound up a little before)
            assert_eq!(top(x, 0.0, t0 - 0.5 * beat), 0.0, "{what}: {bus} before it");
            let end = t0 + m.last().unwrap().0 * beat + 3.0;
            assert!(top(x, end, f64::MAX) < 2e-3, "{what}: {bus} long after it");
        }
    }
}

/// The band goes down to a third under a pass, is gone when it crashes, and is back a beat later. In the bud of THE ROSE there
/// is nothing at all on any bus, for two beats.
#[test]
fn there_is_room_for_the_note_that_is_missing() {
    let beat = EPISODE.ff.grid().beat;
    let at = |b: f64| 12.0 + b * beat;
    let [_, foe, _, band] = played(&pass(2.0, 0.0), 12.0, 0, None);
    let (before, under) = (top(&band, at(1.0), at(1.9)), top(&band, at(2.5), at(3.9)));
    assert!((under / before - 0.33).abs() < 0.02, "{under} under {before}");
    assert!(top(&band, at(4.0), at(4.2)) < 1e-6 && top(&band, at(4.8), at(5.0)) == before);
    assert!(top(&foe, at(4.0), at(4.25)) > 0.05);
    for k in [0, 1] {
        for x in played(&rose(), 12.0, k, None) {
            assert!(top(&x, at(6.1), at(7.9)) < 1e-4);
            assert!(top(&x, at(8.0), at(9.0)) > 0.05 || top(&x, at(8.0), at(9.0)) == 0.0);
        }
    }
}

/// Broken off anywhere: nothing long goes on after it, and the band is back.
#[test]
fn a_move_broken_off_falls_silent() {
    let beat = EPISODE.ff.grid().beat;
    for (i, (what, m, kind)) in moves().into_iter().enumerate() {
        // (a pass is over with its crash, or when he flies)
        let last = if kind == "bh_off" { 3.3 } else { m.last().unwrap().0 };
        for j in 0..3 {
            let at = 0.35 + (last - 0.7) * f64::from(j) / 2.0;
            let [own, foe, fx, band] = played(&m, 12.0, i % 2, Some((kind, at)));
            let end = 12.0 + at * beat;
            for (bus, x) in [("own", &own), ("the enemy's", &foe), ("fx", &fx)] {
                assert!(x.iter().flatten().all(|v| v.is_finite()), "{what} cut at {at}: {bus}");
                let left = top(x, end + 1.6, f64::MAX);
                assert!(left < 0.02, "{what} cut at {at}: {bus} still at {left}");
            }
            let back = top(&band, end + 0.5, end + 0.6);
            assert!(back > 0.1, "{what} cut at {at}: the band is at {back}");
        }
    }
}

/// The K.O. in the middle of a move, and a move whose times make no sense: no panic, no sound that is not a number.
#[test]
fn the_ko_in_the_middle_and_odd_times_are_no_trouble() {
    let ep = &*EPISODE;
    let show = Show::new(&ep.rec, &ep.ff).unwrap();
    for (i, (what, m, _)) in moves().into_iter().enumerate() {
        let before = [0.4, 1.3, 2.2, 4.1][i % 4];
        for bus in played(&m, show.t_ko - before, 1, None) {
            assert!(bus.iter().flatten().all(|v| v.is_finite()), "{what}");
        }
        // squeezed into nothing: every event at once, at the very start; and backwards
        for squeeze in [0.0, -0.5] {
            let flat: Move = m
                .iter()
                .map(|(at, k, d)| (squeeze * at, k.clone(), d.clone()))
                .collect();
            for bus in played(&flat, 6.0, 0, None) {
                assert!(bus.iter().flatten().all(|v| v.is_finite()), "{what}, at once");
            }
        }
    }
}
