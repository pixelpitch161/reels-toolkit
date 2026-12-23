//! The saucer: a kettledrum seen in the round. The drum is worked out pixel by pixel (its skin with the waves that run
//! over it, the silver hoop, the hammered copper bowl with a hatch in its belly), so it can lean any way and stay hard
//! pixels in flat tones; the eight lamps on its screws and the two mallets it wears as antennae are drawn on top. The
//! fighter's own glass ball is its dome.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;

use super::kit::{BLOWN, COPPER, FELT, INK, LAMP, P2, SILVER, SKIN, Sheet, WOOD, between, lerp, mix};

/// Which way its top points, seen from the camera: right, up, toward us.
pub(super) type Way = [f64; 3];

/// How far it leans toward us at rest, so that its skin is seen.
const REST: f64 = 0.40;

/// The way its top points when it leans `right` and `toward` us (0: at rest; 1 is about 40 degrees).
pub(super) fn lean(right: f64, toward: f64) -> Way {
    unit([right, dmath::cos(REST), dmath::sin(REST) + toward])
}

/// Its top `deg` degrees toward us from upright (under 0 we see its belly), leaning `roll` radians to the right.
pub(super) fn tipped(deg: f64, roll: f64) -> Way {
    let e = deg * PI / 180.0;
    [
        dmath::sin(roll) * dmath::cos(e),
        dmath::cos(roll) * dmath::cos(e),
        dmath::sin(e),
    ]
}

fn unit(a: Way) -> Way {
    let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-9);
    a.map(|v| v / n)
}

