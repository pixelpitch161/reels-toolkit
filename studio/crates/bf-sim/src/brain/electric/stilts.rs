//! ELECTRIC's TAPPING, form 2: two-handed tapping with two feet. Eleven beats, the timeline is
//! [`bf_core::thunder::legs`].
//!
//! Two bolts, left and right, and it stands on them (1.5). It walks over its enemy, a foot a beat and then two (2 to 6.5): every foot
//! comes down on its own side of it and kicks it inward, so that it stays between the legs. A foot either side fences it in (7, 7.5), a
//! beat of nothing, and the Electric **sits down** on it (9, on the 1). It stays seated, and gets up. One time in eight it looks down at
//! its feet, they cross, and it sits down beside it.
//!
//! Events: `elb_rise` (left foot x, y, right foot x, y); `elb_foot` (which: 0 left, 1 right, from x, y, to x, y, when it leaves, when it
//! lands, its number, 1 if it fences); `elb_tap` (which foot, x, y, its number, 1 if it hit); `elb_fence` (x, y, 1 if the enemy is caught, 1 if
//! its legs are crossed); `elb_sit` (x, y, 1 on the enemy); `elb_up` (x, y); `elb_off` (it was broken off). Hits: `foot`, `sit`.

use super::*;

/// Where its feet are at first, right and left of it; how far apart they may be, and from the ring's middle.
const APART: f64 = 0.9;
const WIDEST: f64 = 2.6;
const NEAREST: f64 = 0.9;
const FEET: f64 = 2.75;
/// How far on its own side of the enemy a foot lands, how badly it aims, and how near it kicks.
const ASIDE: f64 = 0.45;
const DICE: f64 = 0.3;
const KICKS: f64 = 0.75;
const KICK: f64 = 0.3;
/// The fence: how far either side of the enemy, and how near the middle it must be.
const FENCED: f64 = 0.95;
const CAUGHT: f64 = 1.0;
/// Whoever is this near when it sits down beside its enemy hops.
const BESIDE: f64 = 1.6;
/// How high the ball is on its legs, in ring units as the picture draws it.
pub const TALL: f64 = 3.3;
/// How often it looks down at its feet.
const CROSSES: f64 = 0.125;
const DMG_FOOT: f64 = 1.4;
const DMG_SIT: f64 = 7.0;
const DMG_BESIDE: f64 = 2.0;

/// A foot on its way.
#[derive(Clone, Copy, Debug, Default)]
struct Swing {
    from: V2,
    to: V2,
    t0: f64,
    t1: f64,
}

/// The move, under way.
#[derive(Clone, Debug)]
pub struct Stilts {
    t0: f64,
    /// Where it stood when it began, and where its feet are, left and right.
    from: V2,
    feet: [V2; 2],
    swing: [Option<Swing>; 2],
    /// Steps set off, steps landed.
    off: usize,
    down: usize,
    crossed: bool,
    caught: bool,
    middle: V2,
    sat: bool,
    up: bool,
}

/// The move begins.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = on_beat(f, k);
    let me = inside(f.balls[k].p, 1.9);
    let crossed = f.rng.random() < CROSSES;
    let feet = [-1.0, 1.0].map(|x| inside(geom::add(me, geom::scale(U2, APART * x)), FEET));
    f.brain.electric[k].legs = Some(Stilts {
        t0,
        from: f.balls[k].p,
        feet,
        swing: [None; 2],
        off: 0,
        down: 0,
        crossed,
        caught: false,
        middle: me,
        sat: false,
        up: false,
    });
    let [l, r] = feet;
    f.ev("elb_rise", k as i64, vec![fv(l[0]), fv(l[1]), fv(r[0]), fv(r[1])]);
}

/// What a hit on it counts: half, up there.
pub(super) fn guard(f: &Fight, k: usize) -> f64 {
    if f.brain.electric[k].legs.is_some() { 0.5 } else { 1.0 }
}

/// All its steps, the two of the fence among them: when they land, and which foot (the right one first).
fn steps() -> [f64; 8] {
    let (s, f) = (legs::STEPS, legs::FENCE);
    [s[0], s[1], s[2], s[3], s[4], s[5], f[0], f[1]]
}

impl Stilts {
    /// Which way the Electric looks meanwhile: straight at us. It never looks down (but that one time).
    pub(super) fn looks(&self, _f: &Fight) -> V2 {
        D2
    }

