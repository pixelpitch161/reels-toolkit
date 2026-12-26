//! Tunes Bar Fight's numbers (design sections 5.5 and 9; the plan's Task 10): each fighter's four in `data/power.json`,
//! its power, so every fighter wins about half its fights (BL2), and its three specials', so each is worth its level; and
//! the team sizes' factors ([`TEAM`], in [`bf_barfight::scale`]), so matches end by K.O. on a K.O. turn at every bar count,
//! team size and cover.
//!
//! ```text
//! cargo run --release -p bf-barfight --example tune -- [--bars 30] [--balls 3] [--cover 0.5] [--seeds 40] [--write]
//!     [--rounds 6] [--threads N] [--no-sweep | --sweep-only] [--team 1,1,1,1] [--only <FIGHTER>] [--table]
//! ```
//!
//! **The table.** `--table` plays nothing but 60 ordered pairs (each kit against the one 23 places on), `--seeds`
//! matches each, and prints how the rules play ([`Table`]): empty turns, wasted specials, shots that hurt two balls, a
//! special against its fighter's ordinary shot, who wins, how many seeds fit, each next to its aim. A change of the
//! rules is judged by it.
//!
//! **The fighters.** It plays every ordered pair of the 60 kits at the setting given (the desk's by default: 30 bars,
//! 3 a side, cover 0.5; the mix is always 0.5), `--seeds` matches a pair from seed `1 << 40` on, and prints each
//! fighter's power and win share, a match with no winner (the clock's turns ran out) half a win to each side, and what a
//! firing of each of its specials took off the enemy next to its ordinary shot, then the K.O. turn histogram. With
//! `--write` it first repeats for `--rounds` (6): a fighter's `power *= (0.5 / share)^0.5`, its share clamped to 0.05 to
//! 0.95 first, and each special's `*= (aim / worth)^0.5`, the aim 1.4 ordinary shots for an LV2, 1.7 for an LV3 and 2.2 for
//! a low special, two thirds of that for one that does something else as well (domes, ice, written cover, tricks), but
//! for an LV3 never less than a tenth more than its fighter's LV2 is worth. A
//! fighter's power stays between 0.8 and 1.25 and a special's number between 0.6 and 1.8, so no number flattens what a
//! fighter is: the rest is its character, and the balance's handicap. Then it writes them to `data/power.json` (keys
//! sorted, 3 decimals), and the fighters it prints are the ones the written file plays.
//!
//! **One fighter.** `--only VOICE` (a roster key; one of two words in quotes) plays that fighter's ordered pairs alone,
//! against each of the others from both sides, and no sweep. With `--write` the same rounds move its numbers alone and
//! every other fighter's stay as they are, so no match without it changes: how a new fighter is tuned.
//!
//! **The sweep.** Then, at bars 24, 30, 37 and 44, 1 to 4 a side and cover 0, 0.5 and 1, it plays a fixed sample of
//! 420 ordered pairs, `--seeds` matches each: each kit against the kits 3, 10, 17, 24, 31, 38 and 45 places on in the
//! table, so every kit is side A of 7 pairs and side B of 7, and no two pairs are the same two kits. At each setting it
//! reports the most common K.O. turn, the share of matches whose K.O. falls on a K.O. turn ([`ko_turns`]) and
//! the fit share of a simple filter: a K.O. on a K.O. turn, at least 2 lead changes on the sides' totals (a side
//! takes the lead 50 HP ahead), every ball shot at least once, and each side fired its LV2 and its LV3, as bf-story's
//! verdict asks. The targets: at every setting the most common K.O.
//! turn is a K.O. turn, and the fit share is at least 3 percent.
//!
//! The powers it plays are its own: each match is set up with kits that carry them ([`kits_with`]), starting from the
//! compiled-in ones; the engine is played as it is. `--team` tries other team factors before they go
//! into `TEAM`, through the fight's damage scale (by default `TEAM`'s own, which leaves the damage scale at 1). Matches
//! run on `--threads` threads (every core by default), a pair's matches at a time; each match is a function of its
//! kits, setting and seed alone, and the results are reduced in the pairs' order, so no number depends on the threads.

use std::collections::BTreeMap;
use std::process::ExitCode;
use std::str::FromStr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use std::{env, fs, thread};

use bf_barfight::kit::{Form, KITS, Kit, Level, Special, Trick, kits_with};
use bf_barfight::play::LOUD;
use bf_barfight::time::{Clock, clock_of, ko_turns};
use bf_barfight::{HitKind, Match, Moments, Play, Setup, Side, TEAM, run};
use bf_core::dmath;
use bf_core::fightfile::{BALLS, BarSettings};

/// The first seed of every pair's matches.
const SEED0: u64 = 1 << 40;
/// The power update's rounds, unless `--rounds` gives others.
const ROUNDS: usize = 6;
/// The win share the power update aims at.
const AIM: f64 = 0.5;
/// The share the power update reads, at least and at most: a fighter that never wins moves by at most `sqrt(10)`.
const CLAMP: (f64, f64) = (0.05, 0.95);
/// A fighter's power, at least and at most.
const POWER: (f64, f64) = (0.8, 1.25);
/// A special's number, at least and at most.
const SPECIAL: (f64, f64) = (0.6, 1.8);
/// What a firing of an LV2, an LV3 and a low special is to be worth, in ordinary shots of its fighter.
const WORTH: [f64; 3] = [1.4, 1.7, 2.2];
/// The share of that for a special that does something else as well: domes, ice, written cover, a trick.
const ELSE_AS_WELL: f64 = 2.0 / 3.0;
/// How much more an LV3 is to be worth than its fighter's LV2 is, at the least: it unlocks later and looks bigger, so its
/// number must be the bigger one too, whatever else it does.
const LV3_OVER_LV2: f64 = 1.1;
/// The firings of a special and the ordinary shots of its fighter it takes to say what it is worth.
const ENOUGH: usize = 8;
/// The cover's mix: the desk's default, at every setting.
const MIX: f64 = 0.5;
/// The sweep's bar counts.
const SWEEP_BARS: [u32; 4] = [24, 30, 37, 44];
/// The sweep's cover amounts.
const SWEEP_COVER: [f64; 3] = [0.0, 0.5, 1.0];
/// The sweep's pairs: each kit against the kits this many places on in the table.
const SAMPLE: [usize; 7] = [3, 10, 17, 24, 31, 38, 45];
/// The simple filter: the lead changes a match needs.
const LEAD_CHANGES: u32 = 2;
/// The simple filter: how far ahead on the totals a side must be to take the lead.
const LEAD_HYST: f64 = 50.0;
/// The fit share the sweep wants at every setting.
const FIT_MIN: f64 = 0.03;
/// How many of the strongest and weakest fighters a round names.
const ENDS: usize = 5;
/// The table's pairs: each kit against the kit this many places on.
const TABLE_STEP: usize = 23;
/// The table's bar counts with two K.O. turns, at which either side can end it: whoever opens must not decide it.
const TWO_KO_TURNS: [u32; 8] = [30, 32, 35, 37, 39, 40, 42, 44];
/// The file the powers are written to.
const POWER_JSON: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/data/power.json");

