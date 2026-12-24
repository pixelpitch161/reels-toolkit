//! Its level 2 special, PAPER DOLLS (in POLKA's place), eight beats: in one leap it is at him, CLAP ([`CLAP`]), a
//! packet. It carries him to the middle and pulls, and out comes **a whole row of him** ([`PULL`]): two white paper
//! dolls, the real one, two more, hand in hand. They dance, a kick a beat ([`KICKS`]), and he joins in, half a beat
//! late, so that nobody notices. It folds the dolls away from both ends ([`PACKS`]). He dances on, alone; he notices;
//! he stands very still ([`STILL`]). CLAP ([`SHUT`]), and into the ropes ([`THROW`]). He is folded then, and the next
//! clap springs him.
//!
//! It keeps one of the paper dolls, on its strap, for the rest of the fight (the picture's business).
//!
//! Events: `accb_start` (when, which row of the fight, a beat); `accb_clap` (x, y, 1 if it got him); `accb_pull` (x,
//! y); `accb_kick` (which); `accb_hop` (which); `accb_pack` (which: 0 the outer two, 1 the inner two); `accb_still`
//! (x, y); `accb_shut` (x, y); `accb_throw` (x, y, way x, y); `accb_off` (something broke it off). Hits: `fold`,
//! `dance`, `shut`, `rope_slam`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{
    D2, DMG_ROPE, Fold, Is, NEAR, SHUT_W, U2, V2, after, angle, broken, bv, carry_me, clamp, curve, dirv, face, fly,
    free, fv, gripped, iv, lerp, lost, mix, on_beat, packet, reach, set_down, smooth, soft_blow, sway, take, to_rope,
};
use crate::fight::{Fight, radius};
use crate::geom;

/// Beats from the start.
pub const CLAP: f64 = 1.0;
pub const PULL: f64 = 2.0;
pub const KICKS: [f64; 4] = [2.5, 3.0, 4.0, 5.0];
/// He comes down from a hop.
pub const HOPS: [f64; 4] = [3.5, 4.5, 5.5, 6.0];
pub const PACKS: [f64; 2] = [5.0, 5.5];
pub const STILL: f64 = 6.25;
pub const SHUT: f64 = 7.0;
pub const THROW: f64 = 7.35;
/// Beats it has him in its hands.
pub(super) const HELD: f64 = THROW - CLAP;
/// How far apart its hands are, half: round the whole row, round the three in the middle, round him.
pub const ROW: f64 = 2.95;
const INNER: f64 = 1.85;
const ALONE: f64 = 0.98;
/// How far behind the row it stands.
const BEHIND: f64 = 1.72;
/// Where the row is: this far toward us from the middle.
pub const LINE: f64 = 0.5;

const DMG_CLAP: f64 = 2.0;
const DMG_DANCE: f64 = 0.8;
const DMG_SHUT: f64 = 4.4;

/// How often its first clap may miss before it gives up.
const TRIES: i64 = 2;

/// PAPER DOLLS under way.
#[derive(Clone, Copy, Debug)]
pub struct Dolls {
    pub(super) t0: f64,
    from: V2,
    /// Which side of him it lands on.
    side: V2,
    /// How often its first clap has found nobody.
    tries: i64,
    /// Its hands are round him.
    got: bool,
    foe: V2,
    /// Where it landed.
    land: V2,
    has: bool,
    pulled: bool,
    kicks: usize,
    hops: usize,
    packs: usize,
    still: bool,
    shut: bool,
}

/// Which side of him it lands on: the one it is on.
fn beside(f: &Fight, k: usize) -> V2 {
    let gap = geom::sub(f.balls[k].p, f.balls[1 - k].p);
    if geom::norm(gap) > 0.3 {
        crate::brain::unit(gap)
    } else {
        D2
    }
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (on_beat(f, k), f.rules.beat);
    let from = f.balls[k].p;
    let side = beside(f, k);
    let s = &mut f.brain.accordion[k];
    s.rows += 1;
    let n = s.rows;
    s.dolls = Some(Dolls {
        t0: t,
        from,
        side,
        tries: 0,
        got: false,
        foe: [0.0; 2],
        land: from,
        has: false,
        pulled: false,
        kicks: 0,
        hops: 0,
        packs: 0,
        still: false,
        shut: false,
    });
    carry_me(f, k, from);
    f.ev("accb_start", k as i64, vec![fv(t), iv(n), fv(beat)]);
}

