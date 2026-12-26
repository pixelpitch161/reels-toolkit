//! The second form's low-HP special, **MOTHERSHIP** (FULL SET's place, shown by this name): it has had enough and calls
//! its mother. A shadow falls over the ring, and in over the far ropes comes a saucer as wide as the ring. It slides in
//! under the enemy, tips its top toward us, and is what they both were all along: a kettledrum. Two giant mallets play
//! the solo from the start of Strauss's *Also sprach Zarathustra* on it, high and low in turn, with the enemy on the
//! skin. Three strokes throw it across, higher every time; the fourth comes down ON it, and it goes head first through
//! the skin, only its legs still in the light (in Mauricio Kagel's *Konzertstück* for timpani the soloist ends like that
//! himself). Silence. Three tugs, a rip. The ship is off; a shadow grows on the floor; and on the bar's first beat the
//! enemy comes down out of the sky. The cow comes last.
//!
//! What happens on the skin does not knock out: the fall does.
//!
//! Events: `tkd_start` (the beat); `tkd_dock` (the saucer is out of the picture); `tkd_grab` (the enemy's x, y);
//! `tkd_tip`; `tkd_stroke` (0 to 3, where the mallet comes down on the skin, across and down, both from -1 to 1, 1 when
//! the enemy is thrown from there); `tkd_hop` (from across, down, to across, down, how high, seconds); `tkd_through`;
//! `tkd_tug` (0 to 2); `tkd_rip`; `tkd_shadow` (x, y, seconds); `tkd_crash` (x, y); `tkd_cow` (x, y); `tkd_end`. Hits:
//! `stroke`, `through`, `crash`, `cowdrop`.

use super::cow;
use super::{
    D, DAZE, Fight, HOVER, at, carry, clamp, driven, ease, finished, fv, iv, lerp, mix, nudge, place, release, strike,
};
use crate::fight::rewinding;
use crate::geom::{self, V2};

/// Beats from its start: the saucer is out of the picture, the enemy is startled into the air, the ship is under it, the
/// four strokes, the tugs, the rip, the shadow, the crash, the cow, and it is over.
pub const DOCK: f64 = 1.6;
pub const GRAB: f64 = 2.0;
pub const TIP: f64 = 3.0;
pub const STROKE: f64 = 4.0;
pub const THROUGH: f64 = 7.0;
pub const TUG: f64 = 9.0;
pub const RIP: f64 = 10.0;
pub const SHADOW: f64 = 10.8;
pub const CRASH: f64 = 12.0;
pub const COW: f64 = 13.0;
pub const END: f64 = 14.0;
/// How much of a hit lands on it while its mother is there.
pub const GUARD: f64 = 0.5 * super::FRAIL;
/// Out of the picture.
const SKY: f64 = 16.0;
/// Where the enemy lands on the skin before each stroke: across and down, in radii.
pub const SPOTS: [V2; 4] = [[-0.42, 0.12], [0.46, -0.16], [-0.34, -0.28], [0.04, 0.12]];
/// How high each stroke throws it.
pub const THROWS: [f64; 3] = [2.4, 3.6, 5.0];
/// Damage: a stroke, the one that puts it through, the fall (the cow's is [`cow`]'s).
const DMG_STROKE: f64 = 1.3 * super::TUNE;
const DMG_THROUGH: f64 = 3.4 * super::TUNE;
const DMG_CRASH: f64 = 7.0 * super::TUNE;

/// One under way.
#[derive(Clone, Debug, PartialEq)]
pub struct Mother {
    t0: f64,
    me: V2,
    me_h: f64,
    foe: V2,
    /// Where it comes down.
    down: V2,
    done: usize,
}

impl Mother {
    /// Whether the saucer is out of the picture, or as good as.
    pub fn out(&self, f: &Fight) -> bool {
        let into = (f.t - self.t0) / f.rules.beat;
        (0.7 * DOCK..COW - 0.6).contains(&into)
    }
}

/// Its marks, in order.
const MARKS: [(f64, &str); 14] = [
    (DOCK, "dock"),
    (GRAB, "grab"),
    (TIP, "tip"),
    (STROKE, "stroke"),
    (STROKE + 1.0, "stroke"),
    (STROKE + 2.0, "stroke"),
    (THROUGH, "through"),
    (TUG, "tug"),
    (TUG + 1.0 / 3.0, "tug"),
    (TUG + 2.0 / 3.0, "tug"),
    (RIP, "rip"),
    (SHADOW, "shadow"),
    (CRASH, "crash"),
    (COW, "cow"),
];

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    let me = f.balls[k].p;
    let foe = f.balls[1 - k].p;
    if f.brain.timpani[k].pin.is_some() {
        release(f, k, geom::sub(foe, me), 0.3);
    }
    super::light(f, k, false);
    cow::let_go(f, k);
    let s = &mut f.brain.timpani[k];
    s.foe_h = 0.0;
    let me_h = s.h;
    s.mother = Some(Mother {
        t0: f.t,
        me,
        me_h,
        foe,
        down: at(0.0, 0.35),
        done: 0,
    });
    let beat = f.rules.beat;
    f.ev("tkd_start", k as i64, vec![fv(beat)]);
}

