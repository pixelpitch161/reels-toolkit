//! The five bars of the dream: rose-anodised aluminium on two cords, each as long as its note is low, a tube under its near
//! end and in the tube's mouth the disc that the motor turns: a vibraphone as big as the ring.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;

use super::super::act::Scene;
use super::super::draw::{
    CREAM, INK, LIT, P2, ROSE, W2, WHITE, WOOL, dim, dist, edge, fill, lerp, lerp_p, line, mix, oval, put, px, round,
    spans, spring, ss, star,
};
use super::run::{BARS, Blow, LINE, Run};

/// How long the bars are, in true proportion (180, 147, 139, 131 and 127 pixels), half as wide as this, how thick; where
/// their middles lie along the ring's other axis.
const LONG: [f64; 5] = [5.17, 4.22, 3.99, 3.76, 3.65];
const HALF: f64 = 0.46;
const THICK: f64 = 0.3;
const MID: f64 = -0.35;
/// The cords go through the places that stay still when a bar sounds.
const NODE: f64 = 0.56;
/// The tubes (pixels long, an octave up), how wide, how far before a bar's end they hang.
const TUBE: [f64; 5] = [46.0, 31.0, 28.0, 25.0, 23.0];
const TUBE_R: f64 = 0.215;
const TUBE_AT: f64 = 0.3;
/// How far down in the night they start.
const DEPTH: f64 = 7.5;
/// Aluminium of the tubes: from the light side to the dark one.
const METAL: [V3; 4] = [
    [232.0, 238.0, 252.0],
    [170.0, 182.0, 214.0],
    [112.0, 122.0, 168.0],
    [66.0, 72.0, 120.0],
];
const DEEP: V3 = [18.0, 22.0, 58.0];
const BRASS: [V3; 2] = [[255.0, 224.0, 150.0], [150.0, 104.0, 84.0]];
/// Seconds the light takes along a bar, and down and up its tube.
const ALONG: f64 = 0.15;
const UP: f64 = 0.62;

/// One bar at one moment.
#[derive(Clone, Copy, Debug)]
struct Key {
    i: usize,
    /// How far aside it swings, how high it is, how it is tilted, how far it is bent.
    aside: f64,
    h: f64,
    tilt: f64,
    bend: f64,
    lit: f64,
    hush: f64,
}

/// How strong a blow is: the last two are the ones everybody waited for.
fn weight(b: &Blow) -> f64 {
    match b.note {
        6 => 1.9,
        5 => 1.35,
        _ => 1.0,
    }
}

impl Key {
    fn half(&self) -> f64 {
        0.5 * LONG[self.i]
    }

    /// The point `l` along it (-1 its far end, 1 its near one), `a` across (-1 to 1), at its top (1) or its underside (0).
    fn q(&self, l: f64, a: f64, up: f64) -> (W2, f64) {
        // it bends round the two places where the cords go through
        let bow = -self.bend * dmath::cos(PI * l / (2.0 * NODE));
        (
            [BARS[self.i] + self.aside + a * HALF, MID + l * self.half()],
            self.h + 0.5 * self.tilt * a + bow - (1.0 - up) * THICK,
        )
    }

    fn at(&self, cam: &Cam, l: f64, a: f64, up: f64) -> P2 {
        let (q, h) = self.q(l, a, up);
        px(cam, q, h)
    }

    /// The middle of its tube's mouth.
    fn mouth(&self, cam: &Cam) -> P2 {
        let z = MID + self.half() + TUBE_AT;
        px(cam, [BARS[self.i] + self.aside, z], self.h - 0.12)
    }

    /// Its colours in this light.
    fn hue(&self, c: V3, lit: V3) -> V3 {
        mix(mix(c, [70.0, 56.0, 104.0], 0.5 * self.hush), lit, self.lit)
    }

    fn metal(&self, c: V3) -> V3 {
        mix(mix(c, DEEP, 0.42 * self.hush), WHITE, 0.35 * self.lit)
    }

    /// A strip of its top from `a0` to `a1` across, `l0` to `l1` along.
    fn strip(&self, cam: &Cam, (l0, l1): (f64, f64), (a0, a1): (f64, f64)) -> Vec<P2> {
        let n = if self.bend.abs() > 1e-4 { 8 } else { 1 };
        let run = |a: f64| -> Vec<P2> {
            (0..=n)
                .map(|j| self.at(cam, lerp(l0, l1, j as f64 / n as f64), a, 1.0))
                .collect()
        };
        let mut p = run(a0);
        p.extend(run(a1).into_iter().rev());
        p
    }
}

