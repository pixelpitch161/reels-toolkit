//! The strikes along a line: shove (redrawn in full: the model for the rest), pierce, fan, chain, hook and surf. How a
//! strike is written: [`super::fx`]. Those still taking a [`Flat`] are the old flat shapes, waiting to be redrawn.

use bf_core::dmath;
use bf_stagedive::stage::{Dir, Sq};

use super::air::P3;
use super::flat::{Flat, ring_reach};
use super::fx::{
    Fx, MID, Place, Tool, WHITE, along, along_path, angle, behind, bump, dist, ei, eo, lerp, polar, seg, up,
};
use super::pen::{INK, mix};
use super::powers::{Hit, Look, Motif, Play, Scene, Strike, fan_main, links, main_dir};
use crate::camera::V3;

/// The rest of a straight line from `s` along `d` to the stage's edge, in squares (at least 1).
fn to_edge(s: Sq, d: Dir, n: u8) -> f64 {
    let mut k = 0;
    let mut q = s;
    loop {
        let next = q + d;
        if next.c < 0 || next.r < 0 || next.c >= n as i8 || next.r >= n as i8 {
            break;
        }
        q = next;
        k += 1;
    }
    f64::from(k.max(1)) + 0.4
}

/// The cobra's way to `h`: straight when it is on a line from `from`, else along one line and round a corner onto
/// the way it pushed.
fn cobra_path(scene: &Scene, from: Sq, h: &Hit) -> Vec<(f64, f64)> {
    let (vc, vr) = (h.at.c - from.c, h.at.r - from.r);
    let straight = vc == 0 || vr == 0 || vc.abs() == vr.abs();
    let (me, to) = (scene.at(from), scene.at(h.at));
    if straight {
        return vec![me, to];
    }
    let corner = h.dir.and_then(|d| {
        (1..8).map(|k| Sq::new(h.at.c - d.dc * k, h.at.r - d.dr * k)).find(|q| {
            let (c, r) = (q.c - from.c, q.r - from.r);
            (c, r) != (0, 0) && (c == 0 || r == 0 || c.abs() == r.abs())
        })
    });
    match corner {
        Some(q) => vec![me, scene.at(q), to],
        None => vec![me, to],
    }
}

/// Shove: the first one in a line goes straight away. What travels is the fighter's own; the contact, the skid and the
/// dust are every push's ([`super::push`]).
pub(super) fn shove(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
    let me = scene.at(s.from);
    let d = main_dir(p, s);
    let target = s.hits.first().map_or(scene.ahead(s.from, d, 1.6), |h| scene.at(h.at));
    let way = Way {
        me,
        target,
        ang: angle(me, target),
        len: dist(me, target),
        r: scene.geo.ball_r(),
        // (one with its back to a wall or to another stays where it is)
        gives: s.hits.first().is_none_or(|h| h.path.len() > 1 || h.out),
    };
    let (col, hi) = (look.col, look.hi);
    match look.motif {
        Motif::Blasts => blasts(fx, &way, col, hi, age),
        Motif::Hammer => hammer(fx, &way, col, hi, age),
        Motif::Echo => echo(fx, scene, s, d, &way, col, hi, age),
        Motif::Cobra => {
            // round its corner when the target is off its line
            let pts = match s.hits.first() {
                Some(h) => cobra_path(scene, s.from, h),
                None => vec![me, target],
            };
            cobra(fx, &pts, col, age);
        }
        Motif::Piercing => {
            // the tiny note runs the whole line
            let end = scene.ahead(s.from, d, to_edge(s.from, d, scene.geo.n));
            piercing(fx, &way, end, col, hi, age);
        }
        Motif::Endpin => endpin(fx, &way, col, hi, age),
        Motif::Tiptoe => tiptoe(fx, &way, col, hi, age),
        Motif::WreckingBall => wrecking_ball(fx, &way, col, hi, age),
        Motif::Rests => {
            // the slash after a rest is twice as big
            let rested = s.hits.first().is_some_and(|h| h.len >= 3);
            bow_slash(fx, &way, col, hi, rested, age);
        }
        Motif::Walking => {
            let steps: Vec<(f64, f64)> = s.mover_path.iter().skip(1).map(|&q| scene.at(q)).collect();
            // (it walks on as it strikes, and its strings with it)
            let now = Way {
                me: scene.ball(p.who, t, me),
                ..way
            };
            walking(fx, &now, &steps, col, hi, age);
        }
        Motif::Lever => lever(fx, &way, col, hi, age),
        Motif::Pick => pick(fx, &way, col, hi, age),
        Motif::Paradiddle => paradiddle(fx, &way, col, hi, age),
        Motif::Steamroller => {
            let from = s.mover_path.first().map_or(me, |&q| scene.at(q));
            let to = s.mover_path.last().map_or(me, |&q| scene.at(q));
            steamroller(fx, &way, (from, to), col, hi, age);
        }
        _ => {}
    }
}

/// A shove's line: from the mover to its target.
struct Way {
    /// The floor point under the mover.
    me: (f64, f64),
    /// The floor point under its target.
    target: (f64, f64),
    /// The angle from the one to the other.
    ang: f64,
    /// How far apart they are.
    len: f64,
    /// A ball's radius.
    r: f64,
    /// Whether the target gives way.
    gives: bool,
}

impl Way {
    /// The point `d` along the line from the mover's middle, at height `h`.
    fn on(&self, d: f64, h: f64) -> P3 {
        up(polar(self.me, self.ang, d), h)
    }

    /// Where the line meets the target's ball.
    fn end(&self) -> f64 {
        (self.len - self.r).max(self.r)
    }

    /// How far a thrust runs on after its target as it lands: `n` units further within a few frames, and back by
    /// `back`. Not into one that stays where it is.
    fn follow(&self, age: f64, n: f64, back: f64) -> f64 {
        if self.gives {
            n * eo(seg(age, 0.0, 0.1)) * (1.0 - ei(seg(age, 0.1, back)))
        } else {
            0.0
        }
    }
}

/// How far a thing that strikes at 0 and goes back is out: from `-lead` out by the strike, held a moment, back by
/// `back`.
fn out_and_back(age: f64, lead: f64, hold: f64, back: f64) -> f64 {
    if age < 0.0 {
        eo(seg(age, -lead, 0.0))
    } else {
        1.0 - ei(seg(age, hold, back))
    }
}

/// `place` moved to the end nearer the camera of a thing on it that reaches `long` to the right, and how far along the
/// page that is: a thing is hidden and seen among the balls by where its page's middle is.
fn nearer_end(place: Place, long: f64) -> (Place, f64) {
    let d = if place.x.1 > 0.0 { long } else { 0.0 };
    let at = place.point((d, 0.0));
    (Place { at, ..place }, d)
}

