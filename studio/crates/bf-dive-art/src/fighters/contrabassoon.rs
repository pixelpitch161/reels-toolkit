//! Contrabassoon, the worst plumber: Very proud, very big wrench, and after every job there is more water.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    if p.slot == Slot::Ability {
        lefty_loosey(fx, s, p, b);
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if it.came.name == "leak" {
        leak(fx, s, it, b);
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => unscrewed(s, p, b, who),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.name == "leak" { wet(s, it, b, who) } else { Body::SAME }
}

// ---- what it works with

/// Dark, middle and light.
type Tones = [V3; 3];
const WATER: Tones = [[14.0, 84.0, 140.0], [32.0, 158.0, 206.0], [128.0, 220.0, 240.0]];
const STEEL: Tones = [[88.0, 96.0, 112.0], [150.0, 160.0, 172.0], [214.0, 220.0, 226.0]];
const PAINT: Tones = [[112.0, 20.0, 28.0], [196.0, 40.0, 46.0], [244.0, 112.0, 96.0]];
const FOAM: V3 = [242.0, 250.0, 255.0];

/// Puts the ball of `who` with its middle at `to`, whatever the rules do with it.
fn put(s: &Scene, who: usize, to: P3) -> Body {
    let m = s.mid(who);
    Body {
        by: (to.0 - m.0, to.1 - m.1, to.2 - m.2),
        ..Body::SAME
    }
}

/// A thick piece that lies level: its top with these corners (on `page`, a level one), and as much of its sides as shows from the
/// front, `thick` deep.
fn block(tool: &mut Tool, page: Place, pts: &[(f64, f64)], thick: f64, [dark, col, _]: Tones) {
    let top: Vec<P3> = pts.iter().map(|&p| page.point(p)).collect();
    let n = top.len();
    let round: f64 = (0..n)
        .map(|i| {
            let (p, q) = (top[i], top[(i + 1) % n]);
            p.0 * q.1 - q.0 * p.1
        })
        .sum();
    let mut sides: Vec<(P3, P3)> = (0..n).map(|i| (top[i], top[(i + 1) % n])).collect();
    // (those that look to the front, the far ones first)
    sides.retain(|(p, q)| (p.0 - q.0) * round > 0.0);
    sides.sort_by(|a, b| (a.0.1 + a.1.1).total_cmp(&(b.0.1 + b.1.1)));
    for (p, q) in sides {
        tool.side(&[p, q, (q.0, q.1, q.2 - thick), (p.0, p.1, p.2 - thick)], dark);
    }
    tool.side(&top, col);
}

/// A stream of water along `throw`, from `tail` to `head` of its way (0 to 1), `r` thick at its head.
fn stream(fx: &mut Fx, throw: &Throw, tail: f64, head: f64, r: f64) {
    if head - tail < 0.02 {
        return;
    }
    const N: usize = 7;
    let pts: Vec<(P3, f64)> = (0..=N)
        .map(|i| {
            let k = i as f64 / N as f64;
            (throw.at(lerp(tail, head, k)), r * (0.55 + 0.45 * k))
        })
        .collect();
    fx.pipe(&pts, WATER[1], 0.45);
}

/// A puddle round `at`, `r` in radius, with a wavy edge.
fn puddle(fx: &mut Fx, at: (f64, f64), r: f64, b: f64, seed: u32) {
    if r < 2.0 {
        return;
    }
    let edge = |r: f64| -> Vec<(f64, f64)> {
        (0..28)
            .map(|i| {
                let a = f64::from(i) / 28.0;
                let out = 1.0 + 0.10 * wave(3.0 * a + dice(seed, 1)) + 0.05 * wave(5.0 * a + 0.5 * b);
                polar(at, a * dmath::TAU, r * out)
            })
            .collect()
    };
    let mut pen = fx.floor();
    pen.poly(&edge(r + 5.0), WATER[0], 0.9);
    pen.poly(&edge(r), WATER[1], 1.0);
    pen.poly(&edge(0.86 * r), mix(WATER[1], WATER[2], 0.45), 1.0);
}

// ---- Lefty loosey

/// When the wrench turns: three jerks, each a third of a quarter of a turn.
const JERKS: [f64; 3] = [-1.5, -1.0, -0.5];
/// When the lid is back on its square, and the enemy leaves the top of the jet and is down.
const LID_DOWN: f64 = 1.35;
const LEAVES: f64 = 0.62;
const LANDS: f64 = 1.0;
/// How far the lid is turned when it lies there afterwards.
const CROOKED: f64 = -dmath::PI / 2.0 - 0.24;
/// How high the wrench has it before it pops.
const LIFT: f64 = 54.0;

