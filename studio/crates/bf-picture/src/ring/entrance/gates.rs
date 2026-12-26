//! The six entrances: what a fighter comes out of, small in the hall and as large as half the picture on the card.
//!
//! Every one is drawn as the left one and mirrored for the right. In the hall a place is `(x, v)`: `v` is the row as if
//! the entrance stood straight, for the round hall lets its inner end stand a little higher ([`rise`]). On the card it is
//! counted from the middle of the mouth.

use bf_core::dmath;

use super::cloth::{Cloth, Piece};
use super::mood::{Gate, HOT, ICE, Look, STAGE, VELVET};
use super::px::{Area, HI, Px, Ramp, Smoke, WI, bulb, clamp01, dot, f3, glow, hold, line, mixc, mul, poly, put, rnd};
use super::px::{lerp, sprite, steps, tone};
use crate::img::Img;

/// How much lower the entrance stands at column `x`: its inner end is a little higher, as the hall is round.
pub(super) fn rise(x: f64) -> f64 {
    -(x - 86.0) * 0.03
}

/// The middle and the floor of the mouth in the hall, and half its width.
pub(super) const GX: f64 = 80.0;
pub(super) const GY: f64 = 208.0;
pub(super) const MW: f64 = 31.0;
/// The same on the card, from the middle of the mouth: half its width, its top, its floor.
pub(super) const CARD_W: f64 = 86.0;
const CARD_H: f64 = 74.0;
const CARD_F: f64 = 58.0;

/// What a side's things are made of.
#[derive(Clone, Copy)]
pub(super) struct Side<'a> {
    pub look: &'static Look,
    pub cloth: &'a Cloth,
    pub ramp: &'a [Px; 7],
    /// The fighter's colour as light, and as it is.
    pub light: Px,
    pub tint: Px,
    pub smoke: &'a Smoke,
}

/// A pixel of the picture and where it is on the entrance.
#[derive(Clone, Copy)]
struct At {
    i: i32,
    j: i32,
    x: f64,
    v: f64,
}

impl At {
    fn tone(self, v: f64, ramp: &Ramp, d: f64) -> Px {
        tone(clamp01(v), ramp, d, self.i, self.j)
    }

    /// How far to the side of `x` the pixel's middle is.
    fn off(self, x: f64) -> f64 {
        (self.x + 0.5 - x).abs()
    }

    fn band(self, a: f64, b: f64) -> bool {
        self.v >= a && self.v < b
    }

    fn far(self, x: f64, v: f64, rx: f64, rv: f64) -> f64 {
        hyp((self.x - x) / rx, (self.v - v) / rv)
    }
}

fn hyp(a: f64, b: f64) -> f64 {
    (a * a + b * b).sqrt()
}

/// The picture an entrance is painted on, and where its middle is (the card), or none in the hall.
struct Easel<'a> {
    img: &'a mut Img<u8>,
    mid: Option<(f64, f64)>,
}

impl Easel<'_> {
    fn at(&self, i: i32, j: i32) -> At {
        let (x, y) = (f64::from(i), f64::from(j));
        let (x, v) = match self.mid {
            None => (x, y - rise(x)),
            Some((cx, cy)) => (x - cx, y - cy),
        };
        At { i, j, x, v }
    }

    /// Paints wherever `f` has a colour, between the columns `x0..x1` and the rows `v0..v1` of the entrance.
    fn dab(&mut self, (x0, x1): (f64, f64), (v0, v1): (f64, f64), mut f: impl FnMut(At) -> Option<Px>) {
        let (mx, my, lean) = match self.mid {
            None => (0.0, 0.0, 6.0),
            Some((cx, cy)) => (cx, cy, 0.0),
        };
        let area = Area::new(
            (x0 + mx).floor() as i32 - 1,
            (v0 + my - lean).floor() as i32 - 1,
            (x1 + mx).ceil() as i32 + 1,
            (v1 + my + lean).ceil() as i32 + 1,
        );
        for j in area.y0.max(0)..area.y1.min(HI) {
            for i in area.x0.max(0)..area.x1.min(WI) {
                if let Some(c) = f(self.at(i, j)) {
                    put(self.img, i, j, c);
                }
            }
        }
    }

    /// Changes what is painted already.
    fn change(&mut self, (x0, x1): (f64, f64), (v0, v1): (f64, f64), mut f: impl FnMut(At, Px) -> Px) {
        for j in 0..HI {
            for i in 0..WI {
                let p = self.at(i, j);
                if p.x < x0 || p.x >= x1 || p.v < v0 || p.v >= v1 {
                    continue;
                }
                let q = self.img.px_mut(i as usize, j as usize);
                if q[3] > 0 {
                    let c = f(p, [q[0], q[1], q[2]]);
                    q[..3].copy_from_slice(&c);
                }
            }
        }
    }
}

// ---------------------------------------------------------------- in the hall

/// The opening, the wall it is in and what stands beside it; and what stands over it, the sign. `row`: how low the wall
/// can be seen at each column, before the first people in front of it.
pub(super) fn gate(s: &Side<'_>, row: &[f64]) -> (Img<u8>, Img<u8>) {
    let (hall, rt) = (&s.look.hall, s.ramp);
    let mut a = sprite(WI as usize, HI as usize);
    let mut b = a.clone();
    let mut e = Easel { img: &mut a, mid: None };
    e.dab((14.0, 160.0), (150.0, 210.0), |p| {
        let on = p.x >= 14.0 && p.x < 160.0 && p.v >= 150.0 && f64::from(p.j) < row[p.i as usize];
        let seam = (p.i - 14).rem_euclid(13);
        let v = 0.30 - (p.v - 150.0) * 0.003 + [-0.16, 0.08].get(seam as usize).copied().unwrap_or(0.0)
            - if p.v < 162.0 { 0.10 } else { 0.0 };
        on.then(|| p.tone(v, hall, 0.7))
    });
    for x in [26.0, 137.0, 150.0] {
        e.dab((x - 2.0, x + 2.0), (163.0, 198.0), |p| {
            let on = (p.x - x).abs() < 1.5 && p.band(163.01, 198.0) && f64::from(p.j) < row[p.i as usize];
            on.then(|| p.tone(0.95 - (p.v - 178.0).abs() / 40.0, rt, 0.6))
        });
    }
    match s.look.gate {
        Gate::Light => light_gate(s, &mut e),
        Gate::Forge => forge_gate(s, &mut e),
        Gate::Ice => ice_gate(s, &mut e),
        Gate::Deco => deco_gate(s, &mut e),
        Gate::Curtain => curtain_gate(s, &mut e),
        Gate::Gala => gala_gate(s, &mut e),
    }
    let mut e = Easel { img: &mut b, mid: None };
    match s.look.gate {
        Gate::Light => light_sign(s, &mut e),
        Gate::Forge => forge_sign(s, &mut e),
        Gate::Ice => ice_sign(s, &mut e),
        Gate::Deco => deco_sign(s, &mut e),
        Gate::Curtain => curtain_sign(s, &mut e),
        Gate::Gala => gala_sign(s, &mut e),
    }
    (a, b)
}

