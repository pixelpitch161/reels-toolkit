//! A fighter's picture as a flat thing ([`Card`]), and its instrument as a firework ([`Sparks`]).
//!
//! A card is a page with the fighter's ball on it: the page's middle is the ball's, one ball's radius to the right is `u` 1,
//! one up the page `v` 1. It stands in the world by its [`Place`], as a [`Tool`](super::super::fx::Tool) does, among the
//! balls, and casts a shadow.

use bf_core::dmath;
use bf_dive::stage::Sq;

use super::super::air::{P3, What};
use super::super::fx::{Fx, Place, WHITE, eo, seg};
use super::super::geo::Geo;
use super::super::hud::cut_out;
use super::super::pen::{INK, Rgba, mix};
use super::Pictures;
use crate::bold::px::{self, Surface, rnd};
use crate::boxlook::{BallOn, View};
use crate::camera::V3;
use crate::img::Img;

/// Paper, and paper in the shade.
const PAPER: V3 = [252.0, 248.0, 238.0];
const SHADED: V3 = [186.0, 190.0, 216.0];

/// What is on a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shows {
    /// Its glass ball with the instrument in it.
    Ball,
    /// Its glass ball with nothing in it.
    Glass,
    /// Its instrument without the ball.
    Instrument,
    /// A round of white paper with the instrument printed on it.
    Paper,
    /// A child's drawing of it, crooked in its own way for each number.
    Crayon(u32),
}

/// A flat picture of a fighter: made with [`Card::new`] and the like, changed step by step, drawn with [`Fx::card`].
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    who: usize,
    place: Place,
    shows: Shows,
    size: f64,
    squash: (f64, f64),
    yaw: Option<f64>,
    roll: f64,
    tint: V3,
    a: f64,
    /// Which of its quarters are left.
    quarters: [bool; 4],
    /// Torn down its middle: which half is left (-1 the left one, 1 the right one), and how the edge runs.
    torn: Option<(f64, u32)>,
    /// Only what lies inside this line is left.
    only: Vec<(f64, f64)>,
    edge: Option<(V3, f64)>,
}

impl Card {
    fn showing(shows: Shows, who: usize, place: Place) -> Card {
        Card {
            who,
            place,
            shows,
            size: 1.0,
            squash: (1.0, 1.0),
            yaw: None,
            roll: 0.0,
            tint: [1.0; 3],
            a: 1.0,
            quarters: [true; 4],
            torn: None,
            only: Vec::new(),
            edge: None,
        }
    }

    /// Fighter `who`'s ball at `place`, as big as it is. With `Place::facing(s.mid(who), 0.0)` it looks just as the ball
    /// itself, which is then hidden with [`Body::HIDDEN`](super::super::moves::Body::HIDDEN).
    pub fn new(who: usize, place: Place) -> Card {
        Card::showing(Shows::Ball, who, place)
    }

    /// Only the glass of its ball, with nothing in it.
    pub fn glass(who: usize, place: Place) -> Card {
        Card::showing(Shows::Glass, who, place)
    }

    /// Only its instrument, as big as it is in the ball.
    pub fn instrument(who: usize, place: Place) -> Card {
        Card::showing(Shows::Instrument, who, place)
    }

    /// A round of white paper as big as its ball, with its instrument on it.
    pub fn paper(who: usize, place: Place) -> Card {
        Card::showing(Shows::Paper, who, place)
    }

    /// What a child would draw of it, in wobbly crayon. Another `seed` is another drawing: change it every half beat and
    /// the lines are alive.
    pub fn crayon(who: usize, place: Place, seed: u32) -> Card {
        Card::showing(Shows::Crayon(seed), who, place)
    }

    /// This many times as big.
    pub fn size(self, size: f64) -> Card {
        Card { size, ..self }
    }

    /// Pressed about its middle: so much of its width and so much of its height.
    pub fn squash(self, wide: f64, high: f64) -> Card {
        Card {
            squash: (wide, high),
            ..self
        }
    }

    /// Its instrument turned about the upright, degrees: turned on and on it looks solid. (By itself it stands as it does in
    /// the ball.)
    pub fn yaw(self, yaw: f64) -> Card {
        Card { yaw: Some(yaw), ..self }
    }

    /// Its instrument tilted on the page, clockwise, degrees.
    pub fn roll(self, roll: f64) -> Card {
        Card { roll, ..self }
    }

    /// What each part of its colour is multiplied with.
    pub fn tint(self, tint: V3) -> Card {
        Card { tint, ..self }
    }