/// How far the wrench has turned, 0 to 1.
fn screwed(b: f64) -> f64 {
    JERKS.iter().map(|&at| spring(seg(b, at, at + 0.42))).sum::<f64>() / 3.0
}

/// Where the lid flies off to: neither where the enemy comes down nor where the plumber stands. (The squares: the lid's, that of
/// the landing, the plumber's.)
fn flies_off(s: &Scene, [on, to, from]: [Sq; 3]) -> f64 {
    let (a, b) = (angle(s.at(on), s.at(to)), angle(s.at(on), s.at(from)));
    let near = |way: f64| dmath::cos(way - a).max(dmath::cos(way - b)) + 0.05 * dmath::sin(way);
    let ways = (0..8).map(|i| f64::from(i) * dmath::PI / 4.0);
    ways.min_by(|x, y| near(*x).total_cmp(&near(*y))).unwrap_or(0.0)
}

/// The square that is unscrewed: turned and lifted by the wrench, thrown up as it pops, `b` beats after that, toward `off`.
fn lid(s: &Scene, at: Sq, off: f64, b: f64) -> Plate {
    let plate = Plate::of(s, &[at]);
    if b < 0.0 {
        let shakes = seg(b, -1.0, 0.0);
        return plate
            .turned(-dmath::PI / 2.0 * screwed(b))
            .tipped(off, 0.05 * shakes * wave(5.0 * b))
            .up(6.0 * hop(b, -2.05, -1.75) + LIFT * screwed(b) + 2.0 * shakes * wave(9.0 * b));
    }
    let u = seg(b, 0.0, LID_DOWN);
    let (x, y) = polar((0.0, 0.0), off, 104.0 * bump(u));
    let high = (headroom(s, up(s.at(at), 0.0)) - 60.0).clamp(90.0, 210.0);
    plate
        .turned(lerp(-dmath::PI / 2.0, CROOKED, u))
        .tipped(off, dmath::TAU * eo(seg(u, 0.0, 0.94)) - 0.09 * seg(u, 0.9, 1.0))
        .moved((x, y, LIFT * (1.0 - u) + 6.0 * u + high * 4.0 * u * (1.0 - u)))
}

/// The top of the jet, `b` beats after the pop.
fn jet_high(s: &Scene, foot: (f64, f64), b: f64) -> f64 {
    let most = (headroom(s, up(foot, 0.0)) - 105.0).clamp(80.0, 170.0);
    let bobs = 7.0 * wave(2.2 * b) * seg(b, 0.1, 0.3);
    (most + bobs) * eo(seg(b, -0.03, 0.17)) * (1.0 - ei(seg(b, 0.72, 1.2)))
}

fn lefty_loosey(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("wrench") else { return };
    let (from, on, to) = (s.at(t.sq[0]), s.at(t.sq[1]), s.at(t.sq[2]));
    let (away, off) = (angle(on, to), flies_off(s, [t.sq[1], t.sq[2], t.sq[0]]));
    if b < 0.0 && b > JERKS[0] {
        Hole::of(s, &[t.sq[1]]).deep(60.0).glowing(WATER[1], 0.8).draw(fx);
    }
    if let (-2.05..0.0, Some(&foe)) = (b, t.who.first()) {
        lid(s, t.sq[1], off, b).ring(s, foe, on).draw(fx);
    }
    // foam at its sides
    let k = seg(b, JERKS[0], -0.1) * (1.0 - seg(b, 0.0, 0.25));
    foam_round(fx, on, k, b, p.sn);
    for (i, at) in JERKS.into_iter().enumerate() {
        if let Some(u) = after(b, at, 0.7) {
            for j in 0..6 {
                let ang = (j as f64 + dice(p.sn, 7 + j)) * dmath::TAU / 6.0;
                let puff = up(polar(on, ang, 56.0 + 46.0 * eo(u)), 14.0 + 16.0 * u);
                fx.puff(puff, 17.0, FOAM, u, u64::from(p.sn) + 6 * i as u64 + j);
            }
        }
    }
    the_wrench(fx, s, (from, on), b, p.sn);
    // pop
    let (top, age) = (jet_high(s, on, b), b * s.beat);
    if b >= 0.0 {
        jet(fx, on, top, b);
        crown(fx, up(on, top), away, b, p.sn);
        fx.shock(on, 150.0, seg(b, 0.0, 0.6), WATER[2]);
        fx.blow(up((on.0, on.1 + 34.0), 62.0), None, WATER[2], 1.3, age, p.sn.into());
        for (i, at) in [0.0f64, 0.3, 0.6].into_iter().enumerate() {
            let from = up(on, jet_high(s, on, at.max(0.15)));
            let since = (b - at) * s.beat;
            fx.splash(from, since, 0.6, 7, 250.0, WATER[1], u64::from(p.sn) + i as u64);
        }
        if let Some(u) = after(b, LANDS, 0.8) {
            fx.dust(to, 62.0, u, p.sn.into());
            fx.splash(up(to, 12.0), u * 0.8 * s.beat, 0.4, 7, 200.0, WATER[1], u64::from(p.sn) + 9);
        }
    }
}

