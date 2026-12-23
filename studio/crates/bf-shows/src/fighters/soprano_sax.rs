//! SOPRANO SAX's show ([`Show`]): its four attacks as Bar Fight's page draws them. It does not fight, it keeps hornets, as
//! it does in Boxing; here one can see their faces.
//!
//! - Ordinary, Hornet swarm (homing, split): a fat hornet has its needle ground to a point on a whetstone, turns round and
//!   comes at you backwards, needle first, like a dart. The ball swells up in a throbbing bump; the other three go and look
//!   for somebody else. (Boxing's hornets, new manners.)
//! - LV2, KICK THE HIVE (swarm): it puts a papery nest down before it and boots it over the page like a football. The nest
//!   breaks like an egg, and a cloud of hornets goes round every enemy's head. (Boxing's.)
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
    lv2: Act::new(kick_the_hive).marks(honey),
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

/// When the nest is booted, and when it breaks: beats.
const BOOT: f64 = -3.3;
const BREAKS: f64 = -2.3;

/// Where the nest comes down and breaks: on the way to them, on a free spot of the page.
fn lands(s: &Strike) -> P {
    let to = s.aim.unwrap_or(s.to);
    let c = along(s.me, to, 0.45);
    (c.0.clamp(2.5, s.page.0 - 2.5), c.1.clamp(2.5, s.page.1 - 2.5))
}

fn kick_the_hive(fx: &mut Fx, s: &Strike) {
    let c = lands(s);
    let way = angle(s.me, c);
    let first = off(s.me, way, 2.5, 0.0);
    // the kick: it leans back, and lets fly
    let lean = eio(s.on(-3.8, BOOT - 0.12)) * (1.0 - s.on(BOOT - 0.12, BOOT));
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
        let u = s.on(BOOT, BREAKS);
        let p = along(first, c, eo(u));
        fx.star(
            up(off(first, way, -1.2, 0.0), MID + 0.4),
            1.6,
            GREEN,
            s.since(BOOT),
            s.seed,
        );
        fx.streaks(up(off(p, way, -1.2, 0.0), MID), way, 3.0, 1.1, WHITE, 1.0 - u);
        nest(
            fx,
            up(p, MID + 0.3 + 6.5 * bump(u)),
            s.dir() * 2.0 * TAU * u,
            1.0 + 0.1 * fade(s.since(BOOT), 0.2),
            1.0,
        );
    } else {
        // it breaks like an egg, and lies there
        let u = eo(s.on(BREAKS, BREAKS + 0.4));
        let k = 1.0 - ei(s.on(3.3, 4.0));
        let rock = 0.25 * ring(s.since(BREAKS), 3.0, 0.8);
        for side in [-1.0, 1.0] {
            half_nest(
                fx,
                up((c.0 + side * (0.15 + 0.95 * u), c.1), 0.5),
                side * (0.45 * u + rock),
                side,
                k,
            );
        }
        fx.chips(up(c, MID), None, s.since(BREAKS), 1.0, 10, 8.0, NEST, s.seed + 1);
        fx.lit(up(c, 3.0), GREEN, 1.6 * fade(s.since(BREAKS), 0.7), 4.5);
    }
    if s.b < BREAKS - 0.05 {
        return;
    }
    for (i, shot) in s.shots.iter().enumerate() {
        cloud(fx, s, shot, i, c);
    }
}

/// The hit `shot` lands, if it lands one: at the same moment, on the ball its way ends at.
fn hit_of<'a>(s: &'a Strike, shot: &Shot) -> Option<&'a Blow> {
    let touch = shot.at(1.0).0;
    (s.blows.iter()).find(|b| (b.age - shot.age).abs() < 1e-6 && dist(b.at, touch) < 1.6)
}

