//! BARI SAX's show ([`Show`]): its four attacks as Bar Fight's page draws them. Everything it owns is iron, hangs from
//! something, and is on its way down.
//!
//! - Ordinary, Wrecking ball (curve, area): a crane's iron ball swings over you. You duck; it swings back, you duck again;
//!   you come up to look, and there it is. Stars go round your head. (Boxing's wrecking ball, with Boxing's timing.)
//! - LV2, GROWL (big ring): an iron guard dog wants you, and its chain is just too short. It barks. It tries again. Then
//!   the peg comes out of the ground. (New.)
//! - LV3, SKANK (off the beat): a Newton's cradle comes down over the way, and you are its last ball. Click, on the
//!   beat; clack, on the and, and you are off; clack, on the next, and you are back. If you are gone, the next iron ball
//!   goes in your place; and if there is somebody behind you, all the way. (New.)
//! - LOW, CABLE SNAP (crash): an iron ball as big as a house dangles over the page, and its cable goes ping, ping, ping.
//!   The cable comes down after it in coils, and a giant magnet fetches the lot as if nothing had happened. (New.)

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    seg, sin,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, INK, LOW, MID, P3, Place, Pose, SILVER, Show, Strike, Tool, WHITE, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(wrecking_ball),
    lv2: Act::new(guard_dog),
    lv3: Act::new(cradle),
    low: Act::new(cable_snap).marks(crater),
    wears: None,
};

/// Iron, light and dark.
const IRON: Col = hex(0x8a91a6);
const IRON_LO: Col = hex(0x5a6176);
/// The stripes of all that hangs: yellow and tar.
const HAZARD: Col = hex(0xf8c21e);
const TAR: Col = hex(0x2b2328);
/// Its own warm red.
const CORAL: Col = hex(0xff765c);
/// The stars one sees.
const CREAM: Col = hex(0xfff0b4);

/// Whom it hits, else where it lands.
fn target(s: &Strike) -> P {
    s.blows
        .first()
        .map_or_else(|| s.shots.first().map_or(s.spot(), |shot| shot.at(1.0).0), |b| b.at)
}

/// A steel cable from `p` to `q`, `w` to each side.
fn cable(fx: &mut Fx, h: f64, p: P, q: P, w: f64) {
    if dist(p, q) > 0.05 {
        fx.band(h, [(p, w), (q, w)], IRON_LO, 0.3, true, 1.0);
    }
}

/// An iron chain along `pts`, its links by turns flat and on edge.
fn chain(fx: &mut Fx, h: f64, pts: &[P]) {
    let long: f64 = pts.windows(2).map(|q| dist(q[0], q[1])).sum();
    let n = (long / 0.44) as u32;
    for i in 0..n {
        let (p, a) = along_path(pts, (f64::from(i) + 0.5) / f64::from(n));
        let (half, w, over) = if i % 2 == 0 {
            (0.24, 0.17, 0.0)
        } else {
            (0.27, 0.075, 0.002)
        };
        fx.band(
            h + over,
            [(polar(p, a, -half), w), (polar(p, a, half), w)],
            IRON,
            0.25,
            true,
            1.0,
        );
    }
}

/// The iron ball at `at`, `r` big, hanging by the eye on its top; `belt` its hazard stripes.
fn iron_ball(fx: &mut Fx, at: P3, r: f64, belt: bool) {
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.bar(-0.16 * r, 0.85 * r, 0.16 * r, 1.16 * r, IRON_LO);
    t.dot((0.0, 1.22 * r), 0.2 * r, IRON).metal();
    t.dot((0.0, 0.0), r, IRON);
    if belt {
        // painted stripes round its middle, bent as it is round
        let x = |u: f64, y: f64| u * (r * r - y * y).max(0.0).sqrt();
        let (y0, y1) = (-0.3 * r, 0.12 * r);
        let bow = |u: f64| -0.12 * r * (1.0 - u * u);
        let round = |u0: f64, u1: f64, skew: f64| -> Vec<P> {
            let q = |u: f64, y: f64| (x(u, y), y + bow(u));
            let low = (0..=6)
                .map(|i| lerp(u0, u1, f64::from(i) / 6.0))
                .map(|u| q(u.clamp(-1.0, 1.0), y0));
            let top = (0..=6)
                .rev()
                .map(|i| lerp(u0, u1, f64::from(i) / 6.0))
                .map(|u| q((u + skew).clamp(-1.0, 1.0), y1));
            low.chain(top).collect()
        };
        t.slab(&round(-1.0, 1.0, 0.0), HAZARD);
        for i in 0..5 {
            let u = -0.98 + 0.4 * f64::from(i);
            t.slab(&round(u, u + 0.19, 0.16), TAR).flat();
        }
    }
    // a gleam and two old dents
    t.oval((-0.42 * r, 0.5 * r), 0.2 * r, 0.11 * r, mix(IRON, WHITE, 0.6))
        .flat();
    t.oval((0.45 * r, 0.42 * r), 0.09 * r, 0.06 * r, IRON_LO).flat();
    t.oval((0.2 * r, -0.62 * r), 0.1 * r, 0.05 * r, IRON_LO).flat();
    fx.tool(t);
}

