//! The stage as a whole, or a piece cut out of it, moved with everything that stands on it ([`Moved`]).
//!
//! Nothing on it is drawn elsewhere for that: whoever draws on the stage goes on doing so in the usual floor units. What
//! moves is the camera those things are seen through ([`View::moved`]), the other way.

use bf_core::dmath;
use bf_dive::stage::Sq;

use super::super::air::P3;
use super::super::festival;
use super::super::fx::Fx;
use super::super::geo::Geo;
use super::Tricks;
use crate::boxlook::{Solid, Surface, View};
use crate::camera::V3;

/// How the stage, or a piece of it, has moved from where it rests.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moved {
    /// Tipped to the right, its right side down, degrees. 8 is much.
    pub tip: f64,
    /// Tipped to the front, its front side down, degrees.
    pub nod: f64,
    /// Turned about the upright, clockwise as we see it, degrees.
    pub turn: f64,
    /// Moved this far over the floor and up, floor units. The stage is 80 high: it goes down 75 at most.
    pub by: P3,
    /// What it tips and turns about: a floor point; none is its middle.
    pub about: Option<(f64, f64)>,
}

impl Moved {
    /// Where it rests.
    pub const STILL: Moved = Moved {
        tip: 0.0,
        nod: 0.0,
        turn: 0.0,
        by: (0.0, 0.0, 0.0),
        about: None,
    };

    /// Tipped to the right and to the front, degrees.
    pub fn tipped(tip: f64, nod: f64) -> Moved {
        Moved {
            tip,
            nod,
            ..Moved::STILL
        }
    }

    /// Lifted, or below 0 let down.
    pub fn up(h: f64) -> Moved {
        Moved {
            by: (0.0, 0.0, h),
            ..Moved::STILL
        }
    }

    /// Its view of `view`: `mid` is its middle.
    fn view(&self, view: &View, mid: (f64, f64)) -> View {
        let rad = |a: f64| a * dmath::PI / 180.0;
        let (a, n, t) = (rad(self.tip), rad(self.nod), rad(self.turn));
        let ((ca, sa), (cn, sn), (ct, st)) = (
            (dmath::cos(a), dmath::sin(a)),
            (dmath::cos(n), dmath::sin(n)),
            (dmath::cos(t), dmath::sin(t)),
        );
        // the world's axes: to the right, up, to the front
        let tip = [[ca, sa, 0.0], [-sa, ca, 0.0], [0.0, 0.0, 1.0]];
        let nod = [[1.0, 0.0, 0.0], [0.0, cn, -sn], [0.0, sn, cn]];
        let turn = [[ct, 0.0, -st], [0.0, 1.0, 0.0], [st, 0.0, ct]];
        let about = self.about.unwrap_or(mid);
        let by = (self.by.0, self.by.1, self.by.2.max(LOWEST));
        view.moved(&times(&tip, &times(&nod, &turn)), (about.0, about.1, 0.0), by)
    }
}

/// How far down the stage goes at most: under that is the field.
const LOWEST: f64 = -75.0;

/// `a` after `b`.
fn times(a: &[V3; 3], b: &[V3; 3]) -> [V3; 3] {
    std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum()))
}

/// A piece cut out of the stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Piece {
    /// Its first and its last square.
    from: Sq,
    to: Sq,
    moved: Moved,
}

/// A rectangle of floor: left, back, right, front.
type Rect = (f64, f64, f64, f64);

impl Fx<'_> {
    /// The whole stage moved with everybody and everything on it: see [`Moved`]. The wall, the lights and the crowd stay.
    pub fn stage(&mut self, moved: Moved) {
        self.out.tricks.stage = Some(moved);
    }

    /// The squares from `from` (back left) to `to` (front right) cut out of the stage as one piece with everybody and
    /// everything on it, and moved by themselves: [`Moved::STILL`] stays where it was while the stage goes. Where they were
    /// is a black hole.
    pub fn piece(&mut self, from: Sq, to: Sq, moved: Moved) {
        self.out.tricks.pieces.push(Piece { from, to, moved });
    }

    /// What `draw` puts in the air does not go along with the stage or a piece of it: a saucer over it, a chain from above.
    pub fn apart_from_stage(&mut self, draw: impl FnOnce(&mut Self)) {
        let (air, glows) = (self.out.air.len(), self.out.glows.len());
        draw(self);
        let mut at: Vec<P3> = self.out.air[air..].iter().map(|a| a.at).collect();
        at.extend(self.out.glows[glows..].iter().map(|g| g.at));
        self.out.tricks.loose.extend(at);
    }
}

/// The cameras of a frame in which the stage or pieces of it have moved.
pub(in super::super) struct Parts {
    /// What the stage is seen through...
    stage: Option<View>,
    /// ...and each piece: where it was cut out, and its view.
    pieces: Vec<(Rect, View)>,
    /// What goes along with neither.
    loose: Vec<P3>,
    /// Whose view each of the frame's surfaces and solids has.
    surfaces: Vec<Of>,
    solids: Vec<Of>,
}

