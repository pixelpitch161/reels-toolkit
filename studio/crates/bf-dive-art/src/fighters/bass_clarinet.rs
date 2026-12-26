//! Bass Clarinet, the prima ballerina: her pink tutu and her long leg on the tiny point, two red shoes that dance off with
//! somebody, a wooden nutcracker that hangs on by its teeth, and a tutu that grows into a Christmas tree.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => on_point(fx, s, p, b),
        Slot::Lv2 => shoes_fly(fx, s, p, b),
        Slot::Lv3 => soldier_comes(fx, s, p, b),
        Slot::Low => hang_in_there(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "shoes" => shoes_dance(fx, s, it, b),
        "bite" => soldier_hangs(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => danced(s, p, b, who),
        Slot::Low => hung(s, p, b, who),
        _ if who == p.who => pirouette(b),
        Slot::Lv2 if Some(who) == p.foe() => bonked(p, b),
        _ => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "shoes" => in_red_shoes(s, it, b, who),
        "bite" => bitten(it, b, who),
        _ => Body::SAME,
    }
}

/// What she wears.
const PINK: V3 = [255.0, 104.0, 176.0];
const ROSE: V3 = [255.0, 184.0, 218.0];
const TIGHTS: V3 = [255.0, 240.0, 244.0];
/// The colour of the shoes that don't stop.
const SATIN: V3 = [232.0, 22.0, 44.0];

/// How long her legs are when she stands on the tips of her toes.
const LEGS: f64 = 76.0;

/// How far her tutu is open and her legs are out: from just before her turn until it is over.
fn dressed(b: f64) -> f64 {
    spring(seg(b, -3.9, -3.4)) * (1.0 - ei(seg(b, 1.5, 1.9)))
}

/// Her tutu round the ball with its middle at `at`: two layers of ruffles, `k` of its size, turned by `turn` (whole turns).
fn tutu(fx: &mut Fx, at: P3, k: f64, turn: f64, (deep, light): (V3, V3)) {
    if k < 0.05 {
        return;
    }
    /// How many ruffles go round.
    const N: u32 = 12;
    /// How flat it is.
    const FLAT: f64 = 0.42;
    for near in [false, true] {
        // (the half behind the ball, and the half before it)
        let page = behind((at.0, at.1, at.2 - 19.0), if near { -46.0 } else { 46.0 });
        let mut t = Tool::new(Place::facing(page, 0.0));
        for (r, dark, light, off, up) in [
            (84.0, deep, mix(deep, light, 0.45), 0.0, 0.0),
            (66.0, light, WHITE, 0.5, 7.0),
        ] {
            for i in 0..N {
                let a = dmath::TAU * (turn + (f64::from(i) + off) / f64::from(N));
                if (dmath::sin(a) < 0.0) != near {
                    continue;
                }
                let half = 0.56 * dmath::TAU / f64::from(N);
                let spot = |a: f64, r: f64| {
                    let (x, y) = polar((0.0, 0.0), a, r * k);
                    (x, FLAT * y + up)
                };
                t.slab(
                    &[
                        spot(a - half, 26.0),
                        spot(a - half, 0.90 * r),
                        spot(a - 0.5 * half, r),
                        spot(a + 0.5 * half, r),
                        spot(a + half, 0.90 * r),
                        spot(a + half, 26.0),
                    ],
                    if i % 2 == 0 { dark } else { light },
                );
            }
        }
        fx.tool(t);
    }
}

/// A long leg from `hip` over `knee` to the tip of its shoe at `toe`, pointed as a ballerina's is.
fn leg(fx: &mut Fx, [hip, knee, toe]: [P3; 3], shoe: V3) {
    let ankle = between(knee, toe, 0.30);
    fx.pipe(&[(hip, 11.0), (knee, 10.0), (ankle, 7.5)], TIGHTS, 0.0);
    fx.pipe(
        &[(ankle, 9.0), (between(knee, toe, 0.65), 10.5), (toe, 5.0)],
        shoe,
        0.25,
    );
}

/// A straight one.
fn straight_leg(fx: &mut Fx, hip: P3, toe: P3, shoe: V3) {
    leg(fx, [hip, between(hip, toe, 0.45), toe], shoe);
}

/// Where her left (-1) or her right (1) leg comes out of the ball with its middle at `at`.
fn hip(at: P3, side: f64) -> P3 {
    (at.0 + 13.0 * side, at.1, at.2 - 28.0)
}

/// The leg on that side drawn up, with its toe at the other one's knee.
fn drawn_up(fx: &mut Fx, at: P3, side: f64, shoe: V3) {
    let knee = (at.0 + 56.0 * side, at.1 + 4.0, at.2 - 62.0);
    let toe = (at.0 + 3.0 * side, at.1 + 8.0, at.2 - 92.0);
    leg(fx, [hip(at, side), knee, toe], shoe);
}

/// The leg on that side as she trips along on the tips of her toes, or stands.
fn trips_along(fx: &mut Fx, s: &Scene, who: usize, b: f64, side: f64, shoe: V3) {
    let (at, now, was) = (s.mid(who), s.foot(who), s.foot_at(who, s.t - 0.08));
    let runs = (dist(now, was) / 10.0).min(1.0);
    let u = 2.0 * b + 0.25 * side;
    let (x, y) = polar((0.0, 0.0), angle(was, now), 22.0 * runs * wave(u + 0.25));
    let toe = (now.0 + 13.0 * side + x, now.1 + 4.0 + y, 24.0 * runs * wave(u).max(0.0));
    straight_leg(fx, hip(at, side), toe, shoe);
}

/// She is up on her toes all the time, and on the big beat she turns once, as if she had nothing to do with it.
fn pirouette(b: f64) -> Body {
    Body {
        turn: 360.0 * eo(seg(b, -0.35, 0.8)),
        ..Body::up(LEGS * dressed(b) + 22.0 * there(b, -0.5, 0.9, 0.3))
    }
}

/// Her tutu and her legs while something else goes for them.
fn poses(fx: &mut Fx, s: &Scene, p: &Played, b: f64, shoes: [V3; 2]) {
    let k = dressed(b);
    if !s.there(p.who) || k < 0.05 {
        return;
    }
    let at = s.mid(p.who);
    tutu(fx, at, k, eo(seg(b, -0.35, 0.8)), (PINK, ROSE));
    if (-0.4..0.85).contains(&b) {
        straight_leg(fx, hip(at, 0.0), (at.0, at.1 + 4.0, 0.0), shoes[0]);
        drawn_up(fx, at, if b < 0.2 { 1.0 } else { -1.0 }, shoes[1]);
    } else {
        for (side, shoe) in [(-1.0, shoes[0]), (1.0, shoes[1])] {
            trips_along(fx, s, p.who, b, side, shoe);
        }
    }
}

// ---- On point

/// How high the toe holds her over the boards while she whirls.
const TOE: f64 = 112.0;
/// When she leaves the boards, when she steps off the point, and when she is down.
const LEAPS: f64 = -1.0;
const STEPS: f64 = 0.7;
const DOWN: f64 = 1.0;

/// Her way from her square to the point and down again.
struct Leap {
    up: Throw,
    down: Throw,
    point: (f64, f64),
}

