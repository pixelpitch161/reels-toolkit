//! The theatre round its last bow, drawn: two halves of a red velvet curtain with gold fringe that close behind it, the
//! short scalloped one along the top, and the roses that are thrown at it until only a heap of them is left.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::config::W;

use super::body::rose;
use super::lay::{Board, INK, Lay, P2, Rgb, Tone};
use super::pen::{lerp, rnd};

/// The velvet from the bottom of a fold to its edge.
const VELVET: [Rgb; 5] = [[82, 8, 30], [120, 12, 38], [164, 20, 46], [204, 34, 56], [238, 74, 78]];
const GOLD: [Rgb; 3] = [[166, 104, 18], [232, 172, 48], [255, 228, 128]];
/// Where the curtain begins (its rail), and where its hem hangs, just over the floor.
pub(super) const RAIL: f64 = 58.0;
pub(super) const HEM: f64 = 299.0;

/// The curtain at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Drapes {
    /// How far it is shut: 0 both halves are out of the picture, 1 they meet.
    pub shut: f64,
    /// How far its hem swings after its rail (pixels, plus: toward the middle).
    pub lag: f64,
    /// How far down the top one has come (0 to 1, a little over it as it bounces).
    pub drop: f64,
    /// How far up both are drawn again (0 to 1).
    pub up: f64,
    /// A clock for how it breathes (seconds).
    pub t: f64,
}

impl Drapes {
    pub fn draw(&self, l: &mut Lay) {
        let mid = 0.5 * W as f64;
        for x in 0..W as i32 {
            // both halves are the same, mirrored: `q` pixels from the picture's edge
            let side = if f64::from(x) + 0.5 < mid { 1.0 } else { -1.0 };
            let q = mid - (f64::from(x) + 0.5 - mid).abs();
            let (top, foot) = (RAIL - 300.0 * self.up, HEM - 300.0 * self.up);
            for y in top.max(0.0) as i32..=(foot + 14.0).max(0.0) as i32 {
                let v = ((f64::from(y) - RAIL + 300.0 * self.up) / (HEM - RAIL)).max(0.0);
                // where this row's leading edge is
                let edge = (mid + 7.0) * self.shut + self.lag * v * v - 5.0 * (1.0 - self.shut);
                if edge <= 1.0 {
                    continue;
                }
                let u = q / edge;
                if u >= 1.0 && self.shut < 0.985 {
                    if q - edge < 1.5 {
                        l.put(x, y, INK);
                    }
                    continue;
                }
                let u = u.min(1.0);
                // the folds get wider toward the hem, and wander a little
                let fold = TAU * (7.5 * u + 0.05 * dmath::sin(5.0 * v + 9.0 * u + 1.3 * self.t) * v);
                let wave = dmath::cos(fold + 0.5 * side);
                let deep = dmath::sin(fold + 0.5 * side);
                let hem = foot + 4.0 * wave + 1.5 * dmath::sin(1.7 * self.t + 8.0 * u);
                let yy = f64::from(y) + 0.5;
                if yy > hem {
                    if yy < hem + 1.6 {
                        l.put(x, y, INK);
                    }
                    continue;
                }
                let from = hem - yy;
                let lit = 0.5 + 0.5 * wave + 0.22 * deep;
                if from < 9.0 {
                    // the fringe: gold threads under a gold band
                    let band = from > 6.0;
                    let i = if band {
                        1 + usize::from(lit > 0.5)
                    } else {
                        ((x + i32::from(from < 2.0)) % 2) as usize + usize::from(lit > 0.75)
                    };
                    l.put(x, y, GOLD[i.min(2)]);
                    continue;
                }
                if from < 10.5 {
                    l.put(x, y, VELVET[0]);
                    continue;
                }
                // a gold edge where the halves meet
                if self.shut > 0.03 && edge - q < 5.0 {
                    let i = if edge - q < 1.2 { 0 } else { 1 + usize::from(edge - q > 3.4) };
                    l.put(x, y, GOLD[i]);
                    continue;
                }
                // under the top one it is dark
                let shade = if v < 0.17 { 1.0 } else { 0.0 } + if v < 0.12 { 1.0 } else { 0.0 };
                // (two neighbouring reds share a checkered step)
                let step = lit * 4.6 - shade + if (x + y) % 2 == 0 { 0.22 } else { -0.22 };
                l.put(x, y, VELVET[step.clamp(0.0, 4.0) as usize]);
            }
        }
        self.pelmet(l);
    }

