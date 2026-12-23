//! The end of a fight. It won: the arena has fallen asleep, a slow spiral turns in its glass and on the floor round it, and
//! it tells whoever is watching what they will do when they wake up. It lost: it breaks into bars, tubes, sticks and yarn,
//! the dream comes over the ring once more and stops dead, and its cap sails down and has one last z to itself.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, DrawnBall};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R};

use super::act::Scene;
use super::draw::{
    CREAM, INK, P2, PETROL, STEEL, W2, along, cane, cap, edge, fill, lerp, lerp2, oval, pop, ppu, put, px, rnd, round,
    shadow, ss, word, yarn, zed,
};
use super::dream::ripple;

/// Its shatter parts and how many of each.
pub(super) const PARTS: [(&str, usize); 4] = [("bar", 8), ("tube", 5), ("yarn", 2), ("stick", 3)];

/// What it says.
const SAYS: [&str; 3] = ["WHEN YOU WAKE UP", "YOU WILL WATCH", "THIS AGAIN"];
/// Seconds after the K.O.'s freeze until it stands in the middle and the spiral opens, and the spiral's turns a second.
const OPENS: f64 = 1.75;
const TURNS: f64 = 0.42;
/// How far the spiral on the floor reaches, and from one of its arms to the next (units).
const REACH: f64 = 2.7;
const PITCH: f64 = 0.74;
/// Its own rose gold: the bar's face, its lit edge, its side.
const GOLD: [V3; 3] = [[244.0, 184.0, 160.0], [255.0, 226.0, 208.0], [138.0, 90.0, 78.0]];

/// How far the spell is open at `t`, from 0 to 1, if the Vibraphone (`k`) won: until the loser is put together again.
fn spell(p: &PictureCtx, k: usize, t: f64) -> f64 {
    if k != p.win || !p.t_ko.is_finite() {
        return 0.0;
    }
    let (a, z) = (p.t_hs + OPENS, p.show.grid.t_reassemble);
    ss(a, a + 0.9, t) * (1.0 - ss(z, z + 0.45, t))
}

/// Whether its number is not to be read: the spiral has the whole glass.
pub(super) fn hides_hp(p: &PictureCtx, k: usize, t: f64) -> bool {
    spell(p, k, t) > 0.3
}

/// Which side of the spiral a place `d` from its middle and at the angle `a` is on: its arms are `pitch` apart.
fn arm(d: f64, a: f64, pitch: f64, t: f64) -> bool {
    (a / TAU + d / pitch - TURNS * t).rem_euclid(1.0) < 0.5
}

/// The spiral on the floor, round whoever has won.
pub(super) fn paint(p: &PictureCtx, k: usize, col: &mut [V3], c: &CanvasCtx<'_>) {
    let open = spell(p, k, c.t);
    if open <= 0.0 {
        return;
    }
    let at = c.fs[k].p;
    let far = REACH * open;
    for (j, out) in col.iter_mut().enumerate() {
        let (x, y) = (c.sxp[j] - at[0], c.szp[j] - at[1]);
        if x.abs() > far || y.abs() > far {
            continue;
        }
        let d = (x * x + y * y).sqrt();
        if d > far {
            continue;
        }
        // (screen axes: it turns the same way as the one in the glass)
        let on = arm(d, dmath::atan2(x + y, x - y), PITCH, c.t);
        // it runs out in ever thinner arms, not in an edge
        let k = 1.0 - ss(0.72 * far, far, d);
        let (to, a) = if on {
            ([20.0, 26.0, 66.0], 0.6 * k)
        } else {
            ([226.0, 214.0, 236.0], 0.34 * k)
        };
        *out = std::array::from_fn(|i| out[i] + (to[i] - out[i]) * a);
    }
}

/// How the spiral lies in the glass of ball `b`.
fn glass(arr: &mut Img<f32>, b: &DrawnBall, open: f64, t: f64) {
    let r = (b.rp - 1.0) * open;
    if r < 2.0 {
        return;
    }
    round(b.s, r, r, |x, y, d| {
        let (dx, dy) = (x as f64 + 0.5 - b.s.0, y as f64 + 0.5 - b.s.1);
        let on = arm(d * r, dmath::atan2(dy, dx), 13.0, t);
        let col = if on { PETROL } else { CREAM };
        // the glass is round: darker at its lower right
        let k = 1.0 - 0.3 * ss(0.35, 1.0, d * (0.5 + 0.5 * (dx + dy) / (1.42 * r * d.max(1e-6))));
        put(arr, x, y, col.map(|v| v * k), 1.0);
    });
    // the light on the glass
    oval(
        arr,
        (b.s.0 - 0.45 * r, b.s.1 - 0.5 * r),
        0.2 * r,
        0.13 * r,
        [255.0; 3],
        0.9 * open,
    );
}

