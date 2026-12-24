//! The two dials that the app turns by itself, with test fights of exactly this match-up on exactly this stage.
//!
//! Pace: everybody's hits together, so that a normal fight ends when the video needs it. Home: a stage may help the side
//! it suits, up to 60 wins out of 100 (in a Free For All up to a tenth more than its even share); only beyond that does
//! the other side hit harder, until it is no more than that.

use bf_core::dmath;

use crate::clock::{KO_WINDOW, VIDEO};
use crate::judge::judge;
use crate::play::run_started_by;
use crate::record::{Match, Turn};
use crate::setup::Setup;

/// How many fights a round of [`dial`] plays and how many rounds it takes to come close, and how many fights then say
/// how it goes with the dials it has found.
const ROUND: u32 = 50;
const ROUNDS: u32 = 4;
const LAST: u32 = 100;

/// Up to how much too long or short a fight counts fully, as a logarithm: a little less than the video has left.
const FAR: f64 = 0.15;

/// The two dials of one match-up on one stage, as a fight file keeps them, and how its fights go with them.
#[derive(Clone, Debug, PartialEq)]
pub struct Dials {
    /// Pace: how hard everybody hits.
    pub pace: f64,
    /// Home: how hard each side hits.
    pub home: Vec<f64>,
    /// How its fights go with them.
    pub form: Form,
}

/// How the fights of a set-up go: shares from 0 to 1 over `fights` of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Form {
    /// How many fights that says something about.
    pub fights: u32,
    /// Somebody won before the video was over.
    pub ended: f64,
    /// The last knock-out landed when the video needs it.
    pub on_time: f64,
    /// Find fights would keep it ([`crate::judge::Verdict::fits`]).
    pub fits: f64,
    /// Each side's share of those that ended.
    pub wins: Vec<f64>,
    /// The middle fight's last knock-out, in seconds; the video's whole length when it has none.
    pub length: f64,
    /// Specials a fight.
    pub specials: f64,
}

/// What is wrong with a match-up on this stage even with its dials set, for the desk to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    /// This side wins far too often.
    Unfair {
        /// The side.
        side: u8,
    },
    /// Its fights hardly ever end before the video does.
    TooSlow,
    /// Its fights are hardly ever long enough.
    TooFast,
}

/// How `fights` fights of this set-up go: their seeds count up from its own, and the sides take turns to start.
pub fn form(setup: &Setup, fights: u32) -> Form {
    let seed = |i: u32| setup.seed.wrapping_add(i.into());
    tally(setup, (0..fights).map(seed)).form()
}

/// Finds the dials of a match-up on its stage. The set-up's own pace and home are the first guess, and its seed doesn't
/// matter. Between two rounds of test fights it asks `stop`, and gives back the best it knows when that says so.
pub fn dial(setup: &Setup, stop: &dyn Fn() -> bool) -> Dials {
    let mut search = Search {
        now: setup.clone(),
        tried: Vec::new(),
    };
    search.come_close(stop);
    if setup.heads() == 2 {
        search.look_round(stop);
    }
    if !stop() {
        search.take_the_best();
        search.play(LAST);
    }
    search.done()
}

/// The dials so far, and what the test fights have said about them.
struct Search {
    /// The set-up with the dials so far.
    now: Setup,
    /// All dials that it has played some fights with, and how they went.
    tried: Vec<(f64, Vec<f64>, Tally)>,
}

impl Search {
    /// Plays some new test fights with the dials as they are.
    fn play(&mut self, fights: u32) {
        let round = self.tried.len() as u64 + 1;
        let seeds = (0..fights).map(|i| 1_000_003 * round + 7919 * u64::from(i));
        let tally = tally(&self.now, seeds);
        self.tried.push((self.now.pace, self.now.home.clone(), tally));
    }

    /// The last dials it has played with.
    fn done(mut self) -> Dials {
        let (pace, home, tally) = self.tried.pop().expect("a round of fights");
        Dials {
            pace,
            home,
            form: tally.form(),
        }
    }

