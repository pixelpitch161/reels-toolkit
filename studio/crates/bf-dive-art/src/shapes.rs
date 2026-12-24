//! Ways and shapes that more than one fighter's drawings need.

// (Not every tool in them is needed yet: the moves that want it are still being drawn.)
#[allow(dead_code)]
mod critter;
#[allow(dead_code)]
mod floor;
#[allow(dead_code)]
mod things;
#[allow(dead_code)]
mod walk;

#[allow(unused_imports)]
pub use {critter::*, floor::*, things::*, walk::*};

use bf_core::dmath;
use bf_picture::camera::V3;
use bf_picture::dive::air::P3;
use bf_picture::dive::fx::{Fx, Place, Tool, WHITE, bump, eo, lerp, polar, seg, up};
use bf_picture::dive::moves::Scene;
use bf_picture::dive::pen::mix;

/// A number from 0 to 1 that is always the same for the same `(seed, n)`.
pub fn dice(seed: u32, n: u64) -> f64 {
    bf_picture::bold::px::rnd(u64::from(seed), n)
}

/// What wood, brass and the rest look like.
pub const BRASS: V3 = [236.0, 178.0, 64.0];
pub const WOOD: V3 = [176.0, 116.0, 62.0];
pub const SMOKE: V3 = [232.0, 228.0, 236.0];
pub const SOOT: V3 = [92.0, 82.0, 98.0];
pub const FIRE: V3 = [255.0, 138.0, 34.0];
pub const RED: V3 = [222.0, 46.0, 52.0];
pub const GOLD: V3 = [255.0, 206.0, 74.0];

/// Sine and cosine of so many whole turns.
pub fn wave(turns: f64) -> f64 {
    dmath::sin(dmath::TAU * turns)
}

/// `u` (0 to 1) as something that springs into its place: past it, back, and still.
pub fn spring(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    1.0 - dmath::exp(-5.5 * u) * dmath::cos(11.0 * u) * (1.0 - u)
}

/// The point between two points of the world.
pub fn between(p: P3, q: P3, u: f64) -> P3 {
    (lerp(p.0, q.0, u), lerp(p.1, q.1, u), lerp(p.2, q.2, u))
}

/// `p` moved by `by`.
pub fn moved(p: P3, by: P3) -> P3 {
    (p.0 + by.0, p.1 + by.1, p.2 + by.2)
}

/// A throw from `from` to `to`, `lift` higher in its middle than the straight line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Throw {
    pub from: P3,
    pub to: P3,
    pub lift: f64,
}

impl Throw {
    pub const fn new(from: P3, to: P3, lift: f64) -> Throw {
        Throw { from, to, lift }
    }

    /// The same throw, lower if it has to be: at its highest something `r` in radius still shows under the ribbon with
    /// the move's name.
    pub fn in_view(self, s: &Scene, r: f64) -> Throw {
        let mid = between(self.from, self.to, 0.5);
        let most = (headroom(s, mid) - r - mid.2).max(40.0);
        Throw {
            lift: self.lift.min(most),
            ..self
        }
    }

    /// Where it is after `u` of its way.
    pub fn at(&self, u: f64) -> P3 {
        let u = u.clamp(0.0, 1.0);
        let (x, y, h) = between(self.from, self.to, u);
        (x, y, h + 4.0 * self.lift * u * (1.0 - u))
    }

    /// Which way it goes there.
    pub fn way(&self, u: f64) -> P3 {
        let (p, q) = (self.at((u - 0.02).min(0.96)), self.at((u + 0.02).max(0.04)));
        (q.0 - p.0, q.1 - p.1, q.2 - p.2)
    }

    /// The last `long` of the way it has come by `u`, oldest first: for a trail.
    pub fn trail(&self, u: f64, long: f64) -> Vec<P3> {
        let from = (u - long).max(0.0);
        (0..=8).map(|i| self.at(lerp(from, u, f64::from(i) / 8.0))).collect()
    }
}

/// `n` puffs of `col` blown out of `at` every way, `r` far, each about a third of that big, as `u` goes from 0 to 1.
pub fn cloud(fx: &mut Fx, at: P3, r: f64, n: u64, col: V3, u: f64, seed: u32) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    for i in 0..n {
        let d = |k: u64| dice(seed, 10 * i + k);
        let ang = (i as f64 + 0.7 * d(1)) * dmath::TAU / n as f64;
        let far = r * eo(u) * (0.45 + 0.55 * d(2));
        let at = up(
            polar((at.0, at.1), ang, far),
            at.2 + r * (0.5 * d(3) * eo(u) + 0.35 * u),
        );
        let col = mix(col, WHITE, 0.35 * d(4));
        fx.puff(
            at,
            r * (0.34 + 0.2 * d(5)),
            col,
            (u + 0.12 * d(6)).min(0.99),
            u64::from(seed) + i,
        );
    }
}

