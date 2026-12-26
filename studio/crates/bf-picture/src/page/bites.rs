//! The bites shots take out of the page (look spike 2, the Bar Fight look plan): each a chipped hole in the ink, the
//! paper round it scorched with a dark torn rim, the ink at its edge singed, and while it is fresh an ember on its rim
//! in the shooter's colour.
//!
//! - A [`Bite`] is one of the record's, every one of them: a circle whose edge is chipped by value noise seeded from the
//!   match's seed and the bite's index (a bite on the very spot of one before it in its turn, a burst's next or a
//!   blast's, keeps that one's edge: the same hole bitten again). [`Bite::edge`] is the signed distance to it.
//! - [`scorch`] is what a bite does to the page's colour before light at a point, `d` from its edge (negative
//!   inside), where the ink is gone: on paper within 6 units of the edge the burn, `(1 - smoothstep(-0.7 r, 6, d))
//!   (0.75 + 0.45 noise)` (at most 1), mixes toward [`SCORCH`] by `0.55 burn` ([`burn`]), and the torn rim toward
//!   [`RIM`] by `0.5 (1 - smoothstep(0, 2.5, |d|))` ([`torn`]); ink within 5 units of the edge mixes toward
//!   [`SINGED_INK`] by `0.55 (1 - smoothstep(0, 5, d))` ([`singe`]). The blots' floor keeps a hole's middle darker than
//!   the scorch's band's top on any paper (R70). On the page a bite scorches what the bites before it left; its torn
//!   rim shows only as much as the page there was whole before it: a later bite tears no rim inside a hole already
//!   open, so a hole bitten again keeps one rim, round its edge; and where a later bite opens the page, the rims torn
//!   there before are bitten away with it ([`super::shots`] keeps the rims apart from the scorch for that).
//! - [`ember`] is the light a fresh bite gives off on its rim, within 4 units either side: `(1 - smoothstep(0, 4,
//!   |d|)) (1 - smoothstep(0, EMBER_S, p - t)) (shooter's colour x 0.9 + 70)`, none before the bite and none from
//!   [`EMBER_S`] after it.
//! - The bites of a turn that land on one eighth (a beam's line of them, a dig's tunnel, a blast and the bite of the
//!   shot that set it off) tear as one: a [`Tear`], whose edge is their union's, so its scorch, its rim and its ember
//!   follow the union's edge and never a circle's inside another.
//!
//! Space is the page's, x across and y down in page units.

use std::ops::Range;

use bf_barfight::page::{PAGE_H, PAGE_W};
use bf_barfight::{Match, Side};
use bf_core::rng::Generator;

use super::camera::{to_page, to_screen};
use super::lit::{hash2, vnoise};
use crate::config::{H, W, ss};

/// The scorch a bite leaves on the paper.
pub(crate) const SCORCH: [f64; 3] = [170.0, 128.0, 92.0];
/// A bite's torn rim.
pub(crate) const RIM: [f64; 3] = [78.0, 52.0, 36.0];
/// The ink singed at a bite's edge.
pub(crate) const SINGED_INK: [f64; 3] = [92.0, 50.0, 30.0];
/// How long a fresh bite's ember glows, in seconds.
pub(crate) const EMBER_S: f64 = 0.9;

/// How far a bite's chipped edge strays from its radius at the most, either way, as shares of it: its coarse chips and
/// its fine ones.
const CHIPS: (f64, f64) = (0.08, 0.04);
/// How many coarse chips go once round a bite, and how many fine ones a coarse chip.
const ROUND: i64 = 9;
const FINE: i64 = 3;
/// How far the scorch reaches outside a bite's edge, the singe into the ink, the torn rim either side of it and the
/// ember either side of it (page units).
pub(crate) const BURN: f64 = 6.0;
const SINGE: f64 = 5.0;
pub(crate) const TORN: f64 = 2.5;
pub(crate) const GLOW: f64 = 4.0;
/// How strongly the scorch, the torn rim and the singe mix in at the most.
const BURN_MIX: f64 = 0.55;
const RIM_MIX: f64 = 0.5;
const SINGE_MIX: f64 = 0.55;
/// Where the burn is full inside a bite's edge, as a share of its radius (it fades from there to [`BURN`] outside).
const BURN_FULL: f64 = 0.7;
/// The scorch's blots: how fine they are (lattice cells a unit) and their noise's seed (the paper's, every match).
const BLOT: (f64, u64) = (0.3, 7);
/// The blots' strength: its floor and how far the noise lifts it. The floor keeps a hole's middle under the scorch's
/// band (30 levels of luma under the paper's, 206.3) even on white paper (R70): `255 - (255 - luma(SCORCH)) 0.55 0.75`
/// is 206.1.
const BLOT_K: (f64, f64) = (0.75, 0.45);
/// The ember: how much of the shooter's colour it gives off, and the warmth over it.
const EMBER: (f64, f64) = (0.9, 70.0);

