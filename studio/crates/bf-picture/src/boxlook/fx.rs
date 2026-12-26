//! The kit's effects: a spray of [`sparks`], the K.O. [`Shatter`], a [`trail`] of light, an LED face
//! ([`led_panel`]), a requester's [`held_sign`] and the backdrop [`sky_wall`]. The sparks, the shatter's flight and
//! its glass are Boxing's own code, lifted out of `ring` (`ring::effects::spray`, `ring::shards::{shards_with,
//! shard_tri, glass_shard}`); the rest is new kit code following Boxing's look.
//!
//! Boxing's own effects and drawing helpers are here as they are, for a game's hooks: the attack lights, bursts,
//! particles and shake ([`Flares`], [`Bursts`], [`Particles`], [`Emit`], [`Shake`], [`starburst`]), the heat
//! shimmer and colour fringe ([`shimmer_world`], [`fringe`]), the bold shapes ([`px`] on a picture; [`blob`],
//! [`matte_blob`], [`thick_line`], [`thin_line`], [`outlined_poly`] through a perspective view's [`super::Cam`]),
//! the bold palette and easings ([`pale`], [`deep`], [`light`], [`ease_in`], [`ease_out`], [`INK`], [`WHITE`],
//! [`GOLD`]), the frame ([`Frame`]: `glow`, `poly`, `line`, `disc`) and the K.O.'s slow motion ([`SLOWMO`],
//! [`SLOWMO_RATE`]).

pub use crate::bold::{GOLD, INK, WHITE, deep, ease_in, ease_out, light, pale};
pub use crate::bold::{blob, matte_blob, outlined_poly, px, thick_line, thin_line};
pub use crate::fx::warp::{fringe, shimmer_world};
pub use crate::fx::{Bursts, Emit, Flares, Particles, Shake, starburst};
pub use crate::raster::Frame;
pub use crate::ring::shards::{SLOWMO, SLOWMO_RATE};

use std::cmp::Ordering;

use super::{Floor, View};
use crate::bold::opening::OpeningFx;
use crate::camera::V3;
use crate::config::{H, W};
use crate::img::{Img, Rgb8};
use crate::np;
use crate::raster::SKY_DEPTH;
use crate::ring::bayer;
use crate::ring::effects::spray;
use crate::ring::shards::{Bounds, glass_shard, shard_tri, shards_with};
use crate::scene::R_BALL;
use crate::v3;

/// One spray of sparks at floor point `at`, `dt` seconds after it, from `seed`: `spark` is (colour, count, speed,
/// life) as a Boxing look gives it (`Look::spark`); with `flash` a 3 px white point for the first 0.08 s. Boxing's own
/// spray (`ring::effects::spray`, the per-event body of its spark pass): `count` one-pixel sparks flung at seeded
/// angles and speeds (world units a second), rising and falling about `at`, faded over `life`. `at` stands where
/// Boxing's ball centre stands at a hit: the sparks fly from a jittered height about it and fall no lower than a ball's
/// radius under it (Boxing's canvas under a resting ball). File it on [`super::Shot::sparks`] ([`Spray`]) and the
/// frame draws it after the shatters' glass, as Boxing draws its sparks after the shards; or draw it yourself in
/// [`super::Hooks::over_world`] (under the glass).
pub fn sparks(
    arr: &mut Img<f32>,
    view: &View,
    at: (f64, f64, f64),
    dt: f64,
    seed: u64,
    spark: (V3, usize, f64, f64),
    flash: bool,
) {
    let c = view.floor().to_world(at.0, at.1, at.2);
    // Boxing's spray is about a ball resting at R on a canvas at 0: the canvas here is a ball's radius under `at`
    let canvas = c[1] - R_BALL;
    let to_screen = |x: f64, z: f64, y: f64| view.wp(&[[x, y + canvas, z]])[0];
    spray(arr, c[0], c[2], R_BALL, dt, seed, spark, flash, &to_screen);
}