/// What a thing goes along with.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Of {
    Place,
    Stage,
    Piece(usize),
}

/// How deep a piece is.
const DEEP: f64 = 34.0;

impl Parts {
    /// Those of `tricks` seen through `view`; none when nothing has moved.
    pub fn new(tricks: &Tricks, geo: &Geo, view: &View) -> Option<Parts> {
        if tricks.stage.is_none_or(|m| m == Moved::STILL) && tricks.pieces.is_empty() {
            return None;
        }
        let mid = (geo.x0 + 0.5 * geo.side(), geo.y0 + 0.5 * geo.depth());
        let pieces = tricks.pieces.iter().map(|p| {
            let (x0, y0, w, h) = geo.sq_rect(f64::from(p.from.c), f64::from(p.from.r), 0.0);
            let (x1, y1, w1, h1) = geo.sq_rect(f64::from(p.to.c), f64::from(p.to.r), 0.0);
            let rect = (x0, y0, (x1 + w1).max(x0 + w), (y1 + h1).max(y0 + h));
            let mid = (0.5 * (rect.0 + rect.2), 0.5 * (rect.1 + rect.3));
            (rect, p.moved.view(view, mid))
        });
        Some(Parts {
            stage: tricks.stage.map(|m| m.view(view, mid)),
            pieces: pieces.collect(),
            loose: tricks.loose.clone(),
            surfaces: Vec::new(),
            solids: Vec::new(),
        })
    }

    /// The view of what `of` says; none is the frame's own.
    fn of(&self, of: Of) -> Option<&View> {
        match of {
            Of::Place => None,
            Of::Stage => self.stage.as_ref(),
            Of::Piece(i) => self.pieces.get(i).map(|p| &p.1),
        }
    }

    /// Whose the floor point `p` is.
    fn whose(&self, p: (f64, f64)) -> Of {
        let on = |r: &Rect| p.0 >= r.0 && p.0 < r.2 && p.1 >= r.1 && p.1 < r.3;
        self.pieces.iter().rposition(|p| on(&p.0)).map_or(Of::Stage, Of::Piece)
    }

    /// The view of what stands over floor point `p`.
    pub fn at(&self, p: (f64, f64)) -> Option<&View> {
        self.of(self.whose(p))
    }

    /// The view of what is in the air at `at`.
    pub fn air(&self, at: P3) -> Option<&View> {
        if self.loose.contains(&at) {
            return None;
        }
        self.at((at.0, at.1))
    }

    /// The view of the stage itself: its edges and what is fixed to them.
    pub fn stage(&self) -> Option<&View> {
        self.stage.as_ref()
    }

    /// The view of the frame's surface `i`, and of its solid `i`.
    pub fn surface(&self, i: usize) -> Option<&View> {
        self.of(*self.surfaces.get(i)?)
    }

    pub fn solid(&self, i: usize) -> Option<&View> {
        self.of(*self.solids.get(i)?)
    }

    /// Cuts the pieces out of the stage's `surfaces` and lays them beside it.
    pub fn cut(&mut self, surfaces: Vec<Surface>) -> Vec<Surface> {
        let mut out = Vec::new();
        self.surfaces.clear();
        for s in surfaces {
            let (Some(rect), true) = (s.rect, s.key == festival::STAGE) else {
                self.surfaces.push(Of::Place);
                out.push(s);
                continue;
            };
            let mut left = vec![rect];
            for (cut, _) in &self.pieces {
                left = left.into_iter().flat_map(|r| without(r, *cut)).collect();
            }
            for (i, (cut, _)) in self.pieces.iter().enumerate() {
                let r = (
                    rect.0.max(cut.0),
                    rect.1.max(cut.1),
                    rect.2.min(cut.2),
                    rect.3.min(cut.3),
                );
                if r.0 < r.2 && r.1 < r.3 {
                    self.surfaces.push(Of::Piece(i));
                    out.push(Surface { rect: Some(r), ..s });
                }
            }
            for r in left {
                self.surfaces.push(Of::Stage);
                out.push(Surface { rect: Some(r), ..s });
            }
        }
        out
    }

    /// Everything solid of the frame: the place's `own`, of which the stage's body are the first `body`, the `walls` between
    /// squares and what the moves have `put` there; and the pieces' bodies and the holes they leave.
    pub fn solids(&mut self, own: &[Solid], body: usize, walls: &[Solid], put: &[Solid]) -> Vec<Solid> {
        let mut out = own.to_vec();
        self.solids = (0..own.len())
            .map(|i| if i < body { Of::Stage } else { Of::Place })
            .collect();
        for s in walls.iter().chain(put) {
            let mid = s.faces.first().map(|f| {
                let n = f.0.len().max(1) as f64;
                (
                    f.0.iter().map(|p| p.0).sum::<f64>() / n,
                    f.0.iter().map(|p| p.1).sum::<f64>() / n,
                )
            });
            self.solids.push(mid.map_or(Of::Stage, |p| self.whose(p)));
            out.push(s.clone());
        }
        for (i, (r, _)) in self.pieces.iter().enumerate() {
            let mut slab = Solid::block(r.0, r.1, r.2, r.3, -DEEP, -0.6, BODY);
            slab.shadow = false;
            self.solids.push(Of::Piece(i));
            out.push(slab);
            self.solids.push(Of::Stage);
            out.push(hole(*r));
        }
        out
    }
}

