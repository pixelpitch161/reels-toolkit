//! SOPRILLO SAX's show ([`Show`]): its four attacks as Bar Fight's page draws them. It is thirty-three centimetres long,
//! afraid of nobody, and fights with a loose cable and what is in a school bag.
//!
//! - Ordinary, Run rings (straight, chain): a striped live wire that nobody holds thrashes about, winds itself round you,
//!   and you light up like a light bulb, screw base and all. Then the next one, then the next: a string of coloured fairy
//!   lights, until the fuse goes. (Boxing's live wire, and what it does to a glass ball.)
//! - LV2, YOUR OWN SIZE (weaker): it throws a lasso round the big one and pulls, eek, eek, until that is as small as
//!   itself; and small it stays until it has shot. (Boxing's.)
//! - LV3, SMALL WORLD (big ring): it puts you in a snow globe and shakes it. (New.)
//! - LOW, 33 CENTIMETRES (trick): a school ruler as long as the page is bent back, creak, creak, creak, and let go: twang.
//!   (New; in Boxing it is a speck one hardly sees.)

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin,
};
use bf_picture::page::strike::{
    Act, BRASS, BRASS_LO, Blow, Col, Fx, HIGH, Hit, INK, LOW, MID, On, Place, Pose, SMOKE, Shot, Show, Strike, Tool,
    WHITE, Wear, Worn, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(live_wire),
    lv2: Act::new(lasso),
    lv3: Act::new(snow_globe).marks(snow).hit(Hit { dust: 0.0, ..Hit::FULL }),
    low: Act::new(ruler).marks(measured),
    wears: Some(tiny),
};

/// Everything it owns is striped in these two.
const CANARY: Col = hex(0xffe21c);
const SOOT: Col = hex(0x231a30);
/// Its sparks.
const SPARK: Col = hex(0xc4f7ff);

/// A piece of its cable along `pts`, `w` to each side: soot, with canary bands.
fn wire(fx: &mut Fx, h: f64, pts: &[P], w: f64) {
    let long: f64 = pts.windows(2).map(|q| dist(q[0], q[1])).sum();
    if long < 0.05 {
        return;
    }
    fx.band(h, pts.iter().map(|&p| (p, w)).collect::<Vec<_>>(), SOOT, 0.0, true, 1.0);
    let n = (long / 0.9).ceil().max(1.0) as u32;
    for i in 0..n {
        let u = |k: f64| along_path(pts, ((f64::from(i) + k) * 0.9 / long).min(1.0)).0;
        let line = [0.0, 0.17, 0.34, 0.5].map(|k| (u(k), 0.8 * w));
        fx.band(h + 0.001, line, CANARY, 0.35, false, 1.0);
    }
}

/// The bare end of the cable at `p`: copper strands, and what they spit.
fn bare(fx: &mut Fx, s: &Strike, p: P, way: f64, k: f64) {
    let copper = hex(0xe8925a);
    let mut t = Tool::new(Place::along(up(p, MID + 0.9), way).scaled(k, k));
    t.bar(-0.3, -0.3, 0.08, 0.3, SOOT);
    for (y, x) in [(0.16, 0.42), (0.05, 0.52), (-0.06, 0.48), (-0.17, 0.4)] {
        t.rod((0.05, y), (x, 1.7 * y), 0.055 * k, copper).metal();
    }
    fx.tool(t);
    let q = polar(p, way, 0.5);
    let tick = (s.t * 20.0) as u64;
    for i in 0..4u64 {
        // zigzags, another set twenty times a second
        let a = way + 1.9 * rnd2(s.seed + tick, i);
        let far = 0.7 + 0.8 * rnd(s.seed + tick, 10 + i);
        let side = if i % 2 == 0 { 0.22 } else { -0.22 };
        let line = [
            (0.0, 0.0, 0.1),
            (0.4, side, 0.09),
            (0.55, -side, 0.08),
            (1.0, 0.0, 0.02),
        ];
        let line = line.map(|(u, y, w)| (off(q, a, u * far, y), w));
        fx.band(MID + 1.0, line, SPARK, 0.45, true, 1.0);
    }
    fx.lit(up(p, 2.6), SPARK, 0.8, 2.2);
}

// ---- Run rings: a string of fairy lights

/// When the fuse goes: beats after the last ball came on.
const FUSE: f64 = 1.3;

/// The colour the `i`th ball lights up in.
fn lamp(s: &Strike, i: usize) -> Col {
    let all = [hex(0xffd84a), hex(0xff6fb0), hex(0x57d8ff), hex(0x7cf06a)];
    all[(i + (s.seed % 4) as usize) % 4]
}

/// The hit `shot` lands, if it lands one: at the same moment, on the ball its way ends at.
fn hit_of<'a>(s: &'a Strike, shot: &Shot) -> Option<&'a Blow> {
    let touch = shot.at(1.0).0;
    (s.blows.iter()).find(|b| (b.age - shot.age).abs() < 1e-6 && dist(b.at, touch) < 1.6)
}

