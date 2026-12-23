//! Its second special, GLOW UP, eight and a half beats: it laps the enemy twice with silk ([`SHUT`]: a cocoon), which splits
//! ([`HATCH`]): the enemy has small wings and feelers of its own. A violet bug zapper comes down on its chain ([`LAMP`]), and both hang
//! in the air side by side and stare at it. The enemy is there first ([`BZZT`]); it drops ([`THUD`]); the moth looks at it, and at
//! the zapper, and goes in anyway ([`TOO`]).
//!
//! The enemy keeps the feelers. The second time there is no cocoon: it begins at the hatching, in the bar's own time.
//!
//! If the enemy cannot be taken hold of, a corner post hatches wings.
//!
//! Events: `fhb_start` (when beat 0 is, the beat, which one, the beat it begins at), `fhb_cocoon` (x, y), `fhb_hatch` (x, y), `fhb_lamp` (x, y of the place
//! under it), `fhb_bzzt` (x, y, until when), `fhb_thud` (x, y), `fhb_too` (x, y), `fhb_post` (x, y), `fhb_end` (1 if it was whole). Hits: `hatch`,
//! `bzzt`, `thud`.

use bf_core::dmath::{self, PI, TAU};

use super::{
    U2, V2, angle, carry_me, clamp, dirv, free, fv, inside, iv, lerp, mix, on_beat, release, roll, seen_at, set_down,
    smooth, soft_blow, take, unhand,
};
use crate::fight::{Fight, radius};
use crate::geom;

/// Beats from the start.
pub const TIED: f64 = 0.75;
pub const SHUT: f64 = 2.0;
pub const HATCH: f64 = 3.0;
pub const LAMP: f64 = 3.5;
pub const THERE: f64 = 4.4;
pub const BZZT: f64 = 6.0;
pub const DROP: f64 = 6.75;
pub const THUD: f64 = 7.0;
pub const TOO: f64 = 7.75;
const END: f64 = 8.5;
/// How high they hang, and how high the zapper does.
pub const HIGH: f64 = 0.95;

const DMG_HATCH: f64 = 0.8;
const DMG_BZZT: f64 = 5.6;
const DMG_THUD: f64 = 1.8;

/// A GLOW UP under way.
#[derive(Clone, Copy, Debug)]
pub struct Glow {
    t0: f64,
    from_beat: f64,
    force: f64,
    /// Which side of the zapper the enemy hangs on.
    side: f64,
    tied: bool,
    shut: bool,
    hatched: bool,
    lamp: bool,
    bzzt: bool,
    thud: bool,
    too: bool,
    post: Option<f64>,
    /// Where the enemy was taken, where it is wrapped, where the moth was at the hatching, and the angle of the first lap.
    from: V2,
    spot: V2,
    was: V2,
    a0: f64,
}

/// Where the zapper hangs (the place under it).
pub fn place() -> V2 {
    seen_at(0.0, -0.35)
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (now, beat) = (on_beat(f, k), f.rules.beat);
    let (me, foe) = (f.balls[k].p, f.balls[1 - k].p);
    let force = roll(f, k);
    let s = &mut f.brain.flugel[k];
    s.glows += 1;
    let n = s.glows;
    let from_beat = if n > 1 { HATCH - 0.5 } else { 0.0 };
    let t0 = now - from_beat * beat;
    s.glow = Some(Glow {
        t0,
        from_beat,
        force,
        side: 1.0,
        tied: false,
        shut: false,
        hatched: false,
        lamp: false,
        bzzt: false,
        thud: false,
        too: false,
        post: None,
        from: foe,
        spot: foe,
        was: me,
        a0: angle(geom::sub(me, foe)),
    });
    f.ev("fhb_start", k as i64, vec![fv(t0), fv(beat), iv(n), fv(from_beat)]);
}

/// It is over.
fn end(f: &mut Fight, k: usize, whole: bool) {
    let p = f.balls[1 - k].p;
    release(f, k, geom::scale(p, -1.0), 0.0);
    set_down(f, k);
    let s = &mut f.brain.flugel[k];
    s.glow = None;
    s.t_free = f.t;
    f.ev("fhb_end", k as i64, vec![iv(i64::from(whole))]);
}

