//! Its low special, BIG LAMP, sixteen beats, once: the lights go out and the moon comes up over the top post. The moth looks at it
//! ([`LOOKS`]), flies up to it, smaller and smaller, and lands on it with a tiny tonk ([`UP`]). Its shadow fills the ring: two
//! wings, two eyespots of light. At every tonk up there ([`TONKS`]) one of the shadow's wings lifts off the floor, on the enemy's
//! side, and slaps down ([`SLABS`]) and throws it to the other wing; in an eyespot nothing reaches it. Then both wings
//! ([`CLAP`]). The moon tilts ([`TILT`]): there is a cord on it. It falls ([`FALLS`]), and lands on the enemy ([`CRASH`]). The moth hugs what is
//! left of it. CLICK ([`OUT`]).
//!
//! Nothing can hit the moth while it is up there ([`super::gone`]); on its way it takes half.
//!
//! Events: `fhc_start` (when, the beat), `fhc_up` (when it is up), `fhc_tonk` (which, the side -1 or 1), `fhc_slab` (x, y, hit, side), `fhc_clap` (x, y, hit),
//! `fhc_tilt`, `fhc_crash` (x, y, hit), `fhc_hug`, `fhc_end`. Hits: `slab`, `clap`, `lamp`, `rope_slam`.

use bf_core::dmath::{self, PI};

use super::{
    TUNE, U2, V2, carry_me, clamp, fly, free, fv, gripped, inside, iv, lerp, mix, on_beat, release, roll, seen_at,
    set_down, smooth, soft_blow, take, unhand, unit,
};
use crate::fight::{Fight, radius};
use crate::geom;

/// Beats from the start.
pub const LOOKS: f64 = 1.5;
pub const UP: f64 = 4.0;
pub const TONKS: [f64; 3] = [5.0, 7.0, 9.0];
pub const SLABS: [f64; 3] = [6.0, 8.0, 10.0];
pub const CLAP: f64 = 11.0;
pub const TILT: f64 = 12.0;
pub const FALLS: f64 = 13.0;
pub const CRASH: f64 = 14.0;
pub const OUT: f64 = 15.5;
const END: f64 = 16.0;
/// The shadow's eyespots, on the screen, and how big: whoever is in one is not hit.
pub const EYE: [f64; 2] = [1.75, 0.1];
pub const EYE_R: f64 = 0.55;

const DMG_SLAB: f64 = 2.4;
const DMG_CLAP: f64 = 3.8;
const DMG_CRASH: f64 = 6.6;

/// A BIG LAMP under way.
#[derive(Clone, Copy, Debug)]
pub struct Moon {
    t0: f64,
    force: f64,
    was: V2,
    /// The side of the wing that is up.
    side: f64,
    up: bool,
    tonks: usize,
    slabs: usize,
    clapped: bool,
    tilted: bool,
    crashed: bool,
    hugged: bool,
    /// Where the lamp comes down, once it falls.
    at: V2,
}

/// Where the moth is (for the engine) while it sits on the moon: at the top post.
fn top(f: &Fight, k: usize) -> V2 {
    let lim = f.rules.a - radius(f, k);
    [-lim, -lim]
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (on_beat(f, k), f.rules.beat);
    let was = f.balls[k].p;
    let force = roll(f, k);
    f.brain.flugel[k].moon = Some(Moon {
        t0: t,
        force,
        was,
        side: 1.0,
        up: false,
        tonks: 0,
        slabs: 0,
        clapped: false,
        tilted: false,
        crashed: false,
        hugged: false,
        at: [0.0; 2],
    });
    carry_me(f, k, was);
    f.ev("fhc_start", k as i64, vec![fv(t), fv(beat)]);
}

/// What is left of a hit on it while it looks up.
pub(super) fn guard(f: &Fight, k: usize) -> f64 {
    if f.brain.flugel[k].moon.is_some() { 0.5 } else { 1.0 }
}

