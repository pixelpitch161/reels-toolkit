//! FLUTE's show ([`Show`]): its four attacks as Bar Fight's page draws them, all of them Boxing's snake charmer and its
//! cobras of cut crystal.
//!
//! - Ordinary, Crystal cobra (homing, plain hit): the lid pops off a wicker basket, a crystal cobra slithers over the
//!   page, rears with its hood open, bites, and shatters like the glass it is; its teeth were false ones, they bite on,
//!   clack, clack, clack, and hop home. The second time the lid is stuck: the basket hops over by itself, and the lid is
//!   their hat. The third time it wears spectacles as big as plates, and they stay on whom it has bitten.
//! - LV2, FLUTTER TONGUE (2 shots): Boxing's blowpipe. The first snake sticks in the ball like a dart; the second one
//!   misses and bites the first one's tail, and that makes it bite down.
//! - LV3, SNAKE DANCE (swarm): two cobras dance, snap into treble clefs, take a rose between their teeth, stand round their
//!   balls as clefs, and ask them for a tango: a long step to this side, a long step to that, and they whirl them till they
//!   do not know where they are. The rose is for the partner. (Whom nobody can dance with is held till the clef breaks.)
//! - LOW, PICCOLO (wave): out of the basket comes a cobra as small as a finger in a crown far too big for it. Behind it,
//!   without a sound, the right king rises, takes back its crown and bites one after another; with every bite the small
//!   one bites, too.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg,
    sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, P3, Place, Pose, SILVER, SILVER_HI, SILVER_LO, Shot, Show, Strike,
    Tool, WHITE, blob, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(cobras).hit(BITE),
    lv2: Act::new(flutter_tongue).marks(board).hit(PHUT),
    lv3: Act::new(snake_dance).marks(foil).hit(PHUT),
    low: Act::new(king).marks(fangs).hit(BURST),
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

/// The king's blows: no star, the mouth round the ball is the picture.
const BURST: Hit = Hit {
    star: 0.0,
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
            t.taper(&[q(0.4, -0.2), q(0.4, 0.2)], 0.09 * k, 0.09 * k, RIMS).flat();
            for side in [-1.0, 1.0] {
                lens(&mut t, q(0.3, side * 0.62), 0.6 * k, self.skin.eye);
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
            lens(&mut t, c, 0.58, self.skin.eye);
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

/// The three: it bites; its lid is stuck, and the basket goes by itself; it wears spectacles, and loses them.
fn cobras(fx: &mut Fx, s: &Strike) {
    if which(s) == 1 {
        hops(fx, s);
    } else {
        crystal_cobra(fx, s);
    }
}

/// Which of the three it is: 0, the cobra as one knows it, comes first; then the stuck lid (1) and the spectacles (2), in
/// the order the match will have them.
fn which(s: &Strike) -> usize {
    s.nth % 3
}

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
    // the lid flies off
    let flies = s.since(-3.4);
    if flies < 0.0 {
        lid(fx, up((base.0, base.1 - 0.12), LOW + 0.2), 0.0, 1.0, k_b);
    } else {
        let (at, lies) = toss(up(c, 1.4), PI / 2.0 + 0.35 * s.dir(), 9.5, 7.0, flies);
        let tilt = if lies { 0.9 } else { cos(11.0 * flies).abs().max(0.2) };
        lid(fx, at, if lies { 0.35 } else { 6.0 * flies }, tilt, k);
    }
    if s.age >= HELD
        && let Some((line, sn)) = &body
    {
        shatter(fx, sn, line, s.age - HELD, 17.0, s.to, seed);
        bitten(fx, s);
        if sn.glasses {
            sees_well(fx, s, line[line.len() - 1]);
        } else {
            chatters(fx, s);
        }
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
            glasses: which(s) == 2,
            shock: 0.0,
            lump: None,
        },
    ))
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

/// Its teeth were not its own: they are all that is left of it, they are wound up, and they bite on. Clack on every
/// eighth; then they have had enough, and hop home.
fn chatters(fx: &mut Fx, s: &Strike) {
    let (Some(shot), Some(b)) = (s.shots.first(), s.blows.first()) else {
        return;
    };
    let way = shot.at(1.0).1;
    let leaves = 1.75;
    let k = 1.2 * (1.0 - ei(s.on(3.3, 3.65)));
    if k < 0.05 {
        return;
    }
    // how far they are apart: slowly open, and shut on the eighth
    let beat = (2.0 * s.b).fract();
    let open = if s.b < 0.22 {
        0.0
    } else {
        0.62 * eo(seg(beat, 0.05, 0.5)) * (1.0 - ei(seg(beat, 0.78, 0.98)))
    };
    let popped = s.blows.iter().any(|x| x.ball == b.ball && x.popped && x.landed());
    let at_it = polar(
        b.at,
        way,
        if b.shielded {
            -2.5
        } else if popped {
            -0.6
        } else {
            -1.62
        },
    );
    if s.b < leaves {
        let bite = [0.5, 1.0, 1.5].map(|e| fade(s.since(e), 0.2)).iter().sum::<f64>();
        let p = polar(at_it, way, 0.2 * bite);
        false_teeth(fx, Place::along(up(p, MID + 0.6), way).scaled(k, k), open, s.b, false);
        if !popped && !b.shielded {
            fx.pose(
                b.ball,
                Pose {
                    off: polar((0.0, 0.0), way, 0.2 * bite),
                    squash: -0.18 * bite,
                    way,
                    ..Pose::REST
                },
            );
        }
        return;
    }
    // home: down off it, and hop, hop, hop, facing the way they go
    let first = seg(s.b, leaves, 2.0);
    let near = (at_it.0 - 0.9 * s.dir(), at_it.1 + 1.2);
    let i = ((s.b - 2.0) * 2.0).floor().max(0.0);
    let u = seg(s.b, 2.0 + 0.5 * i, 2.0 + 0.5 * i + 0.4);
    let far = if s.b < 2.0 { 0.0 } else { 1.9 * (i + u) };
    let hop = if s.b < 2.0 { 1.6 * bump(first) } else { 0.9 * bump(u) };
    let p = along(at_it, near, eio(first));
    let p = (p.0 - s.dir() * far, p.1 - hop);
    let back = if s.dir() > 0.0 { PI } else { 0.0 };
    let turned = if first < 0.5 { way } else { back };
    let thin = (2.0 * first - 1.0).abs().max(0.12);
    let place = Place::along(up(p, MID + 0.4 + hop), turned).scaled(k * thin, k);
    false_teeth(fx, place, 0.7 * open.max(0.25), s.b, true);
}

