//! ONE DROP: one drop of rain falls all the way down the picture and lands on it, the first water that ever touched
//! it. It looks up; it taps its tip on the floor, once; everybody in the stands opens an umbrella, the sky goes dark,
//! and eight of them come down shoulder to shoulder as a wall that sweeps the enemy into the ropes, hops over it,
//! sweeps it back, and closes round it: eight furled spokes. Nothing moves, not even the rain. Then all eight burst
//! open at once, a flower with a crimson heart, and the sun comes out.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::ring::state::BallState;
use bf_picture::scene::to_world;

use super::cloud;
use super::hold::{self, GUARD, Held, Lies};
use super::kit::{Canopy, INK, LIGHT, Layer, P2, Sheet, W2, add, dither, ease, ease_out, lerp, mul, rnd, see, way3};
use super::pop::floor_at;
use super::scene::{Body, F, Scene, arch};
use super::track::Storm;

/// The engine's beats (keep in step with `bf_sim::brain::bflute::storm`).
const PLIP: f64 = 2.5;
const TAP: f64 = 3.0;
const WALL: f64 = 5.0;
const PUSH: f64 = 6.0;
const ROPE1: f64 = 7.0;
const OVER: f64 = 7.5;
const ROPE2: f64 = 8.0;
const SPOKES: f64 = 9.0;
const HUSH: f64 = 10.0;
const BLOOM: f64 = 11.0;
const DOWN: f64 = 11.7;
/// The baton goes up.
const RAISE: f64 = 10.45;
const CLOTH: f64 = 0.85;
const PAST: f64 = 0.35;

/// How many make the wall, how big each is there, and in the flower.
const N: usize = 8;
const SMALL: f64 = 0.84;
const PETAL: f64 = 1.5;
/// How far from the middle the spokes' tips stand, and the petals' hearts.
const TIPS: f64 = 0.8;
const HEARTS: f64 = 1.32;

const WHITE: V3 = [255.0, 255.0, 255.0];

fn into(q: &Storm, t: f64) -> f64 {
    (t - q.t) / q.beat
}

/// When the silence begins, if it got that far.
pub(super) fn hush(q: &Storm) -> Option<f64> {
    q.spokes.map(|s| s.0 + (HUSH - SPOKES) * q.beat)
}

/// Where the wall's line is on its axis along its way (as `bf_sim::brain::bflute::storm::line`).
fn line(v: f64, s0: f64, lim: f64) -> f64 {
    let end = lim - CLOTH;
    let u = |a: f64, b: f64| ((v - a) / (b - a)).clamp(0.0, 1.0);
    let run = |u: f64| u * u * (1.6 - 0.6 * u);
    if v < ROPE1 {
        s0 + (end - s0) * run(u(PUSH, ROPE1))
    } else if v < OVER {
        end + (lim + PAST - end) * u(ROPE1, OVER)
    } else {
        lim + PAST - (lim + PAST + end) * run(u(OVER, ROPE2))
    }
}

/// How far it is, in beats; a flower that won the fight opens and goes in its own time.
fn clock(s: &Scene, q: &Storm) -> f64 {
    let v = into(q, s.t);
    match q.bloom {
        Some((t1, ..)) if (t1 - s.p.t_ko).abs() < 0.1 && v > BLOOM => BLOOM + 0.5 * (v - BLOOM),
        _ => v,
    }
}