/// A spray of sparks filed on the shot ([`super::Shot::sparks`]): [`sparks`]'s arguments. The frame draws each after
/// the shatters' glass and before the particles, as Boxing's frame draws its sparks after the shards
/// (`ring/frame.rs`: `draw_shards`, then the spark pass).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spray {
    /// The floor point it flies from.
    pub at: (f64, f64, f64),
    /// Seconds since the spray began.
    pub dt: f64,
    pub seed: u64,
    /// (colour, count, speed, life), as a Boxing look gives it (`Look::spark`).
    pub spark: (V3, usize, f64, f64),
    /// A 3 px white point for the first 0.08 s.
    pub flash: bool,
}

/// How far above the ground under them the shards come to rest, world units (Boxing's `0.02` over the canvas).
const SHARD_LIFT: f64 = 0.02;
/// The slack in the shards' ground tests, world units.
const SHARD_EPS: f64 = 1e-9;

/// A K.O. shatter: Boxing's (`ring::shards::shards_with`, lifted out of `_shards`): 24 glass shards flung from the
/// ball, falling under gravity, bouncing on the ground under them and off walls, integrated once at 120 Hz over 7 s
/// of shard time. Any number at once, each at its own point and time. Drawn by [`super::Kit::draw`] from
/// [`super::Shot::shatters`] with Boxing's glass triangle (`ring::shards::glass_shard`), each shard hidden where
/// something nearer than it stands at its centre (a stage's front, a wall).
#[derive(Clone, Debug, PartialEq)]
pub struct Shatter {
    floor: Floor,
    /// Each shard's size, world units.
    sizes: Vec<f64>,
    /// Each shard's flight: `[x, y, z, rot]` in the world, one a 120th of a second.
    traj: Vec<Vec<[f64; 4]>>,
}

/// One shard: floor point, turn (radians), size (floor units).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shard {
    pub at: (f64, f64, f64),
    pub rot: f64,
    pub size: f64,
}

/// The ground and walls a kit shatter flies in, in world units: the game's ground under each point (floor units
/// to world, plus Boxing's 0.02) and its walls' rectangle.
struct KitBounds<'a> {
    floor: Floor,
    ground: &'a dyn Fn(f64, f64) -> f64,
    /// x0, x1, z0, z1.
    walls: Option<[f64; 4]>,
}

impl KitBounds<'_> {
    /// The height a shard rests at over world point `p`'s (x, z).
    fn under(&self, p: &V3) -> f64 {
        let (x, y, _) = self.floor.from_world(*p);
        (self.ground)(x, y) * self.floor.scale() + SHARD_LIFT
    }
}

impl Bounds for KitBounds<'_> {
    /// Lands where it came down onto its ground (from above it last step), or where it was already under the ground
    /// it stood over (it is put on top); a shard that runs into the side of higher ground does not land on it: the
    /// walls hold it back ([`KitBounds::wall`]).
    fn land(&self, was: &V3, p: &V3) -> Option<f64> {
        let g = self.under(p);
        if p[1].partial_cmp(&g) != Some(Ordering::Less) {
            return None;
        }
        (was[1] >= g - SHARD_EPS || was[1] < self.under(was) - SHARD_EPS).then_some(g)
    }

    /// Held inside the walls' rectangle if given; and held back where moving along this axis alone would take it
    /// into ground higher than it was (the side of a raised stage), from where it was on or over its own ground.
    fn wall(&self, ax: usize, was: &V3, p: &V3) -> Option<f64> {
        if let Some(w) = self.walls {
            let (lo, hi) = if ax == 0 { (w[0], w[1]) } else { (w[2], w[3]) };
            if p[ax] < lo {
                return Some(lo);
            }
            if p[ax] > hi {
                return Some(hi);
            }
        }
        let mut across = *was;
        across[ax] = p[ax];
        let step_up = self.under(&across) > was[1] + SHARD_EPS;
        (step_up && was[1] >= self.under(was) - SHARD_EPS).then_some(was[ax])
    }
}