/// Its step.
pub fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut s) = f.brain.timpani[k].mother.take() else {
        return;
    };
    let beat = f.rules.beat;
    let into = (f.t - s.t0) / beat + 1e-6;
    let has = f.brain.timpani[k].pin.is_some();
    // (until the ship is there the enemy may still be in a move of its own: that move is over then)
    if super::lost(f, k) || has && (driven(f, o) || rewinding(f, o)) {
        f.brain.timpani[k].mother = Some(s);
        super::broken(f, k);
        return;
    }
    let u = |a: f64, b: f64| clamp((into - a) / (b - a), 0.0, 1.0);
    // the saucer: up out of the picture, and back when the ship has gone
    let top = geom::scale(D, -1.6);
    let (me, h) = if into < RIP + 0.6 {
        let v = u(0.15, DOCK);
        (mix(s.me, top, ease(u(0.0, 0.8))), lerp(s.me_h, SKY, v * v))
    } else {
        let v = u(RIP + 0.6, COW);
        let e = 1.0 - (1.0 - v) * (1.0 - v);
        (top, lerp(SKY, HOVER + 2.6, e))
    };
    place(f, k, me, h);
    if has {
        let (p, foe_h) = if into < TIP {
            let v = u(GRAB, TIP);
            (mix(s.foe, s.down, ease(v)), 2.0 * (4.0 * v * (1.0 - v)) * 0.8)
        } else {
            // (on the skin: where exactly is the picture's)
            let v = u(CRASH - 0.85, CRASH);
            (
                s.down,
                if into < RIP {
                    0.0
                } else {
                    SKY * (1.0 - v * v * 0.35 - v * 0.65)
                },
            )
        };
        carry(f, k, p);
        let b = &mut f.balls[o];
        b.stun = b.stun.max(DAZE);
        let g = &mut f.brain.timpani[k];
        g.foe_h = foe_h;
        g.gone = (RIP..CRASH - 0.9).contains(&into);
        if into >= TIP {
            cow::away(f, k);
        }
    }
    while s.done < MARKS.len() && into >= MARKS[s.done].0 {
        let i = s.done;
        let what = MARKS[i].1;
        s.done += 1;
        let p = f.balls[o].p;
        match what {
            "dock" => f.ev("tkd_dock", k as i64, Vec::new()),
            "grab" => {
                if !super::free(f, o) {
                    // it is in the middle of something: the ship waits a moment
                    if into < TIP - 0.1 {
                        s.done -= 1;
                        break;
                    }
                    let b = &mut f.balls[o];
                    if b.held || b.grabbed || b.pinned || b.carried || rewinding(f, o) {
                        f.brain.timpani[k].mother = Some(s);
                        super::broken(f, k);
                        return;
                    }
                }
                if driven(f, o) {
                    f.brain.timpani[k].mother = Some(s);
                    super::broken(f, k);
                    return;
                }
                s.foe = p;
                carry(f, k, p);
                let mask: Vec<bool> = f.keys.iter().map(|key| key.own == o).collect();
                f.kill_keys(&mask, "cleared", k as i64);
                f.ev("tkd_grab", k as i64, vec![fv(p[0]), fv(p[1])]);
            }
            "tip" => f.ev("tkd_tip", k as i64, Vec::new()),
            "stroke" => {
                let n = i - 3;
                let (a, b) = (SPOTS[n], SPOTS[n + 1]);
                f.ev("tkd_stroke", k as i64, vec![iv(n as i64), fv(a[0]), fv(a[1]), iv(1)]);
                f.ev(
                    "tkd_hop",
                    k as i64,
                    vec![fv(a[0]), fv(a[1]), fv(b[0]), fv(b[1]), fv(THROWS[n]), fv(beat)],
                );
                nudge(f, k, DMG_STROKE, "stroke", p);
            }
            "through" => {
                let a = SPOTS[3];
                f.ev("tkd_stroke", k as i64, vec![iv(3), fv(a[0]), fv(a[1]), iv(0)]);
                f.ev("tkd_through", k as i64, Vec::new());
                nudge(f, k, DMG_THROUGH, "through", p);
            }
            "tug" => f.ev("tkd_tug", k as i64, vec![iv(i as i64 - 7)]),
            "rip" => f.ev("tkd_rip", k as i64, Vec::new()),
            "shadow" => {
                let q = s.down;
                f.ev(
                    "tkd_shadow",
                    k as i64,
                    vec![fv(q[0]), fv(q[1]), fv((CRASH - SHADOW) * beat)],
                );
            }
            "crash" => {
                let q = s.down;
                f.brain.timpani[k].foe_h = 0.0;
                f.ev("tkd_crash", k as i64, vec![fv(q[0]), fv(q[1])]);
                strike(f, k, DMG_CRASH, "crash", q);
                release(f, k, D, 0.0);
                let b = &mut f.balls[o];
                b.stun = b.stun.max((COW - CRASH + 0.4) * beat);
                // the cow is on its way
                let (t, c) = (f.t, &mut f.brain.timpani[k].cow);
                c.p = q;
                c.h = SKY;
                c.doing = cow::Doing::Falls(t, t + (COW - CRASH) * beat, SKY, true);
            }
            _ => {
                f.ev("tkd_cow", k as i64, vec![fv(p[0]), fv(p[1])]);
            }
        }
        if f.winner.is_some() {
            break;
        }
    }
    if into >= END {
        f.ev("tkd_end", k as i64, Vec::new());
        finished(f, k);
        return;
    }
    f.brain.timpani[k].mother = Some(s);
}
