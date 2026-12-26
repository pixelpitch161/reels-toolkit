//! Contrabass Clarinet, the tugboat: a little boat with a gold funnel that puffs, its striped rope with somebody on it, a fat
//! tire that bounces off everybody, a fog that creeps after you with two lights in it, and the ship the lights belong to.

use super::prelude::*;

mod ship;

use ship::{BOW, Seen, ship, surf};

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => throws_its_rope(fx, s, p, b),
        Slot::Lv2 => tire_rolls(fx, s, p, b),
        Slot::Lv3 => fog_comes(fx, s, p, b),
        Slot::Low => ship_comes(fx, s, p, b),
    }
    tugboat(fx, s, p.who, b, afloat(b));
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "rope" => on_the_rope(fx, s, it, b),
        "tire" => in_the_tire(fx, s, it, b),
        "fog" => fog_creeps(fx, s, it, b),
        "ship" => ship_stays(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        return chugs(s, p, b);
    }
    match p.slot {
        Slot::Ability if Some(who) == p.foe() => yanked(s, p, b),
        Slot::Lv2 if Some(who) == p.foe() => plopped(b),
        Slot::Lv3 => swallowed(p, b, who),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "rope" if it.came.who.first() == Some(&who) => towed(s, it, b),
        "rope" | "ship" if who == it.by && b < it.goes => rocks(b, seg(b, 1.0, 2.0)),
        "tire" => boing(s, it, b, who),
        _ => Body::SAME,
    }
}

const TEAL: V3 = [18.0, 158.0, 168.0];
const HULL: V3 = [12.0, 104.0, 122.0];
const BOTTOM: V3 = [206.0, 48.0, 44.0];
const TIRE: V3 = [34.0, 34.0, 44.0];
const FOAM: V3 = [226.0, 246.0, 255.0];
const ORANGE: V3 = [255.0, 136.0, 34.0];
const CREAM: V3 = [255.0, 236.0, 196.0];
/// The colour of its bangs.
const YELLOW: V3 = [255.0, 214.0, 70.0];

// ---- the tugboat

/// How much of its boat is there: from just before its turn until it is over.
fn afloat(b: f64) -> f64 {
    spring(seg(b, -3.9, -3.4)) * (1.0 - ei(seg(b, 1.6, 2.0)))
}

/// It rocks on the waves.
fn rocks(b: f64, k: f64) -> Body {
    Body {
        roll: 5.0 * wave(0.5 * b) * k,
        ..Body::up((9.0 + 4.0 * wave(b)) * k)
    }
}

/// Which way its bow points: the way it goes, or the way it went last; at first to the middle of the stage.
fn heading(s: &Scene, who: usize) -> f64 {
    let at = |beats: f64| s.foot_at(who, s.t - beats * s.beat).0;
    for i in 0..14 {
        let ago = 0.25 * f64::from(i);
        let x = at(ago) - at(ago + 0.25);
        if x.abs() > 5.0 {
            return x.signum();
        }
    }
    let middle = 0.5 * (s.geo.tc(0.0, 0.0).0 - 50.0 + s.geo.x1());
    if s.foot(who).0 <= middle { 1.0 } else { -1.0 }
}

/// Its funnel, its hull before the ball, three old tires along it, foam round it, and a puff on every half beat.
fn tugboat(fx: &mut Fx, s: &Scene, who: usize, b: f64, k: f64) {
    if k < 0.05 || !s.there(who) {
        return;
    }
    let (x, y, h) = s.mid(who);
    let (dir, rock) = (heading(s, who), 0.07 * wave(0.5 * b));
    let chimney = |(x, y, h): P3| (x - 15.0 * dir, y, h + 34.0);
    let mut t = Tool::sized(Place::facing(behind(chimney((x, y, h)), 30.0), rock), k);
    t.slab(&[(-15.0, -6.0), (-19.0, 50.0), (19.0, 50.0), (15.0, -6.0)], GOLD)
        .slab(&[(-17.6, 26.0), (-18.4, 39.0), (18.4, 39.0), (17.6, 26.0)], BOTTOM)
        .rod((-20.0, 50.0), (20.0, 50.0), 5.0, TIRE);
    fx.tool(t);
    // put, put, put
    let n = (2.0 * b).floor();
    for i in 0..5 {
        let born = 0.5 * (n - f64::from(i));
        let u = (b - born) / 2.2;
        if born < -3.6 || !(0.0..1.0).contains(&u) {
            continue;
        }
        let at = chimney(s.mid_at(who, s.t - (b - born) * s.beat));
        let big = if (n - f64::from(i)).rem_euclid(2.0) < 0.5 {
            30.0
        } else {
            20.0
        };
        let seed = (born * 2.0 + 4000.0) as u64;
        fx.puff(
            (at.0 - 16.0 * dir * u, at.1, at.2 + 56.0 * k + 78.0 * u),
            big * k,
            WHITE,
            0.12 + 0.8 * u,
            seed,
        );
    }
    // the wake it leaves on the squares
    wake(fx, s, who, k);
    let m = |x: f64| x * dir;
    let mut t = Tool::sized(Place::facing(behind((x, y, h - 24.0), -48.0), rock), k);
    let foam = |i: i32| (13.0 * f64::from(i), -29.0 + 3.0 * wave(b + 0.3 * f64::from(i)));
    for i in -5..=5 {
        t.dot(foam(i), 10.0, [150.0, 214.0, 244.0]);
    }
    t.slab(
        &[
            (m(-64.0), 16.0),
            (m(-57.0), -27.0),
            (m(42.0), -27.0),
            (m(66.0), -4.0),
            (m(82.0), 30.0),
            (m(54.0), 20.0),
            (m(0.0), 12.0),
        ],
        TEAL,
    )
    .slab(
        &[(m(-59.0), -13.0), (m(-57.0), -27.0), (m(42.0), -27.0), (m(58.0), -13.0)],
        HULL,
    )
    .taper(
        &[(m(-64.0), 16.0), (m(0.0), 12.0), (m(54.0), 20.0), (m(82.0), 30.0)],
        4.0,
        4.6,
        WHITE,
    );
    for x in [-38.0, -4.0, 30.0] {
        t.dot((m(x), -6.0), 13.0, TIRE)
            .dot((m(x), -6.0), 5.6, [128.0, 134.0, 150.0]);
    }
    for i in [-4, -1, 2, 4] {
        t.dot((foam(i).0, -34.0 + 3.0 * wave(b + 0.4 * f64::from(i))), 7.5, FOAM);
    }
    fx.tool(t);
}

