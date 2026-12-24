//! The stage's top as a picture ([`Sheet`]): one texel to a floor unit, painted flat with [`Pen`]s in floor units (the
//! boards once, then each frame's marks and rings) and laid on the kit's surface with its perspective by
//! [`Sheet::fill`]. A sheet has three layers: the colour the stage's light falls on ([`Sheet::paint`]), light of its
//! own ([`Sheet::light`]) and gloss ([`Sheet::gloss`]). Drawn straight on the sheet ([`Sheet::own`]) a shape takes both
//! a colour and most of that colour as light: what reads as itself whatever light is on it.

use std::sync::Arc;

use bf_core::dmath;

use super::geo::{Edge, Geo};
use super::pen::{Pen, View, hex, mix};
use super::runs;
use crate::bold::px::{Surface, rnd};
use crate::boxlook::{SurfaceOut, SurfacePx};
use crate::camera::V3;
use crate::img::{Img, Rgb8};

/// The stage boards' colour: graphite with some plum in it.
const BOARD: V3 = [72.0, 66.0, 108.0];
/// The seams between boards, squares and panels.
const SEAM: V3 = [30.0, 25.0, 42.0];
/// The hazard stripes along the open edges: amber on graphite.
const AMBER: V3 = hex(0xb9802a);
const GRAPHITE: V3 = [32.0, 28.0, 38.0];
/// The bridges' steel.
const STEEL: V3 = [96.0, 98.0, 124.0];
/// How deep one board is, floor units.
const PLANK: f64 = 25.0;
/// The rim's light strip and the hazard stripe inside it: how wide each is, floor units.
pub(super) const RIM: f64 = 5.0;
const HAZARD: f64 = 9.0;
/// A stripe's width along the band, and from one stripe to the next.
const STRIPE: f64 = 9.0;
const STRIPES: f64 = 20.0;
/// How far in from an open edge the bare boards start.
pub(super) const EDGE: f64 = RIM + HAZARD;
/// How much of its colour a shape drawn on the sheet itself gives off as light, and how much stays to be lit.
const OWN: (f64, f64) = (0.72, 0.4);
/// What the boards' mean lightness is in the grain layer.
const GRAIN: f64 = 128.0;
/// The gloss layer's exponents are held in steps of this.
const EXP_STEP: f64 = 2.0;
/// A screen pixel's reach down the floor against its reach across, at the 45 degree camera.
const TALL: f64 = 1.42;

/// The stage's top: see the module.
#[derive(Clone, Debug, PartialEq)]
pub struct Sheet {
    alb: Rgb8,
    light: Rgb8,
    /// Gloss (0 to 1 as a byte) and its exponent (in steps of 2).
    gloss: Img<u8>,
    /// How light each texel of the bare boards is beside their mean ([`GRAIN`] is as light): what is lit with
    /// [`Sheet::lit`] keeps it.
    grain: Arc<[u8]>,
    /// Whether the pen out now keeps it.
    grained: bool,
    /// The squares open now, by their back-left corners, floor units, which the floor's marks set: what is thrown falls
    /// into them.
    pub open: Vec<(f64, f64)>,
}

