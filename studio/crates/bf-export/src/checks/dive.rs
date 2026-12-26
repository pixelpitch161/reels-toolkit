//! Stage Dive's own checks (design `docs/studio/2026-12-23-stage-dive-full-health-design.md` section 9): the match's
//! record against what is drawn of it (the director's [`Cues`]) and what is played of it (the music's [`DiveScore`]), and
//! its soundtrack's [`DiveLevels`]. Every one gives a [`CheckResult`]; the render job notes a failed one and goes on
//! ([`super::never_stop`]).
//!
//! | Check (`name`) | Passes when |
//! | --- | --- |
//! | `hits_on_beat` | every turn's steps and hits are on the beat grid, and are drawn and played there ([`hits_on_beat`]) |
//! | `ko_in_window` | the last knock-out lands inside [`KO_WINDOW`] ([`ko_in_window`]) |
//! | `same_ending` | whoever goes out and whoever wins is the same in the fight and in the picture ([`same_ending`]) |
//! | `loudness` | the soundtrack is at [`loud::TARGET`] LUFS, within [`loud::WITHIN`] ([`dive_loudness`]) |
//! | `levels` | each instrument stands within [`LEVEL_WITHIN`] dB of its place over the band ([`dive_band_levels`]) |

use bf_content::dive_soundtrack::dive_buses;
use bf_content::{ContentError, DiveLevels, DiveSound};
use bf_core::fightfile::FightFile;
use bf_dive::clock::{KO_WINDOW, hit_beat};
use bf_dive::record::{Cause, How, Match, Play, Turn, What};
use bf_picture::dive::cue::Cues;
use bf_sound::heard;
use bf_sound::master::Soundtrack;
use bf_sound::music::dive::{DiveScore, DiveTurn};
use bf_sound::polish::{self, loud};

use super::CheckResult;

/// How far a time may be from the grid, in seconds: 1 ms.
pub const GRID_TOLERANCE: f64 = 0.001;

/// How far a step may be seen to land from the grid, in seconds: less than a frame.
const SEEN: f64 = 0.01;

/// How far `beats` are from the nearest note that a step or a hit may fall on: a thirty-second note, or one of a triplet or
/// a sextuplet.
fn off_the_notes(beats: f64) -> f64 {
    let near = |parts: f64| ((beats * parts).round() / parts - beats).abs();
    near(8.0).min(near(6.0))
}

/// Whether an instrument plays `what`, or something is shown just as one plays: every step, blow and knock-out. The ways
/// somebody is taken and what is told to the drawings have times of their own.
fn is_heard(what: &What) -> bool {
    match what {
        What::Move { how, .. } => *how != How::Own,
        What::Comes { .. } | What::Does { .. } | What::Goes { .. } => false,
        _ => true,
    }
}

/// How far an instrument may stand from its place over the band, in dB (as boxing's master holds it).
pub const LEVEL_WITHIN: f64 = 1.5;

/// Whether `a` and `b` are the same time, within [`GRID_TOLERANCE`].
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= GRID_TOLERANCE
}

/// Whether `t` is one of `times`.
fn among(t: f64, times: &[f64]) -> bool {
    times.iter().any(|&x| same(x, t))
}

/// The first thing of turn `turn` that is off the beat, or not drawn (its act among the `cues`) or not played (`tune`)
/// where it is, in a sentence; `None` when all of it is where it belongs.
fn off_beat(m: &Match, turn: &Turn, tune: &DiveTurn, cues: &Cues) -> Option<String> {
    let (n, big) = (turn.sn, m.clock.t_hit(turn.n));
    let at = |t: f64| format!("{t:.3} s");
    let Some(act) = cues.acts.iter().find(|a| a.sn == n) else {
        // (somebody who can neither walk nor hit just stands there)
        let stands = turn.steps == 0 && !matches!(turn.play, Play::Move(_));
        return (!stands).then(|| format!("turn {n} isn't drawn"));
    };
    let heard = tune.bar as f64 * m.clock.bar;
    if !same(act.t_one, big) || !same(heard, big) {
        return Some(format!(
            "turn {n}'s big beat is at {}, drawn at {} and played at {}",
            at(big),
            at(act.t_one),
            at(heard)
        ));
    }
    // (somebody who is still being hit sets off a little later than the fight has it, and its notes with it)
    for (i, step) in act.steps.iter().enumerate() {
        let t = step.t.1;
        let late = m.clock.at(off_the_notes(m.clock.beat_of(t) - hit_beat(turn.n)));
        if late > SEEN || !tune.steps.get(i).is_some_and(|&heard| same(heard, t)) {
            return Some(format!(
                "a step of turn {n} at {} isn't on the beat and played there",
                at(t)
            ));
        }
    }
    for e in m.log.iter().filter(|e| e.sn == turn.sn) {
        let t = m.clock.at(e.beat);
        if is_heard(&e.what) && m.clock.at(off_the_notes(e.beat - hit_beat(turn.n))) > GRID_TOLERANCE {
            return Some(format!("something in turn {n} happens at {}, off the beat grid", at(t)));
        }
        match e.what {
            What::Strike { .. } if !same(t, big) => {
                return Some(format!(
                    "turn {n} strikes at {}, not on its big beat ({})",
                    at(t),
                    at(big)
                ));
            }
            What::Hurt { by, from, .. }
                if by == turn.who
                    && from == Cause::Hit
                    && (!act.does.iter().any(|h| same(h.t, t)) || !among(t, &tune.hits)) =>
            {
                return Some(format!("a hit of turn {n} at {} isn't drawn and played there", at(t)));
            }
            _ => {}
        }
    }
    None
}

