//! Contrabassoon, the worst plumber: Very proud, very big wrench, and after every job there is more water.

use bf_picture::dive::tricks::*;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => lefty_loosey(fx, s, p, b),
        Slot::Lv2 => the_washer_drops(fx, s, p, b),
        _ => {}
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "leak" => leak(fx, s, it, b),
        "washer" => washer(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => unscrewed(s, p, b, who),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "leak" => wet(s, it, b, who),
        "washer" => washed(s, it, b, who),
        _ => Body::SAME,
    }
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
            fx.splash(
                up(to, 12.0),
                u * 0.8 * s.beat,
                0.4,
                7,
                200.0,
                WATER[1],
                u64::from(p.sn) + 9,
            );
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
        wrench(
            fx,
            fly.at(u),
            turned + 1.5 * dmath::PI * (1.0 - u),
            open,
            lerp(0.35, 1.0, u),
        );
    } else if let Some(u) = after(b, 0.0, 0.6) {
        let u = eo(u);
        wrench(
            fx,
            fly.at(1.0 - u),
            turned + 1.5 * dmath::PI * u,
            seg(u, 0.0, 0.2),
            lerp(1.0, 0.2, u),
        );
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
        let pts = [
            (p.0 - nx, p.1 - ny),
            (q.0 - nx, q.1 - ny),
            (q.0 + nx, q.1 + ny),
            (p.0 + nx, p.1 + ny),
        ];
        tool.side(&pts.map(|p| page(h).point(p)), col);
    };
    // the handle by itself: it may reach out over the edge of the stage
    let end = page(0.0).point((240.0, 74.0));
    let mut tool = Tool::new(page(0.0).moved(if end.1 > at.1 {
        end
    } else {
        up((at.0, at.1 - 30.0), at.2)
    }));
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
            bar(
                &mut tool,
                h,
                (face + 30.0 * side, -28.0),
                (face + 36.0 * side, 74.0),
                5.0,
                STEEL[2],
            );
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
    fx.splash(
        up(at, 14.0),
        since,
        0.45,
        5,
        170.0,
        WATER[1],
        u64::from(seed) + b.floor() as u64,
    );
    for t in it.all("squirts") {
        let foe = t.who[0];
        let way = angle(at, s.foot(foe));
        let from = up(polar(at, way, 48.0), 16.0);
        let (to, _) = s.side(foe, at);
        let fly = Throw::new(from, to, 74.0).in_view(s, 14.0);
        stream(fx, &fly, seg(b, t.b - 0.1, t.b + 0.25), seg(b, t.b - SPOUTS, t.b), 13.0);
        let age = (b - t.b) * s.beat;
        fx.blow(
            to,
            Some(way),
            WATER[2],
            0.7,
            age,
            u64::from(t.sq[0].c.unsigned_abs()) + u64::from(seed),
        );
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

// ---- SPIN CYCLE

const ENAMEL: Tones = [[150.0, 160.0, 180.0], [206.0, 214.0, 226.0], [246.0, 249.0, 252.0]];
const SUDS: Tones = [[78.0, 104.0, 128.0], [112.0, 144.0, 168.0], [162.0, 192.0, 208.0]];
/// How far below the middle of its door the machine's feet are.
const FEET: f64 = -68.0;
/// The big beat, and how long the last spin takes, for a machine that has come on the first beat.
const HIT: f64 = 3.0;
const LAST: f64 = 2.0;

/// It falls out of the sky and is round the enemy on the first beat.
fn the_washer_drops(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.told("drops").and_then(|t| t.who.first().copied()) else {
        return;
    };
    if !(-3.7..-3.0).contains(&b) {
        return;
    }
    let (u, (x, y, h)) = (ei(seg(b, -3.7, -3.0)), s.mid(foe));
    fx.floor()
        .ellipse((x, y + 10.0), 20.0 + 46.0 * u, 16.0 + 36.0 * u, INK, 0.5 * u);
    let from = headroom(s, (x, y, 0.0)) + 260.0;
    let at = (x, y, lerp(from, h, u));
    let sways = Sways {
        roll: 7.0 * (1.0 - u),
        ..Sways::default()
    };
    machine(fx, s, at, &sways, 0.0, b);
    door(fx, at, &sways, 0.0);
}

/// How the machine stands just now: lifted, tilted (degrees) and pressed down, 0 to 1.
#[derive(Clone, Copy, Default)]
struct Sways {
    up: f64,
    roll: f64,
    press: f64,
}

/// When the last spin of machine `it` ends: as it spits its enemy out.
fn spat(it: &Stay) -> f64 {
    it.all("spits").next().map_or(f64::INFINITY, |t| t.b)
}

/// How it trembles, jolts and hops, `b` beats after it has come.
fn sways(it: &Stay, b: f64) -> Sways {
    let full = seg(b, 0.0, 2.8) * (1.0 - seg(b, HIT, HIT + 0.2));
    let end = spat(it);
    let last = seg(b, end - LAST, end - LAST + 0.3) * (1.0 - seg(b, end, end + 0.1));
    let beat = b.rem_euclid(1.0);
    let hums = if b > HIT + 0.8 && last <= 0.0 {
        hop(beat, 0.0, 0.4)
    } else {
        0.0
    };
    Sways {
        up: 34.0 * hop(b, HIT, HIT + 0.42) + 5.0 * last * hop((4.0 * b).rem_euclid(1.0), 0.0, 1.0),
        roll: 2.0 * full * wave(5.0 * b) + 9.0 * hop(b, HIT, HIT + 0.42) + 8.0 * last * wave(2.0 * b) + 1.5 * hums,
        press: 0.16 * hop(b, 0.0, 0.35) + 0.14 * hop(b, HIT + 0.40, HIT + 0.75) + 0.045 * hums,
    }
}

/// How often its drum has turned.
fn drum(it: &Stay, b: f64) -> f64 {
    let last = spat(it) - LAST;
    let mut turns = 0.25 * b.min(HIT) * b.min(HIT) + 0.35 * (b.min(last) - HIT).max(0.0);
    let fast = (b - last).clamp(0.0, LAST);
    turns += 1.1 * fast * fast;
    turns
}

/// The page the machine is drawn on: its middle is that of its door, and it faces the viewer.
fn front(at: P3, sways: &Sways) -> Place {
    let face = Place::facing(up((at.0, at.1), at.2 + sways.up), sways.roll.to_radians());
    let (wide, high) = (1.0 + 0.5 * sways.press, 1.0 - sways.press);
    let sized = |v: P3, k: f64| (v.0 * k, v.1 * k, v.2 * k);
    Place {
        at: face.point((0.0, FEET * (1.0 - high))),
        x: sized(face.x, wide),
        y: sized(face.y, high),
    }
}

/// The machine but for its door: white, a strip with a drawer, two lamps and a dial, and four feet. `works` turns its dial.
fn machine(fx: &mut Fx, s: &Scene, at: P3, sways: &Sways, works: f64, b: f64) {
    let page = front(at, sways);
    let mut t = Tool::new(page.moved(behind(page.at, 34.0)));
    // (the side that looks to the middle of the stage shows)
    let side = if at.0 < 0.5 * s.geo.side() { 1.0 } else { -1.0 };
    for x in [-44.0, 44.0] {
        t.slab(
            &[
                (x - 9.0, FEET),
                (x + 9.0, FEET),
                (x + 9.0, FEET + 10.0),
                (x - 9.0, FEET + 10.0),
            ],
            INK,
        );
    }
    t.slab(
        &[
            (60.0 * side, -62.0),
            (74.0 * side, -48.0),
            (74.0 * side, 108.0),
            (60.0 * side, 90.0),
        ],
        ENAMEL[0],
    )
    .slab(
        &[
            (-60.0, 90.0),
            (60.0, 90.0),
            (60.0 + 14.0 * side, 108.0),
            (-60.0 + 14.0 * side, 108.0),
        ],
        WHITE,
    )
    .slab(&[(-60.0, -62.0), (60.0, -62.0), (60.0, 90.0), (-60.0, 90.0)], ENAMEL[2])
    .slab(
        &[(-60.0, -62.0), (60.0, -62.0), (60.0, -52.0), (-60.0, -52.0)],
        ENAMEL[0],
    )
    .slab(&[(-60.0, 60.0), (60.0, 60.0), (60.0, 90.0), (-60.0, 90.0)], ENAMEL[1])
    .slab(&[(-60.0, 57.0), (60.0, 57.0), (60.0, 61.0), (-60.0, 61.0)], PAINT[1])
    // the drawer, the lamps, the dial
    .slab(&[(-53.0, 65.0), (-14.0, 65.0), (-14.0, 85.0), (-53.0, 85.0)], WHITE)
    .slab(&[(-44.0, 68.0), (-23.0, 68.0), (-23.0, 73.0), (-44.0, 73.0)], ENAMEL[0]);
    let on = |k: f64| if (2.0 * b + k).rem_euclid(1.0) < 0.5 { 1.0 } else { 0.35 };
    let lamp = |col: V3, k: f64| col.map(|c| c * k);
    t.oval((-2.0, 75.0), 5.5, 5.5, lamp([255.0, 72.0, 64.0], on(0.0)))
        .oval((13.0, 75.0), 5.5, 5.5, lamp([90.0, 230.0, 110.0], on(0.5)))
        .oval((40.0, 75.0), 13.0, 13.0, INK)
        .oval((40.0, 75.0), 10.0, 10.0, WHITE);
    let (dx, dy) = polar((0.0, 0.0), 0.5 * dmath::PI - works * dmath::TAU, 9.0);
    t.rod((40.0, 75.0), (40.0 + dx, 75.0 + dy), 2.6, PAINT[1]);
    fx.tool(t);
}

/// Its round door, which lies before the glass ball in it: a ring of chrome that turns on its left side as it opens (0 to 1).
fn door(fx: &mut Fx, at: P3, sways: &Sways, open: f64) {
    let page = front(at, sways);
    let mut t = Tool::new(page.moved(behind(page.at, -34.0)));
    let wide = dmath::cos(2.3 * open);
    let turned = |x: f64, y: f64| (-52.0 + (x + 52.0) * wide, y);
    let ring: Vec<(f64, f64)> = (0..=28)
        .map(|i| {
            let (x, y) = polar((0.0, 0.0), f64::from(i) * dmath::TAU / 28.0, 49.0);
            turned(x, y)
        })
        .collect();
    t.slab(
        &[(-62.0, -14.0), (-48.0, -14.0), (-48.0, 14.0), (-62.0, 14.0)],
        ENAMEL[0],
    )
    .taper(&ring, 7.0, 7.0, STEEL[2])
    .metal();
    let grip = [(44.0, -13.0), (59.0, -11.0), (59.0, 11.0), (44.0, 13.0)].map(|(x, y)| turned(x, y));
    t.slab(&grip, STEEL[0]);
    fx.tool(t);
}

/// The grey water in the window: `level` high on the page, with foam on it; and the instrument that goes round in it.
fn suds(fx: &mut Fx, s: &Scene, foe: usize, level: f64, turns: f64, b: f64, seed: u32) {
    let page = s.inside(foe);
    let wavy = |x: f64| level + 3.5 * wave(x / 46.0 + 1.5 * b) + 0.12 * x * wave(0.9 * b);
    let mut line: Vec<(f64, f64)> = (0..=8)
        .map(|i| f64::from(i) * 11.0 - 44.0)
        .map(|x| (x, wavy(x)))
        .collect();
    let top = line.clone();
    line.extend([(44.0, -46.0), (-44.0, -46.0)]);
    let mut t = Tool::new(page);
    t.slab(&line, SUDS[1]);
    let mut deep: Vec<(f64, f64)> = top.iter().map(|&(x, y)| (x, y - 20.0)).collect();
    deep.extend([(44.0, -46.0), (-44.0, -46.0)]);
    t.slab(&deep, SUDS[0]);
    fx.inside(t);
    let mut foam = Tool::new(page);
    for i in 0..7u64 {
        let d = |n: u64| dice(seed, 500 + 10 * i + n);
        let x = -36.0 + 12.0 * i as f64;
        foam.dot((x, wavy(x) + 2.0), 6.0 + 4.5 * d(1) + 1.5 * wave(b + d(2)), FOAM);
    }
    for i in 0..3u64 {
        let u = (0.8 * b + dice(seed, 580 + i)).rem_euclid(1.0);
        let at = (-22.0 + 20.0 * i as f64, lerp(-40.0, level - 4.0, u));
        foam.dot(at, 3.5, SUDS[2]);
    }
    fx.inside(foam);
    // (it is carried up on one side and falls down on the other)
    let at = page.point(polar((0.0, 0.0), -turns * dmath::TAU, 8.0));
    fx.inside(Card::instrument(foe, page.moved(at)).size(0.92).roll(360.0 * turns));
}

/// Soap bubbles out of the drawer, `u` (0 to 1) through their life.
fn bubbles(fx: &mut Fx, page: &Place, u: f64, n: u64, seed: u32) {
    let from = page.point((-34.0, 82.0));
    for i in 0..n {
        let d = |k: u64| dice(seed, 600 + 10 * i + k);
        let life = 0.65 + 0.35 * d(1);
        let k = u / life;
        if !(0.02..1.0).contains(&k) {
            continue;
        }
        let r = (9.0 + 10.0 * d(2)) * eo(4.0 * k).min(1.0);
        let at = (
            from.0 + (150.0 * d(3) - 62.0) * eo(k) + 7.0 * wave(1.5 * k + d(4)),
            from.1 + 10.0,
            from.2 + (50.0 + 110.0 * d(5)) * k,
        );
        let mut t = Tool::new(Place::facing(at, 0.0));
        t.dot((0.0, 0.0), r, [168.0, 226.0, 250.0])
            .oval((0.32 * r, -0.36 * r), 0.36 * r, 0.24 * r, [250.0, 176.0, 226.0])
            .oval((-0.34 * r, 0.36 * r), 0.3 * r, 0.22 * r, WHITE);
        fx.tool(t);
    }
}

/// The machine stands round its enemy, washes it, jolts on the big beat and hums on; as that one's turn starts it hops off with it,
/// and springs away as it has spat it out.
fn washer(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let (end, seed) = (spat(it), it.id);
    let gone = seg(b, it.goes + 0.12, it.goes + 0.75);
    let (x, y, h) = s.mid(foe);
    let sways = sways(it, b);
    // (the ball is where the door is: [`washed`] has moved it, but it flops out in the end)
    let at = if b < it.goes {
        (x, y, h - sways.up)
    } else {
        up(
            s.at(it
                .did
                .last()
                .map_or(it.came.sq[0], |t| *t.sq.last().unwrap_or(&it.came.sq[0]))),
            MID,
        )
    };
    let at = (at.0, at.1, at.2 + 900.0 * ei(gone));
    let foot = (at.0, at.1);
    if gone < 1.0 {
        let open = eo(seg(b, it.goes, it.goes + 0.2));
        machine(fx, s, at, &sways, 0.5 * drum(it, b), b);
        door(fx, at, &sways, open);
    }
    if b < it.goes {
        let fills = eo(seg(b, 0.1, 2.6)) * (1.0 - 0.75 * seg(b, end - 1.4, end));
        suds(fx, s, foe, lerp(-52.0, 6.0, fills), drum(it, b), b, seed);
    }
    let page = front(at, &sways);
    // clunk
    if let Some(u) = after(b, 0.0, 0.8) {
        fx.dust(foot, 92.0, u, seed.into());
        fx.shock(foot, 120.0, seg(u, 0.0, 0.6), WHITE);
    }
    // the big beat
    let age = (b - HIT) * s.beat;
    let struck = page.point((46.0, -44.0));
    fx.blow(struck, None, WATER[2], 1.2, age, seed.into());
    if let Some(u) = after(b, HIT, 1.8) {
        bubbles(fx, &page, u, 13, seed);
        fx.splash(
            page.point((0.0, -40.0)),
            u * 1.8 * s.beat,
            0.5,
            12,
            280.0,
            WATER[1],
            seed.into(),
        );
    }
    if let Some(u) = after(b, HIT + 0.42, 0.7) {
        fx.dust(foot, 80.0, u, u64::from(seed) + 1);
    }
    // a bubble or two on every beat after
    if b > HIT + 1.0 && b < end - LAST {
        let n = b.floor();
        bubbles(fx, &page, b - n, 2, seed + n as u32);
    }
    for t in it.all("hop") {
        if let Some(u) = after(b, t.b, 0.6) {
            let to = s.at(t.sq[1]);
            fx.dust(to, 84.0, u, u64::from(seed) + t.b as u64);
            fx.splash(
                up(to, 30.0),
                u * 0.6 * s.beat,
                0.35,
                6,
                260.0,
                FOAM,
                u64::from(seed) + (4.0 * t.b) as u64,
            );
        }
    }
    for t in it.all("bumps") {
        let (spot, way) = s.side(t.who[0], foot);
        fx.blow(
            spot,
            Some(way),
            GOLD,
            1.0,
            (b - t.b) * s.beat,
            u64::from(seed) + t.b as u64,
        );
    }
    // it is out, and wears a sock
    if let Some(u) = after(b, end, 1.9) {
        let foot = s.at(it.did.last().map_or(it.came.sq[0], |t| t.sq[0]));
        puddle(
            fx,
            foot,
            84.0 * eo(seg(u, 0.0, 0.2)) * (1.0 - seg(u, 0.7, 1.0)),
            b,
            seed,
        );
        fx.splash(
            up((foot.0, foot.1 + 30.0), 40.0),
            u * 1.9 * s.beat,
            0.6,
            16,
            300.0,
            WATER[1],
            seed.into(),
        );
        if s.there(foe) {
            sock(fx, s.top(foe), seg(u, 0.02, 0.12), 1.0 - seg(u, 0.9, 1.0), b);
        }
    }
}

/// A red sock that hangs over the top of a ball at `top`: it flops down (`on` 0 to 1).
fn sock(fx: &mut Fx, top: P3, on: f64, size: f64, b: f64) {
    if on <= 0.0 || size <= 0.0 {
        return;
    }
    let at = (top.0, top.1 + 8.0, top.2 + 8.0 + 60.0 * (1.0 - eo(on)));
    let mut t = Tool::sized(Place::facing(at, 0.08 * wave(b)), size);
    let red = [232.0, 40.0, 48.0];
    // its leg over the top, its heel and its foot down the side
    t.taper(
        &[(-26.0, -8.0), (-8.0, 2.0), (12.0, -2.0), (25.0, -20.0), (30.0, -40.0)],
        13.0,
        12.0,
        red,
    )
    .taper(&[(30.0, -42.0), (42.0, -50.0), (56.0, -50.0)], 13.0, 11.5, red)
    .dot((26.0, -47.0), 9.5, WHITE)
    .dot((60.0, -50.0), 11.0, WHITE)
    .oval((-31.0, -10.0), 7.0, 11.0, [128.0, 16.0, 26.0])
    .slab(&[(-21.0, -17.0), (-15.0, -14.0), (-20.0, 10.0), (-26.0, 7.0)], WHITE)
    .slab(&[(-9.0, -11.0), (-3.0, -11.0), (-4.0, 15.0), (-10.0, 14.0)], WHITE);
    fx.tool(t);
}

/// The one in the machine is its window; then it flops out. Whoever is bumped is dented.
fn washed(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if let Some(t) = it
        .all("bumps")
        .find(|t| t.who.first() == Some(&who) && (-0.2..0.4).contains(&(b - t.b)))
    {
        // (pushed aside by the machine as it comes, before it jumps)
        let k = hop(b, t.b - 0.2, t.b + 0.4);
        let (x, y) = polar((0.0, 0.0), angle(s.at(t.sq[0]), s.at(t.sq[1])), 48.0 * k);
        return Body {
            by: (x, y, 0.0),
            roll: 20.0 * k * x.signum(),
            squash: (1.0 - 0.2 * k, 1.0 + 0.1 * k),
            ..Body::SAME
        };
    }
    if it.came.who.first() != Some(&who) || b < 0.0 {
        return Body::SAME;
    }
    if b < it.goes {
        let w = sways(it, b);
        let (_, dy, dh) = front((0.0, 0.0, 0.0), &w).at;
        return Body {
            by: (0.0, dy, dh),
            empty: true,
            ring: 0.0,
            ..Body::SAME
        };
    }
    let u = b - it.goes;
    let k = 0.22 * hop(u, 0.42, 0.75);
    Body {
        by: (0.0, 34.0 * hop(u, 0.0, 0.9), 46.0 * hop(u, 0.0, 0.42)),
        roll: 24.0 * dmath::exp(-2.0 * u) * wave(1.6 * u),
        squash: (1.0 + k, 1.0 - k),
        ring: seg(u, 0.0, 0.4),
        ..Body::SAME
    }
}