    /// So much of it shows, 0 to 1.
    pub fn fade(self, a: f64) -> Card {
        Card { a, ..self }
    }

    /// Without quarter `n`: 0 is the upper left one, 1 the upper right, 2 the lower left, 3 the lower right.
    pub fn without(mut self, n: usize) -> Card {
        if let Some(q) = self.quarters.get_mut(n) {
            *q = false;
        }
        self
    }

    /// Torn in two down its middle: its left half, or its right one. The two halves of one `seed` fit.
    pub fn torn(self, left: bool, seed: u32) -> Card {
        Card {
            torn: Some((if left { -1.0 } else { 1.0 }, seed)),
            ..self
        }
    }

    /// Only what lies inside this line, in ball's radii from its middle (to the right, and up).
    pub fn only(self, line: &[(f64, f64)]) -> Card {
        Card {
            only: line.to_vec(),
            ..self
        }
    }

    /// With a rim in `col` round it, `wide` floor units, inside the dark outline: a plate, a medal, a sticker.
    pub fn edge(self, col: V3, wide: f64) -> Card {
        Card {
            edge: Some((col, wide)),
            ..self
        }
    }

    /// Whether page point `(u, v)` is left of it.
    fn left(&self, u: f64, v: f64) -> bool {
        let n = usize::from(u >= 0.0) + 2 * usize::from(v < 0.0);
        if !self.quarters[n] {
            return false;
        }
        if let Some((side, seed)) = self.torn
            && (u - jag(seed, v)) * side < 0.0
        {
            return false;
        }
        self.only.is_empty() || holds(&self.only, (u, v))
    }

    /// Whether anything of it is gone.
    fn cut(&self) -> bool {
        self.quarters != [true; 4] || self.torn.is_some() || !self.only.is_empty()
    }

    /// Its page's axes, a ball's radius long.
    fn axes(&self) -> (P3, P3) {
        let r = Geo::BALL_R * self.size;
        let by = |p: P3, k: f64| (p.0 * k, p.1 * k, p.2 * k);
        (by(self.place.x, r * self.squash.0), by(self.place.y, r * self.squash.1))
    }

    /// The outlines of what is left of it, for its shadow.
    pub(in super::super) fn outlines(&self) -> Vec<Vec<P3>> {
        if self.a < 0.5 {
            return Vec::new();
        }
        let (x, y) = self.axes();
        let out = if self.shows == Shows::Instrument { 0.6 } else { 1.0 };
        let on = |(u, v): (f64, f64)| {
            let (at, u, v) = (self.place.at, u * out, v * out);
            (
                at.0 + x.0 * u + y.0 * v,
                at.1 + x.1 * u + y.1 * v,
                at.2 + x.2 * u + y.2 * v,
            )
        };
        let round = |from: f64, to: f64, n: u32| {
            (0..=n).map(move |i| {
                let a = from + (to - from) * f64::from(i) / f64::from(n);
                (dmath::cos(a), dmath::sin(a))
            })
        };
        const H: f64 = dmath::PI / 2.0;
        if !self.only.is_empty() {
            return vec![self.only.iter().map(|&p| on(p)).collect()];
        }
        if let Some((side, _)) = self.torn {
            let from = if side < 0.0 { H } else { -H };
            return vec![round(from, from + 2.0 * H, 10).map(on).collect()];
        }
        if !self.cut() {
            return vec![round(0.0, 4.0 * H, 20).map(on).collect()];
        }
        let from = [H, 0.0, 2.0 * H, 3.0 * H];
        (0..4)
            .filter(|&n| self.quarters[n])
            .map(|n| {
                let arc = round(from[n], from[n] + H, 6);
                [(0.0, 0.0)].into_iter().chain(arc).map(on).collect()
            })
            .collect()
    }

    /// Its picture, `r` pixels to a ball's radius, its middle where `at` lies between the pixels.
    fn face(&self, pics: &Pictures, yaw: f64, at: (f64, f64), r: f64, behind: bool) -> Option<Face> {
        let art = pics.art(self.who);
        let ball = |empty: bool| {
            let look = BallOn {
                yaw: Some(yaw),
                roll: self.roll,
                empty,
                big: true,
                ..BallOn::default()
            };
            let (x0, y0, img) = cut_out(pics.kit, art, at, r, &look)?;
            Some(Face {
                c: (at.0 - f64::from(x0), at.1 - f64::from(y0)),
                r,
                img,
            })
        };
        match self.shows {
            Shows::Ball => ball(false),
            Shows::Glass => ball(true),
            Shows::Instrument => {
                let spr = pics.kit.instrument(art, r, yaw, self.roll)?;
                let half = (spr.w / 2) as f64;
                Some(Face {
                    c: (half + at.0.rem_euclid(1.0), half + at.1.rem_euclid(1.0)),
                    r,
                    img: Img::clone(&spr),
                })
            }
            Shows::Paper => paper(pics, art, yaw, self.roll, at, r, behind),
            Shows::Crayon(seed) => crayon(pics, self.who, yaw, self.roll, at, r, seed),
        }
    }

