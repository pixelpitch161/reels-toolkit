//! How the frame takes in what its shows drew ([`Struck`]): each thing in its pass. The lit page calls these where it
//! draws the page, the balls and what flies over them ([`crate::page::lit`], [`crate::page::world`]); with no show in
//! the frame every one of them does nothing, and the picture is what it was before there were shows.
//!
//! - **On the paper** ([`Struck::paint`]): soot, paint and cracks go into the paper's colour before the light, so the
//!   notes stand over them and the lamp and every shadow fall on them.
//! - **The page's own shape** ([`Struck::swells`]): the paper swelling in rings or folding bends what is printed on it and
//!   catches the lamp on its slopes; a piece of it moves away and leaves the desk bare.
//! - **Light and shadow** ([`Struck::lit`], [`Struck::shaded`]): a strike's light colours the paper, the raised notes,
//!   the desk and the balls ([`on_balls`]); what is solid in the air throws its shadow on all but the balls. On a page
//!   this bright light cannot be added (it would burn white), so a strong light pulls the page's light toward its own
//!   colour instead.
//! - **Light painted on the page** ([`Struck::shone`]): over the lit paper, fainter on the notes' dark ink.
//! - **In the air**: under the balls ([`under`]) what flies lower than their middles, over them ([`over`]) the rest.

use super::air::{MID, What};
use super::fx::{Light, Pose, Struck, Tint, Warp, inside};
use super::geom::{P, cos, dist, len, sin};
use super::plot::{disc, span};
use crate::camera::V3;
use crate::config::{H, W, ss};
use crate::img::{Img, Rgb8};
use crate::page::glass::{self, grain, steps};
use crate::page::lit::{World, glass_lamp};
use crate::raster::Glow;

/// How much of what is painted in light shows on the raised ink, a share: the dark notes stay readable in it.
const ON_INK: f64 = 0.5;
/// How strongly a strike's light colours the balls' glass.
const ON_BALLS: f64 = 0.62;
/// How strong the glows a show asks for are on this bright page, next to a dark stage's.
const GLOW_K: f64 = 0.7;

/// The flat page of [`alone`].
const FLAT: [u8; 3] = [226, 200, 162];

/// A light over the page in page units, ready for a pixel's sums.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lamp {
    at: [f64; 3],
    /// Its colour with its strongest channel at 1: as it shines on glass, and deeper, as it colours the bright paper.
    unit: V3,
    deep: V3,
    k: f64,
    r: f64,
}

impl Lamp {
    pub(super) fn of(l: &Light, u: f64) -> Lamp {
        let top = l.col[0].max(l.col[1]).max(l.col[2]).max(1.0);
        let unit = l.col.map(|c| (c / top).clamp(0.0, 1.0));
        Lamp {
            at: [l.at.0 * u, l.at.1 * u, l.at.2 * u],
            unit,
            deep: unit.map(|c| bf_core::dmath::pow(c, 1.7)),
            k: l.k,
            r: l.r * u,
        }
    }

    /// How much of it reaches the point `q` of a surface facing `n`.
    fn reaches(&self, q: [f64; 3], n: [f64; 3]) -> f64 {
        let v = [self.at[0] - q[0], self.at[1] - q[1], self.at[2] - q[2]];
        let flat = v[0] * v[0] + v[1] * v[1];
        if flat >= 4.0 * self.r * self.r {
            return 0.0;
        }
        let d = (flat + v[2] * v[2]).sqrt().max(1e-6);
        let near = (1.0 - 0.5 * d / self.r).max(0.0);
        let facing = ((n[0] * v[0] + n[1] * v[1] + n[2] * v[2]) / d).max(0.0);
        self.k * near * near * (0.35 + 0.65 * facing)
    }
}

impl Struck {
    /// Whether a show draws the turn `k`.
    pub(crate) fn draws(&self, k: usize) -> bool {
        self.turns.contains(&k)
    }

    /// Whether a show draws what the ball `ball` was given at `t0`.
    pub(crate) fn wears(&self, ball: usize, t0: f64) -> bool {
        self.worn.contains(&(ball, t0))
    }

