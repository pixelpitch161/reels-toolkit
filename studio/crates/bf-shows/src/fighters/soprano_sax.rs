//! SOPRANO SAX's show ([`Show`]): its four attacks as Bar Fight's page draws them. It does not fight, it keeps hornets, as
//! it does in Boxing; here one can see their faces.
//!
//! - Ordinary, Hornet swarm (homing, split): a fat hornet has its needle ground to a point on a whetstone, turns round and
//!   comes at you backwards, needle first, like a dart. The ball swells up in a throbbing bump; the other three go and look
//!   for somebody else. (Boxing's hornets, new manners.)
//! - LV2, KICK THE HIVE (swarm): it boots a papery nest over everybody's heads; there it breaks like an egg, and honey
//!   comes down on them. Its hornets come home to the honey, a cloud on every hit, and settle as bees do on the men who
//!   hold the world records: a moustache, a goatee, a full beard, Father Christmas's. The nest rolls home, and all the
//!   beards take off after it. (New; Boxing's kick.)
//! - LV3, BUZZ OFF (trap): builder hornets in hard hats drop a wax frame over a ball and build a honeycomb round it, a cell
//!   every eighth; a bar later every lid pops and it hatches. (New.)
//! - LOW, QUEEN (giant): between two rows of guards the crowned queen comes in person, turns round, and sits down on you.
//!   Her needle pins the ball to the page like a butterfly. (Boxing's queen, who only flew past.)

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, SILVER, Shot, Show, Strike, Tool, WHITE, Wear, Worn,
    hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(whetted),
    lv2: Act::new(kick_the_hive).marks(honey).hit(Hit { star: 0.0, ..Hit::FULL }),
    lv3: Act::new(buzz_off).marks(comb_print),
    low: Act::new(queen).marks(pin_hole).hit(Hit { dust: 0.5, ..Hit::FULL }),
    wears: Some(comb),
};

/// A hornet's yellow and black.
const YELLOW: Col = hex(0xffc62a);
const BLACK: Col = hex(0x241a18);
const WING: Col = hex(0xdcecf6);
/// Its keeper's green light.
const GREEN: Col = hex(0x2fe04a);
/// Wax, and the honey in it.
const WAX: Col = hex(0xf0bc48);
const HONEY: Col = hex(0xe8921a);
const RUNNY: Col = hex(0xffb428);
/// A bump a sting leaves, and the plaster on it.
const SORE: Col = hex(0xf0643c);
const PLASTER: Col = hex(0xf6e2c4);
/// The nest's grey paper, light and dark.
const NEST: Col = hex(0xb6a48c);
const NEST_LO: Col = hex(0x84705c);

/// What a hornet has on.
#[derive(Clone, Copy, PartialEq)]
enum Dress {
    /// Nothing.
    Plain,
    /// A hard hat.
    Builder,
    /// A crown and a white collar.
    Queen,
}

/// A long leaf from `root` toward `an`, `long` and `wide` to each side.
fn leaf(root: P, an: f64, long: f64, wide: f64) -> Vec<P> {
    let side = |k: f64| {
        (0..=8).map(move |i| {
            let u = f64::from(i) / 8.0;
            let u = if k > 0.0 { u } else { 1.0 - u };
            off(root, an, long * u, k * wide * sin(PI * (0.25 * u + 0.75 * u * u)))
        })
    };
    side(1.0).chain(side(-1.0)).collect()
}

/// A hornet seen from above, `k` its size (it is 3 long at 1), its head toward `way`; its needle `needle` long.
fn hornet(fx: &mut Fx, at: P3, way: f64, k: f64, t: f64, dress: Dress, needle: f64) {
    if k <= 0.05 {
        return;
    }
    let mut b = Tool::new(Place::facing(at, way).scaled(k, k));
    let flap = sin(t * 88.0 + 7.0 * at.0);
    // its behind: striped, with the needle
    let x = |u: f64| -0.05 - 1.65 * u;
    let wide = |u: f64| 1.16 * (u * (1.0 - u)).max(0.0).sqrt() * (1.18 - 0.35 * u);
    let slice = |u0: f64, u1: f64| -> Vec<P> {
        let at = |i: i32| lerp(u0, u1, f64::from(i) / 7.0);
        let top = (0..=7).map(|i| (x(at(i)), wide(at(i))));
        let low = (0..=7).rev().map(|i| (x(at(i)), -wide(at(i))));
        top.chain(low).collect()
    };
    if needle > 0.0 {
        b.taper(&[(-1.6, 0.0), (-1.68 - needle, 0.0)], 0.13 * k, 0.015 * k, SILVER)
            .metal();
    }
    b.slab(&slice(0.0, 1.0), YELLOW);
    for (u0, u1) in [(0.2, 0.37), (0.5, 0.66), (0.79, 0.97)] {
        b.slab(&slice(u0, u1), BLACK).flat();
    }
    // its chest, its head, two cross eyes, its feelers
    b.oval((0.28, 0.0), 0.5, 0.45, BLACK);
    for side in [-1.0, 1.0] {
        b.rod((1.1, 0.14 * side), (1.55, 0.42 * side), 0.05 * k, BLACK)
            .dot((1.55, 0.42 * side), 0.09 * k, BLACK);
    }
    b.oval((0.9, 0.0), 0.4, 0.48, YELLOW);
    for side in [-1.0, 1.0] {
        b.oval((1.02, 0.23 * side), 0.18, 0.2, WHITE)
            .flat()
            .oval((1.1, 0.17 * side), 0.08, 0.09, INK)
            .flat()
            .slab(
                &[
                    (1.24, 0.03 * side),
                    (1.3, 0.12 * side),
                    (1.02, 0.5 * side),
                    (0.94, 0.42 * side),
                ],
                BLACK,
            )
            .flat();
    }
    match dress {
        Dress::Plain => {}
        Dress::Builder => {
            b.oval((0.74, 0.0), 0.36, 0.46, WHITE)
                .bar(0.62, -0.06, 1.12, 0.06, hex(0xff8a1e))
                .flat();
        }
        Dress::Queen => {
            // a white collar with black tips, and the crown
            for i in 0..7 {
                let a = PI / 2.0 + PI * f64::from(i) / 6.0;
                b.dot((0.62 + 0.18 * cos(a), 0.56 * sin(a)), 0.17 * k, WHITE);
            }
            let gold = hex(0xffd24a);
            b.slab(
                &[
                    (0.98, -0.46),
                    (1.82, -0.62),
                    (1.42, -0.28),
                    (1.98, 0.0),
                    (1.42, 0.28),
                    (1.82, 0.62),
                    (0.98, 0.46),
                ],
                gold,
            )
            .bar(0.96, -0.5, 1.16, 0.5, mix(gold, HONEY, 0.5));
            for (y, col) in [(-0.62, GREEN), (0.0, hex(0x52b8ff)), (0.62, GREEN)] {
                b.dot((if y == 0.0 { 1.98 } else { 1.82 }, y), 0.12 * k, col);
            }
        }
    }
    // four wings that go so fast that one sees through them
    for side in [-1.0, 1.0] {
        for (x, long, w, back) in [(0.42, 1.75, 0.42, 0.28), (0.14, 1.25, 0.32, 0.72)] {
            let a = side * (PI / 2.0 + back + 0.3 * flap);
            b.slab(&leaf((x, 0.2 * side), a, long, w), WING).glass(0.5);
        }
    }
    fx.tool(b);
}

