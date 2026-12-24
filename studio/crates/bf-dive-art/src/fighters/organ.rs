//! Organ, the haunted cathedral: It hardly moves; its ghosts do the work, and two eyes in the dark show you where they are hiding.

mod ghost;
mod pipes;
mod sleeper;

use super::prelude::*;
use ghost::{Flight, LEAVES, SLIME};
use pipes::{Peeps, SILVER, front, haunted};
use sleeper::{Eyes, PALE, Upright, asleep, feathers, swings};

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => haunted_pipes(fx, s, p, b),
        Slot::Lv2 => rest_in_peace(fx, s, p, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => flown_through(s, p, b, who),
        Slot::Lv2 => slept_on(s, p, b, who),
        _ => Body::SAME,
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "pipe" => the_pipe(fx, s, it, b),
        "sleeps" => {
            the_sleeper(fx, s, it, b);
            fly(fx, s, it, b);
        }
        _ => {}
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "sleeps" => by_the_pillow(s, it, b, who),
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
    front(fx, s.foot(p.who), k, there(b, -0.7, 0.5, 0.2), b);
    if b < 0.0 {
        haunted(
            fx,
            f.to,
            out(b - RISES),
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
        let top = up(f.to, pipes::HIGH * std::f64::consts::SQRT_2);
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
    let k = (1.0 - 0.32 * ducks) * (1.0 - ei(seg(b, it.goes + 0.1, it.goes + 0.6)));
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
const BACK: f64 = 36.0;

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
    front(fx, s.foot(p.who), k, there(b, -3.6, -2.6, 0.2), b);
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
        feathers(fx, up(at, 70.0), u, seed + 2);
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
    let shows = Place::facing(
        if b < 0.4 {
            moved(bed, (0.0, BACK + 14.0, 0.0))
        } else {
            bed
        },
        0.0,
    );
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
        asleep(&mut ghost, flat.max(sinks), eyes, b);
        fx.tool(ghost);
        if eyes == Eyes::Angry {
            fx.glow(shows.point((-84.0, 47.0)), 54.0, [255.0, 66.0, 48.0], 0.7);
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
            feathers(fx, s.mid(who), u, it.id * 7 + 11 * i as u32);
        }
    }
}
