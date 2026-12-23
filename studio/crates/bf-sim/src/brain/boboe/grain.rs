//! BASS OBOE's low-HP special, THE LAST GRAIN (nine beats, once a fight): the clock stops. Old Saturn's two hands
//! bring the halves of an hourglass in over the ropes and close it round the enemy; the years that lie on the canvas
//! rise into it, turn to gold and pour on the enemy's head; the hands turn the glass over, and the enemy corks its
//! neck with all that sand on top of it. The fighter swings its whole instrument at the glass: nothing, a 0. Silence.
//! One old finger taps the lid, one last grain falls, the glass cracks, and everything comes down.
//!
//! **The enemy** is held from the first step to [`FREE`]: it coasts from where it was to its place in the lower bulb,
//! goes round with the glass and is shot out down the ring at the burst, away from the fighter. Dazed all the while,
//! it starts nothing. Nothing before the burst can beat it: what would is held back at [`LAST_HP`]. **The fighter**
//! only takes three steps to its place beside the glass, on the side of the ring it is on ([`Grain::side`]), and the
//! whole move is mirrored with it.
//!
//! The glass's axis lies down the screen (Z), its middle over the ring's; `a` is along it from the first upper lid
//! (-) to the first lower one (+), `b` across it. All times are quarters of a beat from the start.
//!
//! Events (all of fighter `k`; places in the ring's axes):
//! - `bog_start` (seconds of a quarter, the fighter's side -1 left or 1 right, the enemy's x, y, the fighter's x, y, 1
//!   if the hands have just clapped shut or 0): the tick stops, the two hands come in, the dust rises;
//! - `bog_meet` (the enemy's x, y): the halves meet;
//! - `bog_pour` (seconds): the sand runs, and stops by itself;
//! - `bog_turn` (seconds, the way it turns, 1 clockwise on the screen): the glass is lifted and turned over;
//! - `bog_cork` (the enemy's x, y): it is set down, the enemy stuck in its neck;
//! - `bog_raise` (seconds until the blow): the fighter lifts the instrument over its head;
//! - `bog_tink` (where the bell touches x, y): the blow, which does nothing: 0;
//! - `bog_finger` (seconds until the tap): the upper hand raises its index finger;
//! - `bog_tap`: it taps the lid, once;
//! - `bog_fall` (seconds): the one grain falls;
//! - `bog_tick`: it lands;
//! - `bog_crack` (seconds): the glass cracks, from the neck to both lids, faster and faster;
//! - `bog_burst` (the enemy's x, y, 1 if it hurt): it breaks;
//! - `bog_free` (the enemy's x, y, its way x, y, its speed): the enemy is shot out;
//! - `bog_end` (0 done, 1 broken off; the quarter it came to).
//!
//! Hits: `sandfall` (four), `cork`, `last_grain`.

use bf_core::dmath::{self, PI};

use super::{TUNE, carry, clamp, driven, from_screen, fv, iv, release, seize, to_screen, walk};
use crate::fight::{Fight, rewinding};
use crate::geom::{self, V2};

// ------------------------------------------------------------------ the balance

/// Damage before the fighter's own scale, in points of 100: each of the four while the sand pours, the enemy stuck in
/// the neck, the burst.
const DMG_SAND: f64 = 3.0 * TUNE;
const DMG_CORK: f64 = 15.0 * TUNE;
const DMG_BURST: f64 = 92.0 * TUNE;
/// The health the enemy keeps until the burst, whatever hits it before.
const LAST_HP: f64 = 0.1;

// ------------------------------------------------------------------ the times (the picture has them too: keep in sync
// with `bf-content/src/fighters/bass_oboe/hourglass.rs`)

