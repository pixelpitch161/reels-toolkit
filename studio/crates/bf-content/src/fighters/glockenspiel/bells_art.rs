//! The things of MAGIC BELLS ([`super::bells`]) as they are drawn: the crimson shoe with its gold buckle, cold to white-hot,
//! the print it burns, the steam off the print, and the little frame with three bells.

use bf_core::dmath;
use bf_picture::bold::px::star_points;
use bf_picture::camera::V3;
use bf_picture::raster::Frame;

use super::steel::{
    BRASS, BRASS_DARK, BRASS_LIGHT, CREAM, INK, P2, Pen, STRIPE_BLUE, STRIPE_WHITE, WHITE, mix, ramp, rnd, ss, times,
};

/// A shape: corners in pixels from the bottom of the shoe's heel, to the toe and down.
type Shape = [(f64, f64)];

// ------------------------------------------------------------------ the shoe

/// How long a shoe is from heel to toe, how high its instep is and where its buckle sits, in pixels.
pub(super) const LONG: f64 = 43.0;
const BUCKLE_AT: P2 = (19.5, -17.0);
/// The square heel, the sole with its arch, the upper, and the parts of it that catch the light or lie in the shade.
const HEEL: &Shape = &[(0.0, -7.0), (11.0, -7.0), (11.0, 0.0), (0.0, 0.0)];
const SOLE: &Shape = &[
    (10.0, -7.0),
    (13.0, -5.0),
    (18.0, -3.0),
    (24.0, -3.0),
    (41.0, -3.0),
    (43.0, -4.5),
    (42.0, -1.0),
    (39.0, 0.0),
    (21.0, 0.0),
    (15.0, -2.0),
    (11.0, -4.5),
];
const UPPER: &Shape = &[
    (0.0, -7.0),
    (-1.5, -13.0),
    (0.0, -23.0),
    (12.0, -24.0),
    (14.5, -28.0),
    (19.5, -25.5),
    (23.0, -19.0),
    (30.0, -17.0),
    (38.0, -17.0),
    (43.0, -13.0),
    (44.0, -7.5),
    (42.0, -4.0),
    (24.0, -4.0),
    (17.0, -5.0),
    (11.0, -7.0),
];
const WELT: &Shape = &[
    (0.0, -8.5),
    (11.0, -8.5),
    (17.0, -6.5),
    (24.0, -5.5),
    (43.0, -5.5),
    (42.0, -3.5),
    (24.0, -3.5),
    (17.0, -4.5),
    (11.0, -6.5),
    (0.0, -6.5),
];
const HEEL_SHADE: &Shape = &[
    (-1.0, -9.0),
    (-1.0, -14.0),
    (4.0, -13.0),
    (10.0, -11.5),
    (18.0, -9.0),
    (28.0, -8.0),
    (43.0, -8.0),
    (43.0, -5.5),
    (24.0, -5.5),
    (17.0, -6.5),
    (11.0, -8.5),
    (0.0, -8.5),
];
const TOP_LIGHT: &Shape = &[
    (24.5, -17.0),
    (30.0, -15.8),
    (37.0, -15.8),
    (41.0, -12.5),
    (36.0, -13.2),
    (29.0, -13.2),
    (25.0, -14.0),
];
const HEEL_LIGHT: &Shape = &[(1.6, -21.5), (4.4, -21.8), (4.0, -13.0), (1.4, -13.5)];
const CUFF: &Shape = &[(-0.5, -23.0), (12.0, -24.0), (12.2, -20.8), (-0.8, -19.8)];
const MOUTH: &Shape = &[(1.5, -23.6), (12.2, -24.4), (11.6, -22.4), (2.0, -21.8)];
const STRAP: &Shape = &[(13.6, -24.0), (18.4, -25.0), (25.0, -10.5), (19.5, -8.5)];
/// What shows of the sole when it lies on its side: the sole and the heel of a print, moved to where they are on the shoe.
const PRINT_SOLE: &Shape = &[
    (14.0, -3.0),
    (20.0, -4.4),
    (27.0, -6.6),
    (35.0, -6.8),
    (40.0, -5.0),
    (43.0, -1.6),
    (43.0, 1.6),
    (40.0, 4.8),
    (35.0, 6.2),
    (27.0, 5.6),
    (20.0, 3.8),
    (14.0, 3.0),
];
const PRINT_HEEL: &Shape = &[(0.0, -5.0), (9.5, -5.0), (9.5, 5.0), (0.0, 5.0)];

