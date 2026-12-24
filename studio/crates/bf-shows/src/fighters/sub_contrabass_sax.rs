//! SUB-CONTRABASS SAX's show ([`Show`]): its four attacks as Bar Fight's page draws them. The biggest saxophone there is:
//! black lacquer, gold keys, and never in a hurry.
//!
//! - Ordinary, 26 Hertz (wave, sticky): one breath in, the longest there is. Its hose sets off over the page like a vacuum
//!   cleaner, crumbs, peanuts and confetti jump into it and run up it as bumps; on the one its mouth is on you. Three ends
//!   by count: it beats you like a carpet, to this side, to that side and back onto your mat, till you sparkle; it has a
//!   cocktail, and that is you, with a slice of lemon, a straw and a paper umbrella; it blows, for once, and you swell to a
//!   balloon with a knot. On your next turn it all comes out again. (New; it was Boxing's lacquer.)
//! - LV2, 13 METRES (beam): somebody wants to measure it. A tape measure as big as a ball shoots out under everything to
//!   the far edge of the page and throws you up; on its way home its hook takes you along, clean across the page. You do not
//!   fit into the case. It squeezes, and squeezes, and you shoot out like a cherry stone, back onto your mat. (New.)
//! - LV3, WORLD RECORD (giant): the tallest saxophone in the world stands up, is given its sash and its rosette, sways,
//!   and falls over like a tree. You sit in its bell like an egg in its cup, till it blows; and as you come down, the
//!   rosette is pinned on you. (Boxing's timber.)
//! - LOW, 164 YEARS (trap): its plan of 1846 falls open beside the enemy, and nothing happens for 164 years: sun and moon
//!   chase each other, the horn gets a part, the enemy gets a white beard down to the paper. Finished at last! Its first
//!   note: dust. A spider has a look. The second note takes the beard clean off, and it suits a neighbour. (Boxing's plan.)

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, SILVER, SMOKE, Show, Strike, Tool, WHITE, Wants, Wear, Worn,
    hex, mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(breath).hit(THWUP),
    // (what the tape brings home is banged on its case, at the shooter's)
    lv2: Act::new(tape)
        .marks(scale)
        .camera(Wants::Shooter((2.2, 0.4), 3.6), 1.0, 3.0),
    // (the tallest horn there is stands up at the shooter's, is honoured, and falls on the enemy's head)
    lv3: Act::new(timber)
        .marks(rosette_left)
        .camera(Wants::Shooter((0.0, -1.6), 2.9), -4.0, 1.0),
    low: Act::new(plan).marks(traced).hit(PFF),
    wears: Some(worn),
};

/// A mouth that sucks itself fast: less star than plop.
const THWUP: Hit = Hit {
    star: 0.75,
    dust: 0.4,
    ..Hit::FULL
};
/// It is a cloud of dust that hits: that is the star.
const PFF: Hit = Hit {
    star: 0.0,
    light: 0.7,
    dust: 0.0,
    ..Hit::FULL
};

/// Its lacquer, the light on it, and its keys.
const LACQUER: Col = hex(0x1e1b26);
const SHEEN: Col = hex(0xc0b6e4);
const GOLD: Col = hex(0xecbe54);
/// The record's ribbon.
const RIBBON: Col = hex(0xd62c34);
/// The plan's paper, and the lines on it.
const PLAN: Col = hex(0x2a4c9c);
const CHALK: Col = hex(0xdfe8ff);
/// All the balls that stand, but `not`: where nothing should lie down.
fn balls(s: &Strike, not: P) -> Vec<P> {
    let all = s.foes.iter().chain(&s.mates).map(|b| b.at);
    all.filter(|&p| dist(p, not) > 0.1).collect()
}

// ---- 26 Hertz: the longest breath in the world

/// How far its mouth is over the page, a share of its way, at these beats: to and fro, like somebody who vacuums on a
/// Saturday morning.
const STROKES: [(f64, f64); 6] = [
    (-3.0, 0.0),
    (-2.0, 0.42),
    (-1.75, 0.31),
    (-1.0, 0.74),
    (-0.72, 0.62),
    (0.0, 1.0),
];
/// The hose and its ribs, its rubber lip; what lies about in a bar.
const HOSE: Col = hex(0x2c2738);
const RIB: Col = hex(0xa79dc4);
const LIP: Col = hex(0xf5ecd6);
const NUT: Col = hex(0xe0a45c);
const LEMON: Col = hex(0xffd93b);
const PITH: Col = hex(0xfffbe0);
/// The paper umbrella on a cocktail.
const PINK: Col = hex(0xff5fa2);
const PAPERS: [Col; 5] = [
    hex(0xf2543d),
    hex(0x3f8df0),
    hex(0xffd23f),
    hex(0x4cc27a),
    hex(0xfaf4e6),
];
/// How long its mouthpiece is.
const PIECE: f64 = 2.4;

/// Where its mouth is on its way at the beat `b`.
fn stroke(b: f64) -> f64 {
    for w in STROKES.windows(2) {
        let ((b0, u0), (b1, u1)) = (w[0], w[1]);
        if b < b1 {
            let v = seg(b, b0, b1);
            return lerp(u0, u1, if b1 >= 0.0 { ei(v) } else { eio(v) });
        }
    }
    1.0
}

/// The hose along `line`, from the shooter to the back of its mouthpiece: black, with pale ribs. Each of `lumps` is
/// something in it: how far it is from the mouth's end, and how thick.
fn hose(fx: &mut Fx, line: &[P], lumps: &[(f64, f64)], h: f64) {
    let long: f64 = line.windows(2).map(|q| dist(q[0], q[1])).sum();
    if long < 0.3 {
        return;
    }
    let thick = |d: f64| {
        let lump = |&(at, k): &(f64, f64)| k * bump(seg(d, at - 0.95, at + 0.95)).max(0.0);
        0.46 + lumps.iter().map(lump).fold(0.0, f64::max)
    };
    let at = |d: f64| bf_picture::page::strike::geom::along_path(line, 1.0 - d / long);
    let n = (long / 0.3).ceil() as usize;
    let pts: Vec<(P, f64)> = (0..=n)
        .rev()
        .map(|i| long * i as f64 / n as f64)
        .map(|d| (at(d).0, thick(d)))
        .collect();
    fx.pipe(h, &pts, HOSE, 0.0);
    for i in 0..(long / 0.44) as usize {
        let d = 0.15 + 0.44 * i as f64;
        let (p, a) = at(d);
        if fx.seen(p, 1.0) {
            let w = 0.86 * thick(d);
            let q = |x: f64| (off(p, a, 0.1 * (1.0 - x * x) - 0.05, x * w), 0.075);
            fx.band(h + 0.001, [q(-1.0), q(-0.4), q(0.4), q(1.0)], RIB, 0.0, false, 1.0);
        }
    }
}

/// Its mouthpiece, the middle of its mouth at `mouth`, looking along `way`: a chrome tube and the wide red head of a vacuum
/// cleaner, bristles along its lip; `gape` how wide it is (1 as it is).
fn head(fx: &mut Fx, mouth: P, h: f64, way: f64, k: f64, gape: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(up(mouth, h), way).scaled(k, k));
    let g = gape;
    for y in [-1.0, 1.0] {
        t.oval((-0.55, 1.28 * y * g), 0.34, 0.24, HOSE);
    }
    t.bar(-2.4, -0.36, -1.1, 0.36, SILVER).metal();
    t.bar(-2.6, -0.54, -2.2, 0.54, GOLD).metal();
    for i in 0..9 {
        let y = (-1.2 + 0.3 * f64::from(i)) * g;
        t.bar(-0.1, y - 0.11, 0.27, y + 0.11, LIP);
    }
    t.slab(
        &[
            (-1.35, -0.5),
            (-0.75, -1.1 * g),
            (-0.3, -1.4 * g),
            (0.02, -1.4 * g),
            (0.02, 1.4 * g),
            (-0.3, 1.4 * g),
            (-0.75, 1.1 * g),
            (-1.35, 0.5),
        ],
        RIBBON,
    );
    t.slab(
        &[(-0.72, 0.3 * g), (-0.5, 0.95 * g), (-0.34, 1.02 * g), (-0.44, 0.3 * g)],
        mix(RIBBON, WHITE, 0.6),
    )
    .flat();
    t.bar(-0.14, -1.42 * g, 0.05, 1.42 * g, HOSE).flat();
    fx.tool(t);
}

/// What lies about: `kind` 0 confetti, 1 a peanut, 2 a slice of lemon.
fn litter(fx: &mut Fx, kind: u8, at: P3, roll: f64, k: f64, i: u64) {
    if k < 0.08 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    match kind {
        0 => {
            t.bar(-0.17, -0.12, 0.17, 0.12, PAPERS[i as usize % 5]).flat();
        }
        1 => {
            t.oval((-0.24, 0.0), 0.27, 0.23, NUT);
            t.oval((0.24, 0.0), 0.3, 0.26, NUT);
            t.rod((-0.3, -0.05), (0.32, -0.05), 0.03, mix(NUT, INK, 0.4)).flat();
        }
        _ => slice(&mut t, (0.0, 0.0), 1.0),
    }
    fx.tool(t);
}

/// A slice of lemon on `t` at `c`, `r` in radius.
fn slice(t: &mut Tool, c: P, r: f64) {
    t.oval(c, r, r, LEMON);
    t.oval(c, 0.84 * r, 0.84 * r, PITH).flat();
    for i in 0..7 {
        let (a, w) = (f64::from(i) * TAU / 7.0, 0.33);
        let q = |a: f64, d: f64| polar(c, a, d * r);
        t.slab(
            &[
                q(a, 0.12),
                q(a - w, 0.62),
                q(a - 0.6 * w, 0.76),
                q(a + 0.6 * w, 0.76),
                q(a + w, 0.62),
            ],
            LEMON,
        )
        .flat();
    }
}

