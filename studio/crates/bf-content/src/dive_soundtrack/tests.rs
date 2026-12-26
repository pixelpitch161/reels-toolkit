use std::sync::Arc;

use bf_dive::clock::Clock;
use bf_dive::lineup::Start;
use bf_dive::setup::Pick;
use bf_dive::stage::PLAIN;
use bf_sound::mix::Mix;
use bf_sound::music::Samples;
use bf_sound::music::dive::{self, Walk, bend_down};
use bf_sound::music::layers::{HAT, Instrument, KICK, LayerKind, LayeredBed, SNARE};
use bf_sound::music::player::part_note;
use bf_sound::music::written::{NoteKind, WrittenNote};
use bf_sound::traits::Bed;
use bf_sound::voice::engine2::play::{Play as Note, Technique};
use bf_sound::voice::engine2::synth_drums::{DRAG_LEAD, FLAM_LEAD};

use super::*;
use crate::composer2::idiom::sheet;

/// The loop join as the render's check measures it: the level step between the last and the first 20 ms, dB,
/// and whether the sound jumps where the video loops (a click).
fn loop_join(master: &[[f64; 2]]) -> (f64, bool) {
    let x: Vec<f64> = master.iter().map(|f| (f[0] + f[1]) / 2.0).collect();
    let n = (0.02 * bf_sound::SRF) as usize;
    let level = |s: &[f64]| {
        let ms = s.iter().map(|v| v * v).sum::<f64>() / s.len() as f64;
        20.0 * bf_core::dmath::log10(ms.sqrt() + 1e-9)
    };
    let step = (level(&x[x.len() - n..]) - level(&x[..n])).abs();
    let mut diffs: Vec<f64> = x[..bf_sound::SR].windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    diffs.sort_by(f64::total_cmp);
    let typical = diffs[diffs.len() / 2];
    let jump = (x[x.len() - 1] - x[0]).abs();
    (step, jump > 0.08f64.max(12.0 * typical))
}

/// An instrument whose every note is four samples of its MIDI note, whatever its length and strength: where
/// notes start, a bus's sample is the sum of their notes.
struct Midi;

impl Instrument for Midi {
    fn strike(&self, _: &MusicCtx, midi: i32, _: f64, _: f64) -> Samples {
        Ok(vec![f64::from(midi); 4])
    }
}

/// The big top's Composed band (its layers' kinds and ranges, its table, its groove's patterns and its 4 ms
/// push) on its own instruments, or with `midi` on [`Midi`] notes at gain 1, centred. Every layer plays on a bus
/// of its own name, so what each one plays is read off its bus.
fn big_top_by_layer(midi: bool) -> LayeredBed {
    use crate::themes::big_top::{BigTopClassic, layers};
    let mut band = layers::layers();
    for l in &mut band {
        l.bus = l.name;
        if midi {
            (l.inst, l.gain, l.pan) = (Arc::new(Midi), 1.0, 0.0);
        }
    }
    LayeredBed::new(Box::new(BigTopClassic::new()), band, layers::TABLE, Vec::new(), 1)
        .and_then(|bed| bed.with_groove(&layers::GROOVE))
        .expect("the big top's band")
}

/// The [`Midi`] notes that start on bus `bus` from `t0` up to `t1`: each start, seconds, and the sum of the
/// notes that start there.
fn onsets(mix: &Mix, bus: &str, t0: f64, t1: f64) -> Vec<(f64, i32)> {
    let Some(x) = mix.bus(bus) else {
        return Vec::new();
    };
    // a centred note's share in the left channel
    let unit = bf_core::dmath::cos(bf_core::dmath::PI / 4.0);
    let i0 = ((t0 * bf_sound::SRF).round() as usize).max(1);
    let i1 = ((t1 * bf_sound::SRF).round() as usize).min(x.len());
    (i0..i1)
        .filter(|&i| x[i][0] != 0.0 && x[i - 1][0] == 0.0)
        .map(|i| (i as f64 / bf_sound::SRF, (x[i][0] / unit).round() as i32))
        .collect()
}

/// The most the big top's groove moves a note, seconds, and a millisecond more.
fn layers_push() -> f64 {
    crate::themes::big_top::layers::GROOVE.push_ms / 1000.0 + 1e-3
}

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

/// The sample `name`'s music and look for the kind of fight `kind`, the sides `sides`, the theme `theme` and the tempo
/// `bpm` (its pair, `fighters`, the first two sides' first fighters, no roles, which name fighters, and no dials, which
/// are set for the sample's sides).
fn file(name: &str, kind: Kind, sides: &[Vec<String>], theme: &str, bpm: f64) -> FightFile {
    let mut ff = sample(name);
    ff.dive.kind = kind.word().to_string();
    ff.dive.sides = sides.to_vec();
    ff.dive.stage = PLAIN.to_string();
    ff.dive.squares.clear();
    ff.dive.start = start(kind).word().to_string();
    ff.dive.pace = 0.0;
    ff.dive.home.clear();
    ff.fighters = vec![sides[0][0].clone(), sides[1][0].clone()];
    ff.music.roles.clear();
    ff.music.theme = theme.to_string();
    ff.tempo_bpm = bpm;
    ff
}

