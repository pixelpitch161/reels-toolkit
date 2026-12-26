//! The cobra of FLUTTER TONGUE, cut like a crystal as she is in the Boxing ring: a striped neck, a wide hood with a pale
//! throat, a head like a diamond with two angry eyes, and a mouth full of fangs when she bites.

use crate::fighters::prelude::*;

/// How much is seen of a height, and of a way toward the viewer: a little more from the front than the stage, so that
/// one sees her face.
const HIGH: f64 = 0.86;
const FRONT: f64 = 0.5;
/// In a lunge her head and her hood are still half turned to the viewer, whichever way she goes: the sine of the way they
/// look then.
const SEEN: (f64, f64) = (0.55, 0.88);
/// How far her hood lies down in a lunge: 1 all the way along her neck.
const LIES: f64 = 0.62;
/// How far a page that faces the camera goes over the floor and up for one step up on it.
const H: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// Light, middle and dark of one stone.
#[derive(Clone, Copy)]
struct Stone(V3, V3, V3);

const ICE: Stone = Stone([232.0, 244.0, 255.0], [150.0, 192.0, 244.0], [84.0, 116.0, 200.0]);
const DUSK: Stone = Stone([146.0, 176.0, 240.0], [92.0, 118.0, 212.0], [58.0, 72.0, 160.0]);
const NIGHT: Stone = Stone([104.0, 112.0, 196.0], [62.0, 66.0, 142.0], [40.0, 40.0, 98.0]);
const THROAT: Stone = Stone([255.0, 252.0, 240.0], [234.0, 236.0, 246.0], [178.0, 192.0, 232.0]);
const INK: V3 = [22.0, 16.0, 44.0];
const MOUTH: V3 = [232.0, 40.0, 72.0];
const FANG: V3 = [255.0, 253.0, 244.0];
const CALM: V3 = [96.0, 255.0, 226.0];
const ANGRY: V3 = [255.0, 226.0, 60.0];

impl Stone {
    /// The tone of a face whose outer side looks the way `n` (right, to the viewer, up): the light comes from the upper left.
    fn lit(self, n: P3) -> V3 {
        let k = (-0.52 * n.0 + 0.34 * n.1 + 0.78 * n.2) * 0.62 + 0.42;
        if k < 0.5 {
            mix(self.2, self.1, (2.0 * k).clamp(0.0, 1.0))
        } else {
            mix(self.1, self.0, (2.0 * k - 1.0).clamp(0.0, 1.0))
        }
    }
}

/// How she holds herself now.
#[derive(Clone, Copy)]
pub struct Pose {
    /// The middle of the basket's mouth, that she comes out of.
    pub from: P3,
    /// The back of her head.
    pub head: P3,
    /// Which way she looks over the floor.
    pub way: f64,
    /// How far her hood is open: 1 as wide as usual.
    pub hood: f64,
    /// How far she has thrown herself forward: 0 upright, 1 at what she bites.
    pub thrust: f64,
    /// What she bites, and the side she looks to on the screen as she does: 1 right, -1 left.
    pub aim: P3,
    pub side: f64,
    /// How far her mouth is open, 0 to 1.
    pub jaw: f64,
    /// How angry she is: her eyes.
    pub anger: f64,
    /// How far she leans to the side, radians on the screen.
    pub lean: f64,
    /// Her size.
    pub size: f64,
    /// How far her tongue is out.
    pub tongue: f64,
}

/// A part of her that looks a way and nods, seen on the page round the back of her head.
#[derive(Clone, Copy)]
struct Part {
    way: f64,
    nod: f64,
    size: f64,
    /// Turned by this on the page, clockwise.
    roll: f64,
}

impl Part {
    /// A point of it, `(ahead, to its right, up)`, in the world's directions (right, to the viewer, up).
    fn world(self, (a, r, u): P3) -> P3 {
        let (a, r, u) = (self.size * a, self.size * r, self.size * u);
        let (c, s) = (dmath::cos(self.nod), dmath::sin(self.nod));
        let (a, u) = (a * c + u * s, u * c - a * s);
        let (co, si) = (dmath::cos(self.way), dmath::sin(self.way));
        (a * co - r * si, a * si + r * co, u)
    }

    fn page(self, p: P3) -> (f64, f64) {
        let (x, y, h) = self.world(p);
        let (x, y) = (x, HIGH * h - FRONT * y);
        let (c, s) = (dmath::cos(self.roll), dmath::sin(self.roll));
        (x * c + y * s, y * c - x * s)
    }

