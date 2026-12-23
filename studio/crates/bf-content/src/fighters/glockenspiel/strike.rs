//! The blow at the end of a RICOCHET in the picture (`ricochet.rs` has the way to it). The ball is a mallet's head, so it
//! lands as a mallet does: its stick whips round into the contact ([`Strikes::blow`], `stick.rs`), it digs into the enemy,
//! who is pressed flat along the way of the blow while it holds and springs out long as it lets go. A flash lies across the
//! blow in the shape of a steel bar and breaks in two, flakes of steel light skid over the canvas, one outline of light in a
//! bar's shape is shot out with the enemy and stretches along its flight, and the canvas keeps the dent for two beats. A hit
//! in the back, or off every bar, is half as big again; off every bar it is gold, and all the bars that lie there jump. The
//! early tap of half the damage is only a thin, cold tick.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::bold::px::{self, Surface};
use bf_picture::bold::{ease_out, light};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::SAFE;
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;

use super::steel::{
    D, DEEP_BLUE, INK, NODE, P2, Plate, SKY, W2, WHITE, add, bayer, brightness, dot, echo, echo_paint, floor_colour,
    mix, mul, norm, on_screen, perp, ramp, rnd, scale, ss, steps, sub, to_ud, unit,
};

/// Seconds the engine holds both balls at the contact (keep in step).
const HOLD: f64 = 0.07;
/// How much bigger a hit in the back and one off every bar are.
const BIG: f64 = 1.5;
/// How far the enemy is pressed together, and the ball that strikes it; how fast the enemy settles from it, in seconds.
const PRESS: f64 = 0.2;
const PRESS_ME: f64 = 0.1;
const SETTLE: f64 = 0.075;
/// Seconds: the flash; the flakes; the outline on the floor; the tap's tick. Beats: the dent.
const FLASH: f64 = 0.17;
const FLAKES: f64 = 0.62;
const SHOT: f64 = 0.46;
const TICK: f64 = 0.1;
const DENT: f64 = 2.0;
/// Seconds before the contact in which the stick whips round.
pub(super) const WHIP: f64 = 0.1;
/// How wide the outline on the floor is, and how deep its corners are cut.
const SHOT_WIDE: f64 = 1.0;
const CUT: f64 = 0.17;
/// From its middle to its tip, the flash in pixels: across the blow.
const ACROSS: f64 = 32.0;
/// How far a lying bar jumps under a hit off every bar, how long, and how much later for each unit it lies away.
const HOP: f64 = 0.5;
const HOP_S: f64 = 0.3;
const HOP_LATE: f64 = 0.045;
/// The gold of a hit off every bar.
const GOLD: V3 = [255.0, 208.0, 84.0];
/// The word's two halves: seconds they fly.
const HALVES: f64 = 0.55;

/// A hit on the enemy.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hit {
    pub t: f64,
    /// Where the balls touch, and the way the enemy is knocked.
    pub at: W2,
    pub way: W2,
    /// It ends the phrase; or it is the tap of a phrase that met the enemy too soon.
    pub last: bool,
    /// The phrase's kind.
    pub kind: i64,
}

/// The ball sailed past the enemy: when, when the word goes, and whether a hit breaks it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Dodge {
    pub t: f64,
    pub end: f64,
    pub broken: bool,
}

/// The hits of a fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Strikes {
    pub beat: f64,
    /// The enemy's side.
    pub foe: usize,
    pub hits: Vec<Hit>,
    pub dodges: Vec<Dodge>,
}

/// A ball pressed together along `way` by `k` (below 0: drawn out along it), across the screen and up it.
pub(super) fn squash(way: W2, k: f64) -> (f64, f64) {
    let w = to_ud(way);
    if w[0].abs() >= w[1].abs() {
        (1.0 - k, 1.0 + 0.6 * k)
    } else {
        (1.0 + 0.6 * k, 1.0 - k)
    }
}

impl Hit {
    fn big(&self) -> f64 {
        if self.kind == 1 || self.kind == 3 { BIG } else { 1.0 }
    }