/// A bite out of the page: its middle, its radius and when it lands (as the record's), whose shot took it, and the
/// seed of its chipped edge.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Bite {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub t: f64,
    pub side: Side,
    seed: u64,
}

impl Bite {
    /// The signed distance from the page point (`x`, `y`) to the bite's chipped edge, in page units: negative inside.
    pub(crate) fn edge(&self, x: f64, y: f64) -> f64 {
        let (dx, dy) = (x - self.x, y - self.y);
        (dx * dx + dy * dy).sqrt() - self.radius_toward(dx, dy)
    }

    /// How far out the chipped edge lies toward (`dx`, `dy`) from the middle: the radius, strayed by two value noises
    /// once round, a coarse and a fine.
    fn radius_toward(&self, dx: f64, dy: f64) -> f64 {
        let u = round(dx, dy) * ROUND as f64;
        let coarse = ring_noise(u, ROUND, self.seed);
        let fine = ring_noise(u * FINE as f64, ROUND * FINE, self.seed ^ 0xF1E);
        self.r * (1.0 + 2.0 * CHIPS.0 * (coarse - 0.5) + 2.0 * CHIPS.1 * (fine - 0.5))
    }

    /// The furthest its chipped edge reaches from its middle.
    pub(crate) fn reach(&self) -> f64 {
        self.r * (1.0 + CHIPS.0 + CHIPS.1)
    }

    /// The nearest its chipped edge comes to its middle.
    pub(crate) fn inner(&self) -> f64 {
        self.r * (1.0 - CHIPS.0 - CHIPS.1)
    }
}

/// How far round from the right the direction (`dx`, `dy`) points, from 0 to 1 once round (clockwise on the screen):
/// the diamond angle, no arc tangent a pixel.
fn round(dx: f64, dy: f64) -> f64 {
    let s = dx.abs() + dy.abs();
    let q = match (dx >= 0.0, dy >= 0.0) {
        _ if s == 0.0 => 0.0,
        (true, true) => dy / s,
        (false, true) => 1.0 - dx / s,
        (false, false) => 2.0 - dy / s,
        (true, false) => 3.0 + dx / s,
    };
    q / 4.0
}

/// Smooth value noise at `u` along a ring of `cells` lattice cells (so `u` and `u + cells` agree), from `seed`: 0 to 1.
fn ring_noise(u: f64, cells: i64, seed: u64) -> f64 {
    let i = u.floor();
    let f = u - i;
    let i = i as i64;
    let (a, b) = (
        hash2(i.rem_euclid(cells), 0, seed),
        hash2((i + 1).rem_euclid(cells), 0, seed),
    );
    a + (b - a) * f * f * (3.0 - 2.0 * f)
}

/// The match's bites, in time order, and its tears.
pub(crate) struct Bites {
    /// Every bite of the record, turn by turn, each turn's in its order (the time order).
    all: Vec<Bite>,
    /// The tears: each the turn it is of and its run of `all`.
    tears: Vec<(usize, Range<usize>)>,
}

/// Bites of a turn that land together, on one eighth, and tear as one: their edge is their union's.
#[derive(Clone, Copy)]
pub(crate) struct Tear<'a> {
    /// The turn whose bites they are, its index in the record.
    pub turn: usize,
    pub bites: &'a [Bite],
}

