//! Walking: the squares a mover can step to before it pushes (design 5.5).

use crate::kit::RowRule;
use crate::stage::{Dir, Sq};
use crate::world::World;
use std::collections::{BTreeSet, VecDeque};

/// How many king steps fighter `f` may take this turn: 2, the Bassoon's tiptoe 3, none when rooted or out.
pub(crate) fn steps(world: &World, f: usize) -> usize {
    let fighter = &world.fighters[f];
    if fighter.rooted || fighter.out {
        0
    } else if fighter.power.rule == RowRule::Tiptoe {
        3
    } else {
        2
    }
}

/// Every walk fighter `f` can take before it pushes: one path for each square it can end on, found breadth first
/// in [`Dir::ALL8`] order, so the empty path (staying put) comes first and shorter walks before longer ones. A path
/// lists the squares stepped onto, not the start. Each step is a king step onto a free square (no fighter, hole or
/// wall, never off the stage); up to 2 steps, 3 for the Bassoon's tiptoe, none when rooted.
pub fn walks(world: &World, f: usize) -> Vec<Vec<Sq>> {
    let max = steps(world, f);
    let start = world.fighters[f].sq;
    let mut seen = BTreeSet::from([start]);
    let mut paths = vec![Vec::new()];
    let mut queue = VecDeque::from([(start, 0usize)]);
    while let Some((at, i)) = queue.pop_front() {
        if paths[i].len() == max {
            continue;
        }
        for d in Dir::ALL8 {
            let next = at + d;
            if !world.free(next) || !seen.insert(next) {
                continue;
            }
            let mut path = paths[i].clone();
            path.push(next);
            paths.push(path);
            queue.push_back((next, paths.len() - 1));
        }
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::kit;
    use crate::stage::Stage;
    use crate::world::{FighterState, WallRun};

    fn world(n: u8, list: &[(&str, (i8, i8))]) -> World {
        let fighters = list
            .iter()
            .enumerate()
            .map(|(i, &(name, (c, r)))| FighterState::at_table((i % 2) as u8, kit(name).unwrap(), Sq::new(c, r)))
            .collect();
        World::new(Stage { n }, fighters)
    }

    fn ends(paths: &[Vec<Sq>]) -> BTreeSet<Sq> {
        paths.iter().filter_map(|p| p.last().copied()).collect()
    }

    #[test]
    fn walks_king_steps_onto_free_squares() {
        // In the back-left corner with a fighter, a hole and a wall square round it.
        let mut w = world(5, &[("TRUMPET", (0, 0)), ("TUBA", (1, 0))]);
        w.holes.insert(Sq::new(0, 1));
        w.walls.push(WallRun {
            sqs: vec![Sq::new(1, 2)],
            until: 9.0,
        });
        let paths = walks(&w, 0);
        assert_eq!(paths[0], Vec::<Sq>::new());
        // One step: only (1, 1) is free.
        assert_eq!(paths[1], vec![Sq::new(1, 1)]);
        let all = ends(&paths);
        let want: BTreeSet<Sq> = [(1, 1), (2, 0), (2, 1), (2, 2), (0, 2)]
            .iter()
            .map(|&(c, r)| Sq::new(c, r))
            .collect();
        assert_eq!(all, want);
        // One path per end square, each step a king step onto a free square, at most two.
        assert_eq!(paths.len(), 1 + want.len());
        for p in &paths {
            assert!(p.len() <= 2);
            let mut at = Sq::new(0, 0);
            for &s in p {
                assert!(Dir::of(at, s).is_some_and(|d| at + d == s), "{p:?}");
                assert!(w.free(s));
                at = s;
            }
        }
        // Breadth first: lengths never go down.
        assert!(paths.windows(2).all(|p| p[0].len() <= p[1].len()));
        // On an open stage: every square within 2.
        let w = world(5, &[("TRUMPET", (2, 2))]);
        assert_eq!(walks(&w, 0).len(), 25);
    }

    #[test]
    fn bassoon_tiptoes_three() {
        let w = world(7, &[("BASSOON", (0, 3)), ("TRUMPET", (6, 0))]);
        let paths = walks(&w, 0);
        assert_eq!(paths.iter().map(Vec::len).max(), Some(3));
        assert!(ends(&paths).contains(&Sq::new(3, 3)));
        let w = world(7, &[("TRUMPET", (0, 3)), ("BASSOON", (6, 0))]);
        let paths = walks(&w, 0);
        assert_eq!(paths.iter().map(Vec::len).max(), Some(2));
        assert!(!ends(&paths).contains(&Sq::new(3, 3)));
    }

    #[test]
    fn rooted_cannot_walk() {
        let mut w = world(5, &[("BASSOON", (2, 2))]);
        w.fighters[0].rooted = true;
        assert_eq!(walks(&w, 0), vec![Vec::<Sq>::new()]);
    }
}
