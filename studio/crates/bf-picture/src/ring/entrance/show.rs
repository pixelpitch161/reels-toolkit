//! What moves for a moment: the fountains over the entrances, what comes down for the winner, what floats in the hall,
//! the words that stand in the ring, and the great cloth over the hall.

use bf_core::dmath;

use super::hall::Kit;
use super::letters::{Hang, slab, small, tall_w};
use super::mood::{Fall, Fount, Weather};
use super::px::{Area, Px, Smoke, WI, bayer, change, clamp01, dot, f3, glow, mixc, mul, outline, paint};
use super::px::{paste, put, ramp_at, rnd, scaled, sprite, star, steps, tone, u3};
use crate::img::{Img, Rgb8};

/// One fountain that has burned for `d` of its `dur` seconds, in fighter `k`'s colours.
#[derive(Clone, Copy, Debug)]
pub(super) struct Jet {
    pub at: (f64, f64),
    pub d: f64,
    pub dur: f64,
    pub k: usize,
    pub seed: i64,
    pub high: f64,
    /// How many sparks, and how far they spread.
    pub n: i64,
    pub spread: f64,
}

/// The bright stem of a fountain, from its foot at `(x, y)`: its colours from the edge in, and its width at the top.
fn stem(kit: &Kit, img: &mut Rgb8, j: &Jet, colours: &[(f64, Px)], wide: f64, tall: f64) {
    let (x, y) = j.at;
    let grown = (j.d / 0.10).min(1.0)
        * if j.d < j.dur {
            1.0
        } else {
            (1.0 - (j.d - j.dur) / 0.2).max(0.0)
        };
    let hh = j.high * tall * grown;
    if hh <= 4.0 {
        return;
    }
    let r = (wide + 7.0) as i32;
    let up = (j.d * 260.0) as i32;
    let area = Area::new(x as i32 - r, ((y - hh) as i32).max(0), x as i32 + r + 1, y as i32 + 1);
    paint(img, area, |px, py| {
        let u = clamp01((y - f64::from(py)) / hh);
        let v = (1.15 - (f64::from(px) - x).abs() / (1.6 + wide * u)) * dmath::pow(1.0 - u, 0.55);
        let n = kit.smoke[2].at(px * 2 + j.seed as i32 * 50, py + up);
        let v = v + (n - 0.5) * 0.75 + (bayer(px, py) - 0.5) * 0.25;
        colours.iter().rev().find(|c| v > c.0).map(|c| c.1)
    });
}

/// Tongues of fire that leap up.
fn flame(kit: &Kit, img: &mut Rgb8, j: &Jet) {
    const FIRE: [(f64, Px); 5] = [
        (0.0, [150, 22, 10]),
        (0.2, [236, 66, 14]),
        (0.45, [255, 132, 24]),
        (0.7, [255, 204, 60]),
        (0.95, [255, 246, 190]),
    ];
    let (x, y) = j.at;
    let out = if j.d < j.dur {
        1.0
    } else {
        (1.0 - (j.d - j.dur) / 0.25).max(0.0)
    };
    let hh = j.high * 1.05 * (j.d / 0.10).min(1.0) * out * (0.86 + 0.14 * dmath::sin(j.d * 31.0 + j.seed as f64));
    if hh < 4.0 {
        return;
    }
    let up = (j.d * 190.0) as i32;
    let area = Area::new(
        x as i32 - 22,
        ((y - hh - 8.0) as i32).max(0),
        x as i32 + 23,
        y as i32 + 2,
    );
    paint(img, area, |px, py| {
        let u = (y - f64::from(py)) / hh;
        if u <= -0.02 {
            return None;
        }
        let n = kit.smoke[2].at(px * 3 + j.seed as i32 * 40, py + up);
        let w = 5.0 + 10.0 * dmath::sin(clamp01(u) * 2.6) * (1.0 - 0.35 * u);
        let lean = 3.0 * dmath::sin(u * 5.0 - j.d * 14.0);
        let v = 1.18 - (f64::from(px) - x - lean).abs() / w - 0.75 * u * u + (n - 0.45) * 0.95;
        let v = (v * 5.0 + bayer(px, py) * 0.5).floor() / 5.0;
        FIRE.iter().rev().find(|c| v > c.0).map(|c| c.1)
    });
    glow(img, x, y - hh * 0.4, 60.0, [110, 44, 10], 0.8, 6.0);
}

