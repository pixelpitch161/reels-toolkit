//! Condolences: a funeral wreath tips round somebody like a coin that has been dropped, lower and faster, until it claps down.

use super::super::prelude::*;
use super::{BLACK, MARBLE, SHADE, SLATE};

/// Its leaves are of a green stone: in the light, in the shade, and between them.
const LEAF: V3 = [142.0, 184.0, 132.0];
const UNDER: V3 = [78.0, 122.0, 92.0];
const DEEP: V3 = [44.0, 66.0, 70.0];
const HEART: V3 = [255.0, 196.0, 62.0];

/// The band of the wreath: its inner and its outer edge, and how thick it is.
const INNER: f64 = 98.0;
const OUTER: f64 = 150.0;
const THICK: f64 = 17.0;
const LEAVES: u32 = 12;
/// It comes from above and touches the floor for the first time then.
const LANDS: f64 = -3.05;
/// How far it is tilted there, radians.
const TILT: f64 = 0.66;

/// How the ring lies: its middle, how far it is tilted, towards where it is lowest, how high it hangs, and how far it is
/// crumbled.
struct Lies {
    at: (f64, f64),
    tilt: f64,
    low: f64,
    up: f64,
    crumbled: f64,
    /// How crooked its ribbon is.
    crooked: f64,
}

impl Lies {
    /// A point of it: at angle `a`, `r` out, and `h` over its lower side.
    fn at(&self, a: f64, r: f64, h: f64) -> P3 {
        let (sn, cs) = (dmath::sin(self.tilt), dmath::cos(self.tilt));
        // (`d` is how far that is toward its lowest point, `e` across)
        let (d, e) = (r * dmath::cos(a - self.low), r * dmath::sin(a - self.low));
        let (ls, lc) = (dmath::sin(self.low), dmath::cos(self.low));
        let flat = d * cs + h * sn;
        (
            self.at.0 + flat * lc - e * ls,
            self.at.1 + flat * ls + e * lc,
            self.up + (OUTER - d) * sn + h * cs,
        )
    }
}

/// Round how often its lowest point has gone: once from one big knock to the next, and faster and faster.
fn rounds(b: f64) -> f64 {
    2.0 - dmath::ln((-b).max(0.03)) / dmath::ln(2.0)
}

fn tips(at: (f64, f64), b: f64) -> Lies {
    let falls = 1.0 - seg(b, LANDS - 0.6, LANDS);
    let k = (-b / -LANDS).clamp(0.0, 1.0);
    Lies {
        at,
        tilt: TILT * dmath::pow(k, 0.62),
        // (its lowest point is before the one inside when it knocks)
        low: dmath::PI / 2.0 + dmath::TAU * rounds(b),
        up: 460.0 * (1.0 - (1.0 - falls) * (1.0 - falls)),
        crumbled: 0.0,
        crooked: 0.3,
    }
}

pub fn condolences(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    if !(LANDS - 0.6..0.0).contains(&b) {
        return;
    }
    let ring = tips(s.foot(foe), b);
    draw(fx, &ring, p.sn);
    // a little dust where it knocks
    for (i, at) in [LANDS, -2.0, -1.0, -0.5, -0.25].into_iter().enumerate() {
        if let Some(u) = after(b, at, 0.45) {
            let low = tips(ring.at, at + 0.001).at(dmath::PI / 2.0, OUTER, 0.0);
            for k in [-1.0, 0.0, 1.0] {
                let x = low.0 + k * (34.0 + 20.0 * u);
                fx.puff((x, low.1 + 4.0, 8.0), 20.0, SMOKE, u, i as u64 + 7);
            }
        }
    }
}

