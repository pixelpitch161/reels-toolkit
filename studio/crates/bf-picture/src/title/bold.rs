//! The bold VS card (2026-12-03): the card of a fight with the bold effects (`picture.effects = "bold"`). It is not
//! in the Python kit; it is judged by eye, not ported. The design is `docs/studio/2026-12-03-vs-card-2-design.md`.
//!
//! It is the classic card with the same layout, words and beat order, and on top of it:
//!
//! - each ball flies in and bounces to a stop as its fighter's name slams, and a shockwave runs through its panel;
//! - the panels are alive: the pattern drifts along the divider and catches a sweep of light (no white flashes:
//!   Aedan had them taken out, 2026-12-03);
//! - the crack throws gold sparks along its length, and `VS` lands;
//! - the camera jolts in on every slam and stays a step closer each time;
//! - on beat 4 the balls lunge at each other, and where the classic doors would start to slide the card shatters
//!   like glass; the balls are not part of the glass: they fall into the ring and land on the fighters' spots at
//!   the start of bar 1, where the ring's own fighters take over ([`TitleCard::hides_fighters`]);
//! - over the last `T_CLOSE` seconds the shards fly back together (panels only, no balls), then the left name
//!   falls in as a ghost exactly as on the classic card, so frame 0's slam is still the loop's reset.
//!
//! A card is bold only after [`TitleCard::into_bold`]; without it nothing here runs and the classic card is the
//! port it was, byte for byte. Everything is a function of the time and of the seed: a frame may be drawn from
//! any thread, any number of times.
//!
//! # The pixel look
//!
//! Every move is a whole-pixel shift or a nearest-neighbour sample, every light a flat add, every edge hard: the
//! card is pixel art and stays it. That is why the camera steps closer on the slams and does not creep between
//! them (a slow zoom of pixel art shimmers), and why the picture is never turned.

use bf_core::dmath;
use bf_core::grid::Grid;
use bf_core::py::{py_max, py_min};

use super::layout::{self, OPEN_PX};
use super::{GOLD, INK, TitleCard, ease_out, fx, lay_over, over, panels};
use crate::config::{H, W};
use crate::img::{Img, Rgb8, RgbF};
use crate::np;
use crate::ui::{DrawLog, round_i32};

/// How long the shatter lasts, in seconds: the last shard is gone before it is over.
pub const SHATTER_S: f64 = 0.5;
/// How long before the end of the video the shards have flown back together, in seconds: from here the card is
/// whole and the left name's ghost falls in.
const WHOLE_S: f64 = 0.10;
/// The frame's centre, the fixed point of the camera's jolt and of the shatter.
const CENTRE: (f64, f64) = (180.0, 320.0);
/// How far the arena is dimmed under the card (the classic card's 55 %).
const DIM: f64 = 0.55;

/// Where a fighter's ball lands in the ring: its centre on the frame and its radius, in pixels, at the start of
/// bar 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landing {
    pub at: (f64, f64),
    pub r: f64,
}

/// One piece of the broken card: a triangle of the picture, and how it flies.
#[derive(Clone, Debug, PartialEq)]
pub struct Shard {
    pub tri: [(f64, f64); 3],
    /// The triangle's centroid, which the piece turns about.
    pub c: (f64, f64),
    /// How far it has turned when it is gone, in radians.
    pub rot: f64,
    /// Its speed, as a factor.
    pub sp: f64,
    /// How late it leaves: its distance from the frame's centre over 800.
    pub delay: f64,
}

/// What a bold card holds besides the classic card's parts.
#[derive(Clone, Debug)]
pub struct Bold {
    seed: u64,
    landing: Option<[Landing; 2]>,
    shards: Vec<Shard>,
    /// The card on the last frame before it breaks (without the balls when they fall into the ring).
    frozen: Rgb8,
    /// The card the shards fly back to at the end: the two panels, nothing on them.
    bare: Rgb8,
}

impl Bold {
    /// Where the balls land, if they fall into the ring.
    pub fn landing(&self) -> Option<[Landing; 2]> {
        self.landing
    }

    /// The pieces the card breaks into.
    pub fn shards(&self) -> &[Shard] {
        &self.shards
    }
}

