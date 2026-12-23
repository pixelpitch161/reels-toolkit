//! FLUTE's show ([`Show`]): its four attacks as Bar Fight's page draws them, all of them Boxing's snake charmer and its
//! cobras of cut crystal.
//!
//! - Ordinary, Crystal cobra (homing, plain hit): the lid pops off a wicker basket, a crystal cobra slithers over the
//!   page, rears with its hood open, bites, and shatters like the glass it is.
//! - LV2, FLUTTER TONGUE (2 shots): Boxing's blowpipe. The first snake sticks in the ball like a dart; the second one
//!   misses and bites the first one's tail, and that makes it bite down.
//! - LV3, SNAKE DANCE (swarm): two cobras dance, snap into treble clefs, and stand round their balls as clefs that strike.
//! - LOW, PICCOLO (wave): the crowned king cobra sews itself through the page, up through a torn hole under each ball.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg,
    sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, INK, LOW, MID, P3, Place, Pose, SILVER, SILVER_HI, SILVER_LO, Shot, Show, Strike, Tool, WHITE,
    hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(crystal_cobra).hit(BITE),
    lv2: Act::new(flutter_tongue).marks(board).hit(PHUT),
    lv3: Act::new(snake_dance).marks(foil).hit(PHUT),
    low: Act::new(king).marks(torn).hit(BURST),
    ..Show::STUB
};

/// Its bites: its own splinters fly, few of the ball's.
const BITE: Hit = Hit {
    chips: 0.5,
    ..Hit::FULL
};

/// A dart's, and a clef's: no star, for with it comes a special's frame of ink, which makes the whole picture jump where
/// the camera is as near as here.
const PHUT: Hit = Hit { star: 0.0, ..BITE };

/// The king's blows: paper bursts under the ball. (A small star: the head that comes up is the show.)
const BURST: Hit = Hit {
    star: 0.55,
    chips: 0.5,
    ..Hit::FULL.in_col(ICE.mid)
};

const WICKER: Col = hex(0xd09a50);
const WICKER_HI: Col = hex(0xf0c67c);
const WICKER_LO: Col = hex(0x8a5a2a);
const MOUTH: Col = hex(0xe23a5c);
const THROAT: Col = hex(0x7d1430);
const FANG: Col = hex(0xfffaee);

// ---- the crystal snake

/// A snake's few flat tones, as Boxing cuts them.
#[derive(Clone, Copy)]
struct Skin {
    hi: Col,
    mid: Col,
    lo: Col,
    band: Col,
    band_lo: Col,
    eye: Col,
}

/// The charmed cobra: ice and steel blue.
const ICE: Skin = Skin {
    hi: hex(0xeef4ff),
    mid: hex(0xa3b8ee),
    lo: hex(0x6277b8),
    band: hex(0x3a4286),
    band_lo: hex(0x23264f),
    eye: hex(0x4ff2dc),
};

/// The king cobra: steel blue and gold.
const KING: Skin = Skin {
    hi: hex(0xd8e4f8),
    mid: hex(0x7f97d2),
    lo: hex(0x47589c),
    band: hex(0xf0b83c),
    band_lo: hex(0x9c6622),
    eye: hex(0xffd64a),
};

impl Skin {
    /// The tone of a facet whose outer side looks `lit` toward the light (1) or away from it (-1).
    fn tone(&self, band: bool, lit: f64) -> Col {
        match (band, lit > 0.0) {
            (true, true) => self.band,
            (true, false) => self.band_lo,
            (false, true) => self.hi,
            (false, false) => self.lo,
        }
    }
}

/// How far a way over the page looks toward the light, which comes from the top left.
fn lit(way: P) -> f64 {
    -0.45 * way.0 - 0.89 * way.1
}

/// A snake as it lies now, seen from above.
struct Snake<'a> {
    skin: &'a Skin,
    /// Half its width where it is thickest, balls.
    thick: f64,
    /// How long it is from its head to its tail's tip: more than what shows of it, where the rest is still in a basket or
    /// under the page.
    long: f64,
    /// How big its head is: 1 is 1.4 balls long.
    head: f64,
    /// How wide its hood is spread, 0 to 1.
    hood: f64,
    /// How wide its jaws gape, 0 to 1: above 0 the head is drawn from the side.
    jaw: f64,
    /// How far its tongue is out, 0 to 1.
    tongue: f64,
    /// How far its head is turned from the way its neck runs.
    nod: f64,
    /// How high it is over the page.
    h: f64,
    /// Whether it wears spectacles, as the spectacled cobra should.
    glasses: bool,
    /// How far its eyes start out of its head, 0 to 1.
    shock: f64,
    /// Where a lump runs through it, balls behind its head.
    lump: Option<f64>,
    /// How big its crown is for its head: 0 is none.
    crown: f64,
}

/// The middle line of a snake, measured from its head back.
struct Spine {
    pts: Vec<P>,
    far: Vec<f64>,
}

impl Spine {
    /// Through `pts`, the tail first.
    fn new(pts: &[P]) -> Spine {
        let pts: Vec<P> = pts.iter().rev().copied().collect();
        let mut far = vec![0.0];
        for w in pts.windows(2) {
            far.push(far[far.len() - 1] + dist(w[0], w[1]));
        }
        Spine { pts, far }
    }

    fn long(&self) -> f64 {
        self.far.last().copied().unwrap_or(0.0)
    }

    /// The point `d` behind the head and the way it runs there, toward the head.
    fn at(&self, d: f64) -> (P, f64) {
        let on = |d: f64| {
            let d = d.clamp(0.0, self.long());
            let k = self.far.partition_point(|&f| f < d).clamp(1, self.pts.len() - 1);
            let (a, b) = (self.far[k - 1], self.far[k]);
            along(
                self.pts[k - 1],
                self.pts[k],
                if b > a { (d - a) / (b - a) } else { 0.0 },
            )
        };
        let (p, q) = (on(d - 0.12), on(d + 0.12));
        (on(d), angle(q, p))
    }
}

/// The dark in a hole torn through the page.
const PIT: Col = hex(0x3a2115);

