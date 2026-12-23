//! The goose: neck, head, feet, wings and tail round the glass ball. The ball itself is drawn by the engine; this draws
//! what grows out of it, part by part ([`Part`]), so that the ball and the loot can lie between the parts.
//!
//! The head, the wings and the tail are little solid things turned in space and seen from slightly above, so they turn
//! through every direction without a jump; the neck is one soft tube through a curve. A [`Pose`] is all there is: no
//! time, no events, and nothing here is remembered from one picture to the next.

use bf_core::dmath;

use super::ink::{Ink, add, cubic, flat, hull, len, lerp, mul, rod, shape, smooth, sub, tube, turned};
use crate::fighters::sarrusophone::canvas::{Canvas, Rgb, mix};

// what the flock looks like is the goose's business too: its users find it here
pub(super) use super::flock::{Mood, Small, feather, goose_small, gosling, neck_only};
pub(super) use super::ink::P2;

/// One webbed foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Foot {
    /// Its heel on the floor, from the ball's middle, unscaled px.
    pub at: P2,
    /// How far it is off the floor, px.
    pub lift: f64,
    /// Just put down: 0 to 1, a little wider.
    pub slap: f64,
    /// Which way the toes point on the drawing (0 right, `PI / 2` away from the viewer).
    pub yaw: f64,
}

/// The goose at a moment. All lengths are pixels of the 360 x 640 picture for a ball of 27 px radius; `s` scales them.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Pose {
    /// The ball's middle on the frame.
    pub c: P2,
    /// Scale: 1 when the ball's radius is 27 px.
    pub s: f64,
    /// Which way the body faces on the drawing: 0 right, `PI` left, `PI / 2` away from the viewer, `-PI / 2` toward
    /// them.
    pub yaw: f64,
    /// The middle of the skull, from `c`. The neck reaches there however far it is.
    pub head: P2,
    /// Which way the beak points on the drawing (0 right, `PI / 2` up), turned freely; up is also away from the
    /// viewer: the back of the head shows.
    pub gaze: f64,
    /// The neck's curve: 0 nearly straight, 1 a periscope's S, below 0 the other way round, above 2 a knot (tight at 3).
    /// Seen from the front or the back (`yaw` near a quarter turn) the S does not show.
    pub bend: f64,
    /// Where the neck leaves the ball, from `c`.
    pub root: P2,
    /// How far the beak is open, 0 to 1.
    pub gape: f64,
    /// 0 the head as `gaze` has it, 1 the face straight at YOU (and a quarter bigger); every step between is a face
    /// half turned.
    pub front: f64,
    /// The lids, 0 open to 1 shut.
    pub blink: f64,
    /// -1 worried to 1 angry.
    pub brow: f64,
    pub feet: [Foot; 2],
    /// 0 folded (not drawn) to 1 wide open (about 130 px across).
    pub wings: f64,
    /// -1 swept back (the charge), 0 out to the sides, 1 up (the threat).
    pub sweep: f64,
    /// A beat of the wings, -1 down to 1 up.
    pub flap: f64,
    /// The tail's wag, -1 to 1.
    pub tail: f64,
    /// A lump in the neck (it swallowed something): 0 at the head, 1 at the ball.
    pub neck_fat: Option<f64>,
    /// White for a moment: it was hit. 0 to 1.
    pub flash: f64,
    /// Ruffled: feathers stand out of the neck, the crown and the tail. 0 to 1.
    pub dirt: f64,
}

impl Default for Pose {
    /// Standing easy at the frame's corner, facing right.
    fn default() -> Pose {
        let foot = |x: f64, y: f64| Foot {
            at: (x, y),
            lift: 0.0,
            slap: 0.0,
            yaw: -0.25,
        };
        Pose {
            c: (0.0, 0.0),
            s: 1.0,
            yaw: 0.0,
            head: (13.0, -67.0),
            gaze: 0.0,
            bend: 1.0,
            root: (4.0, -20.0),
            gape: 0.0,
            front: 0.0,
            blink: 0.0,
            brow: 0.0,
            feet: [foot(-11.0, 32.0), foot(7.0, 36.0)],
            wings: 0.0,
            sweep: 0.0,
            flap: 0.0,
            tail: 0.0,
            neck_fat: None,
            flash: 0.0,
            dirt: 0.0,
        }
    }
}

/// The goose's layers, far to near. The ball goes between [`Part::Behind`] and [`Part::Front`], the loot between
/// [`Part::HeadUnder`] and [`Part::HeadOver`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    /// The tail and the far wing (both wings when it comes toward the viewer).
    Behind,
    /// The feet and the near wing (and the tail when it walks away).
    Front,
    /// The neck and its strap.
    Neck,
    /// The whole head: what the loot in the beak lies on.
    HeadUnder,
    /// The upper beak once more, over the loot.
    HeadOver,
}

/// The rig's eye for the body: 30 degrees above the floor (its cosine and sine).
const C: f64 = 0.866_025_403_784_438_6;
const S: f64 = 0.5;

/// A point in space, px: right on the drawing, away from the viewer, up.
type P3 = [f64; 3];