impl Shatter {
    /// The shatter of a ball at floor point `at` (its centre) from `seed`. `ground(x, y)` is the height the shards
    /// land on there (floor units: 0 on the floor, a stage's top on a stage, the lower ground off it; they rest
    /// Boxing's 0.02 world units over it); a shard that flies off a higher area falls to the ground below, and one
    /// that runs into the side of higher ground bounces back off it. `walls`, if given, keep the shards' centres
    /// inside a rectangle (x0, y0, x1, y1) of floor units, bouncing as off Boxing's ropes.
    pub fn new(
        seed: u64,
        at: (f64, f64, f64),
        floor: &Floor,
        ground: &dyn Fn(f64, f64) -> f64,
        walls: Option<(f64, f64, f64, f64)>,
    ) -> Shatter {
        let walls = walls.map(|(x0, y0, x1, y1)| {
            let (a, b) = (floor.to_world(x0, y0, 0.0), floor.to_world(x1, y1, 0.0));
            [a[0].min(b[0]), a[0].max(b[0]), a[2].min(b[2]), a[2].max(b[2])]
        });
        let bounds = KitBounds {
            floor: *floor,
            ground,
            walls,
        };
        let (parts, traj) = shards_with(seed, floor.to_world(at.0, at.1, at.2), &[], &bounds);
        Shatter {
            floor: *floor,
            sizes: parts.iter().map(|q| q.size).collect(),
            traj,
        }
    }

    /// The shards in the world `since` seconds of shard time after the pop: (centre, turn, size), world units. At
    /// Boxing's index into the flight, `min(len - 1, int(since * 120))` (`PictureCtx::parts_at`); none before the pop.
    pub(super) fn world_at(&self, since: f64) -> Vec<(V3, f64, f64)> {
        if since.is_nan() || since < 0.0 {
            return Vec::new();
        }
        self.traj
            .iter()
            .zip(&self.sizes)
            .filter(|(traj, _)| !traj.is_empty())
            .map(|(traj, &size)| {
                // held to the last step in f64 first: a huge or infinite `since` is where the shards came to rest
                let last = (traj.len() - 1) as f64;
                let i = np::f64_to_i64((since * 120.0).min(last)).max(0) as usize;
                let [x, y, z, rot] = traj[i];
                ([x, y, z], rot, size)
            })
            .collect()
    }

    /// Its shards `since` seconds of shard time after the pop (Boxing's slow motion is the game's to pass:
    /// `fx::{SLOWMO, SLOWMO_RATE}`); none before it (`since` < 0). Floor units.
    pub fn parts_at(&self, since: f64) -> Vec<Shard> {
        let s = self.floor.scale();
        self.world_at(since)
            .into_iter()
            .map(|(p, rot, size)| Shard {
                at: self.floor.from_world(p),
                rot,
                size: size / s,
            })
            .collect()
    }
}

/// Draws a shatter's glass at shard time `since` in colour `col` (the ball's) over the picture: each shard Boxing's
/// triangle round its centre in its own plane (`ring::shards::shard_tri`) through `ring::shards::glass_shard`, unless
/// the frame holds something nearer than the shard at its centre's pixel by more than the shard's size (a stage's
/// front, a wall): people write no depth, so shards fly over the crowd.
pub(super) fn draw_shatter(arr: &mut Img<f32>, depth: &Img<f32>, view: &View, sh: &Shatter, since: f64, col: V3) {
    for (p, rot, size) in sh.world_at(since) {
        let s = view.wp(&[p])[0];
        let (xi, yi) = (np::f64_to_i64(s.0), np::f64_to_i64(s.1));
        if 0 <= xi && xi < W as i64 && 0 <= yi && yi < H as i64 {
            let held = f64::from(depth.data[yi as usize * W + xi as usize]);
            if view.world_depth(p) > held + size {
                continue;
            }
        }
        let tri = shard_tri(p[0], p[2], rot, size);
        let world: Vec<V3> = tri.iter().map(|q| [q[0], p[1], q[1]]).collect();
        glass_shard(arr, &view.wp(&world), col);
    }
}