/// The Trumpet: its bell swings up in front of it and fires three quick blasts.
fn blasts(fx: &mut Fx, w: &Way, brass: V3, hi: V3, age: f64) {
    let out = eo(seg(age, -0.28, -0.08)) * (1.0 - ei(seg(age, 0.32, 0.5)));
    if out > 0.0 {
        // it kicks back with each blast
        let kick: f64 = (0..3)
            .map(|i| bump(seg(age, 0.09 * f64::from(i), 0.09 * f64::from(i) + 0.09)))
            .sum();
        let mut bell = Tool::new(Place::along(
            w.on(w.r * 0.75 + 16.0 * out - 9.0 * kick, MID + 4.0),
            w.ang,
        ));
        bell.rod((-20.0, 0.0), (8.0, 0.0), 4.5, brass)
            .taper(&[(6.0, 0.0), (26.0, 0.0)], 5.0, 12.0 * out, brass)
            .metal()
            .oval((29.0, 0.0), 6.0, 21.0 * out, brass)
            .metal()
            .oval((31.0, 0.0), 3.4, 14.5 * out, mix(brass, INK, 0.72));
        fx.tool(bell);
    }
    let mouth = w.on(w.r + 26.0, MID + 4.0);
    for i in 0..3 {
        let from = -0.05 + 0.09 * f64::from(i);
        let c = if i == 1 { hi } else { brass };
        fx.blast(mouth, w.ang, w.len - w.r + 14.0, 0.52, c, seg(age, from, from + 0.3), 2);
        let left = 1.0 - seg(age, from, from + 0.12);
        if age >= from && left > 0.0 {
            fx.glow(mouth, 32.0, mix(brass, WHITE, 0.4), 0.4 * left);
        }
    }
}

/// The Bass Trumpet: a hammer flies out spinning, strikes, and comes back to its hand.
fn hammer(fx: &mut Fx, w: &Way, steel: V3, gold: V3, age: f64) {
    if !(-0.3..0.45).contains(&age) {
        return;
    }
    let far = |a: f64| {
        let u = if a < 0.0 {
            eo(seg(a, -0.3, 0.0))
        } else {
            1.0 - ei(seg(a, 0.05, 0.45))
        };
        w.r * 0.5 + (w.end() - w.r * 0.5) * u
    };
    let high = |a: f64| MID + 34.0 * bump(seg(a.abs(), 0.0, 0.42));
    let at = w.on(far(age), high(age));
    let path: Vec<P3> = (0..8)
        .rev()
        .map(|i| (age - 0.018 * f64::from(i)).clamp(-0.3, 0.45))
        .map(|a| w.on(far(a), high(a)))
        .collect();
    fx.trail(&path, 34.0, mix(gold, steel, 0.4), 0.5);
    // one turn on the way out, its head round in time for the blow, and one turn on the way back
    let turn = dmath::TAU
        * if age < 0.0 {
            (age / 0.3) * (age / 0.3)
        } else {
            -seg(age, 0.05, 0.45)
        };
    let mut tool = Tool::new(Place::along(at, w.ang + turn));
    tool.rod((-34.0, 0.0), (14.0, 0.0), 4.0, mix(gold, INK, 0.25))
        .dot((-35.0, 0.0), 5.5, gold)
        .slab(
            &[
                (8.0, -21.0),
                (28.0, -21.0),
                (31.0, -16.0),
                (31.0, 16.0),
                (28.0, 21.0),
                (8.0, 21.0),
            ],
            steel,
        )
        .metal()
        .slab(&[(13.0, -21.0), (18.0, -21.0), (18.0, 21.0), (13.0, 21.0)], gold);
    fx.tool(tool);
}

/// The Mellophone: its call goes up to the LED wall and comes back down on the target when it hits from behind.
#[allow(clippy::too_many_arguments)]
fn echo(fx: &mut Fx, scene: &Scene, s: &Strike, d: Dir, w: &Way, col: V3, hi: V3, age: f64) {
    let ahead = s.hits.first().is_some_and(|h| {
        let (vc, vr) = (h.at.c - s.from.c, h.at.r - s.from.r);
        let straight = vc == 0 || vr == 0 || vc.abs() == vr.abs();
        let d = h.dir.unwrap_or(d);
        straight && i32::from(vc) * i32::from(d.dc) + i32::from(vr) * i32::from(d.dr) > 0
    });
    let wall = |x: f64| (x, scene.geo.y0 - 8.0);
    let pts = if ahead || s.hits.is_empty() {
        vec![w.me, w.target]
    } else {
        vec![w.me, wall((w.me.0 + w.target.0) / 2.0), w.target]
    };
    let u = seg(age, -0.45, 0.0);
    let fade = 1.0 - seg(age, 0.0, 0.22);
    if u <= 0.0 || fade <= 0.0 {
        return;
    }
    for j in (0..4).rev() {
        let q = u - f64::from(j) * 0.075;
        if q <= 0.02 {
            continue;
        }
        let (at, way) = along_path(&pts, q);
        let r = 26.0 + 9.0 * f64::from(j);
        let c = if j % 2 == 0 { col } else { hi };
        // the wave's front leads, its echoes behind it wider and thinner
        let c0 = polar(at, way, -r);
        fx.arc3(
            up(c0, MID + 8.0),
            r,
            way - 1.0,
            way + 1.0,
            13.0 - 2.4 * f64::from(j),
            c,
            fade,
        );
        if j == 0 {
            fx.glow(up(at, MID + 8.0), 52.0, col, 0.6 * fade);
        }
    }
    if pts.len() > 2 {
        // the bounce off the wall
        let (l0, l1) = (dist(pts[0], pts[1]), dist(pts[1], pts[2]));
        let hit = -0.45 + 0.45 * l0 / (l0 + l1).max(1.0);
        let at = up(pts[1], MID + 16.0);
        fx.star(behind(at, -6.0), 40.0, hi, age - hit, 5);
        fx.flash(up(pts[1], 60.0), col, 1.6, 90.0, age - hit);
        let left = 1.0 - seg(age, hit, hit + 0.25);
        if age >= hit {
            fx.glow(at, 90.0, col, 0.7 * left);
            fx.ring3(
                (at.0, at.1 + 6.0, at.2),
                14.0 + 40.0 * (1.0 - left),
                7.0 * left + 1.0,
                hi,
                left,
            );
        }
    }
}

