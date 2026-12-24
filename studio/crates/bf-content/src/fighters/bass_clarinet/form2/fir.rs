//! The Christmas tree of TIMBER, drawn: stacked skirts of green with snow on their points, baubles that go round with it, a
//! red pot. It stands on its board's origin and is drawn along its own axis, so that it can lean, sway and lie down without a
//! turned bitmap. With it: the satin ribbon, and what is left of the tree when all its needles have come off.

use bf_core::dmath::{self, PI, TAU};

use super::lay::{Board, Cut, Lay, P2, Rgb, Tone};
use super::pen::{lerp, rnd};
use super::soldier::star;

const GREEN: [Rgb; 3] = [[28, 108, 76], [38, 134, 86], [54, 160, 98]];
const DEEP: [Rgb; 3] = [[14, 68, 62], [18, 84, 66], [26, 104, 72]];
const SPRIG: Rgb = [122, 214, 132];
const SNOW: Rgb = [242, 249, 255];
const SNOW_SHADE: Rgb = [182, 204, 240];
const POT: Tone = Tone::new([206, 66, 62], [130, 32, 50]).lit([255, 140, 118]);
const TRUNK: Tone = Tone::new([132, 82, 52], [82, 46, 38]).lit([186, 128, 84]);
const TINSEL: Rgb = [255, 214, 92];
/// The baubles' colours, their shades.
pub(super) const BALLS: [[Rgb; 2]; 4] = [
    [[238, 48, 66], [132, 18, 52]],
    [[255, 206, 70], [178, 112, 24]],
    [[255, 112, 176], [170, 46, 116]],
    [[92, 184, 255], [34, 88, 184]],
];
pub(super) const RIBBON: Tone = Tone::new([232, 32, 60], [146, 12, 48]).lit([255, 122, 128]);

/// The tree at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Fir {
    /// How tall it is (pixels, from its foot to its tip) and how many skirts it has.
    pub tall: f64,
    pub skirts: usize,
    /// How much wider than usual it is.
    pub wide: f64,
    /// How far it has turned round (radians), and how much further its tip has than its foot.
    pub turn: f64,
    pub twist: f64,
    /// How far its tip hangs to the side of its axis (pixels).
    pub bend: f64,
    /// How fast it turns (radians a second): its baubles are drawn long.
    pub spin: f64,
    /// How much of its needles are still on it (1 all, 0 it is bare).
    pub leafy: f64,
    pub pot: bool,
    /// How bright its baubles are lit (0 to 1).
    pub lit: f64,
}

impl Fir {
    pub fn new(tall: f64, skirts: usize) -> Fir {
        Fir {
            tall,
            skirts,
            wide: 1.0,
            turn: 0.0,
            twist: 0.0,
            bend: 0.0,
            spin: 0.0,
            leafy: 1.0,
            pot: true,
            lit: 0.0,
        }
    }

    /// The point `x` pixels beside its axis at height `y` over its foot, on the board.
    fn at(&self, x: f64, y: f64) -> P2 {
        let u = (y / self.tall.max(1.0)).max(0.0);
        (x + self.bend * u * u, -y)
    }

    /// Where its tip is on the picture.
    pub fn tip(&self, b: &Board) -> P2 {
        b.at(self.at(0.0, self.tall))
    }

    /// The place on its bark `u` of the way up, on the picture.
    pub fn bark(&self, b: &Board, u: f64) -> P2 {
        b.at(self.at(0.0, u * self.tall))
    }

    fn pot_r(&self) -> f64 {
        (0.10 * self.tall).clamp(7.0, 18.0)
    }

    /// Half the width of its lowest skirt.
    pub fn half(&self) -> f64 {
        (0.30 * self.tall + 14.0) * self.wide
    }

    /// Skirt `i` from below: half its width, the height of its hem, the height of its top.
    fn skirt(&self, i: usize) -> (f64, f64, f64) {
        let n = self.skirts.max(2) as f64;
        let foot = 1.7 * self.pot_r();
        let run = self.tall - foot;
        let t = i as f64 / n;
        let hem = foot + run * t * 0.96;
        let top = if i + 1 == self.skirts.max(2) {
            self.tall
        } else {
            hem + run / n * 1.75
        };
        (self.half() * (1.0 - 0.80 * t), hem, top)
    }

