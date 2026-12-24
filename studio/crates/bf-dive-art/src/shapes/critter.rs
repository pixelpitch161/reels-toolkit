//! A kit for little animals and helpers: a [`Critter`] is put together from a few chunky balls and limbs, and is seen
//! rightly from whichever side it shows. [`dog`] and [`bird`] are made of it.

use bf_core::dmath;
use bf_picture::camera::V3;
use bf_picture::dive::air::P3;
use bf_picture::dive::fx::{Fx, Place, Tool, WHITE, lerp, seg};
use bf_picture::dive::pen::mix;

use super::wave;

/// How much the picture shows of a height, and of a way toward the viewer: a little more from the front than the
/// stage, so that a face can be seen.
const HIGH: f64 = 0.88;
const DEEP: f64 = 0.475;
/// The dark line round each part.
const LINE: f64 = 1.7;

/// An animal or a helper. Every point of it is `(ahead, right, up)`: how far before the middle between its feet, how
/// far to its right hand and how high, in floor units (a fighter's ball is 84 high). What lies nearer to the viewer
/// hides what is behind it, by itself: add the parts in any order.
///
/// ```ignore
/// let mut c = Critter::new(walk.at, walk.way, 1.0);
/// c.legs(&[(16.0, 9.0), (-16.0, 9.0)], 24.0, 5.0, walk.run(2.0), BROWN, DARK) // pairs of legs, hip high
///     .limb((-16.0, 0.0, 32.0), (16.0, 0.0, 34.0), 15.0, 16.0, BROWN) // its body
///     .ball((30.0, 0.0, 54.0), 15.0, BROWN) // its head
///     .eyes((40.0, 7.0, 60.0), 6.0, s.mid(foe), b);
/// c.draw(fx);
/// ```
#[derive(Clone, Debug)]
pub struct Critter {
    at: P3,
    way: f64,
    size: f64,
    roll: f64,
    pitch: f64,
    /// Where the points given now are counted from, how far that is turned to its right and nods down.
    from: (P3, f64, f64),
    bits: Vec<(f64, Bit)>,
}

/// A part, as it is seen: on the page.
#[derive(Clone, Debug)]
enum Bit {
    Limb(Vec<P3>, f64, f64, V3, bool),
    Plate(Vec<P3>, V3),
    /// A round disc: points round its edge, and as many round its outline.
    Disc(Vec<P3>, Vec<P3>, V3),
    /// An eye: its middle, how big, where its dark goes (0: straight at the viewer), and how far it is open.
    Eye(P3, f64, (f64, f64), f64),
}

impl Critter {
    /// Nothing yet, with its feet at `at`, looking `way` over the floor.
    pub fn new(at: P3, way: f64, size: f64) -> Critter {
        Critter {
            at,
            way,
            size,
            roll: 0.0,
            pitch: 0.0,
            from: ((0.0, 0.0, 0.0), 0.0, 0.0),
            bits: Vec::new(),
        }
    }

    /// All of it leans by `roll` on the screen (clockwise), and is tipped forward by `pitch` (back: less than 0),
    /// about its feet.
    pub fn leaning(&mut self, roll: f64, pitch: f64) -> &mut Critter {
        (self.roll, self.pitch) = (roll, pitch);
        self
    }

    /// The points that follow are counted from point `p` of its body, turned to its right by `turn` and nodding down
    /// by `nod`: for a head. `from((0.0, 0.0, 0.0), 0.0, 0.0)` is its body again.
    pub fn from(&mut self, p: P3, turn: f64, nod: f64) -> &mut Critter {
        self.from = (p, turn, nod);
        self
    }

    /// The point `p`, given as the others are, of its body.
    fn own(&self, p: P3) -> P3 {
        let (o, turn, nod) = self.from;
        let (a, h) = turn2((p.0, p.2), -nod);
        let (a, r) = turn2((a, p.1), turn);
        (o.0 + a, o.1 + r, o.2 + h)
    }

    /// Where a point of its body is on the page, and how near to the viewer.
    fn seen(&self, p: P3) -> ((f64, f64), f64) {
        let (a, h) = turn2((p.0, p.2), -self.pitch);
        let (co, si) = (dmath::cos(self.way), dmath::sin(self.way));
        let (x, y) = (a * co - p.1 * si, a * si + p.1 * co);
        ((x, HIGH * h - DEEP * y), HIGH * y + DEEP * h)
    }

    fn near(&self, p: P3) -> f64 {
        self.seen(p).1
    }

