//! GRANDMA'S TURN, the Marimba's second special: a loop catches the enemy and pulls it up, where a piñata belongs. The Marimba's
//! biggest swing of the fight misses it, because somebody pulls the rope; so Grandma shuffles in, hands over her bag, takes the
//! mallet and waits. A loop that comes up empty costs the enemy a slipper instead, and that never misses.

use super::*;
use crate::brain::tells::{self, Shape};

/// The beats: the loop locks, is pulled; the Marimba's swing; the mallet at the Dad's, and home; Grandma sets out, is there, takes
/// the mallet, has it on her shoulder, waits, BONK; the rope snaps, the enemy is in the corner; the end.
const LOCK: f64 = 0.5;
const PULL: f64 = 1.0;
const WHIFF: f64 = 2.0;
const TONK: f64 = 2.5;
const BACK_HOME: f64 = 3.2;
const SETS_OUT: f64 = 2.5;
const THERE: f64 = 5.0;
const TAKES: f64 = 6.0;
const ON_SHOULDER: f64 = 7.0;
const WAITS: f64 = 8.0;
const BONK: f64 = 9.0;
const SNAP: f64 = 10.0;
const CRASH: f64 = 10.5;
const LEAVES: f64 = 11.0;
const GONE: f64 = 13.0;
/// If the loop is empty: she looks at it (when she is there), takes off a slipper, and throws it.
const SHOE: f64 = 6.0;
const THROW: f64 = 7.0;
/// Beats from the slap to the end.
const AFTER: f64 = 0.75;

/// How fast the loop's shadow follows, and how far from its middle it still catches.
const LOOP_V: f64 = 3.4;
const CATCH: f64 = 0.95;
/// Where the enemy hangs: at most this far from the ring's middle, this high; how long the rope is, how wide it swings, and how
/// far the pull on the rope lifts it.
const MIDDLE: f64 = 1.0;
const HANGS: f64 = 1.2;
const ROPE: f64 = 1.5;
const SWINGS: f64 = 0.55;
const YANK: f64 = 1.3;
/// Where the Marimba and Grandma stand, from the enemy: across the screen, and toward the camera.
const MY_PLACE: V2 = [1.95, 0.55];
const HER_PLACE: V2 = [0.95, 0.55];
/// The slipper: how fast it flies, turns (radians a second), and how fast once it is tired of it; the beats after which it
/// hurries, and goes straight.
const SLIPPER_V: f64 = 6.5;
const SLIPPER_W: f64 = 3.6;
const SLIPPER_V2: f64 = 12.0;
const HURRIES: f64 = 2.0;
const STRAIGHT: f64 = 3.0;

/// Damage, in points of a hundred; and what every cone adds to her whack.
const DMG_BONK: f64 = 9.0;
const DMG_CONE: f64 = 0.8;
const DMG_ROUND: f64 = 1.5;
const DMG_CORNER: f64 = 2.5;
const DMG_SLIPPER: f64 = 6.0;

/// One GRANDMA'S TURN.
#[derive(Clone, Copy, Debug)]
pub struct Gran {
    t0: f64,
    /// The loop's shadow; where the enemy hangs from; whether it was caught, and where.
    at: V2,
    hangs: V2,
    caught: Option<V2>,
    /// The side she and the Marimba stand on: 1 the left of the screen (the enemy flies off to the right).
    side: f64,
    done: u32,
    /// Where the mallet was let go.
    head: [f64; 3],
    /// Where the Dad was when it found him.
    dad: Option<V2>,
    /// The slipper: where, how high, which way; and when it says so again.
    slipper: Option<(V2, f64, f64)>,
    t_said: f64,
    slapped: Option<f64>,
    /// Where the rope let the enemy go.
    snapped: V2,
}

#[cfg(test)]
impl Gran {
    /// Its beat now.
    pub(super) fn at(&self, f: &Fight) -> f64 {
        (f.t - self.t0) / f.rules.beat
    }
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = on_beat(f, k);
    let foe = f.balls[1 - k].p;
    let s = &mut f.brain.marimba[k];
    let head = s.head;
    s.gran = Some(Gran {
        t0,
        at: geom::scale(foe, 0.3),
        hangs: [0.0; 2],
        caught: None,
        side: 1.0,
        done: 0,
        head,
        dad: None,
        slipper: None,
        t_said: 0.0,
        slapped: None,
        snapped: [0.0; 2],
    });
    f.ev("mbb_start", k as i64, Vec::<Value>::new());
}