/// `a x + b y + c z` of three directions.
fn along(v: P3, x: P3, y: P3, z: P3) -> P3 {
    std::array::from_fn(|i| v[0] * x[i] + v[1] * y[i] + v[2] * z[i])
}

fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(a: P3) -> P3 {
    let l = dot(a, a).sqrt().max(1e-9);
    a.map(|v| v / l)
}

/// Where a body point is on the drawing.
fn flatten(v: P3) -> P2 {
    (v[0], -(v[2] * C + v[1] * S))
}

/// A feather: from `base` toward `d` (a unit direction), `l` long, `w` across.
pub(super) fn petal(base: P2, d: P2, l: f64, w: f64) -> Vec<P2> {
    let n = (-d.1, d.0);
    let at = |u: f64, v: f64| (base.0 + d.0 * u * l + n.0 * v * w, base.1 + d.1 * u * l + n.1 * v * w);
    vec![
        at(0.0, -0.28),
        at(0.55, -0.5),
        at(0.86, -0.42),
        at(1.0, 0.0),
        at(0.86, 0.42),
        at(0.55, 0.5),
        at(0.0, 0.28),
    ]
}

/// A long feather with a point, laid as [`petal`].
fn spike(base: P2, d: P2, l: f64, w: f64) -> Vec<P2> {
    let n = (-d.1, d.0);
    let at = |u: f64, v: f64| (base.0 + d.0 * u * l + n.0 * v * w, base.1 + d.1 * u * l + n.1 * v * w);
    vec![
        at(0.0, -0.36),
        at(0.45, -0.5),
        at(0.80, -0.30),
        at(1.0, 0.0),
        at(0.80, 0.30),
        at(0.45, 0.5),
        at(0.0, 0.36),
    ]
}

/// The head: a skull and a beak turned in space. In its own directions x is out along the beak, y to its side, z up.
pub(super) struct Head {
    at: P2,
    s: f64,
    /// Out along the beak, to the side, up: each as (right, up, toward the viewer).
    f: P3,
    r: P3,
    u: P3,
}

/// The skull's half-axes along x, y, z and how far behind `at` its middle is.
const SKULL: P3 = [9.0, 7.5, 6.8];
const BACK: f64 = -0.6;
/// How far the lower and the upper half of the beak open, radians.
const JAW: f64 = 0.92;
const LIFT: f64 = 0.22;
/// How far away from us it looks when the beak's root goes behind the skull (the sine of the angle).
const AWAY: f64 = 0.2;

impl Head {
    /// The head at `at`, the beak along `gaze`, `front` of the way round to the viewer.
    pub fn new(at: P2, gaze: f64, front: f64, s: f64) -> Head {
        let (c, sn) = (dmath::cos(gaze), dmath::sin(gaze));
        let (up, down) = (sn.max(0.0), (-sn).max(0.0));
        // looking down we see more of its face, looking up the back of its head
        let side = unit([c, sn, 0.45 * down * down - 0.62 * up * up * up * up]);
        let face = unit([0.04 * c, -0.55, 0.83]);
        let k = front.clamp(0.0, 1.0);
        let f = unit(std::array::from_fn(|i| lerp(side[i], face[i], k)));
        // it holds its crown up, and we look down on it a little
        let up = [0.0, 0.95, 0.31];
        let e = dot(up, f);
        let u = unit(std::array::from_fn(|i| up[i] - e * f[i]));
        let r = [
            f[1] * u[2] - f[2] * u[1],
            f[2] * u[0] - f[0] * u[2],
            f[0] * u[1] - f[1] * u[0],
        ];
        Head {
            at,
            s: s * (1.10 + 0.20 * smooth(0.0, 1.0, k)),
            f,
            r,
            u,
        }
    }

    /// Where a point of the head is on the frame.
    fn px(&self, v: P3) -> P2 {
        let p = along(v, self.f, self.r, self.u);
        (self.at.0 + p[0] * self.s, self.at.1 - p[1] * self.s)
    }

    /// Where the neck meets the skull.
    pub fn nape(&self) -> P2 {
        self.px([-3.2, 0.0, -2.6])
    }

    /// Between the two halves of the beak, near the tip.
    pub fn grip(&self) -> P2 {
        self.px([13.0, 0.0, -1.2])
    }

    /// Where the beak's root is: under the forehead, or at the skull's far edge when it looks away.
    fn base(&self) -> f64 {
        5.0 + 3.6 * smooth(0.0, AWAY, -self.f[2])
    }

    /// It looks so far away from us that the skull hides the beak's root.
    fn away(&self) -> bool {
        self.f[2] < -AWAY
    }

    /// The upper half of the beak.
    fn upper(&self, gape: f64) -> Vec<P2> {
        let b = self.base();
        let lift = LIFT * gape;
        let p = |x: f64, y: f64, z: f64| self.px([x - z * lift * 0.4, y, z + (x - 5.0) * lift]);
        hull(&[
            p(b, 0.0, 3.3),
            p(b, 3.4, 2.4),
            p(b, -3.4, 2.4),
            p(b, 4.3, -0.8),
            p(b, -4.3, -0.8),
            p(12.0, 3.2, -1.0),
            p(12.0, -3.2, -1.0),
            p(16.4, 2.2, -1.3),
            p(16.4, -2.2, -1.3),
            p(17.8, 0.0, -1.5),
            p(16.2, 0.0, 0.3),
        ])
    }

