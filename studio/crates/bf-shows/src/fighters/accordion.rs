//! ACCORDION's show ([`Show`]): its four attacks as Bar Fight's page draws them. All it has is a bellows: here it is a
//! worm's body, a duck's neck, a grandee's ruff, and what one blows balloons up with.
//!
//! - Ordinary, Bellows bite (wave, dig): a caterpillar that is a bellows inches over the page and eats its way through the
//!   music, bites the enemy and shakes it, burps, folds itself up, and flies home as a butterfly.
//! - LV2, POLKA (3 shots): a duck with a concertina for a neck waddles up and does a duck's dance: it pecks on the one,
//!   flaps on two, bumps the enemy with its bottom on three, bows, and leaves.
//! - LV3, SQUEEZEBOX (shield): its ball puts on a great white ruff, which breathes; whoever hits it gets its air in his
//!   face. The caterpillar that goes with it wears a small one too.
//! - LOW, FULL BELLOWS (every ball): an air pump: a hose to every enemy, three strokes, and they are as fat as balloons;
//!   then the hoses pop off and each flies about like a balloon that was let go.
//!
//! From Boxing: the bellows that bite. New: the rest.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wear, Worn, hex, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(bellows_bite).hit(BITE),
    lv2: Act::new(polka).marks(footprints).hit(BITE),
    lv3: Act::new(squeezebox).hit(BITE),
    low: Act::new(full_bellows).marks(loops).hit(BITE),
    wears: Some(ruffed),
};

// (no shared star: a special's has a frame of ink behind it, and nothing here is that grim)
const BITE: Hit = Hit {
    star: 0.0,
    light: 0.25,
    dust: 0.0,
    ..Hit::FULL.in_col(PEARL_HI)
};

const PEARL: Col = hex(0xe83c78);
const PEARL_LO: Col = hex(0x8c1444);
const PEARL_HI: Col = hex(0xffc0d4);
const PLEAT: Col = hex(0xfff2ee);
const PLEAT_LO: Col = hex(0xe0a6bc);
const IVORY: Col = hex(0xfffaec);
const DARK: Col = hex(0x2c0a1a);
const ORANGE: Col = hex(0xff9c2e);
const ORANGE_LO: Col = hex(0xc86414);
const DOWN: Col = hex(0xfffbf0);
const HOSE: Col = hex(0xd8588c);

/// The middle of what a shot lands on.
fn struck(shot: &Shot) -> P {
    let (touch, way) = shot.at(1.0);
    let deep = if shot.on == On::Ball || shot.on == On::Dome {
        1.0
    } else {
        0.45
    };
    polar(touch, way, deep)
}

/// A point `p` of a thing turned by `a` round `o`, up being up.
fn rot(o: P, a: f64, p: P) -> P {
    (o.0 + p.0 * cos(a) - p.1 * sin(a), o.1 + p.0 * sin(a) + p.1 * cos(a))
}

/// The caterpillar's way over the page: the shot's own without its waves (a worm has no elbows), and in the end straight
/// at what it bites, whose middle is `c`, the way `way`; that last stretch begins `far` from there.
struct Creep<'a> {
    shot: &'a Shot,
    c: P,
    way: f64,
    far: f64,
}

/// How long its last, straight stretch is, how far before the shot's end its head stops, and how far that is from the
/// middle of what it bites.
const STRAIGHT: f64 = 3.4;
const STOPS: f64 = 0.7;
const REACH: f64 = 1.7;

impl Creep<'_> {
    fn of(shot: &Shot) -> Creep<'_> {
        let c = struck(shot);
        let from = calm(shot, shot.len - STRAIGHT);
        Creep {
            shot,
            c,
            way: angle(from, c),
            far: dist(from, c).max(REACH + 0.8),
        }
    }

    fn point(&self, d: f64) -> P {
        let begins = self.shot.len - STRAIGHT;
        let to_go = (self.shot.len - STOPS - d) / (STRAIGHT - STOPS);
        let straight = polar(self.c, self.way, -(REACH + (self.far - REACH) * to_go));
        along(calm(self.shot, d), straight, eio(seg(d, begins, begins + 2.0)))
    }

    /// The point `d` balls along it, and the way it runs there.
    fn at(&self, d: f64) -> (P, f64) {
        (self.point(d), angle(self.point(d - 0.4), self.point(d + 0.4)))
    }
}

/// The point `d` balls along a shot, its waves evened out: the mean of its way there, a wave back and a wave ahead.
fn calm(shot: &Shot, d: f64) -> P {
    let at = |d: f64| {
        let (p, way) = shot.at((d / shot.len).clamp(0.0, 1.0));
        if d < 0.0 { polar(p, way, d) } else { p }
    };
    let wide = 2.6_f64.min(d.max(0.0) + 0.3).min((shot.len - d).max(0.0) + 0.3);
    let mut sum = (0.0, 0.0);
    for i in -4..=4 {
        let q = at(d + wide * f64::from(i) / 4.0);
        sum = (sum.0 + q.0 / 9.0, sum.1 + q.1 / 9.0);
    }
    sum
}

/// A bellows over the page through `spine` (points and the way it runs there): a fold between each two, `w` half its
/// width at the ridges.
fn folds(t: &mut Tool, spine: &[(P, f64)], w: f64) {
    for q in spine.windows(2) {
        let ((p0, a0), (p1, a1)) = (q[0], q[1]);
        let mid = (0.5 * (p0.0 + p1.0), 0.5 * (p0.1 + p1.1));
        let a = angle(p0, p1);
        let (l0, r0) = (off(p0, a0, 0.0, -0.74 * w), off(p0, a0, 0.0, 0.74 * w));
        let (l1, r1) = (off(p1, a1, 0.0, -0.74 * w), off(p1, a1, 0.0, 0.74 * w));
        let (lm, rm) = (off(mid, a, 0.0, -w), off(mid, a, 0.0, w));
        t.slab(&[l0, lm, rm, r0], PLEAT_LO)
            .slab(&[lm, l1, r1, rm], PLEAT)
            .taper(&[lm, rm], 0.06, 0.06, PEARL)
            .flat();
    }
}

