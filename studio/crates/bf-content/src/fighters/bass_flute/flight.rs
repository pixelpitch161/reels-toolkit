//! UP AND AWAY: the J has the enemy, a gust fills the canopy, and up they go; into the corner post, CLONK; out over the
//! edge of the picture, where it goes on with nobody to be seen but the hat, which floats down like a leaf; back in
//! over the other edge with a gull on the enemy's head; the canopy turns inside out; everything stops; and down.
//!
//! The fight holds both of them inside the ring all the way: how high they are and that they leave the picture is
//! drawn here ([`shift`]).

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::ring::state::BallState;
use bf_picture::scene::to_world;

use super::hold::{self, Held, Lies};
use super::kit::{
    Canopy, Flute, INK, LIGHT, LONG, Layer, P2, Sheet, W2, dither, ease, ease_out, lerp, lerp2, rnd, see,
};
use super::pop::floor_at;
use super::scene::{Body, F, Scene, arch};
use super::track::Flight;

/// The engine's beats (keep in step with `bf_sim::brain::bflute::flight`).
const HAS: f64 = 0.25;
const LIFT: f64 = 1.0;
const POST: f64 = 3.0;
const GUST: f64 = 4.0;
const GONE: f64 = 4.6;
const IN: f64 = 7.0;
const FLIP: f64 = 8.0;
const FREEZE: f64 = 8.5;
const FALL: f64 = 9.6;
const CRASH: f64 = 10.0;
const LAND: f64 = 11.0;

/// The way toward the camera, on the ring's floor.
const D: W2 = [std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2];
/// How high they fly at first, and when they come back in, in units; how far under the flute the enemy hangs, and how
/// far toward us.
const HIGH: f64 = 2.9;
const HIGHER: f64 = 5.4;
const UNDER: f64 = 2.1;
const NEARER: f64 = 0.95;

const WHITE: V3 = [255.0, 255.0, 255.0];

fn into(f: &Flight, t: f64) -> f64 {
    (t - f.t) / f.beat
}

fn go(p: W2, way: W2, k: f64) -> W2 {
    [p[0] + way[0] * k, p[1] + way[1] * k]
}

/// Where a ball is drawn, and how high.
#[derive(Clone, Copy)]
struct Place {
    p: W2,
    lift: f64,
    vis: bool,
}

/// The flute's place `v` beats in.
fn mine(f: &Flight, v: f64) -> Place {
    let near = [f.post[0] * 0.62, f.post[1] * 0.62];
    let v = if (FREEZE..FALL).contains(&v) { FREEZE } else { v };
    let bob = 0.1 * dmath::sin(v * PI);
    if v < GUST {
        let p = lerp2(f.me, near, ease((v - LIFT * 0.6) / (POST - 0.2 - LIFT * 0.6)));
        let lift = HIGH * ease((v - 0.5) / 1.7);
        return Place {
            p,
            lift: (lift + if v > 2.2 { bob } else { 0.0 }).max(0.0),
            vis: true,
        };
    }
    if v < IN {
        let u = ((v - GUST) / (GONE - GUST)).clamp(0.0, 1.0);
        return Place {
            p: go(near, f.way, 9.0 * u * u),
            lift: HIGH + 1.4 * u,
            vis: v < GONE,
        };
    }
    if v < FALL {
        let u = ease_out((v - IN) / 0.95);
        let jolt = 0.35 * arch((v - FLIP) / 0.35);
        return Place {
            p: go(f.down, f.way, -9.0 * (1.0 - u)),
            lift: HIGHER - jolt + if v < FLIP { 0.0 } else { bob * 0.5 },
            vis: true,
        };
    }
    // it sinks after the enemy, the cloth flapping over it
    let u = ((v - FALL - 0.1) / (LAND - FALL - 0.1)).clamp(0.0, 1.0);
    Place {
        p: lerp2(f.down, f.land, ease(u)),
        lift: HIGHER * (1.0 - u * u * (1.5 - 0.5 * u)),
        vis: true,
    }
}

