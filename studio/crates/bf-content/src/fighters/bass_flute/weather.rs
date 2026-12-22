//! The weather, which only gets worse: after UP AND AWAY the floor is wet and it drizzles, and only where the flute
//! walks it stays dry (it has its umbrella); in ONE DROP it pours, the sky goes dark and the whole crowd opens its
//! umbrellas; after the bloom the sun is out and the floor is dry. While it is wet the balls are mirrored in it.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::scene::to_world;

use super::kit::{INK, LIGHT, Layer, P2, Sheet, W2, ease_out, lerp, rnd, see};
use super::scene::{F, Scene};
use super::storm;
use super::track::{Storm, Track};

/// What water does to the floor's colour.
const WET: V3 = [0.42, 0.46, 0.62];
/// A puddle's blue, and what it adds to a floor that is nearly black already.
const WATER: V3 = [0.0, 64.0, 150.0];
const GLOW: V3 = [8.0, 46.0, 112.0];
/// What the wet adds to such a floor.
const SHEEN: V3 = [6.0, 34.0, 84.0];
/// What the storm does to everything behind the balls.
const DARK: V3 = [0.46, 0.52, 0.68];
/// Half the width of the dry floor the flute walks on, in units.
const DRY: f64 = 1.28;
/// The sun.
const SUN: V3 = [255.0, 222.0, 140.0];

/// Turns the picture under everything on `pool` to water: blue on a light floor, lit from within on a dark one (`dark`
/// 1), a line of light along its far edge.
pub(super) fn soak(arr: &mut Img<f32>, pool: &Sheet, dark: f64) {
    for y in 0..H as i64 {
        for x in 0..W as i64 {
            if pool.get(x, y).is_none() {
                continue;
            }
            let rim = pool.get(x, y - 1).is_none();
            let px = arr.px_mut(x as usize, y as usize);
            for c in 0..3 {
                let was = f64::from(px[c]);
                let wet = lerp(lerp(was, WATER[c], 0.55), was + GLOW[c], dark);
                px[c] = if rim { lerp(wet, LIGHT[c], 0.7) } else { wet } as f32;
            }
        }
    }
}

/// The floor at a time.
#[derive(Clone, Copy, Debug)]
pub(super) struct Floor {
    /// How wet it is: 0 dry, 0.5 after the flight, 1 in the storm.
    pub(super) wet: f64,
    /// How far the water has run from where it came down (a point, a radius).
    pub(super) front: Option<(W2, f64)>,
    /// The dry patch the flute walks on.
    pub(super) dry: f64,
    /// The sun's dry floor: from where, how far.
    pub(super) sun: Option<(W2, f64)>,
}

/// How the floor is at `t`.
pub(super) fn floor(tr: &Track, t: f64) -> Option<Floor> {
    let low = tr.storms.iter().find(|s| s.t <= t);
    let sky = low.and_then(|s| s.sky).filter(|&q| q <= t);
    let sun = low.and_then(|s| s.bloom).filter(|b| b.0 <= t);
    if let Some((t1, at, _)) = sun
        && t - t1 > 0.5
    {
        let _ = at;
        return None;
    }
    let crash = tr.wet_from().filter(|&q| q <= t);
    // the drop that got through: the dry patch closes round it
    let plip = low.and_then(|s| s.plip).filter(|&q| q <= t);
    if crash.is_none() && sky.is_none() {
        return None;
    }
    let from = crash.and_then(|c| tr.flights.iter().find(|f| f.crash == Some(c)).map(|f| (c, f.down)));
    let front = match (from, sky) {
        (Some((c, at)), _) if t - c < 0.6 => Some((at, 11.0 * (t - c) / 0.5)),
        (None, Some(q)) if t - q < 0.6 => low.map(|s| (s.at, 11.0 * (t - q) / 0.5)),
        _ => None,
    };
    Some(Floor {
        wet: match sky {
            Some(q) => lerp(if crash.is_some() { 0.5 } else { 0.0 }, 0.95, steps((t - q) / 0.3)),
            None => 0.5,
        },
        front,
        dry: match plip {
            Some(q) => DRY * (1.0 - ((t - q) / (5.0 * F)).clamp(0.0, 1.0)),
            None => DRY,
        },
        sun: sun.map(|(t1, at, _)| (at, 13.0 * ease_out((t - t1) / 0.45))),
    })
}

