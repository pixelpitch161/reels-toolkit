use bf_core::event::Value;
use bf_core::grid::Grid;
use bf_core::harmony::{chords_for, scale};

use super::when::{big, dolls, play, stairs};
use super::*;

const LOOP: [&str; 8] = ["Dm", "Dm", "Gm", "Gm", "Bb7", "A7", "Dm", "A7"];

/// A fight in `key` at 140.
fn harmony_in(key: &str, mode: &str) -> (Harmony, Grid) {
    let g = Grid::new(140.0);
    let s = |x: &[&str]| x.iter().map(|c| c.to_string()).collect::<Vec<_>>();
    let chords = chords_for(&s(&["Dm", "A7"]), &s(&LOOP), &s(&["Bb7", "A7"]), g.n_bars);
    let h = Harmony::new(&g, key, scale(mode).unwrap(), chords, Some(s(&LOOP)), 2).unwrap();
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

fn plan_to(over: f64, events: &[Event]) -> (Vec<Cue>, Vec<Dip>) {
    let (h, g) = harmony_in("D", "harmonic minor");
    let plan = Plan::new(&h, g.beat, over, -0.18)
        .all(&events.iter().collect::<Vec<_>>())
        .unwrap();
    (plan.cues, plan.dips)
}

fn named<'a>(cues: &'a [Cue], what: &str) -> Vec<&'a Cue> {
    cues.iter().filter(|c| c.what == what).collect()
}

/// The highest of the notes its reeds play in a cue, and how long; or the enemy's (D5 is the tonic of these fights).
fn top(c: &Cue) -> (i32, f64) {
    match &c.voice {
        Voice::Reeds(notes, _) => {
            let p = notes.iter().max_by(|a, b| a.0.midi.total_cmp(&b.0.midi)).unwrap();
            (p.0.midi as i32, p.0.dur)
        }
        Voice::Foe { step, secs, .. } => (74 + step, *secs),
        Voice::Foley(_) => panic!("{} is no note", c.what),
    }
}

/// A squeeze from `t` on that does `did` to an enemy folded so far.
fn squeeze(t: f64, beat: f64, fold: i64, did: i64) -> Vec<Event> {
    let at = |b: f64| t + b * beat;
    vec![
        event(t, "acc_open", &[t, 0.0, fold as f64, at(2.0), 0.5, 0.5, 1.0]),
        event(at(2.0), "acc_clap", &[0.5, 0.5, did as f64, 1.0, 0.0, at(2.5), 0.0]),
    ]
}

/// And the tune it plays on him from the clap at `t` on.
fn tune(t: f64, beat: f64, n: i64) -> Vec<Event> {
    let at = |b: f64| t + b * beat;
    let mut out = vec![event(
        t,
        "acc_play",
        &[t, n as f64, 0.0, at(play::SNAP), at(play::ROPE)],
    )];
    for i in 0..3 {
        let until = at(play::PULLS.get(i + 1).copied().unwrap_or(play::SNAP));
        out.push(event(at(play::PULLS[i]), "acc_note", &[i as f64, until]));
    }
    out.push(event(at(play::SNAP), "acc_snap", &[0.0, 0.0, 1.0, 0.0, 0.0]));
    out.push(event(at(play::ROPE), "acc_rope", &[2.0, 0.0, 1.0]));
    out
}