/// The Flute: a snake of crystal darts along `pts` and bites.
fn cobra(fx: &mut Fx, pts: &[(f64, f64)], ice: V3, age: f64) {
    let u = eo(seg(age, -0.5, 0.0));
    let gone = seg(age, 0.12, 0.36);
    if u <= 0.0 || gone >= 1.0 {
        return;
    }
    let total: f64 = pts.windows(2).map(|q| dist(q[0], q[1])).sum::<f64>().max(1.0);
    let head = u * (total - 34.0) / total;
    // its body lies along the way it came, winding, its tail drawing in
    let long = (230.0 / total).min(head);
    let tail = head - long * (1.0 - gone);
    let wide = 17.0 * (total / 260.0).min(1.0);
    let spot = |q: f64| {
        let (at, way) = along_path(pts, q);
        let back = (head - q) * total;
        let wind = dmath::sin(back * 0.052 - age * 26.0) * wide * (back / 50.0).min(1.0);
        (polar(at, way + dmath::PI / 2.0, wind), way)
    };
    // toward the camera it rears up, so its head comes down over whom it strikes and not behind it
    let rear = 14.0 + 46.0 * dmath::sin(spot(1.0).1).max(0.0);
    let n = 16;
    let line: Vec<P3> = (0..=n)
        .map(|i| {
            let k = f64::from(i) / f64::from(n);
            up(spot(lerp(tail, head, k)).0, MID - 8.0 + rear * k)
        })
        .collect();
    let deep = mix(ice, [40.0, 120.0, 230.0], 0.5);
    // the scales: segments going from deep to clear, each its own body among the balls
    for (i, q) in line.windows(2).enumerate() {
        let k = i as f64 / f64::from(n);
        let mut scale = Tool::new(Place::facing(behind(q[0], 8.0), 0.0));
        let step = (q[1].0 - q[0].0, q[1].1 - q[0].1, q[1].2 - q[0].2);
        let to = ((step.0), (step.2 - step.1) * std::f64::consts::FRAC_1_SQRT_2);
        scale.taper(
            &[(0.0, 0.0), to],
            2.2 + 9.3 * k * k,
            2.6 + 9.4 * k * k,
            if i % 2 == 0 { ice } else { deep },
        );
        fx.tool(scale);
    }
    if let Some(&nose) = line.last() {
        let (_, way) = spot(head);
        let open = 5.0 + 7.0 * seg(age, -0.12, 0.0);
        // (before its own neck, whichever way it goes)
        let mut face = Tool::new(Place::along(behind(nose, -8.0), way));
        // the hood, the two jaws, the eye
        face.slab(
            &[(-22.0, 0.0), (-8.0, 17.0), (6.0, 12.0), (6.0, -12.0), (-8.0, -17.0)],
            deep,
        )
        .slab(&[(0.0, 11.0), (26.0, open), (4.0, 1.0)], ice)
        .slab(&[(0.0, -11.0), (26.0, -open), (4.0, -1.0)], mix(ice, deep, 0.5))
        .dot((2.0, 6.0), 2.6, [230.0, 40.0, 70.0]);
        fx.tool(face);
        fx.glow(nose, 48.0, ice, 0.35 * (1.0 - gone));
    }
    if age >= 0.0
        && let Some(&to) = pts.last()
    {
        let (_, way) = along_path(pts, 1.0);
        fx.chips(
            up(polar(to, way, -30.0), MID),
            None,
            age,
            0.7,
            12,
            230.0,
            mix(ice, WHITE, 0.3),
            3,
        );
    }
}

/// The Piccolo: one tiny note, so high it goes the whole line.
fn piercing(fx: &mut Fx, w: &Way, end: (f64, f64), col: V3, hi: V3, age: f64) {
    if !(-0.12..0.34).contains(&age) {
        return;
    }
    let u = eo(seg(age, -0.12, 0.0));
    let left = 1.0 - seg(age, 0.08, 0.34);
    let tip = along(w.me, end, u.max(0.12));
    let from = w.on(w.r, MID + 6.0);
    fx.beam(from, up(tip, MID + 6.0), 1.5 + 6.5 * left, hi, 1.0);
    fx.lane(w.me, tip, 30.0, hi, 0.8 * left);
    // rings of sound threaded on it
    for i in 0..4 {
        let q = (f64::from(i) + 0.6) / 4.0;
        if q < u {
            let at = along(w.me, tip, q);
            let r = 8.0 + 20.0 * seg(age, -0.12 + 0.12 * q, 0.3);
            fx.arc3(
                up(polar(at, w.ang, -r), MID + 6.0),
                r * 1.6,
                w.ang - 0.8,
                w.ang + 0.8,
                5.0 * left + 1.0,
                col,
                left,
            );
        }
    }
    fx.note((tip.0, tip.1 + 2.0, MID + 14.0), 34.0, col, 0.15);
    fx.glow(up(tip, MID + 10.0), 42.0, hi, 0.7 * left);
}

/// The Bass Clarinet: its endpin plants, and a steel rod thrusts out of the plant.
fn endpin(fx: &mut Fx, w: &Way, steel: V3, dark: V3, age: f64) {
    if !(-0.2..0.7).contains(&age) {
        return;
    }
    // (beside the line when that goes away from the camera: it would stand before its target there)
    let foot = polar(w.me, w.ang, w.r + 14.0);
    let foot = (foot.0 + 40.0 * (-dmath::sin(w.ang)).max(0.0), foot.1);
    let down = ei(seg(age, -0.2, -0.07));
    let left = 1.0 - ei(seg(age, 0.45, 0.7));
    let h = 74.0 * (1.0 - down);
    let mut pin = Tool::new(Place::facing(up(foot, h), 0.0));
    pin.slab(&[(-4.0, 14.0), (4.0, 14.0), (0.0, -8.0)], steel)
        .rod((0.0, 14.0), (0.0, 72.0 * left + 8.0), 6.0, steel)
        .metal()
        .rod(
            (-11.0, 44.0 * left + 12.0),
            (11.0, 44.0 * left + 12.0),
            4.4,
            mix(dark, steel, 0.25),
        )
        .dot((0.0, 74.0 * left + 8.0), 7.5, mix(dark, steel, 0.25));
    fx.tool(pin);
    let planted = age + 0.07;
    if planted >= 0.0 {
        fx.scorch(foot, 42.0, left, 8);
        fx.chips(up(foot, 4.0), None, planted, 0.5, 10, 210.0, [120.0, 100.0, 130.0], 5);
        fx.glow(up(foot, 6.0), 34.0, WHITE, 0.7 * (1.0 - seg(planted, 0.0, 0.14)));
    }
    let out = out_and_back(age, 0.07, 0.14, 0.36);
    if age > -0.07 && out > 0.0 {
        let tip = w.r + 14.0 + (w.end() - w.r - 14.0) * out + w.follow(age, 58.0, 0.36);
        let mut rod = Tool::new(Place::along(w.on(tip, MID), w.ang));
        rod.rod((-(tip - w.r - 8.0), 0.0), (-10.0, 0.0), 6.5, steel)
            .metal()
            .slab(&[(-18.0, -13.0), (10.0, 0.0), (-18.0, 13.0)], mix(steel, WHITE, 0.3))
            .metal();
        fx.tool(rod);
        fx.streaks(w.on(tip - 20.0, MID), w.ang, 60.0 * out, 16.0, steel, 0.8 * out);
    }
}