/// Whether the ball `b` hit is still there: no blow that has landed has popped it.
fn stands(s: &Strike, b: &Blow) -> bool {
    b.landed() && !s.blows.iter().any(|o| o.ball == b.ball && o.popped && o.landed())
}

fn live_wire(fx: &mut Fx, s: &Strike) {
    if s.shots.is_empty() {
        return;
    }
    // (whom the cable reaches, one after the other)
    let lit: Vec<&Blow> = s.shots.iter().filter_map(|shot| hit_of(s, shot)).collect();
    let last = lit.last().map_or(0.0, |b| b.slot as f64 * 0.5);
    let fuse = last + FUSE;
    let home = ei(s.on(fuse + 0.5, fuse + 1.3));
    fx.dim(0.3 * eio(s.on(-4.0, -3.0)) * (1.0 - eio(s.on(fuse, fuse + 0.8))));
    // where the cable lies: from its ball, thrashing, then after its head
    let side = if rnd(s.seed, 2) > 0.5 { 1.0 } else { -1.0 };
    if s.b < -2.0 {
        let out = pop(s.on(-4.0, -3.6));
        let lash = side * (1.15 * sin(s.b * PI * 1.0) + 0.35 * sin(s.b * PI * 2.0 + 1.0));
        let pts: Vec<P> = (0..=16)
            .map(|i| f64::from(i) / 16.0)
            .map(|u| {
                polar(
                    s.me,
                    s.way + lash * u * u + 0.5 * sin(5.0 * u - 12.0 * s.t) * u,
                    0.8 + 3.0 * out * u,
                )
            })
            .collect();
        wire(fx, MID + 0.6, &pts, 0.24);
        let (p, w) = along_path(&pts, 1.0);
        bare(fx, s, p, w, out);
        if s.b > -3.6 && (s.b * 2.0).rem_euclid(1.0) < 0.3 {
            // where it licks the page it leaves a spark
            let since = (s.b * 2.0).rem_euclid(1.0) * 0.5 * s.beat;
            fx.embers(up(p, MID), None, since, 0.3, 8, 8.0, SPARK, s.seed);
        }
        fx.pose(
            s.who,
            Pose {
                glow: 0.6 * out,
                off: (0.05 * sin(s.t * 70.0), 0.0),
                ..Pose::REST
            },
        );
        return;
    }
    let sway = |u: f64, k: f64| 0.55 * sin(9.0 * u - 14.0 * s.t * k) * bump(u.min(1.0));
    let snake = |shot: &Shot, from: P, to: P, u: f64, k: f64| -> Vec<P> {
        let n = 20;
        (0..=n)
            .map(|i| u * f64::from(i) / f64::from(n))
            .map(|v| {
                let (p, w) = shot.at(v);
                let p = along(along(from, p, eo((v * 4.0).min(1.0))), to, (v * 4.0 - 3.0).max(0.0));
                off(p, w, 0.0, sway(v, k))
            })
            .collect()
    };
    let calm = 1.0 - eo(s.on(fuse, fuse + 0.4));
    // to the first, and on from each to the next
    let mut from = polar(s.me, s.way, 0.8);
    for (i, shot) in s.shots.iter().enumerate() {
        if shot.gone < 0.0 {
            break;
        }
        let hit = hit_of(s, shot);
        let (touch, way) = shot.at(1.0);
        let to = hit.map_or(touch, |b| polar(b.at, way + PI, COILS));
        let pts = snake(shot, from, to, shot.u, calm);
        // (its end comes home last, and takes the rest with it)
        let left = if i == 0 {
            1.0 - home
        } else {
            1.0 - ei(s.on(fuse + 0.3, fuse + 0.9))
        };
        let pts: Vec<P> = (0..=20)
            .map(|j| along_path(&pts, left * f64::from(j) / 20.0).0)
            .collect();
        if left > 0.02 {
            wire(fx, MID + 0.6, &pts, 0.24);
        }
        if shot.u < 0.97 {
            let (p, w) = along_path(&pts, 1.0);
            bare(fx, s, p, w, 1.0);
        } else if hit.is_none() && shot.age < 0.25 {
            bare(fx, s, touch, way, 1.0);
        }
        from = hit.map_or(touch, |b| polar(b.at, way, COILS));
    }
    for b in lit {
        bulb(fx, s, b, fuse);
    }
}

/// How far from the ball the cable's coils lie.
const COILS: f64 = 1.3;

