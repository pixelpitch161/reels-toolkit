//! What stands still, painted once for a fight: the bowl of steps, the floor round the ring with its low things, the cloth
//! round the ring, the canvas and the four posts.

use bf_core::dmath;

use super::super::entrance::px::{
    Area, Layer, Px, WI, bayer, clamp01, dither, f3, glow, lerp, line, mixc, mul, paint, poly, put, rnd, sprite, steps,
    u3, warp_quad,
};
use super::INK;
use super::boards::Boards;
use super::letters::vivid;
use super::mood::{Ground, Hem, Look, Print};
use crate::camera::{Cam, NEAR, V3};
use crate::config::{H, W};
use crate::img::{Img, Rgb8, RgbF};
use crate::scene::{A, AP, BACK, BLUE, CORNERS, FLOOR_Y, FRONT, POST_H, RED, to_world};
use crate::v3;

/// The camera of this arena: it stands still.
pub(in crate::ring) const PITCH: f64 = 58.0;
pub(in crate::ring) const DIST: f64 = 27.5;
pub(in crate::ring) const SY: f64 = 288.0;
pub(in crate::ring) const TARGET: V3 = [0.0, 0.25, 0.0];

/// The camera at rest.
pub(super) fn home() -> Cam {
    Cam::new(TARGET, DIST, 0.0, PITCH, 36.0, Some(SY), 0.0, NEAR)
}

/// The bowl: where its first row begins, how deep and how high a row is, and how many there are.
pub(super) const SEAT_R0: f64 = 6.2;
pub(super) const ROW_W: f64 = 0.82;
pub(super) const ROW_H: f64 = 0.40;
const ROWS: usize = 9;
/// Beyond this angle from the far side we look at the backs of the rows.
pub(super) const TURN: f64 = 1.75;

/// Everything the two fighters' things are made from.
pub(super) struct Kit {
    pub look: &'static Look,
    /// Each fighter's own card pattern, as big as the card.
    pub pat: [Rgb8; 2],
    /// The house's cloth, for the words that belong to nobody.
    pub house: Rgb8,
    /// Each fighter's colour at its brightest, as light, and as lamps.
    pub col: [Px; 2],
    pub light: [Px; 2],
    pub lit: [Px; 2],
    pub win: usize,
    pub names: [String; 2],
    pub cam: Cam,
}

impl Kit {
    pub(super) fn new(look: &'static Look, panels: &[RgbF; 2], names: &[String; 2], col: [V3; 2], win: usize) -> Kit {
        let own = col.map(|c| u3(c));
        let bright = own.map(|c| vivid(c, 246.0));
        Kit {
            look,
            pat: [0, 1].map(|k| {
                let p = &panels[k];
                let data = p.data.iter().map(|v| v.clamp(0.0, 255.0) as u8).collect();
                Img::from_vec(p.w, p.h, 3, data)
            }),
            house: house_cloth(look.cloth),
            col: bright,
            light: bright.map(|c| mixc(c, [255, 246, 226], 0.25)),
            lit: own.map(|c| mixc(vivid(c, 255.0), [255, 250, 236], 0.13)),
            win,
            names: [0, 1].map(|k| crate::names::drawn(&names[k]).to_uppercase()),
            cam: home(),
        }
    }

    /// `WINS!`, or `WIN!` after a name that is many.
    pub(super) fn wins(&self) -> &'static str {
        let n = &self.names[self.win];
        if n.ends_with('S') && !n.ends_with("SS") {
            "WIN!"
        } else {
            "WINS!"
        }
    }
}

/// Small stars from the canvas on the house's own cloth.
fn house_cloth(c: Px) -> Rgb8 {
    let mut a = Img::new(W, H, 3);
    paint(&mut a, Area::FRAME, |x, y| {
        let (u, v) = (f64::from(x % 40 - 20), f64::from((y + (x / 40 % 2) * 20) % 40 - 20));
        let star = hyp(u, v) < 7.0 + 5.0 * dmath::cos(2.5 * dmath::atan2(v, u)).abs();
        Some(mul(c, if star { 1.25 } else { 0.82 }))
    });
    a
}

pub(super) fn hyp(a: f64, b: f64) -> f64 {
    (a * a + b * b).sqrt()
}

/// How bright a colour is.
pub(super) fn luma(c: [f64; 3]) -> f64 {
    0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
}

/// A place on a circle round the ring: angle 0 is the far side, growing to the right.
pub(super) fn round(a: f64, r: f64, y: f64) -> V3 {
    [r * dmath::sin(a), y, -r * dmath::cos(a)]
}

/// The light on a row: it comes from the ring and dies towards the top.
pub(super) fn row_light(row: usize, an: f64) -> f64 {
    let row = row as f64;
    let k = if an.abs() < 1.7 {
        1.02 - 0.17 * row
    } else {
        0.95 - 0.15 * row
    };
    k.max(0.10)
}

/// A filled ellipse in the box from `(x0, y0)` to `(x1, y1)`, both ends in it.
pub(super) fn oval(img: &mut Img<u8>, (x0, y0, x1, y1): (i32, i32, i32, i32), c: Px) {
    let (a, b) = (f64::from(x1 - x0 + 1) / 2.0, f64::from(y1 - y0 + 1) / 2.0);
    paint(img, Area::new(x0, y0, x1 + 1, y1 + 1), |x, y| {
        let u = (f64::from(x - x0) + 0.5 - a) / a;
        let v = (f64::from(y - y0) + 0.5 - b) / b;
        (u * u + v * v <= 1.0).then_some(c)
    });
}

