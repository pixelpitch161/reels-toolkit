//! BASS GUITAR's show ([`Show`]): its four attacks as Bar Fight's page draws them. The quiet one at the back, who turns
//! out to be maddeningly good at every game there is.
//!
//! - Ordinary, Pick toss (bank): one purple pick, and every time it is something else. (1) A shark's fin: it cuts through
//!   the paper, once round the enemy, goes under, and what was under it bites; glass, bah. (2) Six red cups in a triangle:
//!   it flicks the enemy, once on the page, tock, and plop, into the first. (3) The tongue of a wheel of fortune, with the
//!   enemy for its hub: fast, slower, one more, stop. (Boxing's bouncing pick; the three games are new.)
//! - LV2, FRET SLIDE (beam): its neck, maple with black dots, is laid down plank by plank as a bowling lane. The enemy is
//!   the head pin, neck and head and all, and the ball rolling at it has three finger holes that look like a shocked face.
//!   Strike! But for one pin in the corner, until it stamps its foot. (New.)
//! - LV3, HEADSTOCK SWING (fan): baseball, with its own neck for a bat. They duck, they duck again, and the third one is
//!   a home run: the ball sails up with stitches on it and comes down in a leather mitt. (Boxing's swing, played out.)
//! - LOW, SLINGSHOT (giant): it sits down in a slingshot, backs up creaking to the page's edge, and shoots itself.
//!   It tumbles home, and the slingshot falls over; its rubber flies on, comes down round the enemy, and that one has to
//!   swing its hips like with a hula hoop. (Boxing's slingshot, made of the ring's ropes there; the hoop is new.)

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg,
    sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wants, blob, hex,
    mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(games).hit(Hit {
        star: 0.9,
        dust: 0.3,
        ..Hit::FULL
    }),
    lv2: Act::new(bowling).marks(lane_mark).hit(Hit { dust: 0.4, ..Hit::FULL }),
    lv3: Act::new(home_run).marks(diamond).hit(Hit {
        star: 1.15,
        dust: 0.4,
        ..Hit::FULL
    }),
    // (it tumbles home, and its slingshot falls over)
    low: Act::new(slingshot)
        .marks(crater)
        .hit(Hit { star: 1.2, ..Hit::FULL })
        .camera(Wants::Shooter((0.0, 0.6), 2.2), 1.5, 3.0),
    wears: None,
};

/// Purple pearl, maple, wound steel, and its black.
const PEARL: Col = hex(0x9a3cff);
const PEARL_LO: Col = hex(0x52008c);
const PEARL_HI: Col = hex(0xe4c4ff);
const MAPLE: Col = hex(0xe6b06a);
const MAPLE_LO: Col = hex(0x9c662c);
const MAPLE_HI: Col = hex(0xffe4b0);
const STEEL: Col = hex(0xc4c8d6);
const NIGHT: Col = hex(0x22003a);
/// The pond's water: ink, thinned.
const WATER: Col = hex(0x5a3f9e);

// ---- Pick toss: a flat stone on a pond

/// How big its pick is: half its length.
const PICK: f64 = 1.02;

/// A pick's edge, its point to the right: a triangle with round corners and sides a little full, `k` half its length.
fn pick_edge(k: f64) -> Vec<P> {
    const CORNERS: [(P, f64); 3] = [((0.70, 0.0), 0.34), ((-0.36, 0.52), 0.46), ((-0.36, -0.52), 0.46)];
    (0..42)
        .map(|i| {
            let a = PI * 2.0 * f64::from(i) / 42.0;
            let far = |q: &(P, f64)| q.0.0 * cos(a) + q.0.1 * sin(a) + q.1;
            let ((x, y), r) = CORNERS
                .into_iter()
                .max_by(|p, q| far(p).total_cmp(&far(q)))
                .unwrap_or(((0.0, 0.0), 1.0));
            let round = |p: f64, w: f64| k * (0.88 * p + 0.12 * 1.02 * w);
            (round(x + r * cos(a), cos(a)), round(y + r * sin(a), sin(a)))
        })
        .collect()
}

/// The pick on its tool's page, `k` half its length.
fn pick(t: &mut Tool, k: f64) {
    t.slab(&pick_edge(k), PEARL);
    t.slab(&pick_edge(0.80 * k), mix(PEARL, PEARL_HI, 0.20)).flat();
    let vein = |pts: &[P]| -> Vec<P> { pts.iter().map(|p| (p.0 * k, p.1 * k)).collect() };
    // pearl: two soft clouds in it, and the lamp on its shoulder
    t.taper(
        &vein(&[(-0.44, 0.10), (-0.10, 0.22), (0.30, 0.04)]),
        0.15 * k,
        0.05 * k,
        mix(PEARL, PEARL_HI, 0.48),
    )
    .flat();
    t.taper(
        &vein(&[(-0.40, -0.36), (-0.12, -0.30)]),
        0.11 * k,
        0.05 * k,
        mix(PEARL, PEARL_HI, 0.48),
    )
    .flat();
    t.taper(
        &vein(&[(-0.56, 0.12), (-0.50, 0.46), (-0.28, 0.58)]),
        0.055 * k,
        0.045 * k,
        WHITE,
    )
    .flat();
}

/// Where along its way (0 to 1) a shot comes off the page's edge, if it does: at its way's corner.
fn bank(shot: &Shot) -> Option<f64> {
    let mut gone = 0.0;
    for q in shot.line().windows(3) {
        gone += dist(q[0], q[1]);
        if cos(angle(q[0], q[1]) - angle(q[1], q[2])) < 0.95 {
            return Some(gone / shot.len.max(0.1)).filter(|u| (0.1..0.92).contains(u));
        }
    }
    None
}

/// Where along its way (0 to 1) the stone touches the page: once on the page's edge, and its hops get shorter and shorter.
fn hops(shot: &Shot) -> Vec<f64> {
    let after = |c: f64| [c, lerp(c, 1.0, 0.44), lerp(c, 1.0, 0.74), lerp(c, 1.0, 0.91)];
    match bank(shot) {
        Some(c) if c > 0.45 => [vec![0.58 * c], after(c)[..3].to_vec()].concat(),
        Some(c) => after(c).to_vec(),
        None => after(0.32).to_vec(),
    }
}

/// Its shot leaves it when the rules say so: two and a half beats before the hit.
const THROWN: f64 = -2.5;

/// One purple pick, and every time it is something else: a shark's fin, what flicks the enemy into a cup, the tongue of a wheel of fortune.
fn games(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    // it swings its arm: forth, back, far back, and lets go
    let swing = |b: f64| {
        let k = |b0: f64, b1: f64| eio(seg(b, b0, b1));
        let a = lerp(0.9, 2.5, k(-3.95, -3.65));
        let a = lerp(a, 0.6, k(-3.6, -3.25));
        let a = lerp(a, 2.9, k(-3.2, -2.8));
        lerp(a, 0.0, ei(seg(b, -2.75, THROWN)))
    };
    if s.b < THROWN {
        let (start, _) = shot.at(0.0);
        let a = s.way + s.dir() * swing(s.b);
        let far = lerp(1.75, dist(s.me, start).max(1.3), seg(s.b, -2.75, THROWN));
        let mut t = Tool::new(Place::facing(up(polar(s.me, a, far), MID + 0.3), a + 0.5 * s.dir()));
        pick(&mut t, PICK * pop(s.on(-4.0, -3.7)));
        fx.tool(t);
        let lean = s.way + s.dir() * swing(s.b - 0.08);
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), lean + PI, 0.14),
                roll: -16.0 * s.dir() * (swing(s.b) - 1.3) * s.on(-3.8, -3.3),
                ..Pose::REST
            },
        );
    } else {
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), s.way, 0.28 * bump(s.on(THROWN, THROWN + 0.6))),
                roll: 22.0 * s.dir() * bump(s.on(THROWN, THROWN + 0.7)),
                ..Pose::REST
            },
        );
    }
    match s.nth % 3 {
        0 => fin(fx, s, shot),
        1 => cups(fx, s, shot),
        _ => fortune(fx, s, shot),
    }
    // what jumps on to a neighbour is one more of them
    for q in s.shots.iter().skip(1).filter(|q| q.flies() && q.gone > 0.0) {
        let mut t = Tool::new(Place::facing(up(q.head, MID + 1.0), q.way + 22.0 * q.gone));
        pick(&mut t, 0.66 * PICK);
        fx.tool(t);
    }
}

/// The page touched by a flat stone: the staves run out in rings, and a crown of ink stands up. `t` seconds after.
fn plip(fx: &mut Fx, at: P, t: f64, k: f64, seed: u64) {
    if !(0.0..1.3).contains(&t) {
        return;
    }
    fx.ripple(at, 0.4 + 4.4 * t, 0.95, 2.4, 0.30 * k * (1.0 - t / 1.3));
    fx.crown(up(at, 0.3), 0.85 * k, t / 0.42, WATER, seed);
}

/// The pick in the air, skipping over the page: `u` of its way, as it is until the hit.
fn skips(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let hops = hops(shot);
    for (i, u) in hops.iter().enumerate() {
        let (at, _) = shot.at(*u);
        plip(
            fx,
            at,
            s.since(THROWN * (1.0 - u)),
            1.0 - 0.12 * i as f64,
            s.seed + i as u64,
        );
    }
    if s.b < THROWN || s.b >= 0.0 {
        return;
    }
    let u = s.on(THROWN, 0.0);
    let (p, way) = shot.at(u);
    // which hop it is on, and how high
    let (i, from) = (hops.iter().enumerate().rev())
        .find(|q| *q.1 <= u)
        .map_or((0, 0.0), |(i, h)| (i + 1, *h));
    let to = hops.get(i).copied().unwrap_or(1.0);
    let v = seg(u, from, to);
    let top = (0.30 * (to - from) * shot.len).clamp(0.5, 2.6);
    let h = if to >= 1.0 {
        lerp(0.3, MID, eo(v))
    } else {
        0.3 + top * 4.0 * v * (1.0 - v)
    };
    let tail: Vec<(P, f64)> = {
        let pts = shot.tail_at(u, 2.6);
        let n = pts.len().max(2) as f64 - 1.0;
        (pts.iter().enumerate())
            .map(|(i, q)| (*q, 0.05 + 0.30 * i as f64 / n))
            .collect()
    };
    if tail.len() > 1 {
        fx.band(h.max(LOW), tail, PEARL_HI, 0.0, false, 0.55);
    }
    let mut t = Tool::new(Place::facing(up(p, h), way + 8.5 * (s.b - THROWN) * s.dir()));
    pick(&mut t, PICK);
    fx.tool(t);
}

/// Where there is room `far` balls beside `c`: as far as may be from every other ball and the page's edge, and rather
/// below it and to its shooter's side than where the numbers stand. The angle to it.
fn room(s: &Strike, c: P, far: f64) -> f64 {
    let k = 27.0 / s.page.0;
    let free = |a: &f64| -> f64 {
        let p = polar(c, *a, far);
        let near = (s.foes.iter().chain(&s.mates))
            .map(|q| dist(q.at, p))
            .filter(|d| (d - far).abs() > 0.01)
            .fold(9.0, f64::min);
        let edge = (p.0 - 1.5)
            .min(27.0 / k - 1.5 - p.0)
            .min(p.1 - 1.5)
            .min(s.page.1 - 1.5 - p.1);
        near.min(4.2) + 3.0 * edge.min(0.0) + 0.5 * sin(*a) - 0.3 * s.dir() * cos(*a)
    };
    (0..16)
        .map(|i| PI * f64::from(i) / 8.0)
        .max_by(|a, b| free(a).total_cmp(&free(b)))
        .unwrap_or(PI / 2.0)
}

// (1) the fin