fn dot(a: Way, b: Way) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: Way, b: Way) -> Way {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Where the light comes from: the left, up, toward us.
const SUN: Way = [-0.45, 0.76, 0.47];

/// A blow on the skin: where (in radii, along the drum's own two ways), how deep it is now, and how far its wave is out.
#[derive(Clone, Copy, Debug)]
pub(super) struct Dint {
    pub(super) at: P2,
    pub(super) deep: f64,
    pub(super) wave: f64,
    pub(super) high: f64,
}

/// The drum.
#[derive(Clone, Debug)]
pub(super) struct Drum {
    /// The middle of its skin on the picture.
    pub(super) c: P2,
    /// Its radius in pixels.
    pub(super) r: f64,
    /// How deep its bowl is, in radii.
    pub(super) deep: f64,
    pub(super) top: Way,
    /// How far it is turned round itself.
    pub(super) turn: f64,
    /// Which of its lamps burn, and one that flashes.
    pub(super) lamps: [bool; 8],
    pub(super) flash: Option<usize>,
    /// How far its hatch is open, 0 to 1.
    pub(super) hatch: f64,
    /// Blows on its skin.
    pub(super) dints: Vec<Dint>,
    /// How far the hoop has jumped off its rim, in radii.
    pub(super) jump: f64,
    /// A bulge of its belly from inside: which way round it, and how far, in radii.
    pub(super) bulges: Vec<(f64, f64)>,
}

/// Its hoop: how high, in radii.
const HOOP: f64 = 0.15;
/// The bowl's radius under the hoop.
const BOWL: f64 = 0.92;
/// The skin ends here.
const RIM: f64 = 0.875;

impl Drum {
    pub(super) fn new(c: P2, r: f64, top: Way) -> Drum {
        Drum {
            c,
            r,
            deep: 0.70,
            top: unit(top),
            turn: 0.0,
            lamps: [true; 8],
            flash: None,
            hatch: 0.0,
            dints: Vec::new(),
            jump: 0.0,
            bulges: Vec::new(),
        }
    }

    /// Its two ways across, square to its top: the first to the right as we see it.
    fn sides(&self) -> (Way, Way) {
        let a = unit(cross(self.top, [0.0, 0.0, 1.0]));
        let a = if a[0] < 0.0 { a.map(|v| -v) } else { a };
        // (the second points toward us, down the picture)
        let b = cross(a, self.top);
        (a, b)
    }

    /// A place on it on the picture: `u` to its right, `w` toward us, `h` above its skin, in radii. With how near it is.
    pub(super) fn on(&self, u: f64, w: f64, h: f64) -> (P2, f64) {
        let (a, b) = self.sides();
        let q: Way = std::array::from_fn(|i| (a[i] * u + b[i] * w + self.top[i] * h) * self.r);
        ((self.c.0 + q[0], self.c.1 - q[1]), q[2])
    }

    /// How high the skin is at a place on it.
    fn swell(&self, u: f64, w: f64) -> f64 {
        if self.dints.is_empty() {
            return 0.0;
        }
        let edge = ((RIM - dmath::hypot(u, w)) / 0.2).clamp(0.0, 1.0);
        let mut z = 0.0;
        for d in &self.dints {
            let q = dmath::hypot(u - d.at.0, w - d.at.1);
            // (far off, both are nothing)
            if q < 0.9 {
                z -= d.deep * dmath::exp(-(q / 0.26) * (q / 0.26));
            }
            let e = (q - d.wave) / 0.10;
            if d.high != 0.0 && e.abs() < 3.2 {
                z += d.high * dmath::exp(-e * e);
            }
            // (and the trough that follows it)
            let e = (q - d.wave + 0.20) / 0.10;
            if d.high != 0.0 && e.abs() < 3.2 {
                z -= 0.7 * d.high * dmath::exp(-e * e);
            }
        }
        z * edge
    }

    /// Draws the drum: no lamps, no mallets.
    pub(super) fn draw(&self, sh: &mut Sheet) {
        let (a, b) = self.sides();
        let n = self.top;
        let ro = self.r;
        let reach = ro * (1.08 + self.jump.max(0.0));
        let low = ro * (HOOP + self.deep + 0.25);
        // the box of the picture it can cover
        let down = low * n[1].max(0.0) + reach;
        let up = low * (-n[1]).max(0.0) + reach + self.jump * ro;
        let left = reach + low * n[0].max(0.0);
        let right = reach + low * (-n[0]).max(0.0);
        let (x0, x1) = ((self.c.0 - left).floor() as i64, (self.c.0 + right).ceil() as i64);
        let (y0, y1) = ((self.c.1 - up).floor() as i64, (self.c.1 + down).ceil() as i64);
        for y in y0.max(0)..=y1.min(bf_picture::config::H as i64 - 1) {
            for x in x0.max(0)..=x1.min(bf_picture::config::W as i64 - 1) {
                let (px, py) = ((x as f64 + 0.5 - self.c.0) / ro, -(y as f64 + 0.5 - self.c.1) / ro);
                if let Some(col) = self.pixel(px, py, a, b, n) {
                    sh.set(x, y, col);
                }
            }
        }
    }

    /// The colour at a place, in radii from the middle of the skin, right and up as we see it.
    fn pixel(&self, px: f64, py: f64, a: Way, b: Way, n: Way) -> Option<V3> {
        // along the way we look, a point is (px, py, z): on the drum's own axes each is a line in z
        let (u0, w0, h0) = (px * a[0] + py * a[1], px * b[0] + py * b[1], px * n[0] + py * n[1]);
        let (ua, wa, ha) = (a[2], b[2], n[2]);
        let mut best: Option<(f64, V3)> = None;
        let mut take = |z: f64, col: V3| {
            if best.is_none_or(|(q, _)| z > q) {
                best = Some((z, col));
            }
        };
        let lift = self.jump;
        // the top: the hoop's face and the skin
        if ha > 0.02 {
            let z = (lift - h0) / ha;
            let (u, w) = (u0 + ua * z, w0 + wa * z);
            let r = dmath::hypot(u, w);
            if r <= 1.0 && r > RIM {
                let g = dmath::cos(2.0 * (dmath::atan2(w, u) - 2.4));
                let i = ((g * 1.5 + 2.9) as usize).clamp(1, 4);
                take(z, if r < RIM + 0.02 { SILVER[0] } else { SILVER[i] });
            }
            let mut z = -h0 / ha;
            for _ in 0..3 {
                let (u, w) = (u0 + ua * z, w0 + wa * z);
                z = (self.swell(u, w) - h0) / ha;
            }
            let (u, w) = (u0 + ua * z, w0 + wa * z);
            let r = dmath::hypot(u, w);
            if r <= RIM {
                let col = if self.dints.is_empty() {
                    if r > 0.80 {
                        SKIN[1]
                    } else if dmath::cos(dmath::atan2(w, u) + 2.3) > 0.55 && r > 0.3 {
                        SKIN[3]
                    } else {
                        SKIN[2]
                    }
                } else {
                    const E: f64 = 0.02;
                    let gu = (self.swell(u + E, w) - self.swell(u - E, w)) / (2.0 * E);
                    let gw = (self.swell(u, w + E) - self.swell(u, w - E)) / (2.0 * E);
                    // (lit from the left and the back)
                    let t = 0.75 * gu + 0.65 * gw;
                    let hue = [
                        [112.0, 92.0, 92.0],
                        [160.0, 140.0, 124.0],
                        SKIN[2],
                        [250.0, 246.0, 230.0],
                        [255.0, 255.0, 250.0],
                    ];
                    if r > 0.845 {
                        SKIN[1]
                    } else {
                        hue[((t * 4.0 + 2.5).floor()).clamp(0.0, 4.0) as usize]
                    }
                };
                take(z, col);
            }
        }
        // the hoop's outside
        let (qa, qb) = (ua * ua + wa * wa, u0 * ua + w0 * wa);
        let round = |r: f64| -> Option<f64> {
            let qc = u0 * u0 + w0 * w0 - r * r;
            let d = qb * qb - qa * qc;
            (d >= 0.0 && qa > 1e-9).then(|| (-qb + d.sqrt()) / qa)
        };
        if let Some(z) = round(1.0) {
            let h = h0 + ha * z - lift;
            if (-HOOP..=0.0).contains(&h) {
                let (u, w) = (u0 + ua * z, w0 + wa * z);
                let face: Way = std::array::from_fn(|i| a[i] * u + b[i] * w);
                let k = dot(face, SUN) * 0.5 + 0.5 - h * -1.2;
                let col = if h < -HOOP * 0.84 {
                    SILVER[0]
                } else {
                    SILVER[((k * 5.0) as usize).min(4)]
                };
                take(z, col);
            }
        }
        // under a hoop that has jumped: the bowl's neck
        if lift > 0.0
            && let Some(z) = round(BOWL)
        {
            let h = h0 + ha * z;
            if (-HOOP..=lift).contains(&h) {
                take(z, INK);
            }
        }
        // the hoop's underside
        if ha < -0.02 {
            let z = (lift - HOOP - h0) / ha;
            let r = dmath::hypot(u0 + ua * z, w0 + wa * z);
            if (BOWL..=1.0).contains(&r) {
                take(z, SILVER[1]);
            }
        }
        // the bowl: half an egg under the hoop
        let (da, db) = (1.0 / BOWL, 1.0 / self.deep);
        let (uu, ww, hh) = (u0 * da, w0 * da, (h0 + HOOP) * db);
        let (vu, vw, vh) = (ua * da, wa * da, ha * db);
        let blow = 1.0
            + self
                .bulges
                .iter()
                .map(|&(turn, far)| {
                    // (roughly where on the bowl this pixel is)
                    let near = dmath::cos(dmath::atan2(w0, u0) - turn).max(0.0);
                    let near = near * near;
                    far * (near * near)
                })
                .sum::<f64>();
        let (qa, qb) = (vu * vu + vw * vw + vh * vh, uu * vu + ww * vw + hh * vh);
        let qc = uu * uu + ww * ww + hh * hh - blow * blow;
        let d = qb * qb - qa * qc;
        if d >= 0.0 {
            for z in [(-qb + d.sqrt()) / qa, (-qb - d.sqrt()) / qa] {
                let (u, w, h) = (u0 + ua * z, w0 + wa * z, h0 + ha * z + HOOP);
                if h > 0.0 {
                    continue;
                }
                take(z, self.copper(u, w, h, a, b, n));
                break;
            }
        }
        best.map(|(_, c)| c)
    }

    /// The bowl's colour at a place on it.
    fn copper(&self, u: f64, w: f64, h: f64, a: Way, b: Way, n: Way) -> V3 {
        let r = dmath::hypot(u, w) / BOWL;
        if self.hatch > 0.0 {
            let open = 0.52 * self.hatch;
            if r < open {
                return if r < open * 0.6 {
                    [255.0, 255.0, 236.0]
                } else {
                    [255.0, 240.0, 170.0]
                };
            }
            if r < open + 0.07 {
                return INK;
            }
        }
        let th = dmath::atan2(w, u) + self.turn;
        // down the bowl, 0 at the hoop to 1 at the bottom
        let v = (dmath::asin((-h / self.deep).clamp(0.0, 1.0)) / (PI / 2.0)).clamp(0.0, 0.999);
        let mut m: Way = unit([u / (BOWL * BOWL), w / (BOWL * BOWL), h / (self.deep * self.deep)]);
        // the hammer's marks: rows of round dents
        const ROWS: f64 = 4.0;
        let row = (v * ROWS).floor();
        let n_row = (ROWS * 5.6 * dmath::cos((row + 0.5) / ROWS * PI / 2.0))
            .round()
            .max(5.0);
        let du = (th / TAU * n_row + 0.5 * (row % 2.0)).rem_euclid(1.0) - 0.5;
        let dv = (v * ROWS).fract() - 0.5;
        if du * du + dv * dv < 0.13 {
            let t = [-dmath::sin(th - self.turn), dmath::cos(th - self.turn)];
            m[0] -= 0.95 * du * t[0];
            m[1] -= 0.95 * du * t[1];
            m[2] += 0.95 * dv;
            m = unit(m);
        }
        let face: Way = std::array::from_fn(|i| a[i] * m[0] + b[i] * m[1] + n[i] * m[2]);
        // lit from above, and by the floor from below
        let k = dot(face, SUN) * 0.5 + 0.56 + 0.10 * (-face[1]).max(0.0);
        COPPER[((k * 5.0).max(0.0) as usize).min(4)]
    }

    /// Its lamps and the screws they sit on: `front` those before its dome, else those behind it.
    pub(super) fn lamps(&self, sh: &mut Sheet, front: bool) {
        let k = self.r / 50.0;
        let mut all: Vec<(f64, usize, f64)> = (0..8)
            .map(|i| {
                let a = self.turn + PI / 8.0 + TAU * i as f64 / 8.0;
                (self.on(dmath::cos(a), dmath::sin(a), 0.0).1, i, a)
            })
            .collect();
        all.sort_by(|p, q| p.0.total_cmp(&q.0));
        for (z, i, a) in all {
            if (z >= 0.0) != front {
                continue;
            }
            let (u, w) = (dmath::cos(a), dmath::sin(a));
            let lift = self.jump * 1.4;
            let p = self.on(u * 0.985, w * 0.985, 0.085 + lift).0;
            // from above the screws of the near side are seen, from below those of the far side hide
            if self.top[2] < 0.0 && z < 0.0 {
                continue;
            }
            if front || self.top[2] < 0.0 {
                let foot = self.on(u * 1.02, w * 1.02, -HOOP - 0.10).0;
                sh.seg(p, foot, (4.0 * k).max(3.0), INK);
                sh.seg(p, foot, (2.0 * k).max(1.0), SILVER[3]);
            }
            let r = 4.4 * k;
            sh.oval(p, r + 1.0, r + 1.0, INK);
            if self.flash == Some(i) && self.lamps[i] {
                sh.oval(p, r, r, LAMP[3]);
            } else if self.lamps[i] {
                sh.oval(p, r, r, LAMP[1]);
                sh.oval((p.0 + 0.3 * r, p.1 + 0.35 * r), r * 0.62, r * 0.55, LAMP[1]);
                sh.oval((p.0 - 0.2 * r, p.1 - 0.25 * r), r * 0.62, r * 0.6, LAMP[2]);
                sh.oval((p.0 - 0.3 * r, p.1 - 0.35 * r), r * 0.3, r * 0.3, LAMP[3]);
            } else {
                sh.oval(p, r, r, BLOWN[1]);
                sh.oval((p.0 - 0.3 * r, p.1 - 0.35 * r), r * 0.35, r * 0.35, BLOWN[2]);
                sh.oval((p.0 + 0.3 * r, p.1 + 0.3 * r), r * 0.4, r * 0.4, BLOWN[0]);
            }
        }
    }
}

/// A mallet from its hand's end to the middle of its felt head, `w` pixels thick, its head `r` pixels big.
pub(super) fn mallet(sh: &mut Sheet, hand: P2, bend: P2, head: P2, w: f64, r: f64) {
    let pts: Vec<P2> = (0..=8)
        .map(|i| {
            let u = f64::from(i) / 8.0;
            between(between(hand, bend, u), between(bend, head, u), u)
        })
        .collect();
    let fat = if r > 20.0 { 2.0 } else { 1.0 };
    sh.path(&pts, false, w + 2.0 * fat, INK);
    sh.path(&pts, false, w, WOOD[1]);
    let light: Vec<P2> = pts.iter().map(|p| (p.0 - w * 0.3, p.1 - w * 0.2)).collect();
    sh.path(&light, false, (w * 0.34).max(1.0), WOOD[2]);
    if w > 6.0 {
        let dark: Vec<P2> = pts.iter().map(|p| (p.0 + w * 0.32, p.1 + w * 0.2)).collect();
        sh.path(&dark, false, w * 0.28, WOOD[0]);
    }
    felt(sh, head, r, r * 0.94, fat);
}

/// A mallet's felt head.
pub(super) fn felt(sh: &mut Sheet, c: P2, rx: f64, ry: f64, ink: f64) {
    sh.oval(c, rx + ink, ry + ink, INK);
    sh.oval(c, rx, ry, FELT[0]);
    sh.oval((c.0 - 0.09 * rx, c.1 - 0.10 * ry), rx * 0.91, ry * 0.90, FELT[1]);
    sh.oval((c.0 - 0.20 * rx, c.1 - 0.23 * ry), rx * 0.78, ry * 0.74, FELT[2]);
    sh.oval((c.0 - 0.34 * rx, c.1 - 0.42 * ry), rx * 0.30, ry * 0.26, FELT[3]);
}

/// How its two mallets are: 0 up like antennae, 1 on the skin; under 0 drawn back for a blow.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Arms {
    pub(super) down: [f64; 2],
    /// How far they hang, and lean to a side.
    pub(super) droop: f64,
    pub(super) look: f64,
    /// They are not here now (somebody else draws them).
    pub(super) away: bool,
}

