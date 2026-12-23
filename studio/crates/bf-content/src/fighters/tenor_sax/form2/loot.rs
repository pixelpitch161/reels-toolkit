//! The solid things the goose carries: numbers that fell off the screen, letters of a name, the enemy's health bar, bread.
//!
//! A number keeps the face of the pop-up it was (white digits, an edge in the hitter's colour, `bf_picture::bold::hits`)
//! and gets a body: a dark side below it and a line round all of it. Each thing is one flat drawing, and turning it asks
//! that drawing for every pixel; the edge, the side and the line are laid round the turned result, so they are as thick
//! at every angle.

use bf_core::dmath;
use bf_picture::font;

use super::ink::{OUT, P2, add, cubic, dice, dir, flat, len, lerp, mul, rod, smooth, sub, turned};
use super::track::GOLD;
use crate::fighters::sarrusophone::canvas::{Canvas, Rgb, mix};

/// How much of the health bar is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cut {
    Whole,
    /// The half nearer the middle of the screen, which the goose has in its beak; its far end is jagged.
    Inner,
    /// The half with the last screw; held by that screw, its jagged end sticks out.
    Outer,
}

/// Something it can carry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Thing {
    /// A number of damage with its minus sign, which is the handle; `rim` is the colour of its edge. `turn` 0 to 1
    /// turns the digits over behind the minus: 66 at 1 is a 99.
    Number {
        value: i64,
        rim: Rgb,
        turn: f64,
    },
    /// A letter of the enemy's name.
    Letter {
        ch: char,
        rim: Rgb,
    },
    /// The enemy's health bar in its colour `col`, `lit` of it full (from its outer end). `bend` is the angle it is
    /// bent through from end to end (radians, up when it points right), `stretch` how long it is pulled (1 as it is).
    Bar {
        lit: f64,
        col: Rgb,
        cut: Cut,
        bend: f64,
        stretch: f64,
    },
    Bread,
    Baguette,
}

/// The bar out of the wall: its length (as on the score board) and its height, and where the beak has it.
pub(super) const BAR_LEN: f64 = 126.0;
const BAR_H: f64 = 13.0;
const BAR_GRIP: f64 = 19.0;
const BAR_CUT: f64 = 64.0;
/// Its broken edge: how far across (px from the middle) and how far out.
const TEETH: [P2; 6] = [
    (-6.6, 0.0),
    (-3.4, 6.5),
    (-0.6, -2.5),
    (2.6, 4.5),
    (4.6, -3.0),
    (6.6, 1.5),
];
/// The bar's light frame and its empty inside.
const FRAME: Rgb = [214, 210, 224];
const WELL: Rgb = [44, 34, 58];

const FACE: Rgb = [255, 250, 236];
/// The edge of a letter out of a gold word.
const GILT: Rgb = [146, 78, 26];
/// Crust (lit, mid, shade) and crumb.
const CRUST: [Rgb; 3] = [[232, 170, 88], [196, 122, 50], [132, 72, 28]];
const CRUMB: [Rgb; 2] = [[255, 238, 194], [240, 208, 146]];

/// The minus sign's length and the gap after it, in font pixels: longer than the font's, because the beak hides half.
const MINUS: f64 = 8.0;
const GAP: f64 = 1.0;
/// Where the beak has it, from its left end.
const HANDLE: f64 = 1.4;

/// How many pixels a font pixel of the number has: as its pop-up had, bigger for more.
fn cell(value: i64) -> f64 {
    match value.abs() {
        0..20 => 2.0,
        20..60 => 3.0,
        _ => 4.0,
    }
}

/// The edge's colour: the fighter's, brought to where white stands out on it and it stands out on black.
fn legible(c: Rgb) -> Rgb {
    let l = 0.30 * f64::from(c[0]) + 0.59 * f64::from(c[1]) + 0.11 * f64::from(c[2]);
    if l > 150.0 {
        mix(c, [20, 14, 34], ((l - 150.0) / 150.0).min(0.5))
    } else if l < 60.0 {
        mix(c, [170, 170, 200], (60.0 - l) / 110.0)
    } else {
        c
    }
}

