//! After the K.O., the BASS RECORDER's way. Lost: its reel jumps off, rolls away trailing its last tape and wobbles to rest like a coin,
//! and its red lamp blinks slower and slower and goes out. Won: it blows its
//! spit out, and plays the K.O. again, and again, a bar each: the loser's double
//! gets up, its own double runs into it, HOT, CROSS, BUNS!, and the tape is wound back.

use bf_core::dmath;
use bf_picture::bold::px::Surface;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::playback::{Double, double, splash};
use super::tape::{self, Made, Reel, Shine, Sign, Sprites, W2, add, back_out, floor_at, lerp, lerp2, ss, unit};
use super::vfx;

const YELLOW: V3 = [255.0, 206.0, 40.0];
const WORDS: [&str; 3] = ["HOT", "CROSS", "BUNS!"];
/// The beats of a bar of the replay: the take sets off, it hits, the tape winds back.
const GO: f64 = 1.1;
const HIT: f64 = 2.0;
const BACK: f64 = 2.9;
/// Seconds after the loser is gone that it blows the wet out of its windway.
pub(super) const SPIT: f64 = 0.30;

/// Where it fell, on the floor.
fn fell(p: &PictureCtx, k: usize) -> W2 {
    p.run.p(p.sim_i(p.t_ko), k)
}

// ------------------------------------------------------------------ lost

/// Where its reel is `a` seconds after it jumped off, and how high.
fn rolls(from: W2, a: f64) -> (W2, f64) {
    let out = 1.0 - dmath::exp(-1.5 * a);
    // round toward the camera, away from the ropes
    let side = if from[0] - from[1] > 0.0 { -1.0 } else { 1.0 };
    let q = add(from, floor_at(side * (1.9 * out), 1.25 * out * out), 1.0);
    let q = [q[0].clamp(-2.4, 2.4), q[1].clamp(-2.4, 2.4)];
    let hop = (dmath::cos(7.5 * a)).abs() * dmath::exp(-2.6 * a);
    (q, 1.1 * hop)
}

/// The reel's last tape, over the ring.
pub(super) fn over(p: &PictureCtx, k: usize, f: &FrameCtx<'_>, arr: &mut Img<f32>, depth: &Img<f32>) {
    let a = f.t - p.t_hs;
    if p.lose != k || a < 0.0 {
        return;
    }
    let from = fell(p, k);
    let n = 34;
    let pts: Vec<W2> = (0..=n)
        .map(|j| {
            let u = f64::from(j) / f64::from(n);
            let q = rolls(from, a * (0.06 + 0.94 * u)).0;
            let flap = 0.22 * (1.0 - u) * dmath::sin(9.0 * u + 8.0 * a) * (0.35 + 0.65 * dmath::exp(-0.6 * a));
            add(q, floor_at(0.0, 1.0), flap)
        })
        .collect();
    let mut ribs = tape::ribs(&pts, 0.0, 0.0, 0.62 * ss(0.05, 0.4, a));
    let last = ribs.len() - 1;
    for (j, q) in ribs.iter_mut().enumerate() {
        q.y += 0.25 * (1.0 - j as f64 / last as f64) * (0.5 + 0.5 * dmath::sin(11.0 * a));
    }
    tape::ribbon_shadow(arr, f.cam, &ribs, 0.30);
    tape::ribbon(arr, depth, f.cam, &ribs, f.t, &Shine::default(), 0.0);
}

