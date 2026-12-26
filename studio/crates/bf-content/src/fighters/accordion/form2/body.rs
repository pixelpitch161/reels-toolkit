//! Its arms and its boards.

use bf_core::dmath::{self, PI};
use bf_core::py::wrap_pi;
use bf_picture::raster::Frame;

use super::kit::{P2, W2, dirv, dist, ss};
use super::pose::{At, Hand, Scene, doing};
use super::px::{self, BUTTONS, INK, KEYS, Layer, Side, bezier};

/// The field of its ball's state that says how much air is out of it.
pub(super) const LIMP: &str = "acc_limp";

/// How many pleats an arm has: however long it is, they are the same ones.
const PLEATS: usize = 8;

/// Half the way between its hands as they hang, how far ahead of it, how high (the engine's `IDLE_W`).
const HANG: (f64, f64, f64) = (0.98, 0.34, 0.12);

/// Itself in a frame: where its hands are, how big it is drawn.
pub(super) struct Body {
    pub(super) hands: [Hand; 2],
    /// Its ball's middle on the picture, its radius.
    c: P2,
    r: f64,
    /// Its size, over the usual one.
    k: f64,
    /// The way its keys are, as a step on the picture.
    side: P2,
    /// Whether it has its enemy between its boards.
    pub(super) holds: bool,
    /// How far its arms sag, in pixels.
    limp: f64,
}

/// The way from `a` to `b` as an angle on the picture.
fn way(a: P2, b: P2) -> f64 {
    dmath::atan2(b.1 - a.1, b.0 - a.0)
}

/// Its hands when it stands at `q` and faces along `th` (ring frame), half `wide` from each other, `ahead` of it and
/// `high`, all of it `k` times as big: the engine's `natural`.
pub(super) fn hang(s: &Scene<'_>, q: W2, th: f64, wide: f64, ahead: f64, high: f64, k: f64) -> [Hand; 2] {
    let u = dirv(th);
    let (wide, ahead, high) = (k * wide, k * ahead, k * high);
    let e = [-u[1] * wide, u[0] * wide];
    let z = high + s.f.fs[s.k].lift;
    let c = [q[0] + u[0] * ahead, q[1] + u[1] * ahead];
    let (keys, buttons) = (
        At {
            p: [c[0] + e[0], c[1] + e[1]],
            z,
        },
        At {
            p: [c[0] - e[0], c[1] - e[1]],
            z,
        },
    );
    let far = ahead + 0.9 * (wide - 0.4);
    let mark = At {
        p: [q[0] + u[0] * far, q[1] + u[1] * far],
        z,
    };
    let (k, m, b) = (keys.px(s.cam()), mark.px(s.cam()), buttons.px(s.cam()));
    [
        Hand { at: keys, a: way(k, m) },
        Hand {
            at: buttons,
            a: way(m, b),
        },
    ]
}

/// The step on the picture toward its keys when it faces along `faces` there.
fn keys_side(faces: f64) -> P2 {
    // (the floor is seen from above, a little flat)
    let (x, y) = (dmath::cos(faces) / 36.0, dmath::sin(faces) / 31.0);
    let (x, y) = (-y * 36.0, x * 31.0);
    let n = dmath::hypot(x, y).max(1e-9);
    (x / n, y / n)
}

impl Body {
    /// Its arms in this frame, if it is to be seen.
    pub(super) fn of(s: &Scene<'_>) -> Option<Body> {
        let st = &s.f.fs[s.k];
        // (without air its ball is drawn in another way, not by the ring)
        let limp = st.extra.contains_key(LIMP);
        if !st.vis || st.shattered || (st.scale < 0.05 && !limp) {
            return None;
        }
        let scale = if limp { 1.0 } else { st.scale };
        let k = s.size(s.me) * scale;
        let grid = &s.p.show.grid;
        let mut sags = if matches!(s.pose.doing, 0 | doing::AFTER) {
            6.0
        } else {
            2.0
        };
        let (hands, faces) = if s.fighting() {
            (s.pose.hands, s.pose.faces)
        } else if s.f.t >= s.p.t_hs && super::end::own(s.p, s.k) {
            let (h, l) = super::end::hands(s, scale);
            sags = l;
            (h, 0.5 * PI)
        } else {
            let to = [s.foe[0] - s.me[0], s.foe[1] - s.me[1]];
            let th = if s.f.t >= s.p.t_hs || dmath::hypot(to[0], to[1]) < 0.3 {
                PI / 4.0
            } else {
                dmath::atan2(to[1], to[0])
            };
            let u = dirv(th);
            let faces = dmath::atan2((u[0] + u[1]) * 31.0, (u[0] - u[1]) * 36.0);
            let breath = dmath::sin(PI * s.f.t / (2.0 * grid.beat));
            let (w, a, h) = (HANG.0 + 0.09 * breath, HANG.1 + 0.05 * breath, HANG.2);
            (hang(s, s.me, th, w, a, h, scale), faces)
        };
        let mut b = Body {
            hands,
            c: s.me_px(),
            r: 22.0 * k,
            k,
            side: keys_side(faces),
            holds: matches!(s.pose.doing, doing::HAS | doing::PLAYS | doing::DOLLS),
            limp: sags,
        };
        if let Some(sag) = st.extra.get(LIMP) {
            b.limp += 7.0 * sag;
            b.c.1 += b.r * 0.55 * sag;
        }
        Some(b)
    }

