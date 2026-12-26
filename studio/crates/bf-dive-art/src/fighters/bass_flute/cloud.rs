//! JUST YOU: a small black cloud that rains into one ball until it is a full fishbowl, goldfish included, and tips over.

use super::super::prelude::*;
use super::COBALT;
use super::umbrella::WATER;
use bf_picture::dive::tricks::*;

/// When it has got to the enemy, before the big beat.
const THERE: f64 = -0.6;
/// How high its middle hangs over the top of a ball, where there is room.
const HIGH: f64 = 112.0;

const DARK: [V3; 3] = [[58.0, 62.0, 92.0], [84.0, 90.0, 126.0], [122.0, 130.0, 172.0]];
const DEEP: V3 = [34.0, 96.0, 224.0];
const FOAM: V3 = [206.0, 234.0, 255.0];
const FISH: V3 = [255.0, 128.0, 24.0];

/// Where it hangs over the ball of `on`: as high as the ribbon lets it.
fn over(s: &Scene, on: usize) -> P3 {
    let (x, y, h) = s.top(on);
    let room = headroom(s, (x, y, 0.0)) - 40.0;
    (x, y, (h + HIGH).min(room.max(h + 46.0)))
}

/// The cloud at `at`: a dark heap with a flat foot and a pale rim, so that the night doesn't swallow it. `white` from 0 to 1 when all
/// its water is out.
fn heap(fx: &mut Fx, at: P3, size: f64, squash: f64, white: f64, b: f64) {
    if size < 0.05 {
        return;
    }
    // (x, y, r, tone)
    const LUMPS: [(f64, f64, f64, usize); 9] = [
        (-40.0, -7.0, 19.0, 0),
        (40.0, -7.0, 19.0, 0),
        (-14.0, -9.0, 22.0, 0),
        (15.0, -9.0, 22.0, 0),
        (-28.0, 8.0, 22.0, 1),
        (29.0, 6.0, 20.0, 1),
        (1.0, 13.0, 29.0, 1),
        (-10.0, 22.0, 15.0, 2),
        (-34.0, 14.0, 9.0, 2),
    ];
    let mut t = Tool::sized(Place::facing(at, 0.0), size);
    let on = |i: usize, (x, y): (f64, f64)| {
        let puffs = 1.5 * wave(0.5 * b + 0.17 * i as f64);
        (x * (2.0 - squash), y * squash + puffs)
    };
    for (i, l) in LUMPS.iter().enumerate() {
        t.dot(on(i, (l.0, l.1)), l.2 + 3.6, mix([176.0, 188.0, 232.0], WHITE, white))
            .flat();
    }
    for (i, l) in LUMPS.iter().enumerate() {
        t.dot(on(i, (l.0, l.1)), l.2, mix(DARK[l.3], WHITE, 0.85 * white))
            .flat();
    }
    fx.tool(t);
}

/// Three puffs out of its flute and a push: the cloud sails over to the enemy.
pub fn sails(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(on) = p.told("cloud").and_then(|t| t.who.first().copied()) else {
        return;
    };
    let (x, y, h) = s.top(p.who);
    let home = (x, y, (h + 52.0).min(headroom(s, (x, y, 0.0)) - 36.0).max(h + 24.0));
    for (i, at) in [-3.5, -3.0, -2.5].into_iter().enumerate() {
        if let Some(u) = after(b, at, 0.5) {
            let from = (x, y, h - 12.0);
            fx.puff(
                between(from, home, eo(u)),
                24.0,
                DARK[2],
                0.15 + 0.6 * u,
                u64::from(p.sn) + i as u64,
            );
        }
    }
    if b < 0.0 {
        let grown = (0..3)
            .map(|i| spring(seg(b, -3.25 + 0.5 * f64::from(i), -2.85 + 0.5 * f64::from(i))) / 3.0)
            .sum::<f64>();
        let u = seg(b, -2.0, THERE);
        let u = u * u * (3.0 - 2.0 * u);
        let mut at = between(home, over(s, on), u);
        at.2 += 14.0 * bump(u) + 4.0 * wave(0.5 * b);
        // it holds its breath, and lets go
        let holds = seg(b, -0.45, -0.1);
        heap(fx, at, grown, 1.0 + 0.16 * holds, 0.0, b);
    }
    if b >= 0.0 {
        let age = b * s.beat;
        fx.blow(s.top(on), None, COBALT, 0.7, age, u64::from(p.sn));
        fx.splash(s.top(on), age, 0.7, 10, 250.0, WATER, u64::from(p.sn));
    }
}