    /// Sets the pace so that a normal fight ends in the middle of the time for the last knock-out, and every side's
    /// Home so that nobody wins too often.
    fn come_close(&mut self, stop: &dyn Fn() -> bool) {
        let reach = reach(&self.now);
        // What all rounds say: the pace it takes, and how often each side would win with even homes, as logarithms.
        let nothing = || (Mean::new(1), Mean::new(self.now.sides.len()));
        let (mut pace, mut own) = nothing();
        for _ in 0..ROUNDS {
            self.play(ROUND);
            if stop() {
                return;
            }
            let (_, _, tally) = &self.tried[self.tried.len() - 1];
            let late = tally.late();
            if late.abs() > FAR {
                // (fights of quite another length say little about these)
                (pace, own) = (Mean::new(1), Mean::new(self.now.sides.len()));
            }
            pace.add(&[dmath::ln(self.now.pace) + late], 1.0);
            own.add(&tally.chances(&self.now.home, reach), tally.ends.len() as f64);
            self.now.pace = dmath::exp(pace.mean()[0]);
            self.now.home = homes(&own.mean(), reach, most(self.now.sides.len()));
        }
    }

    /// One on one there is so little luck that nearly all fights end on the same turn or two, and a slightly other pace
    /// makes them the right ones, or another side win: tries some on both sides of this one.
    fn look_round(&mut self, stop: &dyn Fn() -> bool) {
        let middle = self.now.pace;
        for k in -4..=4 {
            if stop() {
                return;
            }
            self.now.pace = middle * (1.0 + 0.02 * f64::from(k));
            self.play(40);
        }
        self.take_the_best();
        let reach = reach(&self.now);
        for _ in 0..2 {
            let mut own = Mean::new(2);
            for (pace, home, tally) in &self.tried {
                own.add(
                    &tally.chances(home, reach),
                    self.near(*pace, home) * tally.ends.len() as f64,
                );
            }
            self.now.home = homes(&own.mean(), reach, most(2));
            self.play(ROUND);
        }
    }

    /// How much fights with these dials say about those with the ones that are set now: all to nothing, 1 to 0.
    fn near(&self, pace: f64, home: &[f64]) -> f64 {
        let off = |a: f64, b: f64| dmath::ln(a / b).abs();
        let far = off(pace, self.now.pace) + 2.0 * off(home[0], self.now.home[0]);
        (1.0 - far / 0.04).max(0.0)
    }

    /// Sets the best of all dials that it has tried: those with which the most fights fit, or at least end on time,
    /// unless a side wins too often. Fights with nearly the same dials count too: that is less luck, and safer.
    fn take_the_best(&mut self) {
        let mut best = (f64::NEG_INFINITY, self.now.clone());
        for (pace, home, _) in &self.tried {
            self.now = self.now.with_dials(*pace, home);
            let (mut fights, mut fits, mut wins) = (0.0, 0.0, Mean::new(home.len()));
            for (pace, home, tally) in &self.tried {
                let near = self.near(*pace, home);
                fights += near * f64::from(tally.fights);
                fits += near * (0.8 * f64::from(tally.fits) + 0.2 * f64::from(tally.on_time));
                let shares: Vec<f64> = tally
                    .wins
                    .iter()
                    .map(|&w| f64::from(w) / tally.ends.len().max(1) as f64)
                    .collect();
                wins.add(&shares, near * tally.ends.len() as f64);
            }
            let top = wins.mean().into_iter().fold(0.0, f64::max);
            // (even where one side wins nearly always, a pace that is right is better than one that isn't)
            let good = fits / fights * (1.0 - 3.0 * (top - most(home.len()))).clamp(0.1, 1.0);
            if good > best.0 {
                best = (good, self.now.clone());
            }
        }
        self.now = best.1;
    }
}

/// How often a side may win: up to 60 of 100, in a Free For All up to a tenth more than its even share.
fn most(sides: usize) -> f64 {
    if sides == 2 { 0.6 } else { 1.0 / sides as f64 + 0.1 }
}

/// How much more often a side wins that hits a little harder: how much the logarithm of its chances grows with the one
/// of its strength. The more fighters there are, the less the strength of one side decides (measured with a hundred
/// thousand fights of every kind).
fn reach(setup: &Setup) -> f64 {
    match (setup.sides.len(), setup.heads()) {
        (2, 2) => 12.8,
        (2, 4) => 8.8,
        (2, 6) => 6.9,
        (2, _) => 5.5,
        (3, _) => 3.3,
        (4, _) => 2.3,
        _ => 1.8,
    }
}

