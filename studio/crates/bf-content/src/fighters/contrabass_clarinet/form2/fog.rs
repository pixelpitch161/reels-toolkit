//! The fog behind the far post, and what is alight in it. Hard round puffs in three flat tones with one ink line: a dark pocket
//! behind, a pale bank before it. What comes out of the fog (the kraken's head, the ship) is drawn between the two.

use bf_core::dmath as dm;

use super::INK;
use super::canvas::{Canvas, P2, Rgb, mix};

/// The pocket's rim from outside in, and its middle.
const POCKET: [Rgb; 3] = [[24, 44, 60], [40, 68, 86], [54, 86, 104]];
/// The night behind the full wall, from the top of the picture down: from which row on, which tone.
const NIGHT: [(f64, Rgb); 5] = [
    (-999.0, [16, 30, 46]),
    (26.0, [24, 44, 62]),
    (50.0, [36, 62, 78]),
    (72.0, [52, 82, 96]),
    (92.0, [68, 100, 112]),
];
/// The bank in front: its underside, its body, its light.
pub(super) const BANK: [Rgb; 3] = [[84, 118, 130], [134, 166, 172], [196, 218, 218]];

const WHITE: Rgb = [255, 250, 220];
const GREEN: Rgb = [70, 255, 130];
const RED: Rgb = [255, 64, 56];
const WARM: Rgb = [255, 226, 140];
const YELLOW: Rgb = [255, 214, 70];

/// Where the lights hang over the bank's middle, in pixels up from the post's top: the side lights, the first white one, the
/// second one over it. `ship.rs` has the same lights on its bridge.
pub(super) const SIDE_UP: f64 = 70.0;
pub(super) const MAST: [f64; 2] = [86.0, 103.0];
/// How far apart the side lights are from the third step on.
const APART: [f64; 4] = [16.0, 30.0, 30.0, 46.0];
/// The kraken's eyes: how far from the middle, how far over the post's top.
pub(super) const EYE: P2 = (45.0, 73.0);

/// What is alight in the fog.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Lights {
    Off,
    /// The ship's, 0 to 6 steps near; between two steps the next one comes on with a small star.
    Steps(f64),
    /// Two big yellow ones: 1 open, 0 shut. Not the ship's.
    Eyes(f64),
    /// One low white one: a ship from behind.
    Stern,
}

/// The fog at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bank {
    /// 0 the small bank round the post, 1 a wall across the whole picture.
    pub wide: f64,
    /// How much darker than by day (0 to 1).
    pub dark: f64,
    /// A jerk on the rope: its middle bulges toward us (0 to 1).
    pub bulge: f64,
    /// Seconds, for its slow drift.
    pub t: f64,
    pub lights: Lights,
}

impl Default for Bank {
    fn default() -> Bank {
        Bank {
            wide: 0.0,
            dark: 0.0,
            bulge: 0.0,
            t: 0.0,
            lights: Lights::Off,
        }
    }
}

/// A round puff: its middle and its radius.
pub(super) type Puff = (P2, f64);

/// Puffs in three flat tones, the lighter ones smaller and higher (by `up`), with a `line` round them all.
pub(super) fn cloud(cv: &mut Canvas, puffs: &[Puff], cols: [Rgb; 3], up: [f64; 2], line: Rgb) {
    let mut own = Canvas::new(cv.x0, cv.y0, cv.w, cv.h);
    for (col, k, dx, dy) in [
        (cols[0], 1.0, 0.0, 0.0),
        (cols[1], 0.93, 0.0, up[0]),
        (cols[2], 0.72, -1.0, up[1]),
    ] {
        for (c, r) in puffs {
            if *r > 0.8 {
                own.ellipse((c.0 + dx, c.1 - dy), k * r, 0.88 * k * r, col);
            }
        }
    }
    own.outline(line);
    cv.stamp(&own);
}

fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

/// A puff's own slow drift, in whole pixels: so it moves and does not crawl.
fn drift(t: f64, i: usize) -> P2 {
    let a = 0.55 * t + 1.9 * i as f64;
    ((2.2 * dm::sin(a)).round(), (1.4 * dm::sin(0.8 * a + 1.0)).round())
}

