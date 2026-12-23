//! WAIT FOR IT, the standard attack: the bolt in the headstock, the fuse on the enemy, the black crack that comes down from the
//! sky to meet it, the thunder and what it leaves. And the dud, on which nothing happens.

use bf_core::dmath::{self, PI, TAU};
use bf_core::thunder::dud;
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::scene::R_BALL as R;

use super::art::{
    self, FLAT, Heat, Limb, blast, bolt, bolt_ink, crack, fern, floor_cracks, fuse, part, plank, scorch, spark, star, taper, zig,
};
use super::ink::{BONE, Dice, INK, Mask, NEON, P2, PALE, Pen, WARM, WHITE, lerp, lerp_p, polar, ss};
use super::man::{self, Stance, top_of};
use super::scene::{ACROSS, Scene, UP, norm, on_screen, sub};
use super::story::{Bolt, Boom, W2};

/// How thick a fuse is: a common one, the long one's.
fn wide(q: &Bolt) -> f64 {
    if q.long { 20.0 } else { 14.0 }
}

/// How many folds of its fuse are left at `t`: one burns away at each beat, quickly.
fn folds(q: &Bolt, t: f64, beat: f64) -> f64 {
    let left = (q.due - t) / beat;
    let n = left.ceil().clamp(0.0, q.wait as f64);
    if n >= q.wait as f64 {
        // (the first one takes its beat to catch)
        return q.wait as f64;
    }
    // the fold that belongs to this beat goes in its first third
    let into = n - left;
    n + 1.0 - ss(0.0, 0.34, into)
}

/// How black the enemy's glass is, from below: a step at every beat, and all of it when the thunder comes.
pub(super) fn soot(s: &Scene<'_>) -> f64 {
    let (t, beat) = (s.t, s.beat);
    if let Some(b) = s.st.boom(t).filter(|b| b.on_foe) {
        let age = t - b.t;
        if age < 1.9 * beat {
            // and it clears again
            return 1.0 - ss(0.9 * beat, 1.9 * beat, age);
        }
    }
    let Some(q) = s.st.bolt(t) else { return 0.0 };
    let Some(p) = q.plant.filter(|p| p.on_foe() && p.t <= t) else {
        return 0.0;
    };
    if q.dud.is_some_and(|d| t >= d.0) {
        return 0.92;
    }
    let b = (t - p.t) / beat;
    if q.wait == 1 {
        return lerp(0.12, 0.92, ss(0.1, 0.95, b));
    }
    let n = b.floor().min(q.wait as f64 - 1.0);
    let step = 0.92 / q.wait as f64;
    // (a little already at the first beat: something is wrong)
    step * (n + ss(0.0, 0.3, b - n)) - if n < 1.0 { 0.55 * step } else { 0.25 * step * (1.0 - n / q.wait as f64) }
}

/// The enemy with a fuse on it: hops when it notices, shakes itself, trembles (pixels aside, up).
pub(super) fn frets(s: &Scene<'_>) -> (P2, f64) {
    let (t, beat) = (s.t, s.beat);
    let Some(q) = s.st.bolt(t) else { return ((0.0, 0.0), 1.0) };
    let Some(p) = q.plant.filter(|p| p.on_foe() && p.t <= t) else {
        return ((0.0, 0.0), 1.0);
    };
    if let Some((d, _)) = q.dud.filter(|d| t >= d.0) {
        // braced for it, and nothing comes: then it peeps
        let b = (t - d) / beat;
        return ((0.0, 0.0), 0.92 + 0.08 * ss(1.0, 1.8, b));
    }
    let left = (q.due - t) / beat;
    let b = (t - p.t) / beat;
    if q.wait >= 2 && (0.5..0.95).contains(&b) {
        // it has noticed
        let u = (b - 0.5) / 0.45;
        return ((0.0, 4.0 * 7.0 * u * (1.0 - u)), 1.0);
    }
    if q.wait >= 4 && (1.0..2.0).contains(&b) {
        return ((4.0 * dmath::sin(TAU * 2.0 * b) * (1.0 - 0.4 * (b - 1.0)), 0.0), 1.0);
    }
    if left < 0.6 {
        let x = if (t * 30.0) as i64 % 2 == 0 { 1.0 } else { -1.0 };
        return ((x, 0.0), lerp(0.9, 1.0, ss(0.45, 0.6, left)));
    }
    ((0.0, 0.0), 1.0)
}

