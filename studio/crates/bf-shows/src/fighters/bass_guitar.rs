//! BASS GUITAR's show ([`Show`]): its four attacks as Bar Fight's page draws them. The quiet one at the back, who turns
//! out to be maddeningly good at every game there is.
//!
//! - Ordinary, Pick toss (bank): it skims its pick over the page like a flat stone over a pond: hop, hop, off the edge,
//!   hop, hop, a ring in the paper each time. It sticks in the glass and hums, falls out, floats, and sinks. One time in
//!   three a paper boat was on the pond. (Boxing's bouncing pick; the pond is new.)
//! - LV2, FRET SLIDE (beam): its neck, maple with black dots, is laid down plank by plank as a bowling lane. The enemy is
//!   the head pin, and the ball rolling at it has three finger holes that look like a shocked face. Strike! But for one
//!   pin in the corner, until it stamps its foot. (New.)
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
    Act, Blow, Col, Fx, Hit, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wants, hex, mix,
    thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(skim).marks(rings).hit(Hit {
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
/// How deep it sticks in the glass.
const DEEP: f64 = 0.42;
/// When it is thrown, falls out of the glass, and begins to sink, in beats.
const THROWN: f64 = -1.5;
const FALLS_OUT: f64 = 1.35;
const SINKS: f64 = 2.35;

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

/// The pick on its tool's page, `k` half its length; what of it is under `water` on that page is not seen.
fn pick(t: &mut Tool, k: f64, water: Option<f64>) {
    let cut = |pts: Vec<P>| -> Vec<P> {
        match water {
            // (it stands on its point then: its own right looks down)
            Some(w) => pts.into_iter().map(|p| (p.0.min(w), p.1)).collect(),
            None => pts,
        }
    };
    t.slab(&cut(pick_edge(k)), PEARL);
    t.slab(&cut(pick_edge(0.80 * k)), mix(PEARL, PEARL_HI, 0.20)).flat();
    let vein = |pts: &[P]| -> Vec<P> { cut(pts.iter().map(|p| (p.0 * k, p.1 * k)).collect()) };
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

/// The beat the stone is at `u` of its way.
fn beat_of(u: f64) -> f64 {
    THROWN * (1.0 - u)
}

fn skim(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let hops = hops(shot);
    let (start, _) = shot.at(0.0);
    for (i, u) in hops.iter().enumerate() {
        let (at, _) = shot.at(*u);
        plip(fx, at, s.since(beat_of(*u)), 1.0 - 0.12 * i as f64, s.seed + i as u64);
    }
    if s.seed.is_multiple_of(3) {
        boat(fx, s, shot, &hops);
    }
    // it swings its arm: forth, back, far back, and lets go
    let swing = |b: f64| {
        let k = |b0: f64, b1: f64| eio(seg(b, b0, b1));
        let a = lerp(0.9, 2.5, k(-3.9, -3.45));
        let a = lerp(a, 0.6, k(-3.4, -2.95));
        let a = lerp(a, 2.9, k(-2.8, -2.0));
        lerp(a, 0.0, ei(seg(b, -1.85, THROWN)))
    };
    if s.b < THROWN {
        let a = s.way + s.dir() * swing(s.b);
        let far = lerp(1.75, dist(s.me, start).max(1.3), seg(s.b, -1.85, THROWN));
        let mut t = Tool::new(Place::facing(up(polar(s.me, a, far), MID + 0.3), a + 0.5 * s.dir()));
        pick(&mut t, PICK * pop(s.on(-4.0, -3.7)), None);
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
        return;
    }
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, 0.28 * bump(s.on(THROWN, THROWN + 0.6))),
            roll: 22.0 * s.dir() * bump(s.on(THROWN, THROWN + 0.7)),
            ..Pose::REST
        },
    );
    if s.b < 0.0 {
        let u = s.on(THROWN, 0.0);
        let (p, way) = shot.at(u);
        // which hop it is on, and how high
        let (i, from) = (hops.iter().enumerate().rev())
            .find(|q| *q.1 <= u)
            .map_or((0, 0.0), |(i, h)| (i + 1, *h));
        let to = hops.get(i).copied().unwrap_or(1.0);
        let v = seg(u, from, to);
        let top = (0.30 * (to - from) * shot.len).clamp(0.5, 2.6);
        let last = to >= 1.0;
        let h = if last {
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
        pick(&mut t, PICK, None);
        fx.tool(t);
        return;
    }
    stuck(fx, s, shot);
}

/// The stone touches the page: the staves run out in rings, and a crown of ink stands up. `t` seconds after.
fn plip(fx: &mut Fx, at: P, t: f64, k: f64, seed: u64) {
    if !(0.0..1.3).contains(&t) {
        return;
    }
    fx.ripple(at, 0.4 + 4.4 * t, 0.95, 2.4, 0.30 * k * (1.0 - t / 1.3));
    fx.crown(up(at, 0.3), 0.85 * k, t / 0.42, WATER, seed);
    let mut pen = fx.paper();
    for i in 0..3 {
        let u = seg(t - 0.10 * f64::from(i), 0.0, 1.05);
        if u > 0.0 {
            pen.ring(
                at,
                k * (0.35 + 2.5 * eo(u)),
                0.13 * (1.0 - 0.5 * u),
                WATER,
                0.75 * (1.0 - u) * (1.0 - 0.2 * f64::from(i)),
            );
        }
    }
}

/// It sticks in the glass by its point and hums; then it falls out, floats a moment, stands up on its point like a ship,
/// and sinks.
fn stuck(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let (land, way) = shot.at(1.0);
    let hit = s.blows.first();
    let hangs = hit.is_some_and(|b| !b.popped);
    let (rim, way) = hit.map_or((land, way), |b| (b.rim, b.way));
    let k = PICK;
    let hum = 0.34 * ring(s.age, 8.0, 0.75);
    let deep = if hit.is_some() { DEEP } else { 0.25 };
    let held = polar(rim, way, deep - 1.14 * k);
    // (it falls to the side of the ball it stuck in that is nearer the lamp's foot, and clear of the glass)
    let pond = (
        held.0 + 0.55 * cos(way + PI),
        held.1 + 0.9 + 0.5 * sin(way).min(0.0).abs(),
    );
    let out = s.on(FALLS_OUT, FALLS_OUT + 0.45);
    if out <= 0.0 && hangs || s.b < 0.3 {
        for (more, a) in [(0.20, 0.28), (-0.20, 0.28)] {
            let wide = more * fade(s.age, 0.6);
            if wide.abs() > 0.02 {
                let mut t = Tool::new(Place::facing(up(rim, MID), way + wide));
                t.slab(
                    &pick_edge(k)
                        .iter()
                        .map(|p| (p.0 + deep - 1.14 * k, p.1))
                        .collect::<Vec<_>>(),
                    PEARL_HI,
                )
                .glass(a);
                fx.tool(t);
            }
        }
        let c = polar(rim, way + hum, deep - 1.14 * k);
        let mut t = Tool::new(Place::facing(up(c, MID + 0.05), way + hum));
        pick(&mut t, k, None);
        fx.tool(t);
        return;
    }
    // (a ball that is gone holds nothing: it drops at once)
    let t0 = if hangs { FALLS_OUT } else { 0.3 };
    let u = s.on(t0, t0 + 0.45);
    let sinks = if hangs { SINKS } else { 1.3 };
    let stand = eio(s.on(sinks, sinks + 0.45));
    let down = ei(s.on(sinks + 0.40, sinks + 1.0));
    plip(fx, pond, s.since(t0 + 0.42), 0.7, s.seed + 40);
    plip(fx, pond, s.since(sinks + 0.95), 0.5, s.seed + 41);
    if down < 1.0 {
        let c = along(held, pond, eio(u));
        let h = lerp(MID, 0.25, ei(u)) + 0.8 * bump(u);
        let bob = 0.10 * sin(s.since(t0) * 9.0) * u;
        let lies = way + 1.1 * eo(u) + bob;
        // afloat it lies flat; then its point goes down and its broad end up
        let roll = turn(lies, PI / 2.0, stand);
        let y = c.1 + 2.1 * k * down - 0.75 * k * stand;
        let mut t = Tool::new(Place::facing(up((c.0, y), h), roll));
        let water = (stand > 0.6).then_some(pond.1 + 0.3 - y);
        pick(&mut t, k, water);
        fx.tool(t);
    }
    for i in 0..3 {
        let t = s.since(sinks + 1.0 + 0.16 * f64::from(i));
        let u = t / 0.32;
        if (0.0..1.0).contains(&u) {
            let c = (pond.0 + 0.3 * rnd2(s.seed, 60 + i as u64), pond.1 - 0.35 * u);
            fx.paper().ring(c, 0.10 + 0.10 * u, 0.06, WATER, 0.9);
        }
    }
}

/// Where the boat lies: beside the stone's way, as far as may be from every ball, on the page. (Looked for on a page of
/// one width: a zoom of the camera must not send it elsewhere.)
fn mooring(s: &Strike, shot: &Shot) -> P {
    let k = 27.0 / s.page.0;
    let balls: Vec<P> = (s.foes.iter().chain(&s.mates))
        .map(|q| (q.at.0 * k, q.at.1 * k))
        .chain([(s.to.0 * k, s.to.1 * k + 1.4)])
        .collect();
    let free = |p: &P| -> f64 {
        let near = balls.iter().map(|q| dist(*q, *p)).fold(9.0, f64::min);
        let edge = (p.0 - 1.4)
            .min(27.0 - 1.4 - p.0)
            .min(p.1 - 1.4)
            .min(s.page.1 * k - 1.4 - p.1);
        near.min(4.0) + 3.0 * edge.min(0.0)
    };
    let spots = (2..8).flat_map(|i| {
        let (mid, way) = shot.at(0.1 * f64::from(i));
        [-2.3, 2.3].map(|side| off((mid.0 * k, mid.1 * k), way, 0.0, side))
    });
    let best = spots.max_by(|a, b| free(a).total_cmp(&free(b))).unwrap_or((0.0, 0.0));
    (best.0 / k, best.1 / k)
}

/// A boat folded out of a sheet of music, afloat by the stone's way: the rings rock it, more and more, and it goes over.
fn boat(fx: &mut Fx, s: &Strike, shot: &Shot, hops: &[f64]) {
    let side = -s.dir();
    let c = mooring(s, shot);
    let mut roll = 0.06 * sin(s.now * 2.2 + s.since(-4.0) * 2.2);
    for u in hops {
        let (at, _) = shot.at(*u);
        let t = s.since(beat_of(*u)) - dist(at, c) / 9.0;
        roll += 0.42 * ring(t, 1.5, 1.4) / (1.0 + 0.15 * dist(at, c));
    }
    let over = ei(s.on(0.6, 1.5));
    let down = ei(s.on(1.5, 2.5));
    if down >= 1.0 {
        return;
    }
    let k = pop(s.on(-3.95, -3.6));
    let lean = roll + side * 1.45 * over;
    let mut t = Tool::new(Place::facing(up((c.0, c.1 + 1.5 * down), 0.35), lean).scaled(k, k));
    // (what is under the water is not seen: its page is turned, so the line is laid through its own page)
    let wet = |p: P| -> P {
        let y = p.1 * cos(lean) - p.0 * sin(lean) - 1.5 * down + 0.42;
        if y >= 0.0 || down <= 0.0 {
            p
        } else {
            (p.0 + y * sin(lean), p.1 - y * cos(lean))
        }
    };
    let cut = |pts: &[P]| -> Vec<P> { pts.iter().map(|p| wet(*p)).collect() };
    let paper = hex(0xfffdf4);
    t.slab(&cut(&[(-0.42, 0.0), (0.0, 0.86), (0.42, 0.0)]), hex(0xe4dcc8));
    t.slab(
        &cut(&[(-1.12, 0.22), (-0.62, -0.42), (0.62, -0.42), (1.12, 0.22), (0.0, 0.02)]),
        paper,
    );
    for y in [-0.08, -0.20, -0.32] {
        t.taper(&cut(&[(-0.72, y), (0.72, y)]), 0.018, 0.018, hex(0x5a5048))
            .flat();
    }
    t.dot(wet((-0.20, -0.22)), 0.085, INK).flat();
    t.taper(&cut(&[(-0.13, -0.20), (-0.13, 0.04)]), 0.02, 0.02, INK).flat();
    fx.tool(t);
    plip(fx, (c.0, c.1 + 0.2), s.since(2.45), 0.6, s.seed + 50);
}

/// What the pond keeps: a thin ring where the stone touched.
fn rings(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let mut pen = fx.stain();
    for (i, u) in hops(shot).iter().enumerate() {
        let (at, _) = shot.at(*u);
        let k = 1.0 - 0.12 * i as f64;
        pen.ring(at, 0.95 * k, 0.09, WATER, 0.42);
        pen.ring(at, 0.45 * k, 0.07, WATER, 0.34);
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
    for b in &s.blows {
        let ducks: f64 = MISSES.iter().map(|m| bump(s.on(m - 0.42, m + 0.34))).sum();
        let peeks: f64 = MISSES.iter().map(|m| bump(s.on(m + 0.36, m + 0.72))).sum();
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
