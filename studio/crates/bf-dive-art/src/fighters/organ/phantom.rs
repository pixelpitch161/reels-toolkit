//! ORGAN DONOR: the phantom in its black cloak and its long-nosed silver mask, the rubber chicken that it leaves behind, and
//! the pipe in which somebody's instrument is stuck like a cork.

use super::super::prelude::*;
use super::pipes::{EYES, GILT, NIGHT, SILVER, SILVER_DARK, SILVER_LIT, one};
use bf_picture::dive::tricks::Card;

type P2 = (f64, f64);

const CLOAK: V3 = [60.0, 44.0, 100.0];
const CLOAK_LIT: V3 = [108.0, 84.0, 164.0];
const CLOAK_DARK: V3 = [32.0, 20.0, 54.0];
const LINING: V3 = [222.0, 36.0, 74.0];
const LINING_DARK: V3 = [142.0, 16.0, 56.0];
const GLOVE: V3 = [250.0, 248.0, 255.0];

pub const YOLK: V3 = [255.0, 214.0, 40.0];
const YOLK_LIT: V3 = [255.0, 243.0, 140.0];
const YOLK_DARK: V3 = [232.0, 158.0, 22.0];
const COMB: V3 = [232.0, 44.0, 48.0];
const BEAK: V3 = [255.0, 130.0, 24.0];

/// The phantom just now.
#[derive(Clone, Copy, Debug)]
pub struct Phantom {
    /// How much of it is out of the boards, 0 to 1.
    pub out: f64,
    /// How far it bends down over what is before it, 0 to 1.
    pub bends: f64,
    /// How wide it spreads its cloak, 0 to 1.
    pub spread: f64,
    /// Whether its nose points to the right (1) or to the left (-1).
    pub side: f64,
}

impl Phantom {
    /// How high it is on its page.
    pub const HIGH: f64 = 212.0;

    /// The point `(x, y)` of the whole phantom, now that a part of it is still under the boards.
    fn at(&self, x: f64, y: f64) -> P2 {
        (x, (y - (1.0 - self.out) * Phantom::HIGH).max(0.0))
    }

    /// Its shoulder on this side of it.
    pub fn shoulder(&self, side: f64) -> P2 {
        self.at(25.0 * side, 112.0 - 20.0 * self.bends)
    }