/// Where the fuse stands on whoever has it, and its foot's place on the picture.
fn foot(s: &Scene<'_>, q: &Bolt) -> Option<(P2, bool)> {
    let p = q.plant?;
    Some(if p.on_foe() {
        (top_of(s), true)
    } else {
        (s.px(p.at, 0.0), false)
    })
}

/// Where the crack comes down from, above `to`: the same place as long as the bolt burns.
fn above(q: &Bolt, to: P2) -> P2 {
    let mut dice = Dice::new(q.n as u64 + 40);
    (to.0 + dice.from(18.0, 46.0) * dice.side(), -24.0)
}

/// The bolt as it is held, tossed and burning down; everything of it but the floor.
pub(super) fn fuses(s: &Scene<'_>, pen: &mut Pen<'_>, me: &Stance) {
    let (t, beat) = (s.t, s.beat);
    let Some(q) = s.st.bolt(t) else { return };
    let w = wide(q);
    let k = s.size(s.me);
    let tip = man::tip(s, me);
    let Some((foot, on_foe)) = foot(s, q).filter(|_| q.plant.is_some_and(|p| p.t <= t)) else {
        held(s, pen, q, tip, w * k);
        return;
    };
    if let Some((d, _)) = q.dud.filter(|d| t >= d.0) {
        // the wisp of smoke, and the crack that hangs there four pixels over the bomb
        let b = (t - d) / beat;
        let stump = (foot.0, foot.1 + 1.0);
        smoke(pen, stump, b);
        hangs(pen, q, stump, b);
        return;
    }
    let left = folds(q, t, beat);
    // it whips after a shaken enemy
    let lean = if on_foe {
        let v = on_screen(sub(s.was(1 - s.k, t), s.was(1 - s.k, t - 0.1))).0 / 0.1;
        (-1.7 * v).clamp(-5.0, 5.0)
    } else {
        0.0
    };
    let age = t - q.plant.map_or(t, |p| p.t);
    comes_down(s, pen, q, art::fuse_line(foot, left, 1.32 * w, 0.62 * w, lean)[0]);
    let grown = ss(0.0, 0.07, age).max(0.3);
    let end = fuse(pen, foot, left, w * k * grown, lean);
    let r = if q.long { 15.0 } else { 12.5 };
    spark(pen, (end.0, end.1 - 3.0), r * k * lerp(0.82, 1.1, Dice::new(s.tick()).one()), s.tick());
    if age < 0.12 {
        // tock
        star(pen, foot, 15.0 * (1.0 - 0.5 * age / 0.12), 6, q.n as u64, 0.4, NEON, WHITE);
    }
}

/// In the headstock, from the sky until it lands.
fn held(s: &Scene<'_>, pen: &mut Pen<'_>, q: &Bolt, tip: P2, w: f64) {
    let (t, beat) = (s.t, s.beat);
    let age = t - q.t;
    let n = q.wait as f64;
    let toss = q.aim.filter(|a| a.1);
    let u = (t - q.lands) / beat;
    if age < 0.17 {
        // the sky lets go of it: a stroke from above into the headstock
        let top = (tip.0 + 46.0 * if q.n % 2 == 0 { 1.0 } else { -1.0 }, -30.0);
        let line = zig(top, tip, 6, 17.0, q.n as u64 + 3, 1.0);
        let fall = ss(0.0, 0.05, age + 0.02);
        let (p, ws) = part(&line, &taper(line.len(), 17.0, 8.0), fall);
        if age < 0.11 {
            bolt(pen, &p, &ws, &[], 0);
        } else {
            for (i, ab) in p.windows(2).enumerate() {
                let c = lerp_p(ab[0], ab[1], 0.5);
                let th = dmath::atan2(ab[1].1 - ab[0].1, ab[1].0 - ab[0].0);
                plank(pen, (c.0, c.1 + 60.0 * (age - 0.11)), th, 13.0, 8.0, i);
            }
        }
        star(pen, tip, 22.0 * (1.0 - age / 0.2), 7, s.tick(), 0.45, NEON, WHITE);
        if age < 0.05 {
            return;
        }
    }
    if let Some((_, _, to)) = toss.filter(|_| u > -0.52) {
        // over the shoulder: up out of the picture, and straight down upright
        let v = ((u + 0.52) / 0.52).clamp(0.0, 1.0);
        let to = s.px(to, 0.0);
        if v < 0.42 {
            let x = v / 0.42;
            let c = (tip.0 + (to.0 - tip.0) * 0.45 * x, lerp(tip.1, -70.0, x * (2.0 - x)));
            tumbling(pen, c, 5.2 * PI * x, w, n);
        } else if v > 0.72 {
            let x = (v - 0.72) / 0.28;
            let c = (to.0, lerp(-90.0, to.1, x * x));
            fuse(pen, c, n, w, 0.0);
        }
        return;
    }
    let end = fuse(pen, (tip.0, tip.1 + 5.0), n, w * ss(0.0, 0.12, age).max(0.35), 0.0);
    // it crackles, and nobody has lit it yet
    let mut dice = Dice::new(s.tick() + 11);
    for _ in 0..3 {
        let c = (
            lerp(tip.0, end.0, dice.one()) + dice.from(-1.3, 1.3) * w,
            lerp(tip.1, end.1, dice.one()),
        );
        let e = (c.0 + dice.from(-7.0, 7.0), c.1 + dice.from(-7.0, 7.0));
        let m = Mask::line(&[c, e], 1.4);
        pen.ink(&m, 1);
        pen.put(&m, PALE);
    }
}

