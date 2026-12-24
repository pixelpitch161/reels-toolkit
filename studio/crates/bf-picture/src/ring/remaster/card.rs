//! The intro card: today's picture with depth, light and glass. The two patterns as pressed enamel on both sides of the
//! slanted cut, the names, the balls, the pinned comment of the viewer who asked, team and record. It cracks from the
//! middle word and bursts over the ring, the balls leap to their corners, and the comment is drawn up on its wires until
//! FIGHT!. At the end of the video the halves slide together again, with the first name already on its way.

use std::sync::OnceLock;

use bf_core::dmath;

use super::super::entrance::px::{
    Area, HI, WI, back_out, bayer, change, clamp01, dither, ease_out, f3, glow, lerp, mul, paint, paste, put, rnd,
    scaled, shifted, sprite, steps, u3,
};
use super::hall::{Kit, hyp, luma, rect};
use super::letters::{Set, Slab, faces, fit, width};
use super::score::words as small;
use super::words::ease_in;
use super::{INK, panel};
use crate::bold::opening::{OpeningFx, look::bounce};
use crate::config::{H, SAFE, SAFE_BUTTONS, W};
use crate::img::{Img, Rgb8};
use crate::title::burst::Burst;
use crate::title::walk::BALL_R;
use crate::title::{TitleCard, layout};
use crate::ui::{DrawLog, Kind};

/// The middle of each ball and of each name, and the upper left corner of each plate.
const BALL: [(f64, f64); 2] = [(74.0, 208.0), (286.0, 396.0)];
const NAME_Y: [i32; 2] = [129, 471];
const PLATE: [(i32, i32); 2] = [(178, 161), (12, 388)];
/// The upper left corner of the comment on the card, and its top while it hangs over the ring.
const NOTE: (i32, i32) = (25, 247);
const HANGS: i32 = 99;
/// How long what hangs needs to come down and to go up.
const DOWN: f64 = 0.30;
const UP: f64 = 0.26;

/// The row of the slanted cut at column `x`.
fn cut(x: f64) -> f64 {
    layout::DA[1] + x * (layout::DB[1] - layout::DA[1]) / 360.0
}

/// How far a pixel is from the cut, above zero on the left fighter's half.
fn from_cut(x: i32, y: i32) -> f64 {
    layout::side().px(x as usize, y as usize)[0]
}

/// How big something is `d` frames (of 30 a second) before it lands, if it is there yet.
fn comes(d: f64, sizes: &[f64]) -> Option<f64> {
    if d <= 0.0 {
        return Some(1.0);
    }
    let i = d as usize;
    let (a, b) = (sizes.get(i)?, sizes.get(i + 1)?);
    Some(lerp(*a, *b, d - i as f64))
}

const NAME_SIZES: [f64; 6] = [1.0, 1.25, 1.6, 2.1, 2.7, 3.4];
const MIDDLE_SIZES: [f64; 5] = [1.0, 1.35, 1.9, 2.7, 3.6];

/// Lays the shadow of `sp`, whose upper left corner is at `(x, y)`.
fn shade(img: &mut Rgb8, sp: &Img<u8>, (x, y): (i32, i32), k: f64) {
    change(img, Area::new(x, y, x + sp.w as i32, y + sp.h as i32), |i, j, c| {
        if sp.px((i - x) as usize, (j - y) as usize)[3] > 0 {
            mul(c, k)
        } else {
            c
        }
    });
}

/// `sp` with its middle at `(x, y)`, `z` times as big.
fn lay(img: &mut Rgb8, sp: &Img<u8>, (x, y): (f64, f64), z: f64) {
    let big;
    let a = if (z - 1.0).abs() < 1e-3 {
        sp
    } else {
        big = scaled(sp, z, z);
        &big
    };
    let at = |mid: f64, n: usize| (mid - n as f64 / 2.0).round() as i32;
    paste(img, a, at(x, a.w), at(y, a.h));
}