/// Its end, whatever ended it.
fn end(f: &mut Fight, k: usize, q: &Gran) {
    if f.brain.marimba[k].foe.is_some() && f.brain.marimba[k].flight.is_none() {
        let p = f.balls[1 - k].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
    }
    let there = f.t >= q.t0 + SETS_OUT * f.rules.beat;
    if there && q.done & (1 << OUT) == 0 {
        out(f, k, q);
    }
    let t = f.t;
    let s = &mut f.brain.marimba[k];
    s.gran = None;
    s.holder = 0;
    s.t_free = s.t_free.max(t);
    f.ev("mbb_end", k as i64, Vec::<Value>::new());
}

/// A place beside the hanging enemy: `p` across the screen (on their side) and toward the camera.
fn beside(q: &Gran, p: V2) -> V2 {
    let across = geom::scale(U2, -q.side * p[0]);
    geom::add(q.hangs, geom::add(across, geom::scale(D2, p[1])))
}

/// Where Grandma stands, and where she comes in: under the lowest rope of the nearer upper side.
fn her_place(q: &Gran) -> V2 {
    beside(q, HER_PLACE)
}

fn her_door(q: &Gran) -> V2 {
    let p = her_place(q);
    if q.side > 0.0 { [-3.45, p[1]] } else { [p[0], -3.45] }
}

/// Which moment is which ([`once`]).
const OUT: u32 = 30;

/// She shuffles out.
fn out(f: &mut Fight, k: usize, q: &Gran) {
    let (p, d) = (her_place(q), her_door(q));
    let when = f.t + (GONE - LEAVES) * f.rules.beat;
    f.ev(
        "mbb_out",
        k as i64,
        vec![fv(p[0]), fv(p[1]), fv(d[0]), fv(d[1]), fv(when)],
    );
}

/// How high the pull on the rope lifts the enemy at the beat `b`.
fn yanked(b: f64) -> f64 {
    let up = settle((b - WHIFF + 0.14) / 0.35);
    let down = smooth((b - WHIFF - 0.6) / 0.7);
    if b < WHIFF - 0.14 { 0.0 } else { YANK * up * (1.0 - down) }
}

/// Where the enemy is on its rope at the beat `b`, and how high.
fn on_rope(q: &Gran, was: V2, b: f64) -> (V2, f64, i64) {
    if b >= BONK {
        // twice round the beam
        let a = 2.0 * TAU * clamp((b - BONK) / (SNAP - BONK), 0.0, 1.0);
        let p = geom::add(q.hangs, geom::scale(U2, q.side * ROPE * dmath::sin(a)));
        return (p, HANGS + ROPE * (1.0 - dmath::cos(a)), 6);
    }
    let u = settle((b - PULL) / 0.8);
    // it swings to and fro, and at the BONK it comes by the middle, away from her
    let much = SWINGS * smooth((b - PULL - 0.3) / 1.5);
    let x = much * dmath::sin(PI * (b - BONK)) * q.side;
    let p = geom::add(lerp(was, q.hangs, u), geom::scale(U2, x));
    (p, HANGS * u + yanked(b) + 0.12 * arch(u), 5)
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut q) = f.brain.marimba[k].gran else { return };
    let beat = f.rules.beat;
    let o = 1 - k;
    let b = (f.t - q.t0) / beat + 1e-9;
    let torn = q.caught.is_some() && b < CRASH && gripped(f, o);
    if torn || (lost(f, k) && !hugged(f, k)) {
        end(f, k, &q);
        return;
    }
    let lim = f.rules.a - radius(f, o);
    let foe = f.balls[o].p;
    look(f, k, if b < PULL { foe } else { q.hangs }, dt);
    if b < PULL {
        loop_comes(f, k, &mut q, b, dt);
        f.brain.marimba[k].gran = Some(q);
        return;
    }
    if once(&mut q.done, 1, b, PULL) {
        let hit = gap(q.at, foe) <= CATCH && free(f, o);
        let p = if hit { foe } else { q.at };
        // it hangs near the middle, rather behind it, so that there is room in front
        q.hangs = inside(geom::add(geom::scale(p, 0.4), geom::scale(D2, -0.45)), MIDDLE);
        q.side = if geom::dot(q.hangs, U2) >= 0.0 { 1.0 } else { -1.0 };
        q.caught = hit.then_some(foe);
        if hit {
            let b = &mut f.balls[o];
            b.slow = 0.0;
            b.boost = 0.0;
        }
        let (kind, h) = (if hit { "mbb_caught" } else { "mbb_empty" }, q.hangs);
        f.ev(kind, k as i64, vec![fv(h[0]), fv(h[1]), fv(HANGS), fv(p[0]), fv(p[1])]);
    }
    if let Some(was) = q.caught
        && b < SNAP
    {
        let (p, z, does) = on_rope(&q, was, b);
        take(f, k, inside(p, lim));
        let s = &mut f.brain.marimba[k];
        s.foe_z = z;
        s.does = does;
    }
    mallet(f, k, &mut q, b, dt);
    grandma(f, k, &mut q, b);
    if q.caught.is_some() {
        bonk(f, k, &mut q, b);
        if b >= LEAVES {
            end(f, k, &q);
            return;
        }
    } else {
        slipper(f, k, &mut q, b, dt);
        if q.slapped.is_some_and(|t| f.t >= t + AFTER * beat) {
            end(f, k, &q);
            return;
        }
    }
    f.brain.marimba[k].gran = Some(q);
}

