//! The fourteen shapes' drawings of a fighter's own power (the kit's `powers7`, `powers9` and `FX9`): how each one
//! travels and lands, with the fighter's own [`Motif`] and colours on it. A strike is read back from the record by
//! [`super::powers`]; here it is only drawn.

use bf_core::dmath;
use bf_stagedive::kit::Shape;
use bf_stagedive::stage::{Dir, Sq};

use super::fx::{Fx, WHITE, along, angle, bump, dist, ei, eo, lerp, polar, seg};
use super::pen::{INK, mix};
use super::powers::{Hit, Look, Motif, Play, Pop, Scene, Strike, centre_of, fan_main, hex, links, main_dir};
use crate::camera::V3;

/// A sticky popping: a star, and the plunger (or the afterglow) flying off.
pub(super) fn draw_pop(fx: &mut Fx, scene: &Scene, pop: &Pop, t: f64) {
    let age = t - pop.t;
    if !(0.0..0.5).contains(&age) {
        return;
    }
    let at = scene.at(pop.at);
    let d = pop.dir.map_or((0.0, 1.0), |d| (f64::from(d.dc), f64::from(d.dr)));
    let look = pop.look.unwrap_or(Look {
        motif: Motif::Plunger,
        col: hex(0xe83a4a),
        hi: hex(0xc8a070),
    });
    fx.star(
        (at.0 - d.0 * 12.0, at.1),
        30.0 * bump(seg(age, 0.0, 0.3)),
        9,
        WHITE,
        1.0,
    );
    let a = 1.0 - seg(age, 0.3, 0.5);
    let p = (
        at.0 - d.0 * (scene.geo.ball_r() + 4.0 + 90.0 * age),
        at.1 - 40.0 * age + 160.0 * age * age,
    );
    if look.motif == Motif::Plunger {
        plunger(fx, p, dmath::atan2(d.1, d.0) + age * 14.0, look, a);
    } else {
        fx.glow(p, 18.0, look.col, a);
        fx.disc(p, 5.0, look.hi, a);
    }
}

