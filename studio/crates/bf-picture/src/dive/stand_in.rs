//! Until the picture reads the full health rules itself: the old record made from the new one, and the new one from
//! an old fight. The stage, the camera and the fighters still read the first version's [`Old`]; the top bar, the names,
//! the numbers and the cards read [`Match`]. Goes with the first version's engine.

use bf_dive::lineup::Kind;
use bf_dive::record::{Event, FighterInfo, How, Match, Out, Turn, What};
use bf_dive::stage::{Sq, StageMap};
use bf_stagedive::kit::Size;
use bf_stagedive::lineup::Kind as OldKind;
use bf_stagedive::power::What as Did;
use bf_stagedive::record::{self as old, Match as Old, TurnPlay};
use bf_stagedive::stage::Sq as OldSq;
use bf_stagedive::time::Clock as OldClock;
use bf_stagedive::world::{MoveEnd, Moved};

/// How many beats somebody who is knocked out flies until the crowd has it.
const FLIGHT: f64 = 2.0;
/// How many beats a push or a leap takes.
const PUSH: f64 = 0.5;

/// Who stands where in `m`, as the first version's match: a quiet turn each, its steps, everybody's moves and who dives
/// into the crowd, on a square stage that holds the whole one. Nobody winds up and nothing strikes.
pub fn old_match(m: &Match) -> Old {
    let side = m.stage.w().max(m.stage.h());
    let mut at: Vec<Sq> = m.fighters.iter().map(|f| f.start).collect();
    let turns: Vec<old::Turn> = m.turns.iter().map(|turn| quiet(m, turn, side, &mut at)).collect();
    let last = m.outs.last().filter(|_| m.winner.is_some());
    Old {
        kind: match m.kind {
            Kind::Duel => OldKind::Duel,
            Kind::Teams => OldKind::Squads,
            Kind::FreeForAll => OldKind::FreeForAll,
        },
        stage: side,
        seed: m.seed,
        clock: OldClock::of_tempo(m.clock.bpm),
        fighters: (m.fighters.iter())
            .map(|f| old::FighterInfo {
                side: f.side,
                name: f.name.clone(),
                size: Size::Medium,
                start: sq(f.start),
            })
            .collect(),
        order: m.order.clone(),
        turns,
        unlocks: Vec::new(),
        rounds: Vec::new(),
        winner: m.winner,
        ko_turn: last.map(|o| o.sn),
        t_ko: last.map(|o| m.clock.at(o.beat + FLIGHT)),
    }
}

fn sq(s: Sq) -> OldSq {
    OldSq::new(s.c, s.r)
}

/// One turn without a strike; `at` where everybody stands, kept up.
fn quiet(m: &Match, turn: &Turn, side: u8, at: &mut [Sq]) -> old::Turn {
    let (mut steps, mut events, mut outs) = (Vec::new(), Vec::new(), Vec::new());
    for e in m.log.iter().filter(|e| e.sn == turn.sn) {
        let t = m.clock.at(e.beat);
        let mut happen = |len: f64, what: Did| {
            events.push(old::TimedEvent {
                t: m.clock.at(e.beat + len),
                t_strike: t,
                what,
            });
        };
        match e.what {
            What::Move { who, to, how } => {
                if how == How::Step && who == turn.who {
                    steps.push((t, sq(to)));
                } else {
                    let path = vec![sq(at[who]), sq(to)];
                    let end = MoveEnd::Stopped;
                    happen(PUSH, Did::Leapt(Moved { who, path, end }));
                }
                at[who] = to;
            }
            What::Swap { who, with } => {
                for (f, g) in [(who, with), (with, who)] {
                    let path = vec![sq(at[f]), sq(at[g])];
                    let end = MoveEnd::Stopped;
                    happen(PUSH, Did::Leapt(Moved { who: f, path, end }));
                }
                at.swap(who, with);
            }
            What::Out { who, by } => {
                let from = sq(at[who]);
                let over = OldSq::new(from.c, side as i8 - 1);
                let path = (from.r..=over.r).map(|r| OldSq::new(from.c, r)).collect();
                let end = MoveEnd::Out { over, hole: false };
                happen(FLIGHT, Did::Moved(Moved { who, path, end }));
                outs.push(old::Out {
                    t: m.clock.at(e.beat + FLIGHT),
                    who,
                    by,
                    over,
                    hole: false,
                    friendly: false,
                });
            }
            _ => {}
        }
    }
    old::Turn {
        n: turn.sn,
        round: 1,
        side: turn.side,
        mover: Some(turn.who),
        t_start: m.clock.at(turn.start()),
        t_one: m.clock.at(turn.hit()),
        t_end: m.clock.at(turn.hit() + 1.0),
        play: TurnPlay::Over,
        pops: Vec::new(),
        steps,
        events,
        falls: Vec::new(),
        outs,
        on_stage: Vec::new(),
        teetering: Vec::new(),
        floor: old::Floor::default(),
    }
}

/// An old fight as a record of the full health rules in which only the line-up, the dives and the winner are filled in:
/// everybody keeps its health, and nobody has a turn.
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dive::fixtures::{many, recorded};
    use crate::dive::places::Places;

    /// Everybody stands where the record has it as every turn hits (what moves on the big beat has not landed then).
    #[test]
    fn everybody_stands_where_the_record_has_it() {
        for m in recorded().iter().chain(&many()[..80]) {
            let places = Places::new(&old_match(m));
            let mut at: Vec<Option<Sq>> = m.fighters.iter().map(|f| Some(f.start)).collect();
            let mut log = m.log.iter().peekable();
            for turn in &m.turns {
                while let Some(e) = log.next_if(|e| e.beat < turn.hit() - 0.6) {
                    match e.what {
                        What::Move { who, to, .. } => at[who] = Some(to),
                        What::Swap { who, with } => at.swap(who, with),
                        What::Out { who, .. } => at[who] = None,
                        _ => {}
                    }
                }
                let t = m.clock.at(turn.hit() - 0.05);
                for (f, at) in at.iter().enumerate().filter(|(_, at)| at.is_some()) {
                    // (one that moves in the last half beat is on its way)
                    let near = |e: &&Event| (e.beat - turn.hit() + 0.35).abs() < 0.36;
                    let moves = |e: &Event| match e.what {
                        What::Move { who, .. } => who == f,
                        What::Swap { who, with } => who == f || with == f,
                        _ => false,
                    };
                    if !m.log.iter().filter(near).any(moves) {
                        let has = places.at(f, t).map(|s| (s.c, s.r));
                        assert_eq!(
                            has,
                            at.map(|s| (s.c, s.r)),
                            "{:?} {} turn {}: {f}",
                            m.kind,
                            m.seed,
                            turn.sn
                        );
                    }
                }
            }
        }
    }
}
