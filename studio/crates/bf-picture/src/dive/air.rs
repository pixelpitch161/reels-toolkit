//! What a strike draws in the air ([`Air`]), in the bold look of Boxing's attacks: every shape stands at real floor
//! points with a height, is put on the screen by the frame's camera and drawn there pixel by pixel with hard edges, a
//! one-pixel dark outline, a body lit from above (a pale upper edge, a darker foot) and, where it is hot, a white
//! core. The frame draws each at its own point among the balls ([`super::scene`]), so a nearer ball hides it.
//!
//! Strikes do not make these by hand: [`super::fx::Fx`] has a method for each.

use std::sync::Arc;

use bf_core::dmath;

use super::fighters::RING;
use super::fx::{WHITE, along};
use super::geo::Geo;
use super::pen::{INK, mix};
use super::runs;
use super::sheet::Sheet;
use super::tricks::inside::Glazed;
use super::tricks::{Bar, Card, Filling, Pictures, Sparks};
use crate::bold::pale;
use crate::bold::px::{self, Surface, rnd};
use crate::boxlook::{Ball, Frame, View};
use crate::camera::V3;
use crate::img::Img;
use crate::ring::bayer;

/// A floor point with a height over the boards, floor units.
pub type P3 = (f64, f64, f64);

/// One shape in the air.
#[derive(Clone, Debug, PartialEq)]
pub struct Air {
    /// The point it is sorted at: a ball nearer the camera than this covers it.
    pub at: P3,
    /// What it is.
    pub what: What,
}

/// The kinds of shape.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    /// A solid thing of one or more parts in one dark outline.
    Body(Vec<Part>),
    /// A stretch of a band along a line.
    Band(Band, usize, usize),
    /// An impact star on the screen: its radius (floor units), its colour, how far through its short life it is, its
    /// seed.
    Star(f64, V3, f64, u64),
    /// Smoke or dust: its radius, colour, how far through its life it is, its seed.
    Puff(f64, V3, f64, u64),
    /// A stretch of a solid tube along a line (a cable, a snake): a band no ring shows through, with a shadow.
    Pipe(Band, usize, usize),
    /// A stretch of a bent sheet of stuff ([`super::skin`]), from one of its cuts to another.
    Skin(super::skin::Skin, usize, usize),
    /// A dome of glass over a round of the boards.
    Dome(Dome),
    /// Flat panes one can see through, in one dark outline: ice, a mirror, a standing wave.
    Panes(Panes),
    /// A see-through picture of fighter `.0`'s own ball, `.1` in radius (floor units), its glass in the light of `.2`,
    /// `.3` strong. The frame draws it ([`super::scene`]): the ball's art is not known here.
    Ghost(usize, f64, V3, f64),
    /// A [`What::Body`] the rings behind it show through: a thing so wide that it passes everyone on the stage.
    Passing(Vec<Part>),
    /// A flat picture of a fighter. The frame draws it, as all from here on.
    Card(Box<Card>),
    /// A fighter's instrument as a firework.
    Sparks(Sparks),
    /// Something in a fighter's glass.
    Inside(Filling),
    /// A health bar.
    Bar(Bar),
}

/// A dome of glass ([`What::Dome`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dome {
    /// The floor point under its middle.
    pub foot: (f64, f64),
    /// Its radius, floor units.
    pub r: f64,
    /// Its colour.
    pub col: V3,
    /// How strong it is, 0 to 1.
    pub a: f64,
    /// Where a streak of light crosses it, from its left edge (-1) to its right one (1); past them none does.
    pub sheen: f64,
    /// How far cracks run over it from where it was struck, 0 to 1, and the way over the floor that blow came from.
    pub crack: (f64, f64),
}

/// Panes one can see through ([`What::Panes`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Panes {
    /// The dark outline round all of them, a closed line (none: empty).
    pub edge: Vec<P3>,
    /// Each pane's corners, its colour and how much it covers, 0 to 1.
    pub panes: Vec<(Vec<P3>, V3, f64)>,
    /// How bright the panes' own edges are, 0 to 1.
    pub glint: f64,
}

/// How a part takes the light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    /// A pale upper edge, the body, a darker foot.
    Plain,
    /// Metal: a white streak along its lit side too.
    Metal,
    /// Hot: its own colour with a white middle, no shade.
    Hot,
    /// Its own colour all over and no shadow: the layers of a flame.
    Flat,
}

/// A part's shape.
#[derive(Clone, Debug, PartialEq)]
pub enum Form {
    /// A flat polygon.
    Poly(Vec<P3>),
    /// A round rod along points, its radius at the first and at the last, floor units.
    Rod(Vec<P3>, f64, f64),
    /// A ball of a radius.
    Dot(P3, f64),
}

/// One part of a [`What::Body`].
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// Its shape.
    pub form: Form,
    /// Its colour.
    pub col: V3,
    /// How it takes the light.
    pub finish: Finish,
}

impl Part {
    /// The same moved by `by`.
    pub(super) fn moved(&self, by: P3) -> Part {
        let to = |p: &P3| (p.0 + by.0, p.1 + by.1, p.2 + by.2);
        Part {
            form: match &self.form {
                Form::Poly(pts) => Form::Poly(pts.iter().map(to).collect()),
                Form::Rod(pts, r0, r1) => Form::Rod(pts.iter().map(to).collect(), *r0, *r1),
                Form::Dot(p, r) => Form::Dot(to(p), *r),
            },
            ..self.clone()
        }
    }
}

/// A band of light or stuff along a line of points, each with the band's half width there.
#[derive(Clone, Debug, PartialEq)]
pub struct Band {
    /// The points and half widths, floor units. A line whose last point is its first is a loop.
    pub pts: Arc<[(P3, f64)]>,
    /// The body's colour.
    pub col: V3,
    /// How much of its width is white hot, 0 to 1.
    pub core: f64,
    /// Whether it has the dark outline (a band without one is light: it is added to the picture).
    pub ink: bool,
    /// How strong it is, 0 to 1.
    pub a: f64,
}

/// The near half of a fighter's ring on the screen: the light, the bands and the dust of a strike before it let it
/// through, so whoever is struck stays whose it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingAt {
    /// Its middle, a ball's radius across and down there (pixels), and the boards' depth at its middle and a ball's
    /// radius nearer.
    c: (f64, f64),
    r: (f64, f64),
    z: (f64, f64),
}