    /// Where the middle of board `i` is on the picture.
    pub(super) fn at(&self, s: &Scene<'_>, i: usize) -> P2 {
        let h = &self.hands[i].at;
        let p = h.px(s.cam());
        // (a hand's height is its lower edge's: it is as tall as a ball)
        (p.0, p.1 - 12.0 * self.k)
    }

    /// The bellows of arm `i`, from the ball to the back of the board.
    fn way(&self, s: &Scene<'_>, i: usize) -> Vec<P2> {
        let h = self.at(s, i);
        let a = self.hands[i].a;
        let (sign, w) = if i == 0 { (-1.0, KEYS.0) } else { (1.0, BUTTONS.0) };
        let out = (sign * dmath::cos(a), sign * dmath::sin(a));
        let n = (-sign * self.side.0, -sign * self.side.1);
        // (it leaves the ball on that side, turned a little toward the hand)
        let toward = {
            let d = dist(self.c, h).max(1e-6);
            ((h.0 - self.c.0) / d, (h.1 - self.c.1) / d)
        };
        let m = (n.0 + 0.55 * toward.0, n.1 + 0.55 * toward.1);
        let q = dmath::hypot(m.0, m.1).max(1e-6);
        let m = (m.0 / q, m.1 / q);
        let from = (self.c.0 + 0.84 * self.r * m.0, self.c.1 + 0.84 * self.r * m.1);
        let back = (h.0 + 0.42 * w * self.k * out.0, h.1 + 0.42 * w * self.k * out.1);
        let l = dist(from, back).max(14.0);
        let turn = wrap_pi(dmath::atan2(out.1, out.0) - dmath::atan2(m.1, m.0)).abs();
        let (g, e) = (0.42 * l, (0.30 + 0.12 * turn) * l);
        bezier(
            from,
            (from.0 + g * m.0, from.1 + g * m.1 + self.limp),
            (back.0 + e * out.0, back.1 + e * out.1 + self.limp),
            back,
        )
    }

    /// Its ball, if there is no air in it.
    pub(super) fn ball(s: &Scene<'_>, fr: &mut Frame) {
        let Some(sag) = s.f.fs[s.k].extra.get(LIMP) else {
            return;
        };
        let r = 22.0 * s.size(s.me);
        // (turned as it is in its ball, so that nothing jumps when there is air in it again)
        let (yaw, swing, roll) = s.p.view[s.k];
        let yaw = yaw + swing * dmath::sin(1.25 * s.me[0] + 0.45 * s.me[1]);
        let tool =
            s.p.sprite(s.k, r * s.p.looks[s.k].sprite_k(), super::Form2::yaw(yaw), roll);
        let who = px::Who {
            col: s.p.col[s.k],
            tool: &tool,
            hp: s.p.hp_at(s.k, s.f.t) / 100.0,
        };
        let mut l = Layer::new();
        // (nobody has a ring of health after the bell)
        let ring = if s.fighting() { 1.0 } else { ss(0.0, 0.5, *sag) };
        px::limp(&mut l, s.me_px(), r, *sag, &who, ring);
        l.outline(INK);
        l.shade(&mut fr.pil, 3, 6, 0.36);
        l.lay(&mut fr.pil, 1.0);
    }

    pub(super) fn arm(&self, s: &Scene<'_>, i: usize, fr: &mut Frame) {
        let mut l = Layer::new();
        px::bellows(&mut l, &self.way(s, i), PLEATS, 9.0 * self.k);
        l.outline(INK);
        l.shade(&mut fr.pil, 4, 11, 0.34);
        l.lay(&mut fr.pil, 1.0);
    }

    /// Board `i` with its outline, onto `l`.
    pub(super) fn lay_board(&self, s: &Scene<'_>, i: usize, l: &mut Layer) {
        let side = if i == 0 { Side::Keys } else { Side::Buttons };
        px::board(l, side, self.at(s, i), self.hands[i].a, self.k);
        l.outline(INK);
    }

    pub(super) fn board(&self, s: &Scene<'_>, i: usize, fr: &mut Frame) {
        let mut l = Layer::new();
        self.lay_board(s, i, &mut l);
        l.shade(&mut fr.pil, 4, 11, 0.34);
        l.lay(&mut fr.pil, 1.0);
    }
}