/// In quarters of a beat: the halves meet; the sand runs from, to; the turn from, to; the instrument goes up; the blow;
/// the finger goes up; the tap; the grain lets go, lands; the cracks; the burst; the enemy is let go; the end.
pub const MEET: f64 = 4.0;
pub const POUR: [f64; 2] = [4.6, 10.0];
pub const TURN: [f64; 2] = [10.5, 16.0];
pub const RAISE: f64 = 16.6;
pub const TINK: f64 = 20.0;
pub const FINGER: f64 = 21.2;
pub const TAP: f64 = 24.0;
pub const FALL: [f64; 2] = [24.3, 28.0];
pub const CRACK: f64 = 28.1;
pub const BURST: f64 = 32.0;
pub const FREE: f64 = 33.2;
pub const END: f64 = 36.0;
/// When each of the sand's four hits comes.
const SAND: [f64; 4] = [6.0, 7.0, 8.0, 9.0];
/// The enemy is in its place by then.
const THERE: f64 = 2.6;

// ------------------------------------------------------------------ the places

/// Where the enemy is along the glass: in the lower bulb, as the turn ends, as the cork.
const IN_BULB: f64 = 1.52;
const NEAR_NECK: f64 = 0.62;
const IN_NECK: f64 = 0.40;
/// How far off the axis the sand under it carries it while the glass lies on its side.
const RIDES: f64 = 0.52;
/// The turn: it leans the wrong way first, then goes too far, by so many degrees.
const LEAN: f64 = 7.0;
/// Where the fighter stands: off the glass's middle to its side, and down the screen.
const BESIDE: V2 = [2.5, 0.05];
/// Its three steps land then.
const STEPS: [f64; 3] = [1.2, 2.4, 3.6];
/// Further off its place than this (knocked there) it steps back.
const ASTRAY: f64 = 0.25;
/// The enemy flies out down the screen at this speed, and this far to the side (away from the fighter) for each unit
/// down.
const SHOT: f64 = 10.5;
const ASIDE: f64 = 0.36;
/// The fastest it may still go as it is taken hold of.
const COAST: f64 = 8.5;

fn smooth(u: f64) -> f64 {
    let u = clamp(u, 0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// How far the glass is turned over at quarter `q`, in degrees.
pub fn turned(q: f64) -> f64 {
    let [t0, t1] = TURN;
    if q < t0 {
        0.0
    } else if q < t0 + 1.0 {
        -LEAN * smooth(q - t0)
    } else if q < t1 - 0.6 {
        let x = (q - t0 - 1.0) / (t1 - 1.6 - t0);
        -LEAN + (180.0 + 2.0 * LEAN) * (0.75 * smooth(x) + 0.25 * dmath::pow(x, 2.2))
    } else {
        180.0 + LEAN * (1.0 - smooth((q - t1 + 0.6) / 0.6))
    }
}

/// Where the enemy is in the glass at quarter `q`: along it and across it, for a turn the way of `side`.
fn in_glass(q: f64, side: f64) -> [f64; 2] {
    if q < TURN[1] {
        let th = turned(q);
        let x = clamp((th - 62.0) / 108.0, 0.0, 1.0);
        let a = IN_BULB - (IN_BULB - NEAR_NECK) * dmath::pow(x, 1.5);
        let b = -RIDES * dmath::sin(th.max(0.0) * PI / 180.0) * (1.0 - 0.5 * x);
        [a, side * b]
    } else {
        // it is stuck, and swings to rest
        let u = q - TURN[1];
        [IN_NECK + 0.05 * dmath::exp(-1.1 * u) * dmath::cos(4.4 * u), 0.0]
    }
}

/// Where that is in the ring.
fn place(q: f64, side: f64) -> V2 {
    let [a, b] = in_glass(q, side);
    let th = side * turned(q) * PI / 180.0;
    let (s, c) = (dmath::sin(th), dmath::cos(th));
    from_screen(b * c - a * s, b * s + a * c)
}

/// A THE LAST GRAIN under way.
#[derive(Clone, Debug)]
pub struct Grain {
    t0: f64,
    /// The seconds of a quarter.
    quarter: f64,
    /// The side of the glass the fighter stands on: -1 left on the screen, 1 right.
    pub side: f64,
    /// Where the enemy was taken, and how it flew.
    from: V2,
    v: V2,
    /// Whether the hold on the enemy is ours.
    seized: bool,
    /// The steps taken, and the moments that have come ([`MOMENTS`]).
    steps: usize,
    done: usize,
}

/// What comes when, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum What {
    Meet,
    Pour,
    Sand,
    Turn,
    Cork,
    Raise,
    Tink,
    Finger,
    Tap,
    Fall,
    Tick,
    Crack,
    Burst,
    Free,
    End,
}

const MOMENTS: [(f64, What); 18] = [
    (MEET, What::Meet),
    (POUR[0], What::Pour),
    (SAND[0], What::Sand),
    (SAND[1], What::Sand),
    (SAND[2], What::Sand),
    (SAND[3], What::Sand),
    (TURN[0], What::Turn),
    (TURN[1], What::Cork),
    (RAISE, What::Raise),
    (TINK, What::Tink),
    (FINGER, What::Finger),
    (TAP, What::Tap),
    (FALL[0], What::Fall),
    (FALL[1], What::Tick),
    (CRACK, What::Crack),
    (BURST, What::Burst),
    (FREE, What::Free),
    (END, What::End),
];

/// Whether it would rather wait for a better beat: never, it is the fighter's last chance.
pub fn waits(f: &Fight, k: usize) -> bool {
    let _ = (f, k);
    false
}

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (me, foe) = (f.balls[k].p, f.balls[o].p);
    let x = to_screen(me)[0];
    let side = if x.abs() > 0.3 {
        x.signum()
    } else {
        // in the middle: the side the enemy is not on
        -1f64.copysign(to_screen(foe)[0])
    };
    let v = f.balls[o].v;
    let fast = geom::norm(v);
    let quarter = f.rules.beat / 4.0;
    let clapped = super::closing::clapped(f, k);
    let seized = !driven(f, o);
    f.brain.boboe[k].grain = Some(Grain {
        t0: f.t,
        quarter,
        side,
        from: foe,
        v: geom::scale(v, (COAST / fast.max(1e-9)).min(1.0)),
        seized,
        steps: 0,
        done: 0,
    });
    let data = vec![
        fv(quarter),
        fv(side),
        fv(foe[0]),
        fv(foe[1]),
        fv(me[0]),
        fv(me[1]),
        iv(i64::from(clapped)),
    ];
    f.ev("bog_start", k as i64, data);
    if seized {
        seize(f, o);
    }
}