/// The dark side of a thing of this colour.
fn shade(c: Rgb) -> Rgb {
    mix(c, [14, 8, 26], 0.62)
}

/// Whether the font's glyph of `ch` is set at font pixel (`x`, `y`). Two pixels that only touch at a corner fall apart
/// when they are turned: a bridge between them, `web` of a font pixel wide, holds them together.
fn dot(ch: char, x: f64, y: f64, web: f64) -> bool {
    let Some(g) = font::glyph(ch.to_ascii_uppercase()) else {
        return false;
    };
    let on = |x: f64, y: f64| (0.0..5.0).contains(&x) && (0.0..7.0).contains(&y) && g[y as usize][x as usize];
    if on(x, y) {
        return true;
    }
    // the nearest corner, and the three other pixels round it
    let (dx, dy) = (x - x.round(), y - y.round());
    let (ax, ay) = (x - dx.signum(), y - dy.signum());
    dx.abs() + dy.abs() < web && on(ax, y) && on(x, ay) && !on(ax, ay)
}

/// How wide that bridge is for a thing turned by `rot`: none for one that lies level or stands upright.
fn web(rot: f64) -> f64 {
    0.62 * dmath::sin(2.0 * rot).abs().sqrt()
}

/// A thing's flat drawing: its colour at a point (px, y down, the grip at the origin), and points round all of it.
struct Flat<'a> {
    ink: Box<dyn Fn(f64, f64) -> Option<Rgb> + 'a>,
    round: Vec<P2>,
    /// The edge's colour and thickness.
    rim: Option<(Rgb, f64)>,
    side: Rgb,
}

/// How a flat drawing lies on the frame.
struct Lay {
    at: P2,
    ang: f64,
    /// Scale along and across itself, and how far the frame squeezes it from above.
    sx: f64,
    sy: f64,
    flat: f64,
    /// The dark side's depth, px.
    solid: f64,
}

impl Lay {
    fn px(&self, v: P2) -> P2 {
        let p = turned((v.0 * self.sx, v.1 * self.sy), self.ang);
        (self.at.0 + p.0, self.at.1 + p.1 * self.flat)
    }
}

/// Draws `f` as it lies: line, dark side, edge, face.
fn stamp(cv: &mut Canvas, f: &Flat<'_>, lay: &Lay) {
    let s = lay.sx.min(lay.sy);
    if s < 0.05 {
        return;
    }
    let edge = f.rim.map_or(0.0, |r| (r.1 * s.min(1.3)).max(1.0));
    let deep = lay.solid.max(0.0).round() as i32;
    let m = edge.ceil() as i32 + 2;
    let pts: Vec<P2> = f.round.iter().map(|&p| lay.px(p)).collect();
    let min = |g: fn(&P2) -> f64| pts.iter().map(g).fold(f64::INFINITY, f64::min).max(-1e5).floor() as i32;
    let max = |g: fn(&P2) -> f64| pts.iter().map(g).fold(f64::NEG_INFINITY, f64::max).min(1e5).ceil() as i32;
    let (x0, x1) = (min(|p| p.0) - m, max(|p| p.0) + m);
    let (y0, y1) = (min(|p| p.1) - m, max(|p| p.1) + m + deep);
    if x1 < cv.x0 || y1 < cv.y0 || x0 >= cv.x0 + cv.w || y0 >= cv.y0 + cv.h {
        return;
    }
    let (w, h) = ((x1 - x0 + 1).min(2000), (y1 - y0 + 1).min(2000));
    let mut face: Vec<Option<Rgb>> = vec![None; (w * h) as usize];
    for j in 0..h {
        for i in 0..w {
            let d = (
                f64::from(x0 + i) + 0.5 - lay.at.0,
                (f64::from(y0 + j) + 0.5 - lay.at.1) / lay.flat,
            );
            let v = turned(d, -lay.ang);
            face[(j * w + i) as usize] = (f.ink)(v.0 / lay.sx, v.1 / lay.sy);
        }
    }
    // the edge: every pixel this near the face
    let mut body: Vec<bool> = face.iter().map(Option::is_some).collect();
    if edge > 0.0 {
        let r = edge.round() as i32;
        let brush: Vec<(i32, i32)> = (-r..=r)
            .flat_map(|a| (-r..=r).map(move |b| (a, b)))
            .filter(|&(a, b)| f64::from(a * a + b * b) <= edge * edge + 1.05)
            .collect();
        for j in 0..h {
            for i in 0..w {
                if face[(j * w + i) as usize].is_none() {
                    continue;
                }
                for &(a, b) in &brush {
                    let (x, y) = (i + a, j + b);
                    if x >= 0 && y >= 0 && x < w && y < h {
                        body[(y * w + x) as usize] = true;
                    }
                }
            }
        }
    }
    let on = |v: &[bool], x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && v[(y * w + x) as usize];
    let mut all = body.clone();
    for j in 0..h {
        for i in 0..w {
            if (1..=deep).any(|k| on(&body, i, j - k)) {
                all[(j * w + i) as usize] = true;
            }
        }
    }
    for j in 0..h {
        for i in 0..w {
            let k = (j * w + i) as usize;
            let c = if let Some(c) = face[k] {
                c
            } else if body[k] {
                f.rim.map_or(OUT, |r| r.0)
            } else if all[k] {
                f.side
            } else if [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(a, b)| on(&all, i + a, j + b))
            {
                OUT
            } else {
                continue;
            };
            cv.put(x0 + i, y0 + j, c);
        }
    }
}

