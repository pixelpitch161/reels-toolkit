//! The hall's own letters: tall ones twelve pixels high for names and signs, the same ones as thick slabs for the count
//! and the winner, and the series' 5 x 7 letters for the small print.

use std::sync::OnceLock;

use super::mood::{self, Face, Look};
use super::px::{self, Px, Ramp, bayer, clamp01, mixc, mul, put, tone};
use crate::bold::opening;
use crate::font;
use crate::img::Img;
use crate::ui::NameFace;

/// The height of the tall letters.
pub(super) const TALL_H: i32 = 12;
/// The pixels between two of them.
pub(super) const GAP: i32 = 2;

/// The tall letters, rows from top to bottom; `:n` repeats a row.
const TALL: [(char, &str); 47] = [
    (' ', "...:12"),
    ('!', "##:8|..:2|##:2"),
    ('&', ".###..|##.##.:3|.###..:2|##.##.|##.###|##..##:2|######|.###.#"),
    ('\'', "##:3|#.|..:8"),
    ('+', "......:3|..##..:2|######:2|..##..:2|......:3"),
    (',', "..:9|##:2|#."),
    ('-', "....:5|####:2|....:5"),
    ('.', "..:10|##:2"),
    ('/', "....##:3|...##.:2|..##..:2|.##...:2|##....:3"),
    ('0', ".####.|######|##..##:8|######|.####."),
    ('1', "..##|.###|####|..##:9"),
    (
        '2',
        ".####.|######|##..##:2|....##:2|...##.|..##..|.##...|##....|######:2",
    ),
    (
        '3',
        ".####.|######|##..##|....##:2|..###.:2|....##:2|##..##|######|.####.",
    ),
    ('4', "....##.|...###.|..####.|.##.##.:2|##..##.:2|#######:2|....##.:3"),
    ('5', "######:2|##....:2|#####.|######|....##:3|##..##|######|.####."),
    (
        '6',
        ".####.|######|##..##|##....:2|#####.|######|##..##:3|######|.####.",
    ),
    ('7', "######:2|....##:2|...##.:3|..##..:5"),
    ('8', ".####.|######|##..##:2|.####.:2|##..##:4|######|.####."),
    (
        '9',
        ".####.|######|##..##:3|######|.#####|....##:2|##..##|######|.####.",
    ),
    (':', "..|..|..|##|##|..|..|##|##|..|..|.."),
    ('?', ".####.|######|##..##:2|....##|...##.|..##..:2|......:2|..##..:2"),
    ('A', ".####.|######|##..##:4|######:2|##..##:4"),
    ('B', "#####.|######|##..##:3|#####.:2|##..##:3|######|#####."),
    ('C', ".####.|######|##..##:2|##....:4|##..##:2|######|.####."),
    ('D', "#####.|######|##..##:8|######|#####."),
    ('E', "######:2|##....:3|#####.:2|##....:3|######:2"),
    ('F', "######:2|##....:3|#####.:2|##....:5"),
    ('G', ".####.|######|##..##:2|##....|##.###:2|##..##:3|######|.####."),
    ('H', "##..##:5|######:2|##..##:5"),
    ('I', "##:12"),
    ('J', "....##:8|##..##:2|######|.####."),
    ('K', "##..##:3|##.##.:2|####..:2|##.##.:2|##..##:3"),
    ('L', "##....:10|######:2"),
    ('M', "##....##|###..###:2|########:2|##.##.##:3|##....##:4"),
    ('N', "##...##:2|###..##:2|####.##:2|##.####:2|##..###:2|##...##:2"),
    ('O', ".####.|######|##..##:8|######|.####."),
    ('P', "#####.|######|##..##:4|######|#####.|##....:4"),
    ('Q', ".####.|######|##..##:7|##.###|######|.###.#"),
    ('R', "#####.|######|##..##:3|######|#####.|##.##.:2|##..##:3"),
    (
        'S',
        ".####.|######|##..##|##....:2|#####.|.#####|....##:2|##..##|######|.####.",
    ),
    ('T', "######:2|..##..:10"),
    ('U', "##..##:10|######|.####."),
    ('V', "##..##:8|.####.:2|..##..:2"),
    ('W', "##....##:4|##.##.##:3|########:2|###..###:2|##....##"),
    ('X', "##..##:4|.####.|..##..:2|.####.|##..##:4"),
    ('Y', "##..##:4|######|.####.|..##..:6"),
    ('Z', "######:2|....##:2|...##.:2|..##..:2|.##...|##....|######:2"),
];

