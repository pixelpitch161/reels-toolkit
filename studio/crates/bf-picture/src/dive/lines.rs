//! The strikes along a line: shove (redrawn in full: the model for the rest), pierce, fan, chain, hook and surf. How a
//! strike is written: [`super::fx`].

use bf_core::dmath;
use bf_stagedive::stage::{Dir, Sq};

use super::air::P3;
use super::fx::{
    Fx, MID, Place, Tool, WHITE, along, along_path, angle, behind, bump, dist, ei, eo, lerp, polar, seg, up,
};
use super::pen::{INK, mix};
use super::powers::{Hit, Look, Motif, Play, Scene, Strike, fan_main, links, main_dir};
use crate::bold::px::rnd;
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
    // (away from the camera it passes lower, under the face of whoever it strikes)
    let near = if dmath::sin(w.ang) < -0.8 { 48.0 } else { 62.0 };
    slash(fx, -0.1, near, 1.0, col);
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
    // (straight toward the camera or away from it the balls would hide it: it punches past the mover's shoulder)
    let at = w.on(head, MID);
    let (place, shaft) = if dmath::sin(w.ang).abs() > 0.8 {
        let at = (at.0 + 22.0, at.1, at.2 + 14.0);
        let from = (w.me.0 + 112.0, w.me.1 + 10.0, MID + 60.0);
        let way = (at.0 - from.0, at.1 - from.1, at.2 - from.2);
        let long = (way.0 * way.0 + way.1 * way.1 + way.2 * way.2).sqrt();
        (Place::axis(at, way), long)
    } else {
        (Place::along(at, w.ang), shaft)
    };
    let mut piston = Tool::new(place);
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

// ---- what the strikes below share

/// How far a strike's line runs from `s` along `d` over floor units: `n` squares, or less where the stage ends.
fn run(scene: &Scene, s: Sq, d: Dir, n: f64) -> f64 {
    dist(scene.at(s), scene.ahead(s, d, n.min(to_edge(s, d, scene.geo.n))))
}

/// The front of a ball its own instrument is seen on, as far as a thing at `at` standing `h` tall before it would hide it:
/// how tall it may stand there.
pub(super) fn room(fx: &Fx, at: (f64, f64), h: f64) -> f64 {
    fx.clear.iter().fold(h, |h, &((x, y), r)| {
        let (dx, dy) = ((at.0 - x).abs(), at.1 - y);
        if dx < r + 14.0 && dy > 2.0 {
            h.min((dy + 4.0).max(0.0) * std::f64::consts::FRAC_1_SQRT_2)
        } else {
            h
        }
    })
}

/// Whether something small at `at` would stand over the middle of a ball on the screen.
fn over_ball(fx: &Fx, at: P3) -> bool {
    let down = |p: P3| (p.1 - p.2) * std::f64::consts::FRAC_1_SQRT_2;
    fx.clear
        .iter()
        .any(|&(c, r)| dist((at.0, down(at)), (c.0, down(up(c, MID)))) < r + 6.0)
}

/// A bell of `brass` at `place` opening to its page's right, `k` times its size, with a dark mouth.
fn bell(place: Place, k: f64, brass: V3, inside: V3) -> Tool {
    let mut bell = Tool::new(place);
    bell.rod((-26.0 * k, 0.0), (-4.0 * k, 0.0), 6.0 * k, brass)
        .metal()
        .taper(
            &[(-6.0 * k, 0.0), (12.0 * k, 0.0), (22.0 * k, 0.0)],
            6.5 * k,
            21.0 * k,
            brass,
        )
        .metal()
        .oval((23.0 * k, 0.0), 8.0 * k, 29.0 * k, brass)
        .metal()
        .oval((25.0 * k, 0.0), 5.0 * k, 22.0 * k, inside);
    bell
}

/// Pierce: everyone in the line goes, up to its reach.
pub(super) fn pierce(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
    let me = scene.at(s.from);
    let d = main_dir(p, s);
    let far = s
        .hits
        .iter()
        .map(|h| dist(me, scene.at(h.at)) + 70.0)
        .fold(run(scene, s.from, d, p.reach_hint), f64::max);
    let line = Line {
        me,
        ang: scene.ang(d),
        far,
        first: s.hits.iter().map(|h| dist(me, scene.at(h.at))).fold(far, f64::min),
        r: scene.geo.ball_r(),
    };
    let (col, hi) = (look.col, look.hi);
    match look.motif {
        Motif::Flame => flame(fx, &line, col, hi, age, t),
        Motif::Lance => lance(fx, &line, col, hi, age),
        Motif::Foghorn => foghorn(fx, &line, col, hi, age),
        _ => rake(fx, &line, col, hi, age),
    }
}

/// The line of a strike that goes through everyone on it.
struct Line {
    /// The floor point under the mover.
    me: (f64, f64),
    /// The way it goes over the floor.
    ang: f64,
    /// How far it reaches.
    far: f64,
    /// How far off the first one on it stands.
    first: f64,
    /// A ball's radius.
    r: f64,
}

impl Line {
    /// The floor point `d` along it and `side` across it.
    fn spot(&self, d: f64, side: f64) -> (f64, f64) {
        polar(polar(self.me, self.ang, d), self.ang + dmath::PI / 2.0, side)
    }

    /// The point `d` along it and `side` across it, `h` high.
    fn on(&self, d: f64, side: f64, h: f64) -> P3 {
        up(self.spot(d, side), h)
    }

    /// The parts of it from `d0` to `d1` that run outside the balls: a thing through them all is seen only there.
    fn spans(&self, fx: &Fx, d0: f64, d1: f64) -> Vec<(f64, f64)> {
        let (c, s) = (dmath::cos(self.ang), dmath::sin(self.ang));
        let mut inside: Vec<(f64, f64)> = fx
            .clear
            .iter()
            .filter_map(|&((x, y), r)| {
                let (dx, dy) = (x - self.me.0, y - self.me.1);
                let (d, off) = (dx * c + dy * s, (dy * c - dx * s).abs());
                (off < 0.7 * r && d > 1.0).then_some((d - 0.86 * r, d + 0.86 * r))
            })
            .collect();
        inside.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut out, mut from) = (Vec::new(), d0);
        for (a, b) in inside {
            if a.min(d1) > from {
                out.push((from, a.min(d1)));
            }
            from = from.max(b);
        }
        if d1 > from {
            out.push((from, d1));
        }
        out
    }
}

/// A clump of fire on the boards at `at`, `w` wide and `h` high, its tongues blown `lean` over (of their height): red
/// tips, an orange body and a white-yellow heart, licking with `t`.
#[allow(clippy::too_many_arguments)]
pub(super) fn fire(fx: &mut Fx, at: P3, w: f64, h: f64, lean: f64, (red, gold): (V3, V3), t: f64, seed: u64) {
    if h < 9.0 {
        return;
    }
    let mut tool = Tool::new(Place::facing(at, 0.0));
    let layers = [
        (1.0, mix(red, [200.0, 20.0, 20.0], 0.55)),
        (0.80, red),
        (0.60, mix(red, gold, 0.75)),
        (0.36, mix(gold, WHITE, 0.72)),
    ];
    for (k, col) in layers {
        for i in 0..4u64 {
            // the tall one in the middle, a short one either side and one torn loose
            let (x, wide, tall) = [
                (0.0, 0.34, 1.0),
                (-0.30, 0.24, 0.62),
                (0.31, 0.25, 0.70),
                (0.08, 0.40, 0.45),
            ][i as usize];
            let lick = dmath::sin(t * 23.0 + rnd(seed, i) * 6.3);
            let tall = h * tall * (0.88 + 0.16 * lick) * k;
            let (x, half) = (x * w * (0.4 + 0.6 * k), wide * w * (0.35 + 0.65 * k));
            let tip = x + lean * tall + 0.10 * h * dmath::sin(t * 17.0 + rnd(seed, 9 + i) * 6.3);
            let at = |side: f64, up: f64, bend: f64| (x + side * half + (tip - x) * bend, up * tall);
            tool.slab(
                &[
                    at(-0.5, -0.05 - 0.09 * k, 0.0),
                    at(-1.0, 0.12, 0.0),
                    at(-0.95, 0.32, 0.1),
                    at(-0.42, 0.62, 0.35),
                    (tip, tall),
                    at(0.34, 0.66, 0.5),
                    at(0.72, 0.42, 0.2),
                    at(1.0, 0.18, 0.03),
                    at(0.5, -0.05 - 0.09 * k, 0.0),
                ],
                col,
            )
            .flat();
        }
    }
    fx.tool(tool);
}

/// The French Horn: fire out of its bell, rolling down the line over everyone on it and leaving the boards smoking.
fn flame(fx: &mut Fx, l: &Line, red: V3, gold: V3, age: f64, t: f64) {
    if !(-0.14..1.0).contains(&age) {
        return;
    }
    let out = eo(seg(age, -0.14, -0.04)) * (1.0 - ei(seg(age, 0.36, 0.5)));
    if out > 0.0 {
        let shake = 1.5 * dmath::sin(t * 90.0);
        fx.tool(bell(
            Place::along(l.on(l.r + 2.0 * out, shake, MID + 2.0), l.ang),
            0.95 * out,
            [206.0, 142.0, 44.0],
            mix(red, INK, 0.55),
        ));
    }
    let c = dmath::cos(l.ang);
    let n = ((l.far - l.r) / 34.0).ceil().max(2.0);
    let front = l.r + (l.far - l.r) * eo(seg(age, -0.13, 0.12));
    for i in 0..=n as u32 {
        let q = f64::from(i) / n;
        let d = lerp(l.r + 16.0, l.far, q);
        // it burns from when the front comes until it goes out, the near end first
        let there = seg(front - d, -14.0, 22.0);
        let gone = seg(age, 0.20 + 0.16 * q, 0.46 + 0.16 * q);
        let on = there * (1.0 - gone);
        let foot = l.on(d, if i % 2 == 0 { 9.0 } else { -9.0 }, 0.0);
        // (behind whoever stands in it: the fire goes round them)
        let foot = (foot.0, foot.1 - 14.0, 2.0);
        if on > 0.0 {
            let grown = 0.72 + 0.40 * bump(0.25 + 0.6 * q);
            let h = room(fx, (foot.0, foot.1), 92.0 * grown * on);
            fire(
                fx,
                foot,
                74.0 * grown * (0.4 + 0.6 * on),
                h,
                0.55 * c,
                (red, gold),
                t,
                40 + u64::from(i),
            );
            fx.pool(l.spot(d, 0.0), 66.0, red, 0.75 * on);
            if i % 2 == 0 {
                fx.glow((foot.0, foot.1, 0.5 * h), 58.0, mix(red, gold, 0.4), 0.42 * on);
            }
        }
        // the track it burns, glowing at first; smoke over it
        let since = age - 0.10 - 0.1 * q;
        if since > 0.0 {
            let left = 1.0 - seg(since, 0.35, 0.8);
            let at = l.spot(d, 0.0);
            fx.scorch(at, 40.0, 0.8 * left, 60 + u64::from(i));
            fx.pool(at, 30.0, red, 0.5 * (1.0 - seg(since, 0.1, 0.6)));
            if i % 2 == 1 {
                let u = seg(since, 0.02, 0.62);
                let smoke = (at.0 + 30.0 * c * u, at.1 - 16.0, 74.0 + 46.0 * u);
                if over_ball(fx, smoke) {
                    continue;
                }
                fx.puff(smoke, 27.0, [70.0, 58.0, 74.0], u, u64::from(i));
            }
        }
    }
    let mid = l.on(l.far * 0.5, 0.0, 60.0);
    fx.flash(mid, mix(red, gold, 0.35), 2.0, l.far * 0.6, age);
    fx.embers(l.on(l.far * 0.4, 0.0, 50.0), l.ang, age, 0.8, 26, 330.0, gold, 71);
}