// ---------------------------------------------------------------- small helpers
/// A number in `[0, 1)` from the seed and a counter (splitmix64): the card's own dice, the same on every machine.
fn dice(seed: u64, i: u64) -> f64 {
    let mut z = seed
        .wrapping_add(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(i.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

fn unit(x: f64) -> f64 {
    py_min(1.0, py_max(0.0, x))
}

fn ease_in_out(x: f64) -> f64 {
    let x = unit(x);
    if x < 0.5 {
        2.0 * x * x
    } else {
        1.0 - (-2.0 * x + 2.0) * (-2.0 * x + 2.0) / 2.0
    }
}

fn lerp(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}

/// `i` folded back into `0..n` as a mirror does it.
fn mirror(i: i32, n: i32) -> usize {
    let mut i = i;
    loop {
        if i < 0 {
            i = -i - 1;
        } else if i >= n {
            i = 2 * n - i - 1;
        } else {
            return i as usize;
        }
    }
}

/// The frame as floats, dimmed to `k`.
fn dimmed(img: &Rgb8, k: f64) -> RgbF {
    Img::from_vec(W, H, 3, img.data.iter().map(|&v| f64::from(v) * k).collect())
}

fn write(img: &mut Rgb8, out: &RgbF) {
    for (p, &v) in img.data.iter_mut().zip(&out.data) {
        *p = np::clip_u8(v);
    }
}

fn bytes(out: &RgbF) -> Rgb8 {
    Img::from_vec(W, H, 3, out.data.iter().map(|&v| np::clip_u8(v)).collect())
}

fn blend(out: &mut RgbF, x: i32, y: i32, col: [f64; 3], a: f64) {
    if (0..out.w as i32).contains(&x) && (0..out.h as i32).contains(&y) {
        for (p, c) in out.px_mut(x as usize, y as usize).iter_mut().zip(col) {
            *p = over(*p, c, a);
        }
    }
}

// ---------------------------------------------------------------- the timeline
/// How far the shards have still to fly back at `t`, over the last `T_CLOSE` seconds: 1 when the closing starts,
/// 0 from [`WHOLE_S`] before the end, where the card is whole.
fn back(g: &Grid, t: f64) -> f64 {
    1.0 - ease_out((t - (g.dur - g.t_close)) / (g.t_close - WHOLE_S))
}

/// The bold card's answer to the classic `door_offset`: 0 while the card covers the frame (until it shatters at
/// `T_DOORS[0]`, and again once it is whole at the end), [`OPEN_PX`] while there is no card, in between while
/// the shards fly. The renderer hides the HUD exactly while this is 0.
pub fn door_offset(g: &Grid, t: f64) -> f64 {
    if t >= g.dur - g.t_close {
        return OPEN_PX * unit(back(g, t));
    }
    if t < g.t_doors.0 {
        return 0.0;
    }
    OPEN_PX * unit((t - g.t_doors.0) / SHATTER_S)
}

/// The bold card's cover frame: the last frame before beat 4, where both names, `VS` and both balls are up and
/// nothing lunges yet.
pub fn cover_frame(g: &Grid) -> usize {
    (np::f64_to_i64((3.0 * g.beat * f64::from(g.fps)).ceil()).max(1) as usize) - 1
}

/// The camera's zoom at `t`: a jolt on each slam that settles one step closer, 1 at the end of the video.
fn zoom_at(g: &Grid, t: f64) -> f64 {
    if t >= g.dur - 2.0 {
        return 1.0;
    }
    // from the frame after a slam, as the classic card's shake: the slam frame itself is still, so that the
    // video's last frame (the whole card, the left name's ghost) flows into frame 0
    let t = t - 1.0 / f64::from(g.fps);
    let (mut level, mut jolt) = (0.0, 0.0);
    for (j, (a, l)) in [(0.08, 0.012), (0.12, 0.024), (0.08, 0.035)].into_iter().enumerate() {
        if t >= g.title[j] {
            level = l;
            jolt += a * dmath::exp(-(t - g.title[j]) / 0.09);
        }
    }
    1.0 + level + jolt
}

// ---------------------------------------------------------------- the shards
/// The pieces the card breaks into: a 4 x 7 grid of cells with its inner corners moved by up to 26 px, two
/// triangles a cell, 56 in all, the same for the same seed.
pub fn shards(seed: u64) -> Vec<Shard> {
    const COLS: usize = 4;
    const ROWS: usize = 7;
    let mut n = 0u64;
    let mut next = || {
        n += 1;
        dice(seed, n)
    };
    let mut grid = Vec::with_capacity((COLS + 1) * (ROWS + 1));
    for j in 0..=ROWS {
        for i in 0..=COLS {
            let jx = if i > 0 && i < COLS { (next() - 0.5) * 52.0 } else { 0.0 };
            let jy = if j > 0 && j < ROWS { (next() - 0.5) * 52.0 } else { 0.0 };
            grid.push(((i * W / COLS) as f64 + jx, (j * H) as f64 / ROWS as f64 + jy));
        }
    }
    let at = |i: usize, j: usize| grid[j * (COLS + 1) + i];
    let mut out = Vec::with_capacity(COLS * ROWS * 2);
    for j in 0..ROWS {
        for i in 0..COLS {
            let (a, b, d, e) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
            let two = if (i + j) % 2 == 1 {
                [[a, b, d], [b, e, d]]
            } else {
                [[a, b, e], [a, e, d]]
            };
            for tri in two {
                let c = (
                    (tri[0].0 + tri[1].0 + tri[2].0) / 3.0,
                    (tri[0].1 + tri[1].1 + tri[2].1) / 3.0,
                );
                out.push(Shard {
                    tri,
                    c,
                    rot: (next() - 0.5) * 5.0,
                    sp: 0.7 + 0.7 * next(),
                    delay: dmath::hypot(c.0 - CENTRE.0, c.1 - CENTRE.1) / 800.0,
                });
            }
        }
    }
    out
}

/// The picture `pic` in pieces over `out`. `v` says how far each shard has flown: at 0 or below it lies in its
/// place (all of them at 0 are `pic`, every pixel), at 1 it is gone. On the way it flies out from the frame's
/// centre, falls by `grav`, turns, shrinks and fades, with a white edge.
pub fn shatter(out: &mut RgbF, pic: &Rgb8, shards: &[Shard], v: impl Fn(&Shard) -> f64, grav: f64) {
    for s in shards {
        let q = v(s);
        if q >= 1.0 {
            continue;
        }
        let u = py_max(0.0, q);
        let a = 1.0 - u * u * u;
        let d = (
            (s.c.0 - CENTRE.0) * 1.6 * u * s.sp,
            (s.c.1 - CENTRE.1) * 1.6 * u * s.sp + grav * u * u,
        );
        let (sin, cos) = (dmath::sin(s.rot * u), dmath::cos(s.rot * u));
        let sc = 1.0 - 0.3 * u;
        // the white edge comes up as the piece leaves its place (and is gone as it comes back to it)
        let lit = 0.8 * py_min(1.0, u * 6.0);
        // where the piece's corners are now: its box on the frame
        let now = s.tri.map(|p| {
            let (x, y) = ((p.0 - s.c.0) * sc, (p.1 - s.c.1) * sc);
            (s.c.0 + d.0 + x * cos - y * sin, s.c.1 + d.1 + x * sin + y * cos)
        });
        let x0 = (now.iter().map(|p| p.0).fold(f64::INFINITY, f64::min).floor() as i32).max(0);
        let x1 = (now.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max).ceil() as i32).min(W as i32);
        let y0 = (now.iter().map(|p| p.1).fold(f64::INFINITY, f64::min).floor() as i32).max(0);
        let y1 = (now.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max).ceil() as i32).min(H as i32);
        // the triangle's edges in the picture, turned so that inside is positive
        let t = s.tri;
        let area = (t[1].0 - t[0].0) * (t[2].1 - t[0].1) - (t[1].1 - t[0].1) * (t[2].0 - t[0].0);
        let flip = if area < 0.0 { -1.0 } else { 1.0 };
        let edges = [0, 1, 2].map(|i| {
            let (p, q) = (t[i], t[(i + 1) % 3]);
            (p, (q.0 - p.0, q.1 - p.1), dmath::hypot(q.0 - p.0, q.1 - p.1))
        });
        for y in y0..y1 {
            for x in x0..x1 {
                // back to the picture: undo the flight, the turn and the shrink
                let (px, py) = (f64::from(x) + 0.5 - s.c.0 - d.0, f64::from(y) + 0.5 - s.c.1 - d.1);
                let src = (s.c.0 + (px * cos + py * sin) / sc, s.c.1 + (-px * sin + py * cos) / sc);
                let mut near = f64::INFINITY;
                let mut inside = true;
                for (p, e, len) in edges {
                    let side = ((src.1 - p.1) * e.0 - (src.0 - p.0) * e.1) * flip;
                    if side < -1e-9 {
                        inside = false;
                        break;
                    }
                    near = py_min(near, side / py_max(len, 1e-9));
                }
                if !inside {
                    continue;
                }
                let sxy = (
                    (src.0.floor() as i32).clamp(0, W as i32 - 1) as usize,
                    (src.1.floor() as i32).clamp(0, H as i32 - 1) as usize,
                );
                let from = pic.px(sxy.0, sxy.1);
                let edge = u > 0.0 && near < 1.2;
                for (p, &c) in out.px_mut(x as usize, y as usize).iter_mut().zip(from) {
                    let c = if edge {
                        over(f64::from(c), 255.0, lit)
                    } else {
                        f64::from(c)
                    };
                    *p = over(*p, c, a);
                }
            }
        }
    }
}

// ---------------------------------------------------------------- sparks, rings, the camera
/// `n` sparks thrown from `p0`, `u` seconds ago: small squares that fly out, fall and fade over `life`.
#[allow(clippy::too_many_arguments)] // a burst's numbers, each its own
pub(crate) fn burst(
    out: &mut RgbF,
    seed: u64,
    u: f64,
    p0: (f64, f64),
    n: u64,
    speed: f64,
    grav: f64,
    life: f64,
    col: [f64; 3],
) {
    if !(0.0..life).contains(&u) {
        return;
    }
    for i in 0..n {
        let a = dice(seed, i * 3) * 2.0 * dmath::PI;
        let v = speed * (0.4 + 0.8 * dice(seed, i * 3 + 1));
        let (x, y) = (
            p0.0 + dmath::cos(a) * v * u,
            p0.1 + dmath::sin(a) * v * u + grav * u * u,
        );
        let size = if dice(seed, i * 3 + 2) > 0.6 { 2 } else { 1 };
        let c = if i % 3 == 0 { [255.0; 3] } else { col };
        let (x, y) = (x.floor() as i32, y.floor() as i32);
        for dy in 0..size {
            for dx in 0..size {
                blend(out, x + dx, y + dy, c, 1.0 - u / life);
            }
        }
    }
}

/// The picture zoomed by `z` about the frame's centre, each pixel taken whole from its nearest source.
fn zoom(out: &mut RgbF, z: f64) {
    if z <= 1.0005 {
        return;
    }
    let src = out.clone();
    for y in 0..H {
        let sy = (CENTRE.1 + (y as f64 + 0.5 - CENTRE.1) / z).floor() as usize;
        for x in 0..W {
            let sx = (CENTRE.0 + (x as f64 + 0.5 - CENTRE.0) / z).floor() as usize;
            out.px_mut(x, y).copy_from_slice(src.px(sx.min(W - 1), sy.min(H - 1)));
        }
    }
}

/// A square RGBA sprite resized to `n` pixels a side, each pixel taken whole from its nearest source.
fn resized(spr: &Img<u8>, n: usize) -> Img<u8> {
    let mut out: Img<u8> = Img::new(n, n, 4);
    for y in 0..n {
        let sy = ((y as f64 + 0.5) * spr.h as f64 / n as f64).floor() as usize;
        for x in 0..n {
            let sx = ((x as f64 + 0.5) * spr.w as f64 / n as f64).floor() as usize;
            out.px_mut(x, y)
                .copy_from_slice(spr.px(sx.min(spr.w - 1), sy.min(spr.h - 1)));
        }
    }
    out
}

// ---------------------------------------------------------------- the card
impl TitleCard {
    /// This card as the bold card. `seed` is the fight file's `picture.shard_seed`; `landing` is where the two
    /// balls land in the ring at the start of bar 1 (the left fighter's first), or `None` for a card without a
    /// ring under it (a preview): its balls then break with the glass.
    #[must_use]
    pub fn into_bold(mut self, seed: u64, landing: Option<[Landing; 2]>) -> TitleCard {
        self.bold = None;
        let g = &self.grid;
        let ink: RgbF = Img::filled(W, H, &INK);
        let mut log = DrawLog::new();
        let before = g.t_doors.0 - 1.0 / f64::from(g.fps);
        let frozen = bytes(&self.bold_picture(seed, ink.clone(), before, landing.is_none(), &mut log));
        let bare = bytes(&self.bold_picture(seed, ink, g.dur - g.t_close, false, &mut log));
        self.bold = Some(Box::new(Bold {
            seed,
            landing,
            shards: shards(seed),
            frozen,
            bare,
        }));
        self
    }

    /// Whether this is the bold card.
    pub fn is_bold(&self) -> bool {
        self.bold.is_some()
    }

    /// The bold card's parts, if this is one.
    pub fn bold(&self) -> Option<&Bold> {
        self.bold.as_deref()
    }

    /// Whether the ring must not draw its own fighters at `t`: on a bold card whose balls fall into the ring,
    /// until they land at the start of bar 1. Before that the card's own balls are the fighters.
    pub fn hides_fighters(&self, t: f64) -> bool {
        if let Some(w) = &self.walk {
            return w.hides_fighters(t);
        }
        if let Some(b) = &self.burst {
            return b.hides_fighters(t);
        }
        self.bold.as_ref().is_some_and(|b| b.landing.is_some()) && t < self.grid.bar
    }

    /// The bold card over the finished frame, in place: see the module.
    pub(super) fn draw_bold(&self, b: &Bold, img: &mut Rgb8, log: &mut DrawLog, t: f64) {
        let g = &self.grid;
        let t0 = g.t_doors.0;
        if t >= g.dur - g.t_close {
            // the end of the video: the shards fly back together, then the whole card with the ghost name
            let k = back(g, t);
            if k <= 0.0 {
                let out = self.bold_picture(b.seed, dimmed(img, DIM), t, false, log);
                write(img, &out);
                return;
            }
            let mut out = dimmed(img, lerp(DIM, 1.0, unit(k)));
            shatter(&mut out, &b.bare, &b.shards, |s| k * (0.6 + s.delay), 0.0);
            write(img, &out);
            return;
        }
        if t < t0 {
            let out = self.bold_picture(b.seed, dimmed(img, DIM), t, true, log);
            write(img, &out);
            return;
        }
        let u = t - t0;
        let falling = b.landing.is_some() && t < g.bar + 0.30;
        if u >= SHATTER_S && !falling {
            return;
        }
        let mut out = dimmed(img, lerp(DIM, 1.0, unit(u / 0.30)));
        if u < SHATTER_S {
            shatter(&mut out, &b.frozen, &b.shards, |s| (u - 0.12 * s.delay) / 0.40, 520.0);
        }
        if let Some(landing) = b.landing {
            self.falling_balls(&mut out, &landing, t);
        }
        write(img, &out);
    }

    /// The whole bold card at `t` over `base`: both doors in their place (they never slide), the slam effects,
    /// the sparks and the camera's jolt. `balls` leaves the balls out when false.
    fn bold_picture(&self, seed: u64, base: RgbF, t: f64, balls: bool, log: &mut DrawLog) -> RgbF {
        let g = &self.grid;
        let mut out = base;
        let (sx, sy) = self.shake(t);
        for side in 0..2 {
            let (layer, alpha) = self.bold_door(side, t, balls, log);
            lay_over(&mut out, &layer, &alpha, round_i32(sx), round_i32(sy));
        }
        if t < g.dur - 1.0 {
            self.slam_effects(&mut out, t, sx, sy);
            // the crack spits gold along its length, from the middle outwards
            let (da, db) = (layout::DA, layout::DB);
            for i in 0..5u64 {
                for sgn in [1.0, -1.0] {
                    if i == 0 && sgn < 0.0 {
                        continue;
                    }
                    let k = 0.5 + sgn * 0.1 * i as f64;
                    let p0 = (lerp(da[0], db[0], k) + sx, lerp(da[1], db[1], k) + sy);
                    let u = t - g.title[1] - 0.025 * i as f64;
                    let id = seed ^ (0xC0A1 + i * 2 + u64::from(sgn < 0.0));
                    burst(&mut out, id, u, p0, 7, 120.0, 240.0, 0.40, GOLD);
                }
            }
            // (the opening's hooks) the two blocks: part of the card until it breaks
            if let Some(fx) = &self.opening
                && t < g.t_doors.0
            {
                let name = &self.layout.words[0];
                let bottom = (name.cy + f64::from(name.effect_h()) / 2.0) as i32 + layout::outline(name.scale);
                crate::bold::opening::card_extras(&mut out, fx, g, t, seed, bottom);
            }
            if balls {
                for side in 0..2 {
                    // dust kicked up where the ball lands on its spot
                    let b = self.layout.balls[side];
                    let u = t - g.title[side * 2] - 0.18;
                    let id = seed ^ (0xBA11 + side as u64);
                    burst(
                        &mut out,
                        id,
                        u,
                        (b.cx, b.cy + b.r),
                        10,
                        140.0,
                        240.0,
                        0.35,
                        self.colors[side],
                    );
                }
                for st in &self.stickers {
                    if let Some((cx, cy, _)) = self.bold_ball(st.ball, t) {
                        self.stick(&mut out, None, st, t, (cx + sx, cy + sy), 1.0);
                    }
                }
            }
        }
        zoom(&mut out, zoom_at(g, t));
        out
    }

    /// What lies on a ball ([`super::Sticker`]) at `t`, its middle at `at`, `k` times its size. `alpha`: how much of each pixel
    /// is covered, if that is wanted.
    fn stick(
        &self,
        out: &mut RgbF,
        mut alpha: Option<&mut Img<f64>>,
        st: &super::Sticker,
        t: f64,
        at: (f64, f64),
        k: f64,
    ) {
        let g = &self.grid;
        let u = t - py_max(g.title[0], g.title[2]) - st.from;
        if u < 0.0 || st.pics.is_empty() || k <= 0.0 {
            return;
        }
        let pic = &st.pics[((u * st.fps) as usize).min(st.pics.len() - 1)];
        let (hw, hh) = (pic.w as f64 / 2.0, pic.h as f64 / 2.0);
        let (x0, y0) = (round_i32(at.0 - hw * k), round_i32(at.1 - hh * k));
        let (x1, y1) = (round_i32(at.0 + hw * k), round_i32(at.1 + hh * k));
        for y in y0..y1 {
            for x in x0..x1 {
                let (u, v) = ((f64::from(x - x0) + 0.5) / k, (f64::from(y - y0) + 0.5) / k);
                let p = pic.px((u as usize).min(pic.w - 1), (v as usize).min(pic.h - 1));
                if p[3] > 0 {
                    let col = [p[0], p[1], p[2]].map(f64::from);
                    let a = f64::from(p[3]) / 255.0;
                    blend(out, x, y, col, a);
                    let on = (0..out.w as i32).contains(&x) && (0..out.h as i32).contains(&y);
                    if let Some(m) = alpha.as_deref_mut().filter(|_| on) {
                        let v = &mut m.px_mut(x as usize, y as usize)[0];
                        *v = py_max(*v, a);
                    }
                }
            }
        }
    }

    /// One door of the bold card at `t`: the live panel, the ball where its flight has taken it, the tag, the
    /// words and the crack, and the door's opacity.
    fn bold_door(&self, side: usize, t: f64, balls: bool, log: &mut DrawLog) -> (RgbF, Img<f64>) {
        let g = &self.grid;
        let closing = t >= g.dur - g.t_close;
        let mut layer = self.live_panel(side, if closing { 0.0 } else { t }, !closing);
        let mut alpha = self.alpha[side].clone();
        // the looks' things across the divider, on this door's half, under the ball and the words
        for (_, (dl, da)) in &self.deco {
            for y in 0..H {
                for x in 0..W {
                    let a = da.px(x, y)[0];
                    if a > 0.0 && alpha.px(x, y)[0] > 0.0 {
                        let src = dl.px(x, y);
                        for (d, &s) in layer.px_mut(x, y).iter_mut().zip(src) {
                            *d = super::over(*d, s, a);
                        }
                    }
                }
            }
        }
        if balls
            && !closing
            && let Some((cx, cy, r)) = self.bold_ball(side, t)
        {
            // the ball flares as its fighter's name slams in, as on the classic card
            let ts = g.title[side * 2];
            let flare = py_min(1.0, (t - ts) / 0.06) * dmath::exp(-py_max(0.0, t - ts - 0.06) / 0.2);
            let glow = 0.25 + 0.5 * flare;
            let (glass, col) = (self.glass[side], self.colors[side]);
            self.wear(side, 0, t, &mut layer, &mut alpha, (cx, cy, r));
            panels::draw_big_ball(&mut layer, &mut alpha, &self.sprites[side], glass, cx, cy, r, glow, col);
            self.wear(side, 1, t, &mut layer, &mut alpha, (cx, cy, r));
        }
        if side == 0 {
            self.tag(&mut layer, &mut alpha);
        }
        // (the opening's hooks) the requester's bubble, under the names and VS: VS lands on it and covers it
        if let Some(fx) = &self.opening
            && !closing
            && t < g.t_doors.0
        {
            crate::bold::opening::card_bubble(&mut layer, fx, g, t);
        }
        self.words_on(side, t, 0.0, &mut layer, &mut alpha, log);
        if t < g.dur - 1.0 {
            fx::draw_crack(&mut layer, &mut alpha, g, t, &self.crack);
        }
        (layer, alpha)
    }

    /// The panel of `side` at `t`: its pattern drifted along the divider (the left panel one way, the right
    /// the other, mirrored at the frame's edges), with the divider's bright edge left where it is; and, when
    /// `lit`, the shockwave of its fighter's name and the sweep of light.
    fn live_panel(&self, side: usize, t: f64, lit: bool) -> RgbF {
        let g = &self.grid;
        let panel = &self.panels[side];
        // a moving panel plays its pictures at 15 a second, round and round
        let frames = &self.panel_frames[side];
        let moving = (!frames.is_empty()).then(|| &frames[((t.max(0.0) * 15.0) as usize) % frames.len()]);
        let dd = layout::dd();
        let sgn = if side == 0 { 1.0 } else { -1.0 };
        let drift = if self.stays[side] {
            0.0
        } else {
            (t - g.bar / 2.0) * 36.0 * sgn
        };
        let (ox, oy) = (round_i32(dd[0] * drift), round_i32(dd[1] * drift));
        let side_of = layout::side();
        let ts = g.title[side * 2];
        let word = &self.layout.words[side * 2];
        // the shockwave: up to three rings from the name
        let rings: Vec<(f64, f64, f64)> = (0..3)
            .filter_map(|i| {
                let k = (t - ts - 0.07 * f64::from(i)) / 0.60;
                (lit && k > 0.0 && k < 1.0).then(|| (20.0 + 380.0 * ease_out(k), 10.0 - 5.0 * k, 0.25 * (1.0 - k)))
            })
            .collect();
        let sweep = (t * 380.0 + side as f64 * 340.0) % 1040.0 - 260.0;
        let mut out: RgbF = Img::new(W, H, 3);
        for y in 0..H {
            for x in 0..W {
                let px = out.px_mut(x, y);
                if side_of.px(x, y)[0].abs() < 2.2 {
                    px.copy_from_slice(panel.px(x, y));
                    continue;
                }
                let (sx, sy) = (mirror(x as i32 - ox, W as i32), mirror(y as i32 - oy, H as i32));
                match moving {
                    Some(fr) => {
                        for (d, &v) in px.iter_mut().zip(fr.px(sx, sy)) {
                            *d = f64::from(v);
                        }
                    }
                    None => px.copy_from_slice(panel.px(sx, sy)),
                }
                let mut lift = 0.0;
                if lit {
                    let band = x as f64 + 0.577 * y as f64 - sweep;
                    if (0.0..68.0).contains(&band) {
                        lift += 0.10;
                    } else if (-108.0..-92.0).contains(&band) {
                        lift += 0.07;
                    }
                    if !rings.is_empty() {
                        let d = dmath::hypot(x as f64 + 0.5 - word.cx, y as f64 + 0.5 - word.cy);
                        for &(r, w, a) in &rings {
                            if (d - r).abs() < w / 2.0 {
                                lift += a;
                            }
                        }
                    }
                }
                if lift > 0.0 {
                    for v in px {
                        *v += 255.0 * lift;
                    }
                }
            }
        }
        out
    }

    /// Where the ball of `side` is at `t` and how big: nothing before its fighter's name slams; then it flies
    /// in from off the frame in 0.18 s and bounces to a stop on its spot, bobs and swells as the classic ball
    /// does, and from beat 4 lunges at the other ball.
    fn bold_ball(&self, side: usize, t: f64) -> Option<(f64, f64, f64)> {
        let g = &self.grid;
        let b = self.layout.balls[side];
        let ts = g.title[side * 2];
        if t < ts {
            return None;
        }
        let from = if side == 0 {
            (b.cx - 164.0, b.cy - 332.0)
        } else {
            (W as f64 + 80.0, b.cy - 88.0)
        };
        let u = (t - ts) / 0.18;
        let (mut cx, mut cy) = if u < 1.0 {
            (lerp(from.0, b.cx, u * u), lerp(from.1, b.cy, u * u))
        } else {
            let v = t - ts - 0.18;
            let bounce = dmath::sin(15.0 * v).abs() * 18.0 * dmath::exp(-v / 0.14);
            // the classic bob, coming in once the ball has come to rest
            let bob = 3.0 * dmath::sin(2.0 * dmath::PI * t / g.bar + side as f64 * dmath::PI) * unit(v / 0.4);
            (b.cx, b.cy - bounce + bob)
        };
        let t4 = 3.0 * g.beat;
        if t >= t4 {
            let o = self.layout.balls[1 - side];
            let len = py_max(1.0, dmath::hypot(o.cx - b.cx, o.cy - b.cy));
            let l = 26.0 * dmath::sin(dmath::PI * py_min(1.0, (t - t4) / 0.26));
            cx += (o.cx - b.cx) / len * l;
            cy += (o.cy - b.cy) / len * l;
        }
        Some((cx, cy, b.r * (1.0 + 0.03 * g.beat_pulse(t, 0.15, 0.12))))
    }

    /// The ball of `side` on its way from the breaking card to its landing `to`, at `t` between the shatter and
    /// the start of bar 1: its centre and its radius. It leaves from where the card's ball was when the card
    /// broke, in a thrown arc, and shrinks to the ring's size; at the start of bar 1 it is the landing exactly.
    fn falling_ball(&self, side: usize, to: Landing, t: f64) -> Option<(f64, f64, f64)> {
        let g = &self.grid;
        let t0 = g.t_doors.0;
        // where the card's ball was on the last picture before the break, through the camera's zoom
        let z = zoom_at(g, t0);
        let (x0, y0, r0) = self.bold_ball(side, t0)?;
        let (x0, y0, r0) = (CENTRE.0 + (x0 - CENTRE.0) * z, CENTRE.1 + (y0 - CENTRE.1) * z, r0 * z);
        // thrown, not carried: it rises a little, then drops ever faster and hits the floor at speed
        let k = unit((t - t0) / py_max(1e-6, g.bar - t0));
        Some((
            lerp(x0, to.at.0, k),
            lerp(y0, to.at.1, k) - 240.0 * k * (1.0 - k),
            lerp(r0, to.r, ease_in_out(k)),
        ))
    }

    /// The two balls on their way from the breaking card into the ring, and the dust where they have landed.
    fn falling_balls(&self, out: &mut RgbF, landing: &[Landing; 2], t: f64) {
        let g = &self.grid;
        for (side, &to) in landing.iter().enumerate() {
            if t >= g.bar {
                // landed: the ring's own fighter is there now; a ring of dust spreads on the floor around it
                let k = (t - g.bar) / 0.30;
                if k < 1.0 {
                    let rx = to.r * lerp(0.6, 2.4, ease_out(k));
                    let (cx, cy) = (to.at.0, to.at.1 + to.r * 0.9);
                    let steps = (rx * 8.0).ceil().max(16.0) as usize;
                    for i in 0..steps {
                        let a = 2.0 * dmath::PI * i as f64 / steps as f64;
                        for thick in [0.0, 1.0] {
                            let (x, y) = (
                                cx + (rx - thick) * dmath::cos(a),
                                cy + (rx - thick) * 0.4 * dmath::sin(a),
                            );
                            // behind the ball the floor is hidden
                            if dmath::hypot(x - to.at.0, y - to.at.1) > to.r + 1.0 {
                                blend(out, x.floor() as i32, y.floor() as i32, [255.0; 3], 0.9 * (1.0 - k));
                            }
                        }
                    }
                }
                continue;
            }
            let Some((cx, cy, r)) = self.falling_ball(side, to, t) else {
                continue;
            };
            // (what a look has only on for the card shrinks away as that breaks)
            let on = 1.0 - (t - g.t_doors.0) / 0.12;
            self.lay_ball(out, side, t, (cx, cy, r), None, on);
        }
    }

    /// Draws the ball of `side`, with all it wears, round `(cx, cy)` with the radius `r`, with `turned` in it instead of its
    /// close-up if there is one. `on`: how much is left of what a look has only on for the card ([`Look::title_bare_fall`]).
    /// Gives how much of each pixel it covers.
    #[allow(clippy::too_many_arguments)]
    fn lay_ball(
        &self,
        out: &mut RgbF,
        side: usize,
        t: f64,
        (cx, cy, r): (f64, f64, f64),
        turned: Option<&Img<u8>>,
        on: f64,
    ) -> Img<f64> {
        let on = if self.bare_fall[side] { on.min(1.0) } else { 1.0 };
        let small = turned.cloned().unwrap_or_else(|| {
            let spr = &self.sprites[side];
            resized(
                spr,
                ((spr.w as f64 * r / self.layout.balls[side].r).round() as usize).max(1),
            )
        });
        let mut alpha: Img<f64> = Img::new(out.w, out.h, 1);
        if on > 0.0 {
            self.wear(side, 0, t, out, &mut alpha, (cx, cy, r * on));
        }
        panels::draw_big_ball(
            out,
            &mut alpha,
            &small,
            self.glass[side],
            cx,
            cy,
            r,
            0.25,
            self.colors[side],
        );
        if on > 0.0 {
            self.wear(side, 1, t, out, &mut alpha, (cx, cy, r * on));
        }
        let stuck =
            (self.stickers.iter().zip(&self.gone)).filter(|(st, gone)| st.ball == side && (on >= 1.0 || !**gone));
        for (st, _) in stuck {
            self.stick(out, Some(&mut alpha), st, t, (cx, cy), r / self.layout.balls[side].r);
        }
        alpha
    }

    /// The ball of `side` on its own, `r` pixels in radius, in the middle of a clear picture: for the Main Event, whose
    /// fighters roll out of their entrances. `turned`: the instrument as it is seen now, instead of the close-up;
    /// `on` as in [`TitleCard::lay_ball`].
    pub(crate) fn ball_picture(&self, side: usize, t: f64, r: f64, turned: Option<&Img<u8>>, on: f64) -> Img<u8> {
        // (what it wears reaches past the glass)
        let worn = self.worn[side].iter().map(|w| w[0].w);
        let stuck = self
            .stickers
            .iter()
            .filter(|st| st.ball == side)
            .flat_map(|st| st.pics.iter().map(|p| p.w.max(p.h)));
        let far = worn
            .chain(stuck)
            .max()
            .map_or(0.0, |w| w as f64 / 2.0 / self.layout.balls[side].r);
        let half = (r * far.max(1.0)).ceil() as usize + 4;
        let n = 2 * half + 1;
        let mut out: RgbF = Img::new(n, n, 3);
        let mid = half as f64 + 0.5;
        let alpha = self.lay_ball(&mut out, side, t, (mid, mid, r), turned, on);
        let mut pic = Img::new(n, n, 4);
        for (i, px) in pic.data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            if alpha.data[i] > 0.5 {
                let c = &out.data[i * 3..i * 3 + 3];
                *px = [c[0], c[1], c[2], 255.0].map(|v| v.clamp(0.0, 255.0) as u8);
            }
        }
        pic
    }

    /// What the ball of `side` wears behind it (`n` 0) or in front of it (1), if its look gives it something, for a ball
    /// at `(cx, cy)` of radius `r` at `t`.
    fn wear(
        &self,
        side: usize,
        n: usize,
        t: f64,
        layer: &mut RgbF,
        alpha: &mut Img<f64>,
        (cx, cy, r): (f64, f64, f64),
    ) {
        let i = (t.max(0.0) * 15.0) as usize;
        let Some(worn) = self.worn[side].get(i).or(self.worn[side].last()) else {
            return;
        };
        let pic = &worn[n];
        let k = r / self.layout.balls[side].r;
        let half = pic.w as f64 / 2.0;
        let far = (half * k).ceil() as i32 + 1;
        let (mx, my) = (cx.round() as i32, cy.round() as i32);
        for y in (my - far).max(0)..(my + far).min(layer.h as i32) {
            for x in (mx - far).max(0)..(mx + far).min(layer.w as i32) {
                let u = (f64::from(x) + 0.5 - cx.round()) / k + half;
                let v = (f64::from(y) + 0.5 - cy.round()) / k + half;
                if u < 0.0 || v < 0.0 || u >= pic.w as f64 || v >= pic.h as f64 {
                    continue;
                }
                let c = pic.px(u as usize, v as usize);
                if c[3] > 0 {
                    for (d, &s) in layer.px_mut(x as usize, y as usize).iter_mut().zip(&c[..3]) {
                        *d = f64::from(s);
                    }
                    alpha.px_mut(x as usize, y as usize)[0] = 1.0;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