/// One tall letter: its width and its twelve rows, the leftmost pixel in the highest of the `w` bits.
#[derive(Clone, Copy, Debug)]
struct Glyph {
    w: i32,
    rows: [u16; TALL_H as usize],
}

impl Glyph {
    fn on(&self, x: i32, y: i32) -> bool {
        (0..self.w).contains(&x) && (0..TALL_H).contains(&y) && (self.rows[y as usize] >> (self.w - 1 - x)) & 1 == 1
    }
}

fn glyphs() -> &'static [Option<Glyph>; 128] {
    static TABLE: OnceLock<[Option<Glyph>; 128]> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut out = [None; 128];
        for (ch, art) in TALL {
            let (mut w, mut rows, mut n) = (0, [0u16; TALL_H as usize], 0);
            for part in art.split('|') {
                let (row, times) = part.split_once(':').unwrap_or((part, "1"));
                w = row.len() as i32;
                let bits = row.bytes().fold(0, |b, c| (b << 1) | u16::from(c == b'#'));
                for _ in 0..times.parse().unwrap_or(1) {
                    rows[n] = bits;
                    n += 1;
                }
            }
            debug_assert_eq!(n, rows.len(), "{ch}");
            out[ch as usize] = Some(Glyph { w, rows });
        }
        out
    })
}

fn glyph(ch: char) -> Option<&'static Glyph> {
    glyphs().get(ch.to_ascii_uppercase() as usize)?.as_ref()
}

/// The width of a word in tall letters `sc` times their size.
pub(super) fn tall_w(s: &str, sc: i32) -> i32 {
    let w: i32 = s.chars().filter_map(glyph).map(|g| g.w + GAP).sum();
    (w - GAP).max(0) * sc
}

/// Where a word stands: from its left end, round its middle, or up to its right end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ring) enum Hang {
    Left,
    Mid,
    Right,
}

impl Hang {
    fn start(self, x: i32, w: i32) -> i32 {
        match self {
            Hang::Left => x,
            Hang::Mid => x - w / 2,
            Hang::Right => x - w,
        }
    }
}

/// How the tall letters are drawn: the upper colour, the lower one, the outline, and how thick their side is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ink {
    pub top: Px,
    pub foot: Px,
    pub out: Option<Px>,
    pub side: Option<(i32, Px)>,
}

impl Ink {
    pub(super) fn shaded(top: Px, foot: Px) -> Ink {
        Ink {
            top,
            foot,
            out: None,
            side: None,
        }
    }

    pub(super) fn plain(c: Px) -> Ink {
        Ink::shaded(c, c)
    }

    pub(super) fn out(self, c: Px) -> Ink {
        Ink { out: Some(c), ..self }
    }

    pub(super) fn side(self, n: i32, c: Px) -> Ink {
        Ink {
            side: Some((n, c)),
            ..self
        }
    }

    /// Words on a cloth: pale, going into the fighter's light, with a side in its deep shade.
    pub(super) fn on_cloth(light: Px, tint: Px) -> Ink {
        Ink::shaded([255, 253, 244], mixc(light, [255, 255, 255], 0.35))
            .out([14, 8, 20])
            .side(1, mul(tint, 0.28))
    }
}

/// The middle of letter `i` of a word in tall letters, from the word's left end.
pub(super) fn tall_mid(s: &str, i: usize) -> Option<f64> {
    let mut x = 0;
    for (n, g) in s.chars().filter_map(glyph).enumerate() {
        if n == i {
            return Some(f64::from(x) + f64::from(g.w) / 2.0);
        }
        x += g.w + GAP;
    }
    None
}