impl Bites {
    /// The bites of the match `m`, every one of the record's, each with its edge's seed.
    pub(crate) fn new(m: &Match) -> Bites {
        let (mut all, mut tears) = (Vec::<Bite>::new(), Vec::new());
        for (k, turn) in m.turns.iter().enumerate() {
            let first = all.len();
            for b in &turn.bites {
                let again = all[first..].iter().find(|o| o.x == b.x && o.y == b.y && o.r == b.r);
                let seed = match again {
                    Some(o) => o.seed,
                    None => Generator::from_seq(&[m.seed, 0xB17E, all.len() as u64]).integers(1 << 63),
                };
                all.push(Bite {
                    x: b.x,
                    y: b.y,
                    r: b.r,
                    t: b.t,
                    side: turn.side,
                    seed,
                });
            }
            // the turn's bites on each eighth, a tear each (the record keeps a turn's bites in time order)
            let mut s = first;
            while s < all.len() {
                let e = s + all[s..].iter().take_while(|o| o.t == all[s].t).count();
                tears.push((k, s..e));
                s = e;
            }
        }
        Bites { all, tears }
    }

    /// How many tears the match has.
    pub(crate) fn len(&self) -> usize {
        self.tears.len()
    }

    /// The `j`th tear, in time order.
    pub(crate) fn tear(&self, j: usize) -> Tear<'_> {
        let (turn, run) = &self.tears[j];
        Tear {
            turn: *turn,
            bites: &self.all[run.clone()],
        }
    }

    /// The tears landed by the picture's time `p`, in time order.
    pub(crate) fn tears_done(&self, p: f64) -> impl Iterator<Item = Tear<'_>> {
        (0..self.len())
            .map(|j| self.tear(j))
            .take_while(move |tear| tear.t() <= p)
    }
}

impl Tear<'_> {
    /// When it lands.
    pub(crate) fn t(&self) -> f64 {
        self.bites[0].t
    }

    /// Whose shot it is.
    pub(crate) fn side(&self) -> Side {
        self.bites[0].side
    }

    /// The tear through the camera `view`: `each(sx, sy, x, y, d, bite)` for every screen pixel whose middle's page
    /// point (`x`, `y`) lies on the page less than `reach` units outside the tear's edge, with the signed distance `d`
    /// from there to its edge (the union's of its bites') and the bite whose edge is nearest.
    pub(crate) fn on_screen(
        &self,
        view: (f64, f64, f64),
        reach: f64,
        mut each: impl FnMut(usize, usize, f64, f64, f64, &Bite),
    ) {
        // a camera that sees no page sees no tear
        if !(view.2.is_finite() && view.2 > 0.0) {
            return;
        }
        // the screen box of each bite's reach, and of them all, cut to the screen
        let boxes: Vec<Option<[usize; 4]>> = (self.bites.iter())
            .map(|b| {
                let r = b.reach() + reach;
                let (x0, y0) = to_screen(view, b.x - r, b.y - r);
                let (x1, y1) = to_screen(view, b.x + r, b.y + r);
                screen_box(x0, y0, x1, y1)
            })
            .collect();
        let Some(all) = boxes
            .iter()
            .flatten()
            .copied()
            .reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
        else {
            return;
        };
        let [ax, ay, bx, by] = all;
        let w = bx - ax + 1;
        // each pixel's distance to the union's edge and its nearest bite, where any bite reaches it
        let mut near: Vec<(f64, u32)> = vec![(f64::INFINITY, 0); w * (by - ay + 1)];
        for (i, (b, bbox)) in self.bites.iter().zip(&boxes).enumerate() {
            let Some([x0, y0, x1, y1]) = *bbox else {
                continue;
            };
            let r = b.reach() + reach;
            for sy in y0..=y1 {
                for sx in x0..=x1 {
                    let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                    let (dx, dy) = (x - b.x, y - b.y);
                    if dx * dx + dy * dy >= r * r {
                        continue;
                    }
                    let d = b.edge(x, y);
                    let n = &mut near[(sy - ay) * w + (sx - ax)];
                    if d < n.0 {
                        *n = (d, i as u32);
                    }
                }
            }
        }
        for sy in ay..=by {
            for sx in ax..=bx {
                let (d, i) = near[(sy - ay) * w + (sx - ax)];
                if d >= reach {
                    continue;
                }
                let (x, y) = to_page(view, sx as f64 + 0.5, sy as f64 + 0.5);
                if (0.0..PAGE_W).contains(&x) && (0.0..PAGE_H).contains(&y) {
                    each(sx, sy, x, y, d, &self.bites[i as usize]);
                }
            }
        }
    }
}

