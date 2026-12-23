//! What the Vibraphone holds: two mallets in one hand, the way vibraphone players hold them, a V over its back. One is its
//! club; on the other hangs the nightcap, until somebody wears it. And its two wool slippers, one step a beat.

use bf_core::dmath::{self, PI};
use bf_picture::img::Img;

use super::act::Scene;
use super::draw::{P2, Put, RING, cane, cap, dirv, dist, lerp, polar, pop, px, shadow, sprite, ss, yarn};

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
pub(super) const STICK: f64 = 57.0;
pub(super) const THICK: f64 = 4.0;
pub(super) const HEAD: f64 = 9.0;

/// Which way it faces across the picture, from -1 (left) to 1 (right), without a jump as it turns.
fn facing(s: &Scene<'_>) -> f64 {
    let w = dirv(s.pose.th);
    w[0] - w[1]
}

/// How far the V, which stands at the angle `up`, gives way to an enemy right behind it: nobody waves two mallets and a cap in
/// front of its face.
fn aside(s: &Scene<'_>, up: f64) -> f64 {
    if !s.f.fs[1 - s.k].vis {
        return 0.0;
    }
    let (c, e) = (s.me_px(), s.foe_px());
    let near = 1.0 - ss(88.0, 128.0, dist(c, e));
    let d = (up - dmath::atan2(e.1 - c.1, e.0 - c.0) + PI).rem_euclid(2.0 * PI) - PI;
    near * (0.95 - d.abs()).max(0.0) * (d / 0.3).clamp(-1.0, 1.0)
}

/// How many beats of the fight have gone by: a step each.
fn steps(s: &Scene<'_>) -> f64 {
    (s.t - s.p.show.grid.t_fight) / s.beat
}

/// How far its sticks and slippers are out of the ball, from 0 to 1: they shoot out as it comes down in its corner before
/// the bell, and when it is put together again after a fight it has lost.
fn out(s: &Scene<'_>) -> f64 {
    let (g, t) = (&s.p.show.grid, s.f.t);
    let since = if t < g.t_fight {
        t - g.t_doors.1
    } else if s.k != s.p.win && t >= g.t_glide - 0.12 {
        t - g.t_glide + 0.12
    } else {
        return 1.0;
    };
    pop((since + 0.03) / 0.3)
}

/// Its cap as it hangs over the head of `m`, swung by `th`.
pub(super) fn hung(m: &Mallet, left: bool, th: f64) -> Hat {
    Hat {
        at: (m.head.0, m.head.1 + 3.0),
        k: 1.0,
        left,
        th,
        front: false,
    }
}

impl Hands {
    /// The stroll: the V over its back, swaying with its steps, the cap on the second one.
    pub(super) fn stroll(s: &Scene<'_>) -> Hands {
        let c = s.me_px();
        let f = facing(s);
        // the V leans back, and turns round as it turns
        let (lean, open) = (-0.3 * f.clamp(-1.0, 1.0), 0.36 * (-4.0 * f).clamp(-1.0, 1.0));
        // a sway a beat, to the left and to the right, and a nod as each slipper comes down
        let n = steps(s);
        let sway = 0.08 * dmath::sin(PI * n);
        let nod = 2.5 * dmath::sin(PI * (n - n.floor())).abs();
        let out = out(s);
        let up = -PI / 2.0 + lean + sway;
        let up = up + aside(s, up);
        let m = |spread: f64, r: f64, long: f64| {
            let th = up + spread;
            Mallet {
                grip: polar(c, th, 14.0),
                head: polar(c, th, lerp(14.0, long + nod, out)),
                w: THICK,
                r: r * out.min(1.1),
                roll: 0.4,
                front: false,
            }
        };
        let club = m(open, HEAD, STICK - 3.0);
        let rest = m(-open, HEAD - 2.0, STICK);
        // the cap swings a little later than the stick
        // (after the K.O. it has it back, whoever wore it last)
        let hat = (s.pose.cap == 0 || s.f.t >= s.p.t_hs).then(|| Hat {
            k: out.min(1.0),
            ..hung(&rest, f > 0.0, 0.5 * (lean - open) - 0.16 * dmath::sin(PI * n - 0.9))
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

/// Its slippers, on the floor in front of the ball: they take turns, one step a beat. The foot that steps swings forward and
/// comes down for the second half of the beat, while the other one is left behind.
fn slippers(s: &Scene<'_>, arr: &mut Img<f32>) {
    let n = steps(s);
    let (step, u) = (n.floor() as i64, n - n.floor());
    // which way it walks on the picture, and how fast (pixels a second)
    let v = {
        let (a, b) = (s.was(s.k, s.t - 0.1), s.was(s.k, s.t + 0.1));
        let (p, q) = (px(s.cam(), a, 0.0), px(s.cam(), b, 0.0));
        (q.0 - p.0) / 0.2
    };
    let way = if v.abs() > 8.0 { v.signum() } else { s.faces() };
    let go = (u / 0.62).min(1.0);
    let stride = 6.5 * way;
    for foot in 0..2 {
        let steps = (step + foot).rem_euclid(2) == 0;
        // from half a stride behind the ball to half a stride before it, or slowly back under it
        let (at, up) = if steps {
            let w = go * go * (3.0 - 2.0 * go);
            (lerp(-0.5, 0.5, w), dmath::sin(PI * go))
        } else {
            (lerp(0.5, -0.5, u), 0.0)
        };
        let x = if foot == 0 { -13.0 } else { 13.0 };
        let out = out(s);
        foot_at(
            s,
            arr,
            ((x + stride * at) * out, 7.0 * up.max(0.0) + 12.0 * (1.0 - out)),
            way,
        );
    }
}

/// One slipper under its ball, `at` pixels to the side of its middle and off the floor.
pub(super) fn foot_at(s: &Scene<'_>, arr: &mut Img<f32>, at: P2, way: f64) {
    let c = s.me_px();
    let y = c.1 + s.ball_r(s.me) + RING + 3.0;
    shadow(arr, (c.0 + at.0 + 2.0, y + 6.0), 11.0, 3.0, 0.3);
    slipper(arr, (c.0 + at.0, y - at.1), way);
}

/// One wool slipper, its toe to the right (`way` 1) or the left (-1).
pub(super) fn slipper(arr: &mut Img<f32>, c: P2, way: f64) {
    sprite("SLIPPER_22").draw(
        arr,
        c,
        &Put {
            left: way < 0.0,
            pale: true,
            ..Put::default()
        },
    );
}