/// White water behind somebody who moves over the squares.
fn wake(fx: &mut Fx, s: &Scene, who: usize, k: f64) {
    let foot = |beats: f64| s.foot_at(who, s.t - beats * s.beat);
    for i in (1..=16).rev() {
        let ago = 0.14 * f64::from(i);
        let (p, q) = (foot(ago), foot(ago + 0.14));
        if dist(p, q) < 3.0 || dist(p, q) > 90.0 {
            continue;
        }
        let u = ago / 2.4;
        let way = angle(q, p);
        fx.floor()
            .disc(p, 34.0 * (1.0 - 0.3 * u), [60.0, 170.0, 224.0], 0.75 * k * (1.0 - u));
        for side in [-1.0, 1.0] {
            let at = polar(p, way + side * dmath::PI / 2.0, 18.0 + 30.0 * u);
            fx.light()
                .disc(at, 19.0 * (1.0 - 0.6 * u), WHITE, 0.95 * k * (1.0 - u * u));
        }
    }
}

/// How it moves in its own turn: it rocks, and pulls whatever it pulls.
fn chugs(s: &Scene, p: &Played, b: f64) -> Body {
    let rocks = rocks(b, afloat(b));
    match p.slot {
        Slot::Ability => {
            // (the yank nearly pulls it over)
            let Some(foe) = p.foe() else { return rocks };
            let (x, y) = polar((0.0, 0.0), angle(s.foot(foe), s.foot(p.who)), 26.0 * hop(b, -0.05, 0.6));
            rocks.and(Body {
                by: (x, y, 0.0),
                roll: 0.7 * x,
                ..Body::SAME
            })
        }
        Slot::Low if b < 0.35 => {
            // it strains at its rope on every beat, and slips back again
            let u = (b + 4.0).rem_euclid(1.0);
            let k = if b < 0.0 {
                (1.0 - eo(u)) * seg(b, -3.3, -3.0)
            } else {
                0.0
            };
            rocks.and(Body {
                by: (0.0, 30.0 * k, 0.0),
                squash: (1.0 - 0.10 * k, 1.0 + 0.10 * k),
                ..Body::SAME
            })
        }
        _ => rocks,
    }
}

// ---- Tug life

/// A thick rope with orange and cream stripes from `a` to `z`, hanging down by `sag` halfway.
fn rope(fx: &mut Fx, a: P3, z: P3, sag: f64) {
    strands(fx, a, z, (sag, 0.0), (7.5, 21.0));
}

/// Such a rope, `r` in radius, each of its stripes `stripe` long, which also lies in a bow to either side by `loose`.
fn strands(fx: &mut Fx, a: P3, z: P3, (sag, loose): (f64, f64), (r, stripe): (f64, f64)) {
    let long = dmath::hypot(dist((a.0, a.1), (z.0, z.1)), a.2 - z.2);
    let n = (long / stripe).ceil().clamp(1.0, 50.0) as u32;
    let across = angle((a.0, a.1), (z.0, z.1)) + dmath::PI / 2.0;
    let at = |i: u32| {
        let u = f64::from(i) / f64::from(n);
        let (x, y, h) = between(a, z, u);
        let (x, y) = polar((x, y), across, loose * wave(u) * bump(u));
        (x, y, (h - sag * bump(u)).max(r))
    };
    for i in 0..n {
        let col = if i % 2 == 0 { ORANGE } else { CREAM };
        fx.pipe(&[(at(i), r), (at(i + 1), r)], col, 0.0);
    }
}

/// How flat what lies round a belly is drawn.
const FLAT: f64 = 0.40;

/// A loop of it round `mid`, `r` in radius, turned by `turn` (whole turns).
fn noose(fx: &mut Fx, mid: P3, r: f64, turn: f64) {
    const N: u32 = 14;
    let at = |i: u32| {
        let (x, y) = polar((0.0, 0.0), dmath::TAU * (turn + f64::from(i) / f64::from(N)), r);
        // (its near half before the ball, its far one behind it)
        behind((mid.0 + x, mid.1, mid.2 - FLAT * y), -46.0 * (y / r))
    };
    for i in 0..N {
        let col = if i % 2 == 0 { ORANGE } else { CREAM };
        fx.pipe(&[(at(i), 8.0), (at(i + 1), 8.0)], col, 0.0);
    }
}

/// Where its rope is made fast: at the stern.
fn stern(s: &Scene, who: usize) -> P3 {
    let (x, y, h) = s.mid(who);
    (x - 58.0 * heading(s, who), y + 8.0, h - 12.0)
}

/// The point of the loop round `foe` that is nearest to the tugboat.
fn knot(s: &Scene, foe: usize, from: P3) -> P3 {
    let (x, y, h) = s.mid(foe);
    let (dx, dy) = polar((0.0, 0.0), angle((x, y), (from.0, from.1)), 48.0);
    (x + dx, y + 0.6 * dy, h - 8.0)
}