/// A bump on the ball at `c`, on its side toward `an`, `k` swollen, `stuck` how far the crossed plasters on it are; it
/// throbs on the beats, `b` the beat.
fn sore(fx: &mut Fx, c: P, an: f64, k: f64, stuck: f64, b: f64) {
    if k <= 0.05 {
        return;
    }
    let throb = fade(b.rem_euclid(1.0), 0.45);
    let r = 0.6 * k * (1.0 + 0.22 * throb);
    let p = polar(c, an, 0.85 + 0.2 * k);
    let mut t = Tool::new(Place::facing(up(p, MID + 0.9), 0.0));
    t.oval((0.0, 0.0), r, r, SORE)
        .oval((-0.4 * r, 0.45 * r), 0.24 * r, 0.17 * r, hex(0xffd2b8))
        .flat();
    if stuck > 0.05 {
        for turn in [0.7, 0.7 + PI / 2.0] {
            let (l, w) = (0.86 * r * stuck, 0.24 * r);
            let q = |x: f64, y: f64| off((0.0, 0.0), turn, x, y);
            t.slab(&[q(-l, -w), q(l, -w), q(l, w), q(-l, w)], PLASTER);
        }
        t.oval((0.0, 0.0), 0.2 * r, 0.2 * r, hex(0xd9b98c)).flat();
    }
    fx.tool(t);
    if throb > 0.0 {
        for i in -1..=1 {
            let a = an + 0.55 * f64::from(i);
            let q = |d: f64| polar(p, a, r + d + 0.5 * (1.0 - throb));
            fx.band(
                MID + 1.0,
                [(q(0.2), 0.09 * throb + 0.02), (q(0.65), 0.04)],
                WHITE,
                0.3,
                true,
                1.0,
            );
        }
    }
}

/// The way home to its keeper from `from`, between the beats `b0` and `b1`, in a bow to the one `side` or the other: where
/// one is on it, and where one looks.
fn home_by(s: &Strike, from: P, b0: f64, b1: f64, side: f64) -> (P, f64) {
    let u = eio(s.on(b0, b1));
    let d = angle(from, s.me);
    let mid = off(along(from, s.me, 0.5), d, 0.0, side * 0.25 * dist(from, s.me));
    along_path(&curve(from, mid, s.me, 16), u)
}

// ---- Hornet swarm: whetted, and backwards

/// How big the leader and the three behind it are.
const LEADER: f64 = 0.95;
const SCOUT: f64 = 0.6;
/// How far from the leader's middle the tip of its needle is.
const TIP: f64 = 2.3 * LEADER;
/// When it lets go of the whetstone and when it comes.
const GROUND: f64 = -1.75;
const COMES: f64 = -1.15;

fn whetted(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let way0 = angle(s.me, shot.at(0.3).0);
    let (touch, way) = shot.at(1.0);
    // the whetstone stands beside the ball, on the way's roomier side
    let side = if rnd(s.seed, 4) > 0.5 { 1.0 } else { -1.0 };
    let stone = off(s.me, way0, 2.1, 0.55 * side);
    let grinds = s.on(-3.3, GROUND);
    whetstone(fx, s, stone, grinds);
    if s.age < 0.0 {
        let out = eo(s.on(-4.0, -3.5));
        // at the stone, its behind on it
        let at_stone = off(stone, way0, 0.75 + TIP * 0.86, 0.0);
        let back = off(at_stone, way0, -0.9 * bump(s.on(COMES - 0.35, COMES + 0.15)), 0.0);
        let goes = ei(s.on(COMES, 0.0));
        let end = off(touch, way, -TIP + 0.45, 0.0);
        // on its way: along the shot's own way from where it stands
        let on_way = shot.at(lerp(0.35, 1.0, goes));
        let there = off(on_way.0, on_way.1, lerp(0.0, 0.45, goes) - TIP * goes, 0.0);
        let p = if goes > 0.0 {
            along(back, along(there, end, goes * goes), eo((goes * 2.5).min(1.0)))
        } else {
            along(s.me, back, out)
        };
        let buzz = (0.06 * sin(s.t * 47.0), 0.06 * sin(s.t * 61.0));
        // it looks away from the stone; then it turns its back on the enemy
        let looks = lerp(way0, way0 + PI, eio(s.on(GROUND, COMES - 0.2)));
        let looks = if goes > 0.0 { on_way.1 + PI } else { looks };
        if goes > 0.0 {
            fx.streaks(up(off(p, looks, 1.3, 0.0), MID), looks + PI, 3.2, 0.7, WHITE, 0.9);
        }
        hornet(
            fx,
            up((p.0 + buzz.0, p.1 + buzz.1), MID + 1.0),
            looks,
            LEADER * pop(s.on(-4.0, -3.5)),
            s.t,
            Dress::Plain,
            0.55 + 0.25 * grinds,
        );
        if s.b > GROUND && s.b < COMES + 0.3 {
            // ... ting! a glint on the point
            let tip = polar(p, looks + PI, TIP + 0.1);
            fx.star(up(tip, MID + 2.0), 0.8, WHITE, s.since(GROUND + 0.35), s.seed);
        }
        for i in 0..3 {
            let (q, w) = scout(s, shot, i);
            hornet(
                fx,
                up(q, MID + 0.6),
                w,
                SCOUT * pop(s.on(-3.8 + 0.2 * f64::from(i), -3.4 + 0.2 * f64::from(i))),
                s.t + f64::from(i),
                Dress::Plain,
                0.4,
            );
        }
        return;
    }
    // in it; a moment later it pulls itself out, plop, and goes home as if nothing had been
    let out = eo(s.on(0.55, 0.9));
    let stuck = off(touch, way, -TIP + 0.45 + 0.1 * ring(s.age, 5.0, 0.4), 0.0);
    let free = off(stuck, way, -1.5 * out, 0.0);
    let (p, w) = if s.b > 1.1 {
        let (p, w) = home_by(s, free, 1.1, 3.2, 1.0);
        (p, lerp(way + PI, w, eo(s.on(1.1, 1.4))))
    } else {
        (free, way + PI)
    };
    hornet(
        fx,
        up(p, MID + 1.0),
        w,
        LEADER * (1.0 - s.on(3.1, 3.4)),
        s.t,
        Dress::Plain,
        0.8,
    );
    for b in &s.blows {
        stung(fx, s, b);
    }
    // the other three: off to the sides, as the rules send them, a look round, and home
    let pieces: Vec<&Shot> = s.shots.iter().filter(|shot| shot.from_hit).collect();
    for i in 0..3usize {
        let k = SCOUT * (1.0 - s.on(3.3, 3.7));
        let (from, w0) = scout(s, shot, i as i32);
        let (q, w) = match pieces.get(i) {
            Some(piece) if piece.gone >= 0.0 => {
                // (round the ball in a wide bow, not over it)
                let side = [-6.0, 7.5, 5.5][i];
                let path = curve(from, off(touch, way, 0.6, side), piece.end(), 20);
                let (q, w) = along_path(&path, piece.u);
                if piece.age > 0.0 {
                    let (h, hw) = home_by(s, q, 1.6, 3.4, i as f64 - 1.0);
                    (
                        h,
                        if s.b > 1.6 {
                            hw
                        } else {
                            w + 2.0 * sin(s.b * PI + i as f64)
                        },
                    )
                } else {
                    (q, w)
                }
            }
            _ => {
                let (h, hw) = home_by(s, from, 0.8 + 0.2 * i as f64, 3.4, i as f64 - 1.0);
                (h, if s.b > 0.8 { hw } else { w0 })
            }
        };
        hornet(fx, up(q, MID + 0.6), w, k, s.t + i as f64, Dress::Plain, 0.4);
    }
}

/// Where the `i`th of the three smaller ones is before the hit: out of the ball, round it, and in a V behind the leader.
fn scout(s: &Strike, shot: &Shot, i: i32) -> (P, f64) {
    let lap = -2.2 + 1.6 * (s.b + 4.0) + TAU * f64::from(i) / 3.0;
    let round = polar(s.me, lap, 1.75 + 0.15 * sin(9.0 * s.t + f64::from(i)));
    let back = [1.6, 2.6, 2.1][i.rem_euclid(3) as usize];
    let side = [-1.3, 0.1, 1.4][i.rem_euclid(3) as usize];
    let goes = ei(s.on(COMES, 0.0));
    let (p, w) = shot.at(lerp(0.0, 1.0, goes));
    let behind = off(p, w, -back - 1.0, side + 0.2 * sin(8.0 * s.t + f64::from(i)));
    let joins = eio(s.on(COMES - 0.2, COMES + 0.55));
    let q = along(round, behind, joins);
    (q, if joins < 0.1 { lap + PI / 2.0 } else { w })
}

