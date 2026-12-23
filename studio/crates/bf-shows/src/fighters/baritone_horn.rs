//! BARITONE HORN's show ([`Show`]): the toreador. A baritone, like the bullfighter in the opera; a horn, like the bull. It
//! wears gold epaulettes and a rose and does almost nothing: the enemy wears horns from the party shop, and it is the enemy
//! that does all the running. The one real bull is never hurt.
//!
//! - Ordinary, Ole! (straight, split): the cape is shaken before the enemy, it scrapes, it charges; the cape is whisked away,
//!   and behind it stood a cowbell as big as a door. The horns fly off its head and on to its friends.
//! - LV2, POINT TAKEN (3 shots): a red plank fence: its horns go through the boards and stick; the plank comes off, spins on
//!   them, takes it up like a helicopter, and lets go.
//! - LV3, LOVE AT FIRST SIGHT (trap): a real bull trots in, sees the horns, and licks the enemy from chin to brow. It stays,
//!   turns round, wiggles, and next turn it sits down on it.
//! - LOW, THE ROSE (giant): the cape grows as big as the page, is thrown over the enemy and spun up into a bud; nothing; and
//!   it opens, a rose as big as the page with the enemy in its heart, and spits it out.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, bump, cos, dist, ei, eio, eo, fade, lerp, polar, pop, ring, rnd, seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, INK, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, Wear, Worn, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(ole).hit(Hit { star: 0.7, ..Hit::FULL }),
    lv2: Act::new(point_taken).hit(Hit { star: 0.7, ..Hit::FULL }),
    lv3: Act::new(first_sight).hit(Hit { star: 0.4, ..Hit::FULL }),
    low: Act::new(the_rose).hit(Hit {
        star: 0.0,
        light: 0.4,
        ..Hit::FULL
    }),
    wears: Some(worn),
};

/// The cape and its border and lining; what it is in the folds.
const WINE: Col = hex(0xb8174a);
const GOLD: Col = hex(0xf6b930);
const HORN: Col = hex(0xf7ecd2);
const TIP: Col = hex(0x4a2f3a);
const RIBBON: Col = hex(0xd5303c);
const BOARD: Col = hex(0xc8393a);
const HIDE: Col = hex(0x4b4660);
const MUZZLE: Col = hex(0xf3d9c4);
const LEAF: Col = hex(0x3f9e46);

/// Horns from the party shop on a head whose middle is `at`: two horns on a ribbon, and a small bell under its chin; `k` big,
/// turned by `roll`.
fn horns(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    for d in [-1.0, 1.0] {
        horn(&mut t, (0.62 * d, 0.78), d, k);
    }
    let band: Vec<P> = (0..=8)
        .map(|i| polar((0.0, 0.0), PI * (0.18 + 0.08 * f64::from(i)), 1.0))
        .collect();
    t.taper(&band, 0.13 * k, 0.13 * k, RIBBON);
    fx.tool(t);
}

/// One horn on the page of `t`, its root at `p`, bent out to the side `d`.
fn horn(t: &mut Tool, p: P, d: f64, k: f64) {
    let line = smooth(
        &[
            p,
            (p.0 + 0.5 * d, p.1 + 0.2),
            (p.0 + 0.82 * d, p.1 + 0.62),
            (p.0 + 0.72 * d, p.1 + 1.1),
        ],
        4,
    );
    t.taper(&line, 0.3 * k, 0.07 * k, HORN);
    let n = line.len();
    t.taper(&line[n - 4..], 0.14 * k, 0.07 * k, TIP).flat();
}

/// The little bell at its chin.
fn chin_bell(fx: &mut Fx, at: P3, swing: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, swing).scaled(k, k));
    t.slab(&[(-0.2, -0.95), (0.2, -0.95), (0.36, -1.5), (-0.36, -1.5)], GOLD)
        .metal();
    t.dot((0.0, -1.56), 0.12 * k, TIP);
    fx.tool(t);
}