/// Half `k` of the card in picture `n` of its pattern.
fn half(kit: &Kit, card: &TitleCard, k: usize, n: usize) -> Img<u8> {
    let look = kit.look;
    let p = card.pattern(k, n);
    let l: Vec<f64> = p.data.as_chunks::<3>().0.iter().map(|c| luma(*c)).collect();
    let (bx, by) = BALL[k];
    let mut o = sprite(W, H);
    paint(&mut o, Area::FRAME, |x, y| {
        let s = from_cut(x, y);
        if (s > 0.0) != (k == 0) {
            return None;
        }
        let i = y as usize * W + x as usize;
        // the pattern is raised a little
        let j = (y.max(2) - 2) as usize * W + (x.max(2) - 2) as usize;
        let e = 1.0 + (l[i] - l[j]).clamp(-40.0, 40.0) * 0.011;
        // it is brightest round its ball
        let (fx, fy) = (f64::from(x), f64::from(y));
        let g = clamp01(1.0 - hyp((fx - bx) / 300.0, (fy - by) / 270.0));
        let v = (0.82 + 0.50 * g) * (1.0 - 0.26 * clamp01(((fy - 320.0).abs() - 210.0) / 150.0));
        let mut v = e * steps(v, 22.0, x, y);
        if k == 1 {
            // the upper half throws its shadow
            v *= 1.0 - 0.55 * steps(clamp01(1.0 + s / 17.0), 7.0, x, y);
        }
        let mut c = [0, 1, 2].map(|n| p.data[i * 3 + n] * v);
        for (q, wide, a) in [
            (-90.0, 26.0, 0.10),
            (-40.0, 9.0, 0.08),
            (150.0, 40.0, 0.09),
            (205.0, 8.0, 0.09),
        ] {
            if (fx + fy * 0.52 - 180.0 - q).abs() < wide {
                c = c.map(|v| v * (1.0 + a) + a * 60.0);
            }
        }
        let c = dither(c, 5.0, x, y);
        // the polished edge along the cut
        let t = &look.trim;
        Some(match s {
            _ if k == 1 => c,
            s if s < 1.2 => INK,
            s if s < 2.6 => t[1],
            s if s < 4.4 => [255, 253, 244],
            s if s < 6.0 => t[3],
            s if s < 7.6 => t[2],
            s if s < 8.6 => t[0],
            s if s < 10.4 => mul(c, 0.55),
            _ => c,
        })
    });
    // the looks' own things over the card
    for (_, (pic, a)) in card.across() {
        for (i, v) in a.data.iter().enumerate().filter(|(_, v)| **v > 0.0) {
            let d = &mut o.data[i * 4..i * 4 + 4];
            if d[3] > 0 {
                let c = u3([0, 1, 2].map(|n| lerp(f64::from(d[n]), pic.data[i * 3 + n], *v)));
                d[..3].copy_from_slice(&c);
            }
        }
    }
    o
}

/// A fighter's name.
struct Name {
    txt: String,
    slab: Slab,
    art: Img<u8>,
    /// Where its letters begin, and its middle.
    at: (i32, i32),
    mid: (f64, f64),
}

impl Name {
    /// `tag`: there is a small tag over it.
    fn new(kit: &Kit, card: &TitleCard, k: usize, tag: bool) -> Name {
        let txt = kit.names[k].clone();
        // the right fighter's name ends where the apps' buttons begin
        let (x0, x1) = if k == 0 {
            (27, 333)
        } else {
            (SAFE.0 + 2, SAFE_BUTTONS.0 - 2)
        };
        let sx = if txt.chars().count() > 8 { 1.04 } else { 1.12 };
        let set = Set {
            gap: 1.9,
            ..Set::new(if tag { 48 } else { 58 }, sx, 0.0)
        };
        let set = fit(&txt, x1 - x0, set, 24);
        let own = u3(card.name_colour(k));
        let slab = Slab::new(set, faces(own), mul(super::letters::vivid(own, 246.0), 0.40));
        let w = width(&txt, set);
        let x = (181 - w / 2).min(x1 - w).max(x0);
        let y = NAME_Y[k] - set.h / 2 + if tag { 5 } else { 0 };
        Name {
            art: slab.paint(&txt),
            slab,
            at: (x, y),
            mid: (f64::from(x) + f64::from(w) / 2.0, f64::from(y) + f64::from(set.h) / 2.0),
            txt,
        }
    }

    /// Draws it `z` times as big, `hop` pixels lower; `gleam` as [`Slab::gleam`].
    fn draw(&self, img: &mut Rgb8, z: f64, hop: i32, gleam: Option<f64>) {
        let pad = self.slab.pad();
        if z > 1.001 {
            // (the picture's middle is a little right and below the letters')
            let off = (
                self.art.w as f64 / 2.0 - f64::from(pad) - (self.mid.0 - f64::from(self.at.0)),
                self.art.h as f64 / 2.0 - f64::from(pad) - (self.mid.1 - f64::from(self.at.1)),
            );
            return lay(img, &self.art, (self.mid.0 + off.0, self.mid.1 + off.1), z);
        }
        let at = (self.at.0 - pad, self.at.1 - pad + hop);
        shade(img, &self.art, (at.0 + 3, at.1 + 4), 0.6);
        match gleam {
            Some(_) => paste(img, &Slab { gleam, ..self.slab }.paint(&self.txt), at.0, at.1),
            None => paste(img, &self.art, at.0, at.1),
        }
    }
}

/// `VS`, or the word that stands in its place: its picture, and its middle.
fn middle(kit: &Kit, card: &TitleCard, note: bool) -> (Img<u8>, (f64, f64), String) {
    let gold = |set: Set| Slab {
        line: Some(kit.look.gold_line),
        ..Slab::new(set, kit.look.gold, kit.look.gold_side)
    };
    match card.middle_word() {
        // beside the left ball, over the comment
        None if note => (gold(Set::new(44, 1.1, 0.12)).paint("VS"), (262.0, 231.0), "VS".into()),
        Some(w) if note => {
            let set = fit(w, 184, Set::new(34, 1.04, 0.12), 20);
            (gold(set).paint(w), (240.0, 231.0), w.into())
        }
        None => (gold(Set::new(74, 1.1, 0.12)).paint("VS"), (182.0, 321.0), "VS".into()),
        // along the cut
        Some(w) => {
            let art = gold(fit(w, 290, Set::new(50, 1.04, 0.0), 24)).paint(w);
            (turned(&art), (182.0, 320.0), w.into())
        }
    }
}

