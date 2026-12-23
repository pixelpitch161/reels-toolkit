//! A special standing out on screen (design 6, and the first version's 5.8 XV1, 6.2 and N4; the kit's `wallTake11` and
//! `banners7`): its side's colour takes over the LED wall while its name stands on the side banner or on the wall. These
//! are the only words of the play, and never over the floor.
//!
//! A name comes as its fighter's turn starts and goes [`STAYS`] beats after its hit, as the next special's turn starts, or
//! with the K.O.: at one bar a turn no two ever overlap, and an ability has none. IDENTITY CRISIS has two, one after the
//! other: its own, and from [`COPIES`] beats before its hit the one it plays back.
//!
//! The side banner holds one place (as boxing's N4): the band just under the top bar, over the strip of the LED wall the
//! camera keeps in view ([`WALL_SHOWN`]). While it is in, it IS the wall's name: the wall keeps its colour and rays but not
//! its own words, so the name shows once. Where the camera does not keep the wall under the ribbon all the while, or a ball
//! gets into its way, the wall says the name itself ([`Banners::wall_name`]); where the wall shows too little for that, as on
//! narrow and deep stages, or somebody stands before it, the banner carries it all the same.
//!
//! The LED wall's words (a special's name here, the K.O. and the winners in [`super::cards`]) stand in the part of the
//! wall the frame shows below the top bar, sized to fit it ([`wall_words`]), in lit cells on the wall's own face
//! ([`super::led::Led::speak`]), behind whoever stands before it, and are filed in the draw log. A takeover never fills
//! the wall with the K.O.'s gold ([`take_colour`]).

use std::ops::RangeInclusive;

use bf_core::dmath;
use bf_dive::kit::Slot;
use bf_dive::lineup::Kind as MatchKind;
use bf_dive::record::{Match, Turn, What, move_name};

use super::camera::{CamKey, WALL_SHOWN, cam_at};
use super::cards::WALL_GOLD;
use super::fighters::seg;
use super::geo::Geo;
use super::hud::Paint;
use super::neon::{Sign, banded, sheen, tinted};
use super::numbers::{NameAt, OnScreen};
use super::pen::{INK, Pen, mix};
use crate::bold::px;
use crate::bold::shared::words_x;
use crate::boxlook::View;
use crate::camera::V3;
use crate::config::{SAFE, SAFE_BUTTONS, W, safe_overshoot, safe_x1};
use crate::font;
use crate::img::{Img, Rgb8};
use crate::ui::{DrawLog, Kind};

const WHITE: V3 = [255.0, 255.0, 255.0];
/// How long after its hit a special's name stays, and how long before it IDENTITY CRISIS says whose special it plays,
/// beats.
const STAYS: f64 = 2.0;
const COPIES: f64 = 1.0;
/// The takeover fades in over this long, and out.
const TAKE_FADE: f64 = 0.3;
/// How fine the camera is read for a name's place: every frame at 60 frames a second, and so every frame at 30
/// (frame `f` is at `f / fps` seconds, as the picture times it).
const FPS: f64 = 60.0;
/// A name that would show shorter than this is left out: too short to read.
const SHORTEST: f64 = 0.5;
/// The foot of the top bar ([`super::hud`]: its names, tokens and LV2, LV3 and LOW pills from the safe zone's top):
/// the banner keeps below it.
pub(super) const TOP_BAR: f64 = 152.0;
/// The wall's words keep this far in from the edges of the part of it that shows.
const WALL_PAD: f64 = 3.0;
/// A colour reads as the K.O.'s gold when its hue is within this many degrees of that wall's ([`WALL_GOLD`]), it is at
/// least [`GOLD_BRIGHT`] bright (its brightest channel, 0 to 1) and at least [`GOLD_SAT`] saturated.
const GOLD_HUE: f64 = 20.0;
const GOLD_BRIGHT: f64 = 0.5;
const GOLD_SAT: f64 = 0.25;
/// A takeover whose colour would read as gold fills the wall with this: the red-orange of embers, with the gold only in
/// the light that moves over it.
const EMBER: V3 = [246.0, 78.0, 16.0];
/// Ruling 51: a side banner shows only where the LED wall's top on the screen is at most this far under the
/// ribbon's top ([`TOP_BAR`]) in every frame of its window, so the ribbon lies over the wall.
const OVER_WALL: f64 = 4.0;
/// The side banner's ribbon is at most this high: it keeps inside the wall's strip the camera keeps.
const RIBBON_MOST: f64 = WALL_SHOWN - 2.0;

/// Where a special's name shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum On {
    /// On its side banner: then the banner is its name, and the wall shows no words of its own.
    Banner,
    /// On the LED wall.
    Wall,
}

/// One special as it stands out.
#[derive(Clone, Debug, PartialEq)]
struct Take {
    /// Its turn's number in the record.
    sn: u32,
    /// Its big beat.
    one: f64,
    /// When it goes.
    until: f64,
    /// Whether the K.O. cuts it short: then it stands whole until that and is gone with it (N3).
    at_ko: bool,
    /// Its names and from when on each shows, the first from its turn's start on.
    names: Vec<(f64, String)>,
    /// Who plays it.
    who: usize,
    /// Whether its banner comes from the right.
    right: bool,
    /// Whether it is a LOW special (a bigger banner).
    low: bool,
    on: On,
}

impl Take {
    /// When it comes: its turn's start.
    fn from(&self) -> f64 {
        self.names[0].0
    }

    /// Which of its names shows at `t`.
    fn name(&self, t: f64) -> usize {
        self.names.iter().rposition(|n| n.0 <= t).unwrap_or(0)
    }

    /// Until when its name `i` shows.
    fn name_until(&self, i: usize) -> f64 {
        self.names.get(i + 1).map_or(self.until, |n| n.0)
    }