    /// How far the enemy is pressed together at `t`: held at the contact, then it springs out and settles.
    fn press(&self, t: f64) -> f64 {
        let a = t - self.t;
        let full = PRESS * if self.last { self.big().min(1.25) } else { 0.4 };
        if a < 0.0 {
            0.0
        } else if a < HOLD {
            full
        } else {
            full * dmath::cos(TAU * 5.0 * (a - HOLD)) * dmath::exp(-(a - HOLD) / SETTLE)
        }
    }

    /// Where the blow lands, dug in as deep as the enemy gives.
    fn dug(&self) -> W2 {
        add(self.at, mul(self.way, R * self.press(self.t)))
    }

    fn seed(&self) -> u64 {
        (self.t * 1000.0) as u64
    }

    /// The outline shot out over the floor with the enemy, `None` when it is gone: a bar that lies along the way of the blow;
    /// its front flies ahead of the enemy, its back is left behind at the contact and catches up.
    fn shot(&self, foe: W2, t: f64) -> Option<(Plate, f64)> {
        let u = (t - self.t) / SHOT;
        if !self.last || !(0.0..1.0).contains(&u) {
            return None;
        }
        let big = self.big();
        let there = dot(sub(foe, self.at), self.way).max(R);
        let front = there + 0.7 + 0.8 * big * ease_out(u / 0.45);
        let back = -0.1 + (front - 0.5) * ss(0.35, 1.0, u);
        let mid = add(self.at, mul(self.way, (front + back) / 2.0));
        let bar = Plate {
            deep: SHOT_WIDE * big.sqrt() * (1.0 - 0.3 * ss(0.5, 1.0, u)),
            ..Plate::new(mid, perp(self.way), front - back)
        };
        Some((bar, 1.0 - ss(0.7, 1.0, u)))
    }
}

impl Strikes {
    /// The blow the ball is about to land, from [`WHIP`] before it.
    pub fn blow(&self, t: f64) -> Option<&Hit> {
        self.hits.iter().find(|h| h.last && h.t > t && h.t - t <= WHIP)
    }

    /// Whether a hit of its own landed in the last `within` seconds.
    fn fresh(&self, t: f64, within: f64) -> impl Iterator<Item = &Hit> {
        self.hits.iter().filter(move |h| h.t <= t && t < h.t + within)
    }

    // -------------------------------------------------------------- the balls

    /// The enemy, pressed flat and sprung out again.
    pub fn enemy(&self, st: &mut BallState, t: f64) {
        for h in self.fresh(t, 0.4) {
            let (x, y) = squash(h.way, h.press(t));
            st.sx = Some(st.sx.unwrap_or(1.0) * x);
            st.sy = Some(st.sy.unwrap_or(1.0) * y);
        }
    }

    /// Its own ball: pressed too, and how far it digs in.
    pub fn own(&self, t: f64) -> Option<((f64, f64), W2)> {
        let h = self.fresh(t, HOLD + 0.05).last()?;
        let k = 1.0 - ramp(HOLD, HOLD + 0.05, t - h.t);
        let press = PRESS_ME * if h.last { h.big() } else { 0.5 };
        Some((squash(h.way, press * k), mul(h.way, R * (h.press(h.t) + press) * k)))
    }

    /// Under a hit off every bar the bars that lie there jump: how high the one at `mid` is, and how brightly it flashes.
    pub fn hop(&self, mid: W2, t: f64) -> Option<(f64, f64)> {
        self.hits.iter().filter(|h| h.last && h.kind == 3).find_map(|h| {
            let u = (t - h.t - HOP_LATE * norm(sub(mid, h.at))) / HOP_S;
            // up, down, and a small second jump
            let y = if u < 0.7 {
                let v = u / 0.7;
                4.0 * v * (1.0 - v)
            } else {
                let v = (u - 0.7) / 0.3;
                0.7 * v * (1.0 - v)
            };
            (0.0..1.0).contains(&u).then_some((HOP * y, 1.0 - ss(0.1, 0.8, u)))
        })
    }