/// Where the line of the blows crosses bar `i`.
fn hit_at(i: usize) -> f64 {
    (LINE - MID) / (0.5 * LONG[i])
}

impl Run {
    /// How bright bar `i` is at `t`: by itself in the pause, or because it was struck.
    pub(super) fn lit(&self, i: usize, t: f64) -> f64 {
        let mut v = 0.0f64;
        for &(on, _) in self.lights.iter().filter(|l| l.1 == i && l.0 <= t) {
            let off = self
                .blows
                .iter()
                .find(|b| b.bar == i && b.t > on)
                .map_or(self.wake, |b| b.t);
            v = v.max(ss(0.0, 0.4 * self.beat, t - on) * (1.0 - ss(off, off + 0.5 * self.beat, t)));
        }
        for b in self.blows.iter().filter(|b| b.bar == i && b.t <= t) {
            let long = 0.75 * weight(b) * self.beat;
            v = v.max(1.0 - ss(0.05, long, t - b.t));
        }
        v
    }

    fn key(&self, i: usize, t: f64) -> Option<Key> {
        let u = self.risen(i, t);
        if u <= 0.0 {
            return None;
        }
        let go = 1.0 - (1.0 - u.min(1.0)) * (1.0 - u.min(1.0));
        let late = (u - 0.6).max(0.0);
        let swing = dmath::exp(-2.4 * late) * dmath::sin(4.4 * late);
        let up = |on: f64| 0.16 * ss(0.0, 0.3 * self.beat, t - on);
        let mut h = -DEPTH * (1.0 - go) + 0.42 * swing;
        let (mut bend, mut shiver) = (0.0, 0.0);
        for b in self.blows.iter().filter(|b| b.t <= t) {
            let age = t - b.t;
            if b.bar == i {
                bend += 0.3 * weight(b) * spring(age, 7.0, 7.5);
                h -= 0.1 * weight(b) * spring(age, 3.2, 6.0);
            } else {
                // the cords carry a little of it to the others
                let d = (b.bar as f64 - i as f64).abs();
                h -= 0.055 * weight(b) / d * spring(age - 0.03 * d, 3.6, 6.0);
            }
        }
        for &(on, _) in self.lights.iter().filter(|l| l.1 == i && l.0 <= t) {
            let struck = self
                .blows
                .iter()
                .find(|b| b.bar == i && b.t > on)
                .map_or(self.wake, |b| b.t);
            let down = 1.0 - ss(struck - 0.02, struck + 0.03, t);
            h += up(on) * down;
            let hum = ss(on + 0.5 * self.beat, on, t);
            shiver += 0.03 * hum * dmath::sin(TAU * 13.0 * (t - on));
        }
        Some(Key {
            i,
            aside: 0.4 * swing + shiver,
            h,
            tilt: 0.7 * swing * if i.is_multiple_of(2) { 1.0 } else { -1.0 },
            bend,
            lit: self.lit(i, t),
            hush: self.hush(t),
        })
    }

    /// All of it, the far things first.
    pub(super) fn draw_keys(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (s.cam(), s.t);
        let keys: Vec<Key> = (0..BARS.len()).filter_map(|i| self.key(i, t)).collect();
        if keys.is_empty() {
            return;
        }
        for k in &keys {
            halo(k, cam, arr);
        }
        cords(&keys, cam, arr);
        axle(&keys, cam, arr);
        for k in &keys {
            self.draw_tube(k, cam, t, arr);
        }
        for k in &keys {
            self.draw_bar(k, cam, t, arr);
        }
        // whoever hangs over it throws a shadow on it
        for (kk, st) in s.f.fs.iter().enumerate() {
            if !st.vis || kk == self.k {
                continue;
            }
            let up = 1.0 / (1.0 + 0.22 * st.lift);
            let c = px(cam, st.p, 0.0);
            let c = (c.0 + 3.0 + 1.5 * st.lift, c.1 + 3.0 + 1.0 * st.lift);
            for k in &keys {
                let (rx, ry) = (27.0 * up, 19.0 * up);
                spans(&k.strip(cam, (-1.0, 1.0), (-1.0, 1.0)), |x, y| {
                    let (dx, dy) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
                    if dx * dx + dy * dy <= 1.0 {
                        dim(arr, x, y, 0.62);
                    }
                });
            }
        }
        for b in self.blows.iter().filter(|b| b.t <= t) {
            self.draw_sound(b, &keys, cam, t, arr);
        }
    }