/// The two pillars' middles.
const PILLARS: [f64; 2] = [GX - MW - 9.0, GX + MW + 9.0];

/// A mouth that goes back into the hall in nested frames: some of them are lit (`frames`: which, how bright), the others
/// are `wall` bright; `end` is what is at its end.
fn tunnel(
    s: &Side<'_>,
    e: &mut Easel<'_>,
    frames: &[(usize, f64)],
    wall: impl Fn(f64) -> f64,
    end: impl Fn(At, f64) -> Px,
) {
    const N: usize = 26;
    const DEPTH: f64 = 0.62;
    let (hall, rt) = (&s.look.hall, s.ramp);
    for i in 0..N {
        let u = i as f64 / N as f64;
        let (w, x0) = (MW * (1.0 - DEPTH * u), GX + 9.0 * u);
        let (t, b) = (160.0 + 15.0 * u, GY - 20.0 * u);
        let lit = frames.iter().find(|f| f.0 == i).map(|f| f.1);
        e.dab((x0 - w, x0 + w), (t, b), |p| {
            if p.off(x0) >= w || !p.band(t, b) {
                return None;
            }
            Some(match lit {
                Some(k) => p.tone(k, rt, 0.5),
                None if p.v >= b - 2.0 => {
                    let strip = if (p.x - x0).abs() < w * 0.62 { 0.22 } else { 0.0 };
                    p.tone(0.30 + 0.30 * u + strip, rt, 0.7)
                }
                None => p.tone(wall(u).min(0.99), hall, 0.8),
            })
        });
    }
    let (w, x0) = (MW * (1.0 - DEPTH), GX + 9.0);
    e.dab((x0 - w, x0 + w), (175.0, GY - 20.0), |p| {
        (p.off(x0) < w && p.band(175.0, GY - 20.0)).then(|| end(p, x0))
    });
}

/// The sign's block: its roof seen from above, its dark face, its edge.
fn block(s: &Side<'_>, e: &mut Easel<'_>) {
    let hall = &s.look.hall;
    e.dab((6.0, 166.0), (87.0, 160.0), |p| {
        if p.v < 96.0 {
            let up = (96.0 - p.v) * 0.5;
            let on = p.v >= 87.0 && p.x >= 6.0 + up && p.x < 166.0 - up;
            let joint = if p.i % 20 == 0 { 0.10 } else { 0.0 };
            return on.then(|| p.tone(0.52 + (p.v - 96.0) * 0.022 + joint, hall, 0.6));
        }
        let d = depth(p)?;
        let f = if p.v > 157.0 && d < 3.0 {
            0.30
        } else if d < 1.0 {
            0.86
        } else if d < 3.0 {
            0.50
        } else if d < 4.0 {
            0.04
        } else {
            0.13 - (p.v - 96.0) * 0.0009
        };
        Some(p.tone(f, hall, 0.7))
    });
}

/// How far inside the sign's face a place is.
fn depth(p: At) -> Option<f64> {
    let on = p.x >= 6.0 && p.x < 166.0 && p.band(96.0, 160.0);
    on.then(|| (p.x - 6.0).min(165.0 - p.x).min(p.v - 96.0).min(160.0 - p.v - 0.01))
}

const SIGN: ((f64, f64), (f64, f64)) = ((6.0, 166.0), (96.0, 160.0));

/// The strip of light along the sign's foot.
fn foot_light(e: &mut Easel<'_>, a: Px, b: Option<Px>) {
    e.dab((10.0, 162.0), (157.0, 163.0), |p| {
        if p.x <= 10.0 || p.x >= 162.0 {
            return None;
        }
        if (p.v - 159.5).abs() < 1.6 {
            return Some(a);
        }
        b.filter(|_| (p.v - 161.4).abs() < 0.6)
    });
}

/// The cloth of a pillar: a strip 14 wide, its row counted down the picture.
fn strip<'a>(s: &Side<'a>) -> Piece<'a> {
    s.cloth.cut(14, HI, 1.2)
}

// ---- tunnels made of light

fn light_gate(s: &Side<'_>, e: &mut Easel<'_>) {
    let (hall, rt) = (&s.look.hall, s.ramp);
    let lit = [
        (0, 0.46),
        (1, 0.70),
        (2, 0.52),
        (8, 0.72),
        (9, 0.50),
        (15, 0.80),
        (16, 0.58),
        (21, 0.88),
        (22, 0.66),
    ];
    tunnel(
        s,
        e,
        &lit,
        |u| 0.14 + 0.16 * u,
        |p, x0| p.tone(1.0 - p.far(x0, 182.0, 13.0, 15.0) * 0.42, rt, 0.8),
    );
    for x in PILLARS {
        let heart = s.cloth.heart;
        let piece = s.cloth.cut(14, 50, 1.2).round(heart.0 + (x - GX) * 1.2, heart.1);
        e.dab((x - 12.0, x + 12.0), (155.0, GY + 7.0), |p| {
            let d = p.off(x);
            if d < 12.0 && p.band(GY + 1.0, GY + 7.0) {
                return Some(p.tone(0.62 - (p.v - GY) * 0.07, hall, 0.4));
            }
            if d < 9.0 && p.band(GY, GY + 1.0) {
                return Some(rt[5]);
            }
            if d < 7.0 && p.band(158.0, GY) {
                let r = ((p.v - 158.0) as i32).clamp(0, 49);
                let u = f64::from(r) / 49.0;
                let q = piece.at(((p.x - (x - 7.0)) as i32).clamp(0, 13), r);
                return Some(p.tone(0.26 + 0.40 * q + 0.22 * u * u, rt, 0.6));
            }
            (d < 10.0 && p.band(155.0, GY + 5.0)).then(|| p.tone(0.34 - (p.x - x) * 0.02, hall, 0.6))
        });
    }
}

fn light_sign(s: &Side<'_>, e: &mut Easel<'_>) {
    let rt = s.ramp;
    block(s, e);
    let piece = s.cloth.cut(160, 64, 1.2);
    e.dab(SIGN.0, SIGN.1, |p| {
        let d = depth(p)?;
        if (3.0..4.2).contains(&d) {
            return Some(rt[4]);
        }
        let q = piece.at(p.i - 6, ((p.v - 96.0) as i32).clamp(0, 63));
        (d >= 4.0 && q > 0.62).then(|| p.tone(0.11, rt, 0.7))
    });
    foot_light(e, rt[6], Some(rt[4]));
    for x in (14..162).step_by(12) {
        let x = f64::from(x);
        e.dab((x - 2.0, x + 2.0), (92.0, 97.0), |p| {
            let d = (p.x - x).abs();
            if d < 1.0 && (p.v - 96.0).abs() < 1.0 {
                return Some(rt[4]);
            }
            (d < 1.6 && (p.v - 94.0).abs() < 1.6).then_some(rt[6])
        });
    }
}

// ---- an iron gate with a furnace behind it

