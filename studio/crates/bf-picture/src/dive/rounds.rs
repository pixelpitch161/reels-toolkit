//! The strikes round a point: stomp, lob, embrace, swap, spin, crack, wall and sticky. How a strike is written:
//! [`super::fx`].

use bf_core::dmath;

use super::air::{Band, P3};
use super::cue::Sq;
use super::feats::feather;
use super::fx::{Fx, MID, Place, Tool, WHITE, along, angle, behind, bump, dist, ei, eo, lerp, polar, seg, up};
use super::geo::Geo;
use super::pen::{INK, mix};
use super::powers::{Look, Motif, Play, Scene, Strike};
use super::push::touch;
use super::shapes::plunger;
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
        fx.star(behind(at, 84.0), 96.0, stripe, age, 77);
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

/// A page standing upright on the boards at `foot`, `h` up: its right is the world's, its up is up. A level circle of
/// radius `r` shows on it as one of radius `r`, for the camera looks down at 45 degrees.
fn upright(foot: (f64, f64), h: f64) -> Place {
    Place {
        at: up(foot, h),
        x: (1.0, 0.0, 0.0),
        y: (0.0, 0.0, 1.0),
    }
}

/// The points of an arc round `c` on a page, `rx` by `ry`, from angle `a0` to `a1`.
fn bow(c: (f64, f64), (rx, ry): (f64, f64), a0: f64, a1: f64, n: u32) -> Vec<(f64, f64)> {
    (0..=n)
        .map(|i| {
            let a = lerp(a0, a1, f64::from(i) / f64::from(n));
            (c.0 + rx * dmath::cos(a), c.1 + ry * dmath::sin(a))
        })
        .collect()
}

/// A soft or hard mallet, its head at `head`, its stick leaning up the screen at `lean` (radians from the right).
fn mallet(fx: &mut Fx, head: P3, lean: f64, long: f64, r: f64, stick: V3, felt: V3) {
    let mut m = Tool::new(Place::facing(head, 0.0));
    m.rod((0.0, 0.0), polar((0.0, 0.0), lean, long), 3.4, stick)
        .dot((0.0, 0.0), r, felt)
        .dot((-0.3 * r, 0.34 * r), 0.3 * r, mix(felt, WHITE, 0.8));
    fx.tool(m);
}

/// How a mallet leans that swings down to strike at 0 and springs back: `rest` as it strikes, up to `back` more.
fn swing(age: f64, lead: f64, rest: f64, back: f64) -> (f64, f64) {
    let away = if age < 0.0 {
        1.0 - ei(seg(age, -lead, 0.0))
    } else {
        0.75 * eo(seg(age, 0.03, 0.2))
    };
    (rest + back * away, away)
}

/// Where a lob lands: on its square, else on the first one it hits, else two squares ahead of the mover.
fn lob_centre(p: &Play, s: &Strike, geo: &Geo) -> Sq {
    let first = || s.hits.first().map(|h| h.at);
    s.land.or_else(first).unwrap_or_else(|| geo.ahead(s.from, p.facing, 2))
}

/// Lob: lands over heads, on a square and those round it, or on one fighter.
pub(super) fn lob(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64) {
    let me = scene.at(s.from);
    let centre = lob_centre(p, s, scene.geo);
    let land = scene.at(centre);
    let on = (s.hits.iter().find(|h| h.at == centre).map(|h| h.who)).or_else(|| scene.on(centre, s.t));
    // round who it lands on, in its ring colour (stills #18); on the bare floor, the look's own
    let ring = on.map_or(look.col, |f| scene.ring(f));
    let seed = centre.c as u64 * 7 + centre.r as u64;
    // whoever stands there is under it
    let top = if on.is_some() { 2.0 * MID } else { 0.0 };
    match look.motif {
        Motif::Pipes => pipes(fx, land, on.is_some(), look, age, seed),
        Motif::BeachBall => {
            // (it bounces on to each one it hits)
            let mut on: Vec<(f64, (f64, f64), f64)> = vec![(0.0, land, top)];
            on.extend(s.hits.iter().skip(1).map(|h| (h.after, scene.at(h.at), 2.0 * MID)));
            beach_ball(fx, &on, scene.geo.front(), look, age);
        }
        Motif::Drumheads => drumhead(fx, land, top, ring, look, age),
        _ => shell(fx, me, land, on.is_some(), look, age, seed),
    }
    if !(0.0..0.9).contains(&age) {
        return;
    }
    let pool = if look.motif == Motif::BeachBall { 0.5 } else { 0.9 };
    fx.pool(land, 140.0, ring, pool * (1.0 - seg(age, 0.0, 0.4)));
    fx.shock(land, 165.0, seg(age, 0.0, 0.5), ring);
    if look.motif != Motif::BeachBall {
        fx.scorch(land, 84.0, 1.0 - seg(age, 0.5, 0.9), seed);
        fx.chips(up(land, 12.0), None, age, 0.8, 12, 300.0, BOARD, 9 + seed);
    }
    fx.dust(land, 100.0, seg(age, 0.0, 0.6), 4 + seed);
    fx.flash(up(land, 80.0), look.col, 1.3, 130.0, age);
}

/// What flies up when the boards break.
const BOARD: V3 = [124.0, 108.0, 146.0];

/// The Euphonium: its bell turned up like a mortar's coughs a finned shell high over the heads, that comes down nose
/// first and bursts.
fn shell(fx: &mut Fx, me: (f64, f64), land: (f64, f64), taken: bool, look: Look, age: f64, seed: u64) {
    const FIRED: f64 = -0.5;
    let brass = look.col;
    // the mortar over its head
    if (-0.62..-0.12).contains(&age) {
        let out = eo(seg(age, -0.62, FIRED)) * (1.0 - ei(seg(age, -0.26, -0.12)));
        let kick = 12.0 * bump(seg(age, FIRED, FIRED + 0.14));
        let k = 0.3 + 0.7 * out;
        let q = |x: f64, y: f64| (x * k, y * k);
        let mut bell = Tool::new(upright((me.0, me.1 - 4.0), MID + 30.0 - kick));
        bell.slab(
            &[
                q(-9.0, 0.0),
                q(9.0, 0.0),
                q(13.0, 26.0),
                q(30.0, 46.0),
                q(-30.0, 46.0),
                q(-13.0, 26.0),
            ],
            brass,
        )
        .metal()
        .oval(q(0.0, 46.0), 32.0 * k, 26.0 * k, brass)
        .metal()
        .oval(q(0.0, 46.0), 23.0 * k, 18.0 * k, mix(brass, INK, 0.8));
        fx.tool(bell);
        let mouth = up((me.0, me.1 - 4.0), MID + 84.0);
        let since = age - FIRED;
        fx.star(mouth, 46.0, brass, since, 5);
        for i in 0..5u64 {
            let at = polar(me, i as f64 * dmath::TAU / 5.0, 12.0 + 60.0 * eo(seg(since, 0.0, 0.4)));
            fx.puff(up(at, MID + 84.0), 24.0, SMOKE, seg(since, 0.0, 0.42), 70 + i);
        }
        fx.flash(mouth, brass, 1.0, 90.0, since);
    }
    let start = up((me.0, me.1 - 4.0), MID + 74.0);
    shell_down(fx, start, (land, taken), brass, 1.0, -FIRED, age, seed);
}

/// A finned shell with bands of `brass`, `k` times the mortar's size, that leaves `start`, comes down nose first on `land` (on
/// whoever stands there, if it is `taken`) after `flies` seconds, its smoke hanging behind it, and bursts; `age` after that.
#[allow(clippy::too_many_arguments)]
pub(super) fn shell_down(
    fx: &mut Fx,
    start: P3,
    (land, taken): ((f64, f64), bool),
    brass: V3,
    k: f64,
    flies: f64,
    age: f64,
    seed: u64,
) {
    if !(-flies..0.85).contains(&age) {
        return;
    }
    let end = if taken { 2.0 * MID + 6.0 } else { 26.0 };
    let high = 120.0 + 0.16 * dist((start.0, start.1), land);
    let at = |u: f64| -> P3 {
        up(
            along((start.0, start.1), land, u),
            lerp(start.2, end, u) + high * bump(u),
        )
    };
    let puffs = (11.0 * k).round();
    if age < 0.34 {
        for i in 0..puffs as u64 {
            let born = flies * ((i as f64 + 0.4) / puffs - 1.0);
            let p = at(seg(born, -flies, 0.0));
            fx.puff(
                (p.0, p.1, p.2 + 14.0 * (age - born).max(0.0)),
                (15.0 + i as f64 * 0.6) * k.max(0.6),
                SMOKE,
                (age - born) / 0.42,
                90 + i + seed,
            );
        }
    }
    if age < 0.0 {
        let u = seg(age, -flies, 0.0);
        let (p, next) = (at(u), at((u + 0.03).min(1.03)));
        let way = (next.0 - p.0, next.1 - p.1, next.2 - p.2);
        let mut s = Tool::new(Place::axis(p, way));
        let steel = [92.0, 98.0, 120.0];
        let q = |all: &[(f64, f64)]| -> Vec<(f64, f64)> { all.iter().map(|p| (p.0 * k, p.1 * k)).collect() };
        s.slab(
            &q(&[(-20.0, 0.0), (-36.0, 17.0), (-38.0, 0.0), (-36.0, -17.0)]),
            mix(brass, WHITE, 0.4),
        )
        .slab(
            &q(&[
                (-26.0, 5.0),
                (-12.0, 13.0),
                (10.0, 14.0),
                (22.0, 9.0),
                (30.0, 0.0),
                (22.0, -9.0),
                (10.0, -14.0),
                (-12.0, -13.0),
                (-26.0, -5.0),
            ]),
            steel,
        )
        .metal()
        .slab(&q(&[(-8.0, 13.0), (0.0, 14.0), (0.0, -14.0), (-8.0, -13.0)]), brass)
        .slab(
            &q(&[(13.0, 13.0), (22.0, 9.0), (30.0, 0.0), (22.0, -9.0), (13.0, -13.0)]),
            RED,
        );
        fx.tool(s);
        fx.glow(at((u - 0.05).max(0.0)), 40.0 * k, [255.0, 150.0, 60.0], 0.5);
        // its shadow on the boards, growing under it
        let u = ei(seg(age, -0.84 * flies, 0.0));
        fx.floor().disc(land, (12.0 + 40.0 * u) * k, INK, 0.35 + 0.3 * u);
    }
    // the burst
    let mid = if taken {
        behind(up(land, MID + 10.0), 50.0)
    } else {
        up(land, 34.0 * k)
    };
    fireball(fx, mid, 68.0 * k, age, seed);
    fx.chips(
        up(land, 30.0),
        None,
        age,
        0.75,
        (7.0 * k).round() as u64,
        340.0,
        [92.0, 98.0, 120.0],
        40 + seed,
    );
    if age >= 0.0 {
        fx.sparks(
            up(land, 40.0),
            [255.0, 190.0, 90.0],
            (22.0 * k * k).round() as usize,
            age,
            6 + seed,
        );
        fx.glow(
            up(land, 30.0),
            120.0 * k,
            [255.0, 140.0, 50.0],
            0.6 * (1.0 - seg(age, 0.0, 0.3)),
        );
    }
}

const SMOKE: V3 = [176.0, 168.0, 190.0];
const RED: V3 = [226.0, 52.0, 58.0];

/// A burst of fire round `at`, `r` out: a billowing ball of it with a white heart, breaking up into smoke.
fn fireball(fx: &mut Fx, at: P3, r: f64, age: f64, seed: u64) {
    if !(0.0..0.85).contains(&age) {
        return;
    }
    const BURNS: f64 = 0.38;
    let u = seg(age, 0.0, BURNS);
    if u < 1.0 {
        // it swells at once, then rolls up, its fire going from white to red before the smoke closes over it
        let grow = 0.82 + 0.34 * eo(2.2 * u) + 0.08 * u;
        let rise = 46.0 * u * u;
        let page = Place::facing((at.0, at.1, at.2 + rise), 0.9 * u + seed as f64);
        let mut ball = Tool::new(page);
        // (its body, so it closes in on itself as it dies and never opens into a ring)
        let dying = 1.0 - ei(seg(u, 0.55, 1.0));
        ball.dot(
            (0.0, 0.0),
            r * 0.74 * grow * dying,
            mix([214.0, 62.0, 34.0], [104.0, 78.0, 92.0], u * u),
        );
        for (n, out, size, col, left) in [
            (
                8,
                0.68,
                0.40,
                mix([214.0, 62.0, 34.0], [112.0, 86.0, 100.0], u * u),
                1.0 - 0.45 * ei(seg(u, 0.6, 1.0)),
            ),
            (
                7,
                0.52,
                0.36,
                mix([255.0, 132.0, 34.0], [226.0, 84.0, 34.0], u),
                1.0 - seg(u, 0.4, 0.8),
            ),
            (6, 0.30, 0.32, [255.0, 214.0, 84.0], 1.0 - seg(u, 0.25, 0.7)),
        ] {
            for i in 0..n {
                let an = (f64::from(i) + 0.3 * f64::from(n)) * dmath::TAU / f64::from(n);
                // (each lobe boils in its own time)
                let wild =
                    0.86 + 0.14 * f64::from((i * 5 + n) % 3) * (0.6 + 0.4 * dmath::cos(9.0 * u + f64::from(i * 2)));
                if left > 0.3 {
                    ball.dot(
                        polar((0.0, 0.0), an, r * out * grow * wild * (0.35 + 0.65 * dying)),
                        r * size * wild * left,
                        col,
                    );
                }
            }
        }
        if u < 0.4 {
            ball.dot((0.0, 0.0), r * 0.34 * (1.0 - 1.6 * u), WHITE).hot();
        }
        fx.tool(ball);
    }
    for i in 0..9u64 {
        let an = (i as f64 + 0.3) * dmath::TAU / 9.0;
        let u = seg(age, 0.6 * BURNS + 0.02 * (i % 3) as f64, 0.85);
        if u > 0.0 {
            let p = Place::facing(at, 0.0).point(polar((0.0, 0.0), an, r * (0.55 + 0.5 * eo(u))));
            let col = mix([120.0, 84.0, 88.0], SMOKE, u);
            fx.puff((p.0, p.1, p.2.max(4.0) + 34.0 * u), 0.46 * r, col, u, 120 + i + seed);
        }
    }
}

