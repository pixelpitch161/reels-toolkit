//! ELECTRIC's show ([`Show`]): its four attacks as Bar Fight's page draws them. The rock star at too many volts.
//!
//! - Ordinary, Lightning riff (straight, chain): it plugs itself into the mains, a feeler of lightning creeps over the
//!   page, and the shock knocks the enemy's skeleton out of its ball: it hops out of its skin and drops back in. If the
//!   ball popped there is nothing to drop into: it looks about, and falls to a heap. (The X-ray is Boxing's.)
//! - LV2, DISTORTION (chain): every enemy is a volume knob on an amp's dial, and a square wave turns it past the end of
//!   the scale, till it jumps off on its spring. (New.)
//! - LV3, TAPPING (many shots): a skeleton's hand in a spiked cuff drums its fingers on them, bored, a finger a beat,
//!   and throws the horns. (New.)
//! - LOW, GUITAR SMASH (big ring): two chords, and the whole guitar comes down and breaks in two round the enemy. Its
//!   neck went up, is forgotten, and comes down two beats later. (Boxing's smash, with the guitar in it.)

use bf_picture::page::strike::geom::{
    P, PI, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2,
    seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, SMOKE, Shot, Show, Strike, Tool, WHITE, colour, hex,
    mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(riff).marks(graves).hit(Hit {
        star: 0.0,
        dust: 0.5,
        ..Hit::FULL
    }),
    lv2: Act::new(distortion).marks(dials).hit(Hit {
        star: 0.0,
        dust: 0.0,
        light: 0.8,
        ..Hit::FULL
    }),
    lv3: Act::new(tapping).marks(horns_mark).hit(Hit {
        star: 0.75,
        dust: 0.0,
        light: 0.5,
        ..Hit::FULL.in_col(VOLT)
    }),
    low: Act::new(smash).marks(wreck_mark).hit(Hit {
        star: 0.0,
        chips: 0.5,
        light: 0.6,
        ..Hit::FULL
    }),
    wears: None,
};

/// Its voltage: neon green, which on lit paper needs its black round it.
const VOLT: Col = hex(0x3df06e);
const VOLT_LO: Col = hex(0x0f7a36);
const BLACK: Col = hex(0x11151b);
const BONE: Col = hex(0xfff7e0);

// ---- What two of its attacks share: lightning, and the skeleton in everybody

/// The line through `pts` broken into a zigzag: a corner every `every` balls, up to `wild` to its sides. Its corners
/// stay where they are as the line grows at its end.
fn zigzag(pts: &[P], every: f64, wild: f64, seed: u64) -> Vec<P> {
    let long: f64 = pts.windows(2).map(|q| dist(q[0], q[1])).sum();
    if long < 1e-6 {
        return pts.to_vec();
    }
    let n = (long / every).floor() as u64;
    let mut out = vec![pts[0]];
    for i in 1..=n {
        let s = i as f64 * every;
        if s > long - 0.3 * every {
            break;
        }
        let (p, a) = along_path(pts, s / long);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        out.push(off(p, a, 0.0, side * wild * (0.45 + 0.55 * rnd(seed, i))));
    }
    out.extend(pts.last());
    out
}

/// Lightning along the corners `pts`, `w` wide at its start and `w1` at its end: black, green, white hot.
fn volt(fx: &mut Fx, h: f64, pts: &[P], w: f64, w1: f64, a: f64) {
    let n = pts.len().max(2) as f64 - 1.0;
    let line = |more: f64| -> Vec<(P, f64)> {
        (pts.iter().enumerate())
            .map(|(i, &p)| (p, lerp(w, w1, i as f64 / n) / 2.0 + more))
            .collect()
    };
    fx.band(h, line(0.10), BLACK, 0.0, true, a);
    fx.band(h, line(0.0), VOLT, 0.45, false, a);
}

/// How a skeleton stands: its elbows and hands, its knees and feet, the left ones first.
type Stance = [P; 8];
/// Arms and legs flung out; on its air guitar; pointing at the lamp.
const STANCES: [Stance; 3] = [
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
        (-0.66, 0.16),
        (-1.06, 0.56),
        (0.68, 0.02),
        (0.24, -0.16),
        (-0.50, -0.52),
        (-0.86, -0.98),
        (0.44, -0.62),
        (0.50, -1.08),
    ],
    [
        (-0.70, 0.10),
        (-0.30, -0.16),
        (0.58, 0.72),
        (0.98, 1.22),
        (-0.24, -0.66),
        (-0.44, -1.10),
        (0.52, -0.52),
        (0.92, -0.84),
    ],
];

/// Its arms hanging, when it has nothing left to do.
const LOST: Stance = [
    (-0.52, -0.02),
    (-0.58, -0.46),
    (0.52, -0.02),
    (0.58, -0.46),
    (-0.22, -0.66),
    (-0.26, -1.12),
    (0.22, -0.66),
    (0.26, -1.12),
];

/// A skeleton with its breastbone at `at`, `k` its size, turned by `roll`, standing as `stance` says; its limbs jerk by
/// `jerk`.
fn skeleton(fx: &mut Fx, at: P3, k: f64, roll: f64, stance: &Stance, jerk: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    bones(&mut t, k, stance, jerk, (0.0, 0.0));
    fx.tool(t);
}

/// Its bones on a page of their own; `face` is where it looks, left or right, and how far its jaw hangs.
fn bones(t: &mut Tool, k: f64, stance: &Stance, jerk: f64, face: P) {
    let j = |i: usize| {
        let (x, y) = stance[i];
        let hand = if i % 2 == 1 { 1.0 } else { 0.4 };
        (x, y + hand * jerk * if i < 4 { 0.24 } else { 0.10 })
    };
    let shin = 0.085 * k;
    for (hip, knee, foot) in [(-0.15, 4, 5), (0.15, 6, 7)] {
        t.taper(&[(hip, -0.24), j(knee), j(foot)], 1.15 * shin, 0.9 * shin, BONE);
        let (x, y) = j(foot);
        t.rod((x - 0.02, y), (x + 0.20 * hip.signum(), y - 0.02), shin, BONE);
        t.dot(j(knee), 1.3 * shin, BONE);
    }
    t.oval((0.0, -0.24), 0.25, 0.13, BONE);
    t.rod((0.0, 0.5), (0.0, -0.2), 0.085 * k, BONE);
    for (y, w) in [(0.31, 0.37), (0.13, 0.33), (-0.04, 0.23)] {
        t.rod((-w, y), (w, y), 0.062 * k, BONE);
    }
    for (shoulder, elbow, hand) in [(-0.33, 0, 1), (0.33, 2, 3)] {
        t.taper(&[(shoulder, 0.33), j(elbow), j(hand)], 1.1 * shin, 0.85 * shin, BONE);
        t.dot(j(elbow), 1.25 * shin, BONE);
        t.dot(j(hand), 1.7 * shin, BONE);
    }
    skull(t, k, (0.0, 0.80), 0.0, face);
}

/// The skull with its middle at `at`, turned by `roll`: its dome, its jaw with the teeth in it, two holes that stare.
fn skull(t: &mut Tool, k: f64, at: P, roll: f64, face: P) {
    let on = |x: f64, y: f64| {
        (
            at.0 + x * cos(roll) - y * sin(roll),
            at.1 + x * sin(roll) + y * cos(roll),
        )
    };
    let (look, jaw) = (0.09 * face.0, 0.20 * face.1);
    t.slab(
        &[
            on(-0.19, -0.40 - jaw),
            on(0.19, -0.40 - jaw),
            on(0.19, -0.18),
            on(-0.19, -0.18),
        ],
        if jaw > 0.05 { BLACK } else { BONE },
    );
    if jaw > 0.05 {
        t.slab(
            &[
                on(-0.21, -0.42 - jaw),
                on(0.21, -0.42 - jaw),
                on(0.21, -0.28 - jaw),
                on(-0.21, -0.28 - jaw),
            ],
            BONE,
        );
    }
    t.oval(at, 0.35, 0.31, BONE);
    for x in [-0.14, 0.14] {
        let c = on(x + look, -0.04);
        t.oval(c, 0.105, 0.115 + 0.3 * jaw, BLACK).flat();
    }
    for x in [-0.07, 0.07] {
        t.rod(on(x, -0.40), on(x, -0.28), 0.02 * k, BLACK).flat();
    }
}

/// The star its hardest blows open under the balls: black, its points in `col`; `r` out, `now` seconds old.
fn black_star(fx: &mut Fx, at: P, r: f64, now: f64, col: Col, seed: u64) {
    let grown = eo(seg(now, -0.03, 0.05)) * (1.0 - ei(seg(now, 0.16, 0.36)));
    if grown < 0.05 {
        return;
    }
    let points = |r: f64, inner: f64| -> Vec<P> {
        (0..22u64)
            .map(|i| {
                let long = if i % 2 == 0 { 0.72 + 0.4 * rnd(seed, i) } else { inner };
                polar((0.0, 0.0), i as f64 * PI / 11.0, r * long * grown)
            })
            .collect()
    };
    let mut t = Tool::new(Place::facing(up(at, LOW), 0.0));
    t.slab(&points(r, 0.46), col).flat();
    t.slab(&points(0.79 * r, 0.50), BLACK).flat();
    fx.tool(t);
}