const SHARK: Col = hex(0x9fb6f0);
const SHARK_LO: Col = hex(0x6d84cc);
const BELLY: Col = hex(0xf6f7ff);
const GUM: Col = hex(0xff6f8c);
const THROAT: Col = hex(0x9c1236);
const SEA: Col = hex(0x62c2ff);
const SEA_HI: Col = hex(0xb4e8ff);
const SEA_LO: Col = hex(0x2470c8);
/// When the fin has come to the enemy, when what is under it spits it out, and when that goes home, in beats.
const COMES: f64 = -1.5;
const SPITS: f64 = 1.45;
const LEAVES: f64 = 2.1;

/// The pick stands up in the paper and cuts through it like a shark's fin, once round the enemy; it goes under; and then
/// one sees what was under it.
fn fin(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let hit = s.blows.first();
    let c = hit.map_or_else(|| shot.at(1.0).0, |b| b.at);
    let r = if hit.is_some_and(|b| b.shielded) { 1.75 } else { 1.0 };
    let gone = hit.is_none_or(|b| b.popped);
    // it comes up from below, on the shooter's side
    let base = if s.dir() > 0.0 { 0.80 * PI } else { 0.20 * PI };
    // the sea: a puddle under the enemy, that grows as the fin goes round it
    let sea = pop(s.on(-2.0, -1.0)) * (1.0 - ei(s.on(2.6, 3.4)));
    let mid = polar(c, base, 1.15);
    if sea > 0.02 {
        let edge = |k: f64, seed: u64| blob(mid, k * sea, 0.22, s.seed + seed);
        fx.paper()
            .poly(&edge(3.80, 1), SEA_LO, 1.0)
            .poly(&edge(3.56, 1), SEA, 1.0);
        for i in 0..3 {
            let u = (0.55 * s.now + f64::from(i) / 3.0).rem_euclid(1.0);
            fx.paper()
                .ring(mid, 3.0 * u * sea, 0.10 * (1.0 - u) + 0.03, SEA_HI, 0.85 * (1.0 - u));
        }
    }
    // where the fin is, by the beat
    let enters = (0..50)
        .map(|i| f64::from(i) / 50.0)
        .find(|u| dist(shot.at(*u).0, c) < 2.5)
        .unwrap_or(0.8);
    let from = angle(c, shot.at(enters).0);
    let round = {
        let d = -s.dir();
        let left = (d * (base - from)).rem_euclid(TAU);
        d * (left + if left < 2.6 { TAU } else { 0.0 })
    };
    let fin_at = |b: f64| -> P {
        if b < COMES {
            shot.at(enters * eio(seg(b, THROWN, COMES))).0
        } else {
            let u = seg(b, COMES, -0.12);
            polar(c, from + round * u, dist(c, shot.at(enters).0) + 0.12 * bump(u))
        }
    };
    if s.b >= THROWN && s.b < -0.02 {
        let p = fin_at(s.b);
        let way = angle(fin_at(s.b - 0.05), p);
        let up_it = pop(s.on(THROWN + 0.05, THROWN + 0.4)) * (1.0 - ei(s.on(-0.22, -0.02)));
        // its wake: two long white lines that part behind it
        for side in [-1.0, 1.0] {
            let wake: Vec<P> = (0..14)
                .map(|i| s.b - 0.055 * f64::from(i))
                .filter(|b| *b > THROWN)
                .enumerate()
                .map(|(i, b)| {
                    let q = fin_at(b);
                    off(q, angle(fin_at(b - 0.05), q), 0.0, side * (0.12 + 0.085 * i as f64))
                })
                .collect();
            if wake.len() > 2 {
                fx.paper()
                    .stroke(&wake, 0.42, 0.10, SEA_LO, 0.95)
                    .stroke(&wake, 0.24, 0.02, WHITE, 1.0);
            }
        }
        fx.ripple(p, 0.6, 1.1, 1.6, 0.28 * up_it);
        // the pick, upright, leaning back as it runs; what of it is under the paper is not seen
        let lean = -0.38 * cos(way).clamp(-1.0, 1.0);
        let cut = |k: f64| -> Vec<P> {
            pick_edge(k)
                .iter()
                .map(|q| {
                    let a = PI / 2.0 - lean;
                    let (x, y) = (q.0 * cos(a) - q.1 * sin(a), q.0 * sin(a) + q.1 * cos(a));
                    (x, (y + 0.42 - 1.7 * (1.0 - up_it)).max(0.0))
                })
                .collect()
        };
        let mut t = Tool::new(Place::facing(up(p, MID + 0.4), 0.0));
        t.slab(&cut(1.28), PEARL);
        t.slab(&cut(1.02), mix(PEARL, PEARL_HI, 0.30)).flat();
        t.oval((0.0, 0.0), 1.05 * up_it.max(0.05), 0.20, WHITE).flat();
        fx.tool(t);
    }
    // it has seen it, and trembles
    if let Some(b) = hit.filter(|_| s.b < 0.0) {
        let k = s.on(COMES, -0.4);
        fx.pose(
            b.ball,
            Pose {
                off: (0.07 * k * sin(s.t * 70.0), 0.0),
                size: 1.0 - 0.07 * k,
                ..Pose::REST
            },
        );
    }
    if s.b < -0.16 || s.b > 3.0 {
        return;
    }
    // the shark: up in one go, worries it from side to side, spits it out, and goes home
    let rises = ei(s.on(-0.16, 0.0));
    let sinks = ei(s.on(LEAVES, LEAVES + 0.55));
    let deep = 3.2 * (1.0 - rises) + 2.3 * sinks;
    let shake = if gone {
        0.0
    } else {
        0.13 * sin(PI * 4.0 * s.b.max(0.0)) * (1.0 - s.on(1.1, 1.4))
    };
    let grip = if gone {
        // nothing left of it: it chews, and swallows
        lerp(0.55, 0.10, eo(s.on(0.2, 0.5)))
            + 0.16 * bump((2.0 * s.b).fract()) * s.on(0.4, 0.5) * (1.0 - s.on(1.7, 1.8))
    } else {
        let bites = 0.52 - 0.05 * bump((2.0 * s.b.max(0.0)).fract()) * (1.0 - s.on(1.2, 1.4));
        lerp(bites, 0.80, bump(s.on(SPITS - 0.1, SPITS + 0.65)))
    };
    let d = r + 0.72;
    let way = base + PI + shake;
    let hinge = polar(c, base, d + deep);
    let k = 1.0 - 0.88 * sinks;
    let yuck = if gone { 0.0 } else { s.on(SPITS, SPITS + 0.1) };
    shark(fx, hinge, way, k, grip + 0.25 * (1.0 - rises), yuck);
    // the water it stands in, before it: a wave with a white crest
    let foot = polar(c, base, d + 2.7);
    let wet = rises * (1.0 - ei(s.on(2.5, 3.0)));
    if wet > 0.05 {
        let swell = |r: f64, up_it: f64| -> Vec<P> {
            (0..=26)
                .map(|i| {
                    let a = TAU * f64::from(i) / 26.0;
                    let crest = if sin(a) > 0.0 {
                        0.20 * sin(5.0 * a + s.t * 6.0) + up_it
                    } else {
                        0.0
                    };
                    ((1.95 * r + crest) * cos(a), (0.95 * r + crest) * sin(a) - 0.25)
                })
                .collect()
        };
        let mut t = Tool::new(Place::facing(up(foot, MID + 0.9), 0.0).scaled(wet, wet));
        t.slab(&swell(1.0, 0.16), BELLY).flat();
        t.slab(&swell(0.90, 0.0), SEA).flat();
        t.slab(&swell(0.55, -0.1), mix(SEA, SEA_LO, 0.35)).flat();
        fx.tool(t);
    }
    fx.crown(up(foot, MID), 1.6, s.since(-0.1) / 0.5, SEA_HI, s.seed + 5);
    fx.crown(up(foot, MID), 1.2, s.since(LEAVES + 0.35) / 0.5, SEA_HI, s.seed + 6);
    // the enemy between its teeth
    if let Some(b) = hit.filter(|b| !b.popped && b.landed()) {
        let held = polar(hinge, way, d);
        let out = s.on(SPITS, SPITS + 0.6);
        let k = 1.0 - eo(out);
        fx.pose(
            b.ball,
            Pose {
                off: ((held.0 - c.0) * k, (held.1 - c.1) * k),
                lift: 2.6 * bump(out),
                roll: 57.0 * shake + 360.0 * eo(out),
                squash: 0.12 * bump(s.on(SPITS + 0.55, SPITS + 0.9)),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        fx.splash(
            up(held, MID),
            Some(base + PI),
            s.since(SPITS),
            0.6,
            9,
            7.0,
            SEA_HI,
            s.seed + 9,
        );
    }
}

/// A closed shape with an ink line of its own round it.
fn inked(t: &mut Tool, pts: &[P], col: Col) {
    let closed: Vec<P> = pts.iter().chain(pts.first()).copied().collect();
    t.taper(&closed, 0.075, 0.075, INK).flat();
    t.slab(pts, col);
}

/// The shark's head, `k` its size: the hinge of its jaws at `at`, looking along `way`; `gape` half the angle they are
/// apart, and how much it dislikes the taste.
fn shark(fx: &mut Fx, at: P, way: f64, k: f64, gape: f64, yuck: f64) {
    let turned = |pts: &[P], a: f64| -> Vec<P> {
        pts.iter()
            .map(|p| (p.0 * cos(a) - p.1 * sin(a), p.0 * sin(a) + p.1 * cos(a)))
            .collect()
    };
    // under the ball: its back with the pick for a fin, its belly, its throat and tongue
    let mut t = Tool::new(Place::along(up(at, LOW), way).scaled(k, k));
    let back = 1.92;
    let on_back: Vec<P> = pick_edge(1.25)
        .iter()
        .map(|p| {
            let a = back;
            (-1.75 + p.0 * cos(a) - p.1 * sin(a), 1.75 + p.0 * sin(a) + p.1 * cos(a))
        })
        .collect();
    inked(&mut t, &on_back, PEARL);
    let trunk = smooth(
        &[
            (0.5, 1.25),
            (-0.6, 1.72),
            (-1.9, 1.62),
            (-3.2, 1.05),
            (-4.0, 0.2),
            (-3.6, -0.9),
            (-2.2, -1.45),
            (-0.8, -1.45),
            (0.4, -0.95),
        ],
        5,
    );
    inked(&mut t, &trunk, SHARK);
    let belly = smooth(
        &[
            (0.4, -0.95),
            (-0.8, -1.45),
            (-2.2, -1.45),
            (-3.4, -1.0),
            (-3.2, -0.62),
            (-1.6, -0.55),
            (0.0, -0.2),
        ],
        5,
    );
    t.slab(&belly, BELLY).flat();
    for i in 0..3 {
        let x = -0.95 - 0.36 * f64::from(i);
        t.taper(
            &[(x + 0.10, 0.62), (x - 0.06, 0.22), (x + 0.04, -0.20)],
            0.055,
            0.045,
            INK,
        )
        .flat();
    }
    let maw = [
        vec![(-0.45, 0.0)],
        turned(&[(0.4, 0.1), (2.2, 0.1)], gape),
        turned(&[(1.9, -0.1), (0.4, -0.1)], -gape),
    ]
    .concat();
    inked(&mut t, &maw, THROAT);
    let lick = smooth(
        &[(-0.1, -0.05), (0.7, -0.16), (1.4 + 0.9 * yuck, -0.42 - 0.35 * yuck)],
        6,
    );
    t.taper(&lick, 0.26, 0.34, GUM);
    fx.tool(t);
    // over the ball: two jaws, their teeth in it
    let mut t = Tool::new(Place::along(up(at, MID + 0.8), way).scaled(k, k));
    let lower = smooth(
        &[
            (-0.35, 0.02),
            (0.7, 0.02),
            (1.75, 0.04),
            (2.12, -0.16),
            (1.85, -0.52),
            (1.0, -0.92),
            (0.0, -1.18),
            (-0.75, -0.9),
            (-0.7, -0.3),
            (-0.35, 0.02),
        ],
        5,
    );
    for i in 0..4 {
        let x = 0.62 + 0.40 * f64::from(i);
        inked(
            &mut t,
            &turned(&[(x - 0.20, -0.08), (x + 0.02, 0.40), (x + 0.20, -0.08)], -gape),
            WHITE,
        );
    }
    inked(&mut t, &turned(&lower, -gape), BELLY);
    t.taper(&turned(&[(0.3, -0.04), (1.8, -0.04)], -gape), 0.07, 0.07, GUM)
        .flat();
    for i in 0..5 {
        let x = 0.62 + 0.42 * f64::from(i);
        inked(
            &mut t,
            &turned(&[(x - 0.21, 0.08), (x + 0.02, -0.46), (x + 0.21, 0.08)], gape),
            WHITE,
        );
    }
    let upper = smooth(
        &[
            (-0.35, -0.02),
            (0.8, -0.02),
            (2.2, 0.0),
            (2.72, 0.24),
            (2.60, 0.62),
            (1.95, 0.98),
            (1.0, 1.32),
            (0.0, 1.55),
            (-0.85, 1.40),
            (-0.95, 0.6),
            (-0.35, -0.02),
        ],
        5,
    );
    inked(&mut t, &turned(&upper, gape), SHARK);
    t.taper(&turned(&[(0.4, 0.09), (2.3, 0.10)], gape), 0.08, 0.08, GUM)
        .flat();
    t.taper(
        &turned(&[(0.1, 1.30), (1.1, 1.05), (2.0, 0.72)], gape),
        0.10,
        0.06,
        mix(SHARK, WHITE, 0.55),
    )
    .flat();
    let eye = turned(&[(0.72, 0.68)], gape)[0];
    if yuck > 0.5 {
        // squeezed shut: that was glass
        for y in [0.24, -0.24] {
            t.taper(&[(eye.0 - 0.26, eye.1 + y), (eye.0 + 0.24, eye.1)], 0.08, 0.08, INK)
                .flat();
        }
    } else {
        t.dot(eye, 0.42 * k, INK).flat();
        t.dot(eye, 0.34 * k, WHITE).flat();
        t.dot((eye.0 + 0.10, eye.1 - 0.06), 0.16 * k, INK).flat();
        t.taper(&turned(&[(0.28, 1.12), (1.18, 0.80)], gape), 0.10, 0.10, INK)
            .flat();
    }
    t.dot(turned(&[(2.28, 0.42)], gape)[0], 0.07, SHARK_LO).flat();
    fx.tool(t);
}

// (2) the cups

const CUP: Col = hex(0xe8323c);
const CUP_LO: Col = hex(0xa51a2e);
const CUP_HI: Col = hex(0xff827a);
const LIP: Col = hex(0xfff6e4);
const ALE: Col = hex(0xffb42c);
/// How far the first cup is from the enemy, and how far apart they stand, across and down the page.
const THROW: f64 = 3.2;
const CUPS: P = (2.10, 1.30);
/// When the enemy bounces on the page, when it is in the cup, and when it comes out again, in beats.
const TOCKS: f64 = 0.45;
const PLOPS: f64 = 1.0;
const COMES_OUT: f64 = 2.5;

/// A red cup of ale, the middle of its mouth at `at`, `k` its size, leaning by `lean`: its mouth lies at the height `back`,
/// its front at `front`, so that somebody can sit in it.
fn cup(fx: &mut Fx, at: P, k: f64, lean: f64, (back, front): P) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, back), lean).scaled(k, k));
    t.oval((0.0, 0.0), 1.06, 0.44, LIP)
        .oval((0.0, 0.0), 0.91, 0.33, hex(0xd8bf98))
        .flat()
        .oval((0.0, -0.05), 0.86, 0.27, ALE)
        .flat()
        .oval((-0.24, -0.02), 0.36, 0.11, WHITE)
        .flat()
        .oval((0.32, -0.10), 0.22, 0.08, WHITE)
        .flat();
    fx.tool(t);
    let edge: Vec<P> = (0..=12)
        .map(|i| {
            let a = PI + PI * f64::from(i) / 12.0;
            (cos(a), 0.40 * sin(a))
        })
        .collect();
    let mut body = edge.clone();
    body.extend([(0.76, -1.80), (0.60, -1.94), (-0.60, -1.94), (-0.76, -1.80)]);
    let mut t = Tool::new(Place::facing(up(at, front), lean).scaled(k, k));
    t.slab(&body, CUP);
    t.slab(
        &[(-0.84, -0.40), (-0.56, -0.50), (-0.48, -1.74), (-0.66, -1.70)],
        CUP_HI,
    )
    .flat();
    t.slab(&[(0.50, -0.54), (0.90, -0.36), (0.72, -1.74), (0.44, -1.82)], CUP_LO)
        .flat();
    for y in [-1.05, -1.32] {
        t.rod((-0.78, y), (0.78, y), 0.04, CUP_LO).flat();
    }
    t.taper(&edge, 0.12 * k, 0.12 * k, LIP);
    fx.tool(t);
}

