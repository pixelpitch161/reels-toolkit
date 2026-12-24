//! Every word of the show stands on the same cloth, in the same letters: a slanted ribbon in the fighter's own card pattern
//! with the ring's trim. The names of the specials, K.O., the winner, the question; and the count and FIGHT! as big letters
//! that stand in the ring.

use std::sync::OnceLock;

use bf_core::dmath;
use bf_core::grid::Grid;

use super::super::entrance::px::{
    Area, Px, WI, back_out, bayer, change, clamp01, ease_out, f3, lerp, mixc, mul, paint, paste, put, scaled, sprite,
};
use super::hall::{Kit, hyp, luma, mean_luma, pattern};
use super::letters::{Set, Slab, fit, width};
use super::{INK, Now, panel};
use crate::bold::shared::{BannerAt, BannerParted, banner_words, parts};
use crate::img::{Img, Rgb8};
use crate::ring::PictureCtx;
use crate::title::TitleCard;
use crate::ui::{DrawLog, Kind};

/// Slowly at first.
pub(super) fn ease_in(u: f64) -> f64 {
    let u = clamp01(u);
    u * u * u
}

/// A piece of cloth: whose, how big, how dark, which part of the pattern, and how much of the plain colour lies over it.
pub(super) struct Cloth {
    pub k: Option<usize>,
    pub w: i32,
    pub h: i32,
    pub dark: f64,
    pub from: i32,
    pub plain: f64,
}

impl Cloth {
    pub(super) fn of(k: Option<usize>, w: i32, h: i32, dark: f64, from: i32, plain: f64) -> Cloth {
        Cloth {
            k,
            w,
            h,
            dark,
            from,
            plain,
        }
    }
}

/// Paints it: folds, a line of trim along both edges, a thin hem.
pub(super) fn cloth(kit: &Kit, c: Cloth) -> Img<u8> {
    let look = kit.look;
    let (pat, col) = c.k.map_or((&kit.house, look.cloth), |k| (&kit.pat[k], kit.col[k]));
    let (w, h, col) = (c.w, c.h, f3(col));
    let of = |x: i32, y: i32| pattern(pat, 10 + 2 * x, c.from + 2 * y);
    let mean = mean_luma(w, h, of);
    let fold: Vec<f64> = (0..w)
        .map(|x| {
            let x = f64::from(x);
            0.07 * dmath::sin(x / 15.0 + 1.2 * dmath::sin(x / 37.0))
                + 0.03 * dmath::sin(x / 5.3 + 2.0 * dmath::sin(x / 23.0))
        })
        .collect();
    let t = &look.trim;
    let mut o = sprite(w as usize, h as usize);
    paint(&mut o, Area::new(0, 0, w, h), |x, y| {
        let p = of(x, y);
        let l = luma(p) / mean;
        let v = lerp(1.12, 0.78, f64::from(y) / f64::from((h - 1).max(1))) + fold[x as usize];
        let shade = match y {
            4 => 0.5,
            5 => 0.8,
            y if y == h - 5 => 0.6,
            _ => 1.0,
        };
        let q = std::array::from_fn(|i| lerp(p[i], col[i] * 0.72 * l, c.plain) * c.dark * v * shade);
        Some(match y {
            0 => INK,
            1 => t[3],
            2 => t[2],
            3 => t[1],
            y if y == h - 4 => t[3],
            y if y == h - 3 => t[2],
            y if y == h - 2 => t[0],
            y if y == h - 1 => INK,
            _ => panel::woven(q, x, y),
        })
    });
    o
}

/// Which ends of a ribbon show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ends {
    /// The left one hangs off the picture, or the right one.
    Right,
    Left,
    /// Both show and are folded back behind it.
    Both,
}

/// How far a folded end reaches out.
const FOLD: i32 = 26;

