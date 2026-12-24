//! Organ, the haunted cathedral: It hardly moves; its ghosts do the work, and two eyes in the dark show you where they are hiding.

mod choir;
mod ghost;
mod phantom;
mod pipes;
mod sleeper;

use super::prelude::*;
use bf_picture::dive::tricks::Card;
use choir::{FLAME, FOG, MOON, Row, Singer, candle, moonlight, singer};
use ghost::{Flight, LEAVES, SLIME};
use phantom::{Limp, Phantom, YOLK, arm, cannon, chicken};
use pipes::{Peeps, SILVER, front, haunted};
use sleeper::{Eyes, FACE, LINEN, PALE, Upright, asleep, feathers, swings};

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => haunted_pipes(fx, s, p, b),
        Slot::Lv2 => rest_in_peace(fx, s, p, b),
        Slot::Lv3 => organ_donor(fx, s, p, b),
        Slot::Low => toccata(fx, s, p, b),
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => flown_through(s, p, b, who),
        Slot::Lv2 => slept_on(s, p, b, who),
        Slot::Lv3 => operated_on(p, b, who),
        Slot::Low => Body::SAME,
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "pipe" => the_pipe(fx, s, it, b),
        "sleeps" => {
            the_sleeper(fx, s, it, b);
            fly(fx, s, it, b);
        }
        "chicken" => {
            the_chicken(fx, s, it, b);
            the_loot(fx, s, it, b);
        }
        "choir" => the_choir(fx, s, it, b),
        _ => {}
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "sleeps" => by_the_pillow(s, it, b, who),
        "chicken" => with_a_chicken(s, it, b, who),
        "choir" => as_white_as_chalk(s, it, b, who),
        _ => Body::SAME,
    }
}

/// What turns pale.
const CHALK: V3 = [242.0, 246.0, 250.0];

/// `u` (0 to 1) begun and ended softly.
fn soft(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Pale with fright, and shivering, `k` (0 to 1) of it.
fn pale(s: &Scene, who: usize, k: f64, b: f64) -> Body {
    Body {
        tint: dyed(s.color(who), CHALK, 0.8 * k),
        glow: 0.28 * k,
        by: (4.6 * k * wave(8.0 * b), 0.0, 0.0),
        ..Body::SAME
    }
}

// ---- Haunted pipes

/// When the new pipe comes up.
const RISES: f64 = -1.4;

/// How much of a pipe that came up `b` beats ago is out: it shoots up too far and falls back.
fn out(b: f64) -> f64 {
    spring(seg(b, 0.0, 0.7))
}

/// How high the pipe at floor point `at` stands at beat `b`, against its full height: it hides nobody right behind it as the
/// ghost comes, and shoots up to swallow it.
fn low(s: &Scene, at: (f64, f64), b: f64) -> f64 {
    let hides = s.nearest((at.0, at.1 - Geo::SQ), 45.0, |_| false).is_some();
    let tall = pipes::tall(s, at);
    if hides {
        lerp(0.5, tall, spring(seg(b, 0.06, 0.32)))
    } else {
        tall
    }
}

fn flown_through(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(f) = Flight::of(s, p) else { return Body::SAME };
    let Some(i) = f.through.iter().position(|&v| v == who) else {
        return Body::SAME;
    };
    let b = b - f.meets(s, i);
    let k = seg(b, 0.0, 0.06) * (1.0 - seg(b, 1.1, 1.7));
    let blown = 0.12 * hop(b, 0.0, 0.35);
    Body {
        squash: (1.0 - blown, 1.0 + blown),
        ..pale(s, who, k, b)
    }
}

fn haunted_pipes(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(f) = Flight::of(s, p) else { return };
    let seed = p.sn * 53;
    // the Organ plays its chord
    let k = seg(b, -3.9, -3.0) * (1.0 - seg(b, 0.9, 1.5));
    front(fx, s.foot(p.who), f.high, k, there(b, -0.7, 0.5, 0.2), b);
    if b < 0.0 {
        haunted(
            fx,
            f.to,
            out(b - RISES) * low(s, f.to, b),
            0.0,
            Peeps {
                open: -1.0,
                at: (0.0, 0.0),
            },
        );
    }
    if let Some(u) = after(b, RISES, 0.9) {
        fx.dust(f.to, 84.0, u, seed.into());
        fx.chips(
            up(f.to, 8.0),
            None,
            (b - RISES) * s.beat,
            0.6,
            7,
            300.0,
            CRUMB,
            seed.into(),
        );
    }
    f.draw(fx, b);
    for (i, &v) in f.through.iter().enumerate() {
        let b = b - f.meets(s, i);
        let (mid, seed) = (s.mid(v), seed + 7 * i as u32);
        if b >= 0.0 {
            let size = if i == 0 { 1.2 } else { 0.9 };
            fx.blow(
                up(s.foot(v), MID + 8.0),
                None,
                mix(SLIME, WHITE, 0.45),
                size,
                b * s.beat,
                seed.into(),
            );
        }
        if let Some(u) = after(b, 0.0, 1.0) {
            cloud(fx, mid, 74.0, 6, mix(SLIME, WHITE, 0.7), u, seed);
        }
    }
    // a hollow plop, and mist out of its top
    if let Some(u) = after(b, 0.46, 0.8) {
        let top = up(f.to, pipes::tall(s, f.to) * pipes::HIGH * std::f64::consts::SQRT_2);
        cloud(fx, top, 52.0, 5, mix(SLIME, WHITE, 0.6), u, seed + 3);
        fx.ring3(top, 30.0 + 46.0 * eo(u), 12.0 * (1.0 - u), SLIME, 1.0 - u);
    }
}

/// The pipe that stays, two eyes in its mouth.
fn the_pipe(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&q) = it.came.sq.first() else { return };
    let at = s.at(q);
    let leaves = it.all("leaves").next().map(|t| t.b + LEAVES);
    let gone = leaves.unwrap_or(it.goes);
    // (it wobbles as the ghost dives in, ducks while it waits, so that it hides nobody, and comes up again to let it out)
    let ducks = soft(seg(b, 1.0, 1.5)) * (1.0 - spring(seg(b, gone - 0.55, gone)));
    let k = low(s, at, b).min(1.0 - 0.32 * ducks) * (1.0 - ei(seg(b, it.goes + 0.1, it.goes + 0.6)));
    let lean = 0.1 * wave(1.6 * (b - 0.45)) * there(b, 0.45, 1.6, 0.05).min(1.0 - seg(b, 0.5, 1.6));
    let swells = leaves.map_or(0.0, |t| 0.08 * hop(b, t - 0.3, t + 0.15));
    let blinks = |t: f64| hop(b, t - 0.09, t + 0.09);
    let some = (0..4_u32).map(|i| blinks(1.6 + 2.6 * f64::from(i) + 0.8 * dice(it.id, i.into())));
    let shut = some.chain(leaves.iter().flat_map(|t| [blinks(t - 1.1), blinks(t - 0.75)]));
    let open = seg(b, 0.75, 0.95) * (1.0 - shut.fold(0.0, f64::max));
    // (it looks at whoever is nearest)
    let next = s.nearest(at, 900.0, |v| v == it.by).map_or(at, |v| s.foot(v));
    let looks = |d: f64| (d / 90.0).clamp(-1.0, 1.0);
    let peeps = Peeps {
        open: if b < 0.7 || b >= gone { -1.0 } else { open.max(0.17) },
        at: (looks(next.0 - at.0), looks(at.1 - next.1)),
    };
    haunted(fx, at, k * (1.0 + swells), lean, peeps);
    if let Some(u) = after(b, it.goes + 0.1, 0.9) {
        fx.dust(at, 80.0, u, u64::from(it.id) + 5);
        fx.chips(up(at, 8.0), None, u * 0.9 * s.beat, 0.6, 5, 240.0, SILVER, it.id.into());
    }
}