/// The cape, hung up by the middle of its upper edge at `at`: `wide` open (0 a rag, 1 whole), its hem blown to the side by
/// `blow`, turned by `roll`, `k` big.
fn cape(fx: &mut Fx, at: P3, roll: f64, wide: f64, blow: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let w = 0.35 + 1.55 * wide;
    let hem = |v: f64, lift: f64| {
        // from its left corner (-1) to its right one (1)
        let wave = 0.17 * sin(v * 7.0 + 3.0 * blow);
        (w * v + blow * (1.0 - 0.2 * v * v), -2.75 + 0.42 * v * v + wave + lift)
    };
    let top = 0.24 + 0.36 * wide;
    let mut line = vec![(-top, 0.05), (0.0, 0.12), (top, 0.05), (0.62 * w + 0.35 * blow, -1.25)];
    line.extend((0..=16).rev().map(|i| hem(f64::from(i) / 8.0 - 1.0, 0.0)));
    line.push((-0.62 * w + 0.35 * blow, -1.25));
    t.slab(&line, WINE);
    for (i, v) in [-0.62, -0.2, 0.25, 0.66].into_iter().enumerate() {
        let foot = hem(v, 0.3);
        let col = if i % 2 == 0 {
            mix(WINE, INK, 0.42)
        } else {
            mix(WINE, WHITE, 0.24)
        };
        t.taper(
            &[(0.5 * top * v, -0.15), (0.55 * foot.0, 0.5 * foot.1), foot],
            0.03 * k,
            0.17 * k,
            col,
        )
        .flat();
    }
    let border: Vec<P> = (0..=16).map(|i| hem(f64::from(i) / 8.0 - 1.0, 0.12)).collect();
    t.taper(&border, 0.15 * k, 0.15 * k, GOLD);
    fx.tool(t);
}

/// Gold epaulettes and a rose: what the toreador wears while it is its turn.
fn toreador(fx: &mut Fx, s: &Strike) {
    let k = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(3.2, 3.8)));
    if k <= 0.03 {
        return;
    }
    let proud = bump(s.on(0.4, 1.6));
    fx.pose(
        s.who,
        Pose {
            off: (0.0, -0.18 * proud),
            squash: 0.1 * proud,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let mut t = Tool::new(Place::facing(up((s.me.0, s.me.1 - 0.18 * proud), MID + 0.6), 0.0).scaled(k, k));
    for d in [-1.0, 1.0] {
        for i in 0..4 {
            let x = d * (0.72 + 0.19 * f64::from(i));
            t.rod((x, 0.5), (x + 0.03 * d, 0.02), 0.075 * k, mix(GOLD, INK, 0.12));
        }
        t.slab(
            &smooth(
                &[
                    (0.58 * d, 0.45),
                    (0.7 * d, 0.78),
                    (1.1 * d, 0.76),
                    (1.42 * d, 0.42),
                    (0.98 * d, 0.36),
                    (0.58 * d, 0.45),
                ],
                3,
            ),
            GOLD,
        )
        .metal();
    }
    t.slab(
        &smooth(&[(0.3, 1.0), (0.62, 1.28), (0.95, 1.2), (0.7, 0.98), (0.3, 1.0)], 3),
        LEAF,
    );
    t.dot((0.1, 1.16), 0.34 * k, WINE);
    t.dot((0.02, 1.22), 0.17 * k, mix(WINE, WHITE, 0.3)).flat();
    fx.tool(t);
}

/// The ball that stands at `at`.
fn ball_at(s: &Strike, at: P) -> Option<usize> {
    (s.foes.iter().chain(&s.mates))
        .find(|f| dist(f.at, at) < 0.3)
        .map(|f| f.ball)
}

/// The enemy's charge: how far behind its place it is (balls), scraping backward on -2.5, -2 and -1.5 and off at -1; and how
/// high it hops.
fn charge(s: &Strike) -> (f64, f64) {
    let back = 1.05 * (eo(s.on(-2.5, -2.2)) + eo(s.on(-2.0, -1.7)) + eo(s.on(-1.5, -1.2)));
    let u = s.on(-1.0, 0.0);
    let hop = if u > 0.0 && u < 1.0 {
        bump((u * 4.0).fract())
    } else {
        0.0
    };
    (back * (1.0 - u * u), hop)
}

/// The enemy in its horns as it scrapes and runs: `dir` is the way of the one it is angry with (it runs against it).
fn bullish(fx: &mut Fx, s: &Strike, at: P, dir: f64) {
    let (back, hop) = charge(s);
    let on = pop(s.on(-3.5, -3.25));
    let runs = s.on(-1.0, -0.8);
    let me = (at.0 + back * dir, at.1 - 0.35 * hop);
    if let Some(i) = ball_at(s, at) {
        fx.pose(
            i,
            Pose {
                off: (back * dir, -0.35 * hop),
                roll: -dir * (16.0 * runs + 10.0 * sin(PI * 2.0 * s.b) * (1.0 - runs) * on),
                squash: 0.12 * runs,
                way: 0.0,
                ..Pose::REST
            },
        );
    }
    let tilt = -dir * (0.5 * runs + 0.16 * sin(PI * 2.0 * s.b) * (1.0 - runs));
    horns(fx, up(me, MID + 0.5), tilt, on);
    chin_bell(fx, up(me, MID + 0.5), 0.5 * sin(9.0 * s.b), on);
    for (i, b) in [-2.5, -2.0, -1.5, -1.0, -0.75, -0.5, -0.25].into_iter().enumerate() {
        let from = (
            at.0 + dir * (1.05 * (i as f64).min(3.0) * if i > 3 { 1.0 - 0.33 * (i as f64 - 3.0) } else { 1.0 } - 0.9),
            at.1 + 0.95,
        );
        fx.dust(from, 0.9, seg(s.since(b), 0.0, 0.45), s.seed + i as u64);
    }
}

// ---- Ole!

/// A cowbell as big as a door, hung up at `at`, swung by `swing`.
fn cowbell(fx: &mut Fx, at: P3, swing: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, swing).scaled(k, k));
    let loop_: Vec<P> = (0..=8)
        .map(|i| polar((0.0, 0.1), PI * f64::from(i) / 8.0, 0.5))
        .collect();
    t.taper(&loop_, 0.13 * k, 0.13 * k, mix(GOLD, INK, 0.35));
    t.dot((0.0, -3.2), 0.42 * k, TIP);
    t.slab(
        &smooth(
            &[
                (-0.8, 0.0),
                (0.0, 0.12),
                (0.8, 0.0),
                (1.02, -0.6),
                (1.5, -3.0),
                (0.0, -3.16),
                (-1.5, -3.0),
                (-1.02, -0.6),
                (-0.8, 0.0),
            ],
            3,
        ),
        GOLD,
    )
    .metal();
    t.taper(
        &[(-1.46, -2.72), (0.0, -2.88), (1.46, -2.72)],
        0.17 * k,
        0.17 * k,
        mix(GOLD, INK, 0.22),
    );
    for d in [-1.0, 1.0] {
        t.dot((0.72 * d, -0.42), 0.1 * k, mix(GOLD, INK, 0.45)).flat();
    }
    fx.tool(t);
}