impl Snake<'_> {
    /// Half its width `d` behind the head.
    fn wide(&self, d: f64) -> f64 {
        let tail = seg(self.long - d, 0.0, 0.62 * self.long);
        let lump = self.lump.map_or(0.0, |at| 1.0 - ((d - at) / 0.75).abs().min(1.0));
        self.thick * lerp(0.74, 1.0, seg(d, 0.4, 2.2)) * lerp(0.1, 1.0, dent(tail)) + 0.42 * eio(lump)
    }

    /// Draws it along `line`, its tail first; `from` of it at the head's end is already gone.
    fn draw(&self, fx: &mut Fx, line: &[P], from: f64) {
        let spine = Spine::new(line);
        let long = spine.long();
        if line.len() < 2 || long < 0.15 || from >= long {
            return;
        }
        let mut t = Tool::new(Place::page(self.h));
        self.cuts(&mut t, &spine, (from, long), [false; 2]);
        if from <= 0.0 {
            if self.hood > 0.05 {
                self.spread(&mut t, &spine);
            }
            fx.tool(t);
            let (p, a) = spine.at(0.0);
            if self.jaw > 0.02 {
                self.gape(fx, p, a + self.nod);
            } else {
                self.face(fx, p, a + self.nod);
            }
        } else {
            fx.tool(t);
        }
    }

    /// Its body between the two places `span` behind its head, facet by facet; an end that is `sunk` goes down into the
    /// dark.
    fn cuts(&self, t: &mut Tool, spine: &Spine, span: (f64, f64), sunk: [bool; 2]) {
        let (from, to) = span;
        let cut = 1.32 * self.thick;
        // how deep it is at `d`: 0 over the page, 1 where an end of it is out of sight
        let deep = |d: f64| {
            let end = |sunk: bool, far: f64| {
                if sunk {
                    1.0 - seg(far, 0.0, 1.25 * self.thick)
                } else {
                    0.0
                }
            };
            end(sunk[0], d - from).max(end(sunk[1], to - d))
        };
        // (a rod under its facets: what casts its shadow)
        let inset = |sunk: bool| {
            if sunk {
                (1.2 * self.thick).min(0.45 * (to - from))
            } else {
                0.0
            }
        };
        let (rod0, rod1) = (from + inset(sunk[0]), to - inset(sunk[1]));
        let rod: Vec<P> = (0..=12)
            .map(|i| spine.at(lerp(rod1, rod0, f64::from(i) / 12.0)).0)
            .collect();
        t.taper(&rod, 0.7 * self.wide(rod1), 0.7 * self.wide(rod0), self.skin.lo);
        let ring_at = |i: u32| {
            let d = (f64::from(i) * cut).clamp(from, to);
            let (p, a) = spine.at(d);
            let w = self.wide(d) * (1.0 - 0.3 * deep(d) * deep(d));
            (off(p, a, 0.0, -w), p, off(p, a, 0.0, w), a, d)
        };
        for i in ((from / cut).floor() as u32..(to / cut).ceil() as u32).rev() {
            let (l1, c1, r1, a, d1) = ring_at(i + 1);
            let (l0, c0, r0, _, d0) = ring_at(i);
            let dark = eio(deep(d0).max(deep(d1)));
            let band = i % 3 == 1;
            let side = polar((0.0, 0.0), a - PI / 2.0, 1.0);
            let tone = |lit: f64| mix(self.skin.tone(band, lit), PIT, dark);
            t.slab(&[l1, l0, c0, c1], tone(lit(side))).flat();
            t.slab(&[c1, c0, r0, r1], tone(-lit(side))).flat();
            // a third facet over the joint: its hard corner
            let mid = if band {
                mix(self.skin.band, self.skin.mid, 0.35)
            } else {
                self.skin.mid
            };
            t.slab(&[along(c1, l1, 0.72), c0, along(c1, r1, 0.72)], mix(mid, PIT, dark))
                .flat();
        }
    }

    /// Its hood: a fan of triangles to both sides of the neck, with the spectacles a cobra has on it.
    fn spread(&self, t: &mut Tool, spine: &Spine) {
        // (a big head's hood is not as big as its head)
        let k = self.head.min(0.45 + 0.55 * self.head);
        // how far behind the head, and how wide it is there
        const EDGE: [(f64, f64); 6] = [
            (0.25, 0.34),
            (0.55, 0.92),
            (1.05, 1.24),
            (1.65, 1.08),
            (2.25, 0.62),
            (2.8, 0.3),
        ];
        let at = |d: f64, side: f64| {
            let (p, a) = spine.at(d * k);
            off(p, a, 0.0, side * k)
        };
        for side in [-1.0, 1.0] {
            let bright = lit(polar((0.0, 0.0), spine.at(1.2 * k).1 + side * PI / 2.0, 1.0)) > 0.0;
            let tones = if bright {
                [self.skin.hi, self.skin.mid]
            } else {
                [self.skin.mid, self.skin.lo]
            };
            for (i, w) in EDGE.windows(2).enumerate() {
                let edge = |j: usize| {
                    let (d, wide) = w[j];
                    at(d, side * lerp(0.3, wide, self.hood))
                };
                t.slab(&[at(w[0].0, 0.0), edge(0), edge(1)], tones[i % 2]).flat();
                t.slab(&[at(w[0].0, 0.0), edge(1), at(w[1].0, 0.0)], tones[(i + 1) % 2])
                    .flat();
            }
            if self.hood > 0.5 {
                let c = |d: f64, x: f64| at(d, side * x * self.hood);
                let eye = |r: f64| -> Vec<P> {
                    (0..6)
                        .map(|i| {
                            let an = f64::from(i) * TAU / 6.0;
                            polar(c(1.12, 0.62), an, r * k)
                        })
                        .collect()
                };
                t.slab(
                    &[c(1.35, 0.72), c(1.95, 0.0), c(2.15, 0.0), c(1.5, 0.9)],
                    self.skin.band,
                )
                .flat();
                t.slab(&eye(0.33), self.skin.band)
                    .flat()
                    .slab(&eye(0.2), self.skin.hi)
                    .flat()
                    .slab(&eye(0.1), self.skin.band_lo)
                    .flat();
            }
        }
    }

    /// Its head from above: a cut stone with two eyes under angry brows, its middle at `p`, looking `way`.
    fn face(&self, fx: &mut Fx, p: P, way: f64) {
        let k = self.head;
        let mut t = Tool::new(Place::page(self.h + 0.1));
        let q = |x: f64, y: f64| off(p, way, k * x, k * y);
        if self.tongue > 0.05 {
            let l = 0.85 * self.tongue;
            let mut lick = Tool::new(Place::page(self.h));
            for side in [-1.0, 1.0] {
                lick.taper(
                    &[q(0.6, 0.0), q(0.75 + 0.6 * l, 0.0), q(0.75 + l, side * 0.22)],
                    0.075 * k,
                    0.04 * k,
                    MOUTH,
                )
                .flat();
            }
            fx.tool(lick);
        }
        t.slab(
            &[
                q(0.8, 0.0),
                q(0.62, 0.2),
                q(0.0, 0.54),
                q(-0.45, 0.42),
                q(-0.62, 0.0),
                q(-0.45, -0.42),
                q(0.0, -0.54),
                q(0.62, -0.2),
            ],
            self.skin.mid,
        );
        for side in [-1.0, 1.0] {
            let bright = lit(polar((0.0, 0.0), way + side * PI / 2.0, 1.0)) > 0.0;
            let (front, back) = if bright {
                (self.skin.hi, self.skin.mid)
            } else {
                (self.skin.lo, mix(self.skin.lo, self.skin.band, 0.45))
            };
            t.slab(
                &[q(0.8, 0.0), q(0.62, side * 0.2), q(0.0, side * 0.54), q(0.1, 0.0)],
                front,
            )
            .flat();
            t.slab(
                &[q(0.1, 0.0), q(0.0, side * 0.54), q(-0.45, side * 0.42), q(-0.62, 0.0)],
                back,
            )
            .flat();
        }
        // the stone's table on top
        t.slab(
            &[q(0.52, 0.0), q(0.1, 0.17), q(-0.3, 0.0), q(0.1, -0.17)],
            mix(self.skin.mid, self.skin.hi, 0.6),
        )
        .flat();
        for side in [-1.0, 1.0] {
            let e = |x: f64, y: f64| q(x, side * y);
            t.slab(&[e(0.42, 0.2), e(0.36, 0.42), e(0.02, 0.5), e(0.04, 0.24)], INK)
                .flat();
            t.slab(
                &[e(0.36, 0.25), e(0.32, 0.38), e(0.09, 0.43), e(0.12, 0.3)],
                self.skin.eye,
            )
            .flat();
        }
        if self.crown > 0.0 {
            // seen from above: its points stand out round the gold, a cushion inside
            let c = q(CROWN, 0.0);
            let k = k * self.crown;
            let points: Vec<P> = (0..16)
                .map(|i| {
                    polar(
                        c,
                        way + f64::from(i) * TAU / 16.0,
                        k * if i % 2 == 0 { 0.5 } else { 0.35 },
                    )
                })
                .collect();
            t.slab(&points, KING.band_lo).slab(&points, KING.band).flat();
            t.oval(c, 0.34 * k, 0.34 * k, hex(0xffe28a))
                .flat()
                .oval(c, 0.25 * k, 0.25 * k, hex(0x5a3a8c))
                .flat();
            for i in 0..8 {
                t.dot(polar(c, way + f64::from(i) * TAU / 8.0, 0.44 * k), 0.05 * k, ICE.hi)
                    .flat();
            }
            t.oval(c, 0.08 * k, 0.08 * k, hex(0xffe28a)).flat();
        }
        if self.shock > 0.05 {
            for side in [-1.0, 1.0] {
                let r = lerp(0.1, 0.36, self.shock) * k;
                let c = q(0.24, side * 0.42);
                t.oval(c, r + 0.06, r + 0.06, INK)
                    .flat()
                    .oval(c, r, r, WHITE)
                    .flat()
                    .oval(polar(c, way, 0.35 * r), 0.36 * r, 0.36 * r, INK)
                    .flat();
            }
        }
        if self.glasses {
            t.taper(&[q(0.34, -0.2), q(0.34, 0.2)], 0.07 * k, 0.07 * k, RIMS).flat();
            for side in [-1.0, 1.0] {
                lens(&mut t, q(0.24, side * 0.4), 0.34 * k, self.skin.eye);
            }
        }
        fx.tool(t);
    }

    /// Its head from the side, its jaws apart: the hinge at `p`, looking `way`.
    fn gape(&self, fx: &mut Fx, p: P, way: f64) {
        let k = 1.12 * self.head;
        let place = Place::along(up(p, self.h + 0.1), way).scaled(k, k);
        let turned = |q: P, a: f64| {
            let (x, y) = (q.0 + 0.3, q.1);
            (x * cos(a) - y * sin(a) - 0.3, x * sin(a) + y * cos(a))
        };
        let (above, below) = (0.62 * self.jaw, -0.72 * self.jaw);
        let u = |x: f64, y: f64| turned((x, y), above);
        let d = |x: f64, y: f64| turned((x, y), below);
        let mut t = Tool::new(place);
        // the tongue and the inside of the mouth
        t.slab(
            &[(-0.3, 0.0), u(0.86, 0.02), u(0.3, 0.1), d(0.3, -0.1), d(0.76, -0.02)],
            MOUTH,
        )
        .slab(&[(-0.3, 0.0), u(0.35, 0.04), d(0.35, -0.04)], THROAT)
        .flat();
        // the lower jaw with its small teeth
        t.slab(
            &[
                d(-0.52, 0.06),
                d(-0.2, 0.0),
                d(0.78, 0.02),
                d(0.88, -0.12),
                d(0.3, -0.34),
                d(-0.45, -0.3),
            ],
            self.skin.mid,
        )
        .slab(
            &[d(-0.45, -0.3), d(0.3, -0.34), d(0.88, -0.12), d(0.2, -0.16)],
            self.skin.lo,
        )
        .flat();
        t.slab(&[d(0.62, 0.0), d(0.72, 0.22), d(0.77, 0.0)], FANG);
        // the fangs
        for (x, long) in [(0.74, 0.62), (0.46, 0.42)] {
            t.slab(&[u(x + 0.09, 0.04), u(x - 0.12, 0.04), u(x - 0.1, -long)], FANG);
        }
        // the skull: three facets, an eye under its brow
        t.slab(
            &[
                u(-0.62, 0.0),
                u(-0.56, 0.44),
                u(-0.12, 0.62),
                u(0.4, 0.54),
                u(0.92, 0.3),
                u(1.04, 0.1),
                u(0.92, 0.0),
                u(-0.3, -0.03),
            ],
            self.skin.mid,
        )
        .slab(
            &[u(-0.56, 0.44), u(-0.12, 0.62), u(0.4, 0.54), u(0.05, 0.3)],
            self.skin.hi,
        )
        .flat()
        .slab(&[u(0.4, 0.54), u(0.92, 0.3), u(0.5, 0.24)], self.skin.hi)
        .flat()
        .slab(
            &[u(-0.62, 0.0), u(-0.56, 0.44), u(0.05, 0.3), u(-0.3, -0.03)],
            self.skin.lo,
        )
        .flat()
        .slab(&[u(0.02, 0.5), u(0.5, 0.36), u(0.4, 0.14), u(0.08, 0.18)], INK)
        .flat()
        .slab(
            &[u(0.08, 0.38), u(0.4, 0.29), u(0.34, 0.2), u(0.14, 0.22)],
            self.skin.eye,
        )
        .flat();
        if self.shock > 0.05 {
            // its eye starts out of its head
            let c = u(0.22 + 0.1 * self.shock, 0.4 + 0.12 * self.shock);
            let r = lerp(0.16, 0.36, self.shock);
            t.oval(c, r + 0.05, r + 0.05, INK)
                .flat()
                .oval(c, r, r, WHITE)
                .flat()
                .oval((c.0 + 0.3 * r, c.1), 0.34 * r, 0.34 * r, INK)
                .flat();
        }
        if self.glasses {
            let c = u(0.28, 0.32);
            t.taper(&[u(-0.5, 0.36), c], 0.06, 0.06, RIMS).flat();
            lens(&mut t, c, 0.32, self.skin.eye);
        }
        fx.tool(t);
    }
}