// ---- REST IN PEACE

/// When the ghost is out of the pipes, when it is over the enemy, when its eyes are shut, and when it drops.
const SLIPS: f64 = -3.6;
const HOVERS: f64 = -1.9;
const NODS: f64 = -0.75;
const DROPS: f64 = -0.36;

/// How far behind the middle of its square it lies, so that whoever is on that is before it.
const BACK: f64 = 14.0;

/// It sits up so long before it hits, and sinks back so long after.
const SITS: f64 = 0.32;
const SINKS: f64 = 0.55;

/// The place where the ghost lies on square `at`.
fn bed(at: (f64, f64)) -> P3 {
    (at.0, at.1 - BACK, 0.0)
}

/// Flat under it; then it squeezes out in front.
fn slept_on(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if p.foe() != Some(who) || b < 0.0 {
        return Body::SAME;
    }
    let k = 1.0 - spring(seg(b, 0.4, 1.0));
    Body {
        squash: (1.0 + 0.5 * k, 1.0 - 0.72 * k),
        ..Body::up(46.0 * hop(b, 0.42, 0.85))
    }
}

fn rest_in_peace(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let seed = p.sn * 59;
    let k = seg(b, -3.95, -3.3) * (1.0 - seg(b, 0.6, 1.2));
    front(fx, s.foot(p.who), 1.0, k, there(b, -3.6, -2.6, 0.2), b);
    let at = s.foot(foe);
    // its shadow
    let near = 0.4 * seg(b, SLIPS, HOVERS) + 0.6 * ei(seg(b, DROPS, 0.0));
    if b < 0.0 && near > 0.0 {
        fx.floor()
            .ellipse(at, 60.0 + 50.0 * near, 46.0 + 30.0 * near, NIGHT_SHADE, 0.5 * near);
    }
    if (SLIPS..0.0).contains(&b) {
        // out of the middle pipe, swinging like a leaf, and over the enemy; there it nods off
        let room = headroom(s, up(at, 0.0));
        let size = ((0.707 * room - 10.0) / 170.0).clamp(0.62, 1.0);
        let over = (room - 215.0 * size).clamp(56.0, 170.0);
        let u = soft(seg(b, SLIPS, HOVERS));
        let home = s.foot(p.who);
        let (x, y) = along(home, at, u);
        let sway =
            34.0 * wave(0.62 * (b - SLIPS)) * seg(b, SLIPS + 0.3, SLIPS + 1.0) * (1.0 - seg(b, NODS - 0.2, NODS + 0.1));
        let h = lerp(96.0, over, u) + 7.0 * wave(0.62 * b);
        let falls = ei(seg(b, DROPS, 0.0));
        let h = (h + 16.0 * hop(b, NODS, DROPS + 0.1)) * (1.0 - falls);
        let k = size * lerp(0.3, 1.0, soft(seg(b, SLIPS, SLIPS + 1.2)));
        // (it is behind the ball until it comes down on that)
        let place = (x + sway, y, h);
        let place = if b < DROPS {
            behind(place, 60.0)
        } else {
            behind(place, -20.0)
        };
        let mut ghost = Tool::sized(Place::facing(place, 0.004 * sway + 0.5 * seg(b, NODS, 0.0)), k);
        let open = 0.75 * (1.0 - seg(b, HOVERS - 0.3, NODS)) + 0.35 * hop(b, HOVERS + 0.35, HOVERS + 0.7);
        Upright {
            wide: 1.0 - 0.1 * falls,
            high: 1.0 + 0.14 * falls,
            eyes: Eyes::Sleepy(open),
            yawns: hop(b, -2.9, -1.9),
            hugs: true,
            sits: false,
        }
        .draw(&mut ghost, b);
        fx.tool(ghost);
        fx.lit(up((x, y), 120.0), PALE, 0.8, 220.0);
    }
    if b >= 0.0 {
        let age = b * s.beat;
        fx.blow(up(at, 30.0), None, mix(PALE, WHITE, 0.5), 1.1, age, seed.into());
        fx.dust(at, 150.0, seg(age, 0.0, 0.8), seed.into());
        fx.shock(at, 170.0, seg(age, 0.0, 0.45), PALE);
    }
    if let Some(u) = after(b, 0.0, 1.6) {
        feathers(fx, up(at, 70.0), u, seed + 2, 16, LINEN);
    }
}