/// The knife-grinder's stone at `c`, `k` how far along the grinding is: a wheel in a wooden frame, sparks off its rim.
fn whetstone(fx: &mut Fx, s: &Strike, c: P, k: f64) {
    let there = pop(s.on(-3.8, -3.45)) * (1.0 - ei(s.on(-1.3, -0.9)));
    if there <= 0.05 {
        return;
    }
    let turn = 14.0 * s.t;
    let jolt = 0.05 * sin(s.t * 70.0) * bump(k);
    let mut t = Tool::new(Place::facing(up((c.0, c.1 + jolt), MID + 0.2), 0.0).scaled(there, there));
    t.rod((-0.75, -1.15), (0.0, 0.0), 0.13 * there, hex(0x9a6a3c))
        .rod((0.75, -1.15), (0.0, 0.0), 0.13 * there, hex(0x9a6a3c))
        .oval((0.0, 0.0), 0.95, 0.95, hex(0x9aa0a8))
        .oval((0.0, 0.0), 0.72, 0.72, hex(0xb6bcc4))
        .flat();
    for i in 0..5 {
        let a = turn + f64::from(i) * TAU / 5.0;
        t.rod(
            polar((0.0, 0.0), a, 0.35),
            polar((0.0, 0.0), a, 0.68),
            0.045 * there,
            hex(0x7c838c),
        )
        .flat();
    }
    t.dot((0.0, 0.0), 0.2 * there, hex(0x6a4526));
    fx.tool(t);
    if k > 0.0 && k < 1.0 {
        let Some(shot) = s.shots.first() else { return };
        let way = angle(s.me, shot.at(0.3).0);
        let at = off(c, way, 0.95, 0.0);
        for i in 0..14u64 {
            let own = (s.t * 4.5 + i as f64 / 14.0).fract();
            let a = way + PI / 2.0 + 0.35 * rnd2(s.seed, 20 + i) + 0.5 * own;
            let p = polar(at, a, 0.3 + 3.0 * own);
            let q = polar(at, a, 0.1 + 2.4 * own);
            fx.band(
                MID + 2.0,
                [(q, 0.02), (p, 0.1 * (1.0 - own) + 0.02)],
                hex(0xffe27a),
                0.6,
                false,
                1.0,
            );
        }
        fx.lit(up(at, 2.6), hex(0xffd070), 0.9, 2.2);
    }
}

/// Whether the ball `b` hit is still there: no blow that has landed has popped it.
fn stands(s: &Strike, b: &Blow) -> bool {
    b.landed() && !s.blows.iter().any(|o| o.ball == b.ball && o.popped && o.landed())
}