/// The enemy's: `at` is where the fight has it.
fn theirs(f: &Flight, v: f64, at: W2) -> Place {
    let me = mine(f, v);
    let hang = |k: f64| (me.lift - UNDER * k).max(0.0);
    if v < GUST {
        let k = ease((v - HAS) / (LIFT - HAS));
        let near = NEARER * k * (1.0 - 0.6 * arch((v - POST + 0.5) / 1.0));
        return Place {
            p: go(at, D, near),
            lift: hang(1.0) * k + 0.5 * arch((v - POST + 0.45) / 0.9),
            vis: true,
        };
    }
    if v < IN {
        // dragged along behind
        let u = ((v - GUST) / (GONE - GUST)).clamp(0.0, 1.0);
        return Place {
            p: go(go(me.p, D, NEARER), f.way, -0.9 * u),
            lift: hang(0.8),
            vis: v < GONE,
        };
    }
    if v < FALL {
        let trail = -1.0 * (1.0 - ease((v - IN - 0.4) / 0.8));
        let sway = if v < FREEZE {
            0.18 * dmath::sin((v - FLIP) * PI)
        } else {
            0.0
        };
        return Place {
            p: go(go(me.p, D, NEARER), f.way, trail + sway),
            lift: hang(1.0),
            vis: true,
        };
    }
    let u = ((v - FALL) / (CRASH - FALL)).clamp(0.0, 1.0);
    let u = u * u;
    Place {
        p: go(f.down, D, NEARER * (1.0 - u)),
        lift: (HIGHER - UNDER) * (1.0 - u),
        vis: true,
    }
}

/// Moves a ball (`mine`: the flute's) to where the flight has it.
pub(super) fn shift(f: &Flight, own: bool, st: &mut BallState, t: f64) {
    let v = into(f, t);
    if v < 0.0 {
        return;
    }
    let raw = st.p;
    let at = |v: f64| if own { mine(f, v) } else { theirs(f, v, raw) };
    if let Some(b) = f.broke.filter(|&b| t >= b) {
        // broken off: down they come from where they were
        let u = (t - b) / 0.3;
        if u >= 1.0 {
            return;
        }
        let was = at(into(f, b));
        let k = ease(u);
        if was.vis || u > 0.4 {
            st.p = lerp2(was.p, raw, k);
        }
        st.lift = was.lift * (1.0 - u * u);
        st.air_bias = 0.6;
        return;
    }
    if v > if own { LAND } else { CRASH } || t >= f.end {
        return;
    }
    let q = at(v);
    st.p = q.p;
    st.lift = q.lift;
    st.vis = st.vis && q.vis;
    if q.lift > 0.05 {
        st.air_bias = 0.6;
    }
}

/// How high the flute still is at `t` when the crash ended the fight at `t_ko`.
pub(super) fn sinks(f: &Flight, t_ko: f64, t: f64) -> Option<f64> {
    let crash = f.crash?;
    let v = into(f, t);
    ((t_ko - crash).abs() < 0.1 && v < LAND).then(|| mine(f, v).lift)
}

/// Whether the balls fly now (they are drawn over the ropes).
pub(super) fn aloft(f: &Flight, t: f64) -> bool {
    let v = into(f, t);
    (LIFT..LAND).contains(&v) && t < f.end && f.broke.is_none_or(|b| t < b)
}