/// How full the ball is at beat `b`, 0 to 1.
fn level(it: &Stay, b: f64) -> f64 {
    let mut l = 0.13 * eo(seg(b, 0.1, 1.2));
    for g in it.all("glug") {
        l = lerp(l, 0.12 + 0.78 * g.n, eo(seg(b, g.b - 0.04, g.b + 0.5)));
    }
    if let Some(w) = it.all("wobbles").next() {
        l = lerp(l, 0.97, eo(seg(b, w.b - 0.7, w.b)));
    }
    l
}

/// How far the full ball leans over, to the right above 0: over, and back, and there it stands for half a beat; and then all the way.
fn leans(it: &Stay, b: f64) -> f64 {
    let Some(w) = it.all("wobbles").next() else { return 0.0 };
    let u = b - w.b;
    if u < 0.0 {
        0.0
    } else if u < 0.32 {
        eo(seg(u, 0.0, 0.32))
    } else if u < 0.55 {
        lerp(1.0, -0.42, bump(0.5 * seg(u, 0.32, 0.55)))
    } else {
        lerp(-0.42, 2.6, ei(seg(u, 0.76, 1.0)))
    }
}

/// To which side it tips: to where another enemy gets wet, or else to where there is more room.
fn side(s: &Scene, it: &Stay, on: usize) -> f64 {
    let x = s.foot(on).0;
    let other = it
        .all("floods")
        .next()
        .and_then(|t| t.who.first())
        .map(|&v| s.foot(v).0 - x);
    match other {
        Some(d) if d.abs() > 20.0 => d.signum(),
        _ if x > 0.5 * (s.geo.x0 + s.geo.x1()) => -1.0,
        _ => 1.0,
    }
}

/// The beat it splashes at, if it comes to that.
fn splash(it: &Stay) -> f64 {
    it.all("splashes").next().map_or(f64::INFINITY, |t| t.b)
}

pub fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(&on) = it.came.who.first() else {
        return Body::SAME;
    };
    let flood = splash(it);
    let after = b - flood;
    if who != on {
        let gets = it.all("floods").any(|t| t.who.contains(&who));
        if gets && (0.0..1.2).contains(&after) {
            let way = (s.foot(who).0 - s.foot(on).0).signum();
            let k = hop(after, 0.0, 0.8);
            return Body {
                by: (10.0 * way * k, 0.0, 16.0 * hop(after, 0.0, 0.45)),
                roll: 22.0 * way * k,
                tint: dyed(s.color(who), WATER, 0.5 * (1.0 - seg(after, 0.3, 1.2))),
                ..Body::SAME
            };
        }
        return Body::SAME;
    }
    if after >= 0.0 {
        // flat on its side in the wet, and up again
        let k = 1.0 - spring(seg(after, 0.3, 1.0));
        let out = 1.0 - seg(after, 0.0, 0.2);
        return Body {
            by: (side(s, it, on) * 24.0 * k, 0.0, 0.0),
            roll: side(s, it, on) * 95.0 * k,
            squash: (1.0 + 0.16 * out, 1.0 - 0.24 * out),
            tint: dyed(s.color(on), WATER, 0.45 * (1.0 - seg(after, 0.5, 1.6))),
            ..Body::SAME
        };
    }
    if b < 0.12 || b > it.goes {
        return Body::SAME;
    }
    // (every glug is a gulp)
    let gulp: f64 = it.all("glug").map(|g| hop(b, g.b - 0.03, g.b + 0.35)).sum();
    let lean = leans(it, b);
    Body {
        by: (side(s, it, on) * 23.0 * lean, 0.0, 0.0),
        squash: (1.0 + 0.09 * gulp, 1.0 - 0.09 * gulp),
        ..Body::EMPTY
    }
}

