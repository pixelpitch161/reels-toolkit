//! A special standing out on screen (design 5.8 XV1, 6.2; N4; the kit's `wallTake11` and `banners7`): its name takes
//! over the LED wall in its side's colour, the fighter on either side of it, and a side banner names it as boxing's
//! do, from its side of the screen. These are the only words of the play, and never over the floor.
//!
//! The LED wall's words (a special's name here, the K.O. and the winners in [`super::cards`]) stand on the screen in
//! the part of the wall the frame shows below the top bar, sized to fit it ([`wall_words`]), drawn over the world (so
//! nothing on the stage covers them) and filed in the draw log. A takeover never fills the wall with the K.O.'s gold ([`take_colour`]).
//!
//! The side banner holds one place for its whole showing (as boxing's N4): one of two bands of the safe zone, just
//! under the top bar or at the safe zone's foot, picked once per special, where through the camera's plan (frame by
//! frame) its words keep off the floor and its ribbon off the LED wall's words. It shows for the longest such run of
//! its time (the one that holds its one, if any does), and never from the K.O. on; with no run long enough to read it
//! is not shown at all, ribbon and words together (the LED wall still names the special).

use bf_core::dmath;
use bf_stagedive::kit::Level;
use bf_stagedive::lineup::Kind as MatchKind;
use bf_stagedive::record::{Match, TurnPlay};

use super::camera::{CamKey, LED_AFTER, LED_BEFORE, cam_at};
use super::fighters::{BallLook, ball, seg};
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
/// The banner's words keep this far from the floor.
const CLEAR: f64 = 2.0;
/// A banner comes in this long before its one (the kit's `banners7`), as the LED wall's takeover does...
const BEFORE: f64 = LED_BEFORE;
/// ...and is gone this long after it.
const AFTER: f64 = 1.0;
/// The takeover fades in over this long from [`LED_BEFORE`] before its one, and out over this long until
/// [`LED_AFTER`] after.
const TAKE_FADE: f64 = 0.3;
/// How fine the camera is read for a banner's band: every frame at 60 frames a second, and so every frame at 30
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
/// A takeover's colour keeps at least this far (in RGB) from the K.O.'s gold.
pub(super) const NOT_GOLD: f64 = 100.0;

/// Where on the screen a side banner stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Band {
    /// Just under the top bar, above the floor.
    Above,
    /// At the foot of the safe zone, below the floor.
    Below,
}

/// A side banner in its band, from when it flies in to when it has flown out.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Showing {
    band: Band,
    t_in: f64,
    t_out: f64,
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
    /// Its side banner's one showing, if it has a place to show.
    showing: Option<Showing>,
    /// The top of the part of the wall its name stands in: the top bar's foot, or under its banner's ribbon when
    /// that stands just under the bar.
    words_top: f64,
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

/// The colour a special's takeover fills the LED wall with: its side's ring, unless that reads as the K.O.'s gold
/// (closer than [`NOT_GOLD`]), then the ring's deep shade.
pub(super) fn take_colour(ring: V3) -> V3 {
    let d = (0..3)
        .map(|k| (ring[k] - GOLD[k]) * (ring[k] - GOLD[k]))
        .sum::<f64>()
        .sqrt();
    if d < NOT_GOLD { ring.map(|v| v * 0.5) } else { ring }
}

/// The side banner's size for a name: its words' mask, the ribbon's width and height.
fn sized(name: &str, low: bool) -> (Img<u8>, f64, f64) {
    let scale: u32 = if low && name.chars().count() <= 14 { 3 } else { 2 };
    let mask = font::text_mask(name, scale);
    let (tw, th) = (mask.w as f64, mask.h as f64);
    (mask, (tw + 68.0).max(150.0), th + 14.0)
}