/// 0 to 1 in three hard steps.
fn steps(u: f64) -> f64 {
    (u.clamp(0.0, 1.0) * 3.0).ceil() / 3.0
}

/// The canvas's colours under the water.
pub(super) fn canvas(tr: &Track, k: usize, col: &mut [V3], c: &CanvasCtx<'_>, dark: f64) {
    let Some(q) = floor(tr, c.t) else { return };
    let me = c.fs[k].p;
    for (i, px) in col.iter_mut().enumerate() {
        let (x, z) = (c.sxp[i], c.szp[i]);
        let ragged = 0.25 * dmath::sin(3.1 * x + 1.7 * z) + 0.2 * dmath::sin(2.3 * z - 4.3 * x);
        if let Some((at, r)) = q.front
            && dmath::hypot(x - at[0], z - at[1]) + ragged > r
        {
            continue;
        }
        if let Some((at, r)) = q.sun
            && dmath::hypot(x - at[0], z - at[1]) < r
        {
            continue;
        }
        let d = eight(x - me[0], z - me[1]);
        if d < q.dry {
            if d > q.dry - 0.07 {
                *px = std::array::from_fn(|j| lerp(px[j], LIGHT[j], 0.6));
            }
            continue;
        }
        let mut k = q.wet;
        // light lies on the water in broken streaks, across the picture
        let (sx, sy) = (c.xs[i] as i64, c.ys[i] as i64);
        let row = sy.div_euclid(2);
        let cell = (sx + (rnd(row as usize, 21) * 97.0) as i64).div_euclid(9);
        let shine = sy.rem_euclid(4) < 2 && rnd((row * 911 + cell) as usize, 22) > 0.955;
        if shine {
            k *= 0.25;
        }
        for j in 0..3 {
            px[j] = px[j] * lerp(1.0, WET[j], k) + SHEEN[j] * k.min(0.62) * dark;
        }
        if shine {
            for j in 0..3 {
                px[j] += LIGHT[j] * (0.13 + 0.12 * dark) * q.wet;
            }
        }
    }
}

/// How far out of the middle of an octagon a point lies: the dry patch has eight sides, as the umbrella has.
fn eight(x: f64, z: f64) -> f64 {
    let (x, z) = (x.abs(), z.abs());
    x.max(z).max((x + z) * std::f64::consts::FRAC_1_SQRT_2)
}

/// The balls in the wet floor: under each that stands outside the dry patch, its colour in broken rows of light,
/// narrower and narrower, that jump about as the water does.
pub(super) fn mirror(s: &Scene, arr: &mut Img<f32>) {
    let Some(q) = floor(s.tr, s.t).filter(|q| q.sun.is_none()) else {
        return;
    };
    let ring = ringside(s);
    let me = s.me.p;
    let clock = (s.t / (4.0 * F)).floor() as usize;
    for (kk, st) in [(s.k, s.me), (1 - s.k, s.foe)] {
        if !st.vis || st.shattered || eight(st.p[0] - me[0], st.p[1] - me[1]) < q.dry {
            continue;
        }
        let b = if kk == s.k { s.mine() } else { s.theirs() };
        let foot = see(s.cam, to_world(st.p[0], st.p[1], 0.0)).0;
        // what flies is as far down in the water as it is up in the air
        let y0 = foot.1 + 0.35 * b.rp + (foot.1 - b.s.1 - 0.5 * b.rp).max(0.0) + 0.55 * b.rp;
        let col = s.p.col[kk];
        for row in 0..10usize {
            let u = row as f64 / 9.0;
            let half = lerp(b.rp, 4.0, u);
            let jump = (rnd(clock * 31 + row, 45 + kk as u64) * 3.0).floor() - 1.0;
            let y = (y0 + 4.0 * row as f64).round() as i64;
            let mid = foot.0 + jump;
            for x in (mid - half).round() as i64..=(mid + half).round() as i64 {
                let white = row == 2 && (x as f64 - mid + 0.45 * half).abs() < 5.0;
                // rows of dashes, not bars
                if !white && rnd((x.div_euclid(7) as usize).wrapping_mul(577) + row * 7 + clock * 3, 46) > 0.8 - 0.3 * u
                {
                    continue;
                }
                for yy in [y, y + 1] {
                    if x < 0
                        || yy < 0
                        || x >= W as i64
                        || yy >= H as i64
                        || beyond(&ring, (x as f64 + 0.5, yy as f64 + 0.5)) > -4.0
                    {
                        continue;
                    }
                    let px = arr.px_mut(x as usize, yy as usize);
                    for c in 0..3 {
                        let light = if white { 190.0 } else { col[c] * 0.45 * (1.0 - 0.45 * u) };
                        px[c] = (f64::from(px[c]) + light * (0.5 + 0.5 * q.wet)).min(255.0) as f32;
                    }
                }
            }
        }
    }
}

