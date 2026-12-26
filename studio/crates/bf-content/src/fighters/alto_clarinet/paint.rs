//! What is drawn flat round ALTO CLARINET's seats: stars, chips, dust, lines of speed, stencils, the brass rank tag, the red
//! ALTO! octagon, the marks on the floor.

use bf_core::dmath::{self, TAU};
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{H, W};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::raster::Frame;

use super::lab::{Mark, W2, world};
use super::mesh::{INK, Pose};
use super::seats;

type P2 = (f64, f64);

pub const PAPER: V3 = [255.0, 252.0, 240.0];
/// The red of a stop sign. Nothing else of its is red.
pub const STOP: V3 = [214.0, 36.0, 44.0];

/// A world point on the screen, and how many pixels a unit is there.
pub fn on(cam: &Cam, p: V3) -> (P2, f64) {
    let c = cam.to_cam(&[p])[0];
    (cam.proj(&[c])[0], cam.f / c[2].max(0.5))
}

/// The marks that go under the balls and the seats.
pub fn under(fr: &mut Frame, cam: &Cam, marks: &[Mark]) {
    for m in marks {
        match m {
            Mark::Star { at, r, u, turn } => {
                let (c, _) = on(cam, *at);
                // big at once, then thinner
                let (big, thin) = (r * (0.82 + 0.18 * u), 0.52 - 0.22 * u);
                px::ink_star(&mut fr.pil, c, big, big * thin, 9, *turn, PAPER, 1.0);
            }
            Mark::Whip { from, to, a, col } => {
                let ((p, _), (q, _)) = (on(cam, *from), on(cam, *to));
                let d = (q.0 - p.0, q.1 - p.1);
                let n = dmath::hypot(d.0, d.1).max(1.0);
                let s = (-d.1 / n, d.0 / n);
                for (o, w, k) in [(-9.0, 1.0, 0.7), (0.0, 2.0, 1.0), (9.0, 1.0, 0.55)] {
                    let head = (q.0 + s.0 * o, q.1 + s.1 * o);
                    let tail = (head.0 - d.0 * k, head.1 - d.1 * k);
                    px::line(&mut fr.pil, tail, head, w, *col, *a);
                }
            }
            Mark::Sign { at, tall, u } => {
                // up out of the floor on its pole, with a jolt past its height
                let (c, k) = on(cam, *at);
                let r = 1.32 * k;
                let top = (c.0, c.1 - (tall * k) * u + 0.3 * r);
                if *u > 0.03 {
                    px::line(&mut fr.pil, c, (c.0, top.1), 9.0, INK, 1.0);
                    px::line(&mut fr.pil, c, (c.0, top.1), 5.0, [196.0, 208.0, 220.0], 1.0);
                    octagon(&mut fr.pil, top, r * u.min(1.0), if *u > 0.6 { "ALTO!" } else { "" }, 3);
                }
            }
            Mark::Dust { at, u, r, seed } => dust(fr, cam, *at, *u, *r, *seed),
            Mark::Cheek { at, r, tall, col } => {
                let (c, k) = on(cam, *at);
                cheek(&mut fr.pil, c, (r * k, r * k * tall), *col);
            }
            _ => {}
        }
    }
}

/// What sticks out of a ball that is shut in: its rim in its own colour, its glass.
fn cheek<S: Surface + ?Sized>(s: &mut S, c: P2, (rx, ry): P2, col: V3) {
    let (x0, x1) = ((c.0 - rx).floor() as i32 - 3, (c.0 + rx).ceil() as i32 + 3);
    let (y0, y1) = ((c.1 - ry).floor() as i32 - 3, (c.1 + ry).ceil() as i32 + 3);
    for y in y0..y1 {
        for x in x0..x1 {
            let (dx, dy) = ((f64::from(x) + 0.5 - c.0) / rx, (f64::from(y) + 0.5 - c.1) / ry);
            let d = dmath::hypot(dx, dy);
            let px = 1.0 / rx.min(ry);
            let v = if d > 1.0 + 1.5 * px {
                continue;
            } else if d > 1.0 {
                INK
            } else if d > 0.74 {
                // lit from above
                col.map(|v| (v * (0.92 - 0.30 * dy)).min(255.0))
            } else if d > 0.74 - 1.6 * px {
                INK
            } else if dmath::hypot(dx + 0.26, dy + 0.34) < 0.16 {
                PAPER
            } else {
                [198.0, 206.0, 214.0].map(|v| v * (0.95 - 0.12 * dy))
            };
            s.mix(x, y, v, 1.0);
        }
    }
}