impl Leap {
    fn of(s: &Scene, p: &Played) -> Option<Leap> {
        let &[a, b] = p.told("point")?.sq.as_slice() else {
            return None;
        };
        let point = along(s.at(a), s.at(b), 0.5);
        let from = s.at(p.at);
        let down = p.told("down").and_then(|t| t.sq.first()).map_or(from, |&q| s.at(q));
        Some(Leap {
            up: Throw::new(up(from, LEGS), up(point, TOE), 190.0).in_view(s, 2.0 * MID + 10.0),
            down: Throw::new(up(point, TOE), up(down, LEGS), 16.0),
            point,
        })
    }

    /// Where the foot of her ball is, `b` beats after the big one.
    fn at(&self, b: f64) -> P3 {
        if b < STEPS {
            let lands = 20.0 * hop(b, 0.0, 0.25);
            // (up in no time, she hangs in the air, and comes down like a dart)
            let u = seg(b, LEAPS, 0.0);
            let (x, y, h) = self.up.at(lerp(eo(u), u, u));
            (x, y, h - lands)
        } else {
            self.down.at(seg(b, STEPS, DOWN))
        }
    }
}

/// Which way her leg points: at the first one she kicks on the big beat, and once round in a beat.
fn leg_way(s: &Scene, p: &Played, point: (f64, f64), b: f64) -> f64 {
    let first = p.told("point").and_then(|t| t.who.first().copied());
    let square = first.and_then(|v| p.all("kick").find(|t| t.who.first() == Some(&v)));
    let at = square
        .and_then(|t| t.sq.first())
        .map_or((point.0 + 50.0, point.1), |&q| s.at(q));
    angle(point, at) + dmath::TAU * b
}

fn danced(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        let crouch = hop(b, LEAPS - 0.2, LEAPS + 0.12);
        let press = Body {
            squash: (1.0 + 0.2 * crouch, 1.0 - 0.28 * crouch),
            ..Body::SAME
        };
        if !(LEAPS..DOWN).contains(&b) {
            return press.and(Body::up(LEGS * dressed(b) - 30.0 * crouch));
        }
        let Some(leap) = Leap::of(s, p) else { return Body::SAME };
        let (now, bare) = (leap.at(b), s.mid(who));
        return press.and(Body {
            by: (now.0 - bare.0, now.1 - bare.1, now.2 + MID - bare.2),
            turn: 360.0 * if b < 0.0 { eo(seg(b, LEAPS, 0.0)) } else { b },
            ring: if b < STEPS { 0.0 } else { 1.0 },
            ..Body::SAME
        });
    }
    // whoever is kicked whirls round, whether it likes ballet or not
    let Some(kick) = p.all("kick").find(|t| t.who.first() == Some(&who)) else {
        return Body::SAME;
    };
    let (u, k) = (seg(b, kick.b, kick.b + 1.5), hop(b, kick.b, kick.b + 0.6));
    let way = Leap::of(s, p).map_or(0.0, |l| angle(l.point, s.foot(who)));
    let (x, y) = polar((0.0, 0.0), way, 46.0 * k);
    Body {
        by: (x, y, 44.0 * k),
        turn: 1080.0 * eo(u),
        roll: 30.0 * dmath::cos(way) * k + 8.0 * wave(3.0 * u) * bump(u),
        ..Body::SAME
    }
}

fn on_point(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(leap) = Leap::of(s, p) else { return };
    let age = b * s.beat;
    let point = leap.point;
    // the four squares round the point: faint while she flies, and all pink as the toe lands
    let k = if b < 0.0 {
        0.5 * seg(b, LEAPS, -0.3)
    } else {
        1.0 - seg(b, 0.5, 1.3)
    };
    if k > 0.0 {
        for (x, y) in [(-50.0, -50.0), (50.0, -50.0), (50.0, 50.0), (-50.0, 50.0)] {
            let c = (point.0 + x, point.1 + y);
            let (col, row) = s.geo.square_at(c);
            if s.geo.on(col, row) {
                fx.square(Sq::new(col as i8, row as i8), PINK, k);
                let edge = |k: f64| [(-k, -k), (k, -k), (k, k), (-k, k)].map(|(x, y)| (c.0 + x, c.1 + y));
                if b >= 0.0 {
                    fx.light().poly(&edge(45.0), PINK, 0.75 * k);
                }
                let e = edge(43.0);
                for i in 0..4 {
                    fx.light().line(e[i], e[(i + 1) % 4], 6.0, ROSE, k);
                }
            }
        }
    }
    if b >= 0.0 {
        fx.blow(up(point, 8.0), None, PINK, 0.85, age, u64::from(p.sn) * 11);
        fx.shock(point, 170.0, seg(age, 0.0, 0.4), ROSE);
        fx.sparks(up(point, 10.0), ROSE, 16, age, u64::from(p.sn));
    }
    for (i, kick) in p.all("kick").enumerate() {
        let Some(&foe) = kick.who.first() else { continue };
        let ((x, y, h), way) = s.side(foe, point);
        let since = (b - kick.b) * s.beat;
        let seed = u64::from(p.sn) * 5 + i as u64;
        // (its star before the ball that is kicked, where one sees it)
        let at = (x, y, h + 14.0);
        fx.blow(at, Some(way), ROSE, 1.2, since, seed);
        fx.star(behind(at, -110.0), 74.0, ROSE, since, seed);
    }
    let k = dressed(b);
    if !s.there(p.who) || k < 0.05 {
        return;
    }
    let at = s.mid(p.who);
    if !(LEAPS..DOWN).contains(&b) {
        tutu(fx, at, k, 0.0, (PINK, ROSE));
        for side in [-1.0, 1.0] {
            trips_along(fx, s, p.who, b, side, PINK);
        }
        return;
    }
    // stars of pink behind her as she leaps
    for i in 0..6u32 {
        let from = LEAPS + 0.14 * f64::from(i);
        if let Some(u) = after(b, from, 0.55) {
            let (x, y, h) = leap.at(from);
            let r = 22.0 * (1.0 - u) + 3.0;
            little_star(
                fx,
                behind((x, y, h + 10.0 - 40.0 * u), 80.0),
                r,
                2.0 * u + f64::from(i),
                ROSE,
            );
        }
    }
    let turn = if b < 0.0 { 0.6 * eo(seg(b, LEAPS, 0.0)) } else { b };
    tutu(fx, at, k * (1.0 + 0.12 * there(b, -0.1, 0.8, 0.15)), turn, (PINK, ROSE));
    // the toe she stands on points down all the way
    let foot = leap.at(b);
    let long = lerp(LEGS, TOE, eo(seg(b, LEAPS, LEAPS + 0.25))) - (TOE - LEGS) * seg(b, STEPS, DOWN);
    straight_leg(fx, hip(at, 0.0), (foot.0, foot.1 + 4.0, (foot.2 - long).max(0.0)), PINK);
    // and the other one is drawn up until it goes round and round
    let out = eo(seg(b, -0.3, -0.04)) * (1.0 - ei(seg(b, 0.8, DOWN)));
    if out < 0.05 {
        drawn_up(fx, at, 1.0, PINK);
        return;
    }
    let way = leg_way(s, p, point, b);
    let tip = |a: f64, r: f64, h: f64| up(polar((at.0, at.1), a, r), h);
    let (r, low) = (30.0 + 92.0 * out, lerp(at.2 - 60.0, 62.0, out));
    fx.blade(
        (at.0, at.1, low + 6.0),
        0.86 * r,
        way - 2.6 * out,
        way,
        50.0,
        ROSE,
        0.9 * out,
    );
    straight_leg(fx, tip(way, 14.0, at.2 - 26.0), tip(way, r, low), PINK);
}