/// How the fighters of a kind of fight line up here.
fn start(kind: Kind) -> Start {
    if kind == Kind::FreeForAll {
        Start::Apart
    } else {
        Start::Line
    }
}

/// The names of `sides` as the engine takes them.
fn named(sides: &[&[&str]]) -> Vec<Vec<String>> {
    let one = |s: &&[&str]| s.iter().map(|n| (*n).to_string()).collect();
    sides.iter().map(one).collect()
}

/// Any match will do.
fn any(_: &Match) -> bool {
    true
}

/// Whether two go out at the same moment in the match.
fn two_at_once(m: &Match) -> bool {
    m.outs.windows(2).any(|o| (o[0].beat - o[1].beat).abs() < 1e-9)
}

/// The first match from seed 1 that ends by K.O. and is as `wanted`, played straight from the engine.
fn played(kind: Kind, sides: &[Vec<String>], bpm: f64, wanted: fn(&Match) -> bool) -> Match {
    (1..400)
        .map(|seed| {
            let clock = Clock::of_tempo(bpm);
            let setup = Setup::new(kind, sides, Pick::Plain, start(kind), None, clock, seed);
            run(&setup.expect("a Stage Dive"))
        })
        .find(|m| m.ko().is_some() && wanted(m))
        .expect("one within 400 seeds")
}

/// A fight and the file its music is made under.
struct Fight {
    what: String,
    ff: FightFile,
    m: Match,
}

/// The first fight of `sides` at `bpm` that is as `wanted`, under the sample `name`'s music and the theme `theme`.
fn fight(name: &str, kind: Kind, sides: &[&[&str]], theme: &str, bpm: f64, wanted: fn(&Match) -> bool) -> Fight {
    let sides = named(sides);
    let m = played(kind, &sides, bpm, wanted);
    Fight {
        what: format!("{} at {bpm} bpm, seed {}", kind.word(), m.seed),
        ff: file(name, kind, &sides, theme, bpm),
        m,
    }
}

/// The engine's six kept matches (`bf-dive/tests/matches`) and four fights at 94, 118, 142 and 173 bpm, each in a theme
/// of its own. In the last one two go out at the same moment.
fn fights() -> Vec<Fight> {
    let kept = [
        (
            "duel",
            include_str!("../../../bf-dive/tests/matches/duel.json"),
            "duel",
            "stadium_rock",
        ),
        (
            "teams",
            include_str!("../../../bf-dive/tests/matches/teams.json"),
            "pairs",
            "mambo",
        ),
        (
            "squads",
            include_str!("../../../bf-dive/tests/matches/squads.json"),
            "squads",
            "synthwave",
        ),
        (
            "four",
            include_str!("../../../bf-dive/tests/matches/four.json"),
            "pairs",
            "big_top",
        ),
        (
            "free_for_all",
            include_str!("../../../bf-dive/tests/matches/free_for_all.json"),
            "free_for_all",
            "hot_jazz",
        ),
        (
            "six",
            include_str!("../../../bf-dive/tests/matches/six.json"),
            "free_for_all",
            "dark_drumline",
        ),
    ];
    let mut out: Vec<Fight> = kept
        .into_iter()
        .map(|(what, json, music, theme)| {
            let m: Match = serde_json::from_str(json).expect("a kept match");
            let names = |side: u8| m.of_side(side).map(|f| m.fighters[f].name.clone()).collect();
            let sides: Vec<Vec<String>> = (0..m.sides() as u8).map(names).collect();
            Fight {
                what: what.to_string(),
                ff: file(music, m.kind, &sides, theme, m.clock.bpm),
                m,
            }
        })
        .collect();
    let duel: &[&[&str]] = &[&["CONTRABASS"], &["TRUMPET"]];
    let pairs: &[&[&str]] = &[&["BASSOON", "VIOLIN"], &["TIMPANI", "SOPRANO SAX"]];
    let all: &[&[&str]] = &[&["PIANO"], &["SNARE DRUM"], &["OCTOBASS"], &["CLARINET"], &["ELECTRIC"]];
    let threes: &[&[&str]] = &[&["TROMBONE", "BASS DRUM", "UKULELE"], &["VIOLA", "FLUTE", "TUBA"]];
    out.push(fight("duel", Kind::Duel, duel, "dark_tango", 94.0, any));
    out.push(fight("pairs", Kind::Teams, pairs, "orchestral_drill", 118.0, any));
    out.push(fight("free_for_all", Kind::FreeForAll, all, "chiptune", 142.0, any));
    out.push(fight("squads", Kind::Teams, threes, "liquid_dnb", 173.0, two_at_once));
    out
}

/// An instrument's written part: its notes from the opening to the K.O., and its victory.
type Part = (Vec<WrittenNote>, Vec<WrittenNote>);