/// The wrench comes flying from its plumber, takes hold of the square round `on` with a clank, turns it, and flies back as it pops.
fn the_wrench(fx: &mut Fx, s: &Scene, (from, on): ((f64, f64), (f64, f64)), b: f64, seed: u32) {
    let way = angle(on, from);
    let turned = way - dmath::PI / 2.0 * screwed(b.min(0.0));
    let high = 27.0 + 8.0 * hop(b, -2.05, -1.75) + (LIFT * screwed(b.min(0.0)) - 24.0).max(0.0);
    let fly = Throw::new(up(from, 120.0), up(on, high), 90.0).in_view(s, 60.0);
    if (-3.6..0.0).contains(&b) {
        let u = eo(seg(b, -3.6, -2.45));
        let open = 1.0 - ei(seg(b, -2.2, -2.0));
        wrench(fx, fly.at(u), turned + 1.5 * dmath::PI * (1.0 - u), open, lerp(0.35, 1.0, u));
    } else if let Some(u) = after(b, 0.0, 0.6) {
        let u = eo(u);
        wrench(fx, fly.at(1.0 - u), turned + 1.5 * dmath::PI * u, seg(u, 0.0, 0.2), lerp(1.0, 0.2, u));
    }
    let age = (b + 2.0) * s.beat;
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        let jaw = up(polar(on, way, 64.0 * side), 44.0);
        fx.star(jaw, 46.0, GOLD, age, u64::from(seed) + i as u64);
        fx.sparks(jaw, GOLD, 12, age, u64::from(seed) + i as u64);
    }
}

