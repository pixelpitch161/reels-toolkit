//! The toy itself: a monkey whose glass belly is the ball, with a small drum for a hat, two cymbals, a key in its back and a stick in its tail. One
//! drawing does for every way it can face: its head is a ball and the face slides over it, the key sits opposite the face, and the cymbals turn
//! their thin side along the line they are clapped on. A [`Pose`] says how it stands; [`Pose::draw`] gives what of it is behind its ball, and in front.
//!
//! Lengths are screen pixels for a ball of [`RP`] pixels' radius, from the ball's middle, x to the right, y down.

use bf_core::dmath::{self, PI, TAU};

use crate::fighters::shared::lay::{Board, INK, Lay, P2, Rgb, WHITE};

/// A ball's radius the figure is drawn for.
pub(crate) const RP: f64 = 22.0;

pub(crate) const FUR: [Rgb; 3] = [[236, 120, 30], [168, 72, 14], [255, 168, 84]];
pub(crate) const FACE: Rgb = [250, 208, 150];
pub(crate) const RED: [Rgb; 2] = [[206, 34, 52], [140, 16, 38]];
pub(crate) const CORD: Rgb = [255, 214, 80];
pub(crate) const SKIN: Rgb = [255, 240, 208];
pub(crate) const STEEL: [Rgb; 2] = [[206, 218, 236], [118, 130, 160]];
pub(crate) const WOOD: [Rgb; 2] = [[250, 222, 170], [176, 120, 66]];
/// Brass: as it is, in shade, in the light.
pub(crate) const BRASS: [Rgb; 3] = [[240, 186, 72], [170, 106, 26], [255, 244, 190]];
const GROOVE: Rgb = [206, 146, 48];
const BLOOD: Rgb = [230, 30, 40];

/// A cymbal's radius in its hand.
pub(crate) const CYMBAL: f64 = 17.0;
/// How high over the ball's middle the top of its hat is.
pub(crate) const HAT_TOP: f64 = 59.0;

/// How it is drawn: a board of the figure's own pixels, turned with it.
pub(crate) fn board(c: P2, s: f64, deg: f64) -> Board {
    Board::new(c, s, deg, false)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum Mouth {
    #[default]
    Grin,
    Flat,
    Oh,
    /// Teeth a hand's breadth apart: it is clapping for all it is worth.
    Wide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum Eyes {
    #[default]
    Open,
    Shut,
    /// Red: wound up as far as it goes.
    Red,
    /// One to either side.
    Out,
    /// One open, one shut.
    One,
    /// Wide open.
    Big,
    /// Half shut: it is bored.
    Half,
}

/// What its hands do.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Hands {
    /// A cymbal in each, so far to either side and so far ahead.
    Apart { spread: f64, reach: f64 },
    /// Both at a place on its board, `gap` to either side of it, the cymbals so big.
    At { to: P2, gap: f64, r: f64 },
    /// They lie on the floor beside it.
    Down,
    /// Two sticks: where the hands are and the tips.
    Sticks([(P2, P2); 2]),
    /// The hands on nothing: where they are.
    Bare([P2; 2]),
}

/// What its tail does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Tail {
    /// It plays the hat: how far the stick is off it (0 on it, 1 up).
    Plays(f64),
    /// Folded in, out of the way.
    Folded,
    /// It lies on the floor.
    Lies,
    /// It swings its stick to a point on the board.
    Swings(P2),
}

/// How it stands.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pose {
    /// The way it faces: across the screen, and toward us (a unit vector).
    pub way: P2,
    /// The way its head looks, if not the same.
    pub looks: Option<P2>,
    /// How far all of it is turned in the picture's plane, in degrees (it lies on its back).
    pub deg: f64,
    /// How far its head leans, in degrees, and how far its hat is off it, in pixels.
    pub tilt: f64,
    pub hat: Option<f64>,
    pub feet: [f64; 2],
    pub mouth: Mouth,
    pub eyes: Eyes,
    pub hands: Hands,
    pub tail: Tail,
    /// How wide open its key is to us (0 its edge, 1 its face), whether it is a blur, and whether it is there at all.
    pub key: f64,
    pub blur: bool,
    pub keyed: bool,
    /// The tiny one on its head, under the hat: where, how big, its cymbals open.
    pub tiny: Option<(P2, f64, bool)>,
    /// The drum on its lap: the middle of its bottom, how wide to either side, how high.
    pub lap: Option<(P2, f64, f64)>,
    /// How far it sits, its feet out to the sides (0 it stands, 1).
    pub sits: f64,
    /// Which cymbal is not in its hand (-1 or 1), if one is gone.
    pub gone: f64,
    /// Which sweep its arms leave behind (0 none).
    pub sweep: f64,
}