impl Sheet {
    /// The bare boards of the stage `geo`: its floor, its bridges' steel decks, and along every open edge the hazard
    /// stripes and the rim the light strip lies on. (Under its gaps the sheet has boards too; no surface shows them.)
    pub fn boards(geo: &Geo) -> Sheet {
        let (side, deep) = (geo.side() as usize, geo.depth() as usize);
        let mut sheet = Sheet {
            alb: Img::new(side, deep, 3),
            light: Img::new(side, deep, 3),
            gloss: Img::filled(side, deep, &[46, 11]),
            grain: Arc::default(),
            grained: false,
            open: Vec::new(),
        };
        // the planks' tones even out over each square, so only its own shade tells it from its neighbours
        let (n, sq) = (usize::from(geo.n), Geo::SQ as usize);
        let mut mean = vec![0.0; n * usize::from(geo.rows)];
        for y in (0..deep).step_by(4) {
            for x in (0..side).step_by(4) {
                mean[y / sq * n + x / sq] += tone(x as f64 + 0.5, y as f64 + 0.5) * 16.0 / (Geo::SQ * Geo::SQ);
            }
        }
        // the squares at an open edge are a little warmer
        let first = (geo.x0 / Geo::SQ) as i32;
        let ends = |c: i32, r: i32| !(geo.on(c - 1, r) && geo.on(c + 1, r) && geo.on(c, r + 1));
        let warm: Vec<bool> = (0..mean.len() as i32)
            .map(|i| ends(i % n as i32 - first, i / n as i32))
            .collect();
        for y in 0..deep {
            for x in 0..side {
                let i = y / sq * n + x / sq;
                let col = board(x as f64 + 0.5, y as f64 + 0.5, 1.0 / mean[i], warm[i]);
                sheet.alb.px_mut(x, y).copy_from_slice(&col.map(|c| c as u8));
            }
        }
        for i in 0..=geo.n.max(geo.rows) {
            let p = f64::from(i) * Geo::SQ;
            let mut pen = sheet.paint();
            // the squares' lines, a lighter edge on the far side as a joint in the deck catches the light
            pen.rect(p + 1.5, 0.0, 1.0, geo.depth(), mix(BOARD, [255.0; 3], 0.16), 0.5);
            pen.rect(0.0, p + 1.5, geo.side(), 1.0, mix(BOARD, [255.0; 3], 0.16), 0.5);
            pen.rect(p - 1.5, 0.0, 3.0, geo.depth(), SEAM, 1.0);
            pen.rect(0.0, p - 1.5, geo.side(), 3.0, SEAM, 1.0);
        }
        for (c, r) in geo.squares().filter(|&(c, r)| geo.is_bridge(c, r)) {
            let (x, y, ..) = geo.sq_rect(f64::from(c), f64::from(r), 0.0);
            sheet.grating(x, y);
        }
        let (edges, nooks) = (geo.edges(), geo.nooks());
        for e in edges.iter().filter(|e| !e.bridge) {
            sheet.hazard(e);
        }
        // (in an inner corner the two bands' stripes meet on graphite)
        let square = |((x, y), (dx, dy)): ((f64, f64), (f64, f64)), s: f64| {
            (x + s * (dx - 1.0) / 2.0, y + s * (dy - 1.0) / 2.0, s, s)
        };
        for &nook in &nooks {
            let (x, y, w, h) = square(nook, EDGE);
            sheet.paint().rect(x, y, w, h, GRAPHITE, 1.0);
        }
        let rims = edges.iter().map(|e| e.band(0.0, RIM));
        for (x, y, dx, dy) in rims.chain(nooks.iter().map(|&n| square(n, RIM))) {
            sheet.paint().rect(x, y, dx, dy, [20.0, 30.0, 34.0], 1.0);
            let far = [(x, y), (x + dx, y), (x + dx, y + dy), (x, y + dy)];
            sheet.gloss(&far, 0.0, 32.0);
        }
        let bright = |c: V3| c[0] + c[1] + c[2];
        let grain = |p: &[u8]| (bright([p[0], p[1], p[2]].map(f64::from)) / bright(BOARD) * GRAIN).min(255.0) as u8;
        sheet.grain = sheet.alb.data.chunks(3).map(grain).collect();
        sheet
    }