fn rivet(img: &mut Img<u8>, x: f64, y: f64, metal: &Ramp) {
    let (x, y) = (x as i32, y as i32);
    for j in -1..=1 {
        for i in -1..=1 {
            put(img, x + i, y + j, if i < 1 && j < 1 { metal[4] } else { metal[1] });
        }
    }
}

/// The raised gate's teeth: dark, middle and light.
fn teeth(e: &mut Easel<'_>, metal: &Ramp, x: f64, (top, thin, end): (f64, f64, f64), wide: [f64; 3], taper: f64) {
    e.dab((x - wide[0], x + wide[0]), (top, end), |p| {
        if !p.band(top, end) {
            return None;
        }
        let less = (p.v - thin).clamp(0.0, 20.0_f64.min(end - thin)) * taper;
        let d = (p.x - x).abs();
        [4, 2, 0]
            .into_iter()
            .zip([wide[2], wide[1], wide[0]])
            .find(|t| d < t.1 - less)
            .map(|t| metal[t.0])
    });
}

fn forge_gate(s: &Side<'_>, e: &mut Easel<'_>) {
    let (m, rt) = (s.look.metal, s.ramp);
    let lit = [(0, 0.40), (1, 0.60), (13, 0.62), (14, 0.45)];
    tunnel(
        s,
        e,
        &lit,
        |u| 0.12 + 0.3 * u,
        |p, x0| p.tone(1.12 - p.far(x0, 188.0, 15.0, 20.0) * 0.55, &HOT, 0.8),
    );
    e.change((GX - MW, GX + MW), (160.0, GY), |p, c| {
        let g = steps(clamp01(1.1 - (p.v - 196.0).abs() / 34.0) * 0.5, 6.0, p.i, p.j);
        hold([
            f64::from(c[0]) + g * 255.0,
            f64::from(c[1]) + g * 110.0,
            f64::from(c[2]) + g * 30.0,
        ])
    });
    for i in 0..7 {
        let x = GX - MW + 4.0 + 9.0 * f64::from(i);
        teeth(e, m, x, (158.0, 170.0, 178.0), [2.6, 1.6, 0.6], 0.30);
    }
    e.dab((GX - MW, GX + MW), (165.0, 168.0), |p| {
        (p.off(GX) < MW && p.band(165.0, 168.0)).then(|| p.tone(0.7 - (p.v - 165.0) * 0.2, m, 0.4))
    });
    let piece = strip(s);
    for x in PILLARS {
        e.dab((x - 11.0, x + 11.0), (155.0, GY + 6.0), |p| {
            let d = p.off(x);
            if d < 6.0 && p.band(162.0, 203.0) {
                let q = piece.at(((p.x - x + 7.0) as i32).clamp(0, 13), p.j);
                return Some(p.tone(0.22 + 0.42 * q, rt, 0.6));
            }
            if (6.0..7.0).contains(&d) && p.band(161.0, 204.0) {
                return Some(HOT[4]);
            }
            if d >= 11.0 || !p.band(155.0, GY + 6.0) {
                return None;
            }
            // hot cracks in the iron
            if d >= 7.0 && (s.smoke.at(p.i, p.j) - 0.5).abs() < 0.035 {
                return Some(HOT[3]);
            }
            let v = 0.46
                - (p.x - x) * 0.025
                - if (p.v - 155.0) % 18.0 < 1.0 { 0.15 } else { 0.0 }
                - if d > 9.0 { 0.1 } else { 0.0 };
            Some(p.tone(v, m, 0.6))
        });
        for j in 0..6 {
            for side in [-9.0, 9.0] {
                rivet(e.img, x + side, 159.0 + 9.0 * f64::from(j) + rise(x), m);
            }
        }
    }
}

fn forge_sign(s: &Side<'_>, e: &mut Easel<'_>) {
    let (m, rt) = (s.look.metal, s.ramp);
    block(s, e);
    e.dab((0.0, 172.0), (87.0, 160.0), |p| {
        if p.v < 96.0 {
            let up = (96.0 - p.v) * 0.5;
            let on = p.v >= 87.0 && p.x >= 6.0 + up && p.x < 166.0 - up;
            let joint = if p.i % 32 < 1 { 0.22 } else { 0.0 };
            return on.then(|| p.tone(0.40 + (p.v - 91.0) * 0.04 - joint, m, 0.6));
        }
        let d = depth(p)?;
        if (3.0..4.2).contains(&d) {
            return Some(rt[4]);
        }
        let joint = if p.i % 32 == 0 { 0.2 } else { 0.0 };
        (d < 4.0).then(|| p.tone(0.62 - 0.12 * d - joint, m, 0.6))
    });
    foot_light(e, HOT[5], Some(HOT[3]));
    for x in (12..164).step_by(16) {
        let x = f64::from(x);
        rivet(e.img, x, 91.0 + rise(x), m);
    }
    for x in (20..160).step_by(16) {
        let x = f64::from(x);
        let y = 88.0 + rise(x);
        poly(e.img, &[(x - 4.0, y), (x, y - 11.0), (x + 4.0, y)], m[1]);
        poly(e.img, &[(x - 2.0, y - 1.0), (x, y - 9.0), (x + 1.0, y - 1.0)], m[4]);
    }
}

// ---- crystals grown round a cold light

/// Ice with a breath of the fighter's colour.
fn ice_ramp(s: &Side<'_>) -> [Px; 7] {
    std::array::from_fn(|i| mixc(ICE[i], s.ramp[i], 0.38))
}

/// A crystal: `(x, y)` is the middle of its foot; `h` high, `w` half as wide, leaning by `lean`.
fn shard(img: &mut Img<u8>, (x, y): (f64, f64), (h, w, lean): (f64, f64, f64), rp: &[Px; 7], bright: usize) {
    let (tx, ty) = (x + lean * h, y - h);
    let rim = [
        (x - w - 1.0, y),
        (tx - w * 0.55 - 1.0, ty + w * 1.5),
        (tx, ty - 2.0),
        (tx + w * 0.6 + 1.0, ty + w * 1.1),
        (x + w + 1.0, y),
    ];
    poly(img, &rim, rp[0]);
    poly(
        img,
        &[(x - w, y), (tx - w * 0.55, ty + w * 1.5), (tx, ty), (x + w * 0.1, y)],
        rp[(4 + bright).min(6)],
    );
    poly(
        img,
        &[(x + w * 0.1, y), (tx, ty), (tx + w * 0.6, ty + w * 1.1), (x + w, y)],
        rp[2 + bright],
    );
    line(img, (x + w * 0.1, y), (tx, ty), rp[6]);
    line(img, (x - w * 0.5, y - h * 0.1), (tx - w * 0.3, ty + h * 0.35), rp[5]);
}