/// How far a point is outside a slice of bread (below 0: inside it), px.
fn slice(x: f64, y: f64) -> f64 {
    let (a, b) = (x.abs() - 8.6, (y - 3.8).abs() - 6.4);
    let block = len((a.max(0.0), b.max(0.0))) + a.max(b).min(0.0) - 2.4;
    let top = len((x.abs() - 5.4, (y + 4.6) * 1.12)) - 7.0;
    block.min(top)
}

/// How far a point is outside a baguette.
fn loaf(x: f64, y: f64) -> f64 {
    let u = (x / 35.0).abs().min(1.0);
    let bow = y + 1.6 * (1.0 - u * u);
    let r = 7.4 * (1.0 - u * u * u * u).max(0.0).sqrt();
    if x.abs() > 35.0 {
        len((x.abs() - 35.0, bow))
    } else {
        bow.abs() - r
    }
}

impl Thing {
    /// How wide and how high it is at size 1, without its edge and side: px.
    pub fn size(&self) -> P2 {
        match *self {
            Thing::Number { value, .. } => {
                let k = cell(value);
                let n = value.abs().to_string().len() as f64;
                ((MINUS + GAP + 6.0 * n - 1.0) * k, 7.0 * k)
            }
            Thing::Letter { .. } => (15.0, 21.0),
            Thing::Bar { cut, stretch, .. } => match cut {
                Cut::Whole => (BAR_LEN * stretch, BAR_H),
                Cut::Inner => (BAR_CUT * stretch, BAR_H),
                Cut::Outer => ((BAR_LEN - BAR_CUT) * stretch, BAR_H),
            },
            Thing::Bread => (25.0, 25.0),
            Thing::Baguette => (70.0, 16.0),
        }
    }

