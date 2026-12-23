//! The regulars' hands on the counter, seen from straight above: palm down, each in its sleeve, one with a ring, one with
//! a watch. They drum on the wood while somebody aims, fly open at a blow and come up at the K.O.
//!
//! A hand is a height field: a palm of round bones melted into one body, on it four fingers and a thumb of two round
//! bones each with their joints and nails, behind it the cuff and the sleeve. Its heights are worked out once for each
//! way it is held ([`Held`]), a sample each of the hand's own lengths; a frame turns and lights the slopes they make.

use std::sync::OnceLock;

use super::super::lit::{Tint, dot3};
use super::{Cam, Layer, Rgb, W, bayer, hx, times, tone};
use crate::config::{H, lerp, ss};
use bf_core::dmath;

/// The skins, five tones each, dark to light.
pub(super) const SKINS: [[Rgb; 5]; 4] = [
    [
        hx(0x3A_1A_2C),
        hx(0x7C_3C_3C),
        hx(0xC0_74_4E),
        hx(0xEB_A6_73),
        hx(0xFF_D9_A8),
    ],
    [
        hx(0x2E_16_26),
        hx(0x67_35_28),
        hx(0xA0_60_3A),
        hx(0xD2_92_5A),
        hx(0xF4_C4_8A),
    ],
    [
        hx(0x22_10_1F),
        hx(0x4A_28_24),
        hx(0x74_43_2C),
        hx(0xA2_6C_44),
        hx(0xD0_9A_66),
    ],
    [
        hx(0x18_0C_1C),
        hx(0x33_19_1E),
        hx(0x53_2E_26),
        hx(0x7A_4A_34),
        hx(0xAC_74_50),
    ],
];
const NAIL: [Rgb; 3] = [hx(0x8A_4A_48), hx(0xD0_8A_78), hx(0xFF_D8_C0)];
const STRAP: Rgb = hx(0x3A_24_30);
/// The watch: its face, its brass rim and its hands.
const WATCH: [Rgb; 3] = [hx(0xFF_F4_D8), hx(0xE8_B0_40), hx(0x20_14_2C)];
const RING: Rgb = hx(0xFF_D0_48);
/// The lit line on a hand's edge toward the lamp.
const RIM: Rgb = [255.0, 214.0, 150.0];

/// A sleeve's cloth.
#[derive(Clone, Copy)]
pub(super) enum Sleeve {
    /// Checked: its ground, its dark squares and its thin lines.
    Plaid([Rgb; 3]),
    /// Plain: its cloth, its cuff and its stitches; and a button on the cuff.
    Plain(Rgb, Rgb, Option<Rgb>, Option<Rgb>),
    /// Striped across: its ground and its stripes (and cuff).
    Striped(Rgb, Rgb),
}

/// How a hand lies when it lies still.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Pose {
    /// At rest, the fingers a little bent.
    Rest,
    /// Flat on the wood.
    Flat,
    /// Round a glass, its fingers bent about it.
    Grip,
}

/// What a hand does with its fingers.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Move {
    Still,
    /// Lifts one finger (0 to 3 from the thumb's side), as far as this (0 to 1).
    Tap(usize, f64),
    /// Lifts its two middle fingers.
    Middle(f64),
    /// Flies open.
    Open(f64),
}

/// A hand on the counter: whose it is, where the middle of its palm lies, how it is turned (radians from up the frame),
/// whether it is a left one, and what it wears.
#[derive(Clone, Copy)]
pub(super) struct Hand {
    pub at: (f64, f64),
    pub turn: f64,
    pub left: bool,
    pub skin: usize,
    pub pose: Pose,
    pub sleeve: Sleeve,
    pub ring: bool,
    pub watch: bool,
}