/// Cold white breath, straight up.
fn breath(kit: &Kit, img: &mut Rgb8, j: &Jet) {
    let (x, y) = j.at;
    let own = kit.tint[j.k];
    let ramp = [
        mul(own, 0.5),
        mul(own, 0.8),
        mixc(own, [235, 246, 255], 0.6),
        [236, 246, 255],
        [255, 255, 255],
    ];
    for i in 0..70 {
        let r = |n: i64| rnd([j.seed + 77, i, n]);
        let u = (j.d - r(0) * j.dur) / 0.75;
        if !(0.0..1.0).contains(&u) || u == 0.0 {
            continue;
        }
        let rr = 2.5 + 9.0 * u;
        let cx = x + (r(1) - 0.5) * (4.0 + 24.0 * u);
        let cy = y - j.high * 1.1 * (1.0 - dmath::pow(1.0 - u, 2.2));
        paint(img, Area::round(cx, cy, rr, rr), |px, py| {
            let (dx, dy) = (f64::from(px) - cx, f64::from(py) - cy);
            let d = (dx * dx + dy * dy).sqrt() / rr;
            (d < 1.0 && bayer(px, py) < (1.0 - u) * 0.85 * (1.15 - d))
                .then(|| tone(clamp01(0.96 - 0.30 * u - (dx + dy) / rr * 0.10), &ramp, 0.6, px, py))
        });
    }
    glow(
        img,
        x,
        y - 8.0,
        34.0,
        mul(own, 0.4),
        clamp01(1.0 - (j.d - j.dur) / 0.4),
        5.0,
    );
}

