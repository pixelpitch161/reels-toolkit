//! Turns of real matches to look at: the bench ([`crate::check`] and `src/bin/show.rs`) plays match after match until
//! it has one for each attack it wants, ending as it wants.

use std::sync::Arc;

use bf_barfight::kit::{Form, Level};
use bf_barfight::{Match, Play, Turn};
use bf_content::{bar_match, starter};
use bf_core::fightfile::{BarSettings, FightFile, Game};
use bf_picture::page::strike::nth;

/// One of a fighter's four attacks: the ordinary one or a special.
pub type Which = Option<Level>;

/// The four, by the names the bench calls them.
pub const ATTACKS: [(Which, &str); 4] = [
    (None, "ordinary"),
    (Some(Level::Lv2), "lv2"),
    (Some(Level::Lv3), "lv3"),
    (Some(Level::Low), "low"),
];

/// How a turn ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// It hits a ball that stays.
    Hit,
    /// It pops the ball it hits first.
    Pop,
    /// A dome takes it.
    Dome,
    /// It hits one of its own.
    Friend,
    /// A note stops it.
    Note,
    /// It hits nothing.
    Miss,
    /// It hits three balls or more.
    Many,
}

/// The ends, by the names the bench calls them.
pub const ENDS: [(End, &str); 7] = [
    (End::Hit, "hit"),
    (End::Pop, "pop"),
    (End::Dome, "dome"),
    (End::Friend, "friend"),
    (End::Note, "note"),
    (End::Miss, "miss"),
    (End::Many, "many"),
];

/// Whether the turn is that attack.
pub fn plays(turn: &Turn, which: Which) -> bool {
    match (&turn.play, which) {
        (Play::Shot, None) => true,
        (Play::Special { level, .. }, Some(w)) => *level == w,
        _ => false,
    }
}

/// Whether the turn `k` is the ending `wanted` of an attack that has three by turns (0, 1 or 2, what its show asks
/// [`nth`] for); every turn is where none is asked for.
pub fn ends_as(m: &Match, k: usize, wanted: Option<usize>) -> bool {
    wanted.is_none_or(|n| nth(m, k) % 3 == n)
}

/// Whether the turn ends as `end` says; a plain hit is one on the one, on no friend and no dome, that shows its attack
/// well.
pub fn fits(m: &Match, turn: &Turn, end: End) -> bool {
    let mine: Vec<_> = turn.hits.iter().filter(|h| h.from_turn == turn.n).collect();
    let first = mine.first();
    let level_with_the_middle = (turn.aim.as_ref()).is_none_or(|a| (80.0..560.0).contains(&a.y));
    match end {
        End::Hit => {
            let many = m.balls.iter().filter(|b| b.side != turn.side).count() > 1;
            let every = matches!(
                turn.play,
                Play::Special {
                    form: Form::EveryBall,
                    ..
                }
            );
            mine.len() >= if every && many { 2 } else { 1 }
                && first.is_some_and(|h| h.t == turn.t_one && !h.popped)
                && mine.iter().all(|h| !h.friendly && !h.shielded)
                && level_with_the_middle
        }
        End::Pop => first.is_some_and(|h| h.popped && !h.friendly),
        End::Dome => first.is_some_and(|h| h.shielded),
        End::Friend => first.is_some_and(|h| h.friendly),
        End::Note => mine.is_empty() && turn.bites.iter().any(|b| b.t == turn.t_one),
        End::Miss => mine.is_empty() && turn.bites.is_empty(),
        End::Many => mine.len() >= 3,
    }
}

/// A starter Bar Fight between `pair`, side A's first, with `balls` a side at `bpm`.
///
/// # Errors
/// If the two are no pair of fighters.
pub fn fight(pair: [&str; 2], balls: u8, bpm: f64) -> Result<FightFile, String> {
    let mut ff = starter(pair[0], pair[1]).map_err(|e| e.to_string())?;
    ff.game = Game::BarFight;
    ff.bar = BarSettings {
        balls,
        ..BarSettings::DEFAULT
    };
    ff.tempo_bpm = bpm;
    Ok(ff)
}

/// Whom a fighter's turns are looked for against, one after the other: some attacks hardly ever come up against one
/// opponent (a low special needs its side to be nearly beaten first).
pub fn foes(name: &str) -> impl Iterator<Item = &'static str> {
    ["TRUMPET", "TUBA", "PIANO", "DRUMS", "BASS CLARINET", "VIOLIN"]
        .into_iter()
        .filter(move |foe| *foe != name)
}

/// Plays the matches of `ff` from seed 1 on, at most `most` of them, and shows `take` each with its seed until it wants
/// no more (gives `true`).
///
/// # Errors
/// If a match cannot be played.
pub fn matches(ff: &FightFile, most: u64, mut take: impl FnMut(&Arc<Match>, u64) -> bool) -> Result<(), String> {
    for seed in 1..=most {
        let m = Arc::new(bar_match(ff, seed).map_err(|e| e.to_string())?);
        if take(&m, seed) {
            return Ok(());
        }
    }
    Ok(())
}