/// Draws a word in tall letters. `slope` says how many pixels lower a letter stands whose middle is at a column (the
/// letters stay upright).
pub(super) fn tall(img: &mut Img<u8>, s: &str, (x, y): (i32, i32), hang: Hang, ink: Ink, slope: &dyn Fn(f64) -> f64) {
    let mut todo: Vec<(&Glyph, i32, i32)> = Vec::new();
    let mut cx = hang.start(x, tall_w(s, 1));
    for g in s.chars().filter_map(glyph) {
        let dy = slope(f64::from(cx) + f64::from(g.w) / 2.0).round() as i32;
        todo.push((g, cx, y + dy));
        cx += g.w + GAP;
    }
    let side = ink.side.map_or(0, |s| s.0);
    if let Some(c) = ink.out {
        for &(g, gx, gy) in &todo {
            for ry in -1..=TALL_H {
                for rx in -1..=g.w {
                    if (-1..=1).any(|a| (-1..=1).any(|b| g.on(rx + a, ry + b))) {
                        for e in 0..=side {
                            put(img, gx + rx + e / 2, gy + ry + e, c);
                        }
                    }
                }
            }
        }
    }
    let mut fill = |ex: i32, ey: i32, col: &dyn Fn(i32) -> Px| {
        for &(g, gx, gy) in &todo {
            for ry in 0..TALL_H {
                let c = col(ry);
                for rx in 0..g.w {
                    if g.on(rx, ry) {
                        put(img, gx + rx + ex, gy + ry + ey, c);
                    }
                }
            }
        }
    };
    if let Some((n, c)) = ink.side {
        for e in (1..=n).rev() {
            fill(e / 2, e, &|_| c);
        }
    }
    fill(0, 0, &|ry| {
        let v = f64::from(ry) / f64::from(TALL_H - 1);
        mixc(ink.top, ink.foot, clamp01((v * 5.0).floor() / 4.0))
    });
}

// ---------------------------------------------------------------- a fighter's name on its sign

/// The width of a letter on a sign, without the room after it.
pub(crate) fn name_letter_w(face: NameFace, ch: char) -> i32 {
    match (face, ch) {
        (NameFace::Tall, _) => glyph(ch).map_or(0, |g| g.w),
        (NameFace::Narrow, ' ') => 2,
        _ => font::ADV - 1,
    }
}

/// How far the next letter stands from this one.
pub(crate) fn name_step(face: NameFace, ch: char) -> i32 {
    name_letter_w(face, ch) + if face == NameFace::Tall { GAP } else { 1 }
}

/// Whether a pixel of a letter is set: the tall one's own, or the series' small one drawn out to the tall ones' height.
fn name_on(face: NameFace, ch: char, m: &Img<u8>, x: i32, y: i32) -> bool {
    match face {
        NameFace::Tall => glyph(ch).is_some_and(|g| g.on(x, y)),
        _ => {
            let row = y * 7 / TALL_H;
            y >= 0 && x >= 0 && x < m.w as i32 && row < m.h as i32 && m.data[row as usize * m.w + x as usize] > 0
        }
    }
}

/// Draws one letter of a name, its upper left corner at `(x, y)`: shaded from `top` to `foot`, with an outline.
pub(crate) fn name_letter(img: &mut Img<u8>, face: NameFace, ch: char, (x, y): (i32, i32), [top, foot, out]: [Px; 3]) {
    let m = font::text_mask(ch.encode_utf8(&mut [0; 4]), 1);
    let w = name_letter_w(face, ch);
    let on = |a: i32, b: i32| (0..TALL_H).contains(&b) && name_on(face, ch, &m, a, b);
    for b in -1..=TALL_H {
        for a in -1..=w {
            if on(a, b) {
                let v = f64::from(b) / f64::from(TALL_H - 1);
                put(img, x + a, y + b, mixc(top, foot, clamp01((v * 5.0).floor() / 4.0)));
            } else if (-1..=1).any(|i| (-1..=1).any(|j| on(a + i, b + j))) {
                put(img, x + a, y + b, out);
            }
        }
    }
}