/// Draws one fountain of the mood's kind.
pub(super) fn fountain(kit: &Kit, img: &mut Rgb8, j: &Jet) {
    if j.d < 0.0 || j.d > j.dur + 1.3 {
        return;
    }
    let (x, y) = j.at;
    let (light, own, ramp) = (kit.light[j.k], kit.tint[j.k], &kit.ramp[j.k]);
    // how many, how long each lives, and how hard it is pulled down
    let (n, life, g) = match kit.look.fount {
        Fount::Flame => return flame(kit, img, j),
        Fount::Jet => return breath(kit, img, j),
        Fount::Sparks => (j.n, 0.50, 330.0),
        Fount::Glitter => (j.n, 0.95, 190.0),
        Fount::Paper => (j.n * 17 / 10, 1.25, 120.0),
        Fount::Snow => (j.n * 16 / 10, 1.25, 90.0),
    };
    let fade = |s: f64| clamp01(1.0 - (j.d - j.dur) / s);
    let paper = [light, own, ramp[4], [250, 246, 236]];
    let snow = [[255, 255, 255], [226, 238, 255], [190, 214, 248], light];
    match kit.look.fount {
        Fount::Glitter => stem(
            kit,
            img,
            j,
            &[
                (0.18, [150, 92, 30]),
                (0.36, [226, 156, 52]),
                (0.58, [255, 216, 110]),
                (0.82, [255, 250, 214]),
            ],
            10.0,
            0.80,
        ),
        Fount::Snow => stem(
            kit,
            img,
            j,
            &[
                (0.16, mixc(own, [150, 180, 226], 0.5)),
                (0.36, [190, 212, 246]),
                (0.58, [232, 242, 255]),
                (0.84, [255, 255, 255]),
            ],
            13.0,
            0.72,
        ),
        Fount::Paper => {
            if j.d < 0.34 {
                let e = j.d / 0.34;
                stem(
                    kit,
                    img,
                    j,
                    &[(0.2, ramp[2]), (0.45, ramp[4]), (0.75, [255, 246, 226])],
                    16.0,
                    0.55 * (1.0 - e),
                );
                glow(img, x, y - 8.0, 44.0, mul(own, 0.6), 1.0 - e, 5.0);
            }
        }
        _ => stem(
            kit,
            img,
            j,
            &[
                (0.18, mul(own, 0.62)),
                (0.36, own),
                (0.58, mixc(light, [255, 240, 200], 0.5)),
                (0.80, [255, 253, 242]),
            ],
            7.5,
            0.80,
        ),
    }
    if kit.look.fount == Fount::Snow {
        glow(
            img,
            x,
            y - 14.0,
            50.0,
            mul(mixc(own, [170, 200, 255], 0.5), 0.42),
            fade(0.4),
            6.0,
        );
    }
    let light_paper = matches!(kit.look.fount, Fount::Paper | Fount::Snow);
    let fire = [
        (0.0, [255, 252, 236]),
        (0.35, mixc(light, [255, 236, 190], 0.5)),
        (0.7, own),
        (1.0, mul(own, 0.35)),
    ];
    let gold = [
        (0.0, [255, 250, 220]),
        (0.4, [255, 214, 110]),
        (0.8, [206, 140, 46]),
        (1.0, [92, 56, 20]),
    ];
    // the tails under the sparks: two passes back, then the sparks themselves
    let passes: &[f64] = if kit.look.fount == Fount::Sparks {
        &[2.0, 1.0, 0.0]
    } else {
        &[0.0]
    };
    for &back in passes {
        for i in 0..n {
            let r = |q: i64| rnd([j.seed + 77, i, q]);
            let born = if kit.look.fount == Fount::Paper {
                dmath::pow(r(0), 1.8)
            } else {
                r(0)
            } * j.dur;
            let a = j.d - born;
            let lives = life * (0.6 + 0.6 * r(3));
            if !(0.0..lives).contains(&a) || a == 0.0 {
                continue;
            }
            let (z, u) = (r(4), a / lives);
            let mut v0 = (2.0 * g * j.high).sqrt() * (0.74 + 0.34 * r(1));
            let wide = if kit.look.fount == Fount::Sparks { 2.2 } else { 1.7 };
            let mut vx = (r(2) - 0.5) * 2.0 * j.spread * wide;
            if light_paper {
                v0 *= 1.05;
                vx = vx * 1.2 + 5.0 * dmath::sin(a * 6.0 + z * 6.0);
            }
            let (px, py) = (x + vx * a, y - v0 * a + g * a * a / 2.0);
            match kit.look.fount {
                Fount::Glitter => {
                    if dmath::sin(j.d * 24.0 + z * 40.0) > -0.1 {
                        dot(img, px, py, if z > 0.72 { light } else { ramp_at(u, &gold) }, z > 0.3);
                    }
                }
                Fount::Paper | Fount::Snow => {
                    let four = if kit.look.fount == Fount::Paper { &paper } else { &snow };
                    let c = mul(
                        four[(z * 4.0) as usize % 4],
                        0.72 + 0.28 * dmath::sin(a * 13.0 + z * 30.0),
                    );
                    dot(img, px, py, c, z > 0.35);
                    if kit.look.fount == Fount::Paper {
                        dot(img, px + 2.0, py, mul(c, 0.85), z > 0.3);
                        dot(img, px, py + 2.0, mul(c, 0.7), z > 0.7);
                    }
                }
                _ => {
                    let vy = -v0 + g * a;
                    let far = (vx * vx + vy * vy).sqrt() + 1e-3;
                    let c = ramp_at(clamp01(u + back * 0.16), &fire);
                    dot(img, px - vx / far * back * 1.6, py - vy / far * back * 1.6, c, false);
                }
            }
        }
    }
    match kit.look.fount {
        Fount::Sparks => {
            glow(img, x, y - 16.0, 54.0, mul(own, 0.60), fade(0.3), 6.0);
            glow(img, x, y - 2.0, 9.0, [255, 246, 220], fade(0.2), 4.0);
        }
        Fount::Glitter => glow(img, x, y - 14.0, 50.0, [120, 80, 24], fade(0.4), 6.0),
        _ => {}
    }
}