    /// Every frame it stands on.
    fn frames(&self) -> impl Iterator<Item = f64> + use<> {
        let (from, until) = ((self.from() * FPS).ceil() as i64, (self.until * FPS).ceil() as i64);
        (from..until).map(|f| f as f64 / FPS)
    }
}

/// Words on the LED wall as the screen shows them: the top left of their letters, a font pixel's size (whole screen
/// pixels), their box on the screen (with their edge, if they have one), and on how many lines they
/// stand ([`WallWords::lines`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct WallWords {
    pub at: (f64, f64),
    pub cell: f64,
    pub bx: [i32; 4],
    pub rows: usize,
}

impl WallWords {
    /// The lines `text` stands in, each with the top left of its letters.
    pub fn lines<'a>(&self, text: &'a str) -> Vec<(&'a str, (f64, f64))> {
        let lines = broken(text, self.rows).unwrap_or_else(|| vec![text]);
        let wide = |s: &str| font_wide(s.chars().count());
        let most = lines.iter().map(|s| wide(s)).fold(0.0, f64::max);
        (0..)
            .zip(lines)
            .map(|(i, s)| {
                let x = self.at.0 + ((most - wide(s)) / 2.0 * self.cell).round();
                (s, (x, self.at.1 + f64::from(i) * LINE_STEP * self.cell))
            })
            .collect()
    }
}

/// `text` on `rows` lines: all of it; its last word under the rest; the rest on more lines of its own, as even as they get.
/// Several names part only after a plus. None when it has too few words.
fn broken(text: &str, rows: usize) -> Option<Vec<&str>> {
    if rows <= 1 {
        return Some(vec![text]);
    }
    let (over, under) = text.rsplit_once(' ')?;
    let mut lines = spread(over, rows - 1, if over.contains(" + ") { "+ " } else { " " })?;
    lines.push(under);
    Some(lines)
}

/// `text` on `rows` lines as even as they get, each but the last ending with `end` (without its space). None when it has too
/// few of them.
fn spread<'a>(text: &'a str, rows: usize, end: &str) -> Option<Vec<&'a str>> {
    if rows <= 1 {
        return Some(vec![text]);
    }
    let ways = text.match_indices(end).filter_map(|(i, _)| {
        let next = i + end.len();
        let mut lines = vec![&text[..next - 1]];
        lines.extend(spread(&text[next..], rows - 1, end)?);
        Some(lines)
    });
    ways.min_by_key(|lines| lines.iter().map(|l| l.chars().count()).max())
}

/// How wide `chars` characters of the pixel font are, in font pixels; and from one line of words on the wall to the next.
fn font_wide(chars: usize) -> f64 {
    (chars * 6).saturating_sub(1).max(1) as f64
}
const LINE_STEP: f64 = 9.0;

/// The part of the LED wall the frame shows through `view`: below `top` (the top bar's foot while there is one), inside
/// the safe zone.
pub(super) fn wall_window(geo: &Geo, view: &View, top: f64) -> (f64, f64, f64, f64) {
    let (x0, y0, x1, y1) = geo.wall_box(view);
    (
        x0.max(f64::from(SAFE.0)),
        y0.max(top).max(f64::from(SAFE.1)),
        x1.min(f64::from(SAFE.2)),
        y1.min(f64::from(SAFE.3)),
    )
}

/// Where `text` (the pixel font, 7 pixels high) stands on the LED wall seen through `view`: in the part of it that shows
/// below `top` ([`wall_window`]), as big as fits with its dark edge round it (half a cell), at most `most` screen pixels
/// a font pixel in the whole-stage view and at most `tall` of its height, on as many lines as one of `rows` says, the
/// fewest of the biggest letters. `lean` says where in the room left it stands, across and down: (0, 0) its middle, -1 its
/// left or its top, 1 its right or its foot. None when the wall shows too little to read it.
#[allow(clippy::too_many_arguments)]
pub(super) fn wall_words(
    geo: &Geo,
    view: &View,
    top: f64,
    text: &str,
    most: f64,
    tall: f64,
    rows: RangeInclusive<usize>,
    lean: (f64, f64),
) -> Option<WallWords> {
    let (x0, y0, mut x1, y1) = wall_window(geo, view, top);
    if y1 > f64::from(SAFE_BUTTONS.1) {
        x1 = x1.min(f64::from(SAFE_BUTTONS.0));
    }
    let (w, h) = (x1 - x0 - 2.0 * WALL_PAD, y1 - y0 - 2.0 * WALL_PAD);
    let e = 0.5;
    let fit = |rows: usize| {
        let lines = broken(text, rows)?;
        let mw = font_wide(lines.iter().map(|s| s.chars().count()).max()?);
        let mh = LINE_STEP * (lines.len() - 1) as f64 + 7.0;
        let cell = (w / (mw + 2.0 * e))
            .min(h * tall / (mh + 2.0 * e))
            .min(most * view.zoom() / geo.whole().2)
            .floor();
        Some((cell, mw, mh, rows))
    };
    // (the fewest lines of the biggest letters)
    let (cell, mw, mh, rows) = rows
        .filter_map(fit)
        .reduce(|best, f| if f.0 > best.0 { f } else { best })?;
    if cell < 1.0 {
        return None;
    }
    let edge = f64::from(Sign::edge(cell as i32));
    let room = |a: f64, b: f64, size: f64| ((b - a - size) / 2.0 - WALL_PAD - edge).max(0.0);
    let at = (
        ((x0 + x1) / 2.0 - mw * cell / 2.0 + lean.0 * room(x0, x1, mw * cell)).round(),
        ((y0 + y1) / 2.0 - mh * cell / 2.0 + lean.1 * room(y0, y1, mh * cell)).round(),
    );
    let bx = [
        (at.0 - edge) as i32,
        (at.1 - edge) as i32,
        (at.0 + mw * cell + edge) as i32,
        (at.1 + mh * cell + edge) as i32,
    ];
    Some(WallWords { at, cell, bx, rows })
}