/// Draws a name on a sign, each letter as much lower as `lows` says. The letters `lit.0..lit.1` have the colour `lit.2`.
#[allow(clippy::too_many_arguments)]
pub(super) fn name(
    img: &mut Img<u8>,
    face: NameFace,
    s: &str,
    (x, y): (i32, i32),
    hang: Hang,
    ink: Ink,
    lows: &[i32],
    lit: Option<(usize, usize, Px)>,
) {
    let mut cx = hang.start(x, face.width(s));
    for (i, ch) in s.chars().enumerate() {
        let own = lit.filter(|l| (l.0..l.1).contains(&i)).map(|l| [l.2, mul(l.2, 0.8)]);
        let [top, foot] = own.unwrap_or([ink.top, ink.foot]);
        name_letter(img, face, ch, (cx, y + lows[i]), [top, foot, ink.out.unwrap_or(foot)]);
        cx += name_step(face, ch);
    }
}

/// The letters all stand on one level.
pub(super) fn level(_: f64) -> f64 {
    0.0
}

/// The width of a line in the series' small letters.
pub(in crate::ring) fn small_w(s: &str, sc: i32) -> i32 {
    (s.chars().count() as i32 * font::ADV - 1).max(0) * sc
}

/// Draws a line in the series' small letters (5 x 7, times `sc`), with an outline if `out` has a colour.
pub(in crate::ring) fn small(
    img: &mut Img<u8>,
    s: &str,
    (x, y): (i32, i32),
    hang: Hang,
    sc: i32,
    c: Px,
    out: Option<Px>,
) {
    if s.is_empty() {
        return;
    }
    let s = s.to_uppercase();
    let m = opening::mask(&s, sc.max(1) as u32);
    let (w, h) = (m.w as i32, m.h as i32);
    let x = hang.start(x, small_w(&s, sc));
    let on = |a: i32, b: i32| a >= 0 && b >= 0 && a < w && b < h && m.data[(b * w + a) as usize] > 0;
    if let Some(o) = out {
        for b in -1..=h {
            for a in -1..=w {
                if (-1..=1).any(|i| (-1..=1).any(|j| on(a + i, b + j))) {
                    put(img, x + a, y + b, o);
                }
            }
        }
    }
    for b in 0..h {
        for a in 0..w {
            if on(a, b) {
                put(img, x + a, y + b, c);
            }
        }
    }
}

/// The clear border round a slab word, and how far its side reaches down.
pub(super) const SLAB_PAD: i32 = 4;

/// A word as thick slabs: each pixel of its tall letters is `sc` pixels wide, with a lit upper edge, a dark lower one
/// and a side below. `ramps` colours its left and its right half.
pub(super) fn slab(look: &Look, txt: &str, sc: i32, ramps: [&Ramp; 2]) -> Img<u8> {
    slab_without(look, txt, sc, ramps, None)
}

/// [`slab`] with nothing where letter `gap` would stand; the others keep their places.
pub(super) fn slab_without(look: &Look, txt: &str, sc: i32, ramps: [&Ramp; 2], gap: Option<usize>) -> Img<u8> {
    let depth = sc + 1;
    let (mw, mh) = (tall_w(txt, sc), TALL_H * sc);
    let (w, h) = (mw + 2 * SLAB_PAD + depth / 2 + 1, mh + 2 * SLAB_PAD + depth);
    let mut face = vec![false; (w * h) as usize];
    let mut cx = SLAB_PAD;
    for (i, g) in txt.chars().filter_map(glyph).enumerate() {
        for y in 0..mh {
            for x in 0..g.w * sc {
                if gap != Some(i) && g.on(x / sc, y / sc) {
                    face[((y + SLAB_PAD) * w + cx + x) as usize] = true;
                }
            }
        }
        cx += (g.w + GAP) * sc;
    }
    let at = |m: &[bool], x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && m[(y * w + x) as usize];
    let whole = |f: &dyn Fn(i32, i32) -> bool| -> Vec<bool> { (0..w * h).map(|i| f(i % w, i / w)).collect() };
    let body = whole(&|x, y| (0..=depth).any(|e| at(&face, x - e / 2, y - e)));
    let ink = whole(&|x, y| (-2..=2).any(|a| (-2..=2).any(|b| at(&body, x + a, y + b))));
    let mut o = px::sprite(w as usize, h as usize);
    let n = (sc / 3).max(1);
    px::paint(&mut o, px::Area::new(0, 0, w, h), |x, y| {
        if !at(&ink, x, y) {
            return None;
        }
        let ramp = ramps[usize::from(x >= w / 2)];
        let pick = |v: f64| tone(clamp01(v), ramp, 0.55, x, y);
        Some(if at(&face, x, y) {
            let v = clamp01(f64::from(y - SLAB_PAD) / f64::from(mh - 1));
            let f = if (v - 0.5).abs() < 0.5 / 12.0 {
                0.98
            } else if v < 0.5 {
                1.0 - 0.34 * v
            } else {
                0.72 - 0.30 * (v - 0.5)
            };
            if sc >= 2 && !(at(&face, x, y - n) && at(&face, x - n, y)) {
                pick(0.99)
            } else if sc >= 2 && !(at(&face, x, y + n) && at(&face, x + n, y)) {
                pick(0.46)
            } else {
                painted(look.face, f, v, (x, y), &pick)
            }
        } else if !at(&body, x, y) {
            look.ink
        } else if at(&body, x, y + 1) {
            pick(if (x + y) % 2 == 0 { 0.26 } else { 0.36 })
        } else {
            pick(0.52)
        })
    });
    if look.caps && sc >= 2 {
        // snow lies on every letter
        for y in 0..h {
            for x in 0..w {
                if at(&face, x, y) && !at(&face, x, y - 1) {
                    let deep = f64::from(sc / 2) * (0.4 + 0.8 * px::rnd([3, i64::from(x), i64::from(w)]));
                    for e in (-1 - sc / 3)..=(sc / 2).max(1) {
                        if f64::from(e) < deep {
                            put(&mut o, x, y + e, if e < 1 { [255, 255, 255] } else { [206, 222, 250] });
                        }
                    }
                }
            }
        }
    }
    o
}

