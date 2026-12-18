//! A special standing out on screen (design 5.8 XV1, 6.2; N4; the kit's `wallTake11` and `banners7`): its name takes
//! over the LED wall in its side's colour, the fighter on either side of it, and a side banner names it as boxing's
//! do, from its side of the screen. These are the only words of the play, and never over the floor.
//!
//! The LED wall's words (a special's name here, the K.O. and the winners in [`super::cards`]) stand on the screen in
//! the part of the wall the frame shows below the top bar, sized to fit it ([`wall_words`]), drawn over the world (so
//! nothing on the stage covers them) and filed in the draw log. A takeover never fills the wall with the K.O.'s gold ([`take_colour`]).
//!
//! The side banner (Ruling 47) holds one place for its whole showing (as boxing's N4): the band just under the top
//! bar, over the strip of the LED wall the camera keeps in view ([`WALL_SHOWN`]), for the takeover's whole window
//! ([`LED_BEFORE`] before its one to [`LED_AFTER`] after), flying in and out at its ends. While it is in, it IS the
//! wall's name: the wall keeps its colour and rays but not its own words, so the name shows once. Where the camera
//! does not keep the ribbon over the wall for the whole window (so it would cover the floor, a catch or a fighter),
//! there is no banner and the wall names the special itself. From the K.O. on there is no banner.

use bf_core::dmath;
use bf_stagedive::kit::Level;
use bf_stagedive::lineup::Kind as MatchKind;
use bf_stagedive::record::{Match, TurnPlay};

use super::camera::{CamKey, LED_AFTER, LED_BEFORE, WALL_SHOWN, cam_at, picture_time};
use super::fighters::{BallLook, Fighters, ball, ring_radius, ring_width, seg};
use super::hud::{GOLD, screen};
use super::pen::{Pen, View};
use super::sprites::BallSprites;
use super::stage::{Geo, INK, LED_TOP};
use crate::bold::shared::{ribbon, ribbon_flash, words_x};
use crate::camera::V3;
use crate::config::{SAFE, SAFE_BUTTONS, W, safe_overshoot, safe_x1};
use crate::font;
use crate::img::{Img, Rgb8};
use crate::ui::{DrawLog, Kind};

const WHITE: V3 = [255.0, 255.0, 255.0];
/// The takeover fades in over this long from [`LED_BEFORE`] before its one, and out over this long until
/// [`LED_AFTER`] after.
const TAKE_FADE: f64 = 0.3;
/// How fine the camera is read for a banner's place: every frame at 60 frames a second, and so every frame at 30
/// (frame `f` is at `f / fps` seconds, as the picture times it).
const FPS: f64 = 60.0;
/// A showing shorter than this is left out: too short to read.
const SHORTEST: f64 = 0.5;
/// The foot of the top bar ([`super::hud`]: its names, tokens and LV2, LV3 and LOW pills from the safe zone's top):
/// the banner keeps below it.
pub(super) const TOP_BAR: f64 = 152.0;
/// The LED wall's sides in the world, as the takeovers and the K.O. fill it.
pub(super) const WALL_X: (f64, f64) = (46.0, 314.0);
/// The wall's words keep this far in from the edges of the part of it that shows.
const WALL_PAD: f64 = 3.0;
/// A colour reads as the K.O.'s gold when its hue is within this many degrees of the gold's, it is at least
/// [`GOLD_BRIGHT`] bright (its brightest channel, 0 to 1) and at least [`GOLD_SAT`] saturated.
const GOLD_HUE: f64 = 40.0;
const GOLD_BRIGHT: f64 = 0.5;
const GOLD_SAT: f64 = 0.25;
/// A takeover whose colour would read as gold fills the wall with its own hue at this brightness: a deep bronze.
const DEEP: f64 = 0.38;
/// Ruling 51: a side banner shows only where the LED wall's top on the screen is at most this far under the
/// ribbon's top ([`TOP_BAR`]) in every frame of its window, so the ribbon lies over the wall.
const OVER_WALL: f64 = 4.0;
/// What the camera's sums may miss by: a camera that holds the wall's top exactly at [`LED_TOP`] (Ruling 51) puts
/// it there to within this, a millionth of a pixel.
const HAIR: f64 = 1e-6;
/// The side banner's ribbon is at most this high: it keeps inside the wall's strip the camera keeps.
const RIBBON_MOST: f64 = WALL_SHOWN - 2.0;

/// A side banner under the top bar, from when it flies in to when it has flown out, or to the K.O. that cuts its
/// window (`at_ko`): then it stands whole with its name until the K.O. and goes with it (N3).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Showing {
    t_in: f64,
    t_out: f64,
    at_ko: bool,
}

/// One special as it stands out.
#[derive(Clone, Debug, PartialEq)]
struct Take {
    /// Its one: when its first push lands.
    one: f64,
    /// When its takeover of the wall ends: a moment after its one, or the K.O.
    end: f64,
    /// Its name.
    name: String,
    /// Who fired it.
    who: usize,
    /// Whether its banner comes from the right.
    right: bool,
    /// Whether it is a LOW special (a bigger banner).
    low: bool,
    /// Its side banner's one showing, if the camera keeps the wall under it: then the banner is its name, and the
    /// wall shows no words of its own.
    showing: Option<Showing>,
}