impl RingAt {
    /// The ring round floor point `at` through `view`.
    pub fn new(view: &View, at: (f64, f64)) -> RingAt {
        let near = (at.0, at.1 + Geo::BALL_R);
        let c = view.to_screen(at.0, at.1, 0.0);
        RingAt {
            c,
            r: (
                Geo::BALL_R * view.px_per_unit(at.0, at.1, 0.0),
                view.to_screen(near.0, near.1, 0.0).1 - c.1,
            ),
            z: (view.depth(at.0, at.1, 0.0), view.depth(near.0, near.1, 0.0)),
        }
    }

    /// The pixels of a picture `depth` deep that show its band.
    pub(super) fn pixels(self, depth: &Img<f32>) -> impl Iterator<Item = (usize, usize)> + '_ {
        let to = |v: f64, n: usize| v.clamp(0.0, n as f64) as usize;
        let reach = RING.1 + 0.1;
        let (x0, x1) = (self.c.0 - reach * self.r.0, self.c.0 + reach * self.r.0 + 1.0);
        let (y0, y1) = (self.c.1 - 0.3 * self.r.1, self.c.1 + reach * self.r.1 + 1.0);
        (to(y0, depth.h)..to(y1, depth.h))
            .flat_map(move |y| (to(x0, depth.w)..to(x1, depth.w)).map(move |x| (x, y)))
            .filter(move |&(x, y)| self.shows(x as i32, y as i32, depth.px(x, y)[0]))
    }

    /// Whether pixel `(x, y)`, where the picture is `z` deep, shows its band: nothing stands before it there.
    fn shows(&self, x: i32, y: i32, z: f32) -> bool {
        let (u, v) = (
            (f64::from(x) + 0.5 - self.c.0) / self.r.0,
            (f64::from(y) + 0.5 - self.c.1) / self.r.1,
        );
        let out = u * u + v * v;
        // (its dark outline too)
        let (r0, r1) = (RING.0 - 0.04, RING.1 + 0.04);
        let floor = self.z.0 + (self.z.1 - self.z.0) * v;
        v > -0.2 && (r0 * r0..=r1 * r1).contains(&out) && f64::from(z) > floor - 0.25 * (self.z.0 - self.z.1)
    }
}

impl Air {
    /// Draws it on the frame through `view`. What is not solid lets the `rings` behind it through.
    pub fn draw(&self, fr: &mut Frame, view: &View, rings: &[RingAt]) {
        let k = view.px_per_unit(self.at.0, self.at.1, self.at.2);
        if !k.is_finite() || k <= 0.0 {
            return;
        }
        let mut img = Lay {
            pil: &mut fr.pil,
            dep: &mut fr.dep,
            z: view.depth(self.at.0, self.at.1, self.at.2) as f32,
            rings: match self.what {
                What::Body(_) | What::Pipe(..) => &[],
                _ => rings,
            },
        };
        match &self.what {
            What::Body(parts) | What::Passing(parts) => body(&mut img, view, parts),
            What::Band(b, i0, i1) | What::Pipe(b, i0, i1) => band(&mut img, view, b, *i0, *i1),
            What::Skin(skin, i0, i1) => super::skin::draw(&mut img, view, skin, *i0, *i1),
            What::Star(r, col, u, seed) => star(
                &mut img,
                view.to_screen(self.at.0, self.at.1, self.at.2),
                r * k,
                *col,
                *u,
                *seed,
            ),
            What::Puff(r, col, u, seed) => puff(
                &mut img,
                view.to_screen(self.at.0, self.at.1, self.at.2),
                r * k,
                *col,
                *u,
                *seed,
            ),
            What::Dome(d) => dome(&mut img, view, d),
            What::Panes(p) => panes(&mut img, view, p),
            What::Bar(bar) => bar.draw(&mut img, view),
            What::Ghost(..) | What::Card(_) | What::Sparks(_) | What::Inside(_) => {}
        }
    }

    /// Draws what shows a fighter's picture, which `pics` has. `balls` are the balls of the frame.
    pub(super) fn draw_shown(&self, fr: &mut Frame, view: &View, rings: &[RingAt], pics: &Pictures, balls: &[Ball]) {
        let z = |at: P3| view.depth(at.0, at.1, at.2) as f32;
        if let What::Inside(what) = &self.what {
            // the glass it is in is the one nearest to it
            let at = what.at();
            let off = |b: &Ball| (b.at.0 - at.0, b.at.1 - at.1, b.at.2 - at.2);
            let far = |b: &Ball| {
                let d = off(b);
                d.0 * d.0 + d.1 * d.1 + d.2 * d.2
            };
            let Some(ball) = balls.iter().min_by(|a, b| far(a).total_cmp(&far(b))) else {
                return;
            };
            let mut img = Glazed {
                pil: &mut fr.pil,
                dep: &fr.dep,
                z: z(ball.at),
            };
            match what.moved(off(ball)) {
                Filling::Parts(_, parts) => body(&mut img, view, &parts),
                Filling::Card(card) => card.draw(&mut img, view, pics),
            }
            return;
        }
        let mut img = Lay {
            pil: &mut fr.pil,
            dep: &mut fr.dep,
            z: z(self.at),
            rings: match self.what {
                What::Card(_) => &[],
                _ => rings,
            },
        };
        match &self.what {
            What::Card(card) => card.draw(&mut img, view, pics),
            What::Sparks(sparks) => sparks.draw(&mut img, view, pics),
            _ => {}
        }
    }