fn ole(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let dir = s.dir();
    fx.no_ring();
    toreador(fx, s);
    let at = s.blows.first().map(|b| b.at).or(s.aim).unwrap_or(shot.at(1.0).0);
    // where the cape is shaken: between the two, at the enemy's door
    let door = (at.0 - 2.35 * dir, at.1 - 1.75);
    let flies = eio(s.on(-4.0, -3.5));
    let shake = 0.75 * sin(TAU * 2.0 * s.b) * s.on(-3.5, -3.3) * (1.0 - s.on(-1.2, -1.0));
    let away = eo(s.on(-0.22, 0.5));
    let hung = (
        lerp(lerp(s.me.0, door.0, flies), door.0 - 4.6 * dir, away),
        lerp(lerp(s.me.1 - 0.5, door.1, flies), door.1 - 2.4, away) - 1.2 * bump(flies),
    );
    if s.b < 1.0 {
        cape(
            fx,
            up(hung, MID + 1.6),
            dir * 1.5 * away,
            0.35 + 0.65 * s.on(-3.9, -3.4),
            shake - 1.2 * dir * bump(away),
            1.12 * (1.0 - ei(s.on(0.4, 0.8))),
        );
    }
    if s.b >= -0.24 {
        // and what stood behind it
        let gone = ei(s.on(2.4, 2.9));
        let rung = 0.32 * ring(s.now, 2.4, 1.4) * -dir;
        cowbell(
            fx,
            up((door.0 + 0.12 * dir, door.1 + 0.1 - 9.0 * gone), LOW + 0.3),
            rung,
            1.0,
        );
        for i in 0..3 {
            let u = seg(s.now, 0.08 * f64::from(i), 0.5 + 0.08 * f64::from(i));
            if u > 0.0 && u < 1.0 {
                fx.ring3(
                    up((door.0, door.1 + 1.6), MID + 0.2),
                    1.6 + 2.6 * eo(u),
                    0.12,
                    GOLD,
                    0.8 * (1.0 - u),
                );
            }
        }
    }
    if s.b < 0.0 {
        bullish(fx, s, at, dir);
        return;
    }
    // the horns and the bell fly off its head and on
    let hit = s.blows.first().filter(|b| b.landed());
    let mut next = s.shots.iter().filter(|q| q.from_hit);
    for i in 0..3u64 {
        let (p, a, k) = match next.next() {
            Some(q) if q.u < 1.0 => (q.at(q.u.max(0.0)).0, 14.0 * q.u, 1.0),
            Some(q) => {
                let (p, _) = q.at(1.0);
                (p, 14.0, 1.0 - ei(s.on(2.0, 2.4)))
            }
            None => {
                let u = seg(s.age, 0.0, 0.8);
                let way = -PI / 2.0 + (i as f64 - 1.0) * 0.8;
                let p = polar(at, way, 4.2 * eo(u));
                ((p.0, p.1 + 3.4 * u * u), 9.0 * u, 1.0 - ei(seg(u, 0.6, 1.0)))
            }
        };
        if k > 0.03 {
            let mut t = Tool::new(Place::facing(up(p, MID + 1.0), a).scaled(k, k));
            if i < 2 {
                horn(&mut t, (-0.4, -0.5), if i == 0 { 1.0 } else { -1.0 }, k);
            } else {
                t.slab(&[(-0.22, 0.3), (0.22, 0.3), (0.42, -0.35), (-0.42, -0.35)], GOLD)
                    .metal();
            }
            fx.tool(t);
        }
    }
    // it is still ringing
    if let Some(b) = hit.filter(|b| !b.popped) {
        let hum = 0.16 * fade(s.now, 1.5 * s.beat) * sin(s.t * 95.0);
        fx.pose(
            b.ball,
            Pose {
                off: (hum, 0.0),
                squash: -0.26 * fade(s.now, 0.25),
                way: 0.0,
                roll: 7.0 * ring(s.now, 3.0, 1.3),
                ..Pose::REST
            },
        );
    }
}

