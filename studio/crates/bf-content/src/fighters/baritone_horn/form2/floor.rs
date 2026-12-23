//! What a pass leaves in the ring: the crash in the ropes with its stars, the DONG of a corner post, the crowd's OLÉ! one beat later,
//! and the small roses that fall from the stands and stay on the floor.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::scene::{POST, POST_H};

use super::act::Scene;
use super::draw::{GOLD, INK, P2, W2, WHITE, lerp, lerp_p, polar, pop, put, px, rnd, round, ss};
use super::ole::Pass;
use super::temper::{give, points, star, stroke};
use super::wear::{lying_rose, small_rose};

/// A small rose from the stands: when it lands is some time after `t`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Rose {
    pub(super) t: f64,
    pub(super) n: i64,
    pub(super) at: W2,
}

/// How long it falls.
const FALL: f64 = 0.55;

/// The roses that lie there at the scene's moment; those that still fall are [`falling`].
pub(super) fn lying(s: &Scene<'_>, roses: &[Rose], arr: &mut Img<f32>) {
    for r in roses.iter().filter(|r| s.t >= r.t + FALL) {
        let age = s.t - r.t - FALL;
        // one small hop when it lands
        let hop = 5.0 * dmath::sin((age / 0.16).min(1.0) * PI);
        let c = px(s.cam(), r.at, 0.0);
        let side = if rnd(7, r.n as u64) > 0.5 { 1.0 } else { -1.0 };
        lying_rose(arr, (c.0, c.1 - 3.0 - hop), 0.8, side);
    }
}

/// The ones in the air.
pub(super) fn falling(s: &Scene<'_>, roses: &[Rose], arr: &mut Img<f32>) {
    for r in roses {
        let u = (s.t - r.t) / FALL;
        if !(0.0..1.0).contains(&u) {
            continue;
        }
        let c = px(s.cam(), r.at, 0.0);
        // from the stands behind the ring: in a high arc
        let side = if c.0 < 180.0 { -1.0 } else { 1.0 };
        let from = (c.0 + side * 70.0, c.1 - 190.0);
        let p = lerp_p(from, (c.0, c.1 - 3.0), u);
        let p = (p.0 + 4.0 * dmath::sin(u * TAU * 1.5), p.1 - 60.0 * u * (1.0 - u));
        round((c.0 + 1.0, c.1), 6.0 * u, 2.4 * u, |x, y, _| {
            super::draw::dim(arr, x, y, 0.7)
        });
        small_rose(arr, p, 0.85, (u * 9.0) as i64 % 2 == 0);
    }
}

/// The ropes, the stars, the post at a crash.
pub(super) fn crash(s: &Scene<'_>, q: &Pass, bell: bool, arr: &mut Img<f32>) {
    let Some(l) = q.lock.filter(|_| q.crash.is_some()) else {
        return;
    };
    let age = s.t - l.crash;
    if !(0.0..0.6).contains(&age) {
        return;
    }
    let out = [l.e[0] - l.a[0], l.e[1] - l.a[1]];
    let th = points(out) - PI / 2.0;
    let r = s.ball_r(l.e);
    if l.post {
        // DONG: two rings from the top of the post, and strokes round it
        let top = px(s.cam(), [POST * l.e[0].signum(), POST * l.e[1].signum()], POST_H);
        for (late, col) in [(0.0, GOLD[4]), (0.10, GOLD[3])] {
            let a = (age - late) / 0.42;
            if (0.0..1.0).contains(&a) {
                let rad = lerp(8.0, 40.0, 1.0 - (1.0 - a) * (1.0 - a));
                ring(arr, top, rad, rad * 0.62, if a < 0.7 { 2.6 } else { 1.4 }, col);
            }
        }
        if age < 0.24 {
            for i in 0..6 {
                let a = TAU * (f64::from(i) + 0.5) / 6.0;
                let g = 12.0 + 40.0 * age;
                stroke(arr, polar(top, a, g), a, 7.0 * (1.0 - age / 0.24) + 1.0, GOLD[4]);
            }
        }
        return;
    }
    let c = px(s.cam(), l.e, bf_picture::scene::R_BALL);
    let hit = polar(c, th, r + 4.0);
    // five stars back into the ring
    let u = age / 0.42;
    if u < 1.0 {
        for i in 0..5u64 {
            let a = th + PI + (i as f64 - 2.0) * 0.62;
            let far = (22.0 + 20.0 * rnd(q.rung as u64 * 7, i)) * (1.0 - (1.0 - u) * (1.0 - u));
            let p = polar(hit, a, far);
            let size = [7.0, 5.0, 8.0, 5.0, 6.0][i as usize] * (1.0 - u * u);
            star(
                arr,
                (p.0, p.1 - 10.0 * u),
                size,
                u * 2.0 + i as f64,
                if i % 2 == 0 { GOLD[3] } else { WHITE },
            );
        }
    }
    if bell && age < 0.30 {
        // CLONK: two strokes on each side of the bell
        let at = s.foe_px();
        let at = (at.0, at.1 + s.ball_r(s.foe) + 14.0);
        for side in [0.0, PI] {
            for i in [-0.4, 0.4] {
                stroke(
                    arr,
                    polar(at, side + i, 14.0 + 30.0 * age),
                    side + i,
                    6.0 * (1.0 - age / 0.30) + 1.0,
                    WHITE,
                );
            }
        }
    }
}