    /// A bridge's square at `(x, y)`: a steel grating, its bars along the way over and cross bars on them.
    fn grating(&mut self, x: f64, y: f64) {
        let (dark, light) = (|k: f64| mix(STEEL, [0.0; 3], k), |k: f64| mix(STEEL, [255.0; 3], k));
        let sq = Geo::SQ;
        let mut pen = self.paint();
        pen.rect(x, y, sq, sq, dark(0.52), 1.0);
        for i in 0..10 {
            let at = x + 10.0 * f64::from(i) + 2.0;
            pen.rect(at, y, 6.0, sq, dark(0.18), 1.0);
            pen.rect(at, y, 2.0, sq, light(0.22), 1.0);
        }
        for i in 0..4 {
            let at = y + 25.0 * f64::from(i) + 10.0;
            pen.rect(x, at, sq, 5.0, dark(0.10), 1.0);
            pen.rect(x, at, sq, 1.5, light(0.3), 1.0);
        }
        pen.rect(x, y - 1.5, sq, 3.0, SEAM, 1.0);
        pen.rect(x, y + sq - 1.5, sq, 3.0, SEAM, 1.0);
    }

    /// The hazard stripes along edge `e`: leaning amber ones on graphite, matte.
    fn hazard(&mut self, e: &Edge) {
        let (x, y, dx, dy) = e.band(RIM, HAZARD);
        let mut pen = self.paint();
        pen.rect(x, y, dx, dy, GRAPHITE, 1.0);
        for i in 0..(dx.max(dy) / STRIPES) as u32 {
            // (a stripe leans one band's width along the band, so the last one still ends on it)
            let a = STRIPES * f64::from(i);
            let b = a + STRIPE;
            let pts = if dx > dy {
                [(x + a, y), (x + b, y), (x + b + dy, y + dy), (x + a + dy, y + dy)]
            } else {
                [(x, y + a), (x, y + b), (x + dx, y + b + dx), (x + dx, y + a + dx)]
            };
            pen.poly(&pts, AMBER, 1.0);
        }
    }

    /// A sheet with nothing on it, black and matte, for the tests that look at what is drawn alone.
    #[cfg(test)]
    pub(super) fn black(geo: &Geo) -> Sheet {
        let (side, deep) = (geo.side() as usize, geo.depth() as usize);
        Sheet {
            alb: Img::new(side, deep, 3),
            light: Img::new(side, deep, 3),
            gloss: Img::filled(side, deep, &[0, 11]),
            grain: vec![GRAIN as u8; side * deep].into(),
            grained: false,
            open: Vec::new(),
        }
    }

    /// What texel `(x, y)` shows by its colour and its light together, as a shape drawn with [`Sheet::own`] gave it.
    #[cfg(test)]
    pub(super) fn shown(&self, x: usize, y: usize) -> [u8; 3] {
        let (a, l) = (self.alb.px(x, y), self.light.px(x, y));
        std::array::from_fn(|c| {
            ((f64::from(a[c]) + f64::from(l[c])) / (OWN.0 + OWN.1))
                .round()
                .min(255.0) as u8
        })
    }

    /// The page the pens draw on: floor units are the sheet's texels.
    fn page(&self) -> View {
        let (w, h) = (self.alb.w as f64, self.alb.h as f64);
        View {
            cx: w / 2.0,
            cy: h / 2.0,
            z: 1.0,
            w,
            h,
        }
    }