/// A ball that has come on: coils of cable round it, a screw base under it, coloured light all round; until the fuse goes.
fn bulb(fx: &mut Fx, s: &Strike, b: &Blow, fuse: f64) {
    if !stands(s, b) {
        return;
    }
    let col = lamp(s, b.i);
    let dead = s.since(fuse);
    let on = if dead >= 0.0 {
        // tink: a last flicker
        if dead < 0.12 { 0.5 } else { 0.0 }
    } else {
        let tick = (s.t * 24.0) as u64;
        let settles = seg(b.age, 0.0, 0.35);
        if settles < 1.0 && rnd(s.seed + tick, b.i as u64) < 0.3 * (1.0 - settles) {
            0.5
        } else {
            1.0
        }
    };
    let gone = ei(s.on(fuse + 0.45, fuse + 0.8));
    if on > 0.0 {
        // (its light on the page swells up, or the whole picture would flash)
        fx.pool(b.at, 5.2, col, 0.7 * on * seg(b.age, 0.0, 0.12));
        let mut pen = fx.light();
        pen.disc(b.at, 1.95, mix(col, WHITE, 0.2), 0.45 * on)
            .disc(b.at, 1.5, mix(col, WHITE, 0.55), 0.6 * on);
        for i in 0..12 {
            // (rays, long and short, going round slowly; none where the base is)
            let a = f64::from(i) * TAU / 12.0 + 0.25 * sin(2.0 * s.t);
            if (a - PI / 2.0).abs() < 0.5 {
                continue;
            }
            let long = if i % 2 == 0 { 1.25 } else { 0.7 } * on;
            pen.stroke(
                &[polar(b.at, a, 2.3), polar(b.at, a, 2.3 + long)],
                0.22,
                0.05,
                mix(col, WHITE, 0.35),
                on,
            );
        }
        fx.lit(up(b.at, 3.0), col, 1.5 * on, 4.5);
    }
    // the screw base
    let base = pop(seg(b.age, 0.02, 0.2)) * (1.0 - gone);
    if base > 0.05 {
        let mut t = Tool::new(Place::facing(up((b.at.0, b.at.1 + 0.85), LOW), 0.0).scaled(base, base));
        t.slab(&[(-0.78, 0.1), (0.78, 0.1), (0.55, -0.35), (-0.55, -0.35)], BRASS);
        for i in 0..3 {
            let y = -0.38 - 0.27 * f64::from(i);
            t.slab(
                &[(-0.6, y - 0.06), (0.6, y + 0.02), (0.6, y - 0.2), (-0.6, y - 0.28)],
                if i % 2 == 0 { BRASS } else { BRASS_LO },
            )
            .metal();
        }
        t.slab(&[(-0.4, -1.22), (0.4, -1.22), (0.22, -1.45), (-0.22, -1.45)], SOOT);
        fx.tool(t);
    }
    // the coils
    let wraps = eo(seg(b.age, 0.0, 0.16)) * (1.0 - gone);
    if wraps > 0.05 {
        let pts: Vec<P> = (0..=26)
            .map(|i| f64::from(i) / 26.0)
            .map(|u| polar(b.at, b.way + PI + wraps * 1.75 * TAU * u, COILS + 0.22 * u - 0.1))
            .collect();
        wire(fx, LOW + 0.1, &pts, 0.17);
    }
    if dead >= 0.0 {
        fx.star(
            up((b.at.0, b.at.1 - 0.2), MID + 1.0),
            0.9,
            SPARK,
            dead,
            s.seed + b.i as u64,
        );
        for i in 0..3u64 {
            let u = seg(dead, 0.08 + 0.16 * i as f64, 0.75 + 0.16 * i as f64);
            let x = 0.35 * sin(5.0 * u + i as f64);
            fx.puff(
                up((b.at.0 + x, b.at.1 - 0.9 - 1.6 * u), MID + 1.0 + u),
                0.5,
                SMOKE,
                u,
                s.seed + 30 + i,
            );
        }
    }
    fx.pose(
        b.ball,
        Pose {
            glow: 1.0 * on,
            white: 0.35 * on,
            off: (0.06 * sin(s.t * 80.0) * on, 0.05 * sin(s.t * 93.0) * on),
            size: 1.0 + 0.08 * on,
            ..Pose::REST
        },
    );
}

// ---- YOUR OWN SIZE

/// How small the ball gets, and the two tugs that do it: beats after the hit.
const SMALL: f64 = 0.52;
const TUGS: [f64; 2] = [1.0, 2.0];

/// How far over its ball the lasso goes round.
const OVER: f64 = 2.3;

/// The noose lying round `c`, `r` out, `flat` across its way (1 a circle), its long side toward `an`.
fn noose(fx: &mut Fx, h: f64, c: P, r: f64, flat: f64, an: f64, turn: f64) {
    let pts: Vec<P> = (0..=28)
        .map(|i| f64::from(i) * TAU / 28.0 + turn)
        .map(|a| off(c, an, r * cos(a), flat * r * sin(a)))
        .collect();
    wire(fx, h, &pts, 0.22);
}

