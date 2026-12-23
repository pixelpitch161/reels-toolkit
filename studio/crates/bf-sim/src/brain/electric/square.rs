//! ELECTRIC's DISTORTION, form 2: a round wave goes in, a square one comes out. Nine beats, the timeline is
//! [`bf_core::thunder::cube`].
//!
//! A square shadow runs after the enemy and locks (0.4), a stomp box as big as the ball comes down on it (1, CLANK). The Electric
//! hops on and treads the switch (3, CLICK), the box goes up (4), and the enemy is a **cube**. Nobody moves for a beat. It tries to roll
//! (5), tips over (6), and the Electric leans on it, looks the other way and shoves it edge by edge into the ropes (up to 9), where
//! it pops round again. A hard hit before the CLICK knocks the Electric off the box, and the enemy is free.
//!
//! The box caught nobody: the Electric goes and looks underneath, it comes down on the Electric (5), and for three beats the cube is the
//! Electric.
//!
//! Events: `ela_mark` (x, y, when it locks, when the box is down); `ela_lock` (x, y); `ela_clank` (x, y, 1 if somebody is in it);
//! `ela_click` (x, y); `ela_cube` (the way it will go: x, y of its middle, its edge, first tip x, y, shove x, y, how many edges, the room);
//! `ela_edge` (which one, x, y, way x, y); `ela_pop` (x, y, way x, y); `ela_under` (x, y: it goes to look); `ela_self` (x, y: the box is on
//! the Electric); `ela_whump` (x, y, which); `ela_round` (x, y: it is round again); `ela_off` (it was broken off). Hits: `clank`, `tip`, `edge`, `pop`, `own`.

use super::*;

/// How fast the mark runs after the enemy (units a second), how near its middle is caught, along the screen's two ways, and
/// how far from the ring's middle it may be.
const RUNS: f64 = 5.0;
const CATCHES: f64 = 0.85;
const INSIDE: f64 = 1.9;
/// How high the Electric stands on the box (ring units, as the picture draws it), and how high it hops.
pub const TOP: f64 = 1.35;
const HOPS: f64 = 0.9;
/// How far from the cube's middle it leans.
const LEAN: f64 = 1.25;
/// A hit this hard before the CLICK (points of 100) knocks it off.
const OFF_AT: f64 = 4.0;
const DMG_CLANK: f64 = 0.8;
const DMG_TIP: f64 = 1.2;
const DMG_EDGE: f64 = 0.8;
const DMG_POP: f64 = 4.4;
const DMG_SELF: f64 = 1.0;

/// The move, under way.
#[derive(Clone, Debug)]
pub struct Square {
    t0: f64,
    /// The mark, the box.
    c: V2,
    locked: bool,
    /// The box is down, and whether somebody is in it.
    down: bool,
    caught: bool,
    clicked: bool,
    plan: Option<cube::Plan>,
    /// Edges that are down.
    edges: i64,
    /// Where the Electric was when it set off for wherever it is going, and where it leans.
    from: V2,
    beside: V2,
    /// (its own box) how far that has got: 1 it goes to look, 2 it is in it, then its whumps, 9 done.
    own: i64,
}

/// The move begins.
pub(super) fn start(f: &mut Fight, k: usize) {
    let (t0, beat) = (on_beat(f, k), f.rules.beat);
    let c = inside(soon(f, k, 0.2), INSIDE);
    let from = f.balls[k].p;
    f.brain.electric[k].cube = Some(Square {
        t0,
        c,
        locked: false,
        down: false,
        caught: false,
        clicked: false,
        plan: None,
        edges: 0,
        from,
        beside: from,
        own: 0,
    });
    f.ev(
        "ela_mark",
        k as i64,
        vec![
            fv(c[0]),
            fv(c[1]),
            fv(t0 + cube::LOCK * beat),
            fv(t0 + cube::CLANK * beat),
        ],
    );
}

