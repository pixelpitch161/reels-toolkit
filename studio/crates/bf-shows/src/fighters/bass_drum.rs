//! BASS DRUM's show ([`Show`]): its four attacks as Bar Fight's page draws them. A drum kit's bass drum is called the
//! kick, so it kicks: football, with one orange boot on a striped sock and nobody in the sock.
//!
//! - Ordinary, Kick drum (straight, dig): it shoots a football low over the grass, and the enemy goes into the goal
//!   that stands behind it; the net bulges and throws it back. The second time the boot stamps on its own drum, three
//!   times, and pumps the football up as big as a house; the enemy has to run on top of it like a circus bear, till the
//!   air goes out of it. The third time it is the boot that flies, and its sock hops after it on one toe.
//! - LV2, FOUL PLAY (2 shots): a sliding tackle, studs first; then a mole in a striped shirt and glasses as thick as bottles
//!   comes up out of its hill, blows its whistle, and slaps the yellow card on the one that was fouled.
//! - LV3, FOOSBALL (wave): table football, and the enemies are the balls. Two rods come up over the page with wooden men on
//!   them; the shooter's own whirls right round, a turn an eighth, and kicks one enemy after the other against the far men.
//!   One does not get home: it rolls off between the rods, all the men lean after it, and it drops into the slot, clonk.
//! - LOW, SUDDEN DEATH (crash, walks): kick-ups with the enemies, as many as there are, in the air all at once; and then
//!   a volley: the last one flies at us, splat, on the inside of the screen, squeaks down it and drops off.
//!
//! From Boxing: its new world there (the boot, the goal, the mole, the splat). New: what they do here.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg,
    sin, smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wants, hex,
    mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(kick).marks(pitch).hit(THUD),
    lv2: Act::new(foul).marks(molehill).hit(KICKED),
    lv3: Act::new(foosball)
        .marks(kick_off)
        .hit(Hit { star: 0.0, ..KICKED })
        .camera(Wants::Foes(2.6), -4.0, 1.5),
    low: Act::new(kick_ups).marks(studs).hit(Hit { star: 0.0, ..KICKED }),
    wears: None,
};

const THUD: Hit = Hit {
    star: 0.0,
    light: 0.25,
    dust: 0.4,
    ..Hit::FULL.in_col(SHOE_HI)
};

/// The specials' hits. (The LOW kicks from below: its stars are its own, under the ball.)
const KICKED: Hit = Hit {
    star: 1.0,
    light: 0.2,
    dust: 0.0,
    ..THUD
};

const SHOE: Col = hex(0xff7a1e);
const SHOE_LO: Col = hex(0xc24e08);
const SHOE_HI: Col = hex(0xffc48e);
const SOCK: Col = hex(0x2a2833);
const SOCK_HI: Col = hex(0xf8f5ee);
const DARK: Col = hex(0x1c1a22);
const LEATHER: Col = hex(0xf9f9f4);
const NET: Col = hex(0xf4f7fa);
const GRASS: Col = hex(0x62b045);
const GRASS_LO: Col = hex(0x3f8232);
const CARD: Col = hex(0xffd530);
const MOLE: Col = hex(0x8d7b9e);
const MOLE_HI: Col = hex(0xb7a6c4);
const PINK: Col = hex(0xffa9b8);
const EARTH: Col = hex(0x85562f);
const EARTH_LO: Col = hex(0x54341a);
const STEEL: Col = hex(0xe2e8f0);

/// The beat a shot lands on.
fn lands(s: &Strike, shot: &Shot) -> f64 {
    s.b - shot.age / s.beat
}

/// The middle of what a shot lands on.
fn struck(shot: &Shot) -> P {
    let (touch, way) = shot.at(1.0);
    let deep = if shot.on == On::Ball || shot.on == On::Dome {
        1.0
    } else {
        0.45
    };
    polar(touch, way, deep)
}

/// A star at every blow, where `at` says it lands; under the balls, where it hides nobody.
fn stars(fx: &mut Fx, s: &Strike, r: f64, at: impl Fn(&Blow) -> P) {
    for q in s.blows.iter().filter(|q| q.landed()) {
        fx.star(up(at(q), LOW), r, SHOE_HI, q.now, s.seed + q.i as u64);
    }
}

/// The beat a blow lands on.
fn beat_of(b: &Blow) -> f64 {
    0.5 * b.slot as f64
}

/// A football boot on a striped sock, nobody in it: `at` is its ankle; it looks the way `dir` (1 right, -1 left), `roll`
/// is how far its toe is turned down (radians), `k` its size, `leg` how much of the sock there is.
fn boot(fx: &mut Fx, at: P3, dir: f64, roll: f64, k: f64, leg: f64) {
    if k < 0.05 {
        return;
    }
    let turned = if dir < 0.0 { -roll } else { roll };
    let mut t = Tool::new(Place::facing(at, turned).scaled(dir * k, k));
    for x in [-0.4, -0.08, 0.66, 0.98, 1.28] {
        t.slab(
            &[(x - 0.11, -0.8), (x + 0.11, -0.8), (x + 0.07, -1.06), (x - 0.07, -1.06)],
            DARK,
        );
    }
    let n = (leg / 0.38).ceil() as u32;
    for i in 0..n {
        let (y0, y1) = (
            0.12 + 0.38 * f64::from(i),
            (0.12 + 0.38 * f64::from(i + 1)).min(0.12 + leg),
        );
        let w = |y: f64| 0.34 + 0.09 * (y / 1.2).min(1.0);
        let col = if i % 2 == 0 { SOCK } else { SOCK_HI };
        t.slab(
            &[
                (-w(y0) - 0.08, y0),
                (w(y0) - 0.08, y0),
                (w(y1) - 0.08, y1),
                (-w(y1) - 0.08, y1),
            ],
            col,
        );
    }
    let top = 0.12 + leg;
    t.bar(-0.52, top - 0.08, 0.36, top + 0.14, SHOE);
    t.slab(
        &[
            (-0.58, -0.7),
            (-0.68, -0.15),
            (-0.54, 0.3),
            (0.36, 0.34),
            (0.52, 0.06),
            (0.95, -0.12),
            (1.4, -0.22),
            (1.64, -0.44),
            (1.6, -0.7),
        ],
        SHOE,
    )
    .slab(&[(-0.62, -0.84), (1.6, -0.84), (1.66, -0.66), (-0.6, -0.66)], SOCK_HI)
    .slab(
        &[(1.12, -0.17), (1.4, -0.22), (1.64, -0.44), (1.6, -0.66), (1.06, -0.66)],
        SHOE_HI,
    )
    .flat()
    .slab(
        &[
            (-0.58, -0.66),
            (-0.68, -0.15),
            (-0.54, 0.3),
            (-0.34, 0.3),
            (-0.36, -0.66),
        ],
        SHOE_LO,
    )
    .flat();
    for i in 0..3 {
        let x = 0.4 + 0.2 * f64::from(i);
        let y = 0.02 - 0.09 * f64::from(i);
        t.taper(&[(x - 0.06, y - 0.24), (x + 0.1, y + 0.03)], 0.05 * k, 0.05 * k, WHITE)
            .flat();
    }
    fx.tool(t);
}

/// A football of the radius `r` that rolls along the way `way`, `turned` radians by now.
fn football(fx: &mut Fx, at: P3, way: f64, turned: f64, r: f64) {
    if r < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way));
    t.dot((0.0, 0.0), r, LEATHER);
    let (g, h) = (0.5257, 0.8507);
    let (c, n) = (cos(turned), sin(turned));
    for i in 0..12 {
        let (a, b) = (if i % 2 == 0 { g } else { -g }, if i / 2 % 2 == 0 { h } else { -h });
        let (x, y, z) = match i / 4 {
            0 => (0.0, a, b),
            1 => (a, b, 0.0),
            _ => (b, 0.0, a),
        };
        let (x, z) = (x * c + z * n, z * c - x * n);
        if z > 0.1 {
            t.dot((0.9 * r * x, 0.9 * r * y), r * (0.13 + 0.2 * z), DARK).flat();
        }
    }
    fx.tool(t);
}

// ---- Kick drum: a goal

/// How far behind the enemy the goal's line is, how deep its net and how wide it is to each side.
const LINE: f64 = 1.7;
const DEEP: f64 = 1.8;
const HALF: f64 = 2.5;

/// The goal behind `c` as one sees it from above, its mouth toward where the shot comes from; the net pushed out by
/// `push` in its middle.
fn goal(fx: &mut Fx, c: P, way: f64, k: f64, push: f64) {
    if k < 0.05 {
        return;
    }
    let at = |on: f64, across: f64| off(c, way, LINE + k * on, k * across);
    let deep = |y: f64| {
        let q = (1.0 - (y / HALF) * (y / HALF)).max(0.0);
        DEEP + push * q * q
    };
    let line = |pts: Vec<(P, f64)>, fx: &mut Fx| fx.band(LOW, pts, NET, 0.0, true, 0.95);
    for i in 0..=8 {
        let y = lerp(-HALF, HALF, f64::from(i) / 8.0);
        line(
            vec![
                (at(0.0, y), 0.035),
                (at(0.5 * deep(y), 0.96 * y), 0.035),
                (at(deep(y), 0.9 * y), 0.035),
            ],
            fx,
        );
    }
    for j in 1..=4 {
        let u = f64::from(j) / 4.0;
        let pts = (0..=10)
            .map(|i| {
                let y = lerp(-HALF, HALF, f64::from(i) / 10.0);
                (at(u * deep(y), y * (1.0 - 0.1 * u)), if j == 4 { 0.06 } else { 0.035 })
            })
            .collect();
        line(pts, fx);
    }
    let post = 0.17 * k;
    fx.pipe(LOW + 0.5, &[(at(0.0, -HALF), post), (at(0.0, HALF), post)], WHITE, 0.6);
    for side in [-1.0, 1.0] {
        let mut t = Tool::new(Place::facing(up(at(0.0, side * HALF), LOW + 0.6), 0.0));
        t.dot((0.0, 0.0), 0.27 * k, WHITE);
        fx.tool(t);
    }
}

/// How far into the net the enemy is at the beat `b` after the shot.
fn netted(b: f64) -> f64 {
    3.15 * eo(seg(b, 0.0, 0.24)) - 1.75 * eio(seg(b, 0.42, 0.85)) - 1.4 * eio(seg(b, 0.85, 1.7))
}

/// How the ordinary attack ends, by turns.
#[derive(Clone, Copy, PartialEq)]
enum Ends {
    /// A goal, with the enemy in it.
    Goal,
    /// The football is pumped up first, as big as a house.
    Huge,
    /// The football stays where it lay: it is the boot that flies.
    Boot,
}

