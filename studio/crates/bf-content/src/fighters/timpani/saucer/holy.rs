//! HOLY COW: the saucer rears up and shows us its hatch, the enemy goes in, the cow goes in, the hull bulges, and out
//! falls the sum: a cow whose belly is the enemy's glass ball. It stands there. MOO? Then its own bell frightens it and
//! it gallops into the ropes, and across the ring into the others, where the costume splits along its zip.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::ring::state::BallState;

use super::cow::{Costume, Cow, Gait, Pose as Stance};
use super::craft::{star, tipped};
use super::flight::{CLODS, Craft, bits, shade};
use super::kit::{INK, Layer, P2, Sheet, across, arch, between, ease, ease_out, part, rnd, spot};
use super::scene::Scene;
use super::track::{Holy, Track, holy as at};

/// It wears the costume from here on: it falls out of the hatch.
const DRESSED: f64 = at::OUT - 0.45;
/// How much higher the enemy is on the cow's legs, in units.
const LEGS: f64 = 1.42;
/// The cloth's colours when it bursts.
const CLOTH: [V3; 4] = [
    [250.0, 248.0, 244.0],
    [36.0, 30.0, 44.0],
    [244.0, 160.0, 176.0],
    [250.0, 248.0, 244.0],
];

/// How far the saucer has reared up to show its hatch, 0 to 1.
pub(super) fn reared(u: f64) -> f64 {
    ease(part(u, 0.10, 0.45)) * (1.0 - ease(part(u, at::OUT + 0.25, at::OUT + 0.9)))
}

/// How the saucer holds itself in it.
pub(super) fn craft(s: &Scene, c: &mut Craft) {
    let Some((_, u)) = s.tr.holy(s.t).filter(|(_, u)| *u < 5.2) else {
        return;
    };
    let up = reared(u);
    if up > 0.0 {
        // full: it swells, and wobbles with what goes on inside
        let inside = part(u, at::COW, at::COW + 0.1) * (1.0 - part(u, DRESSED, at::OUT));
        let mut size = 1.0 + 0.05 * inside;
        for g in [at::GULP, at::COW] {
            // a gulp
            let x = (u - g) * s.beat();
            if x >= 0.0 {
                size += 0.12 * dmath::exp(-x * 9.0) * dmath::cos(x * 24.0);
            }
        }
        let shiver = inside * dmath::sin(s.t * 47.0);
        c.steer(s.mine(), tipped(22.0 - 56.0 * up, 0.10 * shiver), size);
        for (n, b) in [at::BULGE, at::BIG].into_iter().enumerate() {
            let x = (u - b) * s.beat();
            if (0.0..0.5).contains(&x) {
                let far = (0.26 + 0.12 * n as f64) * dmath::exp(-x * 7.0);
                c.drum.bulges.push((if n == 0 { 2.5 } else { 0.5 }, far));
            }
        }
        if inside > 0.0 {
            for i in 0..3 {
                let x = u * 4.0 + 0.37 * f64::from(i);
                let n = x.floor() as usize;
                c.drum
                    .bulges
                    .push((TAU * rnd(n, 90 + i as u64), 0.13 * inside * arch(x.fract())));
            }
        }
    }
    let shut = |a: f64| part(u, a, a + 0.10);
    c.drum.hatch = ease_out(part(u, 0.15, 0.45)) * (1.0 - shut(at::COW))
        + part(u, DRESSED - 0.12, DRESSED) * (1.0 - shut(at::OUT + 0.15));
    if (at::COW..at::OUT).contains(&u) {
        // it drums its heels: both mallets, in turn
        let a = (u * 4.0).floor() as i64 % 2;
        c.arms.down = [if a == 0 { 0.5 } else { -0.4 }, if a == 0 { -0.4 } else { 0.5 }];
    }
    c.drum.dints.clear();
}

