//! The poster letters of the three big words on the screen (r10 3.0, r01 3.7): BAR FIGHT, K.O.! and the winners'
//! headline. A slab face as on a wooden type poster, squeezed, with a dark foot under it as thick as the letters were
//! cut deep, two tones, a light edge and a light line inside.
//!
//! The letters are Caladea Bold's, drawn once at [`EM`] pixels to the em with a little weight added, side by side in
//! one strip of one bit pixels ([`STRIP`], a PBM picture any viewer opens): the font is copyright 2012 The Caladea
//! Project Authors (<https://github.com/huertatipografica/Caladea>), under the SIL Open Font License 1.1, and so is
//! the strip. A word is set from them at any size, bent and turned, whole pixels all.

use std::ops::Range;

use bf_core::dmath;

use super::paint::{INK, fat, over, shadow};
use crate::bold::px::Surface;
use crate::camera::V3;
use crate::config::BAYER;
use crate::img::Img;

/// The strip of the letters: a PBM picture (P4), a bit a pixel, ink where it is set.
static STRIP: &[u8] = include_bytes!("letters.pbm");
/// The strip's size, and how many pixels its letters' em is.
const STRIP_W: usize = 2741;
const STRIP_H: usize = 111;
const EM: f64 = 112.0;
/// How wide a space is, of the letters' size.
const SPACE: f64 = 0.24;
/// How wide the ink round the letters is, and what they throw on what lies under them: how far right and down, how
/// soft and how dark.
const EDGE: i32 = 2;
const SHADOW: ((i32, i32), usize, f64) = ((3, 6), 3, 0.62);

/// Every letter of the strip, and its columns there.
const LETTERS: [(char, Range<usize>); 42] = [
    ('A', 0..82),
    ('B', 82..155),
    ('C', 155..219),
    ('D', 219..295),
    ('E', 295..360),
    ('F', 360..423),
    ('G', 423..490),
    ('H', 490..572),
    ('I', 572..614),
    ('J', 614..658),
    ('K', 658..739),
    ('L', 739..804),
    ('M', 804..900),
    ('N', 900..979),
    ('O', 979..1053),
    ('P', 1053..1122),
    ('Q', 1122..1196),
    ('R', 1196..1271),
    ('S', 1271..1328),
    ('T', 1328..1399),
    ('U', 1399..1480),
    ('V', 1480..1560),
    ('W', 1560..1676),
    ('X', 1676..1753),
    ('Y', 1753..1828),
    ('Z', 1828..1892),
    ('0', 1892..1955),
    ('1', 1955..2008),
    ('2', 2008..2066),
    ('3', 2066..2126),
    ('4', 2126..2193),
    ('5', 2193..2252),
    ('6', 2252..2314),
    ('7', 2314..2375),
    ('8', 2375..2439),
    ('9', 2439..2501),
    ('.', 2501..2524),
    ('!', 2524..2552),
    ('?', 2552..2602),
    ('-', 2602..2636),
    ('\'', 2636..2656),
    ('&', 2656..2741),
];

/// The tones of a word's letters: their foot, the dark, the middle and the light of their face, and their edge.
pub(super) type Tones = [V3; 5];
/// The red of the bill's title, and the gold of the K.O.
pub(super) const TITLE_RED: Tones = [
    [74.0, 6.0, 20.0],
    [168.0, 12.0, 34.0],
    [234.0, 30.0, 48.0],
    [255.0, 90.0, 72.0],
    [255.0, 210.0, 180.0],
];
pub(super) const KO_GOLD: Tones = [
    [90.0, 28.0, 6.0],
    [224.0, 112.0, 8.0],
    [255.0, 194.0, 28.0],
    [255.0, 240.0, 138.0],
    [255.0, 255.0, 255.0],
];

/// How a word is set in poster letters.
#[derive(Clone, Copy, Debug)]
pub(super) struct Poster {
    /// The letters' size: their em in pixels; and how much they are squeezed across.
    pub(super) size: f64,
    pub(super) wide: f64,
    /// The pixels between two letters.
    pub(super) gap: usize,
    /// How far the word's ends hang under its middle, in pixels (less than none: it is bent like a smile's sign, its
    /// middle up).
    pub(super) arc: f64,
    /// How deep the letters are cut: the pixels of their foot.
    pub(super) depth: i32,
    /// How far the word is turned with the clock, in radians.
    pub(super) turn: f64,
    pub(super) tones: Tones,
}