fn lasso(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let hit = s.blows.first();
    let c = hit.map_or(touch, |b| b.at);
    let grown = pop(s.on(-4.0, -3.5));
    if s.b < -2.0 {
        // round and round over its head
        let spin = TAU * (s.b + 4.0);
        let r = 2.0 * grown + 0.7 * s.on(-3.0, -2.0);
        let o = polar((s.me.0, s.me.1 - OVER * grown), spin, 0.4);
        noose(fx, HIGH, o, r, 0.42 + 0.08 * sin(spin), 0.22 * sin(spin), 1.5 * spin);
        let hold = off(o, 0.0, 0.7 * r * cos(spin), 0.3 * r * sin(spin).abs());
        let hand = (s.me.0 + 0.3 * cos(spin), s.me.1 - 0.85);
        wire(fx, HIGH - 0.1, &curve(hand, (hand.0, hand.1 - 0.9), hold, 8), 0.17);
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), spin, 0.16),
                roll: 10.0 * sin(spin),
                ..Pose::REST
            },
        );
        return;
    }
    let from = polar(s.me, way, 0.9);
    if s.age < 0.0 {
        let u = s.on(-2.0, 0.0);
        let p = along((s.me.0, s.me.1 - OVER), c, eo(u) * 0.35 + 0.65 * u);
        let h = lerp(HIGH, MID + 0.8, u * u) + 2.5 * bump(u);
        let r = lerp(2.7, 2.0, u * u * u);
        noose(fx, h, p, r, lerp(0.45, 1.0, u), way * u, 7.0 * u);
        let tail = off(p, way, -r, 0.0);
        let d = angle(from, tail);
        let rope: Vec<P> = (0..=14)
            .map(|i| f64::from(i) / 14.0)
            .map(|v| off(along(from, tail, v), d, 0.0, 0.7 * sin(v * 7.0 - 9.0 * s.t) * bump(v)))
            .collect();
        wire(fx, h - 0.3, &rope, 0.2);
        return;
    }
    // on: tight; then two tugs, and the big one is not so big
    let tug = |b: f64| fade(s.since(b), 0.35);
    let pull = tug(TUGS[0]).max(tug(TUGS[1])).max(0.7 * fade(s.age, 0.25));
    let gone = ei(s.on(2.9, 3.6));
    let small = shrunk(s.b.max(0.0));
    let ends = polar(c, way + PI, 1.12 * small);
    let far = along(ends, from, gone);
    let d = angle(from, far);
    let slack = 0.9 * (1.0 - pull) * (1.0 - s.on(-0.1, 0.0) * 0.4);
    let rope: Vec<P> = (0..=14)
        .map(|i| f64::from(i) / 14.0)
        .map(|v| {
            off(
                along(from, far, v),
                d,
                0.0,
                slack * bump(v) * (0.6 + 0.4 * sin(3.0 * s.t)),
            )
        })
        .collect();
    if gone < 0.97 {
        wire(fx, MID + 0.6, &rope, 0.2);
    }
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), way, -0.9 * pull),
            squash: 0.18 * pull,
            way,
            ..Pose::REST
        },
    );
    for (i, b0) in TUGS.into_iter().enumerate() {
        let since = s.since(b0);
        if hit.is_some_and(|b| stands(s, b)) {
            // eek
            for j in 0..6 {
                let a = f64::from(j) * TAU / 6.0 + 0.4 * i as f64;
                let u = seg(since, 0.0, 0.28);
                if u > 0.0 && u < 1.0 {
                    let q = |r: f64| polar(c, a, r - 0.9 * eo(u));
                    fx.band(
                        MID + 1.0,
                        [(q(2.9), 0.03), (q(2.2), 0.14 * (1.0 - u) + 0.03)],
                        WHITE,
                        0.4,
                        true,
                        1.0,
                    );
                }
            }
        }
    }
    if hit.is_none() && gone < 0.97 {
        noose(fx, LOW, touch, 1.6 * (1.0 - gone), 0.7, way, 0.0);
    }
}

/// How big the ball is `b` beats after the noose went on.
fn shrunk(b: f64) -> f64 {
    let one = eo(seg(b, TUGS[0], TUGS[0] + 0.16));
    let two = eo(seg(b, TUGS[1], TUGS[1] + 0.16));
    lerp(lerp(1.0, 0.76, one), SMALL, two)
}

/// What a ball so treated wears: itself, half its size, in the noose, in the place it filled before; until it has shot, and
/// then it pops up again like a cork.
fn tiny(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Weak {
        return;
    }
    let b = w.age / w.beat;
    let small = shrunk(b);
    let (size, back) = match w.ended {
        None => (small, 0.0),
        Some(gone) => (lerp(SMALL, 1.0, pop(seg(gone, 0.25, 0.5))), seg(gone, 0.25, 0.4)),
    };
    let since = TUGS
        .iter()
        .map(|&t| (b - t) * w.beat)
        .filter(|&t| t >= 0.0)
        .fold(9.0, f64::min);
    fx.pose(
        w.ball,
        Pose {
            size,
            squash: 0.25 * ring(since, 4.0, 0.4),
            way: 0.0,
            lift: match w.ended {
                Some(gone) => 2.4 * bump(seg(gone, 0.25, 0.6)),
                None => 0.0,
            },
            ..Pose::REST
        },
    );
    if back < 1.0 {
        // where its rim was
        let k = seg(b, TUGS[0], TUGS[0] + 0.3) * (1.0 - back);
        let mut pen = fx.paper();
        for i in 0..10 {
            let a = f64::from(i) * TAU / 10.0 + 0.3 * w.t;
            pen.arc(w.at, 1.0, 0.09, a, a + 0.36, SOOT, 0.75 * k);
        }
        noose(fx, LOW + 0.1, w.at, 1.2 * size * (1.0 - back), 1.0, 0.0, 0.0);
    } else if let Some(gone) = w.ended {
        fx.star(up(w.at, LOW), 2.2, CANARY, gone - 0.4, w.seed);
    }
}