    /// Its page's middle.
    pub(super) fn at(&self) -> P3 {
        self.place.at
    }

    /// The same moved by `by`.
    pub(super) fn moved(&self, by: P3) -> Card {
        let (x, y, h) = self.place.at;
        Card {
            place: self.place.moved((x + by.0, y + by.1, h + by.2)),
            ..self.clone()
        }
    }

    /// Draws it.
    pub(in super::super) fn draw(&self, img: &mut dyn Surface, view: &View, pics: &Pictures) {
        let at = self.place.at;
        let (x, y) = self.axes();
        let k = view.px_per_unit(at.0, at.1, at.2);
        let long = |p: P3| (p.0 * p.0 + p.1 * p.1 + p.2 * p.2).sqrt();
        // (as many pixels as its longer side has on the screen)
        let r = Geo::BALL_R * self.size * k * self.squash.0.max(self.squash.1).clamp(0.2, 1.0);
        if !(r.is_finite() && r > 0.8) || self.a <= 0.0 || long(x) < 1e-6 || long(y) < 1e-6 {
            return;
        }
        let r = r.min(MOST);
        let s = view.to_screen(at.0, at.1, at.2);
        let yaw = self.yaw.unwrap_or_else(|| pics.kit.yaw_at(pics.art(self.who), at));
        let Some(page) = Page::new(view, at, x, y) else {
            return;
        };
        let Some(face) = self.face(pics, yaw, s, r, page.behind) else {
            return;
        };
        let rim = self.edge.map_or(0.0, |e| (e.1 * k).clamp(1.0, 8.0));
        let far = face.reach();
        let Some((x0, y0, x1, y1)) = page.bounds(view, far, rim + 2.0, img.size()) else {
            return;
        };
        let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
        // what is on each pixel of its corner of the picture
        let mut on: Vec<Option<(V3, f64)>> = vec![None; w * h];
        for py in 0..h {
            for px in 0..w {
                let Some((u, v)) = page.under(f64::from(x0) + px as f64 + 0.5, f64::from(y0) + py as f64 + 0.5) else {
                    continue;
                };
                if u.abs() > far || v.abs() > far || !self.left(u, v) {
                    continue;
                }
                on[py * w + px] = face.at(u, v).map(|(c, a)| {
                    let white = self
                        .torn
                        .is_some_and(|(side, seed)| (u - jag(seed, v)) * side < 1.6 / r.max(8.0));
                    let c = if white { PAPER } else { c };
                    (std::array::from_fn(|i| (c[i] * self.tint[i]).min(255.0)), a)
                });
            }
        }
        let solid = |x: i32, y: i32| {
            x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h && {
                let p = &on[y as usize * w + x as usize];
                p.is_some_and(|p| p.1 > 0.5)
            }
        };
        let line = self.cut() || rim > 0.0;
        // how far off it each pixel round it is, squared: told by the pixels along its edge
        let mut near = vec![f64::INFINITY; if line { w * h } else { 0 }];
        let reach = rim.ceil() as i32 + 1;
        for py in 0..if line { h as i32 } else { 0 } {
            for px in 0..w as i32 {
                let round = [(1, 0), (-1, 0), (0, 1), (0, -1)];
                if !solid(px, py) || round.iter().all(|d| solid(px + d.0, py + d.1)) {
                    continue;
                }
                for y in (py - reach).max(0)..(py + reach + 1).min(h as i32) {
                    for x in (px - reach).max(0)..(px + reach + 1).min(w as i32) {
                        let v = &mut near[y as usize * w + x as usize];
                        *v = v.min(f64::from((x - px) * (x - px) + (y - py) * (y - py)));
                    }
                }
            }
        }
        for py in 0..h as i32 {
            for px in 0..w as i32 {
                let (sx, sy) = (x0 + px, y0 + py);
                if let Some((c, a)) = on[py as usize * w + px as usize]
                    && (a > 0.5 || !line)
                {
                    img.mix(sx, sy, c, a * self.a);
                    continue;
                }
                if !line {
                    continue;
                }
                let near = near[py as usize * w + px as usize].sqrt();
                if near <= rim + 0.01 {
                    let col = self.edge.map_or(INK, |e| e.0);
                    // (lit from above)
                    let up = solid(px, py + rim.ceil() as i32) && !solid(px, py - rim.ceil() as i32);
                    img.mix(sx, sy, if up { mix(col, WHITE, 0.45) } else { col }, self.a);
                } else if near <= rim + 1.1 {
                    img.mix(sx, sy, INK, self.a);
                }
            }
        }
    }
}