/// Six red cups have set themselves up in a triangle beside the enemy. The pick flicks it: once on the page, tock, and
/// plop, into the first; there it sits, with froth on its head.
fn cups(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let hit = s.blows.first();
    let c = hit.map_or_else(|| shot.at(1.0).0, |b| b.at);
    let to = room(s, c, THROW);
    let mouth = polar(c, to, THROW);
    // the others stand behind the first, as the enemy sees it: up the page or down it
    let v = if sin(to) > 0.3 { 1.0 } else { -1.0 };
    let set = |i: usize| {
        let b0 = -3.6 + 0.14 * i as f64;
        pop(s.on(b0, b0 + 0.35)) * (1.0 - ei(s.on(3.2, 3.7)))
    };
    let shiver = |i: usize| {
        0.05 * ring(s.since(PLOPS + 0.05 * i as f64), 6.0, 0.4) * if i.is_multiple_of(2) { 1.0 } else { -1.0 }
    };
    let mut rest: Vec<(usize, P)> = [(-0.5, 1.0), (0.5, 1.0), (-1.0, 2.0), (0.0, 2.0), (1.0, 2.0)]
        .into_iter()
        .enumerate()
        .map(|(i, (x, y))| (i + 1, (mouth.0 + CUPS.0 * x, mouth.1 + v * CUPS.1 * y)))
        .collect();
    rest.sort_by(|a, b| a.1.1.total_cmp(&b.1.1));
    if v < 0.0 {
        for (i, at) in &rest {
            cup(fx, *at, set(*i), shiver(*i), (LOW, LOW + 0.05));
        }
    }
    cup(
        fx,
        mouth,
        set(0),
        0.18 * ring(s.since(PLOPS), 3.2, 0.7),
        (LOW + 0.1, MID + 0.3),
    );
    if v > 0.0 {
        for (i, at) in &rest {
            cup(fx, *at, set(*i), shiver(*i), (MID + 0.35, MID + 0.4));
        }
    }
    skips(fx, s, shot);
    // whoever goes into the cup: the enemy, or the pick itself if that is gone. Where it is, and how high
    let sits: P = (mouth.0, mouth.1 - 0.42);
    let flies = |b: f64| -> (P, f64) {
        let q = along(c, mouth, 0.46);
        let (p, high) = if b < TOCKS {
            let u = seg(b, 0.0, TOCKS);
            (along(c, q, u), 2.0 * bump(u))
        } else {
            let u = seg(b, TOCKS, PLOPS);
            (along(q, sits, u), 4.4 * bump(u))
        };
        ((p.0, p.1 - 0.6 * high), high)
    };
    if let Some(b) = hit.filter(|b| b.landed() && !b.popped) {
        let back = s.on(COMES_OUT, COMES_OUT + 0.6);
        let (p, high) = if s.b < PLOPS {
            flies(s.b)
        } else {
            let bobs = 0.35 * ring(s.since(PLOPS), 2.6, 0.6) + 0.06 * sin(TAU * 0.5 * s.b);
            let p = along((sits.0, sits.1 + bobs), c, eio(back));
            ((p.0, p.1 - 1.6 * bump(back)), 3.0 * bump(back))
        };
        let inside = s.on(PLOPS - 0.12, PLOPS) * (1.0 - s.on(COMES_OUT + 0.1, COMES_OUT + 0.4));
        let flat =
            fade(s.since(TOCKS), 0.10) * s.on(TOCKS - 0.01, TOCKS) + bump(s.on(COMES_OUT + 0.55, COMES_OUT + 0.9));
        fx.pose(
            b.ball,
            Pose {
                off: (p.0 - c.0, p.1 - c.1),
                size: 1.0 - 0.20 * inside,
                lift: high,
                roll: if s.b < PLOPS {
                    720.0 * s.on(0.0, PLOPS) * s.dir()
                } else {
                    9.0 * ring(s.since(PLOPS), 2.6, 0.7)
                },
                squash: -0.18 * flat,
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        // froth on its head, till it is home again
        let froth = pop(s.on(PLOPS + 0.08, PLOPS + 0.35)) * (1.0 - ei(s.on(COMES_OUT + 0.5, COMES_OUT + 0.9)));
        if froth > 0.05 {
            let mut t = Tool::new(Place::facing(up((p.0, p.1 - 0.62), MID + 0.2 + high), 0.0).scaled(froth, froth));
            for (x, y, r) in [
                (-0.52, -0.04, 0.27),
                (0.54, -0.02, 0.25),
                (-0.20, 0.16, 0.34),
                (0.24, 0.18, 0.32),
                (0.02, 0.44, 0.24),
            ] {
                t.dot((x, y), r * froth, WHITE);
            }
            fx.tool(t);
        }
    }
    let bounce = along(c, mouth, 0.46);
    fx.dust(
        (bounce.0, bounce.1 + 0.7),
        1.0,
        seg(s.since(TOCKS), 0.0, 0.4),
        s.seed + 14,
    );
    // the pick bounces off it, and lies there
    if s.b >= 0.0 {
        let gone = hit.is_none_or(|b| b.popped);
        let (p, way) = shot.at(1.0);
        let (at, h, roll, k) = if gone {
            let (p, high) = flies(s.b);
            (
                p,
                0.5 + high,
                14.0 * eo(s.on(0.0, PLOPS)),
                1.0 - s.on(PLOPS - 0.02, PLOPS + 0.08),
            )
        } else {
            let u = s.on(0.0, 0.8);
            // (not among the cups)
            let away = [0.5, -0.5, 1.4, -1.4].map(|x| way + PI + x * s.dir());
            let back = away.into_iter().find(|a| cos(a - to) < 0.2).unwrap_or(away[0]);
            (
                polar(p, back, 1.0 + 1.6 * eo(u)),
                0.3 + 2.4 * bump(u),
                9.0 * eo(u),
                1.0 - ei(s.on(2.6, 3.2)),
            )
        };
        if k > 0.02 {
            let mut t = Tool::new(Place::facing(up(at, h), way + roll).scaled(k, k));
            pick(&mut t, PICK);
            fx.tool(t);
        }
    }
    // plop: ale and froth
    let top = up((mouth.0, mouth.1 - 0.2), MID + 0.6);
    fx.splash(top, None, s.since(PLOPS), 0.8, 14, 9.0, ALE, s.seed + 3);
    fx.splash(top, None, s.since(PLOPS + 0.04), 0.6, 9, 7.0, WHITE, s.seed + 4);
    fx.shock((mouth.0, mouth.1 + 0.2), 2.4, seg(s.since(PLOPS), 0.0, 0.32), LIP);
}

// (3) the wheel of fortune

const WEDGES: [Col; 8] = [
    hex(0xf0343e),
    hex(0xfff6dc),
    hex(0x2f8df0),
    hex(0xffcf2e),
    hex(0xf0343e),
    hex(0xfff6dc),
    hex(0x38b85c),
    hex(0xffcf2e),
];
/// How big it is, how many turns it makes, and when it stops, in beats.
const WHEEL: f64 = 2.95;
const TURNS: f64 = 1.55;
const STOPS: f64 = 2.5;

/// A wheel of fortune rolls in behind the enemy, who is its hub; the pick gives it a push and is then the tongue that
/// clicks over its pegs: fast, slower, one more, stop.
fn fortune(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let hit = s.blows.first();
    let c = hit.map_or_else(|| shot.at(1.0).0, |b| b.at);
    let comes = s.on(-3.4, -2.4);
    let goes = ei(s.on(3.2, 3.75));
    let d = s.dir();
    // (turned by, in turns: it rolls in, and is let go at the hit)
    let turned = |b: f64| -> f64 {
        let u = seg(b, 0.0, STOPS);
        d * (0.6 * eo(seg(b, -3.4, -2.4)) + TURNS * (1.0 - (1.0 - u) * (1.0 - u)))
    };
    let phi = TAU * turned(s.b) + 0.03 * ring(s.since(STOPS), 4.0, 0.5);
    let r = WHEEL * pop(comes) * (1.0 - goes);
    if r > 0.05 {
        let mut t = Tool::new(Place::facing(up(c, LOW), phi).scaled(r, r));
        t.oval((0.0, 0.0), 1.10, 1.10, hex(0xf2b632));
        t.oval((0.0, 0.0), 0.975, 0.975, INK).flat();
        for (i, col) in WEDGES.iter().enumerate() {
            let a0 = TAU * i as f64 / 8.0;
            let rim = (0..=5).map(|j| polar((0.0, 0.0), a0 + TAU * f64::from(j) / 40.0, 0.95));
            let pts: Vec<P> = std::iter::once((0.0, 0.0)).chain(rim).collect();
            t.slab(&pts, *col).flat();
        }
        for i in 0..8 {
            let a = TAU * f64::from(i) / 8.0;
            t.taper(&[(0.0, 0.0), polar((0.0, 0.0), a, 0.95)], 0.06, 0.06, INK)
                .flat();
            t.dot(polar((0.0, 0.0), a, 1.03), 0.21, INK).flat();
            t.dot(polar((0.0, 0.0), a, 1.03), 0.14, WHITE).flat();
        }
        t.oval((0.0, 0.0), 0.44, 0.44, INK).flat();
        t.oval((0.0, 0.0), 0.41, 0.41, hex(0xf2b632));
        fx.tool(t);
    }
    // the enemy goes round with it, and goes on a while
    if let Some(b) = hit.filter(|b| b.landed() && !b.popped) {
        let dizzy = s.on(STOPS, STOPS + 0.2) * (1.0 - s.on(3.3, 3.8));
        fx.pose(
            b.ball,
            Pose {
                roll: 360.0 * (turned(s.b) - turned(0.0)) * 2.0 + 14.0 * dizzy * sin(s.t * 13.0),
                off: polar((0.0, 0.0), s.t * 9.0, 0.16 * dizzy),
                ..Pose::REST
            },
        );
    }
    if s.b < THROWN {
        return;
    }
    if s.b < 0.0 {
        skips(fx, s, shot);
        return;
    }
    // the tongue: it springs from the ball's rim to the wheel's, and every peg bends it
    let (p, way) = shot.at(1.0);
    let seat = if d > 0.0 { -0.80 * PI } else { -0.20 * PI };
    let hangs = pop(s.on(0.05, 0.4));
    let out = polar(c, seat, WHEEL + 1.15);
    let start = polar(p, way + PI, 0.7);
    let at = along(start, out, hangs);
    let clicks = 8.0 * (turned(s.b).abs() - (seat + PI) / TAU);
    let near = clicks.rem_euclid(1.0);
    let spins = s.b < STOPS;
    let bend = if spins {
        0.62 * near * near
    } else {
        0.5 * ring(s.since(STOPS), 7.0, 0.5)
    };
    let k = 1.0 - goes;
    if k > 0.02 {
        let look = way + (seat + PI - way) * hangs;
        let mut t = Tool::new(Place::facing(up(at, MID + 1.0), look + d * bend * hangs).scaled(k, k));
        pick(&mut t, 1.12 * PICK);
        fx.tool(t);
        if spins && near < 0.35 && s.b > 0.3 {
            let tick = polar(c, seat, WHEEL + 0.1);
            for i in 0..3 {
                let a = seat + 0.55 * f64::from(i - 1);
                fx.band(
                    MID + 1.2,
                    vec![(polar(tick, a, 0.3 + near), 0.03), (polar(tick, a, 0.75 + near), 0.07)],
                    WHITE,
                    0.9,
                    true,
                    1.0,
                );
            }
        }
    }
    // it has won something: a shower of paper
    for (i, col) in [WEDGES[0], WEDGES[2], WEDGES[3], WEDGES[6]].into_iter().enumerate() {
        fx.scraps(
            up(c, MID + 2.0),
            s.since(STOPS + 0.1),
            0.9,
            9,
            7.5,
            col,
            s.seed + 20 + i as u64,
        );
    }
}

// ---- FRET SLIDE: the bowling lane

/// Half the lane's width, how long one plank is, and how high it lies.
const LANE: f64 = 1.78;
const PLANK: f64 = 2.7;
const FLOOR: f64 = 0.12;
/// How big its bowling ball is, and when it lets go of it, in beats.
const BOWL: f64 = 1.32;
const LETS_GO: f64 = -1.5;
/// How much faster it rolls on once it has struck.
const STRIKES: f64 = 2.2;
/// How tall a pin is, and which one is left standing.
const PIN: f64 = 1.72;
const STUBBORN: usize = 8;
/// When the last pin falls.
const STAMPS: f64 = 2.35;

/// The lane's length from the shooter to its far end, and how far along it the head pin stands.
fn lane(s: &Strike) -> (f64, f64) {
    let to = dist(s.me, s.to);
    let far = s.shots.first().map_or(to + 5.0, |q| dist(s.me, q.end()));
    (far.max(to + 1.0), to)
}

/// The pins' feet, the farthest up the page first: three rows behind the ball at `to`.
fn pins(s: &Strike) -> Vec<(usize, P)> {
    // (a pin is tall: where the lane runs down the page the rows stand farther off, or their heads would hide the ball)
    let first = 1.62 + 1.25 * sin(s.way).max(0.0);
    let mut all: Vec<(usize, P)> = (0..3usize)
        .flat_map(|row| (0..row + 2).map(move |j| (row, j)))
        .enumerate()
        .map(|(i, (row, j))| {
            let across = (j as f64 - 0.5 * (row as f64 + 1.0)) * 0.92;
            (i, off(s.to, s.way, first + 0.88 * row as f64, across))
        })
        .collect();
    all.sort_by(|a, b| a.1.1.total_cmp(&b.1.1));
    all
}

/// One pin about its own middle: white, two purple stripes round its neck.
fn pin(t: &mut Tool, k: f64) {
    let side = [
        (0.17, 0.0),
        (0.25, 0.16),
        (0.32, 0.50),
        (0.28, 0.82),
        (0.15, 1.10),
        (0.12, 1.22),
        (0.17, 1.42),
        (0.16, 1.58),
        (0.07, 1.71),
    ];
    let at = |p: &(f64, f64), d: f64| (d * p.0 * k, (p.1 - 0.5 * PIN) * k);
    let mut pts: Vec<P> = side.iter().map(|p| at(p, 1.0)).collect();
    pts.extend(side.iter().rev().map(|p| at(p, -1.0)));
    t.slab(&smooth(&pts, 2), hex(0xfffaf0));
    for y in [1.08, 1.24] {
        t.bar(
            -0.145 * k,
            (y - 0.5 * PIN) * k,
            0.145 * k,
            (y + 0.08 - 0.5 * PIN) * k,
            PEARL,
        )
        .flat();
    }
    t.taper(
        &[(-0.17 * k, (0.34 - 0.5 * PIN) * k), (-0.18 * k, (0.70 - 0.5 * PIN) * k)],
        0.035 * k,
        0.035 * k,
        WHITE,
    )
    .flat();
}

/// What makes the enemy at `c` the head pin: the neck and the head of a big one, set down on it with the others, its glass
/// for a belly. The ball knocks it off, and it lies there; a dome (`holds`) keeps it on.
fn kingpin(fx: &mut Fx, s: &Strike, c: P, holds: bool) {
    /// When it sits, how far over the ball's middle its own is, and how long it flies, seconds.
    const SITS: f64 = -2.10;
    const OVER: f64 = 1.55;
    const FLIES: f64 = 0.62;
    let set = s.on(SITS - 0.32, SITS);
    let k = 1.0 - ei(s.on(3.0, 3.5));
    if set <= 0.0 || k < 0.05 {
        return;
    }
    let down = if cos(s.way) >= 0.0 { 1.0 } else { -1.0 };
    let from = (c.0, c.1 - OVER);
    let (at, h, roll) = if s.age < 0.0 || holds {
        let rattles = 0.10 * ring(s.since(SITS), 5.0, 0.5) + 0.22 * ring(s.age, 4.0, 0.5);
        (from, lerp(MID + 4.5, MID + 0.3, ei(set)), rattles)
    } else {
        let u = seg(s.age, 0.0, FLIES);
        let lands = off(c, s.way, 1.0, 2.75 * down);
        let rocks = 0.30 * ring(s.age - FLIES, 2.6, 0.7);
        (
            along(from, lands, u),
            if u < 1.0 { MID + 0.3 + 4.0 * bump(u) } else { LOW - 0.1 },
            down * (4.5 * PI * eo(u) - 0.10 * PI) + rocks,
        )
    };
    let side = [
        (0.66, -0.80),
        (0.52, -0.48),
        (0.36, -0.12),
        (0.33, 0.12),
        (0.45, 0.45),
        (0.46, 0.74),
        (0.34, 0.98),
        (0.12, 1.10),
    ];
    let mut pts: Vec<P> = side.to_vec();
    pts.extend(side.iter().rev().map(|p| (-p.0, p.1)));
    let mut t = Tool::new(Place::facing(up(at, h), roll).scaled(k, k));
    t.slab(&smooth(&pts, 2), hex(0xfffaf0));
    for y in [-0.10, 0.10] {
        t.bar(-0.34, y, 0.34, y + 0.12, PEARL).flat();
    }
    t.oval((-0.20, 0.66), 0.08, 0.18, WHITE).flat();
    fx.tool(t);
    thud(fx, (at.0, at.1 + 0.3), 0.9, s.age - FLIES, s.seed + 11);
}

fn bowling(fx: &mut Fx, s: &Strike) {
    let (long, to) = lane(s);
    lay(fx, s, long);
    let hit = s
        .blows
        .iter()
        .min_by(|a, b| dist(a.at, s.to).total_cmp(&dist(b.at, s.to)));
    let struck = hit.filter(|b| dist(b.at, s.to) < 1.0);
    // how far its ball is: it swings it forth and back, and lets it roll
    let speed = (to - 1.0 - BOWL - 0.9) / (s.beat * -LETS_GO);
    let (d, side) = if s.b < LETS_GO {
        let d = lerp(0.0, 1.5, eio(s.on(-3.3, -2.75)));
        let d = lerp(d, -2.4, eio(s.on(-2.7, -2.0)));
        (lerp(d, 0.9, ei(s.on(-1.95, LETS_GO))), 1.0 - ei(s.on(-1.85, LETS_GO)))
    } else if s.b < 0.0 {
        (lerp(0.9, to - 1.0 - BOWL, s.on(LETS_GO, 0.0)), 0.0)
    } else if s.shots.first().is_some_and(|q| q.on == On::Dome) {
        // the dome stops it: it bumps back, and stands
        (to - 1.0 - BOWL - 1.6 * eo(s.age / 0.7), 0.0)
    } else {
        (to - 1.0 - BOWL + STRIKES * speed * s.age, 0.0)
    };
    let at = off(s.me, s.way, d, 1.95 * side * s.dir());
    let size = pop(s.on(-3.8, -3.4));
    if s.b < LETS_GO {
        fx.pose(
            s.who,
            Pose {
                off: off((0.0, 0.0), s.way, -0.10 * d, -0.12 * s.dir() * size),
                roll: -8.0 * d * s.dir(),
                ..Pose::REST
            },
        );
    } else if s.b > STAMPS - 0.45 && struck.is_some() && s.b < STAMPS + 0.4 {
        // one is left, it waits, and stamps its foot
        fx.pose(
            s.who,
            Pose {
                lift: 1.6 * bump(s.on(STAMPS - 0.4, STAMPS - 0.05)),
                size: 1.0 - 0.10 * bump(s.on(STAMPS - 0.05, STAMPS + 0.15)),
                ..Pose::REST
            },
        );
    }
    if struck.is_some() {
        thud(fx, s.me, 1.7, s.since(STAMPS - 0.06), s.seed + 5);
    }
    for (i, foot) in pins(s) {
        let away = (foot.0 - s.to.0) * cos(s.way) + (foot.1 - s.to.1) * sin(s.way);
        let t = s.age - (away + 0.7) / (speed * STRIKES);
        one_pin(fx, s, i, foot, struck.is_some(), t);
    }
    if let Some(b) = struck {
        kingpin(fx, s, b.at, b.shielded);
    }
    if size > 0.0 {
        let gone = d > long + 7.0;
        if !gone {
            let faded = 1.0 - s.on(2.6, 3.0);
            bowl(fx, at, s.way, d / BOWL - 0.55, BOWL * size.min(1.15) * faded);
        }
    }
    if (LETS_GO..0.0).contains(&s.b) || (s.b >= 0.0 && s.age < 0.5 && d < long + 5.0) {
        // it rumbles over the frets
        for i in 0..5u64 {
            let u = (s.t * 4.0 + 0.2 * i as f64).rem_euclid(1.0);
            let c = off(at, s.way, -0.9 - 1.8 * u, 1.1 * rnd2(s.seed, 30 + i));
            fx.puff(up(c, 0.4), 0.34, hex(0xe8d8c0), 0.15 + 0.7 * u, s.seed + i);
        }
    }
    // whoever is on the lane is bowled over: up, round, and down again
    for b in s.blows.iter().filter(|b| b.landed() && !b.popped) {
        let u = seg(b.age, 0.0, 0.62);
        fx.pose(
            b.ball,
            Pose {
                lift: 3.0 * bump(u) + 0.6 * bump(seg(b.age, 0.62, 0.84)),
                roll: 720.0 * eo(u) * s.dir(),
                ..Pose::REST
            },
        );
    }
}

/// The plank `i` of the lane on its own page (along it, across it), `half` its half length: its parts and their colours,
/// the undermost first.
fn plank(i: usize, half: f64) -> Vec<(Vec<P>, Col)> {
    let bar = |x0: f64, y0: f64, x1: f64, y1: f64| vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let dot = |c: P, r: f64| -> Vec<P> { (0..14).map(|j| polar(c, PI * f64::from(j) / 7.0, r)).collect() };
    let mut all = vec![
        (bar(-half, -LANE - 0.30, half, LANE + 0.30), hex(0x4a2a66)),
        (bar(-half, -LANE, half, LANE), MAPLE),
    ];
    for y in [-0.6, 0.0, 0.6_f64] {
        all.push((
            bar(-half, (y - 0.3) * LANE, half, (y + 0.3) * LANE),
            mix(MAPLE, MAPLE_HI, 0.55 - 0.25 * y.abs()),
        ));
    }
    for y in [-0.9, -0.3, 0.3, 0.9] {
        all.push((bar(-half, LANE * y - 0.025, half, LANE * y + 0.025), MAPLE_LO));
    }
    // a fret, and the dots of a bass: the twelfth has two
    all.push((bar(half - 0.16, -LANE, half, LANE), STEEL));
    all.push((bar(half - 0.16, -LANE, half - 0.11, LANE), WHITE));
    for y in dots(i) {
        all.push((dot((-0.1, *y), 0.24), NIGHT));
    }
    // its four strings
    for (j, y) in [-1.32, -0.44, 0.44, 1.32].into_iter().enumerate() {
        let w = 0.028 + 0.012 * j as f64;
        all.push((bar(-half, y - w, half, y + w), mix(STEEL, INK, 0.30)));
    }
    all
}

/// The dots of the plank `i`, how far each is across from its middle.
fn dots(i: usize) -> &'static [f64] {
    match i {
        0 => &[],
        _ if i.is_multiple_of(4) => &[-0.85, 0.85],
        _ => &[0.0],
    }
}

/// The lane slams down plank by plank, from the shooter to the page's edge. A plank that lies is painted on the paper: the
/// balls' mats, which show their HP, lie on it.
fn lay(fx: &mut Fx, s: &Strike, long: f64) {
    let n = (long / PLANK).ceil().max(3.0);
    let each = long / n;
    let there = 1.0 - s.on(3.8, 4.4);
    for i in 0..n as usize {
        // (in three lots, on three eighths, each lot a rattle)
        let lot = (3.0 * i as f64 / n).floor();
        let b0 = -3.72 + 0.5 * lot + 0.07 * (i as f64 - (lot * n / 3.0).ceil());
        let u = s.on(b0, b0 + 0.22);
        if s.b < b0 {
            continue;
        }
        let mid = polar(s.me, s.way, each * (i as f64 + 0.5));
        let parts = plank(i, 0.5 * each);
        if u < 1.0 {
            let mut t = Tool::new(Place::along(up(mid, lerp(MID + 2.0, FLOOR, ei(u))), s.way));
            for (pts, col) in &parts {
                t.slab(pts, *col).flat();
            }
            fx.tool(t);
        } else {
            let mut pen = fx.paper();
            for (pts, col) in &parts {
                let laid: Vec<P> = pts.iter().map(|p| off(mid, s.way, p.0, p.1)).collect();
                pen.poly(&laid, *col, there);
            }
        }
        let t = s.since(b0 + 0.22);
        if (0.0..0.6).contains(&t) {
            for side in [-1.0, 1.0] {
                fx.dust(
                    off(mid, s.way, 0.0, side * (LANE + 0.4)),
                    0.8,
                    t / 0.6,
                    s.seed + i as u64,
                );
            }
        }
    }
}

/// A pin that stands, or `t` seconds after the ball came to it.
fn one_pin(fx: &mut Fx, s: &Strike, i: usize, foot: P, strike: bool, t: f64) {
    // they are set down all at once, and rattle
    let set = s.on(-2.32 + 0.03 * i as f64, -2.02 + 0.03 * i as f64);
    if set <= 0.0 {
        return;
    }
    let rattles =
        0.12 * ring(s.since(-2.02 + 0.03 * i as f64), 5.0, 0.5) * if i.is_multiple_of(2) { 1.0 } else { -1.0 };
    let stand = |fx: &mut Fx, foot: P, lean: f64, h: f64| {
        let mid = (foot.0 + 0.5 * PIN * sin(lean), foot.1 - 0.5 * PIN * cos(lean));
        let mut p = Tool::new(Place::facing(up(mid, h), lean));
        pin(&mut p, 1.0);
        fx.tool(p);
    };
    if !strike || t < 0.0 {
        stand(fx, foot, rattles, lerp(MID + 4.0, 0.5, ei(set)));
        return;
    }
    let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
    if i == STUBBORN {
        // it goes round and round on its foot, comes to rest, and stands: until somebody stamps
        let sways = 0.55 * sin(t * 13.0) * fade(t, 1.0).sqrt();
        let fall = s.since(STAMPS + 0.05);
        let falls = 1.57 * (ei(fall / 0.30) - 0.16 * bump(seg(fall, 0.30, 0.48)));
        let shakes = 0.12 * ring(s.since(STAMPS - 0.06), 9.0, 0.2);
        stand(fx, foot, sways + shakes + falls, 0.5);
        thud(fx, (foot.0 + PIN * 0.8, foot.1), 0.8, fall - 0.30, s.seed + 9);
        return;
    }
    let n = i as u64;
    let across = 1.1 * rnd2(s.seed, 100 + n);
    let far = 2.4 + 4.2 * rnd(s.seed, 120 + n);
    let life = 0.62 + 0.30 * rnd(s.seed, 140 + n);
    let u = seg(t, 0.0, life);
    let rolls = seg(t, life, life + 0.7);
    let c = polar(
        (foot.0, foot.1 - 0.5 * PIN),
        s.way + across,
        far * eo(u) * 0.8 + far * 0.2 * u + 0.5 * eo(rolls),
    );
    let h = 0.4 + (2.5 + 3.0 * rnd(s.seed, 160 + n)) * 4.0 * u * (1.0 - u) + 0.35 * bump(rolls * 2.0);
    let lies = PI / 2.0 * side + 0.7 * rnd2(s.seed, 180 + n);
    let roll = lies + side * 9.5 * (1.0 - eo(u)) * (0.7 + rnd(s.seed, 200 + n)) + 0.5 * side * eo(rolls);
    let mut p = Tool::new(Place::facing(up(c, h), roll));
    pin(&mut p, 1.0);
    fx.tool(p);
}

/// The bowling ball rolling along `way`, turned by `turned` (radians) since it was let go: purple pearl, and three finger
/// holes that go round and round with it like two eyes and a mouth.
fn bowl(fx: &mut Fx, at: P, way: f64, turned: f64, r: f64) {
    if r < 0.05 {
        return;
    }
    // (its page's own right is the way it rolls)
    let mut t = Tool::new(Place::facing(up(at, LOW), way));
    t.dot((0.0, 0.0), r, PEARL);
    // where a point of its skin is, at `lon` round its roll and `lat` across, and how much it looks at us
    let skin = |lon: f64, lat: f64| {
        let a = lon + turned;
        (r * sin(a) * cos(lat), r * sin(lat), cos(a) * cos(lat))
    };
    // pearl: thin pale veins that turn with it
    for (lon, lat, w) in [
        (1.5, 0.55, 0.050),
        (2.3, -0.40, 0.060),
        (3.1, 0.25, 0.055),
        (4.0, -0.55, 0.050),
        (4.9, 0.45, 0.045),
    ] {
        let pts: Vec<P> = (0..=6)
            .map(|i| {
                let v = f64::from(i) / 6.0 - 0.5;
                skin(lon + 0.9 * v, lat + 0.45 * sin(v * 5.0))
            })
            .filter(|q| q.2 > 0.12)
            .map(|q| (q.0, q.1))
            .collect();
        if pts.len() > 1 {
            t.taper(&pts, w * r, 0.3 * w * r, mix(PEARL, PEARL_HI, 0.45)).flat();
        }
    }
    for (lon, lat, k) in [(0.30, 0.30, 0.17), (0.30, -0.30, 0.17), (-0.34, 0.0, 0.24)] {
        let (x, y, z) = skin(lon, lat);
        if z > 0.08 {
            // (a hole near the ball's edge is seen from the side: narrower)
            t.oval((x, y), k * r * z.max(0.25), k * r, NIGHT).flat();
            t.oval(
                (x - 0.03 * r, y),
                0.62 * k * r * z.max(0.25),
                0.66 * k * r,
                hex(0x0e0018),
            )
            .flat();
        }
    }
    fx.tool(t);
    // (the lamp in it does not turn)
    let mut lamp = Tool::new(Place::facing(up(at, LOW + 0.02), 0.0));
    lamp.oval((-0.42 * r, 0.50 * r), 0.26 * r, 0.15 * r, WHITE).flat();
    fx.tool(lamp);
}

/// The lane's print: its frets, its dots, and the line its ball polished.
fn lane_mark(fx: &mut Fx, s: &Strike) {
    let (long, _) = lane(s);
    let n = (long / PLANK).ceil().max(3.0);
    let each = long / n;
    let mut pen = fx.stain();
    for i in 0..n as usize {
        let d = each * (i as f64 + 1.0);
        if d > 1.3 {
            pen.line(
                off(s.me, s.way, d, -LANE),
                off(s.me, s.way, d, LANE),
                0.11,
                MAPLE_LO,
                0.55,
            );
        }
        for y in dots(i) {
            pen.disc(off(s.me, s.way, d - 0.5 * each, *y), 0.2, MAPLE_LO, 0.5);
        }
    }
    for y in [-LANE, LANE] {
        pen.line(off(s.me, s.way, 1.3, y), off(s.me, s.way, long, y), 0.12, MAPLE_LO, 0.6);
    }
}

// ---- HEADSTOCK SWING: a home run

/// The beats its bat goes round: two that miss, and the one.
const MISSES: [f64; 2] = [-3.0, -2.0];
/// How far back it winds up, in radians.
const BACK: f64 = 2.1;
/// How long a ball is in the air, in beats, and how high it goes, in balls.
const FLIES: f64 = 2.0;
const HIGHEST: f64 = 6.5;
/// The catcher's mitt, its pocket and its thread; and the slingshot's leather.
const MITT: Col = hex(0xe58a3c);
const MITT_LO: Col = hex(0x8a3f1c);
const LACE: Col = hex(0xfff3d2);
const HIDE: Col = hex(0xb86a34);

/// How long the bat is: from the shooter's middle to past the farthest it hits.
fn bat_long(s: &Strike) -> f64 {
    (s.blows
        .iter()
        .map(|b| dist(s.me, b.at))
        .fold(dist(s.me, s.to), f64::max)
        + 0.9)
        .max(5.0)
}

/// Which way round it swings: so that it comes to the aimed one first and to the others after it.
fn swings(s: &Strike) -> f64 {
    let later: f64 = (s.blows.iter().filter(|b| b.slot > 0))
        .map(|b| sin(angle(s.me, b.at) - s.way))
        .sum();
    if later.abs() > 0.05 { later.signum() } else { s.dir() }
}

/// The bat's angle from the way to the aimed ball at the beat `b`.
fn bat_way(s: &Strike, b: f64) -> f64 {
    let d = swings(s);
    if b < MISSES[1] - 0.6 {
        return d * lerp(-1.9, 1.9, eio(seg(b, MISSES[0] - 0.18, MISSES[0] + 0.18)));
    }
    if b < -1.5 {
        return d * lerp(1.9, -1.9, eio(seg(b, MISSES[1] - 0.18, MISSES[1] + 0.18)));
    }
    // (it meets a ball at its edge: that much before its middle)
    let edge = |at: P| -(1.42 / dist(s.me, at).max(2.0));
    if b < 0.0 {
        let back = lerp(1.9, BACK, eio(seg(b, -1.4, -0.5)));
        return d * lerp(-back, edge(s.to), ei(seg(b, -0.36, 0.0)));
    }
    // on through the others, an eighth apart, and round to its back
    let mut keys: Vec<(f64, f64)> = vec![(0.0, edge(s.to))];
    let mut rest: Vec<&Blow> = s.blows.iter().filter(|b| b.slot > 0).collect();
    rest.sort_by_key(|b| b.slot);
    for q in rest {
        let last = keys[keys.len() - 1];
        let a = (d * turn(0.0, angle(s.me, q.at) - s.way, 1.0) + edge(q.at)).max(last.1);
        keys.push((0.5 * q.slot as f64, a));
    }
    let last = keys[keys.len() - 1];
    keys.push((last.0 + 0.5, last.1.max(0.0) + 2.0));
    let k = keys.iter().rposition(|q| q.0 <= b).unwrap_or(0);
    let Some(next) = keys.get(k + 1) else {
        return d * keys[k].1;
    };
    let u = seg(b, keys[k].0, next.0);
    d * lerp(keys[k].1, next.1, if k + 2 == keys.len() { eo(u) } else { u })
}

/// Its neck on its tool's page, from `x0` out to `x1`: maple, frets, dots, four strings, and the headstock with its pegs.
fn neck(t: &mut Tool, x0: f64, x1: f64, k: f64) {
    let head = x1 - 2.5 * k;
    t.slab(
        &[(x0, -0.36 * k), (head, -0.30 * k), (head, 0.30 * k), (x0, 0.36 * k)],
        MAPLE,
    );
    // the headstock: a wave of maple, bigger on the side of its pegs
    let edge = [
        (head - 0.3 * k, 0.30 * k),
        (head + 0.25 * k, 0.42 * k),
        (head + 0.8 * k, 0.78 * k),
        (head + 1.7 * k, 0.80 * k),
        (head + 2.3 * k, 0.62 * k),
        (head + 2.5 * k, 0.16 * k),
        (head + 2.2 * k, -0.34 * k),
        (head + 1.5 * k, -0.44 * k),
        (head + 0.6 * k, -0.42 * k),
        (head - 0.3 * k, -0.30 * k),
    ];
    for i in 0..4 {
        let x = head + (0.62 + 0.48 * f64::from(i)) * k;
        t.rod((x, 0.5 * k), (x, 1.06 * k), 0.05 * k, STEEL).metal();
        t.oval((x, 1.16 * k), 0.17 * k, 0.13 * k, STEEL).metal();
    }
    t.slab(&smooth(&edge, 3), MAPLE_HI);
    t.bar(head - 0.12 * k, -0.33 * k, head + 0.02 * k, 0.33 * k, hex(0xfff8e8))
        .flat();
    let frets = ((head - x0) / (0.62 * k)) as i32;
    for i in 1..frets {
        let x = head - 0.62 * k * f64::from(i);
        t.bar(x - 0.035 * k, -0.33 * k, x + 0.035 * k, 0.33 * k, STEEL).flat();
        if i % 2 == 1 {
            t.oval((x + 0.31 * k, 0.0), 0.11 * k, 0.11 * k, NIGHT).flat();
        }
    }
    for (i, y) in [-0.21, -0.07, 0.07, 0.21].into_iter().enumerate() {
        let post = (head + (0.62 + 0.48 * i as f64) * k, (0.18 + 0.05 * i as f64) * k);
        // (all four on the neck would make the maple grey)
        if i.is_multiple_of(3) {
            t.bar(x0, (y - 0.018) * k, head, (y + 0.018) * k, mix(MAPLE, NIGHT, 0.45))
                .flat();
        }
        t.taper(&[(head, y * k), post], 0.022 * k, 0.022 * k, hex(0x6e7082))
            .flat();
        t.dot(post, 0.10 * k, STEEL).metal();
    }
}

fn home_run(fx: &mut Fx, s: &Strike) {
    let long = bat_long(s);
    let d = swings(s);
    // its neck slides out, fret by fret
    let out = {
        let u = s.on(-4.0, -3.25) * 6.0;
        (u.floor() + eo(u.fract())) / 6.0
    };
    let after = s.blows.iter().map(|b| 0.5 * b.slot as f64).fold(0.0, f64::max) + 0.55;
    let way = s.way + bat_way(s, s.b);
    let k = 1.0;
    if out > 0.0 && s.b < after {
        // the two that miss go over their heads, the third one goes under the ball it has sent up
        let over: f64 = MISSES.iter().map(|m| bump(s.on(m - 0.45, m + 0.45))).sum();
        let h = if s.b < -0.5 { MID + 0.4 + 2.2 * over } else { MID - 0.1 };
        whoosh(fx, s, long, h - 0.05);
        let mut t = Tool::new(Place::facing(up(s.me, h), way).scaled(1.0, -d));
        neck(&mut t, 0.9, lerp(1.0, long + 1.1, out).max(3.6), k);
        fx.tool(t);
    } else if s.b >= after {
        flip(fx, s, long, after, way);
    }
    // it is pulled round after its own bat, and lets it go like one who knows
    let twist = turn(0.0, way - s.way, 1.0);
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), way + PI, 0.20 * out * (1.0 - s.on(after, after + 0.4))),
            roll: 26.0 * twist * (1.0 - eio(s.on(after, after + 0.7))),
            lift: 1.0 * bump(s.on(after + 0.1, after + 0.6)),
            ..Pose::REST
        },
    );
    // they duck, and duck again
    for (i, b) in s.blows.iter().enumerate() {
        let ducks: f64 = MISSES.iter().map(|m| bump(s.on(m - 0.42, m + 0.34))).sum();
        let peeks: f64 = MISSES.iter().map(|m| bump(s.on(m + 0.36, m + 0.72))).sum();
        // (once a ball: one that is struck twice ducks no deeper, and flies once)
        if s.blows[..i].iter().any(|q| q.ball == b.ball) {
            continue;
        }
        if s.b < -0.5 {
            fx.pose(
                b.ball,
                Pose {
                    size: 1.0 - 0.24 * ducks + 0.07 * peeks,
                    off: (0.0, 0.34 * ducks - 0.10 * peeks),
                    ..Pose::REST
                },
            );
        }
        sails(fx, s, b);
    }
    // what a note or a dome stops
    for q in s
        .shots
        .iter()
        .filter(|q| q.age >= 0.0 && matches!(q.on, On::Note | On::Dome))
    {
        let (p, w) = q.at(1.0);
        fx.star(up(p, MID), 1.3, MAPLE_HI, q.age, s.seed + q.i as u64);
        fx.chips(up(p, MID), Some(w), q.age, 0.6, 9, 9.0, INK, s.seed + q.i as u64);
    }
}