/// The bolt turning over in the air.
fn tumbling(pen: &mut Pen<'_>, c: P2, th: f64, w: f64, n: f64) {
    let line = art::fuse_line((0.0, 0.0), n, 1.32 * w, 0.62 * w, 0.0);
    let mid = -0.66 * w * n;
    let (sa, ca) = (dmath::sin(th), dmath::cos(th));
    let p: Vec<P2> = line
        .iter()
        .map(|q| {
            let y = q.1 - mid;
            (c.0 + q.0 * ca - y * sa, c.1 + q.0 * sa + y * ca)
        })
        .collect();
    let mut ws = vec![w; p.len()];
    ws[p.len() - 1] = 0.35 * w;
    bolt(pen, &p, &ws, &[], 0);
}

/// The whole crack of a bolt, sky to spark; its widths.
fn line_down(q: &Bolt, to: P2) -> Limb {
    let from = above(q, to);
    // (its bends hang on the bolt, not on where its enemy runs)
    let line = zig((from.0, from.1), to, 8, 24.0, q.n as u64 * 7 + 1, 1.0);
    let n = line.len();
    (line, taper(n, if q.long { 17.0 } else { 12.0 }, 2.0))
}

/// The black crack comes down: two folds nearer at every beat, and it touches the spark on the last.
fn comes_down(s: &Scene<'_>, pen: &mut Pen<'_>, q: &Bolt, to: P2) {
    let (t, beat) = (s.t, s.beat);
    let left = (q.due - t) / beat;
    let gone = q.wait as f64 - left;
    let (p, w) = line_down(q, (to.0, to.1 - 9.0));
    // stepwise: a jerk at each beat, then it hangs
    let step = |n: f64| match q.wait {
        1 => 0.35 + 0.65 * n,
        w => (n / w as f64).clamp(0.0, 1.0),
    };
    let n = gone.floor();
    let u = lerp(step(n), step(n + 1.0), ss(0.0, 0.22, gone - n));
    let u = if q.wait == 1 { lerp(0.3, 1.0, ss(0.0, 0.7, gone)) } else { u };
    let (mut p, mut w) = part(&p, &w, u);
    if let Some(l) = w.last_mut() {
        *l = 1.6;
    }
    // (the tip feels about)
    if let Some(l) = p.last_mut() {
        l.0 += Dice::new(s.tick() + 5).from(-1.0, 1.0);
    }
    crack(pen, &p, &w);
}

/// Nothing happened: the crack stays where it was, just over the bomb.
fn hangs(pen: &mut Pen<'_>, q: &Bolt, to: P2, b: f64) {
    if b < dud::LATE {
        let (p, w) = line_down(q, (to.0, to.1 - 12.0));
        crack(pen, &p, &w);
    }
}

/// A wisp of smoke from the dead fuse.
fn smoke(pen: &mut Pen<'_>, c: P2, b: f64) {
    let cols: [V3; 2] = [[226.0, 230.0, 240.0], [160.0, 168.0, 196.0]];
    for i in 0..4 {
        let u = (b * 0.55 - 0.16 * f64::from(i)).clamp(0.0, 1.0);
        if u <= 0.0 || u >= 1.0 {
            continue;
        }
        let r = 1.5 + 4.0 * u * (1.0 - 0.6 * u);
        let q = (c.0 + 5.0 * dmath::sin(5.0 * u + f64::from(i)), c.1 - 34.0 * u);
        let m = Mask::ell(q, r, r * 0.9);
        pen.ink(&m, 1);
        pen.put(&m, cols[0]);
        pen.put(&m.rim(-1, -1), cols[1]);
    }
}

