//! YOUR TURN, the Marimba's first special: for once the bandana comes off its eyes. It throws it round the enemy's head and
//! puts the mallet into the enemy's hand, and the enemy, blindfolded and dizzy, hits a corner post and its own head with it.
//! The second time in a fight the whole joke takes half as long. A bandana that misses wraps a corner post, and the Marimba
//! politely gives the post its turn: the post never misses.

use super::*;

/// The beats of one YOUR TURN.
struct Clock {
    throw: f64,
    wrap: f64,
    /// The mallet leaves the Marimba, and is in the enemy's hand.
    give: (f64, f64),
    /// The stamps; the first `lost` of them are heard at the post.
    taps: &'static [f64],
    /// The swing at the post: it is drawn back, lands, and the stick springs back. (`None`: the short one has no post.)
    post: Option<(f64, f64, f64)>,
    /// When the enemy sets off toward the stamps, swings, and is hit by its own mallet.
    comes: f64,
    swing: f64,
    bonk: f64,
    /// The bandana and the mallet leave for home, pass the Dad, are home; the end.
    home: (f64, f64, f64),
    end: f64,
}

const LONG: Clock = Clock {
    throw: 0.5,
    wrap: 1.5,
    give: (2.5, 3.0),
    taps: &[3.0, 4.0, 5.0, 7.0, 8.0, 9.0],
    post: Some((5.2, 6.0, 6.5)),
    comes: 6.9,
    swing: 9.0,
    bonk: 10.0,
    home: (10.5, 11.0, 11.5),
    end: 12.0,
};

const SHORT: Clock = Clock {
    throw: 0.5,
    wrap: 1.5,
    give: (1.75, 2.25),
    taps: &[3.0],
    post: None,
    comes: 2.4,
    swing: 4.0,
    bonk: 5.0,
    home: (5.1, 5.5, 5.9),
    end: 6.0,
};

/// The post's turn: the mallet is on its way to it, there; the post bends, lets go; the mallet is at the enemy, and home.
const P_GIVE: (f64, f64) = (2.0, 2.6);
const P_BEND: (f64, f64) = (3.0, 4.0);
const P_HITS: f64 = 4.5;
const P_HOME: (f64, f64) = (4.8, 5.75);
const P_END: f64 = 6.0;

/// How far from its mark the bandana still finds the enemy.
const FINDS: f64 = 1.4;
/// Where the enemy stands to whack a post (from the corner's middle, as a share of the ring), and how far from the Marimba
/// it stops.
const AT_POST: f64 = 0.6;
const BEFORE: f64 = 1.75;
/// Damage, in points of a hundred.
const DMG_WRAP: f64 = 1.5;
const DMG_FACE: f64 = 2.8;
const DMG_BONK: f64 = 3.5;
const DMG_POST: f64 = 4.0;

/// One YOUR TURN.
#[derive(Clone, Copy, Debug)]
pub struct Turn {
    t0: f64,
    short: bool,
    /// Where the bandana is thrown to; whether it is on its way, and whom it wrapped (`Some(None)`: the enemy).
    mark: Option<V2>,
    wrapped: Option<Option<usize>>,
    /// Which stamps there have been, and which of the other moments.
    taps: usize,
    done: u32,
    /// The corner the enemy staggers to, and where it stands when it comes to the Marimba.
    corner: usize,
    from: V2,
    /// Where the mallet was when it was last let go, and the way the enemy swings.
    head: [f64; 3],
    way: f64,
    side: f64,
}

#[cfg(test)]
impl Turn {
    /// Its beat now.
    pub(super) fn at(&self, f: &Fight) -> f64 {
        (f.t - self.t0) / f.rules.beat
    }
}

/// Starts it.
pub(super) fn start(f: &mut Fight, k: usize) {
    let t0 = on_beat(f, k);
    let s = &mut f.brain.marimba[k];
    s.turns += 1;
    let short = s.turns > 1;
    let head = s.head;
    let side = s.lean;
    s.turn = Some(Turn {
        t0,
        short,
        mark: None,
        wrapped: None,
        taps: 0,
        done: 0,
        corner: 0,
        from: [0.0; 2],
        head,
        way: 0.0,
        side,
    });
    f.ev("mba_start", k as i64, vec![bv(short)]);
}