// ---- POINT TAKEN

/// One board of the fence, its middle at `at`, turned by `a`: red with a white stripe.
fn board(fx: &mut Fx, at: P3, a: f64, long: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, a).scaled(k, k));
    t.bar(-long, -0.36, long, 0.36, BOARD);
    t.bar(-long, -0.09, long, 0.09, HORN).flat();
    for d in [-1.0, 1.0] {
        t.dot((d * (long - 0.35), 0.2), 0.07 * k, TIP).flat();
    }
    fx.tool(t);
}

fn point_taken(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    toreador(fx, s);
    let at = s.blows.first().map(|b| b.at).or(s.aim).unwrap_or(s.to);
    let fence = at.0 - 1.35 * dir;
    let up_ = pop(s.on(-0.9, -0.55)) * (1.0 - ei(s.on(3.2, 3.7)));
    // the fence: four boards on two posts, seen edge-on where the horns come through
    for d in [-1.0, 1.0] {
        let y = at.1 + 1.95 * d;
        if up_ > 0.03 {
            board(fx, up((fence, y), LOW), PI / 2.0, 0.9 * up_, 1.0);
        }
    }
    if s.b < 0.0 {
        bullish(fx, s, at, dir);
        board(fx, up((fence, at.1), LOW), PI / 2.0, 1.25 * up_, 1.0);
        return;
    }
    let landed = s.blows.first().is_some_and(|b| b.landed());
    // stuck (0 to 1), spinning up (1 to 2), down it comes on two
    let spin = seg(s.b, 1.0, 1.9);
    let lift = if s.b < 1.0 {
        0.0
    } else {
        3.6 * eo(seg(s.b, 1.0, 1.6)) * (1.0 - ei(seg(s.b, 1.72, 2.0)))
    };
    let tug = 0.12 * sin(s.t * 40.0) * s.on(0.4, 0.6) * (1.0 - s.on(0.95, 1.0));
    let me = (at.0 + tug, at.1 - lift);
    let over = s.on(2.0, 2.06);
    if let Some(i) = ball_at(s, at).filter(|_| landed) {
        fx.pose(
            i,
            Pose {
                off: (tug, -lift),
                lift: 0.5 * lift,
                squash: -0.34 * fade(s.since(2.0), 0.3),
                way: PI / 2.0,
                roll: 9.0 * ring(s.since(2.0), 2.0, 1.4),
                ..Pose::REST
            },
        );
    }
    if s.b < 2.0 {
        horns(fx, up(me, MID + 0.5), if s.b < 1.0 { -1.2 * dir } else { 0.0 }, 1.0);
        if s.b < 1.0 {
            board(fx, up((fence + tug, at.1), MID + 0.3), PI / 2.0 + 0.4 * tug, 1.25, 1.0);
        } else {
            // the rotor over its head: a board edge-on as it turns
            let wide = cos(TAU * 3.0 * spin * spin * 1.6).abs().max(0.12);
            board(
                fx,
                up((me.0, me.1 - 1.75), MID + 0.9),
                0.05 * sin(20.0 * spin),
                2.3 * wide,
                1.0,
            );
            fx.ring3(up((me.0, me.1 - 1.75), MID + 0.8), 2.4, 0.07, WHITE, 0.35 * spin);
        }
    } else {
        // the two halves of the board come down after it
        let u = seg(s.b, 2.0, 2.7);
        for d in [-1.0, 1.0] {
            let p = (at.0 + d * (0.7 + 1.9 * u), at.1 - 1.9 - 1.5 * bump(u) + 3.1 * u * u);
            board(fx, up(p, MID + 0.6), d * 2.2 * u, 1.1, 1.0 - ei(s.on(3.2, 3.7)));
        }
        fx.dust(at, 2.0, seg(s.since(2.0), 0.0, 0.6), s.seed);
        horns(
            fx,
            up(at, MID + 0.5),
            0.35 * ring(s.since(2.0), 2.0, 1.2),
            over * (1.0 - ei(s.on(3.2, 3.6))),
        );
    }
}

