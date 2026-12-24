//! One moment of the video ([`Now`]) and what the picture draws of it inside the look kit's frame ([`Scene`]).

use std::sync::{Mutex, OnceLock};

use super::air::{P3, RingAt, What};
use super::crowd::{Audience, sparkle};
use super::festival::{self, Festival};
use super::fx::Struck;
use super::hud::cut_out;
use super::led::Led;
use super::sheet::Sheet;
use super::show::ShowNow;
use super::tricks::Pictures;
use super::tricks::piece::Parts;
use super::tricks::whole::Kept;
use super::victory::Glint;
use crate::boxlook::{Ball, BallOn, DrawnBall, Hooks, Item, Rig, SurfaceOut, SurfacePx, Thing, View};
use crate::camera::V3;
use crate::img::Img;
use crate::look::Pic;
use crate::raster::Frame;
use bf_core::dmath;

/// One moment of the video, as every part draws it.
#[derive(Clone, Debug)]
pub struct Now {
    /// The video's time, seconds.
    pub t: f64,
    /// The play's time: it stands still for the hit stops ([`super::picture_time`]).
    pub tp: f64,
    /// A beat's length, seconds.
    pub beat: f64,
    /// The camera.
    pub view: View,
    /// The show's lights.
    pub show: ShowNow,
}

impl Now {
    /// The beat's pulse: 1 on the beat, falling away until the next.
    pub fn pulse(&self) -> f64 {
        let u = self.t / self.beat;
        dmath::exp(-(u - u.floor()) * 3.0)
    }
}

/// The picture's own parts of the kit's frame: the festival round the stage, the stage's top, and the crowd that
/// catches the fallen.
pub struct Scene<'a> {
    /// The fighters' pictures, for the balls the strikes show.
    pub pics: Pictures<'a>,
    /// The place.
    pub place: &'a Festival,
    /// The stage's top this frame.
    pub sheet: &'a Sheet,
    /// The LED wall's page this frame.
    pub led: &'a Led,
    /// The moment.
    pub now: &'a Now,
    /// The crowd this moment (none in a frame of the stage alone).
    pub crowd: Option<Audience<'a>>,
    /// What the strikes show off the boards.
    pub struck: &'a Struck,
    /// The fighters' rings, which show through what the strikes throw before them.
    pub rings: Vec<RingAt>,
    /// The frame's balls, the fighters on the stage first.
    pub balls: &'a [Ball],
    /// How far the top bar has left the frame, 0 to 1: the dark the kit keeps for it goes with it.
    pub open: f64,
    /// How hot each of the fighters' rims burns, 0 to 1 ([`super::fighters::Fighters::heat`]).
    pub heat: Vec<f64>,
    /// How much of its colour each of the fighters' glass holds against a blow's white, 0 to 1
    /// ([`super::fighters::Fighters::hold`]), and the colour.
    pub hold: Vec<(f64, V3)>,
    /// The sparkles in the air round the winners.
    pub glints: Vec<Glint>,
    /// What keeps its colour while the picture turns grey (none: it does not).
    pub(super) grey: Option<Keeps<'a>>,
    /// The cameras of a stage that has moved (none: it has not).
    pub(super) parts: Option<&'a Parts>,
}

/// What of a frame keeps its colour while the rest turns grey ([`super::fx::Fx::grey`]).
pub(super) struct Keeps<'a> {
    /// By ball on the stage: whether it does.
    pub balls: Vec<bool>,
    /// The points of the things in the air that do.
    pub air: &'a [P3],
    /// The rings that do.
    pub rings: Vec<RingAt>,
    /// Their pixels, while the frame is painted.
    pub(super) noted: Mutex<Kept>,
    /// Their pixels, once it is.
    pub left: OnceLock<Vec<bool>>,
}

/// The keys of the strikes' shapes in the painter, from here up.
const AIR: u64 = 1 << 32;

