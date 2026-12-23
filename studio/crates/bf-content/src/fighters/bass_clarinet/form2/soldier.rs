//! The wooden nutcracker soldier of TOUGH NUT, drawn: blue hat, red coat, white beard, two rows of square teeth. His lower
//! jaw goes down as far as one likes, his eyes look where one likes, and the nut goes between his back and his front, which
//! are two layers. With it, everything he is cracking: the walnut's halves and what comes out of it.
//!
//! His own coordinates are pixels round the middle of his face at size 1 (he is 92 wide and 210 tall); y goes down.

use bf_core::dmath::{self, PI};

use super::lay::{Board, Cut, INK, Lay, P2, Rgb, Tone};
use super::pen::{lerp, rnd};

const PAINT: Tone = Tone::new([242, 190, 146], [204, 134, 100]).lit([255, 222, 186]);
const COAT: Tone = Tone::new([214, 44, 56], [140, 20, 48]).lit([255, 104, 96]);
const HAT: Tone = Tone::new([64, 92, 190], [38, 52, 124]).lit([120, 150, 236]);
const GOLD: Tone = Tone::new([255, 206, 70], [180, 120, 20]).lit([255, 240, 160]);
const HAIR: Tone = Tone::new([246, 244, 240], [190, 190, 214]);
const TOOTH: Tone = Tone::new([255, 250, 226], [206, 190, 150]);
const THROAT: Rgb = [56, 14, 34];
const TONGUE: Tone = Tone::new([216, 74, 96], [160, 40, 74]);
const NOSE: Tone = Tone::new([240, 130, 110], [190, 80, 76]).lit([255, 190, 170]);
const BLUSH: Rgb = [255, 120, 120];
const WOOD: Tone = Tone::new([150, 92, 56], [96, 54, 40]).lit([206, 150, 96]);
/// The cloth round his jaw when it hurts: a dancer's own pink ribbon.
const CLOTH: Tone = Tone::new([255, 150, 190], [206, 88, 140]).lit([255, 206, 224]);
const WHITE: Rgb = [255, 255, 255];

const NUT: Tone = Tone::new([204, 146, 86], [142, 88, 48]).lit([240, 198, 138]);
const NUT_LINE: Rgb = [120, 70, 40];
const NUT_IN: Tone = Tone::new([246, 220, 172], [206, 164, 112]);

/// Where the lower edge of his upper teeth is, and the upper edge of his lower teeth with his mouth shut.
pub(super) const BITE: f64 = 22.0;
const LOWER: f64 = 14.0;
/// How far his jaw goes down.
pub(super) const WIDE: f64 = 56.0;
/// Where his lever comes out of his back.
const HINGE: P2 = (38.0, -10.0);

/// How he looks at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Soldier {
    /// How far his jaw is down (0 shut, [`WIDE`] open).
    pub jaw: f64,
    /// Where his eyes look (-1 to 1 each way; down is plus) and how tight they are shut (over 0.5: squeezed).
    pub look: P2,
    pub shut: f64,
    /// His eyebrows: 1 up, -1 a frown.
    pub brow: f64,
    /// How far his moustache flies up, how full his cheeks are (0 to 1).
    pub tash: f64,
    pub cheek: f64,
    /// How far his hat is off his head (pixels), how it is turned.
    pub hat: (f64, f64),
    /// Whether one of his teeth is gone, and whether he has a cloth round his jaw.
    pub gap: bool,
    pub sore: bool,
    /// His jaw has come off: where it is by now (from where it belongs), how it is turned.
    pub lost: Option<(P2, f64)>,
}

impl Default for Soldier {
    fn default() -> Soldier {
        Soldier {
            jaw: 0.0,
            look: (0.0, 0.3),
            shut: 0.0,
            brow: 0.0,
            tash: 0.0,
            cheek: 0.0,
            hat: (0.0, 0.0),
            gap: false,
            sore: false,
            lost: None,
        }
    }
}

fn both(mut g: impl FnMut(f64)) {
    g(-1.0);
    g(1.0);
}

