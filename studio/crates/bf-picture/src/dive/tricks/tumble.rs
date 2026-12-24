//! A block that tips over its edge ([`Tumble`]): a concrete cube on its way to the next square, a domino, a crate.

use bf_core::dmath;

use super::super::air::P3;
use super::super::fx::{Fx, Place, Tool};
use crate::boxlook::Solid;
use crate::camera::V3;

/// A turn about an edge on the floor: 0 degrees it stands, 90 it lies on its side, on the other side of that edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tumble {
    /// A point of the edge.
    pub edge: P3,
    /// Which way over the floor it tips, an angle.
    pub way: f64,
    /// How far, degrees.
    pub deg: f64,
}

impl Tumble {
    /// Something that stands on floor point `at`, `side` wide, tips toward `way`, `deg` degrees. (At 90 it stands on the
    /// point `side` further.)
    pub fn new(at: (f64, f64), side: f64, way: f64, deg: f64) -> Tumble {
        let half = 0.5 * side;
        Tumble {
            edge: (at.0 + half * dmath::cos(way), at.1 + half * dmath::sin(way), 0.0),
            way,
            deg,
        }
    }

    /// A direction turned.
    fn turned(&self, d: P3) -> P3 {
        let (c, s) = (dmath::cos(self.way), dmath::sin(self.way));
        let a = self.deg * dmath::PI / 180.0;
        let (ca, sa) = (dmath::cos(a), dmath::sin(a));
        // (along the way, across it, up)
        let (along, across) = (d.0 * c + d.1 * s, d.1 * c - d.0 * s);
        let (to, up) = (along * ca + d.2 * sa, d.2 * ca - along * sa);
        (to * c - across * s, to * s + across * c, up)
    }

    /// Where point `p` of it is now.
    pub fn point(&self, p: P3) -> P3 {
        let e = self.edge;
        let d = self.turned((p.0 - e.0, p.1 - e.1, p.2 - e.2));
        (e.0 + d.0, e.1 + d.1, e.2 + d.2)
    }

    /// A block as it is now: give it as it stands, `fx.block(tumble.solid(Solid::block(..)))`.
    pub fn solid(&self, mut solid: Solid) -> Solid {
        for (pts, n) in &mut solid.faces {
            pts.iter_mut().for_each(|p| *p = self.point(*p));
            let d = self.turned((n[0], n[1], n[2]));
            *n = [d.0, d.1, d.2];
        }
        solid
    }

    /// A page on it as it is now: a picture on one of its faces.
    pub fn place(&self, page: Place) -> Place {
        Place {
            at: self.point(page.at),
            x: self.turned(page.x),
            y: self.turned(page.y),
        }
    }
}

impl Fx<'_> {
    /// A cube `side` wide in `col`, tipped as `tips` says: of concrete, a crate, a die. Its outline is a tool's.
    pub fn cube(&mut self, tips: &Tumble, side: f64, col: V3) {
        let h = 0.5 * side;
        let e = tips.edge;
        let mid = (e.0 - h * dmath::cos(tips.way), e.1 - h * dmath::sin(tips.way), e.2 + h);
        let mut cube = Tool::new(Place::facing(tips.point(mid), 0.0));
        for (x, y, z) in [
            (1.0, 0.0, 0.0),
            (-1.0, 0.0, 0.0),
            (0.0, 1.0, 0.0),
            (0.0, -1.0, 0.0),
            (0.0, 0.0, 1.0),
            (0.0, 0.0, -1.0),
        ] {
            let out = tips.turned((x, y, z));
            // (the camera looks down at 45 degrees from the front)
            if out.1 + out.2 < 0.02 {
                continue;
            }
            let at = |i: f64, j: f64| {
                tips.point((
                    mid.0 + h * (x + i * y + j * z),
                    mid.1 + h * (y + i * z + j * x),
                    mid.2 + h * (z + i * x + j * y),
                ))
            };
            let lit = 0.62 + 0.38 * out.2.max(0.0) - 0.10 * out.0;
            cube.side(
                &[at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)],
                col.map(|v| v * lit),
            );
        }
        self.tool(cube);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tipped all the way a cube stands on the next square, as high as before.
    #[test]
    fn a_cube_tips_onto_the_next_square() {
        for (way, to) in [
            (0.0, (150.0, 50.0)),
            (dmath::PI / 2.0, (50.0, 150.0)),
            (dmath::PI, (-50.0, 50.0)),
        ] {
            let tips = Tumble::new((50.0, 50.0), 100.0, way, 90.0);
            let cube = tips.solid(Solid::block(0.0, 0.0, 100.0, 100.0, 0.0, 100.0, [1.0; 3]));
            let all = || cube.faces.iter().flat_map(|f| &f.0);
            let fold = |f: fn(&P3) -> f64| {
                let lo = all().map(f).fold(f64::INFINITY, f64::min);
                (lo, all().map(f).fold(f64::NEG_INFINITY, f64::max))
            };
            let (x, y, h) = (fold(|p| p.0), fold(|p| p.1), fold(|p| p.2));
            for (got, want) in [
                (x, (to.0 - 50.0, to.0 + 50.0)),
                (y, (to.1 - 50.0, to.1 + 50.0)),
                (h, (0.0, 100.0)),
            ] {
                assert!(
                    (got.0 - want.0).abs() < 1e-6 && (got.1 - want.1).abs() < 1e-6,
                    "{way}: {got:?} {want:?}"
                );
            }
        }
    }
}