/// Words on the LED wall as the screen shows them: the top left of their letters, a font pixel's size (whole screen
/// pixels) and their box on the screen (with their edge, if they have one).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct WallWords {
    pub at: (f64, f64),
    pub cell: f64,
    pub bx: [i32; 4],
}

/// The part of the LED wall the frame shows through `view`: below the top bar (or `top`, if lower), inside the
/// safe zone.
pub(super) fn wall_window(geo: &Geo, view: &View, top: f64) -> (f64, f64, f64, f64) {
    let (x0, y0) = view.at((WALL_X.0, LED_TOP));
    let (x1, y1) = view.at((WALL_X.1, geo.led_bottom()));
    (
        x0.max(f64::from(SAFE.0)),
        y0.max(TOP_BAR).max(top),
        x1.min(f64::from(SAFE.2)),
        y1.min(f64::from(SAFE.3)),
    )
}

/// Where words of `chars` characters (the pixel font, 7 pixels high) stand on the LED wall seen through `view`:
/// in the middle of the part of it that shows below `top` ([`wall_window`]), as big as fits (with a one-cell edge
/// round them when `edge`), at most `most` world pixels a font pixel. None when the wall shows too little to read
/// them.
pub(super) fn wall_words(geo: &Geo, view: &View, top: f64, chars: usize, most: f64, edge: bool) -> Option<WallWords> {
    let (x0, y0, mut x1, y1) = wall_window(geo, view, top);
    if y1 > f64::from(SAFE_BUTTONS.1) {
        x1 = x1.min(f64::from(SAFE_BUTTONS.0));
    }
    let (mw, mh) = ((chars * 6).saturating_sub(1).max(1) as f64, 7.0);
    let (w, h) = (x1 - x0 - 2.0 * WALL_PAD, y1 - y0 - 2.0 * WALL_PAD);
    let e = if edge { 1.0 } else { 0.0 };
    let cell = (w / (mw + 2.0 * e))
        .min(h * 0.9 / (mh + 2.0 * e))
        .min(most * view.z)
        .floor();
    if cell < 1.0 {
        return None;
    }
    let at = (
        ((x0 + x1) / 2.0 - mw * cell / 2.0).round(),
        ((y0 + y1) / 2.0 - mh * cell / 2.0).round(),
    );
    let bx = [
        (at.0 - e * cell) as i32,
        (at.1 - e * cell) as i32,
        (at.0 + (mw + e) * cell) as i32,
        (at.1 + (mh + e) * cell) as i32,
    ];
    Some(WallWords { at, cell, bx })
}

/// Hue (degrees), saturation and brightness (0 to 1) of an RGB colour (0 to 255 a channel).
fn hsv(c: V3) -> (f64, f64, f64) {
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
    let ((h, s, v), (gh, _, _)) = (hsv(c), hsv(GOLD));
    let dh = (h - gh).abs().min(360.0 - (h - gh).abs());
    dh < GOLD_HUE && v >= GOLD_BRIGHT && s >= GOLD_SAT
}

/// The colour a special's takeover fills the LED wall with: its side's ring, unless that reads as the K.O.'s gold
/// ([`reads_as_gold`], by hue and brightness), then the ring's own hue made deep ([`DEEP`]), a bronze.
pub(super) fn take_colour(ring: V3) -> V3 {
    if reads_as_gold(ring) {
        let v = hsv(ring).2 * 255.0;
        ring.map(|c| c * DEEP * 255.0 / v)
    } else {
        ring
    }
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

/// The side banner's one showing for the special `name` whose one is `one`: the takeover's whole window
/// ([`LED_BEFORE`] before to [`LED_AFTER`] after, cut at `ko`), if in every frame of it the camera `keys` keep its
/// ribbon (still, under the top bar) over the LED wall (Ruling 51: the wall's top on screen at most [`OVER_WALL`]
/// under the ribbon's top, so not over the sky or the speakers; its foot above the wall's, so off the floor and the
/// catches in the crowd below it) and
/// clear of every fighter's ball (one hopping high off the back row can reach up into the wall's strip), and its
/// words inside the safe zone. None otherwise, or when the window is too short to read.
fn showing(on: &Filmed, one: f64, ko: f64, name: &str, low: bool, left: bool) -> Option<Showing> {
    let (mask, wd, hgt) = sized(name, low);
    let s = Showing {
        t_in: one - LED_BEFORE,
        t_out: (one + LED_AFTER).min(ko),
        at_ko: one + LED_AFTER > ko,
    };
    if s.t_out - s.t_in < SHORTEST {
        return None;
    }
    let (bx0, by0, bx1, by1) = words_box(&mask, left, TOP_BAR, hgt);
    if safe_overshoot(bx0, by0, bx1, by1) != 0 {
        return None;
    }
    let rb = ribbon_box(left, wd, TOP_BAR, hgt);
    let f0 = (s.t_in * FPS).ceil() as i64;
    let f1 = (s.t_out * FPS).ceil() as i64;
    (f0..f1)
        .all(|f| {
            let t = f as f64 / FPS;
            let (cx, cy, z) = cam_at(on.keys, t);
            let view = View::frame(cx, cy, z);
            let tp = picture_time(on.m, t);
            view.at((0.0, LED_TOP)).1 <= TOP_BAR + OVER_WALL + HAIR
                && rb.3 <= view.at((0.0, on.geo.led_bottom())).1
                && (0..on.m.fighters.len()).all(|who| {
                    on.fighters.ball(who, tp).is_none_or(|(c, r)| {
                        let ((x, y), ring) = (view.at(c), r * BALL_OUT * z);
                        x + ring <= rb.0 || x - ring >= rb.2 || y + ring <= rb.1 || y - ring >= rb.3
                    })
                })
        })
        .then_some(s)
}

/// A ball's reach with its ring, in its radius (the ring ends at 1.27, as [`super::cards`] reads it), and a little.
pub(super) const BALL_OUT: f64 = 1.3;

/// What the side banners are placed by: the match, its stage, the camera's keys and the fighters' moves.
struct Filmed<'a> {
    m: &'a Match,
    geo: &'a Geo,
    keys: &'a [CamKey],
    fighters: &'a Fighters,
}