// ---- SMALL WORLD

/// How big the globe is, to its glass.
const GLOBE: f64 = 3.95;

/// The snow globe, its glass round `c`, `k` its size, tipped by `tip`: `front` what lies before the balls in it (the shine
/// on its glass), else what lies behind (its night, its floor, its trees, its base).
fn globe(fx: &mut Fx, c: P, h: f64, k: f64, tip: f64, front: bool) {
    if k <= 0.02 {
        return;
    }
    let r = GLOBE;
    let mut t = Tool::new(Place::facing(up(c, h), tip).scaled(k, k));
    // the cap of the ball below the height `y`
    let below = |y: f64, hill: f64| -> Vec<P> {
        let x = (0.95f64 * 0.95 * r * r - y * y).sqrt();
        let a = angle((0.0, 0.0), (x, y));
        let arc = (0..=14)
            .map(|i| lerp(-PI - a, a, f64::from(i) / 14.0))
            .map(|a| polar((0.0, 0.0), a, 0.95 * r));
        let line = (1..10)
            .map(|i| 1.0 - f64::from(i) / 5.0)
            .map(|u| (u * x, y + hill * (1.0 - u * u) + 0.12 * sin(9.0 * u)));
        arc.chain(line).collect()
    };
    if front {
        for (a0, a1, d, w) in [
            (1.95, 2.7, 0.88, 0.13),
            (2.82, 2.95, 0.88, 0.13),
            (-0.95, -0.55, 0.9, 0.08),
        ] {
            let arc = |d: f64, rev: bool| {
                (0..=6)
                    .map(move |i| f64::from(if rev { 6 - i } else { i }) / 6.0)
                    .map(move |u| polar((0.0, 0.0), lerp(a0, a1, u), d * r))
            };
            let shine: Vec<P> = arc(d, false).chain(arc(d - w * 0.5, true)).collect();
            t.slab(&shine, WHITE).glass(0.75);
        }
        fx.tool(t);
        return;
    }
    // the night in it (a tool of its own: glass lies over all else in one)
    let mut night = Tool::new(Place::facing(up(c, h - 0.1), tip).scaled(k, k));
    night.oval((0.0, 0.0), r, r, hex(0x3a68b4)).glass(0.62);
    fx.tool(night);
    // the base: striped, with a brass plate
    t.slab(
        &[
            (-0.62 * r, -0.78 * r),
            (0.62 * r, -0.78 * r),
            (0.86 * r, -1.36 * r),
            (-0.86 * r, -1.36 * r),
        ],
        SOOT,
    );
    for i in 0..5 {
        let u = |x: f64, y: f64| {
            let half = lerp(0.62, 0.86, (y + 0.78) / -0.58) * r;
            (x * half, y * r)
        };
        let x = -1.0 + 0.4 * f64::from(i);
        t.slab(
            &[u(x + 0.14, -0.84), u(x + 0.34, -0.84), u(x + 0.2, -1.3), u(x, -1.3)],
            CANARY,
        )
        .flat();
    }
    t.bar(-0.3 * r, -1.22 * r, 0.3 * r, -0.98 * r, BRASS).metal();
    t.slab(&below(-0.42 * r, 0.12 * r), hex(0xf2f7ff));
    // fir trees and a little house, far too small for it
    for (x, y, k) in [(-0.72, -0.34, 0.95), (-0.5, -0.38, 0.7), (0.74, -0.36, 0.85)] {
        let q = |a: f64, b: f64| ((x + 0.13 * a * k) * r, (y + 0.16 * b * k) * r);
        t.slab(&[q(-0.2, -0.3), q(0.2, -0.3), q(0.2, 0.2), q(-0.2, 0.2)], hex(0x6a4326));
        for j in 0..3 {
            let y0 = 0.1 + 0.62 * f64::from(j);
            let w = 1.0 - 0.25 * f64::from(j);
            t.slab(&[q(-w, y0), q(w, y0), q(0.0, y0 + 1.0)], hex(0x1f8a4c));
        }
        t.slab(&[q(-0.24, 1.82), q(0.24, 1.82), q(0.0, 2.34)], WHITE).flat();
    }
    let q = |a: f64, b: f64| ((0.48 + 0.13 * a) * r, (-0.4 + 0.13 * b) * r);
    t.slab(&[q(-0.8, 0.0), q(0.6, 0.0), q(0.6, 0.95), q(-0.8, 0.95)], hex(0xd9534a))
        .slab(&[q(-1.05, 0.9), q(0.85, 0.9), q(0.35, 1.7), q(-0.55, 1.7)], WHITE)
        .slab(&[q(-0.35, 0.2), q(0.1, 0.2), q(0.1, 0.65), q(-0.35, 0.65)], CANARY)
        .hot();
    fx.tool(t);
}