    /// Turned on the page, `k` of the way, so that its `axis` goes the way `to` there.
    fn along(self, axis: P3, to: (f64, f64), k: f64) -> Part {
        let on = Part { roll: 0.0, ..self }.page(axis);
        let by = dmath::atan2(on.1, on.0) - dmath::atan2(to.1, to.0);
        let by = (by + dmath::PI).rem_euclid(dmath::TAU) - dmath::PI;
        Part {
            roll: lerp(self.roll, by, k),
            ..self
        }
    }

    /// Which way the face with these corners looks, as they go round.
    fn normal(self, pts: &[P3]) -> P3 {
        let [a, b, c] = [pts[0], pts[1], pts[2]].map(|p| self.world(p));
        let (u, v) = ((b.0 - a.0, b.1 - a.1, b.2 - a.2), (c.0 - a.0, c.1 - a.1, c.2 - a.2));
        let n = (u.1 * v.2 - u.2 * v.1, u.2 * v.0 - u.0 * v.2, u.0 * v.1 - u.1 * v.0);
        let l = (n.0 * n.0 + n.1 * n.1 + n.2 * n.2).sqrt().max(1e-9);
        (n.0 / l, n.1 / l, n.2 / l)
    }

    fn slab(self, t: &mut Tool, pts: &[P3], col: V3) {
        let pts: Vec<(f64, f64)> = pts.iter().map(|&p| self.page(p)).collect();
        t.slab(&pts, col).flat();
    }
}

/// How far the way a face looks goes toward the viewer.
fn toward(n: P3) -> f64 {
    HIGH * n.1 + FRONT * n.2
}

/// The dark line round these corners, `w` wide.
fn line(t: &mut Tool, pts: &[(f64, f64)], w: f64) {
    for i in 0..pts.len() {
        t.rod(pts[i], pts[(i + 1) % pts.len()], w, INK).flat();
    }
}

/// Draws her.
pub fn cobra(fx: &mut Fx, p: &Pose) {
    if p.size < 0.05 {
        return;
    }
    let (co, si) = (dmath::cos(p.way), dmath::sin(p.way));
    // upright she keeps her face to the viewer and only turns it to the side; in a lunge she turns half to the side as well and
    // leans over to what she bites
    let aside = |much: f64| dmath::PI / 2.0 - much * dmath::atan2(co, (1.0 - co * co).max(0.0).sqrt());
    let turned = |from: f64, seen: f64| {
        let way = dmath::atan2(seen, p.side * (1.0 - seen * seen).sqrt());
        from + p.thrust * ((way - from + dmath::PI).rem_euclid(dmath::TAU) - dmath::PI)
    };
    let up = |a: P3, b: P3| (b.0 - a.0, H * ((b.2 - a.2) - (b.1 - a.1)));
    // from the basket's mouth to her head, on the page
    let to = up(p.from, p.head);
    // (in a lunge her hood leans between the way her neck goes and the way her head looks)
    let one = |p: (f64, f64)| {
        let l = dmath::hypot(p.0, p.1).max(1e-6);
        (p.0 / l, p.1 / l)
    };
    let (neck_way, bites) = (one(to), one(up(p.head, p.aim)));
    let lies = one((neck_way.0 + bites.0, neck_way.1 + bites.1));
    let hood = Part {
        way: turned(aside(0.3), SEEN.1),
        nod: -0.08,
        size: lerp(1.0, 1.08, p.thrust),
        roll: p.lean,
    }
    .along((0.0, 0.0, 1.0), lies, LIES * p.thrust);
    let mut head = Part {
        way: turned(aside(0.58), SEEN.0),
        nod: lerp(0.1 + 0.15 * si - 0.42 * p.jaw, 0.12, p.thrust),
        size: lerp(1.3, 1.45, p.thrust),
        roll: p.lean,
    }
    .along((1.0, 0.0, 0.0), up(p.head, p.aim), p.thrust);
    // (what she bites is between her jaws)
    head.roll -= 0.42 * p.side * p.jaw * p.thrust;
    // no more of her hood than is out of the basket
    let spine = hood.page((0.0, 0.0, 1.0));
    let out = (dmath::hypot(to.0, to.1) - 12.0) / (p.size * dmath::hypot(spine.0, spine.1)).max(1e-6);
    let long = (out / -HOOD[0].1).clamp(0.12, 1.0);
    let ends = |u: f64| {
        let (x, y) = hood.page((-6.0, 0.0, u));
        moved(p.head, (p.size * x, -H * p.size * y, H * p.size * y))
    };
    neck(fx, p, ends(long * (HOOD[0].1 + 6.0)), ends(-4.0), one(spine));
    // (in a lunge her head is before whom she bites, and always before her own neck)
    let deeper = 0.5 * (p.from.1 + p.from.2 - p.head.1 - p.head.2);
    let at = behind(p.head, -(10.0 + 20.0 * p.thrust).max(deeper + 14.0));
    let mut t = Tool::sized(Place::facing(at, 0.0), p.size);
    her_hood(&mut t, hood, p.hood, long);
    her_head(&mut t, head, p);
    fx.tool(t);
    if p.anger > 0.0 {
        fx.glow(at, 40.0, ANGRY, 0.35 * p.anger);
    }
}