/// The takeover's portraits keep this far (screen pixels) inside the part of the wall they stand in.
const PORTRAIT_PAD: f64 = 2.0;
/// A takeover's portrait smaller than this radius on the screen is left out, and one up to [`PORTRAIT_FADE`] bigger
/// fades as it shrinks towards it.
const PORTRAIT_LEAST: f64 = 7.0;
const PORTRAIT_FADE: f64 = 5.0;

/// The largest font pixel of a special's name on the wall, in world pixels.
const TAKE_CELL: f64 = 4.0;

/// The specials' LED wall takeovers and side banners over the whole match.
#[derive(Clone, Debug, PartialEq)]
pub struct Banners {
    geo: Geo,
    takes: Vec<Take>,
}

impl Banners {
    /// The specials of the recorded match `m` on the stage `geo`, filmed by the camera `keys`, with the `fighters`
    /// moving on it.
    pub fn new(m: &Match, geo: &Geo, keys: &[CamKey], fighters: &Fighters) -> Banners {
        let ko = m.t_ko.unwrap_or(f64::INFINITY);
        let on = Filmed { m, geo, keys, fighters };
        let takes = m
            .turns
            .iter()
            .filter_map(|t| match (&t.play, t.mover) {
                (TurnPlay::Special { level, name, .. }, Some(who)) => {
                    let f = &m.fighters[who];
                    let right = if m.kind == MatchKind::FreeForAll {
                        2 * i32::from(f.start.c) >= i32::from(m.stage)
                    } else {
                        f.side == 1
                    };
                    let low = *level == Level::Low;
                    let showing = showing(&on, t.t_one, ko, name, low, !right);
                    Some(Take {
                        one: t.t_one,
                        end: (t.t_one + LED_AFTER).min(ko),
                        name: name.clone(),
                        who,
                        right,
                        low,
                        showing,
                    })
                }
                _ => None,
            })
            .collect();
        Banners { geo: *geo, takes }
    }

    /// The takeover standing at `t`, if one does, and how far it has come in (0 to 1). It ends at the K.O.
    fn take_at(&self, t: f64) -> Option<(&Take, f64)> {
        // the wall's timing is the camera's, which keeps the wall in view while it speaks
        let e = self.takes.iter().find(|e| t >= e.one - LED_BEFORE && t < e.end)?;
        let u = seg(t, e.one - LED_BEFORE, e.one - LED_BEFORE + TAKE_FADE)
            * (1.0 - seg(t, e.one + LED_AFTER - TAKE_FADE, e.one + LED_AFTER));
        (u > 0.0).then_some((e, u))
    }

