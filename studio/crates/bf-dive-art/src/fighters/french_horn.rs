//! French Horn, the fire-breather: a flame out of its bell, one out of somebody else's, a burning one that rolls over its
//! friends, and a little fire that doubles on every beat.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => flamethrower(fx, s, p, b),
        Slot::Lv2 => stopped_horn(fx, s, p, b),
        Slot::Lv3 => stop_drop_roll(fx, s, p, b),
        Slot::Low => flashover(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "fire" => floor_fire(fx, s, it, b),
        "alight" => alight(fx, s, it, b),
        "singed" => singed(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => blown_at(p, b, who),
        Slot::Lv2 => plugged(s, p, b, who),
        Slot::Lv3 => rolling(s, p, b, who),
        Slot::Low => in_the_sea(p, b, who),
    }
}

fn held(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let on = it.came.who.first() == Some(&who);
    match it.came.name.as_str() {
        "fire" => hot_feet(it, b, who),
        "alight" if on && b < it.goes => Body {
            tint: [1.12, 0.86, 0.72],
            roll: 4.0 * wave(2.0 * b),
            ..Body::SAME
        },
        "singed" if on => soot(0.45 * (1.0 - seg(b, it.goes, it.goes + 1.0))),
        _ => Body::SAME,
    }
}

// ---- what fire looks like

/// A flame from its edge to its heart.
const RIM: V3 = [240.0, 66.0, 24.0];
const BLAZE: V3 = [255.0, 142.0, 28.0];
const HEART: V3 = [255.0, 226.0, 96.0];
/// The smoke of it.
const BLACK: V3 = [70.0, 62.0, 78.0];
const COPPER: V3 = [206.0, 112.0, 66.0];

/// Black from the fire, `k` (0 to 1) of the way.
fn soot(k: f64) -> Body {
    Body {
        tint: [1.0 - 0.72 * k, 1.0 - 0.76 * k, 1.0 - 0.74 * k],
        ..Body::SAME
    }
}

/// One tongue of a flame on its page: its foot round `x`, `w` wide and `h` high, its tip `lean` to the side. It licks upward as
/// `phase` goes on.
fn tongue(x: f64, w: f64, h: f64, lean: f64, phase: f64) -> Vec<(f64, f64)> {
    /// How wide it is on its way up.
    const WIDE: [(f64, f64); 10] = [
        (-0.09, 0.30),
        (-0.05, 0.58),
        (0.02, 0.82),
        (0.11, 0.95),
        (0.24, 1.0),
        (0.40, 0.86),
        (0.56, 0.62),
        (0.72, 0.38),
        (0.87, 0.17),
        (1.0, 0.0),
    ];
    let mid = |v: f64| x + lean * v * v + 0.20 * w * v.max(0.0) * wave(0.85 * v - phase);
    let left = WIDE.iter().map(|&(v, k)| (mid(v) - 0.5 * w * k, v * h));
    let right = WIDE.iter().rev().skip(1).map(|&(v, k)| (mid(v) + 0.5 * w * k, v * h));
    left.chain(right).collect()
}

/// A flame standing at `at`, `w` wide and `h` high, its tips blown `lean` to the side: three tongues in three colours that
/// never keep still.
fn flame(fx: &mut Fx, at: P3, (w, h): (f64, f64), lean: f64, beat: f64, seed: u32) {
    if h < 9.0 || w < 6.0 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0));
    let tongues = [(-0.29, 0.50, 0.60), (0.30, 0.48, 0.54), (0.0, 0.68, 1.0)];
    for (k, high, col) in [(1.0, 1.0, RIM), (0.72, 0.74, BLAZE), (0.44, 0.46, HEART)] {
        for (i, (x, wide, tall)) in tongues.into_iter().enumerate() {
            let d = dice(seed, i as u64);
            let flick = 1.0 + 0.17 * wave((1.6 + 0.8 * d) * beat + 5.0 * d) + 0.08 * wave((4.3 + d) * beat + 3.0 * d);
            let foot = x * w * (0.5 + 0.5 * k);
            let one = tongue(
                foot,
                wide * w * k,
                tall * high * h * flick,
                lean * tall * high,
                1.7 * beat + d,
            );
            t.slab(&one, col).flat();
        }
    }
    // a lick that has torn itself loose
    let up_now = (1.3 * beat + dice(seed, 9)).rem_euclid(1.0);
    let side = if dice(seed, 8) < 0.5 { -1.0 } else { 1.0 };
    let (x, y) = (side * w * (0.16 + 0.12 * up_now) + lean, h * (0.86 + 0.5 * up_now));
    let r = 0.17 * w * (1.0 - up_now);
    if r > 2.5 {
        let lick: Vec<(f64, f64)> = tongue(x, r, 2.0 * r, 0.0, beat)
            .iter()
            .map(|q| (q.0, y + q.1))
            .collect();
        t.slab(&lick, BLAZE).flat();
    }
    fx.tool(t);
}

/// Square `q` burns, its flames `high` floor units, `k` (0 to 1) of them there: some behind whoever stands on it, some before.
fn burning(fx: &mut Fx, s: &Scene, q: Sq, high: f64, k: f64, b: f64, seed: u32) {
    if k <= 0.02 {
        return;
    }
    let (x, y) = s.at(q);
    let wide = k * (high / HIGH).clamp(0.3, 1.0);
    let left = 1.0 - s.t / s.beat + (s.t / s.beat).floor();
    let high = high * k * (1.0 + 0.16 * left * left);
    fx.scorch((x, y), 58.0 * wide.min(1.0), 0.95, u64::from(seed));
    fx.pool((x, y), 78.0 * wide.sqrt(), BLAZE, 0.85 * k.min(1.0));
    let side = 30.0 * wide * (dice(seed, 20) - 0.5);
    let (fat, tall) = (0.86 + 0.26 * dice(seed, 21), 0.82 + 0.42 * dice(seed, 22));
    flame(
        fx,
        up((x + side, y - 20.0 * wide), 4.0),
        (86.0 * wide * fat, high * tall),
        0.0,
        b,
        seed,
    );
    for (i, (far, near, w, h)) in [(-26.0, 24.0, 44.0, 0.52), (25.0, 32.0, 40.0, 0.42)]
        .into_iter()
        .enumerate()
    {
        let at = up((x + far * wide, y + near * wide), 3.0);
        let i = i as u32 + 1;
        flame(fx, at, (w * wide, h * high), 0.0, b + 0.35 * f64::from(i), seed + i);
    }
    fx.lit(up((x, y), 50.0), BLAZE, 0.9 * k, 85.0);
}

/// A brass bell out of whatever is at `at`, pointing toward `way`, `k` (0 to 1) of it out.
fn brass_bell(at: P3, way: P3, k: f64) -> Tool {
    let mut t = Tool::sized(Place::axis(at, way), 0.25 + 0.75 * k);
    t.oval((41.0, 0.0), 11.0, 35.0, [96.0, 52.0, 24.0]);
    t
}

