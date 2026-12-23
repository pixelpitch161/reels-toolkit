use serde::Deserialize;

use super::*;
use crate::clock::Clock;
use crate::lineup::{Kind, Start};
use crate::luck::TestGame;
use crate::record::Plant;
use crate::record::Sign;
use crate::setup::Pick;
use crate::stage::Sq;

/// A fight that the test game played, and how it went.
#[derive(Deserialize)]
struct Case {
    kind: Kind,
    stage: String,
    map: Vec<String>,
    names: Vec<String>,
    sides: Vec<usize>,
    squares: Vec<[i8; 2]>,
    order: Vec<u8>,
    state: u32,
    bpm: f64,
    home: Vec<f64>,
    pace: f64,
    events: usize,
    hash: String,
    hp: Vec<u16>,
    winner: Option<u8>,
    turns: usize,
}

impl Case {
    fn all() -> Vec<Case> {
        serde_json::from_str(include_str!("../../tests/parity.json")).unwrap()
    }

    fn setup(&self) -> Setup {
        let mut names = vec![Vec::new(); self.order.len()];
        for (&side, name) in self.sides.iter().zip(&self.names) {
            names[side].push(name.clone());
        }
        let pick = Pick::from_words(&self.stage, &self.map).unwrap();
        let squares = self.squares.iter().map(|&[c, r]| Sq::new(c, r)).collect();
        let clock = Clock::of_tempo(self.bpm);
        let mut setup = Setup::new(self.kind, &names, pick, Start::Hand, Some(squares), clock, 0).unwrap();
        (setup.pace, setup.home) = (self.pace, self.home.clone());
        setup
    }

    fn play(&self) -> Match {
        let setup = self.setup();
        // The test game opens its specials for the turns that start, not hit, at or after their time, and stops after
        // its beat 240.
        let times = Times {
            lv2: setup.clock.first_turn(LV2_AT) + 1,
            lv3: setup.clock.first_turn(LV3_AT) + 1,
            last: 59,
        };
        let luck = Box::new(TestGame::new(self.state));
        Game::new(&setup, self.order.clone(), times, luck).play()
    }
}

/// What the test game writes down of a match, a line an event.
fn lines(m: &Match) -> Vec<String> {
    let copied = |sn: u32| m.log.iter().any(|e| e.sn == sn && matches!(e.what, What::Copy { .. }));
    let mut lines = Vec::new();
    for (i, e) in m.log.iter().enumerate() {
        let mut e = e.clone();
        let kept = match &mut e.what {
            What::Off { .. } | What::Gone { .. } => false,
            What::Boom { what, .. } => matches!(
                what,
                Plant::Echo { .. } | Plant::Pool { .. } | Plant::Years { .. } | Plant::Kettle { .. }
            ),
            // (its recorder loses a hug of the very first fighter; the one before it is what holds that one)
            What::On { sign: Sign::Hug, .. } => !matches!(m.log[i - 1].what, What::On { who: 0, .. }),
            // (and takes an ILL WIND that is played back for one of a single turn)
            What::On {
                sign: Sign::Weak, n, ..
            } => {
                if copied(e.sn) {
                    *n = 1;
                }
                true
            }
            _ => true,
        };
        if kept {
            lines.push(serde_json::to_string(&e).unwrap());
        }
    }
    lines
}

#[test]
fn as_the_test_game_plays_it() {
    let mut wrong = Vec::new();
    for (i, case) in Case::all().into_iter().enumerate() {
        let m = case.play();
        let lines = lines(&m);
        if let Ok(dir) = std::env::var("DIVE_LINES") {
            std::fs::write(format!("{dir}/{i}.txt"), lines.join("\n") + "\n").unwrap();
        }
        let hash = lines
            .iter()
            .flat_map(|l| l.bytes().chain(*b"\n"))
            .fold(0xcbf2_9ce4_8422_2325_u64, |hash, b| {
                (hash ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
            });
        let same = (lines.len(), format!("{hash:016x}")) == (case.events, case.hash)
            && (&m.hp, m.winner, m.turns.len()) == (&case.hp, case.winner, case.turns);
        if !same {
            wrong.push(i);
        }
    }
    assert!(
        wrong.is_empty(),
        "{} fights came out differently: {wrong:?}",
        wrong.len()
    );
}