/// The screen pixels from (`x0`, `y0`) to (`x1`, `y1`) cut to the screen, as its first and last column and row; `None`
/// where that is nothing.
fn screen_box(x0: f64, y0: f64, x1: f64, y1: f64) -> Option<[usize; 4]> {
    if !(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite()) {
        return None;
    }
    let (xa, ya) = (x0.floor().max(0.0), y0.floor().max(0.0));
    let (xb, yb) = (x1.ceil().min(W as f64 - 1.0), y1.ceil().min(H as f64 - 1.0));
    (xb >= xa && yb >= ya).then_some([xa as usize, ya as usize, xb as usize, yb as usize])
}

/// How far a bite mixes the paper toward [`SCORCH`] at the page point (`x`, `y`), `d` from the edge it tears, `b` the
/// bite (or its tear's bite nearest there): `0.55 burn`, none from [`BURN`] outside the edge.
pub(crate) fn burn(d: f64, b: &Bite, x: f64, y: f64) -> f64 {
    if d >= BURN {
        return 0.0;
    }
    let blot = BLOT_K.0 + BLOT_K.1 * vnoise(x * BLOT.0, y * BLOT.0, BLOT.1);
    BURN_MIX * ((1.0 - ss(-BURN_FULL * b.r, BURN, d)) * blot).min(1.0)
}

/// How far a bite's torn rim mixes the paper toward [`RIM`], `d` from the edge it tears, where the page was whole
/// before it: `0.5 (1 - smoothstep(0, 2.5, |d|))`.
pub(crate) fn torn(d: f64) -> f64 {
    RIM_MIX * (1.0 - ss(0.0, TORN, d.abs()))
}

/// How far a bite singes the ink toward [`SINGED_INK`], `d` from the edge it tears: `0.55 (1 - smoothstep(0, 5, d))`,
/// none from [`SINGE`] outside the edge.
pub(crate) fn singe(d: f64) -> f64 {
    if d >= SINGE {
        return 0.0;
    }
    SINGE_MIX * (1.0 - ss(0.0, SINGE, d))
}

/// The light an ember gives off `d` from the edge of a bite (or tear) landed at `t`, at the picture's time `p`, in its
/// shooter's colour `col`: none before it lands, none from [`EMBER_S`] after.
pub(crate) fn glow(d: f64, t: f64, p: f64, col: [f64; 3]) -> [f64; 3] {
    if p < t || p >= t + EMBER_S || d.abs() >= GLOW {
        return [0.0; 3];
    }
    let k = (1.0 - ss(0.0, GLOW, d.abs())) * (1.0 - ss(0.0, EMBER_S, p - t));
    col.map(|c| k * (c * EMBER.0 + EMBER.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bite(seed: u64) -> Bite {
        Bite {
            x: 100.0,
            y: 200.0,
            r: 12.0,
            t: 3.0,
            side: Side::A,
            seed,
        }
    }

    #[test]
    fn a_tear_is_the_union_of_its_bites() {
        // three bites in a row, 6 apart: inside the middle one, its neighbours' rims do not show
        let bites: Vec<Bite> = (0..3_u32)
            .map(|k| Bite {
                x: 200.0 + 6.0 * f64::from(k),
                ..bite(u64::from(k))
            })
            .collect();
        let tear = Tear { turn: 0, bites: &bites };
        let view = (206.0, 200.0, 1.0);
        let mut seen = 0;
        tear.on_screen(view, BURN, |_, _, x, y, d, b| {
            let union = bites.iter().map(|o| o.edge(x, y)).fold(f64::INFINITY, f64::min);
            assert_eq!(d, union);
            assert_eq!(b.edge(x, y), d);
            assert!(d < BURN);
            seen += 1;
        });
        assert!(seen > 1000, "{seen}");
    }
}
