//! The strikes round a point: stomp (redrawn in full: the model for the rest), lob, embrace, swap, spin, crack, wall
//! and sticky. How a strike is written: [`super::fx`]. Those still taking a [`Flat`] are the old flat shapes, waiting to
//! be redrawn.

use bf_core::dmath;
use bf_stagedive::stage::Sq;

use super::air::P3;
use super::flat::{Flat, ring_reach};
use super::fx::{Fx, MID, Place, Tool, WHITE, along, angle, behind, bump, dist, ei, eo, lerp, polar, seg, up};
use super::pen::{INK, mix};
use super::powers::{Look, Motif, Play, Scene, Strike, centre_of, hex};
use crate::camera::V3;

/// Stomp: everyone round it goes outward, friends too. The shock goes out from its foot in the mover's ring colour, a
/// lighter one after it (stills #18); what brings it down is the fighter's own.
pub(super) fn stomp(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
    let me = scene.at(s.from);
    let ring = scene.ring(p.who);
    let reach = (p.reach_hint.clamp(1.0, 2.0) + 0.55) * scene.geo.cw;
    match look.motif {
        Motif::Bell => bell(fx, me, look.col, age),
        Motif::Bag => bag(fx, me, look.col, look.hi, age, t),
        _ => hum(fx, me, reach, look.col, look.hi, age, t),
    }
    quake(fx, me, reach, ring, age, s.from.c as u64 * 5 + s.from.r as u64);
}

/// The ground struck at `me`: two shocks over the boards out to `reach`, a ring of force over them, the boards blackened
/// and jumping, dust, splinters and light.
pub(super) fn quake(fx: &mut Fx, me: (f64, f64), reach: f64, ring: V3, age: f64, seed: u64) {
    if !(0.0..1.0).contains(&age) {
        return;
    }
    let light = mix(ring, WHITE, 0.5);
    fx.scorch(me, 88.0, 1.0 - seg(age, 0.45, 1.0), seed);
    fx.pool(me, reach * 0.9, ring, 1.1 * (1.0 - seg(age, 0.0, 0.4)));
    fx.shock(me, reach, seg(age, 0.0, 0.5), ring);
    fx.shock(me, reach * 0.66, seg(age, 0.07, 0.5), light);
    // the force, off the boards: thick, bright, thinning as it goes
    let u = seg(age, 0.0, 0.36);
    if u < 1.0 {
        // (it starts clear of the striker's own ring, which is what the picture holds on)
        fx.ring3(
            up(me, 14.0),
            92.0 + (reach * 0.92 - 92.0) * eo(u),
            19.0 * (1.0 - u) + 2.0,
            ring,
            (2.5 * (1.0 - u)).min(1.0),
        );
    }
    // the boards jump: little slabs thrown up where the shock passes
    // (from outside its ring, so none comes to lie on it)
    for i in 0..7u64 {
        let an = (i as f64 + 0.7) * dmath::TAU / 7.0;
        let at = up(polar(me, an, 64.0), 8.0);
        fx.chips(
            at,
            Some(an),
            age,
            0.8,
            2,
            260.0,
            [124.0, 108.0, 146.0],
            31 + 7 * seed + i,
        );
    }
    fx.dust(me, 104.0, seg(age, 0.0, 0.6), 3 + seed);
    for i in 0..7u64 {
        let an = (i as f64 + 0.4) * dmath::TAU / 7.0;
        let u = seg(age, 0.10, 0.62);
        if u > 0.0 {
            fx.puff(
                up(polar(me, an, reach * (0.52 + 0.36 * eo(u))), 10.0 + 10.0 * u),
                24.0,
                super::fx::DUST,
                u,
                60 + i,
            );
        }
    }
    fx.flash(up(me, 90.0), ring, 0.9, reach * 0.7, age);
    fx.glow(up(me, 10.0), 110.0, ring, 0.3 * (1.0 - seg(age, 0.0, 0.25)));
}