/// The outside of that bell, over whatever is in it.
fn flare(t: &mut Tool) {
    t.slab(
        &[
            (-8.0, 9.0),
            (8.0, 11.0),
            (22.0, 17.0),
            (33.0, 26.0),
            (41.0, 37.0),
            (36.0, 18.0),
            (34.0, 0.0),
            (36.0, -18.0),
            (41.0, -37.0),
            (33.0, -26.0),
            (22.0, -17.0),
            (8.0, -11.0),
            (-8.0, -9.0),
        ],
        BRASS,
    )
    .metal();
}

/// Where the mouth of such a bell is.
fn mouth(at: P3, way: P3) -> P3 {
    Place::axis(at, way).point((44.0, 0.0))
}

/// The way over the floor at angle `ang`.
fn level(ang: f64) -> P3 {
    (dmath::cos(ang), dmath::sin(ang), 0.0)
}

/// Its middle's height at the edge of the ball of `who` toward angle `ang`.
fn rim(s: &Scene, who: usize, ang: f64) -> P3 {
    let (x, y, h) = s.mid(who);
    let (x, y) = polar((x, y), ang, 0.72 * MID);
    (x, y, h)
}

// ---- Flamethrower

/// When its bell comes out and when a little flame is lit at its mouth, when it draws in its breath, when the flame leaves the
/// bell, when that lets go and when its end is there.
const OUT: f64 = -3.05;
const LIT: f64 = -2.0;
const BREATH: f64 = -0.95;
const BLOWS: f64 = -0.32;
const LETS_GO: f64 = 0.55;
const GONE: f64 = 0.95;

fn blown_at(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        // it fills up, and then it is pressed back while it blows
        let full = ei(seg(b, BREATH, BLOWS)) * (1.0 - eo(seg(b, BLOWS, BLOWS + 0.2)));
        let blows = there(b, BLOWS, LETS_GO + 0.2, 0.2);
        return Body {
            squash: (1.0 + 0.18 * full - 0.06 * blows, 1.0 + 0.14 * full - 0.05 * blows),
            tint: [1.0 + 0.25 * full, 1.0 - 0.3 * full, 1.0 - 0.4 * full],
            roll: 2.5 * blows * wave(6.0 * b),
            ..Body::SAME
        };
    }
    if Some(who) != p.foe() || b < 0.0 {
        return Body::SAME;
    }
    let k = there(b, -0.01, 1.6, 0.5);
    let shakes = 1.0 - seg(b, 0.4, 1.1);
    Body {
        by: (5.0 * shakes * wave(7.0 * b), 0.0, 16.0 * hop(b, 0.0, 0.5)),
        roll: 9.0 * shakes * wave(5.0 * b),
        ..soot(0.85 * k)
    }
}

/// A fat jet of fire from `from` to `to`, its front `head` and its end `tail` of the way: round billows that grow as they fly.
fn jet(fx: &mut Fx, from: P3, to: P3, (tail, head): (f64, f64), fat: f64, b: f64, seed: u32) {
    if head - tail < 0.02 {
        return;
    }
    let way = (to.0 - from.0, to.1 - from.1, to.2 - from.2);
    let long = (way.0 * way.0 + way.1 * way.1 + way.2 * way.2).sqrt().max(1.0);
    let mut t = Tool::new(Place::axis(from, way));
    let n = (long / 17.0).clamp(9.0, 22.0) as u32;
    let wide = |u: f64| fat * (0.20 + 0.80 * u);
    for (k, col, until) in [(1.0, RIM, 1.0), (0.70, BLAZE, 0.96), (0.38, HEART, 0.88)] {
        let end = lerp(tail, head, until);
        t.taper(
            &[(tail * long, 0.0), (end * long, 0.0)],
            0.80 * k * wide(tail),
            0.74 * k * wide(end),
            col,
        )
        .flat();
        for i in 0..n {
            let d = |j: u64| dice(seed, 4 * u64::from(i) + j);
            let v = (f64::from(i) / f64::from(n) + 1.9 * b).rem_euclid(1.0);
            let u = lerp(tail, end, v);
            let r = wide(u) * (0.52 + 0.34 * d(0));
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let y = side * wide(u) * (0.40 + 0.22 * d(1));
            t.dot((u * long, k * y), k * r, col).flat();
        }
    }
    fx.tool(t);
}

