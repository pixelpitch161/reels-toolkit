//! Soprillo Sax, the tiniest: a yellow spark that is always somewhere else.

use super::prelude::*;
use bf_picture::dive::air::Band;
use bf_picture::dive::tricks::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => run_rings(fx, s, p, b),
        Slot::Lv2 => swaps_sizes(fx, s, p, b),
        Slot::Lv3 => closes_the_ring(fx, s, p, b),
        Slot::Low => dives(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "sizes" => sizes(fx, s, it, b),
        "world" => world(fx, s, it, b),
        "inside" => rattles(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => runs(s, p, b, who),
        Slot::Lv2 => between_the_rings(p, b, who),
        Slot::Lv3 if who != p.who => zapped(p, b, who),
        Slot::Lv3 => Body::SAME,
        Slot::Low => diving(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "sizes" => sized(s, it, b, who),
        "world" => it
            .all("shock")
            .filter(|t| t.who.first() == Some(&who))
            .fold(Body::SAME, |all, t| all.and(shaken(b - t.b, it.id))),
        "inside" => rattled(s, it, b, who),
        _ => Body::SAME,
    }
}

// ---- live wire

/// The yellow of its lacquer, and what is under it.
const CANARY: V3 = [255.0, 232.0, 30.0];
const AMBER: V3 = [255.0, 168.0, 24.0];
const CHINA: V3 = [244.0, 242.0, 234.0];
const DARK: V3 = [74.0, 46.0, 20.0];

/// `p` by `d` nearer to the camera: drawn over what is there, at the same place in the picture.
fn nearer(p: P3, d: f64) -> P3 {
    (p.0, p.1 + d, p.2 + d)
}

/// Live wire along `pts`: a white spark hops along it in hard steps, and it glows.
fn live(fx: &mut Fx, pts: &[P3], r: f64, b: f64, seed: u32) {
    if pts.len() < 2 || r < 0.3 {
        return;
    }
    let tube: Vec<(P3, f64)> = pts.iter().map(|&p| (p, r)).collect();
    fx.pipe(&tube, CANARY, 0.4);
    for p in pts.iter().step_by(3) {
        fx.glow(*p, 15.0, CANARY, 0.35);
    }
    let tick = (8.0 * b).floor();
    for k in 0..2u64 {
        let i = (dice(seed.wrapping_add(tick as i32 as u32), k) * (pts.len() - 1) as f64) as usize;
        let p = nearer(pts[i], 5.0);
        let a = dice(seed, 31 * k + tick.rem_euclid(97.0) as u64) * dmath::TAU;
        let q = moved(p, (15.0 * dmath::cos(a), 4.0, 9.0 + 8.0 * dmath::sin(a)));
        fx.bolt(&[p, q], 4.0, WHITE, 1.0, tick.rem_euclid(1000.0) as u64 + k);
    }
}

/// A knob of white china on a pin, `k` of it out of the boards: the wire hangs on it, at the height this gives back.
fn knob(fx: &mut Fx, at: (f64, f64), k: f64) -> P3 {
    let h = 24.0 * k;
    if k > 0.05 {
        let mut t = Tool::new(Place::facing(up(at, 0.0), 0.0));
        t.oval((0.0, 1.0), 9.0 * k, 4.0 * k, DARK)
            .rod((0.0, 0.0), (0.0, h), 3.6 * k, DARK)
            .oval((0.0, h - 9.0 * k), 11.5 * k, 5.0 * k, CHINA)
            .oval((0.0, h - 1.0 * k), 9.0 * k, 5.0 * k, CHINA)
            .dot((0.0, h + 5.0 * k), 5.0 * k, CHINA);
        fx.tool(t);
    }
    up(at, h + 1.0)
}

/// A drawn lightning through `pts`, `w` wide with teeth `teeth` big: another one for each `flick`.
fn zigzag(fx: &mut Fx, pts: &[P3], w: f64, teeth: f64, flick: u64) {
    if w < 0.5 {
        return;
    }
    let mut line: Vec<(P3, f64)> = Vec::new();
    let mut side = if flick.is_multiple_of(2) { 1.0 } else { -1.0 };
    let last = pts.len().saturating_sub(2);
    for (i, q) in pts.windows(2).enumerate() {
        let (p, q) = (q[0], q[1]);
        // (as it is seen: what goes up on the page is higher or further back)
        let (x, y) = (q.0 - p.0, 0.7 * (q.1 - p.1) - 0.7 * (q.2 - p.2));
        let long = dmath::hypot(x, y).max(1.0);
        let n = (long / (1.8 * teeth)).round().max(2.0) as u64;
        for j in 0..n {
            let r = |k: u64| dice((flick % 1000) as u32, 97 * i as u64 + 7 * j + k);
            let u = (j as f64 + 0.35 * (r(0) - 0.5) * f64::from(u8::from(j > 0))) / n as f64;
            let off = if j == 0 {
                0.0
            } else {
                side * teeth * (0.8 + 0.45 * r(1))
            };
            side = -side;
            let at = between(p, q, u);
            let (dx, dy) = (-y / long * off, x / long * off);
            line.push(((at.0 + dx, at.1, at.2 - dy), w * (0.36 + 0.2 * r(2))));
        }
        if i == last {
            line.push((q, 0.25 * w));
        }
    }
    if let Some(first) = line.first_mut() {
        first.1 = 0.25 * w;
    }
    // (a little one is one piece: there are many of them)
    let small = w < 12.0;
    for (p, _) in line.iter().skip(1).step_by(if small { 4 } else { 2 }) {
        fx.glow(*p, 2.2 * w, CANARY, 0.4);
    }
    let band = Band {
        pts: line.into(),
        col: CANARY,
        core: 0.34,
        ink: true,
        a: 1.0,
    };
    fx.band(band, if small { 99 } else { 1 });
}

/// What a shock does to somebody, `u` beats after it: a hop, and the glass goes light and dark in turns.
fn shaken(u: f64, seed: u32) -> Body {
    if !(0.0..1.1).contains(&u) {
        return Body::SAME;
    }
    let left = 1.0 - seg(u, 0.25, 1.1);
    let on = (16.0 * u).floor();
    let flick = if u < 0.55 && on.rem_euclid(2.0) > 0.5 { 1.0 } else { 0.0 };
    let side = dice(seed, on as u64) - 0.5;
    Body {
        by: (9.0 * side * left, 0.0, 40.0 * hop(u, 0.0, 0.5)),
        roll: 24.0 * side * left,
        tint: [1.0 - 0.72 * flick, 1.0 - 0.76 * flick, 1.0 - 0.55 * flick],
        glow: if u < 0.55 { 0.35 * (1.0 - flick) } else { 0.0 },
        ..Body::SAME
    }
}

/// Everybody it hits with its move jumps from the shock.
fn zapped(p: &Played, b: f64, who: usize) -> Body {
    let its = p.blows.iter().filter(|h| h.who == who);
    its.fold(Body::SAME, |all, h| all.and(shaken(b - h.b, p.sn)))
}

/// Little lightning all over somebody's ball, and smoke from it after that, `u` beats after the shock.
fn crackles(fx: &mut Fx, s: &Scene, who: usize, u: f64, seed: u32) {
    let Some((c, r)) = s.ball(who) else { return };
    if (0.0..0.8).contains(&u) {
        let tick = (12.0 * u).floor() as u64;
        for k in 0..3u64 {
            let a = dice(seed, 7 * tick + k) * dmath::TAU;
            let at = |a: f64, d: f64| nearer((c.0 + d * r * dmath::cos(a), c.1, c.2 + d * r * dmath::sin(a)), 0.9 * r);
            let turn = 0.9 + 0.5 * dice(seed, 90 + 7 * tick + k);
            fx.bolt(
                &[at(a, 1.05), at(a + 0.5 * turn, 0.6), at(a + turn, 1.12)],
                7.0,
                CANARY,
                1.0 - seg(u, 0.55, 0.8),
                tick + 5 * k,
            );
        }
    }
    for k in 0..3u32 {
        if let Some(v) = after(u, 0.45 + 0.22 * f64::from(k), 0.9) {
            let x = 16.0 * (f64::from(k) - 1.0);
            fx.puff((c.0 + x, c.1, c.2 + r + 40.0 * v), 13.0, SOOT, v, u64::from(seed + k));
        }
    }
}

// ---- Run rings

/// How high the wire hangs while it lies about, and when it whips straight.
const LOW: f64 = 12.0;
const WHIPS: f64 = -0.16;

/// Between when and when the wire is laid, in beats.
fn laid(p: &Played, t: &Told) -> (f64, f64) {
    let n = t.n as usize;
    let starts = match n {
        0 => p.steps.first().map(|x| x.0.0),
        n => p.steps.get(n - 1).map(|x| x.0.1),
    };
    let ends = p.steps.last().map(|x| x.0.1);
    (starts.unwrap_or(-1.5), ends.unwrap_or(-1.0))
}

fn run_rings(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("snap") else { return };
    let (Some(&a), Some(&z)) = (t.sq.first(), t.sq.last()) else {
        return;
    };
    let (starts, ends) = laid(p, t);
    // yellow after-images, as long as it runs
    if b < ends + 0.15 {
        for i in 1..=4u32 {
            let then = p.one + (b - 0.09 * f64::from(i)) * s.beat;
            let at = s.mid_at(p.who, then);
            if dist((at.0, at.1), s.foot(p.who)) > 7.0 {
                fx.ghost(at, p.who, MID, CANARY, 0.5 - 0.1 * f64::from(i));
            }
        }
    }
    if b < starts - 0.1 || b > 1.9 {
        return;
    }
    let (a, z) = (s.at(a), s.at(z));
    // the peg on the first square, and what the wire hangs on at the other end
    let peg = knob(
        fx,
        a,
        spring(seg(b, starts - 0.1, starts + 0.25)) * (1.0 - ei(seg(b, 1.4, 1.8))),
    );
    fx.star(nearer(peg, 8.0), 22.0, CANARY, (b - starts) * s.beat, u64::from(p.sn));
    let now = b.clamp(starts, ends);
    const N: usize = 30;
    let end = if b < 0.0 { s.foot(p.who) } else { z };
    let tight = ei(seg(b, WHIPS, 0.0));
    // it is pulled while the sax leans back, and trembles
    let pulls = 0.16 * eo(seg(b, ends, WHIPS)) + 0.84 * tight;
    let pts: Vec<P3> = (0..=N)
        .map(|i| {
            let u = i as f64 / N as f64;
            let lay = if i == N && b < 0.0 {
                end
            } else if i == 0 {
                a
            } else {
                s.foot_at(p.who, p.one + s.beat * lerp(starts, now, u))
            };
            let line = along(a, end, u);
            let q = along(lay, line, pulls);
            let sag = bump(u);
            let shiver = if b > ends && b < 0.0 {
                3.0 * wave(9.0 * b + 0.35 * i as f64) * sag
            } else {
                0.0
            };
            // from the peg down to the boards, and up again to the sax
            let h = lerp(peg.2.min(25.0), 30.0, u) - (18.0 * (1.0 - tight)) * dmath::pow(sag, 0.5);
            (q.0 + shiver, q.1, h.max(LOW * 0.6))
        })
        .collect();
    let thin = 1.0 - seg(b, 0.9, 1.5);
    live(fx, &pts, 3.4 * thin, b, p.sn);
    if b < 0.0 {
        return;
    }
    let flick = (14.0 * b).floor() as u64;
    // one fat zigzag from end to end, through everybody it goes through
    if b < 0.7 {
        let mut way = vec![nearer(up(a, 27.0), 6.0)];
        way.extend(t.who.iter().map(|&w| nearer(s.mid(w), 1.1 * MID)));
        way.push(nearer(up(z, 34.0), 6.0));
        let k = 1.0 - seg(b, 0.45, 0.7);
        zigzag(fx, &way, 25.0 * k.sqrt(), 19.0, flick);
        fx.lane(a, z, 60.0, CANARY, 0.5 * k);
    }
    for h in p.blows.iter().filter(|h| b >= h.b) {
        let (at, _) = s.side(h.who, (s.foot(h.who).0, s.foot(h.who).1 - 60.0));
        fx.blow(
            at,
            None,
            CANARY,
            1.15,
            (b - h.b) * s.beat,
            u64::from(p.sn) + h.who as u64,
        );
        fx.embers(
            s.mid(h.who),
            -1.2,
            b * s.beat,
            0.6,
            14,
            320.0,
            WHITE,
            u64::from(p.sn) + 9,
        );
        crackles(fx, s, h.who, b - h.b, p.sn + h.who as u32);
    }
}

fn runs(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who != p.who {
        return zapped(p, b, who);
    }
    let Some(t) = p.told("snap") else { return Body::SAME };
    let (_, ends) = laid(p, t);
    let (Some(&a), Some(&z)) = (t.sq.first(), t.sq.last()) else {
        return Body::SAME;
    };
    if b < ends + 0.1 {
        // it lies into its run
        let (x0, x1) = (s.foot_at(who, s.t - 0.06 * s.beat).0, s.foot(who).0);
        let fast = ((x1 - x0) / 16.0).clamp(-1.0, 1.0);
        return Body {
            roll: 20.0 * fast,
            squash: (1.0 + 0.1 * fast.abs(), 1.0 - 0.08 * fast.abs()),
            ..Body::SAME
        };
    }
    // it leans on the wire, and is jerked forward as that snaps
    let way = angle(s.at(a), s.at(z));
    let pull = eo(seg(b, ends + 0.1, WHIPS)) * (1.0 - eo(seg(b, WHIPS, 0.1)));
    let jerk = hop(b, WHIPS, 0.5);
    let (c, d) = (dmath::cos(way), dmath::sin(way));
    Body {
        by: (
            (9.0 * pull - 5.0 * jerk) * c,
            (9.0 * pull - 5.0 * jerk) * d,
            10.0 * jerk,
        ),
        roll: 15.0 * pull * c,
        ..Body::SAME
    }
}

// ---- YOUR OWN SIZE

/// How big the giant is, and the marble; when that one shrinks and the other one grows.
const GIANT: f64 = 2.0;
const MARBLE: f64 = 0.42;
const POPS: [f64; 2] = [0.0, 0.16];

/// A hoop round `mid`, `r` out: tipped over by `tip` and turned by `turn`.
fn hoop(fx: &mut Fx, mid: P3, r: f64, tip: f64, turn: f64, w: f64) {
    const N: u32 = 28;
    let (ct, st) = (dmath::cos(tip), dmath::sin(tip));
    let (c, q) = (dmath::cos(turn), dmath::sin(turn));
    let pts: Vec<(P3, f64)> = (0..=N)
        .map(|i| {
            let a = f64::from(i % N) * dmath::TAU / f64::from(N);
            let (x, y) = (r * dmath::cos(a), r * dmath::sin(a));
            (moved(mid, (x * c - y * ct * q, x * q + y * ct * c, y * st)), w / 2.0)
        })
        .collect();
    fx.band(
        Band {
            pts: pts.into(),
            col: CANARY,
            core: 0.3,
            ink: true,
            a: 1.0,
        },
        2,
    );
}

fn swaps_sizes(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(&foe) = p.told("sizes").and_then(|t| t.who.first()) else {
        return;
    };
    for (i, who) in [foe, p.who].into_iter().enumerate() {
        let pops = POPS[i];
        let (mid, r) = s.ball(who).unwrap_or((s.mid(who), MID));
        if b > -3.0 && b < pops {
            // two rings, faster and faster; then one ball is squeezed by them, and the other one bursts them
            let k = spring(seg(b, -3.0 + 0.12 * i as f64, -2.4));
            let fast = 0.7 * b + 0.22 * (b + 3.0) * (b + 3.0);
            let last = ei(seg(b, pops - 0.3, pops));
            let size = r + 15.0 + if i == 0 { -24.0 * last } else { 34.0 * last };
            let beat = 1.0 - seg(b - b.floor(), 0.0, 0.4);
            for j in 0..2u32 {
                let way = if j == 0 { 1.0 } else { -1.0 };
                hoop(
                    fx,
                    mid,
                    size * k,
                    0.5 + 0.55 * f64::from(j) + 0.12 * wave(0.5 * b),
                    way * dmath::TAU * fast + f64::from(j),
                    8.0 + 4.0 * beat,
                );
            }
        }
        if b >= pops {
            let age = (b - pops) * s.beat;
            let foot = s.foot(who);
            let seed = u64::from(p.sn) + 3 * i as u64;
            fx.star(
                nearer(up(foot, MID), 40.0),
                if i == 0 { 74.0 } else { 110.0 },
                CANARY,
                age,
                seed,
            );
            if let Some(u) = after(b, pops, 0.8) {
                let r = if i == 0 { 34.0 } else { 58.0 };
                cloud(fx, up(foot, 20.0), r, 7, SMOKE, u, p.sn + i as u32);
                fx.dust(foot, if i == 0 { 60.0 } else { 150.0 }, u, seed);
            }
            if i == 0 {
                fx.blow(up((foot.0, foot.1 + 16.0), 26.0), None, CANARY, 0.7, age, seed + 9);
            } else {
                fx.shock(foot, 170.0, seg(b, pops, pops + 0.7), CANARY);
            }
        }
    }
}

fn between_the_rings(p: &Played, b: f64, who: usize) -> Body {
    let foe = p.told("sizes").and_then(|t| t.who.first());
    if b >= 0.0 || who != p.who && Some(&who) != foe {
        return Body::SAME;
    }
    // both shiver, more and more
    let k = seg(b, -1.5, 0.0);
    let last = seg(b, -0.3, 0.0);
    let small = if who == p.who { 0.12 } else { -0.16 };
    Body {
        by: (3.0 * k * wave(8.0 * b), 0.0, 0.0),
        squash: (1.0 + small * last, 1.0 + small * last),
        ..Body::SAME
    }
}

/// How big somebody is that has been `big` since beat `at`, until it is as ever again after beat `goes`.
fn grown(b: f64, at: f64, goes: f64, big: f64) -> f64 {
    let k = spring(seg(b, at, at + 0.45)) - spring(seg(b, goes, goes + 0.45));
    lerp(1.0, big, k)
}

fn sized(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let foe = it.came.who.first() == Some(&who);
    if who != it.by && !foe {
        return Body::SAME;
    }
    if who == it.by {
        // every step of the giant shakes it a little
        let lands = it.all("thump").map(|t| hop(b, t.b, t.b + 0.3)).fold(0.0, f64::max);
        return Body {
            scale: grown(b, POPS[1], it.goes + POPS[1], GIANT),
            squash: (1.0 + 0.08 * lands, 1.0 - 0.1 * lands),
            ..Body::SAME
        };
    }
    let (roll, on) = rolling(s, it, b, who);
    Body {
        scale: grown(b, POPS[0], it.goes, MARBLE),
        by: (2.5 * on * wave(7.0 * b), 0.0, 4.0 * on * wave(3.5 * b).abs()),
        roll,
        ring: lerp(1.0, 0.75, seg(b, 0.0, 0.3)),
        ..Body::SAME
    }
}

/// The marble runs and runs and gets nowhere: how far round it is, in degrees, and how much it runs just now.
fn rolling(s: &Scene, it: &Stay, b: f64, who: usize) -> (f64, f64) {
    let (mut roll, mut on) = (0.0, 0.0);
    for t in it.all("runs") {
        let (a, z) = (t.b + 0.35, t.b + 2.0);
        // (the way it is going to go)
        let then = it.from + (t.b + 2.4) * s.beat;
        let way = if s.foot_at(who, then).0 < s.foot_at(who, it.from + t.b * s.beat).0 {
            -1.0
        } else {
            1.0
        };
        roll += way * 1080.0 * seg(b, a, z);
        on = f64::max(on, there(b, a, z, 0.15));
    }
    (roll, on)
}

fn sizes(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let (roll, on) = rolling(s, it, b, foe);
    if on > 0.0 {
        // dust flies from under it
        let foot = s.foot(foe);
        let back = if roll >= 0.0 { -1.0 } else { 1.0 };
        for k in 0..5u32 {
            let u = (2.6 * b + f64::from(k) / 5.0).rem_euclid(1.0);
            let at = (foot.0 + back * (12.0 + 46.0 * u), foot.1 + 4.0, 5.0 + 16.0 * u);
            fx.puff(at, 11.0 * on, SMOKE, u, u64::from(it.id + k));
        }
        for k in 0..3u32 {
            let y = foot.1 + 3.0 + 5.0 * f64::from(k);
            let x = foot.0 + back * (16.0 + 6.0 * f64::from(k));
            fx.trail(&[(x + back * 26.0, y, 5.0), (x, y, 5.0)], 4.0, WHITE, 0.8 * on);
        }
    }
    for t in it.all("thump") {
        if let (Some(u), Some(&q)) = (after(b, t.b, 0.7), t.sq.first()) {
            fx.dust(s.at(q), 118.0, u, u64::from(it.id));
            fx.shock(s.at(q), 112.0, u, CANARY);
        }
    }
    // pop, pop, back again
    if b >= it.goes {
        for (i, who) in [foe, it.by].into_iter().enumerate() {
            let at = it.goes + POPS[i];
            let mid = nearer(up(s.foot(who), MID), 40.0);
            fx.star(mid, 84.0, CANARY, (b - at) * s.beat, u64::from(it.id) + i as u64);
            if let Some(u) = after(b, at, 0.6) {
                cloud(fx, up(s.foot(who), 20.0), 36.0, 6, SMOKE, u, it.id + i as u32);
            }
        }
    }
}

// ---- SMALL WORLD

/// When the wire begins to run round the squares.
const OFF: f64 = -2.6;
/// How high it hangs.
const HANGS: f64 = 26.0;

/// The line round the squares inside, with a point every bit of the way, and where its corners are, as shares of the way.
fn rim(s: &Scene, squares: &[Sq]) -> (Vec<(f64, f64)>, Vec<((f64, f64), f64)>) {
    let line = outline(s, squares);
    let total: f64 = line.windows(2).map(|l| dist(l[0], l[1])).sum();
    let (mut pts, mut corners, mut gone) = (Vec::new(), Vec::new(), 0.0);
    for (i, l) in line.windows(2).enumerate() {
        let long = dist(l[0], l[1]);
        let before = if i == 0 {
            line[line.len().saturating_sub(2)]
        } else {
            line[i - 1]
        };
        let bends = (angle(before, l[0]) - angle(l[0], l[1])).abs() > 0.1;
        if bends {
            corners.push((l[0], gone / total.max(1.0)));
        }
        let n = (long / 25.0).ceil().max(1.0) as u32;
        pts.extend((0..n).map(|k| along(l[0], l[1], f64::from(k) / f64::from(n))));
        gone += long;
    }
    pts.extend(line.last());
    (pts, corners)
}

/// The wire round the squares inside, up to `u` of its way, on its knobs, `k` of those up.
fn ring(fx: &mut Fx, s: &Scene, squares: &[Sq], u: f64, k: f64, b: f64, seed: u32) -> Option<P3> {
    let (pts, corners) = rim(s, squares);
    for &(at, share) in &corners {
        knob(
            fx,
            at,
            k * spring(seg(u, share - 0.03, share + 0.05)) * f64::from(u8::from(u > share - 0.03)),
        );
    }
    let n = ((pts.len() - 1) as f64 * u).round() as usize;
    let part: Vec<P3> = pts.iter().take(n + 1).map(|&p| up(p, HANGS * k)).collect();
    live(fx, &part, 3.6 * k, b, seed);
    part.last().copied()
}

fn closes_the_ring(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("world") else { return };
    if b < OFF {
        return;
    }
    if b < 0.0 {
        let u = seg(b, OFF, -0.02);
        let head = ring(fx, s, &t.sq, u, 1.0, b, p.sn);
        if let Some(head) = head {
            // the spark at its end
            let tick = (14.0 * b).floor().rem_euclid(1000.0) as u64;
            for k in 0..3u64 {
                let a = (dice(p.sn, tick + 40 * k) + k as f64) * dmath::TAU / 3.0;
                let q = moved(head, (24.0 * dmath::cos(a), 8.0, 24.0 * dmath::sin(a)));
                fx.bolt(&[nearer(head, 6.0), q], 6.0, WHITE, 1.0, tick + k);
            }
            fx.glow(head, 60.0, CANARY, 0.8);
            fx.pool((head.0, head.1), 70.0, CANARY, 0.6);
        }
        return;
    }
    for h in p.blows.iter().filter(|h| b >= h.b) {
        shock_from_below(fx, s, h.who, b - h.b, p.sn + h.who as u32);
    }
}

/// Lightning goes up from the boards into somebody.
fn shock_from_below(fx: &mut Fx, s: &Scene, who: usize, u: f64, seed: u32) {
    if u < 0.0 {
        return;
    }
    let foot = s.foot(who);
    let flick = (14.0 * u).floor() as u64;
    if u < 0.55 {
        // one from each side, over the ball
        let k = 1.0 - seg(u, 0.3, 0.55);
        for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
            let from = (foot.0 + side * 60.0, foot.1 + 26.0);
            let over = (foot.0 + side * 14.0, foot.1 + 4.0);
            let pts = [up(from, 3.0), nearer(up(over, MID + 36.0), 30.0)];
            zigzag(fx, &pts, 17.0 * k.sqrt(), 14.0, flick + 9 * i as u64);
        }
    }
    fx.blow(
        up((foot.0, foot.1 + 26.0), 20.0),
        None,
        CANARY,
        1.05,
        u * s.beat,
        u64::from(seed),
    );
    crackles(fx, s, who, u, seed);
}