/// Its colours cold, red-hot, brighter and pink-white: the shade, the leather, the light on it, the sole.
const HEATS: [f64; 4] = [0.0, 0.4, 0.72, 1.0];
const TONES: [[V3; 4]; 4] = [
    [
        [98.0, 10.0, 34.0],
        [178.0, 20.0, 42.0],
        [236.0, 84.0, 92.0],
        [58.0, 30.0, 34.0],
    ],
    [
        [140.0, 14.0, 38.0],
        [222.0, 28.0, 50.0],
        [255.0, 128.0, 128.0],
        [168.0, 28.0, 44.0],
    ],
    [
        [198.0, 34.0, 58.0],
        [246.0, 78.0, 92.0],
        [255.0, 190.0, 188.0],
        [255.0, 138.0, 142.0],
    ],
    [
        [240.0, 104.0, 118.0],
        [255.0, 166.0, 168.0],
        [255.0, 236.0, 230.0],
        [255.0, 240.0, 234.0],
    ],
];
/// The welt and the worn part of the sole when they are cold; the gold of the buckle.
const WORN: V3 = [146.0, 92.0, 78.0];
const WELT_COLD: V3 = [246.0, 226.0, 190.0];
const GOLD: V3 = [255.0, 206.0, 84.0];
const GOLD_DARK: V3 = [176.0, 116.0, 30.0];

/// One of its four tones at `heat`.
fn tone(heat: f64, i: usize) -> V3 {
    let h = heat.clamp(0.0, 1.0);
    let j = (1..3).rev().find(|&j| h >= HEATS[j]).unwrap_or(0);
    mix(TONES[j][i], TONES[j + 1][i], (h - HEATS[j]) / (HEATS[j + 1] - HEATS[j]))
}

/// A shoe at one moment, on the screen.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shoe {
    /// Where the bottom of its heel is, and how many pixels one of its own is.
    pub at: P2,
    pub k: f64,
    /// How far its toe is turned up, in degrees, and which way it points: 1 to the right, -1 to the left, between them it turns.
    pub toe: f64,
    pub face: f64,
    /// 0 standing, 1 lying on its side with its sole to the camera.
    pub lie: f64,
    /// 0 cold, 1 pink-white.
    pub heat: f64,
    /// Where a light runs over the leather, 0 at the heel to 1 at the toe, and how bright the buckle flashes.
    pub gleam: Option<f64>,
    pub glint: f64,
    /// 0 whole, 1 fallen to ash.
    pub ash: f64,
    /// How the arena lights it.
    pub lit: V3,
    pub seed: u64,
}

impl Shoe {
    /// A point of it on the screen.
    pub fn spot(&self, x: f64, y: f64) -> P2 {
        let a = -self.toe.to_radians();
        let (c, s) = (dmath::cos(a), dmath::sin(a));
        let w = if self.face < 0.0 { -1.0 } else { 1.0 } * self.face.abs().max(0.34);
        let (qx, qy) = (c * x - s * y, s * x + c * y);
        (self.at.0 + self.k * w * qx, self.at.1 + self.k * qy)
    }

    /// A shape of the upper: lower, and lifted off its sole, as it lies down.
    fn part(&self, pts: &Shape) -> Vec<P2> {
        pts.iter()
            .map(|&(x, y)| self.spot(x, y * (1.0 - 0.46 * self.lie) - 11.0 * self.lie))
            .collect()
    }

    /// A shape of the underside, which comes into sight as it lies down.
    fn under(&self, pts: &Shape, grow: f64) -> Vec<P2> {
        pts.iter()
            .map(|&(x, y)| {
                let mid = if x < 11.0 { 4.7 } else { 29.0 };
                self.spot(mid + (x - mid) * grow, (1.3 * y * grow - 6.5) * self.lie)
            })
            .collect()
    }

