//! The video itself as a bellows: a finished picture folded into sixteen pleats between two boards as tall as the
//! phone. THE BIG SQUEEZE does it to its enemy, and after a win it hugs us with it.

use bf_core::dmath;
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;

use super::kit::{lerp, mix};
use super::px::{CHROME, CREAM, DARK, INK, RIDGE, SHADE, VALLEY, WHITE, dimmed};

/// Pleats on each side of the middle, and how much of the picture one takes.
const PLEATS: usize = 8;
const SRC: f64 = W as f64 / 2.0 / PLEATS as f64;
/// How far a pleat can be shut.
const TIGHT: f64 = 0.94;
/// How wide the frame of a board is, next to the folds.
const FRAME: f64 = 9.0;
/// The keys and the buttons of the boards, in pixels.
const KEY: f64 = 23.0;
const DOT: f64 = 22.0;
/// How much light is on a board of the video, at the folds and at the edge of the phone.
const LIGHT: (f64, f64) = (0.74, 0.36);

/// The video, folded: how far its two boards are from the middle, in pixels, and the middle itself.
#[derive(Clone, Copy, Debug)]
pub(super) struct Fold {
    pub(super) half: f64,
    pub(super) mid: f64,
    /// Where the pleats of a half begin, from the middle.
    edges: [f64; PLEATS + 1],
}

impl Fold {
    /// Shut to `half` pixels on either side of `mid`. The outer pleats give way first.
    pub(super) fn new(half: f64, mid: f64) -> Fold {
        let room = half.clamp(0.0, 0.5 * W as f64);
        let shut = |k: usize, q: f64| (q * dmath::pow((k as f64 + 0.5) / PLEATS as f64, 1.6)).min(TIGHT);
        let wide = |q: f64| (0..PLEATS).map(|k| SRC * (1.0 - shut(k, q))).sum::<f64>();
        let (mut a, mut b) = (0.0, 400.0);
        for _ in 0..40 {
            let q = 0.5 * (a + b);
            if wide(q) > room {
                a = q;
            } else {
                b = q;
            }
        }
        let mut edges = [0.0; PLEATS + 1];
        for k in 0..PLEATS {
            edges[k + 1] = edges[k] + SRC * (1.0 - shut(k, a));
        }
        Fold { half, mid, edges }
    }

    /// Where the column `x` of the picture is now.
    pub(super) fn x(&self, x: f64) -> f64 {
        let q = x - 0.5 * W as f64;
        let k = ((q.abs() / SRC) as usize).min(PLEATS - 1);
        let u = (q.abs() / SRC - k as f64).clamp(0.0, 1.0);
        self.mid + q.signum() * lerp(self.edges[k], self.edges[k + 1], u)
    }