    /// Its flat drawing with the grip at the origin, for a thing turned by `rot` (the light stays above).
    fn flat(&self, rot: f64) -> Flat<'_> {
        let flip = dmath::cos(rot) < 0.0;
        let boxed = |a: P2, b: P2| vec![a, (b.0, a.1), b, (a.0, b.1)];
        match *self {
            Thing::Number { value, rim, turn } => {
                let k = cell(value);
                let text: Vec<char> = value.abs().to_string().chars().collect();
                let wide = 6.0 * text.len() as f64 - 1.0;
                let mid = MINUS + GAP + wide / 2.0;
                let turn = turn * dmath::PI;
                let web = web(rot + turn);
                let rim = legible(rim);
                let far = if turn == 0.0 { 3.5 } else { 0.5 * wide.max(7.0) + 1.5 };
                Flat {
                    ink: Box::new(move |x, y| {
                        let (x, y) = (x / k + HANDLE, y / k);
                        if (0.0..MINUS).contains(&x) && y.abs() < 0.84 {
                            return Some(FACE);
                        }
                        let v = turned((x - mid, y), -turn);
                        let (u, w) = (v.0 + wide / 2.0, v.1 + 3.5);
                        if u < 0.0 || u >= wide {
                            return None;
                        }
                        let i = (u / 6.0) as usize;
                        dot(*text.get(i)?, u - 6.0 * i as f64, w, web).then_some(FACE)
                    }),
                    round: boxed(
                        (-HANDLE * k, -far * k),
                        ((mid + (wide / 2.0).max(far) - HANDLE) * k, far * k),
                    ),
                    rim: Some((rim, if k < 2.5 { 1.3 } else { 2.0 })),
                    side: shade(rim),
                }
            }
            Thing::Letter { ch, rim } => {
                // (one of the gold words' letters stays gold)
                let (face, rim) = if rim == GOLD {
                    (GOLD, GILT)
                } else {
                    (FACE, legible(rim))
                };
                let web = web(rot);
                Flat {
                    ink: Box::new(move |x, y| dot(ch, x / 3.0 + 2.5, y / 3.0 + 3.5, web).then_some(face)),
                    round: boxed((-7.5, -10.5), (7.5, 10.5)),
                    rim: Some((rim, 2.0)),
                    side: shade(rim),
                }
            }
            Thing::Bar {
                lit,
                col,
                cut,
                bend,
                stretch,
            } => bar(lit.clamp(0.0, 1.0), col, cut, bend, stretch.max(0.2), flip),
            Thing::Bread => Flat {
                ink: Box::new(move |x, y| {
                    let (x, y) = (x - 11.0, y);
                    let d = slice(x, y);
                    if d > 0.0 {
                        return None;
                    }
                    if d > -2.7 {
                        return Some(CRUST[if y < -6.0 { 0 } else { 1 }]);
                    }
                    let hole = [
                        (-4.0, -3.0),
                        (3.0, -6.0),
                        (5.0, 2.0),
                        (-2.0, 5.0),
                        (-6.0, 7.0),
                        (1.5, -0.5),
                        (6.0, 8.0),
                    ]
                    .iter()
                    .any(|&(a, b)| (x - a).abs() < 1.05 && (y - b).abs() < 1.05);
                    Some(CRUMB[usize::from(hole || d > -3.8)])
                }),
                round: boxed((-1.0, -13.0), (23.0, 13.0)),
                rim: None,
                side: CRUST[2],
            },
            Thing::Baguette => Flat {
                ink: Box::new(move |x, y| {
                    let x = x - 30.0;
                    let d = loaf(x, y);
                    if d > 0.0 {
                        return None;
                    }
                    let y = if flip { -y } else { y };
                    let bow = y + 1.6 * (1.0 - (x / 35.0) * (x / 35.0));
                    // the cuts across its top
                    let u = x - 0.9 * bow;
                    let cut = (u + 28.0).rem_euclid(14.0);
                    if x.abs() < 29.0 && cut < 4.4 && bow.abs() < 4.6 {
                        return Some(if cut < 1.4 { CRUST[2] } else { CRUMB[1] });
                    }
                    Some(if bow < -3.4 {
                        CRUST[0]
                    } else if bow > 3.0 {
                        CRUST[2]
                    } else {
                        CRUST[1]
                    })
                }),
                round: boxed((-6.0, -11.0), (66.0, 9.0)),
                rim: None,
                side: mix(CRUST[2], OUT, 0.4),
            },
        }
    }

    /// Where a letter's middle is when it is held at `grip` and sticks out along `ang`, and how it is turned: it always
    /// stands so that it can be read, and turns over quickly on its way past straight up or straight down.
    fn letter(ang: f64) -> (f64, f64) {
        let a = ang.rem_euclid(dmath::TAU);
        let deg = |x: f64| x * dmath::PI / 180.0;
        let (q, h) = (dmath::PI / 2.0, deg(24.0));
        // how far it is from the nearest upright, 0 there
        let turn = |a: f64, mid: f64| {
            let u = (a - mid + h) / (2.0 * h);
            lerp(q - h, h - q, u * u * (3.0 - 2.0 * u))
        };
        let rot = if (a - q).abs() < h {
            turn(a, q)
        } else if (a - 3.0 * q).abs() < h {
            turn(a, 3.0 * q)
        } else if a > q && a < 3.0 * q {
            a - dmath::PI
        } else if a >= 3.0 * q {
            a - dmath::TAU
        } else {
            a
        };
        let t = a - rot;
        let (c, s) = (dmath::cos(t) * 9.5, dmath::sin(t) * 12.5);
        ((c * c + s * s).sqrt() - 4.0, rot)
    }

    /// Draws it held: `grip` is the frame pixel between the halves of the beak (on the minus sign, on a letter's
    /// nearest edge, 19 px from the bar's inner end, on the screw of its outer half), `ang` the way it sticks out of the
    /// beak (0 right, `PI / 2` up), `s` its size. `squash` over 1 pulls it long and thin along `ang`, under 1 the other
    /// way (1.3, 0.8, 1 is the pop of something that came loose).
    ///
    /// A number turns with `ang` like a stick, so pointing left it would stand on its head: a goose that faces left has
    /// it by the other end ([`super::goose::carry`], [`Thing::handle`]). A letter can be read at every angle.
    pub fn draw(&self, cv: &mut Canvas, grip: P2, ang: f64, s: f64, squash: f64) {
        let squash = squash.clamp(0.2, 4.0);
        let (sx, sy) = (s * squash, s / squash.sqrt());
        let (mut at, mut rot) = (grip, ang);
        if let Thing::Letter { .. } = self {
            let (d, r) = Thing::letter(ang);
            at = add(grip, mul(dir(ang), d * sx));
            rot = r;
        }
        let lay = Lay {
            at,
            ang: rot,
            sx,
            sy,
            flat: 1.0,
            solid: 4.0 * s,
        };
        stamp(cv, &self.flat(rot), &lay);
    }

    /// The grip to draw it with ([`Thing::draw`]) so that the beak, at `beak`, has it `side` of the way along: 0 by its
    /// near end, 1 by its far end, so that it sticks out against `ang`. Half way (the goose faces us) it hangs under the
    /// beak, clear of the eyes. See [`super::goose::carry`].
    pub fn handle(&self, beak: P2, ang: f64, s: f64, side: f64) -> P2 {
        let (wide, high) = self.size();
        let side = side.clamp(0.0, 1.0);
        let (near, far) = match *self {
            Thing::Number { value, .. } => (0.0, wide + 1.0 - HANDLE * cell(value)),
            Thing::Letter { .. } => (0.0, 2.0 * Thing::letter(ang).0),
            Thing::Bar { cut: Cut::Outer, .. } => (0.0, wide - 10.0),
            Thing::Bar { .. } => (5.0 - BAR_GRIP, wide - 5.0 - BAR_GRIP),
            Thing::Bread => (0.0, 22.0),
            Thing::Baguette => (0.0, 60.0),
        };
        let hang = 4.0 * side * (1.0 - side) * 0.5 * high;
        add(sub(beak, mul(dir(ang), lerp(near, far, side) * s)), (0.0, hang * s))
    }

    /// From its middle to its grip at size 1, px.
    fn middle(&self) -> P2 {
        match *self {
            Thing::Number { value, .. } => (0.5 * self.size().0 - HANDLE * cell(value), 0.0),
            Thing::Letter { .. } => (0.0, 0.0),
            Thing::Bar { cut: Cut::Outer, .. } => (0.5 * self.size().0 - 5.0, 0.0),
            Thing::Bar { .. } => (0.5 * self.size().0 - BAR_GRIP, 0.0),
            Thing::Bread => (11.0, 0.0),
            Thing::Baguette => (30.0, 0.0),
        }
    }

    /// Lying about: its middle at `at`, turned by `tilt` from level, seen a little from above.
    pub fn lying(&self, cv: &mut Canvas, at: P2, tilt: f64, s: f64) {
        stamp(cv, &self.flat(tilt), &self.floor(at, tilt, s, 3.0));
    }

    /// The shadow of [`Thing::lying`] with the same numbers, for a canvas of its own (`Canvas::lay_glass`): `up` is how
    /// far over the floor it is, px.
    pub fn shadow(&self, cv: &mut Canvas, at: P2, tilt: f64, s: f64, up: f64) {
        let f = self.flat(tilt);
        let black = Flat {
            ink: Box::new(|x, y| (f.ink)(x, y).map(|_| OUT)),
            round: f.round.clone(),
            rim: Some((OUT, f.rim.map_or(1.0, |r| r.1 + 1.0))),
            side: OUT,
        };
        let at = (at.0 + 2.0 * s + 0.25 * up, at.1 + 5.0 * s + up);
        stamp(cv, &black, &self.floor(at, tilt, s, 2.0));
    }

    fn floor(&self, at: P2, tilt: f64, s: f64, solid: f64) -> Lay {
        let mut lay = Lay {
            at,
            ang: tilt,
            sx: s,
            sy: s,
            flat: 0.88,
            solid: solid * s,
        };
        lay.at = sub(add(at, at), lay.px(self.middle()));
        lay
    }
}