/// Its shadow on the boards.
const NIGHT_SHADE: V3 = [18.0, 10.0, 36.0];

/// Thrown sideways by the pillow, and back again.
fn by_the_pillow(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(&q) = it.came.sq.first() else {
        return Body::SAME;
    };
    let hit = it
        .all("wakes")
        .filter(|t| t.who.first() == Some(&who) && b >= t.b)
        .last();
    let Some(t) = hit else { return Body::SAME };
    let u = b - t.b;
    let way = angle(s.at(q), s.foot(who));
    let k = there(u, 0.0, 1.1, 0.12).min(1.0 - soft(seg(u, 0.35, 1.1)));
    let (x, y) = polar((0.0, 0.0), way, 34.0 * k);
    let side = if x < 0.0 { -1.0 } else { 1.0 };
    let flat = 1.0 - spring(seg(u, 0.1, 0.7));
    Body {
        by: (x, y, 22.0 * hop(u, 0.0, 0.5)),
        roll: 46.0 * side * k,
        squash: (1.0 - 0.3 * flat, 1.0 + 0.18 * flat),
        ..Body::SAME
    }
}

/// On which side of its square the ghost lays its head, -1 or 1: where it hides nobody behind it while it sleeps, if there
/// is such a side, and where nobody stands before its face.
fn lies(s: &Scene, it: &Stay, at: (f64, f64)) -> f64 {
    let all = std::cell::RefCell::new(Vec::new());
    s.nearest(at, 0.0, |v| {
        all.borrow_mut().push(v);
        true
    });
    let turns = (it.goes / 4.0).ceil().clamp(1.0, 24.0);
    // (everybody only walks in the first half of their turn)
    let when = (0..turns as u32).flat_map(|i| [0.5, 3.9].map(|b| it.from + (4.0 * f64::from(i) + b) * s.beat));
    let feet: Vec<(f64, f64)> = when
        .flat_map(|t| all.borrow().iter().map(|&v| s.foot_at(v, t)).collect::<Vec<_>>())
        .collect();
    let hides = |side: f64| {
        let x = at.0 + side * FACE.0;
        let one = |foot: &(f64, f64)| {
            let near = (1.0 - (foot.0 - x).abs() / (0.85 * Geo::SQ)).max(0.0);
            match (foot.1 - at.1) / Geo::SQ {
                y if (-1.5..-0.5).contains(&y) => near,
                y if (-0.5..0.5).contains(&y) => 0.6 * near,
                _ => 0.0,
            }
        };
        let off = if s.geo.holds((x, at.1)) { 0.0 } else { 0.3 };
        // (toward the middle of the stage it is surely in the picture)
        let out = if (s.geo.whole().0 - at.0) * side < 0.0 {
            0.12
        } else {
            0.0
        };
        feet.iter().map(one).sum::<f64>() / turns + off + out
    };
    if hides(1.0) < hides(-1.0) { 1.0 } else { -1.0 }
}

/// The ghost that stays: asleep, until somebody plays near it.
fn the_sleeper(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&q) = it.came.sq.first() else { return };
    let (at, seed) = (s.at(q), it.id * 61 + 5);
    let bed = bed(at);
    if let Some(u) = after(b, it.goes, 1.2) {
        // it floats off, and is mist
        let place = moved(bed, (0.0, 0.0, 150.0 * eo(u)));
        let k = 1.0 - ei(u);
        if k > 0.15 {
            let mut ghost = Tool::sized(Place::facing(place, 0.0), 0.8 * k);
            Upright {
                wide: 0.9,
                high: 1.0,
                eyes: Eyes::Sleepy(0.5),
                yawns: 0.6,
                hugs: true,
                sits: false,
            }
            .draw(&mut ghost, b);
            fx.tool(ghost);
        }
        cloud(
            fx,
            moved(bed, (0.0, 0.0, 60.0)),
            96.0,
            8,
            mix(PALE, WHITE, 0.5),
            u,
            seed,
        );
        return;
    }
    if b >= it.goes {
        return;
    }
    let wakes = it.all("wakes").find(|t| b < t.b + SINKS + 0.25);
    let since = wakes.map_or(f64::NEG_INFINITY, |t| b - t.b);
    let shows = Place::facing(if b < 0.4 { moved(bed, (0.0, 50.0, 0.0)) } else { bed }, 0.0);
    if !(-SITS..SINKS).contains(&since) {
        // (two red eyes in the dark first)
        let eyes = if (-0.7..0.0).contains(&since) {
            Eyes::Angry
        } else {
            Eyes::Sleepy(0.0)
        };
        let flat = 1.0 - spring(seg(b, 0.06, 0.8));
        let sinks = 0.6 * (1.0 - spring(seg(since, SINKS, SINKS + 0.6))) * f64::from(u8::from(since >= SINKS));
        let mut ghost = Tool::new(shows);
        let side = lies(s, it, at);
        asleep(&mut ghost, side, flat.max(sinks), eyes, b);
        fx.tool(ghost);
        if eyes == Eyes::Angry {
            fx.glow(shows.point((side * FACE.0, FACE.1)), 54.0, [255.0, 66.0, 48.0], 0.7);
        }
        return;
    }
    let Some(who) = wakes.and_then(|t| t.who.first().copied()) else {
        return;
    };
    // up it sits, and out goes the pillow
    let (rises, sinks) = (spring(seg(since, -SITS, 0.0)), ei(seg(since, 0.3, SINKS)));
    let high = lerp(0.45, 1.12, rises) * (1.0 - 0.55 * sinks);
    let foe = s.mid(who);
    let side = if foe.0 < at.0 { -1.0 } else { 1.0 };
    let leans = side * 0.2 * hop(since, -0.14, 0.4) - side * 0.12 * hop(since, -SITS, -0.05);
    let place = Place::facing(bed, leans);
    let size = ((0.707 * headroom(s, bed) - 8.0) / 215.0).clamp(0.66, 1.0);
    let mut ghost = Tool::sized(place, size);
    Upright {
        wide: lerp(1.3, 1.04, rises) + 0.2 * sinks,
        high,
        eyes: if since < 0.3 { Eyes::Angry } else { Eyes::Sleepy(0.0) },
        yawns: 0.0,
        hugs: false,
        sits: true,
    }
    .draw(&mut ghost, b);
    // (the arm it doesn't need)
    ghost.rod((-side * 78.0, 84.0 * high), (-side * 98.0, 58.0 * high), 12.0, PALE);
    fx.tool(ghost);
    let shoulder = place.point((side * 66.0 * size, 96.0 * high * size));
    let raised = place.point((-side * 74.0 * size, 236.0 * high * size));
    let over = moved(between(raised, foe, 0.5), (0.0, 0.0, 120.0));
    let u = ei(seg(since, -0.2, 0.0)) * (1.0 - soft(seg(since, 0.12, SINKS)));
    let to = between(between(raised, over, u), between(over, foe, u), u);
    swings(fx, shoulder, to, side * lerp(1.2, -0.5, u));
    if since >= 0.0 {
        let age = since * s.beat;
        let (hit, way) = s.side(who, (bed.0, bed.1));
        fx.blow(hit, Some(way), [255.0, 252.0, 244.0], 1.2, age, u64::from(seed) + 9);
    }
}