/// It breathes in, over the page and all that lies on it, and has you.
fn breath(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let hit = s.blows.first().filter(|_| shot.on != On::Page);
    let c = hit.map_or(polar(touch, way, 1.0), |b| b.at);
    // (it comes from the shooter, more than from where its shot has wandered)
    let way = turn(
        if dist(touch, c) > 0.3 { angle(touch, c) } else { way },
        angle(s.me, c),
        0.7,
    );
    let touch = polar(c, way, if dist(touch, c) > 0.3 { -dist(touch, c) } else { -1.0 });
    let on_ball = hit.is_some_and(|b| !b.shielded);
    let popped = hit.is_some_and(|b| b.popped);
    let stuck = on_ball && !popped && s.given.iter().any(|g| g.age >= 0.0);
    // what it does with whom it has got: it beats it like a carpet; it has a cocktail; it blows, for once
    let kind = if stuck_here(s, on_ball && !popped) {
        s.nth % 3
    } else {
        0
    };
    // how far its lip is over the ball's rim as it strikes
    let lead = if on_ball { [0.46, -1.0, 0.12][kind] } else { 0.05 };
    let u = stroke(s.b);

    if s.b > -0.3 {
        fx.no_ring();
    }

    // ---- where its mouth is
    let seeks = pop(s.on(-3.85, -3.45));
    let looks = 0.55 * bump(s.on(-3.55, -3.25)) - 0.55 * bump(s.on(-3.25, -2.95));
    let start = polar(s.me, s.way, 0.5 + 1.9 * seeks);
    let (p, a) = shot.at(u);
    let (mut mouth, mut look) = if s.b < -3.0 {
        (start, s.way + looks)
    } else if s.age <= 0.0 {
        let near = s.on(-0.72, 0.0);
        let p = along(start, p, seg(u, 0.0, 0.14));
        let sweep = 0.3 * sin(TAU * 1.0 * s.b) * (1.0 - near);
        let a = turn(turn(s.way, a, seg(u, 0.0, 0.14)), way, near) + sweep;
        (off(p, a, lead * ei(near), 0.0), a)
    } else {
        (off(touch, way, lead, 0.0), way)
    };
    let mut lumps: Vec<(f64, f64)> = Vec::new();
    let mut pull = 0.0;
    // (where what it has got is now, how high, and how flat)
    let mut flung = (c, 0.0, 0.0);
    let coughs = s.on(4.0, 4.4);
    if s.age > 0.0 {
        if stuck {
            // (it has swallowed the wrong way: here it comes)
            let comes = s.on(3.3, 4.0);
            if comes > 0.0 {
                lumps.push((11.0 * (1.0 - comes) - 1.0, 0.52));
            }
            pull = 2.6 * eo(coughs) - 0.25 * bump(s.on(3.45, 3.95));
            match kind {
                0 => (mouth, look, flung) = beaten(s, c, way, 1.0 - lead),
                1 => {
                    // back for a look; out with the straw; and to it with its lips
                    pull += 1.95 * eio(s.on(0.3, 0.8)) - 0.95 * eio(s.on(1.55, 1.95));
                    for sip in SIPS {
                        let v = s.on(sip, sip + 1.1);
                        if v > 0.0 && v < 1.0 {
                            lumps.push((12.0 * v, 0.34));
                        }
                    }
                }
                _ => {
                    // here comes the air, lump after lump; and off it is, plop
                    for puff in PUFFS {
                        let v = s.on(puff - 0.6, puff);
                        if v > 0.0 && v < 1.0 {
                            lumps.push((11.0 * (1.0 - v), 0.42));
                        }
                    }
                    pull += swollen(s) - 1.0 + 1.5 * eo(s.on(3.15, 3.35));
                }
            }
        } else if popped {
            // it looks for more on the bare mat, and then it burps
            let v = s.on(0.25, 1.75);
            let round = polar(c, way + PI + 2.2 * PI * v, 1.1 * bump(v));
            mouth = along(
                off(touch, way, lead - 0.6 * eo(s.on(0.0, 0.3)), 0.0),
                round,
                eio(s.on(0.2, 0.5)),
            );
            look = turn(way, way + 0.7 * sin(TAU * v), 1.0);
            lumps.push((11.0 * (1.0 - s.on(1.5, 2.0)) - 1.0, 0.45));
        }
        // it is hauled in
        let from = if popped { 2.4 } else { 1.0 };
        let home = if stuck { 0.0 } else { eio(s.on(from, from + 1.4)) };
        mouth = off(mouth, way, -pull - 5.0 * home, 0.0);
    }
    let k = if s.b < -3.0 {
        seeks
    } else if s.age > 0.0 && !stuck {
        1.0 - s.on(if popped { 3.2 } else { 1.8 }, if popped { 3.8 } else { 2.4 })
    } else {
        1.0
    };

    // ---- what lies about, and jumps into it
    if s.b < 0.4 {
        let mut n = 0u64;
        for i in 0..15u64 {
            let ui = 0.14 + 0.056 * i as f64;
            let what = match (kind, i) {
                (1, 9) => 2,
                (_, i) if i % 4 == 1 => 1,
                _ => 0,
            };
            // when its mouth is over it
            let mut at = -3.0;
            while at < 0.0 && stroke(at) < ui - 0.02 {
                at += 0.04;
            }
            let (q, a) = shot.at(ui);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let big = what >= 2;
            let lies = off(
                q,
                a,
                0.0,
                if big {
                    0.2
                } else {
                    side * (0.35 + 1.1 * rnd(s.seed, 20 + i))
                },
            );
            let falls = ei(seg(s.b, -4.0 + 0.03 * i as f64, -3.65 + 0.03 * i as f64));
            let eaten = seg(s.b, at - 0.3, at);
            if falls <= 0.0 || eaten >= 1.0 {
                if eaten >= 1.0 {
                    let gone = 13.0 * (s.b - at);
                    if gone < 12.0 && !big {
                        lumps.push((gone, 0.13 + 0.1 * f64::from(u8::from(what == 1))));
                    }
                }
                continue;
            }
            n += 1;
            let p = along(lies, mouth, ei(eaten));
            // (it trembles before it goes)
            let shake = 0.05 * sin(s.t * 70.0 + i as f64) * seg(s.b, at - 0.7, at - 0.3);
            litter(
                fx,
                what,
                up((p.0 + shake, p.1), 0.12 + 6.0 * (1.0 - falls) + 1.6 * eaten),
                rnd(s.seed, 40 + i) * TAU + 7.0 * eaten,
                (if big { 1.05 } else { 1.3 }) * (1.0 - 0.5 * ei(eaten)),
                s.seed + n,
            );
        }
    }
    // the clean lane it leaves
    let dries = 1.0 - s.on(2.6, 4.0);
    if u > 0.03 && dries > 0.0 {
        let lane: Vec<P> = (0..=24).map(|i| shot.at(u * f64::from(i) / 24.0).0).collect();
        fx.paper().stroke(&lane, 2.5, 2.5, hex(0xfff2d8), 0.5 * dries);
    }

    // ---- the hose, the mouthpiece and the draught
    let back = off(mouth, look, -PIECE * k, 0.0);
    let from = polar(s.me, s.way, 0.4);
    let far = dist(from, back);
    // it lies in one long S, and never quite still
    let (p1, p2) = (
        off(from, s.way, 0.4 * far, 0.0),
        off(back, look, -(0.45 * far).max(1.2), 0.0),
    );
    let slack = 0.95 * seg(far, 2.0, 8.0);
    let mut line: Vec<P> = (0..=44)
        .map(|i| f64::from(i) / 44.0)
        .map(|v| {
            let (a, b) = (along(from, p1, v), along(p1, p2, v));
            let (c, d) = (along(a, b, v), along(b, along(p2, back, v), v));
            let snake = slack * sin(TAU * 1.5 * v + 0.8 * sin(1.7 * s.t)) * bump(v);
            off(along(c, d, v), angle(from, back), 0.0, snake)
        })
        .collect();
    // a shudder that runs down it
    let shudder = |b0: f64| {
        let v = s.on(b0, b0 + 0.6);
        if v > 0.0 && v < 1.0 { Some(v) } else { None }
    };
    if stuck && kind == 1 {
        let n = line.len() as f64;
        if let Some(v) = [2.0, 3.0].into_iter().find_map(shudder) {
            let was = line.clone();
            for (i, p) in line.iter_mut().enumerate().skip(1) {
                let x = (n - i as f64) / 12.0;
                let a = angle(was[i - 1], was[i]);
                *p = off(
                    *p,
                    a,
                    0.0,
                    0.32 * sin(9.0 * x - 40.0 * v) * bump(seg(x, 3.0 * v - 1.0, 3.0 * v + 0.6)),
                );
            }
        }
    }
    if k > 0.05 {
        hose(fx, &line, &lumps, MID + 0.35);
    }
    let gulp = 0.12 * ring(s.age, 5.0, 0.35) + 0.3 * bump(s.on(3.85, 4.3));
    let h = MID + 0.55;
    if on_ball && kind == 1 && (s.b > -1.1) {
        cocktail(fx, s, c, mouth, look, h);
    }
    let h = h + 0.8 * flung.1;
    head(fx, mouth, h, look, k, 1.0 + gulp);
    let draws = if s.b < 0.0 {
        s.on(-3.9, -3.2)
    } else if popped {
        1.0 - s.on(1.6, 1.8)
    } else {
        0.0
    };
    for i in 0..8u64 {
        let v = (1.9 * (s.b + 4.0) + rnd(s.seed, 90 + i)).fract();
        let a = look + 0.17 * (i as f64 - 3.5);
        let q = |d: f64| polar(off(mouth, look, -0.6, 0.0), a, 0.9 + 3.2 * (1.0 - v) + d);
        let line = [(q(0.0), 0.05), (q(0.6), 0.04), (q(1.5), 0.012)];
        fx.band(h - 0.1, line, WHITE, 0.0, false, 0.85 * draws * bump(v));
    }

    // ---- those who take part: the shooter breathes in, and in, and in
    let air = eo(s.on(-4.0, 0.0)) + 0.35 * s.on(0.0, 3.3);
    fx.pose(
        s.who,
        Pose {
            size: 1.0 + 0.2 * air * (1.0 - coughs) - 0.05 * bump(coughs),
            squash: -0.06 * sin(TAU * s.b) * seg(s.b, -4.0, -3.5) + 0.3 * ring(s.since(4.0), 4.0, 0.4),
            way: s.way,
            off: (0.03 * sin(s.t * 60.0), 0.03 * sin(s.t * 71.0)),
            ..Pose::REST
        },
    );
    if popped {
        shards(fx, s, c, mouth);
        return;
    }
    let Some(b) = hit.filter(|b| b.landed() && stuck) else {
        if let Some(b) = hit.filter(|b| b.age < 0.0 && !b.shielded) {
            // (it feels the draught)
            let k = s.on(-1.1, -0.1);
            fx.pose(
                b.ball,
                Pose {
                    off: polar((0.05 * sin(s.t * 66.0) * k, 0.0), way, -0.3 * ei(k)),
                    squash: 0.16 * ei(k),
                    way,
                    ..Pose::REST
                },
            );
        }
        return;
    };
    let pose = match kind {
        0 => {
            let (at, high, flat) = flung;
            Pose {
                off: (at.0 - c.0, at.1 - c.1),
                lift: high,
                squash: if s.b < 0.3 {
                    0.24 + 0.26 * ring(s.age, 5.0, 0.4)
                } else {
                    0.2 * high.min(1.0) - 0.42 * flat
                },
                way: if flat > 0.05 { PI / 2.0 } else { way },
                roll: 57.3 * (look - way),
                ..Pose::REST
            }
        }
        1 => {
            // sour! And with every sip there is less of it
            let sour = fade(s.age, 0.42) + SIPS.iter().map(|&k| fade(s.since(k), 0.3)).sum::<f64>();
            Pose {
                off: (0.1 * sour * sin(s.t * 75.0), 0.0),
                size: 1.0 - 0.13 * sour,
                squash: -0.14 * sour,
                way: way + PI / 2.0,
                ..Pose::REST
            }
        }
        _ => {
            // a pump on every beat: it swells, and swells, and trembles
            let k = swollen(s);
            Pose {
                size: k,
                squash: 0.3 * ring(s.age, 5.0, 0.4)
                    + PUFFS.iter().map(|&p| 0.13 * ring(s.since(p), 3.0, 0.4)).sum::<f64>(),
                way,
                off: (0.05 * (k - 1.0) * sin(s.t * 70.0), 0.0),
                lift: 0.9 * (k - 1.0),
                white: 0.16 * (k - 1.0),
                ..Pose::REST
            }
        }
    };
    if s.b < 4.0 {
        fx.pose(b.ball, pose);
    }
    if kind == 0 {
        for (i, at) in posts(s, c, way).into_iter().enumerate().skip(1) {
            let on = off(at, way, 0.0, 0.0);
            thud(
                fx,
                on,
                if i < 3 { 2.0 } else { 1.6 },
                s.since(i as f64),
                s.seed + 50 + i as u64,
            );
            // (and out of it comes all that was in it)
            for (j, col) in [hex(0xff5a9c), hex(0x4cc2ff), hex(0xffdc4a)].into_iter().enumerate() {
                let seed = s.seed + 80 + (10 * i + j) as u64;
                fx.scraps(up(on, MID + 0.6), s.since(i as f64), 0.9, 5, 9.0, col, seed);
            }
        }
        // and now it is clean: it sparkles
        for (i, (x, y)) in [(-0.45, -0.6), (0.65, -0.1), (-0.2, 0.55)].into_iter().enumerate() {
            let b0 = 3.12 + 0.17 * i as f64;
            let u = s.on(b0, b0 + 0.5);
            if u > 0.0 && u < 1.0 {
                let r = 0.85 * bump(u);
                let star: Vec<P> = (0..8)
                    .map(|j| {
                        polar(
                            (0.0, 0.0),
                            f64::from(j) * PI / 4.0,
                            if j % 2 == 0 { r } else { 0.24 * r },
                        )
                    })
                    .collect();
                let mut t = Tool::new(Place::facing(up((c.0 + x, c.1 + y), MID + 1.1), 0.6 * u));
                t.slab(&star, WHITE);
                fx.tool(t);
            }
        }
    }
    if kind == 2 {
        // its knot and its string, once the hose has let go
        let on = eo(s.on(3.15, 3.3)) * f64::from(s.b < 4.0);
        if on > 0.05 {
            let r = swollen(s);
            let at = polar(c, way, -r - 0.12);
            let mut t = Tool::new(Place::along(up(at, MID + 1.3), way + PI).scaled(on, on));
            t.slab(&[(-0.2, 0.0), (0.34, 0.34), (0.34, -0.34)], mix(b.glass, WHITE, 0.25));
            t.taper(&[(0.3, 0.0), (0.8, 0.25), (1.3, -0.15), (1.8, 0.1)], 0.07, 0.06, WHITE);
            fx.tool(t);
        }
    }
}

