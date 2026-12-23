//! What a show puts in the air ([`Air`]) and how it is drawn: solid things of one or more parts in one dark outline,
//! each part lit from above; bands (beams, rings, crescents of sound, ropes) with a dark rim and a white core; impact
//! stars; smoke. All of it is drawn afresh at the frame's own pixels, hard-edged, whatever the zoom.
//!
//! The camera looks straight down, so a height does not move a thing on the screen: what is high up is drawn bigger
//! ([`grow`]) and its shadow on the page lies farther out and softer ([`cast`]).
//!
//! Shows do not make these by hand: [`Fx`](super::Fx) has a verb for each.

use std::sync::Arc;

use bf_core::dmath;

use super::geom::{P, along, cos, polar, rnd, sin};
use super::plot::{self, Canvas, S, span};
use crate::bold::pale;
use crate::camera::V3;
use crate::img::Img;
use crate::ring::bayer;

/// The dark ink of every outline.
pub const INK: V3 = [21.0, 15.0, 34.0];
/// White.
pub const WHITE: V3 = [255.0, 255.0, 255.0];

/// The height of a standing ball's middle over the page, in balls. What flies lower passes under the balls, what flies
/// at it or higher over them.
pub const MID: f64 = 1.7;
/// A height that passes under the balls.
pub const LOW: f64 = 0.7;
/// A height well over the balls: where things are dropped from.
pub const HIGH: f64 = 7.0;

/// A page point with a height over the page, in balls.
pub type P3 = (f64, f64, f64);

/// `a` mixed toward `b` by `k` (0 to 1).
pub fn mix(a: V3, b: V3, k: f64) -> V3 {
    let k = k.clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

/// A colour from its hex code: `hex(0xffd63c)`.
pub const fn hex(h: u32) -> V3 {
    [((h >> 16) & 255) as f64, ((h >> 8) & 255) as f64, (h & 255) as f64]
}

/// How bright `col` is to the eye, 0 to 255.
pub fn luma(col: V3) -> f64 {
    0.299 * col[0] + 0.587 * col[1] + 0.114 * col[2]
}

/// The three heats of `col`, from its edge to its heart: deep (a yellow burns down to orange, a pale grey to slate),
/// bright, white hot. What strikes, burns or shines is drawn in them in flat steps: on a bright page a colour shows by
/// its deep edge, never by a glow.
pub fn heats(col: V3) -> [V3; 3] {
    let burnt = |g: f64| col.map(|c| 255.0 * dmath::pow((c / 255.0).clamp(0.0, 1.0), g));
    let mut deep = burnt(1.6);
    let mut g = 2.4;
    while luma(deep) > DEEP && g < 6.0 {
        deep = burnt(g);
        g += 0.8;
    }
    let k = (DEEP / luma(deep).max(1.0)).min(1.0);
    [deep.map(|c| c * k), burnt(0.5), [255.0, 252.0, 244.0]]
}

/// The brightest the deep heat of any colour is ([`luma`]): dark enough to stand on lit paper.
const DEEP: f64 = 135.0;

/// How many times its size a thing `h` over the page is drawn: the size it has at the balls' height, bigger above it.
pub fn grow(h: f64) -> f64 {
    1.0 + 0.075 * (h - MID).max(0.0)
}

/// How a frame lays the page on the screen: `rp` pixels to a ball, the page's corner at (`ox`, `oy`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Eye {
    pub(crate) rp: f64,
    pub(crate) ox: f64,
    pub(crate) oy: f64,
}

impl Eye {
    /// The screen point of the page point `p`.
    pub(crate) fn at(&self, p: P) -> S {
        (p.0 * self.rp + self.ox, p.1 * self.rp + self.oy)
    }
}

/// How a part takes the light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    /// A pale upper edge, its colour, a darker foot.
    Plain,
    /// Polished metal: a white streak along its lit side too.
    Metal,
    /// Hot: its colour with a white middle, no shade, no shadow.
    Hot,
    /// Its own colour all over, no shadow: a layer of a flame, a painted stripe.
    Flat,
}