/// How the enemy is drawn in it: smaller as it goes in and as it comes out, and higher on the cow's legs.
pub(super) fn shape(tr: &Track, own: bool, st: &mut BallState, t: f64) {
    let Some((q, u)) = tr.holy(t) else { return };
    if own {
        if (0.3..at::OUT + 0.6).contains(&u) {
            // whatever goes in or out is before the hull
            st.air_bias = -1.4;
        }
        return;
    }
    if u < at::GULP {
        let v = part(u, 0.55, at::GULP);
        st.scale *= 1.0 - 0.58 * v * v;
        st.air_bias = 0.8;
    } else if (DRESSED..at::BURST).contains(&u) {
        let v = part(u, DRESSED, at::OUT);
        st.scale *= 0.45 + 0.55 * ease_out(v);
        st.air_bias = 0.5;
        st.lift += LEGS * v + hop(u, t);
    } else if u >= at::BURST {
        // off its legs
        let x = (u - at::BURST) * q.beat;
        st.lift += (LEGS - 14.0 * x * x).max(0.0);
    }
}

/// How high the gallop throws it.
fn hop(u: f64, t: f64) -> f64 {
    if (at::RUN..at::BURST).contains(&u) {
        0.30 * dmath::sin(t * 22.0).abs()
    } else {
        0.0
    }
}

/// The costume now.
fn costume(s: &Scene, q: &Holy, u: f64) -> Costume {
    let b = s.theirs();
    let out = across(q.way).0;
    let first = u < at::SLAM + 0.05;
    let beat = s.beat();
    let mut c = Costume {
        c: b.s,
        size: b.rp / 22.0,
        left: if first { out < 0.0 } else { out > 0.0 },
        gait: Gait::Stand,
        bell: 0.15 * dmath::sin(s.beats() * PI),
        moo: (at::MOO..at::MOO + 0.55).contains(&u),
        calm: u < 5.5,
        flat: 1.0,
    };
    if u < at::OUT {
        c.gait = Gait::Run(0);
        c.calm = false;
        c.moo = true;
    } else if u < at::RUN {
        // four feet on the floor, and it gives at the knees
        let x = (u - at::OUT) * beat;
        c.flat = 1.0 - 0.26 * dmath::cos(x * 20.0) * dmath::exp(-x * 9.0);
        if u >= 5.5 {
            // its bell rings
            c.bell = dmath::sin(s.t * 38.0);
            c.flat *= 1.0 + 0.03 * dmath::sin(s.t * 60.0);
        }
    } else {
        c.gait = Gait::Run(((s.t * 14.0).floor() as i64).rem_euclid(4) as u8);
        c.moo = true;
        c.bell = dmath::sin(s.t * 30.0);
        let x = (u - at::SLAM) * beat;
        if (-0.03..0.2).contains(&x) {
            // into the ropes: short and high
            c.flat = 1.0 + 0.45 * dmath::exp(-x.max(0.0) * 14.0);
        }
    }
    c
}

/// The cow on her way into the hatch, small as she gets there. (The loop's own cow is not drawn then.)
pub(super) fn takes_cow(s: &Scene) -> Option<f64> {
    s.tr.holy(s.t)
        .map(|(_, u)| u)
        .filter(|u| (at::GULP + 0.4..at::COW).contains(u))
}

