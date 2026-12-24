//! The OPHICLEIDE's part in its second form (the most famous snake in the world) on made-up moves: every event the snake has (its
//! attack with every ending, playing dead, the empty skin; each special whole, gone wrong, and broken off at any moment; the
//! K.O. in the middle; a win and a loss): what it plays is whole, on the horn's own notes and in the fight's key; where the
//! design says "nothing" there is nothing; and nothing long goes on after a move.
//!
//! The moves are written here, on the example episode's grid (the events' contents: `bf_sim::brain::ophi`, and section 8 of
//! `docs/studio/2026-12-23-ophicleide-rework-design.md`); the part reads nothing else of a fight.

mod common;

use bf_content::SoundBuild;
use bf_content::fighters::ophicleide::ending::{self, lost, won};
use bf_content::fighters::ophicleide::sound::OphicleideSound;
use bf_core::event::{Event, Value};
use bf_core::show::Show;
use bf_sound::SRF;
use bf_sound::mix::{Mix, Sig};
use bf_sound::synth;
use bf_sound::traits::Sound;

use common::EPISODE;

/// A move's data: `At` a time in beats from its start, `N` a whole number, `X` a place, `S` a text.
#[derive(Clone, Copy)]
enum D {
    At(f64),
    N(i64),
    X(f64),
    S(&'static str),
}
use D::{At, N, S, X};

/// One move: its events, `(beats from its start, kind, data)`.
type Move = Vec<(f64, &'static str, Vec<D>)>;

const O: D = X(0.0);
const ROUTE: &str = "00010203041413121110203040413121222324344443333242";
/// The beat each square is full on (`bf_sim::brain::ophi::board::FILLS`).
const FILLS: [f64; 24] = [
    0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 4.25, 4.5, 5.0, 5.25, 5.5, 6.0, 6.25, 6.5, 6.75, 7.0, 7.25, 7.5, 7.75, 8.0,
    8.5, 9.0,
];

/// How a WHIPLASH ends.
#[derive(Clone, Copy, PartialEq)]
enum Ends {
    Crack,
    Top,
    Double,
    Miss,
    MissAgain,
    Short,
}

/// One bar of WHIPLASH: `special` about it, `keys` long.
fn whiplash(special: i64, keys: i64, ends: Ends) -> Move {
    let ending = match ends {
        Ends::Top => 1,
        Ends::Short => 2,
        _ => 0,
    };
    let hit = i64::from(matches!(ends, Ends::Crack | Ends::Top | Ends::Double));
    let mut m: Move = vec![
        (
            0.0,
            "op_bar",
            vec![
                At(0.0),
                X(0.0),
                X(-1.5),
                X(1.5),
                X(0.5),
                X(1.0),
                N(1),
                N(special),
                X(2.4),
                X(-1.0),
            ],
        ),
        (1.25, "op_lock", vec![At(2.0), X(1.0), X(-1.0), N(ending)]),
        (
            2.0,
            "op_bite",
            vec![
                X(1.0),
                X(-1.0),
                N(hit),
                N(ending),
                N(keys),
                if hit == 1 { At(3.0) } else { O },
            ],
        ),
    ];
    let crack = |at: f64, how: i64, slam: D| {
        let data = vec![X(1.0), X(-1.0), X(0.7), X(-0.7), slam, N(how), N(keys + 1)];
        (at, "op_crack", data)
    };
    match ends {
        Ends::Crack => m.push(crack(3.0, 0, At(3.5))),
        Ends::Top => {
            m.push(crack(3.0, 2, O));
            m.push((3.6, "op_spin", vec![N(1), X(2.4), X(-1.0)]));
            m.push((4.4, "op_spin", vec![N(2), X(1.0), X(-2.4)]));
        }
        Ends::Double => {
            m.push(crack(3.0, 3, O));
            m.push(crack(4.0, 4, At(4.5)));
        }
        Ends::Miss | Ends::MissAgain => {
            m.push((2.0, "op_miss", vec![X(2.8), X(0.5), N(1), At(3.5)]));
            m.push((3.5, "op_back", vec![X(1.0), X(-1.0), N(i64::from(ends == Ends::Miss))]));
        }
        Ends::Short => {}
    }
    m
}

/// It plays dead.
fn dead() -> Move {
    vec![(0.0, "op_dead", vec![At(0.0), At(1.5), At(2.0)])]
}

/// FORBIDDEN FRUIT: the first (1, bitten; 3, thrown) or a later one (2).
fn fruit(how: i64) -> Move {
    let first = how != 2;
    let (crime, point, lock, bolt, end) = if first {
        (3.0, 6.0, 7.0, 8.0, 10.0)
    } else {
        (1.5, 3.5, 4.0, 5.0, 6.0)
    };
    let at = if how == 3 { 3.5 } else { crime };
    vec![
        (
            0.0,
            "opa_start",
            vec![
                At(0.0),
                N(if first { 1 } else { 2 }),
                O,
                X(-1.0),
                X(1.5),
                X(-0.5),
                X(-1.0),
                O,
                N(1),
            ],
        ),
        (crime, "opa_crime", vec![N(how), X(1.5), X(-0.5), At(at)]),
        (point, "opa_point", vec![At(point), At(lock), At(bolt)]),
        (
            bolt,
            "opa_bolt",
            vec![X(1.5), X(-0.5), X(0.7), X(-0.7), N(1), At(bolt + 0.5)],
        ),
        (end, "opa_end", vec![N(1)]),
    ]
}

/// SNAKE: it bites the enemy (1), its own ball (0), or nobody (2).
fn game(who: i64) -> Move {
    let mut m: Move = vec![(0.0, "opb_start", vec![At(0.0), N(-1), N(-1), S(ROUTE), N(1)])];
    m.extend(
        FILLS
            .iter()
            .enumerate()
            .map(|(i, b)| (*b, "opb_step", vec![N(i as i64 + 1)])),
    );
    m.push((5.1, "opb_shove", vec![X(1.0), X(1.0)]));
    m.push((9.5, "opb_look", vec![At(9.5), X(1.5), X(-1.5), N(i64::from(who < 2))]));
    if who < 2 {
        m.push((12.0, "opb_bite", vec![N(who), X(1.5), X(-1.5)]));
    }
    if who == 1 {
        m.push((13.0, "opb_pop", vec![X(1.5), X(-1.5), X(-0.7), X(0.7), At(13.8)]));
    }
    m.push((14.0, "opb_end", vec![N(1)]));
    m.sort_by(|a, b| a.0.total_cmp(&b.0));
    m
}

/// BAD HAIR DAY, with the enemy in it or not.
fn hair(has: bool) -> Move {
    let hit = i64::from(has);
    let mut m: Move = vec![(0.0, "opc_start", vec![At(0.0), X(-1.0), X(1.0)])];
    if has {
        m.push((7.5, "opc_stone", vec![N(1), X(1.0), X(-1.0)]));
        m.push((8.0, "opc_stone", vec![N(2), X(1.0), X(-1.0)]));
    }
    for (j, b) in [8.0, 8.5, 9.0, 9.5, 10.0].into_iter().enumerate() {
        m.push((b, "opc_hair", vec![N(j as i64 + 1), X(1.0), X(-1.0), N(hit)]));
    }
    m.extend([
        (11.0, "opc_ours", vec![X(1.0), X(-1.0), N(hit)]),
        (11.5, "opc_glance", vec![X(1.0), X(-1.0)]),
        (13.0, "opc_hop", vec![X(-1.0), X(1.0), At(13.5)]),
        (14.0, "opc_end", vec![N(1)]),
    ]);
    m
}

/// Every special, what ends it, and how many beats its sound may last from its first.
fn specials() -> Vec<(&'static str, Move, &'static str)> {
    vec![
        ("FRUIT, bitten", fruit(1), "opa_end"),
        ("FRUIT, thrown", fruit(3), "opa_end"),
        ("FRUIT, a later one", fruit(2), "opa_end"),
        ("SNAKE", game(1), "opb_end"),
        ("SNAKE, its own ball", game(0), "opb_end"),
        ("SNAKE, nobody", game(2), "opb_end"),
        ("BAD HAIR DAY", hair(true), "opc_end"),
        ("BAD HAIR DAY, nobody", hair(false), "opc_end"),
    ]
}

/// Every bar of the attack.
fn attacks() -> Vec<(String, Move)> {
    let mut all: Vec<(String, Move)> = (0..=6)
        .map(|s| (format!("special {s}"), whiplash(s, 4 + s, Ends::Crack)))
        .collect();
    for (what, ends) in [
        ("top", Ends::Top),
        ("double", Ends::Double),
        ("miss", Ends::Miss),
        ("missed twice", Ends::MissAgain),
        ("too far", Ends::Short),
    ] {
        all.push((what.into(), whiplash(0, 11, ends)));
    }
    all
}

/// The loudest sample of `x` from `a` to `b` seconds.
fn top(x: &[[f64; 2]], a: f64, b: f64) -> f64 {
    let at = |t: f64| ((t.max(0.0) * SRF) as usize).min(x.len());
    x[at(a)..at(b).max(at(a))]
        .iter()
        .flatten()
        .fold(0.0f64, |m, v| m.max(v.abs()))
}

/// What an ophicleide of form `form` on side `k` plays for `m`, begun `t0` seconds into the video, over a band of steady noise:
/// its own bus, the effects, the band. With `end` (a kind and a time in beats) the move is broken off there. (The horn's bass line
/// between the moves is taken away: what is left is the move's.)
fn played(m: &Move, t0: f64, k: usize, form: i64, end: Option<(&'static str, f64)>) -> [Vec<[f64; 2]>; 3] {
    let ep = &*EPISODE;
    let show = Show::new(&ep.rec, &ep.ff).unwrap();
    let beat = show.grid.beat;
    let mut rec = ep.rec.clone();
    rec.rules.insert("rework".into(), Value::Int(2));
    let forms = if k == 0 { [form, 1] } else { [1, form] };
    rec.rules
        .insert("forms".into(), Value::List(forms.map(Value::Int).to_vec()));
    let event = |at: f64, kind: &str, data: &[D]| {
        let mut fields = vec![Value::Int(k as i64)];
        fields.extend(data.iter().map(|d| match d {
            At(b) => Value::Float(t0 + b * beat),
            N(n) => Value::Int(*n),
            X(x) => Value::Float(*x),
            S(s) => Value::Str((*s).into()),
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
        let data: &[D] = if kind == "op_stop" { &[] } else { &[N(0)] };
        rec.events.push(event(at, kind, data));
    }
    rec.events.sort_by(|a, b| a.t.total_cmp(&b.t));
    let b = SoundBuild::new(&show, &rec, &ep.ff).unwrap();
    assert_eq!(rec.form(k), form);
    let part = OphicleideSound::new(k);
    let mut mix = Mix::new(show.grid.dur + 4.0);
    let n = ((show.grid.dur + 4.0) * SRF) as usize;
    mix.place("band", &Sig::Mono(vec![0.25; n]), 0.0, 1.0, 0.0);
    part.play(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
    mix.settle();
    part.give_way(&b.ctx, &mut mix).unwrap();
    let own = part.bus(&b.ctx);
    [own.as_str(), "fx", "band"].map(|name| mix.bus(name).map_or_else(Vec::new, |x| x.to_vec()))
}

/// `a` without `b`.
fn less(a: &[[f64; 2]], b: &[[f64; 2]]) -> Vec<[f64; 2]> {
    a.iter()
        .enumerate()
        .map(|(i, x)| {
            let y = b.get(i).copied().unwrap_or([0.0; 2]);
            [x[0] - y[0], x[1] - y[1]]
        })
        .collect()
}

/// The pitch of `x` at `t` over `secs`, MIDI: the lag its samples repeat after, between the horn's lowest note and `top`.
fn pitch(x: &[[f64; 2]], t: f64, secs: f64, top: f64) -> f64 {
    let i0 = (t * SRF) as usize;
    let n = (secs * SRF) as usize;
    let y: Vec<f64> = x[i0..i0 + 2 * n].iter().map(|f| f[0] + f[1]).collect();
    let lag = |m: f64| (SRF / synth::mtof(m)) as usize;
    let likeness = |l: usize| -> f64 {
        let (mut a, mut b, mut c) = (0.0, 1e-12, 1e-12);
        for i in 0..n {
            a += y[i] * y[i + l];
            b += y[i] * y[i];
            c += y[i + l] * y[i + l];
        }
        a / (b * c).sqrt()
    };
    let all: Vec<(usize, f64)> = (lag(top)..=lag(33.0)).map(|l| (l, likeness(l))).collect();
    let most = all.iter().fold(f64::MIN, |m, a| m.max(a.1));
    // (the shortest of the lags that are nearly as good: not the octave under it)
    let first = all.iter().position(|a| a.1 > 0.93 * most).unwrap();
    let peak = all[first..]
        .iter()
        .take((all[first].0 / 8).max(6))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap();
    69.0 + 12.0 * bf_core::dmath::log2(SRF / peak.0 as f64 / 440.0)
}

/// The fight's key, in the horn's lowest octave, and whether it is a minor one.
fn key() -> (f64, bool) {
    let ep = &*EPISODE;
    let show = Show::new(&ep.rec, &ep.ff).unwrap();
    let b = SoundBuild::new(&show, &ep.rec, &ep.ff).unwrap();
    let h = &b.ctx.harmony;
    (
        f64::from(35 + (h.key_pc - 35).rem_euclid(12)),
        h.scale.contains(&3) && !h.scale.contains(&4),
    )
}

fn whole(what: &str, buses: &[&Vec<[f64; 2]>]) {
    for x in buses {
        assert!(x.iter().flatten().all(|v| v.is_finite()), "{what}");
    }
}

/// The attack: everything that can be special about a bar, and every way it can end.
#[test]
fn every_bar_of_whiplash_is_played() {
    let t0 = 12.0;
    let mut all = attacks();
    all.push(("plays dead".into(), dead()));
    all.push((
        "the empty skin".into(),
        vec![(0.0, "op_skin", vec![X(1.0), X(-1.0), X(-1.0), X(1.0)])],
    ));
    let quiet = [played(&vec![], t0, 0, 2, None), played(&vec![], t0, 1, 2, None)];
    for (i, (what, m)) in all.into_iter().enumerate() {
        let [own, fx, _] = played(&m, t0, i % 2, 2, None);
        whole(&what, &[&own, &fx]);
        let peak = top(&fx, 0.0, f64::MAX);
        println!("{what:<16} own {:.3} fx {peak:.3}", top(&own, t0, t0 + 2.2));
        assert!((0.05..1.3).contains(&peak), "{what}: the effects peak at {peak}");
        assert_eq!(top(&fx, 0.0, t0 - 0.2), 0.0, "{what}: an effect before it");
        if what != "the empty skin" {
            assert!(own != quiet[i % 2][0], "{what}: not a note");
        }
        assert!(top(&own, 0.0, f64::MAX) < 1.3, "{what}: too loud");
    }
}

/// Every special: notes and noises, not before it and not long after it, and nothing out of all proportion.
#[test]
fn every_special_is_heard() {
    let beat = EPISODE.ff.grid().beat;
    let t0 = 12.0;
    let quiet = [played(&vec![], t0, 0, 2, None), played(&vec![], t0, 1, 2, None)];
    for (i, (what, m, _)) in specials().into_iter().enumerate() {
        let k = i % 2;
        let [own, fx, _] = played(&m, t0, k, 2, None);
        whole(what, &[&own, &fx]);
        for (bus, x, before) in [("own", &own, &quiet[k][0]), ("fx", &fx, &quiet[k][1])] {
            let each: Vec<String> = (0..17)
                .map(|b| f64::from(b) * beat + t0)
                .map(|t| format!("{:.2}", top(x, t, t + beat)))
                .collect();
            println!("{what:<20} {bus:<4} {}", each.join(" "));
            let end = t0 + m.last().unwrap().0 * beat;
            let peak = top(x, t0, end + 2.0);
            assert!((0.05..1.6).contains(&peak), "{what}: {bus} peaks at {peak}");
            let rest = less(x, before);
            assert!(top(&rest, 0.0, t0 - 0.2) < 1e-9, "{what}: {bus} before it");
            assert!(
                top(&rest, end + 2.6 * beat, f64::MAX) < 1e-3,
                "{what}: {bus} long after it"
            );
        }
    }
}

/// "Nothing" means nothing: the beats of the design's tables, on every bus; and the band is back with the blow.
#[test]
fn nothing_means_nothing() {
    let beat = EPISODE.ff.grid().beat;
    let t0 = 12.0;
    let full = top(&played(&vec![], t0, 0, 2, None)[2], t0, t0 + 0.1);
    let silent = whiplash(6, 6, Ends::Crack);
    let cases: [(&str, Move, f64, f64, f64); 11] = [
        ("the rattle stops dead", silent, 1.5, 2.0, 3.1),
        ("plays dead: the eye", dead(), 1.5, 2.0, 2.1),
        ("FRUIT: one leaf", fruit(1), 4.0, 5.0, 9.8),
        ("FRUIT: before the bolt", fruit(1), 7.5, 8.0, 9.8),
        ("a later FRUIT: it remembers", fruit(2), 2.0, 2.5, 6.8),
        ("a later FRUIT: before the bolt", fruit(2), 4.5, 5.0, 6.8),
        ("SNAKE: after the look", game(1), 11.5, 12.0, 13.1),
        ("SNAKE: after the look, wrong", game(0), 11.5, 12.0, 13.1),
        ("HAIR: it is gone", hair(true), 2.0, 2.5, 13.1),
        ("HAIR: they look at ours", hair(true), 10.5, 11.0, 13.1),
        ("HAIR: her mouth is open", hair(true), 12.5, 13.0, 13.1),
    ];
    for (what, m, a, z, back) in cases {
        let [own, fx, band] = played(&m, t0, 0, 2, None);
        // (it takes the twentieth of a second to go)
        let (a, z) = (t0 + a * beat + 0.055, t0 + z * beat - 0.005);
        let left = [&own, &fx, &band].map(|x| top(x, a, z));
        println!("{what:<30} own {:.4} fx {:.4} band {:.4}", left[0], left[1], left[2]);
        assert!(left[0] < 1e-6 && left[2] < 1e-6, "{what}: {left:?}");
        assert!(left[1] < 0.03, "{what}: {left:?}");
        let on = t0 + back * beat;
        assert!(top(&band, on, on + 0.05) > 0.95 * full, "{what}: the band is not back");
    }
}

/// From the bite to the crack the band is out, and the crack brings it back; a move broken off gives it back at once.
#[test]
fn the_band_is_out_from_the_bite_to_the_crack() {
    let beat = EPISODE.ff.grid().beat;
    let t0 = 12.0;
    let [_, _, band] = played(&whiplash(0, 8, Ends::Crack), t0, 0, 2, None);
    let at = |b: f64| top(&band, t0 + b * beat, t0 + b * beat + 0.01);
    let full = at(1.0);
    assert!(at(2.2) < 0.02 * full && at(2.9) < 0.02 * full);
    assert!(at(1.95) > 0.99 * full && at(3.08) > 0.99 * full);
}

/// The notes are the ones they should be, in the fight's own key: the tune of the game, the wrong note of a snake that bites
/// itself, the phrase of BAD HAIR DAY, the glide that comes with the cloud, the long run of eleven keys.
#[test]
fn it_plays_the_notes_it_should() {
    let beat = EPISODE.ff.grid().beat;
    let (t0, (home, minor)) = (12.0 * beat * 2.0, key());
    println!("home {home}, minor {minor}");
    let hear = |own: &[[f64; 2]], what: &str, b: f64, want: f64| {
        let got = pitch(own, t0 + b * beat, 0.045, 74.0) - home;
        println!("{what:<26} beat {b:<5} wanted {want:>4} heard {got:.2}");
        assert!((got - want).abs() < 0.6, "{what}, beat {b}: {got}, not {want}");
    };
    let [own, _, _] = played(&game(1), t0, 0, 2, None);
    for (b, want) in [
        (0.5, 2.0),
        (1.0, 3.0),
        (2.0, 7.0),
        (3.0, 7.0),
        (8.0, 10.0),
        (8.5, 7.0),
        (9.0, 3.0),
        (10.0, 7.0),
    ] {
        hear(&own, "SNAKE", b + 0.1, want);
    }
    let [own, _, _] = played(&game(0), t0, 0, 2, None);
    hear(&own, "SNAKE, the wrong note", 12.5, 1.0);
    let [own, _, _] = played(&hair(true), t0, 0, 2, None);
    for (b, want) in [
        (3.0, 15.0),
        (4.0, 14.0),
        (5.0, 15.0),
        (6.0, 12.0),
        (6.5, 15.0),
        (7.0, 14.0),
        (8.0, 12.0),
    ] {
        hear(&own, "BAD HAIR DAY", b + 0.18, want);
    }
    let [own, _, _] = played(&fruit(1), t0, 0, 2, None);
    for (b, want) in [(0.4, 0.0), (1.05, 7.0), (6.1, 10.0), (6.6, 7.0), (8.5, 0.0)] {
        hear(&own, "FORBIDDEN FRUIT", b, want);
    }
}

/// A move broken off anywhere: nothing long goes on after it, and the band is back.
#[test]
fn a_move_broken_off_falls_silent() {
    let beat = EPISODE.ff.grid().beat;
    let t0 = 12.0;
    let mut all = specials();
    all.push(("a bar", whiplash(0, 9, Ends::Crack), "op_stop"));
    all.push(("a top", whiplash(0, 9, Ends::Top), "op_stop"));
    let quiet = played(&vec![], t0, 0, 2, None);
    for (what, m, kind) in all {
        let last = m.last().unwrap().0;
        for j in 0..5 {
            let at = 0.35 + (last - 0.7) * f64::from(j) / 5.0;
            let [own, fx, band] = played(&m, t0, 0, 2, Some((kind, at)));
            whole(what, &[&own, &fx]);
            let end = t0 + at * beat;
            let left = top(&less(&fx, &quiet[1]), end + 0.12, f64::MAX);
            assert!(left < 0.02, "{what} cut at {at}: a noise still at {left}");
            // (all that its horn plays then is its bass line, or a rest where a note of that began in the move; until the
            // last such note has rung out in the line it is measured against, the two are only about as loud)
            let late = |secs: f64, most: f64| {
                let from = ((end + secs) * SRF) as usize;
                let line = own.iter().zip(&quiet[0]).skip(from);
                let left = line.fold(0.0f64, |m, (x, y)| m.max(x[0].abs().min((x[0] - y[0]).abs())));
                assert!(left < most, "{what} cut at {at}: a note still at {left} after {secs} s");
            };
            late(0.12, 0.08);
            late(0.65, 0.002);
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
    let all = specials()
        .into_iter()
        .map(|(w, m, _)| (w.to_string(), m))
        .chain(attacks());
    for (i, (what, m)) in all.enumerate() {
        let before = [0.4, 1.3, 2.2, 4.1][i % 4];
        let [own, fx, _] = played(&m, show.t_ko - before, 1, 2, None);
        whole(&what, &[&own, &fx]);
        assert!(
            top(&own, show.t_ko + 0.5, f64::MAX) < 1e-3,
            "{what}: a note after the K.O."
        );
        // squeezed into nothing: every event at once, at the very start
        let flat: Move = m.iter().map(|(_, k, d)| (0.0, *k, d.clone())).collect();
        let [own, fx, _] = played(&flat, 0.0, 0, 2, None);
        whole(&what, &[&own, &fx]);
    }
}

/// How it loses and how it wins, at the beats the picture has them; and the first form hears nothing of the snake.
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
        let part = OphicleideSound::new(0);
        let mut mix = Mix::new(show.grid.dur + 4.0);
        let n = ((show.grid.dur + 4.0) * SRF) as usize;
        mix.place("band", &Sig::Mono(vec![0.25; n]), 0.0, 1.0, 0.0);
        let own = if won {
            part.stinger(&b.ctx, b.bed.as_ref(), &mut mix, show.t_ko + 1.3).unwrap();
            part.solo(&b.ctx, b.bed.as_ref(), &mut mix, show.t_solo).unwrap();
            mix.settle();
            "solo".to_string()
        } else {
            part.fall_apart(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
            mix.settle();
            part.reassemble(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
            part.bus(&b.ctx)
        };
        [own.as_str(), "fx", "band"].map(|n| mix.bus(n).map_or_else(Vec::new, |x| x.to_vec()))
    };
    for won in [true, false] {
        let ([a, afx, _], [b, _, _]) = (end(2, won), end(1, won));
        whole("the end", &[&a, &afx]);
        let peaks = (top(&a, 0.0, f64::MAX), top(&afx, 0.0, f64::MAX));
        println!("won {won}: {peaks:?}");
        assert!(peaks.0 > 0.05 && peaks.0 < 1.3 && peaks.1 > 0.05 && peaks.1 < 1.3);
        assert!(a != b);
    }
    let home = key().0;
    let hear = |own: &[[f64; 2]], what: &str, t: f64, want: f64| {
        let got = pitch(own, t + 0.05, 0.045, 74.0) - home;
        println!("{what:<16} at {t:.2} s: wanted {want}, heard {got:.2}");
        assert!((got - want).abs() < 0.6, "{what} at {t}: {got}, not {want}");
    };
    // the loss: the three notes, nobody, one key and its clack, and the note
    let ([own, fx, _], c) = (end(2, false), ending::loss(&show));
    for (j, want) in [15.0, 14.0, 15.0].into_iter().enumerate() {
        hear(&own, "lost", c.at(lost::FLOPS + lost::NOTE * j as f64) + 0.03, want);
    }
    let still = (c.at(lost::EYE + 0.5), c.at(lost::LAST) - 0.01);
    assert!(
        top(&own, still.0, still.1) < 1e-3,
        "somebody plays while everybody waits"
    );
    assert!(top(&fx, c.at(lost::LIFTS), c.at(lost::LIFTS) + 0.1) > 0.05);
    assert!(
        top(&own, c.at(lost::LAST) + 0.1, c.at(lost::DARK)) > 0.02,
        "the last note"
    );
    // the win: down it goes, two silences, a hiccup
    let ([own, fx, band], c) = (end(2, true), ending::win(&show));
    hear(&own, "won, the cup", c.at(won::CUP), 12.0);
    for (i, want) in [(1, 2.0), (2, 4.0), (4, 7.0), (7, 9.0), (10, 0.0)] {
        hear(&own, "won, a key", c.at(won::key(i)), want);
    }
    for (a, z) in [(won::NOTHING, won::GULPS), (won::NOTHING_AGAIN, won::HICCUP)] {
        let left = [&own, &band].map(|x| top(x, c.at(a) + 0.06, c.at(z) - 0.01));
        assert!(left[0] < 1e-3 && left[1] < 1e-6, "nothing from {a} to {z}: {left:?}");
    }
    assert!(top(&fx, c.at(won::HICCUP), c.at(won::HICCUP) + 0.1) > 0.2);
    // the first form hears nothing of any of it
    let without = played(&vec![], 12.0, 0, 1, None);
    for (what, m) in specials()
        .into_iter()
        .map(|(w, m, _)| (w.to_string(), m))
        .chain(attacks())
    {
        assert!(played(&m, 12.0, 0, 1, None) == without, "{what} in the first form");
    }
}