/// Whether the strip has ink at (`x`, `y`).
fn inked(x: usize, y: usize) -> bool {
    let data = &STRIP[STRIP.len() - STRIP_H * STRIP_W.div_ceil(8)..];
    data[y * STRIP_W.div_ceil(8) + x / 8] & (0x80 >> (x % 8)) != 0
}

impl Poster {
    /// The word `text` set in a row, neither bent nor turned: its ink, and nothing round it. A letter the strip does
    /// not have is left out.
    fn row(&self, text: &str) -> Img<u8> {
        let (kx, ky) = (self.size * self.wide / EM, self.size / EM);
        let h = ((STRIP_H as f64 * ky).round() as usize).max(1);
        let set: Vec<(Range<usize>, usize)> = (text.chars())
            .filter_map(|ch| match LETTERS.iter().find(|(c, _)| *c == ch) {
                Some((_, on)) => Some((on.clone(), ((on.len() as f64 * kx).round() as usize).max(1))),
                None if ch == ' ' => Some((0..0, (self.size * SPACE) as usize)),
                None => None,
            })
            .collect();
        let w: usize = set
            .iter()
            .map(|(on, w)| w + if on.is_empty() { 0 } else { self.gap })
            .sum();
        let mut m: Img<u8> = Img::new(w.max(1), h, 1);
        let mut x0 = 0;
        for (on, w) in set {
            if on.is_empty() {
                x0 += w;
                continue;
            }
            // a pixel is on where the better part of what it covers of the strip is
            let part = |i: usize, n: usize, whole: usize| {
                let at = |i: usize| i as f64 * whole as f64 / n as f64;
                let (a, b) = (at(i), at(i + 1));
                (0..4).map(move |k| (a + (b - a) * (f64::from(k) + 0.5) / 4.0) as usize)
            };
            for y in 0..h {
                for x in 0..w {
                    let hits = part(y, h, STRIP_H)
                        .flat_map(|sy| part(x, w, on.len()).map(move |sx| (sx, sy)))
                        .filter(|&(sx, sy)| inked(on.start + sx, sy))
                        .count();
                    m.row_mut(y)[x0 + x] = u8::from(hits >= 8);
                }
            }
            x0 += w + self.gap;
        }
        cropped(&m)
    }

    /// How far the word set in the row `row` reaches from its middle, bent and turned: across, and up and down.
    fn half(&self, row: &Img<u8>) -> (i32, i32) {
        let (w, h) = (row.w as f64, row.h as f64);
        let (cos, sin) = (dmath::cos(self.turn).abs(), dmath::sin(self.turn).abs());
        let half = |a: f64, b: f64| ((a * cos + b * sin) / 2.0).ceil() as i32 + 2;
        (half(w, h), half(h, w) + self.arc.abs().ceil() as i32)
    }

    /// The box of the frame the word `text` takes with its middle at `c`, its ink edge and its foot with it.
    pub(super) fn takes(&self, text: &str, c: (f64, f64)) -> [i32; 4] {
        let (hw, hh) = self.half(&self.row(text));
        let (mx, my) = (c.0.round() as i32, c.1.round() as i32);
        [
            mx - hw - EDGE,
            my - hh - EDGE,
            mx + hw + 1 + EDGE,
            my + hh + 1 + self.depth.max(0) + EDGE,
        ]
    }