fn ends(s: &Strike) -> Ends {
    [Ends::Goal, Ends::Huge, Ends::Boot][s.nth % 3]
}

/// The ordinary attack.
fn kick(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let ends = ends(s);
    if ends == Ends::Huge {
        pumped(fx, s, shot);
        return;
    }
    let b = s.b;
    let dir = s.dir();
    let off_at = b - shot.gone / s.beat;
    let c = struck(shot);
    let (touch, in_way) = shot.at(1.0);
    let there = s.blows.first().filter(|q| !q.popped && !q.shielded);
    if ends == Ends::Goal {
        let k = pop(s.on(-2.4, -1.9)) - ei(s.on(3.5, 4.1));
        let push = if there.is_some() {
            (netted(b) - 1.9).max(0.0) * 0.9 + 0.35 * ring(s.since(0.5).max(0.0), 3.0, 0.4)
        } else {
            0.0
        };
        goal(fx, c, in_way, k, push);
    }
    // the ball
    let r = 0.52;
    let tee = 1.15;
    let (p0, way0) = shot.at(tee / shot.len);
    let bonk = polar(touch, in_way, -0.45);
    let falls = s.on(-3.9, -3.5);
    let shrink = 1.0 - ei(s.on(3.4, 3.8));
    let (p, h, way, turned) = if b < off_at || ends == Ends::Boot {
        // it lies on its spot (and shakes a little at what goes over it)
        let h = 1.0 + 6.0 * (1.0 - ei(falls)) + 1.3 * bump(s.on(-3.5, -3.15)) + 0.4 * bump(s.on(-3.15, -2.95));
        let shy = 0.12 * ring(s.since(off_at).max(0.0), 3.0, 0.5) * f64::from(b >= off_at);
        ((p0.0 + shy, p0.1), h, way0, 0.4 + 2.0 * shy)
    } else if b < 0.0 {
        let u = s.on(off_at, 0.0);
        let d = lerp(tee, shot.len - 0.45, u);
        let (p, way) = shot.at(d / shot.len);
        (p, 1.0 + 0.5 * bump((3.0 * u).fract()), way, 0.4 + (d - tee) / r)
    } else {
        // it bounces off, up and to one side, and trickles away
        let side = if rnd(s.seed, 7) < 0.5 { 1.0 } else { -1.0 };
        let to = off(bonk, in_way, -1.6, 1.9 * side);
        let gone = off(to, in_way, -1.5, 0.9 * side);
        let u = s.on(0.0, 1.0);
        let h = 1.0 + 4.4 * bump(u) + 1.6 * bump(s.on(1.0, 1.5)) + 0.5 * bump(s.on(1.5, 1.8));
        let q = along(along(bonk, to, u), gone, eo(s.on(1.0, 3.0)));
        (q, h, in_way + PI, 6.0 * u + 4.0 * eo(s.on(1.0, 3.0)))
    };
    if b > -3.9 {
        if b > off_at && b < 0.0 && ends != Ends::Boot {
            fx.streaks(up(p, h), way, 2.6, 0.55, WHITE, 0.9);
            for i in 0..3u64 {
                // clods of turf along its way
                let t0 = off_at + 0.5 * i as f64 + 0.2;
                if b > t0 {
                    let q = shot.at(lerp(tee, shot.len, seg(t0, off_at, 0.0)) / shot.len).0;
                    fx.chips(up(q, LOW), None, s.since(t0), 0.6, 7, 4.5, GRASS, s.seed + i);
                }
            }
        }
        football(fx, up(p, h), way, turned, r * shrink);
    }
    // where it strikes, there is its star
    if !s.blows.is_empty() {
        fx.star(up(touch, LOW), 2.1, SHOE_HI, s.now, s.seed + 22);
    }
    // the boot: back it goes, and through; the third time it has come loose
    let flies = ends == Ends::Boot && b >= off_at;
    let show = pop(s.on(-3.6, -3.25)) - ei(s.on(-1.5, -1.15)) * f64::from(ends != Ends::Boot);
    let back = eio(s.on(-3.0, off_at - 0.22));
    let through = eo(s.on(off_at - 0.22, off_at + 0.3));
    let swing = -1.25 * back * (1.0 - ei(s.on(off_at - 0.22, off_at)));
    let swing = swing + 1.05 * through * f64::from(b >= off_at) + 0.09 * sin(TAU * 1.5 * b) * (1.0 - back);
    let k = 0.95 * show;
    let long = 3.3;
    let hip = (p0.0 - dir * 2.0, p0.1 - long - 0.42);
    let ankle = (hip.0 + dir * long * sin(swing), hip.1 + long * cos(swing));
    if flies {
        loose(fx, s, shot, ankle, -swing);
    } else {
        boot(fx, up(ankle, MID + 0.6), dir, -swing, k, 1.9);
    }
    if b >= off_at && ends != Ends::Boot {
        fx.star(up(p0, MID + 0.9), 1.3, SHOE_HI, s.since(off_at), s.seed);
    }
    // the enemy
    let Some(blow) = there.filter(|_| b >= 0.0) else { return };
    let pose = match ends {
        // in the net and out again
        Ends::Goal => {
            let on = netted(b);
            Pose {
                off: polar((0.0, 0.0), in_way, on),
                squash: -0.28 * fade(s.age, 0.12) - 0.16 * bump(s.on(0.2, 0.5)),
                way: in_way,
                roll: dir * (100.0 * on),
                ..Pose::REST
            }
        }
        // full in the face
        _ => Pose {
            off: polar(
                (0.0, 0.0),
                in_way,
                1.1 * eo(s.on(0.0, 0.3)) * (1.0 - eio(s.on(0.9, 1.6))),
            ),
            squash: -0.3 * fade(s.age, 0.16),
            way: in_way,
            roll: dir * 22.0 * ring(s.age, 1.2, 1.0),
            ..Pose::REST
        },
    };
    fx.pose(blow.ball, pose);
}

/// How big the football is when it is pumped up, and how far under the balls it rolls.
const HOUSE: f64 = 2.45;
const UNDER: f64 = MID - 0.15;

/// A football big enough to show how it is sewn: twelve black fives and the seams between them. It rolls along `way`, and
/// has turned by `turned`.
fn great_football(fx: &mut Fx, at: P3, way: f64, turned: f64, r: f64) {
    if r < 0.1 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way));
    t.dot((0.0, 0.0), r, LEATHER);
    let (g, h) = (0.5257, 0.8507);
    let (c, n) = (cos(turned), sin(turned));
    let (tc, tn) = (cos(0.5), sin(0.5));
    let knots: Vec<(f64, f64, f64)> = (0..12)
        .map(|i| {
            let (a, b) = (if i % 2 == 0 { g } else { -g }, if i / 2 % 2 == 0 { h } else { -h });
            let (x, y, z) = match i / 4 {
                0 => (0.0, a, b),
                1 => (a, b, 0.0),
                _ => (b, 0.0, a),
            };
            let (y, z) = (y * tc - z * tn, y * tn + z * tc);
            (x * c + z * n, y, z * c - x * n)
        })
        .collect();
    // (what lies behind its edge lies on it)
    let flat = |p: (f64, f64, f64)| -> P {
        let long = (p.0 * p.0 + p.1 * p.1 + p.2 * p.2).sqrt();
        let (x, y) = (p.0 / long, p.1 / long);
        let out = (x * x + y * y).sqrt().max(1e-6);
        let k = if p.2 < 0.0 { 1.0 / out } else { 1.0 };
        (0.97 * r * x * k, 0.97 * r * y * k)
    };
    let part =
        |a: (f64, f64, f64), b: (f64, f64, f64), u: f64| (lerp(a.0, b.0, u), lerp(a.1, b.1, u), lerp(a.2, b.2, u));
    for (i, &a) in knots.iter().enumerate() {
        if a.2 < -0.32 {
            continue;
        }
        let near: Vec<(f64, f64, f64)> = (knots.iter())
            .filter(|b| {
                let dot = a.0 * b.0 + a.1 * b.1 + a.2 * b.2;
                (0.3..0.7).contains(&dot)
            })
            .copied()
            .collect();
        for &b in &near {
            let (p, q) = (part(a, b, 0.33), part(a, b, 0.67));
            if p.2 > 0.0 && q.2 > 0.0 {
                t.rod(flat(p), flat(q), 0.05 * r * 0.45, hex(0x8f93a3)).flat();
            }
        }
        let mid = flat(a);
        let mut five: Vec<P> = near.iter().map(|&b| flat(part(a, b, 0.33))).collect();
        five.sort_by(|p, q| angle(mid, *p).total_cmp(&angle(mid, *q)));
        if five.len() > 2 && (a.2 > 0.0 || i % 12 == i) {
            t.slab(&five, DARK).flat();
        }
    }
    fx.tool(t);
}

/// The football with no air in it, on somebody's head: a limp cap.
fn rag(fx: &mut Fx, at: P3, roll: f64, k: f64, flat: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k * (1.0 + 0.25 * flat), k * (1.0 - 0.4 * flat)));
    let skin = smooth(
        &[
            (-1.35, -0.28),
            (-1.18, 0.12),
            (-0.75, 0.5),
            (-0.2, 0.52),
            (0.15, 0.78),
            (0.62, 0.6),
            (1.05, 0.22),
            (1.42, -0.2),
            (0.8, -0.1),
            (0.2, -0.22),
            (-0.5, -0.08),
            (-1.35, -0.28),
        ],
        4,
    );
    t.slab(&skin, LEATHER);
    for (x, y, w) in [(-0.78, 0.18, 0.26), (0.16, 0.38, 0.3), (0.92, 0.1, 0.22)] {
        t.oval((x, y), w, 0.62 * w, DARK).flat();
    }
    t.rod((-0.5, 0.2), (-0.14, 0.34), 0.045 * k, hex(0x8f93a3))
        .flat()
        .rod((0.46, 0.34), (0.7, 0.18), 0.045 * k, hex(0x8f93a3))
        .flat();
    fx.tool(t);
}