/// An additive capsule of light from screen point `a` to `b`, radius `r` px, colour `col` x `k`, its edge
/// anti-aliased over a pixel (Bar Fight's look spike 2 `capsule`).
fn capsule(arr: &mut Img<f32>, a: (f64, f64), b: (f64, f64), r: f64, col: V3, k: f64) {
    if !(r.is_finite() && a.0.is_finite() && a.1.is_finite() && b.0.is_finite() && b.1.is_finite()) || r <= 0.0 {
        return;
    }
    let (x0, x1) = (a.0.min(b.0) - r - 1.0, a.0.max(b.0) + r + 1.0);
    let (y0, y1) = (a.1.min(b.1) - r - 1.0, a.1.max(b.1) + r + 1.0);
    let (vx, vy) = (b.0 - a.0, b.1 - a.1);
    let long = vx * vx + vy * vy;
    let (ys, ye) = ((y0.floor() as i64).max(0), (y1.ceil() as i64).min(H as i64 - 1));
    let (xs, xe) = ((x0.floor() as i64).max(0), (x1.ceil() as i64).min(W as i64 - 1));
    for y in ys..=ye {
        for x in xs..=xe {
            let (dx, dy) = (x as f64 + 0.5 - a.0, y as f64 + 0.5 - a.1);
            let u = if long > 0.0 {
                ((dx * vx + dy * vy) / long).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (ex, ey) = (dx - u * vx, dy - u * vy);
            let c = (r + 0.5 - (ex * ex + ey * ey).sqrt()).clamp(0.0, 1.0);
            if c > 0.0 {
                let px = arr.px_mut(x as usize, y as usize);
                for ch in 0..3 {
                    px[ch] += (col[ch] * k * c) as f32;
                }
            }
        }
    }
}

/// The white-hot core of a trail, and its head.
const CORE: V3 = [255.0, 250.0, 235.0];
const HEAD: V3 = [255.0, 252.0, 240.0];

/// A trail of light along floor points `pts` (oldest first): additive capsules (Bar Fight's look spike 2 shots), a
/// halo `halo` floor units wide at the head in `col` and a white-hot core, both thickening toward the head (radius
/// x `(0.5 + 5.5 u^2) / 6`, `u` 0 at the tail and 1 at the head) and brightening (the halo `0.08 + 0.5 u`, the core
/// `0.2 + 0.8 u`), with a white head (`1.6`), all x `fade` (0..1). Added to the picture, so the bloom turns it into
/// a beam of light. Its widths follow the view (`View::px_per_unit` at each point). Draw it in
/// [`super::Hooks::over_world`].
pub fn trail(arr: &mut Img<f32>, view: &View, pts: &[(f64, f64, f64)], halo: f64, col: V3, fade: f64) {
    let n = pts.len();
    if n == 0 || fade.is_nan() || fade <= 0.0 || halo.is_nan() || halo <= 0.0 {
        return;
    }
    let sp = view.to_screen_all(pts);
    // the halo's radius at the head, px per floor unit at each point
    let reach = |j: usize| halo / 2.0 * view.px_per_unit(pts[j].0, pts[j].1, pts[j].2);
    for j in 0..n - 1 {
        let u = (j + 1) as f64 / (n - 1) as f64;
        let r = reach(j + 1) * (0.5 + 5.5 * u * u) / 6.0;
        capsule(arr, sp[j], sp[j + 1], r, col, (0.08 + 0.5 * u) * fade);
        capsule(arr, sp[j], sp[j + 1], r * 0.6 / 1.9, CORE, (0.2 + 0.8 * u) * fade);
    }
    let head = sp[n - 1];
    capsule(arr, head, head, reach(n - 1) * 6.0 / 11.4, HEAD, 1.6 * fade);
}

/// How far behind what the frame holds an LED cell may be and still be drawn, as a part of the held depth: the cells
/// sit on their own panel's face, which the frame already holds.
const LED_LEAD: f32 = 1e-4;

/// The most cells an LED face has across, and the most rows (a wall of 4096 x 4096 cells is already far past any
/// screen's pixels).
const LED_MAX_CELLS: usize = 4096;

/// An LED face: `text` in lit cells on a world quad given as floor points (bottom-left, bottom-right, top-right,
/// top-left), `cols` cells across (at most 4096), scrolled left by `scroll` cells, lit cells in `lit`, dark ones in
/// `off` (0-255). Letters are `font::glyph` at 6 x 7 cells (5 lit columns and a gap), as Boxing's LED boards draw
/// them (`venue_board`: each cell 0.8 of its pitch). The cells are square on the quad, as many rows as fit its height
/// (at least 7, at most 4096); each line of `text` (split at `\n`) is centred across, the lines one blank row apart,
/// the block centred up and down; a line wider than the face runs off both sides (scroll it). Each cell is a world
/// quad on the face, filled with the solids' per-pixel depth test ([`super::fill_poly`]) but winning a tie with its
/// own panel, so a wall of a few thousand cells draws in a few milliseconds, in perspective, hidden behind anything
/// nearer. For [`super::Hooks::draw_item`] on a [`super::Solid::panel`] made `glowing`: give the lit cells a bright
/// colour and the bloom lights them up.
#[allow(clippy::too_many_arguments)] // the interface's signature
pub fn led_panel(
    fr: &mut Frame,
    view: &View,
    quad: [(f64, f64, f64); 4],
    text: &str,
    cols: usize,
    scroll: i64,
    lit: V3,
    off: V3,
) {
    let floor = view.floor();
    let [bl, br, tr, tl] = quad.map(|(x, y, h)| floor.to_world(x, y, h));
    let (wide, high) = (v3::norm(v3::sub(br, bl)), v3::norm(v3::sub(tl, bl)));
    if cols == 0 || !(wide.is_finite() && high.is_finite()) || wide <= 0.0 || high <= 0.0 {
        return;
    }
    let cols = cols.min(LED_MAX_CELLS);
    let rows = ((high / (wide / cols as f64)).round() as usize).clamp(7, LED_MAX_CELLS);
    let lines: Vec<Vec<Option<[[bool; 5]; 7]>>> = text
        .split('\n')
        .map(|l| l.chars().map(|c| crate::font::glyph(c.to_ascii_uppercase())).collect())
        .collect();
    // the text block: 7 rows a line, a blank row between lines, centred
    let block = 8 * lines.len() as i64 - 1;
    let top = (rows as i64 - block).div_euclid(2);
    let lit_at = |cx: i64, cy: i64| -> bool {
        let r = cy - top;
        if r < 0 || r.rem_euclid(8) == 7 {
            return false;
        }
        let Some(line) = lines.get((r / 8) as usize) else {
            return false;
        };
        let gy = (r % 8) as usize;
        let width = (line.len() as i64).saturating_mul(6) - 1;
        let c = cx
            .saturating_sub((cols as i64).saturating_sub(width).div_euclid(2))
            .saturating_add(scroll);
        if c < 0 || c >= width || c % 6 == 5 {
            return false;
        }
        line[(c / 6) as usize].is_some_and(|g| g[gy][(c % 6) as usize])
    };
    // a point of the face: u across from the left, w up from the bottom
    let at = |u: f64, w: f64| -> (f64, f64, f64) {
        let b: V3 = std::array::from_fn(|i| bl[i] + (br[i] - bl[i]) * u);
        let t: V3 = std::array::from_fn(|i| tl[i] + (tr[i] - tl[i]) * u);
        floor.from_world(std::array::from_fn(|i| b[i] + (t[i] - b[i]) * w))
    };
    let (nc, nr) = (cols as f64, rows as f64);
    for cy in 0..rows {
        let (w1, w0) = (1.0 - (cy as f64 + 0.1) / nr, 1.0 - (cy as f64 + 0.9) / nr);
        for cx in 0..cols {
            let (u0, u1) = ((cx as f64 + 0.1) / nc, (cx as f64 + 0.9) / nc);
            let cell = [at(u0, w0), at(u1, w0), at(u1, w1), at(u0, w1)];
            let col = if lit_at(cx as i64, cy as i64) { lit } else { off };
            super::solid::fill_poly_lead(fr, view, &cell, col, -LED_LEAD);
        }
    }
}

/// A requester's sign held over a person's head (screen point of the head, head radius px, body colour, light 0..1
/// a channel), as Boxing's crowd holds one: both arms up to the board's lower corners, the handle on the board in
/// the crowd's light. Boxing's own drawing (`bold::opening::OpeningFx::held_sign`, the original arena's card),
/// unchanged; draw it on the finished picture or on [`Frame::pil`] in [`super::Hooks::draw_item`] at the person's
/// head.
pub fn held_sign(img: &mut Rgb8, name: &str, at: (f64, f64), rh: f64, body: V3, light: V3) {
    OpeningFx::held_sign(img, name, at, rh, body, light);
}

/// A backdrop: every pixel's ray ([`View::ray`]) meets the upright plane `y = at_y` (floor units, behind the floor) at
/// height `h`, coloured by the gradient `stops` (height in floor units, colour 0-255, sorted by height), dithered in
/// steps of 6 as Boxing's arena floor (`np.floor(c / 6 + BAYER_FULL) * 6`). An ortho view's rays go straight down and
/// never meet it. Below the first stop a pixel takes the first, between two stops the straight mix, above the last stop
/// the last; so does a pixel whose ray does not reach the plane (looking away from it). Depth: far ([`SKY_DEPTH`]), so
/// everything else stands in front of it. No stops: nothing is drawn. A surface covers it wherever the surface is hit,
/// and under Boxing's pitch every pixel's ray meets an endless surface (`Surface::rect` `None`): a field in front of a
/// sky wall needs a rectangle ending at the wall.
pub fn sky_wall(arr: &mut Img<f32>, depth: &mut Img<f32>, view: &View, at_y: f64, stops: &[(f64, V3)]) {
    let (Some(first), Some(last)) = (stops.first(), stops.last()) else {
        return;
    };
    let floor = view.floor();
    let zw = floor.to_world(0.0, at_y, 0.0)[2];
    let colour = |h: f64| -> V3 {
        if h <= first.0 {
            return first.1;
        }
        for ab in stops.windows(2) {
            let ((h0, c0), (h1, c1)) = (ab[0], ab[1]);
            if h <= h1 {
                let u = if h1 > h0 { (h - h0) / (h1 - h0) } else { 1.0 };
                return std::array::from_fn(|c| c0[c] + (c1[c] - c0[c]) * u);
            }
        }
        last.1
    };
    for y in 0..H {
        let rows: Vec<f64> = vec![y as f64; W];
        let cols: Vec<f64> = (0..W).map(|x| x as f64).collect();
        let rays = view.rays(&cols, &rows);
        for (x, (o, dw)) in rays.into_iter().enumerate() {
            let t = (zw - o[2]) / dw[2];
            let col = if t.is_finite() && t > 0.0 {
                colour((o[1] + t * dw[1]) / floor.scale())
            } else {
                last.1
            };
            let b = bayer(x, y);
            let i = y * W + x;
            for (c, v) in col.iter().enumerate() {
                arr.data[i * 3 + c] = ((v / 6.0 + b).floor() * 6.0) as f32;
            }
            depth.data[i] = SKY_DEPTH as f32;
        }
    }
}
