//! The plumber's drawing kit, shared by its moves: water, steel pipe, leaks, the duck, the goldfish, a glint.
//!
//! Water is never a stain: every shape of it is opaque, with ink, body and foam touching. Steel, oxblood, white and yellow
//! tell the jokes; the water only delivers the blow. Everything has a dark ink edge, and what lies on the floor a light
//! one outside that on its upper side, so that it stands out on a black arena floor too.
//!
//! The shapes come from the Vibraphone's kit (`vibraphone/draw.rs`).

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;

pub(super) use super::draw::{
    P2, W2, along, deep, dirv, dist, edge, fill, lerp, lerp_p, lerp2, line, mix, oval, polar, pop, ppu, put, px, rnd,
    round, ss, star, word,
};

pub(super) const INK: V3 = [20.0, 16.0, 34.0];
pub(super) const WHITE: V3 = [255.0, 255.0, 255.0];
/// Dark, body, light of what things are made of.
pub(super) const WATER: [V3; 3] = [[14.0, 84.0, 140.0], [32.0, 158.0, 206.0], [128.0, 220.0, 240.0]];
pub(super) const FOAM: V3 = [242.0, 250.0, 255.0];
pub(super) const STEEL: [V3; 3] = [[88.0, 96.0, 112.0], [150.0, 160.0, 172.0], [214.0, 220.0, 226.0]];
pub(super) const RED: [V3; 3] = [[84.0, 16.0, 22.0], [150.0, 34.0, 44.0], [206.0, 72.0, 74.0]];
pub(super) const CHINA: [V3; 3] = [[150.0, 160.0, 184.0], [226.0, 230.0, 236.0], [252.0, 252.0, 250.0]];
pub(super) const DUCK: [V3; 3] = [[214.0, 140.0, 24.0], [255.0, 208.0, 40.0], [255.0, 240.0, 150.0]];
pub(super) const BILL: V3 = [240.0, 104.0, 32.0];
pub(super) const FISH: [V3; 3] = [[206.0, 78.0, 16.0], [255.0, 132.0, 28.0], [255.0, 200.0, 120.0]];
/// A hot pipe.
pub(super) const HOT: [V3; 3] = [[150.0, 18.0, 20.0], [232.0, 62.0, 46.0], [255.0, 168.0, 110.0]];

pub(super) type Pix = Img<f32>;

/// A point of the floor: `along` units from `at` on the way `th`, `side` to its left (as seen from above).
pub(super) fn step_from(at: W2, th: f64, along: f64, side: f64) -> W2 {
    let d = dirv(th);
    [at[0] + d[0] * along - d[1] * side, at[1] + d[1] * along + d[0] * side]
}

/// The way across the screen to the right in the ring frame, and down it.
pub(super) const RIGHT: W2 = [std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2];
pub(super) const DOWN: W2 = [std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2];

/// The ring point `x` across the screen and `z` down it.
pub(super) fn screen(x: f64, z: f64) -> W2 {
    [RIGHT[0] * x + DOWN[0] * z, RIGHT[1] * x + DOWN[1] * z]
}