    /// The paper's colours `paper` (a screen pixel each) soaked in the shows' stains, with their paint on them, and in the
    /// colour the blows throw on it.
    pub(crate) fn paint(&self, paper: &mut Rgb8) {
        for t in &self.aims {
            self.tinted(paper, t);
        }
        self.dyed(paper);
    }

    /// [`Struck::paint`] without what the page does by itself round a shooter.
    fn dyed(&self, paper: &mut Rgb8) {
        for t in &self.tints {
            self.tinted(paper, t);
        }
        for (layer, soaks) in [(&self.stain, true), (&self.paper, false)] {
            let Some(layer) = layer else { continue };
            for y in 0..paper.h {
                for x in 0..paper.w {
                    if layer.cover(x, y) > 0.0 {
                        let px = paper.px_mut(x, y);
                        let under = [f64::from(px[0]), f64::from(px[1]), f64::from(px[2])];
                        let col = if soaks {
                            layer.through(x, y, under)
                        } else {
                            layer.over(x, y, under, 1.0)
                        };
                        for (o, c) in px.iter_mut().zip(col) {
                            *o = (c + 0.5).clamp(0.0, 255.0) as u8;
                        }
                    }
                }
            }
        }
    }

    /// The paper's colours in the light `t`: in six steps through the dither, its colour taking the others away.
    fn tinted(&self, paper: &mut Rgb8, t: &Tint) {
        const STEPS: f64 = 6.0;
        let (c, r) = (self.eye.at(t.at), t.r.1 * self.eye.rp);
        let Some((xa, ya, xb, yb)) = span((paper.w, paper.h), c.0 - r, c.1 - r, c.0 + r, c.1 + r) else {
            return;
        };
        for y in ya..=yb {
            for x in xa..=xb {
                let d = len(x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1) / self.eye.rp;
                let k = steps(t.k * (1.0 - ss(t.r.0, t.r.1, d)), STEPS, grain(x, y));
                if k > 0.0 {
                    for (o, c) in paper.px_mut(x, y).iter_mut().zip(t.col) {
                        *o = (f64::from(*o) * (1.0 - k + k * c / 255.0) + 0.5) as u8;
                    }
                }
            }
        }
    }

    /// The colour `col` of the paper at the screen pixel (`x`, `y`) under what stands there behind the notes and the mats
    /// ([`Struck::behind`]).
    pub(crate) fn backed(&self, x: usize, y: usize, col: V3) -> V3 {
        self.behind.as_ref().map_or(col, |layer| layer.over(x, y, col, 1.0))
    }

    /// The lit colour `col` of the screen pixel (`x`, `y`) under the light painted there, on the raised ink where `ink`.
    pub(crate) fn shone(&self, x: usize, y: usize, col: V3, ink: bool) -> V3 {
        match &self.light {
            Some(layer) if layer.cover(x, y) > 0.0 => layer.over(x, y, col, if ink { ON_INK } else { 1.0 }),
            _ => col,
        }
    }

    /// How dark the shadows of what is in the air are at the screen point (`x`, `y`), 0 to 1.
    pub(crate) fn shaded(&self, (x, y): (f64, f64)) -> f64 {
        self.shade.as_ref().map_or(0.0, |s| s.at(x, y))
    }

    /// The light `light` (a multiplier a channel) at the page point `q` facing `n`, in the strikes' lights too.
    pub(crate) fn lit(&self, q: [f64; 3], n: [f64; 3], light: [f64; 3]) -> [f64; 3] {
        self.lamps.iter().fold(light, |light, lamp| {
            let w = lamp.reaches(q, n);
            if w <= 0.0 {
                return light;
            }
            let m = w / (1.0 + w);
            let bright = 0.62 * (0.299 * light[0] + 0.587 * light[1] + 0.114 * light[2]) + 0.64;
            std::array::from_fn(|c| light[c] * (1.0 - m) + lamp.deep[c] * bright * m)
        })
    }