// ---- LOVE AT FIRST SIGHT

/// What the bull is doing.
#[derive(Clone, Copy)]
struct Bull {
    /// The way it looks: 1 right, -1 left.
    face: f64,
    /// How far through its trot's step it is, turns.
    step: f64,
    /// Its tongue: 0 in, 1 all of it.
    tongue: f64,
    /// Its behind wiggles by so much.
    wiggle: f64,
    /// How flat it is pressed as it sits.
    flat: f64,
}

/// The bull, its middle at `at`, seen from the side: a barrel of a body, a white blaze, horns, a tail.
fn bull(fx: &mut Fx, at: P3, b: Bull, k: f64) {
    if k <= 0.03 {
        return;
    }
    let place =
        Place::facing(at, 0.04 * b.wiggle).scaled(b.face * k * (1.0 + 0.16 * b.flat), k * (1.0 - 0.26 * b.flat));
    let mut t = Tool::new(place);
    let dark = mix(HIDE, INK, 0.35);
    // its tail, its four short legs
    t.taper(
        &smooth(
            &[(-2.2, 0.7), (-2.9, 1.0 + 0.4 * b.wiggle), (-3.0, 0.2), (-3.25, -0.4)],
            4,
        ),
        0.13 * k,
        0.09 * k,
        HIDE,
    );
    t.dot((-3.27, -0.55), 0.26 * k, dark);
    for (i, x) in [-1.7, -1.0, 0.85, 1.5].into_iter().enumerate() {
        let a = 0.42 * sin(TAU * (b.step + 0.25 * i as f64)) * (1.0 - b.flat);
        let foot = (x + 1.1 * a, -2.0 + 0.7 * b.flat);
        t.taper(
            &[(x, -0.7), foot],
            0.42 * k,
            0.32 * k,
            if i % 2 == 0 { dark } else { HIDE },
        );
        t.bar(foot.0 - 0.34, foot.1 - 0.22, foot.0 + 0.34, foot.1 + 0.12, TIP);
    }
    // its body: a high shoulder, a round behind
    t.slab(
        &smooth(
            &[
                (-2.3, 0.2),
                (-2.0, 1.1),
                (-1.0, 1.2),
                (0.3, 1.5),
                (1.3, 1.75),
                (2.1, 1.0),
                (2.0, -0.4),
                (0.8, -1.15),
                (-1.0, -1.15),
                (-2.1, -0.75),
                (-2.3, 0.2),
            ],
            4,
        ),
        HIDE,
    );
    t.oval((-1.35, 0.55), 0.5, 0.26, mix(HIDE, WHITE, 0.16)).flat();
    // its head: horns, ears, a blaze, a muzzle as pink as a peach, a daisy behind the ear
    let head = (2.55, 0.55 - 0.5 * b.tongue);
    horn(&mut t, (head.0 - 0.45, head.1 + 0.62), -1.0, k);
    horn(&mut t, (head.0 + 0.25, head.1 + 0.68), 1.0, k);
    t.oval((head.0 - 0.95, head.1 + 0.3), 0.46, 0.22, dark);
    t.oval(head, 0.92, 0.98, HIDE);
    t.slab(
        &smooth(
            &[
                (head.0 + 0.1, head.1 + 0.9),
                (head.0 + 0.5, head.1 + 0.2),
                (head.0 + 0.55, head.1 - 0.7),
                (head.0 - 0.1, head.1 - 0.5),
                (head.0 - 0.14, head.1 + 0.3),
                (head.0 + 0.1, head.1 + 0.9),
            ],
            3,
        ),
        HORN,
    )
    .flat();
    t.oval((head.0 + 0.42, head.1 - 0.6), 0.66, 0.48, MUZZLE);
    for d in [-0.2, 0.26] {
        t.oval((head.0 + 0.42 + d, head.1 - 0.5), 0.09, 0.13, TIP).flat();
    }
    t.oval((head.0 + 0.28, head.1 + 0.32), 0.21, 0.27, WHITE).flat();
    t.oval((head.0 + 0.34, head.1 + 0.28), 0.12, 0.17, INK).flat();
    for i in 0..5 {
        let p = polar((head.0 - 0.7, head.1 + 0.72), TAU * f64::from(i) / 5.0, 0.2);
        t.oval(p, 0.15, 0.15, WHITE).flat();
    }
    t.oval((head.0 - 0.7, head.1 + 0.72), 0.12, 0.12, GOLD).flat();
    fx.tool(t);
    if b.tongue > 0.03 {
        // over whoever stands there, from the chin up past the brow
        let mut t = Tool::new(Place {
            at: (at.0, at.1, MID + 0.3),
            ..place
        });
        let q = (head.0 + 0.62, head.1 - 0.86);
        let line = smooth(
            &[
                q,
                (q.0 + 0.95 * b.tongue, q.1 - 0.35),
                (q.0 + 1.35 * b.tongue, q.1 + lerp(-0.3, 1.9, b.tongue)),
            ],
            5,
        );
        t.taper(&line, 0.26 * k, 0.36 * k, hex(0xff7d9c));
        fx.tool(t);
    }
}

