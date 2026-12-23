//! TRUMPET's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Valve combo (straight, plain hit): three quick blasts.
//! - LV2, FANFARE (big ring): a ring of gold banners bursts where it lands.
//! - LV3, DOUBLE TONGUE (2 shots): ta-ka: two blasts, on the one and on two.
//! - LOW, HIGH C (beam): charges through the aim bar, then a gold beam across the page.
//!
//! What is drawn: its valves are the barrels of a gun that fires its own pistons; it rolls out the red carpet and a ring
//! of heralds blows at its end; a tongue as long as the page slaps twice; it becomes the note itself, on its ledger
//! lines, and burns a trench through the paper.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, rnd, rnd2, seg, sin,
};
use bf_picture::page::strike::{
    Act, BRASS, BRASS_HI, BRASS_LO, Col, Fx, Hit, INK, LOW, MID, P3, Place, Pose, SILVER, SMOKE, Shot, Show, Strike,
    Tool, WHITE, charge, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(valve_combo),
    lv2: Act::new(fanfare).marks(confetti).hit(Hit {
        dust: 0.0,
        chips: 0.0,
        ..Hit::SOFT
    }),
    lv3: Act::new(double_tongue).marks(licks),
    low: Act::new(high_c).marks(trench),
    wears: None,
};

/// Its light.
const GOLD: Col = hex(0xffc62e);
/// The pearl of a valve's button.
const PEARL: Col = hex(0xfff1e6);
const RED: Col = hex(0xc41f38);
const RED_LO: Col = hex(0x7d1428);
const NAVY: Col = hex(0x2c3f94);
const TONGUE: Col = hex(0xf0607c);
const TONGUE_LO: Col = hex(0x7a1634);
/// Its spit.
const WET: Col = hex(0x8fd0f5);

// ---- Valve combo: the three valves are a gun's barrels, and their pistons are what it fires

/// Where each valve lies across the gun.
const LANES: [f64; 3] = [-0.78, 0.78, 0.0];

fn valve_combo(fx: &mut Fx, s: &Strike) {
    gun(fx, s);
    for shot in &s.shots {
        let i = shot.i % 3;
        // the third is the gold one, and the biggest
        let (size, gold) = if i == 2 { (1.42, true) } else { (1.05, false) };
        let (touch, way) = shot.at(1.0);
        let side = LANES[i] * lerp(1.0, 0.55, shot.u);
        if shot.flies() {
            let at = off(shot.head, shot.way, 0.0, side);
            let from = |p: P| off(p, shot.way, 0.0, side);
            let tail: Vec<P> = (shot.tail_at(shot.u - 1.4 / shot.len, 5.5).into_iter())
                .map(from)
                .collect();
            fx.trail(MID, &tail, 0.75 * size, if gold { GOLD } else { SILVER }, 0.75);
            fx.streaks(
                up(off(at, shot.way, -2.2 * size, 0.0), MID),
                shot.way,
                3.4,
                0.55 * size,
                GOLD,
                1.0,
            );
            piston(fx, up(at, MID + 0.3), shot.way, size, gold, shot.gone * 15.0, 1.0);
            fx.pool(at, 2.4, GOLD, 0.5);
        } else if shot.age >= 0.0 {
            spent(fx, off(touch, way, 0.0, side), way, shot.age, i, size, gold);
        }
    }
}

/// One of its pistons, its button's face at `at` and pointing at `way`: the pearl button, its brass collar, the silver
/// rod with the ports it turns by (`spin`), and the spring behind it, `long` of its length.
fn piston(fx: &mut Fx, at: P3, way: f64, k: f64, gold: bool, spin: f64, long: f64) {
    let (rod, trim) = if gold { (BRASS, BRASS_HI) } else { (SILVER, BRASS) };
    let mut t = Tool::new(Place::along(at, way));
    // the spring, a zigzag of steel
    let coils: Vec<P> = (0..=9)
        .map(|i| {
            let side = if i % 2 == 0 { 0.26 } else { -0.26 };
            (k * (-2.0 - 1.15 * long * f64::from(i) / 9.0), k * side)
        })
        .collect();
    t.taper(&coils, 0.075 * k, 0.075 * k, hex(0x9aa3b8));
    t.rod((-2.0 * k, 0.0), (-0.45 * k, 0.0), 0.33 * k, rod).metal();
    for i in 0..3 {
        // a port shows while it is on the side that looks up
        let turn = spin + f64::from(i) * TAU / 3.0;
        let (y, near) = (sin(turn), cos(turn));
        if near > 0.15 {
            t.oval(
                ((-0.95 - 0.42 * f64::from(i)) * k, 0.24 * y * k),
                0.15 * k,
                0.14 * k * near,
                mix(rod, INK, 0.72),
            )
            .flat();
        }
    }
    t.bar(-0.78 * k, -0.46 * k, -0.52 * k, 0.46 * k, trim).metal();
    t.oval((-0.26 * k, 0.0), 0.24 * k, 0.62 * k, trim).metal();
    t.oval((-0.12 * k, 0.0), 0.17 * k, 0.5 * k, PEARL);
    fx.tool(t);
}

