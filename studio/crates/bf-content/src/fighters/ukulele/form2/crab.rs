//! The hermit crab on the apron, at the lower right rope. It is the warning light: it does not care about a small wave, looks
//! up at the middle one, and is in its shell a beat before the big one. And it has a story of its own: it finds what is left of
//! the Ukulele's burnt board, and learns to surf.

use bf_core::dmath::{self, PI};
use bf_core::surfing::Kind;

use super::ink::{Fit, INK, KOA, KOA_D, KOA_L, Mask, P2, Pen, W2, lerp, sprite, ss};
use super::scene::Scene;
use super::water::{FOAM, FOAM_D};

/// Where on the apron it lives (ring frame), and how large it is drawn.
pub(super) const HOME: W2 = [3.38, 0.55];
pub(super) const SIZE: f64 = 1.0;

/// What it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mood {
    Idle,
    Looks,
    Hides,
    Runs,
}

/// It at `c` (its feet), looking to the `left`.
pub(super) fn crab(pen: &mut Pen<'_>, c: P2, mood: Mood, left: bool, k: f64, t: f64) {
    let name = match mood {
        Mood::Idle => "crab_idle",
        Mood::Looks => "crab_look_up",
        Mood::Hides => "crab_in_shell",
        Mood::Runs => {
            if (t * 9.0).rem_euclid(1.0) < 0.5 {
                "crab_run_1"
            } else {
                "crab_run_2"
            }
        }
    };
    // (it is drawn looking to the left)
    sprite(name).draw(pen, &Fit::at((c.0, c.1 - 7.5 * k)).scaled(k).mirrored(!left));
}

/// The stump of the board with it on it, `th` turned.
pub(super) fn surfs(pen: &mut Pen<'_>, c: P2, mood: Mood, left: bool, k: f64, th: f64, t: f64) {
    stump(pen, c, k, th);
    let (s, co) = (dmath::sin(th), dmath::cos(th));
    crab(pen, (c.0 + 3.0 * k * s, c.1 - 3.0 * k * co), mood, left, k, t);
}

/// What the lava left of the board: a hand's breadth of koa with black ends.
pub(super) fn stump(pen: &mut Pen<'_>, c: P2, k: f64, th: f64) {
    let f = Fit::at(c).scaled(k).turned(th);
    let m = f.poly(&[
        (-15.0, -3.5),
        (-9.0, -5.0),
        (9.0, -5.0),
        (15.0, -3.0),
        (13.0, 1.0),
        (15.0, 4.0),
        (8.0, 5.0),
        (-10.0, 5.0),
        (-14.0, 3.0),
        (-12.0, 0.0),
    ]);
    pen.obj(&m, KOA, Some(KOA_D), (0, -3), 1);
    pen.put(&f.line(&[(-9.0, -1.0), (9.0, -1.0)], 2.0).and(&m), KOA_L);
    for x in [-12.5, 12.5] {
        pen.put(&f.ell((x, 0.0), 3.4, 5.4, 0.0).and(&m), [36.0, 22.0, 20.0]);
    }
}