/// The Bassoon: it comes on tiptoe, three little steps, and kicks.
fn tiptoe(fx: &mut Fx, w: &Way, wood: V3, hi: V3, age: f64) {
    let to = w.end() - 4.0;
    // the hops start behind it and go past its foot on the side one sees, then in between the two
    let near = if dmath::cos(w.ang) >= 0.0 { 0.5 } else { -0.5 };
    let side = w.ang + near * dmath::PI;
    let spot = |j: f64| {
        let along = polar(w.me, w.ang, lerp(-w.r, to, j / 3.0));
        polar(along, side, w.r * 1.35 * (1.0 - j / 3.0))
    };
    let ahead = |rise: f64| (dmath::cos(w.ang), dmath::sin(w.ang), rise);
    const STEP: f64 = 0.09;
    for i in 0..3 {
        let on = -0.36 + STEP * f64::from(i);
        let q = seg(age, on, on + STEP);
        if q > 0.0 && q < 1.0 {
            // toe down
            let at = up(spot(f64::from(i) + q), 14.0 + 38.0 * bump(q));
            fx.tool(shoe(Place::axis(at, ahead(0.5 - 1.3 * q)), 1.0, wood, hi));
        }
        // the print it leaves, and its little puff
        let landed = age - on - STEP;
        if landed >= 0.0 {
            let at = spot(f64::from(i) + 1.0);
            fx.puff(up(at, 6.0), 17.0, super::fx::DUST, seg(landed, 0.0, 0.34), i as u64);
            fx.pool(at, 22.0, hi, 1.4 * (1.0 - seg(landed, 0.0, 0.4)));
        }
    }
    if (-0.09..0.36).contains(&age) {
        // the kick: up off the boards, its toe at the ball as the strike lands, and drawn back
        let out = out_and_back(age, 0.09, 0.14, 0.36);
        let reach = w.end() - 32.0 + w.follow(age, 26.0, 0.36);
        let at = w.on(lerp(-0.2 * w.r, reach, out), lerp(16.0, MID, out));
        fx.tool(shoe(Place::axis(at, ahead(0.7 - 0.5 * out)), 0.5 + 1.2 * out, wood, hi));
    }
    if age >= 0.0 {
        fx.blast(w.on(to - 26.0, MID), w.ang, 74.0, 0.75, hi, seg(age, 0.0, 0.26), 2);
    }
}

/// The Bassoon's pointed shoe at `place`, its toe to the right of the page, `size` times its own.
fn shoe(place: Place, size: f64, wood: V3, hi: V3) -> Tool {
    let (place, d) = nearer_end(place, 22.0 * size);
    let mut shoe = Tool::new(place);
    let q = |pts: &[(f64, f64)]| -> Vec<(f64, f64)> { pts.iter().map(|p| (p.0 * size - d, p.1 * size)).collect() };
    shoe.slab(
        &q(&[
            (-17.0, 9.0),
            (-15.0, -6.0),
            (8.0, -7.0),
            (22.0, -1.0),
            (9.0, 3.0),
            (-3.0, 5.0),
            (-7.0, 12.0),
        ]),
        wood,
    )
    .slab(&q(&[(-18.0, 13.0), (-16.0, 7.0), (-5.0, 8.0), (-6.0, 14.0)]), hi);
    shoe
}

/// The Bari Sax: a wrecking ball swung on its chain from behind it, over its head and into the target.
fn wrecking_ball(fx: &mut Fx, w: &Way, iron: V3, shine: V3, age: f64) {
    if !(-0.35..0.42).contains(&age) {
        return;
    }
    let u = if age < 0.0 {
        ei(seg(age, -0.35, 0.0))
    } else {
        // (not back before its own fighter's instrument)
        1.0 - 0.28 * (1.0 - dmath::sin(w.ang).max(0.0)) * bump(seg(age, 0.0, 0.42))
    };
    const R: f64 = 27.0;
    let spot = |u: f64| w.on(lerp(-70.0, w.end() - R * 0.4, u), MID + 78.0 * bump(u));
    let ball = spot(u);
    let gone = ei(seg(age, 0.22, 0.42));
    if gone < 0.95 {
        let r = R * (1.0 - gone);
        // the chain, link by link, from the top of its swing
        let hook = w.on(w.r * 0.4, MID + 132.0);
        for i in 0..9 {
            let q = (f64::from(i) + 0.5) / 9.0;
            let at = |v: f64| {
                (
                    lerp(hook.0, ball.0, v),
                    lerp(hook.1, ball.1, v),
                    lerp(hook.2, ball.2 + r * 0.8, v) - 10.0 * bump(v),
                )
            };
            let (a, b) = (at(q - 0.05), at(q + 0.05));
            let mut link = Tool::new(Place::axis(at(q), (b.0 - a.0, b.1 - a.1, b.2 - a.2)));
            link.rod(
                (-7.0, 0.0),
                (7.0, 0.0),
                2.6 * (1.0 - gone),
                if i % 2 == 0 { shine } else { iron },
            );
            fx.tool(link);
        }
        let mut tool = Tool::new(Place::facing(ball, 0.0));
        tool.dot((0.0, 0.0), r, iron)
            .metal()
            .oval((-0.34 * r, 0.38 * r), 0.28 * r, 0.18 * r, mix(shine, WHITE, 0.7))
            .rod((-0.22 * r, r), (0.22 * r, r), 0.16 * r, shine);
        fx.tool(tool);
    }
    if age < 0.0 {
        let path: Vec<P3> = (0..7)
            .rev()
            .map(|i| spot((u - 0.045 * f64::from(i)).max(0.0)))
            .collect();
        fx.trail(&path, 40.0, shine, 0.4 * u);
    }
}

/// The Viola: a bow slash across the target; after counting three rests it comes twice, and bigger.
fn bow_slash(fx: &mut Fx, w: &Way, col: V3, hi: V3, rested: bool, age: f64) {
    // it cuts through where the two touch, and on into the target as it follows through
    // (low over a target farther from the camera, high over a nearer one: beside its instrument)
    let hub = w.on(
        w.len - 62.0 - 26.0 * (1.0 - eo(seg(age, 0.0, 0.2))),
        MID + 14.0 * dmath::sin(w.ang),
    );
    let slash = |fx: &mut Fx, from: f64, r: f64, sign: f64, c: V3| {
        let u = seg(age, from, from + 0.12);
        let left = 1.0 - seg(age, from + 0.13, from + 0.34);
        if u <= 0.0 || left <= 0.0 {
            return;
        }
        let (a0, a1) = (w.ang - 1.35 * sign, w.ang + (1.35 * 2.0 * eo(u) - 1.35) * sign);
        let tail = lerp(a0, a1, 0.75 * (1.0 - left));
        fx.blade(hub, r, tail, a1, 26.0 * (0.35 + 0.65 * left), c, 1.0);
        // the bow itself, at the slash's edge
        if u < 1.0 || left > 0.6 {
            let tip = polar((hub.0, hub.1), a1, r * 0.72);
            let mut bow = Tool::new(Place::along(up(tip, hub.2 + 4.0), a1));
            bow.rod((-44.0, 5.0), (38.0, 3.0), 2.6, mix(col, INK, 0.25))
                .rod((-40.0, -3.0), (36.0, -2.0), 1.4, [250.0, 244.0, 230.0])
                .slab(
                    &[(-46.0, 7.0), (-46.0, -5.0), (-34.0, -5.0), (-34.0, 7.0)],
                    [60.0, 34.0, 30.0],
                );
            fx.tool(bow);
        }
        fx.glow(up(polar((hub.0, hub.1), w.ang, r), hub.2), 50.0, c, 0.3 * left);
    };
    slash(fx, -0.1, 62.0, 1.0, col);
    if rested {
        slash(fx, 0.03, 84.0, -1.0, hi);
    }
}