    /// The ridge of the upper half, where the light is.
    fn ridge(&self, gape: f64) -> Vec<P2> {
        let b = self.base();
        let lift = LIFT * gape;
        let p = |x: f64, y: f64, z: f64| self.px([x, y, z + (x - 5.0) * lift]);
        hull(&[
            p(b + 0.4, 0.0, 2.9),
            p(b + 0.4, 1.7, 2.3),
            p(b + 0.4, -1.7, 2.3),
            p(13.6, 0.7, 0.6),
            p(13.6, -0.7, 0.6),
        ])
    }

    /// The lower half, dropped open.
    fn lower(&self, gape: f64) -> Vec<P2> {
        let a = JAW * gape;
        let (c, s) = (dmath::cos(a), dmath::sin(a));
        let b = self.base() - 5.0;
        // from behind it hides under the upper half
        let short = lerp(1.0, 0.72, smooth(0.0, 0.3, -self.f[2]));
        let p = |x: f64, y: f64, z: f64| {
            let (x, z) = ((x - 5.0) * short, z + 1.0);
            self.px([5.0 + b + x * c + z * s, y, -1.0 - x * s + z * c])
        };
        hull(&[
            p(4.5, 3.7, -0.8),
            p(4.5, -3.7, -0.8),
            p(4.5, 0.0, -4.0),
            p(12.0, 2.4, -1.2),
            p(12.0, -2.4, -1.2),
            p(16.0, 1.3, -1.4),
            p(16.0, -1.3, -1.4),
            p(15.0, 0.0, -3.2),
        ])
    }

    /// The inside of the open beak and the tongue in it.
    fn mouth(&self, gape: f64) -> [Vec<P2>; 2] {
        let a = JAW * gape;
        let (c, s) = (dmath::cos(a), dmath::sin(a));
        let low = |x: f64, y: f64| self.px([5.0 + x * c, y, -1.4 - x * s]);
        let high = |x: f64, y: f64| self.px([5.0 + x, y, -1.2 + x * LIFT * gape]);
        let t = |x: f64, y: f64, z: f64| self.px([5.0 + x * c, y, -0.8 - x * s * 0.8 + z]);
        [
            hull(&[
                low(1.0, 3.4),
                low(1.0, -3.4),
                low(9.0, 1.6),
                low(9.0, -1.6),
                high(1.0, 3.4),
                high(1.0, -3.4),
                high(8.5, 2.0),
                high(8.5, -2.0),
            ]),
            hull(&[
                t(1.0, 1.6, 0.0),
                t(1.0, -1.6, 0.0),
                t(7.5, 1.0, 0.0),
                t(7.5, -1.0, 0.0),
                t(5.0, 0.0, 1.2),
            ]),
        ]
    }

    /// The skull's middle and the pixels of it: whether `q` is on it, and the light there.
    fn skull(&self, cv: &mut Canvas, ink: &Ink) {
        let m = self.px([BACK, 0.0, 0.0]);
        // the oval its half-axes make on the drawing
        let (mut a, mut b, mut d) = (0.0, 0.0, 0.0);
        for (k, v) in SKULL.iter().zip([self.f, self.r, self.u]) {
            let (x, y) = (v[0] * k * self.s, -v[1] * k * self.s);
            a += x * x;
            b += x * y;
            d += y * y;
        }
        let det = (a * d - b * b).max(1e-6);
        let q = |x: f64, y: f64| ((d * x * x - 2.0 * b * x * y + a * y * y) / det).sqrt();
        let nape = self.nape();
        let reach = (a.max(d).sqrt() + 2.0).ceil() as i32;
        let (cx, cy) = (m.0.floor() as i32, m.1.floor() as i32);
        let on = |x: i32, y: i32| q(f64::from(x) + 0.5 - m.0, f64::from(y) + 0.5 - m.1);
        let mut dots: Vec<(i32, i32, Rgb)> = Vec::with_capacity(400);
        for y in cy - reach..=cy + reach {
            for x in cx - reach..=cx + reach {
                let e = on(x, y);
                if e <= 1.0 {
                    let (dx, dy) = (f64::from(x) + 0.5 - m.0, f64::from(y) + 0.5 - m.1);
                    let k = e / (dx * dx + dy * dy).sqrt().max(0.5);
                    let v = -(dx * 0.6 + dy * 0.8) * k;
                    let c = if v > 0.24 {
                        ink.white[0]
                    } else if v < -0.58 {
                        ink.white[2]
                    } else {
                        ink.white[1]
                    };
                    dots.push((x, y, c));
                } else if [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|&(i, j)| on(x + i, y + j) <= 1.0)
                {
                    // no line where the neck runs into it, nor where the beak grows out of it
                    let near = len(sub((f64::from(x) + 0.5, f64::from(y) + 0.5), nape)) < 7.5 * self.s;
                    let join = cv
                        .get(x, y)
                        .is_some_and(|c| near && ink.white.contains(&c) || ink.orange.contains(&c));
                    if !join {
                        dots.push((x, y, ink.out));
                    }
                }
            }
        }
        for (x, y, c) in dots {
            cv.put(x, y, c);
        }
    }

