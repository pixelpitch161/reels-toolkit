//! The end of a fight: it won (hush, roses from the stands, the bull lies down beside it, the cape floats down over the place where
//! the enemy was: [`super::cape`]) or lost (its own rose lies on the canvas).

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::to_world;

use super::act::Scene;
use super::draw::{W2, arc, px, rnd, ss};
use super::floor::Rose;
use super::wear::{lying_rose, small_rose};

/// The roses that fall when it won: how many, from when after the last hit, how far apart.
const ROSES: i64 = 18;
const FROM: f64 = 1.5;
const EACH: f64 = 0.17;

/// Roses from the stands for the winner, all over the canvas but where he stands and where the cape lies.
pub(super) fn roses(p: &PictureCtx, k: usize) -> Vec<Rose> {
    if p.win != k {
        return Vec::new();
    }
    let cape = p.p_ko[p.lose];
    let mut out: Vec<Rose> = Vec::new();
    for i in 0..120u64 {
        let at = [2.7 * (2.0 * rnd(61, i) - 1.0), 2.7 * (2.0 * rnd(67, i) - 1.0)];
        let far = |q: W2| dmath::hypot(at[0] - q[0], at[1] - q[1]);
        if far(cape) < 1.5 || far([0.0; 2]) < 0.8 || out.iter().any(|r| far(r.at) < 0.55) {
            continue;
        }
        let n = out.len() as i64;
        out.push(Rose {
            t: p.t_ko + FROM + EACH * n as f64,
            n: 1000 + n,
            at,
        });
        if out.len() as i64 >= ROSES {
            break;
        }
    }
    out
}

/// The bull that comes back to a Baritone who won: where it is and what it does. Whoever draws the bull asks this in its own
/// layers (its move has to last beyond the K.O. for it: [`super::act::Act::lasts`]).
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)] // (the bull's own move draws it)
pub(super) struct Guest {
    /// Where its middle is, and which way its nose points (the angle in the ring frame: towards him).
    pub(super) at: W2,
    pub(super) th: f64,
    /// 0 to 1: how far it has come in; radians of its walk; 0 to 1: how far it has lain down.
    pub(super) here: f64,
    pub(super) step: f64,
    pub(super) down: f64,
}

/// See [`Guest`]: `None` until it is seen, and whenever he lost.
#[allow(dead_code)]
pub(super) fn guest(s: &Scene<'_>) -> Option<Guest> {
    let age = s.t - s.p.t_ko;
    if s.p.win != s.k || age < 1.2 {
        return None;
    }
    // on the side of him where the cape is not, its nose at his elbow
    let cape = s.p.p_ko[s.p.lose];
    let right = super::draw::RIGHT;
    let side = if (cape[0] - s.me[0]) * right[0] + (cape[1] - s.me[1]) * right[1] > 0.0 {
        -1.0
    } else {
        1.0
    };
    let here = ss(1.2, 2.7, age);
    let far = 2.15 + 5.0 * (1.0 - here);
    let at = [
        s.me[0] + right[0] * side * far - 0.25,
        s.me[1] + right[1] * side * far - 0.25,
    ];
    Some(Guest {
        at,
        th: dmath::atan2(-right[1] * side, -right[0] * side),
        here,
        step: here * TAU * 3.0,
        down: ss(2.8, 3.4, age),
    })
}

/// His own rose, when he lost: it falls out of his bell and stays.
pub(super) struct Lost {
    pub(super) at: W2,
    from: W2,
    t: f64,
}

impl Lost {
    pub(super) fn of(p: &PictureCtx, k: usize) -> Option<Lost> {
        if p.lose != k {
            return None;
        }
        let from = p.p_ko[k];
        // to the front, where nobody stands (the winner goes to the middle), a little to his side
        let side = 0.35 * (from[0] - from[1]).clamp(-1.0, 1.0);
        Some(Lost {
            at: [1.25 + side, 1.25 - side],
            from,
            t: p.t_ko + 0.25,
        })
    }

    /// Whether he has it no more at `t`.
    pub(super) fn gone(&self, t: f64) -> bool {
        t >= self.t
    }

    pub(super) fn draw(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        const FALL: f64 = 0.8;
        let age = s.t - self.t;
        if age < 0.0 {
            return;
        }
        let (a, b) = (px(s.cam(), self.from, 1.5), px(s.cam(), self.at, 0.0));
        if age < FALL {
            small_rose(
                arr,
                arc(a, (b.0, b.1 - 4.0), 40.0, age / FALL),
                1.25,
                (age * 7.0) as i64 % 2 == 0,
            );
            return;
        }
        let hop = 7.0 * dmath::sin(((age - FALL) / 0.22).min(1.0) * PI);
        lying_rose(arr, (b.0, b.1 - 4.0 - hop), 1.35, 1.0);
    }

    /// How deep it lies.
    pub(super) fn depth(&self, s: &Scene<'_>) -> f64 {
        let w: V3 = to_world(self.at[0], self.at[1], 0.1);
        s.cam().depth(&[w])[0]
    }
}
