use bf_core::grid::Grid;
use bf_core::harmony::{chords_for, scale};

use super::*;

const LOOP: [&str; 8] = ["Dm", "Dm", "Gm", "Gm", "Bb7", "A7", "Dm", "A7"];
/// The highest note its horn is asked for, and how far a sway or a fall may take it down.
const HIGH: f64 = 84.0;
const LOWEST: f64 = 54.0;

/// A fight in D minor at 140.
fn harmony() -> (Harmony, Grid) {
    let g = Grid::new(140.0);
    let s = |x: &[&str]| x.iter().map(|c| (*c).to_string()).collect::<Vec<_>>();
    let chords = chords_for(&s(&["Dm", "A7"]), &s(&LOOP), &s(&["Bb7", "A7"]), g.n_bars);
    let h = Harmony::new(&g, "D", scale("harmonic minor").unwrap(), chords, Some(s(&LOOP)), 2).unwrap();
    (h, g)
}

fn event(t: f64, kind: &str, rest: &[f64]) -> Event {
    let mut fields = vec![Value::Int(0)];
    // (whole numbers are read as either)
    fields.extend(rest.iter().map(|x| {
        if x.fract() == 0.0 {
            Value::Int(*x as i64)
        } else {
            Value::Float(*x)
        }
    }));
    Event {
        t,
        kind: kind.to_string(),
        fields,
    }
}

fn plan_to<R>(t_ko: f64, events: &[Event], read: impl Fn(&Plan) -> R) -> R {
    let (harmony, g) = harmony();
    let plan = Plan::new(&harmony, g.beat, t_ko, -0.15)
        .all(&events.iter().collect::<Vec<_>>())
        .unwrap();
    read(&plan)
}

/// All that is heard of `events`.
fn heard(events: &[Event]) -> (Vec<Cue>, Vec<Dip>) {
    plan_to(1e6, events, |p| (p.cues.clone(), p.dips.clone()))
}

/// The horn's notes called `what`: when each starts, and what it plays.
fn notes(cues: &[Cue], what: &str) -> Vec<(f64, Play)> {
    cues.iter()
        .filter(|c| c.what == what)
        .filter_map(|c| match &c.make {
            Make::Horn(p) => Some((c.t, (**p).clone())),
            _ => None,
        })
        .collect()
}

fn keys(cues: &[Cue], what: &str) -> Vec<i32> {
    notes(cues, what).iter().map(|(_, p)| p.midi as i32).collect()
}

/// When `c` is silent again, at the latest (a horn's note is let go of; a thing rings for as long as it is).
fn silent(c: &Cue) -> f64 {
    let own = match &c.make {
        Make::Horn(p) | Make::Foe(p) => p.dur,
        Make::Thing(x) => x.len() as f64 / SRF,
    };
    (c.t + own).min(c.stop)
}

/// One RED CARPET from `t` on whose blows land as `hits` says.
fn carpet(t: f64, beat: f64, hits: [bool; 3]) -> Vec<Event> {
    let at = |b: f64| t + b * beat;
    let mut out = vec![
        event(t, "tp_start", &[0.0, t, at(3.0), at(3.5), at(4.0), 1.0]),
        event(t, "tp_drop", &[1.0, 0.5, 0.5, 1.0, 0.0, at(1.0), 0.0]),
        event(at(1.0), "tp_kick", &[1.0, 0.5, 0.5, 1.0, 0.0]),
        event(at(1.8), "tp_bowl", &[1.0, 0.5, 0.5, 1.0, 0.0, 0.0]),
        event(at(2.2), "tp_laid", &[1.0, 0.5, 0.5, 1.0, 0.0, at(20.0)]),
    ];
    for (j, hit) in hits.into_iter().enumerate() {
        let b = 3.0 + 0.5 * j as f64;
        let hit = f64::from(u8::from(hit));
        out.push(event(at(b), "tp_ta", &[j as f64, 1.0, 1.0, 1.0, 0.0, hit, 0.0]));
    }
    out
}

