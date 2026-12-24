//! BASS SAX's show ([`Show`]): its four attacks as Bar Fight's page draws them. It plays pinball with the page, as it does
//! in Boxing.
//!
//! - Ordinary, Pad bumpers (bank): its own ball is the plunger. It leans back on a big spring, further, further, and
//!   knocks a chrome pinball off the page's edge, where a pop bumper jumps up and kicks it on. The enemy it lands on lights
//!   up like a bumper itself, and the ball rolls home; the second time it is thrown to and fro between two bumpers; the
//!   third time it takes a steel ball bigger than itself: that rolls over the enemy, which sticks to it like chewing gum,
//!   goes round with it, is the cushion between it and the next one, and comes off on its own mat as flat as a coin.
//! - LV2, FLIPPERS (shield): small flippers spring out under each of its balls and bat away what comes. Arrow lights run over
//!   the page, two giant flippers rise under the enemy, and it is the ball: batted up, batted up, batted up, and straight
//!   down the middle, while they flap far too late. (Boxing's flippers that bat you.)
//! - LV3, MULTIBALL (swarm): the break. A pool table is rolled out under the enemies, the triangle has one of them at its
//!   front; crack, and five balls come back off the cushions and drop into the pockets. The white one totters on a pocket's
//!   lip and falls in: foul.
//! - LOW, TILT (every ball): it shoves the table, and shoves it again; the table tips, the lamp over it swings along, and
//!   what is on it comes sliding down: a giant die, a slice of lime, a bottle cap knock the enemies over, and their own drink
//!   runs out of them right across the page. It is let go, bam; and the lonely steel ball goes ding.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    seg, sin,
};
use bf_picture::page::strike::{
    Act, BRASS, BRASS_HI, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, On, P3, Place, Pose, SILVER, Shot, Show, Strike,
    Tool, WHITE, Wear, Worn, colour, hex, land, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(pad_bumpers),
    lv2: Act::new(flippers).marks(swept).hit(Hit {
        star: 0.0,
        jolt: 0.0,
        ..Hit::FULL
    }),
    lv3: Act::new(multiball).marks(chalked).hit(Hit::NONE),
    low: Act::new(tilt).marks(spilt).hit(Hit {
        star: 0.0,
        dust: 0.4,
        jolt: 0.0,
        ..Hit::FULL
    }),
    wears: Some(held),
};

/// The table's own colours.
const NAVY: Col = hex(0x2f3f78);
const NAVY_LO: Col = hex(0x1a2450);
const PEARL: Col = hex(0xf8f5ec);
/// The light in its lamps.
const LAMP: Col = hex(0xfff0a0);
/// The rubber round a flipper, what it rubs off on the paper, and the star on its cap.
const RUBBER: Col = hex(0xd8202f);
/// An arrow light on the page, lit.
const AMBER: Col = hex(0xffc928);
const RUBBER_LO: Col = hex(0x7a2036);
const CAP: Col = hex(0x2f6fe0);
/// The gleam behind a rolling ball.
const GLEAM: Col = hex(0xbfd6ff);

/// A chrome pinball, `r` across to each side: the lamps over the bar above, the page below in it, the dark counter bent
/// between them, and a scratch that comes round as it rolls `turns` along `way`.
fn chrome(fx: &mut Fx, at: P3, r: f64, way: f64, turns: f64) {
    if r <= 0.05 {
        return;
    }
    // what lies above the line from rim to rim at the height `y`, the line sagging by `sag` (all in its radii)
    let above = |y: f64, sag: f64| -> Vec<P> {
        let k: f64 = 0.92;
        let x = (k * k - y * y).sqrt();
        let a0 = (y / x).atan();
        let arc = (0..=14)
            .map(|i| lerp(a0, PI - a0, f64::from(i) / 14.0))
            .map(|a| (k * r * cos(a), k * r * sin(a)));
        let line = (1..12)
            .map(|i| f64::from(i) / 6.0 - 1.0)
            .map(|u| (u * x * r, (y - sag * (1.0 - u * u)) * r));
        arc.chain(line).collect()
    };
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.dot((0.0, 0.0), r, hex(0x7f8cab))
        .oval((0.0, 0.0), 0.92 * r, 0.92 * r, hex(0xd9c6a6))
        .flat();
    for (y, sag, col) in [
        (-0.4, 0.26, hex(0xa08a74)),
        (-0.16, 0.26, hex(0x222a48)),
        (0.1, 0.24, hex(0x6e86b8)),
        (0.24, 0.22, hex(0xb7c9ea)),
        (0.48, 0.16, hex(0xeef4ff)),
    ] {
        t.slab(&above(y, sag), col).flat();
    }
    // the scratch
    let a = TAU * turns;
    if cos(a) > 0.1 {
        let (x, y) = (cos(way) * sin(a) * 0.7 * r, -sin(way) * sin(a) * 0.7 * r);
        t.oval((x, y), 0.12 * r * cos(a), 0.12 * r * cos(a), hex(0x4a5678))
            .flat();
    }
    t.oval((-0.4 * r, 0.42 * r), 0.22 * r, 0.15 * r, WHITE)
        .hot()
        .oval((0.44 * r, -0.56 * r), 0.1 * r, 0.06 * r, WHITE)
        .flat();
    fx.tool(t);
}

/// A round thing's rim, scalloped: `n` lobes, `r` out.
fn scallops(r: f64, n: u32) -> Vec<P> {
    (0..n * 6)
        .map(|i| f64::from(i) * TAU / f64::from(n * 6))
        .map(|a| {
            let lobe = sin(a * f64::from(n) / 2.0).abs().sqrt();
            polar((0.0, 0.0), a, r * (0.88 + 0.12 * lobe))
        })
        .collect()
}

/// A five-pointed star's outline, `r` out to its points.
fn star(r: f64) -> Vec<P> {
    (0..10)
        .map(|i| {
            polar(
                (0.0, 0.0),
                PI / 2.0 + f64::from(i) * TAU / 10.0,
                if i % 2 == 0 { r } else { 0.46 * r },
            )
        })
        .collect()
}

/// A pop bumper seen from above, `r` to its rim, its cap in the colour `cap`, `lit` (0 to 1).
fn bumper(fx: &mut Fx, at: P, h: f64, r: f64, cap: Col, lit: f64) {
    if r <= 0.1 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, h), 0.0));
    t.slab(&scallops(r, 14), mix(cap, LAMP, 0.4 * lit))
        .oval((0.0, 0.0), 0.82 * r, 0.82 * r, PEARL)
        .oval((0.0, 0.0), 0.58 * r, 0.58 * r, mix(cap, WHITE, 0.55 * lit));
    if lit > 0.5 {
        t.hot();
    }
    t.slab(&star(0.46 * r), mix(PEARL, LAMP, lit)).flat();
    for i in 0..10 {
        let a = f64::from(i) * TAU / 10.0;
        let on = lit > 0.1 && (f64::from(i) + 20.0 * lit) as i64 % 2 == 0;
        t.oval(
            polar((0.0, 0.0), a, 0.71 * r),
            0.085 * r,
            0.085 * r,
            if on { LAMP } else { mix(cap, INK, 0.45) },
        )
        .flat();
    }
    fx.tool(t);
    if lit > 0.05 {
        fx.lit(up(at, h + 1.5), LAMP, 1.2 * lit, 2.4 * r);
    }
}

/// The enemy lights up like a bumper: a scalloped skirt jumps out under it, its lamps run round, and it wobbles like
/// rubber. `by` is how far it stands from its place meanwhile.
fn dinged(fx: &mut Fx, b: &Blow, by: P) {
    if !b.landed() || b.popped {
        return;
    }
    let at = (b.at.0 + by.0, b.at.1 + by.1);
    let out = pop(seg(b.now, 0.0, 0.14)) * (1.0 - ei(seg(b.age, 0.75, 1.1)));
    if out > 0.05 {
        let r = 2.4 * out;
        let mut t = Tool::new(Place::facing(up(at, LOW), 0.0));
        t.slab(&scallops(r, 14), RUBBER)
            .oval((0.0, 0.0), 0.82 * r, 0.82 * r, PEARL)
            .oval((0.0, 0.0), 0.56 * r, 0.56 * r, RUBBER_LO)
            .flat();
        let step = (b.now * 16.0) as i64;
        for i in 0..12i64 {
            let on = (i + step).rem_euclid(3) == 0;
            t.oval(
                polar((0.0, 0.0), i as f64 * TAU / 12.0, 0.69 * r),
                0.1 * r,
                0.1 * r,
                if on { LAMP } else { RUBBER_LO },
            );
            if on {
                t.hot();
            }
        }
        fx.tool(t);
        fx.lit(up(at, 2.5), LAMP, 1.1 * out * fade(b.age, 0.8), 3.4);
    }
    let wob = ring(b.age, 4.0, 0.55);
    let shoved = polar(by, b.way, 0.35 * wob);
    fx.pose(
        b.ball,
        Pose {
            size: 1.0 + 0.2 * wob,
            squash: 0.2 * wob,
            way: b.way,
            off: shoved,
            ..Pose::REST
        },
    );
}

// ---- Pad bumpers: its own ball is the plunger

/// How big the chrome ball is.
const BALL: f64 = 0.95;

/// The corners of a shot's way, each with how far along it is.
fn corners(shot: &Shot) -> Vec<(P, f64)> {
    let pts = shot.line();
    let mut far = 0.0;
    let mut out = Vec::new();
    for w in pts.windows(3) {
        far += dist(w[0], w[1]);
        let turn = (angle(w[1], w[2]) - angle(w[0], w[1])).rem_euclid(TAU);
        if turn > 0.3 && turn < TAU - 0.3 {
            out.push((w[1], far / shot.len.max(0.1)));
        }
    }
    out
}

/// The bumpers at the corners of the shots' ways, one where two corners lie together: each jumps up as the ball comes, is
/// squashed by it, lights up and kicks.
fn kickers(fx: &mut Fx, s: &Strike, r: f64, ball: f64) {
    // where each stands, the angle it faces away from the page, how far up it is, and the seconds since its last ball
    let mut all: Vec<(P, f64, f64, f64)> = Vec::new();
    for shot in &s.shots {
        for (c, u) in corners(shot) {
            let from = polar((0.0, 0.0), shot.at((u - 0.02).max(0.0)).1, 1.0);
            let to = polar((0.0, 0.0), shot.at((u + 0.02).min(1.0)).1, 1.0);
            let out = angle((0.0, 0.0), (from.0 - to.0, from.1 - to.1));
            let up_ = seg(shot.u, u - 0.34, u - 0.12);
            let since = shot.gone - u * flight(shot);
            let since = if since >= 0.0 { since } else { f64::INFINITY };
            let at = polar(c, out, ball + r * 0.96);
            match all.iter_mut().find(|k| dist(k.0, at) < 1.7 * r) {
                Some(k) => {
                    k.2 = k.2.max(up_);
                    k.3 = k.3.min(since);
                }
                None => all.push((at, out, up_, since)),
            }
        }
    }
    for (i, (at, out, up_, since)) in all.into_iter().enumerate() {
        let kick = fade(since.min(9.0), 0.28);
        let grown = pop(up_) * (1.0 - ei(s.on(1.6, 2.4)));
        if grown <= 0.05 {
            continue;
        }
        let at = polar(at, out, -0.3 * kick);
        let caps = [NAVY, hex(0x1f8a8a), hex(0x8a3f9a)];
        let cap = caps[((s.seed % 3) as usize + i) % 3];
        if since < 0.35 {
            let k = fade(since, 0.35);
            fx.light().ring(at, r * (1.1 + 1.6 * (1.0 - k)), 0.4 * k, LAMP, k);
            for j in 0..5 {
                let an = out + PI + 0.42 * f64::from(j - 2);
                let p = |d: f64| polar(at, an, r + d + 1.4 * (1.0 - k));
                fx.band(LOW, [(p(0.2), 0.13 * k + 0.02), (p(0.9), 0.05)], WHITE, 0.4, true, 1.0);
            }
        }
        bumper(fx, at, MID + 0.3, r * grown * (1.0 + 0.24 * kick), cap, kick);
    }
}

/// How long `shot` is on its way, seconds.
fn flight(shot: &Shot) -> f64 {
    (shot.gone - shot.age).max(0.05)
}

/// The beat on which `shot` leaves.
fn leaves(s: &Strike, shot: &Shot) -> f64 {
    s.b - shot.gone / s.beat
}

/// The ordinary attack, another one every time: the enemy lights up as a bumper; it is thrown to and fro between two of them;
/// a steel ball as big as a wardrobe rolls over it, and it sticks to that like chewing gum.
fn pad_bumpers(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let way = shot.at(0.02).1;
    match s.nth % 3 {
        1 => {
            plunger(fx, s, shot, way);
            kickers(fx, s, 1.9, BALL);
            rolls(fx, s, shot);
            between(fx, s);
        }
        2 => {
            heaves(fx, s, way);
            kickers(fx, s, 1.9, HUGE);
            steamrolls(fx, s, shot);
        }
        _ => {
            plunger(fx, s, shot, way);
            kickers(fx, s, 1.9, BALL);
            rolls(fx, s, shot);
            for b in &s.blows {
                dinged(fx, b, (0.0, 0.0));
            }
        }
    }
}

