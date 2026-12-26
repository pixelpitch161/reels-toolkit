//! SOPRILLO SAX's show ([`Show`]): its four attacks as Bar Fight's page draws them. It is thirty-three centimetres long,
//! afraid of nobody, and fights with a loose cable and what is in a school bag.
//!
//! - Ordinary, Live wire (straight, chain): a striped live wire that nobody holds thrashes about and goes from one of you
//!   to the next, until the fuse goes. By turns: it winds itself round you, and you light up like a light bulb, screw base
//!   and all: a string of coloured fairy lights; or your hair stands on end, in pink, turquoise and green (you never had
//!   any); or, wound up in cable, you are a magnet, and all the cutlery of the bar flies at you, at last a frying pan with
//!   the egg still in it. (Boxing's live wire, and what it does to a glass ball.)
//! - LV2, YOUR OWN SIZE (weaker): a washing machine comes down over the enemy, whose glass door is just as big as that is.
//!   One red sock flies in at the door, click; it is washed, it is spun, and the whole machine hops about as they do; and
//!   out comes what everybody has done to a jumper once: tiny, and pink. So it stays until it has shot. (New; that it is
//!   shrunk to the soprillo's own size is Boxing's.)
//! - LV3, SMALL WORLD (big ring): it puts you in a snow globe and shakes it. (New.)
//! - LOW, 33 CENTIMETRES (trick): a school ruler as long as the page is bent back, creak, creak, creak, and let go: twang.
//!   There was a paper aeroplane lying on it, which has the last word. (New; in Boxing it is a speck one hardly sees.)

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2,
    seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, BRASS, BRASS_LO, Blow, Col, Fx, HIGH, Hit, INK, LOW, MID, On, P3, Place, Pose, SMOKE, Shot, Show, Strike,
    Tool, WHITE, Wear, Worn, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(live_wire),
    lv2: Act::new(washed).marks(wet).hit(Hit { star: 0.0, ..Hit::FULL }),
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