/// The shapes of the balls: the clonk, the crash, the landing.
pub(super) fn squash(f: &Flight, foe: bool, t: f64) -> Option<(f64, f64)> {
    let age = |b: Option<f64>| b.map(|q| (t - q) / F).filter(|x| *x >= 0.0);
    if foe {
        if let Some(x) = age(f.crash) {
            return if x < 4.0 {
                Some((1.6, 0.5))
            } else if x < 7.0 {
                Some((0.9, 1.12))
            } else if t < f.end {
                Some((1.06, 0.92))
            } else {
                None
            };
        }
        let x = age(f.clonks.first().copied())?;
        return (x < 4.0).then_some((0.66, 1.2));
    }
    let v = into(f, t);
    if (0.35..0.9).contains(&v) {
        // it braces, and is pulled long
        return Some(if v < 0.6 { (1.12, 0.86) } else { (0.88, 1.16) });
    }
    if (FLIP..FLIP + 0.3).contains(&v) {
        return Some((0.9, 1.14));
    }
    let x = age(f.landed)?;
    (x < 5.0).then_some(if x < 3.0 { (1.24, 0.78) } else { (0.95, 1.06) })
}

/// How the umbrella is held in it.
pub(super) fn held(s: &Scene, f: &Flight, b: &Body, dir: V3) -> Held {
    let v = into(f, s.t);
    if v < HAS && !f.had {
        // the J goes out to it
        let (way, far) = hold::toward(s.me.p, s.foe.p, dir);
        let reach = lerp(1.0, far - 0.25, ease_out(v / HAS)).max(0.9);
        let mut q = hold::along(s.cam, b, way, PI, reach - super::kit::HALF * LONG);
        if reach > 2.0 * super::kit::HALF * LONG {
            q.pole = Some(b.s);
        }
        return Held::new(q, Lies::Over);
    }
    // over its head, the foot up through the canopy, the J down by the enemy
    let up = ease((v - HAS) / 0.4);
    let lean = lean(v, f.side);
    let turn = PI / 2.0 + lean;
    let (way, _) = hold::toward(s.me.p, s.foe.p, dir);
    let start = hold::along(s.cam, b, way, PI, 0.4);
    let mut q = Flute {
        c: b.s,
        r: LONG * b.ppu * 1.06,
        foot: turn,
        mirror: false,
        cloth: 0.0,
        red: 0,
        pole: None,
    }
    .through((b.s.0, b.s.1), -0.02);
    if up < 1.0 {
        let mut d = (turn - start.foot).rem_euclid(TAU);
        if d > PI {
            d -= TAU;
        }
        q.foot = start.foot + d * up;
        q.mirror = start.mirror && up < 0.5;
        q = q.through((lerp(start.c.0, b.s.0, up), lerp(start.c.1, b.s.1, up)), -0.02);
    }
    let landing = ((v - LAND) / 0.6).clamp(0.0, 1.0);
    // the canopy stands on the flute's foot
    let tip = q.foot_end();
    let height = (b.s.1 - tip.1) / b.ppu;
    let side = (tip.0 - b.s.0) / b.ppu;
    let r = if v < 0.55 {
        0.0
    } else {
        1.95 * hold::burst((v - 0.62) * f.beat)
    };
    let blow = if v < FLIP {
        0.0
    } else {
        ease((v - FLIP) * f.beat / (3.0 * F))
    };
    // it shakes itself right again once it is down
    let right = ease((v - LAND - 0.25) / 0.12);
    // blown inside out it is pulled down the shaft: we see the flute's foot come through it
    let slip = 0.55 * blow * (1.0 - right);
    let apex = [b.w[0] + side, b.w[1] + 0.9 * height - slip, b.w[2] - 0.62 * height];
    let mut c = Canopy::new(apex, [0.9 * side, 0.86 * height.max(0.4), -0.35 * height], r.max(0.05));
    c.open = 1.0 + 0.62 * blow * (1.0 - right);
    if (FALL..LAND).contains(&v) {
        c.open += 0.14 * dmath::sin(s.t * 46.0);
    } else if v < FREEZE && blow <= 0.0 {
        c.open -= 0.05 * (1.0 + dmath::sin(s.t * 23.0));
    }
    c.spin = 0.3 * (v.min(FREEZE) - 1.0) + 0.5 * landing;
    let mut h = Held::new(q, Lies::Over);
    if v < 0.55 {
        if let Some(q) = h.flute.as_mut() {
            q.cloth = 1.0;
        }
        return h;
    }
    h.canopy_z = Some(s.own_z() + 0.03);
    // and it comes down from over its head to be a shield again
    let down = ease((v - LAND - 0.42) / 0.42);
    if down > 0.0
        && let Held {
            flute: Some(q1),
            canopy: Some(c1),
            ..
        } = hold::guard(s, b, dir, hold::GUARD, 0.0, c.spin)
    {
        let mut d = (q1.foot - q.foot).rem_euclid(TAU);
        if d > PI {
            d -= TAU;
        }
        let mut q2 = q1;
        q2.foot = q.foot + d * down;
        q2.mirror = if down < 0.5 { q.mirror } else { q1.mirror };
        let q2 = q2.through((b.s.0, b.s.1), lerp(-0.02, 0.0, down));
        c.apex = std::array::from_fn(|i| lerp(c.apex[i], c1.apex[i], down));
        c.axis = super::kit::unit(std::array::from_fn(|i| lerp(c.axis[i], c1.axis[i], down)));
        c.r = lerp(c.r, c1.r, down);
        h = Held::new(q2, if down < 0.6 { Lies::Over } else { Lies::Under });
        if down < 0.6 {
            h.canopy_z = Some(s.own_z() + 0.03);
        }
    }
    h.with(c)
}

