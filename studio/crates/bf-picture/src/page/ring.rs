//! The target ring round the ball a shot is aimed at (the better version's review, r10 3.4; "will it pop?" is r07
//! 3.10's): four arcs and four ticks that point in, in the shooter's colour between two lines of ink.
//!
//! It opens on the aim and closes a step a beat, standing still in between, so the eye counts down with it: on beat 4
//! it locks, red and thick, and a breath before the one it snaps shut on the ball. On its top a rest sign on a cream
//! disc says what is to come: standing there from beat 2, the ball is as good as gone; blinking on the beat, it hangs
//! on the dice.
//!
//! Where the camera does not show the shooter as its turn starts, or the ball it aims at, a small portrait of it stands
//! at the edge of the screen, in line with it, with an arrow ([`outside`]).

use bf_core::dmath;

use super::balls::drawn_r;
use super::camera::to_screen;
use super::hud::UNDER_RAIL;
use super::paint::{self, Glass, INK, Ink, RED, disc, fat, mix, over};
use super::{BarPicture, ring_of, slip};
use crate::bold::px::Surface;
use crate::camera::V3;
use crate::config::{H, SAFE, SAFE_BUTTONS, W, ease, lerp};
use crate::img::{Img, Rgb8};

/// How far out the ring stands on each beat of the aim, in the radii of the ball as it is drawn; from how far it opens;
/// and how far out it snaps to just before the one.
const STEPS: [f64; 4] = [2.6, 2.35, 2.1, 1.85];
const OPENS: f64 = 3.3;
const SNAPS: f64 = 1.45;
/// How long a step takes (two frames), and the last snap.
const STEP: f64 = 2.0 / 30.0;
const SNAP: f64 = 0.10;
/// How wide its line is, and once it has locked; and the punch it locks with.
const WIDE: (f64, f64) = (3.0, 5.0);
const PUNCH: f64 = 0.15;
/// Half an arc, in radians: each covers 64 degrees between two ticks.
const ARC: f64 = 0.56;
/// The disc its rest sign stands on, and the sign's height, in pixels.
const SIGN: (f64, f64) = (11.0, 16.0);
/// The portrait of a ball outside the frame: its glass's radius and its ring's width; how long its arrow is; how far its
/// middle stays inside the room the fight has, arrow, ink and all; and for how many beats of the aim the shooter has one.
const PORTRAIT: (f64, f64) = (12.0, 3.0);
const ARROW: usize = 6;
const INSIDE: f64 = 26.0;
const SHOOTER: f64 = 2.0;

/// The ring of the turn now over the finished frame at `t`, the camera looking through `view`; for the turns `unringed`,
/// whose shows mark their targets themselves, only its rest sign.
pub(super) fn draw(img: &mut Rgb8, pic: &BarPicture, t: f64, view: (f64, f64, f64), unringed: &[usize]) {
    let m = &pic.m;
    let Some((k, turn)) = (m.turns.iter().enumerate()).find(|(_, turn)| turn.t_aim <= t && t < turn.t_one) else {
        return;
    };
    let Some([x, y, _]) = ring_of(m, turn) else {
        return;
    };
    let beat = m.clock.bar / 4.0;
    let c = to_screen(view, x, y);
    let r = drawn_r(view.2);
    let u = t - turn.t_aim;
    let step = ((u / beat + 1e-9) as usize).min(STEPS.len() - 1);
    let since = u - step as f64 * beat;
    let from = if step == 0 { OPENS } else { STEPS[step - 1] };
    let mut far = lerp(from, STEPS[step], ease(since / STEP));
    let locked = step == STEPS.len() - 1;
    if locked {
        far *= 1.0 + PUNCH * (1.0 - since / 0.12).max(0.0);
    }
    let left = turn.t_one - t;
    if left < SNAP {
        far = lerp(SNAPS, far, ease(left / SNAP));
    }
    if !unringed.contains(&k) {
        let ink = Ink::of(pic.art.colors)[turn.side.index()];
        ring(
            img,
            c,
            far * r,
            if locked { RED } else { ink.col },
            if locked { WIDE.1 } else { WIDE.0 },
        );
    }
    // the rest sign: for sure, or on the beat while it may be
    let blinks = u.rem_euclid(beat) < beat / 2.0;
    if step >= 1 && pic.screen.hud.pops(m, t).is_some_and(|sure| sure || blinks) {
        let at = (c.0.round() as i32, (c.1 - far * r).round() as i32);
        let (d, n) = disc(SIGN.0);
        over(img, &fat(&d, 2), (at.0 - n - 2, at.1 - n - 2), INK, 1.0);
        over(img, &d, (at.0 - n, at.1 - n), [255.0, 246.0, 224.0], 1.0);
        let sign = paint::rest(SIGN.1);
        over(
            img,
            &sign,
            (at.0 - (sign.w / 2) as i32, at.1 - (sign.h / 2) as i32),
            INK,
            1.0,
        );
    }
}