/// Its end, whatever ended it.
fn end(f: &mut Fight, k: usize) {
    if f.brain.marimba[k].foe.is_some() && f.brain.marimba[k].flight.is_none() {
        let p = f.balls[1 - k].p;
        release(f, k, geom::scale(p, -1.0), 0.0);
    }
    let t = f.t;
    let s = &mut f.brain.marimba[k];
    s.turn = None;
    s.eyes = s.covered();
    s.holder = 0;
    s.me_z = 0.0;
    s.t_free = s.t_free.max(t);
    f.ev("mba_end", k as i64, Vec::<Value>::new());
}

/// The corner nearest to `p`.
fn corner_near(p: V2) -> usize {
    let far = |i: usize| -geom::dot(CORNERS[i], p);
    (0..4).min_by(|&i, &j| far(i).total_cmp(&far(j))).unwrap_or(0)
}

/// da-DUM: how high the Marimba is `b` beats after the start, for stamps on `taps`.
fn stamps(taps: &[f64], b: f64) -> f64 {
    taps.iter().fold(0.0, |z: f64, &at| {
        let little = arch((b - at + 0.72) / 0.36) * 0.22;
        let big = arch((b - at + 0.34) / 0.34) * 0.5;
        z.max(if (at - 0.72..at).contains(&b) {
            little.max(big)
        } else {
            0.0
        })
    })
}

/// Its step.
pub(super) fn step(f: &mut Fight, k: usize, dt: f64) {
    let Some(mut q) = f.brain.marimba[k].turn else { return };
    let beat = f.rules.beat;
    let o = 1 - k;
    let b = (f.t - q.t0) / beat + 1e-9;
    let c = if q.short { &SHORT } else { &LONG };
    let torn = q.wrapped == Some(None) && f.brain.marimba[k].flight.is_none() && b < c.bonk && gripped(f, o);
    if torn || (lost(f, k) && !hugged(f, k)) {
        // something else has one of them: the party is over
        end(f, k);
        return;
    }
    if b > 0.15 {
        f.brain.marimba[k].eyes = 1;
    }
    let foe = f.balls[o].p;
    look(f, k, foe, dt);
    // the bandana
    if q.mark.is_none() {
        shoulder(f, k, dt, 9.0);
        if b >= c.throw {
            let me = f.balls[k].p;
            let secs = (c.wrap - b) * beat;
            let to = geom::add(foe, crate::brain::lead(f, me, o, secs));
            let to = inside(to, f.rules.a - radius(f, o));
            q.mark = Some(to);
            f.ev(
                "mba_throw",
                k as i64,
                vec![fv(me[0]), fv(me[1]), fv(q.t0 + c.wrap * beat), fv(to[0]), fv(to[1])],
            );
        }
    } else if q.wrapped.is_none() {
        shoulder(f, k, dt, 9.0);
        if b >= c.wrap {
            wrap(f, k, &mut q);
        }
    } else if let Some(Some(i)) = q.wrapped {
        if posts_turn(f, k, &mut q, i, b, dt) {
            end(f, k);
            return;
        }
    } else if enemys_turn(f, k, &mut q, c, b, dt) {
        end(f, k);
        return;
    }
    f.brain.marimba[k].turn = Some(q);
}

/// The bandana is there: round the enemy's head, or round the nearest corner post.
fn wrap(f: &mut Fight, k: usize, q: &mut Turn) {
    let o = 1 - k;
    let foe = f.balls[o].p;
    let mark = q.mark.unwrap_or(foe);
    let hit = gap(mark, foe) <= FINDS && free(f, o);
    let i = corner_near(if hit { foe } else { mark });
    let at = if hit { foe } else { geom::scale(CORNERS[i], f.rules.a) };
    q.corner = i;
    q.from = foe;
    q.wrapped = Some((!hit).then_some(i));
    f.ev("mba_wrap", k as i64, vec![fv(at[0]), fv(at[1]), bv(hit), iv(i as i64)]);
    if hit {
        soft_blow(f, k, foe, DMG_WRAP, "wrap");
        let b = &mut f.balls[o];
        b.slow = 0.0;
        b.boost = 0.0;
        take(f, k, foe);
        f.brain.marimba[k].does = 2;
    }
}

