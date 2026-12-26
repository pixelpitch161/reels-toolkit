//! ELECTRIC's GUITAR SMASH, form 2, once a fight and low: this time **you** pay for its looking. Twenty beats, the timeline is
//! [`bf_core::thunder::smash`].
//!
//! The greatest flash goes into its plug and every lamp goes out (0). Four steps away, four chugs, the guitar beside it bigger each time;
//! on the next beat the thunder is due, and it does not come (5). The Electric takes its glasses off, turns round and looks at us (6). SMASH
//! (8): the ring breaks in two from post to post, and the enemy hangs over the gap (9), looks down (10) and drops in. Six strings, thinnest
//! first, pull the halves together (12 to 14.5), a beat of nothing, and on the 1 the thunder it owed: CLAP (16). The enemy comes out of
//! the seam like wet soap (17), the lamps come back, the glasses go on, and it turns its back.
//!
//! The ring opens in the picture only: the fight knows nothing of it but the line from post to post, where the enemy is held. The seam
//! stays; a thunder that goes off on it takes more ([`super::SEAM`]).
//!
//! Events: `elc_dark` (x, y where it stands, x, y where it will stand); `elc_chug` (its number 1 to 4, x, y); `elc_nothing`; `elc_off`;
//! `elc_smash` (x, y of the enemy, x, y of its place over the gap); `elc_looks` (x, y); `elc_string` (its number 0 to 5, x, y of the enemy); `elc_clap`
//! (x, y); `elc_out` (x, y, way x, y, when it lands); `elc_end`. Hits: `smash`, `string`, `clap`.

use super::*;

/// Where it goes to stand, up the picture and to the side (ring units on the screen).
const UP: f64 = 1.5;
const SIDE: f64 = 1.2;
/// The longest of its four steps.
const STEP_MOST: f64 = 1.25;
/// How far from the middle of the ring the enemy may hang, along the gap.
const ALONG: f64 = 2.0;
/// How far to the Electric's own side of the middle it may.
const NEAREST: f64 = -0.1;
/// How high it is over the gap, and thrown out of it.
const HANGS_AT: f64 = 0.35;
const OUT_AT: f64 = 2.7;
/// What a hit on it counts in the meantime.
const GUARD: f64 = 0.25;
const DMG_SMASH: f64 = 2.0;
const DMG_STRING: f64 = 0.5;
const DMG_CLAP: f64 = 15.0;

/// The move, under way.
#[derive(Clone, Debug)]
pub struct Split {
    t0: f64,
    /// Where it goes to stand.
    stand: V2,
    /// Chugs, strings; how far it has got: 1 nothing came, 2 glasses off, 3 smashed, 4 it looked down, 5 clapped, 6 out, 7 down.
    chugs: i64,
    strings: i64,
    stage: i64,
    /// Where the enemy was when the ring broke, its place over the gap, and which way it goes when it is out.
    from: V2,
    over: V2,
    way: V2,
}

/// The move begins.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = on_beat(f, k);
    let me = f.balls[k].p;
    let x = geom::dot(me, U2);
    let stand = inside(
        seen_at(if x < 0.0 { -SIDE } else { SIDE }, -UP),
        f.rules.a - radius(f, k),
    );
    f.brain.electric[k].split = Some(Split {
        t0,
        stand,
        chugs: 0,
        strings: 0,
        stage: 0,
        from: f.balls[1 - k].p,
        over: [0.0; 2],
        way: D2,
    });
    f.ev(
        "elc_dark",
        k as i64,
        vec![fv(me[0]), fv(me[1]), fv(stand[0]), fv(stand[1])],
    );
}

/// What a hit on it counts.
pub(super) fn guard(f: &Fight, k: usize) -> f64 {
    if f.brain.electric[k].split.is_some() {
        GUARD
    } else {
        1.0
    }
}

impl Split {
    /// Which way it looks: its back to everything, and then at us.
    pub(super) fn looks(&self, f: &Fight) -> V2 {
        let b = (f.t - self.t0) / f.rules.beat;
        if (smash::OFF + 0.3..smash::GLASSES + 0.4).contains(&b) {
            D2
        } else {
            geom::scale(D2, -1.0)
        }
    }
}