/// Everything of `m` on the beat, from its own times within [`GRID_TOLERANCE`]: every turn's hit on its big beat, and all
/// steps and blows in it on a thirty-second note of its bar or on one of a triplet; every step drawn by `cues` on such a note
/// too and played by `score` just then; and every hit drawn and played at the time the fight has it.
///
/// Numbers: `turns` (those that have a bar), `steps`, `hits`, and `off` (the turns with something off).
pub fn hits_on_beat(m: &Match, cues: &Cues, score: &DiveScore) -> CheckResult {
    const NAME: &str = "hits_on_beat";
    let turns: Vec<&Turn> = (m.turns.iter())
        .filter(|t| {
            m.log
                .iter()
                .any(|e| e.sn == t.sn && matches!(e.what, What::Turn { .. }))
        })
        .collect();
    let (steps, hits) = (score.turns.iter()).fold((0, 0), |n, t| (n.0 + t.steps.len(), n.1 + t.hits.len()));
    let mut off: Vec<String> = Vec::new();
    if score.turns.len() != turns.len() {
        off.push(format!(
            "the music plays {} of the fight's {} turns",
            score.turns.len(),
            turns.len()
        ));
    } else {
        let all = turns.iter().zip(&score.turns);
        off.extend(all.filter_map(|(turn, tune)| off_beat(m, turn, tune, cues)));
    }
    let numbers = [
        ("turns", turns.len() as f64),
        ("steps", steps as f64),
        ("hits", hits as f64),
        ("off", off.len() as f64),
    ];
    let summary = match off.first() {
        None => format!(
            "On the beat: every step and hit of the {} turns ({steps} steps, {hits} hits) is on the beat, in the picture \
             and in the music.",
            turns.len()
        ),
        Some(first) => format!(
            "On the beat: {first}{}; this is a fault in the app, not in your fight.",
            match off.len() {
                1 => String::new(),
                k => format!(" (and {} more turns are off)", k - 1),
            }
        ),
    };
    CheckResult::new(NAME, off.is_empty(), summary, &numbers)
}

/// The last knock-out of `m` ([`Match::t_ko`]) lands inside [`KO_WINDOW`], 0:49 to 0:53 (both ends in).
///
/// Numbers: `t_ko` (seconds), when there is a K.O.
pub fn ko_in_window(m: &Match) -> CheckResult {
    const NAME: &str = "ko_in_window";
    let (from, to) = KO_WINDOW;
    let Some(t) = m.t_ko() else {
        return CheckResult::failed(
            NAME,
            format!(
                "K.O. in the window: nobody wins this fight, so it has no ending between {from:.0} and {to:.0} s; choose \
                 another seed (ballfight search lists seeds that fit)."
            ),
        );
    };
    let pass = (from..=to).contains(&t);
    let summary = if pass {
        format!("K.O. in the window: the last knock-out lands at {t:.2} s, inside {from:.0} to {to:.0} s.")
    } else {
        format!(
            "K.O. in the window: the last knock-out lands at {t:.2} s, outside {from:.0} to {to:.0} s; choose another seed \
             (ballfight search lists seeds that fit)."
        )
    };
    CheckResult::new(NAME, pass, summary, &[("t_ko", t)])
}