/// Smoke curling off a ball at `at` that was struck `age` seconds ago, `n` puffs of it.
fn smoke(fx: &mut Fx, at: P, age: f64, n: u64, seed: u64) {
    for i in 0..n {
        let u = (age - 0.12 - 0.16 * i as f64) / 0.85;
        if u > 0.0 {
            let p = (at.0 + 0.55 * rnd2(seed, 30 + i), at.1 - 0.7 - 1.7 * u);
            fx.puff(up(p, MID + 1.0), 0.46, SMOKE, u, seed + i);
        }
    }
}

// ---- Lightning riff: it plugs itself in, and the enemy jumps out of its skin

fn riff(fx: &mut Fx, s: &Strike) {
    mains(fx, s);
    for shot in &s.shots {
        if shot.flies() {
            feeler(fx, s, shot);
        } else if shot.age >= 0.0 {
            stroke(fx, s, shot);
        }
    }
    for blow in s.blows.iter().filter(|b| b.landed()) {
        shocked(fx, s, blow);
    }
}

/// Up or down the page from the shooter, whichever has more room beside its own side's balls.
fn aside(s: &Strike) -> f64 {
    let near = |an: f64| {
        let p = polar(s.me, an, 2.4);
        let edge = if p.1 < 1.6 || p.1 > s.page.1 - 1.6 { 4.0 } else { 0.0 };
        let mates = (s.mates.iter())
            .filter(|m| m.ball != s.who)
            .map(|m| (3.4 - dist(m.at, p)).max(0.0))
            .fold(0.0, f64::max);
        edge + mates
    };
    if near(PI / 2.0) <= near(-PI / 2.0) {
        PI / 2.0
    } else {
        -PI / 2.0
    }
}

/// The wind-up: a wall socket pops up beside it, its plug jumps in, and on every eighth a lump of current runs down the
/// cable into the ball.
fn mains(fx: &mut Fx, s: &Strike) {
    let gone = ei(s.on(1.2, 1.9));
    let on = pop(s.on(-4.0, -3.7)) * (1.0 - gone);
    if on < 0.05 {
        return;
    }
    let an = aside(s);
    let c = polar(s.me, an + 0.35 * s.dir(), 2.75);
    let mut t = Tool::new(Place::facing(up(c, 0.2), -0.12).scaled(on, on));
    let plate = |r: f64, cut: f64| {
        [
            (-r + cut, -r),
            (r - cut, -r),
            (r, -r + cut),
            (r, r - cut),
            (r - cut, r),
            (-r + cut, r),
            (-r, r - cut),
            (-r, -r + cut),
        ]
    };
    t.slab(&plate(1.02, 0.22), hex(0xc7d2e4))
        .slab(&plate(0.82, 0.18), hex(0xf2f6fc))
        .bar(-0.40, 0.02, -0.20, 0.50, BLACK)
        .flat()
        .bar(0.20, 0.02, 0.40, 0.50, BLACK)
        .flat()
        .oval((0.0, -0.36), 0.20, 0.22, BLACK)
        .flat();
    fx.tool(t);
    // the plug: out of the ball, up, and in
    let hop = seg(s.since(-4.0), 0.12, 0.5 * s.beat);
    let out = seg(s.now, 0.35, 0.8);
    let from = polar(s.me, an, 0.6);
    let p = (
        lerp(lerp(from.0, c.0, hop), c.0 + 1.1 * s.dir(), eo(out)),
        lerp(lerp(from.1, c.1, hop), c.1 + 0.5, eo(out)),
    );
    let h = MID + 0.4 + 2.6 * bump(hop) + 2.2 * bump(out);
    if on > 0.3 {
        // its cable, a loop of slack in it, the current's lumps running to the ball
        let bend = polar(off(s.me, an, 1.6, 0.0), an - 1.5 * s.dir(), 1.5);
        let line: Vec<P> = (0..=16)
            .map(|i| {
                let u = f64::from(i) / 16.0;
                let (a, b) = (
                    (lerp(p.0, bend.0, u), lerp(p.1, bend.1, u)),
                    (lerp(bend.0, s.me.0, u), lerp(bend.1, s.me.1, u)),
                );
                (lerp(a.0, b.0, u), lerp(a.1, b.1, u))
            })
            .collect();
        let pts: Vec<(P, f64)> = (line.iter().enumerate())
            .map(|(i, &q)| {
                let u = i as f64 / 16.0;
                let lump = [-3.5, -3.0, -2.5, -0.5]
                    .iter()
                    .map(|b| {
                        let run = s.since(*b) / (0.5 * s.beat);
                        let d = (u - run) * 5.0;
                        if (0.0..1.15).contains(&run) {
                            (1.0 - d * d).max(0.0)
                        } else {
                            0.0
                        }
                    })
                    .fold(0.0, f64::max);
                (q, 0.15 + 0.22 * lump)
            })
            .collect();
        fx.pipe(MID - 0.3, &pts, mix(VOLT_LO, VOLT, 0.35), 0.3);
        // (its back to us as it sits in the wall, its two pins out ahead of it while it flies)
        let to_ball = angle(p, line[3]);
        let mut t = Tool::new(Place::facing(up(p, h), to_ball + PI / 2.0 + 2.0 * out * s.dir()).scaled(on, on));
        let pins = 0.62 * (1.0 - seg(hop, 0.8, 1.0) + seg(out, 0.0, 0.1)).min(1.0);
        for x in [-0.30, 0.30] {
            t.rod((x, -0.4), (x, -0.5 - pins), 0.10 * on, hex(0xe6ecf6)).metal();
        }
        t.slab(
            &[
                (-0.62, -0.62),
                (0.62, -0.62),
                (0.66, 0.10),
                (0.34, 0.56),
                (-0.34, 0.56),
                (-0.66, 0.10),
            ],
            hex(0x262d38),
        );
        for y in [0.62, 0.86, 1.10] {
            t.bar(-0.26, y - 0.09, 0.26, y + 0.09, hex(0x262d38));
        }
        t.bar(-0.34, -0.40, 0.34, -0.16, VOLT).flat();
        fx.tool(t);
    }
    let plugged = s.since(-3.5);
    fx.star(up(c, LOW), 1.9, VOLT, plugged, s.seed);
    fx.embers(up(c, 1.0), None, plugged, 0.5, 8, 6.0, VOLT, s.seed + 1);
    // the ball fills with current: it shakes harder and harder, arcs crawl round it
    let full = [-3.0, -2.5, -2.0]
        .iter()
        .map(|b| eo(s.since(*b) / 0.12) / 3.0)
        .sum::<f64>();
    let left = 1.0 - eo(seg(s.now, 0.0, 0.5));
    let jolt = [-3.0, -2.5, -2.0]
        .iter()
        .map(|b| fade(s.since(*b), 0.22))
        .fold(0.0, f64::max);
    let shake = 0.07 * full * left * sin(s.t * 83.0);
    let kick = fade(s.age, 0.3);
    fx.pose(
        s.who,
        Pose {
            off: (shake - 0.3 * kick * s.dir(), 0.0),
            size: 1.0 + 0.14 * jolt + 0.06 * full * left,
            white: 0.5 * jolt,
            glow: full * left,
            ..Pose::REST
        },
    );
    if full > 0.0 && left > 0.0 {
        let flick = (s.t * 14.0) as u64;
        for i in 0..(1.0 + 3.0 * full) as u64 {
            let a0 = rnd(s.seed + flick, i) * 2.0 * PI;
            let arc: Vec<P> = (0..=5)
                .map(|j| {
                    let r = 1.12 + 0.42 * rnd(s.seed + flick, 10 + 6 * i + j) * if j % 2 == 0 { 0.2 } else { 1.0 };
                    polar(s.me, a0 + 0.24 * j as f64, r)
                })
                .collect();
            volt(fx, MID + 0.6, &arc, 0.16, 0.08, left);
        }
        fx.pool(s.me, 2.6, VOLT, 0.7 * full * left);
    }
}

/// The feeler: it jumps on along the way a stretch every sixteenth, tries a wrong way, waits, goes on, and stops a hand's
/// breadth before whom it found.
fn feeler(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let steps = if shot.from_hit { 2.0 } else { 8.0 };
    let x = shot.u * steps;
    let u = ((x.floor() + eo(((x - x.floor()) * 2.6).min(1.0))) / steps).min(1.0 - 0.9 / shot.len.max(1.0));
    let way = shot.tail_at(u, 99.0);
    if way.len() < 2 {
        return;
    }
    let seed = s.seed + 40 * shot.i as u64;
    let line = zigzag(&way, 0.8, 0.42, seed);
    volt(fx, MID + 0.2, &line, 0.3, 0.2, 1.0);
    // the wrong ways it tries: out quickly, and drawn in again as it goes on
    for i in (2..line.len()).step_by(2) {
        let behind = (line.len() - 1 - i) as f64;
        let k = (1.0 - behind / 5.0).max(0.0);
        if k > 0.0 && dist(line[i], shot.at(1.0).0) > 2.6 {
            let side = if rnd(seed, i as u64) > 0.5 { 1.0 } else { -1.0 };
            let an = angle(line[i - 1], line[i]) + side * 0.9;
            let long = (1.3 + 1.1 * rnd(seed, 70 + i as u64)) * k;
            let (p, q) = (polar(line[i], an, 0.55 * long), polar(line[i], an - side * 0.5, long));
            volt(fx, MID + 0.1, &[line[i], p, q], 0.18, 0.06, 1.0);
        }
    }
    let head = line[line.len() - 1];
    let live = 0.8 + 0.25 * sin(s.t * 61.0);
    let mut t = Tool::new(Place::facing(up(head, MID + 0.4), s.t * 9.0));
    let spikes: Vec<P> = (0..12)
        .map(|i| {
            let r = if i % 2 == 0 { 0.62 } else { 0.24 };
            polar((0.0, 0.0), f64::from(i) * PI / 6.0, r * live)
        })
        .collect();
    t.slab(&spikes, VOLT).flat().dot((0.0, 0.0), 0.22 * live, WHITE).flat();
    fx.tool(t);
    fx.pool(head, 2.4, VOLT, 0.7);
}