/// The kit's plunger at `p`, its cup toward `ang`.
fn plunger(fx: &mut Fx, p: (f64, f64), ang: f64, look: Look, a: f64) {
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

/// How long before its strike a motif's drawing starts (what flies to the target, winds up or swells).
pub(super) fn lead(motif: Motif) -> f64 {
    use Motif::*;
    match motif {
        Blasts | Pads => 0.05,
        Lightning => 0.06,
        Hum | Rests | Strings | Swan | Twelfth => 0.1,
        Lever | Piercing => 0.12,
        BowBlade | Flame | Lance => 0.14,
        Paradiddle | Rake => 0.15,
        Endpin | Foghorn | Pipes | Steamroller | Walking => 0.2,
        Kettles => 0.22,
        Bell => 0.25,
        Embrace => 0.28,
        Cables | Hammer | Keys | Pick | Plunger | Wings => 0.3,
        Bellows | Serpent | UBend => 0.32,
        Drill | Hornets | WreckingBall => 0.35,
        Tiptoe | Triad => 0.36,
        Afterglow | Bag | TuningA => 0.4,
        Echo | LiveWire | Mallets | Record => 0.45,
        Cobra | Surf => 0.5,
        BeachBall | Drumheads | Shell => 0.62,
    }
}

/// One strike of a fighter's own power in its own look, its lead-in ([`lead`]) starting no earlier than the mover
/// came onto the square it strikes from ([`Strike::age`]).
pub(super) fn draw_strike(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, t: f64) {
    let Some(look) = p.look else {
        return;
    };
    let age = s.age(t, lead(look.motif));
    if !(-0.9..1.3).contains(&age) {
        return;
    }
    match look.motif.shape() {
        Shape::Shove => shove(fx, scene, p, s, look, age, t),
        Shape::Stomp => stomp(fx, scene, p, s, look, age, t),
        Shape::Pierce => pierce(fx, scene, p, s, look, age, t),
        Shape::Lob => lob(fx, scene, p, s, look, age),
        Shape::Fan => fan(fx, scene, p, s, look, age, t),
        Shape::Chain => chain(fx, scene, s, look, age, t),
        Shape::Hook => hook(fx, scene, p, s, look, age, t),
        Shape::Throw => embrace(fx, scene, s, look, age, t),
        Shape::Swap => swap(fx, scene, p, s, look, age, t),
        Shape::Spin => spin(fx, scene, s, look, age, t),
        Shape::Crack => crack(fx, scene, s, look, age),
        Shape::Wall => wall(fx, scene, s, look, age, t),
        Shape::Slick => surf(fx, scene, s, look, age),
        Shape::Sticky => sticky(fx, scene, s, look, age, t),
    }
}

/// A star burst round every fighter a strike hit, as it lands (its middle clear, so who was hit shows).
pub(super) fn impact(fx: &mut Fx, scene: &Scene, s: &Strike, age: f64, col: V3) {
    if !(0.0..0.35).contains(&age) {
        return;
    }
    for h in &s.hits {
        fx.burst(scene.at(h.at), 24.0 * bump(seg(age, 0.0, 0.33)), 8, col, 1.0);
    }
}

/// Shove: the first one in a line goes straight away. What travels is the fighter's own.
fn shove(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
    let me = scene.at(s.from);
    let d = main_dir(p, s);
    let target = s.hits.first().map_or(scene.ahead(s.from, d, 1.6), |h| scene.at(h.at));
    let ang = angle(me, target);
    let len = dist(me, target);
    let (col, hi) = (look.col, look.hi);
    match look.motif {
        Motif::Blasts => {
            fx.cone(
                polar(me, ang, 14.0),
                ang,
                len + 26.0,
                0.34,
                col,
                seg(age, -0.04, 0.4),
                4,
            );
        }
        Motif::Hammer => {
            // out spinning, then back to its hand
            let pos = if age < 0.0 {
                along(me, target, eo(seg(age, -0.3, 0.0)))
            } else {
                along(target, me, ei(seg(age, 0.05, 0.45)))
            };
            if (-0.3..0.45).contains(&age) {
                let spin = age * 24.0;
                let head = polar(pos, spin, 9.0 * fx.k);
                let tail = polar(pos, spin + dmath::PI, 9.0 * fx.k);
                fx.line(tail, pos, 3.0, hi, 1.0);
                let (c, sn) = (dmath::cos(spin), dmath::sin(spin));
                let k = fx.k;
                let at = |x: f64, y: f64| (head.0 + (x * c - y * sn) * k, head.1 + (x * sn + y * c) * k);
                fx.poly(&[at(-4.0, -7.0), at(4.0, -7.0), at(4.0, 7.0), at(-4.0, 7.0)], col, 1.0);
            }
        }
        Motif::Echo => {
            // up to the LED wall and back down on the target when it hits from behind
            let ahead = s.hits.first().is_some_and(|h| {
                let (vc, vr) = (h.at.c - s.from.c, h.at.r - s.from.r);
                let straight = vc == 0 || vr == 0 || vc.abs() == vr.abs();
                let d = h.dir.unwrap_or(d);
                straight && i32::from(vc) * i32::from(d.dc) + i32::from(vr) * i32::from(d.dr) > 0
            });
            let pts = if ahead || s.hits.is_empty() {
                vec![me, target]
            } else {
                let wall = |x: f64| (x, scene.geo.y0 - 4.0 * fx.k);
                vec![me, wall(me.0), wall(target.0), target]
            };
            let u = seg(age, -0.45, 0.0);
            if age < 0.25 {
                let fade = 1.0 - seg(age, 0.0, 0.25);
                for j in 0..3 {
                    let q = u - f64::from(j) * 0.08;
                    if q <= 0.0 {
                        continue;
                    }
                    let (at, a2) = along_path(&pts, q);
                    fx.arc(
                        at,
                        9.0 + 3.0 * f64::from(j),
                        3.0,
                        a2 - 0.8,
                        a2 + 0.8,
                        col,
                        fade * (1.0 - 0.25 * f64::from(j)),
                    );
                }
                if pts.len() > 2 {
                    let (bounce, _) = along_path(&pts, 0.45);
                    if u > 0.35 && u < 0.7 {
                        fx.star(bounce, 18.0 * bump(seg(u, 0.35, 0.7)), 6, hi, 1.0);
                    }
                }
            }
        }
        Motif::Cobra => {
            // round its corner when the target is off its line
            let pts = match s.hits.first() {
                Some(h) => cobra_path(scene, s.from, h),
                None => vec![me, target],
            };
            if (-0.5..0.35).contains(&age) {
                let (u, fade) = (seg(age, -0.5, 0.0), 1.0 - seg(age, 0.1, 0.35));
                for j in (0..12).rev() {
                    let q = u - f64::from(j) * 0.045;
                    if q < 0.0 {
                        continue;
                    }
                    let (at, a2) = along_path(&pts, q.min(1.0));
                    let w = dmath::sin(q * 9.0) * 6.0 * (1.0 - q * 0.7) * fx.k;
                    let at = polar(at, a2 + dmath::PI / 2.0, w);
                    let sz = if j == 0 { 8.0 } else { 6.0 - f64::from(j) * 0.3 } * fx.k;
                    let diamond = [
                        (at.0, at.1 - sz),
                        (at.0 + sz * 0.8, at.1),
                        (at.0, at.1 + sz),
                        (at.0 - sz * 0.8, at.1),
                    ];
                    fx.poly(&diamond, if j == 0 { hi } else { col }, fade);
                }
            }
            if (0.0..0.35).contains(&age) {
                fx.chips(target, age, 0.35, 12, 3, 120.0, col);
            }
        }
        Motif::Piercing => {
            // the tiny note runs the whole line
            let end = scene.ahead(s.from, d, to_edge(s.from, d, scene.geo.n));
            if (-0.12..0.3).contains(&age) {
                let u = eo(seg(age, -0.12, 0.0));
                let a = 1.0 - seg(age, 0.1, 0.3);
                let tip = along(me, end, u);
                fx.line(me, tip, 1.6, hi, a);
                fx.thin(me, tip, 0.8, WHITE, a);
                fx.note((tip.0, tip.1 - 4.0 * fx.k), 10.0, col, a);
            }
        }
        Motif::Endpin => {
            // the endpin plants, then a short thrust
            if (-0.2..0.7).contains(&age) {
                let a = 1.0 - seg(age, 0.4, 0.7);
                let down = eo(seg(age, -0.2, 0.0));
                let foot = (me.0, me.1 + scene.geo.ball_r() * (0.6 + 0.8 * down));
                fx.line((me.0, me.1 + scene.geo.ball_r() * 0.5), foot, 2.5, hi, a);
                fx.disc(foot, 2.0, col, a);
                if age >= 0.0 {
                    fx.chips(foot, age, 0.4, 8, 5, 50.0, col);
                }
            }
            fx.cone(
                polar(me, ang, 12.0),
                ang,
                len + 12.0,
                0.25,
                col,
                seg(age, -0.04, 0.35),
                3,
            );
        }
        Motif::Tiptoe => {
            // three small hops toward it, then a puff
            if (-0.36..0.0).contains(&age) {
                for i in 0..3 {
                    let q = seg(age, -0.36 + f64::from(i) * 0.1, -0.26 + f64::from(i) * 0.1);
                    if q > 0.0 && q < 1.0 {
                        let at = along(me, target, (f64::from(i) + q) / 3.5);
                        fx.disc((at.0, at.1 - 8.0 * bump(q) * fx.k), 3.0, col, 1.0);
                    }
                }
            }
            fx.cone(
                polar(target, ang + dmath::PI, 16.0),
                ang,
                22.0,
                0.6,
                hi,
                seg(age, 0.0, 0.3),
                2,
            );
        }
        Motif::WreckingBall => {
            // swung from behind on its chain
            if (-0.35..0.3).contains(&age) {
                let back = polar(me, ang + dmath::PI, 24.0 * fx.k);
                let u = if age < 0.0 {
                    ei(seg(age, -0.35, 0.0))
                } else {
                    1.0 - 0.3 * bump(seg(age, 0.0, 0.3))
                };
                let mut ball = along(back, target, u);
                ball.1 -= 28.0 * bump(u) * fx.k;
                let a = 1.0 - seg(age, 0.15, 0.3);
                fx.line(me, ball, 2.0, hi, a);
                fx.disc(ball, 8.0, col, a);
                fx.dot((ball.0 - 2.5 * fx.k, ball.1 - 2.5 * fx.k), 2.0, hi, a);
            }
        }
        Motif::Rests => {
            // a bow slash on it; the slash after a rest is twice as big
            let rested = s.hits.first().is_some_and(|h| h.len >= 3);
            fx.crescent(target, ang - 0.5, 20.0, col, seg(age, -0.1, 0.3), 2.2);
            if rested {
                fx.crescent(target, ang + 0.6, 30.0, hi, seg(age, -0.04, 0.4), 2.6);
            }
        }
        Motif::Walking => {
            // walks on: its strings shake in front as it steps, pushing along
            for (i, sq) in s.mover_path.iter().enumerate().skip(1) {
                let at = scene.at(*sq);
                fx.shock(
                    (at.0, at.1 + 8.0),
                    26.0,
                    seg(age, f64::from(i as u32) * 0.06, 0.3 + f64::from(i as u32) * 0.06),
                    col,
                    0.4,
                );
            }
            if (-0.2..0.35).contains(&age) {
                let a = 1.0 - seg(age, 0.15, 0.35);
                let n = polar((0.0, 0.0), ang + dmath::PI / 2.0, 1.0);
                for i in 0..4 {
                    let off = (f64::from(i) - 1.5) * 4.0 * fx.k;
                    let wob = dmath::sin(t * 60.0 + f64::from(i)) * 2.0 * fx.k;
                    let p0 = polar((me.0 + n.0 * off, me.1 + n.1 * off), ang, 14.0 * fx.k);
                    let p1 = polar(
                        (me.0 + n.0 * (off + wob), me.1 + n.1 * (off + wob)),
                        ang,
                        (14.0 + 18.0) * fx.k,
                    );
                    fx.thin(p0, p1, 1.4, hi, a);
                }
            }
            fx.cone(polar(me, ang, 16.0), ang, len + 16.0, 0.4, col, seg(age, -0.04, 0.4), 3);
        }
        Motif::Lever => {
            // the piston punch
            let out = if age < 0.0 {
                eo(seg(age, -0.12, 0.0))
            } else {
                1.0 - ei(seg(age, 0.1, 0.4))
            };
            if out > 0.0 && (-0.12..0.4).contains(&age) {
                let r0 = scene.geo.ball_r();
                let a0 = polar(me, ang, r0);
                let tip = polar(me, ang, r0 + (len - r0 - 4.0 * fx.k).max(0.0) * out);
                fx.line(a0, tip, 9.0, col, 1.0);
                fx.thin(a0, tip, 2.0, hi, 1.0);
                fx.disc(tip, 8.0, hi, 1.0);
            }
        }
        Motif::Pick => {
            // the pick flicked spinning along the diagonal
            if (-0.3..0.0).contains(&age) {
                let u = eo(seg(age, -0.3, 0.0));
                let at = along(me, target, u);
                let spin = age * 30.0;
                let k = fx.k;
                let tri: Vec<(f64, f64)> = (0..3)
                    .map(|i| polar(at, spin + f64::from(i) * dmath::TAU / 3.0, 7.0 * k))
                    .collect();
                fx.poly(&tri, col, 1.0);
            }
        }
        Motif::Paradiddle => {
            // a stick comes down on it
            if (-0.15..0.12).contains(&age) {
                let u = ei(seg(age, -0.15, 0.0));
                let k = fx.k;
                let butt = (target.0 + 26.0 * k, target.1 - 30.0 * k);
                let swing = lerp(-1.2, 0.0, u);
                let tip = polar(
                    butt,
                    dmath::atan2(target.1 - butt.1, target.0 - butt.0) + swing,
                    30.0 * k,
                );
                fx.line(butt, tip, 3.0, col, 1.0 - seg(age, 0.04, 0.12));
                fx.disc(tip, 2.5, hi, 1.0 - seg(age, 0.04, 0.12));
            }
        }
        Motif::Steamroller => {
            // rolls in: dust behind it and a boom where it meets
            if let (Some(&a0), Some(&a1)) = (s.mover_path.first(), s.mover_path.last()) {
                let (p0, p1) = (scene.at(a0), scene.at(a1));
                for i in 0..5u32 {
                    let at = along(p0, p1, f64::from(i) / 4.0);
                    fx.chips((at.0, at.1 + 10.0 * fx.k), age + 0.2, 0.6, 3, u64::from(i), 40.0, hi);
                }
            }
            // the boom goes out round who it meets, in its ring colour
            let boom = s.hits.first().map_or(col, |h| scene.ring(h.who));
            fx.shock((target.0, target.1 + 6.0), 50.0, seg(age, 0.0, 0.5), boom, 0.6);
            fx.shock((target.0, target.1 + 6.0), 30.0, seg(age, 0.05, 0.45), WHITE, 0.6);
        }
        _ => {}
    }
    impact(fx, scene, s, age, WHITE);
}

/// The point `u` of the way along the line through `pts`, and the line's angle there.
pub(super) fn along_path(pts: &[(f64, f64)], u: f64) -> ((f64, f64), f64) {
    let total: f64 = pts.windows(2).map(|w| dist(w[0], w[1])).sum();
    let mut left = total * u.clamp(0.0, 1.0);
    for w in pts.windows(2) {
        let l = dist(w[0], w[1]);
        if left <= l || l <= 0.0 {
            let q = if l > 0.0 { left / l } else { 0.0 };
            return (along(w[0], w[1], q), angle(w[0], w[1]));
        }
        left -= l;
    }
    match pts {
        [.., a, b] => (*b, angle(*a, *b)),
        [a] => (*a, 0.0),
        [] => ((0.0, 0.0), 0.0),
    }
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

/// Stomp: everyone round it goes outward, friends too. Its rings go out from the mover's foot in the mover's ring
/// colour, a lighter one between (stills #18), whole round it; the bell and the bag are its look's own.
fn stomp(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
    let me = scene.at(s.from);
    let (ring, light) = (scene.ring(p.who), mix(scene.ring(p.who), WHITE, 0.45));
    let foot = (me.0, me.1 + scene.geo.ball_r() * 0.45 + 6.0 * fx.k);
    let mid = scene.ball(p.who, t, me);
    let reach = p.reach_hint.clamp(1.0, 2.0);
    let big = (reach + 0.6) * scene.geo.cw / fx.k;
    let sy = scene.geo.ch / scene.geo.cw;
    match look.motif {
        Motif::Bell => {
            if (-0.25..0.15).contains(&age) {
                // the bell rises over its head, then rings down
                let u = eo(seg(age, -0.25, 0.0));
                let a = 1.0 - seg(age, 0.0, 0.15);
                let k = fx.k;
                let top = (me.0, me.1 - (24.0 + 8.0 * u) * k);
                fx.poly(
                    &[
                        (top.0 - 4.0 * k, top.1 - 6.0 * k),
                        (top.0 + 4.0 * k, top.1 - 6.0 * k),
                        (top.0 + 12.0 * k, top.1 + 6.0 * k),
                        (top.0 - 12.0 * k, top.1 + 6.0 * k),
                    ],
                    look.col,
                    a,
                );
            }
            fx.shock_from(mid, foot, big, seg(age, 0.0, 0.5), ring, sy);
            fx.shock_from(mid, foot, big * 0.6, seg(age, 0.05, 0.45), light, sy);
        }
        Motif::Bag => {
            // the bag swells round it, then bursts
            if (-0.4..0.02).contains(&age) {
                let u = eo(seg(age, -0.4, 0.0));
                let r = scene.geo.ball_r() / fx.k + 6.0 + 10.0 * u;
                fx.disc(me, r, look.col, 0.55);
                for i in 0..3 {
                    let x = (f64::from(i) - 1.0) * r * 0.5 * fx.k;
                    fx.thin(
                        (me.0 + x, me.1 - r * 0.8 * fx.k),
                        (me.0 + x, me.1 + r * 0.8 * fx.k),
                        1.5,
                        look.hi,
                        0.7,
                    );
                }
            }
            if age >= 0.0 {
                fx.shock_from(mid, foot, big, seg(age, 0.0, 0.45), ring, sy);
                fx.chips(me, age, 0.5, 12, 21, 90.0, look.hi);
            }
        }
        _ => {
            // the hum: three wobbling rings shake everyone within 2
            for k in 0..3 {
                let u = seg(age, -0.1 + f64::from(k) * 0.12, 0.5 + f64::from(k) * 0.12);
                let wob = 1.0 + 0.06 * dmath::sin(t * 50.0 + f64::from(k));
                fx.shock_from(mid, foot, big * wob, u, if k == 1 { light } else { ring }, sy);
            }
        }
    }
    if (0.0..0.6).contains(&age) {
        fx.chips(foot, age, 0.6, 12, 31, 110.0, hex(0x8a8a9a));
    }
    impact(fx, scene, s, age, WHITE);
}

/// Pierce: everyone in the line goes, up to its reach.
fn pierce(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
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
    impact(fx, scene, s, age, WHITE);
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
fn lob(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64) {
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
    impact(fx, scene, s, age, WHITE);
}

/// Fan: three lines at once, straight ahead and the two diagonals.
fn fan(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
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
        impact(fx, scene, s, age, WHITE);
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
    impact(fx, scene, s, age, WHITE);
}

/// Chain: jumps along a touching row; the last one flies.
fn chain(fx: &mut Fx, scene: &Scene, s: &Strike, look: Look, age: f64, t: f64) {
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
                        fx.ring(q, scene.geo.ball_r() / fx.k + 4.0, 2.0, ring, 0.6 * fade);
                    }
                }
            }
        }
    }
    impact(fx, scene, s, age, WHITE);
}