/// A slanted piece of cloth.
fn ribbon(kit: &Kit, k: Option<usize>, (w, h): (i32, i32), slant: f64, ends: Ends, dark: f64) -> Img<u8> {
    let trim = &kit.look.trim;
    let mut q = cloth(kit, Cloth::of(k, w, h, dark, 150, 0.55));
    for y in 0..h {
        for x in 0..w {
            let right = f64::from(w - 1 - x) - f64::from(y) * slant;
            let edge = match ends {
                Ends::Right => right,
                Ends::Left => f64::from(x) - f64::from(y) * slant,
                Ends::Both => right.min(f64::from(x) - f64::from(h - 1 - y) * slant),
            };
            if edge < 0.0 {
                q.px_mut(x as usize, y as usize)[3] = 0;
            } else if edge < 1.2 {
                put(&mut q, x, y, INK);
            } else if edge < 3.2 {
                put(&mut q, x, y, trim[2]);
            }
        }
    }
    if ends != Ends::Both {
        return q;
    }
    let mut o = sprite((w + 2 * FOLD) as usize, h as usize + 5);
    let n = FOLD + 16;
    let back = cloth(kit, Cloth::of(k, n, h, dark * 0.55, 150, 0.55));
    for right in [false, true] {
        for y in 0..h {
            // the end is cut like a swallow's tail
            let notch = 10.0 - (f64::from(y) - f64::from(h) / 2.0).abs() * 20.0 / f64::from(h);
            for x in 0..n {
                if f64::from(x) < notch {
                    continue;
                }
                let c = back.px(x as usize, y as usize);
                let c = if f64::from(x) < notch + 1.0 {
                    INK
                } else {
                    [c[0], c[1], c[2]]
                };
                let at = if right { w + 2 * FOLD - 1 - x } else { x };
                put(&mut o, at, y + 5, c);
            }
        }
    }
    paste(&mut o, &q, FOLD, 0);
    o
}

/// The face and the side of letters in fighter `k`'s light, or in the house's gold.
fn ink_of(kit: &Kit, k: Option<usize>) -> ([Px; 5], Px) {
    let Some(k) = k else {
        return (kit.look.gold, kit.look.gold_side);
    };
    let c = kit.light[k];
    (
        [
            mixc(c, [255, 255, 250], 0.92),
            mixc(c, [255, 254, 247], 0.80),
            mixc(c, [255, 253, 244], 0.62),
            mixc(c, [255, 250, 236], 0.36),
            kit.col[k],
        ],
        mul(kit.col[k], 0.30),
    )
}

// ---------------------------------------------------------------- the specials

/// A special's name on its ribbon: when it comes and goes.
pub(super) struct Move {
    pub k: usize,
    pub t0: f64,
    from: f64,
    to: f64,
    name: String,
    art: Img<u8>,
    word: Slab,
    /// The words are not on it: its look plays with them.
    bare: bool,
    /// How much nearer to its outer end the ball and the name are, for a name that is too long for the safe area.
    out: i32,
    /// Its words stand either side of something in the picture.
    parted: Option<BannerParted>,
    /// Its upper edge.
    y: i32,
}

/// Where the ribbons are: the left fighter's higher, the right one's under it, so two can show at once.
const MOVE_Y: [i32; 2] = [98, 134];
/// The ball on it, and where the name begins, from its outer end.
const BALL_X: i32 = 26;
const BALL_R: f64 = 9.0;
const NAME_X: i32 = 43;
/// The cloth past the name.
const END_X: i32 = 19;