/// Out of the basket in an S up to where her hood begins, `z`, and behind it up to her head, `end`, with dark bands and hard
/// corners; the rest of her lies in the basket in a ring.
fn neck(fx: &mut Fx, p: &Pose, z: P3, end: P3, lies: (f64, f64)) {
    const N: usize = 9;
    let (co, si) = (dmath::cos(p.way), dmath::sin(p.way));
    let a = moved(p.from, (0.0, -3.0, 3.0));
    let rise = (z.2 - a.2).max(20.0);
    let c1 = (a.0 - 90.0 * p.lean - 14.0 * co, a.1 - 10.0 * si, a.2 + 0.5 * rise);
    let c2 = (z.0 - 8.0 * co + 60.0 * p.lean, z.1 - 4.0 * si, z.2 - 0.42 * rise);
    // (in a lunge it goes up out of the basket and over in a bow, and comes to her hood the way that `lies` on the page)
    let bow = (0.5 * dmath::hypot(z.0 - a.0, H * ((z.2 - a.2) - (z.1 - a.1)))).max(66.0);
    let on = |q: P3, x: f64, y: f64| moved(q, (x, -H * y, H * y));
    let (c1, c2) = (
        between(c1, on(a, -0.4 * bow * p.side, bow), p.thrust),
        between(c2, on(z, -0.4 * bow * lies.0, -0.4 * bow * lies.1), p.thrust),
    );
    let spot = |u: f64| -> P3 {
        let v = 1.0 - u;
        let f =
            |a: f64, b: f64, c: f64, d: f64| v * v * v * a + 3.0 * v * v * u * b + 3.0 * v * u * u * c + u * u * u * d;
        (
            f(a.0, c1.0, c2.0, z.0),
            f(a.1, c1.1, c2.1, z.1),
            f(a.2, c1.2, c2.2, z.2),
        )
    };
    let page = |q: P3| (q.0 - a.0, H * ((q.2 - a.2) - (q.1 - a.1)));
    let mid: Vec<(f64, f64)> = (0..=N)
        .map(|i| spot(i as f64 / N as f64))
        .chain((1..=3).map(|i| between(z, end, f64::from(i) / 3.0)))
        .map(page)
        .collect();
    // her throat goes on down the side she shows
    let throat = (si > -0.35).then_some(-0.4 * co);
    let mut t = Tool::new(Place::facing(behind(a, -7.0), 0.0));
    tube(
        &mut t,
        &mid,
        |i| p.size * (17.0 - 5.0 * (i as f64 / N as f64).min(1.0)),
        throat,
    );
    fx.tool(t);
    // the ring in the basket, from behind her neck round the front
    let ring: Vec<(f64, f64)> = (0..=10)
        .map(|i| {
            let r = dmath::PI * (0.8 + 1.35 * f64::from(i) / 10.0);
            (15.5 * dmath::cos(r), -3.0 + 7.5 * dmath::sin(r))
        })
        .collect();
    let mut t = Tool::new(Place::facing(behind(p.from, -10.0), 0.0));
    tube(
        &mut t,
        &ring,
        |i| (1.6 * p.size).min(1.0) * if i == 10 { 5.0 } else { 10.0 },
        None,
    );
    fx.tool(t);
}

