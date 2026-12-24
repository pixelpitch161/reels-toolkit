//! Bass Sax, the pinball machine: pad bumpers that pop up out of the floor, steel balls that roll on and on, a whole stage that
//! tips like a marble maze, and two giant flippers at its front edge.

use bf_picture::dive::tricks::*;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => rattles(fx, s, p, b),
        Slot::Lv3 => tilt(fx, s, p, b),
        Slot::Low => drains(fx, s, p, b),
        Slot::Lv2 => {}
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "bumpers" => bumpers(fx, s, it, b),
        "ball" => ball_rolls(fx, s, it, b),
        "flippers" => flippers(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability if who == p.who => works_the_buttons(b),
        Slot::Lv2 if who == p.who => serves(b),
        Slot::Lv3 => tipped(p, b, who),
        Slot::Low => batted(s, p, b, who),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "bumpers" => bumped(s, it, b, who),
        "ball" => clonked(it, b, who),
        "flippers" => shot(s, it, b, who),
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
    let first = it.all("ding").filter(|_| !both.is_empty()).map(|t| {
        let hard = if t.n < 0.5 { 1.25 } else { 0.95 };
        (t.b, t.n as usize % both.len(), from, hard)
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
/// (-1): there, back, there, back, and the last one shoots it out.
fn to_and_fro(b: f64) -> f64 {
    let last = 3.0 * DING;
    if b < 0.0 {
        ei(seg(b, -0.22, 0.0))
    } else if b < last {
        let k = (b / DING).rem_euclid(2.0);
        1.0 - 2.0 * if k < 1.0 { k } else { 2.0 - k }
    } else {
        -(1.0 - eo(seg(b, last, last + 0.4)))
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

// ---- MULTIBALL

/// A steel ball, half as big as a fighter; how far from the Bass Sax they go round it before they are off; and how far one is
/// from the middle of a fighter that it touches.
const BALL: f64 = 23.0;
const ROUND: f64 = 66.0;
const MEETS: f64 = MID + 0.6 * BALL;
/// The part of a leg that it takes to the edge and back, before it goes the new way.
const BOUNCES: f64 = 0.24;
const STEEL: V3 = [168.0, 178.0, 204.0];
/// The light each of the three draws behind it.
const LIGHTS: [V3; 3] = [[70.0, 226.0, 255.0], [255.0, 92.0, 190.0], [255.0, 206.0, 60.0]];

/// It serves one ball a beat, and lets go of all three on the big one.
fn serves(b: f64) -> Body {
    let pops: f64 = (0..3).map(|i| hop(b, f64::from(i) - 3.12, f64::from(i) - 2.6)).sum();
    let (down, off) = (seg(b, -0.6, -0.05) * (1.0 - seg(b, -0.05, 0.05)), hop(b, -0.05, 0.5));
    Body {
        squash: (
            1.0 + 0.06 * pops + 0.16 * down - 0.10 * off,
            1.0 - 0.10 * pops - 0.22 * down + 0.16 * off,
        ),
        by: (0.0, 0.0, 16.0 * off),
        ..Body::SAME
    }
}

/// The way of a ball over the boards.
struct Rolls {
    /// When it is off, in its own beats.
    off: f64,
    /// Its places and when it gets to each: first where it is let go, then the middles of its squares.
    on: Vec<(f64, (f64, f64))>,
    /// When it has found somebody, where that one stands, and where it touches it.
    hits: Option<(f64, usize, (f64, f64))>,
}

impl Rolls {
    fn new(s: &Scene, it: &Stay) -> Rolls {
        let (from, first) = (s.at(it.came.sq[0]), s.at(*it.came.sq.last().unwrap_or(&it.came.sq[0])));
        let off = it.all("rolls").next().map_or(3.0, |t| t.b - 0.5);
        let mut on = vec![(off, polar(from, angle(from, first), ROUND))];
        on.extend(it.all("rolls").filter_map(|t| Some((t.b, s.at(*t.sq.get(1)?)))));
        let mut rolls = Rolls { off, on, hits: None };
        if let Some((t, &foe)) = it.all("clonk").next().and_then(|t| Some((t, t.who.first()?))) {
            let foot = s.foot_at(foe, it.from + t.b * s.beat);
            let n = rolls.on.len();
            let there = rolls.at(t.b).0;
            if n > 1 && (rolls.on[n - 1].0 - t.b).abs() < 0.01 {
                // it is there as it gets to the square
                let to = polar(foot, angle(foot, rolls.on[n - 2].1), MEETS);
                rolls.on[n - 1].1 = to;
                rolls.hits = Some((t.b, foe, to));
            } else {
                rolls.hits = Some((t.b, foe, polar(foot, angle(foot, there), MEETS)));
            }
        }
        rolls
    }

    /// What is in its way at the end of leg `i`: which way it goes on from there to touch it, if it turns there.
    fn wall(&self, i: usize) -> Option<(f64, f64)> {
        let (a, b, c) = (
            self.on.get(i.checked_sub(1)?)?.1,
            self.on.get(i)?.1,
            self.on.get(i + 1)?.1,
        );
        let turns = |a: f64, b: f64, c: f64| {
            if (b - a) * (c - b) < -1.0 {
                (b - a).signum()
            } else {
                0.0
            }
        };
        let off = (turns(a.0, b.0, c.0), turns(a.1, b.1, c.1));
        (off != (0.0, 0.0)).then_some(off)
    }

    /// Where it is at beat `b` from when it is off, and which way it rolls.
    fn at(&self, b: f64) -> ((f64, f64), f64) {
        let on = self.on.partition_point(|x| x.0 <= b).max(1) - 1;
        let (t, p) = self.on[on];
        let Some(&(z, q)) = self.on.get(on + 1) else {
            let before = self.on[on.saturating_sub(1)].1;
            return (p, angle(before, p));
        };
        let u = seg(b, t, z);
        // a push on the beat, and on; the first long leg takes over from the shot
        let (s0, s1) = if on == 0 {
            (1.0, 1.0)
        } else if z - t > 1.0 && t - self.off < 1.1 {
            (2.6, 0.7)
        } else {
            (1.5, 0.7)
        };
        let glides = |u: f64| u * (1.0 - u) * (1.0 - u) * s0 + u * u * (3.0 - 2.0 * u) - u * u * (1.0 - u) * s1;
        let Some(off) = self.wall(on) else {
            return (along(p, q, glides(u)), angle(p, q));
        };
        let far = 50.0 - BALL;
        let k = 1.0 - (2.0 * seg(u, 0.0, BOUNCES) - 1.0).abs();
        let u = glides(seg(u, 0.4 * BOUNCES, 1.0));
        let (x, y) = along(p, q, u);
        ((x + off.0 * far * k, y + off.1 * far * k), angle(p, q))
    }
}

fn ball_rolls(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let rolls = Rolls::new(s, it);
    let (seed, light) = (it.id * 13, LIGHTS[it.id as usize % 3]);
    let out = b - it.goes;
    if b < rolls.off {
        // out of its bell, and round and round it, faster and faster
        let foot = s.foot(it.by);
        let left = rolls.off - b;
        let spread = (3.0 - rolls.off) * dmath::TAU / 3.0 * eo(seg(left, 0.0, 1.2));
        let turns = |left: f64| 1.15 * left - 0.11 * left * left;
        let way = angle(rolls.on[0].1, s.at(it.came.sq[0])) + dmath::PI;
        let spot = |left: f64| polar(foot, way + spread - dmath::TAU * turns(left), ROUND);
        let on = spot(left);
        let served = seg(b, 0.0, 0.42);
        let from = up(foot, 2.0 * MID + 4.0);
        let at = if served < 1.0 {
            Throw::new(from, up(on, BALL), 52.0).at(served)
        } else {
            up(on, BALL)
        };
        if served >= 1.0 {
            let long = 0.12 + 0.2 * seg(left, 1.5, 0.0);
            let pts: Vec<P3> = (0..=6)
                .map(|i| up(spot(left + long * (1.0 - f64::from(i) / 6.0)), BALL))
                .collect();
            fx.trail(&pts, 26.0, light, 0.55);
        }
        steel_ball(fx, at, 0.35 + 0.65 * eo(served), light);
        fx.star(from, 30.0, light, b * s.beat, seed.into());
        fx.star(up(on, 8.0), 26.0, light, (b - 0.42) * s.beat, seed.into());
        return;
    }
    // clack: off it goes
    let start = rolls.on[0].1;
    let since = (b - rolls.off) * s.beat;
    fx.star(up(start, BALL), 40.0, light, since, seed.into());
    fx.flash(up(start, 40.0), light, 1.0, 90.0, since);
    // ping: it turns round at an edge, or off somebody
    for i in 1..rolls.on.len() {
        let Some(off) = rolls.wall(i) else { continue };
        let ((t, p), z) = (rolls.on[i], rolls.on[i + 1].0);
        let ping = t + 0.5 * BOUNCES * (z - t);
        let on = (p.0 + 50.0 * off.0, p.1 + 50.0 * off.1);
        let age = (b - ping) * s.beat;
        fx.star(up(on, BALL), 30.0, WHITE, age, u64::from(seed) + i as u64);
        fx.flash(up(on, 40.0), light, 0.8, 70.0, age);
        if let Some(u) = after(b, ping, 0.6) {
            fx.ring3(up(on, BALL), 12.0 + 34.0 * eo(u), 8.0 * (1.0 - u), light, 1.0 - u);
        }
    }
    if let Some((t, _, to)) = rolls.hits {
        clonk(fx, s, up(to, BALL + 6.0), light, b - t, seed);
    }
    let last = rolls.hits.map_or(it.goes, |h| h.0);
    let place = |b: f64| {
        let (at, _) = rolls.at(b.min(last));
        // (somebody has run into it: it is thrown at that one)
        let pull = rolls.hits.map_or(0.0, |(t, ..)| ei(seg(b, t - 0.3, t)));
        rolls.hits.map_or(at, |h| along(at, h.2, pull))
    };
    if b < last {
        let at = place(b);
        let trail: Vec<P3> = (0..=14)
            .map(|i| up(place((b - 0.1 * f64::from(14 - i)).max(rolls.off)), BALL))
            .collect();
        fx.trail(&trail, 1.8 * BALL, light, 0.75);
        fx.pool(at, 52.0, light, 0.55);
        steel_ball(fx, up(at, BALL), 1.0, light);
    } else if rolls.hits.is_none() && out < 1.0 {
        // its time is over: a hole opens under it, and that was that
        let at = place(last);
        let open = seg(out, 0.0, 0.25) * (1.0 - seg(out, 0.6, 0.85));
        Hole::round(s, at, (BALL + 9.0) * open).draw(fx);
        let sinks = ei(seg(out, 0.2, 0.55));
        if sinks < 1.0 {
            steel_ball(fx, up(at, BALL - 46.0 * sinks), 1.0 - 0.75 * sinks, light);
        }
    }
}

/// A polished steel ball with its middle at `at`, in the glow of its `light`.
fn steel_ball(fx: &mut Fx, at: P3, size: f64, light: V3) {
    let mut t = Tool::sized(Place::facing(at, 0.0), size);
    let r = BALL;
    t.dot((0.0, 0.0), r, [66.0, 72.0, 104.0])
        .dot((0.05 * r, -0.62 * r), 0.3 * r, light)
        .dot((-0.05 * r, 0.12 * r), 0.8 * r, STEEL)
        .dot((-0.12 * r, 0.24 * r), 0.6 * r, [222.0, 230.0, 246.0])
        .dot((-0.3 * r, 0.42 * r), 0.24 * r, WHITE)
        .hot();
    fx.tool(t);
}

/// It bursts on whoever it has found: sparks, and little balls out of it that hop over the boards.
fn clonk(fx: &mut Fx, s: &Scene, at: P3, light: V3, b: f64, seed: u32) {
    if !(0.0..1.6).contains(&b) {
        return;
    }
    let age = b * s.beat;
    fx.blow(at, None, light, 1.25, age, seed.into());
    fx.sparks(at, WHITE, 18, age, seed.into());
    if let Some(u) = after(b, 0.0, 0.7) {
        fx.ring3(at, 20.0 + 74.0 * eo(u), 14.0 * (1.0 - 0.7 * u), light, 1.0 - u);
    }
    for i in 0..7u32 {
        let d = |k: u64| dice(seed, 8 * u64::from(i) + k);
        let way = (f64::from(i) + 0.8 * d(0)) * dmath::TAU / 7.0;
        let far = 46.0 + 60.0 * d(1);
        let to = polar((at.0, at.1), way, far);
        let u = seg(b, 0.0, 1.1 + 0.4 * d(2));
        if u >= 1.0 || !s.geo.holds(to) {
            continue;
        }
        // one high hop, and a low one
        let (hops, k) = if u < 0.62 {
            (62.0, u / 0.62)
        } else {
            (18.0, (u - 0.62) / 0.38)
        };
        let on = along((at.0, at.1), to, eo(u));
        let h = 6.0 + (at.2 - 6.0) * (1.0 - seg(u, 0.0, 0.62)) + hops * 4.0 * k * (1.0 - k) * (0.6 + 0.6 * d(3));
        steel_ball(fx, up(on, h), 0.34 * (1.0 - seg(u, 0.8, 1.0)), light);
    }
}

/// Clonk: whoever it finds spins round like a top.
fn clonked(it: &Stay, b: f64, who: usize) -> Body {
    let Some(t) = it.all("clonk").next().filter(|t| t.who.first() == Some(&who)) else {
        return Body::SAME;
    };
    let u = seg(b, t.b, t.b + 0.9);
    if u <= 0.0 || u >= 1.0 {
        return Body::SAME;
    }
    Body {
        turn: 720.0 * eo(u),
        by: (0.0, 0.0, 30.0 * hop(b, t.b, t.b + 0.5)),
        roll: 12.0 * wave(1.5 * u) * (1.0 - u),
        ..Body::SAME
    }
}

// ---- TILT

/// How long before a crash the Bass Sax comes down on the edge, how long the stage takes to go over, and how far it goes each
/// time, in degrees.
const STAMPS: f64 = 0.6;
const GOES_OVER: f64 = 0.5;
const TIPS: [f64; 3] = [7.0, 8.5, 11.0];
/// How far the edge's rails stick out of the floor.
const RAIL: f64 = 30.0;

/// One of the three times: when they crash, and which way it goes down.
fn tips(p: &Played) -> Vec<(f64, f64, &Told)> {
    let way = |t: &Told| t.n * dmath::PI / 4.0;
    p.all("tips").map(|t| (t.b, way(t), t)).collect()
}

/// When it is level again.
fn level(p: &Played) -> f64 {
    p.told("level").map_or(0.75, |t| t.b)
}

/// How far the stage is over: its right side and its front side down, in degrees.
fn slope(p: &Played, b: f64) -> (f64, f64) {
    let mut now = (0.0, 0.0);
    for (i, (t, way, _)) in tips(p).into_iter().enumerate() {
        let k = spring(seg(b, t - STAMPS, t - STAMPS + GOES_OVER));
        // (to the front and to the back it takes more to be seen)
        let much = TIPS[i.min(2)];
        let to = (much * dmath::cos(way), 1.5 * much * dmath::sin(way));
        now = (lerp(now.0, to.0, k), lerp(now.1, to.1, k));
    }
    // it drops back, and rings out a little to the other side
    let z = level(p);
    let k = if b < z {
        1.0 - ei(seg(b, z - 0.25, z))
    } else {
        let u = seg(b, z, z + 0.9);
        -0.16 * wave(1.5 * u) * (1.0 - u)
    };
    (now.0 * k, now.1 * k)
}

fn tilt(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (tip, nod) = slope(p, b);
    let z = level(p);
    fx.stage(Moved::tipped(tip, nod));
    red_lamp(fx, p, b);
    for (i, (t, way, told)) in tips(p).into_iter().enumerate() {
        let (seed, hard) = (p.sn * 17 + i as u32, [0.9, 1.05, 1.4][i.min(2)]);
        let lands = t - STAMPS;
        // down it comes on the edge
        let age = (b - lands) * s.beat;
        if let Some(&on) = told.sq.first().filter(|_| (0.0..1.0).contains(&(b - lands))) {
            let on = s.at(on);
            fx.shock(on, 120.0 * hard, seg(age, 0.0, 0.32), GOLD);
            fx.dust(on, 66.0 * hard, seg(b, lands, lands + 0.8), seed.into());
            fx.flash(up(on, 40.0), GOLD, 1.0, 100.0, age);
        }
        // the rails come up at that edge, and catch them
        let away = if i == 2 {
            seg(b, z, z + 0.35)
        } else {
            seg(b, t + 0.35, t + 0.6)
        };
        rails(fx, s, way, spring(seg(b, lands, lands + 0.4)) * (1.0 - ei(away)), b - t);
        for (k, (&who, &end)) in told.who.iter().zip(told.sq.iter().skip(1)).enumerate() {
            let (end, age) = (s.at(end), (b - t) * s.beat);
            if (-0.5..0.0).contains(&(b - t)) {
                fx.streaks(s.mid(who), way, 90.0, 34.0, WHITE, 0.7);
            }
            let on = up(polar(end, way, MID), 0.8 * MID);
            let one = u64::from(seed) * 7 + k as u64;
            fx.blow(on, Some(way + dmath::PI), GOLD, hard, age, one);
            fx.chips(on, Some(way + dmath::PI), age, 0.8, 7, 260.0 * hard, WOOD, one);
        }
    }
    // level again: bang, and dust shoots out from under its edges
    if b >= z {
        let (left, right, front) = (s.geo.x0, s.geo.x1(), s.geo.depth());
        let mid = 0.5 * (left + right);
        let spots = [
            (left, 10.0),
            (right, 10.0),
            (left, front),
            (mid, front + 12.0),
            (right, front),
        ];
        for (i, &at) in spots.iter().enumerate() {
            let seed = p.sn * 5 + i as u32;
            cloud(fx, up(at, 2.0), 74.0, 6, SMOKE, seg(b, z, z + 0.9), seed);
        }
    }
}

/// The red lamp on the wall blinks for as long as the stage is not level, and arrows show where it goes down.
fn red_lamp(fx: &mut Fx, p: &Played, b: f64) {
    const ALARM: V3 = [255.0, 34.0, 40.0];
    let z = level(p);
    let on = there(b, -2.75, z + 0.35, 0.12);
    if on <= 0.0 {
        return;
    }
    let blink = if (2.0 * b).rem_euclid(1.0) < 0.55 { 1.0 } else { 0.15 };
    let way = tips(p)
        .into_iter()
        .rfind(|t| b >= t.0 - STAMPS - 0.2)
        .map_or(0.0, |t| t.1);
    let mut wall = fx.lamps();
    wall.fill([110.0, 6.0, 20.0], 0.9 * on)
        .fill(ALARM, 0.55 * on * blink)
        .disc((0.0, 0.0), 0.86, [90.0, 0.0, 10.0], on)
        .disc(
            (0.0, 0.0),
            0.7,
            mix([150.0, 10.0, 20.0], [255.0, 120.0, 96.0], blink),
            on,
        )
        .disc((-0.2, 0.24), 0.2, WHITE, on * blink);
    let (c, sn) = (dmath::cos(way), dmath::sin(way));
    for i in 0..6 {
        // (three on either side of the lamp, and they run the way it goes)
        let x = [-3.2, -2.35, -1.5, 1.5, 2.35, 3.2][i];
        let run = (1.0 * b - f64::from(i as u32) / 3.0 * if c.abs() > 0.5 { c.signum() } else { 1.0 }).rem_euclid(1.0);
        let lit = 0.35 + 0.65 * (1.0 - run);
        // (up the wall is away from us)
        let slim = if c.abs() > 0.5 { 1.0 } else { 0.62 };
        let at = |u: f64, v: f64| (x + 0.44 * (u * c - slim * v * sn), -0.62 * (u * sn + v * c));
        for v in [-1.0, 1.0] {
            wall.line(at(-0.5, 0.95 * v), at(0.6, 0.0), 0.3, [255.0, 226.0, 90.0], on * lit);
        }
    }
}

/// The rails along the edge on the side of `way`, `up_` out of the floor: a plank for every square, `since` the crash.
fn rails(fx: &mut Fx, s: &Scene, way: f64, up_: f64, since: f64) {
    if up_ <= 0.03 {
        return;
    }
    let (dx, dy) = (dmath::cos(way).round(), dmath::sin(way).round());
    let shakes = 5.0 * wave(3.0 * since) * (1.0 - seg(since, 0.0, 0.5)) * if since > 0.0 { 1.0 } else { 0.0 };
    let high = RAIL * up_;
    for r in 0..i32::from(s.geo.rows) {
        for c in 0..i32::from(s.geo.cols) {
            if !s.geo.on(c, r) || s.geo.on(c + dx as i32, r + dy as i32) {
                continue;
            }
            let m = s.at(Sq::new(c as i8, r as i8));
            let m = (m.0 + dx * (54.0 + shakes), m.1 + dy * (54.0 + shakes));
            // half its width and half its length
            let (hx, hy) = if dx != 0.0 { (8.0, 50.0) } else { (50.0, 8.0) };
            let at = |x: f64, y: f64, h: f64| (m.0 + x * hx, m.1 + y * hy, h);
            let mut t = Tool::new(Place::level(up(m, 0.5 * high), 0.0));
            // the side to the front, the one towards the stage, its top, and the rubber on that
            t.side(
                &[
                    at(-1.0, 1.0, 0.0),
                    at(1.0, 1.0, 0.0),
                    at(1.0, 1.0, high),
                    at(-1.0, 1.0, high),
                ],
                mix(WOOD, INK, 0.3),
            );
            if dx != 0.0 {
                t.side(
                    &[
                        at(-dx, -1.0, 0.0),
                        at(-dx, 1.0, 0.0),
                        at(-dx, 1.0, high),
                        at(-dx, -1.0, high),
                    ],
                    mix(WOOD, INK, 0.15),
                );
            }
            t.side(
                &[
                    at(-1.0, -1.0, high),
                    at(1.0, -1.0, high),
                    at(1.0, 1.0, high),
                    at(-1.0, 1.0, high),
                ],
                [228.0, 172.0, 104.0],
            );
            let (a, z) = if dx != 0.0 {
                ((-dx, -1.0), (0.0, 1.0))
            } else {
                ((-1.0, -dy), (1.0, 0.0))
            };
            t.side(
                &[
                    at(a.0, a.1, high + 0.5),
                    at(z.0, a.1, high + 0.5),
                    at(z.0, z.1, high + 0.5),
                    at(a.0, z.1, high + 0.5),
                ],
                CHERRY,
            );
            fx.tool(t);
        }
    }
}

fn tipped(p: &Played, b: f64, who: usize) -> Body {
    let z = level(p);
    let (tip, _) = slope(p, b);
    // the bang when it is level again throws everybody up a little
    let bang = Body::up(16.0 * hop(b, z, z + 0.45));
    if who == p.who {
        // big jumps, and it comes down like a stone
        let mut all = bang;
        for (t, ..) in tips(p) {
            let lands = t - STAMPS;
            let (air, down) = (hop(b, lands - 0.4, lands), hop(b, lands - 0.02, lands + 0.35));
            all = all.and(Body {
                squash: (1.0 - 0.10 * air + 0.24 * down, 1.0 + 0.14 * air - 0.28 * down),
                ..Body::SAME
            });
        }
        return all;
    }
    let mut all = bang;
    let mut rolled = false;
    for (i, (t, way, told)) in tips(p).into_iter().enumerate() {
        if !told.who.contains(&who) {
            continue;
        }
        rolled = true;
        // crash: flat against what stopped it, and back a little
        let (hit, back) = (hop(b, t - 0.05, t + 0.22), hop(b, t + 0.12, t + 0.5));
        let far = (9.0 + 3.0 * i as f64) * hit - 12.0 * back;
        let side = dmath::cos(way).abs();
        let sways = hop(b, t - 0.55, t) * wave(3.0 * (b - t));
        all = all.and(Body {
            by: (far * dmath::cos(way), far * dmath::sin(way), 0.0),
            roll: 16.0 * sways * (1.0 - side),
            squash: (
                lerp(1.0 + 0.16 * hit, 1.0 - 0.3 * hit, side),
                lerp(1.0 - 0.2 * hit, 1.0 + 0.14 * hit, side),
            ),
            glow: 0.5 * hit,
            ..Body::SAME
        });
    }
    if !rolled {
        // its own side holds on, and leans against it
        all = all.and(Body {
            roll: -2.2 * tip,
            ..Body::SAME
        });
    }
    all
}

// ---- EXTRA BALL

/// A flipper: how long it is from its pivot to the middle of its tip, how thick at the two ends, and how high it stands.
const LONG: f64 = 124.0;
const THICK: (f64, f64) = (30.0, 20.0);
const HIGH: f64 = 30.0;
/// How far it hangs down towards the crowd at rest, how far up over the boards it swings, and how it is folded away, radians.
const RESTS: f64 = 0.42;
const SWUNG: f64 = -0.62;
const FOLDED: f64 = 1.75;
/// How far the two tips are apart at rest, and how far over the edge the pivots are.
const GAP: f64 = 54.0;
const OVER: f64 = 16.0;
/// In the beats of what stays: when each of the two is tried out, and the big beat.
const TRIES: [f64; 2] = [0.75, 1.25];
const BIG: f64 = 2.75;
/// How long the Bass Sax flies when they shoot it back.
const SHOOTS: f64 = 0.45;
const PEARL: V3 = [255.0, 250.0, 240.0];
const PINK: V3 = [255.0, 84.0, 160.0];

/// The pivots of the two, left and right of the square between them.
fn pivots(s: &Scene, q: Sq) -> [(f64, f64); 2] {
    let (x, y) = s.at(q);
    let far = 0.5 * GAP + LONG * dmath::cos(RESTS);
    let y = y + 50.0 + OVER;
    [(x - far, y), (x + far, y)]
}

/// The outline of a flipper: thick at its pivot, slim at its tip, `less` smaller all round, `h` over the boards.
fn drop_of(pivot: (f64, f64), way: f64, size: f64, less: f64, h: f64) -> Vec<P3> {
    let (r0, r1) = ((THICK.0 - less) * size, (THICK.1 - less) * size);
    let tip = polar(pivot, way, LONG * size);
    let lean = (r0 - r1) / (LONG * size);
    let quarter = 0.5 * dmath::PI;
    let nose = (0..=5).map(|i| {
        let a = way + lerp(lean - quarter, quarter - lean, f64::from(i) / 5.0);
        up(polar(tip, a, r1), h)
    });
    let heel = (0..=7).map(|i| {
        let a = way + lerp(quarter - lean, 3.0 * quarter + lean, f64::from(i) / 7.0);
        up(polar(pivot, a, r0), h)
    });
    nose.chain(heel).collect()
}

/// A brass flipper with red rubber round it and a pearl at its tip, `lit` from inside.
fn flipper(fx: &mut Fx, pivot: (f64, f64), way: f64, size: f64, lit: f64) {
    if size <= 0.05 {
        return;
    }
    let tip = polar(pivot, way, LONG * size);
    let shape = |less: f64, h: f64| drop_of(pivot, way, size, less, h);
    let (foot, top) = (shape(0.0, 2.0), shape(0.0, HIGH));
    let mut t = Tool::new(Place::level(up(along(pivot, tip, 0.5), 0.5 * HIGH), 0.0));
    t.side(&foot, mix(DEEP_BRASS, INK, 0.25));
    // its side towards the viewer
    for i in 0..foot.len() {
        let k = (i + 1) % foot.len();
        if foot[k].0 < foot[i].0 {
            t.side(&[foot[i], foot[k], top[k], top[i]], mix(DEEP_BRASS, INK, 0.1));
        }
    }
    let round = |at: (f64, f64), r: f64, h: f64| round(at, r * size, h);
    let brass = mix(RICH, [255.0, 244.0, 196.0], 0.55 * lit);
    t.side(&top, CHERRY)
        .side(&shape(8.5, HIGH + 1.0), brass)
        .side(&round(pivot, 18.0, HIGH + 2.0), DEEP_BRASS)
        .side(&round(pivot, 12.5, HIGH + 2.5), PEARL)
        .side(&round(tip, 13.0, HIGH + 2.0), DEEP_BRASS)
        .side(&round(tip, 10.5, HIGH + 2.5), PEARL);
    // light runs along it
    let (p, q) = (along(pivot, tip, 0.2), along(pivot, tip, 0.84));
    let side = (0.0, -7.0 * size);
    t.side(
        &[
            up((p.0 + side.0, p.1 + 1.4 * side.1), HIGH + 2.0),
            up((q.0 + side.0, q.1 + 0.8 * side.1), HIGH + 2.0),
            up((q.0 + side.0, q.1 + 0.2 * side.1), HIGH + 2.0),
            up((p.0 + side.0, p.1 + 0.2 * side.1), HIGH + 2.0),
        ],
        [255.0, 226.0, 140.0],
    );
    fx.tool(t);
}

/// How far a flipper is up, `b` beats after it meets the ball: it draws back, up it goes, and it falls back.
fn swings(b: f64) -> f64 {
    if b < -0.09 {
        return -0.16 * hop(b, -0.4, -0.09);
    }
    let falls = seg(b, 0.26, 0.62);
    let rings = 0.07 * wave(2.0 * seg(b, 0.62, 1.0)) * (1.0 - seg(b, 0.62, 1.0));
    1.14 * seg(b, -0.09, 0.05) - 0.14 * eo(seg(b, 0.05, 0.2)) - ei(falls) + if b > 0.62 { rings } else { 0.0 }
}

/// When the flippers go off, in the beats of what stays: which of the two (or both), and when they meet the ball.
fn goes_off(it: &Stay) -> Vec<(Option<usize>, f64)> {
    let mut all = vec![(Some(0), TRIES[0]), (Some(1), TRIES[1]), (None, BIG)];
    // (the Bass Sax lies on them already)
    all.extend(it.all("shoot").map(|t| (None, t.b + 0.05)));
    all
}

/// The place between the two where the Bass Sax lies when it has rolled off the stage.
fn cradle(s: &Scene, q: Sq) -> P3 {
    let (x, y) = s.at(q);
    (x, y + 76.0, MID)
}

fn flippers(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&q) = it.came.sq.first() else { return };
    let (both, out) = (pivots(s, q), b - it.goes);
    let shoots = it.all("shoot").next();
    let down = it.all("drains").next().map(|t| t.b);
    let folds = ei(seg(out, 0.55, 1.1));
    let beat = 1.0 - eo((b + 0.25).rem_euclid(1.0));
    // it is over: the lamps go out, and all colours with them
    let dark = down.map_or(0.0, |d| there(b, d + 0.02, shoots.map_or(d + 1.0, |t| t.b), 0.1));
    fx.grey(0.85 * dark, &[]);
    let flash = shoots.map_or(0.0, |t| there(b, t.b, t.b + 1.3, 0.1));
    let there = seg(b, 0.0, 0.4) * (1.0 - folds);
    again_lamp(
        fx,
        s,
        q,
        there,
        (0.25 + 0.75 * beat).max(flash) * (1.0 - dark),
        b,
        flash,
    );
    for (i, &pivot) in both.iter().enumerate() {
        let side = if i == 0 { 1.0 } else { -1.0 };
        let comes = 0.12 * i as f64;
        let open = spring(seg(b, comes, comes + 0.6)) * (1.0 - folds);
        let mine = |x: &&(Option<usize>, f64)| x.0.is_none_or(|w| w == i);
        let swing = |b: f64| -> f64 { goes_off(it).iter().filter(mine).map(|x| swings(b - x.1)).sum() };
        // it twitches on the beats while it waits, now this one, now that one
        let turn = ((b + 0.25).floor() as i64).rem_euclid(2) == i as i64;
        let twitch = if b > BIG + 1.2 && turn && down.is_none_or(|d| b < d) {
            0.13 * hop((b + 0.25).rem_euclid(1.0), 0.0, 0.4)
        } else {
            0.0
        };
        let angle_at = |b: f64| {
            let a = lerp(FOLDED, RESTS, open) + (SWUNG - RESTS) * (swing(b) + twitch);
            if side > 0.0 { a } else { dmath::PI - a }
        };
        let size = 0.3 + 0.7 * seg(open, 0.0, 0.6).min(1.0);
        let way = angle_at(b);
        // the air behind a tip that swings
        let tips: Vec<P3> = (0..=6)
            .map(|k| up(polar(pivot, angle_at(b - 0.02 * f64::from(6 - k)), LONG * size), HIGH))
            .collect();
        if (swing(b) - swing(b - 0.05)).abs() > 0.2 {
            fx.trail(&tips, 40.0, LAMP, 0.75);
        }
        let lit = (0.3 * beat * seg(b, BIG, BIG + 1.0) + flash + hop(b, BIG - 0.1, BIG + 0.5)).min(1.0);
        fx.glow(
            up(polar(pivot, way, 0.6 * LONG * size), HIGH),
            90.0,
            LAMP,
            (0.18 + 0.4 * lit) * there * (1.0 - dark),
        );
        flipper(fx, pivot, way, size * there.min(1.0).max(0.02), lit * (1.0 - dark));
        cloud(
            fx,
            up(pivot, 0.0),
            58.0,
            6,
            SMOKE,
            seg(b, comes, comes + 0.8),
            it.id * 5 + i as u32,
        );
        cloud(
            fx,
            up(pivot, 0.0),
            48.0,
            5,
            SMOKE,
            seg(out, 0.9, 1.7),
            it.id * 7 + i as u32,
        );
    }
    if let Some(t) = shoots {
        shoots_back(fx, s, it, t, b - t.b, q);
    }
}

/// The lamp in the floor between them that says who is still to come: a star.
fn again_lamp(fx: &mut Fx, s: &Scene, q: Sq, there: f64, lit: f64, b: f64, flash: f64) {
    if there <= 0.0 {
        return;
    }
    let at = s.at(q);
    let r = 36.0 * there;
    fx.floor().disc(at, r + 5.0, INK, 0.75 * there);
    fx.floor().disc(at, r, mix([96.0, 20.0, 30.0], CHERRY, lit), there);
    let star: Vec<(f64, f64)> = (0..10)
        .map(|i| {
            let r = if i % 2 == 0 { 0.84 * r } else { 0.38 * r };
            polar(
                at,
                0.1 * dmath::PI * f64::from(2 * i) - 0.5 * dmath::PI + 0.6 * flash * b,
                r,
            )
        })
        .collect();
    fx.floor()
        .poly(&star, mix([150.0, 110.0, 60.0], [255.0, 240.0, 150.0], lit), there);
    fx.pool(at, 96.0, LAMP, 0.55 * lit * there);
}

/// Smack: they shoot it back in, and it crashes into an enemy, `b` beats after they went off.
fn shoots_back(fx: &mut Fx, s: &Scene, it: &Stay, t: &Told, b: f64, q: Sq) {
    let from = cradle(s, q);
    let age = b * s.beat;
    let seed = u64::from(it.id);
    let up_there = -0.5 * dmath::PI;
    fx.blow((from.0, from.1, 0.5 * MID), Some(up_there), LAMP, 1.6, age, seed);
    fx.embers(from, up_there, age, 0.8, 16, 520.0, GOLD, seed);
    if let Some(u) = after(b, 0.0, 0.8) {
        fx.ring3(
            (from.0, from.1, 20.0),
            40.0 + 130.0 * eo(u),
            20.0 * (1.0 - 0.7 * u),
            PINK,
            1.0 - u,
        );
    }
    let Some(&lands) = t.sq.get(1) else { return };
    if (0.0..SHOOTS + 0.2).contains(&b) {
        let line: Vec<P3> = (0..=8)
            .map(|k| flies_in(s, q, lands, b - 0.05 * f64::from(8 - k) - 0.05))
            .collect();
        fx.trail(&line, 46.0, LAMP, 0.7 * (1.0 - seg(b, SHOOTS, SHOOTS + 0.15)));
    }
    // right into it
    let (at, age) = (s.at(lands), (b - SHOOTS) * s.beat);
    let hit = t
        .who
        .first()
        .map_or(up(at, MID), |&f| between(up(at, MID), s.mid(f), 0.5));
    let way = t.who.first().map(|&f| angle(at, s.foot(f)));
    fx.blow(hit, way, GOLD, 1.25, age, seed + 1);
    fx.shock(at, 150.0, seg(age, 0.0, 0.35), GOLD);
    fx.dust(at, 70.0, seg(b, SHOOTS, SHOOTS + 0.8), seed);
    jackpot(fx, b, there(b, 0.0, 1.9, 0.12), Some(it.by));
}

/// Where the Bass Sax is `b` beats after they shot it from between them at `lands`.
fn flies_in(s: &Scene, q: Sq, lands: Sq, b: f64) -> P3 {
    let way = Throw::new(cradle(s, q), up(s.at(lands), MID), 90.0).in_view(s, MID);
    way.at(seg(b, 0.0, SHOOTS))
}

/// The wall like the glass of a pinball machine: bulbs run round it, and `who` shines in the middle.
fn jackpot(fx: &mut Fx, b: f64, on: f64, who: Option<usize>) {
    if on <= 0.0 {
        return;
    }
    let mut wall = fx.lamps();
    wall.fill([84.0, 8.0, 74.0], 0.95 * on);
    if let Some(who) = who {
        wall.sun(on, PINK, 0.9)
            .disc((0.0, 0.0), 0.84, LAMP, on)
            .fighter(who, (0.0, 0.0), 0.7, on);
    }
    for i in 0..20u32 {
        let x = -5.85 + 1.3 * f64::from(i / 2);
        let y = if i % 2 == 0 { 0.8 } else { -0.8 };
        let runs = (4.0 * b).floor() as i64 + i64::from(i / 2) + i64::from(i % 2);
        let lit = runs.rem_euclid(3) == 0;
        let col = if lit {
            [255.0, 246.0, 190.0]
        } else {
            [196.0, 96.0, 60.0]
        };
        wall.disc((x, y), if lit { 0.26 } else { 0.18 }, col, on);
    }
}

/// The way down: arrows run along it to the flippers; then up it goes, and the lamps light up under it.
fn drains(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("bat") else { return };
    let (Some(&foe), Some(&from), Some(&at)) = (t.who.first(), t.sq.first(), t.sq.get(1)) else {
        return;
    };
    let (from, to) = (s.at(from), s.at(at));
    jackpot(fx, b, there(b, -2.9, 1.3, 0.25), None);
    let far = dist(from, to);
    let on = there(b, -2.5, 0.1, 0.25);
    if on > 0.0 && far > 40.0 {
        let way = angle(from, to);
        let n = (far / 38.0).ceil().min(12.0) as u32;
        for i in 0..n {
            let u = (f64::from(i) + (2.0 * b).rem_euclid(1.0)) / f64::from(n);
            let (tip, col) = (along(from, to, u), if i % 2 == 0 { LAMP } else { PINK });
            let shows = on * seg(u, 0.0, 0.12) * (1.0 - seg(u, 0.9, 1.0));
            for side in [-1.0, 1.0] {
                let tail = polar(tip, way + dmath::PI - 0.75 * side, 34.0);
                fx.floor().line(tail, tip, 13.0, INK, 0.5 * shows);
                fx.light().line(tail, tip, 9.0, col, shows);
            }
        }
    }
    // smack
    let age = b * s.beat;
    let hit = (to.0, to.1 + 46.0, 14.0);
    fx.blow(hit, Some(-0.5 * dmath::PI), GOLD, 1.15, age, p.sn.into());
    fx.embers(hit, -0.5 * dmath::PI, age, 0.7, 12, 480.0, LAMP, p.sn.into());
    // (whoever is out of the fight drains between them instead)
    let Some(&up_there) = t.sq.get(2).filter(|_| s.health(foe).0 > 0.0) else {
        return;
    };
    let top = s.at(up_there);
    if (0.0..1.0).contains(&b) {
        // (it ends behind the ball)
        let line: Vec<P3> = (2..=9)
            .map(|i| s.mid_at(foe, s.t - 0.045 * f64::from(11 - i) * s.beat))
            .collect();
        fx.trail(&line, 50.0, PINK, 0.75 * (1.0 - seg(b, 0.8, 1.0)));
        fx.trail(&line, 20.0, WHITE, 0.6 * (1.0 - seg(b, 0.8, 1.0)));
    }
    let n = (dist(to, top) / 100.0).round().max(1.0) as u32;
    for i in 0..n {
        let u = f64::from(i + 1) / f64::from(n);
        let on = along(to, top, u);
        let lit = there(b, 0.8 * u - 0.12, 0.8 * u + 0.9, 0.2);
        if lit > 0.0 && s.geo.holds(on) {
            let col = if i % 2 == 0 { LAMP } else { PINK };
            fx.floor().disc(on, 33.0 * lit, INK, 0.7);
            fx.floor().disc(on, 28.0 * lit, col, 1.0);
            fx.light().ring(on, 40.0, 7.0, col, 0.5 * lit);
        }
    }
    fx.dust(top, 60.0, seg(b, 0.8, 1.6), p.sn.into());
    fx.shock(top, 110.0, seg((b - 0.8) * s.beat, 0.0, 0.3), GOLD);
}

/// It rolls down to them, flat it is, and up it flies. The Bass Sax plays along at its buttons.
fn batted(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        let taps: f64 = [-2.0, -1.5].iter().map(|&t| hop(b, t - 0.08, t + 0.3)).sum();
        let (calls, press) = (hop(b, -2.8, -2.35), hop(b, -0.08, 0.5));
        return Body {
            squash: (
                1.0 + 0.12 * calls + 0.08 * taps + 0.16 * press,
                1.0 - 0.18 * calls - 0.12 * taps - 0.22 * press,
            ),
            roll: 7.0 * (hop(b, -2.08, -1.7) - hop(b, -1.58, -1.2)),
            ..Body::SAME
        };
    }
    let Some(t) = p.told("bat").filter(|t| t.who.first() == Some(&who)) else {
        return Body::SAME;
    };
    let (Some(&from), Some(&at)) = (t.sq.first(), t.sq.get(1)) else {
        return Body::SAME;
    };
    let (from, to) = (s.at(from), s.at(at));
    let far = dist(from, to);
    let mut now = Body::SAME;
    if b < 0.0 && far > 1.0 {
        // (as many whole turns as it takes, so that it lies as it did)
        let turns = (far / (dmath::TAU * MID)).round().max(1.0);
        let side = if to.0 < from.0 { -1.0 } else { 1.0 };
        now.roll = side * 360.0 * turns * (dist(from, s.foot(who)) / far).min(1.0);
    }
    let (flat, long) = (hop(b, -0.04, 0.16), hop(b, 0.1, 0.75));
    let lands = hop(b, 0.78, 1.15);
    now.squash = (
        1.0 + 0.42 * flat - 0.08 * long + 0.24 * lands,
        1.0 - 0.46 * flat + 0.1 * long - 0.28 * lands,
    );
    now.glow = 0.55 * flat;
    now
}

/// The Bass Sax rolls off the stage, lies between the flippers, and is shot at an enemy, who gets it full on.
fn shot(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let (Some(&q), shoot) = (it.came.sq.first(), it.all("shoot").next()) else {
        return Body::SAME;
    };
    if who != it.by {
        let Some(t) = shoot.filter(|t| t.who.first() == Some(&who)) else {
            return Body::SAME;
        };
        let since = b - t.b - SHOOTS;
        let way = t.sq.get(1).map_or(0.0, |&l| angle(s.at(l), s.foot(who)));
        let (hit, wobbles) = (hop(since, -0.02, 0.4), seg(since, 0.0, 0.9));
        let side = dmath::cos(way).abs();
        return Body {
            by: (26.0 * hit * dmath::cos(way), 26.0 * hit * dmath::sin(way), 0.0),
            squash: (
                lerp(1.0 + 0.18 * hit, 1.0 - 0.3 * hit, side),
                lerp(1.0 - 0.24 * hit, 1.0 + 0.14 * hit, side),
            ),
            roll: if since > 0.0 {
                20.0 * wave(2.0 * wobbles) * (1.0 - wobbles)
            } else {
                0.0
            },
            ..Body::SAME
        };
    }
    let Some(d) = it.all("drains").next().map(|t| t.b).filter(|&d| b >= d) else {
        return Body::SAME;
    };
    let (mid, lies) = (s.mid(who), cradle(s, q));
    let place = |at: P3| (at.0 - mid.0, at.1 - mid.1, at.2 - mid.2);
    let Some(t) = shoot.filter(|t| b >= t.b) else {
        // down there it goes, and it is over
        let end = shoot.map_or(d + 0.5, |t| t.b);
        let from = it
            .all("drains")
            .next()
            .and_then(|t| t.sq.first())
            .map_or(mid, |&f| up(s.at(f), MID));
        let (u, bounce) = (seg(b, d, d + 0.74 * (end - d)), hop(b, d + 0.74 * (end - d), end));
        let mut at = Throw::new(from, lies, 60.0).at(u);
        at.1 -= 14.0 * bounce;
        return Body {
            by: place(at),
            roll: 540.0 * u,
            ring: 1.0 - seg(u, 0.0, 0.3),
            tint: mix([1.0; 3], [0.62, 0.62, 0.7], u),
            ..Body::SAME
        };
    };
    let since = b - t.b;
    let u = seg(since, 0.0, SHOOTS);
    let lands = hop(since, SHOOTS - 0.02, SHOOTS + 0.45);
    let squash = (1.0 + 0.22 * lands, 1.0 - 0.26 * lands);
    if u >= 1.0 {
        return Body { squash, ..Body::SAME };
    }
    let to = t.sq.get(1).copied().unwrap_or(q);
    Body {
        by: place(flies_in(s, q, to, since)),
        ring: seg(u, 0.6, 1.0),
        glow: 0.4 * (1.0 - u),
        squash: (
            1.0 + 0.3 * hop(since, -0.02, 0.14),
            1.0 - 0.34 * hop(since, -0.02, 0.14),
        ),
        ..Body::SAME
    }
}