    pub fn draw(&self, l: &mut Lay, b: &Board) {
        let r = self.pot_r();
        if self.pot {
            l.cut(b, POT.deep(3), |c| {
                c.poly(&[(-r, -0.9 * r), (r, -0.9 * r), (0.72 * r, 0.5 * r), (-0.72 * r, 0.5 * r)]);
            });
            l.cut(b, POT, |c| {
                c.rod((-1.05 * r, -0.95 * r), (1.05 * r, -0.95 * r), 0.42 * r, 0.42 * r);
            });
        }
        let bare = self.leafy < 0.98;
        l.cut(b, TRUNK, |c| {
            let top = if bare { 0.97 } else { 0.3 };
            let w = 0.8 * r;
            let p: Vec<(P2, f64)> = (0..=8)
                .map(|i| {
                    let u = top * f64::from(i) / 8.0;
                    (self.at(0.0, lerp(0.85 * r, self.tall, u)), w * (1.0 - 0.72 * u))
                })
                .collect();
            c.tube(&p);
        });
        if bare {
            self.sticks(l, b);
        }
        if self.leafy <= 0.02 {
            return;
        }
        for i in 0..self.skirts.max(2) {
            // (the lowest ones lose their needles first)
            let u = i as f64 / self.skirts.max(2) as f64;
            let k = ((self.leafy * 1.6 - (1.0 - u) * 0.6).clamp(0.0, 1.0)).sqrt();
            if k > 0.12 {
                self.draw_skirt(l, b, i, k);
            }
        }
    }