    /// The LED wall's takeover at `t` (`wallTake11`), in the world through `pen`: the side's colour (never the
    /// K.O.'s gold) with turning rays and the fighter at both ends. Its name is drawn on the screen
    /// ([`Banners::draw_led_words`]).
    pub fn draw_led(&self, pen: &mut Pen, t: f64, colors: &[V3], rings: &[V3], sprites: &[BallSprites]) {
        let Some((e, u)) = self.take_at(t) else {
            return;
        };
        let boom = dmath::sin(seg(t, e.one, e.one + 0.5) * dmath::PI);
        let ((x0, x1), y0, y1) = (WALL_X, LED_TOP, self.geo.led_bottom());
        let mid = (x0 + x1) / 2.0;
        let my = (y0 + y1) / 2.0;
        let ring = rings.get(e.who).copied().unwrap_or([200.0; 3]);
        let own = colors.get(e.who).copied().unwrap_or(ring);
        pen.rect(x0, y0, x1 - x0, y1 - y0, take_colour(ring), 0.9 * u);
        for i in 0..14 {
            let an = f64::from(i) * dmath::TAU / 14.0 + t * 0.8;
            let tri = [
                (mid, my),
                (mid + dmath::cos(an - 0.1) * 220.0, my + dmath::sin(an - 0.1) * 220.0),
                (mid + dmath::cos(an + 0.1) * 220.0, my + dmath::sin(an + 0.1) * 220.0),
            ];
            let clipped = clip(&tri, (x0, y0, x1, y1));
            if clipped.len() >= 3 {
                pen.poly(&clipped, if i % 2 == 1 { WHITE } else { take_colour(own) }, 0.22 * u);
            }
        }
        let r = (22.0 + 6.0 * boom).min((y1 - y0) * 0.38);
        let k = self.geo.k();
        let view = pen.view();
        for x in [84.0, 276.0] {
            let Some((y, r)) = self.portrait(e, &view, (x, my), r) else {
                continue;
            };
            // a portrait made small by the room fades out before it is left out
            let fade = seg(r * view.z, PORTRAIT_LEAST, PORTRAIT_LEAST + PORTRAIT_FADE);
            let look = BallLook {
                col: own,
                ring,
                angle: 0.0,
                squash: 1.0,
                alpha: u * fade,
                white: 0.0,
            };
            ball(pen, sprites.get(e.who), (x, y), r, k, &look);
        }
    }

    /// Where a portrait of the takeover `e`'s fighter stands on the wall seen through `view` (R2): its middle's
    /// height and its radius in the world, from its place `at` with radius `r`, moved down and made smaller as need
    /// be so it stands whole with its ring in the part of the wall that shows below the top bar, and below the side
    /// banner's ribbon or the wall's own words (whichever names the special) where they stand above it. None where
    /// that leaves no room for it.
    fn portrait(&self, e: &Take, view: &View, at: (f64, f64), r: f64) -> Option<(f64, f64)> {
        let k = self.geo.k();
        let edge = ring_radius(0.0, k) + ring_width(k) / 2.0;
        let sx = view.at(at).0;
        let wide = (r + edge) * view.z;
        // the name's box on the screen, across and its foot
        let name = match e.showing {
            Some(_) => {
                let (_, wd, hgt) = sized(&e.name, e.low);
                let rb = ribbon_box(!e.right, wd, TOP_BAR, hgt);
                Some((rb.0, rb.2, rb.3))
            }
            None => self
                .name_words(e, view)
                .map(|w| (f64::from(w.bx[0]), f64::from(w.bx[2]), f64::from(w.bx[3]))),
        };
        let under = name
            .filter(|&(x0, x1, _)| sx + wide > x0 && sx - wide < x1)
            .map_or(TOP_BAR, |(_, _, foot)| foot.max(TOP_BAR));
        let top = view.at((0.0, LED_TOP)).1.max(under) + PORTRAIT_PAD;
        let foot = view.at((0.0, self.geo.led_bottom())).1.min(view.h) - PORTRAIT_PAD;
        let r = r.min((foot - top) / 2.0 / view.z - edge);
        if r * view.z < PORTRAIT_LEAST {
            return None;
        }
        let reach = (r + edge) * view.z;
        let y = view.at(at).1.max(top + reach).min(foot - reach);
        Some((view.cy + (y - view.h / 2.0) / view.z, r))
    }

    /// The takeover's name at `t` on the frame `img`, over the world (so nothing on the stage covers it): across the
    /// part of the wall the camera `view` shows below the top bar, filed in `log` while it stands still. None while
    /// its side banner names it.
    pub fn draw_led_words(&self, img: &mut Rgb8, log: &mut DrawLog, view: &View, t: f64) {
        let Some((e, u)) = self.take_at(t).filter(|(e, _)| e.showing.is_none()) else {
            return;
        };
        if let Some(w) = self.name_words(e, view) {
            Pen::new(img, screen()).words(&e.name, w.at, w.cell, WHITE, INK, u);
            if u >= 0.999 {
                log.note(w.bx[0], w.bx[1], w.bx[2], w.bx[3], Kind::Label, &e.name);
            }
        }
    }

    /// Where the name of the special `e` stands on the wall seen through `view`.
    fn name_words(&self, e: &Take, view: &View) -> Option<WallWords> {
        wall_words(&self.geo, view, TOP_BAR, e.name.chars().count(), TAKE_CELL, true)
    }

    /// Where the name of the special whose one is `one` stands on the wall seen through `view`, if it is one.
    #[cfg(test)]
    pub(super) fn name_words_at(&self, one: f64, view: &View) -> Option<WallWords> {
        let e = self.takes.iter().find(|e| e.one == one)?;
        self.name_words(e, view)
    }