/// The mallet flies from where it was to `to` (`u` 0 to 1), `high` above the straight way.
fn flies(f: &mut Fight, k: usize, from: [f64; 3], to: [f64; 3], u: f64, high: f64) {
    let u = clamp(u, 0.0, 1.0);
    let p = lerp([from[0], from[1]], [to[0], to[1]], u);
    put_head(f, k, p, mix(from[2], to[2], u) + high * arch(u));
    f.brain.marimba[k].holder = 3;
}

/// Where the mallet's head hangs on the Marimba's shoulder.
fn on_shoulder(f: &Fight, k: usize) -> [f64; 3] {
    let me = f.balls[k].p;
    [me[0] + REST[0], me[1] + REST[1], REST_Z]
}

/// The enemy has the bandana on: says whether it is over.
fn enemys_turn(f: &mut Fight, k: usize, q: &mut Turn, c: &Clock, b: f64, dt: f64) -> bool {
    let o = 1 - k;
    let beat = f.rules.beat;
    let when = |at: f64| q.t0 + at * beat;
    let (t_give, t_post, t_swing, t_bonk) = (
        when(c.give.1),
        when(c.post.map_or(0.0, |p| p.1)),
        when(c.swing),
        when(c.bonk),
    );
    let (t_dad, t_home) = (when(c.home.1), when(c.home.2));
    // the stamps
    f.brain.marimba[k].me_z = stamps(c.taps, b);
    if q.taps < c.taps.len() && b >= c.taps[q.taps] {
        let me = f.balls[k].p;
        let i = q.taps + if q.short { 3 } else { 0 };
        q.taps += 1;
        f.ev("mba_tap", k as i64, vec![iv(i as i64), fv(me[0]), fv(me[1])]);
    }
    let me = f.balls[k].p;
    let lim = f.rules.a - radius(f, o);
    let post = geom::scale(CORNERS[q.corner], f.rules.a);
    let there = geom::scale(CORNERS[q.corner], f.rules.a * AT_POST);
    // where the enemy is
    let does = f.brain.marimba[k].does;
    if b < c.bonk {
        let wobble = |p: V2, to: V2, n: f64, u: f64| {
            let side = perp(unit(geom::sub(to, p)));
            geom::scale(side, 0.3 * dmath::sin(PI * n * u) * arch(u))
        };
        let (p, does) = match c.post {
            Some((back, _, face)) if b < c.comes => {
                let from = c.give.1;
                if b < from {
                    (q.from, 2)
                } else {
                    let u = clamp((b - from) / (back + 0.2 - from), 0.0, 1.0);
                    let p = geom::add(lerp(q.from, there, smooth(u)), wobble(q.from, there, 5.0, u));
                    // the stick springs back into its face
                    let v = (b - face) / 0.4;
                    let p = geom::add(p, geom::scale(CORNERS[q.corner], -0.28 * settle(v)));
                    (p, if b < back { 3 } else { 4 })
                }
            }
            _ => {
                let from = if c.post.is_some() {
                    geom::add(there, geom::scale(CORNERS[q.corner], -0.28))
                } else {
                    q.from
                };
                // (toward the camera the floor is foreshortened: there it stops earlier)
                let deep = geom::dot(unit(geom::sub(from, me)), D2).abs();
                let to = toward(me, from, BEFORE + 0.8 * deep);
                let u = clamp((b - c.comes) / (c.swing - 0.35 - c.comes), 0.0, 1.0);
                let p = geom::add(lerp(from, to, smooth(u)), wobble(from, to, 4.0, u));
                (
                    p,
                    if b < c.comes {
                        2
                    } else if b < c.swing - 0.6 {
                        3
                    } else {
                        4
                    },
                )
            }
        };
        // (it never jumps, wherever the Marimba goes meanwhile)
        let was = foe_at(f, k);
        let most = 7.0 * dt;
        let to = geom::sub(inside(p, lim), was);
        let d = geom::norm(to);
        let p = if d > most {
            geom::add(was, geom::scale(to, most / d))
        } else {
            geom::add(was, to)
        };
        take_whole(f, k, p);
        f.brain.marimba[k].does = does;
    } else if does == 0 && f.brain.marimba[k].flight.is_none() {
        // (it has landed)
        f.brain.marimba[k].foe_z = 0.0;
    }
    let foe = f.balls[o].p;
    let hand = |z: f64| {
        let sway = 0.35 * dmath::sin(2.0 * PI * b);
        [foe[0] + 0.95 * S2 + 0.2 * sway, foe[1] - 0.95 * S2 + 0.2 * sway, z]
    };
    // the mallet
    if b < c.give.0 {
        shoulder(f, k, dt, 9.0);
        q.head = f.brain.marimba[k].head;
    } else if b < c.give.1 {
        if once(&mut q.done, 0, b, c.give.0) {
            let h = q.head;
            f.ev(
                "mba_give",
                k as i64,
                vec![fv(h[0]), fv(h[1]), fv(foe[0]), fv(foe[1]), fv(t_give)],
            );
        }
        let u = (b - c.give.0) / (c.give.1 - c.give.0);
        flies(f, k, q.head, hand(1.6), u, 1.3);
    } else if b < c.bonk {
        f.brain.marimba[k].holder = 1;
        held(f, k, q, c, b, (t_post, t_swing, t_bonk), me, post, hand(1.7));
    } else if once(&mut q.done, 5, b, c.bonk) {
        // BONK, on the back of its own head
        put_head(f, k, foe, 1.1);
        let s = &mut f.brain.marimba[k];
        s.holder = 3;
        q.head = [foe[0], foe[1], 1.1];
        f.ev("mba_bonk", k as i64, vec![fv(foe[0]), fv(foe[1])]);
        let hit = blow(f, k, foe, DMG_BONK, "own_head");
        if hit {
            cone(f, k);
            sweets(f, k, foe, 2, 1.6);
        }
        fling(f, k, dirv(q.way + 0.9 * q.side), 1.8, 0.9, 0.9);
    } else {
        // it hops up off the head, and flies home by way of the Dad
        let h = q.head;
        let up = [h[0], h[1], 1.9];
        let (leaves, at_dad, home) = c.home;
        if b < leaves {
            flies(f, k, h, up, (b - c.bonk) / (leaves - c.bonk), 0.7);
            return false;
        }
        let s = &f.brain.marimba[k];
        let dad = s.dad.filter(|d| f.t > d.up).map(|d| dad_at(d.u));
        if once(&mut q.done, 6, b, leaves) {
            q.from = dad.unwrap_or([0.0; 2]);
            q.corner = usize::from(dad.is_some());
            f.ev(
                "mba_home",
                k as i64,
                vec![fv(up[0]), fv(up[1]), fv(t_home), bv(dad.is_some()), fv(t_dad)],
            );
        }
        let by_dad = q.corner == 1;
        let rest = on_shoulder(f, k);
        let d = [q.from[0], q.from[1], 1.9];
        if !by_dad {
            flies(f, k, up, rest, (b - leaves) / (home - leaves), 0.8);
        } else if b < at_dad {
            flies(f, k, up, d, (b - leaves) / (at_dad - leaves), 0.6);
        } else {
            if once(&mut q.done, 7, b, at_dad) {
                bandage(f, k, 1);
            }
            flies(f, k, d, rest, (b - at_dad) / (home - at_dad), 0.9);
        }
        if b >= home {
            let s = &mut f.brain.marimba[k];
            s.holder = 0;
            s.eyes = s.covered();
        }
    }
    b >= c.end
}