fn throws_its_rope(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let ends = stern(s, p.who);
    if b < 0.0 {
        if !s.there(p.who) || !s.there(foe) {
            return;
        }
        // it whirls the loop over its funnel, and throws
        let (x, y, h) = s.mid(p.who);
        let over = |b: f64| {
            let (dx, dy) = polar((0.0, 0.0), dmath::TAU * 1.5 * b, 30.0);
            (x + dx, y + 0.4 * dy, h + 118.0)
        };
        const THROWS: f64 = -0.8;
        let k = spring(seg(b, -2.9, -2.3));
        if k < 0.05 {
            return;
        }
        let u = seg(b, THROWS, 0.0);
        let at = if b < THROWS {
            over(b)
        } else {
            Throw::new(over(THROWS), s.mid(foe), 90.0).in_view(s, 50.0).at(u)
        };
        noose(fx, at, 56.0 * k + 10.0 * bump(u), 1.5 * b);
        rope(fx, ends, (at.0 - 30.0, at.1, at.2 - 6.0), 30.0);
        return;
    }
    let (at, age) = (s.mid(foe), b * s.beat);
    let knot = knot(s, foe, ends);
    fx.blow(
        (knot.0, knot.1 + 10.0, knot.2 + 14.0),
        Some(angle((at.0, at.1), (ends.0, ends.1))),
        ORANGE,
        1.1,
        age,
        p.sn.into(),
    );
    fx.shock((at.0, at.1), 120.0, seg(age, 0.0, 0.4), CREAM);
}

/// It is squeezed in the middle, and jerked towards the tugboat.
fn yanked(s: &Scene, p: &Played, b: f64) -> Body {
    let Some(foe) = p.foe() else { return Body::SAME };
    let k = hop(b, -0.04, 0.55);
    let (x, y) = polar((0.0, 0.0), angle(s.foot(foe), s.foot(p.who)), 52.0 * k);
    Body {
        by: (x, y, 14.0 * k),
        roll: 0.5 * x,
        squash: (1.0 - 0.22 * k, 1.0 + 0.18 * k),
        ..Body::SAME
    }
}

/// How tight the rope is at `b`, 0 to 1: as it is thrown, and at every pull.
fn tight(it: &Stay, b: f64) -> f64 {
    let pull = |at: f64| seg(b, at - 0.7, at - 0.35) * (1.0 - seg(b, at + 0.1, at + 0.8));
    let first = 1.0 - seg(b, 0.35, 1.1);
    it.all("towed").map(|t| pull(t.b)).fold(first, f64::max)
}

/// It leans back against the way it is pulled, and bumps along.
fn towed(s: &Scene, it: &Stay, b: f64) -> Body {
    let mut body = Body::SAME;
    for t in it.all("towed") {
        let k = seg(b, t.b - 0.62, t.b - 0.4) * (1.0 - seg(b, t.b, t.b + 0.35));
        let x = s.at(t.sq[1]).0 - s.at(t.sq[0]).0;
        body = body.and(Body {
            roll: -0.24 * x * k,
            squash: (1.0 + 0.10 * k, 1.0 - 0.10 * k),
            ..Body::up(9.0 * wave(3.0 * b).abs() * k)
        });
    }
    body
}

fn on_the_rope(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    if !s.there(foe) || !s.there(it.by) {
        return;
    }
    let ends = stern(s, it.by);
    let out = seg(b, it.goes, it.goes + 0.6);
    if out >= 1.0 {
        return;
    }
    let mid = s.mid(foe);
    let belly = (mid.0, mid.1, mid.2 - 8.0);
    if out > 0.0 {
        // it slips off over its head and flies back to the tugboat
        let u = ei(out);
        let at = Throw::new(belly, ends, 80.0).at(u);
        noose(fx, at, lerp(56.0, 16.0, u), 1.5 * b);
        rope(fx, ends, (at.0, at.1, at.2 - 4.0), 24.0 * (1.0 - u));
        return;
    }
    let k = tight(it, b);
    noose(fx, belly, 46.0 + 5.0 * (1.0 - k), 0.0);
    let far = dist((ends.0, ends.1), (mid.0, mid.1));
    rope(
        fx,
        ends,
        knot(s, foe, ends),
        (1.0 - k) * (18.0 + 0.10 * far) + 2.0 * wave(6.0 * b) * k,
    );
    wake(fx, s, foe, 1.0);
    for (i, t) in it.all("towed").enumerate() {
        if (t.b - 0.62..t.b).contains(&b) {
            let (p, q) = (s.at(t.sq[0]), s.at(t.sq[1]));
            fx.streaks((mid.0, mid.1, 20.0), angle(p, q), 110.0, 30.0, FOAM, 0.9);
        }
        let to = s.at(t.sq[1]);
        fx.splash(
            up(to, 10.0),
            (b - t.b + 0.15) * s.beat,
            0.6,
            7,
            230.0,
            FOAM,
            u64::from(it.id) * 5 + i as u64,
        );
    }
    tugboat(
        fx,
        s,
        it.by,
        b,
        seg(b, 0.0, 0.2) * (1.0 - seg(b, it.goes, it.goes + 0.3)),
    );
}

// ---- SPARE TIRE

/// How thick the tire is, and how far out its middle lies when somebody wears it.
const THICK: f64 = 17.0;
const WIDE: f64 = 56.0;