    /// Where point `p` of it is seen in the world: to put something on its back or in its beak.
    pub fn spot(&self, p: P3) -> P3 {
        let (x, y) = self.seen(self.own(p)).0;
        Place::facing(self.at, self.roll).point((self.size * x, self.size * y))
    }

    // ---- its parts

    /// A ball.
    pub fn ball(&mut self, p: P3, r: f64, col: V3) -> &mut Critter {
        self.bend(&[p, p], r, r, col)
    }

    /// A fat limb from `p` to `q`, `r0` in radius there and `r1` here: a body, a neck, an arm, a beak.
    pub fn limb(&mut self, p: P3, q: P3, r0: f64, r1: f64, col: V3) -> &mut Critter {
        self.bend(&[p, q], r0, r1, col)
    }

    /// A limb through these points.
    pub fn bend(&mut self, pts: &[P3], r0: f64, r1: f64, col: V3) -> &mut Critter {
        let pts: Vec<P3> = pts.iter().map(|&p| self.own(p)).collect();
        let near = pts.iter().map(|&p| self.near(p)).sum::<f64>() / pts.len().max(1) as f64;
        self.bits.push((near, Bit::Limb(pts, r0, r1, col, true)));
        self
    }

    /// A round patch without a line on what lies under it: a cow's spot, a cheek, a white belly.
    pub fn patch(&mut self, p: P3, r: f64, col: V3) -> &mut Critter {
        let p = self.own(p);
        self.bits
            .push((self.near(p) + 0.5 * r, Bit::Limb(vec![p, p], r, r, col, false)));
        self
    }

    /// A flat piece with these corners: a fin, a comb, a wing of your own.
    pub fn plate(&mut self, pts: &[P3], col: V3) -> &mut Critter {
        let pts: Vec<P3> = pts.iter().map(|&p| self.own(p)).collect();
        let near = pts.iter().map(|&p| self.near(p)).sum::<f64>() / pts.len().max(1) as f64;
        self.bits.push((near, Bit::Plate(pts, col)));
        self
    }

    /// A round disc, `r` in radius round `p`, whose flat side looks the way `face` (ahead, right, up): a cymbal, a
    /// wheel, a shield, the side of a snail's shell.
    pub fn disc(&mut self, p: P3, face: P3, r: f64, col: V3) -> &mut Critter {
        // two ways across it
        let long = |v: P3| (v.0 * v.0 + v.1 * v.1 + v.2 * v.2).sqrt().max(1e-9);
        let one = |v: P3| (v.0 / long(v), v.1 / long(v), v.2 / long(v));
        let cross = |a: P3, b: P3| (a.1 * b.2 - a.2 * b.1, a.2 * b.0 - a.0 * b.2, a.0 * b.1 - a.1 * b.0);
        let n = one(face);
        let side = if n.2.abs() < 0.9 {
            (0.0, 0.0, 1.0)
        } else {
            (1.0, 0.0, 0.0)
        };
        let u = one(cross(n, side));
        let v = cross(n, u);
        let round = |r: f64| -> Vec<P3> {
            (0..18)
                .map(|i| {
                    let a = f64::from(i) * dmath::TAU / 18.0;
                    let (x, y) = (r * dmath::cos(a), r * dmath::sin(a));
                    self.own((
                        p.0 + u.0 * x + v.0 * y,
                        p.1 + u.1 * x + v.1 * y,
                        p.2 + u.2 * x + v.2 * y,
                    ))
                })
                .collect()
        };
        let bit = Bit::Disc(round(r), round(r + LINE), col);
        self.bits.push((self.near(self.own(p)), bit));
        self
    }

    /// The last part lies `by` nearer to the viewer than it would (or farther: less than 0), if it hides the wrong
    /// thing.
    pub fn nearer(&mut self, by: f64) -> &mut Critter {
        if let Some(b) = self.bits.last_mut() {
            b.0 += by;
        }
        self
    }

    /// Two eyes, `r` in radius, at `p` and on the other side of its face, that look at the point `at` of the world
    /// and blink now and then as the beats `b` go by.
    pub fn eyes(&mut self, p: P3, r: f64, at: P3, b: f64) -> &mut Critter {
        let open = if (b + 1.1).rem_euclid(4.3) < 0.16 { 0.0 } else { 1.0 };
        self.eyes_open(p, r, at, open)
    }