/// Whether what it has got stays with it: only then is there a joke for it.
fn stuck_here(s: &Strike, whole: bool) -> bool {
    whole && !s.given.is_empty()
}

/// When it sips at its cocktail, and when it blows.
const SIPS: [f64; 3] = [2.0, 2.5, 3.0];
const PUFFS: [f64; 5] = [1.0, 1.5, 2.0, 2.5, 3.0];

/// How big the ball is that it has blown up.
fn swollen(s: &Strike) -> f64 {
    1.0 + PUFFS.iter().map(|&p| 0.2 * eo(s.on(p - 0.04, p + 0.25))).sum::<f64>()
}

/// Where it beats what it has on its mouth on the page: on its mat at the hit, to this side on 1, to that side on 2, and
/// home on 3. Where another ball lies near it does not swing as wide.
fn posts(s: &Strike, c: P, way: f64) -> [P; 4] {
    let others = balls(s, c);
    let side = |across: f64| {
        let far = off(c, way, -0.8, 2.5 * across);
        if others.iter().any(|&q| dist(q, far) < 2.3) {
            off(c, way, -1.7, 1.5 * across)
        } else {
            far
        }
    };
    // (the first blow goes down the screen: the number stands above)
    let first = if cos(way) >= 0.0 { 1.0 } else { -1.0 };
    [c, side(first), side(-first), c]
}

/// It has it on its mouth and beats it like a carpet: where its mouth is, which way it looks, and where the ball is
/// (`reach` before the mouth), how high, and how flat.
fn beaten(s: &Strike, c: P, way: f64, reach: f64) -> (P, f64, (P, f64, f64)) {
    let at = posts(s, c, way);
    let leans = |p: P| 0.24 * ((p.1 - c.1) * cos(way) - (p.0 - c.0) * sin(way));
    let i = (s.b.floor().max(0.0) as usize).min(2);
    let u = s.on(i as f64 + 0.36, i as f64 + 1.0);
    let (p, q) = (at[i], at[i + 1]);
    let ball = along(p, q, ei(u).min(1.0));
    let look = way + lerp(leans(p), leans(q), eio(u));
    let flat = if s.b < 1.0 {
        0.0
    } else {
        fade(s.since(s.b.floor()), 0.3)
    };
    (polar(ball, look, -reach), look, (ball, 2.0 * bump(u), flat))
}

/// It has ordered a cocktail, and that is you: the slice of lemon squirts, flips over the ball and sits on its far rim; out
/// of its mouth comes a straw; a paper umbrella opens; and then it sips.
fn cocktail(fx: &mut Fx, s: &Strike, c: P, mouth: P, way: f64, h: f64) {
    let dir = s.dir();
    // the slice
    let flips = s.on(0.3, 0.8);
    let rim = polar(c, if dir > 0.0 { 0.75 } else { PI - 0.75 }, 1.42);
    let p = along(polar(c, way, -1.7), rim, eio(flips));
    let p = if s.b < 0.0 { off(mouth, way, 0.3, 0.0) } else { p };
    let squeezed = 0.2 * fade(s.age, 0.35);
    let k = lerp(1.0, 0.78, flips) * (1.0 + 0.14 * ring(s.since(0.8), 4.0, 0.3));
    let lies = if flips > 0.0 {
        up(p, h + 0.25 + 2.2 * bump(flips))
    } else {
        up(p, h - 0.02)
    };
    let mut t =
        Tool::new(Place::facing(lies, 5.0 * flips * dir).scaled(k * (1.0 - squeezed), k * (1.0 + 0.5 * squeezed)));
    slice(&mut t, (0.0, 0.0), 1.05);
    fx.tool(t);
    let touch = polar(c, way, -1.0);
    fx.splash(up(touch, MID + 0.8), None, s.now, 0.7, 16, 8.5, LEMON, s.seed + 11);
    // the straw: out of its mouth, into the ball, plop
    let shoots = s.on(0.85, 1.0);
    if shoots > 0.0 {
        let long = 2.9;
        let inner = lerp(-3.6, 0.1, ei(shoots));
        let rocks = 0.12 * ring(s.since(1.0), 4.0, 0.4);
        let mut t = Tool::new(Place::along(up(polar(c, way, inner), h - 0.05), way + rocks));
        let w = 0.21;
        t.bar(-long, -w, 0.0, w, WHITE);
        let mut x = -long + 0.1;
        while x < -0.3 {
            t.slab(&[(x, -w), (x + 0.26, -w), (x + 0.46, w), (x + 0.2, w)], RIBBON)
                .flat();
            x += 0.56;
        }
        fx.tool(t);
        let age = s.since(1.0);
        fx.splash(
            up(polar(c, way, 0.1), MID + 0.8),
            None,
            age,
            0.45,
            8,
            5.5,
            WHITE,
            s.seed + 12,
        );
    }
    // the umbrella
    let opens = pop(s.on(1.5, 1.72));
    if opens > 0.02 {
        let hub = (c.0 - 0.95 * dir, c.1 - 1.62);
        let mut t = Tool::new(Place::facing(up(hub, h + 0.35), -0.5 * dir));
        t.rod((0.0, 0.1), (0.0, -1.5), 0.075, NUT);
        let turns = 0.35 * s.since(1.5);
        let edge = |i: i32, r: f64| {
            let a = f64::from(i) * TAU / 16.0 + turns;
            (1.2 * r * opens * cos(a), 0.82 * r * opens * sin(a))
        };
        for i in 0..8 {
            let col = if i % 2 == 0 { PINK } else { PITH };
            let q = [
                (0.0, 0.16),
                edge(2 * i, 1.0),
                edge(2 * i + 1, 0.86),
                edge(2 * i + 2, 1.0),
            ];
            t.slab(&q, col);
        }
        t.dot((0.0, 0.18), 0.13, GOLD).flat();
        fx.tool(t);
    }
}

/// The ball is gone: the hose eats its glass, one piece after another; and then it burps.
fn shards(fx: &mut Fx, s: &Strike, c: P, mouth: P) {
    for i in 0..5u64 {
        let b0 = 0.55 + 0.25 * i as f64;
        let eaten = seg(s.b, b0 - 0.22, b0);
        let out = eo(seg(s.age, 0.0, 0.25));
        if eaten >= 1.0 {
            fx.star(up(mouth, MID + 1.0), 0.6, WHITE, s.since(b0), s.seed + 30 + i);
            continue;
        }
        let a = TAU * (i as f64 / 5.0) + 0.6 * rnd2(s.seed, 60 + i);
        let p = along(polar(c, a, 2.1 * out), mouth, ei(eaten));
        let r = 0.5 * (1.0 - 0.4 * eaten);
        let mut t = Tool::new(Place::facing(up(p, 0.2 + 1.8 * eaten), a + 6.0 * eaten));
        t.slab(
            &[(-0.8 * r, -0.6 * r), (0.9 * r, -0.4 * r), (0.2 * r, 1.0 * r)],
            hex(0xf3f0e2),
        );
        fx.tool(t);
    }
    let burp = s.since(2.0);
    for i in 0..3u64 {
        let u = seg(burp, 0.05 * i as f64, 0.6 + 0.05 * i as f64);
        if u <= 0.0 {
            continue;
        }
        fx.puff(
            up(
                (mouth.0 + 0.8 * (i as f64 - 1.0), mouth.1 - 0.6 - 1.4 * eo(u)),
                MID + 1.0,
            ),
            0.8,
            hex(0xd9d3c2),
            u,
            s.seed + 40 + i,
        );
    }
}

/// What its attacks leave on a ball.
fn worn(fx: &mut Fx, w: &Worn) {
    match w.what {
        Wear::Left if w.level.is_some() => waits(fx, w),
        Wear::Left => bursts(fx, w),
        _ => {}
    }
}