/// A part's shape, in page points.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Form {
    /// A flat plate.
    Poly(Vec<P>),
    /// A round rod along points, its radius at the first and at the last.
    Rod(Vec<P>, f64, f64),
    /// A ball.
    Dot(P, f64),
}

/// One part of a solid thing.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Part {
    pub(crate) form: Form,
    pub(crate) col: V3,
    pub(crate) finish: Finish,
    /// How much it covers what lies behind it: 1, or less for glass.
    pub(crate) cover: f64,
}

/// A band of stuff or light along points, each with the band's half width there. A line that ends where it began is a
/// loop.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Band {
    pub(crate) pts: Arc<[(P, f64)]>,
    pub(crate) col: V3,
    /// How much of its width is white hot, 0 to 1.
    pub(crate) core: f64,
    /// Whether it has the dark outline.
    pub(crate) ink: bool,
    /// How strong it is, 0 to 1.
    pub(crate) a: f64,
}

/// A thing in the air.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Air {
    /// Its height: which side of the balls it passes, how big it is drawn, where its shadow lies.
    pub(crate) h: f64,
    /// Whether it throws a shadow.
    pub(crate) casts: bool,
    pub(crate) what: What,
}

/// The kinds of thing.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum What {
    /// A solid thing.
    Body(Vec<Part>),
    /// A band.
    Band(Band),
    /// An impact star: its middle, radius, colour, how far through its short life it is, its seed.
    Star(P, f64, V3, f64, u64),
    /// Smoke or dust: its middle, radius, colour, how far through its life it is, its seed.
    Puff(P, f64, V3, f64, u64),
    /// A side's own ball, see-through: which side's, its middle, its radius, how strong it is.
    Ghost(usize, P, f64, f64),
}

impl Air {
    /// Draws it on `img` as `eye` sees it, what does not shine by itself as lit as `room` says (1: the lamp up). (A
    /// [`What::Ghost`] is drawn by the frame, which has the balls' pictures.)
    pub(crate) fn draw(&self, img: &mut Img<f32>, eye: &Eye, room: f64) {
        match &self.what {
            What::Body(parts) => body(img, eye, parts, room),
            What::Band(b) => band(img, eye, b, grow(self.h)),
            What::Star(at, r, col, u, seed) => star(img, eye.at(*at), r * grow(self.h) * eye.rp, *col, *u, *seed),
            What::Puff(at, r, col, u, seed) => {
                puff(
                    img,
                    eye.at(*at),
                    r * grow(self.h) * eye.rp,
                    col.map(|c| c * room),
                    *u,
                    *seed,
                );
            }
            What::Ghost(..) => {}
        }
    }
}