const USAGE: &str = "usage: tune [--bars 30] [--balls 3] [--cover 0.5] [--seeds 40] [--write] [--rounds 6] \
                     [--threads N] [--no-sweep | --sweep-only] [--team a,b,c,d] [--only FIGHTER] [--table]";

/// A fighter's four numbers, as `data/power.json` holds them: its power, then its LV2's, LV3's and low special's.
type Powers = [f64; 4];

fn main() -> ExitCode {
    let o = match Opts::parse(env::args().skip(1)) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let mut powers = compiled();
    if o.table {
        table(&o, &powers);
        return ExitCode::SUCCESS;
    }
    if o.fighters {
        let s = o.setting;
        let clock = s.clock();
        let pairs = match o.only {
            Some(k) => format!("{}'s ordered pairs with the other {}", KITS[k].fighter, KITS.len() - 1),
            None => format!("every ordered pair of {}", KITS.len()),
        };
        println!(
            "Fighters: {} bars ({:.1} bpm, K.O. turn {:?}), {} a side, cover {}, mix {MIX}; {pairs} kits, {} seeds \
             each from {SEED0}",
            s.bars,
            clock.bpm,
            ko_turns(&clock),
            s.balls,
            s.cover,
            o.seeds
        );
        if o.write {
            for round in 1..=o.rounds {
                let f = fighters(&o, &powers);
                println!("round {round}: {}", f.summary());
                println!("  strongest{}: {}", f.against(), f.ends(true));
                println!("  weakest{}:   {}", f.against(), f.ends(false));
                println!("  its specials: {}", f.levels());
                powers = update(&powers, &f.shares(), &f.worth, o.only);
            }
            if let Err(e) = fs::write(POWER_JSON, power_json(&powers)) {
                eprintln!("{POWER_JSON}: {e}");
                return ExitCode::FAILURE;
            }
            println!("wrote {POWER_JSON}");
        }
        let f = fighters(&o, &powers);
        f.print(&powers);
    }
    if o.sweep {
        sweep(&o, &powers);
    }
    ExitCode::SUCCESS
}

/// What the command line asks for.
#[derive(Clone, Debug, PartialEq)]
struct Opts {
    /// The fighters' setting.
    setting: Setting,
    /// Matches a pair.
    seeds: u64,
    /// Whether to tune the powers and write them.
    write: bool,
    /// In how many rounds.
    rounds: usize,
    /// Threads to play on.
    threads: usize,
    /// Whether to play every pair at the setting.
    fighters: bool,
    /// Whether to sweep the settings.
    sweep: bool,
    /// Whether to print the table of how the rules play, and nothing else.
    table: bool,
    /// The team factors to play: `TEAM`'s own unless `--team` gives others.
    team: [f64; 4],
    /// The one fighter to play and tune, its place in the table; `None` for all of them.
    only: Option<usize>,
}

impl Opts {
    /// The options `args` give (the command line after the program's name).
    fn parse(mut args: impl Iterator<Item = String>) -> Result<Opts, String> {
        let mut o = Opts {
            setting: Setting {
                bars: 30,
                balls: 3,
                cover: 0.5,
            },
            seeds: 40,
            write: false,
            rounds: ROUNDS,
            threads: thread::available_parallelism().map_or(1, usize::from),
            fighters: true,
            sweep: true,
            table: false,
            team: TEAM,
            only: None,
        };
        while let Some(arg) = args.next() {
            let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
            match arg.as_str() {
                "--bars" => o.setting.bars = number(&value()?)?,
                "--balls" => o.setting.balls = number(&value()?)?,
                "--cover" => o.setting.cover = number(&value()?)?,
                "--seeds" => o.seeds = number(&value()?)?,
                "--rounds" => o.rounds = number(&value()?)?,
                "--threads" => o.threads = number(&value()?)?,
                "--team" => {
                    let factors: Vec<f64> = value()?.split(',').map(number).collect::<Result<_, _>>()?;
                    o.team = factors
                        .try_into()
                        .map_err(|_| "--team needs four factors".to_string())?;
                }
                "--only" => {
                    let name = value()?;
                    let place = KITS.iter().position(|k| k.fighter == name);
                    o.only = Some(place.ok_or_else(|| format!("{name}: no kit has this roster key"))?);
                }
                "--write" => o.write = true,
                "--no-sweep" => o.sweep = false,
                "--sweep-only" => o.fighters = false,
                "--table" => o.table = true,
                _ => return Err(format!("unknown argument {arg}")),
            }
        }
        let s = o.setting;
        if !(1..=200).contains(&s.bars) || ko_turns(&s.clock()).is_empty() {
            return Err(format!("{} bars: no turn's first hit lands in the K.O. window", s.bars));
        }
        if !(BALLS.0..=BALLS.1).contains(&s.balls) {
            return Err(format!("{} a side: 1 to 4", s.balls));
        }
        if !(0.0..=1.0).contains(&s.cover) {
            return Err(format!("cover {}: 0 to 1", s.cover));
        }
        if o.seeds == 0 || o.threads == 0 {
            return Err("--seeds and --threads need at least 1".to_string());
        }
        if !o.team.iter().all(|t| t.is_finite() && *t > 0.0) {
            return Err(format!("--team {:?}: factors above 0", o.team));
        }
        if o.write && !o.fighters {
            return Err("--write tunes the fighters: not with --sweep-only".to_string());
        }
        if o.only.is_some() {
            if !o.fighters {
                return Err("--only plays one fighter's pairs: not with --sweep-only".to_string());
            }
            o.sweep = false;
        }
        Ok(o)
    }

    /// The fight's damage scale that plays `balls` a side at the options' team factor: 1 at `TEAM`'s own.
    fn dmg_scale(&self, balls: u8) -> f64 {
        let n = usize::from(balls) - 1;
        self.team[n] / TEAM[n]
    }
}

/// `s` read as a number.
fn number<T: FromStr>(s: &str) -> Result<T, String> {
    s.trim().parse().map_err(|_| format!("{s:?} is not a number"))
}

/// Where matches are played: the bar count, balls a side and cover (the mix is always [`MIX`]).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Setting {
    bars: u32,
    balls: u8,
    cover: f64,
}

impl Setting {
    /// The clock of a video of exactly `bars` bars.
    fn clock(&self) -> Clock {
        clock_of(self.bars)
    }

    /// The fight file's `[bar_fight]` settings.
    fn bar(&self) -> BarSettings {
        BarSettings {
            balls: self.balls,
            cover: self.cover,
            mix: MIX,
        }
    }
}

/// A batch of matches to play: an ordered pair of kits (their places in the table, side A's first) at a setting, with
/// its fight's damage scale.
#[derive(Clone, Copy, Debug)]
struct Job {
    pair: (usize, usize),
    setting: Setting,
    dmg_scale: f64,
}

