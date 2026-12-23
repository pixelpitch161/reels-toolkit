//! DRUM HEAD in the picture: the shadow that grows while the enemy comes down, the BOOM, and the enemy flat on the inside of the screen the viewer
//! is holding: SPLAT, three cracks, held a beat, a squeaking slide down, and back into the ring.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold::px::Surface;
use bf_picture::config::BAYER;
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;
use bf_picture::sprite::render_sprite;

use super::body::{RP, screen};
use super::lay::{INK, Lay, P2, Rgb, WHITE, star};
use super::play;
use super::show::{Header, Show, Splat};

/// Where on the screen they stick, how big they are there, and how far they slide down.
const AT: P2 = (180.0, 228.0);
const BIG: f64 = 108.0;
const SLIDES: f64 = 92.0;
/// Seconds they take off the glass before the ring has them back.
const BACK: f64 = 0.1;
/// Seconds the cracks stay after they have dropped, and to be gone.
const STAYS: f64 = 0.5;
const HEALS: f64 = 0.3;

const YELLOW: Rgb = [255, 212, 56];
/// The skin of its head as it bulges.
const SKIN: Rgb = [246, 244, 236];

fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The header whose ball is off the ring at `t`: on its way to the glass, on it, or off it again.
fn off_ring(show: &Show, t: f64) -> Option<(&Header, Splat)> {
    show.heads
        .iter()
        .filter_map(|h| h.hit.map(|s| (h, s)))
        .find(|(_, s)| t >= s.t && t < s.drops + BACK)
}

/// Whether the ring has no enemy just now: the glass has them.
pub(super) fn gone(show: &Show, t: f64) -> bool {
    off_ring(show, t).is_some()
}

/// Whether they hide the drum in the ring, so that its HP number does not show through them.
pub(super) fn hides(show: &Show, t: f64) -> bool {
    off_ring(show, t).is_some_and(|(_, s)| t >= s.t + 0.6 * (s.on - s.t) && t < s.drops + 0.5 * BACK)
}

/// The time of the last BOOM, if it was no longer than `back` ago.
fn boom(show: &Show, t: f64, back: f64) -> Option<(f64, &Header)> {
    show.heads
        .iter()
        .filter(|h| h.hit.is_some_and(|s| t >= s.t && t < s.t + back))
        .map(|h| (t - h.boom, h))
        .next()
}

/// The skin of its head, driven out by the blow, as part of what is in front of its ball: `c` the ball's middle.
pub(super) fn bulge(show: &Show, t: f64, c: P2, s: f64) -> Option<Lay> {
    let (dt, _) = boom(show, t, 0.3)?;
    // out, a moment there, and it snaps back
    let k = ss(0.0, 0.03, dt) * (1.0 - ss(0.11, 0.17, dt));
    if k < 0.08 {
        return None;
    }
    let mut l = Lay::round(c, 50.0 * s, 80.0 * s);
    let up = 34.0 * k * s;
    l.poly(
        &[
            (c.0 - 17.0 * s, c.1 - 10.0 * s),
            (c.0 - 14.0 * s, c.1 - 14.0 * s - 0.8 * up),
            (c.0 - 6.0 * s, c.1 - 16.0 * s - up),
            (c.0 + 6.0 * s, c.1 - 16.0 * s - up),
            (c.0 + 14.0 * s, c.1 - 14.0 * s - 0.8 * up),
            (c.0 + 17.0 * s, c.1 - 10.0 * s),
        ],
        SKIN,
    );
    Some(l.ink(2))
}

/// The burst behind the enemy as the head meets them.
pub(super) fn burst(show: &Show, f: &FrameCtx<'_>, t: f64) -> Option<Lay> {
    let (dt, h) = boom(show, t, 0.24)?;
    let c = screen(f.cam, h.under, R + 2.1);
    let out = if dt < 0.04 { 56.0 } else { 78.0 };
    let open = ss(0.13, 0.24, dt);
    let mut l = Lay::round(c, 96.0, 96.0);
    l.poly(&star(c, out, 0.6 * out, 11, 0.1), WHITE);
    let mut l = l.ink(2);
    l.poly(&star(c, 0.82 * out, 0.52 * out, 11, 0.1), YELLOW);
    if open > 0.0 {
        l.hole(&star(c, out * open, 0.7 * out * open, 11, 0.3));
    }
    Some(l)
}

