//! Where each fighter stands, turn by turn: the record's steps, slides, swaps, throws, leaps, rewinds, outs and round
//! cards played back into one list of changes per fighter, so the picture can ask which square a fighter is on at
//! any time. A change takes effect when it lands; a fighter off the stage has no square.

use bf_stagedive::power::What;
use bf_stagedive::record::{Match, TimedEvent, Turn, TurnPlay};
use bf_stagedive::stage::Sq;
use bf_stagedive::world::Moved;

/// Every fighter's squares over the match.
#[derive(Clone, Debug, PartialEq)]
pub struct Places {
    /// Per fighter, its changes in time order: from when, and its square (`None`: off the stage).
    changes: Vec<Vec<(f64, Option<Sq>)>>,
}

/// One change, before it is applied.
enum Change {
    /// A fighter onto a square, or off the stage.
    Set(usize, Option<Sq>),
    /// Two fighters trading squares.
    Swap(usize, usize),
}

impl Places {
    /// The places of the recorded match `m` (paths left out when it was not recorded are skipped).
    pub fn new(m: &Match) -> Places {
        let starts: Vec<Option<Sq>> = m.fighters.iter().map(|f| Some(f.start)).collect();
        let mut changes: Vec<Vec<(f64, Option<Sq>)>> = starts.iter().map(|&s| vec![(f64::NEG_INFINITY, s)]).collect();
        let mut now = starts.clone();
        for turn in &m.turns {
            let mut list = turn_changes(turn);
            if let TurnPlay::RoundCard { .. } = turn.play {
                // back on the start squares at its end, for a round on a clean stage
                for (f, &s) in starts.iter().enumerate() {
                    list.push((turn.t_end, Change::Set(f, s)));
                }
            }
            // in time order; at one time in the order they were listed
            list.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (t, change) in list {
                let set: Vec<(usize, Option<Sq>)> = match change {
                    Change::Set(f, s) => vec![(f, s)],
                    Change::Swap(a, b) => vec![(a, now[b]), (b, now[a])],
                };
                for (f, s) in set {
                    if f < now.len() {
                        now[f] = s;
                        changes[f].push((t, s));
                    }
                }
            }
        }
        Places { changes }
    }

    /// Fighter `f`'s square at `t`, or `None` when it is off the stage (or there is no such fighter).
    pub fn at(&self, f: usize, t: f64) -> Option<Sq> {
        let list = self.changes.get(f)?;
        let i = list.partition_point(|&(from, _)| from <= t);
        list[i.max(1) - 1].1
    }

    /// When fighter `f` came onto the square it stands on at `t` (minus infinity when it has stood there from the
    /// start), or `None` when it is off the stage.
    pub fn arrived(&self, f: usize, t: f64) -> Option<f64> {
        let list = self.changes.get(f)?;
        let mut i = list.partition_point(|&(from, _)| from <= t).max(1) - 1;
        let sq = list[i].1?;
        while i > 0 && list[i - 1].1 == Some(sq) {
            i -= 1;
        }
        Some(list[i].0)
    }

    /// The fighters on the stage at `t` and their squares, in fighter order.
    pub fn on_stage(&self, t: f64) -> Vec<(usize, Sq)> {
        (0..self.changes.len())
            .filter_map(|f| self.at(f, t).map(|s| (f, s)))
            .collect()
    }
}

/// A turn's changes, in the order they happen at one time: the pops, the steps, the play, the floor giving way,
/// then the outs.
fn turn_changes(turn: &Turn) -> Vec<(f64, Change)> {
    let mut list = Vec::new();
    events_changes(&turn.pops, &mut list);
    if let Some(mover) = turn.mover {
        list.extend(turn.steps.iter().map(|&(t, s)| (t, Change::Set(mover, Some(s)))));
    }
    events_changes(&turn.events, &mut list);
    for o in &turn.outs {
        list.push((o.t, Change::Set(o.who, None)));
    }
    list
}

/// The squares the events move fighters onto, each when it lands.
fn events_changes(events: &[TimedEvent], list: &mut Vec<(f64, Change)>) {
    let onto = |t: f64, m: &Moved| m.path.last().map(|&last| (t, Change::Set(m.who, Some(last))));
    for e in events {
        match &e.what {
            What::Moved(m) | What::Thrown(m) | What::Leapt(m) => list.extend(onto(e.t, m)),
            What::Rewound(back) => list.extend(back.iter().filter_map(|m| onto(e.t, m))),
            What::Swapped { a, b } => list.push((e.t, Change::Swap(*a, *b))),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::matches;
    use super::*;

    #[test]
    fn fighters_start_on_their_squares_and_the_fallen_leave() {
        for m in matches() {
            let places = Places::new(m);
            for (f, info) in m.fighters.iter().enumerate() {
                assert_eq!(places.at(f, 0.0), Some(info.start));
            }
            for turn in &m.turns {
                for o in &turn.outs {
                    assert_eq!(places.at(o.who, o.t), None, "{:?}: out at {}", o, o.t);
                }
                // nobody shares a square
                let on = places.on_stage(turn.t_end - 1e-6);
                let mut squares: Vec<Sq> = on.iter().map(|&(_, s)| s).collect();
                squares.sort();
                squares.dedup();
                assert_eq!(squares.len(), on.len(), "turn {}", turn.n);
                // the record's head count agrees
                let mut by_side = vec![0u8; turn.on_stage.len()];
                for &(f, _) in &on {
                    by_side[m.fighters[f].side as usize] += 1;
                }
                if !matches!(turn.play, TurnPlay::RoundCard { .. }) {
                    assert_eq!(by_side, turn.on_stage, "turn {}", turn.n);
                }
            }
        }
    }
}