/// The second time: it is a kick DRUM, and the boot stamps on it, boom, boom, boom; every one of them goes through a hose
/// into the football, until that is as big as a house. Then the kick. The enemy lands on top of it, and has to run.
fn pumped(fx: &mut Fx, s: &Strike, shot: &Shot) {
    /// The beats of the stamps, and how big the football is after each.
    const STAMPS: [f64; 3] = [-3.5, -3.0, -2.5];
    const SIZES: [f64; 4] = [0.52, 1.15, 1.8, HOUSE];
    /// When the enemy is on top, when the air goes out, and when it is down again; when the rag is on its head.
    const ON_TOP: f64 = 0.55;
    const LEAK: f64 = 2.0;
    const FALLS: (f64, f64) = (2.42, 2.66);
    const RAG: f64 = 3.1;
    let b = s.b;
    let dir = s.dir();
    let off_at = b - shot.gone / s.beat;
    let c = struck(shot);
    let (_, in_way) = shot.at(1.0);
    let way0 = shot.at(0.05).1;
    let hit = s.blows.first();
    let there = hit.filter(|q| !q.popped && !q.shielded);
    let dome = hit.is_some_and(|q| q.shielded);
    // (a second blow may end it: by then it has slipped off, and is at home for it)
    let doom = there.and_then(|t| {
        (s.blows.iter())
            .find(|q| q.popped && q.ball == t.ball && beat_of(q) < 3.2)
            .map(beat_of)
    });
    // how big it is
    let swells: f64 = (0..3)
        .map(|i| (SIZES[i + 1] - SIZES[i]) * pop(seg(s.since(STAMPS[i] + 0.06), 0.0, 0.26)))
        .sum();
    let r = SIZES[0] + swells;
    let lies = |r: f64| polar(s.me, way0, 1.12 + 0.93 * r);
    // where it touches the enemy, and where it stops, the enemy's mat under it
    let meets = polar(c, in_way, -(0.95 + 0.94 * HOUSE));
    // (a little to the left: at its upper right stands the number)
    let stops = if dome {
        polar(meets, in_way, -1.6)
    } else {
        (c.0 - 1.3, c.1 + 0.95)
    };
    let runs =
        |b: f64| 0.62 * sin(TAU * 0.5 * (b - ON_TOP)) * seg(b, ON_TOP, ON_TOP + 0.2) * (1.0 - seg(b, LEAK - 0.1, LEAK));
    let long = dist(lies(HOUSE), meets);
    let rolling = |b: f64| -> (P, f64) {
        if b < off_at {
            let shake = 0.05 * sin(s.t * 60.0) * seg(b, -2.4, off_at);
            let p = lies(r);
            return ((p.0 + shake, p.1), 0.0);
        }
        if b < 0.0 {
            let u = seg(b, off_at, 0.0);
            let u = lerp(u, ei(u), 0.45);
            let p = along(along(lies(HOUSE), shot.at(u).0, 0.5 * bump(u)), meets, u);
            return (p, u * long / HOUSE);
        }
        let u = eo(seg(b, 0.0, ON_TOP));
        let p = along(meets, stops, u);
        (
            (p.0 + runs(b), p.1),
            long / HOUSE + (u * dist(meets, stops) + dir * runs(b)) / HOUSE,
        )
    };
    let (p, turned) = rolling(b);
    let falls = s.on(-3.95, -3.6);
    // the air goes out of it: off it goes, round and round, smaller and smaller
    let leak = s.on(LEAK, RAG);
    let whizz = |u: f64| -> P {
        let start = rolling(LEAK).0;
        let a = PI / 2.0 + dir * (0.4 + 2.35 * TAU * u);
        let far = 3.3 * bump((0.5 * u + 0.12).min(1.0)) * (1.0 - 0.55 * u);
        let round = (
            c.0 + 1.15 * far * cos(a) - 0.6 * dir * bump(u),
            c.1 + 0.95 * far * sin(a),
        );
        let head = (c.0, c.1 - if there.is_some() && doom.is_none() { 0.85 } else { 0.0 });
        along(along(start, round, eo(seg(u, 0.0, 0.18))), head, ei(seg(u, 0.72, 1.0)))
    };
    if b > -3.95 && leak <= 0.0 {
        let drop = 6.0 * (1.0 - ei(falls));
        if b > off_at && b < 0.0 {
            fx.streaks(up(p, UNDER - 0.2), in_way, HOUSE + 2.4, 3.0, WHITE, 0.8);
            for i in 0..4u64 {
                let t0 = off_at + 0.45 * i as f64 + 0.1;
                if b > t0 {
                    let q = rolling(t0).0;
                    fx.dust((q.0, q.1 + 0.8 * HOUSE), 1.7, seg(s.since(t0), 0.0, 0.5), s.seed + i);
                }
            }
        }
        great_football(
            fx,
            up((p.0, p.1 - drop), UNDER),
            if b < off_at { way0 } else { in_way },
            0.4 + turned,
            r,
        );
    } else if leak > 0.0 && leak < 1.0 {
        for i in 0..9u64 {
            let u = leak - 0.035 * i as f64;
            if u > 0.0 {
                fx.puff(
                    up(whizz(u), MID + 0.6),
                    0.62,
                    WHITE,
                    0.12 + 0.09 * i as f64,
                    s.seed + 40 + i,
                );
            }
        }
        let (q, q1) = (whizz(leak), whizz((leak + 0.02).min(1.0)));
        let small = lerp(HOUSE, 0.62, eo(seg(leak, 0.0, 0.8)));
        great_football(fx, up(q, MID + 0.8), angle(q, q1), 9.0 * leak, small);
    }
    // the hose from the drum to the football, and the air on its way in it
    let hose = s.on(-3.8, -3.6) * (1.0 - s.on(-2.25, -2.05));
    if hose > 0.0 {
        let to = polar(p, PI / 2.0 + 0.55 * dir, 0.9 * r);
        let from = polar(s.me, PI / 2.0 + 0.75 * dir, 0.85);
        let mid = (0.5 * (from.0 + to.0) - 1.6 * dir, 0.5 * (from.1 + to.1) + 3.1);
        let line: Vec<(P, f64)> = curve(from, mid, to, 14)
            .into_iter()
            .enumerate()
            .map(|(i, q)| {
                let air: f64 = STAMPS
                    .iter()
                    .map(|&t| bump(seg(s.since(t), i as f64 * 0.012, i as f64 * 0.012 + 0.13)))
                    .sum();
                (q, (0.17 + 0.2 * air) * hose)
            })
            .collect();
        fx.pipe(MID + 0.3, &line, hex(0xe23b34), 0.4);
    }
    // the boot: it stamps on its own ball, and then it kicks
    let stamp: f64 = STAMPS.iter().map(|&t| fade(s.since(t), 0.2)).sum();
    if b < -1.2 {
        let show = pop(s.on(-3.95, -3.7)) - ei(s.on(-1.6, -1.2));
        let lift = |t: f64| bump(seg(b, t - 0.46, t));
        let raised = STAMPS.iter().map(|&t| lift(t)).fold(0.0, f64::max);
        let stands = (s.me.0 - 0.15 * dir, s.me.1 - 1.78 - 1.25 * raised + 0.3 * stamp);
        let u = s.on(-2.42, off_at);
        let back = (s.me.0 - 1.9 * dir, s.me.1 - 1.9);
        let ball = polar(lies(HOUSE), way0 + PI, HOUSE + 0.3);
        let ankle = along(
            along(stands, back, eo(seg(u, 0.0, 0.55))),
            (ball.0 - 0.7 * dir, ball.1 - 0.5),
            ei(seg(u, 0.55, 1.0)),
        );
        let through = eo(s.on(off_at, off_at + 0.3));
        let ankle = (ankle.0 + 1.0 * dir * through, ankle.1 - 0.5 * through);
        let roll =
            0.75 * eo(seg(u, 0.0, 0.55)) * (1.0 - ei(seg(u, 0.55, 1.0))) - 0.7 * ei(seg(u, 0.55, 1.0)) - 0.3 * through;
        boot(fx, up(ankle, MID + 0.9), dir, roll, 0.98 * show, 1.9);
        fx.pose(
            s.who,
            Pose {
                squash: -0.42 * stamp,
                way: PI / 2.0,
                off: (0.0, 0.25 * stamp),
                ..Pose::REST
            },
        );
        for (i, &t) in STAMPS.iter().enumerate() {
            fx.dust(
                (s.me.0, s.me.1 + 0.6),
                1.7,
                seg(s.since(t), 0.0, 0.4),
                s.seed + 70 + i as u64,
            );
        }
        fx.star(up(ball, MID + 0.8), 2.0, SHOE_HI, s.since(off_at), s.seed);
    }
    if !s.blows.is_empty() {
        fx.star(up(polar(c, in_way, -0.95), LOW), 2.4, SHOE_HI, s.now, s.seed + 22);
    }
    if b < 0.0 {
        return;
    }
    // with nobody on it it waits, and the air goes out all the same; the rag lies where it comes down
    let limp = s.since(RAG);
    let clears = 1.0 - ei(s.on(3.7, 4.0));
    if limp >= 0.0 {
        let head = (c.0, c.1 - if there.is_some() && doom.is_none() { 0.82 } else { -0.1 });
        rag(
            fx,
            up(head, MID + 0.6),
            0.12 * dir + 0.2 * ring(limp, 4.0, 0.5),
            clears,
            fade(limp, 0.2),
        );
    }
    let Some(blow) = there else { return };
    let (slips, home) = doom.map_or(FALLS, |d| if d < FALLS.1 { (d - 0.34, d) } else { FALLS });
    if doom.is_some_and(|d| b >= d) {
        return;
    }
    // up on top of it, running for its life; nothing under it any more; and down
    let on_it = |b: f64| {
        let q = rolling(b).0;
        (q.0 - 0.75 * runs(b), q.1 - HOUSE - 0.86)
    };
    let u = s.on(0.0, ON_TOP);
    let at = along(c, on_it(b.min(LEAK)), eo(u));
    let at = (at.0, at.1 - 1.3 * bump(u));
    let steps = if (ON_TOP..LEAK).contains(&b) {
        bump((4.0 * (b - ON_TOP)).fract())
    } else {
        0.0
    };
    let hang = s.on(LEAK, LEAK + 0.15) * (1.0 - s.on(slips, slips + 0.05));
    let down = ei(s.on(slips, home));
    let at = along((at.0, at.1 - 0.24 * steps - 0.15 * hang), c, down);
    let land = s.since(home);
    let spin = 360.0 * dir * (0.9 * eo(u) + 1.15 * (b.clamp(ON_TOP, LEAK) - ON_TOP));
    let bonk = fade(limp, 0.2);
    fx.pose(
        blow.ball,
        Pose {
            off: (at.0 - c.0, at.1 - c.1),
            lift: 1.4 * bump(u) + 0.6 * (1.0 - down) * u,
            squash: 0.16 * hang + 0.12 * down * (1.0 - s.on(home, home + 0.02)) - 0.42 * fade(land, 0.24) - 0.16 * bonk,
            way: PI / 2.0,
            roll: -spin * (1.0 - s.on(3.3, 3.31)),
            ..Pose::REST
        },
    );
    if (ON_TOP..LEAK).contains(&b) {
        // it sweats
        for i in 0..3u64 {
            let t0 = ON_TOP + 0.1 + 0.42 * i as f64;
            fx.splash(
                up((at.0, at.1 - 0.5), MID + 1.0),
                Some(-PI / 2.0),
                s.since(t0),
                0.4,
                4,
                4.5,
                hex(0xbdf0ff),
                s.seed + 80 + i,
            );
        }
    }
    fx.dust((c.0, c.1 + 0.5), 2.3, seg(land, 0.0, 0.5), s.seed + 9);
}