/// The Tuba: its great bell rises over its head, rings down onto it and rocks.
fn bell(fx: &mut Fx, me: (f64, f64), brass: V3, age: f64) {
    if !(-0.25..0.5).contains(&age) {
        return;
    }
    let rise = eo(seg(age, -0.25, -0.08));
    let fall = ei(seg(age, -0.08, 0.0));
    let left = 1.0 - ei(seg(age, 0.34, 0.5));
    let h = MID + 40.0 + 58.0 * rise - 34.0 * fall + 60.0 * ei(seg(age, 0.34, 0.5));
    let rock = if age < 0.0 {
        0.0
    } else {
        0.34 * dmath::sin(age * 34.0) * (1.0 - seg(age, 0.0, 0.4))
    };
    // it opens downward, over the ball
    let k = (0.35 + 0.65 * rise) * left.max(0.05);
    let mut b = Tool::new(Place::facing((me.0, me.1 + 6.0, h), rock));
    let q = |x: f64, y: f64| (x * k, y * k);
    b.dot(q(12.0 * dmath::sin(age * 34.0), -8.0), 8.0 * k, mix(brass, INK, 0.35))
        .slab(
            &[
                q(-9.0, 44.0),
                q(9.0, 44.0),
                q(15.0, 30.0),
                q(19.0, 14.0),
                q(38.0, 0.0),
                q(-38.0, 0.0),
                q(-19.0, 14.0),
                q(-15.0, 30.0),
            ],
            brass,
        )
        .metal()
        .slab(
            &[q(-13.0, 36.0), q(-7.0, 40.0), q(-12.0, 14.0), q(-26.0, 5.0)],
            mix(brass, WHITE, 0.55),
        )
        .rod(q(-40.0, 0.0), q(40.0, 0.0), 5.0 * k, mix(brass, WHITE, 0.2))
        .metal()
        .rod(q(-7.0, 48.0), q(7.0, 48.0), 5.0 * k, brass);
    fx.tool(b);
    // the ringing: arcs off both sides of its mouth
    let u = seg(age, 0.0, 0.34);
    if age >= 0.0 && u < 1.0 {
        let at = Place::facing((me.0, me.1 + 6.0, h), 0.0);
        for side in [-1.0, 1.0] {
            for j in 0..3 {
                let r = 52.0 + 14.0 * f64::from(j) + 40.0 * u;
                let pts: Vec<P3> = (0..7)
                    .map(|i| {
                        let an = (f64::from(i) / 6.0 - 0.5) * 0.9;
                        at.point((side * r * dmath::cos(an), 8.0 + r * dmath::sin(an)))
                    })
                    .collect();
                fx.trail(
                    &pts,
                    6.0,
                    mix(brass, WHITE, 0.4),
                    (1.0 - u) * (1.0 - 0.25 * f64::from(j)),
                );
            }
        }
        fx.glow((me.0, me.1, h), 90.0, brass, 0.6 * (1.0 - u));
    }
}

/// The Bagpipes: the tartan bag swells up behind it, straining at its pipes, and bursts.
fn bag(fx: &mut Fx, me: (f64, f64), cloth: V3, stripe: V3, age: f64, t: f64) {
    if (-0.4..0.0).contains(&age) {
        let u = eo(seg(age, -0.4, -0.02));
        let strain = 1.0 + 0.05 * dmath::sin(t * 80.0) * u;
        let (rx, ry) = ((40.0 + 34.0 * u) * strain, (30.0 + 30.0 * u) / strain);
        let mut b = Tool::new(Place::facing((me.0, me.1 - 44.0, MID + 12.0 + 22.0 * u), 0.0));
        let ivory = [240.0, 230.0, 206.0];
        for (x, tilt) in [(-26.0, -10.0), (0.0, 0.0), (24.0, 12.0)] {
            let top = ry + 34.0;
            b.rod((x, ry * 0.5), (x + tilt, top), 4.5, [66.0, 40.0, 40.0]).rod(
                (x + tilt * 0.8, top - 10.0),
                (x + tilt, top),
                6.0,
                ivory,
            );
        }
        b.oval((0.0, 0.0), rx, ry, cloth);
        for i in 0..3 {
            let x = (f64::from(i) - 1.0) * rx * 0.52;
            let y = ry * (1.0 - (x / rx) * (x / rx)).max(0.0).sqrt() * 0.9;
            b.rod((x, -y), (x, y), 3.6, stripe);
        }
        let x = rx * 0.9;
        b.rod((-x, ry * 0.3), (x, ry * 0.3), 1.6, [246.0, 226.0, 120.0]).rod(
            (-x, -ry * 0.35),
            (x, -ry * 0.35),
            1.6,
            [246.0, 226.0, 120.0],
        );
        fx.tool(b);
        fx.glow(up(me, MID + 20.0), 90.0, cloth, 0.3 * u);
    }
    if age >= 0.0 {
        // it bursts: torn cloth, and a gust out of it behind whoever stands there
        let at = (me.0, me.1 - 44.0, MID + 34.0);
        fx.star(behind(at, 90.0), 96.0, stripe, age, 77);
        fx.chips(at, None, age, 0.8, 9, 300.0, cloth, 21);
        fx.chips(at, None, age, 0.8, 6, 260.0, stripe, 22);
        for i in 0..7u64 {
            let an = -dmath::PI * (i as f64 + 0.5) / 7.0;
            let u = seg(age, 0.0, 0.5);
            let gust = up(polar((me.0, me.1 - 30.0), an, 46.0 + 70.0 * eo(u)), MID + 26.0);
            fx.puff(behind(gust, 60.0), 34.0, [228.0, 214.0, 222.0], u, i);
        }
    }
}