/// Hue (degrees), saturation and brightness (0 to 1) of an RGB colour (0 to 255 a channel).
pub(super) fn hsv(c: V3) -> (f64, f64, f64) {
    let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    let d = hi - lo;
    let h = if d <= 0.0 {
        0.0
    } else if hi == c[0] {
        60.0 * ((c[1] - c[2]) / d).rem_euclid(6.0)
    } else if hi == c[1] {
        60.0 * ((c[2] - c[0]) / d + 2.0)
    } else {
        60.0 * ((c[0] - c[1]) / d + 4.0)
    };
    (h, if hi > 0.0 { d / hi } else { 0.0 }, hi / 255.0)
}

/// Whether a colour reads as the K.O.'s gold: near its hue, bright and coloured (not grey or white).
pub(super) fn reads_as_gold(c: V3) -> bool {
    let ((h, s, v), (gh, _, _)) = (hsv(c), hsv(WALL_GOLD));
    let dh = (h - gh).abs().min(360.0 - (h - gh).abs());
    dh < GOLD_HUE && v >= GOLD_BRIGHT && s >= GOLD_SAT
}

/// The colour a special's takeover fills the LED wall with: its side's ring, unless that reads as the K.O.'s gold
/// ([`reads_as_gold`]), then [`EMBER`].
pub(super) fn take_colour(ring: V3) -> V3 {
    if reads_as_gold(ring) { EMBER } else { ring }
}

/// The side banner's size for a name: its words' mask, the ribbon's width and height.
fn sized(name: &str, low: bool) -> (Img<u8>, f64, f64) {
    let big = low && name.chars().count() <= 14 && fits_ribbon(7.0 * 3.0, ribbon_h(7.0 * 3.0));
    let mask = font::text_mask(name, if big { 3 } else { 2 });
    let (tw, th) = (mask.w as f64, mask.h as f64);
    (mask, (tw + 68.0).max(150.0), ribbon_h(th))
}

/// A ribbon's height for words `th` high: a margin round them, at most [`RIBBON_MOST`].
fn ribbon_h(th: f64) -> f64 {
    (th + 14.0).min(RIBBON_MOST)
}

/// Whether words `th` high (with their one-pixel edge above and edge and shadow below) stand in a ribbon `hgt`
/// high, as [`words_box`] places them, a clear pixel row from its stripe along the top (3 rows) and its foot line
/// (the row 3 above its foot).
fn fits_ribbon(th: f64, hgt: f64) -> bool {
    let ty = ((hgt - th) / 2.0).round();
    ty - 1.0 >= 4.0 && ty + th + 2.0 <= hgt - 4.0
}

/// The ribbon's box `(x0, y0, x1, y1)` on the screen, `wd` wide and `hgt` high at `y`, standing still.
fn ribbon_box(left: bool, wd: f64, y: f64, hgt: f64) -> (f64, f64, f64, f64) {
    if left {
        (-3.0, y - 1.0, wd + 1.0, y + hgt + 1.0)
    } else {
        (W as f64 - wd - 1.0, y - 1.0, W as f64 + 3.0, y + hgt + 1.0)
    }
}

/// The words' box `(x0, y0, x1, y1)` on the screen of a banner with words `mask` in a ribbon `hgt` high at `y`:
/// where boxing's stand, moved in clear of the apps' buttons when that is low enough to meet them.
fn words_box(mask: &Img<u8>, left: bool, y: f64, hgt: f64) -> (i32, i32, i32, i32) {
    let (w, h) = (mask.w as i32, mask.h as i32);
    let ty = (y + (hgt - mask.h as f64) / 2.0).round() as i32;
    let tx = words_x(left, w, 0.0).min(safe_x1(ty, ty + h) - w).max(SAFE.0);
    (tx, ty, tx + w, ty + h)
}

/// Whether the side banner of `take` has the LED wall under it and nobody in its way in every frame it stands on: the
/// ribbon (still, under the top bar) over the wall (Ruling 51: the wall's top on screen at most [`OVER_WALL`] under the
/// ribbon's top, so not over the sky or the speakers; its foot above the wall's, so off the floor and the catches in the
/// crowd below it) and clear of every ball (one hopping high off the back row can reach up into the wall's strip).
fn banner_is_free(take: &Take, views: &[(f64, View)], geo: &Geo, balls: &dyn Fn(f64) -> Vec<OnScreen>) -> bool {
    let sizes: Vec<_> = take.names.iter().map(|n| sized(&n.1, take.low)).collect();
    let words = |(mask, _, hgt): &(Img<u8>, f64, f64)| {
        let (x0, y0, x1, y1) = words_box(mask, !take.right, TOP_BAR, *hgt);
        safe_overshoot(x0, y0, x1, y1) == 0
    };
    sizes.iter().all(words)
        && views.iter().all(|(t, view)| {
            let (_, wd, hgt) = sizes[take.name(*t)];
            let rb = ribbon_box(!take.right, wd, TOP_BAR, hgt);
            let wall = geo.wall_box(view);
            wall.1 <= TOP_BAR + OVER_WALL
                && rb.3 <= wall.3
                && balls(*t)
                    .iter()
                    .all(|&((x, y), r)| x + r <= rb.0 || x - r >= rb.2 || y + r <= rb.1 || y - r >= rb.3)
        })
}

/// Whether the LED wall can say the names of `take`: big enough to read on every frame it stands on, and nobody before a letter
/// of them, but for a moment.
fn wall_is_free(take: &Take, views: &[(f64, View)], geo: &Geo, balls: &dyn Fn(f64) -> Vec<OnScreen>) -> bool {
    let mut hidden = 0;
    for (t, view) in views {
        let name = &take.names[take.name(*t)].1;
        let Some(w) = name_words(geo, name, view).filter(|w| w.cell >= LEAST_CELL) else {
            return false;
        };
        let balls = balls(*t);
        let behind = |x: f64, y: f64| balls.iter().any(|&((bx, by), r)| dmath::hypot(x - bx, y - by) < r);
        let covered = |(line, (x, y)): (&str, (f64, f64))| {
            let letters = line.chars().enumerate().filter(|c| c.1 != ' ');
            letters
                .map(|(i, _)| x + (6.0 * i as f64 + 2.5) * w.cell)
                .any(|x| behind(x, y + 3.5 * w.cell))
        };
        hidden += usize::from(w.lines(name).into_iter().any(covered));
    }
    hidden * 10 <= views.len()
}

