//! ALTO SAX's show ([`Show`]): its four attacks as Bar Fight's page draws them. It is the light show it is in Boxing,
//! played by things that weigh something.
//!
//! - Ordinary, Spotlight solo (straight, pierce): a stage lamp's pool of light goes looking for you, left, right, there
//!   you are; and then the whole lamp comes flying down its own beam into your face. (Boxing's follow spot, taken at its
//!   word.) The second time it goes round where it lies like a bottle in a bar, slower and slower, and stops on you; the
//!   third time its bulb is dead, it comes over to see whether you are there and falls on you, and that mends it: you
//!   take a bow in the limelight.
//! - LV2, CONSTELLATION (chain): night falls on the page, stars come out and join up into a giant saxophone, and its bell
//!   fires a shooting star that goes from ball to ball and ties them into a constellation of its own. (Boxing's.)
//! - LV3, SATELLITE (trap): a satellite in gold foil unfolds its wings and shoots four steel corners into the paper round
//!   a ball, clack. It goes round it for a bar, ping, ping, ping, the corners a notch tighter each time, fires a column
//!   of light down on it, folds its wings and goes home. (Boxing's.)
//! - LOW, LAST DANCE (every ball): a mirror ball comes down and the page is a disco floor; everybody dances, the enemies
//!   too, until the tiles under them shoot up. (Boxing's.)

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, rnd, rnd2,
    seg, sin, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, Hit, INK, LOW, MID, On, P3, Pen, Place, Pose, SILVER, SILVER_LO, SMOKE, Shot, Show,
    Strike, Tool, WHITE, Wear, Worn, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(spotlight_solo),
    lv2: Act::new(constellation).marks(star_chart),
    lv3: Act::new(satellite).marks(cross_hairs).hit(Hit {
        star: 0.0,
        light: 0.7,
        ..Hit::FULL
    }),
    low: Act::new(last_dance).marks(faded_tiles).hit(Hit {
        star: 0.0,
        dust: 0.0,
        ..Hit::FULL
    }),
    wears: Some(orbit),
};

/// Its own light.
const ORCHID: Col = hex(0xc850f0);
/// A stage lamp's can.
const CAN: Col = hex(0x574a80);
const CAN_LO: Col = hex(0x2d2547);
/// Starlight.
const STAR: Col = hex(0xffe58a);
const STAR_LO: Col = hex(0xe09a2c);
/// What white paper turns to at night.
const NIGHT: Col = hex(0x4c58c8);
/// How long a great blow's light takes to come up, seconds: all of it in one frame would be a flash of the whole picture.
const COMES_UP: f64 = 0.1;

/// A four-pointed glint of light on the page.
fn glint(pen: &mut Pen, p: P, r: f64, turn: f64, col: Col, a: f64) {
    pen.poly(&four(p, r, turn), col, a);
}

fn four(p: P, r: f64, turn: f64) -> Vec<P> {
    (0..8)
        .map(|i| {
            polar(
                p,
                turn + f64::from(i) * TAU / 8.0,
                if i % 2 == 0 { r } else { 0.27 * r },
            )
        })
        .collect()
}

/// A five-pointed star, `r` out to its points, turned by `roll`.
fn star5(fx: &mut Fx, at: P3, r: f64, roll: f64) {
    let shape = |r: f64| -> Vec<P> {
        (0..10)
            .map(|i| {
                polar(
                    (0.0, 0.0),
                    PI / 2.0 + f64::from(i) * TAU / 10.0,
                    if i % 2 == 0 { r } else { 0.5 * r },
                )
            })
            .collect()
    };
    let mut t = Tool::new(Place::facing(at, roll));
    t.slab(&shape(r), STAR_LO)
        .slab(&shape(0.8 * r), STAR)
        .slab(&shape(0.42 * r), WHITE)
        .flat();
    fx.tool(t);
}

/// The place round `c`, 2.6 to 5 balls away, where a big thing has the most room: no ball near, whole on the page; the
/// nearer the better, and rather where `way` comes from than where it goes.
fn roomy(s: &Strike, c: P, way: f64) -> P {
    let room = |p: P| {
        let balls = s.foes.iter().chain(&s.mates).map(|b| dist(b.at, p));
        let edge = p.0.min(p.1).min(s.page.0 - p.0).min(s.page.1 - p.1);
        balls.fold(2.8, f64::min).min(1.8 * edge) - 0.12 * dist(c, p) - 0.15 * cos(angle(c, p) - way)
    };
    let all = (0..80u32).map(|i| {
        let an = way + PI + f64::from(i % 16) * TAU / 16.0;
        polar(c, an, 2.6 + 0.6 * f64::from(i / 16))
    });
    all.max_by(|&a, &b| room(a).total_cmp(&room(b))).unwrap_or(c)
}

// ---- Spotlight solo: the lamp looks for you, finds you, and comes down its own beam

/// When its pool has you, and when the lamp itself lets go: beats.
const FOUND: f64 = -1.45;
const JUMPS: f64 = -0.6;
/// How far from its middle the lamp's lens is, balls, and what it touches with.
const LENS: f64 = 0.74;
const NOSE: f64 = 0.9;

/// The colour of its gel: another one in every turn.
fn gel(s: &Strike) -> Col {
    [ORCHID, hex(0x35cdf2), hex(0xff5fa8)][(s.seed % 3) as usize]
}

fn spotlight_solo(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    fx.dim(0.34 * eio(s.on(-4.0, -3.0)) * (1.0 - eio(s.on(1.4, 3.0))));
    let gel = gel(s);
    if s.age >= 0.0 {
        crash(fx, s, shot, gel);
    } else if nth(s) == 2 {
        peers(fx, s, shot, gel);
    } else {
        follow(fx, s, shot, gel);
    }
    // what stands behind gets its bulb
    for w in s.blows.windows(2).filter(|w| w[1].slot > w[0].slot) {
        bulb(fx, s, &w[0], &w[1]);
    }
}

/// Which of its three endings this turn has: they come one after the other.
fn nth(s: &Strike) -> usize {
    s.nth % 3
}

/// The middle of what the shot lands on.
fn mark_of(shot: &Shot) -> P {
    let (touch, way) = shot.at(1.0);
    if matches!(shot.on, On::Ball | On::Dome) {
        off(touch, way, 1.0, 0.0)
    } else {
        touch
    }
}

/// The wind-up and the flight: the lamp turns its head left, right, a little back, and there you are.
fn follow(fx: &mut Fx, s: &Strike, shot: &Shot, gel: Col) {
    let out = pop(s.on(-4.0, -3.6));
    let mut turned = 0.0;
    for (b, to) in [(-3.6, 0.8), (-3.0, -0.72), (-2.5, 0.3), (-2.0, 0.0)] {
        turned = lerp(turned, to, eio(s.on(b, b + 0.34)));
    }
    let lit = eo(s.on(-3.6, -3.4));
    let found = pop(s.on(FOUND, FOUND + 0.18));
    let goes = ei(s.on(JUMPS, 0.0));
    let back = 0.6 * bump(s.on(JUMPS - 0.35, JUMPS + 0.12));
    let k = lerp(1.0, 1.42, goes) * out;
    let len = shot.len.max(1.0);
    // the lamp, on its way down the beam
    let (p, way) = shot.at(lerp(1.25, len - NOSE * 1.42, goes) / len);
    let shake = 0.05 * found * sin(s.t * 80.0);
    let p = off(p, way, -back, shake);
    // its pool of light: at the end of its nose, then along the shot's way, then on you
    let runs = eio(s.on(-2.0, FOUND));
    let near = polar(p, way + turned, 4.0);
    let far = shot.at(lerp((5.2 / len).min(0.9), 1.0, runs)).0;
    let pool = along(
        along(near, far, eio(s.on(-2.0, -1.7))),
        mark_of(shot),
        runs * runs * runs,
    );
    let r = lerp(1.75, 1.34, found) * lit;
    let head = angle(p, pool);
    let lens = polar(p, head, 0.95 * k);
    beam(fx, lens, 0.62 * k, pool, r, gel, lit * lerp(0.75, 1.0, found));
    fx.lit(up(pool, 2.4), gel, 0.8 * lit, 2.2);
    if goes > 0.0 {
        fx.streaks(up(off(p, way, -1.4 * k, 0.0), MID), way, 4.0, 0.85, WHITE, 1.0);
    }
    cable(fx, s, p, way, k, goes, shot);
    lamp(
        fx,
        up(p, MID + 0.6 + 1.6 * bump(goes)),
        head,
        k,
        gel,
        lit,
        0.55 + 0.25 * found,
    );
    if let Some(b) = s.blows.first().filter(|_| s.b >= FOUND) {
        // the spotlight, on me? a turn for the audience; and then it sees what is coming
        let since = s.since(FOUND);
        let turn = s.on(FOUND + 0.1, JUMPS - 0.1);
        let afraid = s.on(JUMPS, JUMPS + 0.15);
        fx.pose(
            b.ball,
            Pose {
                off: (0.09 * afraid * sin(s.t * 75.0), 0.0),
                lift: 2.6 * bump(turn),
                roll: 360.0 * eio(turn),
                squash: -0.16 * fade(since, 0.25) + 0.1 * afraid,
                way: PI / 2.0,
                white: 0.25 * found,
                ..Pose::REST
            },
        );
        for i in 0..5 {
            let an = -PI / 2.0 + 0.42 * f64::from(i - 2);
            let u = seg(since, 0.0, 0.3);
            if u < 1.0 {
                let line =
                    [1.5 + 0.7 * eo(u), 2.2 + 0.9 * eo(u)].map(|r| (polar(b.at, an, r), 0.11 * (1.0 - u) + 0.03));
                fx.band(MID + 2.0, line, WHITE, 0.3, true, 1.0);
            }
        }
    }
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, -0.3 * fade(s.since(JUMPS), 0.3)),
            squash: -0.14 * fade(s.since(JUMPS), 0.3),
            way: s.way,
            ..Pose::REST
        },
    );
}