/// A pipe wrench with the middle of its grip at `at`, its handle toward the angle `way`: red, with a hole in its end, a jaw that is
/// one with it and a hook that slides (`open` 0 to 1), as wide as a square.
fn wrench(fx: &mut Fx, at: P3, way: f64, open: f64, size: f64) {
    let page = |h: f64| {
        let flat = Place::level((at.0, at.1, at.2 + h * size), way);
        let sized = |v: P3| (v.0 * size, v.1 * size, v.2 * size);
        Place {
            x: sized(flat.x),
            y: sized(flat.y),
            ..flat
        }
    };
    let slid = |pts: &[(f64, f64)]| -> Vec<(f64, f64)> { pts.iter().map(|&(x, y)| (x - 40.0 * open, y)).collect() };
    let handle: &[(f64, f64)] = &[
        (84.0, 58.0),
        (226.0, 50.0),
        (252.0, 58.0),
        (262.0, 74.0),
        (252.0, 90.0),
        (226.0, 98.0),
        (84.0, 94.0),
    ];
    let heel: &[(f64, f64)] = &[
        (54.0, 60.0),
        (54.0, -40.0),
        (68.0, -52.0),
        (92.0, -34.0),
        (104.0, 40.0),
        (104.0, 104.0),
        (54.0, 104.0),
    ];
    let hook = slid(&[
        (-54.0, 60.0),
        (-54.0, -40.0),
        (-68.0, -56.0),
        (-96.0, -36.0),
        (-108.0, 40.0),
        (-100.0, 84.0),
        (-76.0, 104.0),
        (-20.0, 104.0),
        (-20.0, 60.0),
    ]);
    let shank = slid(&[(-40.0, 64.0), (70.0, 64.0), (70.0, 98.0), (-40.0, 98.0)]);
    let nut: &[(f64, f64)] = &[(18.0, 52.0), (44.0, 52.0), (44.0, 110.0), (18.0, 110.0)];
    let bar = |tool: &mut Tool, h: f64, p: (f64, f64), q: (f64, f64), wide: f64, col: V3| {
        let long = dist(p, q).max(1.0);
        let (nx, ny) = ((p.1 - q.1) / long * wide, (q.0 - p.0) / long * wide);
        let pts = [(p.0 - nx, p.1 - ny), (q.0 - nx, q.1 - ny), (q.0 + nx, q.1 + ny), (p.0 + nx, p.1 + ny)];
        tool.side(&pts.map(|p| page(h).point(p)), col);
    };
    // the handle by itself: it may reach out over the edge of the stage
    let end = page(0.0).point((240.0, 74.0));
    let mut tool = Tool::new(page(0.0).moved(if end.1 > at.1 { end } else { up((at.0, at.1 - 30.0), at.2) }));
    block(&mut tool, page(4.0), handle, 22.0 * size, PAINT);
    bar(&mut tool, 4.0, (112.0, 66.0), (222.0, 62.0), 5.0, PAINT[2]);
    let hole: Vec<P3> = (0..12)
        .map(|i| page(4.0).point(polar((240.0, 74.0), f64::from(i) * dmath::TAU / 12.0, 9.0)))
        .collect();
    tool.side(&hole, INK);
    fx.tool(tool);
    // its head, what is farther back first
    let mut parts: Vec<(&[(f64, f64)], f64, Tones)> = vec![
        (heel, 6.0, STEEL),
        (&hook, 6.0, STEEL),
        (&shank, 0.0, [STEEL[0], STEEL[2], STEEL[2]]),
        (nut, 9.0, [[120.0, 78.0, 20.0], BRASS, GOLD]),
    ];
    let far = |pts: &[(f64, f64)]| pts.iter().map(|&p| page(0.0).point(p).1).sum::<f64>() / pts.len() as f64;
    parts.sort_by(|a, b| far(a.0).total_cmp(&far(b.0)));
    let mut tool = Tool::new(page(0.0).moved(up((at.0, at.1 - 24.0), at.2)));
    for (pts, h, tones) in parts {
        block(&mut tool, page(h), pts, 22.0 * size, tones);
        if tones == STEEL {
            // teeth toward the grip, and a light edge
            let (face, side) = (pts[0].0, pts[0].0.signum());
            for i in 0..4 {
                let y = -30.0 + 24.0 * f64::from(i);
                bar(&mut tool, h, (face, y), (face + 13.0 * side, y), 5.0, STEEL[0]);
            }
            bar(&mut tool, h, (face + 30.0 * side, -28.0), (face + 36.0 * side, 74.0), 5.0, STEEL[2]);
        } else if tones[1] == BRASS {
            for i in 0..3 {
                let y = 64.0 + 17.0 * f64::from(i);
                bar(&mut tool, h, (18.0, y), (44.0, y), 3.0, tones[0]);
            }
        }
    }
    fx.tool(tool);
}

/// Foam that swells out from under the sides of the square round `at`.
fn foam_round(fx: &mut Fx, at: (f64, f64), k: f64, b: f64, seed: u32) {
    if k <= 0.02 {
        return;
    }
    const N: u64 = 14;
    for i in 0..N {
        let d = |n: u64| dice(seed, 200 + 10 * i + n);
        // (once round the square)
        let u = 4.0 * (i as f64 + 0.4 * d(1)) / N as f64;
        let (side, along) = (u.floor() as u32, 100.0 * (u.fract() - 0.5));
        let out = 50.0 + 9.0 * k + 4.0 * d(2);
        let (x, y) = match side {
            0 => (along, out),
            1 => (out, -along),
            2 => (-along, -out),
            _ => (-out, along),
        };
        let r = (12.0 + 10.0 * d(3)) * eo(k) * (1.0 + 0.12 * wave(1.5 * b + d(4)));
        blob(fx, up((at.0 + x, at.1 + y), 0.7 * r), r);
    }
}

/// A ball of foam, with a shine.
fn blob(fx: &mut Fx, at: P3, r: f64) {
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.dot((0.0, 0.0), r, FOAM).dot((-0.3 * r, 0.32 * r), 0.36 * r, WHITE);
    fx.tool(t);
}