/// Its end, whatever ended it.
fn end(f: &mut Fight, k: usize) {
    f.brain.accordion[k].dolls = None;
    set_down(f, k);
}

/// How high he hops, `b` beats after the start: half a beat after the dolls, and not at all once he has noticed.
fn hop(b: f64) -> f64 {
    if b < PULL + 0.7 || b > STILL {
        return 0.0;
    }
    0.55 * dmath::sin(PI * (b - 0.5).rem_euclid(1.0)).abs() * smooth((STILL - b) / 0.2)
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut c) = f.brain.accordion[k].dolls else {
        return;
    };
    let b = (t - c.t0) / beat;
    if lost(f, k) || (c.has && gripped(f, o)) {
        f.ev("accb_off", k as i64, Vec::<Value>::new());
        end(f, k);
        broken(f, k);
        return;
    }
    let lim = f.rules.a - radius(f, o);
    if !c.has {
        // in one leap, its arms wide open
        let foe = super::whereabouts(f, k);
        let lead = super::super::lead(f, f.balls[k].p, o, (CLAP - b).max(0.0) * beat);
        let there = super::inside(geom::add(foe, lead), lim);
        let to = geom::add(there, geom::scale(c.side, NEAR));
        let u = clamp(b / CLAP, 0.0, 1.0);
        carry_me(f, k, lerp(c.from, to, smooth(u)));
        f.brain.accordion[k].me_z = 1.1 * dmath::sin(PI * u);
        let me = f.balls[k].p;
        face(f, k, geom::sub(there, me), 20.0);
        let left = (CLAP - b) * beat;
        if left > super::SHUTS {
            reach(f, k, 0.9, 1.4, 0.3, 20.0);
        } else {
            let v = 1.0 - clamp(left / super::SHUTS, 0.0, 1.0);
            let s = &mut f.brain.accordion[k];
            s.ahead = NEAR;
            s.wide = mix(1.4, SHUT_W, v * v);
        }
        // (its hands are round whoever is near a moment before they meet)
        let near = geom::norm(geom::sub(foe, f.balls[k].p)) < NEAR + 1.3;
        if left <= super::SHUTS && near && (c.got || free(f, o)) && !gripped(f, o) {
            c.got = true;
            take(f, k, foe);
        }
        if b + 1e-9 < CLAP {
            f.brain.accordion[k].dolls = Some(c);
            return;
        }
        let me = f.balls[k].p;
        f.brain.accordion[k].me_z = 0.0;
        // (whoever is near is caught: it has leapt right at him)
        c.has = (c.got || free(f, o)) && geom::norm(geom::sub(foe, me)) < NEAR + 1.3;
        f.ev("accb_clap", k as i64, vec![fv(foe[0]), fv(foe[1]), bv(c.has)]);
        if !c.has && c.tries < TRIES {
            // once more, at once
            let from = me;
            f.brain.accordion[k].dolls = Some(Dolls {
                t0: c.t0 + beat,
                from,
                side: beside(f, k),
                tries: c.tries + 1,
                got: false,
                ..c
            });
            f.ev(
                "accb_start",
                k as i64,
                vec![fv(c.t0 + beat), iv(f.brain.accordion[k].rows), fv(beat)],
            );
            return;
        }
        if !c.has {
            end(f, k);
            super::miss(f, k, there, 0);
            return;
        }
        c.foe = foe;
        c.land = me;
        let dmg = DMG_CLAP * sway(f, k);
        soft_blow(f, k, foe, dmg, "fold");
    }
    // the middle of the row; it stands behind it and faces us
    let mid = super::seen_at(0.0, LINE);
    let u = smooth((b - CLAP - 0.1) / (PULL - CLAP - 0.1));
    let mut p = lerp(c.foe, mid, u);
    face(f, k, D2, 9.0);
    let ahead = dirv(f.brain.accordion[k].th);
    let still = !c.shut && b >= STILL;
    if still {
        // he looks left, he looks right (the picture); he does not move
        p = mid;
    }
    take(f, k, p);
    let along = geom::add(c.land, geom::sub(p, c.foe));
    // (it stands well behind the row, so that nobody is in front of anybody)
    let away = mix(NEAR, BEHIND, smooth((b - CLAP - 0.2) / 0.7));
    let behind = geom::sub(p, geom::scale(ahead, away));
    carry_me(f, k, lerp(along, behind, smooth((b - CLAP) / 0.6)));
    // its hands
    let wide = if b < PULL {
        SHUT_W
    } else if b < PACKS[0] {
        let v = (b - PULL) / 0.35;
        mix(SHUT_W, ROW, smooth(v)) + 0.1 * dmath::sin(PI * b) * smooth(v - 1.0)
    } else if b < PACKS[1] {
        mix(ROW, INNER, smooth((b - PACKS[0]) / 0.35))
    } else if b < SHUT - 0.3 {
        mix(INNER, ALONE, smooth((b - PACKS[1]) / 0.35))
    } else if b < SHUT {
        // back a little, and
        let v = (b - SHUT + 0.3) / 0.3;
        if v < 0.6 {
            mix(ALONE, ALONE + 0.35, smooth(v / 0.6))
        } else {
            mix(ALONE + 0.35, SHUT_W, ((v - 0.6) / 0.4) * ((v - 0.6) / 0.4))
        }
    } else {
        SHUT_W
    };
    {
        let s = &mut f.brain.accordion[k];
        s.ahead = away;
        s.wide = wide;
        s.high = 0.55 * smooth((b - PULL) / 0.3) * (1.0 - smooth((b - SHUT) / 0.2));
    }
    if b < PULL || c.shut {
        packet(f, k, p, false, 4);
        f.brain.accordion[k].foe_z = 0.0;
    } else {
        let z = hop(b);
        let s = &mut f.brain.accordion[k];
        s.is = Is::Doll;
        s.pleats = 0;
        s.foe_z = z;
    }
    if !c.pulled && b + 1e-9 >= PULL {
        c.pulled = true;
        f.ev("accb_pull", k as i64, vec![fv(mid[0]), fv(mid[1])]);
    }
    if c.kicks < KICKS.len() && b + 1e-9 >= KICKS[c.kicks] {
        f.ev("accb_kick", k as i64, vec![iv(c.kicks as i64)]);
        c.kicks += 1;
    }
    if c.hops < HOPS.len() && b + 1e-9 >= HOPS[c.hops] {
        if c.hops < 3 {
            let dmg = DMG_DANCE * sway(f, k);
            soft_blow(f, k, p, dmg, "dance");
        }
        f.ev("accb_hop", k as i64, vec![iv(c.hops as i64)]);
        c.hops += 1;
    }
    if c.packs < PACKS.len() && b + 1e-9 >= PACKS[c.packs] {
        f.ev("accb_pack", k as i64, vec![iv(c.packs as i64)]);
        c.packs += 1;
    }
    if !c.still && b + 1e-9 >= STILL {
        c.still = true;
        f.ev("accb_still", k as i64, vec![fv(p[0]), fv(p[1])]);
    }
    if !c.shut && b + 1e-9 >= SHUT {
        c.shut = true;
        f.ev("accb_shut", k as i64, vec![fv(p[0]), fv(p[1])]);
        packet(f, k, p, false, 4);
        let dmg = DMG_SHUT * sway(f, k);
        soft_blow(f, k, p, dmg, "shut");
    }
    if b + 1e-9 < THROW {
        f.brain.accordion[k].dolls = Some(c);
        return;
    }
    // into the ropes with him, to one side
    let side = if f.rng.random() < 0.5 { 1.0 } else { -1.0 };
    let way = angle(geom::add(
        geom::scale(U2, side),
        geom::scale(D2, f.rng.uniform(-0.5, 0.5)),
    ));
    let e = dirv(way);
    f.ev("accb_throw", k as i64, vec![fv(p[0]), fv(p[1]), fv(e[0]), fv(e[1])]);
    end(f, k);
    f.brain.accordion[k].t_let = t;
    after(f, k, 1.5);
    f.brain.accordion[k].t_free = t + 1.25 * beat;
    f.brain.accordion[k].fold = Fold::Folded;
    f.brain.accordion[k].t_fold = t;
    let room = to_rope(p, e, lim);
    let (pts, ropes) = curve(p, way, room + 1.2, lim);
    fly(
        f,
        k,
        pts,
        ropes,
        t + 1.2 * beat,
        1.8,
        1.3 * DMG_ROPE,
        Fold::Folded,
        false,
    );
}
