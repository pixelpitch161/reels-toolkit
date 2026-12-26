//! What the Bass Oboe's pictures are made of: the hands and the dial of a clock, a long white beard, a birthday cake with its candles, a
//! striped hat, and a giant hourglass.

use bf_picture::dive::air::Panes;

use super::super::prelude::*;

/// Its own two colours, and their light and dark.
pub const OLD_GOLD: V3 = [214.0, 158.0, 40.0];
pub const DARK_GOLD: V3 = [138.0, 92.0, 22.0];
pub const LIGHT_GOLD: V3 = [255.0, 224.0, 132.0];
/// Gold and hair painted on the floor, where the lamps of the stage make everything brighter.
const PAINTED_GOLD: V3 = [190.0, 132.0, 26.0];
const LAID_HAIR: V3 = [184.0, 186.0, 200.0];
const LAID_GREY: V3 = [74.0, 80.0, 116.0];
pub const MIDNIGHT: V3 = [36.0, 53.0, 122.0];
pub const HAIR: V3 = [246.0, 246.0, 252.0];
pub const GREY: V3 = [150.0, 158.0, 192.0];
pub const PINK: V3 = [255.0, 142.0, 184.0];
pub const CREAM: V3 = [255.0, 246.0, 232.0];
pub const CHERRY: V3 = [214.0, 30.0, 56.0];
const SAND: V3 = [246.0, 200.0, 96.0];

// ---- the clock

/// The twelve golden blocks of a dial round `mid` and its rim, `k` (0 to 1) of them there, one after the other from twelve on, `lit` how
/// bright they glow. Twelve is toward the wall.
pub fn dial(fx: &mut Fx, mid: (f64, f64), k: f64, lit: f64, fade: f64) {
    const R: f64 = 238.0;
    if k <= 0.0 || fade <= 0.0 {
        return;
    }
    let grown = eo(k);
    {
        let mut pen = fx.floor();
        pen.disc(mid, (R + 30.0) * grown, MIDNIGHT, 0.62 * fade);
        pen.ring(mid, (R + 30.0) * grown, 13.0, INK, fade);
        pen.ring(mid, (R + 30.0) * grown, 7.0, OLD_GOLD, fade);
    }
    for i in 0..12 {
        let there = seg(13.0 * k, f64::from(i), f64::from(i) + 1.6) * fade;
        if there <= 0.0 {
            continue;
        }
        let way = dmath::TAU * f64::from(i) / 12.0 - dmath::PI / 2.0;
        // (the quarters are bigger, and twelve the biggest)
        let (long, wide) = match i {
            0 => (46.0, 34.0),
            3 | 6 | 9 => (40.0, 24.0),
            _ => (28.0, 17.0),
        };
        let block = |by: f64| {
            let (c, l, w) = (
                polar(mid, way, R - 6.0),
                0.5 * long * there + by,
                0.5 * wide * there + by,
            );
            let side = way + dmath::PI / 2.0;
            [(-l, -w), (l, -w), (l, w), (-l, w)].map(|(a, b)| polar(polar(c, way, a), side, b))
        };
        let mut pen = fx.floor();
        pen.poly(&block(4.0), INK, 1.0);
        pen.poly(&block(0.0), PAINTED_GOLD, 1.0);
        let at = polar(mid, way, R - 6.0);
        fx.light().disc(at, 0.9 * long, OLD_GOLD, 0.16 * lit * there);
    }
}