/// How big the two bumpers are, and how far a ball between them runs to each side.
const TWIN: f64 = 1.7;
const GAP: f64 = 0.95;
/// The beats on which the enemy is thrown against one of them, first the one, then the other: faster and faster.
const DINGS: [f64; 7] = [0.32, 0.68, 0.98, 1.22, 1.42, 1.58, 1.72];
/// The beats on which they run into each other when there is no enemy left between them.
const CLASHES: [f64; 3] = [0.6, 1.1, 1.45];

/// Two bumpers jump up on both sides of the enemy, and it is thrown from one to the other, ding, ding, ding, ding.
fn between(fx: &mut Fx, s: &Strike) {
    let Some(first) = s.blows.first() else { return };
    let b = seen(s);
    let k = pop(s.on(-0.55, -0.25)) * (1.0 - ei(seg(b, 2.2, 2.6)));
    if k <= 0.05 {
        return;
    }
    // the line they stand on: across the way the steel ball comes, where nobody else is
    let out = 1.0 + GAP + TWIN;
    let ball = first.ball;
    let others = || s.foes.iter().chain(&s.mates).filter(move |f| f.ball != ball);
    let room = |an: f64| {
        let near = |p: P| {
            let edge = (p.1 - 0.4)
                .min(s.page.1 - 0.4 - p.1)
                .min(p.0 - 0.4)
                .min(s.page.0 - 0.4 - p.0)
                + 1.0;
            others().map(|f| dist(f.at, p)).fold(1.0 + TWIN, f64::min).min(edge)
        };
        near(polar(first.at, an, out)).min(near(polar(first.at, an + PI, out)))
    };
    let line = [0.5, 0.44, 0.56, 0.38, 0.62, 0.32, 0.68].map(|k| first.way + k * PI);
    let line = (line.into_iter().enumerate())
        .max_by(|a, b| (room(a.1) - 0.06 * a.0 as f64).total_cmp(&(room(b.1) - 0.06 * b.0 as f64)))
        .map_or(first.way, |l| l.1);
    let there = !first.popped && !first.shielded;
    // where the enemy is between them, -1 to 1, and how long ago each was struck
    let (mut at, mut from, mut t0) = (0.0, 0.0, 0.0);
    let mut since = [f64::INFINITY; 2];
    for (i, &t) in DINGS.iter().enumerate() {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        if b < t {
            at = lerp(from, side, seg(b, t0, t));
            break;
        }
        since[i % 2] = (b - t) * s.beat;
        (from, t0, at) = (side, t, side);
    }
    let last = DINGS[DINGS.len() - 1];
    if b > last {
        at = from * (1.0 - eo(seg(b, last, last + 0.4)));
    }
    // (with the enemy gone they run into each other instead: ding, ding, ding)
    let mut out = out;
    if first.popped {
        let last = CLASHES.iter().rev().find(|&&t| b >= t);
        since = [last.map_or(f64::INFINITY, |t| (b - t) * s.beat); 2];
        let near = ei(seg(b, 0.2, CLASHES[0]));
        let back = 0.4 * bump(seg(b, CLASHES[0], CLASHES[1])) + 0.2 * bump(seg(b, CLASHES[1], CLASHES[2]));
        out = lerp(out, TWIN, near * (1.0 - back));
    }
    for (i, side) in [1.0, -1.0].into_iter().enumerate() {
        let lit = fade(since[i], 0.26);
        let kick = if first.popped {
            0.0
        } else {
            0.25 * bump(seg(since[i], 0.0, 0.16))
        };
        let p = polar(first.at, line, side * (out - kick));
        if lit > 0.0 {
            fx.light()
                .ring(p, TWIN * (1.1 + 1.3 * (1.0 - lit)), 0.36 * lit, LAMP, lit);
        }
        let cap = if i == 0 { RUBBER } else { hex(0x1f8a8a) };
        bumper(fx, p, MID + 0.2, TWIN * k * (1.0 + 0.22 * lit), cap, lit);
        if there && since[i] < 0.3 {
            let touch = polar(first.at, line, side * (1.0 + GAP));
            fx.star(up(touch, MID + 0.4), 1.0, LAMP, since[i], s.seed + 40 + i as u64);
        }
    }
    if there && first.landed() {
        let near = seg(at.abs(), 0.82, 1.0) * f64::from(u8::from(b > 0.1 && b < last + 0.06));
        fx.pose(
            first.ball,
            Pose {
                off: polar((0.0, 0.0), line, GAP * at),
                squash: -0.26 * near,
                way: line,
                roll: 150.0 * at + 14.0 * ring((b - last) * s.beat, 1.8, 0.9),
                ..Pose::REST
            },
        );
    }
}

/// The colour of the spring that comes off.
const COIL: Col = hex(0xe4ebf7);

/// A coil spring from `p` to `q`, `wide` to each side, with a cream plate in red rubber at `q`.
fn spring(fx: &mut Fx, p: P, q: P, wide: f64, h: f64) {
    let way = angle(p, q);
    let n = 8;
    let coil: Vec<(P, f64)> = (0..=n)
        .map(|i| {
            let side = match i {
                0 => 0.0,
                _ if i == n => 0.0,
                _ if i % 2 == 0 => wide,
                _ => -wide,
            };
            (off(along(p, q, f64::from(i) / f64::from(n)), way, 0.0, side), 0.13)
        })
        .collect();
    fx.pipe(h, &coil, COIL, 0.6);
    let mut t = Tool::new(Place::along(up(q, h + 0.1), way));
    t.bar(-0.34, -1.12, 0.12, 1.12, RUBBER)
        .bar(-0.24, -1.0, 0.0, 1.0, PEARL)
        .bar(-0.62, -0.4, -0.3, 0.4, NAVY);
    fx.tool(t);
}

/// How big the ball is that it takes the third time.
const HUGE: f64 = 1.8;
/// Over the enemy on the way there, and under it while that sticks to it: a hair's breadth over and under [`MID`].
const OVER: f64 = MID + 0.04;
const UNDER: f64 = MID - 0.04;
/// The beat by which it has rolled over the enemy, when it is back on its mat, and when it is gone.
const FLAT: f64 = 0.34;
const PEELS: f64 = 2.1;
const OFF: f64 = 3.4;

/// The wind-up for the huge one: it comes down before its own ball, THUD, everybody on this side hops; the plunger is pulled as
/// far as it goes, and it runs its own nose flat on the steel.
fn heaves(fx: &mut Fx, s: &Strike, way: f64) {
    let go = s.shots.first().map_or(-2.5, |shot| leaves(s, shot));
    let mut pull = 0.0;
    for (b, to) in [(-3.5, 0.5), (-3.0, 1.1), (go - 0.42, 1.75)] {
        pull = lerp(pull, to, pop(s.on(b, b + 0.22)));
    }
    let since = s.since(go);
    let shakes = 0.09 * sin(s.t * 75.0) * s.on(-3.0, go);
    if since >= 0.0 {
        pull = 1.0 * eo(seg(since, 0.12, 0.6)) * (1.0 - eio(s.on(-1.2, -0.7)));
    }
    let thud = s.since(-3.9);
    let hop = bump(seg(thud, 0.0, 0.3));
    for m in &s.mates {
        fx.pose(
            m.ball,
            Pose {
                lift: if m.ball == s.who { 1.1 } else { 0.7 } * hop,
                ..Pose::REST
            },
        );
    }
    fx.pose(
        s.who,
        Pose {
            off: off((0.0, 0.0), way, -pull, if since < 0.0 { shakes } else { 0.0 }),
            squash: if since >= 0.0 {
                -0.5 * fade(since, 0.75)
            } else {
                -0.16 * pull
            },
            way,
            ..Pose::REST
        },
    );
    if since < 0.0 {
        let there = pop(s.on(-4.0, -3.7));
        if there > 0.05 {
            let plate = off(s.me, way, -3.5 * there, 0.0);
            spring(fx, off(s.me, way, -pull - 1.0, 0.0), plate, 0.72 * there, MID - 0.3);
        }
        let falls = s.on(-4.35, -3.9);
        let at = off(s.me, way, 1.05 + HUGE, 0.0);
        if thud > 0.0 && thud < 0.6 {
            fx.dust(at, 2.8, thud / 0.6, s.seed + 3);
        }
        fx.paper()
            .disc(at, HUGE * falls, INK, 0.4 * falls * (1.0 - seg(thud, 0.0, 0.1)));
        chrome(
            fx,
            up(at, OVER + 7.0 * (1.0 - falls * falls) + 0.5 * bump(seg(thud, 0.0, 0.2))),
            HUGE * eo(seg(falls, 0.0, 0.3)),
            way,
            0.0,
        );
    } else {
        fx.star(up(off(s.me, way, 0.9, 0.0), OVER + 0.3), 1.5, LAMP, since, s.seed);
    }
}

/// The huge ball on its way: heavy, it starts late. It goes over the enemy, which sticks to it like chewing gum and comes round
/// with it, is the cushion between it and the next one, and comes off again on its own mat, as flat as a coin.
fn steamrolls(fx: &mut Fx, s: &Strike, shot: &Shot) {
    if shot.gone < 0.0 {
        return;
    }
    let start = off(s.me, shot.at(0.02).1, 1.05 + HUGE, 0.0);
    if s.age <= 0.0 {
        let u = lerp(shot.u, shot.u * shot.u, 0.75);
        let (p, head) = shot.at(u);
        let k = eio(seg(u, 0.0, 0.2));
        let at = along(start, off(p, head, -HUGE, 0.0), k);
        for i in 0..3u64 {
            let own = (3.0 * s.t + i as f64 / 3.0).fract();
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            fx.puff(
                up(off(at, head, -HUGE - 0.9 * own, side * (0.7 + 0.6 * own)), 0.4),
                0.6 * seg(u, 0.05, 0.2),
                hex(0xe2d6ce),
                own,
                s.seed + i,
            );
        }
        fx.streaks(
            up(off(at, head, -HUGE, 0.0), 1.2),
            head,
            3.0,
            1.4,
            WHITE,
            0.8 * seg(u, 0.2, 0.5),
        );
        chrome(fx, up(at, OVER), HUGE, head, u * shot.len / (TAU * HUGE));
        return;
    }
    let (touch, head) = shot.at(1.0);
    let hits = off(touch, head, -HUGE, 0.0);
    let Some(first) = s.blows.first() else {
        let u = s.on(0.0, 1.6);
        let at = off(hits, head, 6.0 * eo(u), 0.0);
        chrome(fx, up(at, OVER), HUGE * (1.0 - ei(s.on(1.6, 2.2))), head, eo(u));
        return;
    };
    let b = seen(s);
    if first.shielded {
        // off the dome, and back the way it came
        let u = seg(b, 0.0, 2.6);
        chrome(
            fx,
            up(off(hits, head, -9.0 * eo(u), 0.0), OVER),
            HUGE * (1.0 - ei(seg(b, 2.2, 2.7))),
            head,
            -eo(u),
        );
        return;
    }
    let c = first.at;
    // on to the next one, if there is one, else a little up the page and back
    let next =
        (s.blows.iter()).find(|n| n.ball != first.ball && !matches!(n.kind, HitKind::Chord(_) | HitKind::FlyOn(_)));
    let (turns_at, far, way) = match next {
        Some(n) => {
            let way = angle(c, n.at);
            (n.slot as f64 / 2.0, off(n.at, way, -1.0 - HUGE, 0.0), way)
        }
        None => (1.0, off(c, head, 2.4, 0.0), head),
    };
    let turns_at = turns_at.max(FLAT + 0.3);
    // how far round it the enemy is: 0 on top, PI under it, more the further it rolls
    let (at, round) = if b < FLAT {
        (along(hits, c, eo(seg(b, 0.0, FLAT))), PI)
    } else if b < turns_at {
        let u = seg(b, FLAT, turns_at);
        (along(c, far, u), lerp(PI, 2.5 * PI, u))
    } else if b < PEELS {
        let u = seg(b, turns_at, PEELS);
        (along(far, c, eio(u)), lerp(2.5 * PI, -PI, eio(u)))
    } else {
        let u = seg(b, PEELS, OFF);
        (
            polar(c, way_out(s, c, head + PI, first.ball), 13.0 * u * (0.45 + 0.55 * u)),
            -PI,
        )
    };
    let sticks = (FLAT..PEELS).contains(&b) && !first.popped;
    let h = if sticks { UNDER } else { OVER };
    // where it was rolled on to the paper, it left its print
    if !first.popped && b > turns_at {
        let u = seg(b, turns_at, PEELS);
        let printed = along(far, c, eio(lerp(0.0, 1.0, 0.44)));
        if eio(u) > eio(0.44) {
            let a = 0.75 * (1.0 - s.on(2.9, 3.6));
            fx.paper()
                .disc(printed, 1.15, INK, 0.7 * a)
                .disc(printed, 1.03, first.glass, a)
                .ring(printed, 0.7, 0.12, WHITE, 0.7 * a);
        }
    }
    let k = 1.0 - ei(seg(b, OFF - 0.25, OFF));
    fx.streaks(
        up(off(at, way, if b < turns_at { -HUGE } else { HUGE }, 0.0), 1.2),
        if b < turns_at { way } else { way + PI },
        2.2,
        1.4,
        WHITE,
        if b > FLAT && b < PEELS { 0.6 } else { 0.0 },
    );
    chrome(fx, up(at, h), HUGE * k, way, round / TAU + 0.3);
    if first.popped {
        return;
    }
    let pose = if b < FLAT {
        // it goes under
        Pose {
            squash: -0.55 * eo(seg(b, 0.0, FLAT)),
            way: head,
            ..Pose::REST
        }
    } else if b < PEELS {
        let up_ = cos(round);
        let o = off(at, way, 0.9 * HUGE * sin(round), 0.0);
        Pose {
            off: (o.0 - c.0, o.1 - c.1),
            size: if up_ > 0.08 { 0.98 } else { 0.05 },
            squash: -0.72 * (1.0 - up_.max(0.0)),
            way,
            ..Pose::REST
        }
    } else {
        // as flat as a coin; then it pops round again
        let flat = 1.0 - eo(seg(b, 2.75, 2.85));
        Pose {
            size: 1.0 + 0.34 * flat + 0.14 * ring((b - 2.8) * s.beat, 3.0, 0.5),
            lift: 0.9 * bump(seg(b, 2.78, 3.2)),
            roll: 9.0 * ring((b - 2.8) * s.beat, 2.0, 0.8),
            ..Pose::REST
        }
    };
    fx.pose(first.ball, pose);
}