fn ice_gate(s: &Side<'_>, e: &mut Easel<'_>) {
    let rp = ice_ramp(s);
    let lit = [(0, 0.60), (1, 0.86), (9, 0.82), (10, 0.6), (18, 0.92)];
    tunnel(
        s,
        e,
        &lit,
        |u| 0.22 + 0.4 * u,
        |p, x0| p.tone(1.1 - p.far(x0, 182.0, 13.0, 15.0) * 0.4, &rp, 0.8),
    );
    const GROWN: [(f64, f64, f64, f64); 6] = [
        (26.0, 34.0, 7.0, 0.30),
        (19.0, 46.0, 7.0, 0.20),
        (11.0, 56.0, 8.0, 0.10),
        (3.0, 48.0, 7.0, 0.02),
        (15.0, 26.0, 6.0, 0.16),
        (6.0, 24.0, 6.0, 0.05),
    ];
    for (side, x0) in [(-1.0, GX - MW - 4.0), (1.0, GX + MW + 4.0)] {
        for (i, &(dx, h, w, lean)) in GROWN.iter().enumerate() {
            let x = x0 + side * dx;
            let y = GY + 6.0 + rise(x) - if i < 3 { 3.0 } else { 0.0 };
            shard(e.img, (x, y), (h, w, side * lean), &rp, i % 2);
        }
    }
}

fn ice_sign(s: &Side<'_>, e: &mut Easel<'_>) {
    let (rp, rt) = (ice_ramp(s), s.ramp);
    const ON_TOP: [(f64, f64, f64, f64); 9] = [
        (14.0, 26.0, 6.0, -0.35),
        (24.0, 34.0, 7.0, -0.18),
        (36.0, 20.0, 6.0, 0.05),
        (136.0, 20.0, 6.0, -0.05),
        (148.0, 34.0, 7.0, 0.18),
        (158.0, 26.0, 6.0, 0.35),
        (60.0, 13.0, 5.0, -0.1),
        (86.0, 16.0, 6.0, 0.0),
        (112.0, 13.0, 5.0, 0.1),
    ];
    for (i, &(x, h, w, lean)) in ON_TOP.iter().enumerate() {
        shard(e.img, (x, 95.0 + rise(x)), (h, w, lean), &rp, i % 2);
    }
    block(s, e);
    e.dab((6.0, 166.0), (88.0, 160.0), |p| {
        if p.v < 96.0 {
            let up = (96.0 - p.v) * 0.5;
            let on = p.v >= 88.0 && p.x >= (6.0 + up).max(8.0) && p.x < (166.0 - up).min(164.0);
            let glint = if (p.x * 0.8 - p.v).rem_euclid(23.0) < 5.0 {
                0.2
            } else {
                0.0
            };
            return on.then(|| p.tone(0.62 + glint - (p.v - 90.0) * 0.03, &rp, 0.6));
        }
        let d = depth(p)?;
        if (3.0..4.2).contains(&d) {
            return Some(rt[5]);
        }
        let glint = if (p.x * 0.7 + p.v).rem_euclid(17.0) < 4.0 {
            0.12
        } else {
            0.0
        };
        (d < 4.0).then(|| p.tone(0.78 - 0.1 * d + glint, &rp, 0.5))
    });
    foot_light(e, rp[6], None);
    icicles(e.img, 7, (3.0, 7.0), (160.0, 2.0), rp[5]);
}

/// Icicles along the sign's foot, every `gap` pixels.
fn icicles(img: &mut Img<u8>, gap: usize, (least, more): (f64, f64), (v, w): (f64, f64), c: Px) {
    for x in (12..161).step_by(gap) {
        let h = least + (rnd([9, x, 0]) * more).floor();
        let x = x as f64;
        let y = v + rise(x);
        poly(img, &[(x - w, y), (x + w, y), (x, y + h)], c);
    }
}

// ---- stepped golden arches in black stone

fn deco_gate(s: &Side<'_>, e: &mut Easel<'_>) {
    let (m, hall, rt) = (s.look.metal, &s.look.hall, s.ramp);
    tunnel(
        s,
        e,
        &[(1, 0.62), (8, 0.60), (15, 0.62)],
        |u| 0.10 + 0.2 * u,
        |p, x0| p.tone(1.05 - p.far(x0, 184.0, 13.0, 16.0) * 0.42, rt, 0.8),
    );
    for (j, (w, t)) in [(31.0, 160.0), (27.0, 164.0), (23.0, 169.0)].into_iter().enumerate() {
        let j = j as f64;
        e.dab((GX - w - 3.0, GX + w + 3.0), (t - 2.0, GY), |p| {
            let q = (p.off(GX) - w).max(t - p.v);
            let on = (0.0..2.2).contains(&q) && p.off(GX) < w + 2.2 && p.band(t - 2.0, GY - j * 3.0);
            on.then(|| p.tone(0.9 - 0.12 * j - 0.2 * q, m, 0.4))
        });
    }
    let piece = strip(s);
    for x in PILLARS {
        e.dab((x - 13.0, x + 13.0), (155.0, GY + 7.0), |p| {
            let d = p.off(x);
            for (v, w) in [
                (GY + 4.0, 13.0),
                (GY + 1.0, 12.0),
                (GY - 2.0, 10.0),
                (162.0, 10.0),
                (159.0, 11.0),
                (156.0, 12.0),
            ] {
                if d < w && p.band(v, v + 2.4) {
                    return Some(p.tone(0.85 - (p.v - v) * 0.22, m, 0.4));
                }
            }
            if d < 8.0 && ((p.v - 171.5).abs() < 1.0 || (p.v - 194.0).abs() < 1.0) {
                return Some(m[5]);
            }
            if d < 7.0 && p.band(172.0, 194.0) {
                let q = piece.at(((p.x - x + 7.0) as i32).clamp(0, 13), p.j);
                return Some(p.tone(0.26 + 0.44 * q, rt, 0.6));
            }
            if d >= 10.0 || !p.band(155.0, GY + 6.0) {
                return None;
            }
            if p.v > 166.0
                && p.v < 200.0
                && let Some(q) = [-7.0, -3.0, 1.0, 5.0].iter().rev().find(|&&q| p.off(x + q + 1.0) < 1.0)
            {
                return Some(m[if *q < 0.0 { 4 } else { 3 }]);
            }
            let vein = if (s.smoke.at(p.i, p.j) - 0.42).abs() < 0.02 {
                0.3
            } else {
                0.0
            };
            Some(p.tone(0.24 - (p.x - x) * 0.012 + vein, hall, 0.6))
        });
    }
}