/// The eight umbrellas of the wall, the spokes and the flower.
fn eight(s: &Scene, q: &Storm) -> Vec<Canopy> {
    let v = clock(s, q);
    let Some((_, ax, way, s0, lim, _)) = q.wall else {
        return Vec::new();
    };
    if v < WALL - 0.5 {
        return Vec::new();
    }
    let hush = v.clamp(0.0, HUSH);
    let half = lim + 0.6;
    let face = |k: f64| {
        let mut d = [0.0; 2];
        d[ax] = k * way;
        d
    };
    let at = |along: f64, across: f64| {
        let mut p = [0.0; 2];
        p[ax] = way * along;
        p[1 - ax] = across;
        p
    };
    let across = |i: usize| (i as f64 - (N as f64 - 1.0) / 2.0) * 2.0 * half / N as f64;
    let mid = q.curl.map(|c| c.1);
    let mut out = Vec::with_capacity(N);
    for i in 0..N {
        let c = across(i);
        if v < ROPE2 {
            // it lands from the middle outwards, one after the other
            let late = 0.05 * (i as f64 - 3.5).abs();
            let fall = ((v - WALL + 0.45 - late) / 0.45).clamp(0.0, 1.0);
            let hop = 1.75 * arch((v - ROPE1) / (OVER - ROPE1 + 0.12));
            // it turns round while it is over the enemy
            let back = ease((v - ROPE1 - 0.05) / (OVER - ROPE1 - 0.05));
            let lead = line(v, s0, lim);
            let d = way3(face(if back < 0.5 { 1.0 } else { -1.0 }));
            let e = lerp(hold::raised(d) * 0.9, PI / 2.0, arch(back)) + 0.3 * (1.0 - fall);
            // each gives a little as it pushes
            let push = if (PUSH..ROPE1).contains(&v) || (OVER..ROPE2).contains(&v) {
                1.0
            } else {
                0.0
            };
            let ripple = 0.05 * push * dmath::sin(s.t * 26.0 + 1.7 * i as f64);
            let p = at(lead + ripple * way, c);
            let h = 0.72 + 8.0 * (1.0 - fall) * (1.0 - fall) + hop + 0.12 * arch((v - WALL - late) / 0.25);
            let axis = add(mul(d, dmath::cos(e)), [0.0, dmath::sin(e), 0.0]);
            let apex = add(to_world(p[0], p[1], h), mul(d, 0.1));
            let mut k = Canopy::new(apex, axis, SMALL);
            k.spin = PI / 8.0 + hold::turned(s.t - q.t, q.beat) * if i % 2 == 0 { 1.0 } else { -1.0 };
            k.shaft = Some(add(apex, mul(axis, -1.35)));
            // their colours in turn
            if i % 2 == 1 {
                k.spin += TAU / 8.0;
            }
            out.push(k);
            continue;
        }
        let Some(mid) = mid else { break };
        // round the enemy
        let from = {
            let p = at(line(ROPE2, s0, lim), c);
            [p[0] - mid[0], p[1] - mid[1]]
        };
        let (r0, a0) = (dmath::hypot(from[0], from[1]), dmath::atan2(from[1], from[0]));
        // the wall stands on one side of the middle: its ends run round to the other
        let base = {
            let d = face(1.0);
            dmath::atan2(d[1], d[0])
        };
        let side = {
            let n = at(0.0, 1.0);
            let cr = face(1.0)[0] * n[1] - face(1.0)[1] * n[0];
            if cr > 0.0 { 1.0 } else { -1.0 }
        };
        let a1 = base + side * (i as f64 - 3.5) * TAU / N as f64;
        let u = ease((hush - ROPE2) / (SPOKES - ROPE2 - 0.1));
        let mut da = (a1 - a0).rem_euclid(TAU);
        if da > PI {
            da -= TAU;
        }
        let a = a0 + da * u;
        let r = lerp(r0, 1.9, u);
        let out_way = [dmath::cos(a), dmath::sin(a)];
        let o = way3(out_way);
        let inward = mul(o, -1.0);
        if v < BLOOM {
            let furl = ease((hush - ROPE2 - 0.35) / 0.45);
            // the spokes come down level and stab in by jerks
            let tight = 0.1 * ((hush - SPOKES).max(0.0) * 4.0).floor() / 4.0;
            let e = lerp(hold::raised(inward) * 0.9, 0.12, furl);
            let axis = add(mul(inward, dmath::cos(e)), [0.0, dmath::sin(e), 0.0]);
            let tip = lerp(r - 0.4, TIPS - tight, furl);
            let p = [mid[0] + out_way[0] * tip, mid[1] + out_way[1] * tip];
            let apex = to_world(p[0], p[1], lerp(0.62, 0.7, furl));
            let mut k = Canopy::new(apex, axis, lerp(SMALL, 1.15, furl));
            k.open = 1.0 - furl;
            k.shaft = Some(add(apex, mul(axis, -lerp(1.35, 1.75, furl))));
            k.spin = PI / 8.0 + if i % 2 == 1 { TAU / 8.0 } else { 0.0 };
            out.push(k);
        } else {
            // the flower
            let age = (v - BLOOM) * q.beat;
            let open = hold::burst(age + 0.6 * F);
            let gone = ((v - DOWN) / 0.75).max(0.0);
            let e = 0.98;
            let axis = add(mul(inward, dmath::cos(e)), [0.0, dmath::sin(e), 0.0]);
            let d = HEARTS + 2.6 * gone + 0.1 * dmath::sin(age * 7.0);
            let p = [mid[0] + out_way[0] * d, mid[1] + out_way[1] * d];
            let apex = to_world(p[0], p[1], 0.55 + 1.9 * gone - 2.4 * gone * gone);
            let mut k = Canopy::new(apex, axis, (PETAL * open * (1.0 - 0.45 * gone)).max(0.05));
            k.spin = PI / 8.0 + 2.2 * gone + if i % 2 == 1 { TAU / 8.0 } else { 0.0 };
            k.heart_red = true;
            out.push(k);
        }
    }
    out
}