    /// A pen on the colour the light falls on.
    pub fn paint(&mut self) -> Pen<'_> {
        let v = self.page();
        Pen::new(&mut self.alb, v)
    }

    /// A pen that adds light of the floor's own.
    pub fn light(&mut self) -> Pen<'_> {
        let v = self.page();
        Pen::light(&mut self.light, v)
    }

    /// Takes away `k` (0 to 1) of the floor's own light on the ring of radius `r`, `w` wide, round floor point `at`: what
    /// is lit there next shows in its own colour.
    pub fn unlit_ring(&mut self, at: (f64, f64), r: f64, w: f64, k: f64) {
        let v = self.page();
        Pen::new(&mut self.light, v).ring(at, r, w, [0.0; 3], k);
    }

    /// A pen whose shapes show in their own colour under any light: each covers what is there and gives off most of
    /// its colour as light; what it adds as light is added to the light.
    pub fn own(&mut self) -> Pen<'_> {
        let v = self.page();
        self.grained = false;
        Pen::new(self, v)
    }

    /// A pen for light that lies on the boards: as [`Sheet::own`], but their seams and their grain stay in what it
    /// colours.
    pub fn lit(&mut self) -> Pen<'_> {
        let v = self.page();
        self.grained = true;
        Pen::new(self, v)
    }

    /// Darkens the boards, their colour and their own light, by `dark` (a texel of 255 takes all of it), which has nothing
    /// outside the texels from `from` to `to`.
    pub(super) fn shade(&mut self, dark: &Img<u8>, from: (i32, i32), to: (i32, i32)) {
        // (what each value becomes under each darkness there is: the same as [`Surface::dim`], looked up)
        let mut under: Vec<Option<Box<[u8; 256]>>> = vec![None; 256];
        for y in from.1..=to.1 {
            for x in from.0..=to.0 {
                let (x, y) = (x as usize, y as usize);
                let d = dark.px(x, y)[0];
                if d == 0 {
                    continue;
                }
                let table = under[usize::from(d)].get_or_insert_with(|| {
                    let k = 1.0 - f64::from(d) / 255.0;
                    Box::new(std::array::from_fn(|v| (v as f64 * k).clamp(0.0, 255.0) as u8))
                });
                for img in [&mut self.alb, &mut self.light] {
                    for v in img.px_mut(x, y) {
                        *v = table[usize::from(*v)];
                    }
                }
            }
        }
    }

    /// Gives the polygon `pts` (floor points) gloss `spec` (0 to 1) with highlight `exponent`.
    pub fn gloss(&mut self, pts: &[(f64, f64)], spec: f64, exponent: f64) {
        struct Set<'a>(&'a mut Img<u8>, [u8; 2]);
        impl Surface for Set<'_> {
            fn size(&self) -> (usize, usize) {
                (self.0.w, self.0.h)
            }
            fn mix(&mut self, x: i32, y: i32, _: V3, _: f64) {
                if x >= 0 && y >= 0 && (x as usize) < self.0.w && (y as usize) < self.0.h {
                    self.0.px_mut(x as usize, y as usize).copy_from_slice(&self.1);
                }
            }
            fn add(&mut self, _: i32, _: i32, _: V3, _: f64) {}
            fn dim(&mut self, _: i32, _: i32, _: f64) {}
            fn grey(&mut self, _: i32, _: i32, _: f64) {}
        }
        let as_byte = |v: f64| v.round().clamp(0.0, 255.0) as u8;
        let set = [as_byte(spec * 255.0), as_byte(exponent / EXP_STEP)];
        runs::poly(&mut Set(&mut self.gloss, set), pts, [0.0; 3], 1.0);
    }

    /// Puts the round of radius `r` at floor point `at` back as `from` has it, but matte: a fighter stands there in its
    /// ring, and what a strike painted or lit under it is taken off before the ring is drawn, and no light glints on it.
    pub(super) fn put_back(&mut self, from: &Sheet, at: (f64, f64), r: f64) {
        self.copy(from, (at.0 - r, at.1 - r), (at.0 + r, at.1 + r), |x, y| {
            let (dx, dy) = (x - at.0, y - at.1);
            dx * dx + dy * dy <= r * r
        });
        let rim: [(f64, f64); 32] = std::array::from_fn(|i| {
            let a = dmath::TAU * i as f64 / 32.0;
            (at.0 + r * dmath::cos(a), at.1 + r * dmath::sin(a))
        });
        self.gloss(&rim, 0.0, EXP_STEP);
    }

    /// Puts the floor square whose corner is `(x, y)` back as `from` has it: nothing lies on a hole.
    pub(super) fn put_back_square(&mut self, from: &Sheet, (x, y): (f64, f64)) {
        self.copy(from, (x, y), (x + Geo::SQ, y + Geo::SQ), |_, _| true);
    }

    /// Copies the texels of `from` between the floor points `a` and `b` whose middles `which` takes.
    fn copy(&mut self, from: &Sheet, a: (f64, f64), b: (f64, f64), which: impl Fn(f64, f64) -> bool) {
        let to = |v: f64, n: usize| v.clamp(0.0, n as f64) as usize;
        for y in to(a.1.floor(), self.alb.h)..to(b.1.ceil(), self.alb.h) {
            for x in to(a.0.floor(), self.alb.w)..to(b.0.ceil(), self.alb.w) {
                if which(x as f64 + 0.5, y as f64 + 0.5) {
                    self.alb.px_mut(x, y).copy_from_slice(from.alb.px(x, y));
                    self.light.px_mut(x, y).copy_from_slice(from.light.px(x, y));
                    self.gloss.px_mut(x, y).copy_from_slice(from.gloss.px(x, y));
                }
            }
        }
    }

    /// The mean light round floor point `p`, over a box `d` wide.
    #[cfg(test)]
    pub(super) fn light_at(&self, p: (f64, f64), d: f64) -> V3 {
        self.mean(p.0, p.1, d, d).1
    }

    /// Lays the sheet on the stage's surface: each screen pixel takes the mean of the texels under it. The camera is never
    /// turned, so a row of the screen lies along the sheet's rows: the rows of texels under it are added up once for all its
    /// pixels, and each pixel adds up the columns under it.
    pub fn fill(&self, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>) {
        let n = px.x.len();
        let mut wide = 2.0;
        let mut rows = Rows::default();
        let mut from = 0;
        while from < n {
            let mut past = from + 1;
            while past < n && px.sy[past] == px.sy[from] {
                past += 1;
            }
            // the pixel's width on the floor: how far its neighbour on the row lies
            if past > from + 1 {
                wide = (px.x[past - 1] - px.x[from]) / (px.sx[past - 1] - px.sx[from]) as f64;
            }
            let cols = (px.x[from] - wide, px.x[past - 1] + wide);
            self.add_rows(&mut rows, span(px.y[from], wide * TALL, self.alb.h), cols);
            for j in from..past {
                let (alb, light, gloss) = rows.mean(span(px.x[j], wide, self.alb.w));
                out.alb[j] = alb;
                out.emit[j] = light;
                out.spec[j] = gloss.0;
                out.exponent[j] = gloss.1;
            }
            from = past;
        }
    }

    /// [`Sheet::fill`] for a stage that is tipped or turned: each pixel by itself, the mean of the box round its middle.
    pub(super) fn fill_moved(&self, px: &SurfacePx<'_>, out: &mut SurfaceOut<'_>, wide: f64) {
        let (w, h) = (self.alb.w, self.alb.h);
        for j in 0..px.x.len() {
            let (x0, x1) = span(px.x[j], wide, w);
            let (y0, y1) = span(px.y[j], wide * TALL, h);
            let mut sum = [0.0f64; 8];
            for ty in y0 as usize..(y1.ceil() as usize).min(h) {
                let high = y1.min(ty as f64 + 1.0) - y0.max(ty as f64);
                for tx in x0 as usize..(x1.ceil() as usize).min(w) {
                    let part = high * (x1.min(tx as f64 + 1.0) - x0.max(tx as f64));
                    let i = ty * w + tx;
                    for c in 0..3 {
                        sum[c] += part * f64::from(self.alb.data[3 * i + c]);
                        sum[3 + c] += part * f64::from(self.light.data[3 * i + c]);
                    }
                    sum[6] += part * f64::from(self.gloss.data[2 * i]);
                    sum[7] += part * f64::from(self.gloss.data[2 * i + 1]);
                }
            }
            let by = 1.0 / ((x1 - x0) * (y1 - y0));
            out.alb[j] = [sum[0] * by, sum[1] * by, sum[2] * by];
            out.emit[j] = [sum[3] * by, sum[4] * by, sum[5] * by];
            out.spec[j] = sum[6] * by / 255.0;
            out.exponent[j] = (sum[7] * by * EXP_STEP).round().max(1.0);
        }
    }

    /// Adds up in `rows` the texels between the sheet's rows `y0` and `y1`, each row by how much of it lies there, in the
    /// columns from floor `x0` to `x1`.
    fn add_rows(&self, rows: &mut Rows, (y0, y1): (f64, f64), (x0, x1): (f64, f64)) {
        let w = self.alb.w;
        let from = x0.floor().clamp(0.0, w as f64 - 1.0) as usize;
        let past = (x1.ceil().clamp(0.0, w as f64) as usize).max(from + 1);
        rows.from = from;
        rows.high = y1 - y0;
        for (sums, channels) in [(&mut rows.alb, 3), (&mut rows.light, 3), (&mut rows.gloss, 2)] {
            sums.clear();
            sums.resize((past - from) * channels, 0.0);
        }
        for ty in y0 as usize..y1.ceil() as usize {
            let part = (y1.min(ty as f64 + 1.0) - y0.max(ty as f64)) as f32;
            let (a, b) = (ty * w + from, ty * w + past);
            for (sums, texels) in [
                (&mut rows.alb, &self.alb.data[a * 3..b * 3]),
                (&mut rows.light, &self.light.data[a * 3..b * 3]),
                (&mut rows.gloss, &self.gloss.data[a * 2..b * 2]),
            ] {
                for (sum, &v) in sums.iter_mut().zip(texels) {
                    *sum += part * f32::from(v);
                }
            }
        }
    }

    /// The mean of the box `dx` by `dy` round `(x, y)`: colour, light, and (gloss, exponent).
    #[cfg(test)]
    fn mean(&self, x: f64, y: f64, dx: f64, dy: f64) -> (V3, V3, (f64, f64)) {
        let mut rows = Rows::default();
        self.add_rows(&mut rows, span(y, dy, self.alb.h), (x - dx, x + dx));
        rows.mean(span(x, dx, self.alb.w))
    }
}