/// Where the bull stops, its middle from the ball it loves, on the side `-dir`: nose to nose.
const NOSE: f64 = 4.3;

fn first_sight(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    toreador(fx, s);
    let at = s.blows.first().map(|b| b.at).or(s.aim).unwrap_or(s.to);
    let on = pop(s.on(-3.5, -3.25));
    // it trots in from the side of the page, and stops dead as it sees the horns
    let comes = eio(s.on(-3.4, -1.2));
    let from = if dir > 0.0 { -5.0 } else { s.page.0 + 5.0 };
    let x = lerp(from, at.0 - NOSE * dir, comes);
    let trot = 0.22 * sin(PI * 2.0 * s.b).abs() * (1.0 - s.on(-1.4, -1.2));
    if s.b < 0.5 || !worn_by(s) {
        let lick = if s.b < 0.0 {
            ei(s.on(-0.35, 0.0))
        } else {
            1.0 - ei(s.on(0.2, 0.6))
        };
        let b = Bull {
            face: dir,
            step: 1.4 * s.b,
            tongue: lick,
            wiggle: 0.4 * sin(PI * 2.0 * s.b),
            flat: 0.0,
        };
        bull(fx, up((x, at.1 - 0.75 - trot), LOW + 0.2), b, 1.0 - ei(s.on(3.4, 3.9)));
    }
    if s.b < 0.0 {
        let shy = 0.4 * eo(s.on(-1.2, -0.9));
        if let Some(i) = ball_at(s, at) {
            fx.pose(
                i,
                Pose {
                    off: (shy * dir, 0.0),
                    roll: 9.0 * dir * shy,
                    ..Pose::REST
                },
            );
        }
        horns(
            fx,
            up((at.0 + shy * dir, at.1), MID + 0.5),
            0.1 * sin(PI * 2.0 * s.b),
            on,
        );
        chin_bell(fx, up((at.0 + shy * dir, at.1), MID + 0.5), 0.3 * sin(7.0 * s.b), on);
    }
}

/// The trap is on its ball: the bull stays with it.
fn worn_by(s: &Strike) -> bool {
    s.given.iter().any(|g| g.what == Wear::Left)
}