/// A picture turned along the cut.
fn turned(art: &Img<u8>) -> Img<u8> {
    let [c, s] = layout::dd();
    let (w, h) = (art.w as f64, art.h as f64);
    let n = [w * c.abs() + h * s.abs(), w * s.abs() + h * c.abs()].map(|v| v.ceil() as usize + 2);
    let mut o = sprite(n[0], n[1]);
    let mid = [n[0] as f64 / 2.0, n[1] as f64 / 2.0];
    paint(&mut o, Area::new(0, 0, n[0] as i32, n[1] as i32), |x, y| {
        let (dx, dy) = (f64::from(x) + 0.5 - mid[0], f64::from(y) + 0.5 - mid[1]);
        let (u, v) = (dx * c + dy * s + w / 2.0, -dx * s + dy * c + h / 2.0);
        if u < 0.0 || v < 0.0 || u >= w || v >= h {
            return None;
        }
        let p = art.px(u as usize, v as usize);
        (p[3] > 0).then_some([p[0], p[1], p[2]])
    });
    o
}

// ---------------------------------------------------------------- glass

/// A piece of the broken card.
struct Shard {
    /// Its box, which pixels of it are its own, and its middle.
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    own: Vec<bool>,
    mid: (f64, f64),
    /// How fast it flies, turns, tumbles and comes nearer.
    v: (f64, f64),
    turn: f64,
    tumble: f64,
    near: f64,
}

/// How the card breaks round the middle word.
struct Glass {
    shards: Vec<Shard>,
    /// How far from the middle a crack's dark line is at a pixel, and its light one; below zero where there is none.
    dark: Vec<f32>,
    light: Vec<f32>,
}

impl Glass {
    fn new((vx, vy): (f64, f64)) -> Glass {
        // the middles of the pieces, on rings round the word
        let mut mids: Vec<(f64, f64)> = Vec::new();
        for (j, (r, n)) in [(16.0, 4), (58.0, 8), (125.0, 11), (215.0, 13), (330.0, 14)]
            .into_iter()
            .enumerate()
        {
            let j = j as i64;
            for i in 0..n {
                let f = |s: i64| rnd([12 + j, i, s]);
                let a = 2.0 * dmath::PI * i as f64 / n as f64 + 6.0 * rnd([99, j, 5]);
                let (x, y) = (vx + r * dmath::cos(a), vy + r * dmath::sin(a));
                if (-30.0..W as f64 + 30.0).contains(&x) && (-30.0..H as f64 + 30.0).contains(&y) {
                    mids.push((x + 28.0 * f(1) - 14.0, y + 28.0 * f(2) - 14.0));
                }
            }
        }
        let mut cell = vec![0usize; W * H];
        let (mut dark, mut light) = (vec![-1.0f32; W * H], vec![-1.0f32; W * H]);
        for (i, cell) in cell.iter_mut().enumerate() {
            let (x, y) = ((i % W) as f64, (i / W) as f64);
            let (mut a, mut b) = ((f64::INFINITY, 0), f64::INFINITY);
            for (n, m) in mids.iter().enumerate() {
                let d = (x - m.0) * (x - m.0) + (y - m.1) * (y - m.1);
                if d < a.0 {
                    b = a.0;
                    a = (d, n);
                } else if d < b {
                    b = d;
                }
            }
            *cell = a.1;
            let gap = b.sqrt() - a.0.sqrt();
            let far = hyp(x - vx, y - vy) as f32;
            if gap < 2.2 {
                dark[i] = far;
            }
            if gap < 1.1 && x >= 1.0 && y >= 1.0 {
                light[i - W - 1] = far;
            }
        }
        let shards = (0..mids.len()).filter_map(|n| Shard::cut(&cell, n, (vx, vy))).collect();
        Glass { shards, dark, light }
    }

    /// The cracks, run out by `u`: 0 to 1.
    fn cracks(&self, img: &mut Rgb8, u: f64) {
        let far = (20.0 + 520.0 * u) as f32;
        for (i, c) in img.data.as_chunks_mut::<3>().0.iter_mut().enumerate() {
            if self.light[i] >= 0.0 && self.light[i] < far {
                *c = [255, 252, 244];
            } else if self.dark[i] >= 0.0 && self.dark[i] < far {
                *c = mul(*c, 0.35);
            }
        }
    }
}