/// The Sub-contrabass Sax: a hum too low to hear: rings of it stand in the air one over the other, shaking, and go out.
#[allow(clippy::too_many_arguments)]
fn hum(fx: &mut Fx, me: (f64, f64), reach: f64, col: V3, hi: V3, age: f64, t: f64) {
    for i in 0..4 {
        let from = -0.1 + 0.09 * f64::from(i);
        let u = seg(age, from, from + 0.52);
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let shake = 1.0 + 0.05 * dmath::sin(t * 60.0 + f64::from(i) * 2.0);
        let r = (62.0 + (reach * 0.95 - 62.0) * eo(u)) * shake;
        let h = 8.0 + 26.0 * f64::from(i) + 4.0 * dmath::sin(t * 47.0 + f64::from(i));
        let c = if i % 2 == 0 { col } else { hi };
        fx.ring3(up(me, h), r, 13.0 * (1.0 - u) + 2.0, c, (2.2 * (1.0 - u)).min(1.0));
    }
    // the boards hum with it
    let left = seg(age, -0.1, 0.0) * (1.0 - seg(age, 0.2, 0.7));
    if left > 0.0 {
        let phase = (t * 9.0).fract();
        for i in 0..5 {
            let r = reach * (f64::from(i) + phase) / 5.0;
            fx.light()
                .ring(me, r.max(1.0), 5.0, col, 0.35 * left * (1.0 - r / reach));
        }
        fx.glow(up(me, MID), 110.0, col, 0.45 * left);
    }
}

/// The kit's plunger at `p`, its cup toward `ang`.
pub(super) fn plunger(fx: &mut Flat, p: (f64, f64), ang: f64, look: Look, a: f64) {
    let k = fx.k;
    let (c, s) = (dmath::cos(ang), dmath::sin(ang));
    let at = |x: f64, y: f64| (p.0 + (x * c - y * s) * k, p.1 + (x * s + y * c) * k);
    fx.line(at(-28.0, 0.0), at(-6.0, 0.0), 3.5, look.hi, a);
    fx.poly(
        &[at(-7.0, -9.0), at(4.0, -11.0), at(4.0, 11.0), at(-7.0, 9.0)],
        look.col,
        a,
    );
}

/// Where a lob lands: the middle of the eight it sent, else two squares ahead of the mover.
fn lob_centre(p: &Play, s: &Strike, n: u8) -> Sq {
    centre_of(s, 1, 5, n).unwrap_or_else(|| {
        let d = p.facing;
        Sq::new(
            (s.from.c + 2 * d.dc).clamp(0, n as i8 - 1),
            (s.from.r + 2 * d.dr).clamp(0, n as i8 - 1),
        )
    })
}