/// A piston that has struck: it presses in, springs back off the ball turning over, falls and lies there.
fn spent(fx: &mut Fx, at: P, way: f64, age: f64, i: usize, k: f64, gold: bool) {
    let side = [-1.0, 1.0, 0.4][i];
    let press = 1.0 - eo(seg(age, 0.0, 0.05)) + eo(seg(age, 0.07, 0.16));
    let fly = seg(age, 0.09, 0.68);
    let again = seg(age, 0.68, 0.92);
    let h = if fly < 1.0 {
        lerp(MID + 0.3, 0.3, fly) + 4.2 * bump(fly)
    } else {
        0.3 + 0.7 * bump(again)
    };
    // (it turns over about its own middle, well clear of the ball)
    let half = 1.45 * k;
    let back = 0.12 + half + if gold { 4.6 } else { 3.7 } * eo(fly) + 0.35 * again;
    let mid = off(at, way, -back, side * (1.9 * fly + 0.2 * again));
    let roll = side * (1.35 * TAU * fly * (1.0 - 0.18 * fly) + 0.3 * eo(again));
    let p = polar(mid, way + roll, half);
    piston(
        fx,
        up(p, h),
        way + roll,
        k,
        gold,
        14.0 * age * (1.0 - again),
        0.35 + 0.65 * press,
    );
    if fly >= 1.0 {
        fx.dust(mid, 1.1, seg(age, 0.68, 1.1), s_of(i));
    }
}

fn s_of(i: usize) -> u64 {
    400 + 31 * i as u64
}

/// The gun: three valve casings side by side before the ball, cocked on the eighths, each fired in its turn.
fn gun(fx: &mut Fx, s: &Strike) {
    let out = pop(s.on(-4.0, -3.55)) * (1.0 - ei(s.on(-0.55, -0.1)));
    if out <= 0.02 {
        return;
    }
    let place = Place::along(up(s.me, MID + 0.5), s.way);
    let mut t = Tool::new(place);
    let (mut kick, mut all) = ([0.0; 3], 0.0_f64);
    for shot in s.shots.iter().take(3) {
        kick[shot.i] = fade(shot.gone, 0.32);
        all = all.max(fade(shot.gone, 0.22));
    }
    let x0 = lerp(-0.4, 0.55, out);
    // its middle barrel last: it lies on top
    for (i, lane) in LANES.into_iter().enumerate() {
        let back = x0 - 0.42 * kick[i];
        let fired = s.shots.get(i).map_or(-1.0, |shot| shot.gone);
        // a button pops up as its valve is cocked and slams in as it fires
        let cocked = pop(s.on(-3.5 + 0.5 * i as f64, -3.3 + 0.5 * i as f64));
        let up_ = 0.62 * cocked * (1.0 - seg(fired, -0.05, 0.0));
        let y = lane * out;
        t.rod((back - up_, y), (back + 0.2, y), 0.1, SILVER).metal();
        t.oval(
            (back - up_ - 0.06, y),
            0.15,
            0.36,
            if i == 2 { BRASS_HI } else { PEARL },
        );
        t.rod((back + 0.1, y), (back + 1.75, y), 0.4, BRASS).metal();
        t.bar(back + 1.6, y - 0.5, back + 1.95, y + 0.5, BRASS_HI).metal();
        t.oval((back + 1.96, y), 0.12, 0.36, hex(0x2a1016)).flat();
    }
    t.bar(x0 + 0.42, -1.16, x0 + 0.66, 1.16, BRASS_LO).metal();
    t.bar(x0 + 1.12, -1.16, x0 + 1.36, 1.16, BRASS_LO).metal();
    fx.tool(t);
    for shot in s.shots.iter().take(3) {
        let muzzle = off(s.me, s.way, 2.6, LANES[shot.i]);
        let (gone, seed) = (shot.gone, s.seed + shot.i as u64 * 7);
        fx.star(up(off(muzzle, s.way, 0.3, 0.0), MID + 0.8), 1.15, GOLD, gone, seed);
        fx.blast(up(muzzle, MID + 0.2), s.way, 3.2, 0.62, GOLD, gone / 0.42, 3);
        for j in 0..3u64 {
            let u = seg(gone, 0.02 * j as f64, 0.6);
            let p = off(muzzle, s.way, 0.5 + 1.3 * eo(u), 0.7 * rnd2(seed, j) * eo(u));
            fx.puff(up(p, MID), 0.62, SMOKE, if gone > 0.0 { u } else { 1.0 }, seed + j);
        }
        fx.flash(up(muzzle, 2.4), GOLD, 1.3, 2.6, gone);
    }
    // the ball braces on each valve and rocks back with each shot
    let brace = (0..3)
        .map(|i| fade(s.since(-3.5 + 0.5 * f64::from(i)), 0.2))
        .fold(0.0, f64::max);
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, -0.3 * all),
            size: 1.0 + 0.05 * brace,
            squash: -0.16 * all,
            way: s.way,
            ..Pose::REST
        },
    );
}

// ---- FANFARE: the red carpet rolls out, and a ring of heralds blows where it ends