/// The ball that was stung: up into the air, and down with a bump that throbs.
fn stung(fx: &mut Fx, s: &Strike, b: &Blow) {
    if !stands(s, b) {
        return;
    }
    let jump = seg(b.age, 0.02, 0.42);
    fx.pose(
        b.ball,
        Pose {
            off: (0.08 * sin(s.t * 80.0) * fade(b.age, 0.9), 0.0),
            lift: 4.2 * bump(jump),
            squash: -0.2 * fade(b.age - 0.42, 0.18),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let swells = pop(seg(b.age, 0.06, 0.4)) * (1.0 - eio(s.on(3.0, 3.8)));
    if jump >= 1.0 || b.age < 0.03 {
        sore(fx, b.at, b.way + PI, swells, pop(s.on(1.75, 2.0)), s.b);
    }
}

// ---- KICK THE HIVE

/// The nest at `at`, turned by `roll`, `k` its size: a balloon of grey paper in bands with a dark door.
fn nest(fx: &mut Fx, at: P3, roll: f64, k: f64, looks: f64) {
    if k <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let wide = |y: f64| 1.32 * (1.0 - (y / 1.55) * (y / 1.55)).max(0.0).sqrt() * (1.0 + 0.12 * y);
    let band = |y0: f64, y1: f64, sag: f64| -> Vec<P> {
        let line = |y: f64, i: i32| {
            let u = f64::from(i) / 5.0 - 1.0;
            (u * wide(y), y - sag * (1.0 - u * u))
        };
        (0..=10)
            .map(|i| line(y1, i))
            .chain((0..=10).rev().map(|i| line(y0, i)))
            .collect()
    };
    let body: Vec<P> = (0..32)
        .map(|i| f64::from(i) * TAU / 32.0)
        .map(|a| (1.32 * cos(a) * (1.0 + 0.12 * 1.55 * sin(a)), 1.55 * sin(a)))
        .collect();
    t.rod((0.0, 1.4), (0.0, 1.8), 0.2 * k, NEST_LO).slab(&body, NEST);
    for (y0, y1) in [(-1.25, -0.95), (-0.6, -0.3), (0.05, 0.35), (0.7, 0.98)] {
        t.slab(&band(y0, y1, 0.22), NEST_LO).flat();
    }
    t.oval((0.12, -0.62), 0.4, 0.44, BLACK).flat();
    if looks > 0.0 {
        // somebody looks out of the door
        for x in [-0.05, 0.27] {
            t.oval((x, -0.58), 0.13 * looks, 0.15 * looks, WHITE)
                .flat()
                .dot((x + 0.03, -0.62), 0.06 * k * looks, INK)
                .flat();
        }
    }
    fx.tool(t);
}

/// Half of the broken nest, its comb to be seen: the half toward `side`.
fn half_nest(fx: &mut Fx, at: P3, roll: f64, side: f64, k: f64) {
    if k <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(side * k, k));
    let mut shell: Vec<P> = (0..=16)
        .map(|i| -PI / 2.0 + f64::from(i) * PI / 16.0)
        .map(|a| (1.32 * cos(a), 1.5 * sin(a)))
        .collect();
    // (torn in zigzags along the middle)
    for i in (1..7).rev() {
        shell.push((if i % 2 == 0 { 0.22 } else { -0.18 }, -1.5 + 3.0 * f64::from(i) / 7.0));
    }
    t.slab(&shell, NEST_LO);
    let inner: Vec<P> = shell.iter().map(|&(x, y)| (0.8 * x + 0.02, 0.8 * y)).collect();
    t.slab(&inner, WAX).flat();
    for (x, y) in [
        (0.28, -0.75),
        (0.28, -0.25),
        (0.28, 0.25),
        (0.28, 0.75),
        (0.7, -0.5),
        (0.7, 0.0),
        (0.7, 0.5),
    ] {
        t.slab(&hexagon((x, y), 0.21), hex(0x9a5c10)).flat();
    }
    fx.tool(t);
}

fn hexagon(c: P, r: f64) -> Vec<P> {
    (0..6)
        .map(|i| polar(c, f64::from(i) * TAU / 6.0 + PI / 6.0, r))
        .collect()
}

/// When the nest is booted, when it breaks over them, and when it rolls home, their beards after it: beats.
const BOOT: f64 = -3.0;
const BREAKS: f64 = -1.0;
const ROLLS: f64 = 2.5;

/// What a beard is made of: brown, a lighter brown for the lip's, and a cream rim that lifts it off the page.
const BRISTLE: Col = hex(0x7a3c16);
const LIP: Col = hex(0xa65a24);
const RIM: Col = hex(0xfff1cc);

/// The four beards, by the cloud that sits down to one.
#[derive(Clone, Copy, PartialEq)]
enum Beard {
    /// A moustache a yard wide, its ends curled up.
    Handlebar,
    /// A pointed tuft on the chin.
    Goatee,
    /// From ear to ear.
    Full,
    /// Father Christmas's, down to the mat and over it.
    Claus,
}

const BEARDS: [Beard; 4] = [Beard::Handlebar, Beard::Goatee, Beard::Full, Beard::Claus];

impl Beard {
    /// What hangs from the chin, in balls round the ball's middle, y up.
    fn chin(self) -> Vec<P> {
        let half: &[P] = match self {
            Beard::Handlebar => &[],
            Beard::Goatee => &[
                (0.0, -0.82),
                (0.44, -0.86),
                (0.62, -1.18),
                (0.44, -1.3),
                (0.5, -1.66),
                (0.3, -1.7),
                (0.3, -2.1),
                (0.12, -2.04),
                (0.0, -2.62),
            ],
            Beard::Full => &[
                (0.0, -0.62),
                (0.5, -0.56),
                (0.86, -0.15),
                (0.96, 0.28),
                (1.22, 0.22),
                (1.32, -0.32),
                (1.2, -0.42),
                (1.52, -0.98),
                (1.22, -1.05),
                (1.34, -1.6),
                (0.98, -1.54),
                (0.92, -2.05),
                (0.56, -1.86),
                (0.38, -2.36),
                (0.14, -2.04),
                (0.0, -2.46),
            ],
            Beard::Claus => &[
                (0.0, -0.62),
                (0.5, -0.56),
                (0.86, -0.15),
                (0.96, 0.28),
                (1.24, 0.22),
                (1.38, -0.32),
                (1.26, -0.46),
                (1.64, -1.04),
                (1.34, -1.12),
                (1.58, -1.78),
                (1.22, -1.78),
                (1.32, -2.4),
                (0.92, -2.28),
                (0.88, -2.94),
                (0.54, -2.72),
                (0.38, -3.4),
                (0.14, -3.04),
                (0.0, -3.65),
            ],
        };
        let left = half.iter().rev().filter(|p| p.0 > 0.0).map(|&(x, y)| (-x, y));
        half.iter().copied().chain(left).collect()
    }

    /// The right half of what is on the lip, and how thick it is at its root and its end.
    fn lip(self) -> (&'static [P], f64, f64) {
        match self {
            Beard::Handlebar => (
                &[
                    (0.0, -0.46),
                    (0.45, -0.64),
                    (0.95, -0.6),
                    (1.42, -0.28),
                    (1.62, 0.2),
                    (1.42, 0.52),
                    (1.14, 0.36),
                ],
                0.34,
                0.13,
            ),
            Beard::Goatee => (&[(0.0, -0.48), (0.36, -0.54), (0.76, -0.38)], 0.2, 0.07),
            Beard::Full | Beard::Claus => (&[(0.0, -0.46), (0.42, -0.56), (0.9, -0.94)], 0.27, 0.12),
        }
    }

    /// Where its hornets sit.
    fn seats(self) -> Vec<P> {
        let (rows, on_lip): (&[(f64, u32, f64)], &[f64]) = match self {
            Beard::Handlebar => (&[], &[0.22, 0.58]),
            Beard::Goatee => (&[(-1.12, 1, 0.0), (-1.62, 1, 0.0)], &[]),
            Beard::Full => (&[(-1.12, 2, 0.95), (-1.5, 1, 0.0), (-1.62, 2, 0.6)], &[]),
            Beard::Claus => (
                &[
                    (-1.12, 2, 1.05),
                    (-1.45, 1, 0.0),
                    (-1.75, 2, 0.85),
                    (-2.15, 1, 0.0),
                    (-2.45, 2, 0.6),
                    (-2.9, 1, 0.0),
                ],
                &[],
            ),
        };
        let mut out: Vec<P> = Vec::new();
        for &(y, n, x) in rows {
            for i in 0..n {
                let u = if n > 1 {
                    2.0 * f64::from(i) / f64::from(n - 1) - 1.0
                } else {
                    0.0
                };
                out.push((u * x, y + 0.12 * u * u));
            }
        }
        for &u in on_lip {
            let p = along_path(self.lip().0, u).0;
            out.extend([p, (-p.0, p.1)]);
        }
        out
    }
}

/// A small hornet, a few strokes of one, in the tool `t` at `p`, its head toward `way`, `k` its size (0.9 long at 1).
fn mite(t: &mut Tool, p: P, way: f64, k: f64, flap: f64) {
    let q = |x: f64, y: f64| off(p, way, x * k, y * k);
    for side in [-1.0, 1.0] {
        let a = way + side * (2.0 + 0.4 * flap);
        t.taper(
            &[q(0.08, 0.12 * side), polar(q(0.08, 0.12 * side), a, 0.46 * k)],
            0.05 * k,
            0.12 * k,
            hex(0xe6dcc4),
        )
        .flat();
    }
    t.taper(&[q(-0.36, 0.0), q(0.26, 0.0)], 0.19 * k, 0.25 * k, YELLOW);
    for (x, w) in [(-0.3, 0.13), (-0.06, 0.18), (0.18, 0.18)] {
        t.rod(q(x, -w), q(x, w), 0.065 * k, BLACK).flat();
    }
    t.dot(q(0.42, 0.0), 0.15 * k, BLACK).flat();
}

/// Beards that sit on a ball, or on nobody, with the brows over them: each of `on` with how far it has grown, the brows
/// raised by `brows` (left, right), all of it round `at`, turned by `roll`.
fn whiskers(fx: &mut Fx, at: P3, roll: f64, on: &[(Beard, f64)], brows: [f64; 2], t: f64) {
    let Some(most) = on.iter().map(|o| o.1).reduce(f64::max).filter(|&k| k > 0.05) else {
        return;
    };
    let mut b = Tool::new(Place::facing(at, roll));
    let by = |k: f64| move |p: P| (1.06 * p.0 * k, 1.06 * p.1 * k);
    // what hangs from the chin: only the longest that is there, the one before it under it while it grows
    for &(style, k) in on.iter().filter(|o| o.1 > 0.05) {
        let mut pts: Vec<P> = style.chin().into_iter().map(by(k)).collect();
        if pts.is_empty() {
            continue;
        }
        let hair = pts.clone();
        pts.push(pts[0]);
        pts.push(pts[1]);
        b.taper(&pts, 0.12, 0.12, RIM).flat().slab(&hair, BRISTLE);
        // a few strands
        for x in [-0.62f64, -0.22, 0.22, 0.62] {
            let (x, low) = match style {
                Beard::Goatee => (0.4 * x, -1.95),
                Beard::Claus => (1.1 * x, -2.7 + 0.8 * x.abs()),
                _ => (x, -1.9 + 0.5 * x.abs()),
            };
            let line = [(1.5 * x, -1.0), (x, low)].map(by(k));
            b.taper(&line, 0.07, 0.03, hex(0x532509)).flat();
        }
    }
    // what is on the lip: the first one's
    let (style, k) = on[0];
    let (lip, r0, r1) = style.lip();
    for (more, col) in [(0.11, RIM), (0.0, LIP)] {
        for side in [-1.0, 1.0] {
            let pts: Vec<P> = lip.iter().map(|&(x, y)| (side * x * k, y * k)).collect();
            b.taper(&pts, r0 * k + more, r1 * k + more, col);
            if more > 0.0 {
                b.flat();
            }
        }
    }
    // the brows
    for (side, raised) in [(-1.0, brows[0]), (1.0, brows[1])] {
        let q = |x: f64, y: f64| (side * x * most, (y + raised) * most);
        let line = [q(0.2, 0.32), q(0.46, 0.46), q(0.78, 0.3)];
        b.taper(&line, 0.2, 0.16, RIM).flat().taper(&line, 0.12, 0.08, BRISTLE);
    }
    // who sits in it
    for (i, &(style, k)) in on.iter().enumerate() {
        if k < 0.98 {
            continue;
        }
        for (j, p) in style.seats().into_iter().enumerate() {
            let own = (13 * i + j) as f64;
            let way = PI / 2.0 + 0.5 * sin(2.4 * own) + 0.14 * sin(5.0 * t + own);
            mite(&mut b, p, way, SMALL, 0.3 * sin(t * 40.0 + own));
        }
    }
    fx.tool(b);
}

/// How big the small ones are, and how many of them make a cloud.
const SMALL: f64 = 0.66;
const CLOUD: usize = 9;

/// The honey on the ball at `at`: a cap of it over its crown that runs down its sides, `k` how far it has come, `run` how
/// far it has run.
fn glazed(fx: &mut Fx, at: P, k: f64, run: f64) {
    if k <= 0.05 {
        return;
    }
    let slides = ei(seg(run, 0.75, 1.0));
    let mut t = Tool::new(Place::facing(up((at.0, at.1 + 1.6 * slides), MID + 0.3), 0.0).scaled(k, k));
    let (thin, r) = (1.0 - 0.75 * slides, 1.12);
    let mut cap: Vec<P> = (0..=14)
        .map(|i| lerp(0.5, PI - 0.5, f64::from(i) / 14.0))
        .map(|a| (r * cos(a), r * sin(a)))
        .collect();
    for i in 0..=12 {
        let u = f64::from(i) / 6.0 - 1.0;
        cap.push((0.98 * u, 0.62 + 0.16 * (1.0 - u * u) + 0.07 * cos(14.0 * u)));
    }
    let cap: Vec<P> = cap.iter().map(|&(x, y)| (x * thin, (y - 0.6) * thin + 0.6)).collect();
    // the drops first, so that they hang out of the cap
    for (x, y0, long, r) in [
        (-0.99, 0.5, 1.15, 0.16),
        (-0.62, 0.62, 0.3, 0.13),
        (0.3, 0.72, 0.28, 0.12),
        (0.74, 0.6, 0.5, 0.14),
        (1.02, 0.46, 0.8, 0.15),
    ] {
        let y1 = y0 - long * eo(run.min(0.75) / 0.75);
        t.taper(&[(x * thin, y0), (x * thin, y1)], 0.09 * k * thin, r * k * thin, HONEY);
    }
    t.slab(&cap, RUNNY);
    t.rod((-0.62, 0.82), (-0.3, 0.98), 0.07 * k * thin, WHITE)
        .flat()
        .dot((-0.02, 1.0), 0.06 * k * thin, WHITE)
        .flat();
    fx.tool(t);
}

/// Who gets a beard.
struct Face {
    /// Whose it is: nobody's, where a cloud comes and there is no ball.
    ball: Option<usize>,
    at: P,
    /// The beard each cloud that comes here makes, and how long it has been sitting there (negative before).
    on: Vec<(Beard, f64)>,
    /// How long nobody has been behind it: the ball popped, or there was none.
    gone: Option<f64>,
}

/// All that get one, in the order the clouds come.
fn bearded(s: &Strike) -> Vec<Face> {
    let mut out: Vec<Face> = Vec::new();
    for (i, shot) in s.shots.iter().enumerate() {
        let hit = hit_of(s, shot);
        let (ball, at) = (hit.map(|b| b.ball), hit.map_or(shot.at(1.0).0, |b| b.at));
        let one = (BEARDS[i.min(3)], shot.age);
        // (a cloud that comes too late to a ball sits down to the beard that has stayed there)
        match out.iter_mut().find(|f| dist(f.at, at) < 1.6) {
            Some(f) => f.on.push(one),
            None => out.push(Face {
                ball,
                at,
                on: vec![one],
                gone: None,
            }),
        }
    }
    for f in &mut out {
        let since = match f.ball {
            Some(ball) => s.blows.iter().find(|b| b.ball == ball && b.popped).map(|b| b.age),
            None => f.on.first().map(|o| o.1),
        };
        f.gone = since.filter(|&a| a >= 0.0);
    }
    out
}

/// Where the nest breaks: over the middle of them.
fn over(s: &Strike) -> P {
    let on = bearded(s);
    if on.is_empty() {
        return s.to;
    }
    let sum = on.iter().fold((0.0, 0.0), |m: P, f| (m.0 + f.at.0, m.1 + f.at.1));
    (sum.0 / on.len() as f64, sum.1 / on.len() as f64)
}

/// Where its empty shell is from the moment it breaks: the two halves lie on its keeper's side of them, clap shut and roll
/// home. The way it rolls, and how far it has come.
fn shell(s: &Strike, c: P) -> (P, f64) {
    let lies = (c.0 - 4.2 * s.dir(), c.1 + 0.4);
    let u = ei(s.on(ROLLS, 4.1));
    let way = angle(lies, s.me);
    (off(lies, way, dist(lies, s.me) * u, 1.2 * bump(u)), u)
}

fn kick_the_hive(fx: &mut Fx, s: &Strike) {
    let c = over(s);
    let way = angle(s.me, c);
    let first = off(s.me, way, 2.5, 0.0);
    // the kick: it leans back, and lets fly
    let lean = eio(s.on(-3.6, BOOT - 0.12)) * (1.0 - s.on(BOOT - 0.12, BOOT));
    let punt = fade(s.since(BOOT), 0.35);
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), way, -0.9 * lean + 1.0 * punt),
            roll: s.dir() * (-14.0 * lean + 26.0 * punt),
            ..Pose::REST
        },
    );
    if s.b < BOOT {
        let falls = s.on(-4.0, -3.8);
        let h = MID + 7.0 * (1.0 - falls * falls);
        nest(
            fx,
            up((first.0 + 0.07 * sin(s.t * 66.0) * s.on(-3.8, -3.6), first.1), h),
            0.0,
            eo(seg(falls, 0.0, 0.5)),
            pop(s.on(-3.7, -3.45)),
        );
        fx.dust(first, 2.0, s.since(-3.8) / 0.6, s.seed);
    } else if s.b < BREAKS {
        // up and up it goes, over all their heads, and there it stops and looks down
        let u = s.on(BOOT, BREAKS);
        let p = along(first, c, eo(seg(u, 0.0, 0.8)));
        fx.star(
            up(off(first, way, -1.2, 0.0), MID + 0.4),
            1.6,
            GREEN,
            s.since(BOOT),
            s.seed,
        );
        fx.streaks(up(off(p, way, -1.2, 0.0), MID), way, 3.0, 1.1, WHITE, 1.0 - 2.0 * u);
        let shudder = 0.1 * sin(s.t * 60.0) * seg(u, 0.8, 1.0);
        nest(
            fx,
            up((p.0 + shudder, p.1), MID + 0.3 + 5.5 * eo(seg(u, 0.0, 0.5))),
            s.dir() * 2.0 * TAU * eo(seg(u, 0.0, 0.8)),
            1.0 + 0.1 * fade(s.since(BOOT), 0.2),
            0.0,
        );
    } else {
        // it breaks like an egg; its halves lie there, clap shut, and off it rolls
        let u = seg(s.b, BREAKS, BREAKS + 0.55);
        let (lies, rolls) = shell(s, c);
        let shut = ei(s.on(ROLLS - 0.35, ROLLS));
        let home = 1.0 - ei(seg(rolls, 0.8, 1.0));
        if rolls > 0.0 {
            let turn = -s.dir() * 1.1 * dist(lies, shell_lies(s, c));
            nest(
                fx,
                up(lies, MID + 0.2 + 2.0 * bump(seg(rolls, 0.0, 0.12))),
                turn,
                0.9 * home,
                0.0,
            );
        } else {
            for side in [-1.0, 1.0] {
                let bed = (lies.0 + 0.25 * side, lies.1 + 1.75 * side);
                let p = along(
                    along((c.0 + 0.2 * side, c.1), bed, eo(u)),
                    (lies.0 + 0.1 * side, lies.1),
                    shut,
                );
                let h = lerp(MID + 5.8, LOW, u * u);
                let rock = 0.3 * ring(s.since(BREAKS + 0.55), 2.0, 0.8);
                let roll = side * (0.35 + rock) + TAU * side * (1.0 - eo(u));
                half_nest(fx, up(p, h), lerp(roll, 0.0, shut), side, 0.9);
            }
        }
        fx.chips(up(c, MID + 3.0), None, s.since(BREAKS), 1.0, 10, 8.0, NEST, s.seed + 1);
        fx.crown(up(c, MID + 1.0), 3.6, s.on(BREAKS, -0.35), RUNNY, s.seed + 2);
        fx.lit(up(c, 4.0), WAX, 1.0 * fade(s.since(BREAKS), 1.2), 5.5);
    }
    for (i, f) in bearded(s).iter().enumerate() {
        // the honey comes down on them, in thick ropes
        let (head, tail) = (ei(s.on(-0.98, -0.5)), ei(s.on(-0.75, -0.25)));
        if head > tail && f.ball.is_some() {
            let d = angle(c, f.at);
            let top = (f.at.0, f.at.1 - 0.7);
            let path = curve(c, off(along(c, top, 0.5), d, 0.0, 0.8), top, 14);
            let rope: Vec<(P, f64)> = (0..=10)
                .map(|j| lerp(tail, head, f64::from(j) / 10.0))
                .enumerate()
                .map(|(j, u)| (along_path(&path, u).0, 0.12 + 0.034 * j as f64))
                .collect();
            fx.pipe(MID + 2.0, &rope, RUNNY, 0.3);
        }
        if f.ball.is_some() && f.gone.is_none() {
            glazed(fx, f.at, pop(s.on(-0.55, -0.2)), s.on(-0.5, 4.0));
            // the last drop off the chin
            let drop = s.on(3.45, 3.8);
            if drop > 0.0 && drop < 1.0 {
                let y = f.at.1 + 0.9 + 1.1 * drop * drop;
                fx.pipe(MID + 0.5, &[((f.at.0, y), 0.06), ((f.at.0, y + 0.3), 0.16)], RUNNY, 0.3);
            }
        }
        beard(fx, s, i, f);
    }
    swarm(fx, s, first);
}