/// How the flute is held in it.
pub(super) fn held(s: &Scene, q: &Storm, b: &Body, dir: V3) -> Held {
    let v = into(q, s.t);
    let side = if see(s.cam, add(b.w, dir)).0.0 < b.s.0 {
        -1.0
    } else {
        1.0
    };
    if s.t >= q.end || v >= DOWN {
        // the sun: a new canopy, all of it loaded
        let mut h = hold::guard(
            s,
            b,
            dir,
            GUARD * 1.25 * hold::burst((v - DOWN) * q.beat),
            0.0,
            hold::turned((v - DOWN) * q.beat, q.beat),
        );
        if let Some(c) = h.canopy.as_mut() {
            c.red = 8;
        }
        return h;
    }
    let shut = (s.t - q.t - hold::STAYS - hold::SHRINKS) / 0.16;
    if v < PLIP && shut < 1.0 && s.tr.pops.iter().any(|p| (p.t - q.t).abs() < 0.05) {
        // (it began with a pop: the canopy goes down first)
        let mut h = hold::guard(s, b, dir, GUARD, 0.0, 0.0);
        if let Some(c) = h.canopy.as_mut() {
            c.open = 1.0 - 0.75 * ease(shut);
        }
        return h;
    }
    if v < PLIP {
        // at ease: its umbrella is shut, for once
        return Held::new(hold::stick(b, side, 0.0, 0.0), Lies::Behind);
    }
    if v < TAP + 0.6 {
        // it lifts the stick, and taps
        let u = v - PLIP;
        let up = if v < TAP {
            16.0 * ease((u - 0.12) / 0.3) * (1.0 - ease((v - TAP + 0.06) / 0.06))
        } else {
            -3.0
        };
        return Held::new(hold::stick(b, side, -0.34 * ease(u / 0.2), up), Lies::Behind);
    }
    if v < RAISE {
        // it marches behind them, the umbrella over its shoulder, tapping on the beats
        let tap = 5.0 * (1.0 - s.pulse());
        return Held::new(
            hold::stick(b, side, -0.1, if v < SPOKES { tap } else { 0.0 }),
            Lies::Behind,
        );
    }
    // from its shoulder it goes up like a baton, in four frames, and down on the beat in two
    let up = ease((v - RAISE) * q.beat / (4.0 * F));
    let down = ease((v - BLOOM + 0.04) * q.beat / (2.0 * F));
    let mut f = hold::stick(b, side, -0.1, 0.0);
    let (rest, high) = (f.foot, PI / 2.0 - 0.25 * side);
    // over the side it leans to
    let mut swing = (high - rest).rem_euclid(TAU);
    if side > 0.0 {
        swing -= TAU;
    }
    f.foot = rest + swing * up;
    if down > 0.0 {
        let aim = hold::along(s.cam, b, dir, 0.0, 0.1).foot;
        let mut d = (aim - f.foot).rem_euclid(TAU);
        if d > PI {
            d -= TAU;
        }
        f.foot += d * down;
    }
    Held::new(f.through(b.s, -0.15), Lies::Behind)
}

/// What it does to the hat: how far it is moved on the picture, and turned.
pub(super) fn hat(s: &Scene, q: &Storm) -> (f64, f64, f64) {
    let v = into(q, s.t);
    if let Some(p) = q.plip.filter(|&p| s.t >= p) {
        let f = (s.t - p) / F;
        if f < 3.0 {
            return (0.0, 5.0, 0.0);
        }
        if f < 6.0 {
            return (0.0, -3.0, 0.1);
        }
    }
    // it looks up: the hat tips back
    if (PLIP..TAP + 0.4).contains(&v) {
        return (3.0, 0.0, 0.26 * ease((v - PLIP - 0.1) / 0.2));
    }
    (0.0, 0.0, 0.0)
}