fn fanfare(fx: &mut Fx, s: &Strike) {
    charge(fx, s, GOLD, 0.6, -2.0);
    let Some(shot) = s.shots.first() else { return };
    herald(fx, s);
    carpet(fx, s, shot);
    let (c, r) = (s.spot(), s.reach.max(3.0));
    if s.age < 0.0 {
        return;
    }
    fx.boom(
        up(c, 1.2),
        0.42 * r,
        s.age,
        [hex(0xc26a14), GOLD, hex(0xfff2b4)],
        s.seed,
    );
    heralds(fx, s, c, r);
    for (i, col) in [RED, GOLD, NAVY, WHITE, hex(0xf07a2a)].into_iter().enumerate() {
        fx.scraps(up(c, 1.6), s.age, 1.9, 7, 13.0 + i as f64, col, s.seed + 5 * i as u64);
    }
    // streamers blown out of the heralds' bells
    for i in 0..8u64 {
        let an = i as f64 * TAU / 8.0 + 0.2 + 0.1 * s.age;
        let far = r * (1.0 + (0.5 + 0.35 * rnd(s.seed, 20 + i)) * eo(s.age / 0.4));
        let near = r + 0.5 * (far - r) * seg(s.age, 0.35, 1.0);
        if far - near < 0.25 || s.b > 2.6 {
            continue;
        }
        let pts: Vec<(P, f64)> = (0..=18)
            .map(|j| {
                let u = f64::from(j) / 18.0;
                let curl = 0.22 * u * sin(u * 15.0 - 6.0 * s.age + i as f64);
                (
                    off(c, an, lerp(near, far, u), curl + 0.5 * rnd2(s.seed, 40 + i) * u * u),
                    0.08,
                )
            })
            .collect();
        fx.pipe(MID + 0.2, &pts, [GOLD, WHITE, RED, GOLD, NAVY][i as usize % 5], 0.0);
    }
    for slot in 0..3 {
        let age = s.since_eighth(slot);
        fx.shock(
            c,
            r * (1.06 + 0.12 * slot as f64),
            0.12 + 0.88 * seg(age, 0.0, 0.5),
            GOLD,
        );
    }
    fx.flash(up(c, 3.0), GOLD, 2.4, 0.9 * r, s.age);
}

/// A herald's long trumpet: from `x0` to its bell at `x1`, its banner of `cloth` hanging from it and waving by `wave`.
fn long_horn(t: &mut Tool, x0: f64, x1: f64, k: f64, cloth: Col, wave: f64, blows: f64) {
    let l = x1 - x0;
    let (a, b) = (x0 + 0.14 * l, x0 + 0.62 * l);
    let hang = 1.5 * k;
    let edge = |u: f64, d: f64| (lerp(a, b, u), -d + 0.09 * k * sin(wave + 5.0 * u));
    // the cloth with its swallow's tail, a gold hem, a gold note on it
    let cloth_at = |g: f64| {
        vec![
            edge(g, 0.02 + g),
            edge(1.0 - g, 0.02 + g),
            edge(1.0 - g, hang - 1.6 * g),
            edge(0.5, 0.74 * hang - g),
            edge(g, hang - 1.6 * g),
        ]
    };
    t.slab(&cloth_at(0.0), hex(0xf2b72e)).slab(&cloth_at(0.09), cloth);
    let (nx, ny) = edge(0.5, 0.36 * hang);
    t.oval((nx - 0.07 * k, ny - 0.1 * k), 0.13 * k, 0.1 * k, BRASS_HI)
        .flat()
        .rod(
            (nx + 0.04 * k, ny - 0.08 * k),
            (nx + 0.04 * k, ny + 0.22 * k),
            0.03 * k,
            BRASS_HI,
        )
        .flat();
    t.rod((x0, 0.0), (x1 - 0.8 * k, 0.0), 0.12 * k, BRASS).metal();
    t.rod((a - 0.1 * k, 0.0), (a + 0.02 * k, 0.0), 0.2 * k, BRASS_HI);
    t.rod((b - 0.02 * k, 0.0), (b + 0.1 * k, 0.0), 0.2 * k, BRASS_HI);
    t.bell(x1 - 1.0 * k, x1, 0.12 * k, (0.58 + 0.1 * blows) * k, 0.4, BRASS);
}

/// The shooter's own herald's trumpet: raised on the first beat, blown on the next two.
fn herald(fx: &mut Fx, s: &Strike) {
    let out = pop(s.on(-4.0, -3.5)) * (1.0 - ei(s.on(-0.9, -0.4)));
    if out < 0.05 {
        return;
    }
    let toot = [-3.0, -2.5, -2.0]
        .map(|b| fade(s.since(b), 0.24))
        .into_iter()
        .fold(0.0, f64::max);
    let mut t = Tool::new(Place::along(up(s.me, MID + 0.6), s.way));
    long_horn(&mut t, 0.3, 0.3 + 3.0 * out, 1.05 * out, RED, 5.0 * s.t, toot);
    fx.tool(t);
    for b in [-3.0, -2.5, -2.0] {
        fx.blast(
            up(polar(s.me, s.way, 3.4), MID),
            s.way,
            2.6,
            0.7,
            GOLD,
            s.since(b) / 0.4,
            3,
        );
    }
    fx.pose(
        s.who,
        Pose {
            size: 1.0 + 0.07 * toot,
            squash: 0.08 * toot,
            way: s.way,
            ..Pose::REST
        },
    );
}