// ---- Bellows bite: a caterpillar, and what becomes of it

/// How long its body is, in balls, and how many folds it has.
const LONG: f64 = 4.3;
const FOLDS: usize = 7;

/// Its head: it looks the way `way`, its jaws are open by `open` (radians), its cheeks full by `fat`.
fn head(fx: &mut Fx, at: P3, way: f64, open: f64, fat: f64, ruff: bool) {
    if ruff {
        collar(
            fx,
            (off((at.0, at.1), way, -0.95, 0.0), at.2 - 0.12),
            (0.5, 1.22),
            14,
            0.0,
            |_| 1.0,
        );
    }
    // two jaws hinged beside each other, with a keyboard for teeth
    for side in [-1.0, 1.0] {
        let a = way + side * open;
        let hinge = off((at.0, at.1), way, -0.1, side * 0.2);
        let mut t = Tool::new(Place {
            at: up(hinge, at.2),
            x: (cos(a), sin(a)),
            y: (-side * sin(a), side * cos(a)),
        });
        for i in 0..5 {
            let x = 0.3 + 0.25 * f64::from(i);
            let long = if i == 4 { 0.16 } else { 0.27 };
            t.slab(
                &[(x, 0.1), (x + 0.2, 0.1), (x + 0.18, 0.1 - long), (x + 0.03, 0.1 - long)],
                IVORY,
            );
        }
        t.slab(
            &[
                (-0.2, 0.06),
                (1.5, 0.05),
                (1.66, 0.2),
                (1.42, 0.42),
                (0.85, 0.56 + 0.12 * fat),
                (0.1, 0.62 + 0.2 * fat),
                (-0.25, 0.5),
            ],
            PEARL,
        );
        for i in 0..4 {
            let x = 0.47 + 0.25 * f64::from(i);
            t.bar(x - 0.035, -0.02, x + 0.045, 0.16, DARK).flat();
        }
        t.taper(&[(0.2, 0.44), (0.85, 0.42), (1.3, 0.3)], 0.05, 0.03, PEARL_HI)
            .flat();
        fx.tool(t);
    }
    let mut t = Tool::new(Place {
        at: (at.0, at.1, at.2 + 0.1),
        x: (cos(way), sin(way)),
        y: (-sin(way), cos(way)),
    });
    for side in [-1.0, 1.0] {
        t.taper(
            &[(-0.45, 0.3 * side), (-0.3, 0.8 * side), (0.05, 1.12 * side)],
            0.07,
            0.05,
            DARK,
        )
        .dot((0.08, 1.15 * side), 0.15, IVORY);
    }
    t.oval((-0.45, 0.0), 0.66, 0.78 + 0.14 * fat, PEARL);
    for side in [-1.0, 1.0] {
        t.dot((-0.12, 0.38 * side), 0.3, IVORY)
            .dot((0.0, 0.34 * side), 0.15, DARK)
            .flat()
            .dot((-0.06, 0.4 * side), 0.05, WHITE)
            .flat();
    }
    fx.tool(t);
}

/// What the caterpillar turns into: two pairs of fans, open by `flap`.
fn butterfly(fx: &mut Fx, at: P3, roll: f64, flap: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let place = Place::facing(at, roll);
    for side in [-1.0, 1.0] {
        let mut t = Tool::new(place.scaled(side * lerp(0.2, 1.0, flap) * k, k));
        for (a0, a1, r, n) in [(-1.35, -0.35, 1.35, 5u32), (-0.3, 1.25, 2.05, 7)] {
            let at = |u: f64| lerp(a0, a1, u);
            let c = (0.12, 0.1);
            let mut rim = vec![c];
            rim.extend((0..=2 * n).map(|i| {
                let r = if i % 2 == 0 { r } else { 0.9 * r };
                polar(c, at(f64::from(i) / f64::from(2 * n)), r)
            }));
            t.slab(&rim, PEARL);
            for i in 0..2 * n {
                let (u0, u1) = (f64::from(i) / f64::from(2 * n), f64::from(i + 1) / f64::from(2 * n));
                let (r0, r1) = if i % 2 == 0 {
                    (0.86 * r, 0.78 * r)
                } else {
                    (0.78 * r, 0.86 * r)
                };
                let col = if i % 2 == 0 { PLEAT } else { PLEAT_LO };
                t.slab(&[c, polar(c, at(u0), r0), polar(c, at(u1), r1)], col).flat();
            }
            t.dot(polar(c, at(0.55), 0.62 * r), 0.13 * r, PEARL).flat();
        }
        fx.tool(t);
    }
    let mut t = Tool::new(Place::facing((at.0, at.1, at.2 + 0.1), roll).scaled(k, k));
    for side in [-1.0, 1.0] {
        t.taper(
            &[(0.04 * side, 0.7), (0.2 * side, 1.15), (0.48 * side, 1.4)],
            0.05 * k,
            0.035 * k,
            DARK,
        )
        .dot((0.5 * side, 1.42), 0.12 * k, IVORY);
    }
    t.oval((0.0, 0.0), 0.2, 0.72, PEARL_LO)
        .dot((0.0, 0.72), 0.28 * k, PEARL);
    for side in [-1.0, 1.0] {
        t.dot((0.11 * side, 0.78), 0.09 * k, IVORY)
            .flat()
            .dot((0.11 * side, 0.78), 0.045 * k, DARK)
            .flat();
    }
    fx.tool(t);
}

/// The ordinary attack.
fn bellows_bite(fx: &mut Fx, s: &Strike) {
    caterpillar(fx, s, false);
}