/// Whether `p` lies in one of the shadow's eyespots.
fn in_eye(p: V2) -> bool {
    [-1.0, 1.0]
        .iter()
        .any(|s| geom::norm(geom::sub(p, seen_at(EYE[0] * s, EYE[1]))) < EYE_R)
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut c) = f.brain.flugel[k].moon else {
        return;
    };
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let b = (t - c.t0) / beat + 1e-6;
    let lim = a - radius(f, o);
    let foe = f.balls[o].p;

    // the moth
    if b < LOOKS {
        carry_me(f, k, c.was);
        f.brain.flugel[k].me_z = 0.0;
        f.brain.flugel[k].wings = 0.0;
    } else if b < UP {
        let u = clamp((b - LOOKS) / (UP - LOOKS), 0.0, 1.0);
        carry_me(f, k, lerp(c.was, top(f, k), smooth(u)));
        let s = &mut f.brain.flugel[k];
        s.me_z = 6.0 * u * u;
        s.wings = 0.0;
        s.gone = u > 0.35;
    } else if b < CRASH {
        carry_me(f, k, top(f, k));
        let s = &mut f.brain.flugel[k];
        s.gone = true;
        s.me_z = 6.0;
        if !c.up {
            c.up = true;
            f.ev("fhc_up", k as i64, vec![fv(c.t0 + UP * beat)]);
        }
    } else {
        // down with it, wings round it
        let s = &mut f.brain.flugel[k];
        s.gone = b < CRASH + 0.2;
        s.me_z = 0.0;
        s.wings = 0.7;
        let me = inside(geom::add(c.at, seen_at(0.0, -0.3)), a - radius(f, k));
        f.balls[k].p = if c.crashed { f.balls[k].p } else { me };
        carry_me(f, k, me);
        if !c.hugged && b >= CRASH + 0.5 {
            c.hugged = true;
            f.ev("fhc_hug", k as i64, vec![]);
        }
    }

    // the shadow's wings
    if c.tonks < TONKS.len() && b >= TONKS[c.tonks] {
        c.tonks += 1;
        let x = geom::dot(foe, U2);
        c.side = if x >= 0.0 { 1.0 } else { -1.0 };
        f.ev("fhc_tonk", k as i64, vec![iv(c.tonks as i64), fv(c.side)]);
    }
    if c.slabs < SLABS.len() && b >= SLABS[c.slabs] {
        c.slabs += 1;
        let x = geom::dot(foe, U2) * c.side;
        let under = x > -0.2 && !in_eye(foe) && !gripped(f, o);
        let hit = under && soft_blow(f, k, foe, DMG_SLAB * c.force, "slab");
        f.ev(
            "fhc_slab",
            k as i64,
            vec![fv(foe[0]), fv(foe[1]), iv(i64::from(hit)), fv(c.side)],
        );
        if hit && free(f, k) {
            // over to the other wing
            let y = f.rng.uniform(-0.7, 0.7);
            let to = inside(seen_at(-c.side * f.rng.uniform(1.0, 2.2), y), lim);
            let way = (0..=40).map(|i| lerp(foe, to, f64::from(i) / 40.0)).collect();
            f.brain.flugel[k].does = 3;
            fly(f, k, way, Vec::new(), 1.1, 0.0, 1.1, true, false);
        }
    }
    if b >= CLAP && !c.clapped {
        c.clapped = true;
        let can = free(f, k);
        let hit = can && soft_blow(f, k, foe, DMG_CLAP * c.force, "clap");
        f.ev("fhc_clap", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(i64::from(hit))]);
        if hit {
            unhand(f, k);
            take(f, k, foe);
        }
        c.was = foe;
    }
    if c.clapped && !c.crashed && f.brain.flugel[k].foe.is_some() {
        if gripped(f, o) {
            release(f, k, geom::scale(foe, -1.0), 0.0);
        } else {
            // flat on its back, looking up; a little nearer to the middle, so that everybody sees it
            let to = inside(c.was, 1.3);
            let u = smooth((b - CLAP) / 1.2);
            take(f, k, lerp(c.was, to, u));
            f.brain.flugel[k].does = 11;
        }
    }
    if b >= TILT && !c.tilted {
        c.tilted = true;
        f.ev(
            "fhc_tilt",
            k as i64,
            vec![fv(c.t0 + FALLS * beat), fv(c.t0 + CRASH * beat)],
        );
    }
    if b < CRASH {
        // it will come down on the enemy, wherever that is; the last half beat it cannot change its mind
        if b < CRASH - 0.5 {
            c.at = inside(foe, lim);
        }
    } else if !c.crashed {
        c.crashed = true;
        let near = geom::norm(geom::sub(foe, c.at)) < 1.25;
        let hit = near && f.damage(k, o, DMG_CRASH * c.force * TUNE, "lamp", c.at, 0);
        f.ev(
            "fhc_crash",
            k as i64,
            vec![fv(c.at[0]), fv(c.at[1]), iv(i64::from(hit))],
        );
        if hit && free(f, k) {
            // out from under it, toward the camera if there is room
            let mut u = seen_at(f.rng.uniform(-0.8, 0.8), 1.0);
            if geom::dot(foe, seen_at(0.0, 1.0)) > 1.4 {
                u = seen_at(if geom::dot(foe, U2) > 0.0 { -1.0 } else { 1.0 }, 0.15);
            }
            let u = unit(u);
            let to = inside(geom::add(foe, geom::scale(u, 2.1)), lim);
            let way = (0..=40).map(|i| lerp(foe, to, f64::from(i) / 40.0)).collect::<Vec<_>>();
            f.brain.flugel[k].does = 3;
            fly(f, k, way, Vec::new(), 1.3, 0.0, 0.7, false, false);
        } else {
            release(f, k, geom::scale(foe, -1.0), 0.3);
        }
    }
    if (UP..CRASH).contains(&b) {
        // the ring is dark: whoever is in it feels its way
        let e = &mut f.balls[o];
        if e.slow <= 0.05 && !e.carried {
            e.slow = 0.08;
            e.slow_mult = mix(0.8, 0.7, dmath::sin(PI * clamp((b - UP) / 10.0, 0.0, 1.0)));
        }
    }
    if b >= END {
        set_down(f, k);
        let s = &mut f.brain.flugel[k];
        s.moon = None;
        s.t_free = t;
        f.ev("fhc_end", k as i64, vec![]);
        return;
    }
    f.brain.flugel[k].moon = Some(c);
}