/// Lob: lands over heads, and the eight round it go outward.
pub(super) fn lob(fx: &mut Flat, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64) {
    let me = scene.at(s.from);
    let centre = lob_centre(p, s, scene.geo.n);
    let (sx, sy) = scene.geo.tc(f64::from(centre.c), f64::from(centre.r));
    let land = (sx, sy - 6.0 * fx.k);
    let flat = scene.geo.ch / scene.geo.cw;
    let (col, hi) = (look.col, look.hi);
    match look.motif {
        Motif::Pipes => {
            // a pipe blasts up through the floor where it points
            if (-0.2..0.55).contains(&age) {
                let up = if age < 0.0 {
                    eo(seg(age, -0.2, 0.0))
                } else {
                    1.0 - ei(seg(age, 0.3, 0.55))
                };
                let k = fx.k;
                let h = 44.0 * up * k;
                let w = 7.0 * k;
                fx.poly(
                    &[(sx - w, sy), (sx + w, sy), (sx + w, sy - h), (sx - w, sy - h)],
                    col,
                    1.0,
                );
                fx.poly(
                    &[
                        (sx - w, sy - h * 0.6),
                        (sx + w, sy - h * 0.6),
                        (sx + w, sy - h * 0.6 - 4.0 * k),
                        (sx - w, sy - h * 0.6 - 4.0 * k),
                    ],
                    hi,
                    1.0,
                );
                if age >= 0.0 {
                    fx.glow((sx, sy - h), 22.0, WHITE, 1.0 - seg(age, 0.0, 0.4));
                }
            }
        }
        _ => {
            // the flight: from its bell, or batted on from the crowd
            let start = if look.motif == Motif::BeachBall {
                (sx, scene.geo.front() + 60.0 * fx.k)
            } else {
                (me.0, me.1 - 10.0 * fx.k)
            };
            if (-0.62..0.0).contains(&age) {
                let u = seg(age, -0.62, 0.0);
                let mut at = along(start, land, u);
                at.1 -= 120.0 * bump(u) * fx.k;
                match look.motif {
                    Motif::BeachBall => {
                        fx.disc(at, 9.0, WHITE, 1.0);
                        let spin = age * 12.0;
                        for (i, c) in [col, hi, hex(0xffd63c)].into_iter().enumerate() {
                            let a0 = spin + f64::from(i as u32) * dmath::TAU / 3.0;
                            fx.pen.arc(at, 5.0 * fx.k, 6.0 * fx.k, a0, a0 + 1.0, c, 1.0);
                        }
                    }
                    Motif::Drumheads => {
                        fx.disc(at, 8.0, hi, 1.0);
                        fx.ring(at, 8.0, 2.5, col, 1.0);
                    }
                    _ => {
                        fx.disc(at, 7.0, col, 1.0);
                        fx.dot((at.0 - 2.5 * fx.k, at.1 - 2.5 * fx.k), 2.4, hi, 1.0);
                    }
                }
            }
        }
    }
    if (0.0..0.7).contains(&age) {
        let ground = (sx, sy + 4.0 * fx.k);
        // round who it lands on, in its ring colour with a lighter one between (stills #18); on the bare floor, the
        // look's own
        let on = (s.hits.iter().find(|h| h.at == centre).map(|h| h.who)).or_else(|| scene.on(centre, s.t));
        let (ring, light) = on.map_or((col, hi), |f| (scene.ring(f), mix(scene.ring(f), WHITE, 0.45)));
        if look.motif == Motif::Drumheads {
            for k in 0..3 {
                fx.shock(
                    ground,
                    84.0,
                    seg(age, f64::from(k) * 0.12, 0.5 + f64::from(k) * 0.12),
                    if k == 1 { light } else { ring },
                    flat,
                );
            }
        } else {
            fx.shock(ground, 84.0, seg(age, 0.0, 0.55), ring, flat);
        }
        fx.burst(land, 36.0 * bump(seg(age, 0.0, 0.35)), 10, hi, 1.0);
        fx.chips(land, age, 0.6, 14, 9, 140.0, hex(0x8a8a9a));
    }
    if look.motif == Motif::BeachBall && (0.0..0.6).contains(&age) {
        // and the ball bounces away
        let u = seg(age, 0.0, 0.6);
        let at = (sx + 30.0 * u * fx.k, sy - 6.0 * fx.k - 50.0 * bump(u) * fx.k);
        fx.disc(at, 9.0 * (1.0 - 0.4 * u), WHITE, 1.0 - u);
    }
}

/// Throw: the Cello hugs a neighbour and throws it over its head.
pub(super) fn embrace(fx: &mut Flat, scene: &Scene, s: &Strike, look: Look, age: f64, t: f64) {
    let Some(w) = s.thrown.or(s.hits.first().map(|h| h.who)) else {
        return;
    };
    let at0 = s.hits.first().map_or(scene.at(s.from), |h| scene.at(h.at));
    if !(-0.28..0.6).contains(&age) {
        return;
    }
    let p = scene.ball(w, t, at0);
    let k = if age < 0.0 {
        eo(seg(age, -0.28, 0.0))
    } else {
        1.0 - seg(age, 0.15, 0.4)
    };
    if k > 0.0 {
        let r = ring_reach() + 2.5;
        for side in [1.0, -1.0] {
            let (a0, a1) = if side > 0.0 {
                (-1.2, 1.2 - (1.0 - k) * 0.8)
            } else {
                (dmath::PI - 1.2 + (1.0 - k) * 0.8, dmath::PI + 1.2)
            };
            fx.arc(p, r, 4.0, a0, a1, look.col, k);
        }
    }
    if age > 0.0 {
        // its trail through the air
        for j in 1..=6 {
            let tt = t - f64::from(j) * 0.03;
            if tt < t - age {
                break;
            }
            let q = scene.ball(w, tt, at0);
            fx.dot(
                q,
                scene.geo.ball_r() / fx.k * (1.0 - f64::from(j) * 0.13),
                look.hi,
                0.16,
            );
        }
    }
}