pub fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    let gone = b - it.goes;
    let flood = splash(it);
    if s.there(on) {
        // it trails a little behind
        let ((x, y, _), h) = (s.mid_at(on, s.t - 0.22 * s.beat), over(s, on).2);
        let at = (x, y, h + 4.0 * wave(0.5 * b));
        let dry = seg(gone, 0.0, 0.5);
        let wrung = if gone > 0.0 { 1.0 - ei(seg(gone, 0.8, 1.5)) } else { 1.0 };
        let gulp: f64 = it.all("glug").map(|g| hop(b, g.b - 0.25, g.b + 0.2)).sum();
        let starts = hop(b, 0.0, 0.4);
        if b < it.goes {
            rain(fx, s, on, at, b);
        }
        heap(fx, at, wrung, 1.0 - 0.12 * gulp - 0.16 * starts, dry, b);
    }
    if b > 0.12 && b < it.goes.min(flood) {
        bowl(fx, s, it, on, b);
    }
    if b >= flood {
        spills(fx, s, it, on, b - flood);
    }
}

/// Five thick streaks from the cloud into the ball, one ball wide.
fn rain(fx: &mut Fx, s: &Scene, on: usize, cloud: P3, b: f64) {
    let (x, y, h) = s.top(on);
    let (from, starts) = (cloud.2 - 18.0, seg(b, 0.0, 0.35));
    for i in 0..5u32 {
        let off = (f64::from(i) - 2.0) * 15.0;
        // (where it falls into the glass)
        let to = h - 42.0 * (1.0 - (1.0 - (off / 42.0) * (off / 42.0)).max(0.0).sqrt());
        let run = (2.6 * b + 0.37 * f64::from(i)).rem_euclid(1.0);
        for k in [run - 1.0, run] {
            let (a, z) = (lerp(from, to, k), lerp(from, to, k + 0.62));
            let (a, z) = (a.min(from), z.max(to).max(lerp(from, to, starts)));
            if a - z > 5.0 {
                let mut t = Tool::new(Place::facing(
                    (lerp(cloud.0, x, 0.6) + off, y + 6.0, 0.5 * (a + z)),
                    0.0,
                ));
                // (on this page up is the screen's: a height is seen seven tenths as long)
                let half = 0.5 * (a - z) * 0.72;
                t.taper(
                    &[(0.0, half), (0.0, -half)],
                    2.6,
                    4.2,
                    if i % 2 == 0 { WATER } else { [128.0, 190.0, 255.0] },
                );
                fx.tool(t);
            }
        }
    }
}

/// What is in the ball: water up to its level, the instrument that floats on it, and from half full a goldfish.
fn bowl(fx: &mut Fx, s: &Scene, it: &Stay, on: usize, b: f64) {
    let (l, lean) = (level(it, b), leans(it, b) * side(s, it, on));
    let page = s.inside(on);
    let top = lerp(-40.0, 38.0, l);
    // its face stays level while the ball leans; it slops up the other side
    let slope = -0.5 * lean + 0.05 * wave(b);
    let sea = |x: f64| top + slope * x + 1.8 * wave(0.02 * x + b);
    let mut t = Tool::new(page);
    let line: Vec<(f64, f64)> = (0..=10)
        .map(|i| -44.0 + 8.8 * f64::from(i))
        .map(|x| (x, sea(x)))
        .collect();
    let mut water = line.clone();
    water.extend([(44.0, -46.0), (-44.0, -46.0)]);
    t.slab(&water, WATER).flat();
    let low: Vec<(f64, f64)> = (line.iter())
        .map(|&(x, y)| (x, lerp(-46.0, y, 0.45)))
        .chain([(44.0, -46.0), (-44.0, -46.0)])
        .collect();
    t.slab(&low, DEEP).flat();
    // the rain goes on in there down to the water
    for i in 0..3u32 {
        let x = (f64::from(i) - 1.0) * 17.0;
        let u = (2.6 * b + 0.4 * f64::from(i)).rem_euclid(1.0);
        let y = lerp(44.0, sea(x), u);
        if y > sea(x) + 6.0 {
            t.rod((x, y + 6.0), (x, y - 5.0), 2.6, WATER).flat();
        }
    }
    fx.inside(t);
    // its instrument bobs on top
    let floats = (4.0 * wave(0.5 * b), (top + 4.0).clamp(-2.0, 17.0) + 2.0 * wave(b));
    let up_there = page.point(floats);
    fx.inside(
        Card::instrument(on, page.moved(behind(up_there, -1.0)))
            .size(lerp(1.0, 0.82, l))
            .roll(9.0 * wave(0.5 * b + 0.2) + 14.0 * l),
    );
    // and the water's edge before it
    let mut t = Tool::new(page.moved(behind(page.at, -2.0)));
    t.taper(&line, 3.4, 3.4, FOAM).flat();
    let swims = it.all("glug").nth(1).map(|g| g.b);
    if let Some(from) = swims.filter(|&f| b > f) {
        let grown = spring(seg(b, from, from + 0.4));
        let (u, turn) = (0.5 * (b - from), wave(0.5 * (b - from) + 0.25));
        let at = (15.0 * wave(u), (top - 24.0).min(-13.0) + 3.0 * wave(b));
        goldfish(
            &mut t,
            at,
            turn.signum() * turn.abs().sqrt().max(0.25),
            0.0,
            0.8 * grown,
            b,
        );
    }
    for i in 0..3u32 {
        // bubbles
        let u = (0.8 * b + 0.33 * f64::from(i)).rem_euclid(1.0);
        let y = lerp(-38.0, top - 4.0, u);
        if y > -36.0 {
            t.dot((13.0 * (f64::from(i) - 1.0) + 3.0 * wave(2.0 * u), y), 2.4, FOAM)
                .flat();
        }
    }
    fx.inside(t);
}