    /// The light of the blows on what stands near them: where, and how strong.
    pub fn flashes(&self, t: f64) -> impl Iterator<Item = (W2, f64)> {
        self.fresh(t, FLASH)
            .filter(|h| h.last)
            .map(move |h| (h.at, 1.3 * h.big() * (1.0 - (t - h.t) / FLASH)))
    }

    // -------------------------------------------------------------- the floor

    fn enemy_at(&self, p: &PictureCtx, t: f64) -> W2 {
        p.run.p(p.sim_i(t), self.foe)
    }

    /// The outline shot out with the enemy, as light.
    pub fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        for h in self.fresh(t, SHOT) {
            if let Some((bar, k)) = h.shot(self.enemy_at(p, t), t) {
                let hot = 1.0 - ramp(0.0, 0.2, t - h.t);
                let cold = if h.kind == 3 { mix(SKY, GOLD, 0.7) } else { SKY };
                let (tint, k) = (light(mix(cold, WHITE, hot)), (1.4 + 0.7 * hot) * k);
                echo(ic, c, &bar, CUT, 0.09 + 0.04 * hot, tint, k);
                holes(ic, c, &bar, tint, k);
            }
        }
    }

    /// The dent and the scuffs in the canvas, and the painted edge of the outline on a bright floor.
    pub fn paint(&self, p: &PictureCtx, col: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        for h in self.fresh(t, DENT * self.beat).filter(|h| h.last) {
            let left = 1.0 - ss(0.35, 1.0, (t - h.t) / (DENT * self.beat));
            dent(col, c, h, left);
            if let Some((bar, k)) = h.shot(self.enemy_at(p, t), t) {
                let bright = ss(0.45, 0.75, brightness(floor_colour(p, bar.mid, t)));
                echo_paint(col, c, &bar, CUT + 0.12, 0.04, DEEP_BLUE, bright * k);
            }
        }
    }

    // -------------------------------------------------------------- over the ring

    /// The flakes of steel light, over the canvas and behind the enemy's ball.
    pub fn over(&self, cam: &Cam, fr: &mut Frame, arr: &mut Img<f32>, t: f64) {
        for h in self.fresh(t, FLAKES) {
            let age = t - h.t;
            if age < FLASH && h.last {
                let c = on_screen(cam, h.dug(), R);
                fr.glow(c.0, c.1, 40.0 * h.big(), SKY, 1.0 - age / FLASH);
            }
            let n = if h.last { (10.0 * h.big()) as u64 } else { 3 };
            for j in 0..n {
                flake(arr, cam, h, j, age);
            }
        }
    }

    /// The flash across the blow, on the finished picture.
    pub fn flash<S: Surface + ?Sized>(&self, s: &mut S, cam: &Cam, t: f64) {
        for h in self.fresh(t, FLASH) {
            let at = h.dug();
            let c = on_screen(cam, at, R);
            let to = on_screen(cam, add(at, mul(h.way, 0.4)), R);
            let far = dmath::hypot(to.0 - c.0, to.1 - c.1).max(1e-6);
            let w = ((to.0 - c.0) / far, (to.1 - c.1) / far);
            if h.last {
                bar_flash(s, c, w, h, t - h.t);
            } else if t - h.t < TICK {
                tick(s, c, w, (t - h.t) / TICK);
            }
        }
    }

    /// The pixels of the flash (`y * w + x` in a picture `w` wide and `h` high): the engine's HP rings pass behind it.
    pub fn in_front(&self, w: usize, h: usize, cam: &Cam, t: f64) -> Vec<usize> {
        let mut m = Marked { w, h, at: Vec::new() };
        self.flash(&mut m, cam, t);
        m.at
    }

    /// The word DODGE over the enemy the ball sailed past, as any dodge has it, and its two halves when the hit in the back
    /// breaks it. It stands over the enemy's own word when it has one.
    pub fn words<S: Surface + ?Sized>(&self, s: &mut S, p: &PictureCtx, cam: &Cam, t: f64) {
        let Some(d) = self.dodges.iter().rev().find(|d| d.t <= t) else {
            return;
        };
        let foe = on_screen(cam, self.enemy_at(p, t.min(d.end)), R);
        let theirs = (p.tags_at(t).iter())
            .filter(|w| w.0 == self.foe)
            .map(|w| 21.0 * ease_out(w.2 / 0.1))
            .fold(0.0, f64::max);
        let y = foe.1 - 48.0 - 10.0 * ease_out((t - d.t) / 0.2) - theirs;
        let x = foe.0.clamp(50.0, 296.0);
        if t < d.end {
            let sc = if t - d.t < 0.07 { 3 } else { 2 };
            word(s, "DODGE", (x, y), sc, 0.0, 1.0);
        } else if d.broken {
            let u = (t - d.end) / HALVES;
            if u < 1.0 {
                // struck out of its line, each half tumbles off to its own side and drops
                let out = 6.0 + 30.0 * ease_out(u / 0.8);
                let drop = 120.0 * u * u - 34.0 * u;
                let a = 1.0 - ss(0.75, 1.0, u);
                word(
                    s,
                    "DOD",
                    ((x - 12.0 - out).max(f64::from(SAFE.0) + 20.0), y + drop),
                    2,
                    -0.14 - 0.75 * u,
                    a,
                );
                word(
                    s,
                    "GE",
                    ((x + 18.0 + out).min(f64::from(SAFE.2) - 14.0), y + 1.15 * drop),
                    2,
                    0.2 + 1.0 * u,
                    a,
                );
            }
        }
    }
}