/// The bare end of the cable at `p`: its strands, splayed like a broom, and what they spit.
fn bare(fx: &mut Fx, s: &Strike, p: P, way: f64, k: f64) {
    let copper = hex(0xffa845);
    let mut t = Tool::new(Place::along(up(p, MID + 0.9), way).scaled(k, k));
    t.bar(-0.3, -0.24, 0.04, 0.24, SOOT);
    for i in -3..=3 {
        let u = f64::from(i) / 3.0;
        let (long, a) = (1.0 - 0.3 * u.abs(), 1.05 * u);
        let bend = polar((0.02, 0.13 * u), 0.55 * a, 0.45 * long);
        t.taper(
            &[(0.0, 0.13 * u), bend, polar(bend, a, 0.5 * long)],
            0.06 * k,
            0.035 * k,
            copper,
        )
        .metal();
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

// ---- Live wire: a string of fairy lights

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
    let kind = s.nth % 3;
    // (lamps want it dark; hair and cutlery want to be seen)
    let dark = if kind == 0 { 0.3 } else { 0.1 };
    fx.dim(dark * eio(s.on(-4.0, -3.0)) * (1.0 - eio(s.on(fuse, fuse + 0.8))));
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
    for (i, &b) in lit.iter().enumerate() {
        match kind {
            0 => bulb(fx, s, b, fuse),
            1 => frizz(fx, s, b, i, fuse),
            _ => magnet(fx, s, b, i + 1 == lit.len(), fuse),
        }
    }
    // what is left in the cable runs home, and does it to its owner too
    if kind == 1 && s.b > fuse + 0.1 {
        let k = pop(s.on(fuse + 0.1, fuse + 0.35)) * (1.0 - ei(s.on(3.5, 3.9)));
        tuft(fx, s.me, 0.8 * k, CANARY, 0, s.t, 0.0, s.seed + 9);
    }
}

/// How far from the ball the cable's coils lie.
const COILS: f64 = 1.3;

/// A ball that has come on: coils of cable round it, a screw base under it, coloured light all round; until the fuse goes.
fn bulb(fx: &mut Fx, s: &Strike, b: &Blow, fuse: f64) {
    if !stands(s, b) {
        if b.landed() && b.popped {
            burnt_out(fx, s, b);
        }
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
        screw(&mut t);
        fx.tool(t);
    }
    coils(fx, b, gone);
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

/// The cable wound round the ball `b` hit, until it is `gone`.
fn coils(fx: &mut Fx, b: &Blow, gone: f64) {
    let wraps = eo(seg(b.age, 0.0, 0.16)) * (1.0 - gone);
    if wraps > 0.05 {
        let pts: Vec<P> = (0..=26)
            .map(|i| f64::from(i) / 26.0)
            .map(|u| polar(b.at, b.way + PI + wraps * 1.75 * TAU * u, COILS + 0.22 * u - 0.1))
            .collect();
        wire(fx, LOW + 0.1, &pts, 0.17);
    }
}

/// What a bulb that has burst leaves on its mat: its screw base, over on its side, a jag of glass in it, and a wisp of smoke.
fn burnt_out(fx: &mut Fx, s: &Strike, b: &Blow) {
    let k = pop(seg(b.age, 0.15, 0.4)) * (1.0 - ei(s.on(3.5, 3.9)));
    if k < 0.05 {
        return;
    }
    let rolls = 1.9 + 0.5 * ring(b.age - 0.4, 2.0, 0.7);
    let mut t = Tool::new(Place::facing(up((b.at.0, b.at.1 + 0.3), LOW), rolls).scaled(1.25 * k, 1.25 * k));
    let mut jag: Vec<P> = vec![(0.72, 0.0)];
    jag.extend((0..=6).map(|i| {
        let x = 0.72 - 0.24 * f64::from(i);
        (x, if i % 2 == 0 { 0.95 } else { 0.35 })
    }));
    jag.push((-0.72, 0.0));
    t.slab(&jag, lamp(s, b.i));
    t.taper(&[(-0.3, 0.0), (-0.12, 0.6), (0.12, 0.3), (0.3, 0.75)], 0.05, 0.04, SOOT)
        .flat();
    screw(&mut t);
    fx.tool(t);
    for i in 0..3u64 {
        let u = seg(b.age, 0.4 + 0.3 * i as f64, 1.2 + 0.3 * i as f64);
        let x = 0.3 * sin(5.0 * u + i as f64);
        fx.puff(
            up((b.at.0 + x, b.at.1 - 0.4 - 1.8 * u), MID + 1.0),
            0.5,
            SMOKE,
            u,
            s.seed + i,
        );
    }
}

/// A lamp's screw base on the page of `t`, its rim at 0, its foot below.
fn screw(t: &mut Tool) {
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
}

// ---- Live wire, the second time: hair on end

/// The hair nobody knew they had.
const HAIR: [Col; 3] = [hex(0xff4f9e), hex(0x25cfe0), hex(0xa4e62c)];

/// A head of hair behind the ball at `at`, `k` of its size: three cuts by `cut` (one tall flame, a cloud of curls, spikes all
/// round). It trembles as long as there is current in it; `limp` (0 to 1) lets it hang.
#[allow(clippy::too_many_arguments)]
fn tuft(fx: &mut Fx, at: P, k: f64, col: Col, cut: usize, t: f64, limp: f64, seed: u64) {
    if k < 0.05 {
        return;
    }
    let live = 1.0 - limp;
    // (a point of it by its angle from straight up and its way out)
    let o = |a: f64, r: f64| polar((0.0, 0.0), PI / 2.0 - a, r);
    let mut h = Tool::new(Place::facing(up(at, LOW), 0.0));
    if cut % 3 == 1 {
        // curls: a ring of them outside, a ring inside
        for (n, r, big, round) in [(9, 2.25, 0.62, 1.95), (7, 1.45, 0.72, 1.7)] {
            for i in 0..n {
                let u = 2.0 * f64::from(i) / f64::from(n - 1) - 1.0;
                let shakes = 0.05 * live * sin(83.0 * t + 1.9 * f64::from(i));
                let r = lerp(1.0, lerp(r + shakes, 0.62 * r + 0.3, limp), k);
                let a = round * u * (1.0 + 0.2 * limp);
                let c = if i % 2 == 0 { col } else { mix(col, WHITE, 0.28) };
                h.dot(o(a, r), big * (0.4 + 0.6 * k) * (1.0 - 0.2 * limp), c);
            }
        }
    } else {
        // locks: the longest in the middle, and in front of the others
        let (n, mid, side, round, fat) = if cut.is_multiple_of(3) {
            (9, 4.3, 2.0, 0.95, 0.52)
        } else {
            (9, 3.1, 2.7, 1.75, 0.46)
        };
        let mut locks: Vec<i32> = (0..n).collect();
        locks.sort_by_key(|i| -(2 * i - n + 1).abs());
        for i in locks {
            let u = 2.0 * f64::from(i) / f64::from(n - 1) - 1.0;
            let j = f64::from(i);
            let a = round * u + 0.07 * live * sin(88.0 * t + 2.1 * j) + 0.06 * rnd2(seed, i as u64);
            let long = lerp(mid, side, u.abs()) * (1.0 + 0.05 * live * sin(71.0 * t + 1.3 * j));
            let r = lerp(1.0, long, k);
            // (what hangs falls outward and down)
            let hang = |v: f64| {
                let up_ = o(a, 0.6 + (r - 0.6) * v);
                let down = o(a + (1.6 * u.signum() - 0.4 * a) * v.min(1.0), 1.05 + 0.55 * v);
                along(up_, down, limp)
            };
            let c = if i % 2 == 0 { col } else { mix(col, WHITE, 0.3) };
            h.taper(&[hang(0.0), hang(0.35), hang(0.7), hang(1.0)], fat, 0.05, c);
        }
    }
    fx.tool(h);
    // its fringe, over the ball's brow
    let mut f = Tool::new(Place::facing(up(at, MID + 0.6), 0.0));
    let low = 0.66 - 0.35 * limp;
    f.slab(
        &[
            o(-0.95, 1.02),
            o(-0.5, 1.2),
            o(0.0, 1.28),
            o(0.5, 1.2),
            o(0.95, 1.02),
            (0.5, low),
            (0.3, low + 0.3),
            (0.08, low - 0.06),
            (-0.14, low + 0.3),
            (-0.42, low + 0.02),
        ],
        col,
    );
    fx.tool(f);
}

/// A ball whose hair stands on end: up it shoots at the touch of the wire, and stands there and trembles; when the fuse goes it
/// hangs. Of a ball that is gone its hair is left, and sinks on the empty mat.
fn frizz(fx: &mut Fx, s: &Strike, b: &Blow, i: usize, fuse: f64) {
    if !b.landed() {
        return;
    }
    let here = stands(s, b);
    let col = HAIR[(i + s.seed as usize) % HAIR.len()];
    let cut = i + s.seed as usize / 3;
    let dead = s.since(fuse);
    let grows = 0.5 + 0.5 * pop(seg(b.now, 0.0, 0.14));
    let off_ = 1.0 - ei(s.on(3.4, 3.8));
    if !here {
        // (it hangs in the air for a moment, looks for its head, and comes down)
        let falls = ei(seg(b.age, 0.35, 0.75));
        let at = (b.at.0, b.at.1 - 0.5 * (1.0 - falls) + 0.4 * falls);
        tuft(fx, at, grows * off_, col, cut, s.t, falls, s.seed + i as u64);
        fx.dust(at, 1.6, seg(b.age, 0.75, 1.2), s.seed);
        return;
    }
    let on = if dead < 0.0 { 1.0 } else { 0.0 };
    let limp = eio(seg(dead, 0.0, 0.3));
    tuft(fx, b.at, grows * off_, col, cut, s.t, limp, s.seed + i as u64);
    if on > 0.0 {
        // static: it jumps from tip to tip
        let tick = (s.t * 20.0) as u64;
        for j in 0..3u64 {
            let a = -PI / 2.0 + 1.5 * rnd2(s.seed + tick, 7 * j + i as u64);
            let p = polar(b.at, a, 2.7);
            let side = if j % 2 == 0 { 0.3 } else { -0.3 };
            let line = [(0.0, 0.0, 0.1), (0.4, side, 0.1), (0.55, -side, 0.08), (1.0, 0.0, 0.02)];
            let line = line.map(|(u, y, w)| (off(p, a, 1.3 * u, y), w));
            fx.band(MID + 1.0, line, SPARK, 0.5, true, 1.0);
        }
        fx.lit(up(b.at, 3.0), SPARK, 0.8, 3.0);
    }
    if dead >= 0.0 {
        for j in 0..3u64 {
            let u = seg(dead, 0.05 + 0.16 * j as f64, 0.75 + 0.16 * j as f64);
            let x = 0.35 * sin(5.0 * u + j as f64);
            let p = up((b.at.0 + x, b.at.1 - 1.4 - 1.6 * u), MID + 1.0 + u);
            fx.puff(p, 0.55, SMOKE, u, s.seed + 30 + j);
        }
    }
    fx.pose(
        b.ball,
        Pose {
            glow: 0.5 * on,
            white: 0.3 * on * fade(b.age, 0.5),
            off: (0.07 * sin(s.t * 80.0) * on, 0.05 * sin(s.t * 93.0) * on),
            squash: -0.16 * bump(seg(dead, 0.0, 0.4)),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

// ---- Live wire, the third time: a magnet

/// Polished, and where it is not.
const STEEL: Col = hex(0xe4ebf3);
const STEEL_LO: Col = hex(0x8a96ab);
const COPPER: Col = hex(0xe9833c);

/// A thing out of the bar's drawer along the page of `t`, its working end at 0, its handle out to about 2.5.
fn cutlery(t: &mut Tool, what: usize) {
    match what % 5 {
        0 => {
            // a fork
            for i in 0..3 {
                let y = 0.3 * (f64::from(i) - 1.0);
                t.taper(&[(0.0, y), (0.9, y)], 0.07, 0.1, STEEL).metal();
            }
            t.slab(
                &[
                    (0.75, -0.4),
                    (1.05, -0.38),
                    (1.35, -0.12),
                    (1.35, 0.12),
                    (1.05, 0.38),
                    (0.75, 0.4),
                ],
                STEEL,
            )
            .metal();
            t.taper(&[(1.3, 0.0), (1.9, 0.0), (2.6, 0.0)], 0.12, 0.24, STEEL)
                .metal();
        }
        1 => {
            // a knife
            t.slab(
                &[(0.0, 0.05), (0.25, 0.3), (1.35, 0.3), (1.35, -0.16), (0.1, -0.16)],
                STEEL,
            )
            .metal();
            t.bar(1.32, -0.24, 2.6, 0.26, hex(0xc4362f));
            t.dot((1.65, 0.0), 0.07, STEEL)
                .flat()
                .dot((2.25, 0.0), 0.07, STEEL)
                .flat();
        }
        2 => {
            // a spoon
            t.taper(&[(1.0, 0.0), (1.8, 0.0), (2.6, 0.0)], 0.1, 0.24, STEEL).metal();
            t.oval((0.6, 0.0), 0.62, 0.45, STEEL).metal();
            t.oval((0.6, 0.0), 0.4, 0.27, STEEL_LO).flat();
        }
        3 => {
            // a corkscrew
            let turns: Vec<P> = (0..=12)
                .map(|i| f64::from(i) / 12.0)
                .map(|u| (1.5 * u, 0.26 * sin(TAU * 2.5 * u) * (0.4 + 0.6 * u)))
                .collect();
            t.taper(&turns, 0.06, 0.1, STEEL).metal();
            t.rod((1.45, 0.0), (2.0, 0.0), 0.1, STEEL).metal();
            t.bar(1.9, -0.85, 2.4, 0.85, hex(0xd9a05a));
        }
        _ => {
            // a spanner
            t.taper(&[(0.7, 0.0), (2.5, 0.0)], 0.2, 0.2, STEEL).metal();
            t.slab(
                &[
                    (0.0, 0.52),
                    (0.55, 0.55),
                    (0.95, 0.2),
                    (0.95, -0.2),
                    (0.55, -0.55),
                    (0.0, -0.52),
                    (0.05, -0.2),
                    (0.42, -0.18),
                    (0.42, 0.18),
                    (0.05, 0.2),
                ],
                STEEL,
            )
            .metal();
            t.dot((2.5, 0.0), 0.34, STEEL)
                .metal()
                .dot((2.5, 0.0), 0.15, SOOT)
                .flat();
        }
    }
}

/// Where there is room round the ball at `c` for things that stick out of it: the best `n` ways of nine.
fn room(s: &Strike, c: P, n: usize) -> Vec<f64> {
    let mut ways: Vec<(f64, f64)> = (0..9)
        .map(|i| 0.35 + TAU * f64::from(i) / 9.0)
        .map(|a| {
            let p = polar(c, a, 2.6);
            let near = (s.foes.iter().chain(&s.mates))
                .map(|f| dist(f.at, p))
                .fold(3.2, f64::min);
            // (at its upper right stands the number)
            let number = if cos(a + PI / 4.0) > 0.85 { 1.6 } else { 0.0 };
            (near - number, a)
        })
        .collect();
    ways.sort_by(|x, y| y.0.total_cmp(&x.0));
    ways.truncate(n);
    ways.into_iter().map(|w| w.1).collect()
}

/// A ball wound up in live cable is a magnet: whatever is of steel in the bar flies at it and sticks, clink, clink, and at the
/// `last` one a frying pan arrives with the egg still in it. The fuse goes, and all of it drops; but the egg.
fn magnet(fx: &mut Fx, s: &Strike, b: &Blow, last: bool, fuse: f64) {
    let gone = b.landed() && !stands(s, b);
    let popped = s
        .blows
        .iter()
        .find(|o| o.ball == b.ball && o.popped && o.landed())
        .map(|o| o.age);
    let drops = popped.map_or(s.since(fuse), |p| p.max(s.since(fuse)));
    let on = b.landed() && !gone && drops < 0.0;
    if !gone {
        coils(fx, b, ei(s.on(fuse + 0.45, fuse + 0.8)));
    }
    if on {
        // what it pulls with: rings that run in
        for i in 0..3 {
            let u = (2.2 * s.t + f64::from(i) / 3.0).fract();
            fx.paper()
                .ring(b.at, lerp(4.0, 1.6, u), 0.12 * u, hex(0x3b57d6), 0.8 * bump(u));
        }
    }
    let away = 1.0 - ei(s.on(3.3, 3.75));
    let falls = eo(seg(drops, 0.0, 0.3));
    let ways = room(s, b.at, 5);
    for (j, &a) in ways.iter().enumerate() {
        let sticks = [0.0, 0.0, 0.09, 0.2, 0.32][j];
        let since = b.age - sticks;
        if since < -0.34 || away < 0.05 {
            continue;
        }
        let u = seg(since, -0.34, 0.0);
        let r = lerp(12.0, 1.06, ei(u)) + 0.55 * falls * (0.6 + rnd(s.seed, 60 + j as u64));
        let spins = 10.0 * (1.0 - u) * if j % 2 == 0 { 1.0 } else { -1.0 };
        let quiver = 0.3 * ring(since, 7.0, 0.3) * u;
        let lies = 1.3 * rnd2(s.seed, 70 + j as u64) * falls;
        let h = if u < 1.0 {
            MID + 2.0
        } else {
            lerp(MID + 0.4, LOW - 0.3, falls)
        };
        // (it turns about its middle)
        let mid = polar(b.at, a + 0.4 * lies, r + 1.25);
        let way = a + spins + quiver + lies;
        let mut t = Tool::new(Place::along(up(polar(mid, way, -1.25 * away), h), way).scaled(away, away));
        cutlery(&mut t, j + b.i);
        fx.tool(t);
        if j < 2 && (0.0..0.2).contains(&since) && !gone {
            fx.star(
                up(polar(b.at, a, 1.15), MID + 1.0),
                0.5,
                WHITE,
                since,
                s.seed + j as u64,
            );
        }
    }
    let hit = s.since(fuse - 0.62);
    if last {
        let (bong, egg) = pan(fx, s, b, hit, drops, away);
        if egg && !gone {
            fried(fx, s, b.at, hit, away);
        }
        if !gone && b.landed() {
            fx.pose(
                b.ball,
                Pose {
                    squash: -0.3 * bong,
                    way: 0.0,
                    off: (0.45 * s.dir() * bong, 0.0),
                    ..Pose::REST
                },
            );
        }
    }
    if on {
        fx.pose(
            b.ball,
            Pose {
                glow: 0.5,
                off: (0.05 * sin(s.t * 80.0), 0.04 * sin(s.t * 93.0)),
                ..Pose::REST
            },
        );
    }
}

/// The frying pan, `hit` seconds after it struck the ball `b` hit: from behind the shooter end over end, BONG, and it hangs there
/// until the fuse goes (`drops`). Says how hard the ball feels it now, and whether the egg has left it.
fn pan(fx: &mut Fx, s: &Strike, b: &Blow, hit: f64, drops: f64, away: f64) -> (f64, bool) {
    if hit < -0.5 || away < 0.05 {
        return (0.0, false);
    }
    let d = s.dir();
    let u = seg(hit, -0.5, 0.0);
    let falls = eo(seg(drops.min(hit), 0.0, 0.35));
    let at = (
        b.at.0 - d * (lerp(13.0, 2.42, ei(u)) + 0.5 * falls),
        b.at.1 + lerp(-3.0, 0.25, u) + 0.7 * falls,
    );
    let hum = 0.07 * ring(hit, 14.0, 0.5);
    let way = PI / 2.0 - d * (PI / 2.0 + 0.25) + d * TAU * (1.0 - u) + hum + 0.5 * d * falls;
    let h = if u < 1.0 {
        MID + 3.0
    } else {
        lerp(MID + 0.5, LOW - 0.2, falls)
    };
    let mut t = Tool::new(Place::facing(up(at, h), way).scaled(away, away));
    // (its handle points away from the ball)
    t.taper(&[(0.0, 1.2), (0.0, 3.5)], 0.2, 0.27, SOOT);
    t.dot((0.0, 3.4), 0.11, STEEL).flat();
    t.dot((0.0, 0.0), 1.45, COPPER).metal();
    t.dot((0.0, 0.0), 1.18, hex(0xf6efe2)).flat();
    if hit < 0.0 {
        egg(&mut t, (0.0, 0.0), 0.95);
    }
    fx.tool(t);
    if hit >= 0.0 {
        fx.star(up((b.at.0 - d, b.at.1), MID + 0.9), 1.5, WHITE, hit, s.seed + 44);
        fx.shock(at, 3.6, seg(hit, 0.0, 0.5), COPPER);
    }
    (bump(seg(hit, 0.0, 0.2)), hit >= 0.0)
}

/// The egg it brought: it goes on by itself, turns over once, and flops on the head of the ball at `c`, where it stays.
fn fried(fx: &mut Fx, s: &Strike, c: P, hit: f64, away: f64) {
    let u = seg(hit, 0.0, 0.42);
    let from = (c.0 - 2.4 * s.dir(), c.1 + 0.25);
    let p = along(from, (c.0 - 0.1 * s.dir(), c.1 - 0.62), eio(u));
    let flat = if u < 1.0 {
        (1.0 - 1.6 * bump(u)).abs().max(0.2)
    } else {
        1.0 + 0.25 * ring(hit - 0.42, 5.0, 0.4)
    };
    let mut t = Tool::new(
        Place::facing(up((p.0, p.1 - 1.6 * bump(u)), MID + 1.0 + 1.5 * bump(u)), 0.15).scaled(away, 0.8 * away * flat),
    );
    egg(&mut t, (0.0, 0.0), 0.98);
    fx.tool(t);
}

/// A fried egg at `c`, `r` big.
fn egg(t: &mut Tool, c: P, r: f64) {
    let white: Vec<P> = (0..18)
        .map(|i| (i, f64::from(i) * TAU / 18.0))
        .map(|(i, a)| {
            polar(
                c,
                a,
                r * (0.98 + 0.13 * sin(3.0 * a + 0.7) + if i % 3 == 0 { 0.06 } else { 0.0 }),
            )
        })
        .collect();
    t.slab(&white, hex(0xfdfdf8));
    t.dot((c.0 + 0.08 * r, c.1), 0.42 * r, hex(0xffb81c));
    t.oval((c.0 - 0.06 * r, c.1 + 0.16 * r), 0.12 * r, 0.08 * r, WHITE)
        .flat();
}

// ---- YOUR OWN SIZE

/// How small the ball gets.
const SMALL: f64 = 0.52;
/// The wash, in beats: the machine stands, the sock is thrown, the door shuts, it is spun (a hop on every eighth), the door opens, and the machine
/// is off.
const STANDS: f64 = -3.5;
const SOCK: f64 = -3.0;
const SHUTS: f64 = -2.0;
const HOPS: [f64; 4] = [0.0, 0.5, 1.0, 1.5];
const HOP: f64 = 0.15;
const OPENS: f64 = 2.0;
const LEAVES: f64 = 3.1;

/// The machine's enamel, its drum, what is in it, and the one red sock.
const ENAMEL: Col = hex(0xf6f8fc);
const DRUM: Col = hex(0x18243f);
const WATER: Col = hex(0x4db4f5);
const RED: Col = hex(0xe5322d);
/// What a red sock makes of everybody else in the drum.
const PINK: Col = hex(0xff6fae);

/// The red sock, the middle of it at `at`, turned by `roll`, `k` its size (2.6 long at 1), `limp` how far it lies flat.
fn sock(fx: &mut Fx, at: P3, roll: f64, k: f64, limp: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k * (1.0 - 0.35 * limp)));
    t.slab(
        &[
            (-0.42, 1.2),
            (0.42, 1.2),
            (0.44, 0.1),
            (0.62, -0.16),
            (1.2, -0.34),
            (1.46, -0.62),
            (1.42, -0.98),
            (1.1, -1.16),
            (0.1, -1.18),
            (-0.32, -0.98),
            (-0.48, -0.55),
        ],
        RED,
    )
    .slab(
        &[
            (1.0, -0.28),
            (1.2, -0.34),
            (1.46, -0.62),
            (1.42, -0.98),
            (1.1, -1.16),
            (0.94, -1.16),
        ],
        hex(0xff8f86),
    )
    .slab(
        &[(0.08, -1.17), (-0.32, -0.98), (-0.48, -0.55), (-0.1, -0.62)],
        hex(0xff8f86),
    )
    .bar(-0.54, 0.92, 0.54, 1.36, ENAMEL);
    fx.tool(t);
}

/// How the machine stands: how far it has walked, hop by hop, toward its keeper, how high it is, and how far it is tipped.
fn walks(s: &Strike) -> (P, f64) {
    let (mut x, mut y, mut tip) = (0.0, 0.0, 0.0);
    for (i, b0) in HOPS.into_iter().enumerate() {
        // (in the very moment of the hit it is in the air, and leaning)
        let u = s.on(b0 - HOP, b0 - HOP + 0.42);
        x -= 0.74 * s.dir() * eio(u);
        y -= 0.5 * bump(u);
        tip += if i % 2 == 0 { -0.13 } else { 0.13 } * bump(s.on(b0 - HOP, b0 - HOP + 0.46));
    }
    // it rattles in the slow wash, and once more as it runs down
    let rattle = 0.03 * s.on(-1.0, -0.1) * (1.0 - s.on(-0.1, 0.0)) + 0.06 * bump(s.on(1.65, 2.0));
    ((x + rattle * sin(s.t * 61.0), y), tip)
}

fn washed(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    fx.no_ring();
    fx.no_launch();
    let hit = s.blows.first();
    let c = hit.map_or(shot.at(1.0).0, |b| b.at);
    // its throw: the sock dangles from its rim, swings back, and is off
    let swing = s.on(SOCK - 0.45, SOCK - 0.05);
    let thrown = s.on(SOCK, SHUTS - 0.08);
    let rim = off(s.me, s.way, 0.9, 0.0);
    if thrown <= 0.0 {
        let k = pop(s.on(-4.0, -3.7));
        let wag = 0.35 * sin(s.b * PI * 2.0) + s.dir() * 1.5 * bump(swing);
        sock(
            fx,
            up((rim.0 + 0.7 * sin(wag), rim.1 + 1.1 * cos(wag)), MID + 0.6),
            -wag,
            0.85 * k,
            0.0,
        );
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), s.way, -0.5 * eio(swing)),
                roll: -s.dir() * 20.0 * eio(swing),
                ..Pose::REST
            },
        );
    } else if s.b < SOCK + 0.6 {
        let punch = fade(s.since(SOCK), 0.3);
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), s.way, 0.7 * punch),
                roll: s.dir() * 22.0 * punch,
                ..Pose::REST
            },
        );
    }
    let gone = hit.is_some_and(|b| b.landed() && !stands(s, b));
    let small = hit.is_some_and(|b| s.given.iter().any(|g| g.ball == b.ball && g.what == Wear::Weak));
    machine(fx, s, c, thrown, gone || hit.is_none());
    comes_out(fx, s, c, gone, small);
}