impl Move {
    /// Every special's ribbon. They come and go with the bold banners, and without the bold effects with the moves.
    pub(super) fn all(p: &PictureCtx, kit: &Kit, card: &TitleCard) -> Vec<Move> {
        // (K.O. takes their place)
        let end = |t: f64| t.min(p.t_ko);
        let all: Vec<_> = if p.bold {
            (p.bold_fx.banners.iter())
                .map(|b| (b.who, b.t0, b.t_in, end(b.t1), &b.name, b.low, p.banner_shape(b).parted))
                .collect()
        } else {
            (p.status.iter())
                .map(|(t, k, name)| (*k, *t, *t, end(t + 1.6), name, false, None))
                .collect()
        };
        let ball = [0, 1].map(|k| card.ball_picture(k, 0.0, BALL_R, None, 1.0));
        (all.into_iter())
            .filter(|(_, _, from, to, ..)| *from >= p.show.grid.t_fight && to - from > 0.3)
            .map(|(k, t0, from, to, name, low, parted)| {
                // a name its look plays with is written as the look wants it
                let bare = p.bold
                    && (0..8).any(|i| {
                        p.looks[k]
                            .bold_banner(p, name, f64::from(i) * 0.12)
                            .is_some_and(|q| q.hide > 0 || q.more.is_some())
                    });
                let set = fit(name, 226, Set::new(if low { 21 } else { 18 }, 1.0, 0.12), 14);
                let h = if low { 38 } else { 32 };
                let own = kit.light[k];
                let word = Slab::new(
                    set,
                    [
                        mixc(own, [255, 255, 250], 0.85),
                        mixc(own, [255, 254, 247], 0.72),
                        mixc(own, [255, 253, 244], 0.55),
                        mixc(own, [255, 250, 236], 0.30),
                        own,
                    ],
                    mul(kit.col[k], 0.34),
                );
                let w = if bare {
                    crate::bold::opening::width(name, 2)
                } else {
                    width(name, set)
                };
                let room = crate::config::SAFE.2 - NAME_X;
                let out = (w - room).clamp(0, BALL_X - 13);
                let (long, ball_x) = (w + NAME_X + END_X - out, BALL_X - out);
                // (parted, it reaches past the words on the far side)
                let parted = parted.filter(|_| !bare);
                let long = parted.map_or(long, |q| {
                    let (one, two) = parts(name, q.chars);
                    END_X
                        + if k == 0 {
                            q.from + width(two, set)
                        } else {
                            WI - q.until + width(one, set)
                        }
                });
                let ends = if k == 0 { Ends::Right } else { Ends::Left };
                let mut art = ribbon(kit, Some(k), (long, h), 0.42, ends, 0.60);
                let x = if k == 0 { ball_x } else { long - ball_x };
                for (r, c) in [(12.4, INK), (11.4, kit.look.trim[2]), (10.4, INK)] {
                    paint(&mut art, Area::new(x - 13, 0, x + 14, h), |i, j| {
                        (hyp(f64::from(i - x), f64::from(j - h / 2)) < r).then_some(c)
                    });
                }
                paste(
                    &mut art,
                    &ball[k],
                    x - ball[k].w as i32 / 2,
                    h / 2 - ball[k].h as i32 / 2,
                );
                Move {
                    k,
                    t0,
                    from,
                    to,
                    name: name.clone(),
                    art,
                    word,
                    bare,
                    out,
                    y: MOVE_Y[parted.map_or(k, |q| usize::from(q.y > 120.0))],
                    parted,
                }
            })
            .collect()
    }

    /// Where its left end is at `t`, and how far it is in: 0 to 1.
    fn at(&self, t: f64) -> Option<(i32, f64)> {
        let (u, hold) = (t - self.from, self.to - self.from);
        if !(0.0..hold).contains(&u) {
            return None;
        }
        let k = ease_out(clamp01(u / 0.13)) * (1.0 - ease_in((u - hold + 0.2) / 0.2));
        let w = self.art.w as i32;
        let off = ((1.0 - k) * -f64::from(w + 6)).round() as i32;
        Some((if self.k == 0 { off } else { WI - w - off }, k))
    }

    /// The box it has at `t` when it is there: its whole place from its first moment, so nothing steps aside twice.
    pub(super) fn place(&self, t: f64) -> Option<(f64, f64, f64, f64)> {
        self.at(t)?;
        let (w, y) = (self.art.w as f64, f64::from(self.y));
        let x = if self.k == 0 { 0.0 } else { f64::from(WI) - w };
        Some((x, y, x + w, y + self.art.h as f64))
    }