impl Soldier {
    /// His shoulders, behind the ring.
    pub fn body(&self, l: &mut Lay, b: &Board) {
        l.cut(b, COAT.deep(3), |c| {
            c.poly(&[
                (-46.0, 8.0),
                (-98.0, 24.0),
                (-120.0, 60.0),
                (-128.0, 190.0),
                (128.0, 190.0),
                (120.0, 60.0),
                (98.0, 24.0),
                (46.0, 8.0),
            ]);
        });
        both(|x| {
            // the white belts that cross on his chest
            l.cut(b, HAIR, |c| {
                c.rod((74.0 * x, 26.0), (-20.0 * x, 150.0), 11.0, 11.0);
            });
            for j in 0..6 {
                let q = x * (66.0 + 9.4 * f64::from(j));
                l.cut(b, GOLD, |c| {
                    c.rod((q, 34.0), (q + 1.5 * x, 50.0 - 0.5 * f64::from(j)), 5.0, 5.0);
                });
            }
            l.cut(b, GOLD, |c| {
                c.oval((90.0 * x, 27.0), 31.0, 11.0);
            });
            l.cut(b, Tone::flat([180, 120, 20]).bare(), |c| {
                c.rod((70.0 * x, 30.0), (110.0 * x, 30.0), 1.6, 1.6);
            });
        });
    }

    /// The lever in his back that shuts his jaw, its knob at `tip` (his own pixels).
    pub fn lever(l: &mut Lay, b: &Board, tip: P2) {
        let from = (HINGE.0 * tip.0.signum(), HINGE.1);
        l.cut(b, WOOD, |c| {
            c.rod(from, tip, 13.0, 9.0);
        });
        // two brass rings round it
        for u in [0.45, 0.86] {
            let at = (lerp(from.0, tip.0, u), lerp(from.1, tip.1, u));
            let d = dmath::hypot(tip.0 - from.0, tip.1 - from.1).max(1.0);
            let n = ((tip.1 - from.1) / d * 6.0, -(tip.0 - from.0) / d * 6.0);
            l.cut(b, GOLD, |c| {
                c.rod((at.0 + n.0, at.1 + n.1), (at.0 - n.0, at.1 - n.1), 3.6, 3.6);
            });
        }
        l.cut(b, COAT, |c| {
            c.disc(tip, 9.0);
        });
        l.cut(b, Tone::flat(WHITE).bare(), |c| {
            c.disc((tip.0 - 3.0, tip.1 - 3.5), 1.8);
        });
    }

    /// The board of his jaw: it slides down, or lies wherever it has fallen.
    fn jaw_board(&self, b: &Board) -> Board {
        match self.lost {
            Some((d, turn)) => {
                let c = Board::new(b.at((d.0, 40.0 + d.1)), b.k, turn, false);
                c.onto((0.0, -40.0), 0.0, 1.0)
            }
            None => b.onto((0.0, self.jaw), 0.0, 1.0),
        }
    }

    /// What is behind the nut: his mouth.
    pub fn back(&self, l: &mut Lay, b: &Board) {
        let j = if self.lost.is_some() { 30.0 } else { self.jaw };
        // his hair at the back
        l.cut(b, HAIR.deep(3), |c| {
            c.tube(&[((-46.0, -36.0), 16.0), ((-50.0, 10.0), 18.0), ((-44.0, 34.0), 10.0)]);
            c.tube(&[((46.0, -36.0), 16.0), ((50.0, 10.0), 18.0), ((44.0, 34.0), 10.0)]);
        });
        let hole = l.cut(b, Tone::flat(THROAT), |c| {
            c.poly(&[(-39.0, 4.0), (39.0, 4.0), (39.0, 34.0 + j), (-39.0, 34.0 + j)]);
        });
        l.cut_on(b, &hole, Tone::flat([92, 24, 50]), |c| {
            c.oval((0.0, 24.0 + 0.6 * j), 24.0, 8.0 + 0.3 * j);
        });
        if j > 26.0 {
            l.cut_on(b, &hole, TONGUE, |c| {
                c.oval((0.0, 24.0 + j), 22.0, 12.0);
            });
        }
    }