    /// How the paper is bent and moved, in page units, the lamp's light coming from the way `to_lamp`; `None` where it
    /// lies flat.
    pub(crate) fn swells(&self, to_lamp: [f64; 3]) -> Option<Swells> {
        let u = self.u;
        let scaled = |p: P| (p.0 * u, p.1 * u);
        (!self.warps.is_empty()).then(|| {
            let mut swells = Swells {
                u,
                rings: Vec::new(),
                folds: Vec::new(),
                pieces: Vec::new(),
                sine: (0..=256)
                    .map(|i| bf_core::dmath::sin(f64::from(i) * std::f64::consts::TAU / 256.0))
                    .collect(),
                to_lamp,
            };
            for w in &self.warps {
                match w {
                    Warp::Rings(r) => swells.rings.push(Ring {
                        at: scaled(r.at),
                        front: r.front * u,
                        wave: r.wave * u,
                        n: r.n,
                        steep: r.amp * std::f64::consts::PI / r.wave,
                    }),
                    Warp::Fold(pts, wide, amp) => {
                        let line: Vec<P> = pts.iter().map(|&p| scaled(p)).collect();
                        swells
                            .folds
                            .push(Fold::along(&line, wide * u, 0.5 * amp * std::f64::consts::PI / wide));
                    }
                    Warp::Piece(pts, turn, by) => {
                        let n = pts.len() as f64;
                        let sum = pts.iter().fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
                        swells.pieces.push(Piece {
                            pts: pts.iter().map(|&p| scaled(p)).collect(),
                            mid: scaled((sum.0 / n, sum.1 / n)),
                            back: (cos(-turn), sin(-turn)),
                            by: scaled(*by),
                            edge: (u / self.eye.rp, out_of_place(pts, *turn, *by, self.eye.rp)),
                        });
                    }
                }
            }
            swells
        })
    }

    /// The glows the shows ask for, each `k` as strong, added to `out`.
    pub(crate) fn glows(&self, k: f64, out: &mut Vec<Glow>) {
        for s in &self.shines {
            let (x, y) = self.eye.at(s.at);
            out.push(Glow {
                x,
                y,
                r: s.r * self.eye.rp,
                col: s.col,
                inten: s.k * GLOW_K * k,
            });
        }
    }
}

struct Ring {
    at: (f64, f64),
    front: f64,
    wave: f64,
    n: f64,
    steep: f64,
}

/// A fold of the paper: the stretches of its middle line, how wide it is to each side and how steep at the steepest.
struct Fold {
    line: Vec<Stretch>,
    wide: f64,
    steep: f64,
}

/// A straight part of a fold's middle line: where it begins, its way, one over that way's length squared, and which
/// share of the whole line it covers.
struct Stretch {
    p: P,
    way: P,
    part: f64,
    share: (f64, f64),
}

impl Fold {
    fn along(pts: &[P], wide: f64, steep: f64) -> Fold {
        let long: f64 = pts.windows(2).map(|q| dist(q[0], q[1])).sum();
        let mut from = 0.0;
        let line = (pts.windows(2))
            .filter_map(|q| {
                let l = dist(q[0], q[1]);
                (l > 0.0).then(|| {
                    let share = (from / long, (from + l) / long);
                    from += l;
                    let way = (q[1].0 - q[0].0, q[1].1 - q[0].1);
                    Stretch {
                        p: q[0],
                        way,
                        part: 1.0 / (l * l),
                        share,
                    }
                })
            })
            .collect();
        Fold { line, wide, steep }
    }

    /// The point (`x`, `y`) seen from the nearest one of the middle line, where it lies in the fold: the way there and
    /// how far, and which share of the line lies before that point.
    fn nearest(&self, x: f64, y: f64) -> Option<(P, f64, f64)> {
        let mut near: Option<(P, f64, f64)> = None;
        let mut most = self.wide * self.wide;
        for s in &self.line {
            let (dx, dy) = (x - s.p.0, y - s.p.1);
            // (most of them are nowhere near)
            let (lo, hi) = (s.way.0.min(0.0) - self.wide, s.way.0.max(0.0) + self.wide);
            if dx < lo || dx > hi {
                continue;
            }
            let t = ((dx * s.way.0 + dy * s.way.1) * s.part).clamp(0.0, 1.0);
            let (ex, ey) = (dx - t * s.way.0, dy - t * s.way.1);
            let d2 = ex * ex + ey * ey;
            if d2 < most {
                most = d2;
                near = Some(((ex, ey), d2, s.share.0 + (s.share.1 - s.share.0) * t));
            }
        }
        near.map(|(e, d2, t)| (e, d2.sqrt(), t))
    }
}