/// The red carpet: unrolled along the shot's way as it flies, pulled in after it at the end.
fn carpet(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let gone = eio(s.on(1.4, 3.2));
    if shot.gone <= 0.0 || gone >= 1.0 {
        return;
    }
    let long = shot.len;
    let n = ((shot.u - gone).max(0.0) * long / 0.8).ceil() as u32;
    let pts: Vec<P> = (0..=n)
        .map(|i| shot.at(lerp(gone, shot.u, f64::from(i) / f64::from(n.max(1)))).0)
        .collect();
    if n >= 1 {
        let mut pen = fx.paper();
        for (w, col) in [(2.02, INK), (1.9, hex(0xe0a020)), (1.66, RED_LO), (1.46, RED)] {
            pen.stroke(&pts, w, w, col, 1.0);
        }
        // its pattern of gold lozenges, fast to the page
        let every = 1.7;
        let first = (gone * long / every).ceil() as i32;
        for i in first.max(1)..=((shot.u * long / every) as i32) {
            let (p, a) = shot.at(f64::from(i) * every / long);
            pen.poly(
                &[
                    off(p, a, 0.42, 0.0),
                    off(p, a, 0.0, 0.34),
                    off(p, a, -0.42, 0.0),
                    off(p, a, 0.0, -0.34),
                ],
                hex(0xe8ac2c),
                1.0,
            );
            pen.disc(p, 0.12, RED_LO, 1.0);
        }
    }
    if shot.flies() {
        // the roll at its head, thinner the farther it has run
        let r = lerp(0.85, 0.42, shot.u);
        let mut t = Tool::new(Place::along(up(shot.head, 1.1), shot.way));
        t.bar(-r, -0.98, r, 0.98, RED_LO)
            .bar(-0.7 * r, -0.98, 0.82 * r, 0.98, RED)
            .bar(0.05 * r, -0.98, 0.42 * r, 0.98, mix(RED, WHITE, 0.4))
            .flat();
        for side in [-0.86, 0.86] {
            t.bar(-r, side - 0.07, r, side + 0.07, hex(0xf2b72e)).flat();
        }
        fx.tool(t);
        for i in 0..4u64 {
            let own = (shot.gone * 3.2 + i as f64 / 4.0).fract();
            let p = off(
                shot.head,
                shot.way,
                -0.4 - 1.6 * own,
                1.1 * if i % 2 == 0 { 1.0 } else { -1.0 } * (0.9 + 0.5 * own),
            );
            fx.puff(up(p, 0.4), 0.42, hex(0xe9dcc3), own, s.seed + i);
        }
        fx.streaks(
            up(off(shot.head, shot.way, -r, 0.0), 1.3),
            shot.way,
            3.0,
            0.8,
            WHITE,
            0.9,
        );
    }
}

/// The ring of heralds round `c`: out at once on the one, blowing on the eighths, gone after the third beat.
fn heralds(fx: &mut Fx, s: &Strike, c: P, r: f64) {
    const N: u32 = 8;
    let out = (0.94 + 0.16 * bump(seg(s.age, 0.0, 0.3))) * (1.0 - ei(s.on(2.5, 3.3)));
    if out < 0.06 {
        return;
    }
    let toot = (0..4).map(|i| fade(s.since_eighth(i), 0.2)).fold(0.0, f64::max);
    for i in 0..N {
        let an = f64::from(i) * TAU / f64::from(N) + 0.2 + 0.10 * s.age;
        let mut t = Tool::new(Place::facing(up(c, 1.5), an));
        let k = 0.235 * r * out;
        let x1 = r * out * (1.0 + 0.05 * toot);
        long_horn(
            &mut t,
            0.27 * r * out,
            x1,
            k,
            if i % 2 == 0 { RED } else { NAVY },
            6.0 * s.t + f64::from(i),
            toot,
        );
        fx.tool(t);
        for slot in 0..3 {
            let u = s.since_eighth(slot) / 0.4;
            fx.blast(up(polar(c, an, x1), MID - 0.1), an, 0.42 * r, 0.42, GOLD, u, 2);
        }
    }
}

/// What the fanfare leaves on the page: its confetti.
fn confetti(fx: &mut Fx, s: &Strike) {
    let (c, r) = (s.spot(), s.reach.max(3.0));
    let lies = seg(s.age, 0.55, 1.3);
    if lies <= 0.0 || !fx.seen(c, 1.4 * r) {
        return;
    }
    let mut pen = fx.paper();
    for i in 0..(70.0 * lies) as u64 {
        let p = polar(c, rnd(s.seed, 300 + i) * TAU, 1.3 * r * rnd(s.seed, 400 + i).sqrt());
        let (a, k) = (rnd(s.seed, 500 + i) * TAU, 0.13 + 0.09 * rnd(s.seed, 600 + i));
        let col = [RED, GOLD, NAVY, WHITE, hex(0xf07a2a)][i as usize % 5];
        let quad = |g: f64| {
            [
                off(p, a, g, 0.6 * g),
                off(p, a, -g, 0.6 * g),
                off(p, a, -g, -0.6 * g),
                off(p, a, g, -0.6 * g),
            ]
        };
        pen.poly(&quad(k + 0.05), INK, 0.5).poly(&quad(k), col, 1.0);
    }
}