/// It on the apron, in the fight.
pub(super) fn apron(s: &Scene<'_>, pen: &mut Pen<'_>) {
    let t = s.t;
    let st = s.st;
    let beat = s.beat;
    let c0 = s.px(HOME, 0.0);
    // the stump is its own from the first lava on
    let owns = st.lavas.iter().any(|d| t > d.at(9.0) && d.ride.is_some());
    // it runs: from the lava, and before the big wave of the last special
    let (mut c, mut mood, mut left) = (c0, Mood::Idle, true);
    let hop = |b: f64| 3.0 * dmath::sin(PI * b.rem_euclid(1.0)).abs();
    if let Some(d) = &st.tube {
        let b = d.since(t);
        if (3.4..19.6).contains(&b) {
            // it has seen what is coming
            if b < 4.4 {
                (mood, left) = (Mood::Looks, true);
            } else if b < 6.4 {
                (mood, left) = (Mood::Runs, false);
                let u = (b - 4.4) / 2.0;
                c = (c0.0 + 130.0 * u, c0.1 - 90.0 * u);
            } else {
                return;
            }
            crab(pen, c, mood, left, SIZE, t);
            return;
        }
        if (19.6..21.0).contains(&b) {
            let u = 1.0 - (b - 19.6) / 1.4;
            c = (c0.0 + 90.0 * u, c0.1 - 62.0 * u);
            crab(pen, c, Mood::Runs, true, SIZE, t);
            return;
        }
    }
    if let Some(d) = st.lava(t).filter(|d| t < d.end) {
        let b = d.since(t);
        if (1.0..8.2).contains(&b) {
            // the floor is lava for it too: up and down the apron
            let x = dmath::sin(1.7 * b);
            c = s.px([HOME[0], HOME[1] - 0.9 * x], 0.0);
            crab(
                pen,
                (c.0, c.1 - hop(2.0 * b)),
                Mood::Runs,
                dmath::cos(1.7 * b) < 0.0,
                SIZE,
                t,
            );
            return;
        }
        if (8.2..9.0).contains(&b) {
            // something comes over the rope
            let u = (b - 8.2) / 0.8;
            let from = (c0.0 - 60.0, c0.1 - 60.0);
            let q = (
                lerp(from.0, c0.0, u),
                lerp(from.1, c0.1 - 14.0, u) - 34.0 * 4.0 * u * (1.0 - u),
            );
            crab(pen, c0, Mood::Looks, true, SIZE, t);
            stump(pen, q, SIZE, 7.0 * u);
            return;
        }
    }
    if let Some(d) = st.palm(t).filter(|d| t < d.end) {
        let b = (t - d.t0) / d.beat;
        mood = if (2.9..4.6).contains(&b) {
            Mood::Hides
        } else {
            Mood::Looks
        };
    }
    // the next wave, by its size
    if let Some(w) = st
        .surfs
        .iter()
        .find(|w| t < w.w.ta + (w.w.kind.over() + 0.4) * beat && t > w.w.ta - 1.9 * beat)
    {
        let b = w.w.b(t);
        match w.w.kind {
            Kind::Nose => {}
            Kind::Axe if b > -1.2 && b < 2.2 => mood = Mood::Looks,
            Kind::Falls if b > -1.0 => mood = Mood::Hides,
            Kind::Falls if b > -1.6 => mood = Mood::Looks,
            _ => {}
        }
        if owns {
            // it has its own small wave now, over the apron, and gets better at it
            let u = ss(w.w.kind.blow() + 0.2, w.w.kind.blow() + 1.6, b);
            let k = 4.0 * u * (1.0 - u);
            let n = st
                .surfs
                .iter()
                .filter(|x| x.w.ta <= w.w.ta && st.lavas.iter().any(|d| x.w.ta > d.end))
                .count();
            let steady = 1.0 / (1.0 + 0.6 * n as f64);
            c.1 -= 9.0 * k;
            if k > 0.05 {
                foam(pen, (c.0, c.1 + 8.0), 20.0 * k, t);
            }
            surfs(pen, c, mood, left, SIZE, 0.7 * steady * k * dmath::sin(9.0 * b), t);
            return;
        }
    }
    // it takes a step now and then
    let n = (t / (2.0 * beat)).floor() as i64;
    let b = (t / (2.0 * beat)).fract();
    if mood == Mood::Idle && n.rem_euclid(4) == 1 {
        left = n.rem_euclid(8) == 1;
        let x = if left { 0.0 } else { 0.28 };
        let u = ss(0.0, 0.8, b);
        let v = if left { 0.28 * u } else { x * (1.0 - u) };
        c = s.px([HOME[0], HOME[1] + v], 0.0);
        c.1 -= hop(4.0 * b) * f64::from(b < 0.8);
        if !owns {
            crab(pen, c, Mood::Runs, left, SIZE, t);
            return;
        }
    } else if mood == Mood::Idle && matches!(n.rem_euclid(8), 2..=4) {
        c = s.px([HOME[0], HOME[1] + 0.28], 0.0);
    }
    if owns {
        surfs(pen, c0, mood, left, SIZE, 0.0, t);
    } else {
        crab(pen, c, mood, left, SIZE, t);
    }
}

/// A lick of foam under something small.
pub(super) fn foam(pen: &mut Pen<'_>, c: P2, r: f64, t: f64) {
    if r < 2.0 {
        return;
    }
    let bumps: Vec<P2> = (0..=12)
        .map(|i| {
            let g = PI * f64::from(i) / 12.0;
            let q = 1.0 + 0.16 * dmath::sin(5.0 * g + 9.0 * t);
            (c.0 - r * dmath::cos(g) * q, c.1 - 0.3 * r * dmath::sin(g) * q)
        })
        .collect();
    let m = Mask::poly(&bumps).or(&Mask::ell((c.0, c.1), r, 0.22 * r, 0.0));
    pen.obj(&m, FOAM, Some(FOAM_D), (0, -2), 1);
}

/// The track of something that surfs: a white line that thins out, `pts` from the newest place back.
pub(super) fn track(pen: &mut Pen<'_>, pts: &[P2], w: f64) {
    let n = pts.len().max(2) as f64;
    for (i, ab) in pts.windows(2).enumerate() {
        let k = 1.0 - i as f64 / n;
        pen.put(&Mask::line(ab, w * k + 2.0), INK);
    }
    for (i, ab) in pts.windows(2).enumerate() {
        let k = 1.0 - i as f64 / n;
        pen.put(&Mask::line(ab, w * k), if i % 3 == 2 { FOAM_D } else { FOAM });
    }
}