/// A piece of the page out of its place: its outline there, its middle, the turn that brings it back, how far it moved;
/// how wide its cut edge is and how plainly it shows.
struct Piece {
    pts: Vec<P>,
    mid: P,
    back: (f64, f64),
    by: P,
    edge: (f64, f64),
}

/// How plainly the cut edge of a piece turned by `turn` and moved by `by` shows, 0 where it lies in its place to 1 two
/// pixels out of it. A ball has `rp` pixels.
fn out_of_place(pts: &[P], turn: f64, by: P, rp: f64) -> f64 {
    let wide = pts.iter().map(|p| dist(*p, pts[0])).fold(0.0, f64::max);
    ((dist(by, (0.0, 0.0)) + 0.5 * wide * turn.abs()) * rp / 2.0).min(1.0)
}

/// Whether `p` lies nearer than `d` to the outline `pts`.
fn at_edge(p: P, pts: &[P], d: f64) -> bool {
    (pts.iter().zip(pts.iter().cycle().skip(1))).any(|(a, b)| {
        let (vx, vy) = (b.0 - a.0, b.1 - a.1);
        let long = (vx * vx + vy * vy).max(1e-12);
        let t = (((p.0 - a.0) * vx + (p.1 - a.1) * vy) / long).clamp(0.0, 1.0);
        let (ex, ey) = (p.0 - a.0 - t * vx, p.1 - a.1 - t * vy);
        ex * ex + ey * ey < d * d
    })
}

/// How the paper is bent and moved ([`Struck::swells`]).
pub(crate) struct Swells {
    u: f64,
    rings: Vec<Ring>,
    folds: Vec<Fold>,
    pieces: Vec<Piece>,
    sine: Vec<f64>,
    to_lamp: [f64; 3],
}

/// How the paper stands at a point: how far off its printed point shows there (page units), how much of its light it
/// has, and the light that glances off it; or whether the piece that lay there is gone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Swell {
    pub(crate) by: (f64, f64),
    pub(crate) lit: f64,
    pub(crate) glint: f64,
    pub(crate) gone: bool,
}

/// The dark desk under the page, where a piece of it is gone.
pub(crate) const DESK: V3 = [44.0, 27.0, 22.0];

impl Swells {
    /// The paper at the page point (`x`, `y`); `None` where it lies flat.
    pub(crate) fn at(&self, x: f64, y: f64) -> Option<Swell> {
        // a piece out of its place covers what it lies on; where none lies any more the desk shows
        let mut gone = false;
        for piece in self.pieces.iter().rev() {
            let (dx, dy) = (x - piece.by.0 - piece.mid.0, y - piece.by.1 - piece.mid.1);
            let (c, s) = piece.back;
            let from = (piece.mid.0 + dx * c - dy * s, piece.mid.1 + dx * s + dy * c);
            if inside(from, &piece.pts) {
                let (wide, plain) = piece.edge;
                let cut = plain > 0.0 && at_edge(from, &piece.pts, wide);
                return Some(Swell {
                    by: (from.0 - x, from.1 - y),
                    lit: if cut { 1.0 - 0.72 * plain } else { 1.0 },
                    glint: 0.0,
                    gone: false,
                });
            }
            gone |= inside((x, y), &piece.pts);
        }
        if gone {
            return Some(Swell {
                by: (0.0, 0.0),
                lit: 1.0,
                glint: 0.0,
                gone,
            });
        }
        let (mut gx, mut gy) = (0.0, 0.0);
        for f in &self.folds {
            let Some(((ex, ey), d, t)) = f.nearest(x, y).filter(|near| near.1 >= 1e-6) else {
                continue;
            };
            // (a cosine's hill: steepest halfway up; it runs out to both ends)
            let turn = 0.5 * d / f.wide * 256.0;
            let i = turn as usize;
            let sine = self.sine[i] + (self.sine[i + 1] - self.sine[i]) * turn.fract();
            let ends = (4.0 * t * (1.0 - t)).min(1.0);
            let g = -f.steep * sine * (0.35 + 0.65 * ends);
            (gx, gy) = (gx + g * ex / d, gy + g * ey / d);
        }
        for ring in &self.rings {
            let (dx, dy) = (x - ring.at.0, y - ring.at.1);
            let d2 = dx * dx + dy * dy;
            if d2 >= ring.front * ring.front || d2 < 1e-6 {
                continue;
            }
            let d = d2.sqrt();
            let phase = (ring.front - d) / ring.wave;
            if phase >= ring.n {
                continue;
            }
            let turn = phase.fract() * 256.0;
            let i = turn as usize;
            let sine = self.sine[i] + (self.sine[i + 1] - self.sine[i]) * turn.fract();
            let g = -ring.steep * (1.0 - phase / ring.n) * sine;
            (gx, gy) = (gx + g * dx / d, gy + g * dy / d);
        }
        if gx == 0.0 && gy == 0.0 {
            return None;
        }
        let [lx, ly, lz] = self.to_lamp;
        let facing = ((lz - gx * lx - gy * ly) / (1.0 + gx * gx + gy * gy).sqrt()).max(0.0) / lz;
        Some(Swell {
            by: (-0.2 * self.u * gx, -0.2 * self.u * gy),
            lit: 0.25 + 0.75 * facing.min(1.35),
            glint: ((facing - 1.06) * 220.0).clamp(0.0, 70.0),
            gone: false,
        })
    }
}

