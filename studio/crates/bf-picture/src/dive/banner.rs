//! A special standing out on screen (design 5.8 XV1, 6.2; N4; the kit's `wallTake11` and `banners7`): its name takes
//! over the LED wall in its side's colour, the fighter on either side of it, and a side banner names it as boxing's
//! do, from its side of the screen. These are the only words of the play, and never over the floor: the side banner
//! stands in one of two bands of the safe zone, just under the top bar or at the safe zone's foot, the one the floor
//! keeps clear of as the camera moves through the banner's time (worked out from the camera's plan, frame by
//! frame). When the camera leaves neither band clear for its whole time, the banner shows in one band while it is
//! clear, flies out and comes back in the other; with no band clear it is not shown at all, ribbon and words
//! together (the LED wall still names the special).

use bf_core::dmath;
use bf_stagedive::kit::Level;
use bf_stagedive::lineup::Kind as MatchKind;
use bf_stagedive::record::{Match, TurnPlay};

use super::camera::{CamKey, cam_at};
use super::fighters::{BallLook, ball, seg};
use super::pen::{Pen, View};
use super::sprites::BallSprites;
use super::stage::{Geo, INK, LED_TOP};
use crate::bold::shared::{ribbon, ribbon_flash, words_x};
use crate::camera::V3;
use crate::config::{SAFE, W, safe_overshoot, safe_x1};
use crate::font;
use crate::img::{Img, Rgb8};
use crate::ui::{DrawLog, Kind};

const WHITE: V3 = [255.0, 255.0, 255.0];
/// The banner's words keep this far from the floor.
const CLEAR: f64 = 2.0;
/// A banner comes in this long before its one (the kit's `banners7`)...
const BEFORE: f64 = 1.2;
/// ...and is gone this long after it.
const AFTER: f64 = 1.0;
/// How fine the camera is read for a banner's band: every frame at 60 frames a second, and so every frame at 30
/// (frame `f` is at `f / fps` seconds, as the picture times it).
const FPS: f64 = 60.0;
/// A showing shorter than this is left out: too short to read.
const SHORTEST: f64 = 0.5;
/// The foot of the top bar (Task 16: the kit's 60-pixel bar of tokens with the LV2, LV3 and LOW pills under them,
/// from the safe zone's top): the banner keeps below it.
const TOP_BAR: f64 = 156.0;

/// Where on the screen a side banner stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Band {
    /// Just under the top bar, above the floor.
    Above,
    /// At the foot of the safe zone, below the floor.
    Below,
}

/// A side banner in one band, from when it flies in to when it has flown out.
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
    /// Its name.
    name: String,
    /// Who fired it.
    who: usize,
    /// Whether its banner comes from the right.
    right: bool,
    /// Whether it is a LOW special (a bigger banner).
    low: bool,
    /// Its side banner's showings, in time order.
    showings: Vec<Showing>,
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

/// The showings of a side banner for the special whose one is `one`: in each frame of its time, the bands whose
/// words the floor keeps clear of (by [`CLEAR`]) as the camera `keys` see it; then the longest clear run of a band
/// from the first clear frame, the next from where it ends, and so on. Showings too short to read are left out.
fn showings(geo: &Geo, keys: &[CamKey], one: f64, name: &str, low: bool, left: bool) -> Vec<Showing> {
    let (mask, _, hgt) = sized(name, low);
    let f0 = ((one - BEFORE) * FPS).ceil() as i64;
    let f1 = ((one + AFTER) * FPS).ceil() as i64;
    let times: Vec<f64> = (f0..f1).map(|f| f as f64 / FPS).collect();
    let clear = |band: Band, t: f64| {
        let (cx, cy, z) = cam_at(keys, t);
        let (x0, y0, x1, y1) = floor_box(geo, &View::frame(cx, cy, z));
        let (bx0, by0, bx1, by1) = words_box(&mask, left, band_y(band, hgt), hgt);
        let apart = |a0: f64, a1: f64, b0: f64, b1: f64| a1 + CLEAR <= b0 || b1 + CLEAR <= a0;
        let off_floor = apart(f64::from(bx0), f64::from(bx1), x0, x1) || apart(f64::from(by0), f64::from(by1), y0, y1);
        off_floor && safe_overshoot(bx0, by0, bx1, by1) == 0
    };
    let open: Vec<[bool; 2]> = times
        .iter()
        .map(|&t| [clear(Band::Above, t), clear(Band::Below, t)])
        .collect();
    let run = |from: usize, b: usize| open[from..].iter().take_while(|o| o[b]).count();
    let mut out = Vec::new();
    let mut i = 0;
    while i < times.len() {
        let (above, below) = (run(i, 0), run(i, 1));
        if above == 0 && below == 0 {
            i += 1;
            continue;
        }
        let (band, len) = if above >= below {
            (Band::Above, above)
        } else {
            (Band::Below, below)
        };
        let t_out = times.get(i + len).copied().unwrap_or(one + AFTER);
        out.push(Showing {
            band,
            t_in: times[i],
            t_out,
        });
        i += len;
    }
    out.retain(|s| s.t_out - s.t_in >= SHORTEST);
    out
}