/// How far the globe is shoved `b` beats after it came down: it is shaken on one, one and a half, two, two and a half.
fn shaken(s: &Strike) -> P {
    let shake = |b0: f64, x: f64, y: f64| {
        let u = bump(s.on(b0 - 0.1, b0 + 0.4));
        (x * u, y * u)
    };
    let all = [
        shake(1.0, 1.3, -0.5),
        shake(1.5, -1.3, 0.3),
        shake(2.0, 1.3, 0.4),
        shake(2.5, -0.9, -0.3),
    ];
    all.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1))
}

fn snow_globe(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, _) = shot.at(1.0);
    // so that everybody it hits is well inside (its ring reaches the others an eighth later), and it is no bigger than
    // that takes
    let near = |p: P| dist(p, touch) <= s.reach.max(3.6) + 1.2;
    let hit: Vec<P> = s
        .blows
        .iter()
        .filter(|b| b.slot <= 1 && near(b.at))
        .map(|b| b.at)
        .collect();
    let c = if hit.is_empty() {
        touch
    } else {
        let box_of = hit.iter().fold(((99.0, 99.0), (-99.0, -99.0)), |(lo, hi): (P, P), p| {
            ((lo.0.min(p.0), lo.1.min(p.1)), (hi.0.max(p.0), hi.1.max(p.1)))
        });
        along(box_of.0, box_of.1, 0.5)
    };
    let size = hit
        .iter()
        .map(|&p| (dist(p, c) + 1.5) / GLOBE)
        .fold(0.8, f64::max)
        .min(1.3);
    let hold = (s.me.0 + 1.9 * s.dir(), s.me.1 - 1.4);
    if s.age < 0.0 {
        // a little one: it shows it round, shakes it, and throws it
        let u = s.on(-2.0, 0.0);
        let wag = |b0: f64, k: f64| k * bump(s.on(b0, b0 + 0.45));
        let x = wag(-3.4, 0.7) + wag(-3.0, -0.7) + wag(-2.6, 0.7);
        let p = along((hold.0 + x, hold.1), c, lerp(u, u * u, 0.4));
        let over = 14.0 * bump(u);
        let k = lerp(0.3 * pop(s.on(-4.0, -3.6)), size, u * u);
        let tip = 0.35 * x + s.dir() * TAU * eio(u);
        let at = (p.0, p.1 - 0.12 * over);
        let h = MID + 1.5 + over;
        globe(fx, at, h, k, tip, false);
        flakes(fx, s, at, h + 0.1, k);
        globe(fx, at, h + 0.2, k, tip, true);
        return;
    }
    // it stands over them: shaken, and shaken again; then up it goes
    let gone = ei(s.on(3.0, 3.7));
    let o = shaken(s);
    let at = (c.0 + o.0, c.1 + o.1 - 3.0 * gone);
    let k = size * (1.0 + 0.05 * ring(s.age, 3.0, 0.4)) * (1.0 - gone);
    let tip = 0.09 * o.0;
    globe(fx, at, LOW, k, tip, false);
    flakes(fx, s, at, MID + 2.4, k);
    globe(fx, at, MID + 2.6, k, tip, true);
    for b in s.blows.iter().filter(|b| b.landed() && !b.popped) {
        // whoever is in it tumbles about with the snow
        let wild = eo(s.on(0.9, 1.1)) * (1.0 - eio(s.on(2.7, 3.2)));
        let own = 2.0 * b.i as f64;
        let tumble = (
            1.1 * wild * sin(7.0 * (s.t + own)) + 1.25 * o.0,
            0.8 * wild * sin(9.0 * (s.t + own) + 1.0) + 1.25 * o.1,
        );
        fx.pose(
            b.ball,
            Pose {
                off: if near(b.at) { tumble } else { (0.0, 0.0) },
                roll: 720.0 * eio(s.on(0.9, 2.9)),
                lift: 1.2 * wild,
                ..Pose::REST
            },
        );
    }
}

/// The flakes in the globe round `c`, `k` its size: they fall slowly, and whirl when it is shaken.
fn flakes(fx: &mut Fx, s: &Strike, c: P, h: f64, k: f64) {
    if k <= 0.05 {
        return;
    }
    let wild = if s.age < 0.0 {
        1.0
    } else {
        fade(s.age, 0.5).max(s.on(0.9, 1.1)) * (1.0 - 0.6 * s.on(2.6, 3.0))
    };
    for i in 0..60u64 {
        let own = rnd(s.seed, 600 + i);
        let a = TAU * rnd(s.seed, 700 + i) + s.t * lerp(0.4, 9.0, wild) * (0.5 + own);
        let r = GLOBE * 0.9 * rnd(s.seed, 800 + i).sqrt() * (0.85 + 0.15 * sin(3.0 * s.t + 9.0 * own));
        let (p, w) = (polar(c, a, r * k), (0.07 + 0.09 * own) * k.max(0.45));
        // (whirling they are drawn out along their way)
        let tail = polar(c, a - 0.12 * wild, r * k);
        fx.band(h, [(tail, 0.6 * w), (p, w)], WHITE, 1.0, false, 1.0);
    }
}

