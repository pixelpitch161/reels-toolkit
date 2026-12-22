//! BASS OBOE's level 3 special, HAPPY RETURNS: a birthday cake heaves up under the enemy, with a candle for every ten
//! years of its age, and it lands in the icing ([`SPLAT`]). The fighter goes to its mark beside the cake, breathes in
//! through its bell and blows the candles out ([`OUT`]). Dark; the smoke hangs over the cake. Then a spark runs back
//! along it, every wick lights at once ([`RELIGHT`]) and all of them are one fire ([`FIRE`]), which carries the enemy
//! off, straight away from the fighter, into the ropes ([`ROPES`]).
//!
//! The cake stands where the enemy was, but never so near the ropes that it would touch them or that the fighter would
//! have no room beside it. The enemy is held and dazed from the first step until the fire throws it into the ropes. If
//! something else takes the enemy or the fighter meanwhile, it lets go and the cake goes down at once.
//!
//! All times are quarters of a beat from the start. Events: `bor_start` (the cake's middle x, y; the side of the screen
//! the fighter blows from, 1 right, -1 left; the enemy's age; how many candles; the fighter's mark x, y; where the fire
//! meets the ropes x, y; where the enemy was x, y); `bor_cake` (1 if it hurt; the age it is now, which the cake says);
//! `bor_fire` (1 if it hurt); `bor_end` (0 it is over, 1 broken off, 2 it killed). Hits: `cake`, `candles`.
//! What only the picture and the sound need of the times is in `bass_oboe/returns.rs` (keep in sync).

use super::{X, age, carry, driven, fv, hindered, iv, release, seize, to_screen, walk};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// Quarter beats from the start: the enemy lands in the cake; the candles are out; they light again; the one fire;
/// the enemy is thrown into the ropes; all of it is over.
pub const SPLAT: f64 = 4.0;
pub const OUT: f64 = 14.0;
pub const RELIGHT: f64 = 18.0;
pub const FIRE: f64 = 20.0;
pub const ROPES: f64 = 24.0;
pub const END: f64 = 28.0;
/// The fire lets go of the enemy so much before the ropes: the last bit it flies.
const THROW: f64 = 0.4;
/// The cake's middle is never further out than this on either of the ring's axes.
pub const CAKE: f64 = 0.69;
/// The fighter's mark is so far from the cake's middle, and it has so many quarters to get there.
pub const MARK: f64 = 2.42;
const GOES: f64 = 2.4;
/// The heat makes it flinch: how far, in units.
const FLINCH: f64 = 0.16;
/// How fast the enemy flies into the ropes at least.
const FLIES: f64 = 7.5;
/// Fewest and most candles.
pub const CANDLES: [i64; 2] = [4, 9];
/// Damage.
const DMG_CAKE: f64 = 9.0 * super::TUNE;
const DMG_FIRE: f64 = 40.0 * super::TUNE;

/// A HAPPY RETURNS under way.
#[derive(Clone, Debug)]
pub struct Returns {
    t0: f64,
    /// The cake's middle, the way the fire goes, where the enemy was, and how far it is to the ropes.
    cake: V2,
    way: V2,
    from: V2,
    run: f64,
    /// The fighter's mark.
    mark: V2,
    /// Whether the enemy has landed in the cake, whether it burns, whether the fire has thrown it.
    splat: bool,
    fire: bool,
    thrown: bool,
}

/// How many candles an enemy of `age` gets.
pub fn candles(age: f64) -> i64 {
    ((age / 10.0).ceil() as i64).clamp(CANDLES[0], CANDLES[1])
}

/// How far a ball that starts at `p` goes along the unit `way` until it is `lim` out on one of the ring's axes.
fn reach(p: V2, way: V2, lim: f64) -> f64 {
    let one = |p: f64, w: f64| {
        if w.abs() < 1e-9 {
            f64::INFINITY
        } else {
            (lim * w.signum() - p) / w
        }
    };
    one(p[0], way[0]).min(one(p[1], way[1])).max(0.0)
}

