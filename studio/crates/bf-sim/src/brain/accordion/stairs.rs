//! Its level 3 special, DOWNSTAIRS (in SQUEEZEBOX's place), eight beats: its bellows unfold into four stairs across
//! the ring, and a hand sets him down on top ([`TOP`]). One fingertip ([`TIP`]), and he goes down end over end like
//! the toy, a stair a beat ([`FLOPS`]). Then **the stairs start going up** ([`UP`]): people from the crowd ride past
//! him, and he goes on falling, faster, and gets nowhere ([`TICKS`]). They fold flat ([`FLAT`]), he slides, right
//! through its open arms, which close on nothing ([`THROUGH`]), and into the corner post ([`POST`]). He is sprung
//! then: the next clap plays him.
//!
//! The Accordion waits at the foot with its arms open from the first beat on. Only the post can take the last of his
//! health.
//!
//! The stairs go along one side of the ring, so that they come down toward us and to the right (`side` 1) or to the
//! left (-1): [`DEEP`] a stair, [`STEPS`] of them, from the top at [`HEAD`] to the foot at [`FOOT`], each [`RISE`]
//! high ([`on`]).
//!
//! Events: `accc_start` (when, which side the foot is (1 right, -1 left), which fall of the fight, a beat);
//! `accc_top` (x, y); `accc_tip` (x, y); `accc_flop` (which stair, x, y); `accc_up`; `accc_tick` (which);
//! `accc_flat`; `accc_through` (x, y); `accc_post` (x, y); `accc_off` (something broke it off). Hits: `stair`,
//! `post`.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Value;

use super::{
    At, Fold, Is, Mode, V2, at, between, blow, broken, carry_me, clamp, face, free, fv, gripped, hand, iv, lerp, lost,
    mix, mix_at, natural, on_beat, reach, release, seen_at, set_down, set_fold, smooth, soft_blow, sway, take,
};
use crate::fight::{Fight, radius};
use crate::geom;

/// Beats from the start.
pub const TOP: f64 = 1.0;
pub const TIP: f64 = 1.4;
pub const FLOPS: [f64; 3] = [2.0, 3.0, 4.0];
pub const UP: f64 = 4.5;
pub const TICKS: [f64; 4] = [5.0, 5.5, 6.0, 6.5];
pub const FLAT: f64 = 7.0;
pub const THROUGH: f64 = 7.5;
pub const POST: f64 = 7.75;
/// Beats it has him in its hands (or on its stairs).
pub(super) const HELD: f64 = POST - 0.4;
/// The stairs: how many, how deep and how high one is (ring units), where the top one begins and the last one ends,
/// where their middle line is, and how wide they are.
pub const STEPS: usize = 4;
pub const DEEP: f64 = 1.0;
pub const RISE: f64 = 0.9;
pub const HEAD: f64 = -2.7;
pub const FOOT: f64 = 1.3;
pub const LINE: f64 = -0.1;
pub const WIDE: f64 = 2.3;
/// Where it waits, beyond the foot, and what it faces.
const WAITS: V2 = [2.3, 0.2];
const LOOKS: V2 = [0.8, -0.1];

const DMG_STAIR: f64 = 1.5;
const DMG_TICK: f64 = 0.8;
const DMG_POST: f64 = 6.4;

/// DOWNSTAIRS under way.
#[derive(Clone, Copy, Debug)]
pub struct Stairs {
    pub(super) t0: f64,
    /// Which side of the screen the foot is on.
    side: f64,
    from: V2,
    foe: V2,
    has: bool,
    topped: bool,
    tipped: bool,
    flops: usize,
    up: bool,
    ticks: usize,
    flat: bool,
    through: bool,
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t, beat) = (on_beat(f, k), f.rules.beat);
    let from = f.balls[k].p;
    let foe = f.balls[1 - k].p;
    // the top is on the side away from its own name on the screen
    let side = if k == 0 { -1.0 } else { 1.0 };
    let s = &mut f.brain.accordion[k];
    s.falls += 1;
    let n = s.falls;
    s.stairs = Some(Stairs {
        t0: t,
        side,
        from,
        foe,
        has: false,
        topped: false,
        tipped: false,
        flops: 0,
        up: false,
        ticks: 0,
        flat: false,
        through: false,
    });
    carry_me(f, k, from);
    f.ev("accc_start", k as i64, vec![fv(t), iv(side as i64), iv(n), fv(beat)]);
}