/// The portraits over the finished frame at `t`, the camera looking through `view`: of the shooter now until its shot
/// leaves and of the ball it aims at until the one, where their middles are outside the frame or behind the rail.
pub(super) fn outside(img: &mut Rgb8, pic: &BarPicture, t: f64, view: (f64, f64, f64)) {
    let m = &pic.m;
    let Some(turn) = m.turns.iter().find(|turn| turn.t_aim <= t && t < turn.t_one) else {
        return;
    };
    let shooter = turn.ball.filter(|_| t < turn.t_aim + SHOOTER * m.clock.bar / 4.0);
    for ball in shooter.into_iter().chain(turn.aim.as_ref().map(|aim| aim.ball)) {
        let ball = &m.balls[ball];
        let (x, y) = to_screen(view, ball.x, ball.y);
        if (0.0..=W as f64).contains(&x) && (f64::from(UNDER_RAIL)..=H as f64).contains(&y) {
            continue;
        }
        let mut cy = y.clamp(f64::from(UNDER_RAIL) + INSIDE, f64::from(SAFE.3) - INSIDE);
        let right = if cy + INSIDE > f64::from(SAFE_BUTTONS.1) {
            SAFE_BUTTONS.0
        } else {
            SAFE.2
        };
        let cx = x.clamp(f64::from(SAFE.0) + INSIDE, f64::from(right) - INSIDE);
        // clear of a special's slip
        if let Some([x0, y0, x1, y1]) = slip::hangs(pic, t) {
            let beside = cx + INSIDE < x0 || cx - INSIDE > x1 || cy + INSIDE < y0 || cy - INSIDE > y1;
            if !beside {
                let under_the_rail = y0 < f64::from(UNDER_RAIL) + INSIDE;
                cy = if under_the_rail { y1 + INSIDE } else { y0 - INSIDE };
            }
        }
        let (dx, dy) = (x - cx, y - cy);
        let way = if dx.abs() >= dy.abs() {
            (dx.signum() as i32, 0)
        } else {
            (0, dy.signum() as i32)
        };
        let ink = Ink::of(pic.art.colors)[ball.side.index()];
        let glass = Glass {
            sprites: &pic.art.sprites[ball.side.index()],
            ink,
            r: PORTRAIT.0,
            ring: PORTRAIT.1,
            bright: 1.05,
            out: false,
        };
        let head = arrow(ARROW, way);
        let far = glass.reach() + ARROW as f64 / 2.0;
        let at = (
            (cx + far * f64::from(way.0)).round() as i32 - (head.w / 2) as i32,
            (cy + far * f64::from(way.1)).round() as i32 - (head.h / 2) as i32,
        );
        over(img, &fat(&head, 2), (at.0 - 2, at.1 - 2), INK, 1.0);
        over(img, &head, at, ink.light, 1.0);
        glass.draw(img, (cx, cy), (2.0, 4.0), 0.5);
    }
}

/// An arrow's head `n` pixels long that points the way `way`: left, right, up or down.
fn arrow(n: usize, way: (i32, i32)) -> Img<u8> {
    let (long, wide) = (n, 2 * n - 1);
    let (w, h) = if way.0 != 0 { (long, wide) } else { (wide, long) };
    let mut m: Img<u8> = Img::new(w, h, 1);
    for (i, o) in m.data.iter_mut().enumerate() {
        let (x, y) = (i % w, i / w);
        let (along, across) = if way.0 != 0 { (x, y) } else { (y, x) };
        let out = if way.0 + way.1 > 0 { along } else { n - 1 - along };
        *o = u8::from(across.abs_diff(n - 1) < n - out);
    }
    m
}

/// The ring itself, `far` pixels round `c`, `wide` pixels thick, in `col`.
fn ring(img: &mut Rgb8, c: (f64, f64), far: f64, col: V3, wide: f64) {
    let n = (far + 12.0).ceil() as i32;
    let (cx, cy) = (c.0.round() as i32, c.1.round() as i32);
    let side = (2 * n + 1) as usize;
    let mut m: Img<u8> = Img::new(side, side, 1);
    let quarter = dmath::PI / 2.0;
    for (i, o) in m.data.iter_mut().enumerate() {
        let (x, y) = ((i % side) as f64 - f64::from(n), (i / side) as f64 - f64::from(n));
        let off = dmath::hypot(x, y) - far;
        if off.abs() > 9.0 {
            continue;
        }
        let way = dmath::atan2(y, x);
        let arc = off.abs() <= wide / 2.0 && (way - quarter / 2.0 + ARC).rem_euclid(quarter) < 2.0 * ARC;
        // a tick on each side, thinner toward the ball
        let beside = x.abs().min(y.abs());
        let along = x.abs().max(y.abs()) - far;
        let tick = along > -8.0 && along < 5.0 && beside < ((along + 8.0) / 2.6).clamp(0.6, wide * 0.65 + 1.0);
        *o = u8::from(arc) | (u8::from(tick) << 1);
    }
    let at = (cx - n, cy - n);
    over(img, &fat(&m, 2), (at.0 - 2, at.1 - 2), INK, 1.0);
    let light = mix(col, [255.0; 3], 0.55);
    for (i, &on) in m.data.iter().enumerate().filter(|&(_, &on)| on != 0) {
        let (x, y) = ((i % side) as i32 - n, (i / side) as i32 - n);
        let middle = on == 1 && (dmath::hypot(f64::from(x), f64::from(y)) - far).abs() <= 0.8;
        img.mix(cx + x, cy + y, if middle { light } else { col }, 1.0);
    }
}