/// Where the shell lies before it rolls.
fn shell_lies(s: &Strike, c: P) -> P {
    (c.0 - 4.2 * s.dir(), c.1 + 0.4)
}

/// How far a beard has grown whose hit is `age` old: it is there in the very moment of the hit.
fn grown(age: f64) -> f64 {
    pop(seg(age, -0.16, 0.0))
}

/// The `i`th beard, on its ball. If that is gone it stays in the air, and looks about for its owner. When the nest rolls by
/// it takes off after it, still a beard.
fn beard(fx: &mut Fx, s: &Strike, i: usize, f: &Face) {
    let on: Vec<(Beard, f64)> =
        f.on.iter()
            .map(|&(style, age)| (style, grown(age)))
            .filter(|o| o.1 > 0.0)
            .collect();
    if on.is_empty() {
        return;
    }
    let newest = f.on.iter().map(|o| o.1).filter(|&a| a >= 0.0).fold(9.0, f64::min);
    let start = 0.3 * ring(newest, 2.0, 0.5).abs();
    // (one brow goes up: it feels very wise)
    let wise = 0.2 * bump(s.on(1.7, 2.6));
    let mut brows = [start, start + if f.gone.is_none() { wise } else { 0.0 }];
    let (mut p, mut roll, mut h) = (f.at, 0.05 * ring(newest, 3.0, 0.5), MID + 0.7);
    if let Some(gone) = f.gone {
        // nobody there: left? right?
        let b = gone / s.beat;
        let look = -bump(seg(b, 0.5, 1.2)) + bump(seg(b, 1.2, 1.9));
        p.0 += 0.55 * look;
        roll += 0.16 * look;
        brows = [0.12 + 0.2 * bump(seg(b, 0.2, 2.0)); 2];
        p.1 += 0.06 * sin(9.0 * s.t);
    }
    // off, after the nest
    let b0 = ROLLS + 0.1 + 0.16 * i as f64;
    let flies = eio(s.on(b0, 4.05));
    if s.b > b0 - 0.25 {
        let ducks = bump(s.on(b0 - 0.25, b0 + 0.15));
        p.1 += 0.25 * ducks;
    }
    let mut k = 1.0;
    if flies > 0.0 {
        let (to, _) = shell(s, over(s));
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let d = angle(p, to);
        p = off(along(p, to, flies), d, 0.0, side * 1.6 * bump(flies));
        roll += 0.35 * sin(14.0 * s.t + i as f64) * bump(flies.min(0.5));
        h += 3.0 * bump(flies.min(0.6));
        k = 1.0 - ei(seg(flies, 0.75, 1.0));
    }
    let on: Vec<(Beard, f64)> = on.into_iter().map(|(style, g)| (style, g * k)).collect();
    whiskers(fx, up(p, h), roll, &on, brows, s.t);
}