/// Where somebody sleeps in the stands, clear of the captions and the fighters' bars.
const SEATS: [P2; 12] = [
    (38.0, 66.0),
    (306.0, 52.0),
    (92.0, 40.0),
    (214.0, 60.0),
    (330.0, 92.0),
    (150.0, 74.0),
    (52.0, 556.0),
    (286.0, 540.0),
    (130.0, 602.0),
    (222.0, 566.0),
    (336.0, 598.0),
    (24.0, 622.0),
];

/// Over the finished ring, from the K.O. on.
pub(super) fn draw(s: &Scene<'_>, arr: &mut Img<f32>, drawn: &[DrawnBall]) {
    let t = s.f.t;
    if s.k != s.p.win {
        // the dream comes over the ring once more ... and stops dead
        let b = (t - s.p.t_hs) / s.beat;
        if (0.0..2.25).contains(&b) {
            ripple(arr, 5.0 * ss(0.0, 1.6, b), 0.45 * b * b, &[]);
        }
        // (the parts fly over everything in the ring, and the cap comes down on top of them)
        draw_cap(s, arr);
        return;
    }
    let open = spell(s.p, s.k, t);
    if open <= 0.0 {
        return;
    }
    if let Some(b) = drawn.iter().find(|b| b.k == s.k) {
        glass(arr, b, open, t);
    }
    let from = s.p.t_hs + OPENS + 0.5;
    let end = s.p.show.grid.t_reassemble;
    // the whole house is asleep
    for (i, &q) in SEATS.iter().enumerate() {
        let u = (t - from) / 2.6 - rnd(4400 + i as u64, 1);
        if u < 0.0 {
            continue;
        }
        let u = u.rem_euclid(1.0);
        let a = (6.0 * u).min(1.0) * (1.0 - ss(0.7, 1.0, u)) * open;
        let x = q.0 + 5.0 * dmath::sin(TAU * (u + 0.1 * i as f64)) + 8.0 * u;
        zed(arr, (x, q.1 - 26.0 * u), 7.0 + 7.0 * u, a);
    }
    // what it says, one line after another, sooner if there is not much time left
    let gap = ((end - from - 1.4) / 3.0).clamp(0.25, 0.85);
    for (i, says) in SAYS.iter().enumerate() {
        let age = t - from - gap * i as f64;
        if age < 0.0 {
            continue;
        }
        let go = 1.0 - ss(end - 0.1, end + 0.3, t);
        let y = 338.0 + 20.0 * i as f64 + 1.5 * dmath::sin(PI * (t - from) / s.beat - 0.7 * i as f64);
        word(
            arr,
            says,
            (180.0, y),
            2,
            pop(age / 0.28) * go,
            [[255.0, 250.0, 240.0], [255.0, 206.0, 196.0]],
            1.0,
        );
    }
}

// ------------------------------------------------------------------ what is left of it

/// A corner of a part: `along` it and `across` it from its middle `pos`, as it lies turned by `rot` and tipped over by
/// `tip` (0: flat).
fn corner(cam: &Cam, pos: V3, rot: f64, tip: f64, l: f64, a: f64) -> P2 {
    let (c, s) = (dmath::cos(rot), dmath::sin(rot));
    let (flat, up) = (a * dmath::cos(tip), a * dmath::sin(tip));
    px(
        cam,
        [pos[0] + l * c - flat * s, pos[2] + l * s + flat * c],
        (pos[1] + up).max(0.0),
    )
}

/// One of its shatter parts, flying or lying.
pub(super) fn part(arr: &mut Img<f32>, cam: &Cam, kind: &str, pos: V3, rot: f64, size: f64) {
    let high = pos[1] > 0.06;
    // it tumbles as it flies and lies flat in the end
    let tip = if high { 1.7 * rot } else { 0.0 };
    let q: W2 = [pos[0], pos[2]];
    let unit = ppu(cam, q, pos[1]);
    if high {
        let c = px(cam, q, 0.0);
        shadow(arr, c, 8.0, 3.5, 0.25);
    }
    match kind {
        "bar" => {
            let (l, w) = (0.34 + 1.2 * size, 0.1);
            let ps = [(-l, -w), (l, -w), (l, w), (-l, w)].map(|(a, b)| corner(cam, pos, rot, tip, a, b));
            // its thickness, below it
            let low = ps.map(|p| (p.0, p.1 + 3.0));
            fill(arr, &low, INK, 1.0);
            edge(arr, &low, 2.2, INK, 1.0);
            edge(arr, &ps, 2.2, INK, 1.0);
            fill(arr, &ps.map(|p| (p.0, p.1 + 1.6)), GOLD[2], 1.0);
            fill(arr, &ps, GOLD[0], 1.0);
            let (a, b) = (
                corner(cam, pos, rot, tip, -0.9 * l, -0.4 * w),
                corner(cam, pos, rot, tip, 0.9 * l, -0.4 * w),
            );
            along(a, b, 1.2, |x, y, _, _| put(arr, x, y, GOLD[1], 1.0));
            for e in [-0.56, 0.56] {
                let h = corner(cam, pos, rot, tip, e * l, 0.0);
                oval(arr, h, 1.5, 1.3, INK, 1.0);
            }
        }
        "tube" => {
            let l = 0.22 + 0.9 * size;
            let (a, b) = (corner(cam, pos, rot, tip, -l, 0.0), corner(cam, pos, rot, tip, l, 0.0));
            along(a, b, 8.0, |x, y, _, _| put(arr, x, y, INK, 1.0));
            along(a, b, 6.0, |x, y, _, s| {
                let col = if s.abs() < 0.35 {
                    STEEL[1]
                } else if s < 0.0 {
                    STEEL[0]
                } else {
                    STEEL[2]
                };
                put(arr, x, y, col, 1.0);
            });
            oval(arr, b, 3.6, 3.0, INK, 1.0);
            oval(arr, b, 2.2, 1.7, STEEL[2], 1.0);
        }
        "yarn" => {
            let c = px(cam, q, pos[1] + 0.12);
            // its thread, behind it
            let e = corner(cam, pos, 0.4 * rot, 0.0, -0.5, 0.0);
            along((c.0, c.1 + 3.0), e, 1.4, |x, y, _, _| put(arr, x, y, CREAM, 1.0));
            yarn(arr, c, 0.21 * unit, rot, (1.0, 1.0), 1.0);
        }
        _ => {
            let l = 0.45 + size;
            cane(
                arr,
                corner(cam, pos, rot, tip, -l, 0.0),
                corner(cam, pos, rot, tip, l, 0.0),
                3.0,
                1.0,
            );
        }
    }
}