/// The air behind the bat: three crescents, the longest at its head.
fn whoosh(fx: &mut Fx, s: &Strike, long: f64, h: f64) {
    let (now, past) = (bat_way(s, s.b), bat_way(s, s.b - 0.16));
    if (now - past).abs() < 0.12 {
        return;
    }
    for (r, w, k) in [(0.48, 0.16, 0.55), (0.74, 0.26, 0.8), (1.0, 0.42, 1.0)] {
        let from = lerp(now, past, k);
        let (a0, a1) = (s.way + from.min(now), s.way + from.max(now));
        fx.arc3(up(s.me, h), r * long, a0, a1, w, MAPLE_HI, 0.85);
    }
}

/// The bat, let go: it turns over in the air twice and comes down flat beside its shooter.
fn flip(fx: &mut Fx, s: &Strike, long: f64, from: f64, way: f64) {
    let u = s.on(from, 2.45);
    let short = lerp(long + 1.1, 7.2_f64.min(long + 1.1), eo(s.on(from, from + 0.8)));
    let rest = off(s.me, s.way + PI, 1.2, 2.6 * swings(s));
    let c = along(polar(s.me, way, 0.5 * short + 0.6), rest, eio(u));
    let bounce = s.on(2.45, 2.85);
    let h = MID + 7.0 * bump(u) + 0.5 * bump(bounce);
    let roll = way + swings(s) * (4.0 * PI * u + 0.25 * eo(bounce));
    let h = if u >= 1.0 {
        lerp(MID, LOW, 0.5) * (1.0 - bounce) + LOW * bounce + 0.5 * bump(bounce)
    } else {
        h
    };
    let mut t = Tool::new(Place::facing(up(c, h), roll).scaled(1.0, -swings(s)));
    neck(&mut t, -0.5 * short, 0.5 * short, 1.0);
    fx.tool(t);
    thud(fx, rest, 1.6, s.since(2.45), s.seed + 3);
}