impl Shard {
    /// Piece `n` of the card, unless it is a splinter.
    fn cut(cell: &[usize], n: usize, (vx, vy): (f64, f64)) -> Option<Shard> {
        let (mut b, mut sum, mut many) = ((WI, HI, 0, 0), (0i64, 0i64), 0i64);
        for (i, _) in cell.iter().enumerate().filter(|(_, c)| **c == n) {
            let (x, y) = ((i % W) as i32, (i / W) as i32);
            b = (b.0.min(x), b.1.min(y), b.2.max(x + 1), b.3.max(y + 1));
            sum = (sum.0 + i64::from(x), sum.1 + i64::from(y));
            many += 1;
        }
        if many < 30 {
            return None;
        }
        let (w, h) = (b.2 - b.0, b.3 - b.1);
        let own = (0..w * h)
            .map(|i| cell[(b.1 + i / w) as usize * W + (b.0 + i % w) as usize] == n)
            .collect();
        let mid = (sum.0 as f64 / many as f64, sum.1 as f64 / many as f64);
        let (dx, dy) = (mid.0 - vx, mid.1 - vy);
        let r = hyp(dx, dy) + 1.0;
        let f = |s: i64, a: f64, b: f64| lerp(a, b, rnd([31, n as i64, s]));
        let fast = f(1, 150.0, 330.0) * (1.25 - (r / 500.0).min(0.7));
        Some(Shard {
            x: b.0,
            y: b.1,
            w,
            h,
            own,
            mid,
            v: (dx / r * fast, dy / r * fast - f(2, 30.0, 150.0)),
            turn: f(3, -5.0, 5.0),
            tumble: f(4, 3.0, 8.0) * if f(5, 0.0, 1.0) < 0.5 { 1.0 } else { -1.0 },
            near: f(6, 0.0, 1.1),
        })
    }

    /// The piece `u` seconds after the burst, with its bit of `card` on it.
    fn draw(&self, kit: &Kit, img: &mut Rgb8, card: &Rgb8, u: f64) {
        let upper = self.mid.1 < 250.0;
        let (rise, falls) = if upper { (1.9, 300.0) } else { (1.15, 2100.0) };
        let (x, y) = (
            self.mid.0 + self.v.0 * u * 1.7,
            self.mid.1 + self.v.1 * u * rise + falls * u * u,
        );
        let z = 1.0 + self.near * u * 1.3;
        let (sa, ca) = (dmath::sin(self.turn * u), dmath::cos(self.turn * u));
        // how much of its face we see; below zero it is its back
        let way = self.tumble * u * 1.3;
        let face = dmath::cos(way);
        let far = hyp(f64::from(self.w), f64::from(self.h)) / 2.0 * z + 2.0;
        let area = Area::round(x, y, far, far);
        let (w, h) = (area.x1 - area.x0 + 5, area.y1 - area.y0 + 5);
        if area.x1 <= area.x0 || area.y1 <= area.y0 || face.abs() < 0.06 {
            return;
        }
        // which pixel of the card each pixel shows, with a free row on every side
        let mut from: Vec<Option<(i32, i32)>> = vec![None; (w * h) as usize];
        for j in area.y0..area.y1 {
            for i in area.x0..area.x1 {
                if u > 0.30 && bayer(i, j) <= (u - 0.30) / 0.20 {
                    continue;
                }
                let (dx, dy) = (f64::from(i) + 0.5 - x, f64::from(j) + 0.5 - y);
                let p = (dx * ca + dy * sa) / (z * face) + self.mid.0 - f64::from(self.x);
                let q = (-dx * sa + dy * ca) / z + self.mid.1 - f64::from(self.y);
                if p < 0.0 || q < 0.0 || p >= f64::from(self.w) || q >= f64::from(self.h) {
                    continue;
                }
                let (p, q) = (p as i32, q as i32);
                if self.own[(q * self.w + p) as usize] {
                    from[((j - area.y0 + 1) * w + i - area.x0 + 1) as usize] = Some((self.x + p, self.y + q));
                }
            }
        }
        let on = |i: i32, j: i32| i >= 0 && j >= 0 && i < w && j < h && from[(j * w + i) as usize].is_some();
        let glint = dmath::sin(way + self.turn).abs() > 0.95;
        change(img, Area::new(area.x0, area.y0, area.x1 + 3, area.y1 + 4), |i, j, c| {
            let (a, b) = (i - area.x0 + 1, j - area.y0 + 1);
            let here = if a < w && b < h {
                from[(b * w + a) as usize]
            } else {
                None
            };
            let Some((p, q)) = here else {
                return if on(a - 3, b - 4) { mul(c, 0.55) } else { c };
            };
            if !on(a - 1, b) || !on(a, b - 1) {
                return [255, 253, 246];
            }
            let s = card.px(p as usize, q as usize);
            let mut v = [0, 1, 2].map(|n| f64::from(s[n]) * (0.62 + 0.5 * face.abs()));
            if face < 0.0 {
                let back = f3(kit.look.metal[1]);
                v = std::array::from_fn(|n| v[n] * 0.30 + back[n] * 0.75);
            }
            if glint {
                v = v.map(|v| v * 0.8 + 58.0);
            }
            if !on(a + 1, b) || !on(a, b + 1) {
                v = v.map(|v| v * 0.4);
            }
            u3(v)
        });
    }
}

// ---------------------------------------------------------------- the card

/// What the card needs to know of its moment.
pub(super) struct Moment<'a> {
    pub t: f64,
    /// Where the ring draws each fighter now: its middle and its radius.
    pub spots: [((f64, f64), f64); 2],
    /// Each fighter's instrument, turned by so many degrees from the way it stands on the card.
    pub turn: &'a dyn Fn(usize, f64, f64) -> Option<std::sync::Arc<Img<u8>>>,
}