/// The machine round the ball at `c`: down over it, washing, spinning, and off. `thrown` is how far the sock has flown;
/// `empty`: nobody is in it.
fn machine(fx: &mut Fx, s: &Strike, c: P, thrown: f64, empty: bool) {
    let (o, tip) = walks(s);
    let falls = s.on(-3.95, STANDS);
    let up_and_off = s.on(LEAVES, LEAVES + 0.8);
    if up_and_off >= 1.0 {
        return;
    }
    let h = LOW + (HIGH + 2.0) * (1.0 - falls * falls) + 5.0 * ei(up_and_off);
    let at = (c.0 + o.0, c.1 + o.1 - 3.5 * ei(up_and_off));
    let ducks = 0.12 * bump(s.on(LEAVES - 0.35, LEAVES));
    let squat = 0.1 * ring(s.since(STANDS), 3.0, 0.45) + ducks
        - 0.07 * HOPS.iter().map(|&b| bump(s.on(b - HOP, b - HOP + 0.42))).sum::<f64>()
        + 0.1 * HOPS.iter().map(|&b| bump(s.on(b + 0.25, b + 0.42))).sum::<f64>();
    // (it goes slowly smaller: so much white gone at once would be a flash)
    let k = 1.0 - eio(up_and_off);
    // (it stands on its feet: what squats goes down, not together)
    let place = |h: f64| {
        let foot = 2.4 * squat;
        Place::facing(up((at.0, at.1 + foot), h), tip).scaled(k * (1.0 + 0.6 * squat), k * (1.0 - squat))
    };
    fx.dust((c.0, c.1 + 2.3), 3.2, s.since(STANDS) / 0.6, s.seed);
    for (i, b) in HOPS.into_iter().enumerate() {
        fx.dust((at.0, c.1 + 2.4), 2.4, s.since(b + 0.26) / 0.45, s.seed + i as u64);
    }
    // the wash: how high the water stands, the suds, how fast the drum goes
    let water = s.on(SHUTS, -1.0) * (1.0 - s.on(1.75, OPENS + 0.2));
    let suds = (0.25 * s.on(-1.2, -0.5) + 0.75 * eo(s.on(1.05, 1.5))) * (1.0 - s.on(OPENS + 0.3, OPENS + 0.8));
    let spins = s.b >= 0.0 && s.b < 1.8;
    let mut t = Tool::new(place(h));
    t.bar(-1.75, -2.62, -1.05, -2.2, SOOT)
        .bar(1.05, -2.62, 1.75, -2.2, SOOT);
    t.slab(
        &[
            (-2.15, -2.3),
            (-2.0, -2.45),
            (2.0, -2.45),
            (2.15, -2.3),
            (2.15, 2.95),
            (1.9, 3.2),
            (-1.9, 3.2),
            (-2.15, 2.95),
        ],
        ENAMEL,
    )
    .slab(
        &[
            (-2.15, 2.0),
            (2.15, 2.0),
            (2.15, 2.95),
            (1.9, 3.2),
            (-1.9, 3.2),
            (-2.15, 2.95),
        ],
        CANARY,
    )
    .bar(-2.15, -2.05, 2.15, -1.78, CANARY)
    .flat();
    // the drawer for the powder, three lamps that come on as the wash goes, a knob
    t.bar(-1.85, 2.3, -0.75, 2.9, ENAMEL)
        .bar(-1.55, 2.5, -1.05, 2.62, SOOT)
        .flat()
        .bar(-0.45, 2.32, 0.75, 2.88, SOOT)
        .flat();
    for (i, b0) in [SHUTS, -1.0, 0.0].into_iter().enumerate() {
        let on = s.b >= b0 && s.b < OPENS;
        let col = if on { hex(0x8dff6a) } else { hex(0x4a4560) };
        t.dot((-0.17 + 0.32 * i as f64, 2.6), 0.11 * k, col).flat();
    }
    let knob = (1.4, 2.6);
    let points = PI / 2.0 - 1.6 * s.on(SHUTS, OPENS) * PI;
    t.dot(knob, 0.36 * k, ENAMEL)
        .rod(knob, polar(knob, points, 0.26), 0.07 * k, SOOT)
        .flat();
    // the seal, and the drum
    t.oval((0.0, 0.0), 1.62, 1.62, hex(0x8f9aad))
        .oval((0.0, 0.0), 1.38, 1.38, DRUM)
        .flat();
    fx.tool(t);
    if k < 0.3 || falls < 1.0 {
        return;
    }
    let mut front = Tool::new(place(MID + 0.8));
    if water > 0.0 {
        // (rocked by the slow wash, thrown against the rim by the fast one)
        let rock = if spins {
            0.0
        } else {
            0.22 * sin(s.b * PI * 2.0) * s.on(-1.0, -0.6)
        };
        let level = lerp(-1.3, 0.35, water);
        let mut pts: Vec<P> = Vec::new();
        for i in 0..=10 {
            let x = 1.0 - f64::from(i) / 5.0;
            let y = level + rock * x + 0.07 * sin(9.0 * x + 11.0 * s.t);
            let most = (1.0 - x * x).max(0.0).sqrt() * 1.3;
            pts.push((1.3 * x, y.clamp(-most, most)));
        }
        for i in 0..=10 {
            let a = PI + PI * f64::from(i) / 10.0;
            let q = polar((0.0, 0.0), a, 1.3);
            if q.1 < level + rock * q.0 / 1.3 {
                pts.push(q);
            }
        }
        front.slab(&pts, WATER).glass(0.5);
    }
    fx.tool(front);
    if spins {
        // all one blur: the water, and the sock in it
        let fast = 26.0 * s.t;
        let (a0, slow) = (fast, 1.0 - s.on(1.4, 1.8));
        let q = |r: f64, a: f64| {
            let p = polar((0.0, 0.0), a, r);
            place(MID + 0.9).point(p)
        };
        for (r, a, long, w, col) in [
            (1.12, 0.0, 2.2, 0.13, RED),
            (0.82, 2.1, 1.7, 0.09, WHITE),
            (0.5, 4.0, 1.9, 0.08, SPARK),
            (1.0, 3.6, 1.2, 0.08, SPARK),
        ] {
            let line: Vec<(P, f64)> = (0..=8)
                .map(|i| f64::from(i) / 8.0)
                .map(|u| (q(r, -(a0 + a + long * slow * u)), (0.02 + w * u) * slow))
                .collect();
            fx.band(MID + 0.9, line, col, 0.2, false, 0.9);
        }
    } else if thrown >= 1.0 && s.b < 0.0 {
        // the sock goes round once
        let a = -PI / 2.0 + TAU * eio(s.on(-1.6, -0.1));
        let p = place(MID).point(polar((0.0, 0.0), a, 0.86));
        sock(fx, up(p, MID + 0.9), a + 0.6, 0.42, 0.0);
    }
    if suds > 0.02 {
        let mut foam = Tool::new(place(MID + 1.0));
        for i in 0..24u64 {
            let own = rnd(s.seed, 40 + i);
            if own > suds * 1.05 {
                continue;
            }
            let a = 2.4 * i as f64 + if spins { 9.0 * s.t } else { 0.5 * sin(2.0 * s.t) };
            let r = 1.12 * ((i as f64 + 0.5) / 24.0).sqrt();
            // (the first of them swim on the water, along the glass)
            let few = 1.0 - seg(suds, 0.25, 0.4);
            let round = if spins { -20.0 * s.t } else { 0.2 * sin(s.t + own) };
            let swims = polar((0.0, 0.0), -PI / 2.0 + 2.4 * (own / 0.27 - 0.5) + round, 1.08);
            let p = along(polar((0.0, 0.0), a, r), swims, few);
            foam.dot(p, (0.2 + 0.2 * rnd(s.seed, 70 + i)) * (0.7 + 0.5 * suds), WHITE);
        }
        fx.tool(foam);
    }
    // the door, on its hinge
    let shut = ei(s.on(SHUTS - 0.2, SHUTS)) * (1.0 - eo(s.on(OPENS, OPENS + 0.25)));
    let sway = 0.12 * ring(s.since(OPENS + 0.25), 2.0, 0.6);
    let turn = lerp(-0.42 + sway, 1.0, shut);
    // (hinged on the side it walks to, so that the other one is free)
    let hx = -1.6 * s.dir();
    let hinge = |x: f64, y: f64| (hx + (x - hx) * turn, y);
    let mut door = Tool::new(place(MID + 1.1));
    let round = |r: f64| -> Vec<P> {
        (0..=26)
            .map(|i| f64::from(i) * TAU / 26.0)
            .map(|a| hinge(r * cos(a), r * sin(a)))
            .collect()
    };
    door.taper(&round(1.43), 0.22 * k, 0.22 * k, hex(0xc9d2e0)).metal();
    door.slab(&round(1.25), hex(0xd8efff)).glass(0.14);
    let shine: Vec<P> = (0..=6)
        .map(|i| lerp(1.9, 2.9, f64::from(i) / 6.0))
        .map(|a| (1.1 * cos(a), 1.1 * sin(a)))
        .chain(
            (0..=6)
                .rev()
                .map(|i| lerp(1.9, 2.9, f64::from(i) / 6.0))
                .map(|a| (0.92 * cos(a), 0.92 * sin(a))),
        )
        .map(|p| hinge(p.0, p.1))
        .collect();
    door.slab(&shine, WHITE).glass(0.8);
    let grip = hinge(1.62 * s.dir(), 0.0);
    door.rod((grip.0, -0.32), (grip.0, 0.32), 0.13 * k, SOOT);
    fx.tool(door);
    for b in HOPS {
        // and both its sides shake
        let u = s.on(b - 0.05, b + 0.3);
        if u > 0.0 && u < 1.0 {
            for (a, r) in [(0.0, 2.75), (PI, 2.75), (0.0, 3.35), (PI, 3.35)] {
                let line: Vec<(P, f64)> = (-3..=3)
                    .map(|i| a + 0.11 * f64::from(i))
                    .map(|a| (polar(at, a, r + 0.4 * u), 0.11 * (1.0 - u) + 0.02))
                    .collect();
                fx.band(MID + 1.2, line, WHITE, 0.4, true, 1.0);
            }
        }
    }
    // drops fly from the seal at every hop
    for (i, b) in HOPS.into_iter().enumerate() {
        let from = up(at, MID + 1.2);
        fx.splash(
            from,
            None,
            s.since(b),
            0.6,
            8,
            8.0,
            hex(0xa8dcff),
            s.seed + 20 + i as u64,
        );
    }
    // whoever is in it goes along with it, over and over
    let hit = s.blows.first();
    if let Some(b) = hit.filter(|b| !empty && (!b.landed() || stands(s, b))) {
        let slow = 80.0 * sin(PI * s.on(-1.0, 0.0) * 2.0);
        let out = s.b >= OUT;
        fx.pose(
            b.ball,
            Pose {
                off: if out { (0.0, 0.0) } else { o },
                roll: if out { 0.0 } else { slow + 2160.0 * s.on(0.0, 1.8) },
                ..Pose::REST
            },
        );
    }
    // click
    if s.b >= SHUTS && s.b < SHUTS + 0.6 {
        let u = s.on(SHUTS, SHUTS + 0.6);
        for i in -1..=1 {
            let a = if s.dir() > 0.0 { 0.0 } else { PI } + 0.4 * f64::from(i);
            let p = polar(at, a, 1.9 + 0.7 * eo(u));
            let q = polar(at, a, 2.5 + 0.9 * eo(u));
            fx.band(MID + 1.2, [(p, 0.12 * (1.0 - u)), (q, 0.03)], WHITE, 0.4, true, 1.0);
        }
    }
}