/// Throws the enemy up when the flower opens.
pub(super) fn shift(q: &Storm, st: &mut BallState, t: f64) {
    let Some((t1, _, true)) = q.bloom else { return };
    let u = (t - t1) / ((DOWN - BLOOM) * q.beat);
    if (0.0..1.0).contains(&u) {
        st.lift = 5.2 * 4.0 * u * (1.0 - u);
        st.air_bias = 0.6;
        st.th += 7.0 * u;
    }
}

/// Whether the enemy flies now.
pub(super) fn aloft(q: &Storm, t: f64) -> bool {
    q.bloom
        .is_some_and(|(t1, _, hit)| hit && (0.0..(DOWN - BLOOM) * q.beat).contains(&(t - t1)))
}

/// The shapes of the balls.
pub(super) fn squash(q: &Storm, foe: bool, t: f64) -> Option<(f64, f64)> {
    let since = |b: f64| (t - b) / F;
    if !foe {
        let f = q.plip.map(since)?;
        if (0.0..3.0).contains(&f) {
            return Some((1.12, 0.86));
        }
        let f = q.tap.map(|p| since(p.0))?;
        return (0.0..3.0).contains(&f).then_some((0.94, 1.08));
    }
    for (t1, _, had) in &q.slams {
        let f = since(*t1);
        if *had && (0.0..5.0).contains(&f) {
            return Some(if f < 3.0 { (0.7, 1.16) } else { (1.08, 0.94) });
        }
    }
    let (t1, _, hit) = q.bloom?;
    let f = since(t1);
    if hit && (0.0..4.0).contains(&f) {
        return Some((0.74, 1.36));
    }
    let f = q.down.map(|d| since(d.0))?;
    (hit && (0.0..4.0).contains(&f)).then_some((1.4, 0.62))
}

/// The floor: the drop's shadow, the tap's rings.
pub(super) fn floor(s: &Scene, q: &Storm, arr: &mut Img<f32>) {
    let round = |at: W2, r: f64| -> Vec<P2> {
        (0..=36)
            .map(|i| {
                let a = TAU * f64::from(i) / 36.0;
                floor_at(s, [at[0] + r * dmath::cos(a), at[1] + r * dmath::sin(a)])
            })
            .collect()
    };
    if let Some((t1, at)) = q.tap {
        let age = s.t - t1;
        for i in 0..3 {
            let u = (age - 0.09 * f64::from(i)) / 0.75;
            if (0.0..1.0).contains(&u) {
                let mut sh = Sheet::new();
                for w in round(at, 0.5 + 7.0 * ease_out(u)).windows(2) {
                    sh.seg(w[0], w[1], if i == 0 { 3.0 } else { 2.0 }, LIGHT);
                }
                sh.lay(arr, |x, y| dither(x, y, 1.3 * (1.0 - u)));
            }
        }
    }
}

