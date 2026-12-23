//! The stage's geometry in floor units ([`Geo`]): a square is 100 x 100 on every stage, x runs right, y toward the
//! crowd and `h` up from the boards. A ball's radius is [`Geo::BALL_R`], so the look kit's world unit is 70 floor units.
//!
//! A stage is any map of floor, bridges and gaps ([`Geo::of`]). It stands in the middle of its set: the LED wall, the
//! truss and the speakers, which are a little wider than a narrow stage. `(0, 0)` is the set's back-left corner, and the
//! map's own squares begin at `(x0, y0)`: every place given in the map's columns and rows goes through [`Geo::tc`] or
//! [`Geo::sq_rect`]. What the floor ends at is in [`Geo::edges`], its fronts in [`Geo::lips`].
//!
//! The camera's whole-stage view (the game's zoom 1) is worked out here for every stage ([`Geo::whole`]) and any other
//! view from it ([`Geo::view`]).

use bf_dive::stage::{Dir, Sq, StageMap};

use crate::boxlook::{Eye, FloorSpec, KitOptions, View};
use crate::config::W;

/// The most squares a stage is drawn wide or deep: more than any stage may be ([`StageMap::check`]).
const MOST: usize = 16;

/// Where a stage stands and how big its parts are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geo {
    /// How many squares wide the set is; the stage stands in its middle.
    pub n: u8,
    /// How many squares wide the stage is...
    pub cols: u8,
    /// ...and how many deep.
    pub rows: u8,
    /// A square's width ([`Geo::SQ`]).
    pub cw: f64,
    /// A square's depth ([`Geo::SQ`]).
    pub ch: f64,
    /// The left edge of the stage's first column.
    pub x0: f64,
    /// The stage's back edge: 0.
    pub y0: f64,
    /// Which squares can be stood on, a bit a column, row by row from the back.
    floor: [u16; MOST],
    /// Which of those are bridges.
    bridges: [u16; MOST],
    /// The whole-stage view ([`Geo::whole`]).
    whole: (f64, f64, f64),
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

/// A side of a square, as the camera sees it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
    /// Toward the crowd.
    Front,
    /// Toward the LED wall, over a gap.
    Back,
}

/// A straight piece of the stage's open edge, where the floor ends at a gap or at the field, floor units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Edge {
    /// Which side of its squares it is.
    pub side: Side,
    /// The line it lies on: an x for [`Side::Left`] and [`Side::Right`], a y for the others...
    pub line: f64,
    /// ...and from where to where along that line.
    pub span: (f64, f64),
    /// Whether it is a bridge's.
    pub bridge: bool,
}

impl Edge {
    /// The strip along it, `far` in from it and `wide` across, as `(x, y, w, h)`.
    pub fn band(&self, far: f64, wide: f64) -> (f64, f64, f64, f64) {
        let (l, (a, b)) = (self.line, self.span);
        match self.side {
            Side::Left => (l + far, a, wide, b - a),
            Side::Right => (l - far - wide, a, wide, b - a),
            Side::Front => (a, l - far - wide, b - a, wide),
            Side::Back => (a, l + far, b - a, wide),
        }
    }

    /// The floor point at `along` on its line, `out` past the edge.
    pub fn point(&self, along: f64, out: f64) -> (f64, f64) {
        match self.side {
            Side::Left => (self.line - out, along),
            Side::Right => (self.line + out, along),
            Side::Front => (along, self.line + out),
            Side::Back => (along, self.line - out),
        }
    }
}