/// The way from `c` on which the huge ball rolls over nobody, as near to `back` as there is one; `own` lies at `c` itself.
fn way_out(s: &Strike, c: P, back: f64, own: usize) -> f64 {
    let room = |a: f64| {
        (s.foes.iter().chain(&s.mates))
            .filter(|f| f.ball != own)
            .map(|f| {
                let on = dist(c, f.at) * cos(angle(c, f.at) - a);
                dist(polar(c, a, on.max(0.0)), f.at)
            })
            .fold(1.1 + HUGE, f64::min)
    };
    (0..12)
        .map(|i| back + 0.5 * f64::from((i + 1) / 2) * if i % 2 == 0 { 1.0 } else { -1.0 })
        .fold(
            (back, 0.0),
            |best, a| if room(a) > best.1 + 0.1 { (a, room(a)) } else { best },
        )
        .0
}

/// The spring behind its own ball: pulled back on the beats, let go as the shot leaves.
fn plunger(fx: &mut Fx, s: &Strike, shot: &Shot, way: f64) {
    let go = leaves(s, shot);
    let mut pull = 0.0;
    for (b, to) in [(-3.6, 0.4), (-3.1, 0.8), (go - 0.3, 0.95)] {
        pull = lerp(pull, to, pop(s.on(b, b + 0.22)));
    }
    let since = s.since(go);
    if since >= 0.0 {
        pull = -0.75 * ring(since, 3.0, 0.7);
        if since < 0.05 {
            pull = lerp(0.95, -0.75, since / 0.05);
        }
    } else {
        pull += 0.03 * sin(s.t * 70.0) * s.on(-3.1, -2.8);
    }
    let there = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(-1.2, -0.6)));
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), way, -pull),
            squash: if since >= 0.0 {
                -0.25 * fade(since, 0.15)
            } else {
                -0.12 * pull
            },
            way,
            ..Pose::REST
        },
    );
    if there <= 0.05 {
        return;
    }
    // a coil from the plate to the ball
    let plate = off(s.me, way, -3.5 * there, 0.0);
    let ball = off(s.me, way, -pull - 1.0, 0.0);
    let n = 10;
    let coil: Vec<(P, f64)> = (0..=n)
        .map(|i| {
            let side = if i == 0 || i == n {
                0.0
            } else if i % 2 == 0 {
                0.62
            } else {
                -0.62
            };
            (
                off(along(plate, ball, f64::from(i) / f64::from(n)), way, 0.0, side * there),
                0.13,
            )
        })
        .collect();
    fx.pipe(MID - 0.3, &coil, hex(0x9aa6bd), 0.5);
    let mut t = Tool::new(Place::along(up(plate, MID), way));
    t.bar(-0.42, -1.05 * there, 0.0, 1.05 * there, NAVY)
        .bar(-0.02, -0.9 * there, 0.2, 0.9 * there, BRASS)
        .metal();
    for y in [-0.7, 0.7] {
        t.dot((-0.2, y * there), 0.13, BRASS_HI);
    }
    fx.tool(t);
}

/// The chrome ball: dropped in front of the plunger, knocked, along its way, on to whoever else it hits, and home.
fn rolls(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let way = shot.at(0.02).1;
    let start = off(s.me, way, 1.0 + BALL, 0.0);
    if shot.gone < 0.0 {
        let falls = s.on(-3.9, -3.55);
        if falls > 0.0 {
            let h = MID + 0.4 + 7.0 * (1.0 - falls * falls) + 0.9 * bump(s.on(-3.55, -3.2));
            chrome(fx, up(start, h), BALL * eo(seg(falls, 0.0, 0.4)), way, 0.0);
        }
        return;
    }
    if s.age <= 0.0 {
        let k = seg(shot.u, 0.0, 0.12);
        let (p, head) = shot.at(shot.u);
        let p = along(start, p, k);
        let tail = shot.tail_at(shot.u, 3.2);
        fx.trail(MID, &tail, 0.75 * BALL, GLEAM, 0.85);
        if matches!(shot.on, On::Ball | On::Dome | On::Note) && s.age >= 0.0 {
            // in it, for as long as the picture stands
            chrome(fx, up(off(p, head, -BALL * 0.9, 0.0), MID + 0.4), BALL, head, 0.2);
        } else {
            chrome(fx, up(p, MID + 0.4), BALL, head, shot.u * shot.len / (TAU * BALL));
        }
        if shot.gone < 0.12 {
            fx.star(up(off(s.me, way, 1.0, 0.0), MID), 1.1, LAMP, shot.gone, s.seed);
        }
        return;
    }
    // off the first, on to the next if there is one, and home
    let (touch, head) = shot.at(1.0);
    let mut from = off(touch, head, -BALL, 0.0);
    let mut since = s.age;
    for w in s.blows.windows(2) {
        if w[1].ball == w[0].ball {
            continue;
        }
        let long = w[0].age - w[1].age;
        let to = off(w[1].at, angle(from, w[1].at), -1.0 - BALL, 0.0);
        if w[1].age < 0.0 {
            // (back off the first and round it, the more the further behind it the next one stands: never over it)
            let u = 1.0 + w[1].age / long.max(0.01);
            let back = angle(w[0].at, from);
            let turn = angle(w[0].at, to) - back;
            let side = if sin(turn) < 0.0 { -1.0 } else { 1.0 };
            let round = along(
                along(from, to, 0.5),
                off(from, back, 1.0, 4.2 * side),
                (1.0 - cos(turn)) / 2.0,
            );
            let path = curve(from, round, to, 24);
            let (p, head) = along_path(&path, u);
            let tail: Vec<P> = (0..=6)
                .map(|i| along_path(&path, u * lerp(0.4, 1.0, f64::from(i) / 6.0)).0)
                .collect();
            fx.trail(MID, &tail, 0.7 * BALL, GLEAM, 0.8);
            chrome(fx, up(p, MID + 0.4 + 1.5 * bump(u)), BALL, head, 2.0 * u);
            return;
        }
        from = to;
        since = w[1].age;
    }
    let long = 2.9 * s.beat;
    let u = seg(since, 0.0, long);
    let gone = seg(since, long + 0.05, long + 0.3);
    if gone >= 1.0 {
        return;
    }
    let home = off(s.me, angle(s.me, from), 1.0 + BALL, 0.0);
    let d = dist(from, home);
    let far = lerp(eo(u), u, 0.35);
    // (first back the way it came, so that it does not roll over what it has just hit)
    let hit = s.blows.last().map_or(from, |b| b.at);
    let side = if rnd(s.seed, 9) > 0.5 { 1.5 } else { -1.5 };
    let back = off(from, angle(hit, from), 0.3 * d + 2.0, side);
    let (p, head) = along_path(&curve(from, back, home, 24), far);
    let h = MID + 0.4 + 2.2 * (bump(seg(since, 0.0, 0.3)) + 0.3 * bump(seg(since, 0.3, 0.48)));
    chrome(fx, up(p, h), BALL * (1.0 - gone), head, far * d / (TAU * BALL));
    if u >= 1.0 {
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), head, 0.25 * fade(since - long, 0.2)),
                ..Pose::REST
            },
        );
    }
}

// ---- FLIPPERS: this time the enemy is the ball

/// A flipper, `long`, its pin at `pin`, its tip toward `ang`, `k` grown: cream in a red rubber, a star on the cap of its pin
/// (`cap`; without it, the bare bolt).
fn flipper(fx: &mut Fx, pin: P, h: f64, ang: f64, long: f64, k: f64, cap: bool) {
    if k <= 0.05 {
        return;
    }
    let r = |x: f64| x * long * k;
    let mut t = Tool::new(Place::facing(up(pin, h), ang));
    let line = [(0.0, 0.0), (long * k, 0.0)];
    t.taper(&line, r(0.225), r(0.132), RUBBER)
        .flat()
        .taper(&line, r(0.155), r(0.066), PEARL)
        .taper(&[(r(0.28), r(0.05)), (r(0.86), r(0.022))], r(0.026), r(0.014), WHITE)
        .flat();
    if cap {
        t.dot((0.0, 0.0), r(0.165), PEARL).slab(&star(r(0.135)), CAP).flat();
    } else {
        t.dot((0.0, 0.0), r(0.1), SILVER)
            .metal()
            .oval((0.0, 0.0), r(0.045), r(0.045), NAVY_LO)
            .flat();
    }
    fx.tool(t);
}

/// The pair under the ball at `at`: at rest (0) they hold it, at 1 they have flipped. `k` is how far they are out.
fn pair(fx: &mut Fx, at: P, h: f64, left: f64, right: f64, k: f64) {
    for (side, flip) in [(-1.0, left), (1.0, right)] {
        let pin = (at.0 + side * 2.15, at.1 + 0.55);
        let ang = lerp(0.52, -0.55, flip);
        let ang = if side < 0.0 { ang } else { PI - ang };
        flipper(fx, pin, h, ang, 1.75, k, true);
    }
}

/// How long a giant flipper is, how far its pin stands from the middle between the two, and how far below the mat's middle.
const LENGTH: f64 = 3.3;
const PINS: (f64, f64) = (3.4, 0.2);
/// A flipper's angle down from level: at rest, flipped, stretched as far up as it goes, and hanging.
const RESTS: f64 = 0.5;
const FLIPS: f64 = -0.5;
const STRETCHED: f64 = -1.08;
const HANGS: f64 = 1.2;
/// Where the ball lies between the two, and where it comes to lie once it has gone down the middle.
const CRADLE: f64 = 0.32;
const DRAIN: f64 = 3.7;

/// The beat the picture is at: it stands still on the one.
fn seen(s: &Strike) -> f64 {
    if s.b < 0.0 { s.b } else { s.age / s.beat }
}

/// Where the two giant flippers stand: the middle of the mat over them, and how far their table is turned (0 upright).
struct Table {
    at: P,
    turn: f64,
}

impl Table {
    /// Upright if there is room for them and for the ball going down the middle, else leaning a little toward the free side.
    fn of(s: &Strike) -> Table {
        let at = s.blows.first().map_or(s.to, |b| b.at);
        let others: Vec<P> = (s.foes.iter().chain(&s.mates))
            .map(|b| b.at)
            .filter(|&p| dist(p, at) > 0.5)
            .collect();
        let room = |turn: f64| {
            let t = Table { at, turn };
            let ways = [
                ((0.0, 1.8), (0.0, DRAIN)),
                ((-PINS.0, PINS.1), (-0.5, 1.8)),
                ((PINS.0, PINS.1), (0.5, 1.8)),
            ];
            let near = ways
                .iter()
                .flat_map(|&(p, q)| (0..=4).map(move |i| along(p, q, f64::from(i) / 4.0)))
                .flat_map(|p| others.iter().map(move |&o| (p, o)))
                .map(|((x, y), o)| dist(t.on(x, y), o))
                .fold(2.0, f64::min);
            let edge = |p: P| p.0 > 1.0 && p.1 > 1.0 && p.0 < s.page.0 - 1.0 && p.1 < s.page.1 - 1.0;
            let off_page = if edge(t.on(0.0, DRAIN)) { 0.0 } else { 1.5 };
            3.0 * near - turn.abs() - off_page
        };
        let turns = (-4..=4).map(|i| 0.14 * f64::from(i));
        let turn = turns.max_by(|&a, &b| room(a).total_cmp(&room(b))).unwrap_or(0.0);
        Table { at, turn }
    }

    /// The page point `x` to the right of the mat's middle and `y` down the table.
    fn on(&self, x: f64, y: f64) -> P {
        off(self.at, self.turn, x, y)
    }

    /// Where the pin of the flipper on the `side` (-1 left, 1 right) is.
    fn pin(&self, side: f64) -> P {
        self.on(side * PINS.0, PINS.1)
    }

    /// The angle over the page at which that flipper points, `a` down from level.
    fn points(&self, side: f64, a: f64) -> f64 {
        self.turn + if side < 0.0 { a } else { PI - a }
    }
}

/// The beat at which the ball the flippers have is gone: it pops, it was never there, or a dome keeps it where it is.
fn lost(s: &Strike) -> f64 {
    let Some(first) = s.blows.first() else { return 0.0 };
    if first.shielded {
        return 0.0;
    }
    let gone = s.blows.iter().find(|b| b.ball == first.ball && b.popped);
    gone.map_or(f64::INFINITY, |b| b.slot as f64 / 2.0)
}