/// What a hit on it counts: under the box it is safe enough.
pub(super) fn guard(f: &Fight, k: usize) -> f64 {
    match &f.brain.electric[k].cube {
        Some(q) if q.own >= 2 && (f.t - q.t0) / f.rules.beat < cube::SQUARE => 0.3,
        Some(q) if q.caught => 0.6,
        _ => 1.0,
    }
}

impl Square {
    /// Which way the Electric looks meanwhile.
    pub(super) fn looks(&self, f: &Fight, k: usize) -> V2 {
        let b = (f.t - self.t0) / f.rules.beat;
        let me = f.balls[k].p;
        if !self.caught && self.down && self.own < 2 {
            // it looks: that is where it goes wrong
            return geom::sub(self.c, me);
        }
        match self.plan {
            Some(p) if b > cube::TIP => geom::scale(p.shove, -1.0),
            _ => {
                // toward us, or away from whatever it has done
                let away = unit(geom::sub(me, self.c));
                geom::add(D2, geom::scale(away, if b < cube::OFF { 0.0 } else { 0.6 }))
            }
        }
    }
}

/// Whether beat `at` of the move has just come.
fn now(f: &Fight, t0: f64, at: f64) -> bool {
    let b = (f.t - t0) / f.rules.beat;
    b + 1e-6 >= at && b - f.rules.dt / f.rules.beat + 1e-6 < at
}

/// It ends here.
fn over(f: &mut Fight, k: usize, broken: bool) {
    let t = f.t;
    f.brain.electric[k].cube = None;
    f.brain.electric[k].t_free = t + 0.5 * f.rules.beat;
    if f.brain.electric[k].foe.is_some() {
        let away = geom::sub(f.balls[1 - k].p, f.balls[k].p);
        release(f, k, away, 0.4);
    }
    set_down(f, k);
    if broken {
        f.ev("ela_off", k as i64, Vec::new());
    }
}

/// Which way the cube will go from `c`: the first tip where there is room, by dice, and the shove the way with the most room.
fn plan(f: &mut Fight, k: usize, c: V2) -> cube::Plan {
    let r = radius(f, 1 - k);
    let lim = f.rules.a - r;
    let edge = (2.0 * r).min(1.5);
    let ways: [V2; 4] = [[1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]];
    let open: Vec<V2> = ways
        .into_iter()
        .filter(|u| to_rope(c, *u, lim) >= edge - 1e-6)
        .collect();
    let first = if open.is_empty() {
        unit([if c[0] > 0.0 { -1.0 } else { 1.0 }, 0.0])
    } else {
        open[((f.rng.random() * open.len() as f64) as usize).min(open.len() - 1)]
    };
    let c1 = geom::add(c, geom::scale(first, edge.min(to_rope(c, first, lim))));
    // (not back the way it came, unless that is far the longest)
    let mut best = (f64::MIN, first);
    for u in ways {
        let room = to_rope(c1, u, lim);
        let score = room - if geom::dot(u, first) < -0.5 { 1.6 } else { 0.0 };
        if score > best.0 {
            best = (score, u);
        }
    }
    let room = to_rope(c1, best.1, lim);
    let n = ((room / edge - 0.05).ceil() as i64).clamp(1, 4);
    cube::Plan {
        c,
        edge,
        first,
        shove: best.1,
        n,
        room: room.min(edge * n as f64),
    }
}