    /// Draws it, `z` deep.
    pub fn draw(&self, fr: &mut Frame, z: f64, f: usize) {
        if self.ash >= 1.0 {
            return;
        }
        let kept = (self.ash > 0.0).then(|| Patch::take(fr, self.at, 62.0 * self.k));
        let mut pen = Pen { fr, clip: None, z };
        self.leather(&mut pen);
        self.metal(&mut pen, f);
        if let Some(p) = kept {
            p.crumble(pen.fr, self, z);
        }
    }

    /// The colour of tone `i` where it is `low` (0 at its top, 1 at the sole): the heat comes up from the sole, and hot
    /// leather needs no light.
    fn colour(&self, i: usize, low: f64) -> V3 {
        let h = (self.heat * (0.66 + 0.5 * low)).min(1.0);
        let own = ramp(0.2, 0.8, h);
        times(tone(h, i), self.lit.map(|v| v + (1.0 - v) * own))
    }

    fn leather(&self, pen: &mut Pen<'_>) {
        let (upper, sole, heel) = (self.part(UPPER), self.part(SOLE), self.part(HEEL));
        for q in [&upper, &sole, &heel] {
            pen.path(q, true, 3.0, INK, 1.0);
        }
        if self.lie > 0.05 {
            for q in [PRINT_SOLE, PRINT_HEEL] {
                pen.path(&self.under(q, 1.0), true, 3.0, INK, 1.0);
            }
        }
        let bottom = self.colour(3, 1.0);
        pen.poly(&sole, bottom, 1.0);
        pen.poly(&heel, bottom, 1.0);
        pen.poly(&upper, self.colour(1, 0.3), 1.0);
        // its lower part is in the shade, or glows from the sole
        pen.poly(
            &self.part(HEEL_SHADE),
            self.colour(if self.heat > 0.55 { 1 } else { 0 }, 1.0),
            1.0,
        );
        pen.poly(&self.part(CUFF), self.colour(0, 0.2), 1.0);
        pen.poly(&self.part(MOUTH), mix(INK, self.colour(0, 0.0), 0.45), 1.0);
        pen.poly(&self.part(TOP_LIGHT), self.colour(2, 0.2), 1.0);
        pen.poly(
            &self.part(HEEL_LIGHT),
            mix(self.colour(1, 0.0), self.colour(2, 0.0), 0.6),
            1.0,
        );
        pen.poly(
            &self.part(WELT),
            mix(times(WELT_COLD, self.lit), self.colour(2, 1.0), ss(0.3, 0.9, self.heat)),
            1.0,
        );
        if let Some(g) = self.gleam {
            let x = -6.0 + 54.0 * g;
            pen.clip = Some(upper);
            let band = [(x, -30.0), (x + 5.0, -30.0), (x - 3.0, -8.0), (x - 8.0, -8.0)];
            pen.poly(&self.part(&band), self.colour(2, 1.0), 1.0);
            pen.poly(
                &self.part(&[(x + 1.5, -30.0), (x + 3.5, -30.0), (x - 4.5, -8.0), (x - 6.5, -8.0)]),
                WHITE,
                1.0,
            );
            pen.clip = None;
        }
        if self.lie > 0.05 {
            // its sole: the leather's edge round it, and paler where it is worn
            let worn = mix(times(WORN, self.lit), self.colour(2, 1.0), ss(0.2, 0.7, self.heat));
            for q in [PRINT_SOLE, PRINT_HEEL] {
                pen.poly(&self.under(q, 1.0), bottom, 1.0);
                pen.poly(&self.under(q, 0.68), worn, 1.0);
            }
        }
    }