    /// The same, `open` so far (0 shut, 1 open).
    pub fn eyes_open(&mut self, p: P3, r: f64, at: P3, open: f64) -> &mut Critter {
        let me = self.at;
        let to = (at.0 - me.0, at.1 - me.1, at.2 - me.2 - 40.0 * self.size);
        let (x, y) = (to.0, HIGH * to.2 - DEEP * to.1);
        let far = (to.0 * to.0 + to.1 * to.1 + to.2 * to.2).sqrt().max(1.0);
        for side in [-1.0, 1.0] {
            let p = self.own((p.0, side * p.1, p.2));
            let look = (0.42 * x / far, 0.42 * y / far);
            self.bits.push((self.near(p) + 0.15 * r, Bit::Eye(p, r, look, open)));
        }
        self
    }

    /// Pairs of legs, each pair at `(how far ahead, how far to the side)`, from its hips `high` over the ground down,
    /// `r` thick, with shoes, hooves or paws of `shoe`. `(run, much)`: see [`Walk::run`](super::Walk::run); `(b,
    /// 0.0)` stands, `(b, 1.0)` marks time. The first pair goes against the second, as animals trot.
    pub fn legs(
        &mut self,
        pairs: &[(f64, f64)],
        high: f64,
        r: f64,
        (run, much): (f64, f64),
        col: V3,
        shoe: V3,
    ) -> &mut Critter {
        for (i, &(a, side)) in pairs.iter().enumerate() {
            for (k, side) in [-side, side].into_iter().enumerate() {
                let u = run + 0.5 * ((i + k) % 2) as f64;
                let step = 0.55 * high * much * wave(u);
                let lift = 0.4 * high * much * wave(u + 0.25).max(0.0);
                let foot = (a + step, side, 0.9 * r + lift);
                let hip = (a, 0.8 * side, high);
                let knee = (a + 0.6 * step + 0.2 * lift, 0.9 * side, 0.5 * high + 0.6 * lift);
                self.bend(&[hip, knee, foot], 1.1 * r, r, col)
                    .nearer(-0.5 * high * DEEP);
                self.limb(foot, (foot.0 + 0.9 * r, side, foot.2), 1.15 * r, 1.15 * r, shoe);
            }
        }
        self
    }

    /// Two wings from the shoulders at `p` and on its other side, `long` and `wide`; `open` from 0 (folded at its
    /// sides) to 1 (spread), and then up (`flap` 1) or down (-1): `(2.0 * b).sin()`.
    pub fn wings(&mut self, p: P3, (long, wide): (f64, f64), open: f64, flap: f64, col: V3) -> &mut Critter {
        // its edge, with three feathers at the back: how far out, how far ahead
        const EDGE: [(f64, f64); 9] = [
            (0.0, 0.5),
            (0.55, 0.62),
            (1.0, 0.16),
            (0.94, -0.28),
            (0.76, -0.2),
            (0.7, -0.52),
            (0.48, -0.36),
            (0.38, -0.62),
            (0.0, -0.5),
        ];
        let (co, si) = (dmath::cos(0.95 * flap), dmath::sin(0.95 * flap));
        for side in [-1.0, 1.0] {
            let at = |(u, v): (f64, f64)| {
                let (u, v) = (u * long, v * wide);
                // folded it lies along its side, its tip to the back and down
                let shut = (
                    p.0 + 0.4 * wide - 0.86 * u,
                    side * (p.1 + 3.0),
                    p.2 + 0.8 * v - 0.28 * u,
                );
                let spread = (p.0 + v - 0.12 * u, side * (p.1 + u * co), p.2 + u * si);
                (
                    lerp(shut.0, spread.0, open),
                    lerp(shut.1, spread.1, open),
                    lerp(shut.2, spread.2, open),
                )
            };
            let pts: Vec<P3> = EDGE.iter().map(|&e| at(e)).collect();
            self.plate(&pts, col).nearer(4.0 * (1.0 - open));
            let small: Vec<P3> = [(0.0, 0.36), (0.5, 0.44), (0.72, 0.12), (0.4, -0.12), (0.0, -0.14)]
                .iter()
                .map(|&e| at(e))
                .collect();
            let near = small.iter().map(|&q| self.near(self.own(q))).sum::<f64>() / small.len() as f64;
            let own: Vec<P3> = small.iter().map(|&q| self.own(q)).collect();
            self.bits.push((near + 5.0, Bit::Plate(own, mix(col, WHITE, 0.4))));
        }
        self
    }

