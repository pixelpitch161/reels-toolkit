//! Each special form's own picture (design 5.8 and Appendix B; the kit's `powers11` and `over11`), in the fighter's
//! colour: several pushes, the big ring, the line, the wave, every enemy and the chain, and what every special
//! gathers first, are in [`super::sweeps`]; a swarm is three comets homing in; a drop falls from the sky onto its
//! marked square; a giant gathers and blasts; a big fan is five blasts in a half circle; a
//! sticky a glowing orb; a guard a bubble bursting on; a freeze an ice beam; a wall its pillars of light; and each
//! trick its own (the leap's trail, the rewind's clock, the lights going out, the tiny push that nothing stops, the
//! feather that makes a fighter light). IDENTITY CRISIS draws the special it copied, after a mirror's shimmer. No
//! words: the name is on the LED wall and the banner.

use bf_core::dmath;
use bf_stagedive::kit::{Form, Own};
use bf_stagedive::stage::Sq;

use super::flat::{Flat, ring_reach};
use super::fx::{Fx, WHITE, along, angle, bump, ei, eo, lerp, polar, seg};
use super::pen::{INK, mix};
use super::powers::{Fired, Play, Scene, Strike, fan_main, main_dir};
use super::shapes::draw_strike;
use super::sweeps::{self, GATHER};
use crate::camera::V3;

/// Draws the special `sp` fired in the play `p` at `t`. Every lead-in before a strike starts no earlier than the
/// mover came onto the square it strikes from ([`Strike::age`]).
pub fn draw(fx: &mut Fx, scene: &Scene, p: &Play, sp: Fired, t: f64) {
    let col = scene.color(p.who);
    let hi = mix(col, WHITE, 0.6);
    let big = sweeps::own(scene, p.who);
    let me = scene.at(p.strikes.first().map_or(Sq::new(0, 0), |s| s.from));
    // the special gathers on the mover until its first strike (from when the mover is on its square), and bursts
    // out as it strikes
    let u = p.strikes.first().map_or(0.0, |s| seg(s.age(t, GATHER), -GATHER, 0.0));
    if u > 0.0 && u < 1.0 {
        sweeps::gather(fx, me, big, GATHER * (u - 1.0));
    }
    // IDENTITY CRISIS: a mirror's shimmer on the mover before the special it copied
    if sp.copy
        && let Some(s) = p.strikes.first()
    {
        mirror(&mut fx.flat(), scene, s, scene.ring(p.who), s.age(t, 0.6));
    }
    match sp.form {
        Form::TwoPushes | Form::ThreePushes | Form::ManyPushes => {
            for (i, s) in p.strikes.iter().enumerate() {
                draw_strike(fx, scene, p, s, t);
                sweeps::burst(fx, scene, p, s, (i, p.strikes.len()), big, s.age(t, 0.0));
            }
        }
        Form::BigRing => {
            for s in &p.strikes {
                sweeps::big_ring(fx, scene, p, s, big, s.age(t, 0.7));
            }
        }
        Form::Line => {
            for s in &p.strikes {
                sweeps::line(fx, scene, p, s, big, s.age(t, 0.0), t);
            }
        }
        Form::Wave => {
            // (whom it reaches later the same wave carries off)
            for s in p.strikes.iter().take(1) {
                sweeps::wave(fx, scene, p, s, big, s.age(t, 0.55), t);
            }
        }
        Form::EveryEnemy => {
            for (i, s) in p.strikes.iter().enumerate() {
                sweeps::every(fx, scene, p, s, i == 0, big, s.age(t, 0.35), t);
            }
        }
        Form::Swarm => {
            for s in &p.strikes {
                swarm(&mut fx.flat(), scene, s, col, hi, s.age(t, 0.45), t);
            }
        }
        Form::Drop => {
            drops(&mut fx.flat(), scene, p, col, sp.own == Own::Leap, t);
            if sp.own == Own::Leap {
                for s in p.strikes.iter().filter(|s| !s.leapt.is_empty()) {
                    leap(&mut fx.flat(), scene, p, s, col, hi, t - s.t, t);
                }
            }
        }
        Form::Giant => {
            for s in &p.strikes {
                giant(&mut fx.flat(), scene, p, s, col, s.age(t, 0.6), t);
            }
        }
        Form::BigFan => {
            for s in &p.strikes {
                big_fan(&mut fx.flat(), scene, p, s, col, s.age(t, 0.04));
            }
        }
        Form::Chain => {
            for s in &p.strikes {
                sweeps::bolt(fx, scene, p, s, big, s.age(t, 0.08), t);
            }
        }
        Form::Sticky => {
            for s in &p.strikes {
                orb(&mut fx.flat(), scene, s, col, s.age(t, 0.4), t);
            }
        }
        Form::Guard => {
            for s in &p.strikes {
                guard(&mut fx.flat(), scene, s, t - s.t, t);
                draw_strike(fx, scene, p, s, t);
            }
        }
        Form::Freeze => {
            for s in &p.strikes {
                draw_strike(fx, scene, p, s, t);
                freeze(&mut fx.flat(), scene, s, s.age(t, 0.5), t);
            }
        }
        Form::Wall => {
            for s in &p.strikes {
                if sp.own == Own::FogBank {
                    fog(&mut fx.flat(), scene, s, s.age(t, 0.4), t);
                } else {
                    pillars(&mut fx.flat(), scene, s, col, s.age(t, 0.2));
                }
                draw_strike(fx, scene, p, s, t);
            }
        }
        Form::Trick => trick(fx, scene, p, sp.own, col, hi, t),
    }
}

