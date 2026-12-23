//! The Electric itself: a ball in sunglasses with the guitar's own neck sticking up out of it, and a cable that is plugged
//! into nothing dragging behind. How it holds itself ([`Stance`]), and drawing it.
//!
//! The ball never turns (its number stands upright): the walk is told by the neck, whose tip swings against the step.

use bf_core::dmath::{self, PI};
use bf_core::show::HITSTOP;
use bf_core::thunder::{cube, dud, legs, smash};
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;
use bf_picture::sprite::{Face, Mesh};

use super::finale::{self, End};
use super::ink::{
    DARK, EDGE, Fit, INK, Mask, NEON, P2, PALE, Pen, STEEL, lerp, lerp_p, mix, pop, spring, sprite, ss, wrap,
};
use super::split::Paint;
use super::scene::{D2, Scene, U2, UP, add, mul, norm, on_screen, seen, sub, was};
use super::story::{Story, W2, doing};

/// The neck and the headstock: how far the foot sits from the ball's middle, and the tip from the foot (pixels).
pub(super) const FOOT: f64 = 21.0;
pub(super) const LONG: f64 = 82.0;
/// The glasses sit so far over the ball's middle.
const NOSE: f64 = 8.0;
/// How far back over its shoulder the neck leans, and how far it swings to each side with a step.
const LEANS: f64 = 0.23;
const SWINGS: f64 = 0.13;

/// The guitar's body for the ball: the model without its neck, only a stub of it left, larger, so that body and neck are one
/// line with the headstock outside.
pub(super) fn body_of(m: &Mesh) -> Mesh {
    // (below 0 everything that is not neck; the neck runs down into the body, that part stays too)
    const CUT: f64 = 0.10;
    const K: f64 = 1.62;
    let faces = m
        .faces
        .iter()
        .filter_map(|f| {
            // cut the polygon at the line, Sutherland and Hodgman's way
            let mut p: Vec<V3> = Vec::with_capacity(f.p.len() + 1);
            for i in 0..f.p.len() {
                let (a, b) = (f.p[i], f.p[(i + 1) % f.p.len()]);
                if a[1] <= CUT {
                    p.push(a);
                }
                if (a[1] <= CUT) != (b[1] <= CUT) {
                    let u = (CUT - a[1]) / (b[1] - a[1]);
                    p.push(std::array::from_fn(|c| a[c] + (b[c] - a[c]) * u));
                }
            }
            (p.len() >= 3).then(|| Face {
                p: p.iter().map(|q| [q[0] * K, (q[1] + 0.48) * K, q[2] * K]).collect(),
                ..f.clone()
            })
        })
        .collect();
    Mesh { faces }
}

/// Where its glasses are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Glasses {
    /// On its face, so many pixels lower than they should be.
    On(f64),
    /// In the air: where (pixels on the picture), how far turned.
    Flying(P2, f64),
    /// On the floor.
    Lying(W2),
    /// On the winner's nose.
    Worn,
    Gone,
}

/// How it holds itself.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stance {
    /// How far the neck leans to the right (radians), and whether there is one.
    pub(super) neck: f64,
    pub(super) has_neck: bool,
    /// How far the glasses tilt.
    pub(super) tilt: f64,
    /// Which way it looks: 0 at us, to the right, to the left, PI away from us.
    pub(super) yaw: f64,
    pub(super) glasses: Glasses,
    pub(super) glint: bool,
    /// The flash is behind it: 1 as dark as it gets.
    pub(super) lit: f64,
    /// How black it is with soot, but for two clean patches; and how much of that has come off.
    pub(super) soot: f64,
    /// Two pale eyes.
    pub(super) eyes: bool,
    pub(super) paint: Paint,
}

/// Which way to lean from which way it looks: back over its shoulder.
fn leans(yaw: f64) -> f64 {
    -LEANS * (2.2 * dmath::sin(yaw)).clamp(-1.0, 1.0)
}