/// The bar's two holes, as rings of light in its outline.
fn holes(ic: &mut [V3], c: &CanvasCtx<'_>, bar: &Plate, tint: V3, k: f64) {
    let at = [-NODE, NODE].map(|s| add(bar.mid, mul(bar.along(), s * bar.len / 2.0)));
    for (j, l) in ic.iter_mut().enumerate() {
        let q = [c.sxp[j], c.szp[j]];
        let v = at
            .iter()
            .map(|&h| 1.0 - (norm(sub(q, h)) - 0.12).abs() / 0.06)
            .fold(0.0, f64::max);
        if v > 0.0 {
            let v = steps(c, j, v) * k;
            for ch in 0..3 {
                l[ch] += v * tint[ch];
            }
        }
    }
}

/// Notes the pixels drawn into it.
struct Marked {
    w: usize,
    h: usize,
    at: Vec<usize>,
}

impl Surface for Marked {
    fn size(&self) -> (usize, usize) {
        (self.w, self.h)
    }

    fn mix(&mut self, x: i32, y: i32, _col: V3, _a: f64) {
        if let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y))
            && x < self.w
            && y < self.h
        {
            self.at.push(y * self.w + x);
        }
    }

    fn add(&mut self, _x: i32, _y: i32, _col: V3, _a: f64) {}

    fn dim(&mut self, _x: i32, _y: i32, _k: f64) {}

    fn grey(&mut self, _x: i32, _y: i32, _k: f64) {}
}

/// The place in the canvas where the enemy was struck: a shallow dish, lit on its near side, with creases pulled out of its
/// rim and two scuffs along the way of the blow. `left` is how much of it the canvas still has.
fn dent(col: &mut [V3], c: &CanvasCtx<'_>, h: &Hit, left: f64) {
    if left <= 0.02 {
        return;
    }
    let r = 0.62 * h.big().sqrt();
    let mid = add(h.at, mul(h.way, R));
    let side = perp(h.way);
    for (j, px) in col.iter_mut().enumerate() {
        let q = sub([c.sxp[j], c.szp[j]], mid);
        // drawn out a little along the blow
        let (a, b) = (dot(q, h.way), dot(q, side));
        let d = norm([a * 0.82, b]) / r;
        if d > 2.4 {
            continue;
        }
        let mut v = 0.0;
        if d < 1.0 {
            // the far wall lies in its own shade, the near one takes the light
            let wall = dmath::sin(PI * d);
            v += dot(unit(q), D) * wall * 0.6 - 0.16 * (1.0 - d * d);
        } else if d < 1.14 {
            v += 0.34;
        }
        // creases
        let turn = (dmath::atan2(b, a) / TAU * 9.0 + rnd(h.seed(), 3)).rem_euclid(1.0) - 0.5;
        let long = 1.35 + 0.5 * rnd(h.seed(), 5 + ((dmath::atan2(b, a) / TAU * 9.0).floor() + 9.0) as u64);
        if (1.0..long).contains(&d) && turn.abs() * d * r * TAU / 9.0 < 0.035 {
            v -= 0.42 * (1.0 - (d - 1.0) / (long - 1.0));
        }
        // scuffs
        if a > 0.35 && a < 1.35 * h.big() && (b.abs() - 0.3).abs() < 0.045 {
            v -= 0.3;
        }
        let v = (v * left * 6.0 + bayer(c, j) - 0.5).round() / 6.0;
        if v != 0.0 {
            *px = scale(*px, 1.0 + v);
        }
    }
}