    /// Where its feet are at time `t`.
    fn feet_at(&self, t: f64) -> [V2; 2] {
        [0, 1].map(|i| match self.swing[i] {
            Some(w) => lerp(w.from, w.to, thunder::ease(t, w.t0, w.t1)),
            None => self.feet[i],
        })
    }
}

/// It ends here.
fn over(f: &mut Fight, k: usize, broken: bool) {
    let t = f.t;
    f.brain.electric[k].legs = None;
    f.brain.electric[k].t_free = t + 0.5 * f.rules.beat;
    if f.brain.electric[k].foe.is_some() {
        let side = if f.rng.random() < 0.5 { -1.0 } else { 1.0 };
        release(f, k, geom::scale(U2, side), 0.8);
        f.brain.pacing.slam_armed[1 - k] = false;
    }
    set_down(f, k);
    if broken {
        f.ev("elb_off", k as i64, Vec::new());
    }
}

/// The move, this step.
pub(super) fn step(f: &mut Fight, k: usize) {
    let Some(mut q) = f.brain.electric[k].legs.clone() else {
        return;
    };
    let o = 1 - k;
    let (t, beat) = (f.t, f.rules.beat);
    let b = (t - q.t0) / beat;
    if lost(f, k) {
        over(f, k, true);
        return;
    }
    let all = steps();
    // a foot sets off
    if q.off < all.len() && b + 1e-6 >= all[q.off] - legs::SWING {
        let n = q.off;
        q.off += 1;
        let foot = 1 - n % 2;
        let side = if foot == 1 { 1.0 } else { -1.0 };
        let fence = n >= legs::STEPS.len();
        let lands = q.t0 + all[n] * beat;
        let foe = soon(f, k, lands - t);
        let to = if fence {
            let wide = FENCED + (radius(f, o) - f.rules.r).max(0.0);
            // (the second foot of the fence stands opposite the first, crossed or not)
            let mid = if n == 6 {
                foe
            } else {
                geom::add(q.feet[1], geom::scale(U2, -wide))
            };
            let mid = if n == 6 { mid } else { lerp(mid, foe, 0.35) };
            if n == 6 {
                q.middle = mid;
            } else {
                q.middle = lerp(q.middle, mid, 0.5);
            }
            let cross = if q.crossed { -0.55 } else { 1.0 };
            geom::add(q.middle, geom::scale(U2, side * wide * cross))
        } else {
            let (dx, dy) = (f.rng.uniform(-DICE, DICE), f.rng.uniform(-DICE, DICE));
            geom::add(foe, seen_at(side * ASIDE + dx, dy))
        };
        // no further from the foot it stands on than its legs allow, and no nearer
        let stands = q.feet[1 - foot];
        let rel = geom::sub(to, stands);
        let d = geom::norm(rel);
        let to = if d > WIDEST {
            geom::add(stands, geom::scale(rel, WIDEST / d))
        } else if d < NEAREST && !fence {
            geom::add(stands, geom::scale(U2, side * NEAREST))
        } else {
            to
        };
        let to = inside(to, FEET.min(f.rules.a - 0.2));
        let w = Swing {
            from: q.feet[foot],
            to,
            t0: t,
            t1: lands,
        };
        q.swing[foot] = Some(w);
        f.ev(
            "elb_foot",
            k as i64,
            vec![
                iv(foot as i64),
                fv(w.from[0]),
                fv(w.from[1]),
                fv(to[0]),
                fv(to[1]),
                fv(t),
                fv(lands),
                iv(n as i64),
                bv(fence),
            ],
        );
        if !fence {
            tells::publish(f, k, Shape::Circle { c: to, r: KICKS - 0.3 }, lands);
        }
    }
    // and lands
    for foot in 0..2 {
        let Some(w) = q.swing[foot] else { continue };
        if t + 1e-9 < w.t1 {
            continue;
        }
        q.swing[foot] = None;
        q.feet[foot] = w.to;
        let n = q.down;
        q.down += 1;
        let mut hit = false;
        let foe = f.balls[o].p;
        let grown = (radius(f, o) - f.rules.r).max(0.0);
        if n < legs::STEPS.len() && dist(foe, w.to) <= KICKS + grown && !f.balls[o].air {
            let dmg = DMG_FOOT * sway(f, k);
            hit = soft_blow(f, k, foe, dmg, "foot");
            if hit && free(f, o) && !footloose(f, o) {
                // toward the middle between its feet
                let mid = lerp(q.feet[0], q.feet[1], 0.5);
                let v = f.rules.v;
                let way = unit(geom::sub(mid, foe));
                let ball = &mut f.balls[o];
                if geom::norm(way) > 0.5 {
                    ball.v = geom::scale(way, v);
                }
                ball.boost = ball.boost.max(KICK);
            }
        }
        f.ev(
            "elb_tap",
            k as i64,
            vec![iv(foot as i64), fv(w.to[0]), fv(w.to[1]), iv(n as i64), bv(hit)],
        );
        if n + 1 == all.len() {
            // the fence is shut
            let mid = lerp(q.feet[0], q.feet[1], 0.5);
            q.caught = !q.crossed && dist(foe, mid) <= CAUGHT + grown && free(f, o) && touchable(f, o);
            q.middle = mid;
            if q.caught {
                take(f, k, foe);
                f.brain.electric[k].does = 5;
            }
            f.ev(
                "elb_fence",
                k as i64,
                vec![fv(mid[0]), fv(mid[1]), bv(q.caught), bv(q.crossed)],
            );
        }
    }
    // the ball, between its feet
    let feet = q.feet_at(t);
    let mid = lerp(feet[0], feet[1], 0.5);
    let u = thunder::ease(b, 0.0, legs::RISEN);
    let lim = f.rules.a - radius(f, k);
    let mut me = inside(lerp(q.from, mid, u), lim);
    let mut z = TALL * legs::tall(b);
    if !q.caught && q.down == all.len() {
        // (beside its enemy, then)
        let foe = f.balls[o].p;
        let away = geom::sub(q.middle, foe);
        if dist(q.middle, foe) < 1.3 && b < legs::SITS {
            let to = geom::add(
                foe,
                geom::scale(if geom::norm(away) > 0.05 { unit(away) } else { U2 }, 1.35),
            );
            q.middle = lerp(q.middle, inside(to, lim), 0.05);
        }
        me = inside(q.middle, lim);
    }
    if q.sat && q.caught {
        z = 0.62 + 0.2 * thunder::ease(b, legs::UP, legs::END);
        if b >= legs::UP {
            let v = clamp((b - legs::UP) / (legs::END - legs::UP), 0.0, 1.0);
            z = 0.62 * (1.0 - v) + 0.7 * dmath::sin(PI * v);
            me = inside(geom::add(q.middle, geom::scale(D2, 1.35 * v)), lim);
        }
    }
    carry_me(f, k, me);
    f.brain.electric[k].me_z = z;
    if q.caught {
        if gripped(f, o) {
            over(f, k, true);
            return;
        }
        let p = f.balls[o].p;
        take(f, k, lerp(p, inside(q.middle, f.rules.a - radius(f, o)), 0.08));
        f.brain.electric[k].does = if q.sat { 6 } else { 5 };
    }
    if !q.sat && b + 1e-6 >= legs::SITS {
        q.sat = true;
        let c = q.middle;
        f.ev("elb_sit", k as i64, vec![fv(c[0]), fv(c[1]), bv(q.caught)]);
        if q.caught {
            take(f, k, inside(q.middle, f.rules.a - radius(f, o)));
            f.brain.electric[k].does = 6;
            let dmg = DMG_SIT * sway(f, k) * TUNE;
            f.damage(k, o, dmg, "sit", c, 0);
        } else {
            let foe = f.balls[o].p;
            if dist(foe, c) <= BESIDE + (radius(f, o) - f.rules.r).max(0.0) {
                let dmg = DMG_BESIDE * sway(f, k);
                if soft_blow(f, k, foe, dmg, "sit") && free(f, o) {
                    f.knock(o, geom::sub(foe, c), 0.6);
                }
            }
        }
    }
    if q.sat && !q.up && b + 1e-6 >= if q.caught { legs::UP } else { legs::SITS + 0.8 } {
        q.up = true;
        f.ev("elb_up", k as i64, vec![fv(q.middle[0]), fv(q.middle[1])]);
    }
    if b + 1e-6 >= if q.caught { legs::END } else { legs::SITS + 1.4 } {
        over(f, k, false);
        return;
    }
    f.brain.electric[k].legs = Some(q);
}
