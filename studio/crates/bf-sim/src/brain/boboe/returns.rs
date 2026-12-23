//! BASS OBOE's level 3 special, HAPPY RETURNS: a birthday cake heaves up under the enemy, with a candle for every ten
//! years of its age, and it lands in the icing ([`SPLAT`]). The fighter goes to its mark beside the cake, breathes in
//! through its bell and blows the candles out ([`OUT`]). Dark; the smoke hangs over the cake. Then a spark runs back
//! along it, every wick lights at once ([`RELIGHT`]) and all of them are one fire ([`FIRE`]), which carries the enemy
//! off, straight away from the fighter, into the ropes ([`ROPES`]).
//!
//! The cake stands near where the enemy was, but never so near the ropes that it would touch them or that the fighter
//! and its instrument would have no room beside it. The enemy is held and dazed from the first step until the fire throws it into the ropes. If
//! something else takes the enemy or the fighter meanwhile, it lets go and the cake goes down at once.
//!
//! All times are quarters of a beat from the start. Events: `bor_start` (the cake's middle x, y; the side of the screen
//! the fighter blows from, 1 right, -1 left; the enemy's age; how many candles; the fighter's mark x, y; where the fire
//! meets the ropes x, y; where the enemy was x, y); `bor_cake` (1 if it hurt; the age it is now, which the cake says);
//! `bor_fire` (1 if it hurt); `bor_end` (0 it is over, 1 broken off; none when it kills, the fight ends there). Hits: `cake`, `candles`.
//! What only the picture and the sound need of the times is in `bass_oboe/returns.rs` (keep in sync).

use super::{X, age, carry, driven, from_screen, fv, hindered, iv, release, seize, to_screen, walk};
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
/// The cake's middle is so far from the ring's on the side away from the fighter (least and most), and never further
/// than this up or down the screen.
pub const CAKE: V2 = [0.15, 0.55];
pub const CAKE_Z: f64 = 0.9;
/// The fighter's mark is so far to the side of the cake's middle and up the screen, and it has so many quarters to get
/// there.
pub const MARK: V2 = [2.65, 0.5];
const GOES: f64 = 2.4;
/// The heat makes it flinch: how far, in units.
const FLINCH: f64 = 0.16;
/// How fast the enemy flies into the ropes at least.
const FLIES: f64 = 7.5;
/// Fewest and most candles.
pub const CANDLES: [i64; 2] = [4, 9];
/// Damage: the landing in the cake, the one fire.
const DMG_CAKE: f64 = 10.0 * super::TUNE;
const DMG_FIRE: f64 = 62.0 * super::TUNE;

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
    // it blows from the side it is on; from the nearer ropes when it is right above or below
    let (at, dx) = (to_screen(foe), to_screen(geom::sub(me, foe))[0]);
    let side = if dx.abs() > 0.3 { dx } else { at[0] }.signum();
    let at = [
        -side * (-side * at[0]).clamp(CAKE[0], CAKE[1]),
        at[1].clamp(-CAKE_Z, CAKE_Z),
    ];
    let cake = from_screen(at[0], at[1]);
    let way = geom::scale(X, -side);
    // (the ring is a square on its corner: far out to the side there is less room up and down)
    let lim = f.rules.a - radius(f, k) - 1e-3;
    let x = at[0] + side * MARK[0];
    let room = (lim * std::f64::consts::SQRT_2 - x.abs()).max(0.0);
    let mark = from_screen(x, (at[1] - MARK[1]).clamp(-room, room));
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
        if q >= FIRE && !self.fire {
            self.fire = true;
            let dmg = super::rolled(f, DMG_FIRE);
            let hurt = f.damage(k, o, dmg, "candles", self.cake, 0);
            f.ev("bor_fire", k as i64, vec![iv(i64::from(hurt))]);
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
        if (GOES..ROPES).contains(&q) {
            // it stands at its mark; it only starts back from the wall of heat, and comes back
            let u = ((q - RELIGHT) / (FIRE - RELIGHT)).clamp(0.0, 1.0);
            let back = FLINCH * 6.75 * u * (1.0 - u) * (1.0 - u);
            let lim = f.rules.a - radius(f, k) - 1e-3;
            f.balls[k].p = geom::add(self.mark, geom::scale(self.way, -back)).map(|v| v.clamp(-lim, lim));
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
