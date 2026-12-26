//! What the shows of the ten fighters that came last share: a ball's eyes, for a joke that needs to see where it looks, and
//! the pale colours that are seen in every light of the page.

use bf_core::dmath;
use bf_picture::page::strike::geom::{P, PI, cos, sin};
use bf_picture::page::strike::{Col, Fx, INK, P3, Place, Tool, WHITE, hex};

/// Paper, wool and cards: pale in the lamp and in the dark; and their shaded side.
pub(super) const CREAM: Col = hex(0xfff6e0);
pub(super) const CREAM_LO: Col = hex(0xd8c8a8);
/// Bare metal, and its shaded side.
pub(super) const STEEL: Col = hex(0xd6dcec);
pub(super) const STEEL_LO: Col = hex(0x7c86a0);

/// The two eyes of a ball. Their numbers go for a ball of radius 1.
#[derive(Clone, Copy, Debug)]
pub(super) struct Eyes {
    /// Where they look: -1 to 1 to the right and up.
    pub look: P,
    /// How far they are open: 1 all the way, 0 shut.
    pub open: f64,
    /// How big they are: 1, and 1.3 with fright.
    pub wide: f64,
    /// The colour of their lids: the ball's dark one.
    pub lid: Col,
}

impl Eyes {
    /// Wide awake, looking to `look`; the lids `lid`.
    pub(super) fn to(look: P, lid: Col) -> Eyes {
        Eyes {
            look,
            open: 1.0,
            wide: 1.0,
            lid,
        }
    }

    /// Draws them on the ball `r` in radius round `at`, rolled by `roll` (radians, clockwise).
    pub(super) fn draw(&self, fx: &mut Fx, at: P3, r: f64, roll: f64) {
        const N: i32 = 16;
        let (rx, ry) = (0.29 * self.wide * r, 0.33 * self.wide * r);
        let open = self.open.clamp(0.0, 1.0);
        let mut t = Tool::new(Place::facing(at, roll));
        for side in [-1.0, 1.0] {
            let c = (side * 0.36 * self.wide.max(1.0) * r, 0.12 * r);
            t.oval(c, rx, ry, WHITE).flat();
            if open > 0.15 {
                let to = |v: f64| v.clamp(-1.0, 1.0);
                let pupil = (c.0 + 0.13 * r * to(self.look.0), c.1 + 0.15 * r * to(self.look.1));
                t.dot(pupil, 0.14 * r, INK).flat();
            }
            if open < 0.98 {
                // the lid: as much of the eye as lies above its edge
                let edge = (2.0 * open - 1.0).clamp(-1.0, 1.0);
                let from = dmath::asin(edge);
                let lid: Vec<P> = (0..=N)
                    .map(|i| from + (PI - 2.0 * from) * f64::from(i) / f64::from(N))
                    .map(|a| (c.0 + 1.04 * rx * cos(a), c.1 + 1.04 * ry * sin(a)))
                    .collect();
                t.slab(&lid, self.lid).flat();
                let y = c.1 + ry * edge.max(-0.35);
                let half = rx * if open < 0.15 { 0.95 } else { cos(from) };
                let sag = if open < 0.15 { 0.12 * r } else { 0.0 };
                t.taper(
                    &[(c.0 - half, y), (c.0, y - sag), (c.0 + half, y)],
                    0.045 * r,
                    0.045 * r,
                    INK,
                )
                .flat();
            }
        }
        fx.tool(t);
    }
}