/// A flat thing with a side: the polygon `top` in `cols` (side, top, edge), `drop` pixels thick, in ink.
pub(super) fn slab(arr: &mut Pix, top: &[P2], drop: f64, cols: [V3; 3]) {
    let n = drop.max(0.0).round() as i64;
    let low = |d: i64| -> Vec<P2> { top.iter().map(|p| (p.0, p.1 + d as f64)).collect() };
    for d in 0..=n {
        edge(arr, &low(d), 3.4, INK, 1.0);
    }
    for d in 0..=n {
        fill(arr, &low(d), cols[0], 1.0);
    }
    fill(arr, top, cols[1], 1.0);
    // the light comes from the top left
    let m = top.len();
    let turn = (0..m)
        .map(|i| {
            let (a, b) = (top[i], top[(i + 1) % m]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        .signum();
    for i in 0..m {
        let (a, b) = (top[i], top[(i + 1) % m]);
        let l = dist(a, b).max(1e-6);
        // the way out of the shape
        let out = ((b.1 - a.1) / l * turn, -(b.0 - a.0) / l * turn);
        if out.0 * 0.5 + out.1 * 0.86 < -0.25 && l > 3.0 {
            let (p, q) = ((a.0 - out.0, a.1 - out.1), (b.0 - out.0, b.1 - out.1));
            line(arr, p, q, 1.6, cols[2], 1.0);
        }
    }
}

/// A round bar from `p` to `q`, `w` pixels thick, lit from above in `cols` (dark, body, light), in ink.
pub(super) fn bar(arr: &mut Pix, p: P2, q: P2, w: f64, cols: [V3; 3]) {
    line(arr, p, q, w + 3.4, INK, 1.0);
    bar_in(arr, p, q, w, cols);
}

/// The same without its ink.
pub(super) fn bar_in(arr: &mut Pix, p: P2, q: P2, w: f64, cols: [V3; 3]) {
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    // which side looks up (or left, when it stands upright)
    let up = if dx.abs() > 0.35 * dy.abs() {
        dx.signum()
    } else {
        -dy.signum()
    };
    along(p, q, w, |x, y, _, s| {
        let s = s * up;
        let col = if s > 0.45 {
            cols[2]
        } else if s > -0.3 {
            cols[1]
        } else {
            cols[0]
        };
        put(arr, x, y, col, 1.0);
    });
}

/// A chain of round bars through `pts`, one skin of ink round all of them.
pub(super) fn tube(arr: &mut Pix, pts: &[P2], w: f64, cols: [V3; 3]) {
    for s in pts.windows(2) {
        line(arr, s[0], s[1], w + 3.4, INK, 1.0);
    }
    for s in pts.windows(2) {
        bar_in(arr, s[0], s[1], w, cols);
    }
}

// ------------------------------------------------------------------ water

/// A chunk of foam: `w` by `h` pixels, whole pixels.
fn chunk(arr: &mut Pix, c: P2, w: f64, h: f64) {
    let (x0, y0) = ((c.0 - w / 2.0).round() as i64, (c.1 - h / 2.0).round() as i64);
    for y in y0..y0 + h.round().max(1.0) as i64 {
        for x in x0..x0 + w.round().max(1.0) as i64 {
            put(arr, x, y, FOAM, 1.0);
        }
    }
}

/// A lobe of foam.
fn lobe(arr: &mut Pix, c: P2, r: f64) {
    oval(arr, c, r, r, FOAM, 1.0);
    // its shade below
    round(c, r, r, |x, y, d| {
        let low = (y as f64 + 0.5 - c.1) / r;
        if low > 0.35 && d > 0.45 {
            put(arr, x, y, WATER[2], 1.0);
        }
    });
}

/// One drop of `r` pixels.
pub(super) fn drop(arr: &mut Pix, c: P2, r: f64) {
    let c = (c.0.round() + 0.5, c.1.round() + 0.5);
    if r < 0.9 {
        return;
    }
    oval(arr, c, r + 1.2, r + 1.2, INK, 1.0);
    oval(arr, c, r, r, WATER[1], 1.0);
    if r > 1.6 {
        oval(arr, (c.0 - 0.3 * r, c.1 - 0.35 * r), 0.5 * r, 0.5 * r, FOAM, 1.0);
    }
}

/// Drops thrown up from the floor point `at` (`h0` high) `age` seconds ago: `n` of them, up to `reach` units far, `up`
/// units high, on the floor again after `life` seconds. `way`: only that way (radians in the ring frame), else all round.
#[allow(clippy::too_many_arguments)]
pub(super) fn drops(
    arr: &mut Pix,
    cam: &Cam,
    at: W2,
    h0: f64,
    age: f64,
    life: f64,
    n: usize,
    reach: f64,
    up: f64,
    way: Option<f64>,
    seed: u64,
) {
    if !(0.0..life).contains(&age) {
        return;
    }
    for i in 0..n {
        let s = seed.wrapping_mul(31).wrapping_add(i as u64 * 7);
        let end = life * (0.7 + 0.3 * rnd(s, 1));
        let u = age / end;
        if u >= 1.0 {
            continue;
        }
        let g = match way {
            Some(th) => th + 0.75 * (rnd(s, 2) - 0.5),
            None => (i as f64 + 0.8 * rnd(s, 2)) / n as f64 * TAU,
        };
        let far = reach * (0.45 + 0.55 * rnd(s, 3)) * u;
        let h = h0 * (1.0 - u * u) + 4.0 * up * (0.55 + 0.45 * rnd(s, 4)) * u * (1.0 - u);
        let d = dirv(g);
        let c = px(cam, [at[0] + d[0] * far, at[1] + d[1] * far], h);
        drop(arr, c, 2.6 * (1.0 - 0.35 * u) + 0.5 * rnd(s, 5));
    }
}

/// A crown of water standing on the oval `rx` by `ry` at `c`: a wall that runs up into `n` tongues with a drop on each, `h`
/// pixels high; `front`: the near half, seen from outside, else the far one, seen from inside.
#[allow(clippy::too_many_arguments)]
pub(super) fn crown(arr: &mut Pix, c: P2, rx: f64, ry: f64, h: f64, n: usize, front: bool, turn: f64) {
    if h < 2.0 {
        return;
    }
    // how high it stands at an angle: round valleys, pointed tongues
    let high = |a: f64| {
        let x = (a + turn).rem_euclid(TAU) / TAU * n as f64;
        let v = 1.0 - (2.0 * x.fract() - 1.0).abs();
        let tall = 0.7 + 0.5 * rnd(x as u64 + 3, 9);
        h * (0.3 + 0.7 * tall * v * v)
    };
    let at = |a: f64, z: f64| {
        let wide = 1.0 + 0.3 * z / rx.max(6.0);
        (c.0 + rx * wide * dmath::cos(a), c.1 + ry * wide * dmath::sin(a) - z)
    };
    let from = if front { 0.0 } else { PI };
    let m = 8 * n;
    let arc = |z: &dyn Fn(f64) -> f64| -> Vec<P2> {
        (0..=m)
            .map(|i| from + PI * i as f64 / m as f64)
            .map(|a| at(a, z(a)))
            .collect()
    };
    let top = arc(&high);
    let mut wall = arc(&|_| 0.0);
    wall.extend(top.iter().rev());
    edge(arr, &wall, 3.0, INK, 1.0);
    fill(arr, &wall, if front { WATER[1] } else { WATER[0] }, 1.0);
    // foam along its edge
    for q in top.windows(2) {
        line(
            arr,
            q[0],
            q[1],
            if front { 2.4 } else { 1.6 },
            if front { FOAM } else { WATER[2] },
            1.0,
        );
    }
    for i in 0..n {
        let a = (i as f64 + 0.5) / n as f64 * TAU - turn;
        if ((a - from).rem_euclid(TAU) < PI) && h > 7.0 {
            let z = high(a);
            let r = (0.09 * h).clamp(1.6, 3.4);
            let q = at(a, z + 1.5 * r);
            oval(arr, q, r + 1.4, r + 1.4, INK, 1.0);
            oval(arr, q, r, r, FOAM, 1.0);
            if front {
                // the light runs up the tongue
                line(arr, at(a - 0.05, 0.25 * z), at(a - 0.02, 0.75 * z), 1.6, WATER[2], 1.0);
            }
        }
    }
}

/// A column of water from `foot` on the picture up to `top` (its y), `w` pixels wide at time `t`, with its crown at the foot
/// and its head of foam. `head`: false where something sits in its top (the head is drawn over that, by
/// [`column_head`]).
pub(super) fn column(arr: &mut Pix, foot: P2, top: f64, w: f64, t: f64, head: bool) {
    let h = foot.1 - top;
    if h < 2.0 || w < 4.0 {
        return;
    }
    let (rx, ry) = (0.9 * w, 0.72 * w);
    // where it comes out: a boil of foam
    oval(arr, foot, rx + 2.0, ry + 2.0, INK, 1.0);
    oval(arr, foot, rx, ry, WATER[1], 1.0);
    oval(arr, (foot.0, foot.1 - 1.0), 0.78 * rx, 0.72 * ry, FOAM, 1.0);
    crown(arr, foot, rx, ry, 0.5 * w, 6, false, t * 3.0);
    let half = |y: f64| {
        let v = (y - top) / h;
        // wide at the foot and at the head, and alive
        let k = 1.0 + 0.22 * (v - 0.8).max(0.0) * 5.0 * (v - 0.8).max(0.0) * 5.0 + 0.12 * (0.2 - v).max(0.0) * 5.0;
        0.5 * w * k + 0.9 * dmath::sin(0.16 * y + 26.0 * t)
    };
    let sway = |y: f64| 1.1 * dmath::sin(0.07 * y + 15.0 * t);
    for y in top.floor() as i64..=foot.1.ceil() as i64 {
        let yf = y as f64 + 0.5;
        let (hw, x0) = (half(yf), foot.0 + sway(yf));
        for x in (x0 - hw - 2.0).round() as i64..=(x0 + hw + 1.0).round() as i64 {
            let s = (x as f64 + 0.5 - x0) / hw;
            let col = if s.abs() > 1.0 {
                INK
            } else if s < -0.52 {
                WATER[0]
            } else if s > 0.52 {
                WATER[2]
            } else {
                WATER[1]
            };
            put(arr, x, y, col, 1.0);
        }
    }
    // foam climbs it
    let n = (h / 11.0).ceil() as i64 + 1;
    for i in 0..n {
        let v = ((i as f64 + 0.5 * rnd(i as u64, 4)) / n as f64 - 2.6 * t).rem_euclid(1.0);
        let y = top + v * h;
        if y < top + 5.0 || y > foot.1 - 7.0 {
            continue;
        }
        let s = [-0.3, 0.25, -0.05, 0.4][i as usize % 4];
        chunk(arr, (foot.0 + sway(y) + s * w * 0.72, y), 4.0, 10.0);
    }
    crown(arr, (foot.0, foot.1 + 1.0), rx, ry, 0.42 * w, 6, true, t * 3.0);
    if head {
        column_head(arr, (foot.0 + sway(top), top), w, t, 0);
    }
}

/// The head of a column with its middle at `c`: five lobes of foam. `part`: 0 all of it, 1 only its near lip (over what sits
/// in it).
pub(super) fn column_head(arr: &mut Pix, c: P2, w: f64, t: f64, part: u32) {
    let k = w / 26.0;
    let lobes = [
        (-19.0, 1.0, 7.0),
        (-9.5, -4.0, 8.5),
        (0.0, -6.0, 9.5),
        (9.5, -4.0, 8.5),
        (19.0, 1.0, 7.0),
    ];
    let near = [(-14.0, 5.0, 6.5), (-3.0, 7.0, 7.5), (8.0, 6.5, 7.0), (17.0, 4.0, 5.5)];
    let list: &[(f64, f64, f64)] = if part == 1 { &near } else { &lobes };
    let at = |i: usize, (x, y, r): (f64, f64, f64)| {
        let b = 1.0 + 0.16 * dmath::sin(19.0 * t + 1.9 * i as f64);
        ((c.0 + x * k, c.1 + (y + 1.5 * (b - 1.0) * 10.0) * k), r * k * b)
    };
    for (i, &l) in list.iter().enumerate() {
        let (p, r) = at(i, l);
        oval(arr, p, r + 1.7, r + 1.7, INK, 1.0);
    }
    for (i, &l) in list.iter().enumerate() {
        let (p, r) = at(i, l);
        lobe(arr, p, r);
    }
}

/// A jet of water from `a` to `b` on the picture, `w` pixels thick, its head at `u` of the way (over 1: its tail runs after
/// it, and at 2 it is gone).
pub(super) fn jet(arr: &mut Pix, a: P2, b: P2, w: f64, u: f64, t: f64) {
    let (from, to) = ((u - 1.0).clamp(0.0, 1.0), u.clamp(0.0, 1.0));
    if to - from < 0.02 {
        return;
    }
    let l = dist(a, b).max(1.0);
    // it hangs a little
    let at = |v: f64| {
        let p = lerp_p(a, b, v);
        (p.0, p.1 - 0.16 * l * v * (1.0 - v))
    };
    let n = 7;
    let pts: Vec<P2> = (0..=n).map(|i| at(lerp(from, to, i as f64 / n as f64))).collect();
    let thick = |i: usize| w * (0.72 + 0.4 * i as f64 / n as f64);
    for (i, s) in pts.windows(2).enumerate() {
        line(arr, s[0], s[1], thick(i) + 4.0, INK, 1.0);
    }
    oval(arr, pts[n], 0.72 * w + 2.0, 0.72 * w + 2.0, INK, 1.0);
    for (i, s) in pts.windows(2).enumerate() {
        bar_in(arr, s[0], s[1], thick(i), WATER);
    }
    // foam runs along it
    let m = (l / 13.0).ceil() as i64;
    for i in 0..m {
        let v = ((i as f64 + 0.3) / m as f64 + 3.4 * t).rem_euclid(1.0);
        if v > from + 0.04 && v < to - 0.04 {
            let p = at(v);
            oval(arr, (p.0, p.1 + 0.12 * w), 0.3 * w + 0.6, 0.24 * w + 0.6, FOAM, 1.0);
        }
    }
    if u < 1.35 {
        lobe(arr, pts[n], 0.72 * w);
    }
}

/// A puddle: a hard-edged pool round `at`, `r` units wide, with a light rim above, ink below, and one glint that changes
/// sides on every beat (`tick`).
pub(super) fn puddle(arr: &mut Pix, cam: &Cam, at: W2, r: f64, tick: i64, seed: u64) {
    if r < 0.05 {
        return;
    }
    let shape = |k: f64, dy: f64| -> Vec<P2> {
        (0..22)
            .map(|i| {
                let a = i as f64 / 22.0 * TAU;
                let q = r
                    * k
                    * (0.82
                        + 0.13 * dmath::sin(2.0 * a + seed as f64)
                        + 0.09 * dmath::sin(3.0 * a + 2.3 * seed as f64));
                let d = dirv(a);
                let p = px(cam, [at[0] + d[0] * q, at[1] + d[1] * q], 0.0);
                (p.0, p.1 + dy)
            })
            .collect()
    };
    let body = shape(1.0, 0.0);
    edge(arr, &shape(1.0, -1.5), 3.2, WATER[2], 1.0);
    edge(arr, &shape(1.0, 0.8), 3.0, INK, 1.0);
    fill(arr, &body, WATER[1], 1.0);
    fill(arr, &shape(0.72, 2.0), WATER[0], 1.0);
    fill(arr, &shape(0.66, -0.5), WATER[1], 1.0);
    let c = px(cam, at, 0.0);
    let w = r * ppu(cam, at, 0.0);
    let side = if tick.rem_euclid(2) == 0 { -0.42 } else { 0.3 };
    chunk(arr, (c.0 + side * w, c.1 - 0.42 * w), 9.0, 2.0);
    chunk(arr, (c.0 + side * w + 8.0, c.1 - 0.42 * w + 3.0), 3.0, 2.0);
}

// ------------------------------------------------------------------ steel

/// A flange on the floor: a steel ring with four bolts, `r` units, with a black hole; it lifts by `up` pixels.
pub(super) fn flange(arr: &mut Pix, cam: &Cam, at: W2, r: f64, up: f64) {
    let c = px(cam, at, 0.04);
    let c = (c.0.round(), (c.1 - up).round());
    let k = ppu(cam, at, 0.0);
    let (rx, ry) = (r * k, 0.86 * r * k);
    oval(arr, (c.0, c.1 - 1.4), rx + 2.2, ry + 2.2, STEEL[2], 1.0);
    oval(arr, (c.0, c.1 + 1.5), rx + 2.0, ry + 2.6, INK, 1.0);
    oval(arr, (c.0, c.1 + 2.0), rx, ry, STEEL[0], 1.0);
    oval(arr, c, rx, ry, STEEL[1], 1.0);
    round(c, rx, ry, |x, y, d| {
        if d > 0.72 && ((x as f64 - c.0) * 0.5 + (y as f64 - c.1) * 0.86) < -0.2 * ry {
            put(arr, x, y, STEEL[2], 1.0);
        }
    });
    for i in 0..4 {
        let a = PI / 4.0 + f64::from(i) * PI / 2.0;
        chunk_of(
            arr,
            (c.0 + 0.78 * rx * dmath::cos(a), c.1 + 0.78 * ry * dmath::sin(a)),
            2.0,
            STEEL[0],
        );
    }
    oval(arr, c, 0.52 * rx, 0.52 * ry, INK, 1.0);
}

fn chunk_of(arr: &mut Pix, c: P2, w: f64, col: V3) {
    let (x0, y0) = ((c.0 - w / 2.0).round() as i64, (c.1 - w / 2.0).round() as i64);
    for y in y0..y0 + w as i64 {
        for x in x0..x0 + w as i64 {
            put(arr, x, y, col, 1.0);
        }
    }
}

/// How high a leak's mouth is, how far out from its middle, and how thick its pipe (units, units, pixels).
pub(super) const MOUTH: (f64, f64) = (0.42, 0.3);
const STUB: f64 = 9.0;

/// A leak: its flange, and a bent stub of pipe whose mouth looks along `th` (ring frame), out of the floor by `out` (0 to 1).
/// `up`: how far it jumps before it blows (pixels).
pub(super) fn leak(arr: &mut Pix, cam: &Cam, at: W2, th: f64, out: f64, up: f64) {
    if out <= 0.02 {
        return;
    }
    flange(arr, cam, at, 0.33 * (0.5 + 0.5 * out), 0.3 * up);
    let lift = |p: P2| (p.0, p.1 - up);
    let foot = lift(px(cam, at, 0.02));
    let bend = lift(px(cam, at, MOUTH.0 * out));
    let mouth = lift(px(cam, step_from(at, th, MOUTH.1 * out, 0.0), MOUTH.0 * out));
    let away = mouth.1 < bend.1 - 1.0;
    if away {
        // it looks away from us: its mouth is behind it
        rim(arr, mouth, STUB, true);
    }
    tube(arr, &[foot, bend, mouth], STUB, STEEL);
    line(
        arr,
        (foot.0 - 5.0, foot.1 + 1.0),
        (foot.0 + 5.0, foot.1 + 1.0),
        1.6,
        INK,
        1.0,
    );
    if !away {
        rim(arr, mouth, STUB, false);
    }
}

/// The mouth of a pipe.
fn rim(arr: &mut Pix, c: P2, w: f64, back: bool) {
    let r = 0.62 * w;
    oval(arr, c, r + 1.7, r + 1.7, INK, 1.0);
    oval(arr, c, r, r, STEEL[2], 1.0);
    if !back {
        oval(arr, c, 0.6 * r, 0.6 * r, INK, 1.0);
    }
}

/// A steel screw thread from the floor point `at` up to `h` units, `w` pixels wide, turned by `turn` (radians): what a screw
/// stands on.
pub(super) fn thread(arr: &mut Pix, cam: &Cam, at: W2, h: f64, w: f64, turn: f64) {
    if h < 0.03 {
        return;
    }
    let (foot, top) = (px(cam, at, 0.0), px(cam, at, h));
    let hw = w / 2.0;
    let dip = |s: f64| 0.3 * hw * (1.0 - s * s).max(0.0).sqrt();
    for x in (foot.0 - hw - 2.0).round() as i64..=(foot.0 + hw + 1.0).round() as i64 {
        let s = (x as f64 + 0.5 - foot.0) / hw;
        let (y0, y1) = (top.1 - 2.0, foot.1 + dip(s.clamp(-1.0, 1.0)) + 1.0);
        for y in y0.round() as i64..=y1.round() as i64 {
            if s.abs() > 1.0 || y as f64 > y1 - 1.2 {
                put(arr, x, y, INK, 1.0);
                continue;
            }
            // the thread runs round it
            let v = (y as f64 - foot.1 + 3.4 * s - dip(s)) / 7.0 + turn / TAU;
            let g = v.rem_euclid(1.0);
            let col = if g < 0.2 {
                INK
            } else if g < 0.5 {
                if s < 0.1 { STEEL[2] } else { STEEL[1] }
            } else if s > 0.55 {
                STEEL[0]
            } else {
                mix(STEEL[0], STEEL[1], 0.5)
            };
            put(arr, x, y, col, 1.0);
        }
    }
}

// ------------------------------------------------------------------ the duck, the fish

/// The rubber duck, facing right: ink, dark, body, light, bill, white, eye.
const DUCK_ART: [&str; 20] = [
    "........OOOOOO..........",
    "......OOYYYYYYOO........",
    ".....OYYYWWYYYYYO.......",
    ".....OYYWWYYYYYYYO......",
    "....OYYYYYYYYOOYYO......",
    "....OYYYYYYYYEOYYOOOO...",
    "....OYYYYYYYYOOYYBBBBO..",
    "....ODYYYYYYYYYYBBBBBBO.",
    ".....ODYYYYYYYYYYBBBOO..",
    ".OO...ODDYYYYYYYYOOO....",
    ".OYO...ODYYYYYYOO.......",
    ".OYYOOOYYYYYYYYYYO......",
    ".OYYYYYYYWWWYYYYYYO.....",
    ".OYYYYYDYYYWWYYYYYYO....",
    ".ODYYYYDYYYYYYDYYYYO....",
    "..ODYYYYDDYYYDYYYYYO....",
    "..ODDYYYYYDDDYYYYYDO....",
    "...ODDDYYYYYYYYYDDO.....",
    "....OODDDDDDDDDDOO......",
    "......OOOOOOOOOO........",
];

/// The goldfish, facing right.
const FISH_ART: [&str; 10] = [
    "OO.....OOOO.....",
    "OFO..OOFFFFOO...",
    "OFFOOFFLLFFFFO..",
    ".OFFFFFFFFFOEFO.",
    ".OFFDFFFFFFFFFFO",
    ".OFFFFDFFDFFFFO.",
    "OFFOODFFDFFFOO..",
    "OFO..OODDDOO....",
    "OO.....OFO......",
    "........O.......",
];

fn art(arr: &mut Pix, rows: &[&str], c: P2, k: P2, left: bool, th: f64, tone: &dyn Fn(u8) -> Option<V3>) {
    let (w, h) = (rows[0].len() as f64, rows.len() as f64);
    let (sw, sh) = (w * k.0, h * k.1);
    if sw < 1.0 || sh < 1.0 {
        return;
    }
    let turned = th.abs() > 1e-3;
    let c = if turned {
        c
    } else {
        ((c.0 - sw / 2.0).round() + sw / 2.0, (c.1 - sh / 2.0).round() + sh / 2.0)
    };
    let (co, si) = (dmath::cos(th), dmath::sin(th));
    let r = if turned { 0.5 * dmath::hypot(sw, sh) } else { 0.0 };
    let (hx, hy) = if turned { (r, r) } else { (sw / 2.0, sh / 2.0) };
    for y in (c.1 - hy).floor() as i64..=(c.1 + hy).ceil() as i64 {
        for x in (c.0 - hx).floor() as i64..=(c.0 + hx).ceil() as i64 {
            let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
            let (u, v) = (dx * co + dy * si, -dx * si + dy * co);
            let u = if left { -u } else { u };
            let (i, j) = (((u + sw / 2.0) / k.0).floor(), ((v + sh / 2.0) / k.1).floor());
            if i < 0.0 || j < 0.0 || i >= w || j >= h {
                continue;
            }
            if let Some(col) = tone(rows[j as usize].as_bytes()[i as usize]) {
                put(arr, x, y, col, 1.0);
            }
        }
    }
}

/// The duck with the middle of its waterline at `c`, `k` times its size (24 px), tilted by `th`.
pub(super) fn duck(arr: &mut Pix, c: P2, k: f64, left: bool, th: f64) {
    let mid = (c.0, c.1 - 7.0 * k);
    art(arr, &DUCK_ART, mid, (k, k), left, th, &|l| match l {
        b'O' => Some(INK),
        b'D' => Some(DUCK[0]),
        b'Y' => Some(DUCK[1]),
        b'W' => Some(DUCK[2]),
        b'B' => Some(BILL),
        b'E' => Some(WHITE),
        _ => None,
    });
}

/// The goldfish with its middle at `c`.
pub(super) fn fish(arr: &mut Pix, c: P2, k: f64, left: bool, th: f64) {
    art(arr, &FISH_ART, c, (k, k), left, th, &|l| match l {
        b'O' => Some(INK),
        b'D' => Some(FISH[0]),
        b'F' => Some(FISH[1]),
        b'L' => Some(FISH[2]),
        b'E' => Some(WHITE),
        _ => None,
    });
}

// ------------------------------------------------------------------ what it thinks (it never says a word)

/// Good as new, it thinks: a glint with its middle at `c`, its rays `r` long, `age` seconds old of `life`.
pub(super) fn gleam(arr: &mut Pix, c: P2, r: f64, age: f64, life: f64) {
    if !(0.0..life).contains(&age) {
        return;
    }
    let k = pop((age / 0.1).min(1.0)) * (1.0 - ss(0.55 * life, life, age));
    let th = 0.5 * ss(0.0, life, age);
    for (q, r, a0) in [(c, r, 0.0), ((c.0 + 0.62 * r, c.1 - 0.5 * r), 0.42 * r, 0.6)] {
        let pts: Vec<P2> = (0..8)
            .map(|i| {
                let a = a0 + th + f64::from(i) * PI / 4.0;
                let l = k * if i % 2 == 0 { r } else { 0.24 * r };
                (q.0 + l * dmath::cos(a), q.1 + l * dmath::sin(a))
            })
            .collect();
        if k * r > 3.0 {
            edge(arr, &pts, 3.0, INK, 1.0);
            fill(arr, &pts, WHITE, 1.0);
        }
    }
}

/// Three short strokes fanned out from `c` round the way `th` on the picture: it starts, or the duck quacks.
pub(super) fn strokes(arr: &mut Pix, c: P2, th: f64, r: f64, age: f64, life: f64) {
    if !(0.0..life).contains(&age) {
        return;
    }
    let far = r * pop((age / 0.1).min(1.0));
    let near = r * (0.35 + 0.65 * ss(0.4 * life, life, age));
    if far < near + 1.0 {
        return;
    }
    for (w, col) in [(6.4, INK), (3.0, WHITE)] {
        for i in [-1.0, 0.0, 1.0] {
            let a = th + 0.62 * i;
            let at = |d: f64| (c.0 + d * dmath::cos(a), c.1 + d * dmath::sin(a));
            line(arr, at(near), at(far), w, col, 1.0);
        }
    }
}

/// The duck (as [`duck`] draws it, upright) quacks, `age` seconds ago: strokes from its bill.
pub(super) fn quack(arr: &mut Pix, c: P2, k: f64, left: bool, age: f64) {
    let (x, th) = if left { (-9.0, PI) } else { (9.0, 0.0) };
    strokes(arr, (c.0 + x * k, c.1 - 11.0 * k), th, 14.0, age, 0.5);
}