/// The most pixels a card's ball has in its radius: past it, its pixels grow.
const MOST: f64 = 150.0;

/// Where the torn edge of `seed` is at height `v` of the page.
fn jag(seed: u32, v: f64) -> f64 {
    let at = |i: f64| (rnd(u64::from(seed) + 7, (i + 40.0) as u64) - 0.5) * 0.34;
    let t = v * 4.5;
    let i = t.floor();
    at(i) + (at(i + 1.0) - at(i)) * (t - i)
}

/// Whether `p` lies inside the closed line `pts`.
fn holds(pts: &[(f64, f64)], p: (f64, f64)) -> bool {
    let mut on = false;
    let Some(mut b) = pts.last().copied() else { return false };
    for &a in pts {
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
            on = !on;
        }
        b = a;
    }
    on
}

/// A picture for a card: colour and cover, its middle and a ball's radius in its pixels.
struct Face {
    img: Img<u8>,
    c: (f64, f64),
    r: f64,
}

impl Face {
    /// How far from its middle it goes, in ball's radii.
    fn reach(&self) -> f64 {
        (0.5 * self.img.w as f64 + 1.0) / self.r
    }

    /// What is at page point `(u, v)`.
    fn at(&self, u: f64, v: f64) -> Option<(V3, f64)> {
        let (x, y) = ((self.c.0 + u * self.r).floor(), (self.c.1 - v * self.r).floor());
        if x < 0.0 || y < 0.0 || x as usize >= self.img.w || y as usize >= self.img.h {
            return None;
        }
        let p = self.img.px(x as usize, y as usize);
        (p[3] > 0).then(|| ([p[0], p[1], p[2]].map(f64::from), f64::from(p[3]) / 255.0))
    }
}

/// An empty picture for a ball of radius `r` with its middle at `at` between the pixels: it, and where the middle is on it.
fn blank(at: (f64, f64), r: f64) -> (Img<u8>, (f64, f64)) {
    let half = (1.3 * r).ceil() + 3.0;
    let n = 2 * half as usize + 1;
    (
        Img::new(n, n, 4),
        (half + at.0.rem_euclid(1.0), half + at.1.rem_euclid(1.0)),
    )
}

/// The round of white paper with the instrument printed on it.
/// Seen from `behind` it is blank.
fn paper(pics: &Pictures, art: usize, yaw: f64, roll: f64, at: (f64, f64), r: f64, behind: bool) -> Option<Face> {
    let (mut img, c) = blank(at, r);
    let s = &mut Rgba(&mut img);
    px::disc(s, c, r + 1.3, INK, 1.0);
    px::disc(s, c, r, PAPER, 1.0);
    let n = s.size().0 as i32;
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = ((f64::from(x) + 0.5 - c.0) / r, (f64::from(y) + 0.5 - c.1) / r);
            let d = dmath::hypot(dx, dy);
            if d >= 1.0 {
                continue;
            }
            // flat, a little darker toward its foot, a printed line inside its rim, and the folds it was cut along
            let foot = ((0.35 * dx + 0.9 * dy - 0.25) * 4.0).floor().clamp(0.0, 3.0) / 3.0;
            s.mix(x, y, SHADED, 0.34 * foot);
            if (d - 0.88).abs() < (0.9 / r).max(0.035) {
                s.mix(x, y, SHADED, 0.8);
            }
            if [-0.36, 0.36].iter().any(|f| (dx - f).abs() < 0.55 / r) {
                s.mix(x, y, SHADED, 0.55);
            }
        }
    }
    if let Some(spr) = pics.kit.instrument(art, 0.92 * r, yaw, roll).filter(|_| !behind) {
        let (x0, y0) = (
            c.0.floor() as i32 - spr.w as i32 / 2,
            c.1.floor() as i32 - spr.h as i32 / 2,
        );
        for y in 0..spr.h {
            for x in 0..spr.w {
                let p = spr.px(x, y);
                if p[3] > 0 {
                    let own = [p[0], p[1], p[2]].map(f64::from);
                    s.mix(x0 + x as i32, y0 + y as i32, mix(own, PAPER, 0.14), 1.0);
                }
            }
        }
    }
    Some(Face { img, c, r })
}

