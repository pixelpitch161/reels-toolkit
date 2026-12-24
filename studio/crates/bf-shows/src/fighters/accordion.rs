//! ACCORDION's show ([`Show`]): its four attacks as Bar Fight's page draws them. All it has is a bellows: here it is a
//! worm's body, a coil that walks, what one is squeezed in, a ruff, and what one blows balloons up with.
//!
//! - Ordinary, Bellows bite (wave, dig): a caterpillar that is a bellows inches over the page, eats its way through the
//!   music and bites the enemy. The first time it shakes it, burps, folds itself up and flies home as a butterfly; the second
//!   time it swallows it whole: a lump goes down through the bellows, fold after fold, and out at the other end, plop, and
//!   the enemy walks home round it; the third time one tastes bad: it goes green, spits one out and wipes its tongue on the
//!   page.
//! - LV2, POLKA (3 shots): the toy that walks down stairs. End over end the coil comes over the page, puts its first ring
//!   round the enemy, pours the rest over after it, wants to walk on, cannot with the enemy in it, and flies back in a
//!   tangle; the accordion pulls at the one end, and the enemy comes out of it like a top.
//! - LV3, SQUEEZEBOX (shield): each of its balls puts on a white ruff, which breathes; whoever hits it gets its air in his
//!   face. And the enemy stands in a big open accordion, is squeezed, and comes out one: it hops home as a concertina,
//!   folded flat at every landing, holds its breath, and is round again.
//! - LOW, FULL BELLOWS (every ball): an air pump: a hose to every enemy, three strokes, and they are as fat as balloons;
//!   then the hoses pop off and each flies about like a balloon that was let go.
//!
//! From Boxing: the bellows that bite. New: the rest.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2,
    seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wear, Worn, hex, mix,
    up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(bellows_bite).hit(BITE),
    lv2: Act::new(polka).marks(dents).hit(BITE),
    lv3: Act::new(squeezebox).marks(set_down).hit(SQUEEZE),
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

/// Pressed from both sides, not driven one way.
const SQUEEZE: Hit = Hit {
    dust: 0.6,
    jolt: 0.2,
    ..BITE
};

const PEARL: Col = hex(0xe83c78);
const PEARL_LO: Col = hex(0x8c1444);
const PEARL_HI: Col = hex(0xffc0d4);
const PLEAT: Col = hex(0xfff2ee);
const PLEAT_LO: Col = hex(0xe0a6bc);
const IVORY: Col = hex(0xfffaec);
const DARK: Col = hex(0x2c0a1a);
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
    stretched(t, spine, |_| w);
}

/// The same, each fold `wide` in its own way (by its number from the head).
fn stretched(t: &mut Tool, spine: &[(P, f64)], wide: impl Fn(usize) -> f64) {
    for (i, q) in spine.windows(2).enumerate() {
        let w = wide(i);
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
/// How big its head is drawn: its jaws go round a whole ball.
const HEAD: f64 = 1.3;

/// Its head: it looks the way `way`, its jaws are open by `open` (radians), its cheeks full by `fat`, and it is as green as
/// `sick` says.
fn head(fx: &mut Fx, at: P3, way: f64, open: f64, fat: f64, sick: f64) {
    let skin = mix(PEARL, hex(0x86c06a), sick);
    // two jaws hinged beside each other, with a keyboard for teeth
    for side in [-1.0, 1.0] {
        let a = way + side * open;
        let hinge = off((at.0, at.1), way, -0.1 * HEAD, side * 0.2 * HEAD);
        let place = Place {
            at: up(hinge, at.2),
            x: (cos(a), sin(a)),
            y: (-side * sin(a), side * cos(a)),
        };
        let mut t = Tool::new(place.scaled(HEAD, HEAD));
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
            skin,
        );
        for i in 0..4 {
            let x = 0.47 + 0.25 * f64::from(i);
            t.bar(x - 0.035, -0.02, x + 0.045, 0.16, DARK).flat();
        }
        t.taper(&[(0.2, 0.44), (0.85, 0.42), (1.3, 0.3)], 0.05, 0.03, PEARL_HI)
            .flat();
        fx.tool(t);
    }
    let place = Place {
        at: (at.0, at.1, at.2 + 0.1),
        x: (cos(way), sin(way)),
        y: (-sin(way), cos(way)),
    };
    let mut t = Tool::new(place.scaled(HEAD, HEAD));
    for side in [-1.0, 1.0] {
        t.taper(
            &[(-0.45, 0.3 * side), (-0.3, 0.8 * side), (0.05, 1.12 * side)],
            0.07,
            0.05,
            DARK,
        )
        .dot((0.08, 1.15 * side), 0.15, IVORY);
    }
    t.oval((-0.45, 0.0), 0.66, 0.78 + 0.14 * fat, skin);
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
    t.oval((0.0, 0.0), 0.2, 0.72, PEARL_LO);
    t.dot((0.0, 0.72), 0.28 * k, PEARL);
    for side in [-1.0, 1.0] {
        t.dot((0.11 * side, 0.78), 0.09 * k, IVORY)
            .flat()
            .dot((0.11 * side, 0.78), 0.045 * k, DARK)
            .flat();
    }
    fx.tool(t);
}

/// How the caterpillar holds itself on its way: its nose is `nose` along it, its body `long`, thrown about by `shake`, its
/// jaws `open`, its cheeks and its belly so `fat`, its head turned by `turn`, and `sick` how green it is. What it has
/// swallowed whole is a `lump` in it, so far behind its nose, and shows through in its own colour.
struct Grub {
    nose: f64,
    long: f64,
    shake: f64,
    open: f64,
    fat: P,
    way: f64,
    sick: f64,
    lump: Option<(f64, Col)>,
}

impl Grub {
    /// Draws it, and says where its head is.
    fn draw(&self, fx: &mut Fx, creep: &Creep) -> P {
        let spine: Vec<(P, f64)> = (0..=FOLDS)
            .map(|i| self.nose - 0.35 - self.long * i as f64 / FOLDS as f64)
            .filter(|&d| d > -0.9)
            .map(|d| {
                let (p, way) = creep.at(d);
                let lag = 1.0 - (self.nose - d) / (LONG + 0.4);
                (off(p, way, 0.0, 0.55 * self.shake * lag.max(0.0)), way)
            })
            .collect();
        let green = hex(0x86c06a);
        if spine.len() > 1 {
            let mut t = Tool::new(Place::page(LOW + 0.2));
            let (tail, way) = spine[spine.len() - 1];
            if tail != spine[0].0 && self.nose > LONG {
                for (j, r) in [(1.0, 0.3), (2.0, 0.22), (3.0, 0.15)] {
                    t.dot(polar(tail, way, -0.36 * j), r, IVORY);
                }
            }
            let slim = 0.85 + self.fat.1;
            if let Some((far, glass)) = self.lump {
                // the folds go wide over it, and it is seen between them
                let each = self.long / FOLDS as f64;
                let near = |i: usize| 1.0 - seg((0.35 + (i as f64 + 0.5) * each - far).abs(), 0.0, 1.35);
                stretched(&mut t, &spine, |i| slim + 0.55 * eio(near(i)));
                let (c, way) = creep.at(self.nose - far);
                // a skin drawn tight over it, its colour through that, and the pleats round it
                t.dot(c, 1.42, PLEAT);
                t.dot(c, 1.12, mix(glass, PLEAT, 0.12));
                for x in [-0.7_f64, -0.24, 0.24, 0.7] {
                    let w = 1.36 * (1.0 - 0.42 * x * x);
                    let round = |v: f64| off(c, way, x * 1.12 - 0.3 * (1.0 - v * v), w * v);
                    let pleat: Vec<P> = (-4..=4).map(|i| round(f64::from(i) / 4.0)).collect();
                    t.taper(&pleat, 0.055, 0.055, PEARL).flat();
                }
                t.oval(off(c, -PI / 2.0 - 0.6, 0.62, 0.0), 0.24, 0.17, WHITE).flat();
            } else {
                folds(&mut t, &spine, slim);
            }
            t.tint(green, 0.4 * self.sick);
            fx.tool(t);
        }
        let p = off(creep.at(self.nose).0, creep.at(self.nose).1, 0.0, 0.55 * self.shake);
        if self.long > 0.1 * LONG {
            head(fx, up(p, MID + 0.3), self.way, self.open, self.fat.0, 0.9 * self.sick);
        }
        p
    }
}

/// The ordinary attack: it comes, it bites; and then, the first time, it is well and turns into a butterfly, the second time
/// it swallows one whole, and the third time one tastes bad.
fn bellows_bite(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let b = s.b;
    let creep = Creep::of(shot);
    let leaves = s.b - shot.gone / s.beat;
    // how far its mouth has come along the shot's way: an inchworm's pace, a stretch on every beat
    let halt = shot.len + 0.05;
    if b < 0.0 {
        let u = s.on(leaves, 0.0);
        let inch = 0.42 * sin(TAU * b) * bump(u).min(0.4) / 0.4;
        let looks_out = 1.5 * pop(s.on(-3.9, -3.55)) - 0.35 * bump(s.on(-3.3, leaves));
        if looks_out <= 0.02 {
            return;
        }
        let mouth = if b < leaves {
            looks_out
        } else {
            lerp(1.5, halt, u) + inch
        };
        // its jaws shut on every eighth
        let chews = (2.0 * b).rem_euclid(1.0);
        let open = if b < leaves {
            0.12 + 0.3 * bump(s.on(-3.5, -3.2))
        } else if b < -0.35 {
            0.12 + 0.5 * bump(chews)
        } else {
            0.12 + 1.1 * eo(s.on(-0.35, -0.12))
        };
        let nose = mouth - 0.75;
        let eats = (leaves..-0.35).contains(&b);
        let way = turn(creep.at(nose).1, creep.way, seg(b, -0.6, 0.0));
        let p = Grub {
            nose,
            long: LONG * (1.0 + 0.16 * cos(TAU * b)),
            shake: 0.0,
            open,
            fat: (0.7 * fade(chews * s.beat / 2.0, 0.15) * f64::from(eats), 0.0),
            way,
            sick: 0.0,
            lump: None,
        }
        .draw(fx, &creep);
        if eats {
            // crumbs of music
            fx.chips(
                up(polar(p, way, 1.0), MID + 0.3),
                None,
                chews * s.beat / 2.0,
                0.4,
                5,
                4.0,
                INK,
                s.seed + (2.0 * b).floor().abs() as u64,
            );
        }
        return;
    }
    match s.nth % 3 {
        0 => well(fx, s, &creep, halt - 0.75),
        1 => swallows(fx, s, &creep, halt - 0.75),
        _ => tastes_bad(fx, s, &creep, halt - 0.75),
    }
}

/// The ball in its jaws, if it is still there and no dome round it.
fn held(s: &Strike) -> Option<usize> {
    s.blows.first().filter(|q| !q.popped && !q.shielded).map(|q| q.ball)
}

/// A burp from the mouth at `p`, blown the way `way`: `u` how far through it, `k` how big it is.
fn burp(fx: &mut Fx, p: P, way: f64, u: f64, k: f64, seed: u64) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    for i in 0..3 {
        let one = f64::from(i);
        let u = seg(u, 0.12 * one, 0.7 + 0.12 * one);
        let q = off(p, way, 1.3 + (0.9 + 0.7 * one) * k * eo(u), 0.4 * sin(4.0 * u + one));
        fx.puff(up(q, MID + 0.7), k * (0.45 + 0.28 * one), PEARL_HI, u, seed + i as u64);
    }
}