/// The stroke comes down the way the feeler found, thick as an arm, and jumps to another shape twice before it is gone.
fn stroke(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let now = s.now - (s.age - shot.age);
    const LASTS: f64 = 0.27;
    if now >= LASTS {
        return;
    }
    let way = shot.tail_at(1.0, 99.0);
    if way.len() < 2 {
        return;
    }
    let left = 1.0 - ei(now / LASTS);
    let flick = (now * 15.0) as u64;
    let thick = if shot.from_hit { 0.5 } else { 0.72 };
    let line = zigzag(&way, 0.95, 0.5, s.seed + 40 * shot.i as u64 + 7 * flick);
    volt(fx, MID + 0.3, &line, thick * left, 0.8 * thick * left, 1.0);
    for i in (2..line.len()).step_by(3) {
        let side = if rnd(s.seed + flick, i as u64) > 0.5 { 1.0 } else { -1.0 };
        let an = angle(line[i - 1], line[i]) + side * 0.8;
        let p = polar(line[i], an, 0.8);
        volt(
            fx,
            MID + 0.2,
            &[line[i], p, polar(p, an - side * 0.7, 0.7)],
            0.3 * left,
            0.06,
            1.0,
        );
    }
    for i in 0..3 {
        let (p, _) = shot.at(f64::from(i) / 2.0);
        fx.flash(up(p, 2.2), VOLT, 1.0, 2.6, now);
    }
}

/// How long the ball is seen through by the shock, and how long its skeleton is out of it, seconds.
const XRAY_S: f64 = 0.20;
const OUT_S: f64 = 0.62;

/// Whom the lightning strikes: a black star with green points, the ball an X-ray; then its skeleton hops out of it, hangs
/// there, and drops in again.
fn shocked(fx: &mut Fx, s: &Strike, b: &Blow) {
    let seed = s.seed + 11 * b.i as u64;
    black_star(fx, b.at, 3.3, b.now, colour(s, b, Some(VOLT)), seed);
    if b.shielded {
        // the dome takes it: it crawls round it and runs off
        let flick = (b.now * 16.0) as u64;
        if b.now < 0.4 {
            for i in 0..4u64 {
                let a0 = rnd(seed + flick, i) * 2.0 * PI;
                let arc: Vec<P> = (0..=6u64)
                    .map(|j| {
                        polar(
                            b.at,
                            a0 + 0.22 * j as f64,
                            1.7 + 0.5 * rnd(seed + flick, 20 + 7 * i + j),
                        )
                    })
                    .collect();
                volt(fx, MID + 0.6, &arc, 0.24, 0.1, 1.0 - b.now / 0.4);
            }
        }
        return;
    }
    let stance = &STANCES[(s.seed as usize + b.i) % STANCES.len()];
    let xray = b.now < XRAY_S && ((b.now * 30.0) as u64 % 4) < 3;
    if xray && !b.popped {
        let mut t = Tool::new(Place::facing(up(b.at, MID + 0.2), 0.0));
        t.dot((0.0, 0.0), 1.06, VOLT).flat().dot((0.0, 0.0), 0.96, BLACK).flat();
        fx.tool(t);
        let shiver = 0.05 * sin(s.t * 130.0);
        skeleton(
            fx,
            up((b.at.0 + shiver, b.at.1 + 0.02), MID + 0.3),
            0.80,
            0.0,
            stance,
            shiver * 6.0,
        );
        return;
    }
    let out = seg(b.age, 0.03, OUT_S);
    if out > 0.0 && out < 1.0 {
        let high = bump(out);
        let p = (b.at.0 + 0.25 * rnd2(seed, 3) * high, b.at.1 - 2.75 * high);
        let kick = sin(b.age * 38.0) * (1.0 - out);
        skeleton(
            fx,
            up(p, MID + 0.6 + 2.2 * high),
            0.8 + 0.35 * high,
            0.3 * rnd2(seed, 4) * high,
            stance,
            kick,
        );
        if !b.popped {
            // what it left behind sags
            fx.pose(
                b.ball,
                Pose {
                    squash: -0.12 * high,
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        }
    }
    let back = b.age - OUT_S;
    if b.popped {
        homeless(fx, b, back, seed);
        return;
    }
    if back >= 0.0 {
        fx.pose(
            b.ball,
            Pose {
                size: 1.0 + 0.12 * ring(back + 0.03, 4.0, 0.4),
                squash: -0.16 * fade(back, 0.15),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    smoke(fx, b.at, b.age, 3, seed);
}

/// When the skeleton of a popped ball understands, in seconds after it came down.
const AWAY_S: f64 = 0.95;

/// Of a ball that popped nothing is left to drop back into: its skeleton comes down on the bare page, `t` seconds ago,
/// looks left, looks right, looks at us, and falls to a heap of bones.
fn homeless(fx: &mut Fx, b: &Blow, t: f64, seed: u64) {
    if t < 0.0 {
        return;
    }
    let k = 0.8;
    if t < AWAY_S {
        let give = fade(t, 0.12);
        let look =
            seg(t, 0.40, 0.44) - 2.0 * seg(t, 0.20, 0.24) * (1.0 - seg(t, 0.40, 0.44)) * 0.5 - seg(t, 0.62, 0.66);
        let jaw = eo(seg(t, 0.70, 0.76));
        let at = up((b.at.0, b.at.1 + 0.25 * give), MID + 0.4);
        let mut tool = Tool::new(Place::facing(at, 0.0).scaled(k * (1.0 + 0.2 * give), k * (1.0 - 0.3 * give)));
        bones(&mut tool, k, &LOST, 0.0, (look, jaw));
        fx.tool(tool);
        return;
    }
    let u = t - AWAY_S;
    let mut tool = Tool::new(Place::facing(up(b.at, MID + 0.4), 0.0).scaled(k, k));
    heap(&mut tool, k, u, seed);
    fx.tool(tool);
    fx.dust((b.at.0, b.at.1 + 0.6), 0.9, seg(u, 0.06, 0.55), seed + 8);
}

/// A heap of bones, `u` seconds after it stood upright.
fn heap(t: &mut Tool, k: f64, u: f64, seed: u64) {
    let down = ei(seg(u, 0.0, 0.13));
    let hop = |from: f64, high: f64| {
        high * bump(seg(u, from, from + 0.2)) + 0.35 * high * bump(seg(u, from + 0.2, from + 0.32))
    };
    // ribs and small bones roll away
    for i in 0..5u64 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let far = eo(seg(u, 0.05, 0.4)) * (0.75 + 0.5 * rnd(seed, 40 + i));
        let c = (
            side * far,
            lerp(0.35 - 0.2 * i as f64, -0.78 - 0.12 * rnd(seed, 50 + i), down) + hop(0.13, 0.5 * rnd(seed, 60 + i)),
        );
        let an = 0.5 * rnd2(seed, 70 + i) + 2.0 * side * (1.0 - eo(seg(u, 0.0, 0.4)));
        let (p, q) = (polar(c, an, -0.24), polar(c, an, 0.24));
        t.rod(p, q, 0.06 * k, BONE);
    }
    for (side, from) in [(1.0, 0.1), (-1.0, -0.3)] {
        let y = lerp(from, -0.62, down) + hop(0.13, 0.16);
        let lean = side * lerp(1.2, 0.30, down);
        let (p, q) = (polar((0.0, y), lean, -0.62), polar((0.0, y), lean, 0.62));
        t.rod(p, q, 0.085 * k, BONE);
        for e in [p, q] {
            t.dot((e.0, e.1 + 0.07), 0.12 * k, BONE)
                .dot((e.0, e.1 - 0.07), 0.12 * k, BONE);
        }
    }
    let y = lerp(0.80, -0.22, ei(seg(u, 0.03, 0.17))) + hop(0.17, 0.42);
    skull(t, k, (0.0, y), 0.30 * eo(seg(u, 0.17, 0.5)), (0.0, 0.0));
}

/// What stays of a ball the lightning popped: its bones, flat on the page.
fn graves(fx: &mut Fx, s: &Strike) {
    let a = 0.85 * seg(s.b, 3.9, 4.4);
    for b in s.blows.iter().filter(|b| b.popped && !b.shielded) {
        if a <= 0.0 || !fx.seen(b.at, 2.0) {
            continue;
        }
        let old = mix(BONE, hex(0x9a8c6c), 0.35);
        let p = |x: f64, y: f64| (b.at.0 + 0.8 * x, b.at.1 - 0.8 * y);
        let mut pen = fx.paper();
        for (more, col) in [(0.09, INK), (0.0, old)] {
            for lean in [0.30, -0.30] {
                let (e0, e1) = (polar((0.0, -0.62), lean, -0.62), polar((0.0, -0.62), lean, 0.62));
                pen.line(p(e0.0, e0.1), p(e1.0, e1.1), 0.14 + 2.0 * more, col, a);
                for e in [e0, e1] {
                    pen.disc(p(e.0, e.1 + 0.07), 0.10 + more, col, a)
                        .disc(p(e.0, e.1 - 0.07), 0.10 + more, col, a);
                }
            }
        }
        for (more, col) in [(0.09, INK), (0.0, old)] {
            pen.disc(p(0.0, -0.20), 0.27 + more, col, a)
                .disc(p(0.06, -0.48), 0.14 + more, col, a);
        }
        pen.disc(p(-0.13, -0.20), 0.085, INK, a)
            .disc(p(0.15, -0.28), 0.085, INK, a);
    }
}

// ---- DISTORTION: every enemy is a knob on its amp, and all of them go past the end

/// A dial's first mark points down to the left, each next one a step on; the eleventh is past the end of the scale.
const ZERO: f64 = 2.36;
const NOTCH: f64 = 0.471;
/// The scale's hotter end.
const YELLOW: Col = hex(0xffe23a);
const ORANGE: Col = hex(0xff8a1e);

fn notch(i: f64) -> f64 {
    ZERO + NOTCH * i
}

/// An amp's dial round the ball at `c`, `k` of it there, turned up to `val` of 10; the mark past its end stands as far
/// out as `past` says.
fn dial(fx: &mut Fx, c: P, k: f64, val: f64, past: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, 0.35), 0.0).scaled(k, k));
    let at = |an: f64, r: f64| (cos(an) * r, -sin(an) * r);
    let mark = |i: f64, r0: f64, r1: f64, w: f64| {
        let an = notch(i);
        let side = 0.5 * w;
        let (p, q) = (at(an, r0), at(an, r1));
        let (sx, sy) = (sin(an) * side, cos(an) * side);
        [
            (p.0 + 0.7 * sx, p.1 + 0.7 * sy),
            (q.0 + sx, q.1 + sy),
            (q.0 - sx, q.1 - sy),
            (p.0 - 0.7 * sx, p.1 - 0.7 * sy),
        ]
    };
    if past > 0.0 {
        t.slab(&mark(11.0, 1.5, 2.2 + 1.0 * past, 0.62), ORANGE)
            .slab(&mark(11.0, 1.5, 2.0 + 1.0 * past, 0.26), YELLOW)
            .flat();
    }
    t.oval((0.0, 0.0), 2.16, 2.16, hex(0xaeb9cc)).metal();
    t.oval((0.0, 0.0), 2.02, 2.02, BLACK).flat();
    for i in 0..=10 {
        let x = f64::from(i);
        let lit = val >= x - 0.02;
        let col = match (lit, i) {
            (false, _) => hex(0x3d4757),
            (_, 0..=6) => VOLT,
            (_, 7..=8) => YELLOW,
            _ => ORANGE,
        };
        t.slab(&mark(x, 1.40, 1.58 + 0.034 * x, 0.18 + 0.024 * x), col).flat();
    }
    fx.tool(t);
}

/// The milled skirt of a knob round the ball at `c`, and its pointer, turned up to `val`.
fn skirt(fx: &mut Fx, c: P3, k: f64, val: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(c, 0.0).scaled(k, k));
    let an = notch(val);
    let at = |d: f64, r: f64| (cos(an + d) * r, -sin(an + d) * r);
    let milled: Vec<P> = (0..40)
        .map(|i| at(f64::from(i) * PI / 20.0, if i % 2 == 0 { 1.28 } else { 1.17 }))
        .collect();
    t.slab(&milled, hex(0x5a667c));
    t.slab(&[at(-0.24, 1.0), at(0.0, 1.86), at(0.24, 1.0)], WHITE);
    fx.tool(t);
}

