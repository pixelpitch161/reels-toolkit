//! The VIBRAPHONE's part on moves no quick fight shows: every way a move of its can end (the sheep that land beside a
//! head, the wolf that bites air, a NO VIBES, a pancake, a road nobody walks), and each of them broken off at any
//! moment, by a wake, a grab or the K.O.: what it plays is whole, and nothing long goes on after the move.
//!
//! The moves are written here, on the example episode's grid (the events' contents: `bf_sim::brain::vibraphone`); the
//! part reads nothing else of a fight.

mod common;

use bf_content::SoundBuild;
use bf_content::fighters::vibraphone::VibraphoneSound;
use bf_core::event::{Event, Value};
use bf_core::show::Show;
use bf_sound::SRF;
use bf_sound::mix::Mix;
use bf_sound::traits::Sound;

use common::EPISODE;

/// One move: its events, `(beats from its start, kind, data)`; `At` is a time in beats, `N` a whole number, `X` a place.
#[derive(Clone, Copy)]
enum D {
    At(f64),
    N(i64),
    X(f64),
}
use D::{At, N, X};

type Move = Vec<(f64, &'static str, Vec<D>)>;

/// A road of `bars`, walked with `hops` and ended by `swing` (0 flat, 1 golf, 2 nail).
fn walked(bars: i64, hops: i64, swing: i64) -> Move {
    let last = 1.5 + 0.5 * (hops - 1) as f64;
    let ts = last + if swing == 0 { 0.5 } else { 1.0 };
    let mut m: Move = vec![
        (
            0.0,
            "vb_road",
            vec![At(0.0), X(0.0), X(0.0), X(1.0), X(0.0), N(bars), At(1.0), N(1)],
        ),
        (
            1.0,
            "vb_catch",
            vec![X(1.0), X(0.0), N(bars - 1), N(hops), N(swing), At(ts)],
        ),
    ];
    for i in 0..hops {
        m.push((
            1.5 + 0.5 * i as f64,
            "vb_step",
            vec![N(i), N(hops), N(0), X(0.0), X(0.0)],
        ));
    }
    m.push((1.7, "vb_pop", vec![N(2), X(0.0), X(0.0)]));
    let t1 = ts + if swing == 2 { 2.0 } else { 1.0 };
    m.push((
        ts,
        "vb_smack",
        vec![
            X(0.0),
            X(0.0),
            X(1.0),
            X(0.0),
            N(hops),
            N(swing),
            At(t1),
            X(2.4),
            X(0.3),
        ],
    ));
    m.push((ts, "vb_yarn", vec![N(1), X(0.0), X(0.0), X(-1.3), X(2.0), At(ts + 1.0)]));
    m.push((t1, "vb_slam", vec![X(2.4), X(0.3), N(swing)]));
    m.sort_by(|a, b| a.0.total_cmp(&b.0));
    m
}

/// A road nobody walks: tiptoe, and a jab that lands or not.
fn missed(bars: i64, hit: i64) -> Move {
    let mut m: Move = vec![
        (
            0.0,
            "vb_road",
            vec![At(0.0), X(0.0), X(0.0), X(1.0), X(0.0), N(bars), At(1.0), N(2)],
        ),
        (1.5, "vb_miss", vec![N(bars - 1), X(1.0), X(0.0)]),
    ];
    for i in 0..bars {
        m.push((2.0 + 0.5 * i as f64, "vb_tip", vec![N(i), N(bars), X(0.0), X(0.0)]));
    }
    m.push((2.0 + 0.5 * bars as f64, "vb_jab", vec![X(0.0), X(0.0), N(hit)]));
    m
}

/// The sleeper wakes, and the club comes down on its owner.
fn woken() -> Move {
    let mut m = walked(4, 4, 1);
    m.retain(|e| e.0 <= 2.6);
    m.push((2.7, "vb_pop", vec![N(1), X(0.0), X(0.0)]));
    m.push((2.95, "vb_pop", vec![N(0), X(0.0), X(0.0)]));
    m.push((2.95, "vb_wake", vec![N(0), X(0.0), X(0.0)]));
    m.push((3.45, "vb_bonk", vec![X(0.0), X(0.0)]));
    m
}

/// Three sheep, each with its own end (`vs_boing`, `vs_dud` or `vs_shorn`), and the wolf, which bites or does not.
fn sheep(ends: [&'static str; 3], bit: i64) -> Move {
    let mut m: Move = vec![(0.0, "vs_start", vec![At(0.0), N(3), At(6.0)])];
    for (i, end) in ends.into_iter().enumerate() {
        let off = 1.0 + i as f64;
        m.push((
            off,
            "vs_jump",
            vec![N(i as i64), N(0), X(-3.0), X(0.0), At(off), At(off + 1.0)],
        ));
        m.push((off + 1.0, end, vec![N(i as i64), X(0.0), X(0.0), N(i as i64 + 1)]));
    }
    m.push((4.0, "vs_jump", vec![N(3), N(1), X(-3.0), X(0.0), At(4.0), At(6.0)]));
    m.push((6.0, "vs_bite", vec![X(0.0), X(0.0), N(bit)]));
    if bit == 1 {
        m.push((6.5, "vs_shake", vec![N(1), X(0.0), X(0.0)]));
        m.push((7.0, "vs_shake", vec![N(2), X(0.0), X(0.0)]));
        m.push((7.5, "vb_fetch", vec![X(0.0), X(0.0), X(1.0), X(0.0), At(7.5), At(8.25)]));
        m.push((8.25, "vs_drop", vec![X(0.0), X(0.0)]));
        m.push((9.25, "vs_pat", vec![X(0.0), X(0.0)]));
        m.push((10.0, "vs_end", vec![]));
    } else {
        m.push((7.0, "vs_end", vec![]));
    }
    m.sort_by(|a, b| a.0.total_cmp(&b.0));
    m
}

/// The plate with these three heaves (0 thrown, 1 on the line, 2 off its feet, 3 void), slipped under the second, and
/// `passed` of them passed.
fn plate(heaves: [i64; 3], passed: i64) -> Move {
    let mut m: Move = vec![(0.0, "vp_start", vec![At(0.0), X(-2.9), X(2.9)])];
    for (i, how) in heaves.into_iter().enumerate() {
        let (a, up) = (1.5 + 2.0 * i as f64, 3.0 + 2.0 * i as f64);
        let bow = vec![
            N(i as i64),
            At(a),
            At(up - 1.0),
            At(up),
            X(0.8),
            X(-1.4),
            X(0.0),
            X(0.0),
        ];
        m.push((a, "vb_bow", bow));
        if i == 1 {
            m.push((up - 0.4, "vp_slip", vec![N(1)]));
        }
        let up_to = vec![N(i as i64), N(how), X(0.0), X(0.0), At(up), X(0.0), X(0.0)];
        m.push((up, "vp_heave", up_to));
    }
    m.push((10.0, "vp_verdict", vec![N(passed)]));
    m.push((12.0, "vp_end", vec![]));
    m
}

/// The dream, `struck` of its seven blows.
fn dream(struck: usize) -> Move {
    let mut m: Move = vec![
        (0.0, "vb_tune", vec![At(0.0), X(BEAT)]),
        (3.0, "vd_pop", vec![At(3.0), X(0.0), X(0.0)]),
        (9.0, "vd_light", vec![N(3)]),
        (10.0, "vd_light", vec![N(0)]),
    ];
    for (i, (at, bar)) in [(4.0, 4), (5.0, 1), (5.5, 1), (6.0, 2), (7.0, 1), (11.0, 3), (12.0, 0)]
        .into_iter()
        .enumerate()
        .take(struck)
    {
        m.push((at, "vd_blow", vec![N(i as i64), N(bar), X(0.0), X(0.0)]));
    }
    m.push((14.0, "vb_slam", vec![X(2.4), X(0.0), N(0)]));
    m.push((14.0, "vd_end", vec![]));
    m.sort_by(|a, b| a.0.total_cmp(&b.0));
    m
}

/// Stands for "the beat in seconds" in a move's data.
const BEAT: f64 = -77.0;

/// The loudest sample of `x` from `a` to `b` seconds.
fn top(x: &[[f64; 2]], a: f64, b: f64) -> f64 {
    let at = |t: f64| ((t.max(0.0) * SRF) as usize).min(x.len());
    x[at(a)..at(b).max(at(a))]
        .iter()
        .flatten()
        .fold(0.0f64, |m, v| m.max(v.abs()))
}

/// What the fighter on side `k` plays for `m`, begun `t0` seconds into the video, over a band of steady noise: its own
/// bus, the effects, the band. With `end` (a kind and a time in beats) the move is broken off there.
fn played(m: &Move, t0: f64, k: usize, end: Option<(&'static str, f64)>) -> [Vec<[f64; 2]>; 3] {
    let ep = &*EPISODE;
    let show = Show::new(&ep.rec, &ep.ff).unwrap();
    let beat = show.grid.beat;
    let mut rec = ep.rec.clone();
    let event = |at: f64, kind: &str, data: &[D]| {
        let mut fields = vec![Value::Int(k as i64)];
        fields.extend(data.iter().map(|d| match d {
            At(b) => Value::Float(t0 + b * beat),
            N(n) => Value::Int(*n),
            X(x) if *x == BEAT => Value::Float(beat),
            X(x) => Value::Float(*x),
        }));
        Event {
            t: t0 + at * beat,
            kind: kind.into(),
            fields,
        }
    };
    let cut = end.map_or(f64::MAX, |e| e.1);
    rec.events.extend(
        m.iter()
            .filter(|e| e.0 <= cut)
            .map(|(at, kind, data)| event(*at, kind, data)),
    );
    if let Some((kind, at)) = end {
        rec.events.push(event(
            at,
            kind,
            if kind == "vb_wake" {
                &[N(1), X(0.0), X(0.0)]
            } else {
                &[]
            },
        ));
    }
    rec.events.sort_by(|a, b| a.t.total_cmp(&b.t));
    let b = SoundBuild::new(&show, &rec, &ep.ff).unwrap();
    let part = VibraphoneSound::new(k);
    let mut mix = Mix::new(show.grid.dur + 4.0);
    let n = ((show.grid.dur + 4.0) * SRF) as usize;
    mix.place("band", &bf_sound::mix::Sig::Mono(vec![0.25; n]), 0.0, 1.0, 0.0);
    part.play(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
    part.give_way(&b.ctx, &mut mix).unwrap();
    let own = part.bus(&b.ctx);
    [own.as_str(), "fx", "band"].map(|name| mix.bus(name).map_or_else(Vec::new, |x| x.to_vec()))
}

fn moves() -> Vec<(&'static str, Move)> {
    let (boing, dud, shorn) = ("vs_boing", "vs_dud", "vs_shorn");
    vec![
        ("a flat swing", walked(3, 3, 0)),
        ("a golf swing", walked(5, 4, 1)),
        ("a nail", walked(3, 2, 2)),
        ("nobody there, a jab", missed(5, 1)),
        ("nobody there, a jab at nothing", missed(3, 0)),
        ("a sleeper that wakes", woken()),
        ("three boings and a bite", sheep([boing, boing, boing], 1)),
        ("three duds and no wolf", sheep([dud, dud, dud], 0)),
        ("shorn, and no wolf", sheep([shorn, boing, shorn], 0)),
        ("GOOD VIBES", plate([1, 2, 3], 3)),
        ("OK", plate([0, 1, 1], 2)),
        ("BAD VIBES", plate([0, 0, 2], 1)),
        ("NO VIBES", plate([0, 0, 0], 0)),
        ("a dream", dream(7)),
    ]
}

/// Every move, whole: numbers, heard, never over full scale by itself, and gone two and a half seconds after its end.
#[test]
fn every_end_of_a_move_is_played() {
    for (i, (what, m)) in moves().into_iter().enumerate() {
        let t0 = 12.0;
        let [own, fx, _] = played(&m, t0, i % 2, None);
        for (bus, x) in [("own", &own), ("fx", &fx)] {
            assert!(x.iter().flatten().all(|v| v.is_finite()), "{what}: {bus}");
            let peak = top(x, 0.0, f64::MAX);
            assert!((0.02..1.6).contains(&peak), "{what}: {bus} peaks at {peak}");
            assert_eq!(top(x, 0.0, t0 - 0.06), 0.0, "{what}: {bus} before it");
            let end = t0 + m.last().unwrap().0 * 0.46 + 2.9;
            assert!(top(x, end, f64::MAX) < 1e-4, "{what}: {bus} long after it");
        }
    }
}

/// A move broken off anywhere: nothing long goes on after it, and the band is back.
#[test]
fn a_move_broken_off_falls_silent() {
    let t0 = 12.0;
    let beat = EPISODE.ff.grid().beat;
    for (what, m, kind) in [
        ("a walk", walked(4, 4, 1), "vb_wake"),
        ("the sheep", sheep(["vs_boing"; 3], 1), "vs_end"),
        ("the plate", plate([1, 1, 1], 3), "vp_end"),
        ("the dream", dream(7), "vd_end"),
    ] {
        let last = m.last().unwrap().0;
        for j in 0..4 {
            let at = 0.35 + (last - 0.7) * f64::from(j) / 4.0;
            let [own, fx, band] = played(&m, t0, 0, Some((kind, at)));
            let end = t0 + at * beat;
            // (a stroke's own ring and a thud's tail are let be: a second)
            for (bus, x) in [("own", &own), ("fx", &fx)] {
                assert!(x.iter().flatten().all(|v| v.is_finite()), "{what} cut at {at}: {bus}");
                let left = top(x, end + 1.3, f64::MAX);
                assert!(left < 0.012, "{what} cut at {at}: {bus} still at {left}");
            }
            let back = top(&band, end + 0.4, end + 0.5);
            assert!(back > 0.1, "{what} cut at {at}: the band is at {back}");
        }
    }
}

/// The K.O. in the middle of a move, and a move whose times make no sense: no panic, no sound that is not a number.
#[test]
fn the_ko_in_the_middle_and_odd_times_are_no_trouble() {
    let ep = &*EPISODE;
    let show = Show::new(&ep.rec, &ep.ff).unwrap();
    for (i, (what, m)) in moves().into_iter().enumerate() {
        let before = [0.4, 1.3, 2.2, 4.1][i % 4];
        let [own, fx, _] = played(&m, show.t_ko - before, 1, None);
        assert!(own.iter().chain(&fx).flatten().all(|v| v.is_finite()), "{what}");
        // squeezed into nothing: every event at once, at the very start
        let flat: Move = m.iter().map(|(_, k, d)| (0.0, *k, d.clone())).collect();
        let [own, fx, _] = played(&flat, 0.0, 0, None);
        assert!(
            own.iter().chain(&fx).flatten().all(|v| v.is_finite()),
            "{what}, at once"
        );
    }
}