/// What comes down for the winner: small pieces that turn, and long streamers. `d`: seconds since it began; nothing new
/// comes down after `until`. `paper`: with the small pieces (a winner may have its own).
pub(super) fn confetti(kit: &Kit, img: &mut Rgb8, d: f64, until: f64, paper: bool) {
    if d < 0.0 {
        return;
    }
    let k = kit.win;
    let (light, own, ramp) = (kit.light[k], kit.tint[k], &kit.ramp[k]);
    let five: [Px; 5] = match kit.look.fall {
        Fall::Paper => [light, own, ramp[5], ramp[3], [252, 246, 234]],
        Fall::Foil => [[255, 236, 170], [238, 184, 74], [190, 126, 46], light, own],
        Fall::Flakes => [[255, 255, 255], [228, 240, 255], [196, 216, 250], light, own],
        Fall::Embers => [[255, 214, 90], [255, 140, 30], [226, 62, 16], light, own],
        Fall::Silver => [[248, 252, 255], [182, 206, 232], [130, 164, 204], light, own],
        Fall::Tape => [[250, 242, 220], [232, 214, 180], light, own, [206, 48, 44]],
    };
    for i in 0..if paper { 1000 } else { 0 } {
        let r = |q: i64| rnd([5, i, q]);
        let long = 2.6 + 2.2 * r(1);
        let born = if r(5) < 0.4 { r(0) * 1.1 } else { r(0) * 4.6 };
        let a = d - born;
        if a <= 0.0 || (a / long).floor() * long + born > until {
            continue;
        }
        let (z, u) = (r(4), a.rem_euclid(long) / long);
        let x = r(2) * 400.0 - 20.0 + 12.0 * dmath::sin(a * 2.2 + r(3) * 9.0) + 10.0 * u;
        let y = u * 690.0 - 30.0;
        let f = dmath::sin(a * (7.0 + 5.0 * z) + r(5) * 9.0);
        let near = 1 + i32::from(z > 0.3) + i32::from(z > 0.66);
        let w = (f.abs() * (1.2 + 1.6 * f64::from(near))).round() as i32;
        let w = w.max(1 + i32::from(near > 2));
        let c =
            f3(five[(r(6) * 5.0) as usize % 5]).map(|v| v * (0.74 + 0.30 * f.abs()) + if f > 0.9 { 50.0 } else { 0.0 });
        let (x, y) = (x as i32, y as i32);
        for a in 0..w.min(6) {
            let tilt = if f > 0.0 { a / 2 } else { 0 };
            for b in 0..near {
                put(img, x + a, y + b + tilt, u3(c.map(|v| v * (1.0 - 0.12 * f64::from(b)))));
            }
        }
    }
    let many = if matches!(kit.look.fall, Fall::Flakes | Fall::Embers) {
        9
    } else {
        18
    };
    for i in 0..many {
        let r = |q: i64| rnd([6, i, q]);
        let long = 2.9 + 1.5 * r(1);
        let born = r(0) * 2.8;
        let a = d - born;
        if a < 0.0 || (a / long).floor() * long + born > until {
            continue;
        }
        let y = a.rem_euclid(long) / long * 880.0 - 120.0;
        let x = (i as f64 * 0.618 + 0.1).rem_euclid(1.0) * 372.0 - 6.0;
        const TURN: [usize; 7] = [0, 1, 4, 1, 0, 2, 4];
        let pick = if kit.look.fall == Fall::Paper {
            TURN[i as usize % 7]
        } else {
            i as usize % 5
        };
        for n in 0..(70.0 + 70.0 * r(3)) as i32 {
            let q = f64::from(n);
            let turn = q * 0.13 + a * 5.0 + r(5) * 6.0;
            let px = x + (7.0 + 5.0 * r(4)) * dmath::sin(turn) + 5.0 * dmath::sin(q * 0.05 - a * 2.0);
            let shade = 0.92 + 0.22 * dmath::cos(turn);
            for w in 0..4 {
                let edge = if w % 3 == 0 { 0.72 } else { 1.0 };
                put(
                    img,
                    (px + f64::from(w)).floor() as i32,
                    (y - q).floor() as i32,
                    mul(five[pick], shade * edge),
                );
            }
        }
    }
}