#[test]
fn a_line_is_a_squeeze_and_the_song_goes_on_from_one_to_the_next() {
    let (_, g) = harmony_in("D", "harmonic minor");
    let t = 16.0 * g.beat;
    let mut events = Vec::new();
    for (i, did) in [0, 1, 2].into_iter().enumerate() {
        events.extend(squeeze(t + 4.0 * i as f64 * g.beat, g.beat, i as i64, did));
    }
    events.extend(tune(t + 10.0 * g.beat, g.beat, 1));
    let (cues, _) = plan_to(50.0, &events);
    let mut song: Vec<(f64, i32)> = (cues.iter())
        .filter(|c| ["line", "clap", "walks", "tune", "last"].contains(&c.what))
        .map(|c| ((c.t - t) / g.beat, top(c).0 - 74))
        .collect();
    song.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Korobeiniki: E BC D CB / A AC E DC / B. C D E / C A (A)
    let want = [
        (0.0, E),
        (1.0, B),
        (1.5, C),
        (2.0, D),
        (3.0, C),
        (3.5, B),
        (4.0, A),
        (5.0, A),
        (5.5, C),
        (6.0, E),
        (7.0, D),
        (7.5, C),
        (8.0, B),
        (9.5, C),
        (10.0, D),
        (10.5, E),
        (11.5, C),
        (12.25, A),
        (14.0, A),
    ];
    assert_eq!(song.len(), want.len(), "{song:?}");
    for (s, w) in song.iter().zip(want) {
        assert!((s.0 - w.0).abs() < 1e-6 && s.1 == w.1, "{s:?} for {w:?}");
    }
}

/// He runs into its open arms, and it claps a beat early: a shorter line, and nothing of it after the clap.
#[test]
fn an_early_clap_has_a_shorter_line() {
    let (_, g) = harmony_in("D", "harmonic minor");
    let t = 16.0 * g.beat;
    for (early, want) in [(1.0, vec![E, C]), (0.5, vec![E, B, C]), (0.0, vec![E, B, C])] {
        let mut events = squeeze(t, g.beat, 0, 0);
        events[1].t -= early * g.beat;
        let line = plan_to(50.0, &events).0;
        let line = named(&line, "line");
        assert_eq!(line.iter().map(|c| top(c).0 - 74).collect::<Vec<_>>(), want);
        assert!(line.iter().all(|c| c.t + top(c).1 <= events[1].t + 0.01));
        assert!((line[0].t - t).abs() < 1e-6);
    }
}

#[test]
fn the_tune_is_cut_off_one_note_short_and_the_last_note_is_the_rope() {
    let (_, g) = harmony_in("D", "harmonic minor");
    let t = 40.0 * g.beat;
    for n in 1..4 {
        let (cues, dips) = plan_to(50.0, &tune(t, g.beat, n));
        let his = named(&cues, "tune");
        assert_eq!(his.len(), 3);
        let snap = t + play::SNAP * g.beat;
        for c in &his {
            let Voice::Foe { secs, pull, shakes, .. } = c.voice else {
                panic!("not his voice")
            };
            assert!(c.t + secs < snap + 1e-6 && c.waits());
            // (only the third tune is shaken, on its long pull)
            assert_eq!(shakes > 0.0, n == 3 && c.t > t + 2.0 * g.beat && pull);
        }
        let last = named(&cues, "last");
        assert_eq!(last.len(), 1);
        assert!((last[0].t - t - play::ROPE * g.beat).abs() < 1e-6 && top(last[0]).0 == 74);
        // his own notes are gone as long as he is an instrument, and in the gap nearly everybody's are
        assert!(
            dips.iter()
                .any(|d| d.foe == 0.0 && d.a < his[0].t && (d.z - snap).abs() < 1e-6)
        );
        assert!(
            dips.iter()
                .any(|d| (d.a - snap).abs() < 1e-6 && (d.z - last[0].t).abs() < 1e-6 && d.to < 0.2)
        );
    }
}

#[test]
fn a_miss_is_a_hole_in_the_song() {
    let (_, g) = harmony_in("D", "harmonic minor");
    let t = 16.0 * g.beat;
    let mut events = squeeze(t, g.beat, 0, 0);
    events[1] = event(t + 2.0 * g.beat, "acc_miss", &[0.5, 0.5, 0.0]);
    let (cues, dips) = plan_to(50.0, &events);
    assert_eq!(named(&cues, "line").len(), 3);
    assert!(named(&cues, "clap").is_empty() && named(&cues, "boards").is_empty() && named(&cues, "walks").is_empty());
    assert!(!named(&cues, "wheeze").is_empty() && !named(&cues, "sulks").is_empty());
    assert!(dips.iter().any(|d| (d.a - t - 2.0 * g.beat).abs() < 1e-6 && d.to < 0.5));
}