    /// Whether the special whose one is `one` has a side banner.
    #[cfg(test)]
    pub(super) fn banner_at(&self, one: f64) -> bool {
        self.takes.iter().any(|e| e.one == one && e.showing.is_some())
    }

    /// The box `(x0, y0, x1, y1)` the side banner's ribbon stands in at `t`, if one shows then (its whole box, as it
    /// stands once flown in).
    #[cfg(test)]
    pub(super) fn ribbon_at(&self, t: f64) -> Option<(f64, f64, f64, f64)> {
        self.takes.iter().find_map(|e| {
            e.showing.filter(|s| t >= s.t_in && t < s.t_out)?;
            let (_, wd, hgt) = sized(&e.name, e.low);
            Some(ribbon_box(!e.right, wd, TOP_BAR, hgt))
        })
    }

    /// The side banner showing at `t`: its special, its showing, how far it has flown in (0 out of the frame, 1
    /// standing) and how far across it stands from its place, in screen pixels. It flies out over its last 0.2 s,
    /// unless the K.O. cuts its window: then it stands until the K.O. and is gone with it.
    fn flown(&self, t: f64) -> Option<(&Take, Showing, f64, f64)> {
        let (e, show) = self
            .takes
            .iter()
            .find_map(|e| e.showing.filter(|s| t >= s.t_in && t < s.t_out).map(|s| (e, s)))?;
        let (u, hold) = (t - show.t_in, show.t_out - show.t_in);
        let (_, wd, _) = sized(&e.name, e.low);
        let out = if show.at_ko {
            0.0
        } else {
            ease_in((u - (hold - 0.2)) / 0.2)
        };
        let k = ease_out(u / 0.14) * (1.0 - out);
        let off = (1.0 - k) * wd;
        Some((e, show, k, if e.right { off } else { -off }))
    }

    /// The box `(x0, y0, x1, y1)` the side banner's words are drawn in at `t`, if they are: they ride on the
    /// ribbon as it flies in and out (R3: the name stays on it until it has left the frame).
    #[cfg(test)]
    pub(super) fn banner_words_at(&self, t: f64) -> Option<(i32, i32, i32, i32)> {
        let (e, _, k, dx) = self.flown(t)?;
        let (mask, _, hgt) = sized(&e.name, e.low);
        let (x0, y0, x1, y1) = words_box(&mask, !e.right, TOP_BAR, hgt);
        let dx = dx.round() as i32;
        (k > 0.0).then_some((x0 + dx, y0, x1 + dx, y1))
    }

    /// The side banner (N4) at `t` on the frame `img`, its words filed in `log` while it stands still. Its words
    /// ride on it as it flies in and out.
    pub fn draw_banner(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, rings: &[V3]) {
        let Some((e, show, k, dx)) = self.flown(t) else {
            return;
        };
        let left = !e.right;
        let (mask, wd, hgt) = sized(&e.name, e.low);
        let y = TOP_BAR;
        let mx = |x: f64| if left { x + dx } else { W as f64 - x + dx };
        let col = rings.get(e.who).copied().unwrap_or([200.0; 3]);
        let body = ribbon(img, &mx, wd, y, hgt, col);
        if k > 0.0 {
            let (x0, y0, x1, y1) = words_box(&mask, left, y, hgt);
            let dx = dx.round() as i32;
            font::stamp(img, &mask, x0 + dx, y0, [255, 255, 255], Some(font::OUTLINE), true, 1.0);
            if dx == 0 {
                log.note(x0, y0, x1, y1, Kind::Caption, &e.name);
            }
        }
        ribbon_flash(img, &body, t - show.t_in);
    }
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
    use super::*;
    use crate::dive::camera::cam_plan;
    use crate::dive::tests::{cracking, every_kit, matches};

    /// The words the side banner shows at `t`, and the screen's y of the LED wall's foot then (`keys` the camera).
    type Words = Vec<(i32, i32, i32, i32)>;

    fn words_at(b: &Banners, keys: &[CamKey], geo: &Geo, t: f64) -> (Words, f64) {
        let (cx, cy, z) = cam_at(keys, t);
        let view = View::frame(cx, cy, z);
        let mut img: Rgb8 = Img::new(W, crate::config::H, 3);
        let mut log = DrawLog::new();
        b.draw_banner(&mut img, &mut log, t, &[[200.0; 3]; 8]);
        (
            log.boxes.iter().map(|n| (n.x0, n.y0, n.x1, n.y1)).collect(),
            view.at((0.0, geo.led_bottom())).1,
        )
    }