/// A dark that takes the colour `c` down by `dark`.
fn night(c: Rgb, dark: f64) -> Rgb {
    mix(c, [10, 20, 34], 0.55 * dark.clamp(0.0, 1.0))
}

/// The fog bank round the `post`'s top: its pocket and lights on `back`, its pale puffs on `front`.
pub(super) fn bank(back: &mut Canvas, front: &mut Canvas, post: P2, o: &Bank) {
    let w = o.wide.clamp(0.0, 1.0);
    pocket(back, post, o, w);
    lights(back, post, o);
    // the pale puffs, from the middle outward
    const N: i32 = 8;
    let mut puffs: Vec<Puff> = vec![];
    for i in 0..2 * N {
        let k = f64::from(i) - f64::from(N) + 0.5;
        let a = k.abs();
        let side = k.signum();
        // the small bank has the four inner ones a side, the outer ones wait in its ends
        let small = (side * 27.0 * a.min(3.5), -5.0 - 9.0 * (1.0 - a.min(3.5) / 3.5));
        let r0 = if a < 4.0 { 21.5 - 2.3 * a } else { 0.0 };
        let odd = dm::sin(7.3 * k);
        let big = (33.0 * k, -8.0 + 5.0 * odd - 0.0006 * (33.0 * k) * (33.0 * k));
        let r1 = 21.5 + 3.5 * dm::sin(3.1 * k + 1.0);
        let d = drift(o.t, i as usize);
        // a jerk pulls the middle down and swells it
        let mid = lerp(small.0, big.0, w);
        let pull = o.bulge * dm::exp(-(mid / 42.0) * (mid / 42.0));
        puffs.push((
            (
                post.0 + mid + d.0,
                post.1 - 19.0 + lerp(small.1, big.1, w) + d.1 + 9.0 * pull,
            ),
            lerp(r0, r1, w) + 5.0 * pull,
        ));
    }
    cloud(front, &puffs, BANK.map(|c| night(c, o.dark)), [3.0, 9.5], INK);
}

/// The dark behind the lights: a small cloud at 0, the whole top of the picture at 1.
fn pocket(cv: &mut Canvas, post: P2, o: &Bank, w: f64) {
    /// The small cloud: across, up, radius.
    const SMALL: [(f64, f64, f64); 10] = [
        (-78.0, 34.0, 15.0),
        (-57.0, 57.0, 18.0),
        (-31.0, 78.0, 21.0),
        (0.0, 90.0, 24.0),
        (31.0, 79.0, 21.0),
        (57.0, 57.0, 18.0),
        (78.0, 34.0, 15.0),
        (-36.0, 48.0, 27.0),
        (0.0, 54.0, 34.0),
        (36.0, 48.0, 27.0),
    ];
    let puffs: Vec<Puff> = SMALL
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let d = drift(0.7 * o.t, i + 20);
            let k = 1.0 + 2.6 * w * w;
            (
                (post.0 + p.0 * k + d.0, post.1 - p.1 * (1.0 + 0.9 * w) + d.1),
                p.2 * (1.0 + 2.4 * w),
            )
        })
        .collect();
    let mut own = Canvas::new(cv.x0, cv.y0, cv.w, cv.h);
    for (n, (k, dy)) in [(1.0, 0.0), (0.93, 2.0), (0.86, 4.0)].into_iter().enumerate() {
        for (c, r) in &puffs {
            own.ellipse((c.0, c.1 - dy + 2.0), k * r, 0.9 * k * r, POCKET[n]);
        }
    }
    // nothing of it hangs out under the pale bank
    let mut own = {
        let mut cut = Canvas::new(cv.x0, cv.y0, cv.w, cv.h);
        own.each(|x, y, c| {
            let dx = f64::from(x) - post.0;
            if f64::from(y) < post.1 - 20.0 - w * (6.0 + 0.0006 * dx * dx) {
                cut.put(x, y, c);
            }
        });
        cut
    };
    if w > 0.0 {
        // its middle turns into a night sky of flat bands
        let was = POCKET[2];
        own.recolour(|_, y, c| {
            let y = f64::from(y);
            let band = NIGHT.iter().rev().find(|b| y >= b.0).map_or(was, |b| b.1);
            mix(c, band, if c == was { w } else { w * w })
        });
    }
    // thin flat wisps that drift through it
    for (i, (x, up, long)) in [
        (-26.0, 47.0, 25.0),
        (30.0, 60.0, 19.0),
        (-6.0, 74.0, 17.0),
        (9.0, 38.0, 34.0),
    ]
    .into_iter()
    .enumerate()
    {
        let i = i as f64;
        let c = (
            (post.0 + x * (1.0 + w) + 9.0 * dm::sin(0.35 * o.t + 2.1 * i)).round(),
            (post.1 - up).round(),
        );
        let l = long * (1.0 + 1.4 * w);
        for (dx, dy, k) in [(0.0, 0.0, 1.0), (0.3 * l, -2.0, 0.55)] {
            let was = own.clone();
            own.fill(&[(c.0 - l, c.1 - 4.0), (c.0 + 1.4 * l, c.1 + 3.0)], 0.0, |px, py| {
                let (u, v) = ((px - c.0 - dx) / (k * l), (py - c.1 - dy) / 2.0);
                (u * u + v * v <= 1.0)
                    .then(|| {
                        was.get(px.floor() as i32, py.floor() as i32)
                            .map(|b| mix(b, [150, 184, 190], 0.16))
                    })
                    .flatten()
            });
        }
    }
    own.recolour(|_, _, c| night(c, o.dark));
    own.outline(INK);
    cv.stamp(&own);
}