    /// Two ears from `p` and the other side of its head, `long`, `r` thick at the foot and `tip` at the end; they
    /// stand up, or hang to the side by `hang` (0 upright, 1 level, 2 down). Inside they are `inner`.
    pub fn ears(&mut self, p: P3, long: f64, (r, tip): (f64, f64), hang: f64, col: V3, inner: V3) -> &mut Critter {
        let (co, si) = (dmath::cos(hang * dmath::PI / 2.0), dmath::sin(hang * dmath::PI / 2.0));
        for side in [-1.0, 1.0] {
            let at = |u: f64, a: f64| {
                (
                    p.0 + a,
                    side * (p.1 + long * u * (0.25 + 0.75 * si)),
                    p.2 + long * u * co,
                )
            };
            self.limb(at(0.0, 0.0), at(1.0, 0.0), r, tip, col);
            let (a, b) = (self.own(at(0.2, 0.5 * r)), self.own(at(0.8, 0.5 * tip)));
            let near = 0.5 * (self.near(a) + self.near(b)) + 0.5;
            self.bits
                .push((near, Bit::Limb(vec![a, b], 0.55 * r, 0.5 * tip, inner, false)));
        }
        self
    }

    /// A tail from `p`, `long`, that rises by the angle `rise` and swings to its sides by `wag` (-1 to 1), from `r0`
    /// to `r1` thick.
    pub fn tail(&mut self, p: P3, long: f64, rise: f64, wag: f64, (r0, r1): (f64, f64), col: V3) -> &mut Critter {
        let pts: Vec<P3> = (0..=4)
            .map(|i| {
                let u = f64::from(i) / 4.0;
                let a = rise * (0.5 + 0.8 * u);
                (
                    p.0 - long * u * dmath::cos(a),
                    p.1 + 0.7 * long * wag * u * u,
                    p.2 + long * u * dmath::sin(a),
                )
            })
            .collect();
        self.bend(&pts, r0, r1, col)
    }

    // ---- and all of it

    /// Draws it, with its shadow.
    pub fn draw(&self, fx: &mut Fx) {
        if self.size < 0.05 {
            return;
        }
        let mut bits: Vec<&(f64, Bit)> = self.bits.iter().collect();
        bits.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut t = Tool::sized(Place::facing(self.at, self.roll), self.size);
        let page = |p: &P3| self.seen(*p).0;
        let dark = |c: V3| c.map(|v| 0.34 * v);
        for (_, bit) in bits {
            match bit {
                Bit::Limb(pts, r0, r1, col, line) => {
                    let pts: Vec<(f64, f64)> = pts.iter().map(page).collect();
                    let (a, z) = (pts[0], pts[pts.len() - 1]);
                    if (a.0 - z.0).abs() + (a.1 - z.1).abs() < 0.6 {
                        if *line {
                            t.dot(a, r0.max(*r1) + LINE, dark(*col)).flat();
                        }
                        t.dot(a, r0.max(*r1), *col);
                    } else {
                        if *line {
                            t.taper(&pts, r0 + LINE, r1 + LINE, dark(*col)).flat();
                        }
                        t.taper(&pts, *r0, *r1, *col);
                    }
                }
                Bit::Plate(pts, col) => {
                    let pts: Vec<(f64, f64)> = pts.iter().map(page).collect();
                    for l in 0..pts.len() {
                        t.rod(pts[l], pts[(l + 1) % pts.len()], LINE, dark(*col)).flat();
                    }
                    t.slab(&pts, *col);
                }
                Bit::Disc(pts, out, col) => {
                    let pts: Vec<(f64, f64)> = pts.iter().map(page).collect();
                    let out: Vec<(f64, f64)> = out.iter().map(page).collect();
                    t.slab(&out, dark(*col)).flat();
                    // (on its edge it is still a line)
                    let far = |i: usize| dmath::hypot(out[i].0 - out[i + 9].0, out[i].1 - out[i + 9].1);
                    let i = (0..9).max_by(|&a, &b| far(a).total_cmp(&far(b))).unwrap_or(0);
                    t.rod(out[i], out[i + 9], LINE, dark(*col)).flat();
                    t.slab(&pts, *col);
                }
                Bit::Eye(p, r, look, open) => {
                    let c = page(p);
                    if *open < 0.25 {
                        t.rod((c.0 - 0.9 * r, c.1), (c.0 + 0.9 * r, c.1), 1.5, [30.0, 24.0, 40.0])
                            .flat();
                        continue;
                    }
                    t.oval(c, r + 1.2, (r + 1.2) * open, [30.0, 24.0, 40.0]).flat();
                    t.oval(c, *r, r * open, [252.0, 250.0, 255.0]).flat();
                    let d = (c.0 + r * look.0, c.1 + r * look.1 * open);
                    t.oval(d, 0.56 * r, 0.56 * r * open, [28.0, 22.0, 40.0]).flat();
                    if *r > 5.0 {
                        t.dot((d.0 - 0.18 * r, d.1 + 0.2 * r), 0.17 * r, WHITE).flat();
                    }
                }
            }
        }
        fx.tool(t);
    }
}