fn flamethrower(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(aim) = p.told("flame") else { return };
    let (Some(&foe), Some(&on)) = (aim.who.first(), aim.sq.get(1)) else {
        return;
    };
    let (me, to) = (s.foot(p.who), s.at(on));
    let ang = angle(me, to);
    let at = rim(s, p.who, ang);
    let k = spring(seg(b, OUT, OUT + 0.5)) * (1.0 - ei(seg(b, GONE, GONE + 0.3)));
    if k > 0.02 {
        let mut bell = brass_bell(at, level(ang), k);
        flare(&mut bell);
        fx.tool(bell);
    }
    let from = mouth(at, level(ang));
    // (a little before it, so that the rim does not hide what burns there)
    let lips = (from.0 + 6.0 * dmath::cos(ang), from.1 + 20.0, from.2 + 2.0);
    if (LIT..BREATH).contains(&b) {
        let k = spring(seg(b, LIT, LIT + 0.4));
        fx.star(from, 20.0, GOLD, (b - LIT) * s.beat, u64::from(p.sn));
        flame(fx, lips, (26.0 * k, 38.0 * k), 0.0, b, p.sn);
        fx.lit(from, BLAZE, 0.5 * k, 60.0);
    }
    if (BREATH..BLOWS).contains(&b) {
        // sparks are sucked in, and a little flame waits at its mouth
        let u = seg(b, BREATH, BLOWS);
        for i in 0..7u32 {
            let d = |k: u64| dice(p.sn, 30 + 5 * u64::from(i) + k);
            let v = (u * 1.6 - 0.6 * d(0)).clamp(0.0, 1.0);
            if v > 0.0 && v < 1.0 {
                let far = 88.0 * (1.0 - ei(v));
                let q = polar((from.0, from.1), ang + 2.2 * (d(1) - 0.5), far);
                fx.glow(up(q, from.2 + 40.0 * (d(2) - 0.5) * (1.0 - v)), 13.0, HEART, 0.9);
            }
        }
        flame(fx, lips, (26.0 + 14.0 * u, 38.0 + 22.0 * u), 0.0, b, p.sn);
        fx.lit(from, BLAZE, 1.2 * u, 80.0);
    }
    if (BLOWS..GONE).contains(&b) {
        let head = eo(seg(b, BLOWS, 0.0));
        let tail = ei(seg(b, LETS_GO, GONE));
        let end = polar(to, ang + dmath::PI, 0.55 * MID);
        jet(fx, from, up(end, MID), (tail, head), 47.0, b, p.sn);
        for i in 0..5u32 {
            let u = lerp(tail, head, (f64::from(i) + 0.5) / 5.0);
            let q = between(from, up(end, MID), u);
            fx.glow(q, 60.0, BLAZE, 0.35);
        }
        fx.lit(from, BLAZE, 1.6, 90.0);
        fx.lit(up(to, 70.0), BLAZE, 2.2 * head, 130.0);
        fx.lane(me, to, 90.0 * head, BLAZE, 0.9);
    }
    if b >= 0.0 {
        // it wraps round the other one
        let k = spring(seg(b, 0.0, 0.3)) * (1.0 - ei(seg(b, 0.55, 1.15)));
        let foot = s.foot(foe);
        flame(
            fx,
            up((foot.0, foot.1 - 16.0), 0.0),
            (150.0 * k, 176.0 * k),
            16.0 * dmath::cos(ang),
            b,
            p.sn + 5,
        );
        for (i, x) in [-40.0_f64, 2.0, 42.0].into_iter().enumerate() {
            let y = foot.1 + 34.0 - 0.2 * x.abs();
            flame(
                fx,
                up((foot.0 + x, y), 0.0),
                (46.0 * k, 52.0 * k),
                10.0 * dmath::cos(ang),
                b + 0.3 * i as f64,
                p.sn + 6 + i as u32,
            );
        }
        let age = b * s.beat;
        fx.shock(foot, 118.0, seg(age, 0.0, 0.4), BLAZE);
        fx.flash(up(foot, 80.0), BLAZE, 2.0, 160.0, age);
        fx.embers(up(foot, 60.0), ang, age, 0.8, 16, 360.0, GOLD, u64::from(p.sn));
        for i in 0..5u32 {
            let d = |k: u64| dice(p.sn, 70 + 5 * u64::from(i) + k);
            let q = (foot.0 + 60.0 * (d(0) - 0.5), foot.1 - 10.0);
            let u = seg(b, 0.45 + 0.4 * d(1), 1.7 + 0.5 * d(1));
            fx.puff(
                up(q, 84.0 + 120.0 * u),
                30.0 + 12.0 * d(2),
                BLACK,
                u,
                u64::from(p.sn + i),
            );
        }
    }
}

/// The flame that dances on top of whoever is alight.
fn alight(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    if !s.there(on) || it.goes < 0.05 {
        return;
    }
    let out = b - it.goes;
    let k = spring(seg(b, 0.35, 0.9)) * (1.0 - ei(seg(out, 0.0, 0.35)));
    let (top, was) = (s.top(on), s.foot_at(on, s.t - 0.09));
    // it hangs back when that one moves
    let lean = (was.0 - top.0).clamp(-46.0, 46.0) * 1.1 + 9.0 * wave(0.5 * b);
    let dance = 1.0 + 0.14 * wave(b + 0.25);
    let (w, h) = (76.0 * k, 118.0 * k * dance);
    flame(fx, (top.0, top.1 - 16.0, top.2 - 34.0), (w, h), lean, b, it.id * 3 + 1);
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let at = (top.0 + 19.0 * side, top.1 + 14.0, top.2 - 22.0);
        let i = i as u32;
        flame(
            fx,
            at,
            (30.0 * k, 40.0 * k),
            0.45 * lean,
            b + 0.4 * f64::from(i),
            it.id * 3 + 2 + i,
        );
    }
    fx.lit(up((top.0, top.1), top.2 + 30.0), BLAZE, 1.1 * k, 90.0);
    if out > 0.0 {
        cloud(
            fx,
            up((top.0, top.1), top.2 + 6.0),
            30.0,
            5,
            BLACK,
            seg(out, 0.1, 1.2),
            it.id,
        );
    }
}

// ---- burning squares

/// How high the flames on a square stand after a while.
const HIGH: f64 = 84.0;

/// Every square that burns, from its beat on: they shoot up, burn on, and die down at the end.
fn floor_fire(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let doubles = it.came.n > 0.5;
    let first = (0.0, &it.came.sq);
    let more = it.all("spreads").map(|t| (t.b, &t.sq));
    for (wave_no, (lit, squares)) in std::iter::once(first).chain(more).enumerate() {
        // (the one that doubles leaps ahead, so that it stands there on the beat, and it starts as a very small one)
        let from = if doubles && wave_no > 0 { lit - 0.3 } else { lit };
        if b < from {
            continue;
        }
        let tall = match wave_no {
            _ if !doubles => 1.0 + 0.55 * hop(b, lit - 0.2, lit + 0.9),
            0 => lerp(0.42, 1.0, eo(seg(b, 0.9, 3.2))),
            1 => lerp(0.55, 1.0, eo(seg(b, lit + 0.9, 3.2))),
            2 => lerp(0.72, 1.0, eo(seg(b, lit + 0.8, 3.2))),
            _ => 1.0 + 0.75 * (1.0 - seg(b, lit + 0.7, lit + 2.4)),
        };
        for (i, &q) in squares.iter().enumerate() {
            let taken = it.all("out").find(|t| t.b + 1e-6 >= lit && t.sq.contains(&q));
            if taken.is_some_and(|t| b >= t.b) {
                continue;
            }
            let seed = it.id * 41 + 7 * (wave_no * 8 + i) as u32;
            let late = 0.12 * dice(seed, 30);
            let up_now = spring(seg(b, from, from + 0.55 + late));
            let late = 0.6 * dice(seed, 31);
            let down = seg(b, it.goes + late, it.goes + 0.7 + late);
            burning(
                fx,
                s,
                q,
                HIGH * tall * (1.0 - 0.6 * down),
                up_now * (1.0 - ei(down)),
                b,
                seed,
            );
            let foot = s.at(q);
            fx.embers(
                up(foot, 12.0),
                -dmath::PI / 2.0,
                (b - from) * s.beat,
                0.6,
                4,
                240.0,
                GOLD,
                u64::from(seed),
            );
            // smoke as it dies
            let u = seg(b, it.goes + 0.75 + late, it.goes + 1.85 + late);
            fx.puff(
                up((foot.0, foot.1 - 8.0), 14.0 + 70.0 * u),
                30.0,
                BLACK,
                u,
                u64::from(seed),
            );
            fx.scorch(
                foot,
                50.0,
                0.7 * down * (1.0 - seg(b, it.goes + 1.0, it.goes + 1.9)),
                u64::from(seed),
            );
        }
    }
    if doubles {
        marshmallow(fx, s, it, b);
    }
    // whoever steps in
    for t in it.all("burns") {
        let (Some(&who), Some(&q)) = (t.who.first(), t.sq.first()) else {
            continue;
        };
        let (foot, u) = (s.at(q), b - t.b);
        if !(0.0..1.2).contains(&u) {
            continue;
        }
        let at = if s.there(who) { s.foot(who) } else { foot };
        fx.blow(
            up((at.0, at.1 + 20.0), 22.0),
            None,
            BLAZE,
            0.75,
            u * s.beat,
            u64::from(it.id) + who as u64,
        );
        let k = there(u, 0.0, 0.9, 0.22);
        flame(
            fx,
            up((at.0, at.1 - 14.0), 0.0),
            (104.0 * k, 150.0 * k),
            0.0,
            b,
            it.id + 77,
        );
        for x in [-30.0, 30.0] {
            flame(
                fx,
                up((at.0 + x, at.1 + 32.0), 0.0),
                (40.0 * k, 52.0 * k),
                0.0,
                b + 0.01 * x,
                it.id + 78,
            );
        }
    }
}