/// The fight `m` and its picture `cues` end the same way: the same fighters go into the crowd, each within a beat of when
/// the fight has it (a wave gets to one after the other), and the same side is left, with somebody standing.
///
/// Numbers: `outs` (how many go out) and `standing` (how many of the winners stand at the end).
pub fn same_ending(m: &Match, cues: &Cues) -> CheckResult {
    const NAME: &str = "same_ending";
    let gone = |f: usize| m.hp.get(f) == Some(&0);
    let seen = |who: usize, beat: f64| {
        let late = cues.out(who).map(|o| m.clock.beat_of(o.t) - beat);
        late.is_some_and(|late| (-0.01..=1.0).contains(&late))
    };
    let standing = m.winner.map_or(0, |side| m.of_side(side).filter(|&f| !gone(f)).count());
    let pass = cues.outs.len() == m.outs.len()
        && m.outs.iter().all(|o| gone(o.who) && seen(o.who, o.beat))
        && m.winner == cues.winner
        && standing > 0;
    let summary = if pass {
        format!(
            "The ending: the picture shows the same {} going out as the fight, and {standing} left standing.",
            m.outs.len()
        )
    } else {
        "The ending: the picture doesn't end as the fight does; this is a fault in the app, not in your fight."
            .to_string()
    };
    CheckResult::new(
        NAME,
        pass,
        summary,
        &[("outs", m.outs.len() as f64), ("standing", standing as f64)],
    )
}

/// The soundtrack's integrated loudness ([`DiveLevels::lufs`]) is [`loud::TARGET`] LUFS within [`loud::WITHIN`].
///
/// Numbers: `lufs`.
pub fn dive_loudness(levels: &DiveLevels) -> CheckResult {
    const NAME: &str = "loudness";
    let lufs = levels.lufs;
    let pass = (lufs - loud::TARGET).abs() <= loud::WITHIN;
    let summary = if pass {
        format!(
            "Loudness: the soundtrack is at {lufs:.1} LUFS, within {:.1} of the series' {:.0}.",
            loud::WITHIN,
            loud::TARGET
        )
    } else {
        format!(
            "Loudness: the soundtrack is at {lufs:.1} LUFS, more than {:.1} from the series' {:.0}; this is a fault \
             in the app, not in your fight.",
            loud::WITHIN,
            loud::TARGET
        )
    };
    CheckResult::new(NAME, pass, summary, &[("lufs", lufs)])
}

/// Each instrument's place over the band from the first turn to the K.O., in dB, in [`DiveLevels::over_band`]'s
/// order: [`polish::OVER_BAND`] less [`polish::MEET`] of what its lows add on full-range speakers
/// ([`heard::low_lift`]), as boxing's master aims a fighter (so a tuba aims a little lower than a trumpet).
///
/// # Errors
/// As [`dive_buses`]; or the match has no K.O.
pub fn over_band_aims(m: &Match, ff: &FightFile, st: &Soundtrack) -> Result<Vec<f64>, ContentError> {
    let buses = dive_buses(m, ff)?;
    let show = DiveSound::of(m)?.show;
    let (from, to) = (show.grid.t_fight, show.t_ko);
    Ok(buses
        .iter()
        .map(|(_, bus)| {
            let lift = st
                .stems
                .get(bus)
                .and_then(|x| heard::low_lift(x, from, to))
                .unwrap_or(0.0);
            polish::OVER_BAND - polish::MEET * lift.max(0.0)
        })
        .collect())
}

/// Each instrument stands within [`LEVEL_WITHIN`] dB of its place over the band (`aims`, from
/// [`over_band_aims`]): [`DiveLevels::over_band`] from the first turn to the K.O.
///
/// Numbers: each instrument's `over_<NAME>` (dB over the band) and `worst_off` (dB from its place, the largest).
pub fn dive_band_levels(levels: &DiveLevels, aims: &[f64]) -> CheckResult {
    const NAME: &str = "levels";
    let mut numbers: Vec<(String, f64)> = Vec::new();
    let mut worst: Option<(&str, f64, f64)> = None;
    let mut silent: Option<&str> = None;
    for ((name, over), aim) in levels.over_band.iter().zip(aims) {
        match over {
            None => {
                silent.get_or_insert(name);
            }
            Some(over) => {
                numbers.push((format!("over_{name}"), *over));
                if worst.is_none_or(|w| (over - aim).abs() > (w.1 - w.2).abs()) {
                    worst = Some((name, *over, *aim));
                }
            }
        }
    }
    let worst_off = worst.map_or(0.0, |(_, over, aim)| (over - aim).abs());
    numbers.push(("worst_off".into(), worst_off));
    let numbers: Vec<(&str, f64)> = numbers.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    let n = levels.over_band.len();
    if let Some(name) = silent {
        let summary = format!(
            "Levels: the {name} is never heard over the band between the first turn and the K.O.; this is a fault \
             in the app, not in your fight."
        );
        return CheckResult::new(NAME, false, summary, &numbers);
    }
    if levels.over_band.len() != aims.len() || n == 0 {
        return CheckResult::failed(
            NAME,
            "Levels: the instruments could not be measured over the band; this is a fault in the app, not in your \
             fight."
                .into(),
        );
    }
    let pass = worst_off <= LEVEL_WITHIN;
    let summary = match worst {
        Some((name, over, aim)) if !pass => format!(
            "Levels: the {name} stands {over:.1} dB over the band, more than {LEVEL_WITHIN:.1} dB from its place \
             ({aim:.1} dB); this is a fault in the app, not in your fight."
        ),
        _ => format!(
            "Levels: each of the {n} instruments stands within {worst_off:.1} dB of its place over the band (about \
             {:.0} dB, a little less for a low one).",
            polish::OVER_BAND
        ),
    };
    CheckResult::new(NAME, pass, summary, &numbers)
}

