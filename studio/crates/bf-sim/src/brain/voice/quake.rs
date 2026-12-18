//! VOICE's low-HP special, EARTHQUAKE (the owner's pick MIC30, a variation on the mic drop VL27): its mic jumps out
//! of the ball, flies up over the enemy and follows it round the ring with a target under it, turns head down and,
//! on beat [`DROP`], comes down on it head first so hard that the whole ring shakes: the enemy is hurt and knocked a
//! little way, then bounces on the shaking floor, [`BOUNCES`] times, hurt on every landing and too dazed to start an
//! attack until the shaking stops. The mic lies on its side for a moment, then flies home into its ball.
//!
//! The mic is the picture's: the engine only keeps the times, lands the drop where the enemy is on its beat (it
//! follows the enemy, so it does not miss unless something else holds it), and hurts it. The Voice stays where it
//! is, empty; its karaoke rests (a hop under way lands first), and DOO-WOP and WORD STEPS wait for it, as it waits
//! for them: a start that is due while one of them is under way starts as soon as it is done.
//!
//! Events: `vq_start` (when, the beat, where the Voice stands x, y); `vq_drop` (where x, y, 1 if it hurt);
//! `vq_bounce` (which, where x, y, 1 if it hurt); `vq_end`. Hits: `micdrop` (the drop), `quake` (a bounce).

use bf_core::event::Value;

use super::{D, fv, iv};
use crate::fight::Fight;
use crate::geom;

/// The special's name, as the roster gives it to the low slot.
pub const NAME: &str = "EARTHQUAKE";
/// Beats from the start to the drop.
pub const DROP: f64 = 4.0;
/// Beats after the drop that the enemy lands from each bounce, and how high each bounce goes (the picture's).
pub const BOUNCES: usize = 3;
pub const BOUNCE_AT: [f64; BOUNCES] = [0.8, 1.45, 2.0];
pub const BOUNCE_UP: [f64; BOUNCES] = [0.55, 0.36, 0.2];
/// Beats after the drop that the shaking stops (the enemy's daze ends with it).
pub const SHAKE: f64 = 2.4;
/// Beats from the start to the mic being home again.
pub const END: f64 = 7.75;
/// Damage: the drop and each bounce's landing; the drop's knock.
const DMG_DROP: f64 = 11.0;
const DMG_BOUNCE: f64 = 1.5;
const KNOCK_DROP: f64 = 0.9;
/// Seconds of daze given each step while the floor shakes (so it ends just after the shaking).
const DAZE: f64 = 0.05;

/// An EARTHQUAKE under way.
#[derive(Clone, Debug)]
pub struct Quake {
    /// When it started.
    t0: f64,
    /// Whether the mic has come down, and the bounces landed.
    dropped: bool,
    bounced: usize,
}

/// Whether an EARTHQUAKE of fighter `k` is under way.
pub fn on(f: &Fight, k: usize) -> bool {
    f.brain.voice[k].quake.is_some()
}

/// Whether fighter `k` may start one now: not during DOO-WOP or WORD STEPS.
fn may(f: &Fight, k: usize) -> bool {
    f.winner.is_none() && !on(f, k) && !super::doowop::on(f, k) && !super::steps::on(f, k)
}

/// The roster fires it (once a fight, low on health): it starts now, or as soon as DOO-WOP or WORD STEPS is done.
pub fn fire(f: &mut Fight, k: usize) {
    if may(f, k) {
        start(f, k);
    } else if !on(f, k) {
        f.brain.voice[k].quake_wait = true;
    }
}

/// Starts it: the mic leaves the ball; the karaoke rests (a hop under way lands first).
fn start(f: &mut Fight, k: usize) {
    super::ready(f, k);
    let (t, beat) = (f.t, f.rules.beat);
    f.brain.voice[k].quake_wait = false;
    if !f.balls[k].air {
        super::rest(f, k);
    }
    let me = f.balls[k].p;
    f.brain.voice[k].quake = Some(Quake {
        t0: t,
        dropped: false,
        bounced: 0,
    });
    f.ev("vq_start", k as i64, vec![fv(t), fv(beat), fv(me[0]), fv(me[1])]);
}

/// Whether something else has hold of fighter `o`, so the mic cannot hurt it: held, grabbed, swallowed, rewinding.
fn out_of_reach(f: &Fight, o: usize) -> bool {
    let b = &f.balls[o];
    b.held || b.grabbed || crate::fight::rewinding(f, o)
}

/// Its step: a start that waited, the drop on its beat, the bounces, the daze while the floor shakes, the end.
pub fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    if f.brain.voice[k].quake_wait {
        if f.winner.is_some() {
            f.brain.voice[k].quake_wait = false;
        } else if may(f, k) {
            start(f, k);
        }
    }
    let Some(mut q) = f.brain.voice[k].quake.take() else {
        return;
    };
    if f.winner.is_some() {
        f.ev("vq_end", k as i64, Vec::<Value>::new());
        return;
    }
    let dmg_x = f.brain.voice[k].dmg_x;
    let t_drop = q.t0 + DROP * beat;
    if !q.dropped && t + 1e-9 >= t_drop {
        q.dropped = true;
        let at = f.balls[o].p;
        let reach = !out_of_reach(f, o);
        let hurt = reach && f.damage(k, o, DMG_DROP * dmg_x, "micdrop", at, 0);
        if hurt {
            let gap = geom::sub(at, f.balls[k].p);
            let away = if geom::norm(gap) > 1e-6 { gap } else { D };
            f.knock(o, away, KNOCK_DROP);
        }
        f.ev("vq_drop", k as i64, vec![fv(at[0]), fv(at[1]), iv(i64::from(hurt))]);
    }
    if q.dropped && f.winner.is_none() {
        // the floor shakes: the enemy bounces, dazed, and starts no attack of its own until it stops
        if t + 1e-9 < t_drop + SHAKE * beat && !out_of_reach(f, o) {
            let b = &mut f.balls[o];
            b.stun = b.stun.max(DAZE);
        }
        while q.bounced < BOUNCES && t + 1e-9 >= t_drop + BOUNCE_AT[q.bounced] * beat {
            let i = q.bounced;
            q.bounced += 1;
            let at = f.balls[o].p;
            let hurt = !out_of_reach(f, o) && f.damage(k, o, DMG_BOUNCE * dmg_x, "quake", at, 0);
            f.ev(
                "vq_bounce",
                k as i64,
                vec![iv(i as i64), fv(at[0]), fv(at[1]), iv(i64::from(hurt))],
            );
            if f.winner.is_some() {
                f.ev("vq_end", k as i64, Vec::<Value>::new());
                return;
            }
        }
    }
    if t + 1e-9 >= q.t0 + END * beat {
        f.ev("vq_end", k as i64, Vec::<Value>::new());
        return;
    }
    f.brain.voice[k].quake = Some(q);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bounces land in order while the floor still shakes, each lower than the last, and the mic is home
    /// after the shaking.
    #[test]
    fn the_bounces_fit_the_shaking() {
        for i in 1..BOUNCES {
            assert!(BOUNCE_AT[i] > BOUNCE_AT[i - 1] && BOUNCE_UP[i] < BOUNCE_UP[i - 1]);
        }
        const { assert!(BOUNCE_AT[BOUNCES - 1] < SHAKE) };
        const { assert!(DROP + SHAKE < END) };
    }
}