/// The third time its bulb goes out while it looks for you. It shakes itself, once, twice, no light; it comes hopping
/// over to see whether you are there, leans over you, a little too far, and falls.
fn peers(fx: &mut Fx, s: &Strike, shot: &Shot, gel: Col) {
    let out = pop(s.on(-4.0, -3.6));
    let len = shot.len.max(1.0);
    let mut turned = 0.0;
    for (b, to) in [(-3.6, 0.8), (-3.0, -0.6), (-1.6, 0.0)] {
        turned = lerp(turned, to, eio(s.on(b, b + 0.34)));
    }
    let on = [(-3.6, -2.6), (-2.52, -2.46), (-2.1, -2.0), (-1.7, -1.64)]
        .iter()
        .any(|&(a, b)| (a..b).contains(&s.b));
    let shakes = bump(s.on(-2.25, -1.95)) + bump(s.on(-1.85, -1.6));
    let hops = [s.on(-1.45, -1.15), s.on(-1.0, -0.7)];
    let walks = 0.5 * (eio(hops[0]) + eio(hops[1]));
    let falls = ei(s.on(-0.42, 0.0));
    let k = lerp(lerp(1.0, 1.25, walks), 1.42, falls) * out;
    // it stops before you, and one sees both
    let near = (len - 3.1).max(1.25);
    let (p, way) = shot.at(lerp(lerp(1.25, near, walks), len - NOSE * 1.42, falls) / len);
    let p = off(p, way, 0.0, 0.16 * shakes * sin(s.t * 70.0));
    // (it totters before it falls)
    let totters = 0.2 * s.on(-0.8, -0.65) * (1.0 - falls) * sin((s.b + 0.8) * 26.0);
    let side = s.dir();
    let head = way + turned + totters - side * TAU * eio(s.on(-0.42, 0.0));
    let h = MID + 0.6 + 1.3 * (bump(hops[0]) + bump(hops[1])) + 1.8 * bump(falls);
    if on {
        let pool = polar(p, head, 4.0_f64.min(len - 1.0));
        beam(
            fx,
            polar(p, head, 0.95 * k),
            0.62 * k,
            pool,
            1.75 * eo(s.on(-3.6, -3.4)),
            gel,
            0.8,
        );
        fx.lit(up(pool, 2.4), gel, 0.7, 2.2);
    }
    if falls > 0.0 {
        fx.streaks(up(off(p, way, -1.4 * k, 0.0), MID), way, 4.0, 0.85, WHITE, 1.0);
    }
    cable(fx, s, p, way, k, falls, shot);
    lamp(
        fx,
        up(p, h),
        head,
        k,
        gel,
        if on { 1.0 } else { 0.0 },
        0.55 + 0.35 * bump(shakes),
    );
    // pfft: a little smoke out of its nose
    for i in 0..2u64 {
        let u = s.on(-2.55 + 0.2 * i as f64, -1.7 + 0.2 * i as f64);
        if u > 0.0 {
            let q = polar(p, head, 1.2);
            fx.puff(up((q.0, q.1 - 1.2 * u), MID + 1.5), 0.5, SMOKE, u, s.seed + 74 + i);
        }
    }
    if let Some(b) = s.blows.first() {
        // it hears something, there in the dark
        let afraid = s.on(-1.15, -0.9);
        fx.pose(
            b.ball,
            Pose {
                off: (0.07 * afraid * sin(s.t * 75.0), 0.0),
                squash: -0.12 * afraid - 0.1 * eo(s.on(-0.7, -0.5)),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, -0.3 * fade(s.since(-0.42), 0.3)),
            squash: -0.14 * fade(s.since(-0.42), 0.3),
            way: s.way,
            ..Pose::REST
        },
    );
}

/// The beam from the `lens`, `r0` to each side there, to its hard round pool of light on the page, `r` out.
fn beam(fx: &mut Fx, lens: P, r0: f64, pool: P, r: f64, col: Col, k: f64) {
    if k <= 0.0 || r <= 0.0 {
        return;
    }
    fx.paper().disc(pool, r + 0.09, INK, 0.45 * k);
    let a = angle(lens, pool);
    let mut pen = fx.light();
    if dist(lens, pool) > 0.4 * r {
        for (w, col, a_) in [(1.0, mix(col, WHITE, 0.25), 0.34), (0.55, mix(col, WHITE, 0.7), 0.3)] {
            pen.poly(
                &[
                    off(lens, a, 0.0, r0 * w),
                    off(pool, a, 0.0, r * w),
                    off(pool, a, 0.0, -r * w),
                    off(lens, a, 0.0, -r0 * w),
                ],
                col,
                a_ * k,
            );
        }
    }
    pen.disc(pool, r, mix(col, WHITE, 0.45), 0.72 * k)
        .disc(pool, 0.72 * r, mix(col, WHITE, 0.85), 0.75 * k)
        .ring(pool, r - 0.06, 0.13, WHITE, 0.95 * k);
}

/// The cable the lamp hangs on: into the ball, and pulled out behind it with its plug as the lamp lets go.
fn cable(fx: &mut Fx, s: &Strike, p: P, way: f64, k: f64, goes: f64, shot: &Shot) {
    let back = off(p, way, -1.5 * k, 0.0);
    let start = if goes > 0.0 {
        let u = lerp(0.0, 1.0 - 4.4 / shot.len.max(4.4), goes);
        off(shot.at(u).0, way, 0.0, 0.5 * sin(s.t * 30.0) * goes)
    } else {
        polar(s.me, way, 0.9)
    };
    let mid = off(along(start, back, 0.5), way, 0.0, 0.7 * bump(1.0 - goes * 0.6));
    let line: Vec<(P, f64)> = curve(start, mid, back, 10).into_iter().map(|p| (p, 0.1)).collect();
    fx.pipe(MID + 0.2, &line, CAN_LO, 0.0);
    if goes > 0.0 {
        let mut t = Tool::new(Place::along(up(start, MID + 0.3), way + PI));
        t.bar(-0.1, -0.24, 0.42, 0.24, CAN)
            .rod((0.42, 0.12), (0.72, 0.12), 0.05, SILVER)
            .rod((0.42, -0.12), (0.72, -0.12), 0.05, SILVER);
        fx.tool(t);
    }
}

/// A stage lamp seen from the side, its middle at `at`, looking along `way`, `k` its size: a can with cooling ribs in a
/// steel yoke, `flaps` how far its barn doors stand open, its lens in the colour `gel`, `on` or dark.
fn lamp(fx: &mut Fx, at: P3, way: f64, k: f64, gel: Col, on: f64, flaps: f64) {
    if k <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    t.oval((-1.15, 0.0), 0.5, 0.6, CAN_LO);
    t.bar(-1.15, -0.8, 0.45, 0.8, CAN);
    for x in [-1.0, -0.74, -0.48] {
        t.bar(x, -0.8, x + 0.12, 0.8, CAN_LO).flat();
    }
    // its four doors: two seen on edge, the upper one from above
    for side in [-1.0, 1.0] {
        let h = (0.6, 0.86 * side);
        let tip = |d: f64, w: f64| {
            (
                h.0 + d * cos(flaps) - side * w * sin(flaps) * side,
                h.1 + side * (d * sin(flaps) + w * cos(flaps)),
            )
        };
        t.slab(&[tip(0.0, -0.09), tip(1.0, -0.09), tip(1.0, 0.13), tip(0.0, 0.13)], CAN);
    }
    // the lens
    let glass = if on > 0.5 { gel } else { hex(0x4a4a66) };
    t.oval((LENS, 0.0), 0.3, 0.8, glass);
    if on > 0.5 {
        t.oval((LENS + 0.04, 0.0), 0.2, 0.58, WHITE).flat();
    } else {
        // cracked
        t.rod((LENS - 0.1, 0.5), (LENS + 0.05, 0.05), 0.045 * k, INK)
            .flat()
            .rod((LENS + 0.05, 0.05), (LENS - 0.05, -0.5), 0.045 * k, INK)
            .flat();
    }
    t.bar(0.4, -0.95, 0.62, 0.95, SILVER).metal();
    // the yoke it turns in
    t.bar(-0.42, -1.08, -0.14, 1.08, SILVER_LO).metal();
    for side in [-1.0, 1.0] {
        t.dot((-0.28, 1.08 * side), 0.24 * k, SILVER);
    }
    fx.tool(t);
}