/// What one match did, as the tuning reads it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Outcome {
    /// The side that won, `None` where the clock's turns ran out.
    winner: Option<Side>,
    /// The turn of the K.O.
    ko_turn: Option<u32>,
    /// Whether the K.O. fell on a K.O. turn.
    on_ko_turn: bool,
    /// The lead changes on the sides' totals.
    lead_changes: u32,
    /// Whether every ball shot at least once.
    every_ball: bool,
    /// Whether each side fired its LV2 and its LV3.
    specials: bool,
}

impl Outcome {
    /// What `m` did.
    fn of(m: &Match) -> Outcome {
        let fired = |side: Side, level: Level| {
            (m.turns.iter()).any(|t| t.side == side && matches!(t.play, Play::Special { level: l, .. } if l == level))
        };
        Outcome {
            winner: m.winner,
            ko_turn: m.ko_turn,
            on_ko_turn: m.ko_turn.is_some_and(|n| ko_turns(&m.clock).contains(&n)),
            lead_changes: lead_changes(m),
            every_ball: (0..m.balls.len()).all(|i| m.turns.iter().any(|t| t.ball == Some(i))),
            specials: [Side::A, Side::B].map(|s| fired(s, Level::Lv2) && fired(s, Level::Lv3)) == [true; 2],
        }
    }

    /// Whether the match passes the simple filter.
    fn fits(&self) -> bool {
        self.on_ko_turn && self.lead_changes >= LEAD_CHANGES && self.every_ball && self.specials
    }
}

/// The lead changes of `m` on its sides' totals: after each hit, and as each turn leaves them (with what a rewind gave
/// back).
fn lead_changes(m: &Match) -> u32 {
    let total = |hp: &mut dyn Iterator<Item = (usize, f64)>| {
        let mut sides = [0.0; 2];
        for (ball, hp) in hp {
            sides[m.balls[ball].side.index()] += hp;
        }
        sides
    };
    let mut sides = total(&mut m.balls.iter().map(|b| b.hp0).enumerate());
    let mut lead = Lead::default();
    for t in &m.turns {
        for h in &t.hits {
            sides[m.balls[h.ball].side.index()] -= h.damage;
            lead.look(sides);
        }
        sides = total(&mut t.hp.iter().copied().enumerate());
        lead.look(sides);
    }
    lead.changes
}

/// Who leads on the totals, with [`LEAD_HYST`] of hysteresis, and how often the lead went from one side to the other
/// (taking it first is no change).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Lead {
    /// The side ahead, `None` before either was ever [`LEAD_HYST`] ahead.
    side: Option<Side>,
    changes: u32,
}

impl Lead {
    /// The totals are `sides` (side A's, then side B's).
    fn look(&mut self, sides: [f64; 2]) {
        let d = sides[0] - sides[1];
        let ahead = if d > LEAD_HYST {
            Some(Side::A)
        } else if d < -LEAD_HYST {
            Some(Side::B)
        } else {
            return;
        };
        if ahead != self.side {
            self.changes += u32::from(self.side.is_some());
            self.side = ahead;
        }
    }
}

/// The powers `data/power.json` had when this was compiled, in the table's order.
fn compiled() -> Vec<Powers> {
    let powers: BTreeMap<String, Powers> =
        serde_json::from_str(include_str!("../data/power.json")).expect("the powers are compiled in and tested");
    (KITS.iter())
        .map(|k| powers.get(k.fighter).copied().unwrap_or([1.0; 4]))
        .collect()
}

/// The kits with `powers`, in the table's order, for the matches' set-ups.
fn powered(powers: &[Powers]) -> &'static [Kit] {
    assert_eq!(powers.len(), KITS.len(), "four numbers a kit");
    let place = |fighter: &str| KITS.iter().position(|k| k.fighter == fighter).expect("a kit");
    // a few kilobytes a round, kept for its set-ups' `&'static Kit`
    Box::leak(Box::new(kits_with(|fighter| powers[place(fighter)])))
}

/// The matches of `job`, with `kits`, each as `read` reads it: seeds `SEED0` to `SEED0 + seeds - 1`, in order.
fn play_job<T>(kits: &'static [Kit], job: &Job, seeds: u64, read: fn(&Match) -> T) -> Vec<T> {
    let (a, b) = job.pair;
    let clock = job.setting.clock();
    (0..seeds)
        .map(|k| {
            let setup = Setup {
                names: [kits[a].fighter.to_string(), kits[b].fighter.to_string()],
                kits: [&kits[a], &kits[b]],
                bar: job.setting.bar(),
                clock,
                handicap: [1.0, 1.0],
                dmg_scale: job.dmg_scale,
                seed: SEED0 + k,
            };
            read(&run(&setup, false))
        })
        .collect()
}

/// Every job's matches as `read` reads them, on `threads` threads: each thread takes the next job not yet taken, and
/// each job's results go back in its place, so the result is the jobs' order whatever the threads did.
fn play<T: Send + Clone>(
    kits: &'static [Kit],
    jobs: &[Job],
    seeds: u64,
    threads: usize,
    read: fn(&Match) -> T,
) -> Vec<Vec<T>> {
    let next = AtomicUsize::new(0);
    let mut out: Vec<Vec<T>> = vec![Vec::new(); jobs.len()];
    thread::scope(|scope| {
        let workers: Vec<_> = (0..threads.clamp(1, jobs.len().max(1)))
            .map(|_| {
                scope.spawn(|| {
                    let mut done = Vec::new();
                    loop {
                        let k = next.fetch_add(1, Ordering::Relaxed);
                        let Some(job) = jobs.get(k) else {
                            return done;
                        };
                        done.push((k, play_job(kits, job, seeds, read)));
                    }
                })
            })
            .collect();
        for worker in workers {
            for (k, results) in worker.join().expect("a worker plays its matches") {
                out[k] = results;
            }
        }
    });
    out
}

/// Every ordered pair of the kits, side A's place first, side A by side A.
fn all_pairs() -> Vec<(usize, usize)> {
    let n = KITS.len();
    (0..n)
        .flat_map(|a| (0..n).filter(move |&b| b != a).map(move |b| (a, b)))
        .collect()
}

/// The ordered pairs of the kit at place `k`: with each of the others, as side A and as side B.
fn pairs_of(k: usize) -> Vec<(usize, usize)> {
    (0..KITS.len())
        .filter(|&b| b != k)
        .flat_map(|b| [(k, b), (b, k)])
        .collect()
}

/// The sweep's sample of ordered pairs: each kit against the kits [`SAMPLE`] places on, kit by kit.
fn sample_pairs() -> Vec<(usize, usize)> {
    let n = KITS.len();
    (0..n)
        .flat_map(|a| SAMPLE.iter().map(move |&k| (a, (a + k) % n)))
        .collect()
}

/// What a set of matches at one setting did.
#[derive(Clone, Debug, Default, PartialEq)]
struct Tally {
    matches: u64,
    /// The K.O.s by turn: place `n` holds turn `n`'s.
    kos: Vec<u64>,
    /// The matches with no winner.
    none: u64,
    on_ko_turn: u64,
    lead: u64,
    every_ball: u64,
    specials: u64,
    fits: u64,
}