/// A golden clock hand as thick as a beam, from beside `mid` at angle `way` over the floor, `end` long, at height `h`: a bar that ends
/// in a big leaf, `wide` at its shoulders (half of it). No ring in it: two of them side by side would look like eyes.
pub fn hand(fx: &mut Fx, mid: (f64, f64), way: f64, end: f64, wide: f64, h: f64) {
    const THICK: f64 = 24.0;
    if end < 40.0 {
        return;
    }
    let on = |(a, b): (f64, f64), h: f64| up(polar(polar(mid, way, a), way + dmath::PI / 2.0, b), h);
    // (behind whoever it pushes)
    let at = behind(on((0.55 * end, 0.0), h), 26.0);
    // one half of its edge, from the hub to its point
    let c = end - 92.0;
    let half = [
        (24.0, 10.0),
        (c, 14.0),
        (c + 6.0, 0.72 * wide),
        (c + 20.0, wide),
        (c + 38.0, 0.92 * wide),
        (end - 24.0, 0.42 * wide),
    ];
    let half: Vec<(f64, f64)> = half.into_iter().map(|(a, w)| (a.max(24.0), w)).collect();
    let mut edge = half.clone();
    edge.push((end, 0.0));
    edge.extend(half.iter().rev().map(|&(a, w)| (a, -w)));
    let mut t = Tool::new(Place::level(at, 0.0));
    for i in 0..edge.len() {
        let (p, q) = (edge[i], edge[(i + 1) % edge.len()]);
        t.side(&[on(p, h), on(q, h), on(q, h - THICK), on(p, h - THICK)], DARK_GOLD);
    }
    t.side(&edge.iter().map(|&p| on(p, h)).collect::<Vec<_>>(), OLD_GOLD)
        .metal();
    // (a ridge along its whole length, so that it is one thing)
    let ridge = [
        (28.0, -4.0),
        (c + 16.0, -5.0),
        (end - 14.0, 0.0),
        (c + 16.0, 5.0),
        (28.0, 4.0),
    ];
    t.side(&ridge.map(|(a, w)| on((a.max(28.0), w), h + 0.5)), LIGHT_GOLD)
        .flat();
    fx.tool(t);
}

// ---- the beard

/// `pts` with its corners cut round.
fn rounded(pts: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut line = pts.to_vec();
    for _ in 0..2 {
        if line.len() < 3 {
            break;
        }
        let mut new = vec![line[0]];
        for w in line.windows(2) {
            new.push(along(w[0], w[1], 0.25));
            new.push(along(w[0], w[1], 0.75));
        }
        new.push(line[line.len() - 1]);
        line = new;
    }
    line
}

/// How long the line through `pts` is.
pub fn length(pts: &[(f64, f64)]) -> f64 {
    pts.windows(2).map(|w| dist(w[0], w[1])).sum()
}

/// A long white beard on the floor along `pts`, the first `long` floor units of it, `wide` across: its edges are locks, and two grey waves
/// run through it. Pulled `taut` (0 to 1) it is narrow and straight.
pub fn beard(fx: &mut Fx, pts: &[(f64, f64)], long: f64, wide: f64, taut: f64, b: f64) {
    let line = rounded(pts);
    let whole = length(&line);
    let long = long.min(whole);
    if long < 8.0 {
        return;
    }
    let n = (long / 9.0).ceil() as usize;
    // (the middle of it, its way there and half its width: it gets narrow at its tip)
    let spots: Vec<((f64, f64), f64, f64)> = (0..=n)
        .map(|i| {
            let d = long * i as f64 / n as f64;
            let (p, way) = along_path(&line, d / whole.max(1.0));
            let tip = seg(long - d, 0.0, 80.0);
            let half = 0.5 * wide * (0.30 + 0.70 * eo(tip)) * (1.0 - 0.42 * taut);
            let sways = (1.0 - taut) * 5.0 * wave(d / 210.0 + 0.12 * b) * seg(d, 20.0, 120.0);
            (polar(p, way + dmath::PI / 2.0, sways), way, half)
        })
        .collect();
    // locks along both edges, combed toward its tip: they end in points, as hair does
    let lock = |i: usize, side: f64, more: f64, dy: f64| -> [(f64, f64); 4] {
        let ((x, y), way, half) = spots[i];
        let point = |on: f64, out: f64| {
            let p = polar((x, y + dy), way, on);
            polar(p, way + side * dmath::PI / 2.0, out)
        };
        let far = 1.24 + 0.1 * wave(0.37 * i as f64 + 0.2 * side);
        [
            point(-15.0 - more, 0.3 * half),
            point(-9.0 - more, 0.96 * half + more),
            point(25.0 + 1.6 * more, far * half + more),
            point(13.0 + more, 0.3 * half),
        ]
    };
    let mut pen = fx.floor();
    for (more, dy, col) in [(8.0, 1.0, INK), (0.0, 3.0, LAID_GREY), (-2.0, -2.0, LAID_HAIR)] {
        for (i, &((x, y), _, half)) in spots.iter().enumerate() {
            pen.disc((x, y + dy), (0.86 * half + more).max(2.0), col, 1.0);
            for (side, at) in [(-1.0, 0), (1.0, 2)] {
                if i % 4 == at && i + 2 < spots.len() {
                    pen.poly(&lock(i, side, more, dy), col, 1.0);
                }
            }
        }
    }
    // dark strands run along it, in long strokes
    for (row, off) in [-0.56, -0.2, 0.18, 0.54].into_iter().enumerate() {
        let strand = |i: usize| {
            let ((x, y), way, half) = spots[i];
            let a = off * half + 0.1 * half * wave(i as f64 / 11.0 + 0.3 * row as f64);
            polar((x, y - 1.0), way + dmath::PI / 2.0, a)
        };
        for i in 1..spots.len().saturating_sub(2) {
            let u = (i + 4 * row) % 9;
            if u < 6 {
                let w = if u == 0 || u == 5 { 3.0 } else { 5.0 };
                pen.line(strand(i), strand(i + 1), w, LAID_GREY, 1.0);
            }
        }
    }
}