/// The live floor outside, and the calm inside.
fn world(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let goes = seg(b, it.goes, it.goes + 0.5);
    if goes >= 1.0 {
        return;
    }
    let inside = &it.came.sq;
    let k = 1.0 - goes;
    let line = outline(s, inside);
    if line.len() > 3 {
        fx.floor()
            .poly(&line, [16.0, 10.0, 46.0], 0.5 * k * eo(seg(b, 0.0, 0.4)));
    }
    let out: Vec<Sq> = s
        .geo
        .squares()
        .map(|(c, r)| Sq::new(c as i8, r as i8))
        .filter(|q| !inside.contains(q))
        .collect();
    let of_beat = b - b.floor();
    let first = 1.0 - seg(b, 0.0, 1.2);
    let hot = k * (0.35 + 0.65 * (1.0 - seg(of_beat, 0.0, 0.7))).max(first);
    for &q in &out {
        let tick = (4.0 * b).floor() as u64;
        let d = dice(it.id, 1000 * tick + 31 * q.r as u64 + q.c as u64);
        fx.square(q, CANARY, hot * (0.18 + 0.5 * d * d));
    }
    // sparks dance on them: each one hops on a square, and half a beat later there is another one elsewhere
    let half = (out.len() / 2).max(1);
    let many = (if b < 1.0 { 18 } else { 12 }).min(2 * half);
    let flick = (12.0 * b).floor() as u64;
    for i in 0..many {
        let u = 2.0 * b + 0.5 * (i % 2) as f64;
        let tick = 7919 * u.floor() as u64;
        // (never two on one square: the odd ones have every other square for themselves)
        let first = (dice(it.id, tick) * half as f64) as usize;
        let Some(&q) = out.get(2 * ((first + 11 * (i / 2)) % half) + i % 2) else {
            continue;
        };
        let of = |n: u64| dice(it.id, tick + 5000 * n + 13 * i as u64);
        let v = u - u.floor();
        let high = 6.0 + (6.0 + 22.0 * of(2)) * bump(v);
        let (x, y) = s.at(q);
        // (from side to side rather than to the front: it is seen better so)
        let way = (of(1) - 0.5) * 1.1;
        let (l, r) = (polar((x, y), way, -42.0), polar((x, y), way, 42.0));
        let pts = [up(l, 3.0), up((x, y), high), up(r, 3.0)];
        zigzag(fx, &pts, 9.5 * k * bump(v).sqrt(), 10.0, flick + 3 * i as u64);
    }
    let _ = ring(fx, s, inside, 1.0, k, b, it.id);
    fx.shock(s.at(inside[0]), 230.0, seg(b, 0.0, 0.7), CANARY);
    for t in it.all("shock") {
        for &who in &t.who {
            shock_from_below(fx, s, who, b - t.b, it.id + who as u32);
        }
    }
}