/// Every side's Home so that nobody wins more than `most`, from the logarithms of everybody's chances with even homes:
/// only who would win more hits softer, and the others that much harder.
fn homes(own: &[f64], reach: f64, most: f64) -> Vec<f64> {
    let odds = |p: f64| dmath::ln(p / (1.0 - p));
    let mut home = vec![0.0; own.len()];
    for _ in 0..30 {
        let chances: Vec<f64> = own.iter().zip(&home).map(|(a, x)| dmath::exp(a + reach * x)).collect();
        let all: f64 = chances.iter().sum();
        for (x, chance) in home.iter_mut().zip(chances) {
            *x -= (odds(chance / all) - odds(most)).max(0.0) / reach;
        }
    }
    let middle = home.iter().sum::<f64>() / home.len() as f64;
    home.iter().map(|x| dmath::exp(x - middle)).collect()
}

/// The mean of some numbers, several at once.
struct Mean {
    sum: Vec<f64>,
    weight: f64,
}

impl Mean {
    fn new(numbers: usize) -> Mean {
        Mean {
            sum: vec![0.0; numbers],
            weight: 0.0,
        }
    }

    fn add(&mut self, numbers: &[f64], weight: f64) {
        self.weight += weight;
        for (sum, x) in self.sum.iter_mut().zip(numbers) {
            *sum += weight * x;
        }
    }

    fn mean(&self) -> Vec<f64> {
        self.sum.iter().map(|sum| sum / self.weight.max(1e-9)).collect()
    }
}

/// What the desk has to say about a match-up on this stage once its dials are set, if anything.
pub fn trouble(dials: &Dials) -> Option<Trouble> {
    let form = &dials.form;
    let most = if form.wins.len() == 2 {
        0.7
    } else {
        1.0 / form.wins.len() as f64 + 0.25
    };
    let far_too_often = (0u8..).zip(&form.wins).find(|&(_, &p)| p > most);
    if form.on_time < 0.1 {
        return Some(if form.length < KO_WINDOW.0 {
            Trouble::TooFast
        } else {
            Trouble::TooSlow
        });
    }
    far_too_often.map(|(side, _)| Trouble::Unfair { side })
}

/// Some fights of one set-up, counted.
#[derive(Default)]
struct Tally {
    fights: u32,
    on_time: u32,
    fits: u32,
    specials: usize,
    wins: Vec<u32>,
    /// When every fight that ended did, in seconds.
    ends: Vec<f64>,
    /// How much more pace every fight would have needed, as a logarithm: endless when it never ended.
    late: Vec<f64>,
}

fn tally(setup: &Setup, seeds: impl Iterator<Item = u64>) -> Tally {
    let sides = setup.sides.len();
    let mut all = Tally {
        wins: vec![0; sides],
        ..Tally::default()
    };
    for (i, seed) in seeds.enumerate() {
        all.add(&run_started_by(&setup.with_seed(seed), (i % sides) as u8));
    }
    all
}

impl Tally {
    fn add(&mut self, m: &Match) {
        let verdict = judge(m);
        self.fights += 1;
        self.on_time += u32::from(verdict.on_time);
        self.fits += u32::from(verdict.fits());
        self.specials += m.turns.iter().filter_map(Turn::special).count();
        if let (Some(side), Some(end)) = (m.winner, m.t_ko()) {
            self.wins[usize::from(side)] += 1;
            self.ends.push(end);
            let wanted = (KO_WINDOW.0 + KO_WINDOW.1) / 2.0;
            // (nobody hits in the first bar)
            let bar = m.clock.bar;
            self.late.push(1.08 * dmath::ln((end - bar) / (wanted - bar)));
        } else {
            self.late.push(f64::INFINITY);
        }
    }

    /// How much more pace these fights need, as a logarithm: a mean of all of them, but one that is far too long or too
    /// short counts no more than any other that is.
    fn late(&self) -> f64 {
        let mut mean = 0.0;
        for _ in 0..30 {
            let off = self.late.iter().map(|x| (x - mean).clamp(-FAR, FAR));
            mean += off.sum::<f64>() / self.late.len().max(1) as f64;
        }
        // (when hardly any of them ends, nobody knows how far it is)
        mean.min(0.5)
    }