/// On the canvas: where they will come down.
pub(super) fn floor(show: &Show, f: &FrameCtx<'_>, t: f64, arr: &mut Img<f32>) {
    for h in &show.heads {
        let from = h.chip + 0.8 * show.beat;
        if t >= from && t < h.boom {
            let u = ((t - from) / (h.boom - from)).clamp(0.0, 1.0);
            let c = screen(f.cam, h.under, 0.0);
            let r = 7.0 + 23.0 * u;
            let mut l = Lay::round(c, r + 4.0, 0.85 * r + 4.0);
            l.oval(c, r, 0.84 * r, 0.0, [28, 18, 40]);
            l.edge(1, [214, 206, 236]);
            l.on(arr, 0.55 + 0.35 * u);
        }
        if let Some(s) = h.hit {
            play::puff(f.cam, h.under, t - s.t, 2.0, arr);
            play::puff(f.cam, s.lands, t - s.down, 1.5, arr);
        }
    }
}

/// Over the whole picture: they, on the glass, and its cracks.
pub(super) fn over(show: &Show, p: &PictureCtx, f: &FrameCtx<'_>, out: &mut Img<u8>, t: f64) {
    for h in &show.heads {
        let Some(s) = h.hit else { continue };
        if (s.on..s.drops + STAYS + HEALS).contains(&t) {
            cracks(out, t - s.on, 1.0 - ss(s.drops + STAYS, s.drops + STAYS + HEALS, t));
        }
    }
    word(show, out, t);
    let Some((h, s)) = off_ring(show, t) else { return };
    let k = 1 - show.k;
    let from = screen(f.cam, h.under, R + 2.1);
    // how they lie: the middle, how wide and high, how far turned
    let (c, rx, ry, roll) = if t < s.on {
        let u = ((t - s.t) / (s.on - s.t)).clamp(0.0, 1.0);
        let r = RP + (0.92 * BIG - RP) * u * u;
        // out of the drum's way first, then at us
        let up = -46.0 * dmath::sin(PI * u);
        (
            (from.0 + (AT.0 - from.0) * u, from.1 + (AT.1 - from.1) * u + up),
            r,
            r,
            360.0 * u,
        )
    } else {
        let dt = t - s.on;
        let flat = 0.13 * dmath::exp(-dt * 13.0) * dmath::cos(dt * 26.0);
        // it squeaks down in three pulls
        let v = ((t - s.slides) / (s.drops - s.slides)).clamp(0.0, 1.0);
        let pull = (3.0 * v).floor();
        let y = SLIDES * (pull + ss(0.35, 1.0, 3.0 * v - pull)).min(3.0) / 3.0;
        let long = 0.05 * dmath::sin(PI * (3.0 * v - pull)).max(0.0);
        let (mut c, mut rx, mut ry) = ((AT.0, AT.1 + y), BIG * (1.05 + flat), BIG * (0.97 - flat + long));
        if t > s.drops {
            let st = &f.fs[k];
            let to = screen(f.cam, st.p, R + st.lift);
            let u = ((t - s.drops) / BACK).clamp(0.0, 1.0);
            c = (c.0 + (to.0 - c.0) * u, c.1 + (to.1 - c.1) * u);
            (rx, ry) = (rx + (RP - rx) * u, ry + (RP - ry) * u);
        } else if v > 0.0 {
            smear(out, (AT.0, AT.1), y, rx);
        }
        (c, rx, ry, -14.0 + 10.0 * v)
    };
    pressed(show, p, out, k, c, (rx, ry), roll, t >= s.on && t <= s.drops);
}

