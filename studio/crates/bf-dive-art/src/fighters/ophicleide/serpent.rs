//! The Ophicleide's snake: a thick body of brass with bands of dark wood and round key cups all along its back, and a flat
//! head like an arrow with two yellow eyes. What it lies on is a [`Trail`] over the floor.

use std::sync::Arc;

use bf_picture::dive::air::{Band, What};

use crate::fighters::prelude::*;

/// Light, middle and dark of one stuff.
#[derive(Clone, Copy)]
pub struct Tones(pub V3, pub V3, pub V3);

impl Tones {
    /// The tone of a face whose outer side looks the way `n` (right, to the viewer, up): the light comes from the upper left.
    fn lit(self, n: P3) -> V3 {
        let k = (-0.5 * n.0 + 0.3 * n.1 + 0.8 * n.2) * 0.62 + 0.4;
        if k < 0.5 {
            mix(self.2, self.1, (2.0 * k).clamp(0.0, 1.0))
        } else {
            mix(self.1, self.0, (2.0 * k - 1.0).clamp(0.0, 1.0))
        }
    }

    fn mixed(self, to: Tones, k: f64) -> Tones {
        Tones(mix(self.0, to.0, k), mix(self.1, to.1, k), mix(self.2, to.2, k))
    }
}

/// What it is made of just now.
#[derive(Clone, Copy)]
pub struct Coat {
    pub brass: Tones,
    pub wood: Tones,
    /// The pads in its key cups, and its lower jaw.
    pub pad: Tones,
    pub eye: V3,
    /// How much of its back is a white streak.
    pub shine: f64,
    /// How empty it is, 0 to 1: with nobody in there it has holes for eyes, and its mouth hangs open.
    pub hollow: f64,
}

impl Coat {
    /// Brass with black wood.
    pub const BRASS: Coat = Coat {
        brass: Tones([255.0, 208.0, 96.0], [226.0, 160.0, 48.0], [146.0, 86.0, 28.0]),
        wood: Tones([112.0, 84.0, 88.0], [64.0, 44.0, 58.0], [36.0, 24.0, 40.0]),
        pad: Tones([255.0, 248.0, 226.0], [238.0, 220.0, 178.0], [178.0, 146.0, 108.0]),
        eye: [250.0, 255.0, 206.0],
        shine: 0.0,
        hollow: 0.0,
    };
    /// The same, fresh out of its skin: wet, and as yellow as the sun.
    pub const WET: Coat = Coat {
        brass: Tones([255.0, 244.0, 150.0], [255.0, 190.0, 34.0], [206.0, 116.0, 16.0]),
        shine: 0.24,
        ..Coat::BRASS
    };
    /// Old skin, thin as tissue paper.
    pub const PAPER: Coat = Coat {
        brass: Tones([255.0, 254.0, 246.0], [226.0, 220.0, 206.0], [168.0, 158.0, 152.0]),
        wood: Tones([206.0, 196.0, 188.0], [178.0, 168.0, 162.0], [130.0, 120.0, 122.0]),
        pad: Tones([255.0, 255.0, 250.0], [236.0, 232.0, 222.0], [180.0, 172.0, 166.0]),
        eye: [40.0, 30.0, 46.0],
        shine: 0.0,
        hollow: 1.0,
    };

    /// `k` of the way from this one to `to`.
    pub fn turning(self, to: Coat, k: f64) -> Coat {
        Coat {
            brass: self.brass.mixed(to.brass, k),
            wood: self.wood.mixed(to.wood, k),
            pad: self.pad.mixed(to.pad, k),
            eye: mix(self.eye, to.eye, k),
            shine: lerp(self.shine, to.shine, k),
            hollow: lerp(self.hollow, to.hollow, k),
        }
    }
}

// ---- the line it lies on

/// How far it winds to either side between two squares.
const WINDS: f64 = 12.0;

/// A line over the floor through the middles of squares, the front one first. A place on it is given in squares from there.
pub struct Trail {
    /// Every half square a point.
    pts: Vec<(f64, f64)>,
}