/// The neck's angle that points from `c` to `q`.
fn towards(c: P2, q: P2) -> f64 {
    dmath::atan2(q.0 - c.0, c.1 - q.1)
}

/// How it stands at `s.t`.
pub(super) fn stance(s: &Scene<'_>) -> Stance {
    let (t, st) = (s.t, s.st);
    let pose = st.pose(t);
    let (sx, sy) = seen(pose.look);
    let yaw = dmath::atan2(sx, sy);
    // the swagger: against the step
    let step = {
        let u = pose.step.clamp(0.0, 1.0);
        let e = u * u * (3.0 - 2.0 * u);
        pose.side * (2.0 * e - 1.0)
    };
    let mut out = Stance {
        neck: leans(yaw) - SWINGS * step,
        has_neck: true,
        tilt: 0.06 * step,
        yaw,
        glasses: Glasses::On(0.0),
        glint: false,
        lit: 0.0,
        soot: 0.0,
        eyes: false,
        paint: s.paint,
    };
    if t < st.t_fight {
        out.neck = LEANS * if s.k == 0 { -1.0 } else { 1.0 };
        return out;
    }
    match s.end {
        Some(End::Won(w)) => {
            finale::stance(s, w, &mut out);
            return out;
        }
        Some(End::Lost(l)) => {
            finale::lost(s, l, &mut out);
            return out;
        }
        None => {}
    }
    let idle = out.neck;
    holding(s, &mut out, idle);
    if let Some(b) = st.boom(t) {
        let age = t - b.t;
        if !(b.late && b.on_me) {
            out.glint = (0.0..0.34).contains(&age);
            out.lit = if age < 0.26 { 1.0 } else { 0.0 };
        }
        // the gust bends the neck
        let far = on_screen(sub(s.me, b.at)).0;
        out.neck += 0.2 * spring(age, 2.6, 5.0) * if far < 0.0 { -1.0 } else { 1.0 } * f64::from(u8::from(age < 1.2));
    }
    match pose.doing {
        doing::CUBE => at_the_box(s, &mut out),
        doing::LEGS => on_stilts(s, &mut out),
        doing::SMASH => in_the_dark(s, &mut out),
        _ => {}
    }
    if let Some((q, b)) = st.dud(t) {
        sooty(s, &mut out, q.boom.is_some_and(|x| x.on_me), b);
    }
    out
}

/// With a bolt in its headstock: up to catch it, over to the enemy or back over the shoulder, and up again.
fn holding(s: &Scene<'_>, out: &mut Stance, idle: f64) {
    let (t, beat) = (s.t, s.beat);
    let Some(q) = s.st.bolts.iter().rev().find(|q| q.t - 0.5 * beat <= t) else {
        return;
    };
    if q.boom.is_some_and(|b| t > b.t) || t > q.end {
        return;
    }
    // it knows when one is coming
    let up = ss(q.t - 0.45 * beat, q.t - 0.05 * beat, t);
    let mut neck = lerp(idle, 0.0, up) + 0.07 * spring(t - q.t, 7.0, 9.0);
    out.glint |= (0.0..0.14).contains(&(t - q.t));
    let toss = q.aim.is_some_and(|a| a.1);
    let u = (t - q.lands) / beat;
    let landed = q.plant.map_or(q.lands, |p| p.t);
    if toss {
        // back, and over the shoulder without a look
        let away = if out.neck >= 0.0 { 1.0 } else { -1.0 };
        let wind = ss(-0.85, -0.6, u) - ss(-0.6, -0.48, u);
        let throw = ss(-0.6, -0.46, u) * (1.0 - ss(0.0, 0.7, u));
        neck = lerp(neck, idle, ss(0.0, 0.7, u)) - 0.35 * away * wind + 0.75 * away * throw;
    } else {
        let to = q
            .plant
            .filter(|p| p.t <= t && p.on_foe())
            .map_or_else(|| top_of(s), |_| top_of(s));
        let a = towards(s.me_px(), to);
        let wind = ss(-0.62, -0.42, u) * (1.0 - ss(-0.42, -0.2, u));
        let down = ss(-0.42, 0.0, u);
        let back = ss(0.42, 0.92, (t - landed) / beat);
        neck = lerp(neck, a, down * down) - 0.3 * a.signum() * wind;
        neck = lerp(neck, idle, pop(back).min(1.12));
    }
    out.neck = neck;
}