/// When what is left of the ball is out of the door.
const OUT: f64 = OPENS + 0.15;

/// The door is open: water, suds, and what is left. A ball hops out, back on its mat, tiny and pink, the sock after it; of one
/// that is `gone` there is a soap bubble with its soul in it; and where nobody was in it, the sock itself has shrunk.
fn comes_out(fx: &mut Fx, s: &Strike, c: P, gone: bool, small: bool) {
    let thrown = s.on(SOCK, SHUTS - 0.08);
    if thrown > 0.0 && thrown < 1.0 {
        // the sock on its way in, end over end
        let Some(shot) = s.shots.first() else { return };
        let (p, way) = shot.at(lerp(thrown, thrown * thrown, 0.5));
        let p = along(p, c, seg(thrown, 0.85, 1.0));
        fx.streaks(up(off(p, way, -1.2, 0.0), MID), way, 2.6, 0.8, WHITE, 0.9);
        let k = 0.85 * (1.0 - 0.5 * seg(thrown, 0.85, 1.0));
        sock(
            fx,
            up(p, MID + 1.4 + 2.5 * bump(thrown)),
            s.dir() * 11.0 * thrown,
            k,
            0.0,
        );
    }
    if s.b < OPENS {
        return;
    }
    let (o, _) = walks(s);
    let door = (c.0 + o.0, c.1);
    let since = s.since(OPENS);
    fx.splash(
        up((door.0, door.1 + 0.8), MID + 0.6),
        Some(PI / 2.0),
        since,
        0.8,
        12,
        7.0,
        hex(0xa8dcff),
        s.seed + 31,
    );
    for i in 0..4u64 {
        // suds tumble out
        let u = seg(since, 0.04 * i as f64, 0.55 + 0.06 * i as f64);
        let p = (
            door.0 + 1.6 * rnd2(s.seed, 90 + i) * eo(u),
            door.1 + 0.9 + 2.0 * eo(u) + 0.3 * i as f64 * u,
        );
        fx.puff(up(p, MID + 0.4), 0.75, WHITE, u, s.seed + i);
    }
    let hit = s.blows.first();
    let nobody = hit.is_none();
    if let Some(b) = hit.filter(|b| stands(s, b) && s.b >= OUT) {
        let u = s.on(OUT, OUT + 0.4);
        // from the door in a bow back to its place, two bounces
        let bounce = 0.35 * bump(s.on(OUT + 0.4, OUT + 0.65));
        fx.pose(
            b.ball,
            Pose {
                off: ((1.0 - u) * o.0, -1.7 * bump(u) - bounce),
                roll: 360.0 * (1.0 - eo(u)),
                squash: -0.25 * fade(s.since(OUT + 0.4), 0.16),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        if !small {
            // (a dome has kept it as it was: it is only clean)
            for (i, (x, y)) in [(-0.7, -0.75), (0.75, -0.3), (-0.2, 0.8)].into_iter().enumerate() {
                let since = s.since(2.5 + 0.3 * i as f64);
                fx.star(
                    up((b.at.0 + x, b.at.1 + y), MID + 1.0),
                    0.8,
                    WHITE,
                    since,
                    s.seed + i as u64,
                );
            }
        }
    }
    if gone && since > 0.0 {
        let u = s.on(OPENS, 3.5);
        let r = 0.85 * pop(s.on(OPENS, OPENS + 0.35));
        // (home, to its own mat)
        let p = along(door, c, eio(u));
        let p = (p.0, p.1 - 0.9 * bump(u) + 0.15 * sin(9.0 * u));
        if u < 1.0 {
            fx.ghost(1 - s.side, up(p, MID + 2.6), 0.62 * r, 0.55);
            let mut t = Tool::new(Place::facing(up(p, MID + 2.8), 0.0));
            t.oval((0.0, 0.0), r, r, hex(0xcdefff)).glass(0.35);
            t.oval((-0.4 * r, 0.42 * r), 0.24 * r, 0.14 * r, WHITE).glass(0.95);
            fx.tool(t);
            fx.band(MID + 2.9, circle(p, r * 1.16), hex(0xbfe9ff), 0.4, true, 1.0);
        } else {
            fx.star(up(p, MID + 2.6), 1.0, WHITE, s.since(3.5), s.seed);
        }
    }
    // the sock: flop. Alone in there it has shrunk itself
    let u = s.on(OPENS + 0.3, OPENS + 0.75);
    if u > 0.0 {
        let lies = (door.0 - 0.6 * s.dir(), c.1 + 3.3);
        let p = along((door.0, door.1 + 0.4), lies, eo(u));
        let k = if nobody { 0.3 } else { 0.8 } * (1.0 - ei(s.on(3.6, 4.0)));
        let h = MID + 0.6 + 1.6 * bump(u) - 1.4 * u;
        sock(fx, up(p, h), 1.2 - 4.0 * (1.0 - u), k, u);
    }
}

/// A round of points at `c`, `r` out, for a band.
fn circle(c: P, r: f64) -> Vec<(P, f64)> {
    (0..=24)
        .map(|i| (polar(c, f64::from(i) * TAU / 24.0, r), 0.07))
        .collect()
}

/// How big the ball is `b` beats after the hit: what goes on in there one does not see for suds.
fn shrunk(b: f64) -> f64 {
    lerp(1.0, SMALL, seg(b, 1.5, 1.8))
}

/// What a ball so treated wears: itself, half its size and pink, in the place it filled before; until it has shot, and then
/// it pops up again like a cork.
fn tiny(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Weak {
        return;
    }
    let b = w.age / w.beat;
    let (size, back) = match w.ended {
        None => (shrunk(b), 0.0),
        Some(gone) => (lerp(SMALL, 1.0, pop(seg(gone, 0.25, 0.5))), seg(gone, 0.25, 0.4)),
    };
    fx.pose(
        w.ball,
        Pose {
            size,
            lift: match w.ended {
                Some(gone) => 2.4 * bump(seg(gone, 0.25, 0.6)),
                None => 0.0,
            },
            ..Pose::REST
        },
    );
    let dyed = seg(b, 1.7, 1.8) * (1.0 - back);
    if dyed > 0.0 {
        let mut t = Tool::new(Place::facing(up(w.at, MID + 0.05), 0.0));
        t.oval((0.0, 0.0), 1.03 * size, 1.03 * size, PINK).glass(0.7 * dyed);
        fx.tool(t);
    }
    if back < 1.0 {
        // where its rim was
        let k = seg(b, 2.6, 3.0) * (1.0 - back);
        let mut pen = fx.paper();
        for i in 0..10 {
            let a = f64::from(i) * TAU / 10.0 + 0.3 * w.t;
            pen.arc(w.at, 1.0, 0.09, a, a + 0.36, SOOT, 0.75 * k);
        }
    } else if let Some(gone) = w.ended {
        fx.star(up(w.at, LOW), 2.2, CANARY, gone - 0.4, w.seed);
    }
}

/// What it leaves: a wet patch where the machine stood, and suds that dry on it.
fn wet(fx: &mut Fx, s: &Strike) {
    let k = s.on(OPENS, OPENS + 0.8);
    if k <= 0.0 {
        return;
    }
    let c = s.blows.first().map_or(s.to, |b| b.at);
    let c = (c.0 - 2.4 * s.dir(), c.1 + 2.5);
    fx.soak(c, 1.9 * eo(k), hex(0x7fa9c9), 0.6, s.seed);
    let mut pen = fx.paper();
    for i in 0..9u64 {
        let p = polar(c, TAU * rnd(s.seed, 200 + i), 1.8 * rnd(s.seed, 220 + i).sqrt());
        pen.disc(p, 0.1 + 0.16 * rnd(s.seed, 240 + i), WHITE, 0.75 * k);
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
        // whoever is in it tumbles about with the snow (once, however often it was hit)
        if s.blows[..b.i].iter().any(|x| x.ball == b.ball && x.landed()) {
            continue;
        }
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
        let line = blade(from, way, grown, now);
        wooden(fx, &line, h, CANARY);
        // (somebody's paper aeroplane lies on it)
        let seat = line[line.len() * 3 / 5];
        folded(
            fx,
            up(seat.0, h + 0.2),
            seat.1 + 0.5 * side,
            0.65 * pop(s.on(-3.6, -3.3)),
            1.0,
        );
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
        // (once a ball, however often it was hit)
        if s.blows[..b.i].iter().any(|x| x.ball == b.ball && x.landed()) {
            continue;
        }
        let away = way - side * PI / 2.0;
        let shiver = 0.3 * hum * sin(TAU * 13.0 * s.age);
        let o = polar((0.0, 0.0), away, 1.1 * bump(seg(s.age, 0.0, 0.4)) + shiver);
        // (tock: the paper aeroplane)
        let poked = if b.i == 0 {
            0.28 * bump(s.on(LANDS, LANDS + 0.3))
        } else {
            0.0
        };
        fx.pose(
            b.ball,
            Pose {
                off: (o.0 - s.dir() * 0.8 * poked, o.1 - 0.6 * poked),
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
    aeroplane(fx, s, c);
}

/// When the paper aeroplane has landed, beats from the one.
const LANDS: f64 = 2.0;

/// The paper aeroplane, seen from above, its nose toward `way`: `k` its size, `banks` how wide its wings look (1 when it lies flat).
fn folded(fx: &mut Fx, at: P3, way: f64, k: f64, banks: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(k, k * banks));
    let wing = |y: f64| [(1.15, 0.0), (-1.0, 0.86 * y), (-0.74, 0.14 * y)];
    t.slab(&wing(1.0), WHITE);
    t.slab(&wing(-1.0), hex(0xd3dff0));
    t.slab(
        &[(1.15, 0.0), (-0.74, 0.15), (-1.05, 0.0), (-0.74, -0.15)],
        hex(0x93a7c8),
    );
    fx.tool(t);
}

/// Somebody had a paper aeroplane lying on that ruler. When all is over it comes sailing in, goes once round the ball at `c`,
/// and sticks in it with its nose; where nobody is left, or nobody was, it lands on the mat.
fn aeroplane(fx: &mut Fx, s: &Strike, c: P) {
    let u = s.on(0.6, LANDS);
    let k = 0.95 * (1.0 - ei(s.on(3.1, 3.5)));
    if u <= 0.0 || k < 0.05 {
        return;
    }
    let d = s.dir();
    let glass = match s.blows.first() {
        Some(b) if !b.popped && b.shielded => 1.7,
        Some(b) if !b.popped => 1.0,
        _ => -0.6,
    };
    let end = polar((0.0, 0.0), 0.62, glass + 0.9);
    let way: Vec<P> = [
        (-9.0, -5.4),
        (-3.6, -4.4),
        (1.4, -4.0),
        (4.6, -2.4),
        (5.0, 0.4),
        (3.5, 2.2),
        end,
    ]
    .iter()
    .map(|p| (c.0 + d * p.0, c.1 + p.1))
    .collect();
    let line = smooth(&way, 6);
    let (p, a) = along_path(&line, u);
    let since = s.since(LANDS);
    let h = MID + 0.7 + 3.0 * (1.0 - eio(u));
    // it banks as it comes round, and quivers when it is stuck
    let banks = 1.0 - 0.5 * bump(seg(u, 0.3, 0.95));
    folded(fx, up(p, h), a + 0.3 * ring(since, 8.0, 0.25), k, banks);
    if u < 1.0 {
        fx.streaks(up(p, h - 0.1), a, 2.4 * bump(u), 0.5, WHITE, 0.7 * bump(u));
    } else if since < 0.2 && glass > 0.0 {
        fx.star(up(polar(p, a, 0.9 * k), h), 0.6, WHITE, since, s.seed + 40);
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