/// What the shows of the world `w` draw, on a flat page with nothing else on it, and how many things that is: paint,
/// light, things in the air and their shadows, and a grey round for each ball a show moves.
pub(crate) fn alone(w: &World) -> (usize, Rgb8) {
    let s = &w.struck;
    let mut paper = Rgb8::filled(W, H, &FLAT);
    s.dyed(&mut paper);
    let mut arr = Img::<f32>::new(W, H, 3);
    for y in 0..H {
        for x in 0..W {
            let px = paper.px(x, y);
            let shade = 1.0 - 0.5 * s.shaded((x as f64 + 0.5, y as f64 + 0.5));
            let col = s.shone(x, y, [0, 1, 2].map(|c| f64::from(px[c]) * shade), false);
            for (o, c) in arr.px_mut(x, y).iter_mut().zip(col) {
                *o = c as f32;
            }
        }
    }
    under(&mut arr, w);
    for (ball, pose) in &s.poses {
        let at = w
            .balls
            .iter()
            .find(|b| b.ball == *ball)
            .map(|b| (b.at.0 / s.u, b.at.1 / s.u));
        if let Some(at) = at.filter(|_| *pose != Pose::REST) {
            disc(&mut arr, s.eye.at(at), s.eye.rp * pose.size, [128.0; 3], 1.0);
        }
    }
    over(&mut arr, w);
    let mut out = Rgb8::new(W, H, 3);
    for (o, c) in out.data.iter_mut().zip(&arr.data) {
        *o = c.round().clamp(0.0, 255.0) as u8;
    }
    let painted = [&s.paper, &s.stain, &s.light].iter().filter(|l| l.is_some()).count();
    (
        s.air.len() + s.warps.len() + s.lamps.len() + s.shines.len() + s.poses.len() + painted,
        out,
    )
}

/// What the shows have in the air under the balls, drawn over the page `arr`.
pub(crate) fn under(arr: &mut Img<f32>, w: &World) {
    pass(arr, w, |h| h < MID);
}

/// What they have over the balls.
pub(crate) fn over(arr: &mut Img<f32>, w: &World) {
    pass(arr, w, |h| h >= MID);
}

fn pass(arr: &mut Img<f32>, w: &World, takes: impl Fn(f64) -> bool) {
    let (s, room) = (&w.struck, glass_lamp(w.dim));
    for a in s.air.iter().filter(|a| takes(a.h)) {
        match a.what {
            What::Ghost(side, at, r, k) => {
                let sprite = w.d.pic.art.sprites[side.min(1)].at((r * s.eye.rp).round().max(1.0) as u32);
                stamp(arr, sprite, s.eye.at(at), k, room);
            }
            What::Bare(side, at, r, turn) => {
                let r = r * s.eye.rp;
                let away = (0.1 + 0.22 * a.h.max(0.0)) * r;
                let ins = &w.d.pic.scene.instruments[side.min(1)];
                glass::bare(arr, ins, s.eye.at(at), r, turn, (away, away), 1.0, room);
            }
            _ => a.draw(arr, &s.eye, room),
        }
    }
}