/// The top of the enemy's ball: where a fuse stands.
pub(super) fn top_of(s: &Scene<'_>) -> P2 {
    let c = s.foe_px();
    let grown = s.size(s.foe) * s.f.map_or(1.0, |f| f.fs[1 - s.k].scale);
    (c.0, c.1 - 25.0 * grown)
}

fn at_the_box(s: &Scene<'_>, out: &mut Stance) {
    let Some((q, b)) = s.st.square(s.t) else { return };
    if q.under.is_some() || q.clank.is_some_and(|c| !c.1) {
        // it bends down to look underneath
        let down = ss(cube::CLANK + 0.9, cube::TILTS, b) * (1.0 - ss(cube::ITSELF, cube::ITSELF + 0.1, b));
        out.neck = lerp(out.neck, 0.5 * dmath::sin(out.yaw).signum(), down);
        out.glasses = Glasses::On(3.0 * down);
        return;
    }
    if (cube::HOP..cube::OFF).contains(&b) {
        // on top of it: the switch is trodden without a look
        out.neck = -0.16 + 0.1 * spring((b - cube::CLICK) * s.beat, 3.0, 5.0);
        out.tilt = -0.05;
    }
    // its elbow on the cube: the neck lies across it
    let on = ss(cube::TIP + 0.35, cube::LEANS, b);
    if on > 0.0 {
        let c = s.foe_px();
        let side = if c.0 < s.me_px().0 { -1.0 } else { 1.0 };
        let nod = 0.05 * dmath::sin(PI * b) * ss(cube::LEANS, cube::LEANS + 0.3, b);
        out.neck = lerp(out.neck, side * 1.02 + nod, on);
        out.yaw = lerp(out.yaw, -side * 0.62, on);
        out.tilt = 0.08 * -side * on;
    }
}

fn on_stilts(s: &Scene<'_>, out: &mut Stance) {
    let Some((q, b)) = s.st.legs(s.t) else { return };
    let side = q
        .swings
        .iter()
        .rev()
        .find(|w| w.t0 <= s.t)
        .map_or(0.0, |w| if w.foot == 1 { 1.0 } else { -1.0 });
    let u = q
        .swings
        .iter()
        .rev()
        .find(|w| w.t0 <= s.t)
        .map_or(1.0, |w| ss(w.t0, w.t1, s.t));
    out.neck = 0.17 - 0.12 * side * (2.0 * u - 1.0);
    out.tilt = 0.06 * side * (2.0 * u - 1.0);
    if q.fence.is_some_and(|f| f.3) {
        // the one time it looks down
        out.glasses = Glasses::On(7.0 * ss(legs::FENCE[1], legs::FENCE[1] + 0.3, b));
        out.neck = lerp(out.neck, 0.42, ss(legs::FENCE[1], legs::FENCE[1] + 0.3, b));
    }
    if let Some((t, ..)) = q.sit {
        let b = s.st.b(s.t, t);
        // sitting on an amplifier
        out.neck = 0.2 + 0.09 * dmath::sin(PI * b).abs();
        out.glasses = Glasses::On(2.0 * spring(b * s.beat, 5.0, 8.0));
    }
}

