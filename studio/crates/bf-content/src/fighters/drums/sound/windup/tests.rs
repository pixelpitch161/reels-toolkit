//! The wind-up drummer's part alone, over a band of steady noise, from fights by hand with the events of the design at the design's beats.

use bf_core::event::{Event, Value};
use bf_core::fightfile::{FightFile, REWORK};
use bf_core::recording::Recording;
use bf_core::show::Show;

use bf_sound::voice::engine2::play::Play;

use super::*;
use crate::SoundBuild;

/// The first beat of bar 6: what a test does begins there.
const START: f64 = 24.0;

/// One of its events, `b` beats after [`START`]. A number is given as it is; [`B`] is a time, in beats after [`START`] too.
struct Did(f64, &'static str, Vec<N>);

/// What is listened to, from which beat to which.
type Listen = (&'static str, f64, f64);

/// A field of an event.
#[derive(Clone, Copy)]
enum N {
    I(i64),
    F(f64),
    B(f64),
}
use N::{B, F, I};

/// The example episode's fight with DRUMS in the left corner, doing `did`; in its second form if `second`.
fn fight(second: bool, arrangement: &str, did: &[Did]) -> (Recording, FightFile) {
    let read = |rel: &str| std::fs::read_to_string(bf_testdata::repo_root().join(rel)).unwrap();
    let mut rec = Recording::read(&bf_testdata::reference("fights/flute_vs_trombone/ep392.bfrec")).unwrap();
    let of_it = FightFile::parse(&read("studio/fights/flute_vs_trombone.toml")).unwrap();
    let mut ff = crate::starter("DRUMS", "TROMBONE").unwrap();
    ff.tempo_bpm = of_it.tempo_bpm;
    ff.music.arrangement = arrangement.into();
    rec.names = ff.fighters.clone();
    let show = Show::new(&rec, &ff).unwrap();
    let (beat, t0) = (show.grid.beat, show.grid.t_fight);
    let at = |b: f64| t0 + (START + b) * beat;
    rec.events.retain(|e| e.who() != Some(0));
    let mut add = |t: f64, kind: &str, rest: &[N]| {
        let mut fields = vec![Value::Int(0)];
        fields.extend(rest.iter().map(|x| match *x {
            I(i) => Value::Int(i),
            F(x) => Value::Float(x),
            B(b) => Value::Float(at(b)),
        }));
        rec.events.push(Event {
            t,
            kind: kind.into(),
            fields,
        });
    };
    if second {
        add(t0 + 0.004, "dk_ready", &[]);
    }
    for d in did {
        // (the fight's steps come a hair after the music's beats)
        add(at(d.0) + 0.004, d.1, &d.2);
    }
    rec.events.sort_by(|a, b| a.t.total_cmp(&b.t));
    rec.rules.insert("rework".into(), Value::Int(REWORK));
    let form = if second { 2 } else { 1 };
    rec.rules
        .insert("forms".into(), Value::List(vec![Value::Int(form), Value::Int(1)]));
    (rec, ff)
}

/// What is heard of one fight: its own bus, the effects', the band's; and where a beat after [`START`] is.
struct Heard {
    own: Vec<[f64; 2]>,
    fx: Vec<[f64; 2]>,
    band: Vec<[f64; 2]>,
    start: f64,
    beat: f64,
}

impl Heard {
    fn new(did: &[Did], arrangement: &str) -> Heard {
        let (rec, ff) = fight(true, arrangement, did);
        let show = Show::new(&rec, &ff).unwrap();
        let b = SoundBuild::new(&show, &rec, &ff).unwrap();
        let part = DrumsSound::new(0);
        let mut mix = Mix::new(show.grid.dur + 4.0);
        let steady = Sig::Mono(vec![0.25; toy::samples(show.grid.dur)]);
        mix.place("band", &steady, 0.0, 1.0, 0.0);
        mix.place("fx", &Sig::Mono(vec![0.0; 10]), 0.0, 1.0, 0.0);
        part.play(&b.ctx, b.bed.as_ref(), &mut mix).unwrap();
        part.give_way(&b.ctx, &mut mix).unwrap();
        let own = part.bus(&b.ctx);
        let [mut own, fx, band] = [own.as_str(), "fx", "band"].map(|n| mix.bus(n).expect(n).to_vec());
        for v in own.iter_mut().flatten() {
            *v /= LEVEL[usize::from(!b.ctx.composed_on())];
        }
        Heard {
            own,
            fx,
            band,
            start: show.grid.t_fight + START * show.grid.beat,
            beat: show.grid.beat,
        }
    }

    /// The loudest of `bus` from beat `a` to beat `z`.
    fn top(&self, bus: &[[f64; 2]], a: f64, z: f64) -> f64 {
        let at = |b: f64| toy::samples(self.start + b * self.beat).min(bus.len());
        bus[at(a)..at(z)].iter().flatten().fold(0.0, |m, v| m.max(v.abs()))
    }

    fn mine(&self, a: f64, z: f64) -> f64 {
        self.top(&self.own, a, z).max(self.top(&self.fx, a, z))
    }

    fn all(&self, a: f64, z: f64) -> f64 {
        self.mine(a, z).max(self.top(&self.band, a, z))
    }

    /// How far what it plays from beat `a` to beat `z` is from what `other` does there.
    fn unlike(&self, other: &Heard, a: f64, z: f64) -> f64 {
        let at = |b: f64| toy::samples(self.start + b * self.beat);
        [(&self.own, &other.own), (&self.fx, &other.fx)]
            .into_iter()
            .flat_map(|(x, y)| x[at(a)..at(z)].iter().zip(&y[at(a)..at(z)]))
            .map(|(p, q)| (p[0] - q[0]).abs().max((p[1] - q[1]).abs()))
            .fold(0.0, f64::max)
    }
}

fn clap(b: f64, out: i64, gear: i64) -> Did {
    Did(
        b,
        "dk_clap",
        vec![I(1), F(0.5), F(0.2), F(0.0), I(out), I(gear), F(0.17)],
    )
}

/// HAT TRICK up to its last stroke, or to where it is broken off.
fn hat_trick(broken: Option<f64>) -> Vec<Did> {
    let mut out = vec![Did(0.0, "dkb_start", vec![F(-2.4), F(2.4), B(2.0), B(2.5), B(15.0)])];
    for i in 0..4 {
        let b = 4.0 + i as f64;
        out.push(Did(b, "dkb_hit", vec![I(i), F(0.4), F(0.1), I(i % 3), I((i + 1) % 2)]));
    }
    out.push(Did(8.0, "dkb_roll", vec![B(8.0), B(10.0)]));
    for i in 0..8 {
        out.push(Did(8.0 + 0.25 * i as f64, "dkb_tap", vec![I(i), F(0.4), F(0.1)]));
    }
    out.push(Did(12.0, "dkb_boom", vec![F(0.4), F(0.1), I(0), I(2)]));
    out.push(Did(14.0, "dkb_land", vec![F(0.4), F(0.1)]));
    out.push(Did(15.0, "dkb_end", vec![]));
    if let Some(b) = broken {
        out.retain(|d| d.0 < b);
        out.push(Did(b, "dk_break", vec![]));
    }
    out
}

/// ROUND OF APPLAUSE.
fn applause() -> Vec<Did> {
    let mut out = vec![Did(0.0, "dkc_start", vec![F(2.4), F(2.4), B(2.5)])];
    for (i, (b, right)) in [
        (4.0, 0),
        (6.0, 0),
        (9.0, 1),
        (11.0, 1),
        (12.0, 1),
        (12.5, 1),
        (13.0, 1),
        (13.5, 1),
        (14.0, 1),
    ]
    .into_iter()
    .enumerate()
    {
        out.push(Did(b, "dkc_crowd", vec![I(i as i64), I(right), B(b)]));
    }
    out.extend([
        Did(6.75, "dkc_eye", vec![B(7.2), B(8.8)]),
        Did(9.0, "dkc_rise", vec![B(11.0)]),
        Did(11.0, "dkc_plates", vec![B(12.5)]),
        Did(15.0, "dkc_lock", vec![F(1.0), F(1.0)]),
        Did(16.0, "dkc_crash", vec![F(1.0), F(1.0), I(1)]),
        Did(17.5, "dkc_open", vec![F(1.0), F(1.0)]),
        Did(18.0, "dkc_finger", vec![B(18.75)]),
        Did(18.75, "dkc_wake", vec![]),
        Did(19.25, "dkc_round", vec![F(1.0), F(1.0)]),
        Did(20.0, "dkc_end", vec![]),
    ]);
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// Whatever it does, there is something to hear of it that its plain groove does not have.
#[test]
fn every_move_sounds() {
    let groove = Heard::new(&[], "composed");
    let empty = |has: i64| {
        let mut out = vec![
            Did(0.0, "dka_start", vec![B(1.0), B(2.0), B(2.5)]),
            Did(2.5, "dka_in", vec![F(0.0), F(1.0), B(8.0), I(1 - has)]),
        ];
        for i in 0..5 {
            let b = 3.0 + i as f64;
            out.push(Did(b, "dka_step", vec![I(i), F(0.0), B(b + 0.62)]));
            out.push(Did(b + 0.5, "dka_clap", vec![I(i), F(0.0), F(1.0)]));
        }
        out.push(Did(4.3, "dka_bump", vec![F(1.0), F(1.0), F(0.0)]));
        out.push(Did(8.0, "dka_snap", vec![F(0.0), F(0.5), F(0.0), I(has), B(9.5)]));
        out.push(Did(8.5, "dka_pop", vec![F(0.0), F(0.5)]));
        out.push(Did(9.5, "dka_end", vec![]));
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    };
    // what it does; what is listened to, and from which beat to which
    let list: Vec<(Vec<Did>, Vec<Listen>)> = vec![
        (
            vec![Did(-1.0, "dk_gear", vec![I(3), B(0.0), F(9.0)])],
            vec![("the ratchet", -1.0, 0.0), ("a higher gear", 0.0, 4.0)],
        ),
        (
            vec![Did(0.1, "dk_key", vec![F(4.0), I(0)])],
            vec![("a blow winds it", 0.0, 0.4)],
        ),
        (
            vec![Did(3.5, "dk_arm", vec![I(1), B(4.0), F(0.0), F(0.0), F(0.0), I(0)])],
            vec![("the fill", 3.5, 4.0)],
        ),
        (vec![clap(0.0, 0, 2)], vec![("a miss", 0.0, 0.4)]),
        (
            vec![clap(0.0, 1, 2), Did(0.01, "dk_flat", vec![I(0), F(0.0), B(2.2)])],
            vec![("a coin", 0.0, 0.4), ("it spins", 1.0, 2.0)],
        ),
        (
            vec![
                clap(0.0, 2, 2),
                Did(0.75, "dk_stamp", vec![F(0.5), F(0.2), I(0)]),
                Did(1.25, "dk_stamp", vec![F(0.5), F(0.2), I(1)]),
            ],
            vec![("a pancake", 0.0, 0.4), ("ba", 0.75, 1.0), ("dum", 1.25, 1.5)],
        ),
        (vec![clap(0.0, 3, 2)], vec![("soap", 0.2, 0.8)]),
        (
            vec![
                clap(0.0, 4, 2),
                Did(0.6, "dk_tok", vec![F(0.5), F(0.2), I(0)]),
                Did(1.1, "dk_bat", vec![F(0.5), F(0.2), F(1.0)]),
            ],
            vec![
                ("up", 0.05, 0.4),
                ("tok", 0.6, 0.8),
                ("tok again", 0.85, 1.0),
                ("the bat", 1.1, 1.4),
            ],
        ),
        (vec![clap(0.0, 5, 2)], vec![("round again", 0.15, 0.4)]),
        (vec![clap(0.0, 6, 2)], vec![("clang", 0.0, 0.4)]),
        (
            vec![Did(0.0, "dk_shiver", vec![B(0.75)])],
            vec![("it shivers", 0.2, 0.7)],
        ),
        (
            vec![Did(0.0, "dk_topple", vec![F(0.0), B(3.0)]), Did(3.0, "dk_up", vec![])],
            vec![
                ("it falls over", 0.0, 1.0),
                ("claps at the sky", 1.5, 1.7),
                ("and again", 2.0, 2.2),
                ("up", 3.0, 3.4),
            ],
        ),
        (
            vec![
                Did(
                    0.0,
                    "dk_hoop",
                    vec![F(0.0), F(0.0), F(2.0), F(0.0), B(0.0), B(1.2), B(2.5)],
                ),
                Did(0.8, "dk_hooped", vec![F(1.0), F(0.0)]),
            ],
            vec![
                ("the hoop rolls", 0.3, 0.7),
                ("it hits", 0.8, 1.0),
                ("and comes back", 1.5, 2.2),
            ],
        ),
        (
            vec![Did(-0.5, "dk_slow", vec![B(0.0)])],
            vec![("a slow clap", 0.0, 0.3), ("two", 1.0, 1.3), ("three", 2.0, 2.3)],
        ),
        (
            empty(1),
            vec![
                ("off with the hat", 0.0, 0.3),
                ("tiny feet", 1.0, 2.0),
                ("plop", 2.5, 2.8),
                ("a step", 3.0, 3.2),
                ("a splash", 3.5, 3.7),
                ("bump", 4.3, 4.45),
                ("SNAP", 8.0, 8.3),
                ("the cork", 8.5, 8.8),
                ("back", 9.5, 9.7),
            ],
        ),
        (empty(0), vec![("they march past", 8.0, 8.3)]),
        (
            hat_trick(None),
            vec![
                ("it hops", 0.0, 0.3),
                ("the skin", 1.3, 1.9),
                ("click", 2.0, 2.3),
                ("clack", 3.0, 3.3),
                ("right", 4.0, 4.4),
                ("left", 5.0, 5.4),
                ("the roll", 8.0, 9.9),
                ("BOOM", 12.0, 13.0),
                ("it opens", 13.8, 14.5),
            ],
        ),
        (
            applause(),
            vec![
                ("it runs down", 0.0, 2.0),
                ("tok", LAST_TOKS[0], LAST_TOKS[0] + 0.2),
                ("tok, softer", LAST_TOKS[1], LAST_TOKS[1] + 0.2),
                ("on 1", 4.0, 4.2),
                ("an eye", 6.75, 7.3),
                ("its foot", FOOT_TAPS[0], FOOT_TAPS[0] + 0.2),
                ("on 2", 9.0, 9.2),
                ("somebody rises", 9.5, 10.5),
                ("two plates", 11.2, 12.0),
                ("they stop", 15.0, 15.2),
                ("CRASH", 16.0, 17.0),
                ("it wobbles", 17.6, 18.0),
                ("the finger", 18.7, 18.9),
                ("round", 19.25, 19.5),
            ],
        ),
    ];
    for (did, listen) in &list {
        let h = Heard::new(did, "composed");
        for &(what, a, z) in listen {
            let u = h.unlike(&groove, a, z);
            assert!(u > 0.08, "{what}: {u}");
            assert!(h.mine(a, z) > 0.08, "{what} is silent");
        }
        // nothing it does is louder than a bus can take before its gain
        assert!(h.mine(-24.0, 30.0) < 4.5, "{}", h.mine(-24.0, 30.0));
    }
}

/// Before the two great strokes nobody makes a sound, the band neither; the strokes are whole; and nobody waits for one that does not come.
#[test]
fn the_silences_are_silent() {
    for arrangement in ["classic", "composed"] {
        let h = Heard::new(&hat_trick(None), arrangement);
        assert_eq!(h.all(10.01, 11.98), 0.0, "{arrangement}: before the BOOM");
        assert!(h.mine(9.5, 9.95) > 0.2 && h.mine(12.0, 12.2) > 1.0, "{arrangement}");
        let h = Heard::new(&applause(), arrangement);
        assert_eq!(h.all(15.35, 15.98), 0.0, "{arrangement}: before the CRASH");
        assert!(h.mine(15.0, 15.1) > 0.3 && h.mine(16.0, 16.2) > 1.0, "{arrangement}");
        // it rings out
        assert!(h.mine(17.2, 17.4) > 0.1, "{arrangement}");
        // broken off: the groove is back within a beat, and so is the band
        let h = Heard::new(&hat_trick(Some(9.0)), arrangement);
        assert!(
            h.all(10.1, 11.0) > 0.15 && h.top(&h.band, 10.1, 11.0) > 0.17,
            "{arrangement}"
        );
    }
}

/// The music has died before the crowd's first clap, and the toy march is the band in a tin.
#[test]
fn the_band_makes_room() {
    let h = Heard::new(&applause(), "composed");
    let full = h.top(&h.band, -4.0, -2.0);
    assert!(h.top(&h.band, 3.0, 8.0) < 0.1 * full);
    assert!(h.top(&h.band, 13.0, 14.0) > 0.6 * full);
    let h = Heard::new(&[Did(-0.5, "dk_slow", vec![B(0.0)])], "composed");
    assert!(h.top(&h.band, 0.0, 2.4) < 0.2 * full);
    assert!((h.top(&h.band, 3.2, 4.0) - full).abs() < 1e-9);
}

/// A crash rings on a bar's first beat only, once in two bars, and not before a great stroke.
#[test]
fn crashes_are_rare() {
    let (rec, ff) = fight(true, "composed", &[]);
    let show = Show::new(&rec, &ff).unwrap();
    let b = SoundBuild::new(&show, &rec, &ff).unwrap();
    let part = DrumsSound::new(0);
    let mut toy = Toy::new(&part, &b.ctx);
    let (beat, t0) = (toy.beat, toy.t0);
    let at = |n: f64| t0 + n * beat;
    assert!(toy.may_ring(at(8.0), t0) && toy.may_ring(at(16.0), at(8.0)));
    assert!(!toy.may_ring(at(4.0), t0), "a bar after the last one");
    assert!(
        !toy.may_ring(at(10.0), t0) && !toy.may_ring(at(9.5), t0),
        "off the first beat"
    );
    toy.great.push(at(18.0));
    toy.busy.push((at(25.0), at(40.0)));
    assert!(!toy.may_ring(at(16.0), t0), "before a great stroke");
    assert!(!toy.may_ring(at(24.0), t0), "before a special");
}

/// Its first form never hears of any of this.
#[test]
fn the_first_form_is_left_alone() {
    let (rec, ff) = fight(false, "composed", &[Did(0.0, "pulse", vec![I(1)])]);
    let show = Show::new(&rec, &ff).unwrap();
    let b = SoundBuild::new(&show, &rec, &ff).unwrap();
    let part = DrumsSound::new(0);
    assert!(!part.wound_up(&b.ctx));
    let note = Play::plain(38.0, 0.2, 0.8);
    assert!(part.written_note(&b.ctx, &note, 0.4, 10.0).is_none());
    let mut mix = Mix::new(show.grid.dur + 4.0);
    mix.place("band", &Sig::Mono(vec![0.25; 48_000]), 10.0, 1.0, 0.0);
    let before = mix.bus("band").expect("the band").to_vec();
    part.give_way(&b.ctx, &mut mix).unwrap();
    assert_eq!(mix.bus_names(), ["band"]);
    assert_eq!(mix.bus("band").expect("the band"), before);
}

#[test]
fn a_ride_goes_from_point_to_point() {
    let r = Ride(vec![(1.0, 1.0), (2.0, 0.2), (3.0, 0.2), (3.5, 1.0)]);
    for (t, g) in [(0.5, 1.0), (1.5, 0.6), (2.5, 0.2), (3.25, 0.6), (4.0, 1.0)] {
        assert!((r.gain(t) - g).abs() < 1e-9, "{t}: {}", r.gain(t));
    }
    let r = r.cut(2.5, 0.1);
    assert!((r.gain(2.4) - 0.2).abs() < 1e-9 && (r.gain(2.55) - 0.6).abs() < 1e-9 && r.gain(2.61) == 1.0);
}