/// A name in the numbers' lettering, its middle at `at`: `cell` pixels to a font pixel, `wide` and `high` times that,
/// the edge in the colour `rim`.
pub(super) fn sign(cv: &mut Canvas, text: &str, at: P2, cell: f64, (wide, high): P2, rim: Rgb) {
    let text: Vec<char> = text.chars().collect();
    let half = 3.0 * text.len() as f64 - 0.5;
    let rim = legible(rim);
    let f = Flat {
        ink: Box::new(move |x, y| {
            let (u, v) = (x / cell + half, y / cell + 3.5);
            if u < 0.0 || u >= 2.0 * half {
                return None;
            }
            let i = (u / 6.0) as usize;
            dot(*text.get(i)?, u - 6.0 * i as f64, v, 0.0).then_some(FACE)
        }),
        round: vec![
            (-half * cell, -3.5 * cell),
            (half * cell, -3.5 * cell),
            (half * cell, 3.5 * cell),
            (-half * cell, 3.5 * cell),
        ],
        rim: Some((rim, if cell < 2.5 { 1.3 } else { 2.0 })),
        side: shade(rim),
    };
    let lay = Lay {
        at,
        ang: 0.0,
        sx: wide,
        sy: high,
        flat: 1.0,
        solid: cell,
    };
    stamp(cv, &f, &lay);
}