/// The feathers of every pillow that has hit somebody.
fn fly(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    for (i, t) in it.all("wakes").enumerate() {
        if let (Some(u), Some(&who)) = (after(b, t.b, 2.0), t.who.first()) {
            feathers(fx, s.mid(who), u, it.id * 7 + 11 * i as u32, 16, LINEN);
        }
    }
}

// ---- ORGAN DONOR

/// When the phantom comes out of the boards, when it bends down, when its glove is in the ball, when it hides its prize in its
/// cloak, and when it sinks.
const COMES: f64 = -3.35;
const BENDS: f64 = -1.6;
const GRABS: f64 = -0.85;
const HIDES: f64 = 0.95;
const GOES: f64 = 1.2;

/// When the pipe with the instrument in it comes up beside the Organ, and how long that flies home.
const LOADS: f64 = 1.5;
const HOME: f64 = 0.5;

/// What the phantom comes out of.
const MIST: V3 = [176.0, 160.0, 214.0];

/// Something is pulled out of its ball, and something else goes in: then it is only a rubber thing.
fn operated_on(p: &Played, b: f64, who: usize) -> Body {
    if p.foe() != Some(who) {
        return Body::SAME;
    }
    if b < 0.0 {
        let k = ei(seg(b, -0.45, 0.0));
        return Body {
            by: (3.0 * wave(5.0 * b) * seg(b, GRABS, GRABS + 0.2), 0.0, 0.0),
            squash: (1.0 - 0.14 * k, 1.0 + 0.2 * k),
            ..Body::SAME
        };
    }
    let k = 0.26 * dmath::exp(-2.2 * b) * wave(1.9 * b + 0.25);
    Body {
        squash: (1.0 + k, 1.0 - k),
        ..Body::EMPTY
    }
}