/// The Horn stands in the middle of it, quite comfortable, and holds a marshmallow into the nearest flames.
fn marshmallow(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    /// From when until when, counted from the first little flame.
    const TIME: (f64, f64) = (5.0, 7.7);
    let k = spring(seg(b, TIME.0, TIME.0 + 0.45)) * (1.0 - ei(seg(b, TIME.1 - 0.3, TIME.1)));
    if k <= 0.05 || b >= TIME.1 || !s.there(it.by) {
        return;
    }
    let me = s.foot(it.by);
    let burns = it
        .came
        .sq
        .iter()
        .chain(it.all("spreads").flat_map(|t| &t.sq))
        .map(|&q| s.at(q));
    // (to its left or its right, where it is seen)
    let good = |q: &(f64, f64)| {
        let far = dist(me, *q);
        (60.0..150.0).contains(&far) && (q.0 - me.0).abs() > 60.0
    };
    let to = burns
        .filter(good)
        .min_by(|p, q| (p.1 - me.1).abs().total_cmp(&(q.1 - me.1).abs()));
    let side = to.map_or(1.0, |q| (q.0 - me.0).signum());
    let from = (me.0 + 0.6 * MID * side, me.1 + 30.0, 40.0);
    let tip = (94.0 * side * k, 38.0 * k + 4.0 * wave(0.5 * b));
    let toast = seg(b, TIME.0 + 0.5, TIME.1 - 0.7);
    // along the stick, and up from it
    let long = dmath::hypot(tip.0, tip.1).max(1.0);
    let (dx, dy) = (tip.0 / long, tip.1 / long);
    let at = |a: f64, u: f64| (tip.0 + a * dx - u * side * dy, tip.1 + a * dy + u * side * dx);
    const STICK: V3 = [128.0, 80.0, 46.0];
    const SOFT: V3 = [255.0, 250.0, 246.0];
    const CRUST: V3 = [178.0, 100.0, 44.0];
    let mut t = Tool::new(Place::facing(from, 0.0));
    t.rod((0.0, 0.0), at(0.0, 0.0), 3.4, STICK);
    // a fat white barrel with round corners, brown below, where the fire is
    let barrel = [
        (12.0, 19.0),
        (-10.0, 20.0),
        (-17.0, 16.0),
        (-19.0, 8.0),
        (-19.0, -8.0),
        (-17.0, -16.0),
        (-10.0, -20.0),
        (12.0, -19.0),
    ];
    t.slab(
        &barrel.map(|(a, u)| at(a, u)),
        mix(SOFT, [250.0, 206.0, 140.0], 0.8 * toast),
    )
    .flat();
    let below = [
        (12.0, -19.0),
        (12.0, -7.0),
        (-4.0, -8.0),
        (-19.0, -6.0),
        (-17.0, -16.0),
        (-10.0, -20.0),
    ];
    t.slab(&below.map(|(a, u)| at(a, u)), mix([226.0, 208.0, 222.0], CRUST, toast))
        .flat();
    // its end, with a toasted edge, and the stick's point out of it
    let end = |r: f64| -> Vec<(f64, f64)> {
        let round = |i: i32| dmath::TAU * f64::from(i) / 14.0;
        (0..14)
            .map(|i| at(12.0 + 7.5 * r * dmath::cos(round(i)), 19.0 * r * dmath::sin(round(i))))
            .collect()
    };
    t.slab(&end(1.0), mix([240.0, 226.0, 234.0], CRUST, toast))
        .flat()
        .slab(&end(0.78), mix(SOFT, [255.0, 226.0, 172.0], 0.7 * toast))
        .flat()
        .rod(at(12.0, 0.0), at(27.0, 0.0), 3.0, STICK);
    fx.tool(t);
}

/// Whoever steps into the fire jumps, black from below.
fn hot_feet(it: &Stay, b: f64, who: usize) -> Body {
    let steps = it.all("burns").filter(|t| t.who.first() == Some(&who));
    steps.fold(Body::SAME, |all, t| {
        let u = b - t.b;
        let k = there(u, 0.0, 1.0, 0.15);
        all.and(Body {
            by: (0.0, 0.0, 44.0 * hop(u, 0.0, 0.45) + 18.0 * hop(u, 0.45, 0.8)),
            roll: 12.0 * k * wave(3.0 * u),
            ..soot(0.6 * k)
        })
    })
}

// ---- STOPPED HORN

/// When the glove is in the bell, when it starts to blow, and when the glove pops out again.
const IN: f64 = -2.0;
const PUFFS: f64 = -1.0;
const POPS: f64 = 1.0;
/// When the flame out of the other one's bell stops.
const STOPS: f64 = 1.15;

/// Which way its own bell points: up and a little to the right.
const PLUG: P3 = (0.5, 0.0, 0.87);