/// The colour of a piece's sides: the stage's own dark timber.
const BODY: V3 = [74.0, 58.0, 96.0];

/// The inside of the hole at `r`: its walls down to the ground, looked at from above, and its black floor.
fn hole((x0, y0, x1, y1): Rect) -> Solid {
    let (top, foot) = (-0.6, Geo::FIELD_H + 1.0);
    let mut solid = Solid::block(x0, y0, x1, y1, foot, top, [16.0, 12.0, 26.0]);
    solid.shadow = false;
    // (seen from inside: the faces look the other way, and there is no lid)
    solid.faces.remove(0);
    for (pts, n) in &mut solid.faces {
        pts.reverse();
        *n = n.map(|v| -v);
    }
    solid
}

/// What is left of rectangle `r` without `cut`.
fn without(r: Rect, cut: Rect) -> Vec<Rect> {
    if cut.0 >= r.2 || cut.2 <= r.0 || cut.1 >= r.3 || cut.3 <= r.1 {
        return vec![r];
    }
    let (y0, y1) = (r.1.max(cut.1), r.3.min(cut.3));
    [
        (r.0, r.1, r.2, y0),
        (r.0, y1, r.2, r.3),
        (r.0, y0, r.0.max(cut.0), y1),
        (r.2.min(cut.2), y0, r.2, y1),
    ]
    .into_iter()
    .filter(|r| r.0 < r.2 - 1e-6 && r.1 < r.3 - 1e-6)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole stage's view.
    fn seen(geo: &Geo) -> View {
        let (x, y, _) = geo.whole();
        geo.view((x, y, 1.0), (0.0, 0.0))
    }

    /// Through a stage's own view a point at rest is where it has gone to, on the screen and in depth.
    #[test]
    fn a_moved_stage_is_seen_where_it_has_gone() {
        let geo = Geo::new(6);
        let view = seen(&geo);
        let mid = (300.0, 300.0);
        // let down, and tipped to the right about its middle by an angle whose sine is 0.1
        let down = Moved::up(-40.0).view(&view, mid);
        let tip = Moved::tipped(dmath::asin(0.1) * 180.0 / dmath::PI, 0.0).view(&view, mid);
        let turn = Moved {
            turn: 90.0,
            ..Moved::STILL
        }
        .view(&view, mid);
        let cos = (1.0f64 - 0.01).sqrt();
        for p in [(0.0, 0.0, 0.0), (600.0, 100.0, 42.0), (250.0, 580.0, 90.0)] {
            let (dx, dy) = (p.0 - mid.0, p.1 - mid.1);
            for (own, to) in [
                (&down, (p.0, p.1, p.2 - 40.0)),
                (&tip, (mid.0 + dx * cos + 0.1 * p.2, p.1, p.2 * cos - 0.1 * dx)),
                (&turn, (mid.0 - dy, mid.1 + dx, p.2)),
            ] {
                let (a, b) = (own.to_screen(p.0, p.1, p.2), view.to_screen(to.0, to.1, to.2));
                assert!(
                    (a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6,
                    "{p:?}: {a:?} {b:?}"
                );
                let (a, b) = (own.depth(p.0, p.1, p.2), view.depth(to.0, to.1, to.2));
                assert!((a - b).abs() < 1e-9, "{p:?}: {a} {b}");
            }
        }
    }

    /// A stage with a piece cut out of it is as big as before, and every point of it is on just one of the two.
    #[test]
    fn a_piece_leaves_its_hole() {
        let geo = Geo::new(6);
        let mut tricks = Tricks::default();
        assert!(Parts::new(&tricks, &geo, &seen(&geo)).is_none());
        tricks.pieces.push(Piece {
            from: Sq { c: 1, r: 2 },
            to: Sq { c: 3, r: 4 },
            moved: Moved::up(50.0),
        });
        let mut parts = Parts::new(&tricks, &geo, &seen(&geo)).expect("a piece");
        let top = Surface {
            key: festival::STAGE,
            h: 0.0,
            rect: Some((0.0, 0.0, 600.0, 600.0)),
            step: 5.0,
        };
        let cut = parts.cut(vec![top]);
        let size = |r: Rect| (r.2 - r.0) * (r.3 - r.1);
        let sum: f64 = cut.iter().filter_map(|s| s.rect).map(size).sum();
        assert!((sum - 360_000.0).abs() < 1e-6);
        assert_eq!(parts.whose((150.0, 250.0)), Of::Piece(0));
        assert_eq!(parts.whose((50.0, 250.0)), Of::Stage);
        assert!(parts.surface(0).is_some() && parts.surface(1).is_none());
    }
}