/// The lamp has arrived: its glass flies, it is thrown back, turns over, lies on its side and flickers out.
fn crash(fx: &mut Fx, s: &Strike, shot: &Shot, gel: Col) {
    let (touch, way) = shot.at(1.0);
    let age = s.age;
    let k = 1.42;
    let fly = seg(age, 0.04, 0.62);
    let again = seg(age, 0.62, 0.86);
    let flat = fade(age, 0.1);
    let start = off(touch, way, -NOSE * k * (1.0 - 0.14 * flat), 0.0);
    let lies = roomy(s, off(touch, way, 1.0, 0.0), way);
    let side = if sin(angle(touch, lies) - way) > 0.0 { -1.0 } else { 1.0 };
    // the second time it goes round and round where it lies, slower and slower, like a bottle in a bar, and stops on you.
    // The third time the fall has mended it: its light is on, right in your face
    let there = s.blows.first().filter(|b| !b.popped);
    let ending = if there.is_some() { nth(s) } else { 0 };
    // ... and then home, by the cable
    let home = if ending == 0 {
        ei(s.on(3.0, 3.9))
    } else {
        ei(s.on(3.5, 4.15))
    };
    let p = along(along(start, lies, 0.88 * eo(fly) + 0.12 * again), s.me, home);
    let h = if fly < 1.0 {
        lerp(MID + 0.6, 0.6, fly) + 3.4 * bump(fly)
    } else {
        0.6 + 0.8 * bump(again)
    };
    // (it comes to lie with its nose toward you still)
    let roll = match there.filter(|_| ending > 0) {
        Some(b) => {
            let to = angle(lies, b.at);
            let rest = turn(way, to, eio(seg(age, 0.1, 0.62))) + side * TAU * eo(fly);
            if ending == 1 {
                rest + side * bottle(s) - side * 0.9 * home
            } else {
                rest - side * 0.9 * home
            }
        }
        None => way + side * (TAU * eo(fly) + 0.55 * eio(seg(age, 0.1, 0.86)) - 0.9 * home),
    };
    let size = k * lerp(1.0, 0.86, fly) * (1.0 - 0.75 * home);
    if home < 1.0 && fly >= 1.0 {
        // the cable lies there in a curl, and goes tight
        let tight = if ending == 0 {
            eio(s.on(2.5, 3.0))
        } else {
            eio(s.on(3.2, 3.5))
        };
        let from = polar(s.me, angle(s.me, p), 0.9);
        let tail = polar(p, roll, -1.3 * size);
        let d = angle(from, tail);
        let line: Vec<(P, f64)> = (0..=18)
            .map(|i| f64::from(i) / 18.0)
            .map(|u| {
                (
                    off(along(from, tail, u), d, 0.0, 0.8 * (1.0 - tight) * sin(u * TAU * 1.5)),
                    0.1,
                )
            })
            .collect();
        fx.pipe(0.5, &line, CAN_LO, 0.0);
    }
    // its last light: on, off, on, off, on ... no
    let on = match ending {
        0 => [(1.25, 1.5), (1.75, 1.85), (2.1, 2.5), (2.75, 2.82)]
            .iter()
            .any(|&(a, b)| (a..b).contains(&s.b)),
        1 => (1.0..3.5).contains(&s.b),
        _ => s.b < 3.5,
    };
    if on {
        let lens = polar(p, roll, 0.95 * size);
        let (far, r, k) = match there.filter(|_| ending > 0) {
            // as far as you are, whatever it points at
            Some(b) => (dist(p, b.at).max(2.4), 1.45, 0.95),
            None => (3.6, 1.15, 0.75 * (0.8 + 0.2 * sin(s.t * 90.0))),
        };
        let pool = polar(p, roll, far);
        beam(fx, lens, 0.6 * size, pool, r, gel, k * s.on(0.0, 0.15));
        let shines = if ending == 0 {
            (along(p, pool, 0.67), 2.0)
        } else {
            (pool, 2.4)
        };
        fx.lit(up(shines.0, shines.1), gel, 0.7, 2.2);
    }
    if let Some(b) = there {
        limelight(fx, s, b, ending);
    }
    let hit = age < 0.03;
    lamp(
        fx,
        up(p, h),
        roll,
        size,
        gel,
        if hit || on { 1.0 } else { 0.0 },
        0.8 + 0.35 * eo(seg(age, 0.0, 0.06)),
    );
    if fly >= 1.0 {
        fx.dust(p, 1.5, seg(age, 0.62, 1.05), s.seed + 5);
    }
    let smoke = if ending == 0 { s.on(2.82, 3.9) } else { 0.0 };
    for i in 0..3u64 {
        let u = seg(smoke, 0.2 * i as f64, 0.55 + 0.2 * i as f64);
        if u > 0.0 {
            let q = polar(p, roll, 1.0 + 0.4 * i as f64);
            fx.puff(up((q.0, q.1 - 0.9 * u), 1.5 + 2.0 * u), 0.55, SMOKE, u, s.seed + 70 + i);
        }
    }
    if age > 0.012 {
        let at = up(touch, MID + 0.2);
        fx.chips(at, None, age, 1.3, 13, 10.0, mix(gel, WHITE, 0.35), s.seed + 1);
        fx.chips(at, Some(way + PI), age, 1.1, 6, 8.0, SILVER, s.seed + 2);
        fx.embers(at, None, age, 0.55, 12, 12.0, STAR, s.seed + 3);
    }
    fx.flash(up(touch, 2.6), gel, 2.6, 4.2, s.now);
}

/// How far the lamp has gone round where it lies, with the light on: two turns and slower and slower, past you and
/// nearly to you ... there it stands; and then, clack, it is you after all.
fn bottle(s: &Strike) -> f64 {
    let last = 0.95;
    (2.0 * TAU - last) * sin(PI / 2.0 * s.on(1.0, 2.5)) + last * pop(s.on(2.9, 3.08))
}