/// A filled box, both ends in it.
pub(super) fn rect(img: &mut Img<u8>, (x0, y0, x1, y1): (i32, i32, i32, i32), c: Px) {
    paint(img, Area::new(x0, y0, x1 + 1, y1 + 1), |_, _| Some(c));
}

/// The dark steps with a lit front edge, and the aisles with a small lamp on each step.
pub(super) fn bowl(kit: &Kit) -> Rgb8 {
    const SEGMENTS: usize = 180;
    let (look, cam) = (kit.look, &kit.cam);
    let mut img = Img::filled(W, H, &look.hall);
    type Piece = (f64, [(f64, f64); 4], Px);
    let mut all: Vec<Piece> = Vec::new();
    let turned = |a: f64| (a + dmath::PI).rem_euclid(2.0 * dmath::PI) - dmath::PI;
    for row in 0..ROWS {
        let (ra, y) = (SEAT_R0 + row as f64 * ROW_W, FLOOR_Y + row as f64 * ROW_H);
        let (rb, up) = (ra + ROW_W, y + ROW_H);
        for i in 0..SEGMENTS {
            let step = 2.0 * dmath::PI / SEGMENTS as f64;
            let (a, b) = (step * i as f64, step * (i + 1) as f64);
            let m = turned((a + b) / 2.0);
            let u = (m / (dmath::PI / 4.0)).rem_euclid(1.0);
            let aisle = u.min(1.0 - u) < 0.042;
            let k = row_light(row, m);
            let own = f3(kit.light[usize::from(dmath::sin(m) >= 0.0)]);
            let share = 0.10 * dmath::sin(m).abs();
            let top = [round(a, ra, up), round(b, ra, up), round(b, rb, up), round(a, rb, up)];
            let riser = [round(a, ra, y), round(b, ra, y), round(b, ra, up), round(a, ra, up)];
            for (quad, front) in [(top, false), (riser, true)] {
                let mid = v3::mean(&quad);
                if front && v3::dot(v3::sub(cam.pos, mid), [-dmath::sin(m), 0.0, dmath::cos(m)]) <= 0.0 {
                    continue;
                }
                let c = match (aisle, front) {
                    (true, _) => {
                        let c = if m.abs() < TURN {
                            look.aisle
                        } else {
                            mixc(look.aisle, look.tread, 0.62)
                        };
                        f3(c).map(|v| if front { v * 0.62 } else { v })
                    }
                    (_, false) => f3(look.tread),
                    (_, true) => f3(look.riser),
                };
                let c = u3(std::array::from_fn(|i| lerp(c[i], own[i], share) * k));
                let s = cam.wp(&quad);
                all.push((cam.depth(&[mid])[0], [s[0], s[1], s[2], s[3]], c));
            }
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, q, c) in &all {
        poly(&mut img, q, *c);
    }
    // the front edge of every step catches the light; on the near side we look at its back
    for row in 0..ROWS {
        let y = FLOOR_Y + (row + 1) as f64 * ROW_H;
        let an: Vec<f64> = (0..400)
            .map(|i| -dmath::PI + 2.0 * dmath::PI * f64::from(i) / 399.0)
            .collect();
        let pts: Vec<V3> = an.iter().map(|&a| round(a, SEAT_R0 + row as f64 * ROW_W, y)).collect();
        let s = cam.wp(&pts);
        for i in (0..399).filter(|&i| an[i].abs() <= TURN) {
            let own = kit.light[usize::from(an[i] >= 0.0)];
            let share = 0.30 * (2.0 * dmath::sin(an[i]).abs()).min(1.0);
            let c = mul(mixc(look.nose, own, share), 0.8 * row_light(row, an[i]));
            line(&mut img, s[i], s[i + 1], c);
        }
    }
    let quarter = |i: usize| turned(i as f64 * dmath::PI / 4.0);
    // the steps of the near aisles
    for row in 0..8 {
        for m in (0..8).map(quarter).filter(|m| m.abs() > TURN) {
            let (r, y) = (SEAT_R0 + row as f64 * ROW_W, FLOOR_Y + (row + 1) as f64 * ROW_H);
            let s = cam.wp(&[round(m - 0.034, r, y), round(m + 0.034, r, y)]);
            line(&mut img, s[0], s[1], mul(look.nose, 0.62 * row_light(row, m)));
            let low = |p: (f64, f64)| (p.0, p.1 + 1.0);
            line(&mut img, low(s[0]), low(s[1]), mul(look.riser, 0.8));
        }
    }
    for row in 0..7 {
        for m in (0..8).map(quarter) {
            let far = m.abs() < 1.6;
            let (out, down) = if far { (0.03, 0.1) } else { (0.75, 0.0) };
            let r = SEAT_R0 + row as f64 * ROW_W + out;
            let p = cam.wp(&[round(m, r, FLOOR_Y + (row + 1) as f64 * ROW_H - down)])[0];
            let k = row_light(row, m);
            for e in [-6.0, 6.0] {
                let (x, y) = ((p.0 + e) as i32, p.1 as i32);
                if !(3..WI - 2).contains(&x) || !(3..H as i32 - 2).contains(&y) {
                    continue;
                }
                let at = (f64::from(x), f64::from(y));
                glow(
                    &mut img,
                    at.0,
                    at.1,
                    7.0,
                    mul(look.lamp, 0.5),
                    0.55 * (0.4 + 0.6 * k),
                    5.0,
                );
                rect(&mut img, (x - 1, y, x, y), mul(look.lamp, 0.35 + 0.65 * k));
            }
        }
    }
    img
}

/// What each pixel of the frame sees of a level plane.
pub(super) struct Plane {
    /// The place in the hall, and in the ring's own directions.
    pub x: Vec<f64>,
    pub z: Vec<f64>,
}

impl Plane {
    pub(super) fn new(cam: &Cam, y: f64) -> Plane {
        let (mut xs, mut ys) = (Vec::with_capacity(W * H), Vec::with_capacity(W * H));
        for y in 0..H {
            for x in 0..W {
                xs.push(x as f64);
                ys.push(y as f64);
            }
        }
        let (x, z, _) = cam.ground_hit(&xs, &ys, y);
        Plane { x, z }
    }

    pub(super) fn ring(&self, i: usize) -> (f64, f64) {
        const Q: f64 = std::f64::consts::FRAC_1_SQRT_2;
        ((self.x[i] + self.z[i]) * Q, (self.z[i] - self.x[i]) * Q)
    }
}

/// The hash of a number, as the old shaders have it: 0 to 1.
fn hash(v: f64) -> f64 {
    (dmath::sin(v) * 43758.5453).rem_euclid(1.0)
}

/// The floor round the ring with its seams and low things, the boards' frames, and the cloth round the ring; and the lamps
/// of the boards.
pub(super) fn floor(kit: &Kit) -> (Layer, Boards) {
    let look = kit.look;
    let g = Plane::new(&kit.cam, FLOOR_Y);
    let mut o = sprite(W, H);
    let base = f3(look.floor);
    paint(&mut o, Area::FRAME, |i, j| {
        let n = j as usize * W + i as usize;
        let (x, z) = (g.x[n], g.z[n]);
        let r = hyp(x, z);
        if r >= SEAT_R0 + 0.02 {
            return None;
        }
        let (sx, sz) = g.ring(n);
        let m = sx.abs().max(sz.abs()) - AP;
        let near = dmath::exp(-m.clamp(0.0, 9.0) / 1.15);
        let mut k = 0.40 + 0.85 * near;
        if m < 0.5 {
            // the ring's own shadow
            k *= 0.42 + 1.1 * m.clamp(0.0, 0.5);
        }
        k += clamp01(1.0 - (r - 5.55).abs() / 0.8) * 0.30;
        let slice = (dmath::atan2(x, -z) / dmath::PI + 1.0) * 8.0;
        let (seam, light, mat) = match look.ground {
            Ground::Planks => {
                let u = z * 2.6;
                let p = u.floor();
                let joint = (x * 0.55 + hash(p * 12.9898) * 2.0).rem_euclid(1.0);
                let mat = hash(p * 78.233) * 0.16 - 0.05 + 0.03 * dmath::sin(x * 9.0 + p * 2.0);
                (u.rem_euclid(1.0) < 0.09 || joint < 0.012, false, mat)
            }
            other => {
                // mats laid like the slices of a cake
                let mut mat = (slice.floor() + f64::from(u8::from(r > 4.95))).rem_euclid(2.0) * 0.07;
                if other == Ground::Marble {
                    let v = dmath::sin(x * 1.7 + 2.2 * dmath::sin(z * 1.1) + z * 0.8);
                    mat += if v.abs() < 0.06 { 0.12 } else { 0.02 };
                }
                let rad = ((slice + 0.5).rem_euclid(1.0) - 0.5).abs() * dmath::PI / 8.0 * r;
                let e = r - 4.95;
                (
                    rad < 0.028 || e.abs() < 0.032,
                    (0.028..0.055).contains(&rad) || (0.03..0.062).contains(&e),
                    mat,
                )
            }
        };
        k *= 0.96 + mat;
        let own = f3(kit.light[usize::from(x >= 0.0)]);
        let spill = clamp01((x / 5.5).abs()) * near * 0.30 + clamp01(1.0 - (r - 5.5).abs() / 0.6) * 0.13;
        let spill = steps(spill, 9.0, i, j) * 0.62;
        let mut c: [f64; 3] = std::array::from_fn(|e| base[e] * k + own[e] * spill);
        if seam {
            c = c.map(|v| v * 0.62);
        } else if light {
            c = c.map(|v| v * 1.16);
        }
        if (r - 5.32).abs() < 0.028 {
            let l = f3(look.line);
            c = std::array::from_fn(|e| lerp(c[e], l[e], 0.45));
        }
        let grain = 1.0 + (rnd([5, i64::from(i), i64::from(j)]) - 0.5) * 0.05;
        Some(dither(c.map(|v| v * grain), 5.0, i, j))
    });
    things(kit, &mut o, &g);
    let mut boards = Boards::new(kit, &mut o);
    boards.behind(&apron(kit, &mut o));
    (Layer::new(&o), boards)
}

/// Ten lamps on the floor that light the mats, a bucket and a bottle at each fighter's side.
fn things(kit: &Kit, o: &mut Img<u8>, g: &Plane) {
    let (look, m) = (kit.look, &kit.look.metal);
    let shadow = mul(look.seam, 0.45);
    let spot = |deg: f64, r: f64, y: f64| {
        let p = kit.cam.wp(&[round(deg * dmath::PI / 180.0, r, y)])[0];
        (p.0 as i32, p.1 as i32)
    };
    let mut lamps = Vec::new();
    for d in [27.0, 50.0, 72.0, 106.0, 128.0] {
        for (k, s) in [(0, -1.0), (1, 1.0)] {
            let (x, y) = spot(d * s, 5.06, FLOOR_Y + 0.1);
            if (4..WI - 3).contains(&x) {
                lamps.push((x, y, k));
            }
        }
    }
    for &(x, y, k) in &lamps {
        let (fx, fy) = (f64::from(x), f64::from(y));
        let n = hyp(180.0 - fx, 300.0 - fy);
        let (ux, uy) = ((180.0 - fx) / n, (300.0 - fy) / n);
        let own = f3(kit.light[k]);
        paint_over(o, Area::round(fx, fy, 36.0, 36.0), |i, j, c| {
            let (sx, sz) = g.ring(j as usize * W + i as usize);
            let (dx, dy) = (f64::from(i) - fx, f64::from(j) - fy);
            let (al, ac) = (dx * ux + dy * uy, (dy * ux - dx * uy).abs());
            if al <= 0.0 || al >= 34.0 || sx.abs().max(sz.abs()) < AP + 0.1 {
                return c;
            }
            let v = clamp01(1.0 - ac / (3.0 + al * 0.55)) * (1.0 - al / 34.0) * 0.62;
            let v = steps(v, 7.0, i, j) * 0.75;
            u3(std::array::from_fn(|e| f64::from(c[e]) + v * own[e]))
        });
    }
    for (x, y, k) in lamps {
        let lit = mixc(kit.light[k], [255, 252, 240], 0.5);
        oval(o, (x - 7, y + 1, x + 7, y + 6), shadow);
        rect(o, (x - 6, y - 3, x + 6, y + 3), INK);
        rect(o, (x - 5, y - 4, x + 5, y + 4), INK);
        rect(o, (x - 5, y - 3, x + 5, y + 3), m[2]);
        rect(o, (x - 4, y - 3, x + 4, y - 3), m[4]);
        rect(o, (x - 4, y + 3, x + 4, y + 3), m[1]);
        rect(o, (x - 4, y - 1, x + 4, y + 1), kit.light[k]);
        rect(o, (x - 3, y - 1, x + 3, y + 1), lit);
        rect(o, (x - 2, y - 1, x + 1, y - 1), [255, 255, 250]);
    }
    for (k, s) in [(0, -1.0), (1, 1.0)] {
        let (x, y) = spot(116.0 * s, 4.62, FLOOR_Y);
        let (col, dark) = (mul(kit.col[k], 0.86), mul(kit.col[k], 0.42));
        oval(o, (x - 9, y - 1, x + 12, y + 6), shadow);
        let pail = |o: &mut Img<u8>, e: i32, c: Px| {
            let f = |a: i32| f64::from(a);
            poly(
                o,
                &[
                    (f(x - 7 + e), f(y - 7)),
                    (f(x + 6 - e), f(y - 7)),
                    (f(x + 5 - e), f(y + 4 - e)),
                    (f(x - 6 + e), f(y + 4 - e)),
                ],
                c,
            );
        };
        pail(o, 0, INK);
        pail(o, 1, col);
        rect(o, (x - 5, y - 6, x - 5, y + 2), mixc(col, [255, 255, 240], 0.55));
        rect(o, (x + 2, y - 5, x + 3, y + 3), dark);
        rect(o, (x - 5, y - 1, x + 4, y - 1), dark);
        oval(o, (x - 7, y - 11, x + 6, y - 5), INK);
        oval(o, (x - 6, y - 10, x + 5, y - 6), [120, 170, 214]);
        rect(o, (x - 4, y - 9, x + 1, y - 9), [236, 248, 255]);
        put(o, x + 3, y - 7, [236, 248, 255]);
        let b = x + if k == 0 { 11 } else { -11 };
        rect(o, (b - 3, y - 8, b + 2, y + 4), INK);
        rect(o, (b - 2, y - 5, b + 1, y + 3), [170, 206, 236]);
        rect(o, (b - 2, y - 4, b - 2, y + 2), [250, 254, 255]);
        rect(o, (b - 1, y - 8, b, y - 6), col);
    }
}

/// Changes the solid pixels of a sprite.
fn paint_over(o: &mut Img<u8>, area: Area, f: impl Fn(i32, i32, Px) -> Px) {
    for y in area.y0.max(0)..area.y1.min(o.h as i32) {
        for x in area.x0.max(0)..area.x1.min(o.w as i32) {
            let p = o.px_mut(x as usize, y as usize);
            if p[3] > 0 {
                let c = f(x, y, [p[0], p[1], p[2]]);
                p[..3].copy_from_slice(&c);
            }
        }
    }
}

/// The cloth round the ring, each side in its fighter's own card pattern: folds, a lit seam on top, a hem that reaches the
/// floor. Gives the pixels it has.
fn apron(kit: &Kit, o: &mut Img<u8>) -> Vec<bool> {
    const N: i32 = 300;
    const TALL: i32 = 48;
    let look = kit.look;
    let at = |sx: f64, sz: f64, y: f64| kit.cam.wp(&[to_world(sx, sz, y)])[0];
    let mut all = sprite(W, H);
    for (k, (p, q)) in [((-AP, AP), (AP, AP)), ((AP, AP), (AP, -AP))].into_iter().enumerate() {
        let of = |x: i32, y: i32| pattern(&kit.pat[k], 20 + x, 150 + 2 * y);
        let mean = mean_luma(N, TALL, of);
        let own = f3(kit.col[k]);
        let mut a = sprite(N as usize, TALL as usize);
        let fold: Vec<f64> = (0..N)
            .map(|x| {
                let x = f64::from(x);
                0.5 * dmath::sin(x / 7.3 + 1.3 * dmath::sin(x / 19.0))
                    + 0.5
                    + 0.5 * dmath::sin(x / 3.1 + 2.0 * dmath::sin(x / 31.0))
            })
            .collect();
        paint(&mut a, Area::new(0, 0, N, TALL), |x, y| {
            let v = f64::from(y) / f64::from(TALL);
            let mut sh = 1.02 - 0.50 * v + (fold[x as usize] - 0.5) * (0.05 + 0.16 * v);
            if y < 3 {
                sh = 1.35;
            } else if y < 6 {
                sh *= 0.62;
            }
            let c = of(x, y);
            let l = luma(c) / mean;
            Some(u3(std::array::from_fn(|i| {
                sh * match look.apron {
                    None => lerp(c[i], own[i] * 0.74 * l, 0.45),
                    Some(h) => f64::from(h[i]) * l.clamp(0.6, 1.35) * 0.92,
                }
            })))
        });
        hem(look, &mut a, &fold, TALL - 11);
        let y1 = FLOOR_Y + 0.02;
        let quad = [at(p.0, p.1, 0.0), at(q.0, q.1, 0.0), at(q.0, q.1, y1), at(p.0, p.1, y1)];
        warp_quad(&mut all, &a, quad);
    }
    paint_over(&mut all, Area::FRAME, |x, y, c| dither(f3(c), 6.0, x, y));
    let mine = all.data.as_chunks::<4>().0.iter().map(|p| p[3] > 0).collect();
    super::super::entrance::px::paste(o, &all, 0, 0);
    let s = at(AP, AP, 0.0);
    let (x, y) = (s.0 as i32, s.1 as i32);
    rect(o, (x, y, x, y + 16), INK);
    rect(o, (x - 1, y, x - 1, y + 15), mul(kit.col[0], 0.95));
    rect(o, (x + 1, y, x + 1, y + 15), mul(kit.col[1], 0.5));
    mine
}

/// A pixel of a card pattern, which repeats.
pub(super) fn pattern(p: &Rgb8, x: i32, y: i32) -> [f64; 3] {
    let c = p.px(x.rem_euclid(p.w as i32) as usize, y.rem_euclid(p.h as i32) as usize);
    [c[0], c[1], c[2]].map(f64::from)
}

/// How bright a piece of a pattern is in the middle, at least 1.
pub(super) fn mean_luma(w: i32, h: i32, of: impl Fn(i32, i32) -> [f64; 3]) -> f64 {
    let sum: f64 = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| luma(of(x, y)))
        .sum();
    (sum / f64::from(w * h)).max(1.0)
}