/// Stars in `col` on everyone hit, as it lands.
fn impact_col(fx: &mut Flat, scene: &Scene, s: &Strike, age: f64, col: V3) {
    if (0.0..0.45).contains(&age) {
        for h in &s.hits {
            fx.burst(scene.at(h.at), 30.0 * bump(seg(age, 0.0, 0.4)), 9, col, 1.0);
        }
    }
}

/// Swarm: three comets home in on the three nearest enemies.
fn swarm(fx: &mut Flat, scene: &Scene, s: &Strike, col: V3, hi: V3, age: f64, t: f64) {
    let me = scene.at(s.from);
    if (-0.45..0.0).contains(&age) {
        for (i, h) in s.hits.iter().enumerate() {
            let to = scene.at(h.at);
            let u = eo(seg(age, -0.45 + i as f64 * 0.04, 0.0));
            let bend = dmath::sin(dmath::PI * u) * 30.0 * fx.k * if i % 2 == 0 { 1.0 } else { -1.0 };
            let ang = angle(me, to) + dmath::PI / 2.0;
            let at = polar(along(me, to, u), ang, bend);
            for j in 1..5 {
                let q = (u - f64::from(j) * 0.05).max(0.0);
                let back = polar(
                    along(me, to, q),
                    ang,
                    dmath::sin(dmath::PI * q) * 30.0 * fx.k * if i % 2 == 0 { 1.0 } else { -1.0 },
                );
                fx.dot(back, 5.0 - f64::from(j), hi, 0.6);
            }
            fx.disc(at, 5.0 + dmath::sin(t * 40.0), col, 1.0);
        }
    }
    impact_col(fx, scene, s, age, col);
}

/// Drop: each marked square is hit from the sky as its push lands (the kit's `drop`); for the Tenor Sax's STAGE DIVE
/// (`leap`) the fighter itself comes down on it instead.
fn drops(fx: &mut Flat, scene: &Scene, p: &Play, col: V3, leap: bool, t: f64) {
    let k = fx.k;
    // it aims once the mover is on the square it fires from
    let aim = p.strikes.first().map_or(p.t_start, |s| s.ready.max(p.t_start));
    for (i, &m) in p.marked.iter().enumerate() {
        let near = |q: Sq| (q.c - m.c).abs().max((q.r - m.r).abs()) <= 1;
        let strike = p.strikes.iter().find(|s| s.hits.iter().any(|h| near(h.at)));
        let land = strike.map_or(p.t_one + i as f64 * p.beat, |s| s.t);
        // the speaker's fall, pressed into the time since the mover came onto its square
        let age = match strike {
            Some(s) => s.age(t, 0.6),
            None => Strike {
                t: land,
                ready: aim,
                ..Strike::default()
            }
            .age(t, 0.6),
        };
        let (sx, sy) = scene.geo.tc(f64::from(m.c), f64::from(m.r));
        // the target on the square while it aims
        if t >= aim && t < land {
            let a = seg(t, aim, aim + 0.3);
            let r = (21.0 + 2.0 * dmath::sin(t * 9.0)) * k;
            fx.ring((sx, sy), r / k, 2.5, col, a);
            fx.thin((sx - r, sy), (sx + r, sy), 1.5, col, 0.8 * a);
            fx.thin((sx, sy - r), (sx, sy + r), 1.5, col, 0.8 * a);
        }
        if !leap && (-0.6..0.0).contains(&age) {
            let u = seg(age, -0.6, 0.0);
            let y = lerp(scene.geo.y0 - 40.0, sy - 6.0 * k, u * u);
            let rr = (24.0 + 6.0 * u) * k;
            // see-through as it comes down onto the fighters, so who it lands on still shows (stills #12)
            let sa = 1.0 - 0.8 * seg(u, 0.6, 1.0);
            fx.pen
                .ellipse((sx, sy + 8.0 * k), 30.0 * u * k, 9.0 * u * k, [0.0; 3], 0.4);
            fx.pen.disc((sx, y), rr + 2.5 * k, WHITE, 0.85 * sa);
            fx.pen.disc((sx, y), rr, INK, sa);
            fx.pen.disc((sx, y), rr - 2.0 * k, [42.0, 42.0, 51.0], sa);
            fx.pen.ring((sx, y), rr * 0.72, 1.5 * k, [96.0, 96.0, 110.0], sa);
            fx.pen.ring((sx, y), rr * 0.52, 1.5 * k, [96.0, 96.0, 110.0], sa);
            fx.pen.disc((sx, y), rr * 0.34, col, sa);
        }
        if (0.0..0.7).contains(&age) {
            let flat = scene.geo.ch / scene.geo.cw;
            // round who it lands on, in its ring colour with a lighter one between (stills #18)
            let on = strike
                .and_then(|s| s.hits.iter().find(|h| h.at == m).map(|h| h.who))
                .or_else(|| scene.on(m, land));
            let (ring, light) = on.map_or((col, WHITE), |f| (scene.ring(f), mix(scene.ring(f), WHITE, 0.45)));
            fx.shock((sx, sy + 6.0 * k), 120.0, seg(age, 0.0, 0.6), ring, flat);
            fx.shock((sx, sy + 6.0 * k), 70.0, seg(age, 0.05, 0.5), light, flat);
            fx.burst((sx, sy - 4.0 * k), 30.0 * bump(seg(age, 0.0, 0.4)), 12, WHITE, 1.0);
            fx.chips(
                (sx, sy + 4.0 * k),
                age,
                0.7,
                18,
                13 + i as u64,
                170.0,
                [138.0, 138.0, 154.0],
            );
        }
    }
}