impl Trail {
    /// Winding from one of `squares` to the next: always the same way between the same two, however far it has crawled.
    pub fn over(s: &Scene, squares: &[Sq]) -> Trail {
        let mut pts = Vec::new();
        for (i, q) in squares.iter().enumerate() {
            // (it cuts its corners a little)
            let c = s.at(*q);
            let beside = |i: Option<usize>| i.and_then(|i| squares.get(i)).map(|q| s.at(*q));
            pts.push(match (beside(i.checked_sub(1)), beside(Some(i + 1))) {
                (Some(a), Some(z)) if dist(a, c) < 160.0 && dist(c, z) < 160.0 => along(c, along(a, z, 0.5), 0.3),
                _ => c,
            });
            let Some(next) = squares.get(i + 1) else { break };
            let (c, d) = (s.at(*q), s.at(*next));
            let straight = q.c == next.c || q.r == next.r;
            let half = |a: i8, b: i8| (i32::from(a) + i32::from(b)).div_euclid(2);
            let n = half(q.c, next.c) + if straight { half(q.r, next.r) } else { 0 };
            let side = if n.rem_euclid(2) == 0 { WINDS } else { -WINDS };
            // (somebody thrown far off is on a straight line)
            let side = if dist(c, d) > 160.0 { 0.0 } else { side };
            pts.push(polar(along(c, d, 0.5), angle(c, d) + dmath::PI / 2.0, side));
        }
        Trail { pts }
    }

    /// The point `k` squares from its front; straight on past its ends.
    pub fn at(&self, k: f64) -> (f64, f64) {
        let last = self.pts.len() - 1;
        if last == 0 {
            return self.pts[0];
        }
        let x = 2.0 * k;
        let past = |a: (f64, f64), b: (f64, f64), far: f64| polar(b, angle(a, b), 50.0 * far);
        if x < 0.0 {
            return past(self.pts[1], self.pts[0], -x);
        }
        if x > last as f64 {
            return past(self.pts[last - 1], self.pts[last], x - last as f64);
        }
        let i = (x.floor() as usize).min(last - 1);
        let u = x - i as f64;
        let of = |i: usize| self.pts[i.min(last)];
        let (a, p, q, z) = (of(i.saturating_sub(1)), of(i), of(i + 1), of(i + 2));
        let (u2, u3) = (u * u, u * u * u);
        let curve = |a: f64, p: f64, q: f64, z: f64| {
            0.5 * (2.0 * p + (q - a) * u + (2.0 * a - 5.0 * p + 4.0 * q - z) * u2 + (3.0 * p - a - 3.0 * q + z) * u3)
        };
        (curve(a.0, p.0, q.0, z.0), curve(a.1, p.1, q.1, z.1))
    }

    /// Which way it goes on there, toward its front.
    pub fn way(&self, k: f64) -> f64 {
        angle(self.at(k + 0.08), self.at(k - 0.08))
    }

    /// The place on its first two squares that is nearest to `p`.
    pub fn nearest(&self, p: (f64, f64)) -> f64 {
        let far = |k: f64| dist(self.at(k), p);
        let all = (0..=80).map(|i| 0.025 * f64::from(i));
        all.min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(0.0)
    }
}

// ---- its body

/// How far behind the middle of the ball its head and its body begin, and how far past the middle of its last square its tail
/// ends, in squares.
pub const HEAD: f64 = 0.86;
const NECK: f64 = 1.2;
const TIP: f64 = 0.42;
/// How thick it is: half of it.
const THICK: f64 = 22.0;
/// How many stretches it has to a square; of every four one is a band, and on the other three sits a cup.
const PARTS: f64 = 8.0;
/// How high it holds its head.
pub const HELD: f64 = 34.0;

/// How it lies now.
pub struct Lying<'a> {
    pub trail: &'a Trail,
    /// Where on it the ball is, and how many squares behind that its body reaches.
    pub from: f64,
    pub long: f64,
    /// Where its neck ends: at the back of its head.
    pub nape: P3,
    /// How far it is thrown over the ball for a strike, 0 to 1: in a high arc.
    pub over: f64,
    /// Where a point of it is that lies on this point of the floor: whom it squeezes draws it in, a shiver shakes it.
    pub at: &'a dyn Fn((f64, f64), f64) -> (f64, f64),
    /// How far the key cup so many squares behind the ball is open, 0 to 1.
    pub open: &'a dyn Fn(f64) -> f64,
    /// How much of its thickness is there so many squares behind the ball: less where it falls to dust.
    pub whole: &'a dyn Fn(f64) -> f64,
    pub coat: Coat,
}

