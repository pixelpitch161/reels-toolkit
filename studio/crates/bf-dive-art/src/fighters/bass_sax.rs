//! Bass Sax, the pinball machine: pad bumpers that pop up out of the floor, steel balls that roll on and on, a whole stage that
//! tips like a marble maze, and two giant flippers at its front edge.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    if p.slot == Slot::Ability {
        rattles(fx, s, p, b);
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if it.came.name == "bumpers" {
        bumpers(fx, s, it, b);
    }
}

fn body(_: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability if who == p.who => works_the_buttons(b),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "bumpers" => bumped(s, it, b, who),
        _ => Body::SAME,
    }
}

/// The colours of its table.
const CREAM: V3 = [255.0, 240.0, 210.0];
const LAMP: V3 = [255.0, 214.0, 92.0];
const CHERRY: V3 = [214.0, 26.0, 52.0];
const RICH: V3 = [246.0, 172.0, 40.0];
const DEEP_BRASS: V3 = [178.0, 104.0, 30.0];

/// A round of the world: `r` round floor point `at`, `h` over the boards.
fn round(at: (f64, f64), r: f64, h: f64) -> Vec<P3> {
    let on = |i: u32| up(polar(at, f64::from(i) * dmath::TAU / 24.0, r), h);
    (0..24).map(on).collect()
}

/// The wall of a round thing between two heights, as wide as `r0` at its foot and `r1` at its top.
fn wall(at: (f64, f64), (r0, h0): (f64, f64), (r1, h1): (f64, f64)) -> [P3; 4] {
    [
        (at.0 - r0, at.1, h0),
        (at.0 + r0, at.1, h0),
        (at.0 + r1, at.1, h1),
        (at.0 - r1, at.1, h1),
    ]
}

// ---- Pad bumpers

/// In the beats of the move: when they pop up, how far apart its blows are, and when the enemy is out.
const POPS: f64 = -1.0;
const DING: f64 = 0.2;
/// How far off the middle of its square a bumper stands, away from whom it has between it and the other one, how big it is, and
/// how far somebody has to go to touch it from the middle of the square beside it.
const ASIDE: f64 = 8.0;
const CAP: f64 = 42.0;
const TOUCHES: f64 = 100.0 - CAP - MID;

/// A pad bumper on floor point `at`, `out` of the floor (0 to 1 and a bit over that), `lit` up, and `pressed` by whoever ran
/// into it.
fn bumper(fx: &mut Fx, at: (f64, f64), out: f64, lit: f64, pressed: f64) {
    if out <= 0.02 {
        return;
    }
    let (high, wide) = (54.0 * out * (1.0 - 0.36 * pressed), 1.0 + 0.12 * pressed);
    let r = CAP * wide * (0.72 + 0.28 * out.min(1.0));
    let foot = |r: f64, h: f64| round(at, r, h);
    let glows = |col: V3| mix(col, [255.0, 252.0, 226.0], lit.min(1.0));
    let mut t = Tool::new(Place::level(up(at, 0.4 * high), 0.0));
    // its skirt, and the post with its stripes
    t.side(&wall(at, (0.98 * r, 1.0), (0.92 * r, 7.0)), DEEP_BRASS)
        .side(&foot(0.98 * r, 1.0), DEEP_BRASS)
        .side(&foot(0.92 * r, 7.0), RICH);
    let (low, top, post) = (7.0, (high - 13.0).max(7.0), 0.6 * r);
    t.side(&foot(post, low), CHERRY)
        .side(&wall(at, (post, low), (post, top)), CHERRY);
    for i in 0..3 {
        let a = |k: f64| polar(at, dmath::PI * (0.14 + 0.28 * f64::from(i) + k), post);
        let (p, q) = (a(0.0), a(0.15));
        t.side(&[up(p, low), up(q, low), up(q, top), up(p, top)], CREAM);
    }
    // the cap: a sax's pad in its brass rim
    let (under, over) = ((high - 13.0).max(1.0), high.max(2.0));
    t.side(&foot(r, under), DEEP_BRASS)
        .side(&wall(at, (r, under), (r, over)), DEEP_BRASS)
        .side(&foot(r, over), RICH)
        .side(&foot(0.84 * r, over + 1.0), glows(CREAM))
        .side(&foot(0.6 * r, over + 1.5), mix(CHERRY, LAMP, lit * lit))
        .side(&foot(0.38 * r, over + 2.0), glows(CREAM))
        .side(&foot(0.19 * r, over + 3.0), RICH);
    fx.tool(t);
    fx.glow(up(at, high), 56.0, LAMP, 0.55 * lit);
}