    /// Lays the cut-out picture `ball` (colour and cover) with its top left at `(x0, y0)` on the frame, `a` strong: the
    /// ball of a [`What::Ghost`], its glass turned to light in `col`.
    pub(super) fn draw_ghost(
        &self,
        fr: &mut Frame,
        view: &View,
        rings: &[RingAt],
        (x0, y0, ball): (i32, i32, &Img<u8>),
        (col, a): (V3, f64),
    ) {
        let mut img = Lay {
            pil: &mut fr.pil,
            dep: &mut fr.dep,
            z: view.depth(self.at.0, self.at.1, self.at.2) as f32,
            rings,
        };
        let half = ball.w as f64 / 2.0;
        for y in 0..ball.h {
            for x in 0..ball.w {
                let p = ball.px(x, y);
                if p[3] == 0 {
                    continue;
                }
                let cover = f64::from(p[3]) / 255.0;
                // (what is dark in it is lifted: a black instrument would sink into the night behind it)
                let own: V3 = std::array::from_fn(|c| 62.0 + f64::from(p[c]) * (193.0 / 255.0));
                // it thins toward its foot, and its rim burns
                let (dx, dy) = ((x as f64 + 0.5 - half) / half, (y as f64 + 0.5 - half) / half);
                let rim = ((dx * dx + dy * dy).sqrt() - 0.72).max(0.0) * 3.0;
                let k = a * cover * (1.0 - 0.45 * (0.5 + 0.5 * dy));
                let (px, py) = (x0 + x as i32, y0 + y as i32);
                img.mix(px, py, mix(own, col, 0.22), k);
                img.add(px, py, col, a * cover * (0.04 + 0.5 * rim.min(1.0)));
            }
        }
    }
}

/// The picture as a shape is laid on it: a pixel it covers more than half takes its place in the depth too, so nothing
/// drawn later on a ball behind it (its hot rim) shows through it. Light added covers nothing.
struct Lay<'a> {
    pil: &'a mut Img<u8>,
    dep: &'a mut Img<f32>,
    z: f32,
    /// The rings it lets through.
    rings: &'a [RingAt],
}

/// How much of a shape that lets a ring through covers its band.
const OVER_RING: f64 = 0.1;

impl Lay<'_> {
    /// How strong a colour `a` strong goes on at pixel `(x, y)`.
    fn there(&self, x: i32, y: i32, a: f64) -> f64 {
        if self.rings.is_empty() || x < 0 || y < 0 || x as usize >= self.dep.w || y as usize >= self.dep.h {
            return a;
        }
        let z = self.dep.px(x as usize, y as usize)[0];
        if self.rings.iter().any(|r| r.shows(x, y, z)) {
            a * OVER_RING
        } else {
            a
        }
    }
}

impl Surface for Lay<'_> {
    fn size(&self) -> (usize, usize) {
        (self.pil.w, self.pil.h)
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        let a = self.there(x, y, a);
        self.pil.mix(x, y, col, a);
        if a > 0.5 && x >= 0 && y >= 0 && (x as usize) < self.dep.w && (y as usize) < self.dep.h {
            // (never deeper than the boards there: what lies under them the frame darkens)
            let z = &mut self.dep.px_mut(x as usize, y as usize)[0];
            *z = z.min(self.z);
        }
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        let a = self.there(x, y, a);
        self.pil.add(x, y, col, a);
    }
    fn dim(&mut self, x: i32, y: i32, k: f64) {
        self.pil.dim(x, y, k);
    }
    fn grey(&mut self, x: i32, y: i32, k: f64) {
        self.pil.grey(x, y, k);
    }
}

/// The parts' numbers over a corner of the picture: 0 where there is none.
struct Ids {
    x0: i32,
    y0: i32,
    w: usize,
    h: usize,
    id: Vec<u8>,
    now: u8,
}

impl Ids {
    fn at(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h {
            return 0;
        }
        self.id[y as usize * self.w + x as usize]
    }
}

impl Surface for Ids {
    fn size(&self) -> (usize, usize) {
        (self.w, self.h)
    }
    fn mix(&mut self, x: i32, y: i32, _: V3, _: f64) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.id[y as usize * self.w + x as usize] = self.now;
        }
    }
    fn add(&mut self, _: i32, _: i32, _: V3, _: f64) {}
    fn dim(&mut self, _: i32, _: i32, _: f64) {}
    fn grey(&mut self, _: i32, _: i32, _: f64) {}
}

/// The least a rod's or dot's radius is on the screen, pixels.
const LEAST_R: f64 = 1.0;