/// The square width of the sketch kit the strikes' shapes were drawn for: [`Geo::k`] is this stage's size against it.
const KIT_CW: f64 = 44.0;
/// How wide the set's front edge stands on the screen at zoom 1, at most.
const FRONT_PX: f64 = 340.0;
/// The screen row of the stage's back edge at zoom 1, under the top bar and the LED wall's foot, so the
/// wall's words and the side banner have their strip.
const BACK_ROW: f64 = 196.0;
/// The rows a stage's front edge stands on at zoom 1. A deep stage is drawn smaller, so that its front stays over the
/// phone app's words...
const LOWEST_FRONT: f64 = 486.0;
/// ...and a shallow one in a wider set is drawn bigger, until its front is this far down.
const HIGHEST_FRONT: f64 = 390.0;
/// How far down a stage that is shallow and as wide as its set may stand under [`BACK_ROW`], screen pixels: the wall
/// gets the room, not the dark field in front.
const SUNK: f64 = 44.0;
/// How much more of the field to one side of the stage a view may show than the whole-stage view, floor units: a fighter
/// going off that side stays in the picture.
pub(super) const BESIDE: f64 = 125.0;
/// How much more of the field in front of the stage a view may show under the whole-stage view's foot, floor units: the
/// hands that catch a dive show over the words of the phone's app. The crowd's rows reach this far and more.
pub(super) const BELOW: f64 = 110.0;

/// How many squares wide the set round a stage `w` wide and `h` deep is: at least the stage itself, wider round a narrow
/// or a deep one, and always as much to its left as to its right.
fn venue(w: u8, h: u8) -> u8 {
    let least = match h {
        0..=7 => 6,
        8..=9 => 8,
        _ => 8.max(w + 2),
    };
    let set = least.max(w);
    set - (set - w) % 2
}

impl Geo {
    /// A square's side.
    pub const SQ: f64 = 100.0;
    /// A ball's radius.
    pub const BALL_R: f64 = 42.0;
    /// How high the stage stands over the field.
    pub const STAGE_H: f64 = 80.0;
    /// The field's height: the stage's under the boards.
    pub const FIELD_H: f64 = -Geo::STAGE_H;

    /// The plain square of `n` by `n` squares.
    pub fn new(n: u8) -> Geo {
        Geo::of(&StageMap::square(n.max(1)))
    }

    /// The stage of `map` in the middle of its set. (Of a map larger than any stage may be, the back left part.)
    pub fn of(map: &StageMap) -> Geo {
        let most = |n: u8| n.min(MOST as u8);
        let (cols, rows) = (most(map.w()), most(map.h()));
        let bits = |is: &dyn Fn(Sq) -> bool| {
            std::array::from_fn(|r| {
                let on = (0..cols).filter(|&c| is(Sq::new(c as i8, r as i8)));
                on.fold(0u16, |all, c| all | 1 << c)
            })
        };
        let n = venue(cols, rows);
        let mut geo = Geo {
            n,
            cols,
            rows,
            cw: Geo::SQ,
            ch: Geo::SQ,
            x0: f64::from((n - cols) / 2) * Geo::SQ,
            y0: 0.0,
            floor: bits(&|q| map.on(q)),
            bridges: bits(&|q| map.bridge(q)),
            whole: (0.0, 0.0, 1.0),
        };
        geo.whole = geo.find_whole();
        geo
    }

    /// Whether square `(c, r)` can be stood on: floor or bridge.
    pub fn on(&self, c: i32, r: i32) -> bool {
        let inside = (0..i32::from(self.cols)).contains(&c) && (0..i32::from(self.rows)).contains(&r);
        inside && self.floor[r as usize] >> c & 1 == 1
    }

    /// Whether square `(c, r)` is a bridge.
    pub fn is_bridge(&self, c: i32, r: i32) -> bool {
        self.on(c, r) && self.bridges[r as usize] >> c & 1 == 1
    }

    /// Whether floor point `p` is on the stage.
    pub fn holds(&self, p: (f64, f64)) -> bool {
        let (c, r) = self.square_at(p);
        self.on(c, r)
    }

    /// The floor as rectangles `(x0, y0, x1, y1)`, floor units.
    pub fn slabs(&self) -> Vec<(f64, f64, f64, f64)> {
        self.rects(|c, r| self.on(c, r))
    }

    /// The pits ([`Geo::enclosed`]) as rectangles likewise.
    pub fn pit_slabs(&self) -> Vec<(f64, f64, f64, f64)> {
        let pits = self.pits();
        self.rects(|c, r| pits.contains(&(c, r)))
    }

