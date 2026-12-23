//! The second form's level 2 special, **HOLY COW** (PEDAL SLIDE's place, shown by this name): the enemy goes up into the
//! hatch, the cow goes up into the hatch, the hull bulges, and out comes the sum: a cow whose belly is the enemy. It
//! stands still for a moment and looks at us. Then its own bell rings, it takes fright and gallops into the ropes, and
//! back across the ring into the others, where the costume bursts and the real cow climbs out chewing.
//!
//! The light already has the enemy when it starts (or it takes it wherever it is). What happens inside, the landing and
//! the first ropes do not knock out: the last ropes do.
//!
//! Events: `tkb_start` (the enemy's x, y, the way it gallops first x, y, the beat); `tkb_gulp` (0 the enemy, 1 the cow);
//! `tkb_bulge` (x, y, 1 the big one); `tkb_out` (x, y); `tkb_moo` (x, y); `tkb_run` (from x, y, to x, y, seconds);
//! `tkb_slam` (x, y, the rope's way x, y, 1 the last); `tkb_end`. Hits: `bulge`, `cowout`, `gallop`, `burst`.

use super::cow;
use super::{
    BEHIND, D, DAZE, Fight, HOVER, carry, clamp, driven, ease, ease_out, finished, fv, iv, lerp, lim, mix, nudge,
    perch, place, release, strike,
};
use crate::fight::rewinding;
use crate::geom::{self, V2};

/// Beats from its start: the enemy is in, the cow is in, the bulges, they are out, it says its line, it runs, the ropes,
/// the other ropes.
pub const GULP: f64 = 1.0;
pub const COW: f64 = 2.0;
pub const BULGE: f64 = 2.5;
pub const BIG: f64 = 3.0;
pub const OUT: f64 = 4.0;
pub const MOO: f64 = 4.9;
pub const RUN: f64 = 6.0;
pub const SLAM: f64 = 7.0;
pub const BURST: f64 = 8.0;
/// How high the hull is while it digests.
const HULL: f64 = 3.9;
/// Damage: the bulges, the landing, the two ropes.
const DMG_BULGE: f64 = 1.0 * super::TUNE;
const DMG_OUT: f64 = 1.6 * super::TUNE;
const DMG_SLAM: f64 = 2.8 * super::TUNE;
const DMG_BURST: f64 = 4.6 * super::TUNE;

/// One under way.
#[derive(Clone, Debug, PartialEq)]
pub struct Holy {
    t0: f64,
    foe: V2,
    foe_h: f64,
    me: V2,
    me_h: f64,
    cow: V2,
    cow_h: f64,
    /// Where it comes out, and the way it gallops first.
    mid: V2,
    way: V2,
    done: usize,
}

/// Its marks, in order.
const MARKS: [(f64, &str); 10] = [
    (GULP, "gulp"),
    (COW, "cow"),
    (BULGE, "bulge"),
    (BIG, "big"),
    (OUT, "out"),
    (MOO, "moo"),
    (RUN, "run"),
    (SLAM, "slam"),
    (SLAM + 0.02, "back"),
    (BURST, "burst"),
];

/// Starts it.
pub fn start(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    let axis = f.rng.integers(4) as usize;
    let way = [[1.0, 0.0], [0.0, 1.0], [-1.0, 0.0], [0.0, -1.0]][axis];
    super::light(f, k, true);
    carry(f, k, foe);
    let s = &f.brain.timpani[k];
    let q = Holy {
        t0: f.t,
        foe,
        foe_h: s.foe_h,
        me: f.balls[k].p,
        me_h: s.h,
        cow: s.cow.p,
        cow_h: s.cow.h,
        mid: [0.0, 0.0],
        way,
        done: 0,
    };
    // the light takes what the enemy had in the air
    let mask: Vec<bool> = f.keys.iter().map(|key| key.own == o).collect();
    f.kill_keys(&mask, "cleared", k as i64);
    let beat = f.rules.beat;
    f.ev(
        "tkb_start",
        k as i64,
        vec![fv(foe[0]), fv(foe[1]), fv(way[0]), fv(way[1]), fv(beat)],
    );
    f.brain.timpani[k].holy = Some(q);
}