fn caterpillar(fx: &mut Fx, s: &Strike, noble: bool) {
    let Some(shot) = s.shots.first() else { return };
    let b = s.b;
    let creep = Creep::of(shot);
    let in_way = creep.way;
    let leaves = s.b - shot.gone / s.beat;
    // how far its mouth has come along the shot's way: an inchworm's pace, a stretch on every beat
    let halt = shot.len + 0.05;
    let u = s.on(leaves, 0.0);
    let inch = 0.42 * sin(TAU * b) * bump(u).min(0.4) / 0.4;
    let looks_out = 1.5 * pop(s.on(-3.9, -3.55)) - 0.35 * bump(s.on(-3.3, leaves));
    let mouth = if b < leaves {
        looks_out
    } else {
        lerp(1.5, halt, u) + inch
    };
    // it bites and shakes what it has, as a terrier does a slipper
    let holds = (0.0..1.25).contains(&b);
    let shake = if holds {
        sin(TAU * 2.0 * b) * (1.0 - 0.5 * s.on(0.6, 1.25))
    } else {
        0.0
    };
    let back = -0.9 * eio(s.on(1.25, 1.55));
    let folded = ei(s.on(1.95, 2.35));
    let long = LONG * (1.0 + 0.16 * cos(TAU * b) * f64::from(b < 0.0)) * (1.0 - 0.93 * folded);
    if b < 2.45 && looks_out > 0.02 {
        // its body: folds along the way it came, the end of it still in the shooter
        let nose = mouth + back - 0.75;
        let spine: Vec<(P, f64)> = (0..=FOLDS)
            .map(|i| nose - 0.35 - long * i as f64 / FOLDS as f64)
            .filter(|&d| d > -0.9)
            .map(|d| {
                let (p, way) = creep.at(d);
                let lag = 1.0 - (nose - d) / (LONG + 0.4);
                (off(p, way, 0.0, 0.55 * shake * lag.max(0.0)), way)
            })
            .collect();
        let burps = bump(s.on(1.5, 1.8));
        if spine.len() > 1 {
            let mut t = Tool::new(Place::page(LOW + 0.2));
            let (tail, way) = spine[spine.len() - 1];
            if tail != spine[0].0 && nose > LONG {
                for (j, r) in [(1.0, 0.3), (2.0, 0.22), (3.0, 0.15)] {
                    t.dot(polar(tail, way, -0.36 * j), r, IVORY);
                }
            }
            folds(&mut t, &spine, 0.7 + 0.12 * burps);
            fx.tool(t);
        }
        let (p, way) = creep.at(nose);
        let p = off(p, way, 0.0, 0.55 * shake);
        // its jaws shut on every eighth
        let chews = (2.0 * b).rem_euclid(1.0);
        let open = if b < leaves {
            0.12 + 0.3 * bump(s.on(-3.5, -3.2))
        } else if b < -0.35 {
            0.12 + 0.5 * bump(chews)
        } else if b < 0.0 {
            0.12 + 1.1 * eo(s.on(-0.35, -0.12))
        } else if holds {
            0.8 + 0.35 * fade(s.age, 0.05)
        } else {
            0.8 - 0.68 * s.on(1.25, 1.45) + 0.5 * burps
        };
        let fat = 0.7 * fade(chews * s.beat / 2.0, 0.15) * f64::from((leaves..-0.35).contains(&b))
            + 1.3 * bump(s.on(1.3, 1.62));
        let way = turn(way, in_way, seg(b, -0.6, 0.0)) + 0.14 * shake;
        let h = MID + 0.3;
        let squeeze = 1.0 - folded;
        if squeeze > 0.1 {
            head(fx, up(p, h), way, open, fat, noble);
        }
        if (leaves..-0.35).contains(&b) {
            // crumbs of music
            let since = chews * s.beat / 2.0;
            fx.chips(
                up(polar(p, way, 1.0), h),
                None,
                since,
                0.4,
                5,
                4.0,
                INK,
                s.seed + (2.0 * b).floor().abs() as u64,
            );
        }
        // manners
        let u = s.on(1.55, 2.3);
        if u > 0.0 && u < 1.0 {
            for i in 0..3 {
                let u = seg(u, 0.12 * f64::from(i), 0.7 + 0.12 * f64::from(i));
                let q = off(
                    p,
                    way,
                    1.3 + (0.9 + 0.7 * f64::from(i)) * eo(u),
                    0.4 * sin(4.0 * u + f64::from(i)),
                );
                fx.puff(
                    up(q, h + 0.4),
                    0.45 + 0.28 * f64::from(i),
                    PEARL_HI,
                    u,
                    s.seed + i as u64,
                );
            }
        }
    }
    if holds
        && let Some(blow) = s.blows.first()
        && !blow.popped
        && !blow.shielded
    {
        let across = in_way + PI / 2.0;
        fx.pose(
            blow.ball,
            Pose {
                off: polar((0.0, 0.0), across, 0.45 * shake),
                roll: 17.0 * shake,
                squash: -0.16 * fade(s.age, 0.3) - 0.05,
                way: across,
                ..Pose::REST
            },
        );
    }
    // the packet opens
    let opens = s.on(2.3, 2.75);
    if opens > 0.0 {
        let p = creep.point(halt - 1.65);
        let flies = eio(s.on(2.7, 4.4));
        let home = (s.me.0, s.me.1 - 2.0);
        let q = (
            lerp(p.0, home.0, ei(flies)),
            lerp(p.1, home.1, ei(flies)) - 1.6 * eo(s.on(2.6, 3.4)),
        );
        let q = (q.0 + 0.5 * sin(TAU * 0.5 * b), q.1 + 0.35 * sin(TAU * b));
        let flap = 0.5 + 0.5 * cos(TAU * 1.5 * (b - 2.75));
        let flap = if b < 2.75 { eo(opens) } else { flap };
        fx.puff(up(p, MID + 0.2), 1.3, WHITE, s.on(2.28, 2.8), s.seed + 9);
        let roll = 0.2 * sin(TAU * 0.5 * b);
        butterfly(fx, up(q, MID + 1.0 + 2.5 * flies), roll, flap, pop(opens));
    }
}

// ---- POLKA: a duck's dance