/// Whether something else has taken the enemy or the fighter: then it is over.
fn broken(f: &Fight, k: usize, q: f64) -> bool {
    let o = 1 - k;
    let me = &f.balls[k];
    let ours = me.held || me.grabbed || me.pinned || me.smashed > 0.0 || rewinding(f, k);
    ours || (q < FREE && (driven(f, o) || !f.balls[o].held))
}

/// Its step.
pub fn step(f: &mut Fight, k: usize, dt: f64) {
    let _ = dt;
    let Some(mut s) = f.brain.boboe[k].grain.take() else {
        return;
    };
    let o = 1 - k;
    let q = (f.t - s.t0) / s.quarter;
    if f.winner.is_some() || broken(f, k, q) {
        if s.seized && s.holds() {
            f.balls[o].held = false;
        }
        f.ev("bog_end", k as i64, vec![iv(1), fv(q)]);
        return;
    }
    if s.holds() {
        let p = s.foe(f, o, q);
        carry(f, o, p, true);
    }
    s.stand(f, k, q);
    while s.done < MOMENTS.len() && q + 1e-6 >= MOMENTS[s.done].0 {
        let what = MOMENTS[s.done].1;
        s.done += 1;
        if s.comes(f, k, what) {
            return;
        }
    }
    f.brain.boboe[k].grain = Some(s);
}

impl Grain {
    /// Whether it still has hold of the enemy.
    fn holds(&self) -> bool {
        MOMENTS[..self.done].iter().all(|m| m.1 != What::Free)
    }

    /// Where the enemy is at quarter `q`: it coasts into its place, then goes with the glass.
    fn foe(&self, f: &Fight, o: usize, q: f64) -> V2 {
        if q >= THERE {
            return place(q, self.side);
        }
        let u = q / THERE;
        let to = from_screen(0.0, IN_BULB);
        let e = smooth(u);
        let coast = u * (1.0 - u) * (1.0 - u) * THERE * self.quarter;
        let p = geom::add(self.from, geom::scale(geom::sub(to, self.from), e));
        let p = geom::add(p, geom::scale(self.v, coast));
        let lim = f.rules.a - crate::fight::radius(f, o);
        [clamp(p[0], -lim, lim), clamp(p[1], -lim, lim)]
    }