    /// The eyes with their lids and brows.
    fn eyes(&self, cv: &mut Canvas, ink: &Ink, blink: f64, brow: f64) {
        let (blink, brow) = (blink.clamp(0.0, 1.0), brow.clamp(-1.0, 1.0));
        let k = self.s.max(0.4);
        // on the sides of the head; seen from the front they sit a little closer together
        let full = smooth(0.25, 0.9, self.f[2]);
        let at = [lerp(1.7, 4.2, full), lerp(6.0, 4.7, full), lerp(2.7, 2.2, full)];
        for side in [1.0, -1.0] {
            // how much of it looks at us
            let see = 0.30 * self.f[2] + 0.95 * side * self.r[2] + 0.10 * self.u[2];
            let see = (see / 0.24).clamp(0.0, 1.0);
            if see < 0.12 {
                continue;
            }
            let e = self.px([at[0], side * at[1], at[2]]);
            // the brow, from its outer end to the one by the beak
            let (i, j) = (3.6 * (1.0 - full), 3.0 * full);
            let top = at[2] + 2.8 - 1.1 * brow.max(0.0) + 1.0 * (-brow).max(0.0);
            let b0 = self.px([at[0] - i, side * (at[1] + j), top + 1.0 * brow]);
            let b1 = self.px([at[0] + i, side * (at[1] - j), top - 1.9 * brow]);
            let d = sub(b1, b0);
            let l2 = d.0 * d.0 + d.1 * d.1 + 1e-9;
            // how far a pixel is on the crown's side of it
            let crown = sub(self.px([at[0], side * at[1], 12.0]), e);
            let sign = (d.0 * crown.1 - d.1 * crown.0).signum();
            let above = |p: P2| (d.0 * (p.1 - b0.1) - d.1 * (p.0 - b0.0)) * sign / l2.sqrt();
            // a whole number of pixels each way, so that it never changes its shape as it moves
            let w = (3.6 * k * see).round().max(1.0) as i32;
            let h = (4.1 * k * (1.0 - blink)).round().max(1.0) as i32;
            let (x0, y0) = (
                (e.0 - 0.5 * f64::from(w)).round() as i32,
                (e.1 - 0.5 * f64::from(h)).round() as i32,
            );
            let mid = |x: i32, y: i32| (f64::from(x) + 0.5, f64::from(y) + 0.5);
            for y in y0..y0 + h {
                for x in x0..x0 + w {
                    if above(mid(x, y)) < 0.3 {
                        cv.put(x, y, ink.out);
                    }
                }
            }
            let g = (x0 + i32::from(w > 3), y0 + i32::from(h > 3));
            if w > 2 && h > 2 && above(mid(g.0, g.1)) < -0.6 {
                cv.put(g.0, g.1, [255; 3]);
            }
            // level it does not show; it darkens as it tips
            let dark = (brow.abs() * 1.6 - 0.1).clamp(0.0, 1.0);
            if dark > 0.0 && see > 0.5 {
                let col = mix(ink.white[1], ink.out, dark);
                let m = (5.0 * k).ceil() as i32 + 2;
                let (cx, cy) = (e.0.floor() as i32, e.1.floor() as i32);
                for y in cy - m..=cy + m {
                    for x in cx - m..=cx + m {
                        let p = mid(x, y);
                        let t = (((p.0 - b0.0) * d.0 + (p.1 - b0.1) * d.1) / l2).clamp(0.0, 1.0);
                        if len(sub(p, add(b0, mul(d, t)))) <= 0.55 * k.max(0.9) {
                            cv.put(x, y, col);
                        }
                    }
                }
            }
        }
    }

    /// The whole head.
    pub fn under(&self, cv: &mut Canvas, ink: &Ink, gape: f64, blink: f64, brow: f64) {
        let gape = gape.clamp(0.0, 1.0);
        let out = Some(ink.out);
        flat(cv, &self.lower(gape), mix(ink.orange[1], ink.orange[2], 0.55), out);
        if gape > 0.04 {
            let [mouth, tongue] = self.mouth(gape);
            flat(cv, &mouth, ink.mouth[0], None);
            if gape > 0.3 {
                flat(cv, &tongue, ink.mouth[1], None);
            }
        }
        let upper = self.upper(gape);
        flat(cv, &upper, ink.orange[1], out);
        if self.away() {
            flat(cv, &self.ridge(gape), ink.orange[0], None);
        }
        self.skull(cv, ink);
        if !self.away() {
            flat(cv, &upper, ink.orange[1], None);
            flat(cv, &self.ridge(gape), ink.orange[0], None);
        }
        self.nostrils(cv, ink, gape);
        self.eyes(cv, ink, blink, brow);
    }