    /// Folds `img`. `down` says how far a key (or a button) is pressed: the board (0 the buttons, 1 the keys) and
    /// which one from the top.
    pub(super) fn lay(&self, img: &mut Img<u8>, down: impl Fn(usize, i64) -> f64) {
        let src = img.data.clone();
        let c = img.c;
        let most = self.edges[PLEATS];
        for x in 0..W {
            let q = x as f64 + 0.5 - self.mid;
            let (side, q) = (q > 0.0, q.abs());
            if q >= most.min(self.half) {
                self.board(img, x, side, q - self.half.min(most), &down);
                continue;
            }
            let k = (0..PLEATS).find(|&k| q < self.edges[k + 1]).unwrap_or(PLEATS - 1);
            let w = (self.edges[k + 1] - self.edges[k]).max(0.5);
            let u = (q - self.edges[k]) / w;
            // 0: it lies open; 1: it is shut
            let f = 1.0 - w / SRC;
            let from = 0.5 * W as f64 + if side { 1.0 } else { -1.0 } * (k as f64 + u) * SRC;
            let sx = (from as usize).min(W - 1);
            let ridge = 1.0 - (2.0 * u - 1.0).abs();
            let lit = (u < 0.5) != side;
            // the folds stand up: their tops and their feet are a row of teeth
            let z = if f < 0.02 {
                0.0
            } else {
                2.0 + 13.0 * (0.12 + 1.25 * f).min(1.0)
            };
            let up = (ridge * z).round() as i64;
            let top = ((1.0 - ridge) * z * 1.2).round() as i64;
            let light = if lit {
                1.0 + 0.16 * (3.0 * f).min(1.0) + 0.06 * f
            } else {
                1.0 - 0.2 * (4.0 * f).min(1.0) - 0.30 * f
            };
            let valley = f > 0.02 && u * w < 1.0;
            let peak = f > 0.02 && (u - 0.5).abs() * w < 0.6;
            // (the board's shadow lies on the last ones)
            let shade = 1.0 - 0.45 * (1.0 - (most.max(self.half) - q) / 11.0).max(0.0);
            for y in 0..H {
                let i = (y * W + x) * c;
                let (yy, sy) = (y as i64, y as i64 - up);
                let col = if yy < top || yy >= H as i64 - top || sy < 0 {
                    INK
                } else {
                    let j = (sy as usize * W + sx) * c;
                    let mut p = [0, 1, 2].map(|n| f64::from(src[j + n]) * light);
                    if !lit && f > 0.1 {
                        // (a dark picture's dark side is still there)
                        let least = [44.0, 38.0, 52.0];
                        p = std::array::from_fn(|n| p[n].max(least[n] * (f * 1.4).min(1.0)));
                    }
                    if valley {
                        p = mix(p, VALLEY, 0.35 + 0.35 * f);
                    }
                    if peak {
                        p = mix(p, [255.0, 236.0, 250.0], 0.10 + 0.32 * f);
                        if f > 0.06 && (yy < top + 9 || yy >= H as i64 - top - 9) {
                            p = CHROME;
                        }
                    }
                    p
                };
                for (n, v) in col.iter().enumerate() {
                    img.data[i + n] = (v * shade).clamp(0.0, 255.0) as u8;
                }
            }
        }
    }

