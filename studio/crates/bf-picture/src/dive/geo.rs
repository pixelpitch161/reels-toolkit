//! The stage's geometry in floor units ([`Geo`]): a square is 100 x 100 on every stage, `(0, 0)` is the stage's
//! back-left corner, x runs right, y toward the crowd and `h` up from the boards. A ball's radius is
//! [`Geo::BALL_R`], so the look kit's world unit is 70 floor units. The camera's whole-stage view (the game's zoom 1)
//! is worked out here for every size of stage ([`Geo::whole`]) and any other view from it ([`Geo::view`]).

use std::sync::OnceLock;

use crate::boxlook::{Eye, FloorSpec, KitOptions, View};
use crate::config::W;

/// Where the stage stands and how big its parts are, for a side of `n` squares.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geo {
    /// Squares a side.
    pub n: u8,
    /// A square's width ([`Geo::SQ`]).
    pub cw: f64,
    /// A square's depth ([`Geo::SQ`]).
    pub ch: f64,
    /// The stage's left edge: 0.
    pub x0: f64,
    /// The stage's back edge: 0.
    pub y0: f64,
}

/// The LED wall's face: upright on the line `y`, from `x0` to `x1` and from height `h0` to `h1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall {
    pub x0: f64,
    pub x1: f64,
    pub y: f64,
    pub h0: f64,
    pub h1: f64,
}

/// The square width of the sketch kit the strikes' shapes were drawn for: [`Geo::k`] is this stage's size against it.
const KIT_CW: f64 = 44.0;
/// How wide the stage's front edge stands on the screen at zoom 1.
const FRONT_PX: f64 = 340.0;
/// The screen row of the stage's back edge at zoom 1, under the top bar and the LED wall's foot. The camera never
/// lifts it higher ([`Geo::kept`]), so the wall's words and the side banner always have their strip.
pub(super) const BACK_ROW: f64 = 196.0;
/// The largest stage worked out ahead ([`Geo::whole`]).
const MOST: usize = 12;

impl Geo {
    /// A square's side.
    pub const SQ: f64 = 100.0;
    /// A ball's radius.
    pub const BALL_R: f64 = 42.0;
    /// How high the stage stands over the field.
    pub const STAGE_H: f64 = 80.0;
    /// The field's height: the stage's under the boards.
    pub const FIELD_H: f64 = -Geo::STAGE_H;

    /// The stage of side `n`.
    pub fn new(n: u8) -> Geo {
        Geo {
            n: n.max(1),
            cw: Geo::SQ,
            ch: Geo::SQ,
            x0: 0.0,
            y0: 0.0,
        }
    }

    /// The sketch kit's sizes times this are floor units.
    pub fn k(&self) -> f64 {
        self.cw / KIT_CW
    }

    /// The stage's width, and its depth.
    pub fn side(&self) -> f64 {
        f64::from(self.n) * Geo::SQ
    }

    /// The middle of square `(c, r)`; fractions give the points between squares.
    pub fn tc(&self, c: f64, r: f64) -> (f64, f64) {
        (self.x0 + self.cw * (c + 0.5), self.y0 + self.ch * (r + 0.5))
    }

    /// Square `(c, r)` as `(x, y, w, h)`, `ins` in from each side.
    pub fn sq_rect(&self, c: f64, r: f64, ins: f64) -> (f64, f64, f64, f64) {
        (
            self.x0 + c * self.cw + ins,
            self.y0 + r * self.ch + ins,
            self.cw - 2.0 * ins,
            self.ch - 2.0 * ins,
        )
    }

    /// A fighter's ball radius: [`Geo::BALL_R`].
    pub fn ball_r(&self) -> f64 {
        Geo::BALL_R
    }

    /// The floor point a fighter's ball stands over on square `(c, r)`: the square's middle.
    pub fn ball_at(&self, c: f64, r: f64) -> (f64, f64) {
        self.tc(c, r)
    }

    /// The stage's right edge.
    pub fn x1(&self) -> f64 {
        self.x0 + self.side()
    }

    /// The stage's front edge.
    pub fn front(&self) -> f64 {
        self.y0 + self.side()
    }

    /// The LED wall's face: the stage's full width, a little behind its back edge.
    pub fn wall(&self) -> Wall {
        Wall {
            x0: self.x0,
            x1: self.x1(),
            y: -14.0,
            h0: 5.0,
            h1: 5.0 + 0.56 * self.side(),
        }
    }