/// The Contrabass: it walks on, a thump on the boards at each step, and its four strings, stretched between two pegs
/// before it, snap out at whom it strikes.
fn walking(fx: &mut Fx, w: &Way, steps: &[(f64, f64)], col: V3, hi: V3, age: f64) {
    for (i, &at) in steps.iter().enumerate() {
        let from = 0.07 * i as f64;
        fx.shock(at, 78.0, seg(age, from, from + 0.36), col);
        fx.dust(at, 48.0, seg(age, from, from + 0.45), 11 + i as u64);
    }
    // the strings: drawn back, let go at whom it strikes, ringing on
    let on = seg(age, -0.2, -0.1) * (1.0 - seg(age, 0.3, 0.44));
    if on > 0.0 {
        let place = Place::along(w.on(0.9 * w.r, MID), w.ang);
        let out = w.end() - 0.9 * w.r + 6.0;
        let bow = if age < 0.0 {
            lerp(-24.0 * eo(seg(age, -0.2, -0.06)), out, ei(seg(age, -0.06, 0.0)))
        } else {
            (out + w.follow(age, 30.0, 0.3)) * dmath::cos(age * 40.0) * (1.0 - seg(age, 0.02, 0.42))
        };
        let half = 47.0 * on;
        for i in 0..4 {
            let back = 6.5 * f64::from(i);
            let pts: Vec<(P3, f64)> = (0..=14)
                .map(|j| {
                    let q = f64::from(j) / 14.0;
                    let at = (bow * dmath::sin(q * dmath::PI) - back, half * (1.0 - 2.0 * q));
                    (place.point(at), 2.6 - 0.3 * f64::from(i))
                })
                .collect();
            fx.band(
                super::air::Band {
                    pts: pts.into(),
                    col: if i % 2 == 0 { hi } else { col },
                    core: 0.0,
                    ink: true,
                    a: on,
                },
                2,
            );
        }
        for end in [half, -half] {
            let mut bar = Tool::new(place);
            bar.rod((-27.0, end), (9.0, end), 5.5, mix(col, INK, 0.35))
                .dot((9.0, end), 7.0, mix(col, WHITE, 0.2))
                .metal();
            fx.tool(bar);
        }
    }
    fx.blast(w.on(w.r * 0.6, MID), w.ang, w.len, 0.5, col, seg(age, -0.04, 0.34), 3);
}

/// The Octobass: a piston punches out on its lever and draws back.
fn lever(fx: &mut Fx, w: &Way, wood: V3, pale: V3, age: f64) {
    let out = out_and_back(age, 0.12, 0.16, 0.42);
    if !(-0.12..0.42).contains(&age) || out <= 0.02 {
        return;
    }
    let brass = [226.0, 176.0, 76.0];
    let head = w.r + 6.0 + (w.end() - w.r - 10.0) * out + w.follow(age, 66.0, 0.42);
    let shaft = head - w.r + 6.0;
    let mut piston = Tool::new(Place::along(w.on(head, MID), w.ang));
    piston
        .rod((-shaft, 0.0), (-10.0, 0.0), 7.0, [186.0, 190.0, 206.0])
        .metal()
        .rod((-shaft, 0.0), (-shaft * 0.55, 0.0), 11.0, wood)
        .rod((-shaft * 0.55, -13.0), (-shaft * 0.55, 13.0), 4.0, brass)
        .metal()
        .slab(
            &[
                (-16.0, -22.0),
                (-2.0, -26.0),
                (6.0, -20.0),
                (6.0, 20.0),
                (-2.0, 26.0),
                (-16.0, 22.0),
            ],
            pale,
        )
        .slab(&[(-20.0, -15.0), (-14.0, -18.0), (-14.0, 18.0), (-20.0, 15.0)], brass)
        .metal();
    fx.tool(piston);
    if age < 0.08 {
        fx.streaks(w.on(head - 24.0, MID), w.ang, 80.0 * out, 26.0, pale, out);
    }
    // steam from its joints as it lands
    for i in 0..4u64 {
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let at = polar(
            polar(w.me, w.ang, w.r + 10.0 + 8.0 * i as f64),
            w.ang + dmath::PI / 2.0 * side,
            14.0 + 50.0 * seg(age, 0.0, 0.4),
        );
        fx.puff(up(at, MID), 17.0, [214.0, 210.0, 226.0], seg(age, 0.001, 0.4), i);
    }
}

/// The Bass Guitar: a plectrum flicked spinning at the target.
fn pick(fx: &mut Fx, w: &Way, col: V3, hi: V3, age: f64) {
    if !(-0.3..0.3).contains(&age) {
        return;
    }
    // it flies on past the blow, glancing up
    let far = |a: f64| lerp(w.r * 0.6, w.end() + 6.0, eo(seg(a, -0.3, 0.0))) - 90.0 * seg(a, 0.0, 0.3);
    let high = |a: f64| MID + 8.0 + 170.0 * seg(a, 0.0, 0.3) * (1.0 - 0.5 * seg(a, 0.0, 0.3));
    let path: Vec<P3> = (0..8)
        .rev()
        .map(|i| (age - 0.016 * f64::from(i)).max(-0.3))
        .map(|a| w.on(far(a), high(a)))
        .collect();
    fx.trail(&path, 30.0, col, 0.55);
    let size = 1.0 - seg(age, 0.18, 0.3);
    let mut tool = Tool::new(Place::facing(w.on(far(age), high(age)), age * 34.0));
    let shape = [
        (-17.0, 12.0),
        (-10.0, 18.0),
        (10.0, 18.0),
        (17.0, 12.0),
        (15.0, 2.0),
        (4.0, -19.0),
        (-4.0, -19.0),
        (-15.0, 2.0),
    ];
    let at = |k: f64| shape.map(|(x, y)| (x * k * size, y * k * size));
    tool.slab(&at(1.25), col).slab(&at(0.55), hi);
    fx.tool(tool);
}