/// The hornets before they sit: the kick has left them hanging in the air, a nest without a nest; then they go after it, a
/// cloud to a shot, each to its own seat.
fn swarm(fx: &mut Fx, s: &Strike, first: P) {
    if s.b < BOOT {
        return;
    }
    let mut m = 0;
    for (i, shot) in s.shots.iter().enumerate() {
        let hit = hit_of(s, shot);
        let style = BEARDS[i.min(3)];
        let (touch, _) = shot.at(1.0);
        let seat = hit.map_or(touch, |b| b.at);
        let leaves = -2.55 + 0.3 * i as f64;
        let lands = shot.age / s.beat;
        if lands >= 0.0 {
            m += CLOUD;
            continue;
        }
        let mut t = Tool::new(Place::page(MID + 1.2));
        let seats = style.seats();
        for j in 0..CLOUD {
            let q = seats[j % seats.len()];
            let own = rnd(s.seed, 400 + m as u64);
            // the nest's shape, filled
            let (r, a) = (
                ((m as f64 + 0.5) / (4.0 * CLOUD as f64)).sqrt().min(1.0),
                2.4 * m as f64,
            );
            let hangs = (first.0 + 1.35 * r * cos(a), first.1 + 1.6 * r * sin(a));
            m += 1;
            let b0 = leaves + 0.25 * own;
            let u = seg(s.b, b0, b0.max(s.b - lands) - 0.03);
            let quiver = (0.07 * sin(s.t * 31.0 + 9.0 * own), 0.07 * sin(s.t * 37.0 + 5.0 * own));
            let (head, way) = shot.at(eio(u));
            let wave = 0.75 * sin(6.0 * s.t + TAU * own) * bump(u);
            let fly = off(head, way, 0.6 * (own - 0.5), wave);
            let p = along((hangs.0 + quiver.0, hangs.1 + quiver.1), fly, eo((3.0 * u).min(1.0)));
            let p = along(p, (seat.0 + q.0, seat.1 - q.1), ei(seg(u, 0.7, 1.0)));
            let looks = if u <= 0.0 { angle(first, over(s)) } else { way };
            let k = SMALL * pop(seg(s.b, BOOT, BOOT + 0.15));
            mite(
                &mut t,
                p,
                looks + 0.3 * sin(7.0 * s.t + j as f64),
                k,
                sin(s.t * 60.0 + j as f64),
            );
        }
        fx.tool(t);
    }
}

/// The hit `shot` lands, if it lands one: at the same moment, on the ball its way ends at.
fn hit_of<'a>(s: &'a Strike, shot: &Shot) -> Option<&'a Blow> {
    let touch = shot.at(1.0).0;
    (s.blows.iter()).find(|b| (b.age - shot.age).abs() < 1e-6 && dist(b.at, touch) < 1.6)
}