/// The card, painted once.
pub(super) struct Card {
    /// Each half in every picture of its pattern, painted when it is first asked for.
    halves: [Vec<OnceLock<Img<u8>>>; 2],
    names: [Name; 2],
    plates: [Option<Img<u8>>; 2],
    middle: (Img<u8>, (f64, f64), String),
    series: Option<Img<u8>>,
    note: Option<Img<u8>>,
    says: String,
    /// Whether the comment stays up through the count, or leaves with the card.
    pinned: bool,
    /// WHO WINS? during each count.
    questions: [Option<Img<u8>>; 3],
    glass: OnceLock<Glass>,
    /// The whole card as it bursts.
    whole: OnceLock<Rgb8>,
}

impl Card {
    pub(super) fn new(kit: &Kit, card: &TitleCard) -> Card {
        let fx = card.opening();
        let note = fx.and_then(|fx| panel::note(kit, fx));
        let pinned = note.is_some() && fx.is_some_and(OpeningFx::pinned);
        let ask = fx.filter(|_| !pinned);
        let tag = !series(card.series()).is_empty();
        Card {
            halves: [0, 1].map(|k| (0..card.pictures(k)).map(|_| OnceLock::new()).collect()),
            names: [0, 1].map(|k| Name::new(kit, card, k, tag && k == 0)),
            plates: [0, 1].map(|k| fx.filter(|fx| fx.together()).and_then(|fx| panel::plate(kit, fx, k))),
            middle: middle(kit, card, note.is_some()),
            series: tag.then(|| {
                let m = small(&series(card.series()), 2);
                let mut a = sprite(m.w + 10, m.h + 6);
                let (w, h) = (a.w as i32, a.h as i32);
                rect(&mut a, (0, 0, w - 1, h - 1), INK);
                rect(&mut a, (1, 1, w - 2, h - 2), kit.look.trim[1]);
                rect(&mut a, (2, 2, w - 3, h - 3), kit.look.led);
                super::letters::stamp(&mut a, &m, (5, 3), kit.look.gold[1]);
                a
            }),
            says: fx.map_or_else(String::new, |fx| fx.comment().to_string()),
            note,
            pinned,
            questions: [0, 1, 2].map(|s| ask.and_then(|fx| panel::question(kit, fx, s))),
            glass: OnceLock::new(),
            whole: OnceLock::new(),
        }
    }

    fn half(&self, kit: &Kit, card: &TitleCard, k: usize, t: f64) -> &Img<u8> {
        let n = card.picture_at(k, t);
        self.halves[k][n].get_or_init(|| half(kit, card, k, n))
    }

    /// Draws the card, or what is left of it, over the finished picture of the arena.
    pub(super) fn draw(&self, kit: &Kit, card: &TitleCard, img: &mut Rgb8, log: &mut DrawLog, now: &Moment<'_>) {
        let Some(b) = card.burst() else { return };
        let t = now.t;
        if t >= b.close {
            self.closes(kit, card, img, b, t);
        } else if t < b.open {
            self.stands(kit, card, img, log, b, t);
        } else {
            self.leap(kit, card, img, now, b);
            if t < b.gone {
                let glass = self.glass.get_or_init(|| Glass::new(self.middle.1));
                let whole = self.whole.get_or_init(|| {
                    let mut o = Rgb8::new(W, H, 3);
                    for k in 0..2 {
                        paste(&mut o, self.half(kit, card, k, b.open), 0, 0);
                    }
                    self.words(card, &mut o, &mut DrawLog::new(), b.open, 0);
                    glass.cracks(&mut o, 1.0);
                    o
                });
                for s in &glass.shards {
                    s.draw(kit, img, whole, t - b.open);
                }
            }
            self.hangs(kit, card, img, log, b, t);
        }
    }

    /// When each name has landed, and the word between them: with the sounds of the card.
    fn lands(card: &TitleCard) -> ([f64; 2], f64) {
        let g = card.grid();
        ([g.title[0] + 0.10, g.title[2] + 0.10], g.title[1] + 0.07)
    }

    /// The names, the plates and the middle word, `hop` pixels lower than they rest.
    fn words(&self, card: &TitleCard, img: &mut Rgb8, log: &mut DrawLog, t: f64, hop: i32) {
        self.titles(card, img, log, t, hop);
        self.plates(card, img, log, t, hop);
    }

    /// The two names, and the number of the fight in their series.
    fn titles(&self, card: &TitleCard, img: &mut Rgb8, log: &mut DrawLog, t: f64, hop: i32) {
        let (names, _) = Card::lands(card);
        for (k, (n, land)) in self.names.iter().zip(names).enumerate() {
            if let Some(z) = comes((land - t) * 30.0, &NAME_SIZES[..if k == 0 { 6 } else { 5 }]) {
                let u = (t - land - 0.25 - 0.12 * k as f64) / 0.5;
                n.draw(img, z, hop, (0.0..1.0).contains(&u).then_some(u));
                if t >= land {
                    let (w, h) = (width(&n.txt, n.slab.set), n.slab.set.h);
                    log.note(n.at.0, n.at.1, n.at.0 + w, n.at.1 + h, Kind::Caption, &n.txt);
                }
            }
        }
        if let Some(a) = self.series.as_ref().filter(|_| t >= names[0]) {
            let (x, y) = (180 - a.w as i32 / 2, SAFE.1 - 1);
            paste(img, a, x, y);
        }
    }

