//! WRONG DOOR: four doors with nothing behind them, a chase in at one and out at another, and the last one opens at the wrong
//! moment.

use super::super::prelude::*;
use super::LIME;

/// Red, blue, yellow and green, in the order they run through them.
const PAINT: [V3; 4] = [
    [232.0, 50.0, 48.0],
    [54.0, 118.0, 246.0],
    [255.0, 206.0, 44.0],
    [58.0, 190.0, 88.0],
];
const INSIDE: V3 = [26.0, 18.0, 40.0];
/// Half a doorway, its height, and how high the whole door is.
const HALF: f64 = 39.0;
const TALL: f64 = 140.0;
const HIGH: f64 = 166.0;

/// In the beats of the move: the enemy goes in, out, in and out, and the Cimbasso behind it, but for the last time.
const FOE: [f64; 4] = [-3.0, -2.5, -2.0, -1.38];
const ME: [f64; 4] = [-2.78, -2.25, -1.75, -1.5];
/// The Cimbasso is back in there, and all is shut.
const SHUT: f64 = -1.0;
/// It shows in the last door until then, and another door opens for it.
const PEEKS: f64 = 0.55;
const LEAVES: f64 = 0.68;

/// Everything about the chase: where the doors stand, and where everybody comes from and ends.
struct Chase {
    doors: [(f64, f64); 4],
    foe: usize,
    foe_from: (f64, f64),
    foe_ends: (f64, f64),
    me_from: (f64, f64),
    me_ends: (f64, f64),
    /// To which side of the last door the enemy ends: -1 left, 1 right, 0 before or behind it.
    side: f64,
    /// Through which door the Cimbasso comes out at the end.
    out: usize,
}

fn chase(s: &Scene, p: &Played) -> Option<Chase> {
    let t = p.told("doors")?;
    if t.sq.len() < 8 {
        return None;
    }
    let at = |i: usize| s.at(t.sq[i]);
    let doors = [at(0), at(1), at(2), at(3)];
    let (foe_ends, me_ends) = (at(4), at(5));
    let dx = foe_ends.0 - doors[3].0;
    let level = (foe_ends.1 - doors[3].1).abs() < 50.0;
    let near = |i: &usize| dist(doors[*i], me_ends);
    let out = (0..3)
        .filter(|&i| dist(doors[i], doors[3]) > 10.0)
        .min_by(|a, b| near(a).total_cmp(&near(b)))?;
    Some(Chase {
        doors,
        foe: *t.who.first()?,
        foe_from: at(6),
        foe_ends,
        me_from: at(7),
        me_ends,
        side: if level { dx.signum() } else { 0.0 },
        out,
    })
}

impl Chase {
    /// How far door `i` stands open at `b`: 0 shut, 1 at a right angle to its frame, 2 all the way round.
    fn open(&self, i: usize, b: f64) -> f64 {
        let part = |a: f64, z: f64| seg(b, a, z);
        let mut k: f64 = match i {
            0 => 1.25 * (eo(part(-3.42, -3.2)) - part(-2.72, -2.62)),
            1 => 1.6 * (eo(part(-2.58, FOE[1] + 0.04)) - part(-2.1, -1.98)),
            2 => 1.25 * (eo(part(-2.36, -2.14)) - part(-1.68, -1.58)),
            _ => 1.5 * (eo(part(-1.58, ME[3] + 0.04)) - part(SHUT - 0.08, SHUT)),
        };
        if i == 3 {
            let wide = if self.side == 0.0 { 1.1 } else { 1.9 };
            let slam = part(-0.13, 0.0);
            k += wide * (slam * slam + 0.06 * wave(4.0 * b) * there(b, 0.0, 0.3, 0.1)) * (1.0 - eo(part(PEEKS, 0.85)));
        }
        if i == self.out {
            // slowly, by itself
            k += 1.3 * part(LEAVES, LEAVES + 0.35);
        }
        k
    }

    /// When door `i` falls over.
    fn falls(&self, i: usize) -> f64 {
        match i {
            _ if i == self.out => 1.42,
            3 => 1.28,
            _ => 1.0 + 0.09 * i as f64,
        }
    }

    /// The door that is drawn for door `i`: with little room the same one serves twice.
    fn first(&self, i: usize) -> usize {
        (0..i).find(|&j| dist(self.doors[i], self.doors[j]) < 10.0).unwrap_or(i)
    }

    /// Right before door `i`.
    fn sill(&self, i: usize) -> (f64, f64) {
        (self.doors[i].0, self.doors[i].1 + 12.0)
    }