/// What is drawn round the enemy, or before the hull.
pub(super) fn layers(s: &Scene, out: &mut Vec<Layer>) {
    let Some((q, u)) = s.tr.holy(s.t) else { return };
    let b = s.theirs();
    if takes_cow(s).is_some() {
        let (feet, ppu, _) = spot(s.cam, s.pose.cow, s.pose.cow_h);
        let v = part(u, 1.65, at::COW);
        let k = ppu / 35.5 * (1.0 - 0.6 * v * v);
        let mut c = Cow::new((feet.0, feet.1 + 4.0 * k - 20.0 * v));
        c.size = (k, k * (1.0 + 0.25 * arch(part(u, 1.45, at::COW))));
        c.pose = Stance::Up((s.t * 9.0) as i64 % 2 == 0);
        c.turn = 0.9 * v * v + 0.25 * dmath::sin(s.t * 6.0);
        c.wide = true;
        c.mouth = 2;
        c.bell = dmath::sin(s.t * 12.0);
        let mut sh = Sheet::new();
        c.draw(&mut sh);
        out.push(Layer::new(s.mine().z - 0.4, sh));
    }
    if (DRESSED..at::BURST).contains(&u) && s.foe.vis {
        let c = costume(s, q, u);
        let mut sh = Sheet::new();
        c.back(&mut sh);
        out.push(Layer::new(b.z + 0.03, sh));
        let mut sh = Sheet::new();
        c.front(&mut sh);
        out.push(Layer::new(b.z - 0.03, sh));
    }
}

/// When and where the costume split, whichever way it did.
fn split(s: &Scene) -> Option<(f64, usize, bool)> {
    let i = s.tr.holies.iter().rposition(|q| q.t <= s.t)?;
    let q = &s.tr.holies[i];
    let t = match q.broke {
        Some(b) if b > q.t + DRESSED * q.beat => b,
        Some(_) => return None,
        None => q.t + at::BURST * q.beat,
    };
    (s.t >= t).then(|| (t, i, across(q.way).0 > 0.0))
}

/// The two empty halves: they fly apart, fall, and lie there for a while.
pub(super) fn halves(s: &Scene, out: &mut Vec<Layer>) {
    let Some((t, i, left)) = split(s) else { return };
    let x = s.t - t;
    const LIE: f64 = 2.6;
    if x > LIE {
        return;
    }
    let p = s.was(1 - s.k, t);
    for front in [true, false] {
        // (the head goes on the way it ran, the tail stays behind)
        let dir = if front == left { -1.0 } else { 1.0 };
        let v = part(x, 0.0, 0.62);
        let r = if front { 0.9 } else { 1.7 };
        let lim = 2.5;
        let (dx, dy) = (dir * r * ease_out(v), if front { 0.5 } else { -0.35 } * v);
        let o = super::kit::at(dx, dy);
        let q = [(p[0] + o[0]).clamp(-lim, lim), (p[1] + o[1]).clamp(-lim, lim)];
        let h = 0.9 + 4.6 * v * (1.0 - v) * if front { 1.5 } else { 1.0 } - 0.65 * v;
        let (c, ppu, z) = spot(s.cam, q, h);
        let turn = dir * (0.25 + 1.45 * v + 4.2 * v * (1.0 - v)) * if i % 2 == 0 { 1.0 } else { 0.9 };
        let mut sh = Sheet::new();
        Costume::half(&mut sh, c, 1.12 * ppu / 35.5, turn, front, left);
        let mut l = Layer::new(z + 0.3, sh);
        l.solid = 1.0 - part(x, LIE - 0.4, LIE);
        out.push(l);
    }
}

/// Its shadows on the floor.
pub(super) fn floor(s: &Scene, sh: &mut Sheet) {
    if let Some((_, u)) = s.tr.holy(s.t)
        && (DRESSED..at::BURST).contains(&u)
    {
        shade(sh, s, s.foe.p, 1.5, s.pose.foe_h);
    }
}