/// What floats in the hall all the time. `t` runs through the end of the video into its start.
pub(super) fn weather(kit: &Kit, img: &mut Rgb8, t: f64) {
    let r = |seed: i64, i: i64, q: i64| rnd([seed, i, q]);
    let across = |x: f64| x.rem_euclid(f64::from(WI));
    match kit.look.weather {
        Weather::Clear => {}
        Weather::Snow => {
            for i in 0..210 {
                let size = r(91, i, 3);
                let u = (t / (5.5 - 2.6 * size) + r(91, i, 0)).rem_euclid(1.0);
                let y = u * 700.0 - 30.0;
                let sway = 13.0 * dmath::sin(u * 9.0 + r(91, i, 2) * 6.0);
                let x = across(r(91, i, 1) * 420.0 - 30.0 + sway + 16.0 * u);
                let c = if size > 0.55 { [255, 255, 255] } else { [178, 202, 246] };
                if size <= 0.82 {
                    dot(img, x, y, c, size > 0.5);
                } else {
                    for (e, g) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1)] {
                        put(img, x as i32 + e, y as i32 + g, c);
                    }
                }
            }
        }
        Weather::Embers => {
            const GLOW: [(f64, Px); 4] = [
                (0.0, [255, 226, 130]),
                (0.4, [255, 150, 40]),
                (0.8, [214, 56, 18]),
                (1.0, [90, 20, 14]),
            ];
            for i in 0..90 {
                let u = (t / (3.2 + 2.5 * r(92, i, 3)) + r(92, i, 0)).rem_euclid(1.0);
                let x = across(r(92, i, 1) * f64::from(WI) + 14.0 * dmath::sin(u * 11.0 + r(92, i, 2) * 6.0));
                if dmath::sin(t * 9.0 + r(92, i, 4) * 30.0) > -0.5 {
                    dot(
                        img,
                        x,
                        660.0 - u * 720.0,
                        ramp_at(clamp01(u * 1.1), &GLOW),
                        r(92, i, 3) > 0.6,
                    );
                }
            }
        }
        Weather::Dust => {
            for i in 0..80 {
                let u = (t / (6.0 + 4.0 * r(93, i, 3)) + r(93, i, 0)).rem_euclid(1.0);
                let x = across(r(93, i, 1) * f64::from(WI) + 10.0 * dmath::sin(u * 7.0 + r(93, i, 2) * 6.0));
                let w = dmath::sin(t * 5.0 + r(93, i, 4) * 30.0);
                if w > 0.1 {
                    let c = if w > 0.8 { [255, 248, 214] } else { [206, 150, 62] };
                    dot(img, x, u * 660.0 - 10.0, c, w > 0.93);
                }
            }
        }
        Weather::Glints => {
            const AT: [(i32, i32); 9] = [
                (14, 74),
                (24, 66),
                (148, 66),
                (158, 72),
                (26, 176),
                (12, 190),
                (134, 178),
                (36, 78),
                (60, 84),
            ];
            for (j, (x, y)) in AT.into_iter().enumerate() {
                let u = (t * 0.8 + rnd([j as i64, 5, 0])).rem_euclid(1.6);
                if u < 0.3 {
                    let x = if j % 2 == 0 { x } else { WI - 1 - x };
                    star(
                        img,
                        f64::from(x),
                        f64::from(y),
                        if u < 0.2 { 5 } else { 3 },
                        [236, 250, 255],
                        0.7,
                    );
                }
            }
        }
        Weather::Smoke => {
            let span = f64::from(Smoke::SPAN);
            let (a, b) = ((t * 7.0).rem_euclid(span) as i32, (t * 5.0).rem_euclid(span) as i32);
            change(img, Area::new(0, 0, WI, 300), |x, y, c| {
                let g = clamp01(1.0 - (f64::from(y) - 60.0).abs() / 120.0) * 0.34;
                if g <= 0.0 {
                    return c;
                }
                let n = kit.smoke[0].at(x + a, y) * 0.8 + kit.smoke[1].at(x - b, y) * 0.5;
                let g = steps(clamp01(n * g), 8.0, x, y);
                u3([0, 1, 2].map(|i| f64::from(c[i]) + g * [150.0, 116.0, 76.0][i]))
            });
        }
    }
}