/// The rims of its spectacles.
const RIMS: Col = hex(0x2a1c30);

/// One round glass of its spectacles at `c`, `r` out, the eye big behind it.
fn lens(t: &mut Tool, c: P, r: f64, eye: Col) {
    t.oval(c, r, r, RIMS)
        .flat()
        .oval(c, 0.76 * r, 0.76 * r, WHITE)
        .flat()
        .oval(c, 0.42 * r, 0.42 * r, eye)
        .flat()
        .oval(c, 0.2 * r, 0.2 * r, INK)
        .flat();
}

/// A line a snake runs along, measured from its start.
struct Track(Spine);

impl Track {
    fn new(mut pts: Vec<P>) -> Track {
        pts.reverse();
        Track(Spine::new(&pts))
    }

    fn long(&self) -> f64 {
        self.0.long()
    }

    /// The line from `a` to `b` along it.
    fn piece(&self, a: f64, b: f64) -> Vec<P> {
        let n = ((b - a) / 0.3).ceil().clamp(2.0, 90.0) as u32;
        (0..=n)
            .map(|i| self.0.at(lerp(a, b, f64::from(i) / f64::from(n))).0)
            .collect()
    }
}

/// Slim at a tail's tip, soon full.
fn dent(u: f64) -> f64 {
    1.0 - (1.0 - u) * (1.0 - u)
}

/// Where a thing thrown from `from` toward `way` is after `age`: `speed` over the page, the air slowing it, `rise` up at
/// first; it falls, hops once and lies. With it, whether it lies.
fn toss(from: P3, way: f64, speed: f64, rise: f64, age: f64) -> (P3, bool) {
    const G: f64 = 24.0;
    let h0 = from.2;
    let land = (rise + (rise * rise + 2.0 * G * h0).sqrt()) / G;
    let hop = 0.28 * (G * land - rise);
    let again = 2.0 * hop / G;
    let out = |t: f64| speed * (1.0 - bf_exp(-3.2 * t)) / 3.2;
    let (h, far) = if age < land {
        (h0 + rise * age - G * age * age / 2.0, out(age))
    } else {
        let b = (age - land).min(again);
        (hop * b - G * b * b / 2.0, out(land) + 0.5 * (out(land + b) - out(land)))
    };
    (up(polar((from.0, from.1), way, far), h.max(0.06)), age >= land + again)
}

/// e to the `x`, by a series that is the same on every machine: for a throw's drag, `x` between -8 and 0.
fn bf_exp(x: f64) -> f64 {
    let y = 1.0 + x / 64.0;
    let mut v = y.max(0.0);
    for _ in 0..6 {
        v *= v;
    }
    v
}

/// A splinter of a snake: a cut triangle, `r` big, in the two tones `cols`, turned by `turn`, tumbling by `tilt`.
fn splinter(fx: &mut Fx, at: P3, r: f64, turn: f64, tilt: f64, cols: [Col; 2], seed: u64) {
    let q = |i: u64, k: f64| {
        polar(
            (0.0, 0.0),
            (i as f64 + 0.5 * rnd(seed, i)) * TAU / 3.0,
            r * k * (0.75 + 0.5 * rnd(seed, 5 + i)),
        )
    };
    let c = (0.12 * r * rnd2(seed, 9), 0.12 * r * rnd2(seed, 10));
    let mut t = Tool::new(Place::facing(at, turn).scaled(1.0, tilt));
    t.slab(&[q(0, 1.0), q(1, 1.0), q(2, 1.0)], cols[1])
        .slab(&[q(0, 1.0), q(1, 1.0), c], cols[0])
        .flat();
    fx.tool(t);
}

/// A snake breaking up from its head back, `age` seconds after its bite, `run` balls of it a second: the splinters of
/// what has gone lie glinting on the page, what is left is still a snake. They leave the ball at `clear` in sight.
fn shatter(fx: &mut Fx, sn: &Snake, line: &[P], age: f64, run: f64, clear: P, seed: u64) {
    let spine = Spine::new(line);
    let long = spine.long();
    let gone = age * run;
    sn.draw(fx, line, gone.max(1e-3));
    let step = 0.36;
    for i in 0..((gone.min(long) / step).ceil() as u64) {
        let d = i as f64 * step;
        let own = age - d / run;
        let ends = 1.1 + 0.5 * rnd(seed, i);
        if own <= 0.0 || own > ends {
            continue;
        }
        let (p, a) = spine.at(d);
        for side in [-1.0, 1.0] {
            let one = seed + 7 * i + if side > 0.0 { 3 } else { 0 };
            let band = (d / (1.32 * sn.thick)) as u64 % 3 == 1;
            let way = a + side * (1.1 + 0.9 * rnd2(one, 1));
            let (at, lies) = toss(
                up(off(p, a, 0.0, side * 0.3), sn.h),
                way,
                3.0 + 4.0 * rnd(one, 2),
                3.5 + 4.5 * rnd(one, 3),
                own,
            );
            // (a ball is not hidden by what flies about it: that goes under it)
            let at = if dist((at.0, at.1), clear) < 1.35 {
                (at.0, at.1, at.2.min(MID - 0.2))
            } else {
                at
            };
            let spin = if lies { 0.0 } else { own };
            let tilt = if lies {
                0.85
            } else {
                0.35 + 0.6 * cos(17.0 * own + one as f64).abs()
            };
            // (one that lies catches the lamp now and then)
            let glint = if lies && (sin(5.0 * own + one as f64) > 0.75) {
                0.8
            } else {
                0.0
            };
            let cols = if band {
                [sn.skin.band, sn.skin.band_lo]
            } else {
                [sn.skin.hi, sn.skin.lo]
            };
            let r = (0.3 + 0.2 * rnd(one, 4)) * (1.0 - ei(seg(own, ends - 0.25, ends)));
            splinter(
                fx,
                at,
                r,
                9.0 * rnd2(one, 6) * (spin + 0.4),
                tilt,
                cols.map(|c| mix(c, WHITE, glint)),
                one,
            );
        }
    }
}

// ---- its basket

/// The back of a wicker basket round `c`, `k` its size, and the dark in it: what stands in it is drawn after this, then
/// [`wall`].
fn basket(fx: &mut Fx, c: P, k: f64) {
    let mut t = Tool::new(Place::facing(up(c, LOW - 0.1), 0.0).scaled(k, k));
    t.oval((0.0, 0.0), 1.3, 0.9, WICKER)
        .oval((0.0, -0.02), 1.02, 0.66, WICKER_LO)
        .flat()
        .oval((0.0, -0.06), 0.94, 0.58, hex(0x24140f))
        .flat();
    // the rim's plait
    for i in 0..14 {
        let an = f64::from(i) * TAU / 14.0;
        let p = |r: f64, a: f64| (1.3 * r * cos(an + a), 0.9 * r * sin(an + a));
        t.slab(
            &[p(0.98, 0.0), p(0.98, 0.2), p(0.82, 0.3), p(0.82, 0.1)],
            if i % 2 == 0 { WICKER_HI } else { WICKER_LO },
        )
        .flat();
    }
    fx.tool(t);
}

