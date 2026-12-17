//! The stage: its squares, size, holes, walls, cracks and wet squares.
//!
//! Squares are `Sq { c, r }`: column 0 at the left, row 0 at the back by the LED wall, row `n-1` at the front by the
//! crowd (design section 5.2). The back edge is the LED wall, which stops a fighter; the front and both sides are open
//! to the crowd.

use serde::Serialize;
use std::ops::Add;

/// One square of the stage, or a place just past it. Ordered by column, then row.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sq {
    /// Column: 0 at the left.
    pub c: i8,
    /// Row: 0 at the back by the LED wall.
    pub r: i8,
}

impl Sq {
    /// The square in column `c`, row `r`.
    pub const fn new(c: i8, r: i8) -> Sq {
        Sq { c, r }
    }
}

/// A step between squares: each part -1, 0 or 1.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Dir {
    /// Columns moved: +1 is to the right.
    pub dc: i8,
    /// Rows moved: +1 is towards the crowd.
    pub dr: i8,
}

impl Dir {
    /// Towards the LED wall.
    pub const N: Dir = Dir { dc: 0, dr: -1 };
    /// To the right.
    pub const E: Dir = Dir { dc: 1, dr: 0 };
    /// Towards the crowd.
    pub const S: Dir = Dir { dc: 0, dr: 1 };
    /// To the left.
    pub const W: Dir = Dir { dc: -1, dr: 0 };
    /// Towards the wall and right.
    pub const NE: Dir = Dir { dc: 1, dr: -1 };
    /// Towards the crowd and right.
    pub const SE: Dir = Dir { dc: 1, dr: 1 };
    /// Towards the crowd and left.
    pub const SW: Dir = Dir { dc: -1, dr: 1 };
    /// Towards the wall and left.
    pub const NW: Dir = Dir { dc: -1, dr: -1 };
    /// The four straight directions, clockwise from N.
    pub const STRAIGHT: [Dir; 4] = [Dir::N, Dir::E, Dir::S, Dir::W];
    /// The four diagonals, clockwise from NE.
    pub const DIAGONAL: [Dir; 4] = [Dir::NE, Dir::SE, Dir::SW, Dir::NW];
    /// All eight directions, clockwise from N.
    pub const ALL8: [Dir; 8] = [Dir::N, Dir::NE, Dir::E, Dir::SE, Dir::S, Dir::SW, Dir::W, Dir::NW];

    /// The direction from one square towards another, as the signs of the difference (so any square in that
    /// quarter counts); `None` for the same square.
    pub fn of(from: Sq, to: Sq) -> Option<Dir> {
        let dir = Dir {
            dc: (to.c - from.c).signum(),
            dr: (to.r - from.r).signum(),
        };
        (dir != Dir { dc: 0, dr: 0 }).then_some(dir)
    }

    /// Turned 45 degrees clockwise.
    pub fn cw(self) -> Dir {
        Dir {
            dc: (self.dc - self.dr).signum(),
            dr: (self.dc + self.dr).signum(),
        }
    }

    /// Turned 45 degrees anticlockwise.
    pub fn ccw(self) -> Dir {
        Dir {
            dc: (self.dc + self.dr).signum(),
            dr: (self.dr - self.dc).signum(),
        }
    }

    /// The opposite direction.
    pub fn back(self) -> Dir {
        Dir {
            dc: -self.dc,
            dr: -self.dr,
        }
    }
}

impl Add<Dir> for Sq {
    type Output = Sq;

    fn add(self, d: Dir) -> Sq {
        Sq {
            c: self.c + d.dc,
            r: self.r + d.dr,
        }
    }
}

/// Where a place is: on the stage, against the LED wall behind it, or out in the crowd.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Past {
    /// On the stage.
    On,
    /// Behind the back row: the LED wall stops a fighter here.
    Wall,
    /// Past the front or a side: in the crowd.
    Out,
}

/// The smallest and largest stage sides the desk can set by hand.
pub const STAGE_RANGE: (u8, u8) = (5, 8);

/// The stage's side for a head count (design 5.2): 2 fighters on 5 by 5, 3 or 4 on 6 by 6, 5 to 8 on 7 by 7.
/// Fewer than 2 count as 2 and more than 8 as 8.
pub fn size_for(heads: usize) -> u8 {
    match heads {
        0..=2 => 5,
        3..=4 => 6,
        _ => 7,
    }
}

/// A square stage `n` by `n`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stage {
    /// Squares a side.
    pub n: u8,
}

impl Stage {
    /// Whether the place is a square of the stage.
    pub fn on(&self, s: Sq) -> bool {
        self.past(s) == Past::On
    }

    /// Where the place is: past a side or the front is the crowd, past only the back is the LED wall.
    pub fn past(&self, s: Sq) -> Past {
        let n = self.n as i8;
        if s.c < 0 || s.c >= n || s.r >= n {
            Past::Out
        } else if s.r < 0 {
            Past::Wall
        } else {
            Past::On
        }
    }