    pub(super) fn draw(&self, p: &PictureCtx, img: &mut Rgb8, log: &mut DrawLog, t: f64) {
        let Some((x, inside)) = self.at(t) else { return };
        let look = &p.looks[self.k];
        let play = look
            .bold_banner(p, &self.name, (t - self.t0).max(0.0))
            .filter(|_| p.bold);
        let x = x + play.map_or(0, |q| q.shake.round() as i32);
        let (w, h) = (self.art.w as i32, self.art.h as i32);
        let y = self.y;
        let (ball_x, name_x) = (BALL_X - self.out, NAME_X - self.out);
        paste(img, &self.art, x, y);
        let left = self.k == 0;
        if p.bold {
            let (out, inn) = if left { (x, x + w) } else { (x + w, x) };
            let slant = (0.42 * f64::from(h)).round() as i32 * if left { -1 } else { 1 };
            let (at, col) = (|x: i32, y: i32| (f64::from(x), f64::from(y)), p.col[self.k]);
            look.bold_banner_over(
                p,
                img,
                &BannerAt {
                    name: &self.name,
                    u: t - self.from,
                    hold: self.to - self.from,
                    left,
                    body: [at(out, y), at(inn, y), at(inn + slant, y + h), at(out, y + h)],
                    dot: at(if left { x + ball_x } else { x + w - ball_x }, y + h / 2),
                    dot_r: BALL_R,
                    col,
                    deep: crate::bold::deep(col),
                },
            );
        }
        if self.bare {
            if inside > 0.85 {
                let tw = crate::bold::opening::width(&self.name, 2);
                let tx = if left { x + name_x } else { x + w - name_x - tw };
                banner_words(img, log, &self.name, play, 2, (tx, y + (h - 14) / 2));
            }
            return;
        }
        let g = (t - self.from - 0.16) / 0.55;
        let word = Slab {
            gleam: (0.0..1.0).contains(&g).then_some(g),
            ..self.word
        };
        let ty = y + (h - word.set.h) / 2 - 1;
        let mut say = |words: &str, tx: i32| {
            paste(img, &word.paint(words), tx - word.pad(), ty - word.pad());
            if inside > 0.99 {
                let tw = width(words, word.set);
                log.note(tx, ty, tx + tw, ty + word.set.h, Kind::Caption, words);
            }
        };
        if let Some(q) = self.parted {
            // (they ride in with it)
            let by = if left { x } else { x + w - WI };
            let (one, two) = parts(&self.name, q.chars);
            say(one, by + q.until - width(one, word.set));
            say(two, by + q.from);
        } else {
            let tw = width(&self.name, word.set);
            say(&self.name, if left { x + name_x } else { x + w - name_x - tw });
        }
    }
}

// ---------------------------------------------------------------- the count

/// One of the big words, painted once, and once more for every letter that a look may take out of it.
struct Word {
    txt: &'static str,
    slab: Slab,
    /// The middle of it.
    at: (f64, f64),
    art: Vec<OnceLock<Img<u8>>>,
}

/// How big a word that has just come is, for this long.
const LANDS: f64 = 0.10;
/// How long the halves of a word slide apart.
const PARTS: f64 = 0.13;

impl Word {
    fn new(kit: &Kit, txt: &'static str, h: i32, w: i32, at: (f64, f64)) -> Word {
        let set = fit(txt, w, Set::new(h, 1.10, 0.10), 20);
        Word {
            txt,
            slab: Slab {
                line: Some(kit.look.gold_line),
                ..Slab::new(set, kit.look.gold, kit.look.gold_side)
            },
            at,
            art: (0..=txt.chars().count()).map(|_| OnceLock::new()).collect(),
        }
    }

    /// The word without letter `gap`.
    fn art(&self, gap: Option<usize>) -> &Img<u8> {
        let n = gap.map_or(0, |i| i + 1).min(self.art.len() - 1);
        self.art[n].get_or_init(|| self.with(gap, None))
    }

    fn with(&self, gap: Option<usize>, gleam: Option<f64>) -> Img<u8> {
        Slab {
            set: Set {
                skip: gap,
                ..self.slab.set
            },
            gleam,
            ..self.slab
        }
        .paint(self.txt)
    }

    /// Where the upper left corner of its letters is.
    fn corner(&self) -> (i32, i32) {
        let (w, h) = (width(self.txt, self.slab.set), self.slab.set.h);
        (self.at.0 as i32 - w / 2, self.at.1 as i32 - h / 2)
    }

    /// Where letter `i` stands: its middle, and how many pixels it has to a pixel of the series' small letters (7 rows).
    fn letter(&self, i: usize) -> Option<((f64, f64), f64)> {
        let x = self.slab.set.middle(self.txt, i)?;
        let (x0, y0) = self.corner();
        let h = f64::from(self.slab.set.h);
        Some(((f64::from(x0) + x, f64::from(y0) + h / 2.0), h / 7.0))
    }
}