/// The Trombone: its slide shoots out through everyone in the line, crook first, and snaps back rattling.
fn lance(fx: &mut Fx, l: &Line, brass: V3, hi: V3, age: f64) {
    if !(-0.14..0.5).contains(&age) {
        return;
    }
    let out = if age < 0.0 {
        ei(seg(age, -0.14, 0.0)).max(0.12)
    } else {
        // (back in three jerks)
        let u = seg(age, 0.14, 0.42);
        1.0 - (ei(u) + 0.06 * dmath::sin(u * 26.0) * (1.0 - u))
    };
    let tip = lerp(l.r + 10.0, l.far - 6.0, out);
    let rattle = 3.0 * dmath::sin(age * 120.0) * bump(seg(age, 0.02, 0.5));
    let silver = [214.0, 220.0, 236.0];
    let shade = mix(brass, [150.0, 84.0, 20.0], 0.4);
    // the inner tubes come out of the ball, the outer slide runs over them
    let sleeve = lerp(l.r, tip, 0.34);
    for (a, b) in l.spans(fx, 0.8 * l.r, tip) {
        let mid = (a + b) / 2.0;
        let mut tool = Tool::new(Place::along(l.on(mid, rattle, MID), l.ang));
        let x = |d: f64| d - mid;
        for y in [-12.0, 12.0] {
            if a < sleeve {
                tool.rod((x(a), y), (x(sleeve.min(b)), y), 3.6, silver).metal();
            }
            if b > sleeve {
                tool.rod((x(a.max(sleeve)), y), (x(b), y), 6.0, brass).metal();
            }
        }
        for (d, c) in [(sleeve + 5.0, hi), (sleeve + 34.0, shade), (tip - 30.0, shade)] {
            if d > a + 3.0 && d < b - 3.0 {
                tool.rod((x(d), -14.0), (x(d), 14.0), 4.0, c);
            }
        }
        if b >= tip - 1e-6 {
            // the crook that strikes
            let bow: Vec<(f64, f64)> = (0..=8)
                .map(|i| {
                    let a = dmath::PI * (f64::from(i) / 8.0 - 0.5);
                    (x(b) - 1.0 + 15.0 * dmath::cos(a), 12.0 * dmath::sin(a))
                })
                .collect();
            tool.taper(&bow, 7.0, 7.0, brass)
                .metal()
                .rod((x(b) + 15.0, 0.0), (x(b) + 22.0, 0.0), 5.0, hi);
        }
        fx.tool(tool);
    }
    let at = l.on(tip, 0.0, MID);
    if age < 0.10 {
        fx.streaks(l.on(tip - 14.0, 0.0, MID), l.ang, (tip - l.r).min(170.0), 24.0, hi, out);
    }
    fx.lane(l.me, (at.0, at.1), 44.0, brass, 0.8 * (1.0 - seg(age, 0.05, 0.35)));
    fx.star(l.on(l.far + 8.0, 0.0, MID), 34.0, brass, age, 61);
    fx.glow(at, 44.0, hi, 0.5 * (1.0 - seg(age, 0.0, 0.2)));
    fx.flash(at, brass, 1.4, 90.0, age);
    fx.sparks(at, hi, 10, age, 62);
    if age > 0.38 {
        // home with a clack
        fx.ring3(
            l.on(l.r + 4.0, 0.0, MID),
            10.0 + 160.0 * (age - 0.38),
            6.0,
            hi,
            1.0 - seg(age, 0.4, 0.5),
        );
    }
}

/// A bank of fog at `at`, `w` wide and `h` high: a solid cartoon cloud, lit from above.
fn fog(fx: &mut Fx, at: P3, w: f64, h: f64, cols: (V3, V3), t: f64, seed: u64) {
    if h < 10.0 {
        return;
    }
    let mut cloud = Tool::new(Place::facing(at, 0.0));
    let lump = |i: u64, k: f64| {
        let q = i as f64 / 5.0;
        let x = (q - 0.5) * w * 0.8;
        let roll = 0.08 * dmath::sin(t * 9.0 + i as f64 * 1.9 + seed as f64);
        let r = h * (0.26 + 0.20 * bump(0.12 + 0.76 * q) + 0.08 * rnd(seed, i) + roll) * k;
        ((x, h * (0.26 + 0.26 * bump(q) * rnd(seed, 20 + i))), r)
    };
    for (k, up, col) in [
        (1.0, 0.0, mix(cols.0, INK, 0.12)),
        (0.80, 0.12, cols.0),
        (0.52, 0.26, cols.1),
    ] {
        for i in 0..6 {
            let ((x, y), r) = lump(i, k);
            cloud.dot((x, y + up * h), r, col).flat();
        }
    }
    fx.tool(cloud);
}

/// The Contrabass Clarinet: a foghorn: one low blast, great waves of sound rolling a bank of fog before them down the
/// whole row.
fn foghorn(fx: &mut Fx, l: &Line, col: V3, hi: V3, age: f64) {
    if !(-0.2..0.95).contains(&age) {
        return;
    }
    let out = eo(seg(age, -0.2, -0.05)) * (1.0 - ei(seg(age, 0.5, 0.66)));
    if out > 0.0 {
        let hum = 1.0 + 0.05 * dmath::sin(age * 110.0) * seg(age, -0.04, 0.0);
        let mut horn = bell(
            Place::along(l.on(l.r - 10.0 + 4.0 * out, 0.0, MID + 2.0), l.ang),
            0.88 * out * hum,
            [204.0, 58.0, 52.0],
            [52.0, 26.0, 40.0],
        );
        horn.slab(
            &[(-14.0, -9.0), (-6.0, -9.0), (-6.0, 9.0), (-14.0, 9.0)].map(|(x, y): (f64, f64)| (x * out, y * out)),
            [240.0, 236.0, 226.0],
        );
        fx.tool(horn);
    }
    // the bank: at the first one as the blast lands, then on down the row
    let front = if age < 0.0 {
        lerp(l.r, l.first + 34.0, eo(seg(age, -0.12, 0.0)))
    } else {
        lerp(
            l.first + 34.0,
            l.far,
            1.0 - (1.0 - seg(age, 0.0, 0.62)) * (1.0 - seg(age, 0.0, 0.62)),
        )
    };
    let left = 1.0 - seg(age, 0.55, 0.9);
    // the waves behind it, thick and slow
    for j in 0..4 {
        let d = front - 26.0 - 48.0 * f64::from(j);
        if d > l.r + 6.0 && left > 0.0 {
            let r = 58.0 + 0.10 * d;
            let c = l.on(d - r, 0.0, MID * 0.7);
            let w = (17.0 - 2.5 * f64::from(j)) * (0.35 + 0.65 * left);
            fx.arc3(
                c,
                r,
                l.ang - 0.95,
                l.ang + 0.95,
                w,
                if j % 2 == 0 { hi } else { col },
                left,
            );
        }
    }
    if age > -0.12 && left > 0.0 {
        let n = if dmath::cos(l.ang).abs() < 0.4 { 2 } else { 3 };
        for i in 0..n {
            let side = (f64::from(i) - f64::from(n - 1) / 2.0) * 44.0;
            let at = l.on(front - 0.16 * side.abs(), side, 0.0);
            let h = room(
                fx,
                (at.0, at.1),
                66.0 * (0.4 + 0.6 * eo(seg(age, -0.12, 0.06))) * (0.3 + 0.7 * left),
            );
            fog(
                fx,
                up((at.0, at.1), 4.0),
                78.0,
                h,
                (mix(col, hi, 0.45), hi),
                age,
                3 + i as u64,
            );
        }
    }
    // wisps it leaves, the dust the boards shake off
    for i in 0..12u32 {
        let d = l.r + 14.0 + 38.0 * f64::from(i);
        if d < front - 20.0 {
            let from = 0.62 * (d - l.first).max(0.0) / (l.far - l.first).max(1.0) * 0.6;
            let u = seg(age, from, from + 0.5);
            let side = if i % 2 == 0 { 34.0 } else { -34.0 };
            fx.puff(l.on(d, side, 10.0 + 22.0 * u), 25.0, mix(col, hi, 0.4), u, u64::from(i));
            fx.pool(l.spot(d, 0.0), 46.0, col, 0.6 * (1.0 - u));
        }
    }
    fx.flash(l.on(l.r + 40.0, 0.0, 60.0), hi, 1.2, 150.0, age);
}

