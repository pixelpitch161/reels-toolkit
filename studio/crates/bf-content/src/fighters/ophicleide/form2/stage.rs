//! What a special puts into the ring: what lies on its floor, what stands on it, what is over everything, and what the enemy wears.
//! `form2.rs` puts all of that and the snake in front of one another by the row of the floor each stands on.

use bf_picture::ring::PictureCtx;

use super::Moved;
use super::actor::{Body, Still};
use super::canvas::{Canvas, Pt, whole};
use super::show::{Show, W2};
use super::spine::P2;

/// One moment as the camera sees it.
pub(super) struct Shot<'a> {
    pub p: &'a PictureCtx,
    /// Whose snake it is.
    pub k: usize,
    pub still: &'a Still,
    pub show: &'a Show,
    pub m: &'a Moved,
    pub body: &'a Body,
    /// Now; after the K.O. it goes on from the moment of that.
    pub t: f64,
    /// The middles of both balls, where they stand on the floor, how big they are drawn (1: as in the middle of the ring).
    pub me: P2,
    pub foe: P2,
    pub me_floor: P2,
    pub foe_floor: P2,
    pub foe_size: f64,
    /// Where the joint of its neck is.
    pub joint: P2,
}

impl Shot<'_> {
    /// Beats since `t0`.
    pub fn beats(&self, t0: f64) -> f64 {
        (self.t - t0) / self.show.beat
    }

    /// A place on the floor.
    pub fn floor(&self, q: W2) -> P2 {
        let (x, y) = self.still.floor(q);
        self.m.at(x, y)
    }

    /// Whether a pixel shows the floor of the ring.
    pub fn on_floor(&self, x: i32, y: i32) -> bool {
        self.m.out(self.still, x, y) < 1.0
    }

    /// Where on the floor the enemy was at `t`.
    pub fn foe_then(&self, t: f64) -> P2 {
        let t = t.min(self.p.t_ko);
        self.floor(self.p.run.p(self.p.sim_i(t), 1 - self.k))
    }

    /// The enemy and what it wears move together: a place seen from its middle.
    pub fn on_foe(&self, x: f64, y: f64) -> Pt {
        (
            whole(self.foe.0 + x * self.foe_size),
            whole(self.foe.1 + y * self.foe_size),
        )
    }
}

/// All of it for one frame.
pub(super) struct Set {
    pub floor: Canvas,
    /// What stands on the floor, and the row it stands on.
    pub tall: Option<(f64, Canvas)>,
    pub front: Canvas,
    pub worn: Canvas,
    /// How much of the enemy is stone (0 to 1), and how many cracks that has.
    pub stone: Option<(f64, usize)>,
    /// What is behind the ring.
    pub behind: Option<Canvas>,
}

impl Set {
    pub fn new() -> Set {
        Set {
            floor: Canvas::screen(),
            tall: None,
            front: Canvas::screen(),
            worn: Canvas::screen(),
            stone: None,
            behind: None,
        }
    }
}

/// A round shadow on the floor, `rx` px to either side of its middle; `less` percent of the light stay.
pub(super) fn shade(c: &mut Canvas, at: P2, rx: f64, less: u32, on: impl Fn(i32, i32) -> bool) {
    let (x, y, a) = (whole(at.0), whole(at.1), whole(rx).max(1));
    let b = (a * 2 / 5).max(1);
    for j in -b..=b {
        for i in (-a..=a).filter(|i| i * i * b * b + j * j * a * a <= a * a * b * b) {
            if on(x + i, y + j) {
                c.dim(x + i, y + j, less, 100);
            }
        }
    }
}