/// A little star with five points.
fn little_star(fx: &mut Fx, at: P3, r: f64, turn: f64) {
    let pts: Vec<P> = (0..10)
        .map(|i| {
            polar(
                (0.0, 0.0),
                turn + PI / 2.0 + f64::from(i) * TAU / 10.0,
                if i % 2 == 0 { r } else { 0.45 * r },
            )
        })
        .collect();
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.slab(&pts, CREAM);
    fx.tool(t);
}

/// Three stars going round a ball's head, `k` big, and the ball swaying under them.
fn sees_stars(fx: &mut Fx, s: &Strike, b: &Blow, k: f64) {
    if k <= 0.03 {
        return;
    }
    for i in 0..3 {
        let a = 5.2 * s.t + f64::from(i) * TAU / 3.0;
        let h = if sin(a) > 0.0 { MID + 0.8 } else { LOW };
        let p = (b.at.0 + 1.5 * cos(a), b.at.1 - 0.95 + 0.42 * sin(a));
        little_star(fx, up(p, h), 0.42 * k, 1.5 * a);
    }
}

/// The marks of a sound: three wedges out of `p` toward `way`, `u` of their life gone.
fn shouts(fx: &mut Fx, p: P, way: f64, u: f64) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    for j in -1..=1 {
        let a = way + 0.5 * f64::from(j);
        let q = |r: f64| polar(p, a, r + 0.8 * eo(u));
        fx.band(
            MID + 1.5,
            [(q(0.0), 0.05), (q(0.9), 0.2 * (1.0 - u) + 0.03)],
            WHITE,
            0.4,
            true,
            1.0,
        );
    }
}

// ---- Wrecking ball: duck, duck, and up to look

/// How big the crane's ball is.
const BALL: f64 = 1.55;

/// The crane's yellow arm: from over the page's edge to its tip.
fn boom(fx: &mut Fx, tip: P, lean: f64) {
    let root = (tip.0 + lean * 7.0, tip.1 - 7.0);
    let a = angle(root, tip);
    let long = dist(root, tip);
    let mut t = Tool::new(Place::page(HIGH + 0.5));
    let q = |u: f64, side: f64| off(root, a, u * long, side * lerp(0.75, 0.3, u));
    for i in 0..9 {
        let (u, v) = (f64::from(i) / 9.0, f64::from(i + 1) / 9.0);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        t.rod(q(u, side), q(v, -side), 0.07, mix(HAZARD, INK, 0.25));
    }
    for side in [-1.0, 1.0] {
        t.rod(q(0.0, side), q(1.0, side), 0.14, HAZARD);
    }
    t.dot(tip, 0.42, IRON).metal().dot(tip, 0.16, TAR).flat();
    fx.tool(t);
}

fn wrecking_ball(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, _) = shot.at(1.0);
    let hit = s.blows.first();
    let way = angle(s.me, touch);
    let from = (dist(s.me, touch) - 2.6 - BALL).max(3.0);
    let again = from.min(4.9);
    // to and fro: over you, back over you, and on the one it is as low as you are
    let x = if s.b < -2.5 {
        -from
    } else if s.b < -1.5 {
        lerp(-from, 4.3, eio(s.on(-2.5, -1.5)))
    } else if s.b < -0.5 {
        lerp(4.3, -again, eio(s.on(-1.5, -0.5)))
    } else if s.age <= 0.0 {
        -again * cos(PI / 2.0 * s.on(-0.5, 0.0))
    } else {
        -1.7 * bump(s.on(0.0, 1.0)) - 0.8 * bump(s.on(1.0, 1.9)) - 0.3 * bump(s.on(1.9, 2.6))
    };
    let comes = eo(s.on(-4.0, -3.3));
    let goes = ei(s.on(2.5, 3.5));
    let sky = -13.0 * (1.0 - comes + goes);
    let high = if s.age < 0.0 {
        MID + 0.4 + 2.2 * (1.0 - s.on(-0.35, 0.0))
    } else {
        MID + 0.4
    };
    let at = off(touch, way, x - BALL, 0.0);
    let at = (at.0, at.1 - 0.055 * x * x + sky);
    // (past the one that swings it, never over it)
    let at = polar(s.me, angle(s.me, at), dist(s.me, at).max(BALL + 1.2));
    let over = target(s);
    let tip = (over.0, over.1 - 9.5 + sky);
    cable(fx, high - 0.05, tip, (at.0, at.1 - 1.3 * BALL), 0.1);
    iron_ball(fx, up(at, high), BALL, true);
    boom(fx, tip, if over.0 * 2.0 > s.page.0 { 1.0 } else { -1.0 });
    // the push it gets
    let shove = bump(s.on(-2.9, -2.3));
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), way, 0.7 * shove - 0.35 * bump(s.on(-3.4, -2.9))),
            squash: 0.2 * ring(s.since(-2.5), 3.0, 0.4),
            way,
            ..Pose::REST
        },
    );
    if s.b > -2.5 && s.age < 0.0 {
        // the wind of it
        let speed = bump(s.on(-2.5, -1.5)).max(bump(s.on(-1.5, -0.5))).max(s.on(-0.35, 0.0));
        let back = if s.b > -1.5 && s.b < -0.5 { way } else { way + PI };
        fx.streaks(
            up(polar(at, back, BALL), high),
            back,
            3.4 * speed,
            2.0,
            IRON,
            0.7 * speed,
        );
    }
    let Some(b) = hit else { return };
    // (every now and then it jumps the second time)
    let jumps = s.seed.is_multiple_of(3);
    let (one, two) = (bump(s.on(-2.35, -1.6)), bump(s.on(-1.4, -0.65)));
    let ducks = one + if jumps { 0.0 } else { two };
    let looks = eo(s.on(-0.6, -0.35)) * (1.0 - s.on(-0.05, 0.0));
    if s.age <= 0.0 {
        fx.pose(
            b.ball,
            Pose {
                squash: -0.42 * ducks,
                way: PI / 2.0,
                lift: if jumps { 3.0 * two } else { 0.0 },
                off: (0.0, 0.42 * ducks - 0.3 * looks),
                size: 1.0 + 0.1 * looks,
                roll: 16.0 * looks * s.dir(),
                ..Pose::REST
            },
        );
    } else if !s.blows.iter().any(|o| o.ball == b.ball && o.popped && o.landed()) {
        let dizzy = pop(s.on(0.5, 0.9)) * (1.0 - s.on(3.3, 3.8));
        sees_stars(fx, s, b, dizzy);
        fx.pose(
            b.ball,
            Pose {
                off: off(
                    (0.18 * dizzy * sin(4.0 * s.t), 0.0),
                    way,
                    1.5 * bump(seg(s.age, 0.0, 0.42)),
                    0.0,
                ),
                squash: -0.35 * ring(s.age, 3.0, 0.5),
                way,
                roll: -360.0 * s.dir() * bump(seg(s.age, 0.0, 0.42)) * 0.5 + 13.0 * dizzy * sin(4.0 * s.t),
                ..Pose::REST
            },
        );
    }
}