    /// The upper beak alone, over what it holds; looking away, the skull too, which is nearer to us than the loot.
    pub fn over(&self, cv: &mut Canvas, ink: &Ink, gape: f64, blink: f64, brow: f64) {
        let gape = gape.clamp(0.0, 1.0);
        let f = (self.f[0], -self.f[1]);
        let (l2, from) = ((f.0 * f.0 + f.1 * f.1).max(0.05), self.base() + 3.0);
        shape(
            cv,
            &self.upper(gape),
            |_| ink.orange[1],
            Some(ink.out),
            |q| {
                let v = sub(q, self.at);
                (v.0 * f.0 + v.1 * f.1) / (l2 * self.s) > from
            },
        );
        flat(cv, &self.ridge(gape), ink.orange[0], None);
        self.nostrils(cv, ink, gape);
        if self.away() {
            self.skull(cv, ink);
            self.eyes(cv, ink, blink, brow);
        }
    }

    fn nostrils(&self, cv: &mut Canvas, ink: &Ink, gape: f64) {
        if self.s < 0.7 {
            return;
        }
        for side in [1.0, -1.0] {
            if 0.75 * side * self.r[2] + 0.45 * self.u[2] + 0.1 * self.f[2] > 0.12 {
                let p = self.px([self.base() + 4.4, side * 1.9, 1.3 + 0.7 * gape]);
                cv.put(p.0.floor() as i32, p.1.floor() as i32, ink.orange[2]);
            }
        }
    }
}

/// How far a neck of this length is let out: it thins as it stretches, and never below 3 px.
fn stretch(l: f64) -> f64 {
    (58.0 / l.max(1.0)).sqrt().clamp(0.62, 1.06)
}

/// A neck's middle line, from the ball to the skull, and its radii, in frame pixels.
pub(super) struct Neck {
    pub line: Vec<P2>,
    pub rad: Vec<f64>,
}

impl Neck {
    /// From `root` (leaving the ball along the unit direction `off`) to `nape`; the head looks along `gaze` (a unit
    /// direction on the drawing). `bend` as [`Pose::bend`], `side` which way the S leans (-1 to 1).
    pub fn new(root: P2, off: P2, nape: P2, gaze: P2, bend: f64, side: f64, s: f64) -> Neck {
        const N: usize = 30;
        let v = sub(nape, root);
        let l = len(v).max(1e-6);
        let e = (v.0 / l, v.1 / l);
        let n = (-e.1 * side, e.0 * side);
        let a = bend.clamp(-2.0, 2.0) * (6.5 * s + 0.05 * l);
        let norm = |p: P2| mul(p, 1.0 / len(p).max(0.2));
        let from = norm(add(mul(e, 0.62), mul(off, 0.38)));
        let to = norm(add(mul(e, 0.72), mul(gaze, 0.28)));
        let ctl = [
            root,
            add(add(root, mul(from, l * 0.36)), mul(n, a * 1.35)),
            sub(sub(nape, mul(to, l * 0.36)), mul(n, a * 1.35)),
            nape,
        ];
        let knot = (bend.abs() - 2.0).clamp(0.0, 1.2);
        let k = stretch(l / s) * s;
        let mut line = Vec::with_capacity(N + 1);
        let mut rad = Vec::with_capacity(N + 1);
        for i in 0..=N {
            let u = i as f64 / N as f64;
            let mut p = cubic(ctl, u);
            if knot > 0.0 {
                // one turn of the neck round itself, pulled tight as it grows
                let w = smooth(0.18, 0.86, u) * dmath::TAU;
                let r = 13.0 * s * knot;
                p = add(p, mul(e, 1.5 * r * dmath::sin(w)));
                p = add(
                    p,
                    mul(n, r * (1.0 - dmath::cos(w)) - r * 0.6 * dmath::sin(u * dmath::PI)),
                );
            }
            line.push(p);
            // broad where it leaves the ball, slim under the head
            let r = lerp(6.0, 4.1, smooth(0.0, 0.75, u)) + 0.9 * (1.0 - smooth(0.0, 0.16, u));
            rad.push((r * k).max(3.0 * s));
        }
        Neck { line, rad }
    }

    /// A lump `at` of the way down from the head.
    fn swallow(&mut self, at: f64, s: f64) {
        let n = self.rad.len() as f64 - 1.0;
        let on = (at / 0.10).clamp(0.0, 1.0) * ((1.0 - at) / 0.10).clamp(0.0, 1.0);
        for (i, r) in self.rad.iter_mut().enumerate() {
            let d = (1.0 - at - i as f64 / n) / 0.105;
            *r += 5.0 * s * on * dmath::exp(-d * d);
        }
    }

    fn length(&self) -> f64 {
        self.line.windows(2).map(|w| len(sub(w[1], w[0]))).sum()
    }

    /// The point `u` of its length along, the direction there, and the radius.
    fn at(&self, u: f64) -> (P2, P2, f64) {
        let mut left = u.clamp(0.0, 1.0) * self.length();
        let n = self.line.len() - 1;
        let mut i = 0;
        let mut d = sub(self.line[1], self.line[0]);
        while i + 1 < n && left > len(d) {
            left -= len(d);
            i += 1;
            d = sub(self.line[i + 1], self.line[i]);
        }
        let t = (left / len(d).max(1e-6)).min(1.0);
        (
            add(self.line[i], mul(d, t)),
            mul(d, 1.0 / len(d).max(1e-6)),
            lerp(self.rad[i], self.rad[i + 1], t),
        )
    }