#[cfg(test)]
mod tests {
    use bf_core::rng::Generator;
    use bf_dive::clock::Clock;
    use bf_dive::kit::KITS;
    use bf_dive::lineup::{Kind, Start};
    use bf_dive::play::run;
    use bf_dive::setup::{Pick, Setup};
    use bf_dive::stage::READY;
    use bf_picture::dive::director::direct;
    use bf_picture::dive::geo::Geo;

    use super::*;

    const SAMPLES: [&str; 4] = [
        include_str!("../../../../fights/dive/flutes_vs_euphoniums.toml"),
        include_str!("../../../../fights/dive/pairs.toml"),
        include_str!("../../../../fights/dive/trumpet_vs_tuba_duel.toml"),
        include_str!("../../../../fights/dive/free_for_all.toml"),
    ];

    /// The sample `i`'s fight of `seed`, with what is drawn and what is played of it.
    fn played(i: usize, seed: u64) -> (Match, Cues, Option<DiveScore>) {
        let ff = FightFile::parse(SAMPLES[i]).expect("the sample");
        let m = run(&Setup::from_fight_file(&ff, seed).expect("a Stage Dive"));
        let cues = direct(&m, &Geo::of(&m.stage), &[]);
        let score = DiveSound::of(&m).ok().map(|s| s.score);
        (m, cues, score)
    }

    /// Whatever is fought is on the beat, in the picture and in the music, and ends the same way in the picture.
    #[test]
    fn every_fight_is_on_the_beat() {
        let mut won = 0;
        for i in 0..SAMPLES.len() {
            for seed in 0..60 {
                let (m, cues, score) = played(i, seed);
                let Some(score) = score else { continue };
                let r = hits_on_beat(&m, &cues, &score);
                assert!(r.pass, "sample {i} seed {seed}: {}", r.summary);
                assert_eq!(r.numbers["off"], 0.0);
                let r = same_ending(&m, &cues);
                assert!(r.pass, "sample {i} seed {seed}: {}", r.summary);
                won += 1;
            }
        }
        assert!(won > 120, "{won} fights are won");
    }

    /// The kinds of fight: how many sides, and how many fighters on each.
    const KINDS: [(Kind, usize, usize); 6] = [
        (Kind::Duel, 2, 1),
        (Kind::Teams, 2, 2),
        (Kind::Teams, 2, 3),
        (Kind::Teams, 2, 4),
        (Kind::FreeForAll, 4, 1),
        (Kind::FreeForAll, 6, 1),
    ];

    /// Fight number `n`: its kind, its fighters, its stage and its tempo by the dice. None when the stage has no room for them.
    fn by_the_dice(n: u64) -> Option<Match> {
        let mut rng = Generator::new(n);
        let mut one_of = |n: usize| ((rng.random() * n as f64) as usize).min(n - 1);
        let (kind, sides, each) = KINDS[one_of(KINDS.len())];
        let ready = READY.get(one_of(READY.len() + 1));
        let clock = Clock::of_tempo(94.0 + one_of(80) as f64);
        let mut left: Vec<&str> = KITS.iter().map(|k| k.key).collect();
        let mut side = || (0..each).map(|_| left.remove(one_of(left.len())).to_string()).collect();
        let names: Vec<Vec<String>> = (0..sides).map(|_| side()).collect();
        let pick = ready.map_or(Pick::Plain, |r| Pick::Ready(r.key));
        let setup = Setup::new(kind, &names, pick, Start::usual(kind), None, clock, n);
        Some(run(&setup.ok()?))
    }