/// The shadow of the loop follows the enemy, and locks.
fn loop_comes(f: &mut Fight, k: usize, q: &mut Gran, b: f64, dt: f64) {
    let o = 1 - k;
    shoulder(f, k, dt, 9.0);
    let foe = f.balls[o].p;
    let lim = f.rules.a - radius(f, o);
    let left = (PULL - LOCK) * f.rules.beat;
    let to = geom::add(foe, crate::brain::lead(f, f.balls[k].p, o, left));
    let to = inside(to, lim);
    if b < LOCK {
        let d = geom::sub(to, q.at);
        let far = geom::norm(d);
        q.at = geom::add(q.at, geom::scale(d, (LOOP_V * 2.0 * dt / far.max(1e-6)).min(1.0)));
    } else if once(&mut q.done, 0, b, LOCK) {
        // it can reach a little further in the last moment
        let d = geom::sub(to, q.at);
        let far = geom::norm(d);
        q.at = geom::add(q.at, geom::scale(d, (0.5 / far.max(1e-6)).min(1.0)));
        let (at, t1) = (q.at, q.t0 + PULL * f.rules.beat);
        f.ev("mbb_lock", k as i64, vec![fv(at[0]), fv(at[1]), fv(t1)]);
        tells::publish(f, k, Shape::Circle { c: at, r: CATCH }, t1);
    }
}

/// The mallet: the great swing, by the Dad and home; into Grandma's hand, onto her shoulder, down; and home.
fn mallet(f: &mut Fight, k: usize, q: &mut Gran, b: f64, dt: f64) {
    let me = f.balls[k].p;
    let rest = [me[0] + REST[0], me[1] + REST[1], REST_Z];
    let her = her_place(q);
    let fly = |f: &mut Fight, from: [f64; 3], to: [f64; 3], u: f64, high: f64| {
        let u = clamp(u, 0.0, 1.0);
        put_head(
            f,
            k,
            lerp([from[0], from[1]], [to[0], to[1]], u),
            mix(from[2], to[2], u) + high * arch(u),
        );
    };
    if b < WHIFF {
        let dir = unit(geom::sub(q.hangs, me));
        let up = geom::sub(me, geom::scale(dir, 1.1));
        let beat = f.rules.beat;
        let there = [q.hangs[0], q.hangs[1], 1.0];
        if b >= WHIFF - 0.24 {
            falls(f, k, q.hangs, 1.0, (WHIFF - b) * beat, 0.24 * beat);
        } else {
            steer(f, k, up, 3.9, dt, 16.0);
        }
        q.head = there;
        return;
    }
    if once(&mut q.done, 2, b, WHIFF) {
        let h = q.hangs;
        f.ev("mbb_whiff", k as i64, vec![fv(h[0]), fv(h[1])]);
        let s = &f.brain.marimba[k];
        q.dad = s.dad.filter(|d| f.t > d.up).map(|d| dad_at(d.u));
    }
    if b < BACK_HOME {
        f.brain.marimba[k].holder = 3;
        let out = geom::add(q.hangs, geom::scale(D2, -2.6));
        let far = q.dad.unwrap_or(out);
        let far = [far[0], far[1], 1.9];
        if b < TONK {
            fly(f, q.head, far, (b - WHIFF) / (TONK - WHIFF), 0.7);
        } else {
            if once(&mut q.done, 3, b, TONK) && q.dad.is_some() {
                bandage(f, k, 2);
            }
            fly(f, far, rest, (b - TONK) / (BACK_HOME - TONK), 1.6);
        }
        q.head = f.brain.marimba[k].head;
        return;
    }
    if q.caught.is_none() || b < TAKES {
        f.brain.marimba[k].holder = 0;
        shoulder(f, k, dt, 12.0);
        q.head = f.brain.marimba[k].head;
        return;
    }
    let back = [her[0] - 0.42 * S2 * q.side, her[1] + 0.42 * S2 * q.side, 1.75];
    let foe = f.balls[1 - k].p;
    if b < ON_SHOULDER {
        f.brain.marimba[k].holder = 2;
        fly(f, q.head, back, smooth((b - TAKES) / 0.6), 0.2);
    } else if b < BONK {
        f.brain.marimba[k].holder = 2;
        // nothing. nothing. and then, with no wind-up at all:
        if b >= BONK - 0.16 {
            let beat = f.rules.beat;
            falls(f, k, foe, HANGS, (BONK - b) * beat, 0.16 * beat);
        } else {
            steer(f, k, [back[0], back[1]], back[2], dt, 30.0);
        }
    } else if b < SNAP {
        f.brain.marimba[k].holder = 2;
        if b >= BONK + 0.2 {
            steer(f, k, [back[0], back[1]], back[2], dt, 16.0);
        }
        q.head = f.brain.marimba[k].head;
    } else if b < CRASH {
        f.brain.marimba[k].holder = 3;
        fly(f, q.head, rest, (b - SNAP) / (CRASH - SNAP), 0.5);
    } else {
        f.brain.marimba[k].holder = 0;
        shoulder(f, k, dt, 12.0);
    }
}