/// How far the umbrella leans over (to the left on the picture is positive) on a flight that goes to the right (`side`
/// 1) or to the left (-1).
fn lean(v: f64, side: f64) -> f64 {
    let sway = 0.09 * dmath::sin(v.min(FREEZE) * PI);
    side * if v < POST {
        -0.24 * ease((v - 0.8) / 1.2) + sway
    } else if v < GUST {
        -0.24 + 0.4 * arch((v - POST) / 1.0) + sway
    } else if v < IN {
        -0.62
    } else if v < FLIP {
        lerp(-0.6, 0.12, ease(v - IN))
    } else {
        0.12 * (1.0 - ease((v - FLIP) / 0.6)) + sway * 0.6
    }
}

/// The hat, which stays behind: from the gust until its wearer lands under it; where, turned how, how many times its
/// size (it is all there is to see for a while). `sits` is its place on the ball.
pub(super) fn hat(s: &Scene, f: &Flight, sits: P2) -> Option<(P2, f64, f64)> {
    let v = into(f, s.t);
    if f.broke.is_some_and(|b| s.t >= b) || !(GUST + 0.12..LAND).contains(&v) || s.t >= f.end {
        return None;
    }
    // where it left the head, and the head it lands on
    let q = mine(f, GUST);
    let from = see(s.cam, to_world(q.p[0], q.p[1], 0.6 + q.lift)).0;
    let to = see(s.cam, to_world(f.land[0], f.land[1], 0.6)).0;
    // it floats down clear of the two of them, on the side of where they will hang that its wearer lands on
    let aside = see(s.cam, to_world(f.down[0], f.down[1], 0.6)).0.0 - 84.0 * f.side;
    // everything stops, and it with everything
    let w = if v > FREEZE {
        FREEZE + (v - FALL).max(0.0) * (LAND - FREEZE) / (LAND - FALL)
    } else {
        v
    };
    let u = (w - GUST - 0.12) / (LAND - GUST - 0.12);
    // it swings from side to side as it sinks
    let ph = u * TAU * 2.25;
    let sway = dmath::sin(ph) * (1.0 - u * u);
    let hop = 34.0 * arch(u / 0.2);
    let home = ease((v - FALL) / (LAND - FALL - 0.2));
    let x = lerp(lerp(from.0, aside, ease(1.9 * u)), to.0, home) + 30.0 * f.side * sway;
    let end = to.1 - 30.0;
    let y = lerp(from.1 - 28.0, end, u) - hop + 9.0 * (dmath::cos(2.0 * ph) - 1.0) * (1.0 - u);
    let near = ease((v - LAND + 0.35) / 0.35);
    Some((
        (lerp(x, sits.0, near), lerp(y, sits.1, near)),
        0.5 * f.side * dmath::cos(ph) * (1.0 - u),
        // twice its size, and its own again for the last step
        if u < 0.05 || near > 0.4 { 1.0 } else { 2.0 },
    ))
}