/// The breath comes out again where it has a ball in its mouth: all that it has eaten flies about its ears.
fn bursts(fx: &mut Fx, w: &Worn) {
    let Some(gone) = w.ended else { return };
    for (i, col) in PAPERS.into_iter().enumerate() {
        fx.scraps(up(w.at, MID + 1.0), gone, 1.1, 7, 9.5, col, w.seed + i as u64);
    }
    for i in 0..5u64 {
        let a = TAU * (i as f64 + 0.5 * rnd(w.seed, i)) / 5.0;
        let u = seg(gone, 0.0, 0.7);
        if u < 1.0 {
            litter(
                fx,
                1,
                up(polar(w.at, a, 0.8 + 3.4 * eo(u)), MID + 2.0 * bump(u)),
                a + 9.0 * u,
                1.0 - seg(u, 0.8, 1.0),
                i,
            );
        }
        fx.puff(
            up(polar(w.at, a + 0.6, 0.6 + 2.2 * eo(seg(gone, 0.0, 0.6))), MID + 0.6),
            0.9,
            LIP,
            seg(gone, 0.0, 0.65),
            w.seed + 20 + i,
        );
    }
    let fly = seg(gone, 0.0, 0.75);
    fx.pose(
        w.ball,
        Pose {
            lift: 3.0 * bump(fly),
            roll: 720.0 * eio(fly),
            squash: -0.3 * ring(gone - 0.75, 4.0, 0.4),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

// ---- 13 METRES

/// Half the tape's width, and where the case's mouth is: balls from the middle of its ball.
const TAPE: f64 = 0.46;
const MOUTH: f64 = 3.35;
/// When the lock is pressed and the tape comes home; when what its hook has caught bangs on the case; when that has been
/// squeezed enough, and slips out; and when it is back on its mat.
const HOME: f64 = 1.0;
const BONK: f64 = 2.0;
const SLIPS: f64 = 3.0;
const LANDS: f64 = 3.7;

/// How far it is from `p` along `way` to the page's edge.
fn to_edge(s: &Strike, p: P, way: f64) -> f64 {
    let (dx, dy) = (cos(way), sin(way));
    let one = |d: f64, p: f64, page: f64| {
        if d > 1e-6 {
            (page - p) / d
        } else if d < -1e-6 {
            -p / d
        } else {
            99.0
        }
    };
    one(dx, p.0, s.page.0).min(one(dy, p.1, s.page.1)).max(0.0)
}

/// Where the tape comes from and which way it runs to `to`: from the shooter's ball; or from so far round `to` that no mate
/// stands where the case does and what it brings home.
fn lane(s: &Strike, to: P) -> (P, f64) {
    let (far, straight) = (dist(s.me, to), angle(s.me, to));
    if s.blows.iter().any(|b| b.ball != s.blows[0].ball) {
        // (it goes through others too: they stand on the straight way)
        return (s.me, straight);
    }
    for turned in [0.0, 0.2, -0.2, 0.4, -0.4, 0.6, -0.6] {
        let way = straight + turned;
        let from = polar(to, way, -far);
        let case = polar(from, way, MOUTH - 1.35);
        let on_page = |p: f64, page: f64| p > 1.7 && p < page - 1.7;
        let free = s.mates.iter().filter(|b| dist(b.at, s.me) > 0.1).all(|b| {
            let x = (b.at.0 - from.0) * cos(way) + (b.at.1 - from.1) * sin(way);
            dist(b.at, polar(from, way, x.clamp(MOUTH - 2.4, MOUTH + 2.2))) > 2.2
        });
        if free && on_page(case.0, s.page.0) && on_page(case.1, s.page.1) {
            return (from, way);
        }
    }
    (s.me, straight)
}

/// The tape along `line`, from the case to its hook: yellow, with a black tick for every bit of it, counted from the hook.
fn tape_along(fx: &mut Fx, line: &[P], h: f64) {
    let long: f64 = line.windows(2).map(|q| dist(q[0], q[1])).sum();
    if long < 0.08 {
        return;
    }
    fx.band(
        h,
        line.iter().map(|&p| (p, TAPE)).collect::<Vec<_>>(),
        LEMON,
        0.0,
        true,
        1.0,
    );
    let at = |d: f64| bf_picture::page::strike::geom::along_path(line, (d / long).clamp(0.0, 1.0));
    let shine: Vec<(P, f64)> = (0..=24)
        .map(|i| at(long * f64::from(i) / 24.0))
        .map(|(p, a)| (off(p, a, 0.0, -0.3), 0.05))
        .collect();
    fx.band(h + 0.001, shine, PITH, 0.0, false, 1.0);
    let n = (long / 0.36) as u32;
    for i in 1..=n {
        let (p, a) = at(long - 0.36 * f64::from(i));
        let (deep, w) = if i % 4 == 0 { (0.66, 0.085) } else { (0.34, 0.055) };
        let q = |y: f64| (off(p, a, 0.0, y), w);
        fx.band(h + 0.002, [q(0.92 * TAPE), q(0.92 * TAPE - deep)], INK, 0.0, false, 1.0);
    }
    let (p, a) = at(long);
    let mut hook = Tool::new(Place::along(up(p, h + 0.1), a));
    hook.bar(-0.5, -0.62 * TAPE, 0.05, 0.62 * TAPE, SILVER)
        .metal()
        .bar(-0.02, -1.3 * TAPE, 0.22, 1.3 * TAPE, SILVER)
        .metal();
    fx.tool(hook);
}

/// The case, its mouth on the way: bright steel with a red lid and a red lock, `k` its size, `pressed` the lock.
fn case(fx: &mut Fx, at: P3, way: f64, k: f64, pressed: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    t.oval((0.55, 1.86 - 0.16 * pressed), 0.42, 0.34, RIBBON);
    t.slab(
        &[
            (-1.2, -0.35),
            (-0.95, -0.6),
            (1.3, -0.6),
            (1.3, 0.55),
            (1.05, 1.35),
            (0.55, 1.75),
            (-0.7, 1.75),
            (-1.2, 1.3),
        ],
        SILVER,
    )
    .metal();
    t.slab(
        &[
            (-1.0, 1.15),
            (-0.62, 1.55),
            (0.2, 1.55),
            (0.2, 1.45),
            (-0.55, 1.45),
            (-0.9, 1.1),
        ],
        WHITE,
    )
    .flat();
    t.dot((0.0, 0.55), 0.92 * k, INK).flat();
    t.dot((0.0, 0.55), 0.8 * k, RIBBON);
    t.dot((0.0, 0.55), 0.26 * k, LEMON).flat();
    for i in 0..13 {
        // thirteen of them
        let a = TAU * f64::from(i) / 13.0;
        t.dot(polar((0.0, 0.55), a, 0.56), 0.075 * k, PITH).flat();
    }
    t.bar(1.05, -0.66, 1.46, 0.66, LACQUER);
    fx.tool(t);
}

fn tape(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, _) = shot.at(1.0);
    let hit = s.blows.first();
    let to = hit.map_or(touch, |b| b.at);
    let (from, way) = lane(s, to);
    let mouth = polar(from, way, MOUTH);
    let rim = (dist(s.me, touch) - MOUTH).max(0.6);
    let edge = (to_edge(s, from, way) - MOUTH - 0.2).max(rim);
    let met = hit.filter(|b| b.landed());
    let caught = met.filter(|b| !b.popped);
    // zip, zip, it buckles; back; and then
    let comes = s.on(HOME, BONK);
    let out = if s.b < -0.55 {
        let two = 1.5 * eo(s.on(-3.35, -3.15)) + 1.8 * eo(s.on(-2.9, -2.65));
        lerp(two.min(rim - 0.3), 0.45, eio(s.on(-2.0, -1.6)))
    } else if s.age <= 0.0 {
        lerp(0.45, rim, ei(s.on(-0.55, 0.0)))
    } else if s.b < HOME {
        lerp(rim, edge, eo(seg(s.age, 0.0, 0.22)))
    } else if caught.is_some() {
        // home, with the ball before its hook: that does not go in. Hnn! And hnnn!
        let tight = 0.4 * eo(s.on(BONK + 0.25, BONK + 0.4)) + 0.5 * eo(s.on(BONK + 0.6, BONK + 0.8));
        (lerp(edge, 2.05, comes * comes) - tight) * (1.0 - eo(s.on(SLIPS, SLIPS + 0.12)))
    } else {
        edge * (1.0 - comes * comes)
    };
    let sags = 1.5 * (pop(s.on(-2.6, -2.35)) * (1.0 - eo(s.on(-2.0, -1.75))));
    let hums = 0.16 * fade(s.age, 0.7) * sin(s.t * 60.0);
    let whips = 0.8 * bump(s.on(HOME - 0.02, BONK));
    let line: Vec<P> = (0..=28)
        .map(|i| f64::from(i) / 28.0)
        .map(|v| {
            let across = sags * v * v * v
                + hums * sin(PI * v)
                + whips * sin(11.0 * v - 26.0 * s.age) * bump(v)
                + 0.03 * sin(s.t * 80.0) * s.on(-1.6, -1.4) * v;
            off(mouth, way, out * v, across)
        })
        .collect();
    tape_along(fx, &line, LOW + 0.1);
    // the case: clack, down it comes; at the end it is put away
    let falls = ei(s.on(-4.0, -3.75));
    let (bonk, slips) = (s.since(BONK), s.since(SLIPS));
    let strains = if caught.is_some() {
        s.on(BONK + 0.1, SLIPS) * (1.0 - s.on(SLIPS, SLIPS + 0.05))
    } else {
        0.0
    };
    let knock = ring(bonk, 3.0, 0.35);
    let away = ei(s.on(3.1, 3.8));
    let kick = 0.5 * bump(s.on(-0.1, 0.5)) + 0.45 * fade(slips, 0.4);
    let at = off(
        from,
        way,
        MOUTH - 1.35 - 0.6 * knock - kick,
        0.06 * strains * sin(s.t * 90.0),
    );
    let pressed = bump(s.on(HOME - 0.25, HOME + 0.4)).max(s.on(-3.4, -3.3) * (1.0 - s.on(-0.1, 0.2)));
    case(
        fx,
        up(at, LOW + 0.3 + 6.0 * (1.0 - falls)),
        way + 0.2 * knock,
        (1.0 - away) * s.on(-4.0, -3.9) * (1.0 + 0.1 * strains),
        pressed,
    );
    fx.dust(at, 1.8, s.since(-3.75) / 0.5, s.seed);
    fx.star(up(mouth, MID + 1.2), 1.9, SHEEN, bonk, s.seed + 2);
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), way, -0.5 * knock.max(0.0) - kick),
            lift: 0.5 * bump(s.on(-3.75, -3.4)),
            ..Pose::REST
        },
    );
    if s.age > 0.0 {
        // its hook bites into the page's edge
        let end = polar(mouth, way, edge);
        fx.scraps(up(end, LOW + 0.5), s.age - 0.2, 0.7, 7, 6.0, hex(0xfaf1da), s.seed + 3);
        fx.dust(end, 1.4, (s.age - 0.2) / 0.5, s.seed + 4);
    }
    let Some(b) = met.filter(|_| s.age > 0.0) else { return };
    let d = dist(from, b.at) - MOUTH;
    if b.popped {
        swept(fx, s, (mouth, way, d), out);
        return;
    }
    // up, and down on the tape; the hook takes it from behind, and home it goes; it is squeezed on the case, slips out like
    // a cherry stone, and flies back
    let grip = 1.02_f64.min((edge - d).max(0.4));
    let tight = s.on(BONK - 0.1, BONK);
    let rides = d.min(lerp(out - grip, 0.5 * out, tight));
    let fly = s.on(SLIPS, LANDS);
    let x = if s.b < SLIPS {
        rides
    } else {
        lerp(0.6, d, 1.0 - (1.0 - fly) * (1.0 - 0.35 * fly))
    };
    let drawn = s.on(HOME, BONK) * (1.0 - tight);
    let flat = if s.b > BONK && s.b < SLIPS {
        1.0 - out / 2.05
    } else {
        0.0
    };
    let hop = bump(s.on(0.05, 0.85));
    let ends = s.since(LANDS);
    fx.pose(
        b.ball,
        Pose {
            lift: 2.6 * hop + 0.35 * s.on(HOME, HOME + 0.1) * (1.0 - s.on(SLIPS, LANDS)) + 4.2 * bump(fly),
            squash: if s.b < HOME {
                -0.35 * ring(s.age, 3.0, 0.35) - 0.25 * ring(s.since(0.85), 4.0, 0.4)
            } else {
                -0.16 * drawn - 1.05 * flat - 0.3 * fade(bonk, 0.2) + 0.45 * fade(slips, 0.3)
                    - 0.3 * ring(ends, 3.5, 0.4)
            },
            way: if s.b < 0.8 || (s.b > HOME && s.b < LANDS) {
                way
            } else {
                PI / 2.0
            },
            roll: 720.0 * fly * s.dir() + hums * 40.0 + 9.0 * strains * sin(s.t * 80.0),
            off: polar((0.0, 0.0), way, x - d),
            white: 0.5 * fade(bonk, 0.12),
            ..Pose::REST
        },
    );
    if s.b > HOME {
        // it leaves a trail
        for i in 0..5u64 {
            let v = 0.45 + 0.13 * i as f64;
            let p = polar(mouth, way, d.min(lerp(edge, 2.05, v * v) - 1.0));
            fx.dust(p, 0.9, (s.b - lerp(HOME, BONK, v)) / 0.5, s.seed + 20 + i);
        }
        fx.star(up(polar(mouth, way, 0.4), MID + 1.4), 1.2, WHITE, slips, s.seed + 5);
        fx.dust(b.at, 1.5, ends / 0.5, s.seed + 6);
    }
}

/// The ball is gone: its hook brings the glass home like a broom, and the case swallows it, and has to cough.
fn swept(fx: &mut Fx, s: &Strike, (mouth, way, d): (P, f64, f64), out: f64) {
    if s.b < BONK {
        let flies = eo(seg(s.age, 0.0, 0.3));
        for i in 0..7u64 {
            let a = TAU * (i as f64 + 0.4 * rnd2(s.seed, 60 + i)) / 7.0;
            let (x, y) = polar((0.0, 0.0), a, 1.5 * flies);
            let x = (d + x).min(out - 0.35 - 0.12 * i as f64).max(0.0);
            let near = 1.0 - seg(out, 1.0, 4.0);
            let (x, y) = (x, 0.55 * y * (1.0 - 0.5 * near));
            let r = 0.42 + 0.12 * rnd(s.seed, 70 + i);
            let mut t = Tool::new(Place::facing(
                up(off(mouth, way, x, y), 0.35),
                a + 3.0 * flies + 0.6 * x,
            ));
            t.slab(
                &[(-0.8 * r, -0.6 * r), (0.9 * r, -0.4 * r), (0.2 * r, 1.0 * r)],
                hex(0xf3f0e2),
            );
            fx.tool(t);
        }
    }
    let coughs = s.since(BONK + 0.5);
    for i in 0..4u64 {
        let u = seg(coughs, 0.04 * i as f64, 0.7 + 0.04 * i as f64);
        if u > 0.0 {
            let p = polar(mouth, way + 0.5 * (i as f64 - 1.5), 0.4 + 2.0 * eo(u));
            fx.puff(up(p, MID + 0.6), 0.9, hex(0xe9e2cf), u, s.seed + 50 + i);
        }
    }
}