/// The part of `n` texels that `d` round `c` covers: from where to where, never nothing.
fn span(c: f64, d: f64, n: usize) -> (f64, f64) {
    let (a, b) = ((c - d / 2.0).max(0.0), (c + d / 2.0).min(n as f64));
    let a = a.min(n as f64 - 1e-6);
    (a, b.max(a + 1e-6))
}

/// The texels under a row of the screen, added up down the sheet: a sum a column and channel.
#[derive(Default)]
struct Rows {
    /// The first column.
    from: usize,
    /// How many rows they add up.
    high: f64,
    alb: Vec<f32>,
    light: Vec<f32>,
    gloss: Vec<f32>,
}

impl Rows {
    /// The mean of the columns from `x0` to `x1`: colour, light, and (gloss, exponent).
    fn mean(&self, (x0, x1): (f64, f64)) -> (V3, V3, (f64, f64)) {
        let (a, b) = (x0 as usize, x1.ceil() as usize);
        let (alb, light, gloss) = (
            &self.alb.as_chunks::<3>().0[a - self.from..b - self.from],
            &self.light.as_chunks::<3>().0[a - self.from..b - self.from],
            &self.gloss.as_chunks::<2>().0[a - self.from..b - self.from],
        );
        let mut sum = [0.0f64; 8];
        for (i, ((p, l), g)) in alb.iter().zip(light).zip(gloss).enumerate() {
            let tx = (a + i) as f64;
            let part = x1.min(tx + 1.0) - x0.max(tx);
            for (s, v) in sum.iter_mut().zip([p[0], p[1], p[2], l[0], l[1], l[2], g[0], g[1]]) {
                *s += part * f64::from(v);
            }
        }
        let by = 1.0 / ((x1 - x0) * self.high);
        // (a hair off its step from the sums, the exponent is put back on it: a whole one is quick to raise to)
        let exp = sum[7] * by * EXP_STEP;
        let exp = if (exp - exp.round()).abs() < 1e-3 {
            exp.round()
        } else {
            exp
        };
        (
            [sum[0] * by, sum[1] * by, sum[2] * by],
            [sum[3] * by, sum[4] * by, sum[5] * by],
            (sum[6] * by / 255.0, exp.max(1.0)),
        )
    }
}