fn plugged(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(aim) = p.told("flame") else { return Body::SAME };
    let whose = aim.who.first().copied();
    if who == p.who {
        // thump, in it goes; then it swells and swells, and nothing comes out
        let thump = hop(b, IN - 0.03, IN + 0.4);
        let full = 0.72 * eo(seg(b, PUFFS - 0.3, PUFFS + 0.3)) + 0.28 * seg(b, PUFFS + 0.3, -0.05);
        let full = full * (1.0 - eo(seg(b, 0.0, 0.25)));
        let puffs = 0.7 * there(b, PUFFS - 0.3, 0.0, 0.1) * full;
        return Body {
            squash: (1.0 + 0.16 * thump, 1.0 - 0.18 * thump),
            scale: 1.0 + 0.42 * full - 0.10 * hop(b, 0.05, 0.5) + 0.08 * hop(b, POPS, POPS + 0.35),
            tint: [1.0 + 0.35 * full, 1.0 - 0.92 * full, 1.0 - 0.94 * full],
            roll: 7.0 * puffs * wave(7.0 * b),
            ..Body::SAME
        };
    }
    let (Some(&at), Some(&to)) = (aim.sq.first(), aim.sq.get(1)) else {
        return Body::SAME;
    };
    let ang = angle(s.at(at), s.at(to));
    if Some(who) == whose {
        // it trembles, and is thrown back by what comes out of it
        let shivers = seg(b, PUFFS - 0.2, -0.1) * (1.0 - seg(b, 0.0, 0.1));
        let blows = there(b, -0.02, STOPS + 0.2, 0.12);
        let (x, y) = polar((0.0, 0.0), ang, -17.0 * blows);
        return Body {
            by: (
                x + 5.0 * shivers * wave(8.0 * b),
                y,
                3.0 * shivers * wave(11.0 * b).abs(),
            ),
            roll: (6.0 * shivers + 5.0 * blows) * wave(6.0 * b),
            squash: (1.0 + 0.10 * shivers, 1.0 - 0.06 * shivers),
            ..soot(0.75 * there(b, 0.0, 3.0, 0.8))
        };
    }
    let roasted = p.blows.iter().any(|h| h.who == who);
    if !roasted {
        return Body::SAME;
    }
    let k = there(b, 0.0, 2.4, 0.5);
    let (x, y) = polar((0.0, 0.0), ang, 13.0 * there(b, 0.0, 1.2, 0.25));
    Body {
        by: (x, y, 22.0 * hop(b, 0.0, 0.45)),
        roll: 10.0 * there(b, 0.0, 1.1, 0.2) * wave(4.0 * b),
        ..soot(0.9 * k)
    }
}

fn stopped_horn(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(aim) = p.told("flame") else { return };
    let (Some(&foe), Some(&from), Some(&to)) = (aim.who.first(), aim.sq.first(), aim.sq.get(1)) else {
        return;
    };
    // its own bell, and the copper glove that goes into it up to the wrist
    let out = seg(b, -3.6, -3.1) * (1.0 - seg(b, 1.7, 2.1));
    if out > 0.0 {
        let (x, y, h) = s.mid(p.who);
        let r = s.ball(p.who).map_or(MID, |q| q.1);
        let at = (x + 0.34 * r, y, h + 0.62 * r);
        let mut t = brass_bell(at, PLUG, spring(out) * if b > 1.7 { out } else { 1.0 });
        let far = if b < IN {
            220.0 * (1.0 - ei(seg(b, -2.9, IN)))
        } else {
            260.0 * eo(seg(b, POPS, POPS + 0.7)) - 9.0 * hop(b, IN, IN + 0.3)
        };
        if b > -2.9 && b < POPS + 0.7 {
            glove(&mut t, 38.0 + far);
        }
        flare(&mut t);
        fx.tool(t);
        let lid = mouth(at, PLUG);
        fx.star(lid, 40.0, GOLD, (b - IN) * s.beat, u64::from(p.sn));
        cloud(fx, lid, 34.0, 6, SMOKE, seg(b, POPS, POPS + 0.8), p.sn + 3);
        // it whistles out at the edges: that is all that comes out here
        let hisses = there(b, PUFFS + 0.1, 0.1, 0.15);
        for i in 0..6u32 {
            let u = (2.5 * b + f64::from(i) / 6.0).rem_euclid(1.0);
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let q = (lid.0 + side * (24.0 + 46.0 * u), lid.1, lid.2 - 6.0 + 10.0 * u);
            fx.puff(q, 12.0 * hisses, WHITE, u, u64::from(p.sn + i));
        }
    }
    let (me, here, there_at) = (s.foot(p.who), s.at(from), s.at(to));
    // the breath runs under the boards from one to the other
    let runs = seg(b, PUFFS + 0.1, -0.05);
    if runs > 0.0 && b < 0.4 {
        let left = 1.0 - seg(b, 0.0, 0.4);
        let head = along(me, here, runs);
        fx.floor().line(me, head, 20.0, [60.0, 20.0, 22.0], 0.5 * left);
        fx.light().line(me, head, 13.0, RIM, 0.75 * left);
        fx.light().line(me, head, 6.0, HEART, 0.6 * left);
        if b < 0.0 {
            fx.pool(head, 60.0, BLAZE, 1.3);
            fx.lit(up(head, 20.0), BLAZE, 1.0, 70.0);
        }
    }
    let ang = angle(here, there_at);
    let bell_out = spring(seg(b, PUFFS - 0.1, PUFFS + 0.35)) * (1.0 - ei(seg(b, 2.0, 2.4)));
    let at = rim(s, foe, ang);
    if s.there(foe) && bell_out > 0.02 {
        let swells = 1.0 + 0.22 * ei(seg(b, -0.6, -0.04)) * (1.0 - seg(b, 0.0, 0.12));
        let mut bell = brass_bell(at, level(ang), bell_out * swells);
        flare(&mut bell);
        fx.tool(bell);
    }
    // it smokes already
    for i in 0..5u32 {
        let u = (1.6 * b + f64::from(i) / 5.0).rem_euclid(1.0);
        let k = there(b, PUFFS + 0.1, 0.05, 0.2);
        let (x, y, h) = mouth(at, level(ang));
        fx.puff((x, y, h + 10.0 + 60.0 * u), 17.0 * k, BLACK, u, u64::from(p.sn * 3 + i));
    }
    if b < -0.12 {
        return;
    }
    // and out of that one comes the flame
    let long = {
        let steps = (there_at.0 - here.0).abs().max((there_at.1 - here.1).abs()) / Geo::SQ;
        3.0 * dist(here, there_at) / steps.max(1.0)
    };
    let from = mouth(at, level(ang));
    let reach = (long - 0.72 * MID - 44.0 + 30.0).max(80.0);
    let grows = eo(seg(b, -0.12, 0.04));
    let ends = ei(seg(b, STOPS - 0.4, STOPS));
    lance(fx, from, level(ang), reach, (ends, grows), b, p.sn);
    if b < STOPS {
        let end = polar(here, ang, long);
        fx.lane(here, end, 96.0, BLAZE, 1.0 * (1.0 - ends));
        for i in 0..4u32 {
            let q = along(here, end, (f64::from(i) + 0.8) / 4.0);
            fx.glow(up(q, MID), 66.0, BLAZE, 0.4 * (1.0 - ends));
            fx.lit(up(q, 60.0), BLAZE, 1.5 * (1.0 - ends), 95.0);
        }
    }
    let age = b * s.beat;
    fx.star(from, 62.0, BLAZE, age, u64::from(p.sn));
    fx.flash(from, BLAZE, 2.4, 190.0, age);
    for hit in p.blows.iter().filter(|h| h.who != foe) {
        let (at, way) = s.side(hit.who, here);
        fx.blow(
            at,
            Some(way),
            BLAZE,
            0.9,
            (b - hit.b) * s.beat,
            u64::from(p.sn) + hit.who as u64,
        );
    }
    // the last ring of black smoke, puff by puff: it floats up and away, wider and thinner
    if let Some(u) = after(b, STOPS + 0.1, 2.0) {
        let c = polar((from.0, from.1), ang, 18.0 + 70.0 * eo(u));
        let room = (headroom(s, up(c, 0.0)) - from.2 - 50.0).clamp(20.0, 120.0);
        let c = behind(up(c, from.2 + room * (0.4 * u + 0.6 * u * u)), -46.0);
        // (seen from the side it is narrow, from before or behind it is round)
        let (co, si) = (dmath::cos(ang), dmath::sin(ang));
        let wide = lerp(0.5, 1.0, si.abs());
        let r = 17.0 + 30.0 * eo(u);
        for i in 0..14u32 {
            let a = dmath::TAU * f64::from(i) / 14.0 + 0.6 * u;
            let (x, y) = (wide * r * dmath::cos(a), r * dmath::sin(a));
            let (x, y) = (x * co + y * si, 0.707 * (y * co - x * si));
            let puff = 15.0 + 4.0 * dice(p.sn, u64::from(300 + i));
            let seed = u64::from(p.sn * 5 + i);
            fx.puff(moved(c, (x, -y, y)), puff, BLACK, 0.1 + 0.6 * u + 0.28 * u * u, seed);
        }
    }
}

