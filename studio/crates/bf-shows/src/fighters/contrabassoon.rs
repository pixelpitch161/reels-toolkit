//! CONTRABASSOON's show ([`Show`]): its four attacks as Bar Fight's page draws them. In Boxing it is the worst plumber in
//! the world: every job it does makes it worse, and it is proud of every one. Here it brings the same pipe wrench, as
//! big as itself, and the same rubber duck, which turns up wherever there is water and is never in a hurry.
//!
//! - Ordinary, Lefty loosey (straight, plain hit): the wrench clamps the enemy like a nut; creak, creak, it comes up on
//!   its thread; a glint, as on anything that is as good as new; and then, by turns: the water main under it blows it into
//!   the air, the duck too, which lands on its head; or a manhole beside it opens, which nobody had touched, and the
//!   alligator that lives down there has it between its teeth (it had swallowed the duck); or it was wound up too far, and
//!   wrench and enemy take off as a helicopter.
//! - LV2, FISHBOWL (freeze): silver pipe lays itself over the page, elbow by elbow, up to a giant tap over the enemy.
//!   Drip, drip, nothing, and then all of it. A goldfish plops in: the ball is its bowl till it has missed its turn, and
//!   the duck sits on top and watches it.
//! - LV3, THERE’S YOUR PROBLEM (2 shots): a folded pipe falls round the enemy, bang, bang, bang: silver bends, and glass
//!   between them. The wrench putts it in at one end, one sees it run, round and back and round, and stick behind the duck
//!   that looks out at the other end. The pipe swells. Out comes: the duck. Then the enemy.
//! - LOW, ROYAL FLUSH (every ball): it pulls a chain, and the enemy's half of the page is a toilet. Round and round they
//!   go and down the drain, glug, glug, till only the duck is left; and then they fall out of the sky.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2,
    seg, sin,
};
use bf_picture::page::strike::{
    Act, Col, Fx, HIGH, Hit, HitKind, INK, LOW, MID, On, P3, Place, Pose, Show, Strike, Tool, WHITE, Wear, Worn, hex,
    mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(lefty_loosey).hit(BURST),
    lv2: Act::new(fishbowl).marks(puddle).hit(POURED),
    lv3: Act::new(your_problem).marks(leaked).hit(KNOCK),
    low: Act::new(royal_flush).marks(plughole).hit(DROPPED),
    wears: Some(bowl),
};

/// It is water that hits: the crown of it is the star.
const BURST: Hit = Hit {
    star: 0.0,
    light: 0.6,
    dust: 0.0,
    ..Hit::FULL
};
const POURED: Hit = Hit {
    star: 0.0,
    light: 0.5,
    dust: 0.0,
    ..Hit::FULL
};
/// Steel on glass, and then a cork out of a bottle.
const KNOCK: Hit = Hit {
    star: 0.75,
    dust: 0.5,
    ..Hit::FULL
};
const DROPPED: Hit = Hit {
    star: 0.0,
    light: 0.7,
    dust: 0.0,
    ..Hit::FULL
};

/// Steel, oxblood enamel, a brass nut; water and its foam; china; the duck and the fish: as in Boxing.
const STEEL: Col = hex(0xa9b4c1);
const STEEL_LO: Col = hex(0x5d6779);
const STEEL_HI: Col = hex(0xe8eef3);
const RED: Col = hex(0xb32a38);
const RED_LO: Col = hex(0x6f1420);
const NUT: Col = hex(0xc98f45);
const WATER: Col = hex(0x2a9fd6);
const WATER_LO: Col = hex(0x14619c);
const WATER_HI: Col = hex(0x93dff5);
const FOAM: Col = hex(0xf2fbff);
const CHINA: Col = hex(0xeef0ee);
const CHINA_LO: Col = hex(0xa9b4c8);
const DUCK: Col = hex(0xffce26);
const DUCK_LO: Col = hex(0xdb9417);
const BILL: Col = hex(0xf0641c);
const FISH: Col = hex(0xff861c);
const FISH_LO: Col = hex(0xcf4d10);

// ---- the plumber's things

/// Its pipe wrench, an F of steel on a red handle: the heel jaw at the handle's end, the hook jaw that slides on its shank.
struct Wrench {
    /// The middle of the ball in its mouth, and how high it is.
    at: P3,
    /// The way from its handle to its jaws.
    way: f64,
    /// Which side of it the shank runs on: 1 its left as it looks, -1 its right.
    side: f64,
    /// How much farther its jaws are open than a ball needs, balls: -1.7 is shut.
    open: f64,
    k: f64,
}

impl Wrench {
    fn draw(&self, fx: &mut Fx) {
        if self.k < 0.04 {
            return;
        }
        let mut t = Tool::new(Place::facing(self.at, self.way).scaled(self.k, self.k * self.side));
        let x = 1.0 + self.open;
        // the shank with its rack, and the hook at its end
        t.slab(&[(-3.1, 1.22), (x + 0.3, 1.22), (x + 0.3, 1.82), (-3.1, 1.82)], STEEL)
            .metal();
        for i in 0..5 {
            let r = -3.0 + 0.26 * f64::from(i);
            t.bar(r, 1.24, r + 0.11, 1.52, STEEL_LO).flat();
        }
        t.slab(
            &[
                (x, 1.25),
                (x, -1.2),
                (x + 0.3, -1.62),
                (x + 0.72, -1.55),
                (x + 1.02, -0.9),
                (x + 1.12, 0.8),
                (x + 0.86, 1.62),
                (x + 0.4, 1.95),
                (x - 0.15, 1.95),
            ],
            STEEL,
        )
        .metal();
        // the handle: enamel, a groove down its middle, a hole at its end to hang it up by
        t.taper(&[(-1.8, 0.35), (-3.4, 0.3), (-6.7, 0.1)], 0.5, 0.4, RED);
        t.taper(&[(-2.9, 0.28), (-5.7, 0.13)], 0.18, 0.15, RED_LO).flat();
        t.oval((-6.6, 0.1), 0.2, 0.17, INK).flat();
        // the heel jaw goes round the shank, and the wheel that sets it sits behind
        t.slab(
            &[
                (-1.0, 1.1),
                (-1.0, -1.2),
                (-1.32, -1.5),
                (-1.85, -1.0),
                (-2.3, -0.2),
                (-2.35, 1.0),
                (-2.2, 2.1),
                (-1.1, 2.1),
            ],
            STEEL,
        )
        .metal();
        t.bar(-3.02, 0.95, -2.42, 2.14, STEEL_LO);
        for i in 0..3 {
            let y = 1.18 + 0.32 * f64::from(i);
            t.bar(-3.0, y, -2.44, y + 0.1, STEEL_HI).flat();
        }
        for i in 0..5 {
            let y = -1.12 + 0.44 * f64::from(i);
            t.slab(&[(-1.04, y), (-0.85, y + 0.2), (-1.04, y + 0.4)], STEEL_HI);
            t.slab(&[(x + 0.04, y), (x - 0.15, y + 0.2), (x + 0.04, y + 0.4)], STEEL_HI);
        }
        fx.tool(t);
    }
}

/// Good as new, it thinks: a glint at `at`, `r` balls long, `age` seconds old.
fn glint(fx: &mut Fx, at: P, r: f64, age: f64) {
    let u = seg(age, 0.0, 0.42);
    if age < 0.0 || u >= 1.0 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, HIGH), 0.5 * u - 0.2));
    for (c, k, turn) in [((0.0, 0.0), 1.0, 0.0), ((0.62 * r, 0.6 * r), 0.42, 0.2)] {
        let long = r * k * bump(seg(u, 0.0, 0.9)).sqrt();
        let pts: Vec<P> = (0..8)
            .map(|i| {
                let l = if i % 2 == 0 { long } else { 0.17 * long };
                polar(c, turn + TAU * f64::from(i) / 8.0, l)
            })
            .collect();
        t.slab(&pts, WHITE).flat();
    }
    fx.tool(t);
}

/// The rubber duck, the middle of its waterline at `at`, looking right where `dir` is 1, tipped by `tilt`.
fn duck(fx: &mut Fx, at: P3, dir: f64, tilt: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, tilt * dir).scaled(k * dir, k));
    duck_in(&mut t);
    fx.tool(t);
}

fn duck_in(t: &mut Tool) {
    t.slab(
        &[
            (-1.3, 0.62),
            (-1.12, 0.08),
            (-0.82, -0.32),
            (-0.25, -0.52),
            (0.42, -0.5),
            (0.86, -0.24),
            (1.0, 0.14),
            (0.82, 0.5),
            (0.2, 0.42),
            (-0.35, 0.3),
            (-0.85, 0.42),
        ],
        DUCK,
    );
    t.slab(&[(0.95, 1.06), (1.5, 0.92), (1.56, 0.72), (0.95, 0.6)], BILL);
    t.dot((0.46, 0.92), 0.58, DUCK);
    t.oval((-0.18, -0.02), 0.46, 0.25, DUCK_LO).flat();
    t.dot((0.66, 1.06), 0.17, INK).flat();
    t.dot((0.71, 1.12), 0.07, WHITE).flat();
}

/// The goldfish, looking right, its middle at the tool's own `c`: `k` its size, `swim` where its tail is in its beat.
fn fish_in(t: &mut Tool, c: P, dir: f64, k: f64, swim: f64) {
    let q = |x: f64, y: f64| (c.0 + k * dir * x, c.1 + k * y);
    let s = 0.16 * sin(swim);
    t.slab(
        &[q(-0.4, 0.02), q(-0.98, 0.42 + s), q(-0.8, s), q(-1.0, -0.4 + s)],
        FISH_LO,
    );
    t.slab(&[q(-0.2, 0.26), q(0.0, 0.58), q(0.28, 0.24)], FISH_LO);
    let body: Vec<P> = (0..16)
        .map(|i| {
            let a = TAU * f64::from(i) / 16.0;
            q(0.6 * cos(a), 0.36 * sin(a))
        })
        .collect();
    t.slab(&body, FISH);
    t.dot(q(0.32, 0.1), 0.13 * k, WHITE).flat();
    t.dot(q(0.36, 0.1), 0.075 * k, INK).flat();
}

/// Water running along `pts` with foam on it that runs too, `r` thick at its start and `r1` at its end.
fn jet(fx: &mut Fx, h: f64, pts: &[P], r: f64, r1: f64, t: f64) {
    if pts.len() < 2 || r < 0.05 {
        return;
    }
    let n = pts.len() - 1;
    let line: Vec<(P, f64)> = pts
        .iter()
        .enumerate()
        .map(|(i, &p)| (p, lerp(r, r1, i as f64 / n as f64)))
        .collect();
    fx.pipe(h, &line, WATER, 0.0);
    let mut f = Tool::new(Place::page(h));
    for i in 0..4 {
        let u = (f64::from(i) / 4.0 + 2.4 * t).fract();
        let (p, a) = along_path(pts, 0.06 + 0.88 * u);
        let side = if i % 2 == 0 { 0.32 } else { -0.3 };
        let w = lerp(r, r1, u);
        f.taper(
            &[off(p, a, -0.24, side * w), off(p, a, 0.24, side * w)],
            0.2 * w,
            0.2 * w,
            FOAM,
        )
        .flat();
    }
    fx.tool(f);
}