    /// Draws it: ruffled feathers under it, the tube, and with `strap` the strap round it and a ruff where it comes out
    /// of the glass.
    pub fn draw(&self, cv: &mut Canvas, ink: &Ink, s: f64, strap: bool, dirt: f64) {
        if strap {
            let (p, d, r) = self.at(0.0);
            for (i, a) in [-1.75, 1.75, -1.05, 1.05, -0.36, 0.36].into_iter().enumerate() {
                let go = turned((-d.0, -d.1), a);
                let col = ink.white[usize::from(i % 4 > 1)];
                flat(cv, &petal(p, go, r + 4.4 * s, 7.0 * s), col, Some(ink.out));
            }
        }
        if dirt > 0.03 {
            for (u, side) in [(0.30, 1.0), (0.48, -1.0), (0.62, 1.0), (0.80, -1.0)] {
                let (p, d, r) = self.at(u);
                let n = (-d.1 * side, d.0 * side);
                let b = add(p, mul(n, r - 2.0 * s));
                let go = add(mul(n, 0.8), mul(d, -0.6));
                flat(
                    cv,
                    &spike(b, go, (2.0 + 8.0 * dirt) * s, 5.0 * s),
                    ink.white[1],
                    Some(ink.out),
                );
            }
        }
        let l = self.length();
        let (a, w) = ((0.20 * l).min(15.0 * s) + 1.0 * s, 1.9 * s);
        let (o, wh) = (ink.orange, ink.white);
        tube(
            cv,
            &self.line,
            &self.rad,
            wh,
            ink.out,
            |at, c| {
                if !strap || (at - a).abs() > w {
                    c
                } else if c == wh[0] {
                    o[0]
                } else if c == wh[2] {
                    o[2]
                } else {
                    o[1]
                }
            },
            |_, _, _| true,
        );
        if strap {
            // its hook: the ring that a sax hangs from
            let (p, d, r) = self.at(a / l.max(1e-6));
            let n = if d.0 < 0.0 { (d.1, -d.0) } else { (-d.1, d.0) };
            let q = add(p, mul(n, r * 0.35));
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                cv.put(q.0.floor() as i32 + dx, q.1.floor() as i32 + dy, ink.brass);
            }
        }
    }
}

/// A webbed foot, its heel at `at` on the frame, the leg coming down from `hip`.
pub(super) fn webbed(cv: &mut Canvas, ink: &Ink, hip: P2, at: P2, foot: &Foot, s: f64) {
    let up = foot.lift.max(0.0);
    let heel = (at.0, at.1 - up * s);
    let (c, sn) = (dmath::cos(foot.yaw), dmath::sin(foot.yaw));
    let slap = foot.slap.clamp(0.0, 1.0);
    // off the floor the toes hang
    let hang = 0.55 * (up / 6.0).min(1.0);
    let p = |u: f64, v: f64| {
        let (u, v) = (u * (1.0 + 0.14 * slap) * (1.0 - 0.3 * hang), v * (1.0 + 0.28 * slap));
        let y = (u * sn + v * c) * 0.72 - u * hang;
        (heel.0 + (u * c - v * sn) * s, heel.1 - y * s)
    };
    let web = [
        p(-3.4, 0.0),
        p(-1.0, 2.2),
        p(8.6, 6.4),
        p(7.4, 3.0),
        p(12.0, 0.0),
        p(7.4, -3.0),
        p(8.6, -6.4),
        p(-1.0, -2.2),
    ];
    let knee = add(mul(add(hip, heel), 0.5), (-1.6 * c * s, 0.0));
    let leg: Vec<P2> = (0..=6)
        .map(|i| cubic([hip, knee, knee, heel], f64::from(i) / 6.0))
        .collect();
    rod(cv, &leg, &[1.55 * s; 7], ink.orange, ink.out);
    flat(cv, &web, ink.orange[1], Some(ink.out));
    for v in [-1.0, 0.0, 1.0] {
        let (a, b) = (p(0.0, 0.0), if v == 0.0 { p(10.4, 0.0) } else { p(7.8, 5.2 * v) });
        for i in 0..=10 {
            let q = add(a, mul(sub(b, a), f64::from(i) / 10.0));
            cv.put(q.0.floor() as i32, q.1.floor() as i32, ink.orange[0]);
        }
    }
}

/// How a wing is held: how far open, swept, and the beat of it (as in [`Pose`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct Wing {
    pub open: f64,
    pub sweep: f64,
    pub flap: f64,
}

