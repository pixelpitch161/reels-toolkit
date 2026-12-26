//! ELECTRIC's show ([`Show`]): its four attacks as Bar Fight's page draws them. It is the one who never looks back, as in
//! its new Boxing: sunglasses on its ball, its own neck leaning over its shoulder, a cable behind it that is plugged in
//! nowhere, and lightning in folded planks. One law runs through all of it: if it looks, it goes wrong.
//!
//! - Ordinary, Wait for it (straight, chain): it catches a bolt, sticks it on the enemy like a fuse, turns its back and
//!   strolls away, while the enemy goes black from below into a cartoon's bomb. It does not look at the bang. (Later in
//!   the match its bubble of gum bursts with it, or the fuse goes out, and it looks.) The second time it brings its jump
//!   leads: the red clip on the one ear, the black one on the other, and then the current; and from the first enemy
//!   one lead goes on to the next. The third time the bolts lie down in folds from enemy to enemy, and whoever is
//!   struck has its dark glasses on: all of them nod, as cool as it is. That it has to look at.
//! - LV2, DISTORTION (freeze): a guitar pedal clanks down round the enemy, which is its switch. It throws its plug over
//!   its shoulder, right into the jack; a round wave goes in, a square one comes out: the enemy is a cube, and a cube
//!   does not roll when it is its turn.
//! - LV3, TAPPING (many shots): two bolts are its legs, in tap shoes. It tap-dances over the enemy, a toe on the one
//!   shoulder, a toe on the other, and does not look; then it looks at its feet, and they slide apart: the splits, on the
//!   enemy's head, and its glasses jump.
//! - LOW, GLASSES OFF (every ball): three steps toward us. It pushes its glasses up, turns round and looks: two bolts out
//!   of its eyes, from enemy to enemy, right through to their bones, which cover themselves. Then it looks at us, and its
//!   eyes begin to spark. The glasses are on again.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg,
    sin,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, P3, Place, Pose, SMOKE, Show, Strike, Tool, WHITE, Wants, Wear,
    Worn, hex, jagged, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(wait_for_it).hit(Hit {
        star: 0.0,
        dust: 0.5,
        ..Hit::FULL
    }),
    lv2: Act::new(distortion).marks(square_burn).hit(Hit {
        star: 0.0,
        dust: 0.0,
        light: 0.6,
        ..Hit::FULL
    }),
    lv3: Act::new(tapping).marks(toe_prints).hit(Hit {
        star: 0.8,
        dust: 0.5,
        ..Hit::FULL
    }),
    // (it comes toward us step by step, takes its glasses off, looks at everybody, and then at us)
    low: Act::new(glasses_off)
        .marks(looked_at)
        .hit(Hit {
            star: 0.0,
            dust: 0.3,
            light: 0.6,
            ..Hit::FULL
        })
        .camera(Wants::Shooter((3.9, 0.6), 3.3), -4.0, 3.0),
    wears: Some(cube),
};

/// Its lightning: the lit face of a folded plank, its colour, and the face in the shade.
const PALE: Col = hex(0xf6ffde);
const NEON: Col = hex(0x64ff78);
const DEEP: Col = hex(0x18b060);
/// The spark on a fuse.
const SPARK: Col = hex(0xffe860);
/// Its glasses, and what is black with soot.
const SHADES: Col = hex(0x171a28);
const SOOT: Col = hex(0x20222e);
/// The lacquer of its headstock, the wood of its neck, its frets and pegs.
const LACQUER: Col = hex(0xf6d022);
const ROSEWOOD: Col = hex(0x4a3442);
const STEEL: Col = hex(0xd8dfec);
/// What everybody has in them.
const BONE: Col = hex(0xfff7e0);
/// Its bubble gum.
const GUM: Col = hex(0xff86c0);

// ---- it

/// How it holds itself: its ball, and what is on it.
#[derive(Clone, Copy)]
struct Cool {
    /// Where its ball's middle is, how big it is, how high.
    at: P,
    size: f64,
    lift: f64,
    /// Which way its face looks: 0 at us, a quarter turn to the right, minus a quarter to the left, a half turn away.
    face: f64,
    /// How its neck leans, from upright, clockwise.
    lean: f64,
    /// How far neck and glasses have come out of its ball, 0 to 1.
    out: f64,
    /// Where its glasses sit: 0 on its nose, 1 pushed up over its brow, -1 slid down its nose, above 1.5 gone.
    shades: f64,
    /// How far its eyes are open, 0 to 1, and whether they are angry ones (else they stare).
    eyes: f64,
    mean: bool,
    /// How black it is with soot, 0 to 1.
    soot: f64,
    /// How flat it is pressed, up and down.
    squash: f64,
}

/// It stands and does not look.
const CALM: Cool = Cool {
    at: (0.0, 0.0),
    size: 1.16,
    lift: 0.0,
    face: 0.0,
    lean: 0.0,
    out: 1.0,
    shades: 0.0,
    eyes: 0.0,
    mean: false,
    soot: 0.0,
    squash: 0.0,
};
/// How far its neck leans over its shoulder.
const OVER: f64 = 0.44;
/// Where the neck of the guitar in its ball points, degrees from upright: the one that comes out goes on from it.
const SLANT: f64 = -28.0;
/// How far the front of its face is from its ball's middle.
const BROW: f64 = 1.22;
/// Where its headstock ends, from its ball's middle.
const TIP: f64 = 3.15;

impl Cool {
    /// Its own page, `h` over the real one, as big as it is.
    fn place(&self, h: f64) -> Place {
        Place::facing(up(self.at, h), 0.0).scaled(self.size, self.size)
    }

    /// The point `u` along its neck from its ball's middle and `v` across it, on its own page.
    fn on_neck(&self, u: f64, v: f64) -> P {
        let u = 0.5 + (u - 0.5) * self.out;
        let (c, n) = (cos(self.lean), sin(self.lean));
        (u * n + v * c, u * c - v * n)
    }

    /// The tip of its headstock on the page.
    fn tip(&self) -> P {
        let p = self.on_neck(TIP, 0.0);
        (self.at.0 + self.size * p.0, self.at.1 - self.size * p.1)
    }

    /// The point of its face `lon` round from its nose and `y` up, on its own page.
    fn on_face(&self, lon: f64, y: f64) -> P {
        (BROW * sin((self.face + lon).clamp(-1.5, 1.5)), y)
    }

    /// Whether the point of its face `lon` round from its nose looks at us.
    fn faces(&self, lon: f64) -> bool {
        cos(self.face + lon) > 0.06
    }

    /// The middle of its eye `side` (-1 the left one, 1 the right one) on the page.
    fn eye(&self, side: f64) -> P {
        let p = self.on_face(0.52 * side, 0.1);
        (self.at.0 + self.size * p.0, self.at.1 - self.size * p.1)
    }
}

/// When the balls of a match's first turn land on their mats: before it they are under the fight bill.
const LANDED: f64 = -0.15;

/// Whether this is a match's first turn.
fn opening(s: &Strike) -> bool {
    s.t - s.now < 4.5 * s.beat
}

/// Draws it, and has its ball (`s.who`) where it is.
fn stands(fx: &mut Fx, s: &Strike, c: &Cool) {
    if opening(s) && s.b < LANDED {
        return;
    }
    fx.pose(
        s.who,
        Pose {
            off: (c.at.0 - s.me.0, c.at.1 - s.me.1),
            lift: c.lift,
            size: lerp(1.0, c.size, c.out),
            squash: c.squash,
            way: PI / 2.0,
            roll: (c.lean.to_degrees() - SLANT) * c.out,
            ..Pose::REST
        },
    );
    if c.out < 0.04 {
        return;
    }
    neck(fx, c);
    face(fx, s, c);
}

/// Its neck, out of the ball and over its shoulder.
fn neck(fx: &mut Fx, c: &Cool) {
    let k = c.size;
    let n = |u: f64, v: f64| c.on_neck(u, v);
    let black = |col: Col| mix(col, SOOT, 0.85 * c.soot);
    let mut t = Tool::new(c.place(LOW + 0.5));
    // six pegs, all on one side
    for i in 0..4 {
        let u = 2.32 + 0.21 * f64::from(i);
        t.rod(n(u, -0.2), n(u, -0.47), 0.045 * k, black(STEEL));
        t.dot(n(u, -0.5), 0.085 * k, black(STEEL));
    }
    t.slab(
        &[n(0.5, -0.24), n(2.15, -0.19), n(2.15, 0.19), n(0.5, 0.24)],
        black(ROSEWOOD),
    );
    for i in 0..5 {
        let u = 1.05 + 0.24 * f64::from(i);
        t.rod(n(u, -0.19), n(u, 0.19), 0.03 * k, black(STEEL)).flat();
    }
    t.slab(
        &[
            n(2.02, -0.19),
            n(2.18, -0.33),
            n(2.92, -0.37),
            n(3.12, -0.24),
            n(3.15, 0.04),
            n(2.98, 0.3),
            n(2.62, 0.38),
            n(2.26, 0.3),
            n(2.02, 0.19),
        ],
        black(LACQUER),
    );
    for i in 0..4 {
        t.dot(n(2.32 + 0.21 * f64::from(i), -0.13), 0.05 * k, SOOT).flat();
    }
    fx.tool(t);
}

/// What is on its ball: soot, its eyes, its glasses.
fn face(fx: &mut Fx, s: &Strike, c: &Cool) {
    let k = c.size * c.out.min(1.0);
    let place = Place::facing(up(c.at, MID + 0.5), 0.0).scaled(k, k);
    if c.soot > 0.03 {
        let mut t = Tool::new(Place::facing(up(c.at, MID + 0.45), 0.0).scaled(c.size, c.size));
        t.oval((0.0, 0.0), 1.0, 1.0, SOOT).flat().glass(0.9 * c.soot);
        fx.tool(t);
        let mut t = Tool::new(place);
        for side in [-1.0, 1.0] {
            // two clean patches where the glasses were
            if let Some(pts) = shape(c, side, &LENS, 0.0, 0.86) {
                t.slab(&pts, mix(s.col, WHITE, 0.25)).flat().glass(0.95 * c.soot);
            }
        }
        fx.tool(t);
    }
    let mut t = Tool::new(place);
    if c.eyes > 0.02 {
        eyes(&mut t, c, k);
    }
    if c.shades < 1.5 {
        glasses(&mut t, c);
    }
    fx.tool(t);
}

/// One of its lenses, seen from its nose: how far round its face, and how high.
const LENS: [P; 8] = [
    (0.10, 0.34),
    (0.55, 0.44),
    (1.06, 0.42),
    (1.08, 0.12),
    (0.90, -0.24),
    (0.58, -0.38),
    (0.26, -0.32),
    (0.10, -0.02),
];

/// The shape `pts` of its face on the side `side`, `dy` higher and `k` as big round its own middle; none where it is on
/// the far side of its head.
fn shape(c: &Cool, side: f64, pts: &[P], dy: f64, k: f64) -> Option<Vec<P>> {
    let n = pts.len() as f64;
    let mid = pts.iter().fold((0.0, 0.0), |m, p| (m.0 + p.0 / n, m.1 + p.1 / n));
    let at = |p: &P| (lerp(mid.0, p.0, k), lerp(mid.1, p.1, k) + dy);
    let seen = pts.iter().filter(|p| c.faces(side * p.0)).count();
    (seen > 2).then(|| pts.iter().map(at).map(|(lon, y)| c.on_face(side * lon, y)).collect())
}

/// Its glasses on `t`: two dark lenses, the bar over them, their arms back to its ears.
fn glasses(t: &mut Tool, c: &Cool) {
    let dy = if c.shades > 0.0 {
        0.82 * c.shades
    } else {
        0.52 * c.shades
    };
    if cos(c.face) > -0.1 {
        for side in [-1.0, 1.0] {
            let from = c.face + side;
            if from * side < 1.4 {
                let (x0, x1) = (BROW * sin(from.clamp(-1.5, 1.5)), BROW * side);
                t.slab(
                    &[(x0, 0.4 + dy), (x1, 0.3 + dy), (x1, 0.12 + dy), (x0, 0.2 + dy)],
                    SHADES,
                )
                .flat();
            }
        }
        if c.faces(0.0) {
            let (a, b) = (c.on_face(-0.2, 0.0).0, c.on_face(0.2, 0.0).0);
            t.bar(a, 0.14 + dy, b, 0.36 + dy, SHADES).flat();
        }
    }
    for side in [-1.0, 1.0] {
        let Some(pts) = shape(c, side, &LENS, dy, 1.0) else {
            continue;
        };
        t.slab(&pts, SHADES).flat();
        // the light on them: without it they are two holes
        for (lon, w) in [(0.36, 0.13), (0.62, 0.06)] {
            let streak = [
                (lon + 0.08, 0.32),
                (lon + 0.08 + w, 0.32),
                (lon + w - 0.1, -0.1),
                (lon - 0.1, -0.1),
            ];
            // (it falls the same way on both)
            let streak = if side > 0.0 {
                streak
            } else {
                streak.map(|(x, y)| (1.14 - x, y))
            };
            if let Some(pts) = shape(c, side, &streak, dy, 1.0) {
                t.slab(&pts, hex(0xd9f4f2)).flat();
            }
        }
    }
}