/// The health bar's flat drawing.
fn bar(lit: f64, col: Rgb, cut: Cut, bend: f64, stretch: f64, flip: bool) -> Flat<'static> {
    let whole = BAR_LEN * stretch;
    let split = BAR_CUT * stretch;
    let k = bend / BAR_LEN;
    // how much thinner it is in the middle, pulled long
    let thin = (1.15 * (stretch - 1.0)).clamp(0.0, 0.56);
    let to = move |x: f64| {
        if cut == Cut::Outer {
            whole - 5.0 - x
        } else {
            x + BAR_GRIP
        }
    };
    let half = move |u: f64| 0.5 * BAR_H * (1.0 - thin * dmath::sin(dmath::PI * (u / whole).clamp(0.0, 1.0)));
    let up = |c: Rgb, a: f64, b: f64| c.map(|v| (f64::from(v) * a + b).min(255.0) as u8);
    let (top, low) = (up(col, 0.55, 115.0), up(col, 0.65, 0.0));
    let (from, till) = match cut {
        Cut::Whole => (0.0, whole),
        Cut::Inner => (0.0, split),
        Cut::Outer => (split, whole),
    };
    let ink = move |x: f64, y: f64| -> Option<Rgb> {
        // along and across it, bent round the grip
        let (x, y) = if k.abs() < 1e-5 {
            (x, y)
        } else {
            let (r, y) = (1.0 / k.abs(), if k > 0.0 { y } else { -y });
            let d = len((x, y + r));
            let v = d - r;
            (dmath::atan2(x, y + r) * r, if k > 0.0 { v } else { -v })
        };
        let u = to(x);
        let h = half(u);
        // the broken end: two teeth
        let jag = TEETH.windows(2).find(|w| y <= w[1].0).map_or(0.0, |w| {
            lerp(w[0].1, w[1].1, ((y - w[0].0) / (w[1].0 - w[0].0)).clamp(0.0, 1.0))
        });
        let (a, b) = match cut {
            Cut::Whole => (from, till),
            Cut::Inner => (from, till + jag),
            Cut::Outer => (from + jag, till),
        };
        if y.abs() > h || u < a || u > b {
            return None;
        }
        let v = if flip == (cut == Cut::Outer) { y } else { -y };
        let v = if cut == Cut::Outer { -v } else { v };
        let end = match cut {
            Cut::Whole => (u - a).min(b - u),
            Cut::Inner => u - a,
            Cut::Outer => b - u,
        };
        // the screws in its ends
        if (u - 5.0).abs() < 1.2 && y.abs() < 1.2 || (u - (whole - 5.0)).abs() < 1.2 && y.abs() < 1.2 {
            return Some(OUT);
        }
        // the torn edge is bright
        let torn = match cut {
            Cut::Whole => f64::INFINITY,
            Cut::Inner => b - u,
            Cut::Outer => u - a,
        };
        if h - y.abs() < 1.5 || end < 1.5 || torn < 2.4 {
            return Some(FRAME);
        }
        let on = u - whole * (1.0 - lit);
        Some(if on < 0.0 || lit <= 0.0 {
            if v < 1.8 - h * 0.62 {
                mix(WELL, [255; 3], 0.10)
            } else {
                WELL
            }
        } else if on < 1.4 && lit < 0.995 {
            [255, 236, 200]
        } else if v < 3.4 - h {
            top
        } else if v > h - 3.4 {
            low
        } else {
            col
        })
    };
    let (a, b) = match cut {
        Cut::Outer => (-5.0, whole - 5.0 - split + 7.0),
        _ => (-BAR_GRIP, till - BAR_GRIP + 7.0),
    };
    let mut round = Vec::with_capacity(26);
    for i in 0..=12 {
        let x = lerp(a, b, f64::from(i) / 12.0);
        for h in [-0.5 * BAR_H - 1.0, 0.5 * BAR_H + 1.0] {
            round.push(if k.abs() < 1e-5 {
                (x, h)
            } else {
                let (r, t) = (1.0 / k.abs(), x * k.abs());
                let d = r + if k > 0.0 { h } else { -h };
                let y = d * dmath::cos(t) - r;
                (d * dmath::sin(t), if k > 0.0 { y } else { -y })
            });
        }
    }
    Flat {
        ink: Box::new(ink),
        round,
        rim: None,
        side: shade(mix(col, WELL, 0.35)),
    }
}