fn turn2((x, y): (f64, f64), a: f64) -> (f64, f64) {
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    (x * c - y * s, x * s + y * c)
}

/// A dog as high as two thirds of a ball that trots by `run` ([`Walk::run`](super::Walk::run)), looks at `look` and
/// wags its tail with the beats: a pattern for whatever has four legs.
pub fn dog(at: P3, way: f64, size: f64, run: (f64, f64), look: P3, b: f64) -> Critter {
    const COAT: V3 = [232.0, 158.0, 72.0];
    const DARK: V3 = [120.0, 66.0, 40.0];
    const CREAM: V3 = [255.0, 236.0, 204.0];
    let bob = 2.0 * run.1 * wave(2.0 * run.0).abs();
    let mut c = Critter::new(at, way, size);
    c.legs(&[(17.0, 9.0), (-17.0, 9.0)], 24.0 + bob, 5.4, run, COAT, CREAM)
        .limb((-17.0, 0.0, 30.0 + bob), (16.0, 0.0, 33.0 + bob), 14.0, 15.5, COAT)
        .patch((20.0, 0.0, 26.0 + bob), 10.0, CREAM)
        .tail(
            (-27.0, 0.0, 38.0 + bob),
            26.0,
            1.0,
            0.8 * wave(2.0 * b),
            (5.0, 3.6),
            COAT,
        )
        .from((30.0, 0.0, 56.0 + bob), 0.0, 0.06 * wave(b))
        .ball((0.0, 0.0, 0.0), 17.0, COAT)
        .limb((12.0, 0.0, -5.0), (22.0, 0.0, -6.0), 9.0, 7.5, CREAM)
        .ball((29.0, 0.0, -2.0), 4.6, [40.0, 30.0, 44.0])
        .eyes((11.0, 8.5, 6.0), 6.2, look, b)
        .ears((-3.0, 12.0, 11.0), 21.0, (6.5, 7.0), 1.65, DARK, DARK);
    c
}

/// A bird as big as a goose that walks by `run`, its wings `open` (0 to 1) and beating by `flap` (-1 to 1): a pattern
/// for whatever has wings.
pub fn bird(at: P3, way: f64, size: f64, run: (f64, f64), (open, flap): (f64, f64), look: P3, b: f64) -> Critter {
    const FEATHERS: V3 = [246.0, 244.0, 252.0];
    const BILL: V3 = [255.0, 148.0, 36.0];
    let bob = 2.0 * run.1 * wave(run.0).abs();
    let mut c = Critter::new(at, way, size);
    c.legs(&[(2.0, 8.0)], 20.0, 3.6, run, BILL, BILL)
        .limb((-14.0, 0.0, 34.0 + bob), (10.0, 0.0, 32.0 + bob), 14.0, 17.0, FEATHERS)
        .plate(
            &[
                (-24.0, -9.0, 42.0),
                (-44.0, -7.0, 50.0),
                (-44.0, 7.0, 50.0),
                (-24.0, 9.0, 42.0),
            ],
            FEATHERS,
        )
        .bend(
            &[(16.0, 0.0, 42.0 + bob), (24.0, 0.0, 56.0), (22.0, 0.0, 72.0)],
            9.5,
            8.0,
            FEATHERS,
        )
        .wings((6.0, 13.0, 42.0 + bob), (46.0, 30.0), open, flap, FEATHERS)
        .from((24.0, 0.0, 80.0), 0.0, 0.0)
        .ball((0.0, 0.0, 0.0), 12.0, FEATHERS)
        .limb((9.0, 0.0, -2.0), (24.0, 0.0, -5.0), 6.0, 3.6, BILL)
        .eyes((5.0, 7.0, 4.0), 5.4, look, b);
    c
}

/// How far a wing is up (1) or down (-1) after `beats`, `n` strokes to a beat: quick down, slower up.
pub fn flaps(beats: f64, n: f64) -> f64 {
    let u = (n * beats).rem_euclid(1.0);
    if u < 0.4 {
        lerp(1.0, -1.0, seg(u, 0.0, 0.4))
    } else {
        lerp(-1.0, 1.0, seg(u, 0.4, 1.0))
    }
}