impl Lying<'_> {
    /// Where its tail ends, in squares behind the ball.
    pub fn end(&self) -> f64 {
        self.long + TIP
    }

    /// The floor point `k` squares behind the ball.
    pub fn foot(&self, k: f64) -> (f64, f64) {
        (self.at)(self.trail.at(self.from + k), k)
    }

    fn thick(&self, k: f64) -> f64 {
        let tail = eo(seg(self.end() - k, 0.0, 1.3));
        THICK * (0.7 + 0.3 * seg(k, NECK, NECK + 0.5)) * lerp(0.22, 1.0, tail) * (self.whole)(k)
    }

    /// The point of its middle `k` squares behind the ball, and how thick it is there.
    pub fn point(&self, k: f64) -> (P3, f64) {
        let r = self.thick(k);
        // (its neck comes up from the floor)
        let u = 1.0 - seg(k, NECK, NECK + 0.8 + 0.5 * self.over);
        let on = between(up(self.foot(k), r), self.nape, u * u * (3.0 - 2.0 * u));
        (moved(on, (0.0, 0.0, 330.0 * self.over * u * (1.0 - u))), r)
    }

    /// Its key cups: how many squares behind the ball each is, where, and how big.
    pub fn cups(&self) -> impl Iterator<Item = (f64, P3, f64)> + '_ {
        let n = ((self.end() - NECK) * PARTS / 4.0).max(0.0) as usize;
        let all = (0..=n).map(|i| NECK + (4.0 * i as f64 + 2.5) / PARTS);
        let there = all.filter(|&k| k < self.end()).map(|k| {
            let (p, r) = self.point(k);
            (k, moved(p, (0.0, 0.0, r)), 0.74 * r)
        });
        there.filter(|c| c.2 > 6.5)
    }

    /// Draws all of it behind its head, up to its tail.
    pub fn draw(&self, fx: &mut Fx) {
        let n = ((self.end() - NECK) * PARTS).floor();
        if n < 0.0 {
            return;
        }
        let mut ks: Vec<f64> = (0..=n as usize).map(|i| NECK + i as f64 / PARTS).collect();
        if self.end() - ks[ks.len() - 1] > 0.02 {
            ks.push(self.end());
        }
        let pts: Arc<[(P3, f64)]> = ks.iter().map(|&k| self.point(k)).collect();
        let band = |col: V3| Band {
            pts: pts.clone(),
            col,
            core: self.coat.shine,
            ink: true,
            a: 1.0,
        };
        let (brass, wood) = (band(self.coat.brass.1), band(self.coat.wood.1));
        for i in 0..pts.len() - 1 {
            let of = if i % 4 == 0 { &wood } else { &brass };
            fx.air(between(pts[i].0, pts[i + 1].0, 0.5), What::Pipe(of.clone(), i, i + 1));
        }
        for (k, at, r) in self.cups() {
            cup(fx, at, r, (self.open)(k), &self.coat);
        }
    }
}