/// A beach ball, `r` in radius, squashed by `flat` (0: round) and turned by `spin`, standing on height `foot` at `at`.
fn striped_ball(fx: &mut Fx, at: (f64, f64), foot: f64, r: f64, (flat, spin): (f64, f64), look: Look) {
    let (rx, ry) = (r * (1.0 + 0.32 * flat), r * (1.0 - 0.36 * flat));
    let place = Place::facing(up(at, foot + ry), 0.0);
    let rim = |a: f64| (rx * dmath::cos(a), ry * dmath::sin(a));
    let pole = (0.42 * rx * dmath::cos(spin * 0.6), 0.42 * ry * dmath::sin(spin * 0.6));
    let mut ball = Tool::new(place);
    ball.oval((0.0, 0.0), rx, ry, WHITE);
    let cols = [look.col, WHITE, look.hi, WHITE, [255.0, 206.0, 50.0], WHITE];
    for (i, col) in cols.into_iter().enumerate() {
        if i % 2 == 1 {
            continue;
        }
        let (a0, a1) = (
            spin + i as f64 * dmath::TAU / 6.0,
            spin + (i as f64 + 1.0) * dmath::TAU / 6.0,
        );
        let mut gore = vec![pole];
        gore.extend((0..=6).map(|j| rim(lerp(a0, a1, f64::from(j) / 6.0))));
        ball.slab(&gore, col);
    }
    ball.dot(pole, 0.15 * r, WHITE)
        .oval((-0.38 * rx, 0.48 * ry), 0.2 * rx, 0.13 * ry, WHITE)
        .hot();
    fx.tool(ball);
}

/// The Tenor Sax: the front rows bat a big beach ball up onto the stage; it lands with a squash on the first one, bounces on
/// to the others (`on`: when it is there, where, and how high that one is), and hops off again toward the crowd.
fn beach_ball(fx: &mut Fx, on: &[(f64, (f64, f64), f64)], front: f64, look: Look, age: f64) {
    const R: f64 = 40.0;
    let (land, top) = (on[0].1, on[0].2);
    let from = (land.0 + 46.0, front + 110.0);
    if (-0.62..0.0).contains(&age) {
        let u = seg(age, -0.62, 0.0);
        let at = |u: f64| up(along(from, land, u), lerp(-20.0, top, u) + 170.0 * bump(u));
        let (p, trail) = (at(u), (0..8).map(|i| at((u - 0.02 * f64::from(7 - i)).max(0.0))));
        let trail: Vec<P3> = trail.map(|q| (q.0, q.1, q.2 + R)).collect();
        fx.trail(&trail, 1.5 * R, mix(look.hi, WHITE, 0.3), 0.32);
        // (batted, it is stretched the way it goes)
        striped_ball(
            fx,
            (p.0, p.1),
            p.2,
            R,
            (-0.35 * (1.0 - seg(u, 0.0, 0.25)), age * 9.0),
            look,
        );
        let since = age + 0.62;
        fx.star(up(from, 0.0), 40.0, look.hi, since, 3);
        fx.flash(up(from, 20.0), look.hi, 1.0, 80.0, since);
    }
    // it squashes flat on each and springs up
    let squash = |since: f64| {
        if since < 0.06 {
            1.0
        } else {
            (1.0 - seg(since, 0.06, 0.13)) - 0.35 * bump(seg(since, 0.13, 0.34))
        }
    };
    for w in on.windows(2) {
        let ((t0, a, h0), (t1, b, h1)) = (w[0], w[1]);
        if !(t0..t1).contains(&age) {
            continue;
        }
        let hop = seg(age, t0 + 0.05, t1);
        let at = |u: f64| up(along(a, b, u), lerp(h0, h1, u) + (76.0 + 0.10 * dist(a, b)) * bump(u));
        let trail: Vec<P3> = (0..8).map(|i| at((hop - 0.05 * f64::from(7 - i)).max(0.0))).collect();
        let trail: Vec<P3> = trail.into_iter().map(|q| (q.0, q.1, q.2 + R)).collect();
        fx.trail(&trail, 1.4 * R, mix(look.hi, WHITE, 0.3), 0.3);
        let p = at(hop);
        striped_ball(fx, (p.0, p.1), p.2, R, (squash(age - t0).max(-0.4), -age * 11.0), look);
    }
    let (t, last, high) = on[on.len() - 1];
    let since = age - t;
    if (0.0..0.95).contains(&since) {
        let hop = seg(since, 0.07, 0.52);
        let next = (last.0 - 34.0, last.1 + 105.0);
        let (at, foot) = if hop < 1.0 {
            (along(last, next, hop), high * (1.0 - hop) + 96.0 * bump(hop))
        } else {
            let u = seg(since, 0.52, 0.95);
            (
                along(next, (next.0 - 30.0, next.1 + 90.0), u),
                56.0 * bump(u) - 40.0 * u * u,
            )
        };
        let r = R * (1.0 - ei(seg(since, 0.72, 0.95)));
        if r > 3.0 {
            striped_ball(fx, at, foot, r, (squash(since).max(-0.4), -age * 7.0), look);
        }
        fx.dust(next, 44.0, seg(since, 0.52, 0.9), 15);
    }
    for (i, &(t, at, high)) in on.iter().enumerate() {
        // boing: a ring of air off it, and the water it brought from the crowd
        let since = age - t;
        if since < 0.0 {
            continue;
        }
        let u = seg(since, 0.0, 0.3);
        fx.ring3(
            up(at, high + 8.0),
            58.0 + 70.0 * eo(u),
            13.0 * (1.0 - u),
            WHITE,
            1.0 - u,
        );
        fx.splash(
            up(at, high + 20.0),
            since,
            0.8,
            9,
            380.0,
            [120.0, 206.0, 255.0],
            51 + i as u64,
        );
    }
}

/// A drum standing with its foot at height `h0` over `at`: `r` in radius and `tall`, its `skin` hit `hit` hard now.
#[allow(clippy::too_many_arguments)]
fn drum(at: (f64, f64), h0: f64, r: f64, tall: f64, shell: V3, hoop: V3, skin: V3, hit: f64) -> Tool {
    let mut d = Tool::new(upright(at, h0));
    let mut side = bow((0.0, 0.0), (r, r), -dmath::PI, 0.0, 12);
    side.extend([(r, tall), (-r, tall)]);
    d.slab(&side, shell);
    for x in [-0.62, 0.0, 0.62] {
        let y = -r * (1.0f64 - x * x).sqrt();
        d.rod((x * r, y + 6.0), (x * r, y + tall - 6.0), 2.4, hoop).metal();
    }
    let band = |y: f64| bow((0.0, y), (r, r), -dmath::PI, 0.0, 12);
    d.taper(&band(3.0), 3.4, 3.4, hoop)
        .oval((0.0, tall), r + 3.0, r + 3.0, hoop)
        .oval((0.0, tall), r - 3.0, r - 3.0, skin);
    if hit > 0.0 {
        // the skin is pressed in and ripples
        let dark = mix(skin, [150.0, 110.0, 120.0], 0.55 * hit);
        d.oval((0.0, tall), 0.72 * r, 0.72 * r, dark)
            .oval((0.0, tall), 0.55 * r, 0.55 * r, skin)
            .oval((0.0, tall), 0.30 * r, 0.30 * r, dark)
            .oval((0.0, tall), 0.16 * r, 0.16 * r, skin);
    }
    d
}

/// The Drums: a tom drops onto the square, two sticks crack down on it, and its skin's rings ripple out standing in
/// the air.
fn drumhead(fx: &mut Fx, land: (f64, f64), top: f64, ring: V3, look: Look, age: f64) {
    const DOWN: f64 = -0.2;
    let (r, tall) = (if top > 0.0 { 38.0 } else { 44.0 }, 56.0);
    if (-0.5..0.62).contains(&age) {
        let fall = 230.0 * (1.0 - ei(seg(age, -0.5, DOWN)));
        let hop = 12.0 * bump(seg(age, DOWN, DOWN + 0.12)) + 16.0 * bump(seg(age, 0.04, 0.2));
        let left = 1.0 - ei(seg(age, 0.46, 0.62));
        let hit = if age < 0.0 { 0.0 } else { 1.0 - seg(age, 0.0, 0.4) };
        if left > 0.08 {
            let d = drum(
                land,
                top + fall + hop,
                r * left,
                tall * left,
                look.col,
                [214.0, 216.0, 228.0],
                look.hi,
                hit,
            );
            fx.tool(d);
        }
        let head = top + tall + hop + 4.0;
        for (side, k) in [(1.0, 0.0), (-1.0, 0.03)] {
            if (-0.24..0.36).contains(&age) {
                let (lean, away) = swing(age - k * f64::from(age > 0.0), 0.2, 0.7, 0.55);
                let lean = if side > 0.0 { lean } else { dmath::PI - lean };
                let at = up((land.0 + side * 12.0, land.1 + 3.0), head + 62.0 * away);
                mallet(fx, at, lean, 72.0, 6.5, [222.0, 176.0, 112.0], [246.0, 226.0, 184.0]);
            }
        }
        fx.dust(land, 62.0, seg(age, DOWN, 0.1), 8);
    }
    if age >= 0.0 {
        // the skin's rings, one after another, each lower and wider
        let light = mix(ring, WHITE, 0.5);
        for i in 0..3 {
            let u = seg(age, 0.09 * f64::from(i) - 0.03, 0.09 * f64::from(i) + 0.42);
            if u > 0.0 && u < 1.0 {
                fx.ring3(
                    up(land, 34.0 * (1.0 - 0.7 * u) + 4.0),
                    62.0 + 96.0 * eo(u),
                    13.0 * (1.0 - u) + 3.0,
                    if i == 1 { light } else { ring },
                    (2.4 * (1.0 - u)).min(1.0),
                );
            }
        }
        fx.shock(land, 165.0, seg(age, 0.12, 0.62), light);
        fx.sparks(up(land, top + tall + 10.0), look.col, 14, age, 12);
        fx.glow(up(land, top + tall), 70.0, look.col, 0.5 * (1.0 - seg(age, 0.0, 0.25)));
    }
}