    /// What is before the nut: his jaw with its teeth and his beard, his face, his hat.
    pub fn front(&self, l: &mut Lay, b: &Board) {
        if self.lost.is_none() {
            self.jaw(l, &self.jaw_board(b));
        }
        self.face(l, b);
        if self.sore {
            self.cloth(l, b);
        }
        self.hat(l, &b.onto((0.0, -46.0 - self.hat.0), self.hat.1, 1.0));
        if self.sore {
            self.knot(l, &b.onto((0.0, -46.0 - self.hat.0), self.hat.1, 1.0));
        }
        if self.lost.is_some() {
            self.jaw(l, &self.jaw_board(b));
        }
    }

    /// His jaw alone, for when it has come off.
    pub fn jaw(&self, l: &mut Lay, b: &Board) {
        l.cut(b, HAIR.deep(3), |c| {
            c.poly(&[
                (-47.0, 22.0),
                (-44.0, 50.0),
                (-37.0, 64.0),
                (-29.0, 55.0),
                (-22.0, 78.0),
                (-12.0, 66.0),
                (0.0, 90.0),
                (12.0, 66.0),
                (22.0, 78.0),
                (29.0, 55.0),
                (37.0, 64.0),
                (44.0, 50.0),
                (47.0, 22.0),
            ]);
        });
        for (x, y) in [(-26.0, 52.0), (-9.0, 60.0), (9.0, 60.0), (26.0, 52.0)] {
            l.cut(b, Tone::flat([190, 190, 214]).bare(), |c| {
                c.rod((x, y - 6.0), (0.92 * x, y + 7.0), 1.6, 1.2);
            });
        }
        l.cut(b, PAINT, |c| {
            c.poly(&[(-40.0, 22.0), (40.0, 22.0), (36.0, 47.0), (-36.0, 47.0)]);
        });
        // his lower lip
        l.cut(b, Tone::flat([204, 72, 78]).bare(), |c| {
            c.rod((-14.0, 36.0), (14.0, 36.0), 4.0, 4.0);
        });
        self.teeth(l, b, LOWER, None);
    }

    /// A row of teeth, their upper edge at `y`.
    fn teeth(&self, l: &mut Lay, b: &Board, y: f64, gone: Option<i32>) {
        for q in 0..6 {
            if gone == Some(q) {
                continue;
            }
            let x = -35.4 + 11.8 * f64::from(q);
            l.cut(b, TOOTH, |c| {
                c.poly(&[(x, y), (x + 10.6, y), (x + 10.6, y + 14.0), (x, y + 14.0)]);
            });
        }
    }

    fn face(&self, l: &mut Lay, b: &Board) {
        let face = l.cut(b, PAINT.deep(3), |c| {
            c.poly(&[
                (-46.0, -50.0),
                (46.0, -50.0),
                (48.0, 8.0),
                (40.0, 14.0),
                (-40.0, 14.0),
                (-48.0, 8.0),
            ]);
            if self.cheek > 0.05 {
                c.oval((-42.0, -2.0), 13.0 * self.cheek, 15.0 * self.cheek);
                c.oval((42.0, -2.0), 13.0 * self.cheek, 15.0 * self.cheek);
            }
        });
        self.teeth(l, b, BITE - 14.0, self.gap.then_some(1));
        both(|x| {
            let r = 7.0 + 3.0 * self.cheek;
            l.cut_on(b, &face, Tone::flat(BLUSH), |c| {
                c.disc(((33.0 + 6.0 * self.cheek) * x, -10.0), r);
            });
            self.eye(l, b, x);
            // his eyebrow
            let up = -6.0 * self.brow;
            let frown = -5.0 * self.brow.min(0.0);
            l.cut(b, HAIR, |c| {
                c.tube(&[
                    ((8.0 * x, -37.0 + up + frown), 5.0),
                    ((20.0 * x, -43.0 + 1.2 * up), 7.0),
                    ((34.0 * x, -38.0 + 0.8 * up), 4.0),
                ]);
            });
        });
        // his moustache, which flies up when he bites
        both(|x| {
            let up = 15.0 * self.tash;
            l.cut(b, HAIR, |c| {
                c.tube(&[
                    ((3.0 * x, 1.0), 10.0),
                    ((20.0 * x, 6.0 - 0.4 * up), 11.0),
                    ((38.0 * x, 2.0 - up), 7.0),
                    ((49.0 * x, -8.0 - 1.5 * up), 3.0),
                ]);
            });
        });
        l.cut(b, NOSE, |c| {
            c.oval((0.0, -9.0), 8.5, 9.5);
        });
        // his hair at the sides
        both(|x| {
            l.cut(b, HAIR, |c| {
                c.tube(&[
                    ((48.0 * x, -44.0), 10.0),
                    (((52.0 + 6.0 * self.cheek) * x, -12.0), 12.0),
                    ((49.0 * x, 14.0), 8.0),
                ]);
            });
        });
    }