/// Giant: it gathers, then one huge blast at one fighter (the kit's `giant`).
fn giant(fx: &mut Flat, scene: &Scene, p: &Play, s: &Strike, col: V3, age: f64, t: f64) {
    if !(-0.6..0.8).contains(&age) {
        return;
    }
    let me = scene.at(s.from);
    let k = fx.k;
    if age < 0.0 {
        let u = seg(age, -0.6, 0.0);
        fx.glow(me, 22.0 + 30.0 * u, col, 0.8);
        for i in 0..8 {
            let an = f64::from(i) * dmath::TAU / 8.0 + t * 3.0;
            let r = (46.0 * (1.0 - u) + 10.0) * k;
            let a0 = (me.0 + dmath::cos(an) * r, me.1 + dmath::sin(an) * r * 0.8);
            let a1 = (
                me.0 + dmath::cos(an) * (r + 8.0 * k),
                me.1 + dmath::sin(an) * (r + 8.0 * k) * 0.8,
            );
            fx.thin(a0, a1, 3.0, WHITE, u);
        }
    } else {
        let ang = scene.ang(main_dir(p, s));
        fx.cone(
            polar(me, ang, 10.0 * k),
            ang,
            190.0 * k,
            0.55,
            col,
            seg(age, -0.04, 0.5),
            4,
        );
        fx.shock(
            (me.0, me.1 + 10.0 * k),
            90.0,
            seg(age, 0.0, 0.45),
            WHITE,
            scene.geo.ch / scene.geo.cw,
        );
        impact_col(fx, scene, s, age, WHITE);
    }
}

/// Big fan: five blasts in a half circle.
fn big_fan(fx: &mut Flat, scene: &Scene, p: &Play, s: &Strike, col: V3, age: f64) {
    let me = scene.at(s.from);
    let main = fan_main(p, s);
    for (i, d) in [main.ccw().ccw(), main.ccw(), main, main.cw(), main.cw().cw()]
        .into_iter()
        .enumerate()
    {
        let a2 = scene.ang(d);
        let c = if i % 2 == 0 { col } else { mix(col, WHITE, 0.5) };
        fx.cone(
            polar(me, a2, 14.0 * fx.k),
            a2,
            2.2 * scene.geo.cw,
            0.22,
            c,
            seg(age, -0.04, 0.45),
            4,
        );
    }
    impact_col(fx, scene, s, age, col);
}

/// Sticky: a glowing orb flies on and sticks.
fn orb(fx: &mut Flat, scene: &Scene, s: &Strike, col: V3, age: f64, t: f64) {
    let Some((on, _)) = s.stuck else {
        impact_col(fx, scene, s, age, col);
        return;
    };
    let me = scene.at(s.from);
    let b = scene.ball(on, t, me);
    if (-0.4..0.0).contains(&age) {
        let u = eo(seg(age, -0.4, 0.0));
        let mut q = along(me, b, u);
        q.1 -= 30.0 * bump(u) * fx.k;
        fx.glow(q, 24.0, col, 0.9);
        fx.disc(q, 7.0, col, 1.0);
        fx.dot((q.0 - 2.0 * fx.k, q.1 - 2.0 * fx.k), 2.5, WHITE, 1.0);
    }
    if (0.0..0.6).contains(&age) {
        let a = 1.0 - seg(age, 0.0, 0.6);
        fx.burst(b, 34.0 * bump(seg(age, 0.0, 0.4)), 10, col, 1.0);
        fx.ring(
            b,
            ring_reach() + 2.5 + 10.0 * seg(age, 0.0, 0.6),
            3.0,
            scene.ring(on),
            a,
        );
    }
}

/// Guard: a bubble bursts on round each fighter it guards (the kit's `guard`), in that fighter's ring colour
/// (stills #18).
fn guard(fx: &mut Flat, scene: &Scene, s: &Strike, age: f64, t: f64) {
    if !(0.0..0.6).contains(&age) {
        return;
    }
    for &f in &s.guarded {
        let at = scene.ball(f, t, scene.at(s.from));
        let ring = scene.rings.get(f).copied().unwrap_or(WHITE);
        fx.shock((at.0, at.1 + 2.0 * fx.k), 70.0, seg(age, 0.0, 0.5), ring, 1.0);
        fx.chips(at, age, 0.6, 10, 7 + f as u64, 110.0, WHITE);
    }
}

/// Freeze: an ice beam to the fighter it roots, and ice chips on it.
fn freeze(fx: &mut Flat, scene: &Scene, s: &Strike, age: f64, t: f64) {
    let ice = [191.0, 244.0, 255.0];
    let me = scene.at(s.from);
    for &f in &s.marked_fighters {
        let to = s
            .hits
            .iter()
            .find(|h| h.who == f)
            .map_or_else(|| scene.ball(f, t, me), |h| scene.at(h.at));
        if (-0.5..0.0).contains(&age) {
            let u = seg(age, -0.5, 0.0);
            let q = along(me, to, u);
            fx.line(me, q, 3.0, ice, 0.95);
            fx.star(q, 12.0, 6, WHITE, 1.0);
        } else if (0.0..0.6).contains(&age) {
            fx.chips(to, age, 0.6, 14, 21 + f as u64, 140.0, ice);
        }
    }
}

/// FOG BANK: fog rolls in over the wall's squares as it goes up.
fn fog(fx: &mut Flat, scene: &Scene, s: &Strike, age: f64, t: f64) {
    if !(-0.4..0.8).contains(&age) {
        return;
    }
    let grey = [200.0, 210.0, 225.0];
    let a = seg(age, -0.4, 0.0) * (1.0 - seg(age, 0.4, 0.8));
    let k = fx.k;
    for (i, q) in s.walls.iter().enumerate() {
        let (x, y) = scene.geo.tc(f64::from(q.c), f64::from(q.r));
        for j in 0..4 {
            let ph = t * 2.0 + f64::from(j) * 1.7 + i as f64;
            let at = (x + dmath::sin(ph) * 10.0 * k, y - (6.0 + 8.0 * f64::from(j)) * k);
            fx.dot(at, 12.0 - f64::from(j) * 1.5, grey, 0.35 * a);
        }
    }
}

