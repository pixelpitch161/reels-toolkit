//! Where each fighter stands, turn by turn: the cue sheet's steps, slides, throws, swaps, ways of their own and
//! knock-outs played back into one list of changes per fighter, so the picture can ask which square a fighter is on at
//! any time. A change takes effect when it lands; a fighter that is out has no square.

use super::cue::{Act, Cues, Did, Sq};

/// Every fighter's squares over the match.
#[derive(Clone, Debug, PartialEq)]
pub struct Places {
    /// Per fighter, its changes in time order: from when, and its square (`None`: out).
    changes: Vec<Vec<(f64, Option<Sq>)>>,
}

/// One change, before it is applied.
enum Change {
    /// A fighter onto a square, or out.
    Set(usize, Option<Sq>),
    /// Two fighters trading squares.
    Swap(usize, usize),
}

impl Places {
    /// The places in the fight `cues` plays.
    pub fn new(cues: &Cues) -> Places {
        let mut now: Vec<Option<Sq>> = cues.fighters.iter().map(|f| Some(f.start)).collect();
        let mut changes: Vec<Vec<(f64, Option<Sq>)>> = now.iter().map(|&s| vec![(f64::NEG_INFINITY, s)]).collect();
        let mut list: Vec<(f64, Change)> = cues.acts.iter().flat_map(act_changes).collect();
        for j in &cues.extras.jumps {
            // (one into the crowd ends off the floor: that one is out by then)
            if cues.out(j.who).is_none_or(|o| j.t.1 < o.t) {
                let on = Sq::new(j.to.0.round() as i8, j.to.1.round() as i8);
                list.push((j.t.1, Change::Set(j.who, Some(on))));
            }
        }
        list.extend(cues.outs.iter().map(|o| (o.t, Change::Set(o.who, None))));
        // in time order; at one time in the order they were listed
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (t, change) in list {
            let set: Vec<(usize, Option<Sq>)> = match change {
                Change::Set(f, s) => vec![(f, s)],
                Change::Swap(a, b) => vec![(a, now[b]), (b, now[a])],
            };
            for (f, s) in set {
                now[f] = s;
                changes[f].push((t, s));
            }
        }
        Places { changes }
    }

    /// Fighter `f`'s square at `t`, or `None` when it is out (or there is no such fighter).
    pub fn at(&self, f: usize, t: f64) -> Option<Sq> {
        let list = self.changes.get(f)?;
        let i = list.partition_point(|&(from, _)| from <= t);
        list[i.max(1) - 1].1
    }

    /// When fighter `f` came onto the square it stands on at `t` (minus infinity when it has stood there from the
    /// start), or `None` when it is out.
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

/// An act's changes, in the order they happen at one time: the steps, then what its strikes do.
fn act_changes(act: &Act) -> Vec<(f64, Change)> {
    let steps = act.steps.iter().map(|s| (s.t.1, Change::Set(act.who, Some(s.to))));
    let mut list: Vec<(f64, Change)> = steps.collect();
    for d in &act.does {
        match &d.what {
            Did::Hit { who, path, .. } | Did::Threw { who, path } if path.len() > 1 => {
                list.push((d.t, Change::Set(*who, path.last().copied())));
            }
            Did::Swapped(b) => list.push((d.t, Change::Swap(act.who, *b))),
            Did::Rewound(back) => list.extend(back.iter().map(|&(f, _, to)| (d.t, Change::Set(f, Some(to))))),
            _ => {}
        }
    }
    list
}
