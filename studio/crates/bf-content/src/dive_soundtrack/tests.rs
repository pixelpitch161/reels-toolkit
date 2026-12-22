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

/// `ff` with the sides `sides` (its pair, `fighters`, the first two sides' first fighters, and no roles, which name
/// fighters), and the first seed from 1 whose match ends by K.O., in [`bf_core::turns::KO_WINDOW`] when `in_window`.
fn with_sides(ff: &FightFile, sides: &[&[&str]], in_window: bool) -> (FightFile, Match) {
    let mut ff = ff.clone();
    ff.dive.sides = sides
        .iter()
        .map(|s| s.iter().map(|n| (*n).to_string()).collect())
        .collect();
    ff.fighters = vec![sides[0][0].to_string(), sides[1][0].to_string()];
    ff.music.roles.clear();
    let (lo, hi) = bf_core::turns::KO_WINDOW;
    let m = (1..400)
        .map(|seed| dive_match(&ff, seed).expect("a Stage Dive"))
        .find(|m| m.t_ko.is_some_and(|t| !in_window || (lo..=hi).contains(&t)))
        .expect("a K.O. within 400 seeds");
    ff.seed = Some(m.seed);
    (ff, m)
}

/// A Free For All of six, each its own instrument, and the first seed from 1 whose K.O. lands in the K.O. window, so
/// the ramp and the victory are a video's.
fn six(ff: &FightFile) -> (FightFile, Match) {
    let sides: Vec<&[&str]> = vec![
        &["FLUTE"],
        &["TRUMPET"],
        &["VIOLIN"],
        &["TUBA"],
        &["CLARINET"],
        &["TROMBONE"],
    ];
    with_sides(ff, &sides, true)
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

/// Whether each instrument of `m` stands where boxing's master aims it over the band (Ruling 53: "as boxing" binds
/// over the plan's "3 dB +-1.5"): within 1.5 dB of its own aim, [`polish::OVER_BAND`] less [`polish::MEET`] of what
/// its lows add on full-range speakers ([`heard::low_lift`]), so a low instrument such as a tuba aims lower, as in
/// boxing. Each instrument's plain [`heard::over_band`] figure and its aim are printed.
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
        println!("{name}: {over:.1} dB over the band (heard::over_band), its aim {target:.1}");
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
/// stems): its new fields stay empty and play nothing. The hash is Bar Fight's own music at its ffaf2427 (after its
/// seeded hit spread changed the sample match), taken there by the same bytes and the same FNV (join 4). There is one
/// hash per platform: `bf_core::dmath` takes sin, cos, exp and pow from the Windows C runtime on Windows (the
/// reference PC) and from libm elsewhere, so the last bits of the sound differ. The Windows hash was taken by
/// GitHub's Windows CI at c78ae97a.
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
    #[cfg(windows)]
    const PINNED: u64 = 0x1b2e_bc6b_5339_b1f4;
    #[cfg(not(windows))]
    const PINNED: u64 = 0xa8b4_6721_3787_44f5;
    assert_eq!(fnv(0xcbf2_9ce4_8422_2325, bytes), PINNED);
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
/// is struck and at 220 Hz as it lands. Every dive of a match is struck before the viewer sees it land, on the faller's
/// instrument, and a push off on the one is struck a beat before.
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
    let seen = landings(&m);
    for t in &m.turns {
        for o in &t.outs {
            dives += 1;
            let lands = seen.iter().find(|l| (l.0, l.1) == (o.who, o.t)).expect("its landing").2;
            let name = &m.fighters[o.who].name;
            let d = all
                .iter()
                .find(|d| (d.t_land - lands).abs() < 1e-9 && &score.voices[usize::from(d.voice)] == name)
                .unwrap_or_else(|| panic!("no dive note for {name} landing at {:.3} s", o.t));
            assert!(d.t_strike < d.t_land, "{d:?}");
            if let Some(struck) = strike_of(t, o.who) {
                assert!((d.t_strike - struck.min(o.t)).abs() < 1e-9, "{d:?} struck at {struck}");
            }
        }
    }
    assert!(dives >= 2, "{dives} dives");
}

/// The band rests a beat on each dive, where the record lands it, on the grid: nothing of its groove sounds in the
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
    let lands: Vec<f64> = m.turns.iter().flat_map(|t| t.outs.iter().map(|o| o.t)).collect();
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