/// Its step.
#[allow(clippy::too_many_lines)]
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut c) = f.brain.flugel[k].glow else {
        return;
    };
    let (t, beat, a) = (f.t, f.rules.beat, f.rules.a);
    let b = (t - c.t0) / beat + 1e-6;
    let lim = a - radius(f, k);
    let foe = f.balls[o].p;
    if let Some(t1) = c.post {
        let me = f.balls[k].p;
        carry_me(f, k, me);
        if t >= t1 {
            end(f, k, false);
        }
        return;
    }

    // it is taken: in the first lap of silk, or as it hatches
    let ties = if c.from_beat > 0.0 { c.from_beat } else { TIED };
    if !c.tied && b >= ties {
        if !free(f, k) {
            c.post = Some(t + 1.5 * beat);
            f.brain.flugel[k].glow = Some(c);
            f.ev(
                "fhb_post",
                k as i64,
                vec![fv(a.copysign(foe[0])), fv(a.copysign(foe[1]))],
            );
            return;
        }
        c.tied = true;
        unhand(f, k);
        c.from = foe;
        c.spot = inside(foe, 1.2);
        take(f, k, foe);
    }

    // the moth and the enemy
    let lamp = place();
    let hang = |side: f64, far: f64| geom::add(lamp, geom::scale(U2, side * far));
    if b < SHUT {
        let u = clamp(b / SHUT, 0.0, 1.0);
        let r = mix(geom::norm(geom::sub(c.was, c.from)).min(2.4), 1.5, smooth(2.5 * u));
        let ang = c.a0 + 2.0 * TAU * (0.35 * u + 0.65 * u * u);
        let mid = if c.tied { f.balls[o].p } else { foe };
        carry_me(f, k, geom::add(mid, geom::scale(dirv(ang), r)));
        let s = &mut f.brain.flugel[k];
        s.me_z = 0.35;
        s.wings = 0.1;
        if c.tied {
            let v = smooth((b - TIED) / (SHUT - TIED));
            take(f, k, lerp(c.from, c.spot, v));
            f.brain.flugel[k].does = 6;
        } else {
            let e = &mut f.balls[o];
            if e.slow <= 0.1 {
                e.slow = 0.12;
                e.slow_mult = 0.45;
            }
        }
    } else if b < HATCH {
        if !c.shut && c.from_beat == 0.0 {
            c.shut = true;
            f.ev("fhb_cocoon", k as i64, vec![fv(foe[0]), fv(foe[1])]);
        }
        // it sits beside it, and waits
        let me = f.balls[k].p;
        let beside = inside(
            geom::add(
                c.spot,
                geom::scale(
                    U2,
                    if me[0] - me[1] > c.spot[0] - c.spot[1] {
                        1.75
                    } else {
                        -1.75
                    },
                ),
            ),
            lim,
        );
        carry_me(f, k, lerp(me, beside, 0.06));
        take(f, k, c.spot);
        let s = &mut f.brain.flugel[k];
        s.me_z = 0.0;
        s.wings = 0.0;
        s.does = 7;
    } else if b < BZZT {
        if !c.hatched {
            c.hatched = true;
            c.was = f.balls[k].p;
            c.from = foe;
            // each stays on the side it is on
            c.side = if geom::dot(geom::sub(foe, c.was), U2) >= 0.0 {
                1.0
            } else {
                -1.0
            };
            soft_blow(f, k, foe, DMG_HATCH * c.force, "hatch");
            f.ev("fhb_hatch", k as i64, vec![fv(foe[0]), fv(foe[1])]);
        }
        if b >= LAMP && !c.lamp {
            c.lamp = true;
            f.ev("fhb_lamp", k as i64, vec![fv(lamp[0]), fv(lamp[1])]);
        }
        // up, side by side; and nearer, and nearer; the last bit is the enemy's
        let up = smooth((b - HATCH) / 0.9);
        let go = smooth((b - LAMP) / (THERE - LAMP));
        let near = clamp((b - THERE) / (BZZT - 0.3 - THERE), 0.0, 1.0);
        let far = mix(1.75, 1.3, near);
        let dart = clamp((b - BZZT + 0.3) / 0.3, 0.0, 1.0);
        let bob = |ph: f64| 0.07 * dmath::sin(PI * b + ph);
        let foe_to = hang(c.side, mix(far, 0.0, dart * dart));
        take(f, k, lerp(c.from, foe_to, go));
        carry_me(f, k, lerp(c.was, hang(-c.side, far), go));
        let s = &mut f.brain.flugel[k];
        s.foe_z = HIGH * up + bob(0.6) * up;
        s.me_z = HIGH * up + bob(0.0) * up;
        s.does = 8;
        s.wings = 0.0;
    } else {
        if !c.bzzt {
            c.bzzt = true;
            take(f, k, lamp);
            soft_blow(f, k, lamp, DMG_BZZT * c.force, "bzzt");
            f.ev(
                "fhb_bzzt",
                k as i64,
                vec![fv(lamp[0]), fv(lamp[1]), fv(c.t0 + DROP * beat)],
            );
        }
        // it hangs there, black and white; then it hangs there; then it does not
        let v = clamp((b - DROP) / (THUD - DROP), 0.0, 1.0);
        let down = geom::add(lamp, seen_at(0.35 * c.side, 0.55));
        if f.brain.flugel[k].foe.is_some() {
            take(f, k, lerp(lamp, down, v));
            let s = &mut f.brain.flugel[k];
            s.foe_z = HIGH * (1.0 - v * v);
            s.does = if b < DROP { 9 } else { 10 };
        }
        if b >= THUD && !c.thud {
            c.thud = true;
            soft_blow(f, k, down, DMG_THUD * c.force, "thud");
            f.ev("fhb_thud", k as i64, vec![fv(down[0]), fv(down[1])]);
        }
        let at = hang(-c.side, 1.3);
        let goes = smooth((b - TOO + 0.35) / 0.35);
        let back = smooth((b - TOO - 0.1) / 0.5);
        let far = mix(1.3, 0.25, goes) + 1.0 * back;
        carry_me(f, k, if b < TOO - 0.35 { at } else { hang(-c.side, far) });
        let s = &mut f.brain.flugel[k];
        s.me_z = HIGH * (1.0 - 0.9 * back);
        s.wings = 0.0;
        if b >= TOO && !c.too {
            c.too = true;
            f.ev("fhb_too", k as i64, vec![fv(lamp[0]), fv(lamp[1])]);
            // (whoever it was is up again, more or less)
            release(f, k, seen_at(c.side, 0.4), 0.0);
            let e = &mut f.balls[o];
            e.slow = e.slow.max(beat);
            e.slow_mult = 0.4;
        }
    }
    if b >= END {
        end(f, k, true);
        return;
    }
    f.brain.flugel[k].glow = Some(c);
}