/// What it leaves on a ball: a bull that has fallen in love with it.
fn worn(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Left || w.level != Some(Level::Lv3) {
        return;
    }
    let dir = if w.side == 0 { 1.0 } else { -1.0 };
    let since = |b: f64| w.age - b * w.beat;
    let sat = w.ended;
    let left = sat.map_or(1.0, |g| 1.0 - ei(seg(g, 0.95, 1.25)));
    // it licks, turns its back, wiggles left and right, and sits down
    let turned = seg(since(1.2), 0.0, 0.3);
    let face = if turned < 0.5 { dir } else { -dir };
    let edge = (2.0 * turned - 1.0).abs().max(0.15);
    let wig = sin(PI * 2.0 * w.age / w.beat) * seg(since(2.0), 0.0, 0.1);
    let lick = if sat.is_none() {
        1.0 - ei(seg(since(0.2), 0.0, 0.25))
    } else {
        0.0
    };
    let near = lerp(NOSE, 3.0, eio(seg(since(1.5), 0.0, 1.2 * w.beat)));
    let (x, y, flat) = match sat {
        None => (w.at.0 - near * dir + 0.3 * wig, w.at.1 - 0.75, 0.0),
        Some(g) => {
            let u = eo(seg(g, 0.0, 0.09));
            (
                lerp(w.at.0 - 3.0 * dir, w.at.0 - 0.7 * dir, u),
                lerp(w.at.1 - 0.75, w.at.1 - 1.5, u),
                fade(g, 0.5) + 0.35 * seg(g, 0.1, 0.4),
            )
        }
    };
    let b = Bull {
        face: face * edge,
        step: 0.0,
        tongue: lick,
        wiggle: wig,
        flat,
    };
    if since(0.5) >= 0.0 || sat.is_some() {
        bull(
            fx,
            up((x, y), if sat.is_some() { MID + 1.2 } else { LOW + 0.2 }),
            b,
            left,
        );
    }
    let press = sat.map_or(0.0, |g| 1.0 - seg(g, 0.95, 1.1));
    let wet = 0.3 * ring(since(0.0), 3.0, 0.7);
    fx.pose(
        w.ball,
        Pose {
            off: (0.0, 0.42 * press),
            squash: -0.45 * press + 0.2 * wet,
            way: PI / 2.0,
            roll: 20.0 * dir * wet,
            ..Pose::REST
        },
    );
    horns(
        fx,
        up((w.at.0, w.at.1 + 0.42 * press), MID + 0.5),
        0.3 * wet,
        1.0 - seg(press, 0.0, 0.2),
    );
    if let Some(g) = sat {
        fx.dust((w.at.0, w.at.1 + 0.9), 2.6, seg(g, 0.0, 0.6), w.seed);
    }
}

// ---- THE ROSE

/// One petal, its root at the heart, `r` long, turned by `a` on the page of `t`.
fn petal(t: &mut Tool, a: f64, r: f64, wide: f64, col: Col) {
    let (c, s) = (cos(a), sin(a));
    let line: Vec<P> = smooth(
        &[
            (0.15, -0.3),
            (0.55, -0.85),
            (0.92, -0.62),
            (1.0, 0.0),
            (0.92, 0.62),
            (0.55, 0.85),
            (0.15, 0.3),
            (0.15, -0.3),
        ],
        3,
    )
    .iter()
    .map(|p| (r * p.0, r * wide * p.1))
    .map(|p| (p.0 * c - p.1 * s, p.0 * s + p.1 * c))
    .collect();
    let inner: Vec<P> = line
        .iter()
        .map(|p| (0.9 * p.0 + 0.02 * r * c, 0.9 * p.1 + 0.02 * r * s))
        .collect();
    t.slab(&line, GOLD);
    t.slab(&inner, col).flat();
}

/// The rose round `at`, `open` from a tight bud (0) to full bloom (1), `size` across its half, turned by `roll`.
fn rose(fx: &mut Fx, at: P3, open: f64, size: f64, roll: f64) {
    if size <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll));
    for (a, b) in [(0.5, 0.9), (3.6, 0.8), (2.3, 0.75)] {
        let r = size * 1.22 * b * open;
        if r > 0.6 {
            let (c, s) = (cos(a), sin(a));
            let leaf: Vec<P> = smooth(&[(0.4, 0.0), (0.7, 0.24), (1.15, 0.0), (0.7, -0.24), (0.4, 0.0)], 4)
                .iter()
                .map(|p| (r * (p.0 * c - p.1 * s), r * (p.0 * s + p.1 * c)))
                .collect();
            t.slab(&leaf, LEAF);
        }
    }
    for (i, n) in [9, 8, 7, 6, 5].into_iter().enumerate() {
        let v = i as f64 / 4.0;
        let r = size * lerp(1.0, 0.36, v) * lerp(0.42 + 0.1 * v, 1.0, open);
        let col = mix(
            WINE,
            if i % 2 == 0 { INK } else { WHITE },
            if i % 2 == 0 { 0.26 - 0.04 * i as f64 } else { 0.1 },
        );
        for j in 0..n {
            petal(
                &mut t,
                TAU * (f64::from(j) + 0.5 * (i % 2) as f64) / f64::from(n) + 0.35 * i as f64,
                r,
                lerp(0.62, 0.72, open),
                col,
            );
        }
    }
    t.dot((0.0, 0.0), 0.3 * size * lerp(0.5, 0.86, open), mix(WINE, INK, 0.45))
        .flat();
    fx.tool(t);
}