    /// The floor as the look kit takes it.
    pub fn floor_spec(&self) -> FloorSpec {
        FloorSpec {
            size: (self.side(), self.side()),
            ball_r: Geo::BALL_R,
        }
    }

    /// The look kit's options: the 45 degree camera, and sprites big enough for the close-ups.
    pub fn options() -> KitOptions {
        KitOptions {
            pitch: 45.0,
            sprite_max: 64,
            ..KitOptions::default()
        }
    }

    /// The camera over this stage.
    ///
    /// # Panics
    /// Never: the floor's sizes are above 0.
    pub fn eye(&self) -> Eye {
        Eye::new(self.floor_spec(), Geo::options()).expect("a stage has a size")
    }

    /// The whole-stage view `(x, y, zoom)`: the floor point the camera looks at and the look kit's zoom, for what the
    /// game calls zoom 1. The stage's front edge is [`FRONT_PX`] wide and its back edge lies on row [`BACK_ROW`], or a little
    /// under it on the small stages, whose balls are bigger.
    pub fn whole(&self) -> (f64, f64, f64) {
        static WHOLE: OnceLock<Vec<(f64, f64, f64)>> = OnceLock::new();
        let all = WHOLE.get_or_init(|| (1..=MOST as u8).map(|n| Geo::new(n).find_whole()).collect());
        match all.get(usize::from(self.n) - 1) {
            Some(&w) => w,
            None => self.find_whole(),
        }
    }

    fn find_whole(&self) -> (f64, f64, f64) {
        let (eye, w) = (self.eye(), self.side());
        let zoom_at = |cy: f64| {
            halve(0.05, 8.0, |z| {
                let v = eye.view((w / 2.0, cy), z, 0.0, (0.0, 0.0));
                v.to_screen(w, w, 0.0).0 - v.to_screen(0.0, w, 0.0).0 < FRONT_PX
            })
        };
        let cy = halve(-w, 2.0 * w, |cy| {
            let v = eye.view((w / 2.0, cy), zoom_at(cy), 0.0, (0.0, 0.0));
            self.strip_row(&v, 1.0) > BACK_ROW
        });
        (w / 2.0, cy, zoom_at(cy))
    }

    /// The row of the back edge in `view` at the game's zoom `z`, counted higher (up to [`LOWER`]'s share) where a ball on
    /// the back row would reach over [`BALLS_ROW`] into the wall's strip.
    fn strip_row(&self, view: &View, z: f64) -> f64 {
        let x = self.side() / 2.0;
        let back = view.to_screen(x, 0.0, 0.0).1;
        let ((_, y), r) = on_screen(view, (x, 0.5 * Geo::SQ, Geo::BALL_R), Geo::BALL_R);
        let most = LOWER.0 + LOWER.1 * (z - 1.0);
        back.min((y - r - BALLS_ROW + BACK_ROW).max(back - most))
    }

    /// The camera's view looking at floor point `(x, y)` at the game's zoom `z` (1: the whole stage), moved by `shake`
    /// screen pixels.
    pub fn view(&self, (x, y, z): (f64, f64, f64), shake: (f64, f64)) -> View {
        self.eye().view((x, y), z * self.whole().2, 0.0, shake)
    }

    /// The part of the LED wall's face on the screen of `view`, as the box that lies in it: its foot's ends, its top's
    /// row and its foot's row.
    pub fn wall_box(&self, view: &View) -> (f64, f64, f64, f64) {
        let w = self.wall();
        let (a, b) = (view.to_screen(w.x0, w.y, w.h0), view.to_screen(w.x1, w.y, w.h0));
        (a.0, view.to_screen(w.x0, w.y, w.h1).1, b.0, a.1)
    }