    fn draw_tube(&self, k: &Key, cam: &Cam, t: f64, arr: &mut Img<f32>) {
        let m = k.mouth(cam);
        let m = (m.0.round(), m.1.round());
        let u = {
            let q = [BARS[k.i], MID + k.half()];
            let (a, b) = (px(cam, q, 0.0), px(cam, [q[0], q[1] + 1.0], 0.0));
            dist(a, b) / 0.927
        };
        let (rx, ry) = ((TUBE_R * u).max(5.0), 0.85 * TUBE_R * u);
        let long = TUBE[k.i];
        // the sound goes down it and comes up again
        let glow = |y: f64| -> f64 {
            self.blows
                .iter()
                .filter(|b| b.bar == k.i && b.t <= t)
                .map(|b| {
                    let v = (t - b.t - 0.8 * ALONG) / 0.2;
                    if (0.0..1.0).contains(&v) {
                        let at = if v < 0.5 { 2.0 * v } else { 2.0 - 2.0 * v };
                        (1.0 - (y / long - at).abs() / 0.22).max(0.0)
                    } else {
                        0.0
                    }
                })
                .fold(0.0, f64::max)
        };
        let glows: Vec<f64> = (0..=(long + ry) as usize + 2).map(|y| glow(y as f64)).collect();
        let n = rx.ceil() as i64 + 1;
        for x in -n..=n {
            let d = x as f64 / (rx + 1.0);
            if d.abs() > 1.0 {
                continue;
            }
            let foot = long + ry * (1.0 - d * d).max(0.0).sqrt();
            let line = d.abs() * (rx + 1.0) > rx - 0.2;
            let tone = match d {
                d if d < -0.62 => METAL[1],
                d if d < -0.2 => METAL[0],
                d if d < 0.3 => METAL[1],
                d if d < 0.66 => METAL[2],
                _ => METAL[3],
            };
            for y in 0..=foot as i64 {
                let v = y as f64 / foot;
                let col = if line || y as f64 > foot - 1.2 {
                    INK
                } else {
                    // it is lost in the night further down; two bands hold it
                    let band = if (y - 9).abs() <= 1 { 0.65 } else { 1.0 };
                    let c = mix(k.metal(tone).map(|c| c * band), DEEP, 0.62 * v * v);
                    mix(c, LIT[0], 0.9 * glows[y as usize])
                };
                put(arr, m.0 as i64 + x, m.1 as i64 + y, col, 1.0);
            }
        }
        // its mouth, and the disc in it
        oval(arr, m, rx + 1.0, ry + 1.0, INK, 1.0);
        round(m, rx, ry, |x, y, d| {
            let rim = d > 0.66;
            let up = (y as f64) < m.1;
            let c = if rim {
                k.metal(if up { METAL[0] } else { METAL[2] })
            } else {
                [26.0, 22.0, 52.0]
            };
            put(arr, x, y, c, 1.0);
        });
        let turn = PI * self.clock(t) * 2.0;
        let (co, si) = (dmath::cos(turn), dmath::sin(turn));
        let r = 0.72 * TUBE_R;
        let rim: Vec<P2> = (0..14)
            .map(|j| {
                let g = TAU * f64::from(j) / 14.0;
                let (a, n) = (r * dmath::cos(g), r * dmath::sin(g));
                let q = [BARS[k.i] + k.aside + a, MID + k.half() + TUBE_AT + n * co];
                px(cam, q, k.h - 0.12 + n * si)
            })
            .collect();
        // (it catches the light when it lies flat)
        let c = mix(BRASS[1], BRASS[0], co.abs());
        fill(arr, &rim, k.metal(c), 1.0);
        let (a, b) = (rim[0], rim[7]);
        line(arr, a, b, 1.6, k.metal(BRASS[1]), 1.0);
    }