/// Its eyes on `t`, pale and without anything in them; the staring ones have a pupil.
fn eyes(t: &mut Tool, c: &Cool, k: f64) {
    const ANGRY: [P; 7] = [
        (0.12, 0.02),
        (0.50, 0.26),
        (0.98, 0.50),
        (1.04, 0.16),
        (0.82, -0.14),
        (0.46, -0.22),
        (0.16, -0.14),
    ];
    for side in [-1.0, 1.0] {
        if c.mean {
            let pts = ANGRY.map(|(x, y)| (x, 0.06 + (y - 0.06) * lerp(0.12, 1.0, c.eyes)));
            if let Some(pts) = shape(c, side, &pts, 0.0, 1.0) {
                t.slab(&pts, NEON).hot();
            }
        } else {
            let round = |rx: f64, ry: f64, x: f64, y: f64| -> Vec<P> {
                (0..14)
                    .map(|i| f64::from(i) * TAU / 14.0)
                    .map(|a| (x + rx * cos(a), y + ry * sin(a)))
                    .collect()
            };
            if let Some(pts) = shape(c, side, &round(0.36, 0.44 * c.eyes, 0.47, 0.22), 0.0, 1.0) {
                t.slab(&pts, WHITE).flat();
            }
            // (both pupils the same way: where it looks)
            let look = 0.47 + side * 0.1 * c.face.signum();
            if c.faces(side * look) && c.eyes > 0.4 {
                t.dot(c.on_face(side * look, 0.24), 0.11 * k, SOOT).flat();
            }
        }
    }
}

/// Its cable from its ball at `from` to its plug at `to`, `k` as big as it is, coiled; `way` is where the plug points.
fn cable(fx: &mut Fx, h: f64, from: P, to: P, k: f64, way: f64) {
    let long = dist(from, to);
    if long < 0.3 {
        return;
    }
    let a = angle(from, to);
    let sag = off(
        along(from, to, 0.5),
        a,
        0.0,
        0.16 * long * if cos(a) < 0.0 { -1.0 } else { 1.0 },
    );
    let line = curve(from, sag, to, 40);
    let turns = (long * 1.5).clamp(2.0, 9.0);
    let coil: Vec<(P, f64)> = (line.iter().enumerate())
        .map(|(i, &p)| {
            let u = i as f64 / 40.0;
            (
                off(p, a, 0.0, 0.17 * k * bump(u).min(0.6) * sin(TAU * turns * u)),
                0.075 * k,
            )
        })
        .collect();
    fx.pipe(h, &coil, hex(0x2b2e3c), 0.35);
    plug(fx, up(to, h + 0.05), way, k);
}

/// A bare plug, its cable's end at `at`, pointing at `way`.
fn plug(fx: &mut Fx, at: P3, way: f64, k: f64) {
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    t.rod((0.55, 0.0), (1.05, 0.0), 0.09 * k, STEEL).metal();
    t.dot((1.08, 0.0), 0.12 * k, STEEL).metal();
    t.bar(-0.1, -0.2, 0.62, 0.2, hex(0x2b2e3c));
    t.bar(0.4, -0.2, 0.52, 0.2, NEON).flat();
    fx.tool(t);
}

// ---- its lightning

/// A folded plank on `t` through the corners `pts`, `w0` wide at the first and `w1` at the last, its width lying along
/// `across`: one face in the light, the next one in the shade.
fn planks(t: &mut Tool, pts: &[P], across: P, w0: f64, w1: f64) {
    let n = pts.len().max(2) as f64 - 1.0;
    for (i, q) in pts.windows(2).enumerate() {
        let w = |j: usize| lerp(w0, w1, (i + j) as f64 / n) / 2.0;
        let at = |j: usize, k: f64| (q[j].0 + across.0 * k * w(j), q[j].1 + across.1 * k * w(j));
        let (col, edge) = if i % 2 == 0 { (PALE, NEON) } else { (NEON, DEEP) };
        t.slab(&[at(0, -1.0), at(1, -1.0), at(1, 1.0), at(0, 1.0)], col).flat();
        t.slab(&[at(0, 0.1), at(1, 0.1), at(1, 1.0), at(0, 1.0)], edge).flat();
    }
}

/// The corners of a bolt from its head at `p` to its point at `q`: `n` long faces, and a short one back between each two;
/// they swing `wild` to either side.
fn corners(p: P, q: P, n: usize, wild: f64) -> Vec<P> {
    let (a, long) = (angle(p, q), dist(p, q));
    let mut out = vec![off(p, a, 0.0, 0.7 * wild)];
    for i in 1..n {
        let on = long * i as f64 / n as f64;
        let back = 0.07 * long / n as f64;
        out.push(off(p, a, on + back, -wild));
        out.push(off(p, a, on - back, wild));
    }
    out.push(q);
    out
}

/// The first `u` (0 to 1) of the line `pts`.
fn cut(pts: &[P], u: f64) -> Vec<P> {
    let total: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
    let mut left = total * u.clamp(0.0, 1.0);
    let mut out = vec![pts[0]];
    for w in pts.windows(2) {
        let l = dist(w[0], w[1]);
        if left <= l {
            out.push(along(w[0], w[1], left / l.max(1e-9)));
            break;
        }
        out.push(w[1]);
        left -= l;
    }
    out
}

/// A bolt over the page along the corners `pts`.
fn lightning(fx: &mut Fx, h: f64, pts: &[P], w0: f64, w1: f64) {
    if pts.len() < 2 {
        return;
    }
    let a = angle(pts[0], pts[pts.len() - 1]);
    let mut t = Tool::new(Place::page(h));
    planks(&mut t, pts, (-sin(a), cos(a)), w0, w1);
    fx.tool(t);
}

/// What a bolt breaks into: `n` pieces of plank thrown from `at` `age` seconds ago, tumbling.
fn pieces(fx: &mut Fx, at: P3, age: f64, n: u64, speed: f64, seed: u64) {
    const LIFE: f64 = 0.95;
    if !(0.0..LIFE).contains(&age) {
        return;
    }
    for i in 0..n {
        let a = TAU * (i as f64 + 0.7 * rnd(seed, i)) / n as f64;
        let v = speed * (0.55 + 0.6 * rnd(seed, 20 + i));
        let u = age / LIFE;
        let p = polar((at.0, at.1), a, v * eo(u) * LIFE);
        let k = 1.0 - ei(seg(u, 0.6, 1.0));
        let turn = TAU * rnd(seed, 40 + i) + 11.0 * rnd2(seed, 60 + i) * age;
        let mut t = Tool::new(
            Place::facing(up(p, at.2 + 2.2 * bump(u)), turn).scaled(k, k * (0.45 + 0.55 * cos(9.0 * age + a).abs())),
        );
        t.bar(-0.42, -0.22, 0.42, 0.22, if i % 3 == 0 { PALE } else { NEON })
            .flat();
        t.bar(-0.42, -0.22, 0.42, -0.02, if i % 3 == 0 { NEON } else { DEEP })
            .flat();
        fx.tool(t);
    }
}

/// The fern that lightning burns into what it strikes, round `at`, `r` out: `u` of it is there (0 to 1), in `col`.
fn fern(fx: &mut Fx, at: P, r: f64, u: f64, col: Col, a: f64, seed: u64) {
    if a < 0.02 || u < 0.03 || !fx.seen(at, 1.4 * r) {
        return;
    }
    for i in 0..7u64 {
        let mut p = at;
        let mut way = TAU * (i as f64 + 0.6 * rnd(seed, i)) / 7.0;
        let long = r * (0.7 + 0.45 * rnd(seed, 30 + i)) * u;
        for j in 0..4u64 {
            way += 0.75 * rnd2(seed, 100 + 10 * i + j);
            let q = polar(p, way, long / 4.0);
            let w = 0.2 * (1.0 - 0.21 * j as f64);
            fx.paper().line(p, q, w, col, a);
            if j > 0 {
                let side = if j % 2 == 0 { 0.8 } else { -0.8 };
                fx.paper().line(q, polar(q, way + side, 0.2 * long), 0.55 * w, col, a);
            }
            p = q;
        }
    }
}

/// The bang: a great star of light under the balls round `at`, `r` out, `now` seconds old.
fn bang(fx: &mut Fx, at: P, r: f64, now: f64, seed: u64) {
    let k = eo(seg(now, -0.07, 0.05)) * (1.0 - ei(seg(now, 0.24, 0.42)));
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::page(LOW));
    for (share, col) in [(1.0, SOOT), (0.93, NEON), (0.68, PALE)] {
        t.slab(&jagged(at, r * share * k, 11, 0.56, 0.3, 0.2, seed), col).flat();
    }
    fx.tool(t);
}

/// The thunder it was waiting for: a bolt out of the sky, its point on `at`.
fn thunder(fx: &mut Fx, at: P, w: f64, age: f64, now: f64, side: f64, seed: u64) {
    let comes = ei(seg(age, -0.11, 0.0));
    let goes = seg(now, 0.2, 0.36);
    if comes > 0.0 && goes < 1.0 {
        let sky = (at.0 + 2.6 * side, at.1 - 13.0);
        let pts = corners(sky, at, 4, 1.15);
        let thin = 1.0 - ei(goes);
        lightning(fx, MID + 1.0, &cut(&pts, comes), 1.9 * w * thin, 0.5 * w * thin);
    }
    for i in 0..3u64 {
        let p = off(at, -PI / 2.0 - 0.2 * side, 1.8 + 3.2 * i as f64, 0.0);
        pieces(fx, up(p, MID + 1.0), now - 0.2, 3, 6.0, seed + 17 * i);
    }
}

/// Smoke curling off what stands at `at`, `age` seconds after it began, `n` puffs of it.
fn smoke(fx: &mut Fx, at: P, age: f64, n: u64, r: f64, seed: u64) {
    for i in 0..n {
        let u = (age - 0.13 * i as f64) / 0.9;
        if (0.0..1.0).contains(&u) {
            let p = (at.0 + 0.45 * rnd2(seed, 30 + i), at.1 - 0.3 - 1.9 * u);
            fx.puff(up(p, MID + 1.2), r, SMOKE, u, seed + i);
        }
    }
}

// ---- WAIT FOR IT

/// How far through `n` steps it is when it has gone `u` of its way: it goes, and stands, and goes.
fn strides(u: f64, n: f64) -> f64 {
    let x = u.clamp(0.0, 1.0) * n;
    (x.floor() + eio(seg(x.fract(), 0.0, 0.75))) / n
}

/// What happens to it while it waits, one after the other: nothing; its gum bursts; the fuse goes out, and it looks.
#[derive(Clone, Copy, PartialEq)]
enum Tale {
    Strolls,
    Gum,
    Dud,
}

/// Where it is at the beat `b`, with the enemy at `c`.
fn stroll(s: &Strike, c: P, tale: Tale, b: f64) -> P {
    let d = if c.0 >= s.me.0 { 1.0 } else { -1.0 };
    if opening(s) {
        // (no time before the bang: it strolls into the picture after it, and out again)
        let front = (c.0 - 4.0 * d, c.1 + 2.0);
        let there = strides(seg(b, 0.1, 1.35), 3.0) * (1.0 - strides(seg(b, 2.3, 3.8), 3.0));
        return along(s.me, front, there);
    }
    let near = (c.0 - 2.15 * d, c.1 + 0.45);
    // (toward us: the bang is behind it)
    let front = (c.0 - d * (0.55 * dist(s.me, c)).min(4.3), c.1 + 1.7);
    if b < -2.0 {
        return along(s.me, near, eio(seg(b, -3.45, -2.65)));
    }
    if tale == Tale::Dud {
        let stops = along(near, front, 0.42);
        return if b < 1.9 {
            along(near, stops, strides(seg(b, -2.0, -1.5), 1.0))
        } else {
            along(stops, s.me, eio(seg(b, 1.9, 3.1)))
        };
    }
    if b < 0.0 {
        along(near, front, strides(seg(b, -2.0, 0.0), 4.0))
    } else {
        along(front, s.me, strides(seg(b, 0.0, 3.1), 4.0))
    }
}

/// Which of its three it is: by count, never by chance. (Every other time the bomb comes, the fuse goes out, or its gum
/// bursts with it.)
fn wait_for_it(fx: &mut Fx, s: &Strike) {
    match s.nth % 3 {
        0 => bombed(fx, s),
        1 => jump_start(fx, s),
        _ => too_cool(fx, s),
    }
}

/// The balls the shot strikes and jumps to, in that order: the beat, the ball's middle, the blow (none where it met nobody).
fn struck(s: &Strike, c: P) -> Vec<(f64, P, Option<Blow>)> {
    let mut out: Vec<(f64, P, Option<Blow>)> = Vec::new();
    for hit in &s.blows {
        if hit.i == 0 || hit.kind == HitKind::Jump {
            out.push((0.5 * hit.slot as f64, hit.at, Some(*hit)));
        }
    }
    if out.is_empty() {
        out.push((0.0, c, None));
    }
    out
}

/// Out onto the page: where it stands, its back to the enemy at `c`, from the beat -2.7 until it goes home at `goes`.
fn out_front(s: &Strike, c: P, goes: f64) -> P {
    let d = if c.0 >= s.me.0 { 1.0 } else { -1.0 };
    let front = (c.0 - d * (0.66 * dist(s.me, c)).clamp(4.0, 5.1), c.1 + 1.9);
    let there = strides(s.on(-3.75, -2.7), 2.0) * (1.0 - strides(s.on(goes, goes + 1.1), 3.0));
    along(s.me, front, there)
}

// ---- The enemy's battery is flat: jump leads

/// The red lead and the black one.
const LEADS: [Col; 2] = [hex(0xf5304a), hex(0x33364a)];

/// A crocodile clip, its jaws' tips at `at` and pointing at `way`, `open` wide (0 to 1), its handles in `col`.
fn clip(fx: &mut Fx, at: P3, way: f64, open: f64, k: f64, col: Col) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    let g = 0.5 * open;
    for v in [-1.0, 1.0] {
        // a jaw of steel with its teeth, and the handle that is squeezed
        t.slab(
            &[
                (-0.8, 0.0),
                (-0.75, 0.36 * v),
                (-0.1, (0.46 + g) * v),
                (0.3, (0.2 + g) * v),
                (0.16, (0.0 + g) * v),
                (0.0, (0.18 + g) * v),
                (-0.16, (0.0 + g) * v),
                (-0.32, (0.18 + 0.9 * g) * v),
                (-0.48, (0.0 + 0.7 * g) * v),
            ],
            hex(0xe9eef6),
        );
    }
    for v in [-1.0, 1.0] {
        t.slab(
            &[
                (-0.55, 0.06 * v),
                (-0.62, 0.52 * v),
                (-1.2, (0.7 - 0.2 * open) * v),
                (-2.0, (0.98 - 0.42 * open) * v),
                (-2.2, (0.56 - 0.42 * open) * v),
                (-1.3, 0.1 * v),
            ],
            col,
        );
    }
    t.dot((-0.72, 0.0), 0.2 * k, SPARK);
    fx.tool(t);
}