// ---- RED SHOES

/// A red ballet shoe with its middle at `at`, `size` of its size (at 1 it is about 60 long), its toe to the right or, for a
/// `dir` below 0, to the left, turned by `roll`; its ribbons flutter by `flap` (none: they are tied elsewhere).
fn shoe(fx: &mut Fx, at: P3, size: f64, dir: f64, roll: f64, flap: Option<f64>) {
    if size < 0.05 {
        return;
    }
    let m = |x: f64| if dir < 0.0 { -x } else { x };
    let mut t = Tool::sized(Place::facing(at, roll), size);
    if let Some(flap) = flap {
        for (up, late) in [(0.75, 0.0), (0.05, 0.3)] {
            let pts: Vec<(f64, f64)> = (0..=7)
                .map(|i| {
                    let u = f64::from(i) / 7.0;
                    (
                        m(-20.0 - 52.0 * u),
                        10.0 + 30.0 * up * u + 11.0 * u * wave(1.2 * u - flap + late),
                    )
                })
                .collect();
            t.taper(&pts, 3.2, 4.4, mix(SATIN, WHITE, 0.16));
        }
    }
    t.slab(
        &[
            (m(-29.0), 19.0),
            (m(-33.0), 5.0),
            (m(-30.0), -10.0),
            (m(-19.0), -10.0),
            (m(-15.0), -3.0),
            (m(-4.0), -4.0),
            (m(7.0), -10.0),
            (m(35.0), -10.0),
            (m(37.0), -3.0),
            (m(29.0), 6.0),
            (m(13.0), 10.0),
            (m(5.0), 9.0),
            (m(-10.0), 11.0),
        ],
        SATIN,
    )
    .slab(
        &[
            (m(-29.0), 18.0),
            (m(-24.0), 11.0),
            (m(-10.0), 5.0),
            (m(5.0), 8.0),
            (m(-6.0), 14.0),
            (m(-18.0), 19.0),
        ],
        [110.0, 6.0, 30.0],
    )
    .taper(&[(m(17.0), 5.5), (m(29.0), 0.5)], 3.4, 2.0, WHITE)
    .hot();
    fx.tool(t);
}

/// A bow of red ribbon at `at`, `size` big, leaning by `roll`, its tails swinging by `flap`.
fn bow(fx: &mut Fx, at: P3, size: f64, roll: f64, flap: f64, col: V3) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), size);
    let deep = mix(col, INK, 0.35);
    for x in [-1.0, 1.0] {
        let end = (x * 13.0 + 4.0 * wave(flap), -25.0);
        t.taper(&[(x * 2.0, -2.0), (x * 8.0, -13.0), end], 4.0, 4.6, deep);
    }
    for x in [-1.0, 1.0] {
        t.slab(
            &[
                (0.0, 4.0),
                (x * 14.0, 14.0),
                (x * 23.0, 9.0),
                (x * 23.0, -8.0),
                (x * 14.0, -11.0),
                (0.0, -4.0),
            ],
            col,
        )
        .slab(
            &[(x * 9.0, 2.0), (x * 18.0, 6.0), (x * 18.0, -4.0), (x * 9.0, -2.0)],
            deep,
        );
    }
    t.dot((0.0, 0.0), 6.5, mix(col, WHITE, 0.25));
    fx.tool(t);
}

/// How long a shoe flies, beats.
const FLIES: f64 = 0.95;

/// Bonked on its head by each of them, and then up on its toes.
fn bonked(p: &Played, b: f64) -> Body {
    let k: f64 = p.all("shoe").map(|t| hop(b, t.b, t.b + 0.4)).sum();
    Body {
        squash: (1.0 + 0.22 * k, 1.0 - 0.3 * k),
        ..Body::SAME
    }
}

fn shoes_fly(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    // she has them on, and kicks them off one after the other
    let mut on = [SATIN; 2];
    let mut kicks = None;
    for (i, t) in p.all("shoe").enumerate().take(2) {
        let (Some(&foe), leaves) = (t.who.first(), t.b - FLIES) else {
            continue;
        };
        if b >= leaves {
            on[i] = TIGHTS;
        }
        if (leaves - 0.35..leaves + 0.4).contains(&b) {
            kicks = Some((i, foe, hop(b, leaves - 0.35, leaves + 0.4)));
        }
    }
    match kicks {
        Some((i, foe, k)) if s.there(p.who) => {
            let at = s.mid(p.who);
            tutu(fx, at, dressed(b), 0.0, (PINK, ROSE));
            let side = if i == 0 { -1.0 } else { 1.0 };
            trips_along(fx, s, p.who, b, -side, on[1 - i]);
            let down = (at.0 + 13.0 * side, at.1 + 4.0, 0.0);
            let dir = if s.foot(foe).0 >= at.0 { 1.0 } else { -1.0 };
            let high = (at.0 + 104.0 * dir, at.1 + 6.0, at.2 + 12.0);
            straight_leg(fx, hip(at, side), between(down, high, k), on[i]);
        }
        _ => poses(fx, s, p, b, on),
    }
    for (i, t) in p.all("shoe").enumerate() {
        let Some(&foe) = t.who.first() else { continue };
        let (side, leaves) = (if i == 0 { -1.0 } else { 1.0 }, t.b - FLIES);
        let ((x, y, h), top) = (s.mid(foe), s.top(foe));
        let from = s.foot_at(p.who, p.one + leaves * s.beat);
        let dir = if x >= from.0 { 1.0 } else { -1.0 };
        let head = (top.0 + 8.0 * side, top.1 + 4.0, top.2 + 14.0);
        let fly = Throw::new((from.0 + 100.0 * dir, from.1 + 6.0, LEGS + MID + 12.0), head, 110.0).in_view(s, 40.0);
        let seed = u64::from(p.sn) * 3 + i as u64;
        if (leaves..t.b).contains(&b) {
            let u = seg(b, leaves, t.b);
            fx.trail(&fly.trail(u, 0.35), 26.0, SATIN, 0.45);
            shoe(
                fx,
                fly.at(u),
                1.35,
                dir,
                -dir * dmath::TAU * 1.5 * (1.0 - u),
                Some(2.0 * b),
            );
        } else if (t.b..0.0).contains(&b) {
            // it bounces off, waits beside its head with the other one, and dives under it
            let up_there = (x + 66.0 * side, y + 6.0, h + 74.0 + 6.0 * wave(b));
            let under = (x + 35.0 * side, y + 26.0, 12.0);
            let u = spring(seg(b, t.b, t.b + 0.6));
            let (mut at, down) = (between(head, up_there, u), ei(seg(b, -0.3, 0.0)));
            at.2 += 40.0 * hop(b, t.b, t.b + 0.5);
            let roll = (0.25 * side + 0.3 * wave(b)) * (1.0 - down);
            shoe(
                fx,
                between(at, under, down),
                1.35 - 0.4 * down,
                lerp(dir, side, down).signum(),
                roll,
                Some(b),
            );
        }
        fx.blow(
            (head.0, head.1 + 6.0, head.2 - 8.0),
            None,
            SATIN,
            0.9,
            (b - t.b) * s.beat,
            seed,
        );
    }
    // on the big beat they are on
    let Some(foe) = p.foe() else { return };
    if b >= 0.0 {
        let (foot, age) = (s.foot(foe), b * s.beat);
        fx.blow((foot.0, foot.1 + 36.0, 16.0), None, SATIN, 1.1, age, u64::from(p.sn));
        fx.shock(foot, 110.0, seg(age, 0.0, 0.4), SATIN);
    }
    // the ribbons whirl round it and tie themselves
    let u = seg(b, -0.1, 0.45);
    if u > 0.0 && u < 1.0 && s.there(foe) {
        let (x, y, h) = s.mid(foe);
        for late in [0.0, 0.5] {
            let pts: Vec<(P3, f64)> = (0..=16)
                .map(|i| {
                    let v = f64::from(i) / 16.0;
                    let a = dmath::TAU * (1.6 * u + 0.8 * v + late);
                    (
                        up(polar((x, y), a, 50.0), h - 40.0 + 60.0 * v * bump(u)),
                        5.0 * (0.3 + 0.7 * bump(v)),
                    )
                })
                .collect();
            fx.pipe(&pts, SATIN, 0.2);
        }
    }
}