impl Wing {
    /// Draws the wing on `side` (1 its left, -1 its right) of a body of radius `r` round `c` that faces `yaw`, if it
    /// lies `behind` the body or in front of it as asked.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, cv: &mut Canvas, ink: &Ink, c: P2, r: f64, yaw: f64, side: f64, behind: bool, s: f64) {
        let e = smooth(0.0, 1.0, self.open);
        if e < 0.03 {
            return;
        }
        let fwd = [dmath::cos(yaw), dmath::sin(yaw), 0.0];
        let out = [-fwd[1] * side, fwd[0] * side, 0.0];
        let up = [0.0, 0.0, 1.0];
        let k = r / 27.0;
        let root = along([-7.0 * k, 11.0 * k, 17.0 * k], fwd, out, up);
        if (root[1] > 0.0) != behind {
            return;
        }
        let sw = self.sweep.clamp(-1.0, 1.0);
        let by = |v: [f64; 3]| {
            if sw < 0.0 {
                lerp(v[1], v[0], -sw)
            } else {
                lerp(v[1], v[2], sw)
            }
        };
        let rad = |a: f64| a * dmath::PI / 180.0;
        // seen from its side the wings are thrown up and back, clear of the glass, and their feathers trail; seen from
        // the front or the back they are spread, and the feathers hang
        let beside = smooth(0.0, 0.9, fwd[0].abs());
        let near = beside * (-out[1] * 4.0).clamp(0.0, 1.0);
        let pick =
            |spread: [f64; 3], far: [f64; 3], close: [f64; 3]| lerp(lerp(by(spread), by(far), beside), by(close), near);
        let rise = pick([2.0, 22.0, 56.0], [16.0, 30.0, 58.0], [26.0, 48.0, 70.0]);
        let rise = rad(rise + 24.0 * self.flap.clamp(-1.0, 1.0));
        let back = rad(pick([10.0, 0.0, 0.0], [66.0, 26.0, 6.0], [74.0, 48.0, 30.0]));
        let droop = rad(pick([88.0, 88.0, 88.0], [8.0, 26.0, 46.0], [10.0, 30.0, 40.0]));
        let (cr, sr, cb, sb) = (dmath::cos(rise), dmath::sin(rise), dmath::cos(back), dmath::sin(back));
        let a = along([-cr * sb, cr * cb, sr], fwd, out, up);
        let b = along([-dmath::cos(droop), 0.0, -dmath::sin(droop)], fwd, out, up);
        let ab = dot(a, b);
        let b = unit(std::array::from_fn(|i| b[i] - ab * a[i]));
        let big = s * k.max(0.62);
        let arm = 28.0 * e * big;
        let at = |u: f64, bow: f64| -> P2 {
            let v: P3 = std::array::from_fn(|i| root[i] * s + a[i] * arm * u + b[i] * arm * bow);
            add(c, flatten(v))
        };
        let mut quill = |u: f64, t: f64, l: f64, w: f64, col: Rgb| {
            let t = rad(t) * lerp(0.3, 1.0, e);
            let v: P3 = std::array::from_fn(|i| a[i] * dmath::cos(t) + b[i] * dmath::sin(t));
            let q = flatten(v);
            let m = len(q).max(1e-6);
            let l = l * lerp(0.45, 1.0, m.min(1.0)) * e * big;
            flat(cv, &petal(at(u, 0.0), mul(q, 1.0 / m), l, w * big), col, Some(ink.out));
        };
        // the long feathers fan from the tip inward, white and grey in turn, the short ones lie over their roots; a
        // small goose has fewer, or it would be all outline
        let (long, short) = if big < 0.75 { (4, 0) } else { (7, 4) };
        for i in (0..long).rev() {
            let col = ink.white[usize::from(i % 2 != 0)];
            let i = f64::from(i) / f64::from(long - 1);
            quill(
                1.0 - 0.72 * i,
                4.0 + 92.0 * i,
                38.0 - 13.0 * i,
                if short > 0 { 9.2 } else { 13.0 },
                col,
            );
        }
        for i in (0..short).rev() {
            let col = ink.white[if i % 2 == 0 { 1 } else { 0 }];
            let i = f64::from(i);
            quill(0.94 - 0.22 * i, 30.0 + 18.0 * i, 16.0 - 1.0 * i, 8.4, col);
        }
        let line: Vec<P2> = (0..=8)
            .map(|i| {
                let u = f64::from(i) / 8.0;
                at(u * 1.02, -0.13 * dmath::sin(u * dmath::PI))
            })
            .collect();
        let rr: Vec<f64> = (0..=8)
            .map(|i| lerp(5.8, 3.6, f64::from(i) / 8.0) * lerp(0.5, 1.0, e) * big)
            .collect();
        rod(cv, &line, &rr, ink.white, ink.out);
    }
}