/// What it leaves: a puddle of honey round everybody it came down on, and pieces of the comb in it.
fn honey(fx: &mut Fx, s: &Strike) {
    let u = eo(s.on(0.0, 1.5));
    for (i, f) in bearded(s).iter().enumerate() {
        let seed = s.seed + i as u64;
        fx.soak((f.at.0, f.at.1 + 0.5), lerp(1.4, 2.1, u), HONEY, 0.9, seed);
        for j in 0..2u64 {
            let p = polar(f.at, 0.6 + 2.0 * rnd(seed, 90 + j) + 1.2 * j as f64, 1.75);
            fx.paper()
                .poly(&hexagon(p, 0.36 * u), hex(0x9a5c10), 0.9)
                .poly(&hexagon(p, 0.23 * u), WAX, 1.0);
        }
    }
}

// ---- BUZZ OFF

/// A cell of the comb at `c`, `r` out: wax walls, honey in it, `lid` how far its lid is on.
fn cell(t: &mut Tool, c: P, r: f64, lid: f64) {
    t.slab(&hexagon(c, r), WAX)
        .slab(&hexagon(c, 0.76 * r), hex(0x9a5c10))
        .flat()
        .slab(&hexagon((c.0, c.1 - 0.05 * r), 0.7 * r), HONEY)
        .flat();
    if lid > 0.05 {
        t.slab(&hexagon(c, 0.72 * r * lid), hex(0xffdf8e))
            .oval((c.0 - 0.2 * r, c.1 + 0.25 * r), 0.16 * r * lid, 0.1 * r * lid, WHITE)
            .flat();
    }
}

/// The frame round the ball: a hexagon with a hole in it, `r` out.
fn frame(fx: &mut Fx, c: P, h: f64, r: f64) {
    for i in 0..6 {
        let a = |j: i32| polar(c, f64::from(j) * TAU / 6.0 + PI / 6.0, r);
        fx.band(h, [(a(i), 0.24), (a(i + 1), 0.24)], WAX, 0.35, true, 1.0);
    }
}

/// How far the middles of the cells round the ball are from its middle, and how big they are.
const RING: f64 = 2.12;
const CELL: f64 = 1.06;

fn buzz_off(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let caught = s.given.iter().find(|g| g.what == Wear::Left);
    let c = caught.map_or(off(touch, way, 1.0, 0.0), |g| g.at);
    // four of them carry the frame through the air, sagging and heaving
    let out = pop(s.on(-4.0, -3.4));
    let goes = eio(s.on(-3.0, -0.35));
    let hold = off(s.me, way, 2.0, -0.5);
    let u = lerp(0.12, 1.0, goes);
    let p = along(along(s.me, hold, out), shot.at(u).0, eio(s.on(-3.2, -2.2)));
    let p = along(p, c, eio(s.on(-1.0, -0.35)));
    let heave = -0.55 * bump(s.b.rem_euclid(1.0)) * (1.0 - s.on(-0.6, -0.4));
    let p = (p.0, p.1 + heave);
    if s.age < 0.0 {
        let drops = ei(s.on(-0.35, 0.0));
        let h = lerp(MID + 3.4, MID + 0.4, drops);
        frame(fx, p, h, 1.36 * out * (1.0 + 0.25 * (1.0 - drops) * s.on(-1.0, -0.5)));
        for i in 0..4 {
            let a = PI / 4.0 + f64::from(i) * TAU / 4.0;
            let q = polar(p, a, 2.2 * out + 1.4 * drops + 0.1 * sin(9.0 * s.t + f64::from(i)));
            if drops <= 0.0 {
                fx.band(
                    MID + 3.6,
                    [(polar(p, a, 1.3 * out), 0.05), (q, 0.05)],
                    WHITE,
                    0.0,
                    true,
                    1.0,
                );
            }
            hornet(
                fx,
                up(q, MID + 4.0),
                way,
                0.55 * out,
                s.t + f64::from(i),
                Dress::Builder,
                0.3,
            );
        }
        return;
    }
    // wax splashes out from under it
    fx.splash(up(c, MID + 0.3), None, s.age, 0.7, 10, 7.0, HONEY, s.seed + 3);
    if caught.is_none() {
        // nobody in it: it breaks
        fx.chips(up(p, MID), None, s.age, 0.9, 12, 7.0, WAX, s.seed);
        for i in 0..4 {
            let a = PI / 4.0 + f64::from(i) * TAU / 4.0;
            let (q, w) = home_by(s, polar(p, a, 3.0), 0.5, 2.8, f64::from(i) - 1.5);
            hornet(
                fx,
                up(q, MID + 2.0),
                w,
                0.55 * (1.0 - s.on(2.6, 3.0)),
                s.t,
                Dress::Builder,
                0.3,
            );
        }
    }
}

/// The honeycomb a ball sits in: a cell more every eighth, builders at work on it; and when it goes off every lid pops
/// and it hatches.
fn comb(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Left {
        return;
    }
    let b = w.age / w.beat;
    let gone = w.ended;
    let place = |i: usize| polar(w.at, i as f64 * TAU / 6.0, RING);
    let hum = if gone.is_none() {
        let since = b.rem_euclid(1.0);
        0.05 * sin(w.t * 75.0) * fade(since, 0.5) * seg(b, 2.8, 3.2)
    } else {
        0.0
    };
    let grown = |i: usize| {
        let b0 = 0.25 + 0.42 * i as f64;
        pop(seg(b, b0, b0 + 0.18))
    };
    match gone {
        None => {
            let mut t = Tool::new(Place::facing(up((w.at.0 + hum, w.at.1), LOW), 0.0));
            for i in 0..6 {
                let k = grown(i);
                if k > 0.05 {
                    let p = place(i);
                    cell(&mut t, (p.0 - w.at.0, w.at.1 - p.1), CELL * k, eo(seg(b, 2.75, 3.0)));
                }
            }
            fx.tool(t);
            frame(fx, (w.at.0 + hum, w.at.1), MID + 0.3, 1.36 + 0.12 * fade(w.age, 0.2));
            // the builders: each time at the cell that comes next
            for i in 0..3usize {
                let n = (seg(b, 0.0, 2.75) * 6.5) as usize;
                let own = (n + 2 * i) % 6;
                let a = own as f64 * TAU / 6.0;
                let away = eio(seg(b, 2.9, 3.6));
                let r = 3.5 + 0.15 * sin(9.0 * w.t + i as f64) + 7.0 * away;
                let u = (seg(b, 0.0, 2.75) * 6.5).fract();
                let a = a + 0.9 * eio(u);
                let knock = 0.45 * fade(u, 0.3);
                hornet(
                    fx,
                    up(polar(w.at, a, r - knock), MID + 1.4),
                    a + PI * (1.0 - away),
                    0.55 * (1.0 - seg(away, 0.8, 1.0)),
                    w.t + i as f64,
                    Dress::Builder,
                    0.3,
                );
            }
            fx.pose(
                w.ball,
                Pose {
                    off: (hum, 0.0),
                    ..Pose::REST
                },
            );
        }
        Some(gone) => {
            // pop, all at once
            let k = 1.0 - ei(seg(gone, 0.5, 1.0));
            let mut t = Tool::new(Place::facing(up(w.at, LOW), 0.0));
            for i in 0..6 {
                let p = place(i);
                cell(&mut t, (p.0 - w.at.0, w.at.1 - p.1), CELL * k, 0.0);
            }
            fx.tool(t);
            for i in 0..6usize {
                let a = i as f64 * TAU / 6.0;
                let u = eo(seg(gone, 0.0, 0.9));
                let p = polar(w.at, a, RING + 5.0 * u);
                hornet(
                    fx,
                    up(p, MID + 1.0 + 3.0 * bump(u)),
                    a,
                    0.75 * pop(seg(gone, 0.0, 0.12)) * (1.0 - seg(gone, 0.8, 1.05)),
                    w.t + i as f64,
                    Dress::Plain,
                    0.5,
                );
                // its lid, end over end
                let q = polar(w.at, a + 0.35, RING + 3.6 * eo(seg(gone, 0.0, 0.7)));
                let k = 1.0 - seg(gone, 0.5, 0.8);
                if k > 0.05 {
                    let mut lid = Tool::new(
                        Place::facing(up(q, MID + 2.0 + 3.0 * bump(seg(gone, 0.0, 0.7))), 9.0 * gone + a)
                            .scaled(1.0, 0.4 + 0.6 * cos(14.0 * gone).abs()),
                    );
                    lid.slab(&hexagon((0.0, 0.0), 0.72 * CELL * k), hex(0xffdf8e));
                    fx.tool(lid);
                }
            }
            fx.splash(up(w.at, MID + 0.5), None, gone, 0.9, 16, 9.0, HONEY, w.seed);
            fx.lit(up(w.at, 3.0), GREEN, 1.4 * fade(gone, 0.6), 4.5);
        }
    }
}