/// How the duck holds itself: `at` is its body's middle, `dir` 1 looking right, `neck` how long its concertina is and
/// `aim` the angle it holds it at (0 ahead, a quarter turn up), `wings` how far they are up, `walk` how far it has walked.
struct Duck {
    at: P,
    h: f64,
    dir: f64,
    roll: f64,
    neck: f64,
    aim: f64,
    wings: f64,
    walk: f64,
    beak: f64,
}

/// How far its feet are below its middle.
const LEGS: f64 = 1.22;

fn duck(fx: &mut Fx, d: &Duck) {
    let place = Place::facing(up(d.at, d.h), d.roll).scaled(d.dir, 1.0);
    let lift = |phase: f64| sin(PI * (d.walk + phase)).max(0.0);
    let foot = |t: &mut Tool, x: f64, phase: f64, col: Col| {
        let (rise, reach) = (0.34 * lift(phase), 0.3 * cos(PI * (d.walk + phase)));
        let f = (x + reach, -LEGS + rise);
        t.taper(&[(x, -0.5), f], 0.09, 0.08, col).slab(
            &[
                (f.0 - 0.14, f.1 + 0.08),
                (f.0 + 0.5, f.1 + 0.02),
                (f.0 + 0.56, f.1 - 0.12),
                (f.0 - 0.16, f.1 - 0.12),
            ],
            col,
        );
    };
    let wing = |t: &mut Tool, o: P, up: f64, col: Col| {
        let pts: Vec<P> = [
            (0.12, 0.12),
            (-0.35, 0.34),
            (-1.35, 0.26),
            (-1.12, 0.06),
            (-1.3, -0.08),
            (-0.98, -0.16),
            (-1.08, -0.34),
            (-0.4, -0.38),
            (0.1, -0.2),
        ]
        .into_iter()
        .map(|p| rot(o, -up, p))
        .collect();
        t.slab(&pts, col);
        t.taper(
            &[rot(o, -up, (-0.35, 0.0)), rot(o, -up, (-0.95, 0.04))],
            0.035,
            0.02,
            PLEAT_LO,
        )
        .flat();
    };
    // behind it
    let mut t = Tool::new(place);
    foot(&mut t, 0.18, 1.0, ORANGE_LO);
    if d.wings > 0.15 {
        wing(&mut t, (0.35, 0.35), 0.9 * d.wings + 0.35, PLEAT_LO);
    }
    // its body, its tail turned up
    t.slab(
        &[(-0.75, 0.45), (-1.5, 0.75), (-1.42, 0.45), (-1.62, 0.3), (-1.0, -0.2)],
        DOWN,
    )
    .oval((0.0, 0.0), 1.18, 0.8, DOWN);
    foot(&mut t, -0.1, 0.0, ORANGE);
    fx.tool(t);
    // its neck: a concertina
    let base = (0.72, 0.36);
    let n = 6;
    let mut t = Tool::new(Place {
        at: (place.at.0, place.at.1, place.at.2 + 0.05),
        ..place
    });
    let at = |u: f64| polar(base, d.aim, d.neck * u);
    let side = |u: f64, w: f64| {
        let p = at(u);
        (rot(p, d.aim, (0.0, w)), rot(p, d.aim, (0.0, -w)))
    };
    for i in 0..n {
        let (u0, u1) = (f64::from(i) / f64::from(n), f64::from(i + 1) / f64::from(n));
        let ((a0, a1), (m0, m1), (b0, b1)) = (side(u0, 0.27), side(0.5 * (u0 + u1), 0.44), side(u1, 0.27));
        t.slab(&[a0, m0, m1, a1], PLEAT_LO)
            .slab(&[m0, b0, b1, m1], PLEAT)
            .taper(&[m0, m1], 0.045, 0.045, PEARL)
            .flat();
    }
    let o = at(1.0);
    // its head looks ahead, whatever its neck does, but goes along with it
    let look = 0.35 * (d.aim - 1.2).clamp(-1.4, 0.6);
    let p = |x: f64, y: f64| rot(o, look, (x, y));
    let gape = 0.16 + 0.3 * d.beak;
    t.taper(
        &[p(0.25, 0.0), p(0.62, -0.05 - 0.2 * gape), p(0.86, -0.08 - 0.5 * gape)],
        0.13,
        0.08,
        ORANGE_LO,
    )
    .taper(
        &[p(0.2, 0.08), p(0.6, 0.1 + 0.1 * gape), p(0.95, 0.06 + 0.3 * gape)],
        0.19,
        0.1,
        ORANGE,
    )
    .oval(o, 0.5, 0.48, DOWN);
    for x in [-0.12, 0.04] {
        t.taper(&[p(x, 0.42), p(x - 0.12, 0.66)], 0.06, 0.02, DOWN);
    }
    t.dot(p(0.16, 0.16), 0.13, IVORY)
        .flat()
        .dot(p(0.2, 0.16), 0.085, DARK)
        .flat()
        .dot(p(0.18, 0.2), 0.03, WHITE)
        .flat();
    fx.tool(t);
    // the wing on this side
    let mut t = Tool::new(Place {
        at: (place.at.0, place.at.1, place.at.2 + 0.1),
        ..place
    });
    wing(&mut t, (0.3, 0.2), d.wings, DOWN);
    fx.tool(t);
}

/// The way the duck comes: from before the shooter to where it can reach the enemy.
fn duck_walk(s: &Strike) -> (P, P, P) {
    let c = s.shots.first().map_or(s.to, struck);
    let dir = s.dir();
    let from = (s.me.0 + 0.4 * dir, s.me.1 - 0.5);
    (from, (c.0 - 4.1 * dir, c.1 - 0.1), c)
}

/// How far it walks in a step.
const STEP: f64 = 0.95;