/// Swap: trades places, then bumps the other one on.
pub(super) fn swap(fx: &mut Flat, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
    let Some(b) = s.swap.or(s.hits.first().map(|h| h.who)) else {
        return;
    };
    if !(-0.1..0.8).contains(&age) {
        return;
    }
    let me = scene.at(s.from);
    let them = s.hits.first().map_or(me, |h| scene.at(h.at));
    let a = bump(seg(age, -0.1, 0.8));
    let k = fx.k;
    match look.motif {
        Motif::Twelfth => {
            // a jump of a twelfth: notes along the arc between the two squares
            for j in 0..5 {
                let q = f64::from(j) / 4.0;
                let mut at = along(me, them, q);
                at.1 -= 34.0 * bump(q) * k;
                fx.note(at, 9.0, if j % 2 == 0 { look.hi } else { look.col }, a);
            }
        }
        _ => {
            // white feathers swirl round the swan as it glides over
            let c = scene.ball(p.who, t, me);
            for j in 0..6 {
                let an = t * 6.0 + f64::from(j) * 1.05;
                let at = (c.0 + dmath::cos(an) * 26.0 * k, c.1 + dmath::sin(an) * 14.0 * k);
                fx.pen.ellipse(at, 6.0 * k, 3.0 * k, INK, a);
                fx.pen.ellipse(at, 5.0 * k, 2.0 * k, look.col, a);
                fx.dot(at, 1.2, look.hi, a);
            }
        }
    }
    // the kit's swap rings round the one it traded with
    let c = scene.ball(b, t, them);
    for j in 0..6 {
        let an = t * 10.0 + f64::from(j) * 1.05;
        let at = (c.0 + dmath::cos(an) * 28.0 * k, c.1 + dmath::sin(an) * 18.0 * k);
        fx.pen.ring(at, 3.5 * k, 2.0 * k, look.hi, a * 0.8);
    }
}

/// Spin: the eight squares round it turn a notch.
pub(super) fn spin(fx: &mut Flat, scene: &Scene, s: &Strike, look: Look, age: f64, t: f64) {
    if !(-0.45..0.65).contains(&age) {
        return;
    }
    let (x, y) = scene.geo.tc(f64::from(s.from.c), f64::from(s.from.r));
    let a = seg(age, -0.45, -0.25) * (1.0 - seg(age, 0.4, 0.65));
    // which way: from the first hit's move round the middle
    let cw = s.hits.first().is_none_or(|h| {
        let (vc, vr) = (i32::from(h.at.c - s.from.c), i32::from(h.at.r - s.from.r));
        h.dir.is_none_or(|d| vc * i32::from(d.dr) - vr * i32::from(d.dc) >= 0)
    });
    let turn = if cw { 1.0 } else { -1.0 } * dmath::TAU / 8.0 * eo(seg(age, -0.25, 0.25));
    let (rx, ry) = (scene.geo.cw * 1.45, scene.geo.ch * 1.45);
    if look.motif == Motif::Record {
        // the kit's record turning under the eight squares
        fx.pen.ellipse((x, y), rx + 2.5 * fx.k, ry + 2.5 * fx.k, INK, a);
        fx.pen.ellipse((x, y), rx, ry, hex(0x141418), a * 0.9);
        for i in 1..6 {
            let q = 0.3 + f64::from(i) * 0.12;
            ellipse_ring(fx, (x, y), rx * q, ry * q, 1.2, hex(0x2e2e3a), a, 0.0, dmath::TAU);
        }
        fx.pen.ellipse((x, y), rx * 0.26, ry * 0.26, look.col, a);
    }
    let rot = turn;
    for i in 0..3 {
        let a0 = rot + f64::from(i) * dmath::TAU / 3.0;
        let (q, w, c) = if look.motif == Motif::Record {
            (0.84, 3.2, look.hi)
        } else {
            (0.95, 2.4, look.col)
        };
        ellipse_ring(fx, (x, y), rx * q, ry * q, w, c, a, a0, a0 + 0.75);
        if look.motif == Motif::LiveWire {
            // the live wire crackles between
            let a1 = a0 + 0.75;
            for j in 0..6 {
                let an = a1 + f64::from(j) * 0.2;
                let jit = if j % 2 == 0 { 1.0 } else { 0.82 } + 0.05 * dmath::sin(t * 80.0 + f64::from(j));
                let an2 = an + 0.2;
                let jit2 = if j % 2 == 0 { 0.82 } else { 1.0 };
                fx.thin(
                    (x + dmath::cos(an) * rx * jit, y + dmath::sin(an) * ry * jit),
                    (x + dmath::cos(an2) * rx * jit2, y + dmath::sin(an2) * ry * jit2),
                    1.6,
                    look.hi,
                    a,
                );
            }
        }
        let end = a0 + 0.75;
        let tip = (x + dmath::cos(end) * rx * q, y + dmath::sin(end) * ry * q);
        let tan = end + dmath::PI / 2.0 * if cw { 1.0 } else { -1.0 };
        let k = fx.k;
        fx.poly(
            &[
                polar(tip, tan, 9.0 * k),
                polar(tip, end, 6.0 * k),
                polar(tip, end + dmath::PI, 6.0 * k),
            ],
            c,
            a,
        );
    }
}