    /// Each fighter's team and record, and the word between the names.
    fn plates(&self, card: &TitleCard, img: &mut Rgb8, log: &mut DrawLog, t: f64, hop: i32) {
        let (g, (_, mid)) = (card.grid(), Card::lands(card));
        for (k, p) in self.plates.iter().enumerate() {
            let u = t - g.beat - 0.03 * k as f64;
            let Some(p) = p.as_ref().filter(|_| u >= 0.0) else {
                continue;
            };
            let off = 200.0 * (1.0 - ease_out(clamp01(u / 0.17)));
            let (x, y) = PLATE[k];
            let x = x + if k == 0 { off } else { -off }.round() as i32;
            shade(img, p, (x + 3, y + 4), 0.57);
            paste(img, p, x, y);
            if off < 0.5 {
                log.note(
                    x + 8,
                    y,
                    x + p.w as i32 - 8,
                    y + p.h as i32,
                    Kind::Label,
                    "team and record",
                );
            }
        }
        // (with a comment it stands before it: `stands` draws it there)
        if self.note.is_none() || t >= g.t_doors.0 {
            self.between(img, (mid - t) * 30.0, hop);
        }
    }

    /// The middle word, `d` frames before it lands.
    fn between(&self, img: &mut Rgb8, d: f64, hop: i32) {
        if let Some(z) = comes(d, &MIDDLE_SIZES) {
            let (art, at, _) = &self.middle;
            lay(img, art, (at.0, at.1 + f64::from(hop)), z);
        }
    }

    /// The card while it covers everything.
    fn stands(&self, kit: &Kit, card: &TitleCard, img: &mut Rgb8, log: &mut DrawLog, b: &Burst, t: f64) {
        let (g, (names, mid)) = (card.grid(), Card::lands(card));
        for k in [1, 0] {
            paste(img, self.half(kit, card, k, t), 0, 0);
        }
        let f = t * 30.0;
        flash(img, 1.0 - f / 8.0);
        lights(img, t, (f / 6.0).min(1.0));
        // a ring of light where a name lands
        for (k, land) in names.into_iter().enumerate() {
            let v = (t - land) / 0.30;
            if (0.0..1.0).contains(&v) {
                let (cx, cy) = self.names[k].mid;
                let (r, wide) = (30.0 + 230.0 * ease_out(v), 6.0 * (1.0 - v) + 1.0);
                change(img, Area::round(cx, cy, r + 8.0, r + 8.0), |x, y, c| {
                    let on = (hyp(f64::from(x) - cx, f64::from(y) - cy) - r).abs() < wide
                        && (from_cut(x, y) > 0.0) == (k == 0);
                    if on {
                        c.map(|v2| v2.saturating_add((70.0 * (1.0 - v)) as u8))
                    } else {
                        c
                    }
                });
            }
        }
        let styled = card.opening().is_some_and(OpeningFx::styled);
        let hop = if styled { bounce(g, t) } else { 0 };
        let mut discs = [None, None];
        for (k, land) in names.into_iter().enumerate() {
            let u = (t - land + 0.07) / 0.2;
            if u > 0.0 {
                let slid = 170.0 * (1.0 - back_out(clamp01(u), 1.1)) * if k == 0 { -1.0 } else { 1.0 };
                let s = dmath::sin(dmath::PI * t / g.beat);
                let bob = if t > mid { -2.0 * s * s } else { 0.0 };
                let (x, y) = (BALL[k].0 + slid, BALL[k].1 + bob);
                under_ball(img, (x, y), BALL_R);
                lay(img, &card.ball_picture(k, t, BALL_R, None, 1.0), (x, y), 1.0);
                discs[k] = Some((x, y));
            }
        }
        // a ball stands before the names, but what it wears or rides goes behind them
        let seen = img.clone();
        self.titles(card, img, log, t, hop);
        for (x, y) in discs.into_iter().flatten() {
            let r = BALL_R + 2.0;
            change(img, Area::round(x, y, r, r), |i, j, c| {
                let on = hyp(f64::from(i) - x, f64::from(j) - y) < r;
                let p = seen.px(i as usize, j as usize);
                if on { [p[0], p[1], p[2]] } else { c }
            });
        }
        self.plates(card, img, log, t, hop);
        if let Some(n) = &self.note {
            let u = (t - g.title[0] - 0.14) / 0.167;
            if u > 0.0 {
                let z = back_out(clamp01(u), 1.3);
                let y = NOTE.1 + hop;
                if u >= 1.0 {
                    shade(img, n, (NOTE.0 + 4, y + 6), 0.57);
                    paste(img, n, NOTE.0, y);
                    log.note(
                        NOTE.0 + 14,
                        y + 6,
                        NOTE.0 + 275,
                        y + n.h as i32 - 4,
                        Kind::Label,
                        &self.says,
                    );
                } else {
                    lay(img, n, (180.0, f64::from(y) + n.h as f64 / 2.0), z.max(0.1));
                }
            }
            self.between(img, (mid - t) * 30.0, hop);
        }
        if t >= mid {
            let (a, (x, y), says) = &self.middle;
            let (w, h) = (a.w as i32 / 2 - 5, a.h as i32 / 2 - 5);
            let (x, y) = (*x as i32, *y as i32 + hop);
            log.note(x - w, y - h, x + w, y + h, Kind::Caption, says);
            let v = (t - mid) / 0.3;
            if v < 1.0 {
                self.sparks(kit, img, v);
            }
        }
        let u = (t - b.crack) / (b.open - b.crack);
        if u > 0.0 {
            self.glass
                .get_or_init(|| Glass::new(self.middle.1))
                .cracks(img, ease_out(clamp01(u)));
        }
        // the middle word lands with a jolt
        let j = 3.0 * (1.0 - (t - mid) * 30.0 / 4.0).clamp(0.0, 1.0);
        if t >= mid && j > 0.0 {
            let by = (
                (j * dmath::sin(f * 2.6)).round() as i32,
                (j * dmath::cos(f * 3.3)).round() as i32,
            );
            *img = shifted(img, by);
        }
    }