/// KNIGHTY KNIGHT from `t` on.
fn knight(t: f64, beat: f64) -> Vec<Event> {
    let at = |b: f64| t + b * beat;
    vec![
        event(t, "tpa_start", &[t, at(6.0), 2.0]),
        event(at(2.0), "tpa_ting", &[0.0, 1.0, 1.0, -1.0, 1.0]),
        event(at(3.0), "tpa_ting", &[1.0, 1.0, 1.0, 1.0, 1.0]),
        event(at(3.35), "tpa_heave", &[at(3.35), at(5.0)]),
        event(at(6.0), "tpa_bonk", &[1.0, 1.0, 1.0]),
        event(at(7.0), "tpa_up", &[1.0, 1.0]),
        event(at(7.7), "tpa_end", &[]),
    ]
}

/// GUARD OF HONOR from `t` on.
fn guard(t: f64, beat: f64) -> Vec<Event> {
    let at = |b: f64| t + b * beat;
    vec![
        event(t, "tpb_start", &[t, 1.0, -2.0, 2.0, 0.0, 0.0]),
        event(at(1.0), "tpb_kick", &[at(1.0), at(2.0), 1.0]),
        event(at(1.2), "tpb_bowl", &[1.0, 1.0]),
        event(at(2.0), "tpb_down", &[1.0, 1.0]),
        event(at(4.5), "tpb_pair", &[0.0, 1.0, 1.0, 1.0]),
        event(at(5.0), "tpb_pair", &[1.0, 1.0, 1.0, 1.0]),
        event(at(5.5), "tpb_pair", &[2.0, 0.0, 1.0, 1.0]),
        event(at(7.0), "tpb_taaa", &[1.0, 1.0, 1.0]),
        event(at(7.75), "tpb_slam", &[1.0, 1.0]),
        event(at(8.5), "tpb_late", &[]),
        event(at(9.0), "tpb_end", &[]),
    ]
}

/// IF THE CROWN FITS from `t` on: over the enemy at once, or only two beats later, on its edge.
fn crown(t: f64, beat: f64, caged: bool) -> Vec<Event> {
    let at = |b: f64| t + b * beat;
    let mut out = vec![
        event(t, "tpc_start", &[t, 1.0, 0.0, 0.0]),
        event(at(4.0), "tpc_crush", &[1.0, 1.0]),
        event(at(4.0), "tpc_flung", &[1.0, 1.0, 0.0, 0.0, at(4.0), at(5.0)]),
        event(at(8.0), "tpc_clang", &[1.0, 1.0, f64::from(u8::from(caged))]),
    ];
    let late = if caged { 0.0 } else { 1.0 };
    if !caged {
        out.push(event(at(10.0), "tpc_in", &[1.0, 1.0]));
    }
    for (j, b) in [10.0, 11.0, 13.0].into_iter().enumerate() {
        out.push(event(
            at(b + late),
            "tpc_knock",
            &[j as f64, 1.0, 1.0, 1.0, at(b + 1.0)],
        ));
    }
    out.push(event(at(13.0 + late), "tpc_fits", &[1.0, 1.0]));
    out.push(event(at(14.0 + late), "tpc_end", &[]));
    out
}

/// All of it, one after the other, from `t` on.
fn all_of_it(t: f64, beat: f64) -> Vec<Event> {
    let mut out = carpet(t, beat, [true; 3]);
    out.extend(knight(t + 8.0 * beat, beat));
    out.extend(guard(t + 16.0 * beat, beat));
    out.extend(crown(t + 26.0 * beat, beat, true));
    out.extend(crown(t + 42.0 * beat, beat, false));
    out
}