/// A ring flattened to `rx` by `ry`, from angle `a0` to `a1`.
#[allow(clippy::too_many_arguments)]
pub(super) fn ellipse_ring(fx: &mut Flat, c: (f64, f64), rx: f64, ry: f64, w: f64, col: V3, a: f64, a0: f64, a1: f64) {
    let n = (((a1 - a0).abs() / dmath::TAU) * 40.0).ceil().max(2.0) as u32;
    let pts: Vec<(f64, f64)> = (0..=n)
        .map(|i| {
            let an = lerp(a0, a1, f64::from(i) / f64::from(n));
            (c.0 + dmath::cos(an) * rx, c.1 + dmath::sin(an) * ry)
        })
        .collect();
    fx.path(&pts, w, col, a);
}

/// Crack: cracks squares that fall in on the next turn's one.
pub(super) fn crack(fx: &mut Flat, scene: &Scene, s: &Strike, look: Look, age: f64) {
    let me = scene.at(s.from);
    let k = fx.k;
    for (i, q) in s.cracked.iter().enumerate() {
        let (cx, cy) = scene.geo.tc(f64::from(q.c), f64::from(q.r));
        let seed = (q.c as u64) * 3 + q.r as u64;
        match look.motif {
            Motif::Drill => {
                // the drill bit spins down into the square
                if (-0.35..0.1).contains(&age) {
                    let u = ei(seg(age, -0.35, 0.0));
                    let tip = (cx, cy - 60.0 * (1.0 - u) * k);
                    let turn = age * 40.0;
                    let w = 7.0 * k;
                    fx.poly(
                        &[(tip.0 - w, tip.1 - 22.0 * k), (tip.0 + w, tip.1 - 22.0 * k), tip],
                        look.col,
                        1.0,
                    );
                    for j in 0..3 {
                        let y = tip.1 - (6.0 + 6.0 * f64::from(j)) * k;
                        let half = w * 0.7;
                        let sh = dmath::sin(turn + f64::from(j)) * half;
                        fx.thin(
                            (tip.0 - half, y + 2.0 * k),
                            (tip.0 + sh, y - 2.0 * k),
                            1.6,
                            look.hi,
                            1.0,
                        );
                    }
                }
            }
            Motif::Kettles => {
                // a big soft mallet on each of the two at once
                if (-0.22..0.08).contains(&age) {
                    let u = ei(seg(age, -0.22, 0.0));
                    let head = (cx, cy - 70.0 * (1.0 - u) * k - 6.0 * k);
                    fx.line((head.0 - 26.0 * k, head.1 - 30.0 * k), head, 3.0, look.col, 1.0);
                    fx.disc(head, 9.0, look.hi, 1.0);
                }
            }
            _ => {
                // the mallet runs over to the far square
                if (-0.45..0.05).contains(&age) {
                    let u = seg(age, -0.45, 0.0);
                    let hop = (u * 3.0).fract();
                    let mut at = along(me, (cx, cy - 6.0 * k), u);
                    at.1 -= 20.0 * bump(hop) * k;
                    fx.line((at.0 + 18.0 * k, at.1 - 22.0 * k), at, 3.0, look.col, 1.0);
                    fx.disc(at, 6.0, look.hi, 1.0);
                }
            }
        }
        if (0.0..0.35).contains(&age) {
            fx.burst((cx, cy - 4.0 * k), 26.0 * bump(seg(age, 0.0, 0.35)), 8, WHITE, 1.0);
            fx.chips((cx, cy), age, 0.35, 8, seed + i as u64, 80.0, hex(0x8a7a6a));
        }
    }
}