/// The middle of the count in the ring, and how high it stands.
const COUNT_AT: (f64, f64) = (180.0, 286.0);

// ---------------------------------------------------------------- the big ribbon over the ring

/// A line on it: its art, how high its letters are, their pad and the word.
struct Line {
    txt: String,
    slab: Slab,
}

/// A ribbon over the ring with one or two lines.
struct Big {
    art: Img<u8>,
    lines: Vec<Line>,
    y: i32,
    /// How it is called in the log.
    says: String,
}

/// The room between two lines, and over the first one.
const LINE_GAP: i32 = 7;

impl Big {
    /// `lines`: the text, its height, and whose light it has.
    fn new(kit: &Kit, k: Option<usize>, lines: &[(String, i32, Option<usize>)], y: i32, dark: f64) -> Big {
        let lines: Vec<Line> = lines
            .iter()
            .map(|(s, h, own)| {
                let set = fit(s, 300, Set::new(*h, 1.04, 0.12), (*h * 2 / 3).max(12));
                let (face, side) = ink_of(kit, *own);
                Line {
                    txt: s.clone(),
                    slab: Slab::new(set, face, side),
                }
            })
            .collect();
        let h: i32 = lines.iter().map(|l| l.slab.set.h).sum::<i32>() + LINE_GAP * (lines.len() as i32 - 1) + 17;
        let w = lines.iter().map(|l| width(&l.txt, l.slab.set)).max().unwrap_or(0);
        let w = (w + 54).min(338) / 2 * 2;
        Big {
            art: ribbon(kit, k, (w, h), 0.16, Ends::Both, dark),
            says: lines.iter().map(|l| l.txt.as_str()).collect::<Vec<_>>().join(" "),
            lines,
            y,
        }
    }

    /// Its lower end.
    fn foot(&self) -> i32 {
        self.y + self.art.h as i32 - 5
    }

    /// Where it hangs.
    fn stands(&self) -> (f64, f64, f64, f64) {
        let half = self.art.w as f64 / 2.0;
        (
            180.0 - half,
            f64::from(self.y),
            180.0 + half,
            f64::from(self.foot() + 1),
        )
    }

    /// `u`: seconds since it came; `out`: 0 to 1 while it goes. `gap`: a letter that a look has taken from its first line.
    fn draw(&self, img: &mut Rgb8, log: &mut DrawLog, u: f64, out: f64, gap: Option<usize>) {
        let open = back_out(clamp01(u / 0.22), 1.2) * (1.0 - ease_in(out));
        if open <= 0.02 {
            return;
        }
        // it unrolls from its middle
        let half = (self.art.w as f64 / 2.0 * open.min(1.0)) as i32;
        let mid = self.art.w as i32 / 2;
        for y in 0..self.art.h {
            for x in mid - half..mid + half {
                let p = self.art.px(x as usize, y);
                if p[3] > 0 {
                    put(img, 180 - mid + x, self.y + y as i32, [p[0], p[1], p[2]]);
                }
            }
        }
        if out >= 0.35 {
            return;
        }
        let mut y = self.y + LINE_GAP;
        for (i, l) in self.lines.iter().enumerate() {
            let set = l.slab.set;
            let v = u - 0.14 - 0.12 * i as f64;
            if v > 0.0 {
                let g = (v - 0.26 - 0.13 * i as f64).rem_euclid(2.2) / 0.5;
                let slab = Slab {
                    set: Set {
                        skip: gap.filter(|_| i == 0),
                        ..set
                    },
                    gleam: (v > 0.26 && g < 1.0).then_some(g),
                    ..l.slab
                };
                let a = slab.paint(&l.txt);
                let (w, big) = (width(&l.txt, set), 1.0 + 0.9 * (1.0 - v / 0.09).max(0.0));
                if big > 1.02 {
                    let a = scaled(&a, big, big);
                    let (cx, cy) = (180 - a.w as i32 / 2, y + set.h / 2 - a.h as i32 / 2);
                    paste(img, &a, cx, cy);
                } else {
                    let x = 180 - w / 2;
                    paste(img, &a, x - slab.pad(), y - slab.pad());
                    log.note(x, y, x + w, y + set.h, Kind::Caption, &l.txt);
                }
            }
            y += set.h + LINE_GAP;
        }
        if u > 0.22 && out <= 0.0 {
            let w = self.art.w as i32;
            log.note(
                (180 - w / 2).max(crate::config::SAFE.0),
                self.y + LINE_GAP,
                (180 + w / 2).min(crate::config::SAFE.2),
                self.foot() - LINE_GAP,
                Kind::Panel,
                &self.says,
            );
        }
    }