/// Square puffs running out along the floor.
fn dust(fr: &mut Frame, cam: &Cam, at: V3, u: f64, r: f64, seed: u64) {
    let (c, _) = on(cam, at);
    let out = 1.0 - (1.0 - u) * (1.0 - u);
    for i in 0..8u64 {
        let a = TAU * (i as f64 + 0.6 * px::rnd(seed, i)) / 8.0;
        let far = r * (0.55 + 0.45 * px::rnd(seed, i + 20)) * out;
        let q = (c.0 + dmath::cos(a) * far, c.1 + dmath::sin(a) * far * 0.6 - 5.0 * u);
        let s = (4.6 * (1.0 - u) + 0.8).round();
        square(&mut fr.pil, q, s + 1.0, INK, 0.8);
        square(&mut fr.pil, q, s, [226.0, 220.0, 206.0], 1.0);
    }
}

fn square<S: Surface + ?Sized>(s: &mut S, c: P2, half: f64, col: V3, a: f64) {
    let h = (half / 1.0).max(1.0);
    for y in (c.1 - h / 2.0).round() as i32..(c.1 + h / 2.0).round() as i32 {
        for x in (c.0 - h / 2.0).round() as i32..(c.0 + h / 2.0).round() as i32 {
            s.mix(x, y, col, a);
        }
    }
}

/// The marks that go over them.
pub fn over(fr: &mut Frame, cam: &Cam, marks: &[Mark]) {
    for m in marks {
        match m {
            Mark::Chips {
                at,
                age,
                n,
                reach,
                seed,
                col,
            } => {
                let (c, _) = on(cam, *at);
                px::chips(&mut fr.pil, c, *age, 0.45, *n, *reach, *seed, *col);
            }
            Mark::Note { at, col, a, big } => {
                let (c, _) = on(cam, *at);
                note(&mut fr.pil, c, *big, *col, *a);
            }
            Mark::Rim { at, r, col, a } => {
                // its outline where it is under the covers: dashes
                let (c, k) = on(cam, *at);
                for (w, col) in [(5.0, INK), (2.6, *col)] {
                    for i in 0..9 {
                        let q = |u: f64| {
                            let v = TAU * (f64::from(i) + u) / 9.0;
                            (c.0 + dmath::cos(v) * r * k, c.1 + dmath::sin(v) * r * k)
                        };
                        px::line(&mut fr.pil, q(0.0), q(0.30), w, col, *a);
                        px::line(&mut fr.pil, q(0.30), q(0.60), w, col, *a);
                    }
                }
            }
            _ => {}
        }
    }
}

/// An eighth note with a dark outline, `k` times as big as the kit's.
pub fn note<S: Surface + ?Sized>(s: &mut S, c: P2, k: f64, col: V3, a: f64) {
    let at = |x: f64, y: f64| (c.0 + x * k, c.1 + y * k);
    for (o, col) in [(2.0, INK), (0.0, col)] {
        px::disc(s, at(0.0, 2.0), 2.3 * k + o * 0.6, col, a);
        px::line(s, at(1.7, 2.0), at(1.7, -5.5), 1.1 * k + o, col, a);
        px::line(s, at(1.7, -5.3), at(4.8, -3.0), 1.5 * k + o, col, a);
    }
}

/// The top left of every dot of `s`, centred at `c`, `sc` pixels a dot.
fn dots(s: &str, c: P2, sc: i32) -> Vec<(i32, i32)> {
    let n = s.chars().count() as i32;
    let (x0, y0) = (
        (c.0 - f64::from(6 * n - 1) * f64::from(sc) / 2.0).round() as i32,
        (c.1 - 3.5 * f64::from(sc)).round() as i32,
    );
    let mut out = Vec::new();
    for (i, ch) in s.chars().enumerate() {
        let Some(g) = font::glyph(ch) else { continue };
        for (gy, row) in g.iter().enumerate() {
            for (gx, &lit) in row.iter().enumerate() {
                if lit {
                    out.push((x0 + (i as i32 * 6 + gx as i32) * sc, y0 + gy as i32 * sc));
                }
            }
        }
    }
    out
}

/// How wide `s` is at `sc` pixels a dot.
pub fn wide(s: &str, sc: i32) -> f64 {
    f64::from((6 * s.chars().count() as i32 - 1) * sc)
}