/// Its step.
pub fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let Some(mut s) = f.brain.timpani[k].holy.take() else {
        return;
    };
    if super::lost(f, k) || driven(f, o) || rewinding(f, o) {
        f.brain.timpani[k].holy = Some(s);
        super::broken(f, k);
        return;
    }
    let beat = f.rules.beat;
    let into = (f.t - s.t0) / beat + 1e-6;
    let u = |a: f64, b: f64| clamp((into - a) / (b - a), 0.0, 1.0);
    let l = lim(f, o);
    let rope = geom::scale(s.way, l);
    // where the saucer is
    let above = perch(f, k, s.foe);
    let by_cow = perch(f, k, s.cow);
    let home = geom::add(s.mid, geom::scale(D, -BEHIND));
    let (me, h) = if into < GULP {
        (
            mix(s.me, above, ease(u(0.0, 0.5))),
            lerp(s.me_h, HULL, ease(u(0.0, 0.8))),
        )
    } else if into < COW {
        (mix(above, by_cow, ease_out(u(GULP + 0.12, GULP + 0.5))), HULL)
    } else if into < OUT {
        (mix(by_cow, home, ease_out(u(COW + 0.05, COW + 0.42))), HULL)
    } else {
        // it backs off up the picture, out of the cow's way, and waits
        let side = geom::scale(D, -1.9);
        (
            mix(home, side, ease(u(OUT + 0.3, OUT + 1.2))),
            lerp(HULL, HOVER + 2.2, ease(u(OUT + 0.3, OUT + 1.2))),
        )
    };
    place(f, k, me, h);
    // where the enemy is: up into the hatch, inside it, out, galloping
    let hatch = |me: V2| geom::add(me, geom::scale(D, 0.12));
    let (foe, foe_h, gone) = if into < GULP {
        let e = u(0.05, GULP);
        (mix(s.foe, hatch(me), e * e), lerp(s.foe_h, h - 0.35, e * e), false)
    } else if into < OUT - 0.45 {
        (hatch(me), h - 0.35, true)
    } else if into < OUT {
        let v = u(OUT - 0.45, OUT);
        (mix(hatch(home), s.mid, v), (HULL - 0.9) * (1.0 - v * v), false)
    } else if into < RUN {
        (s.mid, 0.0, false)
    } else if into < SLAM {
        let v = u(RUN, SLAM);
        (mix(s.mid, rope, v * (0.55 + 0.45 * v)), 0.0, false)
    } else {
        let v = u(SLAM + 0.08, BURST);
        (mix(rope, geom::scale(rope, -1.0), v * (0.7 + 0.3 * v)), 0.0, false)
    };
    carry(f, k, foe);
    {
        let b = &mut f.balls[o];
        b.stun = b.stun.max(DAZE);
        let t = &mut f.brain.timpani[k];
        t.foe_h = foe_h;
        t.gone = gone;
    }
    // where the cow is
    if into < GULP + 0.45 {
        // it stands, and chews (or it hung there too, and drops)
        cow::led(f, k, s.cow, s.cow_h * (1.0 - u(0.0, 0.4)));
    } else if into < COW {
        let e = u(GULP + 0.45, COW);
        cow::led(f, k, mix(s.cow, hatch(me), e * e), (h - 0.35) * e * e);
    } else if into < BURST {
        cow::away(f, k);
    }
    while s.done < MARKS.len() && into >= MARKS[s.done].0 {
        let what = MARKS[s.done].1;
        s.done += 1;
        let p = f.balls[o].p;
        match what {
            "gulp" => {
                f.ev("tkb_gulp", k as i64, vec![iv(0)]);
                super::light(f, k, false);
            }
            "cow" => {
                f.ev("tkb_gulp", k as i64, vec![iv(1)]);
                super::light(f, k, false);
            }
            "bulge" | "big" => {
                let me = f.balls[k].p;
                f.ev(
                    "tkb_bulge",
                    k as i64,
                    vec![fv(me[0]), fv(me[1]), iv(i64::from(what == "big"))],
                );
                nudge(f, k, DMG_BULGE, "bulge", me);
            }
            "out" => {
                f.ev("tkb_out", k as i64, vec![fv(p[0]), fv(p[1])]);
                nudge(f, k, DMG_OUT, "cowout", p);
            }
            "moo" => f.ev("tkb_moo", k as i64, vec![fv(p[0]), fv(p[1])]),
            "run" | "back" => {
                let to = if what == "run" { rope } else { geom::scale(rope, -1.0) };
                f.ev(
                    "tkb_run",
                    k as i64,
                    vec![fv(p[0]), fv(p[1]), fv(to[0]), fv(to[1]), fv(beat)],
                );
            }
            "slam" => {
                f.ev(
                    "tkb_slam",
                    k as i64,
                    vec![fv(p[0]), fv(p[1]), fv(s.way[0]), fv(s.way[1]), iv(0)],
                );
                nudge(f, k, DMG_SLAM, "gallop", p);
            }
            _ => {
                let n = geom::scale(s.way, -1.0);
                f.ev(
                    "tkb_slam",
                    k as i64,
                    vec![fv(p[0]), fv(p[1]), fv(n[0]), fv(n[1]), iv(1)],
                );
                strike(f, k, DMG_BURST, "burst", p);
                release(f, k, s.way, 1.5);
                f.balls[o].stun = f.balls[o].stun.max(0.35 * beat);
                cow::stand(f, k, geom::add(p, geom::scale(s.way, 0.5)), geom::scale(s.way, 1.2));
                f.ev("tkb_end", k as i64, Vec::new());
                finished(f, k);
                return;
            }
        }
        if f.winner.is_some() {
            break;
        }
    }
    // the light that takes the cow
    if into > GULP + 0.45 && into < COW {
        super::light(f, k, true);
    }
    f.brain.timpani[k].holy = Some(s);
}