/// A cloud of hornets out of the broken nest, along its shot's way, round its ball's head, and back into the nest.
fn cloud(fx: &mut Fx, s: &Strike, shot: &Shot, i: usize, c: P) {
    let b0 = BREAKS + 0.12 * i as f64;
    let land = hit_of(s, shot);
    let (touch, _) = shot.at(1.0);
    let hit = land.map(|b| b.at);
    let stays = 1.7 * s.beat;
    for j in 0..4u64 {
        let own = rnd(s.seed, 400 + 10 * i as u64 + j);
        // (two clouds on one ball go round between each other)
        let phase = TAU * (j as f64 / 4.0 + 0.125 * (i % 2) as f64 + 0.1 * own);
        let wave = (0.75 * sin(7.0 * s.t + 9.0 * own), 0.6 * sin(9.0 * s.t + phase));
        // out of the nest and on to the shot's way
        let joins = eo(s.on(b0 + 0.05 * j as f64, b0 + 1.0));
        let (head, way) = shot.at((shot.u - 0.04 * j as f64).max(0.0));
        let fly = along(c, head, joins);
        let fly = (fly.0 + wave.0 * joins, fly.1 + wave.1 * joins);
        let w_fly = if joins < 1.0 { angle(c, head) } else { way };
        let after = shot.age;
        let (p, w) = if let Some(at) = hit.filter(|_| shot.u > 0.86 && after < stays) {
            // they part before the ball; round and round it; and now and then one stabs, behind first
            let a = phase + 9.0 * after;
            let stab = bump(((after * 4.0 + own) % 1.0) * 2.0) * seg(after, 0.0, 0.1);
            let ring = polar(at, a, 2.0 - 0.45 * stab);
            let u = eo(seg(shot.u, 0.86, 1.0));
            (along(fly, ring, u), if stab > 0.25 { a } else { a + PI / 2.0 })
        } else if after <= 0.0 {
            (fly, w_fly + 0.4 * sin(8.0 * s.t + phase))
        } else {
            let u = eio(seg(after, stays + 0.05 * j as f64, stays + 0.8));
            if let Some(at) = hit {
                (
                    along(polar(at, phase + 9.0 * after.min(stays), 2.0), c, u),
                    angle(at, c),
                )
            } else {
                // nobody there any more: they sit down in a row, like birds on a wire, and look about
                let seat = (touch.0 + 0.1 * own, touch.1 - 0.35 - 0.72 * j as f64);
                let sits = along(fly, seat, eo(seg(after, 0.0, 0.25)));
                let looks = -PI / 2.0 + 0.45 * sin(3.0 * s.t + 2.0 * j as f64);
                (along(sits, c, u), if u > 0.0 { angle(seat, c) } else { looks })
            }
        };
        let home = 1.0 - seg(after, stays + 0.7, stays + 0.85);
        // (who sits keeps its wings still)
        let flaps = if hit.is_none() && after > 0.25 && after < stays {
            0.02
        } else {
            s.t + own
        };
        let k = 0.5 * pop(s.on(b0 + 0.05 * j as f64, b0 + 0.3 + 0.05 * j as f64)) * home;
        hornet(fx, up(p, MID + 0.8 + 0.3 * own), w, k, flaps, Dress::Plain, 0.45);
    }
    if let Some(b) = land.filter(|b| stands(s, b)) {
        let on = 1.0 - seg(b.age, stays - 0.2, stays);
        for j in 0..5u64 {
            let own = (b.age * 3.0 + j as f64 / 5.0).fract();
            let a = TAU * rnd(s.seed, 500 + j) + 5.0 * b.age;
            if on > 0.0 {
                fx.puff(up(polar(b.at, a, 1.4 + 0.6 * own), MID), 0.6, WHITE, own, s.seed + j);
            }
        }
        fx.pose(
            b.ball,
            Pose {
                off: (0.14 * sin(s.t * 70.0) * on, 0.1 * sin(s.t * 83.0) * on),
                ..Pose::REST
            },
        );
        for (j, (a, big)) in [(-1.1, 0.95), (2.5, 0.75), (0.75, 0.6)].into_iter().enumerate() {
            let at = 0.12 + 0.22 * j as f64;
            let k = big * pop(seg(b.age, at, at + 0.25)) * (1.0 - eio(s.on(3.2, 3.9)));
            let stuck = pop(seg(b.age, stays, stays + 0.2));
            sore(fx, b.at, a, k, stuck, s.b + 0.3 * j as f64);
        }
    }
}

/// What it leaves: the nest's honey on the paper, and the pieces of its comb in it.
fn honey(fx: &mut Fx, s: &Strike) {
    let u = eo(s.on(BREAKS, 0.5));
    if u <= 0.0 {
        return;
    }
    let c = lands(s);
    fx.pool(c, 2.6 * u, HONEY, 0.25);
    fx.soak(c, 2.9 * u, HONEY, 0.95, s.seed);
    fx.soak((c.0 + 1.6, c.1 + 1.2), 1.1 * u, HONEY, 0.8, s.seed + 1);
    for i in 0..5u64 {
        let p = (c.0 + 2.0 * rnd2(s.seed, 90 + i), c.1 + 1.2 * rnd2(s.seed, 95 + i));
        let h = hexagon(p, 0.42 * u);
        fx.paper()
            .poly(&h, hex(0x9a5c10), 0.9)
            .poly(&hexagon(p, 0.28 * u), WAX, 1.0);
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