/// A Stage Dive's soundtrack sits as boxing's does: -14 LUFS, each instrument within 1.5 dB of boxing's aim for it
/// over the band between the first turn and the K.O. ([`stands_over_band`]), and no click where the video loops (the
/// level step there is the shared band's: [`loop_join_is_smooth`]); the same match gives the same samples. The
/// squads sample (the Task 17 fit) and the Free For All of four.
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
        let (_, click) = loop_join(&st.master);
        assert!(!click, "{name}: a click where the video loops");
        if name == "squads" {
            assert_eq!(build_dive_soundtrack(&m, &ff).expect("again").master, st.master);
        }
    }
}

/// The loop join is smooth as Bar Fight's own test has it: no level step over 6 dB and no click where the video
/// loops, for the squads sample and the Free For All of four.
///
/// Ignored (Ruling 52): the step is the shared Bar Fight band's (`LayeredBed::play_bar_fight`), which this game must
/// not change. Measured over the render check's 20 ms either side of the loop, stem by stem: the squads sample
/// (synthwave, 118 bpm) steps 9.9 dB, its kit at -12.9 dB on bar 1's downbeat against -28.4 dB in the last bar's
/// build, with the fx riser the loudest of the last bar (-22.8 dB); a Bar Fight under the same music (theme, key,
/// chords, tempo) steps 8.5 dB, the same kit -12.8 against -28.0 dB. The Free For All of four (dark drumline, 126
/// bpm) steps 6.7 dB, its drums -16.1 against -25.7 dB; the same Bar Fight 6.2 dB. The rest is the opening's first
/// note, the opener's instrument from 4 ms (the squads' euphonium at -18.8 dB, the Free For All's tuba at -23.1
/// dB, where Bar Fight's is near -40 dB and adds nothing), so Bar Fight's band alone fails the check under both.
#[test]
#[ignore = "the step is the shared Bar Fight band's (Ruling 52): 9.9 dB squads, 6.7 dB Free For All of four"]
fn loop_join_is_smooth() {
    for name in ["squads", "free_for_all"] {
        let ff = sample(name);
        let m = fitted(&ff);
        let st = build_dive_soundtrack(&m, &ff).expect("the soundtrack");
        let (step, click) = loop_join(&st.master);
        assert!(
            step <= 6.0 && !click,
            "{name}: the loop join: {step:.1} dB, click {click}"
        );
    }
}