/// A child's drawing of fighter `who`: a wobbly ring twice round, its glass scribbled in, and the instrument in thick lines.
fn crayon(pics: &Pictures, who: usize, yaw: f64, roll: f64, at: (f64, f64), r: f64, seed: u32) -> Option<Face> {
    let (mut img, c) = blank(at, r);
    // (a child leaves the small things out: its instrument is taken from a smaller picture)
    let small = (0.6 * r).max(8.0);
    let tilt = roll + 14.0 * (rnd(u64::from(seed), 5) - 0.5);
    let spr = pics.kit.instrument(pics.art(who), small, yaw, tilt)?;
    let sd = |k: u64| rnd(u64::from(seed) * 31 + 11, k) * dmath::TAU;
    // how far a line strays at `t` along it, in ball's radii
    let stray = |t: f64, k: u64| 0.6 * dmath::sin(3.7 * t + sd(k)) + 0.4 * dmath::sin(8.9 * t + sd(k + 1));
    let own = pics.color(who);
    let most = own[0].max(own[1]).max(own[2]).max(1.0);
    let wax = mix(own.map(|v| v * 235.0 / most), INK, 0.22);
    let inside = |u: f64, v: f64| {
        let half = (spr.w / 2) as f64 + 0.5;
        let (x, y) = ((half + u * small).floor(), (half - v * small).floor());
        let on = x >= 0.0 && y >= 0.0 && (x as usize) < spr.w && (y as usize) < spr.h;
        on.then(|| spr.px(x as usize, y as usize)).filter(|p| p[3] > 0)
    };
    let line = (0.06 * r).max(1.0) / r;
    let s = &mut Rgba(&mut img);
    let n = s.size().0 as i32;
    for y in 0..n {
        for x in 0..n {
            let (u, v) = ((f64::from(x) + 0.5 - c.0) / r, (c.1 - f64::from(y) - 0.5) / r);
            // (wax leaves gaps)
            let thin = rnd(u64::from(seed) + 3, (x * 389 + y) as u64) < 0.07;
            let (a, b) = (u + 0.055 * stray(v, 1), v + 0.055 * stray(u, 3));
            let d = dmath::hypot(a * 1.03, b * 0.97);
            if d < 0.95 {
                // the glass: scribbled to and fro over white
                s.mix(x, y, PAPER, 0.9);
                let hatch = (2.6 * (a + 0.8 * b) + 0.16 * stray(a - b, 7)).rem_euclid(0.74);
                if hatch < 0.36 && !thin {
                    s.mix(x, y, mix(wax, PAPER, 0.55), 1.0);
                }
            }
            let (a, b) = (
                0.84 * u + 0.055 * stray(1.7 * v, 9),
                0.84 * v + 0.055 * stray(1.7 * u, 11),
            );
            if let Some(p) = inside(a, b) {
                let own = [p[0], p[1], p[2]].map(f64::from);
                let top = own[0].max(own[1]).max(own[2]).max(60.0);
                s.mix(x, y, mix(own.map(|v| v * 240.0 / top), own, 0.35), 1.0);
                let rim = [(line, 0.0), (-line, 0.0), (0.0, line), (0.0, -line)];
                if rim.iter().any(|q| inside(a + q.0, b + q.1).is_none()) && !thin {
                    s.mix(x, y, mix(INK, [90.0, 50.0, 90.0], 0.5), 1.0);
                }
            }
            // round it twice, and never on the same line
            let (a, b) = (u + 0.045 * stray(1.3 * v, 13), v + 0.045 * stray(1.3 * u, 15));
            let rings = [(d, 0.95, 1.0), (dmath::hypot(a - 0.03, b + 0.02), 1.02, 0.7)];
            if rings.iter().any(|&(d, at, w)| (d - at).abs() < w * line) && !thin {
                s.mix(x, y, wax, 1.0);
            }
        }
    }
    Some(Face { img, c, r })
}