fn organ_donor(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let seed = p.sn * 67;
    let k = seg(b, -3.95, -3.3) * (1.0 - seg(b, 1.0, 1.5));
    front(fx, s.foot(p.who), 1.0, k, there(b, -3.4, -2.2, 0.2), b);
    let (at, mid) = (s.foot(foe), s.mid(foe));
    let side = if at.0 < s.geo.whole().0 { 1.0 } else { -1.0 };
    let foot = (at.0, at.1 - 46.0);
    let size = ((0.707 * headroom(s, up(foot, 0.0)) - 6.0) / Phantom::HIGH).clamp(0.62, 1.0);
    // (where there is only room for a small one it bends in from the side)
    let foot = (at.0 - 110.0 * side * (1.0 - size), foot.1);
    for (i, t) in [COMES - 0.15, GOES + 0.1].into_iter().enumerate() {
        if let Some(u) = after(b, t, 1.2) {
            cloud(fx, up(foot, 16.0), 120.0 * size, 9, MIST, u, seed + 5 * i as u32);
        }
    }
    if b >= 0.0 {
        let age = b * s.beat;
        fx.blow(up(at, 118.0), None, [255.0, 236.0, 150.0], 1.0, age, seed.into());
    }
    if let Some(u) = after(b, 0.0, 1.5) {
        feathers(fx, mid, u, seed + 2, 8, YOLK);
    }
    if !(COMES..GOES + 0.65).contains(&b) {
        return;
    }
    let (bends, up_again) = (soft(seg(b, BENDS, BENDS + 0.6)), soft(seg(b, 0.0, 0.3)));
    let opens = soft(seg(b, COMES + 0.55, COMES + 1.15));
    let phantom = Phantom {
        out: spring(seg(b, COMES, COMES + 0.9)) * (1.0 - ei(seg(b, GOES, GOES + 0.6))),
        bends: bends * (1.0 - up_again),
        spread: opens * (1.0 - 0.7 * bends + 0.7 * up_again) * (1.0 - soft(seg(b, HIDES, GOES))),
        side,
    };
    let page = Place::facing(up(foot, 0.0), 0.0);
    let mut tool = Tool::sized(page, size);
    phantom.draw(&mut tool, b);
    fx.tool(tool);
    if b < COMES + 0.55 || b >= GOES {
        return;
    }
    let on = |x: f64, y: f64| page.point((size * x, size * y));
    let shoulder = |side: f64| {
        let (x, y) = phantom.shoulder(side);
        on(x, y)
    };
    let hides = soft(seg(b, HIDES, GOES));
    // one hand has the chicken by its neck, and puts it into the ball
    let hang = 5.0 * wave(0.7 * b);
    let raised = between(shoulder(-side), on(-side * (92.0 + hang), 150.0), opens);
    let ready = moved(mid, (-side * 74.0, 0.0, 78.0));
    let gives = between(raised, ready, soft(seg(b, BENDS, GRABS)));
    let gives = between(gives, mid, ei(seg(b, -0.28, 0.0)));
    let gives = between(gives, on(-side * 90.0, 128.0), up_again);
    let gives = between(gives, on(-side * 10.0, 84.0), hides);
    if b < 0.0 {
        let into = seg(b, -0.28, 0.0);
        let mut tool = Tool::new(Place::facing(behind(gives, -62.0), 0.0));
        let k = lerp(1.8 * size, 1.0, into);
        let limp = Limp {
            size: k,
            roll: 0.16 * wave(0.7 * b + 0.2),
            side,
            squeaks: 0.0,
            squash: (1.0, 1.0),
        };
        chicken(&mut tool, (-6.0 * side * k * (1.0 - into), 0.0), limp);
        fx.tool(tool);
    }
    let points = if side > 0.0 { 2.2 } else { 0.94 };
    let down = -1.57 - 0.5 * side;
    arm(
        fx,
        shoulder(-side),
        gives,
        lerp(points, down, opens.min(1.0 - up_again)),
        0.4,
        size,
    );
    // the other one takes what is in there
    let raised = between(shoulder(side), on(side * (92.0 - hang), 150.0), opens);
    let shakes = 4.0 * wave(5.0 * b) * seg(b, GRABS, GRABS + 0.2);
    let inside = moved(mid, (side * 14.0 + shakes, 0.0, 26.0));
    let takes = between(raised, inside, soft(seg(b, BENDS + 0.1, GRABS)));
    let pulls = spring(seg(b, 0.0, 0.42));
    let takes = between(takes, on(side * 70.0, Phantom::HIGH - 58.0 / size), pulls);
    let takes = between(takes, on(side * 10.0, 84.0), hides);
    let grip = soft(seg(b, BENDS, GRABS)) * (1.0 - pulls.min(1.0));
    let points = if side > 0.0 { 1.1 } else { 2.04 };
    arm(
        fx,
        shoulder(side),
        takes,
        lerp(points, -1.57 - 0.5 * side, grip),
        1.0 - 0.7 * seg(b, GRABS, GRABS + 0.2),
        size,
    );
    if b >= 0.0 {
        let k = lerp(1.0, 1.3 * size.max(0.8), pulls) * (1.0 - 0.35 * hides);
        let held = moved(takes, (0.0, 0.0, 34.0 * pulls));
        fx.glow(held, 90.0, [255.0, 240.0, 170.0], 0.6 * (1.0 - seg(b, 0.1, 0.9)));
        fx.card(
            Card::instrument(foe, Place::facing(behind(held, -90.0), 0.0))
                .size(k)
                .roll(side * 14.0 * wave(0.9 * b) * (1.0 - hides)),
        );
    }
}

/// When the instrument is home again, beats since the chicken came.
fn is_home(it: &Stay) -> f64 {
    it.all("shoots").next().map_or(it.goes + 0.4, |t| t.b + HOME)
}

/// When the instrument that is shot at `t` gets to fighter `who`.
fn gets_to(s: &Scene, t: &Told, who: usize) -> f64 {
    let (Some(&from), Some(&to), Some(&last)) = (t.sq.first(), t.sq.last(), t.who.last()) else {
        return t.b;
    };
    if who == last {
        return t.b + HOME;
    }
    let (from, to) = (s.at(from), s.at(to));
    t.b + HOME * (dist(from, s.foot(who)) / dist(from, to).max(1.0)).clamp(0.1, 0.9)
}

/// A chicken in its ball, which is only good for a squeak; and what the instrument does to everybody it flies through.
fn with_a_chicken(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let shot = it.all("shoots").next().filter(|t| t.who.contains(&who));
    if let Some(t) = shot
        && b >= gets_to(s, t, who)
    {
        let u = b - gets_to(s, t, who);
        let from = t.sq.first().map_or((0.0, 0.0), |&q| s.at(q));
        let k = there(u, 0.0, 1.0, 0.08).min(1.0 - soft(seg(u, 0.3, 1.0)));
        let (x, y) = polar((0.0, 0.0), angle(from, s.foot(who)), 30.0 * k);
        let flat = 1.0 - spring(seg(u, 0.06, 0.6));
        return Body {
            by: (x, y, 18.0 * hop(u, 0.0, 0.45)),
            roll: 34.0 * k * if x < 0.0 { -1.0 } else { 1.0 },
            squash: (1.0 - 0.24 * flat, 1.0 + 0.16 * flat),
            ..Body::SAME
        };
    }
    if it.came.who.first() != Some(&who) || b >= is_home(it) {
        return Body::SAME;
    }
    let Some(t) = it.all("squeaks").next() else {
        return Body::EMPTY;
    };
    // it takes a run, and that is all
    let at = t.sq.first().map_or((0.0, 0.0), |&q| s.at(q));
    let (u, way) = (b - t.b, angle(s.foot(who), at));
    let (back, on) = (
        hop(u, -0.7, -0.12),
        seg(u, -0.16, 0.0) * (1.0 - soft(seg(u, 0.25, 0.8))),
    );
    let (x, y) = polar((0.0, 0.0), way, 44.0 * on - 22.0 * back);
    let side = if dmath::cos(way) < 0.0 { -1.0 } else { 1.0 };
    let press = if u < 0.0 {
        ei(seg(u, -0.06, 0.0))
    } else {
        1.0 - spring(seg(u, 0.1, 0.9))
    };
    Body {
        by: (x, y, 0.0),
        roll: side * (24.0 * on - 26.0 * back),
        squash: (1.0 + 0.42 * press, 1.0 - 0.46 * press),
        ..Body::EMPTY
    }
}