/// The basket's front: its rim and its woven wall.
fn wall(fx: &mut Fx, c: P, k: f64) {
    let mut t = Tool::new(Place::facing(up(c, LOW), 0.0).scaled(k, k));
    let arc = |r: f64, y: f64, n: i32| -> Vec<P> {
        (0..=n)
            .map(|i| {
                let an = PI + PI * f64::from(i) / f64::from(n);
                (1.3 * r * cos(an), 0.9 * r * sin(an) + y)
            })
            .collect()
    };
    let ring = |r: f64, y0: f64, y1: f64, n: i32| -> Vec<P> {
        let mut pts = arc(r, y0, n);
        pts.extend(arc(r * 0.94, y1, n).into_iter().rev());
        pts
    };
    t.slab(&ring(1.0, 0.0, -0.72, 14), WICKER);
    // woven: bright and dark turn about, row by row
    for row in 0..3 {
        let (y0, y1) = (-0.1 - 0.21 * f64::from(row), -0.27 - 0.21 * f64::from(row));
        for i in 0..9 {
            let an = |j: f64| PI + PI * (f64::from(i) + j) / 9.0;
            let p = |j: f64, y: f64| (1.28 * cos(an(j)) * (1.0 + 0.08 * y), 0.88 * sin(an(j)) + y);
            let col = if (i + row) % 2 == 0 { WICKER_HI } else { WICKER_LO };
            t.slab(&[p(0.06, y0), p(0.94, y0), p(0.94, y1), p(0.06, y1)], col)
                .flat();
        }
    }
    // the front of its rim
    let mut rim = arc(1.0, 0.0, 14);
    rim.extend(arc(0.76, 0.0, 14).into_iter().rev());
    t.slab(&rim, WICKER_HI);
    fx.tool(t);
}

/// Its lid with the knob, tilted by `tilt`.
fn lid(fx: &mut Fx, at: P3, turn: f64, tilt: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, turn).scaled(k, k * tilt));
    t.oval((0.0, 0.0), 1.24, 0.9, WICKER)
        .oval((0.0, 0.0), 0.9, 0.64, WICKER_LO)
        .flat()
        .oval((0.0, 0.03), 0.78, 0.54, WICKER_HI)
        .flat()
        .oval((0.0, 0.05), 0.46, 0.3, WICKER_LO)
        .flat()
        .dot((0.0, 0.1), 0.2, WICKER_HI);
    fx.tool(t);
}

/// The line half way between two, `k` of the way to the second: both have as many points.
fn blend(a: &[P], b: &[P], k: f64) -> Vec<P> {
    a.iter().zip(b).map(|(&p, &q)| along(p, q, k)).collect()
}

// ---- Crystal cobra: out of its basket, over the page, up, and it bites

/// How many points a snake's line has.
const N: usize = 30;
/// How far before the rim it bites with the hinge of its jaws, and how long the bite holds before it breaks, seconds.
const REACH: f64 = 0.62;
const HELD: f64 = 0.05;

fn crystal_cobra(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let seed = s.seed;
    // it plays: swaying on the beats
    let playing = eo(s.on(-4.0, -3.7)) * (1.0 - eio(s.on(-0.6, 0.0)));
    let sway = sin(PI * s.b);
    fx.pose(
        s.who,
        Pose {
            off: (0.1 * sway * playing, 0.0),
            roll: 9.0 * sway * playing,
            ..Pose::REST
        },
    );
    // the basket stands ahead of it; further off where the way leads down the screen, so that the cobra that rises out
    // of it stands clear of the shooter
    let down = sin(shot.at(0.2).1).max(0.0);
    let far = (1.45 + 1.1 * down).min(0.3 * shot.len);
    let c = shot.at(far / shot.len.max(0.1)).0;
    let c = (c.0, c.1 + 0.2);
    let gone = ei(s.on(2.2, 2.9));
    let drop = s.since(-3.75);
    let k = 1.0 - gone;
    // the basket comes down, thump, and its lid pops off
    let h = 7.0 * (1.0 - ei(s.on(-4.0, -3.75)));
    let squash = 0.16 * ring(drop, 4.0, 0.3);
    let base = (c.0, c.1 - 0.5 * h);
    let k_b = k * (1.0 + 0.06 * h);
    let body = cobra_line(s, shot, far, c);
    if k_b > 0.05 {
        basket(fx, base, k_b * (1.0 + squash));
    }
    // (it leaves over the rim at the back, and over the front one where the way leads down the screen)
    let front = down > 0.3 && s.b > -2.95;
    if k_b > 0.05 && front {
        wall(fx, base, k_b * (1.0 + squash));
    }
    if s.age < HELD
        && let Some((line, sn)) = &body
    {
        sn.draw(fx, line, 0.0);
    }
    if k_b > 0.05 && !front {
        wall(fx, base, k_b * (1.0 + squash));
    }
    fx.dust(c, 1.7, seg(drop, 0.0, 0.5), seed + 2);
    // the lid flies off; or the cobra comes out with it for a hat, and throws it off to bite
    let hat = gag(s) == 1;
    let flies = s.since(if hat { -0.98 } else { -3.4 });
    let (head, looks) = match body.as_ref().map(|(line, _)| line.as_slice()) {
        Some([.., p, q]) => (*q, angle(*p, *q)),
        _ => (c, 0.0),
    };
    if s.b < -3.4 {
        lid(fx, up((base.0, base.1 - 0.12), LOW + 0.2), 0.0, 1.0, k_b);
    } else if flies < 0.0 {
        let hop = bump(seg(s.b.rem_euclid(1.0), 0.0, 0.3));
        let (shrunk, at) = (lerp(1.0, 0.5, eo(s.on(-3.4, -3.0))), off(head, looks, -0.42, 0.0));
        lid(fx, up((at.0, at.1 - 0.12 * hop), MID - 0.1), 0.16 * sway, 0.92, shrunk);
    } else {
        let (from, size) = if hat { (head, 0.5) } else { (c, 1.0) };
        let side = PI / 2.0 + 0.35 * s.dir() + if hat { PI } else { 0.0 };
        let (at, lies) = toss(up(from, 1.4), side, 9.5, 7.0, flies);
        let tilt = if lies { 0.9 } else { cos(11.0 * flies).abs().max(0.2) };
        lid(fx, at, if lies { 0.35 } else { 6.0 * flies }, tilt, k * size);
    }
    if s.age >= HELD
        && let Some((line, sn)) = &body
    {
        shatter(fx, sn, line, s.age - HELD, 17.0, s.to, seed);
        bitten(fx, s);
    }
}

/// The cobra now: its line from the tail to the head, and how it is.
fn cobra_line<'a>(s: &Strike, shot: &Shot, far: f64, c: P) -> Option<(Vec<P>, Snake<'a>)> {
    let out = pop(s.on(-3.45, -3.15));
    if out <= 0.02 {
        return None;
    }
    let len = shot.len.max(0.1);
    let stop = (len - 2.9).max(far + 0.4);
    // up out of the basket, looking about it, its neck a question mark
    let look = s.dir() * (0.7 + 0.5 * sin(2.0 * PI * (s.b + 3.2)));
    let risen = smooth(
        &[
            (c.0, c.1 + 0.2),
            (c.0 - 0.16 * s.dir(), c.1 - 0.75 * out),
            (c.0 + 0.05 * s.dir(), c.1 - 1.45 * out),
            (c.0 + look * out, c.1 - 1.75 * out),
        ],
        10,
    );
    let risen: Vec<P> = (0..N).map(|i| risen[(i * (risen.len() - 1)) / (N - 1)]).collect();
    // over the page: a push on every beat
    let push = |b0: f64| eo(s.on(b0, b0 + 0.95));
    let mut head = far + 0.5 * (stop - far) * (push(-3.0) + push(-2.0));
    // it draws back, and lunges
    let back = eo(s.on(-0.95, -0.5));
    let lunge = ei(s.on(-0.3, 0.0));
    head += -0.45 * back + lunge * (len - REACH + 0.45 - stop);
    let long = 5.2;
    let lies: Vec<P> = (0..N)
        .map(|i| {
            let d = long * (1.0 - i as f64 / (N - 1) as f64);
            let on = head - d;
            if on <= far {
                return (c.0, c.1 + 0.1);
            }
            let (p, a) = shot.at(on / len);
            // (the neck runs straight into its open hood)
            let neck = lerp(1.0, seg(d, 0.8, 3.0), back);
            let env = seg(on - far, 0.0, 0.9) * seg(len - on, 0.4, 2.0) * (1.0 - 0.75 * lunge) * neck;
            off(p, a, 0.0, (0.46 + 0.16 * back) * sin(2.5 * on + 0.8) * env)
        })
        .collect();
    let over = eio(s.on(-3.05, -2.7));
    let hood = 0.25 * out * (1.0 - over) + pop(s.on(-1.0, -0.72));
    let lick = |b0: f64| bump(s.on(b0, b0 + 0.34));
    Some((
        blend(&risen, &lies, over),
        Snake {
            skin: &ICE,
            thick: 0.33,
            long,
            head: 0.95 + 0.3 * eo(s.on(-1.0, -0.72)),
            hood: hood.min(1.05),
            jaw: pop(s.on(-0.34, -0.14)) * (1.0 - 0.45 * ei(s.on(-0.06, 0.0))),
            tongue: lick(-3.15) + lick(-2.2) + lick(-1.3) + lick(-0.7),
            nod: 0.0,
            h: if s.b < -0.36 { LOW + 0.3 } else { MID + 0.3 },
            glasses: gag(s) == 2,
            shock: 0.0,
            lump: None,
            crown: 0.0,
        },
    ))
}