// ---- GROWL

/// How big the dog's head is, and how far before its neck the ball lies in its jaws.
const DOG: f64 = 1.12;
const BITE: f64 = 1.95 * DOG;
/// When the peg gives.
const GIVES: f64 = -0.4;

/// The dog's iron head, its neck at `at`, looking along `way`, its jaws `open`, `k` big; `long` is how long it looks (it
/// turns round by getting short, and long again the other way).
fn dog(fx: &mut Fx, at: P3, way: f64, open: f64, k: f64, long: f64) {
    if k <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(k * long, k));
    let spin = |p: P, a: f64| (p.0 * cos(a) - p.1 * sin(a), p.0 * sin(a) + p.1 * cos(a));
    let (upper, lower) = (0.52 * open, -0.6 * open);
    let jaw = |pts: &[P], a: f64| -> Vec<P> { pts.iter().map(|&p| spin(p, a)).collect() };
    // the ear behind, the tongue, the lower jaw with its teeth
    t.slab(&[(-0.5, 1.0), (-0.05, 1.95), (0.3, 1.0)], IRON_LO);
    t.slab(
        &jaw(
            &[(0.0, -0.28), (1.45, -0.2), (1.62, 0.0), (1.3, 0.08), (0.0, 0.05)],
            0.6 * lower,
        ),
        CORAL,
    );
    for i in 0..5 {
        let x = 0.55 + 0.3 * f64::from(i);
        t.slab(&jaw(&[(x, -0.2), (x + 0.28, -0.2), (x + 0.14, 0.2)], lower), WHITE);
    }
    t.slab(
        &jaw(
            &[
                (-0.35, 0.0),
                (0.4, -0.14),
                (2.0, -0.12),
                (2.08, -0.42),
                (1.6, -0.68),
                (-0.35, -0.85),
            ],
            lower,
        ),
        IRON_LO,
    );
    // the skull, and the upper jaw with its teeth
    t.slab(
        &[
            (-1.5, -0.8),
            (-1.5, 0.8),
            (-1.0, 1.15),
            (0.0, 1.22),
            (0.55, 0.95),
            (0.45, 0.0),
            (-0.2, -0.75),
        ],
        IRON,
    );
    for i in 0..5 {
        let x = 0.5 + 0.32 * f64::from(i);
        let long = if i == 4 { 0.5 } else { 0.3 };
        t.slab(
            &jaw(&[(x, 0.16), (x + 0.3, 0.16), (x + 0.15, 0.16 - long)], upper),
            WHITE,
        );
    }
    t.slab(
        &jaw(
            &[
                (-0.1, 0.1),
                (-0.1, 1.05),
                (0.85, 0.98),
                (2.0, 0.84),
                (2.3, 0.55),
                (2.24, 0.12),
            ],
            upper,
        ),
        IRON,
    );
    t.dot(spin((2.18, 0.7), upper), 0.26 * k, TAR);
    // its near ear, one angry eye, rivets
    t.slab(&[(-1.1, 0.95), (-0.95, 2.05), (-0.3, 1.1)], IRON);
    t.slab(
        &jaw(&[(0.12, 1.0), (0.8, 0.62), (0.72, 0.46), (0.22, 0.6)], upper),
        HAZARD,
    )
    .hot();
    t.slab(
        &jaw(&[(0.0, 1.18), (0.95, 0.72), (0.86, 0.58), (0.0, 0.98)], upper),
        TAR,
    );
    for (x, y) in [(-1.1, 0.4), (-1.1, -0.3), (-0.55, -0.45)] {
        t.dot((x, y), 0.11 * k, IRON_LO).metal();
    }
    // its collar
    for y in [-0.7, 0.0, 0.7] {
        t.slab(&[(-2.0, y - 0.2), (-2.45, y), (-2.0, y + 0.2)], SILVER).metal();
    }
    t.slab(&[(-2.05, -1.0), (-2.05, 1.0), (-1.45, 1.05), (-1.45, -1.0)], CORAL);
    for y in [-0.6, 0.0, 0.6] {
        t.dot((-1.75, y), 0.15 * k, SILVER).metal();
    }
    fx.tool(t);
}

