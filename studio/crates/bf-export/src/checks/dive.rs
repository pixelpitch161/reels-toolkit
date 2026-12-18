//! Stage Dive's own checks (design sections 5 and 9), read from the recorded [`Match`] and its soundtrack's
//! [`DiveLevels`]. Every one gives a [`CheckResult`]; the render job notes a failed one and goes on
//! ([`super::never_stop`]).
//!
//! | Check (`name`) | Passes when |
//! | --- | --- |
//! | `pushes_on_grid` | every step, push and dive of every turn lands where the turn clock puts it ([`pushes_on_grid`]) |
//! | `ko_in_window` | the K.O. dive lands inside [`KO_WINDOW`] ([`ko_in_window`]) |
//! | `loudness` | the soundtrack is at [`loud::TARGET`] LUFS, within [`loud::WITHIN`] ([`dive_loudness`]) |
//! | `levels` | each instrument stands within [`LEVEL_WITHIN`] dB of its place over the band ([`dive_band_levels`]) |

use bf_content::dive_soundtrack::dive_buses;
use bf_content::{ContentError, DiveLevels, DiveSound};
use bf_core::fightfile::FightFile;
use bf_core::turns::KO_WINDOW;
use bf_sound::heard;
use bf_sound::master::Soundtrack;
use bf_sound::polish::{self, loud};
use bf_stagedive::power::What;
use bf_stagedive::record::{Match, Turn};
use bf_stagedive::time::TurnTimes;

use super::CheckResult;

/// How far a time may be from the grid, in seconds: 1 ms.
pub const GRID_TOLERANCE: f64 = 0.001;

/// How far an instrument may stand from its place over the band, in dB (as boxing's master holds it).
pub const LEVEL_WITHIN: f64 = 1.5;

/// Whether `a` and `b` are the same time, within [`GRID_TOLERANCE`].
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= GRID_TOLERANCE
}

/// Whether `t` lands on a sixteenth of turn `turn`'s second bar (the one is the first).
fn in_second_bar(turn: &Turn, t: f64, sixteenth: f64) -> bool {
    let j = ((t - turn.t_one) / sixteenth).round();
    (0.0..16.0).contains(&j) && same(t, turn.t_one + j * sixteenth)
}

/// The first thing in turn `turn` that is off the turn clock, in a sentence, or `None` when all of it is on it.
fn off_grid(m: &Match, turn: &Turn) -> Option<String> {
    let (c, n) = (&m.clock, turn.n);
    let beat = c.beat();
    let sixteenth = beat / 4.0;
    let at = |t: f64| format!("{t:.3} s");
    if !same(turn.t_start, c.t_aim(n)) || !same(turn.t_one, c.t_one(n)) || !same(turn.t_end, c.t_end(n)) {
        return Some(format!(
            "turn {n} runs {} to {} with its one at {}, where the clock puts {} to {} and {}",
            at(turn.t_start),
            at(turn.t_end),
            at(turn.t_one),
            at(c.t_aim(n)),
            at(c.t_end(n)),
            at(c.t_one(n))
        ));
    }
    let want = c.step_times(n, turn.steps.len().min(3) as u8);
    let steps: Vec<f64> = turn.steps.iter().map(|s| s.0).collect();
    if steps.len() != want.len() || steps.iter().zip(&want).any(|(a, b)| !same(*a, *b)) {
        return Some(format!(
            "turn {n}'s {} steps fall at {steps:.3?} s, not on beats 2 and 3 of its first bar ({want:.3?} s)",
            steps.len()
        ));
    }
    if let Some(p) = turn.pops.iter().find(|p| !same(p.t, turn.t_start)) {
        return Some(format!(
            "a sticky of turn {n} pops at {}, not at the turn's start ({})",
            at(p.t),
            at(turn.t_start)
        ));
    }
    let play: Vec<_> = turn
        .events
        .iter()
        .filter(|e| !matches!(e.what, What::Marked(_)))
        .collect();
    if let Some(first) = play.first()
        && !same(first.t, turn.t_one)
    {
        return Some(format!(
            "turn {n}'s push lands at {}, not on the turn's one ({})",
            at(first.t),
            at(turn.t_one)
        ));
    }
    if let Some(e) = play.iter().find(|e| !in_second_bar(turn, e.t, sixteenth)) {
        return Some(format!(
            "a push of turn {n} lands at {}, off the eighths and sixteenths of its second bar",
            at(e.t)
        ));
    }
    if let Some(e) = turn
        .events
        .iter()
        .find(|e| matches!(e.what, What::Marked(_)) && !same(e.t, turn.t_start))
    {
        return Some(format!(
            "turn {n}'s drop marks land at {}, not at the turn's start",
            at(e.t)
        ));
    }
    for e in turn
        .events
        .iter()
        .chain(&turn.pops)
        .filter(|e| e.t_strike < e.t - GRID_TOLERANCE)
    {
        let want = if same(e.t, turn.t_one) {
            c.t_strike_off(n)
        } else {
            e.t - beat
        };
        if !same(e.t_strike, want) {
            return Some(format!(
                "a push of turn {n} that sends someone off is struck at {} for a dive at {}, not a beat before it \
                 ({})",
                at(e.t_strike),
                at(e.t),
                at(want)
            ));
        }
    }
    if let Some((t, _)) = turn.falls.iter().find(|(t, _)| !same(*t, turn.t_one)) {
        return Some(format!(
            "a crack of turn {n} gives way at {}, not on the turn's one ({})",
            at(*t),
            at(turn.t_one)
        ));
    }
    if let Some(o) = turn
        .outs
        .iter()
        .find(|o| !same(o.t, turn.t_start) && !in_second_bar(turn, o.t, sixteenth))
    {
        return Some(format!(
            "fighter {}'s dive in turn {n} lands at {}, off the beat grid",
            o.who + 1,
            at(o.t)
        ));
    }
    None
}