/// What it leaves: a round of snow on the page, trodden in the middle.
fn snow(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first() else { return };
    let k = s.on(3.0, 3.8);
    if k <= 0.0 {
        return;
    }
    let white = hex(0xe9eef8);
    let mut pen = fx.paper();
    for i in 0..26u64 {
        let a = i as f64 * TAU / 26.0;
        let d = 2.6 + 0.9 * rnd(s.seed, 40 + i);
        pen.disc(polar(m.at, a, d), 0.35 + 0.35 * rnd(s.seed, 70 + i), white, 0.7 * k);
    }
    pen.ring(m.at, 2.5, 0.9, white, 0.7 * k);
    for i in 0..14u64 {
        let p = polar(m.at, TAU * rnd(s.seed, 90 + i), 2.1 * rnd(s.seed, 110 + i).sqrt());
        pen.disc(p, 0.12 + 0.12 * rnd(s.seed, 130 + i), white, 0.8 * k);
    }
}

// ---- 33 CENTIMETRES

/// Half the ruler's width.
const WIDE: f64 = 0.72;
/// The beats on which it is bent back a notch more, and how far.
const NOTCHES: [(f64, f64); 3] = [(-3.3, 0.36), (-2.6, 0.66), (-1.9, 0.92)];
/// When it is let go.
const GOES: f64 = -0.24;

/// Which way it is bent back: to the side of the way where the page is wider.
fn bends(s: &Strike, way: f64) -> f64 {
    let far = |k: f64| {
        let p = off(s.me, way, 5.0, 5.0 * k);
        p.1.min(s.page.1 - p.1).min(p.0).min(s.page.0 - p.0)
    };
    if far(1.0) > far(-1.0) { 1.0 } else { -1.0 }
}

/// The ruler from `from`, toward `way`, `long`, its tip bent aside by the angle `bent`: the middle of it and its angle,
/// from its end in the hand to its tip.
fn blade(from: P, way: f64, long: f64, bent: f64) -> Vec<(P, f64)> {
    let n = 33;
    let mut p = from;
    let mut out = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let u = i as f64 / n as f64;
        let a = way + bent * (0.35 + 1.1 * u);
        out.push((p, a));
        p = polar(p, a, long / n as f64);
    }
    out
}

/// The ruler itself: canary, with thirty-three ticks along one edge.
fn wooden(fx: &mut Fx, line: &[(P, f64)], h: f64, col: Col) {
    let edge = |k: f64, w: f64| line.iter().map(move |&(p, a)| off(p, a, 0.0, k * w));
    let round = |w: f64| -> Vec<P> {
        let back = edge(-1.0, w).collect::<Vec<_>>();
        edge(1.0, w).chain(back.into_iter().rev()).collect()
    };
    let mut t = Tool::new(Place::page(h));
    t.slab(&round(WIDE), col);
    let strip: Vec<P> = {
        let back = edge(1.0, 0.55 * WIDE).collect::<Vec<_>>();
        edge(1.0, 0.96 * WIDE).chain(back.into_iter().rev()).collect()
    };
    t.slab(&strip, mix(col, WHITE, 0.45)).flat();
    fx.tool(t);
    for (i, &(p, a)) in line.iter().enumerate().skip(1).take(line.len() - 2) {
        let (deep, w) = if i % 5 == 0 { (1.1, 0.07) } else { (0.6, 0.045) };
        let q = |y: f64| (off(p, a, 0.0, WIDE * y), w);
        fx.band(h + 0.001, [q(-0.94), q(-0.94 + deep)], SOOT, 0.0, false, 1.0);
    }
}