/// The parts' numbers over a corner of the picture: 0 where there is none.
struct Ids {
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

impl Canvas for Ids {
    fn size(&self) -> (usize, usize) {
        (self.w, self.h)
    }
    fn mix(&mut self, x: usize, y: usize, _: V3, _: f64) {
        self.id[y * self.w + x] = self.now;
    }
    fn run(&mut self, y: usize, from: usize, past: usize, _: V3, _: f64) {
        self.id[y * self.w + from..y * self.w + past].fill(self.now);
    }
}

/// The least a rod's or a ball's radius is on the screen, pixels.
const LEAST_R: f64 = 0.8;
/// How far in from a thing's edge, in pixels, its light and its shade reach at most.
const EDGE: f64 = 14.0;

/// A part on the screen: its points, its radii and how thick it is across, pixels.
struct Flat {
    pts: Vec<S>,
    r: (f64, f64),
    thick: f64,
}

impl Flat {
    fn of(form: &Form, eye: &Eye) -> Flat {
        let size = |r: f64| (r * eye.rp).max(LEAST_R);
        match form {
            Form::Poly(pts) => {
                let pts: Vec<S> = pts.iter().map(|&p| eye.at(p)).collect();
                let (area, round) = (pts.iter().zip(pts.iter().cycle().skip(1))).fold((0.0, 0.0), |s, (a, b)| {
                    let (dx, dy) = (a.0 - b.0, a.1 - b.1);
                    (s.0 + a.0 * b.1 - b.0 * a.1, s.1 + (dx * dx + dy * dy).sqrt())
                });
                Flat {
                    pts,
                    r: (0.0, 0.0),
                    // (the width of a long strip of this area)
                    thick: (area.abs() / round.max(1e-6)).max(1.0) * 1.3,
                }
            }
            Form::Rod(pts, r0, r1) => {
                let r = (size(*r0), size(*r1));
                Flat {
                    pts: pts.iter().map(|&p| eye.at(p)).collect(),
                    r,
                    thick: r.0 + r.1,
                }
            }
            Form::Dot(p, r) => Flat {
                pts: vec![eye.at(*p)],
                r: (size(*r), size(*r)),
                thick: 2.0 * size(*r),
            },
        }
    }
}

/// A solid thing: its parts drawn one over the other into a map of numbers, then each pixel toned by how far it lies
/// from its part's upper and lower edge, inside one dark outline. Its glass is laid over the rest of it.
fn body(img: &mut Img<f32>, eye: &Eye, parts: &[Part], room: f64) {
    let solid: Vec<&Part> = parts.iter().filter(|p| p.cover >= 1.0).collect();
    toned(img, eye, &solid, room);
    for p in parts.iter().filter(|p| p.cover < 1.0) {
        toned(img, eye, &[p], room);
    }
}

fn toned(img: &mut Img<f32>, eye: &Eye, parts: &[&Part], room: f64) {
    let flats: Vec<Flat> = parts.iter().map(|p| Flat::of(&p.form, eye)).collect();
    let mut b = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for f in &flats {
        let r = f.r.0.max(f.r.1) + 3.0;
        for p in &f.pts {
            b = (b.0.min(p.0 - r), b.1.min(p.1 - r), b.2.max(p.0 + r), b.3.max(p.1 + r));
        }
    }
    if ![b.0, b.1, b.2, b.3].iter().all(|v| v.is_finite()) {
        return;
    }
    // (a little past the picture on every side, so an edge of the picture is no edge of the thing)
    let (x0, y0) = (b.0.floor().max(-8.0), b.1.floor().max(-8.0));
    let (x1, y1) = (b.2.ceil().min(img.w as f64 + 8.0), b.3.ceil().min(img.h as f64 + 8.0));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut ids = Ids {
        w,
        h,
        id: vec![0; w * h],
        now: 0,
    };
    // (a thing of more parts than there are numbers for keeps its last ones: they lie on top)
    let skip = parts.len().saturating_sub(254);
    let (parts, flats) = (&parts[skip..], &flats[skip..]);
    for (i, (part, f)) in parts.iter().zip(flats).enumerate() {
        ids.now = i as u8 + 1;
        let pts: Vec<S> = f.pts.iter().map(|p| (p.0 - x0, p.1 - y0)).collect();
        match part.form {
            Form::Poly(_) => plot::poly(&mut ids, &pts, INK, 1.0),
            Form::Dot(..) => plot::disc(&mut ids, pts[0], f.r.0, INK, 1.0),
            Form::Rod(..) => rod(&mut ids, &pts, f.r, INK, 1.0),
        }
    }
    let cover = parts.first().map_or(1.0, |p| p.cover);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let (ix, iy) = (x0 as i32 + x, y0 as i32 + y);
            if ix < 0 || iy < 0 || ix as usize >= img.w || iy as usize >= img.h {
                continue;
            }
            let id = ids.at(x, y);
            if id == 0 {
                let edge = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|d| ids.at(x + d.0, y + d.1) != 0);
                if edge {
                    img.mix(ix as usize, iy as usize, INK, 0.35 + 0.65 * cover);
                }
                continue;
            }
            let (part, f) = (&parts[id as usize - 1], &flats[id as usize - 1]);
            let same = |dx: i32, dy: i32| ids.at(x + dx, y + dy) == id;
            // how far down from its upper edge and up from its lower one, as far as it matters (a big thing's light and
            // shade stay inside that, or it would be all light or all shade)
            let reach = (f.thick * 0.5).ceil().clamp(1.0, EDGE) as i32;
            let far = |sign: i32| (1..=reach).find(|d| !same(0, d * sign)).unwrap_or(reach + 1);
            let (top, foot) = (far(-1), far(1));
            let lit = (f.thick * 0.16).round().clamp(1.0, 0.6 * EDGE) as i32;
            let dark = (f.thick * 0.26).round().clamp(1.0, EDGE) as i32;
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
            let tone = match part.finish {
                Finish::Plain | Finish::Metal => tone.map(|c| c * room),
                Finish::Hot | Finish::Flat => tone,
            };
            // (glass is clearer in its middle than at its edges)
            let a = if cover < 1.0 && top > lit && foot > dark {
                0.7 * cover
            } else {
                cover
            };
            img.mix(ix as usize, iy as usize, tone, a);
        }
    }
}