/// A stretch of her along `mid` on the page, `wide(i)` to either side, lit from the left; `throat` is where on it (-1 to 1)
/// her pale throat goes down it.
fn tube(t: &mut Tool, mid: &[(f64, f64)], wide: impl Fn(usize) -> f64, throat: Option<f64>) {
    let n = mid.len() - 1;
    let side = |i: usize, k: f64| {
        let (b, c) = (mid[i.saturating_sub(1)], mid[(i + 1).min(n)]);
        let l = dmath::hypot(c.0 - b.0, c.1 - b.1).max(1e-6);
        let r = k * wide(i);
        (mid[i].0 - (c.1 - b.1) / l * r, mid[i].1 + (c.0 - b.0) / l * r)
    };
    // (it is one thing with one line round it, and one shadow)
    for i in 0..n {
        t.slab(&[side(i, 1.0), side(i + 1, 1.0), side(i + 1, -1.0), side(i, -1.0)], INK);
    }
    for i in 0..n {
        let dark = (n - i) % 3 == 1;
        let stone = if dark { NIGHT } else { ICE };
        let mut strip = |k0: f64, k1: f64, col: V3| {
            t.slab(&[side(i, k0), side(i + 1, k0), side(i + 1, k1), side(i, k1)], col)
                .flat();
        };
        strip(1.0, 0.3, stone.0);
        strip(0.3, -0.35, stone.1);
        strip(-0.35, -1.0, stone.2);
        if let Some(to) = throat {
            let c = if dark { THROAT.2 } else { THROAT.0 };
            strip(to + 0.42, to, c);
            strip(to, to - 0.42, mix(c, THROAT.2, 0.6));
        }
    }
}

/// Half of her hood, from her neck up to the back of her head: to the side, up.
const HOOD: [(f64, f64); 8] = [
    (12.0, -84.0),
    (19.0, -68.0),
    (33.0, -48.0),
    (46.0, -27.0),
    (51.0, -6.0),
    (43.0, 11.0),
    (24.0, 19.0),
    (0.0, 20.0),
];
/// Its corners' last number.
const TOP: usize = HOOD.len() - 1;

fn her_hood(t: &mut Tool, part: Part, wide: f64, long: f64) {
    let up = |u: f64| if u < 0.0 { long * u } else { u };
    // its edges bend forward like a hand
    let edge = |i: usize, side: f64, k: f64| {
        let (r, u) = HOOD[i];
        let r = r * lerp(0.4, 1.0, wide.min(1.0)) * wide.max(1.0) * k;
        (
            13.0 * (r / 50.0) * (r / 50.0) - 8.0,
            side * r,
            up(u * lerp(1.0, k, 0.6)),
        )
    };
    let ridge = |i: usize| (-9.0, 0.0, up(lerp(HOOD[0].1, HOOD[TOP].1 - 2.0, i as f64 / TOP as f64)));
    // her dark line, thick enough to show her shape on any floor
    let round: Vec<(f64, f64)> = (0..=TOP)
        .map(|i| edge(i, 1.0, 1.0))
        .chain((0..TOP).rev().map(|i| edge(i, -1.0, 1.0)))
        .map(|p| part.page(p))
        .collect();
    line(t, &round, 2.6);
    let front = toward(part.normal(&[(0.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)])) > 0.0;
    for side in [1.0, -1.0] {
        for i in 0..TOP {
            let (p, q) = (edge(i, side, 1.0), edge(i + 1, side, 1.0));
            let (pi, qi) = (edge(i, side, 0.74), edge(i + 1, side, 0.74));
            // (its corners go round so that the way it looks is hers)
            let looks = |a: P3, b: P3, c: P3| {
                let n = part.normal(&[a, b, c]);
                if toward(n) < 0.0 { (-n.0, -n.1, -n.2) } else { n }
            };
            let rim = if i % 2 == 0 { NIGHT } else { DUSK };
            part.slab(t, &[p, q, qi, pi], rim.lit(looks(p, q, qi)));
            let (a, b) = (ridge(i), ridge(i + 1));
            part.slab(t, &[a, pi, qi], ICE.lit(looks(a, pi, qi)));
            let n = looks(a, qi, b);
            part.slab(t, &[a, qi, b], ICE.lit((n.0 + 0.45 * side, n.1, n.2 - 0.3)));
        }
    }
    if front {
        // her pale throat, plate by plate, under her chin
        let k = lerp(0.6, 1.0, wide.min(1.0));
        let plate = |i: i32| {
            (
                lerp(-82.0, -10.0, f64::from(i) / 6.0),
                k * lerp(8.0, 19.0, f64::from(i) / 5.0),
            )
        };
        for i in 0..6 {
            let ((u0, w0), (u1, w1)) = (plate(i), plate(i + 1));
            let at = |r: f64, u: f64| (-7.0, r, up(u));
            part.slab(t, &[at(-w0, u0), at(-w1, u1), at(w1, u1), at(w0, u0)], NIGHT.1);
            let (u0, u1) = (u0 + 2.6, u1 - 0.4);
            part.slab(
                t,
                &[at(-w0, u0), at(-w1, u1), at(0.0, u1 - 3.0), at(0.0, u0 - 3.0)],
                THROAT.0,
            );
            part.slab(
                t,
                &[at(0.0, u0 - 3.0), at(0.0, u1 - 3.0), at(w1, u1), at(w0, u0)],
                THROAT.1,
            );
        }
    } else {
        // the spectacles on the back of it
        for side in [1.0, -1.0] {
            let gem =
                |r: f64| [(0.0, r), (r, 0.0), (0.0, -r), (-r, 0.0)].map(|(x, y)| (-12.0, side * 19.0 + x, y - 4.0));
            part.slab(t, &gem(13.0), NIGHT.2);
            part.slab(t, &gem(7.0), CALM);
            part.slab(
                t,
                &[
                    (-12.0, side * 19.0, -17.0),
                    (-12.0, side * 13.0, -12.0),
                    (-12.0, 0.0, -30.0),
                    (-12.0, 0.0, -38.0),
                ],
                NIGHT.2,
            );
        }
    }
}