/// The tire upright, as it rolls: its hub at `at`, `size` of its size, turned by `roll`.
fn wheel(fx: &mut Fx, at: P3, size: f64, roll: f64) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), size);
    let ring = |r: f64, i: i32, n: i32| polar((0.0, 0.0), dmath::TAU * f64::from(i) / f64::from(n), r);
    for i in 0..18 {
        t.rod(ring(33.0, i, 18), ring(33.0, i + 1, 18), 15.0, TIRE);
    }
    for i in 0..12 {
        t.rod(ring(43.0, i, 12), ring(48.0, i, 12), 3.0, [92.0, 94.0, 112.0]);
    }
    for i in 0..18 {
        t.rod(ring(26.0, i, 18), ring(26.0, i + 1, 18), 2.4, [236.0, 236.0, 240.0]);
    }
    fx.tool(t);
}

/// The tire round a belly with its middle at `mid`, `k` of its size, wobbling by `wobble`.
fn tire_round(fx: &mut Fx, mid: P3, k: f64, wobble: f64) {
    const N: i32 = 12;
    for near in [false, true] {
        let half = if near { 0.0 } else { dmath::PI };
        let at = |i: f64, r: f64, up: f64| {
            let a = half + dmath::PI * i / f64::from(N);
            let (x, y) = polar((0.0, 0.0), a, r * (1.0 + 0.16 * wobble * dmath::cos(2.0 * a)));
            (x, up - 12.0 - FLAT * y * (1.0 - 0.5 * wobble))
        };
        let mut t = Tool::sized(Place::facing(behind(mid, if near { -50.0 } else { 50.0 }), 0.0), k);
        let round = |r: f64, up: f64| -> Vec<(f64, f64)> { (0..=N).map(|i| at(f64::from(i), r, up)).collect() };
        for w in round(WIDE, 0.0).windows(2) {
            t.rod(w[0], w[1], THICK, TIRE);
        }
        if near {
            // its chunky treads, and a white line round it
            for i in 0..N {
                let i = f64::from(i);
                t.rod(
                    at(i + 0.65, WIDE + 6.0, -13.0),
                    at(i + 0.35, WIDE + 6.0, -1.0),
                    3.6,
                    [112.0, 114.0, 134.0],
                );
            }
            for w in round(WIDE - 7.0, 9.0).windows(2) {
                t.rod(w[0], w[1], 2.6, [236.0, 236.0, 240.0]);
            }
        }
        fx.tool(t);
    }
}

fn plopped(b: f64) -> Body {
    let k = hop(b, -0.03, 0.4);
    let w = 0.10 * wave(2.5 * b) * (1.0 - seg(b, 0.3, 1.3)) * seg(b, 0.0, 0.3);
    Body {
        squash: (1.0 + 0.24 * k + w, 1.0 - 0.30 * k - w),
        ..Body::SAME
    }
}

fn tire_rolls(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(foe) = p.foe() else { return };
    let (leaves, hops) = (-1.35, -0.42);
    let foot = s.foot_at(foe, p.one);
    // how high it balances on top of the tugboat
    let perch = |foot: (f64, f64)| (MID + 124.0).min(headroom(s, up(foot, 0.0)) - 72.0);
    if (-3.5..leaves).contains(&b) && s.there(p.who) {
        // it balances on top of the tugboat and spins, faster and faster
        let (x, y, h) = s.mid(p.who);
        let (dir, u) = (if foot.0 >= x { 1.0 } else { -1.0 }, seg(b, -3.5, leaves));
        let hops = 20.0 * wave(0.5 * b).abs();
        wheel(
            fx,
            (x, y + 12.0, perch((x, y)) + (h - MID) + hops),
            spring(seg(b, -3.5, -3.0)),
            dir * 15.0 * u * u,
        );
    }
    if (leaves..0.0).contains(&b) && s.there(p.who) {
        let start = s.foot_at(p.who, p.one + leaves * s.beat);
        let dir = if foot.0 >= start.0 { 1.0 } else { -1.0 };
        let before = polar(foot, angle(foot, start), 78.0);
        let u = seg(b, leaves, hops);
        let long = dist(start, before);
        let turns = |far: f64| dir * far / 48.0;
        if b < hops {
            let at = along(start, before, u);
            let h = lerp(perch(start), 48.0, ei(seg(u, 0.0, 0.35)))
                + 34.0 * wave(1.5 * u).abs() * seg(u, 0.35, 0.4) * (1.0 - 0.4 * u);
            wheel(fx, (at.0, at.1 + 12.0, h), 1.0, turns(long * u));
            fx.streaks((at.0, at.1, 30.0), angle(start, before), 90.0, 26.0, WHITE, 0.7 * u);
            fx.dust(along(start, before, 0.45), 30.0, seg(u, 0.45, 0.9), p.sn.into());
        } else {
            // up it hops, lies down in the air and comes down over the ball
            let u = seg(b, hops, 0.0);
            let (x, y, h) = s.mid_at(foe, p.one);
            let over = Throw::new((before.0, before.1 + 12.0, 48.0), (x, y, h + 62.0), 84.0).in_view(s, 60.0);
            if u < 0.55 {
                wheel(fx, over.at(eo(u / 0.55)), 1.0, turns(long) + dir * 2.0 * u);
            } else {
                let v = ei(seg(u, 0.55, 1.0));
                tire_round(fx, (x, y, lerp(h + 100.0, h, v)), 1.0 + 0.1 * bump(v), 0.0);
            }
        }
    }
    if b >= 0.0 {
        let age = b * s.beat;
        fx.shock(foot, 140.0, seg(age, 0.0, 0.4), WHITE);
        fx.blow((foot.0, foot.1 + 44.0, 46.0), None, YELLOW, 1.15, age, p.sn.into());
        fx.dust(foot, 70.0, seg(age, 0.0, 0.5), u64::from(p.sn) + 1);
    }
}