// ------------------------------------------------------------------ the floor

/// What lies on the floor: old scorch marks, the cracks of a blast to come, the light of the one that is now.
pub(super) fn floor(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let (t, beat) = (s.t, s.beat);
    for b in s.st.bolts.iter().filter_map(|q| q.boom.as_ref()).filter(|b| b.t <= t) {
        let age = (t - b.t) / beat;
        if age > 9.0 {
            continue;
        }
        let r = if b.long { 96.0 } else { 58.0 + 12.0 * b.reach };
        let f = fern(b.t.to_bits() % 997, r, 7, if b.long { 10.0 } else { 8.0 });
        let was = pen.a;
        pen.a = 1.0 - ss(7.0, 9.0, age);
        scorch(pen, s.px(b.at, 0.0), &f, Heat::after(age), ss(0.0, 0.12, age).max(0.4));
        pen.a = was;
    }
    let Some(q) = s.st.bolt(t) else { return };
    let seed = q.n as u64 + 5;
    // a tossed bolt's place is written on the floor first
    if let Some((from, _, at)) = q.aim.filter(|a| a.1 && q.plant.is_none_or(|p| p.t > t) && t >= a.0) {
        let u = ss(from, from + 0.4 * beat, t);
        floor_cracks(pen, s.px(at, 0.0), 26.0 * u, seed);
        return;
    }
    let Some(p) = q.plant.filter(|p| p.t <= t) else { return };
    let at = if p.on_foe() { s.foe } else { p.at };
    let c = s.px(at, 0.0);
    if p.on_foe() && s.foe_z > 0.6 {
        return;
    }
    // it grows a size at every beat
    let reach = p.reach * 30.0;
    let n = (1.0 - (q.due - t) / beat / q.wait as f64).clamp(0.0, 1.0) * q.wait as f64;
    let size = |n: f64| lerp(0.32, 1.0, ((n + 1.0) / q.wait.max(1) as f64).min(1.0));
    let k = if q.wait == 1 {
        lerp(0.35, 1.0, ss(0.0, 0.6, n))
    } else {
        let m = n.floor();
        lerp(size(m - 1.0), size(m), ss(0.0, 0.25, n - m))
    };
    floor_cracks(pen, c, reach * k, seed);
}

/// The light of a thunder on what has been painted so far: two hard steps on the floor, and the whole arena a step darker.
pub(super) fn light(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(b) = s.st.boom(s.t) else { return };
    let age = s.t - b.t;
    if age > 0.3 {
        return;
    }
    let c = s.px(b.at, 0.0);
    let (r1, r2) = if b.long { (112.0, 162.0) } else { (84.0, 128.0) };
    let k = 1.0 - 0.3 * age / 0.3;
    let dim = 1.0 - 0.36 * k;
    let mid = s.px([0.0, 0.0], 0.0);
    let half = (s.px([3.0, -3.0], 0.0).0 - mid.0).abs();
    let deep = (s.px([3.0, 3.0], 0.0).1 - mid.1).abs();
    let on_floor = |x: f64, y: f64| (x - mid.0).abs() / half + (y - mid.1).abs() / deep < 1.0;
    let ring = |x: f64, y: f64| {
        let d = dmath::hypot(x - c.0, (y - c.1) / FLAT);
        if d < r1 {
            2
        } else if d < r2 {
            // (one ring of checkerboard between the steps)
            1 + (x as i64 + y as i64) % 2
        } else {
            0
        }
    };
    let all = |f: &dyn Fn(f64, f64) -> bool| Mask::of(0.0, 0.0, W as f64, H as f64, f);
    pen.mul(
        &all(&|x, y| !(on_floor(x, y) && ring(x, y) > 0)),
        [dim, dim, (dim + 0.06).min(1.0)],
    );
    pen.mul(&all(&|x, y| on_floor(x, y) && ring(x, y) == 2), [1.14, 1.3, 1.14]);
}