/// The Snare Drum: two sticks, one after the other, come down on the target.
fn paradiddle(fx: &mut Fx, w: &Way, wood: V3, hi: V3, age: f64) {
    // (on the ball's upper rim as the camera sees it: its instrument stays clear)
    let top = (w.target.0, w.target.1 - 24.0, MID + 36.0);
    for (i, side) in [1.0, -1.0].into_iter().enumerate() {
        let lands = 0.09 * i as f64;
        let a = age - lands;
        if !(-0.2..0.24).contains(&a) {
            continue;
        }
        // down on it, and bouncing off
        let swing = if a < 0.0 {
            1.0 - ei(seg(a, -0.2, 0.0))
        } else {
            0.75 * eo(seg(a, 0.0, 0.24))
        };
        // the butt is held low at the ball's side; the bead swings
        let (long, held) = (96.0, 0.3);
        let hand = (long * dmath::cos(held) * side, long * dmath::sin(held));
        let tilt = 0.95 * swing - held;
        let (c, sn) = (dmath::cos(tilt), dmath::sin(tilt));
        let bead = (hand.0 - long * c * side, hand.1 + long * sn);
        let mut stick = Tool::new(Place::facing(top, 0.0));
        stick.taper(&[hand, bead], 5.0, 2.6, wood).oval(bead, 7.5, 6.0, hi);
        fx.tool(stick);
        if a >= 0.0 {
            fx.star((top.0 + 12.0 * side, top.1, top.2 + 4.0), 29.0, hi, a, 40 + i as u64);
        }
    }
    // the rim's rattle over its head
    let u = seg(age, 0.0, 0.3);
    if u > 0.0 && u < 1.0 {
        for side in [-1.0, 1.0] {
            let at = Place::facing(top, 0.0);
            for j in 0..3 {
                let (x, y) = (
                    (26.0 + 34.0 * u + 9.0 * f64::from(j)) * side,
                    16.0 + 14.0 * f64::from(j) - 20.0 * f64::from(j) * u,
                );
                fx.trail(
                    &[at.point((x, y)), at.point((x + 13.0 * side, y + 7.0))],
                    5.0,
                    hi,
                    1.0 - u,
                );
            }
        }
    }
}

/// The Bass Drum: it rolls in, flattening the boards behind it, swings its beater round onto its target, and booms.
fn steamroller(fx: &mut Fx, w: &Way, (from, to): ((f64, f64), (f64, f64)), col: V3, hi: V3, age: f64) {
    let rolled = dist(from, to);
    if rolled > 1.0 && (-0.2..0.9).contains(&age) {
        // the pressed track, still hot
        let left = 1.0 - seg(age, 0.3, 0.9);
        let now = along(from, to, eo(seg(age, -0.1, 0.25)));
        fx.lane(from, now, 80.0, col, 0.9 * left);
        for i in 0..7u32 {
            let q = f64::from(i) / 6.0;
            let u = seg(age, 0.18 * q - 0.05, 0.18 * q + 0.5);
            if u > 0.0 {
                let side = if i % 2 == 0 { 30.0 } else { -30.0 };
                let at = polar(along(from, to, q), angle(from, to) + dmath::PI / 2.0, side);
                fx.puff(up(at, 10.0 + 12.0 * u), 24.0, super::fx::DUST, u, u64::from(i));
            }
        }
    }
    if (-0.2..0.34).contains(&age) {
        // its beater swings round onto whom it strikes, and bounces off
        let turn = 2.1 * (1.0 - ei(seg(age, -0.2, 0.0))) + 0.8 * eo(seg(age, 0.05, 0.34));
        let k = eo(seg(age, -0.24, -0.1)) * (1.0 - ei(seg(age, 0.16, 0.34)));
        // (from the near side, where one sees it)
        let side = if dmath::cos(w.ang) >= 0.0 { 1.0 } else { -1.0 };
        let stick = Place::along(w.on(w.end() - 62.0, MID), w.ang + side * turn);
        let (place, d) = nearer_end(stick, 52.0 * k);
        let q = |x: f64, y: f64| (x * k - d, y * k);
        let mut beater = Tool::new(place);
        beater
            .rod(q(-6.0, 0.0), q(50.0, 0.0), 4.5 * k, mix(col, INK, 0.2))
            .dot(q(52.0, 0.0), 19.0 * k, mix(hi, WHITE, 0.4))
            .slab(&[q(32.0, 7.0), q(38.0, 9.0), q(38.0, -9.0), q(32.0, -7.0)], col);
        fx.tool(beater);
    }
    // the boom: great waves out of its drumhead
    let gone = seg(age, 0.0, 0.42);
    if age >= 0.0 && gone < 1.0 {
        for j in 0..3 {
            let from = 0.055 * f64::from(j) - 0.008;
            let u = seg(age, from, from + 0.32);
            if u > 0.0 && u < 1.0 {
                fx.arc3(
                    w.on(0.0, MID),
                    w.r + 12.0 + 150.0 * eo(u),
                    w.ang - 1.05,
                    w.ang + 1.05,
                    17.0 * (1.0 - u) + 2.0,
                    if j == 1 { hi } else { col },
                    (1.8 * (1.0 - u)).min(1.0),
                );
            }
        }
        fx.shock(w.target, 200.0, seg(age, 0.0, 0.42), col);
        fx.chips(up(w.target, 6.0), None, age, 0.7, 10, 240.0, [120.0, 104.0, 140.0], 17);
    }
}