// ---- 33 CENTIMETRES

/// When it jumps, how small it is in somebody else's ball, and how long it flies out of there.
const JUMPS: f64 = -0.62;
const TINY: f64 = 0.56;
const FLIES: f64 = 0.62;
/// How big a ball is with two of them in it.
const STUFFED: f64 = 1.32;

fn dives(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("dives") else { return };
    let (Some(&foe), Some(&from)) = (t.who.first(), t.sq.first()) else {
        return;
    };
    let from = s.at(from);
    if let Some(u) = after(b, JUMPS, 0.6) {
        fx.dust(from, 70.0, u, u64::from(p.sn));
    }
    if (JUMPS..0.0).contains(&b) {
        // a yellow streak behind it
        let pts: Vec<P3> = (0..7)
            .map(|i| s.mid_at(p.who, p.one + s.beat * (b - 0.05 * f64::from(6 - i)).max(JUMPS)))
            .collect();
        fx.trail(&pts, 26.0, CANARY, 0.9);
    }
    if b >= 0.0 {
        let (at, way) = s.side(foe, from);
        fx.blow(at, Some(way), CANARY, 1.1, b * s.beat, u64::from(p.sn));
        // a hole in the glass for a moment: bits of it fly
        fx.chips(
            at,
            Some(way + dmath::PI),
            b * s.beat,
            0.8,
            9,
            260.0,
            [214.0, 236.0, 255.0],
            u64::from(p.sn),
        );
        if let Some(u) = after(b, 0.0, 0.5) {
            fx.ring3(nearer(at, 8.0), 14.0 + 40.0 * eo(u), 6.0 * (1.0 - u), WHITE, 1.0 - u);
        }
    }
}