#[test]
fn what_is_broken_off_is_cut_off() {
    let (_, g) = harmony_in("D", "harmonic minor");
    let t = 16.0 * g.beat;
    let at = |b: f64| t + b * g.beat;
    // a squeeze, as its arms open
    let events = [squeeze(t, g.beat, 0, 0).remove(0), event(at(0.6), "acc_off", &[])];
    for c in plan_to(50.0, &events).0 {
        assert!(c.t < at(0.6) && c.stop <= at(0.6), "{}", c.what);
    }
    // the row of dolls, while they dance
    let events = [
        event(t, "accb_start", &[t, 1.0, g.beat]),
        event(at(3.2), "accb_off", &[]),
    ];
    let (cues, dips) = plan_to(50.0, &events);
    assert!(cues.iter().all(|c| c.t < at(3.2) && c.stop <= at(3.2)));
    assert!(
        dips.iter().all(|d| d.z <= at(3.2) + 1e-9),
        "and the band is back at once"
    );
}

/// PAPER DOLLS from `t` on.
fn row(t: f64, beat: f64) -> Vec<Event> {
    let at = |b: f64| t + b * beat;
    let mut out = vec![
        event(t, "accb_start", &[t, 1.0, beat]),
        event(at(dolls::CLAP), "accb_clap", &[0.5, 0.5, 1.0]),
        event(at(dolls::PULL), "accb_pull", &[0.5, 0.5]),
        event(at(dolls::STILL), "accb_still", &[0.5, 0.5]),
        event(at(dolls::SHUT), "accb_shut", &[0.5, 0.5]),
        event(at(dolls::THROW), "accb_throw", &[0.5, 0.5, 1.0, 0.0]),
    ];
    for i in 0..4 {
        out.push(event(at(dolls::KICKS[i]), "accb_kick", &[i as f64]));
        out.push(event(at(dolls::HOPS[i]), "accb_hop", &[i as f64]));
    }
    out.sort_by(|a, b| a.t.total_cmp(&b.t));
    out
}

#[test]
fn the_dolls_dance_down_the_fifths_and_then_nobody_makes_a_sound() {
    let (h, g) = harmony_in("D", "harmonic minor");
    let t = 32.0 * g.beat;
    let (cues, dips) = plan_to(50.0, &row(t, g.beat));
    let bass: Vec<&Cue> = (named(&cues, "oom").into_iter())
        .filter(|c| c.t > t + (dolls::PULL - 0.1) * g.beat)
        .collect();
    assert_eq!(bass.len(), 5, "a step a beat");
    for (j, w) in bass.windows(2).enumerate() {
        let fifth = (top(w[0]).0 - top(w[1]).0).rem_euclid(12);
        // (the second of them is the one that is a semitone short, or it would leave the key)
        assert_eq!(fifth, if j == 1 { 6 } else { 7 });
        assert!((w[1].t - w[0].t - g.beat).abs() < 1e-6);
    }
    assert_eq!(top(bass[4]).0.rem_euclid(12), h.key_pc);
    // the silence: only what was sounding ends in it
    let still = dips.iter().find(|d| d.to == 0.0 && d.drums == 0.0).unwrap();
    assert!((still.a - t - dolls::STILL * g.beat).abs() < 1e-6 && (still.z - t - dolls::SHUT * g.beat).abs() < 1e-6);
    assert!(!cues.iter().any(|c| c.t > still.a && c.t < still.z - 0.01));
    assert!(
        named(&cues, "shut")
            .iter()
            .all(|c| c.out == Out::Alone && c.t >= still.z - 0.01)
    );
}