/// Which of three cobras comes out this time: a plain one, one with the lid for a hat, one with spectacles.
fn gag(s: &Strike) -> u32 {
    (3.0 * rnd(s.seed, 77)) as u32
}

/// The two holes its fangs leave in the ball's glass, for a second.
fn bitten(fx: &mut Fx, s: &Strike) {
    for b in s.blows.iter().filter(|b| b.landed() && !b.shielded) {
        let a = 1.0 - seg(b.age, 0.9, 1.3);
        // (a later blow of the bar may pop it: the holes go with the glass)
        let gone = s.blows.iter().any(|x| x.ball == b.ball && x.popped && x.landed());
        if gone || a <= 0.0 || b.age < 0.1 {
            continue;
        }
        let j = bf_picture::page::strike::jolt(b, 1.0);
        let c = (b.at.0 + j.off.0, b.at.1 + j.off.1);
        let mut t = Tool::new(Place::page(MID));
        for side in [-0.24, 0.24] {
            let p = off(c, b.way, -0.66, side);
            t.slab(
                &[
                    polar(p, 0.0, 0.11 * a),
                    polar(p, 1.6, 0.11 * a),
                    polar(p, 3.2, 0.11 * a),
                    polar(p, 4.7, 0.11 * a),
                ],
                INK,
            )
            .flat();
        }
        fx.tool(t);
    }
}

// ---- FLUTTER TONGUE: the flute is a blowpipe, and its darts are alive

/// How long its darts are at most.
const DART: f64 = 3.7;
/// When the second one leaves and when it has the first by the tail, beats from the one.
const SECOND: (f64, f64) = (0.2, 0.6);

fn flutter_tongue(fx: &mut Fx, s: &Strike) {
    let Some(first) = s.shots.first() else { return };
    fx.no_ring();
    let (touch, way) = first.at(1.0);
    let far = dist(s.me, touch);
    // a blowpipe shoots flat: a bend no bigger than it must be to come in the way its path does
    let over = off(touch, way, -0.5 * far, 0.0);
    let aim = angle(s.me, over);
    // (near by, the pipe and its darts are shorter: both snakes must have room between it and the ball)
    let long = (0.44 * far).clamp(2.4, 3.9);
    let dart_long = (0.48 * far).clamp(2.2, DART);
    let muzzle = polar(s.me, aim, long);
    let track = |to: P, way: f64| {
        let mut pts = vec![s.me, polar(s.me, aim, 0.5 * long)];
        let far = dist(muzzle, to);
        pts.extend(curve(muzzle, off(to, way, -0.5 * far, 0.0), to, 20));
        Track::new(pts)
    };
    if s.b < 0.0 {
        board(fx, s);
    }
    let way1 = track(touch, way);
    let end = way1.long() - REACH;
    let dart = |head: f64, jaw: f64| Snake {
        skin: &ICE,
        thick: 0.3,
        long: head,
        head: 1.05,
        hood: 0.0,
        jaw,
        tongue: 0.0,
        nod: 0.0,
        h: MID + 0.3,
        glasses: false,
        shock: 0.0,
        lump: None,
        crown: 0.0,
    };
    // the first: it looks out of the pipe, left and right, and is drawn in again with a gulp; then it is shot
    let same = s.shots.get(1).is_some_and(|b| dist(b.at(1.0).0, touch) < 1.2);
    let bitten_at = s.since(if same { SECOND.1 } else { 9.0 });
    if s.b < -3.6 {
        // (still in the pipe, and the pipe in its shooter)
    } else if s.b < -0.85 {
        let out = eio(s.on(-3.55, -3.2)) - 1.5 * ei(s.on(-1.95, -1.72));
        if out > -1.0 {
            let head = long - 0.35 + 1.15 * out;
            let look = 0.8 * sin(PI * (s.b + 3.0)) * eo(s.on(-3.2, -3.0)) * (1.0 - s.on(-2.1, -1.9));
            let licks = bump(s.on(-3.0, -2.7)) + bump(s.on(-2.5, -2.2));
            let sn = Snake {
                tongue: licks,
                nod: look,
                hood: 0.2 * out.max(0.0),
                ..dart(dart_long, 0.0)
            };
            sn.draw(fx, &way1.piece(0.0, head), 0.0);
        }
    } else if s.age < 0.0 {
        let u = s.on(-0.85, 0.0);
        let head = lerp(long - 0.3, end, u);
        let line = flutter(way1.piece((head - dart_long).max(0.0), head), 0.1, s.t);
        fx.streaks(up(line[0], MID), aim, 3.0, 0.5, WHITE, 0.9);
        dart(dart_long, 0.75 - 0.25 * ei(seg(u, 0.85, 1.0))).draw(fx, &line, 0.0);
    } else {
        let ends = s.since(if same { 1.0 } else { 0.35 }) - HELD;
        // it quivers in the ball like an arrow; bitten in the tail, it stares, and bites down
        let pull = 0.5 * eo(seg(bitten_at, 0.0, 0.12)) * (1.0 - ei(seg(ends, -0.1, 0.0)));
        let yelp = seg(bitten_at, 0.0, 0.06);
        let quiver = 0.62 * ring(s.age, 8.0, 0.55);
        let line: Vec<P> = (0..N)
            .map(|i| {
                let d = 1.0 - i as f64 / (N - 1) as f64;
                let (p, a) = way1.0.at(end - d * (dart_long + pull));
                off(p, a, 0.0, quiver * d * d)
            })
            .collect();
        let to_bite = seg(s.b, SECOND.1 + 0.06, 1.0);
        let sn = Snake {
            shock: yelp,
            lump: (same && s.b > SECOND.1 && s.b < 1.0).then_some((dart_long + 0.6) * (1.0 - to_bite) - 0.4),
            ..dart(dart_long + pull, 0.5 + 0.5 * bump(seg(s.b, 0.8, 1.0)))
        };
        if ends < 0.0 {
            sn.draw(fx, &line, 0.0);
        } else {
            shatter(fx, &sn, &line, ends, 17.0, s.to, s.seed);
        }
    }
    // the second flies into the first one's tail; into the ball by itself, if it goes elsewhere
    if let Some(second) = s.shots.get(1) {
        let (to, way) = second.at(1.0);
        let way2 = track(to, way);
        let (end2, lands) = if same {
            (end - dart_long - 0.5 + 0.3, SECOND.1)
        } else {
            (way2.long() - REACH, 1.0)
        };
        let ends = s.since(1.0) - HELD;
        if s.b >= SECOND.0 && s.b < lands {
            let head = lerp(long - 0.3, end2, s.on(SECOND.0, lands));
            let line = flutter(way2.piece((head - dart_long).max(0.0), head), 0.1, s.t);
            fx.streaks(up(line[0], MID), aim, 3.0, 0.5, WHITE, 0.9);
            dart(dart_long, 0.95).draw(fx, &line, 0.0);
        } else if s.b >= lands {
            let line = way2.piece((end2 - dart_long).max(0.0), end2);
            let line = flutter(line, 0.25 * (1.0 - seg(s.since(lands), 0.0, 0.3)), s.t);
            let sn = dart(dart_long, 0.42);
            if ends < 0.0 {
                sn.draw(fx, &line, 0.0);
            } else {
                shatter(fx, &sn, &line, ends, 17.0, s.to, s.seed + 900);
            }
        }
    }
    blowpipe(fx, s, aim, long);
    if s.b >= 0.0 {
        bitten(fx, s);
    }
}

/// The line `line` (tail first) shivering, more toward its tail.
fn flutter(line: Vec<P>, wide: f64, t: f64) -> Vec<P> {
    let n = line.len().max(2) - 1;
    let way = angle(line[0], line[n]);
    (line.iter().enumerate())
        .map(|(i, &p)| {
            let d = 1.0 - i as f64 / n as f64;
            off(p, way, 0.0, wide * (0.3 + d) * sin(9.0 * d - 40.0 * t))
        })
        .collect()
}