    /// Whether the square is on the stage at its front or a side, one push from the crowd. The back row is not an
    /// edge.
    pub fn is_edge(&self, s: Sq) -> bool {
        let last = self.n as i8 - 1;
        self.on(s) && (s.r == last || s.c == 0 || s.c == last)
    }

    /// Squares between this one and the nearest open edge: 0 on an edge square. For squares on the stage.
    pub fn edge_dist(&self, s: Sq) -> u8 {
        let last = self.n as i8 - 1;
        (last - s.r).min(s.c).min(last - s.c).max(0) as u8
    }

    /// Whose half the square is in: 0 the left, 1 the right, `None` the middle column of an odd stage.
    pub fn half_of(&self, s: Sq) -> Option<u8> {
        let twice = 2 * s.c as i16;
        let last = self.n as i16 - 1;
        match twice.cmp(&last) {
            std::cmp::Ordering::Less => Some(0),
            std::cmp::Ordering::Greater => Some(1),
            std::cmp::Ordering::Equal => None,
        }
    }

    /// The square mirrored left to right.
    pub fn mirror(&self, s: Sq) -> Sq {
        Sq {
            c: self.n as i8 - 1 - s.c,
            r: s.r,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_by_head_count() {
        assert_eq!(size_for(2), 5);
        assert_eq!(size_for(3), 6);
        assert_eq!(size_for(4), 6);
        for heads in 5..=8 {
            assert_eq!(size_for(heads), 7);
        }
        assert_eq!(STAGE_RANGE, (5, 8));
    }

    #[test]
    fn past_and_edges() {
        let stage = Stage { n: 6 };
        assert_eq!(stage.past(Sq::new(-1, 2)), Past::Out);
        assert_eq!(stage.past(Sq::new(6, 2)), Past::Out);
        assert_eq!(stage.past(Sq::new(2, 6)), Past::Out);
        assert_eq!(stage.past(Sq::new(2, -1)), Past::Wall);
        assert_eq!(stage.past(Sq::new(-1, -1)), Past::Out);
        assert_eq!(stage.past(Sq::new(2, 2)), Past::On);
        assert!(stage.on(Sq::new(0, 0)) && !stage.on(Sq::new(2, -1)));
        for s in [Sq::new(0, 3), Sq::new(5, 3), Sq::new(3, 5)] {
            assert!(stage.is_edge(s), "{s:?}");
            assert_eq!(stage.edge_dist(s), 0, "{s:?}");
        }
        assert!(!stage.is_edge(Sq::new(3, 0)));
        assert!(!stage.is_edge(Sq::new(2, -1)));
        assert_eq!(stage.edge_dist(Sq::new(3, 0)), 2);
        assert_eq!(stage.edge_dist(Sq::new(1, 0)), 1);
        assert_eq!(stage.edge_dist(Sq::new(2, 2)), 2);
        assert_eq!(stage.edge_dist(Sq::new(3, 4)), 1);
    }

    #[test]
    fn halves_and_mirror() {
        for n in [5u8, 7] {
            let stage = Stage { n };
            let mid = (n as i8 - 1) / 2;
            assert_eq!(stage.half_of(Sq::new(mid, 1)), None);
            assert_eq!(stage.half_of(Sq::new(mid - 1, 1)), Some(0));
            assert_eq!(stage.half_of(Sq::new(mid + 1, 1)), Some(1));
            assert_eq!(stage.mirror(Sq::new(mid, 3)), Sq::new(mid, 3));
        }
        for n in [6u8, 8] {
            let stage = Stage { n };
            let mid = n as i8 / 2;
            assert_eq!(stage.half_of(Sq::new(mid - 1, 1)), Some(0));
            assert_eq!(stage.half_of(Sq::new(mid, 1)), Some(1));
        }
        let stage = Stage { n: 6 };
        assert_eq!(stage.mirror(Sq::new(1, 4)), Sq::new(4, 4));
        for c in 0..6 {
            let s = Sq::new(c, 2);
            let m = stage.mirror(s);
            assert_eq!(stage.mirror(m), s);
            assert_eq!(stage.half_of(m), stage.half_of(s).map(|h| 1 - h));
        }
    }

    #[test]
    fn directions_turn_and_point() {
        for (i, d) in Dir::ALL8.iter().enumerate() {
            assert_eq!(d.cw(), Dir::ALL8[(i + 1) % 8]);
            assert_eq!(d.ccw(), Dir::ALL8[(i + 7) % 8]);
            assert_eq!(d.back(), Dir::ALL8[(i + 4) % 8]);
        }
        let a = Sq::new(2, 2);
        assert_eq!(Dir::of(a, a), None);
        assert_eq!(Dir::of(a, Sq::new(2, 0)), Some(Dir::N));
        assert_eq!(Dir::of(a, Sq::new(5, 3)), Some(Dir::SE));
        assert_eq!(a + Dir::W, Sq::new(1, 2));
        assert_eq!(Sq::new(0, 0) + Dir::NW, Sq::new(-1, -1));
    }
}