    /// One column of a board, `q` pixels out from the folds.
    fn board(&self, img: &mut Img<u8>, x: usize, keys: bool, q: f64, down: &impl Fn(usize, i64) -> f64) {
        let c = img.c;
        for y in 0..H {
            let col = if q < FRAME + 6.0 && !(26..H - 26).contains(&y) {
                if q < 1.0 || q > FRAME + 5.0 || y == 26 || y == H - 27 {
                    INK
                } else if y % (H - 26) < 5 {
                    [255.0; 3]
                } else {
                    CHROME
                }
            } else if q < 1.0 {
                RIDGE
            } else if q < FRAME - 1.0 {
                if y % 9 < 3 && (3.0..6.0).contains(&q) {
                    [96.0, 16.0, 84.0]
                } else {
                    DARK
                }
            } else if q < FRAME + 1.0 {
                INK
            } else {
                // (as tall as the phone, and never so bright that the picture flashes: the hall's light falls off
                // outward)
                let u = q - FRAME - 1.0;
                let light = lerp(LIGHT.0, LIGHT.1, (u / 130.0).min(1.0));
                let p = if keys {
                    key(u, y as f64, |i| down(1, i))
                } else {
                    dot(u, y as f64, |i| down(0, i))
                };
                [p[0] * light, p[1] * light * 0.97, p[2] * light]
            };
            let i = (y * W + x) * c;
            for (n, v) in col.iter().enumerate() {
                img.data[i + n] = v.clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// Folds one half of a VS card, the one above its divider (`above`) or below it: pleats across the divider's way, two
/// boards that push them together along it. `half` is how far each is from the middle of that half, in pixels. The divider:
/// its left end `da` and its direction `d`; `mid`: how far along it the middle of the half is (its big ball and its name are
/// on both sides of it).
pub(super) fn half_card(img: &mut Img<u8>, above: bool, half: f64, (da, d): ([f64; 2], [f64; 2]), mid: f64) {
    let n = [d[1], -d[0]];
    // how much of the picture is on each side
    let all = 330.0;
    if half >= all {
        return;
    }
    let k = half / all;
    let src = img.data.clone();
    let c = img.c;
    let wide = all / PLEATS as f64;
    let f = 1.0 - k;
    let z = 3.0 + 11.0 * f;
    // (his half goes on beyond the picture's edges: the last few pixels, there and back)
    let turn = |v: f64, n: usize| -> usize {
        let most = n as f64 - 1.0;
        let off = (-v).max(v - most);
        if off <= 0.0 {
            return v as usize;
        }
        let back = 16.0 - ((off.rem_euclid(32.0)) - 16.0).abs();
        (if v < 0.0 { back } else { most - back }) as usize
    };
    let read = |s: f64, m: f64| -> V3 {
        let (x, y) = (da[0] + s * d[0] + m * n[0], da[1] + s * d[1] + m * n[1]);
        let i = (turn(y, H) * W + turn(x, W)) * c;
        [0, 1, 2].map(|j| f64::from(src[i + j]))
    };
    let sgn = if above { 1.0 } else { -1.0 };
    for y in 0..H {
        for x in 0..W {
            let q = (x as f64 + 0.5 - da[0], y as f64 + 0.5 - da[1]);
            let m = q.0 * n[0] + q.1 * n[1];
            if m * sgn < 2.0 {
                continue;
            }
            let s = q.0 * d[0] + q.1 * d[1] - mid;
            let far = s.abs();
            let col = if far < half {
                let v = far / k / wide;
                let u = v - v.floor();
                let ridge = 1.0 - (2.0 * u - 1.0).abs();
                // the folds' ends stand up along the divider
                let up = m * sgn - 2.0 - (1.0 - ridge) * z;
                let lit = (u < 0.5) != (s > 0.0);
                if up < 0.0 {
                    INK
                } else if up < 7.0 && ridge > 0.7 {
                    CHROME
                } else {
                    let p = read(mid + s / k, m - sgn * ridge * z * 0.6);
                    let p = p.map(|v| v * if lit { 1.0 + 0.2 * f } else { 1.0 - 0.45 * f });
                    let w = wide * k;
                    if u * w < 1.2 {
                        mix(p, VALLEY, 0.3 + 0.5 * f)
                    } else if (u - 0.5).abs() * w < 1.0 {
                        mix(p, [255.0, 236.0, 250.0], 0.2 + 0.4 * f)
                    } else {
                        p
                    }
                }
            } else {
                let q = far - half;
                let along = m * sgn;
                if q < 1.5 {
                    RIDGE
                } else if q < FRAME + 1.0 {
                    if along < 26.0 { CHROME } else { DARK }
                } else if q < FRAME + 3.0 || along < 3.0 {
                    INK
                } else if (s > 0.0) == above {
                    dot(q - FRAME - 3.0, along + 6.0, |_| 0.0)
                } else {
                    key(q - FRAME - 3.0, along + 4.0, |_| 0.0)
                }
            };
            let i = (y * W + x) * c;
            for (j, v) in col.iter().enumerate() {
                img.data[i + j] = v.clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// The colour of the board of keys, `u` out and `y` down.
fn key(u: f64, y: f64, down: impl Fn(i64) -> f64) -> V3 {
    let i = (y / KEY).floor();
    let r = y - KEY * i;
    let m = i as i64;
    // a black one lies over the line between two white ones
    let b = ((y + 0.5 * KEY) / KEY).floor() as i64;
    let off = y - KEY * b as f64;
    if u < 44.0 && b > 0 && off.abs() <= 6.0 && !matches!(b.rem_euclid(7), 3 | 0) {
        return if off <= -5.0 || off >= 5.0 || u > 42.5 {
            INK
        } else if off < -3.5 {
            [104.0, 96.0, 124.0]
        } else if off < 3.0 {
            [48.0, 40.0, 60.0]
        } else {
            [30.0, 24.0, 40.0]
        };
    }
    let d = down(m);
    if r < 1.0 {
        [126.0, 116.0, 140.0]
    } else if d > 0.0 {
        // it is pressed: there is light under it
        let c = if r < 5.0 {
            [176.0, 70.0, 150.0]
        } else {
            [255.0, 176.0, 232.0]
        };
        mix(WHITE, c, d.min(1.0))
    } else if r < 2.0 {
        [255.0; 3]
    } else if r > KEY - 3.0 {
        [214.0, 206.0, 214.0]
    } else {
        WHITE
    }
}

/// The colour of the board of buttons.
fn dot(u: f64, y: f64, down: impl Fn(i64) -> f64) -> V3 {
    let col = (u / DOT).floor();
    let y = y + 8.0 * col;
    let row = (y / 21.0).floor();
    let (du, dv) = (u - DOT * col - 11.0, y - 21.0 * row - 10.5);
    let d = if col < 3.0 {
        down(row as i64 * 3 + col as i64)
    } else {
        0.0
    };
    let r = dmath::hypot(du, dv);
    if d > 0.3 {
        let r = dmath::hypot(du, dv - 1.5);
        return if r < 6.5 {
            if du + dv < -4.0 {
                [255.0, 226.0, 248.0]
            } else {
                [255.0, 120.0, 220.0]
            }
        } else if r < 9.0 {
            INK
        } else {
            CREAM
        };
    }
    if r < 8.4 {
        if r > 7.2 {
            [96.0, 84.0, 112.0]
        } else if du + dv < -5.5 {
            [255.0; 3]
        } else if du + dv > 6.0 {
            [206.0, 180.0, 220.0]
        } else {
            [206.0, 222.0, 236.0]
        }
    } else if dmath::hypot(du - 1.0, dv - 3.0) < 8.6 {
        dimmed(SHADE, 0.92)
    } else {
        CREAM
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MID: f64 = 0.5 * W as f64;

    /// Wide open, every column is where it was; shut, they are all between the two boards and none has passed another.
    #[test]
    fn a_fold_keeps_the_columns_in_order_between_its_boards() {
        let open = Fold::new(MID, MID);
        for half in [30.0, 80.0, 112.0, 170.0] {
            let shut = Fold::new(half, MID + 9.0);
            let mut last = f64::MIN;
            for x in 0..=W {
                let x = x as f64;
                assert!((open.x(x) - x).abs() < 1e-6, "{x}");
                let now = shut.x(x);
                assert!(
                    now >= last && (now - MID - 9.0).abs() <= half + 1e-6,
                    "{half}: {x} is at {now}"
                );
                last = now;
            }
            // the middle, where he is, gives way last
            let wide = |k: usize| shut.edges[k + 1] - shut.edges[k];
            assert!((1..PLEATS).all(|k| wide(k) <= wide(k - 1) + 1e-9), "{half}");
        }
    }

    /// Folding a picture paints every pixel between the edges of the video, and nothing at all when it is wide open.
    #[test]
    fn a_folded_picture_has_two_boards_and_an_open_one_is_untouched() {
        let grey = Img::<u8>::filled(W, H, &[90, 90, 90]);
        let at = |i: &Img<u8>, x: usize, y: usize| [0, 1, 2].map(|n| i.data[(y * W + x) * i.c + n]);
        let mut open = grey.clone();
        Fold::new(206.0, MID).lay(&mut open, |_, _| 0.0);
        assert!(open.data == grey.data);
        let mut shut = grey.clone();
        Fold::new(80.0, MID).lay(&mut shut, |_, _| 0.0);
        assert!((0..H).all(|y| at(&shut, 20, y) != [90; 3] && at(&shut, W - 20, y) != [90; 3]));
        // a key that is pressed looks pressed
        let mut chord = grey.clone();
        Fold::new(80.0, MID).lay(&mut chord, |side, i| f64::from(side == 1 && i == 9));
        assert!(chord.data != shut.data);
    }

    /// The VS card's fold touches the enemy's half alone.
    #[test]
    fn the_card_is_folded_on_one_side_of_its_divider() {
        use bf_picture::title::layout::{DA, dd, normal};
        let grey = Img::<u8>::filled(W, H, &[90, 90, 90]);
        for above in [true, false] {
            let mut img = grey.clone();
            half_card(&mut img, above, 150.0, (DA, dd()), if above { 250.0 } else { 175.0 });
            let mut changed = 0;
            for y in 0..H {
                for x in 0..W {
                    let i = (y * W + x) * img.c;
                    if img.data[i..i + 3] != grey.data[i..i + 3] {
                        let n = normal();
                        let m = (x as f64 + 0.5 - DA[0]) * n[0] + (y as f64 + 0.5 - DA[1]) * n[1];
                        assert!((m > 0.0) == above, "{x}, {y}");
                        changed += 1;
                    }
                }
            }
            assert!(changed > W * H / 4);
            let mut open = grey.clone();
            half_card(&mut open, above, 330.0, (DA, dd()), 250.0);
            assert!(open.data == grey.data);
        }
    }
}