/// Wall: light spreads over the wall's squares as it goes up.
fn pillars(fx: &mut Flat, scene: &Scene, s: &Strike, col: V3, age: f64) {
    if !(-0.2..0.6).contains(&age) {
        return;
    }
    let up = eo(seg(age, -0.2, 0.1));
    let a = 1.0 - seg(age, 0.3, 0.6);
    let k = fx.k;
    for q in &s.walls {
        let (x, y) = scene.geo.tc(f64::from(q.c), f64::from(q.r));
        let half = scene.geo.cw * 0.42 * up;
        fx.pen
            .rrect(x - half, y - half, 2.0 * half, 2.0 * half, 8.0, col, 0.5 * a);
        fx.shock(
            (x, y + 2.0 * k),
            30.0,
            seg(age, 0.0, 0.4),
            col,
            scene.geo.ch / scene.geo.cw,
        );
    }
}

/// A trick, by its rule of its own.
#[allow(clippy::too_many_arguments)]
fn trick(fx: &mut Fx, scene: &Scene, p: &Play, own: Own, col: V3, hi: V3, t: f64) {
    for s in &p.strikes {
        let age = t - s.t;
        match own {
            Own::Rewind => rewind(&mut fx.flat(), scene, p, s, s.age(t, 0.3), t),
            Own::LightsOut => lights_out(&mut fx.flat(), scene, s, col, s.age(t, 0.6)),
            Own::MakeLight => {
                draw_strike(fx, scene, p, s, t);
                feathers(&mut fx.flat(), scene, s, hi, age, t);
            }
            Own::Unstoppable => dart(&mut fx.flat(), scene, s, col, s.age(t, 0.2)),
            _ => {
                // a trick without a picture of its own: its own push
                draw_strike(fx, scene, p, s, t);
                sweeps::burst(fx, scene, p, s, (0, 1), sweeps::own(scene, p.who), s.age(t, 0.0));
            }
        }
    }
}

/// The Tenor Sax's STAGE DIVE: stars trail it through the air and it lands on its marked square with a shock.
#[allow(clippy::too_many_arguments)]
fn leap(fx: &mut Flat, scene: &Scene, p: &Play, s: &Strike, col: V3, hi: V3, age: f64, t: f64) {
    let air = p.beat / 2.0;
    if (0.0..air).contains(&age) {
        for j in 1..6 {
            let q = scene.ball(p.who, t - f64::from(j) * 0.04, scene.at(s.from));
            fx.star(
                q,
                10.0 - f64::from(j),
                5,
                if j % 2 == 0 { col } else { hi },
                1.0 - f64::from(j) * 0.15,
            );
        }
    }
    if let Some(&last) = s.leapt.last() {
        let (x, y) = scene.geo.tc(f64::from(last.c), f64::from(last.r));
        let flat = scene.geo.ch / scene.geo.cw;
        // out from its own foot as it lands: its ring colour, a lighter one between (stills #18), whole round it
        let (ring, light) = (scene.ring(p.who), mix(scene.ring(p.who), WHITE, 0.45));
        let me = scene.ball(p.who, t, scene.at(last));
        let foot = (x, y + 6.0 * fx.k);
        fx.shock_from(me, foot, 110.0, seg(age, air, air + 0.55), ring, flat);
        fx.shock_from(me, foot, 64.0, seg(age, air + 0.05, air + 0.5), light, flat);
    }
    impact_col(fx, scene, s, age - air, col);
}

/// The Turntables' REWIND: a clock face turning backwards on each fighter put back.
fn rewind(fx: &mut Flat, scene: &Scene, p: &Play, s: &Strike, age: f64, t: f64) {
    if !(-0.3..p.beat / 2.0 + 0.3).contains(&age) {
        return;
    }
    let a = seg(age, -0.3, 0.0) * (1.0 - seg(age, p.beat / 2.0, p.beat / 2.0 + 0.3));
    for &(f, from, _) in &s.rewound {
        let c = scene.ball(f, t, scene.at(from));
        let r = ring_reach() + 2.5;
        fx.ring(c, r, 2.5, scene.ring(f), a);
        let back = -age * 18.0;
        fx.line(c, polar(c, back - dmath::PI / 2.0, (r - 4.0) * fx.k), 2.0, WHITE, a);
        fx.line(
            c,
            polar(c, back * 0.25 - dmath::PI / 2.0, (r - 9.0) * fx.k),
            2.5,
            WHITE,
            a,
        );
        fx.arc(c, r + 6.0, 2.0, back, back + 1.6, mix(scene.ring(f), WHITE, 0.5), a);
    }
}

/// The Bass Clarinet's LIGHTS OUT: the stage goes dark for a beat but for a spot on the one it finds, and the push
/// of 3 lands.
fn lights_out(fx: &mut Flat, scene: &Scene, s: &Strike, col: V3, age: f64) {
    if !(-0.6..0.5).contains(&age) {
        return;
    }
    let dark = seg(age, -0.6, -0.4) * (1.0 - seg(age, 0.2, 0.5));
    let target = s.hits.first().map_or(scene.at(s.from), |h| scene.at(h.at));
    let v = fx.pen.view();
    let c = v.at(target);
    let r = scene.geo.cw * 0.9 * v.z;
    fx.pen.raw(|sf| {
        let (w, h) = sf.size();
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let d = dmath::hypot(f64::from(x) + 0.5 - c.0, f64::from(y) + 0.5 - c.1);
                if d > r {
                    sf.dim(x, y, 1.0 - 0.75 * dark);
                }
            }
        }
    });
    let spot = s.hits.first().map_or(col, |h| scene.ring(h.who));
    fx.ring(target, scene.geo.cw * 0.9 / fx.k, 2.0, spot, dark);
    impact_col(fx, scene, s, age, col);
}