/// The flute held at the lips like a blowpipe, `long` balls out toward `aim`; its shooter breathes in, holds it, and
/// spits.
fn blowpipe(fx: &mut Fx, s: &Strike, aim: f64, long: f64) {
    let two = s.shots.len() > 1;
    // (spent, it slides back into its shooter, and what still hangs out of it is seen whole)
    let out = pop(s.on(-4.0, -3.6)) * (1.0 - eio(s.on(0.62, 0.95)));
    let spits = [-0.85, if two { SECOND.0 } else { 9.0 }].map(|b| s.since(b));
    let kick = spits.map(|age| fade(age, 0.28)).into_iter().fold(0.0, f64::max);
    // a long breath, and a short one
    let full = eio(s.on(-2.0, -1.1)) * (1.0 - eo(s.on(-0.9, -0.75)))
        + f64::from(two) * eo(s.on(-0.3, 0.15)) * (1.0 - eo(s.on(0.18, 0.3)));
    let held = s.on(-1.3, -0.95) * (1.0 - s.on(-0.9, -0.85));
    if out > 0.04 {
        let from = polar(s.me, aim, -0.35 * kick + 0.05 * held * sin(s.t * 70.0));
        let mut t = Tool::new(Place::along(up(from, MID + 0.5), aim));
        let r = 0.36;
        // (what has slid into the ball is not there: `x` from its middle, or nothing)
        let end = long * out;
        let on = |x: f64| Some(x - long + end).filter(|x| *x > 0.45);
        t.rod((0.3, 0.0), (end.max(0.31), 0.0), r, SILVER).metal();
        for x in [0.36, 0.84].into_iter().filter_map(|k| on(k * long)) {
            t.bar(x - 0.12, -r - 0.06, x + 0.12, r + 0.06, SILVER_HI).metal();
        }
        t.oval((end, 0.0), 0.15, r + 0.05, SILVER_HI)
            .oval((end + 0.02, 0.0), 0.1, r - 0.06, hex(0x1b1a2c))
            .flat();
        // the lip plate, and its keys on their rod
        if let Some(x) = on(1.18) {
            t.oval((x, 0.26), 0.36, 0.17, SILVER_HI)
                .oval((x, 0.28), 0.14, 0.06, hex(0x1b1a2c))
                .flat();
        }
        let n = 5;
        if let Some(x) = on(0.8 * long) {
            t.rod((on(0.44 * long).unwrap_or(0.45), 0.4), (x, 0.4), 0.06, SILVER_LO);
        }
        for i in 0..n {
            let Some(x) = on(lerp(0.46, 0.78, f64::from(i) / f64::from(n - 1)) * long) else {
                continue;
            };
            let flap = 0.12 * (kick * sin(s.t * 60.0 + f64::from(i))).max(0.0);
            t.oval((x, 0.24 + flap), 0.19, 0.17, SILVER_LO)
                .oval((x, 0.27 + flap), 0.13, 0.11, WHITE)
                .flat();
        }
        fx.tool(t);
    }
    let muzzle = polar(s.me, aim, long + 0.2);
    // the air it draws in
    let gulp = bump(s.on(-2.05, -1.2));
    for i in 0..8u64 {
        let own = (s.t * 2.6 + i as f64 / 8.0).fract();
        let an = aim + 1.1 * rnd2(s.seed, 60 + i);
        let (r0, r1) = (3.0 * (1.0 - own), 3.0 * (1.0 - own) + 1.1);
        fx.trail(
            MID + 0.6,
            &[polar(muzzle, an, r1), polar(muzzle, an, r0)],
            0.2,
            WHITE,
            0.9 * bump(own) * gulp,
        );
    }
    for (i, age) in spits.into_iter().enumerate() {
        fx.blast(up(muzzle, MID + 0.2), aim, 2.6, 0.55, ICE.mid, age / 0.35, 3);
        for j in 0..4u64 {
            let u = seg(age, 0.015 * j as f64, 0.5);
            let p = off(
                muzzle,
                aim,
                0.2 + 1.5 * eo(u) * rnd(s.seed, j),
                0.8 * rnd2(s.seed, 8 + j + i as u64) * eo(u),
            );
            if u > 0.0 {
                fx.puff(up(p, MID), 0.5, WHITE, u, s.seed + j);
            }
        }
    }
    fx.pose(
        s.who,
        Pose {
            size: 1.0 + 0.26 * full,
            off: polar((0.0, 0.0), aim, -0.3 * kick - 0.12 * held),
            squash: -0.24 * kick,
            way: aim,
            ..Pose::REST
        },
    );
}

/// The dartboard round the one it aims at, printed ring by ring; it stays.
fn board(fx: &mut Fx, s: &Strike) {
    let c = s.aim.unwrap_or(s.to);
    if !fx.seen(c, 3.6) {
        return;
    }
    let old = lerp(1.0, 0.5, s.on(3.0, 6.0));
    let mut pen = fx.paper();
    for (i, (r, col)) in [(3.3, ICE.band), (2.55, hex(0xf6f3ea)), (1.85, ICE.mid)]
        .into_iter()
        .enumerate()
    {
        let on = pop(s.on(-4.0 + 0.5 * i as f64, -3.75 + 0.5 * i as f64));
        if on > 0.05 {
            pen.disc(c, r * on + 0.06, INK, 0.9 * old)
                .disc(c, r * on, col, 0.92 * old);
        }
    }
    let on = eo(s.on(-2.6, -2.2));
    for i in 0..4 {
        let an = f64::from(i) * PI / 2.0 + PI / 4.0;
        pen.line(
            polar(c, an, 1.2),
            polar(c, an, 1.2 + 2.0 * on),
            0.09,
            INK,
            0.85 * old * on,
        );
    }
}

// ---- SNAKE DANCE: two cobras that dance into clefs

/// A treble clef from the hook at its foot to its curl, which goes round the origin; y up, balls. A ball sits in the
/// curl, and the last point is where a head comes from that bites it from above.
const TREBLE: [P; 22] = [
    (-0.75, -2.35),
    (-0.85, -2.95),
    (-0.25, -3.45),
    (0.45, -3.1),
    (0.55, -2.3),
    (0.36, -1.2),
    (0.1, 0.0),
    (-0.12, 1.2),
    (-0.22, 2.3),
    (-0.1, 3.3),
    (0.45, 3.95),
    (1.05, 3.45),
    (0.8, 2.6),
    (-0.12, 1.95),
    (-1.15, 1.2),
    (-1.72, 0.1),
    (-1.45, -1.1),
    (-0.4, -1.75),
    (0.8, -1.6),
    (1.65, -0.65),
    (1.75, 0.6),
    (1.1, 1.3),
];
/// A bass clef from its foot to its dot, as large.
const BASS: [P; 11] = [
    (-1.5, -2.4),
    (-0.4, -1.75),
    (0.75, -0.6),
    (1.3, 0.8),
    (1.05, 2.0),
    (0.05, 2.6),
    (-1.0, 2.2),
    (-1.35, 1.2),
    (-0.85, 0.5),
    (-0.2, 0.75),
    (-0.3, 1.4),
];
/// How many points a dancer's line has.
const M: usize = 72;
/// How much longer they are than they show: so their tails end thick enough for a clef's foot.
const STUMP: f64 = 1.16;
/// Where the dancers stand, balls beside their charmer.
const BESIDE: f64 = 3.3;

/// The clef `shape` set down round `c`, `k` its size, leaning by `lean` about its foot.
fn clef(shape: &[P], c: P, k: f64, lean: f64) -> Vec<P> {
    let foot = -2.6 * k;
    (shape.iter())
        .map(|p| {
            let (x, y) = (k * p.0, k * p.1 - foot);
            (
                c.0 + x * cos(lean) + y * sin(lean),
                c.1 - (y * cos(lean) - x * sin(lean) + foot),
            )
        })
        .collect()
}

/// A line of [`M`] points as far apart from each other along `pts`.
fn even(pts: &[P]) -> Vec<P> {
    let track = Track::new(pts.to_vec());
    let step = track.long() / (M - 1) as f64;
    (0..M).map(|i| track.0.at(i as f64 * step).0).collect()
}

/// Where the curl of the clef closes at the end of the shot `shot`, and how big that clef is: round the ball it
/// strikes, or round what stops it.
fn curl(s: &Strike, shot: &Shot) -> (P, f64) {
    let (end, way) = shot.at(1.0);
    match s.blows.iter().find(|b| b.of == shot.i) {
        Some(b) if b.shielded => (b.at, 1.45),
        Some(b) => (b.at, 1.0),
        None => (polar(end, way, 0.6), 0.8),
    }
}

/// When the shot `shot` lands, beats from the one.
fn lands(s: &Strike, shot: &Shot) -> f64 {
    0.5 * (2.0 * (s.age - shot.age) / s.beat).round()
}

fn snake_dance(fx: &mut Fx, s: &Strike) {
    let last = s.shots.iter().map(|t| lands(s, t)).fold(0.0, f64::max);
    // they hold their pose, then break, the splinters of each falling out of the clef
    let breaks = s.since(last + 0.55);
    for i in 0..2 {
        let side = if i == 0 { -1.0 } else { 1.0 };
        let home = (s.me.0 + side * BESIDE, s.me.1 + 0.1);
        let Some((line, sn)) = dancer(fx, s, i, home) else {
            continue;
        };
        let clear = s.shots.get(i).map_or(s.me, |t| curl(s, t).0);
        if breaks < 0.0 {
            sn.draw(fx, &line, 0.0);
        } else {
            shatter(fx, &sn, &line, breaks, 24.0, clear, s.seed + 700 * i as u64);
        }
    }
    for (shot, b) in s
        .shots
        .iter()
        .filter_map(|t| Some((t, s.blows.iter().find(|b| b.of == t.i)?)))
    {
        let (c, k) = curl(s, shot);
        let bite = polar(c, -0.95, k);
        fx.star(up(bite, MID), 1.15 * b.force.max(0.8), ICE.mid, b.age, s.seed + 5);
    }
    // the charmer keeps time, and hops when they snap
    let playing = 1.0 - eio(s.on(-0.6, 0.0));
    let hop = bump(s.on(-3.0, -2.75)) + bump(s.on(-2.5, -2.25));
    fx.pose(
        s.who,
        Pose {
            roll: 10.0 * sin(PI * s.b) * playing,
            size: 1.0 + 0.1 * hop,
            off: (0.0, -0.18 * hop),
            ..Pose::REST
        },
    );
}