    /// The view `(x, y, z)` moved so the frame shows no more to the sides than the whole-stage view does, and its back
    /// edge lies on or a little under row [`BACK_ROW`]: the wall's strip under the top bar always shows.
    pub fn kept(&self, (x, y, z): (f64, f64, f64)) -> (f64, f64, f64) {
        let z = z.max(1.0);
        let whole = self.whole();
        let half = 0.5 * self.side() * W as f64 / FRONT_PX * (1.0 - 1.0 / z);
        let row = |y: f64| self.strip_row(&self.view((whole.0, y, z), (0.0, 0.0)), z);
        let span = self.side();
        let most = halve(-span, 2.0 * span, |y| row(y) > BACK_ROW);
        // the furthest back it looks: the wall's top still behind the top bar
        let least = halve(-span, 2.0 * span, |y| row(y) > BACK_ROW + SLACK * z);
        (x.clamp(whole.0 - half, whole.0 + half), y.clamp(least, most), z)
    }
}

/// A ball in the world: its middle (a floor point and the height) and its radius.
pub(super) type Stands = ((f64, f64, f64), f64);

/// A ball at floor point `at` (its middle's height last), `r` in radius, on the screen of `view`: its middle and radius.
pub(super) fn on_screen(view: &View, at: (f64, f64, f64), r: f64) -> ((f64, f64), f64) {
    (view.to_screen(at.0, at.1, at.2), r * view.px_per_unit(at.0, at.1, at.2))
}

/// The row under which the balls on the back row stand: the strip above it is the wall's and the side banner's.
const BALLS_ROW: f64 = 183.0;
/// ...and how far down the stage may move for that, screen pixels: in the whole-stage view, and more for each 1 of zoom
/// past it.
const LOWER: (f64, f64) = (16.0, 160.0);
/// How far under row [`BACK_ROW`] the back edge may lie at zoom 1, and in proportion closer in.
const SLACK: f64 = 14.0;

/// The point between `lo` and `hi` where `low` stops being true (60 halvings).
fn halve(mut lo: f64, mut hi: f64, low: impl Fn(f64) -> bool) -> f64 {
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if low(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

#[cfg(test)]
mod tests {
    use super::super::banner::TOP_BAR;
    use super::*;

    #[test]
    fn the_whole_stage_view_holds_every_size() {
        for n in 5..=8u8 {
            let g = Geo::new(n);
            let w = g.side();
            let whole = g.whole();
            let v = g.view((whole.0, whole.1, 1.0), (0.0, 0.0));
            let (l, r) = (v.to_screen(0.0, w, 0.0), v.to_screen(w, w, 0.0));
            assert!((336.0..=344.0).contains(&(r.0 - l.0)), "{n}: front edge {l:?} {r:?}");
            assert!(((l.0 + r.0) / 2.0 - 180.0).abs() < 1e-6, "{n}: centred");
            assert!((395.0..=441.0).contains(&l.1), "{n}: front edge on row {}", l.1);
            let wall = g.wall();
            let foot = v.to_screen(0.0, wall.y, wall.h0).1;
            assert!(foot >= TOP_BAR + 36.0, "{n}: the wall's foot on row {foot}");
            assert!(
                v.to_screen(0.0, wall.y, wall.h1).1 < TOP_BAR,
                "{n}: its top behind the bar"
            );
            // no ball on any square is cut, nor under the top bar
            for c in 0..n {
                for r in 0..n {
                    let (x, y) = g.tc(f64::from(c), f64::from(r));
                    let (sx, sy) = v.to_screen(x, y, Geo::BALL_R);
                    let rp = Geo::BALL_R * v.px_per_unit(x, y, Geo::BALL_R);
                    assert!(sx - rp > 0.0 && sx + rp < 360.0 && sy - rp > TOP_BAR, "{n}: ({c}, {r})");
                }
            }
        }
    }

    #[test]
    fn a_kept_view_always_shows_the_walls_strip() {
        for n in 5..=8u8 {
            let g = Geo::new(n);
            for z in [1.0, 1.13, 1.4, 2.0] {
                for at in [(0.0, 0.0), (g.side(), g.side() + 200.0), g.tc(2.0, 2.0)] {
                    let kept = g.kept((at.0, at.1, z));
                    let v = g.view(kept, (0.0, 0.0));
                    let back = v.to_screen(g.side() / 2.0, 0.0, 0.0).1;
                    assert!(
                        back >= BACK_ROW - 1e-6 && back <= BACK_ROW + SLACK * z + LOWER.0 + LOWER.1 * (z - 1.0) + 1e-6,
                        "{n}: {back}"
                    );
                    assert_eq!(g.kept(kept).2, kept.2);
                }
            }
        }
    }
}