/// LV2.
fn polka(fx: &mut Fx, s: &Strike) {
    let b = s.b;
    let dir = s.dir();
    let (from, stand, c) = duck_walk(s);
    if b < -3.9 {
        return;
    }
    // where it is
    let came = eio(s.on(-3.4, -0.55));
    let near = eio(s.on(0.42, 0.72));
    let turned = eio(s.on(1.4, 1.58));
    let bumps = ei(s.on(1.84, 2.0)) - eio(s.on(2.12, 2.4));
    let leaves = ei(s.on(3.35, 4.5));
    let mut x = lerp(from.0, stand.0, came);
    x = lerp(x, c.0 - 2.5 * dir, near);
    x += dir * (0.12 * turned + 0.72 * bumps - 0.5 * eio(s.on(2.2, 2.5)) - 9.0 * leaves);
    let mut y = lerp(from.1, stand.1, came) - 0.9 * bump(s.on(0.42, 0.72)) - 0.5 * bump(s.on(1.4, 1.58));
    // its waddle
    let gone = came * dist(from, stand) + 9.0 * leaves;
    let walk = gone / STEP;
    let on_foot = f64::from((-3.4..-0.55).contains(&b) || b > 3.35);
    let mut roll = 0.17 * sin(PI * walk) * on_foot;
    y -= 0.16 * sin(PI * walk).abs() * on_foot;
    // it comes out from behind the shooter
    let k = pop(s.on(-3.9, -3.6));
    y -= 1.2 * k;
    y += 1.2 * eio(s.on(-3.4, -2.9));
    // it pecks, twice
    let draw_back = eio(s.on(-0.5, -0.16));
    let peck = |t: f64| ei(seg(b, t - 0.13, t)) - eo(seg(b, t + 0.05, t + 0.2));
    let pecks = peck(0.0) + 0.85 * peck(0.33);
    let far = dist((x + 0.72 * dir, y - 0.36), (c.0 - 1.0 * dir, c.1 - 0.2)) - 0.95;
    let mut neck = lerp(0.85, 0.45, draw_back * (1.0 - s.on(0.4, 0.6)));
    let mut aim = lerp(1.3, 1.95, draw_back * (1.0 - s.on(0.4, 0.6)));
    neck = lerp(neck, far.max(0.6), pecks.clamp(0.0, 1.0));
    aim = lerp(aim, -0.02, pecks.clamp(0.0, 1.0));
    // it flaps
    let up_beat = eo(s.on(0.62, 0.84)) - ei(s.on(0.86, 1.0)) + bump(s.on(1.04, 1.24)) * 0.7;
    let wings = 1.75 * up_beat - 0.55 * fade(s.since(1.0), 0.1);
    y -= 0.35 * bump(s.on(0.7, 1.0));
    neck += 0.35 * up_beat;
    // it shakes its tail, and bumps
    let wag = bump(s.on(1.55, 1.85)) * sin(TAU * 5.0 * b);
    roll += 0.3 * wag * dir + 0.2 * bumps * dir;
    // it bows, and quacks
    let bow = eio(s.on(2.6, 2.85)) - eio(s.on(3.05, 3.3));
    aim = lerp(aim, -0.55, bow);
    neck = lerp(neck, 0.95, bow);
    let quack = bump(s.on(2.42, 2.58)) + bump(s.on(3.2, 3.36)) + bump(s.on(-3.65, -3.45)) + 0.6 * pecks;
    // looking the way it goes; it turns round like a card
    let face = dir * (1.0 - 2.0 * turned);
    let face = if face.abs() < 0.12 { 0.12 * dir } else { face };
    duck(
        fx,
        &Duck {
            at: (x, y),
            h: MID + 0.25,
            dir: face,
            roll: roll * face.signum() * dir,
            neck,
            aim,
            wings,
            walk: if on_foot > 0.0 {
                walk
            } else {
                0.25 + (bumps + 4.0 * wag).abs() * 0.3
            },
            beak: quack,
        },
    );
    // the wind of its wings
    let blows = s.on(0.95, 1.5);
    if blows > 0.0 && blows < 1.0 {
        for i in 0..4u64 {
            let q = (x + 0.6 * dir + 2.6 * dir * eo(blows), y - 0.6 + 0.6 * i as f64);
            fx.scraps(up(q, MID + 0.8), s.since(1.0).max(0.0), 0.7, 3, 3.0, DOWN, s.seed + i);
        }
    }
    // what it does to the enemy
    let Some(first) = s.blows.first() else { return };
    // (whoever else a shot strays to gets a peck too)
    for q in s.blows.iter().filter(|q| q.landed()) {
        fx.star(up(q.rim, LOW), 1.35, PEARL_HI, q.now, s.seed + q.i as u64);
    }
    let gone = s.blows.iter().any(|q| q.popped && b >= 0.5 * q.slot as f64);
    if gone || b < 0.0 || s.blows.iter().any(|q| q.shielded) {
        return;
    }
    let (t0, t1, t2) = (s.since(0.0), s.since(1.0), s.since(2.0));
    let shoved = if b >= 2.0 {
        1.9 * eo(s.on(2.0, 2.4)) * (1.0 - eio(s.on(2.7, 3.4)))
    } else {
        0.0
    };
    fx.pose(
        first.ball,
        Pose {
            off: (
                dir * (0.22 * fade(t0, 0.16) + 0.16 * fade(s.since(0.33), 0.14) + shoved),
                0.32 * fade(t1, 0.18) - 0.5 * bump(s.on(2.0, 2.4)),
            ),
            squash: -0.2 * fade(t0, 0.14) - 0.34 * fade(t1, 0.18) - 0.3 * fade(t2, 0.14),
            way: if (1.0..1.6).contains(&b) { PI / 2.0 } else { 0.0 },
            roll: dir * (-14.0 * ring(t0, 3.0, 0.3) + 110.0 * shoved),
            ..Pose::REST
        },
    );
}