    fn metal(&self, pen: &mut Pen<'_>, f: usize) {
        pen.poly(&self.part(STRAP), self.colour(0, 0.3), 1.0);
        let c = BUCKLE_AT;
        let square = |r: f64| -> Vec<P2> {
            let t = [(-0.62, -1.1), (1.08, -0.42), (0.62, 1.1), (-1.08, 0.42)].map(|(x, y)| (c.0 + r * x, c.1 + r * y));
            self.part(&t)
        };
        let gold = times(GOLD, self.lit.map(|v| v.max(0.85)));
        pen.poly(&square(6.6), INK, 1.0);
        pen.poly(&square(5.4), gold, 1.0);
        pen.poly(&square(2.9), mix(GOLD_DARK, self.colour(0, 0.0), 0.5), 1.0);
        let (a, b) = (square(4.6)[0], square(4.6)[1]);
        pen.line(a, b, 1.0, BRASS_LIGHT, 1.0);
        if self.glint > 0.05 {
            let q = self.part(&[(c.0 + 2.0, c.1 - 4.0)])[0];
            let r = 9.0 * self.glint * self.k;
            let turn = f.is_multiple_of(2);
            star4(pen, q, r, if turn { 0.5 } else { 0.42 });
        }
    }
}

/// A four-pointed glint, `r` pixels from its middle to a point.
fn star4(pen: &mut Pen<'_>, c: P2, r: f64, fat: f64) {
    let q = |r: f64, w: f64| -> Vec<P2> {
        vec![
            (c.0, c.1 - r),
            (c.0 + w, c.1 - w),
            (c.0 + r, c.1),
            (c.0 + w, c.1 + w),
            (c.0, c.1 + r),
            (c.0 - w, c.1 + w),
            (c.0 - r, c.1),
            (c.0 - w, c.1 - w),
        ]
    };
    pen.poly(&q(r + 1.6, 0.36 * r + 1.0), GOLD_DARK, 1.0);
    pen.poly(&q(r, fat * 0.5 * r), WHITE, 1.0);
}

/// A piece of the picture kept from before a shoe was drawn on it, to show again where the shoe has crumbled.
struct Patch {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    px: Vec<[u8; 3]>,
    dep: Vec<f32>,
}

impl Patch {
    fn take(fr: &Frame, c: P2, r: f64) -> Patch {
        let (fw, fh) = (fr.pil.w, fr.pil.h);
        let cut = |v: f64, hi: usize| (v.max(0.0) as usize).min(hi);
        let (x, y) = (cut(c.0 - r, fw), cut(c.1 - r, fh));
        let (w, h) = (cut(c.0 + r, fw) - x, cut(c.1 + r, fh) - y);
        let mut px = Vec::with_capacity(w * h);
        let mut dep = Vec::with_capacity(w * h);
        for j in 0..h {
            for i in 0..w {
                let q = fr.pil.px(x + i, y + j);
                px.push([q[0], q[1], q[2]]);
                dep.push(fr.dep.px(x + i, y + j)[0]);
            }
        }
        Patch { x, y, w, h, px, dep }
    }

    /// Puts the picture back where the shoe has gone, grain by grain from the top, and lets the grains fall.
    fn crumble(&self, fr: &mut Frame, shoe: &Shoe, z: f64) {
        let (lo, hi) = (shoe.at.1 - 26.0 * shoe.k, shoe.at.1 + 6.0 * shoe.k);
        let mut falling = Vec::new();
        for j in 0..self.h {
            for i in 0..self.w {
                let (gx, gy) = ((self.x + i) as f64 - shoe.at.0, (self.y + j) as f64);
                let grain = ((gx / 2.0).floor() as i64 + 64) as u64 + 131 * ((gy / 2.0) as u64);
                let when = 0.62 * ramp(lo, hi, gy) + 0.3 * rnd(shoe.seed, grain);
                let gone = shoe.ash - when;
                if gone <= 0.0 {
                    continue;
                }
                let px = fr.pil.px_mut(self.x + i, self.y + j);
                let was = self.px[j * self.w + i];
                let mine = [px[0], px[1], px[2]];
                px.copy_from_slice(&was);
                fr.dep.px_mut(self.x + i, self.y + j)[0] = self.dep[j * self.w + i];
                if mine != was && gone < 0.24 && rnd(shoe.seed + 5, grain) < 0.4 {
                    falling.push(((self.x + i) as i64, gy + 260.0 * gone * gone, mine));
                }
            }
        }
        let mut pen = Pen { fr, clip: None, z };
        for (x, y, c) in falling {
            if y < hi {
                pen.dot(x, y as i64, c.map(f64::from), 1.0);
            }
        }
    }
}