fn diving(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("dives") else { return Body::SAME };
    let (Some(&foe), Some(&from)) = (t.who.first(), t.sq.first()) else {
        return Body::SAME;
    };
    if who == foe {
        // it is knocked aside as the other one comes in
        let u = seg(b, 0.0, 0.5);
        let way = angle(s.at(from), s.foot(foe));
        let k = if b >= 0.0 { bump(eo(u)) } else { 0.0 };
        return Body {
            by: (16.0 * k * dmath::cos(way), 16.0 * k * dmath::sin(way), 0.0),
            roll: 14.0 * k * dmath::cos(way),
            ..Body::SAME
        };
    }
    if who != p.who {
        return Body::SAME;
    }
    if b < JUMPS {
        let k = seg(b, JUMPS - 0.3, JUMPS);
        return Body {
            squash: (1.0 + 0.2 * k, 1.0 - 0.26 * k),
            ..Body::SAME
        };
    }
    let foot = s.foot(p.who);
    if b < 0.0 {
        let u = seg(b, JUMPS, 0.0);
        let to = s.mid(foe);
        let fly = Throw::new(up(s.at(from), 0.0), (to.0, to.1, to.2 - MID * TINY), 74.0).in_view(s, 2.0 * MID);
        let at = fly.at(u);
        return Body {
            by: (at.0 - foot.0, at.1 - foot.1, at.2),
            roll: 360.0 * u * if to.0 < foot.0 { -1.0 } else { 1.0 },
            scale: lerp(1.0, TINY, eo(u)),
            ring: 1.0 - seg(u, 0.0, 0.3),
            ..Body::SAME
        };
    }
    // (seen only when that one went out over it)
    Body {
        scale: lerp(TINY, 1.0, spring(seg(b, 0.05, 0.5))),
        ..Body::SAME
    }
}