/// The peg the chain is made fast to, its point `down`.
fn peg(fx: &mut Fx, at: P3, roll: f64) {
    let mut t = Tool::new(Place::facing(at, roll));
    t.slab(
        &[(-0.2, 0.6), (0.2, 0.6), (0.2, -0.5), (0.0, -1.1), (-0.2, -0.5)],
        HAZARD,
    );
    t.slab(&[(-0.2, 0.3), (0.2, 0.45), (0.2, 0.2), (-0.2, 0.05)], TAR)
        .flat();
    t.slab(&[(-0.2, -0.15), (0.2, 0.0), (0.2, -0.25), (-0.2, -0.4)], TAR)
        .flat();
    t.dot((0.0, 0.8), 0.34, IRON).metal().dot((0.0, 0.8), 0.15, TAR).flat();
    fx.tool(t);
}

fn guard_dog(fx: &mut Fx, s: &Strike) {
    let c = target(s);
    let hit = s.blows.first();
    let way = angle(s.me, c);
    let far = dist(s.me, c);
    let taut = (far - 4.9).max(2.0);
    let there = (far - BITE).max(taut);
    let lunge = |b0: f64| {
        // out as far as the chain lets it, and back with a jerk
        let out = ei(s.on(b0, b0 + 0.3));
        out - 0.4 * eo(s.on(b0 + 0.3, b0 + 0.45))
    };
    let peeps = 1.7 * pop(s.on(-3.5, -3.15));
    let x = if s.b < -1.5 {
        lerp(peeps, taut, lunge(-2.75))
    } else if s.b < GIVES {
        let back = lerp(peeps, taut, 0.6);
        lerp(back, taut, lunge(-1.5).max(0.0) / 1.0)
            + 0.1 * sin(s.t * 60.0) * s.on(-0.95, -0.7)
            + 0.4 * (taut - back) * s.on(-0.95, -0.75)
    } else if s.age <= 0.0 {
        lerp(taut, there, ei(s.on(GIVES, 0.0)))
    } else {
        lerp(there, 0.8, eio(s.on(2.35, 3.7)))
    };
    let barks = |b0: f64| bump(s.on(b0, b0 + 0.3));
    let bark = barks(-2.4).max(barks(-2.05)).max(barks(-1.12)).max(0.5 * barks(-0.8));
    let shaking = s.on(0.25, 0.4) * (1.0 - s.on(1.8, 2.0));
    let shake = 0.34 * shaking * sin(TAU * 2.0 * s.b);
    let open = if s.b < GIVES {
        0.12 + 0.95
            * bark
                .max(0.7 * bump(s.on(-2.75, -2.45)))
                .max(0.7 * bump(s.on(-1.5, -1.2)))
    } else if s.age <= 0.0 {
        1.1
    } else {
        lerp(0.97, 0.1, s.on(2.25, 2.5)) + 0.25 * bump(s.on(1.85, 2.3))
    };
    let turned = s.on(2.35, 2.6);
    let looks = if turned > 0.5 { way + PI } else { way } + shake;
    let k = DOG * pop(s.on(-3.5, -3.2)) * (1.0 - 0.85 * s.on(3.4, 3.8));
    let trot = 0.35 * bump((3.0 * s.on(2.35, 3.7)).fract()) * turned;
    let neck = polar(s.me, way, x);
    let neck = (neck.0, neck.1 - trot);
    // the peg: rammed in, tugged at, out, and dragged along
    let flip = if cos(way) < 0.0 { -1.0 } else { 1.0 };
    let foot = off(s.me, way, 0.5, 1.75 * flip);
    let tug = 0.3 * fade(s.since(-2.45), 0.5) + 0.35 * s.on(-2.45, -2.3) + 0.35 * s.on(-1.2, -1.05);
    let tail = polar(neck, looks + PI, 2.0 * DOG);
    let (stake, roll, height) = if s.b < GIVES {
        let down = ei(s.on(-4.0, -3.7));
        (
            foot,
            tug * s.dir() + 0.05 * sin(s.t * 70.0) * s.on(-0.9, -0.6),
            LOW + 5.0 * (1.0 - down),
        )
    } else {
        let u = s.on(GIVES, 0.35);
        let drag = polar(tail, looks + PI, 2.2);
        let p = along(foot, drag, eo(u));
        let hop = 2.6 * bump(u);
        (p, s.dir() * (0.7 + 9.0 * u + 5.0 * s.on(2.35, 3.7)), LOW + hop)
    };
    if s.b > -4.0 && k > 0.12 || s.b < -3.0 {
        peg(fx, up(stake, height), roll);
    }
    fx.dust(foot, 1.3, s.since(-3.7) / 0.45, s.seed);
    fx.dust(foot, 1.6, s.since(GIVES) / 0.5, s.seed + 1);
    if s.b > -3.4 && k > 0.2 {
        let eye = (stake.0, stake.1 - 0.8);
        let room = dist(eye, tail);
        let slack = (0.9 * (1.0 - room / (taut - 0.5).max(1.0))).clamp(0.0, 0.9);
        let mid = along(eye, tail, 0.5);
        chain(fx, LOW + 0.2, &curve(eye, (mid.0, mid.1 + 1.6 * slack), tail, 14));
    }
    // (while it has you its head is over you; else it runs under the others)
    let h = if s.b > GIVES && s.b < 2.3 { MID + 0.4 } else { LOW + 0.4 };
    dog(
        fx,
        up(neck, h),
        looks,
        open.clamp(0.0, 1.1),
        k,
        (1.0 - 2.0 * turned).abs().max(0.2),
    );
    for b0 in [-2.4, -2.05, -1.12] {
        shouts(fx, polar(neck, way, 2.6 * DOG), way, s.on(b0 + 0.05, b0 + 0.45));
    }
    fx.pose(
        s.who,
        Pose {
            off: polar(
                (0.0, 0.0),
                way,
                0.12 * (fade(s.since(-2.45), 0.3) + fade(s.since(-1.2), 0.3)),
            ),
            lift: 0.5 * bump(s.on(-3.72, -3.4)),
            ..Pose::REST
        },
    );
    if s.age > 0.0 {
        // everybody near hears it
        for i in 0..3 {
            let u = seg(s.since(0.3 + 0.5 * f64::from(i)), 0.0, 0.45);
            if u > 0.0 && u < 1.0 {
                fx.ring3(up(c, LOW + 0.2), 1.6 + 2.6 * eo(u), 0.22 * (1.0 - u), CORAL, 1.0 - u);
            }
        }
        fx.ripple(c, 4.6, 0.8, 5.0, 0.16 * shaking);
    }
    if s.age <= 0.0 {
        // it stands there and thinks: that chain holds
        if let Some(b) = hit {
            let shy = fade(s.since(-2.4), 0.4) + fade(s.since(-1.12), 0.4);
            fx.pose(
                b.ball,
                Pose {
                    off: off(
                        (0.0, 0.0),
                        way,
                        0.35 * shy,
                        0.05 * sin(s.t * 60.0) * s.on(GIVES, GIVES + 0.1),
                    ),
                    ..Pose::REST
                },
            );
        }
        return;
    }
    for b in s.blows.iter().filter(|b| b.landed() && !b.popped) {
        let mine = hit.is_some_and(|first| first.ball == b.ball);
        let held = if mine {
            let p = polar(neck, way + shake, BITE);
            let k = 1.0 - s.on(2.0, 2.2);
            ((p.0 - b.at.0) * k, (p.1 - b.at.1) * k)
        } else {
            (0.12 * shaking * sin(s.t * 90.0), 0.0)
        };
        fx.pose(
            b.ball,
            Pose {
                off: if s.b < 2.2 { held } else { (0.0, 0.0) },
                roll: 75.0 * shake * if mine { 1.0 } else { 0.0 },
                squash: 0.3 * ring(s.since(2.1), 4.0, 0.45) - 0.24 * bump(seg(s.age, 0.0, 0.25)),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
}

// ---- SKANK: Newton's cradle

/// How big its balls are, and how far aside its rails run.
const BEAD: f64 = 0.82;
const RAIL: f64 = 1.95;
/// The beat on which its last ball comes back; a beat before, on the and of the one, it was thrown out.
const AND: f64 = 1.5;

/// The beat on which the strings of its next ball tear, for that to be at the hit `b` in time.
fn tears(b: &Blow) -> f64 {
    (0.5 * b.slot as f64 - 1.0).max(AND - 1.0)
}

/// The iron ball that has torn itself off the cradle `from` its place, on its way to the hit `b`, and back off that.
fn loose(fx: &mut Fx, s: &Strike, from: P, b: &Blow) {
    let way = angle(from, b.at);
    let to = polar(b.at, way, -1.0 - BEAD);
    let long = (0.5 * b.slot as f64 - tears(b)) * s.beat;
    let (u, back) = (seg(b.age, -long, 0.0), seg(b.age, 0.0, 0.4));
    let p = polar(along(from, to, u), way, -1.6 * eo(back));
    let hop = 2.0 * bump(u) + 0.9 * bump(back);
    iron_ball(fx, up(p, MID + 0.3 + hop), BEAD * (1.0 - ei(s.on(3.3, 3.8))), false);
}

fn cradle(fx: &mut Fx, s: &Strike) {
    let c = target(s);
    let way = angle(s.me, c);
    let far = dist(s.me, c);
    let n = (((far - 4.6) / (2.0 * BEAD)) as usize).clamp(2, 4);
    let place = |i: usize| polar(c, way + PI, 1.0 + BEAD + 2.0 * BEAD * i as f64);
    let room = (far - 1.0 - (1.0 + 2.0 * BEAD * n as f64) - 1.0).clamp(0.6, 2.6);
    let gone = s.blows.iter().any(|b| b.popped && b.landed()) || s.blows.is_empty();
    // out it is pulled, and on the one it is back: its knock goes through the row, ball by ball, and on the and it throws
    // out the last; that comes back on the next and, and so on, to and fro
    let first = if s.b < -0.5 {
        eio(s.on(-2.7, -1.6))
    } else if s.age <= 0.0 {
        cos(PI / 2.0 * s.on(-0.5, 0.0))
    } else {
        0.75 * bump(s.on(AND, AND + 1.0))
    };
    let last = bump(s.on(AND - 1.0, AND)) + 0.5 * bump(s.on(AND + 1.0, AND + 2.0));
    let comes = ei(s.on(-4.0, -3.55));
    let goes = ei(s.on(3.1, 3.8));
    let sky = -14.0 * (1.0 - comes + goes);
    let jolt = 0.12 * ring(s.since(-3.55), 4.0, 0.35);
    // (whom the shot reaches behind you, once you are gone)
    let next = s
        .blows
        .iter()
        .find(|b| s.blows[0].ball != b.ball && b.ball != s.who && b.slot > 1);
    let hang = |p: P| (p.0, p.1 + sky + jolt);
    // two rails, a bar at each end, four striped feet
    let (a, z) = (
        off(c, way, -(1.0 + 2.0 * BEAD * n as f64) - 0.6, 0.0),
        off(c, way, 2.4, 0.0),
    );
    let mut t = Tool::new(Place::page(LOW));
    for end in [a, z] {
        t.rod(
            hang(off(end, way, 0.0, -RAIL)),
            hang(off(end, way, 0.0, RAIL)),
            0.16,
            IRON,
        )
        .metal();
    }
    for side in [-RAIL, RAIL] {
        t.rod(hang(off(a, way, 0.0, side)), hang(off(z, way, 0.0, side)), 0.16, IRON)
            .metal();
    }
    for end in [a, z] {
        for side in [-RAIL, RAIL] {
            let p = hang(off(end, way, 0.0, side));
            t.dot(p, 0.42, HAZARD).dot(p, 0.2, TAR).flat();
        }
    }
    fx.tool(t);
    let strings = |fx: &mut Fx, rest: P, now: P| {
        for side in [-RAIL, RAIL] {
            fx.band(
                MID + 0.9,
                [(hang(off(rest, way, 0.0, side)), 0.04), (hang(now), 0.04)],
                TAR,
                0.0,
                false,
                0.9,
            );
        }
    };
    for i in (0..n).rev() {
        let rest = place(i);
        if let Some(b) = next.filter(|b| i == 0 && s.b >= tears(b)) {
            loose(fx, s, rest, b);
            continue;
        }
        let out = if i + 1 == n {
            -room * first
        } else if i == 0 && gone {
            // (you are not there any more: the next one goes in your place)
            1.6 * last
        } else {
            0.0
        };
        let turn = (n - 1 - i) as f64 / n as f64;
        let passes = 0.4 * bump(s.on((AND - 1.0) * turn, (AND - 1.0) * (turn + 0.5)));
        let shiver = 0.04 * sin(s.t * 90.0) * (fade(s.since(AND - 1.0), 0.15) + fade(s.since(AND), 0.15));
        let p = off(rest, way, out + passes + shiver, 0.0);
        let rise = 0.35 * out * out / room;
        iron_ball(fx, up(hang(p), MID + 0.3 + rise), BEAD, false);
        strings(fx, rest, p);
    }
    fx.dust(a, 1.4, s.since(-3.55) / 0.5, s.seed);
    fx.dust(z, 1.4, s.since(-3.55) / 0.5, s.seed + 1);
    // click
    for b0 in [0.0, AND + 1.0] {
        let p = polar(place(n - 1), way + PI, BEAD);
        fx.star(
            up(hang(p), MID + 1.0),
            if b0 > 0.0 { 0.9 } else { 1.5 },
            SILVER,
            s.since(b0),
            s.seed + b0 as u64,
        );
    }
    // the ball it pulls back is the shooter's doing
    fx.pose(
        s.who,
        Pose {
            off: polar(
                (0.0, 0.0),
                way,
                0.45 * bump(s.on(-3.0, -2.4)) - 0.5 * eio(s.on(-2.4, -1.6)) * (1.0 - s.on(-0.5, -0.3)),
            ),
            ..Pose::REST
        },
    );
    if let Some(b) = s.blows.first() {
        if s.age <= 0.0 || gone {
            if !gone {
                strings(fx, c, c);
            }
            return;
        }
        let out = 1.9 * last;
        strings(fx, c, polar(c, way, out));
        fx.pose(
            b.ball,
            Pose {
                off: polar((0.0, 0.0), way, out),
                lift: 0.9 * last,
                roll: 50.0 * s.dir() * last,
                squash: -0.28 * ring(s.since(AND - 1.0), 3.0, 0.3) - 0.28 * ring(s.since(AND), 3.0, 0.3),
                way,
                ..Pose::REST
            },
        );
    }
}

// ---- CABLE SNAP

/// How big the iron ball is, and how far up it hangs.
const HOUSE: f64 = 3.3;
const HANGS: f64 = 8.2;
/// When a strand of its cable goes, and when the last does.
const PINGS: [f64; 3] = [-3.0, -2.0, -1.0];
const SNAPS: f64 = -0.45;

/// Where it comes down: just over the ball it hits, so that one sees that.
fn lands(s: &Strike) -> P {
    let c = target(s);
    (c.0, c.1 - HOUSE - 0.72)
}

/// The giant magnet that fetches it, its poles at `at`.
fn magnet(fx: &mut Fx, at: P3, swing: f64) {
    let mut t = Tool::new(Place::facing(at, swing));
    let arc = |r: f64, rev: bool| {
        (0..=12)
            .map(move |i| f64::from(if rev { 12 - i } else { i }) / 12.0)
            .map(move |u| {
                let a = PI * u;
                (r * cos(a), 1.5 + r * sin(a))
            })
    };
    let mut shoe: Vec<P> = vec![(2.0, 0.0)];
    shoe.extend(arc(2.0, false));
    shoe.extend([(-2.0, 0.0), (-1.0, 0.0)]);
    shoe.extend(arc(1.0, true));
    shoe.push((1.0, 0.0));
    t.slab(&shoe, CORAL);
    for x in [-1.5, 1.5] {
        t.bar(x - 0.52, -0.1, x + 0.52, 0.75, SILVER).metal();
    }
    t.bar(-0.45, 3.35, 0.45, 3.85, HAZARD)
        .dot((0.0, 4.0), 0.3, IRON)
        .metal();
    fx.tool(t);
}

fn cable_snap(fx: &mut Fx, s: &Strike) {
    let rest = lands(s);
    let hit = s.blows.first();
    let broken = PINGS.iter().filter(|&&b| s.b >= b).count() as f64;
    let jerk = PINGS.iter().map(|&b| ring(s.since(b), 4.0, 0.5)).sum::<f64>();
    let sway = 0.22 * sin(PI * s.b * 0.5) * (1.0 - s.on(-1.0, SNAPS));
    let comes = eo(s.on(-4.0, -3.3));
    // it hangs by a thread, by less of a thread, by nothing
    let hangs = (
        rest.0 + 5.0 * sway,
        rest.1 - HANGS + 0.45 * broken + 0.25 * jerk - 9.0 * (1.0 - comes),
    );
    let drops = ei(s.on(SNAPS, 0.0));
    let fetched = ei(s.on(3.1, 3.95));
    let at = if s.age < 0.0 {
        along(hangs, rest, drops)
    } else {
        (rest.0, rest.1 + 0.14 * eo(seg(s.age, 0.0, 0.1)) - 22.0 * fetched)
    };
    let h = if s.age < 0.0 { HIGH - 4.0 * drops } else { LOW };
    let eye = (at.0, at.1 - 1.3 * HOUSE);
    if s.age <= 0.0 {
        let top = (rest.0 - 2.0 * sway, rest.1 - HANGS - 16.0);
        let w = 0.36 - 0.095 * broken;
        let end = if s.b < SNAPS {
            eye
        } else {
            (
                eye.0 + 0.6 * sin(9.0 * s.b),
                lerp(eye.1, hangs.1 - 6.5, s.on(SNAPS, SNAPS + 0.1)),
            )
        };
        if s.b < SNAPS {
            cable(fx, h - 0.02, top, end, w);
        } else {
            // the end of it whips up, and what is left on the ball after it
            cable(fx, h - 0.02, top, (top.0, end.1 - 7.0 * s.on(SNAPS, 0.0)), 0.1);
            let tail: Vec<(P, f64)> = (0..=10)
                .map(|i| f64::from(i) / 10.0)
                .map(|u| ((eye.0 + 1.1 * u * sin(8.0 * u + 24.0 * s.b), eye.1 - 4.5 * u), 0.12))
                .collect();
            fx.band(h - 0.02, tail, IRON_LO, 0.3, true, 1.0);
        }
        // ping: where a strand goes, its two ends curl away
        for (i, b0) in PINGS.into_iter().chain([SNAPS]).enumerate() {
            let since = s.since(b0);
            let u = seg(since, 0.0, 0.5);
            if u <= 0.0 || u >= 1.0 {
                continue;
            }
            let p = (hangs.0, hangs.1 - 1.3 * HOUSE - 1.4 - 0.5 * i as f64);
            for x in [-1.0, 1.0] {
                let curl: Vec<(P, f64)> = (0..=8)
                    .map(|j| f64::from(j) / 8.0)
                    .map(|v| {
                        let a = -x * PI / 2.0 + x * 3.6 * v * eo(u);
                        (
                            polar((p.0 + x * 0.3, p.1 + x * 0.4), a, 1.5 * v),
                            0.09 * (1.0 - 0.5 * v),
                        )
                    })
                    .collect();
                fx.band(h + 0.1, curl, IRON, 0.4, true, 1.0);
            }
            fx.star(up(p, h + 0.2), 1.3, SILVER, since, s.seed + i as u64);
        }
        if s.b > SNAPS {
            let k = s.on(SNAPS, 0.0);
            fx.streaks(up((at.0, at.1 - HOUSE), h), -PI / 2.0, 7.0 * k, 4.6, IRON, 0.8 * k);
        }
    }
    iron_ball(fx, up(at, h), HOUSE, true);
    // whoever stands under it looks up
    if s.age <= 0.0 {
        fx.pose(
            s.who,
            Pose {
                lift: 0.4 * PINGS.iter().map(|&b| bump(s.on(b, b + 0.35))).sum::<f64>(),
                ..Pose::REST
            },
        );
        if let Some(b) = hit {
            let fear = PINGS.iter().map(|&b| 0.4 * fade(s.since(b), 0.6)).sum::<f64>() + s.on(-0.8, SNAPS);
            fx.pose(
                b.ball,
                Pose {
                    off: (0.08 * sin(s.t * 85.0) * fear, 0.0),
                    size: 1.0 - 0.12 * s.on(-0.8, SNAPS),
                    ..Pose::REST
                },
            );
        }
        return;
    }
    // crash
    fx.cracks(
        rest,
        5.6,
        11,
        eo(seg(s.now, 0.0, 0.12)),
        0.9 * (1.0 - s.on(3.4, 4.2)),
        s.seed,
    );
    fx.ripple(rest, 15.0 * eo(seg(s.now, 0.0, 0.9)), 1.4, 3.0, 0.7 * fade(s.now, 0.9));
    // (the dust rolls out from below it and up both its sides: all at once would be a flash)
    for i in 0..9u64 {
        let a = i as f64 * TAU / 9.0;
        let since = s.now - 0.09 * (1.0 - sin(a));
        fx.dust(
            polar(rest, a, HOUSE + 0.4 + 1.5 * eo(seg(since, 0.0, 0.5))),
            1.9,
            since / 0.8,
            s.seed + 20 + i,
        );
    }
    // its cable comes down after it, coil by coil, and last of all the hook
    let lying = (at.0, at.1 - 0.35 * HOUSE);
    for i in 0..4 {
        let b0 = 0.75 + 0.33 * f64::from(i);
        let u = ei(s.on(b0 - 0.35, b0));
        if u <= 0.0 {
            continue;
        }
        let o = (
            lying.0 + 0.3 * rnd(s.seed, 40 + i as u64) - 0.15,
            lying.1 - 0.3 * f64::from(i) - 9.0 * (1.0 - u),
        );
        let r = 1.55 - 0.16 * f64::from(i);
        let sag = 1.0 + 0.15 * ring(s.since(b0), 4.0, 0.3);
        let coil: Vec<(P, f64)> = (0..=20)
            .map(|j| f64::from(j) * TAU / 20.0)
            .map(|a| ((o.0 + r * sag * cos(a), o.1 + 0.42 * r * sin(a)), 0.13))
            .collect();
        fx.band(LOW + 0.1 + 0.02 * f64::from(i), coil, IRON_LO, 0.3, true, 1.0);
    }
    let hook = ei(s.on(1.75, 2.2));
    if hook > 0.0 {
        let hop = 0.8 * bump(s.on(2.2, 2.45));
        let p = (lying.0, lying.1 - 1.2 - 10.0 * (1.0 - hook) - hop);
        let mut t = Tool::new(Place::facing(up(p, LOW + 0.3), 0.5 * hop));
        t.taper(
            &[(0.0, 0.2), (0.05, -0.35), (0.5, -0.75), (0.85, -0.35), (0.75, -0.05)],
            0.17,
            0.09,
            IRON,
        )
        .metal();
        t.bar(-0.42, 0.1, 0.42, 0.95, HAZARD);
        t.slab(&[(-0.42, 0.35), (0.42, 0.7), (0.42, 0.5), (-0.42, 0.15)], TAR)
            .flat();
        fx.tool(t);
        // tink
        fx.star(up((p.0, p.1 + 0.8), LOW + 0.4), 0.9, SILVER, s.since(2.2), s.seed + 60);
    }
    // and somebody comes to fetch it
    let down = eo(s.on(2.45, 2.9));
    if down > 0.0 {
        let top = (at.0, at.1 - HOUSE * 0.96);
        let p = (top.0, top.1 - 14.0 * (1.0 - down));
        cable(fx, LOW + 0.35, (p.0, p.1 - 4.2), (p.0, p.1 - 26.0), 0.13);
        magnet(fx, up(p, LOW + 0.4), 0.05 * ring(s.since(2.9), 3.0, 0.4));
        for i in 0..2 {
            fx.star(
                up((p.0 + 1.5 * (2.0 * f64::from(i) - 1.0), p.1), LOW + 0.5),
                1.1,
                SILVER,
                s.since(2.9),
                s.seed + 61,
            );
        }
    }
    if let Some(b) = hit.filter(|b| b.landed() && !b.popped) {
        // wedged under it, till that is gone
        let flat = 0.42 * (1.0 - pop(s.on(3.15, 3.5)));
        fx.pose(
            b.ball,
            Pose {
                squash: -flat + 0.12 * ring(s.age, 5.0, 0.4) + 0.25 * ring(s.since(3.5), 4.0, 0.4),
                way: PI / 2.0,
                off: (
                    0.3 * bump(s.on(1.2, 1.5)) - 0.3 * bump(s.on(1.5, 1.8)),
                    0.05 * (1.0 - s.on(3.15, 3.4)),
                ),
                lift: 1.6 * bump(s.on(3.2, 3.75)),
                ..Pose::REST
            },
        );
    }
}

/// What it leaves: the dent, and the cracks out of it.
fn crater(fx: &mut Fx, s: &Strike) {
    if s.b < 0.0 {
        return;
    }
    let rest = lands(s);
    let round: Vec<P> = (0..18).map(|i| polar(rest, f64::from(i) * TAU / 18.0, 1.9)).collect();
    fx.press(&round, 0.8 * s.on(0.0, 0.3));
    fx.cracks(rest, 4.4, 9, eo(seg(s.now, 0.0, 0.12)), 0.5, s.seed + 5);
}