/// A set of false teeth from the side at `place`, their front along x: pink gums, white teeth, a cobra's two long fangs in
/// the upper ones, a key in their back that runs down as `b` runs on; on `feet`, when they walk.
fn false_teeth(fx: &mut Fx, place: Place, open: f64, b: f64, feet: bool) {
    const GUM: Col = hex(0xff7d9c);
    const GUM_LO: Col = hex(0xd94a73);
    let mut t = Tool::new(place);
    // the key
    t.rod((-0.9, 0.1), (-1.4, 0.1), 0.09, hex(0xc9912c));
    let turns = cos(9.0 * b).abs().max(0.2);
    for y in [-0.3, 0.3] {
        t.oval((-1.58, 0.1 + y * turns), 0.2, 0.26 * turns, hex(0xffcf4a));
    }
    if feet {
        for (x, step) in [(-0.35, 0.0), (0.35, 0.5)] {
            let up_ = 0.16 * bump((2.0 * b + step).fract());
            t.oval((x + 0.14, -1.0 + up_), 0.4, 0.2, hex(0xffcf4a));
        }
    }
    for side in [-1.0, 1.0] {
        let a = side * 0.5 * open;
        let q = |x: f64, y: f64| {
            let (x, y) = (x + 0.95, side * y);
            (x * cos(a) - y * sin(a) - 0.95, x * sin(a) + y * cos(a))
        };
        t.slab(
            &[
                q(-1.05, 0.0),
                q(-1.08, 0.46),
                q(-0.66, 0.84),
                q(0.1, 0.92),
                q(0.76, 0.74),
                q(1.08, 0.4),
                q(1.0, 0.24),
                q(-0.5, 0.2),
            ],
            if side > 0.0 { GUM } else { mix(GUM, GUM_LO, 0.35) },
        );
        t.slab(
            &[q(-0.6, 0.72), q(0.1, 0.8), q(0.6, 0.66), q(0.1, 0.68), q(-0.5, 0.6)],
            WHITE,
        )
        .flat();
        // the teeth: one white row, cut into teeth by thin lines
        t.slab(
            &[
                q(-0.62, 0.03),
                q(1.02, 0.03),
                q(1.08, 0.44),
                q(0.6, 0.54),
                q(-0.1, 0.56),
                q(-0.62, 0.46),
            ],
            FANG,
        );
        for i in 0..5 {
            let x = -0.3 + 0.28 * f64::from(i);
            t.taper(&[q(x, 0.06), q(x, 0.5)], 0.035, 0.035, INK).flat();
        }
        if side > 0.0 {
            for x in [0.56, 0.98] {
                t.slab(&[q(x - 0.2, 0.2), q(x + 0.12, 0.2), q(x - 0.02, -0.62)], FANG);
            }
        }
    }
    fx.tool(t);
}

// ---- the second time the lid is stuck, and the third it cannot see

/// How big the basket is that hops.
const HOPS: f64 = 1.15;

/// The lid is stuck. The basket rattles, hops over by itself, and bumps into them; that opens it. The lid is their hat
/// now, and the cobra comes out to find that it has all been done.
fn hops(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let dir = if shot.at(1.0).0.0 >= s.me.0 { 1.0 } else { -1.0 };
    let hit = s.blows.first().filter(|b| b.landed()).copied();
    let c = s.blows.first().map_or(shot.at(1.0).0, |b| b.at);
    let wide = if hit.is_some_and(|b| b.shielded) { 1.8 } else { 1.0 };
    let first = (s.me.0 + 2.5 * dir, s.me.1 + 0.3);
    let last = (c.0 - dir * (wide + 1.22 * HOPS), c.1 + 0.25);
    // it plays, and stops: that is not how it goes
    let playing = eo(s.on(-4.0, -3.7)) * (1.0 - s.on(-3.0, -2.8));
    fx.pose(
        s.who,
        Pose {
            roll: 9.0 * sin(PI * s.b) * playing,
            lift: 0.7 * bump(s.on(-2.6, -2.2)),
            ..Pose::REST
        },
    );
    // down it comes; the lid jumps and sits as before; and off it hops, higher each time
    let drop = s.since(-3.75);
    let fall = 7.0 * (1.0 - ei(s.on(-4.0, -3.75)));
    let rattle = |b: f64| bump(s.on(b, b + 0.3));
    let shake = rattle(-3.5) + rattle(-3.0);
    let steps: [(f64, f64, f64, f64); 3] = [
        (-2.6, -2.0, 0.0, 0.28),
        (-1.85, -1.0, 0.28, 0.6),
        (-0.85, 0.0, 0.6, 1.0),
    ];
    let mut far = 0.0;
    let mut high = 0.0;
    let mut sits = drop;
    for (i, &(a, b, from, to)) in steps.iter().enumerate() {
        let u = s.on(a, b);
        if u > 0.0 {
            far = lerp(from, to, u);
            high = (1.5 + 0.8 * i as f64) * bump(u);
            sits = s.since(b);
        }
    }
    let rebound = eo(s.on(0.1, 0.6));
    let p = along(first, last, far);
    let p = (p.0 - 0.45 * dir * rebound, p.1);
    let gone = ei(s.on(3.1, 3.6));
    let k = HOPS * (1.0 - gone) * (1.0 + 0.16 * ring(sits.max(0.0), 4.0, 0.3)) * (1.0 + 0.04 * fall + 0.05 * high);
    let wag = 0.09 * shake * sin(66.0 * s.t);
    let base = (p.0 + wag, p.1 - high - 0.5 * fall);
    if s.b < 0.0 && s.b > -0.8 {
        fx.streaks(
            up((base.0 - 1.3 * dir, base.1), MID),
            angle(first, last),
            3.0,
            1.5,
            WHITE,
            0.9,
        );
    }
    for (i, &(_, b, _, to)) in steps.iter().enumerate() {
        fx.dust(
            along(first, last, to),
            1.7,
            seg(s.since(b), 0.0, 0.5),
            s.seed + 20 + i as u64,
        );
    }
    fx.dust(first, 1.7, seg(drop, 0.0, 0.5), s.seed + 2);
    if k < 0.05 {
        return;
    }
    basket(fx, base, k);
    // out at last, a bit giddy: at them; at the hat; at us. Well, then
    let out = pop(s.on(0.75, 1.0)) * (1.0 - ei(s.on(2.7, 3.05)));
    if out > 0.03 {
        let c = base;
        let giddy = 0.5 * sin(TAU * s.b) * (1.0 - s.on(0.9, 1.7));
        let line = smooth(
            &[
                (c.0, c.1 + 0.2),
                (c.0 - 0.3 * dir, c.1 - 0.95 * out),
                (c.0 + 0.1 * dir + 0.3 * giddy, c.1 - 1.85 * out),
                (c.0 + (0.75 + giddy) * dir * out, c.1 - 2.15 * out),
            ],
            8,
        );
        let looks = 0.55 * sin(PI * (s.b - 1.5)) * s.on(1.5, 1.7);
        let sn = Snake {
            skin: &ICE,
            thick: 0.34,
            long: 6.0,
            head: 1.12,
            hood: 0.55 * out,
            jaw: 0.0,
            tongue: bump(s.on(1.3, 1.6)) + bump(s.on(2.2, 2.5)),
            nod: looks,
            h: LOW + 0.3,
            glasses: false,
            shock: 0.75 * (1.0 - eo(s.on(1.5, 1.7))),
            lump: None,
        };
        sn.draw(fx, &line, 0.0);
    }
    wall(fx, base, k);
    // the lid: on; and by the bump off, up, and down on their head
    let top = (base.0, base.1 - 0.12 * k - 0.32 * shake);
    if s.b < 0.12 {
        lid(fx, up(top, LOW + 0.2), 0.12 * shake * sin(50.0 * s.t), 1.0, k);
        return;
    }
    // (a later blow of the bar may pop its head: then it falls on the mat)
    let falls = hit.map_or(1.0, |b| {
        (s.blows.iter().find(|x| x.ball == b.ball && x.popped && x.landed())).map_or(0.0, |x| ei(seg(x.age, 0.0, 0.18)))
    });
    let popped = falls > 0.0;
    let u = s.on(0.12, 0.85);
    let to = (c.0, c.1 - 0.86 * wide * (1.0 - falls));
    let size = lerp(0.86 * wide, 1.0, falls);
    let sway = if popped { 0.0 } else { 0.1 * sin(PI * s.b) };
    let q = along((last.0, last.1 - 0.1), to, eio(u));
    let settles = seg(s.since(0.85), 0.0, 0.25);
    lid(
        fx,
        up((q.0, q.1 - 3.6 * bump(u)), MID + 0.4 + 2.0 * bump(u)),
        if u < 1.0 { dir * TAU * u } else { sway + 0.12 * dir },
        if u < 1.0 {
            cos(9.0 * u).abs().max(0.3)
        } else {
            lerp(0.62, if popped { 0.95 } else { 0.72 }, settles)
        },
        lerp(HOPS, size, u) * (1.0 - ei(s.on(3.1, 3.5))),
    );
    if let Some(b) = hit.filter(|b| !popped && !b.shielded) {
        fx.pose(
            b.ball,
            Pose {
                squash: -0.2 * fade(s.since(0.85), 0.3) * f64::from(s.b > 0.85),
                way: PI / 2.0,
                roll: 8.0 * sway * s.on(0.85, 1.2) * 10.0 * (1.0 - s.on(3.0, 3.3)),
                ..Pose::REST
            },
        );
    }
}