/// A ball the bat has struck: it sails up with a baseball's stitches on, turning, and comes down in a mitt.
fn sails(fx: &mut Fx, s: &Strike, b: &Blow) {
    if !b.landed() || b.popped {
        return;
    }
    let t = b.age / s.beat;
    let u = seg(t, 0.0, FLIES);
    let lift = HIGHEST * 4.0 * u * (1.0 - u) * if u < 1.0 { 1.0 } else { 0.0 };
    let thwup = fade(b.age - FLIES * s.beat, 0.35);
    let sinks = 0.30 * thwup;
    let roll = 1080.0 * u;
    fx.pose(
        b.ball,
        Pose {
            lift,
            roll,
            off: (0.0, sinks),
            size: 1.0 - 0.08 * thwup,
            ..Pose::REST
        },
    );
    if u > 0.02 && u < 1.0 {
        stitches(
            fx,
            up(b.at, MID + lift + 0.02),
            roll.to_radians(),
            seg(u, 0.02, 0.1) * (1.0 - seg(u, 0.9, 1.0)),
        );
    }
    let up_in = pop(seg(t, FLIES - 1.0, FLIES - 0.6)) * (1.0 - ei(seg(t, 3.35, 3.8)));
    if up_in > 0.0 {
        let shut = eo(seg(t, FLIES - 0.03, FLIES + 0.12)) * (1.0 - eio(seg(t, 3.1, 3.35)));
        mitt(fx, (b.at.0, b.at.1 + 0.45 * sinks), up_in, shut);
        if t >= FLIES {
            // the leather has not been beaten for years
            let age = b.age - FLIES * s.beat;
            let seed = s.seed + b.ball as u64;
            fx.dust(b.at, 2.7, age / 0.7, seed);
            for i in 0..5u64 {
                let an = TAU * (i as f64 + 0.5 * rnd(seed, 40 + i)) / 5.0 + 0.3;
                let far = 1.9 + 1.2 * eo(seg(age, 0.0, 0.4));
                fx.puff(
                    up(polar(b.at, an, far), MID + 0.6),
                    0.8,
                    hex(0xf6e6c6),
                    seg(age, 0.0, 0.4 + 0.15 * rnd(seed, 50 + i)),
                    seed + 60 + i,
                );
            }
        }
    }
}