impl Hooks for Scene<'_> {
    fn seen(&self, what: Thing<'_>) -> Option<&View> {
        let parts = self.parts?;
        match what {
            Thing::Surface(i) => parts.surface(i),
            Thing::Solid(i) => parts.solid(i),
            Thing::Ball(k) => parts.at((self.balls[k].at.0, self.balls[k].at.1)),
            Thing::Item(item) if item.key >= AIR => parts.air(item.at),
            Thing::Item(item) if Festival::of_stage(item.key) => parts.stage(),
            Thing::Item(_) => None,
        }
    }

    fn backdrop(&self, arr: &mut Img<f32>, _depth: &mut Img<f32>, view: &View) {
        self.place.backdrop(arr, view);
    }

    fn surface(&self, key: u32, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        match key {
            festival::STAGE if self.parts.is_some() => {
                let mid = self.place.middle();
                let view = &self.now.view;
                self.sheet
                    .fill_moved(px, out, 1.0 / view.px_per_unit(mid.0, mid.1, 0.0));
            }
            festival::STAGE => self.sheet.fill(px, out),
            festival::FOG => self.place.fog(px, out, self.now.t, self.now.pulse()),
            _ => self.place.field(px, out),
        }
    }

    fn items(&self, _view: &View) -> Vec<Item> {
        let mut items = self.place.items();
        if let Some(crowd) = &self.crowd {
            crowd.items(&mut items);
        }
        for (i, air) in self.struck.air.iter().enumerate() {
            items.push(Item {
                at: air.at,
                key: AIR + i as u64,
            });
        }
        items
    }

    fn draw_item(&self, item: &Item, fr: &mut Frame, view: &View, _rig: &Rig) {
        if let Some(i) = item.key.checked_sub(AIR) {
            let air = &self.struck.air[i as usize];
            let keeps = self.grey.as_ref().filter(|g| g.air.contains(&air.at));
            let was = keeps.map(|_| fr.pil.clone());
            air.draw(fr, view, &self.rings);
            air.draw_shown(fr, view, &self.rings, &self.pics, self.balls);
            if let What::Ghost(who, r, col, a) = air.what {
                let (at, k) = (air.at, view.px_per_unit(air.at.0, air.at.1, air.at.2));
                let look = BallOn {
                    glow: 0.5,
                    ..BallOn::default()
                };
                if let Some((x, y, ball)) = cut_out(self.pics.kit, who, view.to_screen(at.0, at.1, at.2), r * k, &look)
                {
                    air.draw_ghost(fr, view, &self.rings, (x, y, &ball), (col, a));
                }
            }
            if let (Some(keeps), Some(was)) = (keeps, was)
                && let Ok(mut noted) = keeps.noted.lock()
            {
                noted.note(&was, &fr.pil, &fr.dep);
            }
            return;
        }
        match item.key.checked_sub(festival::OWN) {
            Some(key) => {
                if let Some(crowd) = &self.crowd {
                    crowd.draw_item(key, fr, view);
                }
            }
            None => self
                .place
                .draw_item(item.key, fr, view, &self.now.show, self.led, self.now.pulse()),
        }
    }

    fn over_world(&self, arr: &mut Img<f32>, depth: &mut Img<f32>, view: &View, drawn: &[DrawnBall]) {
        if let Some(keeps) = &self.grey {
            keeps.settle(depth, |k| self.view_of(k, view), self.balls);
        }
        for (d, k) in self.hot(drawn) {
            hot_rim(arr, depth, self.view_of(d.k, view), &self.balls[d.k], d, k);
        }
        if let Some(crowd) = &self.crowd {
            crowd.over_world(arr, view);
        }
        for g in &self.glints {
            let s = view.to_screen(g.at.0, g.at.1, g.at.2);
            // (none over a ball)
            if drawn
                .iter()
                .all(|d| dmath::hypot(s.0 - d.s.0, s.1 - d.s.1) > d.rp + g.r)
            {
                sparkle(arr, s, g.r, g.col, g.k);
            }
        }
        self.struck.draw_glows(arr, depth, view, self.parts, drawn, &self.rings);
        for d in drawn {
            if let Some(&(k, col)) = self.hold.get(d.k).filter(|h| h.0 > 0.0) {
                hold_colour(arr, depth, self.view_of(d.k, view), &self.balls[d.k], d, (col, k));
            }
        }
    }

    fn glows(&self, fr: &mut Frame, view: &View, drawn: &[DrawnBall]) {
        // the hot rims' light, outside the balls: small glows round the rim, none over the middle
        for (d, k) in self.hot(drawn) {
            let (rx, ry) = pressed(&self.balls[d.k], d.rp);
            for i in 0..12 {
                let a = dmath::TAU * f64::from(i) / 12.0;
                let (x, y) = (d.s.0 + 1.05 * rx * dmath::cos(a), d.s.1 + 1.05 * ry * dmath::sin(a));
                fr.glow(x, y, 0.42 * d.rp, [255.0, 232.0, 206.0], 0.24 * k);
            }
        }
        let stage = self.parts.and_then(Parts::stage).unwrap_or(view);
        self.place.glows(fr, view, stage, self.now.pulse());
    }

    fn air(&self, img: &mut Img<f64>, view: &View) {
        self.place.air(img, view, &self.now.show, self.now.t, self.now.pulse());
    }

    fn after_grade(&self, img: &mut Pic, _view: &View, _drawn: &[DrawnBall]) {
        self.place.lift(img, self.open);
    }
}