/// The spectacles without their snake, the middle between the glasses at `at`; with `eyes` somebody looks through them.
fn specs(fx: &mut Fx, at: P3, roll: f64, k: f64, eyes: Option<(f64, P)>) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.taper(&[(-0.2, 0.08), (0.0, 0.16), (0.2, 0.08)], 0.1 * k, 0.1 * k, RIMS)
        .flat();
    for x in [-0.74, 0.74] {
        t.oval((x, 0.0), 0.72, 0.72, RIMS)
            .oval((x, 0.0), 0.54, 0.54, hex(0xeafcff))
            .flat();
        if let Some((open, look)) = eyes {
            if open > 0.2 {
                t.oval((x + 0.16 * look.0, 0.16 * look.1), 0.3, 0.3 * open, ICE.eye)
                    .flat()
                    .oval((x + 0.2 * look.0, 0.2 * look.1), 0.15, 0.17 * open, INK)
                    .flat();
            } else {
                t.taper(&[(x - 0.32, 0.0), (x, -0.1), (x + 0.32, 0.0)], 0.06 * k, 0.06 * k, INK)
                    .flat();
            }
        }
        t.slab(
            &[(x - 0.4, 0.12), (x - 0.12, 0.42), (x - 0.02, 0.38), (x - 0.34, 0.02)],
            WHITE,
        )
        .flat();
    }
    fx.tool(t);
}