// ------------------------------------------------------------------ the print

/// A print's colour `age` seconds after the stamp, from pink-white to scorched.
fn ember(age: f64) -> V3 {
    const COOLS: [(f64, V3); 6] = [
        (0.0, [255.0, 240.0, 232.0]),
        (0.18, [255.0, 158.0, 156.0]),
        (0.6, [240.0, 52.0, 74.0]),
        (1.3, [150.0, 20.0, 48.0]),
        (2.4, [78.0, 20.0, 38.0]),
        (3.4, SCORCH),
    ];
    let i = COOLS.iter().rposition(|c| c.0 <= age).unwrap_or(0);
    match COOLS.get(i + 1) {
        Some(b) => mix(COOLS[i].1, b.1, (age - COOLS[i].0) / (b.0 - COOLS[i].0)),
        None => SCORCH,
    }
}

/// What is left when it is cold, and the edge that shows it on a black floor.
const SCORCH: V3 = [40.0, 18.0, 28.0];
const ASH_EDGE: V3 = [150.0, 96.0, 108.0];

/// A burnt print at one moment: a sole and a square heel.
#[derive(Clone, Copy, Debug)]
pub(super) struct Print {
    /// Where the bottom of the heel stood, and how many pixels one of its own is.
    pub at: P2,
    pub k: f64,
    /// Which way its toe points, 1 or -1.
    pub face: f64,
    /// Seconds since the stamp.
    pub age: f64,
    /// 0 there, 1 worn away.
    pub worn: f64,
    /// How dark the floor is it lies on: its edge is as light as that needs.
    pub dark: f64,
}

impl Print {
    /// Draws it `z` deep.
    pub fn draw(&self, fr: &mut Frame, z: f64) {
        if self.worn >= 1.0 {
            return;
        }
        let mut pen = Pen { fr, clip: None, z };
        let place = |pts: &Shape, grow: f64| -> Vec<P2> {
            let n = pts.len() as f64;
            let c = pts.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0 / n, a.1 + p.1 / n));
            pts.iter()
                .map(|&(x, y)| {
                    let (dx, dy) = ((x - c.0), (y - c.1));
                    let r = (dx * dx + dy * dy).sqrt().max(1e-6);
                    let g = ((r + grow) / r).max(0.0);
                    (
                        self.at.0 + self.face * self.k * (c.0 + dx * g),
                        self.at.1 + self.k * 0.92 * (c.1 + dy * g) - 2.0 * self.k,
                    )
                })
                .collect()
        };
        // it wears off grain by grain
        let left = |x: f64, y: f64| -> f64 {
            let b = bf_picture::config::BAYER[(y as usize / 2) % 4][(x as usize / 2) % 4];
            if b < self.worn { 0.0 } else { 1.0 }
        };
        let rim = mix(
            ember(self.age * 0.55 + 0.3),
            mix(SCORCH, ASH_EDGE, self.dark),
            ss(1.4, 3.0, self.age),
        );
        for pts in [PRINT_SOLE, PRINT_HEEL] {
            // the canvas is singed round it, its edge glows longest where the air gets at it, its middle is cooked
            pen.poly_by(&place(pts, 2.6), |x, y| (SCORCH, 0.8 * left(x, y)));
            pen.poly_by(&place(pts, 1.3), |x, y| (rim, left(x, y)));
            let body = place(pts, 0.0);
            pen.poly_by(&body, |x, y| (ember(self.age + 0.12), left(x, y)));
            pen.poly_by(&place(pts, -3.0), |x, y| (ember(self.age * 0.72), left(x, y)));
        }
    }
}

// ------------------------------------------------------------------ steam and fire

/// The steam's body and its edge.
const STEAM: V3 = [240.0, 236.0, 244.0];
const STEAM_EDGE: V3 = [104.0, 92.0, 124.0];