/// Changes the light of the floor under everything on `sh`: `k` times as bright, and `add`ed to.
fn tone(arr: &mut Img<f32>, sh: &Sheet, k: f64, add: V3, keep: impl Fn(i64, i64) -> bool) {
    for y in 0..H as i64 {
        for x in 0..W as i64 {
            if sh.get(x, y).is_some() && keep(x, y) {
                let px = arr.px_mut(x as usize, y as usize);
                for c in 0..3 {
                    px[c] = (f64::from(px[c]) * k + add[c]).min(255.0) as f32;
                }
            }
        }
    }
}

/// The floor under it: the shadow that says where they will come down, the umbrella's, eight scallops turning; then the
/// crater, broken out of the floor's own colour, with water in it.
pub(super) fn floor(s: &Scene, f: &Flight, arr: &mut Img<f32>) {
    let v = into(f, s.t);
    let dark = s.p.dark_floor();
    if (IN + 0.6..CRASH).contains(&v) && f.crash.is_none() && f.broke.is_none() {
        let r = lerp(0.95, 1.5, ease((v - FALL) / (CRASH - FALL))) * ease((v - IN - 0.6) / 0.5);
        let turn = 0.9 * v;
        let pts: Vec<P2> = (0..48)
            .map(|i| {
                let a = TAU * f64::from(i) / 48.0;
                let r = r * (0.84 + 0.16 * dmath::sin(4.0 * (a - turn)).abs());
                floor_at(s, [f.down[0] + r * dmath::cos(a), f.down[1] + r * dmath::sin(a)])
            })
            .collect();
        let mut sh = Sheet::new();
        sh.poly(&pts, WHITE);
        tone(arr, &sh, 0.55, [0.0, 0.0, 6.0], |_, _| true);
        if dark > 0.0 {
            let mut edge = Sheet::new();
            for i in 0..pts.len() {
                edge.seg(pts[i], pts[(i + 1) % pts.len()], 1.0, [96.0, 128.0, 200.0]);
            }
            edge.lay(arr, |_, _| true);
        }
    }
    let Some(t1) = f.crash.filter(|&q| q <= s.t) else {
        return;
    };
    let age = s.t - t1;
    let life = 9.0 * f.beat;
    if age > life {
        return;
    }
    let solid = ((life - age) / 0.5).clamp(0.0, 1.0);
    let keep = |x: i64, y: i64| dither(x, y, solid);
    let c = f.down;
    let at = |a: f64, r: f64| floor_at(s, [c[0] + r * dmath::cos(a), c[1] + r * dmath::sin(a)]);
    let round = |r: f64, rough: f64| -> Vec<P2> {
        (0..22)
            .map(|i| {
                at(
                    TAU * f64::from(i) / 22.0,
                    r * (1.0 + rough * (rnd(i as usize, 81) - 0.5)),
                )
            })
            .collect()
    };
    // the cracks run out in three frames
    let run = ((age / F + 1.0) / 3.0).min(1.0);
    let mut cracks = Sheet::new();
    for i in 0..8 {
        let a0 = TAU * f64::from(i) / 8.0 + 0.4 * (rnd(i as usize, 82) - 0.5);
        let mut from = c;
        let mut a = a0;
        let long = 1.45 + 0.55 * rnd(i as usize, 83);
        for j in 0..4 {
            let next = go(from, [dmath::cos(a), dmath::sin(a)], long * run / 4.0);
            cracks.seg(
                floor_at(s, from),
                floor_at(s, next),
                if j < 2 { 3.0 } else { 2.0 },
                WHITE,
            );
            from = next;
            a = a0 + 0.9 * (rnd((i * 7 + j) as usize, 84) - 0.5);
        }
    }
    let lit = [16.0 * dark, 26.0 * dark, 52.0 * dark];
    tone(arr, &cracks, 0.45, [26.0 * dark, 42.0 * dark, 84.0 * dark], keep);
    // the slabs that stand up round the hole, each with the shadow it throws
    let mut slabs = Sheet::new();
    let mut under = Sheet::new();
    for i in 0..9usize {
        let a = TAU * i as f64 / 9.0 + 0.3 * rnd(i, 85);
        let w = 0.24 + 0.07 * rnd(i, 86);
        let (r0, r1) = (0.84, 1.12 + 0.2 * rnd(i, 87));
        let pts = [
            at(a - w, r0),
            at(a - 0.8 * w, r1),
            at(a + 0.6 * w, r1 + 0.05),
            at(a + w, r0),
        ];
        under.poly(&pts.map(|q| (q.0 + 1.0, q.1 + 3.0)), WHITE);
        slabs.poly(&pts, WHITE);
    }
    tone(arr, &under, 0.6, [0.0; 3], keep);
    tone(arr, &slabs, 1.25 / 0.8, lit.map(|q| q + 8.0), |x, y| {
        keep(x, y) && under.get(x, y).is_some()
    });
    tone(arr, &slabs, 1.25, lit.map(|q| q + 8.0), |x, y| {
        keep(x, y) && under.get(x, y).is_none()
    });
    // the hole: its wall, its bottom, and the water that has run together there
    let mut wall = Sheet::new();
    wall.poly(&round(0.92, 0.26), WHITE);
    tone(arr, &wall, 0.42, [0.0; 3], keep);
    let mut deep = Sheet::new();
    let down = 0.13 * see(s.cam, to_world(c[0], c[1], 0.0)).1;
    let low: Vec<P2> = round(0.7, 0.2).iter().map(|q| (q.0, q.1 + down)).collect();
    deep.poly(&low, WHITE);
    tone(arr, &deep, 0.5, [0.0; 3], |x, y| keep(x, y) && wall.get(x, y).is_some());
    let mid = floor_at(s, c);
    let line = mid.1 + 0.2 * see(s.cam, to_world(c[0], c[1], 0.0)).1;
    let mut pool = Sheet::new();
    let mut edge = Sheet::new();
    for y in 0..H as i64 {
        for x in 0..W as i64 {
            if deep.get(x, y).is_some() && wall.get(x, y).is_some() && y as f64 > line {
                if y as f64 <= line + 1.0 {
                    edge.set(x, y, LIGHT);
                } else {
                    pool.set(x, y, WHITE);
                }
            }
        }
    }
    tone(arr, &pool, 0.5, [0.0, 58.0, 142.0], keep);
    edge.lay(arr, keep);
}