/// A copper glove on the page of a bell, its fingers down into it, the end of its palm at `x`.
fn glove(t: &mut Tool, x: f64) {
    const DARK: V3 = [142.0, 70.0, 44.0];
    for y in [-15.0, -5.0, 5.0, 15.0] {
        t.rod((x + 12.0, y), (x - 26.0, 0.8 * y), 6.2, COPPER);
    }
    t.rod((x + 26.0, 20.0), (x + 2.0, 33.0), 7.4, COPPER)
        .slab(
            &[(x + 2.0, -22.0), (x + 2.0, 22.0), (x + 36.0, 20.0), (x + 36.0, -20.0)],
            COPPER,
        )
        .slab(
            &[(x + 34.0, -23.0), (x + 34.0, 23.0), (x + 72.0, 31.0), (x + 72.0, -31.0)],
            DARK,
        )
        .rod((x + 36.0, -22.0), (x + 36.0, 22.0), 4.0, GOLD)
        .rod((x + 72.0, -30.0), (x + 72.0, 30.0), 5.0, mix(COPPER, WHITE, 0.25));
}

/// A long hard flame under pressure from `from` toward `way`, white-blue where it comes out and forked at its end; as much of it
/// as `(ends, grows)` say, from where to where.
fn lance(fx: &mut Fx, from: P3, way: P3, long: f64, (ends, grows): (f64, f64), b: f64, seed: u32) {
    if grows - ends < 0.03 {
        return;
    }
    let mut t = Tool::new(Place::axis(from, way));
    let (x0, x1) = (long * ends, long * grows);
    /// How wide it is along its way.
    const WIDE: [(f64, f64); 9] = [
        (0.0, 11.0),
        (0.10, 22.0),
        (0.22, 30.0),
        (0.34, 32.0),
        (0.46, 39.0),
        (0.58, 41.0),
        (0.70, 48.0),
        (0.80, 47.0),
        (0.88, 42.0),
    ];
    for (k, until, col) in [
        (1.0, 1.0, RIM),
        (0.70, 0.88, BLAZE),
        (0.42, 0.72, HEART),
        (0.26, 0.34, [206.0, 236.0, 255.0]),
    ] {
        let x = |u: f64| lerp(x0, x1, u * until);
        let edge = |side: f64| {
            WIDE.iter().enumerate().map(move |(i, &(u, w))| {
                let rolls = 1.0 + 0.17 * wave(2.3 * u - 3.4 * b + 0.25 * side + 0.02 * i as f64);
                (x(u), side * k * w * rolls)
            })
        };
        // three forks at its end
        let tip = |i: u64, far: f64| x(far * (1.0 + 0.10 * wave(3.1 * b + dice(seed, i))));
        let mut pts: Vec<(f64, f64)> = edge(1.0).collect();
        pts.extend([
            (tip(1, 1.02), k * 40.0),
            (x(0.86), k * 21.0),
            (tip(2, 1.16), k * 4.0),
            (x(0.87), k * -15.0),
            (tip(3, 1.05), k * -37.0),
        ]);
        pts.extend(edge(-1.0).collect::<Vec<_>>().into_iter().rev());
        t.slab(&pts, col).flat();
    }
    // licks along its edges
    for i in 0..8u32 {
        let v = (f64::from(i) / 8.0 + 1.3 * b).rem_euclid(1.0);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let x = lerp(x0, x1, 0.12 + 0.76 * v);
        let y = side * lerp(16.0, 40.0, v);
        t.slab(
            &[(x - 15.0, y * 0.8), (x + 30.0, y + side * 21.0), (x + 17.0, y * 0.8)],
            RIM,
        )
        .flat();
    }
    fx.tool(t);
}

// ---- STOP DROP ROLL

/// When it is on fire, when it falls, when it rolls off.
const STOP: f64 = -3.0;
const DROP: f64 = -2.0;
const ROLL: f64 = -1.0;

/// The way of the one who rolls.
struct Rolls {
    from: (f64, f64),
    /// Where it crashes on the big beat.
    hits: (f64, f64),
    end: (f64, f64),
    /// When it lies still.
    still: f64,
}

impl Rolls {
    fn of(s: &Scene, p: &Played) -> Option<(Rolls, usize)> {
        let t = p.told("roll")?;
        let (&from, &end) = (t.sq.first()?, t.sq.get(1)?);
        let (from, end) = (s.at(from), s.at(end));
        let (hits, still) = match t.sq.get(2).map(|&q| s.at(q)) {
            // it strikes the first one, and goes on over it
            Some(q) => {
                let far = dist(from, q).max(1.0);
                (along(from, q, (far - 1.7 * MID).max(0.0) / far), 0.9)
            }
            None => (end, 0.0),
        };
        Some((Rolls { from, hits, end, still }, *t.who.first()?))
    }

    /// Where it is at beat `b`, and how far it has come.
    fn at(&self, b: f64) -> ((f64, f64), f64) {
        let far = dist(self.from, self.hits);
        if b <= 0.0 {
            let u = seg(b, ROLL, 0.0);
            let u = 0.35 * u + 0.65 * u * u;
            return (along(self.from, self.hits, u), far * u);
        }
        let u = eo(seg(b, 0.06, self.still.max(0.1)));
        (along(self.hits, self.end, u), far + dist(self.hits, self.end) * u)
    }
}