    /// Where the Cimbasso jumps out at the enemy: before the last door, on the other side.
    fn boo(&self) -> (f64, f64) {
        let side = if self.side == 0.0 { 1.0 } else { self.side };
        (self.doors[3].0 - 34.0 * side, self.doors[3].1 + 64.0)
    }
}

/// Where somebody is in the chase: over which floor point, how high, leaning how much, how big; none: behind a door.
type Pose = Option<((f64, f64), f64, f64, f64)>;

/// It runs from `p` to `q` between two beats, with little hops, and stands before and after that.
fn runs(b: f64, (a, z): (f64, f64), p: (f64, f64), q: (f64, f64)) -> Pose {
    let u = seg(b, a, z);
    let goes = u > 0.0 && u < 1.0;
    let h = if goes { 15.0 * wave(3.0 * u).abs() } else { 0.0 };
    let lean = if goes {
        16.0 * ((q.0 - p.0) / 90.0).clamp(-1.0, 1.0)
    } else {
        0.0
    };
    Some((along(p, q, u), h, lean, 1.0))
}

/// The enemy at `b`.
fn foe_at(c: &Chase, b: f64) -> Pose {
    match b {
        b if b < FOE[0] => runs(b, (FOE[0] - 0.5, FOE[0]), c.foe_from, c.sill(0)),
        b if b < FOE[1] => None,
        b if b < FOE[2] => runs(b, (FOE[1], FOE[2]), c.sill(1), c.sill(2)),
        b if b < FOE[3] => None,
        b if b < SHUT => {
            // it sees who is there, and jumps aside
            let u = eo(seg(b, FOE[3] + 0.12, SHUT));
            Some((along(c.sill(3), c.foe_ends, u), 46.0 * bump(u), 0.0, 1.0))
        }
        _ => Some((c.foe_ends, 0.0, 0.0, 1.0)),
    }
}

/// The Cimbasso at `b`.
fn me_at(c: &Chase, b: f64) -> Pose {
    match b {
        b if b < ME[0] => runs(b, (ME[0] - 0.56, ME[0]), c.me_from, c.sill(0)),
        b if b < ME[1] => None,
        b if b < ME[2] => runs(b, (ME[1], ME[2]), c.sill(1), c.sill(2)),
        b if b < ME[3] => None,
        b if b < SHUT - 0.08 => {
            // out with a hop, a look, and in again
            let u = spring(seg(b, ME[3], ME[3] + 0.16)) - ei(seg(b, SHUT - 0.24, SHUT - 0.08));
            Some((
                along(c.sill(3), c.boo(), u),
                20.0 * hop(b, ME[3], ME[3] + 0.2),
                0.0,
                1.0,
            ))
        }
        b if b < -0.04 => None,
        b if b < PEEKS + 0.12 => Some(((c.doors[3].0, c.doors[3].1 - 3.0), 0.0, 0.0, 0.84)),
        b if b < LEAVES + 0.16 => None,
        _ => {
            let u = eo(seg(b, LEAVES + 0.16, 1.1));
            let from = c.sill(c.out);
            Some((
                along(from, c.me_ends, u),
                10.0 * wave(1.0 * u).abs(),
                0.0,
                lerp(0.84, 1.0, u),
            ))
        }
    }
}

pub fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(c) = chase(s, p) else { return Body::SAME };
    let pose = match who {
        _ if who == p.who => me_at(&c, b),
        _ if who == c.foe => foe_at(&c, b),
        _ => return Body::SAME,
    };
    let foot = s.foot(who);
    let Some((at, h, lean, scale)) = pose else {
        // (below the floor it throws no shadow either)
        return Body {
            by: (0.0, 0.0, -200.0),
            ..Body::HIDDEN
        };
    };
    // (when all is over, or if something else has sent it away, it is where the rules have it)
    if b > 1.12 {
        return Body::SAME;
    }
    let mut body = Body {
        by: (at.0 - foot.0, at.1 - foot.1, h),
        roll: lean,
        scale,
        ..Body::SAME
    };
    if who != c.foe {
        return body;
    }
    if (SHUT..-0.05).contains(&b) {
        // it does not move; only its glass trembles
        body.by.0 += 1.8 * wave(8.0 * b);
        body.roll = 7.0 * -c.side * eo(seg(b, SHUT, SHUT + 0.3));
    } else if b >= 0.0 {
        // flat behind the door; then it tips over on its face, and is round again
        let (tips, round) = (ei(seg(b, 0.82, 0.95)), spring(seg(b, 0.97, 1.12)));
        let wide = lerp(1.2, 1.42, tips);
        let high = lerp(1.16, 0.3, tips);
        body.squash = (lerp(wide, 1.0, round), lerp(high, 1.0, round));
        let pressed = 1.0 - seg(b, 0.82, 0.97);
        body.by.1 -= 16.0 * pressed;
        body.by.0 += 6.0 * c.side * pressed;
        if c.side == 0.0 {
            body.by.1 += 34.0 * pressed;
        }
        body.ring = 0.4 + 0.6 * round;
    }
    body
}