/// How high the shoes hold who wears them.
const SOLES: f64 = 34.0;

/// The step or the bump of the shoes that is on just now at beat `b`: from when, until when, and which way it goes.
fn trips(s: &Scene, it: &Stay, b: f64) -> Option<(f64, f64)> {
    let step = it.all("step").rfind(|t| b >= t.b - 0.4 && b < t.b + 0.1);
    let way = step.map(|t| (angle(s.at(t.sq[0]), s.at(t.sq[1])), 1.0));
    let bump = it.all("bump").rfind(|t| b >= t.b - 0.3 && b < t.b + 0.35);
    bump.map(|t| (dir_way(t.n), 1.0)).or(way)
}

/// The angle over the floor of the direction with number `n`.
fn dir_way(n: f64) -> f64 {
    n * dmath::TAU / 8.0
}

fn in_red_shoes(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let mut body = Body::SAME;
    // whoever it bumps into gets a jolt too
    for t in it.all("bump").filter(|t| t.who.get(1) == Some(&who)) {
        let (x, y) = polar((0.0, 0.0), dir_way(t.n), 26.0 * hop(b, t.b, t.b + 0.5));
        body = body.and(Body {
            by: (x, y, 0.0),
            roll: 0.9 * x,
            ..Body::SAME
        });
    }
    if it.came.who.first() != Some(&who) {
        return body;
    }
    let on = spring(seg(b, 0.0, 0.5)) * (1.0 - seg(b, it.goes, it.goes + 0.15));
    body.by.2 += SOLES * on;
    if b < 0.5 {
        // up on its toes: long and thin
        let k = hop(b, 0.0, 0.5);
        body.squash = (1.0 - 0.14 * k, 1.0 + 0.2 * k);
    }
    if b < it.goes {
        // it would rather stay: it leans back, and they trip along under it
        if let Some((way, k)) = trips(s, it, b) {
            body.roll -= 24.0 * dmath::cos(way) * k;
            body.by.2 += 5.0 * wave(6.0 * b).abs();
        } else {
            body.roll += 3.0 * wave(0.5 * b) * on;
        }
    }
    for t in it.all("bump") {
        let k = if b < t.b {
            ei(seg(b, t.b - 0.3, t.b))
        } else {
            1.0 - eo(seg(b, t.b, t.b + 0.4))
        };
        let (x, y) = polar((0.0, 0.0), dir_way(t.n), 30.0 * k);
        (body.by.0, body.by.1) = (body.by.0 + x, body.by.1 + y);
        let flat = hop(b, t.b - 0.03, t.b + 0.3);
        body.squash = (body.squash.0 * (1.0 - 0.16 * flat), body.squash.1 * (1.0 + 0.1 * flat));
    }
    body
}

fn shoes_dance(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&who) = it.came.who.first() else { return };
    // the tune: notes jump over from whoever plays to the shoes
    for (i, t) in it.all("tune").enumerate() {
        let Some(&by) = t.who.first() else { continue };
        for k in 0..3u32 {
            let late = 0.13 * f64::from(k);
            let Some(u) = after(b, t.b - 0.55 + late, 0.6) else {
                continue;
            };
            if !s.there(by) || !s.there(who) {
                continue;
            }
            let (from, to) = (s.top(by), s.foot(who));
            let lift = if by == who { 70.0 } else { 60.0 };
            let side = 26.0 * (f64::from(k) - 1.0);
            let fly = Throw::new(
                (from.0 + side, from.1, from.2 + 10.0),
                up((to.0 + 0.6 * side, to.1 + 30.0), 20.0),
                lift,
            )
            .in_view(s, 24.0);
            fx.note(
                fly.at(u),
                46.0 * (0.5 + 0.5 * bump(u)),
                SATIN,
                0.3 * wave(u + 0.3 * i as f64),
            );
        }
    }
    for (i, t) in it.all("bump").enumerate() {
        let from = s.at(t.sq[0]);
        let (way, age) = (dir_way(t.n), (b - t.b) * s.beat);
        let at = up(polar(from, way, 58.0), MID + 14.0);
        fx.blow(
            at,
            Some(way + dmath::PI),
            SATIN,
            1.15,
            age,
            u64::from(it.id) * 7 + i as u64,
        );
        fx.shock((at.0, at.1), 90.0, seg(age, 0.0, 0.35), SATIN);
        fx.chips(
            at,
            Some(way + dmath::PI),
            age,
            0.6,
            5,
            240.0,
            WHITE,
            u64::from(it.id) + i as u64,
        );
    }
    let out = b - it.goes;
    if out < 0.0 {
        if !s.there(who) {
            return;
        }
        let (x, y, h) = s.mid(who);
        let foot = (x, y);
        let trip = trips(s, it, b);
        // toes out they tap on the beat, left, right, and off they go three times as fast
        let (pace, high) = if trip.is_some() { (3.0, 1.0) } else { (0.5, 0.8) };
        let dir = trip.map_or(0.0, |(way, _)| if dmath::cos(way) < -0.1 { -1.0 } else { 1.0 });
        let lift = (h - MID - SOLES).max(0.0);
        for (side, late) in [(-1.0, 0.0), (1.0, 0.5)] {
            let step = wave(pace * b + late).max(0.0) * high;
            let toes = if dir == 0.0 { side } else { dir };
            let at = (
                foot.0 + 38.0 * side + 10.0 * dir * step,
                foot.1 + 25.0,
                11.0 + 24.0 * step + 0.8 * lift,
            );
            shoe(fx, at, 1.0, toes, -0.45 * toes * step, None);
            // (a red ribbon goes up from each of them)
            let low = (at.0 - 17.0 * toes, at.1 - 2.0, at.2 + 8.0);
            fx.pipe(&[(low, 5.0), ((x + 15.0 * side, y + 20.0, h - 32.0), 5.0)], SATIN, 0.2);
        }
        if let Some((way, _)) = trip {
            fx.streaks(up((foot.0, foot.1 + 20.0), 18.0), way, 90.0, 26.0, SATIN, 0.9);
        }
        // the bow round its ankles
        bow(
            fx,
            behind((x, y, h - 40.0), -48.0),
            0.9 * spring(seg(b, 0.35, 0.8)),
            0.1 * wave(b),
            b,
            SATIN,
        );
        return;
    }
    // they step out, shake it off, and dance away over the nearest side of the stage
    let last = s.foot_at(who, it.from + it.goes * s.beat);
    let dir = if last.0 < 0.5 * (s.geo.tc(0.0, 0.0).0 + s.geo.x1()) {
        -1.0
    } else {
        1.0
    };
    let far = 130.0 * out + 150.0 * out * out;
    let at = (last.0 + dir * far, last.1 + 34.0);
    let size = 1.05 * (1.0 - seg(out, 1.75, 2.0));
    for (side, late) in [(-1.0, 0.0), (1.0, 0.5)] {
        let step = wave(2.0 * out + late).max(0.0);
        let edge = s.geo.off((at.0 + 24.0 * side, at.1)).max(0.0);
        let h = 11.0 + 30.0 * step - 1.2 * edge;
        shoe(
            fx,
            (at.0 + 24.0 * side, at.1, h),
            size,
            dir,
            -0.4 * dir * step,
            Some(2.0 * out),
        );
    }
}