/// The move, this step. `hurt`: how hard the Electric was just hit.
pub(super) fn step(f: &mut Fight, k: usize, hurt: f64) {
    let Some(mut q) = f.brain.electric[k].cube.clone() else {
        return;
    };
    let o = 1 - k;
    let beat = f.rules.beat;
    let b = (f.t - q.t0) / beat;
    let dt = f.rules.dt;
    if lost(f, k) && !q.clicked && q.own == 0 {
        over(f, k, true);
        return;
    }
    if !q.locked {
        let left = (cube::CLANK - b).max(0.0) * beat;
        let to = inside(soon(f, k, left), INSIDE);
        let way = geom::sub(to, q.c);
        let d = geom::norm(way);
        if d > 1e-6 {
            q.c = geom::add(q.c, geom::scale(way, (RUNS * dt).min(d) / d));
        }
        if b >= cube::LOCK {
            q.locked = true;
            f.ev("ela_lock", k as i64, vec![fv(q.c[0]), fv(q.c[1])]);
            tells::publish(f, k, Shape::Circle { c: q.c, r: 1.1 }, q.t0 + cube::CLANK * beat);
        }
    }
    if !q.down && b + 1e-6 >= cube::CLANK {
        q.down = true;
        let rel = geom::sub(f.balls[o].p, q.c);
        let grown = (radius(f, o) - f.rules.r).max(0.0);
        let in_it = geom::dot(rel, U2).abs().max(geom::dot(rel, D2).abs()) <= CATCHES + grown;
        q.caught = in_it && free(f, o) && touchable(f, o);
        q.from = f.balls[k].p;
        f.ev("ela_clank", k as i64, vec![fv(q.c[0]), fv(q.c[1]), bv(q.caught)]);
        if q.caught {
            take(f, k, q.c);
            f.brain.electric[k].does = 3;
            let dmg = DMG_CLANK * sway(f, k);
            soft_blow(f, k, q.c, dmg, "clank");
        }
    }
    if q.caught {
        caught(f, k, &mut q, b, hurt);
    } else if q.down {
        nobody(f, k, &mut q, b);
    }
    if f.brain.electric[k].cube.is_some() {
        f.brain.electric[k].cube = Some(q);
    }
}

/// Somebody is in the box.
fn caught(f: &mut Fight, k: usize, q: &mut Square, b: f64, hurt: f64) {
    let o = 1 - k;
    let beat = f.rules.beat;
    if gripped(f, o) {
        over(f, k, true);
        return;
    }
    if !q.clicked && hurt >= OFF_AT {
        over(f, k, true);
        return;
    }
    let lim = f.rules.a - radius(f, k);
    if b < cube::HOP {
        q.from = f.balls[k].p;
    }
    // the Electric: onto the box, a hop, the switch, off it again to its side
    if (cube::HOP..cube::OFF).contains(&b) {
        let u = clamp((b - cube::HOP) / (cube::ON - cube::HOP), 0.0, 1.0);
        carry_me(f, k, lerp(q.from, q.c, thunder::ease(u, 0.0, 1.0)));
        let jump = clamp((b - 2.55) / (cube::CLICK - 2.55), 0.0, 1.0);
        f.brain.electric[k].me_z =
            TOP * thunder::ease(u, 0.0, 0.8) + HOPS * dmath::sin(PI * u) + 0.5 * dmath::sin(PI * jump);
    }
    if !q.clicked && b + 1e-6 >= cube::CLICK {
        q.clicked = true;
        f.ev("ela_click", k as i64, vec![fv(q.c[0]), fv(q.c[1])]);
        // to the side where there is more room, and a little toward us
        let side = if geom::dot(q.c, U2) > 0.0 { -1.0 } else { 1.0 };
        q.from = q.c;
        q.beside = inside(geom::add(q.c, seen_at(1.75 * side, 0.35)), lim);
        let p = plan(f, k, q.c);
        q.plan = Some(p);
        f.ev(
            "ela_cube",
            k as i64,
            vec![
                fv(p.c[0]),
                fv(p.c[1]),
                fv(p.edge),
                fv(p.first[0]),
                fv(p.first[1]),
                fv(p.shove[0]),
                fv(p.shove[1]),
                iv(p.n),
                fv(p.room),
            ],
        );
    }
    let Some(p) = q.plan else {
        take(f, k, q.c);
        f.brain.electric[k].does = 3;
        return;
    };
    let at = p.at(b);
    if b >= cube::OFF {
        // off the box; then to its elbow's place, and after the cube
        let hop = clamp((b - cube::OFF) / 0.75, 0.0, 1.0);
        let mut me = lerp(q.c, q.beside, thunder::ease(hop, 0.0, 1.0));
        let mut z = TOP * (1.0 - hop * hop) + 0.35 * dmath::sin(PI * hop);
        if b > cube::TIP {
            let there = |b: f64| {
                let c = p.at(b);
                let c1 = if c.edges < 1 {
                    geom::add(p.c, geom::scale(p.first, p.edge))
                } else {
                    c.p
                };
                inside(geom::add(c1, geom::scale(p.shove, -LEAN * p.edge / 1.2)), lim)
            };
            let u = thunder::ease(b, cube::TIP + 0.05, cube::LEANS - 0.15);
            me = lerp(q.beside, there((b - 0.1).max(cube::TIP)), u);
            z = 0.25 * dmath::sin(PI * u);
        }
        carry_me(f, k, me);
        f.brain.electric[k].me_z = z.max(0.0);
    }
    take(f, k, at.p);
    let s = &mut f.brain.electric[k];
    s.does = if b < cube::BARE { 3 } else { 4 };
    s.foe_z = at.up.max(0.0);
    while q.edges < at.edges {
        q.edges += 1;
        let first = q.edges == 1;
        let way = if first { p.first } else { p.shove };
        let dmg = if first { DMG_TIP } else { DMG_EDGE } * sway(f, k);
        soft_blow(f, k, at.p, dmg, if first { "tip" } else { "edge" });
        f.ev(
            "ela_edge",
            k as i64,
            vec![iv(q.edges), fv(at.p[0]), fv(at.p[1]), fv(way[0]), fv(way[1])],
        );
    }
    if q.edges > p.n && f.brain.electric[k].foe.is_some() {
        // the rope: and it is round again
        let back = geom::scale(p.shove, -1.0);
        let bend = f.rng.uniform(-0.8, 0.8);
        let way = dirv(angle(back) + bend);
        slam(f, k, at.p, DMG_SLAM * 0.8);
        let dmg = DMG_POP * sway(f, k) * TUNE;
        f.damage(k, o, dmg, "pop", at.p, 0);
        f.ev(
            "ela_pop",
            k as i64,
            vec![fv(at.p[0]), fv(at.p[1]), fv(way[0]), fv(way[1])],
        );
        release(f, k, way, 1.0);
        f.brain.pacing.slam_armed[o] = false;
        over(f, k, false);
        f.brain.electric[k].t_free = f.t + 0.9 * beat;
    }
}