    /// The squares that are `on` as rectangles, floor units.
    fn rects(&self, on: impl Fn(i32, i32) -> bool) -> Vec<(f64, f64, f64, f64)> {
        let mut out: Vec<(i32, i32, i32, i32)> = Vec::new();
        for r in 0..i32::from(self.rows) {
            for (a, b) in runs(i32::from(self.cols), |c| on(c, r)) {
                match out.iter_mut().find(|s| (s.0, s.2, s.3) == (a, b, r)) {
                    Some(s) => s.3 = r + 1,
                    None => out.push((a, r, b, r + 1)),
                }
            }
        }
        out.iter()
            .map(|&(a, b, c, d)| (self.col(a), self.row(b), self.col(c), self.row(d)))
            .collect()
    }

    /// The left edge of column `c`, and the back edge of row `r`.
    fn col(&self, c: i32) -> f64 {
        self.x0 + f64::from(c) * Geo::SQ
    }

    fn row(&self, r: i32) -> f64 {
        self.y0 + f64::from(r) * Geo::SQ
    }

    /// The stage's fronts: from which x to which, on which y. Each has its panels and footlights.
    pub fn lips(&self) -> Vec<(f64, f64, f64)> {
        let mut out = Vec::new();
        for r in 0..i32::from(self.rows) {
            for (a, b) in runs(i32::from(self.cols), |c| self.on(c, r) && !self.on(c, r + 1)) {
                out.push((self.col(a), self.col(b), self.row(r + 1)));
            }
        }
        out
    }

    /// Every piece of the stage's open edge. Its back edge by the LED wall is not one.
    pub fn edges(&self) -> Vec<Edge> {
        let (w, h) = (i32::from(self.cols), i32::from(self.rows));
        let mut out = Vec::new();
        for bridge in [false, true] {
            let ends = |c: i32, r: i32, dc: i32, dr: i32| {
                self.on(c, r) && self.is_bridge(c, r) == bridge && !self.on(c + dc, r + dr) && r + dr >= 0
            };
            for (side, dc) in [(Side::Left, -1), (Side::Right, 1)] {
                for c in 0..w {
                    for (a, b) in runs(h, |r| ends(c, r, dc, 0)) {
                        let line = self.col(if dc < 0 { c } else { c + 1 });
                        let span = (self.row(a), self.row(b));
                        out.push(Edge {
                            side,
                            line,
                            span,
                            bridge,
                        });
                    }
                }
            }
            for (side, dr) in [(Side::Front, 1), (Side::Back, -1)] {
                for r in 0..h {
                    for (a, b) in runs(w, |c| ends(c, r, 0, dr)) {
                        let line = self.row(if dr < 0 { r } else { r + 1 });
                        let span = (self.col(a), self.col(b));
                        out.push(Edge {
                            side,
                            line,
                            span,
                            bridge,
                        });
                    }
                }
            }
        }
        out
    }