    fn draw_skirt(&self, l: &mut Lay, b: &Board, i: usize, k: f64) {
        let (w, hem, top) = self.skirt(i);
        let w = w * k;
        let n = self.skirts.max(2);
        let turn = self.turn + self.twist * i as f64 / n as f64;
        // its points go round with it: a tooth is at a fixed angle of the skirt
        let teeth = (w / 3.1).round().clamp(5.0, 18.0);
        let sag = 0.17 * w;
        let deep = (4.0 + 0.02 * self.tall).min(8.0);
        let hem_at = |a: f64, out: f64| self.at(w * out * dmath::sin(a), hem - sag * dmath::cos(a));
        let steps = 6 * teeth as usize;
        let zig = |a: f64| {
            let v = ((a + turn) * teeth / TAU).rem_euclid(1.0);
            1.0 - (2.0 * v - 1.0).abs()
        };
        let mut edge: Vec<P2> = (0..=steps)
            .map(|j| {
                let a = -0.5 * PI + PI * j as f64 / steps as f64;
                let p = hem_at(a, 1.0);
                (p.0, p.1 - deep * (1.0 - zig(a)))
            })
            .collect();
        let mid = 0.5 * (top + hem);
        edge.push(self.at(0.44 * w, mid));
        edge.push(self.at(0.0, top));
        edge.push(self.at(-0.44 * w, mid));
        let tone = Tone::new(GREEN[i % 3], DEEP[i % 3]).lit(SPRIG).deep(2);
        let skirt = l.cut(b, tone, |c| {
            c.poly(&edge);
        });
        // its shade side, and under the skirt above it
        l.cut_on(b, &skirt, Tone::flat(DEEP[i % 3]), |c| {
            c.poly(&[
                self.at(0.10 * w, top),
                self.at(0.44 * w, mid + 4.0),
                self.at(1.2 * w, hem + 4.0),
                self.at(1.1 * w, hem - 14.0),
                self.at(0.62 * w, hem - 14.0),
                self.at(0.46 * w, hem + 0.2 * (top - hem)),
            ]);
            if i + 1 < n {
                let (w2, hem2, _) = self.skirt(i + 1);
                let p: Vec<P2> = (0..=12)
                    .map(|j| {
                        let a = -0.5 * PI + PI * f64::from(j) / 12.0;
                        self.at(1.05 * k * w2 * dmath::sin(a), hem2 - 0.17 * w2 * dmath::cos(a) - 6.0)
                    })
                    .collect();
                c.poly(&p);
            }
        });
        // sprigs: short light strokes that go round too
        if self.tall > 55.0 {
            for j in 0..(teeth as u64 * 2) {
                let a = (TAU * rnd(31 * i as u64 + j, 5) - turn).rem_euclid(TAU) - PI;
                if a.abs() > 1.35 {
                    continue;
                }
                let v = 0.25 + 0.5 * rnd(31 * i as u64 + j, 6);
                let p = self.at(
                    w * lerp(0.92, 0.35, v) * dmath::sin(a),
                    lerp(hem, top, 0.8 * v) - sag * dmath::cos(a) * (1.0 - v),
                );
                let light = if a < 0.35 { GREEN[(i + 1) % 3] } else { GREEN[i % 3] };
                l.cut_on(b, &skirt, Tone::flat(if a < -0.3 { SPRIG } else { light }), |c| {
                    c.rod(p, (p.0 + 0.1 * p.0.clamp(-20.0, 20.0), p.1 + 4.0), 1.2, 1.0);
                });
            }
            // a string of gold beads from side to side
            for j in 0..=22 {
                let a = -1.35 + 2.7 * f64::from(j) / 22.0;
                let u = 0.34 + 0.10 * dmath::sin(2.0 * a + 1.3 * i as f64);
                let p = self.at(
                    w * lerp(1.0, 0.44, 2.0 * u) * dmath::sin(a),
                    lerp(hem, top, u) - sag * dmath::cos(a) * 0.8,
                );
                l.cut_on(
                    b,
                    &skirt,
                    Tone::flat(if j % 2 == 0 { TINSEL } else { [206, 140, 34] }),
                    |c| {
                        c.disc(p, 1.1);
                    },
                );
            }
        }
        // snow on the points
        if self.tall > 45.0 {
            for j in 0..teeth as i32 {
                let a = (TAU * (f64::from(j) + 0.5) / teeth - turn + PI).rem_euclid(TAU) - PI;
                if a.abs() > 1.5 {
                    continue;
                }
                let p = hem_at(a, 0.985);
                l.cut(b, Tone::flat(if a > 0.7 { SNOW_SHADE } else { SNOW }).bare(), |c| {
                    c.disc((p.0, p.1 - 2.0), 1.9);
                });
            }
            self.baubles(l, b, i, w, hem, top, turn);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn baubles(&self, l: &mut Lay, b: &Board, i: usize, w: f64, hem: f64, top: f64, turn: f64) {
        let n = if w > 40.0 {
            7
        } else if w > 24.0 {
            5
        } else {
            4
        };
        let r = 3.1 + self.tall / 85.0;
        // (how far they go while the shutter is open)
        let smear = (self.spin.abs() * 0.028).min(0.9);
        for j in 0..n {
            let a = (TAU * (f64::from(j) + 0.37 * i as f64) / f64::from(n) - turn + PI).rem_euclid(TAU) - PI;
            if a.abs() > 1.3 {
                continue;
            }
            let on = |a: f64| {
                let p = self.at(
                    0.80 * w * dmath::sin(a),
                    lerp(hem, top, 0.10) - 0.17 * w * dmath::cos(a) + 3.0,
                );
                // (their string is at the hem; they hang where down is)
                (p.0, p.1)
            };
            let [col, dark] = BALLS[(j as usize + i) % 4];
            let col = if self.lit > 0.0 {
                col.map(|v| lerp(f64::from(v), 255.0, 0.45 * self.lit) as u8)
            } else {
                col
            };
            let p = on(a);
            let q = on((a + smear * self.spin.signum()).clamp(-1.35, 1.35));
            l.cut(b, Tone::new(col, dark), |c| {
                c.rod(p, q, 2.0 * r, 2.0 * r * (1.0 - 0.5 * smear));
            });
            l.cut(b, Tone::flat([255, 255, 255]).bare(), |c| {
                c.disc((p.0 - 0.34 * r, p.1 - 0.36 * r), 0.32 * r);
            });
        }
    }

    /// What it is under its needles: a few sorry sticks.
    fn sticks(&self, l: &mut Lay, b: &Board) {
        for i in 0..2 * self.skirts.max(2) {
            let u = 0.22 + 0.7 * i as f64 / (2 * self.skirts.max(2)) as f64;
            let x = if i % 2 == 0 { -1.0 } else { 1.0 };
            let long = 0.62 * self.half() * (1.05 - u);
            let from = self.at(0.0, u * self.tall);
            let to = self.at(x * long, (u + 0.07) * self.tall);
            let fork = self.at(0.62 * x * long, (u + 0.10) * self.tall);
            l.cut(b, TRUNK, |c| {
                c.rod(from, to, 4.2, 2.2);
                let m = ((from.0 + to.0) * 0.5, (from.1 + to.1) * 0.5);
                c.rod(m, fork, 2.6, 1.8);
            });
        }
    }
}

/// One bauble by itself, `r` pixels.
pub(super) fn bauble(l: &mut Lay, at: P2, r: f64, which: usize, turn: f64) {
    if r < 0.6 {
        return;
    }
    let [col, dark] = BALLS[which % 4];
    let b = Board::new(at, 1.0, turn, false);
    l.cut(&b, Tone::flat(TINSEL), |c| {
        c.rod((0.0, -r), (0.0, -r - 1.6), 0.7 * r, 0.6 * r);
    });
    l.cut(&Board::new(at, 1.0, 0.0, false), Tone::new(col, dark), |c| {
        c.disc((0.0, 0.0), r);
    });
    l.cut(&b, Tone::flat(TINSEL).bare(), |c| {
        c.rod((-0.8 * r, 0.1 * r), (0.8 * r, 0.1 * r), 0.24 * r, 0.24 * r);
    });
    l.cut(
        &Board::new(at, 1.0, 0.0, false),
        Tone::flat([255, 255, 255]).bare(),
        |c| {
            c.disc((-0.34 * r, -0.36 * r), 0.3 * r);
        },
    );
}

/// The star that was on its tip.
pub(super) fn gold_star(l: &mut Lay, at: P2, turn: f64, r: f64) {
    if r < 1.0 {
        return;
    }
    let b = Board::new(at, 1.0, turn, false);
    l.cut(
        &b,
        Tone::new([255, 214, 70], [196, 128, 24]).lit([255, 246, 176]),
        |c| {
            c.poly(&star((0.0, 0.0), r, 0.45 * r, 5));
        },
    );
}

/// A satin ribbon through the points, `w` pixels wide, waving in itself.
pub(super) fn ribbon(l: &mut Lay, p: &[P2], w: f64) {
    let b = Board::new((0.0, 0.0), 1.0, 0.0, false);
    if p.len() < 2 {
        return;
    }
    let mut c = Cut::new(&b);
    let t: Vec<(P2, f64)> = p.iter().map(|&q| (q, w)).collect();
    c.tube(&t);
    l.part(&c, RIBBON);
}

/// The ribbon's bow, its knot at `at`, `k` times its size (30 pixels), its ends hanging the way `turn` says.
pub(super) fn ribbon_bow(l: &mut Lay, at: P2, turn: f64, k: f64) {
    if k < 0.1 {
        return;
    }
    let b = Board::new(at, k, turn, false);
    for x in [-1.0, 1.0] {
        l.cut(&b, RIBBON, |c| {
            c.poly(&[
                (1.0 * x, 1.0),
                (6.0 * x, 15.0),
                (10.0 * x, 11.0),
                (13.0 * x, 14.0),
                (4.0 * x, -1.0),
            ]);
        });
    }
    for x in [-1.0, 1.0] {
        l.cut(&b, RIBBON, |c| {
            c.poly(&[
                (0.0, 0.0),
                (9.0 * x, -9.0),
                (16.0 * x, -8.0),
                (16.5 * x, 5.0),
                (9.0 * x, 5.0),
            ]);
        });
        l.cut(&b, Tone::flat([146, 12, 48]).bare(), |c| {
            c.oval((11.0 * x, -1.5), 3.0, 3.4);
        });
    }
    l.cut(&b, RIBBON, |c| {
        c.oval((0.0, 0.0), 4.4, 4.8);
    });
}