impl Arms {
    /// Draws both, round the dome's middle `c` with its radius `r`, in the drum's own lean.
    pub(super) fn draw(&self, sh: &mut Sheet, c: P2, r: f64, top: Way) {
        if self.away {
            return;
        }
        let k = r / 22.0;
        let roll = dmath::atan2(top[0], top[1].abs().max(0.2));
        let (cr, sr) = (dmath::cos(roll), dmath::sin(roll));
        let p = |x: f64, y: f64| (c.0 + (x * cr - y * sr) * k, c.1 + (x * sr + y * cr) * k);
        for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
            let d = self.down[i];
            let root = p(side * 9.0, -22.0);
            // the head goes from above the dome, out and round, to the skin beside it
            let (up, back, hit) = ((20.0, -46.0), (9.0, -56.0), (39.0, 6.0));
            let head = if d >= 0.0 {
                let a = lerp(-1.15, 0.62, d);
                let far = lerp(33.0, 41.0, d);
                let q = (6.0 + far * dmath::cos(a), -18.0 + far * dmath::sin(a) * 0.95);
                let near = 1.0 - (d / 0.12).min(1.0);
                let q = (lerp(q.0, up.0, near), lerp(q.1, up.1, near));
                let last = ((d - 0.85) / 0.15).clamp(0.0, 1.0);
                (lerp(q.0, hit.0, last), lerp(q.1, hit.1, last))
            } else {
                (lerp(up.0, back.0, -d), lerp(up.1, back.1, -d))
            };
            let hang = (self.droop * 7.0, self.droop * 26.0);
            let head = (side * (head.0 + hang.0) + self.look * 7.0, head.1 + hang.1);
            let mid = (
                side * 15.0 + self.look * 3.0,
                -35.0 + 10.0 * d.max(0.0) + self.droop * 4.0,
            );
            mallet(
                sh,
                root,
                p(mid.0, mid.1),
                p(head.0, head.1),
                (3.0 * k).max(2.0),
                6.4 * k,
            );
        }
    }
}

/// A star of light where something was struck.
pub(super) fn star(sh: &mut Sheet, c: P2, r: f64, col: V3) {
    let pts: Vec<P2> = (0..8)
        .map(|i| {
            let a = TAU * f64::from(i) / 8.0;
            let q = if i % 2 == 0 { r } else { r * 0.32 };
            (c.0 + q * dmath::cos(a), c.1 + q * dmath::sin(a))
        })
        .collect();
    sh.poly(&pts, col);
    let small: Vec<P2> = pts.iter().map(|&p| between(c, p, 0.5)).collect();
    sh.poly(&small, mix(col, [255.0; 3], 0.8));
}