/// The Acoustic: its six strings stretched over the squares before it, and a great plectrum raked across them.
fn rake(fx: &mut Fx, l: &Line, wood: V3, hi: V3, age: f64) {
    if !(-0.15..0.62).contains(&age) {
        return;
    }
    let tense = eo(seg(age, -0.15, -0.05));
    let left = 1.0 - seg(age, 0.34, 0.62);
    let end = lerp(l.r, l.far - 8.0, tense);
    // the plectrum's way across: at the first ball as the strike lands
    // (from the far side, where it hides no one)
    let way = if dmath::cos(l.ang) < -0.3 { -1.0 } else { 1.0 };
    let across = |a: f64| way * (lerp(-78.0, 0.0, ei(seg(a, -0.15, 0.0))) + 100.0 * eo(seg(a, 0.0, 0.14)));
    let glow = mix(hi, [255.0, 172.0, 40.0], 0.85);
    for i in 0..6 {
        let side = (f64::from(i) - 2.5) * 15.0;
        // it whips from when the plectrum passes it
        let struck = if side * way <= 0.0 {
            -0.05
        } else {
            0.02 + 0.0008 * side.abs()
        };
        let whip = 15.0 * seg(age, struck, struck + 0.02) * (1.0 - seg(age, struck, 0.6));
        for (a, b) in l.spans(fx, l.r, end) {
            let n = ((b - a) / 9.0).ceil().max(2.0) as u32;
            let pts: Vec<(P3, f64)> = (0..=n)
                .map(|j| {
                    let d = lerp(a, b, f64::from(j) / f64::from(n));
                    let q = (d - l.r) / (l.far - l.r).max(1.0);
                    let wave = dmath::sin(q * 3.0 * dmath::PI) * dmath::cos(age * 95.0 + f64::from(i));
                    (l.on(d, side + whip * wave, 15.0), 2.9 - 0.25 * f64::from(i))
                })
                .collect();
            fx.band(
                super::air::Band {
                    pts: pts.into(),
                    col: if i % 2 == 0 { glow } else { mix(wood, glow, 0.7) },
                    core: 0.22,
                    ink: true,
                    a: left,
                },
                2,
            );
        }
    }
    // the bridge they end on
    if tense > 0.6 {
        let mut bridge = Tool::new(Place::along(l.on(end + 2.0, 0.0, 15.0), l.ang + dmath::PI / 2.0));
        bridge
            .rod(
                (-46.0 * left, 0.0),
                (46.0 * left, 0.0),
                6.5,
                mix(wood, [92.0, 44.0, 22.0], 0.75),
            )
            .rod((-42.0 * left, 4.0), (42.0 * left, 4.0), 2.0, hi);
        fx.tool(bridge);
    }
    let mid = lerp(l.r, l.far, 0.5);
    fx.lane(l.me, l.spot(l.far, 0.0), 86.0, glow, 0.7 * left);
    fx.glow(l.on(mid, 0.0, 20.0), 60.0, glow, 0.35 * left);
    fx.flash(l.on(mid, 0.0, 60.0), glow, 1.3, 120.0, age);
    if age < 0.42 {
        let size = 1.0 - ei(seg(age, 0.22, 0.42));
        let rise = 60.0 * seg(age, 0.0, 0.4);
        let at = l.on(l.first - 50.0, across(age), MID + 14.0 + rise);
        let path: Vec<P3> = (0..7)
            .rev()
            .map(|i| {
                l.on(
                    l.first - 50.0,
                    across((age - 0.012 * f64::from(i)).max(-0.15)),
                    MID + rise,
                )
            })
            .collect();
        fx.trail(&path, 34.0, glow, 0.6 * size);
        let shell = [178.0, 70.0, 28.0];
        let mut pick = Tool::new(Place::facing(at, 0.35 * dmath::sin(age * 14.0)));
        let shape = |k: f64| {
            [
                (-25.0, 17.0),
                (-15.0, 26.0),
                (15.0, 26.0),
                (25.0, 17.0),
                (21.0, 0.0),
                (5.0, -31.0),
                (-5.0, -31.0),
                (-21.0, 0.0),
            ]
            .map(|(x, y)| (x * k * size, y * k * size))
        };
        pick.slab(&shape(1.0), shell)
            .slab(&shape(0.62), mix(shell, [255.0, 176.0, 60.0], 0.55))
            .oval((-7.0 * size, 11.0 * size), 5.0 * size, 3.0 * size, hi);
        fx.tool(pick);
    }
    for i in 0..3u32 {
        let u = seg(age, 0.05 + 0.05 * f64::from(i), 0.55);
        if u > 0.0 && u < 1.0 {
            let d = lerp(l.r + 30.0, l.far - 30.0, f64::from(i) / 2.0);
            let at = l.on(d, -20.0 * way, 40.0 + 80.0 * eo(u));
            if !over_ball(fx, at) {
                fx.note(at, 30.0 * (1.0 - ei(u)), glow, 0.2 - 0.2 * f64::from(i));
            }
        }
    }
}

/// Fan: three lines at once, straight ahead and the two diagonals.
pub(super) fn fan(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
    let me = scene.at(s.from);
    let main = fan_main(p, s);
    let r = scene.geo.ball_r();
    // each line: its way, how far it flies, whether it strikes someone there
    let lines = [main.ccw(), main, main.cw()].map(|d| {
        let hit = s.hits.iter().find(|h| h.dir == Some(d));
        let len = hit.map_or(run(scene, s.from, d, p.reach_hint), |h| dist(me, scene.at(h.at)) - r);
        (scene.ang(d), len.max(r), hit.is_some())
    });
    let (col, hi) = (look.col, look.hi);
    match look.motif {
        Motif::BowBlade => bow_blade(fx, me, scene.ang(main), &lines, col, hi, age),
        Motif::Wings => wings(fx, me, &lines, col, hi, age),
        Motif::Triad => triad(fx, me, &lines, col, hi, age),
        _ => hornets(fx, me, &lines, col, hi, age, t),
    }
}

/// The three lines of a fan: way, length, whether it strikes.
type Lines = [(f64, f64, bool); 3];

/// The Violin: its bow, long as a sword, sweeps round the three squares and leaves a thin bright crescent.
fn bow_blade(fx: &mut Fx, me: (f64, f64), ang: f64, lines: &Lines, col: V3, hi: V3, age: f64) {
    if !(-0.14..0.5).contains(&age) {
        return;
    }
    // it is at the first it strikes, just short of its middle, as the strike lands
    let first = lines.iter().find(|l| l.2).map_or(ang, |l| l.0);
    let off = {
        let d = first - ang;
        if d > dmath::PI {
            d - dmath::TAU
        } else if d < -dmath::PI {
            d + dmath::TAU
        } else {
            d
        }
    };
    // (down from the far side, so it crosses no one's middle on its way)
    let hand = if dmath::cos(ang) < -0.3 { -1.0 } else { 1.0 };
    let at0 = hand * off.clamp(-0.9, 0.9) - 0.47;
    let turn = |a: f64| {
        ang + hand
            * if a < 0.0 {
                lerp(-1.75, at0, ei(seg(a, -0.14, 0.0)))
            } else {
                lerp(at0, 1.45, eo(seg(a, 0.0, 0.17)))
            }
    };
    let now = turn(age);
    let hub = up(me, MID + 4.0);
    let left = 1.0 - seg(age, 0.16, 0.5);
    // the crescent: from where it started to where it is, dying from its tail
    let from = lerp(ang - 1.55 * hand, now, 1.0 - (0.35 + 0.65 * left).min(1.0));
    if (now - from) * hand > 0.05 {
        fx.blade(hub, 138.0, from, now, 21.0 * (0.2 + 0.8 * left), col, 1.0);
        fx.blade(hub, 112.0, lerp(from, now, 0.35), now, 9.0 * left, hi, left);
        fx.glow(
            up(polar(me, lerp(from, now, 0.8), 138.0), hub.2),
            54.0,
            col,
            0.45 * left,
        );
    }
    let size = 1.0 - ei(seg(age, 0.22, 0.36));
    if size > 0.02 {
        let mut bow = Tool::new(Place::along(up(polar(me, now, 104.0), MID + 10.0), now));
        let q = |x: f64, y: f64| (x * size, y * size);
        let hair = [252.0, 246.0, 232.0];
        // the hair, the stick curving in to it, the tip's head, the frog and its button
        bow.slab(&[q(-52.0, -8.5), q(64.0, -7.0), q(64.0, -2.5), q(-52.0, -2.5)], hair)
            .taper(
                &[q(-66.0, 8.0), q(-20.0, 4.5), q(30.0, 5.0), q(66.0, 9.0)],
                4.2 * size,
                3.0 * size,
                [150.0, 52.0, 34.0],
            )
            .slab(
                &[q(60.0, 11.0), q(74.0, 9.0), q(69.0, -10.0), q(62.0, -8.0)],
                [150.0, 52.0, 34.0],
            )
            .slab(
                &[q(-62.0, 6.0), q(-40.0, 6.0), q(-44.0, -10.0), q(-62.0, -10.0)],
                [44.0, 30.0, 48.0],
            )
            .dot(q(-52.0, -2.0), 3.4 * size, hi)
            .rod(q(-72.0, 8.0), q(-66.0, 8.0), 4.0 * size, [226.0, 190.0, 110.0])
            .metal();
        fx.tool(bow);
    }
    fx.flash(up(polar(me, first, 80.0), MID), col, 1.2, 110.0, age);
    fx.embers(
        up(polar(me, now, 130.0), MID),
        now + 1.2 * hand,
        age,
        0.4,
        10,
        260.0,
        mix(col, WHITE, 0.5),
        19,
    );
}

/// A feather from `root` at angle `a` over its page, `long` and `wide`, its tip rounded.
fn feather(tool: &mut Tool, root: (f64, f64), a: f64, long: f64, wide: f64, col: V3) {
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    let q = |x: f64, y: f64| (root.0 + x * c - y * s, root.1 + x * s + y * c);
    tool.slab(
        &[
            q(0.0, 0.35 * wide),
            q(0.55 * long, 0.5 * wide),
            q(0.88 * long, 0.4 * wide),
            q(long, 0.0),
            q(0.9 * long, -0.36 * wide),
            q(0.55 * long, -0.5 * wide),
            q(0.0, -0.35 * wide),
        ],
        col,
    );
}

