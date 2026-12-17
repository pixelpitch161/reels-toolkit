use bf_sound::music::bar::bend_down;
use bf_sound::music::layers::{KICK, SNARE};
use bf_sound::music::written::WrittenNote;

use super::*;
use crate::bar_soundtrack::tests::{band, big_top_by_layer, layers_push, loop_join, onsets};

/// The Stage Dive sample `name` of `fights/dive`.
fn sample(name: &str) -> FightFile {
    let text = match name {
        "squads" => include_str!("../../../../fights/dive/flutes_vs_euphoniums.toml"),
        "pairs" => include_str!("../../../../fights/dive/pairs.toml"),
        "duel" => include_str!("../../../../fights/dive/trumpet_vs_tuba_duel.toml"),
        "free_for_all" => include_str!("../../../../fights/dive/free_for_all.toml"),
        _ => panic!("no sample {name}"),
    };
    FightFile::parse(text).expect("the sample")
}

/// The match of the file's own seed, which ends by K.O.
fn fitted(ff: &FightFile) -> Match {
    let seed = ff.seed.expect("the sample's seed");
    let m = dive_match(ff, seed).expect("a Stage Dive");
    assert!(m.t_ko.is_some(), "seed {seed} has no K.O.");
    m
}

/// A Free For All of six, each its own instrument, and the first seed from 1 that ends by K.O.
fn six(ff: &FightFile) -> (FightFile, Match) {
    let mut ff = ff.clone();
    ff.dive.sides = ["FLUTE", "TRUMPET", "VIOLIN", "TUBA", "CLARINET", "TROMBONE"]
        .map(|n| vec![n.to_string()])
        .to_vec();
    let m = (1..200)
        .map(|seed| dive_match(&ff, seed).expect("a Free For All of six"))
        .find(|m| m.t_ko.is_some())
        .expect("a K.O. within 200 seeds");
    ff.seed = Some(m.seed);
    (ff, m)
}

/// An instrument's written part: its fight notes and its victory.
type Part = (Vec<WrittenNote>, Vec<WrittenNote>);

/// The written parts of every instrument of `m` under `ff` (no swing), by instrument in [`BarScore::voices`]' order:
/// `(fight notes, victory)` each; and the music's reading of the match.
fn written(ff: &FightFile, m: &Match) -> (DiveSound, Vec<Part>) {
    let sound = DiveSound::of(m).expect("the match's sound");
    let (mut build, _) = dive_context(&sound, ff).expect("the context");
    let theme = theme_of(ff).expect("the theme").name;
    composer2::dive::write_dive_turns(theme, &mut build.ctx, &sound.score, &sound.lineup, &|s| s).expect("the turns");
    let w = build.ctx.written.as_ref().expect("a written score");
    let parts = sound
        .score
        .voices
        .iter()
        .map(|name| {
            let part = w.parts.get(name).cloned().unwrap_or_default();
            (part.notes, part.solo)
        })
        .collect();
    (sound, parts)
}

/// The bar a note starts in (a grace note a hair before a bar line counts for that bar).
fn bar_of(sound: &DiveSound, n: &WrittenNote) -> usize {
    ((n.t + 0.07) / sound.score.bar).floor() as usize
}

/// Whether each instrument of `m` stands where the master puts it over the band, within 1.5 dB: [`polish::OVER_BAND`]
/// less [`polish::MEET`] of what its lows add on full-range speakers (a tuba stands lower on a phone, as in boxing).
fn stands_over_band(m: &Match, ff: &FightFile, st: &Soundtrack, levels: &DiveLevels) {
    let buses = dive_buses(m, ff).expect("the buses");
    let sound = DiveSound::of(m).expect("the sound");
    let (from, to) = (sound.show.grid.t_fight, sound.show.t_ko);
    for ((name, over), (_, bus)) in levels.over_band.iter().zip(&buses) {
        let over = over.unwrap_or_else(|| panic!("{name} is never heard: {levels:?}"));
        let lift = st
            .stems
            .get(bus)
            .and_then(|x| heard::low_lift(x, from, to))
            .unwrap_or(0.0);
        let target = polish::OVER_BAND - polish::MEET * lift.max(0.0);
        assert!(
            (over - target).abs() <= 1.5,
            "{name}: {over:.1} dB over the band, its place {target:.1}: {levels:?}"
        );
    }
}