/// The Organ: a rank of its pipes bursts up through the boards, the tallest in the middle, blows steam and sinks again.
fn pipes(fx: &mut Fx, land: (f64, f64), taken: bool, look: Look, age: f64, seed: u64) {
    if !(-0.16..1.0).contains(&age) {
        return;
    }
    // (behind whoever stands there)
    let foot = (land.0, land.1 - if taken { 34.0 } else { 6.0 });
    let metal = mix(look.col, [96.0, 104.0, 148.0], 0.55);
    // the hole they come through, its boards stood up round it
    let open = eo(seg(age, -0.14, 0.0)) * (1.0 - seg(age, 0.62, 0.8));
    if open > 0.0 {
        fx.floor().ellipse(foot, 70.0 * open, 26.0 * open, INK, 0.92);
        for i in 0..9u64 {
            let an = (i as f64 + 0.5) * dmath::TAU / 9.0;
            let at = (foot.0 + 68.0 * dmath::cos(an), foot.1 + 26.0 * dmath::sin(an));
            let mut board = Tool::new(upright(at, 0.0));
            let (h, lean) = ((20.0 + 7.0 * (i % 3) as f64) * open, 13.0 * dmath::cos(an));
            board.slab(
                &[(-9.0, -3.0), (9.0, -3.0), (5.0 + lean, h), (-3.0 + lean, 0.8 * h)],
                if i % 2 == 0 { BOARD } else { [96.0, 82.0, 122.0] },
            );
            fx.tool(board);
        }
    }
    for (i, (x, tall)) in [(0.0, 128.0), (-24.0, 104.0), (24.0, 104.0), (-46.0, 80.0), (46.0, 80.0)]
        .into_iter()
        .enumerate()
    {
        let late = 0.025 * i.div_ceil(2) as f64;
        // the tallest is up as it strikes, and they shake
        let rise = eo(seg(age, -0.11 + late, 0.02 + late));
        let over = 14.0 * bump(seg(age, 0.0, 0.16));
        let sunk = ei(seg(age, 0.42 + late, 0.66 + late));
        let h = tall * rise * (1.0 - sunk) + over * rise;
        if h < 6.0 {
            continue;
        }
        let shake = 1.6 * dmath::sin(age * 95.0 + i as f64) * (1.0 - seg(age, 0.0, 0.42));
        let at = (foot.0 + x + shake, foot.1 + if i == 0 { 0.0 } else { 3.0 * i as f64 });
        let r = if i == 0 { 13.0 } else { 11.0 };
        let mut pipe = Tool::new(upright(at, 0.0));
        // (what is still under the boards is cut)
        let y = |up: f64| (up - (tall - h)).max(0.0);
        pipe.rod((0.0, 0.0), (0.0, h), r, metal).rod(
            (-0.42 * r, 2.0),
            (-0.42 * r, h - 14.0),
            0.13 * r,
            [236.0, 240.0, 255.0],
        );
        if y(46.0) > 4.0 {
            // its mouth, over its gilded lip
            pipe.slab(&[(-7.0, y(30.0)), (7.0, y(30.0)), (0.0, y(12.0))], look.hi)
                .slab(
                    &[
                        (-7.0, y(30.0)),
                        (7.0, y(30.0)),
                        (7.0, y(41.0)),
                        (0.0, y(49.0)),
                        (-7.0, y(41.0)),
                    ],
                    INK,
                );
        }
        pipe.rod((-r, h - 12.0), (r, h - 12.0), 3.2, look.hi)
            .metal()
            .oval((0.0, h), r + 1.0, r * 0.8, mix(metal, WHITE, 0.3))
            .oval((0.0, h), 0.68 * r, r * 0.5, INK);
        fx.tool(pipe);
        // steam out of it
        for j in 0..4u64 {
            let born = late + 0.07 * j as f64;
            let u = seg(age, born, born + 0.4);
            if u > 0.0 && age < 0.62 {
                let side = 14.0 * (rndish(i as u64 * 5 + j) - 0.5) * (1.0 + 2.0 * u);
                fx.puff(
                    (at.0 + side, at.1 - 4.0, tall + 8.0 + 52.0 * eo(u)),
                    11.0 + 15.0 * u,
                    [232.0, 234.0, 246.0],
                    u,
                    i as u64 * 9 + j,
                );
            }
        }
    }
    if age >= 0.0 {
        fx.star(behind(up(foot, 24.0), 26.0), 104.0, look.hi, age, 31 + seed);
        fx.chips(
            up(foot, 14.0),
            None,
            age,
            0.9,
            12,
            380.0,
            [150.0, 126.0, 160.0],
            61 + seed,
        );
        fx.glow(up(foot, 60.0), 90.0, look.hi, 0.4 * (1.0 - seg(age, 0.0, 0.3)));
    }
}

/// A number from 0 to 1 for `i`.
fn rndish(i: u64) -> f64 {
    crate::bold::px::rnd(17, i)
}

/// A round line through `ends`, `n` steps to a stretch.
fn smooth(ends: &[(f64, f64)], n: usize) -> Vec<(f64, f64)> {
    let at = |i: isize| ends[i.clamp(0, ends.len() as isize - 1) as usize];
    let mut out = Vec::with_capacity((ends.len() - 1) * n + 1);
    for i in 0..ends.len() as isize - 1 {
        let [p, q, r, s] = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        let one = |p: f64, q: f64, r: f64, s: f64, u: f64| {
            0.5 * (2.0 * q
                + (r - p) * u
                + (2.0 * p - 5.0 * q + 4.0 * r - s) * u * u
                + (3.0 * q - p - 3.0 * r + s) * u * u * u)
        };
        out.extend((0..n).map(|j| {
            let u = j as f64 / n as f64;
            (one(p.0, q.0, r.0, s.0, u), one(p.1, q.1, r.1, s.1, u))
        }));
    }
    out.push(at(ends.len() as isize));
    out
}

/// Throw: the Cello hugs a neighbour with its two long arms, its bow and its neck, and throws it over its head.
pub(super) fn embrace(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64) {
    let Some(w) = s.thrown.or(s.hits.first().map(|h| h.who)) else {
        return;
    };
    if !(-0.28..1.1).contains(&age) {
        return;
    }
    let me = scene.at(s.from);
    let at0 = s.hits.iter().find(|h| h.who == w).map_or(me, |h| scene.at(h.at));
    let ang = angle(me, at0);
    let fly = p.beat / 2.0;
    let there = |t: f64| scene.fighters.ball3(w, t).map(|b| b.0);
    // the arms: open wide, shut round it on the strike, up with it and let go over the top
    let freed = 0.34 * fly;
    let open = if age < 0.0 {
        1.0 - ei(seg(age, -0.24, 0.0))
    } else {
        eo(seg(age, freed, freed + 0.12))
    };
    let out = eo(seg(age, -0.28, -0.1)) * (1.0 - ei(seg(age, freed + 0.03, freed + 0.17)));
    let held = there(s.t + age.min(freed)).unwrap_or(up(at0, MID));
    if out > 0.05 {
        let chest = up(polar(me, ang, 24.0), MID + 42.0);
        let way = (held.0 - chest.0, held.1 - chest.1, held.2 - chest.2);
        let long = (way.0 * way.0 + way.1 * way.1 + way.2 * way.2).sqrt().min(150.0);
        let place = Place::axis(chest, way);
        let reach = long * out;
        for side in [1.0, -1.0] {
            // a round arm: out from the shoulder, wide round the ball, and its hand curling in behind it
            // (the nearer one, the neck, holds it higher: the ring under it says whose side it is on)
            let near = side < 0.0;
            let wide = lerp(if near { 29.0 } else { 54.0 }, 96.0, open);
            let hug = lerp(1.0, 0.5, open);
            let elbow = (0.62 * reach, side * wide * 1.08);
            let far = (
                reach + lerp(50.0, 40.0, open),
                side * lerp(if near { 22.0 } else { 40.0 }, 92.0, open),
            );
            let hand = (reach + lerp(62.0, 68.0, open) * out, side * lerp(4.0, 64.0, open));
            let ends = [
                (-2.0, side * 7.0),
                (0.16 * reach, side * if near { 0.4 } else { 0.7 } * wide),
                elbow,
                far,
                hand,
            ];
            let arm = smooth(&ends, 5);
            // (each is seen among the balls by its own middle, and the nearer one runs before them)
            let mid = place.point(elbow);
            let here = |q: (f64, f64)| (q.0 - elbow.0, q.1 - elbow.1);
            let pts: Vec<(f64, f64)> = arm.iter().map(|&q| here(q)).collect();
            // the same line, moved `by` toward what it holds
            let inside = |by: f64| -> Vec<(f64, f64)> {
                (0..pts.len())
                    .map(|i| {
                        let (p, q) = (pts[i.saturating_sub(1)], pts[(i + 1).min(pts.len() - 1)]);
                        polar(pts[i], angle(p, q) - side * dmath::PI / 2.0, by)
                    })
                    .collect()
            };
            let end = pts[pts.len() - 1];
            let mut tool = Tool::new(Place { at: mid, ..place });
            if side > 0.0 {
                // the bow: a stout stick, its ribbon of white hair inside it, the black frog with its gold screw in the fist
                let hair = inside(13.0 * hug + 3.0);
                tool.taper(&hair, 5.0, 5.0, [250.0, 244.0, 226.0])
                    .taper(&pts, 9.5, 7.0, mix(look.col, [206.0, 96.0, 40.0], 0.35))
                    .dot(end, 14.0, [52.0, 40.0, 52.0])
                    .dot(end, 5.6, [255.0, 214.0, 110.0]);
            } else {
                // the neck: a thick dark fingerboard with two strings along it, pegs, and the scroll curling at its end
                let along_end = angle(pts[pts.len() - 3], end);
                for (back, out) in [(26.0, 21.0), (26.0, -21.0), (42.0, 19.0), (42.0, -19.0)] {
                    let foot = polar(end, along_end + dmath::PI, back);
                    tool.rod(
                        foot,
                        polar(foot, along_end + dmath::PI / 2.0, out),
                        4.0,
                        [58.0, 40.0, 44.0],
                    );
                }
                tool.taper(&pts, 9.5, 8.5, [96.0, 52.0, 48.0])
                    .taper(&inside(3.0), 0.8, 0.8, [255.0, 226.0, 160.0])
                    .dot(end, 17.0, mix(look.col, [214.0, 104.0, 44.0], 0.4))
                    .dot(end, 10.0, mix(look.col, INK, 0.62))
                    .dot(end, 5.4, mix(look.col, [214.0, 104.0, 44.0], 0.4));
            }
            fx.tool(tool);
        }
    }
    if age < 0.0 {
        return;
    }
    // squeezed: light round it, no star over its face
    let hug = 1.0 - seg(age, 0.0, 0.16);
    fx.ring3(up(at0, MID), 96.0 - 16.0 * hug, 11.0 * hug, look.hi, hug);
    fx.pool(at0, 90.0, look.col, 1.1 * (1.0 - seg(age, 0.0, 0.3)));
    fx.flash(up(at0, 90.0), look.col, 1.2, 100.0, age);
    // the heavy trail of its flight
    if age < fly + 0.08 {
        let from = (age - 0.22).max(0.0);
        let mut path: Vec<P3> = (0..=14)
            .filter_map(|i| there(s.t + lerp(from, age.min(fly), f64::from(i) / 14.0)))
            .collect();
        // (it stops short of the ball, so who flies stays seen)
        if let Some(&last) = path.last() {
            path.retain(|q| {
                let d = (q.0 - last.0, q.1 - last.1, q.2 - last.2);
                d.0 * d.0 + d.1 * d.1 + d.2 * d.2 > 80.0 * 80.0
            });
        }
        let left = 1.0 - seg(age, 0.8 * fly, fly + 0.08);
        fx.trail(&path, 78.0 * left, look.col, 0.42 * left);
        fx.trail(&path, 34.0 * left, look.hi, 0.42 * left);
    }
    // and it comes down like a piano
    let Some(h) = s.hits.first().filter(|h| h.path.len() > 1) else {
        return;
    };
    let (end, since) = (scene.at(*h.path.last().unwrap_or(&h.at)), age - fly);
    if since >= 0.0 {
        fx.scorch(end, 86.0, 1.0 - seg(since, 0.3, 0.7), 19);
        fx.shock(end, 175.0, seg(since, 0.0, 0.45), look.col);
        fx.dust(end, 104.0, seg(since, 0.0, 0.6), 21);
        fx.dust(end, 66.0, seg(since, 0.04, 0.5), 22);
        for i in 0..6u64 {
            let an = (i as f64 + 0.5) * dmath::TAU / 6.0;
            fx.chips(
                up(polar(end, an, 58.0), 6.0),
                Some(an),
                since,
                0.7,
                2,
                280.0,
                BOARD,
                80 + i,
            );
        }
        fx.ring3(
            up(end, 10.0),
            92.0 + 60.0 * eo(seg(since, 0.0, 0.3)),
            16.0 * (1.0 - seg(since, 0.0, 0.3)),
            look.hi,
            1.0 - seg(since, 0.1, 0.3),
        );
        fx.flash(up(end, 80.0), look.col, 1.5, 120.0, since);
    }
}

/// Swap: trades places, then bumps the other one on.
pub(super) fn swap(fx: &mut Fx, scene: &Scene, p: &Play, s: &Strike, look: Look, age: f64) {
    if s.swap.is_none() && s.hits.is_empty() {
        return;
    }
    let me = scene.at(s.from);
    // (where the other stood: what pushes it on after sets off from the mover's square)
    let them = match s.swap {
        Some(b) => scene.ball(b, s.t - 1e-3, me),
        None => s.hits.first().map_or(me, |h| scene.at(h.at)),
    };
    let fly = p.beat / 2.0;
    match look.motif {
        Motif::Twelfth => twelfth(fx, (me, them), fly, look, age),
        _ => {
            // (it glides over by itself, and is there as it strikes)
            swan(fx, (me, them), GLIDES, look, age + GLIDES);
        }
    }
}