/// A little gull, seen from the side: standing (`fly` none) or flying, its wings by the phase.
fn gull(sh: &mut Sheet, c: P2, fly: Option<f64>, looks: bool) {
    const BODY: [&str; 9] = [
        "..###.........",
        ".#ww##........",
        "##wkw#........",
        "oowww#######..",
        ".#wwwwggggg##.",
        "..#wwwggggggkk",
        "..#wwwwwwwww#.",
        "...##w#w###...",
        ".....o.o......",
    ];
    // it turns its head to us
    const FACE: [&str; 4] = ["..####........", ".#wwww#.......", ".#kwwk#.......", ".#woow######.."];
    for (y, row) in BODY.iter().enumerate() {
        let row = if looks && y < 4 { FACE[y] } else { row };
        for (x, ch) in row.bytes().enumerate() {
            let col = match ch {
                b'#' | b'k' => INK,
                b'w' => WHITE,
                b'g' => [150.0, 162.0, 190.0],
                b'o' => [255.0, 168.0, 32.0],
                _ => continue,
            };
            if fly.is_some() && y == 8 {
                continue;
            }
            sh.dot((c.0 - 14.0 + 2.0 * x as f64, c.1 - 18.0 + 2.0 * y as f64), 2, col);
        }
    }
    if let Some(ph) = fly {
        let up = dmath::sin(ph * TAU) * 13.0;
        let root = (c.0 + 2.0, c.1 - 8.0);
        for (w, col) in [(7.0, INK), (4.0, [196.0, 206.0, 226.0])] {
            sh.seg(root, (root.0 + 8.0, root.1 - up * 0.7 - 2.0), w, col);
            sh.seg(
                (root.0 + 8.0, root.1 - up * 0.7 - 2.0),
                (root.0 + 19.0, root.1 - up),
                w - 2.0,
                col,
            );
        }
    }
}