#[test]
fn the_tune_goes_on_only_when_the_taaa_lands() {
    let (_, g) = harmony();
    let phrase = 8.0 * g.beat;
    let t = 16.0 * g.beat;
    let mut events = Vec::new();
    // (a small glove that misses changes nothing; the big one does)
    for (i, hits) in [[true; 3], [true, true, false], [false, true, true], [true; 3]]
        .into_iter()
        .enumerate()
    {
        events.extend(carpet(t + i as f64 * phrase, g.beat, hits));
    }
    let (cues, _) = heard(&events);
    assert_eq!(notes(&cues, "ta").len(), 8);
    assert_eq!(notes(&cues, "taaa").len(), 3);
    assert_eq!(notes(&cues, "pfff").len(), 1);
    let bites = |end: usize| {
        let end = t + end as f64 * phrase - 0.1;
        let so_far: Vec<Event> = events.iter().filter(|e| e.t < end).cloned().collect();
        plan_to(end, &so_far, |p| p.bites)
    };
    assert_eq!([1, 2, 3, 4].map(bites), [1, 1, 2, 3]);
    // while it bows it plays what it played last (before the first time, one note: the pick-up)
    assert_eq!(notes(&cues, "call").len(), 1 + 3 * 3);
}

/// On one chord a bite has the shape of the tune, whatever chord that is; and its last note is always a tone of its chord.
#[test]
fn a_bite_keeps_its_shape_and_lands_on_the_chord() {
    let (h, _) = harmony();
    for ch in LOOP {
        for b in tune::BITES.iter().chain([&tune::LAST]) {
            let [a, c, z] = tune::fitted(&h, b, [ch; 2], ch).unwrap();
            assert!(
                h.chord_pcs(ch).unwrap().contains(&z.rem_euclid(12)),
                "{:?} on {ch}",
                b.names
            );
            // the names say where it goes: sol, is under do, and do under re, mi, fa, sol'
            let step = |n: &str| match n.to_lowercase().as_str() {
                "sol," => 0,
                "do" => 3,
                "re" => 4,
                "mi" => 5,
                "fa" => 6,
                _ => 7,
            };
            let [x, y, w] = b.names.map(step);
            for (from, to, a, b) in [(x, y, a, c), (y, w, c, z)] {
                let way = i32::signum(to - from);
                assert!((b - a) * way > 0 || way == 0 && a == b, "{a} to {b} on {ch}");
            }
        }
    }
}

#[test]
fn the_tune_is_the_tune() {
    let names: Vec<String> = tune::BITES
        .iter()
        .flat_map(|b| b.names)
        .map(str::to_lowercase)
        .collect();
    let all = "sol, do do re mi do sol' mi fa sol' fa mi re mi fa re sol, do do re mi do sol' mi fa sol' fa";
    assert_eq!(names.join(" "), all);
    assert_eq!(tune::LAST.names, ["mi", "re", "DO"]);
}

#[test]
fn every_note_is_one_its_horn_can_play() {
    let (_, g) = harmony();
    for i in 0..48 {
        let t = (16.0 + f64::from(i)) * g.beat;
        let mut events = all_of_it(t, g.beat);
        let at = |b: f64| t + (60.0 + b) * g.beat;
        events.extend([
            event(at(0.0), "tp_start", &[1.0, at(0.0), at(2.0), at(2.5), at(3.0), 7.0]),
            event(at(0.0), "tp_grip", &[1.0, 1.0, 1.0, at(1.0)]),
            event(
                at(1.0),
                "tp_yank",
                &[1.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0, at(1.0), at(2.0), f64::from(i % 2)],
            ),
            event(at(2.0), "tp_ta", &[0.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0]),
            event(at(2.5), "tp_ta", &[1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0]),
            event(at(2.6), "tp_hold", &[1.0, 1.0]),
            event(at(4.0), "tp_wrap", &[1.0, 1.0, 1.0, at(6.0)]),
            event(at(5.0), "tp_whap", &[1.0, 1.0, 1.0]),
            event(at(5.5), "tp_whap", &[2.0, 1.0, 1.0]),
            event(at(6.0), "tp_open", &[1.0, 1.0, 1.0, 0.0]),
            event(at(6.0), "tp_honour", &[1.0, 1.0]),
            event(at(8.0), "tp_log", &[1.0, at(8.0), at(9.0)]),
        ]);
        let (cues, _) = heard(&events);
        assert_eq!(notes(&cues, "holds").len(), 4, "three guards' and the fermata");
        for c in &cues {
            let Make::Horn(p) = &c.make else { continue };
            assert!(p.dur >= LEAST - 1e-9, "{} of {}", c.what, p.dur);
            let down = match c.warp {
                Warp::Sway(far, _) | Warp::Sags(far, ..) => far,
                _ => 0.0,
            };
            assert!(p.midi <= HIGH && p.midi - down >= LOWEST, "{}: {}", c.what, p.midi);
        }
    }
}