/// A hand's size: a palm is 92 of its own lengths wide.
const SIZE: f64 = 0.95;
/// The grid its heights are worked out on: how far it reaches across, back along the arm and out to the fingertips, and
/// from where on the fingers are ([`Held`]).
const ACROSS: i32 = 105;
const ARM: i32 = 460;
const TIPS: i32 = 135;
const FINGERS: i32 = -40;
/// How far back an arm is drawn: out of the frame, whatever the camera sees. Past the grid's end its last [`AGAIN`] rows
/// come again and again.
const REACHES: f64 = 1500.0;
const AGAIN: f64 = 120.0;
/// Over which part of its length an arm goes over into the dark below the counter.
const FADES: (f64, f64) = (330.0, 900.0);
/// How high a hand floats over the wood for the camera's lean, and for its shadow.
const OVER: f64 = 30.0;
const THROWS: f64 = 46.0;
/// How many steps a finger's or the whole hand's movement is worked out in.
const HELD: usize = 4;

/// The parts of a hand.
const NOTHING: u8 = 0;
const PALM: u8 = 1;
const FINGER: u8 = 2;
const THUMB: u8 = 6;
const NAIL_DARK: u8 = 7;
const NAIL_LIT: u8 = 8;
const CLOTH: u8 = 9;
const CUFF: u8 = 10;
const BAND: u8 = 11;
const FACE: u8 = 12;
const GOLD: u8 = 13;

/// A hand's bones, thumb side first: each finger's three joints and its radii there; the thumb's.
type Joints = [[(f64, f64); 3]; 5];
const RADII: [[f64; 3]; 5] = [
    [11.0, 10.0, 8.8],
    [11.6, 10.4, 9.0],
    [11.0, 9.8, 8.6],
    [9.6, 8.6, 7.6],
    [15.5, 12.5, 10.0],
];
const REST: Joints = [
    [(-28.0, 30.0), (-31.0, 64.0), (-29.0, 88.0)],
    [(-9.0, 38.0), (-9.0, 76.0), (-6.0, 102.0)],
    [(11.0, 36.0), (12.0, 72.0), (13.0, 96.0)],
    [(29.0, 26.0), (32.0, 52.0), (31.0, 72.0)],
    [(-34.0, -18.0), (-54.0, 8.0), (-52.0, 36.0)],
];
const FLAT: Joints = [
    [(-30.0, 30.0), (-37.0, 68.0), (-40.0, 96.0)],
    [(-10.0, 38.0), (-12.0, 80.0), (-13.0, 110.0)],
    [(11.0, 36.0), (14.0, 76.0), (16.0, 103.0)],
    [(30.0, 26.0), (38.0, 56.0), (42.0, 78.0)],
    [(-34.0, -18.0), (-62.0, 6.0), (-74.0, 34.0)],
];
const GRIP: Joints = [
    [(-30.0, 28.0), (-52.0, 60.0), (-44.0, 92.0)],
    [(-10.0, 36.0), (-26.0, 78.0), (-10.0, 106.0)],
    [(12.0, 34.0), (6.0, 78.0), (22.0, 102.0)],
    [(30.0, 24.0), (34.0, 58.0), (48.0, 76.0)],
    [(-34.0, -20.0), (-70.0, -2.0), (-86.0, 30.0)],
];
const OPEN: Joints = [
    [(-30.0, 30.0), (-44.0, 68.0), (-52.0, 96.0)],
    [(-10.0, 38.0), (-15.0, 82.0), (-18.0, 112.0)],
    [(12.0, 36.0), (20.0, 78.0), (25.0, 105.0)],
    [(32.0, 24.0), (48.0, 52.0), (57.0, 72.0)],
    [(-34.0, -20.0), (-70.0, -8.0), (-92.0, 14.0)],
];
/// The palm's bones: from where to where, and their radii there.
type Bone = ((f64, f64), (f64, f64), f64, f64);
const BONES: [Bone; 5] = [
    ((-28.0, -26.0), (-30.0, 24.0), 20.0, 19.0),
    ((27.0, -26.0), (29.0, 20.0), 20.0, 18.0),
    ((-8.0, -30.0), (-8.0, 30.0), 26.0, 23.0),
    ((9.0, -30.0), (10.0, 28.0), 26.0, 22.0),
    ((0.0, -30.0), (0.0, -84.0), 30.0, 25.0),
];
const KNUCKLES: [(f64, f64); 4] = [(-29.0, 28.0), (-10.0, 35.0), (11.0, 34.0), (29.0, 24.0)];