/// What it leaves: a scale printed over the page, a long tick for each of its thirteen metres.
fn scale(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let to = s.blows.first().map_or(shot.at(1.0).0, |b| b.at);
    let (from, way) = lane(s, to);
    let k = s.on(HOME, HOME + 0.5);
    if k <= 0.0 {
        return;
    }
    let edge = to_edge(s, from, way);
    let mut pen = fx.paper();
    for y in [-TAPE, TAPE] {
        pen.line(
            off(from, way, MOUTH, y),
            off(from, way, edge, y),
            0.07,
            LACQUER,
            0.55 * k,
        );
    }
    let n = ((edge - MOUTH) / 0.47) as u32;
    for i in 0..n {
        let x = MOUTH + 0.47 * f64::from(i);
        let deep = if i % 3 == 0 { 0.62 } else { 0.3 };
        pen.line(
            off(from, way, x, TAPE),
            off(from, way, x, TAPE - deep),
            0.07,
            LACQUER,
            0.55 * k,
        );
    }
}

// ---- WORLD RECORD

/// How long the horn is as it is drawn, from its foot to the middle of its bell: balls.
const HORN: f64 = 11.0;
/// How long it looks when it stands: seen from so high up.
const STANDS: f64 = 0.62;
/// When it begins to fall, and when it blows.
const FALLS: f64 = -0.95;
const BLOWS: f64 = 1.5;

/// The horn along `ang` from its foot at `at`, `long` to the middle of its bell, `k` across; `dressed` its sash and
/// `honoured` its rosette, 0 to 1.
fn horn(fx: &mut Fx, at: P3, ang: f64, long: f64, k: f64, dressed: f64, honoured: f64) {
    if long < 0.2 {
        return;
    }
    let mut t = Tool::new(Place::along(at, ang).scaled(long / HORN, k));
    let r = |x: f64| x * k;
    // its neck and mouthpiece, over the top and down again
    t.taper(
        &[(9.3, 0.78), (10.2, 1.25), (10.5, 2.2), (9.9, 2.8)],
        r(0.26),
        r(0.17),
        GOLD,
    )
    .metal();
    t.rod((9.9, 2.8), (9.3, 3.1), r(0.2), INK);
    // the body, and the tube that comes back up from the bow
    t.oval((0.7, 0.0), 0.95, 1.42, LACQUER);
    t.slab(&[(0.7, 0.16), (9.5, 0.46), (9.5, 1.06), (0.7, 1.42)], LACQUER);
    t.slab(&[(0.9, 1.22), (9.3, 0.94), (9.3, 0.86), (0.9, 1.06)], SHEEN)
        .flat();
    t.slab(
        &[
            (0.7, -0.14),
            (6.4, -0.06),
            (8.4, 0.28),
            (9.7, 0.85),
            (10.5, 1.6),
            (10.5, -1.6),
            (9.7, -1.35),
            (8.4, -1.38),
            (6.4, -1.42),
            (0.7, -1.42),
        ],
        LACQUER,
    );
    t.slab(
        &[
            (0.9, -0.36),
            (6.4, -0.3),
            (8.8, 0.1),
            (8.8, -0.02),
            (6.4, -0.46),
            (0.9, -0.54),
        ],
        SHEEN,
    )
    .flat();
    // its rings, rods and keys
    for x in [1.5, 4.2, 6.9] {
        t.bar(x, 0.1, x + 0.3, 1.42 - 0.04 * x, GOLD).metal();
        t.bar(x, -1.46, x + 0.3, -0.08, GOLD).metal();
    }
    t.rod((1.8, 0.02), (8.6, 0.24), r(0.08), GOLD).metal();
    for (x, y, d) in [
        (2.5, 0.72, 0.42),
        (3.5, 0.72, 0.42),
        (5.6, 0.7, 0.38),
        (6.4, 0.7, 0.34),
        (7.9, 0.7, 0.3),
        (2.9, -0.8, 0.48),
        (7.7, -0.6, 0.46),
    ] {
        t.dot((x, y), r(d), GOLD).metal();
        t.dot((x, y), r(0.45 * d), mix(GOLD, INK, 0.45)).flat();
    }
    // the bell: a gold rim round the dark
    t.oval((HORN, 0.0), 1.72, 1.9, GOLD).metal();
    t.oval((HORN, 0.0), 1.42, 1.58, mix(LACQUER, INK, 0.5));
    if dressed > 0.02 {
        // the sash comes down over it
        let x = 4.75 + 3.0 * (1.0 - dressed);
        t.slab(
            &[(x - 0.55, 1.5), (x + 0.35, 1.5), (x + 1.25, -1.55), (x + 0.35, -1.55)],
            RIBBON,
        );
        t.slab(
            &[(x - 0.45, 1.5), (x - 0.33, 1.5), (x + 0.57, -1.55), (x + 0.45, -1.55)],
            GOLD,
        )
        .flat();
        t.slab(
            &[(x + 0.13, 1.5), (x + 0.25, 1.5), (x + 1.15, -1.55), (x + 1.03, -1.55)],
            GOLD,
        )
        .flat();
    }
    fx.tool(t);
    if honoured > 0.02 {
        let p = off((at.0, at.1), ang, 5.2 * long / HORN, 0.0);
        rosette(fx, up(p, at.2 + 0.4), 0.0, honoured * k, 1.0);
    }
}

/// The record's rosette: pleated red, a cream heart, two tails; `flat` how much of it one sees (1 its face, 0 its edge).
fn rosette(fx: &mut Fx, at: P3, roll: f64, k: f64, flat: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k * flat.max(0.12), k));
    for x in [-1.0, 1.0] {
        t.slab(
            &[
                (0.1 * x, -0.4),
                (0.62 * x, -0.4),
                (0.9 * x, -1.9),
                (0.6 * x, -1.65),
                (0.3 * x, -1.9),
            ],
            mix(RIBBON, INK, 0.18),
        );
    }
    let pleats: Vec<P> = (0..32)
        .map(|i| {
            polar(
                (0.0, 0.0),
                f64::from(i) * TAU / 32.0,
                if i % 2 == 0 { 1.02 } else { 0.86 },
            )
        })
        .collect();
    t.slab(&pleats, RIBBON);
    t.oval((0.0, 0.0), 0.6, 0.6, hex(0xf6ead0));
    t.oval((0.0, 0.0), 0.36, 0.36, GOLD).metal();
    fx.tool(t);
}

/// Where the rosette rolls to when it has come off: beside the horn, clear of all balls.
fn rolls_to(s: &Strike, c: P) -> (P, P) {
    let way = angle(s.me, c);
    let from = along(s.me, c, 0.5);
    let taken = balls(s, (-9.0, -9.0));
    let all = [
        (-1.0, 2.9),
        (1.0, 2.9),
        (0.8, -2.9),
        (-1.2, -2.9),
        (2.4, 3.2),
        (-2.6, -3.2),
    ];
    let room = |p: P| {
        let near = taken.iter().map(|&q| dist(p, q)).fold(9.0, f64::min);
        near.min(p.0).min(p.1).min(s.page.0 - p.0).min(s.page.1 - p.1)
    };
    let best = all
        .iter()
        .map(|&(x, y)| off(from, way, x, y))
        .fold((from, -9.0), |a, p| if room(p) > a.1 + 0.3 { (p, room(p)) } else { a });
    (from, best.0)
}

/// How far it falls: onto the ball it hits; and stopped by a note as far as it is long, short of whom it was meant for.
fn falls_far(s: &Strike, hits: bool, c: P) -> f64 {
    let far = dist(s.me, c);
    let aim = s.aim.map_or(HORN, |a| dist(s.me, a) - 2.8);
    if hits { far } else { far.max(aim.min(8.5)) }
}