/// A solid thing: its parts drawn one over the other into a map of numbers, then each pixel toned by how far it is
/// from its part's upper and lower edge, inside one dark outline.
fn body(img: &mut impl Surface, view: &View, parts: &[Part]) {
    /// A part on the screen: its points, its radii, how thick it is across (pixels).
    struct Flat {
        pts: Vec<(f64, f64)>,
        r: (f64, f64),
        thick: f64,
    }
    let at = |p: &P3| view.to_screen(p.0, p.1, p.2);
    let size = |p: &P3, r: f64| (r * view.px_per_unit(p.0, p.1, p.2)).max(LEAST_R);
    let flats: Vec<Flat> = parts
        .iter()
        .map(|p| match &p.form {
            Form::Poly(pts) => {
                let pts: Vec<(f64, f64)> = pts.iter().map(at).collect();
                let (area, round) = pts
                    .iter()
                    .zip(pts.iter().cycle().skip(1))
                    .fold((0.0, 0.0), |s, (a, b)| {
                        (s.0 + a.0 * b.1 - b.0 * a.1, s.1 + dmath::hypot(a.0 - b.0, a.1 - b.1))
                    });
                // the width of a long strip of this area
                let thick = (area.abs() / round.max(1e-6)).max(1.0) * 1.3;
                Flat {
                    pts,
                    r: (0.0, 0.0),
                    thick,
                }
            }
            Form::Rod(pts, r0, r1) => {
                let r = match (pts.first(), pts.last()) {
                    (Some(a), Some(b)) => (size(a, *r0), size(b, *r1)),
                    _ => (LEAST_R, LEAST_R),
                };
                Flat {
                    pts: pts.iter().map(at).collect(),
                    r,
                    thick: r.0 + r.1,
                }
            }
            Form::Dot(p, r) => {
                let r = size(p, *r);
                Flat {
                    pts: vec![at(p)],
                    r: (r, r),
                    thick: 2.0 * r,
                }
            }
        })
        .collect();
    let mut bounds = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for f in &flats {
        let r = f.r.0.max(f.r.1) + 3.0;
        for p in &f.pts {
            bounds = (
                bounds.0.min(p.0 - r),
                bounds.1.min(p.1 - r),
                bounds.2.max(p.0 + r),
                bounds.3.max(p.1 + r),
            );
        }
    }
    if ![bounds.0, bounds.1, bounds.2, bounds.3].iter().all(|v| v.is_finite()) {
        return;
    }
    // (a little past the picture on every side, so an edge of the picture is no edge of the thing)
    let (x0, y0) = (bounds.0.floor().max(-8.0), bounds.1.floor().max(-8.0));
    let (x1, y1) = (
        bounds.2.ceil().min(img.size().0 as f64 + 8.0),
        bounds.3.ceil().min(img.size().1 as f64 + 8.0),
    );
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut ids = Ids {
        x0: x0 as i32,
        y0: y0 as i32,
        w,
        h,
        id: vec![0; w * h],
        now: 0,
    };
    for (i, (part, f)) in parts.iter().zip(&flats).enumerate().take(250) {
        ids.now = i as u8 + 1;
        let pts: Vec<(f64, f64)> = f.pts.iter().map(|p| (p.0 - x0, p.1 - y0)).collect();
        match part.form {
            Form::Poly(_) => runs::poly(&mut ids, &pts, [0.0; 3], 1.0),
            Form::Dot(..) => runs::disc(&mut ids, pts[0], f.r.0, [0.0; 3], 1.0),
            Form::Rod(..) => rod(&mut ids, &pts, f.r, 1.0),
        }
    }
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let id = ids.at(x, y);
            let (ix, iy) = (ids.x0 + x, ids.y0 + y);
            if id == 0 {
                let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|d| ids.at(x + d.0, y + d.1) != 0);
                if edge {
                    img.mix(ix, iy, INK, 1.0);
                }
                continue;
            }
            let (part, f) = (&parts[id as usize - 1], &flats[id as usize - 1]);
            let same = |dx: i32, dy: i32| ids.at(x + dx, y + dy) == id;
            // how far down from its upper edge and up from its lower one, as far as it matters
            let reach = (f.thick * 0.5).ceil().clamp(1.0, 12.0) as i32;
            let far = |sign: i32| (1..=reach).find(|d| !same(0, d * sign)).unwrap_or(reach + 1);
            let (top, foot) = (far(-1), far(1));
            let lit = (f.thick * 0.16).round().max(1.0) as i32;
            let dark = (f.thick * 0.26).round().max(1.0) as i32;
            let col = part.col;
            let shade = [col[0] * 0.50, col[1] * 0.45, col[2] * 0.56];
            let tone = match part.finish {
                Finish::Hot if top > lit && foot > lit && f.thick >= 3.0 => WHITE,
                Finish::Hot => mix(col, WHITE, 0.25),
                Finish::Flat => col,
                _ if top <= lit => pale(col),
                Finish::Metal if f.thick >= 6.0 && top == lit + 2 => mix(col, WHITE, 0.7),
                _ if foot <= dark && f.thick >= 3.0 => shade,
                _ if !same(-1, 0) && f.thick >= 4.0 => mix(col, WHITE, 0.3),
                _ if !same(1, 0) && f.thick >= 3.0 => mix(col, shade, 0.6),
                _ => col,
            };
            img.mix(ix, iy, tone, 1.0);
        }
    }
}

/// A rod through `pts`, its radius `r.0` at the first and `r.1` at the last.
fn rod(s: &mut impl Surface, pts: &[(f64, f64)], r: (f64, f64), a: f64) {
    let n = (pts.len().max(2) - 1) as f64;
    for (j, q) in pts.windows(2).enumerate() {
        let steps = if r.0 == r.1 { 1 } else { 6 };
        for i in 0..steps {
            let (u0, u1) = (f64::from(i) / f64::from(steps), f64::from(i + 1) / f64::from(steps));
            let mid = r.0 + (r.1 - r.0) * (j as f64 + (u0 + u1) / 2.0) / n;
            runs::line(s, along(q[0], q[1], u0), along(q[0], q[1], u1), 2.0 * mid, INK, a);
        }
    }
}

/// How dark the shadow of a thing right on the boards is, and how high over them a thing casts none (floor units).
const SHADOW: (f64, f64) = (0.6, 320.0);

/// How dark each texel of the boards is under what flies over it.
struct Shade {
    dark: Img<u8>,
    /// The shadows lie between these texels.
    from: (i32, i32),
    to: (i32, i32),
}

impl Surface for Shade {
    fn size(&self) -> (usize, usize) {
        (self.dark.w, self.dark.h)
    }
    fn mix(&mut self, x: i32, y: i32, _: V3, a: f64) {
        // (where two meet the darker one counts: the parts of a thing cast one shadow)
        let v = &mut self.dark.px_mut(x as usize, y as usize)[0];
        *v = (*v).max((a * 255.0) as u8);
        self.from = (self.from.0.min(x), self.from.1.min(y));
        self.to = (self.to.0.max(x), self.to.1.max(y));
    }
    fn mix_run(&mut self, y: i32, from: i32, past: i32, _: V3, a: f64) {
        if from < past {
            let a = (a * 255.0) as u8;
            let row = &mut self.dark.row_mut(y as usize)[from as usize..past as usize];
            row.iter_mut().for_each(|v| *v = (*v).max(a));
            self.from = (self.from.0.min(from), self.from.1.min(y));
            self.to = (self.to.0.max(past - 1), self.to.1.max(y));
        }
    }
    fn add(&mut self, _: i32, _: i32, _: V3, _: f64) {}
    fn dim(&mut self, _: i32, _: i32, _: f64) {}
    fn grey(&mut self, _: i32, _: i32, _: f64) {}
}