/// Where a clip bites the ball at `c`, `far` from its middle: an ear, the near one (`x` -1) or the far one (1) of a ball that
/// is come at from the side `d`; and the way it points there.
fn ear(c: P, x: f64, d: f64, far: f64) -> (P, f64) {
    let a = -PI / 2.0 + 0.92 * x * d;
    (polar(c, a, far - 0.1), a + PI)
}

/// A lead's cable from `from` over `sag` to `to`, `r` thick, a lump of current in it at `live` (0 to 1; none at 0).
#[allow(clippy::too_many_arguments)] // a cable's own numbers
fn lead(fx: &mut Fx, h: f64, from: P, to: P, sag: f64, r: f64, live: f64, col: Col) {
    let mid = along(from, to, 0.5);
    let pts: Vec<(P, f64)> = curve(from, (mid.0, mid.1 + sag), to, 26)
        .iter()
        .enumerate()
        .map(|(j, &q)| {
            let lump = (1.0 - ((j as f64 / 26.0 - live) * 6.0).abs()).max(0.0);
            (q, r + if live > 0.0 { 0.16 * lump } else { 0.0 })
        })
        .collect();
    fx.pipe(h, &pts, col, 0.3);
}

/// Both leads from `from` to the ball at `c`, each clip as far on its way as `u` says (0 leaves, 1 bites), let go again by
/// `off_` (0 to 1); `far` is where they bite, `kiss` how far they have met in the middle, where the ball was.
#[allow(clippy::too_many_arguments)] // a pair of leads' own numbers
fn leads(fx: &mut Fx, from: P, c: P, d: f64, u: [f64; 2], off_: f64, far: f64, kiss: f64, live: f64) {
    for i in [1, 0] {
        if u[i] <= 0.0 || off_ >= 1.0 {
            continue;
        }
        // the red one takes the near ear, the black one goes over its head and takes the far one
        let x = if i == 0 { -1.0 } else { 1.0 };
        let on = u[i] * (1.0 - eio(off_));
        let (bite, bites) = ear(c, x, d, far);
        let bite = along(bite, (c.0 + 0.2 * x * d, c.1 - 0.1), kiss);
        let mut p = along(from, bite, on);
        p.1 -= if i == 0 { 1.4 } else { 2.6 } * bump(on);
        let spin = if i == 0 { 1.0 - on } else { 1.4 * (1.0 - on) };
        let way = bites - d * TAU * spin * 0.8;
        let open = if on >= 1.0 {
            0.1
        } else {
            eo(seg(on, 0.0, 0.3)).max(seg(1.0 - on, 0.0, 0.1))
        };
        let (h, sag) = if i == 0 { (MID + 0.15, 1.3) } else { (LOW + 0.2, -1.4) };
        lead(
            fx,
            h,
            from,
            polar(p, way, -1.9),
            sag * (0.3 + 0.7 * on),
            0.15,
            live,
            LEADS[i],
        );
        clip(fx, up(p, MID + 0.55 + 1.5 * bump(on)), way, open, 0.95, LEADS[i]);
    }
}

/// It is wired to it: clack on the one ear, clack on the other, and then it gets the current; the next one gets it from
/// that one. And they start: they shake and puff like old cars. It stands before them and has not looked once.
fn jump_start(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let c = s.aim.unwrap_or(polar(touch, way, 1.0));
    let d = if c.0 >= s.me.0 { 1.0 } else { -1.0 };
    let b = s.b;
    let hits = struck(s, c);
    let c = hits[0].1;
    const LETS_GO: f64 = 2.45;
    let nod = fade(s.since(b.floor()), 0.25) * f64::from(b > 0.9 && b < LETS_GO);
    let shocked = fade(s.now.max(0.0), 0.5) * f64::from(s.age >= 0.0);
    let turned = eio(s.on(-2.95, -2.6));
    let mut it = Cool {
        at: out_front(s, c, 2.75),
        size: lerp(1.16, 1.3, s.on(-3.6, -2.6)) - 0.14 * s.on(2.8, 3.8),
        face: d * lerp(0.62, -0.5, turned),
        out: pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(3.75, 3.95))),
        ..CALM
    };
    // over its shoulder they go: a jerk of the neck for each
    let throws = fade(s.since(-2.0), 0.3) * f64::from(b >= -2.0) + fade(s.since(-1.5), 0.3) * f64::from(b >= -1.5);
    it.lean = d * (lerp(-OVER, OVER, turned) + 0.55 * throws + 0.12 * nod);
    it.at.1 += 0.14 * nod;
    it.at.0 += 0.05 * shocked * sin(s.t * 90.0);
    it.squash = -0.1 * nod;
    let first = &hits[0].2;
    let far = if first.is_some_and(|h| h.shielded) { 1.8 } else { 1.0 };
    let gone = first.is_some_and(|h| h.popped);
    let kiss = if gone { ei(s.on(0.3, 0.6)) } else { 0.0 };
    let live = if b < 0.0 { seg(b, -0.5, 0.0) } else { 0.0 };
    let root = (it.at.0 + 0.5 * d * it.size, it.at.1 - 0.75 * it.size);
    let u = [
        ei(s.on(-2.0, -1.0)).max(s.on(-2.0, -1.0) * 0.8),
        ei(s.on(-1.5, -0.5)).max(s.on(-1.5, -0.5) * 0.8),
    ];
    let u = [if b >= -1.0 { 1.0 } else { u[0] }, if b >= -0.5 { 1.0 } else { u[1] }];
    let off_ = s.on(LETS_GO, LETS_GO + 0.45);
    leads(fx, root, c, d, u, off_, far, kiss, live);
    for (i, bites) in [-1.0, -0.5].into_iter().enumerate() {
        let (p, _) = ear(c, if i == 0 { -1.0 } else { 1.0 }, d, far);
        fx.star(up(p, MID + 0.8), 0.95, WHITE, s.since(bites), s.seed + i as u64);
    }
    if b > -3.4 && b < -2.0 {
        // both clips in its cable's hand, snapping: clack, clack
        let snaps = fade(s.since((2.0 * b).floor() / 2.0), 0.18);
        for (i, a) in [(0, -0.9), (1, -2.0)] {
            let k = 0.95 * pop(s.on(-3.4 + 0.2 * i as f64, -3.1 + 0.2 * i as f64));
            let p = (it.at.0 + d * 1.3 * cos(a), it.at.1 + 1.6 * sin(a));
            clip(fx, up(polar(p, a, 1.3), MID + 0.7), a, 1.0 - snaps, k, LEADS[i]);
        }
    }
    stands(fx, s, &it);
    // from the first one on to the next, and on: one lead each, one clip
    for (i, q) in hits.windows(2).enumerate() {
        let ((b0, p, _), (b1, c, hit)) = (q[0], q[1]);
        let u = seg(b, b0 + 0.05, b1);
        if u <= 0.0 || off_ >= 1.0 {
            continue;
        }
        let d = if c.0 >= p.0 { 1.0 } else { -1.0 };
        let far = if hit.is_some_and(|h| h.shielded) { 1.8 } else { 1.0 };
        let (bite, bites) = ear(c, -1.0, d, far);
        let on = if u >= 1.0 { 1.0 } else { ei(u) } * (1.0 - ei(off_));
        let from = off(p, angle(p, bite), 0.9, 0.0);
        let at = along(from, bite, on);
        let way = bites - d * 4.0 * (1.0 - on);
        let col = LEADS[(i + 1) % 2];
        lead(fx, MID + 0.15, from, polar(at, way, -1.6), -0.5, 0.14, 0.0, col);
        let open = if on >= 1.0 { 0.1 } else { 1.0 };
        clip(fx, up(at, MID + 0.5), way, open, 0.8 * (1.0 - off_), col);
    }
    for (i, (beat, c, hit)) in hits.iter().enumerate() {
        current(
            fx,
            s,
            *c,
            *hit,
            s.since(*beat).max(if i == 0 { s.now } else { -9.0 }),
            d,
            i as u64,
        );
    }
}

/// What the current does to the ball at `c`, `now` seconds after it got it: spikes of it all round, a spark from cheek to
/// cheek; and then it runs, shaking, with a puff behind it on every eighth.
fn current(fx: &mut Fx, s: &Strike, c: P, hit: Option<Blow>, now: f64, d: f64, i: u64) {
    if now < 0.0 || s.age < 0.0 && i > 0 {
        return;
    }
    let flick = (s.t * 16.0).floor() as u64 + 31 * i;
    let big = if i == 0 { 1.0 } else { 0.72 };
    let k = eo(seg(now, -0.02, 0.05)) * (1.0 - ei(seg(now, 0.3, 0.5)));
    if k > 0.05 {
        let mut t = Tool::new(Place::page(LOW));
        for (share, col) in [(1.0, SOOT), (0.92, SPARK), (0.68, WHITE)] {
            let r = 3.1 * big * share * k;
            t.slab(&jagged(c, r, 13, 0.6, 0.25, 0.4 * rnd(flick, 1), flick / 2), col)
                .flat();
        }
        fx.tool(t);
        fx.lit(up(c, 3.0), SPARK, 0.8 * k, 5.0);
    }
    if now < 0.62 {
        for (y, seed) in [(-2.1, 0), (-1.5, 7)] {
            let arch = [(c.0 - 0.85, c.1 - 0.75), (c.0, c.1 + y), (c.0 + 0.85, c.1 - 0.75)];
            fx.bolt(MID + 0.75, &arch, 0.2, NEON, 1.0, flick + seed);
        }
    }
    let Some(hit) = hit.filter(|h| !h.popped) else {
        smoke(fx, c, now - 0.3, 4, 0.6, s.seed + 40 + i);
        return;
    };
    // it runs
    let runs = eo(seg(now, 0.35, 0.6)) * (1.0 - s.on(3.0, 3.5));
    let buzz = fade(now, 0.6);
    let shake = 0.13 * buzz + 0.07 * runs;
    if !hit.shielded {
        fx.pose(
            hit.ball,
            Pose {
                off: (
                    shake * sin(s.t * 91.0),
                    0.8 * shake * sin(s.t * 77.0) - 0.7 * bump(seg(now, 0.0, 0.3)),
                ),
                lift: 1.2 * bump(seg(now, 0.0, 0.3)),
                squash: 0.1 * buzz * sin(s.t * 60.0),
                way: 0.0,
                roll: (14.0 * buzz + 5.0 * runs) * sin(s.t * 53.0),
                ..Pose::REST
            },
        );
    }
    for j in 0..2 {
        let e = (2.0 * s.b).floor() / 2.0 - 0.5 * f64::from(j);
        let u = s.since(e) / (0.85 * s.beat);
        if runs > 0.3 && s.b < 3.4 && s.since(e) < now - 0.2 && u < 1.0 {
            let p = (c.0 + d * (1.35 + 1.5 * eo(u)), c.1 + 0.75 - 0.6 * u);
            fx.puff(
                up(p, MID + 0.3),
                0.8,
                mix(SMOKE, WHITE, 0.35),
                0.15 + 0.85 * u,
                s.seed + 9 * i + (2.0 * e) as i64 as u64,
            );
        }
    }
}

// ---- Everybody is cool now