fn deco_sign(s: &Side<'_>, e: &mut Easel<'_>) {
    let (m, rt) = (s.look.metal, s.ramp);
    let fan = |p: At| hyp(p.x - 86.0, (p.v - 95.0) * 1.15);
    e.dab((50.0, 122.0), (58.0, 95.0), |p| {
        let r = fan(p);
        if p.v >= 95.0 || r >= 36.0 {
            return None;
        }
        if (r - 14.0).abs() < 1.2 {
            return Some(m[5]);
        }
        if r < 14.0 {
            return Some(p.tone(0.9 - r * 0.03, rt, 0.5));
        }
        let ray = dmath::atan2(95.0 - p.v, p.x - 86.0) / dmath::PI * 13.0;
        let f = if ray.rem_euclid(1.0) < 0.5 { 0.62 } else { 0.22 };
        Some(p.tone(f + if r > 32.0 { 0.2 } else { 0.0 } - (r - 10.0) * 0.003, m, 0.6))
    });
    for (x0, x1, h) in [
        (16.0, 40.0, 7.0),
        (22.0, 34.0, 13.0),
        (132.0, 156.0, 7.0),
        (138.0, 150.0, 13.0),
    ] {
        e.dab((x0, x1), (90.0 - h, 95.0), |p| {
            let on = p.x >= x0 && p.x < x1 && p.band(90.0 - h, 95.0);
            let top = if p.v < 91.6 - h { 0.5 } else { 0.0 };
            let rib = if (p.x - x0) % 6.0 < 1.0 { 0.3 } else { 0.0 };
            on.then(|| p.tone(0.34 + top + rib, m, 0.4))
        });
    }
    block(s, e);
    e.dab((6.0, 166.0), (87.0, 160.0), |p| {
        if p.v < 96.0 {
            let up = (96.0 - p.v) * 0.5;
            if fan(p) < 36.0 && p.v < 95.0 {
                // the fan stands before the roof
                let r = fan(p);
                let ray = dmath::atan2(95.0 - p.v, p.x - 86.0) / dmath::PI * 13.0;
                let f = if ray.rem_euclid(1.0) < 0.5 { 0.62 } else { 0.22 };
                return Some(if (r - 14.0).abs() < 1.2 {
                    m[5]
                } else if r < 14.0 {
                    p.tone(0.9 - r * 0.03, rt, 0.5)
                } else {
                    p.tone(f + if r > 32.0 { 0.2 } else { 0.0 } - (r - 10.0) * 0.003, m, 0.6)
                });
            }
            let on = p.v >= 90.0 && p.x >= 6.0 + up && p.x < 166.0 - up;
            return on.then(|| p.tone(0.78 - (p.v - 90.0) * 0.08, m, 0.5));
        }
        let d = depth(p)?;
        if (4.0..5.0).contains(&d) {
            return Some(rt[4]);
        }
        (d < 4.0).then(|| {
            p.tone(
                if d < 1.0 {
                    0.95
                } else if d < 3.0 {
                    0.68
                } else {
                    0.2
                },
                m,
                0.5,
            )
        })
    });
    foot_light(e, m[5], None);
}

// ---- velvet curtains, wood, warm bulbs

/// The grain of a board that runs along `x`.
fn wood(x: f64, y: f64) -> f64 {
    clamp01(0.50 + 0.07 * dmath::sin(y * 0.9 + 2.2 * dmath::sin(x * 0.05)) + 0.05 * dmath::sin(y * 2.3 + x * 0.03))
}

/// The curtain at `d` pixels from the opening's edge, or none where it is open. `u`: how far down, `w`: how wide it
/// hangs there, `fold`: the width of its folds.
fn curtain(p: At, d: f64, u: f64, w: f64, (fold, hem, tie): (f64, f64, f64), metal: &Ramp) -> Option<Px> {
    if d >= w {
        return None;
    }
    if (u - 0.64).abs() < tie {
        return Some(metal[4]);
    }
    let v = 0.52 + 0.30 * dmath::sin(d * fold + 1.2 * dmath::sin(u * 3.0)) - if d > w - hem { 0.18 } else { 0.0 };
    Some(p.tone(v, &VELVET, 0.5))
}

fn curtain_gate(s: &Side<'_>, e: &mut Easel<'_>) {
    let (m, hall, rt) = (s.look.metal, &s.look.hall, s.ramp);
    e.dab((GX - MW - 1.0, GX + MW + 1.0), (158.0, GY), |p| {
        let d = MW + 1.0 - p.off(GX);
        if d <= 0.0 || !p.band(158.0, GY) {
            return None;
        }
        // the valance
        let y = 166.0 + 4.5 * dmath::sin((p.x - GX) / 62.0 * 3.0 * dmath::PI).abs();
        if (p.v - y).abs() < 1.1 {
            return Some(m[4]);
        }
        if p.v < y {
            return Some(p.tone(
                0.60 + 0.22 * dmath::sin(p.x * 1.05) - (p.v - 158.0) * 0.02,
                &VELVET,
                0.5,
            ));
        }
        let u = clamp01((p.v - 158.0) / (GY - 158.0));
        let low = if u > 0.62 { 18.0 * (u - 0.62) } else { 0.0 };
        let w = 8.0 + 20.0 * dmath::pow((u - 0.62).abs(), 1.3) + low;
        if let Some(c) = curtain(p, d, u, w, (1.25, 1.5, 0.045), m) {
            return Some(c);
        }
        let back = GY - p.v;
        if p.v > 190.0 && (p.x - GX - back * 0.4).abs() < 26.0 - back * 0.5 {
            return Some(p.tone(0.50 + if (p.v as i32) % 4 < 1 { 0.1 } else { 0.0 }, rt, 0.6));
        }
        Some(p.tone((0.62 - p.far(GX + 4.0, 186.0, 40.0, 40.0)).max(0.02), &STAGE, 0.7))
    });
    let piece = strip(s);
    for x in PILLARS {
        e.dab((x - 11.0, x + 11.0), (155.0, GY + 6.0), |p| {
            let d = p.off(x);
            for v in [GY, 157.0] {
                if d < 11.0 && p.band(v, v + 5.0) {
                    return Some(p.tone(0.78 - (p.v - v) * 0.1, hall, 0.5));
                }
            }
            if (5.0..6.0).contains(&d) && p.band(167.0, 201.0) {
                return Some(m[4]);
            }
            if d < 5.0 && p.band(168.0, 200.0) {
                let q = piece.at(((p.x - x + 7.0) as i32).clamp(0, 13), p.j);
                return Some(p.tone(0.24 + 0.44 * q, rt, 0.6));
            }
            (d < 9.0 && p.band(155.0, GY + 6.0)).then(|| p.tone(wood(p.v, p.x) - (p.x - x) * 0.03, hall, 0.6))
        });
    }
}

/// The glass of the warm bulbs.
pub(super) const WARM: Px = [255, 214, 130];

fn curtain_sign(s: &Side<'_>, e: &mut Easel<'_>) {
    let (m, hall, rt) = (s.look.metal, &s.look.hall, s.ramp);
    block(s, e);
    e.dab((2.0, 170.0), (78.0, 160.0), |p| {
        // the painted shield on the roof
        let mid = (p.x - 86.0).abs();
        if p.v > 78.0 && p.v <= 80.5 && mid < 21.0 {
            return Some(m[4]);
        }
        if p.v > 80.0 && p.v < 97.0 && mid < 30.0 - (p.v - 91.0).abs() * 0.8 {
            return Some(p.tone(0.72 + 0.1 * dmath::sin(p.x * 0.8), rt, 0.5));
        }
        if p.v < 96.0 {
            let up = (96.0 - p.v) * 0.5;
            let on = p.v >= 87.0 && p.x >= 6.0 + up && p.x < 166.0 - up;
            return on.then(|| p.tone(wood(p.x, p.v * 1.4) + if p.v > 94.0 { 0.08 } else { 0.0 }, hall, 0.6));
        }
        let d = depth(p)?;
        Some(if d < 4.0 {
            p.tone(wood(p.x, p.v) + 0.22 - 0.1 * d, hall, 0.6)
        } else if d < 5.0 {
            m[4]
        } else {
            let v = 0.10 + 0.03 * dmath::sin(p.v * 0.9 + 2.0 * dmath::sin(p.x * 0.06));
            p.tone(v, &[[22, 12, 14], [38, 20, 20], [58, 30, 26]], 0.8)
        })
    });
    for x in (12..164).step_by(9) {
        bulb(e.img, x, (161.0 + rise(f64::from(x))).round() as i32, 2.0, WARM, 1.0);
    }
}