/// The Clarinet: twelve notes light up along an arch over to the other's square, it runs up them and they ring as it
/// passes; both squares snap with light as it goes and as it lands.
fn twelfth(fx: &mut Fx, (me, them): ((f64, f64), (f64, f64)), fly: f64, look: Look, age: f64) {
    let far = dist(me, them);
    let high = 92.0 + 0.10 * far;
    let way = angle(me, them);
    // toward the camera or away from it the arch would hide the two: there it is a bridge with a rail of notes on either
    // side of them; else one stave, seen from its side
    let rails: &[f64] = if dmath::sin(way).abs() > 0.8 {
        &[-1.0, 1.0]
    } else {
        &[0.0]
    };
    let n = ((far / 30.0) as usize).clamp(if rails.len() > 1 { 4 } else { 6 }, 12);
    let over = (0.5 - 42.0 / far.max(1.0)).clamp(0.02, 0.12);
    let aside = dmath::sin(way).abs();
    let at = |rail: f64, u: f64, h: f64| -> P3 {
        let p = along(me, them, lerp(-over, 1.0 + over, u));
        if rail == 0.0 {
            // (lying over a little when it runs aslant, so its lines stay apart)
            let lean = if way.abs() > dmath::PI / 2.0 { -1.0 } else { 1.0 };
            (p.0 + lean * 0.5 * aside * h, p.1, 58.0 + h + high * bump(u))
        } else {
            (
                p.0 + rail * (66.0 + 0.8 * h + 16.0 * bump(u)),
                p.1,
                26.0 + 0.6 * h + 0.9 * high * bump(u),
            )
        }
    };
    if (-0.3..fly + 0.35).contains(&age) {
        // the stave the notes sit on
        let drawn = eo(seg(age, -0.3, -0.04));
        let left = 1.0 - seg(age, fly, fly + 0.3);
        let lines = if rails.len() > 1 { 2 } else { 3 };
        for (rail, line) in rails.iter().flat_map(|&r| (0..lines).map(move |l| (r, l))) {
            let h = 15.0 * f64::from(line) - 4.0;
            let pts: Vec<P3> = (0..=16).map(|i| at(rail, drawn * f64::from(i) / 16.0, h)).collect();
            let band = Band {
                pts: pts.into_iter().map(|p| (p, 2.6)).collect(),
                col: look.hi,
                core: 0.0,
                ink: true,
                a: left,
            };
            fx.band(band, 2);
        }
        for (rail, i) in rails.iter().flat_map(|&r| (0..n).map(move |i| (r, i))) {
            // (the two rails' notes stand between each other's)
            let u = lerp(0.06, 0.94, (i as f64 + 0.25 * rail) / (n - 1) as f64).clamp(0.02, 0.98);
            let born = -0.3 + 0.26 * u;
            let pop = seg(age, born, born + 0.07);
            if pop <= 0.0 {
                continue;
            }
            // struck as the ball runs over it, it jumps and goes
            let since = age - fly * u;
            let gone = ei(seg(since, 0.1, 0.34));
            let size = 36.0 * (eo(pop) + 0.35 * bump(seg(since, 0.0, 0.14))) * (1.0 - gone);
            if size < 4.0 {
                continue;
            }
            let lit = since > 0.0;
            let up_and_down = if i % 2 == 0 { -2.0 } else { 16.0 };
            let col = if lit { [255.0, 206.0, 70.0] } else { WHITE };
            let p = at(rail, u, up_and_down);
            let p = (p.0, p.1, p.2 + 10.0 + 34.0 * eo(seg(since, 0.0, 0.3)));
            fx.note(p, size, col, 0.16 * dmath::sin(i as f64 * 2.1));
            if lit {
                fx.glow(p, 26.0, [255.0, 214.0, 110.0], 0.45 * (1.0 - gone));
            }
        }
    }
    // the snaps: a hard cross of light at each square, as it leaves and as it lands
    let gold = [255.0, 222.0, 120.0];
    for (sq, from, seed) in [(me, 0.0, 3), (them, 0.0, 4), (them, fly, 5), (me, fly, 6)] {
        let since = age - from;
        if !(0.0..0.3).contains(&since) {
            continue;
        }
        let u = since / 0.3;
        let r = 60.0 + 44.0 * eo(u);
        for i in 0..4 {
            let an = f64::from(i) * dmath::TAU / 4.0 + dmath::PI / 4.0;
            let (p, q) = (polar(sq, an, r), polar(sq, an, r + 46.0 * (1.0 - u) + 4.0));
            fx.beam(up(p, 8.0), up(q, 8.0), 11.0 * (1.0 - u), gold, 1.0 - 0.5 * u);
        }
        fx.pool(sq, 74.0, gold, 1.2 * (1.0 - u));
        fx.flash(up(sq, 80.0), gold, 1.0, 80.0, since);
        if from > 0.0 {
            fx.dust(sq, 62.0, u, seed);
            fx.shock(sq, 104.0, u, gold);
        }
    }
}

/// How long the English Horn's swan is on its way, seconds.
pub(super) const GLIDES: f64 = 0.5;

/// The English Horn: a white swan opens its wings before it and glides low over the boards at whom it strikes, its wake
/// spreading behind it like water.
fn swan(fx: &mut Fx, (me, them): ((f64, f64), (f64, f64)), fly: f64, look: Look, age: f64) {
    if !(-0.3..fly + 0.6).contains(&age) {
        return;
    }
    let ang = angle(me, them);
    let water = [150.0, 206.0, 255.0];
    // (its bill is there before it: its body stops a neck short)
    let u = seg(age, 0.0, fly);
    let gone = (dist(me, them) - 92.0).max(0.0) * u * u * (3.0 - 2.0 * u);
    let foot = polar(me, ang, gone);
    // the wake: a V of ripples behind it and rings where it has been
    let left = 1.0 - seg(age, fly + 0.1, fly + 0.6);
    if age >= 0.0 {
        for side in [-1.0, 1.0] {
            for k in 0..3 {
                let back = (gone + 20.0).min(150.0) * (1.0 - 0.28 * f64::from(k));
                let tail = polar(foot, ang + dmath::PI + side * (0.34 + 0.05 * f64::from(k)), back);
                let nose = polar(foot, ang, 40.0 - 34.0 * f64::from(k));
                fx.lane(tail, nose, 15.0, water, 0.9 * left);
            }
        }
        for i in 0..5 {
            let q = f64::from(i) / 4.0;
            let u = seg(age, fly * q, fly * q + 0.55);
            let at = along(me, them, q);
            if u > 0.0 && u < 1.0 {
                let r = 26.0 + 62.0 * eo(u);
                fx.floor().ring(at, r, 5.0, mix(water, WHITE, 0.15), 0.5 * (1.0 - u));
                fx.light().ring(at, r, 5.0, water, 0.4 * (1.0 - u));
                fx.light().ring(at, 0.6 * r, 3.0, WHITE, 0.3 * (1.0 - u));
            }
        }
    }
    let k = eo(seg(age, -0.3, -0.06)) * (1.0 - ei(seg(age, fly + 0.08, fly + 0.34)));
    if k > 0.06 {
        let (white, shade) = (look.col, [204.0, 212.0, 236.0]);
        let (c, s) = (dmath::cos(ang), dmath::sin(ang));
        let h = 18.0 + 22.0 * bump(u);
        // the wings beat once as it goes: up, down, up
        let beat = 0.62 - 0.75 * bump(seg(age, -0.06, fly * 0.9));
        for side in [1.0, -1.0] {
            let (bc, bs) = (dmath::cos(beat), dmath::sin(beat));
            let place = Place {
                at: up(polar(foot, ang + side * dmath::PI / 2.0, 62.0), h + 62.0 * bs.max(0.0)),
                x: (c, s, 0.0),
                y: (-s * side * bc, c * side * bc, bs),
            };
            let q = |x: f64, y: f64| (x * k, y * k - 62.0);
            let mut wing = Tool::new(place);
            // the long feathers, then the coverts over them, then the leading edge
            for (x, y, w) in [
                (-46.0, 48.0, 11.0),
                (-44.0, 72.0, 11.0),
                (-36.0, 96.0, 11.0),
                (-24.0, 116.0, 10.0),
                (-8.0, 130.0, 9.0),
            ] {
                wing.taper(&[q(12.0, 0.6 * y), q(x, y)], w * k, 0.55 * w * k, shade);
            }
            wing.slab(
                &[
                    q(34.0, 24.0),
                    q(36.0, 62.0),
                    q(24.0, 100.0),
                    q(4.0, 126.0),
                    q(-8.0, 100.0),
                    q(-14.0, 62.0),
                    q(-22.0, 24.0),
                ],
                white,
            )
            .taper(
                &[q(26.0, 22.0), q(38.0, 58.0), q(28.0, 98.0), q(2.0, 130.0)],
                7.0 * k,
                4.0 * k,
                WHITE,
            );
            fx.tool(wing);
        }
        // the body and the tail
        let level = |p: (f64, f64), h: f64| Place::level(up(p, h), ang);
        let mut body = Tool::new(level(foot, (h - 10.0).max(6.0)));
        body.slab(
            &[
                (-50.0 * k, 13.0),
                (-86.0 * k, 24.0),
                (-78.0 * k, 0.0),
                (-86.0 * k, -24.0),
                (-50.0 * k, -13.0),
            ],
            shade,
        )
        .oval((-4.0, 0.0), 60.0 * k, 34.0 * k, white);
        fx.tool(body);
        // the neck: a long S stretched out before it, the head with its orange bill
        let front = polar(foot, ang, 96.0);
        let mut neck = Tool::new(Place {
            at: up(front, h + 12.0),
            x: (c, s, 0.0),
            // (going straight at the camera or away from it, the S lies over to the side instead)
            y: if c.abs() < 0.5 {
                (0.8, 0.0, 0.6)
            } else {
                (0.0, 0.0, 1.0)
            },
        });
        let q = |x: f64, y: f64| (x * k - 40.0 * (1.0 - k), y * k);
        let head = q(34.0, 26.0);
        neck.taper(
            &[
                q(-56.0, -14.0),
                q(-34.0, -4.0 - 6.0),
                q(-10.0, 0.0),
                q(8.0, 18.0),
                q(20.0, 28.0),
                head,
            ],
            13.0 * k,
            8.0 * k,
            white,
        )
        .taper(
            &[(head.0 + 6.0 * k, head.1 - 1.0), (head.0 + 28.0 * k, head.1 - 8.0 * k)],
            6.0 * k,
            2.6 * k,
            look.hi,
        )
        .dot(head, 11.0 * k, white)
        .dot((head.0 + 9.0 * k, head.1 + 1.0), 3.2 * k, INK);
        fx.tool(neck);
        fx.glow(up(foot, h), 110.0, [214.0, 228.0, 255.0], 0.32 * k);
        fx.lit(up(foot, 90.0), water, 0.8 * k, 110.0);
    }
    // feathers shaken loose
    for (from, at, seed) in [(0.0, me, 7u64), (fly, them, 8)] {
        let since = age - from;
        for i in 0..5u64 {
            let u = seg(since, 0.02 * i as f64, 0.55 + 0.02 * i as f64);
            if u <= 0.0 || u >= 1.0 {
                continue;
            }
            let an = (i as f64 + 0.3 * seed as f64) * dmath::TAU / 5.0;
            let sway = 0.5 * dmath::sin(u * 9.0 + i as f64);
            let spot = up(polar(at, an, 40.0 + 62.0 * eo(u)), 20.0 + 74.0 * bump(0.12 + 0.85 * u));
            feather(fx, spot, an + sway, 0.5 * (1.0 - 0.6 * ei(u)), look.col);
        }
    }
}

/// Spin: the eight squares round it turn a notch.
pub(super) fn spin(fx: &mut Fx, scene: &Scene, s: &Strike, look: Look, age: f64, t: f64) {
    let me = scene.at(s.from);
    // which way: from the first hit's move round the middle
    let cw = s.hits.first().is_none_or(|h| {
        let (vc, vr) = (i32::from(h.at.c - s.from.c), i32::from(h.at.r - s.from.r));
        h.dir
            .is_none_or(|d| vc * i32::from(d.dr()) - vr * i32::from(d.dc()) >= 0)
    });
    let turn = if cw { 1.0 } else { -1.0 };
    if look.motif == Motif::Record {
        // the tonearm stands on the side with more stage
        let side = if me.0 > scene.geo.side() / 2.0 { -1.0 } else { 1.0 };
        record(fx, me, turn, side, look, age);
    } else {
        live_wire(fx, me, turn, look, age, t);
    }
}