    /// The short one along the top, in seven scallops, with a tassel between every two.
    fn pelmet(&self, l: &mut Lay) {
        if self.drop <= 0.0 {
            return;
        }
        let off = -110.0 * (1.0 - self.drop) - 300.0 * self.up;
        let n = 6.0;
        let wide = W as f64 / n;
        for x in 0..W as i32 {
            let s = (f64::from(x) + 0.5) / wide;
            let u = s.fract();
            let bow = 4.0 * u * (1.0 - u);
            let hem = RAIL + off + 13.0 + 21.0 * bow;
            for y in (RAIL - 11.0 + off).max(0.0) as i32..(hem + 2.0).max(0.0) as i32 {
                let yy = f64::from(y) + 0.5;
                let from = hem - yy;
                let up = yy - (RAIL - 11.0 + off);
                let col = if from < 0.0 {
                    INK
                } else if up < 1.4 {
                    INK
                } else if up < 7.0 {
                    GOLD[if up < 3.0 { 2 } else if up < 5.4 { 1 } else { 0 }]
                } else if from < 6.0 {
                    if from > 4.0 { GOLD[2] } else { GOLD[(x % 2) as usize] }
                } else {
                    // its folds hang in bows
                    let v = (up - 7.0) / (hem - RAIL - off + 4.0).max(1.0);
                    let w = dmath::cos(TAU * (2.6 * v / (0.35 + 0.65 * bow)) + 0.6);
                    let step = 2.1 + 1.5 * w + if (x + y) % 2 == 0 { 0.22 } else { -0.22 };
                    VELVET[step.clamp(0.0, 4.0) as usize]
                };
                l.put(x, y, col);
            }
        }
        for i in 0..=6 {
            let c = (wide * f64::from(i), RAIL + off + 13.0);
            let sway = 0.12 * dmath::sin(2.0 * self.t + f64::from(i)) + 0.03 * self.lag;
            tassel(l, c, sway);
        }
    }

    /// How dark its shadow makes the floor `y` pixels down the picture (1: not at all).
    pub fn shade(&self, y: f64) -> f64 {
        let d = y - HEM;
        if self.up > 0.05 || !(0.0..12.0).contains(&d) {
            return 1.0;
        }
        1.0 - 0.4 * self.shut.clamp(0.0, 1.0) * (1.0 - d / 12.0)
    }
}

/// A gold tassel hanging at `c`.
fn tassel(l: &mut Lay, c: P2, sway: f64) {
    let b = Board::new(c, 1.0, sway, false);
    let gold = Tone::new(GOLD[1], GOLD[0]).lit(GOLD[2]);
    l.cut(&b, gold, |c| {
        c.poly(&[(-3.0, 6.0), (3.0, 6.0), (6.0, 20.0), (-6.0, 20.0)]);
    });
    for x in [-2.5, 0.5, 3.0] {
        l.cut(&b, Tone::flat(GOLD[0]).bare(), |c| {
            c.rod((0.6 * x, 9.0), (x, 19.0), 0.9, 0.9);
        });
    }
    l.cut(&b, gold, |c| {
        c.disc((0.0, 3.0), 4.4);
    });
}

/// Rose number `i` of a heap of `n`: where it lies (from the middle of the heap's foot, for a heap one pixel wide and one high), how
/// it is turned, and whether it is on the near side. They are in the order they fall: from the foot to the top.
pub(super) fn heap(i: usize, n: usize) -> (P2, f64, bool) {
    let r = |j: u64| rnd(4000 + i as u64, j);
    let v = i as f64 / n.max(1) as f64;
    let y = 0.92 * v.sqrt() * v.sqrt() + 0.10 * r(1);
    // (a round heap)
    let half = (1.0 - y * y).max(0.0).sqrt();
    let near = i % 5 < 3;
    let x = half * (2.0 * r(2) - 1.0);
    let sink = if near { 0.16 * (1.0 - x * x) * (1.0 - y) } else { -0.12 };
    ((x, -y + sink), TAU * r(3), near)
}

/// A rose on its way from `from` to `to`: over the top in a high bow, spinning, `u` of the way.
pub(super) fn thrown(l: &mut Lay, from: P2, to: P2, high: f64, turn: f64, u: f64, k: f64) {
    let p = (
        lerp(from.0, to.0, u),
        lerp(from.1, to.1, u) - 4.0 * high * u * (1.0 - u),
    );
    rose(l, p, turn + 9.0 * (1.0 - u), k);
}

/// A loose petal rocking down.
pub(super) fn petal(l: &mut Lay, at: P2, turn: f64, k: f64) {
    let b = Board::new(at, k, turn, false);
    l.cut(&b, Tone::new([236, 54, 84], [164, 18, 60]), |c| {
        c.oval((0.0, 0.0), 3.6, 0.7 + 1.9 * dmath::sin(PI * (turn / TAU).fract()).abs());
    });
}