/// The enemy has the mallet in its hand: it whacks the post, the stick whacks it; it whacks where the Marimba was, and the
/// mallet goes all the way round and finds the back of its own head.
#[allow(clippy::too_many_arguments)]
fn held(
    f: &mut Fight,
    k: usize,
    q: &mut Turn,
    c: &Clock,
    b: f64,
    (t_post, t_swing, t_bonk): (f64, f64, f64),
    me: V2,
    post: V2,
    hand: [f64; 3],
) {
    let foe = f.balls[1 - k].p;
    // over its shoulder, away from `at`, and down on it
    let swing = |f: &mut Fight, at: V2, z: f64, from: f64, to: f64| {
        let dir = unit(geom::sub(at, foe));
        let up = geom::sub(foe, geom::scale(dir, 0.9));
        if b >= to - 0.22 {
            let beat = f.rules.beat;
            falls(f, k, at, z, (to - b) * beat, 0.22 * beat);
        } else {
            steer(f, k, up, 3.3, f.rules.dt, mix(8.0, 24.0, smooth((b - from) / 0.5)));
        }
    };
    if let Some((back, hits, face)) = c.post
        && b < c.comes
    {
        let at = geom::scale(CORNERS[q.corner], geom::norm(post) * S2 - 0.12);
        if once(&mut q.done, 1, b, back) {
            f.ev("mba_wind", k as i64, vec![fv(t_post), fv(post[0]), fv(post[1])]);
        }
        if b < back {
            steer(f, k, [hand[0], hand[1]], hand[2], f.rules.dt, 24.0);
        } else if b < hits {
            swing(f, at, 1.0, back, hits);
        } else if b < face {
            // the stick bends round the post
            let u = (b - hits) / (face - hits);
            let bent = geom::add(at, geom::scale(perp(CORNERS[q.corner]), 0.25 * arch(u)));
            steer(f, k, bent, 1.0, f.rules.dt, 40.0);
        } else {
            let u = (b - face) / (c.comes - face);
            let near = geom::add(foe, geom::scale(CORNERS[q.corner], 0.35));
            let p = lerp(near, [hand[0], hand[1]], smooth(u));
            steer(f, k, p, mix(1.1, hand[2], u) + 0.8 * arch(u), f.rules.dt, 40.0);
        }
        if once(&mut q.done, 2, b, hits) {
            let i = q.corner as i64;
            f.ev("mba_post", k as i64, vec![fv(post[0]), fv(post[1]), iv(i)]);
        }
        if once(&mut q.done, 3, b, face) {
            f.ev("mba_face", k as i64, vec![fv(foe[0]), fv(foe[1])]);
            if soft_blow(f, k, foe, DMG_FACE, "own_face") {
                cone(f, k);
                sweets(f, k, foe, 1, 1.4);
            }
        }
        return;
    }
    if b < c.swing {
        let from = (c.swing - 1.2).max(c.comes);
        if b < from {
            steer(f, k, [hand[0], hand[1]], hand[2], f.rules.dt, 24.0);
        } else {
            swing(f, me, 0.9, from, c.swing);
        }
        return;
    }
    let to = angle(geom::sub(me, foe));
    if once(&mut q.done, 4, b, c.swing) {
        // the Marimba leans aside
        q.way = to;
        let lean = geom::scale(perp(dirv(to)), -q.side);
        f.ev("mba_lean", k as i64, vec![fv(lean[0]), fv(lean[1])]);
        f.ev(
            "mba_swing",
            k as i64,
            vec![fv(t_swing), fv(t_bonk), fv(to + PI), fv(q.side)],
        );
    }
    // out of sight, and back from behind
    let u = clamp((b - c.swing) / (c.bonk - c.swing), 0.0, 1.0);
    let r = mix(BEFORE, 0.25, u * u) + 4.6 * arch(u);
    let p = geom::add(foe, geom::scale(dirv(q.way + q.side * PI * smooth(u)), r));
    let left = (c.bonk - b) * f.rules.beat;
    if left < 0.06 {
        falls(f, k, foe, 1.1, left, 0.06);
    } else {
        steer(f, k, p, 0.9 + 0.5 * arch(u), f.rules.dt, 60.0);
    }
}