/// The music's reading of the fight `m` under `ff`, and what every instrument plays (no swing), in
/// [`DiveScore::voices`]' order.
fn written(ff: &FightFile, m: &Match) -> (DiveSound, Vec<Part>) {
    let sound = DiveSound::of(m).expect("the match's sound");
    let (mut build, _) = dive_context(&sound, ff).expect("the context");
    let theme = theme_of(ff).expect("the theme").name;
    composer2::dive::write_dive_turns(theme, &mut build.ctx, &sound.score, &|s| s).expect("the turns");
    let w = build.ctx.written.as_ref().expect("a written score");
    let part = |name: &String| {
        let part = w.parts.get(name).cloned().unwrap_or_default();
        (part.notes, part.solo)
    };
    let parts = sound.score.voices.iter().map(part).collect();
    (sound, parts)
}

/// When the note `n` strikes: a flam's and a drag's small strokes come a hair before it.
fn struck(n: &WrittenNote) -> f64 {
    n.t + match n.play.technique {
        Technique::Flam => FLAM_LEAD,
        Technique::Drag => DRAG_LEAD,
        _ => 0.0,
    }
}

/// The pitch the note `n` is heard at: a string bent up to it is plucked under it, a harmonic an octave under it.
fn pitch(n: &WrittenNote) -> i64 {
    let up = n.play.bend.filter(|b| b.at == 0.0).map_or(0.0, |b| b.cents / 100.0);
    let harmonic = if n.play.technique == Technique::Harmonic(2) {
        12.0
    } else {
        0.0
    };
    (n.play.midi + up + harmonic).round() as i64
}

/// Whether the note `n` strikes at `t` (one with small strokes may leave them out where there is no room for them).
fn strikes(n: &WrittenNote, t: f64) -> bool {
    (struck(n) - t).abs() < 1e-3 || (n.t - t).abs() < 1e-3
}

/// When the music, or the turn's own fighter, ends.
fn ends(sound: &DiveSound, turn: &DiveTurn) -> f64 {
    turn.out
        .map_or(sound.score.ko + 1e-3, |o| (o - 1e-3).min(sound.score.ko + 1e-3))
}

/// Every fighter can play its tune: a written note of each sounds, in the part's own sound where it has one (the SYNTH's
/// notes take the waveform of its level).
#[test]
fn every_fighter_plays_its_written_notes() {
    let names = crate::offered(Game::StageDive);
    let mut silent = Vec::new();
    for pair in names.chunks(2) {
        let other = pair.get(1).unwrap_or(&names[0]);
        let sides: &[&[&str]] = &[&[pair[0]], &[other]];
        let Fight { ff, m, .. } = fight("duel", Kind::Duel, sides, "dark_tango", 118.0, any);
        let sound = DiveSound::of(&m).expect("the match's sound");
        let (build, _) = dive_context(&sound, &ff).expect("its parts");
        let note = Note::plain(60.0, 0.3, 0.7);
        for part in &build.sounds {
            match part_note(&build.ctx, part.as_ref(), &note, 0.4, 5.0, false) {
                Ok((x, _)) if x.iter().any(|v| v.abs() > 1e-4) => {}
                Ok(_) => silent.push(format!("{}: silence", part.name(&build.ctx))),
                Err(e) => silent.push(e.to_string()),
            }
        }
    }
    assert!(silent.is_empty(), "{silent:#?}");
}

/// The parts read each fighter's level as boxing records it: 1, then 2 and 3 from the frames at which its LV2 and its LV3
/// are ready for the first time.
#[test]
fn the_recording_has_each_ones_level() {
    let Fight { m, .. } = &fights()[0];
    let sound = DiveSound::of(m).expect("the match's sound");
    let Some(Array::I64 { shape, data }) = sound.rec.arrays.get("LV") else {
        panic!("no levels");
    };
    let grid = &sound.show.grid;
    assert_eq!((shape[1], shape[0]), (2, data.len() / 2));
    let ready = |who: usize, slot| {
        let mut its = m.lights.iter().filter(|l| l.who == who && l.slot == slot && l.on);
        its.next().map_or(f64::INFINITY, |l| m.clock.at(l.beat))
    };
    assert!(ready(0, Slot::Lv2) < ready(0, Slot::Lv3) && ready(0, Slot::Lv3) < sound.show.t_ko);
    for (i, now) in data.chunks(2).enumerate() {
        let t = grid.t_fight + i as f64 / f64::from(grid.fps) + 1e-9;
        for (k, &level) in now.iter().enumerate() {
            let want = 1 + i64::from(t >= ready(k, Slot::Lv2)) + i64::from(t >= ready(k, Slot::Lv3));
            assert_eq!(level, want, "fighter {k} at {t} s");
        }
    }
}