fn in_the_dark(s: &Scene<'_>, out: &mut Stance) {
    let Some((_, b)) = s.st.split(s.t) else { return };
    out.neck = if s.k == 0 { -LEANS } else { LEANS } * 0.9;
    out.tilt = 0.0;
    out.lit = 0.0;
    out.has_neck = smash::guitar(b) <= 0.0;
    if (smash::OFF..smash::GLASSES).contains(&b) {
        out.glasses = Glasses::Gone;
        out.eyes = b > smash::OFF + 0.35;
    } else if b >= smash::GLASSES {
        let u = b - smash::GLASSES;
        out.glasses = Glasses::On(2.5 * spring(u * s.beat, 4.0, 8.0));
        out.glint = (0.0..0.4).contains(&u);
    }
}

/// Where the glasses come down after the dud.
fn lost_at(s: &Scene<'_>, t: f64) -> W2 {
    let at = was(s.p, s.k, t + 0.75 * s.beat);
    let side = if on_screen(at).0 > 0.0 { -1.0 } else { 1.0 };
    let q = add(at, mul(U2, 1.05 * side));
    [q[0].clamp(-2.5, 2.5), q[1].clamp(-2.5, 2.5)]
}

/// The dud: it stands as it was caught, knocks, and has the thunder in its face.
fn sooty(s: &Scene<'_>, out: &mut Stance, hit: bool, b: f64) {
    if b < dud::LATE {
        // caught in mid-step: the neck stays at the far end of its swing
        let still = 1.0 - ss(dud::LOOKS, dud::LOOKED, b);
        out.neck += 0.12 * still * if out.neck < 0.0 { -1.0 } else { 1.0 };
        // tock
        let d = norm(sub(s.me, s.foe));
        if b > dud::STEPS[1] && d < 2.75 {
            let a = towards(s.me_px(), top_of(s));
            let u = b - dud::KNOCK;
            let k = ss(-0.45, 0.0, u) - 0.35 * ss(0.0, 0.12, u) + 0.2 * ss(0.12, 0.4, u);
            out.neck = lerp(out.neck, a, k);
        }
        return;
    }
    if !hit {
        return;
    }
    let t0 = s.t - (b - dud::LATE) * s.beat;
    out.lit = 0.0;
    out.glint = false;
    out.soot = 1.0 - ss(dud::ON + 0.2, dud::CLEAN, b);
    let lies = lost_at(s, t0);
    let (from, to) = (s.px(s.was(s.k, t0), R + 0.4), s.px(lies, 0.12));
    out.glasses = if b < dud::FALLEN {
        let u = (b - dud::LATE) / (dud::FALLEN - dud::LATE);
        let p = lerp_p(from, to, u);
        Glasses::Flying((p.0, p.1 - 4.0 * 76.0 * u * (1.0 - u)), 4.0 * PI * u)
    } else if b < dud::FOUND {
        Glasses::Lying(lies)
    } else if b < dud::ON {
        // the cable brings them
        let u = ss(dud::FOUND, dud::ON, b);
        let c = s.me_px();
        let p = lerp_p(to, (c.0, c.1 - NOSE), u);
        Glasses::Flying((p.0, p.1 - 4.0 * 20.0 * u * (1.0 - u)), 2.0 * PI + 0.55 * (1.0 - u))
    } else {
        Glasses::On(3.0 * spring((b - dud::ON) * s.beat, 4.0, 7.0))
    };
    out.glint = (dud::ON + 0.15..dud::ON + 0.55).contains(&b);
    if (dud::LATE..dud::ON).contains(&b) {
        // dazed: the neck hangs
        out.neck += 0.25 * spring((b - dud::LATE) * s.beat, 1.6, 1.4);
    }
    if (dud::ON + 0.5..dud::ON + 1.5).contains(&b) {
        // a look left, a look right: did anybody see?
        out.yaw = 0.7 * if b < dud::ON + 1.0 { -1.0 } else { 1.0 };
    }
}

// ------------------------------------------------------------------ drawing it

/// The middle of the neck's foot, and the headstock's tip, on the picture.
pub(super) fn neck_at(c: P2, a: f64, k: f64) -> (P2, P2) {
    let (sa, ca) = (dmath::sin(a), dmath::cos(a));
    let foot = (c.0 + FOOT * k * sa, c.1 - FOOT * k * ca);
    (foot, (foot.0 + LONG * k * sa, foot.1 - LONG * k * ca))
}