    /// The same for everybody against everybody: what one move does to another is more than anybody thinks of.
    ///
    /// `DIVE_BEAT_ANY=1000..9000 cargo test --release -p bf-export -- any_fight` goes through those fights (about forty a
    /// second); without it there are only a few.
    #[test]
    fn any_fight_is_on_the_beat() {
        let asked = std::env::var("DIVE_BEAT_ANY").unwrap_or("0..200".to_string());
        let (from, to) = asked.split_once("..").expect("from..to");
        let (from, to): (u64, u64) = (from.parse().expect("a number"), to.parse().expect("a number"));
        let mut off = Vec::new();
        for n in from..to {
            let Some(m) = by_the_dice(n) else { continue };
            // (nobody wins every fight)
            let Ok(sound) = DiveSound::of(&m) else { continue };
            let cues = direct(&m, &Geo::of(&m.stage), &[]);
            let checks = [hits_on_beat(&m, &cues, &sound.score), same_ending(&m, &cues)];
            off.extend((checks.iter().filter(|r| !r.pass)).map(|r| format!("fight {n}: {}", r.summary)));
        }
        assert!(off.is_empty(), "{}", off.join("\n"));
    }

    #[test]
    fn a_hit_off_the_beat_fails() {
        let (m, cues, score) = (0..99).map(|s| played(0, s)).find(|p| p.2.is_some()).expect("a fight");
        let score = score.expect("a score");

        // (one thirty-second and a half late)
        let mut late = m.clone();
        let hit = |e: &&mut bf_dive::record::Event| matches!(e.what, What::Hurt { .. });
        late.log.iter_mut().find(hit).expect("a hit").beat += 0.19;
        let r = hits_on_beat(&late, &cues, &score);
        assert!(!r.pass && r.summary.contains("off the beat grid"), "{}", r.summary);

        // the picture strikes a tenth of a second late
        let mut slow = cues.clone();
        slow.acts[3].t_one += 0.1;
        let r = hits_on_beat(&m, &slow, &score);
        assert!(!r.pass && r.summary.contains("big beat"), "{}", r.summary);

        // the music leaves a turn out
        let mut short = score.clone();
        short.turns.pop();
        let r = hits_on_beat(&m, &cues, &short);
        assert!(!r.pass && r.summary.contains("turns"), "{}", r.summary);
    }

    #[test]
    fn another_ending_fails() {
        let (m, mut cues, _) = (0..99).map(|s| played(0, s)).find(|p| p.2.is_some()).expect("a fight");
        assert!(same_ending(&m, &cues).pass);
        cues.outs.pop();
        assert!(!same_ending(&m, &cues).pass);
    }

    #[test]
    fn the_ko_lands_in_the_window() {
        let (mut m, ..) = (0..999)
            .map(|s| played(2, s))
            .find(|p| ko_in_window(&p.0).pass)
            .expect("one on time");
        let r = ko_in_window(&m);
        assert!(r.pass, "{}", r.summary);
        assert_eq!(Some(r.numbers["t_ko"]), m.t_ko());

        m.outs.last_mut().expect("the last one").beat = m.clock.beat_of(KO_WINDOW.1 + 0.5);
        let r = ko_in_window(&m);
        assert!(!r.pass && r.summary.contains("outside 49 to 53 s"), "{}", r.summary);
        m.winner = None;
        assert!(!ko_in_window(&m).pass);
    }

    #[test]
    fn loudness_and_levels_read_the_dive_levels() {
        let levels = DiveLevels {
            lufs: -14.2,
            over_band: vec![("FLUTE".into(), Some(3.4)), ("TUBA".into(), Some(1.9))],
        };
        assert!(dive_loudness(&levels).pass);
        let r = dive_band_levels(&levels, &[3.0, 2.0]);
        assert!(r.pass, "{}", r.summary);
        assert_eq!(r.numbers["over_FLUTE"], 3.4);

        let quiet = DiveLevels {
            lufs: -16.0,
            over_band: vec![("FLUTE".into(), Some(0.5)), ("TUBA".into(), None)],
        };
        assert!(!dive_loudness(&quiet).pass);
        let r = dive_band_levels(&quiet, &[3.0, 2.0]);
        assert!(!r.pass && r.summary.contains("TUBA is never heard"), "{}", r.summary);
        let low = DiveLevels {
            over_band: vec![("FLUTE".into(), Some(0.5)), ("TUBA".into(), Some(2.0))],
            ..quiet
        };
        let r = dive_band_levels(&low, &[3.0, 2.0]);
        assert!(!r.pass && r.summary.contains("FLUTE stands 0.5 dB"), "{}", r.summary);
    }
}