    /// The logarithms of how often every side would win with even homes.
    fn chances(&self, home: &[f64], reach: f64) -> Vec<f64> {
        let all = self.ends.len() as f64 + 0.5 * self.wins.len() as f64;
        let own = |(&wins, &home): (&u32, &f64)| dmath::ln((f64::from(wins) + 0.5) / all) - reach * dmath::ln(home);
        self.wins.iter().zip(home).map(own).collect()
    }

    /// The middle fight's end, in seconds; that of the video for one that has none.
    fn middle(&self) -> f64 {
        let mut ends = self.ends.clone();
        ends.resize(self.fights.max(1) as usize, VIDEO);
        ends.sort_by(f64::total_cmp);
        let n = ends.len();
        (ends[(n - 1) / 2] + ends[n / 2]) / 2.0
    }

    fn form(&self) -> Form {
        let share = |n: u32| f64::from(n) / f64::from(self.fights.max(1));
        let ended = self.ends.len() as u32;
        Form {
            fights: self.fights,
            ended: share(ended),
            on_time: share(self.on_time),
            fits: share(self.fits),
            wins: self
                .wins
                .iter()
                .map(|&n| f64::from(n) / f64::from(ended.max(1)))
                .collect(),
            length: self.middle(),
            specials: self.specials as f64 / f64::from(self.fights.max(1)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::setup::a_duel;

    #[test]
    fn the_dials_bring_a_fight_home_on_time() {
        // (as a user would leave them after another match-up)
        let setup = a_duel("TRUMPET", "TUBA").with_dials(4.0, &[1.0, 1.0]);
        let before = form(&setup, 100);
        let dials = dial(&setup, &|| false);
        let after = form(&setup.with_dials(dials.pace, &dials.home), 100);
        assert!(
            before.on_time < 0.1 && after.on_time > 0.3,
            "{before:?}, then {after:?}"
        );
        assert!(after.wins.iter().all(|&p| p < 0.75), "{after:?}");
        assert_eq!(trouble(&dials), None, "{dials:?}");
        // The seed of the set-up doesn't change them.
        assert_eq!(dial(&setup.with_seed(99), &|| false), dials);
    }

    #[test]
    fn home_makes_up_for_strength() {
        let even = a_duel("TRUMPET", "TUBA");
        let before = dial(&even, &|| false);
        assert!(before.home.iter().all(|h| (h - 1.0).abs() < 0.05), "{before:?}");
        // The same two, but one of them hits a tenth harder.
        let mut uneven = even.clone();
        uneven.even[1] *= 1.1;
        let after = dial(&uneven, &|| false);
        assert!(after.home[1] < before.home[1] - 0.02, "{before:?}, then {after:?}");
        assert!(after.form.wins[1] < 0.7, "{after:?}");
    }

    #[test]
    fn what_is_wrong_with_a_match_up() {
        let said = |on_time: f64, length: f64, wins: &[f64]| {
            let form = Form {
                fights: 100,
                ended: 1.0,
                on_time,
                fits: on_time,
                wins: wins.to_vec(),
                length,
                specials: 10.0,
            };
            let home = vec![1.0; wins.len()];
            trouble(&Dials { pace: 1.0, home, form })
        };
        assert_eq!(said(0.3, 51.0, &[0.4, 0.6]), None);
        assert_eq!(said(0.3, 51.0, &[0.2, 0.8]), Some(Trouble::Unfair { side: 1 }));
        assert_eq!(said(0.3, 51.0, &[0.5, 0.1, 0.4]), None);
        assert_eq!(
            said(0.3, 51.0, &[0.6, 0.1, 0.1, 0.2]),
            Some(Trouble::Unfair { side: 0 })
        );
        assert_eq!(said(0.05, 40.0, &[0.2, 0.8]), Some(Trouble::TooFast));
        assert_eq!(said(0.05, 61.0, &[0.5, 0.5]), Some(Trouble::TooSlow));
    }

    #[test]
    fn it_stops_when_it_is_told_to() {
        let setup = a_duel("HARP", "DRUMS");
        let dials = dial(&setup, &|| true);
        assert_eq!((dials.pace, dials.form.fights), (setup.pace, ROUND));
        assert_eq!(dials.home, [1.0, 1.0]);
    }
}