/// A bolt in folds as wide as a ball, laid from it to the enemy fold by fold on the eighths, and on to the next and the next.
/// It burns a pair of dark glasses on each of them; and there they all are, nodding, as cool as it is. Now it does look.
fn too_cool(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let c = s.aim.unwrap_or(polar(touch, way, 1.0));
    let d = if c.0 >= s.me.0 { 1.0 } else { -1.0 };
    let b = s.b;
    let hits = struck(s, c);
    let c = hits[0].1;
    let last = hits[hits.len() - 1].0;
    let looks = last + 0.55;
    let away = (last + 1.75).max(2.4);
    let turned = eio(s.on(-2.95, -2.6));
    let back = eio(seg(b, looks, looks + 0.25)) * (1.0 - eio(seg(b, away, away + 0.3)));
    let mut it = Cool {
        at: out_front(s, c, away + 0.3),
        size: lerp(1.16, 1.3, s.on(-3.6, -2.6)) - 0.14 * s.on(3.0, 3.9),
        face: d * lerp(lerp(0.62, -0.62, turned), 0.6, back),
        out: pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(3.8, 3.98))),
        shades: -back,
        eyes: back,
        ..CALM
    };
    // its neck is up in the air like an aerial, and the lightning takes the offer: once, twice
    let aerial = eio(s.on(-3.2, -2.9)) * (1.0 - eio(seg(b, last + 0.1, last + 0.4)));
    it.lean = d * lerp(lerp(-OVER, OVER, turned), 0.12, aerial);
    let knocks = fade(s.since(-3.0), 0.25) * f64::from(b >= -3.0) + fade(s.since(-2.5), 0.25) * f64::from(b >= -2.5);
    it.squash = -0.12 * knocks;
    it.at.0 += 0.16 * back * bump(seg(b, looks + 0.2, looks + 0.5)) * d;
    let tip = it.tip();
    for (k, at) in [(0u64, -3.0), (1, -2.5)] {
        let comes = ei(s.on(at - 0.2, at));
        let goes = seg(b, at + 0.12, at + 0.3);
        if comes > 0.0 && goes < 1.0 {
            let x = if k == 0 { 1.4 } else { -1.6 };
            let pts = corners((tip.0 + x, tip.1 - 8.0), tip, 3, 0.7);
            lightning(fx, MID + 1.0, &cut(&pts, comes), 1.0 * (1.0 - goes), 0.4 * (1.0 - goes));
        }
        fx.star(up(tip, MID + 1.1), 1.2, NEON, s.since(at), s.seed + k);
    }
    stands(fx, s, &it);
    // the folds, one an eighth
    let breaks = last + 0.45;
    let step = |u: f64, n: f64| {
        let x = u.clamp(0.0, 1.0) * n;
        (x.floor() + ei(seg(x.fract(), 0.35, 1.0))) / n
    };
    let rim = |c: P, from: P, hit: &Option<Blow>| {
        polar(
            c,
            angle(c, from),
            if hit.is_some_and(|h| h.shielded) { 1.8 } else { 0.85 },
        )
    };
    let mut legs: Vec<(Vec<P>, f64, f64, f64)> = Vec::new();
    let from = if b < -2.0 || b > breaks { tip } else { it.tip() };
    legs.push((
        corners(from, rim(c, from, &hits[0].2), 4, 0.85),
        step(s.on(-2.0, 0.0), 4.0),
        1.25,
        0.75,
    ));
    for q in hits.windows(2) {
        let ((b0, p, _), (b1, c, hit)) = (&q[0], &q[1]);
        let a = angle(*p, *c);
        legs.push((
            corners(polar(*p, a, 0.85), rim(*c, *p, hit), 2, 0.6),
            ei(seg(b, *b0, *b1)),
            0.95,
            0.6,
        ));
    }
    for (i, (pts, u, w0, w1)) in legs.iter().enumerate() {
        if *u <= 0.01 || b < -2.0 {
            continue;
        }
        if b < breaks {
            let on = cut(pts, *u);
            let w1 = lerp(*w0, *w1, *u);
            lightning(fx, MID + if i == 0 { 0.7 } else { 0.4 }, &on, *w0, w1);
            if *u < 1.0 {
                spark(fx, up(on[on.len() - 1], MID + 1.2), 0.7, s.t);
            }
        } else {
            for (j, q) in pts.windows(2).enumerate().step_by(2) {
                let at = up(along(q[0], q[1], 0.5), MID + 0.8);
                pieces(fx, at, s.since(breaks), 3, 3.6, s.seed + (10 * i + j) as u64);
            }
        }
    }
    // what it burns on them
    for (i, (beat, c, hit)) in hits.iter().enumerate() {
        let now = s.since(*beat).max(if i == 0 { s.now } else { -9.0 });
        if now < 0.0 || s.age < 0.0 {
            continue;
        }
        fx.star(
            up(polar(*c, angle(*c, it.at), 0.9), MID + 0.9),
            if i == 0 { 1.9 } else { 1.4 },
            NEON,
            now,
            s.seed + 5 + i as u64,
        );
        fx.lit(up(*c, 3.0), NEON, 0.8 * fade(now, 0.45), 5.0);
        smoke(fx, (c.0, c.1 - 0.7), now - 0.12, 4, 0.5, s.seed + 60 + i as u64);
        let gone = hit.is_none_or(|h| h.popped);
        let on = pop(seg(now, 0.06, 0.2));
        let ends = 1.0 - ei(s.on(3.35, 3.6));
        let k = on * ends;
        // on the eighths they nod, all at once, their chins up
        let beats = b > last + 0.4;
        let nod = if beats {
            fade(s.since((2.0 * b).floor() / 2.0), 0.2)
        } else {
            0.0
        };
        let cool = eio(seg(b, last + 0.3, last + 0.6)) * ends;
        let tilt = if (b.floor() as i64).rem_euclid(2) == 0 {
            1.0
        } else {
            -1.0
        };
        let mut at = *c;
        let mut roll = 0.0;
        if gone {
            // (nobody behind them: they hang there, and then they have noticed)
            let falls = ei(seg(now, 0.75, 1.0));
            at.1 += 0.55 * falls;
            roll = 0.5 * falls;
        } else if let Some(h) = hit.filter(|h| !h.shielded) {
            let off_ = (0.12 * tilt * cool, 0.22 * nod - 0.12 * cool);
            fx.pose(
                h.ball,
                Pose {
                    off: off_,
                    roll: 11.0 * tilt * cool,
                    squash: -0.09 * nod,
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
            at = (c.0 + off_.0, c.1 + off_.1);
            roll = 0.17 * tilt * cool;
        }
        if k > 0.05 && !hit.is_some_and(|h| h.shielded) {
            let theirs = Cool {
                at,
                size: 1.12,
                face: -0.42 * d,
                ..CALM
            };
            let mut t = Tool::new(Place::facing(up(at, MID + 0.6), roll).scaled(1.12 * k, 1.12 * k));
            glasses(&mut t, &theirs);
            fx.tool(t);
            // a glint runs over them as they sit
            let glint = seg(b, last + 0.6, last + 0.95);
            if glint > 0.0 && glint < 1.0 {
                let g = (at.0 + 0.75 * d, at.1 - 0.55);
                fx.star(up(g, MID + 1.0), 0.6, WHITE, 0.16 * glint, 3);
            }
        }
    }
}

// ---- The bomb

fn bombed(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let c = s.aim.unwrap_or(polar(touch, way, 1.0));
    let d = if c.0 >= s.me.0 { 1.0 } else { -1.0 };
    let tale = match s.nth / 3 % 3 {
        0 => Tale::Strolls,
        1 => Tale::Dud,
        _ => Tale::Gum,
    };
    let b = s.b;
    // it: over to the enemy, the bolt on its head, and away
    let turned = eio(s.on(-2.45, -2.05));
    let step = |b: f64| sin(TAU * b);
    let walks = f64::from(b > -2.0 && b < 3.0 && tale != Tale::Dud);
    let mut it = Cool {
        at: stroll(s, c, tale, b),
        size: lerp(1.16, 1.3, s.on(-2.0, 0.0)) - 0.14 * s.on(1.0, 3.0),
        face: d * lerp(0.62, -0.62, turned),
        out: pop(s.on(-4.0, -3.7)),
        ..CALM
    };
    if opening(s) {
        it.face = -0.62 * d;
        it.out = pop(s.on(LANDED, 0.0));
        in_the_air(fx, s, c);
    }
    let plants = eio(s.on(-2.75, -2.5)) * (1.0 - eio(s.on(-2.4, -2.0)));
    let carries = eo(s.on(-3.8, -3.5));
    it.lean = d * lerp(lerp(-OVER, OVER, turned.max(eio(s.on(-2.75, -2.5)))), 1.02, plants);
    it.lean = lerp(it.lean, 0.1 * d, 0.7 * bump(seg(b, -3.8, -2.7)) * carries);
    it.lean += 0.05 * walks * step(b);
    // the bang blows it over a little; it does not turn a hair
    let wind = fade(s.age, 0.7) * f64::from(s.age >= 0.0);
    it.lean -= 0.5 * d * wind;
    if tale == Tale::Dud {
        looks(s, d, &mut it);
    }
    // its cable drags behind it, and the plug hops after
    let behind = stroll(s, c, tale, b - 0.7);
    let gone = (it.at.0 - behind.0, it.at.1 - behind.1);
    let trails = if gone.0.abs() > 0.4 {
        -gone.0.signum()
    } else if turned > 0.5 {
        d
    } else {
        -d
    };
    let tail = (
        it.at.0 + trails * (2.6 + 0.35 * gone.0.abs().min(4.0)),
        it.at.1 + 1.25 + 0.12 * sin(TAU * b),
    );
    if it.out > 0.5 && !(opening(s) && b < LANDED) {
        let root = (it.at.0 + 0.7 * trails * it.size, it.at.1 + 0.75 * it.size);
        cable(
            fx,
            LOW,
            root,
            tail,
            1.1 * it.out.min(1.0),
            angle(root, tail) + 0.3 * step(b),
        );
    }
    fuse(fx, s, c, d, tale, &it);
    if !opening(s) && b < -2.6 && b > -3.45 {
        let u = bump(s.on(-3.45, -2.6));
        fx.streaks(
            up(off(it.at, angle(c, s.me), 1.2, 0.0), MID),
            angle(s.me, c),
            3.4 * u,
            1.3,
            WHITE,
            0.7 * u,
        );
    }
    stands(fx, s, &it);
    if tale == Tale::Gum {
        gum(fx, s, &it, d);
    }
    goes_off(fx, s, c, d);
    // a chain: a piece of the bolt flies on, and it goes off again
    for shot in s.shots.iter().filter(|shot| shot.from_hit) {
        if shot.flies() {
            let p = up(shot.head, MID + 1.0 + bump(shot.u));
            let a = shot.way + 16.0 * shot.gone;
            let (head, point) = (polar(shot.head, a, -1.2), polar(shot.head, a, 1.2));
            lightning(fx, p.2, &corners(head, point, 2, 0.34), 0.75, 0.24);
        }
    }
    for hit in s.blows.iter().filter(|hit| hit.i > 0) {
        bang(fx, hit.at, 2.3, hit.now, s.seed + hit.i as u64);
        pieces(fx, up(hit.at, MID + 1.0), hit.now, 3, 7.0, s.seed + 90 + hit.i as u64);
        let a = eo(seg(hit.now, 0.0, 0.12)) * (1.0 - s.on(3.2, 4.2));
        fern(
            fx,
            hit.at,
            2.4,
            eo(seg(hit.now, 0.0, 0.2)),
            mix(NEON, SOOT, seg(hit.now, 0.35, 0.8)),
            a,
            s.seed + hit.i as u64,
        );
    }
}

/// A match's first turn: there is no time for a fuse, but the thunder is in the air already: under the fight bill the page
/// crackles where the enemy will land, more and more.
fn in_the_air(fx: &mut Fx, s: &Strike, c: P) {
    if s.b >= 0.0 {
        return;
    }
    let grown = ei(s.on(-4.0, 0.0));
    let flick = (s.t * 18.0).floor() as u64;
    for i in 0..5u64 {
        let a = TAU * (i as f64 + rnd(flick, i)) / 5.0;
        let (p, q) = (polar(c, a, 1.0), polar(c, a, 1.6 + 1.7 * grown));
        fx.bolt(LOW, &corners(p, q, 2, 0.35), 0.10 + 0.06 * grown, NEON, 1.0, flick + i);
    }
    fx.lit(up(c, 2.0), NEON, 0.35 * grown, 4.5);
}

/// The dud: the fuse is out, everything stops; it looks round, over its glasses, goes nearer, and has the bang in its face.
fn looks(s: &Strike, d: f64, it: &mut Cool) {
    let b = s.b;
    let round = eio(s.on(-1.15, -0.8));
    if b < 0.0 {
        it.face = d * lerp(-0.62, 0.55, round);
        it.shades = -eo(s.on(-0.8, -0.6));
        it.eyes = eo(s.on(-0.8, -0.62));
        it.lean = d * lerp(it.lean * d, 0.12, round);
        it.at.0 += 0.5 * d * eio(s.on(-0.6, -0.2));
        it.size = 1.3;
        return;
    }
    it.size = 1.3 - 0.14 * s.on(2.0, 3.0);
    it.at.0 += 0.5 * d * (1.0 - eio(s.on(1.9, 2.6))) - 0.8 * d * fade(s.age, 0.5);
    it.face = d * lerp(0.4, -0.62, eio(s.on(1.9, 2.3)));
    it.soot = 1.0 - eio(s.on(3.0, 3.6));
    it.lean = d * 0.12 - 0.7 * d * fade(s.age, 0.6) + d * (OVER - 0.12) * eio(s.on(1.9, 2.3));
    // its glasses were blown off, and come down where they belong
    it.shades = if b < 1.7 { 2.0 } else { 0.0 };
    it.eyes = if b < 1.7 {
        1.0 - bump(s.on(0.9, 1.05)) - bump(s.on(1.2, 1.35))
    } else {
        0.0
    };
}

/// The bolt: caught, carried over, stuck on the enemy's head, burning down; and what it makes of the enemy.
fn fuse(fx: &mut Fx, s: &Strike, c: P, d: f64, tale: Tale, it: &Cool) {
    const LONG: f64 = 2.9;
    let b = s.b;
    if opening(s) || s.age > 0.0 {
        return;
    }
    let root = (c.0 + 0.12 * d, c.1 - 0.92);
    let stuck = ei(s.on(-2.72, -2.5));
    let falls = ei(s.on(-3.9, -3.5));
    let held = it.tip();
    let foot = along((held.0, held.1 - 9.0 * (1.0 - falls)), root, stuck);
    let burnt = if tale == Tale::Dud {
        0.42 * s.on(-2.4, -1.5)
    } else {
        0.86 * s.on(-2.4, -0.05)
    };
    if b > -3.9 {
        let lean = -PI / 2.0
            + d * lerp(0.1, 0.22, stuck)
            + 0.1 * ring(s.since(-2.5), 6.0, 0.4)
            + 0.12 * ring(s.since(-3.5), 6.0, 0.4);
        let head = polar(foot, lean, LONG);
        let mut pts = corners(head, foot, 3, 0.42);
        pts.reverse();
        let pts = cut(&pts, 1.0 - burnt);
        lightning(fx, MID + 0.6, &pts, 0.3, lerp(0.3, 0.78, 1.0 - burnt));
        let end = pts[pts.len() - 1];
        let out = if tale == Tale::Dud { s.on(-1.6, -1.5) } else { 0.0 };
        if b > -2.45 && out < 1.0 {
            spark(
                fx,
                up(end, MID + 1.2),
                (0.62 + 0.14 * sin(s.t * 47.0)) * (1.0 - out),
                s.t,
            );
            fx.lit(up(end, 2.5), SPARK, 0.55 * (1.0 - out), 3.0);
        }
        if tale == Tale::Dud {
            smoke(fx, end, s.since(-1.5), 4, 0.5, s.seed);
        }
    }
    bolt_lands(fx, s, held, root);
    // the enemy goes black from below, and there it stands: a bomb
    let full = if tale == Tale::Dud {
        eio(s.on(-2.3, -1.5))
    } else {
        eio(s.on(-2.3, -1.0))
    };
    let shakes = s.on(-2.2, 0.0) * if tale == Tale::Dud && b > -1.5 { 0.0 } else { 1.0 };
    let swells = 1.0 + 0.32 * ei(s.on(-1.6, 0.0)) + 0.05 * fade(s.since((2.0 * b).floor() / 2.0), 0.2) * full;
    let shake = (0.075 * shakes * sin(s.t * 71.0), 0.05 * shakes * sin(s.t * 57.0));
    if let Some(hit) = s.blows.first() {
        fx.pose(
            hit.ball,
            Pose {
                off: shake,
                squash: -0.2 * fade(s.since(-2.5), 0.25),
                way: PI / 2.0,
                size: swells,
                ..Pose::REST
            },
        );
    }
    bomb(fx, (c.0 + shake.0, c.1 + shake.1), full, swells);
}

/// The two knocks of the bolt: on its headstock, and on the enemy's head.
fn bolt_lands(fx: &mut Fx, s: &Strike, held: P, root: P) {
    for (b, at, r) in [(-3.5, held, 1.0), (-2.5, root, 1.2)] {
        let age = s.since(b);
        fx.star(up(at, MID + 0.4), r, NEON, age, s.seed + 3);
    }
}

/// A spark, `r` out, that never holds still.
fn spark(fx: &mut Fx, at: P3, r: f64, t: f64) {
    if r < 0.05 {
        return;
    }
    let flick = (t * 24.0).floor() as u64;
    let mut tool = Tool::new(Place::facing(at, 0.7 * rnd(flick, 3)).scaled(r, r));
    let star = |k: f64| -> Vec<P> {
        (0..12u64)
            .map(|i| {
                let long = if i % 2 == 0 { 1.0 + 0.4 * rnd2(flick, i) } else { 0.42 };
                polar((0.0, 0.0), i as f64 * TAU / 12.0, k * long)
            })
            .collect()
    };
    tool.slab(&star(1.25), hex(0xff9a2e)).flat();
    tool.slab(&star(1.0), SPARK).flat();
    tool.slab(&star(0.55), WHITE).flat();
    fx.tool(tool);
    fx.embers(
        at,
        None,
        (t * 3.0).fract() * 0.4,
        0.4,
        4,
        4.0,
        SPARK,
        (t * 3.0).floor() as u64,
    );
}

/// The ball at `c`, black from below up to `full` of it: at 1 it is the bomb of every cartoon, cap and gleam and all.
fn bomb(fx: &mut Fx, c: P, full: f64, size: f64) {
    if full < 0.03 {
        return;
    }
    let level = lerp(-1.0, 1.0, full);
    let from = angle((0.0, 0.0), ((1.0 - level * level).max(0.0).sqrt(), level));
    // round the bottom from the right end of its surface to the left one
    let pts: Vec<P> = (0..=24)
        .map(|i| from - (PI + 2.0 * from) * f64::from(i) / 24.0)
        .map(|a| polar((0.0, 0.0), a, 1.02))
        .collect();
    let mut t = Tool::new(Place::facing(up(c, MID + 0.2), 0.0).scaled(size, size));
    t.slab(&pts, SOOT).flat();
    if full > 0.75 {
        let shine: Vec<P> = (0..=6)
            .map(|i| polar((0.0, 0.0), 1.95 + 0.17 * f64::from(i), 0.7))
            .collect();
        t.taper(&shine, 0.12, 0.05, hex(0xcfd8ea)).flat();
        t.dot((-0.16, 0.7), 0.06, hex(0xcfd8ea)).flat();
    }
    let cap = seg(full, 0.8, 1.0);
    if cap > 0.0 {
        t.bar(-0.32, 0.84, 0.32, 0.84 + 0.36 * cap, hex(0x59607a));
    }
    fx.tool(t);
}

/// The bang on the enemy at `c`, the thunder, and the soot it shakes off.
fn goes_off(fx: &mut Fx, s: &Strike, c: P, d: f64) {
    if s.b < -1.0 {
        return;
    }
    bang(fx, c, 4.3, s.now.max(s.age), s.seed);
    thunder(fx, (c.0, c.1 - 0.55), 1.0, s.age, s.now, d, s.seed + 200);
    fx.lit(up(c, 4.0), NEON, 0.9 * fade(s.now, 0.5), 7.0);
    let Some(hit) = s.blows.first().filter(|hit| hit.landed()) else {
        return;
    };
    fx.chips(up(c, MID + 0.6), None, hit.now - 0.06, 0.8, 9, 8.0, SOOT, s.seed + 9);
    let burnt = mix(NEON, SOOT, seg(s.now, 0.45, 0.9));
    fern(
        fx,
        c,
        4.2,
        eo(seg(s.now, 0.0, 0.22)),
        burnt,
        1.0 - s.on(3.2, 4.2),
        s.seed,
    );
    if hit.popped {
        smoke(fx, c, s.since(0.5), 5, 0.8, s.seed + 40);
        return;
    }
    smoke(fx, c, s.since(0.7), 6, 0.55, s.seed + 40);
    // it is black all over, until it shakes itself
    let shaken = eio(s.on(2.0, 2.6));
    if s.now > 0.12 && shaken < 1.0 {
        let mut t = Tool::new(Place::facing(up(c, MID + 0.2), 0.0));
        t.oval((0.0, 0.0), 1.0, 1.0, SOOT).flat().glass(0.8 * (1.0 - shaken));
        fx.tool(t);
    }
}

/// Its gum: a bubble that grows by a breath a beat, bursts with the bang, and sticks to its face.
fn gum(fx: &mut Fx, s: &Strike, it: &Cool, d: f64) {
    let b = s.b;
    let mouth = it.on_face(0.0, -0.4);
    if b < 0.0 || s.age <= 0.0 {
        let breath = |b0: f64| eo(s.on(b0, b0 + 0.4)) - 0.12 * bump(s.on(b0 + 0.4, b0 + 0.5));
        let r = 0.36 * breath(-2.0) + 0.3 * breath(-1.5) + 0.28 * breath(-1.0) + 0.26 * breath(-0.5);
        if r < 0.06 {
            return;
        }
        let at = (mouth.0 - 0.8 * d * r, mouth.1 - 0.1 * r);
        let k = it.size;
        let mut t = Tool::new(it.place(MID + 0.8));
        t.oval(at, r, 0.96 * r, GUM);
        t.oval((at.0 - 0.36 * r, at.1 + 0.4 * r), 0.2 * r, 0.14 * r, WHITE)
            .flat();
        t.dot((mouth.0, mouth.1), 0.1 * k, mix(GUM, SOOT, 0.3)).flat();
        fx.tool(t);
        return;
    }
    let left = 1.0 - eio(s.on(1.5, 2.4));
    fx.star(up(it.at, MID + 0.9), 1.9, GUM, s.age, s.seed + 31);
    fx.splash(up(it.at, MID + 1.0), None, s.age, 0.7, 9, 5.0, GUM, s.seed + 32);
    if left > 0.03 {
        let mut t = Tool::new(it.place(MID + 0.8));
        let flat = jagged((0.0, 0.0), 1.05 * left, 9, 0.62, 0.35, 0.3, s.seed);
        let mid = it.on_face(0.0, -0.05 - 0.4 * (1.0 - left));
        t.slab(
            &flat.iter().map(|p| (mid.0 + p.0, mid.1 + p.1)).collect::<Vec<P>>(),
            GUM,
        );
        fx.tool(t);
    }
}

// ---- DISTORTION

/// Its pedal with the enemy where its switch is: how far it reaches from the enemy's middle to either side, past the
/// switch, and past the knobs.
const PEDAL: (f64, f64, f64) = (2.1, 1.8, 3.85);
const CASE: Col = hex(0x4a5470);
/// How far up the pedal its jack is.
const JACK: f64 = 1.05;

/// Which way up the pedal lies round the enemy at `c`: its knobs above it (1), or below where the page is too low for it.
fn upright(c: P) -> f64 {
    if c.1 < 4.6 { -1.0 } else { 1.0 }
}

/// How a round wave of `x` (turns) looks at the strength `gain`: 1 is as it was, and the more it is, the squarer.
fn driven(x: f64, gain: f64) -> f64 {
    (gain * sin(TAU * x)).clamp(-1.0, 1.0)
}

/// The pedal round the enemy at `at`, `k` of its size, its jack to the side `-d`: how strongly it distorts (1 hardly, 12
/// all it can), and how brightly its lamp shines.
fn pedal(fx: &mut Fx, at: P3, k: f64, d: f64, gain: f64, lamp: f64, t: f64) {
    let (w, lo, hi) = PEDAL;
    let c = (at.0, at.1);
    let v = upright(c);
    let mut p = Tool::new(Place::facing(at, 0.0).scaled(k, k * v));
    let plate = |i: f64| {
        let (x, y0, y1, r) = (w - i, i - lo, hi - i, 0.42);
        [
            (r - x, y0),
            (x - r, y0),
            (x, y0 + r),
            (x, y1 - r),
            (x - r, y1),
            (r - x, y1),
            (-x, y1 - r),
            (-x, y0 + r),
        ]
    };
    // the jack its plug goes into, and the one nobody uses
    p.bar(-d * w - 0.3, JACK - 0.3, -d * w + 0.3, JACK + 0.3, STEEL).metal();
    p.bar(d * w - 0.25, JACK - 0.3, d * w + 0.25, JACK + 0.3, STEEL).metal();
    p.slab(&plate(0.0), CASE);
    p.slab(&plate(0.26), hex(0x2a3044));
    // its window, and the wave in it
    p.bar(-1.55, 1.52, 1.55, 2.56, SOOT);
    p.bar(-1.42, 1.64, 1.42, 2.44, mix(hex(0x0c4a2c), NEON, 0.22 * lamp))
        .flat();
    let wave: Vec<P> = (0..=48)
        .map(|i| f64::from(i) / 48.0)
        .map(|u| (lerp(-1.36, 1.36, u), 2.04 + v * 0.27 * driven(1.5 * u - 1.1 * t, gain)))
        .collect();
    p.taper(&wave, 0.075 * k, 0.075 * k, mix(NEON, WHITE, 0.4 * lamp))
        .flat();
    // three knobs, all the way round in the end
    let far = lerp(2.4, -2.4, seg(gain, 1.0, 12.0));
    for (i, x) in [-1.28, 0.0, 1.28].into_iter().enumerate() {
        let c = (x, 3.15);
        p.dot(c, 0.44 * k, SOOT);
        let a = PI / 2.0 + far * (1.0 - 0.22 * i as f64);
        p.rod(polar(c, a, 0.1), polar(c, a, 0.38), 0.075 * k, WHITE).flat();
    }
    // the collar of its switch, dark inside: there sits the enemy
    p.oval((0.0, 0.0), 1.5, 1.5, STEEL).metal();
    p.oval((0.0, 0.0), 1.27, 1.27, SOOT).flat();
    p.dot((1.6, -1.3), 0.2 * k, mix(hex(0x5a4a20), SPARK, lamp)).flat();
    fx.tool(p);
    if lamp > 0.1 {
        fx.glow(up((c.0 + 1.6, c.1 + 1.3 * v), MID), 0.9, SPARK, 0.3 * lamp);
    }
}

/// The angle its plug swings round it at, how far through its throw it is, and so where it is.
fn thrown(s: &Strike, it: &Cool, jack: P, d: f64) -> (P, f64, f64) {
    let lets_go = -PI / 2.0 - 0.5 * d;
    if s.b < -2.0 {
        let a = lets_go - d * TAU * 2.0 * (1.0 - seg(s.b, -3.2, -2.0));
        let r = lerp(1.6, 2.5, s.on(-3.6, -2.8));
        return (polar(it.at, a, r), a, 0.0);
    }
    let u = s.on(-2.0, -1.0);
    let from = polar(it.at, lets_go, 2.5);
    let at = |u: f64| {
        let p = along(from, jack, u);
        (p.0, p.1 - 3.4 * bump(u))
    };
    let way = if u < 1.0 {
        angle(at(u - 0.03), at(u + 0.03))
    } else {
        angle((0.0, 0.0), (d, 0.0))
    };
    (at(u), way, u)
}

fn distortion(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let Some(shot) = s.shots.first() else { return };
    if opening(s) && s.b < LANDED {
        return;
    }
    let (touch, way) = shot.at(1.0);
    let c = s.aim.unwrap_or(polar(touch, way, 1.0));
    let d = if c.0 >= s.me.0 { 1.0 } else { -1.0 };
    let b = s.b;
    // it stands with its back to all of it, and nods to the beat
    let nod = fade(s.since(b.floor()), 0.3) * f64::from(b > -1.0);
    let throws = bump(s.on(-2.3, -1.7));
    let strums = fade(s.since(-0.5), 0.4);
    let it = Cool {
        at: (s.me.0 - 0.3 * d * throws, s.me.1),
        size: 1.24,
        face: -0.55 * d,
        lean: d * (OVER + 0.5 * throws - 0.16 * nod) + 0.12 * strums * sin(s.t * 60.0),
        out: pop(s.on(-4.0, -3.7)),
        ..CALM
    };
    // the pedal comes down round the enemy, and goes again when it has done its work
    let falls = ei(s.on(-3.75, -3.0));
    let gone = ei(s.on(3.1, 3.6));
    let knock = 0.06 * ring(s.since(-3.0), 9.0, 0.3) + 0.05 * ring(s.age, 9.0, 0.35);
    let gain = lerp(1.0, 12.0, eo(seg(s.now, -0.02, 0.06)));
    let jack = (c.0 - d * (PEDAL.0 + 0.95), c.1 - upright(c) * JACK);
    let plugged = s.b >= -1.0;
    if b > -3.75 && gone < 1.0 {
        let h = if falls < 1.0 {
            LOW + 0.2 + 13.0 * (1.0 - falls)
        } else {
            LOW + 0.2 + 9.0 * gone
        };
        if falls < 1.0 {
            fx.paper().ring(c, 2.6, 0.2, INK, 0.6 * s.on(-3.75, -3.2));
        }
        pedal(fx, up(c, h), 1.0 + knock, d, gain, f64::from(plugged), s.t);
        if falls >= 1.0 {
            fx.dust(c, 3.4, seg(s.since(-3.0), 0.0, 0.6), s.seed + 2);
            fx.shock(c, 4.4, seg(s.since(-3.0), 0.0, 0.4), WHITE);
        }
        if let Some(hit) = s.blows.first() {
            fx.pose(
                hit.ball,
                Pose {
                    squash: -0.26 * fade(s.since(-3.0), 0.3),
                    way: PI / 2.0,
                    off: (0.0, 0.035 * sin(s.t * 60.0) * s.on(-1.0, 0.0) * f64::from(b < 0.0)),
                    ..Pose::REST
                },
            );
        }
    }
    // its cable: swung round, let go over its shoulder, and in it goes
    let (at, way, u) = thrown(s, &it, jack, d);
    let home = eo(s.on(3.0, 3.6));
    let at = if home > 0.0 {
        along(jack, (it.at.0 + 2.6 * d, it.at.1 + 1.2), home)
    } else {
        at
    };
    if it.out > 0.5 && b > -3.7 {
        let root = (
            it.at.0 + 0.75 * d * it.size * f64::from(b > -2.0),
            it.at.1 + 0.55 * it.size,
        );
        let h = if (0.0..1.0).contains(&u) && b < -1.0 {
            MID + 2.0
        } else {
            LOW + 0.35
        };
        cable(fx, h, root, at, lerp(1.35, 1.1, u), way);
        if plugged && home <= 0.0 {
            signal(fx, s, root, at);
        }
    }
    fx.star(
        up((jack.0 + 0.9 * d, jack.1), MID + 0.3),
        1.3,
        SPARK,
        s.since(-1.0),
        s.seed + 7,
    );
    stands(fx, s, &it);
    // out comes a square: a square bang, and squares that run out over the page
    let now = s.now;
    square_bang(fx, c, 3.1, now);
    for hit in s.blows.iter().filter(|hit| hit.i > 0) {
        square_bang(fx, hit.at, 2.4, hit.now);
    }
    for i in 0..3 {
        let u = seg(now, 0.05 + 0.09 * f64::from(i), 0.75 + 0.09 * f64::from(i));
        if u > 0.0 && u < 1.0 {
            let r = 1.6 + 5.2 * eo(u);
            let loop_: Vec<(P, f64)> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)]
                .iter()
                .map(|p| ((c.0 + r * p.0, c.1 + r * p.1), 0.2 * (1.0 - u)))
                .collect();
            fx.band(MID + 0.2, loop_, NEON, 0.35, true, 1.0 - 0.6 * u);
        }
    }
    fx.lit(up(c, 3.0), NEON, 0.8 * fade(now, 0.45), 6.0);
}