/// How words on the wall are written: white-hot cells.
pub(super) const WALL_SIGN: Sign = Sign {
    col: [255.0, 236.0, 196.0],
    hot: [255.0, 252.0, 240.0],
    glow: (0.0, 1.0),
};

/// The largest font pixel of a special's name on the wall, in screen pixels of the whole-stage view; and the smallest on the
/// screen that reads at arm's length.
const TAKE_CELL: f64 = 4.0;
const LEAST_CELL: f64 = 2.0;

/// The specials' LED wall takeovers and side banners over the whole match.
#[derive(Clone, Debug, PartialEq)]
pub struct Banners {
    geo: Geo,
    takes: Vec<Take>,
}

impl Banners {
    /// The specials of the recorded match `m` on the stage `geo`, filmed by the camera `keys`: `ball` says where a fighter's
    /// ball is on the screen at a second of the video, and `ko` when the last knock-out is seen, if there is one.
    pub(super) fn new(
        m: &Match,
        geo: &Geo,
        keys: &[CamKey],
        ko: Option<f64>,
        ball: impl Fn(usize, f64) -> Option<OnScreen>,
    ) -> Banners {
        // (the last bar is the line-up's again)
        let end = f64::from(m.clock.bars - 1) * m.clock.bar;
        let ko = ko.unwrap_or(f64::INFINITY);
        let specials: Vec<(&Turn, Slot)> = m.turns.iter().filter_map(|t| Some((t, t.special()?))).collect();
        let mut takes = Vec::new();
        for (i, &(turn, slot)) in specials.iter().enumerate() {
            let (who, one) = (turn.who, m.clock.at(turn.hit()));
            let next = specials.get(i + 1).map_or(end, |n| m.clock.at(n.0.start()));
            let until = m.clock.at(turn.hit() + STAYS).min(next);
            let mut names = vec![(m.clock.at(turn.start()), capitals(move_name(m, who, slot)))];
            let copy = m.log.iter().filter(|e| e.sn == turn.sn).find_map(|e| match e.what {
                What::Copy { who: by, of, slot } if by == who => Some(capitals(move_name(m, of, slot))),
                _ => None,
            });
            names.extend(copy.map(|name| (m.clock.at(turn.hit() - COPIES), name)));
            let f = &m.fighters[who];
            let mut take = Take {
                sn: turn.sn,
                one,
                until: until.min(ko),
                at_ko: until > ko,
                names,
                who,
                right: if m.kind == MatchKind::FreeForAll {
                    2 * f.start.c as usize >= usize::from(m.stage.w())
                } else {
                    f.side == 1
                },
                low: slot == Slot::Low,
                on: On::Banner,
            };
            if take.until - take.from() < SHORTEST {
                continue;
            }
            take.names.retain(|n| n.0 < until.min(ko));
            let views: Vec<(f64, View)> = take
                .frames()
                .map(|t| (t, geo.view(cam_at(keys, t), (0.0, 0.0))))
                .collect();
            let balls = |t: f64| (0..m.fighters.len()).filter_map(|f| ball(f, t)).collect();
            if !banner_is_free(&take, &views, geo, &balls) && wall_is_free(&take, &views, geo, &balls) {
                take.on = On::Wall;
            }
            takes.push(take);
        }
        Banners { geo: *geo, takes }
    }

    /// The special that stands out at `t`, if one does.
    fn at(&self, t: f64) -> Option<&Take> {
        self.takes.iter().find(|e| t >= e.from() && t < e.until)
    }

    /// The takeover standing at `t`, if one does, and how far it has come in (0 to 1).
    fn take_at(&self, t: f64) -> Option<(&Take, f64)> {
        let e = self.at(t)?;
        let out = if e.at_ko {
            0.0
        } else {
            seg(t, e.until - TAKE_FADE, e.until)
        };
        let u = seg(t, e.from(), e.from() + TAKE_FADE) * (1.0 - out);
        (u > 0.0).then_some((e, u))
    }

    /// The LED wall's takeover at `t` (`wallTake11`) on the wall's own page through `pen`, `size` wide and high:
    /// flooded in the side's colour (never the K.O.'s gold), deeper to the sides, with turning rays, and waves of light
    /// running out from the middle as the special strikes. Its name stands on it as [`Banners::wall_name`] says.
    pub fn draw_led(&self, pen: &mut Pen, size: (f64, f64), t: f64, colors: &[V3], rings: &[V3]) {
        let Some((e, u)) = self.take_at(t) else {
            return;
        };
        let boom = dmath::sin(seg(t, e.one, e.one + 0.5) * dmath::PI);
        let (x0, y0, x1, y1) = (0.0, 0.0, size.0, size.1);
        let far = size.0;
        let mid = (x0 + x1) / 2.0;
        // the rays turn round the part of the wall under the top bar
        let my = y1 - 0.12 * size.0;
        let ring = rings.get(e.who).copied().unwrap_or([200.0; 3]);
        let own = colors.get(e.who).copied().unwrap_or(ring);
        let take = take_colour(ring);
        pen.rect(x0, y0, x1 - x0, y1 - y0, take.map(|c| c * 0.55), 0.94 * u);
        // the colour burns brightest in the middle
        for i in 0..4 {
            let r = far * (0.50 - 0.10 * f64::from(i));
            pen.disc((mid, my), r, take, 0.28 * u);
        }
        for i in 0..14 {
            let an = f64::from(i) * dmath::TAU / 14.0 + t * 0.8;
            let tri = [
                (mid, my),
                (mid + dmath::cos(an - 0.1) * far, my + dmath::sin(an - 0.1) * far),
                (mid + dmath::cos(an + 0.1) * far, my + dmath::sin(an + 0.1) * far),
            ];
            let clipped = clip(&tri, (x0, y0, x1, y1));
            if clipped.len() >= 3 {
                pen.poly(
                    &clipped,
                    if i % 2 == 1 {
                        mix(take, WHITE, 0.5)
                    } else {
                        mix(take, take_colour(own), 0.4)
                    },
                    (0.20 + 0.3 * boom) * u,
                );
            }
        }
        // the strike's waves
        for i in 0..3 {
            let v = seg(t, e.one + 0.12 * f64::from(i), e.one + 0.12 * f64::from(i) + 0.7);
            if v > 0.0 && v < 1.0 {
                pen.ring((mid, my), 0.75 * far * v, 0.035 * far, WHITE, 0.55 * (1.0 - v) * u);
            }
        }
    }