impl Tally {
    /// Counts `o` in.
    fn add(&mut self, o: &Outcome) {
        self.matches += 1;
        match o.ko_turn {
            Some(n) => {
                let n = n as usize;
                if self.kos.len() <= n {
                    self.kos.resize(n + 1, 0);
                }
                self.kos[n] += 1;
            }
            None => self.none += 1,
        }
        self.on_ko_turn += u64::from(o.on_ko_turn);
        self.lead += u64::from(o.lead_changes >= LEAD_CHANGES);
        self.every_ball += u64::from(o.every_ball);
        self.specials += u64::from(o.specials);
        self.fits += u64::from(o.fits());
    }

    /// `count`'s share of the matches.
    fn share(&self, count: u64) -> f64 {
        count as f64 / self.matches.max(1) as f64
    }

    /// The turn with the most K.O.s, the earliest where two have as many; `None` with no K.O.
    fn mode(&self) -> Option<u32> {
        let mut best: Option<usize> = None;
        for (n, &c) in self.kos.iter().enumerate() {
            if c > 0 && best.is_none_or(|b| c > self.kos[b]) {
                best = Some(n);
            }
        }
        best.map(|n| n as u32)
    }

    /// The K.O.s on the most common of `ko_turns` next to those on the most common other turn (infinite where no
    /// other turn has any).
    fn margin(&self, ko_turns: &[u32]) -> f64 {
        let on = |n: usize| ko_turns.contains(&(n as u32));
        let most = |keep: &dyn Fn(usize) -> bool| (0..self.kos.len()).filter(|&n| keep(n)).map(|n| self.kos[n]).max();
        let ko = most(&on).unwrap_or(0) as f64;
        match most(&|n| !on(n)).unwrap_or(0) {
            0 => f64::INFINITY,
            other => ko / other as f64,
        }
    }

    /// Whether it meets the targets on a clock with `ko_turns`: the most common K.O. turn is a K.O. turn, and at
    /// least [`FIT_MIN`] of the matches fit.
    fn meets(&self, ko_turns: &[u32]) -> bool {
        self.mode().is_some_and(|n| ko_turns.contains(&n)) && self.share(self.fits) >= FIT_MIN
    }

    /// The K.O. turn histogram from turn `from`: each turn's share of the matches, then the matches with no winner.
    fn histogram(&self, from: u32, to: u32) -> String {
        let mut out: Vec<String> = (from..=to)
            .map(|n| {
                format!(
                    "t{n} {:4.1}",
                    100.0 * self.share(self.kos.get(n as usize).copied().unwrap_or(0))
                )
            })
            .collect();
        out.push(format!("none {:4.1}", 100.0 * self.share(self.none)));
        out.join("  ")
    }
}

/// Each fighter's wins, matches with no winner and losses at a setting, with what all the matches did.
#[derive(Clone, Debug, PartialEq)]
struct Fighters {
    /// In the table's order: `[wins, no winner, losses]`.
    records: Vec<[u64; 3]>,
    tally: Tally,
    clock: Clock,
    /// Matches a second.
    rate: f64,
    /// What a firing of each fighter's specials is worth ([`special_worth`]).
    worth: Vec<[Option<f64>; 3]>,
    /// The one fighter whose pairs they are ([`Opts::only`]): the others' records are the ones against it.
    only: Option<usize>,
}

impl Fighters {
    /// The fighters' records from `seen`, the matches of `pairs` in order.
    fn of(pairs: &[(usize, usize)], seen: &[Vec<Seen>], clock: Clock, rate: f64) -> Fighters {
        let mut records = vec![[0; 3]; KITS.len()];
        let mut tally = Tally::default();
        for (&(a, b), seen) in pairs.iter().zip(seen) {
            for s in seen {
                tally.add(&s.outcome);
                let (ra, rb) = match s.outcome.winner {
                    Some(Side::A) => (0, 2),
                    Some(Side::B) => (2, 0),
                    None => (1, 1),
                };
                records[a][ra] += 1;
                records[b][rb] += 1;
            }
        }
        Fighters {
            records,
            tally,
            clock,
            rate,
            worth: special_worth(pairs, seen),
            only: None,
        }
    }

    /// What the specials of each level are worth in ordinary shots, over the fighters: the median, and the least and the
    /// most.
    fn levels(&self) -> String {
        let of = |k: usize| {
            let worth: Vec<f64> = (self.worth.iter().enumerate())
                .filter(|&(i, _)| self.only.is_none_or(|only| only == i))
                .filter_map(|(_, w)| w[k])
                .collect();
            let least = worth.iter().copied().fold(f64::INFINITY, f64::min);
            let most = worth.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            format!("{:.2} ({least:.2} to {most:.2})", median(worth))
        };
        format!("LV2 {}, LV3 {}, LOW {}", of(0), of(1), of(2))
    }

    /// Each fighter's win share, a match with no winner half a win.
    fn shares(&self) -> Vec<f64> {
        (self.records.iter())
            .map(|&[w, d, l]| (w as f64 + 0.5 * d as f64) / (w + d + l).max(1) as f64)
            .collect()
    }

    /// The lowest and highest win share (or the one fighter's), the no-winner rate, the K.O. turn share, the fit
    /// share and the speed.
    fn summary(&self) -> String {
        let shares = self.shares();
        let wins = match self.only {
            Some(k) => format!("{}'s win share {:.3}", KITS[k].fighter, shares[k]),
            None => {
                let lo = shares.iter().copied().fold(f64::INFINITY, f64::min);
                let hi = shares.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                let outside = shares.iter().filter(|s| !(0.40..=0.60).contains(*s)).count();
                format!("win shares {lo:.3} to {hi:.3} ({outside} outside 0.40 to 0.60)")
            }
        };
        let t = &self.tally;
        format!(
            "{wins}, no winner {:.1}%, K.O. on a K.O. turn {:.1}%, fit {:.1}%; {} matches, {:.0} a second",
            100.0 * t.share(t.none),
            100.0 * t.share(t.on_ko_turn),
            100.0 * t.share(t.fits),
            t.matches,
            self.rate
        )
    }

    /// Whom the shares [`Fighters::ends`] names are against: " against VOICE" with one fighter's pairs, else nothing.
    fn against(&self) -> String {
        self.only
            .map_or_else(String::new, |k| format!(" against {}", KITS[k].fighter))
    }