/// A key cup on its back, its lid on a hinge at the far edge: shut one sees its brass, open its pale pad and the hole under it.
pub fn cup(fx: &mut Fx, at: P3, r: f64, open: f64, coat: &Coat) {
    let round = |mid: P3, r: f64, tip: f64| -> Vec<P3> {
        let (c, s) = (dmath::cos(tip), dmath::sin(tip));
        let edge = |i: u32| {
            let a = f64::from(i) * dmath::TAU / 14.0;
            let (x, y) = (r * dmath::cos(a), r * dmath::sin(a));
            moved(mid, (x, y * c, y * s))
        };
        (0..14).map(edge).collect()
    };
    let mut t = Tool::new(Place::facing(behind(at, -4.0), 0.0));
    // its seat, with the hole
    t.side(&round(moved(at, (0.0, 0.0, -2.0)), r, 0.0), coat.brass.2);
    t.side(&round(moved(at, (0.0, 0.0, 1.0)), 0.72 * r, 0.0), [30.0, 18.0, 34.0])
        .flat();
    let tip = 1.45 * open;
    let hinge = moved(at, (0.0, -r, 3.0));
    let (c, s) = (dmath::cos(tip), dmath::sin(tip));
    // (its lid is thick: its far side, then its near one)
    let lid = |deep: f64| moved(hinge, (0.0, r * c + deep * s, r * s - deep * c));
    if tip > dmath::PI / 4.0 {
        t.side(&round(lid(-4.0), 1.06 * r, tip), coat.brass.2);
        t.side(&round(lid(0.0), 1.06 * r, tip), coat.brass.0).flat();
        t.side(&round(lid(0.0), 0.78 * r, tip), coat.pad.0).flat();
        t.side(&round(lid(0.0), 0.34 * r, tip), coat.pad.1).flat();
        // (the hinge that holds it: a strap from the rim up over its edge)
        let on = |x: f64, k: f64, out: f64| moved(hinge, (x * r, k * r * c + out * s, k * r * s - out * c));
        let foot = |x: f64| moved(at, (x * r, -0.82 * r, 2.0));
        let strap = |w: f64, k: f64| [foot(-w), foot(w), on(0.8 * w, k, 1.0), on(-0.8 * w, k, 1.0)];
        t.side(&strap(0.42, 0.5), coat.wood.2).flat();
        t.side(&strap(0.28, 0.42), coat.brass.1).flat();
    } else {
        t.side(&round(lid(0.0), 1.06 * r, tip), coat.brass.2);
        t.side(&round(lid(-5.0), 1.06 * r, tip), coat.brass.0).flat();
        t.side(&round(lid(-5.0), 0.5 * r, tip), coat.brass.1).flat();
    }
    fx.tool(t);
}

// ---- its head

/// How much is seen of a height, and of a way toward the viewer.
const HIGH: f64 = 0.8;
const FRONT: f64 = 0.6;
const LINE: V3 = [26.0, 14.0, 34.0];
const MOUTH: V3 = [226.0, 44.0, 70.0];
const THROAT: V3 = [120.0, 14.0, 48.0];

/// How it holds its head.
#[derive(Clone, Copy)]
pub struct Head {
    /// The middle of its head, at its chin.
    pub at: P3,
    /// Which way it looks over the floor.
    pub way: f64,
    /// How far it nods down, and is turned on the screen, clockwise.
    pub nod: f64,
    pub roll: f64,
    pub size: f64,
    /// How far its mouth is open, 0 to 1.
    pub jaw: f64,
    /// How far its tongue is out.
    pub tongue: f64,
    /// How angry its eyes are, and how far they are open.
    pub anger: f64,
    pub open: f64,
}

impl Head {
    /// A calm one at `at`, looking `way`.
    pub fn new(at: P3, way: f64) -> Head {
        Head {
            at,
            way,
            nod: 0.0,
            roll: 0.0,
            size: 1.0,
            jaw: 0.0,
            tongue: 0.0,
            anger: 0.4,
            open: 1.0,
        }
    }

    /// The back of it, where its neck ends.
    pub fn nape(&self) -> P3 {
        moved(self.at, self.world((-36.0, 0.0, 14.0)))
    }

    /// Point `(ahead, to its right, up)` of it, in the world's directions (right, to the viewer, up).
    fn world(&self, (a, r, u): P3) -> P3 {
        let (a, r, u) = (self.size * a, self.size * r, self.size * u);
        let (c, s) = (dmath::cos(self.nod), dmath::sin(self.nod));
        let (a, u) = (a * c + u * s, u * c - a * s);
        let (co, si) = (dmath::cos(self.way), dmath::sin(self.way));
        (a * co - r * si, a * si + r * co, u)
    }

    fn page(&self, p: P3) -> (f64, f64) {
        let (x, y, h) = self.world(p);
        let (x, y) = (x, HIGH * h - FRONT * y);
        let (c, s) = (dmath::cos(self.roll), dmath::sin(self.roll));
        (x * c + y * s, y * c - x * s)
    }