/// The Flugelhorn: two great wings open behind it and beat once; the wind goes down the three lines with a few feathers.
fn wings(fx: &mut Fx, me: (f64, f64), lines: &Lines, col: V3, hi: V3, age: f64) {
    if !(-0.3..0.8).contains(&age) {
        return;
    }
    let open = eo(seg(age, -0.3, -0.12)) * (1.0 - ei(seg(age, 0.26, 0.44)));
    // up and back, down hard on the strike, and a little up again
    let beat =
        lerp(0.35, 0.95, eo(seg(age, -0.3, -0.1))) - 1.35 * ei(seg(age, -0.1, 0.0)) + 0.5 * eo(seg(age, 0.04, 0.3));
    if open > 0.02 {
        for side in [-1.0, 1.0] {
            let mut wing = Tool::new(Place::facing(behind(up(me, MID + 6.0), 26.0), 0.0));
            let k = open * 1.12;
            // the arm: out to the wrist, then along the leading edge
            let elbow = (30.0 + 34.0 * dmath::cos(beat), 14.0 + 34.0 * dmath::sin(beat));
            let hand = (
                elbow.0 + 30.0 * dmath::cos(beat * 0.6 - 0.15),
                elbow.1 + 30.0 * dmath::sin(beat * 0.6 - 0.15),
            );
            let q = |p: (f64, f64)| (p.0 * k * side, p.1 * k);
            let dark = mix(col, [96.0, 150.0, 120.0], 0.55);
            for row in 0..2 {
                let n = if row == 0 { 8 } else { 6 };
                for j in 0..n {
                    let v = f64::from(j) / f64::from(n - 1);
                    let root = if v < 0.5 {
                        along((24.0, 8.0), elbow, v * 2.0)
                    } else {
                        along(elbow, hand, v * 2.0 - 1.0)
                    };
                    // hanging at the shoulder, spread out flat at the hand
                    let a = lerp(-1.75, beat * 0.55 - 0.12, dmath::pow(v, 1.25));
                    let a = if side > 0.0 { a } else { dmath::PI - a };
                    let long = lerp(38.0, 74.0, v) * if row == 0 { 1.0 } else { 0.55 };
                    let c = match row {
                        0 if j % 2 == 0 => col,
                        0 => mix(col, dark, 0.45),
                        _ => hi,
                    };
                    feather(&mut wing, q(root), a, long * k, 17.0 * k, c);
                }
            }
            wing.taper(&[q((20.0, 6.0)), q(elbow), q(hand)], 7.5 * k, 5.0 * k, hi);
            fx.tool(wing);
        }
        fx.glow(up(me, MID + 20.0), 90.0, hi, 0.25 * open);
    }
    let gone = seg(age, 0.10, 0.5);
    for (j, &(ang, len, _)) in lines.iter().enumerate() {
        let tip = lerp(30.0, len, eo(seg(age, -0.09, 0.0))) + 120.0 * eo(seg(age, 0.0, 0.5));
        if age > -0.09 && gone < 1.0 {
            // three long swooshes of wind, the middle one ahead
            for i in 0..3 {
                let side = (f64::from(i) - 1.0) * 26.0;
                let head = tip - 22.0 * f64::from(i % 2 + i / 2);
                let long = (120.0 * (1.0 - 0.6 * gone)).min(head - 20.0);
                if long < 12.0 {
                    continue;
                }
                let pts: Vec<(P3, f64)> = (0..=10)
                    .map(|n| {
                        let v = f64::from(n) / 10.0;
                        let d = head - long * (1.0 - v);
                        let curl = side + 8.0 * dmath::sin(v * 5.0 + f64::from(i) * 2.0 + age * 14.0);
                        let at = polar(polar(me, ang, d), ang + dmath::PI / 2.0, curl);
                        (
                            up(at, MID * 0.7),
                            5.2 * dmath::pow(bump(0.04 + 0.9 * v * v), 0.8) * (1.0 - gone),
                        )
                    })
                    .collect();
                fx.band(
                    super::air::Band {
                        pts: pts.into(),
                        col: if i == 1 { hi } else { col },
                        core: 0.3,
                        ink: true,
                        a: 1.0,
                    },
                    2,
                );
            }
        }
        // feathers carried along, tumbling down
        for i in 0..2u64 {
            let u = seg(age, -0.05 + 0.05 * i as f64, 0.75);
            if u > 0.0 && u < 1.0 {
                let seed = j as u64 * 5 + i;
                let d = lerp(40.0, 0.75 * len + 60.0, eo(u)) + 30.0 * rnd(seed, 1);
                let side = 60.0 * (rnd(seed, 2) - 0.5) + 16.0 * dmath::sin(u * 11.0);
                let at = polar(polar(me, ang, d), ang + dmath::PI / 2.0, side);
                let h = lerp(MID + 40.0, 6.0, u * u);
                let mut one = Tool::new(Place::facing(up(at, h), 0.0));
                let a = dmath::sin(u * 9.0 + seed as f64) * 0.9 + 0.3;
                let size = 1.0 - ei(seg(u, 0.8, 1.0));
                // a plume with its quill, lying on the air
                let (cs, sn) = (dmath::cos(a) * size, dmath::sin(a) * size);
                let q = |x: f64, y: f64| (x * cs - y * sn, x * sn + y * cs);
                let c = if i == 0 { hi } else { col };
                one.slab(
                    &[
                        q(-11.0, 0.0),
                        q(-6.0, 6.0),
                        q(6.0, 8.0),
                        q(20.0, 1.0),
                        q(8.0, -5.0),
                        q(-5.0, -5.0),
                    ],
                    c,
                )
                .rod(q(-20.0, -1.0), q(10.0, 1.0), 1.1, mix(col, [70.0, 120.0, 96.0], 0.7));
                fx.tool(one);
            }
        }
        fx.lane(
            me,
            polar(me, ang, tip),
            60.0,
            col,
            0.45 * (1.0 - gone) * seg(age, -0.09, 0.0),
        );
    }
    fx.flash(up(me, 70.0), hi, 1.0, 130.0, age);
}

/// The Baritone Horn: a chord: three fat notes under one beam fly out, one down each line, and land as one.
fn triad(fx: &mut Fx, me: (f64, f64), lines: &Lines, col: V3, hi: V3, age: f64) {
    if !(-0.36..0.6).contains(&age) {
        return;
    }
    // as far out as the nearest one it strikes, all three: close together, one chord
    let far = lines.iter().filter(|l| l.2).map(|l| l.1).fold(f64::INFINITY, f64::min);
    let lines = &lines.map(|(ang, len, hit)| (ang, if hit { len } else { len.min(far.max(96.0)) }, hit));
    let u = seg(age, -0.36, 0.0);
    let tones = [
        mix(col, [255.0, 90.0, 170.0], 0.55),
        col,
        mix(col, [190.0, 110.0, 255.0], 0.5),
    ];
    let size = eo(seg(age, -0.36, -0.2)) * (1.0 - ei(seg(age, 0.16, 0.34)));
    // they leave together in a bow and come down on the beat
    let spot = |i: usize, u: f64| {
        let (ang, len, _) = lines[i];
        let len = len - 14.0;
        let d = lerp(20.0, len, u);
        // (close to it they would stand in one another: the outer two hold off to the sides)
        let off = (f64::from(i as u8) - 1.0) * (1.0 - seg(len, 60.0, 170.0)) * 26.0 * u;
        let at = polar(polar(me, ang, d), lines[1].0 + dmath::PI / 2.0, off);
        up(at, MID - 4.0 + 58.0 * bump(u) + 34.0 * (1.0 - u))
    };
    if size > 0.25 {
        let bounce = 14.0 * bump(seg(age, 0.0, 0.2));
        let heads: Vec<P3> = (0..3)
            .map(|i| {
                let p = spot(i, ei(u) * 0.4 + u * 0.6);
                (p.0, p.1, p.2 + bounce)
            })
            .collect();
        for i in 0..3 {
            if age < 0.0 {
                let path: Vec<P3> = (0..6)
                    .rev()
                    .map(|j| {
                        let u = (u - 0.05 * f64::from(j)).max(0.0);
                        spot(i, ei(u) * 0.4 + u * 0.6)
                    })
                    .collect();
                fx.trail(&path, 26.0, tones[i], 0.5 * size);
            }
            let mut note = Tool::new(Place::facing(heads[i], 0.0));
            let q = |x: f64, y: f64| (x * size, y * size);
            note.rod(q(13.0, 2.0), q(13.0, 58.0), 3.6 * size, tones[i])
                .slab(
                    &(0..18)
                        .map(|j| {
                            // the head, an egg leaning up to the right
                            let a = f64::from(j) * dmath::TAU / 18.0;
                            let (x, y) = (19.0 * dmath::cos(a), 13.5 * dmath::sin(a));
                            q(0.92 * x - 0.36 * y, 0.36 * x + 0.92 * y)
                        })
                        .collect::<Vec<_>>(),
                    tones[i],
                )
                .oval(q(-6.0, 5.0), 5.0 * size, 3.0 * size, mix(hi, WHITE, 0.6));
            fx.tool(note);
        }
        // the beam that makes them one chord
        let tops: Vec<P3> = heads
            .iter()
            .map(|&p| Place::facing(p, 0.0).point((13.0 * size, 58.0 * size)))
            .collect();
        for w in tops.windows(2) {
            let mid = (
                (w[0].0 + w[1].0) / 2.0,
                (w[0].1 + w[1].1) / 2.0,
                (w[0].2 + w[1].2) / 2.0,
            );
            let page = Place::facing(mid, 0.0);
            let flat = |p: P3| {
                let (dy, dz) = (p.1 - mid.1, p.2 - mid.2);
                (p.0 - mid.0, (dz - dy) * std::f64::consts::FRAC_1_SQRT_2)
            };
            let (a, b) = (flat(w[0]), flat(w[1]));
            let mut beam = Tool::new(page);
            beam.slab(
                &[
                    (a.0, a.1 + 6.0 * size),
                    (b.0, b.1 + 6.0 * size),
                    (b.0, b.1 - 7.0 * size),
                    (a.0, a.1 - 7.0 * size),
                ],
                hi,
            );
            fx.tool(beam);
        }
    }
    for (i, &(ang, len, hit)) in lines.iter().enumerate() {
        let at = polar(me, ang, len);
        fx.shock(at, if hit { 92.0 } else { 46.0 }, seg(age, 0.0, 0.42), tones[i]);
        fx.pool(
            at,
            70.0,
            tones[i],
            0.9 * (1.0 - seg(age, 0.0, 0.4)) * f64::from(u8::from(age >= 0.0)),
        );
        fx.glow(
            up(at, 30.0),
            44.0,
            tones[i],
            0.45 * (1.0 - seg(age, 0.0, 0.3)) * seg(age, -0.1, 0.0),
        );
        if !hit {
            fx.dust(at, 40.0, seg(age, 0.0, 0.45), i as u64);
        }
    }
    fx.flash(up(polar(me, lines[1].0, lines[1].1), 60.0), col, 1.2, 130.0, age);
}