/// Where it grows: on the front of the ball round `at`, `r` in radius: a moustache and the thick white hair under it, down to the floor
/// `drop` below its middle and `aside` to the right there. `k` (0 to 1) of it is there.
#[allow(clippy::too_many_arguments)]
pub fn chin(fx: &mut Fx, at: P3, r: f64, roll: f64, k: f64, drop: f64, aside: f64, b: f64) {
    if k < 0.05 {
        return;
    }
    // (low on the ball: the instrument in it has to be seen for as long as it wears it)
    let low = 0.26 * r;
    let mut t = Tool::new(Place::facing(
        behind(moved(at, (0.0, 0.5 * low, -0.5 * low)), -0.62 * r),
        roll,
    ));
    let foot = -(drop + 0.12 * r - low) * k;
    let sways = 0.05 * r * wave(0.25 * b);
    // the hair: broad at the cheeks, and to a point
    let tip = (aside * k + sways, foot);
    let right = [(0.8, 0.04), (0.84, -0.2), (0.7, -0.5), (0.4, -0.76)].map(|(x, y)| (x * r, y * r));
    let at_y = |y: f64| (0.62 * aside * k + sways) * seg(-y, 0.2 * r, r);
    let side = |s: f64| {
        right.map(|(x, y)| {
            (
                s * x * k + at_y(y),
                lerp(y, foot, seg(-y, 0.6 * r, 1.6 * r)).max(foot) * k,
            )
        })
    };
    let mut edge: Vec<(f64, f64)> = side(1.0).to_vec();
    edge.push((tip.0 + 0.16 * r, tip.1 + 0.06 * r));
    edge.push((tip.0 - 0.16 * r, tip.1 + 0.06 * r));
    edge.extend(side(-1.0).iter().rev());
    // (its edge is all curls)
    for p in &edge {
        t.dot(*p, 0.17 * r * k, HAIR);
    }
    t.slab(&edge, HAIR).flat();
    // four grey waves run down to its point
    for x in [-0.56, -0.2, 0.2, 0.56] {
        let y = |u: f64| lerp(-0.26 * r, 0.86 * foot, u);
        let at = |u: f64, off: f64| (lerp(x * r, tip.0 + 0.3 * x * r, u) + off * r, y(u));
        t.taper(
            &[at(0.0, 0.0), at(0.33, 0.05), at(0.66, -0.05), at(0.95, 0.0)],
            2.6,
            1.8,
            GREY,
        )
        .flat();
    }
    // the moustache, curled up at its ends
    for side in [-1.0, 1.0] {
        let line = [(0.02, 0.0), (0.3, -0.08), (0.62, 0.0), (0.88, 0.27)].map(|(x, y)| (side * x * r * k, y * r));
        t.taper(&line, 0.2 * r * k, 0.07 * r, HAIR);
    }
    fx.tool(t);
}