/// Dust, stars, cloth and what it says.
pub(super) fn marks(s: &Scene, sh: &mut Sheet) {
    let Some(q) = s.tr.holies.iter().rev().find(|q| q.t <= s.t) else {
        return;
    };
    let beat = q.beat;
    let u = (s.t - q.t) / beat;
    let live = |b: f64| q.broke.is_none_or(|x| q.t + b * beat < x) && u >= b;
    let mut top = Sheet::new();
    for (n, b) in [at::BULGE, at::BIG].into_iter().enumerate() {
        let x = (u - b) * beat;
        if live(b) && x < 0.14 {
            // whatever it is, it has corners
            let m = s.mine();
            let side = if n == 0 { -1.0 } else { 1.0 };
            let r = m.rp * (0.5 + 0.2 * n as f64) * (1.0 - x * 4.0);
            star(
                &mut top,
                (m.s.0 + side * m.rp * 2.0, m.s.1 + m.rp * 1.0),
                r,
                [255.0, 212.0, 154.0],
            );
        }
    }
    if live(at::OUT) {
        let at_ = s.was(1 - s.k, q.t + at::OUT * beat);
        bits(&mut top, s, at_, (u - at::OUT) * beat, 14, 1.0, 3.4, &CLODS, 700);
    }
    for n in 0..8 {
        // its hoofs
        let b = at::RUN + 0.25 * f64::from(n);
        if live(b) {
            let p = s.was(1 - s.k, q.t + b * beat);
            bits(&mut top, s, p, (u - b) * beat, 5, 0.5, 2.4, &CLODS, 720 + n as u64);
        }
    }
    if let Some((t, i, _)) = split(s) {
        bits(
            &mut top,
            s,
            s.was(1 - s.k, t),
            s.t - t,
            26,
            0.7,
            6.0,
            &CLOTH,
            760 + i as u64,
        );
    }
    if !top.empty() {
        top.outline(1, INK);
        sh.put(&top);
    }
    if (at::MOO..at::RUN).contains(&u) && q.broke.is_none_or(|b| s.t < b) {
        let c = costume(s, q, u);
        let dir = if c.left { -1.0 } else { 1.0 };
        let mouth = (c.c.0 + dir * 40.0 * c.size, c.c.1 - 62.0 * c.size);
        moo(sh, mouth, dir, ease_out(part(u, at::MOO, at::MOO + 0.16)));
    }
    if (5.5..at::RUN).contains(&u) && q.broke.is_none_or(|b| s.t < b) {
        // the bell that frightens it
        let c = costume(s, q, u);
        let dir = if c.left { -1.0 } else { 1.0 };
        let bell = (c.c.0 + dir * 44.0 * c.size, c.c.1 + 8.0 * c.size);
        let r = 16.0 + 7.0 * ((s.t * 9.0).fract());
        for a in [-0.5, 0.35, 1.2] {
            let d = (dir * dmath::cos(a), dmath::sin(a));
            let (p, e) = (
                (bell.0 + d.0 * r, bell.1 + d.1 * r),
                (bell.0 + d.0 * (r + 8.0), bell.1 + d.1 * (r + 8.0)),
            );
            sh.seg(p, e, 4.0, INK);
            sh.seg(p, e, 2.0, [255.0, 220.0, 90.0]);
        }
    }
}

/// A bubble with its one line, its tail at the mouth.
fn moo(sh: &mut Sheet, mouth: P2, dir: f64, open: f64) {
    const WHITE: V3 = [255.0, 255.0, 255.0];
    let (w, h) = (39.0 * open, 16.0 * open);
    let c = (
        (mouth.0 + dir * 24.0).clamp(24.0 + 39.0, 332.0 - 39.0),
        (mouth.1 - 28.0).max(118.0),
    );
    let mut b = Sheet::new();
    let pts: Vec<P2> = [
        (-w + 5.0, -h),
        (w - 5.0, -h),
        (w, -h + 5.0),
        (w, h - 5.0),
        (w - 5.0, h),
        (-w + 5.0, h),
        (-w, h - 5.0),
        (-w, -h + 5.0),
    ]
    .iter()
    .map(|q| (c.0 + q.0, c.1 + q.1))
    .collect();
    b.poly(&pts, WHITE);
    let foot = (c.0 - dir * 12.0 * open, c.1 + h - 2.0);
    b.poly(
        &[
            (foot.0 - 8.0, foot.1),
            (foot.0 + 8.0, foot.1),
            between(foot, mouth, 0.9),
        ],
        WHITE,
    );
    b.outline(2, INK);
    if open > 0.9 {
        b.words("MOO?", c, 2, INK);
    }
    sh.put(&b);
}