/// The Soprano Sax: three hornets, one down each line on a buzzing zigzag, sting first at the end.
fn hornets(fx: &mut Fx, me: (f64, f64), lines: &Lines, gold: V3, dark: V3, age: f64, t: f64) {
    if !(-0.35..0.5).contains(&age) {
        return;
    }
    let u = eo(seg(age, -0.35, -0.02));
    for (i, &(ang, len, hit)) in lines.iter().enumerate() {
        let buzz = |a: f64| 20.0 * dmath::sin(a * 34.0 + i as f64 * 2.1) * bump(seg(a, -0.35, -0.02));
        // whom it stings it backs off from, up and away; else it flies on
        let away = seg(age, 0.06, 0.5);
        let spot = |a: f64| {
            let u = eo(seg(a, -0.35, -0.02));
            let d = lerp(24.0, if hit { len - 20.0 } else { len }, u) + if hit { -50.0 } else { 40.0 } * away;
            let at = polar(polar(me, ang, d), ang + dmath::PI / 2.0, buzz(a));
            up(
                at,
                MID + if hit { 22.0 } else { 6.0 } + 0.5 * buzz(a + 0.05) + 120.0 * away * away,
            )
        };
        let at = spot(age);
        let size = (0.4 + 0.6 * eo(seg(age, -0.35, -0.24))) * (1.0 - ei(seg(age, 0.3, 0.5)));
        if size < 0.05 {
            continue;
        }
        let path: Vec<P3> = (0..9)
            .rev()
            .map(|j| spot((age - 0.018 * f64::from(j)).max(-0.35)))
            .collect();
        fx.trail(&path, 17.0, gold, 0.6 * size * (1.0 - away));
        // it turns its sting forward for the blow
        let sting = if hit { seg(age, -0.10, -0.03) } else { 0.0 };
        let side = if dmath::cos(ang) >= 0.0 { 1.0 } else { -1.0 };
        let face = if sting > 0.5 { -side } else { side };
        // the page: its head to the right of it, turned round to the left
        let tilt = if sting > 0.5 {
            0.75 * dmath::sin(ang) * face + 0.45
        } else {
            0.5 * dmath::sin(ang) * side
        };
        let (c, sn) = (dmath::cos(tilt), dmath::sin(tilt));
        let q = |x: f64, y: f64| {
            let (x, y) = (x * 1.15 * size, y * 1.15 * size);
            ((x * c + y * sn) * face, y * c - x * sn)
        };
        let mut bee = Tool::new(Place::facing(at, 0.0));
        // the wings blur: up and down by turns
        let flap = if ((t * 30.0).round() as i64 + i as i64) % 2 == 0 {
            1.0
        } else {
            0.35
        };
        let glass = [214.0, 238.0, 255.0];
        for (x, lean) in [(-3.0, -11.0), (5.0, 1.0)] {
            bee.slab(
                &[
                    q(x - 3.0, 6.0),
                    q(x + lean - 9.0, 6.0 + 24.0 * flap),
                    q(x + lean - 4.0, 8.0 + 32.0 * flap),
                    q(x + lean + 5.0, 6.0 + 27.0 * flap),
                    q(x + 4.0, 6.0),
                ],
                glass,
            );
        }
        // the sting, the belly in its stripes, the chest, the head and its angry eye
        bee.slab(
            &[q(-31.0, -11.0), q(-30.0, -3.0), q(-50.0, -13.0)],
            [240.0, 240.0, 250.0],
        )
        .taper(
            &[q(-8.0, 0.0), q(-20.0, -3.0), q(-32.0, -7.0)],
            12.0 * size,
            5.5 * size,
            gold,
        );
        for (x, half) in [(-14.0, 12.5), (-22.5, 10.0), (-30.0, 6.5)] {
            let y = -0.02 * x * x * 0.35;
            bee.slab(
                &[
                    q(x - 1.8, y + half),
                    q(x + 2.4, y + half),
                    q(x + 1.4, y - half),
                    q(x - 3.0, y - half),
                ],
                dark,
            );
        }
        bee.dot(q(1.0, 1.0), 10.5 * size, mix(dark, gold, 0.18))
            .dot(q(15.0, 2.0), 9.5 * size, gold)
            .slab(
                &[q(12.0, 9.0), q(23.0, 4.0), q(20.0, 0.0), q(13.0, 2.0)],
                [235.0, 40.0, 50.0],
            )
            .rod(q(17.0, 10.0), q(26.0, 19.0), 1.4 * size, dark)
            .rod(q(-2.0, -8.0), q(-8.0, -18.0), 1.5 * size, dark)
            .rod(q(4.0, -8.0), q(2.0, -19.0), 1.5 * size, dark);
        fx.tool(bee);
        fx.glow(at, 40.0, gold, 0.25 * size);
        fx.pool((at.0, at.1), 34.0, gold, 0.5 * size * u);
    }
    fx.flash(up(polar(me, lines[1].0, 70.0), 70.0), gold, 0.9, 110.0, age);
}

/// Chain: jumps along a touching row; the last one flies.
pub(super) fn chain(fx: &mut Fx, scene: &Scene, s: &Strike, look: Look, age: f64, t: f64) {
    let mut squares = vec![s.from];
    // (over a square no one stands on it goes in one jump)
    squares.extend(
        links(s)
            .into_iter()
            .filter(|&q| s.hits.iter().any(|h| h.at == q) || scene.on(q, s.t - 1e-3).is_some()),
    );
    let mut pts: Vec<(f64, f64)> = squares.iter().map(|&q| scene.at(q)).collect();
    if pts.len() < 2 {
        return;
    }
    let (col, hi) = (look.col, look.hi);
    if look.motif != Motif::TuningA
        && age > 0.0
        && let (Some(h), Some(last)) = (s.hits.last(), pts.last_mut())
    {
        // (it stays in whoever it threw for a moment)
        *last = scene.ball(h.who, t, *last);
    }
    match look.motif {
        Motif::Lightning => lightning(fx, &pts, col, hi, age, t),
        Motif::Cables => cables(fx, &pts, col, hi, age),
        _ => {
            // (each ball hums in its own ring's colour)
            let rings: Vec<V3> = squares
                .iter()
                .map(|q| s.hits.iter().find(|h| h.at == *q).map_or(col, |h| scene.ring(h.who)))
                .collect();
            tuning(fx, &pts, &rings, col, hi, age);
        }
    }
}

/// A jump from ball to ball: from the top of the one at `a` over to `short` of the middle of the one at `b`, `high` over them
/// at its middle, bowed to the side when it goes away from the camera or toward it, so it hides neither's middle. The
/// point `q` of the way.
fn hop(a: (f64, f64), b: (f64, f64), high: f64, short: f64, q: f64) -> P3 {
    let way = angle(a, b);
    let (p0, p1) = (polar(a, way, 4.0), polar(b, way, -short));
    let at = along(p0, p1, q);
    let deep = dmath::sin(way).abs();
    let h = lerp(MID + 44.0, MID + 34.0, q) + high * (1.0 - 0.5 * deep) * bump(q);
    (at.0 + 58.0 * deep * bump(0.12 + 0.66 * q), at.1, h)
}

/// The Electric: a forked bolt jumps from ball to ball, white hot, spitting branches to the boards, and flickers on.
fn lightning(fx: &mut Fx, pts: &[(f64, f64)], col: V3, hi: V3, age: f64, t: f64) {
    if !(-0.06..0.5).contains(&age) {
        return;
    }
    let left = 1.0 - seg(age, 0.12, 0.5);
    // full for the blow, then on and off
    let frame = (t * 30.0).round().max(0.0) as u64;
    let on = age < 0.10 || rnd(frame / 2, 77) < 0.75 * left;
    let flick = if age.abs() < 0.03 { 7 } else { frame };
    for (i, w) in pts.windows(2).enumerate() {
        let (one, way) = (i as u64, angle(w[0], w[1]));
        let to = up(w[1], MID);
        if on {
            let jag = |seed: u64, a: P3, b: P3, amp: f64, n: u32| -> Vec<P3> {
                (0..=n)
                    .map(|j| {
                        let q = f64::from(j) / f64::from(n);
                        let k = if j == 0 || j == n { 0.0 } else { amp };
                        let r = |c: u64| (rnd(seed * 131 + flick * 17, u64::from(j) * 3 + c) - 0.5) * 2.0 * k;
                        let flip = if j % 2 == 0 { 0.6 } else { -0.6 };
                        (
                            lerp(a.0, b.0, q) + r(0),
                            lerp(a.1, b.1, q),
                            (lerp(a.2, b.2, q) + r(1) * 0.6 + flip * k).max(2.0),
                        )
                    })
                    .collect()
            };
            // the main bolt over the gap
            let main: Vec<P3> = (0..=7u32)
                .map(|j| {
                    let q = f64::from(j) / 7.0;
                    let p = hop(w[0], w[1], 40.0, 16.0, q);
                    let k = if j == 0 || j == 7 { 0.0 } else { 14.0 };
                    let flip = if j % 2 == 0 { 1.0 } else { -1.0 };
                    let r = |c: u64| rnd(one * 31 + flick * 7, u64::from(j) * 3 + c);
                    (p.0 + k * (r(0) - 0.5), p.1, p.2 + k * flip * (0.6 + 0.6 * r(1)))
                })
                .collect();
            fork(fx, &main, 18.0 * (0.4 + 0.6 * left), col);
            // branches from it down to the boards before them and up
            for (j, side) in [(2usize, -1.0), (4, 1.0), (5, -1.0)] {
                let from = main[j];
                let foot = polar(
                    along(w[0], w[1], j as f64 / 7.0),
                    way + dmath::PI / 2.0 * side,
                    44.0 + 9.0 * j as f64,
                );
                let foot = up(foot, 2.0);
                fork(fx, &jag(one * 9 + j as u64, from, foot, 11.0, 5), 5.5 * left + 1.0, col);
                fx.pool((foot.0, foot.1), 26.0, col, 1.2 * left);
            }
            // and it crawls round whom it is in
            for k in 0..2u64 {
                let a0 = dmath::TAU * rnd(flick + one, 40 + k);
                let page = Place::facing(to, 0.0);
                let crawl: Vec<P3> = (0..=6)
                    .map(|j| {
                        let a = a0 + 0.28 * f64::from(j);
                        let r = 45.0 + if j % 2 == 0 { 10.0 } else { 0.0 };
                        let p = page.point((r * dmath::cos(a), r * dmath::sin(a)));
                        (p.0, p.1 + 6.0, p.2 + 6.0)
                    })
                    .collect();
                fork(fx, &crawl, 5.0, col);
            }
            let top = hop(w[0], w[1], 40.0, 16.0, 0.5);
            fx.glow(top, 64.0, col, 0.55 * left);
            fx.lit(up(along(w[0], w[1], 0.5), 90.0), col, 1.6 * left, 130.0);
        }
        fx.pool(
            along(w[0], w[1], 0.6),
            110.0,
            col,
            0.9 * left * if on { 1.0 } else { 0.4 },
        );
        if age >= 0.0 {
            fx.scorch(along(w[0], w[1], 0.5), 44.0, 0.6 * left, 5 + one);
            let end = hop(w[0], w[1], 40.0, 16.0, 1.0);
            fx.embers(end, way, age, 0.55, 12, 330.0, mix(col, hi, 0.4), 90 + one);
        }
    }
}

/// A stretch of lightning through `pts`, `w` wide, running thin at its end: outlined, white in the middle.
fn fork(fx: &mut Fx, pts: &[P3], w: f64, col: V3) {
    let n = (pts.len().max(2) - 1) as f64;
    let line: Vec<(P3, f64)> = pts
        .iter()
        .enumerate()
        .map(|(i, &p)| (p, w / 2.0 * (1.0 - 0.5 * i as f64 / n)))
        .collect();
    fx.band(
        super::air::Band {
            pts: line.into(),
            col,
            core: 0.4,
            ink: true,
            a: 1.0,
        },
        2,
    );
}