// ---- TOUGH NUT

/// The colours of the nutcracker.
const COAT: V3 = [214.0, 34.0, 44.0];
const FACE: V3 = [252.0, 212.0, 168.0];
const SHAKO: V3 = [40.0, 36.0, 52.0];
const SHELL: V3 = [178.0, 112.0, 56.0];

/// The nutcracker: a soldier of painted wood with his mouth at `at`.
struct Soldier {
    at: P3,
    size: f64,
    /// Which way he leans, radians.
    roll: f64,
    /// How far his mouth is open, 0 to 1, and whether it is empty (or one sees through it what he bites).
    mouth: f64,
    empty: bool,
    /// How far the lever on his back is up, 0 to 1, and on which side of him it is.
    lever: f64,
    side: f64,
    /// How far his left and his right leg are off the floor.
    legs: (f64, f64),
}

/// How high his mouth is over the soles of his boots.
const MOUTH: f64 = 92.0;

impl Soldier {
    /// One who stands at floor point `foot`, `h` over the boards.
    fn standing(foot: (f64, f64), h: f64, size: f64) -> Soldier {
        let up = MOUTH * size * std::f64::consts::FRAC_1_SQRT_2;
        Soldier {
            at: (foot.0, foot.1 - up, h + up),
            size,
            roll: 0.0,
            mouth: 0.0,
            empty: true,
            lever: 0.0,
            side: 1.0,
            legs: (0.0, 0.0),
        }
    }

    /// Draws all of him, or only his left (-1) or his right (1) half.
    fn draw(&self, fx: &mut Fx, half: f64) {
        if self.size < 0.05 {
            return;
        }
        // (a page point over his soles, cut off at his middle when only a half of him is left)
        let q = |x: f64, y: f64| {
            let x = if half < 0.0 {
                x.min(0.0)
            } else if half > 0.0 {
                x.max(0.0)
            } else {
                x
            };
            (x, y - MOUTH)
        };
        let has = |x: f64| half == 0.0 || x * half >= 0.0;
        let mut t = Tool::sized(Place::facing(self.at, self.roll), self.size);
        // the lever on his back
        if half == 0.0 {
            let a = 0.15 + 1.0 * self.lever;
            let from = (12.0 * self.side, 84.0);
            let to = (from.0 + 52.0 * self.side * dmath::cos(a), from.1 + 52.0 * dmath::sin(a));
            t.taper(&[q(from.0, from.1), q(to.0, to.1)], 5.5, 7.0, WOOD).dot(
                q(to.0, to.1),
                9.0,
                mix(WOOD, WHITE, 0.25),
            );
        }
        // boots and legs
        for (x, up) in [(-11.0, self.legs.0), (11.0, self.legs.1)] {
            if !has(x) {
                continue;
            }
            t.rod(q(x, 42.0), q(x, 22.0 + up), 8.0, [246.0, 244.0, 250.0])
                .rod(q(x, 20.0 + up), q(x, 7.0 + up), 8.5, SHAKO)
                .rod(q(x - 3.0, 5.0 + up), q(x + 5.0, 5.0 + up), 5.5, SHAKO);
        }
        // the red coat with its gold
        t.slab(
            &[
                q(-23.0, 36.0),
                q(-27.0, 66.0),
                q(-19.0, 80.0),
                q(19.0, 80.0),
                q(27.0, 66.0),
                q(23.0, 36.0),
            ],
            COAT,
        )
        .slab(&[q(-23.0, 36.0), q(-24.0, 44.0), q(24.0, 44.0), q(23.0, 36.0)], WHITE);
        for y in [52.0, 62.0] {
            t.rod(q(-13.0, y), q(13.0, y), 2.6, GOLD);
        }
        if half == 0.0 {
            t.dot(q(0.0, 40.0), 5.0, GOLD);
        }
        for x in [-1.0, 1.0] {
            if has(x) {
                t.rod(q(29.0 * x, 72.0), q(33.0 * x, 48.0), 7.0, COAT)
                    .dot(q(33.0 * x, 42.0), 6.5, FACE)
                    .oval(q(25.0 * x, 78.0), 10.0, 5.5, GOLD);
            }
        }
        // his head: white hair, a dark mouth, big teeth above and below, the lower jaw with the beard drops
        let drop = 24.0 * self.mouth;
        for x in [-1.0, 1.0] {
            if has(x) {
                t.dot(q(22.0 * x, 98.0), 9.0, WHITE).dot(q(21.0 * x, 87.0), 7.5, WHITE);
            }
        }
        if self.empty {
            t.slab(
                &[
                    q(-17.0, 99.0),
                    q(-17.0, 86.0 - drop),
                    q(17.0, 86.0 - drop),
                    q(17.0, 99.0),
                ],
                [70.0, 14.0, 26.0],
            );
        }
        t.slab(&[q(-21.0, 97.0), q(-21.0, 116.0), q(21.0, 116.0), q(21.0, 97.0)], FACE)
            .slab(&[q(-15.0, 98.0), q(-15.0, 90.5), q(15.0, 90.5), q(15.0, 98.0)], WHITE)
            .slab(
                &[
                    q(-20.0, 91.0 - drop),
                    q(-17.0, 74.0 - drop),
                    q(0.0, 60.0 - drop),
                    q(17.0, 74.0 - drop),
                    q(20.0, 91.0 - drop),
                    q(15.0, 90.0 - drop),
                    q(15.0, 83.0 - drop),
                    q(-15.0, 83.0 - drop),
                    q(-15.0, 90.0 - drop),
                ],
                [244.0, 244.0, 252.0],
            )
            .slab(
                &[
                    q(-15.0, 90.0 - drop),
                    q(-15.0, 82.0 - drop),
                    q(15.0, 82.0 - drop),
                    q(15.0, 90.0 - drop),
                ],
                WHITE,
            );
        for x in [-7.5, 0.0, 7.5] {
            if has(x) {
                t.rod(q(x, 97.0), q(x, 91.5), 0.9, INK)
                    .rod(q(x, 89.0 - drop), q(x, 83.0 - drop), 0.9, INK);
            }
        }
        for x in [-1.0, 1.0] {
            if has(x) {
                t.taper(
                    &[q(1.0 * x, 101.0), q(10.0 * x, 100.0), q(20.0 * x, 105.0)],
                    4.2,
                    2.0,
                    SHAKO,
                )
                .dot(q(9.0 * x, 109.5), 5.0, WHITE)
                .dot(q(8.0 * x, 109.0), 2.6, INK)
                .rod(q(4.0 * x, 114.0), q(14.0 * x, 117.0), 2.0, SHAKO);
            }
        }
        // his tall hat
        t.slab(
            &[q(-22.0, 116.0), q(-25.0, 148.0), q(25.0, 148.0), q(22.0, 116.0)],
            SHAKO,
        )
        .rod(q(-23.0, 118.0), q(23.0, 118.0), 4.0, GOLD)
        .rod(q(-25.0, 147.0), q(25.0, 147.0), 2.6, GOLD);
        if half == 0.0 {
            t.dot(q(0.0, 133.0), 7.5, GOLD).metal();
        } else {
            // the bare wood where he has come apart
            t.rod(q(0.0, 38.0), q(0.0, 146.0), 2.8, [238.0, 196.0, 136.0]);
        }
        fx.tool(t);
    }
}