/// What is in the air.
pub(super) fn layers(s: &Scene, q: &Storm, out: &mut Vec<Layer>) {
    let v = clock(s, q);
    if v < 0.0 || v > DOWN + 1.0 || s.t > q.end + 0.4 {
        return;
    }
    let front = s.front();
    // the one drop: slow, all the way down the picture
    if v < PLIP {
        let top = hold::crown(s, &s.mine());
        let u = (v / PLIP).clamp(0.0, 1.0);
        let y = lerp(-40.0, top.1 - 19.0, u * (0.45 + 0.55 * u));
        let mut sh = Sheet::new();
        // the light it leaves behind it on its way
        for (x, a, b) in [(0.0, 34.0, 92.0), (-6.0, 40.0, 66.0), (6.0, 44.0, 78.0)] {
            let k = 0.4 + 0.6 * u;
            sh.seg((top.0 + x, y - b * k), (top.0 + x, y - a * k), 2.0, LIGHT);
        }
        cloud::drop(&mut sh, (top.0, y), 30.0);
        sh.outline(1, WHITE);
        sh.outline(1, INK);
        out.push(Layer::new(front - 0.2, sh));
    }
    if let Some(t1) = q.plip
        && (0.0..0.5).contains(&(s.t - t1))
    {
        let age = s.t - t1;
        let top = hold::crown(s, &s.mine());
        let mut sh = Sheet::new();
        for i in 0..12 {
            let a = PI * (1.0 + (i as f64 + 0.5) / 12.0);
            let q = 120.0 + 70.0 * rnd(i, 91);
            let p = (
                top.0 + dmath::cos(a) * q * age * 1.2,
                top.1 - 8.0 + dmath::sin(a) * q * age * 1.5 + 420.0 * age * age,
            );
            sh.dot(
                p,
                if age < 0.25 { 5 } else { 3 },
                if i % 2 == 0 { LIGHT } else { [0.0, 96.0, 240.0] },
            );
        }
        sh.outline(1, INK);
        out.push(Layer::new(front - 0.2, sh));
    }
    // the eight: each at its own depth, so that the enemy stands among them
    let eight = eight(s, q);
    if v < BLOOM {
        for c in eight {
            let z = see(s.cam, c.heart()).2;
            let mut sh = Sheet::new();
            c.draw(&mut sh, s.cam);
            sh.outline(1, INK);
            out.push(Layer::new(z, sh));
        }
    } else if !eight.is_empty() {
        // the flower lies under them both, each petal over the one before it all the way round
        let mut sh = Sheet::new();
        let petal = |i: usize| {
            let mut one = Sheet::new();
            eight[i].draw(&mut one, s.cam);
            one.outline(1, INK);
            one
        };
        for i in 0..eight.len() {
            sh.put(&petal(i));
        }
        if let (Some(at), Some(last)) = (q.curl.map(|c| c.1), eight.last()) {
            // the first over the last too, but only on that side of it
            let o = see(s.cam, to_world(at[0], at[1], 0.4)).0;
            let to = |c: &Canopy| {
                let p = see(s.cam, c.heart()).0;
                (p.0 - o.0, p.1 - o.1)
            };
            let (a, z) = (to(&eight[0]), to(last));
            let turn = |p: P2, q: P2| p.0 * q.1 - p.1 * q.0;
            let way = turn(a, z).signum();
            let first = petal(0);
            for y in 0..H as i64 {
                for x in 0..W as i64 {
                    if let Some(c) = first.get(x, y)
                        && turn(a, (x as f64 + 0.5 - o.0, y as f64 + 0.5 - o.1)) * way > 0.0
                    {
                        sh.set(x, y, c.map(f64::from));
                    }
                }
            }
        }
        let mut l = Layer::new(s.back() + 0.01, sh);
        l.solid = 1.0 - ((v - DOWN - 0.35) / 0.4).clamp(0.0, 1.0);
        out.push(l);
    }
    // the burst: rays and drops
    if let Some((t1, at, _)) = q.bloom {
        let age = s.t - t1;
        if (0.0..0.7).contains(&age) {
            let c = see(s.cam, to_world(at[0], at[1], 0.6)).0;
            let mut sh = Sheet::new();
            for i in 0..34 {
                let a = TAU * i as f64 / 34.0 + 0.3 * rnd(i, 92);
                let q = 190.0 + 190.0 * rnd(i, 93);
                let r = 30.0 + q * (1.0 - dmath::exp(-3.0 * age)) / 1.6;
                let p = (
                    c.0 + r * dmath::cos(a),
                    c.1 + 0.82 * r * dmath::sin(a) + 150.0 * age * age,
                );
                let n = if age < 0.3 {
                    6
                } else if age < 0.5 {
                    4
                } else {
                    2
                };
                sh.dot(p, n, [WHITE, [232.0, 40.0, 70.0], LIGHT, [0.0, 96.0, 240.0]][i % 4]);
            }
            sh.outline(1, INK);
            out.push(Layer::new(front - 0.05, sh));
        }
    }
}

/// The words over it.
pub(super) fn marks(s: &Scene, q: &Storm, sh: &mut Sheet) {
    let top = hold::crown(s, &s.mine());
    if let Some(t1) = q.plip
        && (0.0..0.55).contains(&(s.t - t1))
    {
        let b = s.mine();
        let hop = if s.t - t1 < 3.0 * F { 3.0 } else { 0.0 };
        let y = b.s.1 + b.rp + s.ring() + 20.0;
        // (an enemy that stands there moves the word aside, clear of its number)
        let e = s.theirs();
        let clear = e.rp + s.ring() + 40.0;
        let x = if s.foe.vis && (e.s.1 - y).abs() < e.rp + 14.0 && (e.s.0 - b.s.0).abs() < clear {
            e.s.0 + if e.s.0 > b.s.0 { -clear } else { clear }
        } else {
            b.s.0
        };
        sh.say("PLIP", (x, y - hop), 3, LIGHT);
    }
    let v = into(q, s.t);
    if (PLIP + 0.12..TAP).contains(&v) && s.t < q.end {
        sh.say("!", (top.0 - 26.0, top.1 - 16.0), 3, WHITE);
    }
}