/// When a word falls into the ring and leaves it again: seconds since it came, how long it falls, when it goes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stay {
    pub d: f64,
    pub drop: f64,
    pub out: f64,
}

/// Where a word of the size `(w, h)` is at a moment, `(x, y)` the middle of its feet: its left end and its top, and how much
/// wider and how much lower it is than it is painted.
pub(super) fn standing((w, h): (f64, f64), (x, y): (f64, f64), s: Stay) -> ((f64, f64), f64, f64) {
    let squash = if s.d > s.drop {
        let q = s.d - s.drop;
        1.0 - 0.16 * dmath::exp(-q * 13.0) * dmath::cos(q * 34.0)
    } else {
        1.0
    };
    let wide = if squash < 1.0 { 2.0 - squash } else { 1.0 / squash };
    let (wide, squash) = if (squash - 1.0).abs() > 0.01 {
        (wide, squash)
    } else {
        (1.0, 1.0)
    };
    ((x - w * wide / 2.0, y - h * squash + 5.0 - height(s)), wide, squash)
}

/// How high over its place it is.
fn height(s: Stay) -> f64 {
    let u = (s.d / s.drop).min(1.0);
    let q = ((s.d - s.out) / 0.16).max(0.0);
    (1.0 - u * u) * 230.0 + q * q * 330.0
}

/// Thick letters fall into the ring, stand there on their feet with a shadow, and fly out again. `(x, y)`: the middle of
/// their feet. Gives the place they stand at now, their left end and their top.
pub(super) fn stand(img: &mut Rgb8, sp: &Img<u8>, (x, y): (f64, f64), s: Stay) -> (f64, f64) {
    let w = sp.w as f64;
    let z = height(s);
    let k = 1.0 - (z / 260.0).min(1.0);
    change(img, Area::round(x, y - 1.0, w * 0.56 + 1.0, 13.0), |px, py, c| {
        let (a, b) = ((f64::from(px) - x) / (w * 0.56), (f64::from(py) - y + 1.0) / 11.0);
        if a * a + b * b < k { mul(c, 0.42) } else { c }
    });
    let (at, wide, squash) = standing((w, sp.h as f64), (x, y), s);
    let sq = if squash == 1.0 {
        sp.clone()
    } else {
        scaled(sp, wide, squash)
    };
    paste(img, &sq, at.0.round() as i32, at.1.round() as i32);
    if s.drop < s.d && s.d < s.drop + 0.5 {
        // dust from under the feet
        let e = (s.d - s.drop) / 0.5;
        for i in 0..46 {
            let r = |q: i64| rnd([w as i64, i, q]);
            let side = if i % 2 == 1 { 1.0 } else { -1.0 };
            let away = (18.0 + 50.0 * r(1)) * (1.0 - (1.0 - e) * (1.0 - e));
            let (px, py) = (x + side * (w * 0.5 * r(0) + away), y - r(2) * 16.0 * e + 2.0);
            let rr = 1.0 + 3.4 * r(3) * (1.0 - e);
            let c = mul([210, 196, 240], 0.72 + 0.28 * r(3));
            paint(img, Area::round(px, py, rr, rr), |i, j| {
                let (dx, dy) = (f64::from(i) - px, f64::from(j) - py);
                (dx * dx + dy * dy <= rr * rr && bayer(i, j) < 1.0 - e).then_some(c)
            });
        }
    }
    at
}