/// The ribbon's top in `band` for a ribbon `hgt` high: right under the top bar, or with its words' foot on the
/// safe zone's.
fn band_y(band: Band, hgt: f64) -> f64 {
    match band {
        Band::Above => TOP_BAR,
        Band::Below => f64::from(SAFE.3) - hgt + 7.0,
    }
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

/// The floor's box on the screen seen through `view`.
fn floor_box(geo: &Geo, view: &View) -> (f64, f64, f64, f64) {
    let (x0, y0) = view.at((geo.x0, geo.y0));
    let (x1, y1) = view.at((geo.x1(), geo.front()));
    (x0, y0, x1, y1)
}

/// Whether the spans `a0..a1` and `b0..b1` keep `gap` apart.
fn apart(a0: f64, a1: f64, b0: f64, b1: f64, gap: f64) -> bool {
    a1 + gap <= b0 || b1 + gap <= a0
}

/// Whether the boxes `a` and `b` keep `gap` apart (across or up and down).
fn boxes_apart(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64), gap: f64) -> bool {
    apart(a.0, a.2, b.0, b.2, gap) || apart(a.1, a.3, b.1, b.3, gap)
}

/// The side banner's one showing for the special `name` whose one is `one` (its time from [`BEFORE`] before to
/// [`AFTER`] after, cut at `ko`): in each frame of its time, the bands where its words keep off the floor (by
/// [`CLEAR`]) and its ribbon off the LED wall's words (the special's name) as the camera `keys` see it; then, of every
/// band's clear runs, the longest that holds the one, else the longest. None when no run is long enough to read.
fn showing(geo: &Geo, keys: &[CamKey], one: f64, ko: f64, name: &str, low: bool, left: bool) -> Option<Showing> {
    let (mask, wd, hgt) = sized(name, low);
    let f0 = ((one - BEFORE) * FPS).ceil() as i64;
    let f1 = ((one + AFTER).min(ko) * FPS).ceil() as i64;
    let times: Vec<f64> = (f0..f1).map(|f| f as f64 / FPS).collect();
    let chars = name.chars().count();
    let clear = |band: Band, t: f64| {
        let (cx, cy, z) = cam_at(keys, t);
        let view = View::frame(cx, cy, z);
        let y = band_y(band, hgt);
        let (bx0, by0, bx1, by1) = words_box(&mask, left, y, hgt);
        let words = (f64::from(bx0), f64::from(by0), f64::from(bx1), f64::from(by1));
        let off_floor = boxes_apart(words, floor_box(geo, &view), CLEAR);
        // under the bar the name moves down under the ribbon, and must still fit there
        let off_wall = match wall_words(geo, &view, TOP_BAR, chars, TAKE_CELL, true) {
            None => true,
            Some(w) if band == Band::Below => {
                let b = w.bx.map(f64::from);
                boxes_apart(ribbon_box(left, wd, y, hgt), (b[0], b[1], b[2], b[3]), CLEAR)
            }
            Some(_) => wall_words(geo, &view, under_ribbon(hgt), chars, TAKE_CELL, true).is_some(),
        };
        off_floor && off_wall && safe_overshoot(bx0, by0, bx1, by1) == 0
    };
    let mut best: Option<(bool, usize, usize, Band)> = None;
    for band in [Band::Below, Band::Above] {
        let mut i = 0;
        while i < times.len() {
            let len = times[i..].iter().take_while(|&&t| clear(band, t)).count();
            if len == 0 {
                i += 1;
                continue;
            }
            let holds = times[i] <= one && times.get(i + len).is_none_or(|&t| t > one);
            if best.is_none_or(|(h, l, _, _)| (holds, len) > (h, l)) {
                best = Some((holds, len, i, band));
            }
            i += len;
        }
    }
    let (_, len, i, band) = best?;
    let t_out = times.get(i + len).copied().unwrap_or((one + AFTER).min(ko));
    let s = Showing {
        band,
        t_in: times[i],
        t_out,
    };
    (s.t_out - s.t_in >= SHORTEST).then_some(s)
}

/// The top of the part of the wall a special's name stands in when its banner, `hgt` high, stands just under the
/// top bar: under the ribbon.
fn under_ribbon(hgt: f64) -> f64 {
    band_y(Band::Above, hgt) + hgt + 1.0 + CLEAR
}

/// The largest font pixel of a special's name on the wall, in world pixels.
const TAKE_CELL: f64 = 4.0;

/// The specials' LED wall takeovers and side banners over the whole match.
#[derive(Clone, Debug, PartialEq)]
pub struct Banners {
    geo: Geo,
    takes: Vec<Take>,
}

