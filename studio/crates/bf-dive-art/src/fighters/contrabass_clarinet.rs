//! Contrabass Clarinet, the tugboat: a little boat with a gold funnel that puffs, its striped rope with somebody on it, a fat
//! tire that bounces off everybody, a fog that creeps after you with two lights in it, and the ship the lights belong to.

use super::prelude::*;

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
    let long = dist((a.0, a.1), (z.0, z.1)).hypot(a.2 - z.2);
    let n = (long / 21.0).ceil().clamp(1.0, 40.0) as u32;
    let at = |i: u32| {
        let u = f64::from(i) / f64::from(n);
        let (x, y, h) = between(a, z, u);
        (x, y, (h - sag * bump(u)).max(7.0))
    };
    for i in 0..n {
        let col = if i % 2 == 0 { ORANGE } else { CREAM };
        fx.pipe(&[(at(i), 7.5), (at(i + 1), 7.5)], col, 0.0);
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
        fx.blow(
            (foot.0, foot.1 + 44.0, 46.0),
            None,
            [255.0, 214.0, 70.0],
            1.15,
            age,
            p.sn.into(),
        );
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
        fx.blow(
            behind(up(c, MID + 10.0), -90.0),
            None,
            [255.0, 214.0, 70.0],
            1.4,
            age,
            seed,
        );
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

/// The lumps of a comic cloud, each with its shade and its light, on what is under them down to the floor: their middles
/// and how big they are.
fn lumps_of(t: &mut Tool, lumps: impl Iterator<Item = (f64, f64, f64)> + Clone, col: V3) {
    let shade = mix(col, [58.0, 62.0, 112.0], 0.42);
    for (x, h, r) in lumps.clone() {
        // (no wider than the lump itself is down there)
        let w = if h < r { (r * r - h * h).sqrt() } else { 0.8 * r };
        t.slab(&[(x - w, 0.0), (x - w, h), (x + w, h), (x + w, 0.0)], col)
            .flat();
    }
    for (x, h, r) in lumps {
        t.dot((x, h), r, shade).flat();
        t.dot((x - 0.09 * r, h + 0.10 * r), 0.87 * r, col).flat();
        t.dot((x - 0.24 * r, h + 0.30 * r), 0.48 * r, mix(col, WHITE, 0.60))
            .flat();
    }
}

/// One row of a comic cloud: its lumps stand on the floor at `y`, from `x0` to `x1`, about `high` high; `k` of it is there.
fn bank(fx: &mut Fx, (x0, x1): (f64, f64), y: f64, high: f64, k: f64, (b, seed): (f64, u32), col: V3) {
    if k < 0.04 || x1 - x0 < 8.0 {
        return;
    }
    let mut t = Tool::new(Place::facing((0.0, y, 0.0), 0.0));
    // (so many lumps, and one more)
    let n = 4u32;
    let lumps: Vec<(f64, f64, f64)> = (0..=n)
        .map(|i| {
            let d = |j: u64| dice(seed, u64::from(i) * 7 + j);
            let x = lerp(x0, x1, f64::from(i) / f64::from(n)) + 5.0 * wave(0.25 * b + d(0)) + 16.0 * (d(4) - 0.5) * k;
            let r = (34.0 + 0.14 * high + 26.0 * d(1)) * k;
            let top =
                high * (0.62 + 0.62 * d(2)) * (1.0 - 0.35 * (2.0 * f64::from(i) / f64::from(n) - 1.0).powi(2)) * k;
            (x, r, (top - r).max(0.45 * r) + 3.0 * wave(0.5 * b + d(3)))
        })
        .collect();
    lumps_of(&mut t, lumps.iter().map(|&(x, r, h)| (x, h, r)), col);
    fx.tool(t);
}

/// The two lights of the ship, `h` high over floor point `at`: `on` says how much each of them glows.
fn lights(fx: &mut Fx, at: (f64, f64), h: f64, k: f64, on: [f64; 2]) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing((at.0, at.1, h), 0.0), k);
    for (x, on) in [(-30.0, on[0]), (30.0, on[1])] {
        t.dot((x, 0.0), 21.0, [44.0, 48.0, 66.0]);
        if on > 0.05 {
            t.dot((x, 0.0), 6.0 + 11.0 * on, [255.0, 224.0, 70.0]).hot();
        }
    }
    fx.tool(t);
    for (x, on) in [(-30.0, on[0]), (30.0, on[1])] {
        fx.glow(
            (at.0 + x * k, at.1 + 6.0, h),
            74.0 * on * k,
            [255.0, 216.0, 70.0],
            0.7 * on,
        );
    }
}