/// Wall: a wall for two turns that shoves its neighbours 1 as it goes up (the floor draws the wall itself; this is
/// its going up).
pub(super) fn wall(fx: &mut Flat, scene: &Scene, s: &Strike, look: Look, age: f64, t: f64) {
    let k = fx.k;
    let n = s.walls.len().max(1) as f64;
    for (i, q) in s.walls.iter().enumerate() {
        let (cx, cy) = scene.geo.tc(f64::from(q.c), f64::from(q.r));
        match look.motif {
            Motif::Keys => {
                // the notes rise off the keys
                for j in 0..3 {
                    let u = seg(age, -0.3 + f64::from(j) * 0.06, 0.05 + f64::from(j) * 0.06);
                    if u > 0.0 && u < 1.0 {
                        fx.note(
                            (cx - 10.0 * k + f64::from(j) * 10.0 * k, cy - 30.0 * k - 30.0 * u * k),
                            9.0,
                            look.hi,
                            1.0 - u,
                        );
                    }
                }
            }
            Motif::Strings => {
                // a glissando runs along the strings
                let u = seg(age, -0.1, 0.4) * n - i as f64;
                if u > 0.0 && u < 1.0 {
                    fx.star((cx, cy - 20.0 * k - 16.0 * u * k), 12.0 * bump(u), 4, look.hi, 1.0);
                    fx.glow((cx, cy - 20.0 * k), 16.0, look.col, bump(u));
                }
            }
            _ => {
                // the pads pop up with a boing
                let u = seg(age, -0.05, 0.4);
                if u > 0.0 && u < 1.0 {
                    fx.shock((cx, cy + 2.0 * k), 34.0, u, look.hi, scene.geo.ch / scene.geo.cw);
                    let bob = dmath::sin(t * 30.0) * 3.0 * (1.0 - u) * k;
                    fx.dot((cx, cy - 40.0 * k + bob), 3.0, look.col, 1.0 - u);
                }
            }
        }
    }
}