/// Both are squashed where they meet, and jump apart as if off a trampoline.
fn boing(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let mut body = Body::SAME;
    for t in it.all("boing").filter(|t| t.who.contains(&who)) {
        let (flat, long) = (hop(b, t.b - 0.12, t.b + 0.12), hop(b, t.b + 0.08, t.b + 0.55));
        let jelly = 0.13 * wave(3.0 * (b - t.b)) * seg(b, t.b + 0.5, t.b + 0.6) * (1.0 - seg(b, t.b + 0.6, t.b + 1.7));
        let other = t.who.first() != Some(&who);
        let turns = if other { 360.0 * eo(seg(b, t.b, t.b + 0.7)) } else { 0.0 };
        body = body.and(Body {
            squash: (
                1.0 - 0.3 * flat + 0.16 * long + jelly,
                1.0 + 0.24 * flat - 0.14 * long - jelly,
            ),
            turn: turns,
            ..Body::SAME
        });
    }
    body
}

fn in_the_tire(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&who) = it.came.who.first() else { return };
    let mut wobble = 0.9 * wave(2.5 * b) * (1.0 - seg(b, 0.1, 1.4));
    for (i, t) in it.all("boing").enumerate() {
        let (a, z) = (s.at(t.sq[0]), s.at(t.sq[1]));
        let (age, seed) = ((b - t.b) * s.beat, u64::from(it.id) * 3 + i as u64);
        let c = along(a, z, 0.5);
        if (0.0..1.6).contains(&(b - t.b)) {
            wobble = wave(3.0 * (b - t.b)) * (1.0 - (b - t.b) / 1.6);
        }
        // (its star before both of them, where one sees it)
        let at = up(c, MID + 10.0);
        fx.blow(at, None, YELLOW, 1.3, age, seed);
        fx.star(behind(at, -90.0), 74.0, YELLOW, age, seed);
        fx.shock(c, 150.0, seg(age, 0.0, 0.4), WHITE);
        // boing: rings of air on both sides
        for (from, late) in [(a, 0.0), (z, 0.0), (a, 0.16), (z, 0.16)] {
            if let Some(u) = after(b, t.b + late, 0.55) {
                let at = along(c, from, 0.4 + 1.1 * u);
                fx.ring3(up(at, MID), 34.0 + 46.0 * u, 11.0 * (1.0 - u), WHITE, 0.9 * (1.0 - u));
            }
        }
    }
    let out = b - it.goes;
    if out < 0.0 {
        if s.there(who) {
            tire_round(fx, s.mid(who), 1.0, wobble);
        }
        return;
    }
    // it slips off, gets up and rolls away over the nearest side of the stage
    let last = s.foot_at(who, it.from + it.goes * s.beat);
    let left = s.geo.tc(0.0, 0.0).0 - 50.0;
    let dir = if last.0 < 0.5 * (left + s.geo.x1()) { -1.0 } else { 1.0 };
    if out < 0.35 {
        tire_round(fx, up(last, lerp(MID, 20.0, ei(out / 0.35))), 1.0 + 0.5 * out, 0.0);
        return;
    }
    let u = out - 0.35;
    let far = 60.0 * u + 170.0 * u * u;
    let at = (last.0 + dir * far, last.1 + 46.0);
    let off = s.geo.off(at);
    let h = 48.0 + 26.0 * hop(out, 0.35, 0.85) - 1.3 * off;
    wheel(
        fx,
        (at.0, at.1, h),
        spring(seg(out, 0.35, 0.6)) * (1.0 - seg(out, 1.75, 2.0)),
        dir * far / 48.0,
    );
}

// ---- FOG BANK

const MIST: V3 = [206.0, 214.0, 232.0];
const MURK: V3 = [138.0, 148.0, 180.0];

/// One soft lump of fog that drifts about `at`, `r` in radius when it is all there; as it goes it thins out by `thin`.
fn lump_of_fog(fx: &mut Fx, at: P3, r: f64, thin: f64, (b, seed): (f64, u32), col: V3) {
    let d = |i: u64| dice(seed, 40 + i);
    let by = (13.0 * wave(0.125 * b + d(0)), 0.0, 5.0 * wave(0.2 * b + d(1)));
    let u = lerp(0.28 + 0.05 * wave(0.17 * b + d(2)), 1.0, thin);
    fx.puff(moved(at, by), r, col, u, seed.into());
}

/// The fog over three by three squares round floor point `at`: `k` of it has come, and it has thinned out by `thin`. In it
/// `looms` something dark (0 to 1) that has two lights, each `on` so much. It shakes by `shake`.
fn fog(
    fx: &mut Fx,
    s: &Scene,
    at: (f64, f64),
    (k, thin): (f64, f64),
    (b, seed): (f64, u32),
    (looms, on): (f64, [f64; 2]),
    shake: f64,
) {
    if k < 0.05 {
        return;
    }
    let (x, y) = (at.0 + 9.0 * shake * wave(7.0 * b), at.1);
    fx.pool((x, y + 20.0 * k), 230.0 * k, MIST, 0.6 * (1.0 - thin));
    let tone = |u: f64| mix(MURK, MIST, u);
    let mut n = 0;
    let mut lump = |fx: &mut Fx, (dx, dy, h): P3, back: f64, r: f64, col: V3| {
        n += 1;
        let at = behind((x + k * dx, y + k * dy, k * h), back);
        lump_of_fog(fx, at, r * k, thin, (b, seed * 32 + n), col);
    };
    // the high ones behind that dark thing in its middle
    let foot = (x, y - 26.0 * k);
    // (which is as big as it may be under the name's banner)
    let size = (headroom(s, up(foot, 0.0)) * std::f64::consts::FRAC_1_SQRT_2 / 400.0).clamp(0.48, 0.68);
    for (dx, dy, h) in [
        (-112.0, -112.0, 62.0),
        (112.0, -112.0, 68.0),
        (-82.0, -108.0, 128.0),
        (84.0, -108.0, 136.0),
    ] {
        lump(fx, (dx, dy, h), 34.0, 80.0, tone(0.15));
    }
    let shape = Seen {
        size: size * looms,
        clear: 0.0,
        on,
        long: 100.0,
        roll: 0.035 * wave(0.25 * b),
    };
    ship(fx, up(foot, 4.0 * wave(0.25 * b + 0.2)), shape);
    // and the low ones, row by row
    for (dy, h, back, r, wide, col) in [
        (-60.0, 40.0, 16.0, 70.0, 122.0, tone(0.5)),
        (22.0, 24.0, 0.0, 68.0, 124.0, tone(0.85)),
        (92.0, 20.0, 0.0, 62.0, 120.0, mix(MIST, WHITE, 0.3)),
    ] {
        for i in 0..4 {
            lump(fx, (wide * (f64::from(i) / 1.5 - 1.0), dy, h), back, r, col);
        }
    }
    // (and two that drift past its bow)
    lump(fx, (-48.0, -10.0, 64.0), 0.0, 46.0, tone(0.6));
    lump(fx, (60.0, -12.0, 44.0), 0.0, 42.0, tone(0.6));
}