/// One sample of a hand: how its height falls across it and toward its tips (sixteenths of a tenth), what of it lies
/// there, and whether it is a crease or the hand's edge.
#[derive(Clone, Copy, Default)]
struct Spot {
    across: i8,
    along: i8,
    part: u8,
    crease: bool,
    edge: bool,
}

/// The steepest slope a sample keeps, and how finely.
const STEEP: f64 = 2.6;
const FINE: f64 = 48.0;

/// A piece of a hand's grid: its rows from `from` on.
struct Held {
    from: i32,
    spots: Vec<Spot>,
}

const WIDE: usize = (2 * ACROSS) as usize;
/// The arms, without and with a watch; and the fingers: in each pose still, and in each step of each movement.
static ARMS: [OnceLock<Held>; 2] = [const { OnceLock::new() }; 2];
const MOVES: usize = 6;
static HANDS: [OnceLock<Held>; 3 * (1 + MOVES * HELD)] = [const { OnceLock::new() }; 3 * (1 + MOVES * HELD)];

impl Pose {
    /// Its bones.
    fn joints(self) -> Joints {
        match self {
            Pose::Rest => REST,
            Pose::Flat => FLAT,
            Pose::Grip => GRIP,
        }
    }
}

/// The hand's fingers as they are held in the `pose` and the movement `m`.
fn held(pose: Pose, m: Move) -> &'static Held {
    let step = |k: f64| (k.clamp(0.0, 1.0) * HELD as f64 + 0.5) as usize;
    let (kind, n) = match m {
        Move::Still => (0, 0),
        Move::Tap(finger, k) => (finger, step(k)),
        Move::Middle(k) => (4, step(k)),
        Move::Open(k) => (5, step(k)),
    };
    let at = if n == 0 { 0 } else { 1 + kind * HELD + n - 1 };
    let slot = pose as usize * (1 + MOVES * HELD) + at;
    HANDS[slot].get_or_init(|| {
        let k = n as f64 / HELD as f64;
        let mut joints = pose.joints();
        let mut lift = [0.0; 4];
        match kind {
            5 => {
                for (bone, open) in joints.iter_mut().zip(OPEN) {
                    for (a, b) in bone.iter_mut().zip(open) {
                        *a = (lerp(a.0, b.0, k), lerp(a.1, b.1, k));
                    }
                }
            }
            4 => (lift[1], lift[2]) = (k, k),
            finger => lift[finger] = k,
        }
        for (bone, k) in joints.iter_mut().zip(lift) {
            bone[1].1 -= 3.5 * k;
            bone[2] = (bone[2].0 + 1.5 * k, bone[2].1 - 11.0 * k);
        }
        Held::of(FINGERS, TIPS, |u, v| hand_at(&joints, &lift, u, v))
    })
}

/// How far the point lies from the bone from `a` to `b`, and how far along it.
fn off(u: f64, v: f64, a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let (bx, by) = (b.0 - a.0, b.1 - a.1);
    let long = (bx * bx + by * by).max(1e-9);
    let t = (((u - a.0) * bx + (v - a.1) * by) / long).clamp(0.0, 1.0);
    let (dx, dy) = (u - a.0 - bx * t, v - a.1 - by * t);
    ((dx * dx + dy * dy).sqrt(), t)
}

/// The height at the point of a round bone, `flat` as high as it is wide, standing `base` high; `None` beside it.
fn round(u: f64, v: f64, (a, b, r0, r1): Bone, base: f64, flat: f64) -> Option<f64> {
    let (d, t) = off(u, v, a, b);
    let r = r0 + (r1 - r0) * t;
    (d < r).then(|| base + (1.0 - (d / r) * (d / r)).sqrt() * r * flat)
}