/// Pieces of brown nutshell that fly out of `at`, `age` seconds ago.
fn nutshells(fx: &mut Fx, at: P3, age: f64, n: u32, seed: u32) {
    const LIFE: f64 = 0.95;
    // (a moment later than the crack, so that one sees his teeth)
    let age = age - 0.05;
    if !(0.0..LIFE).contains(&age) {
        return;
    }
    for i in 0..n {
        let d = |k: u64| dice(seed, 10 * u64::from(i) + k);
        let ang = dmath::TAU * (f64::from(i) + 0.8 * d(0)) / f64::from(n);
        let foot = polar((at.0, at.1), ang, 66.0 + (54.0 + 80.0 * d(1)) * eo(age / 0.8));
        let h = (at.2 + (190.0 + 160.0 * d(2)) * age - 620.0 * age * age).max(8.0);
        let size = (0.95 + 0.5 * d(3)) * (1.0 - seg(age, 0.7 * LIFE, LIFE));
        let mut t = Tool::sized(Place::facing(up(foot, h), 6.0 * d(4) + 14.0 * age * (d(5) - 0.5)), size);
        t.slab(
            &[
                (-16.0, 1.0),
                (-14.0, -8.0),
                (-6.0, -15.0),
                (6.0, -15.0),
                (14.0, -8.0),
                (16.0, 1.0),
            ],
            SHELL,
        )
        .oval((0.0, 1.0), 16.0, 5.5, [104.0, 58.0, 30.0])
        .taper(
            &[(-7.0, -11.0), (0.0, -8.0), (7.0, -11.0)],
            1.8,
            1.8,
            [120.0, 70.0, 34.0],
        );
        fx.tool(t);
    }
}

/// On which side of its ball he hangs: the one he has come from.
fn his_side(from: (f64, f64), foe: (f64, f64)) -> f64 {
    if from.0 <= foe.0 { -1.0 } else { 1.0 }
}

/// Where he bites the ball with its middle at `mid`: at the upper part of its rim.
fn bite_at(mid: P3, side: f64) -> P3 {
    behind((mid.0 + 33.0 * side, mid.1, mid.2 + 12.0), -30.0)
}

/// How big he is on his way, and as he hangs there.
const MARCHES: f64 = 0.86;
const HANGS: f64 = 0.74;

fn soldier_comes(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    poses(fx, s, p, b, [PINK; 2]);
    let Some(told) = p.told("nutcracker") else { return };
    let (Some(&foe), Some(&start)) = (told.who.first(), told.sq.first()) else {
        return;
    };
    let from = s.at(start);
    let side = his_side(from, s.foot_at(foe, p.one));
    if b < 0.0 {
        // out from under her tutu, a stiff step on every beat along his way, and then he jumps
        let mut way: Vec<(f64, f64)> = told.sq.iter().map(|&q| s.at(q)).collect();
        let long: f64 = way.windows(2).map(|w| dist(w[0], w[1])).sum();
        let (last, _) = along_path(&way, 1.0 - (86.0 / long.max(87.0)));
        way.pop();
        while way.len() > 1 && way.last().is_some_and(|&q| dist(q, last) < 60.0) {
            way.pop();
        }
        way.push(last);
        let stop = |i: f64| along_path(&way, i / 3.0).0;
        let k = spring(seg(b, -3.95, -3.55));
        let n = (b + 4.0).floor().clamp(0.0, 3.0);
        let u = seg(b, n - 4.0 + 0.45, n - 3.0);
        let (here, next) = (stop(n), stop((n + 1.0).min(3.0)));
        if b < -0.42 {
            let rocks = if (n as u32).is_multiple_of(2) { 1.0 } else { -1.0 };
            let step = bump(u);
            let flies = 13.0 + 0.10 * dist(here, next);
            let him = Soldier {
                roll: 0.2 * rocks * step,
                mouth: 0.25 * hop(b, n - 4.05, n - 3.7),
                legs: if rocks > 0.0 {
                    (12.0 * step, 0.0)
                } else {
                    (0.0, 12.0 * step)
                },
                side: -1.0,
                lever: 0.2,
                ..Soldier::standing(
                    along((here.0, here.1 + 16.0), (next.0, next.1 + 16.0), u),
                    flies * step,
                    MARCHES * k,
                )
            };
            him.draw(fx, 0.0);
            // (his boots come down hard)
            for i in 1..=n as u32 {
                let at = stop(f64::from(i));
                fx.dust(
                    (at.0, at.1 + 16.0),
                    34.0,
                    seg(b, f64::from(i) - 4.0, f64::from(i) - 3.3),
                    u64::from(p.sn + i),
                );
            }
        } else {
            let u = seg(b, -0.42, 0.0);
            let stand = Soldier::standing((last.0, last.1 + 16.0), 0.0, MARCHES).at;
            let fly = Throw::new(stand, bite_at(s.mid(foe), side), 60.0);
            let him = Soldier {
                at: fly.at(u),
                size: lerp(MARCHES, 1.1 * HANGS, u),
                roll: -0.5 * side * u,
                mouth: eo(1.4 * u),
                lever: eo(1.4 * u),
                side,
                empty: true,
                legs: (6.0, 0.0),
            };
            him.draw(fx, 0.0);
        }
        return;
    }
    let at = bite_at(s.mid_at(foe, p.one), side);
    let age = b * s.beat;
    fx.blow(at, Some(angle(from, s.foot(foe))), GOLD, 1.25, age, u64::from(p.sn));
    nutshells(fx, at, age, 8, p.sn * 13);
}

/// It is squeezed at every crack.
fn bitten(it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let k = it
        .all("crack")
        .map(|t| hop(b, t.b - 0.06, t.b + 0.5))
        .fold(hop(b, -0.06, 0.5), f64::max);
    Body {
        squash: (1.0 - 0.24 * k, 1.0 + 0.16 * k),
        roll: 10.0 * k * wave(4.0 * b),
        ..Body::SAME
    }
}