// ---- the birthday

/// A pink cake on a plate on the page `place`, `size` of its size (1: 120 wide, 90 high with its candles), with `candles` on it. Their
/// flames are `lit` (0 to 1), blown to the right by `wind` (-1 to 1).
pub fn cake(fx: &mut Fx, place: Place, size: f64, candles: u32, lit: f64, wind: f64, b: f64) {
    const SIDE: V3 = [240.0, 108.0, 160.0];
    if size < 0.04 {
        return;
    }
    let mut t = Tool::sized(place, size);
    t.oval((0.0, -2.0), 72.0, 15.0, CREAM);
    // the candles stand behind the cream
    let across = [0.0, 34.0, 34.0][candles.clamp(1, 3) as usize - 1];
    let first = -0.5 * across * f64::from(candles - 1);
    // two layers
    t.slab(&[(-58.0, 2.0), (58.0, 2.0), (58.0, 42.0), (-58.0, 42.0)], SIDE);
    t.oval((0.0, 2.0), 58.0, 12.0, SIDE).flat();
    t.slab(&[(-57.0, 17.0), (57.0, 17.0), (57.0, 24.0), (-57.0, 24.0)], CREAM)
        .flat();
    t.oval((0.0, 43.0), 58.0, 14.0, PINK);
    // cream runs down its edge
    for i in 0..7 {
        let x = -50.0 + 100.0 / 6.0 * f64::from(i);
        let long = [13.0, 22.0, 12.0, 20.0, 14.0, 23.0, 11.0][i as usize];
        let y = 41.0 - 9.0 * (1.0 - (x / 58.0) * (x / 58.0)).max(0.0).sqrt();
        t.rod((x, y + 3.0), (x, y - long + 6.0), 7.6, CREAM).flat();
    }
    t.oval((0.0, 45.0), 50.0, 10.0, mix(PINK, WHITE, 0.35)).flat();
    for x in [-44.0, 44.0] {
        t.dot((x, 46.0), 7.0, CHERRY);
    }
    for i in 0..candles {
        let x = first + across * f64::from(i);
        t.slab(
            &[(x - 7.0, 44.0), (x + 7.0, 44.0), (x + 7.0, 88.0), (x - 7.0, 88.0)],
            WHITE,
        );
        for y in [50.0, 64.0, 78.0] {
            let blue = [70.0, 160.0, 255.0];
            t.slab(
                &[
                    (x - 7.0, y - 3.0),
                    (x + 7.0, y + 2.0),
                    (x + 7.0, y + 8.0),
                    (x - 7.0, y + 3.0),
                ],
                blue,
            )
            .flat();
        }
        t.rod((x, 88.0), (x, 93.0), 1.6, INK).flat();
        if lit > 0.05 {
            let flick = 1.0 + 0.14 * wave(4.3 * b + 0.4 * f64::from(i));
            let (r, lean) = (9.0 * lit, 16.0 * wind);
            let tip = (x + lean, 92.0 + 27.0 * lit * flick);
            t.taper(&[(x, 98.0), (x + 0.4 * lean, 105.0), tip], r, 1.0, FIRE);
            t.taper(
                &[(x, 97.0), (x + 0.4 * lean, 102.0), (x + 0.7 * lean, 98.0 + 13.0 * lit)],
                0.6 * r,
                1.0,
                LIGHT_GOLD,
            )
            .flat();
        }
    }
    fx.tool(t);
    if lit > 0.05 {
        for i in 0..candles {
            let x = first + across * f64::from(i);
            fx.glow(
                place.point((size * x, size * 102.0)),
                26.0 * size,
                [255.0, 190.0, 90.0],
                0.3 * lit,
            );
        }
    }
}