/// Hook: pulls the first one in a line toward it.
fn hook(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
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
    impact(fx, scene, s, age, WHITE);
}

/// Throw: the Cello hugs a neighbour and throws it over its head.
fn embrace(fx: &mut Fx, scene: &Scene, s: &Strike, look: Look, age: f64, t: f64) {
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
        let r = scene.geo.ball_r() / fx.k + 6.0;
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
fn swap(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64, t: f64) {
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
fn spin(fx: &mut Fx, scene: &Scene, s: &Strike, look: Look, age: f64, t: f64) {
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
    impact(fx, scene, s, age, WHITE);
}

/// A ring flattened to `rx` by `ry`, from angle `a0` to `a1`.
#[allow(clippy::too_many_arguments)]
pub(super) fn ellipse_ring(fx: &mut Fx, c: (f64, f64), rx: f64, ry: f64, w: f64, col: V3, a: f64, a0: f64, a1: f64) {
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
fn crack(fx: &mut Fx, scene: &Scene, s: &Strike, look: Look, age: f64) {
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
fn wall(fx: &mut Fx, scene: &Scene, s: &Strike, look: Look, age: f64, t: f64) {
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
    impact(fx, scene, s, age, WHITE);
}

/// Slick: the Ukulele's wave runs over the squares it wets.
fn surf(fx: &mut Fx, scene: &Scene, s: &Strike, look: Look, age: f64) {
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
    impact(fx, scene, s, age, WHITE);
}

/// Sticky: the plunger flies on, or the spotlight's afterglow settles on them.
fn sticky(fx: &mut Fx, scene: &Scene, s: &Strike, look: Look, age: f64, t: f64) {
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
            fx.ring(b, r / fx.k + 6.0, 2.5, scene.ring(on), 1.0 - seg(age, 0.0, 0.4));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::fighters::Fighters;
    use super::super::geo::Geo;
    use super::super::pen::Pen;
    use super::super::powers::Powers;
    use super::super::tests::{every_kit, flat_ball, flat_page, matches};
    use super::*;
    use crate::img::{Img, Rgb8};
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
        let mut img: Rgb8 = Img::new(360, 640, 3);
        let mut pen = Pen::new(&mut img, flat_page());
        pw.draw(&mut pen, t, &fs, &cols, &rings);
        img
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