fn timber(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, _) = shot.at(1.0);
    let hit = s.blows.first();
    let c = match (hit, shot.on) {
        (Some(b), On::Ball) => b.at,
        _ => touch,
    };
    let way = angle(s.me, c);
    let far = falls_far(s, hit.is_some(), c);
    let c = polar(s.me, way, far);
    let up_way = -PI / 2.0;
    // which way it goes over, so that it can lean the other way first
    let side = if sin(way - up_way) >= 0.0 { 1.0 } else { -1.0 };
    let sway = |b: f64| side * -0.2 * seg(b, -2.6, -1.2) * sin(PI * (b + 2.6) / 0.55);
    let rise = pop(s.on(-4.0, -3.45));
    let (ang, long) = if s.age < 0.0 {
        let u = s.on(FALLS, 0.0);
        let u = u * u * lerp(u, 1.0, 0.25);
        let lean = up_way + sway(s.b.min(FALLS));
        (turn(lean, way, u), far * lerp(STANDS * rise, 1.0, u))
    } else {
        // it lies; it hops once; it is hauled home by the foot
        let hop = 0.045 * bump(seg(s.age, 0.02, 0.3)) + 0.02 * ring(s.since(BLOWS), 6.0, 0.4).abs();
        (way - side * hop, far * (1.0 - ei(s.on(3.0, 3.8))))
    };
    let on = if s.age < 0.0 { pop(s.on(-2.75, -2.5)) } else { 0.0 };
    // (seen from above it is as wide as it is near)
    let k = lerp(1.12, 0.98, if s.age < 0.0 { s.on(FALLS, 0.0) } else { 1.0 }) * (1.0 - 0.7 * s.on(3.2, 3.8));
    let blown = 1.0 + 0.1 * bump(s.on(BLOWS - 0.4, BLOWS)) + 0.08 * ring(s.since(BLOWS), 5.0, 0.4);
    let foot = polar(s.me, ang, 0.2);
    horn(
        fx,
        up(foot, LOW),
        ang,
        (long - 0.2).max(0.0),
        k * blown,
        eo(s.on(-3.3, -3.05)),
        on,
    );
    fx.pose(
        s.who,
        Pose {
            squash: -0.25 * ring(s.since(-3.6), 3.0, 0.5) - 0.2 * ring(s.age, 4.0, 0.4),
            way: PI / 2.0,
            off: (0.18 * sway(s.b.min(FALLS)) * 5.0 * (1.0 - s.on(FALLS, 0.0)), 0.0),
            ..Pose::REST
        },
    );
    if s.age < 0.0 {
        // creak, creak
        for i in 0..3 {
            let u = seg(s.since(-2.33 + 0.55 * f64::from(i)), 0.0, 0.3);
            if u > 0.0 && u < 1.0 {
                let x = if i % 2 == 0 { -side } else { side };
                for j in 0..3 {
                    let a = PI / 2.0 - x * (PI / 2.0 + 0.35 * f64::from(j - 1));
                    let q = |r: f64| off(polar(s.me, up_way, 1.6), a, r + 0.6 * eo(u), 0.0);
                    fx.band(
                        MID + 2.0,
                        [(q(1.9), 0.12 * (1.0 - u) + 0.03), (q(2.6), 0.04)],
                        WHITE,
                        0.4,
                        true,
                        1.0,
                    );
                }
            }
        }
        if s.b > FALLS {
            let tip = polar(foot, ang, long);
            fx.streaks(
                up(tip, LOW + 0.2),
                ang - side * PI / 2.0,
                3.0 * s.on(FALLS, 0.0),
                2.4,
                SHEEN,
                0.5 * s.on(-0.6, 0.0),
            );
        }
        return;
    }
    // timber: dust all along it
    for i in 0..5u32 {
        let p = along(s.me, c, 0.2 + 0.17 * f64::from(i));
        for x in [-1.0, 1.0] {
            fx.dust(
                off(p, way, 0.0, 1.9 * x),
                1.7,
                s.now / 0.75,
                s.seed + 10 + u64::from(i) * 2 + (x > 0.0) as u64,
            );
        }
    }
    fx.ripple(c, 13.0 * eo(seg(s.now, 0.0, 0.9)), 1.2, 3.0, 0.5 * fade(s.now, 0.9));
    // the rosette has come off, and rolls away till it falls over; but who broke its fall is honoured with it
    let (from, to) = rolls_to(s, c);
    let honoured = honours(s);
    let roll = eo(s.on(0.0, 2.2));
    let falls = s.on(2.2, 3.4);
    let p = along(from, to, roll);
    let spin = if falls <= 0.0 {
        cos(9.0 * roll)
    } else {
        lerp(cos(9.0), 1.0, eo(falls))
    };
    let wob = 0.3 * sin(26.0 * falls * falls) * (1.0 - falls);
    if honoured && s.b > PINNED - 0.7 {
        let u = eio(s.on(PINNED - 0.7, PINNED));
        let on_it = (c.0 - 0.55, c.1 + 0.6);
        let lands = 1.0 + 0.35 * bump(seg(s.since(PINNED), 0.0, 0.22));
        rosette(
            fx,
            up(along(p, on_it, u), lerp(LOW + 0.3, MID + 1.0, u) + 2.4 * bump(u)),
            lerp(0.25 * side * roll, 0.12, u) + side * TAU * u,
            lerp(1.0, 0.62, u) * lands * (1.0 - ei(s.on(3.5, 3.8))),
            lerp(spin.abs().max(0.2), 1.0, u),
        );
    } else {
        rosette(
            fx,
            up((p.0, p.1 - 1.6 * bump(s.on(0.0, 0.6))), LOW + 0.3),
            0.25 * side * roll + wob,
            1.0,
            spin.abs().max(0.2),
        );
    }
    // and then it blows, with you in it
    let blows = s.since(BLOWS);
    if blows > 0.0 && blows < 0.8 {
        fx.shock(c, 7.0 * eo(seg(blows, 0.0, 0.5)), seg(blows, 0.0, 0.55), LACQUER);
        fx.ripple(c, 11.0 * eo(seg(blows, 0.0, 0.8)), 0.9, 4.0, 0.35 * fade(blows, 0.8));
        for i in 0..5u64 {
            let a = -PI / 2.0 + 0.5 * (i as f64 - 2.0);
            let u = seg(blows, 0.0, 0.6);
            fx.puff(
                up(polar(c, a, 1.2 + 2.4 * eo(u)), MID + 0.5),
                0.7,
                SMOKE,
                u,
                s.seed + 30 + i,
            );
        }
    }
    if let Some(b) = hit.filter(|b| b.landed() && !b.popped) {
        let fly = s.on(BLOWS, BLOWS + 1.1);
        fx.pose(
            b.ball,
            Pose {
                lift: 0.9 * bump(seg(s.age, 0.0, 0.28)) + 4.4 * bump(fly) + 0.4 * bump(s.on(3.0, 3.3)),
                squash: -0.4 * ring(s.age, 3.0, 0.45) + 0.22 * bump(s.on(BLOWS - 0.4, BLOWS))
                    - 0.3 * ring(s.since(BLOWS + 1.1), 4.0, 0.4),
                way: PI / 2.0,
                roll: 720.0 * eio(fly),
                off: (0.05 * sin(s.t * 75.0) * bump(s.on(BLOWS - 0.5, BLOWS + 0.05)), 0.0),
                ..Pose::REST
            },
        );
    }
}

/// When the rosette is pinned on whom the horn has fallen on: as that comes down again.
const PINNED: f64 = 2.6;

/// Whether there is somebody to pin it on.
fn honours(s: &Strike) -> bool {
    s.shots.first().is_some_and(|t| t.on == On::Ball) && s.blows.first().is_some_and(|b| !b.popped && !b.shielded)
}

/// What it leaves: the rosette, lying where it fell over.
fn rosette_left(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    if honours(s) {
        return;
    }
    let c = match (s.blows.first(), shot.on) {
        (Some(b), On::Ball) => b.at,
        _ => shot.at(1.0).0,
    };
    let k = s.on(3.6, 4.2);
    if k <= 0.0 {
        return;
    }
    let c = polar(s.me, angle(s.me, c), falls_far(s, !s.blows.is_empty(), c));
    let (_, at) = rolls_to(s, c);
    let mut pen = fx.paper();
    let red = mix(RIBBON, INK, 0.25);
    for x in [-1.0, 1.0] {
        let tail = [(0.1, 0.4), (0.6, 0.4), (0.88, 1.8), (0.6, 1.6), (0.3, 1.8)].map(|(a, b)| (at.0 + a * x, at.1 + b));
        pen.poly(&tail, mix(red, INK, 0.2), 0.8 * k);
    }
    let pleats: Vec<P> = (0..32)
        .map(|i| polar(at, f64::from(i) * TAU / 32.0, if i % 2 == 0 { 1.02 } else { 0.86 }))
        .collect();
    pen.poly(&pleats, red, 0.85 * k)
        .disc(at, 0.6, hex(0xc9b896), 0.85 * k)
        .disc(at, 0.36, hex(0xb08a38), 0.85 * k);
}

// ---- 164 YEARS

/// Where the horn is built: its plan's middle from the enemy's ball, toward the middle of the page; and half the plan.
const SITE: f64 = 4.2;
const SHEET: P = (2.35, 3.5);
/// When its parts come down, beats: bow, body, bell, neck; then its keys, and at last its mouthpiece.
const PARTS: [f64; 4] = [-3.0, -2.0, -1.5, -1.0];
const KEYS: f64 = -0.85;
const CLICK: f64 = -0.5;
/// From when to when the years pass, and how many of their days one sees.
const YEARS: (f64, f64) = (-2.9, -0.45);
const DAYS: f64 = 6.0;
/// When it breathes in for its second note.
const BREATHES: f64 = 3.1;
/// How long the beard is that has grown in 164 years: down to the paper, and on.
const BEARD: f64 = 3.1;
/// Its hair and the shade in it; the sun and the moon.
const HAIR: Col = hex(0xfbf8f0);
const GREY: Col = hex(0xb4b7cc);
const SUN: Col = hex(0xffc62e);
const MOON: Col = hex(0xe6ecff);

/// Which side of the page's middle the ball at `c` stands on (1 the right one): the horn is built on the other side of it.
fn half(c: P, page: P) -> f64 {
    if c.0 > page.0 / 2.0 { 1.0 } else { -1.0 }
}

/// How far the ball's beard is blown aside at the beat `b`, radians, to where the horn's bell looks: thrown up by the first
/// note, which is only dust; and drawn to the bell as that breathes in for the second.
fn blown(b: f64, t: f64) -> f64 {
    let pff = 1.35 * eo(seg(b, -0.14, 0.0));
    let back = if b < 0.25 {
        1.0
    } else {
        cos(4.6 * (b - 0.25)) * fade(b - 0.25, 2.0)
    };
    let sucked = ei(seg(b, BREATHES, 3.95));
    pff * back - 1.25 * sucked + 0.05 * sin(t * 2.3) + 0.09 * sin(t * 50.0) * sucked
}

/// The white beard of the ball at `c`, `long` balls down from its chin, its hair blown `sway` radians aside (to the right),
/// the moustache and the brows `k` big. Drawn at the height `h`.
fn beard(fx: &mut Fx, c: P, h: f64, long: f64, sway: f64, t: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    const N: usize = 10;
    let mut spine = vec![((c.0, c.1 + 0.42), PI / 2.0 - 0.45 * sway)];
    for i in 1..=N {
        let v = i as f64 / N as f64;
        let a = PI / 2.0 - sway * (0.45 + 0.65 * v) - 0.13 * v * sin(3.1 * t - 4.5 * v);
        let last = spine[i - 1].0;
        spine.push((polar(last, a, long / N as f64), a));
    }
    let wide = |v: f64| 0.93 * (1.0 - 0.72 * v * v) * lerp(1.0, 0.86, v);
    let side = |x: f64| {
        let spine = &spine;
        move |i: usize| off(spine[i].0, spine[i].1, 0.0, x * wide(i as f64 / N as f64))
    };
    let (tip, a) = spine[N];
    let w = wide(1.0);
    let mut round: Vec<P> = [(-1.03, -0.16), (-0.7, 0.24), (0.0, 0.5), (0.7, 0.24), (1.03, -0.16)]
        .map(|(x, y)| (c.0 + x, c.1 + y))
        .to_vec();
    round.extend((0..=N).map(side(-1.0)));
    round.extend(
        [(0.34, -0.62), (0.02, -0.3), (0.5, 0.02), (0.02, 0.32), (0.3, 0.66)].map(|(x, y)| {
            let long = (0.4 * long).min(1.0);
            off(tip, a, x * long, y * w)
        }),
    );
    round.extend((0..=N).rev().map(side(1.0)));
    let mut hair = Tool::new(Place::page(h));
    hair.slab(&round, HAIR);
    for x in [-0.62, -0.22, 0.2, 0.6] {
        let line: Vec<P> = (1..N).map(side(x)).collect();
        hair.taper(&line, 0.05, 0.03, GREY).flat();
    }
    fx.tool(hair);
    let mut face = Tool::new(Place::page(h + 0.05));
    for x in [-1.0, 1.0] {
        let q = |pts: &[P]| -> Vec<P> {
            pts.iter()
                .map(|&(a, b)| (c.0 + x * a * k, c.1 + 0.3 + (b - 0.3) * k))
                .collect()
        };
        // (the wind that takes the beard takes the moustache too)
        let up = -0.35 * x * sway.clamp(-1.0, 1.0);
        face.slab(
            &q(&[
                (0.0, 0.2),
                (0.36, 0.1),
                (0.76, 0.22 + 0.4 * up),
                (1.18, 0.62 + up),
                (0.74, 0.56 + 0.4 * up),
                (0.3, 0.56),
                (0.0, 0.46),
            ]),
            HAIR,
        );
        face.slab(
            &q(&[
                (0.14, -0.5),
                (0.3, -0.76),
                (0.66, -0.82),
                (1.0, -0.56),
                (0.66, -0.56),
                (0.36, -0.46),
            ]),
            HAIR,
        );
    }
    fx.tool(face);
}

/// The points round one half of the bow, from angle `a0` to `a1`, `rx` and `ry` to its middle, `w0` to `w1` to each side.
fn bend(c: P, (rx, ry): P, a0: f64, a1: f64, w0: f64, w1: f64) -> Vec<P> {
    let q = |u: f64, k: f64| {
        let a = lerp(a0, a1, u);
        let w = lerp(w0, w1, u);
        (c.0 + (rx + k * w) * cos(a), c.1 + (ry + k * w) * sin(a))
    };
    let out = (0..=12).map(|i| q(f64::from(i) / 12.0, 1.0));
    out.chain((0..=12).rev().map(|i| q(f64::from(i) / 12.0, -1.0)))
        .collect()
}