    /// The same head on its way to strike: `k` of the way to `to`, where it bites somebody who is `way` from it. One always
    /// sees it a little from the front, and turned on the screen the way it goes.
    pub fn striking(self, to: P3, way: f64, k: f64) -> Head {
        let seen = dmath::atan2(dmath::sin(way).max(0.3), dmath::cos(way));
        let turn = |a: f64| (a + dmath::PI).rem_euclid(dmath::TAU) - dmath::PI;
        let at = between(self.at, to, k);
        let there = Head {
            way: self.way + k * turn(seen - self.way),
            nod: lerp(self.nod, 0.35, k),
            ..self
        };
        let (x, y) = there.page((1.0, 0.0, 0.0));
        let on = dmath::atan2(y, x) - dmath::atan2(-FRONT * dmath::sin(way) - 0.25, dmath::cos(way));
        Head {
            at: moved(at, (0.0, 0.0, 200.0 * k * (1.0 - k))),
            roll: k * turn(on),
            ..there
        }
    }

    /// How far the way `d` of it goes toward the viewer.
    fn toward(&self, d: P3) -> f64 {
        let (_, y, h) = self.world(d);
        (HIGH * y + FRONT * h) / (self.size * (d.0 * d.0 + d.1 * d.1 + d.2 * d.2).sqrt()).max(1e-6)
    }

    /// Which way the face with these corners looks, as they go round.
    fn normal(&self, pts: &[P3]) -> P3 {
        let [a, b, c] = [pts[0], pts[1], pts[2]].map(|p| self.world(p));
        let (u, v) = ((b.0 - a.0, b.1 - a.1, b.2 - a.2), (c.0 - a.0, c.1 - a.1, c.2 - a.2));
        let n = (u.1 * v.2 - u.2 * v.1, u.2 * v.0 - u.0 * v.2, u.0 * v.1 - u.1 * v.0);
        let l = (n.0 * n.0 + n.1 * n.1 + n.2 * n.2).sqrt().max(1e-9);
        (n.0 / l, n.1 / l, n.2 / l)
    }