/// What the ball does with a lamp in its face: it is relieved that it is not the one, and then it is; or it takes a bow,
/// one to each side, and a turn for the gallery.
fn limelight(fx: &mut Fx, s: &Strike, b: &Blow, ending: usize) {
    let rays = |fx: &mut Fx, since: f64| {
        for i in 0..7 {
            let an = -PI / 2.0 + 0.42 * f64::from(i - 3);
            let u = seg(since, 0.0, 0.32);
            if since > 0.0 && u < 1.0 {
                let line =
                    [1.6 + 0.7 * eo(u), 2.4 + 1.0 * eo(u)].map(|r| (polar(b.at, an, r), 0.13 * (1.0 - u) + 0.03));
                fx.band(MID + 2.0, line, WHITE, 0.3, true, 1.0);
            }
        }
    };
    match ending {
        1 => {
            let (phew, me) = (s.on(2.5, 2.88), s.since(3.0));
            rays(fx, me);
            fx.pose(
                b.ball,
                Pose {
                    lift: 1.6 * bump(s.on(3.0, 3.4)),
                    squash: -0.16 * bump(phew) + 0.2 * fade(me, 0.2),
                    way: PI / 2.0,
                    white: 0.3 * fade(me, 0.3),
                    ..Pose::REST
                },
            );
        }
        2 => {
            let bows = [(1.5, 1.95, -1.0), (2.0, 2.45, 1.0)].map(|(a, z, side)| side * bump(s.on(a, z)));
            let bow = bows[0] + bows[1];
            let turn_ = s.on(2.5, 3.1);
            rays(fx, s.since(2.5));
            rays(fx, s.since(3.1));
            fx.pose(
                b.ball,
                Pose {
                    off: (0.24 * bow, 0.3 * bow.abs()),
                    lift: 2.2 * bump(turn_),
                    roll: 32.0 * bow + 360.0 * eio(turn_),
                    squash: -0.2 * bow.abs() - 0.16 * fade(s.since(3.1), 0.25),
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        }
        _ => {}
    }
}

/// Its bulb, knocked out of the lamp: over to the next ball, on which it goes pop.
fn bulb(fx: &mut Fx, s: &Strike, from: &Blow, to: &Blow) {
    let long = from.age - to.age;
    let u = seg(to.age, -long, 0.0);
    if to.age >= 0.0 {
        if to.age > 0.012 {
            fx.chips(
                up(to.at, MID + 0.4),
                None,
                to.age,
                0.8,
                10,
                8.0,
                hex(0xfff3c0),
                s.seed + 30,
            );
        }
        return;
    }
    if u <= 0.0 {
        return;
    }
    let way = angle(from.at, to.at);
    let p = along(from.at, off(to.at, way, -1.2, 0.0), u);
    let h = MID + 0.6 + 2.6 * bump(u);
    fx.trail(MID, &[along(from.at, p, 0.4), p], 0.6, STAR, 0.7);
    let mut t = Tool::new(Place::along(up(p, h), way + 11.0 * u).scaled(1.1, 1.1));
    t.bar(-0.95, -0.28, -0.35, 0.28, SILVER)
        .metal()
        .oval((0.12, 0.0), 0.68, 0.6, hex(0xffe9a0))
        .oval((0.16, 0.04), 0.36, 0.3, WHITE)
        .flat();
    fx.tool(t);
    fx.lit(up(p, 2.6), STAR, 1.0, 2.4);
}

// ---- CONSTELLATION: the stars come out, join up to a saxophone, and it fires one of them

/// The saxophone in the sky, its bell to the right, y up: the points its line goes through, back to the first.
const FIGURE: [P; 24] = [
    (-3.0, 3.2),
    (-2.1, 4.0),
    (-1.0, 4.4),
    (-0.2, 4.0),
    (0.1, 3.2),
    (0.3, 1.2),
    (0.55, -1.2),
    (0.85, -2.3),
    (1.35, -2.7),
    (1.75, -2.2),
    (1.75, -0.9),
    (1.2, 0.6),
    (2.6, 1.1),
    (4.1, 0.5),
    (3.25, -0.9),
    (3.05, -2.7),
    (2.3, -4.0),
    (1.1, -4.5),
    (0.0, -3.9),
    (-0.55, -2.4),
    (-0.7, -0.2),
    (-0.65, 2.2),
    (-0.95, 3.3),
    (-2.1, 3.0),
];
/// Where its bell opens.
const BELL: P = (2.7, 1.0);
/// When its star leaves the bell, beats.
const SHOOTS: f64 = -1.25;

fn constellation(fx: &mut Fx, s: &Strike) {
    let falls = eio(s.on(-4.0, -1.9));
    let day = 1.0 - eio(s.on(2.0, 3.9));
    fx.dim(0.5 * falls * day);
    night(fx, s, 38.0 * falls, day);
    // where the figure hangs: between the two, whole on the page
    let c = along(s.me, s.to, 0.42);
    let c = (c.0, c.1.clamp(4.9, (s.page.1 - 4.9).max(4.9)));
    let honk = fade(s.since(SHOOTS), 0.35);
    let k = 0.94 * (1.0 + 0.09 * honk);
    let sky = |p: P| (c.0 + s.dir() * k * p.0, c.1 - k * p.1);
    figure(fx, s, &sky);
    let bell = sky(BELL);
    fx.pool(
        bell,
        1.6 + 1.4 * honk,
        STAR,
        eio(s.on(-1.9, SHOOTS)) * (1.0 - s.on(-1.0, 0.0)),
    );
    for i in 0..3 {
        fx.blast(up(bell, LOW), -PI / 2.0, 2.6, 0.8, STAR, s.since(SHOOTS) / 0.4, i + 1);
    }
    if s.b < -1.0 {
        // everybody looks up
        for ball in s.foes.iter().chain(&s.mates) {
            let on = eo(s.on(-3.0, -2.6)) * (1.0 - s.on(-1.3, -1.0));
            fx.pose(
                ball.ball,
                Pose {
                    size: 1.0 + 0.05 * on,
                    off: (0.0, -0.08 * on * bump(s.b.rem_euclid(1.0))),
                    ..Pose::REST
                },
            );
        }
    }
    shooting(fx, s, bell);
}

/// Night on the page, `r` out from the shooter: blue, its small stars coming out. `k` is how much of it is left.
fn night(fx: &mut Fx, s: &Strike, r: f64, k: f64) {
    if r <= 0.0 || k <= 0.0 {
        return;
    }
    fx.stain()
        .disc(s.me, r, NIGHT, 0.55 * k)
        .disc(s.me, r - 1.2, NIGHT, 0.55 * k)
        .disc(s.me, r - 2.4, NIGHT, 0.4 * k);
    let mut pen = fx.light();
    for i in 0..70u64 {
        let p = (rnd(s.seed, 1000 + i) * s.page.0, rnd(s.seed, 1100 + i) * s.page.1);
        let out = seg(r - 2.0 - dist(s.me, p), 0.0, 2.0) * k;
        if out <= 0.0 {
            continue;
        }
        let shine = 0.55 + 0.45 * sin(s.t * (2.0 + 3.0 * rnd(s.seed, 1200 + i)) + i as f64);
        if i % 5 == 0 {
            glint(&mut pen, p, 0.34 * (0.7 + 0.4 * shine), 0.0, hex(0xdfe6ff), out);
        } else {
            pen.disc(p, 0.07, hex(0xdfe6ff), shine * out);
        }
    }
}

/// The saxophone: a star at every corner, a line of light that draws itself from one to the next; when its star has
/// landed it goes out from its mouthpiece on.
fn figure(fx: &mut Fx, s: &Strike, sky: &dyn Fn(P) -> P) {
    let drawn = s.on(-3.4, -1.7);
    let goes = s.on(0.6, 2.2);
    if drawn <= 0.0 || goes >= 1.0 {
        return;
    }
    let mut pts: Vec<P> = FIGURE.iter().map(|&p| sky(p)).collect();
    pts.push(pts[0]);
    let long: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
    let flash = fade(s.since(-1.7), 0.4);
    let n = 90;
    let line: Vec<(P, f64)> = (0..=n)
        .map(|i| lerp(goes, drawn, f64::from(i) / f64::from(n)))
        .map(|u| (along_path(&pts, u).0, 0.1 + 0.06 * flash))
        .collect();
    fx.band(LOW, line, STAR, 0.5, true, 1.0);
    let mut far = 0.0;
    for (i, w) in pts.windows(2).enumerate() {
        let on = seg(drawn * long - far, 0.0, 1.0) * (1.0 - seg(goes * long - far, 0.0, 1.0));
        far += dist(w[0], w[1]);
        if on > 0.05 && i % 2 == 0 {
            let r = (if i % 6 == 0 { 0.72 } else { 0.5 }) * (0.9 + 0.12 * sin(5.0 * s.t + i as f64) + 0.5 * flash);
            let mut t = Tool::new(Place::page(LOW + 0.01));
            t.slab(&four(w[0], r * on, 0.0), WHITE).flat();
            fx.tool(t);
            fx.glow(up(w[0], LOW), 0.9, STAR, 0.35 * on);
        }
    }
    if drawn < 1.0 {
        let (head, way) = along_path(&pts, drawn);
        fx.glow(up(head, LOW), 1.0, STAR, 0.8);
        let mut t = Tool::new(Place::page(LOW + 0.02));
        t.slab(&four(head, 0.9, way + 8.0 * s.t), WHITE).flat();
        fx.tool(t);
    }
}

/// The middle of the ball `shot` ends at, or else where it ends.
fn reaches(s: &Strike, shot: &Shot) -> P {
    let touch = shot.at(1.0).0;
    (s.blows.iter())
        .find(|b| dist(b.at, touch) < 1.6)
        .map_or(touch, |b| b.at)
}

/// Whether the ball `b` hit is still there: no blow that has landed has popped it.
fn stands(s: &Strike, b: &Blow) -> bool {
    b.landed() && !s.blows.iter().any(|o| o.ball == b.ball && o.popped && o.landed())
}

/// The shooting star: up out of the bell, small and far away, down on the first ball as big as it is, and on from ball to
/// ball, a line of light behind it.
fn shooting(fx: &mut Fx, s: &Strike, bell: P) {
    let Some(first) = s.shots.first() else { return };
    let (touch, _) = first.at(1.0);
    let over = (lerp(bell.0, touch.0, 0.45), bell.1.min(touch.1) - 3.4);
    let way_in = angle(over, touch);
    const R: f64 = 1.5;
    const SMALL: f64 = 1.25;
    let end = off(touch, way_in, -0.62 * R, 0.0);
    if s.age < 0.0 {
        let u = s.on(SHOOTS, 0.0);
        if u <= 0.0 {
            return;
        }
        let u = lerp(u, u * u, 0.7);
        let path = curve(bell, over, end, 30);
        let (p, way) = along_path(&path, u);
        let r = R * lerp(0.4, 1.0, u);
        let tail: Vec<P> = (0..=12)
            .map(|i| along_path(&path, u - (0.5 * u) * (1.0 - f64::from(i) / 12.0)).0)
            .collect();
        tails(fx, &tail, way, r);
        for i in 0..9u64 {
            // sparks falling off it
            let own = (s.t * 3.0 + i as f64 / 9.0).fract();
            let q = along_path(&path, u - 0.10 - 0.4 * u * own).0;
            let q = (q.0 + 0.5 * rnd2(s.seed, 300 + i), q.1 + 0.9 * own);
            let mut t = Tool::new(Place::facing(up(q, MID), 4.0 * own));
            let g = 0.17 * (1.0 - own);
            t.bar(-g, -g, g, g, STAR).hot();
            fx.tool(t);
        }
        star5(fx, up(p, MID + 0.8 + 3.5 * (1.0 - u)), r, 9.0 * u);
        fx.lit(up(p, 2.6), STAR, 0.9, 3.0);
        return;
    }
    // the line that ties them together
    let left = 1.0 - eio(s.on(3.0, 3.9));
    for (i, shot) in s.shots.iter().enumerate().skip(1) {
        if shot.gone < 0.0 || left <= 0.0 {
            continue;
        }
        let (from, to) = (reaches(s, &s.shots[i - 1]), reaches(s, shot));
        let head = along(from, to, eo(shot.u));
        fx.band(LOW, [(from, 0.1), (head, 0.1)], STAR, 0.5, true, left);
    }
    // where the star is now: still in the one ball, or off it and on its way to the next
    let flies = s.shots.iter().enumerate().skip(1).find(|(_, shot)| shot.flies());
    if let Some((i, shot)) = flies.filter(|_| s.age > 0.0) {
        let from = if i == 1 {
            end
        } else {
            let (q, way) = s.shots[i - 1].at(1.0);
            off(q, way, -0.62 * SMALL, 0.0)
        };
        let (q, way) = shot.at(1.0);
        let to = off(q, way, -0.62 * SMALL, 0.0);
        let side = if s.dir() * way.signum() > 0.0 { 1.0 } else { -1.0 };
        let path = curve(from, off(along(from, to, 0.45), way, 0.0, -2.3 * side), to, 24);
        let (p, head) = along_path(&path, shot.u);
        let tail: Vec<P> = (0..=10)
            .map(|i| along_path(&path, shot.u * f64::from(i) / 10.0).0)
            .collect();
        tails(fx, &tail, head, 0.8 * SMALL);
        star5(fx, up(p, MID + 0.8 + 1.6 * bump(shot.u)), SMALL, 9.0 + 9.0 * shot.u);
        fx.lit(up(p, 2.6), STAR, 0.9, 2.6);
    } else if s.age <= 0.0 {
        star5(fx, up(end, MID + 0.6), R, 9.0);
    }
    for b in s.blows.iter().filter(|b| b.landed()) {
        if b.age > 0.012 {
            fx.embers(
                up(b.at, MID + 0.6),
                None,
                b.age,
                0.6,
                12,
                11.0,
                STAR,
                s.seed + b.i as u64,
            );
        }
        if !stands(s, b) || b.age < 0.05 {
            continue;
        }
        // ... and each keeps a star of its own, to the turn's end
        let on = pop(seg(b.age, 0.05, 0.25)) * left;
        let p = polar(b.at, -PI / 4.0, 1.0);
        if on > 0.05 {
            star5(fx, up(p, MID + 1.0), 0.62 * on, 0.2 * sin(3.0 * s.t + b.i as f64));
        }
    }
    if s.b < 1.0 {
        let mut pen = fx.light();
        for b in s.blows.iter().filter(|b| b.landed()) {
            for i in 0..8 {
                let u = seg(b.age, 0.0, 0.3);
                let an = f64::from(i) * TAU / 8.0;
                let (r0, r1) = (1.4 + 1.4 * eo(u), 2.6 + 1.6 * eo(u));
                pen.stroke(
                    &[polar(b.at, an, r0), polar(b.at, an, r1)],
                    0.34 * (1.0 - u),
                    0.02,
                    hex(0xe4ecff),
                    1.0 - u,
                );
            }
        }
    }
}

/// The shooting star's three tails along `line`, oldest first, `r` the star.
fn tails(fx: &mut Fx, line: &[P], way: f64, r: f64) {
    for (side, w, col) in [
        (-0.55, 0.5, hex(0x8fb4ff)),
        (0.55, 0.5, hex(0xff9ad6)),
        (0.0, 0.8, STAR),
    ] {
        let n = line.len().max(2) - 1;
        let pts: Vec<P> = (line.iter().enumerate())
            .map(|(i, &p)| off(p, way, 0.0, side * r * i as f64 / n as f64))
            .collect();
        fx.trail(MID, &pts, w * r, col, 0.95);
    }
}

/// What it leaves: the enemies' own constellation in gold ink, like a page of a star chart.
fn star_chart(fx: &mut Fx, s: &Strike) {
    let seen: Vec<P> = s.blows.iter().filter(|b| b.landed()).map(|b| b.at).collect();
    let k = s.on(1.0, 2.0);
    let mut pen = fx.paper();
    let ink = hex(0x7a4a10);
    for w in seen.windows(2) {
        let (way, long) = (angle(w[0], w[1]), dist(w[0], w[1]));
        for i in 0..(long / 0.55) as u32 {
            let d = 0.55 * f64::from(i);
            if d > 1.7 && d < long - 1.7 {
                pen.line(polar(w[0], way, d), polar(w[0], way, d + 0.28), 0.1, ink, 0.85 * k);
            }
        }
    }
    for (i, p) in seen.iter().enumerate() {
        let q = polar(*p, -0.7 + 0.5 * i as f64, 1.75);
        pen.poly(&four(q, 0.85, 0.2), ink, 0.9 * k)
            .poly(&four(q, 0.6, 0.2), hex(0xe8b13c), k)
            .ring(*p, 1.45, 0.07, ink, 0.6 * k);
    }
}

// ---- SATELLITE: it locks on to you, goes round you for a bar, fires, and falls on your head

const FOIL: Col = hex(0xf2b83c);
const PANEL: Col = hex(0x3048b4);

/// The satellite at `at`, its dish toward `way`, `k` its size, its wings `open` (0 folded to 1), alive or `dead`.
fn craft(fx: &mut Fx, at: P3, way: f64, k: f64, open: (f64, f64), blink: bool, dead: f64) {
    if k <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, way - PI / 2.0).scaled(k, k));
    for (side, open) in [(-1.0, open.0), (1.0, open.1)] {
        if open <= 0.05 {
            continue;
        }
        // (a dead one's wings droop)
        let droop = 0.5 * dead;
        let q = |x: f64, y: f64| (side * (0.6 + x * open), y - droop * x * x * 0.35);
        t.rod(q(0.0, 0.0), q(0.55, 0.0), 0.09 * k, SILVER);
        let (x0, x1) = (0.5, 2.5);
        t.slab(&[q(x0, -0.72), q(x1, -0.72), q(x1, 0.72), q(x0, 0.72)], SILVER);
        for i in 0..3 {
            for (y0, y1) in [(-0.6, -0.05), (0.05, 0.6)] {
                let a = x0 + 0.1 + 0.62 * f64::from(i);
                let b = a + 0.54;
                let col = if dead > 0.0 {
                    hex(0x2a3050)
                } else {
                    mix(PANEL, ORCHID, 0.18 * f64::from(i))
                };
                t.slab(&[q(a, y0), q(b, y0), q(b, y1), q(a, y1)], col).flat();
                if dead <= 0.0 {
                    t.slab(&[q(a, y1 - 0.14), q(b, y1 - 0.14), q(b, y1), q(a, y1)], hex(0x8fb0ff))
                        .flat();
                }
            }
        }
    }
    // its dish, and its body in crumpled gold foil
    t.rod((0.0, -0.6), (0.0, -1.05), 0.1 * k, SILVER_LO)
        .slab(
            &[(-0.72, -1.38), (-0.4, -1.02), (0.4, -1.02), (0.72, -1.38), (0.0, -1.2)],
            WHITE,
        )
        .bar(-0.66, -0.7, 0.66, 0.7, FOIL)
        .slab(&[(-0.66, 0.7), (-0.1, 0.1), (-0.66, -0.3)], hex(0xffdf86))
        .flat()
        .slab(&[(-0.1, 0.1), (0.66, 0.25), (0.2, -0.7), (-0.35, -0.7)], hex(0xd08a1e))
        .flat()
        .slab(&[(0.05, 0.7), (0.66, 0.7), (0.66, 0.3)], hex(0xffdf86))
        .flat()
        .rod((0.3, 0.7), (0.3, 1.25), 0.06 * k, SILVER_LO)
        .dot((0.3, 1.32), 0.2 * k, if blink { hex(0xff4fd8) } else { hex(0x5a3a66) });
    if blink {
        t.hot();
    }
    fx.tool(t);
}