/// What it leaves on the glass as it slides: two dull streaks.
fn smear(out: &mut Img<u8>, from: P2, y: f64, rx: f64) {
    for (x, w) in [(-0.72, 9.0), (-0.3, 5.0), (0.42, 12.0), (0.8, 6.0)] {
        let x = from.0 + x * rx;
        let y0 = from.1 - 0.6 * BIG * dmath::sin(0.5 * PI * (1.0 - (x - from.0).abs() / rx));
        for j in y0 as i32..(y0 + y) as i32 {
            for i in (x - 0.5 * w) as i32..(x + 0.5 * w) as i32 {
                if (i + j) % 2 == 0 {
                    out.mix(i, j, [236.0, 240.0, 250.0], 0.4);
                }
            }
        }
    }
}

/// Fighter `k`'s ball round `c` with the half-axes `r`, its instrument turned by `roll`; `flat` on the glass.
#[allow(clippy::too_many_arguments)]
fn pressed(show: &Show, p: &PictureCtx, out: &mut Img<u8>, k: usize, c: P2, r: P2, roll: f64, flat: bool) {
    let (col, glass) = (p.col[k], p.looks[k].glass());
    let tone: [f64; 3] = std::array::from_fn(|i| col[i] * 0.30 + glass[i] * 0.70);
    let rim = 4.0 + 0.04 * r.0;
    let n = r.0.max(r.1) as i32 + 8;
    let (cx, cy) = (c.0.round() as i32, c.1.round() as i32);
    for y in cy - n..=cy + n {
        for x in cx - n..=cx + n {
            let (dx, dy) = (f64::from(x) + 0.5 - c.0, f64::from(y) + 0.5 - c.1);
            let d = ((dx / r.0) * (dx / r.0) + (dy / r.1) * (dy / r.1)).sqrt();
            // how many pixels outside its edge
            let far = (d - 1.0) * r.0.min(r.1);
            if far > 4.0 {
                continue;
            }
            let b = BAYER[y.rem_euclid(4) as usize][x.rem_euclid(4) as usize];
            let v = if far > 3.0 {
                [255.0, 253.0, 248.0]
            } else if far > 0.0 || (far <= -rim && far > -rim - 2.0) {
                INK.map(f64::from)
            } else if far > -rim {
                col.map(|v| (v * 0.95 + 16.0).min(255.0))
            } else {
                let (u, w) = (dx / r.0, dy / r.1);
                let nz = (1.0 - u * u - w * w).max(0.0).sqrt();
                let lam = (-0.25 * u - 0.55 * w + nz * 0.6).clamp(0.0, 1.0);
                let band = (lam * 4.0 + b * 0.9).floor() / 4.0;
                // pressed against the glass its front is one flat, bright patch
                let m = if flat && d < 0.8 { 1.12 } else { 0.70 + 0.36 * band };
                tone.map(|v| (v * m).min(255.0))
            };
            out.mix(x, y, v, 1.0);
        }
    }
    // the instrument, a size bigger each time it has grown by eight pixels
    let size = ((0.86 * r.0 / 8.0).round() * 8.0).clamp(16.0, 104.0);
    let spr = render_sprite(
        &p.meshes[k],
        size as u32,
        p.view[k].0,
        p.view[k].2 + (roll / 15.0).round() * 15.0,
    );
    let (fx, fy) = (0.86 * r.0 / size, 0.86 * r.1 / size);
    let m = 0.5 * spr.w as f64;
    let (hx, hy) = ((m * fx).ceil() as i32, (m * fy).ceil() as i32);
    for y in -hy..=hy {
        for x in -hx..=hx {
            let (u, v) = (
                ((f64::from(x) + 0.5) / fx + m).floor(),
                ((f64::from(y) + 0.5) / fy + m).floor(),
            );
            if u < 0.0 || v < 0.0 || u >= spr.w as f64 || v >= spr.h as f64 {
                continue;
            }
            let q = spr.px(u as usize, v as usize);
            if q[3] > 0 {
                let c3 = [q[0], q[1], q[2]].map(|v| (f64::from(v) * 1.1).min(255.0));
                out.mix(cx + x, cy + y, c3, 1.0);
            }
        }
    }
    let goals = show
        .scores
        .iter()
        .filter(|s| p.fx_clock(s.t) <= s.t && s.t < show.heads.iter().map(|h| h.boom).fold(0.0, f64::max))
        .count();
    let inner = (r.0 - rim - 2.0, r.1 - rim - 2.0);
    let mut l = Lay::round(c, r.0 + 4.0, r.1 + 4.0);
    play::football(&mut l, c, goals, roll.to_radians(), r.0 / RP, (1.0, r.1 / r.0), 1.0);
    l.only_in(c, inner.0, inner.1);
    l.on(out, 1.0);
    // a highlight, and where the glass is pressed flat its edge
    let mut l = Lay::round(c, r.0 + 4.0, r.1 + 4.0);
    if flat {
        l.arc(c, 0.8 * r.0, 0.8 * r.1, 0.0, TAU, 1.6, WHITE);
        l.on(out, 0.55);
    } else {
        l.disc((c.0 - 0.38 * r.0, c.1 - 0.5 * r.1), 0.1 * r.0, WHITE);
        l.on(out, 1.0);
    }
}

