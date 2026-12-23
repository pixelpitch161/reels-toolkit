//! The flea's own body: two hind legs that are ukulele necks, knees above the ball, and the headstock that looks out at the
//! top. Numbers in pixels from the ball's middle; what it does when is in [`super::acts`].

use bf_core::dmath;

use super::ink::{CREAM, CREAM_D, Fit, INK, KOA, KOA_D, KOA_L, P2, PINK, PLUM, Pen, dist, lerp_p, sprite};

/// A leg: hip, knee, foot.
pub(super) type Leg = [P2; 3];

/// Legs as if they were the right one. Standing: the knee is over the ball, `/\O/\`.
pub(super) const STAND: Leg = [(13.0, 8.0), (31.0, -25.0), (33.0, 20.0)];
pub(super) const FOLD: Leg = [(15.0, 4.0), (36.0, -26.0), (31.0, 15.0)];
pub(super) const PUSH: Leg = [(8.0, 16.0), (13.0, 36.0), (6.0, 58.0)];
pub(super) const TRAIL: Leg = [(8.0, 14.0), (17.0, 34.0), (13.0, 56.0)];
pub(super) const TUCK: Leg = [(12.0, 8.0), (33.0, -6.0), (20.0, 26.0)];
pub(super) const REACH: Leg = [(10.0, 14.0), (31.0, 12.0), (37.0, 43.0)];
pub(super) const LAND: Leg = [(16.0, 4.0), (44.0, -16.0), (36.0, 13.0)];
/// On the enemy's back: small, its feet on the ball under it.
pub(super) const RIDE: Leg = [(12.0, 6.0), (31.0, -15.0), (21.0, 21.0)];
/// On the ropes: they hang into the ring.
pub(super) const HANG: Leg = [(11.0, 12.0), (24.0, 14.0), (25.0, 37.0)];
/// On a nose.
pub(super) const NOSE: Leg = [(15.0, 6.0), (36.0, -14.0), (33.0, 18.0)];

/// How the flea holds itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Hop {
    /// Pixels off its place: to the right, up.
    pub(super) off: P2,
    pub(super) sx: f64,
    pub(super) sy: f64,
    pub(super) turn: f64,
    /// How far it leans (radians, to the right).
    pub(super) lean: f64,
    /// The left leg (as if it were the right one) and the right one.
    pub(super) legs: [Leg; 2],
    /// Where its headstock looks: turned, and how far it is out.
    pub(super) head: f64,
    pub(super) neck: f64,
    /// Its one front leg: where its hand is, and how much of it is there.
    pub(super) hand: P2,
    pub(super) arm: f64,
}

impl Hop {
    pub(super) const REST: Hop = Hop {
        off: (0.0, 0.0),
        sx: 1.0,
        sy: 1.0,
        turn: 0.0,
        lean: 0.0,
        legs: [STAND, STAND],
        head: 0.0,
        neck: 1.0,
        hand: (14.0, 12.0),
        arm: 0.0,
    };

    pub(super) fn with(leg: Leg) -> Hop {
        Hop {
            legs: [leg, leg],
            ..Hop::REST
        }
    }

    pub(super) fn squash(self, sx: f64, sy: f64) -> Hop {
        Hop { sx, sy, ..self }
    }

    pub(super) fn mean(all: &[Hop]) -> Hop {
        let n = all.len().max(1) as f64;
        let f = |g: &dyn Fn(&Hop) -> f64| all.iter().map(g).sum::<f64>() / n;
        let p = |g: &dyn Fn(&Hop) -> P2| (f(&|m| g(m).0), f(&|m| g(m).1));
        let last = all.last().copied().unwrap_or(Hop::REST);
        Hop {
            off: p(&|m| m.off),
            sx: f(&|m| m.sx),
            sy: f(&|m| m.sy),
            turn: last.turn,
            lean: f(&|m| m.lean),
            legs: std::array::from_fn(|i| std::array::from_fn(|j| p(&|m| m.legs[i][j]))),
            head: f(&|m| m.head),
            neck: f(&|m| m.neck),
            hand: p(&|m| m.hand),
            arm: f(&|m| m.arm),
        }
    }

    /// From one to the other.
    pub(super) fn between(a: &Hop, b: &Hop, u: f64) -> Hop {
        let w = u.clamp(0.0, 1.0);
        let l = |x: f64, y: f64| x + (y - x) * w;
        Hop {
            off: lerp_p(a.off, b.off, w),
            sx: l(a.sx, b.sx),
            sy: l(a.sy, b.sy),
            turn: l(a.turn, b.turn),
            lean: l(a.lean, b.lean),
            legs: std::array::from_fn(|i| std::array::from_fn(|j| lerp_p(a.legs[i][j], b.legs[i][j], w))),
            head: l(a.head, b.head),
            neck: l(a.neck, b.neck),
            hand: lerp_p(a.hand, b.hand, w),
            arm: l(a.arm, b.arm),
        }
    }
}