/// One of its four steel corners, its outer corner at `at` and its two arms toward the ball, turned by `turn`: white
/// steel with a lamp in it that is `hot`.
fn corner(fx: &mut Fx, at: P3, turn: f64, k: f64, hot: f64) {
    if k <= 0.05 {
        return;
    }
    let arm = 1.05;
    let ell = |g: f64| {
        let w = 0.23 + g;
        [
            (w, -w),
            (w, arm + g),
            (-w, arm + g),
            (-w, w),
            (-arm - g, w),
            (-arm - g, -w),
        ]
    };
    let mut t = Tool::new(Place::facing(at, turn).scaled(k, k));
    t.slab(&ell(0.09), INK)
        .flat()
        .slab(&ell(0.0), hex(0xf1f3fb))
        .slab(
            &[(-0.23, arm), (0.23, arm), (0.23, arm - 0.2), (-0.23, arm - 0.2)],
            ORCHID,
        )
        .flat()
        .slab(
            &[(-arm, -0.23), (-arm, 0.23), (0.2 - arm, 0.23), (0.2 - arm, -0.23)],
            ORCHID,
        )
        .flat()
        .dot((0.0, 0.0), 0.2 * k, mix(ORCHID, WHITE, 0.1 + 0.9 * hot))
        .flat();
    fx.tool(t);
}

/// Where the `i`th corner stands round `c`, `r` from its middle to the sides, and how it is turned.
fn corner_at(c: P, r: f64, i: usize) -> (P, f64) {
    let an = i as f64 * TAU / 4.0;
    (off(c, an, r, r), an)
}