/// A square wave from `from` along `way`, `long` of it and its front at the far end: right angles only, `amp` high at its
/// front, `w` thick.
fn square_wave(fx: &mut Fx, from: P, way: f64, long: f64, amp: f64, w: f64) {
    const HALF: f64 = 0.85;
    if long < 0.3 {
        return;
    }
    let mut t = Tool::new(Place::along(up(from, MID + 0.2), way));
    let n = (long / HALF).ceil() as i32;
    for (r, col) in [(0.5 * w, VOLT), (0.18 * w, WHITE)] {
        for i in 0..n {
            // (counted from its front, so that it runs as one piece)
            let (x1, x0) = (long - HALF * f64::from(i), (long - HALF * f64::from(i + 1)).max(0.0));
            let high = |x: f64| amp * (0.35 + 0.65 * seg(x, 0.0, 4.0));
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let y = side * high(x0);
            t.bar(x0 - r, y - r, x1 + r, y + r, col).flat();
            if i > 0 {
                let y1 = -side * high(x1);
                t.bar(x1 - r, y.min(y1) - r, x1 + r, y.max(y1) + r, col).flat();
            }
        }
    }
    fx.tool(t);
}

fn distortion(fx: &mut Fx, s: &Strike) {
    fx.dim(0.35 * eo(s.on(-4.0, -2.5)) * (1.0 - eo(s.on(2.0, 3.4))));
    // the wind-up: it turns itself up, a stretch on every eighth, and past the end as it lets go
    let own = pop(s.on(-4.0, -3.75)) * (1.0 - ei(s.on(0.6, 1.2)));
    let steps = [(-3.5, 3.0), (-3.0, 6.0), (-2.5, 9.0), (-2.0, 11.3)];
    let mut val = 0.0;
    let mut click: f64 = 0.0;
    for (b, to) in steps {
        let since = s.since(b);
        val = lerp(val, to, pop(seg(since, -0.03, 0.09)));
        click = click.max(fade(since, 0.25));
    }
    let loud = seg(val, 0.0, 11.0);
    let buzz = if val > 10.5 { 0.25 * sin(s.t * 90.0) } else { 0.0 };
    dial(fx, s.me, own, val + buzz, pop(seg(s.since(-2.0), 0.0, 0.12)));
    skirt(fx, up(s.me, 0.5), own, val + buzz);
    fx.pose(
        s.who,
        Pose {
            off: (0.05 * loud * own * sin(s.t * 77.0), 0.0),
            size: 1.0 + 0.16 * click * loud,
            roll: 27.0 * val.min(11.3) * seg(own, 0.0, 0.5),
            glow: loud * own,
            ..Pose::REST
        },
    );
    for (b, to) in steps {
        fx.shock(s.me, 2.8 + 0.12 * to, seg(s.since(b), 0.0, 0.3), VOLT);
    }
    for shot in &s.shots {
        let now = s.now - (s.age - shot.age);
        if shot.gone >= 0.0 && now < 0.3 {
            let (p, q) = (shot.at(0.0).0, shot.at(1.0).0);
            let long = shot.len * if shot.flies() { shot.u } else { 1.0 };
            let left = 1.0 - ei(seg(now, 0.08, 0.3));
            let amp = if shot.from_hit { 0.62 } else { 0.95 };
            square_wave(fx, p, angle(p, q), long, amp, 0.55 * left);
            fx.pool(shot.head, 2.4, VOLT, 0.6 * left);
        }
    }
    for b in &s.blows {
        cranked(fx, s, b);
    }
}

/// An enemy as the knob of its own dial: set up before the wave gets there, cranked round past the end as it lands, and
/// run back to nothing at the turn's end.
fn cranked(fx: &mut Fx, s: &Strike, b: &Blow) {
    let lead = if b.slot == 0 { 1.4 } else { 0.62 } * s.beat;
    let there = pop(seg(b.age, -lead, 0.35 - lead));
    let gone = ei(seg(b.age, 2.35 * s.beat, 2.8 * s.beat));
    let k = there * (1.0 - gone);
    if k < 0.05 {
        return;
    }
    if b.shielded {
        let k = k * (1.0 - eo(seg(b.age, 0.0, 0.2)));
        dial(fx, b.at, k, 0.0, 0.0);
        skirt(fx, up(b.at, 0.5), k, 0.0);
        return;
    }
    let up_ = ei(seg(b.now, -0.17, 0.0));
    let down = seg(b.age, 1.35 * s.beat, 2.3 * s.beat);
    let mad = up_ * (1.0 - seg(b.age, 0.9 * s.beat, 1.35 * s.beat));
    let val = 11.4 * up_ * (1.0 - (11.0 * down).floor() / 11.0) + 0.3 * mad * sin(s.t * 96.0);
    dial(
        fx,
        b.at,
        k,
        val,
        pop(seg(b.now, -0.03, 0.08)) * (1.0 - seg(down, 0.0, 0.1)),
    );
    let col = colour(s, b, Some(VOLT));
    let seed = s.seed + 13 * b.i as u64;
    if (0.0..0.55).contains(&b.now) {
        // two square shocks, out in hard steps
        let step = (b.now * 15.0).floor();
        for j in 0..2 {
            let on = step - f64::from(2 * j);
            if (0.0..4.0).contains(&on) {
                let r = 2.35 + 0.7 * f64::from(j) + 0.12 * on;
                let sq: Vec<(P, f64)> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)]
                    .into_iter()
                    .map(|(x, y)| ((b.at.0 + r * x, b.at.1 + r * y), 0.16 - 0.03 * on))
                    .collect();
                fx.band(LOW - 0.2, sq, col, 0.5, true, 1.0);
            }
        }
        // and it breaks up into blocks
        let u = step / 8.0;
        let mut t = Tool::new(Place::facing(up(b.at, MID + 0.5), 0.0));
        for i in 0..14u64 {
            let an = (i as f64 + 0.7 * rnd(seed, i)) * PI / 7.0;
            let far = 1.7 + (0.6 + 2.2 * rnd(seed, 20 + i)) * eo(u);
            let r = (0.12 + 0.13 * rnd(seed, 40 + i)) * (1.0 - 0.6 * u);
            let (x, y) = (cos(an) * far, sin(an) * far - 1.4 * u * u);
            let c = [col, WHITE, BLACK, b.glass, YELLOW][i as usize % 5];
            t.bar(x - r, y - r, x + r, y + r, c).flat();
        }
        fx.tool(t);
    }
    if b.popped {
        skirt(fx, up(b.at, 0.7), k, val);
        return;
    }
    // it is turned with its knob, shakes itself to pieces at the top, and comes off on its spring
    let shake = 0.16
        * mad
        * if ((s.t * 30.0) as u64).is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
    let loose = b.age - 0.8 * s.beat;
    let sprung = pop(seg(loose, 0.0, 0.12)) * (1.0 - ei(seg(loose, 1.1 * s.beat, 1.45 * s.beat)));
    let lean = -PI / 2.0 + 0.9 * rnd2(seed, 5) + 0.75 * ring(loose, 3.2, 1.3 * s.beat);
    let by = polar((0.0, 0.0), lean, 2.0 * sprung);
    let knob = (b.at.0 + by.0, b.at.1 + by.1);
    if sprung > 0.05 {
        let mut t = Tool::new(Place::facing(up(b.at, 0.4), 0.0));
        t.oval((0.0, 0.0), 1.1, 1.1, hex(0x2b3342))
            .oval((0.0, 0.0), 0.5, 0.5, INK)
            .flat();
        fx.tool(t);
        let coil: Vec<(P, f64)> = (0..=9)
            .map(|i| {
                let side = match i {
                    0 | 9 => 0.0,
                    _ if i % 2 == 0 => 0.55,
                    _ => -0.55,
                };
                (off(along(b.at, knob, f64::from(i) / 9.0), lean, 0.0, side), 0.12)
            })
            .collect();
        fx.pipe(0.6, &coil, hex(0xd5dbe6), 0.5);
    }
    skirt(fx, up(knob, 0.7 + 0.6 * sprung), k, val);
    fx.pose(
        b.ball,
        Pose {
            off: (shake + by.0, by.1),
            lift: 2.2 * sprung,
            squash: 0.13 * mad * sin(s.t * 45.0),
            way: 0.0,
            roll: 27.0 * val,
            ..Pose::REST
        },
    );
    smoke(fx, b.at, b.age - 0.5 * s.beat, 4, seed);
}