    fn eye(&self, l: &mut Lay, b: &Board, x: f64) {
        let c0 = (19.0 * x, -24.0);
        if self.shut > 0.5 {
            // squeezed: > <
            l.cut(b, Tone::flat(INK).bare(), |c| {
                c.tube(&[
                    ((c0.0 + 8.0 * x, c0.1 - 8.0), 3.4),
                    ((c0.0 - 7.0 * x, c0.1), 3.4),
                    ((c0.0 + 8.0 * x, c0.1 + 8.0), 3.4),
                ]);
            });
            return;
        }
        let wide = 1.0 + 0.16 * self.brow.max(0.0);
        let white = l.cut(b, Tone::flat(WHITE), |c| {
            c.oval(c0, 10.0 * wide, 11.0 * wide);
        });
        let q = (
            c0.0 + 5.0 * self.look.0.clamp(-1.0, 1.0),
            c0.1 + 5.0 * self.look.1.clamp(-1.0, 1.0),
        );
        l.cut_on(b, &white, Tone::flat(INK), |c| {
            c.disc(q, 5.0);
        });
        l.cut_on(b, &white, Tone::flat(WHITE), |c| {
            c.disc((q.0 - 1.8, q.1 - 2.2), 1.7);
        });
        if self.shut > 0.05 {
            // the lid comes down
            let y = c0.1 - 13.0 * wide + 26.0 * wide * self.shut;
            l.cut_on(b, &white, Tone::flat([242, 190, 146]), |c| {
                c.poly(&[
                    (c0.0 - 13.0, c0.1 - 15.0),
                    (c0.0 + 13.0, c0.1 - 15.0),
                    (c0.0 + 13.0, y),
                    (c0.0 - 13.0, y),
                ]);
            });
        }
    }

    /// His hat; its board's origin is where it sits on his head.
    fn hat(&self, l: &mut Lay, b: &Board) {
        l.cut(b, HAT.deep(3), |c| {
            c.poly(&[
                (-46.0, 0.0),
                (-52.0, -56.0),
                (-30.0, -66.0),
                (30.0, -66.0),
                (52.0, -56.0),
                (46.0, 0.0),
            ]);
        });
        // gold cords in a bow across it
        both(|x| {
            l.cut(b, GOLD, |c| {
                c.tube(&[
                    ((47.0 * x, -46.0), 3.4),
                    ((30.0 * x, -24.0), 3.4),
                    ((8.0 * x, -16.0), 3.4),
                    ((0.0, -15.0), 3.4),
                ]);
            });
        });
        l.cut(b, GOLD, |c| {
            c.poly(&[(-55.0, -10.0), (55.0, -10.0), (50.0, 5.0), (-50.0, 5.0)]);
        });
        l.cut(b, GOLD, |c| {
            c.poly(&[
                (-53.0, -58.0),
                (-30.0, -69.0),
                (30.0, -69.0),
                (53.0, -58.0),
                (50.0, -50.0),
                (-50.0, -50.0),
            ]);
        });
        l.cut(b, GOLD, |c| {
            c.poly(&star((0.0, -31.0), 14.0, 6.2, 5));
        });
        l.cut(b, Tone::flat([214, 44, 56]).bare(), |c| {
            c.disc((0.0, -31.0), 3.0);
        });
        // the plume
        l.cut(b, COAT, |c| {
            c.tube(&[((0.0, -69.0), 7.0), ((0.0, -78.0), 13.0), ((0.0, -88.0), 8.0)]);
        });
        l.cut(b, HAIR, |c| {
            c.oval((0.0, -71.0), 9.0, 4.0);
        });
    }