// ---- DOUBLE TONGUE: one tongue as long as the page, slapping on the one and on two

fn double_tongue(fx: &mut Fx, s: &Strike) {
    let Some(first) = s.shots.first() else { return };
    charge(fx, s, hex(0xff6a86), 0.8, -2.0);
    // the shot whose turn it is: the tongue is one, it goes out twice
    let now = s.shots.iter().rfind(|shot| shot.gone > -0.12).unwrap_or(first);
    let way = now.at(0.02).1;
    let mouth = mouth(fx, s, way);
    if s.b < -2.0 {
        lips(fx, s, mouth, way);
    }
    for shot in &s.shots {
        tongue(fx, s, shot, mouth);
    }
}

/// How long a slap holds, and how long the tongue takes home after it.
const SLAP: (f64, f64) = (0.13, 0.42);

/// The horn's bell as the mouth it comes out of, before the shooter toward `way`: where its middle is.
fn mouth(fx: &mut Fx, s: &Strike, way: f64) -> P {
    let out = pop(s.on(-4.0, -3.5)) * (1.0 - ei(s.on(3.1, 3.7)));
    let spit = s.shots.iter().map(|shot| fade(shot.gone, 0.3)).fold(0.0, f64::max);
    let gulp = s
        .shots
        .iter()
        .map(|shot| fade(shot.age - SLAP.0 - SLAP.1, 0.3))
        .fold(0.0, f64::max);
    let x1 = 0.75 + 1.35 * out - 0.25 * spit + 0.2 * gulp;
    let at = polar(s.me, way, x1);
    if out > 0.05 {
        let mut t = Tool::new(Place::along(up(s.me, MID + 0.2), way));
        t.bell(0.45, x1, 0.34, (1.02 + 0.2 * spit - 0.12 * gulp) * out, 0.75, BRASS);
        fx.tool(t);
    }
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), way, -0.24 * spit),
            squash: -0.16 * spit + 0.12 * gulp,
            way,
            ..Pose::REST
        },
    );
    at
}

/// The wind-up: the tongue's tip comes out and licks round the bell's lip, once a beat.
fn lips(fx: &mut Fx, s: &Strike, mouth: P, way: f64) {
    let out = eo(s.on(-3.5, -3.2)) * (1.0 - ei(s.on(-2.25, -2.05)));
    if out <= 0.05 {
        return;
    }
    let round = 2.6 * sin((s.b + 3.5) * PI);
    let tip = off(
        mouth,
        way,
        0.35 + 0.25 * (1.0 + cos(round * 0.6)),
        0.85 * sin(round * 0.6),
    );
    let tip = along(mouth, tip, out);
    let bend = along(mouth, off(mouth, way, 0.75, 0.0), out);
    let pts: Vec<(P, f64)> = (0..=10)
        .map(|i| {
            let u = f64::from(i) / 10.0;
            (along(along(mouth, bend, u), along(bend, tip, u), u), 0.3 + 0.12 * u)
        })
        .collect();
    fx.pipe(MID + 0.7, &pts, TONGUE, 0.0);
    let age = s.since(s.b.floor()).max(0.0);
    fx.splash(up(tip, MID + 0.6), Some(way), age, 0.5, 5, 4.5, WET, s.seed + 9);
}

/// The tongue on the way of `shot`: out, the slap, home.
fn tongue(fx: &mut Fx, s: &Strike, shot: &Shot, mouth: P) {
    let home = ei(seg(shot.age, SLAP.0, SLAP.0 + SLAP.1));
    if shot.gone <= 0.0 || home >= 1.0 {
        return;
    }
    // it starts slow and rushes the last of the way
    let u = if shot.age < 0.0 {
        0.35 * shot.u + 0.65 * shot.u * shot.u
    } else {
        1.0 - home
    };
    let side = if shot.i.is_multiple_of(2) { 1.0 } else { -1.0 };
    let long = shot.len * u;
    let slap = if shot.age >= 0.0 {
        1.0 - seg(shot.age, SLAP.0, SLAP.0 + 0.05)
    } else {
        0.0
    };
    // a swing through its whole length that dies toward the slap and comes back with the pull home
    let wild = 0.75 * (1.0 - shot.u * shot.u) + 0.55 * bump(home);
    let n = (long / 0.35).ceil().clamp(6.0, 80.0) as u32;
    let mut pts: Vec<(P, f64)> = (0..=n)
        .map(|i| {
            let q = f64::from(i) / f64::from(n);
            let (p, a) = shot.at(u * q);
            let sway = side * wild * bump(q) * sin(q * long * 0.75 - 16.0 * shot.gone);
            let thick = lerp(0.36, 0.5, q) + 0.14 * seg(q * long, long - 1.2, long - 0.4);
            // (from the mouth, not from the ball's rim)
            let p = along(mouth, p, seg(q * long, 0.0, 2.5));
            (off(p, a, 0.0, sway), thick * (1.0 - 0.2 * home))
        })
        .collect();
    let (touch, way) = shot.at(1.0);
    let h = MID + 0.35;
    if slap > 0.0 {
        // it wraps its tip round the ball it slaps
        let c = off(touch, way, 1.0, 0.0);
        let wrap: Vec<(P, f64)> = (0..=16)
            .map(|i| {
                let v = f64::from(i) / 8.0 - 1.0;
                (polar(c, way + PI + 1.15 * v * slap, 1.2), 0.46 - 0.12 * v * v)
            })
            .collect();
        pts.truncate(pts.len().saturating_sub(2));
        fx.pipe(h, &pts, TONGUE, 0.0);
        fx.pipe(h, &wrap, TONGUE, 0.0);
    } else {
        fx.pipe(h, &pts, TONGUE, 0.0);
    }
    // the groove down its middle, and the wet light on it
    let groove: Vec<(P, f64)> = pts.iter().skip(1).map(|&(p, _)| (p, 0.06)).collect();
    fx.band(h, groove, TONGUE_LO, 0.0, false, 1.0);
    let tip = pts.last().map_or(touch, |p| p.0);
    if shot.flies() {
        fx.streaks(up(off(tip, shot.way, -0.4, 0.0), MID), shot.way, 3.2, 0.7, WHITE, 0.9);
    } else {
        fx.splash(
            up(touch, MID + 0.5),
            Some(way + PI),
            shot.age,
            0.7,
            16,
            9.0,
            WET,
            s.seed + shot.i as u64,
        );
    }
}