/// Casts the shadows of the solid things of `air` straight down on the boards of `sheet`, so it is seen where over them
/// a thing is: the lower, the darker and the sharper. What is hot casts none.
pub(super) fn shadows(air: &[Air], sheet: &mut Sheet) {
    let solid = |a: &Air| {
        matches!(
            a.what,
            What::Body(_) | What::Passing(_) | What::Pipe(..) | What::Card(_)
        )
    };
    if !air.iter().any(solid) {
        return;
    }
    let (w, h) = sheet.size();
    let mut shade = Shade {
        dark: Img::new(w, h, 1),
        from: (w as i32, h as i32),
        to: (-1, -1),
    };
    for a in air {
        if let What::Body(parts) | What::Passing(parts) = &a.what {
            parts
                .iter()
                .filter(|p| !matches!(p.finish, Finish::Hot | Finish::Flat))
                .for_each(|p| cast(&mut shade, &p.form));
        }
        if let What::Card(card) = &a.what {
            card.outlines()
                .into_iter()
                .for_each(|line| cast(&mut shade, &Form::Poly(line)));
        }
        if let What::Pipe(b, i0, i1) = &a.what {
            let pts = &b.pts[*i0..=*i1];
            let of = |i: usize| pts.get(i).map_or(0.0, |p| p.1);
            let rod = Form::Rod(pts.iter().map(|p| p.0).collect(), of(0), of(pts.len() - 1));
            cast(&mut shade, &rod);
        }
    }
    sheet.shade(&shade.dark, shade.from, shade.to);
}

/// The shadow of one part: itself, and round it two fainter steps out to its soft edge.
fn cast(shade: &mut Shade, form: &Form) {
    let (pts, r) = match form {
        Form::Poly(pts) => (&pts[..], (0.0, 0.0)),
        Form::Rod(pts, r0, r1) => (&pts[..], (*r0, *r1)),
        Form::Dot(p, r) => (std::slice::from_ref(p), (*r, *r)),
    };
    let high = (pts.iter().map(|p| p.2).sum::<f64>() / pts.len().max(1) as f64).max(0.0);
    let dark = SHADOW.0 * (1.0 - high / SHADOW.1);
    let soft = 3.0 + high / 16.0;
    let pts: Vec<(f64, f64)> = pts.iter().map(|p| (p.0, p.1)).collect();
    for (grown, a) in [(soft, 0.3 * dark), (0.5 * soft, 0.65 * dark), (0.0, dark)] {
        match form {
            Form::Poly(_) if grown > 0.0 => {
                for (p, q) in pts.iter().zip(pts.iter().cycle().skip(1)) {
                    runs::line(shade, *p, *q, 2.0 * grown, INK, a);
                }
            }
            Form::Poly(_) => runs::poly(shade, &pts, INK, a),
            Form::Rod(..) => rod(shade, &pts, (r.0 + grown, r.1 + grown), a),
            Form::Dot(..) => runs::disc(shade, pts[0], r.0 + grown, INK, a),
        }
    }
}

/// The stretch of the band `b` from its point `i0` to its point `i1`: each pixel by how far it is from the middle
/// line, the stretches of one band meeting without a seam.
fn band(img: &mut Lay, view: &View, b: &Band, i0: usize, i1: usize) {
    if b.a <= 0.0 || b.pts.len() < 2 {
        return;
    }
    let s: Vec<(f64, f64)> = b.pts.iter().map(|(p, _)| view.to_screen(p.0, p.1, p.2)).collect();
    let half: Vec<f64> = b
        .pts
        .iter()
        .map(|(p, w)| (w * view.px_per_unit(p.0, p.1, p.2)).max(if *w > 0.0 { 0.5 } else { 0.0 }))
        .collect();
    let last = s.len() - 1;
    if s.iter().any(|p| !p.0.is_finite() || !p.1.is_finite()) {
        return;
    }
    let looped = b.pts[0].0 == b.pts[last].0 && last > 2;
    let way = |i: usize| {
        let (a, c) = (s[i], s[i + 1]);
        let l = dmath::hypot(c.0 - a.0, c.1 - a.1);
        if l < 1e-6 {
            None
        } else {
            Some(((c.0 - a.0) / l, (c.1 - a.1) / l))
        }
    };
    // the way the line runs through each point: between its two sides
    let through = |i: usize| {
        let before = if i > 0 {
            way(i - 1)
        } else if looped {
            way(last - 1)
        } else {
            None
        };
        let after = if i < last {
            way(i)
        } else if looped {
            way(0)
        } else {
            None
        };
        let (a, c) = (
            before.or(after).unwrap_or((1.0, 0.0)),
            after.or(before).unwrap_or((1.0, 0.0)),
        );
        let (x, y) = (a.0 + c.0, a.1 + c.1);
        let l = dmath::hypot(x, y);
        if l < 1e-6 { c } else { (x / l, y / l) }
    };
    let rim = if b.ink { 1.0 } else { 0.0 };
    for i in i0..i1.min(last) {
        let Some(d) = way(i) else { continue };
        let (p, q) = (s[i], s[i + 1]);
        let len = dmath::hypot(q.0 - p.0, q.1 - p.1);
        let (tp, tq) = (through(i), through(i + 1));
        let (open0, open1) = (i == 0 && !looped, i + 1 == last && !looped);
        let r = half[i].max(half[i + 1]) + rim + 1.0;
        let (xa, xb) = (
            (p.0.min(q.0) - r).floor().max(0.0),
            (p.0.max(q.0) + r).ceil().min(img.size().0 as f64),
        );
        let (ya, yb) = (
            (p.1.min(q.1) - r).floor().max(0.0),
            (p.1.max(q.1) + r).ceil().min(img.size().1 as f64),
        );
        // the side of the line that looks up
        let up = if d.0 >= 0.0 { 1.0 } else { -1.0 };
        for y in ya as i32..yb.max(ya) as i32 {
            for x in xa as i32..xb.max(xa) as i32 {
                let (cx, cy) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
                let (vx, vy) = (cx - p.0, cy - p.1);
                let (ux, uy) = (cx - q.0, cy - q.1);
                if !open0 && vx * tp.0 + vy * tp.1 < 0.0 || !open1 && ux * tq.0 + uy * tq.1 >= 0.0 {
                    continue;
                }
                let along = vx * d.0 + vy * d.1;
                let hw = half[i] + (half[i + 1] - half[i]) * (along / len).clamp(0.0, 1.0);
                let across = (vy * d.0 - vx * d.1) * up;
                // round ends
                let past = if along < 0.0 { -along } else { (along - len).max(0.0) };
                if past > 0.0 && (!open0 && along < 0.0 || !open1 && along > len) && past > hw {
                    continue;
                }
                let dist = if (open0 && along < 0.0) || (open1 && along > len) {
                    dmath::hypot(across, past)
                } else {
                    across.abs()
                };
                if dist > hw + rim || hw <= 0.0 {
                    continue;
                }
                let col = if dist > hw {
                    INK
                } else if dist <= hw * b.core {
                    WHITE
                } else if !b.ink {
                    b.col
                } else if across < 0.0 {
                    if hw - dist < 1.0 {
                        pale(b.col)
                    } else {
                        mix(b.col, WHITE, 0.25)
                    }
                } else if hw >= 2.0 {
                    mix(b.col, INK, 0.3)
                } else {
                    b.col
                };
                if b.ink {
                    img.mix(x, y, col, b.a);
                } else {
                    img.add(x, y, col, b.a);
                }
            }
        }
    }
}