    /// Ruling 47: every special's side banner, where it shows, stands just under the top bar for the takeover's
    /// whole window (flying in and out at its ends), its ribbon at most [`RIBBON_MOST`] high and over the LED wall
    /// the camera keeps in every frame (Ruling 51: the wall's top at most [`OVER_WALL`] under the ribbon's top),
    /// its words inside the safe zone in one place; while it shows the wall has no words of its own (the banner is
    /// its name); nothing from the K.O. on. At 30 and 60 frames a second.
    #[test]
    fn every_banner_is_the_walls_name_under_the_bar() {
        let (mut named, mut takes) = (0usize, 0usize);
        for (i, m) in matches().iter().chain([cracking()]).chain(every_kit()).enumerate() {
            let geo = Geo::new(m.stage);
            let keys = cam_plan(m);
            let banners = Banners::new(m, &geo, &keys, &Fighters::new(m, &geo));
            let ko = m.t_ko.unwrap_or(f64::INFINITY);
            for e in &banners.takes {
                takes += 1;
                let Some(s) = e.showing else {
                    continue;
                };
                named += 1;
                assert!(
                    (s.t_in - (e.one - LED_BEFORE)).abs() < 1e-9,
                    "match {i} {}: in with the wall",
                    e.name
                );
                assert!(
                    (s.t_out - (e.one + LED_AFTER).min(ko)).abs() < 1e-9,
                    "match {i} {}: out with the wall, by the K.O.",
                    e.name
                );
                let (_, wd, hgt) = sized(&e.name, e.low);
                assert!(hgt <= RIBBON_MOST, "match {i} {}: a ribbon {hgt} high", e.name);
                let ribbon = ribbon_box(!e.right, wd, TOP_BAR, hgt);
                for fps in [30.0, 60.0] {
                    let mut ys = Vec::new();
                    let mut f = (s.t_in * fps).ceil() as i64;
                    while (f as f64) / fps < s.t_out {
                        let t = f as f64 / fps;
                        let (words, wall_foot) = words_at(&banners, &keys, &geo, t);
                        assert!(
                            ribbon.3 <= wall_foot + 1e-9,
                            "match {i} {} at {t:.3}: the ribbon's foot {} under the wall's {wall_foot:.1}",
                            e.name,
                            ribbon.3
                        );
                        let (cx, cy, z) = cam_at(&keys, t);
                        let wall_top = View::frame(cx, cy, z).at((0.0, LED_TOP)).1;
                        assert!(
                            wall_top <= TOP_BAR + OVER_WALL + HAIR,
                            "match {i} {} at {t:.3}: the wall's top at {wall_top:.1}, the ribbon over the sky",
                            e.name
                        );
                        let mut img: Rgb8 = Img::new(W, crate::config::H, 3);
                        let mut wall = DrawLog::new();
                        banners.draw_led_words(&mut img, &mut wall, &View::frame(cx, cy, z), t);
                        assert!(wall.boxes.is_empty(), "match {i} {} at {t:.3}: the name twice", e.name);
                        for &(bx0, by0, bx1, by1) in &words {
                            assert_eq!(safe_overshoot(bx0, by0, bx1, by1), 0, "match {i} {}", e.name);
                            assert!(f64::from(by0) >= TOP_BAR, "match {i} {}: below the top bar", e.name);
                            assert!(t < ko, "match {i} {} at {t:.3}: a banner from the K.O. on", e.name);
                            ys.push((f, by0));
                        }
                        if t >= s.t_in + 0.15 && t < s.t_out - 0.25 {
                            assert!(!words.is_empty(), "match {i} {} at {t:.3}: the banner names it", e.name);
                        }
                        f += 1;
                    }
                    // one place, one run
                    assert!(
                        ys.windows(2).all(|w| w[0].1 == w[1].1 && w[1].0 == w[0].0 + 1),
                        "match {i} {}: the banner's words move or come back: {ys:?}",
                        e.name
                    );
                }
            }
        }
        eprintln!(
            "banners shown for {named} of {takes} specials ({:.1} %)",
            100.0 * named as f64 / takes as f64
        );
        assert!(named * 10 >= takes * 9, "{named} of {takes} specials have a banner");
    }

    /// R3: a side banner's name rides on its ribbon as it flies in and out, at least half of it on the screen
    /// from the moment it has flown in until the ribbon is half way out (so no frame of the takeover is nameless:
    /// the wall's own words stay hidden while the banner shows).
    #[test]
    fn the_banner_keeps_its_name_until_it_has_flown_out() {
        let mut seen = 0;
        for (i, m) in matches().iter().chain([cracking()]).enumerate() {
            let geo = Geo::new(m.stage);
            let banners = Banners::new(m, &geo, &cam_plan(m), &Fighters::new(m, &geo));
            for e in &banners.takes {
                let Some(s) = e.showing else { continue };
                let (mask, _, _) = sized(&e.name, e.low);
                let mut f = (s.t_in * FPS).ceil() as i64;
                while (f as f64) / FPS < s.t_out {
                    let t = f as f64 / FPS;
                    f += 1;
                    let (_, _, k, _) = banners.flown(t).expect("the banner shows");
                    let words = banners.banner_words_at(t);
                    assert_eq!(
                        words.is_some(),
                        k > 0.0,
                        "match {i} {} at {t:.3}: words on the ribbon",
                        e.name
                    );
                    if t >= s.t_in + 0.14 && t < s.t_out - 0.1 {
                        let (x0, _, x1, _) = words.unwrap();
                        let shows = x1.min(W as i32) - x0.max(0);
                        assert!(
                            2 * shows >= mask.w as i32,
                            "match {i} {} at {t:.3}: {shows} px of its name on the screen",
                            e.name
                        );
                        seen += 1;
                    }
                }
            }
        }
        assert!(seen > 1000, "{seen} frames");
    }