fn ruler(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, _) = shot.at(1.0);
    let c = if matches!(shot.on, On::Ball | On::Dome) {
        s.blows.first().map_or(touch, |b| b.at)
    } else {
        touch
    };
    let way = angle(s.me, c);
    let side = bends(s, way);
    let far = dist(s.me, c);
    let long = far + 1.5;
    let from = polar(s.me, way, 0.2);
    // so far aside it touches the ball with its edge
    let touches = side * (1.0 + 0.9 * WIDE) / far * 0.92;
    let mut bent = 0.0;
    for (b, to) in NOTCHES {
        bent = lerp(bent, to, pop(s.on(b, b + 0.28)));
    }
    let strain = 0.012 * sin(s.t * 70.0) * s.on(-3.0, -2.4);
    let falls = eo(s.on(-4.0, -3.75));
    if s.age < 0.0 {
        let goes = ei(s.on(GOES, 0.0));
        let now = lerp(side * bent + strain, touches, goes);
        // (it is laid along the way first, and turned aside to be bent)
        let grown = long * lerp(0.15, 1.0, falls);
        if goes > 0.0 {
            // the way it whips back
            let mut pen = fx.light();
            for i in 0..5 {
                let k = f64::from(i) / 5.0;
                let ghost = blade(from, way, grown, lerp(side * bent, now, k));
                let line: Vec<P> = ghost.iter().step_by(3).map(|q| q.0).collect();
                pen.stroke(&line, 0.05, 0.9, CANARY, 0.35 * k);
            }
        }
        // (its ball sits on its end and holds it down: under the balls till it is let go)
        let h = if goes > 0.0 { MID + 1.0 } else { LOW + 0.2 };
        wooden(fx, &blade(from, way, grown, now), h, CANARY);
        fx.dust(along(s.me, c, 0.6), 2.4, s.since(-3.75) / 0.6, s.seed);
        for (b, _) in NOTCHES {
            // creak
            let u = seg(s.since(b), 0.0, 0.35);
            if u > 0.0 && u < 1.0 {
                let root = blade(from, way, grown, now)[5];
                for j in -1..=1 {
                    let a = root.1 - side * PI / 2.0 + 0.45 * f64::from(j);
                    let q = |r: f64| polar(root.0, a, r + 0.6 * eo(u));
                    fx.band(
                        MID + 2.0,
                        [(q(1.1), 0.12 * (1.0 - u) + 0.03), (q(1.8), 0.04)],
                        WHITE,
                        0.4,
                        true,
                        1.0,
                    );
                }
            }
        }
        fx.pose(
            s.who,
            Pose {
                off: off((0.0, 0.0), way, -0.25 * bent, 0.35 * side * bent),
                roll: side * 25.0 * bent * (1.0 - goes),
                squash: -0.1 * bent,
                way,
                ..Pose::REST
            },
        );
        return;
    }
    // twang: it stands in the air, humming, slower and slower
    let hum = fade(s.age, 1.35);
    let rest = touches + side * 0.1 * eo(seg(s.age, 0.0, 0.2));
    let wide = 0.26 * hum;
    let swing = wide * cos(TAU * 8.0 * s.age);
    let home = ei(s.on(2.7, 3.5));
    let grown = long * (1.0 - home);
    if grown > 0.3 {
        if hum > 0.02 && home <= 0.0 {
            for i in 0..7 {
                let k = f64::from(i) / 3.0 - 1.0;
                let line = blade(from, way, grown, rest + side * wide * k);
                let line: Vec<(P, f64)> = line
                    .iter()
                    .step_by(3)
                    .enumerate()
                    .map(|(j, q)| (q.0, 0.1 + 0.06 * j as f64))
                    .collect();
                fx.band(LOW, line, CANARY, 0.0, false, 0.4 * hum);
            }
        }
        let held = if s.age <= 0.0 { touches } else { rest + side * swing };
        // (over the ball while it hits it, under everybody when it only hums)
        let h = if s.age < 0.3 { MID + 1.0 } else { LOW + 0.2 };
        wooden(fx, &blade(from, way, grown, held), h, CANARY);
        // brrr: the page hums along
        fx.ripple(c, 9.0 * eo(s.now / 0.8), 0.9, 5.0, 0.35 * hum);
    }
    for b in s.blows.iter().filter(|b| b.landed() && !b.popped) {
        let away = way - side * PI / 2.0;
        let shiver = 0.3 * hum * sin(TAU * 13.0 * s.age);
        fx.pose(
            b.ball,
            Pose {
                off: polar((0.0, 0.0), away, 1.1 * bump(seg(s.age, 0.0, 0.4)) + shiver),
                squash: -0.3 * ring(s.age, 5.0, 0.5),
                way: away,
                roll: 360.0 * eo(seg(s.age, 0.0, 0.7)),
                ..Pose::REST
            },
        );
        if hum > 0.15 {
            let mut pen = fx.light();
            for k in [-1.0, 1.0] {
                for j in 0..2 {
                    let r = 1.5 + 0.45 * f64::from(j) + 0.1 * sin(40.0 * s.t);
                    pen.arc(
                        b.at,
                        r,
                        0.14 * hum,
                        away + k * PI / 2.0 - 0.5,
                        away + k * PI / 2.0 + 0.5,
                        SOOT,
                        0.8 * hum,
                    );
                }
            }
        }
    }
}

/// What it leaves: its ticks, printed along the way it lay.
fn measured(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    let k = eo(s.on(-3.75, -3.4));
    let way = angle(s.me, b.at);
    let far = dist(s.me, b.at);
    let mut pen = fx.paper();
    let n = (far / 0.3) as u32;
    for i in 4..n.saturating_sub(4) {
        let deep = if i % 5 == 0 { 0.7 } else { 0.35 };
        let p = polar(s.me, way, 0.3 * f64::from(i));
        pen.line(
            off(p, way, 0.0, -0.8),
            off(p, way, 0.0, -0.8 + deep),
            0.07,
            INK,
            0.7 * k,
        );
    }
    pen.line(
        off(s.me, way, 1.2, -0.8),
        off(s.me, way, far - 1.2, -0.8),
        0.07,
        INK,
        0.7 * k,
    );
}
