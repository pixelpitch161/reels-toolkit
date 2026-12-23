//! The theatre round its last bow, drawn: two halves of a red velvet curtain with gold fringe that close behind it, the
//! short scalloped one along the top, and the roses that are thrown at it until only a heap of them is left.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::config::W;

use super::lay::{Board, INK, Lay, P2, Rgb, Tone};
use super::pen::{lerp, rnd};

/// The velvet from the bottom of a fold to its edge.
const VELVET: [Rgb; 5] = [[82, 8, 30], [120, 12, 38], [164, 20, 46], [204, 34, 56], [238, 74, 78]];
const GOLD: [Rgb; 3] = [[166, 104, 18], [232, 172, 48], [255, 228, 128]];
/// Where the curtain begins: its rail (the row of the picture).
const RAIL: f64 = 58.0;
/// How far it is drawn up when it is gone.
const AWAY: f64 = 330.0;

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
    /// The row its hem hangs in, just over the floor.
    pub hem: f64,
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
            let (top, foot) = (RAIL - AWAY * self.up, self.hem - AWAY * self.up);
            for y in top.max(0.0) as i32..=(foot + 14.0).max(0.0) as i32 {
                let v = ((f64::from(y) - top) / (self.hem - RAIL).max(1.0)).max(0.0);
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
                    let i = if edge - q < 1.2 {
                        0
                    } else {
                        1 + usize::from(edge - q > 3.4)
                    };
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
        let off = -110.0 * (1.0 - self.drop) - AWAY * self.up;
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
                    GOLD[if up < 3.0 {
                        2
                    } else if up < 5.4 {
                        1
                    } else {
                        0
                    }]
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
        let d = y - self.hem;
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

/// One rose of the heap: where it lies in a heap one pixel wide to each side and one high, over the middle of its foot; how it is
/// turned, how big it is; whether it is on the near side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rose {
    pub at: P2,
    pub turn: f64,
    pub k: f64,
    pub near: bool,
    /// Red, or for a change a pale one.
    pub pale: bool,
}

/// Rose number `i` of a heap of `n`, in the order they fall: from the foot to the top.
pub(super) fn heap(i: usize, n: usize) -> Rose {
    let r = |j: u64| rnd(4000 + i as u64, j);
    let near = i % 7 < 5;
    // (the heap is widest at its foot, and as round as a loaf)
    let y = (i as f64 + 0.5) / n.max(1) as f64;
    let y = y * (0.55 + 0.45 * y);
    let half = (1.0 - y * y).max(0.0).sqrt();
    // (one after the other to and fro across it, so that they lie evenly)
    let across = 2.0 * (i as f64 * 0.618_034).fract() - 1.0;
    let x = half * (across + 0.12 * (r(2) - 0.5));
    let sink = if near { 0.09 * (1.0 - x * x) * (1.0 - y) } else { -0.10 };
    Rose {
        at: (x, sink - y),
        turn: TAU * r(3),
        k: 0.9 + 0.28 * r(4),
        near,
        pale: i % 9 == 4,
    }
}

/// The stalk of a rose whose bloom is at `at`.
pub(super) fn stalk(l: &mut Lay, at: P2, turn: f64, k: f64) {
    if k <= 0.1 {
        return;
    }
    let b = Board::new(at, k, turn, false);
    l.cut(&b, Tone::new([52, 158, 88], [24, 100, 66]), |c| {
        c.rod((3.0, 0.0), (15.0, 1.5), 2.2, 1.8);
        c.poly(&[(8.0, 1.0), (11.0, 6.5), (14.0, 1.5)]);
    });
}

/// The bloom of a rose, seen from the front: petals round a dark heart.
pub(super) fn bloom(l: &mut Lay, at: P2, turn: f64, k: f64, pale: bool) {
    if k <= 0.1 {
        return;
    }
    let [col, dark, light, heart]: [Rgb; 4] = if pale {
        [[255, 158, 188], [214, 84, 134], [255, 222, 232], [176, 44, 100]]
    } else {
        [[226, 40, 72], [150, 16, 58], [255, 122, 134], [104, 8, 44]]
    };
    let b = Board::new(at, k, turn, false);
    let all = l.cut(&b, Tone::new(col, dark).lit(light), |c| {
        for i in 0..5 {
            let a = TAU * f64::from(i) / 5.0;
            c.disc((3.4 * dmath::cos(a), 3.4 * dmath::sin(a)), 3.9);
        }
    });
    for (r, from, to) in [(4.6, 0.2, 2.5), (4.4, 3.3, 5.3), (2.2, 1.2, 4.2)] {
        l.cut_on(&b, &all, Tone::flat(dark), |c| {
            let p = |a: f64| (r * dmath::cos(a), r * dmath::sin(a));
            for i in 0..4 {
                let a = |j: i32| lerp(from, to, f64::from(j) / 4.0);
                c.rod(p(a(i)), p(a(i + 1)), 1.1, 1.1);
            }
        });
    }
    l.cut_on(&b, &all, Tone::flat(heart), |c| {
        c.disc((0.0, 0.0), 1.3);
    });
}

/// A rose on its way from `from` to `to`: over the top in a high bow, spinning, `u` of the way.
pub(super) fn thrown(l: &mut Lay, from: P2, to: P2, high: f64, turn: f64, u: f64, k: f64) {
    let p = (
        lerp(from.0, to.0, u),
        lerp(from.1, to.1, u) - 4.0 * high * u * (1.0 - u),
    );
    let turn = turn + 9.0 * (1.0 - u);
    stalk(l, p, turn, k);
    bloom(l, p, turn, k, false);
}

/// A loose petal rocking down.
pub(super) fn petal(l: &mut Lay, at: P2, turn: f64, k: f64) {
    let b = Board::new(at, k, turn, false);
    l.cut(&b, Tone::new([236, 54, 84], [164, 18, 60]), |c| {
        c.oval((0.0, 0.0), 3.6, 0.7 + 1.9 * dmath::sin(PI * (turn / TAU).fract()).abs());
    });
}
