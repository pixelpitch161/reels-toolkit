//! Where each fighter stands, turn by turn: the cue sheet's steps, the slides of its hits, the ways of their own and
//! the knock-outs played back into one list of squares per fighter, so the picture can ask which square a fighter is on
//! at any time. A change takes effect when it lands; a fighter that is out has no square.

use super::cue::{Act, Cues, Sq};

/// Every fighter's squares over the match.
#[derive(Clone, Debug, PartialEq)]
pub struct Places {
    /// Per fighter, its changes in time order: from when, and its square (`None`: out).
    changes: Vec<Vec<(f64, Option<Sq>)>>,
}

impl Places {
    /// The places in the fight `cues` plays.
    pub fn new(cues: &Cues) -> Places {
        let start = |s: Sq| vec![(f64::NEG_INFINITY, Some(s))];
        let mut changes: Vec<Vec<(f64, Option<Sq>)>> = cues.fighters.iter().map(|f| start(f.start)).collect();
        let mut list: Vec<(f64, usize, Option<Sq>)> = cues.acts.iter().flat_map(act_changes).collect();
        for j in &cues.extras.jumps {
            // (one into the crowd ends off the floor: that one is out by then)
            if cues.out(j.who).is_none_or(|o| j.t.1 < o.t) {
                let on = Sq::new(j.to.0.round() as i8, j.to.1.round() as i8);
                list.push((j.t.1, j.who, Some(on)));
            }
        }
        list.extend(cues.outs.iter().map(|o| (o.t, o.who, None)));
        // in time order; at one time in the order they were listed
        list.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (t, f, s) in list {
            changes[f].push((t, s));
        }
        Places { changes }
    }

    /// Fighter `f`'s square at `t`, or `None` when it is out (or there is no such fighter).
    pub fn at(&self, f: usize, t: f64) -> Option<Sq> {
        let list = self.changes.get(f)?;
        let i = list.partition_point(|&(from, _)| from <= t);
        list[i.max(1) - 1].1
    }

    /// The fighters on the stage at `t` and their squares, in fighter order.
    pub fn on_stage(&self, t: f64) -> Vec<(usize, Sq)> {
        (0..self.changes.len())
            .filter_map(|f| self.at(f, t).map(|s| (f, s)))
            .collect()
    }
}

/// An act's changes, in the order they happen at one time: from when, who, and its square. First the steps, then the
/// slides of whom it hits.
fn act_changes(act: &Act) -> Vec<(f64, usize, Option<Sq>)> {
    let steps = act.steps.iter().map(|s| (s.t.1, act.who, Some(s.to)));
    let slid = act.does.iter().filter(|h| h.path.len() > 1);
    steps
        .chain(slid.map(|h| (h.t, h.who, h.path.last().copied())))
        .collect()
}