/// The part `i` of the horn as it is drawn on its plan (x to the enemy, y up), its bell's mouth at the height `lip`: bow,
/// body, bell, neck.
fn part(i: usize, lip: f64) -> Vec<P> {
    match i {
        0 => bend((-0.15, -1.75), (0.85, 0.95), -PI, 0.0, 0.36, 0.5),
        1 => vec![(-1.36, -1.75), (-0.64, -1.75), (-0.76, 2.1), (-1.24, 2.1)],
        2 => vec![
            (0.2, -1.75),
            (1.2, -1.75),
            (1.24, lip - 0.95),
            (1.42, lip - 0.72),
            (1.72, lip - 0.92),
            (2.02, lip - 1.42),
            (2.02, lip + 1.42),
            (1.66, lip + 0.86),
            (1.1, lip + 0.62),
            (0.5, lip + 0.42),
            (0.14, lip - 0.25),
        ],
        _ => vec![
            (-1.22, 2.1),
            (-1.24, 2.62),
            (-1.42, 2.8),
            (-1.86, 2.78),
            (-1.8, 3.08),
            (-1.24, 3.15),
            (-0.88, 2.82),
            (-0.78, 2.1),
        ],
    }
}

/// The horn's gold pads on its plan, and how big they are.
const PADS: [(f64, f64, f64); 7] = [
    (-1.0, 1.5, 0.26),
    (-1.0, 0.85, 0.28),
    (-1.0, 0.15, 0.3),
    (-1.0, -0.6, 0.32),
    (-1.02, -1.35, 0.32),
    (-0.15, -2.72, 0.36),
    (0.7, -1.25, 0.34),
];

/// Where the horn is built for the ball at `c`: beside it, toward the page's middle, clear of the other balls.
fn site(s: &Strike, c: P) -> P {
    let x = c.0 - half(c, s.page) * SITE;
    let others = balls(s, c);
    let room = |y: f64| {
        let near = |&q: &P| ((q.0 - x).abs() - SHEET.0).max((q.1 - y).abs() - SHEET.1);
        others.iter().map(near).fold(9.0, f64::min)
    };
    let mut best = (c.1 - 0.1, -9.0);
    for by in [-0.1, 1.0, -1.1] {
        let y = (c.1 + by).clamp(SHEET.1 + 0.2, (s.page.1 - SHEET.1 - 0.2).max(SHEET.1 + 0.2));
        if room(y).min(1.4) > best.1 + 0.05 {
            best = (y, room(y).min(1.4));
        }
    }
    (x, best.0)
}

/// The plan's paper on the page at `at`, unrolled as far as `open` from its top edge down, with the drawing on it; the horn
/// looks the way `d`.
fn sheet(fx: &mut Fx, at: P3, d: f64, open: f64, lip: f64) {
    let y1 = SHEET.1 - 2.0 * SHEET.1 * open;
    let mut t = Tool::new(Place::facing(at, 0.02 * d).scaled(d, 1.0));
    t.bar(-SHEET.0, y1, SHEET.0, SHEET.1, PLAN).flat();
    let place = t.place();
    fx.tool(t);
    let h = at.2 + 0.002;
    let mut line = |pts: &[P], w: f64, a: f64| {
        let pts: Vec<(P, f64)> = pts.iter().map(|&(x, y)| (place.point((x, y.max(y1))), w)).collect();
        fx.band(h, pts, CHALK, 0.0, false, a);
    };
    for x in [-1.2, 0.0, 1.2] {
        line(&[(x, -SHEET.1 + 0.2), (x, SHEET.1 - 0.2)], 0.035, 0.22);
    }
    for y in [-2.4, -1.2, 0.0, 1.2, 2.4] {
        if y > y1 {
            line(&[(-SHEET.0 + 0.2, y), (SHEET.0 - 0.2, y)], 0.035, 0.22);
        }
    }
    for i in 0..4 {
        let mut round = part(i, lip);
        round.push(round[0]);
        line(&round, 0.055, 1.0);
    }
    if open < 0.98 {
        // (the rest of it is still a roll)
        let mut roll = Tool::new(Place::facing(up((at.0, at.1), at.2 + 0.4), 0.02 * d));
        roll.rod(
            (-SHEET.0 - 0.1, y1),
            (SHEET.0 + 0.1, y1),
            lerp(0.42, 0.16, open),
            mix(PLAN, CHALK, 0.35),
        );
        fx.tool(roll);
    }
}

/// The horn of 1846 as far as it is built at the beat `s.b`, on its plan at `at`: `breath` how big it is blown up.
fn oldest(fx: &mut Fx, s: &Strike, at: P, d: f64, lip: f64, breath: f64) {
    let stand = |h: f64| Place::facing(up(at, h), 0.02 * d).scaled(d * breath, breath);
    let falls = |b0: f64| ei(s.on(b0 - 0.38, b0));
    let high = |u: f64| LOW + 12.0 * (1.0 - u);
    for (i, b0) in PARTS.into_iter().enumerate() {
        let u = falls(b0);
        if u <= 0.0 {
            continue;
        }
        let mut t = Tool::new(stand(high(u)));
        t.slab(&part(i, lip), if i == 3 { GOLD } else { LACQUER });
        match i {
            0 => {
                t.slab(&bend((-0.15, -1.75), (0.98, 1.1), -PI + 0.35, -0.5, 0.05, 0.08), SHEEN)
                    .flat();
            }
            1 => {
                t.slab(&[(-1.24, -1.5), (-1.1, -1.5), (-1.1, 1.9), (-1.17, 1.9)], SHEEN)
                    .flat();
                t.bar(-1.46, -1.95, -0.54, -1.62, GOLD).metal();
                t.bar(-1.34, 1.9, -0.66, 2.2, GOLD).metal();
            }
            2 => {
                t.slab(
                    &[(0.36, -1.5), (0.52, -1.5), (0.5, lip - 0.4), (0.34, lip - 0.4)],
                    SHEEN,
                )
                .flat();
                t.bar(0.08, -1.95, 1.32, -1.62, GOLD).metal();
                // its mouth: a gold rim round the dark
                t.oval((2.02, lip), 0.5, 1.5, GOLD).metal();
                t.oval((2.08, lip), 0.32, 1.2, mix(LACQUER, INK, 0.5)).flat();
            }
            _ => {
                t.metal();
            }
        }
        fx.tool(t);
        let mid = [(-0.1, -2.6), (-1.0, 0.0), (1.0, lip - 0.6), (-1.2, 2.6)][i];
        fx.dust(
            (at.0 + d * mid.0, at.1 - mid.1),
            1.5,
            s.since(b0) / 0.42,
            s.seed + 60 + i as u64,
        );
    }
    // the keys come down like rain
    for (i, &(x, y, r)) in PADS.iter().enumerate() {
        let u = falls(KEYS + 0.04 * i as f64);
        if u > 0.0 {
            let mut t = Tool::new(stand(high(u) + 0.1));
            t.dot((x, y), r, GOLD).metal();
            t.dot((x, y), 0.42 * r, mix(GOLD, INK, 0.4)).flat();
            fx.tool(t);
        }
    }
    let u = falls(CLICK);
    if u > 0.0 {
        let mut t = Tool::new(stand(high(u)));
        t.taper(&[(-1.72, 2.94), (-2.1, 2.9), (-2.5, 2.66)], 0.25, 0.13, SILVER)
            .metal();
        fx.tool(t);
        fx.star(
            up((at.0 - 2.1 * d, at.1 - 2.9), MID + 1.0),
            1.2,
            SHEEN,
            s.since(CLICK),
            s.seed + 77,
        );
    }
}

/// The sun (`day`) or the moon on its way over `c`, `u` from one side of the sky to the other, a streak of light
/// behind it as long as `fast`.
fn in_the_sky(fx: &mut Fx, c: P, u: f64, day: bool, fast: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let at = |u: f64| {
        let a = PI * (1.0 + u);
        (c.0 + 4.9 * cos(a), c.1 + 0.9 + 4.7 * sin(a))
    };
    let col = if day { SUN } else { MOON };
    if fast > 0.05 {
        let tail: Vec<(P, f64)> = (0..=10)
            .map(|i| f64::from(i) / 10.0)
            .map(|v| (at((u - fast * (1.0 - v)).max(0.0)), 0.3 * v * k))
            .collect();
        fx.band(MID + 4.0, tail, col, 0.0, false, 0.5);
    }
    // it comes up and goes down small
    let k = k * eo(seg(bump(u), 0.0, 0.5));
    let mut t = Tool::new(Place::facing(up(at(u), MID + 4.2), if day { 2.0 * u } else { -0.4 }).scaled(k, k));
    if day {
        let rays: Vec<P> = (0..20)
            .map(|i| {
                polar(
                    (0.0, 0.0),
                    f64::from(i) * TAU / 20.0,
                    if i % 2 == 0 { 1.05 } else { 0.66 },
                )
            })
            .collect();
        t.slab(&rays, SUN).flat();
        t.oval((0.0, 0.0), 0.6, 0.6, hex(0xffe98c)).flat();
    } else {
        let out = (0..=12).map(|i| polar((0.0, 0.0), lerp(1.0, TAU - 1.0, f64::from(i) / 12.0), 0.86));
        let back = (0..=12).map(|i| polar((0.42, 0.0), lerp(TAU - 1.45, 1.45, f64::from(i) / 12.0), 0.7));
        t.slab(&out.chain(back).collect::<Vec<_>>(), MOON).flat();
    }
    fx.tool(t);
}