/// Pierce: everyone in the line goes, up to its reach.
pub(super) fn pierce(fx: &mut Flat, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
    let me = scene.at(s.from);
    let d = main_dir(p, s);
    let ang = scene.ang(d);
    let reach = p.reach_hint;
    let far = s
        .hits
        .iter()
        .map(|h| dist(me, scene.at(h.at)) + 12.0 * fx.k)
        .fold(reach * scene.geo.cw * 0.9, f64::max);
    let r0 = scene.geo.ball_r();
    let (col, hi) = (look.col, look.hi);
    match look.motif {
        Motif::Flame => {
            if (-0.14..0.5).contains(&age) {
                let l = far * eo(seg(age, -0.14, 0.04));
                let fade = 1.0 - seg(age, 0.25, 0.5);
                let blobs: Vec<((f64, f64), f64)> = (0..10)
                    .map(|i| {
                        let q = f64::from(i + 1) / 10.0;
                        let wig = dmath::sin(t * 34.0 + f64::from(i) * 2.1) * 3.0 * q * fx.k;
                        let at = polar(polar(me, ang, r0 + l * q), ang + dmath::PI / 2.0, wig);
                        (
                            at,
                            (5.0 + 15.0 * q) * (0.85 + 0.2 * dmath::sin(t * 30.0 + f64::from(i) * 2.0)),
                        )
                    })
                    .collect();
                for &(at, r) in &blobs {
                    fx.dot(at, r + 2.5, INK, fade);
                }
                for &(at, r) in &blobs {
                    fx.dot(at, r, col, fade);
                }
                for &(at, r) in &blobs {
                    fx.dot((at.0, at.1 - r * 0.12 * fx.k), r * 0.64, hi, fade);
                }
            }
        }
        Motif::Lance => {
            let out = if age < 0.0 {
                eo(seg(age, -0.14, 0.0))
            } else {
                1.0 - ei(seg(age, 0.1, 0.42))
            };
            if out > 0.0 && (-0.14..0.42).contains(&age) {
                let a0 = polar(me, ang, r0);
                let tip = polar(me, ang, r0 + (far - r0) * out);
                fx.line(a0, tip, 6.0, col, 1.0);
                fx.thin((a0.0, a0.1 - 1.5 * fx.k), (tip.0, tip.1 - 1.5 * fx.k), 1.6, hi, 1.0);
                fx.disc(tip, 5.0, col, 1.0);
            }
        }
        Motif::Foghorn => {
            // fog rolling down the row, rings in it
            if (-0.2..0.6).contains(&age) {
                let u = eo(seg(age, -0.2, 0.15));
                let fade = 1.0 - seg(age, 0.3, 0.6);
                for i in 0..7 {
                    let q = f64::from(i) / 6.0 * u;
                    let at = polar(me, ang, r0 + (far - r0) * q);
                    let r = (6.0 + 8.0 * q) * (1.0 + 0.1 * dmath::sin(t * 12.0 + f64::from(i)));
                    fx.dot(at, r, col, 0.45 * fade);
                    fx.dot(at, r * 0.5, hi, 0.4 * fade);
                }
                fx.cone(polar(me, ang, r0), ang, far, 0.3, hi, seg(age, -0.1, 0.45), 4);
            }
        }
        _ => {
            // the rake: six strings sweep the squares in front
            if (-0.15..0.35).contains(&age) {
                let u = eo(seg(age, -0.15, 0.1));
                let fade = 1.0 - seg(age, 0.15, 0.35);
                let n = polar((0.0, 0.0), ang + dmath::PI / 2.0, 1.0);
                for i in 0..6 {
                    let off = (f64::from(i) - 2.5) * 3.2 * fx.k;
                    let base = (me.0 + n.0 * off, me.1 + n.1 * off);
                    let tip = polar(base, ang, r0 + (far - r0) * u);
                    fx.thin(polar(base, ang, r0), tip, 1.5, if i % 2 == 0 { col } else { hi }, fade);
                }
                if age > 0.0 {
                    fx.note(polar(me, ang, far * 0.6), 9.0, col, fade);
                }
            }
        }
    }
}

/// Fan: three lines at once, straight ahead and the two diagonals.
pub(super) fn fan(fx: &mut Flat, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
    let me = scene.at(s.from);
    let main = fan_main(p, s);
    let dirs = [main.ccw(), main, main.cw()];
    let reach = p.reach_hint;
    let (col, hi) = (look.col, look.hi);
    if look.motif == Motif::BowBlade {
        // one sweep of the bow over the three squares in front
        fx.crescent(
            me,
            scene.ang(main),
            scene.geo.cw * 1.1 / fx.k,
            col,
            seg(age, -0.14, 0.32),
            2.4,
        );
        return;
    }
    for d in dirs {
        let a2 = scene.ang(d);
        let len = s
            .hits
            .iter()
            .find(|h| h.dir == Some(d))
            .map_or(reach * scene.geo.cw * 0.8, |h| dist(me, scene.at(h.at)));
        match look.motif {
            Motif::Wings => {
                fx.cone(polar(me, a2, 14.0), a2, len + 16.0, 0.26, col, seg(age, -0.04, 0.42), 3);
                let u = seg(age, -0.3, 0.1);
                if u > 0.0 && u < 1.0 {
                    for j in 0..2 {
                        let q = (u - f64::from(j) * 0.2).clamp(0.0, 1.0);
                        let at = polar(me, a2, len * q);
                        fx.pen.ellipse(
                            (at.0, at.1 + dmath::sin(t * 20.0 + f64::from(j)) * 3.0),
                            7.0 * fx.k,
                            3.0 * fx.k,
                            hi,
                            1.0 - q,
                        );
                    }
                }
            }
            Motif::Triad => {
                fx.cone(polar(me, a2, 14.0), a2, len + 16.0, 0.2, col, seg(age, -0.04, 0.4), 3);
                let u = seg(age, -0.36, 0.0);
                if u > 0.0 && u < 1.0 {
                    let at = polar(me, a2, len * u);
                    fx.note((at.0, at.1 + 4.0 * fx.k), 11.0, col, 1.0);
                }
            }
            _ => {
                // a hornet down each line, buzzing
                if (-0.35..0.15).contains(&age) {
                    let u = eo(seg(age, -0.35, 0.0));
                    let mut at = polar(me, a2, len * u);
                    at.1 += dmath::sin(t * 70.0 + a2 * 3.0) * 2.5 * fx.k;
                    let a = 1.0 - seg(age, 0.0, 0.15);
                    fx.pen.ellipse(at, 6.0 * fx.k, 3.6 * fx.k, INK, a);
                    fx.pen.ellipse(at, 5.0 * fx.k, 2.6 * fx.k, col, a);
                    fx.thin((at.0, at.1 - 2.5 * fx.k), (at.0, at.1 + 2.5 * fx.k), 1.4, hi, a);
                    fx.pen
                        .ellipse((at.0, at.1 - 4.0 * fx.k), 3.0 * fx.k, 2.0 * fx.k, WHITE, 0.7 * a);
                }
            }
        }
    }
}