    /// The [`ENDS`] fighters with the highest win shares (`top`) or the lowest, from the end, with their shares; with
    /// one fighter's pairs, the others' against it.
    fn ends(&self, top: bool) -> String {
        let shares = self.shares();
        let mut order: Vec<usize> = (0..shares.len()).filter(|&k| self.only != Some(k)).collect();
        // a stable sort: level shares keep the table's order
        order.sort_by(|&a, &b| shares[b].total_cmp(&shares[a]));
        if !top {
            order.reverse();
        }
        (order.iter().take(ENDS))
            .map(|&k| format!("{} {:.3}", KITS[k].fighter, shares[k]))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Prints each fighter's (or the one fighter's) numbers, win share and record and what its specials are worth, the
    /// ends, the summary and the K.O. turn histogram.
    fn print(&self, powers: &[Powers]) {
        let shares = self.shares();
        println!(
            "{:<22}{:>7}{:>7}{:>7}{:>7}{:>7}{:>7}{:>9}{:>8}   {:<18}",
            "fighter", "power", "LV2", "LV3", "LOW", "share", "wins", "no win", "losses", "worth"
        );
        for (k, kit) in KITS.iter().enumerate() {
            if self.only.is_some_and(|only| only != k) {
                continue;
            }
            let [w, d, l] = self.records[k];
            let [power, two, three, low] = powers[k];
            let worth = self.worth[k].map(|w| w.map_or("-".to_string(), |w| format!("{w:.2}")));
            println!(
                "{:<22}{power:>7.3}{two:>7.3}{three:>7.3}{low:>7.3}{:>7.3}{w:>7}{d:>9}{l:>8}   {}",
                kit.fighter,
                shares[k],
                worth.join(" ")
            );
        }
        println!("strongest{}: {}", self.against(), self.ends(true));
        println!("weakest{}:   {}", self.against(), self.ends(false));
        println!("specials: {}", self.levels());
        println!("{}", self.summary());
        println!(
            "K.O. turn (% of matches): {}",
            self.tally.histogram(1, self.clock.max_turns())
        );
    }
}

/// Plays every ordered pair, or the one fighter's, at the options' setting with `powers`.
fn fighters(o: &Opts, powers: &[Powers]) -> Fighters {
    let pairs = o.only.map_or_else(all_pairs, pairs_of);
    let setting = o.setting;
    let dmg_scale = o.dmg_scale(setting.balls);
    let jobs: Vec<Job> = (pairs.iter())
        .map(|&pair| Job {
            pair,
            setting,
            dmg_scale,
        })
        .collect();
    let start = Instant::now();
    let seen = play(powered(powers), &jobs, o.seeds, o.threads, Seen::of);
    let matches = (jobs.len() as u64 * o.seeds) as f64;
    let rate = matches / start.elapsed().as_secs_f64();
    Fighters {
        only: o.only,
        ..Fighters::of(&pairs, &seen, setting.clock(), rate)
    }
}

/// One round of the power update (see the module's notes), each number rounded to 3 decimals: from each fighter's win share
/// and what its specials are worth. A special too seldom fired to say keeps its number; with `only`, that fighter's numbers
/// alone move.
fn update(powers: &[Powers], shares: &[f64], worth: &[[Option<f64>; 3]], only: Option<usize>) -> Vec<Powers> {
    let within = |x: f64, (least, most): (f64, f64)| round3(x.clamp(least, most));
    (powers.iter().enumerate())
        .map(|(k, &old)| {
            if only.is_some_and(|only| only != k) {
                return old;
            }
            let mut new = old;
            let share = shares[k].clamp(CLAMP.0, CLAMP.1);
            new[0] = within(old[0] * dmath::pow(AIM / share, 0.5), POWER);
            let its = worth[k];
            for (i, sp) in KITS[k].specials.iter().enumerate() {
                if let (Some(mut aim), Some(worth)) = (aim_of(sp), its[i]) {
                    if let (Level::Lv3, Some(two)) = (sp.level, its[0]) {
                        aim = aim.max(LV3_OVER_LV2 * two);
                    }
                    // (one that took nothing goes to its most)
                    new[i + 1] = within(old[i + 1] * dmath::pow(aim / worth.max(0.01), 0.5), SPECIAL);
                }
            }
            new
        })
        .collect()
}

/// What a firing of `sp` is to be worth, in ordinary shots; `None` for a rewind, which hits by what it gives back and by
/// no number of its own.
fn aim_of(sp: &Special) -> Option<f64> {
    let worth = WORTH[sp.level as usize];
    match sp.form {
        Form::Trick if sp.trick == Some(Trick::Rewind) => None,
        Form::Shield | Form::Cover | Form::Freeze | Form::Trick => Some(ELSE_AS_WELL * worth),
        _ => Some(worth),
    }
}

/// `x` rounded to 3 decimals: the number `data/power.json` writes, which reads back as itself.
fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

/// `data/power.json` for `powers` (the kits' in the table's order): one object of roster key to four numbers, keys sorted,
/// 3 decimals.
fn power_json(powers: &[Powers]) -> String {
    let mut rows: Vec<(&str, Powers)> = KITS.iter().map(|k| k.fighter).zip(powers.iter().copied()).collect();
    rows.sort_by(|a, b| a.0.cmp(b.0));
    let rows: Vec<String> = (rows.iter())
        .map(|(name, powers)| {
            let key = serde_json::to_string(name).expect("a roster key is a JSON string");
            format!("  {key}: [{}]", powers.map(|p| format!("{p:.3}")).join(", "))
        })
        .collect();
    format!("{{\n{}\n}}\n", rows.join(",\n"))
}

/// Plays the sweep's sample at every setting with `powers` and reports each setting against the targets.
fn sweep(o: &Opts, powers: &[Powers]) {
    let pairs = sample_pairs();
    let mut settings = Vec::new();
    for balls in BALLS.0..=BALLS.1 {
        for bars in SWEEP_BARS {
            for cover in SWEEP_COVER {
                settings.push(Setting { bars, balls, cover });
            }
        }
    }
    let jobs: Vec<Job> = (settings.iter())
        .flat_map(|&setting| {
            (pairs.iter()).map(move |&pair| Job {
                pair,
                setting,
                dmg_scale: o.dmg_scale(setting.balls),
            })
        })
        .collect();
    println!(
        "\nSweep: bars {SWEEP_BARS:?}, 1 to 4 a side, cover {SWEEP_COVER:?}, mix {MIX}; {} ordered pairs (each kit \
         against the kits {SAMPLE:?} places on), {} seeds each from {SEED0}",
        pairs.len(),
        o.seeds
    );
    let start = Instant::now();
    let outcomes = play(powered(powers), &jobs, o.seeds, o.threads, Outcome::of);
    let rate = (jobs.len() as u64 * o.seeds) as f64 / start.elapsed().as_secs_f64();
    let (mut met, mut worst): (usize, Option<(f64, Setting)>) = (0, None);
    let mut misses = Vec::new();
    for (k, setting) in settings.iter().enumerate() {
        let mut tally = Tally::default();
        for o in outcomes[k * pairs.len()..(k + 1) * pairs.len()].iter().flatten() {
            tally.add(o);
        }
        let clock = setting.clock();
        let ko_turns = ko_turns(&clock);
        if setting.bars == SWEEP_BARS[0] && setting.cover == SWEEP_COVER[0] {
            let n = usize::from(setting.balls) - 1;
            println!(
                "{} a side, TEAM {:.3}{}:",
                setting.balls,
                o.team[n],
                if o.team[n] == TEAM[n] { "" } else { " (tried)" }
            );
            println!(
                "  bars cover  mode  K.O. turns  margin  on K.O. turn   fit   none | lead 2+  every ball  LV2+LV3 | \
                 K.O. turn (% of matches)"
            );
        }
        let fit = tally.share(tally.fits);
        let ok = tally.meets(&ko_turns);
        met += usize::from(ok);
        if worst.is_none_or(|(w, _)| fit < w) {
            worst = Some((fit, *setting));
        }
        if !ok {
            misses.push(*setting);
        }
        let first = ko_turns[0].saturating_sub(3).max(1);
        println!(
            "  {:>4} {:>5}  {:>4}  {:<10}  {:>5.2}x  {:>11.1}%  {:>4.1}%  {:>4.1}% |  {:>5.1}%  {:>9.1}%  {:>6.1}% | {}{}",
            setting.bars,
            setting.cover,
            tally.mode().map_or("-".to_string(), |n| n.to_string()),
            format!("{ko_turns:?}"),
            tally.margin(&ko_turns),
            100.0 * tally.share(tally.on_ko_turn),
            100.0 * fit,
            100.0 * tally.share(tally.none),
            100.0 * tally.share(tally.lead),
            100.0 * tally.share(tally.every_ball),
            100.0 * tally.share(tally.specials),
            tally.histogram(first, clock.max_turns()),
            if ok { "" } else { "  MISS" }
        );
    }
    println!(
        "targets met at {met} of {} settings; {:.0} matches a second",
        settings.len(),
        rate
    );
    if let Some((fit, s)) = worst {
        println!(
            "lowest fit share {:.1}%: {} a side, {} bars, cover {}",
            100.0 * fit,
            s.balls,
            s.bars,
            s.cover
        );
    }
    for s in misses {
        println!("MISS: {} a side, {} bars, cover {}", s.balls, s.bars, s.cover);
    }
}