/// What the tongue leaves: two long wet licks on the page, shining.
fn licks(fx: &mut Fx, s: &Strike) {
    for (i, m) in s.marks.iter().enumerate().filter(|(_, m)| m.age >= 0.0) {
        let dry = 1.0 - 0.45 * seg(m.age, 0.0, 6.0);
        let a = rnd2(s.seed, 700 + i as u64) * 0.6;
        // (soaked paper with a dark tide line, and the lamp's gloss on it while it is wet)
        fx.stain()
            .oval(m.at, 1.95, 0.95, a, hex(0xb99a94), 0.8 * dry)
            .oval(m.at, 1.8, 0.82, a, hex(0xd9b9b4), 0.9 * dry)
            .oval(m.at, 1.2, 0.5, a, hex(0xecd3cf), 0.8 * dry);
        let mut pen = fx.paper();
        let gloss = 0.95 * (1.0 - 0.8 * seg(m.age, 0.5, 6.0));
        let shine: Vec<P> = (0..=10)
            .map(|j| {
                let an = PI + 0.55 + f64::from(j) * 0.135;
                let (x, y) = (1.5 * cos(an), 0.62 * sin(an));
                (m.at.0 + x * cos(a) - y * sin(a), m.at.1 + x * sin(a) + y * cos(a))
            })
            .collect();
        pen.stroke(&shine, 0.13, 0.04, WHITE, gloss);
        for j in 0..6u64 {
            let p = polar(m.at, rnd(s.seed, 720 + j) * TAU, 1.5 + 1.4 * rnd(s.seed, 740 + j));
            let r = 0.12 + 0.14 * rnd(s.seed, 760 + j);
            pen.disc(p, r + 0.03, hex(0x9a7a78), 0.8 * dry)
                .disc(p, r, hex(0xe6cfd0), 0.9 * dry)
                .disc((p.0 - 0.3 * r, p.1 - 0.35 * r), 0.35 * r, WHITE, gloss);
        }
    }
}

// ---- HIGH C: the ball climbs its ledger lines and lets go of the note that burns

/// How long the beam stands, beats.
const BURNS: f64 = 2.5;
/// How long before the one it leaves the bell, seconds.
const LEAVES: f64 = 0.075;

fn high_c(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (way, end) = (s.way, shot.end());
    fx.dim(0.5 * eio(s.on(-4.0, -1.5)) * (1.0 - eio(s.on(BURNS, 3.6))));
    charge(fx, s, GOLD, 1.0, -0.12);
    ledger(fx, s);
    let muzzle = big_bell(fx, s, way);
    if s.b < 0.0 {
        // where it will go: dashes running out along its lane
        let on = seg(s.b, -2.0, -1.6);
        let l = dist(muzzle, end);
        let step = 1.5;
        let run = (s.t * 9.0) % step;
        let mut pen = fx.light();
        for i in 0..((l * on / step) as u32) {
            let d = f64::from(i) * step + run;
            pen.line(polar(muzzle, way, d), polar(muzzle, way, d + 0.7), 0.13, GOLD, 0.9);
        }
    }
    if let Some(head) = head(s, shot, muzzle) {
        beam(fx, s, muzzle, polar(muzzle, way, head), way, head < dist(muzzle, end));
    }
}

/// How far from `from` the note has got: it leaves the bell a moment before the one, is on the ball on it, and goes on
/// to the page's edge while the picture stands still.
fn head(s: &Strike, shot: &Shot, from: P) -> Option<f64> {
    let run = seg(s.now, -LEAVES, 0.0);
    let (ball, edge) = (dist(from, shot.at(1.0).0), dist(from, shot.end()));
    (run > 0.0).then(|| (ball * eo(run) + 200.0 * s.now.max(0.0)).min(edge))
}