    fn draw_bar(&self, k: &Key, cam: &Cam, t: f64, arr: &mut Img<f32>) {
        let n = 8;
        let ls: Vec<f64> = (0..=n).map(|j| -1.0 + 2.0 * f64::from(j) / f64::from(n)).collect();
        let run = |a: f64, up: f64| -> Vec<P2> { ls.iter().map(|&l| k.at(cam, l, a, up)).collect() };
        let join = |a: &[P2], b: &[P2]| -> Vec<P2> { a.iter().copied().chain(b.iter().rev().copied()).collect() };
        let (left, right, low) = (run(-1.0, 1.0), run(1.0, 1.0), run(1.0, 0.0));
        let top = join(&left, &right);
        let side = join(&right, &low);
        let e = [k.at(cam, 1.0, -1.0, 1.0), k.at(cam, 1.0, 1.0, 1.0)];
        let f = [k.at(cam, 1.0, -1.0, 0.0), k.at(cam, 1.0, 1.0, 0.0)];
        let end = [e[0], e[1], f[1], f[0]];
        for p in [&top[..], &side[..], &end[..]] {
            edge(arr, p, 2.4, INK, 1.0);
        }
        let dark = ROSE[2];
        fill(arr, &side, k.hue(dark, LIT[1]), 1.0);
        fill(
            arr,
            &end,
            k.hue(mix(dark, ROSE[0], 0.35), mix(LIT[1], LIT[0], 0.4)),
            1.0,
        );
        line(arr, e[0], e[1], 1.2, k.hue(mix(dark, ROSE[1], 0.5), WHITE), 1.0);
        fill(arr, &top, k.hue(ROSE[0], LIT[0]), 1.0);
        // the side away from the light, the bright edge towards it
        fill(
            arr,
            &k.strip(cam, (-1.0, 1.0), (0.62, 1.0)),
            k.hue([188.0, 122.0, 146.0], [250.0, 226.0, 220.0]),
            1.0,
        );
        fill(
            arr,
            &k.strip(cam, (-1.0, 1.0), (-1.0, -0.8)),
            k.hue(ROSE[1], WHITE),
            1.0,
        );
        // a sheen that wanders along it, slowly
        let g = -1.3 + 2.6 * (0.11 * self.clock(t) + 0.21 * k.i as f64).rem_euclid(1.0);
        for (o, w) in [(0.0, 0.1), (0.17, 0.035)] {
            let (a, b) = ((g + o - w).clamp(-1.0, 1.0), (g + o + w).clamp(-1.0, 1.0));
            if b - a > 0.01 {
                let slant = 0.12;
                let q = [
                    k.at(cam, (a - slant).max(-1.0), -0.8, 1.0),
                    k.at(cam, (b - slant).max(-1.0), -0.8, 1.0),
                    k.at(cam, (b + slant).min(1.0), 0.62, 1.0),
                    k.at(cam, (a + slant).min(1.0), 0.62, 1.0),
                ];
                fill(arr, &q, k.hue(mix(ROSE[0], ROSE[1], 0.62), WHITE), 1.0);
            }
        }
        // where the cords go through
        for l in [-NODE, NODE] {
            let p = k.at(cam, l, 0.0, 1.0);
            oval(arr, (p.0, p.1 + 0.8), 3.4, 2.7, k.hue(ROSE[1], WHITE), 1.0);
            oval(arr, p, 2.8, 2.2, INK, 1.0);
        }
        // what was struck keeps a dent
        let struck: Vec<&Blow> = self.blows.iter().filter(|b| b.bar == k.i && b.t <= t).collect();
        if let Some(b) = struck.first() {
            let big = (0.8 + 0.12 * struck.len() as f64) * weight(b).sqrt() * ss(0.0, 0.05, t - b.t);
            let p = k.at(cam, hit_at(k.i), 0.0, 1.0);
            oval(
                arr,
                (p.0 + 1.0, p.1 + 1.4),
                10.5 * big,
                7.6 * big,
                k.hue(ROSE[1], WHITE),
                1.0,
            );
            oval(
                arr,
                p,
                10.5 * big,
                7.6 * big,
                k.hue([136.0, 74.0, 104.0], [226.0, 170.0, 172.0]),
                1.0,
            );
            oval(
                arr,
                (p.0 + 1.6, p.1 + 1.6),
                7.6 * big,
                5.0 * big,
                k.hue([172.0, 106.0, 130.0], [240.0, 200.0, 196.0]),
                1.0,
            );
        }
        // the light runs from the blow to both its ends
        for b in &struck {
            let u = (t - b.t) / ALONG;
            if (0.0..1.25).contains(&u) {
                let l0 = hit_at(k.i);
                for s in [-1.0, 1.0] {
                    let l = l0 + s * u;
                    let w = 0.05 + 0.03 * weight(b);
                    let (a, z) = ((l - w).clamp(-1.0, 1.0), (l + w).clamp(-1.0, 1.0));
                    if z - a > 0.01 {
                        fill(arr, &k.strip(cam, (a, z), (-1.0, 1.0)), WHITE, 1.0);
                    }
                }
            }
        }
    }