/// A square bang round `c`, `r` out to its corners, `now` seconds after it.
fn square_bang(fx: &mut Fx, c: P, r: f64, now: f64) {
    let k = eo(seg(now, -0.03, 0.05)) * (1.0 - ei(seg(now, 0.2, 0.36)));
    if k < 0.04 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, LOW + 0.6), 0.0));
    for (share, col) in [(1.0, SOOT), (0.92, NEON), (0.71, PALE)] {
        for turn in [0.0, PI / 4.0] {
            let pts: Vec<P> = (0..4)
                .map(|i| polar((0.0, 0.0), turn + PI / 4.0 + f64::from(i) * PI / 2.0, share * r * k))
                .collect();
            t.slab(&pts, col).flat();
        }
    }
    fx.tool(t);
}

/// What it plays runs down the cable from `p` to `q`: a round, round wave.
fn signal(fx: &mut Fx, s: &Strike, p: P, q: P) {
    for b in [-0.5, 1.0, 2.0] {
        let u = s.on(b, b + 0.5);
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let a = angle(p, q);
        let long = dist(p, q);
        let pts: Vec<(P, f64)> = (0..=36)
            .map(|i| u * long - 2.4 + 4.8 * f64::from(i) / 36.0)
            .filter(|x| (0.2..long - 0.2).contains(x))
            .map(|x| {
                let near = bump((x - u * long + 2.4) / 4.8);
                let y = 0.95 * near * sin(TAU * (x / 1.9));
                (off(p, a, x, y), 0.13)
            })
            .collect();
        if pts.len() > 2 {
            fx.band(MID + 0.4, pts, NEON, 0.4, true, 1.0);
        }
    }
}