/// What is in the air: the gust, the dust, the gull.
pub(super) fn layers(s: &Scene, f: &Flight, out: &mut Vec<Layer>) {
    let v = into(f, s.t);
    if v < 0.0 || s.t >= f.end + 0.4 || f.broke.is_some_and(|b| s.t >= b) {
        return;
    }
    let front = s.front();
    // the wind: long streaks up the picture, then out over the right edge
    let gust = if (0.45..2.4).contains(&v) {
        Some((0.0, 1.0))
    } else if (GUST - 0.1..GONE + 0.2).contains(&v) {
        Some((1.0, 1.6))
    } else if (IN - 0.1..IN + 0.7).contains(&v) {
        Some((1.0, 1.2))
    } else {
        None
    };
    if let Some((side, quick)) = gust {
        let b = s.mine();
        let c = if b.s.0.is_finite() && s.me.vis {
            b.s
        } else {
            (W as f64 / 2.0, 230.0)
        };
        let mut sh = Sheet::new();
        for i in 0..14 {
            let life = 0.3 / quick;
            let x = s.t / life + rnd(i, 86);
            let (n, u) = (x.floor() as usize, x.fract());
            let q = i * 577 + n;
            if side > 0.0 {
                let y = c.1 - 80.0 + 190.0 * rnd(q, 87);
                let x = lerp(-60.0, W as f64 + 20.0, if f.side > 0.0 { u } else { 1.0 - u });
                sh.seg((x, y + 3.0), (x + 46.0, y), 3.0, if i % 3 == 0 { WHITE } else { LIGHT });
            } else {
                let x = c.0 - 95.0 + 190.0 * rnd(q, 87);
                let y = lerp(c.1 + 120.0, c.1 - 110.0, u);
                sh.seg((x, y), (x, y - 34.0), 3.0, if i % 3 == 0 { WHITE } else { LIGHT });
            }
        }
        sh.outline(1, INK);
        out.push(Layer::new(s.back() + 0.05, sh));
    }
    // the crash: dust and splinters of floor
    if let Some(t1) = f.crash
        && (0.0..0.55).contains(&(s.t - t1))
    {
        let age = s.t - t1;
        let c = floor_at(s, f.down);
        let mut sh = Sheet::new();
        for i in 0..22 {
            let a = TAU * i as f64 / 22.0 + rnd(i, 88);
            let q = 150.0 + 130.0 * rnd(i, 89);
            let x = c.0 + dmath::cos(a) * q * age;
            let y = c.1 + 0.6 * dmath::sin(a) * q * age - (260.0 + 120.0 * rnd(i, 90)) * age + 640.0 * age * age;
            if y < c.1 + 60.0 {
                let n = if age < 0.2 { 6 } else { 4 };
                sh.dot((x, y), n, [LIGHT, [90.0, 102.0, 150.0], WHITE][i % 3]);
            }
        }
        sh.outline(1, INK);
        out.push(Layer::new(front - 0.05, sh));
    }
}