/// The score has every turn that has a bar, on its big beat, with the fighter's steps as the record has them; none for a
/// missed turn; and everybody who goes out, two at once each with a note of its own.
#[test]
fn the_score_follows_the_record() {
    let mut at_once = 0;
    for Fight { what, m, .. } in fights() {
        let score = DiveSound::of(&m).unwrap_or_else(|e| panic!("{what}: {e}")).score;
        let played: Vec<&Turn> = m
            .turns
            .iter()
            .filter(|t| {
                m.log
                    .iter()
                    .any(|e| e.sn == t.sn && matches!(e.what, What::Turn { .. }))
            })
            .collect();
        assert_eq!(score.turns.len(), played.len(), "{what}");
        for (s, t) in score.turns.iter().zip(played) {
            let name = &m.fighters[t.who].name;
            assert!(
                (score.big_beat(s) - m.clock.at(t.hit())).abs() < 1e-9,
                "{what}: turn {}",
                t.sn
            );
            assert!(
                (score.start(s) - m.clock.at(t.start())).abs() < 1e-9,
                "{what}: turn {}",
                t.sn
            );
            assert_eq!(&score.voices[usize::from(s.voice)], name, "{what}: turn {}", t.sn);
            assert!(
                s.steps.len() >= usize::from(t.steps),
                "{what}: turn {} walks {}: {:?}",
                t.sn,
                t.steps,
                s.steps
            );
            let hits = m
                .log
                .iter()
                .any(|e| e.sn == t.sn && matches!(e.what, What::Strike { .. }));
            assert!(
                hits || s.force == Force::Nothing || s.out.is_some() || score.ko < score.big_beat(s),
                "{what}"
            );
        }
        assert!(
            score.turns.windows(2).all(|w| w[0].bar + 1 == w[1].bar),
            "{what}: a bar with no turn, or two"
        );
        assert_eq!(score.falls.len(), m.outs.len(), "{what}");
        for (i, a) in score.falls.iter().enumerate() {
            for b in &score.falls[i + 1..] {
                let same = (a.t - b.t).abs() < 1e-9;
                at_once += usize::from(same);
                assert!(
                    !same || a.voice != b.voice || a.nth != b.nth,
                    "{what}: two fall on one note"
                );
            }
        }
        assert_eq!(score.winners.iter().map(|w| u32::from(w.1)).sum::<u32>(), {
            let side = m.winner.expect("a winner");
            m.of_side(side).filter(|&f| m.hp[f] > 0).count() as u32
        });
    }
    assert!(at_once > 0, "nobody goes out together in any of the fights");
}

/// Every step and every hit on the big beat has a note of the fighter's own instrument on its very moment. Only what
/// comes quicker than the instrument can play goes without.
#[test]
fn every_step_and_hit_has_its_note() {
    let mut walked = 0;
    for Fight { what, ff, m } in fights() {
        let (sound, parts) = written(&ff, &m);
        let score = &sound.score;
        for turn in &score.turns {
            let notes = &parts[usize::from(turn.voice)].0;
            let name = &score.voices[usize::from(turn.voice)];
            let (big, end) = (score.big_beat(turn), ends(&sound, turn));
            let heard = |t: f64| notes.iter().any(|n| strikes(n, t));
            if turn.force >= Force::Plain && big < end {
                assert!(heard(big), "{what}: the {name}'s hit at {big:.3} s has no note");
            }
            let fastest = sheet(name).expect("its sheet").fastest.max(sound.show.grid.s16 * 1.05);
            for &s in turn.steps.iter().filter(|&&s| s < end) {
                let others = turn.steps.iter().chain(&turn.hits).chain([&big]);
                let quick = others.copied().any(|o| (o - s).abs() > 1e-6 && (o - s).abs() < fastest);
                assert!(quick || heard(s), "{what}: the {name}'s step at {s:.3} s has no note");
                walked += usize::from(heard(s));
            }
        }
    }
    assert!(walked > 300, "only {walked} steps have a note");
}

/// When the fighter of turn `t` is first heard: at its first step or hit, or as its pickup begins, a beat and a half
/// before its hit.
fn sets_off(score: &DiveScore, t: &DiveTurn) -> f64 {
    let big = score.big_beat(t);
    let first = t.steps.iter().chain(&t.hits).copied().fold(f64::INFINITY, f64::min);
    if first < big - 1e-3 {
        first
    } else {
        big - 1.5 * score.beat()
    }
}

/// Only the fighter whose turn it is plays the tune: from the moment a fighter sets off to the next one's every other
/// instrument is silent, but for a hit of its own that plays on (or a step after it, or a hit of something that it has
/// left on the stage).
#[test]
fn only_the_fighter_whose_turn_it_is_plays() {
    for Fight { what, ff, m } in fights() {
        let (sound, parts) = written(&ff, &m);
        let score = &sound.score;
        for (v, (notes, _)) in parts.iter().enumerate() {
            let mine = |t: &&DiveTurn| usize::from(t.voice) == v;
            for n in notes.iter().filter(|n| n.t >= score.bar - 0.07) {
                let on_turn = score.turns.iter().filter(mine).any(|t| {
                    let next = score.turns.iter().find(|o| o.bar > t.bar);
                    let to = next.map_or(f64::INFINITY, |o| sets_off(score, o));
                    (score.start(t) - 0.09..to - 1e-3).contains(&n.t)
                });
                let mut own = score
                    .turns
                    .iter()
                    .filter(mine)
                    .flat_map(|t| t.hits.iter().chain(&t.steps));
                let plays_on = own.any(|&t| strikes(n, t)) || score.booms.iter().any(|b| usize::from(b.1) == v);
                assert!(
                    on_turn || plays_on,
                    "{what}: the {} plays at {:.3} s",
                    score.voices[v],
                    n.t
                );
                assert!(
                    n.t <= score.ko + 1e-6,
                    "{what}: the {} plays after the K.O.",
                    score.voices[v]
                );
            }
        }
    }
}