// ---- a white arch, snow on the roof, garlands of lamps

/// The colours of the winter hall's lamps.
pub(super) const LAMPS: [Px; 4] = [[255, 214, 120], [255, 120, 110], [130, 220, 255], [255, 250, 235]];

/// Snow that lies on an edge from `x0` to `x1`, about `h` deep.
fn snowcap(img: &mut Img<u8>, (x0, x1): (i32, i32), edge: impl Fn(f64) -> f64, h: f64, seed: i64) {
    let soft = |x: i32| (-4..=4).map(|d| rnd([seed, i64::from(x + d), 77])).sum::<f64>() / 9.0;
    for x in x0..x1 {
        let near = f64::from((x - x0 + 1).min(x1 - x)) / 4.0;
        let n = h * (0.45 + 1.1 * (soft(x + 6) - 0.2)) * near.min(1.0).sqrt();
        let y = edge(f64::from(x));
        let (y0, y1) = (
            (y - n).round() as i32,
            (y + 1.0 + 2.4 * soft(x + 3) * (h / 6.0)).round() as i32,
        );
        for j in y0..y1 {
            let c = if j == y1 - 1 {
                [168, 194, 240]
            } else if j < y0 + 2 {
                [255; 3]
            } else {
                [236, 244, 255]
            };
            put(img, x, j, c);
        }
    }
}

fn gala_gate(s: &Side<'_>, e: &mut Easel<'_>) {
    let (hall, rt) = (&s.look.hall, s.ramp);
    let warm: [Px; 7] = std::array::from_fn(|i| mixc(rt[i], [255, 220, 160], 0.3));
    tunnel(
        s,
        e,
        &[(1, 0.8), (9, 0.78), (17, 0.85)],
        |u| 0.28 + 0.3 * u,
        |p, x0| p.tone(1.05 - p.far(x0, 182.0, 13.0, 15.0) * 0.4, &warm, 0.8),
    );
    e.dab((GX - MW - 1.0, GX + MW + 1.0), (158.0, 184.0), |p| {
        let r = hyp((p.x + 0.5 - GX) / (MW + 1.0), (p.v - 184.0) / 25.0);
        if p.off(GX) >= MW + 1.0 || !p.band(158.0, 184.0) {
            return None;
        }
        if (r - 1.0).abs() < 0.045 {
            return Some(rt[4]);
        }
        (r > 1.0).then(|| p.tone(if r > 1.1 { 0.76 } else { 0.86 }, hall, 0.4))
    });
    let piece = s.cloth.cut(24, HI, 1.2);
    for x in PILLARS {
        e.dab((x - 12.0, x + 12.0), (155.0, GY + 7.0), |p| {
            let d = p.off(x);
            if d < 12.0 && p.band(GY + 1.0, GY + 7.0) {
                return Some(p.tone(0.9 - (p.v - GY) * 0.05, hall, 0.4));
            }
            if d >= 9.0 || !p.band(155.0, GY + 6.0) {
                return None;
            }
            // a sugar stick in the fighter's cloth
            let round = (d / 9.0) * (d / 9.0);
            if (p.v + p.x * 0.9).rem_euclid(17.0) < 7.0 {
                let q = piece.at(((p.x - x + 9.0) as i32).clamp(0, 23), p.j);
                return Some(p.tone(0.30 + 0.40 * q - round * 0.12, rt, 0.5));
            }
            Some(p.tone(0.90 - round * 0.22 - (p.x - x) * 0.01, hall, 0.5))
        });
    }
}

fn gala_sign(s: &Side<'_>, e: &mut Easel<'_>) {
    let (hall, rt) = (&s.look.hall, s.ramp);
    block(s, e);
    e.dab((8.0, 164.0), (96.0, 162.0), |p| {
        if (p.v - 160.0).abs() < 1.2 && p.x > 8.0 && p.x < 164.0 {
            return Some(hall[6]);
        }
        let d = depth(p)?;
        if (3.0..4.2).contains(&d) {
            return Some(rt[4]);
        }
        (d < 4.0).then(|| p.tone(0.94 - 0.06 * d - if d >= 3.0 { 0.1 } else { 0.0 }, hall, 0.5))
    });
    snowcap(e.img, (5, 168), |x| 90.0 + rise(x), 11.0, i64::from(s.tint[0]));
    icicles(e.img, 9, (2.0, 6.0), (162.0, 1.0), [226, 240, 255]);
}

/// The winter hall's garlands of lamps, from banner to banner; they take turns.
pub(super) fn garlands(img: &mut Img<u8>, t: f64, (dx, dy): (i32, i32)) {
    const SWAGS: [(f64, f64, f64, f64, f64); 4] = [
        (40.0, 4.0, 88.0, 6.0, 22.0),
        (88.0, 6.0, 138.0, 2.0, 22.0),
        (138.0, 2.0, 180.0, 0.0, 26.0),
        (-8.0, 2.0, 40.0, 4.0, 20.0),
    ];
    let turn = (t * 3.0).floor() as i64;
    for k in 0..2 {
        let mx = |x: f64| if k == 0 { x } else { f64::from(WI - 1) - x } + f64::from(dx);
        let mut j = 0;
        for (x0, y0, x1, y1, sag) in SWAGS {
            let long = hyp(x1 - x0, y1 - y0);
            let at = |u: f64| {
                (
                    lerp(x0, x1, u),
                    lerp(y0, y1, u) + sag * 4.0 * u * (1.0 - u) + f64::from(dy),
                )
            };
            for i in 0..=long as i32 {
                let (x, y) = at(f64::from(i) / long.floor());
                dot(img, mx(x), y, [24, 44, 40], false);
            }
            let n = (long / 9.0).floor().max(2.0);
            for i in 0..=n as i32 {
                j += 1;
                let (x, y) = at(f64::from(i) / n);
                let c = LAMPS[j as usize % 4];
                let on = if (j + turn) % 3 == 0 { 1.0 } else { 0.6 };
                glow(img, mx(x), y + 2.0, 8.0, mul(c, 0.5), on, 4.0);
                bulb(img, mx(x).round() as i32, (y + 2.0).round() as i32, 2.0, c, on);
            }
        }
    }
}