/// The Electric's own hard shadow, thrown away from the light: ball, neck, headstock.
pub(super) fn long_shadow(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(b) = s.st.boom(s.t).filter(|b| s.t - b.t < 0.28 && !b.on_me) else {
        return;
    };
    let (c, from) = (s.px(s.me, 0.0), s.px(b.at, 0.0));
    let a = dmath::atan2((c.1 - from.1) / FLAT, c.0 - from.0);
    let d = (dmath::cos(a), dmath::sin(a) * FLAT);
    let n = (-dmath::sin(a), dmath::cos(a) * FLAT);
    let at = |t: f64, w: f64| (c.0 + d.0 * t + n.0 * w, c.1 + d.1 * t + n.1 * w);
    const L: f64 = 70.0;
    let quads: Vec<Vec<P2>> = [
        ((0.0, 22.0), (0.62 * L, 24.0)),
        ((0.62 * L, 24.0), (0.86 * L, 16.0)),
        ((0.8 * L, 6.0), (1.25 * L, 6.0)),
        ((1.2 * L, 9.0), (1.7 * L, 11.0)),
    ]
    .iter()
    .map(|&((t0, w0), (t1, w1))| vec![at(t0, w0), at(t1, w1), at(t1, -w1), at(t0, -w0)])
    .collect();
    let mid = s.px([0.0, 0.0], 0.0);
    let half = (s.px([2.95, -2.95], 0.0).0 - mid.0).abs();
    let deep = (s.px([2.95, 2.95], 0.0).1 - mid.1).abs();
    let m = Mask::polys(&quads, 0.4)
        .only(|x, y| (x as f64 - mid.0).abs() / half + (y as f64 - mid.1).abs() / deep < 1.0);
    pen.mul(&m, [0.34, 0.31, 0.38]);
}

// ------------------------------------------------------------------ the thunder

/// How big it is: the shortest wait's bolt is as thick at the top as the longest's.
fn might(b: &Boom) -> f64 {
    match (b.wait, b.long) {
        (_, true) => 1.3,
        (4, _) => 1.0,
        (2, _) => 1.06,
        _ => 1.12,
    }
}

/// The burst and the stroke that runs up from it into the sky, behind the enemy.
pub(super) fn thunder(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(b) = s.st.boom(s.t) else { return };
    let age = s.t - b.t;
    let k = might(b);
    let c = s.px(b.at, 0.45);
    let seed = b.t.to_bits() % 991;
    if age < 0.2 {
        // two poses, the second one larger and turned: nothing in it is ever half there
        let (r, sd) = match age {
            a if a < 0.05 => (74.0, seed),
            a if a < 0.13 => (88.0, seed),
            _ => (80.0, seed + 1),
        };
        blast(pen, (c.0, c.1 + 4.0), r * k, sd);
    }
    stroke(pen, b, c, age, seed, k);
}

/// The crack is filled from the ground to the cloud, stands for a moment and falls into planks.
fn stroke(pen: &mut Pen<'_>, b: &Boom, c: P2, age: f64, seed: u64, k: f64) {
    if age > 0.62 {
        return;
    }
    let mut dice = Dice::new(seed + 31);
    let top = (c.0 + dice.side() * dice.from(30.0, 66.0), -34.0);
    let line = zig(c, top, 6, 30.0, seed + 2, dice.side());
    let ws = taper(line.len(), 12.0 * k, 34.0 * k);
    if age < 0.3 {
        let up = ss(-0.03, 0.12, age);
        let (p, w) = part(&line, &ws, up);
        let mut limbs: Vec<Limb> = Vec::new();
        for (i, side) in [(2, 1.0), (3, -1.0)] {
            if up > (i as f64 + 0.6) / 6.0 && p.len() > i {
                let o = line[i];
                limbs.push((
                    vec![
                        o,
                        (o.0 + side * 34.0, o.1 + 20.0),
                        (o.0 + side * 28.0, o.1 + 40.0),
                        (o.0 + side * 50.0, o.1 + 64.0),
                    ],
                    vec![13.0 * k, 11.0 * k, 8.0 * k, 1.0],
                ));
            }
        }
        if b.late {
            limbs.clear();
        }
        bolt(pen, &p, &w, &limbs, 0);
        return;
    }
    // it comes apart
    let u = age - 0.3;
    for (i, ab) in line.windows(2).enumerate() {
        let m = lerp_p(ab[0], ab[1], 0.5);
        let th = dmath::atan2(ab[1].1 - ab[0].1, ab[1].0 - ab[0].0);
        let spin = dice.from(-4.0, 4.0);
        let l = 0.6 * dmath::hypot(ab[1].0 - ab[0].0, ab[1].1 - ab[0].1) * (1.0 - u / 0.34);
        let w = 0.62 * (ws[i] + ws[i + 1]) / 2.0 * (1.0 - 0.6 * u / 0.34);
        plank(
            pen,
            (m.0 + dice.from(-60.0, 60.0) * u, m.1 + 260.0 * u * u + 20.0 * u),
            th + spin * u,
            l,
            w.max(2.0),
            i,
        );
    }
}

