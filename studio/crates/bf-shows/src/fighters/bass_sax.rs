//! BASS SAX's show ([`Show`]): its four attacks as Bar Fight's page draws them. It plays pinball with the page, as it does
//! in Boxing.
//!
//! - Ordinary, Pad bumpers (bank): its own ball is the plunger. It leans back on a big spring, further, further, and
//!   knocks a chrome pinball off the page's edge, where a pop bumper jumps up and kicks it on; the enemy it lands on lights
//!   up like a bumper itself, and the ball rolls home. (Boxing's bumpers.)
//! - LV2, FLIPPERS (shield): two brass flippers spring out under each of its balls and hold it like a pinball; what comes
//!   at it they bat away. One pair bats the first ball in. (Boxing's.)
//! - LV3, MULTIBALL (swarm): chrome pinballs click into a row behind a gate, the gate drops, and all of them race off the
//!   page's edges at once. (Boxing's.)
//! - LOW, TILT (every ball): it shoves the table, and shoves it again; the whole page goes crooked, and one giant pinball
//!   rolls in from the high side and goes ding, ding, ding off every enemy. (Boxing's, with the page as the table.)

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    seg, sin,
};
use bf_picture::page::strike::{
    Act, BRASS, BRASS_HI, Blow, Col, Fx, Hit, HitKind, LOW, MID, On, P3, Place, Pose, SILVER, Shot, Show, Strike, Tool,
    WHITE, Wear, Worn, colour, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(pad_bumpers),
    lv2: Act::new(flippers).marks(swept).hit(Hit {
        star: 0.0,
        jolt: 0.0,
        ..Hit::FULL
    }),
    lv3: Act::new(multiball),
    low: Act::new(tilt).marks(groove).hit(Hit { dust: 0.4, ..Hit::FULL }),
    wears: Some(held),
};