/// Water standing up out of the page at `c`, seen from right above: jets falling outward all round as far as `r`, and a
/// boil of foam in the middle.
fn fountain(fx: &mut Fx, c: P, r: f64, t: f64, seed: u64) {
    if r < 0.4 {
        return;
    }
    const N: u64 = 9;
    for i in 0..N {
        let a = TAU * (i as f64 + 0.5 * rnd(seed, i)) / N as f64;
        let long = r * (0.86 + 0.2 * rnd(seed, 20 + i) + 0.09 * sin(17.0 * t + 2.3 * i as f64));
        let pts: Vec<(P, f64)> = (0..=6)
            .map(|j| f64::from(j) / 6.0)
            .map(|u| {
                (
                    polar(c, a + 0.16 * u, long * u),
                    lerp(0.42, 0.17, u) * (r / 2.4).min(1.0),
                )
            })
            .collect();
        fx.pipe(LOW, &pts, WATER, 0.3);
        let mut d = Tool::new(Place::page(LOW));
        let u = (1.7 * t + rnd(seed, 40 + i)).fract();
        d.dot(polar(c, a + 0.16, long * (1.02 + 0.3 * u)), 0.2 * (1.0 - u), WATER_HI);
        fx.tool(d);
    }
    let mut b = Tool::new(Place::page(LOW + 0.1));
    for i in 0..8u64 {
        let a = TAU * i as f64 / 8.0 + 0.4 * t;
        let boil = 0.44 + 0.1 * sin(23.0 * t + 1.7 * i as f64);
        b.dot(polar(c, a, 0.42 * r), boil * (r / 2.4).min(1.0), FOAM);
    }
    b.dot(c, 0.42 * r, FOAM).flat();
    fx.tool(b);
}

/// The open end of a water main in the page at `c`: a steel collar, the dark, water in it `high` (0 to 1).
fn main_pipe(fx: &mut Fx, c: P, k: f64, high: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::page(LOW - 0.35));
    t.oval(c, 1.5 * k, 1.5 * k, STEEL).metal();
    t.oval(c, 1.16 * k, 1.16 * k, hex(0x1a1420)).flat();
    t.oval(c, 1.0 * k * high, 1.0 * k * high, WATER_LO).flat();
    t.oval((c.0, c.1 - 0.1), 0.6 * k * high, 0.5 * k * high, WATER).flat();
    fx.tool(t);
}

// ---- Lefty loosey

/// How far each creak turns it, radians: to the left, that is anticlockwise.
const CREAK: f64 = 0.86;

fn lefty_loosey(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let d = s.dir();
    let kind = s.nth % 3;
    let struck = s.blows.first();
    let c = struck.map_or(touch, |b| b.at);
    let domed = shot.on == On::Dome;
    let (flies, high_up, whirls) = rotor(s, d);
    // what stands over the pipe: on a dome the jaws are open wider
    let wide = if domed { 1.0 } else { 0.0 };
    let grip = grips(s, c, way, d);
    // it turns to the left on the left side; the other side sees it in a mirror
    let turned = CREAK * (pop(s.on(-1.5, -1.24)) + pop(s.on(-1.0, -0.74)));
    let off_it = eio(s.on(-0.74, -0.52));
    // up beside its owner, its jaws clack twice, it leans back, and over it goes
    let stands = -PI / 2.0 + 0.16 * d;
    let to_go = ((grip + PI / 2.0) * d).rem_euclid(TAU) + TAU;
    let fly = s.on(-3.0, -2.0);
    let (at, h, roll, open);
    let mut size = 0.86 * (1.0 - s.on(1.0, 1.2));
    let home = (s.me.0 + 2.9 * d, s.me.1 - 2.2);
    if s.b < -2.0 {
        let clack = |b: f64| 1.0 - bump(s.on(b - 0.18, b + 0.1));
        let up_ = pop(s.on(-4.05, -3.72));
        let lean = 0.34 * eio(s.on(-3.36, -3.08)) * (1.0 - s.on(-3.0, -2.9));
        at = along((home.0, home.1 + 7.0 * (1.0 - up_)), c, eio(fly));
        h = MID + 0.4 + 3.4 * bump(fly);
        roll = stands - d * lean + d * (to_go) * eio(fly);
        open = -0.9 + 1.5 * clack(-3.6) * clack(-3.2) + (0.6 + wide - 0.3) * fly;
    } else if s.age <= 0.0 {
        roll = grip - d * turned;
        at = polar(c, roll + PI, 0.55 * off_it);
        h = MID + 0.4;
        open = wide + (0.8 - wide) * (1.0 - eo(s.on(-2.0, -1.93))) + 0.55 * off_it;
    } else {
        let from = grip - d * 2.0 * CREAK;
        if kind == 2 {
            // round and round it goes, up, and away without the ball
            let lost = ei(s.on(LETS_GO, 2.6));
            at = (c.0 + flies.0 - 9.0 * d * lost, c.1 + flies.1 - 7.0 * lost);
            h = MID + 0.6 + high_up + 4.0 * lost;
            roll = from + d * whirls;
            open = wide + 0.5 * eo(s.on(LETS_GO, LETS_GO + 0.1));
            size = lerp(0.86, 0.68, eo(s.on(0.0, 0.7))) * (1.0 - s.on(2.5, 2.6));
        } else {
            // it is kicked off, over and over, and out of the picture
            let start = polar(c, from + PI, 0.55);
            let flown = eo(s.on(0.0, 1.2));
            let out = if kind == 1 { 1.0 } else { -0.3 };
            at = along(start, polar(c, way + PI + out * d, 15.0), flown);
            h = MID + 0.4 + 2.4 * bump(s.on(0.0, 1.2));
            roll = from + d * 1.62 * PI * flown;
            open = 0.6 + 0.2 * ring(s.since(1.2), 4.0, 0.4);
        }
    }
    let shudder = if s.b > -1.5 && s.b < -0.74 {
        0.035 * sin(90.0 * s.t)
    } else {
        0.0
    };
    // the pipe under it, and what already comes out at the edges
    let there = pop(s.on(-1.94, -1.7)) * (1.0 - ei(s.on(3.4, 3.85)));
    let gone = s.age > 0.0;
    if gone {
        main_pipe(fx, c, there, if kind == 0 { 1.0 } else { 0.35 });
    }
    if kind == 1 {
        manhole(fx, s, c);
    }
    let hush = 1.0 - eo(s.on(-0.6, -0.5));
    for i in 0..5u64 {
        let from = if i < 2 { -1.5 } else { -1.0 };
        let k = eo(s.on(from, from + 0.12)) * hush;
        if k > 0.05 && s.age <= 0.0 {
            let a = grip + 0.9 + 1.31 * i as f64 - d * turned;
            let long = (1.3 + 0.5 * rnd(s.seed, i)) * k * (1.0 + 0.1 * sin(40.0 * s.t + i as f64));
            let pts: Vec<P> = (0..=4)
                .map(|j| f64::from(j) / 4.0)
                .map(|u| {
                    let p = polar(c, a, 1.5 + long * u);
                    (p.0, p.1 + 0.5 * u * u)
                })
                .collect();
            let line: Vec<(P, f64)> = pts
                .iter()
                .enumerate()
                .map(|(j, &p)| (p, lerp(0.24, 0.13, j as f64 / 4.0)))
                .collect();
            fx.pipe(LOW - 0.2, &line, WATER, 0.4);
            let mut t = Tool::new(Place::page(LOW - 0.2));
            for j in 0..3u64 {
                let u = (2.6 * s.t + rnd(s.seed, 7 * i + j)).fract();
                let p = polar(c, a + 0.12 * rnd2(s.seed, i + 3 * j), 1.5 + long * (0.9 + 0.7 * u));
                t.dot((p.0, p.1 + 0.6 + 0.5 * u), 0.2 * (1.0 - 0.7 * u) * k, WATER_HI);
            }
            fx.tool(t);
        }
    }
    // the nut it stands in: it turns with the wrench, goes up with the ball, and comes down round its neck
    let nut_up = eo(s.on(0.0, 0.8)) * (1.0 - ei(s.on(1.1, 2.0)));
    let nut_turn = grip - d * turned + if gone { 9.0 * d * s.on(0.0, 2.0) } else { 0.0 };
    let settles = 0.22 * ring(s.since(2.0), 5.0, 0.5);
    let nut_k = there * (1.0 - 0.2 * nut_up) * (1.0 - ei(s.on(3.3, 3.6)));
    let nut_at = (c.0 + shudder + 3.0 * d * nut_up, c.1 - 2.4 * nut_up);
    // on its way it tumbles like a coin
    let tumble = 1.0 - 0.75 * (sin(PI * 3.0 * s.on(0.0, 2.0)) * nut_up.min(1.0)).abs();
    if nut_k > 0.05 && !domed {
        let flat = if s.b < 2.0 { tumble } else { 1.0 + settles };
        nut(fx, up(nut_at, LOW + 2.2 * nut_up), nut_turn, nut_k, flat, nut_up < 0.05);
    }
    Wrench {
        at: up((at.0 + shudder, at.1), h),
        way: roll,
        side: d,
        open,
        k: size,
    }
    .draw(fx);
    if kind == 2 && gone {
        blades(fx, s, up(at, h), roll, d, size);
    }
    if (-3.7..-1.8).contains(&s.b) {
        let near = s.since(-2.0);
        bite(fx, c, near, grip);
    }
    // the glint: as good as new
    if s.age < 0.0 && kind != 1 {
        glint(fx, off(c, grip - d * 2.0 * CREAK, 1.7, -1.6 * d), 2.0, s.since(-0.6));
    }
    // the ball turns with it, and up it comes on its thread
    let turned_by = (-d * turned).to_degrees();
    let clank = bump(s.on(-2.0, -1.7));
    if let Some(b) = struck.filter(|b| !(b.popped && b.landed())) {
        let on_it = Pose {
            off: (shudder, 0.0),
            lift: 0.5 * turned,
            roll: turned_by,
            squash: -0.16 * clank,
            way,
            ..Pose::REST
        };
        let pose = match kind {
            _ if !gone => on_it,
            0 => {
                // and then it rides on the water
                let rides = s.on(0.0, 0.3) * (1.0 - ei(s.on(1.1, 1.5)));
                Pose {
                    off: (0.2 * rides * sin(11.0 * s.t), 0.16 * rides * sin(13.0 * s.t + 1.0)),
                    lift: 4.2 * eo(s.on(0.0, 0.4)) * rides + 0.4 * rides * sin(9.0 * s.t),
                    roll: turned_by + 560.0 * d * eo(s.on(0.0, 1.7)),
                    squash: -0.24 * ring(s.since(1.5), 3.0, 0.45),
                    way: PI / 2.0,
                    ..Pose::REST
                }
            }
            1 => chewed(s, d, turned_by),
            _ => {
                // it is what the helicopter is about; and hangs there a moment longer than that does
                let lands = s.since(DOWN);
                Pose {
                    off: flies,
                    lift: high_up,
                    roll: turned_by + (d * whirls.min(TAU * WINDS * 0.86)).to_degrees(),
                    squash: -0.3 * fade(lands, 0.14) + 0.14 * bump(s.on(LETS_GO + 0.05, DOWN)),
                    way: PI / 2.0,
                    ..Pose::REST
                }
            }
        };
        fx.pose(b.ball, pose);
    }
    if s.age < 0.0 {
        if kind == 1 {
            gator(fx, s, c, domed, false);
        }
        return;
    }
    match kind {
        0 => {
            // POP
            let spent = 1.0 - eio(s.on(1.05, 1.6));
            fx.crown(
                up(c, LOW - 0.1),
                3.7,
                0.16 + 0.84 * seg(s.now, 0.0, 0.85),
                WATER,
                s.seed,
            );
            if s.age > 0.05 {
                fountain(fx, c, 2.7 * spent * eo(s.on(0.1, 0.5)), s.t, s.seed);
            }
            fx.splash(up(c, MID), None, s.age, 0.9, 12, 9.0, WATER, s.seed);
            fx.splash(up(c, LOW), None, s.since(1.5), 0.6, 9, 5.0, WATER, s.seed + 7);
            let dry = 1.0 - s.on(2.6, 4.2);
            fx.soak(c, 2.9 * eo(s.on(0.1, 0.9)), hex(0x8ec6dd), 0.75 * dry, s.seed);
            comes_down_last(fx, s, c);
        }
        1 => alligator(fx, s, c, domed, struck.is_none_or(|b| b.popped)),
        _ => {
            // the wind of it: dust in rings, and whatever lay about
            for i in 0..3 {
                fx.dust(
                    c,
                    4.6,
                    seg(s.b, 0.1 + 0.42 * f64::from(i), 0.9 + 0.42 * f64::from(i)),
                    s.seed + i as u64,
                );
            }
            fx.scraps(up(c, LOW), s.age, 1.1, 14, 7.0, hex(0xfff1cf), s.seed);
            fx.dust(c, 2.6, s.on(DOWN, DOWN + 0.7), s.seed + 5);
        }
    }
}