/// What it leaves: the prints of its feet.
fn footprints(fx: &mut Fx, s: &Strike) {
    let (from, stand, _) = duck_walk(s);
    let l = dist(from, stand);
    let way = angle(from, stand);
    let came = eio(s.on(-3.4, -0.55)) * l;
    let n = (l / STEP) as u32;
    for i in 1..n {
        let d = STEP * f64::from(i);
        let u = seg(came, d, d + 0.6);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let p = off((from.0, from.1 + LEGS), way, d, 0.3 * side);
        if u <= 0.0 || !fx.seen(p, 1.0) {
            continue;
        }
        let a = way + 0.25 * side;
        let toe = |lean: f64, r: f64| polar(p, a + lean, r);
        let web = [
            p,
            toe(-0.62, 0.62),
            toe(-0.3, 0.46),
            toe(0.0, 0.7),
            toe(0.3, 0.46),
            toe(0.62, 0.62),
        ];
        let mut pen = fx.stain();
        pen.poly(&web, hex(0xd87a28), 0.62 * u)
            .disc(p, 0.13, hex(0xd87a28), 0.62 * u);
    }
}

// ---- SQUEEZEBOX: a ruff

/// A pleated collar round `at` from `r.0` to `r.1`, `n` pleats, turned by `turned`; `long` says how far its pleats reach
/// at an angle over the page, as a share.
fn collar(fx: &mut Fx, at: (P, f64), r: (f64, f64), n: u32, turned: f64, long: impl Fn(f64) -> f64) {
    let ((c, h), (r0, r1)) = (at, r);
    let mut t = Tool::new(Place::page(h));
    let edge = |i: u32| {
        let a = turned + f64::from(i) * TAU / f64::from(2 * n);
        let r = (r1 * long(a)).max(r0 + 0.05);
        (a, if i.is_multiple_of(2) { r } else { r - 0.12 * (r1 - r0) })
    };
    let rim: Vec<P> = (0..2 * n).map(|i| polar(c, edge(i).0, edge(i).1 + 0.07)).collect();
    t.slab(&rim, PEARL);
    for i in 0..2 * n {
        let ((a0, q0), (a1, q1)) = (edge(i), edge(i + 1));
        let col = if i % 2 == 0 { PLEAT } else { PLEAT_LO };
        t.slab(
            &[polar(c, a0, r0), polar(c, a0, q0), polar(c, a1, q1), polar(c, a1, r0)],
            col,
        )
        .flat();
    }
    fx.tool(t);
}

/// How wide the ruff is, breathing in time.
fn ruff_wide(beats: f64) -> f64 {
    2.36 + 0.15 * cos(TAU * beats / 2.0)
}

/// The ruff itself. It lies on the page and the ball's mat lies on it, so that one can go on reading off its edge how
/// much the ball has left: `wide` across at most, turned by `turned`; `long` is how much of that it is at an angle.
fn ruff(fx: &mut Fx, c: P, wide: f64, turned: f64, long: impl Fn(f64) -> f64) {
    const N: u32 = 48;
    let edge = |i: u32| {
        let a = turned + f64::from(i) * TAU / f64::from(N);
        (a, wide * long(a) * if i.is_multiple_of(2) { 1.0 } else { 0.94 })
    };
    let rim: Vec<P> = (0..N).map(|i| polar(c, edge(i).0, edge(i).1 + 0.09)).collect();
    let mut pen = fx.paper();
    pen.poly(&rim, PEARL, 1.0);
    for i in 0..N {
        let ((a0, r0), (a1, r1)) = (edge(i), edge(i + 1));
        let col = if i.is_multiple_of(2) { PLEAT } else { PLEAT_LO };
        pen.poly(&[c, polar(c, a0, r0), polar(c, a1, r1)], col, 1.0);
    }
}

/// LV3: the ruffs, and a noble caterpillar.
fn squeezebox(fx: &mut Fx, s: &Strike) {
    for g in s.given.iter().filter(|g| g.what == Wear::Shield && g.age < 0.0) {
        // a strip of bellows runs once round the ball, and is let out
        let u = eio(s.on(-3.7, -2.6));
        let wide = lerp(1.9, ruff_wide(s.b), pop(s.on(-2.6, -2.2)));
        if u > 0.0 && fx.seen(g.at, 3.0) {
            let start = -PI / 2.0;
            let open = |a: f64| {
                let round = (a - start).rem_euclid(TAU) / TAU;
                if round <= u + 1e-9 { 1.0 } else { 0.0 }
            };
            ruff(fx, g.at, wide, 0.0, open);
            if u < 1.0 {
                let mut t = Tool::new(Place::page(LOW));
                t.dot(polar(g.at, start + u * TAU, 1.7), 0.24, IVORY);
                fx.tool(t);
            }
        }
    }
    caterpillar(fx, s, true);
}

/// What a ball with a dome wears: the ruff; and what whoever hits it gets.
fn ruffed(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Shield {
        return;
    }
    let beats = w.t / w.beat;
    let Some(e) = w.ended else {
        ruff(fx, w.at, ruff_wide(w.b), 0.0, |_| 1.0);
        let shine = 0.5 + 0.5 * cos(TAU * beats / 2.0);
        fx.ring3(up(w.at, MID + 0.2), 1.1, 0.05, PEARL_HI, 0.35 + 0.3 * shine);
        return;
    };
    let into = w.blow.unwrap_or(0.0) + PI;
    // the pleats on the side that was hit are pressed flat, hold for a moment, and shoot out again
    let pressed = eo(seg(e, 0.0, 0.03)) - eo(seg(e, 0.12, 0.17));
    let shot = eo(seg(e, 0.12, 0.2)) - eio(seg(e, 0.3, 0.5));
    let gone = ei(seg(e, 0.5, 1.05));
    let near = |a: f64| cos(a - into).max(0.0);
    if gone < 1.0 {
        let long = |a: f64| 1.0 - 0.4 * pressed * near(a) + 0.7 * shot * near(a) * near(a);
        ruff(fx, w.at, 2.4 * (1.0 - gone), 1.4 * gone, long);
    }
    let u = seg(e, 0.12, 0.6);
    if u > 0.0 && u < 1.0 {
        let mouth = polar(w.at, into, 2.5);
        fx.blast(up(mouth, MID + 0.4), into, 5.0, 0.55, WHITE, u, 9);
        for i in 0..5u64 {
            let a = into + 0.38 * rnd2(w.seed, i);
            let q = off(
                polar(mouth, a, (2.0 + 4.5 * rnd(w.seed, 9 + i)) * eo(u)),
                a,
                0.0,
                0.5 * sin(6.0 * u + i as f64),
            );
            let size = 0.75 * (1.0 - ei(u));
            if size > 0.1 {
                fx.note(up(q, MID + 1.4), size, PEARL, 0.4 * rnd2(w.seed, 20 + i));
            }
        }
    }
}