/// The Soprillo's YOUR OWN SIZE: feathers float up off the fighter it makes light.
fn feathers(fx: &mut Flat, scene: &Scene, s: &Strike, hi: V3, age: f64, t: f64) {
    if !(0.0..1.0).contains(&age) {
        return;
    }
    for &f in &s.marked_fighters {
        let c = scene.ball(f, t, scene.at(s.from));
        for j in 0..4 {
            let q = age + f64::from(j) * 0.1;
            let at = (
                c.0 + dmath::sin(q * 8.0 + f64::from(j) * 2.0) * 10.0 * fx.k,
                c.1 - (8.0 + 40.0 * q) * fx.k,
            );
            fx.pen.ellipse(at, 5.0 * fx.k, 2.0 * fx.k, INK, 1.0 - age);
            fx.pen.ellipse(at, 4.0 * fx.k, 1.4 * fx.k, hi, 1.0 - age);
        }
    }
}

/// The Soprillo's 33 CENTIMETRES: a tiny bright dart that nothing stops.
fn dart(fx: &mut Flat, scene: &Scene, s: &Strike, col: V3, age: f64) {
    let me = scene.at(s.from);
    let Some(h) = s.hits.first() else {
        return;
    };
    let to = scene.at(h.at);
    if (-0.2..0.0).contains(&age) {
        let u = ei(seg(age, -0.2, 0.0));
        let tip = along(me, to, u);
        fx.line(along(me, to, (u - 0.25).max(0.0)), tip, 1.5, WHITE, 1.0);
        fx.disc(tip, 2.5, col, 1.0);
    }
    impact_col(fx, scene, s, age, col);
}