/// What the distortion leaves: each dial's scale burnt into the page, the mark past its end too.
fn dials(fx: &mut Fx, s: &Strike) {
    for b in s.blows.iter().filter(|b| !b.shielded) {
        let a = seg(b.age, 0.1, 0.5);
        if a <= 0.0 || !fx.seen(b.at, 3.5) {
            continue;
        }
        let mut pen = fx.paper();
        for i in 0..=11 {
            let x = f64::from(i);
            let an = notch(x);
            let long = if i == 11 { 1.1 } else { 0.24 + 0.05 * x };
            let col = if i == 11 { hex(0x8a3a10) } else { hex(0x2c2a24) };
            pen.line(
                polar(b.at, an, 1.5),
                polar(b.at, an, 1.5 + long),
                0.15 + 0.02 * x,
                col,
                0.62 * a,
            );
        }
    }
}

// ---- TAPPING: a bony hand reaches over the page and drums its fingers on the enemy, bored; then it throws the horns

/// How a finger is held: 0 flat on what it taps to 1 raised; 0 stretched to 1 folded into the palm.
#[derive(Clone, Copy)]
struct Finger {
    up: f64,
    fold: f64,
}

/// Where each finger's knuckle lies before the wrist and how far it reaches, the little one first.
const KNUCKLES: [P; 4] = [(1.35, -0.92), (1.62, -0.36), (1.68, 0.24), (1.54, 0.82)];
const TIPS: [P; 4] = [(3.05, -1.16), (3.72, -0.44), (3.88, 0.30), (3.52, 1.02)];
/// From the wrist to the tips' middle, stretched.
const REACH: f64 = 3.65;

/// A bone from `p` to `q`, `r` thick, a knob at each end.
fn bone(t: &mut Tool, p: P, q: P, r: f64) {
    t.rod(p, q, r, BONE).dot(p, 1.32 * r, BONE).dot(q, 1.32 * r, BONE);
}

/// A skeleton's hand, its wrist at `wrist` and pointing at `way`, in a cuff of black leather with spikes: `k` its size,
/// its thumb out by `thumb` or laid across the palm (0).
fn hand(fx: &mut Fx, wrist: P3, way: f64, k: f64, fingers: &[Finger; 4], thumb: f64) {
    let mut t = Tool::new(Place::along(wrist, way).scaled(k, k));
    let r = 0.17 * k;
    // the thumb first when it is out, last when it lies over the fingers
    let bones = |t: &mut Tool| {
        let (a, b, c) = (
            (0.42, 0.62),
            (lerp(1.35, 1.25, thumb), lerp(0.55, 1.62, thumb)),
            (lerp(1.55, 2.05, thumb), lerp(-0.42, 2.02, thumb)),
        );
        bone(t, a, b, 1.05 * r);
        bone(t, b, c, 0.9 * r);
    };
    if thumb > 0.4 {
        bones(&mut t);
    }
    for (i, f) in fingers.iter().enumerate() {
        let (n, tip) = (KNUCKLES[i], TIPS[i]);
        t.rod((0.25, 0.30 * n.1), n, 0.9 * r, BONE);
        // (raised, it is seen shorter and thicker; folded, its middle joint stands out and its tip comes back)
        let long = 1.0 - 0.40 * f.up * (1.0 - f.fold) - 0.62 * f.fold;
        let to = |u: f64| (lerp(n.0, tip.0, u * long), lerp(n.1, tip.1, u * long));
        let thick = r * (1.0 + 0.30 * f.up);
        let (j1, j2, j3) = (to(0.46), to(0.78), to(1.0));
        if f.fold > 0.5 {
            bone(&mut t, n, to(1.0), 1.1 * thick);
            bone(&mut t, to(1.0), (n.0 - 0.1, n.1), 0.95 * thick);
        } else {
            bone(&mut t, n, j1, thick);
            bone(&mut t, j1, j2, 0.92 * thick);
            bone(&mut t, j2, j3, (0.84 + 0.25 * f.up) * thick);
        }
        if i == 1 {
            // its ring
            let (a, b) = (to(0.20), to(0.30));
            t.rod((a.0, a.1 - 0.26), (a.0, a.1 + 0.26), 0.10 * k, hex(0xc9d2e2))
                .metal();
            t.oval(((a.0 + b.0) / 2.0, b.1), 0.17, 0.17, VOLT);
        }
    }
    if thumb <= 0.4 {
        bones(&mut t);
    }
    // the wrist's small bones, and the cuff over it
    t.oval((0.30, 0.0), 0.34, 0.60, BONE);
    t.bar(-0.95, -0.86, 0.10, 0.86, hex(0x232833));
    for y in [-0.62, -0.02, 0.58] {
        t.slab(
            &[(-0.62, y - 0.24), (-0.22, y - 0.24), (-0.42, y + 0.30)],
            hex(0xdfe6f2),
        )
        .metal();
    }
    for side in [-1.0, 1.0] {
        let y = 0.86 * side;
        t.slab(&[(-0.72, y), (-0.16, y), (-0.44, y + 0.52 * side)], hex(0xdfe6f2))
            .metal();
    }
    fx.tool(t);
}

/// The arm from the shooter to `wrist`: one long bone to the elbow, two from there on.
fn arm(fx: &mut Fx, s: &Strike, wrist: P, way: f64, k: f64) {
    let elbow = off(wrist, way, -3.0 * k, 0.0);
    let mut t = Tool::new(Place::page(LOW));
    let r = 0.24 * k;
    if dist(s.me, elbow) > 0.4 {
        bone(&mut t, s.me, elbow, 1.15 * r);
    }
    for side in [-0.26, 0.26] {
        bone(
            &mut t,
            off(elbow, way, 0.1, side * k),
            off(wrist, way, -0.4 * k, side * k),
            0.85 * r,
        );
    }
    t.dot(elbow, 1.5 * r, BONE);
    fx.tool(t);
}