/// Text with a dark outline.
pub fn text<S: Surface + ?Sized>(s: &mut S, what: &str, c: P2, sc: i32, col: V3, a: f64) {
    let d = dots(what, c, sc);
    let o = if sc >= 3 { 2 } else { 1 };
    for &(x, y) in &d {
        for dy in -o..sc + o {
            for dx in -o..sc + o {
                s.mix(x + dx, y + dy, INK, a);
            }
        }
    }
    for &(x, y) in &d {
        for dy in 0..sc {
            for dx in 0..sc {
                s.mix(x + dx, y + dy, col, a);
            }
        }
    }
}

/// A brass plate with `what` stamped in it, centred at `c`; `u` 0 to 1: how far it has flipped over into view.
pub fn plate<S: Surface + ?Sized>(s: &mut S, what: &str, c: P2, sc: i32, u: f64) {
    let (hw, hh) = (wide(what, sc) / 2.0 + 7.0, 3.5 * f64::from(sc) + 5.0);
    let c = (
        c.0.clamp(hw + 4.0, W as f64 - hw - 4.0),
        c.1.clamp(hh + 4.0, H as f64 - hh - 4.0),
    );
    let tall = (hh * u).max(1.0);
    let row = |s: &mut S, y: f64, x: f64, col: V3| {
        for q in (c.0 - x).round() as i32..(c.0 + x).round() as i32 {
            s.mix(q, (c.1 + y).round() as i32, col, 1.0);
        }
    };
    let n = tall.round() as i32;
    for y in -n - 2..n + 2 {
        row(s, f64::from(y), hw + 2.0, INK);
    }
    for y in -n..n {
        let v = (f64::from(y) + 0.5) / tall;
        let col = if v < -0.72 {
            [255.0, 238.0, 170.0]
        } else if v > 0.70 {
            [170.0, 112.0, 40.0]
        } else {
            seats::BRASS
        };
        row(s, f64::from(y), hw, col);
    }
    if u > 0.9 {
        for (x, y) in dots(what, c, sc) {
            for dy in 0..sc {
                for dx in 0..sc {
                    s.mix(x + dx, y + dy, [58.0, 30.0, 16.0], 1.0);
                }
            }
        }
        // a screw at each end
        for x in [-hw + 3.0, hw - 4.0] {
            for y in [-hh + 3.0, hh - 4.0] {
                s.mix(
                    (c.0 + x).round() as i32,
                    (c.1 + y).round() as i32,
                    [120.0, 76.0, 28.0],
                    1.0,
                );
            }
        }
    }
}

/// The corners of an octagon of `r` (to its flat sides) round `c`.
fn eight(c: P2, r: f64) -> Vec<P2> {
    let q = r / dmath::cos(TAU / 16.0);
    (0..8)
        .map(|i| {
            let a = TAU * (f64::from(i) + 0.5) / 8.0;
            (c.0 + q * dmath::cos(a), c.1 + q * dmath::sin(a))
        })
        .collect()
}

/// The sign: ALTO! in a red octagon with a cream rim, `r` pixels to its flat sides.
pub fn octagon<S: Surface + ?Sized>(s: &mut S, c: P2, r: f64, what: &str, sc: i32) {
    px::poly(s, &eight(c, r + 5.0), INK, 1.0);
    px::poly(s, &eight(c, r + 3.0), PAPER, 1.0);
    px::poly(s, &eight(c, r - 1.5), STOP, 1.0);
    text(s, what, c, sc, PAPER, 1.0);
}

/// A thick line on the floor in the float picture, `w` units wide.
pub fn floor_line(arr: &mut Img<f32>, cam: &Cam, a: W2, b: W2, w: f64, col: V3, k: f64) {
    let d = [b[0] - a[0], b[1] - a[1]];
    let n = dmath::hypot(d[0], d[1]);
    if n < 1e-6 {
        return;
    }
    let s = [-d[1] / n * w / 2.0, d[0] / n * w / 2.0];
    let q: Vec<P2> = [
        [a[0] + s[0], a[1] + s[1]],
        [b[0] + s[0], b[1] + s[1]],
        [b[0] - s[0], b[1] - s[1]],
        [a[0] - s[0], a[1] - s[1]],
    ]
    .iter()
    .map(|&p| on(cam, world(p, 0.0)).0)
    .collect();
    px::poly(arr, &q, col, k);
}

/// A polygon on the floor.
pub fn floor_poly(arr: &mut Img<f32>, cam: &Cam, pts: &[W2], col: V3, k: f64) {
    let q: Vec<P2> = pts.iter().map(|&p| on(cam, world(p, 0.0)).0).collect();
    px::poly(arr, &q, col, k);
}

