//! The HARP's part in its second form (the harp seal) on made-up moves: every event the seal has (its attack with every catch, the
//! rally, a HIC!, a miss; each special whole, missed and broken off at any moment; the K.O. in the middle; a win and a loss): what
//! it plays is whole, every special has notes and noises, and nothing long goes on after a move.
//!
//! The moves are written here, on the example episode's grid (the events' contents: `bf_sim::brain::harp`); the part reads
//! nothing else of a fight.

mod common;

use bf_content::SoundBuild;
use bf_content::fighters::harp::sound::HarpSound;
use bf_core::event::{Event, Value};
use bf_core::show::Show;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::traits::Sound;

use common::EPISODE;

/// A move's data: `At` a time in beats from its start, `N` a whole number, `X` a place.
#[derive(Clone, Copy)]
enum D {
    At(f64),
    N(i64),
    X(f64),
}
use D::{At, N, X};

/// One move: its events, `(beats from its start, kind, data)`.
type Move = Vec<(f64, &'static str, Vec<D>)>;

const O: D = X(0.0);

/// One GLISSANDO with `fish` in its belly, caught `how`.
fn glissando(fish: i64, how: i64, hit: i64) -> Move {
    let mut m: Move = vec![
        (
            0.0,
            "hp_slide",
            vec![At(0.0), At(1.9), X(-1.5), X(1.0), X(0.5), X(-0.5)],
        ),
        (0.0, "hp_pose", vec![N(1), O, N(fish), N(0), O]),
        (1.0, "hp_toss", vec![At(1.0), At(3.0), N(0)]),
        (2.0, "hp_slap", vec![X(1.0), X(-1.0), X(1.0), O, N(hit), N(0), N(fish)]),
        (3.0, "hp_tink", vec![N(how), N(fish)]),
    ];
    if hit == 1 {
        m.insert(4, (2.0, "hp_fish", vec![At(2.0), At(3.5), N(fish + 1)]));
    }
    m
}

/// The two bars of a rally.
fn rally() -> Move {
    let mut m = glissando(5, 5, 1);
    m.insert(
        5,
        (
            2.0,
            "hp_fly",
            vec![X(1.0), X(-1.0), X(2.5), X(-2.0), At(2.0), At(3.0), N(0)],
        ),
    );
    m.extend([
        (3.0, "hp_toss", vec![At(3.0), At(5.0), N(1)]),
        (
            3.0,
            "hp_fly",
            vec![X(2.5), X(-2.0), X(1.0), X(-1.0), At(3.0), At(4.0), N(1)],
        ),
        (4.0, "hp_slap", vec![X(1.0), X(-1.0), X(1.0), O, N(1), N(1), N(6)]),
        (4.0, "hp_fish", vec![At(4.0), At(5.5), N(7)]),
        (5.0, "hp_tink", vec![N(4), N(7)]),
        (6.0, "hp_bow", vec![At(6.0), At(7.5)]),
    ]);
    m
}

/// A hard hit while its ball is in the air.
fn hic() -> Move {
    vec![
        (0.0, "hp_toss", vec![At(0.0), At(2.0), N(0)]),
        (0.7, "hp_hic", vec![At(2.2), N(2)]),
        (2.2, "hp_tink", vec![N(5), N(2)]),
    ]
}

/// HARP SEAL, with the enemy in it or not.
fn strings(has: bool) -> Move {
    let mut m: Move = vec![
        (0.0, "hpb_bend", vec![At(0.0), N(1)]),
        (2.0, "hpb_scoop", vec![X(-1.0), X(1.0), O, O, At(2.0), At(2.5)]),
    ];
    if !has {
        m.extend([
            (3.4, "hpb_catch", vec![N(0), O, O, O, O, At(3.4)]),
            (4.0, "hpb_twang", vec![N(2), O, O, X(1.4), X(-1.4), At(4.5)]),
            (5.0, "hpb_end", vec![]),
        ]);
        return m;
    }
    let (near, far) = ([X(2.5), X(-2.5)], [X(-2.5), X(2.5)]);
    m.push((2.5, "hpb_catch", vec![N(1), O, O, X(-0.6), X(0.6), At(3.5)]));
    m.push((4.0, "hpb_pluck", vec![N(0)]));
    m.push((4.5, "hpb_pluck", vec![N(1)]));
    m.push((5.0, "hpb_twang", vec![N(0), O, O, near[0], near[1], At(5.5)]));
    m.push((5.5, "hpb_post", vec![N(0), near[0], near[1]]));
    m.push((6.0, "hpb_twang", vec![N(1), O, O, near[0], near[1], At(6.5)]));
    m.push((6.0, "hp_fish", vec![At(6.0), At(7.0), N(3)]));
    m.push((6.5, "hpb_post", vec![N(1), near[0], near[1]]));
    m.push((6.5, "hpb_past", vec![near[0], near[1], far[0], far[1], At(7.5)]));
    m.push((7.5, "hpb_post", vec![N(2), far[0], far[1]]));
    m.push((8.0, "hpb_end", vec![]));
    m
}

/// SEALED, with the enemy in it or not.
fn sealed(has: bool) -> Move {
    let mut m: Move = vec![(0.0, "hpc_start", vec![At(0.0), X(-2.4), X(2.4)])];
    if has {
        m.extend([
            (5.0, "hpc_in", vec![N(1)]),
            (7.0, "hpc_splat", vec![O, O]),
            (9.0, "hp_fish", vec![At(9.0), At(9.5), N(4)]),
            (11.0, "hpc_burst", vec![O, O, X(0.7), X(-0.7), N(1)]),
            (12.0, "hpc_end", vec![N(1)]),
        ]);
    } else {
        m.extend([
            (6.5, "hpc_in", vec![N(0)]),
            (6.5, "hpc_burst", vec![O, O, X(0.7), X(-0.7), N(0)]),
            (7.0, "hpc_splat", vec![O, O]),
            (8.0, "hpc_end", vec![N(1)]),
        ]);
    }
    m
}

/// ORCA-STRA, paid with `fish`, under the enemy or not.
fn orca(fish: i64, has: i64) -> Move {
    let mut m: Move = vec![
        (0.0, "hpd_start", vec![At(0.0), X(-1.0), X(1.0), N(fish)]),
        (9.0, "hpd_hole", vec![X(1.0), X(-1.0), At(9.0), N(has)]),
        (10.0, "hpd_breach", vec![X(1.0), X(-1.0), N(has)]),
    ];
    let (tail, end) = if has == 1 { (14.0, 16.0) } else { (11.0, 13.0) };
    m.extend([
        (tail, "hpd_tail", vec![X(1.0), X(-1.0), X(2.6), X(-2.0), At(tail + 0.6)]),
        (end - 1.0, "hp_fish", vec![At(end - 1.0), At(end - 0.5), N(4)]),
        (end, "hpd_end", vec![N(1)]),
    ]);
    m
}

/// Every special, and what breaks it off.
fn specials() -> Vec<(&'static str, Move, &'static str)> {
    vec![
        ("HARP SEAL", strings(true), "hpb_end"),
        ("HARP SEAL at nothing", strings(false), "hpb_end"),
        ("SEALED", sealed(true), "hpc_end"),
        ("SEALED, and it burst out", sealed(false), "hpc_end"),
        ("ORCA-STRA", orca(8, 1), "hpd_end"),
        ("ORCA-STRA for one sardine", orca(0, 1), "hpd_end"),
        ("ORCA-STRA beside it", orca(3, 0), "hpd_end"),
    ]
}

/// The loudest sample of `x` from `a` to `b` seconds.
fn top(x: &[[f64; 2]], a: f64, b: f64) -> f64 {
    let at = |t: f64| ((t.max(0.0) * SRF) as usize).min(x.len());
    x[at(a)..at(b).max(at(a))]
        .iter()
        .flatten()
        .fold(0.0f64, |m, v| m.max(v.abs()))
}

/// What a harp of form `form` on side `k` plays for `m`, begun `t0` seconds into the video, over a band of steady noise: its own
/// bus, the effects, the band. With `end` (a kind and a time in beats) the move is broken off there.
fn played(m: &Move, t0: f64, k: usize, form: i64, end: Option<(&'static str, f64)>) -> [Vec<[f64; 2]>; 3] {
    let ep = &*EPISODE;
    let show = Show::new(&ep.rec, &ep.ff).unwrap();
    let beat = show.grid.beat;
    let mut rec = ep.rec.clone();
    rec.rules.insert("rework".into(), Value::Int(2));
    let forms = if k == 0 { [form, 1] } else { [1, form] };
    let forms = forms.map(Value::Int).to_vec();
    rec.rules.insert("forms".into(), Value::List(forms));
    let event = |at: f64, kind: &str, data: &[D]| {
        let mut fields = vec![Value::Int(k as i64)];
        fields.extend(data.iter().map(|d| match d {
            At(b) => Value::Float(t0 + b * beat),
            N(n) => Value::Int(*n),
            X(x) => Value::Float(*x),
        }));
        Event {
            t: t0 + at * beat,
            kind: kind.into(),
            fields,
        }
    };
    let cut = end.map_or(f64::MAX, |e| e.1);
    let done = m.iter().filter(|e| e.0 <= cut);
    rec.events.extend(done.map(|(at, kind, data)| event(*at, kind, data)));
    if let Some((kind, at)) = end {
        let data: &[D] = if kind == "hpb_end" || kind == "hp_stop" {
            &[]
        } else {
            &[N(0)]
        };
        rec.events.push(event(at, kind, data));
    }
    rec.events.sort_by(|a, b| a.t.total_cmp(&b.t));
    let b = SoundBuild::new(&show, &rec, &ep.ff).unwrap();
    assert_eq!(rec.form(k), form);
    let part = HarpSound::new(k);
    let mut mix = Mix::new(show.grid.dur + 4.0);
    let n = ((show.grid.dur + 4.0) * SRF) as usize;
    mix.place("band", &Sig::Mono(vec![0.25; n]), 0.0, 1.0, 0.0);
    part.play(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
    part.give_way(&b.ctx, &mut mix).unwrap();
    let own = part.bus(&b.ctx);
    [own.as_str(), "fx", "band"].map(|name| mix.bus(name).map_or_else(Vec::new, |x| x.to_vec()))
}

fn whole(what: &str, buses: &[&Vec<[f64; 2]>]) {
    for x in buses {
        assert!(x.iter().flatten().all(|v| v.is_finite()), "{what}");
    }
}

/// The attack: every catch, a miss, the rally, a HIC!.
#[test]
fn every_glissando_is_played() {
    let mut all: Vec<(String, Move)> = (0..6).map(|h| (format!("caught {h}"), glissando(h, h, 1))).collect();
    all.push(("a miss".into(), glissando(8, 5, 0)));
    all.push(("a rally".into(), rally()));
    all.push(("a hic".into(), hic()));
    for (i, (what, m)) in all.into_iter().enumerate() {
        let t0 = 12.0;
        let [own, fx, _] = played(&m, t0, i % 2, 2, None);
        whole(&what, &[&own, &fx]);
        for (bus, x) in [("own", &own), ("fx", &fx)] {
            let peak = top(x, 0.0, f64::MAX);
            println!("{what:<14} {bus:<4} {peak:.3}");
            assert!((0.05..1.3).contains(&peak), "{what}: {bus} peaks at {peak}");
            assert_eq!(top(x, 0.0, t0 - 0.2), 0.0, "{what}: {bus} before it");
        }
    }
}

/// Every special: notes and noises, not before it and not long after it, and nothing out of all proportion.
#[test]
fn every_special_is_heard() {
    let beat = EPISODE.ff.grid().beat;
    for (i, (what, m, _)) in specials().into_iter().enumerate() {
        let t0 = 12.0;
        let [own, fx, _] = played(&m, t0, i % 2, 2, None);
        whole(what, &[&own, &fx]);
        for (bus, x) in [("own", &own), ("fx", &fx)] {
            let each: Vec<String> = (0..17)
                .map(|b| f64::from(b) * beat + t0)
                .map(|t| format!("{:.2}", top(x, t, t + beat)))
                .collect();
            println!("{what:<26} {bus:<4} {}", each.join(" "));
            let peak = top(x, 0.0, f64::MAX);
            assert!((0.05..1.6).contains(&peak), "{what}: {bus} peaks at {peak}");
            assert_eq!(top(x, 0.0, t0 - 0.2), 0.0, "{what}: {bus} before it");
            let end = t0 + m.last().unwrap().0 * beat + 2.9;
            assert!(top(x, end, f64::MAX) < 1e-3, "{what}: {bus} long after it");
        }
    }
}

/// The band is away while the letter is, and when the fin has stopped; it is back with the burst and the breach.
#[test]
fn the_band_makes_room() {
    let beat = EPISODE.ff.grid().beat;
    let t0 = 12.0;
    let band = |m: Move, b: f64| {
        let [_, _, band] = played(&m, t0, 0, 2, None);
        top(&band, t0 + b * beat, t0 + b * beat + 0.02)
    };
    let full = band(vec![], 1.0);
    for (what, m, quiet, back) in [
        ("SEALED", sealed(true), 10.0, 11.05),
        ("ORCA-STRA", orca(5, 1), 4.5, 10.05),
        ("ORCA-STRA after the gulp", orca(5, 1), 7.9, 10.05),
    ] {
        assert!(band(m.clone(), quiet) < 0.1 * full, "{what}");
        assert!(band(m, back) > 0.95 * full, "{what}: the band is not back");
    }
}

/// A move broken off anywhere: nothing long goes on after it, and the band is back.
#[test]
fn a_move_broken_off_falls_silent() {
    let beat = EPISODE.ff.grid().beat;
    let t0 = 12.0;
    let mut all = specials();
    all.push(("a rally", rally(), "hp_stop"));
    for (what, m, kind) in all {
        let last = m.last().unwrap().0;
        for j in 0..7 {
            let at = 0.35 + (last - 0.7) * f64::from(j) / 7.0;
            let [own, fx, band] = played(&m, t0, 0, 2, Some((kind, at)));
            whole(what, &[&own, &fx]);
            let end = t0 + at * beat;
            for (bus, x) in [("own", &own), ("fx", &fx)] {
                let left = top(x, end + 1.4, f64::MAX);
                assert!(left < 0.02, "{what} cut at {at}: {bus} still at {left}");
            }
            assert!(
                top(&band, end + 0.1, end + 0.2) > 0.17,
                "{what} cut at {at}: the band is not back"
            );
        }
    }
}

/// The K.O. in the middle of a move, and moves whose times make no sense: no panic, no sound that is not a number.
#[test]
fn the_ko_in_the_middle_and_odd_times_are_no_trouble() {
    let ep = &*EPISODE;
    let show = Show::new(&ep.rec, &ep.ff).unwrap();
    let mut all = specials();
    all.push(("a rally", rally(), "hp_stop"));
    all.push(("a hic", hic(), "hp_stop"));
    for (i, (what, m, _)) in all.into_iter().enumerate() {
        let before = [0.4, 1.3, 2.2, 4.1][i % 4];
        let [own, fx, _] = played(&m, show.t_ko - before, 1, 2, None);
        whole(what, &[&own, &fx]);
        // squeezed into nothing: every event at once, at the very start
        let flat: Move = m.iter().map(|(_, k, d)| (0.0, *k, d.clone())).collect();
        let [own, fx, _] = played(&flat, 0.0, 0, 2, None);
        whole(what, &[&own, &fx]);
    }
}

/// How it loses and how it wins; and the first form hears nothing of the seal.
#[test]
fn it_wins_and_loses_in_its_own_way_and_only_the_second_form_does() {
    let ep = &*EPISODE;
    let show = Show::new(&ep.rec, &ep.ff).unwrap();
    let end = |form: i64, won: bool| {
        let mut rec = ep.rec.clone();
        rec.rules.insert("rework".into(), Value::Int(2));
        rec.rules
            .insert("forms".into(), Value::List(vec![Value::Int(form), Value::Int(1)]));
        let b = SoundBuild::new(&show, &rec, &ep.ff).unwrap();
        let part = HarpSound::new(0);
        let mut mix = Mix::new(show.grid.dur + 4.0);
        let own = if won {
            part.stinger(&b.ctx, b.bed.as_ref(), &mut mix, show.t_ko + 1.3).unwrap();
            "solo".to_string()
        } else {
            part.fall_apart(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
            part.bus(&b.ctx)
        };
        [own.as_str(), "fx"].map(|n| mix.bus(n).map_or_else(Vec::new, |x| x.to_vec()))
    };
    for won in [true, false] {
        let ([a, afx], [b, bfx]) = (end(2, won), end(1, won));
        whole("the end", &[&a, &afx]);
        let peaks = (top(&a, 0.0, f64::MAX), top(&afx, 0.0, f64::MAX));
        println!("won {won}: {peaks:?}");
        assert!(peaks.0 > 0.05 && peaks.0 < 1.3 && peaks.1 > 0.02 && peaks.1 < 1.3);
        assert!(a != b && bfx.is_empty());
    }
    // (the episode's own fighter there throws a wave now and then: the first form hears that, with or without the seal)
    let without = played(&vec![], 12.0, 0, 1, None);
    for (what, m, _) in specials() {
        assert!(played(&m, 12.0, 0, 1, None) == without, "{what} in the first form");
    }
}
