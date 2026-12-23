//! His level 3 special, LOVE AT FIRST SIGHT (form 1's SUSPENSION), nine beats: a real bull comes over the ropes and stops nose
//! to nose with somebody in horns, ears and a bell. A clonk. He hangs a wreath of flowers round the horns. Two hearts. The
//! enemy bolts, the bull gallops after it, and what it is after is the wreath: SLURP. It turns round, wiggles, and sits
//! down on its new friend, on the note the Habanera still owes. Then it gets up and leaves the way it came. It is never
//! hurt, and it is never anywhere but behind the enemy's tail or on top of it.
//!
//! Events: `bhl_start`, `bhl_pose` (30 a second while the bull is there), and on their beats ([`BEATS`]) `bhl_thump` three
//! times, `bhl_look`, `bhl_clonk`, `bhl_wreath`, `bhl_heart` twice, `bhl_bolt`, `bhl_hoof`, `bhl_slurp`, `bhl_turn`,
//! `bhl_wiggle` twice, `bhl_sit`, `bhl_up`, `bhl_moo`, `bhl_end`; `bhl_off` when something breaks it off. Hits: `slurp`, `whump`.

use bf_core::dmath::{self, PI};
use bf_core::event::Value;

use super::{
    U2, after_special, angle, carry_me, clamp, dirv, far, fs, gripped, inside, iv, lerp, might, release, seen_at,
    set_down, smooth, sway, take, torn_off,
};
use crate::fight::{Fight, radius};
use crate::geom::{self, V2};

/// What happens when, in beats from the start.
const BEATS: [(f64, &str, i64); 24] = [
    (0.17, "thump", 0),
    (0.33, "thump", 1),
    (LANDS, "thump", 2),
    (1.0, "look", 0),
    (1.25, "clonk", 0),
    (1.5, "wreath", 0),
    (2.0, "heart", 0),
    (2.5, "heart", 1),
    (BOLT, "bolt", 0),
    (3.5, "hoof", 0),
    (3.75, "hoof", 1),
    (4.0, "hoof", 2),
    (4.25, "hoof", 3),
    (4.5, "hoof", 4),
    (4.75, "hoof", 5),
    (SLURP, "slurp", 0),
    (TURN, "turn", 0),
    (6.5, "wiggle", 0),
    (HOP, "wiggle", 1),
    (SIT, "sit", 0),
    (UP, "up", 0),
    (LOOSE, "loose", 0),
    (8.5, "moo", 0),
    (9.0, "end", 0),
];
const LANDS: f64 = 0.5;
const BOLT: f64 = 3.0;
const SLURP: f64 = 5.0;
const TURN: f64 = 6.0;
const HOP: f64 = 6.75;
const SIT: f64 = 7.0;
const UP: f64 = 8.0;
/// The enemy is let go a little after that.
const LOOSE: f64 = 8.25;
/// The bull's middle to the enemy: nose to nose, on the gallop, with its tongue out, and when it sits.
const NOSE: f64 = 2.3;
const BEHIND: f64 = 2.45;
const TONGUE: f64 = 2.7;
const SITS: f64 = 0.8;
/// The loop they run, as the camera sees it: how wide, how deep, and how far its middle is moved toward the camera.
const LOOP: (f64, f64, f64) = (1.75, 1.15, 0.35);
/// Radians of its gallop for a ring unit.
const STRIDE: f64 = 3.0;
const DMG_SLURP: f64 = 2.0;
const DMG_WHUMP: f64 = 11.0;

/// A LOVE AT FIRST SIGHT under way.
#[derive(Clone, Debug)]
pub struct Bull {
    t0: f64,
    /// Its way in: from outside the ropes to where it stops.
    from: V2,
    stop: V2,
    /// The enemy: from where, and where the two meet.
    x0: V2,
    x: V2,
    /// He: from where, beside the two, and at the back while they run.
    m0: V2,
    p: V2,
    back: V2,
    /// The chase: the bull's stop, the enemy's place, the loop; and how far along it each point is.
    way: Vec<V2>,
    along: Vec<f64>,
    /// The bull: where, how high, its nose, what it does, its gallop, and how far along the chase it is.
    at: V2,
    z: f64,
    th: f64,
    gait: i64,
    step: f64,
    ran: f64,
    /// Where it was when it turned, and when it sat.
    turned: Option<(V2, f64)>,
    rose: Option<V2>,
    done: usize,
    t_pose: f64,
}

impl Bull {
    /// The point `s` units along the chase.
    fn on_way(&self, s: f64) -> V2 {
        let i = self.along.partition_point(|&a| a <= s).clamp(1, self.along.len() - 1);
        let (a, b) = (self.along[i - 1], self.along[i]);
        lerp(
            self.way[i - 1],
            self.way[i],
            clamp((s - a) / (b - a).max(1e-9), 0.0, 1.0),
        )
    }

    /// Which way the chase goes there.
    fn heading(&self, s: f64) -> V2 {
        geom::sub(self.on_way(s + 0.1), self.on_way(s - 0.1))
    }