    /// Draws it.
    pub fn draw(&self, fx: &mut Fx, coat: &Coat) {
        if self.size < 0.05 {
            return;
        }
        let jaw = self.jaw.max(0.6 * coat.hollow);
        let empty = coat.hollow > 0.5;
        // (its upper jaw goes up as its mouth opens, and the lower one down)
        let up = |(a, r, u): P3| {
            let (c, s) = (dmath::cos(0.5 * jaw), dmath::sin(0.5 * jaw));
            let a0 = a + 24.0;
            (-24.0 + a0 * c - u * s, r, u * c + a0 * s)
        };
        let low = |(a, r, u): P3| {
            let (c, s) = (dmath::cos(0.55 * jaw), dmath::sin(0.55 * jaw));
            let a0 = a + 24.0;
            (-24.0 + a0 * c + u * s, r, u * c - a0 * s)
        };
        // along the middle of it, from its nape to its lip: ahead, to the side, up
        let ridge =
            [(-46.0, 24.0), (-14.0, 35.0), (20.0, 28.0), (46.0, 15.0), (49.0, 7.0)].map(|(a, u)| up((a, 0.0, u)));
        // and one side of it: the edge of the brass on top, of its dark cheek, and of its lip
        let inner = |s: f64| {
            [
                (-46.0, 9.0, 22.0),
                (-16.0, 13.0, 33.0),
                (17.0, 10.0, 27.0),
                (42.0, 8.0, 15.5),
            ]
            .map(|(a, r, u)| up((a, r * s, u)))
        };
        let outer = |s: f64| {
            [
                (-46.0, 18.0, 10.0),
                (-24.0, 39.0, 12.0),
                (9.0, 30.0, 12.0),
                (40.0, 15.0, 9.5),
            ]
            .map(|(a, r, u)| up((a, r * s, u)))
        };
        let lip = |s: f64| [(-24.0, 37.0, 3.0), (9.0, 28.0, 4.0), (41.0, 14.0, 3.5)].map(|(a, r, u)| up((a, r * s, u)));
        let mut faces: Vec<(Vec<P3>, Tones)> = Vec::new();
        let mut face = |pts: Vec<P3>, tones: Tones| {
            let n = self.normal(&pts);
            if HIGH * n.1 + FRONT * n.2 > 0.0 {
                faces.push((pts, tones));
            }
        };
        // its lower jaw, and what one sees in its mouth
        let floor =
            |s: f64| [(-24.0, 35.0, 2.0), (9.0, 27.0, 3.0), (40.0, 13.0, 3.0)].map(|(a, r, u)| low((a, r * s, u)));
        let chin = |s: f64| [(-22.0, 27.0, -7.0), (36.0, 9.0, -6.0)].map(|(a, r, u)| low((a, r * s, u)));
        let (gums, deep) = match empty {
            true => ([70.0, 56.0, 74.0], [34.0, 24.0, 42.0]),
            false => (MOUTH, THROAT),
        };
        if jaw > 0.04 {
            let ([a, b, c], [x, y, z]) = (lip(1.0), lip(-1.0));
            face(vec![a, x, y, z, c, b], Tones(deep, deep, deep));
            let ([a, b, c], [x, y, z]) = (floor(1.0), floor(-1.0));
            face(vec![x, a, b, c, z, y], Tones(gums, gums, mix(gums, deep, 0.6)));
        }
        let both = |s: f64, mut pts: Vec<P3>| {
            if s < 0.0 {
                pts.reverse();
            }
            pts
        };
        for s in [1.0, -1.0] {
            let ([a, b, c], [y, z]) = (floor(s), chin(s));
            face(both(s, vec![a, y, z, c, b]), coat.pad);
        }
        face(
            vec![floor(1.0)[2], chin(1.0)[1], chin(-1.0)[1], floor(-1.0)[2]],
            coat.pad,
        );
        for s in [1.0, -1.0] {
            let (i, o, l) = (inner(s), outer(s), lip(s));
            for k in 0..3 {
                face(both(s, vec![ridge[k], ridge[k + 1], i[k + 1], i[k]]), coat.brass);
            }
            face(both(s, vec![i[0], i[1], o[1], o[0]]), coat.brass);
            face(both(s, vec![i[1], i[2], o[2], o[1]]), coat.wood);
            face(both(s, vec![i[2], i[3], o[3], o[2]]), coat.brass);
            face(both(s, vec![o[1], o[2], l[1], l[0]]), coat.brass);
            face(both(s, vec![o[2], o[3], l[2], l[1]]), coat.brass);
            face(both(s, vec![i[3], ridge[3], ridge[4], l[2], o[3]]), coat.brass);
        }
        // (its neck ends behind it, wherever that comes from)
        let mut t = Tool::new(Place::facing(behind(self.at, -30.0), 0.0));
        // (a small one has thinner lines, and its eyes are larger on it, or one sees nothing but lines)
        let fine = self.size.clamp(0.45, 1.0);
        let page = |pts: &[P3]| -> Vec<(f64, f64)> { pts.iter().map(|&p| self.page(p)).collect() };
        self.tongue(&mut t, up((44.0, 0.0, 5.0)));
        for (pts, _) in &faces {
            let pts = page(pts);
            for i in 0..pts.len() {
                t.rod(pts[i], pts[(i + 1) % pts.len()], 2.6 * fine, LINE).flat();
            }
        }
        // (one shadow for all of it)
        t.slab(
            &page(&[outer(1.0)[0], outer(1.0)[1], ridge[4], outer(-1.0)[1], outer(-1.0)[0]]),
            LINE,
        );
        for (pts, tones) in &faces {
            t.slab(&page(pts), tones.lit(self.normal(pts))).flat();
        }
        // a dark arrow on its crown
        if self.toward((0.0, 0.0, 1.0)) > 0.1 {
            let on = |a: f64, r: f64| up((a, r, lerp(35.6, 24.6, seg((a + 14.0).abs(), 0.0, 32.0))));
            t.slab(
                &page(&[on(-42.0, 0.0), on(-18.0, 9.0), on(8.0, 0.0), on(-18.0, -9.0)]),
                coat.wood.1,
            )
            .flat();
        }
        // the line of its mouth, turned up at the end
        for s in [1.0, -1.0] {
            if jaw < 0.3 && self.toward((0.25, 0.9 * s, 0.35)) > 0.1 {
                let smile = [
                    (45.0, 9.0, 7.0),
                    (14.0, 28.5, 7.5),
                    (-10.0, 34.5, 8.0),
                    (-22.0, 36.5, 13.0),
                ];
                let smile = page(&smile.map(|(a, r, u)| up((a, r * s, u))));
                t.taper(&smile, 1.3 * fine, 1.7 * fine, LINE).flat();
            }
        }
        for s in [1.0, -1.0] {
            let (i, o) = (inner(s), outer(s));
            self.eye(&mut t, [i[1], i[2], o[2], o[1]], s, coat);
            if self.toward((0.9, 0.3 * s, 0.4)) > 0.1 {
                t.dot(self.page(up((43.5, 5.5 * s, 15.0))), 2.0 * fine, LINE).flat();
            }
        }
        if jaw > 0.3 && !empty {
            for s in [1.0, -1.0] {
                let root = |a: f64| up((a, 12.0 * s, 5.0));
                let fang = page(&[root(24.0), root(38.0), up((28.0, 11.0 * s, 5.0 - 26.0 * jaw))]);
                for i in 0..3 {
                    t.rod(fang[i], fang[(i + 1) % 3], 1.5 * fine, LINE).flat();
                }
                t.slab(&fang, [255.0, 252.0, 240.0]).flat();
            }
        }
        fx.tool(t);
    }