/// The Turntables: a great black record lies under the eight squares, the needle comes down on it, and it is spun a notch
/// with everyone on it.
fn record(fx: &mut Fx, me: (f64, f64), turn: f64, side: f64, look: Look, age: f64) {
    if !(-0.45..0.95).contains(&age) {
        return;
    }
    const R: f64 = 152.0;
    let drop = eo(seg(age, -0.45, -0.22));
    let left = 1.0 - ei(seg(age, 0.62, 0.9));
    let r = R * (0.45 + 0.55 * drop) * (0.3 + 0.7 * left);
    let a = drop.min(seg(left, 0.0, 0.5));
    // a scratch back as the needle lands, then the notch, and it runs on a little
    let rot = turn
        * (0.5 * seg(age, -0.45, 0.6) - 0.22 * bump(seg(age, -0.16, 0.02)) + dmath::TAU / 8.0 * eo(seg(age, 0.0, 0.3)));
    {
        let mut pen = fx.floor();
        // its thickness and its shadow, then the vinyl, its edge catching the light
        pen.disc((me.0 + 5.0, me.1 + 13.0), r + 5.0, INK, 0.5 * a);
        pen.disc((me.0, me.1 + 7.0), r + 2.0, INK, a);
        pen.disc(me, r + 2.0, INK, a);
        pen.disc(me, r, [66.0, 64.0, 84.0], a);
        pen.disc((me.0, me.1 + 1.5), r - 3.0, [20.0, 19.0, 27.0], a);
        for i in 0..7 {
            let q = r * (0.56 + 0.058 * f64::from(i));
            pen.ring(
                me,
                q,
                2.2,
                if i % 3 == 0 {
                    [58.0, 57.0, 76.0]
                } else {
                    [38.0, 37.0, 51.0]
                },
                a,
            );
        }
    }
    // the glint: two wide blades of light across the grooves that stay as it turns under them
    for (at, w, k) in [
        (-0.72, 0.30, 0.34),
        (-0.66, 0.12, 0.45),
        (dmath::PI - 0.72, 0.30, 0.3),
        (dmath::PI - 0.66, 0.12, 0.4),
    ] {
        let shimmer = at + 0.07 * dmath::sin(rot * 9.0);
        let mut pts = bow(me, (r - 5.0, r - 5.0), shimmer - w, shimmer + w, 6);
        pts.extend(bow(me, (0.52 * r, 0.52 * r), shimmer + w, shimmer - w, 6));
        fx.floor().poly(&pts, [190.0, 196.0, 236.0], k * a);
        fx.light().poly(&pts, [120.0, 128.0, 180.0], 0.4 * k * a);
    }
    // the label, its spokes showing how it turns, and the strobe dots on the rim
    let ink = mix(look.col, INK, 0.72);
    fx.floor().disc(me, 0.5 * r, INK, a);
    fx.floor().disc(me, 0.5 * r - 3.0, look.col, a);
    fx.light().disc(me, 0.5 * r - 3.0, look.col, 0.22 * a);
    for i in 0..4 {
        let an = rot + f64::from(i) * dmath::TAU / 4.0;
        fx.floor()
            .arc(me, 0.435 * r, 8.0, an, an + 0.72, if i == 0 { WHITE } else { ink }, a);
    }
    for i in 0..16 {
        let an = rot + f64::from(i) * dmath::TAU / 16.0;
        let p = polar(me, an, r - 7.0);
        fx.floor()
            .disc(p, 3.4, if i % 4 == 0 { look.col } else { [214.0, 216.0, 232.0] }, a);
    }
    if age >= 0.0 {
        // the pull: hot arcs run round its edge the way it turns
        let u = seg(age, 0.0, 0.42);
        for i in 0..4 {
            let head = rot + f64::from(i) * dmath::TAU / 4.0 + turn * 0.5 * eo(u);
            let tail = head - turn * (0.95 * (1.0 - u) + 0.08);
            fx.arc3(
                up(me, 7.0),
                R + 15.0,
                tail,
                head,
                15.0 * (1.0 - u),
                if i % 2 == 0 { look.col } else { look.hi },
                (2.2 * (1.0 - u)).min(1.0),
            );
        }
        fx.flash(up(me, 100.0), look.col, 1.1, 150.0, age);
    }
    // the tonearm: swings in over the gap between two squares and sets its needle down
    let in_ = eo(seg(age, -0.42, -0.14)) * (1.0 - ei(seg(age, 0.5, 0.72)));
    if in_ > 0.04 {
        let pivot = (me.0 + side * 196.0, me.1 - 74.0);
        let needle_at = (me.0 + side * 88.0, me.1 - 38.0);
        let base = angle(pivot, needle_at);
        let an = base - side * 0.75 * (1.0 - in_)
            + side * turn * 0.05 * dmath::sin(age * 60.0) * seg(age, -0.02, 0.0) * (1.0 - seg(age, 0.0, 0.35));
        let long = dist(pivot, needle_at);
        let chrome = [206.0, 210.0, 226.0];
        let mut post = Tool::new(upright(pivot, 0.0));
        post.rod((0.0, 0.0), (0.0, 34.0), 13.0, [96.0, 98.0, 118.0])
            .oval((0.0, 36.0), 17.0, 14.0, chrome)
            .metal()
            .oval((0.0, 36.0), 7.0, 5.0, look.col);
        fx.tool(post);
        let high = 38.0 - 20.0 * seg(age, -0.18, -0.1);
        let mut arm = Tool::new(Place::level(up(polar(pivot, an, 0.9 * long), high + 4.0), an));
        let x = |d: f64| (d - 0.9) * long;
        arm.rod((x(-0.22), 0.0), (x(-0.05), 0.0), 9.5, [96.0, 98.0, 118.0])
            .taper(
                &[(x(-0.05), 0.0), (x(0.72), 0.0), (x(0.86), -6.0 * side)],
                4.6,
                4.2,
                chrome,
            )
            .metal()
            .slab(
                &[
                    (x(0.82), -6.0 * side + 9.0),
                    (x(1.1), -13.0 * side + 8.0),
                    (x(1.1), -13.0 * side - 8.0),
                    (x(0.82), -6.0 * side - 9.0),
                ],
                look.col,
            );
        fx.tool(arm);
        if (-0.12..0.45).contains(&age) {
            let tip = up(polar(pivot, an, 1.05 * long), 6.0);
            fx.embers(
                tip,
                base + side * turn * dmath::PI / 2.0,
                age + 0.12,
                0.5,
                10,
                210.0,
                look.col,
                5,
            );
            fx.glow(tip, 26.0, look.col, 0.5);
        }
    }
}

/// The Soprillo: a live cable whips round the eight squares in one crack, its torn end spitting sparks, lightning in its
/// wake.
fn live_wire(fx: &mut Fx, me: (f64, f64), turn: f64, look: Look, age: f64, t: f64) {
    if !(-0.45..0.75).contains(&age) {
        return;
    }
    const R: f64 = 126.0;
    // it winds up slowly and cracks round: a turn and a half by just after the strike
    let whip = 0.9 * seg(age, -0.45, -0.18) + 8.6 * eo(0.5 * seg(age, -0.2, 0.16)) / eo(0.5);
    let end = -dmath::PI / 2.0 + turn * whip;
    let out = eo(seg(age, -0.45, -0.14)) * (1.0 - ei(seg(age, 0.3, 0.52)));
    let r = 40.0 + (R - 40.0) * out;
    let flick = (t * 30.0) as u64;
    let (rubber, core) = ([62.0, 66.0, 98.0], look.col);
    // the track it burns into the boards
    let burnt = seg(age, -0.12, 0.06) * (1.0 - seg(age, 0.3, 0.75));
    fx.floor().ring(me, R, 13.0, INK, 0.65 * burnt);
    fx.light().ring(me, R, 7.0, core, 0.55 * burnt);
    fx.light().ring(me, R, 2.6, WHITE, 0.6 * burnt);
    if out > 0.05 {
        // the cable: out of its foot in a spiral, thick, its end lashing
        let back = 2.9 * out;
        let at = |u: f64| -> P3 {
            let an = end - turn * back * (1.0 - u);
            let lash = 5.0 * dmath::sin(u * 14.0 - age * 40.0) * u;
            up(
                polar(me, an, lerp(50.0, r, dmath::pow(u, 0.55)) + lash),
                14.0 + 16.0 * bump(u) + 10.0 * u,
            )
        };
        // (yellow and black like any live cable, thick, and solid: it winds round the balls)
        let line = |half: f64| -> Vec<(P3, f64)> { (0..=30).map(|i| (at(f64::from(i) / 30.0), half)).collect() };
        for (i, w) in line(8.5).windows(2).enumerate() {
            let col = if (i / 2) % 4 == 3 { [255.0, 206.0, 40.0] } else { rubber };
            fx.pipe(w, col, 0.18);
        }
        // its torn end: a brass collar, bare copper, a ball of sparks
        let (tip, before) = (at(1.0), at(0.95));
        let way = angle((before.0, before.1), (tip.0, tip.1));
        let mut plug = Tool::new(Place::level(tip, way));
        plug.rod((-14.0, 0.0), (4.0, 0.0), 9.0, [86.0, 92.0, 124.0])
            .rod((4.0, 0.0), (10.0, 0.0), 7.4, [240.0, 200.0, 90.0])
            .metal()
            .rod((10.0, 0.0), (24.0, 7.0), 2.0, [255.0, 176.0, 110.0])
            .rod((10.0, 0.0), (26.0, 0.0), 2.0, [255.0, 176.0, 110.0])
            .rod((10.0, 0.0), (24.0, -7.0), 2.0, [255.0, 176.0, 110.0]);
        fx.tool(plug);
        let spark = up(polar((tip.0, tip.1), way, 28.0), tip.2);
        // (it spits a new star every other frame)
        fx.star(spark, 44.0, core, 0.03 * (flick % 2) as f64, flick);
        fx.glow(spark, 60.0, core, 0.6 * out);
        fx.lit((spark.0, spark.1, 60.0), core, 1.4 * out, 90.0);
        // lightning along where it has just been
        if (-0.16..0.3).contains(&age) {
            let bolt: Vec<P3> = (0..6)
                .map(|i| {
                    let an = end - turn * 0.42 * f64::from(5 - i);
                    up(polar(me, an, R + 4.0), 30.0)
                })
                .collect();
            fx.bolt(&bolt, 8.0, core, 1.0 - seg(age, 0.14, 0.3), flick);
        }
    }
    // sparks thrown off all round as it cracks past
    for i in 0..8u64 {
        let an = -dmath::PI / 2.0 + turn * (i as f64) * dmath::TAU / 8.0;
        let since = age + 0.1 - 0.02 * i as f64;
        let p = up(polar(me, an, R), 22.0);
        fx.embers(p, an + turn * 1.2, since, 0.45, 5, 260.0, core, 40 + i);
    }
    fx.flash(up(me, 90.0), core, 1.2, 150.0, age);
}

/// Crack: cracks squares that fall in on the next turn's one (the cracks are the floor's own marks).
pub(super) fn crack(fx: &mut Fx, scene: &Scene, s: &Strike, look: Look, age: f64) {
    let me = scene.at(s.from);
    for (i, &q) in s.cracked.iter().enumerate() {
        let mid = scene.at(q);
        let seed = q.c as u64 * 3 + q.r as u64 + 31 * i as u64;
        let taken = scene.on(q, s.t).is_some();
        // (someone standing there is not struck: the blow lands on the boards by its side)
        let at = if taken && look.motif != Motif::Kettles {
            let way = angle(mid, me);
            if dmath::cos(way).abs() > 0.5 {
                polar(mid, way, 56.0)
            } else {
                // (straight behind the mover it would be hidden by it: beside them, where the stage has room)
                let side = if mid.0 > scene.geo.side() / 2.0 { -1.0 } else { 1.0 };
                (mid.0 + side * 58.0, mid.1 + 16.0)
            }
        } else {
            mid
        };
        match look.motif {
            Motif::Drill => drill(fx, me, at, look, age, seed),
            Motif::Kettles => kettle(
                fx,
                if taken {
                    (
                        mid.0 + if mid.0 > scene.geo.side() / 2.0 { -62.0 } else { 62.0 },
                        mid.1 - 6.0,
                    )
                } else {
                    mid
                },
                taken,
                look,
                (i, s.cracked.len()),
                age,
            ),
            _ => mallet_run(fx, me, at, look, age),
        }
        if (0.0..0.8).contains(&age) {
            fx.scorch(at, 60.0, 1.0 - seg(age, 0.4, 0.8), seed);
            fx.shock(at, 120.0, seg(age, 0.0, 0.4), [255.0, 176.0, 90.0]);
            fx.dust(at, 72.0, seg(age, 0.0, 0.55), seed);
            fx.chips(up(at, 8.0), None, age, 0.8, 9, 290.0, BOARD, seed + 3);
            fx.flash(up(at, 70.0), mix(look.col, [255.0, 190.0, 110.0], 0.5), 1.2, 95.0, age);
        }
    }
}