/// An impact star `r` pixels in radius, `u` through its life: first a filled one, white in the middle, then a bigger one
/// broken open, then only its thrown rays.
fn star(img: &mut Lay, c: (f64, f64), r: f64, col: V3, u: f64, seed: u64) {
    if !(0.0..1.0).contains(&u) || r.is_nan() || r < 1.0 {
        return;
    }
    const N: usize = 9;
    let turn = rnd(seed, 1) * dmath::TAU;
    let ang = |i: usize| turn + (i as f64 + 0.35 * (rnd(seed, 10 + i as u64) - 0.5)) * dmath::PI / N as f64;
    let spiky = |k: f64, inner: f64| -> Vec<(f64, f64)> {
        (0..2 * N)
            .map(|i| {
                let long = if i % 2 == 0 {
                    0.72 + 0.38 * rnd(seed, 40 + i as u64)
                } else {
                    inner
                };
                (
                    c.0 + dmath::cos(ang(i)) * r * k * long,
                    c.1 + dmath::sin(ang(i)) * r * k * long,
                )
            })
            .collect()
    };
    // the thin rays between and past the spikes
    let grow = 0.95 + 0.75 * u;
    for i in 0..N {
        let a = ang(2 * i) + 0.35;
        let long = 0.75 + 0.5 * rnd(seed, 70 + i as u64);
        let (r0, r1) = (r * grow * (0.55 + 0.45 * u), r * grow * long * 1.25);
        if r1 > r0 {
            let at = |r: f64| (c.0 + dmath::cos(a) * r, c.1 + dmath::sin(a) * r);
            runs::line(img, at(r0), at(r1), 1.0, mix(col, WHITE, 0.6), 1.0);
        }
    }
    if u < 0.72 {
        let k = if u < 0.38 { 0.92 } else { 1.12 };
        let edge = 1.0 + 1.6 / r;
        runs::poly(img, &spiky(k * edge, 0.47 * edge), INK, 1.0);
        runs::poly(
            img,
            &spiky(k, 0.44),
            if u < 0.38 { mix(col, WHITE, 0.15) } else { col },
            1.0,
        );
        runs::poly(img, &spiky(k * 0.64, 0.40), mix(col, WHITE, 0.65), 1.0);
        runs::poly(img, &spiky(k * 0.48, 0.36), WHITE, 1.0);
    }
}

/// Smoke or dust: a few round lobes that swell and drift up, each lit from above, thinning out through the ordered
/// dither.
fn puff(img: &mut Lay, c: (f64, f64), r: f64, col: V3, u: f64, seed: u64) {
    if !(0.0..1.0).contains(&u) || r.is_nan() || r <= 0.0 {
        return;
    }
    let swell = 0.55 + 0.45 * (1.0 - (1.0 - u) * (1.0 - u));
    let thin = 1.0 - u * u;
    let lobes: Vec<(f64, f64, f64)> = (0..5u64)
        .map(|i| {
            let a = dmath::TAU * (i as f64 / 5.0 + 0.13 * rnd(seed, i));
            let out = r * swell * (0.30 + 0.32 * rnd(seed, 20 + i));
            (
                c.0 + dmath::cos(a) * out,
                c.1 + dmath::sin(a) * out * 0.7 - 0.25 * r * u,
                (r * swell * (0.42 + 0.25 * rnd(seed, 30 + i))).max(1.0),
            )
        })
        .collect();
    let (light, dark) = (mix(col, WHITE, 0.35), mix(col, INK, 0.24));
    let (xa, xb) = (
        (c.0 - 1.6 * r - 2.0).max(0.0) as i32,
        (c.0 + 1.6 * r + 2.0).clamp(0.0, img.size().0 as f64) as i32,
    );
    let (ya, yb) = (
        (c.1 - 1.8 * r - 2.0).max(0.0) as i32,
        (c.1 + 1.6 * r + 2.0).clamp(0.0, img.size().1 as f64) as i32,
    );
    for y in ya..yb {
        for x in xa..xb {
            let (px, py) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
            // the lobe this pixel is deepest in
            let mut best = (0.0, 0.0);
            for &(lx, ly, lr) in &lobes {
                let (dx, dy) = ((px - lx) / lr, (py - ly) / lr);
                let deep = 1.0 - dx * dx - dy * dy;
                if deep > best.0 {
                    best = (deep, dy);
                }
            }
            if best.0 <= 0.0 {
                continue;
            }
            // soft at its rim, in steps, the dither only between them
            let cover = (best.0 * 2.6).min(1.0) * thin;
            let cover = (cover * 4.0 + bayer(x as usize, y as usize) * 0.8).floor().min(4.0) / 4.0;
            let tone = if best.1 < -0.25 {
                light
            } else if best.1 > 0.35 {
                dark
            } else {
                col
            };
            img.mix(x, y, tone, 0.8 * cover);
        }
    }
}