/// The Euphonium's IDENTITY CRISIS: a mirror's shimmer on the mover before the special it copied.
fn mirror(fx: &mut Flat, scene: &Scene, s: &Strike, col: V3, age: f64) {
    if !(-0.6..0.1).contains(&age) {
        return;
    }
    let me = scene.at(s.from);
    let u = seg(age, -0.6, 0.1);
    let r = ring_reach() + 2.5;
    let k = fx.k;
    let sweep = lerp(-r, r, u) * k;
    fx.pen.line(
        (me.0 + sweep - 6.0 * k, me.1 + r * k),
        (me.0 + sweep + 6.0 * k, me.1 - r * k),
        4.0 * k,
        WHITE,
        0.8 * bump(u),
    );
    fx.ring(me, r, 2.0, col, bump(u));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxlook::Frame;
    use crate::dive::fighters::Fighters;
    use crate::dive::geo::Geo;
    use crate::dive::powers::look_of;
    use crate::dive::powers::{Play, Powers};
    use crate::dive::sheet::Sheet;
    use crate::dive::tests::{cracking, every_kit, flat_ball, flat_floor, flat_powers, flat_sheet, lit, matches};
    use crate::img::Rgb8;
    use bf_stagedive::lineup::{Formation, Kind};
    use bf_stagedive::play::{Setup, run};
    use bf_stagedive::record::{Match, TurnPlay};
    use bf_stagedive::time::{Clock, VIDEO};
    use std::sync::OnceLock;

    #[test]
    fn every_special_that_fires_shows() {
        let mut forms = Vec::new();
        let all = every_kit().iter().chain(matches()).chain([cracking(), leaps()]);
        for (i, m) in all.enumerate() {
            let geo = Geo::new(m.stage);
            let (pw, fs) = (Powers::new(m, &geo), Fighters::new(m, &geo));
            for p in pw.plays() {
                let Some(sp) = p.special else { continue };
                let cols = vec![[200.0; 3]; m.fighters.len()];
                let most = p
                    .strikes
                    .iter()
                    .flat_map(|s| [-0.3, -0.1, 0.02, 0.1, 0.3].map(|dt| s.t + dt))
                    .map(|t| {
                        let (img, struck) = flat_powers(m, (&pw, &fs), t, &cols, &cols);
                        [lit(&img), struck.air.len(), struck.lights.len()]
                    })
                    .fold([0; 3], |a, b| std::array::from_fn(|i| a[i].max(b[i])));
                assert!(
                    most[0] > 30 && most[1] > 0 && most[2] > 0,
                    "match {i}: {sp:?} at {:.2} shows on the boards, in the air and as light: {most:?}",
                    p.t_one
                );
                if !forms.contains(&sp.form) {
                    forms.push(sp.form);
                }
            }
        }
        forms.sort();
        assert_eq!(forms.len(), 17, "every form fires in the fixtures: {forms:?}");
    }

    /// Squads of two EUPHONIUMs against two TURNTABLES (30 bars, seed 29), where IDENTITY CRISIS copies the
    /// TURNTABLES' BASS DROP.
    fn copies_a_drop() -> &'static Match {
        static MATCH: OnceLock<Match> = OnceLock::new();
        MATCH.get_or_init(|| {
            let names = vec![vec!["EUPHONIUM".to_string(); 2], vec!["TURNTABLES".to_string(); 2]];
            let clock = Clock::of_tempo(30.0 * 240.0 / VIDEO);
            run(
                &Setup::new(Kind::Squads, &names, None, None, Formation::Line, clock, 29).unwrap(),
                true,
            )
        })
    }

    /// Squads of three TENOR SAXes against three TUBAs (30 bars, seed 2), where STAGE DIVE leaps onto its square.
    fn leaps() -> &'static Match {
        static MATCH: OnceLock<Match> = OnceLock::new();
        MATCH.get_or_init(|| {
            let names = vec![vec!["TENOR SAX".to_string(); 3], vec!["TUBA".to_string(); 3]];
            let clock = Clock::of_tempo(30.0 * 240.0 / VIDEO);
            run(
                &Setup::new(Kind::Squads, &names, None, None, Formation::Line, clock, 2).unwrap(),
                true,
            )
        })
    }

    #[test]
    fn identity_crisis_draws_the_special_it_copied() {
        let m = copies_a_drop();
        // the other side's last special before a turn
        let last_other = |i: usize| {
            m.turns[..i].iter().rev().find_map(|x| match &x.play {
                TurnPlay::Special { name, .. } if x.side != m.turns[i].side => Some(name.as_str()),
                _ => None,
            })
        };
        let turn = (0..m.turns.len())
            .find(|&i| {
                matches!(&m.turns[i].play, TurnPlay::Special { name, .. } if name == "IDENTITY CRISIS")
                    && last_other(i) == Some("BASS DROP")
            })
            .map(|i| &m.turns[i])
            .expect("an IDENTITY CRISIS copying BASS DROP");
        let geo = Geo::new(m.stage);
        let (pw, fs) = (Powers::new(m, &geo), Fighters::new(m, &geo));
        let p = pw.plays().iter().find(|p| p.t_one == turn.t_one).expect("its play");
        let sp = p.special.expect("a special");
        assert_eq!(
            (sp.form, sp.own),
            (Form::Drop, Own::None),
            "it fires as the drop it copied"
        );
        assert_eq!(p.look, look_of("TURNTABLES"), "with the TURNTABLES' power");
        assert!(!p.marked.is_empty(), "its marked square");
        // the speaker falls onto the marked square before its push lands
        let land = p.strikes.first().map_or(p.t_one, |s| s.t);
        let cols = vec![[200.0; 3]; m.fighters.len()];
        let (img, _) = flat_powers(m, (&pw, &fs), land - 0.25, &cols, &cols);
        let near = |px: &[u8]| (0..3).all(|c| px[c].abs_diff([42, 42, 51][c]) < 5);
        let speaker = img.data.chunks(3).filter(|px| near(px)).count();
        assert!(speaker > 50, "the falling speaker shows ({speaker} px)");
    }

    /// Every play of a special of `form` in the fixtures, with its match.
    fn plays_of(form: Form) -> Vec<(&'static Match, Play)> {
        let all = every_kit().iter().chain(matches()).chain([cracking(), leaps()]);
        all.flat_map(|m| {
            let pw = Powers::new(m, &Geo::new(m.stage));
            pw.plays()
                .iter()
                .filter(|p| p.special.is_some_and(|sp| sp.form == form))
                .map(|p| (m, p.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
    }

    /// The powers alone at `t` on a black frame of the whole stage, the fighters in `cols` and their rings in
    /// `rings`.
    fn drawn(m: &Match, t: f64, cols: &[V3], rings: &[V3]) -> Rgb8 {
        let geo = Geo::new(m.stage);
        let (pw, fs) = (Powers::new(m, &geo), Fighters::new(m, &geo));
        flat_powers(m, (&pw, &fs), t, cols, rings).0
    }

    /// The pixels drawn in fighter `f`'s ring colour at `t`: those that change when only its ring colour changes,
    /// all of them and those inside the ball `ball`.
    fn in_ring_colour(m: &Match, f: usize, t: f64, ball: Option<((f64, f64), f64)>) -> (usize, usize) {
        let cols = vec![[250.0, 20.0, 200.0]; m.fighters.len()];
        let rings = |mine: V3| -> Vec<V3> {
            (0..m.fighters.len())
                .map(|g| if g == f { mine } else { [40.0, 230.0, 60.0] })
                .collect()
        };
        let (a, b) = (
            drawn(m, t, &cols, &rings([30.0, 90.0, 250.0])),
            drawn(m, t, &cols, &rings([250.0, 150.0, 30.0])),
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

    /// Stills #18, round 3: the shocks that go out round the mover (the pushes specials' burst, a trick drawn as
    /// its own push, EVERY ENEMY's shock, the leap's landing) are in the mover's ring colour, not the fighter's own,
    /// and whole round it as they set off from its foot (its ring colour shows over its own ball); a drop's landing
    /// shock is in its target's ring colour.
    #[test]
    fn rings_round_a_fighter_take_its_ring_colour() {
        let own_picture = [Own::Rewind, Own::LightsOut, Own::MakeLight, Own::Unstoppable];
        let mut seen = std::collections::BTreeMap::new();
        let rounds_the_mover = [
            Form::TwoPushes,
            Form::ThreePushes,
            Form::ManyPushes,
            Form::EveryEnemy,
            Form::Trick,
        ]
        .into_iter()
        .flat_map(plays_of)
        .filter(|(_, p)| {
            p.special
                .is_some_and(|sp| sp.form != Form::Trick || !own_picture.contains(&sp.own))
        })
        .chain(
            plays_of(Form::Drop)
                .into_iter()
                .filter(|(_, p)| p.special.is_some_and(|sp| sp.own == Own::Leap)),
        );
        for (m, p) in rounds_the_mover {
            let sp = p.special.expect("a special");
            let fs = Fighters::new(m, &Geo::new(m.stage));
            for s in p
                .strikes
                .iter()
                .filter(|s| sp.own != Own::Leap || !s.leapt.is_empty())
                .take(1)
            {
                // as its shock sets off (the leap's on landing, half a beat after its strike; EVERY ENEMY's first
                // ring 0.3 s before it, when there is room), and just after
                let start = match (sp.form, sp.own) {
                    (_, Own::Leap) => Some(s.t + p.beat / 2.0),
                    (Form::EveryEnemy, _) => (s.t - s.ready >= 0.35).then_some(s.t - 0.30),
                    _ => Some(s.t),
                };
                let late = s.t + if sp.own == Own::Leap { p.beat / 2.0 } else { 0.0 } + 0.15;
                let (all, _) = in_ring_colour(m, p.who, late, None);
                assert!(all > 40, "{sp:?} at {:.2}: {all} px in the mover's ring colour", s.t);
                // (EVERY ENEMY's ring is far bigger and passes the mover's ball sooner)
                let early = start.map(|t| t + if sp.form == Form::EveryEnemy { 0.015 } else { 0.06 });
                let me = early.and_then(|t| fs.ball(p.who, t).filter(|_| !fs.diving(p.who, t)).map(flat_ball));
                let early = early.unwrap_or(late);
                let (_, on) = in_ring_colour(m, p.who, early, me);
                assert!(
                    me.is_none() || on > 0,
                    "{} {sp:?} at {:.2}: its ring broken round the mover",
                    m.fighters[p.who].name,
                    s.t
                );
                *seen.entry(format!("{:?}/{:?}", sp.form, sp.own)).or_insert(0) += 1;
            }
        }
        // a drop's landing shock round who it lands on
        for (m, p) in plays_of(Form::Drop) {
            let sp = p.special.expect("a special");
            if sp.own == Own::Leap {
                continue;
            }
            for &q in &p.marked {
                let Some((s, h)) = p
                    .strikes
                    .iter()
                    .find_map(|s| s.hits.iter().find(|h| h.at == q).map(|h| (s, h)))
                else {
                    continue;
                };
                let (all, _) = in_ring_colour(m, h.who, s.t + 0.15, None);
                assert!(all > 40, "{sp:?} at {:.2}: {all} px in its target's ring colour", s.t);
                *seen.entry("Drop".to_string()).or_insert(0) += 1;
            }
        }
        eprintln!("seen: {seen:?}");
        for want in ["TwoPushes", "ThreePushes", "EveryEnemy", "Drop/Leap", "Drop"] {
            assert!(seen.keys().any(|k| k.starts_with(want)), "no {want} seen: {seen:?}");
        }
    }

    /// Stills #12 (PEDAL TONE, squads 21.2): as a drop lands and the moment after, the fighters it hits stay readable:
    /// what it draws in the air covers at most a third of each hit fighter's ball (its middle, inside the ring), but for
    /// the impact star's two or three frames.
    #[test]
    fn a_drop_leaves_who_it_hits_readable() {
        let mut seen = 0;
        let mut worst = 0.0f64;
        for (m, p) in plays_of(Form::Drop) {
            let geo = Geo::new(m.stage);
            let cols = vec![[200.0; 3]; m.fighters.len()];
            let fs = Fighters::new(m, &geo);
            for s in &p.strikes {
                for age in [-0.06, -0.02, 0.11, 0.2, 0.3] {
                    let t = s.t + age;
                    // on a mid grey, so the speaker's dark body shows as well as the white bursts
                    let mut fr = Frame::new([128.0; 3]);
                    let struck = Powers::new(m, &geo).draw(&mut Sheet::black(&geo), t, &fs, &cols, &cols);
                    let whole = geo.whole();
                    let view = geo.view((whole.0, whole.1, 1.0), (0.0, 0.0));
                    for a in &struck.air {
                        a.draw(&mut fr, &view, &[]);
                    }
                    let img = &fr.pil;
                    for h in &s.hits {
                        let Some((at, r)) = fs.ball3(h.who, t).filter(|_| !fs.diving(h.who, t)) else {
                            continue;
                        };
                        let ((x, y), r) = (view.to_screen(at.0, at.1, at.2), r * view.px_per_unit(at.0, at.1, at.2));
                        let inner = 0.85 * r;
                        let (mut all, mut covered) = (0, 0);
                        for py in (y - inner) as usize..=(y + inner) as usize {
                            for px in (x - inner) as usize..=(x + inner) as usize {
                                let (dx, dy) = (px as f64 + 0.5 - x, py as f64 + 0.5 - y);
                                if dx * dx + dy * dy > inner * inner || px >= 360 || py >= 640 {
                                    continue;
                                }
                                all += 1;
                                covered += usize::from(img.px(px, py).iter().any(|&c| c.abs_diff(128) > 60));
                            }
                        }
                        let share = covered as f64 / all.max(1) as f64;
                        worst = worst.max(share);
                        assert!(
                            share <= 1.0 / 3.0,
                            "{:?} at {:.2} {age:+}: fighter {} {:.0} % covered",
                            p.special,
                            s.t,
                            h.who,
                            share * 100.0
                        );
                        seen += 1;
                    }
                }
            }
        }
        eprintln!("a drop's hit fighters: at worst {:.0} % covered", worst * 100.0);
        assert!(seen >= 10, "{seen} hit fighters seen");
    }

    /// Stills #18: a guard's bubble bursts on each guarded fighter in that fighter's ring colour, never in the
    /// mover's own colour.
    #[test]
    fn a_guard_takes_its_fighters_ring_colour() {
        let (own, ring) = ([250.0, 200.0, 20.0], [30.0, 90.0, 250.0]);
        let near = |p: &[u8], c: V3| (0..3).all(|k| (f64::from(p[k]) - c[k]).abs() < 24.0);
        let mut seen = 0;
        for (m, p) in plays_of(Form::Guard) {
            let cols = vec![own; m.fighters.len()];
            let rings = vec![ring; m.fighters.len()];
            let fs = Fighters::new(m, &Geo::new(m.stage));
            for s in &p.strikes {
                // (once the bubble is out from under it)
                let t = s.t + 0.05;
                // a guarded fighter still on the stage
                if !s.guarded.iter().any(|&f| fs.ball(f, t).is_some()) {
                    continue;
                }
                let img = drawn(m, t, &cols, &rings);
                let mut got = (0, 0);
                for &f in &s.guarded {
                    let Some(((x, y), _)) = fs.ball(f, t).map(flat_ball) else {
                        continue;
                    };
                    for py in (y - 36.0).max(0.0) as usize..(y + 36.0).min(639.0) as usize {
                        for px in (x - 40.0).max(0.0) as usize..(x + 40.0).min(359.0) as usize {
                            let q = img.px(px, py);
                            got.0 += usize::from(near(q, ring));
                            got.1 += usize::from(near(q, own));
                        }
                    }
                }
                assert!(
                    got.0 > 40 && got.1 == 0,
                    "{:?} at {:.2}: {} px of the ring colour, {} of the mover's own",
                    p.special,
                    s.t,
                    got.0,
                    got.1
                );
                seen += 1;
            }
        }
        assert!(seen > 0, "a guard fires in the fixtures");
    }

    /// Stills #16: a big ring's reach shows as a ring wave going out from where it lands, never as square outlines
    /// out to the corners of its reach: nothing it draws as it lands is farther from its middle than the wave.
    #[test]
    fn a_big_ring_lands_as_a_ring_wave() {
        let mut seen = 0;
        for (m, p) in plays_of(Form::BigRing) {
            let geo = Geo::new(m.stage);
            let cols = vec![[200.0; 3]; m.fighters.len()];
            // the mover's own wave goes out round it in its ring colour, not the ring's grey
            let rings = vec![[30.0, 90.0, 250.0]; m.fighters.len()];
            for s in &p.strikes {
                let at = sweeps::ring_spot(&geo, &p, s);
                let (sx, sy) = geo.tc(f64::from(at.c), f64::from(at.r));
                // the wave's reach, and a little for its spikes and outline
                let (rx, ry) = (2.6 * geo.cw + 22.0 * geo.k(), 2.6 * geo.ch + 22.0 * geo.k());
                for age in [0.05, 0.15, 0.3, 0.5] {
                    let img = drawn(m, s.t + age, &cols, &rings);
                    // what the ring draws in its grey and white (not the light of the pushes, red and blue, however dim)
                    let ring = |p: &[u8]| {
                        let (lo, hi) = (
                            p.iter().min().copied().unwrap_or(0),
                            p.iter().max().copied().unwrap_or(0),
                        );
                        hi > 40 && hi - lo < 40 && lo > hi / 2
                    };
                    let far = (0..640usize)
                        .flat_map(|y| (0..360usize).map(move |x| (x, y)))
                        .filter(|&(x, y)| ring(img.px(x, y)))
                        .filter(|&(x, y)| {
                            let (px, py) = flat_floor(x, y);
                            let (dx, dy) = ((px - sx) / rx, (py - sy) / ry);
                            dx * dx + dy * dy > 1.0
                        })
                        .count();
                    assert_eq!(
                        far, 0,
                        "{:?} at {:.2} + {age}: {far} px beyond its wave",
                        p.special, s.t
                    );
                }
                seen += 1;
            }
        }
        assert!(seen > 0, "a big ring fires in the fixtures");
    }

    /// IA4 (re-review): the big ring's wave round the mover goes out as it strikes, not while it winds up: nothing
    /// round the mover while the ring flies to where it lands but the ring itself, then the wave.
    #[test]
    fn the_big_rings_mover_wave_waits_for_the_strike() {
        let mut seen = 0;
        for (m, p) in plays_of(Form::BigRing) {
            let geo = Geo::new(m.stage);
            let cols = vec![[200.0; 3]; m.fighters.len()];
            let rings = vec![[30.0, 90.0, 250.0]; m.fighters.len()];
            let (k, flat) = (geo.k(), geo.ch / geo.cw);
            for s in p.strikes.iter().take(1) {
                let me = geo.ball_at(f64::from(s.from.c), f64::from(s.from.r));
                let at = sweeps::ring_spot(&geo, &p, s);
                let (sx, sy) = geo.tc(f64::from(at.c), f64::from(at.r));
                // what is drawn round the mover, where its wave would go, away from the flying ring
                let round = |age: f64| {
                    let u = seg(age, -0.7, 0.0);
                    let mut q = along(me, (sx, sy - 4.0 * k), u);
                    q.1 -= 70.0 * dmath::sin(dmath::PI * u) * k;
                    // the ring alone (not the special's gathering on the mover, nor the other plays)
                    let fs = Fighters::new(m, &geo);
                    let scene = Scene {
                        geo: &geo,
                        fighters: &fs,
                        colors: &cols,
                        rings: &rings,
                    };
                    let mut sheet = Sheet::black(&geo);
                    let mut fx = Fx::new(&mut sheet, &geo, Vec::new());
                    sweeps::big_ring(&mut fx, &scene, &p, s, cols[0], age);
                    fx.done();
                    let img = flat_sheet(&sheet, &geo);
                    (0..640usize)
                        .flat_map(|y| (0..360usize).map(move |x| (x, y)))
                        .filter(|&(x, y)| {
                            let (px, py) = flat_floor(x, y);
                            let (dx, dy) = ((px - me.0) / geo.cw, (py - me.1) / (geo.cw * flat));
                            let d = dmath::hypot(dx, dy);
                            (0.6..1.3).contains(&d) && dmath::hypot(px - q.0, py - q.1) > 30.0 * k
                        })
                        .filter(|&(x, y)| img.px(x, y).iter().any(|&c| c > 40))
                        .count()
                };
                for age in [-0.6, -0.45, -0.3] {
                    let n = round(age);
                    assert_eq!(n, 0, "{:?} at {:.2} {age:+}: {n} px round the mover", p.special, s.t);
                }
                let n = round(0.15);
                assert!(n > 40, "{:?} at {:.2}: its wave at the strike, {n} px", p.special, s.t);
                seen += 1;
            }
        }
        assert!(seen > 0, "a big ring fires in the fixtures");
    }
}