/// What stays of DISTORTION: the page is burnt in a square, as nothing else on it.
fn square_burn(fx: &mut Fx, s: &Strike) {
    let c = s.blows.first().map_or(s.spot(), |b| b.at);
    let u = eo(s.on(0.0, 0.5));
    for (r, w, a) in [(2.3, 0.16, 0.5), (1.75, 0.3, 0.6)] {
        let r = r * u;
        let line = [(-r, -r), (r, -r), (r, r), (-r, r), (-r, -r)].map(|p| (c.0 + p.0, c.1 + p.1));
        for q in line.windows(2) {
            fx.paper().line(q[0], q[1], w, SOOT, a);
        }
    }
}

/// Half a cube's side, and how far its depth runs up and to the right.
const HALF: f64 = 1.1;
const DEPTH: P = (0.62, 0.52);

/// How far over its corner a cube has tipped (radians, clockwise) `b` beats after it became one: it tries to roll, first to
/// one side, then to the other, and gives it one more little try every four beats.
fn tipped(b: f64) -> f64 {
    let tries = |b0: f64, far: f64| {
        let u = seg(b, b0, b0 + 1.0);
        far * if u < 0.6 {
            eo(u / 0.6)
        } else {
            1.0 - ei((u - 0.6) / 0.4)
        }
    };
    let twitch = 0.13 * bump(seg((b - 4.0).rem_euclid(4.0), 1.0, 1.6)) * f64::from(b > 4.0);
    tries(1.0, 0.5) + tries(2.0, -0.42) + twitch
}

/// The turn it misses, `left` beats before it is round again: it hops up and turns a whole side over, and is as square as
/// before; and back. How far it has turned (radians), and how high it is.
fn hops(left: f64) -> (f64, f64) {
    let (over, back) = (seg(-left, -6.0, -5.2), seg(-left, -4.0, -3.2));
    (PI / 2.0 * (eio(over) - eio(back)), 1.1 * (bump(over) + bump(back)))
}

/// The enemy is a cube until it has missed its turn.
fn cube(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Frozen {
        return;
    }
    let c = w.at;
    let b = w.age / w.beat;
    let ends = w.ended.unwrap_or(-1.0);
    let k = pop(seg(w.age, 0.0, 0.16)) * (1.0 - ei(seg(ends, 0.0, 0.14)));
    if ends >= 0.0 {
        // round again: plop, and its corners fly
        fx.star(up(c, MID), 1.9, NEON, ends, w.seed);
        for i in 0..4 {
            let a = PI / 4.0 + f64::from(i) * PI / 2.0;
            let u = seg(ends, 0.0, 0.7);
            if u < 1.0 {
                let p = polar(c, a, 1.2 + 2.4 * eo(u));
                let mut t =
                    Tool::new(Place::facing(up(p, MID + 2.0 * bump(u)), a + 5.0 * u).scaled(1.0 - ei(u), 1.0 - ei(u)));
                t.slab(&[(0.45, 0.0), (-0.3, 0.4), (-0.15, 0.0), (-0.3, -0.4)], w.glass);
                fx.tool(t);
            }
        }
    }
    if k < 0.05 {
        return;
    }
    let (turned, high) = w.left.map_or((0.0, 0.0), |l| hops(l / w.beat));
    let lean = if turned.abs() > 0.0 { 0.0 } else { tipped(b) };
    let (cn, sn) = (cos(lean.abs()), sin(lean.abs()));
    let side = if lean < 0.0 { -1.0 } else { 1.0 };
    // it turns about the corner it stands on: its middle goes round that
    let mid = (side * HALF * (1.0 - cn + sn), HALF * (sn + cn - 1.0) + high);
    let lean = lean + turned;
    fx.pose(
        w.ball,
        Pose {
            off: (mid.0, -mid.1),
            roll: lean.to_degrees(),
            squash: 0.0,
            ..Pose::REST
        },
    );
    let at = (c.0 + mid.0, c.1 - mid.1);
    let corner = |i: i32| -> P {
        let (x, y) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][i.rem_euclid(4) as usize];
        let (x, y) = (HALF * k * x, HALF * k * y);
        (x * cos(lean) + y * sin(lean), y * cos(lean) - x * sin(lean))
    };
    let deep = |p: P| (p.0 + DEPTH.0 * k, p.1 + DEPTH.1 * k);
    let mut t = Tool::new(Place::facing(up(at, LOW + 0.45), 0.0));
    for i in 0..4 {
        let (p, q) = (corner(i), corner(i + 1));
        // the way this side looks
        let n = (q.1 - p.1, p.0 - q.0);
        if n.0 * DEPTH.0 + n.1 * DEPTH.1 > 0.0 {
            let lit = seg(n.1 - n.0, -2.4, 2.4);
            t.slab(
                &[p, q, deep(q), deep(p)],
                mix(mix(w.glass, SOOT, 0.5), mix(w.glass, WHITE, 0.45), lit),
            );
        }
    }
    let front: Vec<P> = (0..4).map(corner).collect();
    t.slab(&front, w.glass);
    fx.tool(t);
    // over the ball: its rim is gone, and the light lies on a flat face
    let rim: Vec<(P, f64)> = (0..=28)
        .map(|i| polar(at, f64::from(i) * TAU / 28.0, 0.99 * k))
        .map(|p| (p, 0.1))
        .collect();
    fx.band(MID + 0.12, rim, w.glass, 0.0, false, 1.0);
    let mut t = Tool::new(Place::facing(up(at, MID + 0.2), 0.0));
    let on = |x: f64, y: f64| (x * cos(lean) + y * sin(lean), y * cos(lean) - x * sin(lean));
    for (x, wide) in [(-0.72, 0.16), (-0.42, 0.07)] {
        t.slab(
            &[
                on(x, 0.95),
                on(x + wide, 0.95),
                on(x + wide - 0.34, 0.2),
                on(x - 0.34, 0.2),
            ]
            .map(|p| (p.0 * k, p.1 * k)),
            WHITE,
        )
        .flat()
        .glass(0.75);
    }
    fx.tool(t);
    // clunk, whenever it falls back on its face
    for (b0, x) in [(2.0, 1.0), (3.0, -1.0)] {
        let age = (b - b0) * w.beat;
        fx.dust((c.0 + x * 0.6, c.1 + HALF), 1.3, seg(age, 0.0, 0.4), w.seed + 5);
    }
}

// ---- TAPPING

/// How high over its feet its ball is as it walks, and how near the page's upper edge it goes.
const STILTS: f64 = 5.2;
const CEILING: f64 = 2.7;
/// How high over the enemy it dances: over the number, that stands between its legs.
const OVER_IT: f64 = 3.55;
/// How big it is up there.
const TALL: f64 = 1.3;
/// Where a toe comes down: on one of the enemy's shoulders, as far from its middle (over its head stands the number).
const SHOULDER: P = (0.66, 0.62);
/// How thick its legs are at the hip and at the ankle.
const THICK: P = (1.05, 0.52);
/// How big its shoes are, and where a shoe's ankle is from the tip of its sole: back and up.
const SHOE: f64 = 1.25;
const ANKLE: P = (0.78, 0.86);
/// When it looks at its feet, and when these begin to slide apart; on the third beat after the one it sits.
const LOOKS_DOWN: f64 = 2.1;
const SLIDES: f64 = 2.4;
const SPLITS: f64 = 3.0;
/// Patent leather and white leather.
const PATENT: Col = hex(0x20222e);
const LEATHER: Col = hex(0xf7f3e8);

/// A step of its: the foot (0 the one nearer to the enemy, 1 the other), when it lifts it and when it puts it down, and
/// where.
type Step = (usize, f64, f64, P);
/// Which of its steps land on the enemy.
const TAPS: [usize; 3] = [4, 6, 8];
/// Which of them burn their print into the page.
const PRINTS: [usize; 3] = [2, 3, 5];

/// Whether the enemy at `e` is no longer there `b` beats after the one: its ball has burst.
fn left(s: &Strike, b: f64) -> bool {
    s.blows
        .iter()
        .any(|w| w.popped && 0.5 * f64::from(w.slot as u32) < b - 0.01)
}

/// Where everybody else is but itself and the enemy at `e`.
fn others(s: &Strike, e: P) -> impl Iterator<Item = P> {
    (s.foes.iter().chain(&s.mates))
        .map(|o| o.at)
        .filter(move |&o| dist(o, e) > 0.5 && dist(o, s.me) > 0.5)
}

/// Where the tip of its shoe is on the page beside the enemy at `e`, on the side `side`: where it treads on nobody.
fn floor(s: &Strike, e: P, side: f64) -> P {
    let room = |p: P| others(s, e).map(|o| dist(o, p)).fold(1.9, f64::min);
    let mut best = (e.0 + 2.3 * side, e.1 + 1.25);
    for (x, y) in [(2.5, 0.5), (2.2, 1.75), (2.6, -0.5), (1.9, 2.1)] {
        let p = (e.0 + x * side, e.1 + y);
        if room(p) > room(best) + 0.2 {
            best = p;
        }
    }
    best
}

/// How far to the side `side` of the enemy at `e` a leg can lie on the page before it lies over somebody.
fn reach(s: &Strike, e: P, side: f64) -> f64 {
    (others(s, e))
        .filter(|o| (o.1 - e.1).abs() < 1.8 && (o.0 - e.0) * side > 0.0)
        .map(|o| (o.0 - e.0).abs() - 1.3)
        .fold(4.7, f64::min)
        .max(2.4)
}