impl Keeps<'_> {
    /// The world is painted, `depth` deep: which pixels show what keeps its colour.
    fn settle<'v>(&self, depth: &Img<f32>, view: impl Fn(usize) -> &'v View, balls: &[Ball]) {
        let mut on = match self.noted.lock() {
            Ok(noted) => noted.left(depth),
            Err(_) => return,
        };
        let own: Vec<f32> = (balls.iter().zip(&self.balls).enumerate())
            .filter(|b| *b.1.1)
            .map(|(k, (b, _))| view(k).depth(b.at.0, b.at.1, b.at.2) as f32)
            .collect();
        for (on, z) in on.iter_mut().zip(&depth.data) {
            *on |= own.contains(z);
        }
        for ring in &self.rings {
            for (x, y) in ring.pixels(depth) {
                on[y * depth.w + x] = true;
            }
        }
        let _ = self.left.set(on);
    }
}

impl Scene<'_> {
    /// The view ball `k` is seen through, in a frame of `view`.
    fn view_of<'v>(&'v self, k: usize, view: &'v View) -> &'v View {
        self.seen(Thing::Ball(k)).unwrap_or(view)
    }

    /// The drawn balls whose rims are hot, and how hot.
    fn hot<'b>(&'b self, drawn: &'b [DrawnBall]) -> impl Iterator<Item = (&'b DrawnBall, f64)> + 'b {
        drawn
            .iter()
            .filter_map(|d| self.heat.get(d.k).map(|&k| (d, k)))
            .filter(|&(_, k)| k > 0.02)
    }
}

/// A ball's radii across and down on the screen, squashed as it is.
fn pressed(ball: &Ball, rp: f64) -> (f64, f64) {
    let (sx, sy) = ball.squash.unwrap_or((1.0, 1.0));
    (rp * sx, rp * sy)
}

/// A white-hot rim on `ball`, drawn as `d`, `k` hot (0 to 1): only its outline, where nothing stands before it.
fn hot_rim(arr: &mut Img<f32>, depth: &Img<f32>, view: &View, ball: &Ball, d: &DrawnBall, k: f64) {
    let (rx, ry) = pressed(ball, d.rp);
    let own = view.depth(ball.at.0, ball.at.1, ball.at.2) as f32;
    let span = |c: f64, r: f64, n: usize| {
        let to = |v: f64| v.clamp(0.0, n as f64) as usize;
        to(c - r - 2.0)..to(c + r + 3.0)
    };
    for y in span(d.s.1, ry, arr.h) {
        for x in span(d.s.0, rx, arr.w) {
            let (dx, dy) = ((x as f64 + 0.5 - d.s.0) / rx, (y as f64 + 0.5 - d.s.1) / ry);
            // how far inside the outline, pixels
            let deep = (1.0 - (dx * dx + dy * dy).sqrt()) * d.rp;
            if !(0.0..2.4).contains(&deep) || depth.px(x, y)[0] != own {
                continue;
            }
            let a = (k * if deep < 1.4 { 1.0 } else { 0.55 }) as f32;
            for (o, v) in arr.px_mut(x, y).iter_mut().zip([255.0, 250.0, 238.0]) {
                *o += (v - *o) * a;
            }
        }
    }
}

/// The least of a pixel's three channels from which the glass of a struck fighter tones it, and where it does fully.
const PALE: (f64, f64) = (135.0, 205.0);
/// How far toward the fighter's own colour the glass tones white.
const TONED: f64 = 0.5;

/// Keeps `ball`, drawn as `d`, in its fighter's colour while a blow's light, dust and glass lie behind and over it: what
/// has come out near white inside its outline is seen through coloured glass, `k` of it (0 to 1). What is solid before the
/// ball stays as it is, and so does the ball's own highlight.
fn hold_colour(arr: &mut Img<f32>, depth: &Img<f32>, view: &View, ball: &Ball, d: &DrawnBall, (col, k): (V3, f64)) {
    let (rx, ry) = pressed(ball, d.rp);
    let own = view.depth(ball.at.0, ball.at.1, ball.at.2) as f32;
    let top = col[0].max(col[1]).max(col[2]).max(1.0);
    let glass = col.map(|c| 1.0 - TONED * (1.0 - c / top));
    let span = |c: f64, r: f64, n: usize| {
        let to = |v: f64| v.clamp(0.0, n as f64) as usize;
        to(c - r)..to(c + r + 1.0)
    };
    for y in span(d.s.1, ry, arr.h) {
        for x in span(d.s.0, rx, arr.w) {
            let (dx, dy) = ((x as f64 + 0.5 - d.s.0) / rx, (y as f64 + 0.5 - d.s.1) / ry);
            let shine = (dx + 0.38) * (dx + 0.38) + (dy + 0.5) * (dy + 0.5) < 0.03;
            if dx * dx + dy * dy > 0.92 || shine || depth.px(x, y)[0] != own {
                continue;
            }
            let px = arr.px_mut(x, y);
            let least = f64::from(px[0].min(px[1]).min(px[2]));
            let a = k * ((least - PALE.0) / (PALE.1 - PALE.0)).clamp(0.0, 1.0);
            for (o, g) in px.iter_mut().zip(glass) {
                *o *= (1.0 - a * (1.0 - g)) as f32;
            }
        }
    }
}