/// The pieces `thing` breaks into, `u` (0 to 1) of the way through their life. The first four arguments are those it was
/// last drawn with ([`Thing::draw`]); `blow` is how far the blow carries the pieces, px. They hop twice, lie, and shrink
/// away at the end; the same `seed` always breaks it the same way.
#[allow(clippy::too_many_arguments)]
pub(super) fn chips(cv: &mut Canvas, thing: &Thing, grip: P2, ang: f64, s: f64, blow: P2, u: f64, seed: u64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let (mut at, mut rot) = (grip, ang);
    if let Thing::Letter { .. } = thing {
        let (d, r) = Thing::letter(ang);
        at = add(grip, mul(dir(ang), d * s));
        rot = r;
    }
    let f = thing.flat(rot);
    let lay = Lay {
        at,
        ang: rot,
        sx: s,
        sy: s,
        flat: 1.0,
        solid: 0.0,
    };
    let near = |g: fn(f64, f64) -> f64, i: f64, y: bool| f.round.iter().map(|q| if y { q.1 } else { q.0 }).fold(i, g);
    let (x0, x1) = (
        near(f64::min, f64::INFINITY, false),
        near(f64::max, f64::NEG_INFINITY, false),
    );
    let (y0, y1) = (
        near(f64::min, f64::INFINITY, true),
        near(f64::max, f64::NEG_INFINITY, true),
    );
    let grain = match thing {
        Thing::Number { value, .. } => 1.9 * cell(*value),
        Thing::Letter { .. } => 5.4,
        Thing::Bar { .. } => 9.0,
        _ => 5.0,
    };
    let mid = lay.px((0.5 * (x0 + x1), 0.5 * (y0 + y1)));
    let (nx, ny) = (((x1 - x0) / grain).ceil() as u64, ((y1 - y0) / grain).ceil() as u64);
    let mut n = 0;
    for j in 0..ny {
        for i in 0..nx {
            let q = (x0 + (i as f64 + 0.5) * grain, y0 + (j as f64 + 0.5) * grain);
            let Some(col) = (f.ink)(q.0, q.1).or_else(|| (f.ink)(q.0 + grain * 0.3, q.1)) else {
                continue;
            };
            n += 1;
            let r = |k: u64| dice(seed, 17 * (j * nx + i) + k);
            let from = lay.px(q);
            // it flies fast, then slides to a stop
            let go = 1.0 - (1.0 - u) * (1.0 - u) * (1.0 - u);
            let away = sub(from, mid);
            let away = mul(away, 1.0 / len(away).max(6.0));
            let p = add(
                add(from, mul(blow, go * (0.25 + 0.85 * r(1)))),
                mul(away, go * (10.0 + 26.0 * r(2)) * s),
            );
            let hop = if u < 0.42 {
                let w = u / 0.42;
                4.0 * w * (1.0 - w) * (10.0 + 26.0 * r(3))
            } else if u < 0.66 {
                let w = (u - 0.42) / 0.24;
                4.0 * w * (1.0 - w) * (2.0 + 6.0 * r(3))
            } else {
                0.0
            };
            let size = 0.62 * grain * s * (0.65 + 0.5 * r(4)) * (1.0 - smooth(0.80, 1.0, u));
            if size < 0.6 {
                continue;
            }
            let turn = rot + go * (r(5) - 0.5) * 14.0;
            let at = (p.0, p.1 - hop * s + go * 7.0 * s);
            let quad: Vec<P2> = [(-1.0, -0.8), (0.9, -1.0), (1.0, 0.7), (-0.8, 1.0)]
                .iter()
                .enumerate()
                .map(|(k, &(a, b))| {
                    let m = size * (0.75 + 0.45 * r(6 + k as u64));
                    add(at, turned((a * m, b * m), turn))
                })
                .collect();
            let col = match (n % 5, f.rim) {
                (0 | 3, Some(rim)) => rim.0,
                (4, _) => f.side,
                _ => col,
            };
            flat(cv, &quad, col, Some(OUT));
        }
    }
}