    /// How far along the chase the enemy is, `w` beats from the start.
    fn fled(&self, w: f64) -> f64 {
        let u = clamp((w - BOLT) / (SLURP - BOLT), 0.0, 1.0);
        let (a, b) = (self.along[1], self.along[self.along.len() - 1]);
        a + (b - a) * u * (0.62 + 0.38 * u)
    }

    /// The bull looks along `v` a little more each step.
    fn faces(&mut self, v: V2, rate: f64, dt: f64) {
        if geom::norm(v) > 1e-6 {
            self.th += geom::wrap(angle(v) - self.th) * (1.0 - dmath::exp(-rate * dt));
        }
    }
}

/// Starts it, on an even beat.
pub(super) fn start(f: &mut Fight, k: usize, t0: f64) {
    let o = 1 - k;
    let (x0, m0) = (f.balls[o].p, f.balls[k].p);
    let (lo, lk) = (f.rules.a - radius(f, o), f.rules.a - radius(f, k));
    let (ax, ay) = (geom::dot(x0, U2), geom::dot(x0, super::D2));
    // it comes from the side where there is more room beside the enemy, and the enemy backs off to have some
    let side = if ax > 0.0 { -1.0 } else { 1.0 };
    let x = inside(seen_at(-side * clamp(ax.abs(), 0.5, 1.4), clamp(ay, -0.55, 0.45)), lo);
    let from = seen_at(side * 5.6, -1.6);
    let d = super::unit(geom::sub(x, from));
    let stop = geom::sub(x, geom::scale(d, NOSE));
    let p = inside(geom::add(x, seen_at(-side * 0.75, -1.25)), lk);
    let back = inside(seen_at(-side * 0.25, -2.75), lk);
    // the loop: away from the bull, round by the camera, and to the side it came from
    let (rx, ry, cy) = LOOP;
    let (qx, qy) = (geom::dot(x, U2), geom::dot(x, super::D2) - cy);
    let a0 = dmath::atan2(qy / ry, qx / rx);
    let end = PI / 2.0 - side * 0.95;
    let mut turn = geom::wrap(end - a0);
    if turn * side > -2.6 {
        turn -= side * dmath::TAU;
    }
    let (n, mut way) = (48, vec![stop, x]);
    for i in 1..=n {
        let u = f64::from(i) / f64::from(n);
        let a = a0 + turn * u;
        let e = dirv(a);
        let on = seen_at(rx * e[0], ry * e[1] + cy);
        // (from where it stands on to the loop)
        way.push(inside(lerp(x, on, smooth(u * 4.0)), lo));
    }
    let mut along = vec![0.0];
    for w in way.windows(2) {
        along.push(along[along.len() - 1] + far(w[0], w[1]));
    }
    let s = Bull {
        t0,
        from,
        stop,
        x0,
        x,
        m0,
        p,
        back,
        way,
        along,
        at: from,
        z: 0.0,
        th: angle(d),
        gait: 2,
        step: 0.0,
        ran: 0.0,
        turned: None,
        rose: None,
        done: 0,
        t_pose: -1.0,
    };
    let mut data = fs(&[t0]);
    for q in [from, stop, x, p] {
        data.extend(fs(&q));
    }
    f.brain.baritone[k].bell = true;
    f.brain.baritone[k].bull = Some(s);
    take(f, k, x0, true);
    f.ev("bhl_start", k as i64, data);
}

/// It is over, or broken off.
fn end(f: &mut Fight, k: usize, off: bool) {
    if f.brain.baritone[k].foe.is_some() {
        let way = geom::sub(f.balls[1 - k].p, f.balls[k].p);
        release(f, k, way, 0.0);
    }
    set_down(f, k);
    f.brain.baritone[k].bull = None;
    let kb = super::beat_now(f, k);
    after_special(f, k, if off { kb + 1 } else { kb }, 8);
    f.ev(if off { "bhl_off" } else { "bhl_end" }, k as i64, Vec::<Value>::new());
}