/// The tip of its headstock now.
pub(super) fn tip(s: &Scene<'_>, st: &Stance) -> P2 {
    neck_at(s.me_px(), st.neck, s.size(s.me)).1
}

/// The neck and the headstock, `c` the ball's middle.
pub(super) fn neck(pen: &mut Pen<'_>, c: P2, st: &Stance, k: f64) {
    if !st.has_neck {
        return;
    }
    let back = st.yaw.abs() > 1.75;
    let spr = sprite(if back { "headstock_back" } else { "headstock" });
    let (foot, _) = neck_at(c, st.neck, k);
    let was = pen.rim;
    let edge = pen.edge;
    if st.lit > 0.0 {
        (pen.rim, pen.edge) = (Some(PALE), true);
    }
    let dim = 1.0 - 0.45 * st.lit;
    let soot = st.soot;
    spr.draw_with(pen, &Fit::at(foot).turned(st.neck).scaled(k), (15.5, 84.0), |x, y, c| {
        let c = st.paint.dyed(c);
        let c = if st.lit > 0.0 && c != INK { c.map(|v| v * dim) } else { c };
        Some(if flakes(x, y, soot) && c != INK {
            mix([26.0, 22.0, 40.0], c, 0.16)
        } else {
            c
        })
    });
    (pen.rim, pen.edge) = (was, edge);
}

/// Whether the soot is still on this pixel: it comes off in flakes.
fn flakes(x: i64, y: i64, soot: f64) -> bool {
    if soot <= 0.0 {
        return false;
    }
    let (u, v) = (x.div_euclid(3), y.div_euclid(3));
    let h = (u.wrapping_mul(374_761_393) ^ v.wrapping_mul(668_265_263)).wrapping_mul(1_274_126_177) as u64;
    ((h >> 13) % 1000) as f64 / 1000.0 < soot
}

/// The glasses on a face whose middle is `c`.
pub(super) fn glasses(pen: &mut Pen<'_>, c: P2, yaw: f64, tilt: f64, down: f64, glint: bool, k: f64) {
    let side = yaw.abs();
    let (sa, ca) = (dmath::sin(tilt), dmath::cos(tilt));
    let at = |x: f64, y: f64| (c.0 + (x * ca - y * sa) * k, c.1 + (x * sa + y * ca) * k);
    if side > 1.75 {
        // from behind: only the ends of the two arms over the rim
        for d in [-1.0, 1.0] {
            let m = Mask::poly(&[at(d * 17.0, -12.0), at(d * 25.0, -14.0), at(d * 25.0, -10.0), at(d * 17.0, -9.0)]);
            pen.ink(&m, 1);
            pen.put(&m, [52.0, 54.0, 84.0]);
        }
        return;
    }
    let name = if side < 0.42 {
        if glint { "glasses_front_glint" } else { "glasses_front" }
    } else if yaw > 0.0 {
        "glasses_right"
    } else {
        "glasses_left"
    };
    let spr = sprite(name);
    // round the ball: aside, and narrower
    let x = 17.0 * dmath::sin(yaw) * if side < 0.42 { 0.5 } else { 0.62 };
    let narrow = (1.0 - 0.75 * ss(1.0, 1.75, side)).max(0.2);
    let (w, h) = (spr.w as f64 / 2.0, spr.h as f64 / 2.0);
    let fit = Fit::at(at(x, -NOSE + down)).turned(tilt).scaled(k);
    if narrow < 0.98 {
        // (seen from the side: every pixel column of it that is still in sight)
        let edge = if yaw > 0.0 { 1.0 } else { -1.0 };
        let mut thin = spr.clone();
        thin.squeeze(narrow);
        let w = thin.w as f64 / 2.0;
        thin.draw_with(
            pen,
            &Fit::at(at(x + 3.0 * edge * (1.0 - narrow), -NOSE + down)).turned(tilt).scaled(k),
            (w, h),
            |_, _, c| Some(c),
        );
        return;
    }
    let slash = glint && side >= 0.42;
    spr.draw_with(pen, &fit, (w, h), |x, y, c| {
        // (the front ones have their glint drawn; these get one stroke through each lens)
        let d = (x as f64 + 0.45 * y as f64).rem_euclid(19.0);
        let dark = c[0] < 60.0 && c != INK;
        Some(if slash && dark && (12.0..16.5).contains(&d) { [255.0; 3] } else { c })
    });
}