/// Which way the wall is that the little one bangs against for the `k`th time, four times a beat.
fn wall(it: &Stay, k: i64) -> f64 {
    2.4 * k as f64 + 1.1 * dice(it.id, k.rem_euclid(1 << 20) as u64)
}

/// Where the little one is in the other one's ball, on that page, if that ball is `r` big: from wall to wall.
fn bounces(it: &Stay, b: f64, r: f64) -> (f64, f64) {
    let k = (4.0 * b).floor();
    let of = |k: i64| polar((0.0, 0.0), wall(it, k), r - TINY * MID - 2.0);
    along(of(k as i64), of(k as i64 + 1), 4.0 * b - k)
}

/// When it pops out, if it does.
fn out_at(it: &Stay) -> Option<f64> {
    it.all("out").next().map(|t| t.b)
}

fn rattles(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let ends = out_at(it).unwrap_or(it.goes);
    if b < ends
        && let Some((c, r)) = s.ball(foe)
    {
        // it goes wild in there, from wall to wall; the glass is over it
        let page = s.inside(foe);
        let at = page.point(bounces(it, b, r));
        let streak: Vec<P3> = (0..7)
            .map(|i| (b - 0.045 * f64::from(6 - i)).max(0.0))
            .map(|b| nearer(page.point(bounces(it, b, r)), 0.3 * r))
            .collect();
        fx.trail(&streak, 0.9 * TINY * MID, CANARY, 0.9);
        let small = Card::new(it.by, page.moved(nearer(at, 0.4 * r)));
        fx.card(small.size(TINY).roll(330.0 * b));
        let glass = Card::glass(foe, page.moved(nearer(c, 0.75 * r)));
        fx.card(glass.size(r / MID).fade(0.2));
        // (a rim of its own, so it is seen how small it is, and that it is another one)
        let mut rim = Tool::new(page.moved(nearer(at, 0.8 * r)));
        let round: Vec<(f64, f64)> = (0..=18)
            .map(|i| polar((0.0, 0.0), f64::from(i) * dmath::TAU / 18.0, TINY * MID))
            .collect();
        rim.taper(&round, 1.2, 1.2, CANARY).flat();
        fx.tool(rim);
        // it bangs against the glass, and that flashes
        let bang = (4.0 * b).floor();
        let (a, since) = (wall(it, bang as i64), b - bang / 4.0);
        let hit = nearer((c.0 + r * dmath::cos(a), c.1, c.2 + r * dmath::sin(a)), 0.9 * r);
        fx.star(hit, 22.0, CANARY, since * s.beat, u64::from(it.id) + bang as u64);
        fx.glow(c, 1.6 * r, CANARY, 0.7 * (1.0 - seg(since, 0.0, 0.2)));
        for i in 0..3u32 {
            // lines of the shaking beside the ball
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let a = 0.35 * f64::from(i) - 0.2;
            let k = 1.0 - seg((2.0 * b).rem_euclid(1.0), 0.2, 0.7);
            if k > 0.0 {
                fx.arc3(
                    c,
                    r + 12.0 + 7.0 * f64::from(i),
                    if side > 0.0 { -a } else { dmath::PI - a } - 0.35,
                    if side > 0.0 { -a } else { dmath::PI - a } + 0.35,
                    5.0,
                    WHITE,
                    0.8 * k,
                );
            }
        }
    }
    for t in it.all("rattles") {
        if b < t.b {
            continue;
        }
        let age = (b - t.b) * s.beat;
        let (c, r) = s.ball(foe).unwrap_or((s.mid(foe), MID));
        let a = wall(it, (4.0 * t.b).round() as i64);
        let at = nearer((c.0 + r * dmath::cos(a), c.1, c.2 + r * dmath::sin(a)), 0.8 * r);
        fx.star(at, 40.0, CANARY, age, u64::from(it.id) + (4.0 * t.b) as u64);
        fx.embers(at, -a, age, 0.4, 8, 260.0, CANARY, u64::from(it.id));
    }
    let Some(t) = it.all("out").next() else {
        // (that one is out, and it is on its own again)
        if let Some(u) = after(b, it.goes, 0.6) {
            cloud(fx, up(s.foot(it.by), 24.0), 34.0, 6, SMOKE, u, it.id);
        }
        return;
    };
    let (Some(&from), Some(&to)) = (t.sq.first(), t.sq.get(1)) else {
        return;
    };
    let u = b - t.b;
    if u < 0.0 {
        return;
    }
    // like a cork
    let (from, to) = (s.at(from), s.at(to));
    let way = angle(from, to);
    let neck = nearer(up(polar(from, way, 0.6 * MID), 2.0 * MID - 6.0), 16.0);
    fx.star(neck, 66.0, WHITE, u * s.beat, u64::from(it.id));
    fx.blow(neck, Some(way), CANARY, 1.2, u * s.beat, u64::from(it.id) + 5);
    if let Some(v) = after(b, t.b, 0.8) {
        cloud(fx, neck, 30.0, 7, SMOKE, v, it.id);
    }
    if u < FLIES + 0.1 {
        let pts: Vec<P3> = (0..7)
            .map(|i| s.mid_at(it.by, it.from + s.beat * (b - 0.05 * f64::from(6 - i)).max(t.b + 0.01)))
            .collect();
        fx.trail(&pts, 24.0, CANARY, 0.9 * (1.0 - seg(u, 0.8 * FLIES, FLIES + 0.1)));
    }
    fx.dust(to, 74.0, seg(u, FLIES, FLIES + 0.7), u64::from(it.id));
    // the other one spins: lines go round it, and then stars
    if s.there(foe) {
        let c = s.mid(foe);
        let k = there(u, 0.1, 1.5, 0.25);
        for i in 0..3u32 {
            let a = dmath::TAU * (2.4 * u + f64::from(i) / 3.0);
            fx.arc3(
                (c.0, c.1, 14.0 + 28.0 * f64::from(i)),
                MID + 14.0,
                a,
                a + 2.2,
                6.0,
                WHITE,
                0.85 * k,
            );
        }
        dizzy(fx, s.top(foe), 1.2 * u, there(u, 1.2, 2.0, 0.2), CANARY);
    }
}