impl Default for Pose {
    fn default() -> Pose {
        Pose {
            way: (0.0, 1.0),
            looks: None,
            deg: 0.0,
            tilt: 0.0,
            hat: Some(0.0),
            feet: [0.0; 2],
            mouth: Mouth::Grin,
            eyes: Eyes::Open,
            hands: Hands::Apart {
                spread: 34.0,
                reach: 4.0,
            },
            tail: Tail::Plays(1.0),
            key: 1.0,
            blur: false,
            keyed: true,
            tiny: None,
            lap: None,
            sits: 0.0,
            gone: 0.0,
            sweep: 0.0,
        }
    }
}

/// A brush on one board: every length and angle of its is the board's own.
pub(crate) struct Pen<'a> {
    pub l: &'a mut Lay,
    pub b: Board,
    pub k: f64,
}

impl Pen<'_> {
    pub fn oval(&mut self, x: f64, y: f64, rx: f64, ry: f64, deg: f64, col: Rgb) {
        let a = self.b.turn() + deg.to_radians();
        // (half a pixel more all round, as a pixel artist's circles have)
        self.l
            .oval(self.b.at(x, y), rx * self.k + 0.5, ry * self.k + 0.5, a, col);
    }

    pub fn poly(&mut self, p: &[P2], col: Rgb) {
        self.l.poly(&self.b.all(p), col);
    }

    pub fn line(&mut self, p: &[P2], w: f64, col: Rgb) {
        self.l.line(&self.b.all(p), (w * self.k).max(1.0), col);
    }

    pub fn rect(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, col: Rgb) {
        self.poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], col);
    }
}

/// A part of a figure on `l`, on board `b` (`k` its scale), with a dark edge of its own.
pub(crate) fn part(l: &mut Lay, b: Board, k: f64, draw: impl FnOnce(&mut Pen<'_>)) {
    l.part(|l| draw(&mut Pen { l, b, k }));
}

/// Points on the curve from `a` to `c` that `b` pulls.
pub(crate) fn bez(a: P2, b: P2, c: P2, n: usize) -> Vec<P2> {
    (0..=n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let (p, q, r) = ((1.0 - t) * (1.0 - t), 2.0 * t * (1.0 - t), t * t);
            (p * a.0 + q * b.0 + r * c.0, p * a.1 + q * b.1 + r * c.1)
        })
        .collect()
}

/// Points on an oval from `a0` to `a1` (degrees, clockwise from the right), the oval turned by `deg`.
pub(crate) fn round(c: P2, rx: f64, ry: f64, deg: f64, a0: f64, a1: f64, n: usize) -> Vec<P2> {
    let (cs, sn) = (dmath::cos(deg.to_radians()), dmath::sin(deg.to_radians()));
    (0..=n)
        .map(|i| {
            let t = (a0 + (a1 - a0) * i as f64 / n as f64).to_radians();
            let (x, y) = (rx * dmath::cos(t), ry * dmath::sin(t));
            (c.0 + x * cs - y * sn, c.1 + x * sn + y * cs)
        })
        .collect()
}