/// All four of them in the paper round `c`, `r` out, `k` big.
fn corners(fx: &mut Fx, c: P, r: f64, k: f64, hot: f64) {
    for i in 0..4 {
        let (p, an) = corner_at(c, r, i);
        corner(fx, up(p, 0.5), an, k, hot);
    }
}

/// The clack with which they strike the paper round `c`, `age` seconds ago.
fn struck_in(fx: &mut Fx, c: P, age: f64, seed: u64) {
    if !(0.0..1.4).contains(&age) {
        return;
    }
    for i in 0..4 {
        let (p, an) = corner_at(c, LOCK, i);
        let out = an + PI / 4.0;
        fx.cracks(
            polar(p, out, 0.1),
            1.0,
            4,
            seg(age, 0.0, 0.08),
            0.9 * (1.0 - seg(age, 0.9, 1.4)),
            seed + i as u64,
        );
        fx.dust(p, 0.75, seg(age, 0.02, 0.5), seed + 7 + i as u64);
        let u = seg(age, 0.0, 0.24);
        if u < 1.0 {
            for a in [-0.55, 0.0, 0.55] {
                let q = polar(p, out + a, 0.4 + 0.7 * eo(u));
                let line = [
                    (q, 0.03),
                    (polar(q, out + a, 0.3), 0.11 * (1.0 - u) + 0.02),
                    (polar(q, out + a, 0.8), 0.02),
                ];
                fx.band(MID + 2.0, line, WHITE, 0.0, true, 1.0);
            }
        }
    }
}

/// How big it is, how far from the ball it goes round it, and how far off it backs to fire.
const CRAFT: f64 = 0.88;
const ORBIT: f64 = 3.3;
const FIRES: f64 = 4.7;
/// How far off its corners stand at the hit, and when it shoots them, beats.
const LOCK: f64 = 1.72;
const SHOOTS_FOUR: f64 = -0.42;

fn satellite(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let caught = s.given.iter().find(|g| g.what == Wear::Left);
    fx.dim(0.42 * eio(s.on(-4.0, -2.4)) * (1.0 - s.on(2.6, 4.0) * f64::from(u8::from(caught.is_none()))));
    let c = caught.map_or(mark_of(shot), |g| g.at);
    let end = polar(c, -PI / 2.0, ORBIT);
    let start = off(s.me, s.way, 0.4, 0.0);
    let u = eio(s.on(-2.1, -0.1));
    let over = (lerp(start.0, end.0, 0.45), start.1.min(end.1) - 1.6);
    let path = curve(off(start, -PI / 2.0, 2.8, 0.0), over, end, 24);
    let rises = eo(s.on(-4.0, -3.3));
    let p = if u <= 0.0 {
        along(start, path[0], rises)
    } else {
        along_path(&path, u).0
    };
    let look = lerp(PI / 2.0, angle(p, c), eio(s.on(-1.4, -0.4)));
    let bob = 0.12 * sin(s.t * 3.0);
    let blink = s.b >= -2.6 && (s.b * 2.0).rem_euclid(1.0) < 0.45;
    if s.b < 0.0 {
        // it has its four corners in its claws, and shoots them, all at once
        let flies = s.on(SHOOTS_FOUR, 0.0);
        let there = pop(s.on(-1.3, -1.0));
        if there > 0.0 {
            fx.no_ring();
            fx.paper().ring(c, 2.1, 0.12, ORCHID, 0.8 * there * (1.0 - flies));
            for i in 0..4 {
                let (to, an) = corner_at(c, LOCK, i);
                let (from, _) = corner_at((p.0, p.1 + bob), 0.95, i);
                let at = along(from, to, ei(flies));
                let h = lerp(MID + 4.0, MID, ei(flies));
                corner(
                    fx,
                    up(at, h),
                    an + TAU * (1.0 - flies) * f64::from(u8::from(flies > 0.0)),
                    0.8 + 0.2 * flies,
                    1.0,
                );
            }
        }
        for (b, side) in [(-3.0, -1.0), (-2.5, 1.0)] {
            // clack: a wing is out
            fx.star(
                up(off(p, 0.0, side * 1.9, 0.0), MID + 4.5),
                1.0,
                ORCHID,
                s.since(b + 0.22),
                s.seed,
            );
        }
        if u > 0.0 && u < 1.0 {
            // its little thrusters
            let back = angle(p, over) + PI;
            for i in 0..4u64 {
                let own = (s.t * 4.0 + i as f64 / 4.0).fract();
                fx.puff(
                    up(off(p, back, 1.0 + 1.2 * own, 0.4 * rnd2(s.seed, i)), MID + 1.0),
                    0.4,
                    WHITE,
                    own,
                    s.seed + i,
                );
            }
        }
        let wing = |b: f64| pop(s.on(b, b + 0.4));
        let kicks = 0.5 * bump(s.on(SHOOTS_FOUR, 0.3));
        craft(
            fx,
            up((p.0, p.1 + bob - kicks), MID + 3.6),
            look,
            CRAFT * pop(rises),
            (wing(-3.0), wing(-2.5)),
            blink,
            0.0,
        );
        fx.pose(
            s.who,
            Pose {
                squash: -0.15 * fade(s.since(-4.0), 0.3),
                way: PI / 2.0,
                glow: 0.6 * (1.0 - s.on(-2.0, -1.0)),
                ..Pose::REST
            },
        );
        return;
    }
    struck_in(fx, c, s.age, s.seed + 20);
    if caught.is_none() {
        // nobody there any more: it has a look; well, it fires all the same; and off it goes
        let bare = s.blows.first().is_some_and(|b| b.popped);
        let near = eio(s.on(0.4, 0.9)) * if bare { 1.0 } else { 0.0 };
        let at = (end.0, end.1 + 0.7 * near);
        let look = angle(end, c) + 0.35 * near * sin(PI * 2.0 * (s.b - 0.5)) * (1.0 - s.on(1.0, 1.1));
        let goes = s.on(1.55, 2.6);
        homeward(fx, at, look, goes, s.dir(), blink, s.t, s.seed);
        corners(fx, c, LOCK, 1.0 - ei(s.on(1.9, 2.3)), 0.0);
        if bare {
            let since = s.since(1.15);
            let burns = (1.0 - ei(seg(since, 0.2, 0.32))) * f64::from(u8::from(since >= 0.0));
            if burns > 0.0 {
                column(
                    fx,
                    &Ray {
                        at: c,
                        t: s.t,
                        seed: s.seed,
                    },
                    at,
                    burns,
                    since,
                );
            }
            if since > 0.1 {
                let hole = eo(seg(since, 0.1, 0.25)) * (1.0 - s.on(3.6, 4.2));
                fx.scorch(c, 1.7 * hole, 0.95, s.seed);
                for i in 0..3u64 {
                    let u = seg(since, 0.2 + 0.16 * i as f64, 0.9 + 0.16 * i as f64);
                    fx.puff(
                        up((c.0 + 0.3 * rnd2(s.seed, i), c.1 - 1.2 * u), 1.0 + u),
                        0.6,
                        SMOKE,
                        u,
                        s.seed + 60 + i,
                    );
                }
            }
        }
    }
    ping(fx, end, c, s.age, 1.0);
}

/// It folds its wings and flies home, `goes` of the way (0 to 1): to the side it came from and up out of the picture.
#[allow(clippy::too_many_arguments)] // where it is and how it looks
fn homeward(fx: &mut Fx, at: P, look: f64, goes: f64, dir: f64, blink: bool, t: f64, seed: u64) {
    if goes >= 1.0 {
        return;
    }
    let folds = 1.0 - eo(seg(goes, 0.0, 0.22));
    let u = seg(goes, 0.12, 1.0);
    let q = (
        at.0 - dir * 9.0 * u * u,
        at.1 - 5.0 * u * u - 0.5 * bump(seg(goes, 0.0, 0.3)),
    );
    if u > 0.0 {
        let back = angle((q.0 - dir * 9.0, q.1 - 5.0), q);
        for i in 0..5u64 {
            let own = (t * 4.0 + i as f64 / 5.0).fract();
            let p = off(q, back, 0.9 + 1.6 * own, 0.5 * rnd2(seed, i));
            fx.puff(up(p, MID + 1.0), 0.45, WHITE, own, seed + i);
        }
    }
    craft(
        fx,
        up(q, MID + 3.6),
        look + dir * 0.9 * eio(u),
        CRAFT,
        (folds, folds),
        blink,
        0.0,
    );
}

/// A ping from the dish at `from` on to the ball at `c`, `age` seconds after it.
fn ping(fx: &mut Fx, from: P, c: P, age: f64, k: f64) {
    let way = angle(from, c);
    fx.blast(
        up(polar(from, way, 0.9), MID + 0.5),
        way,
        2.4,
        0.62,
        ORCHID,
        age / 0.42,
        3,
    );
    let u = seg(age, 0.0, 0.5);
    if u > 0.0 && u < 1.0 {
        fx.light()
            .ring(c, 1.2 + 1.6 * eo(u), 0.22 * (1.0 - u), ORCHID, k * (1.0 - u));
    }
}