/// Its steps from its mat to the enemy at `e`, and its dance there: a toe on the one shoulder, over with it, a toe of the
/// other foot, back with that, and the first again from the other side.
fn steps(s: &Strike, e: P, d: f64) -> [Step; 10] {
    let h = s.me;
    let (near, far) = (floor(s, e, -d), floor(s, e, d));
    let half = along(h, near, 0.5);
    let on = |side: f64, b: f64| {
        let y = if left(s, b) { -0.4 } else { SHOULDER.1 };
        (e.0 + SHOULDER.0 * side * d, e.1 - y)
    };
    [
        (1, -9.0, -3.5, (h.0 - 0.8 * d, h.1 + 0.7)),
        (0, -9.0, -3.0, (h.0 + 0.8 * d, h.1 + 0.7)),
        (0, -2.75, -2.0, (half.0 + 0.8 * d, half.1 + 0.6)),
        (1, -1.75, -1.0, near),
        (0, -0.75, 0.0, on(-1.0, 0.0)),
        (0, 0.12, 0.5, far),
        (1, 0.62, 1.0, on(-1.0, 1.0)),
        (1, 1.12, 1.5, near),
        (0, 1.62, 2.0, on(1.0, 2.0)),
        (0, 2.08, 2.3, far),
    ]
}

/// Where its foot `i` is at the beat `b`, and how high it lifts it.
fn foot_at(steps: &[Step], i: usize, b: f64) -> (P, f64) {
    let mine = || steps.iter().filter(move |st| st.0 == i);
    let to = mine().find(|st| b < st.2);
    let from = mine().rev().find(|st| b >= st.2);
    match (from, to) {
        (Some(p), Some(q)) => {
            let u = seg(b, q.1, q.2);
            let lift = bump(lerp(u, eo(u), 0.2));
            let on = eio(u);
            let at = along(p.3, q.3, on);
            ((at.0, at.1 - 1.5 * lift), lift)
        }
        (Some(p), None) => (p.3, 0.0),
        (None, Some(q)) => (q.3, 0.0),
        (None, None) => ((0.0, 0.0), 0.0),
    }
}

/// One of its legs: a bolt from the hip to the ankle, its knee out to the side `out`; `bent` how much it is one.
fn leg(fx: &mut Fx, h: f64, (hip, ankle): (P, P), out: f64, bent: f64, k: f64) {
    let a = angle(hip, ankle);
    let long = dist(hip, ankle);
    // (the nearer the foot, the farther out the knee)
    let knee = bent * (0.3 + 0.13 * long + 0.24 * (3.4 - long).max(0.0));
    let pts = [
        hip,
        off(hip, a, 0.40 * long, -out * knee),
        off(hip, a, 0.60 * long, out * 0.10 * long),
        ankle,
    ];
    let mut t = Tool::new(Place::page(h));
    planks(&mut t, &pts, (-sin(a), cos(a)), THICK.0 * k, THICK.1 * k);
    fx.tool(t);
}

/// Where the ankle of a shoe is whose sole ends at `tip`, its toe to the side `to` and turned up by `up` (radians).
fn ankle(tip: P, to: f64, up: f64, k: f64) -> P {
    let (c, n) = (cos(up), sin(up));
    let (x, y) = (-ANKLE.0 * SHOE * k, ANKLE.1 * SHOE * k);
    (tip.0 + to * (x * c - y * n), tip.1 - (x * n + y * c))
}

/// A tap shoe, its sole's tip at `tip`: white leather, toe and heel of black patent, a bow, and iron under both.
fn tap_shoe(fx: &mut Fx, h: f64, tip: P, to: f64, turned: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let (c, n) = (cos(turned), sin(turned));
    // (its own page: x to its toe, y up, the tip of its sole the middle)
    let p = |x: f64, y: f64| (to * (x * c - y * n), x * n + y * c);
    let mut t = Tool::new(Place::facing(up(tip, h), 0.0).scaled(SHOE * k, SHOE * k));
    t.slab(&[p(-0.62, -0.12), p(0.12, -0.12), p(0.2, 0.04), p(-0.62, 0.04)], STEEL)
        .metal();
    t.slab(
        &[p(-1.24, -0.12), p(-0.88, -0.12), p(-0.88, 0.04), p(-1.24, 0.04)],
        STEEL,
    )
    .metal();
    t.slab(
        &[
            p(-1.24, 0.0),
            p(-0.9, 0.0),
            p(-0.82, 0.12),
            p(-0.62, 0.0),
            p(0.1, 0.0),
            p(0.3, 0.12),
            p(0.32, 0.3),
            p(0.14, 0.46),
            p(-0.24, 0.52),
            p(-0.5, 0.66),
            p(-0.56, 0.96),
            p(-1.18, 0.96),
            p(-1.24, 0.5),
        ],
        LEATHER,
    );
    t.slab(
        &[
            p(-0.2, 0.0),
            p(0.1, 0.0),
            p(0.3, 0.12),
            p(0.32, 0.3),
            p(0.14, 0.46),
            p(-0.12, 0.5),
        ],
        PATENT,
    )
    .flat();
    t.slab(&[p(-1.24, 0.0), p(-0.9, 0.0), p(-0.94, 0.44), p(-1.24, 0.5)], PATENT)
        .flat();
    t.rod(p(0.04, 0.36), p(0.16, 0.3), 0.055 * SHOE * k, WHITE).flat();
    t.dot(p(-0.62, 0.74), 0.15 * SHOE * k, NEON).flat();
    t.dot(p(-0.36, 0.7), 0.15 * SHOE * k, NEON).flat();
    fx.tool(t);
}

fn tapping(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let Some(shot) = s.shots.first() else { return };
    if opening(s) && s.b < LANDED {
        return;
    }
    let (touch, way) = shot.at(1.0);
    let e = s.aim.unwrap_or(polar(touch, way, 1.0));
    let d = if e.0 >= s.me.0 { 1.0 } else { -1.0 };
    let b = s.b;
    let steps = steps(s, e, d);
    // up it goes: a bolt under one side, a bolt under the other
    let rises = 0.45 * pop(s.on(-3.62, -3.3)) + 0.55 * pop(s.on(-3.12, -2.8));
    let feet = [foot_at(&steps, 0, b), foot_at(&steps, 1, b)];
    // it dances and does not look; and then it does look, at its feet, and they slide apart
    let dances = eio(s.on(-1.0, -0.15));
    let looks = eio(s.on(LOOKS_DOWN, LOOKS_DOWN + 0.22));
    let slides = ei(s.on(SLIDES, SPLITS));
    let home = eio(s.on(3.75, 4.4));
    let bare = left(s, 3.0);
    let sits = (e.0, e.1 - if bare { 1.1 } else { 2.3 });
    // over both feet as it walks; over the enemy from one side to the other and back as it dances, down and up with
    // every step
    let walks = (
        0.5 * (feet[0].0.0 + feet[1].0.0),
        (feet[0].0.1.max(feet[1].0.1) - STILTS + 0.3 * bump(feet[0].1.max(feet[1].1))).max(CEILING),
    );
    let sways = if b < 2.0 {
        -cos(PI * b.max(0.0))
    } else {
        -(1.0 - eio(s.on(2.0, 2.3)))
    };
    let dips = if (0.0..2.3).contains(&b) {
        bump((2.0 * b).fract())
    } else {
        0.0
    };
    let shivers = 0.1 * sin(70.0 * s.t) * looks * (1.0 - s.on(SPLITS - 0.1, SPLITS));
    let high = (e.0 + 0.8 * d * sways + shivers, e.1 - OVER_IT - 0.3 * dips);
    let high = along(walks, high, dances);
    let body = (lerp(s.me.0, high.0, rises.min(1.0)), lerp(s.me.1, high.1, rises));
    let mut at = along(body, sits, slides);
    let after = s.since(SPLITS);
    at.1 -= 0.3 * ring(after, 2.4, 0.5).abs();
    let at = along(at, s.me, home);
    let calm = eo(s.on(3.5, 3.62));
    // (its glasses slide down its nose, and jump up as it sits: ouch)
    let jump = bump(seg(s.b, SPLITS, 3.5));
    let it = Cool {
        at: (at.0, at.1 - 1.4 * bump(home)),
        size: lerp(1.0, TALL, rises.min(1.0)) - (TALL - 1.16) * home,
        face: d * lerp(lerp(lerp(0.42, -0.4, dances), 0.0, looks), -0.5, home),
        lean: d * lerp(
            lerp(-OVER, 0.32 * sways, dances * (1.0 - slides)) * (1.0 - slides),
            OVER,
            home,
        ) + 0.35 * ring(after, 2.0, 0.7),
        out: pop(s.on(-4.0, -3.7)),
        shades: if b < SPLITS {
            -looks
        } else {
            lerp(-1.0, 0.0, eo(s.on(SPLITS, 3.2))) * (1.0 - calm) + 1.35 * jump
        },
        eyes: looks * (1.0 - calm),
        squash: -0.24 * fade(after, 0.35) + 0.05 * dips * dances,
        ..CALM
    };
    // its legs, in tap shoes; flat on the page in the end, and back into its ball
    let folds = eio(s.on(3.6, 3.85));
    if b > -3.6 && folds < 1.0 {
        for i in [1, 0] {
            let side = if i == 0 { d } else { -d };
            let shows = eo(s.on(-3.12 - 0.5 * i as f64, -2.82 - 0.5 * i as f64)) * (1.0 - folds);
            // (as it dances each toe points at the enemy, as it slides away from it)
            let inward = i as f64 > 0.5 || b > -0.4;
            let to = if b >= SLIDES || !inward { side } else { -side };
            let (foot, lift) = feet[i];
            // (they turn out on their heels, and off they go)
            let foot = if b < SLIDES {
                foot
            } else {
                let flat = if bare { 0.2 } else { -0.5 };
                let far = (e.0 + reach(s, e, side) * side, e.1 + flat);
                along((foot.0 + 1.5 * side, foot.1), far, slides)
            };
            let turned = if b < SLIDES { -0.45 * lift } else { 0.5 * slides };
            let hip = (it.at.0 + 0.5 * side * it.size, it.at.1 + 0.82 * it.size);
            let tip = along(hip, foot, shows);
            let k = shows.max(0.3);
            leg(
                fx,
                MID + 0.3,
                (hip, ankle(tip, to, turned, k)),
                side,
                1.0 - 0.75 * slides,
                1.0 - 0.4 * folds,
            );
            tap_shoe(fx, MID + 0.9, tip, to, turned, k);
        }
    }
    // each foot it puts down burns its print, and clacks
    for (i, st) in steps.iter().enumerate().skip(2) {
        let age = s.since(st.2);
        if PRINTS.contains(&i) {
            let old = mix(NEON, SOOT, seg(age, 0.2, 0.6));
            fern(
                fx,
                st.3,
                1.0,
                eo(seg(age, 0.0, 0.12)),
                old,
                f64::from(age > 0.0) * (1.0 - s.on(3.4, 4.2)),
                s.seed + i as u64,
            );
        }
        if !TAPS.contains(&i) || left(s, st.2) {
            fx.dust(st.3, 1.1, seg(age, 0.0, 0.4), s.seed + i as u64);
        }
    }
    for hit in s.blows.iter().filter(|hit| hit.slot < 6) {
        let side = if hit.slot == 4 { d } else { -d };
        let p = (hit.at.0 + SHOULDER.0 * side, hit.at.1 - SHOULDER.1);
        pieces(fx, up(p, MID + 1.0), hit.now, 3, 4.5, s.seed + 40 + hit.i as u64);
    }
    // the enemy looks round to where it was tapped, and there is nobody; in the end it is as flat as a cushion
    if let Some(hit) = s.blows.last().filter(|hit| !hit.popped && !hit.shielded) {
        let flat = f64::from(b >= SPLITS) * (1.0 - eo(s.on(3.8, 4.1)));
        let turns = |from: f64, side: f64| side * d * bump(s.on(from + 0.15, from + 0.95));
        fx.pose(
            hit.ball,
            Pose {
                squash: -0.42 * flat,
                way: PI / 2.0,
                off: (0.0, 0.3 * flat),
                roll: 24.0 * (turns(0.0, -1.0) + turns(1.0, -1.0) + turns(2.0, 1.0)),
                ..Pose::REST
            },
        );
    }
    fx.dust((e.0, e.1 + 0.6), 3.2, seg(after, 0.0, 0.6), s.seed + 21);
    stands(fx, s, &it);
}

/// What stays of TAPPING: the prints of its two feet.
fn toe_prints(fx: &mut Fx, s: &Strike) {
    let e = s.blows.first().map_or(s.spot(), |b| b.at);
    let steps = steps(s, e, s.dir());
    for i in PRINTS {
        let st = &steps[i];
        fern(
            fx,
            st.3,
            0.95,
            1.0,
            SOOT,
            0.55 * f64::from(s.b > st.2),
            s.seed + i as u64,
        );
    }
}

// ---- GLASSES OFF

/// How big it is after each of its three steps toward us.
const NEARER: [f64; 4] = [1.2, 1.5, 1.95, 2.5];
/// How far it comes out into the page and down it as it does (the camera's row for it says the same, and the slip with the
/// special's name hangs over the picture's upper edge), and how far it keeps from the nearest enemy.
const COMES: P = (4.5, 1.6);
const APART: f64 = 5.6;
/// How near the page's sides, its upper and its lower edge its face may be: all of it is to be seen.
const ROOM: (f64, f64, f64) = (3.3, 5.6, 4.4);
/// When it pushes its glasses up, and when they are back on its nose at the earliest (beats).
const OFF: f64 = -1.5;
const ON_AGAIN: f64 = 2.5;

/// The blows it strikes itself, by its look.
fn seen(s: &Strike) -> Vec<Blow> {
    (s.blows.iter()).filter(|b| b.kind == HitKind::Own).copied().collect()
}