    /// The floor's inner corners, where two edges meet round a gap: the corner, and which way (-1 or 1 along x and along
    /// y) the square goes on from it that touches the gap with this corner alone.
    pub fn nooks(&self) -> Vec<((f64, f64), (f64, f64))> {
        let mut out = Vec::new();
        for (c, r) in self.squares() {
            for (dc, dr) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                if self.on(c + dc, r) && self.on(c, r + dr) && !self.on(c + dc, r + dr) {
                    let at = (self.col(c + (dc + 1) / 2), self.row(r + (dr + 1) / 2));
                    out.push((at, (-f64::from(dc), -f64::from(dr))));
                }
            }
        }
        out
    }

    /// Whether the gap at `(c, r)` is a pit: the stage, its bridges and the LED wall shut it in all round, so the crowd
    /// can't get there.
    pub fn enclosed(&self, c: i32, r: i32) -> bool {
        let (mut seen, mut next) = (Vec::new(), vec![(c, r)]);
        while let Some((c, r)) = next.pop() {
            if self.on(c, r) || seen.contains(&(c, r)) {
                continue;
            }
            // (behind the back row stands the wall)
            if r < 0 {
                continue;
            }
            if !(0..i32::from(self.cols)).contains(&c) || r >= i32::from(self.rows) {
                return false;
            }
            seen.push((c, r));
            next.extend([(c - 1, r), (c + 1, r), (c, r - 1), (c, r + 1)]);
        }
        true
    }

    /// The squares of the pits ([`Geo::enclosed`]), row by row from the back.
    pub fn pits(&self) -> Vec<(i32, i32)> {
        let all = (0..i32::from(self.rows)).flat_map(|r| (0..i32::from(self.cols)).map(move |c| (c, r)));
        all.filter(|&(c, r)| !self.on(c, r) && self.enclosed(c, r)).collect()
    }

    /// The square floor point `p` is on, of the stage or not.
    pub fn square_at(&self, p: (f64, f64)) -> (i32, i32) {
        let at = |v: f64, from: f64| ((v - from) / Geo::SQ).floor() as i32;
        (at(p.0, self.x0), at(p.1, self.y0))
    }

    /// Every square of the stage, row by row from the back.
    pub fn squares(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        let all = (0..i32::from(self.rows)).flat_map(|r| (0..i32::from(self.cols)).map(move |c| (c, r)));
        all.filter(|&(c, r)| self.on(c, r))
    }

    /// How far floor point `p` is from the nearest square of the stage (0 on it).
    pub fn off(&self, p: (f64, f64)) -> f64 {
        let far = |(c, r): (i32, i32)| {
            let past = |v: f64, from: f64| (from - v).max(v - from - Geo::SQ).max(0.0);
            let (dx, dy) = (past(p.0, self.col(c)), past(p.1, self.row(r)));
            dx * dx + dy * dy
        };
        self.squares().map(far).fold(f64::INFINITY, f64::min).sqrt()
    }

    /// Whether the stage's front is one straight edge as wide as the set, so that speakers and a fence stand before it.
    pub fn straight_front(&self) -> bool {
        self.cols == self.n && (0..i32::from(self.cols)).all(|c| self.on(c, i32::from(self.rows) - 1))
    }

    /// The sketch kit's sizes times this are floor units.
    pub fn k(&self) -> f64 {
        self.cw / KIT_CW
    }

    /// The set's width: the LED wall's. Never less than the stage's.
    pub fn side(&self) -> f64 {
        f64::from(self.n) * Geo::SQ
    }

    /// The stage's depth.
    pub fn depth(&self) -> f64 {
        f64::from(self.rows) * Geo::SQ
    }

    /// The middle of square `(c, r)` of the map; fractions give the points between squares.
    pub fn tc(&self, c: f64, r: f64) -> (f64, f64) {
        (self.x0 + self.cw * (c + 0.5), self.y0 + self.ch * (r + 0.5))
    }

    /// Square `(c, r)` of the map as `(x, y, w, h)`, `ins` in from each side.
    pub fn sq_rect(&self, c: f64, r: f64, ins: f64) -> (f64, f64, f64, f64) {
        (
            self.x0 + c * self.cw + ins,
            self.y0 + r * self.ch + ins,
            self.cw - 2.0 * ins,
            self.ch - 2.0 * ins,
        )
    }

    /// The square `k` on from `s` along `d`, held to the map's columns and rows.
    pub fn ahead(&self, s: Sq, d: Dir, k: i8) -> Sq {
        Sq::new(
            (s.c + k * d.dc()).clamp(0, self.cols as i8 - 1),
            (s.r + k * d.dr()).clamp(0, self.rows as i8 - 1),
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
        self.x0 + f64::from(self.cols) * Geo::SQ
    }

    /// The stage's front edge.
    pub fn front(&self) -> f64 {
        self.y0 + self.depth()
    }

    /// The LED wall's face: the set's full width, a little behind the stage's back edge.
    pub fn wall(&self) -> Wall {
        Wall {
            x0: 0.0,
            x1: self.side(),
            y: -14.0,
            h0: 5.0,
            h1: 5.0 + 0.56 * self.side(),
        }
    }

    /// The floor as the look kit takes it.
    pub fn floor_spec(&self) -> FloorSpec {
        FloorSpec {
            size: (self.side(), self.depth()),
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
    /// game calls zoom 1. The set's front edge is [`FRONT_PX`] wide and the stage's back edge lies on row [`BACK_ROW`], or a
    /// little under it on the small stages, whose balls are bigger. Deep and shallow stages: see [`LOWEST_FRONT`] and
    /// [`HIGHEST_FRONT`].
    pub fn whole(&self) -> (f64, f64, f64) {
        self.whole
    }

    fn find_whole(&self) -> (f64, f64, f64) {
        let (eye, w, d) = (self.eye(), self.side(), self.depth());
        // the view whose front edge is `px` wide, its back edge on row `back`; and that front edge's row
        let fit = |px: f64, back: f64| {
            let zoom_at = |cy: f64| {
                halve(0.05, 8.0, |z| {
                    let v = eye.view((w / 2.0, cy), z, 0.0, (0.0, 0.0));
                    v.to_screen(w, d, 0.0).0 - v.to_screen(0.0, d, 0.0).0 < px
                })
            };
            let far = w.max(d);
            let cy = halve(-far, 2.0 * far, |cy| {
                let v = eye.view((w / 2.0, cy), zoom_at(cy), 0.0, (0.0, 0.0));
                self.strip_row(&v) > back
            });
            let at = (w / 2.0, cy, zoom_at(cy));
            let row = eye
                .view((at.0, at.1), at.2, 0.0, (0.0, 0.0))
                .to_screen(w / 2.0, d, 0.0)
                .1;
            (at, row)
        };
        let (at, front) = fit(FRONT_PX, BACK_ROW);
        if front > LOWEST_FRONT {
            let px = halve(80.0, FRONT_PX, |px| fit(px, BACK_ROW).1 < LOWEST_FRONT);
            return fit(px, BACK_ROW).0;
        }
        if front >= HIGHEST_FRONT {
            return at;
        }
        // (until its front is far enough down or the stage itself is as wide as the set may be)
        let most = FRONT_PX * f64::from(self.n) / f64::from(self.cols);
        let px = halve(FRONT_PX, most, |px| fit(px, BACK_ROW).1 < HIGHEST_FRONT);
        let (at, front) = fit(px, BACK_ROW);
        let sunk = (0.5 * (HIGHEST_FRONT - front)).min(SUNK);
        if sunk < 1.0 { at } else { fit(px, BACK_ROW + sunk).0 }
    }

    /// The row of the back edge in the whole-stage view `view`, counted higher (up to [`LOWER`]) where a ball on
    /// the back row would reach over [`BALLS_ROW`] into the wall's strip.
    fn strip_row(&self, view: &View) -> f64 {
        let x = self.side() / 2.0;
        let back = view.to_screen(x, 0.0, 0.0).1;
        let ((_, y), r) = on_screen(view, (x, 0.5 * Geo::SQ, Geo::BALL_R), Geo::BALL_R);
        back.min((y - r - BALLS_ROW + BACK_ROW).max(back - LOWER))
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

    /// How far from the stage's middle the camera looks to either side at the game's zoom `z`: no further
    /// than the frame shows [`BESIDE`] more to the side than the whole-stage view does.
    pub(super) fn sway(&self, z: f64) -> f64 {
        let whole = self.view((self.whole.0, self.whole.1, 1.0), (0.0, 0.0));
        let half = 0.5 * W as f64 / whole.px_per_unit(self.whole.0, self.front(), 0.0);
        half * (1.0 - 1.0 / z) + BESIDE
    }

    /// For tests: the view `(x, y, z)` moved to where the camera could have it: no further to the side than
    /// [`Geo::sway`], the LED wall's top behind the top bar and its strip under it.
    #[cfg(test)]
    pub(super) fn kept(&self, (x, y, z): (f64, f64, f64)) -> (f64, f64, f64) {
        use super::banner::TOP_BAR;
        let (whole, wall, span) = (self.whole(), self.wall(), 2.0 * self.side().max(self.depth()));
        let row = |y: f64, h: f64| self.view((whole.0, y, z), (0.0, 0.0)).to_screen(whole.0, wall.y, h).1;
        let least = halve(-span, span, |y| row(y, wall.h1) > TOP_BAR);
        let most = halve(-span, span, |y| row(y, wall.h0) > TOP_BAR + 30.0);
        let side = self.sway(z);
        (x.clamp(whole.0 - side, whole.0 + side), y.clamp(least, most), z)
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
/// ...and how far down the stage may move for that, screen pixels.
const LOWER: f64 = 16.0;

/// The point between `lo` and `hi` where `low` stops being true.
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

/// The runs `[a, b)` of the numbers under `n` where `is` holds.
fn runs(n: i32, is: impl Fn(i32) -> bool) -> Vec<(i32, i32)> {
    let mut out: Vec<(i32, i32)> = Vec::new();
    for i in (0..n).filter(|&i| is(i)) {
        match out.last_mut() {
            Some(run) if run.1 == i => run.1 = i + 1,
            _ => out.push((i, i + 1)),
        }
    }
    out
}

#[cfg(test)]
pub(super) mod tests {
    use bf_dive::stage::{LARGEST, READY};

    use super::super::banner::TOP_BAR;
    use super::*;
    use crate::config::SAFE;

    fn of(rows: &[&str]) -> Geo {
        Geo::of(&StageMap::parse(rows).expect("a map"))
    }

    /// Stages of one's own as odd as they come: ends one square wide, bridges at the edges, a floor round a big gap.
    const ODD: [&[&str]; 4] = [
        &["....##....", "..######..", "##########", "..######..", "....##...."],
        &[
            "...#....", "...#....", "########", "########", "###==###", "###..###", "###..###", "###==###", "########",
            "########", "....#...", "....#...",
        ],
        &["=####=", "=####=", "######", "######", "==##=="],
        &["######", "#....#", "#....#", "######", "######", "==##=="],
    ];

    /// The stages of one's own at the limits: the largest ones, and the odd ones.
    pub(in crate::dive) fn own() -> Vec<StageMap> {
        let most = LARGEST.map(|(w, h)| vec!["#".repeat(usize::from(w)); usize::from(h)]);
        let odd = ODD.map(|rows| rows.iter().map(ToString::to_string).collect::<Vec<_>>());
        let all = most.into_iter().chain(odd);
        all.map(|rows| StageMap::parse(&rows).expect("a map")).collect()
    }

    /// Every ready stage, the plain squares and the ones of one's own at the limits.
    pub(in crate::dive) fn all() -> Vec<(String, Geo)> {
        let ready = READY.iter().map(|r| (r.key.to_string(), Geo::of(&r.map())));
        let plain = (5..=7).map(|n| (format!("plain {n}"), Geo::new(n)));
        let own = own().into_iter().map(|m| (m.rows().join("/"), Geo::of(&m)));
        ready.chain(plain).chain(own).collect()
    }

    #[test]
    fn the_whole_stage_view_holds_every_stage() {
        for (name, g) in all() {
            let whole = g.whole();
            let v = g.view((whole.0, whole.1, 1.0), (0.0, 0.0));
            let (l, r) = (v.to_screen(g.x0, g.front(), 0.0), v.to_screen(g.x1(), g.front(), 0.0));
            assert!(
                (130.0..=340.01).contains(&(r.0 - l.0)),
                "{name}: front edge {l:?} {r:?}"
            );
            assert!(((l.0 + r.0) / 2.0 - 180.0).abs() < 1e-6, "{name}: centred");
            assert!((300.0..=486.01).contains(&l.1), "{name}: front edge on row {}", l.1);
            let wall = g.wall();
            let foot = v.to_screen(0.0, wall.y, wall.h0).1;
            assert!(foot >= TOP_BAR + 36.0, "{name}: the wall's foot on row {foot}");
            // no ball on any square is cut, under the top bar or over the phone app's words
            for (c, r) in g.squares() {
                let (x, y) = g.tc(f64::from(c), f64::from(r));
                let ((sx, sy), rp) = on_screen(&v, (x, y, Geo::BALL_R), Geo::BALL_R);
                let inside = sx - rp > 0.0 && sx + rp < 360.0 && sy - rp > TOP_BAR && sy + rp < f64::from(SAFE.3);
                assert!(inside, "{name}: ({c}, {r}) at ({sx:.0}, {sy:.0})");
            }
        }
    }

    #[test]
    fn the_plain_squares_stand_as_they_did() {
        for n in 5..=8 {
            let g = Geo::new(n);
            assert_eq!((g.n, g.cols, g.x0), (n, n, 0.0));
            let whole = g.whole();
            let v = g.view((whole.0, whole.1, 1.0), (0.0, 0.0));
            let (l, r) = (v.to_screen(0.0, g.side(), 0.0), v.to_screen(g.side(), g.side(), 0.0));
            assert!((336.0..=344.0).contains(&(r.0 - l.0)), "{n}: front edge {l:?} {r:?}");
            assert!((395.0..=441.0).contains(&l.1), "{n}: front edge on row {}", l.1);
        }
    }

    #[test]
    fn a_narrow_stage_stands_in_the_middle_of_a_wider_set() {
        let set = |key: &str| {
            let ready = bf_dive::stage::ready(key).expect("a ready stage");
            let g = Geo::of(&ready.map());
            assert_eq!(g.x0 + g.x1(), g.side(), "{key} in the middle");
            g.n
        };
        let sets = READY.map(|r| set(r.key));
        // twin, wide, club, catwalk, pit, corners, bridge, lookouts, sbend, stones, field, alley
        assert_eq!(sets, [8, 10, 6, 8, 6, 7, 7, 8, 8, 8, 9, 7]);
        let g = of(&["####"; 4]);
        assert_eq!(g.tc(0.0, 0.0), (150.0, 50.0), "the map's own columns");
        assert_eq!(
            (g.on(0, 0), g.on(3, 3), g.on(4, 0), g.on(-1, 0)),
            (true, true, false, false)
        );
        assert!(g.holds((101.0, 1.0)) && !g.holds((99.0, 1.0)) && !g.holds((101.0, 401.0)));
    }

    #[test]
    fn edges_lips_and_corners_follow_the_shape() {
        // a ring of floor round a gap, a bridge in front of it
        let g = of(&["###", "#.#", "#=#"]);
        let at = |c: f64| g.x0 + 100.0 * c;
        assert_eq!(g.lips(), [(at(1.0), at(2.0), 100.0), (at(0.0), at(3.0), 300.0)]);
        let edges = g.edges();
        let find = |side, line| {
            edges
                .iter()
                .filter(|e| e.side == side && e.line == line)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            find(Side::Left, at(0.0))[0].span,
            (0.0, 300.0),
            "the left side in one piece"
        );
        assert_eq!(
            find(Side::Right, at(1.0))[0].span,
            (100.0, 200.0),
            "the gap's left side"
        );
        let back = find(Side::Back, 200.0);
        assert_eq!(
            (back.len(), back[0].span, back[0].bridge),
            (1, (at(1.0), at(2.0)), true)
        );
        assert_eq!(find(Side::Front, 300.0).len(), 3, "the front: floor, bridge, floor");
        assert!(find(Side::Back, 0.0).is_empty(), "the back by the wall is closed");
        assert_eq!(g.nooks().len(), 4, "the gap's corners");
        assert!(g.nooks().contains(&((at(1.0), 100.0), (-1.0, -1.0))));
        assert_eq!(back[0].band(5.0, 9.0), (at(1.0), 205.0, 100.0, 9.0));
        assert_eq!(back[0].point(at(1.5), 4.0), (at(1.5), 196.0));
        // 5 slabs at most, and together they are the floor
        let area: f64 = g.slabs().iter().map(|s| (s.2 - s.0) * (s.3 - s.1)).sum();
        assert_eq!(area, 8.0 * Geo::SQ * Geo::SQ);
        assert_eq!((g.off((at(1.5), 150.0)), g.off((at(0.5), 150.0))), (50.0, 0.0));
        // the gap has stage all round it; one that is open to a side has not, nor has the crowd outside
        assert!(g.enclosed(1, 1) && !g.enclosed(-1, 1) && !g.enclosed(3, 0));
        assert!(!of(&["###", "#..", "###"]).enclosed(1, 1));
        // the LED wall shuts a gap in the back row, and bridges do as the floor does
        assert!(of(&["#.#", "###"]).enclosed(1, 0) && !of(&["###", "#.#"]).enclosed(1, 1));
        assert_eq!(of(&["####", "=..=", "####"]).pits(), [(1, 1), (2, 1)]);
    }
}