    /// What a blow does over the bars: the star where it falls, and the ring of light that comes up out of the tube.
    fn draw_sound(&self, b: &Blow, keys: &[Key], cam: &Cam, t: f64, arr: &mut Img<f32>) {
        let Some(k) = keys.iter().find(|k| k.i == b.bar) else {
            return;
        };
        let (age, w) = (t - b.t, weight(b));
        let p = k.at(cam, hit_at(k.i), 0.0, 1.0);
        let life = 0.16 + 0.08 * w;
        if (0.0..life).contains(&age) {
            let n = if b.note == 6 { 14 } else { 9 };
            star(arr, p, 26.0, 34.0 + 26.0 * w, n, age / life, 300 + b.note as u64, CREAM);
        }
        let m = k.mouth(cam);
        let rings = if b.note >= 5 { 3 } else { 2 };
        for j in 0..rings {
            let u = (age - ALONG - 0.16 - 0.1 * f64::from(j)) / UP;
            if !(0.0..1.0).contains(&u) {
                continue;
            }
            let go = 1.0 - (1.0 - u) * (1.0 - u);
            let (rx, up) = (lerp(8.0, 14.0 + 9.0 * w, go), (24.0 + 14.0 * w) * go);
            let c = (m.0, m.1 - up);
            let col = mix(LIT[0], ROSE[0], u);
            hoop(arr, c, rx, 0.7 * rx, 4.2 * (1.0 - u) + 1.2, col);
        }
    }
}

/// A ring lying flat: `w` pixels thick.
fn hoop(arr: &mut Img<f32>, c: P2, rx: f64, ry: f64, w: f64, col: V3) {
    let inner = |r: f64| {
        let u = (r - w).max(0.0) / r;
        u * u
    };
    let (o, i) = (inner(rx + 1.0), inner(rx));
    round(c, rx + 1.0, ry + 1.0, |x, y, d| {
        if d >= (o - 0.12).max(0.0) {
            put(arr, x, y, INK, 0.5);
        }
    });
    round(c, rx, ry, |x, y, d| {
        if d >= i {
            put(arr, x, y, col, 1.0);
        }
    });
}

/// The light a bar that sounds throws into the night round it, in two hard steps.
fn halo(k: &Key, cam: &Cam, arr: &mut Img<f32>) {
    if k.lit < 0.03 {
        return;
    }
    for (more, col, a) in [(0.34, [96.0, 78.0, 140.0], 0.42), (0.17, [170.0, 130.0, 170.0], 0.5)] {
        let (l, w) = (1.0 + more / k.half(), 1.0 + more / HALF);
        let p = [(-l, -w), (l, -w), (l, w), (-l, w)].map(|(l, a)| k.at(cam, l, a, 0.6));
        fill(arr, &p, col, a * k.lit);
    }
}

/// The two cords the bars hang on, from one rope of the ring to the other.
fn cords(keys: &[Key], cam: &Cam, arr: &mut Img<f32>) {
    for l in [-NODE, NODE] {
        let post = |x: f64, i: usize| px(cam, [x, MID + l * 0.5 * LONG[i]], 0.42);
        let mut p = vec![post(-3.24, 0)];
        for k in keys {
            p.push(k.at(cam, l, -1.0, 0.7));
            p.push(k.at(cam, l, 1.0, 0.7));
        }
        if keys.len() == BARS.len() {
            p.push(post(3.24, 4));
        }
        for w in p.windows(2) {
            line(arr, w[0], w[1], 4.0, INK, 1.0);
        }
        for w in p.windows(2) {
            line(arr, w[0], w[1], 2.0, mix(WOOL, DEEP, 0.3 * keys[0].hush), 1.0);
        }
    }
}

/// The motor's axle, from tube to tube.
fn axle(keys: &[Key], cam: &Cam, arr: &mut Img<f32>) {
    for w in keys.windows(2) {
        let (a, b) = (w[0].mouth(cam), w[1].mouth(cam));
        line(arr, a, b, 3.6, INK, 1.0);
        line(arr, a, b, 1.6, w[0].metal(METAL[1]), 1.0);
        let m = lerp_p(a, b, 0.5);
        oval(arr, m, 2.4, 2.2, INK, 1.0);
        oval(arr, m, 1.4, 1.2, w[0].metal(METAL[0]), 1.0);
    }
}