/// How far the flipper on the `side` hangs down at the beat `b`; the ball they had is lost at the beat `lost`.
fn swings(b: f64, side: f64, lost: f64) -> f64 {
    let own = if side < 0.0 { 0.0 } else { 1.0 };
    // a flip on the beat `t`: a breath down before it, up, and back
    let flip = |t: f64, k: f64| {
        let up_ = seg(b, t - 0.05, t + 0.07) * (1.0 - eio(seg(b, t + 0.24, t + 0.6)));
        (FLIPS - RESTS) * k * up_ + 0.16 * bump(seg(b, t - 0.34, t - 0.04))
    };
    if b < lost + 0.3 || lost > 3.0 {
        if b < 1.75 {
            return RESTS + if own <= lost { flip(own, 1.0) } else { 0.0 };
        }
        // both together, and they stay up: so proud
        let up_ = seg(b, 1.95, 2.08);
        let a = lerp(RESTS + 0.16 * bump(seg(b, 1.7, 1.96)), STRETCHED, up_) + 0.03 * sin(b * 40.0) * up_;
        // down the middle! Far too late they flap like mad, and then they hang
        let flap = |t: f64| bump(seg(b, t, t + 0.22));
        let late = flap(3.16) + flap(3.4) + 0.8 * flap(3.64);
        let down = seg(b, 3.08, 3.17);
        let tired = eio(seg(b, 3.8, 4.05));
        let a = lerp(a, RESTS, down) - 0.95 * late;
        return lerp(a, HANGS, tired) - 0.35 * bump(seg(b, 4.12, 4.3));
    }
    // nothing there any more: they go on flapping, slower and slower, and droop
    let b = b - lost;
    let t = own * 0.25;
    let flap = |t: f64, k: f64, long: f64| k * bump(seg(b, t, t + long));
    let nothing = flap(0.5 + t, 1.0, 0.3) + flap(1.0 + t, 0.75, 0.36) + flap(1.5 + t, 0.4, 0.4);
    lerp(RESTS, HANGS, eio(seg(b, 1.65, 2.1))) - 0.95 * nothing
}

fn flippers(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    small_flippers(fx, s);
    lanes(fx, s);
    let table = Table::of(s);
    let b = seen(s);
    let lost = lost(s);
    let k = pop(s.on(-1.6, -1.25)) * (1.0 - ei(seg(b, lost + 2.6, lost + 3.1)));
    if k <= 0.0 {
        return;
    }
    let bare = if s.shots.len() > 1 { 0.0 } else { f64::INFINITY };
    for side in [-1.0, 1.0] {
        let a = swings(b, side, lost);
        let pin = table.pin(side);
        // the crescent of a flip, white, behind it
        let was = swings(b - 0.12, side, lost);
        if a < was - 0.12 && s.age > 0.0 {
            let (from, to) = (table.points(side, was), table.points(side, a));
            fx.blade(up(pin, LOW), 0.78 * LENGTH, from, to, 1.1, WHITE, 0.85);
        }
        let cap = side > 0.0 || b < bare;
        flipper(fx, pin, LOW, table.points(side, a), LENGTH, k, cap);
    }
    batted(fx, s, &table, b, lost);
    star_cap(fx, s, &table);
}

/// The enemy between the giant flippers: it lies in them and looks about, is batted up three times, and goes straight
/// down the middle.
fn batted(fx: &mut Fx, s: &Strike, table: &Table, b: f64, lost: f64) {
    let Some(first) = s.blows.first().filter(|b| b.slot == 0) else {
        return;
    };
    // where it is on their table, how high, how far rolled, and how much bigger than itself
    let mut at = (0.0, 0.0);
    let (mut lift, mut roll, mut squash, mut way) = (0.0, 0.0, 0.0, PI / 2.0);
    if b < 0.0 {
        // it slides down into them, and looks left, and looks right
        let down = pop(seg(b, -1.3, -0.95));
        let look = -bump(seg(b, -0.95, -0.52)) + bump(seg(b, -0.5, -0.06));
        at = (0.34 * look, CRADLE * down);
        roll = 34.0 * look;
        squash = -0.1 * bump(seg(b, -1.15, -0.9));
    } else if b < lost || (s.age <= 0.0 && !first.shielded) {
        // from where to where, by what height over their table and over the page, and how many turns
        let (from, to, high, lifts, turns) = match b {
            _ if b < 1.0 => ((0.0, CRADLE), (0.75, 0.1), 2.2, 5.0, 1.0),
            _ if b < 2.0 => ((0.75, 0.1), (0.0, CRADLE), 3.0, 8.0, -1.5),
            _ => ((0.0, CRADLE), (0.0, CRADLE), 4.4, 14.0, 2.0),
        };
        if b < 3.0 {
            let u = b.rem_euclid(1.0);
            let u = if b >= 2.0 { lerp(u, eio(u), 0.35) } else { u };
            let (x, y) = along(from, to, u);
            at = (x, y - high * bump(u));
            lift = lifts * bump(u);
            roll = 360.0 * turns * u;
            // (it is still in the flipper for the length of the blow)
            let hit = if b < 2.0 { -0.34 } else { -0.4 };
            squash = hit * fade(u, 0.16) - 0.16 * bump(seg(u, 0.9, 1.1)) + 0.14 * bump(seg(u, 0.1, 0.4));
            way = PI / 2.0
                + if b < 1.0 {
                    0.45
                } else if b < 2.0 {
                    -0.45
                } else {
                    0.0
                };
            if b >= 2.55 {
                // straight down the middle
                let speed = seg(b, 2.55, 2.8);
                let p = table.on(at.0, at.1 - 1.1);
                fx.streaks(up(p, MID), table.turn + PI / 2.0, 3.2 * speed, 0.8, WHITE, 0.9 * speed);
            }
        } else {
            // through between them, a bounce on the bare page, and there it lies; and it hops home by itself
            let down = seg(b, 3.0, 3.18);
            let home = seg(b, 3.55, 3.9);
            let y = lerp(CRADLE, DRAIN, down) + 0.25 * bump(seg(b, 3.18, 3.34));
            at = (0.0, lerp(y, 0.0, eio(home)));
            lift = 0.8 * bump(seg(b, 3.18, 3.4)) + 2.6 * bump(home);
            roll = 200.0 * eo(seg(b, 3.0, 3.5)) * (1.0 - home);
            squash = -0.26 * fade(b - 3.18, 0.16) - 0.24 * fade(b - 3.9, 0.3);
            if down < 1.0 {
                let p = table.on(0.0, y - 1.1);
                fx.streaks(up(p, MID), table.turn + PI / 2.0, 3.2, 0.8, WHITE, 0.9);
            }
            fx.dust(table.on(0.0, DRAIN + 0.4), 1.3, (b - 3.16) / 0.9, s.seed + 5);
            fx.dust(first.at, 1.2, (b - 3.88) / 0.7, s.seed + 6);
        }
    } else if first.shielded {
        // (its dome took it: it only hops)
        lift = 0.9 * bump(seg(b, 0.0, 0.5));
    } else {
        return;
    }
    let at = table.on(at.0, at.1);
    let shakes = if s.age <= 0.0 && s.now >= 0.0 {
        0.07 * sin(s.t * 90.0)
    } else {
        0.0
    };
    fx.pose(
        first.ball,
        Pose {
            off: (at.0 - first.at.0 + shakes, at.1 - first.at.1),
            lift,
            roll,
            squash,
            way: way + table.turn,
            white: if (0.0..3.0).contains(&b) {
                fade(b.rem_euclid(1.0), 0.2)
            } else {
                0.0
            },
            ..Pose::REST
        },
    );
    // the blow itself, where the rubber meets the glass
    let clacks: &[(f64, f64, f64)] = &[(0.0, -0.75, 1.75), (1.0, 1.25, 1.75), (2.0, 0.0, 2.2)];
    for &(t, x, r) in clacks {
        let age = if t <= 0.0 { s.now } else { s.since(t) };
        if t <= lost && age >= 0.0 && (t <= 0.0 || !first.shielded) {
            let p = table.on(x, CRADLE + 1.05);
            fx.star(up(p, LOW), r, colour(s, first, None), age, s.seed + 31 + t as u64);
            fx.flash(up(p, 2.0), LAMP, 0.9, 3.0, age);
        }
    }
}

/// The cap of the left flipper's pin: the first clack knocks it off, over to the neighbour, tock, and off its head once more.
fn star_cap(fx: &mut Fx, s: &Strike, table: &Table) {
    let mut from = table.pin(-1.0);
    let mut since = s.age;
    if s.shots.len() < 2 || since <= 0.0 {
        return;
    }
    let mut done = 0.0;
    let own = |b: &&Blow| b.slot > 0 && !matches!(b.kind, HitKind::FlyOn(_) | HitKind::ThrownBack);
    let first = s.blows.first().map_or(usize::MAX, |b| b.ball);
    for (i, b) in s.blows.iter().filter(own).filter(|b| b.ball != first).enumerate() {
        // against its rim the first time; then up off it, and down on it again
        let touch = polar(b.at, angle(b.at, table.at), 1.0 + 0.5 * CAP_R);
        let long = since - b.age;
        if b.age < 0.0 {
            let u = seg(since, 0.0, long);
            let at = along(from, touch, u);
            let way = angle(from, touch);
            if i == 0 {
                fx.streaks(up(off(at, way, -0.7, 0.0), MID), way, 2.0, 0.7, WHITE, 0.9);
            }
            cap(fx, up(at, MID + 0.8 + 5.0 * bump(u)), done + 15.0 * since, 1.0);
            return;
        }
        fx.star(
            up(touch, MID + 0.2),
            1.2,
            colour(s, b, None),
            b.now,
            s.seed + 51 + i as u64,
        );
        done += 15.0 * long;
        (from, since) = (touch, b.age);
    }
    // it falls off, spins on its rim and lies
    let u = seg(since, 0.0, 1.1 * s.beat);
    let gone = ei(seg(since, 1.5 * s.beat, 2.0 * s.beat));
    if gone >= 1.0 {
        return;
    }
    let at = (from.0 - 1.1 * s.dir() * eo(u), from.1 + 1.7 * eo(u));
    let rocks = ring(since, 3.0, 1.1 * s.beat);
    let place = Place::facing(up(at, MID + 0.3 + 1.6 * bump(seg(u, 0.0, 0.5))), done + 4.0 * eo(u));
    cap_at(fx, place.scaled(1.0 - 0.3 * rocks.abs(), 1.0 - gone), 1.0 - 0.4 * gone);
}

/// How big the cap is once it flies.
const CAP_R: f64 = 0.78;

/// The star cap in the air, spinning.
fn cap(fx: &mut Fx, at: P3, spin: f64, k: f64) {
    cap_at(fx, Place::facing(at, spin), k);
}

fn cap_at(fx: &mut Fx, place: Place, k: f64) {
    let r = CAP_R * k;
    let mut t = Tool::new(place);
    t.oval((0.0, 0.0), r, r, PEARL)
        .oval((0.0, 0.0), 0.84 * r, 0.84 * r, hex(0xffffff))
        .slab(&star(0.8 * r), CAP)
        .flat();
    fx.tool(t);
}