    /// Paints the word `text` with its middle at `c`, at strength `a`, and says which box of the frame it takes
    /// ([`Poster::takes`]).
    pub(super) fn write<S: Surface + ?Sized>(&self, s: &mut S, text: &str, c: (f64, f64), a: f64) -> [i32; 4] {
        let row = self.row(text);
        let (w, h) = (row.w as f64, row.h as f64);
        let (cos, sin) = (dmath::cos(self.turn), dmath::sin(self.turn));
        let (hw, hh) = self.half(&row);
        let (mx, my) = (c.0.round() as i32, c.1.round() as i32);
        let depth = self.depth.max(0);
        let mut m: Img<u8> = Img::new(2 * hw as usize + 1, (2 * hh + 1 + depth) as usize, 1);
        // how far down the letters each pixel's row lies, for their tones
        let mut down = vec![0.0_f64; m.w * m.h];
        for y in 0..m.h {
            for x in 0..m.w {
                let (dx, dy) = (f64::from(x as i32 - hw), f64::from(y as i32 - hh));
                let (u, v) = (dx * cos + dy * sin, -dx * sin + dy * cos);
                let bent = 2.0 * u / w;
                let v = v - self.arc * (1.0 - bent * bent);
                let (i, j) = ((u + w / 2.0).floor(), (v + h / 2.0).floor());
                down[y * m.w + x] = (v + h / 2.0) / h;
                if i >= 0.0 && j >= 0.0 && i < w && j < h {
                    m.row_mut(y)[x] = row.row(j as usize)[i as usize];
                }
            }
        }
        // the letters and their foot under them
        let mut deep = m.clone();
        for y in 0..m.h {
            for x in 0..m.w {
                if m.row(y)[x] != 0 {
                    for q in 1..=depth as usize {
                        if y + q < m.h {
                            deep.row_mut(y + q)[x] = 1;
                        }
                    }
                }
            }
        }
        let at = (mx - hw, my - hh);
        let edge = fat(&deep, EDGE);
        let (off, soft, dark) = SHADOW;
        shadow(s, &edge, (at.0 - EDGE, at.1 - EDGE), off, soft, dark * a);
        over(s, &edge, (at.0 - EDGE, at.1 - EDGE), INK, a);
        over(s, &deep, at, self.tones[0], a);
        let on = |m: &Img<u8>, x: i32, y: i32| {
            x >= 0 && y >= 0 && (x as usize) < m.w && (y as usize) < m.h && m.row(y as usize)[x as usize] != 0
        };
        // three pixels in from their edge, a line of light
        let mut inner = m.clone();
        for _ in 0..3 {
            inner = eroded(&inner);
        }
        let core = eroded(&inner);
        for y in 0..m.h as i32 {
            for x in (0..m.w as i32).filter(|&x| on(&m, x, y)) {
                let line = on(&inner, x, y) && !on(&core, x, y) && !on(&inner, x - 1, y);
                let col = if !on(&m, x - 1, y - 1) || line {
                    self.tones[4]
                } else {
                    self.tone(1.02 - down[y as usize * m.w + x as usize], at.0 + x, at.1 + y)
                };
                s.mix(at.0 + x, at.1 + y, col, a);
            }
        }
        [
            at.0 - EDGE,
            at.1 - EDGE,
            at.0 + m.w as i32 + EDGE,
            at.1 + m.h as i32 + EDGE,
        ]
    }

    /// The face's tone `v` of the way up from its dark (0) to its light (1), dithered at the frame's pixel (`x`, `y`).
    fn tone(&self, v: f64, x: i32, y: i32) -> V3 {
        let bayer = BAYER[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize];
        let step = (v.clamp(0.0, 1.0) * 2.0 + bayer - 0.5).floor().clamp(0.0, 2.0);
        self.tones[1 + step as usize]
    }
}

/// The mask `m` without the empty rows and columns round its ink.
fn cropped(m: &Img<u8>) -> Img<u8> {
    let rows: Vec<usize> = (0..m.h).filter(|&y| m.row(y).iter().any(|&on| on != 0)).collect();
    let cols: Vec<usize> = (0..m.w).filter(|&x| (0..m.h).any(|y| m.row(y)[x] != 0)).collect();
    let (Some(&y0), Some(&y1), Some(&x0), Some(&x1)) = (rows.first(), rows.last(), cols.first(), cols.last()) else {
        return Img::new(1, 1, 1);
    };
    let mut out: Img<u8> = Img::new(x1 - x0 + 1, y1 - y0 + 1, 1);
    for y in 0..out.h {
        out.row_mut(y).copy_from_slice(&m.row(y0 + y)[x0..=x1]);
    }
    out
}

/// The mask `m` a pixel thinner all round.
fn eroded(m: &Img<u8>) -> Img<u8> {
    let mut out = m.clone();
    let on = |x: usize, y: usize| m.row(y)[x] != 0;
    for y in 0..m.h {
        for x in 0..m.w {
            let whole = x > 0 && y > 0 && x + 1 < m.w && y + 1 < m.h;
            let keeps = whole && on(x - 1, y) && on(x + 1, y) && on(x, y - 1) && on(x, y + 1);
            if !keeps {
                out.row_mut(y)[x] = 0;
            }
        }
    }
    out
}