    /// Its foot is at the page's `(0, 0)`.
    pub fn draw(&self, tool: &mut Tool, b: f64) {
        let low = 20.0 * self.bends;
        let sway = 3.0 * wave(0.5 * b);
        for side in [-1.0, 1.0] {
            // the open cloak: black outside, red inside
            let wide = |x: f64, more: f64| side * (x + more * self.spread);
            let hem = |x: f64, y: f64| self.at(x + sway, y);
            tool.slab(
                &[
                    self.at(0.0, 136.0 - low),
                    self.at(wide(48.0, 48.0), 96.0 + 44.0 * self.spread - low),
                    self.at(wide(58.0, 36.0), 56.0),
                    hem(wide(60.0, 24.0), 0.0),
                    hem(wide(44.0, 18.0), 8.0),
                    hem(wide(30.0, 10.0), 0.0),
                    hem(0.0, 0.0),
                ],
                if side < 0.0 { CLOAK } else { CLOAK_DARK },
            )
            .flat();
            tool.slab(
                &[
                    self.at(0.0, 130.0 - low),
                    self.at(wide(40.0, 46.0), 88.0 + 42.0 * self.spread - low),
                    self.at(wide(48.0, 34.0), 52.0),
                    hem(wide(50.0, 22.0), 9.0),
                    hem(0.0, 9.0),
                ],
                LINING,
            )
            .flat();
            tool.slab(
                &[
                    self.at(0.0, 130.0 - low),
                    self.at(wide(34.0, 26.0), 56.0),
                    hem(wide(36.0, 10.0), 9.0),
                    hem(0.0, 9.0),
                ],
                LINING_DARK,
            )
            .flat();
        }
        // its robe
        let robe = |a: f64, z: f64| {
            [
                self.at(a * 34.0 + sway, 0.0),
                self.at(a * 31.0, 60.0),
                self.at(a * 27.0, 124.0 - low),
                self.at(z * 27.0, 124.0 - low),
                self.at(z * 31.0, 60.0),
                self.at(z * 34.0 + sway, 0.0),
            ]
        };
        tool.slab(&robe(-1.0, 1.0), CLOAK).flat();
        tool.slab(&robe(-1.0, -0.62), CLOAK_LIT).flat();
        tool.slab(&robe(0.45, 1.0), CLOAK_DARK).flat();
        let h = self.at(self.side * 14.0 * self.bends, 158.0 - 2.0 * low);
        if h.1 < 26.0 {
            return;
        }
        let q = |x: f64, y: f64| (h.0 + self.side * x, (h.1 + y).max(0.0));
        // the collar stands up behind the hood
        for (x, z) in [(-1.0, LINING), (1.0, LINING_DARK)] {
            tool.slab(
                &[
                    q(8.0 * x, -40.0),
                    q(46.0 * x, 14.0),
                    q(40.0 * x, -30.0),
                    q(26.0 * x, -46.0),
                ],
                z,
            );
        }
        // the hood, its tip bent back
        let hood = [
            (-24.0, -36.0),
            (-34.0, -6.0),
            (-31.0, 20.0),
            (-36.0, 47.0),
            (-14.0, 38.0),
            (12.0, 34.0),
            (28.0, 18.0),
            (33.0, -6.0),
            (24.0, -34.0),
            (0.0, -42.0),
        ];
        tool.slab(&hood.map(|p| q(p.0, p.1)), CLOAK).flat();
        tool.slab(
            &[
                q(-33.0, 0.0),
                q(-31.0, 20.0),
                q(-36.0, 47.0),
                q(-14.0, 38.0),
                q(-20.0, 18.0),
                q(-25.0, 0.0),
            ],
            CLOAK_LIT,
        )
        .flat();
        tool.oval(q(3.0, -3.0), 26.0, 31.0, LINING_DARK).flat();
        tool.oval(q(4.0, -4.0), 22.5, 27.5, NIGHT).flat();
        // the mask
        let face = [
            (-13.0, 15.0),
            (3.0, 20.0),
            (20.0, 14.0),
            (22.0, -3.0),
            (13.0, -20.0),
            (4.0, -26.0),
            (-7.0, -19.0),
            (-15.0, -3.0),
        ];
        tool.slab(&face.map(|p| q(p.0, p.1)), SILVER).flat();
        tool.slab(
            &[
                q(-13.0, 15.0),
                q(3.0, 20.0),
                q(2.0, -2.0),
                q(-7.0, -19.0),
                q(-15.0, -3.0),
            ],
            SILVER_LIT,
        )
        .flat();
        for x in [-6.5, 13.0] {
            tool.oval(q(x, 3.0), 6.6, 7.4, NIGHT)
                .flat()
                .dot(q(x + 1.0, 1.6), 3.2, EYES)
                .flat();
        }
        // its long nose
        let dips = 14.0 * self.bends;
        let nose = [q(3.0, -2.0), q(24.0, -5.0 - 0.4 * dips), q(45.0, -20.0 - dips)];
        tool.taper(&nose.map(|p| (p.0, p.1 - 4.0)), 9.0, 3.6, SILVER_DARK)
            .flat();
        tool.taper(&nose, 8.0, 3.2, SILVER_LIT).flat();
        // its clasp
        tool.dot(self.at(0.0, 116.0 - low), 6.0, GILT);
    }
}

/// An arm of the phantom, before everything: from its shoulder to its hand, which points at angle `way` on the screen (0 to
/// the right, a quarter turn up) with its fingers `k` (0 to 1) spread, `size` big.
pub fn arm(fx: &mut Fx, from: P3, to: P3, way: f64, k: f64, size: f64) {
    let page = Place::facing(behind(to, -70.0), 0.0);
    let y = (from.2 - to.2 - from.1 + to.1) * std::f64::consts::FRAC_1_SQRT_2;
    let (p, q) = ((from.0 - to.0, y), (0.0, 0.0));
    let l = dist(p, q).max(1.0);
    let m = along(p, q, 0.5);
    // (its elbow is out, away from the middle)
    let out = if p.0 < 0.0 { -1.0 } else { 1.0 };
    let bow = (m.0 + out * 0.12 * l, m.1 - 0.1 * l);
    let mut tool = Tool::new(page);
    let cuff = along(bow, q, 0.72);
    for i in 0..4_u32 {
        let a = way + (f64::from(i) - 1.5) * lerp(0.2, 0.52, k);
        tool.taper(&[q, polar(q, a, 21.0 * size)], 5.4 * size, 4.4 * size, GLOVE);
    }
    tool.taper(
        &[p, along(p, bow, 0.6), along(bow, cuff, 0.4), cuff],
        12.0 * size,
        14.0 * size,
        CLOAK,
    )
    .rod(along(bow, q, 0.62), along(bow, q, 0.78), 14.5 * size, LINING)
    .dot(q, 11.0 * size, GLOVE);
    fx.tool(tool);
}

/// How the rubber chicken is just now.
#[derive(Clone, Copy, Debug)]
pub struct Limp {
    /// About so far from its middle to its ends, against the usual 26.
    pub size: f64,
    /// Turned by this, clockwise, radians.
    pub roll: f64,
    /// Whether its beak points to the right (1) or to the left (-1).
    pub side: f64,
    /// How far its beak is open, 0 to 1.
    pub squeaks: f64,
    /// Its width and its height against the usual.
    pub squash: (f64, f64),
}