/// One flake of steel light `age` seconds after the blow: it flies up off the contact, lands and skids, and goes out as it
/// stops.
fn flake(arr: &mut Img<f32>, cam: &Cam, h: &Hit, j: u64, age: f64) {
    let r = |n: u64| rnd(h.seed() * 5 + 31 * j, n);
    let life = FLAKES * (0.55 + 0.45 * r(1)) * if h.last { 1.0 } else { 0.5 };
    if age >= life {
        return;
    }
    // most go off to the two sides of the blow, some with it
    let side = if j.is_multiple_of(2) { 1.0 } else { -1.0 };
    let turn = side * (0.35 + 1.35 * r(2));
    let go = add(mul(h.way, dmath::cos(turn)), mul(perp(h.way), dmath::sin(turn)));
    let fast = (2.2 + 2.4 * r(3)) * h.big().sqrt();
    let up = 1.6 + 2.0 * r(4);
    let place = |x: f64| -> P2 {
        let out = fast * 0.3 * (1.0 - dmath::exp(-x / 0.3));
        let y = (R * 0.9 + up * x - 7.5 * x * x).max(0.03);
        on_screen(cam, add(h.dug(), mul(go, 0.12 + out)), y)
    };
    let c = place(age);
    let spin = TAU * r(5) + side * age * (16.0 + 10.0 * r(6));
    let long = (3.0 + 2.2 * r(7)) * (1.0 - ss(0.6, 1.0, age / life)).max(0.25);
    // it turns over in the light: now its face, now its edge
    let wide = 0.6 + 1.5 * dmath::sin(spin * 1.7).abs();
    let (dx, dy) = (long * dmath::cos(spin), 0.75 * long * dmath::sin(spin));
    let (a, b) = ((c.0 - dx, c.1 - dy), (c.0 + dx, c.1 + dy));
    let tint = match (h.last, h.kind, j % 3) {
        (false, ..) => SKY,
        (_, 3, 0) => GOLD,
        (_, _, 1) => WHITE,
        _ => SKY,
    };
    px::line(arr, a, b, wide + 2.2, INK, 0.9);
    px::line(arr, a, b, wide, if wide > 1.6 { WHITE } else { tint }, 1.0);
}

