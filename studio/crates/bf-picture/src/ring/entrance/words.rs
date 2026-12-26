//! The big words that stand in the ring: 3, 2, 1, FIGHT! and K.O. They fall in, stand there on their feet with a shadow and
//! fly out again.

use std::sync::OnceLock;

use bf_core::grid::Grid;

use super::hall::Kit;
use super::letters::{SLAB_PAD, TALL_H, slab_without, tall_mid, tall_w};
use super::px::Ramp;
use super::show::{Stay, stand, standing};
use crate::img::{Img, Rgb8};
use crate::ui::{DrawLog, Kind};

/// One word, painted once, and once more for every letter that a look may take out of it.
struct Word {
    txt: &'static str,
    sc: i32,
    /// The middle of its feet.
    at: (f64, f64),
    art: Vec<OnceLock<Img<u8>>>,
}

/// The words of one fight.
pub(super) struct Words {
    counts: Vec<Word>,
    ko: Word,
}

/// K.O. stands for this long, from this moment after it.
const KO_FROM: f64 = 0.02;
const KO_FOR: f64 = 1.48;

impl Word {
    fn new(txt: &'static str, sc: i32, at: (f64, f64)) -> Word {
        Word {
            txt,
            sc,
            at,
            art: (0..=txt.chars().count()).map(|_| OnceLock::new()).collect(),
        }
    }

    /// The word without letter `gap`.
    fn art(&self, kit: &Kit, ramps: [&Ramp; 2], gap: Option<usize>) -> &Img<u8> {
        let n = gap.map_or(0, |i| i + 1).min(self.art.len() - 1);
        self.art[n].get_or_init(|| slab_without(kit.look, self.txt, self.sc, ramps, gap))
    }

    fn draw(&self, img: &mut Rgb8, log: &mut DrawLog, art: &Img<u8>, s: Stay) {
        let (x, y) = stand(img, art, self.at, s);
        if s.drop <= s.d && s.d <= s.out {
            let (x, y) = (x.round() as i32 + SLAB_PAD, y.round() as i32 + SLAB_PAD);
            let (w, h) = (tall_w(self.txt, self.sc), TALL_H * self.sc);
            log.note(x, y, x + w, y + h, Kind::Caption, self.txt);
        }
    }

    /// Where letter `i` stands: its middle, and how many pixels it has to a pixel of the series' small letters (7 rows).
    fn letter(&self, i: usize, s: Stay) -> Option<((f64, f64), f64)> {
        let mid = f64::from(SLAB_PAD) + tall_mid(self.txt, i)? * f64::from(self.sc);
        let depth = self.sc + 1;
        let w = tall_w(self.txt, self.sc) + 2 * SLAB_PAD + depth / 2 + 1;
        let h = TALL_H * self.sc + 2 * SLAB_PAD + depth;
        let (at, wide, high) = standing((f64::from(w), f64::from(h)), self.at, s);
        let y = f64::from(SLAB_PAD) + f64::from(TALL_H * self.sc) / 2.0;
        Some(((at.0 + mid * wide, at.1 + y * high), f64::from(TALL_H * self.sc) / 7.0))
    }
}

impl Words {
    pub(super) fn new(g: &Grid) -> Words {
        let one = |txt: &'static str| match txt {
            "FIGHT!" => Word::new(txt, 6, (180.0, 360.0)),
            _ => Word::new(txt, 9, super::KO_AT),
        };
        Words {
            counts: g.count.iter().map(|c| one(c.1)).collect(),
            ko: Word::new("K.O.", 8, super::KO_AT),
        }
    }

    /// The count that is up at `t` and how long it stays; at fast tempos it leaves in time for the next one.
    fn count(&self, g: &Grid, t: f64) -> Option<(&Word, Stay, f64)> {
        let i = g.count.iter().rposition(|c| c.0 <= t)?;
        let d = t - g.count[i].0;
        let (drop, out, until): (f64, f64, f64) = match g.count.get(i + 1) {
            None => (0.10, 0.62, 0.86),
            Some(next) => {
                let room = next.0 - g.count[i].0;
                let (out, until) = if room > 1.5 * g.beat {
                    (0.5, 0.62)
                } else {
                    (0.33, 0.415)
                };
                (0.09, f64::min(out, room - 0.12), f64::min(until, room - 0.02))
            }
        };
        (d < until).then_some((&self.counts[i], Stay { d, drop, out }, until))
    }

    /// Draws the count or K.O., whichever is up. `gap`: the letter of a word that a look has taken.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw(
        &self,
        kit: &Kit,
        img: &mut Rgb8,
        log: &mut DrawLog,
        g: &Grid,
        (t, ko): (f64, f64),
        gap: &dyn Fn(&str) -> Option<usize>,
    ) {
        if let Some((w, stay, _)) = self.count(g, t) {
            w.draw(img, log, w.art(kit, [&kit.ramp[0], &kit.ramp[1]], gap(w.txt)), stay);
        }
        let d = ko - KO_FROM;
        if (0.0..KO_FOR).contains(&d) {
            let own = &kit.ramp[kit.win];
            let stay = Stay {
                d,
                drop: 0.12,
                out: 1.18,
            };
            self.ko.draw(img, log, self.ko.art(kit, [own, own], gap("K.O.")), stay);
        }
    }

    /// Where letter `i` of the count that is up at `t` stands.
    pub(super) fn count_letter(&self, g: &Grid, t: f64, i: usize) -> Option<((f64, f64), f64)> {
        let (w, stay, _) = self.count(g, t)?;
        w.letter(i, stay)
    }

    /// Where letter `i` of K.O. stands once it has landed.
    pub(super) fn ko_letter(&self, i: usize) -> Option<((f64, f64), f64)> {
        self.ko.letter(
            i,
            Stay {
                d: 1.0,
                drop: 0.12,
                out: 1.18,
            },
        )
    }
}