/// A baseball's two seams over the ball at `at`, turned by `roll`, `a` strong.
fn stitches(fx: &mut Fx, at: P3, roll: f64, a: f64) {
    let mut t = Tool::new(Place::facing(at, roll));
    for side in [-1.0, 1.0] {
        let seam: Vec<P> = (0..=8)
            .map(|i| {
                let v = (f64::from(i) / 8.0 - 0.5) * 1.9;
                (side * (1.30 - 0.78 * cos(v)), 0.92 * sin(v))
            })
            .collect();
        // white hide outside the seam, thread across it
        let mut hide = seam.clone();
        hide.extend((0..=8).map(|i| {
            let v = -(f64::from(i) / 8.0 - 0.5) * 1.9;
            (side * 0.96 * cos(0.72 * v), 0.96 * sin(0.94 * v))
        }));
        t.slab(&hide, hex(0xfffaf0)).flat().glass(0.88 * a);
        for q in seam.windows(2) {
            let (m, w) = (along(q[0], q[1], 0.5), angle(q[0], q[1]));
            t.rod(off(m, w, -0.06, -0.10), off(m, w, 0.06, 0.10), 0.03, PEARL_LO)
                .flat()
                .glass(0.95 * a);
        }
        t.taper(&seam, 0.03, 0.03, PEARL_LO).flat().glass(0.95 * a);
    }
    fx.tool(t);
}