/// Three cracks from where they hit the glass to its edge, with a fork each.
fn cracks(out: &mut Img<u8>, dt: f64, a: f64) {
    const WAYS: [&[P2]; 3] = [
        &[
            (-52.0, -66.0),
            (-88.0, -84.0),
            (-104.0, -128.0),
            (-150.0, -146.0),
            (-172.0, -198.0),
            (-196.0, -210.0),
        ],
        &[
            (70.0, -46.0),
            (104.0, -88.0),
            (128.0, -86.0),
            (152.0, -132.0),
            (196.0, -150.0),
        ],
        &[
            (-60.0, 60.0),
            (-98.0, 74.0),
            (-116.0, 112.0),
            (-152.0, 118.0),
            (-196.0, 160.0),
        ],
    ];
    const FORKS: [&[P2]; 3] = [
        &[(-104.0, -128.0), (-92.0, -168.0), (-108.0, -196.0)],
        &[(128.0, -86.0), (166.0, -74.0), (196.0, -84.0)],
        &[(-116.0, 112.0), (-104.0, 146.0), (-118.0, 176.0)],
    ];
    let mut l = Lay::frame();
    // they run out in the first frames
    let far = 1.0 - dmath::exp(-dt * 30.0);
    for (way, fork) in WAYS.iter().zip(FORKS) {
        let p = |q: &P2| (AT.0 + q.0 * (0.4 + 0.6 * far), AT.1 + q.1 * (0.4 + 0.6 * far));
        let main: Vec<P2> = way.iter().map(p).collect();
        l.line(&main, 2.6, WHITE);
        if far > 0.8 {
            let side: Vec<P2> = fork.iter().map(p).collect();
            l.line(&side, 1.4, WHITE);
        }
    }
    l.edge(1, INK);
    l.on(out, a);
}

/// BOOM! in the empty front of the ring.
fn word(show: &Show, out: &mut Img<u8>, t: f64) {
    const LONG: f64 = 0.62;
    let Some((dt, _)) = boom(show, t, LONG) else { return };
    let k = if dt < 0.05 { 6 } else { 5 };
    let c = (180.0, 408.0 + 50.0 * ss(LONG - 0.14, LONG, dt));
    let mut l = Lay::round(c, 130.0, 34.0);
    l.words("BOOM!", c, k, YELLOW);
    l.ink(3).on(out, 1.0);
}

/// What it does to the enemy's ball in the ring.
pub(super) fn state(show: &Show, st: &mut BallState, t: f64) {
    if gone(show, t) {
        st.vis = false;
    }
}