/// Grandma: she shuffles in; what she does then depends on what is in the loop.
fn grandma(f: &mut Fight, k: usize, q: &mut Gran, b: f64) {
    let (p, d) = (her_place(q), her_door(q));
    let at = vec![fv(p[0]), fv(p[1])];
    if once(&mut q.done, 4, b, SETS_OUT) {
        let t1 = q.t0 + THERE * f.rules.beat;
        f.ev(
            "mbb_in",
            k as i64,
            vec![fv(d[0]), fv(d[1]), fv(p[0]), fv(p[1]), fv(t1)],
        );
    }
    if q.caught.is_none() {
        if once(&mut q.done, 5, b, THERE) {
            f.ev("mbb_look", k as i64, at.clone());
        }
        if once(&mut q.done, 6, b, SHOE) {
            f.ev("mbb_shoe", k as i64, at);
        }
        return;
    }
    for (i, beat, kind) in [
        (5, THERE, "mbb_bag"),
        (6, TAKES, "mbb_take"),
        (7, ON_SHOULDER, "mbb_shoulder"),
        (8, WAITS, "mbb_waits"),
        (9, SNAP, "mbb_back"),
    ] {
        if once(&mut q.done, i, b, beat) {
            f.ev(kind, k as i64, at.clone());
        }
    }
    if once(&mut q.done, 10, b, CRASH) {
        // she takes one
        let s = &f.brain.marimba[k];
        let near = (0..s.sweets.len()).min_by(|&i, &j| gap(s.sweets[i].p, p).total_cmp(&gap(s.sweets[j].p, p)));
        if let Some(i) = near {
            let w = eat(f, k, i, 3);
            f.ev("mbb_one", k as i64, vec![iv(w.id), fv(w.p[0]), fv(w.p[1])]);
        }
    }
    if once(&mut q.done, OUT, b, LEAVES - 0.01) {
        out(f, k, q);
    }
}