    /// N3: a side banner whose window the K.O. cuts stands whole with its name from when it has flown in until
    /// the K.O. (no fly-out, so the strike frame names the special), and from the K.O. on there is none (Ruling
    /// 41). The fixtures, the cracking floor, the three still files (the Free For All's PEDAL TONE lands the K.O.)
    /// and every kit, at 60 and 30 frames a second.
    #[test]
    fn a_banner_the_ko_cuts_stands_named_until_the_ko() {
        let stills = crate::dive::tests::still_matches();
        let (mut cut, mut frames) = (Vec::new(), 0);
        for (i, m) in matches()
            .iter()
            .chain([cracking()])
            .chain(stills.iter())
            .chain(every_kit())
            .enumerate()
        {
            let geo = Geo::new(m.stage);
            let banners = Banners::new(m, &geo, &cam_plan(m), &Fighters::new(m, &geo));
            let Some(ko) = m.t_ko else { continue };
            for e in &banners.takes {
                let Some(s) = e.showing.filter(|s| s.at_ko) else {
                    continue;
                };
                assert_eq!(s.t_out, ko, "match {i} {}", e.name);
                cut.push(e.name.clone());
                let (mask, _, hgt) = sized(&e.name, e.low);
                let whole = words_box(&mask, !e.right, TOP_BAR, hgt);
                for fps in [60.0, 30.0] {
                    let mut f = ((s.t_in + 0.14) * fps).ceil() as i64;
                    while (f as f64) / fps < ko + 1.0 {
                        let t = f as f64 / fps;
                        f += 1;
                        let mut img: Rgb8 = Img::new(W, crate::config::H, 3);
                        let mut log = DrawLog::new();
                        banners.draw_banner(&mut img, &mut log, t, &[[200.0; 3]; 8]);
                        let named: Vec<_> = log
                            .boxes
                            .iter()
                            .map(|n| (n.x0, n.y0, n.x1, n.y1, n.info.clone()))
                            .collect();
                        if t < ko {
                            let (_, _, k, dx) = banners.flown(t).expect("the banner shows");
                            assert!(
                                k == 1.0 && dx == 0.0,
                                "match {i} {} at {t:.3}: flown {k:.3}, {dx:.1} px off",
                                e.name
                            );
                            assert_eq!(
                                named,
                                vec![(whole.0, whole.1, whole.2, whole.3, e.name.clone())],
                                "match {i} {} at {t:.3}: its name whole",
                                e.name
                            );
                            frames += 1;
                        } else {
                            assert!(
                                banners.flown(t).is_none() && named.is_empty(),
                                "match {i} {} at {t:.3}: a banner from the K.O. on",
                                e.name
                            );
                            assert!(
                                img.data.iter().all(|&v| v == 0),
                                "match {i} {} at {t:.3}: a ribbon drawn from the K.O. on",
                                e.name
                            );
                        }
                    }
                }
            }
        }
        eprintln!("K.O.-cut banners: {} ({cut:?}), {frames} frames", cut.len());
        assert!(
            cut.iter().any(|n| n == "PEDAL TONE"),
            "the Free For All still's PEDAL TONE is cut by the K.O."
        );
    }

    /// Ruling 47 and the stills' "crowded LOW": a banner's words keep a clear pixel row from its ribbon's stripe
    /// and its foot line (a LOW name is scale 2 where scale 3 would crowd them), for every kit's specials.
    #[test]
    fn banner_words_keep_clear_of_the_ribbons_lines() {
        let mut names: Vec<(String, bool)> = Vec::new();
        for k in bf_stagedive::kit::KITS {
            for sp in k.specials {
                names.push((sp.name.to_string(), sp.level == Level::Low));
            }
        }
        assert!(names.iter().any(|n| n.1), "a LOW special");
        for (name, low) in names {
            let (mask, _, hgt) = sized(&name, low);
            let (_, y0, _, y1) = words_box(&mask, true, TOP_BAR, hgt);
            // the words' edge above (a row) and edge and shadow below (two rows)
            let (top, foot) = (f64::from(y0 - 1), f64::from(y1 + 2));
            assert!(top >= TOP_BAR + 4.0, "{name}: words from {top} on the stripe");
            assert!(
                foot <= TOP_BAR + hgt - 4.0,
                "{name}: words to {foot} on the foot line ({hgt} high)"
            );
        }
    }