/// The bare hand at the point (`u` across, `v` toward its tips): its height and the part it is.
fn hand_at(joints: &Joints, lift: &[f64; 4], u: f64, v: f64) -> (f64, u8) {
    let (mut h, mut part) = palm_at(u, v);
    for (i, (bone, radii)) in joints.iter().zip(RADII).enumerate() {
        let thumb = i == 4;
        let up = if thumb { 0.0 } else { lift[i] };
        for k in 0..2 {
            let base = match (thumb, k) {
                (true, _) => 3.0,
                (false, 0) => 7.0 + 5.0 * up,
                (false, _) => 6.5 + 11.0 * up,
            };
            let shape = (bone[k], bone[k + 1], radii[k], radii[k + 1]);
            if let Some(high) = round(u, v, shape, base, if thumb { 0.9 } else { 0.95 }).filter(|&high| high > h) {
                (h, part) = (high, if thumb { THUMB } else { FINGER + i as u8 });
            }
        }
        let (mid, tip) = (bone[1], bone[2]);
        let on = part == if thumb { THUMB } else { FINGER + i as u8 };
        if !on {
            continue;
        }
        if !thumb {
            let (dx, dy) = (u - mid.0, v - mid.1);
            h += 1.5 * dmath::exp(-(dx * dx + dy * dy) / 26.0);
        }
        // the nail, on the last bone's end
        let (ex, ey) = (tip.0 - mid.0, tip.1 - mid.1);
        let long = (ex * ex + ey * ey).sqrt();
        let (ex, ey) = (ex / long, ey / long);
        let (wide, tall, out) = if thumb { (6.2, 7.0, 1.5) } else { (5.4, 6.4, 2.0) };
        let (dx, dy) = (u - tip.0, v - tip.1);
        let (across, along) = (dy * ex - dx * ey, dx * ex + dy * ey - out);
        if (across / wide) * (across / wide) + (along / tall) * (along / tall) < 1.0 {
            part = if across < -1.0 && along > -1.0 {
                NAIL_LIT
            } else {
                NAIL_DARK
            };
        }
    }
    (h, part)
}

/// The palm and the wrist at the point: their bones melted into one, with the knuckles and the dents between them.
fn palm_at(u: f64, v: f64) -> (f64, u8) {
    const MELT: f64 = 0.35;
    let mut sum = 0.0;
    for bone in BONES {
        if let Some(h) = round(u, v, bone, 0.0, 0.62) {
            sum += dmath::exp(MELT * h);
        }
    }
    if sum <= 0.0 {
        return (f64::NEG_INFINITY, NOTHING);
    }
    let mut h = dmath::ln(sum) / MELT;
    for (x, y) in KNUCKLES {
        h += 3.6 * dmath::exp(-((u - x) * (u - x) + (v - y) * (v - y)) / 60.0);
    }
    for x in [-17.1, 0.9, 18.0] {
        let along = (v - 24.0).clamp(-40.0, 8.0) - 4.0;
        h -= 2.0 * dmath::exp(-((u - x) * (u - x) / 9.0 + along * along / 220.0));
    }
    (h, PALM)
}

/// The arm at the point: the wrist, over it the cuff and the sleeve with its folds, and the `watch`.
fn arm_at(watch: bool, u: f64, v: f64) -> (f64, u8) {
    let (mut h, mut part) = palm_at(u, v);
    // wider up to the elbow, and as wide from there on
    let sleeve = if v > -330.0 {
        ((0.0, -74.0), (0.0, -330.0), 37.0, 56.0)
    } else {
        ((0.0, -330.0), (0.0, -9999.0), 56.0, 56.0)
    };
    if let Some(high) = round(u, v, sleeve, 2.0, 0.72).filter(|_| v < -70.0) {
        let folds = 2.0 * dmath::sin(v * 0.13 + 1.7 * dmath::sin(u * 0.06)) + 1.4 * dmath::sin(v * 0.31 + u * 0.09);
        (h, part) = (high + folds, CLOTH);
    }
    if (-86.0..-66.0).contains(&v) && u.abs() < 41.0 {
        (h, part) = ((1.0 - (u / 41.0) * (u / 41.0)).sqrt() * 41.0 * 0.74 + 4.0, CUFF);
    }
    if watch && part != NOTHING {
        if (-68.0..-52.0).contains(&v) && u.abs() < 33.0 {
            (h, part) = (h + 2.0, BAND);
        }
        if u * u + (v + 60.0) * (v + 60.0) < 17.0 * 17.0 {
            (h, part) = (34.0, FACE);
        }
    }
    (h, part)
}