    /// The cloth down both his cheeks and under his chin.
    fn cloth(&self, l: &mut Lay, b: &Board) {
        let j = if self.lost.is_some() { 0.0 } else { self.jaw };
        both(|x| {
            let band = l.cut(b, CLOTH, |c| {
                c.tube(&[
                    ((47.0 * x, -50.0), 12.0),
                    (((47.0 + 8.0 * self.cheek) * x, 2.0), 13.0),
                    ((40.0 * x, 40.0 + j), 12.0),
                    ((14.0 * x, 52.0 + j), 11.0),
                    ((0.0, 54.0 + j), 11.0),
                ]);
            });
            for i in 0..7 {
                let u = f64::from(i) / 6.0;
                let y = lerp(-46.0, 44.0 + j, u);
                let q = lerp(47.0, 38.0, u * u) + if i % 2 == 0 { 2.5 } else { -2.5 };
                l.cut_on(b, &band, Tone::flat(WHITE), |c| {
                    c.disc((q * x, y), 1.6);
                });
            }
        });
    }

    /// Its ends, tied over his hat like two ears.
    fn knot(&self, l: &mut Lay, b: &Board) {
        both(|x| {
            l.cut(b, CLOTH, |c| {
                c.tube(&[
                    ((50.0 * x, -8.0), 9.0),
                    ((40.0 * x, -56.0), 9.0),
                    ((6.0 * x, -74.0), 9.0),
                ]);
            });
            l.cut(b, CLOTH, |c| {
                c.poly(&[
                    (2.0 * x, -74.0),
                    (17.0 * x, -92.0),
                    (30.0 * x, -84.0),
                    (24.0 * x, -73.0),
                ]);
            });
        });
        l.cut(b, CLOTH, |c| {
            c.oval((0.0, -74.0), 6.5, 6.0);
        });
    }
}

/// A star's corners: `n` points, `r` out and `q` in.
pub(super) fn star(at: P2, r: f64, q: f64, n: usize) -> Vec<P2> {
    (0..2 * n)
        .map(|i| {
            let a = -0.5 * PI + PI * i as f64 / n as f64;
            let r = if i % 2 == 0 { r } else { q };
            (at.0 + r * dmath::cos(a), at.1 + r * dmath::sin(a))
        })
        .collect()
}

/// A white glove holding on to a rope, its knuckles at the board's origin, the red sleeve going up behind it to his shoulder
/// at `to` (`x`: 1 for the hand on the right).
pub(super) fn glove(l: &mut Lay, b: &Board, x: f64, to: P2) {
    let d = dmath::hypot(to.0, to.1).max(1.0);
    let u = (to.0 / d, to.1 / d);
    let on = |far: f64, aside: f64| (u.0 * far - u.1 * aside, u.1 * far + u.0 * aside);
    l.cut(b, COAT.deep(3), |c| {
        c.rod(on(12.0, 0.0), to, 22.0, 30.0);
    });
    l.cut(b, GOLD, |c| {
        c.rod(on(15.0, -12.0), on(15.0, 12.0), 7.0, 7.0);
    });
    l.cut(b, HAIR, |c| {
        c.oval((0.0, -2.0), 14.0, 11.0);
        c.rod((-9.0 * x, -4.0), (-15.0 * x, 5.0), 7.0, 6.0);
    });
    for i in 0..4 {
        let q = -10.0 + 6.8 * f64::from(i);
        l.cut(b, HAIR, |c| {
            c.rod((q, -3.0), (q, 7.0), 6.6, 6.0);
        });
    }
}