    /// The sparks of the middle word, `u` from 0 to 1.
    fn sparks(&self, kit: &Kit, img: &mut Rgb8, u: f64) {
        let at = self.middle.1;
        for i in 0..46 {
            let f = |s: i64| rnd([4, i, s]);
            if f(3) <= u * 0.9 {
                continue;
            }
            let (a, r) = (2.0 * dmath::PI * f(1), (60.0 + 130.0 * f(2)) * ease_out(u));
            let x = (at.0 + r * dmath::cos(a)).round() as i32;
            let y = (at.1 + 0.8 * r * dmath::sin(a) + 40.0 * u * u).round() as i32;
            let c = if i % 3 > 0 { [255, 246, 214] } else { kit.look.gold[2] };
            rect(img, (x, y, x + 1, y + 1), c);
        }
    }

    /// The balls leap from the card to their corners, and raise the dust there.
    fn leap(&self, kit: &Kit, card: &TitleCard, img: &mut Rgb8, now: &Moment<'_>, b: &Burst) {
        let t = now.t;
        for (k, from) in BALL.iter().enumerate() {
            let ((x, y), r) = now.spots[k];
            if t >= b.land {
                let v = (t - b.land) / 0.3;
                if v < 1.0 {
                    let (far, y) = (r * (1.0 + 1.4 * ease_out(v)), y + r * 0.8);
                    let edge = f3(kit.look.edge);
                    change(img, Area::round(x, y, far + 4.0, far / 1.9 + 3.0), |i, j, c| {
                        let d = hyp(f64::from(i) - x, (f64::from(j) - y) * 1.9);
                        let on = (d - far).abs() < 3.0 * (1.0 - v) + 0.6
                            && bayer(i, j) > v * 0.8
                            && f64::from(j) > y - 0.6 * r;
                        if on {
                            u3(std::array::from_fn(|n| lerp(f64::from(c[n]), edge[n], 0.7)))
                        } else {
                            c
                        }
                    });
                }
                continue;
            }
            let v = clamp01((t - b.open) / (b.land - b.open));
            let e = v * v * (3.0 - 2.0 * v);
            // its shadow waits for it
            let (rx, ry, sy) = (r * 1.1 * v, r * 0.5 * v, y + r * 0.8);
            if v > 0.05 {
                change(img, Area::round(x, sy, rx, ry), |i, j, c| {
                    let on = hyp((f64::from(i) - x) / rx, (f64::from(j) - sy) / ry) < 1.0 && bayer(i, j) > 0.4;
                    if on { mul(c, 0.5) } else { c }
                });
            }
            let high = 46.0 * dmath::sin(dmath::PI * v) * if k == 0 { 1.0 } else { 0.6 };
            let at = (lerp(from.0, x, e), lerp(from.1, y, e) - high);
            let r = lerp(BALL_R, r, e);
            // one whole turn on the way, so it stands in the ring as it stood on the card
            let way = 360.0 * (v - 1.0) * if k == 0 { 1.0 } else { -1.0 };
            let spr = (now.turn)(k, r, way);
            let ball = card.ball_picture(k, t, r, spr.as_deref(), 1.0 - (t - b.open) / 0.12);
            lay(img, &ball, at, 1.0);
        }
    }