/// A goldfish on page `t` with its middle at `c`, 44 long, its head to the right (`dir` 1) or to the left (-1; between them it is
/// turning), its nose up by `nose`: a round belly, a wide tail like a veil, one big eye.
fn goldfish(t: &mut Tool, c: (f64, f64), dir: f64, nose: f64, k: f64, b: f64) {
    let on = |x: f64, y: f64| {
        let (x, y) = (x * k, y * k);
        let (sn, cs) = (dmath::sin(nose), dmath::cos(nose));
        (c.0 + dir * (x * cs - y * sn), c.1 + x * sn + y * cs)
    };
    let wag = 5.0 * wave(2.0 * b);
    const DEEP_RED: V3 = [226.0, 70.0, 16.0];
    let tail = [
        on(-9.0, 0.0),
        on(-24.0, 14.0 + wag),
        on(-28.0, 8.0 + wag),
        on(-21.0, 0.5 + wag),
        on(-28.0, -8.0 + wag),
        on(-24.0, -14.0 + wag),
    ];
    let line = [120.0, 24.0, 20.0];
    for l in 0..6 {
        t.rod(tail[l], tail[(l + 1) % 6], 1.8 * k, line).flat();
    }
    t.slab(&tail, [255.0, 176.0, 60.0]).flat();
    let fin = [on(-6.0, 8.0), on(-10.0, 17.0), on(6.0, 9.0)];
    t.slab(&fin, DEEP_RED).flat();
    let belly = |grow: f64| -> Vec<(f64, f64)> {
        (0..16)
            .map(|i| {
                let a = f64::from(i) * dmath::TAU / 16.0;
                on(3.0 + (15.0 + grow) * dmath::cos(a), (10.5 + grow) * dmath::sin(a))
            })
            .collect()
    };
    t.slab(&belly(1.8), line).flat();
    t.slab(&belly(0.0), FISH).flat();
    t.slab(
        &[on(-8.0, -5.0), on(4.0, -9.8), on(13.0, -6.0), on(4.0, -4.0)],
        [255.0, 206.0, 130.0],
    )
    .flat();
    let eye = on(11.0, 3.0);
    t.dot(eye, 4.6 * k, WHITE).flat();
    t.dot(on(12.2, 3.0), 2.5 * k, INK).flat();
}