/// A rod through `pts`, its radius `r.0` at the first and `r.1` at the last.
fn rod(s: &mut impl Canvas, pts: &[S], r: (f64, f64), col: V3, a: f64) {
    let n = (pts.len().max(2) - 1) as f64;
    for (j, q) in pts.windows(2).enumerate() {
        let at = |k: f64| r.0 + (r.1 - r.0) * k / n;
        plot::taper(s, (q[0], at(j as f64)), (q[1], at(j as f64 + 1.0)), col, a);
    }
    if let [p] = pts {
        plot::disc(s, *p, r.0, col, a);
    }
}

/// The band `b`, its width `k` times its own: each pixel by how far it lies from the middle line, whichever stretch of
/// it is nearest, so it has no seams.
fn band(img: &mut Img<f32>, eye: &Eye, b: &Band, k: f64) {
    if b.a <= 0.0 || b.pts.len() < 2 {
        return;
    }
    let pts: Vec<(S, f64)> = (b.pts.iter())
        .map(|&(p, w)| (eye.at(p), if w > 0.0 { (w * k * eye.rp).max(0.5) } else { 0.0 }))
        .collect();
    let rim = if b.ink { 1.0 } else { 0.0 };
    let (mut lo, mut hi) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
    for &((x, y), w) in &pts {
        let r = w + rim + 1.0;
        lo = (lo.0.min(x - r), lo.1.min(y - r));
        hi = (hi.0.max(x + r), hi.1.max(y + r));
    }
    let Some((xa, ya, xb, yb)) = span((img.w, img.h), lo.0, lo.1, hi.0, hi.1) else {
        return;
    };
    let (w, h) = (xb - xa + 1, yb - ya + 1);
    // each pixel's nearest stretch: how far past its edge it lies, how far from its middle line on which side, and how
    // wide the band is there
    let mut near: Vec<(f32, f32, f32)> = vec![(f32::INFINITY, 0.0, 0.0); w * h];
    for q in pts.windows(2) {
        let ((p0, h0), (p1, h1)) = (q[0], q[1]);
        let (vx, vy) = (p1.0 - p0.0, p1.1 - p0.1);
        let len2 = vx * vx + vy * vy;
        let r = h0.max(h1) + rim + 1.0;
        let Some((sa, ta, sb, tb)) = span(
            (img.w, img.h),
            p0.0.min(p1.0) - r,
            p0.1.min(p1.1) - r,
            p0.0.max(p1.0) + r,
            p0.1.max(p1.1) + r,
        ) else {
            continue;
        };
        // (a stretch's thick end may reach past the box about the points' own widths)
        let (sa, ta, sb, tb) = (sa.max(xa), ta.max(ya), sb.min(xb), tb.min(yb));
        // the side of the line that looks up
        let up = if vx >= 0.0 { 1.0 } else { -1.0 };
        for y in ta..=tb {
            for x in sa..=sb {
                let (dx, dy) = (x as f64 + 0.5 - p0.0, y as f64 + 0.5 - p0.1);
                let u = if len2 > 1e-12 {
                    ((dx * vx + dy * vy) / len2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let (ex, ey) = (dx - u * vx, dy - u * vy);
                let d = (ex * ex + ey * ey).sqrt();
                let half = h0 + (h1 - h0) * u;
                let e = (d - half) as f32;
                let spot = &mut near[(y - ya) * w + x - xa];
                if e < spot.0 {
                    let above = (dy * vx - dx * vy) * up < 0.0;
                    *spot = (e, if above { -d } else { d } as f32, half as f32);
                }
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            let (e, side, half) = near[y * w + x];
            if f64::from(e) > rim || half <= 0.0 {
                continue;
            }
            let (d, half) = (f64::from(side.abs()), f64::from(half));
            let col = if e > 0.0 {
                INK
            } else if d <= half * b.core {
                WHITE
            } else if !b.ink {
                b.col
            } else if side < 0.0 {
                if half - d < 1.0 {
                    pale(b.col)
                } else {
                    mix(b.col, WHITE, 0.25)
                }
            } else if half >= 2.0 {
                mix(b.col, INK, 0.3)
            } else {
                b.col
            };
            img.mix(xa + x, ya + y, col, b.a);
        }
    }
}

/// How far through its life a star has grown to its full size, and how far through it breaks up into flying rays.
const STAR: (f64, f64) = (0.18, 0.53);

/// An impact star `r` pixels in radius, `u` through its life, in the three heats of its colour inside a thick outline:
/// first small and full, then whole with longer, thinner spikes, then only its rays flying out.
fn star(img: &mut Img<f32>, c: S, r: f64, col: V3, u: f64, seed: u64) {
    if !(0.0..1.0).contains(&u) || r.is_nan() || r < 1.0 {
        return;
    }
    let [deep, bright, hot] = heats(col);
    let n = if r < 26.0 {
        7
    } else if r < 44.0 {
        9
    } else {
        12
    };
    let spiky = |n: usize, r: f64, inner: f64, turn: f64| -> Vec<S> {
        (0..2 * n)
            .map(|i| {
                let one = i as u64;
                let long = if i % 2 == 0 {
                    0.74 + 0.36 * rnd(seed, 40 + one)
                } else {
                    inner
                };
                let an = turn + (i as f64 + 0.4 * (rnd(seed, 10 + one) - 0.5)) * dmath::PI / n as f64;
                polar(c, an, r * long)
            })
            .collect()
    };
    let layered = |img: &mut Img<f32>, n: usize, r: f64, inner: f64, turn: f64| {
        let whole = spiky(n, r, inner, turn);
        for (p, q) in whole.iter().zip(whole.iter().cycle().skip(1)) {
            plot::line(img, *p, *q, 3.4, INK, 1.0);
        }
        for (k, col) in [(1.0, deep), (0.77, bright), (0.56, hot)] {
            let pts: Vec<S> = (whole.iter())
                .map(|p| (c.0 + (p.0 - c.0) * k, c.1 + (p.1 - c.1) * k))
                .collect();
            plot::poly(img, &pts, col, 1.0);
        }
    };
    let turn = rnd(seed, 1) * dmath::TAU;
    if u < STAR.0 {
        layered(img, n, 0.82 * r, 0.50, turn);
        return;
    }
    if u < STAR.1 {
        layered(img, n, r, 0.39, turn + 0.17);
        return;
    }
    // what is left of it flies out in pieces, each a sliver in the same three heats
    let v = (u - STAR.1) / (1.0 - STAR.1);
    for i in 0..n {
        let one = i as u64;
        let an = turn + (i as f64 + 0.5 * (rnd(seed, 60 + one) - 0.5)) * dmath::TAU / n as f64;
        let long = 0.75 + 0.45 * rnd(seed, 70 + one);
        let (r0, r1) = (
            r * (0.58 + 0.72 * v),
            r * (0.58 + 0.72 * v + 0.66 * long * (1.0 - 0.45 * v)),
        );
        let wide = (0.085 * r * (1.0 - 0.6 * v)).max(1.0);
        let sliver = |k: f64| -> [S; 4] {
            let mid = 0.5 * (r0 + r1);
            let (a, b) = (mid - (mid - r0) * k, mid + (r1 - mid) * k);
            let at = polar(c, an, r0 + 0.42 * (r1 - r0));
            let side = (
                cos(an + dmath::PI / 2.0) * wide * k,
                sin(an + dmath::PI / 2.0) * wide * k,
            );
            [
                polar(c, an, a),
                (at.0 + side.0, at.1 + side.1),
                polar(c, an, b),
                (at.0 - side.0, at.1 - side.1),
            ]
        };
        let whole = sliver(1.0);
        for (p, q) in whole.iter().zip(whole.iter().cycle().skip(1)) {
            plot::line(img, *p, *q, 2.4, INK, 1.0);
        }
        plot::poly(img, &whole, deep, 1.0);
        plot::poly(img, &sliver(0.72), bright, 1.0);
        plot::poly(img, &sliver(0.42), hot, 1.0);
    }
    if v < 0.5 {
        layered(img, 8, 0.40 * r, 0.55, turn);
    }
}

/// The warm dark of a puff's outline.
const SOOT: V3 = hex(0x4a332a);

/// Smoke or dust: a few round lobes that swell and drift apart, each lit from above and dark at its rim, thinning out
/// through the ordered dither.
fn puff(img: &mut Img<f32>, c: S, r: f64, col: V3, u: f64, seed: u64) {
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
                c.0 + cos(a) * out,
                c.1 + sin(a) * out * 0.8,
                (r * swell * (0.42 + 0.25 * rnd(seed, 30 + i))).max(1.0),
            )
        })
        .collect();
    let (light, dark, rim) = (mix(col, WHITE, 0.45), mix(col, INK, 0.22), mix(col, SOOT, 0.72));
    let reach = 1.6 * r + 2.0;
    let Some((xa, ya, xb, yb)) = span((img.w, img.h), c.0 - reach, c.1 - reach, c.0 + reach, c.1 + reach) else {
        return;
    };
    for y in ya..=yb {
        for x in xa..=xb {
            let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
            // the lobe this pixel is deepest in: how many pixels in from its rim, and how far down it
            let (mut deep, mut down) = (f64::NEG_INFINITY, 0.0);
            for &(lx, ly, lr) in &lobes {
                let (dx, dy) = (px - lx, py - ly);
                let d = lr - (dx * dx + dy * dy).sqrt();
                if d > deep {
                    (deep, down) = (d, dy / lr);
                }
            }
            if deep <= 0.0 {
                continue;
            }
            // thinning in steps, the dither between them
            let cover = (thin * 1.25).min(1.0);
            let cover = (cover * 4.0 + bayer(x, y) * 0.9).floor().min(4.0) / 4.0;
            let tone = if deep < 1.4 {
                rim
            } else if down < -0.25 {
                light
            } else if down > 0.35 {
                dark
            } else {
                col
            };
            img.mix(x, y, tone, 0.92 * cover);
        }
    }
}