/// What the ball wears: the satellite going round it, a ping a beat, the brackets a step tighter each time; then the
/// column, and the satellite's end.
fn orbit(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Left {
        return;
    }
    let turned = |b: f64| -PI / 2.0 + TAU * (b.max(0.0) / 4.0 + 0.02 * sin(b * TAU));
    // (in the last beat before it goes off it takes aim: it backs away)
    let far = |b: f64| lerp(ORBIT, FIRES, eio(seg(b, 3.1, 3.9)));
    let step = |age: f64| (age / w.beat).floor().max(0.0);
    let Some(gone) = w.ended else {
        let b = w.age / w.beat;
        fx.dim(0.42 * (1.0 - eio(seg(b, 1.6, 3.4))));
        let p = polar(w.at, turned(b), far(b));
        let since = w.age - step(w.age) * w.beat;
        // (on every beat a notch tighter)
        let done = step(w.age).min(4.0);
        let tight = LOCK - 0.11 * (done - 1.0).max(0.0) - 0.11 * eo(since / 0.07) * done.min(1.0);
        let hot = fade(since, 0.25);
        corners(fx, w.at, tight, 1.0, hot);
        if step(w.age) >= 1.0 {
            ping(fx, p, w.at, since, 0.8);
        }
        craft(
            fx,
            up(p, MID + 3.6),
            angle(p, w.at),
            CRAFT,
            (1.0, 1.0),
            since < 0.45 * w.beat,
            0.0,
        );
        fx.pose(
            w.ball,
            Pose {
                squash: -0.1 * fade(since, 0.2),
                way: angle(p, w.at),
                roll: 5.0 * sin(b * TAU),
                ..Pose::REST
            },
        );
        return;
    };
    fx.dim(0.42 * (1.0 - eio(seg(gone, 0.3, 1.1))));
    let b = (w.age - gone) / w.beat;
    let p = polar(w.at, turned(b), far(b) + 0.35 * fade(gone, 0.3));
    let way = angle(p, w.at);
    let burns = 1.0 - ei(seg(gone, 0.3, 0.46));
    if burns > 0.0 {
        let ray = Ray {
            at: w.at,
            t: w.t,
            seed: w.seed,
        };
        column(fx, &ray, p, burns, gone);
    }
    // its corners jump out of the paper
    for i in 0..4 {
        let (from, an) = corner_at(w.at, LOCK - 0.44, i);
        let u = seg(gone, 0.02, 0.6);
        if u < 1.0 {
            let q = polar(from, an + PI / 4.0, 3.2 * eo(u));
            let spin = an + 7.0 * eo(u) * if i % 2 == 0 { 1.0 } else { -1.0 };
            corner(fx, up(q, 0.6 + 2.6 * bump(u)), spin, 1.0 - ei(seg(u, 0.75, 1.0)), 0.0);
        }
    }
    let shake = if gone < 0.46 { 0.07 * sin(w.t * 90.0) } else { 0.0 };
    // ... and that was that: it goes home
    let dir = if w.side == 0 { 1.0 } else { -1.0 };
    homeward(
        fx,
        (p.0 + shake, p.1),
        way,
        seg(gone, 0.5, 1.18),
        dir,
        gone < 0.46,
        w.t,
        w.seed,
    );
    let smokes = seg(gone, 0.4, 1.2);
    for i in 0..3u64 {
        let u = seg(smokes, 0.2 * i as f64, 0.5 + 0.2 * i as f64);
        if u > 0.0 && u < 1.0 {
            let q = (w.at.0 + 0.5 * rnd2(w.seed, 90 + i), w.at.1 - 0.7 - 1.2 * u);
            fx.puff(up(q, MID + 0.6 + u), 0.55, SMOKE, u, w.seed + 90 + i);
        }
    }
}

/// Where a column of light comes down, and what makes it live.
struct Ray {
    at: P,
    t: f64,
    seed: u64,
}

/// The column of light from the satellite at `p` down on its ball, `k` of it left, `age` seconds old.
fn column(fx: &mut Fx, w: &Ray, p: P, k: f64, age: f64) {
    let way = angle(p, w.at);
    let from = polar(p, way, 1.1);
    let wide = k * (1.0 + 0.08 * sin(w.t * 80.0));
    let mut pen = fx.light();
    let r = (1.2 + 1.3 * eo(age / COMES_UP)) * k;
    pen.disc(w.at, r + 0.5, ORCHID, 0.8)
        .disc(w.at, r, mix(ORCHID, WHITE, 0.6), 0.95)
        .disc(w.at, 0.8 * r, WHITE, 1.0);
    for i in 0..12u64 {
        let an = i as f64 * TAU / 12.0 + 0.1;
        let far = r + (1.2 + 1.6 * rnd(w.seed, 40 + i)) * eo(age / 0.12) * k;
        pen.stroke(&[polar(w.at, an, r), polar(w.at, an, far)], 0.5 * k, 0.03, WHITE, 0.95);
    }
    let line = |g: f64| [(from, 0.6 * wide * g), (w.at, 1.2 * wide * g)];
    fx.band(LOW, line(1.4), ORCHID, 0.0, true, 1.0);
    fx.band(LOW, line(1.1), mix(ORCHID, WHITE, 0.6), 0.0, false, 1.0);
    fx.band(LOW, line(0.8), WHITE, 0.0, false, 1.0);
    fx.lit(up(w.at, 2.6), ORCHID, 2.2 * k * seg(age, 0.0, COMES_UP), 4.6);
}

/// What it leaves: a round burn with the cross hairs and the four brackets printed round it.
fn cross_hairs(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first() else { return };
    let c = s.blows.first().map_or(m.at, |b| b.at);
    // (one that burst had its column sooner)
    let from = if s.blows.first().is_some_and(|b| b.popped) {
        1.2
    } else {
        3.9
    };
    let k = s.on(from, from + 0.7);
    if k <= 0.0 {
        return;
    }
    fx.scorch(c, 2.6, 0.8 * k, s.seed);
    let ink = hex(0x6a2a8a);
    let mut pen = fx.paper();
    pen.ring(c, 1.9, 0.12, ink, 0.85 * k);
    for i in 0..4 {
        let an = f64::from(i) * TAU / 4.0;
        pen.line(polar(c, an, 1.6), polar(c, an, 2.9), 0.12, ink, 0.85 * k);
        let corner = off(c, an, 2.5, 2.5);
        pen.line(corner, off(corner, an, -0.9, 0.0), 0.2, ink, 0.85 * k).line(
            corner,
            off(corner, an, 0.0, -0.9),
            0.2,
            ink,
            0.85 * k,
        );
    }
}

// ---- LAST DANCE: a disco floor, everybody dances, and the tiles shoot up

/// The floor's six colours.
const DISCO: [Col; 6] = [
    hex(0xff3f7f),
    hex(0xffc928),
    hex(0x2fd06a),
    hex(0x28b8ff),
    hex(0xa24bff),
    hex(0xff7a28),
];
/// A tile's side, balls.
const TILE: f64 = 3.1;

/// The colour of the tile under the `i`th ball.
fn step_of(i: usize) -> Col {
    [DISCO[3], DISCO[2], DISCO[4], DISCO[5]][i % 4]
}

fn last_dance(fx: &mut Fx, s: &Strike) {
    let on = eio(s.on(-4.0, -2.8));
    let off_ = 1.0 - eio(s.on(2.6, 3.8));
    fx.dim(0.5 * on * off_);
    floor(fx, s, off_);
    dance(fx, s);
    for b in &s.blows {
        lift_off(fx, s, b);
    }
    mirror_ball(fx, s);
}

/// The beat it is, counted from the aim.
fn beat_no(s: &Strike) -> i64 {
    (s.b + 4.0).floor() as i64
}

/// The tiles, waking up in a wave from the shooter, another pattern on every beat; from the last hit on a wave of colour
/// runs out over them and they go out behind it.
fn floor(fx: &mut Fx, s: &Strike, left: f64) {
    let wave = 34.0 * eio(s.on(-3.9, -1.5));
    if wave <= 0.0 || left <= 0.0 {
        return;
    }
    let beat = beat_no(s);
    let since = s.since(s.b.floor());
    let first = s.blows.first().map_or(s.to, |b| b.at);
    // (the grid lies so that the first ball stands on the middle of a tile)
    let x0 = (first.0 - TILE / 2.0).rem_euclid(TILE) - TILE;
    let y0 = (first.1 - TILE / 2.0).rem_euclid(TILE) - TILE;
    let (nx, ny) = ((s.page.0 / TILE) as i64 + 2, (s.page.1 / TILE) as i64 + 2);
    for j in 0..ny {
        for i in 0..nx {
            let (x, y) = (x0 + i as f64 * TILE, y0 + j as f64 * TILE);
            let c = (x + TILE / 2.0, y + TILE / 2.0);
            let up_ = seg(wave - dist(c, s.me), 0.0, 1.6) * left;
            if up_ <= 0.0 || !fx.seen(c, TILE) {
                continue;
            }
            let col = DISCO[(i * 2 + j * 3 + beat).rem_euclid(6) as usize];
            // (every hit sends a ring of light out over the floor)
            let ring = s
                .blows
                .iter()
                .any(|b| b.age > 0.0 && (dist(c, b.at) - 15.0 * b.age).abs() < 1.5);
            let lit = ring || (i + j + beat).rem_euclid(2) == 0;
            let quad = |g: f64| {
                let (a, b) = ((x + g).max(0.0), (x + TILE - g).min(s.page.0));
                let (d, e) = ((y + g).max(0.0), (y + TILE - g).min(s.page.1));
                [(a, d), (b.max(a), d), (b.max(a), e.max(d)), (a, e.max(d))]
            };
            fx.paper().poly(&quad(0.0), hex(0x1d1430), 0.92 * up_).poly(
                &quad(0.12),
                mix(col, hex(0x1d1430), if lit { 0.12 } else { 0.62 }),
                up_,
            );
            if lit {
                // (not on the hits: the tiles that shoot up are bright enough)
                let hot = 0.4 + 0.45 * fade(since, 0.8 * s.beat) * (1.0 - s.on(-0.5, -0.1));
                fx.light()
                    .poly(&quad(0.12), col, 0.55 * up_)
                    .poly(&quad(0.5), mix(col, WHITE, 0.45), 0.8 * hot * up_)
                    .poly(&quad(0.95), mix(col, WHITE, 0.85), 0.75 * hot * up_);
            }
        }
    }
}