    /// Where letter `i` of its first line stands, as [`Word::letter`] has it.
    fn letter(&self, i: usize) -> Option<((f64, f64), f64)> {
        let l = &self.lines[0];
        let (set, h) = (l.slab.set, f64::from(l.slab.set.h));
        let x = f64::from(180 - width(&l.txt, set) / 2) + set.middle(&l.txt, i)?;
        Some(((x, f64::from(self.y + LINE_GAP) + h / 2.0), h / 7.0))
    }
}

/// How long K.O. stands, and how long a ribbon needs to go.
const KO_FOR: f64 = 1.5;
const GOES: f64 = 0.2;

/// All the big words of one fight.
pub(super) struct Words {
    counts: Vec<Word>,
    ko: Big,
    wins: Big,
    ask: Big,
    answer: Option<(Img<u8>, String)>,
}

impl Words {
    /// `ask`: the lines of the question at the end.
    pub(super) fn new(p: &PictureCtx, kit: &Kit, ask: &[String]) -> Words {
        let g = &p.show.grid;
        let mut wins = Big::new(
            kit,
            Some(kit.win),
            &[
                (kit.names[kit.win].clone(), 25, Some(kit.win)),
                (kit.wins().to_string(), 25, None),
            ],
            90,
            0.86,
        );
        if let Some(c) = p.looks[p.win].wins_colour() {
            // (a colour of its own where the fighter's is too dark to read)
            wins.lines[0].slab.face = super::letters::faces(crate::ring::entrance::px::u3(c));
        }
        let lines: Vec<_> = (ask.iter().enumerate())
            .map(|(i, l)| (l.clone(), if i == 0 { 24 } else { 16 }, None))
            .collect();
        Words {
            counts: (g.count.iter())
                .map(|c| {
                    let fight = c.1 == "FIGHT!";
                    Word::new(kit, c.1, if fight { 60 } else { 86 }, 232, COUNT_AT)
                })
                .collect(),
            ko: Big::new(kit, None, &[("K.O.".to_string(), 62, None)], 91, 0.62),
            wins,
            ask: Big::new(kit, None, &lines, 90, 0.62),
            answer: p.opening.as_ref().and_then(|fx| panel::answer(kit, fx)),
        }
    }

    /// The box of the K.O.'s ribbon.
    pub(super) fn ko_box(&self) -> (f64, f64, f64, f64) {
        self.ko.stands()
    }

    /// The count that is up at `t`: which, for how long, and until when; at fast tempos it leaves in time for the next one.
    fn up(&self, g: &Grid, t: f64) -> Option<(&Word, f64, f64)> {
        let i = g.count.iter().rposition(|c| c.0 <= t)?;
        let u = t - g.count[i].0;
        let until = g
            .count
            .get(i + 1)
            .map_or(0.86, |n| (n.0 - g.count[i].0 - 0.02).min(0.62));
        (u < until).then_some((&self.counts[i], u, until))
    }