/// The third time: the boot has come off. It flies, sole first, into the enemy's face, drops down it, and stands there, till
/// its sock has come after it on one toe; they go home together.
fn loose(fx: &mut Fx, s: &Strike, shot: &Shot, from: P, roll: f64) {
    const K: f64 = 0.95;
    let b = s.b;
    let dir = s.dir();
    let c = struck(shot);
    let off_at = b - shot.gone / s.beat;
    let (touch, way) = shot.at(1.0);
    let level = slope(way, dir);
    // sole on: it lies on its back, its toe up
    let on_it = (polar(touch, way, -0.78 * K), level - 0.5 * PI);
    let stands = (c.0 - 2.1 * dir, c.1 + 1.35);
    let (at, h, turned) = if b < 0.0 {
        let u = s.on(off_at, 0.0);
        let p = shot.at(u).0;
        let p = along(along(from, p, eo(seg(u, 0.0, 0.3))), on_it.0, ei(seg(u, 0.55, 1.0)));
        (p, MID + 0.8 + 1.6 * bump(u), lerp(roll, on_it.1 - 2.0 * TAU, u))
    } else {
        // it sticks for a moment, peels off, and lands on its studs
        let u = s.on(0.4, 1.0);
        let p = along(on_it.0, stands, eio(u));
        let hop = 0.9 * bump(u) + 0.25 * bump(s.on(1.0, 1.25));
        let press = polar((0.0, 0.0), way, 0.5 * eo(s.on(0.0, 0.25)) * (1.0 - u));
        (
            (p.0 + press.0, p.1 + press.1 - hop),
            MID + 0.8,
            lerp(on_it.1, 0.0, eo(u)),
        )
    };
    // the sock: on one toe over the page
    let (gets, away) = (1.9, 2.5);
    let start = (from.0, from.1 + 0.2);
    let u = s.on(off_at + 0.35, gets - 0.35);
    let hops = 6.0;
    let hop = (hops * u).fract();
    let over = (stands.0 - 0.05 * dir, stands.1 - 1.5);
    let mut toe = along(
        (start.0, start.1 + 0.4),
        (stands.0 - 1.5 * dir, stands.1 + 0.1),
        ((hops * u).floor() + eio(hop)) / hops,
    );
    toe.1 -= 0.7 * bump(hop) * f64::from(u > 0.0 && u < 1.0);
    // up over the shaft, and in
    let into = s.on(gets - 0.35, gets);
    if into >= 0.6 {
        toe = along(over, stands, ei((into - 0.6) / 0.4));
    } else {
        toe = along(toe, over, eo(into / 0.6));
    }
    if b < gets {
        if b > 0.0 || dist(at, toe) > 1.0 {
            sock(fx, up(toe, MID + 0.5), dir, 0.16 * sin(TAU * hops * u * 0.5), K, 1.9);
        }
        boot(fx, up(at, h), dir, turned, K, 0.0);
    } else {
        // in it is, a stamp, and home
        let v = s.on(away, 4.0);
        let walk = 3.0 * v;
        let hop = bump(walk.fract()) * f64::from(v > 0.0 && v < 1.0);
        let at = (
            stands.0 - 6.5 * dir * v,
            stands.1 - 1.1 * hop - 0.35 * bump(s.on(gets, gets + 0.3)),
        );
        let k = K * (1.0 - ei(s.on(3.75, 4.0)));
        // (it turns round to go: its toe looks home)
        let face = if b < away - 0.2 { dir } else { -dir };
        boot(fx, up(at, MID + 0.5), face, 0.25 * hop, k, 1.9);
        fx.dust((stands.0, stands.1 + 0.9), 1.2, s.on(gets, gets + 0.6), s.seed + 31);
    }
    if b > 1.0 {
        fx.dust((stands.0, stands.1 + 0.9), 1.0, s.on(1.0, 1.5), s.seed + 30);
    }
}

/// The striped sock by itself, on one toe: `at` is its ankle, as a boot's is; it has a hole.
fn sock(fx: &mut Fx, at: P3, dir: f64, roll: f64, k: f64, leg: f64) {
    let turned = if dir < 0.0 { -roll } else { roll };
    let mut t = Tool::new(Place::facing(at, turned).scaled(dir * k, k));
    let n = (leg / 0.38).ceil() as u32;
    for i in 0..n {
        let (y0, y1) = (0.1 + 0.38 * f64::from(i), 0.12 + 0.38 * f64::from(i + 1));
        let col = if i % 2 == 0 { SOCK } else { SOCK_HI };
        t.slab(&[(-0.42, y0), (0.3, y0), (0.34, y1), (-0.48, y1)], col);
    }
    let top = 0.12 + 0.38 * f64::from(n);
    t.bar(-0.56, top - 0.1, 0.42, top + 0.14, SHOE);
    // its foot hangs down, heel up, and out of the hole looks a toe
    t.slab(
        &[
            (-0.42, 0.14),
            (-0.52, -0.2),
            (-0.36, -0.55),
            (0.1, -0.98),
            (0.42, -1.12),
            (0.62, -0.9),
            (0.5, -0.4),
            (0.3, 0.14),
        ],
        SOCK_HI,
    )
    .slab(
        &[
            (-0.42, 0.14),
            (-0.52, -0.2),
            (-0.36, -0.55),
            (-0.18, -0.35),
            (-0.2, 0.14),
        ],
        SHOE,
    )
    .flat()
    .slab(&[(-0.06, -0.86), (0.1, -0.98), (0.6, -0.72), (0.56, -0.52)], SOCK)
    .flat()
    .dot((0.5, -1.12), 0.2, PINK);
    fx.tool(t);
}

/// What the ordinary attack leaves: a strip of mown grass, and where there is a goal its white line.
fn pitch(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let c = struck(shot);
    let way = shot.at(1.0).1;
    let u = eo(s.on(-2.2, -1.6));
    if shot.on == On::Note || u <= 0.0 || !fx.seen(c, 5.0) {
        return;
    }
    let mut pen = fx.stain();
    for i in 0..5 {
        let (x0, x1) = (-1.6 + 1.05 * f64::from(i), -0.55 + 1.05 * f64::from(i));
        let y = 2.9 * u;
        let quad = [
            off(c, way, x0, -y),
            off(c, way, x1, -y),
            off(c, way, x1, y),
            off(c, way, x0, y),
        ];
        let (col, a) = if i % 2 == 0 { (GRASS, 0.27) } else { (GRASS_LO, 0.2) };
        pen.poly(&quad, col, a);
    }
    if ends(s) == Ends::Goal {
        pen.line(
            off(c, way, LINE, -2.9 * u),
            off(c, way, LINE, 2.9 * u),
            0.16,
            WHITE,
            0.8,
        );
    }
}

// ---- FOUL PLAY: a foul, and the referee

/// Where the mole comes up: beyond the enemy, a little down the page.
fn hill(s: &Strike, c: P) -> P {
    let dir = s.dir();
    let spots = [(2.75, 0.55), (2.4, 1.7), (2.4, -1.4), (-2.6, 1.3)];
    let others: Vec<P> = (s.foes.iter().chain(&s.mates))
        .map(|o| o.at)
        .filter(|&p| dist(p, c) > 0.5)
        .collect();
    spots
        .into_iter()
        .map(|(x, y)| (c.0 + x * dir, c.1 + y))
        .map(|p| {
            let near = others.iter().map(|&o| dist(o, p)).fold(3.0, f64::min);
            let page = (p.0 - 1.0).min(s.page.0 - 1.0 - p.0).min(s.page.1 - 1.2 - p.1).min(0.6);
            (near + page, p)
        })
        .fold((f64::MIN, c), |m, q| if q.0 > m.0 + 0.3 { q } else { m })
        .1
}

/// The referee: a mole, up out of its hill by `out`; `look` is where it looks (1 to what it blows its whistle at), `blow` how
/// hard it whistles.
fn mole(fx: &mut Fx, at: P, dir: f64, out: f64, look: f64, blow: f64) {
    let rise = 1.55 * out;
    let place = Place::facing(up((at.0, at.1 - rise + 0.55), MID + 0.2), 0.05 * look).scaled(dir, 1.0);
    let mut t = Tool::new(place);
    // its shirt is striped, black and white, as a referee's is
    t.oval((0.0, -0.55), 0.82, 0.95, SOCK_HI);
    for x in [-0.58, -0.22, 0.14, 0.5] {
        let y = 0.92 * (1.0_f64 - x * x / 0.68).max(0.0).sqrt();
        t.bar(x - 0.1, -0.55 - y, x + 0.1, -0.55 + 0.98 * y, DARK).flat();
    }
    let x = 0.14 * look;
    // a round head, pale fur, a snout as long as it is, and the pinkest nose there is
    t.oval((x - 0.02, 0.62), 0.78, 0.72, MOLE)
        .oval((x + 0.36, 0.38), 0.6, 0.34, MOLE_HI)
        .dot((x + 0.98, 0.46), 0.27, PINK)
        .dot((x + 1.04, 0.54), 0.08, WHITE)
        .flat();
    for i in 0..3 {
        let q = -0.24 + 0.2 * f64::from(i);
        t.taper(&[(x + q, 1.24), (x + q - 0.08, 1.52)], 0.08, 0.02, MOLE);
    }
    // glasses as thick as bottles: it has never seen a thing
    t.taper(&[(x - 0.72, 0.86), (x + 0.5, 0.86)], 0.06, 0.06, CARD).flat();
    for q in [-0.26, 0.38] {
        t.dot((x + q, 0.84), 0.34, CARD)
            .dot((x + q, 0.84), 0.24, hex(0xe4f6ff))
            .flat()
            .dot((x + q + 0.07, 0.82), 0.075, DARK)
            .flat();
    }
    if blow > 0.02 {
        t.bar(x + 0.7, -0.02, x + 1.12, 0.17, STEEL)
            .metal()
            .dot((x + 1.14, -0.02), 0.19, STEEL)
            .metal();
        t.dot((x + 0.5, 0.12), 0.16 + 0.14 * blow, MOLE_HI);
    }
    fx.tool(t);
    if blow > 0.3 {
        let q = place.point((x + 1.25, 0.25));
        for i in -1..=1 {
            let a = if dir > 0.0 { -0.25 } else { PI + 0.25 } + 0.55 * f64::from(i);
            fx.band(
                MID + 1.0,
                vec![
                    (polar(q, a, 0.15), 0.09 * blow),
                    (polar(q, a, 0.15 + 0.75 * blow), 0.04),
                ],
                WHITE,
                0.0,
                true,
                1.0,
            );
        }
    }
}