fn tapping(fx: &mut Fx, s: &Strike) {
    fx.dim(0.18 * eo(s.on(-4.0, -2.5)) * (1.0 - eo(s.on(3.2, 4.0))));
    // when each of its taps lands and where its fingers come down for it
    let taps: Vec<(f64, P)> = (s.shots.iter())
        .filter(|shot| !shot.from_hit)
        .map(|shot| {
            let (p, way) = shot.at(1.0);
            (s.age - shot.age, off(p, way, 0.25, 0.0))
        })
        .collect();
    if taps.is_empty() {
        return;
    }
    let last = taps.last().map_or(0.0, |t| t.0);
    let to = |i: usize| taps[i.min(taps.len() - 1)].1;
    let next = taps.iter().position(|(at, _)| s.age < *at).unwrap_or(taps.len() - 1);
    let half = 0.5 * s.beat;
    let spot = if next > 0 {
        along(
            to(next - 1),
            to(next),
            eio(seg(s.age, taps[next].0 - half, taps[next].0 - 0.4 * half)),
        )
    } else {
        to(0)
    };
    let way = angle(s.me, spot);
    // out of the ball as a fist, its knuckles cracked twice; over the page; then up, for the horns
    let out = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(4.05, 4.45)));
    let reach = eio(s.on(-2.0, -0.45));
    let horns = eio(seg(s.age, last + 0.45 * half, last + 1.15 * half));
    let near = polar(s.me, way, 1.9);
    let over = polar(spot, way, -REACH);
    let sway = 0.16 * sin(s.t * 3.1);
    // (the horns go up beside whom it tapped, where everybody looks)
    let raised = off(polar(spot, way, -2.7), PI / 2.0, 1.4, 0.0);
    let bang = (0..4)
        .map(|i| fade(s.age - last - (1.4 + f64::from(i) * 0.5) * s.beat * 0.5, 0.2))
        .fold(0.0, f64::max);
    let wrist = along(along(near, over, reach), raised, horns);
    let wrist = (wrist.0, wrist.1 + 0.28 * bang * horns);
    let up_way = if s.dir() > 0.0 {
        -PI / 2.0 + 0.22
    } else {
        -PI / 2.0 - 0.22
    };
    let turned = turn(way + sway * (1.0 - reach), up_way, horns);
    let k = out;
    if k < 0.05 {
        return;
    }
    // the fingers: a fist that opens; then they come down one after the other, the little one first, on every beat
    let crack = [-3.5, -3.0].iter().map(|b| fade(s.since(*b), 0.3)).fold(0.0, f64::max);
    let open = pop(s.on(-2.6, -2.25));
    let fingers: [Finger; 4] = std::array::from_fn(|i| {
        let lag = 0.15 * s.beat * (3 - i) as f64;
        let mut up_: f64 = 1.0;
        for (at, _) in &taps {
            let since = s.age - (at - lag);
            let down = ei(seg(since, -0.06, 0.0)) * (1.0 - eo(seg(since, lag + 0.10, lag + 0.24)));
            up_ = up_.min(1.0 - down);
        }
        let fist = if i == 1 || i == 2 { horns } else { 0.0 };
        Finger {
            up: up_ * (1.0 - horns),
            fold: (1.0 - open).max(fist) * if s.b < -2.3 { 1.0 - 0.25 * crack } else { 1.0 },
        }
    });
    arm(fx, s, wrist, turned, k);
    let thumb = open * (1.0 - horns);
    hand(
        fx,
        up(wrist, MID + 0.9),
        turned,
        k * (1.0 + 0.10 * crack),
        &fingers,
        thumb,
    );
    let knock = crack.max(0.7 * bang * horns);
    fx.pose(
        s.who,
        Pose {
            off: (0.06 * crack * sin(s.t * 80.0), 0.24 * knock * horns),
            size: 1.0 + 0.08 * crack,
            squash: -0.16 * bang * horns,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    // a tick where each finger comes down, and the crack of its knuckles
    let place = Place::along(up(wrist, MID + 0.9), turned).scaled(k, k);
    for (n, (at, _)) in taps.iter().enumerate() {
        for (i, tip) in TIPS.iter().enumerate() {
            let since = s.age - (at - 0.15 * s.beat * (3 - i) as f64);
            if (0.0..0.09).contains(&since) && horns < 0.1 {
                tick(
                    fx,
                    up(place.point(*tip), MID + 1.2),
                    if i == 3 { 0.85 } else { 0.5 },
                    (n * 4 + i) as u64,
                );
            }
        }
    }
    if crack > 0.25 {
        for i in 0..5 {
            let an = turned - 1.1 + 0.55 * f64::from(i);
            let c = polar(wrist, turned, 1.5);
            let (r0, r1) = (2.0 + 0.5 * (1.0 - crack), 2.7 + 0.8 * (1.0 - crack));
            fx.band(
                MID + 1.0,
                vec![(polar(c, an, r0), 0.10), (polar(c, an, r1), 0.03)],
                VOLT,
                0.5,
                true,
                1.0,
            );
        }
    }
}

/// A small flash in the shape of a cross, `r` out: something hard has touched glass.
fn tick(fx: &mut Fx, at: P3, r: f64, seed: u64) {
    let pts: Vec<P> = (0..8)
        .map(|i| {
            polar(
                (0.0, 0.0),
                f64::from(i) * PI / 4.0 + 0.5 * rnd(seed, 1),
                if i % 2 == 0 { r } else { 0.28 * r },
            )
        })
        .collect();
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.slab(&pts, WHITE).flat();
    fx.tool(t);
}

/// What the tapping leaves: the print of a bony hand burnt into the paper, throwing the horns.
fn horns_mark(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first() else { return };
    let a = 0.72 * seg(m.age, 3.6 * s.beat, 4.2 * s.beat);
    let c = off(m.at, s.way, -2.4, 0.0);
    if a <= 0.0 || !fx.seen(c, 3.0) {
        return;
    }
    let place = Place::facing(up((c.0, c.1 + 1.0), 0.0), 0.18 * s.dir()).scaled(0.62, 0.62);
    // (its fingers point up the page: x across them, y along)
    let at = |p: P| place.point((p.1 * s.dir(), p.0));
    let burnt = hex(0x3b2417);
    let mut pen = fx.paper();
    for (i, (n, tip)) in KNUCKLES.into_iter().zip(TIPS).enumerate() {
        let folded = i == 1 || i == 2;
        pen.stroke(&[at((0.3, 0.3 * n.1)), at(n)], 0.17, 0.17, burnt, a);
        let to = |u: f64| (lerp(n.0, tip.0, u), lerp(n.1, tip.1, u));
        let joints: &[f64] = if folded { &[0.0, 0.34] } else { &[0.0, 0.46, 0.78, 1.0] };
        for q in joints.windows(2) {
            pen.stroke(&[at(to(q[0] + 0.05)), at(to(q[1] - 0.05))], 0.24, 0.20, burnt, a);
        }
        for u in joints {
            pen.disc(at(to(*u)), 0.17, burnt, a);
        }
    }
    pen.stroke(
        &[at((0.5, 0.62)), at((1.3, 0.5)), at((1.6, -0.42))],
        0.24,
        0.2,
        burnt,
        a,
    )
    .oval(at((0.25, 0.0)), 0.40, 0.22, 0.0, burnt, a);
}

// ---- GUITAR SMASH: the whole guitar, over its head and down

/// The lacquer of its instrument, and the pale wood inside.
const LACQUER: Col = hex(0xf6d022);
const WOOD: Col = hex(0xf2dcae);
const EBONY: Col = hex(0x1d1b24);
const STEEL: Col = hex(0xd8dfec);
/// Its body's edge, seen from above with the neck to the right: along the upper side to the neck, and back along the
/// lower one; and the line it breaks along.
const UPPER: [P; 11] = [
    (0.0, 0.0),
    (0.05, 0.95),
    (0.50, 1.62),
    (1.20, 1.80),
    (1.95, 1.42),
    (2.60, 1.34),
    (3.30, 1.60),
    (4.05, 1.66),
    (4.22, 1.30),
    (3.55, 0.92),
    (3.20, 0.38),
];
const LOWER: [P; 11] = [
    (3.20, -0.38),
    (3.45, -0.85),
    (3.95, -1.12),
    (3.82, -1.48),
    (3.10, -1.52),
    (2.50, -1.32),
    (1.90, -1.42),
    (1.15, -1.82),
    (0.45, -1.62),
    (0.05, -0.95),
    (0.0, 0.0),
];
const BREAK: [P; 7] = [
    (3.20, 0.05),
    (2.70, 0.30),
    (2.15, -0.24),
    (1.55, 0.26),
    (1.00, -0.22),
    (0.45, 0.20),
    (0.0, 0.0),
];
/// Where its middle is on that page, how far its neck reaches past the joint.
const HEART: f64 = 1.9;
const JOINT: f64 = 3.2;

/// A half of its body: its edge and the break. `side` 1 is the upper one.
fn half_edge(side: f64) -> Vec<P> {
    let mut pts: Vec<P> = if side > 0.0 {
        smooth(&UPPER, 3)
    } else {
        smooth(&LOWER, 3)
    };
    if side > 0.0 {
        pts.extend(BREAK);
    } else {
        pts.extend(BREAK.iter().rev().skip(1));
    }
    pts.into_iter().map(|p| (p.0 - HEART, p.1)).collect()
}

/// What sits on the body, on the upper half (`side` 1), the lower one (-1) or both (0).
fn fittings(t: &mut Tool, k: f64, side: f64) {
    let lo: f64 = if side > 0.0 { 0.12 } else { -1.0 };
    let hi: f64 = if side < 0.0 { -0.12 } else { 1.0 };
    let mut plate: Vec<P> = Vec::new();
    if side >= 0.0 {
        plate.extend([(0.95, lo.max(0.0)), (1.25, 0.66), (2.95, 0.74), (3.15, lo.max(0.30))]);
    }
    if side <= 0.0 {
        plate.extend([(3.15, hi.min(-0.35)), (2.90, -0.98), (1.80, -1.05), (0.90, -0.80)]);
        if side < 0.0 {
            plate.push((0.95, hi));
        }
    }
    let plate: Vec<P> = plate.into_iter().map(|p| (p.0 - HEART, p.1)).collect();
    t.slab(&plate, EBONY);
    for (x, w, col) in [(0.72, 0.13, STEEL), (1.52, 0.14, WHITE), (2.52, 0.14, WHITE)] {
        t.bar(x - w - HEART, lo.max(-0.52), x + w - HEART, hi.min(0.52), col)
            .metal();
    }
    if side <= 0.0 {
        for (x, y) in [(0.55, -1.12), (1.00, -1.38)] {
            t.dot((x - HEART, y), 0.17 * k, STEEL).metal();
        }
    }
}

/// Its neck from `x0` on: ebony, frets, dots, and the headstock with its pegs.
fn neck(t: &mut Tool, k: f64, x0: f64) {
    let o = |x: f64| x - HEART;
    for x in [7.6, 8.0, 8.4] {
        t.dot((o(x), 0.62), 0.14 * k, STEEL).dot((o(x), -0.52), 0.14 * k, STEEL);
    }
    let head = [
        (7.15, -0.22),
        (7.45, -0.42),
        (8.55, -0.32),
        (8.88, 0.06),
        (8.62, 0.54),
        (7.50, 0.36),
        (7.15, 0.22),
    ];
    t.slab(&head.map(|p| (o(p.0), p.1)), LACQUER);
    t.slab(&[(o(x0), -0.29), (o(7.2), -0.22), (o(7.2), 0.22), (o(x0), 0.29)], EBONY);
    for i in 0..8 {
        let x = 3.7 + 0.45 * f64::from(i);
        t.bar(o(x) - 0.03, -0.25, o(x) + 0.03, 0.25, STEEL).flat();
        if i % 2 == 1 {
            t.dot((o(x) - 0.22, 0.0), 0.075 * k, WHITE).flat();
        }
    }
}

/// The whole guitar, its body's middle at `at`, its neck running off at `roll`.
fn guitar(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let mut edge: Vec<P> = smooth(&UPPER, 3);
    edge.extend(smooth(&LOWER, 3));
    let edge: Vec<P> = edge.into_iter().map(|p| (p.0 - HEART, p.1)).collect();
    t.slab(&edge, LACQUER);
    fittings(&mut t, k, 0.0);
    neck(&mut t, k, 3.0);
    for y in [-0.13, 0.0, 0.13] {
        t.rod((0.75 - HEART, y), (7.4 - HEART, 0.8 * y), 0.02 * k, hex(0xf4f7fc))
            .flat();
    }
    fx.tool(t);
}

/// Where the wreck comes to lie: the middle it broke on, the way it came down, its size, and the place its neck sticks.
struct Wreck {
    c: P,
    way: f64,
    k: f64,
    neck: P,
}

fn wreck(s: &Strike) -> Option<Wreck> {
    let shot = s.shots.first()?;
    let (touch, way) = shot.at(1.0);
    let c = match shot.on {
        On::Ball | On::Dome => off(touch, way, 1.0, 0.0),
        On::Note | On::Page => touch,
    };
    let way = angle(s.me, c);
    let k = (dist(s.me, c) / 6.4).clamp(0.9, 1.2);
    let mut w = Wreck { c, way, k, neck: c };
    // the neck comes down where neither it nor its foot stands on a ball or on a half
    let halves = [half_at(&w, 1.0, 1.0).0, half_at(&w, -1.0, 1.0).0];
    let lean = neck_way(s);
    let room = |foot: P| {
        let near = |p: P, all: &mut dyn Iterator<Item = P>| all.map(|q| dist(p, q)).fold(9.0, f64::min);
        let along = (0..=3)
            .map(|i| polar(foot, lean, 1.8 * k * f64::from(i)))
            .map(|p| near(p, &mut s.foes.iter().chain(&s.mates).map(|b| b.at)))
            .fold(9.0, f64::min);
        let edge = foot.0.min(s.page.0 - foot.0).min(foot.1 - 1.0).min(s.page.1 - foot.1);
        (along - 1.5)
            .min(near(foot, &mut halves.into_iter()) - 2.0)
            .min(edge)
            .min(1.2)
            - 0.1 * dist(foot, c)
    };
    w.neck = (0..16)
        .flat_map(|i| [2.8, 4.0].map(|r| polar(c, way + f64::from(i) * PI / 8.0, r)))
        .max_by(|a, b| room(*a).total_cmp(&room(*b)))?;
    Some(w)
}

/// How far round its ball it lifts the guitar before it swings, from its way to the enemy: as far back as the page has
/// room for a guitar.
fn lifted(s: &Strike, w: &Wreck) -> f64 {
    let room = |a: f64| {
        let p = polar(s.me, w.way + a, 5.4 * w.k);
        let edge = p.0.min(s.page.0 - p.0).min(p.1 - 1.0).min(s.page.1 - p.1);
        edge.min(2.2) + 0.5 * a.abs() + 0.1 * a.signum() * s.dir()
    };
    [2.7, 2.2, 1.8, 1.5, 1.2]
        .into_iter()
        .flat_map(|a| [a, -a])
        .max_by(|a, b| room(*a).total_cmp(&room(*b)))
        .unwrap_or(1.5)
}

/// Where a half of the body is, `u` of its way from the ball to where it lies: its middle, and its turn.
fn half_at(w: &Wreck, side: f64, u: f64) -> (P, f64) {
    let far = 0.62 + 2.2 * eo(u);
    let on = 0.55 * eo(u);
    // (its own upper side lies to the left of the way it came down)
    (
        off(w.c, w.way, on, side * far),
        w.way + PI - side * (0.10 + 0.75 * eo(u)),
    )
}

/// How the neck stands in the page.
fn neck_way(s: &Strike) -> f64 {
    -PI / 2.0 + 0.42 * s.dir()
}

fn smash(fx: &mut Fx, s: &Strike) {
    let Some(w) = wreck(s) else { return };
    fx.dim(0.45 * eo(s.on(-4.0, -2.5)) * (1.0 - eo(s.on(2.2, 3.6))));
    let far = dist(s.me, w.c);
    let dir = s.dir();
    if s.age < 0.0 {
        // out of the ball by its neck, two chords; up behind it, a false start; and over
        let out = pop(s.on(-4.0, -3.6));
        let raise = eio(s.on(-2.75, -2.15));
        let feint = bump(s.on(-1.75, -1.15));
        let swing = s.on(-0.66, 0.0).powf(2.3);
        let chord = [-3.5, -3.0].iter().map(|b| fade(s.since(*b), 0.3)).fold(0.0, f64::max);
        let back = lifted(s, &w);
        let held = w.way + back.signum() * (lerp(0.95, back.abs(), raise) - 0.75 * feint + 0.08 * chord);
        let at = |swing: f64| {
            let an = lerp(held, w.way, swing);
            let long = lerp(lerp(1.0, 4.9 * w.k, out), far, swing);
            (polar(s.me, an, long), an + PI)
        };
        let k = w.k * out * (1.0 + 0.12 * raise * (1.0 - swing));
        let h = MID + 0.8 + 3.0 * raise * (1.0 - swing);
        if k > 0.05 {
            for i in 1..=3 {
                // what the eye keeps of the swing
                let before = (swing - 0.16 * f64::from(i)).max(0.0);
                if swing > 0.04 {
                    let (p, roll) = at(before);
                    let mut t = Tool::new(Place::facing(up(p, h - 0.2), roll).scaled(k, k));
                    let mut edge: Vec<P> = smooth(&UPPER, 2);
                    edge.extend(smooth(&LOWER, 2));
                    let edge: Vec<P> = edge.into_iter().map(|p| (p.0 - HEART, p.1)).collect();
                    t.slab(&edge, LACQUER).flat().glass(0.42 - 0.1 * f64::from(i));
                    fx.tool(t);
                }
            }
            let (p, roll) = at(swing);
            let tremble = 0.03 * raise * (1.0 - feint) * sin(s.t * 70.0);
            guitar(fx, up(p, h), roll + tremble, k);
        }
        for (i, b) in [-3.5, -3.0].into_iter().enumerate() {
            let p = polar(s.me, held, 4.6 * w.k);
            fx.blast(up(p, MID), held, 3.4, 1.2, VOLT, s.since(b) / 0.4, 4);
            fx.shock(s.me, 3.4, seg(s.since(b), 0.0, 0.35), VOLT);
            let flick = (s.now * 15.0) as i64 as u64;
            if fade(s.since(b), 0.25) > 0.1 {
                let a0 = held + 0.9 * rnd2(s.seed + flick, i as u64);
                let line = zigzag(&[polar(p, a0, 1.0), polar(p, a0, 3.4)], 0.6, 0.4, s.seed + flick);
                volt(fx, MID + 1.0, &line, 0.26, 0.1, 1.0);
            }
        }
        fx.pose(
            s.who,
            Pose {
                size: 1.0 + 0.12 * chord,
                off: polar((0.0, 0.0), w.way, -0.35 * raise * (1.0 - swing) + 0.35 * swing),
                lift: 1.6 * bump(s.on(-0.62, 0.1)),
                squash: -0.14 * chord,
                way: held,
                ..Pose::REST
            },
        );
        return;
    }
    // it breaks: the body in two, the ball between the halves; the neck goes up, and is forgotten
    let (c, seed) = (w.c, s.seed);
    black_star(fx, c, 5.2, s.now, VOLT, seed);
    fx.cracks(c, 0.95 * s.reach.max(3.0), 10, 0.5 + 0.5 * eo(s.age / 0.1), 0.9, seed);
    let run = seg(s.age, 0.0, 0.5);
    if run > 0.0 && run < 1.0 {
        fx.ring3(
            up(c, 0.5),
            s.reach.max(3.0) * (0.55 + 0.5 * eo(run)),
            0.4 * (1.0 - run),
            LACQUER,
            1.6 * (1.0 - run),
        );
    }
    for side in [1.0, -1.0] {
        let u = seg(s.age, 0.0, 0.62);
        let (p, roll) = half_at(&w, side, u);
        let h = if u < 1.0 {
            lerp(MID + 0.4, 0.25, u) + 2.6 * bump(u)
        } else {
            0.25
        };
        let mut t = Tool::new(Place::facing(up(p, h), roll).scaled(w.k, w.k));
        t.slab(&half_edge(side), LACQUER);
        fittings(&mut t, w.k, side);
        let grain: Vec<P> = BREAK.iter().map(|p| (p.0 - HEART, p.1 + 0.07 * side)).collect();
        t.taper(&grain, 0.12 * w.k, 0.12 * w.k, WOOD).flat();
        fx.tool(t);
        if u >= 1.0 {
            fx.dust(p, 1.9, seg(s.age, 0.62, 1.1), seed + 3);
        }
    }
    strings(fx, s, &w);
    fx.chips(up(c, MID), None, s.age, 1.4, 14, 12.0, WOOD, seed + 20);
    fx.chips(up(c, MID), None, s.age, 1.4, 8, 10.0, LACQUER, seed + 21);
    fx.chips(up(c, MID), None, s.age, 1.4, 5, 9.0, STEEL, seed + 22);
    fx.embers(up(c, MID), None, s.age, 0.8, 14, 9.0, VOLT, seed + 23);
    fx.flash(up(c, 2.6), VOLT, 1.0, 4.0, s.now);
    // the neck: up past the lamp, and two beats later down again
    let lost = seg(s.age, 0.0, 0.55);
    let comes = s.on(1.45, 2.0);
    let long = 5.4 * w.k;
    let lean = neck_way(s);
    if lost < 1.0 {
        let p = polar(c, w.way + PI, 3.6 * w.k);
        let p = (p.0 + 1.5 * dir * lost, p.1 - 17.0 * ei(lost) - 0.7 * eo(lost));
        let mut t = Tool::new(
            Place::facing(up(p, MID + 1.0 + 7.0 * lost), w.way + PI + dir * (0.25 + 5.0 * lost)).scaled(w.k, w.k),
        );
        neck_alone(&mut t, w.k);
        fx.tool(t);
    } else {
        // (first its shadow, that grows on the place it is going to hit)
        let shade = s.on(0.9, 2.0) * (1.0 - s.on(2.0, 2.06));
        fx.stain().oval(
            w.neck,
            0.4 + 1.1 * shade,
            0.3 + 0.6 * shade,
            lean,
            hex(0x000000),
            0.6 * shade,
        );
    }
    if comes > 0.0 {
        let since = s.since(2.0);
        let q = 1.0 - comes;
        let foot = (w.neck.0 + 1.6 * dir * q, w.neck.1 - 19.0 * q);
        let hum = 0.20 * ring(since, 6.5, 1.1);
        let an = lean + hum + 7.0 * q * dir;
        let mid = polar(foot, an, 0.5 * long);
        let mut t = Tool::new(Place::facing(up(mid, MID + 0.6 + 6.0 * q), an).scaled(w.k, w.k));
        neck_alone(&mut t, w.k);
        fx.cracks(w.neck, 1.7, 7, eo(seg(since, 0.0, 0.1)), 0.9, seed + 9);
        fx.tool(t);
        fx.shock(w.neck, 2.2, seg(since, 0.0, 0.3), WOOD);
        fx.dust(w.neck, 1.3, seg(since, 0.0, 0.5), seed + 10);
        fx.scraps(up(w.neck, 0.5), since, 0.8, 7, 6.0, WHITE, seed + 11);
    }
    // the last of its current jumps from half to half
    for (i, b) in [1.0, 1.5, 2.5, 3.0].into_iter().enumerate() {
        let since = s.since(b);
        if (0.0..0.13).contains(&since) {
            let flick = seed + (since * 16.0) as u64 + 5 * i as u64;
            let (p, q) = (half_at(&w, 1.0, 1.0).0, half_at(&w, -1.0, 1.0).0);
            let bend = off(along(p, q, 0.5), w.way, 1.9 * rnd2(flick, 1).signum(), 0.0);
            volt(fx, 0.6, &zigzag(&curve(p, bend, q, 8), 0.7, 0.45, flick), 0.3, 0.2, 1.0);
        }
    }
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), w.way, 0.35 * fade(s.age, 0.4)),
            size: 1.0 + 0.08 * ring(s.age, 3.0, 0.6),
            ..Pose::REST
        },
    );
}