/// The move, this step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let Some(mut q) = f.brain.electric[k].split.clone() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let b = (t - q.t0) / beat;
    let lim_o = f.rules.a - radius(f, o);
    // its four steps, and then it stands
    let me = f.balls[k].p;
    if lost(f, k) && f.brain.electric[k].me.is_none() {
        // (whatever has hold of it lets go: its lights are out)
        unhug(f, k);
        if lost(f, k) {
            f.brain.electric[k].split = Some(q);
            return;
        }
    }
    if q.chugs < smash::STEPS && b + 1e-6 >= (q.chugs + 1) as f64 {
        q.chugs += 1;
        let left = (smash::STEPS + 1 - q.chugs) as f64;
        let way = geom::sub(q.stand, me);
        let d = geom::norm(way);
        q.from = me;
        q.over = if d > 1e-6 {
            geom::add(me, geom::scale(way, (d / left).min(STEP_MOST).min(d) / d))
        } else {
            me
        };
        let s = &mut f.brain.electric[k];
        s.side = -s.side;
        s.stride = Some(Stride {
            t0: t,
            t1: t + 0.35 * beat,
            from: q.from,
            to: q.over,
        });
        f.ev("elc_chug", k as i64, vec![iv(q.chugs), fv(q.over[0]), fv(q.over[1])]);
    }
    let at = match f.brain.electric[k].stride {
        Some(st) if q.chugs > 0 => lerp(st.from, st.to, thunder::ease(t, st.t0, st.t1)),
        _ => f.brain.electric[k].me.map_or(me, |p| p.p),
    };
    carry_me(f, k, at);
    let hop = clamp((b - smash::BACK) / (smash::SMASH - smash::BACK), 0.0, 1.0);
    f.brain.electric[k].me_z = 0.9 * dmath::sin(PI * hop);
    if q.stage == 0 && b + 1e-6 >= smash::NOTHING {
        q.stage = 1;
        f.ev("elc_nothing", k as i64, Vec::new());
    }
    if q.stage == 1 && b + 1e-6 >= smash::OFF {
        q.stage = 2;
        f.ev("elc_off", k as i64, Vec::new());
    }
    if q.stage == 2 && b + 1e-6 >= smash::SMASH {
        if gripped(f, o) && b < smash::SMASH + 1.0 {
            // (rewinding, sunk, aloft: it will be back)
            f.brain.electric[k].split = Some(q);
            return;
        }
        q.stage = 3;
        let foe = f.balls[o].p;
        q.from = foe;
        // the nearest place on the line from post to post that is not right under it
        let side = if geom::dot(q.stand, U2) < 0.0 { -1.0 } else { 1.0 };
        let x = side * clamp(side * geom::dot(foe, U2), -ALONG, NEAREST);
        q.over = geom::scale(U2, x);
        f.ev(
            "elc_smash",
            k as i64,
            vec![fv(foe[0]), fv(foe[1]), fv(q.over[0]), fv(q.over[1])],
        );
        take(f, k, foe);
        let dmg = DMG_SMASH * sway(f, k);
        soft_blow(f, k, foe, dmg, "smash");
    }
    if (3..7).contains(&q.stage) {
        let u = thunder::ease(b, smash::SMASH, smash::OVER);
        let mut p = lerp(q.from, q.over, u);
        let mut z = HANGS_AT * u + 0.9 * dmath::sin(PI * u);
        let mut does = 7;
        if b >= smash::DROPS {
            z = HANGS_AT * (1.0 - thunder::ease(b, smash::DROPS, smash::DROPS + 0.25));
        }
        if b >= smash::CLAP {
            does = 8;
        }
        if b >= smash::OUT {
            let v = clamp((b - smash::OUT) / (smash::DOWN - smash::OUT), 0.0, 1.0);
            z = OUT_AT * 4.0 * v * (1.0 - v);
            p = inside(geom::add(q.over, geom::scale(q.way, 1.5 * v)), lim_o);
            does = 9;
        }
        take(f, k, p);
        let s = &mut f.brain.electric[k];
        s.foe_z = z;
        s.does = does;
        if q.stage == 3 && b + 1e-6 >= smash::LOOKS {
            q.stage = 4;
            f.ev("elc_looks", k as i64, vec![fv(p[0]), fv(p[1])]);
        }
        while q.strings < 6 && b + 1e-6 >= smash::STRINGS + smash::STRING * q.strings as f64 {
            let dmg = DMG_STRING * sway(f, k);
            soft_blow(f, k, p, dmg, "string");
            f.ev("elc_string", k as i64, vec![iv(q.strings), fv(p[0]), fv(p[1])]);
            q.strings += 1;
        }
        if q.stage == 4 && b + 1e-6 >= smash::CLAP {
            q.stage = 5;
            f.brain.electric[k].seam = true;
            f.ev("elc_clap", k as i64, vec![fv(p[0]), fv(p[1])]);
            let dmg = DMG_CLAP * sway(f, k) * TUNE;
            f.damage(k, o, dmg, "clap", p, 0);
        }
        if q.stage == 5 && b + 1e-6 >= smash::OUT && f.winner.is_none() {
            q.stage = 6;
            let side = if f.rng.random() < 0.5 { -1.0 } else { 1.0 };
            q.way = geom::scale(D2, side);
            let lands = q.t0 + smash::DOWN * beat;
            f.ev(
                "elc_out",
                k as i64,
                vec![fv(p[0]), fv(p[1]), fv(q.way[0]), fv(q.way[1]), fv(lands)],
            );
        }
        if q.stage == 6 && b + 1e-6 >= smash::DOWN {
            q.stage = 7;
            release(f, k, q.way, 0.6);
            f.brain.pacing.slam_armed[o] = false;
        }
    }
    if b + 1e-6 >= smash::END {
        f.ev("elc_end", k as i64, Vec::new());
        let s = &mut f.brain.electric[k];
        s.split = None;
        s.stride = None;
        s.t_free = t + 0.5 * beat;
        if f.brain.electric[k].foe.is_some() {
            release(f, k, D2, 0.3);
        }
        set_down(f, k);
        return;
    }
    f.brain.electric[k].split = Some(q);
}