/// What the table and the power update read off one match.
#[derive(Clone, Debug, PartialEq)]
struct Seen {
    /// What it did.
    outcome: Outcome,
    /// What a viewer remembers of it.
    moments: Moments,
    /// Whether the side that shot first won.
    opener_won: Option<bool>,
    /// What each turn's loudness multiplied its shot by.
    loud: Vec<f64>,
    /// How many blows a dome threw back, and how many turns ice stole.
    rare: [usize; 2],
}

impl Seen {
    fn of(m: &Match) -> Seen {
        Seen {
            outcome: Outcome::of(m),
            moments: Moments::of(m),
            opener_won: m.winner.map(|w| w == m.opener),
            loud: m.turns.iter().map(|t| LOUD[usize::from(t.loud)]).collect(),
            rare: [
                (m.turns.iter().flat_map(|t| &t.hits))
                    .filter(|h| h.kind == HitKind::ThrownBack)
                    .count(),
                m.turns.windows(2).filter(|two| two[0].side == two[1].side).count(),
            ],
        }
    }
}

/// The table's pairs: each kit against the kit [`TABLE_STEP`] places on.
fn table_pairs() -> Vec<(usize, usize)> {
    (0..KITS.len()).map(|a| (a, (a + TABLE_STEP) % KITS.len())).collect()
}

/// The middle of `xs`, 0 where there is none.
fn median(mut xs: Vec<f64>) -> f64 {
    xs.sort_by(f64::total_cmp);
    xs.get(xs.len() / 2).copied().unwrap_or(0.0)
}

/// `part` of `all` in percent.
fn percent(part: usize, all: usize) -> f64 {
    100.0 * part as f64 / all.max(1) as f64
}

/// Whether the kit raises a dome with one of its specials.
fn has_dome(k: &Kit) -> bool {
    k.specials.iter().any(|s| s.form == Form::Shield)
}

/// How each of a fighter's specials compares with its ordinary shot, over the matches it was fired in: the mean HP a
/// firing over the mean HP a normal attack, both with the match's loudness taken out. `None` with fewer than [`ENOUGH`] of
/// either.
fn special_worth(pairs: &[(usize, usize)], seen: &[Vec<Seen>]) -> Vec<[Option<f64>; 3]> {
    // [the normal attack, LV2, LV3, the low special]: HP and firings
    let mut sums = vec![[(0.0, 0_usize); 4]; KITS.len()];
    for (&(a, b), seen) in pairs.iter().zip(seen) {
        for s in seen {
            for shot in &s.moments.shots {
                let fighter = if shot.side == Side::A { a } else { b };
                let what = shot.special.map_or(0, |l| l as usize + 1);
                let sum = &mut sums[fighter][what];
                sum.0 += shot.dealt / s.loud[shot.turn];
                sum.1 += 1;
            }
        }
    }
    let mean = |(hp, n): (f64, usize)| (n >= ENOUGH).then(|| hp / n as f64);
    (sums.iter())
        .map(|s| {
            let shot = mean(s[0]);
            [1, 2, 3].map(|k| Some(mean(s[k])? / shot?))
        })
        .collect()
}