/// Dancer `i` now: its line from the tail to the head, and how it is. Beside `home` it dances and snaps into a clef;
/// then it runs along its shot, and round what it strikes it is a clef again.
fn dancer<'a>(fx: &mut Fx, s: &Strike, i: usize, home: P) -> Option<(Vec<P>, Snake<'a>)> {
    let side = if i == 0 { -1.0 } else { 1.0 };
    let me = s.me;
    let mut sn = Snake {
        skin: &ICE,
        thick: 0.3,
        long: 0.0,
        head: 0.95,
        hood: 0.0,
        jaw: 0.0,
        tongue: 0.0,
        nod: 0.0,
        h: LOW + 0.3,
        glasses: false,
        shock: 0.0,
        lump: None,
        crown: 0.0,
    };
    let runs = -1.75 + 0.12 * i as f64;
    let shot = s.shots.get(i);
    if s.b < runs || shot.is_none() {
        // out from under the charmer to both sides, up, and swaying like one snake and its mirror
        let sway = sin(TAU * s.b);
        let rise = eo(s.on(-4.0, -3.6));
        let at = |x: f64, y: f64| (me.0 + side * x, me.1 + y);
        let up_line = [
            at(0.2, 0.3),
            at(1.4, 1.1),
            at(2.6, 1.3),
            at(3.3 + 0.35 * sway, 0.3),
            at(3.0 - 0.45 * sway, -1.0),
            at(3.1 + 0.55 * sway, -2.4),
        ];
        let dance = even(&smooth(&up_line, 6));
        // on the beat they snap: into a treble clef, the one; into a bass clef, the other. It sees it, and mends it.
        let lean = -side * 0.42 * bump(s.on(-2.0, -1.65));
        let treble = even(&smooth(&clef(&TREBLE, home, 0.84, lean), 5));
        let wrong = i == 1;
        let bass = even(&smooth(&clef(&BASS, home, 0.84, 0.0), 5));
        let snap = pop(s.on(-3.0, -2.78));
        let mends = if wrong { pop(s.on(-2.5, -2.3)) } else { 1.0 };
        let shape = if wrong { blend(&bass, &treble, mends) } else { treble };
        let line = blend(&dance, &shape, snap);
        let line = if rise < 1.0 {
            Track::new(line).piece(0.0, rise * Track::new(dance).long())
        } else {
            line
        };
        sn.long = STUMP * Spine::new(&line).long();
        sn.hood = 0.95 * rise * (1.0 - snap).clamp(0.0, 1.0);
        sn.tongue = bump(s.on(-3.5, -3.2)) + bump(s.on(-1.95, -1.65));
        if wrong {
            // its eyes go to the other one's clef, and start out of its head
            let sees = eo(s.on(-2.8, -2.7)) * (1.0 - eo(s.on(-2.45, -2.3)));
            sn.shock = sees;
            sn.nod = turn(0.0, PI - Spine::new(&line).at(0.0).1, sees);
            dots(fx, home, snap * (1.0 - s.on(-2.5, -2.38)));
        }
        return Some((line, sn));
    }
    let shot = shot?;
    let (c, k) = curl(s, shot);
    // the way it takes: its clef's own line, its shot's path, the line of the clef round the ball
    let from = clef(&TREBLE, home, 0.84, 0.0);
    let to = clef(&TREBLE, c, k, 0.0);
    let mut pts = smooth(&from, 5);
    let own = Track::new(pts.clone()).long();
    let round = smooth(&to, 5);
    let long = Track::new(round.clone()).long();
    let len = shot.len.max(0.1);
    let left = from[from.len() - 1];
    let mut between = vec![from[from.len() - 2], left];
    if to[0].0 > left.0 {
        // (its curl ends looking left: it turns about over the top)
        between.extend(clef(&[(0.75, 1.95), (1.05, 2.65), (1.95, 2.7)], home, 0.84, 0.0));
    }
    // (only as much of the path as lies ahead of it, and not the end of it, which the clef's foot takes over)
    let ahead = dist(left, to[0]) - 2.4;
    let n = (len / 1.6).ceil() as u32;
    between.extend(
        (1..n)
            .map(|j| shot.at(f64::from(j) / f64::from(n)).0)
            .filter(|p| dist(*p, to[0]) < ahead && dist(*p, c) > 3.6 * k),
    );
    between.extend([to[0], to[1]]);
    let mid = smooth(&between, 5);
    pts.extend(&mid[5..mid.len() - 5]);
    pts.extend(round);
    let track = Track::new(pts);
    let land = lands(s, shot);
    // it rushes round the ball, draws its head back, and bites
    let u = seg(s.b, runs, land - 0.42);
    let back = 0.55 * eo(seg(s.b, land - 0.42, land - 0.2));
    let lunge = ei(seg(s.b, land - 0.16, land));
    let head = lerp(own, track.long(), 0.25 * u * u + 0.75 * u) - back * (1.0 - lunge);
    let line = track.piece((head - long).max(0.0), head);
    let looks = Spine::new(&line).at(0.0).1;
    let bites = pop(seg(s.b, land - 0.4, land - 0.2));
    sn.long = STUMP * Spine::new(&line).long();
    sn.jaw = bites * (1.0 - 0.45 * lunge);
    sn.nod = turn(0.0, angle(line[line.len() - 1], c) - looks, bites);
    sn.head = 0.95 + 0.1 * bites;
    Some((line, sn))
}

/// The two dots of a bass clef round `c`, crystal beads, `k` their size.
fn dots(fx: &mut Fx, c: P, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::page(LOW));
    for y in [-1.5, -0.55] {
        t.dot((c.0 + 1.75, c.1 + y), 0.27 * k, ICE.mid);
        t.oval((c.0 + 1.68, c.1 + y - 0.07), 0.1 * k, 0.1 * k, ICE.hi).flat();
    }
    fx.tool(t);
}

/// What stays of it: a clef of silver foil pressed into the page round what each of them struck.
fn foil(fx: &mut Fx, s: &Strike) {
    for shot in s.shots.iter().filter(|t| s.b >= lands(s, t)) {
        let (c, k) = curl(s, shot);
        if !fx.seen(c, 4.5 * k) {
            continue;
        }
        let pts = smooth(&clef(&TREBLE, c, k, 0.0), 4);
        let mut pen = fx.paper();
        pen.stroke(&pts, 0.4, 0.4, ICE.lo, 0.85)
            .stroke(&pts, 0.26, 0.26, mix(ICE.mid, WHITE, 0.55), 0.9);
        fx.press(&pts, 0.35);
    }
}

// ---- PICCOLO: the smallest flute calls the biggest snake

/// How long the king is, and half its width, balls.
const LONG: f64 = 17.0;
const THICK: f64 = 0.8;
/// How big its head is, and how far before its head's middle its crown sits for each of that size.
const HEAD: f64 = 3.0;
const CROWN: f64 = -0.2;

/// The king's way: under and over the page, from behind its charmer to the last ball.
struct Way {
    track: Track,
    /// Where it is over the page: from the hole it comes out of to the one it goes down, balls along its way.
    out: Vec<(f64, f64)>,
    /// Where its head is when: beats from the one, balls along its way.
    when: Vec<(f64, f64)>,
}

impl Way {
    fn of(s: &Strike) -> Way {
        const FINE: u32 = 5;
        let mut balls: Vec<(P, f64)> = (s.blows.iter()).map(|b| (b.at, 0.5 * b.slot as f64)).collect();
        balls.dedup_by(|a, b| a.1 == b.1);
        if balls.is_empty() {
            balls.push((s.to, 0.0));
        }
        // it stands up beside its charmer, where the page has room, dives, and goes to the first ball in an S
        let room = if s.me.1 < 0.5 * s.page.1 { 1.0 } else { -1.0 };
        let x = s.me.0 + 3.4 * s.dir();
        let y = |k: f64| s.me.1 + k * room;
        // (the first point: where its hood's end lies while it stands)
        let mut pts = vec![(x, y(9.4)), (x, y(5.4)), (x, y(2.9)), (x + 0.5 * s.dir(), y(-0.6))];
        let from = pts[3];
        let first = balls[0].0;
        let (far, to) = (dist(from, first), angle(from, first));
        for (k, side) in [(0.3, 1.0), (0.62, -1.0)] {
            pts.push(off(from, to, k * far, side * 0.14 * far.min(9.0)));
        }
        let mut holes = vec![(1usize, 3usize)];
        let mut hits = Vec::new();
        for (i, &(c, b)) in balls.iter().enumerate() {
            let from = if i == 0 { pts[pts.len() - 1] } else { balls[i - 1].0 };
            let way = angle(from, c);
            let room = |j: Option<&(P, f64)>| j.map_or(9.0, |n| dist(n.0, c));
            let before = (0.44 * if i == 0 { 9.0 } else { room(balls.get(i - 1)) }).min(2.0);
            let last = i + 1 == balls.len();
            let after = if last {
                5.4
            } else {
                (0.44 * room(balls.get(i + 1))).min(2.4)
            };
            pts.extend([polar(c, way, -before), c]);
            if last {
                pts.push(polar(c, way + 0.12, 0.5 * after));
            }
            pts.push(polar(c, way + if last { 0.3 } else { 0.0 }, after));
            let end = pts.len() - 1;
            holes.push((end - if last { 3 } else { 2 }, end));
            hits.push((b, end - if last { 2 } else { 1 }));
        }
        let end = pts[pts.len() - 1];
        let before = pts[pts.len() - 2];
        pts.push(polar(end, angle(before, end), 3.0));
        let track = Track::new(smooth(&pts, FINE));
        let at = |i: usize| track.0.far[i * FINE as usize];
        let out: Vec<(f64, f64)> = holes.iter().map(|&(a, b)| (at(a), at(b))).collect();
        // up, a look round, down; along under the page beat by beat; up under each ball, which then sits in its crown
        let (up_to, down) = (at(2), out[0].1);
        let under = out[1].0;
        let crown = -CROWN * HEAD;
        let mut when = vec![
            (-3.0, out[0].0 - 0.2),
            (-2.65, up_to),
            (-2.05, up_to - 0.4),
            (-1.7, down + 0.6),
            (-1.0, lerp(down, under, 0.5)),
            (-0.17, under - 0.2),
        ];
        for (k, &(b, i)) in hits.iter().enumerate() {
            when.push((b, at(i) + crown));
            if k + 1 < hits.len() {
                when.push((b + 0.24, at(i + 1) + 0.6));
            }
        }
        let (b, i) = hits[hits.len() - 1];
        let gone = out[out.len() - 1].1;
        when.extend([
            (b + 0.35, at(i) + 2.7),
            (2.5, at(i) + 2.3),
            (2.8, gone + 0.6),
            (4.0, gone + LONG),
        ]);
        Way { track, out, when }
    }