/// A lamp with its flat ring of haze, `r` pixels its core.
fn lamp(cv: &mut Canvas, c: P2, r: f64, col: Rgb) {
    haze(cv, c, 2.9 * r, col, 0.20);
    cv.disc(c, 1.75 * r, mix(col, [20, 40, 56], 0.55));
    cv.disc(c, r, col);
    cv.disc((c.0 - 0.3 * r, c.1 - 0.3 * r), 0.42 * r, [255, 255, 245]);
}

/// Lifts what is there toward `col` in a flat disc.
fn haze(cv: &mut Canvas, c: P2, r: f64, col: Rgb, a: f64) {
    let was = cv.clone();
    cv.fill(&[(c.0 - r, c.1 - r), (c.0 + r, c.1 + r)], 0.0, |x, y| {
        let (dx, dy) = (x - c.0, y - c.1);
        (dx * dx + dy * dy <= r * r)
            .then(|| was.get(x.floor() as i32, y.floor() as i32).map(|w| mix(w, col, a)))
            .flatten()
    });
}

/// A small four-pointed star, for a light that comes on.
fn glint(cv: &mut Canvas, c: P2, r: f64, col: Rgb) {
    if r < 1.0 {
        return;
    }
    let w = (0.20 * r).max(0.7);
    for (dx, dy) in [(1.0, 0.0), (0.0, 1.0)] {
        for s in [-1.0, 1.0] {
            cv.rod(c, (c.0 + s * r * dx, c.1 + s * r * dy), w, 0.3, col);
        }
    }
    cv.disc(c, 1.8 * w, [255, 255, 245]);
}

/// How far apart the side lights are at `step` (3 and more, with its fraction).
pub(super) fn apart(step: f64) -> f64 {
    let i = (step.floor().clamp(3.0, 6.0) as usize - 3).min(3);
    let u = (step - step.floor()).clamp(0.0, 1.0);
    let next = APART[(i + 1).min(3)];
    lerp(APART[i], next, (2.0 * u).min(1.0))
}