/// The jet of water that stands on `foot`, `top` high, with white in it that runs up.
fn jet(fx: &mut Fx, foot: (f64, f64), top: f64, b: f64) {
    if top < 6.0 {
        return;
    }
    let mut t = Tool::new(Place::along(up(foot, 0.0), 0.0));
    let side = |h: f64, w: f64| w * (1.0 + 0.13 * wave(h / 80.0 - 3.0 * b) + 0.25 * seg(h, top - 50.0, top));
    let column = |l: f64, r: f64| -> Vec<(f64, f64)> {
        const N: usize = 9;
        let hs = (0..=N).map(|i| top * i as f64 / N as f64);
        let left = hs.clone().map(|h| (side(h, l), h));
        let right = hs.rev().map(|h| (side(h + 40.0, r), h));
        left.chain(right).collect()
    };
    t.slab(&column(-42.0, 42.0), WATER[1]);
    t.slab(&column(22.0, 42.0), WATER[0]);
    t.slab(&column(-30.0, 12.0), FOAM);
    // (blue gaps in the white run up)
    for i in 0..4 {
        let u = (f64::from(i) / 4.0 + 1.7 * b).rem_euclid(1.0);
        let h = u * top;
        if h > 18.0 && h < top - 26.0 {
            t.oval((-18.0 + 18.0 * f64::from(i % 2), h), 6.5, 17.0, WATER[2]);
        }
    }
    fx.tool(t);
}

/// The top of the jet at `at`: foam that boils there, and water that flies off all round, but not toward the angle `not`.
fn crown(fx: &mut Fx, at: P3, not: f64, b: f64, seed: u32) {
    if at.2 < 70.0 {
        return;
    }
    const ARCS: u64 = 9;
    for i in 0..ARCS {
        let ang = (i as f64 + 0.4 * dice(seed, 300 + i)) * dmath::TAU / ARCS as f64;
        if dmath::cos(ang - not) > 0.7 {
            continue;
        }
        let far = 92.0 + 40.0 * dice(seed, 310 + i);
        let to = up(polar((at.0, at.1), ang, far), 0.0);
        let fall = Throw::new((at.0, at.1, at.2 - 6.0), to, 0.46 * at.2);
        // (a piece of water after the other)
        let turn = 1.5 * b + dice(seed, 320 + i);
        let u = 1.3 * turn.rem_euclid(1.0);
        let set_off = b - u / 1.3 / 1.5;
        if (0.05..0.85).contains(&set_off) {
            stream(fx, &fall, (u - 0.3).max(0.0), u.min(1.0), 12.0);
        }
    }
    for i in 0..9u64 {
        let d = |n: u64| dice(seed, 330 + 10 * i + n);
        let ang = (i as f64 + d(1)) * dmath::TAU / 9.0 + 1.2 * b;
        let r = 16.0 + 8.0 * d(2) + 3.0 * wave(2.0 * b + d(3));
        let (x, y) = polar((at.0, at.1), ang, 30.0);
        blob(fx, (x, y, at.2 - 4.0 + 5.0 * wave(2.4 * b + d(4))), r);
    }
}

/// The one on the lid rides it, dances on top of the jet and comes down beside it.
fn unscrewed(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("wrench") else { return Body::SAME };
    let (on, to) = (s.at(t.sq[1]), s.at(t.sq[2]));
    if who == p.who {
        // (it leans into the wrench)
        let way = angle(on, s.at(t.sq[0])) - dmath::PI / 2.0;
        let k: f64 = JERKS.iter().map(|&at| hop(b, at - 0.05, at + 0.42)).sum();
        let (x, y) = polar((0.0, 0.0), way, 13.0 * k);
        return Body {
            by: (x, y, 0.0),
            roll: 12.0 * k * x.signum(),
            ..Body::SAME
        };
    }
    if p.foe() != Some(who) && t.who.first() != Some(&who) || !(-2.05..1.3).contains(&b) {
        return Body::SAME;
    }
    if b < 0.0 {
        let off = flies_off(s, [t.sq[1], t.sq[2], t.sq[0]]);
        return lid(s, t.sq[1], off, b).rides(s, who, on);
    }
    if b >= LANDS {
        let k = 0.2 * hop(b, LANDS, LANDS + 0.3);
        return Body {
            squash: (1.0 + k, 1.0 - k),
            ..Body::SAME
        };
    }
    let top = |b: f64| {
        let k = seg(b, 0.08, 0.2);
        let (x, y) = (on.0 + 10.0 * k * wave(1.3 * b), on.1 + 5.0 * k * wave(1.9 * b));
        (x, y, jet_high(s, on, b).max(38.0) + MID - 4.0)
    };
    let at = if b < LEAVES {
        top(b)
    } else {
        Throw::new(top(LEAVES), up(to, MID), 26.0).at(seg(b, LEAVES, LANDS))
    };
    Body {
        roll: 16.0 * wave(1.6 * b) * (1.0 - seg(b, LEAVES, LANDS)),
        turn: 360.0 * eo(seg(b, 0.0, LANDS)),
        ring: seg(b, 0.85, LANDS),
        ..put(s, who, at)
    }
}