impl Surface for Sheet {
    fn size(&self) -> (usize, usize) {
        self.alb.size()
    }
    fn mix(&mut self, x: i32, y: i32, col: V3, a: f64) {
        let on = x >= 0 && y >= 0 && (x as usize) < self.alb.w && (y as usize) < self.alb.h;
        let k = if self.grained && on {
            f64::from(self.grain[y as usize * self.alb.w + x as usize]) / GRAIN
        } else {
            1.0
        };
        self.alb.mix(x, y, col.map(|c| c * OWN.1 * k), a);
        self.light.mix(x, y, col.map(|c| c * OWN.0 * k), a);
    }
    fn add(&mut self, x: i32, y: i32, col: V3, a: f64) {
        self.light.add(x, y, col, a);
    }
    fn dim(&mut self, x: i32, y: i32, k: f64) {
        self.alb.dim(x, y, k);
        self.light.dim(x, y, k);
    }
    fn grey(&mut self, x: i32, y: i32, k: f64) {
        self.alb.grey(x, y, k);
        self.light.grey(x, y, k);
    }
    fn mix_run(&mut self, y: i32, from: i32, past: i32, col: V3, a: f64) {
        if self.grained {
            let (from, past) = (from.max(0), past.min(self.alb.w as i32));
            if y < 0 || y as usize >= self.alb.h || from >= past {
                return;
            }
            let row = y as usize * self.alb.w;
            let (i0, i1) = (row + from as usize, row + past as usize);
            let keep = 1.0 - a;
            let alb = self.alb.data[i0 * 3..i1 * 3].as_chunks_mut::<3>().0;
            let light = self.light.data[i0 * 3..i1 * 3].as_chunks_mut::<3>().0;
            for ((p, l), &g) in alb.iter_mut().zip(light).zip(&self.grain[i0..i1]) {
                let k = f64::from(g) / GRAIN;
                for c in 0..3 {
                    p[c] = (f64::from(p[c]) * keep + col[c] * OWN.1 * k * a).clamp(0.0, 255.0) as u8;
                    l[c] = (f64::from(l[c]) * keep + col[c] * OWN.0 * k * a).clamp(0.0, 255.0) as u8;
                }
            }
            return;
        }
        self.alb.mix_run(y, from, past, col.map(|c| c * OWN.1), a);
        self.light.mix_run(y, from, past, col.map(|c| c * OWN.0), a);
    }
    fn add_run(&mut self, y: i32, from: i32, past: i32, col: V3, a: f64) {
        self.light.add_run(y, from, past, col, a);
    }
}

