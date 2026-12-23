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

/// How many fights a round of [`dial`] plays, and how many rounds it takes at most.
const ROUND: u32 = 60;
const ROUNDS: u32 = 10;

/// How long a fight counts that doesn't end, in seconds.
const ENDLESS: f64 = 90.0;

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
    tally(setup, (0..fights).map(seed)).form(setup)
}

/// Finds the dials of a match-up on its stage. The set-up's own pace and home are the first guess, and its seed doesn't
/// matter. Between two rounds of test fights it asks `stop`, and gives back the best it knows when that says so.
pub fn dial(setup: &Setup, stop: &dyn Fn() -> bool) -> Dials {
    let sides = setup.sides.len();
    let fair = 1.0 / sides as f64;
    let most = if sides == 2 { 0.6 } else { fair + 0.1 };
    let goal = (KO_WINDOW.0 + KO_WINDOW.1) / 2.0 - 4.0 * setup.clock.beat();
    let mut pace = setup.pace;
    let mut home: Vec<f64> = setup.home.iter().map(|&h| dmath::ln(h)).collect();
    // (for two sides: between which two the first one's Home has to be, and how far to go while one of them is open)
    let (mut low, mut high, mut step) = (f64::NEG_INFINITY, f64::INFINITY, 0.1);
    let mut round = 0;
    loop {
        let now = setup.with_dials(pace, &home.iter().map(|&x| dmath::exp(x)).collect::<Vec<_>>());
        let seed = |i: u32| 1_000_003 * u64::from(round + 1) + 7919 * u64::from(i);
        let tally = tally(&now, (0..ROUND).map(seed));
        let form = tally.form(&now);
        let length = (tally.middle(ENDLESS) - 4.0 * setup.clock.beat()) / goal;
        let best = form.wins.iter().copied().fold(0.0, f64::max);
        let late = (length - 1.0).abs() > 0.025;
        round += 1;
        if best <= most && !late || round == ROUNDS || stop() {
            return Dials {
                pace: now.pace,
                home: now.home,
                form,
            };
        }
        if late {
            let power = if round <= 3 { 1.0 } else { 0.7 };
            pace = (pace * dmath::pow(length, power)).clamp(0.1, 8.0);
        }
        if best <= most {
            continue;
        }
        if sides == 2 {
            let x = home[0];
            if form.wins[0] > most {
                high = high.min(x);
                home[0] = if low.is_finite() { (low + high) / 2.0 } else { x - step };
            } else {
                low = low.max(x);
                home[0] = if high.is_finite() { (low + high) / 2.0 } else { x + step };
            }
            if high - low < 0.01 {
                (low, high) = (low - 0.04, high + 0.04);
            }
            step *= 1.6;
            home[1] = -home[0];
        } else {
            let far = 0.9 / (1.0 + 0.25 * f64::from(round - 1));
            for (x, p) in home.iter_mut().zip(&form.wins) {
                *x += far * (fair - p);
            }
            let middle = home.iter().sum::<f64>() / sides as f64;
            home.iter_mut().for_each(|x| *x -= middle);
        }
    }
}

/// What the desk has to say about a match-up on this stage once its dials are set, if anything.
pub fn trouble(dials: &Dials) -> Option<Trouble> {
    let form = &dials.form;
    let most = if form.wins.len() == 2 {
        0.7
    } else {
        1.0 / form.wins.len() as f64 + 0.2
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
        }
    }

    /// The middle fight's end, in seconds, when one that has none is as good as `endless` long.
    fn middle(&self, endless: f64) -> f64 {
        let mut ends = self.ends.clone();
        ends.resize(self.fights.max(1) as usize, endless);
        ends.sort_by(f64::total_cmp);
        let n = ends.len();
        (ends[(n - 1) / 2] + ends[n / 2]) / 2.0
    }

    fn form(&self, setup: &Setup) -> Form {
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
            length: self.middle(setup.clock.bar * f64::from(setup.clock.bars)).min(VIDEO),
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
    fn it_stops_when_it_is_told_to() {
        let setup = a_duel("HARP", "DRUMS");
        let dials = dial(&setup, &|| true);
        assert_eq!((dials.pace, dials.form.fights), (setup.pace, ROUND));
        assert_eq!(dials.home, [1.0, 1.0]);
    }
}