/// One wisp of steam: a thin line that winds up from `at`, `u` of its life (0 to 1) old. It breaks into dots as it goes.
pub(super) fn wisp(pen: &mut Pen<'_>, at: P2, u: f64, tall: f64, seed: u64) {
    const N: usize = 9;
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let phase = 6.0 * rnd(seed, 1);
    let head = tall * (1.0 - (1.0 - u) * (1.0 - u));
    let long = tall * 0.62 * (1.0 - 0.5 * u);
    let pt = |i: usize| -> P2 {
        let h = (head - long * i as f64 / N as f64).max(0.0);
        let sway = (1.0 + 0.1 * h) * dmath::sin(0.42 * h + phase - 5.0 * u);
        (at.0 + sway, at.1 - h)
    };
    let there = |i: usize| rnd(seed + 3, i as u64) > 1.5 * u - 0.6;
    for (w, col) in [(3.0, STEAM_EDGE), (1.1, STEAM)] {
        for i in (0..N).filter(|&i| there(i)) {
            // thickest in its middle
            let fat = if (2..6).contains(&i) { 0.7 } else { 0.0 };
            pen.line(pt(i), pt(i + 1), w + fat, col, 1.0);
        }
    }
}

/// Flames off a hot shoe's heel and cuff, `k` high (0 to 1): hard-edged tongues that lick another way every other frame.
pub(super) fn flames(pen: &mut Pen<'_>, s: &Shoe, k: f64, f: usize) {
    /// From red outside to pink-white inside, each a smaller tongue.
    const BURNS: [(f64, V3); 3] = [
        (1.0, [224.0, 30.0, 70.0]),
        (0.7, [255.0, 128.0, 146.0]),
        (0.4, [255.0, 238.0, 232.0]),
    ];
    /// Where each comes out, how wide and how high it is.
    const TONGUES: [(f64, f64, f64, f64); 3] =
        [(1.0, -12.0, 5.5, 17.0), (0.0, -3.0, 4.5, 13.0), (8.0, -20.0, 5.0, 15.0)];
    if k <= 0.05 {
        return;
    }
    for (j, (x, y, w, h)) in TONGUES.into_iter().enumerate() {
        let beat = (f / 2) as u64 + 7 * j as u64;
        let h = h * k * s.k * (0.7 + 0.6 * rnd(s.seed, beat));
        let back = -s.face.signum() * (3.0 + 5.0 * rnd(s.seed + 1, beat));
        let (c, w) = (s.spot(x, y), w * s.k * (0.6 + 0.4 * k));
        // it leaves the leather backward and curls up
        let tongue = |g: f64| -> Vec<P2> {
            [
                (-1.0, 0.0),
                (-1.05, 0.3),
                (-0.55, 0.62),
                (0.0, 1.0),
                (0.2, 0.66),
                (0.75, 0.42),
                (1.0, 0.0),
            ]
            .map(|(a, up)| (c.0 + a * w * g + back * (up * (2.0 - up)), c.1 + 3.0 - up * h * g))
            .to_vec()
        };
        pen.path(&tongue(1.0), true, 2.2, INK, 1.0);
        for (g, col) in BURNS {
            pen.poly(&tongue(g), col, 1.0);
        }
    }
}

/// The star where something is struck, `u` of its life (0 to 1) old.
pub(super) fn struck(pen: &mut Pen<'_>, c: P2, r: f64, u: f64) {
    const GOLD_STAR: V3 = [255.0, 226.0, 120.0];
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let r = r * (1.0 - 0.45 * u);
    let rot = 0.3 + 0.5 * u;
    pen.poly(&star_points(c, r + 2.2, 0.44 * r + 1.6, 8, rot), INK, 1.0);
    pen.poly(&star_points(c, r, 0.44 * r, 8, rot), GOLD_STAR, 1.0);
    pen.poly(&star_points(c, 0.66 * r, 0.3 * r, 8, rot), WHITE, 1.0);
}