/// Chain: jumps along a touching row; the last one flies.
pub(super) fn chain(fx: &mut Flat, scene: &Scene, s: &Strike, look: Look, age: f64, t: f64) {
    let mut squares = vec![s.from];
    squares.extend(links(s));
    let pts: Vec<(f64, f64)> = squares.iter().map(|&q| scene.at(q)).collect();
    let (col, hi) = (look.col, look.hi);
    match look.motif {
        Motif::Lightning => {
            if (-0.06..0.42).contains(&age) {
                let fl = (0.65 + 0.35 * dmath::sin(t * 70.0)) * (1.0 - seg(age, 0.22, 0.42));
                for (i, w) in pts.windows(2).enumerate() {
                    let jag: Vec<(f64, f64)> = (0..=6)
                        .map(|j| {
                            let q = f64::from(j) / 6.0;
                            let jit = if j % 6 != 0 {
                                (crate::bold::px::rnd(i as u64 * 31 + (t * 30.0) as u64, j as u64) - 0.5) * 18.0 * fx.k
                            } else {
                                0.0
                            };
                            (lerp(w[0].0, w[1].0, q) + jit * 0.5, lerp(w[0].1, w[1].1, q) + jit)
                        })
                        .collect();
                    fx.path(&jag, 4.5, col, fl);
                    for pair in jag.windows(2) {
                        fx.thin(pair[0], pair[1], 1.6, hi, fl);
                    }
                }
                for &q in &pts[1..] {
                    fx.glow(q, 28.0, col, 0.75 * fl);
                }
            }
        }
        Motif::Cables => {
            // a patch cable plugs from one to the next, sagging
            if (-0.3..0.45).contains(&age) {
                let fade = 1.0 - seg(age, 0.25, 0.45);
                let u = seg(age, -0.3, 0.0);
                let n = (pts.len() - 1) as f64;
                for (i, w) in pts.windows(2).enumerate() {
                    let q = (u * n - i as f64).clamp(0.0, 1.0);
                    if q <= 0.0 {
                        continue;
                    }
                    let sag: Vec<(f64, f64)> = (0..=8)
                        .map(|j| {
                            let v = f64::from(j) / 8.0 * q;
                            let p = along(w[0], w[1], v);
                            (p.0, p.1 + 10.0 * fx.k * bump(v))
                        })
                        .collect();
                    let c = if i % 2 == 0 { col } else { hi };
                    fx.path(&sag, 2.5, c, fade);
                    fx.disc(*sag.last().unwrap_or(&w[0]), 3.0, c, fade);
                }
            }
        }
        _ => {
            // the A passed along like an orchestra tuning: a ring hops from one to the next
            if (-0.4..0.3).contains(&age) {
                let u = seg(age, -0.4, 0.0);
                let (at, _) = along_path(&pts, u);
                let fade = 1.0 - seg(age, 0.1, 0.3);
                fx.ring(at, 10.0 + 3.0 * dmath::sin(t * 40.0), 2.5, col, fade);
                fx.note((at.0, at.1 - 16.0 * fx.k), 10.0, hi, fade);
                for (i, (&q, sq)) in pts.iter().zip(&squares).enumerate().skip(1) {
                    let passed = u * (pts.len() - 1) as f64 - (i - 1) as f64;
                    // round the fighter on that square, in its ring colour
                    let ring = s.hits.iter().find(|h| h.at == *sq).map_or(col, |h| scene.ring(h.who));
                    if passed > 1.0 {
                        fx.ring(q, ring_reach() + 2.5, 2.0, ring, 0.6 * fade);
                    }
                }
            }
        }
    }
}

/// Hook: pulls the first one in a line toward it.
pub(super) fn hook(fx: &mut Flat, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
    let me = scene.at(s.from);
    let (target, who) = match s.hits.first() {
        Some(h) => (scene.at(h.at), Some(h.who)),
        None => (scene.ahead(s.from, p.facing, 2.0), None),
    };
    if !(-0.32..0.55).contains(&age) {
        return;
    }
    // it reaches out, catches, and comes back with them
    let b = match who {
        Some(w) if age > 0.0 => scene.ball(w, t, target),
        _ => target,
    };
    let reach = if age < 0.0 { 1.0 + age / 0.32 } else { 1.0 };
    let end = along(me, b, reach);
    let fade = 1.0 - seg(age, 0.35, 0.55);
    let (col, hi) = (look.col, look.hi);
    let an = angle(me, end);
    match look.motif {
        Motif::Serpent => {
            let pts: Vec<(f64, f64)> = (0..=12)
                .map(|j| {
                    let q = f64::from(j) / 12.0;
                    let p = along(me, end, q);
                    (p.0, p.1 + dmath::sin(q * 14.0 + t * 24.0) * 3.5 * (1.0 - q) * fx.k)
                })
                .collect();
            fx.path(&pts, 4.0, col, fade);
            fx.disc(end, 4.5, col, fade);
            fx.dot(polar(end, an - 0.6, 2.5 * fx.k), 1.2, hi, fade);
        }
        Motif::UBend => {
            fx.line(me, end, 6.0, col, fade);
            fx.arc(polar(end, an, 5.0 * fx.k), 7.0, 5.0, an - 1.7, an + 1.9, hi, fade);
        }
        _ => {
            // the bellows: folds from it to them, and the suck drawn in
            let n = 8;
            let nrm = an + dmath::PI / 2.0;
            let pts: Vec<(f64, f64)> = (0..=n)
                .map(|j| {
                    let q = f64::from(j) / f64::from(n);
                    let side = if j % 2 == 0 { 1.0 } else { -1.0 };
                    polar(along(me, end, q), nrm, side * 6.0 * fx.k)
                })
                .collect();
            fx.path(&pts, 2.5, col, fade);
            for i in 0..3 {
                let q = 1.0 - ((t * 3.0 + f64::from(i) / 3.0) % 1.0);
                let at = along(me, end, q);
                fx.arc(at, 8.0, 1.8, an + dmath::PI - 0.9, an + dmath::PI + 0.9, hi, fade * 0.8);
            }
        }
    }
}

/// Slick: the Ukulele's wave runs over the squares it wets.
pub(super) fn surf(fx: &mut Flat, scene: &Scene, s: &Strike, look: Look, age: f64) {
    let me = scene.at(s.from);
    let k = fx.k;
    if let Some(&last) = s.wet.last()
        && (-0.5..0.25).contains(&age)
    {
        let (lx, ly) = scene.geo.tc(f64::from(last.c), f64::from(last.r));
        let u = seg(age, -0.5, 0.05);
        let at = along((me.0, me.1 + 6.0 * k), (lx, ly - 2.0 * k), u);
        let a = 1.0 - seg(age, 0.05, 0.25);
        let flip = if lx < me.0 - 1.0 { -1.0 } else { 1.0 };
        let shape = [
            (-36.0, 13.0),
            (-10.0, 13.0),
            (7.0, 5.0),
            (11.0, -9.0),
            (4.0, -20.0),
            (-7.0, -15.0),
            (-2.0, -6.0),
            (-13.0, 0.0),
            (-36.0, 4.0),
        ];
        let pts: Vec<(f64, f64)> = shape
            .iter()
            .map(|&(x, y)| (at.0 + x * flip * k * 0.8, at.1 + y * k * 0.8))
            .collect();
        fx.poly(&pts, look.col, a);
        fx.path(
            &[
                (at.0 - 27.0 * flip * k * 0.8, at.1 + 6.0 * k * 0.8),
                (at.0 - 12.0 * flip * k * 0.8, at.1 + k * 0.8),
                (at.0 - 4.0 * flip * k * 0.8, at.1 - 7.0 * k * 0.8),
            ],
            1.0,
            look.hi,
            a,
        );
    }
    // a splash on each square as the wave crosses it
    let n = s.wet.len().max(1) as f64;
    for (i, q) in s.wet.iter().enumerate() {
        let (cx, cy) = scene.geo.tc(f64::from(q.c), f64::from(q.r));
        let at_t = -0.5 + 0.55 * (i as f64 + 1.0) / n;
        fx.chips(
            (cx, cy),
            age - at_t,
            0.4,
            6,
            (q.c as u64) * 7 + q.r as u64,
            50.0,
            look.col,
        );
    }
}