/// How far down the screen a floor point nearer the camera lies, of how far it is (the camera looks down at 45 degrees).
const LOW: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// A dome of glass: nearly clear in its middle, deeper and brighter to its rim, with a sheen on its lit shoulder, the far
/// side of its foot showing through and light running along its cracks.
fn dome(img: &mut Lay, view: &View, d: &Dome) {
    let c = view.to_screen(d.foot.0, d.foot.1, 0.0);
    let r = d.r * view.px_per_unit(d.foot.0, d.foot.1, 0.0);
    if !(r.is_finite() && c.0.is_finite() && c.1.is_finite()) || r < 2.0 || d.a <= 0.0 {
        return;
    }
    let to = |v: f64, n: usize| v.clamp(0.0, n as f64) as i32;
    let (w, h) = img.size();
    let light = mix(d.col, WHITE, 0.45);
    for y in to(c.1 - r - 2.0, h)..to(c.1 + LOW * r + 3.0, h) {
        for x in to(c.0 - r - 2.0, w)..to(c.0 + r + 3.0, w) {
            let (dx, dy) = ((f64::from(x) + 0.5 - c.0) / r, (f64::from(y) + 0.5 - c.1) / r);
            let out = if dy > 0.0 {
                dmath::hypot(dx, dy / LOW)
            } else {
                dmath::hypot(dx, dy)
            };
            let deep = (1.0 - out) * r;
            if deep < -1.0 {
                continue;
            }
            if deep < 0.0 {
                img.mix(x, y, INK, 0.9 * d.a);
                continue;
            }
            if deep < 1.0 {
                img.mix(x, y, if dy < 0.1 { WHITE } else { light }, d.a);
                continue;
            }
            if deep < 2.2 {
                img.mix(x, y, d.col, 0.85 * d.a);
                continue;
            }
            // the glass, in steps, the dither between them
            let thick = out * out * out * out;
            let step = ((0.10 + 0.62 * thick) * 6.0 + bayer(x as usize, y as usize) * 0.9).floor() / 6.0;
            img.mix(x, y, mix(d.col, WHITE, 0.22), (step * d.a).clamp(0.0, 0.8));
            // the far side of its foot
            let far = dy + LOW * (1.0 - dx * dx).max(0.0).sqrt();
            if (far * r).abs() < 0.8 {
                img.add(x, y, light, 0.35 * d.a);
            }
            // the sheen on its shoulder and a small one low on the other side
            let an = dmath::atan2(dy, dx);
            let shoulder = (0.70..0.84).contains(&out) && (-2.75..-1.95).contains(&an);
            let spot = (0.70..0.82).contains(&out) && (-1.80..-1.62).contains(&an);
            if shoulder || spot {
                img.mix(x, y, WHITE, 0.88 * d.a);
            } else if (0.80..0.88).contains(&out) && (0.25..0.75).contains(&an) {
                img.mix(x, y, WHITE, 0.45 * d.a);
            }
            // the streak of light crossing it
            let cross = dx + 0.45 * dy - 1.25 * d.sheen;
            if cross.abs() < 0.10 || (cross + 0.22).abs() < 0.035 {
                img.add(x, y, WHITE, 0.5 * d.a);
            }
        }
    }
    let (crack, from) = d.crack;
    if crack > 0.0 {
        // from the blow over the near side of the glass, each crack forking once
        let hit = (
            c.0 + 0.78 * r * dmath::cos(from),
            c.1 - 0.18 * r + 0.55 * r * dmath::sin(from),
        );
        for i in 0..7u64 {
            let mut p = hit;
            let mut an = i as f64 * dmath::TAU / 7.0 + 0.5 * rnd(i, 3);
            for j in 0..4u64 {
                if f64::from(j as u32) / 4.0 >= crack {
                    break;
                }
                an += 1.1 * (rnd(i * 7 + j, 5) - 0.5);
                let long = r * (0.16 + 0.18 * rnd(i + 11 * j, 7));
                let q = (p.0 + dmath::cos(an) * long, p.1 + dmath::sin(an) * long);
                let (dx, dy) = ((q.0 - c.0) / r, (q.1 - c.1) / r);
                if dmath::hypot(dx, if dy > 0.0 { dy / LOW } else { dy }) > 0.97 {
                    break;
                }
                px::line(img, p, q, 3.0, d.col, 0.75 * d.a);
                px::line(img, p, q, 1.2, WHITE, d.a);
                p = q;
            }
        }
    }
}