// ---- Lefty loosey, the third time: a helicopter

/// How many times round it goes, when it lets go of the ball, and when that is down again.
const WINDS: f64 = 7.0;
const LETS_GO: f64 = 1.3;
const DOWN: f64 = 1.85;

/// Where wrench and ball are as they fly: how far from their place, how high, and how far the wrench has gone round.
fn rotor(s: &Strike, d: f64) -> (P, f64, f64) {
    let up_ = eo(s.on(0.05, 0.8)) * (1.0 - ei(s.on(LETS_GO + 0.12, DOWN)));
    // (a round over the bare page on its owner's side, and back over its mat)
    let u = eio(s.on(0.1, DOWN));
    let round = TAU * u;
    let at = (-d * 1.9 * (1.0 - cos(round)), 1.5 * sin(round) - 0.7 * bump(u));
    (at, 6.0 * up_, TAU * WINDS * s.on(0.0, 2.2).sqrt() * eo(s.on(0.0, 0.5)))
}

/// What one sees of the wrench where it has just been: two more handles, thinner and thinner, and the air it cuts.
fn blades(fx: &mut Fx, s: &Strike, at: P3, way: f64, d: f64, k: f64) {
    let fast = eo(s.on(0.02, 0.2)) * (1.0 - s.on(2.3, 2.6));
    if fast < 0.05 || k < 0.05 {
        return;
    }
    let grows = 1.0 + 0.09 * (at.2 - MID);
    for (i, a) in [(1.0, 0.62), (2.0, 0.34)] {
        let mut t = Tool::new(Place::facing((at.0, at.1, at.2 - 0.1 * i), way - d * 0.62 * i).scaled(k, k));
        t.taper(&[(-2.2, 0.3), (-4.4, 0.2), (-6.7, 0.1)], 0.5, 0.42, RED)
            .glass(a * fast);
        fx.tool(t);
    }
    for (r, w, long) in [(6.0, 0.24, 1.9), (4.2, 0.16, 1.3)] {
        for turn in [0.0, PI] {
            let from = way + PI + turn;
            let (a0, a1) = (from - d * long, from - d * 0.12);
            fx.arc3(at, r * k * grows, a0.min(a1), a0.max(a1), w, FOAM, 0.95 * fast);
        }
    }
}

// ---- Lefty loosey, the second time: what lives down there

const GATOR: Col = hex(0x62c83a);
const GATOR_LO: Col = hex(0x2f8a3c);
const BELLY: Col = hex(0xeef0a4);
const GUMS: Col = hex(0xd8344a);

/// How far its jaws are open with a ball between them, radians each; when it chews, spits it out, and goes home.
const HOLDS: f64 = 0.33;
const CHEWS: [f64; 2] = [0.5, 1.0];
const SPITS: f64 = 1.5;
const GOES: f64 = 2.35;

/// Where the manhole is: beside the ball at `c`, on its owner's side, where nobody stands.
fn lair(s: &Strike, c: P) -> P {
    let d = s.dir();
    let mut best = (f64::MIN, c);
    for (i, y) in [2.0, 1.2, 2.8, -1.6].into_iter().enumerate() {
        let p = (c.0 - 4.1 * d, c.1 + y);
        let near = (s.foes.iter().chain(&s.mates))
            .map(|b| dist(b.at, p))
            .fold(2.6, f64::min);
        let edge = (p.1 - 1.5).min(s.page.1 - 1.5 - p.1).min(0.0);
        let good = near + 3.0 * edge - 0.2 * i as f64;
        if good > best.0 {
            best = (good, p);
        }
    }
    best.1
}

/// The manhole beside the ball at `c`: its lid jumps at every creak, and somebody looks out; then it is blown off, and comes back
/// when that somebody has gone home, with the duck on it.
fn manhole(fx: &mut Fx, s: &Strike, c: P) {
    let p = lair(s, c);
    let d = s.dir();
    let k = pop(s.on(-2.4, -2.1)) * (1.0 - ei(s.on(3.4, 3.8)));
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::page(LOW - 0.35));
    t.dot(p, 1.62 * k, STEEL).metal();
    t.dot(p, 1.34 * k, hex(0x1c1026)).flat();
    let jumps: f64 = [-1.5, -1.0].iter().map(|&b| bump(s.on(b - 0.02, b + 0.42))).sum();
    if s.b < -0.3 {
        // who is there?
        for x in [-0.45, 0.45] {
            let q = (p.0 + x * k, p.1 + 0.62 * k);
            t.dot(q, 0.34 * k * jumps.min(1.0), hex(0xfff06a)).flat();
            t.dot((q.0 + 0.08 * d, q.1), 0.15 * k * jumps.min(1.0), INK).flat();
        }
    }
    fx.tool(t);
    let off_ = s.on(-0.42, 0.5);
    let back = s.on(2.75, 3.0);
    if off_ >= 1.0 && back <= 0.0 {
        return;
    }
    let (at, h, turn, flat) = if back > 0.0 {
        ((p.0, p.1), LOW + 3.0 * (1.0 - ei(back)), 0.0, 1.0)
    } else {
        let far = 11.0 * eo(off_);
        (
            (p.0 - 0.75 * d * far, p.1 - 0.8 * jumps + 0.6 * far),
            LOW - 0.2 + 0.7 * jumps + 5.0 * bump(off_),
            0.16 * jumps * sin(60.0 * s.t) + 5.0 * off_,
            1.0 - 0.22 * jumps - 0.7 * (sin(9.0 * off_)).abs(),
        )
    };
    lid(fx, up(at, h), turn, k, flat.max(0.2));
}

/// A manhole's lid: cast iron, a wheel pressed into it.
fn lid(fx: &mut Fx, at: P3, turn: f64, k: f64, flat: f64) {
    let mut t = Tool::new(Place::facing(at, turn).scaled(k, k * flat));
    t.dot((0.0, 0.0), 1.42, STEEL).metal();
    t.dot((0.0, 0.0), 1.12, STEEL_LO).flat();
    for i in 0..3 {
        let a = f64::from(i) * PI / 3.0;
        t.rod(
            polar((0.0, 0.0), a, 1.0),
            polar((0.0, 0.0), a + PI, 1.0),
            0.13,
            STEEL_HI,
        )
        .flat();
    }
    t.dot((0.0, 0.0), 0.36, STEEL).metal();
    fx.tool(t);
}

/// How the ball fares between its teeth.
fn chewed(s: &Strike, d: f64, turned: f64) -> Pose {
    let held = 1.0 - eo(s.on(SPITS, SPITS + 0.35));
    let bites: f64 = CHEWS.iter().map(|&b| fade(s.since(b), 0.16)).sum();
    let back = s.since(SPITS + 0.35);
    let (o, tip) = heaves(s, d);
    Pose {
        off: (o.0 * held, o.1 * held - 0.9 * bump(s.on(SPITS, SPITS + 0.35))),
        lift: 0.9 * held,
        roll: turned * held - d * tip.to_degrees() * held,
        squash: -0.24 * (bites + fade(s.age, 0.12)).min(1.0) - 0.2 * fade(back, 0.16),
        way: PI / 2.0,
        ..Pose::REST
    }
}

/// How its head heaves with the ball in its mouth: how far it has lifted it, and how far it is tipped up.
fn heaves(s: &Strike, d: f64) -> (P, f64) {
    let up_ = eo(s.on(0.02, 0.35)) * (1.0 - eio(s.on(SPITS + 0.35, GOES)));
    let shakes = up_ * (1.0 - s.on(1.1, 1.4)) * sin(TAU * 1.0 * s.b);
    ((-0.25 * d * up_ + 0.3 * shakes, -0.75 * up_), 0.1 * up_ + 0.16 * shakes)
}

/// The alligator: up out of the manhole with its mouth open, CHOMP on the one, two bites more; it spits the ball out (or has
/// swallowed one that is `gone`); there is a rubber duck on its tongue; and it goes home.
fn alligator(fx: &mut Fx, s: &Strike, c: P, domed: bool, gone: bool) {
    gator(fx, s, c, domed, gone);
    if s.age < 0.35 {
        // the bite: its teeth in the air
        fx.star(up(c, LOW), 2.5, FOAM, s.now, s.seed);
    }
    let d = s.dir();
    if !gone {
        fx.splash(
            up((c.0 - 0.6 * d, c.1 - 0.4), MID + 0.6),
            None,
            s.since(SPITS),
            0.6,
            10,
            6.0,
            WATER_HI,
            s.seed + 3,
        );
    }
}