#[test]
fn what_falls_for_ever_never_gets_lower() {
    let heart = |j: usize| {
        let notes = moves::falls(74, j);
        let all: f64 = notes.iter().map(|n| n.1).sum();
        notes.iter().map(|n| f64::from(n.0) * n.1).sum::<f64>() / all
    };
    for j in 0..40 {
        let (now, next) = (moves::falls(74, j), moves::falls(74, j + 1));
        // a step down...
        let down = (now[2].0 - next[2].0).rem_euclid(12);
        assert!((1..=3).contains(&down), "{down}");
        // ... from and to nowhere
        assert!((heart(j) - 64.0).abs() < 1.0, "{}", heart(j));
        // (and what comes in at the top and goes out at the bottom is hardly heard)
        assert!(now[0].1 < 0.12 && now[4].1 < 0.12, "{now:?}");
    }
}

/// THE BIG SQUEEZE from `t` on.
fn big_squeeze(t: f64, beat: f64) -> Vec<Event> {
    let at = |b: f64| t + b * beat;
    vec![
        event(t, "accd_start", &[t, beat]),
        event(at(big::FLAT), "accd_flat", &[0.5, 0.5]),
        event(at(big::HANDS), "accd_hands", &[]),
        event(at(big::SQUEEZES[0] + 0.6), "accd_squeeze", &[0.0, 0.5, 0.5]),
        event(at(big::OPENS[0]), "accd_open", &[0.0]),
        event(at(big::SQUEEZES[1] + 0.6), "accd_squeeze", &[1.0, 0.5, 0.5]),
        event(at(big::OPENS[1]), "accd_open", &[1.0]),
        event(at(big::SHUT + 0.45), "accd_shut", &[]),
        event(at(big::ROCKS[0]), "accd_rock", &[0.0]),
        event(at(big::ROCKS[1]), "accd_rock", &[1.0]),
        event(at(big::CLICK), "accd_click", &[]),
        event(at(big::BURST), "accd_burst", &[0.5, 0.5, 1.0, 0.0]),
    ]
}

#[test]
fn the_slow_song_is_cut_off_and_bursts_out_in_major() {
    let (_, g) = harmony_in("D", "harmonic minor");
    let t = 32.0 * g.beat;
    let at = |b: f64| t + b * g.beat;
    let (cues, dips) = plan_to(50.0, &big_squeeze(t, g.beat));
    let slow = named(&cues, "slow");
    let notes: Vec<i32> = slow.iter().map(|c| top(c).0 - 62).collect();
    assert_eq!(notes, [E, C, D, B], "the fifth note is held back");
    let from: Vec<f64> = vec![big::SQUEEZES[0], big::OPENS[0], big::SQUEEZES[1], big::OPENS[1]];
    for (c, b) in slow.iter().zip(from) {
        assert!((c.t - at(b)).abs() < 1e-6 && c.out == Out::Alone);
    }
    let burst = named(&cues, "burst");
    let Voice::Reeds(chord, _) = &burst[0].voice else {
        panic!("no chord")
    };
    let pcs: Vec<i32> = chord.iter().map(|(p, _)| (p.midi as i32 - 74).rem_euclid(12)).collect();
    assert!(
        pcs.contains(&0) && pcs.contains(&4) && pcs.contains(&7) && !pcs.contains(&3),
        "{pcs:?}"
    );
    // from the clap on nothing but wood and a clasp until then
    let hush = dips.iter().find(|d| d.drums == 0.0).unwrap();
    assert!((hush.a - at(big::SHUT)).abs() < 1e-6 && (hush.z - at(big::BURST)).abs() < 1e-6);
    let inside: Vec<&str> = (cues.iter())
        .filter(|c| c.t > hush.a + 0.01 && c.t < hush.z - 0.01)
        .map(|c| c.what)
        .collect();
    assert!(
        inside.iter().all(|w| ["shut", "rock", "click"].contains(w)),
        "{inside:?}"
    );
}