/// The small flippers of its own balls: they spring out, clack, clack on the beats, and the shooter's clack once more as the
/// lights start to run.
fn small_flippers(fx: &mut Fx, s: &Strike) {
    let go = s.shots.first().map_or(-2.5, |shot| leaves(s, shot));
    for (i, m) in s.mates.iter().enumerate() {
        let b0 = -4.0 + 0.2 * i as f64;
        let k = pop(s.on(b0, b0 + 0.3));
        let flap = |b: f64, high: f64| high * bump(s.on(b - 0.04, b + 0.34));
        let mine = m.ball == s.who;
        let last = if mine { flap(go, 1.0) } else { 0.0 };
        let flip = flap(-3.0, 0.8) + flap(-2.0, 1.0) + last;
        let given = s.given.iter().any(|g| g.ball == m.ball);
        if s.age < 0.0 || !given {
            let left = if given { 1.0 } else { 1.0 - ei(s.on(1.0, 1.6)) };
            pair(fx, m.at, LOW, flip, flip, k * left);
        }
        let hop = 1.1 * bump(s.on(-3.0, -2.62)) + 2.2 * bump(s.on(-2.0, -1.45));
        fx.pose(
            m.ball,
            Pose {
                lift: hop + if mine { 1.4 * bump(s.on(go, go + 0.42)) } else { 0.0 },
                squash: -0.14 * (fade(s.since(-2.6), 0.16) + fade(s.since(-1.45), 0.16)),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
}

/// The arrow lights printed on the page, from the shooter to the enemy: they light up one after another as the shot would
/// run, and go out behind it.
fn lanes(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    const APART: f64 = 1.75;
    let n = ((shot.len - 4.8) / APART).max(1.0) as usize;
    for i in 0..n {
        let u = (2.9 + APART * i as f64) / shot.len.max(1.0);
        let (at, way) = shot.at(u);
        let there = pop(s.on(-3.6 + 0.6 * u, -3.3 + 0.6 * u)) * (1.0 - ei(s.on(0.2 + 0.6 * u, 0.5 + 0.6 * u)));
        if there <= 0.05 {
            continue;
        }
        let since = shot.gone - u * flight(shot);
        let lit = if since < 0.0 { 0.0 } else { 0.4 + 0.6 * fade(since, 0.5) };
        let head = |k: f64| {
            let k = k * there;
            [
                off(at, way, 0.78 * k, 0.0),
                off(at, way, -0.42 * k, 0.72 * k),
                off(at, way, -0.18 * k, 0.0),
                off(at, way, -0.42 * k, -0.72 * k),
            ]
        };
        let grown = 1.0 + 0.3 * fade(since, 0.3);
        fx.paper()
            .poly(&head(1.75 * grown), NAVY_LO, 1.0)
            .poly(&head(1.42 * grown), PEARL, 1.0)
            .poly(&head(1.0 * grown), hex(0x8a5a18), 1.0);
        if lit > 0.0 {
            fx.light()
                .poly(&head(1.42 * grown), PEARL, lit)
                .poly(&head(1.0 * grown), AMBER, lit);
            fx.pool(at, 2.0, AMBER, 0.8 * (lit - 0.4));
        }
    }
}

/// What FLIPPERS leaves: where the two giant ones have rubbed over the paper.
fn swept(fx: &mut Fx, s: &Strike) {
    let table = Table::of(s);
    for side in [-1.0, 1.0] {
        let pin = table.pin(side);
        for (i, r) in [0.55, 0.7, 0.84, 0.97].into_iter().enumerate() {
            let own = 0.12 * rnd(s.seed, 70 + i as u64 + if side < 0.0 { 0 } else { 10 });
            let (a, b) = (
                table.points(side, RESTS - own),
                table.points(side, STRETCHED + 2.0 * own),
            );
            fx.paper().arc(pin, r * LENGTH, 0.13, a, b, RUBBER_LO, 0.42);
        }
    }
}

/// What its balls wear: the flippers that hold them. They toss it a little, once a bar; what comes they bat away, and
/// that breaks them.
fn held(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Shield {
        return;
    }
    let Some(gone) = w.ended else {
        let u = seg((w.age / w.beat).rem_euclid(4.0), 3.0, 3.45);
        let flip = 0.7 * bump(u);
        pair(fx, w.at, LOW, flip, flip, 1.0);
        if u > 0.0 && u < 1.0 {
            fx.pose(
                w.ball,
                Pose {
                    lift: 1.8 * bump(u),
                    ..Pose::REST
                },
            );
        }
        return;
    };
    // clack: both go up as far as they can; their pins give, and they fly
    let flip = 1.35 * eo(seg(gone, 0.0, 0.06));
    if gone < 0.16 {
        pair(fx, w.at, MID + 0.5, flip, flip, 1.0);
    } else {
        let u = seg(gone, 0.16, 0.95);
        for side in [-1.0, 1.0] {
            let pin = (
                w.at.0 + side * (2.15 + 3.2 * eo(u)),
                w.at.1 + 0.55 - 2.2 * bump(u) + 1.6 * u,
            );
            let ang = if side < 0.0 { -0.9 } else { PI + 0.9 } + side * 9.0 * u;
            flipper(
                fx,
                pin,
                MID + 0.5 + 3.0 * bump(u),
                ang,
                1.75,
                1.0 - ei(seg(u, 0.7, 1.0)),
                true,
            );
        }
    }
    fx.star(up((w.at.0, w.at.1 - 1.5), MID + 0.4), 1.5, LAMP, gone, w.seed);
    fx.pose(
        w.ball,
        Pose {
            lift: 2.6 * bump(seg(gone, 0.0, 0.4)),
            ..Pose::REST
        },
    );
}

// ---- MULTIBALL: the break, and the enemy is the ball at the front

/// How big the pool balls are, how far apart two of them lie in the triangle, and how wide the table's rim is.
const POOL: f64 = 0.94;
const RACKED: f64 = 1.95;
const RIM: f64 = 0.62;
/// The cloth, its shade under the rim, and the wood.
const CLOTH: Col = hex(0x23a05c);
const CLOTH_LO: Col = hex(0x126a42);
const WOOD: Col = hex(0xb4682c);
const WOOD_HI: Col = hex(0xe6a45c);
const WOOD_LO: Col = hex(0x5b2a18);
/// The chalk on the cue's tip.
const CHALK: Col = hex(0x4aa8ff);
/// The black ball.
const BLACK: Col = hex(0x262a38);
/// The five coloured ones, and which of them are half white.
const FIVE: [(Col, bool); 5] = [
    (hex(0xe8342c), false),
    (hex(0x2f62e6), true),
    (hex(0xff8f1c), false),
    (hex(0x9a45d8), true),
    (BLACK, false),
];
/// The beats: the triangle stands, the balls are in it, it goes, the white ball lies, and the cue strikes it.
const RACK: f64 = -3.5;
const SET: f64 = -2.0;
const STRUCK: f64 = -0.32;

/// The pool table under the enemies.
struct Pool {
    /// The enemy at the front of the triangle, and the way the triangle opens behind it.
    front: P,
    way: f64,
    /// Where the white ball lies before the break.
    white: P,
    /// The table's corners, its rim's outer edge.
    lo: P,
    hi: P,
    /// Which way over the page its far side is from the shooter: 1 to the right.
    dir: f64,
}

impl Pool {
    fn of(s: &Strike) -> Pool {
        let front = s.blows.first().map_or(s.to, |b| b.at);
        let base = angle(s.me, front);
        let others: Vec<P> = (s.foes.iter())
            .map(|b| b.at)
            .filter(|&p| dist(p, front) > 0.5)
            .collect();
        // how much room there is round what lies at `p`
        let room = |p: P| {
            let edge = (p.0 - 1.8)
                .min(s.page.0 - 1.8 - p.0)
                .min(p.1 - 1.8)
                .min(s.page.1 - 1.8 - p.1);
            others.iter().map(|&o| dist(o, p) - 1.0 - POOL).fold(edge, f64::min)
        };
        let good = |way: f64| {
            let rack = (0..5).map(|i| room(racked(front, way, i))).fold(0.12, f64::min);
            let white = room(off(front, way, -3.5, 0.0)).min(0.12);
            6.0 * rack + 3.0 * white - 0.5 * (way - base).abs()
        };
        let ways = (-10..=10).map(|i| base + 0.16 * f64::from(i));
        let way = ways.max_by(|&a, &b| good(a).total_cmp(&good(b))).unwrap_or(base);
        // (near enough to stand in the hit's picture with its cue)
        let white = [3.6, 3.3, 3.0]
            .into_iter()
            .map(|d| off(front, way, -d, 0.0))
            .find(|&p| room(p) > 0.0)
            .unwrap_or(off(front, way, -3.0, 0.0));
        // the table lies round all of them
        let all = || {
            let rack = (0..5).map(move |i| racked(front, way, i));
            others.iter().copied().chain([front, white]).chain(rack)
        };
        let least = |f: fn(P) -> f64| all().map(f).fold(f64::INFINITY, f64::min);
        let most = |f: fn(P) -> f64| all().map(f).fold(f64::NEG_INFINITY, f64::max);
        // (at least so wide, and not past the page)
        let span = |a: f64, b: f64, wide: f64, page: f64| {
            let (mut a, mut b) = (a - RIM - 1.15, b + RIM + 1.15);
            let more = ((wide - (b - a)) / 2.0).max(0.0);
            (a, b) = (a - more, b + more);
            let by = (0.35 - a).max(0.0) - (b - page + 0.35).max(0.0);
            ((a + by).max(0.35), (b + by).min(page - 0.35))
        };
        let (x0, x1) = span(least(|p| p.0), most(|p| p.0), 9.6, s.page.0);
        let (y0, y1) = span(least(|p| p.1), most(|p| p.1), 13.6, s.page.1);
        Pool {
            front,
            way,
            white,
            lo: (x0, y0),
            hi: (x1, y1),
            dir: s.dir(),
        }
    }

    /// The pockets: the four corners, and the middles of the two long sides.
    fn pockets(&self) -> [P; 6] {
        let k = 0.75 * RIM;
        let (x0, y0, x1, y1) = (self.lo.0 + k, self.lo.1 + k, self.hi.0 - k, self.hi.1 - k);
        let mid = (y0 + y1) / 2.0;
        [(x0, y0), (x1, y0), (x0, mid), (x1, mid), (x0, y1), (x1, y1)]
    }

    /// The ways a ball can run from `from` to `to` off one cushion or two, as a ball runs.
    fn banks(&self, from: P, to: P) -> Vec<Vec<P>> {
        let k = RIM + POOL;
        // (a cushion: whether it stands upright, and where)
        let cushions = [
            (true, self.lo.0 + k),
            (true, self.hi.0 - k),
            (false, self.lo.1 + k),
            (false, self.hi.1 - k),
        ];
        let mirror = |p: P, (tall, at): (bool, f64)| {
            if tall {
                (2.0 * at - p.0, p.1)
            } else {
                (p.0, 2.0 * at - p.1)
            }
        };
        let meets = |p: P, q: P, (tall, at): (bool, f64)| {
            let (a, b) = if tall { (p.0, q.0) } else { (p.1, q.1) };
            let u = (at - a) / (b - a);
            (u > 0.02 && u < 0.98).then(|| along(p, q, u))
        };
        // (on the cloth, and not in a corner)
        let on_it = |p: &P| {
            p.0 > self.lo.0 + k - 0.01
                && p.0 < self.hi.0 - k + 0.01
                && p.1 > self.lo.1 + k - 0.01
                && p.1 < self.hi.1 - k + 0.01
        };
        let mut ways: Vec<Vec<P>> = Vec::new();
        for (i, &c) in cushions.iter().enumerate() {
            if let Some(p) = meets(from, mirror(to, c), c).filter(on_it) {
                ways.push(vec![from, p, to]);
            }
            for (_, &d) in cushions.iter().enumerate().filter(|&(j, _)| j != i) {
                let last = mirror(to, d);
                if let Some(p) = meets(from, mirror(last, c), c).filter(on_it)
                    && let Some(q) = meets(p, last, d).filter(on_it)
                {
                    ways.push(vec![from, p, q, to]);
                }
            }
        }
        ways
    }

    /// The way of a ball of the triangle from `from` to the middle `to` of what it strikes: about `long`, clear of `balls`.
    fn banked(&self, from: P, to: P, long: f64, balls: &[P]) -> Vec<P> {
        let good = |w: &Vec<P>| {
            // (it was the break that sent it off: not back at the white ball; and not over whom it comes back to)
            let off_ = cos(angle(w[0], w[1]) - self.way);
            let last = [w[w.len() - 2], to];
            let others: Vec<P> = balls.iter().copied().filter(|&p| dist(p, to) > 0.5).collect();
            let near = clear(&w[..w.len() - 1], balls).min(clear(&last, &others));
            2.5 * near - 0.22 * (runs(w) - long).abs() + 0.8 * off_.min(0.3)
        };
        let best = (self.banks(from, to).into_iter()).max_by(|a, b| good(a).total_cmp(&good(b)));
        best.unwrap_or_else(|| vec![from, to])
    }

    /// The way of the white ball after the break, from `from` over a cushion or two to the pocket it will drop into: past
    /// everybody, and to one that is in the picture, near the enemies and not under the score.
    fn scratch(&self, from: P, balls: &[P]) -> Vec<P> {
        let n = balls.len().max(1) as f64;
        let sum = balls.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
        let mid = if balls.is_empty() {
            self.front
        } else {
            (sum.0 / n, sum.1 / n)
        };
        let good = |w: &Vec<P>| {
            let q = w[w.len() - 1];
            // (the camera shows more of the far side than of the shooter's)
            let high = if q.1 < self.lo.1 + 1.5 { 3.0 } else { 0.0 };
            let edge = if (q.0 - mid.0) * self.dir < 0.0 { 2.0 } else { 0.0 };
            7.0 * clear(w, balls) - 0.12 * (runs(w) - 11.0).abs() - 0.35 * dist(q, mid) - high - edge
        };
        let ways = self.pockets().into_iter().flat_map(|q| {
            let mut ways = self.banks(from, q);
            ways.push(vec![from, q]);
            ways
        });
        let best = ways.max_by(|a, b| good(a).total_cmp(&good(b)));
        best.unwrap_or_else(|| vec![from, self.pockets()[4]])
    }

    /// The pocket a ball at `from` drops into, away from `struck`, with nobody of `others` in between.
    fn pocket(&self, from: P, struck: P, others: &[P]) -> P {
        let good = |q: P| {
            let near = (1..=6)
                .map(|i| along(from, q, f64::from(i) / 6.0))
                .flat_map(|p| others.iter().map(move |&o| dist(p, o)))
                .fold(1.9, f64::min);
            5.0 * near - 0.4 * dist(from, q) + 0.8 * cos(angle(from, q) - angle(struck, from))
        };
        let all = self.pockets();
        (all.into_iter())
            .max_by(|&a, &b| good(a).total_cmp(&good(b)))
            .unwrap_or(all[0])
    }
}

/// How long the way `w` is.
fn runs(w: &[P]) -> f64 {
    w.windows(2).map(|q| dist(q[0], q[1])).sum()
}

/// How near the way `w` of a pool ball comes to any of `balls`, up to where it is clear of all of them.
fn clear(w: &[P], balls: &[P]) -> f64 {
    (w.windows(2))
        .flat_map(|q| (0..=6).map(move |i| along(q[0], q[1], f64::from(i) / 6.0)))
        .flat_map(|p| balls.iter().map(move |&o| dist(p, o)))
        .fold(1.95, f64::min)
}

/// Where the ball `i` of the five lies in the triangle behind the one at `front`.
fn racked(front: P, way: f64, i: usize) -> P {
    let row = 0.866 * RACKED;
    let (on, across) = [
        (row, -0.5 * RACKED),
        (row, 0.5 * RACKED),
        (2.0 * row, 0.0),
        (2.0 * row, -RACKED),
        (2.0 * row, RACKED),
    ][i.min(4)];
    off(front, way, on, across)
}

/// A pool ball, `r` big, rolled `turns` along `way`; `band` for one that is half white. `dark` as it drops into a pocket.
#[allow(clippy::too_many_arguments)]
fn pool_ball(fx: &mut Fx, at: P3, r: f64, way: f64, turns: f64, col: Col, band: bool, dark: f64) {
    if r <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, way));
    t.dot((0.0, 0.0), r, if band { PEARL } else { col });
    if band {
        // a belt round it, across its way, that comes round as it rolls
        let lean = 0.55 * sin(TAU * turns);
        let belt = |k: f64| {
            (0..=8).map(move |i| {
                let y = lerp(-0.94, 0.94, f64::from(i) / 8.0);
                let wide = (1.0 - y * y).max(0.0).sqrt();
                (r * wide * (0.62 * lean + k * 0.5).clamp(-0.97, 0.97), r * y)
            })
        };
        let pts: Vec<P> = belt(1.0)
            .chain(belt(-1.0).collect::<Vec<_>>().into_iter().rev())
            .collect();
        t.slab(&pts, col).flat();
    }
    // the black one has a white spot, with nothing in it
    let a = 0.45 * sin(TAU * turns);
    if col == BLACK {
        t.oval((0.6 * r * sin(a), 0.0), 0.42 * r * cos(a), 0.42 * r, PEARL)
            .flat();
    }
    t.oval(turned((-0.36 * r, 0.42 * r), way), 0.17 * r, 0.17 * r, WHITE)
        .hot();
    if dark > 0.0 {
        t.tint(NAVY_LO, 0.75 * dark);
    }
    fx.tool(t);
}

/// The point `p` of the upright screen on the page of a tool turned by `way`.
fn turned(p: P, way: f64) -> P {
    (p.0 * cos(way) - p.1 * sin(way), p.0 * sin(way) + p.1 * cos(way))
}

fn multiball(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    fx.no_ring();
    let pool = Pool::of(s);
    let b = seen(s);
    let popped = s.blows.first().is_none_or(|b| b.popped);
    let ends = if popped { 2.7 } else { 3.28 };
    table(fx, s, &pool, b, ends);
    triangle(fx, s, &pool);
    five(fx, s, &pool, b);
    white_ball(fx, s, &pool, b, if popped { 1.0 } else { 0.0 });
    cue(fx, s, &pool, b);
    // it leans into every stroke of the cue
    let stroke = 0.55 * (bump(s.on(-1.5, -1.0)) + bump(s.on(-1.0, -0.55))) + 0.9 * bump(s.on(-0.6, -0.2));
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, -stroke),
            squash: -0.16 * (fade(s.since(-4.0), 0.2) + fade(s.since(RACK), 0.2)),
            way: PI / 2.0,
            lift: 1.4 * bump(s.on(-4.0, -3.5)),
            ..Pose::REST
        },
    );
    // and they jump for joy: foul
    if !popped {
        for (i, f) in s.foes.iter().enumerate() {
            let t = 3.04 + 0.07 * i as f64;
            fx.pose(
                f.ball,
                Pose {
                    lift: 1.3 * bump(seg(b, t, t + 0.4)),
                    ..Pose::REST
                },
            );
        }
    }
}