/// The Sousaphone: its brass neck rears up over to the square, and the great spiral drill out of its bell bores into the
/// boards, throwing sparks, and is wrenched out again.
fn drill(fx: &mut Fx, me: (f64, f64), at: (f64, f64), look: Look, age: f64, seed: u64) {
    if !(-0.35..0.8).contains(&age) {
        return;
    }
    let brass = [240.0, 180.0, 60.0];
    let out = eo(seg(age, -0.35, -0.14)) * (1.0 - ei(seg(age, 0.44, 0.66)));
    if out > 0.05 {
        // it rears, stabs down, grinds deeper and is pulled out
        let bite = ei(seg(age, -0.12, 0.0));
        let deep = 10.0 * bite + 16.0 * seg(age, 0.0, 0.3);
        let pulled = 60.0 * eo(seg(age, 0.36, 0.5));
        let tip = 62.0 * (1.0 - bite) - deep + pulled;
        let grind = if (0.0..0.36).contains(&age) {
            2.2 * dmath::sin(age * 130.0)
        } else {
            0.0
        };
        let foot = along(me, (at.0 + grind, at.1), out);
        const LONG: f64 = 92.0;
        let bell = tip + LONG;
        // the neck: from the mover up and over, down into the bell
        let l = dist(me, foot);
        if l > 20.0 {
            let way = angle(me, foot);
            let x = (dmath::cos(way), dmath::sin(way), 0.0);
            let mid = 0.5 * l;
            let mut neck = Tool::new(Place {
                at: up(polar(me, way, mid), 0.0),
                x,
                y: (0.0, 0.0, 1.0),
            });
            let top = bell + 58.0;
            let pts = [
                (26.0 - mid, MID + 12.0),
                (0.16 * l + 14.0 - mid, lerp(MID, top, 0.62)),
                (0.38 * l - mid, top - 4.0),
                (0.66 * l - mid, top + 6.0),
                (0.9 * l - mid, top - 6.0),
                (l - mid, bell + 34.0),
                (l - mid, bell + 14.0),
            ];
            neck.taper(&pts, 7.0, 11.0, brass).metal();
            fx.tool(neck);
        }
        let mut d = Tool::new(upright(foot, 0.0));
        let y = |h: f64| h.max(0.0);
        // the bit: a steel cone, its flutes running round and down
        let half = |h: f64| 3.0 + 24.0 * dmath::pow(((h - tip) / LONG).clamp(0.0, 1.0), 0.75);
        let cut = tip.max(0.0);
        d.slab(
            &[
                (-half(bell), y(bell)),
                (half(bell), y(bell)),
                (half(tip + 0.5 * LONG), y(tip + 0.5 * LONG)),
                (half(cut), cut),
                (-half(cut), cut),
                (-half(tip + 0.5 * LONG), y(tip + 0.5 * LONG)),
            ],
            mix(look.col, [92.0, 104.0, 150.0], 0.4),
        );
        let phase = (age * 9.0).rem_euclid(1.0);
        for j in 0..6 {
            let h = tip + (f64::from(j) - phase) * 19.0;
            let (a, b) = (h, h + 15.0);
            if a > cut && b < bell {
                d.slab(
                    &[
                        (-half(a) - 2.5, a),
                        (half(b) + 2.5, b),
                        (half(b) + 1.0, b + 7.0),
                        (-half(a) - 1.0, a + 7.0),
                    ],
                    mix(look.hi, INK, 0.35),
                );
            }
        }
        d.oval((0.0, bell), 42.0, 17.0, mix(brass, WHITE, 0.2))
            .metal()
            .slab(
                &[
                    (-40.0, bell),
                    (40.0, bell),
                    (20.0, bell + 13.0),
                    (12.0, bell + 30.0),
                    (-12.0, bell + 30.0),
                    (-20.0, bell + 13.0),
                ],
                brass,
            )
            .metal();
        fx.tool(d);
        if (0.0..0.4).contains(&age) {
            fx.glow(up(foot, 6.0), 46.0, [255.0, 170.0, 70.0], 0.6);
            fx.lit(up(foot, 50.0), [255.0, 170.0, 80.0], 1.2, 80.0);
        }
        fx.floor().disc(foot, 25.0 * bite, INK, 0.9 * out);
    }
    if age >= 0.0 {
        // sparks and shavings as long as it bores
        for (i, from) in [0.0, 0.08, 0.16, 0.24, 0.32].into_iter().enumerate() {
            let i = i as u64;
            let since = age - from;
            for k in 0..3u64 {
                let an = 0.7 + (i * 3 + k) as f64 * 2.4;
                fx.embers(
                    up(at, 8.0),
                    an,
                    since,
                    0.42,
                    5,
                    330.0,
                    [255.0, 196.0, 90.0],
                    7 * i + k + seed,
                );
            }
            fx.chips(
                up(at, 10.0),
                Some(0.9 + 2.3 * i as f64),
                since,
                0.6,
                3,
                270.0,
                BOARD,
                9 * i + seed,
            );
        }
        fx.star(behind(up(at, 10.0), 30.0), 84.0, [255.0, 190.0, 80.0], age, seed);
    }
}

/// The Timpani: a copper kettledrum drops on each square, beside whoever stands on it, and a big felt mallet brings it
/// down through the boards. Of many at once (`n`) each is smaller, and every other one is struck a moment later.
fn kettle(fx: &mut Fx, at: (f64, f64), taken: bool, look: Look, (i, n): (usize, usize), age: f64) {
    const DOWN: f64 = -0.13;
    let many = n > 3;
    let age = if many { age - 0.05 * (i % 2) as f64 } else { age };
    if !(-0.42..0.75).contains(&age) {
        return;
    }
    let left = 1.0 - ei(seg(age, 0.44, 0.62));
    let fall = if many { 70.0 } else { 100.0 } * (1.0 - ei(seg(age, -0.42, DOWN)));
    let hop = 9.0 * bump(seg(age, DOWN, DOWN + 0.1)) + 12.0 * bump(seg(age, 0.03, 0.18));
    let size = left * (0.45 + 0.55 * eo(seg(age, -0.42, -0.2))) * if many { 0.8 } else { 1.0 };
    let (r, tall) = (
        if taken { 38.0 } else { 46.0 } * size,
        if taken { 60.0 } else { 70.0 } * size,
    );
    let base = fall + hop;
    if left > 0.1 {
        // (the skin is seen from lower than it lies: it is the copper that says what this is)
        const FLAT: f64 = 0.46;
        let copper = [226.0, 116.0, 58.0];
        let mut k = Tool::new(upright(at, base));
        for x in [-0.72, 0.0, 0.72] {
            k.rod(
                (x * r, 0.4 * tall),
                (x * r * 1.1, -0.26 * r),
                4.2 * size,
                [74.0, 72.0, 92.0],
            );
        }
        let mut bowl = bow((0.0, tall), (r, tall), -dmath::PI, 0.0, 16);
        bowl.push((r, tall));
        k.slab(&bowl, copper);
        // its deep side in the shade, the shine down the other, a band of rivets' light under the hoop
        let mut dark = bow((0.0, tall), (r, tall), -0.95, 0.0, 6);
        dark.extend(bow((0.0, tall), (0.62 * r, 0.86 * tall), 0.0, -0.95, 6));
        k.slab(&dark, [160.0, 66.0, 44.0]);
        k.taper(
            &bow((0.0, tall), (0.66 * r, 0.70 * tall), -2.75, -1.85, 6),
            2.4 * size,
            4.8 * size,
            [255.0, 220.0, 168.0],
        );
        k.oval((0.0, tall), r + 5.0, FLAT * r + 5.0, [112.0, 112.0, 138.0])
            .oval((0.0, tall + 2.0), r + 2.0, FLAT * r + 1.0, [214.0, 216.0, 230.0])
            .oval((0.0, tall + 2.0), r - 4.0, FLAT * r - 3.0, look.hi);
        if age >= 0.0 {
            let hit = 1.0 - seg(age, 0.0, 0.4);
            let dark = mix(look.hi, [150.0, 112.0, 96.0], 0.6 * hit);
            for (out, col) in [(0.62, dark), (0.44, look.hi), (0.2, dark)] {
                k.oval((0.0, tall + 2.0), out * r, out * FLAT * r, col);
            }
        }
        for x in [-0.92, -0.46, 0.0, 0.46, 0.92] {
            let y = tall - (FLAT * r + 3.0) * (1.0f64 - x * x).max(0.0).sqrt();
            k.rod(
                (x * (r + 3.0), y + 4.0),
                (x * (r + 3.0), y - 8.0),
                2.4 * size,
                [198.0, 200.0, 216.0],
            );
        }
        fx.tool(k);
    }
    if (-0.24..0.34).contains(&age) {
        let even = i.is_multiple_of(2);
        let (lean, away) = swing(age, 0.2, if even { 0.62 } else { dmath::PI - 0.62 }, 0.0);
        let turned = if even { 0.6 * away } else { -0.6 * away };
        let head = up((at.0, at.1 + 4.0), tall + hop + 14.0 + 44.0 * away);
        mallet(
            fx,
            head,
            lean + turned,
            84.0 * size,
            14.0 * size,
            [206.0, 158.0, 96.0],
            [226.0, 64.0, 58.0],
        );
    }
    fx.dust(at, 60.0, seg(age, DOWN, 0.1), 40 + i as u64);
    if age >= 0.0 {
        let u = seg(age, 0.0, 0.34);
        fx.glow(up(at, 70.0), 60.0, [255.0, 190.0, 110.0], 0.45 * (1.0 - u));
    }
}

/// The Marimba: its rosewood bars lie down one by one toward the far square, mallets run along them faster and faster,
/// and the last one, twice as big, smashes the square.
fn mallet_run(fx: &mut Fx, me: (f64, f64), at: (f64, f64), look: Look, age: f64) {
    if !(-0.55..0.75).contains(&age) {
        return;
    }
    let (way, long) = (angle(me, at), dist(me, at));
    let first = 66.0;
    let n = (((long - first - 34.0) / 30.0).floor().max(1.0) as usize).min(14);
    // the note at `i` is struck here: quicker and quicker, up to the last blow at 0
    let struck = |i: usize| {
        let u = (i as f64 + 1.0) / (n as f64 + 1.0);
        -0.44 * dmath::pow(1.0 - u, 1.7) - 0.02
    };
    let spot = |i: usize| polar(me, way, first + 30.0 * i as f64);
    let clear = fx.clear.clone();
    for i in 0..n {
        let p = spot(i);
        if clear.iter().any(|&(b, _)| dist(b, p) < 62.0) {
            continue;
        }
        let laid = eo(seg(age, -0.55 + 0.012 * i as f64, -0.40 + 0.012 * i as f64));
        let since = age - struck(i);
        let gone = ei(seg(age, 0.30 + 0.02 * i as f64, 0.48 + 0.02 * i as f64));
        let k = laid * (1.0 - gone);
        if k < 0.08 {
            continue;
        }
        let half = (46.0 - 1.4 * i as f64) * k;
        let jump = if since > 0.0 {
            13.0 * bump(seg(since, 0.0, 0.14))
        } else {
            0.0
        };
        let glow = if since > 0.0 { 1.0 - seg(since, 0.0, 0.3) } else { 0.0 };
        let wood = mix([176.0, 84.0, 52.0], [255.0, 206.0, 120.0], 0.85 * glow);
        let mut bar = Tool::new(Place::level(up(p, 9.0 + jump), way));
        // its thick near edge under it, then its polished top and the pegs' cords
        let drop = |q: (f64, f64)| {
            let (c, s) = (dmath::cos(way), dmath::sin(way));
            // 8 units toward the crowd on this level page
            (q.0 + 8.0 * s, q.1 - 8.0 * c)
        };
        let top = [(-11.0, -half), (11.0, -half), (11.0, half), (-11.0, half)];
        bar.slab(&top.map(drop), mix(wood, INK, 0.55))
            .slab(&top, wood)
            .rod((-10.0, 0.62 * half), (10.0, 0.62 * half), 1.8, look.hi)
            .rod((-10.0, -0.62 * half), (10.0, -0.62 * half), 1.8, look.hi);
        fx.tool(bar);
        if glow > 0.0 {
            fx.glow(up(p, 14.0), 40.0, [255.0, 190.0, 100.0], 0.4 * glow);
            fx.note(
                up(polar(p, way + 1.4, 8.0), 34.0 + 90.0 * since),
                26.0 * (1.0 - ei(seg(since, 0.1, 0.36))).max(0.05),
                [255.0, 226.0, 150.0],
                0.2,
            );
        }
    }
    // the runner: from bar to bar, higher before each longer leap
    let lean = if dmath::cos(way) >= 0.0 { dmath::PI - 0.75 } else { 0.75 };
    if (-0.5..struck(n - 1)).contains(&age) {
        let i = (0..n).find(|&i| age < struck(i)).unwrap_or(n - 1);
        let (from, t0) = if i == 0 {
            (me, -0.55)
        } else {
            (spot(i - 1), struck(i - 1))
        };
        let u = seg(age, t0, struck(i));
        let p = along(from, spot(i), u);
        mallet(fx, up(p, 24.0 + 40.0 * bump(u)), lean, 66.0, 12.0, look.col, look.hi);
    } else if (struck(n - 1)..0.42).contains(&age) {
        // the last one swings over and down, twice the size
        let u = seg(age, struck(n - 1), 0.0);
        let p = along(spot(n - 1), at, eo(u));
        let away = if age < 0.0 {
            bump(0.35 + 0.65 * u)
        } else {
            0.8 * eo(seg(age, 0.09, 0.34))
        };
        let size = 1.0 - 0.9 * ei(seg(age, 0.28, 0.42));
        mallet(
            fx,
            up(p, 22.0 + 104.0 * away),
            lean + 0.4 * away * if dmath::cos(way) >= 0.0 { 1.0 } else { -1.0 },
            118.0 * size,
            25.0 * size,
            look.col,
            [226.0, 66.0, 74.0],
        );
    }
    if age >= 0.0 {
        fx.star(behind(up(at, 16.0), 30.0), 88.0, [255.0, 206.0, 110.0], age, 19);
        for i in 0..5u64 {
            let an = way + (i as f64 - 2.0) * 0.55;
            fx.chips(up(at, 12.0), Some(an), age, 0.8, 2, 330.0, [196.0, 104.0, 62.0], 90 + i);
        }
    }
}

/// Wall: a wall for two turns that shoves its neighbours 1 as it goes up (the floor draws the wall itself; this is
/// its going up).
pub(super) fn wall(fx: &mut Fx, scene: &Scene, s: &Strike, look: Look, age: f64, t: f64) {
    // (where the floor stands them: a little in front of their squares' middles)
    let feet: Vec<(f64, f64)> = s
        .walls
        .iter()
        .map(|&q| {
            let (x, y) = scene.at(q);
            (x, y + 14.0)
        })
        .collect();
    if feet.is_empty() {
        return;
    }
    // Whoever stands right behind a wall would be hidden by what towers up from it: there it comes up lower and a little
    // nearer the camera.
    let taken: Vec<bool> = s
        .walls
        .iter()
        .map(|&q| q.r > 0 && scene.on(Sq::new(q.c, q.r - 1), s.t).is_some())
        .collect();
    match look.motif {
        Motif::Keys => keys(fx, &feet, &taken, age),
        Motif::Strings => harp(fx, &feet, taken.contains(&true), look, age, t),
        _ => bumpers(fx, &feet, &taken, look, age, t),
    }
}

