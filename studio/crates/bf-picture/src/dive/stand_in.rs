//! Until the render plays the full health rules itself: a new record made from an old fight. Goes with the first
//! version's engine.

use bf_dive::lineup::Kind;
use bf_dive::record::{Event, FighterInfo, Match, Out, What};
use bf_dive::stage::{Sq, StageMap};
use bf_stagedive::lineup::Kind as OldKind;
use bf_stagedive::record::{self as old, Match as Old};

/// An old fight as a record of the full health rules in which only the line-up, who is out and the winner are filled in:
/// nobody has a turn, so in its picture nobody moves, hits or dives.
pub fn new_match(m: &Old) -> Match {
    let clock = bf_dive::clock::Clock::of_tempo(m.clock.bpm);
    let outs: Vec<Out> = (m.turns.iter())
        .flat_map(|turn| turn.outs.iter().map(move |o| (turn.n, o)))
        .map(|(sn, o)| Out {
            beat: clock.beat_of(o.t),
            sn,
            who: o.who,
            by: o.by,
        })
        .collect();
    let fighter = |f: &old::FighterInfo| FighterInfo {
        side: f.side,
        name: f.name.clone(),
        size: bf_dive::kit::kit(&f.name).map_or(bf_dive::kit::Size::Medium, |k| k.size),
        start: Sq {
            c: f.start.c,
            r: f.start.r,
        },
    };
    Match {
        kind: match m.kind {
            OldKind::Duel => Kind::Duel,
            OldKind::Squads | OldKind::Pairs => Kind::Teams,
            OldKind::FreeForAll => Kind::FreeForAll,
        },
        stage: StageMap::square(m.stage),
        seed: m.seed,
        clock,
        fighters: m.fighters.iter().map(fighter).collect(),
        order: m.order.clone(),
        turns: Vec::new(),
        log: (outs.iter())
            .map(|o| Event {
                beat: o.beat,
                sn: o.sn,
                what: What::Out { who: o.who, by: o.by },
            })
            .collect(),
        lights: Vec::new(),
        hp: (0..m.fighters.len())
            .map(|f| if outs.iter().any(|o| o.who == f) { 0 } else { 1000 })
            .collect(),
        outs,
        winner: m.winner,
    }
}