/// The rubber chicken: in the ball, squeaking, and falling out of it again.
fn the_chicken(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    let (seed, home) = (it.id * 71 + 3, is_home(it));
    let side = if s.foot(on).0 < s.geo.whole().0 { 1.0 } else { -1.0 };
    let squeak = it.all("squeaks").next().map_or(f64::INFINITY, |t| t.b);
    if b < home {
        if s.there(on) {
            let squeaks = hop(b, squeak - 0.1, squeak + 0.8).max(hop(b, -0.1, 0.7));
            let mut tool = Tool::new(s.inside(on));
            let press = if b < squeak {
                0.0
            } else {
                1.0 - spring(seg(b - squeak, 0.1, 0.9))
            };
            let limp = Limp {
                size: 1.0,
                roll: 0.14 * wave(0.5 * b),
                // (its eye is beside the shine of the glass)
                side: 1.0,
                squeaks: squeaks.min(1.0),
                squash: (1.0 + 0.36 * press, 1.0 - 0.4 * press),
            };
            chicken(&mut tool, (0.0, 0.0), limp);
            fx.inside(tool);
        }
        if let Some(u) = after(b, squeak, 1.3) {
            feathers(fx, s.top(on), u, seed, 6, YOLK);
        }
        if let Some(u) = after(b, squeak, 0.5) {
            // the air goes out of it
            let foot = s.foot(on);
            let mut tool = Tool::new(Place::facing(behind(up(foot, MID), -30.0), 0.0));
            for a in [0.25, 0.7, 2.44, 2.89] {
                let (r0, r1) = (62.0 + 26.0 * eo(u), 82.0 + 40.0 * eo(u));
                tool.taper(
                    &[polar((0.0, 0.0), a, r0), polar((0.0, 0.0), a, r1)],
                    6.0 * (1.0 - u),
                    3.0 * (1.0 - u),
                    WHITE,
                );
            }
            fx.tool(tool);
        }
        return;
    }
    // it falls out, bounces, and that was that
    let from = s.mid(on);
    let lands = [side, -side].map(|d| (from.0 + 78.0 * d, from.1 + 34.0, d));
    let Some(&(x, y, d)) = lands.iter().find(|q| fx.over_boards((q.0, q.1))) else {
        return;
    };
    let u = b - home;
    let far = eo(seg(u, 0.0, 1.0));
    let h = lerp(from.2, 20.0, seg(u, 0.0, 0.45))
        + 70.0 * hop(u, 0.0, 0.45)
        + 40.0 * hop(u, 0.45, 0.85)
        + 14.0 * hop(u, 0.85, 1.1);
    let k = 1.35 * (1.0 - ei(seg(u, 1.45, 1.9)));
    if k > 0.1 {
        let at = (
            lerp(from.0, x, far) + 20.0 * d * seg(u, 0.5, 1.0),
            lerp(from.1, y, far),
            h,
        );
        let mut tool = Tool::new(Place::facing(behind(at, -30.0), 0.0));
        let lands = hop(u, 0.4, 0.62) + 0.5 * hop(u, 0.8, 0.98);
        let limp = Limp {
            size: k,
            roll: 1.5 * d * soft(seg(u, 0.0, 0.9)),
            side: d,
            squeaks: lands,
            squash: (1.0 - 0.3 * lands, 1.0 + 0.2 * lands),
        };
        chicken(&mut tool, (0.0, 0.0), limp);
        fx.tool(tool);
    }
}

/// The instrument: in the pipe beside the Organ, then shot home through everybody.
fn the_loot(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    let seed = it.id * 73 + 1;
    let shot = it.all("shoots").next();
    let fires = shot.map_or(it.goes, |t| t.b);
    if b >= LOADS && s.there(it.by) {
        let kicks = if shot.is_some() {
            hop(b, fires, fires + 0.3)
        } else {
            0.0
        };
        let k = spring(seg(b, LOADS, LOADS + 0.6)) * (1.0 - ei(seg(b, fires + 0.5, fires + 1.0))) - 0.3 * kicks;
        let swells = if b < fires && shot.is_some() {
            soft(seg(b, fires - 0.7, fires - 0.05))
        } else {
            0.6 * kicks
        };
        let foot = s.foot(it.by);
        let mouth = cannon(fx, foot, s.foot(on), on, k, swells, b < fires);
        if let Some(u) = after(b, LOADS - 0.1, 0.8) {
            fx.dust(foot, 90.0, u, u64::from(seed) + 3);
        }
        if let (Some(t), Some(u)) = (shot, after(b, fires, 1.0)) {
            cloud(fx, mouth, 74.0, 7, mix(SILVER, WHITE, 0.6), u, seed);
            fx.star(
                behind(mouth, -20.0),
                62.0,
                WHITE,
                (b - fires) * s.beat,
                u64::from(seed) + 4,
            );
            if let Some(u) = after(b, t.b, HOME) {
                let to = s.mid(on);
                let at = |u: f64| moved(between(mouth, to, u), (0.0, 0.0, 30.0 * bump(u)));
                let trail: Vec<P3> = (0..=8).map(|i| at((u - 0.3 * f64::from(i) / 8.0).max(0.0))).collect();
                fx.trail(&trail, 34.0, WHITE, 0.7);
                fx.card(
                    Card::instrument(on, Place::facing(behind(at(u), -40.0), 0.0))
                        .size(1.25)
                        .roll(720.0 * u),
                );
            }
        }
    }
    if let Some(t) = shot {
        let from = t.sq.first().map_or((0.0, 0.0), |&q| s.at(q));
        for &v in &t.who {
            let u = b - gets_to(s, t, v);
            if u >= 0.0 && s.there(v) {
                let (hit, way) = s.side(v, from);
                let size = if v == on { 1.2 } else { 0.9 };
                fx.blow(
                    hit,
                    Some(way),
                    [255.0, 240.0, 170.0],
                    size,
                    u * s.beat,
                    u64::from(seed) + v as u64,
                );
            }
        }
    } else if let Some(u) = after(b, it.goes, 0.4)
        && s.there(on)
    {
        // nobody is left to shoot it: it just drops back in
        let at = moved(s.mid(on), (0.0, 0.0, 300.0 * (1.0 - ei(u))));
        fx.card(Card::instrument(on, Place::facing(behind(at, -30.0), 0.0)).roll(-40.0 * (1.0 - u)));
    }
}