/// The whole cloud over three by three squares round floor point `at`; `k` of it is there, and it shakes by `shake`.
fn fog(fx: &mut Fx, s: &Scene, at: (f64, f64), k: f64, b: f64, on: [f64; 2], shake: f64, seed: u32) {
    if k < 0.05 {
        return;
    }
    let (x, y) = (at.0 + 9.0 * shake * wave(7.0 * b), at.1);
    let side = |r: f64| (x - r * k, x + r * k);
    bank(fx, side(104.0), y - 104.0 * k, 150.0, k, (b, seed), MURK);
    // one of its lumps is far too high, and there the lights are
    let foot = (x, y - 90.0 * k);
    let tall = (headroom(s, up(foot, 0.0)) * std::f64::consts::FRAC_1_SQRT_2 / 262.0).clamp(0.66, 1.0);
    let mut t = Tool::sized(Place::facing(up(foot, 0.0), 0.03 * wave(0.25 * b)), k);
    let lumps = [
        (-60.0, 84.0, 52.0),
        (62.0, 92.0, 50.0),
        (-40.0, 140.0, 50.0),
        (44.0, 146.0, 46.0),
        (0.0, 194.0, 66.0),
    ];
    let lumps = lumps.map(|(x, h, r)| (x + 3.0 * wave(0.25 * b + 0.01 * h), tall * h, r));
    lumps_of(&mut t, lumps.into_iter(), MURK);
    fx.tool(t);
    lights(fx, (x, y - 80.0 * k), 192.0 * tall * k, k, on);
    bank(
        fx,
        side(118.0),
        y - 78.0 * k,
        104.0,
        k,
        (b, seed + 1),
        mix(MURK, MIST, 0.5),
    );
    bank(fx, side(128.0), y + 8.0 * k, 104.0, k, (b, seed + 2), MIST);
    bank(
        fx,
        side(122.0),
        y + 100.0 * k,
        66.0,
        k,
        (b, seed + 3),
        mix(MIST, WHITE, 0.30),
    );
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
        scale: 1.0 - 0.5 * ei(seg(b, CLOSED - 0.35, CLOSED)),
        ..Body::SAME
    }
}