/// A mole's paw at `p`, the way `way`: a white shovel with claws.
fn paw(t: &mut Tool, p: P, way: f64, k: f64) {
    for i in -1..=1 {
        let a = way + 0.55 * f64::from(i);
        t.taper(
            &[polar(p, a, 0.2 * k), polar(p, a, 0.52 * k)],
            0.1 * k,
            0.04 * k,
            SOCK_HI,
        );
    }
    t.dot(p, 0.29 * k, SOCK_HI);
}

/// The hill it comes out of: `front` is what lies before it.
fn mound(fx: &mut Fx, at: P, k: f64, front: bool) {
    if k < 0.05 {
        return;
    }
    let h = if front { MID + 0.5 } else { LOW };
    let mut t = Tool::new(Place::facing(up((at.0, at.1 + 0.55), h), 0.0).scaled(k, k));
    if front {
        t.slab(
            &[
                (-1.35, -0.42),
                (-1.15, -0.05),
                (-0.75, 0.2),
                (-0.35, 0.08),
                (0.0, 0.2),
                (0.4, 0.06),
                (0.8, 0.22),
                (1.15, -0.02),
                (1.35, -0.42),
                (0.7, -0.62),
                (-0.7, -0.62),
            ],
            EARTH,
        );
        for (x, y, r) in [
            (-0.8, -0.18, 0.17),
            (-0.25, -0.3, 0.14),
            (0.3, -0.12, 0.18),
            (0.85, -0.25, 0.13),
        ] {
            t.dot((x, y), r * k, mix(EARTH, WHITE, 0.14));
        }
    } else {
        t.oval((0.0, 0.0), 1.4, 0.72, EARTH)
            .oval((0.0, 0.12), 0.86, 0.4, EARTH_LO)
            .flat();
    }
    fx.tool(t);
}

/// A shot's angle as a boot that looks the way `dir` sees it: 0 level, more is down the page.
fn slope(way: f64, dir: f64) -> f64 {
    let a = if dir > 0.0 { way } else { PI - way };
    (a + PI).rem_euclid(TAU) - PI
}

/// LV2.
fn foul(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let b = s.b;
    let dir = s.dir();
    let off_at = b - shot.gone / s.beat;
    let c = struck(shot);
    let second = s.shots.get(1).map_or(1.0, |q| lands(s, q));
    // the tackle: a run-up on the spot, and then it slides, studs first
    let show = pop(s.on(-3.8, -3.4));
    let lies = eio(s.on(off_at - 0.35, off_at));
    let gone = ei(s.on(0.4, 1.0));
    let (p0, _) = shot.at(0.0);
    let trot = (4.0 * b).rem_euclid(1.0);
    let (at, roll) = if b < off_at {
        let stand = (p0.0 + 0.1 * dir, p0.1 - 0.9 - 0.45 * bump(trot) * (1.0 - lies));
        let way = slope(shot.at(0.0).1, dir);
        (stand, lerp(0.22 * sin(TAU * 2.0 * b), way - 0.5 * PI, lies))
    } else {
        let u = s.on(off_at, 0.0);
        let d = lerp(0.0, shot.len - 0.95, u) + 0.55 * eo(s.on(0.0, 0.35));
        let (p, way) = shot.at(d / shot.len);
        let p = if d > shot.len { polar(p, way, d - shot.len) } else { p };
        // and then it makes itself scarce
        (
            (p.0 - 7.0 * dir * gone, p.1 + 0.25 * eo(u) - 0.5 * gone),
            lerp(slope(way, dir) - 0.5 * PI, 0.0, eio(s.on(0.3, 0.5))),
        )
    };
    if gone < 1.0 && show > 0.0 {
        if b > off_at && b < 0.3 {
            let u = b.min(0.0);
            for i in 0..5u64 {
                let t0 = off_at + (u - off_at) * i as f64 / 5.0;
                let q = shot.at(seg(t0, off_at, 0.0)).0;
                fx.chips(
                    up(q, LOW),
                    None,
                    s.since(t0),
                    0.5,
                    6,
                    5.0,
                    if i % 2 == 0 { GRASS } else { EARTH },
                    s.seed + i,
                );
            }
            fx.streaks(up(at, MID), if dir > 0.0 { 0.0 } else { PI }, 2.6, 0.9, WHITE, 0.8);
        }
        boot(fx, up(at, MID + 0.4), dir, roll, 0.95 * show, 1.7);
    }
    // the referee
    let m = hill(s, c);
    let heap = pop(s.on(-0.35, 0.1));
    let out = pop(s.on(0.12, 0.42)) - eio(s.on(2.95, 3.35));
    let whistle = bump(s.on(0.42, 0.86)).min(0.7) / 0.7;
    mound(fx, m, heap, false);
    if (-0.35..0.6).contains(&b) {
        fx.chips(up(m, MID), None, s.since(-0.3), 0.7, 9, 4.0, EARTH, s.seed + 50);
    }
    let toward = if c.0 >= m.0 { 1.0 } else { -1.0 };
    if out > 0.02 {
        // it looks the other way, then this way
        let look = lerp(0.0, 1.0, s.on(0.5, 0.8)) - 1.6 * bump(s.on(1.9, 2.6));
        mole(fx, m, toward, out, look, whistle);
    }
    // the card: up, and slap
    let up_card = eo(s.on(second - 0.42, second - 0.14));
    let slap = ei(s.on(second - 0.14, second));
    let peels = ei(s.on(second + 1.7, second + 2.2));
    let hand = (m.0 + 0.75 * toward, m.1 - 0.75);
    let high = (m.0 + 0.3 * toward, m.1 - 2.9);
    // (it sticks to the side of the ball that is nearer to the mole)
    let away = angle(c, m);
    let stuck = polar(c, away, 0.62);
    if out > 0.5 && b < second + 0.75 {
        let p = along(along(hand, high, up_card), stuck, slap);
        let p = along(p, hand, eio(s.on(second + 0.15, second + 0.5)));
        let from = (m.0 + 0.5 * toward, m.1 - 0.35);
        let mut t = Tool::new(Place::page(MID + 0.7));
        t.taper(&[from, along(from, p, 0.55), p], 0.22, 0.18, MOLE);
        paw(&mut t, p, angle(from, p), 0.95);
        fx.tool(t);
    }
    if b > second - 0.42 && peels < 1.0 {
        let p = along(along(hand, high, up_card), stuck, slap);
        let p = (p.0, p.1 + 2.4 * peels);
        let lean = 0.3 * toward * (1.0 - slap) - 0.22 * toward * slap
            + 2.6 * peels
            + 0.25 * ring(s.since(second).max(0.0), 5.0, 0.25);
        let mut t = Tool::new(Place::facing(up(p, MID + 0.9), lean).scaled(1.0 - 0.6 * peels, 1.0));
        t.slab(&[(-0.44, -0.62), (0.44, -0.62), (0.44, 0.62), (-0.44, 0.62)], CARD)
            .slab(
                &[(-0.34, -0.5), (-0.2, -0.5), (-0.2, 0.5), (-0.34, 0.5)],
                mix(CARD, WHITE, 0.6),
            )
            .flat();
        fx.tool(t);
    }
    // the victim: off its feet, and then this
    let Some(first) = s.blows.first() else { return };
    let popped = s.blows.iter().any(|q| q.popped && b >= beat_of(q));
    if b < 0.0 || popped || s.blows.iter().any(|q| q.shielded) {
        return;
    }
    let u = s.on(0.0, 0.72);
    let since = s.since(second);
    let push = if c.0 >= m.0 { 1.0 } else { -1.0 };
    fx.pose(
        first.ball,
        Pose {
            off: (push * 0.35 * fade(since, 0.25) + 0.5 * dir * bump(u), -0.9 * bump(u)),
            lift: 1.7 * bump(u),
            squash: -0.24 * fade(s.since(0.72), 0.16) * f64::from(b >= 0.72) - 0.22 * fade(since, 0.16),
            way: if b < 0.95 { PI / 2.0 } else { away },
            roll: dir * 360.0 * eo(u) + push * 16.0 * ring(since.max(0.0), 3.0, 0.35),
            ..Pose::REST
        },
    );
}

/// What LV2 leaves: the track of the slide, and a molehill.
fn molehill(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let c = struck(shot);
    let off_at = s.b - shot.gone / s.beat;
    let u = s.on(off_at, 0.0);
    if u > 0.0 {
        let pts: Vec<P> = (0..=12).map(|i| shot.at(u * f64::from(i) / 12.0).0).collect();
        let mut pen = fx.stain();
        pen.stroke(&pts, 0.5, 0.75, EARTH, 0.28);
        for side in [-0.3, 0.0, 0.3] {
            let q: Vec<P> = pts.iter().map(|p| (p.0, p.1 + side)).collect();
            pen.stroke(&q, 0.05, 0.07, EARTH_LO, 0.42);
        }
    }
    let k = seg(s.b, 3.0, 3.3);
    let m = hill(s, c);
    if k > 0.0 && fx.seen(m, 2.5) {
        // a ragged heap of crumbs round a dark hole
        let at = (m.0, m.1 + 0.55);
        let heap = |r: f64, o: P| -> Vec<P> {
            (0..20u64)
                .map(|i| {
                    let (a, r) = (TAU * i as f64 / 20.0, r * (1.0 + 0.17 * rnd2(s.seed, 60 + i)));
                    (at.0 + o.0 + r * cos(a), at.1 + o.1 + 0.6 * r * sin(a))
                })
                .collect()
        };
        let mut pen = fx.paper();
        pen.poly(&heap(1.42, (0.1, 0.14)), DARK, 0.2 * k)
            .poly(&heap(1.36, (0.0, 0.0)), EARTH_LO, k)
            .poly(&heap(1.12, (-0.05, -0.08)), EARTH, k);
        for i in 0..18u64 {
            let (a, r) = (
                TAU * (i as f64 + 0.6 * rnd(s.seed, 90 + i)) / 18.0,
                0.75 + 0.95 * rnd(s.seed, 120 + i),
            );
            let col = [EARTH_LO, mix(EARTH, WHITE, 0.22), EARTH][(i % 3) as usize];
            pen.disc(
                (at.0 + r * cos(a), at.1 - 0.05 + 0.6 * r * sin(a)),
                0.09 + 0.09 * rnd(s.seed, 150 + i),
                col,
                k,
            );
        }
        fx.stain().oval((at.0, at.1 - 0.06), 0.55, 0.27, 0.0, DARK, 0.9 * k);
    }
}