/// The X-ray: for a moment the enemy is a black disc with its own instrument in white bone. Over its ball.
pub(super) fn xray(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(b) = s.st.boom(s.t).filter(|b| b.on_foe) else { return };
    let age = s.t - b.t;
    if age > 0.17 {
        return;
    }
    let grown = s.f.map_or(1.0, |f| f.fs[1 - s.k].scale) * s.size(s.foe);
    let r = lerp(41.0, 34.0, (age / 0.17).min(1.0)) * grown;
    let c = s.foe_px();
    disc(s, pen, c, r, 0.12);
}

/// The enemy's instrument in bone on a black disc, `r` pixels, turned by nothing: as it stands in its ball.
pub(super) fn disc(s: &Scene<'_>, pen: &mut Pen<'_>, c: P2, r: f64, thick: f64) {
    pen.put(&Mask::ell(c, r + 2.0, r + 2.0), PALE);
    pen.put(&Mask::ell(c, r, r), [12.0, 12.0, 26.0]);
    let _ = thick;
    let shine = Mask::ell(c, r - 3.0, r - 3.0).minus(&Mask::ell((c.0 - 2.0, c.1 - 3.0), r - 5.0, r - 5.0));
    pen.put(&shine, [52.0, 58.0, 96.0]);
    bone(s, pen, c, 0.86 * r);
}

/// The enemy's instrument in bone, `r` pixels from its middle to its end.
pub(super) fn bone(s: &Scene<'_>, pen: &mut Pen<'_>, c: P2, r: f64) {
    let o = 1 - s.k;
    let (yaw, _, roll) = s.p.view[o];
    let spr = s.p.sprite(o, r.clamp(12.0, 30.0), yaw, roll);
    let k = r / (0.5 * spr.w as f64);
    let n = (r + 1.0) as i64;
    let at = |x: i64, y: i64| -> Option<[u8; 4]> {
        let u = (x as f64 / k + spr.w as f64 / 2.0).floor();
        let v = (y as f64 / k + spr.h as f64 / 2.0).floor();
        (u >= 0.0 && v >= 0.0 && u < spr.w as f64 && v < spr.h as f64).then(|| {
            let q = spr.px(u as usize, v as usize);
            [q[0], q[1], q[2], q[3]]
        })
    };
    let (x0, y0) = (c.0.round() as i64, c.1.round() as i64);
    for y in -n..=n {
        for x in -n..=n {
            let Some(q) = at(x, y).filter(|q| q[3] > 0) else { continue };
            let lum = (u32::from(q[0]) + u32::from(q[1]) + u32::from(q[2])) / 3;
            pen.dot(x0 + x, y0 + y, if lum < 62 { [150.0, 166.0, 196.0] } else { BONE }, 1.0);
        }
    }
}

/// Everything of a thunder that flies about before both of them: planks, and the last sparks.
pub(super) fn debris(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let Some(b) = s.st.boom(s.t) else { return };
    let age = s.t - b.t;
    if age > 0.75 {
        return;
    }
    let c = s.px(b.at, 0.45);
    let mut dice = Dice::new(b.t.to_bits() % 983 + 6);
    let n = if b.long { 11 } else { 8 };
    for i in 0..n {
        let a = TAU * (i as f64 + dice.from(0.1, 0.9)) / n as f64;
        let v = dice.from(210.0, 330.0) * might(b);
        let (spin, l, w) = (dice.from(-9.0, 9.0), dice.from(13.0, 20.0), dice.from(8.0, 12.0));
        // (they slow down in the air, fall and lie still)
        let far = 60.0 + v * age / (1.0 + 2.2 * age);
        let q = polar(c, far, a, FLAT);
        let fall = 90.0 * age * age;
        let k = 1.0 - ss(0.5, 0.75, age);
        plank(pen, (q.0, q.1 + fall), a + spin * age, l * k, w * k, i);
    }
    if b.post && age < 0.35 {
        // the post has it: sparks run down it
        let mut dice = Dice::new(s.tick());
        for _ in 0..6 {
            let q = (c.0 + dice.from(-12.0, 12.0), c.1 + dice.from(-46.0, 20.0));
            star(pen, q, dice.from(4.0, 9.0), 5, s.tick(), 0.4, WARM, WHITE);
        }
    }
}