fn plan(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let hit = s.blows.first();
    let c = hit.map_or(s.aim.unwrap_or(shot.at(1.0).0), |b| b.at);
    let d = half(c, s.page);
    let at = site(s, c);
    let lip = (at.1 - c.1 + 0.3).clamp(-0.7, 1.7);
    fx.no_ring();
    fx.no_launch();
    // it throws the plan over, rolled up; that falls open beside the enemy
    let thrown = s.on(-4.0, -3.45);
    if s.b < -3.45 {
        let to = (at.0, at.1 - SHEET.1);
        let p = along(s.me, to, eio(thrown));
        let mut t = Tool::new(Place::facing(
            up(p, MID + 0.5 + 3.5 * bump(thrown)),
            7.0 * (1.0 - eo(thrown)) * s.dir(),
        ));
        t.rod(
            (-SHEET.0 - 0.1, 0.0),
            (SHEET.0 + 0.1, 0.0),
            0.42,
            mix(PLAN, CHALK, 0.35),
        );
        t.bar(-0.2, -0.44, 0.2, 0.44, RIBBON);
        fx.tool(t);
    }
    let gone = s.on(4.0, 4.5);
    let open = eio(s.on(-3.45, -3.02));
    let kick = 1.1 * eo(gone);
    let place = (at.0 - d * kick, at.1);
    if open > 0.0 {
        fx.dust((at.0, at.1 - SHEET.1), 1.6, s.since(-3.45) / 0.4, s.seed + 50);
        sheet(fx, up(at, 0.1), d, open, lip);
    }
    let breathes = s.on(BREATHES, 3.95);
    let pff = bump(s.on(-0.4, 0.3));
    let honk = 0.16 * bump(s.on(3.98, 4.4));
    let breath = 1.0 + 0.09 * ei(breathes) * (1.0 - gone) + 0.05 * pff + honk;
    let shiver = 0.05 * sin(s.t * 70.0) * (breathes + pff) * (1.0 - gone);
    oldest(fx, s, (place.0 + shiver, place.1), d, lip, breath);
    // the shooter's part is done: it looks at its watch, as it were
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, 0.6 * bump(s.on(-4.0, -3.6))),
            squash: 0.2 * ring(s.since(-3.6), 3.0, 0.4),
            way: s.way,
            ..Pose::REST
        },
    );
    // the years: sun and moon chase each other over it, faster and faster
    let u = seg(s.b, YEARS.0, YEARS.1);
    let days = DAYS * u * u;
    if u > 0.0 && s.b < 0.0 {
        let phase = days.fract();
        let fast = (0.9 * u * u).min(0.8);
        let k = 1.0 - s.on(-0.45, -0.3);
        in_the_sky(fx, (c.0 - 1.7 * d, c.1), (2.0 * phase).fract(), phase < 0.5, fast, k);
        let night = 0.5 - 0.5 * sin(TAU * days);
        let calm = lerp(1.0, 0.35, seg(u, 0.35, 0.8));
        let dark = lerp(0.5, night, calm);
        fx.dim(0.42 * dark * seg(u, 0.0, 0.12) * k);
        fx.lit(
            up(c, 4.0),
            mix(SUN, hex(0x6f8cff), dark),
            0.42 * k * seg(u, 0.0, 0.12),
            6.5,
        );
    }
    let old = seg(days, 0.55, DAYS);
    let bell = (c.0 - d * (SITE - 2.15), at.1 - lip);
    if s.age < 0.0 {
        if old > 0.0 {
            let grown = eo(seg(old, 0.0, 0.25));
            beard(
                fx,
                c,
                MID + 0.3,
                0.25 + (BEARD - 0.25) * old,
                d * blown(s.b, s.t),
                s.t,
                grown,
            );
        }
        if let Some(b) = hit {
            let startled = fade(s.since(-3.0), 0.35);
            fx.pose(
                b.ball,
                Pose {
                    lift: 0.6 * bump(seg(s.since(-3.0), 0.0, 0.3)),
                    // (it turns round to it; and gets old, and small)
                    roll: -14.0 * d * s.on(-3.0, -2.7) * (1.0 - s.on(-2.4, -2.0)),
                    squash: 0.1 * startled - 0.07 * old,
                    way: PI / 2.0,
                    off: (0.035 * sin(s.t * 34.0) * old, 0.05 * old),
                    ..Pose::REST
                },
            );
        }
    }
    // its first note after 164 years: pff
    let puffs = s.b.min(0.0) * s.beat + s.age.max(0.0) + 0.35 * (s.now.max(0.0) - s.age.max(0.0));
    pff_of(fx, bell, (c.0 - d * 1.35, c.1 + 0.05), d, puffs, s.seed);
    if s.age < 0.0 {
        return;
    }
    let held = s.given.iter().any(|g| g.age >= 0.0);
    if !held {
        left_behind(fx, s, c, d);
    }
    if held && s.b < 3.4 {
        spider(fx, s, (c.0 + d * 1.95, c.1 - 0.35), c);
    }
    // it breathes in...
    if breathes > 0.0 && breathes < 1.0 {
        for i in 0..7u64 {
            let a = if d > 0.0 { 0.0 } else { PI } + 0.3 * (i as f64 - 3.0);
            let u = (2.4 * breathes + rnd(s.seed, 80 + i)).fract();
            let q = |x: f64| polar(bell, a, 0.3 + 3.0 * (1.0 - u) + x);
            fx.band(MID + 0.8, [(q(0.0), 0.03), (q(0.9), 0.1)], WHITE, 0.0, true, bump(u));
        }
    }
    // ...and there it is
    let note = s.since(4.0);
    if note >= 0.0 {
        fx.ripple(c, 16.0 * eo(seg(note, 0.0, 0.5)), 1.4, 3.0, 0.6);
    }
}

/// The horn's first note, `age` seconds after it reached the ball: nothing but dust, a cloud of it out of the bell at `from`
/// that strikes the ball's rim at `to`, and falls to pieces there.
fn pff_of(fx: &mut Fx, from: P, to: P, d: f64, age: f64, seed: u64) {
    const DUSTY: Col = hex(0xf0e6cf);
    let go = seg(age, -0.14, 0.0);
    if go <= 0.0 || age > 1.0 {
        return;
    }
    let whole = 1.0 - ei(seg(age, 0.1, 0.42));
    let grown = lerp(0.35, 1.0, eo(go)) * (1.0 + 0.12 * eo(seg(age, 0.0, 0.3)));
    let p = along(from, to, eio(go) - 0.12 * eo(seg(age, 0.0, 0.4)));
    if whole > 0.05 {
        let mut t = Tool::new(Place::facing(up(p, MID + 0.9), 0.0).scaled(d * grown * whole, grown * whole));
        for (i, (x, y, r)) in [
            (-1.55, 0.05, 0.36),
            (-0.95, -0.2, 0.55),
            (-0.35, 0.62, 0.62),
            (-0.1, -0.78, 0.74),
            (0.5, 1.02, 0.6),
            (0.62, -0.98, 0.42),
            (0.12, 0.12, 0.95),
        ]
        .into_iter()
        .enumerate()
        {
            let r = r * (1.0 + 0.06 * sin(23.0 * age + i as f64));
            t.oval((x, y), r, r, if i % 3 == 1 { mix(DUSTY, SMOKE, 0.3) } else { DUSTY });
        }
        fx.tool(t);
    }
    for i in 0..6u64 {
        let a = if d > 0.0 { 0.0 } else { PI } + 0.62 * (i as f64 - 2.5);
        let u = seg(age, 0.04, 0.9);
        fx.puff(
            up(polar(to, a, 0.7 + 1.9 * eo(u)), MID + 0.7),
            0.62,
            DUSTY,
            u,
            seed + 70 + i,
        );
    }
}

/// The spider that has lived there all the time: it lets itself down beside the ball to `at`, looks at the ball at `c`, and
/// is up again as soon as the horn draws breath.
fn spider(fx: &mut Fx, s: &Strike, at: P, c: P) {
    let down = eo(s.on(1.2, 1.9)) - 0.05 * ring(s.since(1.9), 2.5, 0.6);
    let flees = ei(s.on(BREATHES, 3.35));
    let y = at.1 - 9.0 * (1.0 - down + flees) - 0.35 * bump(s.on(BREATHES - 0.15, BREATHES + 0.05));
    if down <= 0.0 || flees >= 1.0 {
        return;
    }
    let p = (at.0 + 0.1 * sin(s.t * 3.0), y);
    fx.band(
        MID + 1.0,
        [((at.0, at.1 - 12.0), 0.035), (p, 0.035)],
        HAIR,
        0.0,
        false,
        0.9,
    );
    let mut t = Tool::new(Place::facing(up(p, MID + 1.1), 0.12 * sin(s.t * 3.0)));
    let runs = 0.12 * sin(s.t * 40.0) * (1.0 - s.on(1.75, 1.95) + s.on(BREATHES - 0.1, BREATHES));
    for x in [-1.0, 1.0] {
        for (i, (a, b)) in [(0.62, 0.75), (0.86, 0.3), (0.86, -0.2), (0.6, -0.72)]
            .into_iter()
            .enumerate()
        {
            let w = if i % 2 == 0 { runs } else { -runs };
            t.taper(
                &[
                    (0.2 * x, 0.25 * b),
                    (0.62 * a * x + 0.1 * x, 0.55 * b + 0.22),
                    (a * x, b - 0.15 + w),
                ],
                0.075,
                0.05,
                hex(0x3a2f44),
            );
        }
    }
    t.dot((0.0, 0.1), 0.46, hex(0x4a3b58));
    let to = angle(p, c);
    for x in [-0.2, 0.2] {
        t.dot((x, -0.12), 0.19, WHITE).flat();
        t.dot((x + 0.07 * cos(to), -0.12 - 0.07 * sin(to)), 0.1, INK).flat();
    }
    fx.tool(t);
}

/// What is left where the ball is gone, or a dome has taken the note: the beard, which hangs in the air a moment, and lies
/// down on the bare mat; and somebody who has been looking for a place like that.
fn left_behind(fx: &mut Fx, s: &Strike, c: P, d: f64) {
    let falls = ei(s.on(0.45, 0.8));
    let away = 1.0 - s.on(3.4, 3.9);
    let sway = d * blown(s.b.min(0.6), s.t) * (1.0 - falls);
    beard(
        fx,
        (c.0, c.1 + 0.25 * falls),
        lerp(MID + 1.2, LOW, falls),
        lerp(BEARD, 1.5, falls) * away,
        sway,
        s.t * (1.0 - falls),
        away,
    );
    fx.dust(c, 1.4, s.since(0.8) / 0.4, s.seed + 5);
    if s.b < 3.4 {
        spider(fx, s, (c.0, c.1 - 0.35), (c.0, c.1 + 2.0));
    }
}

/// The beard of who has waited 164 years, as long as the horn's second note is still to come; and that note, which takes it
/// off in one piece, and carries it over to a neighbour.
fn waits(fx: &mut Fx, w: &Worn) {
    let d = half(w.at, w.page);
    let Some(gone) = w.ended else {
        beard(fx, w.at, MID + 0.3, BEARD, d * blown(w.b.min(3.95), w.t), w.t, 1.0);
        fx.pose(
            w.ball,
            Pose {
                // it sighs; it is drawn to the bell
                squash: -0.07 - 0.06 * bump(seg(w.b, 1.9, 2.5)),
                way: PI / 2.0,
                off: (
                    -0.35 * d * ei(seg(w.b, BREATHES, 3.95)) + 0.05 * sin(w.t * 60.0) * seg(w.b, 3.2, 3.6),
                    0.05,
                ),
                ..Pose::REST
            },
        );
        return;
    };
    let from = (w.at.0 - d * 2.1, w.at.1);
    let way = angle(from, w.at);
    for i in 0..4 {
        let u = seg(gone, 0.05 * f64::from(i), 0.42 + 0.05 * f64::from(i));
        if u > 0.0 && u < 1.0 {
            let col = if i % 2 == 0 { hex(0xffe9b0) } else { GOLD };
            fx.arc3(
                up(from, MID + 1.0),
                1.0 + 6.5 * eo(u),
                way - 0.75,
                way + 0.75,
                0.6 * (1.0 - 0.6 * u),
                col,
                (2.0 * (1.0 - u)).min(1.0),
            );
        }
    }
    // the beard sails over to whoever stands next, and suits it
    let near = w.balls.iter().copied().filter(|&p| dist(p, w.at) > 0.5);
    let to = near.fold(None, |best: Option<P>, p| match best {
        Some(q) if dist(q, w.at) <= dist(p, w.at) => Some(q),
        _ => Some(p),
    });
    let to = to.unwrap_or((w.at.0 + 4.0 * d, w.at.1 - 1.5));
    let u = seg(gone, 0.0, 0.7);
    let p = along(w.at, to, eio(u));
    let k = 1.0 - seg(gone, 1.08, 1.2);
    beard(
        fx,
        (p.0, p.1 - 1.4 * bump(u)),
        MID + 0.3 + 3.0 * bump(u),
        lerp(BEARD, 2.2, u) * k,
        d * 1.3 * (1.0 - u) + 0.8 * d * ring(gone - 0.7, 2.0, 0.5),
        w.t,
        k,
    );
    let fly = seg(gone, 0.0, 0.75);
    fx.pose(
        w.ball,
        Pose {
            lift: 2.4 * bump(fly),
            roll: 360.0 * eio(fly) * d,
            squash: -0.3 * ring(gone - 0.75, 4.0, 0.4),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// What it leaves: the drawing, traced through onto the page in blue.
fn traced(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let c = (s.blows.first()).map_or(s.aim.unwrap_or(shot.at(1.0).0), |b| b.at);
    let k = s.on(4.0, 4.4);
    if k <= 0.0 {
        return;
    }
    let (d, at) = (half(c, s.page), site(s, c));
    let lip = (at.1 - c.1 + 0.3).clamp(-0.7, 1.7);
    let q = |(x, y): P| (at.0 + d * x, at.1 - y);
    let mut pen = fx.paper();
    for i in 0..4 {
        let round: Vec<P> = part(i, lip).into_iter().map(q).collect();
        for (p, q) in round.iter().zip(round.iter().cycle().skip(1)) {
            pen.line(*p, *q, 0.09, PLAN, 0.6 * k);
        }
    }
    for (x, y, r) in PADS {
        pen.ring(q((x, y)), 0.8 * r, 0.07, PLAN, 0.6 * k);
    }
}