/// The neck by itself, its middle on its place: broken wood at its foot.
fn neck_alone(t: &mut Tool, k: f64) {
    // (its page's middle is the middle of the neck, not of the body)
    let shift = 0.5 * (JOINT + 8.6) - HEART;
    let place = t.place();
    let moved = Place {
        at: {
            let p = place.point((-shift, 0.0));
            (p.0, p.1, place.at.2)
        },
        ..place
    };
    *t = Tool::new(moved);
    t.slab(
        &[
            (-3.25, -0.10),
            (-2.55, -0.30),
            (-2.2, -0.24),
            (-2.2, 0.24),
            (-2.6, 0.30),
            (-2.9, 0.08),
            (-3.4, 0.22),
        ]
        .map(|p| (p.0 + shift, p.1)),
        WOOD,
    );
    neck(t, k, JOINT + 0.2);
}

/// The strings spring out from round the ball, each into a curl, and hum.
fn strings(fx: &mut Fx, s: &Strike, w: &Wreck) {
    let out = eo(seg(s.age, -0.02, 0.16)) * (1.0 - ei(s.on(2.6, 3.4)));
    if out < 0.05 {
        return;
    }
    for i in 0..5u64 {
        let an = w.way + PI + 1.0 + 1.07 * i as f64 + 0.3 * rnd2(s.seed, 60 + i);
        let hum = 0.12 * ring(s.age, 5.0 + i as f64, 1.6);
        let long = (1.6 + 1.0 * rnd(s.seed, 70 + i)) * out;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let r0 = 0.62 * out;
        let mut pts: Vec<(P, f64)> = (0..=6)
            .map(|j| {
                let u = f64::from(j) / 6.0;
                (off(w.c, an + hum * u, 1.0 + long * u, 0.0), 0.075)
            })
            .collect();
        let hub = off(w.c, an + hum, 1.0 + long, side * r0);
        for j in 1..=16 {
            let u = f64::from(j) / 16.0;
            let a = an + hum - side * PI / 2.0 + side * u * 3.4 * PI;
            pts.push((polar(hub, a, r0 * (1.0 - 0.72 * u)), 0.075));
        }
        fx.pipe(MID + 0.3, &pts, STEEL, 0.4);
    }
}