/// The bandana is round a corner post: the post has its turn. Says whether it is over.
fn posts_turn(f: &mut Fight, k: usize, q: &mut Turn, i: usize, b: f64, dt: f64) -> bool {
    let o = 1 - k;
    let beat = f.rules.beat;
    let when = |at: f64| q.t0 + at * beat;
    let (t_give, t_lets, t_hits, t_home) = (when(P_GIVE.1), when(P_BEND.1), when(P_HITS), when(P_HOME.1));
    let post = geom::scale(CORNERS[i], f.rules.a);
    let up = [post[0], post[1], 3.0];
    let foe = f.balls[o].p;
    if b < P_GIVE.0 {
        shoulder(f, k, dt, 9.0);
        q.head = f.brain.marimba[k].head;
    } else if b < P_GIVE.1 {
        if once(&mut q.done, 0, b, P_GIVE.0) {
            let h = q.head;
            f.ev(
                "mba_give",
                k as i64,
                vec![fv(h[0]), fv(h[1]), fv(post[0]), fv(post[1]), fv(t_give)],
            );
        }
        flies(f, k, q.head, up, (b - P_GIVE.0) / (P_GIVE.1 - P_GIVE.0), 0.8);
    } else if b < P_BEND.1 {
        if once(&mut q.done, 1, b, P_BEND.0) {
            f.ev("mba_bend", k as i64, vec![iv(i as i64), fv(t_lets)]);
        }
        // the post bends outward, away from the enemy
        let u = smooth((b - P_BEND.0) / (P_BEND.1 - P_BEND.0 - 0.1));
        let out = unit(geom::sub(post, foe));
        steer(
            f,
            k,
            geom::add(post, geom::scale(out, 1.1 * u)),
            3.0 - 0.9 * u,
            dt,
            40.0,
        );
        let s = &mut f.brain.marimba[k];
        s.holder = 5;
        q.head = s.head;
    } else if b < P_HITS {
        if once(&mut q.done, 2, b, P_BEND.1) {
            q.from = foe;
            f.ev("mba_spring", k as i64, vec![fv(foe[0]), fv(foe[1]), fv(t_hits)]);
        }
        let u = (b - P_BEND.1) / (P_HITS - P_BEND.1);
        let d = geom::sub(foe, q.from);
        let far = geom::norm(d);
        q.from = geom::add(q.from, geom::scale(d, (20.0 * dt / far.max(1e-6)).min(1.0)));
        flies(f, k, q.head, [q.from[0], q.from[1], 0.9], u, 0.6);
    } else {
        if once(&mut q.done, 3, b, P_HITS) {
            q.head = [q.from[0], q.from[1], 0.9];
            let way = geom::sub(foe, post);
            if blow(f, k, foe, DMG_POST, "post_spring") {
                cone(f, k);
                sweets(f, k, foe, 2, 1.6);
                if free(f, o) {
                    fling(f, k, way, 2.4, 1.0, 1.0);
                }
            }
        }
        let h = q.head;
        let up = [h[0], h[1], 1.9];
        if b < P_HOME.0 {
            flies(f, k, h, up, (b - P_HITS) / (P_HOME.0 - P_HITS), 0.4);
        } else {
            if once(&mut q.done, 4, b, P_HOME.0) {
                f.ev(
                    "mba_home",
                    k as i64,
                    vec![fv(up[0]), fv(up[1]), fv(t_home), iv(0), fv(t_home)],
                );
            }
            let rest = on_shoulder(f, k);
            flies(f, k, up, rest, (b - P_HOME.0) / (P_HOME.1 - P_HOME.0), 0.9);
            if b >= P_HOME.1 {
                let s = &mut f.brain.marimba[k];
                s.holder = 0;
                s.eyes = s.covered();
            }
        }
    }
    b >= P_END
}

/// How it moves meanwhile: to where the enemy will come for the noise, or near the post.
pub(super) fn want(f: &mut Fight, k: usize, v: &View) -> Option<Want> {
    let q = f.brain.marimba[k].turn?;
    let b = (f.t - q.t0) / v.beat;
    let c = if q.short { &SHORT } else { &LONG };
    Some(match q.wrapped {
        None => go(v, toward(v.foe, v.me, 2.2), 0.6),
        Some(Some(i)) if b < P_GIVE.1 => go(v, geom::scale(CORNERS[i], 1.25), 1.1),
        Some(Some(_)) => blocks::keep(v, 2.6, 0.8),
        Some(None) if b < c.swing - 1.0 && !q.short => {
            // across the middle from the post, a little to the side, so that both are seen
            let away = geom::scale(CORNERS[q.corner], -0.75);
            let side = geom::scale(perp(CORNERS[q.corner]), 0.3 * q.side);
            go(v, geom::add(away, side), 1.0)
        }
        Some(None) if b < c.comes => go(v, toward(q.from, [0.0; 2], 3.0), 1.3),
        Some(None) => go(v, v.me, 0.0),
    })
}