// ---- FULL BELLOWS: an air pump

/// The beats the pump is squeezed on, and how fat its air makes an enemy.
const STROKES: [f64; 3] = [-2.7, -1.85, -1.0];
const FAT: [f64; 3] = [0.18, 0.22, 0.28];
/// How long a balloon flies about, in beats.
const FLIES: f64 = 1.55;

/// The accordion lying on its side, pulled out by `open`, at the angle `ang`.
fn accordion(fx: &mut Fx, at: P3, ang: f64, open: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let place = Place::along(at, ang).scaled(k, k);
    let l = lerp(0.35, 1.45, open);
    let mut t = Tool::new(place);
    let n = 7;
    for i in 0..n {
        let x = |u: f64| lerp(-l, l, (f64::from(i) + u) / f64::from(n));
        t.slab(
            &[(x(0.0), -0.92), (x(0.5), -1.12), (x(0.5), 1.12), (x(0.0), 0.92)],
            PLEAT_LO,
        )
        .slab(
            &[(x(0.5), -1.12), (x(1.0), -0.92), (x(1.0), 0.92), (x(0.5), 1.12)],
            PLEAT,
        )
        .taper(&[(x(0.5), -1.1), (x(0.5), 1.1)], 0.05 * k, 0.05 * k, PEARL)
        .flat();
    }
    // the keys on one side, the buttons on the other
    t.slab(&[(-l - 0.95, -1.05), (-l, -1.2), (-l, 1.2), (-l - 0.95, 1.05)], PEARL)
        .bar(-l - 1.32, -1.1, -l - 0.72, 1.1, IVORY);
    for i in 0..7 {
        let y = -0.94 + 0.31 * f64::from(i);
        t.bar(-l - 1.32, y + 0.13, -l - 0.72, y + 0.17, PLEAT_LO).flat();
        if i % 4 != 2 {
            t.bar(-l - 1.05, y + 0.06, -l - 0.72, y + 0.24, DARK).flat();
        }
    }
    t.slab(&[(l, -1.2), (l + 0.9, -1.02), (l + 0.9, 1.02), (l, 1.2)], PEARL);
    for i in 0..10 {
        let (x, y) = (l + 0.3 + 0.34 * f64::from(i % 2), -0.76 + 0.38 * f64::from(i / 2));
        t.dot((x, y), 0.1 * k, IVORY).flat();
    }
    fx.tool(t);
}

/// Where the pump stands, and where its hoses leave it.
fn pump(s: &Strike) -> (P, P) {
    let side = if s.me.1 > 0.6 * s.page.1 { -1.0 } else { 1.0 };
    let at = (s.me.0 + 0.1 * s.dir(), s.me.1 + 2.5 * side);
    (at, (at.0 + 1.6 * s.dir(), at.1))
}

/// The way the balloon `j` takes that was at home at `c`: `u` from 0 to 1.
fn whizz(s: &Strike, j: usize, c: P, u: f64) -> P {
    let spin = if (j + s.seed as usize).is_multiple_of(2) {
        1.0
    } else {
        -1.0
    };
    let a = TAU * (rnd(s.seed, 40 + j as u64) + 1.7 * u * spin);
    let r = 3.0 * bump(u) + 0.5 * bump(u) * sin(TAU * 4.0 * u);
    // (up the page there is more of it to be seen)
    (c.0 + 1.1 * r * cos(a), c.1 + 0.85 * r * sin(a) - 0.8 * bump(u))
}

/// The blows of its balloons: the first one on each enemy. The others are none of theirs: a note that joins a chord, what a
/// popped one left over, what a dome throws back.
fn balloons(s: &Strike) -> Vec<&Blow> {
    (s.blows.iter())
        .filter(|q| q.ball != s.who && s.blows.iter().position(|o| o.ball == q.ball) == Some(q.i))
        .collect()
}