/// The two great cloths.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Great {
    /// The winner's, with the name.
    Winner,
    /// The house's, with the question.
    Question,
}

/// The size of the great cloths before their outline.
pub(super) const GREAT_W: i32 = 326;
/// How far from their edges, across and up, the words on them begin at the least.
pub(super) const GREAT_HEM: (i32, i32) = (12, 14);
/// The row they hang from.
pub(super) const GREAT_Y: i32 = 84;

/// Paints one of the great cloths. `name`: the ramp the winner's name is written in; `ask`: the question's two lines.
pub(super) fn great(kit: &Kit, kind: Great, name: &[Px; 7], ask: &[String]) -> Img<u8> {
    let look = kit.look;
    let win = kind == Great::Winner;
    let (w, h) = (GREAT_W, if win { 158 } else { 128 });
    let (fw, fh) = (f64::from(w), f64::from(h));
    let k = kit.win;
    let own = look.cloth_ramp(&kit.ramp[k]).to_vec();
    let whole = kit.cloth[k]
        .cut(w, h, 1.0)
        .round(180.0, if k == 0 { 200.0 } else { 440.0 });
    let ends = [(190.0, 210.0), (170.0, 430.0)];
    let ends: [_; 2] = std::array::from_fn(|k| kit.cloth[k].cut(w, h, 1.2).round(ends[k].0, ends[k].1));
    let mut a = sprite(w as usize, h as usize);
    paint(&mut a, Area::new(0, 0, w, h), |x, y| {
        let (fx, fy) = (f64::from(x), f64::from(y));
        let e = x.min(w - 1 - x).min(h - 1 - y);
        let fold = 0.035 * dmath::sin(fx * 0.21 + 1.0);
        let small = 0.02 * dmath::sin(fx * 0.57);
        let hem = match e {
            0..3 => Some(0.86),
            5 => Some(0.70),
            _ => None,
        };
        if win {
            let p = whole.at(x, y);
            let f = if look.gold_cloth {
                0.16 + 0.36 * p
            } else {
                0.37 + 0.24 * p
            } + fold
                + small;
            let f = hem.unwrap_or(if e < 5 { 0.10 } else { f });
            return Some(tone(clamp01(f), &own, if hem.is_some() { 0.5 } else { 0.6 }, x, y));
        }
        if let Some(f) = hem {
            return Some(tone(f, look.metal, 0.5, x, y));
        }
        if e < 5 {
            return Some(tone(0.10, &look.hall, 0.6, x, y));
        }
        if x == 58 || x == w - 59 {
            return Some(look.metal[4.min(look.metal.len() - 1)]);
        }
        for (k, on) in [(0, x < 58), (1, x > w - 59)] {
            if on {
                return Some(tone(
                    clamp01(0.20 + 0.34 * ends[k].at(x, y) + fold),
                    &kit.ramp[k],
                    0.6,
                    x,
                    y,
                ));
            }
        }
        let (dx, dy) = (fx - fw / 2.0, fy - fh * 0.5);
        let r = (dx * dx + dy * dy).sqrt();
        let an = dmath::atan2(dy, dx) + 0.3;
        let f = if r < 20.0 + 22.0 * dmath::cos(2.5 * an).abs() {
            0.40
        } else if (r - 74.0).abs() < 3.0 || (r - 63.0).abs() < 1.2 {
            0.42
        } else {
            0.30
        };
        Some(tone(clamp01(f + fold + small), &look.hall, 0.6, x, y))
    });
    let mut word = |txt: &str, sc: i32, y: i32, ramp: &[Px; 7]| {
        let q = slab(look, txt, sc, [ramp, ramp]);
        paste(&mut a, &q, (w - q.w as i32) / 2, y);
    };
    if win {
        let n = &kit.names[k];
        let sc = if tall_w(n, 3) <= 296 { 3 } else { 2 };
        word(n, sc, if sc == 3 { 22 } else { 28 }, name);
        word(kit.wins(), 4, 82, name);
    } else {
        let line = |i: usize| ask.get(i).map_or("", String::as_str);
        let sc = if tall_w(line(0), 3) < 300 { 3 } else { 2 };
        word(line(0), sc, 20, &look.ask);
        let y = 84;
        small(&mut a, line(1), (w / 2 + 1, y + 2), Hang::Mid, 2, [20, 12, 30], None);
        small(
            &mut a,
            line(1),
            (w / 2, y),
            Hang::Mid,
            2,
            [255, 250, 236],
            Some([12, 7, 20]),
        );
    }
    outline(&a, [10, 6, 16])
}