/// The flash of a blow at `c` that goes the way `w` over the screen: a steel bar of light across it with a star in its middle,
/// which breaks in two, and the halves shoot out to their sides.
fn bar_flash<S: Surface + ?Sized>(s: &mut S, c: P2, w: P2, h: &Hit, age: f64) {
    let big = h.big();
    let n = (-w.1, w.0);
    let at = |across: f64, along: f64| (c.0 + n.0 * across + w.0 * along, c.1 + n.1 * across + w.1 * along);
    let u = ramp(0.03, FLASH, age);
    // a bar from `a` to `b` across the blow, `m` wide at `a`'s end and pointed at `b`
    let bar = |a: f64, b: f64, m: f64| -> Vec<P2> {
        vec![
            at(a, -m),
            at(a + 0.55 * (b - a), -0.8 * m),
            at(b, 0.0),
            at(a + 0.55 * (b - a), 0.8 * m),
            at(a, m),
        ]
    };
    let mut shapes: Vec<(Vec<P2>, Vec<P2>)> = Vec::new();
    let (gap, tip) = (ACROSS * big * 0.95 * u, ACROSS * big * (1.0 + 0.55 * ease_out(u)));
    let half = 4.2 * big.sqrt() * (1.0 - 0.75 * u);
    for e in [-1.0, 1.0] {
        shapes.push((bar(e * gap, e * tip, half), bar(e * gap, e * (tip - 7.0), 0.5 * half)));
    }
    // the star: short along the blow, so that it leaves both instruments clear
    let far = 15.0 * big.sqrt();
    let rays = [
        (0.0, 12.0),
        (0.38, 8.0),
        (0.8, far),
        (1.22, 7.5),
        (PI / 2.0, 12.0),
        (PI - 1.22, 7.5),
        (PI - 0.8, far),
        (PI - 0.38, 8.0),
    ];
    let star = |k: f64| -> Vec<P2> {
        (0..16)
            .map(|i| {
                let (a, r) = rays[i % 8];
                let sign = if i < 8 { k * r } else { -k * r };
                at(sign * dmath::cos(a), 0.8 * sign * dmath::sin(a))
            })
            .collect()
    };
    if u < 0.6 {
        let k = 1.0 - 0.8 * u;
        shapes.push((star(k), star(0.6 * k)));
    }
    for (out, _) in &shapes {
        let mut edge = out.clone();
        edge.push(out[0]);
        px::polyline(s, &edge, 2.8, INK, 1.0);
    }
    let rim = if h.kind == 3 { GOLD } else { SKY };
    for (out, _) in &shapes {
        px::poly(s, out, rim, 1.0);
    }
    for (_, core) in &shapes {
        px::poly(s, core, WHITE, 1.0);
    }
}

/// The early tap's tick: four thin cold lines, gone at once.
fn tick<S: Surface + ?Sized>(s: &mut S, c: P2, w: P2, u: f64) {
    let n = (-w.1, w.0);
    for (d, far) in [(n, 11.0), ((-n.0, -n.1), 11.0), (w, 6.5), ((-w.0, -w.1), 6.5)] {
        let (a, b) = (1.5 + 0.5 * far * u, far * (1.0 + 0.25 * u));
        let at = |r: f64| (c.0 + d.0 * r, c.1 + d.1 * r);
        px::line(s, at(a), at(b), 2.8, INK, 1.0);
    }
    for (d, far) in [(n, 11.0), ((-n.0, -n.1), 11.0), (w, 6.5), ((-w.0, -w.1), 6.5)] {
        let (a, b) = (1.5 + 0.5 * far * u, far * (1.0 + 0.25 * u));
        let at = |r: f64| (c.0 + d.0 * r, c.1 + d.1 * r);
        px::line(s, at(a), at(b), 1.4, mix(SKY, WHITE, 0.4), 1.0);
    }
}

/// White words in the pixel font with a dark edge, the middle at `c`, `sc` pixels to a dot, turned by `turn` radians.
fn word<S: Surface + ?Sized>(s: &mut S, text: &str, c: P2, sc: u32, turn: f64, a: f64) {
    if a <= 0.01 {
        return;
    }
    let m = font::text_mask(text, sc);
    let o = font::dilate(&m, 2);
    let (cos, sin) = (dmath::cos(turn), dmath::sin(turn));
    let r = dmath::hypot(o.w as f64, o.h as f64) / 2.0 + 1.0;
    let (x0, y0) = (c.0.round() as i32, c.1.round() as i32);
    let reach = r.ceil() as i32;
    for (mask, col) in [(&o, INK), (&m, WHITE)] {
        for j in -reach..=reach {
            for i in -reach..=reach {
                let (dx, dy) = (f64::from(i), f64::from(j));
                let x = (dx * cos + dy * sin + mask.w as f64 / 2.0).floor();
                let y = (-dx * sin + dy * cos + mask.h as f64 / 2.0).floor();
                if x >= 0.0
                    && y >= 0.0
                    && (x as usize) < mask.w
                    && (y as usize) < mask.h
                    && mask.row(y as usize)[x as usize] != 0
                {
                    s.mix(x0 + i, y0 + j, col, a);
                }
            }
        }
    }
}