/// A brass disc: an oval `rx` by `ry` turned by `deg`, with its shine, its grooves and its bell.
pub(crate) fn brass(g: &mut Pen<'_>, c: P2, rx: f64, ry: f64, deg: f64) {
    g.oval(c.0, c.1, rx, ry, deg, BRASS[1]);
    g.oval(c.0, c.1, rx - 1.5, ry - 1.5, deg, BRASS[0]);
    let mut wedge = |a0: f64, wide: f64, col: Rgb| {
        let mut p = vec![c];
        p.extend(round(c, rx - 2.0, ry - 2.0, deg, a0, a0 + wide, 10));
        g.poly(&p, col);
    };
    for a in [200.0, 20.0] {
        wedge(a, 42.0, BRASS[2]);
    }
    for a in [100.0, 280.0] {
        wedge(a, 34.0, [208, 142, 44]);
    }
    for f in [0.78, 0.56] {
        if rx.min(ry) * f > 5.0 {
            let p = round(c, rx * f, ry * f, deg, 0.0, 360.0, 40);
            g.line(&p, 1.0, GROOVE);
        }
    }
    g.oval(c.0, c.1, rx * 0.26, ry * 0.26, deg, BRASS[1]);
    g.oval(
        c.0 - rx * 0.03,
        c.1 - ry * 0.05,
        rx * 0.2,
        ry * 0.2,
        deg,
        [255, 222, 120],
    );
}

/// A drumstick from the hand's end `a` to its tip `b`.
pub(crate) fn stick(g: &mut Pen<'_>, a: P2, b: P2, w: f64) {
    g.line(&[a, b], w + 1.0, WOOD[1]);
    g.line(&[(a.0, a.1 - 1.0), (b.0, b.1 - 1.0)], (w - 1.0).max(1.5), WOOD[0]);
    g.oval(b.0, b.1, w * 0.8, w * 0.8, 0.0, WOOD[0]);
}

/// Its key: at `c`, the shaft along `deg`, its two blades `open` wide to us, `s` times as big; a grey blur when it whirls.
pub(crate) fn key(g: &mut Pen<'_>, c: P2, deg: f64, open: f64, blur: bool, s: f64) {
    let a = deg.to_radians();
    let (ux, uy) = (dmath::cos(a), dmath::sin(a));
    let at = |t: f64, q: f64| (c.0 + (ux * t - uy * q) * s, c.1 + (uy * t + ux * q) * s);
    g.line(&[at(0.0, 0.0), at(12.0, 0.0)], 5.0 * s, STEEL[1]);
    g.line(&[at(0.0, 0.0), at(12.0, 0.0)], 2.0 * s, STEEL[0]);
    if blur {
        let m = at(17.0, 0.0);
        g.oval(m.0, m.1, 7.0 * s, 18.0 * s, deg, [168, 178, 200]);
        g.oval(m.0, m.1, 4.0 * s, 14.0 * s, deg, [214, 222, 236]);
        g.oval(m.0, m.1, 2.0 * s, 6.0 * s, deg, [168, 178, 200]);
        return;
    }
    for sg in [-1.0, 1.0] {
        let m = at(17.0, 9.0 * open * sg);
        g.oval(m.0, m.1, 8.0 * s, (9.0 * open * s).max(2.5), deg, STEEL[1]);
        g.oval(m.0 - 1.0, m.1 - 1.0, 6.6 * s, (7.5 * open * s).max(2.0), deg, STEEL[0]);
        if open > 0.5 {
            g.oval(m.0, m.1, 3.2 * s, 3.6 * open * s, deg, INK);
        }
    }
}

/// The drum on its head: the middle of its bottom at `c`, `w` pixels to either side, `h` high.
pub(crate) fn drum(g: &mut Pen<'_>, c: P2, w: f64, h: f64) {
    let (x, y) = c;
    let e = 0.277 * w;
    g.rect(x - w - 0.5, y - h, x + w + 0.5, y, RED[0]);
    g.oval(x, y, w, e, 0.0, RED[0]);
    g.rect(x + w * 0.45, y - h, x + w + 0.5, y + 0.15 * e, RED[1]);
    let zig: Vec<P2> = (0..=6)
        .map(|i| {
            let d = if i % 2 == 1 { 1.5 } else { -h + 4.5 };
            (x - w + 2.0 * w * f64::from(i) / 6.0, y + d)
        })
        .collect();
    g.line(&zig, 0.12 * w, CORD);
    g.line(&round(c, w, e, 0.0, 0.0, 180.0, 12), 0.14 * w, CORD);
    g.oval(x, y - h, w + 1.0, 0.354 * w, 0.0, CORD);
    g.oval(x, y - h - 1.0, w - 1.0, 0.262 * w, 0.0, SKIN);
}