/// One of its legs: a neck with its frets, a tuning peg, a shin, a shoe.
fn leg(pen: &mut Pen<'_>, f: &Fit, l: &Leg, s: f64) {
    let g = f.mirrored(s < 0.0);
    let [hip, knee, foot] = *l;
    let thigh = g.line(&[hip, knee], 7.0);
    let shin = g.line(&[knee, foot], 5.0);
    let toe = (foot.0 + 3.0, foot.1);
    let shoe = g
        .ell(toe, 7.0, 3.6, 0.0)
        .or(&g.ell((foot.0 - 1.0, foot.1 - 2.0), 3.6, 3.4, 0.0));
    pen.obj(&shin, KOA, Some(KOA_D), (-1, -1), 2);
    pen.obj(&shoe, CREAM, Some(CREAM_D), (0, -2), 2);
    pen.obj(&thigh, KOA_D, None, (0, 0), 2);
    // the frets, across it
    let far = dist(hip, knee).max(1.0);
    let n = ((knee.1 - hip.1) / far * 3.2, -(knee.0 - hip.0) / far * 3.2);
    for u in [0.24, 0.42, 0.58, 0.72, 0.85] {
        let q = lerp_p(hip, knee, u);
        let bar = g.line(&[(q.0 - n.0, q.1 - n.1), (q.0 + n.0, q.1 + n.1)], 1.2);
        pen.put(&bar.and(&thigh), CREAM);
    }
    // the knee is a peg: a button and its shaft
    let out = (knee.0 + 5.0, knee.1 - 3.0);
    pen.obj(&g.line(&[knee, out], 2.4), KOA_L, None, (0, 0), 1);
    pen.obj(&g.ell(out, 4.2, 3.2, -0.5), PINK, Some(PLUM), (-1, -2), 1);
    pen.obj(&g.ell(knee, 3.8, 3.8, 0.0), KOA_L, Some(KOA), (-1, -2), 1);
}

/// Everything of it that is behind the ball: both legs and the headstock.
pub(super) fn behind(pen: &mut Pen<'_>, f: &Fit, h: &Hop) {
    let th = h.head + h.lean;
    if h.neck > 0.05 {
        let up = 37.0 * h.neck * (0.4 + 0.6 * h.sy);
        let at = f.p((-7.0 + up * dmath::sin(th) * 0.9, -up * dmath::cos(th)));
        sprite("headstock").draw(
            pen,
            &Fit {
                o: at,
                kx: f.kx,
                ky: f.ky,
                th: f.th + th,
                up: 1.0,
            },
        );
    }
    for (l, s) in h.legs.iter().zip([-1.0, 1.0]) {
        leg(pen, f, l, s);
    }
}

/// Its front leg, over the ball.
pub(super) fn before(pen: &mut Pen<'_>, f: &Fit, h: &Hop) {
    if h.arm < 0.1 {
        return;
    }
    let s = if h.hand.0 < 0.0 { -1.0 } else { 1.0 };
    let from = (19.0 * s, 10.0);
    let to = lerp_p(from, h.hand, h.arm);
    let bend = ((from.0 + to.0) / 2.0 + 7.0 * s, (from.1 + to.1) / 2.0 + 6.0);
    pen.obj(&f.line(&[from, bend, to], 3.4), KOA, None, (0, 0), 1);
    pen.obj(&f.ell(to, 4.6, 4.0, 0.0), CREAM, Some(CREAM_D), (-1, -2), 2);
}

/// What stays of it for a moment on the lump: its outline.
pub(super) fn ghost(pen: &mut Pen<'_>, f: &Fit, a: f64, dash: usize) {
    let m = f
        .ell((0.0, 0.0), 23.0, 23.0, 0.0)
        .or(&f.line(&RIDE, 4.0))
        .or(&f.mirrored(true).line(&RIDE, 4.0));
    let out = m.grow(3).minus(&m.grow(1));
    let keep = |x: i64, y: i64| !((x + y) as usize / 5 + dash).is_multiple_of(3);
    pen.glaze(&m.grow(4).minus(&m), INK, 0.7 * a);
    pen.glaze(&out.only(keep), PINK, a);
}