/// The Synth: a fat patch cable snakes over from ball to ball and plugs in; pulses of light run along it into the last.
fn cables(fx: &mut Fx, pts: &[(f64, f64)], pink: V3, blue: V3, age: f64) {
    if !(-0.3..0.7).contains(&age) {
        return;
    }
    let n = (pts.len() - 1) as f64;
    let u = seg(age, -0.3, 0.0) * n;
    // unplugged, it whips back
    let back = ei(seg(age, 0.36, 0.62));
    for (i, w) in pts.windows(2).enumerate() {
        let q = eo((u - i as f64).clamp(0.0, 1.0)) * (1.0 - back);
        if q <= 0.03 {
            continue;
        }
        let (col, other) = if i % 2 == 0 { (pink, blue) } else { (blue, pink) };
        let loose = (1.0 - q).min(0.6) + 0.10 * bump(seg(age, 0.0, 0.25)) * dmath::cos(age * 60.0);
        let spot = |v: f64| {
            let p = hop(w[0], w[1], 44.0, 52.0, v);
            let sway = 34.0 * loose * dmath::sin(v * 8.0 - age * 22.0) * v;
            (p.0, p.1, p.2 + sway)
        };
        let line: Vec<(P3, f64)> = (0..=14).map(|j| (spot(q * f64::from(j) / 14.0), 7.2)).collect();
        fx.pipe(&line, col, 0.0);
        // the pulses
        if u > i as f64 + 0.6 {
            for k in 0..3 {
                let v = (age * 3.6 + f64::from(k) / 3.0).rem_euclid(1.0) * q;
                let p = spot(v);
                let mut bead = Tool::new(Place::facing(behind(p, -6.0), 0.0));
                bead.oval((0.0, 0.0), 8.5, 5.0, mix(other, WHITE, 0.25)).hot();
                fx.tool(bead);
                fx.glow(p, 30.0, other, 0.5);
            }
        }
        // the plug: its sleeve, its collar and its banded tip, pointing the way it goes, into the ball
        let (a, b) = (spot(q - 0.06), spot(q));
        let end = behind(b, -10.0);
        let mut plug = Tool::new(Place::axis(end, (b.0 - a.0, b.1 - a.1, b.2 - a.2)));
        plug.rod((22.0, 0.0), (38.0, 0.0), 4.4, [226.0, 230.0, 242.0])
            .metal()
            .dot((39.0, 0.0), 4.6, [240.0, 208.0, 110.0])
            .slab(
                &[(16.0, -8.0), (23.0, -8.0), (23.0, 8.0), (16.0, 8.0)],
                [240.0, 208.0, 110.0],
            )
            .slab(
                &[(-10.0, -9.0), (17.0, -12.0), (17.0, 12.0), (-10.0, 9.0)],
                mix(col, INK, 0.45),
            )
            .slab(&[(0.0, -10.0), (5.0, -10.5), (5.0, 10.5), (0.0, 10.0)], col);
        fx.tool(plug);
        let done = age
            - if i as f64 + 1.0 >= n {
                0.0
            } else {
                -0.3 + 0.3 * (i as f64 + 1.0) / n
            };
        if done >= 0.0 {
            fx.embers(end, angle(w[0], w[1]), done, 0.4, 9, 260.0, other, 50 + i as u64);
            fx.flash(up(w[1], 80.0), if i % 2 == 0 { blue } else { pink }, 1.3, 110.0, done);
            fx.shock(w[1], 120.0, seg(done, 0.0, 0.4), other);
        }
    }
}

/// The Oboe: a tuning fork is struck on the first ball and its ring of sound passes from one to the next, each of them
/// humming; the last is thrown.
#[allow(clippy::too_many_arguments)]
fn tuning(fx: &mut Fx, pts: &[(f64, f64)], rings: &[V3], col: V3, hi: V3, age: f64) {
    const HOP: f64 = 0.10;
    let n = pts.len() - 1;
    // when the fork strikes: the ring is at the last one on the beat
    let struck = age + HOP * (n - 1) as f64;
    if !(-0.2..0.95).contains(&struck) {
        return;
    }
    let way = angle(pts[0], pts[1]);
    let (c, s) = (dmath::cos(way), dmath::sin(way));
    // it stands between the two (beside them when one is behind the other), swings over and rings
    let gap = polar(pts[1], way, -52.0);
    let at = (gap.0 + 50.0 * s.abs(), gap.1 + 6.0);
    let size = eo(seg(struck, -0.2, -0.1)) * (1.0 - ei(seg(struck, 0.42, 0.6)));
    if size > 0.02 {
        let side = if c >= -0.3 { 1.0 } else { -1.0 };
        let swing = if struck < 0.0 {
            -1.15 * (1.0 - ei(seg(struck, -0.16, 0.0)))
        } else {
            -0.42 * eo(seg(struck, 0.0, 0.2))
        };
        let steel = mix([206.0, 216.0, 232.0], col, 0.22);
        let shiver = 3.6 * dmath::sin(struck * 190.0) * (1.0 - seg(struck, 0.0, 0.5)) * seg(struck, 0.0, 0.01);
        let mut fork = Tool::new(Place::facing(up(at, 30.0), (0.16 + swing) * side));
        let q = |x: f64, y: f64| (x * size, y * size);
        for x in [-1.0, 1.0] {
            let out = 14.0 * x;
            fork.taper(
                &[
                    q(out, 34.0),
                    q(out + 0.6 * shiver * x, 66.0),
                    q(out + 1.6 * shiver * x, 104.0),
                ],
                5.4 * size,
                5.0 * size,
                steel,
            )
            .metal();
        }
        let bow: Vec<(f64, f64)> = (0..=8)
            .map(|i| {
                let a = dmath::PI * (1.0 + f64::from(i) / 8.0);
                q(14.0 * dmath::cos(a), 34.0 + 15.0 * dmath::sin(a))
            })
            .collect();
        fork.taper(&bow, 5.4 * size, 5.4 * size, steel)
            .metal()
            .rod(q(0.0, 17.0), q(0.0, -16.0), 4.6 * size, steel)
            .metal()
            .dot(q(0.0, -19.0), 7.4 * size, col);
        fx.tool(fork);
        if struck >= 0.0 {
            // the sound off its prongs
            for j in 0..3 {
                let u = seg(struck, 0.05 * f64::from(j), 0.05 * f64::from(j) + 0.34);
                if u > 0.0 && u < 1.0 {
                    let head = Place::facing(up(at, 30.0), (0.16 + swing) * side).point((0.0, 88.0));
                    for turn in [0.0, dmath::PI] {
                        let page = Place::facing(head, 0.0);
                        let r = 24.0 + 46.0 * eo(u);
                        let arc: Vec<(P3, f64)> = (0..=8)
                            .map(|k| {
                                let v = f64::from(k) / 8.0;
                                let a = turn + 1.5 * (v - 0.5);
                                (
                                    page.point((r * dmath::cos(a), r * dmath::sin(a))),
                                    4.2 * (1.0 - u) * bump(0.1 + 0.8 * v) + 0.4,
                                )
                            })
                            .collect();
                        fx.band(
                            super::air::Band {
                                pts: arc.into(),
                                col: if j == 1 { hi } else { col },
                                core: 0.35,
                                ink: true,
                                a: 1.0 - u * u,
                            },
                            2,
                        );
                    }
                }
            }
            fx.glow(up(at, 100.0), 50.0, col, 0.5 * (1.0 - seg(struck, 0.0, 0.4)));
        }
    }
    // the ring of sound on each ball as it comes there
    for (i, (&p, &ring)) in pts.iter().zip(rings).enumerate().skip(1) {
        let on = struck - HOP * (i - 1) as f64;
        for (j, from) in [0.0, 0.09].into_iter().enumerate() {
            let u = seg(on, from - 0.03, from + 0.40);
            if u > 0.0 && u < 1.0 {
                fx.ring3(
                    up(p, 14.0),
                    92.0 + 34.0 * eo(u),
                    11.0 * (1.0 - u) + 1.5,
                    if j == 0 { col } else { ring },
                    1.0 - u * u,
                );
            }
        }
        if on >= 0.0 {
            fx.pool(p, 104.0, col, 0.8 * (1.0 - seg(on, 0.0, 0.5)));
            fx.flash(up(p, 90.0), col, 1.1, 100.0, on);
            if i < n {
                let u = seg(on, 0.0, 0.5);
                fx.note(
                    up((p.0, p.1 - 10.0), 104.0 + 50.0 * eo(u)),
                    30.0 * (1.0 - ei(u)),
                    hi,
                    0.1,
                );
            }
        }
    }
}

/// Hook: pulls the first one in a line toward it.
pub(super) fn hook(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
    let me = scene.at(s.from);
    let (target, who) = match s.hits.first() {
        Some(h) => (scene.at(h.at), Some(h.who)),
        None => (scene.ahead(s.from, p.facing, 2.0), None),
    };
    if !(-0.32..0.75).contains(&age) {
        return;
    }
    // it reaches out, catches, and comes back with them
    let b = match who {
        Some(w) if age > 0.0 => scene.ball(w, t, target),
        _ => target,
    };
    let (col, hi) = (look.col, look.hi);
    // (the way it goes stays the one it went out)
    let way = angle(me, target);
    match look.motif {
        Motif::Serpent => serpent(fx, me, b, way, col, hi, age),
        Motif::UBend => u_bend(fx, me, b, way, col, hi, age),
        _ => bellows(fx, me, b, way, col, hi, age),
    }
}

/// The points of a path from `u0` to `u1` of its length, about `step` apart.
fn stretch(path: &[P3], u0: f64, u1: f64, step: f64) -> Vec<P3> {
    let far = |a: &P3, b: &P3| {
        let (x, y, z) = (b.0 - a.0, b.1 - a.1, b.2 - a.2);
        (x * x + y * y + z * z).sqrt()
    };
    let total: f64 = path.windows(2).map(|w| far(&w[0], &w[1])).sum::<f64>().max(1.0);
    let n = ((u1 - u0) * total / step).ceil().clamp(1.0, 90.0) as usize;
    let spot = |u: f64| {
        let mut left = u.clamp(0.0, 1.0) * total;
        for w in path.windows(2) {
            let l = far(&w[0], &w[1]);
            if left <= l && l > 0.0 {
                let q = left / l;
                return (
                    lerp(w[0].0, w[1].0, q),
                    lerp(w[0].1, w[1].1, q),
                    lerp(w[0].2, w[1].2, q),
                );
            }
            left -= l;
        }
        path.last().copied().unwrap_or((0.0, 0.0, 0.0))
    };
    (0..=n).map(|i| spot(lerp(u0, u1, i as f64 / n as f64))).collect()
}