/// The marks on the floor, under everything.
pub fn floor(arr: &mut Img<f32>, cam: &Cam, marks: &[Mark]) {
    for m in marks {
        if let Mark::Skid { pts, a } = m {
            for side in [-0.16, 0.16] {
                for w in pts.windows(2) {
                    let d = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
                    let n = dmath::hypot(d[0], d[1]).max(1e-6);
                    let o = [-d[1] / n * side, d[0] / n * side];
                    floor_line(
                        arr,
                        cam,
                        [w[0][0] + o[0], w[0][1] + o[1]],
                        [w[1][0] + o[0], w[1][1] + o[1]],
                        0.09,
                        [20.0, 16.0, 30.0],
                        *a,
                    );
                }
            }
        }
    }
}

/// A chair that is not there, in dots.
pub fn ghost(fr: &mut Frame, cam: &Cam, pose: &Pose, a: f64) {
    for line in seats::outline() {
        for w in line.windows(2) {
            let ((p, _), (q, _)) = (on(cam, pose.of(w[0])), on(cam, pose.of(w[1])));
            let n = (dmath::hypot(q.0 - p.0, q.1 - p.1) / 5.0).ceil().max(1.0);
            for i in 0..n as i32 {
                let u = (f64::from(i) + 0.5) / n;
                let c = (p.0 + (q.0 - p.0) * u, p.1 + (q.1 - p.1) * u);
                square(&mut fr.pil, c, 4.0, INK, a);
                square(&mut fr.pil, c, 2.0, PAPER, a);
            }
        }
    }
}

/// A light held up in the crowd, `u` of it on.
pub fn light<S: Surface + ?Sized>(s: &mut S, c: P2, u: f64, col: V3) {
    let (x, y) = (c.0.round() as i32, c.1.round() as i32);
    for dy in -3..=3 {
        for dx in -2..=2 {
            let v = match (i32::abs(dx), i32::abs(dy)) {
                (0..=1, 0..=1) => col,
                (0..=1, 2) => col.map(|v| v * 0.7),
                _ => INK,
            };
            s.mix(x + dx, y + dy, v, u);
        }
    }
    // the hand under it
    for dy in 4..7 {
        s.mix(x, y + dy, INK, u);
        s.mix(x + 1, y + dy, INK, u);
    }
}

/// The shine on the phone's glass: hard slanted bars, so it is seen to be there.
pub fn glare<S: Surface + ?Sized>(s: &mut S, a: f64) {
    for (x, w) in [(-26.0, 13.0), (-2.0, 5.0), (246.0, 9.0)] {
        for y in 96..470 {
            let at = x + (470.0 - f64::from(y)) * 0.42;
            for q in at.round() as i32..(at + w).round() as i32 {
                s.mix(q, y, [246.0, 250.0, 255.0], 0.13 * a);
            }
        }
    }
}

/// The phone's glass, cracked at `c`: thin lines out from where the ball hit it, two rings of them, a chip in the middle.
/// `u` 0 to 1: how far the cracks have run.
pub fn cracks<S: Surface + ?Sized>(s: &mut S, c: P2, r: f64, u: f64, seed: u64, a: f64) {
    let n = 11;
    let ray = |i: u64, k: f64| {
        let q = TAU * (i as f64 + 0.55 * px::rnd(seed, i)) / n as f64 + 0.10 * dmath::sin(k * 9.0 + i as f64);
        (c.0 + dmath::cos(q) * r * k, c.1 + dmath::sin(q) * r * k)
    };
    for i in 0..n {
        let far = (0.75 + 0.75 * px::rnd(seed, i + 30)) * u;
        let steps = 5;
        for j in 0..steps {
            let k = |j: i32| 0.10 + (far - 0.10) * f64::from(j) / f64::from(steps);
            let (p, q) = (ray(i, k(j)), ray(i, k(j + 1)));
            px::line(s, (p.0 + 1.0, p.1 + 1.0), (q.0 + 1.0, q.1 + 1.0), 1.0, INK, 0.7 * a);
            px::line(s, p, q, 1.0, [246.0, 250.0, 255.0], a);
        }
        for ring in [0.38, 0.72] {
            if far > ring && px::rnd(seed, i * 7 + (ring * 10.0) as u64) > 0.25 {
                px::line(
                    s,
                    ray(i, ring),
                    ray((i + 1) % n, ring + 0.05),
                    1.0,
                    [246.0, 250.0, 255.0],
                    a,
                );
            }
        }
    }
    px::ink_star(s, c, 9.0, 4.0, 7, 0.3, [246.0, 250.0, 255.0], a);
}