    /// Forked, out of the front of its mouth.
    fn tongue(&self, t: &mut Tool, root: P3) {
        if self.tongue < 0.05 {
            return;
        }
        let long = 26.0 * self.tongue;
        let (a, z) = (self.page(root), self.page(moved(root, (long, 0.0, -2.0 * self.tongue))));
        t.rod(a, z, 3.0, MOUTH);
        for s in [1.0, -1.0] {
            let end = self.page(moved(root, (long + 15.0 * self.tongue, 9.0 * s, 4.0 * self.tongue)));
            t.rod(z, end, 2.4, MOUTH);
        }
    }

    /// An eye on its dark cheek, whose corners are `on` (at its back and its front on top, then below): round, with a slit, and a
    /// brow over it.
    fn eye(&self, t: &mut Tool, on: [P3; 4], s: f64, coat: &Coat) {
        let mut round = on.to_vec();
        if s < 0.0 {
            round.reverse();
        }
        let n = self.normal(&round);
        if HIGH * n.1 + FRONT * n.2 < 0.1 {
            return;
        }
        let at = |u: f64, v: f64| self.page(between(between(on[0], on[1], u), between(on[3], on[2], u), v));
        // a big round one with a slit, whichever way the cheek lies: so it is an eye from far away too
        let (c, k) = (at(0.5, 0.5), self.size * lerp(1.3, 1.0, seg(self.size, 0.5, 1.0)));
        let r = (11.0 * k, 10.0 * k * lerp(0.35, 1.0, self.open));
        let edge = 2.2 * self.size.clamp(0.45, 1.0);
        t.oval(c, r.0 + edge, r.1 + edge, LINE).flat();
        t.oval(c, r.0, r.1, coat.eye).flat();
        if coat.hollow > 0.5 {
            return;
        }
        // (it looks ahead)
        let way = (at(0.8, 0.5).0 - at(0.2, 0.5).0).signum();
        let ahead = (c.0 + 2.6 * k * way, c.1);
        t.oval(ahead, 3.4 * k, 0.86 * r.1, LINE).flat();
        t.dot((c.0 - 3.6 * k, c.1 + 0.42 * r.1), 2.3 * k, WHITE).flat();
        // its brow comes down to the front, the angrier it is
        let brow = |x: f64, y: f64| (c.0 + x * way * r.0, c.1 + y * r.1);
        let line = [brow(-1.25, 1.12), brow(1.3, 0.95 - 0.75 * self.anger)];
        t.rod(line[0], line[1], 4.4 * k, LINE).flat();
        t.rod(line[0], line[1], 2.4 * k, coat.brass.0).flat();
    }
}