/// Wherever the K.O. cuts in, nothing begins after it, and whatever goes on and on stops with it.
#[test]
fn nothing_comes_after_the_ko() {
    let (_, g) = harmony();
    let t = 16.0 * g.beat;
    let events = all_of_it(t, g.beat);
    for i in 0..290 {
        let ko = t + 0.2 * f64::from(i) * g.beat;
        let before: Vec<Event> = events.iter().filter(|e| e.t <= ko + 0.01).cloned().collect();
        plan_to(ko, &before, |p| {
            for c in &p.cues {
                assert!(c.t <= ko + 0.01, "{} at {}, K.O. at {ko}", c.what, c.t);
                let beds = [
                    "rumble",
                    "creak",
                    "drag",
                    "groan",
                    "great roll",
                    "looms",
                    "dark",
                    "wheel",
                    "sways",
                    "comes",
                ];
                assert!(!beds.contains(&c.what) || silent(c) <= ko + 0.01, "{} goes on", c.what);
            }
            assert!(p.dips.iter().all(|d| d.z <= ko), "the band is gone after the K.O.");
        });
    }
}

/// A special that is broken off does not go on without its herald.
#[test]
fn what_is_broken_off_stops() {
    let (_, g) = harmony();
    let t = 16.0 * g.beat;
    let specials = [knight(t, g.beat), guard(t, g.beat), crown(t, g.beat, true)];
    for (all, end) in specials.iter().zip(["tpa_end", "tpb_end", "tpc_end"]) {
        for i in 1..30 {
            let off = t + 0.31 * f64::from(i) * g.beat;
            let mut events: Vec<Event> = all.iter().filter(|e| e.t < off).cloned().collect();
            events.push(event(off, end, &[]));
            let (cues, dips) = heard(&events);
            for c in &cues {
                assert!(c.t <= off + 0.01, "{} at {} after {off}", c.what, c.t);
                assert!(c.stop.is_infinite() || c.stop <= off + 0.05, "{} goes on", c.what);
            }
            assert!(dips.iter().all(|d| d.z <= off));
        }
    }
}

#[test]
fn its_silences_are_only_broken_by_what_is_alone_in_them() {
    let (_, g) = harmony();
    let t = 16.0 * g.beat;
    let events = all_of_it(t, g.beat);
    let (cues, dips) = heard(&events);
    let hushes: Vec<&Dip> = dips.iter().filter(|d| d.hush).collect();
    // the sword; before the haul, before the TAAA, the last guard; and twice the shadow and the rest before DO
    assert_eq!(hushes.len(), 1 + 3 + 2 * 2);
    for d in hushes {
        for c in cues.iter().filter(|c| !c.alone) {
            let out = c.t < d.a && silent(c) <= d.a + 2.0 * CHOP || c.t >= d.z - COMES || silent(c) <= d.a;
            assert!(out, "{} from {} to {} in {d:?}", c.what, c.t, silent(c));
        }
    }
    // before the BONK, the TAAA and DO there is nothing at all
    for (b, long) in [(8.0 + 6.0, 0.9), (16.0 + 7.0, 0.9), (26.0 + 13.0, 0.9)] {
        let blow = t + b * g.beat;
        let (a, z) = (blow - long * g.beat, blow - 0.02);
        assert!(!cues.iter().any(|c| c.t > a && c.t < z), "something before {b}");
        assert!(dips.iter().any(|d| d.hush && d.a <= a && (d.z - blow).abs() < 1e-6));
        // and the band is there for it
        let left = dips.iter().filter(|d| d.hush).map(|d| d.gain(blow)).fold(1.0, f64::min);
        assert!(left > 0.99, "{left} at {b}");
    }
}