/// No instrument plays over its tune's range, or quicker than it can, or more than four sixteenths in a row (six on the
/// way to a hit); and none plays the same bar twice.
#[test]
fn no_machine_gun_no_shrieking_no_bar_twice() {
    for Fight { what, ff, m } in fights() {
        let (sound, parts) = written(&ff, &m);
        let (score, s16) = (&sound.score, sound.show.grid.s16);
        for (name, (notes, _)) in score.voices.iter().zip(&parts) {
            let sheet = sheet(name).expect("its sheet");
            // the tune's own notes: not a chord under one, a grace note before it or a tremolo's strokes after it
            let mut before = (f64::NEG_INFINITY, 0.0);
            let tune: Vec<&WrittenNote> = notes
                .iter()
                .filter(|n| {
                    let again = n.t - before.0 < 0.6 * s16 && n.play.midi == before.1;
                    before = (n.t, n.play.midi);
                    n.kind != NoteKind::Chord && !again && on_grid(struck(n), &sound)
                })
                .collect();
            let top = notes.iter().map(|n| n.play.midi).fold(0.0, f64::max);
            let ceiling = sheet
                .kit()
                .map_or(sheet.tune.1, |k| k.fills.iter().copied().max().unwrap_or(sheet.tune.1));
            assert!(
                top <= f64::from(ceiling.max(sheet.tune.1)),
                "{what}: the {name} plays {top}"
            );
            let starts: Vec<f64> = tune.iter().map(|n| struck(n)).filter(|&t| t >= score.bar).collect();
            for w in starts.windows(8) {
                assert!(
                    w[7] - w[0] > 7.5 * s16,
                    "{what}: the {name} plays eight notes in a row: {w:.3?}"
                );
            }
        }
        let mut heard: Vec<(u8, Vec<(i64, i64)>)> = Vec::new();
        for turn in &score.turns {
            let (from, big) = (score.start(turn) - 0.03, score.big_beat(turn));
            // (what hits by itself from an earlier turn is not of this bar)
            let own = |n: &WrittenNote| turn.steps.iter().chain(&turn.hits).any(|&t| strikes(n, t));
            let line: Vec<(i64, i64)> = parts[usize::from(turn.voice)]
                .0
                .iter()
                .filter(|n| (from..big + 0.03).contains(&n.t) && on_grid(struck(n), &sound))
                .filter(|n| own(n) || !score.booms.iter().any(|b| strikes(n, b.0)))
                .map(|n| (((struck(n) - big) / s16).round() as i64, pitch(n)))
                .collect();
            let kit = sheet(&score.voices[usize::from(turn.voice)]).expect("its sheet").kit();
            if line.len() > 2 && kit.is_none() {
                let bar = (turn.voice, line);
                assert!(
                    !heard.contains(&bar),
                    "{what}: the bar to {big:.3} s is played twice: {bar:?}"
                );
                heard.push(bar);
            }
        }
    }
}

/// Whether `t` is on a sixteenth of the song, to a few milliseconds.
fn on_grid(t: f64, sound: &DiveSound) -> bool {
    let s = t / sound.show.grid.s16;
    (s - s.round()).abs() * sound.show.grid.s16 < 0.004
}

/// The last turns before the last knock-out are cooler, not busier and not higher: they have the bold ways of playing the
/// first ones have not, no more notes and no higher ones.
#[test]
fn the_last_turns_are_cooler_not_busier_or_higher() {
    let (mut early, mut late) = ((0.0, 0.0, 0.0, 0.0), (0.0, 0.0, 0.0, 0.0));
    for Fight { ff, m, .. } in fights() {
        let (sound, parts) = written(&ff, &m);
        let score = &sound.score;
        assert_eq!(score.turns.iter().filter(|t| t.cool).count(), COOL);
        for turn in &score.turns {
            let centre = f64::from(sheet(&score.voices[usize::from(turn.voice)]).expect("its sheet").centre);
            let span = score.start(turn) - 0.03..score.big_beat(turn) + 0.03;
            let notes = &parts[usize::from(turn.voice)].0;
            let sum = if turn.cool { &mut late } else { &mut early };
            for n in notes
                .iter()
                .filter(|n| span.contains(&n.t) && on_grid(struck(n), &sound))
            {
                sum.1 += 1.0;
                sum.2 += n.play.midi - centre;
                sum.3 += f64::from(u8::from(n.showy));
            }
            sum.0 += 1.0;
        }
    }
    let (busy, high, bold) = (
        |s: (f64, f64, f64, f64)| s.1 / s.0,
        |s: (f64, f64, f64, f64)| s.2 / s.1,
        |s: (f64, f64, f64, f64)| s.3 / s.1,
    );
    println!("notes a turn {:.2} then {:.2}", busy(early), busy(late));
    println!("semitones over the middle {:.2} then {:.2}", high(early), high(late));
    println!("bold notes {:.2} then {:.2}", bold(early), bold(late));
    assert!(busy(late) <= 1.1 * busy(early));
    assert!(high(late) <= high(early) + 0.5);
    assert!(bold(late) > 1.5 * bold(early));
}