#[test]
fn every_note_is_one_its_reeds_have_and_none_comes_after_the_ko() {
    let (_, g) = harmony_in("D", "harmonic minor");
    for i in 0..48 {
        let t = (16.0 + f64::from(i)) * g.beat;
        let at = |b: f64| t + b * g.beat;
        let mut events = squeeze(t, g.beat, i64::from(i % 3), i64::from(i % 3));
        if i % 3 == 2 {
            events.extend(tune(at(2.0), g.beat, i64::from(i)));
        }
        events.extend(row(at(8.0), g.beat));
        events.push(event(at(18.0), "accc_start", &[at(18.0), 1.0, 1.0, g.beat]));
        for (j, b) in stairs::FLOPS.into_iter().enumerate() {
            events.push(event(at(18.0 + b), "accc_flop", &[j as f64 + 1.0, 0.5, 0.5]));
        }
        events.push(event(at(18.0 + stairs::UP), "accc_up", &[]));
        events.push(event(at(18.0 + stairs::FLAT), "accc_flat", &[]));
        events.push(event(at(18.0 + stairs::POST), "accc_post", &[0.5, 0.5]));
        events.extend(big_squeeze(at(28.0), g.beat));
        let ko = at(36.3);
        let (cues, dips) = plan_to(ko, &events);
        assert!(cues.len() > 60);
        assert!(dips.iter().all(|d| d.z <= ko && d.a < d.z));
        for c in &cues {
            assert!(c.t <= ko + 0.01 && c.stop > c.t, "{} at {}", c.what, c.t);
            assert!(c.gain > 0.0 && c.gain <= 2.6, "{}: {}", c.what, c.gain);
            let Voice::Reeds(notes, _) = &c.voice else { continue };
            for (p, share) in notes {
                assert!(
                    (28.0..=88.0).contains(&p.midi) && p.dur >= LEAST - 1e-9,
                    "{}: {p:?}",
                    c.what
                );
                assert!((0.0..=1.25).contains(share), "{}: {share}", c.what);
            }
        }
    }
}

#[test]
fn the_song_is_in_the_key_of_the_fight_and_near_its_own() {
    for (key, mode, pc) in [
        ("A", "harmonic minor", 9),
        ("D", "harmonic minor", 2),
        ("E", "minor", 4),
        ("Eb", "minor", 3),
        // (a major key has its relative's)
        ("C", "major", 9),
        ("G", "major", 4),
    ] {
        let (h, _) = harmony_in(key, mode);
        let t = tonic(&h);
        assert!((64..=75).contains(&t) && t.rem_euclid(12) == pc, "{key} {mode}: {t}");
    }
}

#[test]
fn he_is_played_in_an_octave_his_instrument_has() {
    for (low, high) in [(28, 50), (40, 65), (55, 79), (60, 96), (76, 100)] {
        for t in 64..76 {
            let o = octave(t, (low, high));
            assert_eq!(o % 12, 0);
            assert!(
                t + A + o >= low - 1 && t + E + o <= high + 1,
                "{t} {o} in {low} to {high}"
            );
        }
    }
}

#[test]
fn he_breathes_as_he_walks_folded_and_only_then() {
    let (_, g) = harmony_in("D", "harmonic minor");
    // (30 a second: round, then folded from 12 s to 14 s, then in its hands)
    let events: Vec<Event> = (300..480)
        .map(|i| {
            let t = f64::from(i) / 30.0;
            let is = if t < 12.0 {
                0.0
            } else if t < 14.0 {
                1.0
            } else {
                3.0
            };
            event(t, "acc_foe", &[is, 4.0])
        })
        .collect();
    let (cues, _) = plan_to(50.0, &events);
    let breaths = named(&cues, "breath");
    assert!((7..=10).contains(&breaths.len()), "{}", breaths.len());
    assert!(breaths.iter().all(|c| c.t >= 12.0 && c.t + 0.4 * g.beat < 14.05));
    assert!(
        breaths
            .windows(2)
            .all(|w| (w[1].t - w[0].t - 0.5 * g.beat).abs() < 1e-6)
    );
}

#[test]
fn the_band_gives_way_and_comes_back() {
    let mut b = vec![[1.0; 2]; (3.0 * SRF) as usize];
    Dip::silence(1.0, 2.0).on(&mut b, 0.2);
    let at = |t: f64| b[(t * SRF) as usize][0];
    assert_eq!(at(0.99), 1.0);
    assert!((at(1.5) - 0.2).abs() < 1e-9 && at(2.001) == 1.0);
}