/// The ball as the note itself: its ledger lines slam in under it a beat each, and it stands higher on every one.
fn ledger(fx: &mut Fx, s: &Strike) {
    let gone = seg(s.age, 0.0, 0.12);
    if gone >= 1.0 {
        fx.chips(up(s.me, MID), None, s.age, 0.8, 14, 9.0, INK, s.seed + 3);
        return;
    }
    let mut lift = 0.0;
    for (j, (b, y)) in [(-4.0, -1.05), (-3.0, 0.0), (-2.0, 1.05)].into_iter().enumerate() {
        let age = s.since(b);
        if age < 0.0 {
            continue;
        }
        let u = pop(seg(age, 0.0, 0.16));
        lift += 0.75 * eo(age / 0.2);
        let long = 2.15 * u;
        let hot = eio(seg(s.b, -1.2, 0.0));
        let mut t = Tool::new(Place::facing(up(s.me, LOW), 0.0));
        t.rod((-long, y), (long, y), 0.13, mix(hex(0x2b2140), hex(0xffd23c), hot))
            .metal();
        fx.tool(t);
        for side in [-1.0, 1.0] {
            fx.star(
                up((s.me.0 + side * 2.0, s.me.1 - y), LOW),
                0.7,
                GOLD,
                age,
                s.seed + j as u64,
            );
        }
    }
    let shake = 0.05 * eio(s.on(-2.0, 0.0));
    fx.pose(
        s.who,
        Pose {
            lift,
            off: (
                shake * rnd2((s.t * 30.0) as u64, 1),
                shake * rnd2((s.t * 30.0) as u64, 2),
            ),
            glow: s.on(-4.0, 0.0),
            white: 0.4 * ei(s.on(-1.0, 0.0)),
            ..Pose::REST
        },
    );
}

/// The horn's bell swung out toward `way`, wide enough to swallow a ball: where its mouth is.
fn big_bell(fx: &mut Fx, s: &Strike, way: f64) -> P {
    let out = pop(s.on(-2.0, -1.5)) * (1.0 - ei(s.on(2.9, 3.5)));
    let x1 = 0.6 + 2.1 * out;
    let at = polar(s.me, way, x1);
    if out <= 0.05 {
        return at;
    }
    let burns = s.b >= 0.0 && s.b < BURNS;
    // it draws itself in before the note, and is blown open by it
    let draw = bump(s.on(-0.8, 0.05));
    let blown = if burns { 1.0 + 0.06 * sin(s.t * 70.0) } else { 1.0 };
    let kick = 0.4 * fade(s.age, 0.5) + if burns { 0.12 } else { 0.0 };
    let mut t = Tool::new(Place::along(up(polar(s.me, way, -kick), MID + 0.7), way));
    let r1 = 1.5 * out * blown * (1.0 - 0.22 * draw);
    t.bell(0.5, x1, 0.36, r1, 0.62, BRASS);
    let lit = eio(s.on(-1.5, -0.1)) * (1.0 - s.on(BURNS, 3.0));
    if lit > 0.05 {
        t.oval((x1, 0.0), 0.3 * r1, 0.72 * r1 * lit, hex(0xffb428))
            .flat()
            .oval((x1, 0.0), 0.2 * r1, 0.5 * r1 * lit, WHITE)
            .flat();
    }
    fx.tool(t);
    fx.glow(up(at, MID), 2.4 * lit, GOLD, 0.5 * lit);
    if s.b < 0.0 {
        // the air it takes in
        for i in 0..7u64 {
            let own = (s.t * 2.6 + i as f64 / 7.0).fract();
            let an = way + 1.0 * rnd2(s.seed, 800 + i);
            let (r0, r1) = (4.4 * (1.0 - own) + 0.4, 4.4 * (1.0 - own) + 1.5);
            fx.trail(
                MID + 0.5,
                &[polar(at, an, r1), polar(at, an, r0)],
                0.16,
                WHITE,
                0.8 * out * bump(own),
            );
        }
    }
    if s.b >= 0.0 {
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), way, -kick),
                squash: -0.12 * if burns { 1.0 } else { 0.0 },
                way,
                glow: if burns { 1.0 } else { 0.0 },
                ..Pose::REST
            },
        );
    }
    at
}