/// The table: its cloth is rolled out under the enemies, its rim snaps up round it, and at `ends` it is rolled up again.
fn table(fx: &mut Fx, s: &Strike, pool: &Pool, b: f64, ends: f64) {
    let out = eo(s.on(-4.0, -3.55));
    let back = eio(seg(b, ends, ends + 0.72));
    if out <= 0.0 || back >= 1.0 {
        return;
    }
    let (lo, hi) = (pool.lo, pool.hi);
    // (it is rolled out from the shooter's side, and up again to it)
    let (x0, x1) = if s.side == 0 {
        (lo.0, lerp(lo.0, hi.0, out * (1.0 - back)))
    } else {
        (lerp(hi.0, lo.0, out * (1.0 - back)), hi.0)
    };
    let box_ = |x0: f64, y0: f64, x1: f64, y1: f64| [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let k = pop(s.on(-3.7, RACK)) * (1.0 - seg(back, 0.0, 0.3));
    let r = RIM * k;
    if k > 0.05 {
        fx.paper()
            .poly(&box_(x0 - 0.12, lo.1 - 0.12, x1 + 0.12, hi.1 + 0.12), INK, 1.0)
            .poly(&box_(x0, lo.1, x1, hi.1), WOOD, 1.0)
            .poly(&box_(x0 + 0.1, lo.1 + 0.1, x1 - 0.1, lo.1 + 0.24), WOOD_HI, 1.0)
            .poly(&box_(x0 + 0.1, lo.1 + 0.1, x0 + 0.24, hi.1 - 0.1), WOOD_HI, 1.0)
            .poly(
                &box_(x0 + r - 0.1, lo.1 + r - 0.1, x1 - r + 0.1, hi.1 - r + 0.1),
                WOOD_LO,
                1.0,
            );
    }
    fx.paper()
        .poly(&box_(x0 + r, lo.1 + r, x1 - r, hi.1 - r), CLOTH_LO, 1.0)
        .poly(
            &box_(x0 + r + 0.28 * k, lo.1 + r + 0.28 * k, x1 - r, hi.1 - r),
            CLOTH,
            1.0,
        );
    if k > 0.05 {
        for q in pool.pockets() {
            fx.paper()
                .disc(q, 0.98 * k, INK, 1.0)
                .disc(q, 0.88 * k, BRASS, 1.0)
                .disc(q, 0.68 * k, hex(0x0e0a14), 1.0);
        }
    }
    // the roll at its edge
    let rolls = if back > 0.0 { back } else { out };
    if rolls < 1.0 {
        let x = if s.side == 0 { x1 } else { x0 };
        let fat = 0.42 + 0.5 * if back > 0.0 { back } else { 1.0 - out };
        let line: Vec<(P, f64)> = (0..=4)
            .map(|i| ((x, lerp(lo.1 - 0.1, hi.1 + 0.1, f64::from(i) / 4.0)), fat))
            .collect();
        fx.pipe(LOW, &line, mix(CLOTH, CLOTH_LO, 0.35), 0.0);
    }
}

/// The wooden triangle: it drops round the enemy, holds the five as they pop up, and is lifted off.
fn triangle(fx: &mut Fx, s: &Strike, pool: &Pool) {
    let falls = s.on(RACK - 0.35, RACK);
    let lifted = ei(s.on(SET + 0.15, SET + 0.75));
    if falls <= 0.0 || lifted >= 1.0 {
        return;
    }
    let out = 1.0 + 0.22;
    let row = 0.866 * RACKED;
    let at = |on: f64, across: f64| {
        let p = off(pool.front, pool.way, on, across);
        off(p, pool.way, 5.0 * lifted, 0.0)
    };
    let corners = [
        at(-2.0 * out, 0.0),
        at(2.0 * row + out, RACKED + 1.732 * out),
        at(2.0 * row + out, -(RACKED + 1.732 * out)),
        at(-2.0 * out, 0.0),
        at(row, 0.5 * (RACKED + 1.732 * out)),
    ];
    let k = eo(seg(falls, 0.0, 0.5)) * (1.0 - 0.9 * lifted);
    let mid = at(row, 0.0);
    // (bigger the higher it is)
    let high = 6.0 * (1.0 - falls * falls) + 5.0 * lifted;
    let big = k * (1.0 + 0.09 * high);
    let line: Vec<(P, f64)> = corners[..4].iter().map(|&c| (along(mid, c, big), 0.24 * big)).collect();
    fx.pipe(MID + 0.6 + high, &line, WOOD_HI, 0.35);
    for (i, &c) in corners[..3].iter().enumerate() {
        fx.dust(c, 0.9, s.since(RACK) / 0.35, s.seed + 90 + i as u64);
    }
}

/// The five balls of the triangle: tok, tok, tok, tok, tok they are there; the break sends them off, off the cushions, each to
/// whom the rules say on its own eighth, and into a pocket.
fn five(fx: &mut Fx, s: &Strike, pool: &Pool, b: f64) {
    let own: Vec<&Blow> = (s.blows.iter())
        .filter(|b| !matches!(b.kind, HitKind::Chord(_) | HitKind::FlyOn(_) | HitKind::ThrownBack))
        .collect();
    let balls: Vec<P> = s.foes.iter().map(|f| f.at).collect();
    for (i, &(col, band)) in FIVE.iter().enumerate() {
        let from = racked(pool.front, pool.way, i);
        let there = -3.0 + 0.25 * i as f64;
        if b < 0.0 || s.age <= 0.0 {
            let u = s.on(there - 0.12, there);
            if u > 0.0 {
                let lands = 1.0 + 0.22 * fade(s.since(there), 0.22);
                let press = if s.now >= 0.0 { 0.08 } else { 0.0 };
                let at = off(from, pool.way, press, 0.0);
                let high = 3.5 * (1.0 - u);
                pool_ball(
                    fx,
                    up(at, MID + high),
                    POOL * lands * eo(u),
                    pool.way,
                    0.1 * i as f64,
                    col,
                    band,
                    0.0,
                );
            }
            continue;
        }
        // which shot it is: the white one has the first
        let shot = s.shots.get(i + 1);
        let lands = 0.5 * (i + 1) as f64;
        let blow = own.iter().find(|b| b.slot == i + 1);
        let to = match (blow, shot) {
            (Some(b), _) => Some(b.at),
            (None, Some(shot)) => Some(shot.at(1.0).0),
            (None, None) => None,
        };
        let Some(to) = to else {
            // the fifth has nobody to strike: straight into a pocket
            let q = pool.pocket(from, pool.front, &balls);
            rolls_in(fx, s, (from, q), eo(seg(b, 0.0, 0.8)), b - 0.8, (col, band), 0.0);
            continue;
        };
        let mut path = pool.banked(from, to, 6.0 + 7.5 * lands, &balls);
        let last = path[path.len().saturating_sub(2)];
        let struck = blow.is_some();
        let touch = off(to, angle(to, last), if struck { 1.0 + POOL } else { 0.0 }, 0.0);
        if let Some(end) = path.last_mut() {
            *end = touch;
        }
        let far = runs(&path);
        if b < lands {
            let x = seg(b, 0.0, lands);
            let u = lerp(x, eo(x), 0.45);
            let (at, way) = along_path(&path, u);
            let tail: Vec<P> = (0..=8)
                .map(|j| along_path(&path, u - (3.6 / far.max(1.0)).min(u) * (1.0 - f64::from(j) / 8.0)).0)
                .collect();
            fx.trail(LOW, &tail, 0.8 * POOL, col, 0.85);
            pool_ball(
                fx,
                up(at, MID + 0.2),
                POOL,
                way,
                0.1 * i as f64 + u * far / 6.0,
                col,
                band,
                0.0,
            );
            continue;
        }
        // clack; and on into a pocket, clunk, an eighth later
        let q = pool.pocket(touch, if struck { to } else { last }, &balls);
        let u = seg(b, lands + 0.04, lands + 0.5);
        rolls_in(
            fx,
            s,
            (touch, q),
            lerp(u, eo(u), 0.5),
            b - lands - 0.5,
            (col, band),
            0.1 * i as f64,
        );
        if let Some(blow) = blow {
            kissed(fx, s, blow, angle(touch, to), touch);
        }
    }
}

/// A ball that rolls from `from` into the pocket `q`, `u` of the way; `since` it is there, beats.
fn rolls_in(fx: &mut Fx, s: &Strike, (from, q): (P, P), u: f64, since: f64, (col, band): (Col, bool), turns: f64) {
    let far = dist(from, q);
    let way = angle(from, q);
    let turns = turns + u * far / 6.0;
    if since < 0.0 {
        pool_ball(fx, up(along(from, q, u), MID), POOL, way, turns, col, band, 0.0);
    } else {
        let sinks = seg(since, 0.0, 0.22);
        if sinks < 1.0 {
            pool_ball(
                fx,
                up(q, LOW),
                POOL * lerp(0.9, 0.4, sinks),
                way,
                turns + sinks,
                col,
                band,
                sinks,
            );
        }
        let ringed = fade(since * s.beat, 0.3);
        if ringed > 0.0 {
            fx.light()
                .ring(q, 0.86 + 0.5 * (1.0 - ringed), 0.2 * ringed, LAMP, ringed);
        }
    }
}

/// The blow `blow`, struck by a ball that comes at it along `way` and touches it at `touch`.
fn kissed(fx: &mut Fx, s: &Strike, blow: &Blow, way: f64, touch: P) {
    let blow = Blow {
        way,
        rim: along(touch, blow.at, POOL / (1.0 + POOL)),
        ..*blow
    };
    land(fx, s, &blow, &Hit { star: 0.8, ..Hit::FULL });
}

/// The white ball: laid down, struck, CRACK into the triangle; and then it rolls, slower and slower, to the lip of a pocket,
/// totters, and falls in. `soon` (1) if there is nobody left to see it.
fn white_ball(fx: &mut Fx, s: &Strike, pool: &Pool, b: f64, soon: f64) {
    let lies = SET + 0.5;
    let u = s.on(lies - 0.3, lies);
    if u <= 0.0 {
        return;
    }
    let touch = off(pool.front, pool.way, -1.0 - POOL, 0.0);
    if b < 0.0 || s.age <= 0.0 {
        let run = seg(b, STRUCK, 0.0);
        let at = along(pool.white, touch, run);
        if run > 0.0 {
            fx.streaks(up(off(at, pool.way, -0.8, 0.0), MID), pool.way, 2.6, 0.9, WHITE, 0.9);
        }
        let high = 6.0 * (1.0 - u * u) + 0.9 * bump(s.on(lies, lies + 0.25));
        pool_ball(
            fx,
            up(at, MID + 0.1 + high),
            POOL * eo(u),
            pool.way,
            0.0,
            WHITE,
            false,
            0.0,
        );
        if let Some(blow) = s.blows.first().filter(|b| b.landed()) {
            kissed(fx, s, blow, pool.way, touch);
        }
        return;
    }
    if let Some(blow) = s.blows.first() {
        kissed(fx, s, blow, pool.way, touch);
    }
    let balls: Vec<P> = s.foes.iter().map(|f| f.at).collect();
    let mut path = pool.scratch(touch, &balls);
    let q = path.last().copied().unwrap_or(touch);
    let before = path[path.len().saturating_sub(2)];
    let lip = off(q, angle(before, q), -0.92, 0.0);
    if let Some(end) = path.last_mut() {
        *end = lip;
    }
    let (there, falls) = if soon > 0.0 { (1.2, 2.0) } else { (2.05, 3.0) };
    let u = seg(b, 0.05, there);
    let (at, way) = along_path(&path, lerp(u, 1.0 - (1.0 - u) * (1.0 - u), 0.85));
    // it totters: a little over, back, more over, back ...
    let t = seg(b, there, falls);
    let totter = if t < 1.0 {
        0.42 * sin(TAU * 2.5 * t) * t.sqrt()
    } else {
        0.0
    };
    let turns = (u * runs(&path) + totter) / 6.0;
    let since = b - falls;
    if since < 0.0 {
        pool_ball(
            fx,
            up(off(at, way, totter, 0.0), MID + 0.1),
            POOL,
            way,
            turns,
            WHITE,
            false,
            0.0,
        );
    } else {
        rolls_in(fx, s, (lip, q), 1.0, since, (WHITE, false), turns);
        fx.dust(q, 1.0, since / 0.6, s.seed + 77);
    }
}

/// The cue: it comes in behind the white ball, to and fro, to and fro, holds its breath, strikes, and is drawn back.
fn cue(fx: &mut Fx, s: &Strike, pool: &Pool, b: f64) {
    let comes = eo(s.on(SET + 0.35, SET + 0.7));
    let goes = ei(seg(b, 0.25, 0.9));
    if comes <= 0.0 || goes >= 1.0 {
        return;
    }
    let mut gap = 0.45 + 1.5 * bump(s.on(-1.5, -1.0)) + 1.5 * bump(s.on(-1.0, -0.56));
    gap += 2.3 * eio(s.on(-0.6, -0.42)) * (1.0 - s.on(-0.4, STRUCK));
    gap -= 0.45 * s.on(-0.4, STRUCK);
    gap -= 1.3 * eo(s.on(STRUCK, STRUCK + 0.2));
    let gap = gap + 12.0 * (1.0 - comes) + 12.0 * goes;
    let tip = off(pool.white, pool.way, -POOL - gap, 0.0);
    let mut t = Tool::new(Place::along(up(tip, MID + 0.4), pool.way));
    let x = |d: f64| (-d, 0.0);
    t.taper(&[x(6.0), x(13.0)], 0.27, 0.36, hex(0x7a2338))
        .bar(-6.3, -0.27, -5.9, 0.27, PEARL)
        .taper(&[x(0.3), x(6.0)], 0.17, 0.27, hex(0xf2d49a))
        .bar(-0.42, -0.19, -0.08, 0.19, WHITE)
        .bar(-0.12, -0.2, 0.06, 0.2, CHALK)
        .flat();
    fx.tool(t);
    if s.b >= STRUCK {
        // a puff of chalk where it struck
        let at = off(pool.white, pool.way, -POOL, 0.0);
        fx.puff(up(at, MID), 0.6, CHALK, s.since(STRUCK) / 0.4, s.seed + 3);
    }
}

/// What MULTIBALL leaves: the triangle's dent in the paper, and a dab of blue chalk.
fn chalked(fx: &mut Fx, s: &Strike) {
    let pool = Pool::of(s);
    let (out, row) = (1.22, 0.866 * RACKED);
    let at = |on: f64, across: f64| off(pool.front, pool.way, on, across);
    let corners = [
        at(-2.0 * out, 0.0),
        at(2.0 * row + out, RACKED + 1.732 * out),
        at(2.0 * row + out, -(RACKED + 1.732 * out)),
    ];
    let a = 0.8 * seg(s.b, 0.5, 1.0);
    for i in 0..3 {
        let (p, q) = (corners[i], corners[(i + 1) % 3]);
        fx.paper().line(p, q, 0.12, hex(0x6a4a5e), 0.5 * a);
    }
    for i in 0..4u64 {
        let p = (
            pool.white.0 + 0.5 * f64::from(i as u32) - 0.8,
            pool.white.1 + 0.3 * rnd(s.seed, 20 + i),
        );
        fx.paper().oval(p, 0.55, 0.16, -0.5, CHALK, 0.55 * a);
    }
}

// ---- TILT: the table tips, and their own drink runs out of them

/// How far the page goes crooked, radians, from which beat to which it tips, and the beat on which it is let go again.
const CROOKED: f64 = 0.15;
const TIPS: (f64, f64) = (-2.35, -1.7);
const LET_GO: f64 = 3.0;

/// The page's four corners.
fn page(s: &Strike) -> [P; 4] {
    [(0.0, 0.0), (s.page.0, 0.0), s.page, (0.0, s.page.1)]
}

/// The way down the tipped table: to the shooter's side, and down the page a little.
fn downhill(s: &Strike) -> f64 {
    if s.dir() > 0.0 { PI - 0.4 } else { 0.4 }
}

/// How far the table is tipped, 0 to 1.
fn tipped(s: &Strike) -> f64 {
    eio(s.on(TIPS.0, TIPS.1)) * (1.0 - ei(s.on(LET_GO - 0.18, LET_GO)))
}

/// The middle of the enemies.
fn midst(s: &Strike) -> P {
    let n = s.foes.len().max(1) as f64;
    let sum = s.foes.iter().fold((0.0, 0.0), |a, f| (a.0 + f.at.0, a.1 + f.at.1));
    if s.foes.is_empty() {
        s.to
    } else {
        (sum.0 / n, sum.1 / n)
    }
}

/// How the page lies: how far it is turned, and how far it is moved.
fn lies(s: &Strike) -> (f64, P) {
    let shove = |b: f64, d: f64| {
        let since = s.since(b);
        if since < 0.0 { 0.0 } else { d * ring(since, 2.0, 0.42) }
    };
    let side = s.dir();
    let across = shove(-4.0, 0.7) + shove(-3.0, 1.5);
    let k = tipped(s);
    // (each time somebody is knocked over it gives a jerk, and it falls back flat with a bang)
    let jerks: f64 = s.blows.iter().map(|b| 0.018 * ring(b.age, 4.0, 0.3)).sum();
    let bang = 0.02 * ring(s.since(LET_GO), 3.0, 0.4);
    let turn = -side * (CROOKED * k + jerks * k - bang + 0.02 * shove(-3.0, 1.0));
    // it turns about the enemies' middle, and slips down a little
    let (c, m) = (midst(s), (s.page.0 / 2.0, s.page.1 / 2.0));
    let d = (c.0 - m.0, c.1 - m.1);
    let r = (d.0 * cos(turn) - d.1 * sin(turn), d.0 * sin(turn) + d.1 * cos(turn));
    let by = polar((d.0 - r.0, d.1 - r.1), downhill(s), 0.45 * k);
    (turn, (by.0 + side * across, by.1))
}

fn tilt(fx: &mut Fx, s: &Strike) {
    let (turn, by) = lies(s);
    if turn != 0.0 || by.0 != 0.0 || by.1 != 0.0 {
        fx.slide(&page(s), turn, by);
    }
    // the lamp over the table swings down the slope with everything else, and shows it
    let hangs = eio(s.on(TIPS.0 - 0.2, -0.9)) * (1.0 - eio(s.on(LET_GO + 0.3, LET_GO + 1.5)));
    let under = polar(midst(s), downhill(s), 2.2 * sin(0.25 * TAU * s.b));
    fx.lit(up(under, 4.5), hex(0xffdca8), 2.2 * hangs, 8.5);
    shoves(fx, s);
    // what runs out of them is as bright as they are, and lies over the page, under everything else
    for (b, long) in runs_out(s) {
        let dry = s.on(LET_GO, LET_GO + 0.8);
        stream(
            fx,
            b.at,
            downhill(s),
            long,
            dry,
            drink(b.glass),
            s.t,
            s.seed + b.i as u64,
        );
    }
    slides(fx, s);
    let mut seen_: Vec<usize> = Vec::new();
    for b in &s.blows {
        // (the first blow on each ball is what knocks it over)
        if !matches!(b.kind, HitKind::Chord(_) | HitKind::FlyOn(_) | HitKind::ThrownBack) && !seen_.contains(&b.ball) {
            knocks(fx, s, b, seen_.len());
            seen_.push(b.ball);
        }
    }
    for f in &s.foes {
        topples(fx, s, f.ball, f.at);
    }
    // let go: BAM
    let since = s.since(LET_GO);
    if (0.0..0.8).contains(&since) {
        for i in 0..7u64 {
            let x = (i as f64 + 0.5) / 7.0 * s.page.0;
            fx.dust((x, s.page.1), 1.7, since / 0.8, s.seed + i);
        }
    }
    afterthought(fx, s);
}

/// The shooter and its side: a shove, a shove with a run, then it leans on the table with all it has till it lets go.
fn shoves(fx: &mut Fx, s: &Strike) {
    let side = s.dir();
    for m in &s.mates {
        let mut o = (0.0, 0.0);
        let mut squash = 0.0;
        let mut lift = 1.0 * bump(s.on(LET_GO, LET_GO + 0.5));
        if m.ball == s.who {
            let k = |b: f64| 1.9 * bump(s.on(b - 0.25, b + 0.2));
            o.0 += side * (k(-3.95) + k(-3.0) - 1.3 * bump(s.on(-3.75, -3.1)));
            squash = -0.22 * (fade(s.since(-4.0), 0.2) + fade(s.since(-3.0), 0.2));
            let at = (m.at.0 + o.0, m.at.1 + o.1);
            for b0 in [-4.0, -3.0] {
                let front = (at.0 + side * 1.35, at.1);
                fx.star(up(front, MID + 0.3), 1.2, LAMP, s.since(b0), s.seed + 11);
            }
            let run = s.on(-3.35, -3.0);
            if run > 0.0 && run < 1.0 {
                let way = if side > 0.0 { 0.0 } else { PI };
                fx.streaks(up(off(at, way, -1.0, 0.0), MID), way, 2.6, 0.8, WHITE, 0.9);
            }
            let leans = tipped(s);
            o.0 += side * (0.8 * leans + 0.05 * sin(s.t * 60.0) * leans);
            squash -= 0.16 * leans;
            lift *= 1.6;
        } else {
            // (the others hop at every shove)
            lift += 0.8 * bump(s.on(-3.0, -2.6)) + 0.5 * bump(s.on(-4.0, -3.7));
        }
        fx.pose(
            m.ball,
            Pose {
                off: o,
                squash,
                lift,
                ..Pose::REST
            },
        );
    }
}

/// What the enemy `ball` at `at` does: it slides to the lower edge of its mat and holds on, is knocked over on its side, its
/// drink glugs out of it, and the bang sets it upright again.
fn topples(fx: &mut Fx, s: &Strike, ball: usize, at: P) {
    let g = downhill(s);
    let own = |b: &&Blow| b.ball == ball && !matches!(b.kind, HitKind::Chord(_) | HitKind::FlyOn(_));
    let first = s.blows.iter().find(own);
    if first.is_some_and(|b| b.popped && b.age > 0.0) {
        return;
    }
    let slid = pop(s.on(TIPS.0 + 0.15, TIPS.1 + 0.15)) * f64::from(u8::from(s.b < LET_GO));
    let holds = slid * (1.0 - first.map_or(0.0, |b| seg(b.age, 0.0, 0.05)));
    let mut on = 0.6 * slid;
    let mut roll = -14.0 * slid + 3.0 * sin(s.t * 34.0) * holds;
    let mut squash = 0.0;
    if let Some(b) = first.filter(|b| b.landed()) {
        let over = pop(seg(b.age, 0.0, 0.3 * s.beat));
        on += 0.75 * over;
        roll -= 92.0 * over + 10.0 * ring(b.age, 2.6, 0.9);
        // glug, glug, glug
        let glug = (b.age / s.beat).fract();
        squash = -0.3 * fade(b.now, 0.2) + 0.09 * bump(seg(glug, 0.0, 0.5));
    }
    // the bang: up into the air, and it comes down upright
    let up_ = s.on(LET_GO, LET_GO + 0.55);
    let k = 1.0 - eo(up_);
    if s.b >= LET_GO && first.is_some() {
        (on, roll) = (1.25 * k, -106.0 * k);
    }
    let trembles = if s.age <= 0.0 && s.now >= 0.0 && first.is_some_and(|b| b.slot == 0) {
        0.08 * sin(s.t * 90.0)
    } else {
        0.0
    };
    fx.pose(
        ball,
        Pose {
            off: polar((0.0, trembles), g, on),
            roll: s.dir() * roll,
            squash,
            way: g,
            lift: 1.9 * bump(up_),
            white: first.map_or(0.0, |b| if b.landed() { fade(b.now, 0.16) } else { 0.0 }),
            ..Pose::REST
        },
    );
    if s.b >= LET_GO + 0.5 {
        fx.dust(at, 1.2, (s.b - LET_GO - 0.5) / 0.7, s.seed + 60 + ball as u64);
    }
}

/// What comes sliding down the table and knocks the ball of the blow `b` over: a die, a slice of lime, a bottle cap, an ice
/// cube, by `which`; it bumps into it from above the slope, waits, and slides on past it.
fn knocks(fx: &mut Fx, s: &Strike, b: &Blow, which: usize) {
    let g = downhill(s);
    let r = [1.75, 1.95, 1.8, 1.7][which % 4];
    let t = b.slot as f64 * 0.5;
    let beat = seen(s);
    let run = seg(beat, t - 1.25, t);
    if run <= 0.0 {
        return;
    }
    let touch = 1.0 + r - 0.5;
    let others = s.foes.iter().filter(|f| f.ball != b.ball);
    // (round it on the side where nobody stands)
    let free = |side: f64| {
        let p = off(b.at, g, 3.0, (1.2 + r) * side);
        others.clone().map(|f| dist(f.at, p)).fold(9.0, f64::min)
    };
    let side = if free(1.0) >= free(-1.0) { 1.0 } else { -1.0 };
    let (at, spin) = if beat < t || b.age <= 0.0 {
        let far = 15.0 * (1.0 - run * (0.45 + 0.55 * run));
        (off(b.at, g, -touch - far, 0.0), -0.34 * far)
    } else {
        // it bounces off it, thinks, and slides on
        let u = b.age / s.beat;
        let back = 0.5 * bump(seg(u, 0.0, 0.35));
        let on = seg(u, 0.4, 1.7);
        let goes = on * on;
        let p = off(
            b.at,
            g,
            -touch - back + 17.0 * goes,
            (1.35 + r) * side * eio(seg(on, 0.0, 0.42)),
        );
        (p, 0.5 * back + 5.0 * goes)
    };
    if !fx.seen(at, 2.0 * r) {
        return;
    }
    if run < 1.0 && run > 0.3 {
        fx.streaks(up(off(at, g, -r, 0.0), LOW), g, 3.0, 1.1 * r, WHITE, 0.9);
    }
    let place = Place::facing(up(at, MID + 0.2), s.dir() * -spin);
    bar_thing(fx, place, which, r);
    // its drink bursts out on the other side of it
    if b.landed() {
        let mouth = off(b.at, g, 2.0, 0.0);
        fx.crown(
            up(mouth, LOW),
            2.7,
            b.now / 0.75,
            drink(b.glass),
            s.seed + 40 + b.i as u64,
        );
        let col = colour(s, b, None);
        fx.star(
            up(off(b.at, g, -1.1, 0.0), LOW),
            1.6,
            col,
            b.now,
            s.seed + 20 + b.i as u64,
        );
    }
}

/// The drink's own bright colour, of the glass `glass`.
fn drink(glass: Col) -> Col {
    mix(glass, WHITE, 0.14)
}

/// What stands about on a bar: a die, a slice of lime, a bottle cap, an ice cube, an olive on its stick, `r` big.
fn bar_thing(fx: &mut Fx, place: Place, which: usize, r: f64) {
    let mut t = Tool::new(place);
    // a square with its corners cut round, `k` big
    let square = |k: f64, x: f64, y: f64| -> Vec<P> {
        let (a, c) = (0.88 * k * r, 0.62 * k * r);
        [(a, c), (c, a), (-c, a), (-a, c), (-a, -c), (-c, -a), (c, -a), (a, -c)]
            .map(|(p, q)| (p + x * r, q + y * r))
            .to_vec()
    };
    match which % 5 {
        0 => {
            t.slab(&square(1.0, 0.0, 0.0), hex(0xcfc4b0))
                .slab(&square(0.9, -0.06, 0.07), hex(0xfffaf0));
            for (x, y) in [
                (-0.42, 0.42),
                (0.36, 0.42),
                (-0.03, 0.03),
                (-0.42, -0.36),
                (0.36, -0.36),
            ] {
                t.oval((x * r, y * r), 0.165 * r, 0.165 * r, NAVY_LO).flat();
            }
        }
        1 => {
            t.oval((0.0, 0.0), r, r, hex(0x3d9a2c))
                .oval((0.0, 0.0), 0.86 * r, 0.86 * r, hex(0xf6fbd8))
                .flat();
            for i in 0..8 {
                let a = f64::from(i) * TAU / 8.0;
                let q = |a: f64, d: f64| polar((0.0, 0.0), a, d * r);
                t.slab(
                    &[q(a, 0.13), q(a - 0.31, 0.7), q(a, 0.77), q(a + 0.31, 0.7)],
                    hex(0xa8e23c),
                )
                .flat();
            }
        }
        2 => {
            t.slab(&scallops(r, 16), hex(0xe9edf4))
                .oval((0.0, 0.0), 0.76 * r, 0.76 * r, RUBBER)
                .slab(&star(0.56 * r), WHITE)
                .flat();
        }
        3 => {
            t.slab(&square(1.0, 0.0, 0.0), hex(0x9fd8f4))
                .slab(&square(0.78, 0.0, 0.0), hex(0xd9f2ff))
                .flat()
                .slab(&square(0.3, -0.3, 0.34), WHITE)
                .flat();
        }
        _ => {
            t.rod((-1.7 * r, 0.0), (1.5 * r, 0.0), 0.1 * r, hex(0xe8c088))
                .oval((0.0, 0.0), 0.95 * r, 0.74 * r, hex(0x7fae2c))
                .oval((0.62 * r, 0.0), 0.2 * r, 0.27 * r, RUBBER)
                .flat();
        }
    }
    fx.tool(t);
}

/// What else slides down the table, smaller: dice, limes, caps and olives, and some of the page's own notes with them.
fn slides(fx: &mut Fx, s: &Strike) {
    let g = downhill(s);
    let c = midst(s);
    for i in 0..21u64 {
        let t = -2.1 + 0.2 * i as f64;
        let u = s.on(t, t + 1.5);
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let lane = -8.5 + 17.0 * ((i as f64 * 0.382 + rnd(s.seed, 5)).fract());
        let far = -15.0 + 30.0 * u * (0.5 + 0.5 * u);
        let at = off(c, g, far, lane + 0.3 * sin(far));
        if !fx.seen(at, 1.5) {
            continue;
        }
        let spin = s.dir() * -(0.7 * far + i as f64);
        let kind = [0, 1, 4, 2, 5, 3][i as usize % 6];
        if kind > 4 {
            // (a note, off its staff)
            fx.note(up(at, LOW), 4.6, INK, spin);
        } else {
            let r = 0.85 + 0.3 * rnd(s.seed, 30 + i);
            bar_thing(fx, Place::facing(up(at, LOW), spin), kind, r);
        }
    }
}

/// And when all is over: the steel ball of its ordinary attack comes by, all alone, and goes ding.
fn afterthought(fx: &mut Fx, s: &Strike) {
    let g = downhill(s);
    let gone = |ball: usize| s.blows.iter().any(|b| b.ball == ball && b.popped);
    let Some(foe) = s.foes.iter().find(|f| !gone(f.ball)) else {
        return;
    };
    let (from, ding) = (2.7, 3.55);
    let u = s.on(from, ding);
    if u <= 0.0 {
        return;
    }
    let touch = 1.0 + BALL;
    let since = s.since(ding);
    let r = BALL * (1.0 - ei(s.on(4.05, 4.35)));
    if since < 0.0 {
        let far = 11.0 * (1.0 - u);
        let at = off(foe.at, g, -touch - far, 0.0);
        chrome(fx, up(at, MID + 0.3), r, g, far / (TAU * BALL));
    } else {
        let back = eo(seg(since, 0.0, 1.1 * s.beat));
        let at = off(foe.at, g, -touch - 2.6 * back, -1.6 * back);
        chrome(fx, up(at, MID + 0.3), r, g + PI, 0.4 * back);
        fx.star(up(off(foe.at, g, -1.0, 0.0), MID + 0.3), 0.8, LAMP, since, s.seed + 9);
        fx.pose(
            foe.ball,
            Pose {
                off: polar((0.0, 0.0), g, 0.16 * ring(since, 5.0, 0.35)),
                roll: 6.0 * ring(since, 5.0, 0.5),
                ..Pose::REST
            },
        );
    }
}

/// Out of whom the drink runs, and how far down the page it has come.
fn runs_out(s: &Strike) -> Vec<(&Blow, f64)> {
    let mut out: Vec<(&Blow, f64)> = Vec::new();
    for b in &s.blows {
        let first = !out.iter().any(|(o, _)| o.ball == b.ball);
        if first && b.landed() && !b.shielded && !matches!(b.kind, HitKind::Chord(_) | HitKind::FlyOn(_)) {
            let left = 1.0 - seg(b.age, 0.0, 2.1 * s.beat);
            out.push((b, (10.5 - 1.6 * rnd(s.seed, 80 + b.i as u64)) * (1.0 - left * left)));
        }
    }
    out
}

/// What is left of it: their stains, side by side across the page.
fn spilt(fx: &mut Fx, s: &Strike) {
    let g = downhill(s);
    for (b, long) in runs_out(s) {
        if long > 0.6 {
            let run = river(b.at, g, long, 1.0, s.seed + b.i as u64);
            fx.stain().poly(&run(0.1), mix(drink(b.glass), WHITE, 0.25), 0.62);
        }
    }
}

/// The outline of a drink that has run from the ball at `at` down the way `g`, `long` by now and `full` so broad: a function
/// of how much further out it is wanted.
fn river(at: P, g: f64, long: f64, full: f64, seed: u64) -> impl Fn(f64) -> Vec<P> {
    move |more| {
        let head = off(bed(at, g, long, seed), g, 0.3, 0.0);
        let half = |d: f64| {
            let wide = (0.46 + 0.34 * seg(d, 0.0, 4.0)) * (1.0 + 0.16 * sin(1.7 * d + 12.0 * rnd(seed, 1)));
            (wide * full * seg(long - d, -0.1, 0.5).sqrt() + more).max(0.02)
        };
        let n = 26;
        let edge = |side: f64| -> Vec<P> {
            (0..=n)
                .map(|i| long * f64::from(i) / f64::from(n))
                .map(|d| off(bed(at, g, d, seed), g, 0.0, side * half(d)))
                .collect()
        };
        let mut out = edge(1.0);
        out.extend((0..=10).map(|i| {
            let a = g + PI / 2.0 - PI * f64::from(i) / 10.0;
            polar(head, a, (0.92 * full + more).max(0.02))
        }));
        out.extend(edge(-1.0).into_iter().rev());
        out
    }
}

/// The middle of its bed, `d` down the way.
fn bed(at: P, g: f64, d: f64, seed: u64) -> P {
    off(
        at,
        g,
        1.0 + d,
        0.42 * sin(0.75 * d + 6.0 * rnd(seed, 1)) * seg(d, 0.0, 2.5),
    )
}

/// A drink running from the ball at `at` down the way `g`, `long` by now; it soaks in as `dry` goes to 1.
#[allow(clippy::too_many_arguments)] // a puddle's own numbers
fn stream(fx: &mut Fx, at: P, g: f64, long: f64, dry: f64, col: Col, t: f64, seed: u64) {
    let full = (1.0 - dry).sqrt();
    if long < 0.6 || full < 0.12 {
        return;
    }
    let run = river(at, g, long, full, seed);
    let mut tool = Tool::new(Place::page(0.1));
    tool.slab(&run(0.0), col).flat();
    tool.slab(&run(-0.26 * full), mix(col, WHITE, 0.35)).flat();
    // the light on it, running along, and drops beside it
    let mut d = 0.4 + (1.6 * t).fract() * 1.5;
    while d < long - 0.6 {
        let edge = |d: f64, y: f64| off(bed(at, g, d, seed), g, 0.0, (0.26 + y) * full);
        let glint = [edge(d, 0.08), edge(d + 0.7, 0.08), edge(d + 0.7, -0.08), edge(d, -0.08)];
        tool.slab(&glint, WHITE).flat();
        d += 1.5;
    }
    for i in 0..5u64 {
        let d = long * (0.2 + 0.18 * i as f64);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let p = off(bed(at, g, d, seed), g, 0.0, side * (1.35 + 0.35 * rnd(seed, 10 + i)));
        tool.dot(p, (0.17 + 0.13 * rnd(seed, 20 + i)) * full, col);
    }
    fx.tool(tool);
}