fn the_rose(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    fx.no_ring();
    toreador(fx, s);
    let at = s.blows.first().map(|b| b.at).or(s.aim).unwrap_or(s.to);
    const SIZE: f64 = 6.2;
    if s.b < 0.0 {
        // the cape is whirled bigger and bigger, thrown over, and spun up
        let grows = lerp(1.0, 2.6, eio(s.on(-3.8, -2.4)));
        let over = eio(s.on(-2.6, -1.9));
        let spun = s.on(-1.9, -1.1);
        let on = pop(s.on(-3.5, -3.25));
        let shake = 0.07 * sin(s.t * 55.0) * s.on(-0.8, -0.3);
        if spun < 1.0 {
            let p = (
                lerp(s.me.0 + 1.2 * dir, at.0, over),
                lerp(s.me.1 - 1.6, at.1 - 2.6, over) - 3.0 * bump(over),
            );
            cape(
                fx,
                up(p, MID + 1.6),
                0.5 * sin(TAU * s.b) * (1.0 - over) + dir * TAU * 1.5 * spun * spun,
                1.0 - 0.6 * spun,
                0.8 * sin(TAU * s.b),
                grows * (1.0 - ei(spun)),
            );
        }
        if spun > 0.0 {
            rose(
                fx,
                up((at.0 + shake, at.1), MID + 1.2),
                0.0,
                SIZE * 0.62 * eo(spun),
                dir * 5.0 * (1.0 - eo(spun)),
            );
        }
        horns(
            fx,
            up(
                (at.0 + shake, at.1 - 0.35 * s.on(-1.6, -1.2)),
                MID + if spun > 0.0 { 2.0 } else { 0.5 },
            ),
            6.0 * shake,
            on * lerp(1.0, 0.8, spun),
        );
        return;
    }
    let shut = ei(s.on(2.6, 2.95));
    let open = pop(seg(s.now, 0.0, 0.34)) * (1.0 - shut);
    let gone = ei(s.on(3.3, 3.8));
    rose(
        fx,
        up(at, LOW),
        open,
        SIZE * lerp(0.62, 1.0, open) * (1.0 - gone),
        0.12 * (1.0 - open),
    );
    for i in 0..14u64 {
        let u = seg(s.now, 0.05, 1.3 + 0.5 * rnd(s.seed, i));
        if u > 0.0 && u < 1.0 {
            let a = TAU * i as f64 / 14.0 + rnd(s.seed, 30 + i);
            let p = polar(at, a, SIZE * (0.8 + 0.5 * eo(u)));
            let mut t = Tool::new(Place::facing(
                up((p.0, p.1 + 1.4 * u * u), MID + 0.8),
                5.0 * u + i as f64,
            ));
            petal(&mut t, 0.0, 0.62 * (1.0 - ei(u)), 0.7, WINE);
            fx.tool(t);
        }
    }
    let spat = s.on(2.95, 3.6);
    let burst = s.blows.iter().any(|b| b.popped && b.now >= 0.0 && dist(b.at, at) < 0.3);
    if let Some(b) = s.blows.first().filter(|b| b.landed() && !burst) {
        let hop = 3.0 * bump(spat);
        fx.pose(
            b.ball,
            Pose {
                off: (0.0, -hop),
                lift: 0.6 * hop,
                size: 1.0 - 0.3 * bump(s.on(2.6, 3.1)),
                squash: 0.25 * ring(s.now, 3.0, 0.8) - 0.25 * fade(s.since(3.6), 0.3),
                way: PI / 2.0,
                roll: 360.0 * eio(spat),
                ..Pose::REST
            },
        );
        horns(
            fx,
            up((at.0, at.1 - hop), MID + 0.6),
            0.25 * ring(s.now, 2.0, 1.2),
            1.0 - ei(s.on(3.6, 4.0)),
        );
    }
}