    /// The count in the ring: it falls onto the canvas and goes as the card came, cut along the slant.
    pub(super) fn count(&self, img: &mut Rgb8, log: &mut DrawLog, g: &Grid, t: f64, gap: Option<usize>) {
        let Some((w, u, until)) = self.up(g, t) else { return };
        let (h, (cx, cy)) = (f64::from(w.slab.set.h), w.at);
        // its shadow on the canvas
        let wide = if w.txt.len() > 1 { 1.6 } else { 1.0 };
        for (r, k) in [(62.0, 0.20), (50.0, 0.22)] {
            let (rx, ry, y0) = (r * wide, r * 0.30, cy + 0.48 * h);
            change(img, Area::round(cx, y0, rx, ry), |x, y, c| {
                let (dx, dy) = ((f64::from(x) - cx) / rx, (f64::from(y) - y0) / ry);
                let on = dx * dx + dy * dy < 1.0 && bayer(x, y) > 0.35;
                if on { mul(c, 1.0 - k) } else { c }
            });
        }
        let (x0, y0) = w.corner();
        let pad = w.slab.pad();
        let out = (u - until + PARTS) / PARTS;
        if u < LANDS {
            let v = 1.0 - u / LANDS;
            let big = 1.0 + 0.7 * dmath::pow(v, 1.5);
            let a = scaled(w.art(gap), big, big);
            let y = cy - a.h as f64 / 2.0 - 20.0 * v;
            paste(img, &a, (cx - a.w as f64 / 2.0).round() as i32, y.round() as i32);
        } else if out <= 0.0 {
            let shine = (u - 0.12) / 0.4;
            if (0.0..1.0).contains(&shine) {
                paste(img, &w.with(gap, Some(shine)), x0 - pad, y0 - pad);
            } else {
                paste(img, w.art(gap), x0 - pad, y0 - pad);
            }
            let wide = width(w.txt, w.slab.set);
            log.note(x0, y0, x0 + wide, y0 + w.slab.set.h, Kind::Caption, w.txt);
        } else {
            let a = w.art(gap);
            let (hw, hh) = (a.w as f64 / 2.0, a.h as f64 / 2.0);
            let far = 150.0 * ease_in(out) + 6.0;
            for y in 0..a.h {
                for x in 0..a.w {
                    let p = a.px(x, y);
                    if p[3] > 0 {
                        let up = (x as f64 - hw) * 0.842 + (y as f64 - hh) < 0.0;
                        let s = if up { -1.0 } else { 1.0 };
                        put(
                            img,
                            x0 - pad + x as i32 + (s * far * 0.77).round() as i32,
                            y0 - pad + y as i32 + (s * far * 0.64).round() as i32,
                            [p[0], p[1], p[2]],
                        );
                    }
                }
            }
        }
    }

    /// K.O., the winner with what the viewer called, and the question, on ribbons over the ring.
    pub(super) fn big(&self, p: &PictureCtx, (img, log): (&mut Rgb8, &mut DrawLog), now: &Now, gap: Option<usize>) {
        let (t, g) = (now.t, &p.show.grid);
        let ko = t - p.t_ko;
        if !(0.0..g.t_glide - p.t_ko).contains(&ko) {
            return;
        }
        let first = |c: &[bf_core::show::Cap]| c.first().map(|c| c.t0);
        // (after a late K.O. the next words have less time or none)
        let w0 = first(&p.show.cap_wins).unwrap_or(f64::INFINITY).max(p.t_ko + KO_FOR);
        let q0 = first(&p.show.cap_comment).unwrap_or(f64::INFINITY).max(w0);
        let goes = |t0: f64, until: f64| clamp01((t - t0.min(until) + GOES) / GOES);
        if t < w0 {
            let end = p.t_ko + KO_FOR;
            self.ko.draw(img, log, ko, goes(end - 0.02, g.t_glide), gap);
        } else if t < q0 {
            let end = q0 - 0.05;
            let out = goes(end, g.t_glide);
            self.wins.draw(img, log, t - w0, out, None);
            let u = t - w0 - 0.55;
            if let Some((a, line)) = self.answer.as_ref().filter(|_| u >= 0.0 && out <= 0.0) {
                let y = self.wins.foot() + 4 - (10.0 * (1.0 - ease_out(clamp01(u / 0.15)))) as i32;
                let x = 180 - a.w as i32 / 2;
                paste(img, a, x, y);
                log.note(x, y, x + a.w as i32, y + a.h as i32, Kind::Label, line);
            }
        } else {
            self.ask
                .draw(img, log, t - q0, goes(p.question_goes(), g.t_glide), None);
        }
    }

    /// Where letter `i` of the count that is up at `t` stands.
    pub(super) fn count_letter(&self, g: &Grid, t: f64, i: usize) -> Option<((f64, f64), f64)> {
        self.up(g, t)?.0.letter(i)
    }

    /// Where letter `i` of K.O. stands.
    pub(super) fn ko_letter(&self, i: usize) -> Option<((f64, f64), f64)> {
        self.ko.letter(i)
    }
}