/// The FNV-1a hash of `bytes`, from `h`.
fn fnv(mut h: u64, bytes: impl Iterator<Item = u8>) -> u64 {
    for b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Bar Fight's music is as it was before Stage Dive widened its score (the hash of its sample match's master and
/// stems, taken before the change): its new fields stay empty and play nothing.
#[test]
fn bar_fight_music_unchanged() {
    use crate::bar_soundtrack::tests::{bar_file, ko_match};
    let ff = bar_file(3);
    let m = ko_match(&ff, 1);
    let score = crate::bar_soundtrack::bar_score(&m);
    assert!(!score.stage_dive && score.voices.is_empty() && score.round_stings.is_empty());
    assert!(
        score
            .turns
            .iter()
            .all(|t| t.voice == 0 && t.steps.is_empty() && t.dives.is_empty())
    );
    let st = crate::build_bar_soundtrack(&m, &ff).expect("the soundtrack");
    let bytes = st
        .master
        .iter()
        .chain(st.stems.values().flatten())
        .flat_map(|f| f.iter().flat_map(|v| v.to_bits().to_le_bytes()));
    assert_eq!(fnv(0xcbf2_9ce4_8422_2325, bytes), 0xc8cd_4931_c9a3_e94a);
}

/// The tune walks with the mover's steps: a note on each step, each a scale step (one or two semitones) from the
/// next, all one way, into the note that lands with the push on the one (the top note, where a fanfare's chord is
/// under it).
#[test]
fn steps_walk_to_the_one() {
    let ff = sample("squads");
    let m = fitted(&ff);
    let (sound, parts) = written(&ff, &m);
    let t_ko = sound.show.t_ko;
    let at = |notes: &[WrittenNote], t: f64| -> Option<i32> {
        notes
            .iter()
            .filter(|n| (n.t - t).abs() < 1e-3)
            // a fanfare's chord sits under its tune
            .map(|n| n.play.midi.round() as i32)
            .max()
    };
    let mut walked = 0;
    for turn in sound
        .score
        .turns
        .iter()
        .filter(|t| !t.hits.is_empty() && t.hits[0] < t_ko - 0.1)
    {
        let notes = &parts[usize::from(turn.voice)].0;
        let one = turn.hits[0];
        let mut line: Vec<i32> = turn
            .steps
            .iter()
            .map(|&s| at(notes, s).unwrap_or_else(|| panic!("no note on the step at {s:.3} s")))
            .collect();
        line.push(at(notes, one).unwrap_or_else(|| panic!("no note on the one at {one:.3} s")));
        if line.len() < 2 {
            continue;
        }
        walked += 1;
        let ways: Vec<i32> = line.windows(2).map(|w| w[1] - w[0]).collect();
        assert!(
            ways.iter().all(|d| (1..=2).contains(&d.abs())) && ways.iter().all(|d| d.signum() == ways[0].signum()),
            "turn from bar {} (voice {}, steps {:?} s16 {:?}): {line:?}",
            turn.aim_bar,
            turn.voice,
            turn.steps,
            turn.steps.iter().map(|s| s / sound.show.grid.s16).collect::<Vec<_>>()
        );
    }
    assert!(walked > 2, "only {walked} turns walk");
}

/// A falling fighter's note bends down an octave from the strike into the landing: a 440 Hz note is at 440 Hz as it
/// is struck and at 220 Hz as it lands. Every dive of a match is struck before it lands, on the faller's instrument,
/// and a push off on the one is struck a beat before.
#[test]
fn dive_note_bends_down_an_octave() {
    let fall = 0.4;
    let sr = bf_sound::SRF;
    let x: Vec<f64> = (0..((fall + 0.2) * sr) as usize)
        .map(|i| bf_core::dmath::sin(2.0 * bf_core::dmath::PI * 440.0 * i as f64 / sr))
        .collect();
    let y = bend_down(&x, fall).expect("the bend");
    // the pitch from the zero crossings of 20 ms from `t`
    let hz = |t: f64| {
        let (a, b) = ((t * sr) as usize, ((t + 0.02) * sr) as usize);
        let ups = y[a..b].windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        ups as f64 / 0.02
    };
    assert!((hz(0.0) - 440.0).abs() < 60.0, "{} Hz at the strike", hz(0.0));
    assert!((hz(fall) - 220.0).abs() < 60.0, "{} Hz at the landing", hz(fall));
    let ff = sample("squads");
    let m = fitted(&ff);
    let (score, _) = dive_score(&m);
    let all: Vec<&DiveNote> = score.turns.iter().flat_map(|t| &t.dives).collect();
    let mut dives = 0;
    for t in &m.turns {
        for o in &t.outs {
            dives += 1;
            let name = &m.fighters[o.who].name;
            let d = all
                .iter()
                .find(|d| (d.t_land - o.t).abs() < 1e-9 && &score.voices[usize::from(d.voice)] == name)
                .unwrap_or_else(|| panic!("no dive note for {name} landing at {:.3} s", o.t));
            assert!(d.t_strike < d.t_land, "{d:?}");
            if let Some(struck) = strike_of(t, o.who) {
                assert!((d.t_strike - struck.min(o.t)).abs() < 1e-9, "{d:?} struck at {struck}");
            }
        }
    }
    assert!(dives >= 2, "{dives} dives");
}

/// The band rests a beat on each dive, where it lands (the glass rings there): nothing of its groove sounds in the
/// rest, only the turns' own moments (the push's kick and snare on the landing, a special's band hit, a low sting),
/// and around the rests it plays every note as it would without the dives.
#[test]
fn band_rests_a_beat_on_a_dive() {
    let mut ff = sample("squads");
    ff.music.theme = "big_top".into();
    let m = fitted(&ff);
    let sound = DiveSound::of(&m).expect("the match's sound");
    let (build, _) = dive_context(&sound, &ff).expect("the context");
    let ctx = &build.ctx;
    let grid = &ctx.show.grid;
    let t_ko = sound.show.t_ko;
    let score = BarScore {
        ko: None,
        victory: None,
        ..sound.score.clone()
    };
    let lands: Vec<f64> = score
        .turns
        .iter()
        .flat_map(|t| t.dives.iter().map(|d| d.t_land))
        .collect();
    let pops: Vec<f64> = score.turns.iter().flat_map(|t| t.pops.iter().copied()).collect();
    assert_eq!(lands, pops, "the band rests where the dives land");
    let pops: Vec<f64> = pops.into_iter().filter(|&p| p < t_ko - 0.1).collect();
    assert!(!pops.is_empty(), "no dive before the K.O.");
    let still = BarScore {
        turns: score
            .turns
            .iter()
            .map(|t| BarTurn {
                pops: Vec::new(),
                ..t.clone()
            })
            .collect(),
        ..score.clone()
    };
    let bed = big_top_by_layer(true);
    let (dived, whole) = (band(&bed, ctx, &score), band(&bed, ctx, &still));
    let push = layers_push();
    let beat = grid.beat;
    let in_a_rest = |t: f64| pops.iter().any(|&p| p - push <= t && t < p + beat - push);
    let hits: Vec<f64> = score.turns.iter().flat_map(|t| t.hits.iter().copied()).collect();
    let stings: Vec<f64> = score.turns.iter().filter_map(|t| t.low_sting).collect();
    let (from, to) = (grid.bar_t(1.0), t_ko - beat);
    let mut rested_notes = 0;
    for (name, _) in bed.layer_kinds() {
        let (d, w) = (onsets(&dived, name, from, to), onsets(&whole, name, from, to));
        let rested: Vec<(f64, i32)> = d.iter().copied().filter(|&(t, _)| in_a_rest(t)).collect();
        // only the turns' own moments (a push's kick and snare, a special's band hit, a low sting), as without the
        // dives
        let own = |t: f64| hits.iter().chain(&stings).any(|h| (h - t).abs() < 1e-4);
        let kept: Vec<(f64, i32)> = w.iter().copied().filter(|&(t, _)| in_a_rest(t) && own(t)).collect();
        assert_eq!(rested, kept, "{name} sounds in a rest");
        rested_notes += w.iter().filter(|&&(t, _)| in_a_rest(t)).count() - kept.len();
        if name == "drums" {
            assert!(rested.iter().all(|&(_, n)| n >= KICK + SNARE), "{name}: {rested:?}");
        }
        let outside = |notes: &[(f64, i32)]| -> Vec<(f64, i32)> {
            notes.iter().copied().filter(|&(t, _)| !in_a_rest(t)).collect()
        };
        assert_eq!(outside(&d), outside(&w), "{name} around the rests");
    }
    assert!(rested_notes > 0, "the band would have played nothing in the rests");
}

/// Between rounds the round winner plays its sting under the round card: three notes, on beat 3, its "and" and beat
/// 4 of the card's first bar, and nobody else plays in the card's bars.
#[test]
fn round_sting_three_notes() {
    let ff = sample("duel");
    let m = fitted(&ff);
    let (sound, parts) = written(&ff, &m);
    let cards: Vec<&Turn> = m
        .turns
        .iter()
        .filter(|t| matches!(t.play, TurnPlay::RoundCard { .. }))
        .collect();
    assert!(!cards.is_empty(), "the duel has no round card");
    assert_eq!(sound.score.round_stings.len(), cards.len());
    let beat = m.clock.beat();
    for (card, &(t, v)) in cards.iter().zip(&sound.score.round_stings) {
        assert!((t - (card.t_start + 2.0 * beat)).abs() < 1e-9);
        let TurnPlay::RoundCard { round, .. } = card.play else {
            unreachable!()
        };
        let winner = m.rounds[usize::from(round) - 2];
        let f = m.fighters.iter().find(|f| f.side == winner).expect("the round winner");
        assert_eq!(sound.score.voices[usize::from(v)], f.name);
        for (k, (notes, _)) in parts.iter().enumerate() {
            let starts: Vec<f64> = notes
                .iter()
                .filter(|n| card.t_start - 1e-6 <= n.t && n.t < card.t_end - 0.07)
                .map(|n| n.t)
                .collect();
            if k == usize::from(v) {
                let want = [t, t + beat / 2.0, t + beat];
                assert_eq!(starts.len(), 3, "{starts:?}");
                for (a, b) in starts.iter().zip(want) {
                    assert!((a - b).abs() < 1e-6, "{starts:?} against {want:?}");
                }
            } else {
                assert!(
                    starts.is_empty(),
                    "instrument {k} plays under the round card: {starts:?}"
                );
            }
        }
    }
}

/// Only the mover plays in its turn, on its own instrument (mixed pairs: the mover's, not its partner's), and the
/// mover is heard in every turn before the K.O.; in a special the whole side plays, its two instruments.
#[test]
fn only_the_mover_plays() {
    let ff = sample("pairs");
    let m = fitted(&ff);
    let (sound, parts) = written(&ff, &m);
    let side_of = |v: usize| -> Vec<u8> {
        let mut s: Vec<u8> = sound
            .lineup
            .iter()
            .filter(|f| usize::from(f.1) == v)
            .map(|f| f.0)
            .collect();
        s.dedup();
        s
    };
    let t_ko = sound.show.t_ko;
    for turn in sound.score.turns.iter().filter(|t| !t.hits.is_empty()) {
        let bars = turn.aim_bar..turn.aim_bar + 2;
        let mover = usize::from(turn.voice);
        for (v, (notes, _)) in parts.iter().enumerate() {
            let plays = notes.iter().any(|n| bars.contains(&bar_of(&sound, n)));
            let may = v == mover || (turn.special && side_of(v).contains(&turn.side));
            assert!(
                may || !plays,
                "instrument {v} ({}) plays in the turn from bar {} of {} ({})",
                sound.score.voices[v],
                turn.aim_bar,
                mover,
                sound.score.voices[mover]
            );
            if v == mover && turn.hits[0] < t_ko {
                assert!(plays, "the mover is silent in its turn from bar {}", turn.aim_bar);
            }
        }
    }
    assert_eq!(sound.score.voices.len(), 4, "{:?}", sound.score.voices);
}

/// A Free For All of six has six instruments, each written, each on its own bus, each heard over the band in the
/// fight where the master puts it, and its soundtrack at -14 LUFS.
#[test]
fn free_for_all_six_voices() {
    let (ff, m) = six(&sample("free_for_all"));
    let (sound, parts) = written(&ff, &m);
    assert_eq!(sound.score.voices.len(), 6, "{:?}", sound.score.voices);
    for (v, (notes, _)) in parts.iter().enumerate() {
        assert!(
            notes.len() > 4,
            "{} writes {} notes",
            sound.score.voices[v],
            notes.len()
        );
    }
    let st = build_dive_soundtrack(&m, &ff).expect("the soundtrack");
    let levels = dive_levels(&m, &ff, &st).expect("the levels");
    assert_eq!(levels.over_band.len(), 6);
    assert!((levels.lufs + 14.0).abs() <= 0.5, "{levels:?}");
    stands_over_band(&m, &ff, &st, &levels);
}

/// A Stage Dive's soundtrack sits as boxing's does: -14 LUFS, each instrument 3 dB over the band between the first
/// turn and the K.O. (a low one half its lows less, [`stands_over_band`]), and no click where the video loops; the
/// same match gives the same samples. The squads sample (the Task 17 fit) and the Free For All of four.
#[test]
fn dive_soundtrack_levels() {
    for name in ["squads", "free_for_all"] {
        let ff = sample(name);
        let m = fitted(&ff);
        let st = build_dive_soundtrack(&m, &ff).expect("the soundtrack");
        assert_eq!(st.master.len(), bf_sound::NA);
        let levels = dive_levels(&m, &ff, &st).expect("the levels");
        assert!((levels.lufs + 14.0).abs() <= 0.5, "{name}: {levels:?}");
        stands_over_band(&m, &ff, &st, &levels);
        // the step in level where the video loops is the band's own (Bar Fight's opening groove against its build
        // into frame 0): a Bar Fight steps as far under these themes at these tempos (8.2 dB under synthwave at
        // 118 bpm, 6.7 under dark drumline at 126), so only the click is the score's to keep out
        let (_, click) = loop_join(&st.master);
        assert!(!click, "{name}: a click where the video loops");
        if name == "squads" {
            assert_eq!(build_dive_soundtrack(&m, &ff).expect("again").master, st.master);
        }
    }
}