/// Two calm pale slits: the only time that we see its eyes.
pub(super) fn eyes(pen: &mut Pen<'_>, c: P2, k: f64, blink: f64) {
    for d in [-1.0, 1.0] {
        let y = |v: f64| c.1 + (v * (1.0 - blink) - 7.0) * k;
        let x = |v: f64| c.0 + d * v * k;
        let m = Mask::poly(&[
            (x(3.5), y(-2.0)),
            (x(16.0), y(-4.5)),
            (x(16.5), y(0.0)),
            (x(12.5), y(3.0)),
            (x(6.5), y(3.0)),
        ]);
        pen.ink(&m, 2);
        pen.put(&m, PALE);
    }
}

/// What it wears in front of its ball.
pub(super) fn face(s: &Scene<'_>, pen: &mut Pen<'_>, st: &Stance) {
    let (c, k) = (s.me_px(), s.size(s.me));
    match st.glasses {
        Glasses::On(down) => glasses(pen, c, st.yaw, st.tilt, down, st.glint, k),
        Glasses::Flying(..) | Glasses::Lying(_) | Glasses::Worn | Glasses::Gone => {}
    }
    if st.eyes {
        eyes(pen, c, k, 0.0);
    }
}

/// The glasses when they are not on its face.
pub(super) fn loose(s: &Scene<'_>, pen: &mut Pen<'_>, g: Glasses) {
    match g {
        Glasses::Flying(p, th) => sprite("glasses_falling").draw(pen, &Fit::at(p).turned(th)),
        Glasses::Lying(q) => {
            let p = s.px(q, 0.0);
            pen.shadow((p.0 + 2.0, p.1 + 6.0), 27.0, 7.0, 0.6);
            sprite("glasses_lying").draw(pen, &Fit::at((p.0, p.1 - 4.0)));
        }
        Glasses::On(_) | Glasses::Worn | Glasses::Gone => {}
    }
}

/// What the light and the soot do to its ball, once that is drawn: `c` its middle, `r` its radius.
pub(super) fn on_ball(arr: &mut Img<f32>, st: &Stance, c: P2, r: f64) {
    if st.lit <= 0.0 && st.soot <= 0.0 {
        return;
    }
    let lens = sprite("glasses_front");
    let m = Mask::ell(c, r, r);
    let mut pen = Pen::on(arr, false);
    if st.soot > 0.0 {
        let clean = |x: i64, y: i64| {
            lens.at(
                (x as f64 + 0.5 - c.0 + lens.w as f64 / 2.0).floor() as i64,
                (y as f64 + 0.5 - c.1 + NOSE + lens.h as f64 / 2.0).floor() as i64,
            )
            .is_some()
        };
        let black = m.only(|x, y| flakes(x, y, st.soot) && !clean(x, y));
        pen.glaze(&black, [26.0, 22.0, 40.0], 0.93);
        pen.glaze(&black.rim(0, 2), [70.0, 62.0, 92.0], 0.5);
        return;
    }
    // the light is behind it: dark, and its upper edge burns
    pen.mul(&m, [0.50, 0.56, 0.60]);
    let top = |n: i64| m.rim(0, n).only(|_, y| (y as f64) < c.1 + 4.0);
    pen.put(&top(4), NEON);
    pen.put(&top(2), PALE);
}

// ------------------------------------------------------------------ the cable