/// The note: a bar of white fire from `from` to `to`, its edges torn into flames that run out along it; `runs` while it
/// is still on its way to the page's edge, a round white head on it.
fn beam(fx: &mut Fx, s: &Strike, from: P, to: P, way: f64, runs: bool) {
    let left = 1.0 - ei(s.on(BURNS - 0.35, BURNS + 0.25));
    if left > 0.02 {
        // it swells again on every eighth
        let beat = (0..5).map(|i| fade(s.since_eighth(i), 0.22)).fold(0.0, f64::max);
        let w = (0.78 + 0.34 * beat) * left;
        let l = dist(from, to) + 1.0;
        let place = Place::along(up(from, 1.5), way);
        let flick = (s.t * 24.0) as u64;
        let mut t = Tool::new(place);
        for (k, wild, col) in [
            (1.32, 0.42, hex(0xc4500f)),
            (1.06, 0.34, hex(0xff9d1c)),
            (0.80, 0.24, hex(0xffd84a)),
            (0.52, 0.10, hex(0xfff6c8)),
            (0.34, 0.0, WHITE),
        ] {
            let n = (l / 0.7) as u32;
            let edge = |up_: f64, i: u32| {
                let tooth = if i.is_multiple_of(2) {
                    1.0 + wild
                } else {
                    1.0 - 0.3 * wild
                };
                let own = 1.0 + 0.6 * wild * rnd2(flick * 3 + (up_ > 0.0) as u64, u64::from(i));
                let open = lerp(0.62, 1.0, seg(f64::from(i), 0.0, 4.0));
                let x = (f64::from(i) + if i.is_multiple_of(2) { 0.75 } else { 0.0 }) * l / f64::from(n);
                let x = x.min(l);
                // its head is round while it runs
                let blunt = if runs { seg(l - x, 0.0, 1.5) } else { 1.0 };
                (x, up_ * w * k * tooth * own * open * (blunt * (2.0 - blunt)).sqrt())
            };
            let mut pts: Vec<P> = (0..=n).map(|i| edge(1.0, i)).collect();
            pts.extend((0..=n).rev().map(|i| edge(-1.0, i)));
            t.slab(&pts, col).flat();
        }
        fx.tool(t);
        // fronts of sound running out along it
        for i in 0..4 {
            let d = ((s.age * 34.0 + 6.5 * f64::from(i)) % 26.0) + 1.0;
            if d < l {
                fx.arc3(
                    up(polar(from, way, d - 2.2), 1.6),
                    2.2,
                    way - 0.75,
                    way + 0.75,
                    0.3,
                    hex(0xfff0b0),
                    0.95 * left,
                );
            }
        }
        // (five lights along it, each as strong as its part of it is long)
        let part = (l / 14.0).min(1.0);
        for i in 0..5 {
            let p = along(from, to, (f64::from(i) + 0.5) / 5.0);
            fx.lit(up(p, 2.0), GOLD, 1.7 * left * part, 4.2);
            fx.glow(up(p, 2.0), 3.4, GOLD, 0.16 * left * part);
        }
        let lane = s.age;
        fx.embers(
            up(from, MID + 0.4),
            Some(way),
            lane % 0.3,
            0.4,
            14,
            17.0,
            GOLD,
            s.seed + (lane / 0.3) as u64,
        );
        // it parts round every ball it goes through
        for b in s.blows.iter().filter(|b| b.landed() && !b.popped) {
            for (r, a) in [(1.42, 1.0), (1.85, 0.8)] {
                fx.arc3(
                    up(b.at, MID + 0.5),
                    r,
                    way + PI - 1.35,
                    way + PI + 1.35,
                    0.3,
                    hex(0xfff0b0),
                    a * left,
                );
            }
        }
    }
    // the trench it burnt glows out
    let cool = 1.0 - s.on(1.5, 4.4);
    if cool > 0.0 {
        let mut pen = fx.light();
        for (w, col, a) in [
            (0.9, hex(0xd4430c), 0.6),
            (0.5, hex(0xff8a1c), 0.8),
            (0.2, hex(0xffe27a), 0.9),
        ] {
            pen.line(from, to, w * (0.4 + 0.6 * cool), col, a * cool);
        }
    }
    for i in 0..12u64 {
        let u = s.on(1.9 + 0.1 * (i % 4) as f64, 3.9);
        if u > 0.0 {
            let p = off(
                along(from, to, (i as f64 + rnd(s.seed, 900 + i)) / 12.0),
                way,
                0.0,
                0.5 * rnd2(s.seed, 920 + i),
            );
            fx.puff(up(p, 0.6 + 1.5 * u), 0.8, hex(0x8a7a78), u, s.seed + i);
        }
    }
}

/// What the high C leaves: a trench burnt through the paper to its edge.
fn trench(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let from = polar(s.me, s.way, 2.4);
    // (it burns as the note passes)
    let Some(l) = head(s, shot, from) else { return };
    let to = polar(from, s.way, l);
    let ragged = |w: f64, seed: u64| -> Vec<P> {
        let n = (l / 0.55).ceil().max(2.0) as u32;
        let edge = |side: f64| {
            move |i: u32| {
                let u = f64::from(i) / f64::from(n);
                let wild = 0.75 + 0.5 * rnd(s.seed + seed + (side > 0.0) as u64, u64::from(i));
                (u, side * w * wild)
            }
        };
        let mut pts: Vec<P> = (0..=n).map(edge(1.0)).collect();
        pts.extend((0..=n).rev().map(edge(-1.0)));
        pts.into_iter()
            .map(|(u, y)| off(along(from, to, u), s.way, 0.0, y))
            .collect()
    };
    let mut pen = fx.paper();
    for (w, col, a) in [
        (0.95, hex(0x8a5a2c), 0.45),
        (0.66, hex(0x4c2a16), 0.7),
        (0.36, hex(0x20120e), 0.85),
    ] {
        pen.poly(&ragged(w, (w * 100.0) as u64), col, a);
    }
}