    /// The fighter's steps to its place, each like a second hand's; knocked off it before the blow, it steps back.
    fn stand(&mut self, f: &mut Fight, k: usize, q: f64) {
        if !super::steady(f, k) || f.brain.boboe[k].walk.is_some() || q > END - 1.0 {
            return;
        }
        let secs = super::STEP_SECS;
        let there = from_screen(self.side * BESIDE[0], BESIDE[1]);
        let me = f.balls[k].p;
        let way = geom::sub(there, me);
        if let Some(&land) = STEPS.get(self.steps) {
            if (land - q) * self.quarter <= secs {
                let share = 1.0 / (STEPS.len() - self.steps) as f64;
                self.steps += 1;
                walk(f, k, geom::add(me, geom::scale(way, share)), secs);
            }
        } else if geom::norm(way) > ASTRAY {
            walk(f, k, there, secs);
        }
    }

    /// A moment comes. True when it was the last.
    fn comes(&self, f: &mut Fight, k: usize, what: What) -> bool {
        let o = 1 - k;
        let at = f.balls[o].p;
        let who = k as i64;
        let long = |a: f64, b: f64| fv((b - a) * self.quarter);
        match what {
            What::Meet => f.ev("bog_meet", who, vec![fv(at[0]), fv(at[1])]),
            What::Pour => f.ev("bog_pour", who, vec![long(POUR[0], POUR[1])]),
            What::Sand => {
                spared(f, k, DMG_SAND, "sandfall", at);
            }
            What::Turn => f.ev("bog_turn", who, vec![long(TURN[0], TURN[1]), fv(self.side)]),
            What::Cork => {
                f.ev("bog_cork", who, vec![fv(at[0]), fv(at[1])]);
                spared(f, k, DMG_CORK, "cork", at);
            }
            What::Raise => f.ev("bog_raise", who, vec![long(RAISE, TINK)]),
            What::Tink => {
                let p = from_screen(self.side * 0.6, 0.0);
                f.ev("bog_tink", who, vec![fv(p[0]), fv(p[1])]);
            }
            What::Finger => f.ev("bog_finger", who, vec![long(FINGER, TAP)]),
            What::Tap => f.ev("bog_tap", who, vec![]),
            What::Fall => f.ev("bog_fall", who, vec![long(FALL[0], FALL[1])]),
            What::Tick => f.ev("bog_tick", who, vec![]),
            What::Crack => f.ev("bog_crack", who, vec![long(CRACK, BURST)]),
            What::Burst => {
                let dmg = super::rolled(f, DMG_BURST);
                let hurt = f.damage(k, o, dmg, "last_grain", at, 0);
                let data = vec![fv(at[0]), fv(at[1]), iv(i64::from(hurt))];
                f.ev("bog_burst", who, data);
            }
            What::Free => {
                let way = from_screen(-self.side * ASIDE, 1.0);
                let way = geom::scale(way, 1.0 / geom::norm(way));
                let data = vec![fv(at[0]), fv(at[1]), fv(way[0]), fv(way[1]), fv(SHOT)];
                f.ev("bog_free", who, data);
                release(f, o, way, SHOT);
            }
            What::End => {
                f.ev("bog_end", who, vec![iv(0), fv(END)]);
                return true;
            }
        }
        false
    }
}

/// A hit before the burst: it never beats the enemy, which keeps [`LAST_HP`].
fn spared(f: &mut Fight, k: usize, dmg: f64, how: &str, at: V2) {
    let o = 1 - k;
    let b = &f.balls[o];
    let side = f.rules.dmg_side.map_or(1.0, |s| s[k]);
    let guard = if b.resting { b.guard } else { 1.0 };
    let scale = f.rules.dmg_scale * side * guard;
    let most = (b.hp - LAST_HP).max(0.0) / scale.max(1e-9);
    if most > 0.0 {
        f.damage(k, o, dmg.min(most), how, at, 0);
    }
}

#[cfg(test)]
mod tests;