/// The cable's links, and how long each is (ring units): 43 pixels in all.
const LINKS: usize = 8;
const LINK: f64 = 0.17;

/// The cable's links for the whole fight, thirty times a second: it follows the ball as a thing that is dragged does.
#[derive(Clone, Debug, Default)]
pub(super) struct Cable {
    t0: f64,
    at: Vec<[W2; LINKS]>,
    /// The ball that drags it.
    head: Vec<W2>,
}

/// Links a second.
const HZ: f64 = 30.0;

impl Cable {
    pub(super) fn of(p: &PictureCtx, k: usize, st: &Story, ends: Option<&End>) -> Cable {
        let t0 = p.show.grid.t_fight;
        let walk = match ends {
            Some(End::Won(w)) => Some(w),
            _ => None,
        };
        let end = match walk {
            Some(_) => p.show.grid.t_glide,
            None if p.t_ko.is_finite() => p.t_ko,
            None => t0,
        };
        let start = was(p, k, t0);
        let away = {
            let n = norm(start).max(1e-6);
            mul(start, 1.0 / n)
        };
        let mut link: [W2; LINKS] = std::array::from_fn(|i| add(start, mul(away, LINK * (i as f64 + 1.0))));
        let (mut at, mut heads) = (Vec::new(), Vec::new());
        let n = ((end - t0) * HZ).ceil().max(0.0) as usize + 1;
        for i in 0..n {
            let t = t0 + i as f64 / HZ;
            // (it hangs out of its back)
            let (ball, back) = match walk.filter(|_| t > p.t_ko) {
                Some(w) => (w.at(t + HITSTOP, st.beat), D2),
                None => {
                    let look = st.pose(t).look;
                    (was(p, k, t), [dmath::cos(look), dmath::sin(look)])
                }
            };
            heads.push(ball);
            let mut head = add(ball, mul(back, -0.25));
            for q in &mut link {
                let d = sub(*q, head);
                let far = norm(d).max(1e-9);
                if far > LINK {
                    *q = add(head, mul(d, LINK / far));
                } else if far < 0.6 * LINK {
                    // (it is stiff: it cannot fold up on the spot)
                    *q = add(head, mul(d, 0.6 * LINK / far));
                }
                head = *q;
            }
            at.push(link);
        }
        Cable { t0, at, head: heads }
    }