/// How dark the storm makes everything behind the balls (0 to 1), and whether it stands still.
fn dark(low: &Storm, t: f64) -> f64 {
    // everything goes a little quiet for the one drop
    let still = if t < low.end {
        0.42 * steps((t - low.t - 0.1) / 0.5)
    } else {
        0.0
    };
    let Some(sky) = low.sky else { return still };
    let up = steps((t - sky + 0.35) / 0.35).max(still);
    if t < sky - 0.35 {
        return still;
    }
    match low.bloom {
        Some((q, ..)) if t >= q => 0.0,
        _ if t >= low.end => 0.0,
        _ => up,
    }
}

/// The storm's dark over the stands, the ropes' shadow and the floor, and the crowd under its umbrellas.
pub(super) fn sky(s: &Scene, arr: &mut Img<f32>) {
    let Some(low) = s.tr.storms.iter().find(|q| q.t <= s.t) else {
        return;
    };
    // (a fight that ends in the middle of it is over for the weather too)
    let over = low.bloom.is_none() && s.t >= s.p.t_hs;
    let k = if over { 0.0 } else { dark(low, s.t) };
    if k > 0.0 {
        for px in arr.data.as_chunks_mut::<3>().0 {
            for c in 0..3 {
                px[c] *= lerp(1.0, DARK[c], k) as f32;
            }
        }
    }
    crowd(s, low, arr);
}

/// The ring's outline on the picture, for what must stay outside it.
fn ringside(s: &Scene) -> [P2; 4] {
    let a = 3.62;
    [[-a, a], [a, a], [a, -a], [-a, -a]].map(|q| see(s.cam, to_world(q[0], q[1], 0.0)).0)
}