/// The RGBA picture `s` laid on `arr` with its middle on the screen point `c`, `k` strong and as lit as `room` says.
fn stamp(arr: &mut Img<f32>, s: &Img<u8>, c: (f64, f64), k: f64, room: f64) {
    if !(c.0.is_finite() && c.1.is_finite()) || c.0.abs() > 1e5 || c.1.abs() > 1e5 {
        return;
    }
    let half = (s.w / 2) as i64;
    let (x0, y0) = (c.0.floor() as i64 - half, c.1.floor() as i64 - half);
    for sy in 0..s.h {
        for sx in 0..s.w {
            let (x, y) = (x0 + sx as i64, y0 + sy as i64);
            let src = s.px(sx, sy);
            if src[3] == 0 || x < 0 || y < 0 || x >= arr.w as i64 || y >= arr.h as i64 {
                continue;
            }
            let a = (f64::from(src[3]) / 255.0 * k) as f32;
            for (o, &v) in arr.px_mut(x as usize, y as usize).iter_mut().zip(&src[..3]) {
                *o = *o * (1.0 - a) + (f64::from(v) * room) as f32 * a;
            }
        }
    }
}

/// The strikes' lights on the glass of the balls standing on the page, drawn over them in `arr`. (The white of a blow is
/// the glass's own: [`crate::page::glass`].)
pub(crate) fn on_balls(arr: &mut Img<f32>, w: &World) {
    let s = &w.struck;
    if s.lamps.is_empty() {
        return;
    }
    for (ball, stance) in w.balls.iter().zip(&w.stances) {
        let (at, r, u) = (w.d.at(ball.at.0, ball.at.1), ball.r.max(1.0), s.u);
        // (a pressed ball's glass is no circle)
        let ((along, across), (c, si)) = (stance.sides(), (cos(stance.way), sin(stance.way)));
        let far = r * along.max(across);
        let lamps: Vec<&Lamp> = (s.lamps.iter())
            .filter(|l| {
                let (dx, dy) = (l.at[0] - ball.at.0, l.at[1] - ball.at.1);
                dx * dx + dy * dy < (2.0 * l.r + u) * (2.0 * l.r + u)
            })
            .collect();
        if lamps.is_empty() {
            continue;
        }
        let Some((xa, ya, xb, yb)) = span((arr.w, arr.h), at.0 - far, at.1 - far, at.0 + far, at.1 + far) else {
            continue;
        };
        for y in ya..=yb {
            for x in xa..=xb {
                let (dx, dy) = ((x as f64 + 0.5 - at.0) / r, (y as f64 + 0.5 - at.1) / r);
                let (on, by) = ((dx * c + dy * si) / along, (dy * c - dx * si) / across);
                let (dx, dy) = (on * c - by * si, on * si + by * c);
                let d2 = dx * dx + dy * dy;
                if d2 > 1.0 {
                    continue;
                }
                let n = [dx, dy, (1.0 - d2).sqrt()];
                let q = [ball.at.0 + dx * u, ball.at.1 + dy * u, (MID + n[2]) * u];
                let px = arr.px_mut(x, y);
                for l in &lamps {
                    let v = [l.at[0] - q[0], l.at[1] - q[1], l.at[2] - q[2]];
                    let d = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
                    let near = (1.0 - 0.5 * d / l.r).max(0.0);
                    let facing = ((n[0] * v[0] + n[1] * v[1] + n[2] * v[2]) / d).max(0.0);
                    // (strongest on the rim that faces it, so the instrument in the middle keeps its colours)
                    let k = l.k * near * near * facing * (0.2 + 0.8 * d2 * d2) * ON_BALLS;
                    for (o, c) in px.iter_mut().zip(l.unit) {
                        *o += (150.0 * c * k.min(1.4)) as f32;
                    }
                }
            }
        }
    }
}