/// The Ophicleide: a brass serpent with keys down its back shoots out, coils round them and drags them in.
fn serpent(fx: &mut Fx, me: (f64, f64), b: (f64, f64), way: f64, green: V3, silver: V3, age: f64) {
    let r = 54.0;
    let start = way + dmath::PI;
    // round them once and on until its head is at their near side
    let end = 0.10 * dmath::PI;
    let turns = dmath::TAU + (end - start).rem_euclid(dmath::TAU);
    let near = polar(b, start, r);
    let from = polar(me, way, 26.0);
    let mut path: Vec<P3> = (0..=10)
        .map(|i| {
            let q = f64::from(i) / 10.0;
            let wind = 20.0 * dmath::sin(q * 9.0 - age * 16.0) * bump(q) * (dist(me, b) / 260.0).min(1.0);
            let at = polar(along(from, near, q), way + dmath::PI / 2.0, wind);
            up(at, lerp(MID, 32.0, q))
        })
        .collect();
    path.extend((1..=26).map(|i| {
        let q = f64::from(i) / 26.0;
        up(polar(b, start + turns * q, r + 3.0 * q), lerp(32.0, 84.0, q))
    }));
    let out = eo(seg(age, -0.32, 0.0)) * (1.0 - ei(seg(age, 0.42, 0.7)));
    if out < 0.04 {
        return;
    }
    let line = stretch(&path, 0.0, out, 11.0);
    let n = line.len() - 1;
    let brass = mix([226.0, 170.0, 58.0], green, 0.18);
    let fat = |i: usize| 5.0 + 5.5 * (i as f64 / n.max(1) as f64).min(0.5) * 2.0;
    let body: Vec<(P3, f64)> = line.iter().enumerate().map(|(i, &p)| (p, fat(i))).collect();
    fx.pipe(&body, brass, 0.0);
    // green bands and silver keys on its back by turns
    for (i, w) in line.windows(2).enumerate() {
        let mid = (
            (w[0].0 + w[1].0) / 2.0,
            (w[0].1 + w[1].1) / 2.0,
            (w[0].2 + w[1].2) / 2.0,
        );
        if i % 4 == 1 {
            fx.pipe(
                &[(behind(w[0], -1.0), fat(i) + 0.6), (behind(w[1], -1.0), fat(i) + 0.6)],
                mix(green, INK, 0.12),
                0.0,
            );
        } else if i % 4 == 3 && i + 2 < n {
            let mut key = Tool::new(Place::facing(behind(mid, -9.0), 0.0));
            key.oval((0.0, 9.0), 8.0, 6.0, silver)
                .metal()
                .oval((0.0, 9.5), 3.4, 2.4, mix(silver, INK, 0.5));
            fx.tool(key);
        }
    }
    if let [.., a, h] = line[..] {
        let dir = (h.0 - a.0, h.1 - a.1, (h.2 - a.2).max(0.0) + 1.0);
        let mut head = Tool::new(Place::axis(behind(h, -12.0), dir));
        let open = 4.0 + 7.0 * bump(seg(age, -0.1, 0.12));
        head.rod((18.0, 0.0), (39.0, -1.0), 1.7, [230.0, 40.0, 70.0])
            .slab(
                &[
                    (-12.0, 11.0),
                    (2.0, 17.0),
                    (17.0, 13.0),
                    (31.0, open),
                    (6.0, 0.0),
                    (-12.0, 0.0),
                ],
                brass,
            )
            .slab(
                &[
                    (-12.0, -11.0),
                    (2.0, -15.0),
                    (15.0, -12.0),
                    (28.0, -open),
                    (6.0, 0.0),
                    (-12.0, 0.0),
                ],
                mix(brass, INK, 0.2),
            )
            .slab(&[(-14.0, -12.0), (-7.0, -13.0), (-7.0, 13.0), (-14.0, 12.0)], green)
            .dot((8.0, 9.0), 4.4, WHITE)
            .dot((9.5, 9.0), 2.3, INK);
        fx.tool(head);
    }
    fx.pool(b, 60.0, green, 0.8 * seg(age, -0.05, 0.0) * (1.0 - seg(age, 0.1, 0.5)));
    fx.flash(up(b, 90.0), brass, 1.0, 100.0, age);
}

/// The Contrabassoon: its bent tube runs out beside them, comes round behind and hooks them back.
fn u_bend(fx: &mut Fx, me: (f64, f64), b: (f64, f64), way: f64, wood: V3, pale: V3, age: f64) {
    let out = eo(seg(age, -0.32, 0.0)) * (1.0 - ei(seg(age, 0.44, 0.7)));
    if out < 0.04 {
        return;
    }
    // down the side the camera sees
    let side = if dmath::cos(way) >= -0.05 { 1.0 } else { -1.0 };
    let n = way + side * dmath::PI / 2.0;
    let (off, long) = (57.0, dist(me, b));
    let on = |d: f64, across: f64| up(polar(polar(me, way, d), n, across), MID + 2.0);
    let mut path: Vec<P3> = (0..=6)
        .map(|i| {
            let q = f64::from(i) / 6.0;
            on(
                lerp(20.0, long - 6.0, q),
                off * eo((q * long.max(120.0) / 78.0).min(1.0)),
            )
        })
        .collect();
    path.extend((1..=12).map(|i| {
        let a = dmath::PI * (0.5 - f64::from(i) / 12.0);
        on(long - 6.0 + off * 1.12 * dmath::cos(a), off * dmath::sin(a))
    }));
    path.push(on(long - 34.0, -off));
    let line = stretch(&path, 0.0, out, 11.0);
    let whole = stretch(&path, 0.0, 1.0, 11.0).len().max(2) - 1;
    let metal = [212.0, 214.0, 226.0];
    let last = line.len() - 1;
    // wood as far as the bend, metal round it
    let turn = (whole as f64 * 0.52) as usize;
    let part = |a: usize, b: usize, r: f64| -> Vec<(P3, f64)> {
        line[a.min(last)..=b.min(last)].iter().map(|&p| (p, r)).collect()
    };
    fx.pipe(&part(0, turn, 9.5), wood, 0.0);
    if last > turn {
        fx.pipe(&part(turn, last, 9.5), metal, 0.16);
        // its open end
        let mut lip = Tool::new(Place::facing(line[last], 0.0));
        lip.dot((0.0, 0.0), 12.5, pale)
            .dot((0.0, 0.0), 6.5, mix(wood, INK, 0.7));
        fx.tool(lip);
    }
    // the ferrules, and keys along the wood
    for i in [2, turn.saturating_sub(1), turn + 1] {
        if i < last {
            let gold = [236.0, 186.0, 82.0];
            fx.pipe(
                &[
                    (behind(line[i], -1.5), 12.0),
                    (behind(along3(line[i], line[i + 1], 0.55), -1.5), 12.0),
                ],
                gold,
                0.2,
            );
        }
    }
    for i in (4..turn.saturating_sub(2)).step_by(3) {
        if i < last {
            let mut key = Tool::new(Place::facing(behind(line[i], -8.0), 0.0));
            key.oval((0.0, 5.0), 6.5, 5.0, metal).metal();
            fx.tool(key);
        }
    }
    fx.pool(b, 60.0, pale, 0.7 * seg(age, -0.05, 0.0) * (1.0 - seg(age, 0.1, 0.5)));
    if age < 0.0 {
        fx.streaks(
            line[last],
            angle((line[last - 1].0, line[last - 1].1), (line[last].0, line[last].1)),
            70.0,
            14.0,
            pale,
            0.8,
        );
    }
    let hooked = polar(b, way, 52.0);
    fx.star(up(hooked, MID + 6.0), 34.0, pale, age, 33);
    fx.flash(up(b, 80.0), pale, 1.1, 100.0, age);
}

/// The point `u` of the way from `a` to `b`.
fn along3(a: P3, b: P3, u: f64) -> P3 {
    (lerp(a.0, b.0, u), lerp(a.1, b.1, u), lerp(a.2, b.2, u))
}

/// The Accordion: its bellows gape like jaws, suck the air in, and snap shut on them.
fn bellows(fx: &mut Fx, me: (f64, f64), b: (f64, f64), way: f64, red: V3, pale: V3, age: f64) {
    let size = eo(seg(age, -0.32, -0.16)) * (1.0 - ei(seg(age, 0.46, 0.68)));
    if size < 0.03 {
        return;
    }
    let come = eo(seg(age, -0.32, -0.06));
    let hinge = along(polar(me, way, 10.0), polar(b, way, -74.0), come);
    // wide, wider, shut
    let gape = if age < 0.0 {
        lerp(0.26, 0.64, eo(seg(age, -0.30, -0.07))) * (1.0 - ei(seg(age, -0.07, 0.0)))
    } else {
        0.10 * bump(seg(age, 0.0, 0.10)) + 0.7 * ei(seg(age, 0.42, 0.62))
    };
    let shell = mix(red, [170.0, 14.0, 40.0], 0.55);
    // the jaw's gums and its back, over the ball and closing before it
    let gum = [
        (6.0, 7.0),
        (24.0, 30.0),
        (46.0, 47.0),
        (74.0, 53.0),
        (102.0, 45.0),
        (122.0, 27.0),
        (133.0, 6.0),
    ];
    let back = [
        (-12.0, 12.0),
        (4.0, 48.0),
        (36.0, 74.0),
        (76.0, 82.0),
        (116.0, 71.0),
        (144.0, 44.0),
        (156.0, 8.0),
    ];
    let dark = [40.0, 30.0, 46.0];
    for upper in [true, false] {
        let sign = if upper { 1.0 } else { -1.0 };
        let (c, s) = (dmath::cos(gape), dmath::sin(gape));
        let q = |p: (f64, f64)| ((p.0 * c - p.1 * s) * size, (p.0 * s + p.1 * c) * sign * size);
        // the far jaw behind the ball, the near one before it
        let place = Place::along(behind(up(hinge, MID), if upper { 34.0 } else { -30.0 }), way);
        let mut jaw = Tool::new(place);
        // the folds, light and dark by turns
        for i in 0..6 {
            for half in 0..2 {
                let (u0, u1) = (f64::from(half) / 2.0, f64::from(half + 1) / 2.0);
                let at = |line: &[(f64, f64); 7], u: f64| along(line[i], line[i + 1], u);
                let (g0, g1, b0, b1) = (at(&gum, u0), at(&gum, u1), at(&back, u0), at(&back, u1));
                // (each fold stands out at its back)
                let out = if half == 0 { 1.06 } else { 0.96 };
                jaw.slab(
                    &[q(g0), q(g1), q((b1.0, b1.1 * out)), q((b0.0, b0.1 * out))],
                    if half == 0 { red } else { shell },
                );
            }
        }
        // the frame round its nose, the teeth: its keys
        jaw.taper(
            &[q((133.0, 6.0)), q((146.0, 16.0)), q((156.0, 10.0))],
            5.0 * size,
            5.0 * size,
            pale,
        )
        .metal();
        for i in 1..6 {
            let (a, z) = (gum[i], gum[i + 1]);
            for u in [0.0, 0.5] {
                let (p0, p1) = (along(a, z, u + 0.04), along(a, z, u + 0.46));
                let mid = along(p0, p1, 0.5);
                // (in toward the ball's middle)
                let (dx, dy) = (74.0 - mid.0, 2.0 - mid.1);
                let l = dmath::hypot(dx, dy).max(1.0);
                let tooth = |p: (f64, f64), n: f64| (p.0 + dx / l * n, p.1 + dy / l * n);
                jaw.slab(
                    &[
                        q(tooth(p0, -5.0)),
                        q(tooth(p1, -5.0)),
                        q(tooth(p1, 13.0)),
                        q(tooth(p0, 13.0)),
                    ],
                    [252.0, 250.0, 244.0],
                );
            }
            let k = along(a, z, 0.5);
            jaw.rod(
                q((k.0, k.1 + 3.0)),
                q((k.0 + (74.0 - k.0) * 0.11, k.1 - (k.1 - 2.0) * 0.11)),
                2.8 * size,
                dark,
            );
        }
        jaw.dot(q((-2.0, 6.0)), 12.0 * size, pale).metal();
        fx.tool(jaw);
    }
    // the air it draws in from beyond them
    let pull = seg(age, -0.28, -0.04);
    if pull > 0.0 && age < 0.03 {
        for i in 0..7u32 {
            let q = (pull * 1.6 + f64::from(i) * 0.37) % 1.0;
            let side = (f64::from(i) - 3.0) * 26.0;
            let spot = |q: f64| {
                let at = polar(b, way, lerp(170.0, 10.0, q));
                up(polar(at, way + dmath::PI / 2.0, side * (1.0 - 0.8 * q)), MID)
            };
            let path: Vec<P3> = (0..5).map(|j| spot((q - 0.07 * f64::from(4 - j)).max(0.0))).collect();
            fx.trail(&path, 7.0, pale, 0.9 * bump(q));
        }
    }
    let shut = up(polar(b, way, 72.0), MID);
    fx.star(shut, 40.0, red, age, 35);
    fx.flash(shut, red, 1.3, 100.0, age);
    fx.pool(b, 60.0, red, 0.8 * seg(age, -0.04, 0.0) * (1.0 - seg(age, 0.1, 0.5)));
    for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
        // the puff out of its corners as it shuts
        let u = seg(age, 0.0, 0.42);
        if u > 0.0 {
            fx.puff(
                up(polar(hinge, way + side * dmath::PI / 2.0, 34.0 + 40.0 * eo(u)), MID),
                24.0,
                [236.0, 214.0, 226.0],
                u,
                i as u64,
            );
        }
    }
}