// ---- TOCCATA

/// When the first candle is lit, and when the singers peep out of the boards.
const LIGHTS: f64 = -2.9;
const PEEPS: f64 = -0.62;

/// So long before a big beat the choir sets off, and so long after it it stands.
const SETS_OFF: f64 = 0.62;
const STANDS: f64 = 0.14;

/// How far behind the middle of its squares it stands: before nobody who is in one of them.
const BEHIND: f64 = 17.0;

/// How long who was walked through stays white.
const WHITE_FOR: f64 = 2.2;

fn toccata(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    // the famous first notes
    let k = seg(b, -3.95, -3.35) * (1.0 - seg(b, 1.1, 1.7));
    let loud = [(-3.5, -3.05), (-2.85, -2.45), (-0.5, 1.0)].map(|(a, z)| there(b, a, z, 0.06));
    front(fx, s.foot(p.who), 1.0, k, loud[0].max(loud[1]).max(loud[2]), b);
    let Some(row) = p.told("choir").and_then(|t| Row::of(s, t)) else {
        return;
    };
    if b >= 0.0 {
        return;
    }
    let seed = p.sn * 83;
    // mist creeps in at the edge, and one green candle after the other is lit
    let n = f64::from(row.lanes.max(2) - 1);
    for (j, i) in row.singers().enumerate() {
        let at = row.at(s, i, 0.0);
        let at = (at.0, at.1 - BEHIND);
        let lit = LIGHTS + 1.9 * j as f64 / n;
        let out = 0.36 * spring(seg(b, PEEPS, PEEPS + 0.4));
        candle(fx, at, spring(seg(b, lit, lit + 0.45)), b);
        singer(fx, at, one_of(&row, i, out, b, 0.0), 0.0, b);
    }
    for i in 0..row.lanes {
        mist(fx, s, row.at(s, i, 0.0), seed + i as u32, seg(b, -3.3, -2.3), b);
    }
    shine(fx, s, &row, 0.0, seg(b, -1.3, -0.4));
}

/// The singer of lane `i`, `out` of the boards, while the row moves on with `goes` (0 to 1).
fn one_of(row: &Row, i: i32, out: f64, b: f64, goes: f64) -> Singer {
    // (the odd ones take their breath when the even ones sing)
    let sings = 0.5 + 0.5 * wave(0.5 * b + 0.25 + 0.5 * f64::from(i % 2));
    Singer {
        out,
        sings: sings.max(1.0 - seg(b, 0.6, 1.2)).max(goes),
        looks: row.looks(),
        tall: 0.95 + 0.1 * dice(41, i as u64),
        blown: -9.0 * goes * row.looks(),
    }
}

/// How far (0 to 1) the singer at floor point `at` ducks, because somebody is right behind it who would be hidden.
fn ducks(s: &Scene, at: (f64, f64)) -> f64 {
    let behind = (at.0, at.1 + BEHIND - Geo::SQ);
    let near = s.nearest(behind, 90.0, |_| false);
    near.map_or(0.0, |v| 1.0 - seg(dist(s.foot(v), behind), 45.0, 90.0))
}

/// Mist on the boards round `at`, `k` (0 to 1) of it.
fn mist(fx: &mut Fx, s: &Scene, at: (f64, f64), seed: u32, k: f64, b: f64) {
    if k <= 0.0 || !s.geo.holds(at) {
        return;
    }
    for j in 0..2_u32 {
        let turns = 0.42 * b + 0.5 * f64::from(j) + dice(seed, j.into());
        let u = turns - turns.floor();
        let x = at.0 + 34.0 * (dice(seed + 7, (turns.floor() + 90.0) as u64) - 0.5) + 30.0 * (f64::from(j) - 0.5);
        fx.puff(
            (x, at.1 + 6.0, 6.0),
            40.0 * k,
            FOG,
            0.12 + 0.8 * u,
            u64::from(seed) + u64::from(j),
        );
    }
}

/// The moon shows where the gap is: on the lane before the row on `line`, and on the empty place in it.
fn shine(fx: &mut Fx, s: &Scene, row: &Row, line: f64, k: f64) {
    if k <= 0.0 {
        return;
    }
    let from = line.round().max(0.0) as i32;
    for l in from..row.lines {
        let (c, r) = s.geo.square_at(row.at(s, row.gap, l.into()));
        if s.geo.on(c, r) {
            let far = f64::from(l) - line;
            fx.square(
                Sq::new(c as i8, r as i8),
                MOON,
                k * (1.05 - 0.08 * far).clamp(0.65, 1.0),
            );
        }
    }
    let at = row.at(s, row.gap, line);
    moonlight(fx, at, k);
}