/// A catcher's mitt lying open round `at`, `k` its size: one thick round pad with no fingers, a thumb beside it, and the
/// laced web that stands up between the two; its cuff below. By `shut` it closes round the ball.
fn mitt(fx: &mut Fx, at: P, k: f64, shut: f64) {
    /// Round it from the cuff: the pad, the web's tip, the thumb.
    const EDGE: [P; 21] = [
        (0.75, -2.45),
        (0.95, -1.75),
        (1.6, -1.2),
        (1.98, -0.4),
        (2.02, 0.5),
        (1.75, 1.3),
        (1.2, 1.9),
        (0.5, 2.2),
        (-0.1, 2.15),
        (-0.42, 1.85),
        (-1.42, 1.55),
        (-1.72, 1.6),
        (-2.05, 1.3),
        (-2.2, 0.7),
        (-2.12, 0.0),
        (-1.85, -0.7),
        (-1.45, -1.25),
        (-0.95, -1.75),
        (-0.75, -2.45),
        (-0.3, -2.55),
        (0.3, -2.55),
    ];
    let k = k * (1.0 - 0.17 * shut);
    let arc = |r: f64, a0: f64, a1: f64, n: i32| -> Vec<P> {
        (0..=n)
            .map(|i| polar((0.0, 0.0), lerp(a0, a1, f64::from(i) / f64::from(n)), r))
            .collect()
    };
    let mut t = Tool::new(Place::facing(up(at, LOW), 0.0).scaled(k, k));
    // the web behind, two strips and three laces across
    t.slab(
        &[
            (-0.35, 1.2),
            (-0.3, 2.35),
            (-0.75, 2.75),
            (-1.35, 2.6),
            (-1.6, 1.4),
            (-1.0, 0.9),
        ],
        MITT_LO,
    )
    .flat();
    for (p, q) in [
        ((-0.35, 1.9), (-1.5, 1.75)),
        ((-0.4, 2.3), (-1.4, 2.15)),
        ((-0.7, 2.68), (-1.0, 1.2)),
    ] {
        t.rod(p, q, 0.1 * k, LACE).flat();
    }
    // the leather, lit from above on the left (its parts are flat: the seam would throw lights and shades on it)
    let pad = |by: f64, x: f64, y: f64| EDGE.map(|p| (by * p.0 + x, by * p.1 + y));
    t.slab(&EDGE, mix(MITT, MITT_LO, 0.55))
        .flat()
        .slab(&pad(0.95, -0.08, 0.08), mix(MITT, LACE, 0.6))
        .flat()
        .slab(&pad(0.9, 0.0, -0.01), MITT)
        .flat()
        .oval((0.0, 0.0), 1.3, 1.26, MITT_LO)
        .flat()
        // the cuff, and where the thumb is parted from the pad
        .bar(-0.82, -2.3, 0.82, -1.95, MITT_LO)
        .flat()
        .taper(&[(-0.95, 1.62), (-0.98, 0.95)], 0.12 * k, 0.05 * k, MITT_LO)
        .flat();
    // the seam round its pocket
    for i in 0..18 {
        let an = 2.62 + 0.3 * f64::from(i);
        t.taper(&arc(1.56, an, an + 0.15, 1), 0.05 * k, 0.05 * k, LACE).flat();
    }
    fx.tool(t);
}

/// Home plate under its feet, and the arc its bat scraped into the paper.
fn diamond(fx: &mut Fx, s: &Strike) {
    let (long, d) = (bat_long(s), swings(s));
    let a = eo(s.now / 0.15);
    let mut pen = fx.stain();
    pen.arc(
        s.me,
        long + 0.2,
        0.34,
        s.way - 0.75 * d,
        s.way + 1.3 * d,
        MAPLE_LO,
        0.5 * a,
    );
    pen.arc(
        s.me,
        long - 0.35,
        0.10,
        s.way - 0.5 * d,
        s.way + 1.0 * d,
        MAPLE_LO,
        0.45 * a,
    );
    let p = |on: f64, across: f64| off(s.me, s.way, on, across);
    let plate = [p(1.9, 1.5), p(1.9, -1.5), p(-0.2, -1.5), p(-1.7, 0.0), p(-0.2, 1.5)];
    pen.poly(&plate, WHITE, 0.75 * a);
    pen.stroke(
        &[plate[0], plate[1], plate[2], plate[3], plate[4], plate[0]],
        0.13,
        0.13,
        hex(0x3a2418),
        0.8 * a,
    );
}

// ---- SLINGSHOT: it shoots itself

/// When it lets go, comes home, and the fork falls, in beats.
const SHOOTS: f64 = -0.5;
const HOME: f64 = 2.0;
const TOPPLES: f64 = 2.35;
/// When the rubber is torn off the fork, lies round the ball that was struck, and is flung away, in beats.
const TORN: f64 = 1.0;
const HOOPS: f64 = 2.0;
const FLUNG: f64 = 3.5;
/// The hoop it is then: its radius (over the mat's sides, that show the HP) and how thick; and its rounds in a beat.
const HOOP: P = (1.72, 0.15);
const HIPS: f64 = 2.0;
/// How far the ball in it swings its hips.
const HIP: f64 = 0.22;
/// The fork: its two tips and its foot, from the middle between the tips.
const TIP: P = (1.85, 0.75);
const CROTCH: f64 = -1.15;
const FOOT: f64 = -3.7;

/// How far it can back up before the page ends.
fn room_behind(s: &Strike) -> f64 {
    let way = s.way + PI;
    let wall = |p: f64, v: f64, end: f64| {
        if v > 1e-6 {
            (end - 1.05 - p) / v
        } else if v < -1e-6 {
            (p - 1.05) / -v
        } else {
            99.0
        }
    };
    (wall(s.me.0, cos(way), s.page.0).min(wall(s.me.1, sin(way), s.page.1))).clamp(1.6, 4.4)
}

/// Where it is on its flight, `v` from 0 (as far back as it was pulled) to 1 (its glass on the enemy's), and which way it
/// flies there: through the fork, and on along its shot's way, off the page's edge if that is how it goes.
fn flight(s: &Strike, shot: &Shot, v: f64) -> (P, f64) {
    let room = room_behind(s);
    let d = v * (room + shot.len - 1.0) - room;
    if d < 0.0 {
        (polar(s.me, s.way, d), s.way)
    } else {
        shot.at(d / shot.len.max(1.0))
    }
}

/// When it comes off the page's edge, in beats, where it does.
fn cushion(s: &Strike, shot: &Shot) -> Option<f64> {
    let room = room_behind(s);
    bank(shot).map(|u| SHOOTS * (1.0 - (room + u * shot.len) / (room + shot.len - 1.0)).max(0.0))
}

/// The shooter's ball: back in jerks, off like a shot, and home in a high arc.
fn itself(s: &Strike) -> Pose {
    let room = room_behind(s);
    let pulled: f64 = [-3.0, -2.5, -2.0, -1.5]
        .iter()
        .map(|b| 0.25 * eo(s.on(*b, b + 0.34)))
        .sum();
    let back = polar((0.0, 0.0), s.way + PI, room * pulled);
    if s.b < SHOOTS {
        // it strains, more and more, and then holds quite still
        let strain = pulled * s.on(-2.6, -1.2) * (1.0 - s.on(-0.80, -0.70));
        let shake = 0.07 * strain * sin(s.now.max(0.0) * 40.0 + s.since(-4.0) * 52.0);
        return Pose {
            off: off(back, s.way, 0.0, shake),
            roll: -10.0 * pulled * s.dir(),
            squash: 0.16 * pulled,
            way: s.way,
            ..Pose::REST
        };
    }
    let Some(shot) = s.shots.first() else { return Pose::REST };
    let from_me = |p: P| (p.0 - s.me.0, p.1 - s.me.1);
    if s.b < 0.0 {
        let (p, way) = flight(s, shot, s.on(SHOOTS, 0.0));
        let bumped = cushion(s, shot).map_or(0.0, |b| fade((s.b - b).abs() * s.beat, 0.05));
        return Pose {
            off: from_me(p),
            lift: 0.5,
            roll: 360.0 * s.on(SHOOTS, 0.0) * s.dir(),
            squash: 0.24 - 0.60 * bumped,
            way: if bumped > 0.4 { PI / 2.0 } else { way },
            ..Pose::REST
        };
    }
    let (p, way) = flight(s, shot, 1.0);
    let u = s.on(0.12, HOME);
    let lands = 0.9 * bump(s.on(HOME, HOME + 0.35)) + 0.3 * bump(s.on(HOME + 0.35, HOME + 0.6));
    Pose {
        off: along(from_me(p), (0.0, 0.0), 0.35 * eio(u) + 0.65 * u),
        lift: 0.5 * (1.0 - u) + 7.0 * bump(u) + lands,
        roll: 360.0 * s.dir() * (1.0 - 4.0 * u),
        squash: -0.34 * fade(s.age, 0.12),
        way,
        ..Pose::REST
    }
}

