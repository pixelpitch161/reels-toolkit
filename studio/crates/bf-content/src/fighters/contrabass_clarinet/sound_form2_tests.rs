//! The tug's part on made-up moves: every event it has, one of each move at the design's times; every one of them whole, missed and
//! broken off. And the same to listen to, with a band, as WAV files ([`listen`]).

use bf_core::event::{Event, Value};
use bf_core::fightfile::FightFile;
use bf_core::recording::Recording;
use bf_core::show::Show;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::synth;
use bf_sound::traits::Sound;

use super::*;
use crate::SoundBuild;

/// A move's data: `At` a time in beats from its start, `N` a whole number, `X` a place.
#[derive(Clone, Copy)]
enum D {
    At(f64),
    N(i64),
    X(f64),
}
use D::{At, N, X};

/// One move: its events, `(beats from its start, kind, data after who)`.
type Move = Vec<(f64, &'static str, Vec<D>)>;

const O: D = X(0.0);
/// A hit that ends in the ropes, as [`fight`] writes it.
const SLAM: &str = "hit";

/// One TUG LIFE: a bar.
fn shove(n: i64, hit: i64, steps: i64) -> Move {
    let mut m: Move = vec![
        (0.0, "kc_pose", vec![N(1), O, X(1.0), N(steps), N(0), O, O, O]),
        (0.0, "kc_toot", vec![N(n), At(0.0)]),
        (1.0, "kc_sail", vec![At(1.0), At(2.0), N(n), N(1)]),
    ];
    if n == 3 {
        m.push((2.0, "kc_loop", vec![At(2.0), At(3.0), X(0.4), X(-0.4)]));
        m.push((3.0, "kc_snap", vec![X(0.4), X(-0.4), X(1.0), O, N(hit)]));
    } else {
        m.push((2.0, "kc_bomp", vec![X(0.5), X(-0.5), X(1.0), O, N(hit)]));
        m.push((
            3.0,
            "kc_twang",
            vec![X(1.2), X(-1.0), X(1.0), O, N(hit), N(steps + hit)],
        ));
    }
    if hit == 1 {
        m.push((3.5, SLAM, vec![N(1), X(4.0)]));
        m.push((3.5, "kc_step", vec![N(steps + 1), At(3.75)]));
    }
    m
}

/// A shove that a hard hit spoils.
fn spun() -> Move {
    vec![
        (0.0, "kc_toot", vec![N(2), At(0.0)]),
        (1.0, "kc_sail", vec![At(1.0), At(2.0), N(2), N(-1)]),
        (1.6, "kc_spin", vec![At(1.6), At(2.6)]),
        (3.0, "kc_stop", vec![]),
    ]
}

fn buoy() -> Move {
    vec![
        (0.0, "kcm_start", vec![At(0.0), N(0), N(0)]),
        (2.0, "kcm_glide", vec![X(-3.0), X(-3.0), O, O, At(2.0), At(3.5), N(0)]),
        (3.5, "kcm_touch", vec![O, O, N(1), N(1)]),
        (3.5, "kcm_glide", vec![O, O, X(1.0), X(-1.0), At(3.5), At(4.5), N(1)]),
        (4.5, "kcm_touch", vec![X(1.0), X(-1.0), N(2), N(2)]),
        (5.5, "kcm_touch", vec![O, O, N(1), N(3)]),
        (7.0, "kcm_touch", vec![X(1.0), X(-1.0), N(2), N(4)]),
        (7.0, "kcm_boom", vec![X(1.0), X(-1.0), N(2), At(8.5)]),
        (9.0, "kcm_end", vec![]),
    ]
}

fn ahoy(slaps: bool) -> Move {
    let k = if slaps { 0.0 } else { 3.0 };
    let mut m: Move = vec![(0.0, "kcf_start", vec![At(0.0), N(i64::from(!slaps))])];
    if slaps {
        m.push((4.0, "kcf_slap", vec![X(-1.0), X(1.0), N(-1), N(1), At(4.0)]));
        m.push((5.0, "kcf_slap", vec![X(1.0), X(-1.0), N(1), N(0), At(5.0)]));
    }
    m.extend([
        (6.0 - k, "kcf_grab", vec![O, O, N(1)]),
        (7.0 - k, "kcf_slam", vec![X(-1.6), X(1.6), N(0)]),
        (8.0 - k, "kcf_slam", vec![X(1.6), X(-1.6), N(1)]),
        (
            10.0 - k,
            "kcf_fling",
            vec![X(-2.0), X(-2.0), X(2.6), X(-1.0), At(10.5 - k), At(11.25 - k)],
        ),
        (11.25 - k, SLAM, vec![N(1), X(9.0)]),
        (12.0 - k, "kcf_end", vec![N(1)]),
    ]);
    m
}

fn bigger() -> Move {
    vec![
        (0.0, "kcs_start", vec![At(0.0), O, X(0.5)]),
        (0.0, "kc_toot", vec![N(5), At(0.0)]),
        (8.0, "kcs_tink", vec![O, O]),
        (10.0, "kcs_push", vec![N(0), X(0.5), X(0.5)]),
        (11.0, "kcs_push", vec![N(1), X(1.2), X(1.2)]),
        (12.0, "kcs_push", vec![N(2), X(2.4), X(2.4)]),
        (14.0, "kcs_anchor", vec![X(2.4), X(2.4), N(1), N(1)]),
        (16.0, "kcs_end", vec![N(1)]),
    ]
}

/// One of each move, one after the other on the bar lines: `(what, bars, events)`.
fn all() -> Vec<(&'static str, f64, Move)> {
    vec![
        ("TUG LIFE, one toot", 1.0, shove(1, 1, 0)),
        ("TUG LIFE, two toots", 1.0, shove(2, 1, 1)),
        ("TUG LIFE, a miss", 1.0, shove(1, 0, 2)),
        ("TUG LIFE, three toots", 1.0, shove(3, 1, 2)),
        ("TUG LIFE, spun", 1.0, spun()),
        ("TUG LIFE, the last line", 1.0, shove(2, 1, 3)),
        ("OH BUOY", 3.0, buoy()),
        ("SHIP AHOY", 3.0, ahoy(true)),
        ("SHIP AHOY again", 3.0, ahoy(false)),
        ("BIGGER BOAT", 4.0, bigger()),
    ]
}

/// The example episode's fight as the tug's against `foe`: only what the enemy did to it, and a pose or two.
fn fight(theme: &str, foe: &str, bpm: f64) -> (Recording, FightFile) {
    let mut rec = Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec")).expect("it reads");
    let mut ff = crate::starter("CONTRABASS CLARINET", foe).expect("a pair");
    ff.music.theme = theme.into();
    ff.tempo_bpm = bpm;
    rec.names = ff.fighters.clone();
    rec.events.retain(|e| matches!(e.kind.as_str(), "rope" | "clash"));
    // (as if it had been fought at this tempo)
    let grid = ff.grid();
    for (rule, x) in [("bpm", grid.bpm), ("beat", grid.beat), ("t_fight", grid.t_fight)] {
        rec.rules.insert(rule.into(), Value::Float(x));
    }
    rec.f0 = (grid.t_fight * f64::from(rec.fps)).round() as usize;
    rec.rules.insert("rework".into(), Value::Int(2));
    rec.rules
        .insert("forms".into(), Value::List(vec![Value::Int(2), Value::Int(1)]));
    (rec, ff)
}

/// `m` from `t0` on in `rec`, up to beat `cut`, where `end` breaks it off.
fn put(rec: &mut Recording, m: &Move, t0: f64, beat: f64, end: Option<(&str, f64)>) {
    let cut = end.map_or(f64::MAX, |e| e.1);
    for (at, kind, data) in m.iter().filter(|e| e.0 <= cut) {
        let mut fields = vec![Value::Int(0)];
        fields.extend(data.iter().map(|d| match d {
            At(b) => Value::Float(t0 + b * beat),
            N(n) => Value::Int(*n),
            X(x) => Value::Float(*x),
        }));
        if *kind == SLAM {
            // (who, whom, damage, x, z, what it was)
            fields = vec![
                Value::Int(0),
                Value::Int(1),
                Value::Float(4.0),
                Value::Float(2.6),
                Value::Float(-1.0),
                Value::Str("rope_slam".into()),
                Value::Float(1.0),
            ];
        }
        rec.events.push(Event {
            t: t0 + at * beat,
            kind: (*kind).into(),
            fields,
        });
    }
    if let Some((kind, at)) = end {
        rec.events.push(Event {
            t: t0 + at * beat,
            kind: kind.into(),
            fields: vec![Value::Int(0), Value::Int(0)],
        });
    }
    rec.events.sort_by(|a, b| a.t.total_cmp(&b.t));
}

type Bus = Vec<[f64; 2]>;
const WRITTEN: &str = "composed";
const PLAIN: &str = "classic";

/// The loudest sample of `x` from `a` to `b` seconds.
fn top(x: &[[f64; 2]], a: f64, b: f64) -> f64 {
    let at = |t: f64| ((t.max(0.0) * SRF) as usize).min(x.len());
    x[at(a)..at(b).max(at(a))]
        .iter()
        .flatten()
        .fold(0.0f64, |m, v| m.max(v.abs()))
}

/// What the tug plays for `m` from `t0` on, over a band of steady noise: its own bus, the effects, the band. `how`: the
/// arrangement ([`WRITTEN`] is what a new fight has, [`PLAIN`] is quicker to make).
fn played(m: &Move, t0: f64, end: Option<(&str, f64)>, how: &str) -> [Bus; 3] {
    let (mut rec, mut ff) = fight("sea_shanty", "VIOLIN", 140.0);
    ff.music.arrangement = how.into();
    rec.events.clear();
    put(&mut rec, &vec![(0.0, "kc_pose", vec![N(1)])], 1.0, 1.0, None);
    let beat = ff.grid().beat;
    put(&mut rec, m, t0, beat, end);
    let show = Show::new(&rec, &ff).expect("a show");
    let b = SoundBuild::new(&show, &rec, &ff).expect("a build");
    let part = ContraSound::new(0);
    let mut mix = Mix::new(show.grid.dur + 4.0);
    let n = ((show.grid.dur + 4.0) * SRF) as usize;
    mix.place("band", &Sig::Mono(vec![0.25; n]), 0.0, 1.0, 0.0);
    part.play(&b.ctx, b.bed.as_ref(), &mut mix).expect("it plays");
    part.give_way(&b.ctx, &mut mix).expect("it makes room");
    let own = part.bus(&b.ctx);
    [own.as_str(), "fx", "band"].map(|name| mix.bus(name).map_or_else(Vec::new, <[_]>::to_vec))
}

/// The toots are the first notes of the line, and no line is longer than its bar.
#[test]
fn a_shove_is_a_line_of_the_verse() {
    for line in VERSE {
        assert!(line.windows(2).all(|w| w[0].0 + w[0].1 <= w[1].0 + 1e-9));
        assert!(line.last().is_some_and(|(b, long, _)| b + long <= 4.0));
    }
    let first: Vec<f64> = LINE.iter().map(|n| n.0).take_while(|b| *b < 1.0).collect();
    assert_eq!(first, toots(3));
    for n in 0..7 {
        assert_eq!(toots(n).len() as i64, if n > 3 { 5 } else { n.max(1) });
    }
}

/// Every move has notes and noises, nothing before it and nothing long after it.
#[test]
fn every_move_is_heard() {
    let t0 = 12.0;
    let beat = fight("sea_shanty", "VIOLIN", 140.0).1.grid().beat;
    for (what, bars, m) in all() {
        let [own, fx, _] = played(&m, t0, None, WRITTEN);
        for (bus, x) in [("own", &own), ("fx", &fx)] {
            assert!(x.iter().flatten().all(|v| v.is_finite()), "{what}: {bus}");
            let peak = top(x, 0.0, f64::MAX);
            assert!((0.05..1.9).contains(&peak), "{what}: {bus} peaks at {peak}");
            assert_eq!(top(x, 0.0, t0 - 0.2), 0.0, "{what}: {bus} before it");
            let late = top(x, t0 + 4.0 * bars * beat + 1.6, f64::MAX);
            assert!(late < 1e-3, "{what}: {bus} long after it: {late}");
        }
    }
}

/// The kraken blinks: nothing at all. The ship touches somebody: no band. And it is back afterwards.
#[test]
fn the_silences() {
    let t0 = 12.0;
    let beat = fight("sea_shanty", "VIOLIN", 140.0).1.grid().beat;
    let at = |b: f64| t0 + b * beat;
    let [own, fx, band] = played(&ahoy(true), t0, None, PLAIN);
    for x in [&own, &fx, &band] {
        assert!(top(x, at(SHUT) + 0.05, at(SHUT) + BLINK - 0.02) < 1e-9, "the blink");
    }
    assert!(top(&band, at(4.0), at(5.0)) > 0.17 && top(&band, at(9.0), at(9.4)) < 0.06);
    let [_, fx, band] = played(&bigger(), t0, None, PLAIN);
    assert!(top(&band, at(8.2), at(PULL)) < 1e-9 && top(&fx, at(8.0), at(8.2)) > 0.1);
    assert!(top(&band, at(10.0), at(11.0)) > 0.17 && top(&band, at(13.2), at(13.9)) < 0.02);
    let [_, _, band] = played(&buoy(), t0, None, PLAIN);
    assert!(top(&band, at(6.3), at(6.9)) < 0.06 && top(&band, at(8.5), at(9.0)) > 0.17);
}

/// A move broken off anywhere: nothing long goes on after it, and the band is back.
#[test]
fn a_move_broken_off_falls_silent() {
    let t0 = 12.0;
    let beat = fight("sea_shanty", "VIOLIN", 140.0).1.grid().beat;
    for (what, m, kind, long) in [
        ("TUG LIFE", shove(1, 1, 0), "kc_stop", 3.0),
        ("OH BUOY", buoy(), "kcm_end", 9.0),
        ("SHIP AHOY", ahoy(true), "kcf_end", 12.0),
        ("BIGGER BOAT", bigger(), "kcs_end", 16.0),
    ] {
        for j in 0..6 {
            let at = 0.4 + (long - 0.8) * f64::from(j) / 6.0;
            let [own, fx, band] = played(&m, t0, Some((kind, at)), PLAIN);
            let end = t0 + at * beat;
            for (bus, x) in [("own", &own), ("fx", &fx)] {
                let left = top(x, end + 1.5, f64::MAX);
                assert!(left < 0.03, "{what} cut at {at}: {bus} still at {left}");
            }
            let back = top(&band, end + 0.6, end + 0.7);
            assert!(back > 0.17, "{what} cut at {at}: the band is at {back}");
        }
    }
}

/// The K.O. in the middle, times that make no sense, events without their numbers: no panic, and no sound that is not a number.
#[test]
fn odd_events_are_no_trouble() {
    for (what, _, m) in all() {
        let flat: Move = m.iter().map(|(_, k, d)| (0.0, *k, d.clone())).collect();
        let bare: Move = m
            .iter()
            .map(|(b, k, d)| (*b, *k, if *k == SLAM { d.clone() } else { vec![] }))
            .collect();
        for (m, t0) in [(&flat, 0.0), (&bare, 20.0), (&m, 48.8)] {
            for x in played(m, t0, None, PLAIN) {
                assert!(x.iter().flatten().all(|v| v.is_finite()), "{what}");
            }
        }
    }
}

/// It wins and loses in its own way.
#[test]
fn the_end_is_the_ships() {
    for win in [0, 1] {
        let (mut rec, ff) = fight("sea_shanty", "VIOLIN", 140.0);
        put(&mut rec, &shove(1, 1, 0), 12.0, 0.43, None);
        rec.winner = Some(win);
        let show = Show::new(&rec, &ff).expect("a show");
        let b = SoundBuild::new(&show, &rec, &ff).expect("a build");
        let part = ContraSound::new(0);
        let mut mix = Mix::new(show.grid.dur + 4.0);
        if win == 0 {
            part.last_bar(&b.ctx, b.bed.as_ref(), &mut mix).expect("the horn");
        } else {
            part.fall_apart(&b.ctx, b.bed.as_ref(), &mut mix).expect("the rope");
        }
        let fx = mix.bus("fx").expect("it is heard").to_vec();
        assert!(top(&fx, 0.0, show.t_ko) < 1e-9);
        let peak = top(&fx, show.t_ko, f64::MAX);
        assert!((0.2..1.6).contains(&peak), "{peak}");
    }
}

// ------------------------------------------------------------------------------------------------------- to listen to

/// How loud `x` is from `a` to `b` seconds between 200 and 4000 Hz (what a telephone plays), in dB.
fn phone(x: &[[f64; 2]], a: f64, b: f64) -> f64 {
    let at = |t: f64| ((t.max(0.0) * SRF) as usize).min(x.len());
    // (a little before it, so that the filter has settled)
    let from = at(a - 0.05);
    let mono: Vec<f64> = x[from..at(b)].iter().map(|s| 0.5 * (s[0] + s[1])).collect();
    let y = synth::bp(&mono, 200.0, 4000.0, 2);
    let y = &y[(at(a) - from).min(y.len())..];
    10.0 * bf_core::dmath::log10(y.iter().map(|v| v * v).sum::<f64>() / y.len().max(1) as f64 + 1e-12)
}

/// A WAV of one of each move with a band, `tug.wav` and `tug_alone.wav` (only the tug), and how loud every moment of it is against
/// the band. Not a check: something to listen to.
///
/// `TUG_WAV=/some/folder [TUG_THEME=sea_shanty] [TUG_FOE=VIOLIN] [TUG_LOSES=1] cargo test --release -p bf-content --lib
/// contrabass_clarinet::sound::form2::tests::listen -- --ignored --nocapture`
#[test]
#[ignore = "writes WAV files to listen to"]
fn listen() {
    let of = |name: &str, or: &str| std::env::var(name).unwrap_or_else(|_| or.into());
    let dir = std::path::PathBuf::from(of("TUG_WAV", &std::env::temp_dir().to_string_lossy()));
    let theme = of("TUG_THEME", "sea_shanty");
    let (mut rec, ff) = fight(&theme, &of("TUG_FOE", "VIOLIN"), 140.0);
    rec.winner = Some(usize::from(std::env::var("TUG_LOSES").is_ok()));
    let grid = ff.grid();
    let mut moments: Vec<(String, f64)> = Vec::new();
    let mut bar = (grid.t_fight / grid.bar).ceil() + 1.0;
    for (what, bars, m) in all() {
        let t0 = bar * grid.bar;
        put(&mut rec, &m, t0, grid.beat, None);
        moments.extend(
            m.iter()
                .filter(|e| e.1 != "kc_pose")
                .map(|e| (format!("{what}: {} at {}", e.1, e.0), t0 + e.0 * grid.beat)),
        );
        bar += bars;
    }
    let show = Show::new(&rec, &ff).expect("a show");
    println!(
        "{theme}: moves until {:.1} s, K.O. at {:.1} s",
        bar * grid.bar,
        show.t_ko
    );
    let b = SoundBuild::new(&show, &rec, &ff).expect("a build");
    let mix = b.score().expect("a score");
    let part = ContraSound::new(0);
    let mut alone = Mix::new(show.grid.dur + 4.0);
    part.play(&b.ctx, b.bed.as_ref(), &mut alone).expect("it plays");
    let own = part.bus(&b.ctx);
    let track = b.master(&mix);
    // what the master does to a bus: its level there against its level here
    let rms = |x: &[[f64; 2]]| (x.iter().flatten().map(|v| v * v).sum::<f64>()).sqrt().max(1e-12);
    let mut tug: Bus = vec![[0.0; 2]; track.master.len()];
    for name in [own.as_str(), "fx"] {
        let (Some(raw), Some(stem), Some(x)) = (mix.bus(name), track.stems.get(name), alone.bus(name)) else {
            continue;
        };
        let g = rms(stem) / rms(raw);
        println!("{name}: {:.2} times in the master", g);
        for (o, v) in tug.iter_mut().zip(x) {
            o[0] += g * v[0];
            o[1] += g * v[1];
        }
    }
    let mut band: Bus = vec![[0.0; 2]; track.master.len()];
    for (_, stem) in track.stems.iter().filter(|(n, _)| **n != own && *n != "fx") {
        for (o, v) in band.iter_mut().zip(stem) {
            o[0] += v[0];
            o[1] += v[1];
        }
    }
    moments.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (what, t) in &moments {
        let (a, z) = (phone(&tug, *t, t + 0.15), phone(&band, *t, t + 0.15));
        println!("{t:6.2} s {what:<44} tug {a:6.1} dB, band {z:6.1} dB: {:+5.1}", a - z);
    }
    for (name, x) in [("tug.wav", &track.master), ("tug_alone.wav", &tug)] {
        bf_sound::write_wav16(&dir.join(name), x).expect("the file is written");
        println!("{}", dir.join(name).display());
    }
}