pub fn lies(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(q) = it.came.sq.first() else { return };
    let gone = b - it.goes;
    let seed = it.id * 17 + 3;
    // the clap: it is flat, and still from then on; then it puts its ribbon straight
    let age = b * s.beat;
    let ring = Lies {
        at: s.at(*q),
        tilt: 0.0,
        low: 0.0,
        up: 0.0,
        crumbled: seg(gone, 0.0, 0.9),
        crooked: 0.3 * (1.0 - spring(seg(b, 0.55, 1.05))),
    };
    if gone < 0.9 {
        draw(fx, &ring, seed);
    }
    if age < 0.8 {
        fx.shock(ring.at, 215.0, seg(age, 0.0, 0.4), MARBLE);
        for i in 0..12u32 {
            let way = f64::from(i) * dmath::TAU / 12.0;
            let u = seg(b, 0.0, 0.8);
            let (x, y) = polar(ring.at, way, OUTER + 46.0 * eo(u));
            fx.puff((x, y, 9.0), 30.0, SMOKE, u, u64::from(seed + i));
        }
    }
    if gone >= 0.0 {
        for i in 0..9u32 {
            let (x, y) = polar(ring.at, f64::from(i) * dmath::TAU / 9.0, 0.5 * (INNER + OUTER));
            let u = seg(gone, 0.04 * f64::from(i % 4), 1.0);
            fx.puff((x, y, 10.0 + 14.0 * u), 30.0, SMOKE, u, u64::from(seed + i));
        }
    }
}

/// The ring with its leaves, its half at the back behind whoever stands in it and its front half before it.
fn draw(fx: &mut Fx, ring: &Lies, seed: u32) {
    let part = dmath::TAU / f64::from(LEAVES);
    for front in [false, true] {
        // (once it lies on the floor, everybody beside it stands on it)
        let sorted = ring.at.1 + if front && ring.tilt > 0.0 { 60.0 } else { -60.0 };
        let mut t = Tool::new(Place::facing((ring.at.0, sorted, 0.0), 0.0));
        let (mut leaves, mut flowers) = (Vec::new(), Vec::new());
        // (0 lies to the right, a quarter further is toward us; the front half begins with the leaves of the last piece of the
        // back half, or their tips would lie under it)
        let half = LEAVES / 2;
        let pieces = if front { LEAVES - 1..LEAVES + half } else { half..LEAVES };
        for n in pieces {
            let i = n % LEAVES;
            let lent = front && i == LEAVES - 1;
            // as it crumbles every piece goes down by itself
            let k = seg(ring.crumbled, 0.4 * dice(seed, i.into()), 1.0);
            let sinks = 1.0 - ei(k);
            if sinks < 0.05 {
                continue;
            }
            let from = f64::from(i) * part;
            let mid = from + 0.5 * part;
            let sway = if ring.crumbled > 0.0 {
                0.16 * (dice(seed, 40 + u64::from(i)) - 0.5)
            } else {
                0.0
            };
            let at = |u: f64, r: f64, h: f64| {
                let a = mid + sway + (from + u * part - mid) * sinks;
                ring.at(a, lerp(0.5 * (INNER + OUTER), r, sinks), h * sinks)
            };
            // its side toward us, and its top
            if !lent {
                let edge = if front { OUTER } else { INNER };
                t.side(
                    &[
                        at(0.0, edge, 0.0),
                        at(1.0, edge, 0.0),
                        at(1.0, edge, THICK),
                        at(0.0, edge, THICK),
                    ],
                    SLATE,
                );
                let half = |r: f64| [at(0.0, r, THICK), at(0.5, r, THICK), at(1.0, r, THICK)];
                let ([a, b, c], [d, e, f]) = (half(INNER), half(OUTER));
                t.side(&[a, b, c, f, e, d], DEEP);
            }
            // leaves with a pointed tip all the way round, one row outside and one inside: each has a light half and a dark one
            for (u0, r0, r1, wide) in [(0.55, 112.0, 80.0, 15.0), (0.0, 128.0, 172.0, 18.0)] {
                let h = THICK + 5.0;
                let line = |k: f64, w: f64| at(u0 + 1.5 * k, lerp(r0, r1, k * k) + w * wide, h);
                let (tail, tip) = (line(0.0, 0.0), line(1.0, 0.0));
                let rib = [line(0.3, 0.0), line(0.65, 0.0)];
                for (side, col) in [(-1.0, UNDER), (1.0, LEAF)] {
                    leaves.push((
                        vec![
                            tail,
                            line(0.22, 0.85 * side),
                            line(0.5, side),
                            line(0.78, 0.6 * side),
                            tip,
                            rib[1],
                            rib[0],
                        ],
                        col,
                    ));
                }
            }
            // and four white flowers
            if i % 3 == 1 && !lent {
                let h = THICK + 12.0;
                let c = polar((0.0, 0.0), 0.5 * part, 124.0);
                let round = |c: (f64, f64), r: f64| -> Vec<P3> {
                    (0..8)
                        .map(|j| {
                            let q = polar(c, f64::from(j) * dmath::TAU / 8.0, r);
                            at(angle((0.0, 0.0), q) / part, dist((0.0, 0.0), q), h)
                        })
                        .collect()
                };
                for j in 0..5 {
                    let p = polar(c, 0.4 + f64::from(j) * dmath::TAU / 5.0, 19.0);
                    flowers.push((
                        round(p, 14.5),
                        if j % 2 == 0 { MARBLE } else { mix(MARBLE, SHADE, 0.3) },
                    ));
                }
                flowers.push((round(c, 10.5), HEART));
            }
        }
        for (leaf, col) in leaves {
            t.side(&leaf, col).flat();
        }
        for (petal, col) in flowers {
            t.side(&petal, col);
        }
        fx.tool(t);
    }
    if ring.crumbled < 0.5 {
        ribbon(fx, ring);
    }
}