/// The chance that shapes the cloud that has come to `q`, wherever it creeps then.
fn seed_of(q: Sq) -> u32 {
    u32::from(q.c.unsigned_abs()) * 31 + u32::from(q.r.unsigned_abs()) * 7
}

/// How the lights look at `b`: they blink now and then.
fn blinks(b: f64) -> f64 {
    1.0 - hop(b.rem_euclid(4.0), 2.2, 2.5) - hop(b.rem_euclid(4.0), 2.6, 2.9)
}

/// When the cloud has closed over them.
const CLOSED: f64 = -1.7;

/// It is swallowed, and gone.
fn swallowed(p: &Played, b: f64, who: usize) -> Body {
    let there = p.told("fog").is_some_and(|t| t.who.contains(&who));
    if !there || !(CLOSED - 0.7..0.0).contains(&b) {
        return Body::SAME;
    }
    if b >= CLOSED {
        return Body::HIDDEN;
    }
    // (it shivers)
    Body {
        by: (5.0 * wave(8.0 * b), 0.0, 0.0),
        scale: 1.0 - 0.7 * ei(seg(b, CLOSED - 0.35, CLOSED)),
        ..Body::SAME
    }
}

fn fog_comes(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(told) = p.told("fog") else { return };
    let Some(&q) = told.sq.first() else { return };
    let to = s.at(q);
    if !(-3.6..0.0).contains(&b) {
        return;
    }
    // it comes out of its funnel, and rolls over there
    let from = s.foot_at(p.who, p.one - 3.0 * s.beat);
    for i in 0..9u32 {
        let leaves = -3.6 + 0.16 * f64::from(i);
        if let Some(u) = after(b, leaves, 1.0) {
            let at = Throw::new(up(from, 130.0), up(to, 60.0), 60.0)
                .in_view(s, 50.0)
                .at(eo(u));
            fx.puff(at, 62.0, MIST, 0.12 + 0.55 * u, u64::from(p.sn * 11 + i));
        }
    }
    let u = seg(b, -3.4, CLOSED);
    let at = along(from, to, 0.25 + 0.75 * eo(u));
    let u = 0.3 + 0.7 * u;
    let one = |at: f64| spring(seg(b, at, at + 0.25));
    let shake = seg(b, -0.45, 0.0);
    if b < -3.4 {
        return;
    }
    // it is thickest before whoever it swallows
    let thick = eo(seg(b, CLOSED - 0.9, CLOSED - 0.2));
    if thick > 0.05 {
        let mut n = seed_of(q) * 32 + 20;
        for &v in &told.who {
            let (x, y) = s.foot(v);
            for (dx, h) in [(-22.0, 40.0), (20.0, 62.0), (4.0, 24.0)] {
                n += 1;
                let at = behind((x + dx, y, h), -50.0);
                lump_of_fog(fx, at, 58.0 * thick, 0.0, (b, n), mix(MURK, MIST, 0.8));
            }
        }
    }
    // (the dark thing comes up in it when it is there)
    let looms = eo(seg(b, -2.3, -1.5));
    let on = [one(-1.3), one(-0.95)];
    fog(fx, s, at, (u, 0.0), (b, seed_of(q)), (looms, on), shake);
}

fn fog_creeps(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&q) = it.came.sq.first() else { return };
    let mut at = s.at(q);
    for t in it.all("creeps") {
        at = along(at, s.at(t.sq[1]), seg(b, t.b - 0.6, t.b));
    }
    let out = seg(b, it.goes, it.goes + 1.7);
    let shake = it
        .all("rammed")
        .map(|t| 1.0 - (b - t.b) / 0.7)
        .filter(|k| (0.0..=1.0).contains(k))
        .fold(0.0, f64::max);
    let wide = 1.0 + 0.10 * shake;
    if out < 1.0 {
        let on = blinks(b) * (1.0 - seg(out, 0.0, 0.4));
        let looms = 1.0 - ei(seg(out, 0.1, 0.7));
        fog(fx, s, at, (wide, out), (b, seed_of(q)), (looms, [on, on]), shake);
    }
    for (i, t) in it.all("rammed").enumerate() {
        let Some(&foe) = t.who.first() else { continue };
        let (from, to) = (s.at(t.sq[0]), s.at(t.sq[1]));
        let (way, age) = (angle(from, to), (b - t.b) * s.beat);
        let seed = u64::from(it.id) * 9 + i as u64;
        // (its star before the whole cloud, where one sees it)
        let at = up(polar(from, way, 40.0), 80.0);
        fx.blow(at, Some(way), YELLOW, 1.5, age, seed);
        fx.star(behind(at, -240.0), 90.0, YELLOW, age, seed);
        if let Some(u) = after(b, t.b, 0.8) {
            cloud(
                fx,
                up(polar(from, way, 90.0), 46.0),
                80.0,
                7,
                MIST,
                u,
                it.id * 5 + i as u32,
            );
        }
        if (t.b..t.b + 0.5).contains(&b) && s.there(foe) {
            fx.streaks(s.mid(foe), way, 130.0, 34.0, WHITE, 0.9);
        }
        fx.dust(to, 60.0, seg(b, t.b + 0.5, t.b + 1.1), seed);
        if s.there(foe) {
            let k = seg(b, t.b + 0.5, t.b + 0.7) * (1.0 - seg(b, t.b + 2.2, t.b + 2.5));
            dizzy(fx, s.top(foe), 0.6 * b, k, GOLD);
        }
    }
}