/// A page as the screen shows it: from a pixel to the page's point under it.
struct Page {
    m: [V3; 3],
    f: f64,
    c: (f64, f64),
    /// Whether it is seen from behind.
    behind: bool,
    /// Its middle from the camera, its normal, and what gives `u` and `v`.
    at: V3,
    n: V3,
    xs: V3,
    ys: V3,
    corner: (P3, P3, P3),
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

impl Page {
    /// The page whose middle is `at` and whose `u` and `v` go along `x` and `y`; none where it is seen from its side.
    fn new(view: &View, at: P3, x: P3, y: P3) -> Option<Page> {
        let cam = view.cam()?;
        let floor = view.floor();
        let zero = floor.to_world(0.0, 0.0, 0.0);
        let way = |p: P3| {
            let w = floor.to_world(p.0, p.1, p.2);
            [w[0] - zero[0], w[1] - zero[1], w[2] - zero[2]]
        };
        let (wx, wy) = (way(x), way(y));
        let n = cross(wx, wy);
        let to = floor.to_world(at.0, at.1, at.2);
        let from: V3 = std::array::from_fn(|i| to[i] - cam.pos[i]);
        let len = |v: V3| dot(v, v).sqrt();
        // (as thin as a hair from the side)
        if len(n) <= 0.0 || (dot(n, from) / (len(n) * len(from))).abs() < 0.02 {
            return None;
        }
        let (a, b) = (cross(wy, n), cross(n, wx));
        let (ka, kb) = (dot(wx, a), dot(wy, b));
        if ka == 0.0 || kb == 0.0 {
            return None;
        }
        Some(Page {
            m: cam.m,
            f: cam.f,
            c: (cam.cx, cam.cy),
            behind: dot(n, from) > 0.0,
            at: from,
            n,
            xs: a.map(|v| v / ka),
            ys: b.map(|v| v / kb),
            corner: (at, x, y),
        })
    }

    /// The page's point under screen point `(sx, sy)`.
    fn under(&self, sx: f64, sy: f64) -> Option<(f64, f64)> {
        let r = [(sx - self.c.0) / self.f, -(sy - self.c.1) / self.f, 1.0];
        let d: V3 = std::array::from_fn(|i| self.m[0][i] * r[0] + self.m[1][i] * r[1] + self.m[2][i] * r[2]);
        let t = dot(self.at, self.n) / dot(d, self.n);
        if !(t.is_finite() && t > 0.0) {
            return None;
        }
        let p: V3 = std::array::from_fn(|i| t * d[i] - self.at[i]);
        Some((dot(p, self.xs), dot(p, self.ys)))
    }

    /// The pixels its square from `-far` to `far` covers and `more` round it, on a picture of this size.
    fn bounds(&self, view: &View, far: f64, more: f64, size: (usize, usize)) -> Option<(i32, i32, i32, i32)> {
        let (at, x, y) = self.corner;
        let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for (u, v) in [(-far, -far), (far, -far), (far, far), (-far, far)] {
            let p = (
                at.0 + x.0 * u + y.0 * v,
                at.1 + x.1 * u + y.1 * v,
                at.2 + x.2 * u + y.2 * v,
            );
            let s = view.to_screen(p.0, p.1, p.2);
            if !(s.0.is_finite() && s.1.is_finite()) {
                return None;
            }
            (x0, y0) = (x0.min(s.0), y0.min(s.1));
            (x1, y1) = (x1.max(s.0), y1.max(s.1));
        }
        let to = |v: f64, n: usize| v.clamp(-8.0, n as f64 + 8.0) as i32;
        let (x0, y0) = (to((x0 - more).floor(), size.0), to((y0 - more).floor(), size.1));
        let (x1, y1) = (to((x1 + more).ceil(), size.0), to((y1 + more).ceil(), size.1));
        (x1 > x0 && y1 > y0).then_some((x0, y0, x1, y1))
    }
}

// ---- its shape in points

/// One of the points an instrument is made of: see [`Fx::dots`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dot {
    /// Where it is from the instrument's middle, in ball's radii: to the right, and up.
    pub at: (f64, f64),
    /// Its colour there, at full strength.
    pub col: V3,
    /// Whether it lies on the instrument's edge.
    pub edge: bool,
}