/// The lamps along the edge of the winter hall's roofs; `shifts`: how far each fighter's sign has jumped.
pub(super) fn roof_lamps(img: &mut Img<u8>, t: f64, shifts: [(i32, i32); 2]) {
    let turn = (t * 3.0).floor() as i64;
    for k in 0..2_i64 {
        for (j, x) in (10..164).step_by(11).enumerate() {
            let j = j as i64;
            let s = dmath::sin(j as f64 * 1.57);
            let y = (96.5 + rise(f64::from(x)) + 1.5 * s * s).round() as i32;
            let on = if (j + turn) % 3 != 0 { 1.0 } else { 0.5 };
            let (dx, dy) = shifts[k as usize];
            let x = if k == 0 { x } else { WI - 1 - x };
            bulb(img, x + dx, y + dy, 2.0, LAMPS[((j + k) % 4) as usize], on);
        }
    }
}

// ---------------------------------------------------------------- as large as half the picture, on the card

/// Paints a fighter's entrance as it is seen from the ring, the middle of its mouth at `mid`.
pub(super) fn big_mouth(s: &Side<'_>, img: &mut Img<u8>, mid: (f64, f64)) {
    let mut e = Easel { img, mid: Some(mid) };
    let e = &mut e;
    light_card(s, e);
    match s.look.gate {
        Gate::Light => {}
        Gate::Forge => forge_card(s, e),
        Gate::Ice => {
            const GROWN: [(f64, f64, f64, f64); 6] = [
                (62.0, 92.0, 15.0, 0.42),
                (44.0, 128.0, 16.0, 0.28),
                (26.0, 158.0, 17.0, 0.13),
                (8.0, 140.0, 14.0, 0.03),
                (34.0, 70.0, 13.0, 0.2),
                (14.0, 60.0, 12.0, 0.08),
            ];
            let rp = ice_ramp(s);
            for side in [-1.0, 1.0] {
                for (i, &(dx, h, w, lean)) in GROWN.iter().enumerate() {
                    let at = (mid.0 + side * (84.0 + dx), mid.1 + 66.0);
                    shard(e.img, at, (h, w, side * lean), &rp, i % 2);
                }
            }
        }
        Gate::Deco => deco_card(s, e),
        Gate::Curtain => curtain_card(s, e, mid),
        Gate::Gala => gala_card(s, e, mid),
    }
}

/// The frame round the mouth, `w` wide.
fn frame(p: At, w: f64) -> bool {
    p.x.abs() < CARD_W + w && p.v > -CARD_H - w && p.v < CARD_F + 4.0 && !(p.x.abs() < CARD_W && p.v > -CARD_H)
}

const ALL: ((f64, f64), (f64, f64)) = ((-400.0, 400.0), (-700.0, 700.0));

/// Frames of light that go back into the hall, a bright end, and the carpet that comes toward us.
fn light_card(s: &Side<'_>, e: &mut Easel<'_>) {
    let (hall, rt) = (&s.look.hall, s.ramp);
    const LIT: [(usize, f64); 12] = [
        (0, 0.55),
        (1, 0.98),
        (2, 0.99),
        (3, 0.62),
        (13, 0.60),
        (14, 0.97),
        (15, 0.66),
        (24, 0.66),
        (25, 0.99),
        (26, 0.72),
        (33, 0.8),
        (34, 0.99),
    ];
    let near: [Px; 7] = std::array::from_fn(|j| mixc(hall[j], rt[j], 0.25));
    let deep: [Px; 7] = std::array::from_fn(|j| mixc(hall[j], rt[j], 0.6));
    let weave = s.cloth.cut(WI, HI, 1.0);
    const N: usize = 40;
    e.dab((-98.0, 98.0), (-86.0, 64.0), |p| {
        let (x, y) = (p.x.abs(), p.v);
        if x < CARD_W * 0.4 && y > -CARD_H * 0.4 - 4.0 && y < CARD_F * 0.4 + 2.0 {
            return Some(p.tone(1.05 - hyp(p.x, y) / 90.0, rt, 0.7));
        }
        for i in (0..N).rev() {
            let u = i as f64 / N as f64;
            let q = 1.0 - 0.60 * u;
            let floor = CARD_F * q;
            if x >= CARD_W * q || y <= -CARD_H * q - 4.0 * u || y >= floor + 2.0 * u {
                continue;
            }
            if y > floor - 1.5 {
                let strip = if x < CARD_W * q * 0.66 {
                    0.34 * weave.at(p.i, p.j)
                } else {
                    0.0
                };
                let edge = if (x - CARD_W * q * 0.72).abs() < 1.6 { 0.5 } else { 0.0 };
                return Some(p.tone(0.22 + 0.22 * u + strip + edge, rt, 0.6));
            }
            if let Some(f) = LIT.iter().find(|f| f.0 == i) {
                return Some(p.tone(f.1, rt, 0.4));
            }
            let corner = if x > CARD_W * q - 1.5 { 0.05 } else { 0.0 };
            return Some(p.tone(0.20 + 0.42 * u + corner, if u < 0.35 { &near } else { &deep }, 0.7));
        }
        let on = x < CARD_W + 12.0 && y > -CARD_H - 12.0 && y < CARD_F + 6.0;
        let lip = if x > CARD_W + 10.0 || y < -CARD_H - 10.0 {
            0.16
        } else {
            0.0
        };
        on.then(|| p.tone(0.40 - (p.x + y) / 700.0 + lip, hall, 0.6))
    });
    // the way toward us
    e.dab(ALL.0, (CARD_F, 700.0), |p| {
        if p.v < CARD_F {
            return None;
        }
        let y = ((p.v - CARD_F) / 200.0).clamp(0.0, 1.6);
        let z = 1.0 / (1.0 + 1.5 * y);
        let u = p.x * z;
        let a = u.abs();
        let (cx, cy) = s.cloth.heart;
        if a < CARD_W * 0.70 {
            let g = s.cloth.look_up(cx + u, cy + 190.0 * (1.0 - z), false);
            let f = 0.24 + 0.40 * g - 0.10 * y;
            return (f > 0.0).then(|| p.tone(f, rt, 0.6));
        }
        if a < CARD_W * 0.78 {
            return Some(p.tone(0.92, rt, 0.6));
        }
        if a >= CARD_W * 0.98 {
            return None;
        }
        let mid = a - CARD_W * 0.88;
        if mid.abs() < 3.0 * z && (190.0 * (1.0 - z)) % 18.0 < 5.0 {
            return Some(rt[6]);
        }
        Some(p.tone(0.36 - 0.12 * y + if mid * mid < 4.0 { 0.16 } else { 0.0 }, hall, 0.6))
    });
    let light = f3(s.light);
    e.change(ALL.0, (-700.0, CARD_F + 14.0), |p, c| {
        let g = clamp01(1.0 - (hyp(p.x, p.v) - 56.0).max(0.0) / 46.0);
        let g = steps(dmath::pow(g, 1.4) * 0.62, 8.0, p.i, p.j);
        if g <= 0.0 {
            c
        } else {
            hold(std::array::from_fn(|i| f64::from(c[i]) + g * light[i]))
        }
    });
}