/// It, at any time of the turn.
fn gator(fx: &mut Fx, s: &Strike, c: P, domed: bool, gone: bool) {
    let d = s.dir();
    let hole = lair(s, c);
    let rises = eo(s.on(-0.46, -0.2));
    let sinks = ei(s.on(GOES, GOES + 0.4));
    let there = rises * (1.0 - sinks);
    if there < 0.03 {
        return;
    }
    let lunge = ei(seg(s.b, -0.2, 0.0));
    let (o, tip) = heaves(s, d);
    let far = 2.45 + if domed { 0.9 } else { 0.0 };
    // the hinge of its jaws: down in the hole, up behind it, and on the ball
    let ready = (hole.0 + 0.7 * d, hole.1 - 3.1);
    let bites = (c.0 - far * d + o.0, c.1 + 0.1 + o.1);
    let looks = eio(s.on(SPITS + 0.4, SPITS + 0.75));
    let bites = along(bites, (hole.0 + 0.9 * d, hole.1 - 2.6), 0.75 * looks);
    let at = along(along(hole, ready, rises), bites, lunge);
    let at = along(at, (hole.0, hole.1 + 0.4), sinks);
    // its jaws: agape, shut on it, chewing, agape
    let chew: f64 = CHEWS.iter().map(|&b| 0.26 * bump(s.on(b - 0.3, b))).sum();
    let shut = if gone && s.age > 0.0 {
        lerp(HOLDS, 0.04, eo(s.on(0.02, 0.15))) + 0.4 * chew
    } else {
        HOLDS + chew
    };
    let spits = eo(s.on(SPITS - 0.1, SPITS + 0.05)) * (1.0 - eio(s.on(GOES - 0.25, GOES)));
    let agape = lerp(lerp(0.75, shut, lunge), 0.62, spits);
    let tip = tip + 0.35 * rises * (1.0 - lunge) + 0.12 * looks;
    // its neck, out of the hole
    let back = (at.0 - 0.45 * d, at.1 + 0.15);
    let bow = (0.5 * (hole.0 + back.0) - 0.9 * d, 0.55 * hole.1 + 0.45 * back.1);
    let neck: Vec<P> = (0..=10)
        .map(|i| f64::from(i) / 10.0)
        .map(|u| along(along(hole, bow, u), along(bow, back, u), u))
        .collect();
    let mut t = Tool::new(Place::page(MID + 0.3));
    let n = neck.len();
    for i in 1..n - 1 {
        // the ridge on its back
        let a = angle(neck[i - 1], neck[i + 1]);
        let q = |x: f64, y: f64| off(neck[i], a, x, -y * d);
        t.slab(&[q(-0.3, 0.7), q(0.0, 1.22), q(0.34, 0.7)], GATOR_LO);
    }
    let gulp = if gone { s.on(0.5, 1.3) } else { 0.0 };
    let thick: Vec<(P, f64)> = neck
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            // (what it has swallowed goes down)
            let u = i as f64 / (n - 1) as f64;
            let lump = 0.5 * (1.0 - ((1.0 - gulp) - u).abs() * 4.0).max(0.0) * bump(gulp).sqrt();
            (p, lerp(0.98, 0.86, u) + lump)
        })
        .collect();
    fx.tool(t);
    fx.pipe(MID + 0.32, &thick, GATOR, 0.0);
    let mut b = Tool::new(Place::page(MID + 0.34));
    for i in 1..n - 1 {
        let a = angle(neck[i - 1], neck[i + 1]);
        let q = |x: f64, y: f64| off(neck[i], a, x, y * d);
        b.slab(&[q(-0.24, 0.2), q(0.18, 0.2), q(0.18, 0.78), q(-0.24, 0.78)], BELLY)
            .flat();
    }
    fx.tool(b);
    // the near rim of the hole over it
    let mut r = Tool::new(Place::page(MID + 0.36));
    let arc = |r: f64, i: i32| polar(hole, PI * f64::from(i) / 12.0, r);
    let half: Vec<P> = (0..=12)
        .map(|i| arc(1.62, i))
        .chain((0..=12).rev().map(|i| arc(1.3, i)))
        .collect();
    r.slab(&half, STEEL).metal();
    fx.tool(r);
    // its head
    let place = Place::facing(up(at, MID + 0.5), tip * d).scaled(d, 1.0);
    let turn = |p: P, a: f64| (p.0 * cos(a) - p.1 * sin(a), p.0 * sin(a) + p.1 * cos(a));
    let top = |x: f64, y: f64| turn((x, y), agape);
    let low = |x: f64, y: f64| turn((x, -y), -agape);
    let mut m = Tool::new(Place::facing(up(at, MID - 0.1), tip * d).scaled(d, 1.0));
    m.slab(
        &[
            (-0.4, 0.0),
            top(0.6, 0.12),
            top(2.5, 0.12),
            (1.3, 0.0),
            low(2.5, 0.12),
            low(0.6, 0.12),
        ],
        GUMS,
    )
    .flat();
    fx.tool(m);
    let duck_ = pop(s.on(SPITS + 0.3, SPITS + 0.55)) * (1.0 - sinks);
    if duck_ > 0.05 {
        // that is where it was
        let q = place.point(low(1.75, -0.35));
        duck(fx, up(q, MID + 0.45), d, tip + 0.1 * sin(9.0 * s.t), 0.78 * duck_);
    }
    let mut j = Tool::new(place);
    for i in 0..5 {
        // teeth first, so that the jaws hold them
        let x = 0.75 + 0.52 * f64::from(i);
        let long = if i % 2 == 0 { 0.46 } else { 0.34 };
        j.slab(&[top(x - 0.2, 0.1), top(x + 0.02, -long), top(x + 0.24, 0.1)], WHITE);
        j.slab(&[low(x - 0.05, 0.1), low(x + 0.17, -long), low(x + 0.39, 0.1)], WHITE);
    }
    j.slab(
        &[
            low(-0.7, -0.1),
            low(0.2, 0.02),
            low(3.0, 0.02),
            low(3.2, 0.2),
            low(2.9, 0.5),
            low(1.0, 0.72),
            low(-0.5, 0.75),
        ],
        BELLY,
    );
    j.slab(
        &[
            top(-0.9, -0.3),
            top(0.3, 0.02),
            top(3.15, 0.02),
            top(3.38, 0.24),
            top(3.3, 0.6),
            top(2.95, 0.74),
            top(2.6, 0.5),
            top(1.4, 0.56),
            top(0.95, 0.8),
            top(0.6, 1.24),
            top(0.1, 1.26),
            top(-0.4, 0.85),
            top(-0.95, 0.7),
        ],
        GATOR,
    );
    j.oval(top(3.05, 0.5), 0.13, 0.1, INK).flat();
    for x in [1.35, 1.85, 2.35] {
        j.dot(top(x, 0.3), 0.09, GATOR_LO).flat();
    }
    // a yellow eye; at the duck it looks down its own nose
    let eye = top(0.42, 0.9);
    j.dot(eye, 0.36, hex(0xfff06a)).flat();
    let looks_at = if looks > 0.5 { (0.16, -0.12) } else { (0.12, 0.0) };
    j.dot((eye.0 + looks_at.0, eye.1 + looks_at.1), 0.16, INK).flat();
    j.taper(&[top(-0.05, 1.18), top(0.85, 0.98)], 0.13, 0.1, GATOR_LO)
        .flat();
    fx.tool(j);
}

/// Which way its jaws look as it clamps: as near as can be straight from its owner, but so that its long handle lies
/// over nobody else, from the first creak to the bang.
fn grips(s: &Strike, c: P, way: f64, d: f64) -> f64 {
    let others = || {
        s.foes
            .iter()
            .chain(&s.mates)
            .map(|b| b.at)
            .filter(|&p| dist(p, c) > 1.2)
    };
    let mut best = (f64::MAX, way);
    for i in 0..24 {
        let by = TAU * f64::from(i) / 24.0;
        let mut cost = 0.3 * by.min(TAU - by);
        for (turned, weight) in [(0.0, 0.7), (1.0, 1.0), (2.0, 3.0)] {
            let handle = way + by - d * CREAK * turned + PI;
            for p in others() {
                let along = (p.0 - c.0) * cos(handle) + (p.1 - c.1) * sin(handle);
                let near = dist(p, polar(c, handle, along.clamp(1.5, 5.8)));
                cost += weight * (2.0 - near).max(0.0);
            }
        }
        if cost < best.0 {
            best = (cost, way + by);
        }
    }
    best.1
}

/// The duck was in the pipe, too: it comes down last, on the head of the ball at `c`, and stays a while.
fn comes_down_last(fx: &mut Fx, s: &Strike, c: P) {
    let d = s.dir();
    let falls = s.on(0.05, 0.9) + s.on(1.2, 2.0);
    if falls <= 0.0 {
        return;
    }
    let lands = s.on(1.2, 2.0);
    let high = 5.5 * eo(s.on(0.05, 0.9)) * (1.0 - ei(lands));
    let p = along((c.0 - 2.4 * d, c.1 - 2.6), (c.0, c.1 - 1.2), eio(lands));
    let p = along(c, p, eo(s.on(0.05, 0.8)));
    let k = 0.9 * (1.0 - ei(s.on(3.45, 3.8))) * eo(s.on(0.05, 0.3));
    let nods = 0.1 * sin(5.0 * s.t) + 0.2 * ring(s.since(2.0), 4.0, 0.5);
    let spins = if lands < 1.0 { 9.0 * s.on(0.05, 2.0) } else { 0.0 };
    duck(fx, up(p, MID + 0.6 + high), d, spins + nods, k);
}

/// The nut the ball stands in: brass, six-sided, so that one sees it turn; `dark` is the thread in it, seen while it is on.
fn nut(fx: &mut Fx, at: P3, turn: f64, k: f64, flat: f64, dark: bool) {
    let mut t = Tool::new(Place::facing(at, turn).scaled(k, k * flat));
    if dark {
        t.oval((0.0, 0.0), 1.4, 1.4, hex(0x2a1c1a)).flat();
    }
    let six = |a: f64, r: f64| {
        // on the side of the six-sided one that `a` looks at
        let half = TAU / 12.0;
        r * cos(half) / cos((a + half).rem_euclid(2.0 * half) - half)
    };
    t.slab(
        &hoop(
            |a| polar((0.0, 0.0), a, six(a + half_side(), 2.02)),
            |a| polar((0.0, 0.0), a, 1.2),
        ),
        NUT,
    );
    t.slab(
        &hoop(
            |a| polar((0.0, 0.0), a, six(a + half_side(), 1.74)),
            |a| polar((0.0, 0.0), a, 1.42),
        ),
        mix(NUT, WHITE, 0.34),
    )
    .flat();
    fx.tool(t);
}

/// So that a corner of the nut is where its turn points.
const fn half_side() -> f64 {
    TAU / 12.0
}

/// A ring as one piece: its outer edge and its inner one, by angle.
fn hoop(outer: impl Fn(f64) -> P, inner: impl Fn(f64) -> P) -> Vec<P> {
    const N: i32 = 36;
    let a = |i: i32| TAU * f64::from(i) / f64::from(N);
    (0..=N)
        .map(|i| outer(a(i)))
        .chain((0..=N).rev().map(|i| inner(a(i))))
        .collect()
}

/// Something has bitten: three short strokes fanned out on either side of the ball at `c`.
fn bite(fx: &mut Fx, c: P, age: f64, way: f64) {
    let a = fade(age, 0.4);
    if a <= 0.0 {
        return;
    }
    let mut pen = fx.paper();
    for i in 0..6 {
        let side = if i < 3 { 1.0 } else { -1.0 };
        let an = way + side * (PI / 2.0 + 0.45 * (f64::from(i % 3) - 1.0));
        let r = 2.4 + 0.5 * eo(seg(age, 0.0, 0.12));
        pen.line(polar(c, an, r), polar(c, an, r + 0.8), 0.2, INK, 0.9 * a);
    }
}

// ---- FISHBOWL

/// How high over the ball the tap's mouth is, and its crook's back: under the bar with the names and the special's.
const MOUTH: f64 = 2.15;
const CROOK: f64 = 3.95;

/// The way of the pipe from the shooter to the tap's mouth over the ball at `c`: straight on, up, across, and down.
fn plumbing(s: &Strike, c: P) -> Vec<P> {
    let d = s.dir();
    let x = c.0 - 3.3 * d;
    let from = (s.me.0 + 1.15 * d, s.me.1);
    let top = c.1 - CROOK;
    let mut pts = vec![from];
    let mut bend = |p: P, q: P, r: P| {
        // round the corner `q` on the way from `p` to `r`
        let l = 0.8_f64.min(0.45 * dist(p, q)).min(0.45 * dist(q, r));
        let (a, b) = (
            along(q, p, l / dist(p, q).max(0.01)),
            along(q, r, l / dist(q, r).max(0.01)),
        );
        for i in 0..=5 {
            let u = f64::from(i) / 5.0;
            pts.push(along(along(a, q, u), along(q, b, u), u));
        }
    };
    let end = (c.0, c.1 - MOUTH - 0.65);
    let corners = [from, (x, s.me.1), (x, top), (c.0, top), end];
    for w in corners.windows(3) {
        if dist(w[0], w[1]) > 0.3 && dist(w[1], w[2]) > 0.3 {
            bend(w[0], w[1], w[2]);
        }
    }
    pts.push(end);
    pts
}

fn length(pts: &[P]) -> f64 {
    pts.windows(2).map(|w| dist(w[0], w[1])).sum()
}