/// On which line the choir is, and how fast it walks (0 to 1).
fn on_line(row: &Row, it: &Stay, b: f64) -> (f64, f64) {
    let last = f64::from(row.lines) - 0.3;
    let (mut line, mut goes) = (0.0, 0.0);
    for t in it.all("walks") {
        let u = seg(b, t.b - SETS_OFF, t.b + STANDS);
        if u <= 0.0 {
            break;
        }
        line = lerp(line, t.n.min(last), soft(u));
        goes = bump(u);
    }
    (line, goes)
}

fn the_choir(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(row) = Row::of(s, &it.came) else { return };
    let seed = it.id * 89 + 7;
    let (line, goes) = on_line(&row, it, b);
    // at the end it sinks into its mist
    let ends = seg(b, it.goes + 0.2, it.goes + 1.1);
    let line = line + 0.5 * eo(ends);
    let out = (0.36 + 0.64 * spring(seg(b, -0.04, 0.5))) * (1.0 - ei(ends));
    shine(fx, s, &row, line, 1.0 - seg(b, it.goes, it.goes + 0.5));
    // (it sways with the music, all of it together)
    let sways = 0.075 * wave(0.25 * b) * seg(b, 0.6, 1.6) + 0.12 * goes * row.looks();
    for i in row.singers() {
        let (x, y) = row.at(s, i, line);
        let bobs = 7.0 * hop(b - b.floor() + if i % 2 == 0 { 0.0 } else { 0.1 }, 0.0, 0.6) * seg(b, 0.8, 1.2);
        let at = (x, y - BEHIND);
        let low = 0.34 * ducks(s, at);
        singer(
            fx,
            at,
            one_of(&row, i, (out + 0.01 * bobs).min(1.12) - low, b, goes),
            sways,
            b,
        );
        if ends < 1.0 {
            mist(fx, s, (x, y - BEHIND), seed + i as u32, 1.0 - ends, b);
        }
    }
    let pops = (b < 1.0)
        .then_some(0.0)
        .into_iter()
        .chain((b >= it.goes).then_some(it.goes + 0.5));
    for t in pops {
        if let Some(u) = after(b, t, 0.9) {
            for i in row.singers() {
                let (x, y) = row.at(s, i, line);
                cloud(fx, (x, y - BEHIND, 12.0), 58.0, 3, FOG, u, seed + 3 * i as u32);
            }
        }
    }
    // whom it walks through
    let walks = it.all("walks").map(|t| (t.b, &t.who)).chain([(0.0, &it.came.who)]);
    for (n, (at, who)) in walks.enumerate() {
        for &v in who.iter().filter(|&&v| s.there(v)) {
            let (mid, seed) = (s.mid(v), seed + 31 * n as u32 + v as u32);
            if b >= at {
                fx.blow(mid, None, [244.0, 238.0, 255.0], 1.35, (b - at) * s.beat, seed.into());
            }
            if let Some(u) = after(b, at, 1.1) {
                cloud(fx, mid, 92.0, 7, FOG, u, seed);
            }
        }
    }
    for t in it.all("cold") {
        for &v in t.who.iter().filter(|&&v| s.there(v)) {
            if let Some(u) = after(b, t.b, 1.0) {
                let mid = s.mid(v);
                fx.ring3(
                    moved(mid, (0.0, 0.0, -20.0)),
                    34.0 + 44.0 * eo(u),
                    11.0 * (1.0 - u),
                    MOON,
                    1.0 - u,
                );
                cloud(fx, mid, 58.0, 5, mix(MOON, WHITE, 0.4), u, seed + v as u32);
            }
        }
    }
    // its song
    for t in it.all("walks").map(|t| t.b).chain([0.0]) {
        if let Some(u) = after(b, t + 0.05, 1.3) {
            for (j, i) in row.singers().enumerate().filter(|(j, _)| j % 2 == 0) {
                let (x, y) = row.at(s, i, line);
                let at = (
                    x + 22.0 * wave(0.7 * u + 0.3 * j as f64),
                    y - BEHIND,
                    150.0 + 80.0 * eo(u),
                );
                fx.note(at, 34.0 * (1.0 - ei(u)), FLAME, 0.3 * wave(u + 0.2 * j as f64));
            }
        }
    }
}

/// White as chalk, whoever it walks through; and who is in the gap only shivers.
fn as_white_as_chalk(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let walks = it
        .all("walks")
        .map(|t| (t.b - 0.08, &t.who))
        .chain([(0.0, &it.came.who)]);
    let hit = walks
        .filter(|(t, v)| b >= *t && v.contains(&who))
        .map(|w| w.0)
        .fold(f64::NEG_INFINITY, f64::max);
    let u = b - hit;
    if u < WHITE_FOR {
        let k = seg(u, 0.0, 0.06) * (1.0 - seg(u, WHITE_FOR - 0.6, WHITE_FOR));
        let jumps = 1.0 - spring(seg(u, 0.05, 0.6));
        return Body {
            squash: (1.0 - 0.2 * jumps, 1.0 + 0.22 * jumps),
            ..pale(s, who, k, b).and(Body::up(24.0 * hop(u, 0.0, 0.5)))
        };
    }
    let cold = it.all("cold").filter(|t| b >= t.b && t.who.contains(&who)).last();
    let Some(t) = cold else { return Body::SAME };
    let k = there(b - t.b, 0.0, 1.4, 0.1);
    Body {
        by: (3.6 * k * wave(8.0 * b), 0.0, 0.0),
        tint: dyed(s.color(who), MOON, 0.55 * k),
        ..Body::SAME
    }
}