/// The Bass Sax: a pinball table's bumper springs up out of each pad, lit all round, and is pulled down into it again.
fn bumpers(fx: &mut Fx, feet: &[(f64, f64)], taken: &[bool], look: Look, age: f64, t: f64) {
    if !(-0.06..0.8).contains(&age) {
        return;
    }
    let amber = [255.0, 206.0, 70.0];
    for (i, &foot) in feet.iter().enumerate() {
        let rise = eo(seg(age, -0.06, 0.02));
        let sink = ei(seg(age, 0.40, 0.58));
        // a spring lets go: past its height, back, and past it again
        let boing = 24.0 * dmath::sin(seg(age, 0.0, 0.4) * 2.5 * dmath::TAU) * (1.0 - seg(age, 0.0, 0.4));
        let (high, near) = if taken[i] { (46.0, 26.0) } else { (78.0, 3.0) };
        let cap = (30.0 + high * rise + boing) * (1.0 - sink) + 40.0 * sink;
        let r = 40.0 * (0.5 + 0.5 * rise) * (1.0 - 0.7 * sink);
        if sink < 1.0 {
            // (seen among the pad's own blocks by its middle: before them)
            const SEEN: f64 = 62.0;
            let top = cap - SEEN;
            let mut b = Tool::new(upright((foot.0, foot.1 + near), SEEN));
            // the coil
            let n = 9;
            let coil: Vec<(f64, f64)> = (0..=n)
                .map(|j| {
                    let y = lerp(46.0 - SEEN, top - 4.0, f64::from(j) / f64::from(n));
                    (if j % 2 == 0 { -17.0 } else { 17.0 }, y)
                })
                .collect();
            b.taper(&coil, 3.0, 3.0, [214.0, 218.0, 232.0]);
            // the cap: its thick skirt, a lit rim, the top with its star
            let blink = ((t * 14.0).floor() as i64 + i as i64).rem_euclid(2) == 0;
            let mut skirt = bow((0.0, top), (r, r), -dmath::PI, 0.0, 12);
            skirt.extend([(r, top + 14.0), (-r, top + 14.0)]);
            b.slab(&skirt, look.col)
                .oval((0.0, top + 14.0), r + 2.0, r + 2.0, if blink { amber } else { look.hi })
                .oval((0.0, top + 14.0), 0.80 * r, 0.80 * r, [92.0, 58.0, 150.0]);
            let star: Vec<(f64, f64)> = (0..10)
                .map(|j| {
                    let a = f64::from(j) * dmath::TAU / 10.0 + dmath::PI / 2.0;
                    polar((0.0, top + 14.0), a, r * if j % 2 == 0 { 0.66 } else { 0.28 })
                })
                .collect();
            b.slab(&star, if blink { WHITE } else { amber });
            for j in 0..7 {
                let a = -dmath::PI * (f64::from(j) + 0.5) / 7.0;
                let on = (f64::from(j) as i64 + (t * 14.0).floor() as i64).rem_euclid(2) == 0;
                b.dot(
                    (r * dmath::cos(a), top + 5.0 + r * dmath::sin(a)),
                    3.6,
                    if on { amber } else { [120.0, 84.0, 60.0] },
                );
            }
            fx.tool(b);
            let lit = rise * (1.0 - sink);
            fx.glow(up(foot, cap), 62.0, if blink { amber } else { look.hi }, 0.4 * lit);
            fx.lit(up(foot, 90.0), if blink { amber } else { look.hi }, 1.3 * lit, 95.0);
        }
        if age >= 0.0 {
            fx.shock(
                foot,
                118.0,
                seg(age, 0.0, 0.4),
                if i % 2 == 0 { look.col } else { amber },
            );
            fx.star(behind(up(foot, 50.0), 34.0), 84.0, amber, age, 5 + i as u64);
        }
    }
}

/// The Harp: its golden frame sweeps in over the squares, a hand runs down its strings, each snapping tight with a
/// spark, and it sinks into the wall it leaves.
fn harp(fx: &mut Fx, feet: &[(f64, f64)], hides: bool, look: Look, age: f64, t: f64) {
    if !(-0.34..0.85).contains(&age) {
        return;
    }
    let (a, b) = (feet[0], feet[feet.len() - 1]);
    let (a, b) = if (a.0, a.1) <= (b.0, b.1) { (a, b) } else { (b, a) };
    let mid = along(a, b, 0.5);
    // it stands along its wall; along one that runs toward the crowd it is seen from the side, narrow
    let slope = angle(a, b);
    let broad = dmath::cos(slope).abs();
    let half = if broad > 0.9 {
        0.5 * dist(a, b) + 46.0
    } else if broad > 0.5 {
        0.42 * dist(a, b) + 40.0
    } else {
        62.0
    };
    let place = |at: (f64, f64)| Place {
        at: up(at, 0.0),
        x: if broad > 0.5 {
            (dmath::cos(slope), dmath::sin(slope), 0.0)
        } else {
            (1.0, 0.0, 0.0)
        },
        y: (0.0, 0.0, 1.0),
    };
    let swept = eo(seg(age, -0.34, -0.08));
    let sink = ei(seg(age, 0.44, 0.66));
    let k = (1.0 - 0.72 * sink) * (0.4 + 0.6 * swept);
    let slide = -170.0 * (1.0 - swept);
    let at = if broad > 0.5 {
        polar(mid, slope, slide)
    } else {
        (mid.0 + slide, mid.1)
    };
    let (tall, near) = if hides { (112.0, 56.0) } else { (148.0, 0.0) };
    let at = (at.0, at.1 + near * (1.0 - sink));
    let gold = look.col;
    if sink < 1.0 {
        let page = place(at);
        let q = |x: f64, y: f64| (x * half, y * tall * k);
        // the strings: from the soundbox at the foot up to the curved neck
        let neck = [
            (-0.94, 0.98),
            (-0.72, 0.90),
            (-0.40, 0.70),
            (-0.05, 0.64),
            (0.34, 0.76),
            (0.72, 0.92),
            (0.95, 0.86),
        ];
        let neck_y = |x: f64| {
            let i = neck.windows(2).position(|w| x <= w[1].0).unwrap_or(neck.len() - 2);
            lerp(neck[i].1, neck[i + 1].1, seg(x, neck[i].0, neck[i + 1].0))
        };
        let mut frame = Tool::new(page);
        let n: usize = if half > 100.0 { 13 } else { 7 };
        for i in 0..n {
            let x = -0.80 + 1.56 * i as f64 / (n - 1) as f64;
            // the hand runs along them: before it they hang slack, after it they ring
            let since = age - (-0.05 + 0.16 * i as f64 / n as f64);
            let amp = if since > 0.0 { 1.0 - seg(since, 0.0, 0.3) } else { 0.0 };
            let swing = 6.0 * amp * dmath::sin(t * 170.0 + i as f64) + if since > 0.0 { 0.0 } else { 7.0 };
            let (lo, hi) = (q(x, 0.10), q(x, neck_y(x)));
            let col = if i % 3 == 0 {
                [255.0, 96.0, 84.0]
            } else {
                [255.0, 248.0, 222.0]
            };
            let half_way = ((lo.0 + hi.0) / 2.0 + swing, (lo.1 + hi.1) / 2.0);
            frame.taper(&[lo, half_way, hi], 1.5, 1.5, col);
            if amp > 0.4 {
                frame.hot();
                let p = page.point(half_way);
                fx.glow(p, 24.0, [255.0, 232.0, 160.0], 0.35 * amp);
            }
            if i % 2 == 0 {
                let p = page.point(hi);
                fx.embers(
                    (p.0, p.1 + 2.0, p.2),
                    -dmath::PI / 2.0,
                    since,
                    0.4,
                    4,
                    190.0,
                    gold,
                    60 + i as u64,
                );
            }
        }
        // the gold: the pillar with its crown and foot, the sweeping neck, the soundbox
        let thick = 8.5;
        let pts: Vec<(f64, f64)> = neck.iter().map(|&(x, y)| q(x, y)).collect();
        frame
            .taper(
                &[q(0.95, 0.86), q(0.90, 0.40), q(0.70, 0.06)],
                thick,
                1.5 * thick,
                mix(gold, INK, 0.18),
            )
            .rod(q(-0.98, 0.06), q(0.80, 0.06), 1.25 * thick, mix(gold, INK, 0.25))
            .metal()
            .taper(&pts, 1.15 * thick, thick, gold)
            .metal()
            .rod(q(-0.94, 0.04), q(-0.94, 0.98), thick, gold)
            .metal()
            .rod(
                (q(-0.94, 0.0).0 - 13.0, 6.0),
                (q(-0.94, 0.0).0 + 13.0, 6.0),
                6.0,
                mix(gold, WHITE, 0.3),
            );
        let top = q(-0.94, 0.98);
        for (dx, dy, r) in [(-8.0, 5.0, 6.0), (8.0, 5.0, 6.0), (0.0, 12.0, 7.5)] {
            frame.dot((top.0 + dx, top.1 + dy), r, mix(gold, WHITE, 0.3));
        }
        fx.tool(frame);
        if swept < 1.0 {
            let p = page.point((0.0, 0.5 * tall));
            fx.streaks(
                p,
                if broad > 0.5 { slope } else { 0.0 },
                130.0 * (1.0 - swept) + 20.0,
                50.0,
                look.hi,
                0.8,
            );
        }
    }
    for (i, &foot) in feet.iter().enumerate() {
        let since = age - 0.05 * i as f64;
        fx.shock(foot, 120.0, seg(since, 0.0, 0.42), gold);
        fx.flash(up(foot, 80.0), [255.0, 220.0, 140.0], 0.7, 80.0, since);
    }
}

/// The Piano: its keys slam up out of the boards, one, two, three, taller than a fighter, and settle into the wall.
fn keys(fx: &mut Fx, feet: &[(f64, f64)], taken: &[bool], age: f64) {
    if !(-0.3..0.85).contains(&age) {
        return;
    }
    let (ivory, ebony) = ([228.0, 222.0, 214.0], [46.0, 40.0, 62.0]);
    let n = feet.len();
    for (i, &foot) in feet.iter().enumerate() {
        // the last of them comes up on the strike
        let since = age + 0.085 * (n - 1 - i) as f64;
        let rise = eo(seg(since, -0.07, 0.01));
        if rise <= 0.0 {
            continue;
        }
        let settle = ei(seg(age, 0.34 + 0.04 * i as f64, 0.56 + 0.04 * i as f64));
        let jolt = 14.0 * bump(seg(since, 0.0, 0.14));
        let (high, near) = if taken[i] { (74.0, 40.0) } else { (118.0, 19.0) };
        let h = ((high + jolt) * rise) * (1.0 - settle) + 48.0 * settle;
        if settle < 1.0 {
            // (seen among the wall's own blocks by its middle: before them)
            let mid = 0.5 * h;
            let mut key = Tool::new(upright((foot.0, foot.1 + near), mid));
            // the top and the front of two white keys, a black one standing between them
            const HALF: f64 = 42.0;
            let deep = 24.0;
            let mut plate = |x0: f64, x1: f64, y0: f64, y1: f64, col: V3| {
                key.slab(&[(x0, y0 - mid), (x1, y0 - mid), (x1, y1 - mid), (x0, y1 - mid)], col);
            };
            plate(-HALF, HALF, 0.0, h + deep, INK);
            for (x0, x1) in [(-HALF, -15.0), (-13.5, 13.5), (15.0, HALF)] {
                plate(x0, x1, h, h + deep, WHITE);
                plate(x0, x1, 0.0, h, ivory);
                plate(x0, x1, 0.0, 10.0, [170.0, 160.0, 180.0]);
            }
            for x in [-14.3, 14.3] {
                plate(x - 9.0, x + 9.0, 0.40 * h, h + 7.0, ebony);
                plate(x - 8.0, x + 8.0, h + 7.0, h + deep + 6.0, [92.0, 84.0, 118.0]);
                plate(x - 5.5, x - 2.0, 0.48 * h, h, [136.0, 128.0, 170.0]);
            }
            fx.tool(key);
        }
        if since >= 0.0 {
            let seed = 11 + i as u64;
            fx.star(behind(up(foot, 30.0), 44.0), 92.0, [255.0, 226.0, 150.0], since, seed);
            fx.shock(foot, 130.0, seg(since, 0.0, 0.42), WHITE);
            fx.dust(foot, 74.0, seg(since, 0.0, 0.5), seed);
            fx.chips(up(foot, 10.0), None, since, 0.7, 7, 300.0, BOARD, seed);
            fx.flash(up(foot, 90.0), [255.0, 240.0, 210.0], 1.1, 95.0, since);
            let v = seg(since, 0.02, 0.5);
            let col = [[255.0, 206.0, 80.0], [120.0, 226.0, 255.0], [255.0, 130.0, 190.0]][i % 3];
            if v > 0.0 && v < 1.0 {
                fx.note(
                    up((foot.0 + 30.0 * dmath::sin(v * 5.0), foot.1), h + 34.0 + 40.0 * eo(v)),
                    32.0 * (1.0 - ei(v)).max(0.1),
                    col,
                    0.2 * dmath::sin(v * 8.0),
                );
            }
        }
    }
}