// ---- BIGGER BOAT

/// Where its bow is when it has told its place as `n`: over the foremost row it covers, in the middle of its three columns.
fn bow(s: &Scene, n: f64) -> (f64, f64) {
    let (col, deep) = ((n / 100.0).floor(), n.rem_euclid(100.0));
    let (x, y) = s.geo.tc(col, 0.0);
    (x, y - 50.0 + 100.0 * deep)
}

/// The back edge of the stage.
fn back(s: &Scene) -> f64 {
    s.geo.tc(0.0, 0.0).1 - 50.0
}

/// How big it is as long as it waits in the fog at the back of the stage, and how far in front of the edge that is: were it
/// bigger or farther back, the move's name would hide its lights.
const FAR: f64 = 0.30;
const WAITS: f64 = 34.0;

/// The ship with its bow over floor point `at`, of this size and so clear of the fog, and the water along it.
fn sails(fx: &mut Fx, s: &Scene, at: (f64, f64), (size, clear): (f64, f64), on: [f64; 2], b: f64, shake: f64) {
    let seen = Seen {
        size,
        clear,
        on,
        long: (at.1 - back(s)).max(0.0) / size.max(0.1) + 130.0,
        roll: 0.012 * wave(0.25 * b) + 0.02 * shake * wave(5.0 * b),
    };
    ship(fx, up(at, 5.0 * wave(0.25 * b + 0.2)), seen);
    surf(fx, up(at, 0.0), size * seg(clear, 0.0, 0.5), b);
}

/// The dark water under it, on every square nobody can stand on.
fn water(fx: &mut Fx, s: &Scene, at: (f64, f64), k: f64) {
    let (col, row) = s.geo.square_at((at.0, at.1 - 50.0));
    for r in 0..=row {
        for c in col - 1..=col + 1 {
            if s.geo.on(c, r) {
                fx.square(Sq::new(c as i8, r as i8), [24.0, 90.0, 150.0], 0.8 * k);
            }
        }
    }
}

/// How much its rope hangs down when nobody pulls.
const SLACK: f64 = 80.0;

/// The rope from the tugboat to `to`, on its bow or in the fog; `knot` (0 to 1) of the knot at its end can be seen.
fn tow_rope(fx: &mut Fx, s: &Scene, who: usize, (to, knot): (P3, f64), sag: f64) {
    if !s.there(who) {
        return;
    }
    strands(fx, stern(s, who), to, (sag, 0.6 * sag), (5.2, 13.0));
    if knot > 0.05 {
        let mut t = Tool::sized(Place::facing(behind(to, -8.0), 0.5), knot);
        t.rod((-6.0, 0.0), (6.0, 0.0), 7.6, ORANGE)
            .rod((0.0, -6.0), (0.0, 6.0), 4.0, CREAM);
        fx.tool(t);
    }
}

/// Where its rope is made fast on the ship with its bow over `at`.
fn ring(at: (f64, f64), size: f64) -> P3 {
    (at.0, at.1 + 2.0, (BOW - 3.0) * size * std::f64::consts::SQRT_2)
}

/// A low bank of fog along the back of the stage round `x`, open in the middle by `torn` either way; `k` of it has come, and it
/// has thinned out by `thin`. (No higher: the move's name stands behind it.)
fn fog_behind(fx: &mut Fx, s: &Scene, x: f64, torn: f64, (k, thin): (f64, f64), b: f64, seed: u32) {
    if k < 0.05 {
        return;
    }
    for i in 0..10u32 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let far = 30.0 + 56.0 * f64::from(i / 2) + torn;
        let at = (x + side * far, back(s) + WAITS + 18.0, 14.0 * k);
        lump_of_fog(fx, at, 54.0 * k, thin, (b, seed * 32 + i), mix(MIST, WHITE, 0.2));
    }
}