fn soldier_hangs(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&foe) = it.came.who.first() else { return };
    let side = his_side(s.foot_at(it.by, it.from), s.foot_at(foe, it.from));
    let out = b - it.goes;
    for (i, t) in it.all("crack").enumerate() {
        let age = (b - t.b) * s.beat;
        if (0.0..1.0).contains(&age) {
            let at = bite_at(s.mid_at(foe, it.from + t.b * s.beat), side);
            let seed = it.id * 17 + i as u32;
            fx.blow(at, None, GOLD, 1.1, age, seed.into());
            nutshells(fx, at, age, 8, seed);
        }
    }
    if out < 0.0 {
        if !s.there(foe) {
            return;
        }
        let at = bite_at(s.mid(foe), side);
        // he winds up before every crack, and swings along behind it
        let next = it.next("crack", b).map(|t| t.b - b).filter(|&d| d < 0.8);
        let wind = next.map_or(0.0, |d| eo(1.0 - d / 0.8) * (1.0 - ei(1.0 - (d / 0.12).min(1.0))));
        let last = it.last("crack", b).map_or(b, |t| b - t.b);
        let kicks = 1.0 - seg(last, 0.0, 1.2);
        let (now, was) = (s.foot(foe), s.foot_at(foe, s.t - 0.09));
        let drag = ((was.0 - now.0) / 60.0).clamp(-0.9, 0.9);
        let him = Soldier {
            at,
            size: HANGS,
            roll: -0.5 * side + drag + (0.10 + 0.22 * kicks) * wave(0.5 * b + 0.2),
            mouth: 0.45 + 0.55 * wind - 0.3 * hop(last, 0.0, 0.4),
            empty: false,
            lever: 0.1 + 0.9 * wind,
            side,
            legs: (10.0 * wave(b).max(0.0), 10.0 * wave(b + 0.5).max(0.0)),
        };
        him.draw(fx, 0.0);
        return;
    }
    // that was the last one: he comes apart, and both halves drop
    let mid = s.mid_at(foe, it.from + it.goes * s.beat);
    let at = bite_at(mid, side);
    let small = 1.0 - ei(seg(out, 1.3, 1.9));
    for half in [-1.0, 1.0] {
        let t = out * s.beat;
        let low = 22.0;
        let h = (at.2 + 120.0 * t - 760.0 * t * t).max(low);
        let lies = seg(out, 0.15, 0.85);
        let him = Soldier {
            at: (
                at.0 + 34.0 * side * lies + half * 58.0 * eo(out / 1.1),
                at.1 + 14.0 * lies,
                h,
            ),
            size: HANGS * small,
            roll: -0.5 * side * (1.0 - lies) + half * 1.5 * ei(seg(out, 0.05, 0.75)),
            mouth: 0.3,
            empty: true,
            lever: 0.0,
            side,
            legs: (0.0, 0.0),
        };
        him.draw(fx, half);
    }
    let foot = (at.0 + 34.0 * side, at.1 + 14.0);
    fx.dust(foot, 60.0, seg(out, 0.7, 1.6), u64::from(it.id));
}

// ---- HANG IN THERE

/// When the tree starts to grow, when they all hang on it, and how long they fly.
const GROWS: f64 = -3.3;
const HUNG: f64 = -2.35;
const FLUNG: f64 = 0.75;

const FIR: V3 = [38.0, 158.0, 78.0];
const PINE: V3 = [18.0, 104.0, 58.0];

/// How often the tree has turned, `b` beats after the big one: faster and faster up to that one.
fn turned(b: f64) -> f64 {
    let u = seg(b, HUNG - 0.2, 0.0);
    3.6 * u * u * u + 0.4 * u
}

/// How big the tree can be so that its star is seen under the ribbon.
fn tree_size(s: &Scene, foot: (f64, f64)) -> f64 {
    let room = headroom(s, up(foot, 0.0)) * std::f64::consts::FRAC_1_SQRT_2;
    (room / 340.0).clamp(0.70, 1.0)
}

/// Where number `i` of `n` hangs on the tree at `foot`, turned so that it lets go on its way to `to`: the middle of its ball.
fn hangs_at(s: &Scene, foot: (f64, f64), to: (f64, f64), (i, n): (usize, usize), b: f64) -> P3 {
    let size = tree_size(s, foot);
    let way = angle(foot, to) + dmath::TAU * (turned(b) - turned(0.0));
    let out = seg(b, HUNG, 0.0);
    let level = if n < 2 { 0.4 } else { i as f64 / (n - 1) as f64 };
    let r = lerp(126.0, 104.0, level) + 44.0 * out * out;
    let h = lerp(150.0, 226.0, level) * size + 30.0 * out * out;
    up(polar(foot, way, r * size), h)
}

/// The square where `who` lands, and its place among those on the tree.
fn lands_at(s: &Scene, p: &Played, who: usize) -> Option<((f64, f64), (usize, usize))> {
    let all = &p.told("tree")?.who;
    let i = all.iter().position(|&v| v == who)?;
    let to = p.all("flung").find(|t| t.who.first() == Some(&who));
    let to = to.and_then(|t| t.sq.first()).map_or_else(|| s.foot(who), |&q| s.at(q));
    Some((to, (i, all.len())))
}

fn hung(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        return Body {
            turn: 360.0 * (turned(b) + eo(seg(b, 0.0, 1.0))),
            ..Body::up(LEGS * dressed(b))
        };
    }
    let Some((to, place)) = lands_at(s, p, who) else {
        return Body::SAME;
    };
    if !(GROWS..FLUNG).contains(&b) {
        // (it lands hard)
        let k = hop(b, FLUNG, FLUNG + 0.5);
        return Body {
            squash: (1.0 + 0.3 * k, 1.0 - 0.36 * k),
            ..Body::SAME
        };
    }
    let (bare, foot) = (s.mid(who), s.at(p.at));
    let hangs = hangs_at(s, foot, to, place, b.min(0.0));
    let late = 0.12 * place.0 as f64;
    let u = seg(b, GROWS + 0.35 + late, HUNG + late);
    let now = if b < 0.0 {
        Throw::new(bare, hangs, 60.0).at(eo(u))
    } else {
        Throw::new(hangs, up(to, MID), 90.0).at(seg(b, 0.0, FLUNG))
    };
    let tilt = seg(b, HUNG, 0.0) * (1.0 - seg(b, 0.0, 0.1));
    let side = ((now.0 - foot.0) / 90.0).clamp(-1.0, 1.0);
    Body {
        by: (now.0 - bare.0, now.1 - bare.1, now.2 - bare.2),
        roll: -46.0 * tilt * tilt * side,
        scale: 1.0 - 0.24 * u * (1.0 - seg(b, 0.0, 0.5)),
        ring: 1.0 - u,
        ..Body::SAME
    }
}

/// The layers of the tree: their lower edge, their tip, and half their width; page units over her toe.
const LAYERS: [(f64, f64, f64); 4] = [
    (136.0, 212.0, 96.0),
    (184.0, 252.0, 79.0),
    (228.0, 288.0, 60.0),
    (264.0, 320.0, 41.0),
];
/// How high its star is.
const STAR: f64 = 332.0;