/// The boards' brightness at floor point `(x, y)`: planks running across, each its own tone, a grain along them, worn
/// patches.
fn tone(x: f64, y: f64) -> f64 {
    let plank = (y / PLANK).floor();
    let in_plank = y - plank * PLANK;
    let piece = ((x + 170.0 * rnd(7, plank as u64)) / 230.0).floor();
    let tone = 0.94 + 0.12 * rnd(plank as u64 * 31 + 5, piece as u64);
    let grain = 1.0
        + 0.035 * dmath::sin(x * 0.045 + plank * 2.1 + 1.5 * dmath::sin(in_plank * 0.55 + piece))
        + 0.02 * dmath::sin(in_plank * 1.9 + plank);
    let worn = 0.05 * dmath::sin(x * 0.017 + 1.3 * dmath::sin(y * 0.011)) * dmath::sin(y * 0.021 + 0.8);
    tone * (grain + worn)
}

/// The boards' colour at floor point `(x, y)`: the planks' [`tone`] times `even`, two screws at each joint, every other
/// square lighter, the squares at an open edge a little `warm`er.
fn board(x: f64, y: f64, even: f64, warm: bool) -> V3 {
    let plank = (y / PLANK).floor();
    let in_plank = y - plank * PLANK;
    // each plank is cut to lengths, its joints out of step with its neighbours'
    let shift = 170.0 * rnd(7, plank as u64);
    let piece = ((x + shift) / 230.0).floor();
    let in_piece = x + shift - piece * 230.0;
    let (c, r) = ((x / Geo::SQ).floor(), (y / Geo::SQ).floor());
    let lighter = if (c + r) as i64 % 2 == 0 { 1.06 } else { 0.94 };
    let tone = tone(x, y) * even;
    let mut col = BOARD.map(|v| v * tone * lighter);
    if in_plank < 1.0 || in_piece < 1.0 {
        col = mix(col, SEAM, 0.75);
    }
    // the screws by each joint
    for sy in [5.0, PLANK - 5.0] {
        let (dx, dy) = (in_piece - 5.0, in_plank - sy);
        if dx * dx + dy * dy < 2.6 {
            col = mix(col, [190.0, 184.0, 205.0], 0.5);
        }
    }
    if warm {
        col = std::array::from_fn(|i| col[i] * [1.09, 0.99, 0.90][i]);
    }
    col
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sheet's colour and light at a floor point, over a box `d` wide.
    fn at(s: &Sheet, x: f64, y: f64, d: f64) -> (V3, V3) {
        let m = s.mean(x, y, d, d);
        (m.0, m.1)
    }

    #[test]
    fn pens_draw_in_floor_units() {
        let geo = Geo::new(5);
        let mut s = Sheet::boards(&geo);
        let bare = s.clone();
        s.paint().disc(geo.tc(1.0, 2.0), 20.0, [200.0, 10.0, 10.0], 1.0);
        s.light().rect(300.0, 300.0, 100.0, 100.0, [0.0, 90.0, 0.0], 1.0);
        s.own().disc(geo.tc(4.0, 0.0), 10.0, [100.0, 100.0, 200.0], 1.0);
        assert_eq!(at(&s, 150.0, 250.0, 4.0), ([200.0, 10.0, 10.0], [0.0; 3]));
        assert_eq!(at(&s, 350.0, 350.0, 4.0).1, [0.0, 90.0, 0.0]);
        assert_eq!(at(&s, 350.0, 350.0, 4.0).0, at(&bare, 350.0, 350.0, 4.0).0);
        let own = at(&s, 450.0, 50.0, 4.0);
        assert_eq!((own.0, own.1), ([40.0, 40.0, 80.0], [72.0, 72.0, 144.0]));
        assert_eq!(
            at(&s, 50.0, 450.0, 9.0),
            at(&bare, 50.0, 450.0, 9.0),
            "elsewhere: the boards"
        );
    }

    #[test]
    fn a_box_takes_the_mean_of_what_is_under_it() {
        let geo = Geo::new(5);
        let mut s = Sheet::boards(&geo);
        s.paint().rect(200.0, 200.0, 10.0, 10.0, [0.0; 3], 1.0);
        s.paint().rect(210.0, 200.0, 10.0, 10.0, [200.0; 3], 1.0);
        let got = at(&s, 211.0, 205.0, 4.0).0;
        assert!((got[0] - 150.0).abs() < 1e-9, "{got:?}: a quarter dark, the rest light");
        // off the edges it takes what is there
        assert!(at(&s, 0.0, 0.0, 8.0).0[0] > 0.0 && at(&s, 499.99, 499.99, 8.0).0[0] > 0.0);
    }

    #[test]
    fn neighbouring_squares_differ() {
        let geo = Geo::new(7);
        let s = Sheet::boards(&geo);
        for c in 1..5 {
            for r in 1..5 {
                let (a, b) = (
                    geo.tc(f64::from(c), f64::from(r)),
                    geo.tc(f64::from(c + 1), f64::from(r)),
                );
                let (a, b) = (at(&s, a.0, a.1, 80.0).0, at(&s, b.0, b.1, 80.0).0);
                assert!((a[1] - b[1]).abs() > 3.0, "({c}, {r}): {a:?} {b:?}");
            }
        }
    }
}