fn forge_card(s: &Side<'_>, e: &mut Easel<'_>) {
    let m = s.look.metal;
    e.change((-CARD_W, CARD_W), (-CARD_H, CARD_F), |p, c| {
        let g = steps(clamp01(1.25 - hyp(p.x, p.v) / 92.0) * 0.75, 7.0, p.i, p.j);
        let fire = [255.0, 104.0, 26.0];
        hold(std::array::from_fn(|i| f64::from(c[i]) * 0.75 + g * fire[i]))
    });
    e.dab((-100.0, 100.0), (-88.0, 62.0), |p| {
        if !frame(p, 13.0) {
            return None;
        }
        if (s.smoke.at(p.i, p.j) - 0.5).abs() < 0.04 {
            return Some(HOT[3]);
        }
        let joint = |v: f64| if (v as i32 + 400) % 44 < 2 { 0.22 } else { 0.0 };
        Some(p.tone(0.52 - (p.x + p.v) / 600.0 - joint(p.x) - joint(p.v), m, 0.6))
    });
    for i in 0..9 {
        let x = -78.0 + 20.0 * f64::from(i);
        teeth(
            e,
            m,
            x,
            (-CARD_H, -CARD_H + 14.0, -CARD_H + 32.0),
            [5.0, 3.6, 1.2],
            0.26,
        );
    }
    e.dab((-CARD_W, CARD_W), (-CARD_H + 6.0, -CARD_H + 11.0), |p| {
        (p.x.abs() < CARD_W && p.v > -CARD_H + 6.0 && p.v < -CARD_H + 11.0).then_some(m[3])
    });
}

fn deco_card(s: &Side<'_>, e: &mut Easel<'_>) {
    let m = s.look.metal;
    e.dab((-85.0, 85.0), (-172.0, -CARD_H - 11.0), |p| {
        let y = p.v + CARD_H + 12.0;
        let r = hyp(p.x, y);
        if p.v >= -CARD_H - 11.0 || r >= 84.0 {
            return None;
        }
        let ray = dmath::atan2(-y, p.x) / dmath::PI * 17.0;
        let f = if ray.rem_euclid(1.0) < 0.5 { 0.56 } else { 0.2 };
        Some(p.tone(f + if r > 78.0 { 0.3 } else { 0.0 }, m, 0.6))
    });
    for (j, (w, t)) in [(12.0, -12.0), (5.0, -5.0), (-2.0, 2.0), (-9.0, 9.0)]
        .into_iter()
        .enumerate()
    {
        let (w, t, j) = (CARD_W + w, -CARD_H + t, j as f64);
        e.dab((-w, w), (t, CARD_F), |p| {
            let q = (p.x.abs() - w).max(t - p.v);
            if !(-6.0..0.0).contains(&q) || p.v >= CARD_F - j * 2.0 {
                return None;
            }
            let f = if q > -1.4 {
                0.95
            } else if q > -4.5 {
                0.60 - 0.06 * j
            } else {
                0.12
            };
            Some(p.tone(f, m, 0.5))
        });
    }
}

fn curtain_card(s: &Side<'_>, e: &mut Easel<'_>, mid: (f64, f64)) {
    let (m, hall) = (s.look.metal, &s.look.hall);
    e.dab((-101.0, 101.0), (-89.0, 62.0), |p| {
        if frame(p, 14.0) {
            let side = p.x.abs() > CARD_W;
            let d = (p.x.abs() - CARD_W).max(-CARD_H - p.v);
            let grain = if side { wood(p.v, p.x) } else { wood(p.x, p.v) };
            let lip = if !(2.0..=12.0).contains(&d) { 0.18 } else { 0.0 };
            return Some(p.tone(grain + 0.12 - lip, hall, 0.6));
        }
        if p.x.abs() >= CARD_W || p.v <= -CARD_H || p.v >= CARD_F {
            return None;
        }
        let y = -CARD_H + 18.0 + 11.0 * dmath::sin(p.x / 172.0 * 3.0 * dmath::PI).abs();
        if (p.v - y).abs() < 2.0 {
            return Some(m[4]);
        }
        if p.v < y {
            return Some(p.tone(
                0.58 + 0.24 * dmath::sin(p.x * 0.4) - (p.v + CARD_H) * 0.006,
                &VELVET,
                0.6,
            ));
        }
        let u = clamp01((p.v + CARD_H) / (CARD_F + CARD_H));
        let w = 20.0 + 60.0 * dmath::pow((u - 0.66).abs(), 1.4);
        curtain(p, CARD_W - p.x.abs(), u, w, (0.46, 3.0, 0.03), m)
            .or_else(|| (p.v < 40.0).then(|| p.tone((0.95 - hyp(p.x, p.v) / 105.0).max(0.02), &STAGE, 0.7)))
    });
    let (cx, cy) = (mid.0 as i32, mid.1 as i32);
    for i in (-90..=90).step_by(15) {
        if (4..WI - 4).contains(&(cx + i)) {
            bulb(e.img, cx + i, (cy - 81).max(3), 3.0, WARM, 1.0);
        }
    }
    for j in (-60..50).step_by(15) {
        for side in [-93, 93] {
            if (5..WI - 5).contains(&(cx + side)) {
                bulb(e.img, cx + side, cy + j, 3.0, WARM, 1.0);
            }
        }
    }
}

fn gala_card(s: &Side<'_>, e: &mut Easel<'_>, mid: (f64, f64)) {
    let (hall, rt) = (&s.look.hall, s.ramp);
    let weave = s.cloth.cut(WI, HI, 1.0);
    e.dab((-101.0, 101.0), (-89.0, 62.0), |p| {
        let r = hyp(p.x / CARD_W, (p.v + 6.0) / 68.0);
        let inside = p.x.abs() < CARD_W && p.v > -CARD_H;
        if inside && p.v < -6.0 && (r - 1.0).abs() < 0.022 {
            return Some(rt[4]);
        }
        let on = frame(p, 14.0);
        if on && p.x.abs() > CARD_W && (p.v + p.x * 0.9).rem_euclid(40.0) < 17.0 {
            return Some(p.tone(0.30 + 0.4 * weave.at(p.i, p.j), rt, 0.5));
        }
        let shade = if (r - 1.03).abs() < 0.03 { 0.1 } else { 0.0 };
        (on || inside && p.v < -6.0 && r > 1.0).then(|| p.tone(0.90 - (p.x + p.v) / 900.0 - shade, hall, 0.5))
    });
    let (cx, cy) = (mid.0 as i32, mid.1 as i32);
    let top = f64::from(cy) - CARD_H - 13.0;
    snowcap(e.img, ((cx - 104).max(0), (cx + 104).min(WI)), |_| top, 15.0, 8);
    for i in -5..=5 {
        let a = dmath::PI * f64::from(i) / 10.0;
        let x = f64::from(cx) + dmath::sin(a) * CARD_W * 1.02;
        let y = f64::from(cy) - 6.0 - dmath::cos(a) * 69.0;
        if x > 5.0 && x < f64::from(WI - 6) {
            bulb(
                e.img,
                x.round() as i32,
                y.max(3.0).round() as i32,
                4.0,
                LAMPS[(i + 8) as usize % 4],
                1.0,
            );
        }
    }
}