    /// What hangs over the ring until FIGHT!: the comment, or the question.
    fn hangs(&self, kit: &Kit, card: &TitleCard, img: &mut Rgb8, log: &mut DrawLog, b: &Burst, t: f64) {
        let g = card.grid();
        let up = |t0: f64| ease_in((t - t0) / UP);
        let hop = bounce(g, t);
        if let Some(n) = &self.note {
            let y = if self.pinned {
                let y = lerp(
                    f64::from(NOTE.1),
                    f64::from(HANGS),
                    back_out(clamp01((t - b.open) / DOWN), 0.9),
                );
                y - 260.0 * up(g.t_fight + 0.02)
            } else {
                // it leaves with the card
                f64::from(NOTE.1) - 420.0 * up(b.open)
            };
            hang(kit, img, log, n, (y.round() as i32, hop), &self.says);
        }
        let t0 = b.open + 0.25;
        if t >= t0 {
            // the counts bring the next line
            let step = (1..3).filter(|&j| t >= g.count[j].0).count();
            if let Some(q) = &self.questions[step] {
                let down = 220.0 * (1.0 - back_out(clamp01((t - t0) / DOWN), 1.0));
                let y = f64::from(HANGS) - down - 260.0 * up(g.t_fight + 0.02);
                hang(kit, img, log, q, (y.round() as i32, hop), "WHO WINS?");
            }
        }
    }

    /// The loop: the two halves slide together over the ring, and the first name is already on its way.
    fn closes(&self, kit: &Kit, card: &TitleCard, img: &mut Rgb8, b: &Burst, t: f64) {
        let u = (t - b.close) / (b.shut - b.close);
        let d = if u < 1.0 {
            470.0 * (1.0 - dmath::pow(ease_in(u), 0.8))
        } else {
            0.0
        };
        let n = layout::normal();
        for k in [1, 0] {
            let way = if k == 0 { d } else { -d };
            let by = ((n[0] * way).round() as i32, (n[1] * way).round() as i32);
            paste(img, self.half(kit, card, k, 0.0), by.0, by.1);
        }
        if u >= 1.0 {
            let f = (t - b.dur) * 30.0;
            flash(img, 1.0 - f.abs() / 5.0);
            let land = Card::lands(card).0[0];
            if let Some(z) = comes((land + b.dur - t) * 30.0, &NAME_SIZES) {
                self.names[0].draw(img, z, 0, None);
            }
        }
    }
}

/// What the card says of a fight's place in its series: its number, without the show's name.
fn series(tag: &str) -> String {
    let tag = tag.to_uppercase();
    tag.strip_prefix("BALLFIGHT")
        .map_or(tag.as_str(), str::trim)
        .to_string()
}

/// Light along the cut, `k` from 0 to 1.
fn flash(img: &mut Rgb8, k: f64) {
    if k <= 0.0 {
        return;
    }
    change(img, Area::FRAME, |x, y, c| {
        let near = 1.0 - (from_cut(x, y) - 3.0).abs() / 46.0;
        if near <= 0.0 {
            return c;
        }
        let g = steps(near * near * k, 7.0, x, y);
        if g > 0.0 {
            panel::over(c, [255, 246, 226], g * 0.8)
        } else {
            c
        }
    });
}

/// A pane of light walks over the enamel, and sparks run along the cut.
fn lights(img: &mut Rgb8, t: f64, k: f64) {
    let q = (t * 330.0).rem_euclid(900.0) - 260.0;
    change(img, Area::FRAME, |x, y, c| {
        let u = f64::from(x) + f64::from(y) * 0.52 - 180.0 - q;
        let a = if u.abs() < 22.0 {
            0.20
        } else if (u + 58.0).abs() < 6.0 {
            0.16
        } else {
            return c;
        };
        u3(f3(c).map(|v| v * (1.0 + a * k) + 18.0 * a * k))
    });
    for i in 0..5 {
        let x = f64::from(i) * 83.0 + t * 210.0 * (1.0 + f64::from(i % 3) * 0.3);
        let x = x.rem_euclid(380.0) - 10.0;
        glow(img, x, cut(x) - 4.0, 11.0, [255, 250, 232], 0.8 * k, 5.0);
    }
}

/// The shadow a ball on the card throws on it.
fn under_ball(img: &mut Rgb8, (x, y): (f64, f64), r: f64) {
    let (cx, cy, far) = (x + 7.0, y + 11.0, r * 1.2);
    change(img, Area::round(cx, cy, far, far), |i, j, c| {
        let d = hyp(f64::from(i) - cx, f64::from(j) - cy) / r;
        mul(c, 1.0 - steps(clamp01((1.2 - d) * 3.0) * 0.55, 5.0, i, j))
    });
}

/// A panel on its two wires, its top at `y`.
fn hang(kit: &Kit, img: &mut Rgb8, log: &mut DrawLog, p: &Img<u8>, (y, hop): (i32, i32), says: &str) {
    let (w, h) = (p.w as i32, p.h as i32);
    let rests = y == HANGS;
    let (x, y) = (180 - w / 2, y + if rests { hop } else { 0 });
    if y <= -h {
        return;
    }
    for wire in [x + panel::PINS, x + w - 1 - panel::PINS] {
        for (i, c) in [(-1, INK), (0, kit.look.metal[3]), (1, INK)] {
            for j in 0..y + 3 {
                put(img, wire + i, j, c);
            }
        }
    }
    shade(img, p, (x + 4, y + 6), 0.57);
    paste(img, p, x, y);
    if rests {
        log.note(x + 8, y, x + w - 8, y + h, Kind::Label, says);
    }
}