/// How dark the page is under what flies over it, a screen pixel at a time.
pub(crate) struct Shade {
    dark: Img<u8>,
}

impl Shade {
    pub(crate) fn new(w: usize, h: usize) -> Shade {
        Shade {
            dark: Img::new(w, h, 1),
        }
    }

    /// How dark it is at the screen point (`x`, `y`), 0 to 1.
    pub(crate) fn at(&self, x: f64, y: f64) -> f64 {
        if x < 0.0 || y < 0.0 || x >= self.dark.w as f64 || y >= self.dark.h as f64 {
            return 0.0;
        }
        f64::from(self.dark.px(x as usize, y as usize)[0]) / 255.0
    }
}

impl Canvas for Shade {
    fn size(&self) -> (usize, usize) {
        (self.dark.w, self.dark.h)
    }
    // (where two meet the darker one counts: the parts of a thing cast one shadow)
    fn mix(&mut self, x: usize, y: usize, _: V3, a: f64) {
        let v = &mut self.dark.px_mut(x, y)[0];
        *v = (*v).max((a * 255.0) as u8);
    }
    fn run(&mut self, y: usize, from: usize, past: usize, _: V3, a: f64) {
        let a = (a * 255.0) as u8;
        for v in &mut self.dark.row_mut(y)[from..past] {
            *v = (*v).max(a);
        }
    }
}