/// How long before it hits the water leaves the leak.
const SPOUTS: f64 = 0.4;

/// The lid lies crooked on its hole and clatters on the beat, in a puddle. When its plumber hits somebody it squirts.
fn leak(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let (q, seed) = (it.came.sq[0], it.id);
    let (at, off) = (s.at(q), flies_off(s, [q, it.came.sq[1], it.came.sq[2]]));
    let shut = seg(b, it.goes, it.goes + 0.8);
    if b < 0.0 || shut >= 1.0 {
        if let Some(u) = after(b, it.goes + 0.8, 0.8) {
            fx.dust(at, 74.0, u, seed.into());
        }
        return;
    }
    puddle(fx, at, 82.0 * eo(seg(b, 0.1, LID_DOWN)) * (1.0 - shut), b, seed);
    Hole::of(s, &[q]).deep(60.0).glowing(WATER[1], 0.8).draw(fx);
    if b < LID_DOWN {
        lid(s, q, off, b).draw(fx);
        return;
    }
    if let Some(u) = after(b, LID_DOWN, 0.8) {
        fx.dust(at, 74.0, u, seed.into());
        fx.splash(up(at, 10.0), u * 0.8 * s.beat, 0.4, 7, 200.0, WATER[1], seed.into());
    }
    let beat = b.rem_euclid(1.0);
    let clatter = bump(seg(beat, 0.0, 0.3)) + 0.5 * bump(seg(beat, 0.3, 0.5));
    let mut plate = Plate::of(s, &[q])
        .turned(CROOKED * (1.0 - ei(shut)))
        .tipped(off, -(0.09 + 0.05 * clatter) * (1.0 - shut))
        .up((6.0 + 5.0 * clatter) * (1.0 - shut));
    for t in it.all("squirts") {
        let foe = s.foot(t.who[0]);
        let k = hop(b, t.b - SPOUTS - 0.15, t.b + 0.4);
        plate = plate.tipped(angle(at, foe), 0.34 * k).up(12.0 * k);
    }
    plate.draw(fx);
    // drops jump out on the beat
    let since = beat * s.beat;
    fx.splash(up(at, 14.0), since, 0.45, 5, 170.0, WATER[1], u64::from(seed) + b.floor() as u64);
    for t in it.all("squirts") {
        let foe = t.who[0];
        let way = angle(at, s.foot(foe));
        let from = up(polar(at, way, 48.0), 16.0);
        let (to, _) = s.side(foe, at);
        let fly = Throw::new(from, to, 74.0).in_view(s, 14.0);
        stream(fx, &fly, seg(b, t.b - 0.1, t.b + 0.25), seg(b, t.b - SPOUTS, t.b), 13.0);
        let age = (b - t.b) * s.beat;
        fx.blow(to, Some(way), WATER[2], 0.7, age, u64::from(t.sq[0].c.unsigned_abs()) + u64::from(seed));
        if (0.0..0.7).contains(&age) {
            fx.splash(to, age, 0.7, 12, 260.0, WATER[1], seed.into());
        }
    }
}

/// Whom it squirts at is knocked back a little.
fn wet(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let mut all = Body::SAME;
    for t in it.all("squirts").filter(|t| t.who.first() == Some(&who)) {
        let k = hop(b, t.b - 0.02, t.b + 0.4);
        let (x, y) = polar((0.0, 0.0), angle(s.at(it.came.sq[0]), s.foot(who)), 16.0 * k);
        all = all.and(Body {
            by: (x, y, 6.0 * k),
            roll: 16.0 * k * x.signum(),
            ..Body::SAME
        });
    }
    all
}