impl Held {
    /// The rows from `from` to `to` of what `at` gives (a height and a part at each point).
    fn of(from: i32, to: i32, at: impl Fn(f64, f64) -> (f64, u8)) -> Held {
        // two samples more on every side, for the slopes and the edge
        const MORE: usize = 2;
        let (cols, rows) = (WIDE + 2 * MORE, (to - from) as usize + 2 * MORE);
        let mut field = Vec::with_capacity(cols * rows);
        for j in 0..rows {
            for i in 0..cols {
                let u = f64::from(-ACROSS) + i as f64 - MORE as f64 + 0.5;
                let v = f64::from(from) + j as f64 - MORE as f64 + 0.5;
                let (h, part) = at(u, v);
                field.push(if part == NOTHING { (-6.0, NOTHING) } else { (h, part) });
            }
        }
        let mut spots = Vec::with_capacity(WIDE * (to - from) as usize);
        for j in MORE..rows - MORE {
            for i in MORE..cols - MORE {
                let k = j * cols + i;
                let (h, part) = field[k];
                if part == NOTHING {
                    spots.push(Spot::default());
                    continue;
                }
                let of = |k: usize| field[k].0;
                let slope = |a: f64, b: f64| ((a - b) / 2.0).clamp(-STEEP, STEEP);
                let around = [
                    k - 1,
                    k + 1,
                    k - cols,
                    k + cols,
                    k - cols - 1,
                    k - cols + 1,
                    k + cols - 1,
                    k + cols + 1,
                ];
                let edge = around.iter().any(|&k| field[k].1 == NOTHING);
                let dip = of(k - 2) + of(k + 2) + of(k - 2 * cols) + of(k + 2 * cols) - 4.0 * h;
                spots.push(Spot {
                    across: (slope(of(k + 1), of(k - 1)) * FINE) as i8,
                    along: (slope(of(k + cols), of(k - cols)) * FINE) as i8,
                    part,
                    crease: !edge && dip > CREASE,
                    edge,
                });
            }
        }
        Held { from, spots }
    }

    /// The sample under the point.
    fn at(&self, u: f64, v: f64) -> Spot {
        let (i, j) = ((u + f64::from(ACROSS)) as usize, (v - f64::from(self.from)) as usize);
        self.spots.get(j * WIDE + i.min(WIDE - 1)).copied().unwrap_or_default()
    }
}

/// How much higher the four samples round a point stand than it, together, where parts of a hand meet in a crease.
const CREASE: f64 = 5.0;

/// The light on a hand: where the lamp's comes from, how much of the lamp there is, the room's colour and the lamp's.
struct Light {
    from: [f64; 3],
    pool: f64,
    amb: Rgb,
    key: Rgb,
}