/// Sticky: the plunger flies on, or the spotlight's afterglow settles on them.
pub(super) fn sticky(fx: &mut Flat, scene: &Scene, s: &Strike, look: Look, age: f64, t: f64) {
    let Some((on, d)) = s.stuck else {
        return;
    };
    let me = scene.at(s.from);
    let b = scene.ball(on, t, me);
    let (dx, dy) = (f64::from(d.dc), f64::from(d.dr));
    let r = scene.geo.ball_r();
    if look.motif == Motif::Plunger {
        if (-0.3..0.0).contains(&age) {
            let u = seg(age, -0.3, 0.0);
            let to = (b.0 - dx * (r + 4.0), b.1 - dy * (r + 4.0) * 0.8);
            plunger(fx, along(me, to, u), dmath::atan2(dy, dx), look, 1.0);
        }
    } else if (-0.4..0.4).contains(&age) {
        let ang = angle(me, b);
        fx.cone(
            polar(me, ang, 14.0),
            ang,
            dist(me, b),
            0.3,
            look.col,
            seg(age, -0.4, 0.2),
            4,
        );
        if age >= 0.0 {
            fx.glow(b, 30.0, look.col, 1.0 - seg(age, 0.0, 0.4));
            fx.ring(b, ring_reach() + 2.5, 2.5, scene.ring(on), 1.0 - seg(age, 0.0, 0.4));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::fighters::Fighters;
    use super::super::geo::Geo;
    use super::super::powers::Powers;
    use super::super::tests::{every_kit, flat_ball, flat_powers, matches};
    use super::*;
    use crate::img::Rgb8;
    use bf_stagedive::kit::Shape;
    use bf_stagedive::record::Match;

    /// The powers alone at `t` on a black frame of the whole stage, every fighter in one colour, fighter `f`'s ring
    /// in `mine` and every other's in `others`.
    fn drawn(m: &Match, t: f64, f: usize, mine: V3, others: V3) -> Rgb8 {
        let geo = Geo::new(m.stage);
        let (pw, fs) = (Powers::new(m, &geo), Fighters::new(m, &geo));
        let cols = vec![[250.0, 20.0, 200.0]; m.fighters.len()];
        let rings: Vec<V3> = (0..m.fighters.len())
            .map(|g| if g == f { mine } else { others })
            .collect();
        flat_powers(m, (&pw, &fs), t, &cols, &rings).0
    }

    /// The pixels drawn in fighter `f`'s ring colour at `t` (those that change when only its ring colour changes),
    /// all of them and those inside the ball `ball`.
    fn in_ring_colour(m: &Match, f: usize, t: f64, ball: Option<((f64, f64), f64)>) -> (usize, usize) {
        let other = [40.0, 230.0, 60.0];
        let (a, b) = (
            drawn(m, t, f, [30.0, 90.0, 250.0], other),
            drawn(m, t, f, [250.0, 150.0, 30.0], other),
        );
        let (mut all, mut on) = (0, 0);
        for y in 0..a.h {
            for x in 0..a.w {
                if a.px(x, y) != b.px(x, y) {
                    all += 1;
                    on += usize::from(ball.is_some_and(|((bx, by), r)| {
                        let (dx, dy) = (x as f64 + 0.5 - bx, y as f64 + 0.5 - by);
                        dx * dx + dy * dy <= r * r
                    }));
                }
            }
        }
        (all, on)
    }

    /// Stills #18 (BRASS WALL, FFA 39.6): a stomp's rings go out round the mover in its ring colour, not in its
    /// look's own colours, which could say it is on another side, nor in the other fighters' ring colour; and
    /// (round 3) they set off from its foot whole round it: its ring colour shows over its own ball.
    #[test]
    fn a_stomps_rings_take_the_movers_ring_colour() {
        let (ring, other) = ([30.0, 90.0, 250.0], [40.0, 230.0, 60.0]);
        // of colour `c`, at any cover over the black (the rings fade as they go out)
        let near = |p: &[u8], c: V3| {
            let top = p.iter().copied().max().map_or(0.0, f64::from);
            let ctop = c.iter().copied().fold(1.0, f64::max);
            top >= 40.0 && (0..3).all(|k| (f64::from(p[k]) / top - c[k] / ctop).abs() < 0.12)
        };
        let mut seen = 0;
        for m in every_kit().iter().chain(matches()) {
            let fs = Fighters::new(m, &Geo::new(m.stage));
            let pw = Powers::new(m, &Geo::new(m.stage));
            for p in pw.plays().iter().filter(|p| p.special.is_none()) {
                let Some(look) = p.look.filter(|l| l.motif.shape() == Shape::Stomp) else {
                    continue;
                };
                for s in p.strikes.iter().take(1) {
                    let img = drawn(m, s.t + 0.25, p.who, ring, other);
                    let (mut ringed, mut looks, mut others) = (0, 0, 0);
                    for q in img.data.chunks(3) {
                        ringed += usize::from(near(q, ring));
                        looks += usize::from(near(q, look.col) || near(q, look.hi));
                        others += usize::from(near(q, other));
                    }
                    // (the look's own chips may fly off it)
                    assert!(
                        ringed > 40 && looks * 10 < ringed && others * 10 < ringed,
                        "{:?} at {:.2}: {ringed} px of the mover's ring colour, {looks} of the look's own, {others} \
                         of the others' ring colour",
                        look.motif,
                        s.t
                    );
                    // as they set off, over the mover's own ball
                    let early = s.t + 0.06;
                    let me = fs
                        .ball(p.who, early)
                        .filter(|_| !fs.diving(p.who, early))
                        .map(flat_ball);
                    let (_, on) = in_ring_colour(m, p.who, early, me);
                    assert!(
                        me.is_none() || on > 0,
                        "{:?} at {:.2}: its rings broken round the mover",
                        look.motif,
                        s.t
                    );
                    seen += 1;
                }
            }
        }
        assert!(seen >= 3, "{seen} stomps seen");
    }

    /// Stills #18, round 3: a lob landing on a fighter goes out round it in that fighter's ring colour (on the bare
    /// floor, in the look's own).
    #[test]
    fn a_lob_landing_on_a_fighter_takes_its_ring_colour() {
        let mut seen = 0;
        for m in every_kit().iter().chain(matches()) {
            let geo = Geo::new(m.stage);
            let (pw, fs) = (Powers::new(m, &geo), Fighters::new(m, &geo));
            let rings = vec![[200.0; 3]; m.fighters.len()];
            let scene = Scene {
                geo: &geo,
                fighters: &fs,
                colors: &rings,
                rings: &rings,
            };
            for p in pw.plays().iter().filter(|p| p.special.is_none()) {
                if !p.look.is_some_and(|l| l.motif.shape() == Shape::Lob) {
                    continue;
                }
                for s in &p.strikes {
                    let centre = lob_centre(p, s, geo.n);
                    let on = (s.hits.iter().find(|h| h.at == centre).map(|h| h.who)).or_else(|| scene.on(centre, s.t));
                    let Some(f) = on else { continue };
                    let (all, _) = in_ring_colour(m, f, s.t + 0.15, None);
                    assert!(
                        all > 40,
                        "a lob at {:.2}: {all} px in the ring colour of who it lands on",
                        s.t
                    );
                    seen += 1;
                }
            }
        }
        assert!(seen >= 1, "{seen} lobs landing on a fighter seen");
    }
}