    fn links(&self, t: f64) -> Option<[W2; LINKS]> {
        let x = ((t - self.t0) * HZ).max(0.0);
        let i = (x.floor() as usize).min(self.at.len().checked_sub(1)?);
        let j = (i + 1).min(self.at.len() - 1);
        let u = (x - i as f64).clamp(0.0, 1.0);
        Some(std::array::from_fn(|n| {
            let (a, b) = (self.at[i][n], self.at[j][n]);
            [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
        }))
    }

    /// The cable on the floor behind the ball. `back`: the point of the ball it hangs out of.
    pub(super) fn draw(&self, s: &Scene<'_>, pen: &mut Pen<'_>, k: f64) {
        let Some(links) = self.links(s.t) else { return };
        // from under the ball, hanging when that is up in the air
        let i = ((s.t - self.t0) * HZ).max(0.0).round() as usize;
        let shift = self.head.get(i.min(self.head.len().saturating_sub(1))).map_or([0.0; 2], |h| sub(s.me, *h));
        let high = s.me_z + 0.25;
        let mut pts = vec![s.px(s.me, high)];
        for (i, q) in links.iter().enumerate() {
            let drop = (i as f64 + 1.0) * LINK * 36.0 / UP;
            pts.push(s.px(add(*q, shift), (high - drop).max(0.02)));
        }
        if let Some((_, b)) = s.st.dud(s.t).filter(|(_, b)| (dud::FALLEN..dud::ON).contains(b)) {
            feels(s, &mut pts, b);
        }
        coil(pen, &pts, k);
    }
}

/// The cable feels about on the floor for the glasses, and has them.
fn feels(s: &Scene<'_>, pts: &mut [P2], b: f64) {
    let t0 = s.t - (b - dud::LATE) * s.beat;
    let to = s.px(lost_at(s, t0), 0.1);
    let u = ss(dud::FALLEN, dud::FOUND, b) * (1.0 - ss(dud::ON - 0.15, dud::ON, b));
    let home = ss(dud::FOUND, dud::ON, b);
    let c = s.me_px();
    let to = lerp_p(to, (c.0, c.1 - NOSE), home);
    let grope = 9.0 * (1.0 - u) * dmath::sin(5.0 * PI * b);
    let (n, from) = (pts.len(), pts[0]);
    for (i, p) in pts.iter_mut().enumerate() {
        let v = i as f64 / (n - 1) as f64;
        let q = lerp_p(from, to, v);
        let arch = 14.0 * dmath::sin(PI * v);
        *p = lerp_p(*p, (q.0 + grope * v, q.1 - arch), u);
    }
}

/// A coiled cable along the points, and its bare plug.
pub(super) fn coil(pen: &mut Pen<'_>, pts: &[P2], k: f64) {
    // every two pixels along it, a little to the left, a little to the right
    let mut along: Vec<(P2, P2)> = Vec::new();
    let mut left = 0.0;
    for ab in pts.windows(2) {
        let (a, b) = (ab[0], ab[1]);
        let l = dmath::hypot(b.0 - a.0, b.1 - a.1);
        if l < 1e-6 {
            continue;
        }
        let u = ((b.0 - a.0) / l, (b.1 - a.1) / l);
        while left < l {
            along.push(((a.0 + u.0 * left, a.1 + u.1 * left), (-u.1, u.0)));
            left += 1.5;
        }
        left -= l;
    }
    let Some(&(end, n)) = along.last() else { return };
    let wave: Vec<P2> = along
        .iter()
        .enumerate()
        .map(|(i, (p, n))| {
            // (straight where it comes out, and before the plug)
            let ends = (i as f64 / 4.0).min((along.len() - 1 - i) as f64 / 3.0).min(1.0);
            let w = 2.4 * k * ends * dmath::sin(i as f64 * 1.65);
            (p.0 + n.0 * w, p.1 + n.1 * w)
        })
        .collect();
    let m = Mask::line(&wave, 1.7 * k);
    pen.ink(&m, 1);
    pen.put(&m, [58.0, 62.0, 92.0]);
    pen.put(&m.rim(1, 1), STEEL[2]);
    // the plug: sleeve, black ring, tip
    plug(pen, end, dmath::atan2(-n.0, n.1), k);
}

/// A bare jack plug from `p` along `th`, 12 by 5 pixels.
pub(super) fn plug(pen: &mut Pen<'_>, p: P2, th: f64, k: f64) {
    let f = Fit::at(p).turned(th).scaled(k);
    let bar = |a: f64, b: f64, h: f64| Mask::poly(&f.all(&[(a, -h), (b, -h), (b, h), (a, h)]));
    let (grip, rod, end) = (bar(-1.0, 4.0, 2.6), bar(4.0, 11.0, 1.5), bar(11.0, 13.0, 1.0));
    pen.ink(&grip.or(&rod).or(&end), 1);
    pen.put(&grip, STEEL[2]);
    pen.put(&grip.rim(1, 1), STEEL[1]);
    pen.put(&rod.or(&end), STEEL[0]);
    pen.put(&bar(8.0, 9.4, 1.6), INK);
}

/// The plug's own colours for whoever draws it large.
pub(super) const CHROME: [V3; 3] = STEEL;

/// Green or not: for the ring of light that the pen puts round it in the dark.
pub(super) const LIT: [V3; 3] = [PALE, NEON, DARK];

/// A turn of the head from yaw `a` to `b`.
pub(super) fn turn(a: f64, b: f64, u: f64) -> f64 {
    a + wrap(b - a) * u
}

#[allow(dead_code)]
const _: V3 = EDGE;