/// Three strands of chewing gum from the edge of a letter (`from`) to the enemy's rim (`to`), hanging through by `sag`
/// px, `thin` (0 to 1) worn away in the middle, in the enemy's colour.
pub(super) fn gum(cv: &mut Canvas, from: P2, to: P2, sag: f64, thin: f64, col: Rgb) {
    let v = sub(to, from);
    let l = len(v);
    if l < 1.0 {
        return;
    }
    let n = (-v.1 / l, v.0 / l);
    let col = legible(col);
    let tone = [mix(col, [255; 3], 0.55), col, shade(col)];
    let waist = lerp(3.4, 0.7, thin.clamp(0.0, 1.0));
    for (i, (a, b)) in [(-7.5, -13.0), (7.5, 13.0), (0.0, 0.5)].into_iter().enumerate() {
        let (p, q) = (add(from, mul(n, a)), add(to, mul(n, b)));
        let hang = sag * [0.75, 1.25, 1.0][i];
        // the outer strands draw together as they stretch
        let pull = |t: f64| mul(n, -0.35 * a * t);
        let c1 = add(add(add(p, mul(v, 0.33)), pull(1.0)), (0.0, hang * 1.33));
        let c2 = add(add(sub(q, mul(v, 0.33)), pull(1.6)), (0.0, hang * 1.33));
        let pts: Vec<P2> = (0..=18).map(|k| cubic([p, c1, c2, q], f64::from(k) / 18.0)).collect();
        let rad: Vec<f64> = (0..=18)
            .map(|k| {
                let u = f64::from(k) / 18.0;
                let e = (2.0 * u - 1.0).abs();
                lerp(waist, 3.9, e * e * e)
            })
            .collect();
        rod(cv, &pts, &rad, tone, OUT);
    }
}