/// The place `along` the stairs (down is more) and `across` them (toward the camera is more).
pub fn on(side: f64, along: f64, across: f64) -> V2 {
    if side > 0.0 { [along, across] } else { [across, along] }
}

/// Where stair `i` is (0 the top one; [`STEPS`] is the floor at the foot), its middle, and how high.
fn stair(i: f64, side: f64) -> At {
    let x = HEAD + (i + 0.5) * DEEP;
    at(on(side, x, LINE), (RISE * (STEPS as f64 - i)).max(0.0))
}

fn end(f: &mut Fight, k: usize) {
    f.brain.accordion[k].stairs = None;
    set_down(f, k);
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let Some(mut c) = f.brain.accordion[k].stairs else {
        return;
    };
    let b = (t - c.t0) / beat;
    if lost(f, k) || (c.has && gripped(f, o)) {
        f.ev("accc_off", k as i64, Vec::<Value>::new());
        end(f, k);
        broken(f, k);
        return;
    }
    // it goes to the foot and waits there
    let to = on(c.side, WAITS[0], WAITS[1]);
    let u = clamp(b / 0.95, 0.0, 1.0);
    carry_me(f, k, lerp(c.from, to, smooth(u)));
    f.brain.accordion[k].me_z = if geom::norm(geom::sub(c.from, to)) > 0.6 {
        1.0 * dmath::sin(PI * u)
    } else {
        0.0
    };
    let me = f.balls[k].p;
    let look = geom::sub(on(c.side, LOOKS[0], LOOKS[1]), me);
    face(f, k, look, 12.0);
    if b < THROUGH {
        // open, and it cannot wait
        let eager = 0.08 * dmath::sin(TAU * b) * smooth(b - 1.0) * if b > FLAT { 3.0 } else { 1.0 };
        reach(f, k, 1.0, 1.4 + eager, 0.35, 14.0);
    } else {
        let v = clamp((b - THROUGH) / 0.18, 0.0, 1.0);
        reach(f, k, 1.0, mix(1.0, super::SHUT_W * 0.8, v), 0.3, 60.0);
    }
    // the hand that sets him down, and the fingertip
    let arm = usize::from(c.side < 0.0);
    let top = stair(0.0, c.side);
    if !c.has {
        let u = clamp(b / 0.4, 0.0, 1.0);
        let foe = f.balls[o].p;
        let nat = natural(f, k);
        let h = at(foe, 0.9);
        hand(f, k, arm, mix_at(nat[arm].at, h, smooth(u)), nat[arm].a);
        if b >= 0.4 {
            if !free(f, o) {
                if b > 1.0 {
                    f.ev("accc_off", k as i64, Vec::<Value>::new());
                    end(f, k);
                    broken(f, k);
                    return;
                }
                f.brain.accordion[k].stairs = Some(c);
                return;
            }
            c.has = true;
            c.foe = foe;
            take(f, k, foe);
        }
    }
    if !c.has {
        f.brain.accordion[k].stairs = Some(c);
        return;
    }
    let lim = f.rules.a - radius(f, o);
    if b < TOP {
        // up he goes
        let u = smooth((b - 0.4) / (TOP - 0.4));
        let p = lerp(c.foe, top.p, u);
        let z = mix(0.0, top.z, u) + 1.4 * dmath::sin(PI * u);
        take(f, k, p);
        let s = &mut f.brain.accordion[k];
        s.is = Is::Round;
        s.foe_z = z;
        let h = at(p, z + 1.25);
        let nat = natural(f, k);
        hand(f, k, arm, h, nat[arm].a);
    } else if b < FLOPS[2] + 0.02 && !c.up {
        if !c.topped {
            c.topped = true;
            f.ev("accc_top", k as i64, vec![fv(top.p[0]), fv(top.p[1])]);
        }
        // the hand goes back a little, one corner of the board comes, and
        let nat = natural(f, k);
        let behind = at(geom::add(top.p, on(c.side, -1.15, 0.0)), top.z + 0.9);
        let v = smooth((b - TOP) / 0.25);
        let push = smooth((b - TIP + 0.12) / 0.12) * (1.0 - smooth((b - TIP - 0.1) / 0.3));
        let near = geom::add(behind.p, on(c.side, 0.55 * push, 0.0));
        let back = smooth((b - TIP - 0.3) / 0.5);
        let h = mix_at(mix_at(at(top.p, top.z + 1.25), behind, v), nat[arm].at, back);
        let h = if push > 0.0 { at(lerp(h.p, near, push), h.z) } else { h };
        hand(f, k, arm, h, nat[arm].a);
        if !c.tipped && b + 1e-9 >= TIP {
            c.tipped = true;
            f.ev("accc_tip", k as i64, vec![fv(top.p[0]), fv(top.p[1])]);
        }
        // end over end: he leans over the edge, his front end lands on the next stair, and the back one follows
        let i = FLOPS.iter().take_while(|x| b + 1e-9 >= **x).count();
        if i > c.flops && i <= FLOPS.len() {
            c.flops = i;
            let q = stair(i as f64, c.side);
            let dmg = DMG_STAIR * sway(f, k);
            soft_blow(f, k, q.p, dmg, "stair");
            f.ev("accc_flop", k as i64, vec![iv(i as i64), fv(q.p[0]), fv(q.p[1])]);
        }
        let begins = if i == 0 { TIP } else { FLOPS[i - 1] + 0.3 };
        let ends = FLOPS.get(i).copied().unwrap_or(9.0);
        let (p0, p1) = (stair(i as f64, c.side), stair(i as f64 + 1.0, c.side));
        let u = clamp((b - begins) / (ends - begins), 0.0, 1.0);
        let e = on(c.side, 1.0, 0.0);
        if u <= 0.0 || i >= FLOPS.len() {
            // a low stack on his stair, wobbling
            let wob = 0.05 * dmath::sin(TAU * 2.0 * b) * smooth((0.35 - (b - begins).abs()) / 0.2);
            let half = 0.3;
            take(f, k, p0.p);
            if i == 0 {
                let s = &mut f.brain.accordion[k];
                s.is = Is::Round;
                s.foe_z = p0.z;
            } else {
                between(
                    f,
                    k,
                    at(geom::add(p0.p, geom::scale(e, -half + wob)), p0.z),
                    at(geom::add(p0.p, geom::scale(e, half + wob)), p0.z),
                    9,
                    0.75,
                );
                f.brain.accordion[k].foe_z = p0.z;
            }
        } else {
            // first the front end, then the back one
            let front = smooth(u * 1.15);
            let rear = smooth((u - 0.55) / 0.45);
            let a = at(
                lerp(
                    geom::add(p0.p, geom::scale(e, -0.3)),
                    geom::add(p1.p, geom::scale(e, -0.3)),
                    rear,
                ),
                mix(p0.z, p1.z, rear),
            );
            let z = at(
                lerp(
                    geom::add(p0.p, geom::scale(e, 0.3)),
                    geom::add(p1.p, geom::scale(e, 0.3)),
                    front,
                ),
                mix(p0.z, p1.z, front),
            );
            take(f, k, lerp(p0.p, p1.p, 0.5 * (front + rear)));
            between(f, k, a, z, 9, 0.75 + 2.6 * dmath::sin(PI * clamp(u * 1.05, 0.0, 1.0)));
            f.brain.accordion[k].foe_z = mix(p0.z, p1.z, 0.5 * (front + rear));
        }
    } else if b < FLAT {
        // the stairs go up under him: he falls on the spot, rolled up
        if !c.up && b + 1e-9 >= UP {
            c.up = true;
            f.ev("accc_up", k as i64, Vec::<Value>::new());
        }
        let last = stair(FLOPS.len() as f64, c.side);
        let mid = stair(1.75, c.side);
        let u = smooth((b - UP) / 0.8);
        let q = mix_at(last, mid, u);
        let bob = 0.12 * dmath::sin(TAU * 2.0 * b).abs();
        take(f, k, q.p);
        let s = &mut f.brain.accordion[k];
        let r = 0.62;
        s.is = Is::Wheel;
        s.pleats = 11;
        s.ends = [at(q.p, q.z + r + bob), at(q.p, q.z + r + bob)];
        s.arch = r;
        s.foe_z = q.z + bob;
        s.turned =
            c.side * TAU * (0.6 * (b - FLOPS[2]).max(0.0) + 0.22 * (b - FLOPS[2]).max(0.0) * (b - FLOPS[2]).max(0.0));
        if c.ticks < TICKS.len() && b + 1e-9 >= TICKS[c.ticks] {
            c.ticks += 1;
            let dmg = DMG_TICK * sway(f, k);
            soft_blow(f, k, q.p, dmg, "stair");
            f.ev("accc_tick", k as i64, vec![iv(c.ticks as i64)]);
        }
    } else {
        // flat: he slides, and through, and
        if !c.flat {
            c.flat = true;
            f.ev("accc_flat", k as i64, Vec::<Value>::new());
        }
        let q = stair(1.75, c.side);
        let foot = at(on(c.side, FOOT + 0.2, LINE - 0.4), 0.0);
        let post = at(seen_at(c.side * std::f64::consts::SQRT_2 * lim, 0.0), 0.0);
        let u = clamp((b - FLAT) / (THROUGH - FLAT), 0.0, 1.0);
        let v = clamp((b - THROUGH) / (POST - THROUGH), 0.0, 1.0);
        let head = |x: f64| -> At {
            if x < 1.0 {
                mix_at(q, foot, x * x * (1.5 - 0.5 * x))
            } else {
                mix_at(foot, post, clamp(x - 1.0, 0.0, 1.0))
            }
        };
        let x = u + v;
        let (a, z) = (head((x - 0.32).max(0.0)), head((x + 0.12).min(2.0)));
        take(f, k, head(x).p);
        between(f, k, a, z, 7, 0.35);
        f.brain.accordion[k].foe_z = head(x).z;
        if !c.through && b + 1e-9 >= THROUGH {
            c.through = true;
            f.ev("accc_through", k as i64, vec![fv(foot.p[0]), fv(foot.p[1])]);
        }
        if b + 1e-9 >= POST {
            f.ev("accc_post", k as i64, vec![fv(post.p[0]), fv(post.p[1])]);
            end(f, k);
            release(f, k, geom::scale(post.p, -1.0), 0.9);
            set_fold(f, k, Fold::Sprung);
            // (the engine's own slam would come on top of it)
            let q = &mut f.brain.pacing;
            q.t_slam[o] = t;
            q.t_flown[o] = t;
            q.slam_armed[o] = false;
            // it still stands there, its arms round nobody
            let s = &mut f.brain.accordion[k];
            s.t_let = t;
            s.mode = Mode::Sulk { t1: t + 0.9 * beat };
            s.t_free = t + 1.25 * beat;
            blow(f, k, post.p, DMG_POST, "post");
            return;
        }
    }
    f.brain.accordion[k].stairs = Some(c);
}