/// Out it all comes, `u` beats ago: a wave over the boards to the side it tipped to, and a fish that looks for the next puddle.
fn spills(fx: &mut Fx, s: &Scene, it: &Stay, on: usize, u: f64) {
    let (foot, dir, age) = (s.foot(on), side(s, it, on), u * s.beat);
    let seed = it.id * 13;
    let mouth = up((foot.0 + 38.0 * dir, foot.1 + 6.0), 34.0);
    // the flood on the boards, first a wave and then only wet
    let run = eo(seg(u, 0.0, 0.7));
    let dries = 1.0 - seg(u, 1.0, 2.0);
    for i in 0..9u32 {
        let d = |k: u64| dice(seed, u64::from(i) * 7 + k);
        let at = (
            foot.0 + dir * (20.0 + 26.0 * f64::from(i) * run * 0.8) * (0.7 + 0.5 * d(1)),
            foot.1 + (d(2) - 0.45) * 96.0 * run,
        );
        if fx.over_boards(at) {
            fx.floor().ellipse(
                at,
                (34.0 + 22.0 * d(3)) * run,
                (20.0 + 12.0 * d(4)) * run,
                DEEP,
                0.5 * dries,
            );
            fx.light().ellipse(
                at,
                (26.0 + 18.0 * d(3)) * run,
                (13.0 + 9.0 * d(4)) * run,
                WATER,
                0.32 * dries,
            );
        }
    }
    fx.blow(mouth, None, COBALT, 1.25, age, seed.into());
    fx.shock(foot, 165.0, seg(age, 0.0, 0.42), WATER);
    if let Some(v) = after(u, 0.0, 0.75) {
        // the water itself: a wave as high as the ball that runs out and curls over
        let far = 92.0 * eo(v);
        let high = 88.0 * (1.0 - ei(v)) + 5.0;
        let page = Place::facing(up((foot.0 + 22.0 * dir, foot.1 + 26.0), 0.0), 0.0);
        let on = |x: f64, k: f64, y: f64| (dir * (x + k * far), y * high);
        let mut t = Tool::new(page);
        t.slab(
            &[
                on(-16.0, 0.0, 0.0),
                on(-14.0, 0.05, 0.36),
                on(0.0, 0.25, 0.66),
                on(16.0, 0.5, 0.92),
                on(34.0, 0.75, 1.0),
                on(50.0, 0.95, 0.88),
                on(58.0, 1.05, 0.62),
                on(48.0, 0.95, 0.5),
                on(46.0, 0.93, 0.26),
                on(62.0, 1.08, 0.0),
            ],
            WATER,
        )
        .slab(
            &[
                on(-10.0, 0.02, 0.0),
                on(2.0, 0.2, 0.34),
                on(22.0, 0.55, 0.52),
                on(38.0, 0.82, 0.4),
                on(40.0, 0.85, 0.0),
            ],
            DEEP,
        )
        .flat();
        for (x, k, y, r) in [
            (0.0, 0.25, 0.68, 5.0),
            (16.0, 0.5, 0.94, 7.0),
            (33.0, 0.75, 1.02, 9.0),
            (49.0, 0.95, 0.9, 10.0),
            (58.0, 1.05, 0.62, 8.0),
            (62.0, 1.08, 0.03, 8.0),
            (46.0, 0.95, 0.04, 6.0),
        ] {
            t.dot(on(x, k, y), r * (1.0 - 0.5 * v), FOAM);
        }
        fx.tool(t);
    }
    fx.splash(mouth, age, 0.9, 16, 330.0, WATER, seed.into());
    for (i, v) in it.all("floods").flat_map(|t| &t.who).enumerate() {
        let (at, way) = s.side(*v, foot);
        fx.blow(at, Some(way), WATER, 0.8, age, u64::from(seed) + 3 + i as u64);
        fx.splash(up(s.foot(*v), 40.0), age, 0.8, 9, 260.0, WATER, u64::from(seed) + 5);
    }
    // plop, flap, flap, and off into the crowd's side of nowhere
    let land = (foot.0 + 118.0 * dir, foot.1 + 40.0);
    let land = if fx.over_boards(land) {
        land
    } else {
        (foot.0 - 70.0 * dir, foot.1 + 44.0)
    };
    let hops = [
        (0.0, 0.55, 110.0),
        (0.6, 0.95, 34.0),
        (1.0, 1.35, 34.0),
        (1.4, 1.9, 60.0),
    ];
    for (i, &(a, z, high)) in hops.iter().enumerate() {
        let ends = hops.get(i + 1).map_or(z, |h| h.0);
        if u < a || u >= ends {
            continue;
        }
        let v = seg(u, a, z);
        let from = if i == 0 {
            up((mouth.0, mouth.1), 40.0)
        } else {
            up((land.0 + 14.0 * dir * (i as f64 - 1.0), land.1), 12.0)
        };
        let to = up((land.0 + 14.0 * dir * i as f64, land.1), 12.0);
        let small = if i == 3 { 1.0 - ei(v) } else { 1.0 };
        let at = Throw::new(from, to, high).in_view(s, 20.0).at(v);
        let mut t = Tool::new(Place::facing(at, 0.0));
        let nose = if i == 0 { 1.2 - 2.6 * v } else { 0.5 * wave(3.0 * u) };
        goldfish(&mut t, (0.0, 0.0), dir, nose, 1.15 * small, 3.0 * u);
        fx.tool(t);
    }
}