fn fog_comes(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(&q) = p.told("fog").and_then(|t| t.sq.first()) else {
        return;
    };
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
    fog(fx, s, at, u, b, [one(-1.3), one(-0.95)], shake, seed_of(q));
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
        fog(fx, s, at, wide * (1.0 - ei(out)), b, [on, on], shake, seed_of(q));
    }
    for (i, t) in it.all("rammed").enumerate() {
        let Some(&foe) = t.who.first() else { continue };
        let (from, to) = (s.at(t.sq[0]), s.at(t.sq[1]));
        let (way, age) = (angle(from, to), (b - t.b) * s.beat);
        let seed = u64::from(it.id) * 9 + i as u64;
        // (before the whole cloud, where one sees it)
        fx.blow(
            behind(up(polar(from, way, 40.0), 80.0), -240.0),
            Some(way),
            [255.0, 214.0, 70.0],
            1.7,
            age,
            seed,
        );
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

const BLACK: V3 = [38.0, 40.0, 54.0];
const DECK: V3 = [186.0, 128.0, 78.0];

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

/// How high its bow is over the boards, half its width, and how far its sides run back from the bow.
const BOW: f64 = 126.0;
const BEAM: f64 = 150.0;
const RAKE: f64 = 74.0;

/// The ship seen from before its bow, which is over floor point `at`; `b` for the waves.
fn ship(fx: &mut Fx, s: &Scene, at: (f64, f64), b: f64, shake: f64) {
    let roll = 0.012 * wave(0.25 * b) + 0.02 * shake * wave(5.0 * b);
    let lift = 5.0 * wave(0.25 * b + 0.2);
    let mut t = Tool::new(Place::facing((at.0, at.1, lift), roll));
    // (a point `d` further back is as much higher on this page)
    let q = |x: f64, d: f64, h: f64| (x, h + d);
    let end = (at.1 - back(s)).max(0.0) + 130.0;
    // the deck, and on it the funnel and the bridge with its windows
    t.slab(
        &[
            q(0.0, 0.0, BOW),
            q(-BEAM, RAKE, BOW),
            q(-BEAM, end, BOW),
            q(BEAM, end, BOW),
            q(BEAM, RAKE, BOW),
        ],
        DECK,
    );
    let (d, fd) = (58.0, 100.0);
    t.slab(
        &[
            q(-40.0, fd, BOW),
            q(-44.0, fd, BOW + 170.0),
            q(44.0, fd, BOW + 170.0),
            q(40.0, fd, BOW),
        ],
        BOTTOM,
    )
    .slab(
        &[
            q(-43.0, fd, BOW + 140.0),
            q(-44.0, fd, BOW + 170.0),
            q(44.0, fd, BOW + 170.0),
            q(43.0, fd, BOW + 140.0),
        ],
        BLACK,
    )
    .slab(
        &[
            q(-100.0, d, BOW),
            q(-100.0, d, BOW + 70.0),
            q(100.0, d, BOW + 70.0),
            q(100.0, d, BOW),
        ],
        [244.0, 244.0, 248.0],
    )
    .slab(
        &[
            q(-116.0, d, BOW + 68.0),
            q(-108.0, d, BOW + 84.0),
            q(108.0, d, BOW + 84.0),
            q(116.0, d, BOW + 68.0),
        ],
        BOTTOM,
    );
    for x in [-69.0, -23.0, 23.0, 69.0] {
        let (l, r) = (x - 16.0, x + 16.0);
        t.slab(
            &[
                q(l, d, BOW + 26.0),
                q(l, d, BOW + 56.0),
                q(r, d, BOW + 56.0),
                q(r, d, BOW + 26.0),
            ],
            [90.0, 190.0, 230.0],
        );
    }
    // the two sides of its bow, red below
    for (side, dark) in [(-1.0, 0.0), (1.0, 0.16)] {
        let col = mix(BLACK, WHITE, dark);
        let low = |h: f64| {
            (
                q(0.0, 20.0 * (1.0 - h / BOW), h),
                q(side * lerp(132.0, BEAM, h / BOW), lerp(RAKE + 16.0, RAKE, h / BOW), h),
            )
        };
        let ((a0, z0), (a1, z1), (a2, z2)) = (low(0.0), low(40.0), low(BOW));
        t.slab(&[a0, a2, z2, z0], col)
            .slab(&[a0, a1, z1, z0], mix(BOTTOM, WHITE, dark))
            .taper(&[a1, z1], 4.0, 3.4, WHITE)
            .taper(&[a2, z2], 7.0, 6.0, WHITE);
        // a gold anchor on each
        let a = |x: f64, y: f64| q(side * (78.0 + x), RAKE * (78.0 + x) / BEAM + 6.0, 82.0 + y);
        t.rod(a(0.0, 24.0), a(0.0, -22.0), 5.4, GOLD)
            .rod(a(-13.0, 14.0), a(13.0, 14.0), 4.6, GOLD)
            .taper(
                &[
                    a(-23.0, -4.0),
                    a(-15.0, -20.0),
                    a(0.0, -26.0),
                    a(15.0, -20.0),
                    a(23.0, -4.0),
                ],
                5.4,
                5.4,
                GOLD,
            )
            .dot(a(0.0, 28.0), 8.0, GOLD);
        // and one of the two lights
        let lamp = q(40.0 * side, 22.0, BOW + 8.0);
        t.dot(lamp, 19.0, BLACK).dot(lamp, 14.0, [255.0, 224.0, 70.0]);
    }
    t.rod(q(0.0, 19.0, 6.0), q(0.0, 0.0, BOW), 4.4, [112.0, 114.0, 138.0]);
    fx.tool(t);
    for x in [-40.0, 40.0] {
        fx.glow(
            (at.0 + x, at.1 + 4.0, BOW + 40.0 + lift),
            60.0,
            [255.0, 216.0, 70.0],
            0.6,
        );
    }
    // foam along its waterline
    for i in 0..9u32 {
        let x = 34.0 * (f64::from(i) - 4.0);
        let y = at.1 - 16.0 - 0.54 * x.abs();
        let r = 21.0 + 5.0 * wave(0.5 * b + 0.23 * f64::from(i));
        let mut t = Tool::new(Place::facing((at.0 + x, y + 14.0, 6.0), 0.0));
        t.dot((0.0, 0.0), r, FOAM)
            .dot((5.0, -5.0), 0.6 * r, [176.0, 224.0, 246.0]);
        fx.tool(t);
    }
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

/// The rope from the tugboat up to its bow.
fn tow_rope(fx: &mut Fx, s: &Scene, who: usize, to: P3, sag: f64) {
    if s.there(who) {
        rope(fx, stern(s, who), to, sag);
    }
}

/// A bank of fog at the back of the stage round `x`, open in the middle by `torn` either way; `k` of it is there.
fn fog_behind(fx: &mut Fx, s: &Scene, x: f64, torn: f64, k: f64, b: f64, seed: u32) {
    let edge = back(s);
    for (side, i) in [(-1.0, 0), (1.0, 1)] {
        let x = |a: f64, z: f64| {
            let (a, z) = (x + side * (a + torn), x + side * (z + torn));
            (a.min(z), a.max(z))
        };
        bank(fx, x(10.0, 210.0), edge - 40.0, 170.0, k, (b, seed + i), MIST);
        bank(
            fx,
            x(0.0, 240.0),
            edge - 6.0,
            96.0,
            k,
            (b, seed + 5 + i),
            mix(MIST, WHITE, 0.45),
        );
    }
}

fn ship_comes(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(told) = p.told("ship") else { return };
    let to = bow(s, told.n);
    let (edge, age) = (back(s), b * s.beat);
    // a bank of fog at the back of the stage, with two lights going on in it
    let k = eo(seg(b, -3.9, -3.0)) * (1.0 - ei(seg(b, 0.1, 1.0)));
    let torn = 170.0 * eo(seg(b, -0.15, 0.4));
    if k > 0.0 {
        let one = |at: f64| spring(seg(b, at, at + 0.25)) * (1.0 - seg(b, -0.3, -0.1));
        lights(
            fx,
            (to.0, edge + 6.0),
            54.0,
            k * (1.0 - seg(b, -0.35, -0.2)),
            [one(-2.5), one(-2.0)],
        );
        fog_behind(fx, s, to.0, torn, k, b, p.sn);
    }
    const COMES: f64 = -0.45;
    if b < COMES {
        let shivers = 5.0 * wave(5.0 * b);
        tow_rope(fx, s, p.who, (to.0, edge - 20.0, 84.0 + shivers), 4.0);
        return;
    }
    if b < 1.0 {
        // it crunches in, and then slides back a little
        let rests = to.1.min(edge + 300.0);
        let y = if b < 0.0 {
            lerp(edge - 160.0, to.1, ei(seg(b, COMES, 0.0)))
        } else {
            lerp(to.1, rests, spring(seg(b, 0.25, 1.0)))
        };
        let at = (to.0, y);
        water(fx, s, at, seg(b, COMES, 0.0));
        ship(fx, s, at, b, 1.0 - seg(b, 0.0, 0.7));
        tow_rope(fx, s, p.who, (at.0, at.1, BOW - 6.0), 4.0 + SLACK * seg(b, 0.1, 0.9));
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
            [255.0, 214.0, 70.0],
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
    let out = b - it.goes;
    at.1 = lerp(at.1, back(s) - 330.0, ei(seg(out, 0.1, 1.9)));
    water(fx, s, at, 1.0);
    ship(fx, s, at, b, shake);
    if out < 0.0 {
        let pull = it
            .all("sails")
            .map(|t| seg(b, t.b - 0.8, t.b - 0.5) * (1.0 - seg(b, t.b, t.b + 0.5)))
            .fold(0.0, f64::max);
        tow_rope(fx, s, it.by, (at.0, at.1, BOW - 6.0), SLACK * (1.0 - pull) + 4.0);
        tugboat(fx, s, it.by, b, 1.0);
    } else {
        // the fog takes it back
        let k = hop(out, 0.2, 2.0);
        let torn = 170.0 * (1.0 - seg(out, 1.0, 1.4));
        fog_behind(fx, s, at.0, torn, k, b, it.id);
        tugboat(fx, s, it.by, b, 1.0 - seg(out, 0.0, 0.4));
    }
    for (i, t) in it.all("rams").enumerate() {
        let from = s.at(t.sq[0]);
        let age = (b - t.b) * s.beat;
        fx.blow(
            up((from.0, from.1 + 10.0), 70.0),
            None,
            [255.0, 214.0, 70.0],
            1.3,
            age,
            u64::from(it.id) * 3 + i as u64,
        );
        fx.splash(up(from, 20.0), age, 0.9, 12, 380.0, FOAM, u64::from(it.id) + i as u64);
    }
}