fn lights(cv: &mut Canvas, post: P2, o: &Bank) {
    let at = |x: f64, up: f64| ((post.0 + x).round() + 0.5, (post.1 - up).round() + 0.5);
    match o.lights {
        Lights::Off => {}
        Lights::Stern => lamp(cv, at(0.0, SIDE_UP - 6.0), 2.4, WHITE),
        Lights::Eyes(open) => eyes(cv, post, open),
        Lights::Steps(n) => {
            let n = n.clamp(0.0, 6.0);
            let (whole, new) = (n.floor() as usize, n - n.floor());
            // light number `i` (from 1): it is on, or just coming on
            let on = |i: usize| whole >= i || (whole + 1 == i && new > 0.0);
            let star = |i: usize| {
                if whole + 1 == i && new > 0.0 {
                    15.0 * (1.0 - new) * (6.0 * new).min(1.0)
                } else {
                    0.0
                }
            };
            for i in [1, 2] {
                if on(i) {
                    let c = at(0.0, MAST[i - 1]);
                    lamp(cv, c, 2.3, WHITE);
                    glint(cv, c, star(i), WHITE);
                }
            }
            if on(3) {
                let half = 0.5 * apart(n.max(3.0));
                if on(5) {
                    portholes(cv, &at, half, 0.0, whole >= 5, new);
                }
                if on(6) {
                    portholes(cv, &at, half, 1.0, whole >= 6, new);
                }
                for (x, col) in [(-half, GREEN), (half, RED)] {
                    let c = at(x, SIDE_UP);
                    lamp(cv, c, 2.5, col);
                    for i in 3..=6 {
                        glint(cv, c, star(i) * if i == 5 { 0.6 } else { 1.0 }, col);
                    }
                }
            }
        }
    }
}

/// A row of small lit windows between the side lights: row 0 between them, row 1 below; they come on one after another.
fn portholes(cv: &mut Canvas, at: &impl Fn(f64, f64) -> P2, half: f64, row: f64, all: bool, new: f64) {
    let reach = half - 6.0;
    let n = ((2.0 * reach) / 5.0).floor().max(1.0) as i32;
    for i in 0..=n {
        if !all && f64::from(i) > 1.4 * new * f64::from(n) {
            continue;
        }
        let x = -2.5 * f64::from(n) + 5.0 * f64::from(i);
        let c = at(x, SIDE_UP - 0.5 - 6.0 * row);
        let (x, y) = (c.0.floor() as i32, c.1.floor() as i32);
        for j in 0..3 {
            for k in 0..3 {
                cv.put(x - 1 + j, y - 1 + k, if k == 2 { [206, 160, 84] } else { WARM });
            }
        }
    }
}

/// The two big ones that are no ship's.
fn eyes(cv: &mut Canvas, post: P2, open: f64) {
    let open = open.clamp(0.0, 1.0);
    for side in [-1.0, 1.0] {
        let c = ((post.0 + side * EYE.0).round(), (post.1 - EYE.1).round());
        for (r, a) in [(30.0, 0.13), (21.0, 0.17)] {
            haze(cv, c, r, [214, 200, 120], a * (0.45 + 0.55 * open));
        }
        if open < 0.12 {
            // shut: one curved line
            lash(cv, c, 13.0, YELLOW);
            continue;
        }
        let ry = 12.5 * open;
        cv.ellipse(c, 14.0, ry + 1.8, [92, 74, 40]);
        cv.ellipse(c, 12.5, ry, YELLOW);
        cv.ellipse((c.0 - 1.0, c.1 - 0.14 * ry), 7.5, 0.62 * ry, [255, 244, 170]);
        cv.ellipse((c.0 - 1.0, c.1 - 0.14 * ry), 4.0, 0.36 * ry, [255, 255, 240]);
    }
}

/// A shut eye's curve, `r` half its width.
pub(super) fn lash(cv: &mut Canvas, c: P2, r: f64, col: Rgb) {
    const N: usize = 14;
    let p = |i: usize, dy: f64| {
        let x = -1.0 + 2.0 * i as f64 / N as f64;
        (c.0 + r * x, c.1 + dy + 0.42 * r * (1.0 - x * x))
    };
    for (dy, w, k) in [(1.6, 4.4, 0.75), (0.0, 3.0, 0.0)] {
        for i in 0..N {
            cv.line(p(i, dy), p(i + 1, dy), w, mix(col, [16, 14, 24], k));
        }
    }
}