/// The first ending: it shakes what it has, as a terrier does a slipper, burps, folds itself up, and flies home.
fn well(fx: &mut Fx, s: &Strike, creep: &Creep, nose: f64) {
    let b = s.b;
    let holds = b < 1.25;
    let shake = if holds {
        2.0 * sin(TAU * 2.0 * b) * (1.0 - 0.5 * s.on(0.6, 1.25))
    } else {
        0.0
    };
    let folded = ei(s.on(1.95, 2.35));
    if b < 2.45 {
        let burps = bump(s.on(1.5, 1.8));
        let p = Grub {
            nose: nose - 0.9 * eio(s.on(1.25, 1.55)),
            long: LONG * (1.0 - 0.93 * folded),
            shake,
            open: if holds {
                0.55 + 0.35 * fade(s.age, 0.05)
            } else {
                0.55 - 0.43 * s.on(1.25, 1.45) + 0.5 * burps
            },
            fat: (1.3 * bump(s.on(1.3, 1.62)), 0.12 * burps),
            way: creep.way + 0.14 * shake,
            sick: 0.0,
            lump: None,
        }
        .draw(fx, creep);
        burp(fx, p, creep.way, s.on(1.55, 2.3), 1.0, s.seed);
    }
    if let Some(ball) = held(s).filter(|_| holds) {
        let across = creep.way + PI / 2.0;
        fx.pose(
            ball,
            Pose {
                off: polar((0.0, 0.0), across, 0.45 * shake),
                roll: 17.0 * shake,
                squash: -0.16 * fade(s.age, 0.3) - 0.05,
                way: across,
                ..Pose::REST
            },
        );
    }
    // (what is in it flies out of it at every jerk)
    if let Some(q) = s.blows.first().filter(|q| q.landed() && !q.popped && !q.shielded) {
        for i in 0..5u32 {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            fx.splash(
                up(off(q.at, creep.way, 0.0, 1.3 * side), MID + 0.5),
                Some(creep.way + side * PI / 2.0),
                s.since(0.13 + 0.25 * f64::from(i)),
                0.5,
                5,
                7.0,
                mix(q.glass, WHITE, 0.2),
                s.seed + 30 + u64::from(i),
            );
        }
    }
    // the packet opens
    let opens = s.on(2.3, 2.75);
    if opens > 0.0 {
        let p = creep.point(nose - 0.9);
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

/// When the second ending gulps, and when what it gulped comes out at its other end; when that is home again.
const GULPS: (f64, f64) = (0.12, 0.42);
const PLOPS: f64 = 1.62;
const BACK: f64 = 2.7;

/// The second ending: it swallows the enemy whole. That goes down through its bellows as a lump, fold after fold, comes out at
/// the other end, plop, and has to walk home round it; the caterpillar looks after it.
fn swallows(fx: &mut Fx, s: &Strike, creep: &Creep, nose: f64) {
    let Some(blow) = s.blows.first().filter(|q| !q.popped && !q.shielded) else {
        well(fx, s, creep, nose);
        return;
    };
    let b = s.b;
    let gulp = eio(s.on(GULPS.0, GULPS.1));
    let nose = nose + 0.95 * gulp - 1.9 * eio(s.on(2.0, 2.6)) - 3.6 * eio(s.on(2.9, 4.2));
    let long = LONG * (1.0 + 0.12 * bump(s.on(0.4, PLOPS)) - 0.35 * eio(s.on(3.0, 4.0)));
    // the lump goes with the beat, a push on every eighth
    let u = s.on(GULPS.1, PLOPS);
    let push = u + 0.045 * sin(TAU * 2.0 * b) * bump(u);
    let far = lerp(0.2, long + 0.9, push.clamp(0.0, 1.0));
    let inside = b >= GULPS.1 - 0.04 && b < PLOPS;
    // up goes its behind, and it looks round to see what that was
    let looks = eio(s.on(1.9, 2.2)) * (1.0 - eio(s.on(2.75, 3.0)));
    let tail = creep.at(nose - 0.35 - long - 1.2);
    let aside = {
        // (it turns to the side on which the way home is)
        let free = |side: f64| {
            let q = off(blow.at, creep.way, -2.6, 2.9 * side);
            (s.foes.iter().chain(&s.mates))
                .filter(|f| f.ball != blow.ball && f.ball != s.who)
                .map(|f| dist(f.at, q))
                .fold(9.0, f64::min)
        };
        if free(1.0) + 0.1 >= free(-1.0) { 1.0 } else { -1.0 }
    };
    let p = Grub {
        nose,
        long,
        shake: 0.12 * sin(TAU * 2.0 * b) * f64::from(inside),
        open: if b < GULPS.0 {
            0.9
        } else if b < GULPS.1 {
            0.9 + 0.5 * bump(s.on(GULPS.0, GULPS.1)) - 0.78 * gulp
        } else {
            0.12 + 0.45 * bump(s.on(PLOPS, PLOPS + 0.3))
        },
        fat: (1.6 * bump(s.on(GULPS.0 + 0.1, 0.8)), 0.0),
        way: creep.way + aside * 2.1 * looks,
        sick: 0.0,
        lump: Some((far, blow.glass)).filter(|_| inside),
    }
    .draw(fx, creep);
    // it licks its lips
    if b > 0.62 && b < 1.5 {
        let k = bump(s.on(0.62, 1.5));
        tongue(
            fx,
            polar(p, creep.way, 0.75),
            creep.way,
            0.5 * k,
            1.3 * sin(TAU * 1.5 * b),
        );
    }
    if b < GULPS.0 {
        fx.pose(
            blow.ball,
            Pose {
                squash: -0.2 * fade(s.age, 0.2),
                way: creep.way + PI / 2.0,
                ..Pose::REST
            },
        );
        return;
    }
    let c = blow.at;
    if b < PLOPS {
        // in it
        let q = creep.at(nose - far).0;
        let gone = s.on(GULPS.0, GULPS.1 - 0.06);
        fx.pose(
            blow.ball,
            Pose {
                off: if gone < 1.0 {
                    polar((0.0, 0.0), creep.way + PI, 0.5 * gone)
                } else {
                    (q.0 - c.0, q.1 - c.1)
                },
                size: if gone < 1.0 { 1.0 - 0.25 * gone } else { 0.05 },
                ..Pose::REST
            },
        );
        return;
    }
    // out of it: backwards out, over and over, and home round it in three hops
    let since = s.since(PLOPS);
    fx.puff(up(tail.0, MID + 0.6), 1.2, PEARL_HI, seg(since, 0.0, 0.45), s.seed + 3);
    fx.splash(
        up(tail.0, MID),
        Some(tail.1 + PI),
        since,
        0.6,
        9,
        6.5,
        PEARL_HI,
        s.seed + 4,
    );
    let outside = polar(tail.0, tail.1 + PI, 1.7);
    let v = s.on(PLOPS + 0.28, BACK);
    let round = [
        outside,
        off(outside, creep.way, 1.2, 2.3 * aside),
        off(c, creep.way, -3.0, 2.9 * aside),
        off(c, creep.way, -0.7, 2.2 * aside),
        c,
    ];
    let q = if v <= 0.0 {
        along(tail.0, outside, eo(s.on(PLOPS, PLOPS + 0.28)))
    } else {
        along_path(&smooth(&round, 8), v).0
    };
    let hops = (3.0 * v).fract();
    let lands = s.since(BACK);
    fx.pose(
        blow.ball,
        Pose {
            off: (q.0 - c.0, q.1 - c.1),
            lift: if v > 0.0 && v < 1.0 { 1.3 * bump(hops) } else { 0.0 },
            roll: aside * (-300.0 * eo(s.on(PLOPS, PLOPS + 0.4))) + 720.0 * v * s.dir(),
            squash: -0.25 * fade(lands, 0.25) + 0.16 * ring(lands, 3.0, 0.5),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// The third ending: it chews, once, twice; it stops; it spits one out, wipes its tongue on the page, and goes.
fn tastes_bad(fx: &mut Fx, s: &Strike, creep: &Creep, nose: f64) {
    let b = s.b;
    let way = creep.way;
    let chew: f64 = [0.0, 0.28]
        .iter()
        .map(|&at| fade(s.since(at), 0.13) * f64::from(b >= at))
        .sum();
    let sick = eio(s.on(0.42, 0.62)) * (1.0 - s.on(3.2, 3.7));
    let spits = s.on(1.0, 1.06);
    let gags = s.on(0.55, 0.65) * (1.0 - spits);
    let wipes = s.on(1.45, 1.6) * (1.0 - s.on(3.0, 3.15));
    let home = eio(s.on(3.2, 4.3));
    let shudder = gags * 0.16 * sin(70.0 * s.t) + 0.2 * bump(s.on(3.0, 3.25)) * sin(60.0 * s.t);
    // (before it wipes it turns to a place beside the ball)
    let aside = s.dir();
    let swing = sin(TAU * 1.5 * (b - 1.6));
    let turned = way + aside * wipes * (0.85 + 0.3 * swing);
    let p = Grub {
        nose: nose - 0.25 * gags + 0.3 * bump(s.on(0.98, 1.2)) - 0.8 * eio(s.on(1.2, 1.45)) - 5.0 * home,
        long: LONG * (1.0 - 0.1 * gags - 0.35 * home),
        shake: 0.0,
        open: if b < 0.5 {
            0.55 + 0.3 * chew.min(1.0)
        } else if b < 1.0 {
            0.55 + 0.1 * gags
        } else {
            0.12 + 0.95 * spits * (1.0 - s.on(1.2, 1.4)) + 0.4 * wipes
        },
        fat: (0.6 * chew + 2.1 * gags, 0.0),
        way: turned + shudder,
        sick,
        lump: None,
    }
    .draw(fx, creep);
    if wipes > 0.02 {
        tongue(fx, polar(p, turned, 0.7), turned, wipes, swing);
    }
    // what it has wiped off: three wet streaks on the page, and they dry
    let wet = s.on(1.6, 1.8) * (1.0 - s.on(3.3, 4.2));
    if wet > 0.0 {
        let base = way + aside * 0.85;
        let from = creep.at(nose - 0.8).0;
        for i in 0..3 {
            let done = s.on(1.6 + 0.35 * f64::from(i), 1.95 + 0.35 * f64::from(i));
            if done > 0.0 {
                let r = 2.35 + 0.28 * f64::from(i);
                fx.stain().arc(
                    from,
                    r,
                    0.24,
                    base - 0.55 * aside,
                    base + (1.1 * done - 0.55) * aside,
                    PEARL,
                    0.5 * wet,
                );
            }
        }
    }
    let Some(ball) = held(s) else { return };
    // chewed, held a moment, and out: ptooey
    let out = eo(s.on(1.0, 1.3)) * (1.0 - eio(s.on(1.8, 2.4)));
    if s.on(1.0, 1.7) > 0.0 {
        let c = polar(creep.c, way, 0.4);
        fx.splash(up(c, MID), Some(way), s.since(1.0), 0.6, 9, 7.0, PEARL_HI, s.seed + 70);
        fx.streaks(
            up(polar(creep.c, way, 1.9 * out - 1.0), MID),
            way,
            1.8 * (1.0 - s.on(1.0, 1.4)),
            0.8,
            WHITE,
            0.9,
        );
    }
    fx.pose(
        ball,
        Pose {
            off: polar((0.0, 0.0), way, 2.1 * out - 0.2 * chew.min(1.0)),
            roll: 14.0 * chew * sin(TAU * 1.25 * b) + 360.0 * s.dir() * eio(s.on(1.0, 2.4)),
            squash: -0.32 * chew.min(1.0) - 0.12 * gags + 0.2 * bump(s.on(1.0, 1.25)),
            way: if b < 1.0 { way + PI / 2.0 } else { way },
            ..Pose::REST
        },
    );
}

/// Its tongue, out of the mouth at `p` the way `way`, `k` of its length, its tip bent to where it is wiped.
fn tongue(fx: &mut Fx, p: P, way: f64, k: f64, swing: f64) {
    let bend = -0.55 * swing;
    let pts: Vec<P> = (0..=8)
        .map(|i| {
            let u = f64::from(i) / 8.0;
            off(p, way + bend * u, 2.0 * k * u, 0.25 * sin(PI * u) * swing)
        })
        .collect();
    let mut t = Tool::new(Place::page(LOW + 0.4));
    t.taper(&pts, 0.26, 0.42, hex(0xff5f7a));
    let mid: Vec<P> = pts[1..8].to_vec();
    t.taper(&mid, 0.05, 0.05, hex(0xb42a50)).flat();
    fx.tool(t);
}

// ---- POLKA: the toy that walks down stairs

/// How many rings the coil has; half as wide as one is, half as thick, and how flat one looks that lies.
const RINGS: usize = 52;
const WIDE: f64 = 1.24;
const THICK: f64 = 0.36;
const LIES: f64 = 0.4;
/// How high it stands with all its rings on each other.
const TALL: f64 = 1.3;

/// A step of the coil, end over end: from the foot it stands on to where it comes down.
#[derive(Clone, Copy)]
struct Step {
    from: P,
    to: P,
    /// The beat its first ring leaves on, how long a ring is in the air, and how much later the last one leaves.
    first: f64,
    fly: f64,
    spread: f64,
    high: f64,
}

impl Step {
    /// How far the ring `j` is through it.
    fn u(&self, b: f64, j: usize) -> f64 {
        let at = self.first + self.spread * j as f64 / (RINGS - 1) as f64;
        seg(b, at, at + self.fly)
    }

    /// The beat the last ring is down.
    fn done(&self) -> f64 {
        self.first + self.spread + self.fly
    }

    /// Where a ring is that is so far through it, and which way it faces: up from the one foot, down on the other.
    fn at(&self, u: f64) -> (P, f64) {
        let (c, h) = (cos(PI * u), sin(PI * u));
        let on = along(self.from, self.to, 0.5 - 0.5 * c);
        let way = (
            0.5 * (self.to.0 - self.from.0) * h,
            0.5 * (self.to.1 - self.from.1) * h - self.high * c,
        );
        ((on.0, on.1 - 0.3 - self.high * h), angle((0.0, 0.0), way))
    }
}

/// One ring in the air at `p`, facing `way`, so much of its width and of its thickness.
fn hoop(t: &mut Tool, p: P, way: f64, (wide, thick): P, j: usize) {
    let oval = |more: f64| -> Vec<P> {
        (0..18)
            .map(|i| {
                let a = TAU * f64::from(i) / 18.0;
                off(p, way, (THICK * thick + more) * cos(a), (WIDE * wide + more) * sin(a))
            })
            .collect()
    };
    let col = if j.is_multiple_of(2) { PLEAT } else { PEARL };
    t.slab(&oval(0.05), INK).flat().slab(&oval(0.0), col);
}

/// The coil standing at `foot`, `tall` high, its top leaning over by `lean`. With a ball in it (`round`) its rings go behind
/// that and before it.
fn stands(fx: &mut Fx, foot: P, tall: f64, lean: f64, round: bool) {
    if tall < 0.04 || !fx.seen(foot, 3.0) {
        return;
    }
    let n = (tall / 0.21).ceil().max(1.0) as usize;
    let one = tall / n as f64;
    let half = |i: usize, side: f64| -> Vec<P> {
        let u = i as f64 / n as f64;
        let c = (foot.0 + lean * u * u, foot.1 - one * i as f64);
        (0..=12)
            .map(|q| {
                let a = PI * f64::from(q) / 12.0;
                (c.0 + WIDE * cos(a), c.1 + side * LIES * sin(a))
            })
            .collect()
    };
    for (side, h) in [(-1.0, LOW), (1.0, if round { MID + 0.15 } else { LOW + 0.02 })] {
        let mut t = Tool::new(Place::page(h));
        for i in 0..n {
            let mut pts = half(i, side);
            pts.extend(half(i + 1, side).into_iter().rev());
            // (seen from inside at the back)
            let cols = if side > 0.0 {
                [PLEAT, PEARL]
            } else {
                [PLEAT_LO, PEARL_LO]
            };
            t.slab(&pts, cols[(i + n) % 2]);
            t.taper(&half(i + 1, side), 0.04, 0.04, INK).flat();
        }
        fx.tool(t);
    }
}

/// The way of the coil over the page, and what becomes of whom it meets.
struct Walk {
    /// The middle of the enemy, and which ball that is.
    c: P,
    ball: Option<usize>,
    /// Its steps, one after the other.
    steps: Vec<Step>,
    /// From which beat on nobody is in it.
    gone: Option<f64>,
}

/// The foot of a coil that stands round a ball at `c`.
fn foot_of(c: P) -> P {
    (c.0, c.1 + 0.95)
}

/// Which of its steps goes round the enemy, and which one it cannot finish with the enemy in it.
const ONTO: usize = 3;
const TOO_HEAVY: usize = 4;
/// The beats from which to which that one flies back.
const SNAPS: P = (1.62, 2.0);

impl Walk {
    fn of(s: &Strike, shot: &Shot) -> Walk {
        let d = s.dir();
        let first = s.blows.iter().find(|q| q.slot == 0);
        let c = first.map_or_else(|| struck(shot), |q| q.at);
        let ball = first.map(|q| q.ball);
        let gone = if ball.is_none() {
            Some(0.0)
        } else {
            (s.blows.iter())
                .find(|q| Some(q.ball) == ball && q.popped)
                .map(|q| 0.5 * q.slot as f64)
        };
        let foot = foot_of(c);
        let from = (s.me.0 + 2.5 * d, s.me.1 + 0.9);
        let stop = along(from, foot, (1.0 - 3.6 / dist(from, foot).max(0.1)).clamp(0.2, 1.0));
        let mut steps: Vec<Step> = (0..3)
            .map(|i| Step {
                from: along(from, stop, f64::from(i) / 3.0),
                to: along(from, stop, f64::from(i + 1) / 3.0),
                first: f64::from(i) - 3.72,
                fly: 0.36,
                spread: 0.36,
                high: 2.6,
            })
            .collect();
        // round the enemy: its first ring on the one, the last on two
        steps.push(Step {
            from: stop,
            to: foot,
            first: -0.55,
            fly: 0.55,
            spread: 1.0,
            high: 3.0,
        });
        let onward = |i: i32| (foot.0 + 3.2 * d * f64::from(i), foot.1 + 0.8 * f64::from(i));
        if gone.is_none_or(|g| g > 1.5) {
            steps.push(Step {
                from: foot,
                to: onward(1),
                first: 1.12,
                fly: 0.34,
                spread: 0.5,
                high: 2.5,
            });
        }
        if let Some(g) = gone.filter(|&g| g < 2.5) {
            // nobody in it: it walks on, and does not look round
            for i in 0..4 {
                steps.push(Step {
                    from: onward(i),
                    to: onward(i + 1),
                    first: g.max(1.0) + 0.2 + 0.72 * f64::from(i),
                    fly: 0.32,
                    spread: 0.32,
                    high: 2.5,
                });
            }
        }
        Walk { c, ball, steps, gone }
    }

    /// Whether it gets tangled at last.
    fn tangles(&self) -> bool {
        self.gone.is_none_or(|g| g > 2.5)
    }
}

/// The way of the tangle round its middle, from the end that leads to the accordion; mirrored on the other side. Round the
/// ball once, across itself, a loop beside it, and one end that sticks out.
const KNOT: [P; 14] = [
    (-3.9, 2.6),
    (-2.2, 2.2),
    (-0.4, 2.0),
    (1.35, 1.3),
    (1.85, -0.4),
    (0.8, -1.75),
    (-0.9, -1.75),
    (-2.0, -0.6),
    (-1.75, 1.0),
    (-0.5, 2.35),
    (1.2, 2.9),
    (2.9, 2.4),
    (3.1, 0.9),
    (4.4, 0.4),
];
/// How wide and how thick its rings are there, drawn out as they are, next to those that lie on each other.
const DRAWN: P = (0.62, 0.86);
/// The beats on which the coil begins to fall into its tangle, lies in it, is pulled home, and is gone.
const TANGLE: (f64, f64, f64, f64) = (2.2, 3.0, 3.4, 4.0);

/// LV2.
fn polka(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let Some(shot) = s.shots.first() else { return };
    let (b, d) = (s.b, s.dir());
    let w = Walk::of(s, shot);
    if b < 0.0 {
        dents(fx, s);
    }
    if b > -0.5 {
        fx.no_ring();
    }
    let in_it = w.ball.filter(|_| w.gone.is_none_or(|g| b < g));
    if let Some(ball) = in_it {
        fx.pose(ball, rides(s));
    }
    for q in s.blows.iter().filter(|q| Some(q.ball) != w.ball) {
        // (whoever else a shot strays to gets a loose ring over its head)
        let u = s.on(0.5 * q.slot as f64 - 0.4, 0.5 * q.slot as f64);
        let k = 1.0 - ei(seg(q.age, 0.35, 0.6));
        if u > 0.0 && k > 0.05 {
            let p = foot_of(q.at);
            stands(fx, (p.0, p.1 - 5.0 * (1.0 - ei(u))), 0.22 * k, 0.0, true);
        }
    }
    if w.tangles() && b >= TANGLE.0 {
        tangle(fx, s, w.c);
        return;
    }
    // the coil: on its step, or standing where the last one took it
    let Some(i) = w.steps.iter().rposition(|q| q.first <= b) else {
        // it stands up beside its accordion, and wobbles
        let u = pop(s.on(-3.98, -3.75));
        stands(
            fx,
            w.steps[0].from,
            TALL * u,
            0.5 * d * ring(s.since(-3.95), 3.0, 0.3),
            false,
        );
        return;
    };
    let q = w.steps[i];
    let heavy = i == TOO_HEAVY && w.gone.is_none_or(|g| g > 1.5);
    let us: Vec<f64> = (0..RINGS)
        .map(|j| {
            let u = q.u(b, j);
            if heavy {
                // the last of its rings stay round the ball; it strains, and all the others fly back
                let strains = 0.03 * sin(60.0 * s.t) * s.on(1.4, 1.6);
                let holds = seg(0.86 - j as f64 / RINGS as f64, 0.0, 0.2);
                (u * holds.sqrt().min(1.0) + strains * bump(u)) * (1.0 - ei(s.on(SNAPS.0, SNAPS.1)))
            } else {
                u
            }
        })
        .collect();
    let share = |n: usize| match n {
        0 => 0.0,
        n => (TALL * n as f64 / RINGS as f64).max(0.24),
    };
    let left = share(us.iter().filter(|&&u| u <= 0.0).count());
    let came = share(us.iter().filter(|&&u| u >= 1.0).count());
    let done = if heavy { SNAPS.1 } else { q.done() };
    let shakes = 0.5 * d * ring(s.since(done), 3.5, 0.22);
    stands(
        fx,
        q.from,
        left,
        if heavy { shakes } else { 0.0 },
        heavy && in_it.is_some(),
    );
    stands(fx, q.to, came, shakes, i == ONTO && in_it.is_some());
    let mut t = Tool::new(Place::page(LOW + 0.6));
    for (j, &u) in us.iter().enumerate().rev() {
        if u > 0.0 && u < 1.0 {
            let (p, way) = q.at(u);
            hoop(&mut t, p, way, (1.0, 1.0), j);
        }
    }
    fx.tool(t);
    let lands = s.since(if heavy { SNAPS.1 } else { q.first + q.fly });
    if lands > 0.0 {
        let at = if heavy { q.from } else { q.to };
        fx.dust((at.0, at.1 + 0.1), 1.8, seg(lands, 0.0, 0.4), s.seed + i as u64);
    }
}

/// How the enemy fares: in the hoop, in the pot, tossed, in the tangle, and spun out of it.
fn rides(s: &Strike) -> Pose {
    let (b, d) = (s.b, s.dir());
    if b < 0.0 {
        // it watches it come, and ducks
        let ducks = s.on(-0.5, -0.05);
        return Pose {
            off: (0.0, 0.18 * ducks),
            squash: -0.16 * ducks,
            way: PI / 2.0,
            roll: -10.0 * d * eio(s.on(-1.6, -1.2)) * (1.0 - ducks),
            ..Pose::REST
        };
    }
    // every ring that comes down round it gives it a shake; then it is pulled along, and is too heavy
    let shakes = s.on(0.05, 0.2) * (1.0 - s.on(0.95, 1.1)) + 0.7 * s.on(1.3, 1.4) * (1.0 - s.on(1.6, 1.62));
    let pulled = eio(s.on(1.2, 1.45)) * (1.0 - s.on(SNAPS.0, SNAPS.0 + 0.1));
    let tossed = s.on(SNAPS.0, SNAPS.1);
    // that will not come undone
    let looks =
        sin(TAU * 1.3 * (b - TANGLE.1)) * s.on(TANGLE.1, TANGLE.1 + 0.1) * (1.0 - s.on(TANGLE.2 - 0.1, TANGLE.2));
    let spins = eo(s.on(TANGLE.2, 4.2));
    Pose {
        off: (
            0.06 * shakes * sin(46.0 * s.t) + 0.4 * d * pulled,
            0.06 * shakes * sin(61.0 * s.t) - 1.9 * bump(tossed),
        ),
        squash: -0.16 * fade(s.age, 0.16)
            - 0.2 * fade(s.since(1.0), 0.2)
            - 0.36 * s.on(1.99, 2.0) * fade(s.since(2.0), 0.24)
            - 0.32 * s.on(2.99, 3.0) * fade(s.since(TANGLE.1), 0.2),
        way: PI / 2.0,
        roll: 9.0 * shakes * sin(23.0 * s.t) + 14.0 * d * pulled + 180.0 * d * eio(tossed) + 28.0 * looks
            - 900.0 * d * spins,
        ..Pose::REST
    }
}

/// The coil as it falls over itself round `c`, lies there in a tangle, and is pulled home by its one end.
fn tangle(fx: &mut Fx, s: &Strike, c: P) {
    let (b, d) = (s.b, s.dir());
    let foot = foot_of(c);
    // (it hangs loose until its beat, and then it is tight)
    let loose = 1.0
        + 0.3 * (1.0 - s.on(TANGLE.1 - 0.07, TANGLE.1))
        + 0.06 * ring(s.since(TANGLE.1), 3.0, 0.2) * s.on(2.99, 3.0);
    let line: Vec<P> = smooth(&KNOT, 8)
        .into_iter()
        .map(|p| (c.0 + d * loose * p.0, c.1 + loose * p.1))
        .collect();
    let long: f64 = line.windows(2).map(|q| dist(q[0], q[1])).sum();
    let one = (long - 0.1) / (RINGS - 1) as f64;
    let pulled = ei(s.on(TANGLE.2, TANGLE.3)) * (long + 9.0);
    let out = angle(line[0], (s.me.0, s.me.1));
    let mut t = Tool::new(Place::page(LOW + 0.3));
    for j in 0..RINGS {
        let far = one * j as f64 - pulled;
        // (pulled out of its loops it stays crooked for ever)
        let (p, way) = if far < 0.0 {
            let p = polar(line[0], out, -far);
            (
                off(p, out, 0.0, 0.45 * sin(1.7 * far) * (-far).min(1.0)),
                out + PI + 0.5 * cos(1.7 * far),
            )
        } else {
            along_path(&line, far / long)
        };
        let from = lerp(TANGLE.0, TANGLE.1 - 0.42, j as f64 / RINGS as f64);
        let u = eio(seg(b, from, from + 0.42));
        let slot = (foot.0, foot.1 - 0.2 - TALL * (1.0 - j as f64 / RINGS as f64));
        let q = along(slot, p, u);
        let jump = bump(u) * (1.6 + 1.2 * rnd(s.seed, j as u64 / 6));
        let shiver = 0.1 * ring(s.since(TANGLE.1) - 0.004 * j as f64, 4.0, 0.25) * s.on(2.99, 3.0);
        let flat = if d > 0.0 { -PI / 2.0 } else { PI * 1.5 };
        hoop(
            &mut t,
            (q.0, q.1 - jump + shiver),
            turn(flat, way, u),
            along((1.0, 1.0), DRAWN, u),
            j,
        );
    }
    fx.tool(t);
    fx.dust((c.0, c.1 + 0.8), 3.4, seg(s.since(TANGLE.1), 0.0, 0.5), s.seed + 40);
}

/// What it leaves: the round dents of its feet, one after the other over the page.
fn dents(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let w = Walk::of(s, shot);
    for (i, q) in w.steps.iter().enumerate() {
        // (none under the enemy: that is its mat)
        let k = s.on(q.first + 0.1, q.done());
        if k <= 0.0 || dist(q.from, foot_of(w.c)) < 0.5 || !fx.seen(q.from, 2.0) {
            continue;
        }
        let pts: Vec<P> = (0..16)
            .map(|j| {
                let a = TAU * f64::from(j) / 16.0;
                (q.from.0 + WIDE * cos(a), q.from.1 + LIES * 1.1 * sin(a))
            })
            .collect();
        fx.press(&pts, 0.55 * k * if i == 0 { 0.6 } else { 1.0 });
    }
}

// ---- SQUEEZEBOX: a ruff for each of its own, and the enemy is the accordion

/// Its two whites: a pleat in the light, and one in the shade.
const LINEN: Col = hex(0xfffdf8);
const LINEN_LO: Col = hex(0xc9bccb);
const GOLD: Col = hex(0xffc93c);

/// How wide the ruff is, breathing in time.
fn ruff_wide(beats: f64) -> f64 {
    1.92 + 0.1 * cos(TAU * beats / 2.0)
}

/// A white ruff round the ball whose middle is `c`, `wide` across at most, turned by `turned`; `long` is how much of that
/// it is at an angle over the page. It lies on the mat and under the ball: only its ball looks out of it.
fn ruff(fx: &mut Fx, c: P, wide: f64, turned: f64, long: impl Fn(f64) -> f64) {
    const N: u32 = 36;
    if wide < 0.5 || !fx.seen(c, 3.0) {
        return;
    }
    let edge = |i: u32| {
        let a = turned + f64::from(i) * TAU / f64::from(N);
        (a, wide * long(a) * if i.is_multiple_of(2) { 1.0 } else { 0.87 })
    };
    let mut t = Tool::new(Place::page(LOW));
    let rim: Vec<P> = (0..N).map(|i| polar(c, edge(i).0, edge(i).1)).collect();
    t.slab(&rim, LINEN);
    for i in 0..N {
        let ((a0, r0), (a1, r1)) = (edge(i), edge(i + 1));
        let col = if i.is_multiple_of(2) { LINEN } else { LINEN_LO };
        t.slab(&[c, polar(c, a0, r0), polar(c, a1, r1)], col).flat();
    }
    t.dot(c, 1.12, INK).flat();
    fx.tool(t);
}

/// Half as wide as the big accordion's ends are, how thick they are, and how many folds there are between them.
const END: P = (2.55, 1.2);
const PLEATS: usize = 7;

/// One end of the big accordion, its inner edge `y` balls up from the middle of its page, its outer one on the side `side`
/// (1 up, -1 down): a row of keys along the pleats, gold buttons in pink pearl behind them.
fn end(t: &mut Tool, y: f64, side: f64) {
    let (w, th) = END;
    let at = |x: f64, q: f64| (x, y + side * q);
    t.slab(
        &[
            at(-w, 0.0),
            at(w, 0.0),
            at(w, th - 0.3),
            at(w - 0.32, th),
            at(0.32 - w, th),
            at(-w, th - 0.3),
        ],
        PEARL,
    );
    // the keys
    let (x0, n) = (w - 0.12, 10);
    let q = |a: f64, b: f64, y0: f64, y1: f64| [at(a, y0), at(b, y0), at(b, y1), at(a, y1)];
    t.slab(&q(-x0, x0, 0.06, 0.56), IVORY).flat();
    let one = 2.0 * x0 / f64::from(n);
    for i in 0..n {
        let x = -x0 + one * f64::from(i);
        if i > 0 {
            t.slab(&q(x - 0.03, x + 0.03, 0.06, 0.56), INK).flat();
        }
        if i > 0 && !matches!(i % 7, 3 | 0) {
            t.slab(&q(x - 0.13, x + 0.13, 0.27, 0.6), INK).flat();
        }
    }
    // the buttons
    for i in 0..6 {
        let x = lerp(0.55 - w, w - 0.55, f64::from(i) / 5.0);
        t.dot(at(x, th - 0.3), 0.18, INK)
            .flat()
            .dot(at(x, th - 0.3), 0.14, GOLD);
    }
}

/// The big accordion round the ball at `c`, seen from the side: its ends' inner edges `low` balls under the middle and
/// `high` over it (y up), leaning by `roll`. It passes under the balls: whoever is in it stands before its pleats.
fn squeezer(fx: &mut Fx, c: P, low: f64, high: f64, roll: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, LOW), roll).scaled(k, k));
    let tall = (high - low).max(0.02);
    let one = tall / PLEATS as f64;
    // (pressed, the pleats stick out at the sides)
    let out = 0.2 + 0.3 * (1.0 - (one / 0.7).min(1.0));
    let w = END.0 - 0.32;
    let ridge = w + out;
    if tall > 0.15 {
        for i in 0..PLEATS {
            let y0 = low + one * i as f64;
            let (ym, y1) = (y0 + 0.5 * one, y0 + one);
            t.slab(&[(-w, y0), (w, y0), (ridge, ym), (-ridge, ym)], PLEAT_LO)
                .slab(&[(-ridge, ym), (ridge, ym), (w, y1), (-w, y1)], PLEAT);
            if one > 0.22 {
                t.taper(&[(-ridge, ym), (ridge, ym)], 0.045, 0.045, PEARL).flat();
                t.taper(&[(-w, y1), (w, y1)], 0.035, 0.035, PEARL_LO).flat();
            }
        }
    }
    end(&mut t, low, -1.0);
    end(&mut t, high, 1.0);
    fx.tool(t);
}

/// What the ball has become: a concertina of its own glass, `glass` its colour. It is at `at`, `long` half its length along
/// `axis` and `wide` half its width across; `k` how much of it is one still.
fn concertina(fx: &mut Fx, at: P, (long, wide): P, axis: f64, glass: Col, k: f64) {
    if k < 0.05 {
        return;
    }
    const N: usize = 10;
    let place = |h: f64| Place {
        at: up(at, h),
        x: (cos(axis), sin(axis)),
        y: (-sin(axis), cos(axis)),
    };
    let rib = |i: usize| {
        let x = lerp(-0.86, 0.86, i as f64 / N as f64);
        let out = if i % 2 == 1 { 1.0 + 0.34 * k } else { 1.02 };
        (x * long, wide * (1.0 - 0.22 * x * x) * out)
    };
    let mut body: Vec<P> = (0..=N).map(|i| (rib(i).0, -rib(i).1)).collect();
    body.extend((0..=N).rev().map(rib));
    // its edge is a zigzag: what sticks out of the ball lies under it ...
    let mut t = Tool::new(place(MID - 0.02));
    t.slab(&body, glass);
    fx.tool(t);
    // ... over it one fold in the light and one in the shade, its instrument just to be seen through them
    let mut t = Tool::new(place(MID + 0.02));
    for i in 0..N {
        let ((x0, w0), (x1, w1)) = (rib(i), rib(i + 1));
        let col = if i % 2 == 0 {
            mix(glass, WHITE, 0.5)
        } else {
            mix(glass, INK, 0.3)
        };
        t.slab(&[(x0, -w0), (x0, w0), (x1, w1), (x1, -w1)], col)
            .flat()
            .glass(0.8 * k);
    }
    if long > 0.8 {
        for i in (2..N).step_by(2) {
            let (x, w) = rib(i);
            t.taper(&[(x, -w), (x, w)], 0.035, 0.035, INK).flat();
        }
    }
    // the two ends, as an accordion has them: keys on the one, buttons on the other
    for side in [-1.0, 1.0] {
        let (x, w) = (side * 0.8 * long, 0.98 * wide);
        let out = side * (0.16 + 0.16 * long.min(1.4)) * k;
        t.slab(&[(x, -w), (x + out, -w), (x + out, w), (x, w)], PEARL);
        if side > 0.0 {
            t.slab(&[(x, -w), (x + 0.6 * out, -w), (x + 0.6 * out, w), (x, w)], IVORY)
                .flat();
            for i in 1..6 {
                let y = lerp(-w, w, f64::from(i) / 6.0);
                t.slab(
                    &[
                        (x, y - 0.06),
                        (x + 0.4 * out, y - 0.06),
                        (x + 0.4 * out, y + 0.06),
                        (x, y + 0.06),
                    ],
                    INK,
                )
                .flat();
            }
        } else {
            for i in 0..3 {
                t.dot((x + 0.55 * out, 0.6 * w * f64::from(i - 1)), 0.1, GOLD).flat();
            }
        }
    }
    fx.tool(t);
}

/// Where there is room for a jump of the ball `ball` off its mat at `c`: before it, toward the middle of the page.
fn room(s: &Strike, ball: usize, c: P, tries: &[P]) -> P {
    let d = s.dir();
    let others: Vec<P> = (s.foes.iter().chain(&s.mates))
        .filter(|o| o.ball != ball)
        .map(|o| o.at)
        .collect();
    let free = |p: P| {
        let to_edge = p.0.min(s.page.0 - p.0).min(p.1).min(s.page.1 - p.1) + 1.2;
        others.iter().map(|&o| dist(o, p)).fold(to_edge, f64::min)
    };
    let mut best = (f64::MIN, c);
    for (i, t) in tries.iter().enumerate() {
        let p = (c.0 + d * t.0, c.1 + t.1);
        // (the earlier in the list the better, if there is room enough)
        let good = free(p).min(3.0) - 0.05 * i as f64;
        if good > best.0 {
            best = (good, p);
        }
    }
    best.1
}

/// The beats the creased ball lands on, on its way home.
const HOPS: [f64; 5] = [0.4, 1.0, 1.5, 2.0, 2.5];
/// The beat on which it pops round again.
const ROUND: f64 = 3.1;

/// LV3.
fn squeezebox(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    // a ruff for each of its own, one after the other, itself first
    let mut mine: Vec<_> = s.given.iter().filter(|g| g.what == Wear::Shield).collect();
    mine.sort_by_key(|g| (g.ball != s.who, g.ball));
    for (i, g) in mine.iter().enumerate().filter(|(_, g)| g.age < 0.0) {
        let from = -4.0 + 0.5 * (i.min(2) as f64);
        let k = pop(s.on(from, from + 0.35));
        ruff(fx, g.at, ruff_wide(s.b) * k, 0.5 * (1.0 - k), |_| 1.0);
        let u = s.on(from + 0.08, from + 0.7);
        if u > 0.0 && u < 1.0 {
            fx.dust(g.at, 2.4, u, s.seed + i as u64);
        }
    }
    let Some(shot) = s.shots.first() else { return };
    let blow = s.blows.first().filter(|q| q.slot == 0);
    let c = blow.map_or_else(|| struck(shot), |q| q.at);
    let b = s.b;
    let has = blow.is_some_and(|q| !q.popped && !q.shielded);
    let domed = blow.is_some_and(|q| q.shielded);
    let d = s.dir();
    // it comes shut, over the page, and drops down at the enemy's feet
    let feet = (c.0, c.1 + 2.7);
    let comes = s.on(-3.85, -3.0);
    if comes > 0.0 && comes < 1.0 {
        let p = along(s.me, feet, eio(comes));
        let p = (p.0, p.1 - 2.2 * bump(comes));
        let k = lerp(0.35, 1.0, eo(comes));
        squeezer(fx, p, -0.08, 0.08, d * (TAU * eio(comes) - TAU), k);
    }
    if b < -3.0 {
        return;
    }
    if b > -2.4 {
        // (whom it means is the one who stands in it)
        fx.no_ring();
    }
    // it opens behind it like a blind, takes one deep breath, and shuts
    let lands = ring(s.since(-3.0), 3.0, 0.25);
    let opens = pop(s.on(-2.4, -2.0));
    let breath = eio(s.on(-1.15, -0.4));
    let slam = ei(s.on(-0.22, 0.0));
    let shut = if domed { 1.78 } else { 0.5 };
    let wide = lerp(2.05, 3.05, breath);
    let low = lerp(lerp(-2.78, -wide, opens), -shut, slam);
    let high = lerp(lerp(-2.62, wide, opens), shut, slam);
    if s.on(-3.0, -2.2) < 1.0 {
        fx.dust((c.0, c.1 + 3.2), 2.2, s.on(-3.0, -2.2), s.seed + 3);
    }
    let trembles = if (0.0..0.4).contains(&b) {
        0.05 * sin(75.0 * s.t)
    } else {
        0.0
    };
    if has {
        // its ends spring off, up and down, and leave their pleats behind
        let u = s.on(HOPS[0], HOPS[0] + 0.95);
        if u <= 0.0 {
            squeezer(fx, c, low - trembles, high + trembles, 0.03 * lands, 1.0);
        } else if u < 1.0 {
            for side in [-1.0, 1.0] {
                let p = (c.0 - 0.6 * d * u, c.1 - side * (0.5 + 10.5 * (0.45 * u + 0.55 * u * u)));
                let mut t = Tool::new(Place::facing(up(p, LOW + 0.2), side * d * 1.5 * u));
                end(&mut t, 0.0, side);
                fx.tool(t);
            }
        }
    } else if domed {
        // it bounces off the dome
        let u = s.on(0.12, 0.9);
        let off = 7.0 * eo(u) * u;
        if u < 1.0 {
            squeezer(
                fx,
                c,
                low - 0.4 * eo(u),
                high + 0.4 * eo(u) + off,
                0.4 * d * u,
                1.0 - ei(u),
            );
        }
    } else {
        // nobody in it any more: it opens again on nothing, long and flat, and its buttons roll out
        let sags = eio(s.on(0.6, 1.5));
        let k = 1.0 - ei(s.on(2.5, 2.9));
        let g = lerp(0.5, 0.1, eo(s.on(0.05, 0.3)));
        squeezer(
            fx,
            (c.0, c.1 + 0.5 * sags),
            if b < 0.0 { low } else { -g - 0.35 * sags },
            if b < 0.0 { high } else { g + 1.5 * sags },
            if b < 0.0 { 0.03 * lands } else { -0.16 * d * sags },
            k,
        );
        for i in 0..4u32 {
            let from = 0.8 + 0.22 * f64::from(i);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let p = (c.0 + 2.2 * side, c.1 + 0.9 + 0.4 * f64::from(i));
            button(fx, s, p, side, from, 2.2 + 0.7 * f64::from(i), k);
        }
        let u = s.on(0.7, 1.7);
        if u > 0.0 && u < 1.0 {
            for side in [0.0, PI] {
                fx.blast(up(polar(c, side, 2.8), MID), side, 2.6, 0.4, WHITE, u, 4);
            }
        }
    }
    // the breath it is squeezed out of: a gust to both sides, and one loud wrong chord
    let gust = seg(s.now, 0.0, 1.1 * s.beat);
    if b >= 0.0 && gust < 1.0 && !domed {
        for (i, side) in [0.0, PI].into_iter().enumerate() {
            let from = polar(c, side, 2.9);
            fx.blast(up(from, MID + 0.2), side, 3.0, 0.5, WHITE, gust, 5);
            for j in 0..2u64 {
                let a = side + 0.45 * (j as f64 - 0.5) + 0.2 * rnd2(s.seed, j + 9 * i as u64);
                let q = off(polar(from, a, 3.1 * eo(gust)), a, 0.0, 0.3 * sin(7.0 * gust + j as f64));
                fx.note(
                    up(q, MID + 1.2),
                    0.85 * (1.0 - ei(gust)),
                    PEARL,
                    0.5 * rnd2(s.seed, 30 + j),
                );
            }
        }
    }
    // the enemy
    let Some(q) = blow.filter(|_| has) else {
        if let Some(q) = blow.filter(|_| b < 0.0) {
            stands_in_it(fx, s, q.ball, low.abs().min(high));
        }
        return;
    };
    if b < 0.0 {
        stands_in_it(fx, s, q.ball, low.abs().min(high));
        return;
    }
    let more = (s.blows.iter()).filter(|o| o.ball == q.ball && o.slot > 0);
    let pops = more.clone().find(|o| o.popped).map(|o| 0.5 * o.slot as f64);
    if let Some(at) = pops.filter(|&at| b >= at) {
        // the concertina bursts, and its pleats fly
        let since = s.since(at);
        fx.scraps(up(c, MID + 0.6), since, 0.6, 12, 6.0, PLEAT, s.seed + 50);
        fx.scraps(up(c, MID + 0.6), since, 0.55, 8, 5.5, PEARL, s.seed + 60);
        button(fx, s, (c.0 - 0.9 * d, c.1 + 1.2), -d, at, 2.4, 1.0);
        return;
    }
    // (what else is to hit it hits it at home)
    let far = if more.count() > 0 {
        c
    } else {
        room(
            s,
            q.ball,
            c,
            &[
                (-3.6, 1.2),
                (-3.3, 2.4),
                (-3.5, -1.3),
                (3.6, 1.6),
                (-2.6, 3.4),
                (2.8, 3.4),
            ],
        )
    };
    let stops = [c, far, along(far, c, 0.34), along(far, c, 0.68), c];
    let (mut at, mut tilt, mut size) = (c, 0.0, 1.0);
    let stretch;
    let mut k = eo(seg(b, 0.0, 0.05));
    if b < HOPS[0] {
        // flat between the ends, trembling
        at.0 += 0.05 * sin(83.0 * s.t);
        stretch = -0.5 + 0.03 * sin(75.0 * s.t);
    } else if b < HOPS[4] {
        let i = HOPS.iter().rposition(|&h| h <= b).unwrap_or(0).min(3);
        let u = seg(b, HOPS[i], HOPS[i + 1]);
        let p = along(stops[i], stops[i + 1], eio(u));
        let high = if i == 0 { 2.6 } else { 1.5 };
        stretch = if u < 0.28 {
            lerp(-0.5, 0.6, eo(u / 0.28))
        } else {
            lerp(0.6, -0.5, ei(seg(u, 0.8, 1.0)))
        };
        let toward = if stops[i + 1].0 > stops[i].0 { 1.0 } else { -1.0 };
        tilt = 0.5 * toward * cos(PI * u) * bump(u).sqrt();
        // (its foot stays where it stands)
        let foot = if i == 0 { u.min(0.3) / 0.3 } else { 1.0 };
        at = (p.0, p.1 + foot * (1.0 - (1.0 + stretch)) - high * bump(u));
    } else if b < ROUND {
        // home; it takes a breath, and holds it
        let u = eio(s.on(HOPS[4] + 0.1, ROUND - 0.25));
        stretch = lerp(-0.5, 0.12, u);
        size = 1.0 + 0.26 * u;
        at = (c.0 + 0.05 * u * sin(80.0 * s.t), c.1 + (1.0 - u) * 0.5);
        k = 1.0 - 0.25 * u;
    } else {
        let since = s.since(ROUND);
        k = 0.0;
        stretch = 0.16 * ring(since, 3.0, 0.3);
        size = 1.0 + 0.26 * fade(since, 0.16);
    }
    let axis = -PI / 2.0 + tilt;
    fx.pose(
        q.ball,
        Pose {
            off: (at.0 - c.0, at.1 - c.1),
            squash: stretch,
            way: axis,
            // (a ball's first glass is bigger than a plain one: no end of it may look out of its folds)
            size: size * (1.0 - 0.1 * k),
            ..Pose::REST
        },
    );
    let sides = (size * (1.0 + stretch), size * (1.0 - 0.55 * stretch));
    concertina(fx, at, sides, axis, q.glass, k);
    // hee, haw: it wheezes where it lands
    for (i, &h) in HOPS.iter().enumerate().skip(1) {
        let since = s.since(h);
        let u = seg(since, 0.0, 0.42);
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let p = stops[i];
        for side in [-1.0, 1.0] {
            let q = (p.0 + side * (1.35 + 1.1 * eo(u)), p.1 + 0.62);
            fx.puff(up(q, MID + 0.3), 0.5, WHITE, u, s.seed + 7 * i as u64);
        }
        let q = (p.0 - 0.9 * d + 0.35 * sin(6.0 * u), p.1 - 1.5 - 1.3 * eo(u));
        let tall = if i % 2 == 0 { 0.62 } else { 0.8 };
        fx.note(
            up(q, MID + 1.0),
            tall * (1.0 - ei(u)),
            PEARL,
            if i % 2 == 0 { 0.3 } else { -0.3 },
        );
        fx.dust((p.0, p.1 + 0.9), 1.3, u, s.seed + i as u64);
    }
    // round again: what is left of its pleats flies off, and one button rolls away
    let since = s.since(ROUND);
    if since >= 0.0 {
        fx.scraps(up(c, MID + 0.6), since, 0.55, 9, 5.5, PLEAT, s.seed + 50);
        fx.scraps(up(c, MID + 0.6), since, 0.5, 5, 5.0, PEARL, s.seed + 60);
        button(fx, s, (c.0 - 0.9 * d, c.1 + 1.2), -d, ROUND, 2.4, 1.0);
    }
}

/// What it leaves: where the shut accordion was set down at the enemy's feet, the print of its keys.
fn set_down(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let c = s
        .blows
        .first()
        .filter(|q| q.slot == 0)
        .map_or_else(|| struck(shot), |q| q.at);
    let c = (c.0, c.1 + 2.75);
    if !fx.seen(c, 3.5) {
        return;
    }
    let (w, th) = END;
    fx.press(
        &[
            (c.0 - w, c.1 - th + 0.3),
            (c.0 - w + 0.32, c.1 - th),
            (c.0 + w - 0.32, c.1 - th),
            (c.0 + w, c.1 - th + 0.3),
            (c.0 + w, c.1 + th - 0.3),
            (c.0 + w - 0.32, c.1 + th),
            (c.0 - w + 0.32, c.1 + th),
            (c.0 - w, c.1 + th - 0.3),
        ],
        0.5,
    );
    let mut pen = fx.stain();
    for i in 0..10 {
        let x = lerp(0.35 - w, w - 0.35, f64::from(i) / 9.0);
        for side in [-1.0, 1.0] {
            pen.line(
                (c.0 + x, c.1 + 0.1 * side),
                (c.0 + x, c.1 + 0.55 * side),
                0.13,
                PEARL_LO,
                0.4,
            );
        }
    }
}

/// The enemy in the open accordion: it looks up, it looks down, and holds still. Its ends' inner edges are `edge` from its
/// middle.
fn stands_in_it(fx: &mut Fx, s: &Strike, ball: usize, edge: f64) {
    let look = eio(s.on(-1.95, -1.7)) - 2.0 * eio(s.on(-1.5, -1.25)) + eio(s.on(-1.0, -0.8));
    let start = fade(s.since(-3.0), 0.2) + 0.7 * fade(s.since(-2.05), 0.25);
    let pressed = if s.b > -0.5 { (edge - 1.0).clamp(-0.5, 0.0) } else { 0.0 };
    let fear = s.on(-0.9, -0.4) * (1.0 - s.on(-0.2, 0.0));
    fx.pose(
        ball,
        Pose {
            off: (0.035 * fear * sin(70.0 * s.t), -0.2 * look - 0.3 * bump(start.min(1.0))),
            squash: if pressed < 0.0 { pressed } else { -0.08 * fear },
            way: PI / 2.0,
            roll: -20.0 * look * s.dir(),
            ..Pose::REST
        },
    );
}

/// A gold button that falls off at `p` on the beat `from`, rolls `far` balls to the side `side`, and falls over.
fn button(fx: &mut Fx, s: &Strike, p: P, side: f64, from: f64, far: f64, k: f64) {
    let u = s.on(from, from + 0.75);
    if u <= 0.0 {
        return;
    }
    let falls = s.on(from + 0.75, from + 1.0);
    let q = (p.0 + side * far * eo(u), p.1 - 0.7 * bump(seg(u, 0.0, 0.35)));
    // on its edge it is seen as a disc that rolls; lying, as a flat one
    let place = Place::facing(up(q, LOW), side * far * eo(u) / 0.4).scaled(k, k);
    let mut t = Tool::new(place);
    let flat = 1.0 - 0.45 * eo(falls);
    if falls > 0.0 {
        t = Tool::new(Place::facing(up((q.0, q.1 + 0.18 * eo(falls)), LOW), 0.0).scaled(k, k * flat));
    }
    t.dot((0.0, 0.0), 0.42, GOLD)
        .oval((0.0, 0.0), 0.25, 0.25, hex(0xffe9a0))
        .flat();
    for (x, y) in [(-0.1, 0.1), (0.1, 0.1), (-0.1, -0.1), (0.1, -0.1)] {
        t.dot((x, y), 0.055, PEARL_LO).flat();
    }
    fx.tool(t);
}

/// What a ball with a dome wears: the ruff; and what whoever hits it gets.
fn ruffed(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Shield {
        return;
    }
    let Some(e) = w.ended else {
        ruff(fx, w.at, ruff_wide(w.b), 0.0, |_| 1.0);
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
        ruff(fx, w.at, 1.95 * (1.0 - gone), 1.4 * gone, long);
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