/// A door as it stands: see [`door`].
struct Door {
    at: (f64, f64),
    size: f64,
    col: V3,
    open: f64,
    /// On which side its hinges are.
    hinge: f64,
    /// How high over the boards it is, how much it is pressed, and how far it has toppled over.
    lift: f64,
    squash: f64,
    tip: f64,
}

pub fn wrong_door(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(c) = chase(s, p) else { return };
    let seed = p.sn * 31;
    for (i, paint) in PAINT.into_iter().enumerate() {
        if c.first(i) != i {
            continue;
        }
        let at = c.doors[i];
        let lands = -3.86 + 0.1 * i as f64;
        let falls = c.falls(i);
        if b < lands - 0.3 || b > falls + 0.6 {
            continue;
        }
        let same = (0..4).filter(|&j| c.first(j) == i);
        let open: f64 = same.map(|j| c.open(j, b)).fold(0.0, f64::max);
        let drop = 1.0 - seg(b, lands - 0.3, lands);
        let size = ((headroom(s, up(at, 0.0)) + 20.0) / HIGH).clamp(0.72, 1.0);
        let hinge = match i {
            3 if c.side != 0.0 => c.side,
            // (it opens away from where they come from)
            _ if at.0 > c.foe_from.0 => 1.0,
            _ => -1.0,
        };
        door(
            fx,
            s,
            &Door {
                at,
                size,
                col: paint,
                open,
                hinge,
                lift: 420.0 * drop * drop,
                squash: 1.0 - 0.16 * hop(b, lands, lands + 0.35),
                tip: ei(seg(b, falls, falls + 0.3)),
            },
            (i == 3 && (-0.2..0.8).contains(&b)).then_some(c.foe_ends.1 + 26.0),
        );
        fx.dust(at, 84.0, seg(b, lands, lands + 0.7), u64::from(seed) + i as u64);
        // it lies flat, and is gone in its dust
        if let Some(u) = after(b, falls + 0.26, 0.5) {
            for k in 0..5u32 {
                let x = at.0 + fall_side(s, at) * (10.0 + 36.0 * f64::from(k));
                fx.puff(
                    (x, at.1 + 4.0, 14.0),
                    34.0,
                    mix(paint, WHITE, 0.72),
                    u,
                    u64::from(seed + k),
                );
            }
        }
    }
    // the two slams in between
    for (i, at) in [(1, FOE[1]), (3, ME[3])] {
        let (x, y) = c.sill(i);
        let age = (b - at) * s.beat;
        let side = if x > c.foe_from.0 { 1.0 } else { -1.0 };
        fx.blow(
            (x - 46.0 * side, y, 104.0),
            None,
            PAINT[i],
            0.75,
            age,
            u64::from(seed) + 7 + i as u64,
        );
        slam_marks(fx, up((x, y), 70.0), after(b, at, 0.45), PAINT[i]);
    }
    // it has seen it
    if let Some(u) = after(b, FOE[3] + 0.06, 0.36) {
        let (x, y, h) = s.top(c.foe);
        for k in [-1.0, 0.0, 1.0] {
            let mut t = Tool::new(Place::facing((x + 26.0 * k, y, h + 18.0 + 8.0 * eo(u)), 0.42 * k));
            t.rod((0.0, 0.0), (0.0, 20.0 * (1.0 - u) + 4.0), 5.0, WHITE);
            fx.tool(t);
        }
    }
    if b >= 0.0 {
        let age = b * s.beat;
        let (x, y) = c.foe_ends;
        let at = (x, y + 30.0, 92.0);
        fx.blow((x + 44.0 * c.side, y + 34.0, 118.0), None, LIME, 1.15, age, seed.into());
        slam_marks(fx, at, after(b, 0.0, 0.5), LIME);
        fx.shock((x, y), 150.0, seg(age, 0.0, 0.4), PAINT[3]);
        if (0.5..1.5).contains(&b) {
            dizzy(fx, s.top(c.foe), 0.9 * b, there(b, 0.7, 1.5, 0.2), GOLD);
        }
    }
}