/// The face of a slab letter at height `v` (0 top, 1 foot), `f` bright: plain, or as the mood paints it.
fn painted(face: Face, f: f64, v: f64, (x, y): (i32, i32), pick: &dyn Fn(f64) -> Px) -> Px {
    match face {
        // hot at the foot, dark at the top
        Face::Hot if bayer(x, y) < (v - 0.62) / 0.38 => tone(0.55 + 0.4 * v, &mood::HOT, 0.5, x, y),
        // gold, with the fighter's colour in its lower half
        Face::Gold if v < 0.46 => tone(clamp01(f), &mood::GOLD_FACE, 0.5, x, y),
        // a sign painter's: cream above, colour under a clean edge
        Face::Paint if v < 0.42 => tone(clamp01(f), &mood::CREAM, 0.4, x, y),
        Face::Paint => pick(if v < 0.5 { 0.2 } else { 0.66 }),
        Face::Plain | Face::Hot | Face::Gold => pick(f),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ring::venue::Mood;

    #[test]
    fn a_word_is_as_wide_as_it_says() {
        for s in ["HORN", "CONTRA-ALTO CLARINET", "K.O.", "1000"] {
            let w = tall_w(s, 1);
            let mut img = px::sprite(w as usize + 20, 30);
            tall(&mut img, s, (10, 8), Hang::Left, Ink::plain([255, 255, 255]), &level);
            let cols: Vec<usize> = (0..img.w)
                .filter(|&x| (0..img.h).any(|y| img.px(x, y)[3] > 0))
                .collect();
            assert_eq!((cols[0], cols[cols.len() - 1]), (10, 10 + w as usize - 1), "{s}");
        }
    }

    #[test]
    fn there_is_a_letter_for_everything_a_name_can_hold() {
        for c in ('A'..='Z').chain('0'..='9').chain(" -.!?'&,:/+".chars()) {
            assert!(glyph(c).is_some(), "no tall {c:?}");
        }
    }

    #[test]
    fn a_slab_word_has_a_lit_face_and_a_dark_outline() {
        let r = px::ramp_of([240, 180, 40]);
        for mood in Mood::ALL {
            let look = Look::of(mood);
            let o = slab(look, "3", 9, [&r, &r]);
            assert_eq!(o.w as i32, tall_w("3", 9) + 2 * SLAB_PAD + 6);
            let has = |c: Px| o.data.as_chunks::<4>().0.iter().any(|p| p[3] == 255 && p[..3] == c);
            assert!(has(look.ink) && has(r[2]), "{mood:?}");
        }
    }
}