/// Draws the hand `hand` as it does `m`, `up` over the wood, in the light `t` on it and `elbow` on its elbow.
pub(super) fn draw(layer: &mut Layer, cam: &Cam, hand: &Hand, m: Move, up: f64, (t, elbow): (&Tint, &Tint)) {
    let (ox, oy, k) = cam.lean(hand.at.0, hand.at.1, up + OVER);
    let size = SIZE * k;
    let (ca, sa) = (dmath::cos(hand.turn), dmath::sin(hand.turn));
    let flip = if hand.left { -1.0 } else { 1.0 };
    // the box of the pixels the hand and its arm can reach
    let (wide, tips) = (f64::from(ACROSS), f64::from(TIPS));
    let corners = [(-wide, tips), (wide, tips), (-wide, -REACHES), (wide, -REACHES)]
        .map(|(a, b)| cam.at(ox + (a * ca + b * sa) * size, oy + (a * sa - b * ca) * size));
    let span = |of: fn(&(f64, f64)) -> f64, most: usize| {
        let least = corners.iter().map(of).fold(f64::INFINITY, f64::min);
        let last = corners.iter().map(of).fold(f64::NEG_INFINITY, f64::max);
        (
            least.clamp(0.0, most as f64) as usize,
            (last + 1.0).clamp(0.0, most as f64) as usize,
        )
    };
    let ((x0, x1), (y0, y1)) = (span(|c| c.0, W), span(|c| c.1, H));
    layer.thing();
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let fingers = held(hand.pose, m);
    let arm = ARMS[usize::from(hand.watch)].get_or_init(|| Held::of(-ARM, FINGERS, |u, v| arm_at(hand.watch, u, v)));
    let ring_at = hand.pose.joints()[2];
    for sy in y0..y1 {
        for sx in x0..x1 {
            if !layer.free(sx, sy) {
                continue;
            }
            let (x, y) = cam.on(sx as f64 + 0.5, sy as f64 + 0.5);
            let (dx, dy) = ((x - ox) / size, (y - oy) / size);
            let (u, v) = ((dx * ca + dy * sa) * flip, dx * sa - dy * ca);
            if u.abs() >= wide || v >= tips || v < -REACHES {
                continue;
            }
            let past = (f64::from(-ARM) - v).max(0.0);
            let mut spot = if past > 0.0 {
                arm.at(u, f64::from(-ARM) + AGAIN - past.rem_euclid(AGAIN))
            } else if v < f64::from(FINGERS) {
                arm.at(u, v)
            } else {
                fingers.at(u, v)
            };
            if spot.part == NOTHING {
                continue;
            }
            if hand.ring && spot.part == FINGER + 2 {
                let along = off(u, v, ring_at[0], ring_at[1]).1;
                if (0.36..0.53).contains(&along) {
                    spot.part = GOLD;
                }
            }
            // its slope on the page: across and along turned as the hand is
            let (hu, hv) = (f64::from(spot.across) / FINE * flip, f64::from(spot.along) / FINE);
            let (gx, gy) = (hu * ca + hv * sa, hu * sa - hv * ca);
            let l = (gx * gx + gy * gy + 1.0).sqrt();
            let n = [-gx / l, -gy / l, 1.0 / l];
            let down = ss(40.0, 300.0, -v);
            let light = Light {
                from: t.from,
                pool: lerp(t.pool, elbow.pool, down),
                amb: std::array::from_fn(|c| (lerp(t.amb[c], elbow.amb[c], down) * 1.5).min(0.9)),
                key: std::array::from_fn(|c| lerp(t.key[c], elbow.key[c], down)),
            };
            let col = lit(hand, &spot, (u, v), n, &light, bayer(sx, sy));
            layer.put(sx, sy, times(col, lerp(1.0, 0.12, ss(FADES.0, FADES.1, -v))));
        }
    }
    layer.outline();
    layer.casts(hand.at, THROWS + up);
}