// ---- FOOSBALL: table football, and you are the ball

/// Where the two rods run, from the line the enemies lie in: the shooter's own on this side of it, the other one beyond.
const NEAR: f64 = -3.42;
const FAR: f64 = 4.25;
/// How far a man has swung round his rod as his toes touch the ball.
const TOUCH: f64 = 1.32;
/// How they hang when nothing happens (from above an upright man is only a head on a rod), and how far they lean back.
const HANG: f64 = -1.0;
const COCKED: f64 = -1.95;

/// One kick of the rod: its beat, the ball it is for and where that stands, and how far the rod is pulled for it.
struct Kick {
    b: f64,
    ball: Option<usize>,
    at: P,
    pull: f64,
    popped: bool,
    shielded: bool,
}

/// The table: the line the balls are played in, the men along a rod, and the kicks.
struct Table {
    dir: f64,
    mid: f64,
    /// Where the men are on a rod that nobody pulls at.
    men: Vec<f64>,
    kicks: Vec<Kick>,
    /// The one that does not get home, a place in `kicks`.
    lost: Option<usize>,
    /// Where the slot is in the page's lower edge.
    slot: P,
}

fn table(s: &Strike) -> Table {
    let mut own: Vec<&Blow> = Vec::new();
    for q in s.blows.iter().filter(|q| q.kind == HitKind::Own && q.slot < 5) {
        if !own.iter().any(|o| o.slot == q.slot) {
            own.push(q);
        }
    }
    own.sort_by_key(|q| q.slot);
    let mut kicks: Vec<Kick> = own
        .iter()
        .map(|q| Kick {
            b: beat_of(q),
            ball: Some(q.ball),
            at: q.at,
            pull: 0.0,
            popped: q.popped,
            shielded: q.shielded,
        })
        .collect();
    if kicks.is_empty() {
        kicks.push(Kick {
            b: 0.0,
            ball: None,
            at: s.to,
            pull: 0.0,
            popped: false,
            shielded: false,
        });
    }
    let mid = kicks.iter().map(|k| k.at.0).sum::<f64>() / kicks.len() as f64;
    // the men stand so far apart that where one of them kicks a ball the others swing past the rest of them
    let ys: Vec<f64> = kicks.iter().map(|k| k.at.1).collect();
    let clear = |p: f64| {
        let mut least = 2.0_f64;
        for &a in &ys {
            for n in [-3.0, -2.0, -1.0, 1.0, 2.0, 3.0] {
                for &b in &ys {
                    least = least.min((a + n * p - b).abs());
                }
            }
        }
        least - 0.12 * (p - 5.4).abs()
    };
    let best = |of: &dyn Fn(f64) -> f64, from: f64, step: f64, n: i32| {
        (0..n)
            .map(|i| from + step * f64::from(i))
            .map(|x| (of(x), x))
            .fold((f64::MIN, from), |m, q| if q.0 > m.0 { q } else { m })
            .1
    };
    let pitch = best(&clear, 4.4, 0.2, 13);
    let pull = |o: f64, y: f64| {
        let d = (y - o).rem_euclid(pitch);
        if d > 0.5 * pitch { d - pitch } else { d }
    };
    let far = |o: f64| -ys.iter().map(|&y| pull(o, y).abs()).fold(0.0, f64::max);
    let first = best(&far, 0.0, pitch / 24.0, 24);
    for k in &mut kicks {
        k.pull = pull(first, k.at.1);
    }
    let men = (-1..6)
        .map(|n| first + pitch * f64::from(n))
        .filter(|y| (-0.6..s.page.1 - 1.7).contains(y))
        .collect();
    // (the lowest of those that stay: nobody lies in its way)
    let stays = |k: &Kick| {
        let later = |q: &Blow| Some(q.ball) == k.ball && beat_of(q) > k.b;
        k.ball.is_some() && !k.popped && !k.shielded && !s.blows.iter().any(later)
    };
    let lost = (0..kicks.len())
        .filter(|&i| stays(&kicks[i]))
        .max_by(|&i, &j| kicks[i].at.1.total_cmp(&kicks[j].at.1));
    Table {
        dir: s.dir(),
        mid,
        men,
        kicks,
        lost,
        slot: (mid, s.page.1 - 1.0),
    }
}

/// The beats the lost one rolls from and to, drops in at, and comes out again; the rods go.
const ROLLS: (f64, f64) = (1.55, 2.8);
const CLONK: f64 = 3.0;
const OUT: f64 = 3.45;
const PULLED: f64 = 3.5;

impl Table {
    /// The beats of the first and the last kick.
    fn first(&self) -> f64 {
        self.kicks[0].b
    }
    fn last(&self) -> f64 {
        self.kicks[self.kicks.len() - 1].b
    }

    /// A point `on` ahead of the balls' line, at the height `y` of the page.
    fn at(&self, on: f64, y: f64) -> P {
        (self.mid + self.dir * on, y)
    }

    /// How far a rod is pulled out: from kick to kick (the far one `late` beats after the near one), and then slowly after
    /// the one that rolls.
    fn pulled(&self, b: f64, late: f64) -> f64 {
        let b = b - late;
        let first = &self.kicks[0];
        let fidget = 0.5 * bump(seg(b, -3.2, -2.75)) - 0.6 * bump(seg(b, -2.2, -1.75));
        let mut y = fidget + first.pull * eio(seg(b, -1.5, -1.05));
        for k in self.kicks.windows(2) {
            y += (k[1].pull - k[0].pull) * eio(seg(b, k[0].b + 0.1, k[1].b - 0.12));
        }
        let end = self.kicks[self.kicks.len() - 1].pull;
        lerp(y, 0.35 * end + 0.5, eio(seg(b, self.last() + 0.6, ROLLS.1)))
    }

    /// How far the near men have swung round their rod: tick, tack, all the way back; and round and round.
    fn whirl(&self, b: f64) -> f64 {
        let (t0, t1) = (self.first(), self.last());
        if b < t0 {
            let tick = 0.62 * bump(seg(b, -3.25, -2.75)) - 0.5 * bump(seg(b, -2.25, -1.8));
            let back = lerp(HANG + tick, COCKED, eio(seg(b, -1.5, -1.0)));
            return lerp(back, TOUCH, ei(seg(b, t0 - 0.17, t0)));
        }
        // a turn an eighth, and then it runs out
        let speed = 2.0 * TAU;
        if b < t1 {
            return TOUCH + speed * (b - t0);
        }
        let more = HANG - TOUCH + 2.0 * TAU;
        let long = 2.0 * more / speed;
        let u = seg(b, t1, t1 + long);
        TOUCH + more * u * (2.0 - u)
    }

    /// The same of the far men, their boots toward the balls: they stand ready, and send back what comes.
    fn parry(&self, b: f64) -> f64 {
        let ready = lerp(HANG, -0.75, eio(seg(b, -1.5, -1.0)));
        let ready = ready + 0.5 * bump(seg(b, -2.75, -2.25));
        let kick: f64 = self
            .kicks
            .iter()
            .filter(|k| k.ball.is_some() && !k.popped && !k.shielded)
            .map(|k| eo(seg(b, k.b + 0.17, k.b + 0.3)) - eio(seg(b, k.b + 0.36, k.b + 0.62)))
            .fold(0.0, f64::max);
        let back = eio(seg(b, self.last() + 0.8, self.last() + 1.3));
        lerp(ready, HANG, back) + 1.95 * kick
    }

    /// Where the ball of the kick `i` is, from its place: into line, against the far men, back; and the lost one's way.
    fn ball(&self, i: usize, b: f64) -> (P, f64) {
        let k = &self.kicks[i];
        let line = (self.mid - k.at.0, 0.0);
        let into = eio(seg(b, -3.1, -2.5));
        if k.shielded || k.popped && b >= k.b {
            return ((0.0, 0.0), 0.0);
        }
        let t = k.b;
        let there = 2.55 * eo(seg(b, t, t + 0.23));
        let back = eio(seg(b, t + 0.25, t + 0.8));
        let fly = self.dir * there * (1.0 - back);
        let hop = 0.35 * bump(seg(b, t + 0.8, t + 1.0));
        if self.lost != Some(i) {
            let home = eio(seg(b, t + 0.3, t + 0.85));
            return ((line.0 * into * (1.0 - home) + fly, -hop), 0.4 * bump(back));
        }
        let from = ROLLS.0.max(t + 0.75);
        let down = seg(b, from, ROLLS.1);
        let down = 0.35 * down + 0.65 * eio(down);
        let to = self.slot.1 - 1.5 - k.at.1;
        let sway = 0.35 * self.dir * sin(TAU * 1.1 * down) * (1.0 - down);
        let drop = ei(seg(b, ROLLS.1, CLONK));
        let mut off = (line.0 * into + fly + sway, to * down + 1.45 * drop);
        // and out again, and home in one hop
        let u = seg(b, OUT, 3.95);
        if b >= OUT {
            off = (line.0 * (1.0 - eio(u)), (to + 1.2) * (1.0 - eo(u)) - 1.6 * bump(u));
        }
        (off, 0.4 * bump(back) + 3.4 * bump(u))
    }
}

/// What a side of the table wears.
struct Kit {
    shirt: Col,
    hoop: Col,
    shorts: Col,
    sock: Col,
    boot: Col,
}

const OURS: Kit = Kit {
    shirt: SOCK_HI,
    hoop: hex(0xf2541b),
    shorts: SOCK_HI,
    sock: DARK,
    boot: SHOE,
};
const THEIRS: Kit = Kit {
    shirt: hex(0x3f8cf0),
    hoop: hex(0xd8ebff),
    shorts: hex(0xd8ebff),
    sock: hex(0x3f8cf0),
    boot: hex(0x232a52),
};
/// Turned wood, and the lacquer of their hair.
const WOODEN: Col = hex(0xeab882);
const HAIR: Col = hex(0x4b2a1c);