/// Everybody dances on the beat, one after the other to the left and to the right; the enemies until they are thrown.
fn dance(fx: &mut Fx, s: &Strike) {
    let on = eo(s.on(-3.0, -2.6)) * (1.0 - s.on(3.0, 3.6));
    let u = s.b.rem_euclid(1.0);
    for (i, ball) in s.foes.iter().chain(&s.mates).enumerate() {
        let thrown = s.blows.iter().any(|b| b.ball == ball.ball && b.age >= -0.02);
        if thrown || on <= 0.0 {
            continue;
        }
        let side = if (beat_no(s) + i as i64).rem_euclid(2) == 0 {
            1.0
        } else {
            -1.0
        };
        fx.pose(
            ball.ball,
            Pose {
                lift: 1.5 * bump(u) * on,
                roll: 16.0 * side * bump(u) * on,
                off: (0.18 * side * bump(u) * on, 0.0),
                squash: -0.16 * fade(u * s.beat, 0.14) * on,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
}

/// The tile under a ball: it blinks, you, you and you, and shoots up on that ball's hit with a column of light.
fn lift_off(fx: &mut Fx, s: &Strike, b: &Blow) {
    let col = if b.friendly { hex(0xff3b3b) } else { step_of(b.i) };
    let square = |r: f64| [(-r, -r), (r, -r), (r, r), (-r, r)].map(|p| (b.at.0 + p.0, b.at.1 + p.1));
    let half = TILE / 2.0;
    if b.age < 0.0 {
        let blinks = s.b > -2.0 && (s.b * 2.0).rem_euclid(1.0) < 0.5;
        if s.b > -2.0 {
            let k = if blinks { 1.0 } else { 0.35 };
            fx.light()
                .poly(&square(half), INK, 0.8)
                .poly(&square(half - 0.12), col, 0.9)
                .poly(&square(half - 0.42), WHITE, k);
        }
        return;
    }
    let shoots = eo(seg(b.age, 0.0, 0.09));
    let falls = eio(seg(b.age, 0.75, 1.15));
    let high = (0.35 + 0.65 * shoots) * (1.0 - falls);
    let gone = 1.0 - s.on(3.0, 3.8);
    // the light that comes up all round it
    let (glow, comes) = (fade(b.now, 0.85), seg(b.now, 0.0, COMES_UP));
    if glow > 0.0 {
        let far = half * (1.2 + 1.7 * eo(b.now / 0.3));
        let mut pen = fx.light();
        for (k, a) in [(1.0, 0.30), (0.78, 0.4), (0.6, 0.5)] {
            pen.poly(&square(far * k), mix(col, WHITE, 1.0 - k), a * glow * comes);
        }
        for side in 0..4 {
            for i in 0..3 {
                let an = f64::from(side) * TAU / 4.0 + 0.32 * f64::from(i - 1);
                let r = far + 0.4;
                pen.stroke(
                    &[polar(b.at, an, r), polar(b.at, an, r + 1.8 * glow)],
                    0.36 * glow,
                    0.03,
                    WHITE,
                    glow,
                );
            }
        }
    }
    if gone > 0.05 {
        // its top, nearer to us the higher it stands
        let r = half * (1.0 + 0.42 * high) * eo(gone);
        let mut t = Tool::new(Place::facing(up(b.at, 0.3 + 1.2 * high), 0.0));
        t.bar(-r, -r, r, r, mix(col, INK, 0.3))
            .bar(-0.88 * r, -0.88 * r, 0.88 * r, 0.88 * r, col)
            .hot()
            .bar(
                -0.66 * r,
                -0.66 * r,
                0.66 * r,
                0.66 * r,
                mix(col, WHITE, 0.4 + 0.5 * glow),
            )
            .hot();
        fx.tool(t);
    }
    if !b.popped {
        // up it goes, turning over, and down again, and once more
        let u = seg(b.age, 0.02, 0.8);
        let again = seg(b.age, 0.8, 1.1);
        fx.pose(
            b.ball,
            Pose {
                lift: 9.0 * bump(u) + 1.6 * bump(again),
                roll: 360.0 * eio(u),
                squash: -0.25 * fade(b.age - 0.8, 0.16),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    fx.lit(up(b.at, 2.4), col, 2.0 * glow * comes, 4.0);
}

/// The mirror ball: let down on its cord between the two sides, turning, its spots of light going round the page; drawn
/// up again at the end.
fn mirror_ball(fx: &mut Fx, s: &Strike) {
    let down = pop(s.on(-4.0, -3.2)) * (1.0 - ei(s.on(3.0, 4.0)));
    let hangs = {
        let mid = along(s.me, s.to, 0.5);
        let room = |p: P| {
            let balls = s.foes.iter().chain(&s.mates).map(|b| dist(b.at, p));
            balls.fold(4.2, f64::min) - 0.12 * dist(p, mid)
        };
        let spots = (0..21).map(|i| (mid.0 + 1.2 * f64::from(i % 7 - 3), 3.0 + 1.6 * f64::from(i / 7)));
        spots.max_by(|&a, &b| room(a).total_cmp(&room(b))).unwrap_or(mid)
    };
    let c = (hangs.0 + 0.25 * sin(s.t * 1.7), lerp(-3.0, hangs.1, down));
    let k = eio(s.on(-3.4, -2.6)) * (1.0 - s.on(2.8, 3.6));
    if k > 0.0 {
        let mut pen = fx.light();
        for i in 0..30u64 {
            let an = i as f64 * TAU / 30.0 * 7.0 + 0.55 * s.t;
            let r = 3.0 + 11.0 * rnd(77, i);
            let p = polar(c, an, r);
            let col = mix(DISCO[(i % 6) as usize], WHITE, 0.55);
            pen.oval(p, 0.26 + 0.02 * r, 0.24, an, col, 0.85 * k);
        }
    }
    let r = 1.75;
    let mut t = Tool::new(Place::facing(up(c, MID + 2.6), 0.0));
    t.rod((0.0, r), (0.0, r + 14.0), 0.07, hex(0x6b6880))
        .bar(-0.3, r - 0.1, 0.3, r + 0.3, SILVER_LO)
        .dot((0.0, 0.0), r, hex(0x8a93b8));
    // its mirrors: rows round it, each catching the light as it turns past
    for row in 0..7u64 {
        let lat = (row as f64 - 3.0) * 0.4;
        let (y, wide) = (r * sin(lat), r * cos(lat));
        for col in 0..9u64 {
            let an = (col as f64 / 9.0 * PI + 0.9 * s.t).rem_euclid(PI);
            let (x, w) = (-wide * cos(an), 0.15 * wide * sin(an));
            if w < 0.05 {
                continue;
            }
            let tick = (s.t * 9.0) as u64;
            let shine = rnd(tick / 2 + 31, row * 17 + col);
            let tone = if shine > 0.8 {
                WHITE
            } else if shine > 0.55 {
                mix(DISCO[((col + row) % 6) as usize], WHITE, 0.35)
            } else {
                mix(hex(0x5b6390), SILVER, shine + 0.25)
            };
            t.bar(x - w, y - 0.26, x + w, y + 0.26, tone).flat();
        }
    }
    fx.tool(t);
    fx.glow(up(c, HIGH), 2.6, WHITE, 0.3 * k);
}

/// What it leaves: the tiles they stood on, their colours faded into the paper.
fn faded_tiles(fx: &mut Fx, s: &Strike) {
    for b in s.blows.iter().filter(|b| b.landed()) {
        let k = s.on(2.8, 3.8);
        let col = step_of(b.i);
        let r = TILE / 2.0;
        let quad = |r: f64| [(-r, -r), (r, -r), (r, r), (-r, r)].map(|p| (b.at.0 + p.0, b.at.1 + p.1));
        fx.stain()
            .poly(&quad(r), mix(col, INK, 0.35), 0.7 * k)
            .poly(&quad(r - 0.16), mix(col, WHITE, 0.45), 0.9 * k)
            .poly(&quad(0.6 * r), mix(col, WHITE, 0.7), 0.7 * k);
    }
}