/// A striped party hat with a white bobble, its foot in the middle of the page `place`, `k` of its size (1: 50 wide, 60 high).
pub fn party_hat(fx: &mut Fx, place: Place, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::sized(place, k);
    let half = |y: f64| 27.0 * (1.0 - y / 62.0);
    t.slab(
        &[(-27.0, 0.0), (0.0, -6.0), (27.0, 0.0), (0.0, 62.0)],
        [255.0, 214.0, 60.0],
    );
    for (i, y) in [4.0, 22.0, 40.0].into_iter().enumerate() {
        let col = if i % 2 == 0 {
            [40.0, 150.0, 240.0]
        } else {
            [236.0, 52.0, 92.0]
        };
        let (lo, hi) = (half(y), half(y + 10.0));
        t.slab(&[(-lo, y - 1.0), (lo, y + 5.0), (hi, y + 15.0), (-hi, y + 9.0)], col)
            .flat();
    }
    t.dot((0.0, 62.0), 9.5, WHITE);
    fx.tool(t);
}

/// Cream and sponge thrown out of `at`, `u` (0 to 1) of their way: big soft blots that fall, the most of them `way`.
pub fn blots(fx: &mut Fx, at: P3, way: Option<f64>, far: f64, u: f64, seed: u32) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    for i in 0..11u64 {
        let d = |k: u64| dice(seed, 30 * i + k);
        let step = (i as f64 + d(0)) / 11.0;
        let a = way.map_or(dmath::TAU * step, |w| w + 2.6 * (step - 0.5));
        let out = far * (0.45 + 0.55 * d(1)) * eo(u);
        let foot = polar((at.0, at.1), a, out);
        let h = at.2 * (1.0 - u * u) + 74.0 * (0.4 + d(2)) * bump(u.min(1.0));
        let r = (9.0 + 9.0 * d(3)) * (1.0 - ei(seg(u, 0.75, 1.0)));
        let col = if i % 3 == 0 { PINK } else { CREAM };
        let mut t = Tool::new(Place::facing(up(foot, h.max(0.4 * r)), 0.0));
        t.oval((0.0, 0.0), r, r * lerp(1.0, 0.6, u), col);
        fx.tool(t);
    }
}

/// Cream that sticks to the ball round `at`, `r` in radius, `k` (0 to 1) of it, and runs down slowly as `u` goes on.
pub fn smeared(fx: &mut Fx, at: P3, r: f64, k: f64, u: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(behind(at, -0.75 * r), 0.0));
    let r = r * k.min(1.12);
    t.oval((0.0, 0.08 * r), 0.82 * r, 0.7 * r, CREAM);
    for (i, x) in [-0.62, -0.28, 0.1, 0.46, 0.7].into_iter().enumerate() {
        let long = [0.5, 0.9, 0.66, 1.0, 0.4][i] * (0.35 + 0.65 * u);
        t.rod((x * r, 0.0), (x * r, -long * r), 0.13 * r, CREAM);
    }
    // (one streak of pink across it and a blob below: two blobs side by side would look like eyes)
    t.taper(
        &[
            (-0.6 * r, 0.44 * r),
            (-0.16 * r, 0.3 * r),
            (0.2 * r, 0.06 * r),
            (0.6 * r, 0.02 * r),
        ],
        0.2 * r,
        0.1 * r,
        PINK,
    )
    .flat();
    t.oval((-0.42 * r, -0.12 * r), 0.13 * r, 0.1 * r, PINK).flat();
    fx.tool(t);
}

/// A cherry with its stalk round `at`.
pub fn cherry(fx: &mut Fx, at: P3, r: f64, roll: f64) {
    let mut t = Tool::new(Place::facing(at, roll));
    t.taper(
        &[(0.0, 0.6 * r), (0.2 * r, 1.8 * r), (0.9 * r, 2.5 * r)],
        2.4,
        2.4,
        [70.0, 140.0, 60.0],
    );
    t.dot((0.0, 0.0), r, CHERRY);
    t.oval((-0.32 * r, 0.34 * r), 0.24 * r, 0.18 * r, WHITE).flat();
    fx.tool(t);
}

// ---- the hourglass

/// A giant hourglass on a floor point.
#[derive(Clone, Copy, Debug)]
pub struct Hourglass {
    pub foot: (f64, f64),
    /// How high it is on the page.
    pub high: f64,
    /// How much of it has grown, 0 to 1.
    pub k: f64,
    /// How much sand is in its upper half, 0 to 1, and how much in the lower one.
    pub sand: (f64, f64),
    /// How far the sand's stream has come down from the neck, 0 to 1, from where on it is there.
    pub stream: (f64, f64),
}