/// The specials' LED wall takeovers and side banners over the whole match.
#[derive(Clone, Debug, PartialEq)]
pub struct Banners {
    geo: Geo,
    takes: Vec<Take>,
}

impl Banners {
    /// The specials of the recorded match `m` on the stage `geo`, filmed by the camera `keys`.
    pub fn new(m: &Match, geo: &Geo, keys: &[CamKey]) -> Banners {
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
                    Some(Take {
                        one: t.t_one,
                        name: name.clone(),
                        who,
                        right,
                        low,
                        showings: showings(geo, keys, t.t_one, name, low, !right),
                    })
                }
                _ => None,
            })
            .collect();
        Banners { geo: *geo, takes }
    }

    /// The LED wall's takeover at `t` (`wallTake11`), in the world: the side's colour with turning rays, the fighter
    /// at both ends and the special's name across it. The name is part of the stage, as the requester's sign is:
    /// it is not filed in the draw log (where a side banner over it would read as a caption over a label), and it
    /// stands above the floor in the world, so never over it on the screen.
    pub fn draw_led(&self, pen: &mut Pen, t: f64, colors: &[V3], rings: &[V3], sprites: &[BallSprites]) {
        let Some(e) = self.takes.iter().find(|e| t >= e.one - BEFORE && t < e.one + 1.6) else {
            return;
        };
        let u = seg(t, e.one - 1.2, e.one - 0.9) * (1.0 - seg(t, e.one + 1.3, e.one + 1.6));
        if u <= 0.0 {
            return;
        }
        let boom = dmath::sin(seg(t, e.one, e.one + 0.5) * dmath::PI);
        let (x0, x1, y0, y1) = (46.0, 314.0, LED_TOP, self.geo.led_bottom());
        let mid = (x0 + x1) / 2.0;
        let my = (y0 + y1) / 2.0;
        let ring = rings.get(e.who).copied().unwrap_or([200.0; 3]);
        let own = colors.get(e.who).copied().unwrap_or(ring);
        pen.rect(x0, y0, x1 - x0, y1 - y0, ring, 0.9 * u);
        for i in 0..14 {
            let an = f64::from(i) * dmath::TAU / 14.0 + t * 0.8;
            let tri = [
                (mid, my),
                (mid + dmath::cos(an - 0.1) * 220.0, my + dmath::sin(an - 0.1) * 220.0),
                (mid + dmath::cos(an + 0.1) * 220.0, my + dmath::sin(an + 0.1) * 220.0),
            ];
            let clipped = clip(&tri, (x0, y0, x1, y1));
            if clipped.len() >= 3 {
                pen.poly(&clipped, if i % 2 == 1 { WHITE } else { own }, 0.22 * u);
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
        let m = font::text_mask(&e.name, 1);
        let cell = (200.0 / m.w as f64).min((y1 - y0) * 0.42 / m.h as f64).min(4.0);
        let at = (mid - m.w as f64 * cell / 2.0, my - m.h as f64 * cell / 2.0);
        pen.words(&e.name, at, cell, WHITE, INK, u);
    }

    /// The side banner (N4) at `t` on the frame `img`, its words filed in `log`.
    pub fn draw_banner(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, rings: &[V3]) {
        let Some((e, show)) = self
            .takes
            .iter()
            .find_map(|e| e.showings.iter().find(|s| t >= s.t_in && t < s.t_out).map(|s| (e, s)))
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
fn clip(pts: &[(f64, f64)], (x0, y0, x1, y1): (f64, f64, f64, f64)) -> Vec<(f64, f64)> {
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

    /// Every special in the fixtures names itself on its side banner, and no word of it is ever over the floor as the
    /// camera sees it, at 30 and 60 frames a second; the words stand in the safe zone, below the top bar.
    #[test]
    fn every_banner_names_its_special_off_the_floor() {
        let (mut shown, mut frames) = (0usize, 0usize);
        for (i, m) in matches().iter().chain([cracking()]).chain(every_kit()).enumerate() {
            let geo = Geo::new(m.stage);
            let keys = cam_plan(m);
            let banners = Banners::new(m, &geo, &keys);
            for e in &banners.takes {
                let mut named = false;
                for fps in [30.0, 60.0] {
                    let mut f = ((e.one - 1.2) * fps).ceil() as i64;
                    while (f as f64) / fps < e.one + 1.0 {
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
                        }
                        named |= !words.is_empty();
                        // the words' share: of the frames its ribbon would stand still, those that name it
                        if fps == 30.0 && t >= e.one - 1.2 + 0.1 && t < e.one + 1.0 - 0.2 {
                            frames += 1;
                            shown += usize::from(!words.is_empty());
                        }
                    }
                }
                assert!(named, "match {i}: the banner of {} at {:.2} names it", e.name, e.one);
            }
        }
        let share = shown as f64 / frames as f64;
        eprintln!(
            "banner words shown on {shown} of {frames} frames ({:.1} %)",
            100.0 * share
        );
        assert!(
            share >= 0.95,
            "the words show on {:.1} % of the banners' frames",
            100.0 * share
        );
    }
}