/// Every step, push and dive of `m` on the beat grid, from the match's own times within [`GRID_TOLERANCE`]: each
/// turn starts, hits and ends where [`bf_core::turns::Clock`] says; the steps fall on beats 2 and 3 of its first bar
/// ([`TurnTimes::step_times`]); the stickies pop and a drop's marks land at its start; its first push lands on its
/// one and every further push on an eighth or sixteenth of its second bar; a push that sends someone off is struck
/// a beat before its dive (beat 4 of the first bar for a dive on the one); a crack gives way on the one; every dive
/// lands at the turn's start or in its second bar.
///
/// Numbers: `turns`, `pushes` (the play's events checked), `dives`, and `off` (the turns with something off the
/// grid).
pub fn pushes_on_grid(m: &Match) -> CheckResult {
    const NAME: &str = "pushes_on_grid";
    let pushes = m.turns.iter().map(|t| t.events.len() + t.pops.len()).sum::<usize>();
    let dives = m.turns.iter().map(|t| t.outs.len()).sum::<usize>();
    let off: Vec<String> = m.turns.iter().filter_map(|t| off_grid(m, t)).collect();
    let numbers = [
        ("turns", m.turns.len() as f64),
        ("pushes", pushes as f64),
        ("dives", dives as f64),
        ("off", off.len() as f64),
    ];
    let summary = match off.first() {
        None => format!(
            "Pushes on the grid: every step, push and dive of the {} turns ({pushes} pushes, {dives} dives) lands on \
             the beat grid.",
            m.turns.len()
        ),
        Some(first) => format!(
            "Pushes on the grid: {first}{}; this is a fault in the app, not in your fight.",
            match off.len() {
                1 => String::new(),
                k => format!(" (and {} more turns are off the grid)", k - 1),
            }
        ),
    };
    CheckResult::new(NAME, off.is_empty(), summary, &numbers)
}

/// The K.O. dive of `m` ([`Match::t_ko`]) lands inside [`KO_WINDOW`], 0:49 to 0:53 (both ends in).
///
/// Numbers: `t_ko` (seconds), when there is a K.O.
pub fn ko_in_window(m: &Match) -> CheckResult {
    const NAME: &str = "ko_in_window";
    let (from, to) = KO_WINDOW;
    match m.t_ko {
        None => CheckResult::failed(
            NAME,
            format!(
                "K.O. in the window: the match has no K.O., so it has no ending between {from:.0} and {to:.0} s; \
                 choose another seed (ballfight search lists seeds that fit)."
            ),
        ),
        Some(t) => {
            let pass = (from..=to).contains(&t);
            let summary = if pass {
                format!("K.O. in the window: the K.O. dive lands at {t:.2} s, inside {from:.0} to {to:.0} s.")
            } else {
                format!(
                    "K.O. in the window: the K.O. dive lands at {t:.2} s, outside {from:.0} to {to:.0} s; choose \
                     another seed (ballfight search lists seeds that fit)."
                )
            };
            CheckResult::new(NAME, pass, summary, &[("t_ko", t)])
        }
    }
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
    use super::*;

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

    /// The match of the sample `name` with `seed`.
    fn played(name: &str, seed: u64) -> Match {
        bf_content::dive_match(&sample(name), seed).expect("a Stage Dive")
    }

    #[test]
    fn every_match_is_on_the_grid() {
        for name in ["squads", "pairs", "duel", "free_for_all"] {
            for seed in 0..30 {
                let m = played(name, seed);
                let r = pushes_on_grid(&m);
                assert!(r.pass, "{name} seed {seed}: {}", r.summary);
                assert_eq!(r.numbers["off"], 0.0);
            }
        }
    }

    #[test]
    fn a_push_off_the_grid_fails() {
        let mut m = played("squads", 39);
        let turn = m
            .turns
            .iter_mut()
            .find(|t| t.events.iter().any(|e| !matches!(e.what, What::Marked(_))))
            .expect("a turn with a push");
        let n = turn.n;
        let e = turn
            .events
            .iter_mut()
            .find(|e| !matches!(e.what, What::Marked(_)))
            .expect("its push");
        e.t += 0.03;
        e.t_strike += 0.03;
        let r = pushes_on_grid(&m);
        assert!(!r.pass, "{}", r.summary);
        assert_eq!(r.numbers["off"], 1.0);
        assert!(r.summary.contains(&format!("turn {n}'s push lands")), "{}", r.summary);

        // a dive struck on the one instead of beat 4
        let mut m = played("squads", 39);
        let beat = m.clock.bar / 4.0;
        let turn = m
            .turns
            .iter_mut()
            .find(|t| t.events.iter().any(|e| e.t_strike < e.t))
            .expect("a push that sends someone off");
        let e = turn.events.iter_mut().find(|e| e.t_strike < e.t).unwrap();
        e.t_strike = e.t - 0.5 * beat;
        let r = pushes_on_grid(&m);
        assert!(!r.pass, "{}", r.summary);
        assert!(r.summary.contains("not a beat before it"), "{}", r.summary);
    }

    #[test]
    fn the_ko_lands_in_the_window() {
        let m = played("squads", 39);
        let r = ko_in_window(&m);
        assert!(r.pass, "{}", r.summary);
        let t = m.t_ko.unwrap();
        assert_eq!(r.numbers["t_ko"], t);

        let mut late = m.clone();
        late.t_ko = Some(KO_WINDOW.1 + 0.5);
        let r = ko_in_window(&late);
        assert!(!r.pass && r.summary.contains("outside 49 to 53 s"), "{}", r.summary);
        late.t_ko = None;
        assert!(!ko_in_window(&late).pass);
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