/// How far a point lies outside the ring's outline (negative inside), in pixels.
fn beyond(ring: &[P2; 4], p: P2) -> f64 {
    let c = (
        ring.iter().map(|q| q.0).sum::<f64>() / 4.0,
        ring.iter().map(|q| q.1).sum::<f64>() / 4.0,
    );
    let mut far = f64::MIN;
    for i in 0..4 {
        let (a, b) = (ring[i], ring[(i + 1) % 4]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dmath::hypot(dx, dy).max(1e-9);
        let side = |q: P2| (dx * (q.1 - a.1) - dy * (q.0 - a.0)) / n;
        let sg = if side(c) > 0.0 { -1.0 } else { 1.0 };
        far = far.max(sg * side(p));
    }
    far
}

/// Everybody in the stands opens an umbrella: a wave that runs out from the flute's tap, and at the end they are
/// thrown up and gone.
fn crowd(s: &Scene, low: &Storm, arr: &mut Img<f32>) {
    let (Some((_, tap)), Some(sky)) = (low.tap, low.sky) else {
        return;
    };
    if s.t < sky - 0.02 || s.t > low.end.min(s.p.t_hs) + 3.0 {
        return;
    }
    let ring = ringside(s);
    let heart = see(s.cam, to_world(tap[0], tap[1], 0.0)).0;
    let beat = low.beat;
    // they keep them up until the sun is well out, and then shut them one after the other
    let shut = low.bloom.map_or(low.end.min(s.p.t_hs), |b| b.0 + 1.2);
    let mut sh = Sheet::new();
    let (dx, dy) = (27.0, 20.0);
    let mut i = 0usize;
    for row in 0..=(H as f64 / dy) as i64 + 1 {
        for col in -1..=(W as f64 / dx) as i64 + 1 {
            i += 1;
            let r = 10.5 + 3.0 * rnd(i, 32);
            let p = (
                (col as f64 + if row % 2 == 0 { 0.0 } else { 0.5 }) * dx + 6.0 * (rnd(i, 33) - 0.5),
                row as f64 * dy + 5.0 * (rnd(i, 34) - 0.5),
            );
            if beyond(&ring, p) < r + 5.0 || rnd(i, 35) < 0.08 {
                continue;
            }
            // (nobody in front of the HP bars and the names)
            if p.0 > 14.0 - r && p.0 < 306.0 + r && p.1 > 434.0 - r && p.1 < 504.0 + r {
                continue;
            }
            // the wave
            let far = dmath::hypot(p.0 - heart.0, (p.1 - heart.1) * 1.1);
            let t0 = sky + beat * (0.0 + 0.95 * ((far - 90.0) / 330.0).clamp(0.0, 1.0));
            let age = s.t - t0;
            if age < 0.0 {
                continue;
            }
            let gone = s.t - shut - 0.5 * beat * (far - 90.0).max(0.0) / 330.0;
            let size = if gone > 0.0 {
                1.0 - gone / 0.22
            } else if age < F {
                0.55
            } else if age < 3.0 * F {
                1.22
            } else {
                1.0
            };
            if size <= 0.15 {
                continue;
            }
            let up = if age < 0.2 {
                5.0 * dmath::sin(PI * age / 0.2)
            } else {
                0.0
            } + 22.0 * (gone / 0.22).max(0.0);
            let bob = 1.4 * dmath::sin(TAU * (s.t / (2.0 * beat) + rnd(i, 36)));
            // once we have seen them all they stand back
            let dim = lerp(1.0, 0.55, steps((age - 2.0 * beat) / 0.4));
            brolly(&mut sh, (p.0, p.1 - up - bob), r * size, rnd(i, 37) * TAU, i, dim);
        }
    }
    let ring2 = ring;
    sh.lay(arr, |x, y| beyond(&ring2, (x as f64 + 0.5, y as f64 + 0.5)) > 3.0);
}

/// A small umbrella from above: eight wedges of two colours, a scalloped rim, a dot on top.
fn brolly(sh: &mut Sheet, c: P2, r: f64, turn: f64, i: usize, dim: f64) {
    const KINDS: [[V3; 2]; 5] = [
        [[0.0, 84.0, 214.0], [214.0, 224.0, 244.0]],
        [[214.0, 224.0, 244.0], [0.0, 84.0, 214.0]],
        [[0.0, 62.0, 164.0], [70.0, 140.0, 240.0]],
        [[0.0, 84.0, 214.0], [214.0, 224.0, 244.0]],
        [[200.0, 26.0, 58.0], [214.0, 224.0, 244.0]],
    ];
    let k = KINDS[i % 5];
    let dim = dim * (0.72 + 0.2 * rnd(i, 41));
    let n = r.ceil() as i64 + 1;
    for oy in -n..=n {
        for ox in -n..=n {
            let (dx, dy) = (ox as f64, oy as f64 * 1.16);
            let d = dmath::hypot(dx, dy);
            let a = (dmath::atan2(dy, dx) - turn).rem_euclid(TAU) / (TAU / 8.0);
            let w = a.fract();
            let rim = r * (1.0 - 0.2 * 4.0 * w * (1.0 - w));
            if d > rim {
                continue;
            }
            let col = if d > rim - 1.5 {
                INK
            } else if d < 1.3 {
                LIGHT.map(|v| v * dim)
            } else {
                let lit = if dx + dy < -0.2 * r { 1.12 } else { 0.86 };
                k[a as usize % 2].map(|v| (v * dim * lit).min(255.0))
            };
            sh.set(c.0.round() as i64 + ox, c.1.round() as i64 + oy, col);
        }
    }
}

/// The rain: straight dashes, all at one slant, each with its tick on the floor. A drizzle after the flight, a
/// downpour in the storm; in its silence every drop hangs where it is.
pub(super) fn rain(s: &Scene, out: &mut Vec<Layer>) {
    let low = s.tr.storms.iter().find(|q| q.t <= s.t);
    let Some(q) = floor(s.tr, s.t) else { return };
    if q.sun.is_some() || s.t >= s.p.t_hs {
        return;
    }
    let sky = low.and_then(|l| l.sky).filter(|&v| v <= s.t);
    // while a flight is in the air there is none (it starts with the crash)
    let n = if sky.is_some() { 130 } else { 22 };
    let hush = low.and_then(|l| storm::hush(l).filter(|&h| h <= s.t));
    let clock = hush.unwrap_or(s.t);
    let mut sh = Sheet::new();
    let mut ticks = Sheet::new();
    let ring = ringside(s);
    for i in 0..n {
        let life = 0.34 + 0.1 * rnd(i, 51);
        let x = clock / life + rnd(i, 52);
        let (turn, u) = (x.floor() as usize, x.fract());
        let seed = i * 7919 + turn;
        let land = (rnd(seed, 53) * W as f64, 120.0 + rnd(seed, 54) * 330.0);
        let inside = beyond(&ring, land) < -14.0;
        if sky.is_none() && !inside {
            continue;
        }
        let fall = 170.0;
        let v = (u / 0.82).min(1.0);
        if v < 1.0 {
            let y = land.1 - fall * (1.0 - v);
            let x = land.0 + 0.16 * fall * (1.0 - v);
            sh.seg((x + 1.6, y - 10.0), (x, y), 1.0, [236.0, 244.0, 255.0]);
        } else if inside {
            let w = (u - 0.82) / 0.18;
            let r = 2.0 + 4.0 * w;
            for (ox, oy) in [(-r, 0.0), (r, 0.0), (-r * 0.6, -r * 0.6), (r * 0.6, -r * 0.6)] {
                ticks.dot((land.0 + ox, land.1 + oy), 1, LIGHT);
            }
        }
    }
    out.push(Layer::new(s.back() + 6.0, ticks));
    let mut front = Layer::new(s.front() - 0.05, sh);
    front.solid = if sky.is_some() { 1.0 } else { 0.85 };
    out.push(front);
}

/// The sun comes through: a beam in three flat steps down to where the flute stands, and the pool of light round it;
/// all of it behind the balls.
pub(super) fn sun(s: &Scene, arr: &mut Img<f32>) {
    let Some(low) = s.tr.storms.iter().find(|q| q.t <= s.t) else {
        return;
    };
    let Some((t1, ..)) = low.bloom else { return };
    // (the flower first)
    let age = s.t - t1 - 0.5;
    let life = 3.4;
    if !(0.0..life).contains(&age) || !s.me.vis {
        return;
    }
    let c = see(s.cam, to_world(s.me.p[0], s.me.p[1], 0.0)).0;
    // it opens in three frames, and closes in as many
    let wide = 40.0 * steps(age / (3.0 * F)) * (1.0 - steps((age - life + 4.0 * F) / (4.0 * F)));
    if wide < 2.0 {
        return;
    }
    let deep = 0.68 * wide;
    let top = (c.0 - 84.0, -10.0);
    for y in 0..((c.1 + deep).ceil() as i64).min(H as i64) {
        let v = ((y as f64 - top.1) / (c.1 - top.1)).min(1.0);
        let mid = lerp(top.0, c.0, v);
        // the beam, and under it the near half of the pool
        let half = if y as f64 <= c.1 {
            wide * (0.3 + 0.7 * v)
        } else {
            let e = (y as f64 - c.1) / deep;
            wide * (1.0 - e * e).max(0.0).sqrt()
        };
        for x in ((mid - half).ceil() as i64).max(0)..=((mid + half).floor() as i64).min(W as i64 - 1) {
            let e = ((x as f64 - mid) / half).abs();
            let k = if e > 0.78 {
                0.16
            } else if e > 0.5 {
                0.3
            } else {
                0.42
            };
            let px = arr.px_mut(x as usize, y as usize);
            for j in 0..3 {
                px[j] = lerp(f64::from(px[j]), SUN[j], k) as f32;
            }
        }
    }
}