    /// R2: the takeover's portraits stand whole in the part of the wall that shows, below the top bar and never
    /// under the special's name (the side banner's ribbon or the wall's own words), or are left out of a frame with
    /// no room for them; at 30 and 60 frames a second.
    #[test]
    fn takeover_portraits_stand_clear_of_the_bar_and_the_ribbon() {
        let (mut shown, mut left_out) = (0usize, 0usize);
        for (i, m) in matches().iter().chain([cracking()]).chain(every_kit()).enumerate() {
            let geo = Geo::new(m.stage);
            let keys = cam_plan(m);
            let banners = Banners::new(m, &geo, &keys, &Fighters::new(m, &geo));
            let k = geo.k();
            let (y0, y1) = (LED_TOP, geo.led_bottom());
            for e in &banners.takes {
                for fps in [30.0, 60.0] {
                    let mut f = ((e.one - LED_BEFORE) * fps).ceil() as i64;
                    while (f as f64) / fps < e.end {
                        let t = f as f64 / fps;
                        f += 1;
                        let (cx, cy, z) = cam_at(&keys, t);
                        let view = View::frame(cx, cy, z);
                        // the name's box: the ribbon, or the wall's own words
                        let name = match e.showing {
                            Some(_) => {
                                let (_, wd, hgt) = sized(&e.name, e.low);
                                Some(ribbon_box(!e.right, wd, TOP_BAR, hgt))
                            }
                            None => banners.name_words(e, &view).map(|w| {
                                let b = w.bx.map(f64::from);
                                (b[0], b[1], b[2], b[3])
                            }),
                        };
                        for x in [84.0, 276.0] {
                            let r_most = 28.0f64.min((y1 - y0) * 0.38);
                            let Some((my, r)) = banners.portrait(e, &view, (x, (y0 + y1) / 2.0), r_most) else {
                                left_out += 1;
                                continue;
                            };
                            shown += 1;
                            let reach = (ring_radius(r, k) + ring_width(k) / 2.0) * z;
                            let (sx, sy) = view.at((x, my));
                            assert!(
                                sy - reach >= TOP_BAR.max(view.at((0.0, LED_TOP)).1) - 1e-9,
                                "match {i} {} at {t:.3}: a portrait from {:.1} under the bar or off the wall",
                                e.name,
                                sy - reach
                            );
                            assert!(
                                sy + reach <= view.at((0.0, y1)).1 + 1e-9,
                                "match {i} {} at {t:.3}: a portrait below the wall",
                                e.name
                            );
                            if let Some((nx0, _, nx1, ny1)) = name {
                                assert!(
                                    sx + reach <= nx0 || sx - reach >= nx1 || sy - reach >= ny1 - 1e-9,
                                    "match {i} {} at {t:.3}: a portrait at ({sx:.1}, {sy:.1}) r {:.1} under its name {name:?}",
                                    e.name,
                                    r * z
                                );
                            }
                            assert!(r * z >= PORTRAIT_LEAST - 1e-9);
                        }
                    }
                }
            }
        }
        eprintln!("takeover frames with portraits: {shown}, without: {left_out}");
        assert!(shown > 1000, "{shown} frames with portraits");
    }

    /// A takeover never fills the wall with the K.O.'s gold: side A's yellow turns deep, other colours stay.
    /// One timing, one place: the wall's takeover stands only while the camera keeps the wall in view
    /// ([`super::super::camera::speaks`]), and from its start to its end.
    #[test]
    fn takeover_stands_while_the_camera_keeps_the_wall() {
        for (i, m) in matches().iter().enumerate() {
            let geo = Geo::new(m.stage);
            let banners = Banners::new(m, &geo, &cam_plan(m), &Fighters::new(m, &geo));
            let windows = crate::dive::camera::speaks(m);
            let ko = m.t_ko.unwrap_or(f64::INFINITY);
            for e in &banners.takes {
                for t in [e.one - LED_BEFORE + 0.05, e.one, e.one + LED_AFTER - 0.05]
                    .into_iter()
                    .filter(|&t| t < ko)
                {
                    assert!(
                        banners.take_at(t).is_some(),
                        "match {i} {} at {t:.2}: the wall speaks",
                        e.name
                    );
                }
            }
            let mut f = 0;
            while f64::from(f) / 60.0 < 61.0 {
                let t = f64::from(f) / 60.0;
                f += 1;
                if banners.take_at(t).is_some() {
                    assert!(
                        windows.iter().any(|&(a, b)| t >= a && t < b),
                        "match {i} at {t:.3}: a takeover the camera does not keep in view"
                    );
                }
            }
        }
    }

    #[test]
    fn takeover_is_never_ko_gold() {
        // the K.O.'s gold and side A's yellow read as gold; the old deep shade (x 0.5) still did (stills #17)
        for c in [
            GOLD,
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
            for (cx, cy, z) in [
                (180.0, 320.0, 1.0),
                (180.0, 300.0, 1.4),
                (120.0, 260.0, 2.0),
                (250.0, 330.0, 2.0),
            ] {
                let view = View::frame(cx, cy, z);
                let (x0, y0, x1, y1) = wall_window(&geo, &view, TOP_BAR);
                for chars in [4, 14, 26] {
                    match wall_words(&geo, &view, TOP_BAR, chars, 5.0, chars != 4) {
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