/// The bull's own doings at `w` beats.
fn moves(s: &mut Bull, foe: V2, w: f64, dt: f64) {
    let was = s.at;
    let come = super::unit(geom::sub(s.stop, s.from));
    if w < LANDS {
        // over the ropes in one bound
        let (u, to) = (w / LANDS, geom::sub(s.stop, geom::scale(come, 1.1)));
        s.at = lerp(s.from, to, u);
        s.z = 1.6 * 4.0 * u * (1.0 - u);
        s.gait = 2;
    } else if w < BOLT + 0.35 {
        // skids, and stands there
        let u = clamp((w - LANDS) / 0.5, 0.0, 1.0);
        s.at = geom::sub(s.stop, geom::scale(come, 1.1 * (1.0 - u) * (1.0 - u)));
        s.z = 0.0;
        s.gait = 0;
        s.faces(geom::sub(foe, s.at), 14.0, dt);
    } else if w < TURN {
        let gap = if w < SLURP - 0.5 { BEHIND } else { TONGUE };
        let to = s.fled(w) - gap;
        if to > s.ran {
            s.ran += (to - s.ran) * (1.0 - dmath::exp(-15.0 * dt));
        }
        s.at = s.on_way(s.ran);
        s.gait = if w < SLURP { 1 } else { 3 };
        s.step += far(s.at, was) * STRIDE;
        let look = if w < SLURP - 0.4 {
            s.heading(s.ran)
        } else {
            geom::sub(foe, s.at)
        };
        s.faces(look, 13.0, dt);
    } else if w < UP {
        let (q0, th0) = *s.turned.get_or_insert((s.at, s.th));
        let way = super::unit(geom::sub(foe, q0));
        let near = geom::sub(foe, geom::scale(way, 1.9));
        let u = smooth((w - TURN) / 0.45);
        s.th = th0 + PI * u;
        s.at = lerp(q0, near, u);
        s.gait = 4;
        if w >= HOP {
            // up, and down
            let u = clamp((w - HOP) / (SIT - HOP), 0.0, 1.0);
            s.at = lerp(near, geom::sub(foe, geom::scale(way, SITS)), u);
            s.z = 0.55 * 4.0 * u * (1.0 - u);
            s.gait = 5;
        }
    } else {
        let q = *s.rose.get_or_insert(s.at);
        let to = seen_at(5.8 * if geom::dot(q, U2) > 0.0 { 1.0 } else { -1.0 }, -1.8);
        let u = clamp((w - UP - 0.1) / 0.9, 0.0, 1.0);
        s.at = lerp(q, to, u * u);
        s.z = 1.7 * dmath::sin(PI * clamp((u - 0.45) / 0.55, 0.0, 1.0));
        s.gait = 6;
        s.step += far(s.at, was) * STRIDE;
        s.faces(geom::sub(to, q), 9.0, dt);
    }
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let o = 1 - k;
    let Some(mut s) = f.brain.baritone[k].bull.take() else {
        return;
    };
    let w = (f.t - s.t0) / f.rules.beat;
    if torn_off(f, k) || (w < LOOSE && gripped(f, o)) {
        f.brain.baritone[k].bull = Some(s);
        end(f, k, true);
        return;
    }
    let held = w < LOOSE;
    if held {
        let at = if w < BOLT {
            lerp(s.x0, s.x, smooth(w / 0.9))
        } else {
            s.on_way(s.fled(w))
        };
        let look = if w < BOLT {
            geom::scale(geom::sub(s.stop, s.x), if w < 0.2 { 0.0 } else { 1.0 })
        } else if w < SLURP {
            s.heading(s.fled(w))
        } else {
            [0.0; 2]
        };
        let st = &mut f.brain.baritone[k];
        st.foe_does = 7;
        st.foe_z = 0.0;
        if geom::norm(look) > 1e-9 {
            st.foe_th += geom::wrap(angle(look) - st.foe_th) * (1.0 - dmath::exp(-16.0 * dt));
        }
        take(f, k, at, true);
        let me = if w < BOLT {
            lerp(s.m0, s.p, smooth(w / 0.9))
        } else {
            lerp(s.p, s.back, smooth((w - BOLT) / 1.1))
        };
        carry_me(f, k, me);
    }
    let foe = f.balls[o].p;
    moves(&mut s, foe, w, dt);
    if f.t >= s.t_pose {
        s.t_pose = f.t + 1.0 / 30.0 - 1e-9;
        let mut data = fs(&[s.at[0], s.at[1], s.z, s.th]);
        data.push(iv(s.gait));
        data.push(Value::Float(s.step));
        f.ev("bhl_pose", k as i64, data);
    }
    while s.done < BEATS.len() && w + 1e-9 >= BEATS[s.done].0 {
        let (_, what, i) = BEATS[s.done];
        s.done += 1;
        match what {
            "end" => {
                f.brain.baritone[k].bull = Some(s);
                end(f, k, false);
                return;
            }
            "loose" => {
                let way = geom::sub(foe, s.at);
                release(f, k, way, 0.0);
                let b = &mut f.balls[o];
                b.stun = b.stun.max(0.4 * f.rules.beat);
                set_down(f, k);
            }
            "slurp" => {
                f.ev("bhl_slurp", k as i64, fs(&foe));
                let dmg = DMG_SLURP * sway(f);
                f.damage(k, o, dmg * might(f, k), "slurp", foe, 0);
            }
            "sit" => {
                f.ev("bhl_sit", k as i64, fs(&foe));
                let dmg = DMG_WHUMP * sway(f);
                f.damage(k, o, dmg * might(f, k), "whump", foe, 0);
            }
            "thump" | "heart" | "hoof" | "wiggle" => f.ev(&format!("bhl_{what}"), k as i64, vec![iv(i)]),
            _ => f.ev(&format!("bhl_{what}"), k as i64, Vec::<Value>::new()),
        }
        if f.balls[o].hp <= 0.0 {
            break;
        }
    }
    f.brain.baritone[k].bull = Some(s);
}