/// What the smash leaves: the guitar's two halves and its neck, flat on the page.
fn wreck_mark(fx: &mut Fx, s: &Strike) {
    let Some(w) = wreck(s) else { return };
    let a = seg(s.b, 3.9, 4.3);
    if a <= 0.0 || !fx.seen(w.c, 9.0) {
        return;
    }
    let dull = |col: Col| mix(col, hex(0x6b5a48), 0.22);
    let mut pen = fx.paper();
    let mut sheet = |place: Place, shape: &[P], col: Col, ink: f64| {
        let pts: Vec<P> = shape.iter().map(|p| place.point(*p)).collect();
        if ink > 0.0 {
            pen.poly(&pts, INK, a);
            let mut edge = pts.clone();
            edge.push(pts[0]);
            pen.stroke(&edge, ink, ink, INK, a);
        }
        pen.poly(&pts, dull(col), a);
    };
    for side in [1.0, -1.0] {
        let (p, roll) = half_at(&w, side, 1.0);
        let place = Place::facing(up(p, 0.0), roll).scaled(w.k, w.k);
        sheet(place, &half_edge(side), LACQUER, 0.12);
        let (y0, y1) = if side > 0.0 { (0.24, 0.64) } else { (-0.95, -0.24) };
        let o = |x: f64| x - HEART;
        sheet(
            place,
            &[(o(1.1), y0), (o(3.0), y0), (o(2.9), y1), (o(1.2), y1)],
            EBONY,
            0.0,
        );
        for x in [1.52, 2.52] {
            sheet(
                place,
                &[
                    (o(x - 0.12), 0.3 * side),
                    (o(x + 0.12), 0.3 * side),
                    (o(x + 0.12), 0.5 * side),
                    (o(x - 0.12), 0.5 * side),
                ],
                WHITE,
                0.0,
            );
        }
    }
    let place = Place::facing(up(polar(w.neck, neck_way(s), 2.7 * w.k), 0.0), neck_way(s)).scaled(w.k, w.k);
    let o = |x: f64| x - 0.5 * (JOINT + 8.6);
    let head = [
        (7.15, -0.22),
        (7.45, -0.42),
        (8.55, -0.32),
        (8.88, 0.06),
        (8.62, 0.54),
        (7.50, 0.36),
        (7.15, 0.22),
    ];
    sheet(
        place,
        &[
            (o(3.0), 0.1),
            (o(3.5), -0.29),
            (o(7.2), -0.22),
            (o(7.2), 0.22),
            (o(3.5), 0.29),
        ],
        EBONY,
        0.12,
    );
    sheet(place, &head.map(|p| (o(p.0), p.1)), LACQUER, 0.12);
    for i in 0..7 {
        let x = o(3.9 + 0.45 * f64::from(i));
        sheet(
            place,
            &[(x - 0.03, -0.22), (x + 0.03, -0.22), (x + 0.03, 0.22), (x - 0.03, 0.22)],
            STEEL,
            0.0,
        );
    }
}