/// A great cloth let down by `u` (0 to 1) from its roll under the roof; it breathes, and light runs over it.
pub(super) fn hang_great(kit: &Kit, img: &mut Rgb8, a: &Img<u8>, u: f64, t: f64) {
    if u <= 0.0 {
        return;
    }
    let (w, h, y0) = (a.w as i32, a.h as i32, GREAT_Y);
    let n = ((f64::from(h) * u.min(1.0)).round() as i32).clamp(2, h);
    let x0 = (WI - w) / 2;
    // its shadow on what is behind it
    change(img, Area::new(x0 + 4, y0, x0 + w + 4, y0 + n + 8), |_, _, c| {
        mul(c, 0.5)
    });
    let shine = (t * 260.0).rem_euclid(620.0) - 60.0;
    for x in 0..w {
        let fx = f64::from(x);
        let dy = (1.5 * dmath::sin(fx * 0.035 + t * 2.2)).round() as i32;
        let f = 1.0 + 0.13 * dmath::sin(fx * 0.06 - t * 2.6);
        let f = (f * 12.0 + 0.5).floor() / 12.0;
        for y in 0..n {
            let r = y - dy;
            if !(0..n).contains(&r) {
                continue;
            }
            let p = a.px(x as usize, (h - n + r) as usize);
            if p[3] == 0 {
                continue;
            }
            let bright = (fx - shine + 0.45 * f64::from(y)).abs() < 16.0;
            let c = f3([p[0], p[1], p[2]])
                .map(|v| v * f)
                .map(|v| if bright { v * 1.22 + 14.0 } else { v });
            put(img, x0 + x, y0 + y, u3(c));
        }
    }
    let metal = kit.look.metal;
    paint(img, Area::new(x0 - 6, y0 - 8, x0 + w + 6, y0 + 3), |x, y| {
        let (i, j) = (x - x0 + 6, y - y0 + 8);
        let e = i.min(w + 11 - i);
        Some(match (e, j) {
            (4..8, _) => metal[1],
            (0, _) | (_, 0 | 10) => [10, 6, 16],
            _ => tone(clamp01(0.95 - (f64::from(j) - 3.5).abs() * 0.13), metal, 0.5, x, y),
        })
    });
    for x in [x0 + 14, x0 + w - 15] {
        paint(img, Area::new(x, 0, x + 2, y0 - 8), |i, _| {
            Some(if i == x { metal[3] } else { metal[1] })
        });
    }
}