impl Pose {
    fn head(&self, l: &mut Lay, b: Board, k: f64) {
        let (fx, fz) = self.looks.unwrap_or(self.way);
        let (px, pz) = (-fz, fx);
        let cx = fx * 3.0 + self.tilt * 0.35;
        let cy = -32.0;
        // (it leans about its neck)
        let b = turned(b, k, (cx, cy + 10.0), self.tilt);
        let away = fz < -0.2;
        part(l, b, k, |g| {
            let ear = |g: &mut Pen<'_>, sg: f64| {
                let x = cx + sg * px * 17.0;
                let y = cy - 1.0 + sg * pz * 2.0;
                let w = 0.55 + 0.45 * px.abs();
                g.oval(x, y, 7.0 * w, 7.0, 0.0, FUR[1]);
                g.oval(x, y, 6.0 * w, 6.0, 0.0, FUR[0]);
                if fz > -0.5 {
                    g.oval(x + fx, y + 1.0, 3.4 * w, 3.6, 0.0, FACE);
                }
            };
            for sg in [-1.0, 1.0] {
                if sg * pz <= 0.3 {
                    ear(g, sg);
                }
            }
            let (mx, my) = (cx + fx * 9.0, cy + 4.0 + fz * 2.0);
            let mr = 11.5 * (0.62 + 0.38 * fz.abs());
            if away && fx.abs() > 0.3 {
                g.oval(mx, my, mr, 6.5, 0.0, FACE);
            }
            g.oval(cx, cy, 15.0, 13.0, 0.0, FUR[1]);
            g.oval(cx, cy - 1.0, 14.4, 12.0, 0.0, FUR[0]);
            g.oval(cx - 3.0, cy - 6.0, 7.0, 4.0, 0.0, FUR[2]);
            if !away {
                g.oval(mx, my, mr, 7.5, 0.0, FACE);
                self.mouth(g, (mx, my), fx, fz);
            }
            let mut order = [-1.0, 1.0];
            if pz < 0.0 {
                order.reverse();
            }
            for sg in order {
                self.eye(g, (cx, cy), (fx, fz), (px, pz), sg);
            }
            for sg in [-1.0, 1.0] {
                if sg * pz > 0.3 {
                    ear(g, sg);
                }
            }
        });
        if let Some((at, big, open)) = self.tiny {
            tiny(l, b.at(cx + at.0, at.1), k * big, open, Eyes::Open);
        }
        if let Some(up) = self.hat {
            part(l, b, k, |g| drum(g, (cx, cy - 10.0 - up), 13.0, 12.0));
        }
    }

    fn mouth(&self, g: &mut Pen<'_>, m: P2, fx: f64, fz: f64) {
        let (mx, my) = m;
        match self.mouth {
            Mouth::Grin | Mouth::Wide => {
                let w = 8.0 * (0.55 + 0.45 * fz.max(0.0));
                let (x0, x1) = (mx - w + fx * 1.5, mx + w + fx * 1.5);
                let open = if self.mouth == Mouth::Wide { 3.0 } else { 0.0 };
                let y0 = my - 1.0 - 0.6 * open;
                g.rect(x0 - 0.5, y0 - 0.5, x1 + 0.5, y0 + 6.5 + open, INK);
                g.rect(x0, y0, x1, y0 + 2.6, WHITE);
                g.rect(x0, y0 + 3.4 + open, x1, y0 + 6.0 + open, WHITE);
                let n = if fz > 0.8 { 4 } else { 3 };
                for i in 1..n {
                    let x = x0 + (x1 - x0) * f64::from(i) / f64::from(n);
                    g.line(&[(x, y0), (x, y0 + 6.0 + open)], 1.0, INK);
                }
            }
            Mouth::Oh => g.oval(mx + fx * 2.0, my + 2.0, 4.0 * (0.6 + 0.4 * fz.max(0.0)), 3.4, 0.0, INK),
            Mouth::Flat => g.line(
                &[(mx - 5.0 + fx * 2.0, my + 2.0), (mx + 5.0 + fx * 2.0, my + 2.0)],
                1.0,
                INK,
            ),
        }
    }

    fn eye(&self, g: &mut Pen<'_>, c: P2, f: P2, p: P2, sg: f64) {
        let ph = (26.0 * sg).to_radians();
        let z = f.1 * dmath::cos(ph) + p.1 * dmath::sin(ph);
        let x = f.0 * dmath::cos(ph) + p.0 * dmath::sin(ph);
        if z < -0.12 {
            return;
        }
        let (ex, ey) = (c.0 + x * 12.5, c.1 - 4.0 + z * 1.5);
        let w = 0.6 + 0.4 * z.max(0.0);
        let shut = self.eyes == Eyes::Shut || self.eyes == Eyes::One && sg * p.0 < 0.0;
        if shut {
            g.oval(ex, ey, 5.0 * w, 4.6, 0.0, FUR[1]);
            g.line(&[(ex - 4.0 * w, ey + 1.0), (ex + 4.0 * w, ey + 1.0)], 1.0, INK);
            return;
        }
        let red = self.eyes == Eyes::Red;
        let big = if matches!(self.eyes, Eyes::Big | Eyes::Out | Eyes::One) {
            1.2
        } else {
            0.0
        };
        g.oval(ex, ey, (5.8 + big) * w, 5.8 + big, 0.0, if red { BLOOD } else { FACE });
        g.oval(ex, ey, (4.8 + big) * w, 4.8 + big, 0.0, WHITE);
        let (qx, qy) = if self.eyes == Eyes::Out {
            (2.4 * sg * p.0.signum(), 0.0)
        } else {
            (f.0 * 2.2, f.1 * 0.8)
        };
        g.oval(ex + qx, ey + qy, 1.6, 1.7, 0.0, if red { [200, 0, 20] } else { INK });
        if self.eyes == Eyes::Half {
            let r = (5.0 + big) * w;
            g.poly(&round((ex, ey), r + 0.8, 5.8, 0.0, 180.0, 360.0, 10), FUR[1]);
            g.line(&[(ex - r, ey), (ex + r, ey)], 1.0, INK);
        }
    }

    fn feet(&self, l: &mut Lay, b: Board, k: f64) {
        let (fx, fz) = self.way;
        part(l, b, k, |g| {
            for (sg, up) in [(-1.0, self.feet[0]), (1.0, self.feet[1])] {
                let x = -sg * fz * (11.0 + 14.0 * self.sits) + fx * 5.0;
                let y = 26.0 + sg * fx * 4.0 + fz * 2.0 - up;
                g.oval(x, y + 1.0, 8.0, 4.5, 0.0, FUR[1]);
                g.oval(x + fx, y, 7.0, 3.5, 0.0, FUR[0]);
                g.oval(x + fx * 3.0, y - 1.0, 3.0, 1.5, 0.0, FUR[2]);
            }
        });
    }

    fn arm(l: &mut Lay, b: Board, k: f64, p: [P2; 3]) {
        part(l, b, k, |g| {
            let q = bez(p[0], p[1], p[2], 10);
            g.line(&q, 8.0, FUR[1]);
            g.line(&q, 6.0, FUR[0]);
            let lit: Vec<P2> = q.iter().map(|q| (q.0 - 1.0, q.1 - 1.0)).collect();
            g.line(&lit, 2.0, FUR[2]);
            g.oval(p[2].0, p[2].1, 5.0, 5.0, 0.0, FACE);
        });
    }

    /// A cymbal at `c`, its thin side along the clap.
    fn cymbal(&self, l: &mut Lay, b: Board, k: f64, c: P2, r: f64) {
        let p = (-self.way.1, self.way.0);
        let deg = dmath::atan2(p.1, p.0).to_degrees();
        let thin = (7.0 + 3.0 * p.1.abs()) * (r / CYMBAL).min(1.3);
        part(l, b, k, |g| brass(g, c, thin, r, deg));
    }

    /// Where its hands are, the further one first.
    fn hands(&self) -> Option<([(f64, P2); 2], f64)> {
        let (fx, fz) = self.way;
        let p = (-fz, fx);
        let (c, gap, r) = match self.hands {
            Hands::Apart { spread, reach } => ((fx * reach, -6.0 + fz * reach * 0.8), spread, CYMBAL),
            Hands::At { to, gap, r } => (to, gap, r),
            _ => return None,
        };
        let one = |sg: f64| (sg, (c.0 + sg * p.0 * gap, c.1 + sg * p.1 * gap * 0.85));
        let mut two = [one(-1.0), one(1.0)];
        if two[0].1.1 > two[1].1.1 {
            two.reverse();
        }
        Some((two, r))
    }

    fn hand(&self, l: &mut Lay, b: Board, k: f64, (sg, at): (f64, P2), r: f64) {
        let (fx, fz) = self.way;
        let p = (-fz, fx);
        let from = (sg * p.0 * 20.0 + fx * 4.0, -9.0 + sg * p.1 * 7.0);
        let mid = (
            (from.0 + at.0) / 2.0 + sg * p.0 * 10.0 - fx * 2.0,
            (from.1 + at.1) / 2.0 + if p.1.abs() < 0.5 { 4.0 } else { sg * p.1 * 6.0 },
        );
        Self::arm(l, b, k, [from, mid, at]);
        if self.gone != sg {
            self.cymbal(l, b, k, at, r);
        }
    }

    fn tail(&self, l: &mut Lay, b: Board, k: f64) {
        let fx = self.way.0;
        let side = if fx < -0.3 { 1.0 } else { -1.0 };
        let hat = (fx * 3.0 + self.tilt * 0.7, -55.0 - self.hat.unwrap_or(0.0).min(6.0));
        let (q, s0, s1) = match self.tail {
            Tail::Plays(up) => {
                let top = (hat.0 + side * 34.0, hat.1 - 6.0 - 10.0 * up);
                let mut q = bez((side * 12.0, 18.0), (side * 58.0, 14.0), (side * 40.0, -28.0), 10);
                q.extend(bez((side * 40.0, -28.0), (side * 32.0, -52.0), top, 8));
                (q, top, (hat.0 + side * (7.0 + 5.0 * up), hat.1 - 1.0 - 21.0 * up))
            }
            Tail::Folded => {
                let end = (side * 30.0, -2.0);
                let q = bez((side * 12.0, 18.0), (side * 46.0, 22.0), end, 10);
                (q, end, (end.0 + side * 6.0, end.1 - 26.0))
            }
            Tail::Lies => {
                let end = (side * 48.0, 24.0);
                let q = bez((side * 12.0, 20.0), (side * 34.0, 30.0), end, 10);
                (q, end, (end.0 + side * 18.0, end.1 + 7.0))
            }
            Tail::Swings(to) => {
                let end = (to.0 * 0.62, to.1 * 0.62 + 4.0);
                let q = bez((side * 8.0, 18.0), (to.0 * 0.7 - to.1 * 0.3, 26.0), end, 12);
                (q, end, to)
            }
        };
        let lit: Vec<P2> = q.iter().map(|q| (q.0 - 1.0, q.1 - 1.0)).collect();
        part(l, b, k, |g| {
            g.line(&q, 7.0, FUR[1]);
            g.line(&q, 5.0, FUR[0]);
            g.line(&lit, 1.0, FUR[2]);
        });
        part(l, b, k, |g| {
            let a = (s0.0 + (s0.0 - s1.0) * 0.15, s0.1 + (s0.1 - s1.1) * 0.15);
            stick(g, a, s1, 4.0);
            g.oval(s0.0, s0.1, 4.0, 4.0, 0.0, FUR[0]);
        });
        if self.tail == Tail::Plays(0.0) {
            // tok
            part(l, b, k, |g| {
                for (dx, dy) in [(-5.0, -7.0), (2.0, -9.0), (9.0, -7.0)] {
                    g.line(
                        &[(hat.0 + dx, hat.1 - 5.0), (hat.0 + dx * 1.7, hat.1 - 5.0 + dy)],
                        1.0,
                        WHITE,
                    );
                }
            });
        }
    }

    fn back_key(&self, l: &mut Lay, b: Board, k: f64) {
        if !self.keyed {
            return;
        }
        let (fx, fz) = self.way;
        let away = fz < -0.2;
        let side_on = fx.abs() > 0.3;
        let (at, deg) = if away {
            if side_on {
                ((-fx * 20.0, -8.0), if fx > 0.0 { 208.0 } else { -28.0 })
            } else {
                ((12.0, -8.0), -20.0)
            }
        } else if side_on {
            ((-fx * 20.0, -14.0), if fx > 0.0 { 208.0 } else { -28.0 })
        } else {
            ((-fx * 20.0 + 15.0, -14.0), -32.0)
        };
        part(l, b, k, |g| key(g, at, deg, self.key, self.blur, 1.1));
    }

    /// The figure round the point `c`, `s` times as big as [`RP`] says: what is behind its ball, and what is before it. `between` is what the cymbals have
    /// between them, drawn where it belongs.
    pub fn draw(&self, c: P2, s: f64, between: Option<&Lay>) -> [Lay; 2] {
        let b = board(c, s, self.deg);
        let far = match self.hands {
            Hands::At { to, r, .. } => dmath::hypot(to.0, to.1) + 2.0 * r,
            _ => 0.0,
        };
        let reach = (100.0_f64).max(far + 20.0) * s;
        let blank = || Lay::round(c, reach, reach);
        let (mut back, mut front) = (blank(), blank());
        let (fx, fz) = self.way;
        let away = fz < -0.2;
        let side_on = fx.abs() > 0.3;
        let clapping = matches!(self.hands, Hands::At { .. });
        let hands = self.hands();
        if !away {
            self.tail(&mut back, b, s);
            self.back_key(&mut back, b, s);
        }
        if away && clapping {
            // up the screen: all of it is beyond its ball
            if let Some((two, r)) = hands {
                self.hand(&mut back, b, s, two[0], r);
                if let Some(q) = between {
                    back.lay(q);
                }
                self.hand(&mut back, b, s, two[1], r);
            }
            self.feet(&mut back, b, s);
        } else {
            self.feet(&mut back, b, s);
            if let Some((two, r)) = hands {
                for h in two {
                    let before = if side_on { h.1.1 >= -10.0 } else { !away };
                    if !before {
                        self.hand(&mut back, b, s, h, r);
                    }
                }
            }
            if let Some(q) = between {
                front.lay(q);
            }
        }
        if away {
            self.back_key(&mut front, b, s);
        }
        self.head(&mut front, b, s);
        if let Some((at, w, h)) = self.lap {
            part(&mut front, b, s, |g| drum(g, at, w, h));
        }
        match self.hands {
            Hands::Sticks(two) => {
                for (i, (hand, tip)) in two.into_iter().enumerate() {
                    let sg = if i == 0 { -1.0 } else { 1.0 };
                    Self::arm(&mut front, b, s, [(sg * 20.0, -8.0), (sg * 36.0, -2.0), hand]);
                    part(&mut front, b, s, |g| {
                        let from = (hand.0 - (tip.0 - hand.0) * 0.22, hand.1 - (tip.1 - hand.1) * 0.22);
                        stick(g, from, tip, 4.5);
                    });
                    part(&mut front, b, s, |g| g.oval(hand.0, hand.1, 4.5, 4.5, 0.0, FACE));
                }
            }
            Hands::Bare(two) => {
                for (i, hand) in two.into_iter().enumerate() {
                    let sg = if i == 0 { -1.0 } else { 1.0 };
                    let mid = ((sg * 20.0 + hand.0) / 2.0 + sg * 10.0, (hand.1 - 8.0) / 2.0 + 4.0);
                    Self::arm(&mut front, b, s, [(sg * 20.0, -8.0), mid, hand]);
                }
            }
            Hands::Down => {
                for sg in [-1.0, 1.0] {
                    let at = (sg * 35.0, 24.0);
                    Self::arm(&mut front, b, s, [(sg * 20.0, -6.0), (sg * 38.0, 2.0), at]);
                    if self.gone != sg {
                        part(&mut front, b, s, |g| {
                            brass(g, (at.0 + sg * 4.0, at.1 + 3.0), 15.0, 7.0, 0.0)
                        });
                    }
                }
            }
            _ => {
                if !(away && clapping)
                    && let Some((two, r)) = hands
                {
                    for h in two {
                        let before = if side_on { h.1.1 >= -10.0 } else { !away };
                        if before {
                            self.hand(&mut front, b, s, h, r);
                        }
                    }
                }
            }
        }
        if away {
            self.tail(&mut front, b, s);
        }
        [back, front]
    }
}