/// `bed`'s part of the match `score`.
fn band(bed: &LayeredBed, ctx: &MusicCtx, score: &DiveScore) -> Mix {
    let mut mix = Mix::new(ctx.show.grid.dur + bf_sound::score::MIX_ROOM);
    bed.play_dive(ctx, &mut mix, score).expect("the band");
    mix
}

/// The band stops for a few of a match's hardest specials, from the start of the turn to its hit, only the hi-hat
/// counting; under some others only the drums and the bass play; and it is back on the very beat of every special's hit
/// with a kick and a snare. It rests a beat where somebody goes out.
#[test]
fn the_band_stops_for_a_special_and_is_back_on_its_hit() {
    let (mut stopped, mut specials) = (0, 0);
    for Fight { what, mut ff, m } in fights()
        .into_iter()
        .filter(|f| ["duel", "four", "six"].contains(&f.what.as_str()))
    {
        ff.music.theme = "big_top".into();
        let sound = DiveSound::of(&m).expect("the match's sound");
        let (build, _) = dive_context(&sound, &ff).expect("the context");
        let (score, beat) = (&sound.score, sound.show.grid.beat);
        let bed = big_top_by_layer(true);
        let mix = band(&bed, &build.ctx, score);
        let push = layers_push();
        let hit_at = |t: f64| {
            score
                .turns
                .iter()
                .flat_map(|x| x.hits.iter())
                .any(|h| (h - t).abs() < 1e-3)
        };
        let booms = |t: f64| score.booms.iter().any(|b| (b.0 - t).abs() < 1e-3);
        assert!(score.stops().len() + score.hushes().len() <= dive::STOPS);
        for (turn, walk) in (score.turns.iter().zip(score.walks()))
            .filter(|(t, _)| t.force >= Force::Strong && score.big_beat(t) <= score.ko)
        {
            specials += 1;
            stopped += usize::from(matches!(walk, Walk::Stops | Walk::Hushes));
            let (from, big) = (score.start(turn), score.big_beat(turn));
            for (name, kind) in bed.layer_kinds() {
                for (t, notes) in onsets(&mix, name, from + push, big - push) {
                    let counts = match walk {
                        Walk::PlaysOn => true,
                        Walk::Thins => matches!(kind, LayerKind::Drums | LayerKind::Perc | LayerKind::Bass),
                        Walk::Stops => name == "drums" && notes == HAT,
                        Walk::Hushes => t < big - beat + 1e-3 || (name == "drums" && notes == HAT),
                    };
                    assert!(
                        counts || hit_at(t) || booms(t),
                        "{what}: the {name} plays {notes} at {t:.3} s, in the stop from {from:.3} to {big:.3} s"
                    );
                }
            }
            let crash = onsets(&mix, "drums", big - 1e-3, big + 1e-3);
            assert!(
                crash.iter().any(|n| n.1 >= KICK + SNARE),
                "{what}: no hit at {big:.3} s: {crash:?}"
            );
        }
        for f in score.falls.iter().filter(|f| f.t < score.ko - beat) {
            let (from, to) = (f.t + beat / 4.0 + push, f.t + beat - push);
            for (name, _) in bed.layer_kinds() {
                for (t, notes) in onsets(&mix, name, from, to) {
                    let counts = name == "drums" && notes == HAT;
                    assert!(
                        counts || hit_at(t) || booms(t),
                        "{what}: the {name} plays in the rest at {t:.3} s"
                    );
                }
            }
        }
    }
    assert!(specials >= 10, "only {specials} specials");
    assert!(
        (1..=specials / 2).contains(&stopped),
        "{stopped} stops for {specials} specials"
    );
}

/// Whether each instrument of `m` stands where boxing's master aims it over the band: within 1.5 dB of its own aim,
/// [`polish::OVER_BAND`] less [`polish::MEET`] of what its lows add on full-range speakers ([`heard::low_lift`]), so a
/// low instrument such as a tuba aims lower, as in boxing. A drum kit is nothing but hits, the peaks that the limiter at the
/// very end presses, and stands there too. Each instrument's figure and its aim are printed.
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
        println!("{name}: {over:.1} dB over the band, its aim {target:.1}");
        assert!(
            (over - target).abs() <= 1.5,
            "{name}: {over:.1} dB over the band, its place {target:.1}: {levels:?}"
        );
    }
}