/// Where it looks at the beat `b`: at each of them on its own hit, and from one to the next in between.
fn gaze(hits: &[Blow], b: f64) -> P {
    let mut at = hits[0].at;
    for q in hits.windows(2) {
        let (b0, b1) = (0.5 * q[0].slot as f64 + 0.3, 0.5 * q[1].slot as f64);
        if b >= b0 {
            at = along(q[0].at, q[1].at, eio(seg(b, b0, b1)));
        }
    }
    at
}

fn glasses_off(fx: &mut Fx, s: &Strike) {
    let hits = seen(s);
    if hits.is_empty() || (opening(s) && s.b < LANDED) {
        return;
    }
    let (b, d) = (s.b, s.dir());
    let last = 0.5 * hits.iter().map(|h| h.slot).max().unwrap_or(0) as f64;
    let shuts = last + 0.6;
    let clack = ON_AGAIN.max(shuts + 0.7);
    let back = eio(s.on(clack + 0.35, clack + 1.0));
    fx.dim(0.55 * eio(s.on(-4.0, -1.8)) * (1.0 - eio(s.on(clack, clack + 1.0))));
    // step, step, step: nearer to us every time
    let mut size = NEARER[0];
    for (i, w) in NEARER.windows(2).enumerate() {
        size += (w[1] - w[0]) * pop(s.on(i as f64 - 4.0, i as f64 - 3.65));
    }
    let size = lerp(size, 1.16, back);
    let near = s.foes.iter().map(|foe| d * foe.at.0).fold(f64::INFINITY, f64::min);
    let out = (d * s.me.0 + COMES.0).min(near - APART).max(d * s.me.0);
    let to = (
        (d * out).clamp(ROOM.0, s.page.0 - ROOM.0),
        (s.me.1 + COMES.1).clamp(ROOM.1, s.page.1 - ROOM.2),
    );
    let place = |size: f64| along(s.me, to, seg(size, NEARER[0], NEARER[3]));
    let mat = place(size);
    let turned = eio(s.on(-1.1, -0.7));
    let to_us = eio(s.on(shuts, shuts + 0.4));
    let away = eio(s.on(clack + 0.3, clack + 0.7));
    let steps = if b < -1.7 { 0.07 * sin(TAU * b) } else { 0.0 };
    let opens = eo(seg(s.age, -0.07, 0.03));
    let open = if b < 0.0 && s.age < 0.0 { 0.1 + 0.9 * opens } else { 1.0 };
    let kick = fade(s.now, 0.5) * f64::from(s.now >= 0.0);
    // it has looked at them; and then it looks at us, and one can see it coming
    let stares = ei(s.on(shuts + 0.3, clack - 0.14));
    let it = Cool {
        at: (
            mat.0 - 0.25 * d * kick,
            mat.1 + (0.04 * f64::from(b > 0.0 && b < shuts) + 0.05 * stares * f64::from(b < clack)) * sin(s.t * 70.0),
        ),
        size,
        face: d * lerp(lerp(lerp(-0.45, 0.62, turned), 0.0, to_us), -0.5, away),
        lean: d * lerp(lerp(OVER, -OVER, turned), OVER, away) + steps - 0.25 * d * kick,
        out: pop(s.on(-4.0, -3.7)),
        shades: eo(s.on(OFF, OFF + 0.22)) * (1.0 - ei(s.on(clack - 0.14, clack))),
        eyes: if b < OFF {
            0.0
        } else if b < clack {
            open
        } else {
            0.0
        },
        mean: true,
        ..CALM
    };
    // they all know what is coming: up go its glasses, and they shiver, and make themselves small
    let fear = s.on(OFF, OFF + 0.4) * f64::from(s.age <= 0.0);
    if fear > 0.0 {
        for foe in &s.foes {
            fx.pose(
                foe.ball,
                Pose {
                    off: (0.06 * fear * sin(s.t * 83.0 + foe.at.1), 0.0),
                    size: 1.0 - 0.14 * fear,
                    ..Pose::REST
                },
            );
        }
    }
    for i in 0..3 {
        let age = s.since(f64::from(i) - 4.0);
        let at = place(NEARER[i as usize + 1]);
        let foot = (at.0, at.1 + 0.8 * NEARER[i as usize + 1]);
        fx.dust(
            foot,
            1.6 * NEARER[i as usize + 1],
            seg(age, 0.0, 0.55),
            s.seed + i as u64,
        );
        fx.shock(at, 2.4 * NEARER[i as usize + 1], seg(age, 0.0, 0.4), NEON);
    }
    // what it looks at
    let looks = opens * (1.0 - ei(s.on(last + 0.4, shuts)));
    if looks > 0.02 && s.age > -0.07 {
        let aim = gaze(&hits, b);
        let flip = if (s.t * 13.0).floor().rem_euclid(2.0) < 1.0 {
            1.0
        } else {
            -1.0
        };
        for side in [-1.0, 1.0] {
            let p = it.eye(side);
            let q = (aim.0, aim.1 + 0.3 * side * d);
            let reach = along(p, q, seg(s.age, -0.07, 0.0));
            let n = (dist(p, q) / 2.6).round().max(2.0) as usize;
            lightning(
                fx,
                MID + 0.8,
                &corners(p, reach, n, 0.36 * flip * side),
                1.0 * looks,
                0.62 * looks,
            );
        }
        fx.lit(up(aim, 2.5), NEON, 0.8 * looks, 5.0);
        fx.lit(up(it.at, 3.5), NEON, 0.5 * looks, 5.0);
        fx.embers(
            up(aim, MID + 1.0),
            None,
            (s.t * 4.0).fract() * 0.35,
            0.35,
            7,
            7.0,
            NEON,
            (s.t * 4.0).floor() as u64,
        );
    }
    burnt_line(fx, &hits, b, NEON, SOOT);
    for hit in hits.iter().filter(|hit| !hit.shielded) {
        bang(fx, hit.at, 2.9, hit.now, s.seed + hit.i as u64);
        bones_show(fx, s, hit);
    }
    stands(fx, s, &it);
    if stares > 0.0 && b < clack {
        let flick = (s.t * 24.0).floor() as u64;
        for side in [-1.0, 1.0] {
            let eye = it.eye(side);
            fx.glow(up(eye, MID + 1.0), 1.0 + 2.0 * stares, NEON, 0.5 * stares);
            for i in 0..3 {
                let a = PI * (0.5 - 0.5 * side) + side * 0.9 * (f64::from(i) - 1.0) + 0.4 * rnd2(flick, i as u64);
                let long = (0.8 + 2.6 * stares) * (0.7 + 0.3 * rnd2(flick, 9 + i as u64));
                let way = corners(polar(eye, a, 0.5), polar(eye, a, 0.5 + long), 3, 0.3);
                fx.bolt(MID + 1.2, &way, 0.10 + 0.08 * stares, NEON, 1.0, flick);
            }
        }
        fx.lit(up(it.at, 3.5), NEON, 0.7 * stares, 6.0);
    }
    for side in [-1.0, 1.0] {
        smoke(fx, it.eye(side), s.since(clack + 0.05), 3, 0.6, s.seed + 81);
    }
    let age = s.since(clack);
    fx.star(
        up((it.at.0 + 0.8 * it.size, it.at.1 - 0.35 * it.size), MID + 1.4),
        1.5,
        WHITE,
        age,
        s.seed + 71,
    );
    fx.shock(it.at, 3.4, seg(age, 0.0, 0.35), WHITE);
}

/// The line its look burns into the page from one of them to the next, as far as it has got at the beat `b`.
fn burnt_line(fx: &mut Fx, hits: &[Blow], b: f64, hot: Col, cold: Col) {
    for q in hits.windows(2) {
        let (b0, b1) = (0.5 * q[0].slot as f64 + 0.3, 0.5 * q[1].slot as f64);
        let u = eio(seg(b, b0, b1));
        if u < 0.02 {
            continue;
        }
        let col = mix(hot, cold, seg(b - b1, 0.2, 0.9));
        let a = angle(q[0].at, q[1].at);
        let long = dist(q[0].at, q[1].at) * u;
        let n = (long / 0.7).ceil().max(1.0) as u32;
        let at = |j: u32| {
            off(
                q[0].at,
                a,
                long * f64::from(j) / f64::from(n),
                if j.is_multiple_of(2) { 0.26 } else { -0.26 },
            )
        };
        for j in 0..n {
            for across in [-0.32, 0.32] {
                let (p, r) = (at(j), at(j + 1));
                fx.paper()
                    .line(off(p, a, 0.0, across), off(r, a, 0.0, across), 0.2, col, 0.9);
            }
        }
    }
}

/// What stays of GLASSES OFF: the two lines its eyes have burnt from one to the next, and where each of them stood.
fn looked_at(fx: &mut Fx, s: &Strike) {
    let hits = seen(s);
    if hits.is_empty() {
        return;
    }
    burnt_line(fx, &hits, s.b, NEON, SOOT);
    for hit in &hits {
        fern(
            fx,
            hit.at,
            2.6,
            eo(seg(hit.now, 0.0, 0.25)),
            mix(NEON, SOOT, seg(hit.now, 0.3, 0.8)),
            0.75 * f64::from(hit.now > 0.0),
            s.seed + hit.i as u64,
        );
    }
}

/// How a skeleton stands: its elbows and hands, its knees and feet, the left ones first.
type Stance = [P; 8];
/// Struck, two ways; and when it finds out that one can see it: it covers itself.
const STRUCK: [Stance; 2] = [
    [
        (-0.62, 0.52),
        (-0.86, 1.02),
        (0.62, 0.52),
        (0.86, 1.02),
        (-0.42, -0.56),
        (-0.74, -0.98),
        (0.42, -0.56),
        (0.74, -0.98),
    ],
    [
        (-0.72, 0.3),
        (-1.06, 0.62),
        (0.72, 0.3),
        (1.06, 0.62),
        (-0.55, -0.42),
        (-0.4, -1.0),
        (0.55, -0.42),
        (0.4, -1.0),
    ],
];
const COVERS: Stance = [
    (-0.64, 0.0),
    (-0.1, -0.33),
    (0.64, 0.0),
    (0.12, -0.27),
    (-0.08, -0.66),
    (-0.34, -1.04),
    (0.08, -0.66),
    (0.34, -1.04),
];

/// How big a skeleton is (a ball's radius to its feet, about).
const XRAY: f64 = 1.12;

/// Its look goes right through them: a black ball and the skeleton in it, struck at first, and then very much ashamed.
fn bones_show(fx: &mut Fx, s: &Strike, hit: &Blow) {
    let b = hit.now / s.beat;
    if !(0.0..2.2).contains(&b) {
        return;
    }
    let goes = ei(seg(b, 1.85, 2.15));
    let k = 1.0 - goes;
    let ashamed = eo(seg(b, 0.5, 0.75));
    let struck = STRUCK[((s.t * 11.0).floor().rem_euclid(2.0)) as usize];
    let stance: Stance = std::array::from_fn(|i| along(struck[i], COVERS[i], ashamed));
    let mut t = Tool::new(Place::facing(up(hit.at, MID + 0.3), 0.0).scaled(k, k));
    let big = XRAY * k;
    if !hit.popped {
        t.oval((0.0, 0.0), XRAY + 0.34, XRAY + 0.34, NEON).flat();
        t.oval((0.0, 0.0), XRAY + 0.22, XRAY + 0.22, SOOT).flat();
    }
    fx.tool(t);
    // it trembles at the knees, and looks to one side and the other
    let quake = 0.03 * sin(s.t * 50.0) * ashamed;
    let look = if b < 1.25 { -1.0 } else { 1.0 } * ashamed;
    let mut t = Tool::new(Place::facing(up((hit.at.0 + quake, hit.at.1 + 0.05), MID + 0.45), 0.0).scaled(big, big));
    bones(&mut t, big, &stance, look);
    fx.tool(t);
}

/// A skeleton's bones on a page of their own, `k` its size; it looks to the side `look`.
fn bones(t: &mut Tool, k: f64, stance: &Stance, look: f64) {
    let shin = 0.095 * k;
    for (hip, knee, foot) in [(-0.15, 4, 5), (0.15, 6, 7)] {
        t.taper(
            &[(hip, -0.24), stance[knee], stance[foot]],
            1.15 * shin,
            0.9 * shin,
            BONE,
        );
        let (x, y) = stance[foot];
        t.rod((x - 0.02, y), (x + 0.20 * hip.signum(), y - 0.02), shin, BONE);
        t.dot(stance[knee], 1.3 * shin, BONE);
    }
    t.oval((0.0, -0.24), 0.25, 0.13, BONE);
    t.rod((0.0, 0.5), (0.0, -0.2), 0.085 * k, BONE);
    for (y, w) in [(0.31, 0.37), (0.13, 0.33), (-0.04, 0.23)] {
        t.rod((-w, y), (w, y), 0.062 * k, BONE);
    }
    for (shoulder, elbow, hand) in [(-0.33, 0, 1), (0.33, 2, 3)] {
        t.taper(
            &[(shoulder, 0.33), stance[elbow], stance[hand]],
            1.1 * shin,
            0.9 * shin,
            BONE,
        );
        t.dot(stance[elbow], 1.25 * shin, BONE);
        t.dot(stance[hand], 1.9 * shin, BONE);
    }
    // the skull: its jaw with the teeth in it, its dome, two holes that stare
    let x = 0.09 * look;
    t.bar(-0.19 + x, 0.40, 0.19 + x, 0.62, BONE);
    t.oval((x, 0.80), 0.36, 0.32, BONE);
    for side in [-0.14, 0.14] {
        t.oval((side + 1.7 * x, 0.76), 0.11, 0.12, SOOT).flat();
    }
    for side in [-0.07, 0.07] {
        t.rod((side + x, 0.40), (side + x, 0.52), 0.02 * k, SOOT).flat();
    }
}