/// The table's own colours.
const NAVY: Col = hex(0x2f3f78);
const NAVY_LO: Col = hex(0x1a2450);
const LEATHER: Col = hex(0xecdebe);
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
    t.slab(&scallops(r, 14), LEATHER)
        .oval((0.0, 0.0), 0.8 * r, 0.8 * r, BRASS)
        .metal()
        .oval((0.0, 0.0), 0.62 * r, 0.62 * r, mix(cap, WHITE, 0.55 * lit));
    if lit > 0.5 {
        t.hot();
    }
    t.slab(&star(0.46 * r), mix(PEARL, LAMP, lit)).flat();
    for i in 0..10 {
        let a = f64::from(i) * TAU / 10.0;
        let on = lit > 0.1 && (f64::from(i) + 20.0 * lit) as i64 % 2 == 0;
        t.oval(
            polar((0.0, 0.0), a, 0.71 * r),
            0.055 * r,
            0.055 * r,
            if on { WHITE } else { NAVY_LO },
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
        let r = 1.8 * out;
        let mut t = Tool::new(Place::facing(up(at, LOW), 0.0));
        t.slab(&scallops(r, 14), BRASS)
            .oval((0.0, 0.0), 0.8 * r, 0.8 * r, NAVY)
            .flat();
        let step = (b.now * 16.0) as i64;
        for i in 0..12i64 {
            let on = (i + step).rem_euclid(3) == 0;
            t.oval(
                polar((0.0, 0.0), i as f64 * TAU / 12.0, 0.69 * r),
                0.09 * r,
                0.09 * r,
                if on { WHITE } else { hex(0x9a7a38) },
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
            size: 1.0 + 0.16 * wob,
            squash: 0.2 * wob,
            way: b.way,
            off: shoved,
            ..Pose::REST
        },
    );
}

// ---- Pad bumpers: its own ball is the plunger

/// How big the chrome ball is.
const BALL: f64 = 0.8;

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

fn pad_bumpers(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let way = shot.at(0.02).1;
    plunger(fx, s, shot, way);
    kickers(fx, s, 1.9, BALL);
    rolls(fx, s, shot);
    for b in &s.blows {
        dinged(fx, b, (0.0, 0.0));
    }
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
            white: if b >= 0.0 && b < 3.0 {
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

// ---- MULTIBALL

/// How big its balls are.
const SMALL: f64 = 0.68;
/// When the gate drops: just before the first leaves.
const GATE: f64 = 0.35;

fn multiball(fx: &mut Fx, s: &Strike) {
    let n = s.shots.len();
    if n == 0 {
        return;
    }
    let go = s.shots.iter().map(|shot| leaves(s, shot)).fold(f64::INFINITY, f64::min);
    let last = s.shots.iter().map(|shot| leaves(s, shot)).fold(go, f64::max);
    let slot = |i: usize| off(s.me, s.way, 2.15, (i as f64 - (n as f64 - 1.0) / 2.0) * 1.5);
    lock(fx, s, n, go, last);
    kickers(fx, s, 1.4, SMALL);
    for (i, shot) in s.shots.iter().enumerate() {
        let from = slot(i);
        if shot.gone < 0.0 {
            // clack, clack, clack: into its place in the row
            let b0 = -4.0 + 0.8 * i as f64 / n as f64;
            let u = s.on(b0, b0 + 0.3);
            if u > 0.0 {
                let p = off(from, s.way, -2.6 * (1.0 - u * u), 0.0);
                let shake = 0.05 * sin(s.t * 60.0 + i as f64) * s.on(-3.0, go);
                chrome(
                    fx,
                    up((p.0 + shake, p.1), MID + 0.4 + 3.0 * (1.0 - u * u)),
                    SMALL * eo(seg(u, 0.0, 0.5)),
                    s.way,
                    0.6 * u,
                );
            }
            continue;
        }
        if shot.flies() || shot.age <= 0.0 {
            let (p, head) = shot.at(shot.u);
            let p = along(from, p, eo(seg(shot.u, 0.0, 0.16)));
            fx.trail(MID, &shot.tail_at(shot.u, 3.4), 0.75 * SMALL, GLEAM, 0.85);
            chrome(fx, up(p, MID + 0.4), SMALL, head, shot.u * shot.len / (TAU * SMALL));
        } else {
            // off whatever it hit, over the page's lower edge or its upper
            let (touch, head) = shot.at(1.0);
            let from = off(touch, head, -SMALL, 0.0);
            let clear = |an: f64| {
                let line = (2..8).map(|d| polar(from, an, f64::from(d)));
                line.flat_map(|p| s.foes.iter().chain(&s.mates).map(move |b| dist(b.at, p)))
                    .fold(2.5, f64::min)
            };
            let ways = (0..9).map(|j| head + PI + 0.28 * f64::from(j - 4) + 0.2 * rnd(s.seed, 60 + i as u64));
            let back = ways.max_by(|&a, &b| clear(a).total_cmp(&clear(b))).unwrap_or(head + PI);
            let u = seg(shot.age, 0.0, 1.15);
            if u < 1.0 {
                let p = polar(from, back, 8.0 * lerp(u, eo(u), 0.6));
                chrome(
                    fx,
                    up(
                        p,
                        MID + 0.4 + 2.6 * bump(seg(u, 0.0, 0.35)) + 0.9 * bump(seg(u, 0.35, 0.6)),
                    ),
                    SMALL * (1.0 - ei(seg(u, 0.75, 1.0))),
                    back,
                    2.0 * u,
                );
            }
        }
    }
    for b in &s.blows {
        dinged(fx, b, (0.0, 0.0));
    }
}

/// The lock the balls wait in: a brass trough with a gate in front that drops at `go`; it goes when the `last` has left.
fn lock(fx: &mut Fx, s: &Strike, n: usize, go: f64, last: f64) {
    let k = pop(s.on(-4.0, -3.75)) * (1.0 - ei(s.on(last + 0.4, last + 0.9)));
    if k <= 0.05 {
        return;
    }
    let half = (n as f64 * 0.75 + 0.15) * k;
    let mut t = Tool::new(Place::along(up(off(s.me, s.way, 2.15, 0.0), LOW), s.way));
    t.bar(-0.95, -half - 0.25, -0.7, half + 0.25, BRASS)
        .metal()
        .bar(-0.95, half, 0.75, half + 0.3, BRASS)
        .metal()
        .bar(-0.95, -half - 0.3, 0.75, -half, BRASS)
        .metal()
        .bar(-0.72, -half, 0.75, half, NAVY)
        .flat();
    fx.tool(t);
    // the gate
    let drops = ei(s.on(go - GATE, go - GATE + 0.2));
    if drops < 1.0 {
        let mut t = Tool::new(Place::along(
            up(
                off(s.me, s.way, 2.15 + 0.95 + 0.5 * drops, 0.0),
                MID + 0.9 - 1.2 * drops,
            ),
            s.way,
        ));
        let w = half * (1.0 - 0.6 * drops);
        t.bar(-0.14, -w - 0.3, 0.14, w + 0.3, SILVER).metal();
        for i in 0..(2 * n) {
            let y = lerp(-w, w, i as f64 / (2 * n - 1) as f64);
            t.dot((0.0, y), 0.15, if i % 2 == 0 { PEARL } else { NAVY });
        }
        fx.tool(t);
    }
}

// ---- TILT

/// How big the giant pinball is.
const GIANT: f64 = 2.8;
/// How far the page goes crooked, radians, and the beat on which it drops flat again.
const CROOKED: f64 = 0.085;
const FLAT: f64 = 2.25;

/// The page's four corners.
fn table(s: &Strike) -> [P; 4] {
    [(0.0, 0.0), (s.page.0, 0.0), s.page, (0.0, s.page.1)]
}

/// How the table lies: how far it is turned about its middle, and how far it is shoved.
fn lies(s: &Strike) -> (f64, P) {
    let shove = |b: f64, d: f64| {
        let since = s.since(b);
        if since < 0.0 { 0.0 } else { d * ring(since, 2.0, 0.42) }
    };
    let side = s.dir();
    let across = shove(-4.0, 0.7) + shove(-3.0, 1.5);
    let crooked = eio(s.on(-2.4, -1.7)) * (1.0 - ei(s.on(FLAT - 0.25, FLAT)))
        + 0.12 * ring(s.since(FLAT).max(0.0), 2.0, 0.3) * s.on(FLAT - 0.01, FLAT);
    let shiver = 0.004 * sin(s.t * 70.0) * s.on(-2.0, -1.0) * (1.0 - s.on(0.0, 0.5));
    (
        side * (CROOKED * crooked + shiver) + side * 0.02 * shove(-3.0, 1.0),
        (side * across, 0.0),
    )
}

/// How far a thing at `p` on the table is from its place, the table lying as it does.
fn carried(s: &Strike, p: P) -> P {
    let (turn, by) = lies(s);
    let d = (p.0 - s.page.0 / 2.0, p.1 - s.page.1 / 2.0);
    (
        by.0 + d.0 * (cos(turn) - 1.0) - d.1 * sin(turn),
        by.1 + d.0 * sin(turn) + d.1 * (cos(turn) - 1.0),
    )
}

fn tilt(fx: &mut Fx, s: &Strike) {
    let (turn, by) = lies(s);
    if turn != 0.0 || by.0 != 0.0 {
        fx.slide(&table(s), turn, by);
        for ball in s.foes.iter().chain(&s.mates) {
            let mut o = carried(s, ball.at);
            let mut squash = 0.0;
            if ball.ball == s.who {
                // it is the one that shoves: it backs off, takes a run, and throws itself at it
                let k = |b: f64| 1.9 * bump(s.on(b - 0.25, b + 0.2));
                o.0 += s.dir() * (k(-3.95) + k(-3.0) - 1.3 * bump(s.on(-3.75, -3.1)));
                squash = -0.22 * (fade(s.since(-4.0), 0.2) + fade(s.since(-3.0), 0.2));
                let at = (ball.at.0 + o.0, ball.at.1 + o.1);
                for b0 in [-4.0, -3.0] {
                    let front = (at.0 + s.dir() * 1.35, at.1);
                    fx.star(up(front, MID + 0.3), 1.2, LAMP, s.since(b0), s.seed + 11);
                }
                let run = s.on(-3.35, -3.0);
                if run > 0.0 && run < 1.0 {
                    let way = if s.dir() > 0.0 { 0.0 } else { PI };
                    fx.streaks(up(off(at, way, -1.0, 0.0), MID), way, 2.6, 0.8, WHITE, 0.9);
                }
            }
            fx.pose(
                ball.ball,
                Pose {
                    off: o,
                    squash,
                    ..Pose::REST
                },
            );
        }
    }
    for b in &s.blows {
        dinged(fx, b, carried(s, b.at));
    }
    giant(fx, s);
    // and it drops flat again
    let u = s.since(FLAT) / 0.8;
    if u > 0.0 && u < 1.0 {
        for i in 0..6u64 {
            let x = (i as f64 + 0.5) / 6.0 * s.page.0;
            fx.dust((x, s.page.1), 1.6, u, s.seed + i);
        }
    }
}

/// The giant's way: where it stands at each moment it touches a ball, after where it comes in and before where it goes.
fn rally(s: &Strike) -> Vec<(P, f64)> {
    let hits: Vec<&Blow> = {
        let mut seen: Vec<&Blow> = Vec::new();
        for b in &s.blows {
            if seen.iter().all(|a| a.ball != b.ball) {
                seen.push(b);
            }
        }
        seen
    };
    let (w, h) = s.page;
    let far = GIANT + 2.0;
    let gates: Vec<P> = [
        (0.15, -1.0),
        (0.5, -1.0),
        (0.85, -1.0),
        (0.15, 2.0),
        (0.5, 2.0),
        (0.85, 2.0),
        (-1.0, 0.3),
        (-1.0, 0.7),
        (2.0, 0.3),
        (2.0, 0.7),
    ]
    .iter()
    .map(|&(x, y): &(f64, f64)| {
        let put = |k: f64, long: f64| {
            if k < 0.0 {
                -far
            } else if k > 1.0 {
                long + far
            } else {
                k * long
            }
        };
        (put(x, w), put(y, h))
    })
    .collect();
    // the way in or out on which it meets the fewest
    let clear = |from: P, to: P, but: usize| {
        let mut least: f64 = 9.0;
        for ball in s.foes.iter().chain(&s.mates).filter(|b| b.ball != but) {
            for i in 0..=8 {
                least = least.min(dist(along(from, to, f64::from(i) / 8.0), ball.at));
            }
        }
        2.0 * least.min(GIANT + 1.2) - 0.05 * dist(from, to)
    };
    let gate = |at: P, but: usize, side: f64| {
        let k = |g: P| clear(g, at, but) + side * s.dir() * (g.0 - w / 2.0) / w * 3.0;
        gates
            .iter()
            .copied()
            .max_by(|&a, &b| k(a).total_cmp(&k(b)))
            .unwrap_or((-far, h / 2.0))
    };
    let Some((first, last)) = hits.first().zip(hits.last()) else {
        return vec![((-far, h / 2.0), -2.0), ((w + far, h / 2.0), 2.0)];
    };
    let reach = 1.0 + 1.03 * GIANT;
    let comes = gate(first.at, first.ball, -1.0);
    let mut goes = gate(last.at, last.ball, 1.0);
    let mut out = vec![(comes, -2.0)];
    let mut prev = comes;
    for (i, b) in hits.iter().enumerate() {
        let next = hits.get(i + 1).map_or(goes, |n| n.at);
        // it touches it on the side between where it comes from and where it goes, where it stands on nobody else
        let a = polar((0.0, 0.0), angle(b.at, prev), 1.0);
        let c = polar((0.0, 0.0), angle(b.at, next), 0.8);
        let best = angle((0.0, 0.0), (a.0 + c.0, a.1 + c.1));
        let good = |an: f64| {
            let p = polar(b.at, an, reach);
            let others = s.foes.iter().chain(&s.mates).filter(|o| o.ball != b.ball);
            let room = others.map(|o| dist(o.at, p)).fold(GIANT + 1.3, f64::min);
            // ... and rolls over nobody to get there
            let crossed = s
                .foes
                .iter()
                .chain(&s.mates)
                .flat_map(|o| (0..7).map(move |i| dist(along(prev, p, f64::from(i) / 6.0), o.at)));
            let clear = crossed.fold(GIANT + 1.0, f64::min);
            2.0 * room + 1.5 * clear + 0.8 * cos(an - best) - 0.12 * dist(prev, p)
        };
        let ways = (0..16).map(|j| best + f64::from(j) * TAU / 16.0);
        let side = ways.max_by(|&a, &b| good(a).total_cmp(&good(b))).unwrap_or(best);
        let at = polar(b.at, side, reach);
        out.push((at, b.slot as f64 * 0.5));
        prev = at;
    }
    let end = out.last().map_or(0.0, |l| l.1);
    if hits.len() > 1 || dist(goes, prev) > 0.0 {
        goes = gate(prev, usize::MAX, 1.0);
    }
    out.push((goes, end + 1.4));
    out
}

/// The giant pinball, along its way.
fn giant(fx: &mut Fx, s: &Strike) {
    let way = rally(s);
    // (the picture stands still on the hit, and the beat with it)
    let b = if s.age <= 0.0 { s.b.min(0.0) } else { s.b };
    let mut rolled = 0.0;
    for (i, w) in way.windows(2).enumerate() {
        let ((p, b0), (q, b1)) = (w[0], w[1]);
        let long = dist(p, q);
        if b > b1 {
            rolled += long;
            continue;
        }
        if b < b0 {
            return;
        }
        let u = seg(b, b0, b1);
        let u = if i == 0 { lerp(u, u * u, 0.6) } else { u };
        let at = along(p, q, u);
        let head = angle(p, q);
        let tail = along(p, q, (u - 3.5 / long.max(1.0)).max(0.0));
        fx.trail(MID + 0.2, &[tail, at], 0.8 * GIANT, GLEAM, 0.45);
        for j in 0..4u64 {
            let own = (s.t * 2.6 + j as f64 / 4.0).fract();
            let side = if j % 2 == 0 { 1.0 } else { -1.0 };
            fx.puff(
                up(off(at, head, -1.6 - 1.8 * own, side * 1.9), MID),
                0.7,
                hex(0xe7dcc8),
                own,
                s.seed + j,
            );
        }
        chrome(fx, up(at, MID + 0.5), GIANT, head, (rolled + long * u) / (TAU * GIANT));
        return;
    }
}

/// What it leaves: the groove it rolled.
fn groove(fx: &mut Fx, s: &Strike) {
    let way = rally(s);
    for w in way.windows(2) {
        let ((p, b0), (q, b1)) = (w[0], w[1]);
        let u = seg(s.b, b0, b1);
        if u > 0.0 {
            let r = along(p, q, u);
            let a = angle(p, q);
            for side in [-0.5, 0.5] {
                fx.press(
                    &[
                        off(p, a, 0.0, side + 0.12),
                        off(r, a, 0.0, side + 0.12),
                        off(r, a, 0.0, side - 0.12),
                        off(p, a, 0.0, side - 0.12),
                    ],
                    0.6,
                );
            }
        }
    }
}
