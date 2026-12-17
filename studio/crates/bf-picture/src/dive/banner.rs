//! A special standing out on screen (design 5.8 XV1, 6.2; N4; the kit's `wallTake11` and `banners7`): its name takes
//! over the LED wall in its side's colour, the fighter on either side of it, and a side banner names it as boxing's
//! do, from its side of the screen. These are the only words of the play: the banner keeps above the floor as the
//! camera moves, and holds its words back when the floor leaves it no room, so no word is ever over the stage.

use bf_core::dmath;
use bf_stagedive::kit::Level;
use bf_stagedive::lineup::Kind as MatchKind;
use bf_stagedive::record::{Match, TurnPlay};

use super::fighters::{BallLook, ball, seg};
use super::pen::{Pen, View};
use super::sprites::BallSprites;
use super::stage::{Geo, INK, LED_TOP};
use crate::bold::{deep, pale, px};
use crate::camera::V3;
use crate::config::{SAFE, W};
use crate::font;
use crate::img::Rgb8;
use crate::ui::{DrawLog, Kind};

const WHITE: V3 = [255.0, 255.0, 255.0];
/// The banner's height on the screen when the floor leaves room (the kit's 168).
const BANNER_Y: f64 = 168.0;
/// The banner's words keep this far above the floor.
const CLEAR: f64 = 6.0;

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
}

/// The specials' LED wall takeovers and side banners over the whole match.
#[derive(Clone, Debug, PartialEq)]
pub struct Banners {
    geo: Geo,
    takes: Vec<Take>,
}

impl Banners {
    /// The specials of the recorded match `m` on the stage `geo`.
    pub fn new(m: &Match, geo: &Geo) -> Banners {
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
                    Some(Take {
                        one: t.t_one,
                        name: name.clone(),
                        who,
                        right,
                        low: *level == Level::Low,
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
        let Some(e) = self.takes.iter().find(|e| t >= e.one - 1.2 && t < e.one + 1.6) else {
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

    /// The side banner (N4) at `t` on the frame `img` seen through `view`, its words filed in `log`.
    pub fn draw_banner(&self, img: &mut Rgb8, log: &mut DrawLog, t: f64, view: &View, rings: &[V3]) {
        let Some(e) = self.takes.iter().find(|e| t >= e.one - 1.2 && t < e.one + 1.0) else {
            return;
        };
        let (u, hold) = (t - (e.one - 1.2), 2.2);
        let left = !e.right;
        let scale: u32 = if e.low && e.name.chars().count() <= 14 { 3 } else { 2 };
        let mask = font::text_mask(&e.name, scale);
        let (tw, th) = (mask.w as f64, mask.h as f64);
        let hgt = th + 14.0;
        let wd = (tw + 68.0).max(150.0);
        // above the floor as the camera sees it
        let (fx0, fy0) = view.at((self.geo.x0, self.geo.y0));
        let (fx1, fy1) = view.at((self.geo.x1(), self.geo.front()));
        let y = BANNER_Y.min(fy0 - hgt - CLEAR).max(f64::from(SAFE.1));
        let k = ease_out(u / 0.14) * (1.0 - ease_in((u - (hold - 0.2)) / 0.2));
        let off = (1.0 - k) * -wd;
        let mx = |x: f64| if left { x + off } else { W as f64 - (x + off) };
        let col = rings.get(e.who).copied().unwrap_or([200.0; 3]);
        let body = [
            (mx(-2.0), y),
            (mx(wd), y),
            (mx(wd - 16.0), y + hgt),
            (mx(-2.0), y + hgt),
        ];
        px::ink_poly(img, &body, deep(col), 1.0);
        px::poly(
            img,
            &[
                (mx(-2.0), y),
                (mx(wd - 1.0), y),
                (mx(wd - 3.0), y + 3.0),
                (mx(-2.0), y + 3.0),
            ],
            col,
            1.0,
        );
        px::line(
            img,
            (mx(0.0), y + hgt - 2.5),
            (mx(wd - 17.0), y + hgt - 2.5),
            1.0,
            pale(col),
            1.0,
        );
        px::ink_disc(img, (mx(21.0), y + hgt / 2.0), 7.5, col, 1.0);
        if k > 0.85 {
            let tx = (if left { 36 } else { W as i32 - 36 - mask.w as i32 })
                .min(SAFE.2 - mask.w as i32)
                .max(SAFE.0);
            let ty = (y + (hgt - th) / 2.0).round() as i32;
            let (bx0, by0, bx1, by1) = (tx, ty, tx + mask.w as i32, ty + mask.h as i32);
            let over = f64::from(bx1) > fx0 && f64::from(bx0) < fx1 && f64::from(by1) > fy0 && f64::from(by0) < fy1;
            if !over {
                font::stamp(img, &mask, tx, ty, [255, 255, 255], Some(font::OUTLINE), true, 1.0);
                log.note(bx0, by0, bx1, by1, Kind::Caption, &e.name);
            }
        }
        let fl = 1.0 - u / 0.1;
        if fl > 0.0 {
            px::poly(img, &body, WHITE, fl * 0.5);
        }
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