/// Two whole soundtracks, three against three and a Free For All of six: -14 LUFS, every instrument within 1.5 dB of
/// boxing's aim for it over the band ([`stands_over_band`]), no click where the video loops; and the same match gives the
/// same samples.
#[test]
fn dive_soundtrack_levels() {
    for Fight { what, ff, m } in fights()
        .into_iter()
        .filter(|f| ["squads", "six"].contains(&f.what.as_str()))
    {
        let st = build_dive_soundtrack(&m, &ff).expect("the soundtrack");
        assert_eq!(st.master.len(), bf_sound::NA);
        let levels = dive_levels(&m, &ff, &st).expect("the levels");
        println!("{what}: {:.2} LUFS", levels.lufs);
        assert!((levels.lufs + 14.0).abs() <= 0.1, "{what}: {levels:?}");
        stands_over_band(&m, &ff, &st, &levels);
        let (_, click) = loop_join(&st.master);
        assert!(!click, "{what}: a click where the video loops");
        if what == "squads" {
            assert_eq!(build_dive_soundtrack(&m, &ff).expect("again").master, st.master);
        }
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

/// Two sides' opening follows the line-up card: each fighter's note in the card's order, one each, then VS by every
/// instrument on sixteenth 6 and the coin by the starter's instrument on sixteenth 8 as it lands. Up to six fighters the
/// notes are on eighths or sixteenths; eight are spread evenly over the six sixteenths before VS, none of them on VS.
#[test]
fn opening_follows_the_card() {
    use composer2::dive::{COIN_AT, VS_AT};
    for (what, n) in [("1 v 1", 1), ("3 v 3", 3), ("4 v 4", 4)] {
        let sides = [vec!["FLUTE"; n], vec!["EUPHONIUM"; n]];
        let kind = if n == 1 { Kind::Duel } else { Kind::Teams };
        let Fight { ff, m, .. } = fight("squads", kind, &[&sides[0], &sides[1]], "synthwave", 118.0, any);
        let (sound, parts) = written(&ff, &m);
        let lineup = &sound.score.lineup;
        assert_eq!(lineup[0].0, m.order[0], "{what}: the side that starts plays first");
        let gap = match lineup.len() {
            0..=3 => 2.0,
            4..=6 => 1.0,
            n => VS_AT as f64 / n as f64,
        };
        let mut want: Vec<(f64, usize)> = lineup
            .iter()
            .enumerate()
            .map(|(i, f)| (i as f64 * gap, usize::from(f.1)))
            .collect();
        assert!(want.iter().all(|w| w.0 < VS_AT as f64), "{what}: {want:?}");
        want.extend((0..parts.len()).map(|v| (VS_AT as f64, v)));
        want.push((COIN_AT as f64, usize::from(lineup[0].1)));
        same_opening(&opening_notes(&sound, &parts), &want, what);
    }
}

/// A Free For All's opening is its card's numbered list: every fighter's note in turn order, one each, from the card's
/// first frame (eighths for three fighters, sixteenths for four or more), and no VS and no coin, which its card does not
/// show. A repeated instrument plays a note for each of its fighters.
#[test]
fn free_for_all_opening_in_turn_order() {
    let four: &[&[&str]] = &[&["FLUTE"], &["TRUMPET"], &["VIOLIN"], &["TUBA"]];
    for sides in [four, &[&["FLUTE"], &["TUBA"], &["FLUTE"]]] {
        let Fight { what, ff, m } = fight("free_for_all", Kind::FreeForAll, sides, "dark_drumline", 126.0, any);
        let (sound, parts) = written(&ff, &m);
        // the card's list: each side in turn order, its fighter's instrument
        let card: Vec<usize> = m
            .order
            .iter()
            .map(|&s| {
                let f = m.of_side(s).next().expect("the side's fighter");
                let name = &m.fighters[f].name;
                sound
                    .score
                    .voices
                    .iter()
                    .position(|v| v == name)
                    .expect("its instrument")
            })
            .collect();
        let gap = if card.len() <= 3 { 2.0 } else { 1.0 };
        let want: Vec<(f64, usize)> = card.iter().enumerate().map(|(i, &v)| (i as f64 * gap, v)).collect();
        same_opening(&opening_notes(&sound, &parts), &want, &what);
    }
}

/// The music's pair is the first two different instruments in line-up order: a Free For All with a repeated instrument
/// builds whatever its order, and a two-sided mirror (both sides the one instrument) is refused in words.
#[test]
fn the_pair_is_the_first_two_instruments() {
    let sides = named(&[&["FLUTE"], &["FLUTE"], &["TUBA"]]);
    let m = played(Kind::FreeForAll, &sides, 126.0, any);
    let sound = DiveSound::of(&m).expect("the match's sound");
    assert_eq!(sound.show.names, ["FLUTE".to_string(), "TUBA".to_string()]);
    assert_eq!(sound.score.voices, ["FLUTE", "TUBA"]);
    // (a fight file's first two fighters differ: the same three in another order)
    let ff = file(
        "free_for_all",
        Kind::FreeForAll,
        &named(&[&["FLUTE"], &["TUBA"], &["FLUTE"]]),
        "synthwave",
        126.0,
    );
    let (_, parts) = written(&ff, &m);
    assert!(parts.iter().all(|p| p.0.len() > 10), "an instrument hardly plays");
    let mirror = played(Kind::Teams, &named(&[&["FLUTE"; 3], &["FLUTE"; 3]]), 118.0, any);
    let refused = DiveSound::of(&mirror).expect_err("a mirror").to_string();
    assert!(refused.contains("mirror") && refused.contains("FLUTE"), "{refused}");
}

/// The victory is the winners' who still stand: two bars, by nobody who went out, the one who landed the last hit first.
#[test]
fn the_winners_still_standing_play_the_victory() {
    for Fight { what, ff, m } in fights() {
        let (sound, parts) = written(&ff, &m);
        let score = &sound.score;
        let (from, to) = (
            score.victory as f64 * score.bar,
            (score.victory + (VICTORY.0 as usize)) as f64 * score.bar,
        );
        let (ko, dur) = (score.ko, sound.show.grid.dur);
        assert!(
            from >= ko - 1e-6,
            "{what}: the victory at {from:.3} s starts before the K.O. at {ko:.3} s"
        );
        if ko <= bf_core::turns::KO_WINDOW.1 {
            assert!(
                from >= ko + score.bar / 2.0 - 1e-6 && to <= dur + 1e-6,
                "{what}: K.O. {ko:.3} s, victory {from:.3} s"
            );
        }
        let side = m.winner.expect("a winner");
        for (name, (_, solo)) in score.voices.iter().zip(&parts) {
            let stands = m.of_side(side).any(|f| m.hp[f] > 0 && &m.fighters[f].name == name);
            assert_eq!(stands, !solo.is_empty(), "{what}: the {name}");
            assert!(
                solo.iter().all(|n| (from - 0.1..to).contains(&n.t)),
                "{what}: the {name}'s victory"
            );
        }
        let by = m.ko().map(|o| o.by).filter(|&f| m.side(f) == side && m.hp[f] > 0);
        if let (Some(f), Some(first)) = (by, score.winners.first()) {
            assert_eq!(score.voices[usize::from(first.0)], m.fighters[f].name, "{what}");
        }
    }
}

/// The energy of the stem `x` over `[from, to)` seconds.
fn energy(x: &[[f64; 2]], from: f64, to: f64) -> f64 {
    let at = |t: f64| ((t * bf_sound::SRF).round().max(0.0) as usize).min(x.len());
    x[at(from)..at(to)].iter().map(|f| f[0] * f[0] + f[1] * f[1]).sum()
}

/// Whoever goes out plays one note that bends down an octave until the crowd catches it, with glass where it lands, the
/// last one's over the tape stop too; and a 440 Hz note bent so is at 220 Hz as it lands.
#[test]
fn everybody_who_goes_out_falls_an_octave() {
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
    assert!((hz(0.0) - 440.0).abs() < 60.0, "{} Hz as it goes out", hz(0.0));
    assert!((hz(fall) - 220.0).abs() < 60.0, "{} Hz as it lands", hz(fall));

    let four = fights().into_iter().find(|f| f.what == "four").expect("the kept match");
    let (ff, m) = (four.ff, four.m);
    let sound = DiveSound::of(&m).expect("the match's sound");
    let st = build_dive_soundtrack(&m, &ff).expect("the soundtrack");
    let fx = st.stems.get("fx").expect("an effects bus");
    let buses = dive_buses(&m, &ff).expect("the buses");
    let mut last = f64::NEG_INFINITY;
    for f in &sound.score.falls {
        // (where the glass of somebody who landed just before still rings, the new one is far louder as it starts)
        let (near, times) = if f.land - last < 0.3 {
            (0.02, 10.0)
        } else {
            (0.3, 100.0)
        };
        last = f.land;
        let (before, ring) = (energy(fx, f.land - near, f.land), energy(fx, f.land, f.land + near));
        assert!(
            ring > times * before,
            "no glass at {:.3} s: {before:.3e} then {ring:.3e}",
            f.land
        );
        let bus = &buses[usize::from(f.voice)].1;
        let own = energy(&st.stems[bus], f.t, f.land);
        assert!(own > 0.0, "{bus} plays nothing as it falls at {:.3} s", f.t);
    }
    // the tape has stopped by then: of the instruments only the last one's note is left, and the end of the hall
    let last = sound.score.falls.last().expect("the last knock-out");
    let (from, to) = (last.land - 0.1, last.land);
    let heard = |voice: usize| energy(&st.stems[&buses[voice].1], from, to);
    let note = heard(usize::from(last.voice));
    for (v, (name, _)) in buses.iter().enumerate() {
        let falls = sound
            .score
            .falls
            .iter()
            .any(|f| f.land > from && usize::from(f.voice) == v);
        assert!(
            falls || heard(v) < 0.01 * note,
            "the {name} just before the last one lands: {:.3e} beside {note:.3e}",
            heard(v)
        );
    }
}