/// What it leaves: the comb's print in wax.
fn comb_print(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    let k = s.on(3.9, 4.6);
    if k <= 0.0 {
        return;
    }
    let mut pen = fx.paper();
    for i in 0..6 {
        let c = polar(b.at, f64::from(i) * TAU / 6.0, RING);
        pen.poly(&hexagon(c, 0.95), hex(0xb67a1c), 0.55 * k)
            .poly(&hexagon(c, 0.72), hex(0xf6dc9a), 0.8 * k);
    }
    fx.soak(polar(b.at, 0.0, RING), 0.62, HONEY, 0.9 * k, s.seed);
}

// ---- QUEEN

/// How big she is, and how far from her middle the point of her needle is.
const REGINA: f64 = 2.35;
const HER_TIP: f64 = 2.75 * REGINA;
/// When she turns round, and when she sits down.
const TURNS: f64 = -1.5;
const SITS: f64 = -0.45;

fn queen(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let c = if matches!(shot.on, On::Ball | On::Dome) {
        off(touch, way, 1.0, 0.0)
    } else {
        touch
    };
    fx.dim(0.4 * eio(s.on(-4.0, -2.6)) * (1.0 - eio(s.on(2.0, 3.8))));
    let long = dist(s.me, c);
    let line = angle(s.me, c);
    // her guard: four on each side of the way, looking at her as she passes
    for i in 0..8 {
        let (d, side) = (f64::from(i / 2), if i % 2 == 0 { 1.0 } else { -1.0 });
        let place = off(s.me, line, lerp(1.2, (long - 2.6).max(2.4), d / 3.0), side * 3.0);
        let out = eo(s.on(-4.0 + 0.08 * f64::from(i), -3.4 + 0.08 * f64::from(i)));
        let mut p = along(s.me, place, out);
        let mut looks = line - side * PI / 2.0;
        // (a salute: they snap up as she comes by)
        let mut k = 0.62 * out;
        let since = s.since(-3.3 + 0.08 * f64::from(i));
        p = polar(p, looks, 0.35 * fade(since, 0.25));
        // and behind her in a row when she goes
        let goes = eio(s.on(1.4 + 0.12 * f64::from(i), 3.4 + 0.08 * f64::from(i)));
        if goes > 0.0 {
            let door = off(s.me, line, -5.0, 0.0);
            looks = angle(p, door);
            p = along(p, door, goes);
            k *= 1.0 - seg(goes, 0.75, 1.0);
        }
        hornet(fx, up(p, MID + 0.6), looks, k, s.t + f64::from(i), Dress::Plain, 0.4);
    }
    // she: out of the ball, slowly down the row, about turn, and down
    let grows = eo(s.on(-3.6, -2.7));
    let seat = off(c, line, -HER_TIP + 0.3, 0.0);
    let comes = eio(s.on(-3.3, TURNS + 0.5));
    let turn = eio(s.on(TURNS, SITS - 0.15));
    let sits = ei(s.on(SITS, 0.0));
    let wait = off(seat, line, -0.9, 0.0);
    let mut p = along(along(off(s.me, line, 1.0, 0.0), wait, comes), seat, sits);
    let mut looks = line + PI * turn;
    let mut h = lerp(MID + 1.0, MID + 4.0, grows) + 1.6 * bump(s.on(SITS - 0.3, 0.0)) - 2.4 * sits;
    let mut k = REGINA * lerp(0.25, 1.0, grows);
    let mut needle = 1.0;
    if s.age >= 0.0 {
        // she sits. Then up and away, without her needle
        let away = ei(s.on(RISES, 3.0));
        needle = if s.b < RISES { 1.0 } else { 0.0 };
        let door = off(s.me, line, -9.0, 0.0);
        let shuffle = 0.16 * ring(s.age, 3.0, 0.6);
        p = off(seat, line, shuffle, 0.0);
        p = along(p, door, away);
        looks = line + PI;
        h = MID + 1.6 + 4.0 * away;
        k = REGINA * (1.0 + 0.1 * away) * (1.0 - s.on(2.8, 3.1));
    } else {
        fx.pool(p, 3.4 * grows, GREEN, 0.5);
    }
    let hover = (0.1 * sin(s.t * 9.0), 0.12 * sin(s.t * 7.0));
    hornet(
        fx,
        up((p.0 + hover.0, p.1 + hover.1), h),
        looks,
        k,
        0.6 * s.t,
        Dress::Queen,
        needle,
    );
    fx.lit(up(p, 4.0), GREEN, 0.8, 4.5);
    for b in &s.blows {
        pinned(fx, s, b, line);
    }
}

/// When she gets up, without her needle.
const RISES: f64 = 1.1;

/// The ball with her needle through it: nailed down, it turns once round it; and at the end the needle gives, plop. If
/// that ball popped, the needle flies on like a dart, into the one that what is left of the blow hits.
fn pinned(fx: &mut Fx, s: &Strike, b: &Blow, line: f64) {
    let first = &s.blows[0];
    let thrown = b.slot > 0;
    if thrown && (b.ball == first.ball || !first.popped) {
        return;
    }
    let sticks = if thrown { 0.5 * b.slot as f64 } else { RISES };
    let flies = if thrown {
        s.on(sticks.min(RISES + 0.5) - 0.5, sticks)
    } else {
        1.0
    };
    let gone = b.landed() && !stands(s, b);
    let there = if thrown { flies > 0.0 } else { s.b >= RISES };
    let out = ei(s.on(3.2, 3.5));
    if there && !gone && out < 1.0 {
        // the needle, stuck, its thick end up; it swings a little
        let back = if thrown { angle(b.at, first.at) } else { line + PI };
        let a = back + 0.25 * ring(s.since(sticks), 5.0, 1.0);
        let foot = along(first.at, b.at, flies * flies);
        if flies < 1.0 {
            fx.streaks(up(polar(foot, back, 2.6), MID), back, 3.0, 0.5, WHITE, flies);
        }
        let top = polar(foot, a, 2.5);
        let mut t = Tool::new(Place::along(up(foot, MID + 1.0 + 5.0 * out), a));
        let l = dist(foot, top);
        t.taper(&[(0.0, 0.0), (l, 0.0)], 0.03, 0.26, SILVER)
            .metal()
            .dot((l, 0.0), 0.34, YELLOW)
            .oval((l, 0.0), 0.34, 0.12, BLACK)
            .flat();
        fx.tool(t);
    }
    if !b.landed() || gone {
        return;
    }
    let turns = if thrown { sticks } else { 0.4 };
    let spin = eio(s.on(turns, turns + 0.7));
    fx.pose(
        b.ball,
        Pose {
            size: 1.0 - 0.12 * (1.0 - eo(s.on(3.3, 3.6))) * seg(b.age, 0.0, 0.05),
            squash: -0.22 * ring(b.age, 4.0, 0.6),
            way: line,
            roll: 360.0 * spin,
            lift: 1.6 * bump(s.on(3.3, 3.9)),
            ..Pose::REST
        },
    );
}

/// What she leaves: a hole with cracks round it, as from a very big pin.
fn pin_hole(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    if b.landed() {
        fx.cracks(b.at, 2.4, 9, eo(seg(b.age, 0.0, 0.2)), 0.8, s.seed);
        fx.paper().disc(b.at, 0.3, INK, 0.9);
    }
}