/// A tooth that has come out, turned by `turn`.
pub(super) fn tooth(l: &mut Lay, at: P2, turn: f64, k: f64) {
    l.cut(&Board::new(at, k, turn, false), TOOTH, |c| {
        c.poly(&[
            (-6.0, -8.0),
            (6.0, -8.0),
            (6.0, 4.0),
            (4.0, 9.0),
            (1.0, 4.0),
            (-1.0, 4.0),
            (-4.0, 9.0),
            (-6.0, 4.0),
        ]);
    });
}

/// Half a walnut's shell, 30 pixels round and `tall` times as high, its cut edge `open` pixels from the board's y axis on the
/// side `x`; `cracks`: how many cracks are in it.
pub(super) fn shell(l: &mut Lay, b: &Board, x: f64, open: f64, tall: f64, cracks: i32) {
    let r = 30.0;
    let at = |a: f64, q: f64| (x * (open + q * r * dmath::cos(a)), tall * q * (r + 1.0) * dmath::sin(a));
    let out = |q: f64| -> Vec<P2> {
        (0..=18)
            .map(|i| {
                let a = -0.5 * PI + PI * f64::from(i) / 18.0;
                // (a nut is knobbly)
                let k = q * (1.0 + 0.035 * dmath::sin(9.0 * a) + 0.02 * dmath::sin(17.0 * a + 1.0));
                at(a, k)
            })
            .collect()
    };
    let nut = l.cut(b, NUT.deep(3), |c| {
        c.poly(&out(1.0));
    });
    // its furrows
    for (i, w) in [(0.28, 2.0), (0.62, 1.8)] {
        l.cut_on(b, &nut, Tone::flat(NUT_LINE), |c| {
            let p: Vec<(P2, f64)> = (0..=12)
                .map(|j| {
                    let a = -0.42 * PI + 0.84 * PI * f64::from(j) / 12.0;
                    let k = i + 0.05 * dmath::sin(5.0 * a + 7.0 * i);
                    (
                        (
                            x * (open + k * r * dmath::cos(a)),
                            0.98 * tall * r * dmath::sin(a) * (0.75 + 0.45 * k),
                        ),
                        w,
                    )
                })
                .collect();
            c.tube(&p);
        });
    }
    for j in 0..5 {
        let a = -1.1 + 0.55 * f64::from(j);
        l.cut_on(b, &nut, Tone::flat(NUT_LINE), |c| {
            c.rod(at(a, 0.68), at(a + 0.12, 0.9), 1.6, 1.0);
        });
    }
    // the edge where the other half was
    l.cut_on(b, &nut, NUT_IN, |c| {
        c.rod((x * open, -r * tall), (x * open, r * tall), 5.0, 5.0);
    });
    for j in 0..cracks.clamp(0, 3) {
        let a = [-0.5, 0.45, 1.0][j as usize];
        l.cut_on(b, &nut, Tone::flat(INK), |c| {
            c.tube(&[
                (at(a, 0.05), 3.4),
                (at(a + 0.25, 0.35), 3.0),
                (at(a - 0.12, 0.62), 2.6),
                (at(a + 0.1, 1.02), 1.8),
            ]);
        });
    }
}

/// Half a shell lying or tumbling: `u` turns from its outside (0) to its hollow (1) and back.
pub(super) fn half_shell(l: &mut Lay, at: P2, turn: f64, u: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let b = Board::new(at, k, turn, false);
    let c0 = dmath::cos(PI * u);
    let ry = 9.0 + 15.0 * c0.abs();
    if c0 >= 0.0 {
        let nut = l.cut(&b, NUT.deep(3), |c| {
            c.oval((0.0, 0.0), 27.0, ry);
        });
        for (y, w) in [(-0.45, 0.8), (0.0, 0.94), (0.45, 0.8)] {
            l.cut_on(&b, &nut, Tone::flat(NUT_LINE), |c| {
                let p: Vec<(P2, f64)> = (0..=8)
                    .map(|i| {
                        let v = -1.0 + 0.25 * f64::from(i);
                        ((27.0 * w * v, ry * (y + 0.09 * dmath::sin(6.0 * v + 9.0 * y))), 1.7)
                    })
                    .collect();
                c.tube(&p);
            });
        }
    } else {
        l.cut(&b, NUT, |c| {
            c.oval((0.0, 2.0), 27.0, ry);
        });
        l.cut(&b, NUT_IN, |c| {
            c.oval((0.0, 0.0), 24.0, 0.84 * ry);
        });
        l.cut(&b, Tone::flat([166, 112, 66]).bare(), |c| {
            c.oval((0.0, 1.5), 18.0, 0.58 * ry);
        });
        l.cut(&b, Tone::flat([246, 220, 172]).bare(), |c| {
            c.rod((0.0, -0.8 * ry), (0.0, 0.8 * ry), 3.0, 3.0);
        });
    }
}