/// The tail of a body of radius `r` round `c` that faces `yaw`: whether it lies behind the body, and its feathers.
#[allow(clippy::too_many_arguments)]
pub(super) fn tail(cv: &mut Canvas, ink: &Ink, c: P2, r: f64, yaw: f64, wag: f64, dirt: f64, behind: bool, s: f64) {
    let (cy, sy) = (dmath::cos(yaw), dmath::sin(yaw));
    if (sy < 0.55) != behind {
        return;
    }
    let k = r / 27.0;
    // it sits on the rim, and comes round onto the ball only when the goose walks away
    let base = (-cy * 25.0 * k, (15.0 * sy - 4.0) * k);
    let d = flatten([-cy * 0.80, -sy * 0.80, 0.62]);
    let m = len(d).max(1e-6);
    let d = turned(mul(d, 1.0 / m), 0.38 * wag);
    let base = add(c, mul(base, s));
    let l = lerp(17.0, 23.0, m.min(1.0)) * s * k;
    let lean = (3.0 * cy).clamp(-1.0, 1.0);
    let w = (7.6 * k).max(4.6) * s;
    if dirt > 0.03 {
        for a in [-1.15, 1.1] {
            let l = l * (0.45 + 0.45 * dirt);
            flat(cv, &spike(base, turned(d, a), l, w * 0.75), ink.white[1], Some(ink.out));
        }
    }
    for (i, a) in [0.62, -0.62, 0.0].into_iter().enumerate() {
        let spread = a * (1.0 + 0.35 * dirt + 0.45 * smooth(0.6, 1.0, sy));
        // the lowest feather is the shortest
        let l = l * [0.86 + 0.08 * lean, 0.86 - 0.08 * lean, 1.06][i];
        let col = ink.white[usize::from(i != 2)];
        flat(cv, &spike(base, turned(d, spread), l, w), col, Some(ink.out));
    }
}

impl Pose {
    /// A point given from the ball's middle, on the frame.
    fn px(&self, v: P2) -> P2 {
        add(self.c, mul(v, self.s))
    }

    fn skull(&self) -> Head {
        Head::new(self.px(self.head), self.gaze, self.front, self.s)
    }

    /// The neck as it is in this pose.
    fn neck(&self) -> Neck {
        let h = self.skull();
        let l = len(self.root);
        let off = if l > 1e-3 { mul(self.root, 1.0 / l) } else { (0.0, -1.0) };
        let side = (1.5 * dmath::cos(self.yaw)).clamp(-1.0, 1.0);
        let g = (h.f[0], -h.f[1]);
        let mut n = Neck::new(self.px(self.root), off, h.nape(), g, self.bend, side, self.s);
        if let Some(u) = self.neck_fat {
            n.swallow(u, self.s);
        }
        n
    }

    /// Draws one layer of it.
    pub fn draw(&self, cv: &mut Canvas, part: Part) {
        let ink = Ink::new(self.flash);
        let dirt = self.dirt.clamp(0.0, 1.0);
        let wing = Wing {
            open: self.wings,
            sweep: self.sweep,
            flap: self.flap,
        };
        let behind = part == Part::Behind;
        match part {
            Part::Behind | Part::Front => {
                tail(cv, &ink, self.c, 27.0, self.yaw, self.tail, dirt, behind, self.s);
                for side in [1.0, -1.0] {
                    wing.draw(cv, &ink, self.c, 27.0, self.yaw, side, behind, self.s);
                }
                if part == Part::Front {
                    let far = usize::from(self.feet[0].at.1 > self.feet[1].at.1);
                    for f in [self.feet[far], self.feet[1 - far]] {
                        let hip = self.px((f.at.0 * 0.72, 22.5));
                        webbed(cv, &ink, hip, self.px(f.at), &f, self.s);
                    }
                }
            }
            Part::Neck => self.neck().draw(cv, &ink, self.s, true, dirt),
            Part::HeadUnder => {
                let h = self.skull();
                if dirt > 0.03 {
                    for (x, a) in [(-4.0, 0.9), (-1.0, 0.35), (-6.5, 1.5)] {
                        let (p, q) = (h.px([x, 0.0, 4.0]), h.px([x - a * 4.0, 0.0, 9.0]));
                        let d = sub(q, p);
                        let d = mul(d, 1.0 / len(d).max(1e-6));
                        flat(
                            cv,
                            &spike(p, d, (3.0 + 7.0 * dirt) * self.s, 4.4 * self.s),
                            ink.white[0],
                            Some(ink.out),
                        );
                    }
                }
                h.under(cv, &ink, self.gape, self.blink, self.brow);
            }
            Part::HeadOver => self.skull().over(cv, &ink, self.gape, self.blink, self.brow),
        }
    }

    /// The grip: the frame pixel between the two halves of the beak, and [`Pose::gaze`].
    pub fn beak(&self) -> (P2, f64) {
        (self.skull().grip(), self.gaze)
    }
}

/// How a thing in the beak is turned, for [`super::loot::Thing::draw`]. `side` 0: the goose faces right and the thing
/// sticks out ahead, read outward. `side` 1: it faces left and has the thing by its far end, so that it still reads from
/// left to right and sticks out ahead just as far. Between them (it turns round) the thing slides through the beak: pass
/// the same `side` to [`super::loot::Thing::handle`]. With `gaze` going round to `PI` or `-PI` as `side` goes to 1 the
/// thing stays level all the way.
pub(super) fn carry(gaze: f64, side: f64) -> f64 {
    let side = side.clamp(0.0, 1.0);
    // each way round is measured from where the goose looks, with more room upward, where the swings are drawn back
    let wrap = |a: f64, mid: f64| (a - mid + dmath::PI).rem_euclid(dmath::TAU) - dmath::PI + mid;
    let room = |w: f64| dmath::PI * 0.25 * (1.0 - 2.0 * w.min(0.5));
    let right = wrap(gaze, room(side));
    let left = wrap(gaze - dmath::PI, -room(1.0 - side));
    lerp(right, left, side)
}