/// Instrument `who` as points `step` ball's radii apart, row by row from the top.
fn dots(pics: &Pictures, who: usize, step: f64) -> Vec<Dot> {
    const R: f64 = 44.0;
    let art = pics.art(who);
    let Some(spr) = pics.kit.instrument(art, R, pics.kit.yaw_at(art, (0.0, 0.0, 0.0)), 0.0) else {
        return Vec::new();
    };
    let cell = (step * R).max(2.0);
    let n = (spr.w as f64 / cell).ceil() as i32 + 1;
    let half = 0.5 * spr.w as f64;
    let covered = |i: i32, j: i32| -> Option<V3> {
        let from = |i: i32| half + (f64::from(i) - 0.5 * f64::from(n)) * cell;
        let (mut sum, mut on, mut all) = ([0.0; 3], 0.0, 0.0);
        for y in from(j).floor() as i32..from(j + 1).floor() as i32 {
            for x in from(i).floor() as i32..from(i + 1).floor() as i32 {
                all += 1.0;
                if x < 0 || y < 0 || x as usize >= spr.w || y as usize >= spr.h {
                    continue;
                }
                let p = spr.px(x as usize, y as usize);
                if p[3] > 0 {
                    on += 1.0;
                    (0..3).for_each(|c| sum[c] += f64::from(p[c]));
                }
            }
        }
        (on > 0.38 * all && on > 0.0).then(|| {
            let mean = sum.map(|v| v / on);
            let top = mean[0].max(mean[1]).max(mean[2]).max(40.0);
            mean.map(|v| v * 245.0 / top)
        })
    };
    let mut out = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let Some(col) = covered(i, j) else { continue };
            let around = [(1, 0), (-1, 0), (0, 1), (0, -1)];
            let mid = |i: i32| (f64::from(i) + 0.5 - 0.5 * f64::from(n)) * cell / R;
            out.push(Dot {
                at: (mid(i), -mid(j)),
                col,
                edge: around.iter().any(|d| covered(i + d.0, j + d.1).is_none()),
            });
        }
    }
    out
}

/// A fighter's instrument as a firework: it bursts open from its middle, hangs glittering in its own colour, and rains down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sparks {
    /// Whose.
    pub who: usize,
    /// Where it hangs.
    pub place: Place,
    /// How big: a ball's instrument is 1; 4 is three squares wide.
    pub size: f64,
    /// How far through its life it is, 0 to 1: open at 0.2, falling from 0.45.
    pub u: f64,
    /// The seed of its glitter.
    pub seed: u32,
}

impl Sparks {
    /// Draws it.
    pub(in super::super) fn draw(&self, img: &mut dyn Surface, view: &View, pics: &Pictures) {
        if !(0.0..1.0).contains(&self.u) {
            return;
        }
        let (open, fall) = (eo(seg(self.u, 0.0, 0.2)), (self.u - 0.45).max(0.0));
        let left = 1.0 - seg(self.u, 0.62, 1.0);
        let r = Geo::BALL_R * self.size;
        let step = (8.0 / r).clamp(0.05, 0.12);
        let flick = (self.u * 26.0) as u64;
        for (i, d) in dots(pics, self.who, step).into_iter().enumerate() {
            let own = |k: u64| rnd(u64::from(self.seed) * 97 + i as u64, k);
            // its edge glitters longest, and what is inside is thinner
            if own(1) > left * if d.edge { 1.6 } else { 0.9 } || (!d.edge && own(2) < 0.35) {
                continue;
            }
            let wild = 0.12 * (1.0 - open) + 0.25 * fall;
            let u = d.at.0 * open + wild * (own(3) - 0.5);
            let v = d.at.1 * open + wild * (own(4) - 0.5) - 2.2 * fall * fall * (0.6 + 0.8 * own(5));
            let p = self.place.point((u * r, v * r));
            let s = view.to_screen(p.0, p.1, p.2);
            let k = view.px_per_unit(p.0, p.1, p.2);
            let big = (k * r * step * if d.edge { 0.62 } else { 0.42 }).max(1.0);
            let lit = rnd(u64::from(self.seed) + i as u64 * 13, flick) > 0.3;
            let col = if lit {
                mix(d.col, WHITE, 0.2)
            } else {
                mix(d.col, INK, 0.25)
            };
            px::disc(img, s, big + 1.0, INK, 0.75);
            px::disc(img, s, big, col, 1.0);
            if lit {
                px::disc(img, s, 0.55 * big, WHITE, 1.0);
                if d.edge && own(6) > 0.72 {
                    // a few of them flash
                    let long = 2.6 * big;
                    px::line(img, (s.0 - long, s.1), (s.0 + long, s.1), 1.0, WHITE, 0.9);
                    px::line(img, (s.0, s.1 - long), (s.0, s.1 + long), 1.0, WHITE, 0.9);
                }
            }
        }
    }
}