/// LOW.
fn full_bellows(fx: &mut Fx, s: &Strike) {
    let b = s.b;
    let (at, joint) = pump(s);
    // the pump: pulled out slowly, squeezed on the beat
    let mut open = eio(s.on(-3.7, -2.95));
    for (i, &t) in STROKES.iter().enumerate() {
        let next = STROKES.get(i + 1).copied().unwrap_or(9.0);
        if b >= t - 0.12 {
            open = 1.0 - ei(seg(b, t - 0.12, t + 0.08))
                + if next < 9.0 {
                    eio(seg(b, t + 0.2, next - 0.15))
                } else {
                    0.0
                };
        }
    }
    let k = pop(s.on(-3.95, -3.6)) * (1.0 - ei(s.on(2.6, 3.0)));
    let way = if s.side == 0 { 0.0 } else { PI };
    // the hoses, each with the air going through it like a mouse through a snake; each has a tap of its own, in the
    // order of where they go, so that they fan out
    let mine = balloons(s);
    let slopes: Vec<f64> = mine.iter().map(|q| (q.at.1 - at.1) / dist(q.at, at).max(1.0)).collect();
    for (j, blow) in mine.iter().enumerate() {
        let rank = slopes
            .iter()
            .enumerate()
            .filter(|&(i, &q)| (q, i) < (slopes[j], j))
            .count() as f64;
        let rank = rank - 0.5 * (slopes.len() as f64 - 1.0);
        let joint = (joint.0, joint.1 + 0.62 * rank);
        let start = 0.5 * blow.slot as f64;
        let came = eio(s.on(-3.5 + 0.08 * j as f64, -2.85 + 0.08 * j as f64));
        let back = eio(s.on(start + 0.02, start + 0.75));
        if came <= 0.0 || back >= 1.0 {
            continue;
        }
        let a = angle(blow.at, joint);
        let fat = swollen(s);
        let rim = polar(blow.at, a, 1.0 * fat);
        let mid = (0.5 * (joint.0 + rim.0), 0.5 * (joint.1 + rim.1));
        let bow = s.dir() * (0.45 + 0.9 * rank);
        let line = smooth(
            &[
                joint,
                off(mid, a, 1.6, bow),
                off(mid, a, -1.6, -bow),
                polar(rim, a, 0.7),
                rim,
            ],
            8,
        );
        let last = came * (1.0 - back);
        let n = line.len() - 1;
        let whips = 0.7 * bump(back.min(1.0));
        let pts: Vec<(P, f64)> = (0..=36)
            .map(|i| {
                let u = last * f64::from(i) / 36.0;
                let x = u * n as f64;
                let i0 = (x as usize).min(n - 1);
                let (p, q) = (line[i0], line[i0 + 1]);
                let v = x - i0 as f64;
                let p = (lerp(p.0, q.0, v), lerp(p.1, q.1, v));
                let p = off(p, a, 0.0, whips * sin(9.0 * u + 14.0 * s.age) * u);
                let mut w = 0.15;
                for &t in &STROKES {
                    let m = seg(b, t, t + 0.6);
                    if m > 0.0 && m < 1.0 {
                        let far = (u - m) * dist(joint, rim) / 0.42;
                        w += 0.24 / (1.0 + far * far * far * far);
                    }
                }
                (p, w)
            })
            .collect();
        let end = pts[pts.len() - 1].0;
        let toward = angle(pts[pts.len() - 3].0, end);
        fx.pipe(LOW + 0.3, &pts, HOSE, 0.5);
        // its brass nozzle
        let mut t = Tool::new(Place::along(up(end, LOW + 0.4), toward));
        t.bar(-0.45, -0.24, 0.05, 0.24, hex(0xe8b850))
            .metal()
            .bar(-0.05, -0.15, 0.3, 0.15, hex(0xc89030))
            .metal();
        fx.tool(t);
    }
    accordion(fx, up(at, MID + 0.2), way, open, k);
    for &t in &STROKES {
        let u = s.on(t, t + 0.4);
        if u > 0.0 && u < 1.0 {
            fx.puff(up((at.0 - 2.0 * s.dir(), at.1 - 0.9), MID + 0.6), 0.6, WHITE, u, s.seed);
        }
    }
    // the enemies
    for (j, blow) in mine.iter().enumerate() {
        let start = 0.5 * blow.slot as f64;
        if blow.shielded || blow.popped && b >= start {
            continue;
        }
        let fat = swollen(s);
        let u = s.on(start, start + FLIES);
        let shiver = 0.5 * (fat - 1.0) * sin(70.0 * s.t);
        let pose = if u <= 0.0 {
            Pose {
                size: fat * (1.0 + 0.02 * shiver),
                off: (0.04 * shiver, 0.0),
                roll: 6.0 * shiver,
                ..Pose::REST
            }
        } else if u < 1.0 {
            let p = whizz(s, j, blow.at, u);
            let q = whizz(s, j, blow.at, (u + 0.02).min(1.0));
            let way = angle(p, q);
            // the air that drives it: straight out behind, and in puffs along where it has been
            let tail = polar(p, way, -0.9 * lerp(fat, 0.8, u));
            fx.streaks(up(tail, MID + 0.8), way, 2.2 * (1.0 - u) + 0.6, 0.55, WHITE, 0.9);
            for i in 1..6 {
                let v = u - 0.035 * f64::from(i);
                if v > 0.0 {
                    let q = whizz(s, j, blow.at, v);
                    fx.puff(
                        up(q, MID + 0.3),
                        0.42 + 0.09 * f64::from(i),
                        WHITE,
                        0.14 * f64::from(i),
                        s.seed + i as u64,
                    );
                }
            }
            Pose {
                off: (p.0 - blow.at.0, p.1 - blow.at.1),
                size: lerp(fat, 0.78, eo(u)) * (1.0 + 0.05 * sin(60.0 * s.t)),
                lift: 1.6 * bump(u),
                squash: 0.16 * bump(u),
                way,
                roll: 720.0 * u * if j % 2 == 0 { 1.0 } else { -1.0 },
                ..Pose::REST
            }
        } else {
            // flop
            let since = s.since(start + FLIES);
            Pose {
                size: lerp(0.78, 1.0, pop(seg(since, 0.18, 0.42))),
                squash: -0.34 * fade(since, 0.18),
                way: PI / 2.0,
                roll: 9.0 * ring(since, 2.6, 0.3),
                ..Pose::REST
            }
        };
        fx.pose(blow.ball, pose);
    }
}

/// How fat the enemies are: a push more with every stroke.
fn swollen(s: &Strike) -> f64 {
    1.0 + STROKES
        .iter()
        .zip(FAT)
        .map(|(&t, f)| f * pop(s.on(t + 0.5, t + 0.72)))
        .sum::<f64>()
}

/// What it leaves: the ways the balloons took, in dots, as one draws a fly's.
fn loops(fx: &mut Fx, s: &Strike) {
    for (j, blow) in balloons(s).into_iter().enumerate() {
        if blow.popped || blow.shielded || !fx.seen(blow.at, 5.0) {
            continue;
        }
        let start = 0.5 * blow.slot as f64;
        let u = s.on(start, start + FLIES);
        let mut pen = fx.stain();
        for i in 2..46 {
            let v = f64::from(i) / 47.0;
            if v < u {
                pen.disc(whizz(s, j, blow.at, v), 0.075, PEARL_LO, 0.5);
            }
        }
    }
}