/// The colour of the hand's spot `s` at its point (`u`, `v`) facing `n` in the light `l`.
fn lit(hand: &Hand, s: &Spot, (u, v): (f64, f64), n: [f64; 3], l: &Light, bayer: f64) -> Rgb {
    let val = dot3(n, l.from).max(0.0);
    let cloth = |c: Rgb, v: f64| -> Rgb { std::array::from_fn(|i| c[i] * (l.amb[i] + l.key[i] * v * 1.02)) };
    let skin = &SKINS[hand.skin];
    // (in the lamp's full light the tones gather under the lightest: skin shines, it does not burn)
    let tv = (0.10 + val * (0.36 + 0.98 * l.pool / (1.0 + 1.7 * l.pool))).clamp(0.0, 1.0);
    let room: Rgb = std::array::from_fn(|c| (l.amb[c] + l.key[c]).min(1.0));
    let mut c = match s.part {
        CLOTH => cloth(woven(&hand.sleeve, u, v, false), val),
        CUFF => cloth(woven(&hand.sleeve, u, v, true), val),
        BAND => cloth(STRAP, val),
        FACE => {
            let (x, y) = (u, v + 60.0);
            let shows = (x.abs() < 1.2 && (0.0..9.0).contains(&y)) || (y.abs() < 1.2 && (0.0..7.0).contains(&x));
            let face = if shows {
                2
            } else {
                usize::from(x * x + y * y >= 12.5 * 12.5)
            };
            cloth(WATCH[face], 0.95)
        }
        GOLD => cloth(RING, val * 1.1),
        NAIL_DARK | NAIL_LIT => {
            let c = tone(&NAIL, tv * 0.95, bayer);
            let c: Rgb = std::array::from_fn(|i| c[i] * (0.7 + 0.3 * room[i]));
            if s.part == NAIL_LIT && tv > 0.45 {
                c.map(|v| (v * 1.5 + 40.0).min(255.0))
            } else {
                c
            }
        }
        _ => {
            let c = tone(skin, tv, bayer);
            std::array::from_fn(|i| c[i] * (0.62 + 0.38 * room[i]) + l.amb[i] * 46.0 * (1.0 - tv))
        }
    };
    if s.crease {
        c = if s.part < CLOTH {
            std::array::from_fn(|i| c[i] * 0.45 + skin[0][i] * 0.35)
        } else {
            times(c, 0.6)
        };
    }
    if s.edge {
        let flat = (l.from[0] * l.from[0] + l.from[1] * l.from[1]).sqrt().max(1e-6);
        if (n[0] * l.from[0] + n[1] * l.from[1]) / flat > 0.45 {
            let k = l.pool * 0.75 + 0.12;
            c = std::array::from_fn(|i| lerp(c[i], RIM[i], k));
        }
    }
    c
}

/// The cloth of the sleeve `s` at the point, or of its `cuff`, before light.
fn woven(s: &Sleeve, u: f64, v: f64, cuff: bool) -> Rgb {
    let part = |a: f64, of: f64| a / of - (a / of).floor();
    match *s {
        Sleeve::Plaid([ground, dark, line]) => {
            let (a, b) = (part(u, 22.0), part(v, 22.0));
            let c = if (a - 0.25).abs() < 0.045 || (b - 0.25).abs() < 0.045 {
                times(line, 0.8)
            } else {
                super::mix(ground, dark, 0.5 * f64::from(u8::from(a < 0.5) + u8::from(b < 0.5)))
            };
            let button = (u - 14.0) * (u - 14.0) + (v + 76.0) * (v + 76.0) < 16.0;
            match cuff {
                true if button => hx(0xFF_F0_D0),
                true => times(c, 0.92),
                false => c,
            }
        }
        Sleeve::Plain(cloth, border, stitch, button) => {
            let sewn = if cuff {
                (v + 70.0).abs() < 1.3 && part(u, 6.0) < 0.6
            } else {
                (u.abs() - 20.0).abs() < 1.4 && part(v, 7.0) < 0.6
            };
            let on_button = cuff && (u - 12.0) * (u - 12.0) + (v + 76.0) * (v + 76.0) < 25.0;
            match (stitch, button) {
                (_, Some(c)) if on_button => c,
                (Some(c), _) if sewn => c,
                _ if cuff => border,
                _ => cloth,
            }
        }
        Sleeve::Striped(ground, stripe) => {
            if cuff || part(v, 15.0) < 0.45 {
                stripe
            } else {
                ground
            }
        }
    }
}