/// It is told apart from the big note even when the band is on another chord: a small note stays on its side of it.
#[test]
fn another_chord_under_the_small_notes_leaves_the_tune_its_way() {
    let (h, _) = harmony();
    for (under, on) in LOOP.into_iter().flat_map(|a| LOOP.map(|b| (a, b))) {
        for b in &tune::BITES {
            let [a, c, z] = tune::fitted(&h, b, [on; 2], on).unwrap();
            let [x, y, w] = tune::fitted(&h, b, [under; 2], on).unwrap();
            assert_eq!(z, w);
            assert_eq!([a, c].map(|m| (m - z).signum()), [x, y].map(|m| (m - z).signum()));
            // (and it is as good as the same note)
            assert!(
                (a - x).abs() <= 1 && (c - y).abs() <= 1,
                "{:?}: {under} to {on}",
                b.names
            );
        }
    }
}

/// Mi, re, and DO: down the scale to the chord, and DO with everybody.
#[test]
fn the_crown_has_the_last_three_notes() {
    let (h, g) = harmony();
    for bar in 4..12 {
        for caged in [true, false] {
            let t = f64::from(bar) * g.bar;
            let (cues, _) = heard(&crown(t, g.beat, caged));
            let last = keys(&cues, "last three");
            assert!(last.len() >= 5, "{last:?}");
            assert!(last[0] > last[1] && last[1] > last[2], "{last:?}");
            let at = notes(&cues, "last three")[2].0;
            assert_eq!(last[2].rem_euclid(12), h.chord_pcs(h.chord_at(at + 1e-4)).unwrap()[0]);
            assert_eq!(cues.iter().filter(|c| c.what == "hammer").count(), 3);
            assert_eq!(cues.iter().any(|c| c.what == "wheel"), !caged);
        }
    }
}

/// What the engine says sixty times a second is not heard sixty times a second.
#[test]
fn where_things_are_is_nothing_to_hear() {
    let kinds = [
        "tpa_cushion",
        "tpc_roll",
        "tpc_shadow",
        "tpc_wheel",
        "tp_at",
        "tp_pose",
        "tp_aim",
    ];
    let events: Vec<Event> = (0..240)
        .map(|i| event(20.0 + f64::from(i) / 60.0, kinds[i as usize % 7], &[1.0, 1.0, 1.0]))
        .collect();
    assert!(heard(&events).0.is_empty());
}

#[test]
fn the_band_gives_way_and_comes_back() {
    let d = Dip {
        a: 1.0,
        z: 2.0,
        to: 0.2,
        hush: false,
    };
    assert_eq!(d.gain(0.99), 1.0);
    assert!((d.gain(1.5) - 0.2).abs() < 1e-9);
    assert!((d.gain(2.0) - 1.0).abs() < 1e-9);
    let mut bus = vec![[1.0, -1.0]; (3.0 * SRF) as usize];
    give(&mut bus, &[d, Dip { a: 1.4, to: 0.6, ..d }]);
    let at = |t: f64| bus[(t * SRF) as usize];
    assert_eq!(at(0.5), [1.0, -1.0]);
    assert!((at(1.6)[0] - 0.2).abs() < 1e-9);
    assert_eq!(at(2.5), [1.0, -1.0]);
}