/// Nobody is in it: it looks underneath.
fn nobody(f: &mut Fight, k: usize, q: &mut Square, b: f64) {
    if lost(f, k) {
        over(f, k, true);
        return;
    }
    let me = f.balls[k].p;
    if q.own == 0 && b >= cube::CLANK + 0.9 {
        q.own = 1;
        q.from = me;
        f.ev("ela_under", k as i64, vec![fv(q.c[0]), fv(q.c[1])]);
    }
    if q.own == 0 {
        return;
    }
    let u = thunder::ease(b, cube::CLANK + 0.9, cube::UNDER);
    let mut p = lerp(q.from, q.c, u);
    if b >= cube::SQUARE {
        // a cube that means to stroll: two edges of a step, along the ring
        let way: V2 = if q.c[0] > 0.0 { [-1.0, 0.0] } else { [1.0, 0.0] };
        for at in cube::WHUMPS {
            let v = clamp((b - at + cube::FALL) / cube::FALL, 0.0, 1.0);
            p = geom::add(p, geom::scale(way, 1.2 * v * v));
        }
    }
    carry_me(f, k, inside(p, f.rules.a - radius(f, k)));
    if q.own == 1 && b + 1e-6 >= cube::ITSELF {
        q.own = 2;
        f.ev("ela_self", k as i64, vec![fv(q.c[0]), fv(q.c[1])]);
        own_blow(f, k, DMG_SELF);
    }
    for (i, at) in cube::WHUMPS.into_iter().enumerate() {
        if now(f, q.t0, at) {
            let p = f.balls[k].p;
            f.ev("ela_whump", k as i64, vec![fv(p[0]), fv(p[1]), iv(i as i64)]);
            own_blow(f, k, DMG_SELF);
        }
    }
    if b + 1e-6 >= cube::ROUND {
        let p = f.balls[k].p;
        f.ev("ela_round", k as i64, vec![fv(p[0]), fv(p[1])]);
        over(f, k, false);
    }
}