/// Gives the cloth `a` the mood's lower edge from its row `h0` on. `fold`: how the folds fall, 0 to 1 a column.
pub(super) fn hem(look: &Look, a: &mut Img<u8>, fold: &[f64], h0: i32) {
    let (w, h) = (a.w as i32, a.h as i32);
    let t = &look.trim;
    let f = |x: i32| 0.86 + 0.18 * fold[x as usize];
    let clear = |a: &mut Img<u8>, x: i32, y: i32| a.px_mut(x as usize, y as usize)[3] = 0;
    let wave = |u: f64| dmath::sin(u).abs();
    for x in 0..w {
        let fx = f64::from(x);
        match look.hem {
            Hem::Tassel | Hem::Fringe => {
                let fringe = look.hem == Hem::Fringe;
                let h0 = if fringe { (h0 - 4).max(4) } else { h0 };
                if fringe {
                    // a cord in swags over it
                    let s = f64::from(h0 - 5) + 4.0 * dmath::sin(dmath::PI * f64::from(x % 22) / 22.0);
                    for y in (0..h).filter(|&y| (f64::from(y) - s).abs() < 1.0) {
                        put(a, x, y, t[2]);
                    }
                }
                put(a, x, h0, t[3]);
                put(a, x, h0 + 1, mul(t[2], f(x)));
                put(a, x, h0 + 2, mul(t[2], f(x)));
                put(a, x, h0 + 3, t[0]);
                let q = x % if fringe { 3 } else { 4 };
                let c = if q == 1 { t[2] } else { t[1] };
                let k = if q < 3 { 0.95 } else { 0.35 };
                let n = f64::from((h - h0 - 5).max(1));
                for y in h0 + 4..h {
                    put(a, x, y, mul(c, k * lerp(1.1, 0.7, f64::from(y - h0 - 4) / n)));
                }
                if !fringe && q == 3 {
                    clear(a, x, h - 1);
                    clear(a, x, h - 2);
                }
            }
            // tongues of fire that lick up the cloth
            Hem::Flame => {
                let g = 5.0 + 10.0 * ((fx / 13.0).rem_euclid(1.0) - 0.5).abs() + 3.0 * dmath::sin(fx / 4.1);
                for y in 0..h {
                    let v = f64::from(h - y);
                    let c = if v < g * 0.5 {
                        t[3]
                    } else if v < g {
                        mul(t[2], f(x))
                    } else if v < g + 3.0 {
                        t[1]
                    } else if v < g + 5.0 {
                        t[0]
                    } else {
                        continue;
                    };
                    put(a, x, y, c);
                }
            }
            // a white band with icicles
            Hem::Ice => {
                let long = if x % 3 == 2 {
                    0.0
                } else {
                    f64::from(h - h0 - 4) * (0.30 + 0.70 * wave(fx * 1.31) * wave(fx * 0.37 + 1.0))
                };
                for y in h0 - 1..h {
                    let v = f64::from(y - h0 - 3);
                    let c = match y - h0 {
                        -1 => t[3],
                        0..3 => mul(t[2], f(x)),
                        3 => t[0],
                        _ if v <= long => {
                            if x % 3 == 0 {
                                t[3]
                            } else {
                                mul(t[2], 0.86)
                            }
                        }
                        _ => {
                            let p = a.px(x as usize, y as usize);
                            mul([p[0], p[1], p[2]], 0.55)
                        }
                    };
                    put(a, x, y, c);
                }
            }
            // a white band with a red line, round lobes under it
            Hem::Valance => {
                let u = (f64::from(x % 14) - 6.5) / 7.0;
                let long = f64::from(h - h0 - 1) * (1.0 - u * u).max(0.0).sqrt();
                for y in h0 - 4..h {
                    let v = f64::from(y - h0);
                    match y - h0 {
                        -4 => put(a, x, y, t[3]),
                        -2 => put(a, x, y, t[0]),
                        -3..=0 => put(a, x, y, mul(t[2], f(x))),
                        1 => put(a, x, y, mul(t[0], 0.6)),
                        _ if v > long => clear(a, x, y),
                        _ if v > long - 1.6 => put(a, x, y, t[2]),
                        _ => {}
                    }
                }
            }
            // silver half moons with a pearl between them
            Hem::Scallop => {
                let u = (f64::from(x % 12) - 5.5) / 6.0;
                let long = 2.0 + f64::from(h - h0 - 3) * (1.0 - u * u).max(0.0).sqrt();
                put(a, x, h0 - 2, t[3]);
                put(a, x, h0 - 1, mul(t[2], f(x)));
                for y in h0..h {
                    let v = f64::from(y - h0);
                    if y - h0 < 3 && x % 12 == 11 {
                        put(a, x, y, t[3]);
                    } else if v > long {
                        clear(a, x, y);
                    } else if v > long - 1.7 {
                        put(a, x, y, t[3]);
                    } else {
                        put(a, x, y, mul(t[1], 0.70 + 0.3 * fold[x as usize]));
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- the canvas

/// Whether `(x, y)` lies in a star of five points of size `r`, one point up.
fn star5(x: f64, y: f64, r: f64) -> bool {
    let fifth = 2.0 * dmath::PI / 5.0;
    let t = dmath::atan2(x, -y);
    let t = ((t + fifth / 2.0).rem_euclid(fifth) - fifth / 2.0).abs();
    let d = hyp(x, y);
    let (px, py) = (d * dmath::cos(t), d * dmath::sin(t));
    let q = 0.40 * r;
    let (bx, by) = (q * dmath::cos(fifth / 2.0), q * dmath::sin(fifth / 2.0));
    (bx - r) * py - by * (px - r) > 0.0
}

/// How strongly the print's colour lies on the canvas at a place, one mark over the other: `(sx, sz)` in the ring's own
/// directions, `(x, z)` to the right and towards us. A mark below 0 takes the print away again.
fn marks(kind: Print, (sx, sz): (f64, f64), (x, z): (f64, f64), mut ink: impl FnMut(f64)) {
    let r = hyp(sx, sz);
    let near = |a: f64, w: f64| (r - a).abs() < w;
    let mut on = |yes: bool, k: f64| {
        if yes {
            ink(k);
        }
    };
    on(near(1.55, 0.06), 0.46);
    on(near(1.32, 0.026), 0.40);
    let petal = 0.42 + 0.30 * dmath::cos(2.5 * (dmath::atan2(sz, sx) + 0.3)).abs();
    // 0 is up on the picture
    let up = dmath::atan2(x, -z);
    let turn = up / (2.0 * dmath::PI);
    let beads = |n: f64, w: f64| ((turn * n).rem_euclid(1.0) - 0.5).abs() < w;
    match kind {
        Print::Star | Print::Sun => {
            on(r < petal, 0.32);
            on((r - petal).abs() < 0.030, 0.34);
            on(r < 0.17, 0.34);
            on(near(0.23, 0.022), 0.22);
            if kind == Print::Sun {
                // rays like flames round the circles
                let n = turn * 20.0;
                let w = (n.rem_euclid(1.0) - 0.5).abs() * 2.0;
                let long = 0.42 * dmath::pow(w, 1.4) * (1.0 + 0.25 * n.floor().rem_euclid(2.0));
                on(r > 1.66 && r < 1.70 + long, 0.34);
                on(near(1.0, 0.02), 0.24);
            }
        }
        // the flower froze: six arms with twigs
        Print::Snow => {
            let sixth = dmath::PI / 3.0;
            let u = (up + sixth / 2.0).rem_euclid(sixth) - sixth / 2.0;
            let (a, b) = (r * dmath::sin(u).abs(), r * dmath::cos(u));
            on(a < 0.042 && b < 1.16, 0.50);
            for (at, long) in [(0.42, 0.30), (0.70, 0.24), (0.94, 0.13)] {
                on((b - at - a * 0.75).abs() < 0.040 && a < long, 0.46);
            }
            on(r < petal && r < 0.30, 0.30);
            on(near(0.30, 0.026), 0.30);
            on(beads(24.0, 0.16) && near(1.435, 0.035), 0.36);
        }
        // the flower in a wreath of golden leaves
        Print::Laurel => {
            on(r < petal, 0.34);
            on((r - petal).abs() < 0.030, 0.5);
            on(r < 0.16, 0.55);
            let f = ((turn * 26.0).rem_euclid(1.0) - 0.5) * up.signum();
            for (at, lean) in [(1.06, 0.9), (0.93, -0.9)] {
                let (a, b) = ((r - at - f * lean * 0.10) / 0.062, f / 0.47);
                on(a * a + b * b < 1.0 && up.abs() > 0.16 && up.abs() < 3.0, 0.58);
            }
            on(near(1.0, 0.014), 0.40);
            on(beads(40.0, 0.17) && near(1.435, 0.032), 0.50);
        }
        // an old club's badge: a big star, and a small one in every corner
        Print::Badge => {
            on(star5(x, z, 0.92), 0.52);
            on(star5(x, z, 0.60), -0.55);
            on(star5(x, z, 0.34), 0.55);
            on(beads(5.0, 0.06) && near(1.435, 0.05), 0.5);
            let far = 2.15 * std::f64::consts::SQRT_2;
            for (u, v) in [(0.0, -far), (0.0, far), (-far, 0.0), (far, 0.0)] {
                on(star5(x - u, z - v, 0.30), 0.45);
            }
        }
        // one silver band that weaves through itself, four leaves
        Print::Clover => {
            for i in 0..4 {
                let c = dmath::PI / 4.0 + f64::from(i) * dmath::PI / 2.0;
                let d = (hyp(x - 0.46 * dmath::sin(c), z + 0.46 * dmath::cos(c)) - 0.46).abs();
                on(d < 0.052, 0.44);
                on(d < 0.014, -0.5);
            }
            on(r < 0.11, 0.5);
            on(beads(32.0, 0.25) && near(1.435, 0.028), 0.42);
            on(near(1.08, 0.018), 0.34);
        }
    }
}

/// The canvas, as the camera at rest sees it: one colour a pixel, below 0 outside of it.
pub(super) fn canvas(kit: &Kit) -> Vec<[f32; 3]> {
    let look = kit.look;
    let g = Plane::new(&kit.cam, 0.0);
    // cloth is never quite even
    let uneven = super::super::entrance::px::Smoke::new(3, [(6, 2, 1.0), (3, 1, 0.5), (2, 1, 0.2)]);
    // the scuffs of a hundred fights: where, how long, which way, darker or lighter
    let scuffs: Vec<[f64; 5]> = (0..26)
        .map(|i| {
            let r = |q: i64| rnd([77, i, q]);
            let a = r(3) * 3.14;
            [
                r(0) * 5.2 - 2.6,
                r(1) * 5.2 - 2.6,
                0.10 + 0.32 * r(2),
                a,
                if r(4) < 0.7 { 0.90 } else { 1.07 },
            ]
        })
        .collect();
    let (base, mark, rim, edge) = (f3(look.canvas), f3(look.mark), f3(look.rim), f3(look.edge));
    let mix = |a: [f64; 3], b: [f64; 3], k: f64| -> [f64; 3] { std::array::from_fn(|i| lerp(a[i], b[i], k)) };
    let mut out = Vec::with_capacity(W * H);
    for y in 0..H as i32 {
        for x in 0..WI {
            let n = y as usize * W + x as usize;
            let (sx, sz) = g.ring(n);
            let m = sx.abs().max(sz.abs());
            if m > AP + 0.12 {
                out.push([-1.0; 3]);
                continue;
            }
            let r = hyp(sx, sz);
            let c = if m > AP - 0.10 {
                edge
            } else if m > A {
                let run = if sx.abs() > sz.abs() { sz } else { sx };
                let mut c = rim;
                if m < A + 0.06 {
                    c = c.map(|v| v * 0.62);
                } else if (m - A - 0.17).abs() < 0.02 {
                    c = mix(c, edge, 0.30);
                } else if (m - (AP - 0.20)).abs() < 0.018 && (run * 7.0).rem_euclid(1.0) < 0.55 {
                    // stitches
                    c = mix(rim, edge, 0.5);
                } else if m > AP - 0.125 {
                    c = c.map(|v| v * 0.55);
                }
                c
            } else {
                // the pool of light
                let pool = (1.10 - (r / 3.9) * (r / 3.9) * 0.36).clamp(0.70, 1.12);
                let mut k = steps(pool, 26.0, x, y);
                k *= 1.0 + ((uneven.at(x, y) - 0.4) * 5.0).round().clamp(-2.0, 2.0) * 0.011;
                for q in [-1.02, 1.02] {
                    // two seams
                    if (sx - q).abs() < 0.022 {
                        k *= 0.90;
                    } else if (sx - q - 0.045).abs() < 0.022 {
                        k *= 1.05;
                    }
                }
                let mut c = base.map(|v| v * k);
                let at = (g.x[n], g.z[n]);
                marks(look.print, (sx, sz), at, |k| {
                    c = if k < 0.0 { mix(c, base, -k) } else { mix(c, mark, k) };
                });
                for &[u, v, long, a, k] in &scuffs {
                    let (du, dv) = (sx - u, sz - v);
                    if du.abs() + dv.abs() > 1.5 * long {
                        continue;
                    }
                    let (co, si) = (dmath::cos(a), dmath::sin(a));
                    let (al, ac) = (du * co + dv * si, dv * co - du * si);
                    if al.abs() < long && (ac - 0.25 * al * al / long).abs() < 0.022 && bayer(x, y) > 0.35 {
                        c = c.map(|v| v * k);
                    }
                }
                // each fighter's colour lies on its corner
                for (k, s) in [(0, -4.3), (1, 4.3)] {
                    let d = hyp(g.x[n] - s, g.z[n]);
                    let q = steps(dmath::pow(clamp01(1.0 - d / 3.4), 1.4) * 0.62, 10.0, x, y);
                    let own = f3(kit.col[k]);
                    let lit: [f64; 3] = std::array::from_fn(|i| c[i] * 0.72 + own[i] * 0.32 * look.warm);
                    c = mix(c, lit, q);
                }
                c
            };
            out.push(dither(c, 4.0, x, y).map(f32::from));
        }
    }
    out
}

/// The canvas at `(sx, sz)` for a camera that has moved: its plain colours.
pub(super) fn plain(look: &Look, sx: f64, sz: f64) -> V3 {
    let m = sx.abs().max(sz.abs());
    if m > AP - 0.10 {
        return f3(look.edge);
    }
    if m > A {
        return f3(look.rim);
    }
    let (mut c, mark) = (f3(look.canvas), f3(look.mark));
    const Q: f64 = std::f64::consts::FRAC_1_SQRT_2;
    marks(look.print, (sx, sz), ((sx - sz) * Q, (sx + sz) * Q), |k| {
        if k > 0.0 {
            c = std::array::from_fn(|i| lerp(c[i], mark[i], k));
        }
    });
    c
}

// ---------------------------------------------------------------- the posts

/// The four posts, in the order of [`CORNERS`]: a steel pole with a cap, a thick laced cushion before it, left and right in
/// the fighter's colour.
pub(super) fn posts(kit: &Kit) -> [Layer; 4] {
    let (look, m) = (kit.look, &kit.look.metal);
    std::array::from_fn(|corner| {
        let [sx, sz] = CORNERS[corner];
        let own = match corner {
            RED => Some(0),
            BLUE => Some(1),
            _ => None,
        };
        let s = kit.cam.wp(&[to_world(sx, sz, 0.0), to_world(sx, sz, POST_H)]);
        let (foot, top) = (s[0], s[1]);
        let h = (foot.1 - top.1).round() as i32;
        let lean = (top.0 - foot.0) / f64::from(h.max(1));
        let wide = if corner == FRONT { 17 } else { 15 };
        let first = top.1.round() as i32;
        let cushion = own.map_or(look.pad, |k| mul(kit.col[k], 0.92));
        let (light, dark) = (mixc(cushion, [255, 252, 240], 0.62), mul(cushion, 0.52));
        let mut a = sprite(W, H);
        let mut row = |y: i32, cols: &[Px]| {
            let mid = foot.0 + lean * f64::from(h - y);
            let x0 = (mid - cols.len() as f64 / 2.0).round() as i32;
            for (i, c) in cols.iter().enumerate() {
                put(&mut a, x0 + i as i32, first + y, *c);
            }
        };
        let t = &look.trim;
        let metal = |y: i32, n: usize| -> Vec<Px> {
            (0..n)
                .map(|i| match y {
                    -1 => t[1],
                    y if y == -2 || y >= h => {
                        if i == 0 {
                            t[3]
                        } else if i + 2 >= n {
                            t[1]
                        } else {
                            t[2]
                        }
                    }
                    y if y < 0 => {
                        if i == 0 {
                            m[3]
                        } else if i <= n / 2 {
                            m[4]
                        } else if i + 1 < n {
                            m[3]
                        } else {
                            m[2]
                        }
                    }
                    _ => [m[2], m[4], m[3], m[3], m[2], m[2], m[1]][i.min(6)],
                })
                .collect()
        };
        for (y, n) in [
            (-8, 3),
            (-7, 5),
            (-6, 7),
            (-5, 7),
            (-4, 7),
            (-3, 5),
            (-2, 9),
            (-1, 9),
            (0, 7),
            (1, 7),
            (2, 7),
            (h - 1, 7),
            (h, 9),
            (h + 1, 11),
        ] {
            row(y, &metal(y, n));
        }
        // the cushion: round at both ends, lit from above, a pale panel with laces down its middle
        let (y0, y1) = (3, h - 2);
        for y in y0..=y1 {
            let e = (y - y0).min(y1 - y);
            let n = wide
                - match e {
                    0 => 4,
                    1 => 2,
                    _ => 0,
                };
            let down = f64::from(y - y0) / f64::from(y1 - y0);
            let mut cols: Vec<Px> = (0..n)
                .map(|i| {
                    let u = (f64::from(i) + 0.5) / f64::from(n);
                    let v = through(
                        u,
                        &[
                            (0.0, 0.80),
                            (0.12, 1.12),
                            (0.3, 1.06),
                            (0.62, 0.92),
                            (0.86, 0.66),
                            (1.0, 0.46),
                        ],
                    );
                    mul(cushion, v * (1.12 - 0.34 * down))
                })
                .collect();
            if y == y0 {
                cols.fill(light);
            } else if y == y0 + 1 {
                for c in &mut cols {
                    *c = mixc(*c, light, 0.6);
                }
            }
            if e > 1 {
                let c0 = (n / 2 - 2) as usize;
                for i in 0..5 {
                    cols[c0 + i] = if own.is_some() {
                        mul(look.edge, [1.02, 1.0, 0.96, 0.86, 0.74][i] * (1.05 - 0.3 * down))
                    } else {
                        mul(cushion, [0.62, 0.72, 0.78, 0.66, 0.5][i])
                    };
                }
                match (y - y0) % 4 {
                    0 => (cols[c0 + 1], cols[c0 + 3]) = (dark, dark),
                    1 => cols[c0 + 2] = dark,
                    _ => {}
                }
            }
            row(y, &cols);
        }
        let l = Layer::new(&a);
        debug_assert!(corner != BACK || l.art.w > 0);
        Layer {
            x: l.x - 1,
            y: l.y - 1,
            art: super::super::entrance::px::outline(&l.art, INK),
        }
    })
}

/// Straight lines through points with growing `x`; flat beyond the ends.
pub(super) fn through(x: f64, pts: &[(f64, f64)]) -> f64 {
    let i = pts.partition_point(|p| p.0 <= x);
    if i == 0 {
        return pts[0].1;
    }
    let Some(b) = pts.get(i) else {
        return pts[i - 1].1;
    };
    let a = pts[i - 1];
    lerp(a.1, b.1, (x - a.0) / (b.0 - a.0))
}