fn rolling(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        let blows = hop(b, STOP - 0.9, STOP - 0.1);
        return Body {
            squash: (1.0 + 0.16 * blows, 1.0 + 0.10 * blows),
            tint: [1.0 + 0.25 * blows, 1.0 - 0.25 * blows, 1.0 - 0.35 * blows],
            ..Body::SAME
        };
    }
    let Some((way, rolls)) = Rolls::of(s, p) else {
        return Body::SAME;
    };
    if who != rolls {
        // bowled over: up it goes, head over heels
        let Some(hit) = p.blows.iter().find(|h| h.who == who) else {
            return Body::SAME;
        };
        let u = seg(b, hit.b, hit.b + 1.0);
        let side = if way.end.0 >= way.from.0 { 1.0 } else { -1.0 };
        let land = hop(b, hit.b + 0.95, hit.b + 1.3);
        return Body {
            by: (0.0, 0.0, if b < hit.b { 0.0 } else { 118.0 * bump(u) }),
            roll: 720.0 * side * eo(u) * f64::from(u8::from(u < 1.0)),
            squash: (1.0 + 0.2 * land, 1.0 - 0.24 * land),
            ..Body::SAME
        };
    }
    if b < STOP {
        return Body::SAME;
    }
    // (the rules have it at one end of its way or the other: it is wherever this says)
    let ((x, y), far) = way.at(b);
    let bare = s.foot(who);
    let side = if (way.end.0 - way.from.0).abs() > 1.0 {
        (way.end.0 - way.from.0).signum()
    } else {
        1.0
    };
    // stiff as a post, then flat on its side, and off it rolls
    let post = there(b, STOP, DROP - 0.1, 0.18);
    let falls = ei(seg(b, DROP - 0.28, DROP));
    let flat = falls * (1.0 - seg(b, ROLL - 0.12, ROLL + 0.2));
    let bounce = 22.0 * hop(b, DROP, DROP + 0.38) + 7.0 * hop(b, DROP + 0.38, DROP + 0.62);
    let over = 34.0 * hop(b, 0.02, 0.62) * f64::from(u8::from(way.still > 0.0));
    let thud = hop(b, way.still - 0.03, way.still + 0.4);
    let turns = 90.0 * falls + far / (dmath::TAU * MID) * 360.0;
    let up_again = eo(seg(b, way.still + 0.5, way.still + 1.1));
    let left = (turns / 360.0).round() * 360.0;
    Body {
        by: (x - bare.0 + 2.0 * post * wave(9.0 * b), y - bare.1, bounce + over),
        roll: side * lerp(turns, left, up_again),
        squash: (
            (1.0 - 0.16 * post) * (1.0 + 0.22 * flat) * (1.0 - 0.18 * thud),
            (1.0 + 0.20 * post) * (1.0 - 0.30 * flat) * (1.0 + 0.10 * thud),
        ),
        ..soot(0.72 * seg(b, STOP, STOP + 0.5) * (1.0 - seg(b, way.still + 1.4, way.still + 2.6)))
    }
}

fn stop_drop_roll(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((way, rolls)) = Rolls::of(s, p) else { return };
    let ang = angle(s.foot(p.who), way.from);
    // it spits one ball of fire
    let k = spring(seg(b, -4.0, -3.7)) * (1.0 - ei(seg(b, -2.6, -2.3)));
    let at = rim(s, p.who, ang);
    if k > 0.02 && b < -2.3 {
        let mut bell = brass_bell(at, level(ang), k);
        flare(&mut bell);
        fx.tool(bell);
    }
    let from = mouth(at, level(ang));
    let flies = (STOP - 0.55, STOP);
    if (flies.0..flies.1).contains(&b) {
        let fly = Throw::new(from, up(way.from, MID), 34.0);
        let u = seg(b, flies.0, flies.1);
        let (q, way) = (fly.at(u), fly.way(u));
        let mut ball = Tool::new(Place::axis(q, way));
        for (k, col) in [(1.0, RIM), (0.68, BLAZE), (0.40, HEART)] {
            let tail = |x: f64, y: f64| (x * k, y * k + 5.0 * wave(3.0 * b + 0.01 * x));
            ball.taper(
                &[tail(-104.0, 0.0), tail(-52.0, 3.0), (0.0, 0.0)],
                2.0 * k,
                26.0 * k,
                col,
            )
            .flat()
            .taper(&[tail(-74.0, 24.0), tail(-30.0, 15.0)], 2.0 * k, 12.0 * k, col)
            .flat()
            .taper(&[tail(-66.0, -26.0), tail(-28.0, -15.0)], 2.0 * k, 12.0 * k, col)
            .flat()
            .dot((3.0, 0.0), 31.0 * k, col)
            .flat();
        }
        fx.tool(ball);
        fx.glow(fly.at(u), 80.0, BLAZE, 0.7);
        fx.lit(fly.at(u), BLAZE, 1.6, 100.0);
    }
    if b < STOP {
        return;
    }
    let foot = way.from;
    let age = (b - STOP) * s.beat;
    fx.star(up(foot, MID + 16.0), 70.0, BLAZE, age, u64::from(p.sn));
    fx.flash(up(foot, 90.0), BLAZE, 1.8, 150.0, age);
    let (now, _) = way.at(b);
    if b < DROP {
        // one tall flame
        let k = spring(seg(b, STOP, STOP + 0.35));
        let falls = ei(seg(b, DROP - 0.28, DROP));
        let tall = lerp(230.0, 90.0, falls);
        flame(
            fx,
            up((foot.0, foot.1 - 18.0), 0.0),
            (112.0 * k, tall * k),
            60.0 * falls,
            b,
            p.sn,
        );
        for x in [-31.0, 31.0] {
            flame(
                fx,
                up((foot.0 + x, foot.1 + 32.0), 0.0),
                (46.0 * k, 66.0 * k),
                0.0,
                b + 0.01 * x,
                p.sn + 1,
            );
        }
    } else if b < 0.06 {
        // bump; then it burns low, and trails its fire behind it as it rolls
        let speed = seg(b, ROLL, -0.3);
        let back = if (way.end.0 - way.from.0).abs() > 1.0 {
            -(way.end.0 - way.from.0).signum()
        } else {
            0.0
        };
        flame(
            fx,
            up((now.0, now.1 - 18.0), 0.0),
            (lerp(128.0, 100.0, speed), lerp(96.0, 118.0, speed)),
            92.0 * back * speed,
            b,
            p.sn,
        );
        for x in [-34.0, 34.0] {
            flame(
                fx,
                up((now.0 + x, now.1 + 32.0), 0.0),
                (44.0, 40.0),
                50.0 * back * speed,
                b + 0.01 * x,
                p.sn + 2,
            );
        }
        for i in 1..=6u32 {
            // (licks it leaves in the air behind it, smaller and smaller)
            let then = b - 0.085 * f64::from(i);
            if then > ROLL {
                let (q, _) = way.at(then);
                let left = 1.0 - f64::from(i) / 7.0;
                flame(
                    fx,
                    up((q.0, q.1 + 4.0), 0.0),
                    (66.0 * left, 84.0 * left),
                    46.0 * back,
                    b + f64::from(i),
                    p.sn + 10 + i,
                );
            }
        }
    }
    if let Some(u) = after(b, DROP, 0.8) {
        fx.dust(foot, 92.0, u, u64::from(p.sn));
        fx.shock(foot, 112.0, 1.3 * u, SMOKE);
    }
    fx.lit(up(now, 60.0), BLAZE, 1.7 * (1.0 - seg(b, 0.0, 0.3)), 120.0);
    if b < 0.0 {
        return;
    }
    // STRIKE: into the first one, or into the edge
    let struck = way.still > 0.0;
    let goes = angle(way.from, way.end);
    let front = polar(way.hits, goes, if struck { 0.85 * MID } else { 0.9 * MID });
    let hit = b * s.beat;
    // (before the two balls, so that they do not hide it)
    let star = (front.0, front.1 + 46.0, MID + 34.0);
    fx.blow(star, Some(goes), BLAZE, 1.6, hit, u64::from(p.sn) + 1);
    fx.shock(front, 150.0, seg(hit, 0.0, 0.45), GOLD);
    fx.chips(up(front, MID), Some(goes), hit, 0.8, 10, 330.0, BLACK, u64::from(p.sn));
    for i in 0..4u32 {
        let way = goes + 1.2 * (f64::from(i) - 1.5);
        fx.embers(up(front, MID), way, hit, 0.8, 8, 420.0, GOLD, u64::from(p.sn + i));
    }
    if struck {
        for (i, h) in p.blows.iter().filter(|h| h.who != rolls).enumerate().skip(1) {
            let at = p
                .told("roll")
                .and_then(|t| t.sq.get(2 + i))
                .map_or(way.end, |&q| s.at(q));
            fx.blow(
                up(at, MID),
                Some(goes),
                BLAZE,
                1.0,
                (b - h.b) * s.beat,
                u64::from(p.sn) + 3,
            );
        }
        let stops = (b - way.still) * s.beat;
        fx.dust(way.end, 60.0, seg(b, way.still, way.still + 0.7), u64::from(p.sn));
        fx.star(up(polar(way.end, goes, MID), 24.0), 28.0, GOLD, stops, 5);
    }
    // its own fire is out: it only smokes
    for i in 0..8u32 {
        let d = |k: u64| dice(p.sn, 90 + 4 * u64::from(i) + k);
        let from = 0.12 + 0.24 * f64::from(i);
        let u = seg(b, from, from + 1.1);
        let (q, _) = way.at(from);
        let q = (q.0 + 26.0 * (d(0) - 0.5), q.1 - 6.0);
        fx.puff(up(q, 62.0 + 84.0 * u), 24.0 + 9.0 * d(1), BLACK, u, u64::from(p.sn + i));
    }
}