/// The fork on its tool's page, its tips' middle at (0, 0), bent by `bend` (its tips' shift).
fn fork(t: &mut Tool, bend: P) {
    let tip = |side: f64| (side * TIP.0 + bend.0, TIP.1 + bend.1);
    t.taper(&[(0.0, FOOT), (0.0, CROTCH)], 0.46, 0.44, MAPLE);
    for side in [-1.0, 1.0] {
        let q = tip(side);
        let arm = curve((0.0, CROTCH - 0.1), (side * 1.75, CROTCH + 0.35), q, 8);
        t.taper(&arm, 0.42, 0.33, MAPLE);
    }
    t.dot((0.0, CROTCH), 0.45, MAPLE).flat();
    // its grain, a knot, and tape round the grip
    t.taper(&[(-0.14, FOOT + 0.7), (-0.10, CROTCH - 0.2)], 0.04, 0.03, MAPLE_LO)
        .flat();
    t.taper(&[(0.16, CROTCH - 0.9), (0.12, CROTCH)], 0.03, 0.04, MAPLE_LO)
        .flat();
    t.oval((0.06, CROTCH - 0.35), 0.13, 0.18, MAPLE_LO).flat();
    for i in 0..4_u32 {
        let y = FOOT + 0.72 + 0.34 * f64::from(i);
        t.slab(
            &[(-0.47, y), (0.47, y + 0.12), (0.47, y + 0.38), (-0.47, y + 0.26)],
            if i.is_multiple_of(2) { PEARL } else { PEARL_LO },
        )
        .flat();
    }
    for side in [-1.0, 1.0] {
        let q = tip(side);
        t.dot(q, 0.35, MAPLE_HI).flat();
        t.dot(q, 0.16, MAPLE).flat();
    }
}

fn slingshot(fx: &mut Fx, s: &Strike) {
    let pose = itself(s);
    let at = pose.off;
    let c = (s.me.0 + 0.9 * cos(s.way), s.me.1 + 0.9 * sin(s.way));
    let foot = (c.0, c.1 - FOOT);
    // it drops from the sky and plants itself
    let lands = s.on(-4.0, -3.62);
    if lands <= 0.0 {
        return;
    }
    let free = s.since(SHOOTS);
    let pulled = dist((0.0, 0.0), at).min(4.4) * if s.b < SHOOTS { 1.0 } else { 0.0 };
    let bend = off((0.0, 0.0), -(s.way + PI), 0.16 * pulled, 0.0);
    let side = if cos(s.way) >= 0.0 { -1.0 } else { 1.0 };
    let topple = {
        let t = s.since(TOPPLES);
        let doubts = 0.09 * ring(s.since(HOME), 4.0, 0.5);
        1.62 * side * (ei(t / 0.42) - 0.12 * bump(seg(t, 0.42, 0.66))) + doubts
    };
    let shiver = 0.10 * ring(free, 7.0, 0.7);
    let lean = 0.045 * pulled * -cos(s.way).signum() + shiver + topple;
    let stand = |h: f64| {
        // (it turns about its foot)
        let mid = (foot.0 - FOOT * sin(lean), foot.1 + FOOT * cos(lean));
        Place::facing(up(mid, h), lean)
    };
    let h = lerp(MID + 6.0, LOW, ei(lands));
    let place = stand(h);
    let tips = [-1.0, 1.0].map(|side| place.point((side * TIP.0 + bend.0, TIP.1 + bend.1)));
    let mut t = Tool::new(place);
    fork(&mut t, bend);
    fx.tool(t);
    thud(fx, foot, 1.6, s.since(-3.62), s.seed + 1);
    thud(fx, foot, 0.8, s.since(TOPPLES) - 0.42, s.seed + 2);
    match s.blows.iter().find(|b| !b.popped && !b.shielded) {
        Some(b) if s.b >= TORN => hoop(fx, s, b, along(tips[0], tips[1], 0.5)),
        _ => band(fx, s, at, tips, topple),
    }
    fx.pose(s.who, pose);
    if (SHOOTS..0.4).contains(&s.b) {
        streak(fx, s);
    }
    if s.b >= HOME {
        thud(fx, s.me, 2.2, s.since(HOME), s.seed + 4);
    }
    if s.shots.first().is_some_and(|q| q.age >= 0.0) {
        let (p, _) = s.shots[0].at(1.0);
        fx.shock(p, 6.0, seg(s.age, 0.0, 0.5), PEARL_HI);
        fx.cracks(p, 3.4, 9, seg(s.age, 0.0, 0.12), 0.9 * (1.0 - s.on(3.6, 4.4)), s.seed);
    }
}

/// The rubber from both tips to the leather behind the ball; once it is let go it flaps between the tips till it hangs.
fn band(fx: &mut Fx, s: &Strike, at: P, tips: [P; 2], topple: f64) {
    let on = s.on(-3.45, -3.15);
    if on <= 0.0 {
        return;
    }
    let mid = along(tips[0], tips[1], 0.5);
    let free = s.since(SHOOTS);
    let ball = (s.me.0 + at.0, s.me.1 + at.1);
    let pouch = if free < 0.0 {
        let slack = (mid.0, mid.1 + 0.8);
        along(slack, polar(ball, s.way, -1.08), eo(on))
    } else {
        let flap = 2.6 * cos(free * 23.0) * fade(free, 1.9);
        let hang = 0.9 * (1.0 - fade(free, 1.2)) * (1.0 - topple.abs() / 1.62);
        let p = polar(mid, s.way, flap);
        (p.0, p.1 + hang)
    };
    let across = |k: f64| off(pouch, s.way, 0.12 * k.abs(), 0.72 * k);
    let straight = dist(tips[0], across(-1.0)) + dist(tips[1], across(1.0));
    let crossed = dist(tips[0], across(1.0)) + dist(tips[1], across(-1.0));
    let ends = if straight <= crossed {
        [across(-1.0), across(1.0)]
    } else {
        [across(1.0), across(-1.0)]
    };
    for (tip, end) in tips.into_iter().zip(ends) {
        // the more it is pulled the thinner it is
        let r = 0.26 / (1.0 + 0.16 * dist(tip, end));
        fx.pipe(
            MID + 0.15,
            &[(tip, r), (along(tip, end, 0.5), 0.86 * r), (end, r)],
            PEARL,
            0.4,
        );
    }
    let mut t = Tool::new(Place::page(MID + 0.2));
    t.taper(
        &curve(ends[0], polar(pouch, s.way, -0.28), ends[1], 6),
        0.26,
        0.26,
        HIDE,
    );
    fx.tool(t);
}

/// The rubber sails from the fork (`from`) after its ball and comes down round the one that was struck. That one cannot
/// help it, it swings its hips; three rounds, and it has flung the thing away.
fn hoop(fx: &mut Fx, s: &Strike, b: &Blow, from: P) {
    let swing = eo(s.on(HOOPS, HOOPS + 0.25)) * (1.0 - eo(s.on(FLUNG, FLUNG + 0.3)));
    let round = b.way + 2.0 * PI * HIPS * (s.b.min(FLUNG) - HOOPS);
    let sways = |k: f64| polar(b.at, round, k * swing);
    let (at, high, flat) = if s.b < HOOPS {
        let u = s.on(TORN, HOOPS);
        (along(from, b.at, u), 3.4 * bump(u), cos(3.0 * PI * (1.0 - u)))
    } else if s.b < FLUNG {
        (sways(HOOP.0 - HOOP.1 - 1.0 - HIP), 0.0, 1.0)
    } else {
        let u = s.on(FLUNG, FLUNG + 0.8);
        (
            polar(b.at, b.way, HOOP.0 - 1.0 + 12.0 * u),
            2.6 * eo(u),
            cos(3.0 * PI * u),
        )
    };
    // it turns over in the air: seen from the side it is a line
    let flat = if flat.abs() < 0.12 { 0.12 } else { flat };
    let on = |a: f64| (at.0 + HOOP.0 * cos(a), at.1 + HOOP.0 * flat * sin(a));
    let rubber: Vec<(P, f64)> = (0..=30).map(|i| (on(2.0 * PI * f64::from(i) / 30.0), HOOP.1)).collect();
    fx.pipe(LOW + high, &rubber, PEARL, 0.4);
    let leather: Vec<(P, f64)> = (0..=4)
        .map(|i| (on(round + 0.15 * f64::from(i)), 1.8 * HOOP.1))
        .collect();
    fx.pipe(LOW + high + 0.02, &leather, HIDE, 0.0);
    if s.b >= HOOPS {
        fx.pose(
            b.ball,
            Pose {
                off: polar((0.0, 0.0), round + PI, HIP * swing),
                roll: 9.0 * swing * sin(round),
                ..Pose::REST
            },
        );
        thud(fx, b.at, 1.9, s.since(HOOPS), s.seed + 8);
    }
}

/// The purple streak behind it, round the corner with it, and the knock where it comes off the page's edge.
fn streak(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let now = s.on(SHOOTS, 0.0);
    let tail = lerp(now - 0.42 * bump(0.5 * now), 1.0, s.on(0.0, 0.4)).max(0.0);
    let pts: Vec<(P, f64)> = (0..=16)
        .map(|i| {
            let v = f64::from(i) / 16.0;
            (flight(s, shot, lerp(tail, now, v)).0, 0.08 + 0.80 * v)
        })
        .collect();
    if now - tail > 0.03 {
        fx.band(MID - 0.2, pts, PEARL, 0.35, true, 1.0 - 0.6 * s.on(0.0, 0.4));
    }
    let (Some(b), Some(u)) = (cushion(s, shot), bank(shot)) else {
        return;
    };
    let (p, t) = (shot.at(u).0, s.since(b));
    fx.shock(p, 3.4, seg(t, 0.0, 0.3), PEARL_HI);
    fx.star(up(p, MID), 1.5, PEARL_HI, t, s.seed + 6);
    fx.dust(p, 1.5, t / 0.5, s.seed + 7);
}

/// The dent it left, and the hole its fork stood in.
fn crater(fx: &mut Fx, s: &Strike) {
    let Some(q) = s.shots.first() else { return };
    let (p, way) = q.at(1.0);
    let a = eo(s.now / 0.1);
    fx.cracks(p, 3.4, 9, 1.0, 0.75 * a, s.seed);
    let mut pen = fx.stain();
    for i in 0..5 {
        let across = -0.8 + 0.4 * f64::from(i);
        let long = 3.2 + 2.6 * rnd(s.seed, 300 + i as u64);
        pen.line(
            off(p, way, -long, across),
            off(p, way, -0.4, across),
            0.20,
            PEARL,
            0.45 * a,
        );
    }
    let foot = (s.me.0 + 0.9 * cos(s.way), s.me.1 + 0.9 * sin(s.way) - FOOT);
    pen.oval(foot, 0.62, 0.26, 0.0, NIGHT, 0.75 * a);
}