/// The reel and the lamp themselves, over the picture.
fn lost(p: &PictureCtx, k: usize, img: &mut Img<u8>, f: &FrameCtx<'_>) {
    let a = f.t - p.t_hs;
    let from = fell(p, k);
    let (at, up) = rolls(from, a);
    let q = vfx::at(f.cam, at[0], at[1], 0.12 + up);
    // on its edge while it rolls, then down like a coin, faster and flatter
    let down = ss(1.0, 1.3, a);
    let wob = dmath::exp(-1.15 * (a - 1.0).max(0.0));
    let spin = 9.0 * a + 5.0 * a * a;
    let tilt = if a < 1.0 { 0.0 } else { wob * dmath::sin(spin).abs() };
    let r = 0.44 * q.ppu;
    let ry = r * lerp(0.98, 0.84 * (1.0 - 0.55 * tilt), down);
    let reel = Reel {
        c: (q.s.0, q.s.1 - 0.5 * r * (1.0 - down) - 0.35 * r * tilt),
        rx: r * (1.0 - 0.10 * tilt),
        ry,
        rot: 9.0 * (1.0 - dmath::exp(-1.1 * a)) + 0.25 * wob * dmath::cos(spin) * down,
        tape: 0.7 * dmath::exp(-1.4 * a),
        a: 1.0,
    };
    tape::reel(img, &reel, &|_, _| true);
    // the lamp: slower and slower, and out
    let away = 1.0 - dmath::exp(-4.0 * a);
    let side = if from[0] - from[1] > 0.0 { 1.0 } else { -1.0 };
    let c = add(from, floor_at(side * 0.9, 0.35), away);
    let hop = 0.9 * dmath::cos(9.0 * a).abs() * dmath::exp(-3.4 * a);
    let s = vfx::at(f.cam, c[0].clamp(-2.6, 2.6), c[1].clamp(-2.6, 2.6), 0.10 + hop).s;
    let on = a < 3.1 && dmath::sin(13.0 * a - 1.9 * a * a) > 0.0;
    tape::lamp(img, s, on);
}

// ------------------------------------------------------------------ won

/// The replay at `t`: which bar, and the beat in it.
fn replay(p: &PictureCtx, t: f64) -> Option<(usize, f64)> {
    let beat = p.show.grid.beat;
    let b = (t - p.t_solo) / beat;
    (b >= 0.0).then(|| ((b / 4.0).floor() as usize, b.rem_euclid(4.0)))
}

/// Where the loser's double gets up, and where the take runs from.
fn stage(p: &PictureCtx, k: usize, f: &FrameCtx<'_>) -> (W2, W2) {
    let from = fell(p, 1 - k);
    let side = if from[0] - from[1] >= 0.0 { 1.0 } else { -1.0 };
    let me = f.fs[k].p;
    (floor_at(side * 2.35, 0.75), [me[0], me[1]])
}

/// The doubles' depth.
pub(super) fn item(p: &PictureCtx, k: usize, f: &FrameCtx<'_>) -> Option<f64> {
    if p.win != k || f.t < p.t_hs {
        return None;
    }
    replay(p, f.t).filter(|(_, b)| *b < HIT + 0.05)?;
    let (at, _) = stage(p, k, f);
    Some(vfx::at(f.cam, at[0], at[1], R).z - 0.1)
}

/// Draws them.
pub(super) fn draw(p: &PictureCtx, k: usize, cache: &Sprites, f: &FrameCtx<'_>, fr: &mut Frame) {
    let Some((_, b)) = replay(p, f.t) else {
        return;
    };
    let (at, me) = stage(p, k, f);
    let way = unit([at[0] - me[0], at[1] - me[1]]);
    let (mut arr, mut depth) = (fr.array(), fr.depth());
    let up = back_out(b / 0.7);
    if up > 0.1 {
        let one = Double {
            at,
            y: 0.35 * tape::arc(b / 0.7),
            size: 0.82,
            grown: up.clamp(0.15, 1.0),
            far: 0.0,
            way,
            a: 1.0,
            squash: 0.4 * (1.0 - ((b - 0.7) / 0.2).abs()).max(0.0),
            lit: if b > HIT - 0.02 { 0.8 } else { 0.0 },
            sign: false,
            who: 1 - k,
            bias: -0.12,
        };
        double(p, cache, f, &mut arr, &mut depth, &one);
    }
    if b > GO {
        let u = ((b - GO) / (HIT - GO)).clamp(0.0, 1.0);
        let to = add(at, way, -1.05 * R * 1.6);
        for (lag, a) in [(0.20, 0.25), (0.10, 0.45), (0.0, 1.0)] {
            let u = u - lag;
            if u > 0.0 {
                let one = Double {
                    at: lerp2(add(me, way, 0.5), to, u * u),
                    y: 0.0,
                    size: 0.72,
                    grown: ss(0.0, 0.35, u).max(0.3),
                    far: 4.0 * u * u,
                    way,
                    a,
                    squash: 0.0,
                    lit: 0.0,
                    sign: lag == 0.0,
                    who: k,
                    bias: if u < 0.25 { 0.9 } else { -0.14 },
                };
                double(p, cache, f, &mut arr, &mut depth, &one);
            }
        }
    }
    fr.set_array(&arr, Some(&depth));
}