/// The big jagged star of a crack behind everything it is about, `r` pixels round `c`, `u` its age from 0 to 1.
pub(super) fn bang(l: &mut Lay, c: P2, r: f64, u: f64, seed: u64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let b = Board::new(c, 1.0, 0.16 * (rnd(seed, 1) - 0.5), false);
    let big = lerp(0.62, 1.0, 1.0 - (1.0 - u) * (1.0 - u));
    // (it goes from the inside out)
    let hole = if u > 0.45 { (u - 0.45) / 0.62 } else { 0.0 };
    let n = 13;
    let shape = |k: f64, seed: u64| -> Vec<P2> {
        (0..2 * n)
            .map(|i| {
                let a = PI * (f64::from(i) + 0.3 * rnd(seed + i as u64, 3)) / f64::from(n);
                let q = if i % 2 == 0 {
                    0.82 + 0.30 * rnd(seed + i as u64, 5)
                } else {
                    0.56 + 0.06 * rnd(seed + i as u64, 5)
                };
                (r * big * k * q * dmath::cos(a), 0.86 * r * big * k * q * dmath::sin(a))
            })
            .collect()
    };
    let mut layer = Lay::new();
    for (k, col) in [(1.0, [255, 128, 44]), (0.86, [255, 214, 72]), (0.68, [255, 250, 222])] {
        layer.cut(
            &b,
            Tone {
                ink: if k == 1.0 { 2 } else { 0 },
                ..Tone::flat(col)
            },
            |c| {
                c.poly(&shape(k, seed));
            },
        );
    }
    if hole > 0.0 {
        let mut gone = Cut::new(&b);
        gone.poly(&shape(1.12 * hole, seed + 90));
        layer.keep(|x, y| !gone.has(x, y));
    }
    l.lay(&layer);
}

/// The short fat splinters of a crack on both sides of a mouth: `rx`, `ry` the oval they start on, `far` how far they go, `u` their
/// age from 0 to 1.
pub(super) fn splinters(l: &mut Lay, c: P2, (rx, ry): P2, far: f64, u: f64, seed: u64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let b = Board::new(c, 1.0, 0.0, false);
    let go = 1.0 - (1.0 - u) * (1.0 - u);
    for i in 0..6_u64 {
        let side = if i % 2 == 0 { 0.0 } else { PI };
        let a = side + 0.42 * ((i / 2) as f64 - 1.0) + 0.12 * (rnd(seed + i, 3) - 0.5);
        let long = far * (0.7 + 0.5 * rnd(seed + i, 4));
        let (inn, tip) = (u * u * 0.95 * long, lerp(0.5, 1.0, go) * long);
        if tip - inn < 9.0 {
            continue;
        }
        let at = |r: f64, w: f64| {
            let (co, si) = (dmath::cos(a), dmath::sin(a));
            ((rx + r) * co - w * si, (ry + r) * si + w * co)
        };
        let half = 7.0 * (1.0 - 0.6 * u);
        for (w, tone) in [(1.0, Tone::flat([255, 214, 72])), (0.45, Tone::flat(WHITE).bare())] {
            l.cut(&b, tone, |c| {
                c.poly(&[at(inn, -half * w), at(tip * (0.6 + 0.4 * w), 0.0), at(inn, half * w)]);
            });
        }
    }
}
