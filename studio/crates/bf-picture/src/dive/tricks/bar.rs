//! A health bar as a thing: any length, any tilt, any fill ([`Bar`]).

use super::super::air::{P3, What};
use super::super::fx::Fx;
use super::super::hud::{INK, WHITE};
use super::super::moves::Scene;
use super::super::numbers::{EMPTY, bar_size};
use super::super::pen::mix;
use crate::bold::px::Surface;
use crate::boxlook::View;
use crate::camera::V3;

/// A health bar that hangs, flies, stretches or lies between any two points. It looks as the one over a ball does. (That one
/// is hidden with [`Body::bar`](super::super::moves::Body::bar).)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    /// Its left end, from which it is filled, and its right one.
    pub from: P3,
    pub to: P3,
    /// How much of it is full, and up to where it is still white, both 0 to 1.
    pub full: f64,
    pub white: f64,
    /// Its colour.
    pub col: V3,
    /// How thick it is against a usual one.
    pub thick: f64,
    /// How much of it shows, 0 to 1.
    pub a: f64,
}

impl Bar {
    /// Fighter `who`'s bar as it is now, from `from` to `to`. (Over a ball it is about 60 long.)
    pub fn of(s: &Scene, who: usize, from: P3, to: P3) -> Bar {
        let (full, white) = s.health(who);
        Bar {
            from,
            to,
            full,
            white,
            col: s.bar_color(who),
            thick: 1.0,
            a: 1.0,
        }
    }

    /// Filled like this instead.
    pub fn filled(self, full: f64) -> Bar {
        Bar {
            full,
            white: full,
            ..self
        }
    }

    /// This many times as thick.
    pub fn thick(self, thick: f64) -> Bar {
        Bar { thick, ..self }
    }

    /// The floor point under its middle.
    pub(in super::super) fn middle(&self) -> (f64, f64) {
        (0.5 * (self.from.0 + self.to.0), 0.5 * (self.from.1 + self.to.1))
    }

    /// Draws it through `view`.
    pub(in super::super) fn draw(&self, s: &mut dyn Surface, view: &View) {
        let on = |p: P3| view.to_screen(p.0, p.1, p.2);
        let mid = (
            0.5 * (self.from.0 + self.to.0),
            0.5 * (self.from.1 + self.to.1),
            0.5 * (self.from.2 + self.to.2),
        );
        let k = view.px_per_unit(mid.0, mid.1, mid.2);
        let high = (bar_size(super::super::geo::Geo::BALL_R * k).1 * self.thick).max(1.0);
        paint(
            s,
            on(self.from),
            on(self.to),
            high,
            (self.full, self.white),
            self.col,
            self.a,
        );
    }
}

/// A bar `high` pixels high whose middle line goes from `p` to `q` on the screen, in the look of the bars over the balls.
pub(in super::super) fn paint(
    s: &mut dyn Surface,
    p: (f64, f64),
    q: (f64, f64),
    high: f64,
    (full, white): (f64, f64),
    col: V3,
    a: f64,
) {
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let long = bf_core::dmath::hypot(dx, dy);
    if !(long > 0.5 && long.is_finite() && p.0.is_finite() && p.1.is_finite()) || a <= 0.0 {
        return;
    }
    let (ux, uy) = (dx / long, dy / long);
    // (its upper side is up on the screen, whichever way it goes)
    let up = if ux < 0.0 { -1.0 } else { 1.0 };
    let far = 0.5 * high + 4.0;
    let (w, h) = s.size();
    let span = |a: f64, b: f64, n: usize| {
        let to = |v: f64| v.clamp(0.0, n as f64) as i32;
        to(a.min(b) - far)..to(a.max(b) + far + 1.0)
    };
    // (whoever still stands has a pixel left)
    let len = |u: f64| if u <= 0.0 { 0.0 } else { (u.min(1.0) * long).max(1.0) };
    let (full, white) = (len(full), len(white));
    let gloss = (0.36 * high).round().max(1.0);
    for y in span(p.1, q.1, h) {
        for x in span(p.0, q.0, w) {
            let (vx, vy) = (f64::from(x) + 0.5 - p.0, f64::from(y) + 0.5 - p.1);
            let along = vx * ux + vy * uy;
            let across = (vy * ux - vx * uy) * up + 0.5 * high;
            let past = |v: f64, n: f64| (-v).max(v - n).max(0.0);
            let (ox, oy) = (past(along, long), past(across, high));
            if ox == 0.0 && oy == 0.0 {
                let own = if along < full {
                    if across < gloss {
                        mix(col, WHITE, 0.5)
                    } else if across >= high - 1.0 {
                        mix(col, INK, 0.3)
                    } else {
                        col
                    }
                } else if along < white {
                    WHITE
                } else {
                    EMPTY
                };
                s.mix(x, y, own, a);
            } else if (ox <= 2.0 && oy <= 1.0) || (ox <= 1.0 && oy <= 2.0) {
                s.mix(x, y, INK, a);
            }
        }
    }
}

impl Fx<'_> {
    /// A health bar over the picture, with the ones over the balls: see [`Bar`].
    pub fn bar(&mut self, bar: Bar) {
        self.out.tricks.bars.push(bar);
    }

    /// A health bar among the balls and the other things in the air, sorted at `at`: what stands nearer covers it.
    pub fn bar_among(&mut self, at: P3, bar: Bar) {
        self.air(at, What::Bar(bar));
    }
}