/// The replay's stars.
pub(super) fn stars(p: &PictureCtx, k: usize, f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &Img<f32>) {
    if p.win != k || f.t < p.t_hs {
        return;
    }
    let Some((bar, b)) = replay(p, f.t) else {
        return;
    };
    let u = (b - HIT) * p.show.grid.beat / 0.34;
    if (0.0..1.0).contains(&u) {
        let (at, me) = stage(p, k, f);
        let way = unit([at[0] - me[0], at[1] - me[1]]);
        splash(
            arr,
            depth,
            f,
            fr,
            at,
            way,
            u,
            0.9 + 0.2 * (bar % 3) as f64,
            80 + (bar % 3) as i64,
        );
    }
}

/// Pfft: what every recorder player does after the last note. A puff out of the window, three drops of spit on the floor.
fn spit(p: &PictureCtx, k: usize, img: &mut Img<u8>, f: &FrameCtx<'_>) {
    let a = f.t - p.t_hs - SPIT;
    if !(0.0..1.4).contains(&a) {
        return;
    }
    let me = f.fs[k].p;
    let c = vfx::at(f.cam, me[0], me[1], R);
    let rp = R * c.ppu;
    let from = (c.s.0 + 0.26 * rp, c.s.1 - 0.44 * rp);
    tape::puff(img, from, 11.0, a / 0.45);
    let floor = vfx::at(f.cam, me[0], me[1], 0.0).s.1 + 6.0;
    for (j, (out, up)) in [(-44.0, 64.0), (-62.0, 88.0), (-30.0, 104.0)].into_iter().enumerate() {
        let s = a - 0.05 * j as f64;
        if s <= 0.0 {
            continue;
        }
        let (x, y) = (from.0 + out * s, from.1 - up * s + 260.0 * s * s);
        let wet = y >= floor;
        let y = y.min(floor);
        let dry = 1.0 - ss(1.0, 1.4, a);
        let (rx, ry): (i32, i32) = if wet { (4, 1) } else { (1, 2) };
        for yy in -ry - 1..=ry + 1 {
            for xx in -rx - 1..=rx + 1 {
                let edge = xx.abs() > rx || yy.abs() > ry;
                if edge && (xx.abs() > rx) && (yy.abs() > ry) {
                    continue;
                }
                let col = if edge {
                    [38.0, 60.0, 96.0]
                } else if yy < 0 || (wet && xx < 0) {
                    [255.0, 255.0, 255.0]
                } else {
                    [150.0, 220.0, 255.0]
                };
                img.mix(x.round() as i32 + xx, y.round() as i32 + yy, col, dry);
            }
        }
    }
}

/// What is drawn on the finished picture.
pub(super) fn after(p: &PictureCtx, k: usize, img: &mut Img<u8>, f: &FrameCtx<'_>) {
    if f.t < p.t_hs {
        return;
    }
    if p.lose == k {
        lost(p, k, img, f);
        return;
    }
    spit(p, k, img, f);
    let Some((bar, b)) = replay(p, f.t) else {
        return;
    };
    let (at, _) = stage(p, k, f);
    let c = vfx::at(f.cam, at[0], at[1], 0.0).s;
    let since = (b - HIT) * p.show.grid.beat;
    if (0.0..0.7).contains(&since) {
        let pop = back_out((since / 0.12).min(1.0));
        tape::sign(
            img,
            &Sign {
                text: WORDS[bar % 3],
                c: (c.0, c.1 + 34.0 - 10.0 * pop),
                scale: if bar % 3 == 2 { 3 } else { 2 },
                rock: 3.0,
                made: Made::Pear,
                holes: Some(bar as u8 % 3 + 1),
                a: 1.0 - ss(0.55, 0.7, since),
            },
        );
    }
    if b > BACK && b < 3.9 {
        tape::play_sign(img, (c.0, c.1 - 24.0), 9.0, 2, true, YELLOW, 1.0);
        tape::tear(img, (c.0, c.1 - 16.0), 26, 52, f.t);
    }
}