/// How long its cap is in the air (seconds of the shatter's own time), and how high it goes.
const SAILS: f64 = 2.3;
const HIGH: f64 = 2.6;

/// Where the cap comes to lie: on the side of the ring's middle where it broke, clear of whoever has won.
fn rest(s: &Scene<'_>) -> W2 {
    let q = s.p.p_ko[s.k];
    let r = dmath::hypot(q[0], q[1]);
    let way = if r < 0.2 { [-0.7, 0.7] } else { [q[0] / r, q[1] / r] };
    let far = r.clamp(1.75, 2.3);
    way.map(|v| (v * far).clamp(-A + 0.75, A - 0.75))
}

/// Where the cap is, how high, and how it is turned; and how long it has lain.
fn sails(s: &Scene<'_>) -> Option<(W2, f64, f64, f64)> {
    let (p, g, t) = (s.p, &s.p.show.grid, s.f.t);
    if s.k == p.win || t < p.t_hs || t >= g.t_glide - 0.1 {
        return None;
    }
    let age = p.part_time(t);
    let (from, to) = (p.p_ko[s.k], rest(s));
    let back = ss(g.t_reassemble, g.t_glide - 0.1, t);
    let u = (age / SAILS).clamp(0.0, 1.0);
    // up in a rush, down like a leaf: to and fro, tipping over at each end
    let rise = (u / 0.22).min(1.0);
    let fall = ((u - 0.22) / 0.78).clamp(0.0, 1.0);
    let h = R + (HIGH - R) * rise * (2.0 - rise) * (1.0 - fall) - (R - 0.12) * fall;
    let sway = dmath::sin(3.0 * TAU * fall) * (1.0 - fall);
    let at = lerp2(from, to, u);
    let at = [at[0] + 0.5 * sway, at[1] - 0.5 * sway];
    Some((
        lerp2(at, from, back),
        lerp(h, R, back) + 0.8 * dmath::sin(PI * back),
        0.55 * dmath::cos(3.0 * TAU * fall) * (1.0 - fall) * rise + 5.0 * back,
        age - SAILS,
    ))
}

/// Draws the cap of a beaten Vibraphone, and its last z.
fn draw_cap(s: &Scene<'_>, arr: &mut Img<f32>) {
    let Some((at, h, th, lain)) = sails(s) else {
        return;
    };
    let ground = px(s.cam(), at, 0.0);
    shadow(
        arr,
        (ground.0, ground.1 + 2.0),
        13.0,
        5.0,
        lerp(0.42, 0.2, (h / HIGH).min(1.0)),
    );
    let c = px(s.cam(), at, h);
    // it comes down with a small flop
    let flop = if (0.0..0.3).contains(&lain) {
        1.0 - 0.3 * (1.0 - lain / 0.3)
    } else {
        1.0
    };
    cap(arr, (c.0, c.1 + 2.0), 1.0, true, th, flop);
    let u = (lain - 0.35) / 2.4;
    if (0.0..1.0).contains(&u) {
        let a = (8.0 * u).min(1.0) * (1.0 - ss(0.72, 1.0, u));
        let x = c.0 + 10.0 + 6.0 * dmath::sin(TAU * u) + 8.0 * u;
        zed(arr, (x, c.1 - 16.0 - 34.0 * u), 9.0 + 7.0 * u, a);
    }
}