/// Half its width where it is widest, and in its neck.
const BULB: f64 = 98.0;
const NECK: f64 = 17.0;
/// How thick its two plates are.
const PLATE: f64 = 20.0;

impl Hourglass {
    /// How high its neck is on the page.
    pub fn neck(&self) -> f64 {
        0.5 * self.high
    }

    /// Half its width at `y` of the page.
    fn half(&self, y: f64) -> f64 {
        let u = ((y - self.neck()) / (0.5 * self.high - PLATE)).abs().min(1.0);
        // (round shoulders and a slim neck)
        NECK + (BULB - NECK) * (1.0 - dmath::pow(1.0 - seg(u, 0.03, 0.72), 2.2)) * (1.0 - 0.1 * seg(u, 0.8, 1.0))
    }

    fn place(&self, nearer: f64) -> Place {
        Place::facing(behind(up(self.foot, 0.0), -nearer), 0.0)
    }

    /// The point of the world at `(x, y)` of its page.
    pub fn point(&self, x: f64, y: f64) -> P3 {
        self.place(0.0).point((x, self.k * y))
    }

    /// The outline of what is inside between `lo` and `hi`, `w` of its width.
    fn inside(&self, lo: f64, hi: f64, w: f64) -> Vec<(f64, f64)> {
        const N: usize = 14;
        let y = |i: usize| lerp(lo, hi, i as f64 / N as f64);
        let right = (0..=N).map(|i| (w * self.half(y(i)), self.k * y(i)));
        let left = (0..=N).rev().map(|i| (-w * self.half(y(i)), self.k * y(i)));
        right.chain(left).collect()
    }

    /// What is behind whoever is in it: its back and the sand.
    pub fn back(&self, fx: &mut Fx) {
        if self.k < 0.05 {
            return;
        }
        let place = self.place(-46.0);
        let mut t = Tool::new(place);
        // the lower plate, and two pillars behind
        t.oval((0.0, 4.0), 116.0, 26.0, DARK_GOLD);
        t.oval((0.0, 12.0), 116.0, 26.0, OLD_GOLD);
        t.oval((0.0, 13.0), 92.0, 18.0, MIDNIGHT).flat();
        for x in [-64.0, 64.0] {
            t.rod((x, 14.0), (x, self.k * (self.high - 12.0)), 6.0, DARK_GOLD);
        }
        fx.tool(t);
        let point = |p: &(f64, f64)| place.point(*p);
        let (low, high) = (PLATE, self.high - PLATE);
        let glass: Vec<P3> = self.inside(low, high, 1.0).iter().map(point).collect();
        fx.panes(
            self.place(-40.0).at,
            Panes {
                edge: Vec::new(),
                panes: vec![(glass, [150.0, 196.0, 240.0], 0.34)],
                glint: 0.0,
            },
        );
        let mut t = Tool::new(self.place(-30.0));
        let (above, below) = self.sand;
        if above > 0.02 {
            let top = self.neck() + 4.0 + above * 0.62 * (0.5 * self.high - PLATE);
            t.slab(&self.inside(self.neck(), top, 0.92), SAND);
            let w = 0.92 * self.half(top);
            t.oval((0.0, self.k * top), w, 0.16 * w, mix(SAND, WHITE, 0.35)).flat();
        }
        if below > 0.02 {
            t.oval((0.0, self.k * (PLATE + 4.0)), 0.8 * BULB, 12.0 + 12.0 * below, SAND);
        }
        fx.tool(t);
        let (from, to) = self.stream;
        if to > from {
            let y = |u: f64| self.k * lerp(self.neck(), PLATE + 6.0, u);
            let mut t = Tool::new(self.place(-20.0));
            t.rod((0.0, y(from)), (0.0, y(to)), 5.0, SAND);
            fx.tool(t);
        }
    }