/// The third time its spectacles, twice as big as its head, fly on as it breaks, and sit down on whom it has bitten: they
/// see everything twice as big.
fn sees_well(fx: &mut Fx, s: &Strike, from: P) {
    let Some(b) = s.blows.first().filter(|b| b.landed()) else {
        return;
    };
    let dir = s.dir();
    let u = s.on(0.12, 0.7);
    let gone = ei(s.on(3.2, 3.6));
    if u <= 0.0 || gone >= 1.0 {
        return;
    }
    let lands = s.since(0.7);
    // (a later blow of the bar may pop it: then nobody looks through them any more)
    let popped = s.blows.iter().any(|x| x.ball == b.ball && x.popped && x.landed());
    let to = if popped {
        (b.at.0, b.at.1 + 0.1)
    } else {
        (b.at.0, b.at.1 - 0.12)
    };
    let p = along(from, to, eio(u));
    let nod = 0.12 * sin(PI * s.b) * s.on(0.9, 1.2);
    let open = if (1.55..1.7).contains(&s.b) || (1.85..2.0).contains(&s.b) || (2.8..2.95).contains(&s.b) {
        0.0
    } else {
        1.0
    };
    let look = match s.b {
        b if b < 1.3 => (0.0, 0.0),
        b if b < 1.9 => (-dir, 0.3),
        b if b < 2.5 => (dir, 0.0),
        _ => (0.0, -0.2),
    };
    let eyes = (!popped && u >= 1.0).then_some((open, look));
    specs(
        fx,
        up((p.0, p.1 - 2.2 * bump(u)), MID + 0.4),
        dir * TAU * (u - 1.0) + if popped { 0.35 } else { nod },
        1.02 * (1.0 + 0.18 * ring(lands.max(0.0), 4.0, 0.3)) * (1.0 - gone),
        eyes,
    );
    if !popped && !b.shielded && u >= 1.0 {
        fx.pose(
            b.ball,
            Pose {
                roll: 57.3 * nod * (1.0 - gone),
                squash: -0.16 * fade(lands, 0.25),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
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

/// A clef's points as a line.
fn clef_line(pts: &[P]) -> Vec<P> {
    smooth(pts, 5)
}

/// A line of [`M`] points as far apart from each other along `pts`.
fn even(pts: &[P]) -> Vec<P> {
    let track = Track::new(pts.to_vec());
    let step = track.long() / (M - 1) as f64;
    (0..M).map(|i| track.0.at(i as f64 * step).0).collect()
}

/// The blow the shot `shot` lands with: the one at its end, at its time.
fn blow_of<'a>(s: &'a Strike, shot: &Shot) -> Option<&'a Blow> {
    let (end, _) = shot.at(1.0);
    (s.blows.iter())
        .filter(|b| (b.age - shot.age).abs() < 0.05 && dist(b.at, end) < 2.4)
        .min_by(|a, b| dist(a.at, end).total_cmp(&dist(b.at, end)))
}

/// Where the curl of the clef closes at the end of the shot `shot`, and how big that clef is: round the ball it
/// strikes, or round what stops it.
fn curl(s: &Strike, shot: &Shot) -> (P, f64) {
    let (end, way) = shot.at(1.0);
    match blow_of(s, shot) {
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
        let partner = s.shots.get(i).and_then(|t| partner(s, t));
        // a rose between its teeth
        let (p, a) = Spine::new(&line).at(0.0);
        let way = a + sn.nod;
        let mouth = off(p, way, 0.78 * sn.head, 0.0);
        if breaks < 0.0 || partner.is_some() {
            if s.b < GONE {
                sn.draw(fx, &line, 0.0);
            }
            let k = pop(s.on(-2.2, -2.0));
            let thrown = if partner.is_some() {
                s.on(LEAVES, LEAVES + 0.35)
            } else {
                0.0
            };
            if let Some(b) = partner {
                dances(fx, s, b, i);
            }
            if thrown > 0.0 {
                // it throws it to its partner
                let lies = (clear.0 - 0.85 * s.dir(), clear.1 + 0.8);
                let at = along(swung(s, i, LEAVES), lies, eo(thrown));
                let k = 1.1 * (1.0 - ei(s.on(3.3, 3.6)));
                rose(
                    fx,
                    up(at, MID + 0.5 + 1.8 * bump(thrown)),
                    0.5 + 6.0 * (1.0 - thrown),
                    k,
                );
            } else {
                rose(
                    fx,
                    up(mouth, if s.b > 0.0 { MID + 0.4 } else { sn.h + 0.2 }),
                    way + PI / 2.0,
                    k,
                );
            }
        } else {
            shatter(fx, &sn, &line, breaks, 24.0, clear, s.seed + 700 * i as u64);
            // (nobody to give it to: it falls on the page)
            let falls = ei(seg(breaks, 0.0, 0.3));
            let lies = (clear.0 + side * 1.1, clear.1 + 1.5);
            rose(
                fx,
                up(along(mouth, lies, falls), lerp(MID + 0.4, LOW + 0.2, falls)),
                turn(way + PI / 2.0, 0.4, falls),
                1.0 - ei(s.on(3.2, 3.6)),
            );
        }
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

/// When the dance is over and they go, and when they are out of sight.
const LEAVES: f64 = 2.8;
const GONE: f64 = 3.55;

/// Whom the snake of `shot` has asked to dance: the ball it struck, if that is still there. Where both have struck the same
/// one, the first has asked first, and the other goes to pieces.
fn partner<'a>(s: &'a Strike, shot: &Shot) -> Option<&'a Blow> {
    let b = blow_of(s, shot)?;
    let gone = s.blows.iter().any(|x| x.ball == b.ball && x.popped);
    let taken = (s.shots.iter())
        .filter(|t| t.i < shot.i)
        .any(|t| blow_of(s, t).is_some_and(|x| x.ball == b.ball));
    (!b.shielded && !gone && !taken && b.landed()).then_some(b)
}

/// How far the couple `i` has turned by the beat `b`: half round on 1, half round on 1.5, and then they whirl.
fn turned(i: usize, b: f64) -> f64 {
    let side = if i == 0 { 1.0 } else { -1.0 };
    let half = |b0: f64| 0.5 * eio(seg(b, b0, b0 + 0.4));
    side * TAU * (half(1.0) + half(1.5) + 2.0 * eio(seg(b, 1.95, LEAVES)))
}

/// How far the couple `i` stands from the mat at the beat `b`: a long step to this side, a long step to that, and then
/// round it in a circle as they whirl. (The other couple does the same to the other side: they never meet.)
fn steps(i: usize, b: f64) -> P {
    let side = if i == 0 { 1.0 } else { -1.0 };
    let to = |b0: f64| eio(seg(b, b0, b0 + 0.35));
    let u = seg(b, 1.95, LEAVES);
    let round = polar((0.0, 0.0), TAU * eio(u), 0.7 * bump(u));
    (
        side * (1.15 * (to(1.0) - 2.0 * to(1.5) + to(1.9)) + round.0),
        0.5 * round.1 - 0.25 * (bump(seg(b, 1.0, 1.35)) + bump(seg(b, 1.5, 1.85))),
    )
}

/// Where the head of dancer `i` is at the beat `b`, cheek to cheek with its partner.
fn swung(s: &Strike, i: usize, b: f64) -> P {
    let c = s.shots.get(i).map_or(s.to, |t| curl(s, t).0);
    let (o, a) = (steps(i, b), turned(i, b));
    let side = if i == 0 { 1.0 } else { -1.0 };
    polar((c.0 + o.0, c.1 + o.1), a + side * 0.55 - PI / 2.0, 2.5)
}

/// Dancer `i` wound round its partner at the beat `b`: its body once and a bit round it, its neck up beside it.
fn embraces(s: &Strike, i: usize, b: f64) -> Vec<P> {
    let c = s.shots.get(i).map_or(s.to, |t| curl(s, t).0);
    let (o, a) = (steps(i, b), turned(i, b) - PI / 2.0);
    let c = (c.0 + o.0, c.1 + o.1);
    let side = if i == 0 { 1.0 } else { -1.0 };
    let mut pts: Vec<P> = (0..=22)
        .map(|j| f64::from(j) / 22.0)
        .map(|v| polar(c, a - side * (0.75 + 1.2 * TAU * (1.0 - v)), lerp(2.15, 1.36, eo(v))))
        .collect();
    pts.push(polar(c, a - side * 0.3, 1.62));
    pts.push(polar(c, a + side * 0.12, 2.2));
    pts.push(swung(s, i, b));
    smooth(&pts, 3)
}

/// The partner of dancer `i` is danced with: led to this side and to that, and whirled till it does not know where it is.
fn dances(fx: &mut Fx, s: &Strike, b: &Blow, i: usize) {
    let o = steps(i, s.b);
    let whirls = bump(s.on(1.95, LEAVES));
    let giddy = s.on(LEAVES, LEAVES + 0.1) * (1.0 - s.on(3.4, 3.8));
    fx.pose(
        b.ball,
        Pose {
            off: (o.0 + 0.16 * giddy * sin(TAU * 1.5 * s.b), o.1),
            roll: 57.3 * turned(i, s.b) + 14.0 * giddy * sin(TAU * s.b),
            lift: 0.7 * whirls,
            squash: 0.12 * whirls,
            ..Pose::REST
        },
    );
}

/// A red rose at `at`, its stem along `way`, `k` its size.
fn rose(fx: &mut Fx, at: P3, way: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    const RED: Col = hex(0xe8203c);
    const GREEN: Col = hex(0x3fae4a);
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    t.rod((-0.95, 0.0), (0.5, 0.0), 0.075 * k, GREEN);
    t.slab(&[(-0.6, 0.0), (-0.42, 0.34), (-0.06, 0.38), (-0.2, 0.06)], GREEN);
    for (x, y, r) in [(0.62, 0.24, 0.34), (0.62, -0.24, 0.34), (0.94, 0.0, 0.34)] {
        t.oval((x, y), r, r, RED);
    }
    t.oval((0.7, 0.0), 0.3, 0.3, hex(0xff5a68)).flat();
    t.oval((0.74, 0.02), 0.16, 0.16, hex(0xa3102a)).flat();
    fx.tool(t);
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
    // (on the beat its curl snaps tight round what is in it)
    let land = lands(s, shot);
    let tight = match blow_of(s, shot) {
        Some(b) if b.popped => 0.55,
        Some(b) if b.shielded => 0.94,
        _ => 0.74,
    };
    let (wide, k) = (k, k * lerp(1.0, tight, ei(seg(s.b, land - 0.2, land))));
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
            .filter(|p| dist(*p, to[0]) < ahead && dist(*p, c) > 3.6 * wide),
    );
    between.extend([to[0], to[1]]);
    let mid = smooth(&between, 5);
    pts.extend(&mid[5..mid.len() - 5]);
    pts.extend(round);
    let track = Track::new(pts);
    // it asks for a dance
    if s.b > land + 0.3 && partner(s, shot).is_some() {
        let held = even(&clef_line(&to));
        let now = even(&embraces(s, i, s.b.min(LEAVES)));
        let mut line = blend(&held, &now, eio(seg(s.b, land + 0.3, land + 0.72)));
        if s.b > LEAVES {
            // and home, its head first
            let (own, end) = (Track::new(now.clone()).long(), now[now.len() - 1]);
            let mut way = now;
            way.extend(
                curve(end, off(along(end, me, 0.5), angle(end, me), 0.0, side * 2.0), me, 12)
                    .into_iter()
                    .skip(1),
            );
            let track = Track::new(way);
            let head = lerp(own, track.long() + own, ei(seg(s.b, LEAVES, GONE)));
            line = track.piece((head - own).min(track.long() - 0.4), head.min(track.long()));
        }
        let looks = Spine::new(&line).at(0.0).1;
        let at_it = 1.0 - seg(s.b, LEAVES, LEAVES + 0.1);
        sn.long = STUMP * Spine::new(&line).long();
        sn.nod = turn(0.0, angle(line[line.len() - 1], c) - looks, 0.85 * at_it);
        sn.head = 1.2;
        return Some((line, sn));
    }
    // it rushes round the ball; then it looks at what it has caught, and at us
    let u = seg(s.b, runs, land - 0.2);
    let head = lerp(own, track.long(), 0.25 * u * u + 0.75 * u);
    let line = track.piece((head - long).max(0.0), head);
    let looks = Spine::new(&line).at(0.0).1;
    let caught = eo(seg(s.b, land + 0.05, land + 0.25));
    sn.long = STUMP * Spine::new(&line).long();
    sn.nod = 0.75 * turn(0.0, angle(line[line.len() - 1], c) - looks, caught);
    sn.tongue = bump(seg(s.b, land + 0.15, land + 0.45));
    sn.head = 0.95 + 0.22 * caught;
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

// ---- PICCOLO: the smallest flute calls the smallest king; and behind it stands the right one

/// How high over its basket the king holds its head, balls, and how big that is when it bites (1 is 3.2 balls wide).
const TALL: f64 = 6.0;
const BITING: f64 = 1.24;
/// Where in its open mouth a ball sits, balls below the middle of its head for each of that size.
const MOUTHFUL: f64 = 1.72;
/// The king from the front: its hood's facets to the light and away from it, its belly and that one's scales.
const HOOD: [Col; 4] = [hex(0x9fbcff), hex(0x6f92f0), hex(0x5674d6), hex(0x3d57ae)];
const BELLY: Col = hex(0xf1f6ff);
const SCALES: Col = hex(0xa9bdf0);
const GOLD: Col = hex(0xffc93c);
const GOLD_LO: Col = hex(0xb06f1c);

/// How the king holds itself now, seen from the front.
#[derive(Clone, Copy)]
struct Regal {
    /// The middle of its head, how big that is, how far it is tilted.
    at: P,
    k: f64,
    roll: f64,
    /// How wide its hood is open, how far its jaws, how far its eyes and its tongue is out (0 to 1).
    hood: f64,
    jaw: f64,
    eyes: f64,
    tongue: f64,
    /// Where its eyes look, -1 to 1 each way (right, up).
    look: P,
    /// Where a mouthful runs down its neck, balls behind its head.
    lump: Option<f64>,
}

/// One bite of the king: on which beat, where, how big its head is for it, and whether nothing is left of the ball.
#[derive(Clone, Copy)]
struct Bite {
    b: f64,
    at: P,
    k: f64,
    gone: bool,
}

/// When things happen round the bites, beats from the one: the last of them, when the king leaves it, when it has gone
/// down into the basket (its crown is too wide for that), and when the small one follows.
struct After {
    last: f64,
    back: f64,
    home: f64,
    goes: f64,
}

/// When the king wears its crown, beats from the one.
const CROWNED: f64 = -1.0;

fn bites(s: &Strike) -> Vec<Bite> {
    let mut all: Vec<Bite> = (s.blows.iter())
        .filter(|b| b.kind == HitKind::Own)
        .map(|b| Bite {
            b: 0.5 * b.slot as f64,
            at: b.at,
            // (a dome must fit in its mouth, too)
            k: BITING * if b.shielded { 1.35 } else { 1.0 },
            gone: b.popped,
        })
        .collect();
    all.sort_by(|a, b| a.b.total_cmp(&b.b));
    all.dedup_by(|a, b| a.b == b.b);
    if all.is_empty() {
        all.push(Bite {
            b: 0.0,
            at: s.to,
            k: BITING,
            gone: true,
        });
    }
    all
}

fn after(all: &[Bite]) -> After {
    let end = all[all.len() - 1];
    // (what it has swallowed it chews first)
    let back = end.b + if end.gone { 1.0 } else { 0.35 };
    After {
        last: end.b,
        back,
        home: back + 0.7,
        goes: back + 1.65,
    }
}

/// Where the basket stands: half way to the enemy, and low enough that a king has room over it.
fn throne(s: &Strike) -> P {
    (lerp(s.me.0, s.to.0, 0.46), (s.me.1 + 0.9).clamp(12.4, 14.4))
}

fn king(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    let dir = s.dir();
    let c = throne(s);
    let all = bites(s);
    let then = after(&all);
    fx.dim(0.4 * eio(s.on(-2.8, -1.3)) * (1.0 - eio(s.on(then.back, then.back + 1.6))));
    // the basket comes down, and the page jumps
    let drop = s.since(-3.75);
    let h = 6.0 * (1.0 - ei(s.on(-4.0, -3.75)));
    let size = (1.0 - ei(s.on(then.goes + 0.2, then.goes + 0.6))) * (1.0 + 0.05 * h);
    let base = (c.0, c.1 - 0.5 * h);
    let squash = 0.14 * ring(drop, 4.0, 0.3);
    if size > 0.05 {
        basket(fx, base, size * (1.0 + squash));
    }
    fx.dust(c, 1.8, seg(drop, 0.0, 0.5), s.seed + 2);
    // the right king, from behind
    let king = regal(s, c, &all, &then);
    if let Some(r) = &king {
        stands(fx, r, c);
    }
    // the small one before it, and the crown that is far too big for it
    small_one(fx, s, c, &all, &then);
    if size > 0.05 {
        wall(fx, base, size * (1.0 + squash));
    }
    crown_goes(fx, s, c, king.as_ref(), &then);
    // its charmer plays on the beats; that one it has not called
    let starts = seg(s.b, -1.5, -1.3) * (1.0 - s.on(-0.6, -0.2));
    fx.pose(
        s.who,
        Pose {
            off: (0.07 * starts * sin(80.0 * s.t) - 0.4 * dir * starts, 0.0),
            lift: 1.1 * bump(s.on(-1.5, -1.0)),
            roll: 11.0 * sin(PI * s.b) * eo(s.on(-4.0, -3.7)) * (1.0 - s.on(-1.8, -1.5)),
            ..Pose::REST
        },
    );
    // the others get small on their mats
    for f in &s.foes {
        let hit = all.iter().find(|x| dist(x.at, f.at) < 0.5).map_or(0.0, |x| x.b);
        let fear = eio(s.on(-1.6, -1.1)) * (1.0 - seg(s.b, hit - 0.08, hit));
        fx.pose(
            f.ball,
            Pose {
                off: (
                    0.3 * dir * fear + 0.07 * fear * sin(76.0 * s.t + f.ball as f64),
                    0.05 * fear * cos(63.0 * s.t),
                ),
                size: 1.0 - 0.2 * fear,
                ..Pose::REST
            },
        );
    }
    for b in s.blows.iter().filter(|b| b.kind == HitKind::Own && b.landed()) {
        if !b.shielded && !b.popped {
            // let go, and spat up
            let u = seg(b.age, 0.04, 0.55);
            fx.pose(
                b.ball,
                Pose {
                    lift: 1.8 * bump(u),
                    roll: 360.0 * dir * eo(u),
                    ..Pose::REST
                },
            );
        }
        fx.scraps(
            up(b.at, LOW),
            b.age,
            1.1,
            7,
            7.0,
            hex(0xf3e7c8),
            s.seed + 40 + b.i as u64,
        );
    }
}

/// The king now, over the basket at `c`, or nothing where it is not to be seen.
fn regal(s: &Strike, c: P, all: &[Bite], then: &After) -> Option<Regal> {
    if s.b < -2.6 || s.b > then.home {
        return None;
    }
    let dir = s.dir();
    // up, without a sound; on the eighth its hood snaps open, and its eyes; its tongue goes for the crown
    let rise = eio(s.on(-2.6, -1.85));
    let opens = pop(s.on(-1.65, -1.42));
    let bow = bump(s.on(-1.5, -1.1));
    let draws = eio(s.on(-0.7, -0.35));
    let lands = ring(s.since(CROWNED), 3.0, 0.3);
    let rest = (c.0 + 0.22 * sin(PI * s.b), c.1 - TALL * rise + 0.4 * (1.0 - rise));
    let mut r = Regal {
        at: (rest.0, rest.1 + 0.7 * bow + 0.2 * lands),
        k: lerp(0.72, 1.0, rise),
        roll: 0.06 * sin(PI * s.b),
        hood: lerp(0.12, 1.0, opens),
        jaw: 0.0,
        eyes: opens,
        tongue: bump(s.on(-1.5, -1.12)),
        // (down at the small one, and then at them)
        look: along((0.0, -1.0), (0.9 * dir, -0.2), eo(s.on(-1.0, -0.85))),
        lump: None,
    };
    if s.b < -0.35 {
        // it takes aim: over them it looms, and its mouth opens
        r.at = (r.at.0 + 1.1 * dir * draws, r.at.1 - 0.2 * draws);
        r.jaw = 0.55 * draws;
        r.roll += 0.16 * dir * draws;
        return Some(r);
    }
    // where its head is, and how tilted, with its mouth round a ball
    let held = |x: &Bite| {
        let lean = (x.at.0 - c.0).atan2_(c.1 - 1.0 - x.at.1);
        let lean = lean * lerp(0.95, 0.42, seg(lean.abs(), 0.95, 1.4));
        let down = polar((0.0, 0.0), PI / 2.0 + lean, MOUTHFUL * x.k);
        ((x.at.0 - down.0, x.at.1 - down.1), lean, x.k)
    };
    let drawn = ((r.at.0 + 1.1 * dir, r.at.1 - 0.2), r.roll + 0.16 * dir, 1.0);
    if s.b < then.last {
        // from one to the next, an eighth each
        let i = all.iter().position(|x| x.b > s.b).unwrap_or(0);
        let to = held(&all[i]);
        let (from, start) = if i == 0 {
            (drawn, -0.35)
        } else {
            (held(&all[i - 1]), all[i - 1].b + 0.1)
        };
        let u = seg(s.b, start, all[i].b);
        let go = if i == 0 { ei(u) } else { eio(u) };
        let p = along(from.0, to.0, go);
        r.at = (p.0, p.1 - 1.5 * bump(u));
        r.roll = lerp(from.1, to.1, go);
        r.k = lerp(from.2, to.2, go) + 0.12 * bump(u);
        let open = if i == 0 { 0.55 } else { 0.98 };
        r.jaw = lerp(open, 1.12, seg(u, 0.0, 0.5)) - 0.14 * ei(seg(u, 0.8, 1.0));
        return Some(r);
    }
    // the last one: let go; or chewed, and down it goes
    let end = &all[all.len() - 1];
    let (at, lean, k) = held(end);
    let gone = f64::from(end.gone);
    let age = s.b - end.b;
    let shut = if end.gone {
        pop(seg(age, 0.08, 0.36))
    } else {
        eo(seg(age, 0.2, 0.4))
    };
    let chews = gone * bump(4.0 * age - (4.0 * age).floor()) * seg(age, 0.2, 0.25) * (1.0 - seg(age, 0.74, 0.76));
    // (its head comes down as its mouth shuts: its chin stays where it was)
    let drops = polar((0.0, 0.0), PI / 2.0 + lean, 1.1 * k * shut.min(1.0) * gone);
    let there = (at.0 + drops.0, at.1 + drops.1 - 0.12 * chews);
    // back over its basket, and down into it
    let over = eio(s.on(then.back, then.back + 0.45));
    let sinks = ei(s.on(then.back + 0.4, then.home));
    let p = along(there, (c.0, c.1 - 3.4), over);
    r.at = (p.0, p.1 - 1.2 * bump(over) + 3.7 * sinks);
    r.roll = lerp(lean, 0.0, over);
    r.k = lerp(lerp(k, 1.0, over), 0.75, sinks);
    r.hood = lerp(1.0, 0.1, sinks);
    r.jaw = (1.0 - shut).max(0.0) + 0.16 * chews;
    r.look = (0.0, 0.0);
    r.eyes = 1.0 - 0.75 * gone * seg(age, 0.2, 0.3) * (1.0 - seg(age, 0.72, 0.8));
    r.tongue = gone * bump(seg(age, 0.72, 1.05));
    r.lump = (end.gone && age > 0.6 && age < 1.5).then_some(lerp(2.5, 12.0, seg(age, 0.6, 1.5)));
    Some(r)
}

/// The angle from straight up toward the right of a point `self` to the right and `up` above.
trait Lean {
    fn atan2_(self, up: f64) -> f64;
}

impl Lean for f64 {
    fn atan2_(self, up: f64) -> f64 {
        angle((0.0, 0.0), (up, self))
    }
}

/// The king from the front: its neck out of the basket at `c`, its hood, its head; the fangs over what it bites.
fn stands(fx: &mut Fx, r: &Regal, c: P) {
    let h = LOW + 0.3;
    // the neck: up out of the basket, and over to its head
    let room = (c.1 + 0.1 - r.at.1).max(0.0);
    let down = polar(r.at, PI / 2.0 + r.roll, 2.0 * r.k);
    let down = if room < 2.4 * r.k && (down.0 - c.0).abs() < 2.0 {
        (r.at.0, r.at.1 + 0.7 * room)
    } else {
        down
    };
    let far = dist(down, c);
    let line = smooth(
        &[
            (c.0, c.1 + 0.2),
            (c.0, c.1 - 0.3 * far.min(4.0)),
            along((c.0, c.1 - 0.3 * far.min(4.0)), down, 0.55),
            down,
            r.at,
        ],
        8,
    );
    let spine = Spine::new(&line);
    let neck = Snake {
        skin: &KING,
        thick: 0.82,
        long: 90.0,
        head: 1.0,
        hood: 0.0,
        jaw: 0.0,
        tongue: 0.0,
        nod: 0.0,
        h,
        glasses: false,
        shock: 0.0,
        lump: r.lump,
    };
    if spine.long() > 0.5 {
        let mut t = Tool::new(Place::page(h));
        neck.cuts(&mut t, &spine, (0.0, spine.long()), [false; 2]);
        fx.tool(t);
    }
    let place = Place::facing(up(r.at, h), r.roll).scaled(r.k, r.k);
    // (its hood ends where the basket begins)
    let fits = if (r.at.0 - c.0).abs() < 2.0 {
        (room / (5.8 * r.k)).clamp(0.05, 1.0)
    } else {
        1.0
    };
    hood(fx, place, r.hood, lerp(1.0, 0.7, r.jaw.min(1.0)).min(fits));
    // the mouth: what is in it lies on it
    let gape = 2.15 * r.jaw.max(0.0);
    let mut t = Tool::new(place);
    if gape > 0.05 {
        let edge = |x: f64, y0: f64| {
            [
                (-x, y0),
                (-x - 0.14, y0 - 0.5 * gape),
                (-0.78 * x, y0 - 0.9 * gape),
                (0.0, y0 - gape),
                (0.78 * x, y0 - 0.9 * gape),
                (x + 0.14, y0 - 0.5 * gape),
                (x, y0),
                (0.0, y0 + 0.12),
            ]
        };
        t.slab(&edge(1.4, -0.48), MOUTH).flat();
        t.slab(&edge(1.12, -0.56).map(|(x, y)| (x, y + 0.08 * gape)), THROAT)
            .flat();
    }
    // the chin
    let chin = |x: f64, y: f64| (x, y - gape);
    t.slab(
        &[
            chin(-1.46, -0.42),
            chin(-0.9, -0.72),
            chin(0.0, -0.84),
            chin(0.9, -0.72),
            chin(1.46, -0.42),
            chin(1.02, -1.2),
            chin(0.0, -1.52),
            chin(-1.02, -1.2),
        ],
        hex(0xc3d3fb),
    )
    .flat()
    .slab(
        &[
            chin(0.0, -0.84),
            chin(0.9, -0.72),
            chin(1.46, -0.42),
            chin(1.02, -1.2),
            chin(0.0, -1.52),
        ],
        HOOD[1],
    )
    .flat();
    if gape > 0.6 {
        for x in [-0.72, 0.72] {
            t.slab(&[chin(x - 0.17, -0.74), chin(x + 0.17, -0.74), chin(x, -0.28)], FANG)
                .flat();
        }
    }
    fx.tool(t);
    if r.tongue > 0.05 {
        let l = 1.5 * r.tongue;
        let mut t = Tool::new(place);
        for x in [-1.0, 1.0] {
            t.taper(
                &[
                    (0.0, -0.72 - 0.3 * gape),
                    (0.0, -0.8 - 0.62 * l - 0.3 * gape),
                    (0.3 * x * r.tongue, -0.8 - l - 0.3 * gape),
                ],
                0.13 * r.k,
                0.06 * r.k,
                hex(0xff3b5e),
            )
            .flat();
        }
        fx.tool(t);
    }
    face_on(fx, place, r);
    // its fangs hang over what it bites
    let long = lerp(0.72, 1.55, r.jaw.min(1.0));
    let mut t = Tool::new(Place::facing(up(r.at, if r.jaw > 0.5 { MID + 0.05 } else { h }), r.roll).scaled(r.k, r.k));
    for x in [-1.0, 1.0] {
        let at = lerp(0.52, 0.93, r.jaw.min(1.0)) * x;
        t.slab(
            &[
                (at - 0.24, -0.5),
                (at + 0.24, -0.5),
                (at + 0.1 * x - 0.08 * x, -0.55 - 0.62 * long),
                (at - 0.14 * x, -0.5 - long),
            ],
            FANG,
        )
        .flat();
    }
    fx.tool(t);
}

/// The king's hood from the front, `open` wide, `tall` high: a shield of cut glass, its pale belly down the middle.
fn hood(fx: &mut Fx, place: Place, open: f64, tall: f64) {
    const EDGE: [P; 9] = [
        (0.7, 1.15),
        (1.95, 1.2),
        (3.0, 0.45),
        (3.55, -0.75),
        (3.5, -1.95),
        (2.95, -3.1),
        (2.1, -4.15),
        (1.25, -5.0),
        (0.84, -5.8),
    ];
    const BREAST: [f64; 9] = [0.6, 1.0, 1.35, 1.5, 1.5, 1.35, 1.12, 0.9, 0.72];
    let open = open.max(0.0);
    let edge = |i: usize, side: f64| {
        (
            side * lerp(0.84, EDGE[i].0, open).min(EDGE[i].0.max(0.84)),
            EDGE[i].1 * tall,
        )
    };
    let breast = |i: usize, side: f64| {
        (
            side * lerp(0.6, BREAST[i], open.min(1.0)).min(edge(i, 1.0).0),
            EDGE[i].1 * tall,
        )
    };
    let mut t = Tool::new(place);
    let mut all: Vec<P> = (0..9).map(|i| edge(i, 1.0)).collect();
    all.extend((0..9).rev().map(|i| edge(i, -1.0)));
    t.slab(&all, HOOD[1]);
    for (side, tones) in [(-1.0, [HOOD[0], HOOD[1]]), (1.0, [HOOD[2], HOOD[3]])] {
        for i in 0..8 {
            t.slab(&[breast(i, side), edge(i, side), edge(i + 1, side)], tones[i % 2])
                .flat();
            t.slab(
                &[breast(i, side), edge(i + 1, side), breast(i + 1, side)],
                tones[(i + 1) % 2],
            )
            .flat();
        }
    }
    let mut middle: Vec<P> = (0..9).map(|i| breast(i, 1.0)).collect();
    middle.extend((0..9).rev().map(|i| breast(i, -1.0)));
    t.slab(&middle, BELLY).flat();
    fx.tool(t);
    // its belly's scales, right across
    for i in 0..6 {
        let y = -1.55 - 0.78 * f64::from(i);
        let k = EDGE.iter().position(|e| e.1 <= y).unwrap_or(8).max(1);
        let u = seg(y, EDGE[k - 1].1, EDGE[k].1);
        let x = lerp(breast(k - 1, 1.0).0, breast(k, 1.0).0, u) - 0.1;
        let pts: Vec<(P, f64)> = [(-x, y + 0.1), (0.0, y - 0.12), (x, y + 0.1)]
            .iter()
            .map(|&(x, y)| (place.point((x, y * tall)), 0.055))
            .collect();
        fx.band(place.at.2, pts, SCALES, 0.0, false, 1.0);
    }
}

/// The king's head from the front without its chin: brow, cheeks and nose cut like a stone, and its eyes.
fn face_on(fx: &mut Fx, place: Place, r: &Regal) {
    let mut t = Tool::new(place);
    t.slab(
        &[
            (-1.54, -0.4),
            (-1.66, 0.45),
            (-1.12, 1.3),
            (1.12, 1.3),
            (1.66, 0.45),
            (1.54, -0.4),
            (0.92, -0.68),
            (0.0, -0.8),
            (-0.92, -0.68),
        ],
        KING.mid,
    )
    .slab(&[(-1.12, 1.3), (1.12, 1.3), (0.44, 0.36), (-0.44, 0.36)], hex(0xdfe9ff))
    .flat()
    .slab(
        &[(-0.44, 0.36), (0.44, 0.36), (0.66, -0.74), (0.0, -0.8), (-0.66, -0.74)],
        hex(0xf7faff),
    )
    .flat()
    .slab(&[(-1.12, 1.3), (-0.44, 0.36), (-1.66, 0.45)], hex(0xb9ccfb))
    .flat()
    .slab(
        &[
            (-1.66, 0.45),
            (-0.44, 0.36),
            (-0.66, -0.74),
            (-0.92, -0.68),
            (-1.54, -0.4),
        ],
        hex(0x9db5f4),
    )
    .flat()
    .slab(&[(1.12, 1.3), (0.44, 0.36), (1.66, 0.45)], HOOD[1])
    .flat()
    .slab(
        &[(1.66, 0.45), (0.44, 0.36), (0.66, -0.74), (0.92, -0.68), (1.54, -0.4)],
        HOOD[2],
    )
    .flat();
    for x in [-1.0, 1.0] {
        let e = |a: f64, b: f64| (x * a, b);
        let open = r.eyes.clamp(0.0, 1.05);
        t.slab(
            &[e(0.3, -0.02), e(0.42, 0.34), e(1.5, 0.86), e(1.56, 0.3), e(1.0, -0.2)],
            INK,
        )
        .flat();
        if open <= 0.15 {
            t.slab(
                &[e(0.42, 0.06), e(0.5, 0.3), e(1.42, 0.74), e(1.45, 0.4), e(0.98, 0.0)],
                hex(0x86a2f2),
            )
            .flat();
        } else {
            let y = |v: f64| lerp(0.12, v, open);
            t.slab(
                &[
                    e(0.42, y(0.02)),
                    e(0.5, y(0.26)),
                    e(1.42, y(0.68)),
                    e(1.45, y(0.3)),
                    e(0.98, y(-0.09)),
                ],
                hex(0xffdf3a),
            )
            .flat();
            let c = (0.95 * x + 0.24 * r.look.0, 0.2 + 0.1 * r.look.1);
            t.oval(c, 0.12, 0.3 * open, INK).flat();
        }
        t.slab(&[e(0.22, 0.24), e(0.3, 0.56), e(1.62, 1.12), e(1.72, 0.74)], HOOD[3])
            .flat();
        t.oval((0.24 * x, -0.42), 0.09, 0.07, INK).flat();
    }
    fx.tool(t);
}

/// The crown, the middle of its lower rim at `at`: gold, five points, a pearl on each.
fn crown(fx: &mut Fx, at: P3, k: f64, roll: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.slab(
        &[
            (-1.0, -0.12),
            (-1.2, 1.0),
            (-0.62, 0.52),
            (0.0, 1.22),
            (0.62, 0.52),
            (1.2, 1.0),
            (1.0, -0.12),
            (0.5, -0.24),
            (-0.5, -0.24),
        ],
        GOLD,
    )
    .slab(
        &[
            (-1.0, -0.12),
            (-0.5, -0.24),
            (0.5, -0.24),
            (1.0, -0.12),
            (1.05, 0.18),
            (0.5, 0.05),
            (-0.5, 0.05),
            (-1.05, 0.18),
        ],
        hex(0xffe795),
    )
    .flat()
    .slab(
        &[
            (0.0, 1.22),
            (0.62, 0.52),
            (1.2, 1.0),
            (1.05, 0.18),
            (0.5, 0.05),
            (0.0, 0.05),
        ],
        mix(GOLD, GOLD_LO, 0.35),
    )
    .flat();
    for (x, y) in [(-1.2, 1.02), (0.0, 1.26), (1.2, 1.02)] {
        t.dot((x, y), 0.17 * k, WHITE);
    }
    t.dot((0.0, 0.32), 0.17 * k, hex(0xe8315a));
    for x in [-0.62, 0.62] {
        t.dot((x, 0.28), 0.12 * k, hex(0x3fd6c6));
    }
    fx.tool(t);
}

/// Where the small one's head is, seen from the basket at `c`: up out of it, a jab at every hiss, and down again; with
/// it, how far out it is.
fn small_head(s: &Strike, c: P, all: &[Bite], then: &After) -> (P, f64) {
    let dir = s.dir();
    let out = pop(s.on(-3.5, -3.2)) * (1.0 - ei(s.on(then.goes, then.goes + 0.25)));
    let jab = |b: f64| bump(s.on(b - 0.12, b + 0.3));
    let hiss = 0.35 * (jab(-3.0) + jab(then.home + 0.5)) + 0.55 * all.iter().map(|x| jab(x.b)).fold(0.0, f64::max);
    let sway = 0.16 * sin(PI * s.b);
    ((c.0 + sway + dir * hiss, c.1 - 1.55 * out + 0.35 + 0.18 * hiss), out)
}

/// The snake one expects of a piccolo. It hisses, nobody cares; behind it the king rises and everybody shakes. With
/// every bite of the king's it bites, too.
fn small_one(fx: &mut Fx, s: &Strike, c: P, all: &[Bite], then: &After) {
    let (p, out) = small_head(s, c, all, then);
    if out < 0.05 {
        return;
    }
    let dir = s.dir();
    let lick = |b: f64| bump(s.on(b - 0.1, b + 0.4));
    let tongue = lick(-3.0) + lick(then.home + 0.5) + all.iter().map(|x| lick(x.b)).fold(0.0, f64::max);
    // (its crown is gone: it looks up after it)
    let sees = eo(s.on(-1.35, -1.2)) * (1.0 - eo(s.on(-0.4, -0.2)));
    let h = LOW + 0.5;
    let mut t = Tool::new(Place::page(h));
    let at = |x: f64, y: f64| (p.0 + x, p.1 - y);
    t.taper(
        &[(c.0, c.1 + 0.3), along((c.0, c.1 + 0.1), p, 0.5), p],
        0.3,
        0.26,
        KING.mid,
    );
    // its hood, as wide as it can
    let w = 0.86;
    t.slab(
        &[
            at(0.0, 0.3),
            at(w, -0.05),
            at(0.8 * w, -0.5),
            at(0.0, -1.1),
            at(-0.8 * w, -0.5),
            at(-w, -0.05),
        ],
        HOOD[1],
    )
    .slab(
        &[at(0.0, 0.3), at(-w, -0.05), at(-0.8 * w, -0.5), at(0.0, -1.1)],
        HOOD[0],
    )
    .flat();
    if tongue > 0.05 {
        let l = 0.75 * tongue.min(1.0);
        for y in [-0.16, 0.16] {
            t.taper(
                &[
                    at(0.2 * dir, -0.05),
                    at(dir * (0.25 + 0.6 * l), -0.12),
                    at(dir * (0.25 + l), -0.12 + y),
                ],
                0.08,
                0.05,
                hex(0xff3b5e),
            )
            .flat();
        }
    }
    t.slab(
        &[
            at(-0.5, 0.42),
            at(0.5, 0.42),
            at(0.6, 0.1),
            at(0.34, -0.24),
            at(0.0, -0.34),
            at(-0.34, -0.24),
            at(-0.6, 0.1),
        ],
        hex(0xeef4ff),
    );
    // two round eyes on the enemy; and up
    for x in [-0.25, 0.25] {
        let r = 0.2 + 0.1 * sees;
        let e = at(x, 0.1 + 0.14 * sees);
        t.oval(e, r + 0.05, r + 0.05, INK)
            .flat()
            .oval(e, r, r, WHITE)
            .flat()
            .oval((e.0 + 0.09 * dir * (1.0 - sees), e.1 - 0.12 * sees), 0.1, 0.1, INK)
            .flat();
    }
    fx.tool(t);
}

/// The crown: on the small one, far too big; hooked by a tongue, thrown up, and down on the head it was made for. It is
/// too wide for the basket, and so the small one has it again.
fn crown_goes(fx: &mut Fx, s: &Strike, c: P, king: Option<&Regal>, then: &After) {
    if s.b < -3.75 {
        return;
    }
    let (p, out) = small_head(s, c, &bites(s), then);
    let dir = s.dir();
    // on the small one's head, slipping about
    let rise = pop(s.on(-3.75, -3.4));
    let y = lerp(c.1 + 0.4, p.1 - 0.52, out.max(0.35 * rise * (1.0 - s.on(0.0, 1.0))));
    let small = (p.0, y);
    let slips = 0.16 * sin(PI * s.b + 0.6);
    let taken = s.on(-1.38, CROWNED);
    let Some(r) = king.filter(|_| taken > 0.0) else {
        let bounce = 0.35 * ring(s.since(then.home), 3.0, 0.3);
        let size = 0.98 * out.max(rise * f64::from(s.b < -3.0)).min(1.0);
        if size > 0.05 {
            crown(fx, up((small.0, small.1 - bounce.max(0.0)), LOW + 0.6), size, slips);
        }
        return;
    };
    let brow = |k: f64| polar(r.at, -PI / 2.0 + r.roll, k * r.k);
    if taken < 1.0 {
        let q = along((c.0, c.1 - 1.9), brow(1.24), eio(taken));
        let side = -dir * 2.9 * bump(taken);
        crown(
            fx,
            up((q.0 + side, q.1 - 1.2 * bump(taken)), MID + 2.0),
            1.0,
            -dir * TAU * eio(taken),
        );
        return;
    }
    let lands = s.since(CROWNED);
    let on = brow(1.24);
    // (going down it stays on what is already in the basket)
    let left = s.b > then.back + 0.4 && on.1 > small.1;
    crown(
        fx,
        up(if left { small } else { on }, LOW + 0.6),
        r.k.max(0.98 * f64::from(left)),
        r.roll + 0.05 * ring(lands, 3.0, 0.4),
    );
    // a perfect fit
    let gleam = bump(seg(lands, 0.02, 0.4));
    if gleam > 0.05 {
        let g = polar(brow(2.0), -PI / 2.0 + 0.7 * -dir, 0.9);
        let mut t = Tool::new(Place::facing(up(g, HIGH_UP), 0.6 * lands));
        let pts: Vec<P> = (0..8)
            .map(|i| {
                polar(
                    (0.0, 0.0),
                    f64::from(i) * TAU / 8.0,
                    if i % 2 == 0 { gleam } else { 0.2 * gleam },
                )
            })
            .collect();
        t.slab(&pts, WHITE).flat();
        fx.tool(t);
    }
}

/// Over all of it.
const HIGH_UP: f64 = 4.0;

/// What stays: the two holes of its fangs in the paper beside each ball it has bitten.
fn fangs(fx: &mut Fx, s: &Strike) {
    for (i, x) in bites(s).iter().enumerate() {
        let open = pop(seg(s.b, x.b, x.b + 0.12));
        if open < 0.05 || !fx.seen(x.at, 3.0) {
            continue;
        }
        for (j, side) in [-1.0, 1.0].into_iter().enumerate() {
            let p = (x.at.0 + side * 1.62, x.at.1 + 0.25);
            let seed = s.seed + (2 * i + j) as u64;
            fx.cracks(p, 1.3 * open, 5, open.min(1.0), 0.7, seed);
            fx.hole(&blob(p, 0.4 * open, 0.8, seed), seed);
        }
    }
}