/// Sticky: the plunger flies on, or the spotlight's afterglow settles on them.
pub(super) fn sticky(fx: &mut Fx, scene: &Scene, s: &Strike, look: Look, age: f64, t: f64) {
    let Some((on, d)) = s.stuck else {
        return;
    };
    let me = scene.at(s.from);
    let there = scene.ball(on, t, me);
    if look.motif == Motif::Plunger {
        stuck_plunger(fx, me, there, angle(me, there), look, age);
    } else {
        spotlight(fx, me, there, scene.ring(on), scene.ang(d), look, age, t);
    }
}

/// The Cornet: its red rubber plunger flies spinning, smacks on with its cup squashed flat, and shivers on its stick.
fn stuck_plunger(fx: &mut Fx, me: (f64, f64), there: (f64, f64), way: f64, look: Look, age: f64) {
    if !(-0.3..1.25).contains(&age) {
        return;
    }
    // (on the side of the ball the camera sees)
    let blow = touch(there, way);
    // (straight behind the mover it would be hidden by it: there it comes down on them from over its shoulder)
    let over = dmath::sin(way) < -0.8;
    let cup = if over {
        (there.0 + 27.0, there.1 + 12.0, MID + 34.0)
    } else {
        up(polar((blow.0, blow.1), way, 6.0), blow.2)
    };
    let page = |at: P3, turn: f64| {
        if over {
            let (x, h) = (
                -0.72 * dmath::cos(turn) + 0.7 * dmath::sin(turn),
                -0.72 * dmath::sin(turn) - 0.7 * dmath::cos(turn),
            );
            Place::axis(at, (x, -0.1, h))
        } else {
            Place::along(at, way + turn)
        }
    };
    if age < 0.0 {
        let u = seg(age, -0.3, 0.0);
        let p = along(me, (cup.0, cup.1), u);
        let at = up(p, lerp(MID, cup.2, u) + 34.0 * bump(u));
        // it tumbles once and comes in cup first
        let turn = -dmath::TAU * (1.0 - eo(u));
        fx.streaks(at, way, 100.0, 24.0, look.col, 1.0);
        fx.tool(plunger(page(at, turn), look, 1.3, 0.0));
        return;
    }
    let shiver = dmath::sin(age * 46.0) * (1.0 - seg(age, 0.0, 0.7));
    let squash = (1.0 - seg(age, 0.05, 0.2)).max(0.3 * bump(seg(age, 0.2, 0.36)));
    let size = 1.3 * (1.0 - ei(seg(age, 0.95, 1.25)));
    if size > 0.1 {
        fx.tool(plunger(page(cup, 0.34 * shiver), look, size, squash));
    }
    // the smack: air squeezed out all round the cup, on the ball's side
    let u = seg(age, 0.0, 0.26);
    if u < 1.0 {
        let page = page(cup, 0.0);
        for side in [-1.0, 1.0] {
            for j in 0..3 {
                let an = side * (1.0 + 0.42 * f64::from(j));
                let (r0, r1) = (34.0 + 34.0 * eo(u), 46.0 + 46.0 * eo(u));
                let (p, q) = (polar((0.0, 0.0), an, r0), polar((0.0, 0.0), an, r1));
                fx.beam(
                    page.point(p),
                    page.point(q),
                    7.0 * (1.0 - u) + 1.0,
                    mix(look.col, WHITE, 0.4),
                    1.0 - u,
                );
            }
        }
    }
    fx.star(behind(blow, 16.0), 62.0, look.col, age, 13);
    fx.flash(blow, look.col, 1.4, 90.0, age);
    fx.shock(there, 120.0, seg(age, 0.0, 0.36), look.col);
    fx.dust(there, 60.0, seg(age, 0.0, 0.5), 13);
}

/// The white gold of a stage lamp.
const LIMELIGHT: V3 = [255.0, 208.0, 84.0];

/// The Alto Sax: a stage lamp swings over on its yoke and its hard white cone lands on them; the light stays on them,
/// circling, as a charge.
#[allow(clippy::too_many_arguments)]
fn spotlight(fx: &mut Fx, me: (f64, f64), there: (f64, f64), ring: V3, way: f64, look: Look, age: f64, t: f64) {
    if !(-0.4..1.3).contains(&age) {
        return;
    }
    let on = seg(age, -0.4, -0.3) * (1.0 - seg(age, 0.4, 0.56));
    // the light runs over the boards to them, a little past, and stops dead
    let run = eo(seg(age, -0.36, -0.06)) * 1.0 + 0.12 * bump(seg(age, -0.12, 0.0));
    let spot = along(me, there, run);
    if on > 0.0 {
        // the lamp: up behind them on the side it came from, turned down on the spot
        let side = if dmath::cos(way) > 0.0 { -1.0 } else { 1.0 };
        let lamp = (
            there.0 + side * 112.0,
            there.1 - 26.0,
            122.0 + 60.0 * (1.0 - eo(seg(age, -0.4, -0.2))) + 80.0 * ei(seg(age, 0.4, 0.56)),
        );
        let r = 62.0 + 10.0 * bump(seg(age, 0.0, 0.14));
        let to = up(spot, 0.0);
        let dir = (to.0 - lamp.0, to.1 - lamp.1, to.2 - lamp.2);
        let lens = |k: f64| (lamp.0 + dir.0 * k, lamp.1 + dir.1 * k, lamp.2 + dir.2 * k);
        // the cone: light in the air, brighter in its middle, with edges
        let cone = |w0: f64, w1: f64, col: V3, a: f64| Band {
            pts: (0..=6)
                .map(|i| {
                    let u = f64::from(i) / 6.0;
                    (lens(lerp(0.14, 1.0, u)), lerp(w0, w1, u))
                })
                .collect(),
            col,
            core: 0.0,
            ink: false,
            a,
        };
        let k = on * (1.0 + 0.35 * (1.0 - seg(age, 0.0, 0.2)) * f64::from(age >= 0.0));
        fx.band(cone(15.0, r, LIMELIGHT, (0.46 * k).min(0.6)), 1);
        fx.band(cone(7.0, 0.45 * r, [255.0, 244.0, 200.0], 0.20 * k), 1);
        // its hard edges
        for side in [-1.0, 1.0] {
            let edge = (0..=6).map(|i| {
                let u = f64::from(i) / 6.0;
                let (p, w) = (lens(lerp(0.14, 1.0, u)), lerp(15.0, r, u));
                // (across the cone, as the camera sees it)
                let y = Place::axis(p, dir).y;
                ((p.0 + side * y.0 * w, p.1 + side * y.1 * w, p.2 + side * y.2 * w), 1.6)
            });
            let edge = Band {
                pts: edge.collect(),
                col: WHITE,
                core: 0.0,
                ink: false,
                a: 0.8 * on,
            };
            fx.band(edge, 2);
        }
        // the hard pool under it
        fx.floor().disc(spot, r + 4.0, INK, 0.6 * on);
        fx.floor().disc(spot, r, LIMELIGHT, 0.9 * on);
        fx.light().disc(spot, r, LIMELIGHT, 0.22 * k);
        fx.light().ring(spot, r - 2.0, 5.0, WHITE, 0.6 * on);
        // the can itself, its barn doors open, its yoke
        let mut can = Tool::new(Place::axis(lamp, dir));
        let black = [58.0, 56.0, 78.0];
        can.rod((-34.0, 0.0), (-20.0, 0.0), 12.0, black)
            .slab(&[(-24.0, 17.0), (12.0, 19.0), (12.0, -19.0), (-24.0, -17.0)], black)
            .slab(
                &[(12.0, 19.0), (28.0, 30.0), (30.0, 25.0), (14.0, 14.0)],
                [36.0, 34.0, 50.0],
            )
            .slab(
                &[(12.0, -19.0), (28.0, -30.0), (30.0, -25.0), (14.0, -14.0)],
                [36.0, 34.0, 50.0],
            )
            .oval((13.0, 0.0), 6.0, 17.0, look.hi)
            .hot()
            .rod((-6.0, 0.0), (-6.0, 1.0), 5.0, [150.0, 150.0, 176.0]);
        fx.tool(can);
        fx.glow(lens(0.10), 40.0, look.hi, 0.7 * on);
        fx.lit(up(spot, 120.0), LIMELIGHT, 1.8 * on, 90.0);
    }
    if age >= 0.0 {
        fx.star(behind(up(there, MID + 20.0), 56.0), 92.0, [255.0, 204.0, 84.0], age, 29);
        fx.shock(there, 118.0, seg(age, 0.0, 0.4), LIMELIGHT);
        fx.flash(up(there, 90.0), LIMELIGHT, 1.4, 110.0, age);
        // the charge: sparks of it circle them, a hoop of it between
        let left = seg(age, 0.0, 0.1) * (1.0 - seg(age, 1.05, 1.3));
        fx.pool(there, 86.0, look.col, 0.8 * left);
        let turn = t * 5.0;
        for i in 0..3 {
            let head = turn + f64::from(i) * dmath::TAU / 3.0;
            let h = MID + 16.0 * dmath::sin(t * 4.0 + f64::from(i) * 2.0);
            fx.arc3(up(there, h), 62.0, head - 1.1, head, 8.0 * left, look.col, left);
            let p = up(polar(there, head, 62.0), h);
            let mut gem = Tool::new(Place::facing(p, t * 3.0));
            let z = 15.0 * left;
            let star: Vec<(f64, f64)> = (0..8)
                .map(|j| {
                    polar(
                        (0.0, 0.0),
                        f64::from(j) * dmath::TAU / 8.0,
                        z * if j % 2 == 0 { 1.25 } else { 0.42 },
                    )
                })
                .collect();
            gem.slab(&star, [255.0, 214.0, 96.0]);
            if left > 0.2 {
                fx.tool(gem);
            }
            fx.glow(p, 22.0, look.col, 0.4 * left);
        }
        fx.light().ring(there, 64.0, 4.0, mix(ring, look.col, 0.7), 0.5 * left);
    }
}

#[cfg(test)]
mod tests {
    use super::super::arts::Shape;
    use super::super::fixtures::{Staged, few};
    use super::super::powers::Powers;
    use super::super::tests::{flat_ball, flat_powers};
    use super::*;
    use crate::img::Rgb8;

    /// The powers alone at `t` on a black frame of the whole stage, every fighter in one colour, fighter `f`'s ring
    /// in `mine` and every other's in `others`.
    fn drawn(st: &Staged, t: f64, f: usize, mine: V3, others: V3) -> Rgb8 {
        let pw = Powers::new(&st.cues, &st.geo, &st.places);
        let cols = vec![[250.0, 20.0, 200.0]; st.m.fighters.len()];
        let rings: Vec<V3> = (0..cols.len()).map(|g| if g == f { mine } else { others }).collect();
        flat_powers(st, &pw, t, &cols, &rings).0
    }

    /// The pixels drawn in fighter `f`'s ring colour at `t` (those that change when only its ring colour changes),
    /// all of them and those inside the ball `ball`.
    fn in_ring_colour(st: &Staged, f: usize, t: f64, ball: Option<((f64, f64), f64)>) -> (usize, usize) {
        let other = [40.0, 230.0, 60.0];
        let (a, b) = (
            drawn(st, t, f, [30.0, 90.0, 250.0], other),
            drawn(st, t, f, [250.0, 150.0, 30.0], other),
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
        for st in few() {
            let pw = Powers::new(&st.cues, &st.geo, &st.places);
            for p in pw.plays().iter().filter(|p| p.special.is_none()) {
                let Some(look) = p.look.filter(|l| l.motif.shape() == Shape::Stomp) else {
                    continue;
                };
                for s in p.strikes.iter().take(1) {
                    let img = drawn(st, s.t + 0.25, p.who, ring, other);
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
                    let me = st.fighters.ball(p.who, early).map(flat_ball);
                    let (_, on) = in_ring_colour(st, p.who, early, me);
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
        for st in few() {
            let geo = &st.geo;
            let pw = Powers::new(&st.cues, geo, &st.places);
            let rings = vec![[200.0; 3]; st.m.fighters.len()];
            let scene = Scene {
                geo,
                fighters: &st.fighters,
                colors: &rings,
                rings: &rings,
            };
            for p in pw.plays().iter().filter(|p| p.special.is_none()) {
                if !p.look.is_some_and(|l| l.motif.shape() == Shape::Lob) {
                    continue;
                }
                for s in &p.strikes {
                    let centre = lob_centre(p, s, geo);
                    let on = (s.hits.iter().find(|h| h.at == centre).map(|h| h.who)).or_else(|| scene.on(centre, s.t));
                    let Some(f) = on else { continue };
                    let (all, _) = in_ring_colour(st, f, s.t + 0.15, None);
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