/// Whoever was bowled over burns on its sides and its crown, until its turn.
fn singed(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    if !s.there(on) || it.goes < 0.05 {
        return;
    }
    let k = spring(seg(b, 0.0, 0.4)) * (1.0 - ei(seg(b, it.goes, it.goes + 0.4)));
    let (x, y, h) = s.mid(on);
    let was = s.mid_at(on, s.t - 0.08);
    let lean = (was.0 - x).clamp(-40.0, 40.0);
    flame(
        fx,
        (x, y - 20.0, h - 44.0),
        (124.0 * k, 128.0 * k),
        lean,
        b,
        it.id * 5 + 1,
    );
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        flame(
            fx,
            (x + 33.0 * side, y + 26.0, h - 40.0),
            (40.0 * k, 50.0 * k),
            lean + 4.0 * side,
            b + 0.4 * side,
            it.id * 5 + 2 + i as u32,
        );
    }
    fx.lit((x, y, h + 40.0), BLAZE, 1.1 * k, 90.0);
    cloud(
        fx,
        (x, y, h + 40.0),
        34.0,
        5,
        BLACK,
        seg(b, it.goes + 0.1, it.goes + 1.2),
        it.id,
    );
}

// ---- FLASHOVER

/// How long whoever the fire has reached hops about in it, beats.
const HOPS: f64 = 2.0;

fn in_the_sea(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        // it flicks a spark over, and then it only watches
        let flicks = hop(b, -4.0, -3.4);
        return Body {
            squash: (1.0 + 0.12 * flicks, 1.0 - 0.14 * flicks),
            ..Body::SAME
        };
    }
    let Some(hit) = p.blows.iter().find(|h| h.who == who) else {
        return Body::SAME;
    };
    let u = b - hit.b;
    if u < 0.0 {
        return Body::SAME;
    }
    let k = there(u, -0.01, HOPS + 0.6, 0.6);
    let hops = 54.0 * (wave(u).abs()) * (1.0 - seg(u, HOPS - 0.3, HOPS));
    Body {
        by: (0.0, 0.0, hops),
        roll: 16.0 * k * wave(0.5 * u) * (1.0 - seg(u, HOPS - 0.3, HOPS)),
        ..soot(1.0 * k)
    }
}

fn flashover(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(&first) = p.told("spark").and_then(|t| t.sq.get(1)) else {
        return;
    };
    let first = s.at(first);
    // one little flame flies over
    const FLIES: (f64, f64) = (-3.75, -3.0);
    if (FLIES.0..FLIES.1).contains(&b) {
        let from = s.mid_at(p.who, p.one + FLIES.0 * s.beat);
        let fly = Throw::new(up((from.0, from.1), 2.0 * MID), up(first, 4.0), 90.0).in_view(s, 30.0);
        let u = seg(b, FLIES.0, FLIES.1);
        let (x, y, h) = fly.at(u);
        let way = fly.way(u);
        fx.trail(&fly.trail(u, 0.35), 12.0, HEART, 0.6);
        flame(fx, (x, y, h - 10.0), (26.0, 40.0), -0.12 * way.0, b, p.sn);
        fx.glow((x, y, h), 40.0, HEART, 0.8);
        fx.lit((x, y, h), BLAZE, 0.9, 70.0);
    }
    if b < 0.0 {
        return;
    }
    // it roars up on the big beat, and once more on the next one
    for (i, at) in [0.0, 1.0].into_iter().enumerate() {
        let age = (b - at) * s.beat;
        fx.flash(up(first, 120.0), BLAZE, 2.6, 330.0, age);
        for hit in p.blows.iter().filter(|h| (h.b - at).abs() < 0.3) {
            let foot = s.foot(hit.who);
            fx.blow(
                up((foot.0, foot.1 + 26.0), 24.0),
                None,
                BLAZE,
                1.35,
                age,
                u64::from(p.sn) + hit.who as u64 + i as u64,
            );
        }
    }
}