/// How dark the shadow of a thing right on the page is, and how high over it a thing casts none.
const SHADOW: (f64, f64) = (0.72, 13.0);
/// How far out from under a thing its shadow lies for each ball of its height, and the farthest it goes.
const THROW: (f64, f64) = (0.17, 1.1);

/// Casts the shadow of `air` on `shade`, away from the lamp (`from` it, a page point under the lamp): the higher the
/// thing, the farther out, the softer and the fainter. What is hot and what is only light casts none.
pub(crate) fn cast(shade: &mut Shade, eye: &Eye, air: &Air, from: P) {
    if !air.casts {
        return;
    }
    let h = air.h.max(0.0);
    let dark = SHADOW.0 * (1.0 - h / SHADOW.1).max(0.15);
    let soft = (0.05 + 0.055 * h) * eye.rp;
    let out = (THROW.0 * h).min(THROW.1) * eye.rp;
    let lamp = eye.at(from);
    let moved = |p: S| {
        let (dx, dy) = (p.0 - lamp.0, p.1 - lamp.1);
        let l = (dx * dx + dy * dy).sqrt().max(1e-6);
        (dx / l * out, dy / l * out)
    };
    let steps = [(soft, 0.35 * dark), (0.5 * soft, 0.7 * dark), (0.0, dark)];
    match &air.what {
        What::Body(parts) => {
            for part in parts.iter().filter(|p| !matches!(p.finish, Finish::Hot | Finish::Flat)) {
                let f = Flat::of(&part.form, eye);
                let Some(&first) = f.pts.first() else { continue };
                let m = moved(first);
                let pts: Vec<S> = f.pts.iter().map(|p| (p.0 + m.0, p.1 + m.1)).collect();
                for (grown, a) in steps.map(|(g, a)| (g, a * part.cover)) {
                    match part.form {
                        Form::Poly(_) => {
                            if grown > 0.0 {
                                for (p, q) in pts.iter().zip(pts.iter().cycle().skip(1)) {
                                    plot::line(shade, *p, *q, 2.0 * grown, INK, a);
                                }
                            }
                            plot::poly(shade, &pts, INK, a);
                        }
                        Form::Rod(..) => rod(shade, &pts, (f.r.0 + grown, f.r.1 + grown), INK, a),
                        Form::Dot(..) => plot::disc(shade, pts[0], f.r.0 + grown, INK, a),
                    }
                }
            }
        }
        What::Band(b) => {
            for (grown, a) in steps.map(|(g, a)| (g, a * b.a)) {
                for q in b.pts.windows(2) {
                    let (p0, p1) = (eye.at(q[0].0), eye.at(q[1].0));
                    let m = moved(p0);
                    let at = |p: S, w: f64| ((p.0 + m.0, p.1 + m.1), w * eye.rp + grown);
                    plot::taper(shade, at(p0, q[0].1), at(p1, q[1].1), INK, a);
                }
            }
        }
        What::Ghost(_, at, r, a) => {
            let c = eye.at(*at);
            let m = moved(c);
            for (grown, k) in steps {
                plot::disc(shade, (c.0 + m.0, c.1 + m.1), r * eye.rp + grown, INK, k * a);
            }
        }
        What::Star(..) | What::Puff(..) => {}
    }
}

/// A band's points in a straight line from `p` to `q`, `n` stretches, its half width running from `w0` to `w1`.
pub(super) fn straight(p: P, q: P, n: u32, w0: f64, w1: f64) -> Arc<[(P, f64)]> {
    (0..=n.max(1))
        .map(|i| {
            let u = f64::from(i) / f64::from(n.max(1));
            (along(p, q, u), w0 + (w1 - w0) * u)
        })
        .collect()
}