fn her_head(t: &mut Tool, part: Part, p: &Pose) {
    // one side of it: ahead, to the side, up
    const BACK: P3 = (-17.0, 0.0, 8.0);
    const CROWN: P3 = (0.0, 0.0, 17.0);
    const BRIDGE: P3 = (31.0, 0.0, 6.0);
    const TIP: P3 = (40.0, 0.0, -2.0);
    let (jaw, brow, nose, lip, hinge) = (
        |s: f64| (-3.0, 24.0 * s, -3.0),
        |s: f64| (13.0, 14.5 * s, 11.5),
        |s: f64| (36.0, 7.5 * s, 2.0),
        |s: f64| (34.0, 8.0 * s, -6.0),
        |s: f64| (2.0, 20.0 * s, -10.0),
    );
    // the lower jaw hangs from the hinges
    let drop = lerp(0.95, 1.2, p.thrust) * p.jaw;
    let low = |(a, r, u): P3| {
        let (c, s) = (dmath::cos(drop), dmath::sin(drop));
        let (da, du) = (a - 2.0, u + 9.0);
        (2.0 + da * c + du * s, r, -9.0 + du * c - da * s)
    };
    let (chin, under) = (
        |s: f64| low((32.0, 6.0 * s, -7.5)),
        |s: f64| low((28.0, 5.0 * s, -13.0)),
    );
    let back = |s: f64| low((0.0, 16.0 * s, -14.0));

    // her tongue, forked and never still
    if p.tongue > 0.05 && p.jaw < 0.3 {
        let far = 40.0 + 26.0 * p.tongue;
        let curl = 7.0 * p.tongue;
        let at = |a: f64, r: f64, u: f64| part.page((a, r, u));
        t.taper(&[at(36.0, 0.0, -5.0), at(far, 0.0, -7.0 + curl)], 2.6, 2.0, MOUTH)
            .rod(
                at(far, 0.0, -7.0 + curl),
                at(far + 10.0, 6.0, -6.0 + 2.0 * curl),
                1.7,
                MOUTH,
            )
            .rod(
                at(far, 0.0, -7.0 + curl),
                at(far + 10.0, -6.0, -6.0 + 2.0 * curl),
                1.7,
                MOUTH,
            );
    }
    // all of it dark first, a little bigger
    let mut gap: Option<Vec<(f64, f64)>> = None;
    let mut faces: Vec<(Vec<P3>, V3)> = Vec::new();
    let mut face = |pts: Vec<P3>, stone: Stone| {
        let n = part.normal(&pts);
        if toward(n) > 0.0 {
            faces.push((pts, stone.lit(n)));
        }
    };
    if p.jaw > 0.04 && p.thrust > 0.0 {
        // (from the side: what one sees between her jaws)
        let wedge = vec![(0.0, 0.0, -7.0), (36.0, 0.0, -3.0), low((32.0, 0.0, -8.0))];
        gap = Some(wedge.into_iter().map(|q| part.page(q)).collect::<Vec<_>>());
    }
    if p.jaw > 0.04 {
        // the inside of her mouth, then the lower jaw
        face(
            vec![hinge(1.0), hinge(-1.0), chin(-1.0), chin(1.0)],
            Stone(MOUTH, MOUTH, [150.0, 20.0, 60.0]),
        );
        for s in [1.0, -1.0] {
            let mut side = vec![hinge(s), chin(s), under(s), back(s)];
            if s < 0.0 {
                side.reverse();
            }
            face(side, THROAT);
        }
        face(vec![chin(-1.0), under(-1.0), under(1.0), chin(1.0)], THROAT);
        // (and what lies behind it, under her upper jaw)
        face(
            vec![lip(1.0), lip(-1.0), hinge(-1.0), hinge(1.0)],
            Stone([186.0, 26.0, 62.0], [150.0, 20.0, 60.0], [110.0, 14.0, 50.0]),
        );
    }
    for s in [1.0, -1.0] {
        let mut half = vec![
            (vec![BACK, jaw(s), brow(s), CROWN], ICE),
            (vec![CROWN, brow(s), nose(s), BRIDGE], ICE),
            (vec![BRIDGE, nose(s), TIP], ICE),
            (vec![brow(s), jaw(s), lip(s), nose(s)], ICE),
            (vec![jaw(s), hinge(s), lip(s)], THROAT),
            (vec![nose(s), lip(s), TIP], NIGHT),
        ];
        if s > 0.0 {
            half.iter_mut().for_each(|f| f.0.reverse());
        }
        for (pts, stone) in half {
            face(pts, stone);
        }
    }
    for (pts, _) in &faces {
        let pts: Vec<(f64, f64)> = pts.iter().map(|&q| part.page(q)).collect();
        line(t, &pts, 2.6);
    }
    if let Some(pts) = gap {
        line(t, &pts, 2.6);
        t.slab(&pts, [150.0, 12.0, 44.0]).flat();
    }
    for (pts, col) in &faces {
        part.slab(t, pts, *col);
    }
    // a dark stripe down her brow
    let up = |q: P3| (q.0, q.1, q.2 + 0.6);
    let stripe = [
        (-10.0, 0.0, 12.8),
        (2.0, 5.5, 15.6),
        (24.0, 0.0, 9.2),
        (2.0, -5.5, 15.6),
    ]
    .map(up);
    if toward(part.normal(&[CROWN, BRIDGE, brow(1.0)])) > 0.0 || toward(part.normal(&[CROWN, brow(-1.0), BRIDGE])) > 0.0
    {
        part.slab(t, &stripe, NIGHT.1);
    }
    // her eyes: slanted, and more so when she is angry
    let glare = mix(CALM, ANGRY, p.anger);
    for s in [1.0, -1.0] {
        let mut look = vec![brow(s), jaw(s), nose(s)];
        if s > 0.0 {
            look.reverse();
        }
        let n = part.normal(&look);
        if toward(n) < 0.12 {
            continue;
        }
        let deep = 2.0 * p.anger;
        let eye = [
            (4.0, 20.5 * s, 6.5),
            (13.0, 15.6 * s, 9.5 - deep),
            (23.0, 11.0 * s, 4.6 - deep),
            (15.0, 15.6 * s, 1.4),
            (7.0, 19.8 * s, 1.6),
        ];
        let pts: Vec<(f64, f64)> = eye.iter().map(|&q| part.page(q)).collect();
        line(t, &pts, 1.7);
        t.slab(&pts, glare).flat();
        let (a, z) = (
            part.page((14.6, 15.4 * s, 8.4 - deep)),
            part.page((13.6, 16.0 * s, 1.8)),
        );
        t.rod(a, z, 1.7, INK).flat();
        // the brow over it
        let (a, z) = (
            part.page((1.0, 21.5 * s, 9.0)),
            part.page((26.0, 10.0 * s, 7.4 - 1.5 * deep)),
        );
        t.rod(a, z, 2.3, INK).flat();
    }
    if p.jaw > 0.15 {
        for s in [1.0, -1.0] {
            // (from the side they are longer, and further back in her mouth)
            let root = (lerp(28.0, 26.5, p.thrust), 6.6 * s, -5.5);
            let long = lerp(15.0, 21.0, p.thrust) * p.jaw.min(1.0);
            let pts = [
                (root.0 - 4.5, root.1, root.2),
                (root.0 + 4.5, root.1, root.2),
                (root.0 - 1.0, root.1, root.2 - long),
            ];
            let on: Vec<(f64, f64)> = pts.iter().map(|&q| part.page(q)).collect();
            line(t, &on, 1.3);
            t.slab(&on, FANG).flat();
        }
    } else {
        // two nostrils
        for s in [1.0, -1.0] {
            let n = part.page((36.5, 4.6 * s, 1.6));
            t.dot(n, 1.5, INK).flat();
        }
    }
}