    /// What is before them: the glass with its light, the frame.
    pub fn front(&self, fx: &mut Fx) {
        if self.k < 0.05 {
            return;
        }
        let place = self.place(74.0);
        let point = |p: &(f64, f64)| place.point(*p);
        let (low, high) = (PLATE, self.high - PLATE);
        let edge: Vec<P3> = self.inside(low, high, 1.0).iter().map(point).collect();
        // light down its left side, and a small one on the right
        let gleam = |lo: f64, hi: f64, a: f64, b: f64| -> Vec<P3> {
            let y = |i: u32| lerp(lo, hi, f64::from(i) / 8.0);
            let on = |i: u32, w: f64| (w * self.half(y(i)), self.k * y(i));
            let up = (0..=8).map(|i| on(i, a));
            up.chain((0..=8).rev().map(|i| on(i, b)))
                .map(|p| place.point(p))
                .collect()
        };
        let n = self.neck();
        let mut panes = vec![(edge.clone(), [190.0, 226.0, 255.0], 0.10)];
        for (lo, hi) in [(low + 0.2 * n, n - 0.2 * n), (n + 0.2 * n, high - 0.14 * n)] {
            panes.push((gleam(lo, hi, -0.86, -0.7), WHITE, 0.72));
            panes.push((gleam(lerp(lo, hi, 0.2), lerp(lo, hi, 0.7), 0.8, 0.88), WHITE, 0.4));
        }
        fx.panes(
            place.at,
            Panes {
                edge,
                panes,
                glint: 0.7,
            },
        );
        // two pillars at its sides, and the upper plate
        let mut t = Tool::new(self.place(80.0));
        for x in [-108.0, 108.0] {
            let y = |u: f64| self.k * lerp(8.0, self.high - 10.0, u);
            t.rod((x, y(0.0)), (x, y(1.0)), 8.0, OLD_GOLD).metal();
            for u in [0.12, 0.5, 0.88] {
                t.dot((x, y(u)), 12.0, OLD_GOLD);
            }
        }
        fx.tool(t);
        self.plate(fx, self.place(84.0), self.k * (self.high - 8.0));
        // the front edge of the lower one
        let mut t = Tool::new(self.place(82.0));
        let arc = |ry: f64, y: f64| {
            (0..=12).map(move |i| {
                let a = dmath::PI * f64::from(i) / 12.0;
                (-118.0 * dmath::cos(a), y - ry * dmath::sin(a))
            })
        };
        let rim: Vec<(f64, f64)> = arc(22.0, 10.0)
            .chain(arc(24.0, -6.0).collect::<Vec<_>>().into_iter().rev())
            .collect();
        for i in 0..12 {
            t.slab(&[rim[i], rim[i + 1], rim[24 - i], rim[25 - i]], OLD_GOLD)
                .metal();
        }
        fx.tool(t);
    }

    /// One of its round plates of brass, its middle at height `y` of the page `place`.
    pub fn plate(&self, fx: &mut Fx, place: Place, y: f64) {
        let mut t = Tool::new(place);
        t.oval((0.0, y - 7.0), 118.0, 24.0, DARK_GOLD);
        t.slab(
            &[(-118.0, y - 7.0), (118.0, y - 7.0), (118.0, y + 7.0), (-118.0, y + 7.0)],
            DARK_GOLD,
        )
        .flat();
        t.oval((0.0, y + 7.0), 118.0, 24.0, OLD_GOLD).metal();
        t.oval((0.0, y + 8.0), 84.0, 15.0, LIGHT_GOLD).flat();
        fx.tool(t);
    }
}

/// The one last grain of sand round `at`: gold, `r` in radius, with a small light of its own.
pub fn grain(fx: &mut Fx, at: P3, r: f64, turn: f64) {
    let mut t = Tool::new(Place::facing(at, turn));
    let pts: Vec<(f64, f64)> = (0..6)
        .map(|i| {
            polar(
                (0.0, 0.0),
                dmath::TAU * f64::from(i) / 6.0,
                r * [1.0, 0.86, 1.05, 0.9, 1.0, 0.84][i as usize],
            )
        })
        .collect();
    t.slab(&pts, LIGHT_GOLD);
    t.slab(&[pts[0], pts[1], pts[2], (0.0, 0.0)], WHITE).flat();
    fx.tool(t);
}