impl Fx<'_> {
    /// A flat picture of a fighter: see [`Card`]. It is sorted at its place's middle.
    pub fn card(&mut self, card: Card) {
        self.air(card.place.at, What::Card(Box::new(card)));
    }

    /// A fighter's instrument as a firework: see [`Sparks`].
    pub fn sparks_of(&mut self, sparks: Sparks) {
        self.air(sparks.place.at, What::Sparks(sparks));
    }

    /// The instrument of fighter `who` as points `step` ball's radii apart (0.12 gives about a hundred): to build it of
    /// anything, bulbs, coins, sparks. `Place::point((r * dot.at.0, r * dot.at.1))` is where each belongs in one with a
    /// ball's radius of `r`.
    pub fn dots(&self, who: usize, step: f64) -> Vec<Dot> {
        self.pics.map_or(Vec::new(), |pics| dots(&pics, who, step))
    }

    /// `card` as a film on the floor: the `squares` go dark, `k` of the way, and show it as lit lamps do; what stands on them
    /// stands on it. Give it a [`Place::level`] in their middle.
    pub fn film(&mut self, squares: &[Sq], card: &Card, k: f64) {
        let Some(pics) = self.pics.filter(|_| k > 0.0) else {
            return;
        };
        let r = Geo::BALL_R * card.size;
        let (at, x, y) = (card.place.at, card.place.x, card.place.y);
        let yaw = card.yaw.unwrap_or_else(|| pics.kit.yaw_at(pics.art(card.who), at));
        let Some(face) = card.face(&pics, yaw, (0.0, 0.0), r.min(MOST), false) else {
            return;
        };
        let geo = *self.geo();
        let shown = |px: f64, py: f64| {
            let (dx, dy) = (px - at.0, py - at.1);
            let (u, v) = ((dx * x.0 + dy * x.1) / r, (dx * y.0 + dy * y.1) / r);
            let (u, v) = (u / card.squash.0.max(0.01), v / card.squash.1.max(0.01));
            card.left(u, v).then(|| face.at(u, v)).flatten()
        };
        // the lamps, fourteen to a square, on a dark mat
        const LAMP: f64 = 7.0;
        for q in squares {
            let (x0, y0, w, h) = geo.sq_rect(f64::from(q.c), f64::from(q.r), 1.5);
            self.floor().rect(x0, y0, w, h, [10.0, 9.0, 20.0], 0.96 * k);
            let cells = (w / LAMP) as u32;
            let mut lamps: Vec<((f64, f64), V3)> = Vec::new();
            for j in 0..cells {
                for i in 0..cells {
                    let p = (x0 + LAMP * f64::from(i), y0 + LAMP * f64::from(j));
                    let mid = (p.0 + 0.5 * LAMP, p.1 + 0.5 * LAMP);
                    // (a night blue behind it, with the lines of a screen)
                    let back = if j % 2 == 0 {
                        [30.0, 44.0, 96.0]
                    } else {
                        [18.0, 24.0, 62.0]
                    };
                    let col = shown(mid.0, mid.1).map_or(back, |(c, a)| mix(back, c, a));
                    lamps.push((p, col.map(|v| v * card.a)));
                }
            }
            let mut pen = self.light();
            for (p, col) in lamps {
                pen.rect(p.0, p.1, LAMP - 2.0, LAMP - 2.0, col, 0.95 * k);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every point of the page.
    fn all() -> impl Iterator<Item = (f64, f64)> {
        (-20..=20).flat_map(|i| (-20..=20).map(move |j| (f64::from(i) / 20.0 + 0.003, f64::from(j) / 20.0 + 0.003)))
    }

    /// The two halves of a torn card make the whole one, and share nothing.
    #[test]
    fn torn_halves_fit() {
        let card = Card::paper(0, Place::facing((0.0, 0.0, 0.0), 0.0));
        for seed in 0..8 {
            let (a, b) = (card.clone().torn(true, seed), card.clone().torn(false, seed));
            for (u, v) in all() {
                assert!(a.left(u, v) != b.left(u, v), "{seed}: ({u}, {v})");
            }
            assert!(a.left(-0.5, 0.0) && b.left(0.5, 0.0));
        }
    }

    /// Quarter by quarter a card goes until nothing is left of it, nor of its shadow.
    #[test]
    fn a_card_goes_by_quarters() {
        let mut card = Card::new(0, Place::facing((0.0, 0.0, 0.0), 0.0));
        let many = |card: &Card| all().filter(|p| card.left(p.0, p.1)).count();
        let whole = many(&card);
        for n in 0..4 {
            card = card.without(n);
            assert!(many(&card) < whole * (4 - n) / 4, "{n}");
            assert_eq!(card.outlines().len(), 3 - n);
        }
        assert_eq!(many(&card), 0);
        assert!(card.clone().without(9) == card);
    }

    /// What lies inside a line is what is left.
    #[test]
    fn only_what_is_inside_the_line_is_left() {
        let card = Card::new(0, Place::facing((0.0, 0.0, 0.0), 0.0)).only(&[(-0.5, -0.5), (0.5, -0.5), (0.0, 0.5)]);
        assert!(card.left(0.0, 0.0) && !card.left(-0.4, 0.3) && !card.left(0.0, 0.6));
    }
}