    /// Where its head is at the beat `b`.
    fn head(&self, b: f64) -> f64 {
        let k = self.when.partition_point(|w| w.0 <= b);
        if k == 0 {
            return self.when[0].1;
        }
        let Some(to) = self.when.get(k) else {
            return self.when[k - 1].1;
        };
        let from = self.when[k - 1];
        lerp(from.1, to.1, eio(seg(b, from.0, to.0)))
    }

    /// When its head has come to `at` first.
    fn there(&self, at: f64) -> f64 {
        let Some(k) = self.when.iter().position(|w| w.1 >= at) else {
            return f64::MAX;
        };
        if k == 0 {
            return self.when[0].0;
        }
        let (mut early, mut late) = (self.when[k - 1].0, self.when[k].0);
        for _ in 0..12 {
            let mid = 0.5 * (early + late);
            if self.head(mid) < at { early = mid } else { late = mid }
        }
        late
    }
}

/// The holes the king tears, each from the moment its head comes to it, and the crease its way leaves.
fn torn(fx: &mut Fx, s: &Strike) {
    let way = Way::of(s);
    let ends = way.out.iter().flat_map(|&(a, b)| [(a, 1.0), (b, -1.0)]);
    for (i, (at, inward)) in ends.enumerate() {
        let open = pop(seg(s.b, way.there(at) - 0.02, way.there(at) + 0.16));
        let (p, a) = way.track.0.at(at);
        if open < 0.05 || !fx.seen(p, 2.4) {
            continue;
        }
        let p = off(p, a, 0.25 * inward, 0.0);
        let rim: Vec<P> = (0..11u64)
            .map(|j| {
                let an = j as f64 * TAU / 11.0;
                let r = if j % 2 == 0 { 1.6 } else { 1.25 } * (0.88 + 0.24 * rnd(s.seed + 31 * i as u64, j)) * open;
                off(p, a, 0.95 * r * cos(an), 1.05 * r * sin(an))
            })
            .collect();
        fx.hole(&rim, s.seed + i as u64);
    }
}

fn king(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    if s.b < 0.0 {
        torn(fx, s);
    }
    let way = Way::of(s);
    let head = way.head(s.b);
    // under the page: a ridge that the staves and the notes ride over
    let tail = head - LONG;
    for w in way.out.windows(2) {
        let (a, b) = ((w[0].1 + 0.3).max(tail), (w[1].0 - 0.3).min(head));
        if b - a > 0.4 {
            fx.ridge(&way.track.piece(a, b), 1.5, 1.5);
        }
    }
    let (from, to) = (tail.max(0.0), head.min(way.track.long()));
    let rears = pop(s.on(-2.85, -2.5)) * (1.0 - ei(s.on(-2.05, -1.85)));
    let last = s.blows.iter().map(|b| 0.5 * b.slot as f64).fold(0.0, f64::max);
    let stands = pop(s.on(last + 0.3, last + 0.6)) * (1.0 - ei(s.on(2.5, 2.7)));
    if to > from + 0.2 {
        let line = way.track.piece(from, to);
        let spine = Spine::new(&line);
        let mut sn = Snake {
            skin: &KING,
            thick: THICK,
            long: LONG,
            head: HEAD,
            hood: rears.max(stands).max(0.35),
            jaw: 0.0,
            tongue: bump(s.on(-2.5, -2.2)) + bump(s.on(last + 0.7, last + 1.0)) + bump(s.on(last + 1.1, last + 1.4)),
            nod: 0.32 * sin(PI * s.b) * rears.max(stands),
            h: LOW + 0.4,
            glasses: false,
            shock: 0.0,
            lump: None,
            crown: 1.0,
        };
        for &(a, b) in &way.out {
            // (what of it is out of this hole, behind its head)
            let (d0, d1) = ((to - b).max(0.0), (to - a).min(spine.long()));
            if d1 - d0 < 0.15 {
                continue;
            }
            let heads = d0 <= 0.0;
            let mut t = Tool::new(Place::page(sn.h));
            sn.cuts(&mut t, &spine, (d0, d1), [!heads, to - a <= spine.long()]);
            if heads {
                // its head and hood come up out of the hole with it, and go down into the other
                let k = lerp(0.5, 1.0, eo(seg(to - a, 0.0, 1.6))) * (1.0 - ei(seg(to - b, -1.6, 0.0)));
                sn.head = HEAD * k;
                sn.hood *= seg(to - a, 0.6, 2.2);
                if k > 0.1 {
                    sn.spread(&mut t, &spine);
                }
                fx.tool(t);
                if k > 0.1 {
                    let (p, an) = spine.at(0.0);
                    sn.face(fx, p, an + sn.nod);
                }
            } else {
                fx.tool(t);
            }
        }
    }
    small_one(fx, s, &way);
    // its charmer plays on the beats, and starts when it sees what it has called
    let starts = seg(s.b, -2.9, -2.6) * (1.0 - s.on(-2.1, -1.8));
    fx.pose(
        s.who,
        Pose {
            off: (0.08 * starts * sin(80.0 * s.t) - 0.35 * s.dir() * starts, 0.0),
            lift: 0.9 * bump(s.on(-2.9, -2.45)),
            roll: 12.0 * sin(TAU * s.b) * bump(s.on(-4.0, -2.8)),
            ..Pose::REST
        },
    );
    for b in &s.blows {
        let trembles = seg(b.age, -0.45, 0.0) * f64::from(b.age < 0.0);
        let tossed = bump(seg(b.age, 0.0, 0.42));
        fx.pose(
            b.ball,
            Pose {
                off: (0.09 * trembles * sin(75.0 * s.t), 0.06 * trembles * cos(61.0 * s.t)),
                lift: if b.shielded { 0.0 } else { 2.0 * tossed },
                ..Pose::REST
            },
        );
        if b.age > 0.0 {
            fx.dust(b.at, 2.6, seg(b.age, 0.0, 0.6), s.seed + b.i as u64);
        }
        fx.scraps(
            up(b.at, LOW),
            b.age,
            1.3,
            9,
            7.0,
            hex(0xf3e7c8),
            s.seed + 40 + b.i as u64,
        );
    }
}

/// The snake one expects of a piccolo: a tiny one with a tiny crown. What it stands on turns out to be the king's head.
fn small_one(fx: &mut Fx, s: &Strike, way: &Way) {
    let out = pop(s.on(-3.95, -3.7)) * (1.0 - ei(s.on(-2.16, -2.02)));
    if out < 0.05 {
        return;
    }
    // (where the crown will be, and where it is)
    let (p, a) = way.track.0.at(way.head(s.b).max(way.head(-2.65)));
    let c = off(p, a, CROWN * HEAD, 0.0);
    let sees = eo(s.on(-2.6, -2.45));
    let wobble = 0.35 * sin(TAU * s.b) * (1.0 - sees);
    let line = smooth(&[c, (c.0 - 0.1, c.1 - 0.75 * out), (c.0 + wobble, c.1 - 1.4 * out)], 8);
    let sn = Snake {
        skin: &KING,
        thick: 0.2,
        long: 3.0,
        head: 0.72,
        hood: 0.9 * out,
        jaw: 0.0,
        tongue: bump(s.on(-3.5, -3.3)) + bump(s.on(-3.15, -2.95)),
        nod: 0.4 * wobble + 0.5 * sees * sin(30.0 * s.t),
        h: LOW + 0.7,
        glasses: false,
        shock: sees,
        lump: None,
        crown: 0.72,
    };
    fx.dust(c, 0.9, seg(s.since(-3.95), 0.0, 0.4), s.seed);
    sn.draw(fx, &line, 0.0);
}