/// How far a bumper is out of the floor so many beats after it came: it jumps up, over and back.
fn pops(b: f64) -> f64 {
    spring(seg(b, 0.0, 0.55)) * seg(b, 0.0, 0.06)
}

/// The squares of the two bumpers, and where they stand: each a little away from the other one.
fn both(s: &Scene, it: &Stay) -> Vec<(Sq, (f64, f64))> {
    let sq = it.came.sq.get(1..).unwrap_or_default();
    let stands = |&q: &Sq| {
        let (at, other) = (s.at(q), sq.iter().find(|&&o| o != q));
        (q, other.map_or(at, |&o| polar(at, angle(s.at(o), at), ASIDE)))
    };
    sq.iter().map(stands).collect()
}

/// Both of them, from the moment they pop up until the next pair does.
fn bumpers(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let (out, both) = (b - it.goes, both(s, it));
    let Some(from) = it.came.sq.first().map(|&q| s.at(q)) else {
        return;
    };
    // the four blows of the move itself, in turns, and the later ones: when, which one, where from, and how hard
    let first = (0..4).filter(|_| !both.is_empty()).map(|k| {
        let hard = if k == 0 { 1.25 } else { 0.95 };
        (DING * f64::from(k) - POPS, k as usize % both.len(), from, hard)
    });
    let later = it.all("bump").filter_map(|t| {
        let i = both.iter().position(|x| Some(&x.0) == t.sq.first())?;
        Some((t.b, i, s.at(*t.sq.get(1)?), 0.95))
    });
    let blows: Vec<(f64, usize, (f64, f64), f64)> = first.chain(later).collect();
    for (i, &(_, at)) in both.iter().enumerate() {
        let last = blows.iter().filter(|x| x.1 == i && x.0 <= b).map(|x| b - x.0);
        let since = last.fold(9.0, f64::min);
        let hit = 1.0 - seg(since, 0.04, 0.34);
        let beat = 1.0 - eo(b.rem_euclid(1.0));
        let there = if out < 0.0 {
            pops(b)
        } else {
            1.0 - ei(seg(out, 0.0, 0.35))
        };
        // the hole it comes out of and goes back into
        let hole = seg(b, 0.0, 0.08) * (1.0 - seg(out, 0.3, 0.6));
        if (b < 0.6 || out > 0.0) && hole > 0.0 {
            Hole::round(s, at, (CAP + 5.0) * hole).draw(fx);
        }
        let on = there.min(1.0) * seg(b, 0.5, 1.0);
        fx.pool(at, 78.0, LAMP, (0.25 + 0.35 * beat + 0.9 * hit) * there.min(1.0));
        lamps_round(fx, s, at, on, b, hit);
        bumper(fx, at, there, (0.22 * beat + hit).min(1.0), hit);
        cloud(fx, up(at, 6.0), 50.0, 6, SMOKE, seg(b, 0.0, 0.8), it.id * 9 + i as u32);
    }
    for (k, &(t, i, from, hard)) in blows.iter().enumerate() {
        ding(fx, s, both[i].1, from, b - t, hard, it.id * 31 + k as u32);
    }
}

/// The little lamps in the floor round a bumper: they run round it, and all of them light up when it hits.
fn lamps_round(fx: &mut Fx, s: &Scene, at: (f64, f64), on: f64, b: f64, hit: f64) {
    const N: u32 = 10;
    for i in 0..N {
        let c = polar(at, (f64::from(i) + 0.5) * dmath::TAU / f64::from(N), CAP + 17.0);
        if !s.geo.holds(c) || on <= 0.0 {
            continue;
        }
        let runs = (f64::from(i) / f64::from(N) - 0.25 * b).rem_euclid(1.0);
        let lit = hit.max(1.0 - 3.0 * runs).max(0.0);
        fx.floor().disc(c, 6.4 * on, INK, 0.8);
        fx.floor()
            .disc(c, 4.6 * on, mix([150.0, 84.0, 40.0], [255.0, 236.0, 150.0], lit), 1.0);
        if lit > 0.3 {
            fx.light().disc(c, 11.0 * on, LAMP, 0.45 * lit);
        }
    }
}

