//! What the Vibraphone holds: two mallets in one hand, the way vibraphone players hold them, a V over its back. One is its
//! club; on the other hangs the nightcap, until somebody wears it. And its two wool slippers, one step a beat.

use bf_core::dmath::{self, PI};
use bf_picture::img::Img;

use super::act::Scene;
use super::draw::{BLUSH_SHADE, INK, P2, PETROL, WOOL, WOOL_SHADE, cane, cap, oval, polar, px, yarn};

/// A mallet as it is held: from the grip to the middle of its head, the stick's thickness, the head's radius (0: a bare
/// stick) and how far its yarn has turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Mallet {
    pub(super) grip: P2,
    pub(super) head: P2,
    pub(super) w: f64,
    pub(super) r: f64,
    pub(super) roll: f64,
    /// In front of its ball, not behind it.
    pub(super) front: bool,
}

/// The nightcap as it is worn or hangs: its brim's middle, its size, its tip to the left, its turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hat {
    pub(super) at: P2,
    pub(super) k: f64,
    pub(super) left: bool,
    pub(super) th: f64,
    pub(super) front: bool,
}

/// Everything it holds, and its slippers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Hands {
    pub(super) club: Option<Mallet>,
    pub(super) rest: Option<Mallet>,
    pub(super) hat: Option<Hat>,
    pub(super) slippers: bool,
}

/// How long its sticks are, their thickness, and a mallet head's radius when it is only carried.
pub(super) const STICK: f64 = 47.0;
pub(super) const THICK: f64 = 4.0;
pub(super) const HEAD: f64 = 9.0;

impl Hands {
    /// The stroll: the V over its back, swaying with its steps, the cap on the second one.
    pub(super) fn stroll(s: &Scene<'_>) -> Hands {
        let c = s.me_px();
        let side = -s.faces();
        // a sway a beat, to the left and to the right
        let sway = 0.07 * dmath::sin(PI * (s.t - s.p.show.grid.t_fight) / s.beat);
        let lean = side * 0.34 + sway;
        let at = |spread: f64| -PI / 2.0 + lean + spread;
        let m = |th: f64, r: f64| Mallet {
            grip: polar(c, th, 14.0),
            head: polar(c, th, STICK),
            w: THICK,
            r,
            roll: 0.4,
            front: false,
        };
        let (club, rest) = (m(at(side * 0.32), HEAD), m(at(-side * 0.32), HEAD - 1.0));
        let hat = (s.pose.cap == 0).then_some(Hat {
            at: (rest.head.0, rest.head.1 - 2.0),
            k: 0.8,
            left: side < 0.0,
            th: 0.6 * (lean - side * 0.32) - 1.6 * sway,
            front: false,
        });
        Hands {
            club: Some(club),
            rest: Some(rest),
            hat,
            slippers: true,
        }
    }

    /// Draws what is behind its ball, or what is in front of it.
    pub(super) fn draw(&self, s: &Scene<'_>, arr: &mut Img<f32>, front: bool) {
        for m in [self.club, self.rest]
            .into_iter()
            .flatten()
            .filter(|m| m.front == front)
        {
            cane(arr, m.grip, m.head, m.w, 1.0);
            yarn(arr, m.head, m.r, m.roll, (1.0, 1.0), 1.0);
        }
        if let Some(h) = self.hat.filter(|h| h.front == front) {
            cap(arr, h.at, h.k, h.left, h.th, 1.0);
        }
        if front && self.slippers {
            slippers(s, arr);
        }
    }
}

/// Its slippers, under the ball: they take turns, one step a beat, the foot that steps up off the floor for the first part
/// of the beat.
fn slippers(s: &Scene<'_>, arr: &mut Img<f32>) {
    let c = s.me_px();
    let n = (s.t - s.p.show.grid.t_fight) / s.beat;
    let (step, u) = (n.floor() as i64, n - n.floor());
    // which way it walks on the picture, when it walks
    let v = {
        let (a, b) = (s.was(s.k, s.t - 0.07), s.was(s.k, s.t + 0.07));
        let (p, q) = (px(s.cam(), a, 0.0), px(s.cam(), b, 0.0));
        (q.0 - p.0) / 0.14
    };
    let way = if v.abs() > 6.0 { v.signum() } else { s.faces() };
    let y = c.1 + s.ball_r(s.me) + 9.5;
    for foot in 0..2 {
        let moves = (step + foot).rem_euclid(2) == 0;
        let up = if moves && u < 0.6 {
            dmath::sin(PI * u / 0.6)
        } else {
            0.0
        };
        let x = c.0 + if foot == 0 { -11.0 } else { 11.0 } + way * 5.0 * (up - 0.3);
        slipper(arr, (x, y - 7.0 * up), way);
    }
}

/// One wool slipper, its toe to the right (`way` 1) or the left (-1).
pub(super) fn slipper(arr: &mut Img<f32>, c: P2, way: f64) {
    let c = (c.0.round(), c.1.round());
    oval(arr, c, 9.0, 5.5, INK, 1.0);
    oval(arr, (c.0 - 3.0 * way, c.1 - 3.0), 5.5, 4.5, INK, 1.0);
    oval(arr, c, 8.0, 4.5, WOOL, 1.0);
    oval(arr, (c.0 + 0.5 * way, c.1 + 2.0), 7.0, 2.5, WOOL_SHADE, 1.0);
    // its opening and its bobble
    oval(arr, (c.0 - 3.0 * way, c.1 - 3.5), 4.0, 2.5, BLUSH_SHADE, 1.0);
    oval(arr, (c.0 + 4.0 * way, c.1 - 3.0), 2.5, 2.5, INK, 1.0);
    oval(arr, (c.0 + 4.0 * way, c.1 - 3.0), 1.6, 1.6, PETROL, 1.0);
}