/// The gull: it rides in on the enemy's head, looks at us in the silence, and is still there when the head is gone.
fn passenger(s: &Scene, f: &Flight, sh: &mut Sheet) {
    let v = into(f, s.t);
    if !(IN..FALL + 1.6).contains(&v) {
        return;
    }
    let mut one = Sheet::new();
    if v < FALL {
        if s.foe.vis {
            let foe = s.theirs();
            let at = (foe.s.0 - 16.0, foe.s.1 - foe.rp - s.ring() - 5.0);
            gull(&mut one, at, None, v > FREEZE + 0.14);
        }
    } else {
        let u = (v - FALL) * f.beat;
        let q = theirs(f, FREEZE, f.down);
        let (at, ppu, _) = see(s.cam, to_world(q.p[0], q.p[1], 0.6 + q.lift));
        // off to the left, and then up
        let up = (u - 0.18).max(0.0);
        let p = (
            at.0 - 16.0 - 40.0 * u - 240.0 * u * u,
            at.1 - 0.58 * ppu - 14.0 + 7.0 * arch(u / 0.2) - 520.0 * up * up,
        );
        gull(&mut one, p, Some(s.t * 6.0), false);
    }
    sh.put(&one);
}

/// The words and marks over everything: CLONK at the post and beyond the edges, the gull, the silence, the drop.
pub(super) fn marks(s: &Scene, f: &Flight, sh: &mut Sheet) {
    if f.broke.is_some_and(|b| s.t >= b) {
        return;
    }
    let v = into(f, s.t);
    passenger(s, f, sh);
    if (FLIP..FLIP + 1.0).contains(&v) && s.me.vis {
        let b = s.mine();
        let hop = if v < FLIP + 0.15 { 4.0 } else { 0.0 };
        sh.say("FWUP!", (b.s.0 + 92.0, b.s.1 - 30.0 - hop), 3, WHITE);
    }
    let edge = W as f64;
    let mut clonk = |t0: Option<&f64>, star: P2, word: P2| {
        let Some(&t0) = t0 else { return };
        let age = s.t - t0;
        if !(0.0..0.62).contains(&age) {
            return;
        }
        let x = age / F;
        let r = if x < 1.0 {
            16.0
        } else if x < 3.0 {
            30.0
        } else if x < 5.0 {
            20.0
        } else {
            0.0
        };
        if r > 0.0 {
            sh.star(star, r + 4.0, 0.2, INK);
            sh.star(star, r, 0.2, WHITE);
        }
        let hop = if x < 2.0 {
            4.0
        } else if x < 4.0 {
            -2.0
        } else {
            0.0
        };
        sh.say("CLONK", (word.0, word.1 - hop), 3, LIGHT);
    };
    let post = see(s.cam, to_world(f.post[0], f.post[1], 1.2)).0;
    clonk(
        f.clonks.first(),
        (post.0 + 12.0 * f.side, post.1),
        (post.0 - 34.0 * f.side, post.1 + 78.0),
    );
    // nobody to be seen: it goes round the outside, by the sound of it
    let from = |side: f64, x: f64| if side > 0.0 { edge - x } else { x };
    clonk(f.clonks.get(1), (from(f.side, 3.0), 226.0), (from(f.side, 52.0), 262.0));
    clonk(
        f.clonks.get(2),
        (from(-f.side, 3.0), 240.0),
        (from(-f.side, 52.0), 276.0),
    );
    if (FREEZE + 0.12..FALL - 0.04).contains(&v) {
        // three dots, one by one
        let foe = s.theirs();
        let n = (((v - FREEZE - 0.12) / 0.22) as i64 + 1).min(3);
        for i in 0..n {
            let q = (foe.s.0 + 34.0 + 9.0 * i as f64, foe.s.1 - 16.0);
            sh.dot(q, 7, INK);
            sh.dot(q, 5, WHITE);
        }
    } else if (FALL - 0.04..FALL + 0.3).contains(&v) {
        let foe = s.theirs();
        sh.say("!", (foe.s.0 + 38.0, foe.s.1 - 26.0), 4, WHITE);
    }
}

/// Whether they are out of the picture (nothing of theirs is drawn there then).
pub(super) fn away(f: &Flight, t: f64) -> bool {
    let v = into(f, t);
    (GONE..IN).contains(&v) && t < f.end && f.broke.is_none_or(|b| t < b)
}