/// Whether it would rather wait for a better beat: never.
pub fn waits(_f: &Fight, _k: usize) -> bool {
    false
}

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let q = f.rules.beat / 4.0;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let cake = foe.map(|v| v.clamp(-CAKE, CAKE));
    // it blows from the side it is on; from the nearer ropes when it is right above or below
    let (dx, cx) = (to_screen(geom::sub(me, cake))[0], to_screen(cake)[0]);
    let side = if dx.abs() > 0.3 { dx } else { cx }.signum();
    let way = geom::scale(X, -side);
    let lim = f.rules.a - radius(f, k) - 1e-3;
    let mark = geom::add(cake, geom::scale(way, -MARK)).map(|v| v.clamp(-lim, lim));
    let run = reach(cake, way, f.rules.a - radius(f, o) - 0.05);
    let ropes = geom::add(cake, geom::scale(way, reach(cake, way, f.rules.a)));
    let years = age(f, o);
    seize(f, o);
    walk(f, k, mark, GOES * q);
    let mut data: Vec<_> = cake.map(fv).into();
    data.extend([iv(side as i64), fv(years), iv(candles(years))]);
    data.extend([mark, ropes, foe].into_iter().flatten().map(fv));
    f.ev("bor_start", k as i64, data);
    f.brain.boboe[k].returns = Some(Returns {
        t0: f.t,
        cake,
        way,
        from: foe,
        run,
        mark,
        splat: false,
        fire: false,
        thrown: false,
    });
}

/// Its step.
pub fn step(f: &mut Fight, k: usize, _dt: f64) {
    let Some(mut s) = f.brain.boboe[k].returns.take() else {
        return;
    };
    match s.step(f, k) {
        None => f.brain.boboe[k].returns = Some(s),
        Some(why) => f.ev("bor_end", k as i64, vec![iv(why)]),
    }
}

impl Returns {
    /// Its step; why it is over, once it is.
    fn step(&mut self, f: &mut Fight, k: usize) -> Option<i64> {
        let o = 1 - k;
        let q = 4.0 * (f.t - self.t0) / f.rules.beat + 1e-6;
        if f.winner.is_some() {
            return Some(2);
        }
        if !self.thrown && (hindered(f, k) || driven(f, o)) {
            // (what has the enemy keeps it; else it drops where it is)
            if !driven(f, o) {
                release(f, o, self.way, f.rules.v);
            }
            return Some(1);
        }
        if q >= SPLAT && !self.splat {
            self.splat = true;
            let hurt = f.damage(k, o, DMG_CAKE, "cake", self.cake, 0);
            let years = age(f, o);
            f.ev("bor_cake", k as i64, vec![iv(i64::from(hurt)), fv(years)]);
        }
        if q >= FIRE && !self.fire && f.winner.is_none() {
            self.fire = true;
            let hurt = f.damage(k, o, DMG_FIRE, "candles", self.cake, 0);
            f.ev("bor_fire", k as i64, vec![iv(i64::from(hurt))]);
        }
        if f.winner.is_some() {
            return Some(2);
        }
        if !self.thrown {
            carry(f, o, self.rides(q), true);
            if q >= ROPES - THROW {
                self.thrown = true;
                release(
                    f,
                    o,
                    self.way,
                    (self.run / (f.rules.beat * (ROPES - FIRE) / 4.0)).max(FLIES),
                );
            }
        }
        if (RELIGHT..FIRE).contains(&q) {
            // it starts back from the wall of heat, and comes back to its mark
            let u = (q - RELIGHT) / (FIRE - RELIGHT);
            let back = FLINCH * 6.75 * u * (1.0 - u) * (1.0 - u);
            f.balls[k].p = geom::add(self.mark, geom::scale(self.way, -back)).map(|v| {
                let lim = f.rules.a - radius(f, k) - 1e-3;
                v.clamp(-lim, lim)
            });
        }
        (q >= END).then_some(0)
    }

    /// Where the held enemy is at quarter `q`: tossed onto the cake's middle, then carried off by the fire.
    fn rides(&self, q: f64) -> V2 {
        if q < FIRE {
            let u = (q / SPLAT).clamp(0.0, 1.0);
            return geom::add(self.from, geom::scale(geom::sub(self.cake, self.from), u * (2.0 - u)));
        }
        // the fire takes it at once and is a little slower at the ropes
        let u = ((q - FIRE) / (ROPES - FIRE)).clamp(0.0, 1.0);
        geom::add(self.cake, geom::scale(self.way, self.run * u * (1.25 - 0.25 * u)))
    }
}

#[cfg(test)]
mod tests;