/// Slick: the Ukulele's wave rolls over the squares it wets, whoever stands there before it.
pub(super) fn surf(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64) {
    let me = scene.at(s.from);
    // whom it sends over the edge it strikes before the squares are wet by the record: the wave is one all the same
    if s.hits.is_empty() && p.strikes.iter().any(|o| o.t < s.t && !o.hits.is_empty()) {
        for (i, &q) in s.wet.iter().enumerate() {
            let u = seg(age, 0.04 * i as f64, 0.4 + 0.04 * i as f64);
            if u <= 0.0 || u >= 1.0 {
                continue;
            }
            fx.shock(scene.at(q), 62.0, u, look.col);
            for k in 0..4u64 {
                let at = polar(scene.at(q), rnd(i as u64, k) * dmath::TAU, 14.0 + 30.0 * u);
                let mut drop = Tool::new(Place::facing(up(at, 6.0 + 52.0 * bump(u)), 0.0));
                drop.dot((0.0, 0.0), 4.4 * bump(u), mix(look.col, WHITE, 0.6));
                fx.tool(drop);
            }
        }
        return;
    }
    let wet = s.wet.last().or(p.strikes.iter().find_map(|o| o.wet.last()));
    let end = match (wet, s.hits.first()) {
        (Some(&q), _) => scene.at(q),
        (None, Some(h)) => scene.at(h.at),
        (None, None) => return,
    };
    if !(-0.5..0.8).contains(&age) {
        return;
    }
    let (way, far) = (angle(me, end), dist(me, end));
    let first = s.hits.first().map_or(0.5 * far, |h| dist(me, scene.at(h.at)));
    // it swells behind the mover's back, breaks on the first one as the strike lands, and runs out
    let d = if age < 0.0 {
        lerp(-30.0, first - 62.0, ei(seg(age, -0.5, 0.0)))
    } else {
        lerp(first - 62.0, far + 20.0, eo(seg(age, 0.0, 0.55)))
    };
    let at = polar(me, way, d);
    let tall = lerp(0.35, 1.0, eo(seg(age, -0.5, -0.1))) * (1.0 - ei(seg(age, 0.30, 0.62)));
    let c = dmath::cos(way);
    if tall > 0.05 {
        let h = room(fx, at, 98.0 * tall).max(56.0 * tall);
        wave(fx, up(at, 0.0), h, c, look.col, look.hi, age);
    }
    // spray off its crest, foam on the boards behind it
    let crest = up((at.0 + 30.0 * c, at.1), 70.0 * tall + 20.0);
    for i in 0..12u64 {
        let u = (age * 2.6 + rnd(8, i)).rem_euclid(1.0);
        let at = (
            crest.0 + 100.0 * (rnd(9, i) - 0.5) + 46.0 * c * u,
            crest.1,
            crest.2 + 44.0 * bump(0.7 * u) * tall - 30.0 * u,
        );
        let mut drop = Tool::new(Place::facing(at, 0.0));
        drop.dot((0.0, 0.0), (4.6 - 2.6 * u) * tall, mix(look.col, WHITE, 0.6));
        fx.tool(drop);
    }
    fx.glow(crest, 52.0, look.col, 0.35 * tall);
    fx.flash(up(at, 80.0), look.col, 1.2, 120.0, age);
    for i in 0..9u32 {
        let back = 26.0 * f64::from(i) + 22.0;
        if back < d {
            let q = polar(at, way, -back);
            let side = if i % 2 == 0 { 26.0 } else { -24.0 };
            let p = polar(q, way + dmath::PI / 2.0, side);
            let left = tall * (1.0 - f64::from(i) / 10.0);
            fx.floor().ellipse(p, 21.0 * left, 11.0 * left, look.hi, 0.75 * left);
            fx.floor()
                .ellipse((p.0, p.1 + 2.0), 13.0 * left, 6.0 * left, look.col, 0.8 * left);
        }
    }
    fx.lane(me, at, 88.0, look.col, 0.6 * tall);
}

/// A breaking wave on the boards at `at`, `h` high, going toward the side `c` says (the cosine of its way): seen from
/// its side with its lip curling over, or, going away or toward the camera, from its front.
fn wave(fx: &mut Fx, at: P3, h: f64, c: f64, col: V3, foam: V3, age: f64) {
    let k = h / 100.0;
    let deep = mix(col, [20.0, 70.0, 190.0], 0.62);
    let mid = mix(col, [30.0, 120.0, 230.0], 0.28);
    let white = mix(foam, WHITE, 0.6);
    let mut tool = Tool::new(Place::facing(at, 0.0));
    if c.abs() > 0.4 {
        let f = c.signum();
        let q = |x: f64, y: f64| (x * k * f, y * k);
        tool.slab(
            &[
                q(-92.0, 0.0),
                q(-66.0, 16.0),
                q(-42.0, 46.0),
                q(-16.0, 78.0),
                q(14.0, 96.0),
                q(42.0, 95.0),
                q(62.0, 80.0),
                q(70.0, 58.0),
                q(56.0, 66.0),
                q(38.0, 67.0),
                q(24.0, 56.0),
                q(18.0, 38.0),
                q(24.0, 18.0),
                q(44.0, 0.0),
            ],
            mid,
        );
        // the hollow under its lip, and the streaks of water drawn up its back
        tool.slab(
            &[
                q(40.0, 0.0),
                q(20.0, 18.0),
                q(13.0, 38.0),
                q(20.0, 60.0),
                q(4.0, 52.0),
                q(-4.0, 30.0),
                q(4.0, 10.0),
                q(14.0, 0.0),
            ],
            deep,
        );
        for (x, y, up) in [(-58.0, 6.0, 0.55), (-36.0, 8.0, 0.8), (-14.0, 8.0, 1.0)] {
            tool.taper(
                &[q(x, y), q(x + 16.0, y + 30.0 * up), q(x + 40.0, y + 66.0 * up)],
                3.4 * k,
                1.6 * k,
                col,
            )
            .flat();
        }
        // foam along the crest, thickest at the tip that falls
        for (i, (x, y, r)) in [
            (-30.0, 64.0, 6.0),
            (-14.0, 80.0, 8.0),
            (4.0, 93.0, 9.5),
            (22.0, 99.0, 11.0),
            (42.0, 95.0, 12.5),
            (59.0, 82.0, 12.5),
            (69.0, 64.0, 11.0),
            (72.0, 48.0, 7.5),
        ]
        .into_iter()
        .enumerate()
        {
            let boil = 1.0 + 0.14 * dmath::sin(age * 40.0 + i as f64 * 2.3);
            tool.dot(q(x, y), r * boil * k, white);
        }
        // and where it lands before its foot
        for (x, r) in [(30.0, 8.0), (44.0, 11.0), (59.0, 9.0), (72.0, 6.0)] {
            tool.dot(q(x, 3.0), r * k * (1.0 + 0.2 * dmath::sin(age * 33.0 + x)), white);
        }
    } else {
        let q = |x: f64, y: f64| (x * (0.5 + 0.5 * k), y * k);
        tool.slab(
            &[
                q(-72.0, 0.0),
                q(-66.0, 34.0),
                q(-48.0, 64.0),
                q(-20.0, 82.0),
                q(12.0, 86.0),
                q(42.0, 72.0),
                q(64.0, 42.0),
                q(72.0, 0.0),
            ],
            mid,
        )
        .slab(
            &[
                q(-60.0, 0.0),
                q(-52.0, 30.0),
                q(-26.0, 48.0),
                q(14.0, 52.0),
                q(44.0, 38.0),
                q(60.0, 0.0),
            ],
            deep,
        );
        for x in [-34.0, 0.0, 33.0] {
            tool.taper(
                &[q(x * 1.08, 2.0), q(x, 34.0), q(x * 0.94, 62.0 - x.abs() * 0.2)],
                3.2 * k,
                1.8 * k,
                col,
            )
            .flat();
        }
        for i in 0..9 {
            let v = f64::from(i) / 8.0;
            let (x, y) = (lerp(-64.0, 64.0, v), 40.0 + 46.0 * bump(v));
            let boil = 1.0 + 0.16 * dmath::sin(age * 40.0 + f64::from(i) * 2.3);
            tool.dot(q(x, y), (11.0 + 6.5 * bump(v)) * boil * k, white);
        }
        for i in 0..7 {
            let v = f64::from(i) / 6.0;
            tool.dot(q(lerp(-66.0, 66.0, v), 3.0), (9.0 + 4.0 * rnd(5, i as u64)) * k, white);
        }
    }
    fx.tool(tool);
}