impl Banners {
    /// The specials of the recorded match `m` on the stage `geo`, filmed by the camera `keys`.
    pub fn new(m: &Match, geo: &Geo, keys: &[CamKey]) -> Banners {
        let ko = m.t_ko.unwrap_or(f64::INFINITY);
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
                    let showing = showing(geo, keys, t.t_one, ko, name, low, !right);
                    let words_top = match showing {
                        Some(s) if s.band == Band::Above => under_ribbon(sized(name, low).2),
                        _ => TOP_BAR,
                    };
                    Some(Take {
                        one: t.t_one,
                        end: (t.t_one + LED_AFTER).min(ko),
                        name: name.clone(),
                        who,
                        right,
                        low,
                        showing,
                        words_top,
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
        for x in [84.0, 276.0] {
            let look = BallLook {
                col: own,
                ring,
                angle: 0.0,
                squash: 1.0,
                alpha: u,
                white: 0.0,
            };
            ball(pen, sprites.get(e.who), (x, my), r, k, &look);
        }
    }

    /// The takeover's name at `t` on the frame `img`, over the world (so nothing on the stage covers it): across the
    /// part of the wall the camera `view` shows below the top bar, filed in `log` while it stands still.
    pub fn draw_led_words(&self, img: &mut Rgb8, log: &mut DrawLog, view: &View, t: f64) {
        let Some((e, u)) = self.take_at(t) else {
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
        wall_words(&self.geo, view, e.words_top, e.name.chars().count(), TAKE_CELL, true)
    }

    /// Where the name of the special whose one is `one` stands on the wall seen through `view`, if it is one.
    #[cfg(test)]
    pub(super) fn name_words_at(&self, one: f64, view: &View) -> Option<WallWords> {
        let e = self.takes.iter().find(|e| e.one == one)?;
        self.name_words(e, view)
    }

    /// The side banner (N4) at `t` on the frame `img`, its words filed in `log`.
    pub fn draw_banner(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, rings: &[V3]) {
        let Some((e, show)) = self
            .takes
            .iter()
            .find_map(|e| e.showing.filter(|s| t >= s.t_in && t < s.t_out).map(|s| (e, s)))
        else {
            return;
        };
        let (u, hold) = (t - show.t_in, show.t_out - show.t_in);
        let left = !e.right;
        let (mask, wd, hgt) = sized(&e.name, e.low);
        let y = band_y(show.band, hgt);
        let k = ease_out(u / 0.14) * (1.0 - ease_in((u - (hold - 0.2)) / 0.2));
        let off = (1.0 - k) * -wd;
        let mx = |x: f64| if left { x + off } else { W as f64 - (x + off) };
        let col = rings.get(e.who).copied().unwrap_or([200.0; 3]);
        let body = ribbon(img, &mx, wd, y, hgt, col);
        if k > 0.85 {
            let (x0, y0, x1, y1) = words_box(&mask, left, y, hgt);
            font::stamp(img, &mask, x0, y0, [255, 255, 255], Some(font::OUTLINE), true, 1.0);
            log.note(x0, y0, x1, y1, Kind::Caption, &e.name);
        }
        ribbon_flash(img, &body, u);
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

    /// The words the side banner shows at `t` in `m` (with `keys` its camera), and the floor's box on the screen then.
    type Words = Vec<(i32, i32, i32, i32)>;

    fn words_at(b: &Banners, keys: &[CamKey], geo: &Geo, t: f64) -> (Words, (f64, f64, f64, f64)) {
        let (cx, cy, z) = cam_at(keys, t);
        let view = View::frame(cx, cy, z);
        let mut img: Rgb8 = Img::new(W, crate::config::H, 3);
        let mut log = DrawLog::new();
        b.draw_banner(&mut img, &mut log, t, &[[200.0; 3]; 8]);
        (
            log.boxes.iter().map(|n| (n.x0, n.y0, n.x1, n.y1)).collect(),
            floor_box(geo, &view),
        )
    }

    /// Every special's side banner, where it shows, names it in one place for its whole showing (one band, one run,
    /// the ribbon never covering the LED wall's words), never over the floor as the camera sees it, inside the safe
    /// zone below the top bar, and never from the K.O. on; at 30 and 60 frames a second.
    #[test]
    fn every_banner_holds_one_place_off_the_floor() {
        let (mut named, mut takes, mut shown, mut frames) = (0usize, 0usize, 0usize, 0usize);
        for (i, m) in matches().iter().chain([cracking()]).chain(every_kit()).enumerate() {
            let geo = Geo::new(m.stage);
            let keys = cam_plan(m);
            let banners = Banners::new(m, &geo, &keys);
            let ko = m.t_ko.unwrap_or(f64::INFINITY);
            for e in &banners.takes {
                takes += 1;
                named += usize::from(e.showing.is_some());
                if let Some(s) = e.showing {
                    assert!(s.t_out <= ko + 1e-9, "match {i} {}: gone by the K.O.", e.name);
                    let (_, wd, hgt) = sized(&e.name, e.low);
                    let ribbon = ribbon_box(!e.right, wd, band_y(s.band, hgt), hgt);
                    let mut f = (s.t_in * FPS).ceil() as i64;
                    while (f as f64) / FPS < s.t_out {
                        let (cx, cy, z) = cam_at(&keys, f as f64 / FPS);
                        let view = View::frame(cx, cy, z);
                        if let Some(w) = banners.name_words(e, &view) {
                            let b = w.bx.map(f64::from);
                            assert!(
                                boxes_apart(ribbon, (b[0], b[1], b[2], b[3]), 0.0),
                                "match {i} {} at {:.3}: the ribbon over the wall's words",
                                e.name,
                                f as f64 / FPS
                            );
                        }
                        f += 1;
                    }
                }
                for fps in [30.0, 60.0] {
                    let mut ys = Vec::new();
                    let mut f = ((e.one - BEFORE) * fps).ceil() as i64;
                    while (f as f64) / fps < e.one + AFTER {
                        let t = f as f64 / fps;
                        f += 1;
                        let (words, (x0, y0, x1, y1)) = words_at(&banners, &keys, &geo, t);
                        for &(bx0, by0, bx1, by1) in &words {
                            let over = f64::from(bx1) > x0
                                && f64::from(bx0) < x1
                                && f64::from(by1) > y0
                                && f64::from(by0) < y1;
                            assert!(!over, "match {i} {} at {t:.3}: its words over the floor", e.name);
                            assert_eq!(
                                safe_overshoot(bx0, by0, bx1, by1),
                                0,
                                "match {i} {}: inside the safe zone",
                                e.name
                            );
                            assert!(f64::from(by0) >= TOP_BAR, "match {i} {}: below the top bar", e.name);
                            assert!(t < ko, "match {i} {} at {t:.3}: a banner from the K.O. on", e.name);
                            ys.push((f, by0));
                        }
                        if fps == 30.0 && t >= e.one - BEFORE + 0.1 && t < e.one + AFTER - 0.2 && t < ko {
                            frames += 1;
                            shown += usize::from(!words.is_empty());
                        }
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
            "banners named {named} of {takes} specials; words shown on {shown} of {frames} frames ({:.1} %)",
            100.0 * shown as f64 / frames as f64
        );
        assert!(named * 10 >= takes * 9, "{named} of {takes} specials have a banner");
    }

    /// A takeover never fills the wall with the K.O.'s gold: side A's yellow turns deep, other colours stay.
    /// One timing, one place: the wall's takeover stands only while the camera keeps the wall in view
    /// ([`super::super::camera::speaks`]), and from its start to its end.
    #[test]
    fn takeover_stands_while_the_camera_keeps_the_wall() {
        for (i, m) in matches().iter().enumerate() {
            let geo = Geo::new(m.stage);
            let banners = Banners::new(m, &geo, &cam_plan(m));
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
        let dist = |c: V3| (0..3).map(|k| (c[k] - GOLD[k]) * (c[k] - GOLD[k])).sum::<f64>().sqrt();
        for ring in [
            [255.0, 214.0, 60.0],
            GOLD,
            [250.0, 200.0, 120.0],
            [176.0, 98.0, 255.0],
            [80.0, 220.0, 120.0],
            [255.0, 90.0, 90.0],
        ] {
            let c = take_colour(ring);
            assert!(dist(c) >= NOT_GOLD, "{ring:?} fills the wall {c:?}");
            if dist(ring) >= NOT_GOLD {
                assert_eq!(c, ring, "a colour far from gold stays");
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