    /// The name of the takeover standing at `t` on the wall the camera `view` shows, how it is written and how much of
    /// it shows; none while its side banner names it.
    pub(super) fn wall_name(&self, view: &View, t: f64) -> Option<(&str, WallWords, Sign, f64)> {
        let (e, u) = self.take_at(t).filter(|(e, _)| e.on == On::Wall)?;
        let name = &e.names[e.name(t)].1;
        Some((name, name_words(&self.geo, name, view)?, WALL_SIGN, u))
    }

    /// Files the takeover's name on the wall at `t` in `log` while it stands still.
    pub(super) fn note_wall_name(&self, log: &mut DrawLog, view: &View, t: f64) {
        if let Some((name, w, _, u)) = self.wall_name(view, t)
            && u >= 0.999
        {
            log.note(w.bx[0], w.bx[1], w.bx[2], w.bx[3], Kind::Label, name);
        }
    }

    /// Where the name standing out at `t` is on the screen of `view`, if one does: its ribbon's whole box, as it stands
    /// once flown in, or its words on the wall; and how far it is in, 0 (not there yet) to 1.
    pub(super) fn name_at(&self, view: &View, t: f64) -> Option<NameAt> {
        let e = self.at(t)?;
        if e.on == On::Wall {
            let (_, w, _, u) = self.wall_name(view, t)?;
            let [x0, y0, x1, y1] = w.bx.map(f64::from);
            return Some(((x0, y0, x1, y1), u));
        }
        let i = e.name(t);
        let (_, wd, hgt) = sized(&e.names[i].1, e.low);
        // (the second of two names comes in over the first)
        let k = if i > 0 { 1.0 } else { flown(e, i, t) };
        Some((ribbon_box(!e.right, wd, TOP_BAR, hgt), k))
    }

    /// The side banner (N4) at `t` on the frame `img`, its words filed in `log` while it stands still: a ribbon of dark
    /// glass lit in its side's colour, edged with a tube of light, the fighter's ball at its head. A sheen crosses it
    /// once as it lands. Its words ride on it as it flies in and out. The second of two names flies in over the first.
    pub fn draw_banner(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, paint: &Paint) {
        let Some(e) = self.at(t).filter(|e| e.on == On::Banner) else {
            return;
        };
        let i = e.name(t);
        let k = flown(e, i, t);
        if i > 0 && k < 1.0 && t < e.names[i].0 + FLIES_IN {
            self.draw_ribbon(img, e, i - 1, t, 1.0, paint);
        }
        if let Some((x0, y0, x1, y1)) = self.draw_ribbon(img, e, i, t, k, paint) {
            log.note(x0, y0, x1, y1, Kind::Caption, &e.names[i].1);
        }
    }

    /// The ribbon with the name `i` of `e` at `t`, `k` of the way in: the words' box, if it stands still.
    fn draw_ribbon(
        &self,
        img: &mut Rgb8,
        e: &Take,
        i: usize,
        t: f64,
        k: f64,
        paint: &Paint,
    ) -> Option<(i32, i32, i32, i32)> {
        let left = !e.right;
        let (from, name) = &e.names[i];
        let (mask, wd, hgt) = sized(name, e.low);
        let off = (1.0 - k) * wd;
        let (y, dx) = (TOP_BAR, if left { -off } else { off });
        ribbon(img, left, dx, wd, hgt, paint.ring(e.who), t - from);
        if k <= 0.0 {
            return None;
        }
        let ball = if left { BALL_X + dx } else { W as f64 - BALL_X + dx };
        let r = (hgt / 2.0 - 4.2).min(10.4);
        let turn = paint.yaw(e.who);
        let yaw = turn.0 + turn.1.max(24.0) * dmath::sin((t - e.one) * 2.4);
        paint.big_ball(img, e.who, (ball, y + hgt / 2.0), r, yaw, 1.0, 1.0);
        let (x0, y0, x1, y1) = words_box(&mask, left, y, hgt);
        let dx = dx.round() as i32;
        font::stamp(img, &mask, x0 + dx, y0, [255, 255, 255], Some(font::OUTLINE), true, 1.0);
        (dx == 0).then_some((x0, y0, x1, y1))
    }
}

/// How long a side banner takes to fly in, and out.
const FLIES_IN: f64 = 0.14;
const FLIES_OUT: f64 = 0.2;

/// How far the side banner with the name `i` of `e` has flown in at `t` (0 out of the frame, 1 standing). It flies out over
/// the last moment of its window, unless the next name or the K.O. ends it: then it stands until that.
fn flown(e: &Take, i: usize, t: f64) -> f64 {
    let until = e.name_until(i);
    let out = if e.at_ko || i + 1 < e.names.len() {
        0.0
    } else {
        ease_in((t - until + FLIES_OUT) / FLIES_OUT)
    };
    ease_out((t - e.names[i].0) / FLIES_IN) * (1.0 - out)
}