/// BONK, twice round the beam, and off into the corner.
fn bonk(f: &mut Fight, k: usize, q: &mut Gran, b: f64) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    let when = |at: f64| q.t0 + at * f.rules.beat;
    let (half, whole, lands) = (when(BONK + 0.5), when(SNAP), when(CRASH));
    if once(&mut q.done, 11, b, BONK) {
        let s = &mut f.brain.marimba[k];
        let n = std::mem::take(&mut s.cones);
        f.ev("mbb_bonk", k as i64, vec![fv(foe[0]), fv(foe[1]), iv(n)]);
        f.ev("mbb_round", k as i64, vec![iv(0), fv(half)]);
        // one falls right before her feet
        let feet = geom::add(her_place(q), geom::scale(U2, 0.5 * q.side));
        sweet(f, k, foe, feet, n % 10, 0.4);
        sweets(f, k, foe, 3 + n as usize, 2.4);
        blow(f, k, foe, DMG_BONK + DMG_CONE * n as f64, "grandma");
    }
    if once(&mut q.done, 12, b, BONK + 0.5) {
        f.ev("mbb_round", k as i64, vec![iv(1), fv(whole)]);
        soft_blow(f, k, foe, DMG_ROUND, "round");
    }
    let lim = f.rules.a - radius(f, o);
    let corner = geom::scale(U2, q.side * lim / S2);
    if once(&mut q.done, 13, b, SNAP) {
        q.snapped = foe;
        f.ev(
            "mbb_snap",
            k as i64,
            vec![fv(foe[0]), fv(foe[1]), fv(corner[0]), fv(corner[1]), fv(lands)],
        );
    }
    if b >= SNAP && q.done & (1 << 14) == 0 {
        let u = clamp((b - SNAP) / (CRASH - SNAP), 0.0, 1.0);
        take(f, k, lerp(q.snapped, corner, u));
        let s = &mut f.brain.marimba[k];
        s.foe_z = HANGS * (1.0 - u * u) + 1.1 * arch(u);
        s.does = 1;
    }
    if once(&mut q.done, 14, b, CRASH) {
        f.ev("mbb_crash", k as i64, vec![fv(corner[0]), fv(corner[1])]);
        release(f, k, geom::scale(corner, -1.0), 0.5);
        blow(f, k, corner, DMG_CORNER, "corner");
        let t = f.t;
        let p = &mut f.brain.pacing;
        p.t_slam[o] = t;
        p.slam_armed[o] = false;
    }
}

/// The slipper: slow, round corners, and it never misses.
fn slipper(f: &mut Fight, k: usize, q: &mut Gran, b: f64, dt: f64) {
    if b < THROW || q.slapped.is_some() {
        return;
    }
    let o = 1 - k;
    let (t, foe) = (f.t, f.balls[o].p);
    let her = her_place(q);
    let (mut p, mut z, mut a) = q.slipper.unwrap_or_else(|| {
        // it sets off the wrong way, on purpose
        (her, 1.0, angle(geom::sub(foe, her)) + 1.2 * q.side)
    });
    if once(&mut q.done, 7, b, THROW) {
        f.ev("mbb_throw", k as i64, vec![fv(p[0]), fv(p[1])]);
    }
    let to = geom::sub(foe, p);
    let flown = b - THROW;
    let turn = geom::wrap(angle(to) - a);
    let (v, w) = if flown < HURRIES {
        (SLIPPER_V, SLIPPER_W)
    } else {
        (SLIPPER_V2, if flown < STRAIGHT { 3.0 * SLIPPER_W } else { 1e3 })
    };
    a += clamp(turn, -w * dt, w * dt);
    p = geom::add(p, geom::scale(dirv(a), v * dt));
    p = inside(p, f.rules.a + 0.9);
    z += (1.0 + 0.25 * dmath::sin(1.5 * PI * flown) - z) * (1.0 - dmath::exp(-6.0 * dt));
    q.slipper = Some((p, z, a));
    if t >= q.t_said {
        q.t_said = t + 1.0 / 30.0 - 1e-9;
        f.ev("mbb_fly", k as i64, vec![fv(p[0]), fv(p[1]), fv(z)]);
    }
    if gap(p, foe) > radius(f, o) + 0.2 {
        return;
    }
    q.slapped = Some(t);
    f.ev("mbb_slap", k as i64, vec![fv(foe[0]), fv(foe[1])]);
    if blow(f, k, foe, DMG_SLIPPER, "slipper") {
        cone(f, k);
        sweets(f, k, foe, 3, 1.8);
        if free(f, o) {
            fling(f, k, dirv(a), 2.6, 1.0, 1.1);
        }
    }
}

/// How it moves meanwhile: beside its piñata, a mallet's length away.
pub(super) fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    let q = f.brain.marimba[k].gran?;
    let b = (f.t - q.t0) / v.beat;
    Some(if b < PULL {
        go(v, toward(q.at, v.me, 2.0), 0.9)
    } else if q.caught.is_some() || b < THERE {
        go(v, beside(&q, MY_PLACE), 1.9)
    } else {
        blocks::keep(v, 2.4, 0.7)
    })
}