/// The notes every instrument of `parts` starts in the opening bar (bar 0, under the line-up card): each start in
/// sixteenths and the instrument, in time order.
fn opening_notes(sound: &DiveSound, parts: &[Part]) -> Vec<(f64, usize)> {
    let s16 = sound.show.grid.s16;
    let mut out: Vec<(f64, usize)> = parts
        .iter()
        .enumerate()
        .flat_map(|(v, (notes, _))| {
            notes
                .iter()
                .filter(|n| n.t < sound.score.bar - 0.07)
                .map(move |n| (n.t / s16, v))
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    out
}

/// Whether `got` (as [`opening_notes`] reads them) are `want`, each start within a hair (the first note is moved
/// [`bf_sound::music::bar::SEAM_IN`] off the loop).
fn same_opening(got: &[(f64, usize)], want: &[(f64, usize)], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: {got:?} against {want:?}");
    for (g, w) in got.iter().zip(want) {
        assert!(
            (g.0 - w.0).abs() < 0.05 && g.1 == w.1,
            "{what}: {got:?} against {want:?}"
        );
    }
}

/// Two sides' opening follows the line-up card: each fighter's note in the card's order, one each, then VS by
/// every instrument on sixteenth 6 and the coin by the opener's instrument on sixteenth 8 as it lands. Up to six
/// fighters the notes are on eighths or sixteenths; seven (squads of 4 v 3) and eight (4 v 4) are spread evenly
/// over the six sixteenths before VS, none of them on VS.
#[test]
fn opening_follows_the_card() {
    use composer2::dive::{COIN_AT, VS_AT};
    let squads = sample("squads");
    let cases: Vec<(&str, FightFile, Match)> = vec![
        ("3 v 3", squads.clone(), fitted(&squads)),
        {
            let (ff, m) = with_sides(&squads, &[&["FLUTE"; 4], &["EUPHONIUM"; 3]], false);
            ("4 v 3", ff, m)
        },
        {
            let (ff, m) = with_sides(&squads, &[&["FLUTE"; 4], &["EUPHONIUM"; 4]], false);
            ("4 v 4", ff, m)
        },
    ];
    for (what, ff, m) in cases {
        let (sound, parts) = written(&ff, &m);
        let n = sound.lineup.len();
        let gap = match n {
            0..=3 => 2.0,
            4..=6 => 1.0,
            _ => VS_AT as f64 / n as f64,
        };
        let mut want: Vec<(f64, usize)> = sound
            .lineup
            .iter()
            .enumerate()
            .map(|(i, f)| (i as f64 * gap, usize::from(f.1)))
            .collect();
        assert!(want.iter().all(|w| w.0 < VS_AT as f64), "{what}: {want:?}");
        want.extend((0..parts.len()).map(|v| (VS_AT as f64, v)));
        want.push((COIN_AT as f64, usize::from(sound.lineup[0].1)));
        same_opening(&opening_notes(&sound, &parts), &want, what);
    }
}

/// A Free For All's opening is its card's numbered list (Ruling 48): every fighter's note in drawn turn order, one
/// each, from the card's first frame (eighths for three fighters, sixteenths for four or more), and no VS and no
/// coin, which its card does not show. A repeated instrument plays a note for each of its fighters.
#[test]
fn free_for_all_opening_in_drawn_order() {
    let ffa = sample("free_for_all");
    let cases: Vec<(&str, FightFile, Match)> = vec![("the sample", ffa.clone(), fitted(&ffa)), {
        let (ff, m) = with_sides(&ffa, &[&["FLUTE"], &["TUBA"], &["FLUTE"]], false);
        ("a repeated flute", ff, m)
    }];
    for (what, ff, m) in cases {
        let (sound, parts) = written(&ff, &m);
        // the card's list: each side of the drawn order, its fighter's instrument
        let card: Vec<usize> = m
            .order
            .iter()
            .map(|&s| {
                let f = m.fighters.iter().find(|f| f.side == s).expect("the side's fighter");
                sound
                    .score
                    .voices
                    .iter()
                    .position(|v| *v == f.name)
                    .expect("its instrument")
            })
            .collect();
        let gap = if card.len() <= 3 { 2.0 } else { 1.0 };
        let want: Vec<(f64, usize)> = card.iter().enumerate().map(|(i, &v)| (i as f64 * gap, v)).collect();
        same_opening(&opening_notes(&sound, &parts), &want, what);
    }
}

/// The first match from seed 1 that ends by K.O. with the sides `sides`, played straight from the engine under the
/// kind and start of `ff` (for sides a fight file cannot hold: its `fighters` are the first two sides' first
/// fighters, which must differ).
fn engine_match(ff: &FightFile, sides: &[&[&str]]) -> Match {
    use bf_core::turns::Clock;
    use bf_stagedive::lineup::{Formation, Kind};
    let kind = Kind::from_word(&ff.dive.kind).expect("the kind");
    let start = if kind == Kind::FreeForAll {
        Formation::Ring
    } else {
        Formation::Line
    };
    let names: Vec<Vec<String>> = sides
        .iter()
        .map(|s| s.iter().map(|n| (*n).to_string()).collect())
        .collect();
    (1..400)
        .map(|seed| {
            let setup = Setup::new(kind, &names, None, None, start, Clock::of_tempo(ff.tempo_bpm), seed);
            run(&setup.expect("a Stage Dive"), true)
        })
        .find(|m| m.t_ko.is_some())
        .expect("a K.O. within 400 seeds")
}

/// The music's pair is the first two different instruments in line-up order (Ruling 54): a Free For All with a
/// repeated instrument builds whatever its order (the flutes first, which a fight file cannot hold yet, is played
/// straight from the engine and scored under the file of the same instruments in another order), and a two-sided
/// mirror (both sides the one instrument) is refused in words.
#[test]
fn the_pair_is_the_first_two_instruments() {
    let (ff, flute_between) = with_sides(&sample("free_for_all"), &[&["FLUTE"], &["TUBA"], &["FLUTE"]], false);
    let flutes_first = engine_match(&ff, &[&["FLUTE"], &["FLUTE"], &["TUBA"]]);
    for (what, m) in [
        ("flute, tuba, flute", &flute_between),
        ("flute, flute, tuba", &flutes_first),
    ] {
        let sound = DiveSound::of(m).unwrap_or_else(|e| panic!("{what}: {e}"));
        assert_eq!(sound.show.names, ["FLUTE".to_string(), "TUBA".to_string()], "{what}");
        assert_eq!(sound.score.voices, ["FLUTE", "TUBA"], "{what}");
        let st = build_dive_soundtrack(m, &ff).unwrap_or_else(|e| panic!("{what}: {e}"));
        let levels = dive_levels(m, &ff, &st).expect("the levels");
        assert!(levels.over_band.iter().all(|(_, o)| o.is_some()), "{what}: {levels:?}");
    }
    let mirror = engine_match(&sample("squads"), &[&["FLUTE"; 3], &["FLUTE"; 3]]);
    let refused = DiveSound::of(&mirror).expect_err("a mirror").to_string();
    assert!(refused.contains("mirror") && refused.contains("FLUTE"), "{refused}");
}

/// The energy of the stem `x` over `[from, to)` seconds.
fn energy(x: &[[f64; 2]], from: f64, to: f64) -> f64 {
    let at = |t: f64| ((t * bf_sound::SRF).round().max(0.0) as usize).min(x.len());
    x[at(from)..at(to)].iter().map(|f| f[0] * f[0] + f[1] * f[1]).sum()
}

/// Every dive rings its glass on the effects bus where the viewer sees it land (design section 7, Ruling 58), up to half a
/// second after the grid's time for it, where the band rests and the K.O. is; the K.O. dive's too:
/// the K.O.'s tape stop is music only, so the K.O. dive's glass rings whole, as loud as the others', and nothing
/// before a landing rings like it.
#[test]
fn every_dive_rings_its_glass() {
    let mut late = 0;
    for name in ["squads", "free_for_all"] {
        let ff = sample(name);
        let m = fitted(&ff);
        let sound = DiveSound::of(&m).expect("the match's sound");
        let t_ko = sound.show.t_ko;
        let st = build_dive_soundtrack(&m, &ff).expect("the soundtrack");
        let fx = st.stems.get("fx").expect("an effects bus");
        let on_grid: Vec<f64> = sound.score.turns.iter().flat_map(|t| t.pops.iter().copied()).collect();
        let lands: Vec<f64> = landings(&m).iter().map(|l| l.2).collect();
        late += lands.iter().zip(&on_grid).filter(|(l, g)| *l - *g > 0.1).count();
        assert!(
            on_grid.iter().any(|&p| (p - t_ko).abs() < 1e-9),
            "{name}: the K.O. dive lands at the K.O. ({t_ko:.3}): {on_grid:?}"
        );
        // each glass: (what rings in the 0.3 s before it lands, its first 0.3 s, the 0.2 s after)
        let rings: Vec<(f64, f64, f64)> = lands
            .iter()
            .map(|&p| {
                (
                    energy(fx, p - 0.3, p),
                    energy(fx, p, p + 0.3),
                    energy(fx, p + 0.3, p + 0.5),
                )
            })
            .collect();
        let others: Vec<&(f64, f64, f64)> = lands
            .iter()
            .zip(&rings)
            .filter(|(p, _)| **p < t_ko)
            .map(|x| x.1)
            .collect();
        assert!(!others.is_empty(), "{name}: no dive before the K.O.");
        let quietest = others.iter().map(|r| r.1).fold(f64::INFINITY, f64::min);
        let shortest = others.iter().map(|r| r.2 / r.1).fold(f64::INFINITY, f64::min);
        for (&p, &(before, ring, tail)) in lands.iter().zip(&rings) {
            println!("{name}: a dive lands at {p:.3} s: before {before:.3e}, ring {ring:.3e}, tail {tail:.3e}");
            assert!(ring > 1e3 * before, "{name}: no glass where the dive at {p:.3} s lands");
            assert!(
                ring >= 0.25 * quietest,
                "{name}: the glass at {p:.3} s is faint: {ring:.3e}"
            );
            assert!(
                tail >= 0.5 * shortest * ring,
                "{name}: the glass at {p:.3} s is cut short"
            );
        }
    }
    assert!(late > 0, "no dive here is seen to land later than the grid has it");
}