fn fishbowl(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    let d = s.dir();
    let c = s.blows.first().map_or(s.spot(), |b| b.at);
    let way = plumbing(s, c);
    let all = length(&way);
    // it lays itself in three pushes, and goes home the same way
    let laid = 0.34 * eo(s.on(-3.95, -3.5)) + 0.33 * eo(s.on(-3.45, -3.0)) + 0.33 * eo(s.on(-2.95, -2.35));
    let there = laid * (1.0 - eio(s.on(2.75, 3.7)));
    let gurgles = eio(s.on(-1.0, -0.6)) * (1.0 - s.on(0.0, 0.2));
    // the water comes: one sees it come
    let lump = lerp(0.25, 1.02, ei(s.on(-1.0, 0.0)));
    let steps = (all / 0.3).ceil().max(2.0) as usize;
    let shake = |l: f64| 0.05 * gurgles * sin(70.0 * s.t + 0.5 * l);
    let pts: Vec<(P, f64)> = (0..=steps)
        .map(|i| i as f64 / steps as f64)
        .filter(|&u| u <= there + 1e-9)
        .map(|u| {
            let (p, a) = along_path(&way, u);
            let near = 1.0 - ((u - lump).abs() * all / 1.8).min(1.0);
            let fat = 0.62 * eio(near) * gurgles;
            let thick = lerp(0.46, 0.62, seg(u * all, all - 8.0, all - 6.0));
            (off(p, a, 0.0, shake(u * all)), thick + fat)
        })
        .collect();
    if pts.len() > 1 {
        fx.pipe(LOW + 0.3, &pts, STEEL, 0.32);
        // flanges with a red band, a couple at every elbow
        let mut t = Tool::new(Place::page(LOW + 0.35));
        for (i, l) in [1.2, 0.32 * all, 0.62 * all, all - 6.4].into_iter().enumerate() {
            if l / all > there {
                continue;
            }
            let (p, a) = along_path(&way, l / all);
            let w = if i > 2 { 0.92 } else { 0.7 };
            let k = pop(s.on(-3.9 + 0.35 * i as f64, -3.7 + 0.35 * i as f64));
            let side = |x: f64, y: f64| off(p, a, x, y * k);
            let col = if i == 1 || i == 3 { RED } else { STEEL_HI };
            t.slab(&[side(-0.2, -w), side(0.2, -w), side(0.2, w), side(-0.2, w)], col);
        }
        fx.tool(t);
    }
    // the tap's red wheel, on a short axle beside the spout: it squeaks round on the beats
    let up_ = pop(s.on(-2.6, -2.2)) * (1.0 - ei(s.on(2.5, 2.8)));
    let turns = pop(s.on(-2.0, -1.75)) + pop(s.on(-1.5, -1.25)) + pop(s.on(-1.0, -0.75)) - 3.0 * eio(s.on(1.6, 2.1));
    if up_ > 0.05 {
        let y = c.1 - 0.5 * (MOUTH + CROOK) + 0.35;
        let mut t = Tool::new(Place::page(LOW + 0.32));
        t.taper(&[(c.0, y), (c.0 + 1.95 * d * up_, y)], 0.27, 0.27, STEEL_LO);
        fx.tool(t);
        let at = (c.0 + 1.95 * d * up_ + shake(2.0), y);
        wheel(fx, up(at, LOW + 0.45), 0.3 + d * PI / 3.0 * turns, 1.25 * up_);
    }
    // drip, drip: each lets go on its squeak
    let mouth = (c.0, c.1 - MOUTH);
    let rim = (c.0, c.1 - 0.85);
    let tap = pop(s.on(-2.5, -2.25)) * if there * all < all - 0.3 { 0.0 } else { 1.0 };
    for b in [-2.0, -1.5, 2.4] {
        let hangs = s.on(b - 0.3, b);
        let falls = s.since(b) / 0.16;
        if hangs > 0.0 && falls < 1.0 {
            let y = lerp(mouth.1 + 0.15, rim.1, ei(falls.max(0.0)));
            drop(fx, (c.0, y), 0.34 * eo(hangs));
        }
        let hit = s.since(b) - 0.16;
        fx.splash(up(rim, MID + 0.3), None, hit, 0.35, 5, 3.4, WATER, s.seed + 5);
    }
    // and then all of it
    let pours = if s.age >= 0.0 { 1.0 - eio(s.on(1.0, 1.5)) } else { 0.0 };
    if pours > 0.03 {
        column(fx, mouth, rim, 0.72 * pours * (1.0 - 0.3 * s.on(0.4, 1.0)), s.t);
    }
    if s.age >= 0.0 {
        fx.crown(up(c, LOW - 0.1), 3.6, 0.16 + 0.84 * seg(s.now, 0.0, 0.8), WATER, s.seed);
        fx.splash(up(c, MID), None, s.age, 0.9, 12, 8.0, WATER, s.seed);
    }
    // the spout goes over the water that comes out of it
    if tap > 0.05 {
        let mut t = Tool::new(Place::page(MID + 0.55));
        let k = tap;
        t.slab(
            &[
                (mouth.0 - 0.7 * k, mouth.1 - 0.75),
                (mouth.0 + 0.7 * k, mouth.1 - 0.75),
                (mouth.0 + 0.92 * k, mouth.1 - 0.3),
                (mouth.0 + 0.92 * k, mouth.1 + 0.08),
                (mouth.0 - 0.92 * k, mouth.1 + 0.08),
                (mouth.0 - 0.92 * k, mouth.1 - 0.3),
            ],
            STEEL_HI,
        );
        t.bar(
            mouth.0 - 0.9 * k,
            mouth.1 - 0.16,
            mouth.0 + 0.9 * k,
            mouth.1 + 0.02,
            STEEL,
        )
        .flat();
        fx.tool(t);
    }
    // the fish comes last, and after it the duck, that was in the way all the time
    let out = |b: f64| s.on(b - 0.32, b);
    if held(s) {
        let u = out(1.0);
        if u > 0.0 && u < 1.0 {
            let mut t = Tool::new(Place::facing(
                up((c.0, lerp(mouth.1 + 0.2, c.1, ei(u))), MID + 0.6),
                PI / 2.0,
            ));
            fish_in(&mut t, (0.0, 0.0), 1.0, 0.8, 30.0 * s.t);
            fx.tool(t);
        }
    }
    if let Some(b) = s.blows.first().filter(|b| !(b.popped && b.landed())) {
        // it looks up at every drip, and swells as it fills
        let look = bump(s.on(-2.0, -1.6)) + bump(s.on(-1.5, -1.1)) + s.on(-0.9, -0.5) * (1.0 - s.on(0.0, 0.05));
        let full = 0.1 * bump(s.on(0.3, 1.6));
        fx.pose(
            b.ball,
            Pose {
                off: (0.05 * sin(37.0 * s.t) * pours, 0.12 * look),
                size: 1.0 + full,
                squash: -0.1 * look.min(1.0) + 0.12 * ring(s.since(1.0), 4.0, 0.4),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
}

/// A round red wheel with five spokes, as on every big tap.
fn wheel(fx: &mut Fx, at: P3, turn: f64, r: f64) {
    let mut t = Tool::new(Place::facing(at, turn).scaled(r, r));
    for i in 0..5 {
        let a = TAU * f64::from(i) / 5.0;
        t.taper(
            &[polar((0.0, 0.0), a, 0.16), polar((0.0, 0.0), a, 0.84)],
            0.13,
            0.1,
            RED,
        );
    }
    t.slab(
        &hoop(|a| polar((0.0, 0.0), a, 1.0), |a| polar((0.0, 0.0), a, 0.74)),
        RED,
    );
    t.slab(
        &hoop(|a| polar((0.0, 0.0), a, 0.94), |a| polar((0.0, 0.0), a, 0.84)),
        hex(0xe2606a),
    )
    .flat();
    t.dot((0.0, 0.0), 0.24, STEEL_HI);
    fx.tool(t);
}

/// All that comes out of a tap at `from` and breaks on the glass at `to`: `w` half as thick as it is at the tap.
fn column(fx: &mut Fx, from: P, to: P, w: f64, t: f64) {
    let edge = |u: f64, side: f64| {
        let wide = w * (1.0 + 0.22 * u) + 0.05 * sin(34.0 * t - 9.0 * u + side);
        (from.0 + side * wide, lerp(from.1 - 0.3, to.1 + 0.1, u))
    };
    let mut pts: Vec<P> = (0..=6).map(|i| edge(f64::from(i) / 6.0, -1.0)).collect();
    pts.extend((0..=6).rev().map(|i| edge(f64::from(i) / 6.0, 1.0)));
    let mut c = Tool::new(Place::page(MID + 0.45));
    c.slab(&pts, WATER);
    // light and dark run down it
    for (x, wide, col) in [(-0.62, 0.13, WATER_HI), (0.55, 0.17, WATER_LO), (-0.1, 0.1, WATER_HI)] {
        c.taper(
            &[(from.0 + x * w, from.1), (from.0 + 1.15 * x * w, to.1 - 0.1)],
            wide * w / 0.72,
            wide * w / 0.72,
            col,
        )
        .flat();
    }
    for i in 0..4 {
        let u = (f64::from(i) / 4.0 + 3.1 * t).fract();
        let x = [-0.35, 0.3, 0.02, -0.7][i as usize] * w;
        let y = lerp(from.1 + 0.1, to.1 - 0.25, u);
        c.taper(
            &[(from.0 + x, y - 0.16), (from.0 + x, y + 0.16)],
            0.1 * w,
            0.13 * w,
            FOAM,
        )
        .flat();
    }
    // it breaks on the glass and runs down both sides of it
    for i in 0..7 {
        let v = f64::from(i) / 3.0 - 1.0;
        let boil = 0.34 + 0.07 * sin(29.0 * t + 1.9 * f64::from(i));
        let a = -PI / 2.0 + 0.95 * v;
        c.dot(polar((from.0, to.1 + 0.85), a, 1.12), boil * (w / 0.72).min(1.0), FOAM);
    }
    fx.tool(c);
}

/// Whether it holds a ball (a dome lets nothing in).
fn held(s: &Strike) -> bool {
    s.given.iter().any(|g| g.what == Wear::Frozen)
}

/// A drop of `r` hanging from `p`.
fn drop(fx: &mut Fx, p: P, r: f64) {
    let mut t = Tool::new(Place::facing(up(p, MID + 0.5), 0.0));
    t.slab(
        &[
            (0.0, 1.5 * r),
            (0.75 * r, 0.2 * r),
            (0.85 * r, -0.4 * r),
            (0.45 * r, -r),
            (-0.45 * r, -r),
            (-0.85 * r, -0.4 * r),
            (-0.75 * r, 0.2 * r),
        ],
        WATER,
    );
    t.dot((-0.3 * r, -0.2 * r), 0.25 * r, FOAM).flat();
    fx.tool(t);
}

/// What the ball is until it has missed its turn: a goldfish's bowl, and the duck on top looks in.
fn bowl(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Frozen {
        return;
    }
    let ends = w.ended.unwrap_or(0.0);
    let c = w.at;
    let full = eo(seg(w.age, 0.05, 1.0 * w.beat)) * (1.0 - eio(seg(ends, 0.0, 0.55)));
    if full > 0.02 {
        // the water: up to under the rim, its surface never still
        let level = lerp(-0.95, 0.42, full);
        let r = 0.9;
        let slosh =
            |x: f64| 0.07 * sin(5.0 * x + 7.0 * w.t) + 0.12 * x * sin(4.0 * w.t) * (0.4 + fade(w.age - w.beat, 1.2));
        let half = (r * r - (level * level).min(0.8)).sqrt();
        let mut top: Vec<P> = (0..=10)
            .map(|i| lerp(half, -half, f64::from(i) / 10.0))
            .map(|x| (x, level + slosh(x)))
            .collect();
        let line = top.clone();
        let from = angle((0.0, 0.0), (-half, level));
        let to = angle((0.0, 0.0), (half, level));
        // round the bottom, from the left end of the surface to its right one
        let sweep = (to + TAU - from).rem_euclid(TAU);
        top.extend((1..16).map(|i| polar((0.0, 0.0), from + sweep * f64::from(i) / 16.0, r)));
        let mut t = Tool::new(Place::facing(up(c, MID + 0.1), 0.0));
        t.slab(&top, WATER).flat().glass(0.62);
        fx.tool(t);
        let mut t = Tool::new(Place::facing(up(c, MID + 0.14), 0.0));
        t.taper(&line, 0.08, 0.08, FOAM).flat();
        for i in 0..3u64 {
            let u = (0.5 * w.t + rnd(w.seed, i)).fract();
            let p = (
                0.5 * rnd2(w.seed, 9 + i) + 0.05 * sin(9.0 * w.t + i as f64),
                lerp(-0.7, level - 0.12, u),
            );
            t.dot(p, 0.1, WHITE).flat().dot(p, 0.055, WATER_HI).flat();
        }
        fx.tool(t);
    }
    // round and round it goes; it leaves with the water
    let from = w.age - w.beat;
    let round = TAU * from / (2.0 * w.beat);
    let (x, faces) = (0.42 * sin(round), if cos(round) > 0.0 { 1.0 } else { -1.0 });
    let turn = cos(round).abs().max(0.35);
    if from > 0.0 && full > 0.02 && ends <= 0.0 {
        let mut t = Tool::new(Place::facing(up(c, MID + 0.2), 0.0));
        fish_in(
            &mut t,
            (x, -0.3 + 0.12 * sin(2.0 * round)),
            faces * turn,
            0.66,
            14.0 * w.t,
        );
        fx.tool(t);
    }
    let away = if c.0 > 0.5 * w.page.0 { -1.0 } else { 1.0 };
    if w.ended.is_some() {
        // out it runs by one side, and the fish with it: it hops home over the page
        let runs = 1.0 - eio(seg(ends, 0.4, 0.75));
        let pts: Vec<P> = (0..=6)
            .map(|i| f64::from(i) / 6.0)
            .map(|u| (c.0 + away * (0.8 + 2.2 * u), c.1 + 0.1 + 1.5 * u * u))
            .collect();
        jet(fx, MID - 0.2, &pts, 0.3 * runs, 0.42 * runs, w.t);
        fx.soak(
            (c.0 + 3.0 * away, c.1 + 1.6),
            1.3 * eo(seg(ends, 0.1, 0.6)),
            hex(0x8ec6dd),
            0.7 * (1.0 - seg(ends, 0.8, 1.2)),
            w.seed,
        );
        let u = seg(ends, 0.0, 1.05);
        let hop = (3.0 * u).fract();
        let k = 0.9 * (1.0 - ei(seg(ends, 0.95, 1.15)));
        if k > 0.05 {
            let p = (c.0 + away * (0.8 + 3.6 * u), c.1 + 0.1 + 1.6 * eo(u));
            let mut t = Tool::new(Place::facing(
                up(p, LOW + 0.5 + 1.8 * bump(hop)),
                away * (0.9 * hop - 0.4),
            ));
            fish_in(&mut t, (0.0, 0.0), away, k, 40.0 * w.t);
            fx.tool(t);
        }
    }
    // the duck: it looks where the fish is
    let comes = 1.55 * w.beat;
    let sits = pop(seg(w.age, comes, comes + 0.2)) * (1.0 - ei(seg(ends, 0.7, 1.0)));
    if sits > 0.05 {
        // it sits on the bowl's shoulder and leans over the edge, the farther the nearer the fish is
        let leans = 0.12 + 0.14 * sin(3.1 * w.t) + 0.3 * seg(-x * away, -0.4, 0.4);
        let falls = 1.6 * (1.0 - seg(w.age, comes, comes + 0.2));
        duck(
            fx,
            up((c.0 - 0.72 * away, c.1 - 0.98 - falls), MID + 0.4),
            away,
            -leans * 0.8 + 0.5 * ring(ends, 3.0, 0.8),
            0.66 * sits,
        );
    }
}

/// What stays of FISHBOWL: a puddle that never quite dried, and a ring where the tap stood.
fn puddle(fx: &mut Fx, s: &Strike) {
    let c = s.blows.first().map_or(s.spot(), |b| b.at);
    let u = eo(s.on(0.0, 1.2));
    let dry = 1.0 - 0.45 * s.on(3.0, 8.0);
    fx.soak(c, 2.7 * u, hex(0x9fd0e2), 0.6 * dry, s.seed);
}

// ---- THERE'S YOUR PROBLEM

/// Half the width of the folded pipe between the middles of its bends, half the height of a bend, how thick it is, and
/// how far from the ball its two mouths are.
const BENDS: f64 = 3.5;
const BEND: f64 = 1.25;
const THICK: f64 = 0.74;
const GAP: f64 = 1.45;

/// The pipe's way from the mouth the ball goes in at to the one it comes out of, seen from the ball: across to the right,
/// round, all the way to the left, and round again. `v` is 1 where it lies below the ball.
fn folded(v: f64) -> Vec<P> {
    let mut pts = vec![(GAP, 0.0)];
    let arc = |x: f64, side: f64, from: f64| {
        (0..=10).map(move |i| {
            let a = from + side * PI * f64::from(i) / 10.0;
            (x + BEND * cos(a), v * (BEND + BEND * sin(a)))
        })
    };
    pts.extend(arc(BENDS, 1.0, -PI / 2.0));
    pts.extend(arc(-BENDS, 1.0, PI / 2.0));
    pts.push((-GAP, 0.0));
    pts
}

/// Where along the pipe the bulge is on a beat, balls: at each bend on an eighth, and stuck before the end.
fn swallowed(b: f64) -> f64 {
    let run = BENDS - GAP;
    let (first, second) = (run + 0.5 * PI * BEND, run + 1.5 * PI * BEND + 2.0 * BENDS);
    let stuck = second + 0.5 * PI * BEND + 0.35;
    lerp(0.4, first, eio(seg(b, 0.18, 0.5)))
        + (second - first) * eio(seg(b, 0.55, 1.0))
        + (stuck - second) * eo(seg(b, 1.05, 1.2))
}

fn your_problem(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    let d = s.dir();
    let c = s.blows.first().map_or(s.spot(), |b| b.at);
    // the pipe lies on the side of the ball where the page has room
    let v = if c.1 > 0.5 * s.page.1 { -1.0 } else { 1.0 };
    let q = |p: P| (c.0 + d * p.0, c.1 + p.1);
    let way = folded(v);
    let all = length(&way);
    let struck = s.blows.first();
    let popped = struck.is_some_and(|b| b.popped);
    let domed = struck.is_some_and(|b| b.shielded);
    let inside = !popped && !domed && struck.is_some();
    // three lengths of it come down, bang, bang, bang: the long one, the mouth, the other mouth
    let run = BENDS - GAP;
    let half = run + 0.5 * PI * BEND;
    let parts = [(half, all - half, -3.5), (0.0, half, -3.0), (all - half, all, -2.5)];
    let bang = 2.0;
    let stuck = s.on(1.2, bang);
    let bursts = s.since(bang);
    let shaken = if bursts < 0.0 { ei(stuck) } else { 0.0 };
    let tremble = |l: f64| 0.13 * shaken * sin(83.0 * s.t + 2.1 * l);
    let lump = swallowed(s.b);
    let clears = 1.0 - ei(s.on(3.3, 3.9));
    let full = if inside && s.b > 0.16 && bursts < 0.0 { 1.0 } else { 0.0 };
    let thick = |l: f64| {
        let near = 1.0 - ((l - lump).abs() / 1.75).min(1.0);
        let behind = if l < lump {
            0.34 * shaken * (0.75 + 0.25 * sin(40.0 * s.t + 3.0 * l))
        } else {
            0.0
        };
        THICK + full * 0.5 * eio(near) + behind
    };
    for (i, &(l0, l1, lands)) in parts.iter().enumerate() {
        let u = s.on(lands - 0.55, lands);
        if u <= 0.0 || clears <= 0.02 {
            continue;
        }
        let high = 9.0 * (1.0 - ei(u));
        // at the bang the lengths jump apart, and lie where they fall
        let out = eo(seg(bursts, 0.0, 0.4));
        let hop = 3.0 * bump(seg(bursts, 0.0, 0.5));
        let (by, turn) = [((0.0, 1.5 * v), 0.1), ((1.4, 0.5 * v), 0.35), ((-1.5, -1.4 * v), -0.6)][i];
        let mid = along_path(&way, 0.5 * (l0 + l1) / all).0;
        let put = |p: P| {
            let (r, a) = (dist(mid, p), angle(mid, p) + turn * out);
            let p = polar(mid, a, r);
            q((p.0 + by.0 * out, p.1 + by.1 * out))
        };
        length_of(
            fx,
            &way,
            (l0, l1),
            LOW + 0.2 + high + hop,
            clears,
            &thick,
            &tremble,
            &put,
            shaken,
        );
        let falls = s.since(lands);
        if (0.0..0.7).contains(&falls) {
            fx.dust(q((mid.0, mid.1 + 0.6)), 1.6, seg(falls, 0.0, 0.6), s.seed + i as u64);
        }
    }
    putter(fx, s, c, d, domed);
    // the ball: it looks at one mouth and at the other; in it goes; it runs, it sticks; and there it is again
    if let Some(b) = struck.filter(|b| !(b.popped && b.landed())) {
        let looks = eio(s.on(-2.4, -2.2)) - 2.0 * eio(s.on(-1.9, -1.7)) + eio(s.on(-1.3, -1.1));
        // how far it is in the pipe rather than in its place; the pipe is glass where it is straight, so one sees it run there
        let goes = if inside && s.age > 0.0 {
            seg(s.age, 0.0, 0.1) * (1.0 - seg(bursts, -0.1, 0.0))
        } else {
            0.0
        };
        let runs = along_path(&way, lump / all).0;
        // (nor does one see it while it is in a silver bend, only how that swells)
        let bend = PI * BEND;
        let in_silver = |from: f64| lump > from + 0.15 && lump < from + bend - 0.15;
        let hidden = goes >= 1.0 && (in_silver(run) || in_silver(run + bend + 2.0 * BENDS));
        fx.pose(
            b.ball,
            Pose {
                off: (d * (0.24 * looks + goes * runs.0), goes * runs.1),
                size: if hidden { 0.0 } else { 1.0 - 0.14 * goes },
                roll: d * 14.0 * looks
                    + if bursts > 0.0 {
                        d * 900.0 * eo(seg(bursts, 0.0, 0.9))
                    } else {
                        d * 80.0 * goes * lump
                    },
                ..Pose::REST
            },
        );
    }
    // the duck: that was what stopped it up
    let comes = bang - 0.5;
    let hops = s.on(comes - 0.12, comes + 0.08);
    let peeps = s.on(1.08, 1.22);
    if peeps > 0.0 {
        // the bang throws it up and out of the way; it comes down on the ball's head when that has stopped turning
        let away = s.on(bang, bang + 1.25);
        let from = (-GAP + 0.1, 0.0);
        let sits = (0.0, 0.25);
        let p = if bursts > 0.0 {
            let side = 2.6 * sin(PI * away);
            (
                lerp(sits.0, 0.0, away) + side,
                lerp(sits.1, -1.18, away) - 2.7 * sin(PI * away),
            )
        } else {
            along(from, sits, eo(hops))
        };
        let lift = 1.0 * bump(hops) + 2.6 * bump(away);
        let tilt = if away > 0.0 && away < 1.0 {
            2.0 * TAU * eo(away)
        } else {
            0.1 * sin(6.0 * s.t) + 0.25 * ring(s.since(bang + 1.25), 4.0, 0.4)
        };
        let looks = if (comes + 0.22..bang).contains(&s.b) { d } else { -d };
        let sinks = 1.0 - ei(s.on(3.7, 3.95));
        duck(
            fx,
            up(q((p.0, if inside { p.1 } else { p.1.max(0.3) })), MID + 0.5 + lift),
            looks,
            tilt,
            lerp(0.95, 0.8, away) * lerp(0.62, 1.0, pop(hops)) * pop(peeps) * sinks,
        );
    }
    // BANG: what was behind it comes with it
    if bursts >= 0.0 {
        let from = q((-1.6, 0.0));
        let w = eo(seg(bursts, 0.0, 0.06)) * (1.0 - eio(seg(bursts, 0.14, 0.42)));
        if w > 0.05 {
            // from one mouth right into the other
            let far = -1.3 + 2.9 * eo(seg(bursts, 0.0, 0.1));
            let edge = |u: f64, side: f64| {
                let wide = w * (0.62 + 0.3 * u) + 0.06 * sin(34.0 * s.t - 9.0 * u + side);
                q((lerp(-1.5, far, u), side * wide))
            };
            let mut pts: Vec<P> = (0..=6).map(|i| edge(f64::from(i) / 6.0, -1.0)).collect();
            pts.extend((0..=6).rev().map(|i| edge(f64::from(i) / 6.0, 1.0)));
            let mut t = Tool::new(Place::page(LOW + 0.6));
            t.slab(&pts, WATER);
            for (y, col) in [(-0.4, WATER_HI), (0.1, FOAM), (0.45, WATER_LO)] {
                t.taper(
                    &[q((-1.4, y * w)), q((far - 0.1, 1.3 * y * w))],
                    0.09 * w,
                    0.13 * w,
                    col,
                )
                .flat();
            }
            fx.tool(t);
        }
        fx.crown(
            up(from, LOW + 0.5),
            3.1,
            0.2 + 0.8 * seg(bursts, 0.0, 0.8),
            WATER,
            s.seed,
        );
        fx.splash(up(c, MID), None, bursts, 0.9, 14, 9.0, WATER, s.seed + 1);
        fx.chips(up(from, MID), None, bursts, 0.9, 9, 8.0, STEEL, s.seed + 2);
        for i in 0..5u64 {
            let a = TAU * rnd(s.seed, i);
            let u = seg(bursts, 0.03 * i as f64, 0.8 + 0.05 * i as f64);
            fx.puff(
                up(polar(from, a, 1.2 + 1.7 * u), MID + 1.0),
                0.8,
                hex(0xe6eef2),
                u,
                s.seed + i,
            );
        }
        fx.soak(c, 2.8 * eo(seg(bursts, 0.0, 0.5)), hex(0x8ec6dd), 0.7, s.seed);
    }
}

/// The length of the folded pipe between two points of its way (balls along it): glass where it is straight, silver
/// round the bends, a flange at every joint, a bell at an open end. `hot` how near it is to bursting.
#[allow(clippy::too_many_arguments)]
fn length_of(
    fx: &mut Fx,
    way: &[P],
    (l0, l1): (f64, f64),
    h: f64,
    k: f64,
    thick: &dyn Fn(f64) -> f64,
    tremble: &dyn Fn(f64) -> f64,
    put: &dyn Fn(P) -> P,
    hot: f64,
) {
    let all = length(way);
    let run = BENDS - GAP;
    let bend = PI * BEND;
    // where it changes from one to the other
    let joints = [
        run,
        run + bend,
        run + bend + 2.0 * BENDS,
        run + 2.0 * bend + 2.0 * BENDS,
    ];
    let at = |l: f64| {
        let (p, a) = along_path(way, l / all);
        put(off(p, a, 0.0, tremble(l)))
    };
    let mut cuts = vec![l0];
    cuts.extend(joints.iter().copied().filter(|&j| j > l0 + 0.1 && j < l1 - 0.1));
    cuts.push(l1);
    for w in cuts.windows(2) {
        let mid = 0.5 * (w[0] + w[1]);
        let silver = (mid > joints[0] && mid < joints[1]) || (mid > joints[2] && mid < joints[3]);
        // (a pipe's end is round: at a mouth it stays back in the bell)
        let from = if w[0] < 0.01 { 0.9 } else { w[0] };
        let to = if w[1] > all - 0.01 { all - 0.9 } else { w[1] };
        let n = ((to - from) / 0.28).ceil().max(2.0) as usize;
        let pts: Vec<(P, f64)> = (0..=n)
            .map(|i| lerp(from, to, i as f64 / n as f64))
            .map(|l| (at(l), k * thick(l)))
            .collect();
        let glows = |col: Col| mix(col, hex(0xff5a2a), 0.55 * hot);
        if silver {
            fx.pipe(h, &pts, glows(STEEL), 0.3);
            continue;
        }
        // glass, so that one sees what runs in it and what it is stuck at: two walls, and the lamp all along it
        let wall = |side: f64, out: f64| -> Vec<P> {
            (0..=n)
                .map(|i| lerp(from, to, i as f64 / n as f64))
                .map(|l| {
                    let (p, a) = along_path(way, l / all);
                    put(off(p, a, 0.0, tremble(l) + side * out * k * thick(l)))
                })
                .collect()
        };
        let mut pane = wall(-1.0, 1.0);
        pane.extend(wall(1.0, 1.0).into_iter().rev());
        let mut t = Tool::new(Place::page(h));
        t.slab(&pane, glows(WATER_HI)).flat().glass(0.36);
        t.taper(&wall(-1.0, 0.95), 0.1 * k, 0.1 * k, glows(FOAM)).flat();
        t.taper(&wall(1.0, 0.95), 0.1 * k, 0.1 * k, glows(WATER_HI)).flat();
        t.taper(&wall(-1.0, 0.55), 0.06 * k, 0.09 * k, FOAM).flat().glass(0.85);
        fx.tool(t);
    }
    let mut t = Tool::new(Place::page(h + 0.02));
    let across = |l: f64, wide: f64| {
        let (p, q) = (at(l - 0.05), at(l + 0.05));
        let a = angle(p, q);
        let r = k * (thick(l) + wide);
        [
            off(p, a, -0.14, -r),
            off(p, a, 0.2, -r),
            off(p, a, 0.2, r),
            off(p, a, -0.14, r),
        ]
    };
    for &j in &joints {
        if j > l0 + 0.1 && j < l1 - 0.1 {
            t.slab(&across(j, 0.24), STEEL_HI);
        }
    }
    // the mouths
    for (l, open) in [(0.0, l0 < 0.01), (all, l1 > all - 0.01)] {
        if open {
            let l = l.clamp(0.06, all - 0.06);
            let (p, inward) = (at(l), at(if l < 1.0 { l + 0.4 } else { l - 0.4 }));
            let a = angle(p, inward);
            let o = |x: f64, y: f64| off(p, a, k * x, k * y);
            t.slab(
                &[
                    o(1.1, -THICK),
                    o(0.5, -0.92),
                    o(0.0, -1.32),
                    o(0.0, 1.32),
                    o(0.5, 0.92),
                    o(1.1, THICK),
                ],
                RED,
            );
            let lip = |rx: f64, ry: f64| -> Vec<P> {
                (0..20)
                    .map(|i| TAU * f64::from(i) / 20.0)
                    .map(|b| o(rx * cos(b), ry * sin(b)))
                    .collect()
            };
            t.slab(&lip(0.44, 1.4), STEEL_HI);
            t.slab(&lip(0.28, 1.1), hex(0x1c0d14)).flat();
        }
    }
    fx.tool(t);
}

/// The wrench as a golf club: over it comes, a tap to take aim, back, and through the ball; then it looks into the pipe.
fn putter(fx: &mut Fx, s: &Strike, c: P, d: f64, domed: bool) {
    let fly = s.on(-2.0, -1.2);
    if fly <= 0.0 {
        return;
    }
    let bursts = s.since(2.0);
    // it swings about the end of its handle, high up over the ball
    let long = 6.6;
    let pivot = (c.0 - 2.0 * d, c.1 - long - 0.15);
    let back = 0.16 * bump(s.on(-1.2, -1.0)) + 1.25 * eio(s.on(-0.9, -0.45)) - 1.25 * ei(s.on(-0.3, 0.0));
    let stop = if domed { 0.0 } else { 1.0 };
    let through = -0.75 * eo(seg(s.age, 0.0, 0.2)) * stop * (1.0 - eio(s.on(0.5, 1.1)));
    let swing = back + through;
    let peers = eio(s.on(0.6, 1.2)) * (1.0 - s.on(2.0, 2.05));
    let nod = 0.12 * bump(s.on(1.2, 1.35)) + 0.12 * bump(s.on(1.35, 1.5));
    // (its way is down the picture, its jaws turned to the ball)
    let hang = PI / 2.0 + d * (swing + 0.35 * peers + nod);
    let head = polar(pivot, hang, long);
    let head = (head.0 - 1.7 * d * peers, head.1 - 1.9 * peers);
    let come = eio(fly);
    let at = along((s.me.0 + 2.0 * d, s.me.1 - 2.0), head, come);
    let blown = eo(seg(bursts, 0.0, 0.9));
    let at = (at.0 - 3.0 * d * blown, at.1 - 9.0 * blown);
    Wrench {
        at: up(at, MID + 0.9 + 3.0 * bump(fly) + 4.0 * blown),
        way: hang - d * TAU * (1.0 - come) - d * 7.0 * blown,
        side: d,
        open: -1.45 + 1.1 * peers,
        k: 0.8 * pop(s.on(-2.05, -1.85)) * (1.0 - ei(seg(bursts, 0.5, 0.9))),
    }
    .draw(fx);
}

/// What stays of THERE'S YOUR PROBLEM: a long wet stain the way the pipe lay, and a nut that was left over.
fn leaked(fx: &mut Fx, s: &Strike) {
    let c = s.blows.first().map_or(s.spot(), |b| b.at);
    let u = eo(s.on(2.0, 2.8));
    let dry = 1.0 - 0.45 * s.on(4.0, 9.0);
    fx.soak(c, 2.5 * u, hex(0x9fd0e2), 0.55 * dry, s.seed);
}

// ---- ROYAL FLUSH

/// The bowl round the enemies: its middle, and how far its water reaches to the sides and up and down.
fn basin(s: &Strike) -> (P, f64, f64) {
    let mut lo = (f64::MAX, f64::MAX);
    let mut hi = (f64::MIN, f64::MIN);
    for at in s.foes.iter().map(|f| f.at).chain(s.blows.iter().map(|b| b.at)) {
        lo = (lo.0.min(at.0), lo.1.min(at.1));
        hi = (hi.0.max(at.0), hi.1.max(at.1));
    }
    if lo.0 > hi.0 {
        return (s.to, 3.2, 4.0);
    }
    let mid = (0.5 * (lo.0 + hi.0), 0.5 * (lo.1 + hi.1));
    let ry = (0.5 * (hi.1 - lo.1) + 1.25).clamp(4.0, 5.8);
    let rx = (0.5 * (hi.0 - lo.0) + 1.5).clamp(0.74 * ry, 4.4);
    (mid, rx, ry)
}

/// The beat the ball that falls as the `i`th of `n` has gone down the drain on: glug, glug, glug.
fn glug(i: usize, n: usize) -> f64 {
    -0.5 - 0.5 * (n - 1 - i.min(n - 1)) as f64
}

fn royal_flush(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    let d = s.dir();
    let (mid, rx, ry) = basin(s);
    pulls(fx, s, d);
    // it swells up out of the page while everybody looks at the chain; at the end it goes down its own drain
    let comes = eio(s.on(-4.0, -3.3));
    let sinks = ei(s.on(2.3, 3.3));
    let k = comes * (1.0 - sinks);
    // faster and faster, and slowly still when they are gone
    let turned = TAU * (2.7 * ei_soft(s.on(-3.5, -0.4)) + 0.5 * eo(s.on(-0.4, 3.0)) + 0.8 * sinks) * d;
    let deep = eio(s.on(-2.8, -1.0)) * (1.0 - 0.45 * eio(s.on(-0.4, 0.4)));
    if k > 0.03 {
        toilet(fx, mid, (rx, ry), k, turned, deep, s);
    }
    let on = |r: f64, a: f64| (mid.0 + k * rx * r * cos(a), mid.1 + k * ry * r * sin(a));
    // some of the page's notes go down too
    let mut t = Tool::new(Place::page(LOW + 0.25));
    for i in 0..5u64 {
        let u = seg(s.b, -3.3 + 0.25 * i as f64, -0.8 + 0.12 * i as f64);
        if u > 0.0 && u < 1.0 {
            let p = on(0.86 * (1.0 - ei(u)) + 0.04, TAU * rnd(s.seed, i) + turned);
            let z = 0.85 * (1.0 - 0.6 * ei(u)) * bump(seg(u, 0.0, 0.3) * 0.5);
            let a = 5.0 * u + i as f64;
            t.taper(&[p, polar(p, a - PI / 2.0, 1.9 * z)], 0.08, 0.08, INK).flat();
            let head: Vec<P> = (0..10)
                .map(|j| TAU * f64::from(j) / 10.0)
                .map(|b| off(p, a, 0.52 * z * cos(b) - 0.42 * z, 0.36 * z * sin(b)))
                .collect();
            t.slab(&head, INK).flat();
        }
    }
    fx.tool(t);
    let hits: Vec<_> = s.blows.iter().filter(|b| b.kind == HitKind::Own).collect();
    let n = s.foes.len().max(1);
    for (gone, foe) in s.foes.iter().enumerate() {
        let own = hits.iter().find(|b| b.ball == foe.ball);
        let i = own.map_or(gone, |b| b.slot.min(n - 1));
        let falls = own.map_or(0.0, |b| s.age - b.age);
        let down = glug(i, n);
        let (dx, dy) = ((foe.at.0 - mid.0) / rx, (foe.at.1 - mid.1) / ry);
        let (r0, a0) = (dist((0.0, 0.0), (dx, dy)), angle((0.0, 0.0), (dx, dy)));
        let away = falls - 0.42 * s.beat;
        if s.b < down {
            // round and round, nearer and nearer, smaller and smaller
            let u = seg(s.b, -3.2, down);
            let p = on(r0.max(0.25 * seg(u, 0.0, 0.3)) * (1.0 - ei(u)), a0 + turned);
            let p = if k > 0.0 { p } else { foe.at };
            fx.pose(
                foe.ball,
                Pose {
                    off: (p.0 - foe.at.0, p.1 - foe.at.1),
                    size: 1.0 - 0.72 * ei(seg(u, 0.3, 1.0)),
                    roll: turned.to_degrees() * 1.3,
                    ..Pose::REST
                },
            );
        } else if s.age < away {
            fx.pose(
                foe.ball,
                Pose {
                    size: 0.0,
                    ..Pose::REST
                },
            );
        } else if s.age < falls {
            let u = seg(s.age, away, falls);
            fx.pose(
                foe.ball,
                Pose {
                    lift: 22.0 * (1.0 - ei(u).max(u * u)),
                    roll: 400.0 * d * (1.0 - u),
                    ..Pose::REST
                },
            );
        } else if own.is_some_and(|b| !b.popped) {
            let since = s.age - falls;
            fx.pose(
                foe.ball,
                Pose {
                    lift: 1.7 * bump(seg(since, 0.16, 0.5)),
                    roll: 7.0 * ring(since - 0.5, 3.0, 0.5),
                    ..Pose::REST
                },
            );
        }
        // glug: a ring of bubbles over the drain
        let up_ = s.since(down);
        if (0.0..0.5).contains(&up_) {
            fx.splash(up(mid, LOW + 0.5), None, up_, 0.45, 7, 4.0, WATER_HI, s.seed + i as u64);
        }
    }
    for (i, b) in hits.iter().enumerate() {
        if b.age >= 0.0 && k > 0.0 {
            let u = 0.18 + 0.82 * seg(b.now.min(b.age + b.held), 0.0, 0.85);
            fx.crown(up(b.at, LOW + 0.3), 3.3, u, WATER, s.seed + i as u64);
            fx.splash(up(b.at, MID), None, b.age, 0.9, 10, 8.0, WATER, s.seed + 3 * i as u64);
        }
    }
    // the duck: too light to go down, and in no hurry
    let bobs = 0.1 * sin(6.0 * s.t);
    let r = lerp(0.62, 0.0, eio(s.on(-2.6, -0.9)));
    let free = (0..12)
        .map(|i| TAU * f64::from(i) / 12.0)
        .map(|a| (mid.0 + 0.6 * rx * cos(a), mid.1 + 0.6 * ry * sin(a)))
        .map(|p| (s.foes.iter().map(|f| dist(f.at, p)).fold(9.0, f64::min), p))
        .fold((0.0, mid), |a, b| if b.0 > a.0 + 0.01 { b } else { a })
        .1;
    // (and back to the middle, if nobody stands there)
    let taken = s.foes.iter().any(|f| dist(f.at, mid) < 2.4);
    let washed = eo(s.on(0.0, 0.7)) * if taken { 1.0 } else { 1.0 - eio(s.on(2.4, 3.2)) };
    let k_duck = 0.9 * pop(s.on(-3.4, -3.1)) * (1.0 - ei(s.on(3.6, 3.95)));
    let p = along(on(r, 2.2 + turned), free, washed);
    let faces = if sin(2.2 + turned) * d > 0.0 { -1.0 } else { 1.0 };
    duck(
        fx,
        up((p.0, p.1 + bobs), LOW + 0.7),
        faces,
        0.14 * sin(7.0 * s.t),
        k_duck,
    );
}

/// Slow, then faster, but never still at its start.
fn ei_soft(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    0.3 * u + 0.7 * u * u
}

/// The toilet from right above: cistern, seat, china, and the water going round in it, `turned` round, `deep` drawn down
/// in the middle.
fn toilet(fx: &mut Fx, c: P, (rx, ry): P, k: f64, turned: f64, deep: f64, s: &Strike) {
    let mut t = Tool::new(Place::page(LOW - 0.3));
    let q = |x: f64, y: f64| (c.0 + k * x, c.1 + k * y);
    let ring = |gx: f64, gy: f64| -> Vec<P> {
        (0..44)
            .map(|i| TAU * f64::from(i) / 44.0)
            .map(|a| q((rx + gx) * cos(a), (ry + gy) * sin(a)))
            .collect()
    };
    // the cistern behind it, with its lid
    let top = -(ry + 1.5);
    t.slab(
        &[
            q(-rx - 0.5, top - 1.9),
            q(rx + 0.5, top - 1.9),
            q(rx + 0.3, top + 0.5),
            q(-rx - 0.3, top + 0.5),
        ],
        CHINA,
    );
    t.slab(
        &[
            q(-rx - 0.1, top - 0.25),
            q(rx + 0.1, top - 0.25),
            q(rx, top + 0.15),
            q(-rx, top + 0.15),
        ],
        CHINA_LO,
    )
    .flat();
    // the seat, open at the front, on its two hinges; under it the china
    t.slab(&ring(1.5, 1.5), CHINA_LO).flat();
    for x in [-1.0, 1.0] {
        t.slab(
            &[
                q(x * 1.7 - 0.45, top - 0.1),
                q(x * 1.7 + 0.45, top - 0.1),
                q(x * 1.7 + 0.45, top + 0.9),
                q(x * 1.7 - 0.45, top + 0.9),
            ],
            STEEL,
        );
    }
    let gap = 0.24;
    let seat = |g0: f64, g1: f64| -> Vec<P> {
        let a = |i: i32| PI / 2.0 + gap + (TAU - 2.0 * gap) * f64::from(i) / 40.0;
        let mut pts: Vec<P> = (0..=40)
            .map(|i| q((rx + g1) * cos(a(i)), (ry + g1) * sin(a(i))))
            .collect();
        pts.extend((0..=40).rev().map(|i| q((rx + g0) * cos(a(i)), (ry + g0) * sin(a(i)))));
        pts
    };
    t.slab(&seat(0.12, 1.42), CHINA);
    t.slab(&seat(0.95, 1.2), WHITE).flat();
    // the water, darker and darker down the drain, and the foam going round
    t.slab(&ring(0.0, 0.0), WATER_LO).flat();
    t.slab(&ring(-0.35, -0.35), WATER).flat();
    let arms = 3;
    for i in 0..2 * arms {
        let a0 = PI * f64::from(i) / f64::from(arms) + turned;
        let arm: Vec<P> = (0..=16)
            .map(|j| f64::from(j) / 16.0)
            .map(|u| {
                let r = lerp(0.9, 0.12, u);
                let a = a0 + turned.signum() * (2.4 + 1.6 * deep) * u;
                q(rx * r * cos(a), ry * r * sin(a))
            })
            .collect();
        let (col, w) = if i % 2 == 0 { (FOAM, 0.3) } else { (WATER_HI, 0.2) };
        t.taper(&arm, w * k, 0.12 * k, col).flat();
    }
    let hole = 0.1 + 0.2 * deep + 0.03 * bump(s.on(-0.6, -0.2));
    for (g, col) in [(1.35, WATER_LO), (1.0, hex(0x0a2440)), (0.72, hex(0x060a14))] {
        let pts: Vec<P> = (0..24)
            .map(|i| TAU * f64::from(i) / 24.0)
            .map(|a| q(rx * hole * g * cos(a), rx * hole * g * sin(a)))
            .collect();
        t.slab(&pts, col).flat();
    }
    fx.tool(t);
}

/// The chain, let down beside its owner, who takes it with the wrench and pulls: clack, and nothing. So it pulls with all
/// its weight, and has the whole chain down on its own head.
fn pulls(fx: &mut Fx, s: &Strike, d: f64) {
    let comes = pop(s.on(-4.05, -3.72));
    let goes = 1.0 - ei(s.on(-1.9, -1.5));
    if comes <= 0.01 || goes <= 0.03 {
        return;
    }
    let snap = -3.02;
    let off_ = s.since(snap) / s.beat;
    let pull = 1.0 * bump(s.on(-3.62, -3.24)) + if s.b < snap { 1.5 * ei(s.on(-3.2, snap)) } else { 1.5 };
    let x = s.me.0 + 2.9 * d + 0.1 * sin(6.0 * s.t) * (1.0 - pull.min(1.0));
    let foot = s.me.1 - 0.4 - 11.0 * (1.0 - comes) + pull + 0.9 * eo(off_ / 0.2);
    let h = MID + 1.4;
    let mut t = Tool::new(Place::page(h));
    let floor = s.me.1 + 1.9;
    for i in 0..26u64 {
        let y = foot - 0.55 - 0.52 * i as f64;
        // what hung over it comes down in a heap
        let u = seg(off_, 0.02 * i as f64, 0.2 + 0.03 * i as f64);
        let heap = (
            x + 1.15 * rnd2(s.seed, i) * d.abs() + 0.2 * d,
            floor - 0.75 * rnd(s.seed, 40 + i),
        );
        let p = if off_ > 0.0 {
            (lerp(x, heap.0, u), lerp(y, heap.1, ei(u)))
        } else {
            (x, y)
        };
        let a = PI / 2.0
            + if off_ > 0.0 {
                u * 3.0 * rnd2(s.seed, 80 + i)
            } else {
                0.0
            };
        if i % 2 == 0 {
            let r = |k: f64| -> Vec<P> {
                (0..12)
                    .map(|j| TAU * f64::from(j) / 12.0)
                    .map(|b| off(p, a, goes * (0.24 + k) * 1.35 * cos(b), goes * (0.2 + k) * sin(b)))
                    .collect()
            };
            t.slab(&r(0.06), STEEL);
            t.slab(&r(-0.08), INK).flat();
        } else {
            t.taper(
                &[off(p, a, -0.26 * goes, 0.0), off(p, a, 0.26 * goes, 0.0)],
                0.1 * goes,
                0.1 * goes,
                STEEL_HI,
            );
        }
    }
    // the handle under its jaws: a china pear with a red band
    let hx = x + 0.55 * d;
    t.taper(&[(x, foot - 0.5), (hx, foot + 0.9)], 0.1 * goes, 0.1 * goes, STEEL_HI);
    t.taper(
        &[(hx, foot + 0.9), (hx, foot + 1.6), (hx, foot + 2.2)],
        0.22 * goes,
        0.6 * goes,
        CHINA,
    );
    t.taper(
        &[(hx - 0.33 * goes, foot + 1.55), (hx + 0.33 * goes, foot + 1.55)],
        0.13,
        0.13,
        RED,
    )
    .flat();
    fx.tool(t);
    Wrench {
        at: up((x, foot - 0.5), h + 0.2),
        way: if d > 0.0 { -0.95 } else { PI + 0.95 } - 0.2 * d * bump(s.on(snap, -2.6)),
        side: -d,
        open: -1.15 + 1.1 * (1.0 - s.on(-3.78, -3.66)) + 1.0 * s.on(-2.75, -2.6),
        k: 0.62 * pop(s.on(-3.98, -3.74)) * goes,
    }
    .draw(fx);
    fx.pose(
        s.who,
        Pose {
            off: (0.12 * d * pull, 0.14 * pull * (1.0 - s.on(snap, -2.7))),
            squash: -0.12 * pull * (1.0 - s.on(snap, -2.8)) + 0.2 * ring(s.since(snap + 0.2), 3.0, 0.5),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// What stays of ROYAL FLUSH: the plughole in the middle of the page, chrome with a cross, and a tide line round it.
fn plughole(fx: &mut Fx, s: &Strike) {
    let (mid, rx, _) = basin(s);
    let k = eo(s.on(2.6, 3.3));
    if k <= 0.0 {
        return;
    }
    fx.stain()
        .ring(mid, 0.62 * rx, 0.24, hex(0x8ec6dd), 0.7 * k)
        .ring(mid, 0.44 * rx, 0.14, hex(0xa9d6e6), 0.7 * k);
    fx.paper()
        .disc((mid.0 + 0.06, mid.1 + 0.1), 0.98 * k, INK, 0.5)
        .disc(mid, 0.92 * k, STEEL, 1.0)
        .disc((mid.0 - 0.05, mid.1 - 0.06), 0.84 * k, STEEL_HI, 1.0)
        .disc(mid, 0.66 * k, hex(0x16202c), 1.0)
        .line((mid.0 - 0.66 * k, mid.1), (mid.0 + 0.66 * k, mid.1), 0.17, STEEL, 1.0)
        .line((mid.0, mid.1 - 0.66 * k), (mid.0, mid.1 + 0.66 * k), 0.17, STEEL, 1.0);
}