/// An oval ring `w` pixels thick, ink on both sides.
fn ring(arr: &mut Img<f32>, c: P2, rx: f64, ry: f64, w: f64, col: V3) {
    round(c, rx + w, ry + w, |x, y, _| {
        let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
        let d = dmath::hypot(dx / rx, dy / ry);
        let off = (d - 1.0) * (rx * dx.abs() + ry * dy.abs()) / (dx.abs() + dy.abs()).max(1e-6);
        if off.abs() < w / 2.0 {
            put(arr, x, y, col, 1.0);
        } else if off.abs() < w / 2.0 + 1.0 {
            put(arr, x, y, INK, 1.0);
        }
    });
}

/// How far the rope on side `side` is pushed out by the crash of `q` at each `u` along it.
pub(super) fn rope_give(q: &Pass, side: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
    let Some(l) = q.lock.filter(|_| q.crash.is_some()) else {
        return;
    };
    let age = t - l.crash;
    if !(0.0..1.4).contains(&age) {
        return;
    }
    const REACH: f64 = 2.0;
    let (x, z) = (l.e[0], l.e[1]);
    let on = match side {
        0 => z > REACH,
        1 => x > REACH,
        2 => z < -REACH,
        _ => x < -REACH,
    };
    if !on {
        return;
    }
    let along = match side {
        0 => (x + POST) / (2.0 * POST),
        1 => (POST - z) / (2.0 * POST),
        2 => (POST - x) / (2.0 * POST),
        _ => (z + POST) / (2.0 * POST),
    };
    let deep = if l.post { 0.16 } else { 0.52 } * give(age) * (1.0 - (y - 0.8).abs() * 0.35);
    for (d, &v) in disp.iter_mut().zip(u) {
        let k = (v - along) / 0.17;
        *d += deep * dmath::exp(-k * k);
    }
}

/// OLÉ! out of the stands on the side the crash was, a letter after the other, small: the crowd says it, not the ring.
pub(super) fn word(s: &Scene<'_>, at: f64, side: f64, arr: &mut Img<f32>) {
    let age = s.t - at;
    let long = 1.35 * s.beat;
    if !(0.0..long).contains(&age) {
        return;
    }
    let (cx, y0) = (180.0 + side * 118.0, 146.0);
    let turn = side * 0.30;
    const TEXT: [char; 4] = ['O', 'L', 'E', '!'];
    for (i, ch) in TEXT.into_iter().enumerate() {
        let a = age - 0.045 * i as f64;
        if a <= 0.0 {
            continue;
        }
        let up = pop(a / 0.16);
        let off = ss(long - 0.16, long, age);
        // a wave goes through it, as through a crowd
        let wave = 2.4 * dmath::sin(TAU * (a * 2.2 - 0.12));
        let x = (i as f64 - 1.5) * 13.0;
        let p = (
            cx + x * dmath::cos(turn),
            y0 + x * dmath::sin(turn) + 12.0 * (1.0 - up) - wave + 10.0 * off,
        );
        if up * (1.0 - off) > 0.35 {
            letter(arr, ch, p, i == 2);
        }
    }
}

/// One letter two pixels thick, gold on ink; `acute` puts its accent on.
fn letter(arr: &mut Img<f32>, ch: char, c: P2, acute: bool) {
    let Some(rows) = font::glyph(ch) else { return };
    let (x0, y0) = ((c.0 - 5.0).round() as i64, (c.1 - 7.0).round() as i64);
    let mut on: Vec<(i64, i64)> = Vec::new();
    for (y, row) in rows.iter().enumerate() {
        for (x, _) in row.iter().enumerate().filter(|b| *b.1) {
            on.push((x as i64, y as i64));
        }
    }
    if acute {
        on.extend([(3, -3), (2, -2)]);
    }
    let mut each = |grow: i64, dy: i64, col: &dyn Fn(i64) -> V3| {
        for &(x, y) in &on {
            for v in -grow..2 + grow {
                for u in -grow..2 + grow {
                    let y = y * 2 + v;
                    put(arr, x0 + x * 2 + u, y0 + y + dy, col(y), 1.0);
                }
            }
        }
    };
    each(1, 1, &|_| INK);
    each(1, 0, &|_| INK);
    each(0, 0, &|y| if y < 5 { GOLD[4] } else { GOLD[3] });
}