/// A man of the table's on his rod at `at`, `on` the way he plays (1 right, -1 left): `phi` how far he has swung round the
/// rod (0 hanging, his boots forward from there on), `lean` how far he is turned on the page to look after something.
fn man(fx: &mut Fx, at: P, on: f64, phi: f64, lean: f64, k: f64, kit: &Kit) {
    if k < 0.05 {
        return;
    }
    let (c, s) = (cos(phi), sin(phi));
    let mut t = Tool::new(Place::facing(up(at, MID + 1.6), lean).scaled(on * k, k));
    // he is as thick as that; a piece of him from `a` to `b` along his body, `wa` and `wb` wide to each side
    let piece = |t: &mut Tool, a: f64, b: f64, wa: f64, wb: f64, thick: f64, col: Col| {
        let thick = thick * c.abs();
        let (x0, x1, w0, w1) = if s >= 0.0 {
            (a * s - thick, b * s + thick, wa, wb)
        } else {
            (b * s - thick, a * s + thick, wb, wa)
        };
        t.slab(&[(x0, -w0), (x1, -w1), (x1, w1), (x0, w0)], col);
    };
    for i in 0..5 {
        // what is uppermost lies on top: his head as he hangs, his boots as they go over
        match if c >= 0.0 { i } else { 4 - i } {
            0 => {
                piece(&mut t, 1.55, 2.0, 0.42, 0.42, 0.2, kit.sock);
                for y in [-0.31, 0.31] {
                    let r = 0.31 + 0.12 * c.abs();
                    t.oval((2.14 * s, y), r, 0.3, kit.boot);
                    if c < -0.25 {
                        // his studs, over our heads
                        for (x, z) in [(-0.14, -0.1), (0.14, -0.1), (0.0, 0.12)] {
                            t.dot((2.14 * s + x, y + z), 0.05, SOCK_HI).flat();
                        }
                    }
                }
            }
            1 => piece(&mut t, 1.0, 1.6, 0.36, 0.38, 0.2, WOODEN),
            2 => piece(&mut t, 0.5, 1.15, 0.56, 0.54, 0.26, kit.shorts),
            3 => {
                piece(&mut t, -0.82, 0.55, 0.72, 0.55, 0.32, kit.shirt);
                for (a, w) in [(-0.62, 0.69), (-0.12, 0.62), (0.34, 0.57)] {
                    piece(&mut t, a, a + 0.24, w, w - 0.02, 0.0, kit.hoop);
                    t.flat();
                }
            }
            _ => {
                t.dot((-1.12 * s, 0.0), 0.47, WOODEN);
                t.oval(
                    (-1.12 * s - 0.14 * c.signum() * (1.0 - s.abs()) - 0.13 * s.signum(), 0.0),
                    0.36,
                    0.43,
                    HAIR,
                )
                .flat();
            }
        }
    }
    fx.tool(t);
}

/// A rod of polished steel over the page, `down` balls down out of it, with its black grip below the page's lower edge.
fn rod(fx: &mut Fx, x: f64, foot: f64, down: f64, turned: f64) {
    let h = MID + 1.4;
    fx.pipe(
        h,
        &[((x, down - 3.0), 0.19), ((x, foot + down), 0.19)],
        hex(0xb9c2d2),
        0.55,
    );
    let mut t = Tool::new(Place::facing(up((x, foot + down), h), 0.0));
    t.taper(&[(0.0, 0.3), (0.0, -2.0)], 0.42, 0.42, hex(0x34313f));
    for i in 0..4 {
        // its ribs run round it as it turns
        let y = 0.1 - 0.55 * (f64::from(i) + (turned / TAU).rem_euclid(1.0));
        t.bar(-0.4, y - 0.08, 0.4, y + 0.08, hex(0x6b6780)).flat();
    }
    t.taper(&[(0.0, 0.42), (0.0, 0.62)], 0.36, 0.36, STEEL).metal();
    fx.tool(t);
}

/// The slot in the table's end: the hole, and its brass lip before what drops in.
fn slot(fx: &mut Fx, at: P, k: f64, jolt: f64) {
    if k < 0.05 {
        return;
    }
    let at = (at.0, at.1 + 0.16 * jolt);
    let mut t = Tool::new(Place::facing(up(at, LOW), 0.0).scaled(k, k));
    t.slab(
        &[
            (-1.75, -0.85),
            (1.75, -0.85),
            (1.75, 0.6),
            (1.4, 0.95),
            (-1.4, 0.95),
            (-1.75, 0.6),
        ],
        CARD,
    )
    .slab(
        &[
            (-1.35, -0.6),
            (1.35, -0.6),
            (1.35, 0.4),
            (1.1, 0.62),
            (-1.1, 0.62),
            (-1.35, 0.4),
        ],
        DARK,
    )
    .flat();
    fx.tool(t);
    let mut t = Tool::new(Place::facing(up(at, MID + 0.5), 0.0).scaled(k, k));
    t.bar(-1.75, -0.95, 1.75, -0.42, CARD);
    for x in [-1.45, 1.45] {
        t.dot((x, -0.68), 0.11, SHOE_LO).flat();
    }
    fx.tool(t);
}

/// LV3.
fn foosball(fx: &mut Fx, s: &Strike) {
    let b = s.b;
    let tb = table(s);
    let (first, last) = (tb.first(), tb.last());
    let foot = s.page.1 + 0.3;
    // out they come, shunk, shunk, and away again
    let away = 24.0 * ei(s.on(PULLED, 4.0));
    let down = |t0: f64| 24.0 * (1.0 - eo(s.on(t0, t0 + 0.42))) + away;
    let (near, far) = (down(-4.0), down(-3.5));
    let (whirl, parry) = (tb.whirl(b), tb.parry(b));
    let shiver = 0.05 * sin(s.t * 70.0) * s.on(-1.0, -0.7) * f64::from(b < first - 0.17);
    // what they all look after: the one that rolls; or, where there is none left, the table's real ball, which comes now
    let real = tb.lost.is_none() && b > 1.6;
    let real_at = {
        let u = s.on(1.7, 2.9);
        let (slot, y) = (tb.slot, 0.5 * s.page.1);
        (tb.mid + 0.3 * sin(TAU * 0.8 * u), lerp(slot.1 - 0.3, y, eo(u)))
    };
    let look = match tb.lost {
        Some(i) => {
            let off = tb.ball(i, b).0;
            (tb.kicks[i].at.0 + off.0, tb.kicks[i].at.1 + off.1)
        }
        None => real_at,
    };
    let looks = eio(s.on(last + 0.75, last + 1.3)) * (1.0 - eio(s.on(3.05, 3.4)));
    slot(
        fx,
        tb.slot,
        pop(s.on(1.2, 1.6)) - ei(s.on(3.75, 4.0)),
        ring(s.since(CLONK).max(0.0), 4.0, 0.25) * f64::from(b >= CLONK) + bump(s.on(OUT - 0.1, OUT + 0.15)),
    );
    for (x, late, d) in [(NEAR, 0.0, near), (FAR, 0.17, far)] {
        if d >= 23.9 {
            continue;
        }
        let ours = x < 0.0;
        let p = tb.at(x, 0.0).0;
        rod(
            fx,
            p,
            foot + 0.6 * tb.pulled(b, late),
            d,
            if ours { whirl } else { 0.0 },
        );
        let on = if ours { tb.dir } else { -tb.dir };
        for &y in &tb.men {
            let at = (p, y + tb.pulled(b, late) + d);
            // his head turns after it
            let lean = {
                let a = angle((0.0, 0.0), ((look.0 - at.0).abs().max(2.0), look.1 - at.1));
                on * looks * a.clamp(-0.55, 0.55)
            };
            let phi = if ours { whirl + shiver } else { parry };
            man(fx, at, on, phi, lean, 1.0, if ours { &OURS } else { &THEIRS });
        }
    }
    // toe and ball, ball and shin
    for (i, k) in tb.kicks.iter().enumerate() {
        let c = tb.at(0.0, k.at.1);
        let t = s.since(k.b);
        fx.star(up((c.0 - 0.95 * tb.dir, c.1), LOW), 2.0, SHOE_HI, t, s.seed + i as u64);
        if b >= k.b && b < k.b + 0.5 && k.ball.is_some() && !k.popped && !k.shielded {
            let (off, _) = tb.ball(i, b);
            let p = (k.at.0 + off.0, k.at.1);
            let way = if tb.dir > 0.0 { 0.0 } else { PI };
            if b > k.b + 0.01 && b < k.b + 0.24 {
                fx.streaks(up(p, MID), way, 2.4, 0.8, WHITE, 0.9);
            }
            fx.star(
                up(tb.at(2.55 + 0.9, k.at.1), LOW),
                1.3,
                THEIRS.hoop,
                s.since(k.b + 0.23),
                s.seed + 9 + i as u64,
            );
        }
        // the balls: they know what is coming
        let Some(ball) = k.ball else { continue };
        let (off, lift) = tb.ball(i, b);
        let fear = 0.05 * sin(s.t * 60.0 + i as f64) * s.on(-1.0, -0.8) * f64::from(b < k.b);
        let inside = tb.lost == Some(i) && b >= ROLLS.1;
        let size = if !inside {
            1.0
        } else if b < CLONK {
            1.0 - 0.75 * ei(s.on(ROLLS.1, CLONK))
        } else if b < OUT {
            0.001
        } else {
            0.3 + 0.7 * eo(s.on(OUT, OUT + 0.2))
        };
        let t1 = s.since(k.b + 0.23);
        let pressed = 0.24 * fade(t1, 0.09) * f64::from(t1 >= 0.0 && !k.popped && !k.shielded);
        fx.pose(
            ball,
            Pose {
                off: (off.0 + fear, off.1),
                lift,
                size,
                squash: -pressed - 0.2 * fade(s.since(3.95), 0.1) * f64::from(inside && b >= 3.95),
                way: 0.0,
                roll: 57.0 * (off.0 + tb.dir * off.1),
                ..Pose::REST
            },
        );
    }
    if (CLONK..OUT).contains(&b) && tb.lost.is_some() {
        // it rumbles along inside the table
        for i in 0..3u64 {
            let t = s.since(CLONK + 0.15 * i as f64);
            let x = tb.slot.0 + 1.9 * [-1.0, 1.0, -0.4][i as usize];
            fx.scraps(
                up((x, tb.slot.1), LOW),
                t,
                0.5,
                5,
                4.5,
                [SHOE, CARD, WHITE][i as usize],
                s.seed + 40 + i,
            );
        }
    }
    if real {
        let k = pop(s.on(1.6, 1.8)) - ei(s.on(3.55, 3.8));
        football(fx, up(real_at, MID), PI / 2.0, -2.2 * real_at.1, 0.5 * k);
    }
    // whose rod it is: it turns along with it
    let turns = if b < first { 0.0 } else { whirl - TOUCH };
    let knock = fade(s.since(-4.0), 0.15) + fade(s.since(-3.5), 0.15) * f64::from(b >= -3.5);
    fx.pose(
        s.who,
        Pose {
            squash: -0.12 * knock - 0.1 * s.on(-1.5, -1.0) * f64::from(b < first),
            way: PI / 2.0,
            roll: tb.dir * turns.to_degrees(),
            ..Pose::REST
        },
    );
}