/// The board turned by `deg` more about its own point `p`.
pub(crate) fn turned(b: Board, k: f64, p: P2, deg: f64) -> Board {
    if deg == 0.0 {
        return b;
    }
    let at = b.at(p.0, p.1);
    let all = b.turn().to_degrees() + deg;
    // (its middle is where the point stays where it was)
    let q = Board::new((0.0, 0.0), k, all, false).at(p.0, p.1);
    Board::new((at.0 - q.0, at.1 - q.1), k, all, false)
}

/// The tiny one that sits under the hat, round `c`, 26 pixels high for `s` 1; its cymbals apart or shut.
pub(crate) fn tiny(l: &mut Lay, c: P2, s: f64, open: bool, eyes: Eyes) {
    let b = board(c, s, 0.0);
    part(l, b, s, |g| {
        g.oval(0.0, 7.0, 6.0, 6.0, 0.0, FUR[1]);
        g.oval(0.0, 6.0, 5.0, 5.0, 0.0, FUR[0]);
        for sg in [-1.0, 1.0] {
            g.oval(sg * 8.0, -4.0, 3.4, 3.4, 0.0, FUR[1]);
            g.oval(sg * 8.0, -4.0, 2.0, 2.0, 0.0, FACE);
        }
        g.oval(0.0, -4.0, 7.5, 7.0, 0.0, FUR[0]);
        g.oval(0.0, -1.0, 6.0, 4.0, 0.0, FACE);
        for sg in [-1.0, 1.0] {
            if eyes == Eyes::Shut {
                g.line(&[(sg * 3.0 - 2.0, -6.0), (sg * 3.0 + 2.0, -6.0)], 1.0, INK);
            } else {
                g.oval(sg * 3.0, -6.0, 2.6, 2.8, 0.0, WHITE);
                g.oval(sg * 3.0, -6.0, 0.6, 0.6, 0.0, INK);
            }
        }
        g.rect(-4.0, -1.0, 4.0, 1.5, WHITE);
        g.line(&[(-4.0, 0.25), (4.0, 0.25)], 0.6, INK);
        g.rect(-4.5, -14.0, 4.5, -10.0, RED[0]);
        g.rect(-5.0, -14.5, 5.0, -13.0, CORD);
    });
    for sg in [-1.0, 1.0] {
        let x = sg * if open { 12.0 } else { 3.0 };
        part(l, b, s, |g| {
            g.oval(x, 5.0, 3.0, 7.0, 0.0, BRASS[1]);
            g.oval(x, 5.0, 2.0, 6.0, 0.0, BRASS[0]);
            g.oval(x - 1.0, 3.0, 1.0, 3.0, 0.0, BRASS[2]);
        });
    }
}

/// A star of a crash with `n` points round `c`, its rays `out` long, `inn` between them.
pub(crate) fn crash(c: P2, out: f64, inn: f64, n: usize, rot: f64) -> Vec<P2> {
    (0..2 * n)
        .map(|i| {
            let a = rot + PI * i as f64 / n as f64;
            let r = match i % 4 {
                0 => out,
                2 => out * 1.18,
                _ => inn,
            };
            (c.0 + r * dmath::cos(a), c.1 + r * dmath::sin(a) * 0.95)
        })
        .collect()
}

/// Rays round `c` from `r0` to `r1`.
#[allow(clippy::too_many_arguments)] // where, how far, how many, how they look
pub(crate) fn rays(l: &mut Lay, c: P2, r0: f64, r1: f64, n: usize, rot: f64, w: f64, col: Rgb) {
    l.part(|l| {
        for i in 0..n {
            let a = rot + TAU * i as f64 / n as f64;
            let (cs, sn) = (dmath::cos(a), 0.92 * dmath::sin(a));
            l.line(
                &[(c.0 + r0 * cs, c.1 + r0 * sn), (c.0 + r1 * cs, c.1 + r1 * sn)],
                w,
                col,
            );
        }
    });
}