/// The rubber chicken with its middle at `at` of `tool`'s page.
pub fn chicken(tool: &mut Tool, at: P2, limp: Limp) {
    let Limp {
        size: k,
        roll,
        side,
        squeaks,
        squash,
    } = limp;
    let (c, s) = (dmath::cos(roll), dmath::sin(roll));
    let p = |x: f64, y: f64| {
        let (x, y) = (side * x * squash.0, y * squash.1);
        (at.0 + k * (c * x + s * y), at.1 + k * (c * y - s * x))
    };
    // two limp legs
    for (x, z) in [(-7.0, -11.0), (1.0, 0.0)] {
        tool.taper(&[p(x, -14.0), p(z, -24.0), p(z + 6.0, -26.0)], 2.6 * k, 2.4 * k, BEAK);
    }
    // its body, long and thin at the neck
    tool.taper(&[p(-15.0, -5.0), p(-23.0, 5.0)], 7.0 * k, 3.4 * k, YOLK_DARK)
        .flat();
    tool.oval(p(-4.0, -8.0), 15.0 * k, 11.5 * k, YOLK).flat();
    tool.taper(&[p(2.0, -6.0), p(7.0, 4.0), p(7.0, 13.0)], 9.5 * k, 7.5 * k, YOLK)
        .flat();
    tool.oval(p(-5.0, -13.0), 10.0 * k, 5.4 * k, YOLK_DARK).flat();
    tool.taper(&[p(-3.0, -5.0), p(-12.0, -3.0)], 5.6 * k, 3.0 * k, YOLK_LIT)
        .flat();
    // its head
    for (x, y) in [(1.0, 20.5), (7.0, 23.0), (13.0, 20.5)] {
        tool.dot(p(x, y), 4.0 * k, COMB).flat();
    }
    tool.dot(p(7.0, 12.0), 9.4 * k, YOLK).flat();
    let open = 7.0 * squeaks;
    tool.slab(&[p(13.0, 15.0), p(26.0, 12.0 + open), p(14.0, 10.0)], BEAK)
        .flat();
    tool.slab(&[p(13.0, 11.0), p(23.0, 9.0 - open), p(12.0, 6.0)], BEAK)
        .flat();
    tool.dot(p(11.0, 3.0), 3.4 * k, COMB).flat();
    let wide = 1.0 + 0.55 * squeaks;
    tool.dot(p(8.0, 14.5), 4.6 * k * wide, WHITE).flat();
    tool.dot(p(9.4, 14.5), 2.1 * k, NIGHT).flat();
}

/// The pipe that holds the instrument of fighter `whose`, aimed from the ball of the one at floor point `from` at the one at
/// `to`: `k` of it out, `swells` before it goes off, `loaded` or already empty. Returns where its mouth is.
pub fn cannon(fx: &mut Fx, from: P2, to: P2, whose: usize, k: f64, swells: f64, loaded: bool) -> P3 {
    const LONG: f64 = 104.0;
    // (it comes out from behind that ball, and always points a bit up)
    let up = (from.1 - to.1) * std::f64::consts::FRAC_1_SQRT_2;
    let ang = dmath::atan2(up.max(0.0), to.0 - from.0).clamp(0.42, dmath::PI - 0.42);
    let page = Place::facing((from.0, from.1 - 26.0, 22.0), 0.5 * dmath::PI - ang);
    let long = LONG * k;
    let mouth = page.point((0.0, long));
    if k <= 0.05 {
        return mouth;
    }
    let r = 21.0 * (1.0 + 0.24 * swells);
    let mut tool = Tool::new(page);
    let (x, y) = one(&mut tool, (0.0, 0.0), r, long);
    if long > 3.6 * r {
        tool.oval((x, y + 24.0), 0.62 * r, 0.5 * r, GILT)
            .oval((x, y + 24.0), 0.42 * r, 0.32 * r, NIGHT)
            .slab(
                &[
                    (x - r, long - 17.0),
                    (x + r, long - 17.0),
                    (x + r, long - 9.0),
                    (x - r, long - 9.0),
                ],
                GILT,
            );
    }
    fx.tool(tool);
    if loaded {
        // stuck in it like a cork, and a bit askew (only what is out of the pipe is seen of it)
        let at = page.point((0.0, long + 19.0 + 9.0 * swells));
        let (c, s) = (dmath::cos(ang), dmath::sin(ang));
        let on = |far: f64, across: f64| (far * c - across * s, far * s + across * c);
        let line = [
            on(-0.3, 1.6),
            on(-0.3, 0.42),
            on(-0.43, 0.0),
            on(-0.3, -0.42),
            on(-0.3, -1.6),
            on(2.4, -1.6),
            on(2.4, 1.6),
        ];
        fx.card(
            Card::instrument(whose, Place::facing(behind(at, -8.0), 0.0))
                .size(1.36)
                .roll(0.4 * (90.0 - ang.to_degrees()))
                .only(&line),
        );
    }
    mouth
}