fn hang_in_there(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(tree) = p.told("tree") else { return };
    let (foot, age) = (s.at(p.at), b * s.beat);
    let at = s.mid(p.who);
    let size = tree_size(s, foot);
    // the tutu turns green first, and it is pink again when it is all over
    let green = seg(b, GROWS - 0.3, GROWS + 0.1) * (1.0 - seg(b, 0.35, 0.6));
    if s.there(p.who) {
        let dress = (mix(PINK, FIR, green), mix(ROSE, mix(FIR, WHITE, 0.35), green));
        tutu(fx, at, dressed(b) * (1.0 + 0.24 * green), turned(b), dress);
        if (GROWS..0.85).contains(&b) {
            straight_leg(fx, hip(at, 0.0), (at.0, at.1 + 4.0, 0.0), PINK);
            if green < 0.5 {
                drawn_up(fx, at, 1.0, PINK);
            }
        } else {
            for side in [-1.0, 1.0] {
                trips_along(fx, s, p.who, b, side, PINK);
            }
        }
    }
    let gone = seg(b, 0.0, 0.45);
    if b > GROWS && gone < 1.0 {
        fir_tree(fx, foot, size, b, gone);
    }
    // a hook and a gold cap for everybody
    if (GROWS..0.0).contains(&b) {
        for &v in &tree.who {
            if !s.there(v) {
                continue;
            }
            let Some((to, place)) = lands_at(s, p, v) else { continue };
            let k = seg(b, HUNG - 0.25, HUNG + 0.1);
            if k <= 0.0 {
                continue;
            }
            let (x, y, h) = hangs_at(s, foot, to, place, b);
            // (a branch reaches out for it, and there is a bow round its hook)
            let hook = (lerp(x, foot.0, 0.10), lerp(y, foot.1, 0.10), h + 38.0);
            let trunk = (lerp(x, foot.0, 0.75), lerp(y, foot.1, 0.75), h + 84.0);
            fx.pipe(
                &[
                    (trunk, 6.0),
                    (between(trunk, hook, 0.6 * k), 5.5),
                    (between(trunk, hook, k), 4.0),
                ],
                PINE,
                0.0,
            );
            bow(
                fx,
                behind(hook, -34.0),
                0.85 * spring(k),
                0.1 * wave(b + place.0 as f64),
                b,
                SATIN,
            );
        }
    }
    let seed = u64::from(p.sn);
    if b >= 0.0 {
        // needles everywhere, and they are off
        let mid = up(foot, 170.0 * size);
        fx.chips(mid, None, age, 1.3, 16, 420.0, FIR, seed);
        fx.chips(up(foot, 240.0 * size), None, age, 1.5, 12, 330.0, PINE, seed + 1);
        fx.shock(foot, 230.0, seg(age, 0.0, 0.5), FIR);
        fx.flash(mid, GOLD, 0.8, 130.0, age);
        fx.sparks(mid, GOLD, 24, age, seed);
    }
    for (i, t) in p.all("flung").enumerate() {
        let (Some(&v), Some(&q)) = (t.who.first(), t.sq.first()) else {
            continue;
        };
        let to = s.at(q);
        let from = lands_at(s, p, v).map_or(up(foot, 100.0), |(to, place)| hangs_at(s, foot, to, place, 0.0));
        let one = seed * 7 + i as u64;
        fx.blow(from, Some(angle(foot, to)), SATIN, 0.9, age, one);
        if (0.0..FLUNG).contains(&b) {
            let way = angle(foot, to);
            fx.streaks(s.mid(v), way, 120.0, 34.0, s.color(v), 0.9);
        }
        let land = (b - FLUNG) * s.beat;
        fx.star(up((to.0, to.1 + 30.0), 14.0), 52.0, WHITE, land, one);
        fx.shock(to, 120.0, seg(land, 0.0, 0.4), WHITE);
        fx.dust(to, 70.0, seg(land, 0.0, 0.6), one);
        fx.chips(up(to, 20.0), None, land, 0.8, 7, 250.0, [214.0, 236.0, 255.0], one);
    }
}

/// The tree over her at `foot`, layer over layer out of the tutu, turning with everything on it; `gone` of it is away again.
fn fir_tree(fx: &mut Fx, foot: (f64, f64), size: f64, b: f64, gone: f64) {
    let sway = 0.05 * wave(0.5 * b) * (1.0 - seg(b, -1.0, 0.0));
    let k = size * (1.0 - ei(gone));
    // (its layers hang before her ball, so that it looks out from under them)
    let place = Place::facing(behind((foot.0, foot.1, 0.0), -44.0), sway);
    let mut t = Tool::sized(place, k);
    let turn = turned(b);
    for (i, &(low, tip, w)) in LAYERS.iter().enumerate() {
        let late = GROWS + 0.22 * i as f64;
        let g = spring(seg(b, late, late + 0.45));
        if g < 0.05 {
            continue;
        }
        // its lower edge is a row of points that hang down, lowest in the middle
        const POINTS: u32 = 6;
        let mut edge: Vec<(f64, f64)> = Vec::new();
        for j in 0..=2 * POINTS {
            let x = f64::from(j) / f64::from(POINTS) - 1.0;
            let y = low + 13.0 * x * x + if j % 2 == 0 { 0.0 } else { 10.0 };
            edge.push((w * x * g, lerp(low, y, g)));
        }
        let peak = lerp(low, tip, g);
        let mut whole = vec![(-7.0 * g, peak), (7.0 * g, peak)];
        whole.extend(edge.iter().rev());
        t.slab(&whole, FIR);
        let mut shade = vec![(2.0 * g, peak), (7.0 * g, peak)];
        shade.extend(edge.iter().rev().take(POINTS as usize - 1));
        t.slab(&shade, PINE);
        // balls and bows go round with it
        const HANG: u32 = 7;
        for j in 0..HANG {
            let a = turn + (f64::from(j) + 0.37 * i as f64) / f64::from(HANG);
            let (x, near) = (wave(a), wave(a + 0.25));
            if near < 0.12 || g < 0.9 {
                continue;
            }
            let at = (0.86 * w * x, low + 13.0 * x * x + 13.0);
            if j % 2 == 0 {
                for side in [-1.0, 1.0] {
                    let q = |x: f64, y: f64| (at.0 + side * x, at.1 + y);
                    t.slab(&[q(0.0, 0.0), q(12.0, 7.0), q(12.0, -7.0)], SATIN);
                }
                t.dot(at, 4.4, mix(SATIN, WHITE, 0.4));
            } else {
                t.dot(at, 6.4, GOLD).metal();
            }
        }
    }
    let star = spring(seg(b, GROWS + 0.8, GROWS + 1.15));
    if star > 0.05 {
        let c = (0.0, STAR);
        let pts: Vec<(f64, f64)> = (0..10)
            .map(|i| {
                let out = if i % 2 == 0 { 30.0 } else { 13.0 } * star;
                polar(
                    c,
                    dmath::PI / 2.0 + f64::from(i) * dmath::TAU / 10.0 + 0.2 * wave(turn),
                    out,
                )
            })
            .collect();
        t.slab(&pts, GOLD).hot();
        let top = place.point((0.0, STAR * k));
        fx.glow(top, 60.0 * k, GOLD, 0.6 * star);
        fx.lit(up(foot, 150.0), GOLD, 0.9 * star, 190.0);
    }
    fx.tool(t);
    // the faster it turns the more it blurs
    let fast = seg(b, -1.2, 0.0) * (1.0 - gone);
    for (i, (h, r)) in [(96.0, 168.0), (180.0, 140.0), (262.0, 100.0)].into_iter().enumerate() {
        if fast > 0.05 {
            let a = dmath::TAU * (turn + 0.31 * i as f64);
            fx.arc3(
                up(foot, h * size),
                r * size,
                a,
                a + 2.4,
                13.0,
                mix(FIR, WHITE, 0.6),
                0.8 * fast,
            );
        }
    }
}