/// One black bow with a pale rim, on the wreath before the one inside.
fn ribbon(fx: &mut Fx, ring: &Lies) {
    let (x, y, h) = ring.at(dmath::PI / 2.0, 0.5 * (INNER + OUTER), THICK + 6.0);
    let mut t = Tool::sized(
        Place::facing((x, y + 40.0, h - 24.0), ring.crooked),
        1.0 - ei(seg(ring.crumbled, 0.0, 0.5)),
    );
    let loop_ = |k: f64, out: f64| {
        [
            (0.0, 7.0),
            (24.0, 22.0),
            (44.0, 20.0),
            (46.0, -8.0),
            (25.0, -11.0),
            (0.0, -6.0),
        ]
        .map(|(u, v): (f64, f64)| (k * (u + out * u.signum() * f64::from(u > 0.0)), v + out * v.signum()))
    };
    let tail = |k: f64, out: f64| {
        [
            (-2.0 - out, 0.0),
            (12.0 + out, 0.0),
            (34.0 + out, -40.0 - out),
            (22.0, -33.0 - out),
            (13.0 - out, -44.0 - out),
        ]
        .map(|(u, v): (f64, f64)| (k * u, v))
    };
    for (out, col) in [(4.0, SHADE), (0.0, BLACK)] {
        for k in [-1.0, 1.0] {
            t.slab(&tail(k, out), col);
        }
        for k in [-1.0, 1.0] {
            t.slab(&loop_(k, out), col);
        }
    }
    t.dot((0.0, 1.0), 12.0, SHADE);
    t.dot((0.0, 1.0), 9.0, BLACK);
    fx.tool(t);
}

/// The one inside looks round at what goes round it, and jumps when it claps down.
pub fn body(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if p.foe() != Some(who) || !(LANDS..0.0).contains(&b) {
        return Body::SAME;
    }
    let k = there(b, LANDS, 0.0, 0.3);
    Body {
        roll: 9.0 * k * dmath::cos(dmath::TAU * rounds(b)),
        ..Body::SAME
    }
}

pub fn held(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let mut body = Body::SAME;
    if (0.0..0.6).contains(&b) {
        body.by.2 = 26.0 * hop(b, 0.02, 0.5);
    }
    // it climbs over the edge
    if let Some(t) = it.all("climbs").next() {
        body.by.2 += 44.0 * hop(b, t.b - 0.6, t.b + 0.1);
    }
    body
}