/// The burnt-off folds: each falls from the fuse and lies there for a beat. (On the floor.)
pub(super) fn fallen(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let (t, beat) = (s.t, s.beat);
    let Some(q) = s.st.bolts.iter().rev().find(|q| q.t <= t) else { return };
    let Some(p) = q.plant.filter(|p| p.t <= t) else { return };
    for i in 1..=q.wait {
        let t0 = q.due - (q.wait - i) as f64 * beat;
        let age = t - t0;
        if !(0.0..1.6 * beat).contains(&age) || i == q.wait && q.dud.is_none() || q.wait == 1 {
            continue;
        }
        let at = if p.on_foe() { s.was(1 - s.k, t0) } else { p.at };
        let mut dice = Dice::new(q.n as u64 * 13 + i as u64);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let u = (age / 0.34).min(1.0);
        let high = R * UP * 2.0 + (q.wait - i) as f64 * 18.0;
        let g = s.px(at, 0.0);
        let lands = (g.0 + side * dice.from(34.0, 42.0), g.1 + dice.from(-6.0, 16.0));
        let c = (lerp(g.0, lands.0, u), lerp(g.1 - high, lands.1, u * u));
        let k = 1.0 - ss(1.2 * beat, 1.6 * beat, age);
        pen.shadow((lands.0 + 2.0, lands.1 + 6.0), 9.0 * k, 4.0 * k, lerp(1.0, 0.6, u));
        plank(pen, c, side * 0.5 + 6.0 * (1.0 - u), 17.0 * k, (wide(q) - 3.0) * k, i as usize);
    }
}

/// Something heavy meets something at `c`.
pub(super) fn thud(pen: &mut Pen<'_>, c: P2, age: f64, k: f64, seed: u64) {
    if !(0.0..0.16).contains(&age) {
        return;
    }
    let u = age / 0.16;
    star(pen, c, 30.0 * k * (1.0 - 0.45 * u), 7, seed, 0.42, NEON, WHITE);
}

/// The ropes throw the enemy back: a burst at the rope.
pub(super) fn slams(s: &Scene<'_>, pen: &mut Pen<'_>) {
    for (i, &(t, at)) in s.st.slams.iter().enumerate() {
        let age = s.t - t;
        if (0.0..0.16).contains(&age) {
            // where the rope is, not where the ball's middle was
            let n = norm(at).max(1e-6);
            let c = s.px([at[0] * (1.0 + 0.5 / n), at[1] * (1.0 + 0.5 / n)], R);
            thud(pen, c, age, 1.0, i as u64 + 3);
        }
    }
}

/// How far a blast of `reach` ring units is on the picture.
#[allow(dead_code)]
pub(super) fn pixels(reach: f64) -> f64 {
    reach * ACROSS
}

/// The enemy's glass goes black from below. `inner` is the glass at `(dx, dy)`, one the ball's radius.
pub(super) fn blacken(level: f64, dx: f64, dy: f64, x: usize, inner: &mut V3) {
    if level <= 0.0 {
        return;
    }
    // (a ragged edge, as smoke leaves one)
    let ragged = 0.09 * dmath::sin(0.9 * x as f64).signum() * f64::from(u8::from(dmath::sin(0.45 * x as f64).abs() > 0.5));
    let top = 1.02 - 2.05 * level + ragged;
    if dy < top {
        return;
    }
    *inner = if dy < top + 0.06 {
        [104.0, 96.0, 140.0]
    } else if dx * dx + dy * dy > 0.80 {
        [14.0, 12.0, 26.0]
    } else {
        [30.0, 26.0, 46.0]
    };
}

/// The whole of a bolt drawn with thin ink, for a small picture of one.
#[allow(dead_code)]
pub(super) fn small(pen: &mut Pen<'_>, p: &[P2], w: &[f64]) {
    bolt_ink(pen, p, w, &[], 0, 1);
}

#[allow(dead_code)]
const _: (V3, W2) = (INK, [0.0; 2]);