/// An explosion at `at`, about `r` in radius, `age` seconds ago: a white star, a ball of fire that turns to smoke as it
/// rises, its light, a shock over the boards, sparks and splinters.
pub fn explosion(fx: &mut Fx, at: P3, r: f64, age: f64, seed: u32) {
    const LASTS: f64 = 1.1;
    if !(0.0..LASTS).contains(&age) {
        return;
    }
    let (foot, one) = ((at.0, at.1), u64::from(seed));
    fx.scorch(foot, 0.9 * r, 0.9 * (1.0 - seg(age, 0.7, LASTS)), one);
    fx.shock(foot, 1.7 * r, seg(age, 0.0, 0.42), FIRE);
    fx.pool(foot, 1.5 * r, FIRE, 1.2 * (1.0 - seg(age, 0.05, 0.45)));
    for i in 0..13u32 {
        let d = |k: u64| dice(seed, 100 + 10 * u64::from(i) + k);
        let u = age / (0.55 + 0.5 * d(1));
        if u >= 1.0 {
            continue;
        }
        let ang = (f64::from(i) + d(2)) * dmath::TAU / 13.0;
        let far = r * (0.2 + 0.6 * d(3)) * (0.35 + 0.65 * eo(2.2 * u));
        let p = polar(foot, ang, far);
        let h = at.2 + r * (0.85 * d(4) - 0.15) * (0.4 + 0.6 * eo(2.0 * u)) + 0.6 * r * u;
        let fire = mix([255.0, 232.0, 150.0], FIRE, seg(u, 0.0, 0.22));
        let col = mix(fire, SOOT, seg(u, 0.18, 0.6));
        fx.puff(
            up(p, h.max(6.0)),
            r * (0.38 + 0.2 * d(5)),
            col,
            0.12 + 0.88 * u,
            one * 7 + u64::from(i),
        );
    }
    fx.star(at, 1.15 * r, FIRE, age, one);
    let hot = 1.0 - seg(age, 0.04, 0.4);
    fx.glow(at, 1.3 * r, FIRE, 0.55 * hot);
    fx.flash(at, FIRE, 2.6, 2.6 * r, age);
    for i in 0..4u32 {
        let way = (f64::from(i) + dice(seed, u64::from(i))) * dmath::TAU / 4.0;
        fx.embers(at, way, age, 0.8, 8, 430.0, GOLD, one + u64::from(i));
    }
    fx.chips(at, None, age, 0.9, 9, 330.0, SOOT, one);
}

/// Three to five little stars that go round over the head of somebody dizzy: round `top`, `k` (0 to 1) of them there.
pub fn dizzy(fx: &mut Fx, top: P3, turns: f64, k: f64, col: V3) {
    if k <= 0.0 {
        return;
    }
    const N: u32 = 4;
    for i in 0..N {
        let u = turns + f64::from(i) / f64::from(N);
        let at = (
            top.0 + 40.0 * wave(u + 0.25),
            top.1 + 26.0 * wave(u),
            top.2 + 14.0 + 3.0 * wave(3.0 * u),
        );
        little_star(fx, at, 11.0 * k, 0.4 * wave(2.0 * u), col);
    }
}

/// A star with five points, `r` in radius, leaning by `roll`.
pub fn little_star(fx: &mut Fx, at: P3, r: f64, roll: f64, col: V3) {
    if r < 1.0 {
        return;
    }
    let pts: Vec<(f64, f64)> = (0..10)
        .map(|i| {
            let out = if i % 2 == 0 { r } else { 0.45 * r };
            polar((0.0, 0.0), dmath::PI / 2.0 + f64::from(i) * dmath::TAU / 10.0, out)
        })
        .collect();
    let mut star = Tool::new(Place::facing(at, roll));
    star.slab(&pts, col);
    fx.tool(star);
}

/// How far beat `b` is through the `lasts` beats after `at`, 0 to 1; none before and after them. For everything that bursts,
/// rings out or flies off: `if let Some(u) = after(b, hit.b, 0.6) { … }`.
pub fn after(b: f64, at: f64, lasts: f64) -> Option<f64> {
    let u = (b - at) / lasts;
    (0.0..1.0).contains(&u).then_some(u)
}

/// How high over the boards a thing that hangs over `p` may reach before the ribbon with the move's name hides it, in
/// the view of the whole stage: much in the front rows, little in the back.
pub fn headroom(s: &Scene, p: P3) -> f64 {
    /// The ribbon's foot on the screen.
    const RIBBON: f64 = 184.0;
    let (x, y, _) = s.geo.whole();
    let view = s.geo.view((x, y, 1.0), (0.0, 0.0));
    let (mut low, mut high) = (0.0, 1000.0);
    for _ in 0..12 {
        let mid = 0.5 * (low + high);
        if view.to_screen(p.0, p.1, mid).1 > RIBBON {
            low = mid
        } else {
            high = mid
        }
    }
    low
}

/// How much of something that comes at beat `a` and is gone at beat `z` is there at beat `b`: it grows in over `over` beats
/// and shrinks away as fast.
pub fn there(b: f64, a: f64, z: f64, over: f64) -> f64 {
    seg(b, a, a + over) * (1.0 - seg(b, z - over, z))
}

/// What a ball in the colour `of` is to be tinted with to look `col`, `k` (0 to 1) of the way.
pub fn dyed(of: V3, col: V3, k: f64) -> V3 {
    std::array::from_fn(|c| lerp(1.0, col[c] / of[c].max(24.0), k))
}

/// Up and down once between beats `a` and `z`.
pub fn hop(b: f64, a: f64, z: f64) -> f64 {
    if b <= a || b >= z { 0.0 } else { bump(seg(b, a, z)) }
}