/// What LV3 leaves: the table's white lines, its spot and its circle.
fn kick_off(fx: &mut Fx, s: &Strike) {
    let tb = table(s);
    let u = eo(seg(s.b, 0.0, 0.6));
    let c = (tb.mid, 0.5 * s.page.1);
    if u <= 0.0 || !fx.seen(c, 5.0) {
        return;
    }
    let mut pen = fx.stain();
    pen.arc(c, 2.0, 0.14, -PI / 2.0, -PI / 2.0 + TAU * u, WHITE, 0.55)
        .disc(c, 0.26, WHITE, 0.55 * u)
        .line((c.0 - 3.2 * u, c.1), (c.0 - 2.0 * u, c.1), 0.14, WHITE, 0.55)
        .line((c.0 + 2.0 * u, c.1), (c.0 + 3.2 * u, c.1), 0.14, WHITE, 0.55);
}

// ---- SUDDEN DEATH: kick-ups

/// How big the boot is that does them.
const BIG: f64 = 1.2;

/// Its kicks: the first blow on each of its five eighths. The others are none: a note that joins a chord, what a popped ball
/// left over, what a dome throws back.
fn kicks_of(s: &Strike) -> Vec<&Blow> {
    (0..5)
        .filter_map(|slot| s.blows.iter().find(|q| q.slot == slot && q.ball != s.who))
        .collect()
}

/// LOW.
fn kick_ups(fx: &mut Fx, s: &Strike) {
    let b = s.b;
    let dir = s.dir();
    // its kicks, when and where: each falls on the nearest other enemy that still stands
    let mine = kicks_of(s);
    let mut kicks: Vec<(f64, P)> = mine.iter().map(|q| (beat_of(q), q.at)).collect();
    if kicks.is_empty() {
        kicks = (0..5).map(|i| (0.5 * f64::from(i), s.to)).collect();
    }
    let last = kicks.len() - 1;
    // where the boot stands so that the one it kicks lies on its toe
    let stand = |c: P| (c.0 - 1.5 * BIG * dir, c.1 + 1.85);
    let (start, first) = ((s.me.0 + 1.6 * dir, s.me.1 - 0.7), stand(kicks[0].1));
    // it hops over on its one leg, having tapped its toe for a while
    let hops = 4.0;
    let u = s.on(-2.35, -0.4);
    let hop = bump((hops * u).fract());
    let tap = if b < -2.4 { bump((2.0 * b).rem_euclid(1.0)) } else { 0.0 };
    let show = pop(s.on(-3.9, -3.5)) - ei(s.on(3.7, 4.2));
    let mut at = along(start, first, u);
    at.1 -= 1.5 * hop + 0.05;
    let mut roll = -0.32 * tap + 0.25 * hop * sin(TAU * hops * u);
    for (i, &(t, c)) in kicks.iter().enumerate() {
        // every kick: down, and a flick of the toe
        let dips = bump(seg(b, t - 0.3, t));
        let flick = eo(seg(b, t - 0.07, t + 0.05)) - eio(seg(b, t + 0.08, t + 0.34));
        if i == last && last > 0 {
            // the volley: all the way back, and all the way through
            let back = eio(seg(b, t - 0.42, t - 0.12)) - ei(seg(b, t - 0.12, t));
            let through = eo(seg(b, t, t + 0.22)) - eio(seg(b, t + 0.6, t + 1.1));
            roll += 0.95 * back - 1.25 * through;
            at.0 += dir * (-1.6 * back + 1.0 * through);
            let meets = eio(seg(b, t - 0.4, t)) - eio(seg(b, t + 0.6, t + 1.1));
            at.1 -= 0.7 * back + 1.0 * through + 1.05 * meets;
        } else {
            roll += 0.28 * dips - 0.6 * flick;
            at.1 += 0.22 * dips - 0.5 * flick;
        }
        // and in one hop over to the next one, which is on its way down
        if let Some(&(t1, to)) = kicks.get(i + 1) {
            let v = eio(seg(b, t + 0.08, t1 - 0.05));
            let far = dist(c, to);
            at.0 += (to.0 - c.0) * v;
            at.1 += (to.1 - c.1) * v - (0.3 * far).min(1.7) * bump(v);
            roll += 0.5 * (far / 6.0).min(1.0) * bump(v);
        }
    }
    // (under the balls: the enemy lies on the toe, and when it bursts nothing stands before it)
    boot(fx, up(at, MID - 0.3), dir, roll, BIG * show, 2.7);
    if u > 0.0 && u < 1.0 {
        let land = (hops * u).floor() / hops;
        let q = along(start, first, land);
        fx.dust((q.0, q.1 + 1.0), 1.0, (hops * u).fract(), s.seed + (hops * u) as u64);
    }
    let kicked = |q: &Blow| mine.iter().any(|k| k.i == q.i);
    stars(fx, s, 1.5, |q| if kicked(q) { (q.at.0, q.at.1 + 0.95) } else { q.rim });
    // the enemies: each is in the air until the boot is back under it
    for (i, &q) in mine.iter().enumerate() {
        let t0 = beat_of(q);
        let next = mine[i + 1..].iter().find(|o| o.ball == q.ball).map(|o| beat_of(o));
        if b < t0 || next.is_some_and(|t1| b >= t1) || q.popped || q.shielded {
            continue;
        }
        if i == last {
            at_us(fx, s, q, t0);
            continue;
        }
        // (one that is not kicked again comes down by itself, and bounces once)
        let t1 = next.unwrap_or(t0 + 1.0);
        let v = seg(b, t0, t1);
        let again = if next.is_some() {
            0.0
        } else {
            bump(seg(b, t1, t1 + 0.4))
        };
        let high = [2.1, 2.3, 2.6, 3.3][i.min(3)] * ((t1 - t0) / 0.5).min(1.6);
        let sway = [0.3, -0.35, 0.3, 0.0][i.min(3)] * bump(v);
        let turns = if i % 2 == 0 { 360.0 } else { -360.0 };
        fx.pose(
            q.ball,
            Pose {
                off: (dir * sway, -high * 4.0 * v * (1.0 - v) - 0.5 * again),
                lift: 0.8 * bump(v),
                squash: -0.26 * fade(s.since(t0), 0.09) - 0.2 * fade(s.since(t1), 0.12) * f64::from(b >= t1),
                way: PI / 2.0,
                roll: dir * turns * v,
                ..Pose::REST
            },
        );
    }
}

/// The volley on the beat `volley`: the one it hits flies at us, onto the glass of the screen.
fn at_us(fx: &mut Fx, s: &Strike, q: &Blow, volley: f64) {
    let (b, c, dir) = (s.b, q.at, s.dir());
    let splat = volley + 0.34;
    let drops = splat + 1.05;
    let near = ei(seg(b, volley, splat));
    let falls = eio(seg(b, drops, drops + 0.4));
    let slides = eio(seg(b, splat + 0.3, drops));
    let hits = s.since(splat);
    let size = lerp(lerp(1.0, 2.75, near), 1.0, falls);
    let on_glass = b >= splat && b < drops;
    fx.pose(
        q.ball,
        Pose {
            off: (
                0.3 * dir * near * (1.0 - falls),
                (-1.7 * near + 2.2 * slides) * (1.0 - falls),
            ),
            lift: 4.0 * near * (1.0 - falls),
            size,
            squash: -0.2 * fade(hits, 0.2) * f64::from(b >= splat) + 0.09 * slides * (1.0 - falls)
                - 0.3 * fade(s.since(drops + 0.4), 0.16) * f64::from(b >= drops + 0.4),
            way: PI / 2.0,
            roll: dir * (25.0 * near * (1.0 - slides) + 12.0 * sin(TAU * 1.5 * b) * f64::from(on_glass) * slides),
            ..Pose::REST
        },
    );
    if b >= splat {
        // the glass of the screen cracks where it was hit: a star of thin lines, and some across from one to the next
        let a = 1.0 - seg(b, drops, drops + 0.35);
        let o = (c.0 + 0.3 * dir, c.1 - 1.7);
        let grown = eo(seg(hits, 0.0, 0.07));
        let ang = |i: u64| i as f64 * TAU / 9.0 + 0.3 * rnd2(s.seed, i % 9);
        for i in 0..9 {
            let l = (3.6 + 1.8 * rnd(s.seed, 20 + i)) * grown;
            let line: Vec<(P, f64)> = (0..=5u64)
                .map(|j| {
                    let u = j as f64 / 5.0;
                    let jag = 0.2 * rnd2(s.seed, 40 + 6 * i + j) * bump(u);
                    (off(o, ang(i), lerp(0.25, l, u), jag), lerp(0.045, 0.014, u))
                })
                .collect();
            fx.band(9.0, line, WHITE, 0.0, false, 0.9 * a);
        }
        for (i, r) in [(0, 1.7), (1, 2.6), (3, 2.0), (4, 2.9), (6, 1.8), (7, 2.5)] {
            let across = vec![
                (polar(o, ang(i), r * grown), 0.022),
                (polar(o, 0.5 * (ang(i) + ang(i + 1)), 0.9 * r * grown), 0.03),
                (polar(o, ang(i + 1), 1.08 * r * grown), 0.022),
            ];
            fx.band(9.0, across, WHITE, 0.0, false, 0.8 * a);
        }
        // (behind the ball, which is as big as the screen)
        fx.star(up(o, LOW), 4.3, SHOE_HI, hits, s.seed + 3);
    }
    if b >= drops + 0.4 {
        fx.dust(c, 1.9, seg(b, drops + 0.4, drops + 1.1), s.seed + 5);
    }
}

/// What the LOW leaves: a print of its studs by each one it kicked.
fn studs(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    let col = mix(INK, EARTH_LO, 0.5);
    for q in kicks_of(s) {
        let (i, c) = (q.i as u64, q.at);
        let u = seg(s.b, beat_of(q), beat_of(q) + 0.2);
        if u <= 0.0 || !fx.seen(c, 4.0) {
            continue;
        }
        let o = (
            c.0 - dir * (1.9 + 0.5 * rnd2(s.seed, i)),
            c.1 + 1.6 + 0.6 * rnd2(s.seed, 9 + i),
        );
        let lean = 0.25 * rnd2(s.seed, 18 + i);
        let mut pen = fx.stain();
        for (x, y, r) in [
            (-0.45, -0.14, 0.12),
            (-0.45, 0.14, 0.12),
            (0.4, -0.2, 0.13),
            (0.4, 0.2, 0.13),
            (0.8, -0.16, 0.12),
            (0.8, 0.16, 0.12),
            (1.1, 0.0, 0.12),
        ] {
            let p = off(o, if dir > 0.0 { lean } else { PI - lean }, x, y);
            pen.disc(p, r, col, 0.5 * u);
        }
    }
}