/// Short thick lines round something that has just slammed.
fn slam_marks(fx: &mut Fx, at: P3, u: Option<f64>, col: V3) {
    let Some(u) = u else { return };
    for i in 0..8 {
        let way = (f64::from(i) + 0.5) * dmath::TAU / 8.0;
        let (r0, r1) = (74.0 + 40.0 * eo(u), 74.0 + 40.0 * eo(u) + 26.0 * (1.0 - u));
        let (p, q) = (polar((0.0, 0.0), way, r0), polar((0.0, 0.0), way, r1));
        let mut t = Tool::new(Place::facing(at, 0.0));
        t.rod(p, q, 5.5 * (1.0 - 0.6 * u), mix(col, WHITE, 0.5));
        fx.tool(t);
    }
}

/// To which side a door at `at` falls over: where there is stage.
fn fall_side(s: &Scene, at: (f64, f64)) -> f64 {
    if at.0 + 170.0 < s.geo.x1() { 1.0 } else { -1.0 }
}

/// A door in its frame, with nothing behind it. Its leaf lies before what stands at `before`, if it is told so.
fn door(fx: &mut Fx, s: &Scene, d: &Door, before: Option<f64>) {
    let (x, y) = (d.at.0, d.at.1 - 6.0);
    // (it topples over its foot like a card)
    let falls = fall_side(s, d.at);
    let (sn, cs) = (dmath::sin(d.tip * dmath::PI / 2.0), dmath::cos(d.tip * dmath::PI / 2.0));
    let foot = (HALF + 16.0) * d.size;
    let wide = 1.0 + 0.6 * (1.0 - d.squash);
    // (`out` is how far toward us)
    let at = |u: f64, h: f64, out: f64| {
        let (h, u) = (h * d.size * d.squash, u * d.size * wide);
        let far = foot - falls * u;
        (
            x + falls * (foot - far * cs + h * sn),
            y + out * d.size,
            2.0 + d.lift + h * cs + far * sn,
        )
    };
    let rect = |t: &mut Tool, (u0, h0): (f64, f64), (u1, h1): (f64, f64), col: V3| {
        t.side(
            &[at(u0, h0, 0.0), at(u0, h1, 0.0), at(u1, h1, 0.0), at(u1, h0, 0.0)],
            col,
        );
    };
    let dark = mix(d.col, [30.0, 14.0, 50.0], 0.42);
    let pale = mix(d.col, WHITE, 0.45);
    let mut t = Tool::new(Place::facing((x, y - 6.0, d.lift), 0.0));
    rect(&mut t, (-HALF, 0.0), (HALF, TALL), INSIDE);
    for side in [-1.0, 1.0] {
        rect(&mut t, (side * HALF, 0.0), (side * (HALF + 13.0), TALL + 8.0), pale);
    }
    rect(&mut t, (-HALF - 13.0, TALL), (HALF + 13.0, TALL + 14.0), pale);
    rect(&mut t, (-HALF - 19.0, TALL + 14.0), (HALF + 19.0, HIGH), d.col);
    rect(&mut t, (-HALF - 16.0, 0.0), (HALF + 16.0, 7.0), dark);
    fx.tool(t);
    // the leaf, on its hinges
    let ang = d.open * dmath::PI / 2.0;
    let leaf = |a: f64, h: f64| {
        let a = a * (2.0 * HALF - 2.0);
        at(
            d.hinge * (HALF - 1.0 - a * dmath::cos(ang)),
            h,
            3.0 + a * dmath::sin(ang),
        )
    };
    let sorted = before.unwrap_or(y + 1.0 + 60.0 * dmath::sin(ang).max(0.0));
    let mut t = Tool::new(Place::facing((x, sorted, d.lift), 0.0));
    let plate = |t: &mut Tool, (a0, h0): (f64, f64), (a1, h1): (f64, f64), col: V3| {
        t.side(&[leaf(a0, h0), leaf(a0, h1), leaf(a1, h1), leaf(a1, h0)], col);
    };
    plate(&mut t, (0.0, 4.0), (1.0, TALL - 2.0), d.col);
    for (h0, h1) in [(16.0, 60.0), (76.0, 126.0)] {
        plate(&mut t, (0.14, h0), (0.86, h1), dark);
        plate(&mut t, (0.21, h0 + 6.0), (0.79, h1 - 6.0), mix(d.col, WHITE, 0.2));
    }
    let knob = leaf(0.88, 68.0);
    t.side(
        &(0..8)
            .map(|i| {
                let (u, v) = polar((0.0, 0.0), f64::from(i) * dmath::TAU / 8.0, 7.5 * d.size);
                (knob.0 + u, knob.1, knob.2 + v)
            })
            .collect::<Vec<_>>(),
        WHITE,
    );
    fx.tool(t);
}