/// Plays the table's pairs with `powers` and prints how the rules play, each line next to its aim.
fn table(o: &Opts, powers: &[Powers]) {
    let pairs = table_pairs();
    let kits = powered(powers);
    let jobs = |setting: Setting| -> Vec<Job> {
        (pairs.iter())
            .map(|&pair| Job {
                pair,
                setting,
                dmg_scale: o.dmg_scale(setting.balls),
            })
            .collect()
    };
    let s = o.setting;
    let seen = play(kits, &jobs(s), o.seeds, o.threads, Seen::of);
    let all: Vec<&Seen> = seen.iter().flatten().collect();
    let n = all.len();
    println!(
        "How the rules play: {} bars, {} a side, cover {}; {} pairs, {} seeds each",
        s.bars,
        s.balls,
        s.cover,
        pairs.len(),
        o.seeds
    );
    let row = |what: &str, aim: &str, got: String| println!("{what:<58} {aim:>12}   {got}");
    let shots = || all.iter().flat_map(|s| &s.moments.shots);
    let matches = |yes: &dyn Fn(&Moments) -> bool| percent(all.iter().filter(|s| yes(&s.moments)).count(), n);
    let empty: usize = all.iter().map(|s| s.moments.empty()).sum();
    row(
        "turns without damage, a match",
        "< 0.8",
        format!("{:.2}", empty as f64 / n as f64),
    );
    row(
        "matches with a special that hurts nobody",
        "< 3 %",
        format!("{:.0} %", matches(&|m| m.wasted() > 0)),
    );
    let two = shots().filter(|s| s.standing > 1);
    let wide = percent(two.clone().filter(|s| s.wide()).count(), two.count());
    row(
        "two balls hurt, of the turns with two or more in",
        "> 45 %",
        format!("{wide:.0} %"),
    );
    let later = percent(shots().filter(|s| s.last_slot >= 2).count(), shots().count());
    row("something lands on beat 2 or later", "> 75 %", format!("{later:.0} %"));
    let dealt = |from: usize, to: usize| {
        let of: Vec<f64> = shots()
            .filter(|s| (from..=to).contains(&(s.turn + 1)))
            .map(|s| s.dealt)
            .collect();
        of.iter().sum::<f64>() / of.len().max(1) as f64
    };
    let (early, late) = (dealt(1, 2), dealt(11, 13));
    row(
        "HP a turn, turns 11 to 13 over turns 1 and 2",
        "> 1.6",
        format!("{:.2} ({late:.0} over {early:.0})", late / early),
    );
    let first = median(all.iter().map(|s| s.moments.first_pop.unwrap_or(61.0)).collect());
    row("the first pop, median", "by 0:26", format!("{first:.1} s"));
    row(
        "matches with a special fired a third time",
        "0 %",
        format!("{:.0} %", matches(&|m| m.same_special > 2)),
    );
    let stayed: Vec<bool> = shots().filter_map(|s| s.stayed).collect();
    let stays = percent(stayed.iter().filter(|&&s| s).count(), stayed.len());
    row("a side stays on its ball", "> 65 %", format!("{stays:.0} %"));
    row(
        "matches with two pops in one shot",
        "> 25 %",
        format!("{:.0} %", matches(&|m| m.double_pop())),
    );
    let numbers: Vec<f64> = (all.iter())
        .filter(|s| s.opener_won.is_some())
        .map(|s| s.moments.ko_number)
        .collect();
    row("the K.O.'s number, median", "", format!("{:.0}", median(numbers)));
    let behind = percent(
        all.iter()
            .filter(|s| s.opener_won.is_some() && s.moments.behind > 0)
            .count(),
        all.iter().filter(|s| s.opener_won.is_some()).count(),
    );
    row("the winner was once behind in balls", "", format!("{behind:.0} %"));
    let rare = [0, 1].map(|k| all.iter().map(|s| s.rare[k]).sum::<usize>() as f64 / n as f64);
    row(
        "blows thrown back, turns stolen, a match",
        "",
        format!("{:.2}, {:.2}", rare[0], rare[1]),
    );

    let fits = |seen: &[Seen]| percent(seen.iter().filter(|s| s.outcome.fits()).count(), seen.len());
    row(
        "seeds that fit, median pair",
        "> 12 %",
        format!("{:.1} %", median(seen.iter().map(|s| fits(s)).collect())),
    );
    let domes: Vec<f64> = (pairs.iter().zip(&seen))
        .filter(|((a, b), _)| has_dome(&KITS[*a]) || has_dome(&KITS[*b]))
        .map(|(_, s)| fits(s))
        .collect();
    row(
        "... pairs with a shield fighter, mean",
        "> 8 %",
        format!("{:.1} %", domes.iter().sum::<f64>() / domes.len().max(1) as f64),
    );
    row(
        "... pairs with no fit at all",
        "",
        format!("{}", seen.iter().filter(|s| fits(s) == 0.0).count()),
    );

    let worth = special_worth(&pairs, &seen);
    let of_level = |k: usize| median(worth.iter().filter_map(|w| w[k]).collect());
    row(
        "a special against an ordinary shot: LV2, LV3, LOW, median",
        "1.4 1.7 2.2",
        format!("{:.2}, {:.2}, {:.2}", of_level(0), of_level(1), of_level(2)),
    );
    let upside_down = worth
        .iter()
        .filter(|w| matches!(w[..2], [Some(two), Some(three)] if three < two))
        .count();
    row(
        "fighters whose LV3 is weaker than their LV2",
        "< 5",
        format!("{upside_down}"),
    );

    let mut shares = Vec::new();
    for bars in TWO_KO_TURNS {
        let seen = play(kits, &jobs(Setting { bars, ..s }), o.seeds, o.threads, Seen::of);
        let fits: Vec<bool> = seen
            .iter()
            .flatten()
            .filter(|s| s.outcome.fits())
            .filter_map(|s| s.opener_won)
            .collect();
        let opener = percent(fits.iter().filter(|&&won| won).count(), fits.len());
        shares.push(format!("{bars}: {opener:.0} ({})", fits.len()));
    }
    row(
        "the opener's share of the fits, % (fits), by bars",
        "35 to 65 %",
        shares.join("  "),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fixed small run gives the same numbers twice, and on 1, 2 or 4 threads: the matches of a few pairs at two
    /// settings, and the fighters' records and tally they make.
    #[test]
    fn same_numbers_on_any_threads() {
        let kits = powered(&compiled());
        let pairs = [(0, 1), (1, 0), (5, 30), (48, 2), (17, 9)];
        let settings = [
            Setting {
                bars: 30,
                balls: 3,
                cover: 0.5,
            },
            Setting {
                bars: 24,
                balls: 1,
                cover: 1.0,
            },
        ];
        let jobs: Vec<Job> = (settings.iter())
            .flat_map(|&setting| {
                (pairs.iter()).map(move |&pair| Job {
                    pair,
                    setting,
                    dmg_scale: 1.0,
                })
            })
            .collect();
        let one = play(kits, &jobs, 3, 1, Seen::of);
        assert_eq!(one.len(), jobs.len());
        assert!(one.iter().all(|o| o.len() == 3));
        for threads in [1, 2, 4] {
            assert_eq!(play(kits, &jobs, 3, threads, Seen::of), one, "{threads} threads");
        }
        let records = |seen: &[Vec<Seen>]| Fighters::of(&pairs, &seen[..pairs.len()], settings[0].clock(), 0.0);
        assert_eq!(records(&play(kits, &jobs, 3, 4, Seen::of)), records(&one));
        // each match is the engine's, with the kits' own powers
        let (a, b) = pairs[2];
        let s = Setup {
            names: [KITS[a].fighter.to_string(), KITS[b].fighter.to_string()],
            kits: [&KITS[a], &KITS[b]],
            bar: settings[0].bar(),
            clock: settings[0].clock(),
            handicap: [1.0, 1.0],
            dmg_scale: 1.0,
            seed: SEED0 + 1,
        };
        assert_eq!(one[2][1], Seen::of(&run(&s, false)));
    }

    /// The clocks of the sweep's bar counts are those counts, at their K.O. turns (design section 9).
    #[test]
    fn sweep_clocks() {
        for (bars, ko) in [
            (24, vec![10]),
            (30, vec![12, 13]),
            (37, vec![15, 16]),
            (44, vec![18, 19]),
        ] {
            let clock = Setting {
                bars,
                balls: 3,
                cover: 0.5,
            }
            .clock();
            assert_eq!((clock.bars, ko_turns(&clock)), (bars, ko));
        }
        for bars in TWO_KO_TURNS {
            assert_eq!(ko_turns(&clock_of(bars)).len(), 2, "{bars} bars");
        }
    }

    /// The sweep's sample: 420 ordered pairs, every kit side A of 7 and side B of 7, no kit against itself and no two
    /// pairs of the same two kits.
    #[test]
    fn sample_is_fair() {
        let pairs = sample_pairs();
        assert_eq!(pairs.len(), 420);
        for k in 0..KITS.len() {
            assert_eq!(pairs.iter().filter(|p| p.0 == k).count(), 7);
            assert_eq!(pairs.iter().filter(|p| p.1 == k).count(), 7);
        }
        let mut unordered: Vec<_> = pairs.iter().map(|&(a, b)| (a.min(b), a.max(b))).collect();
        unordered.sort_unstable();
        unordered.dedup();
        assert_eq!(unordered.len(), 420);
        assert_eq!(all_pairs().len(), 60 * 59);
    }

    /// One fighter's pairs are its own of all the pairs, each once: its share is the one the whole run gives it.
    #[test]
    fn one_fighters_pairs() {
        for k in [0, 17, KITS.len() - 1] {
            let mut its = pairs_of(k);
            its.sort_unstable();
            let of_all: Vec<_> = all_pairs().into_iter().filter(|&(a, b)| a == k || b == k).collect();
            assert_eq!(its, of_all);
        }
    }

    /// The power update: a fighter at half its wins keeps its power, one at 0.4 gains the root of 1.25, and none goes past
    /// 0.8 to 1.25; a special worth its aim keeps its number, one worth more loses the root of it, none goes past 0.6 to
    /// 1.8, and one too seldom fired keeps its own. A shield is to be worth two thirds, and a rewind has no number to
    /// move.
    #[test]
    fn power_update() {
        let place = |name: &str| KITS.iter().position(|k| k.fighter == name).expect("a kit");
        let (powers, mut shares) = (vec![[1.0; 4]; KITS.len()], vec![0.5; KITS.len()]);
        let mut worth = vec![[Some(1.4), Some(1.7), Some(2.2)]; KITS.len()];
        let (tuba, tables) = (place("TUBA"), place("TURNTABLES"));
        // (a kit whose three specials do nothing but hit)
        let hits_only = |k: &Kit| (k.specials.iter().zip(WORTH)).all(|(sp, worth)| aim_of(sp) == Some(worth));
        let hitter = KITS.iter().position(hits_only).expect("a kit that only hits");
        shares[hitter] = 0.4;
        shares[tuba] = 0.99;
        worth[hitter] = [Some(2.8), None, Some(0.01)];
        let new = update(&powers, &shares, &worth, None);
        assert_eq!(new[hitter], [1.118, 0.707, 1.0, 1.8]);
        assert_eq!(new[tuba][0], 0.8);
        for (k, kit) in KITS.iter().enumerate() {
            for (i, sp) in kit.specials.iter().enumerate() {
                match aim_of(sp) {
                    None => assert_eq!((k, new[k][i + 1]), (tables, 1.0)),
                    // (an LV3 of that kind is still to be worth a tenth more than its LV2)
                    Some(aim) if aim < WORTH[1] && i == 1 => assert_eq!(new[k][2], 0.952, "{}", sp.name),
                    Some(aim) if aim < WORTH[i] && k != hitter => assert_eq!(new[k][i + 1], 0.816, "{}", sp.name),
                    Some(_) => assert!(k == hitter || new[k][i + 1] == 1.0, "{}", sp.name),
                }
            }
        }
        // one fighter's alone: the others keep theirs
        let alone = update(&powers, &shares, &worth, Some(tuba));
        assert!((0..KITS.len()).all(|k| k == tuba || alone[k] == [1.0; 4]) && alone[tuba] == new[tuba]);
        assert_eq!((round3(1.23449), round3(0.0005)), (1.234, 0.001));
    }

    /// `data/power.json` as written: 60 keys sorted, each with four numbers of 3 decimals, reading back as those given.
    #[test]
    fn power_json_reads_back() {
        let powers: Vec<Powers> = (0..KITS.len())
            .map(|k| [0, 1, 2, 3].map(|i| round3(0.5 + (4 * k + i) as f64 / 137.0)))
            .collect();
        let json = power_json(&powers);
        let read: BTreeMap<String, Powers> = serde_json::from_str(&json).expect("the JSON parses");
        assert_eq!(read.len(), 60);
        for (k, kit) in KITS.iter().enumerate() {
            assert_eq!(read.get(kit.fighter), Some(&powers[k]), "{}", kit.fighter);
        }
        let keys: Vec<&str> = json.lines().filter_map(|l| l.split('"').nth(1)).collect();
        assert!(keys.windows(2).all(|w| w[0] < w[1]), "{keys:?}");
        assert!(json.starts_with("{\n  \"ACCORDION\": [") && json.ends_with("]\n}\n"));
        // what the engine plays is what the file says
        assert_eq!(powered(&compiled()), &KITS[..]);
    }

    /// The lead: a side takes it more than 50 HP ahead, and keeps it until the other is more than 50 ahead; taking it
    /// first is no change.
    #[test]
    fn lead_changes_with_hysteresis() {
        let mut lead = Lead::default();
        let mut changes = Vec::new();
        for (a, b) in [
            (1000.0, 1000.0),
            (1000.0, 960.0),
            (1000.0, 949.0),
            (930.0, 949.0),
            (905.0, 949.0),
            (880.0, 940.0),
            (880.0, 829.0),
            (880.0, 830.0),
            (700.0, 800.0),
        ] {
            lead.look([a, b]);
            changes.push((lead.side, lead.changes));
        }
        let (a, b) = (Some(Side::A), Some(Side::B));
        assert_eq!(
            changes,
            [
                (None, 0),
                (None, 0),
                (a, 0),
                (a, 0),
                (a, 0),
                (b, 1),
                (a, 2),
                (a, 2),
                (b, 3)
            ]
        );
    }

    /// The options: the desk's setting and 40 seeds by default; a bar count with no K.O. turn, a team size out of
    /// range, an unknown word and `--write` with `--sweep-only` are refused. `--only` names a fighter by its roster key
    /// and plays no sweep.
    #[test]
    fn options() {
        let parse = |args: &str| Opts::parse(args.split_whitespace().map(str::to_string));
        let o = parse("").expect("the defaults");
        assert_eq!(
            (o.setting, o.seeds, o.write, o.rounds, o.fighters, o.sweep, o.team),
            (
                Setting {
                    bars: 30,
                    balls: 3,
                    cover: 0.5
                },
                40,
                false,
                6,
                true,
                true,
                TEAM
            )
        );
        let o =
            parse("--bars 24 --balls 1 --cover 1 --seeds 5 --write --rounds 3 --no-sweep --threads 2 --team 1,2,3,4")
                .expect("all of them");
        assert_eq!((o.setting.bars, o.setting.balls, o.setting.cover), (24, 1, 1.0));
        assert_eq!(
            (o.seeds, o.write, o.rounds, o.sweep, o.threads, o.team),
            (5, true, 3, false, 2, [1.0, 2.0, 3.0, 4.0])
        );
        assert_eq!(o.dmg_scale(2), 2.0 / TEAM[1]);
        let o = parse("--only VOICE --write").expect("one fighter");
        assert_eq!(o.only.map(|k| KITS[k].fighter), Some("VOICE"));
        assert_eq!((o.write, o.fighters, o.sweep), (true, true, false));
        for bad in [
            "--bars 18",
            "--balls 5",
            "--cover 2",
            "--seeds 0",
            "--frob",
            "--write --sweep-only",
            "--team 1,2",
            "--only",
            "--only KAZOO",
            "--only VOICE --sweep-only",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