/// A move's `name` in the letters the pixel font has.
pub(super) fn capitals(name: &str) -> String {
    name.to_uppercase().replace('\u{2019}', "'")
}

/// Where a special's `name` stands on the wall seen through `view`.
fn name_words(geo: &Geo, name: &str, view: &View) -> Option<WallWords> {
    wall_words(geo, view, TOP_BAR, name, TAKE_CELL, 0.9, 1..=3, (0.0, 0.0))
}

/// Where the ball stands on the ribbon, from its side's end.
const BALL_X: f64 = 21.0;

/// The ribbon `wd` wide and `hgt` high under the top bar, from the left or the right, `dx` out of its place, `u`
/// seconds after it came in: its end slanted, its glass deep at the foot and lit at the top, a bright tube along its
/// top, its slant and its foot, light from its end behind it, a white flash as it lands and one sheen.
fn ribbon(img: &mut Rgb8, left: bool, dx: f64, wd: f64, hgt: f64, col: V3, u: f64) {
    let y0 = TOP_BAR;
    let deep = |k: f64| tinted(col, [14.0, 10.0, 26.0], k);
    let flash = (1.0 - u / 0.1).clamp(0.0, 1.0);
    // from the ribbon's own end: how far along it column `x` is, and where its slanted end is on row `y`
    let along = |x: f64| if left { x - dx } else { W as f64 + dx - x };
    let end = |y: f64| wd - 16.0 * (y - y0) / hgt;
    for y in y0 as i32..((y0 + hgt) as i32 + 1).min(img.h as i32) {
        let py = f64::from(y) + 0.5;
        let v = (py - y0) / hgt;
        for x in 0..W as i32 {
            let s = along(f64::from(x) + 0.5);
            let out = s - end(py);
            if v >= 1.0 {
                // its shadow
                if out < 0.0 && s >= 0.0 {
                    px::Surface::mix(img, x, y, INK, 0.8);
                }
                continue;
            }
            if s < -4.0 && out < 0.0 {
                continue;
            }
            if out > 0.0 {
                if out <= 1.5 {
                    px::Surface::mix(img, x, y, INK, 0.9);
                } else if out < 14.0 {
                    let g = banded(1.0 - out / 14.0, x, y);
                    px::Surface::add(img, x, y, col, 0.5 * g * g);
                }
                continue;
            }
            let row = f64::from(y) - y0;
            let c = if row < 2.0 {
                mix(col, WHITE, 0.45)
            } else if row < 3.0 {
                col
            } else if out > -2.0 || row >= hgt - 1.0 {
                mix(col, WHITE, 0.2)
            } else {
                // lit at the top, deep at the foot, brighter toward the ball's end
                let light = 0.52 - 0.30 * v + 0.22 * (1.0 - s / 90.0).max(0.0);
                deep(banded(light, x, y) * 0.35 + light * 0.65)
            };
            px::Surface::mix(img, x, y, mix(c, WHITE, 0.6 * flash), 0.97);
        }
    }
    let on = |x: f64, y: f64| {
        let s = along(x);
        s >= -4.0 && s < end(y) - 2.0
    };
    let bx = if left {
        (0.0, y0, wd + dx, y0 + hgt)
    } else {
        (W as f64 - wd + dx, y0, W as f64, y0 + hgt)
    };
    sheen(img, bx, (u - 0.22) / 0.55, 26.0, 0.55, &on);
}

/// The polygon `pts` cut to the rectangle `(x0, y0, x1, y1)` (Sutherland and Hodgman).
pub(super) fn clip(pts: &[(f64, f64)], (x0, y0, x1, y1): (f64, f64, f64, f64)) -> Vec<(f64, f64)> {
    let mut out = pts.to_vec();
    // each edge: its axis (0 across, 1 down), where it stands, and whether the inside is above it
    for (axis, e, above) in [(0, x0, true), (0, x1, false), (1, y0, true), (1, y1, false)] {
        let inside = |p: (f64, f64)| {
            let v = if axis == 0 { p.0 } else { p.1 };
            if above { v >= e } else { v <= e }
        };
        let input = std::mem::take(&mut out);
        let n = input.len();
        for i in 0..n {
            let (p, q) = (input[i], input[(i + 1) % n]);
            let (pin, qin) = (inside(p), inside(q));
            if pin {
                out.push(p);
            }
            if pin != qin {
                let (pa, qa) = if axis == 0 { (p.0, q.0) } else { (p.1, q.1) };
                let w = (e - pa) / (qa - pa);
                out.push((p.0 + (q.0 - p.0) * w, p.1 + (q.1 - p.1) * w));
            }
        }
    }
    out
}

fn ease_out(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    1.0 - (1.0 - u) * (1.0 - u)
}

fn ease_in(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u
}

#[cfg(test)]
mod tests {
    use super::super::fixtures::{many, pictures, play, recorded, rings, seen};
    use super::super::led::Led;
    use super::*;
    use crate::config::H;
    use bf_dive::kit::KITS;
    use bf_dive::record::Play;

    /// The names of `m` on a plain stage, nobody in their way.
    fn on_plain(m: &Match) -> Banners {
        let geo = Geo::new(5);
        let (x, y, z) = geo.whole();
        let whole = CamKey {
            t: 0.0,
            x,
            y,
            z,
            flows: false,
        };
        Banners::new(m, &geo, &[whole], seen(m), |_, _| None)
    }