/// Strokes that fly out over the floor from under a ball of radius `r` that has come down hard, `u` of their life old.
pub(super) fn burst(pen: &mut Pen<'_>, c: P2, r: f64, u: f64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let out = 1.0 - (1.0 - u) * (1.0 - u);
    for j in 0..12 {
        let a = dmath::TAU * (f64::from(j) + 0.5) / 12.0;
        let (x, y) = (dmath::cos(a), 0.6 * dmath::sin(a));
        let long = if j % 2 == 0 { 11.0 } else { 6.0 } * (1.0 - 0.7 * u);
        let near = r * 0.95 + 16.0 * out;
        let at = |q: f64| (c.0 + x * q, c.1 + y * q);
        pen.line(at(near), at(near + long), 3.4, INK, 1.0);
        pen.line(at(near), at(near + long), 1.6, CREAM, 1.0);
    }
}

// ------------------------------------------------------------------ the bells

/// The three bells: where each hangs along its frame (from its middle, toward the ball that plays them), how wide and high.
pub(super) const HANGS: [f64; 3] = [-28.0, -5.0, 23.0];
const SIZES: [(f64, f64); 3] = [(18.0, 17.0), (22.0, 21.0), (27.0, 26.0)];
/// The frame: half as wide as this, this high.
const HALF: f64 = 43.0;
const HIGH: f64 = 45.0;
/// How far below its bar a bell's middle is.
pub(super) const BELL_MID: f64 = 27.0;
/// A bell from its crown (0, 0) to its lip (y 1), its width from -1 to 1.
const BELL: &Shape = &[
    (-0.22, 0.0),
    (-0.46, 0.12),
    (-0.54, 0.42),
    (-0.66, 0.68),
    (-1.0, 0.92),
    (-1.0, 1.0),
    (1.0, 1.0),
    (1.0, 0.92),
    (0.66, 0.68),
    (0.54, 0.42),
    (0.46, 0.12),
    (0.22, 0.0),
];
const BELL_LIGHT: &Shape = &[
    (-0.3, 0.12),
    (-0.08, 0.12),
    (-0.14, 0.6),
    (-0.4, 0.86),
    (-0.62, 0.86),
    (-0.38, 0.56),
];
const BELL_SHADE: &Shape = &[
    (0.2, 0.04),
    (0.46, 0.12),
    (0.54, 0.42),
    (0.66, 0.68),
    (1.0, 0.92),
    (0.46, 0.92),
    (0.26, 0.6),
];

/// The frame of bells at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rack {
    /// The middle of its foot on the screen, and how many pixels one of its own is.
    pub at: P2,
    pub k: f64,
    /// 1 when the small bell is on the left, -1 on the right.
    pub side: f64,
    /// 0 down in the floor, 1 up (a little over 1 as it comes up).
    pub up: f64,
    /// How far each bell swings, in degrees, and how much it shines.
    pub swing: [f64; 3],
    pub shine: [f64; 3],
    pub lit: V3,
}

impl Rack {
    /// Draws it `z` deep.
    pub fn draw(&self, fr: &mut Frame, z: f64) {
        if self.up <= 0.0 {
            return;
        }
        let at = |x: f64, y: f64| -> P2 { (self.at.0 + self.k * x, self.at.1 + self.k * y) };
        let mut pen = Pen { fr, clip: None, z };
        // the slot in the floor it comes out of
        let wide = (HALF + 9.0) * ss(0.0, 0.25, self.up);
        let slot = [(-wide, -4.0), (wide, -4.0), (wide, 3.0), (-wide, 3.0)].map(|(x, y)| at(x, y));
        pen.path(&slot, true, 3.0, INK, 1.0);
        pen.poly(&slot, [28.0, 34.0, 66.0], 1.0);
        pen.line(slot[3], slot[2], 1.0, [96.0, 120.0, 170.0], 1.0);
        let sunk = (1.0 - self.up) * (HIGH + 10.0);
        // only what is over the floor shows
        pen.clip = Some(
            [(-70.0, -90.0), (70.0, -90.0), (70.0, 1.0), (-70.0, 1.0)]
                .map(|(x, y)| at(x, y))
                .to_vec(),
        );
        let up = |x: f64, y: f64| at(x, y + sunk);
        let lit = |c: V3| times(c, self.lit.map(|v| v.max(0.8)));
        let stripes = [lit(STRIPE_BLUE), lit(STRIPE_WHITE)];
        for x in [-HALF, HALF] {
            pen.inked(
                &[up(x - 7.0, -3.0), up(x + 7.0, -3.0), up(x + 7.0, 0.0), up(x - 7.0, 0.0)],
                lit(BRASS),
            );
            pen.pole(
                &[up(x, -3.0), up(x, -HIGH)],
                5.0 * self.k,
                5.0 * self.k,
                4.0,
                0.0,
                stripes,
            );
        }
        for (i, x) in HANGS.into_iter().enumerate() {
            self.bell(&mut pen, i, up(-self.side * x, -HIGH + 1.0));
        }
        pen.pole(
            &[up(-HALF - 3.0, -HIGH), up(HALF + 3.0, -HIGH)],
            5.0 * self.k,
            5.0 * self.k,
            4.0,
            0.0,
            stripes,
        );
        for x in [-HALF - 4.0, HALF + 4.0] {
            let c = up(x, -HIGH);
            pen.oval(c, 4.2 * self.k, 4.2 * self.k, INK, 1.0);
            pen.oval(c, 3.0 * self.k, 3.0 * self.k, lit(BRASS), 1.0);
            pen.oval((c.0 - 0.8, c.1 - 0.9), 1.2, 1.2, BRASS_LIGHT, 1.0);
        }
    }