/// See-through panes, their dark outline first, each pane's edges catching the light.
fn panes(img: &mut Lay, view: &View, p: &Panes) {
    let on = |pts: &[P3]| -> Vec<(f64, f64)> { pts.iter().map(|q| view.to_screen(q.0, q.1, q.2)).collect() };
    let round = |pts: &[(f64, f64)]| -> Vec<((f64, f64), (f64, f64))> {
        let next = pts.iter().cycle().skip(1);
        pts.iter().zip(next).map(|(a, b)| (*a, *b)).collect()
    };
    let known = |pts: &[(f64, f64)]| pts.iter().all(|q| q.0.is_finite() && q.1.is_finite());
    let edge = on(&p.edge);
    if !known(&edge) {
        return;
    }
    let strong = p.panes.iter().map(|q| q.2).fold(0.0, f64::max);
    for (a, b) in round(&edge) {
        px::line(img, a, b, 3.0, INK, (1.6 * strong).min(0.9));
    }
    for (pts, col, a) in &p.panes {
        let s = on(pts);
        if s.len() < 3 || !known(&s) || *a <= 0.0 {
            continue;
        }
        runs::poly(img, &s, *col, *a);
        for (a, b) in round(&s) {
            px::line(img, a, b, 1.0, mix(*col, WHITE, 0.7), p.glint * (1.6 * strong).min(1.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::geo::Geo;
    use super::*;

    fn drawn(what: What, at: P3) -> Vec<(usize, usize, [u8; 3])> {
        let geo = Geo::new(7);
        let whole = geo.whole();
        let view = geo.view((whole.0, whole.1, 1.0), (0.0, 0.0));
        let mut fr = Frame::new([90.0, 80.0, 140.0]);
        Air { at, what }.draw(&mut fr, &view, &[]);
        let img = &fr.pil;
        (0..img.h)
            .flat_map(|y| (0..img.w).map(move |x| (x, y)))
            .filter(|&(x, y)| img.px(x, y) != [90, 80, 140])
            .map(|(x, y)| (x, y, [img.px(x, y)[0], img.px(x, y)[1], img.px(x, y)[2]]))
            .collect()
    }

    const AT: P3 = (350.0, 350.0, 42.0);

    /// A body has the ink round it, a pale edge over a darker foot, and stands where the camera puts its point.
    #[test]
    fn a_body_is_outlined_and_lit_from_above() {
        let part = Part {
            form: Form::Dot(AT, 30.0),
            col: [200.0, 40.0, 40.0],
            finish: Finish::Plain,
        };
        let px = drawn(What::Body(vec![part]), AT);
        let ink = INK.map(|c| c as u8);
        assert!(px.iter().filter(|p| p.2 == ink).count() > 20, "an outline");
        let row = |want: V3| {
            let of: Vec<usize> = px
                .iter()
                .filter(|p| p.2 == want.map(|c| c as u8))
                .map(|p| p.1)
                .collect();
            assert!(!of.is_empty(), "{want:?}");
            of.iter().sum::<usize>() as f64 / of.len() as f64
        };
        let col = [200.0, 40.0, 40.0];
        assert!(row(pale(col)) < row(col) && row(col) < row([100.0, 18.0, 22.4]));
    }

    /// A solid shape takes its place in the depth, so what is drawn later on a ball behind it stays behind; light takes
    /// none.
    #[test]
    fn a_solid_shape_covers_and_light_does_not() {
        let geo = Geo::new(7);
        let whole = geo.whole();
        let view = geo.view((whole.0, whole.1, 1.0), (0.0, 0.0));
        let covered = |ink: bool| {
            let band = Band {
                pts: vec![((250.0, 350.0, 42.0), 9.0), ((450.0, 350.0, 42.0), 9.0)].into(),
                col: [80.0, 200.0, 255.0],
                core: 0.0,
                ink,
                a: 1.0,
            };
            let mut fr = Frame::new([90.0, 80.0, 140.0]);
            let what = What::Band(band, 0, 1);
            Air { at: AT, what }.draw(&mut fr, &view, &[]);
            let z = view.depth(AT.0, AT.1, AT.2) as f32;
            fr.dep.data.iter().filter(|&&d| d == z).count()
        };
        assert!(covered(true) > 200, "{}", covered(true));
        assert_eq!(covered(false), 0);
    }

    /// A ring shows through what is thrown before it but not through a solid thing, nor where something nearer hides it.
    #[test]
    fn a_ring_shows_through_a_star() {
        let geo = Geo::new(7);
        let whole = geo.whole();
        let view = geo.view((whole.0, whole.1, 1.0), (0.0, 0.0));
        let foot = (AT.0, AT.1);
        let ring = RingAt::new(&view, foot);
        let back = [40.0, 90.0, 60.0];
        // the ring's near half, a point every few degrees
        let mid = Geo::BALL_R * (RING.0 + RING.1) / 2.0;
        let band: Vec<(usize, usize)> = (1..16)
            .map(|i| f64::from(i) * dmath::PI / 16.0)
            .map(|a| view.to_screen(foot.0 + mid * dmath::cos(a), foot.1 + mid * dmath::sin(a), 0.0))
            .map(|s| (s.0 as usize, s.1 as usize))
            .collect();
        // how far the ring's pixels are from what lay there, at most
        let off = |what: What, rings: &[RingAt], before: f32| {
            let mut fr = Frame::new(back);
            fr.dep.data.fill(before);
            let at = (AT.0, AT.1 + 60.0, 20.0);
            Air { at, what }.draw(&mut fr, &view, rings);
            band.iter()
                .map(|&(x, y)| {
                    let p = fr.pil.px(x, y);
                    (0..3).map(|c| (f64::from(p[c]) - back[c]).abs()).fold(0.0, f64::max)
                })
                .fold(0.0, f64::max)
        };
        let star = || What::Star(90.0, [255.0, 180.0, 40.0], 0.0, 3);
        let tool = What::Body(vec![Part {
            form: Form::Dot((AT.0, AT.1 + 60.0, 20.0), 60.0),
            col: [200.0, 40.0, 40.0],
            finish: Finish::Plain,
        }]);
        let floor = view.depth(foot.0, foot.1 + mid, 0.0) as f32 + 1.0;
        assert!(off(star(), &[], floor) > 150.0, "a star covers");
        assert!(off(star(), &[ring], floor) < 100.0, "but lets the ring through");
        assert!(off(tool, &[ring], floor) > 100.0, "a solid thing does not");
        let tube = Band {
            pts: [
                ((AT.0 - 80.0, AT.1 + 60.0, 20.0), 60.0),
                ((AT.0 + 80.0, AT.1 + 60.0, 20.0), 60.0),
            ]
            .into(),
            col: [200.0, 40.0, 40.0],
            core: 0.0,
            ink: true,
            a: 1.0,
        };
        assert!(off(What::Pipe(tube, 0, 1), &[ring], floor) > 100.0, "nor a tube");
        let ball = view.depth(foot.0, foot.1 + 100.0, Geo::BALL_R) as f32;
        assert!(
            off(star(), &[ring], ball) > 150.0,
            "nor a star before a ball that hides it"
        );
    }

    /// The stretches of a band meet: drawn in pieces it is the band drawn whole.
    #[test]
    fn a_band_in_pieces_has_no_seams() {
        let pts: Vec<(P3, f64)> = [(100.0, 300.0), (220.0, 330.0), (300.0, 260.0), (460.0, 300.0)]
            .iter()
            .map(|&(x, y)| ((x, y, 42.0), 9.0))
            .collect();
        let band = Band {
            pts: pts.into(),
            col: [80.0, 200.0, 255.0],
            core: 0.4,
            ink: true,
            a: 1.0,
        };
        let whole = drawn(What::Band(band.clone(), 0, 3), AT).len();
        let pieces: usize = (0..3)
            .map(|i| drawn(What::Band(band.clone(), i, i + 1), AT).len())
            .sum();
        assert!(whole > 300);
        assert_eq!(whole, pieces, "each pixel is one stretch's");
    }

    /// A star and a puff are gone when their time is over, and a star is white in its middle at first.
    #[test]
    fn stars_and_puffs_live_and_go() {
        let star = |u: f64| drawn(What::Star(60.0, [255.0, 180.0, 40.0], u, 3), AT);
        assert!(star(0.0).iter().filter(|p| p.2 == WHITE.map(|c| c as u8)).count() > 20);
        assert!(star(1.0).is_empty() && star(-0.1).is_empty());
        let puff = |u: f64| drawn(What::Puff(40.0, [150.0, 140.0, 160.0], u, 3), AT).len();
        assert!(puff(0.2) > 50 && puff(0.97) < puff(0.2) / 2 && puff(1.0) == 0);
    }
}