    /// Plain discs in grey rings.
    fn discs() -> Paint<'static> {
        Paint {
            colors: &[],
            rings: &[],
            kit: None,
            stands: &[],
        }
    }

    /// Every special that is played before the K.O. is seen has its name from its turn's start to after its hit, or to the
    /// K.O.; no two names ever overlap, each stands long enough to be read, and at no ability's hit a name shows.
    #[test]
    fn names_never_overlap() {
        let mut specials = 0;
        for m in recorded().iter().chain(many()) {
            let b = on_plain(m);
            let end = f64::from(m.clock.bars - 1) * m.clock.bar;
            let ko = seen(m).unwrap_or(end).min(end);
            let played: Vec<&Turn> = m.turns.iter().filter(|t| t.special().is_some()).collect();
            let named = |t: &&&Turn| m.clock.at(t.start()) + SHORTEST <= ko;
            assert_eq!(
                b.takes.len(),
                played.iter().filter(named).count(),
                "{:?} {}",
                m.kind,
                m.seed
            );
            specials += b.takes.len();
            for (e, turn) in b.takes.iter().zip(&played) {
                assert_eq!((e.sn, e.who), (turn.sn, turn.who));
                assert_eq!(e.from(), m.clock.at(turn.start()));
                let its = move_name(m, e.who, turn.special().expect("a special"));
                assert_eq!(e.names[0].1, capitals(its));
                assert!(
                    e.until >= (e.one + m.clock.beat() - 1e-9).min(ko),
                    "it stays after its hit"
                );
            }
            for (e, next) in b.takes.iter().zip(b.takes.iter().skip(1)) {
                assert!(e.until <= next.from(), "{:?} on {:?}", e.names, next.names);
            }
            for t in m.turns.iter().filter(|t| t.play == Play::Move(Slot::Ability)) {
                assert!(b.at(m.clock.at(t.hit())).is_none(), "a name at an ability's hit");
            }
        }
        assert!(specials > 2000, "{specials} specials");
    }

    /// IDENTITY CRISIS says its own name, then the one of the special it plays back, each long enough to be read, even at
    /// 173 bpm.
    #[test]
    fn a_copied_special_has_both_names() {
        let player = KITS
            .iter()
            .find(|k| k.moves.iter().any(|m| m.name == "IDENTITY CRISIS"));
        let player = player.expect("somebody plays it").key.to_string();
        let mut both = 0;
        for seed in 0..12 {
            let m = play(
                MatchKind::Duel,
                &[vec![player.clone()], vec!["TUBA".into()]],
                173.0,
                seed,
            );
            for e in on_plain(&m).takes {
                let copies = e.names[0].1 == "IDENTITY CRISIS";
                assert!(e.names.len() == 1 || copies);
                if let [first, second] = &e.names[..] {
                    both += 1;
                    let turn = m.turns.iter().find(|t| t.sn == e.sn).expect("its turn");
                    assert!(second.1 != first.1 && !second.1.is_empty() && turn.who == e.who);
                    assert!(second.0 - first.0 >= 0.6, "{:.2} s for the first", second.0 - first.0);
                    assert!(
                        e.at_ko || e.until - second.0 >= 0.6,
                        "{:.2} s for the second",
                        e.until - second.0
                    );
                }
            }
        }
        assert!(both >= 6, "{both} copies");
    }

    /// On whole pictures: while a name stands it shows once, on its banner or on the wall, whole, under the top bar, inside the
    /// safe zone and off the floor, and between two there is none.
    #[test]
    fn a_name_shows_once_and_whole() {
        let (mut banner, mut wall) = (0, 0);
        for (m, pic) in pictures() {
            let ko = pic.fighters.ko_shown(&pic.m).unwrap_or(f64::INFINITY);
            for f in (0..pic.nf()).step_by(2) {
                let t = f as f64 / 30.0;
                let view = pic.geo.view(cam_at(&pic.cam, t), (0.0, 0.0));
                let mut log = DrawLog::new();
                let mut img: Rgb8 = Img::new(W, H, 3);
                pic.banners.draw_banner(&mut img, &mut log, t, &discs());
                pic.banners.note_wall_name(&mut log, &view, t);
                let Some(e) = pic.banners.at(t) else {
                    assert!(
                        log.boxes.is_empty() && img.data.iter().all(|&v| v == 0),
                        "a name between two"
                    );
                    continue;
                };
                assert!(t < ko, "{:?} at {t:.2}: a name from the K.O. on", m.kind);
                assert!(log.boxes.len() <= 1);
                let i = e.name(t);
                let standing = t >= e.names[i].0 + TAKE_FADE && t < e.name_until(i) - TAKE_FADE;
                if standing {
                    assert_eq!(log.boxes.len(), 1, "{:?} at {t:.2}: {:?}", m.kind, e.names);
                }
                for b in &log.boxes {
                    assert_eq!(b.info, e.names[i].1);
                    assert_eq!(safe_overshoot(b.x0, b.y0, b.x1, b.y1), 0, "{b:?}");
                    assert!(f64::from(b.y0) > TOP_BAR);
                    let floor = view.to_screen(0.0, 0.0, 0.0).1;
                    assert!(f64::from(b.y1) <= floor, "{:?} at {t:.2}: {b:?} over the floor", m.kind);
                    *if e.on == On::Banner { &mut banner } else { &mut wall } += 1;
                }
            }
        }
        eprintln!("{banner} frames with a banner, {wall} with a name on the wall");
        assert!(banner > 2000);
    }

    /// N3: a banner that the K.O. cuts short stands whole with its name until the K.O.; from then on there is none.
    #[test]
    fn a_banner_the_ko_cuts_stands_until_it() {
        let mut cut = 0;
        for m in recorded().iter().chain(many()) {
            for e in on_plain(m).takes.iter().filter(|e| e.at_ko) {
                cut += 1;
                assert_eq!(Some(e.until), seen(m));
                let i = e.names.len() - 1;
                assert_eq!(flown(e, i, e.until - 1e-6), 1.0);
            }
        }
        assert!(cut >= 10, "{cut} cut by the K.O.");
    }

    /// Every letter of every move's name is one the pixel font has.
    #[test]
    fn every_name_can_be_written() {
        for mv in KITS.iter().flat_map(|k| Slot::ALL.map(|slot| k.mv(slot).name)) {
            let missing: Vec<char> = capitals(mv).chars().filter(|&c| font::glyph(c).is_none()).collect();
            assert!(!mv.is_empty() && missing.is_empty(), "{mv}: no {missing:?}");
        }
    }

    /// Ruling 47 and the stills' "crowded LOW": every special's name stands in its ribbon a clear pixel row from the stripe
    /// and the foot line (a LOW name is scale 2 where scale 3 would crowd them), inside the safe zone on either side, and
    /// the ribbon is no higher than the wall's strip.
    #[test]
    fn every_name_fits_its_ribbon() {
        for k in KITS {
            for slot in Slot::ALL.into_iter().filter(|s| s.special()) {
                let name = &capitals(k.mv(slot).name);
                let (mask, wd, hgt) = sized(name, slot == Slot::Low);
                assert!(hgt <= RIBBON_MOST, "{name}: {hgt} high");
                for left in [true, false] {
                    let (x0, y0, x1, y1) = words_box(&mask, left, TOP_BAR, hgt);
                    // the words' edge above (a row) and edge and shadow below (two rows)
                    let (top, foot) = (f64::from(y0 - 1), f64::from(y1 + 2));
                    assert!(top >= TOP_BAR + 4.0, "{name}: words from {top} on the stripe");
                    assert!(foot <= TOP_BAR + hgt - 4.0, "{name}: words to {foot} on the foot line");
                    assert_eq!(safe_overshoot(x0, y0, x1, y1), 0, "{name}");
                    // beside the ball and before the slanted end (one runs over the whole frame)
                    let (from, to) = (BALL_X + 8.0, (wd - 16.0).min(W as f64));
                    let (a, b) = if left { (x0, x1) } else { (W as i32 - x1, W as i32 - x0) };
                    assert!(
                        f64::from(a) >= from && f64::from(b) < to,
                        "{name}: {a} to {b} on its ribbon"
                    );
                }
            }
        }
    }

    /// A special of the yellow side never turns the wall the K.O.'s gold as it strikes, judged by hue and brightness (stills
    /// #17).
    #[test]
    fn a_yellow_sides_special_is_not_gold() {
        let mut seen = 0;
        for m in recorded() {
            let b = on_plain(m);
            for e in b.takes.iter().filter(|e| m.fighters[e.who].side == 0) {
                let mut led = Led::dark(&b.geo);
                let size = led.size();
                b.draw_led(&mut led.pen(), size, e.one + 0.4, &rings(m), &rings(m));
                let px: Vec<V3> = led.lamps();
                let gold = px.iter().filter(|&&c| reads_as_gold(c)).count();
                assert!(gold * 10 < px.len(), "{gold} of {} gold", px.len());
                seen += 1;
            }
        }
        assert!(seen > 5, "{seen} specials of side A");
    }

    /// A takeover never fills the wall with the K.O.'s gold: side A's yellow turns to embers, other colours stay.
    #[test]
    fn takeover_is_never_ko_gold() {
        // the K.O.'s gold and side A's yellow read as gold; the old deep shade (x 0.5) still did (stills #17)
        for c in [
            WALL_GOLD,
            [255.0, 214.0, 60.0],
            [127.5, 107.0, 30.0],
            [250.0, 200.0, 120.0],
            [230.0, 170.0, 40.0],
        ] {
            assert!(reads_as_gold(c), "{c:?} reads as gold");
        }
        for c in [
            [176.0, 98.0, 255.0],
            [80.0, 220.0, 120.0],
            [255.0, 90.0, 90.0],
            [240.0; 3],
            [90.0, 200.0, 255.0],
        ] {
            assert!(!reads_as_gold(c), "{c:?} is not gold");
            assert_eq!(take_colour(c), c, "a colour far from gold stays");
        }
        // every colour, in steps: the wall never reads as gold
        for r in (0..=255).step_by(15) {
            for g in (0..=255).step_by(15) {
                for b in (0..=255).step_by(15) {
                    let ring = [f64::from(r), f64::from(g), f64::from(b)];
                    let c = take_colour(ring);
                    assert!(!reads_as_gold(c), "{ring:?} fills the wall {c:?}");
                }
            }
        }
    }

    /// The wall's words stand in the part of the wall that shows, below the top bar, inside the safe zone, and are
    /// left out when it shows too little.
    #[test]
    fn wall_words_fit_the_wall_that_shows() {
        let mut seen = 0;
        for n in [5u8, 7] {
            let geo = Geo::new(n);
            let w = geo.side();
            for (x, y, z) in [
                (0.5 * w, 0.5 * w, 1.0),
                (0.5 * w, 0.4 * w, 1.4),
                (0.3 * w, 0.2 * w, 2.0),
                (0.7 * w, 0.6 * w, 2.0),
            ] {
                let view = geo.view((x, y, z), (0.0, 0.0));
                let (x0, y0, x1, y1) = wall_window(&geo, &view, TOP_BAR);
                for text in ["K.O.", "FLUTTER TONGUE", "CONTRABASSOON + PICCOLO WIN"] {
                    let chars = text.len();
                    match wall_words(&geo, &view, TOP_BAR, text, 5.0, 0.9, 1..=3, (0.0, 0.0)) {
                        Some(w) => {
                            seen += 1;
                            let b = w.bx.map(f64::from);
                            assert!(
                                b[0] >= x0 && b[2] <= x1 && b[1] >= y0 && b[3] <= y1,
                                "{b:?} in {:?}",
                                (x0, y0, x1, y1)
                            );
                            assert!(b[1] >= TOP_BAR);
                            assert_eq!(safe_overshoot(w.bx[0], w.bx[1], w.bx[2], w.bx[3]), 0);
                        }
                        None => {
                            assert!(y1 - y0 < 2.0 * WALL_PAD + 12.0 || x1 - x0 < 2.0 * WALL_PAD + 6.0 * chars as f64)
                        }
                    }
                }
            }
        }
        assert!(seen > 10);
    }
}