fn ship_comes(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(told) = p.told("ship") else { return };
    let to = bow(s, told.n);
    let (edge, age) = (back(s), b * s.beat);
    const COMES: f64 = -0.45;
    // a bank of fog at the back of the stage
    let k = eo(seg(b, -3.9, -3.0));
    let torn = 150.0 * eo(seg(b, COMES, 0.2));
    fog_behind(fx, s, to.0, torn, (k, seg(b, 0.0, 1.0)), b, p.sn);
    // the rope goes into it, and one can't see yet what it is tied to; at every beat it is pulled tight
    let hidden = (to.0, edge + WAITS + 4.0, 12.0);
    let slack = |b: f64| {
        let u = (b + 4.0).rem_euclid(1.0);
        4.0 + 44.0 * (1.0 - seg(u, 0.0, 0.07) * (1.0 - eo(seg(u, 0.07, 1.0))))
    };
    if b < COMES {
        // something dark comes nearer in it, and its two lights go on
        let one = |at: f64| spring(seg(b, at, at + 0.25));
        let size = lerp(0.18, FAR, seg(b, -3.4, COMES)) * k;
        let on = [one(-2.5), one(-2.0)];
        sails(fx, s, (to.0, edge + WAITS), (size, 0.0), on, b, seg(b, -1.0, COMES));
        // (thicker where the rope goes in)
        for (i, x) in [-24.0, 22.0].into_iter().enumerate() {
            let at = (to.0 + x, edge + WAITS + 40.0, 14.0 * k);
            lump_of_fog(
                fx,
                at,
                44.0 * k,
                0.0,
                (b, p.sn * 32 + 20 + i as u32),
                mix(MIST, WHITE, 0.2),
            );
        }
        tow_rope(fx, s, p.who, (hidden, 0.0), slack(b));
        return;
    }
    if b < 1.0 {
        // it crunches in, and then slides back a little
        let rests = to.1.min(edge + 300.0);
        let u = ei(seg(b, COMES, 0.0));
        let y = if b < 0.0 {
            lerp(edge + WAITS, to.1, u)
        } else {
            lerp(to.1, rests, spring(seg(b, 0.25, 1.0)))
        };
        let (at, size) = ((to.0, y), lerp(FAR, 1.0, u));
        water(fx, s, at, seg(b, COMES, 0.0));
        let clear = seg(b, COMES, -0.2);
        sails(fx, s, at, (size, clear), [1.0; 2], b, 1.0 - seg(b, 0.0, 0.7));
        let out = seg(b, COMES, COMES + 0.2);
        let end = between(hidden, ring(at, size), out);
        let sag = lerp(slack(COMES), 4.0, out) + SLACK * seg(b, 0.1, 0.9);
        tow_rope(fx, s, p.who, (end, out), sag);
    }
    for i in 1..=3 {
        // (it pulls on every beat)
        let since = (b + f64::from(i)) * s.beat;
        if s.there(p.who) {
            fx.splash(
                up(s.foot(p.who), 14.0),
                since,
                0.6,
                9,
                270.0,
                FOAM,
                u64::from(p.sn * 7) + i as u64,
            );
        }
    }
    if b >= 0.0 {
        fx.shock((to.0, to.1), 300.0, seg(age, 0.0, 0.55), FOAM);
        fx.splash(up((to.0, to.1 - 20.0), 20.0), age, 1.0, 18, 460.0, FOAM, p.sn.into());
        fx.chips(
            up((to.0, edge), 20.0),
            None,
            age,
            1.0,
            12,
            420.0,
            WOOD,
            u64::from(p.sn) + 3,
        );
        for (i, x) in [-120.0, -60.0, 0.0, 60.0, 120.0].into_iter().enumerate() {
            fx.dust((to.0 + x, to.1 - 0.5 * f64::abs(x)), 90.0, seg(b, 0.0, 1.0), i as u64);
        }
    }
    for (i, &v) in told.who.iter().enumerate() {
        let hit = s.foot_at(v, p.one - 0.02);
        fx.blow(
            up((hit.0, hit.1 + 30.0), 76.0),
            None,
            YELLOW,
            1.5,
            age,
            u64::from(p.sn) * 3 + i as u64,
        );
        if (0.0..0.7).contains(&b) && s.there(v) {
            let now = s.foot(v);
            fx.streaks(s.mid(v), angle(hit, now), 120.0, 34.0, WHITE, 0.9);
        }
    }
}

fn ship_stays(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if b < 1.0 {
        return;
    }
    let mut at = bow(s, it.came.n);
    for t in it.all("sails") {
        at = along(at, bow(s, t.n), seg(b, t.b - 0.5, t.b));
    }
    let shake = it
        .all("rams")
        .map(|t| 1.0 - (b - t.b) / 0.7)
        .filter(|k| (0.0..=1.0).contains(k))
        .fold(0.0, f64::max);
    // (at the end it goes back into the fog it came from)
    let out = b - it.goes;
    let u = ei(seg(out, 0.1, 1.5));
    at.1 = lerp(at.1, back(s) + WAITS, u);
    let size = lerp(1.0, FAR, u) * (1.0 - seg(out, 1.6, 2.0));
    water(fx, s, at, 1.0 - u);
    sails(fx, s, at, (size, 1.0 - seg(out, 1.0, 1.5)), [1.0; 2], b, shake);
    if out < 0.0 {
        let pull = it
            .all("sails")
            .map(|t| seg(b, t.b - 0.8, t.b - 0.5) * (1.0 - seg(b, t.b, t.b + 0.5)))
            .fold(0.0, f64::max);
        tow_rope(fx, s, it.by, (ring(at, 1.0), 1.0), SLACK * (1.0 - pull) + 4.0);
        tugboat(fx, s, it.by, b, 1.0);
    } else {
        let torn = 150.0 * (1.0 - eo(seg(out, 1.0, 1.5)));
        let (k, thin) = (eo(seg(out, 0.1, 0.8)), seg(out, 1.4, 2.0));
        fog_behind(fx, s, at.0, torn, (k, thin), b, it.id);
        tugboat(fx, s, it.by, b, 1.0 - seg(out, 0.0, 0.4));
    }
    for (i, t) in it.all("rams").enumerate() {
        let from = s.at(t.sq[0]);
        let age = (b - t.b) * s.beat;
        fx.blow(
            up((from.0, from.1 + 10.0), 70.0),
            None,
            YELLOW,
            1.3,
            age,
            u64::from(it.id) * 3 + i as u64,
        );
        fx.splash(up(from, 20.0), age, 0.9, 12, 380.0, FOAM, u64::from(it.id) + i as u64);
    }
}