/// Somebody bumps against the bumper on floor point `at`, coming from `from`, `b` beats ago: a gold ring and a flash.
fn ding(fx: &mut Fx, s: &Scene, at: (f64, f64), from: (f64, f64), b: f64, size: f64, seed: u32) {
    let way = angle(at, from);
    let on = up(polar(at, way, CAP), MID + 6.0);
    let age = b * s.beat;
    fx.star(on, 44.0 * size, LAMP, age, seed.into());
    fx.flash(on, LAMP, 1.4 * size, 120.0, age);
    fx.embers(on, way, age, 0.45, 8, 280.0, GOLD, seed.into());
    if let Some(u) = after(b, 0.0, 0.75) {
        fx.ring3(
            up(at, 46.0),
            CAP + 58.0 * size * eo(u),
            13.0 * (1.0 - 0.6 * u),
            GOLD,
            1.0 - u,
        );
    }
}

/// How far the one between them is off its middle, `b` beats after the big beat, towards the first bumper (1) or the other one
/// (-1): there, back, there, back, and out.
fn to_and_fro(b: f64) -> f64 {
    let last = 3.0 * DING;
    if b < 0.0 {
        ei(seg(b, -0.22, 0.0))
    } else if b < last {
        let k = (b / DING).rem_euclid(2.0);
        1.0 - 2.0 * if k < 1.0 { k } else { 2.0 - k }
    } else {
        -(1.0 - seg(b, last, last + DING))
    }
}

/// It comes down hard, and they pop up; then it works them like a player at the buttons.
fn works_the_buttons(b: f64) -> Body {
    let press = hop(b, POPS - 0.02, POPS + 0.4);
    let nudge = |i: u32| {
        let at = DING * f64::from(i);
        hop(b, at - 0.06, at + 0.14) * if i % 2 == 0 { 1.0 } else { -1.0 }
    };
    Body {
        squash: (1.0 + 0.14 * press, 1.0 - 0.2 * press),
        roll: 9.0 * (0..4).map(nudge).sum::<f64>(),
        ..Body::SAME
    }
}

/// Somebody `k` of the way (0 to 1) from the middle of its square to a bumper that lies towards `way`, `far` away.
fn runs_into(way: f64, far: f64, k: f64) -> Body {
    let (flat, side) = (seg(k, 0.72, 1.0), dmath::cos(way).abs());
    Body {
        by: (k * far * dmath::cos(way), k * far * dmath::sin(way), 0.0),
        squash: (1.0 - 0.26 * flat * side, 1.0 + 0.12 * flat * side),
        glow: 0.5 * flat,
        ..Body::SAME
    }
}

/// The one between them rattles; and whoever comes against one later flies at it before it is thrown back.
fn bumped(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let both = both(s, it);
    let Some(&from) = it.came.sq.first() else {
        return Body::SAME;
    };
    let k = to_and_fro(b + POPS);
    if let (true, Some(one)) = (it.came.who.first() == Some(&who) && k != 0.0, both.first()) {
        let way = angle(s.at(from), one.1);
        let runs = runs_into(if k > 0.0 { way } else { way + dmath::PI }, TOUCHES + ASIDE, k.abs());
        return Body { roll: 26.0 * k, ..runs };
    }
    let near = |t: &&Told| t.who.first() == Some(&who) && (t.b - 0.16..t.b + 0.12).contains(&b);
    let on = it.all("bump").find(near);
    let Some((t, &q)) = on.and_then(|t| Some((t, t.sq.get(1)?))) else {
        return Body::SAME;
    };
    let Some(one) = both.iter().find(|x| Some(&x.0) == t.sq.first()) else {
        return Body::SAME;
    };
    let k = if b < t.b {
        ei(seg(b, t.b - 0.16, t.b))
    } else {
        1.0 - eo(seg(b, t.b, t.b + 0.12))
    };
    runs_into(angle(s.at(q), one.1), TOUCHES, k)
}

fn rattles(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let foot = s.foot_at(p.who, p.one + POPS * s.beat);
    let age = (b - POPS) * s.beat;
    fx.shock(foot, 130.0, seg(age, 0.0, 0.35), GOLD);
    fx.dust(foot, 66.0, seg(b, POPS, POPS + 0.8), p.sn.into());
}