    /// Bell `i`, hung from `top`.
    fn bell(&self, pen: &mut Pen<'_>, i: usize, top: P2) {
        let (w, h) = (SIZES[i].0 / 2.0 * self.k, SIZES[i].1 * self.k);
        let a = self.swing[i].to_radians();
        let (c, s) = (dmath::cos(a), dmath::sin(a));
        let hang = 4.0 * self.k;
        let put = |pts: &Shape| -> Vec<P2> {
            pts.iter()
                .map(|&(x, y)| {
                    let (x, y) = (x * w, hang + y * h);
                    (top.0 + c * x - s * y, top.1 + s * x + c * y)
                })
                .collect()
        };
        let shine = self.shine[i];
        let lit = |col: V3| mix(times(col, self.lit.map(|v| v.max(0.85))), WHITE, 0.55 * shine);
        // the clapper swings after it
        let late = (self.swing[i] * 1.7).to_radians();
        let ball = (
            top.0 - dmath::sin(late) * (hang + h),
            top.1 + dmath::cos(late) * (hang + h + 1.5),
        );
        pen.oval(ball, 0.26 * w + 2.0, 0.26 * w + 2.0, INK, 1.0);
        pen.oval(ball, 0.26 * w + 0.8, 0.26 * w + 0.8, lit(BRASS_DARK), 1.0);
        pen.line(top, put(&[(0.0, 0.05)])[0], 3.0, INK, 1.0);
        let body = put(BELL);
        pen.path(&body, true, 3.0, INK, 1.0);
        pen.poly(&body, lit(BRASS), 1.0);
        pen.poly(&put(BELL_SHADE), lit(mix(BRASS, BRASS_DARK, 0.65)), 1.0);
        pen.poly(&put(BELL_LIGHT), lit(BRASS_LIGHT), 1.0);
        let lip = put(&[(-1.0, 0.9), (1.0, 0.9), (1.0, 1.0), (-1.0, 1.0)]);
        pen.poly(&lip, lit(mix(BRASS, BRASS_LIGHT, 0.4)), 1.0);
        let band = put(&[(-0.6, 0.6), (0.6, 0.6), (0.64, 0.67), (-0.64, 0.67)]);
        pen.poly(&band, lit(BRASS_DARK), 1.0);
        if shine > 0.05 {
            // it rings: short strokes jump off both sides of its lip
            for side in [-1.0, 1.0] {
                for (j, y) in [0.35, 0.72, 1.1].into_iter().enumerate() {
                    let out = 1.25 + 0.5 * (1.0 - shine) + if j == 1 { 0.18 } else { 0.0 };
                    let lean = (y - 0.72) * 0.5;
                    let q = put(&[(side * out, y), (side * (out + 0.42 * shine + 0.1), y + lean)]);
                    pen.line(q[0], q[1], 3.0, INK, 1.0);
                    pen.line(q[0], q[1], 1.3, CREAM, 1.0);
                }
            }
        }
    }
}