fn rattled(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let foe = it.came.who.first().copied();
    let out = it.all("out").next();
    if who == it.by {
        let ends = out.map_or(it.goes, |t| t.b);
        if b < 0.0 {
            return Body::SAME;
        }
        if b < ends {
            return Body::HIDDEN;
        }
        let u = b - ends;
        let Some(&from) = out.and_then(|t| t.sq.first()) else {
            return Body {
                scale: lerp(TINY, 1.0, spring(seg(u, 0.0, 0.4))),
                by: (0.0, 0.0, 40.0 * hop(u, 0.0, 0.5)),
                ..Body::SAME
            };
        };
        if u >= FLIES {
            let k = 1.0 - eo(seg(u, FLIES, FLIES + 0.35));
            return Body {
                squash: (1.0 + 0.25 * k, 1.0 - 0.3 * k),
                ..Body::SAME
            };
        }
        let foot = s.foot(who);
        let v = seg(u, 0.0, FLIES);
        let fly = Throw::new(up(s.at(from), MID), up(foot, 0.0), 96.0).in_view(s, 2.0 * MID);
        let at = fly.at(v);
        return Body {
            by: (at.0 - foot.0, at.1 - foot.1, at.2),
            roll: 720.0 * v * if s.at(from).0 > foot.0 { -1.0 } else { 1.0 },
            scale: lerp(TINY, 1.0, eo(v)),
            ring: seg(v, 0.7, 1.0),
            ..Body::SAME
        };
    }
    if Some(who) != foe {
        return Body::SAME;
    }
    let ends = out.map_or(it.goes, |t| t.b);
    if b < 0.0 {
        return Body::SAME;
    }
    if b < ends {
        // it shakes all the time, and most when the other one is about to come out
        let presses = out.map_or(0.0, |t| seg(b, t.b - 0.8, t.b));
        let steps = it.all("rattles").map(|t| hop(b, t.b, t.b + 0.45)).fold(0.0, f64::max);
        let k = 0.55 + 0.45 * steps + presses;
        return Body {
            by: (5.0 * k * wave(5.3 * b), 0.0, 5.0 * k * wave(3.4 * b).abs()),
            roll: 9.0 * k * wave(4.1 * b + 0.2),
            // (there are two of them in it now)
            scale: lerp(1.0, STUFFED, spring(seg(b, 0.0, 0.5))) + 0.16 * presses,
            ..Body::SAME
        };
    }
    if out.is_none() {
        return Body::SAME;
    }
    // like a top
    let u = b - ends;
    let slows = 1.0 - seg(u, 0.0, 1.7);
    Body {
        scale: lerp(STUFFED + 0.16, 1.0, eo(seg(u, 0.0, 0.25))),
        turn: 1500.0 * (1.0 - slows * slows),
        roll: 13.0 * slows * wave(2.4 * u),
        squash: (1.0 - 0.08 * slows, 1.0 + 0.08 * slows),
        ..Body::SAME
    }
}
