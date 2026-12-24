//! Ukulele, it surfs everything: a wave that brings it back over any edge, a crab that only walks sideways, a floor of lava
//! with one rock too few, and somebody else for a surfboard.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => surfs_up(fx, s, p, b),
        Slot::Lv2 => crab_comes(fx, s, p, b),
        Slot::Lv3 => it_gets_hot(fx, s, p, b),
        Slot::Low => hang_ten(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "crab" => crab_walks(fx, s, it, b),
        "lava" => lava(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => on_the_wave(s, p, b, who),
        // (what they do to others comes with what stays)
        Slot::Lv2 | Slot::Lv3 => Body::SAME,
        Slot::Low => ridden(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "crab" => pinched(it, b, who),
        "lava" => on_hot_feet(s, it, b, who),
        _ => Body::SAME,
    }
}

/// What its things are made of.
const SEA: V3 = [34.0, 116.0, 226.0];
const DEEP: V3 = [20.0, 74.0, 172.0];
const CREST: V3 = [118.0, 208.0, 255.0];
const FOAM: V3 = [248.0, 252.0, 255.0];
const PINK: V3 = [255.0, 104.0, 172.0];
const SKIN: V3 = [255.0, 150.0, 164.0];
const SHELL: V3 = [236.0, 54.0, 44.0];
const DARK: V3 = [170.0, 26.0, 34.0];
const GLOW: V3 = [255.0, 74.0, 10.0];
const EMBER: V3 = [255.0, 140.0, 30.0];
const HOT: V3 = [255.0, 220.0, 84.0];
const CRUST: V3 = [50.0, 22.0, 30.0];
const STONE: V3 = [134.0, 132.0, 146.0];

/// The way that number `n` stands for: right, to the crowd, left, to the wall, and the ones between.
fn way_of(n: f64) -> (f64, f64) {
    let a = n * dmath::PI / 4.0;
    (dmath::cos(a), dmath::sin(a))
}

/// `p` and `far` along `way`, on the floor.
fn on_by(p: (f64, f64), way: (f64, f64), far: f64) -> (f64, f64) {
    (p.0 + way.0 * far, p.1 + way.1 * far)
}

/// What takes a ball whose foot is at `from` to `to`.
fn from_to(from: (f64, f64), to: P3) -> P3 {
    (to.0 - from.0, to.1 - from.1, to.2)
}

// ---- its board, its feet and its waves

/// Its board, pink with a white stripe, its middle at `at` and its nose toward `dir`.
fn board(fx: &mut Fx, at: P3, dir: P3, size: f64) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::axis(at, dir), size);
    let edge = |k: f64| -> Vec<(f64, f64)> {
        let half = [(80.0, 0.0), (62.0, 11.0), (26.0, 18.0), (-26.0, 18.0), (-62.0, 11.0)];
        let back = half.iter().rev().map(|&(x, y)| (x, -y));
        let all = half.iter().copied().chain([(-70.0, 5.0), (-70.0, -5.0)]).chain(back);
        all.map(|(x, y)| (k * x, k * y)).collect()
    };
    t.slab(&edge(1.0), PINK)
        .rod((-60.0, 0.0), (62.0, 0.0), 3.4, WHITE)
        .flat()
        .slab(
            &[(80.0, 0.0), (62.0, 11.0), (50.0, 13.6), (50.0, -13.6), (62.0, -11.0)],
            HOT,
        )
        .flat();
    fx.tool(t);
}

/// Two bare pink feet on short legs, with all their toes: they stand on `at`, the toes toward the viewer, each lifted by
/// `lift`.
fn feet(fx: &mut Fx, at: P3, roll: f64, size: f64, lift: (f64, f64)) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), size);
    for (side, lift) in [(-1.0, lift.0), (1.0, lift.1)] {
        let x = 29.0 * side;
        t.rod((0.5 * x, 56.0), (x - 4.0 * side, 26.0 + lift), 8.0, SKIN).slab(
            &[
                (-13.0, 30.0),
                (9.0, 30.0),
                (20.0, 14.0),
                (27.0, -2.0),
                (-20.0, -4.0),
                (-17.0, 14.0),
            ]
            .map(|(out, y)| (x + side * out, y + lift)),
            SKIN,
        );
        for (out, down, r) in [
            (-14.0, 6.0, 10.4),
            (1.6, 8.0, 7.6),
            (13.2, 6.4, 6.6),
            (22.6, 2.6, 5.8),
            (30.0, -3.0, 5.0),
        ] {
            // (every toe with a rim of its own)
            let toe = (x + side * out, -down + lift);
            t.dot(toe, r + 2.0, INK)
                .flat()
                .dot(toe, r, SKIN)
                .flat()
                .rod(toe, (toe.0 - 0.18 * side * out, toe.1 + 1.5 * r), 0.72 * r, SKIN)
                .flat();
        }
        t.oval((x - 14.6 * side, -7.0 + lift), 5.6, 4.6, [255.0, 226.0, 230.0])
            .flat();
    }
    fx.tool(t);
}

/// A fat blue wave with white foam at floor point `at` that goes `way`, `size` of its size, standing `k` (0 to 1) high.
fn breaker(fx: &mut Fx, at: P3, way: (f64, f64), size: f64, k: f64, b: f64) {
    if k < 0.04 || size < 0.05 {
        return;
    }
    let sideways = way.0.abs() > 0.5;
    let sx = if way.0 < 0.0 { -1.0 } else { 1.0 };
    let on = |pts: &[(f64, f64)]| -> Vec<(f64, f64)> { pts.iter().map(|&(x, y)| (sx * x, y * k)).collect() };
    let mut t = Tool::sized(Place::facing(at, 0.0), size);
    let foam: &[(f64, f64, f64)] = if sideways {
        t.slab(
            &on(&[
                (-122.0, -8.0),
                (-98.0, 20.0),
                (-70.0, 56.0),
                (-36.0, 86.0),
                (4.0, 100.0),
                (38.0, 95.0),
                (60.0, 78.0),
                (68.0, 54.0),
                (60.0, 42.0),
                (50.0, 54.0),
                (36.0, 60.0),
                (22.0, 54.0),
                (14.0, 38.0),
                (14.0, 18.0),
                (26.0, -8.0),
            ]),
            SEA,
        )
        .slab(
            &on(&[
                (-52.0, -8.0),
                (-40.0, 22.0),
                (-18.0, 52.0),
                (8.0, 68.0),
                (24.0, 62.0),
                (12.0, 48.0),
                (4.0, 22.0),
                (12.0, -8.0),
            ]),
            DEEP,
        )
        .flat()
        .taper(
            &on(&[(-92.0, 10.0), (-62.0, 46.0), (-28.0, 74.0), (8.0, 86.0), (38.0, 80.0)]),
            4.0,
            4.0,
            CREST,
        )
        .flat();
        &[
            (-66.0, 60.0, 9.0),
            (-42.0, 82.0, 11.0),
            (-12.0, 98.0, 13.0),
            (20.0, 102.0, 15.0),
            (50.0, 92.0, 15.0),
            (68.0, 72.0, 13.0),
            (66.0, 50.0, 9.0),
            (34.0, 0.0, 12.0),
            (16.0, -4.0, 10.0),
            (-60.0, -4.0, 9.0),
            (-104.0, -2.0, 10.0),
            (-24.0, -5.0, 9.0),
        ]
    } else {
        t.slab(
            &on(&[
                (-96.0, -8.0),
                (-90.0, 34.0),
                (-66.0, 68.0),
                (-30.0, 88.0),
                (10.0, 92.0),
                (50.0, 80.0),
                (80.0, 50.0),
                (94.0, -8.0),
            ]),
            SEA,
        );
        for x in [-52.0, -14.0, 26.0, 62.0] {
            t.taper(&on(&[(x, 4.0), (0.94 * x, 34.0), (0.84 * x, 62.0)]), 4.4, 3.0, CREST)
                .flat();
        }
        &[
            (-86.0, 46.0, 10.0),
            (-66.0, 70.0, 13.0),
            (-38.0, 86.0, 14.0),
            (-6.0, 93.0, 15.0),
            (26.0, 90.0, 15.0),
            (56.0, 78.0, 13.0),
            (80.0, 54.0, 11.0),
            (-80.0, -4.0, 10.0),
            (-42.0, -6.0, 11.0),
            (0.0, -4.0, 12.0),
            (42.0, -6.0, 11.0),
            (80.0, -4.0, 10.0),
        ]
    };
    for (i, &(x, y, r)) in foam.iter().enumerate() {
        let r = r * (1.0 + 0.16 * wave(1.3 * b + 0.23 * i as f64)) * (0.4 + 0.6 * k);
        t.dot((sx * x, y * k), r, FOAM).flat();
    }
    fx.tool(t);
}

/// Water that has come over the floor round `at` and runs off through the cracks between the squares, `u` (0 to 1) of that.
fn runs_off(fx: &mut Fx, s: &Scene, at: (f64, f64), r: f64, u: f64) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    let sheet = 1.0 - eo(seg(u, 0.1, 0.55));
    let wide = r * (0.5 + 0.5 * eo(seg(u, 0.0, 0.2)));
    if sheet > 0.02 {
        for k in 0..5u32 {
            let a = f64::from(k) * dmath::TAU / 5.0 + 0.6;
            let c = polar(at, a, 0.45 * wide);
            if s.geo.holds(c) {
                fx.floor()
                    .ellipse(c, 0.55 * wide * sheet, 0.4 * wide * sheet, DEEP, 0.7);
            }
        }
        fx.floor()
            .ellipse(at, 0.7 * wide * sheet, 0.55 * wide * sheet, SEA, 0.75);
    }
    // what is left of it stands in the cracks
    let left = 1.0 - ei(seg(u, 0.45, 1.0));
    let (c0, r0) = s.geo.square_at(at);
    for dc in -1..=1 {
        for dr in -1..=1 {
            let (c, r) = (c0 + dc, r0 + dr);
            if !s.geo.on(c, r) {
                continue;
            }
            let (x, y, w, h) = s.geo.sq_rect(f64::from(c), f64::from(r), 0.0);
            // (its upper and its left side, and the others only where nothing comes after them)
            let sides = [
                (true, (x, y), (x + w, y)),
                (true, (x, y), (x, y + h)),
                (dr == 1 || !s.geo.on(c, r + 1), (x, y + h), (x + w, y + h)),
                (dc == 1 || !s.geo.on(c + 1, r), (x + w, y), (x + w, y + h)),
            ];
            for (_, p, q) in sides.into_iter().filter(|side| side.0) {
                fx.floor().line(p, q, 10.0 * left, SEA, 0.9 * left);
                fx.light().line(p, q, 3.0 * left, CREST, 0.22 * left);
            }
        }
    }
}

// ---- Surf's up

/// When it jumps off and when it is under; when it is on top of its wave.
const JUMPS: (f64, f64) = (-1.5, -0.95);
const UP: f64 = -0.78;
/// How far from the foe its wave is when the board's nose hits.
const NOSE: f64 = 112.0;
/// How high it stands on it.
const HIGH: f64 = 82.0;

/// How far from its square it goes under: at the sides the picture ends right behind the stage.
fn far_out(out: (f64, f64)) -> f64 {
    if out.0.abs() > 0.5 { 74.0 } else { 116.0 }
}

/// A place on the floor, or a way over it.
type Foot = (f64, f64);

/// The way back in: where the wave is at beat `b` (on the floor), the way it goes, and how high it stands.
fn wave_at(s: &Scene, p: &Played, b: f64) -> Option<(Foot, Foot, f64)> {
    let t = p.told("wave")?;
    let (over, foe) = (s.at(t.sq[0]), *t.who.first()?);
    let way = way_of(t.n);
    let hit = s.foot_at(foe, p.one);
    let ends = on_by(hit, way, -NOSE);
    let far = (over.0 - hit.0) * way.0 + (over.1 - hit.1) * way.1;
    let from = on_by(hit, way, far - 92.0);
    let u = seg(b, -0.6, 0.0);
    let on = along(from, ends, u * u * (1.6 - 0.6 * u));
    let k = spring(seg(b, -1.35, -0.75)) * (1.0 - ei(seg(b, 0.06, 0.5)));
    Some((on_by(on, way, 70.0 * eo(seg(b, 0.0, 0.5))), way, k))
}

fn surfs_up(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let (Some(off), Some(t)) = (p.told("off"), p.told("wave")) else {
        return;
    };
    let out = way_of(off.n);
    let start = s.at(off.sq[0]);
    // with its board under its arm, and off
    if b < JUMPS.1 {
        let k = spring(seg(b, -3.6, -3.2));
        let fly = seg(b, JUMPS.0, JUMPS.1);
        let mid = s.mid(p.who);
        let lean = lerp(1.25, -0.35, fly);
        let dir = (
            dmath::cos(lean) * if out.0 < -0.1 { -1.0 } else { 1.0 },
            0.0,
            dmath::sin(lean),
        );
        let at = moved(behind(mid, -30.0), (26.0 * (1.0 - fly), 0.0, -8.0 - 26.0 * fly));
        board(fx, at, dir, 0.9 * k * (1.0 - 0.3 * fly));
    }
    let sea = on_by(start, out, far_out(out));
    if let Some(u) = after(b, JUMPS.1 - 0.06, 0.8) {
        // plop
        let at = up(sea, 0.0);
        fx.splash(at, u * 0.8 * s.beat, 0.55, 22, 330.0, CREST, u64::from(p.sn));
        fx.splash(at, u * 0.8 * s.beat, 0.5, 12, 240.0, FOAM, u64::from(p.sn) + 5);
        fx.ring3(at, 20.0 + 60.0 * eo(u), 11.0, FOAM, 1.0 - u);
    }
    // and somewhere else it comes up again
    let Some((at, way, k)) = wave_at(s, p, b) else { return };
    let foe = t.who[0];
    if k > 0.0 {
        breaker(fx, up(at, 0.0), way, 1.0, k, b);
        if s.geo.holds(at) {
            fx.floor().ellipse(at, 90.0, 46.0, SEA, 0.5 * k);
        }
        // (foam that it throws forward)
        if (-0.6..0.0).contains(&b) {
            for i in 0..5u32 {
                let d = dice(p.sn, u64::from(i));
                let u = (2.4 * b + d).rem_euclid(1.0);
                let q = on_by(at, way, 40.0 + 70.0 * u);
                fx.puff(
                    up((q.0, q.1 + 40.0 * (d - 0.5)), 16.0 + 50.0 * u * (1.0 - u)),
                    16.0,
                    FOAM,
                    0.2 + 0.7 * u,
                    u64::from(i),
                );
            }
        }
    }
    let stands = 1.0 - ei(seg(b, 0.5, 0.95));
    if b >= UP && stands > 0.0 {
        let foot = s.foot(p.who);
        let h = (s.mid(p.who).2 - MID).max(4.0);
        let tilt = -0.12 + 0.4 * hop(b, -0.12, 0.5) + 0.06 * wave(1.6 * b);
        let nose = on_by((foot.0, foot.1 + 8.0), way, 14.0);
        board(fx, up(nose, h + 2.0), (way.0, way.1, tilt), stands);
    }
    let hits = s.mid_at(foe, p.one);
    let ang = angle((0.0, 0.0), way);
    let at = up(polar((hits.0, hits.1), ang, -0.8 * MID), hits.2 + 6.0);
    let age = b * s.beat;
    fx.blow(at, Some(ang), SEA, 1.15, age, u64::from(p.sn));
    fx.splash(at, age, 0.8, 26, 420.0, CREST, u64::from(p.sn) + 9);
    fx.splash(at, age, 0.7, 14, 320.0, FOAM, u64::from(p.sn) + 19);
    runs_off(fx, s, (hits.0, hits.1), 170.0, seg(b, 0.02, 1.7));
}

/// It is gone, and then it rides in; and whoever gets the nose of its board gets wet, too.
fn on_the_wave(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let (Some(off), Some(t)) = (p.told("off"), p.told("wave")) else {
        return Body::SAME;
    };
    if who != p.who {
        if t.who.first() != Some(&who) || b < 0.0 {
            return Body::SAME;
        }
        let (x, y) = way_of(t.n);
        let far = 26.0 * hop(b, 0.0, 0.8);
        return Body {
            by: (x * far, y * far, 46.0 * hop(b, 0.0, 0.55)),
            roll: 24.0 * if x < 0.0 { -1.0 } else { 1.0 } * hop(b, 0.0, 0.8),
            tint: dyed(s.color(who), CREST, 0.35 * there(b, 0.0, 1.2, 0.3)),
            ..Body::SAME
        };
    }
    let (start, ends) = (s.at(off.sq[0]), s.at(t.sq[1]));
    let out = way_of(off.n);
    if b < JUMPS.0 {
        return Body::SAME;
    }
    if b < JUMPS.1 {
        let u = seg(b, JUMPS.0, JUMPS.1);
        let fly = Throw::new(up(start, 0.0), up(on_by(start, out, far_out(out)), -70.0), 110.0);
        return Body {
            by: from_to(start, fly.at(u)),
            roll: 60.0 * u * if out.0 < -0.1 { -1.0 } else { 1.0 },
            scale: 1.0 - 0.25 * u,
            ring: 0.0,
            ..Body::SAME
        };
    }
    if b < UP {
        // (as small as can be: its shadow would be left behind)
        return Body {
            scale: 0.02,
            ..Body::HIDDEN
        };
    }
    let Some((at, way, k)) = wave_at(s, p, b.min(0.0)) else {
        return Body::SAME;
    };
    let on = up(on_by(at, way, 4.0), HIGH * k);
    let foot = if b < 0.0 {
        from_to(ends, on)
    } else {
        // it hops off beside its foe
        from_to(ends, Throw::new(on, up(ends, 0.0), 46.0).at(seg(b, 0.05, 0.6)))
    };
    let lean = if way.0 < 0.0 { -1.0 } else { 1.0 };
    Body {
        by: foot,
        roll: lean * (8.0 * wave(1.4 * b) - 12.0 * there(b, UP, 0.1, 0.15) + 14.0 * hop(b, 0.0, 0.5)),
        squash: (1.0 + 0.16 * hop(b, 0.56, 0.86), 1.0 - 0.2 * hop(b, 0.56, 0.86)),
        ring: seg(b, 0.4, 0.7),
        ..Body::SAME
    }
}

// ---- CRAB WALK

/// How a claw hangs on an arm: its hinge at `at`, turned by `ang` (0: upright), `open` (0 to 1), on the `side` where its big
/// jaw is.
fn claw(t: &mut Tool, at: (f64, f64), ang: f64, open: f64, side: f64, size: f64) {
    let jaw = |pts: &[(f64, f64)], turn: f64| -> Vec<(f64, f64)> {
        let (c, s) = (dmath::cos(ang + turn), dmath::sin(ang + turn));
        pts.iter()
            .map(|&(x, y)| {
                let (x, y) = (x * side * size, y * size);
                (at.0 + c * x - s * y, at.1 + s * x + c * y)
            })
            .collect()
    };
    let wide = 0.55 * open * side;
    let big = [
        (-5.0, -4.0),
        (-15.0, 8.0),
        (-18.0, 24.0),
        (-11.0, 40.0),
        (3.0, 48.0),
        (-1.0, 32.0),
        (0.0, 18.0),
        (7.0, 6.0),
    ];
    let thin = [
        (-2.0, -4.0),
        (0.0, 10.0),
        (6.0, 24.0),
        (6.0, 40.0),
        (17.0, 28.0),
        (18.0, 12.0),
        (10.0, -2.0),
    ];
    t.slab(&jaw(&thin, -wide), DARK)
        .slab(&jaw(&big, wide), SHELL)
        .dot(at, 7.0 * size, SHELL);
}

/// How a crab is.
#[derive(Clone, Copy)]
struct Crab {
    /// How far its legs are in their walk, in steps.
    walks: f64,
    /// How far its two claws are open, 0 to 1.
    open: (f64, f64),
    /// How high it holds them, 0 to 1.
    up: (f64, f64),
    /// Where it looks, -1 to 1.
    looks: f64,
}

/// The big red crab with its googly eyes on stalks, its feet at `at`, leaning by `roll`.
fn crab(fx: &mut Fx, at: P3, roll: f64, size: f64, c: Crab) {
    if size < 0.05 {
        return;
    }
    let mut t = Tool::sized(Place::facing(at, roll), size);
    for side in [-1.0, 1.0] {
        for i in 0..3u32 {
            let k = f64::from(i);
            let steps = wave(c.walks + 0.33 * k + 0.25 * side);
            let (x, y) = (52.0 + 9.0 * k + 7.0 * steps, 5.0 * steps.max(0.0) + 7.0 * (2.0 - k));
            t.taper(
                &[
                    (side * 26.0, 26.0),
                    (side * (46.0 + 4.0 * k), 34.0 - 5.0 * k + y * 0.4),
                    (side * x, y - 4.0),
                ],
                5.6,
                3.6,
                DARK,
            );
        }
    }
    let bob = 2.6 * wave(2.0 * c.walks);
    for (side, open, high) in [(-1.0, c.open.0, c.up.0), (1.0, c.open.1, c.up.1)] {
        let elbow = (side * 62.0, lerp(30.0, 52.0, high) + bob);
        let hand = (side * lerp(74.0, 62.0, high), lerp(24.0, 80.0, high) + bob);
        t.taper(&[(side * 34.0, 38.0 + bob), elbow, hand], 7.6, 6.4, SHELL);
        claw(&mut t, hand, side * lerp(-1.5, 0.12, high), open, side, 1.0);
    }
    for side in [-1.0, 1.0] {
        t.rod((side * 13.0, 50.0 + bob), (side * 17.0, 74.0 + bob), 4.4, SHELL);
    }
    t.oval((0.0, 34.0 + bob), 45.0, 27.0, SHELL)
        .oval((-6.0, 46.0 + bob), 26.0, 9.0, [255.0, 128.0, 104.0])
        .flat()
        .taper(
            &[(-14.0, 27.0 + bob), (0.0, 21.0 + bob), (14.0, 27.0 + bob)],
            2.6,
            2.6,
            INK,
        )
        .flat();
    for side in [-1.0, 1.0] {
        t.dot((side * 18.0, 84.0 + bob), 13.0, WHITE)
            .dot((side * 18.0 + 5.0 * c.looks, 83.0 + bob), 6.4, INK)
            .flat();
    }
    fx.tool(t);
}

/// How far before a ball the crab walks, so that it is seen.
const BEFORE: f64 = 44.0;

/// Where it leaps out of the sea and dives back into it: before the stage, below square `(x, y)`.
fn the_sea(s: &Scene, at: (f64, f64)) -> (f64, f64) {
    (at.0, s.geo.front() + 46.0)
}

/// Where it hangs on `foe` by one claw.
fn on_its_side(s: &Scene, foe: usize) -> P3 {
    moved(behind(s.mid(foe), -36.0), (34.0, 0.0, -26.0))
}

/// It looks over the edge of the stage: its eyes on beat -3, its claws on beat -2, and then it leaps onto its foe.
fn crab_comes(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("crab") else { return };
    let (Some(&foe), Some(&q)) = (t.who.first(), t.sq.first()) else {
        return;
    };
    let edge = the_sea(s, s.at(q));
    const LEAPS: f64 = -0.78;
    if b >= 0.0 {
        return;
    }
    if b < LEAPS {
        let ups = spring(seg(b, -2.2, -1.9));
        let ducks = eo(seg(b, -1.15, LEAPS));
        let high = 66.0 * spring(seg(b, -3.2, -2.85)) + 62.0 * ups - 74.0 * ducks;
        let snip = |b: f64| ups * (0.5 + 0.5 * wave(b));
        if high > 1.0 {
            let c = Crab {
                walks: 0.0,
                open: (snip(2.0 * b), snip(2.0 * b + 0.5)),
                up: (ups, ups),
                looks: wave(0.5 * b),
            };
            crab(fx, up(edge, high - 128.0), 0.05 * wave(b), 1.0, c);
        }
        return;
    }
    let u = seg(b, LEAPS, 0.0);
    let fly = Throw::new(up(edge, -30.0), on_its_side(s, foe), 170.0).in_view(s, 60.0);
    fx.trail(&fly.trail(u, 0.3), 40.0, CREST, 0.4);
    fx.splash(
        up(edge, 0.0),
        (b - LEAPS) * s.beat,
        0.6,
        18,
        330.0,
        CREST,
        u64::from(p.sn),
    );
    let c = Crab {
        walks: 6.0 * b,
        open: (1.0, 1.0),
        up: (1.0, 1.0),
        looks: 0.0,
    };
    crab(fx, fly.at(u), 0.5 * (1.0 - u) * wave(b), 1.0, c);
}

/// How far it walks on past square `q` while somebody stands there: it would hide that one.
fn aside(s: &Scene, q: (f64, f64)) -> f64 {
    let near = (0..8).filter(|&v| s.there(v)).map(|v| dist(s.foot(v), q));
    48.0 * (1.0 - seg(near.fold(f64::MAX, f64::min), 30.0, 90.0))
}

fn crab_walks(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let (foe, first) = (it.came.who.first().copied(), s.at(it.came.sq[0]));
    if b < 0.0 {
        return;
    }
    let down = (first.0, first.1 + BEFORE);
    let hangs = foe.map_or(up(down, 0.0), |f| on_its_side(s, f));
    // where it has walked since
    let (mut at, mut stood, mut walks) = (down, down, 0.0);
    let mut looks = if it.came.n == 4.0 { -1.0 } else { 1.0 };
    for t in it.all("step").filter(|t| t.b - 0.12 <= b) {
        let q = s.at(t.sq[0]);
        let ahead = if t.n == 4.0 { -1.0 } else { 1.0 };
        let to = (q.0 + ahead * aside(s, q), q.1 + BEFORE);
        let u = seg(b, t.b - 0.12, t.b + 0.5);
        at = along(stood, to, 0.35 * eo(u) + 0.65 * u);
        stood = to;
        if u < 1.0 {
            walks = 3.0 * u;
        }
        looks = ahead;
    }
    let mut roll = 0.0;
    let mut spot = up(at, 0.0);
    let (mut open, mut ups) = ((0.35 + 0.3 * wave(b), 0.35 + 0.3 * wave(b + 0.5)), (1.0, 1.0));
    if b < 0.95 {
        // it hangs on by one claw, then lets go
        let u = seg(b, 0.55, 0.95);
        spot = if u > 0.0 {
            Throw::new(hangs, up(down, 0.0), 24.0).at(u)
        } else {
            hangs
        };
        roll = (0.32 * wave(1.6 * b) + 0.2) * (1.0 - u);
        open.0 = 0.0;
        walks = 2.0 * b;
    }
    for t in it.all("pinch") {
        let k = hop(b, t.b - 0.25, t.b + 0.75);
        if k > 0.0 {
            spot.2 += 22.0 * k;
            open = (if b < t.b { 1.0 } else { 0.0 }, if b < t.b { 1.0 } else { 0.0 });
        }
        if b < t.b {
            ups = (1.0, 1.0);
        }
    }
    // back into the sea
    let gone = it.out(b, 1.3);
    if gone > 0.0 {
        let u = seg(gone, 0.15, 0.7);
        let sea = the_sea(s, at);
        if u >= 1.0 {
            fx.splash(
                up(sea, 0.0),
                (gone - 0.7) * 1.3 * s.beat,
                0.5,
                20,
                320.0,
                CREST,
                u64::from(it.id),
            );
            return;
        }
        spot = Throw::new(up(at, 0.0), up(sea, -60.0), 130.0).at(u);
        roll = -dmath::TAU * u;
        walks = 5.0 * u;
        open = (1.0, 1.0);
    }
    let c = Crab {
        walks,
        open,
        up: ups,
        looks,
    };
    crab(fx, spot, roll, 1.0, c);
    for t in it.all("pinch") {
        let Some(&who) = t.who.first() else { continue };
        clack(fx, s, who, b - t.b, u64::from(it.id) + 3);
    }
    if let Some(who) = foe {
        let mid = s.mid_at(who, s.t - b * s.beat);
        fx.blow(
            moved(mid, (20.0, 0.0, 10.0)),
            None,
            SHELL,
            1.0,
            b * s.beat,
            u64::from(it.id),
        );
    }
}

/// A red claw on somebody's bottom, `b` beats after it shut.
fn clack(fx: &mut Fx, s: &Scene, who: usize, b: f64, seed: u64) {
    if !(-0.02..1.7).contains(&b) {
        return;
    }
    let mid = s.mid(who);
    let at = moved(behind(mid, -34.0), (6.0, 0.0, -0.9 * MID));
    let mut t = Tool::sized(
        Place::facing(at, 0.14 * wave(2.6 * b)),
        1.15 * (1.0 - ei(seg(b, 1.3, 1.7))),
    );
    claw(&mut t, (0.0, -34.0), 0.0, 0.05, 1.0, 1.0);
    fx.tool(t);
    fx.blow(at, None, SHELL, 0.8, b * s.beat, seed);
}

/// Whoever it pinches hops into the air.
fn pinched(it: &Stay, b: f64, who: usize) -> Body {
    let mut body = Body::SAME;
    if it.came.who.first() == Some(&who) {
        body = body.and(Body {
            by: (0.0, 0.0, 40.0 * hop(b, 0.0, 0.5) + 14.0 * hop(b, 0.5, 0.8)),
            roll: 12.0 * wave(2.5 * b) * there(b, 0.0, 1.0, 0.2),
            ..Body::SAME
        });
    }
    for t in it.all("pinch").filter(|t| t.who.first() == Some(&who)) {
        let k = hop(b, t.b, t.b + 0.95);
        body = body.and(Body {
            by: (0.0, 0.0, 96.0 * k),
            roll: 16.0 * k * wave(3.0 * b),
            squash: (1.0 - 0.1 * k, 1.0 + 0.16 * k),
            ..Body::SAME
        });
    }
    body
}

// ---- FLOOR IS LAVA

/// A corner of the net of cracks, moved a little so that no line is straight; those at the edge of the stage stay.
fn corner(s: &Scene, c: i32, r: i32) -> (f64, f64) {
    let (x, y, _, _) = s.geo.sq_rect(f64::from(c), f64::from(r), 0.0);
    let inside = [(0, 0), (-1, 0), (0, -1), (-1, -1)]
        .iter()
        .all(|&(a, b)| s.geo.on(c + a, r + b));
    if !inside {
        return (x, y);
    }
    let d = |k: u64| dice(71, 97 * (c + 40) as u64 + 13 * (r + 40) as u64 + 1000 * k) - 0.5;
    (x + 50.0 * d(1), y + 50.0 * d(2))
}

/// The corners of the plate of crust that floats on square `(c, r)`, `k` (0 to 1) of its size: cut off, with bent sides.
fn plate(s: &Scene, c: i32, r: i32, k: f64) -> Vec<(f64, f64)> {
    let d = |k: u64| dice(72, 97 * (c + 40) as u64 + 13 * (r + 40) as u64 + 1000 * k) - 0.5;
    let four = [(c, r), (c + 1, r), (c + 1, r + 1), (c, r + 1)].map(|(c, r)| corner(s, c, r));
    let sum = four.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
    let mid = (0.25 * sum.0, 0.25 * sum.1);
    let mut pts = Vec::with_capacity(12);
    for i in 0..4 {
        let (p, q, n) = (four[i], four[(i + 1) % 4], 2 * i as u64);
        let (x, y) = along(p, q, 0.5);
        pts.push(along(mid, along(p, q, 0.16), k));
        pts.push(along(mid, (x + 20.0 * d(n + 1), y + 20.0 * d(n + 2)), k));
        pts.push(along(mid, along(p, q, 0.84), k));
    }
    pts
}

/// The stage as few strips: for every row, what lies side by side in it (left, top, width, height).
fn strips(s: &Scene) -> Vec<(f64, f64, f64, f64)> {
    let mut all: Vec<(f64, f64, f64, f64)> = Vec::new();
    let mut squares: Vec<(i32, i32)> = s.geo.squares().collect();
    squares.sort_unstable_by_key(|&(c, r)| (r, c));
    for (c, r) in squares {
        let (x, y, w, h) = s.geo.sq_rect(f64::from(c), f64::from(r), 0.0);
        match all.last_mut() {
            Some(last) if (last.1 - y).abs() < 1.0 && (last.0 + last.2 - x).abs() < 1.0 => last.2 += w,
            _ => all.push((x, y, w, h)),
        }
    }
    all
}

/// The cracks that glow on the beats before, along the sides of all the squares and through some of them: `hot` (0 to 1) is
/// how wide they are.
fn it_cracks(fx: &mut Fx, s: &Scene, hot: f64) {
    for (c, r) in s.geo.squares() {
        let (a, far) = (corner(s, c, r), corner(s, c + 1, r + 1));
        for q in [corner(s, c + 1, r), corner(s, c, r + 1)] {
            fx.floor().line(a, q, 15.0 * hot, EMBER, 1.0);
        }
        if dice(76, (c * 9 + r * 5) as u64) < 0.6 {
            fx.floor().line(a, far, 9.0 * hot, EMBER, 1.0);
        }
    }
}

/// The lava, `there` (0 to 1) of it: `hot` (1, or 0 when it has gone black) is how much it glows between the plates of its
/// crust.
fn burning_floor(fx: &mut Fx, s: &Scene, rocks: &[Sq], hot: f64, there: f64, b: f64) {
    for (x, y, w, h) in strips(s) {
        fx.floor().rect(x, y, w, h, mix(CRUST, GLOW, hot), there);
        fx.light().rect(x, y, w, h, GLOW, 0.12 * hot * there);
    }
    if hot < 0.03 {
        return;
    }
    let squares: Vec<(i32, i32)> = s.geo.squares().collect();
    let many = squares.len() > 40;
    let rock = |c: i32, r: i32| rocks.iter().any(|q| (i32::from(q.c), i32::from(q.r)) == (c, r));
    for (c, r) in squares {
        let d = dice(73, (31 * (c + 9) + 7 * (r + 9)) as u64);
        let k = 0.81 + 0.035 * wave(0.4 * b + d);
        let pts = plate(s, c, r, k);
        fx.floor().poly(&plate(s, c, r, k + 0.07), mix(CRUST, HOT, hot), there);
        fx.floor().poly(&pts, CRUST, there);
        if !many {
            // (cracked right through)
            let (a, z) = if d > 0.5 { (pts[0], pts[6]) } else { (pts[3], pts[9]) };
            let (x, y) = along(a, z, 0.42);
            let (bx, by) = (7.0 + 12.0 * d, 8.0 - 10.0 * d);
            let crack = [a, (x + bx, y - 4.0 + by), z, (x + bx - 5.0, y + 5.0 + by)];
            fx.floor().poly(&crack, mix(CRUST, EMBER, hot), there);
        }
        // here and there it bubbles
        let at = corner(s, c, r);
        let at = (at.0 + 16.0 * (d - 0.5), at.1 + 14.0);
        let few = if many { 0.84 } else { 0.66 };
        if there < 1.0 || hot < 0.5 || rock(c, r) || d < few || !s.geo.holds(at) {
            continue;
        }
        let u = (0.42 * b + 7.0 * d).rem_euclid(1.0);
        let (grows, pops) = (seg(u, 0.0, 0.6), seg(u, 0.6, 1.0));
        if pops <= 0.0 {
            let r = 24.0 * grows;
            fx.floor().disc(at, r + 3.0, [150.0, 40.0, 16.0], 1.0);
            fx.floor().disc(at, r, [255.0, 150.0, 36.0], 1.0);
            fx.light().disc((at.0 - 0.3 * r, at.1 - 0.35 * r), 0.32 * r, HOT, 0.9);
        } else {
            fx.light().ring(at, 23.0 + 20.0 * pops, 8.0 * (1.0 - pops), HOT, 0.9);
        }
    }
}

/// A grey rock that looks out of the lava round `at`, `k` (0 to 1) of it.
fn rock(fx: &mut Fx, at: (f64, f64), k: f64) {
    if k < 0.04 {
        return;
    }
    let mut t = Tool::sized(
        Place::facing(up((at.0, at.1 - 4.0), -14.0 + 14.0 * k), 0.0),
        0.4 + 0.6 * k,
    );
    t.slab(
        &[
            (-54.0, -30.0),
            (-52.0, -6.0),
            (-40.0, 14.0),
            (-16.0, 24.0),
            (14.0, 25.0),
            (38.0, 17.0),
            (54.0, -2.0),
            (52.0, -30.0),
            (22.0, -40.0),
            (-24.0, -40.0),
        ],
        STONE,
    )
    .slab(
        &[
            (-44.0, 2.0),
            (-34.0, 14.0),
            (-14.0, 22.0),
            (14.0, 23.0),
            (34.0, 15.0),
            (44.0, 2.0),
            (18.0, -9.0),
            (-20.0, -9.0),
        ],
        [190.0, 188.0, 200.0],
    )
    .flat()
    .taper(
        &[(-20.0, -10.0), (-26.0, -22.0), (-18.0, -34.0)],
        2.6,
        2.0,
        [84.0, 80.0, 94.0],
    )
    .flat()
    .taper(&[(22.0, -10.0), (30.0, -24.0)], 2.6, 2.0, [84.0, 80.0, 94.0])
    .flat();
    fx.tool(t);
}

/// It gets hot under everybody's feet on the beats before.
fn it_gets_hot(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = p.told("lava") else { return };
    if b < 0.0 {
        let on = |at: f64| eo(seg(b, at, at + 0.3));
        let hot = 0.25 * on(-3.1) + 0.25 * on(-2.1) + 0.25 * on(-1.1) + 0.5 * ei(seg(b, -0.5, 0.0));
        it_cracks(fx, s, hot);
        for q in &t.sq {
            rock(fx, s.at(*q), 0.4 * spring(seg(b, -1.0, -0.6)));
        }
    }
}

/// How high somebody on a rock stands.
const ON_ROCK: f64 = 20.0;

/// Whether `who` stands on one of the rocks.
fn is_safe(s: &Scene, it: &Stay, who: usize) -> bool {
    let foot = s.foot(who);
    it.came.sq.iter().any(|&q| dist(s.at(q), foot) < 40.0)
}

/// Whether `who` is on the side of whose lava it is.
fn at_home(s: &Scene, it: &Stay, who: usize) -> bool {
    s.ring(who) == s.ring(it.by)
}

fn lava(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if b < 0.0 {
        return;
    }
    let gone = it.out(b, 1.6);
    let hot = 1.0 - eo(seg(gone, 0.0, 0.45));
    let black = 1.0 - ei(seg(gone, 0.35, 1.0));
    burning_floor(fx, s, &it.came.sq, hot, black, b);
    for q in &it.came.sq {
        rock(
            fx,
            s.at(*q),
            (0.4 + 0.6 * spring(seg(b, 0.0, 0.35))) * (1.0 - ei(seg(gone, 0.5, 1.0))),
        );
    }
    let (x, y) = (0.5 * (s.geo.x0 + s.geo.x1()), 0.5 * (s.geo.y0 + s.geo.front()));
    fx.lit(up((x, y), 30.0), GLOW, 0.5 * hot, 420.0);
    if b < 0.7 {
        fx.flash(up((x, y), 40.0), GLOW, 2.2, 460.0, b * s.beat);
        for (i, (c, r)) in s.geo.squares().enumerate().filter(|(i, _)| i % 4 == 1) {
            let at = s.geo.ball_at(f64::from(c), f64::from(r));
            fx.embers(
                up(at, 6.0),
                -dmath::PI / 2.0,
                b * s.beat,
                0.7,
                4,
                330.0,
                HOT,
                i as u64 + u64::from(it.id),
            );
        }
    }
    if gone > 0.0 {
        // it hisses
        for (i, (c, r)) in s.geo.squares().enumerate().filter(|(i, _)| i % 3 == 0) {
            let u = seg(gone, 0.02 * (i % 7) as f64, 0.75 + 0.03 * (i % 7) as f64);
            if u > 0.0 && u < 1.0 {
                let at = s.geo.ball_at(f64::from(c), f64::from(r));
                fx.puff(up(at, 20.0 + 80.0 * u), 44.0, SMOKE, u, i as u64);
            }
        }
        return;
    }
    for who in 0..8 {
        if !s.there(who) {
            continue;
        }
        let foot = s.foot(who);
        if at_home(s, it, who) {
            // a little board for everybody at home: whoever goes somewhere surfs there, the nose first
            let k = spring(seg(b, 0.0, 0.3));
            let h = (s.mid(who).2 - MID).max(0.0);
            let [was, soon] = [-0.6, 0.4].map(|d| s.foot_at(who, s.t + d * s.beat));
            let goes = dmath::atan2(soon.1 - was.1, soon.0 - was.0);
            let a = lerp(0.12, goes, seg(dist(was, soon), 12.0, 70.0));
            board(
                fx,
                up((foot.0, foot.1 + 10.0), h - 1.0),
                (dmath::cos(a), dmath::sin(a), 0.05 * wave(0.5 * b + 0.3 * who as f64)),
                0.72 * k,
            );
        } else if !is_safe(s, it, who) {
            // and smoke from the bottoms of the others
            let mid = s.mid(who);
            for i in 0..3u32 {
                let u = (0.9 * b + f64::from(i) / 3.0).rem_euclid(1.0);
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                let at = moved(mid, (side * (14.0 + 12.0 * u), 12.0, -34.0 + 74.0 * u));
                fx.puff(at, 15.0, SOOT, u, u64::from(i) + 9 * who as u64);
            }
        }
    }
    for (i, t) in it.all("burns").enumerate() {
        let u = b - t.b;
        if !(0.0..0.9).contains(&u) {
            continue;
        }
        let at = s.at(t.sq[0]);
        fx.blow(
            up((at.0, at.1 + 22.0), 12.0),
            None,
            FIRE,
            0.62,
            u * s.beat,
            i as u64 + u64::from(it.id),
        );
        for k in 0..4u32 {
            let way = f64::from(k) * dmath::TAU / 4.0 + 0.4;
            fx.embers(
                up(at, 10.0),
                way,
                u * s.beat,
                0.5,
                4,
                260.0,
                HOT,
                u64::from(k) + 7 * i as u64,
            );
        }
    }
}

/// Everybody jumps when it gets hot; in their turn they hop from beat to beat, on a rock they are still, and at home they
/// float on their boards.
fn on_hot_feet(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if b < 0.0 {
        return Body::SAME;
    }
    let left = 1.0 - seg(b, it.goes, it.goes + 0.7);
    if at_home(s, it, who) {
        let k = spring(seg(b, 0.0, 0.3)) * left;
        let u = 0.5 * b + 0.3 * who as f64;
        return Body {
            by: (0.0, 0.0, k * (13.0 + 3.0 * wave(u))),
            roll: 5.0 * k * wave(u + 0.2),
            ..Body::SAME
        };
    }
    let first = hop(b, 0.0, 0.85);
    let mut body = Body {
        by: (0.0, 0.0, 104.0 * first),
        roll: 18.0 * first * wave(2.4 * b),
        squash: (1.0 - 0.1 * first, 1.0 + 0.14 * first),
        tint: dyed(s.color(who), FIRE, 0.3 * there(b, 0.0, 1.6, 0.3)),
        ..Body::SAME
    };
    let burnt = |t: &&Told| t.who.first() == Some(&who);
    for t in it.all("burns").filter(burnt) {
        let k = hop(b, t.b, t.b + 0.82);
        body = body.and(Body {
            by: (0.0, 0.0, 54.0 * k),
            roll: 13.0 * k * wave(2.0 * b),
            tint: dyed(s.color(who), FIRE, 0.35 * k),
            ..Body::SAME
        });
    }
    if is_safe(s, it, who) {
        let k = left;
        let holds = 1.0 + 0.5 * wave(4.0 * b);
        return body.and(Body {
            by: (1.6 * k * wave(5.0 * b), 0.0, ON_ROCK * k),
            squash: (1.0 + 0.05 * k * holds, 1.0 - 0.05 * k * holds),
            ..Body::SAME
        });
    }
    if b > 0.85 {
        // (ow, ow)
        let k = left * dmath::sin(dmath::PI * (2.0 * b).rem_euclid(1.0));
        body = body.and(Body {
            by: (0.0, 0.0, 9.0 * k),
            roll: 5.0 * left * wave(b),
            ..Body::SAME
        });
    }
    body
}

// ---- HANG TEN

/// When its feet land on its foe, and when the ride is over.
const FROM: f64 = -1.9;
const UNTIL: f64 = -0.35;
/// How high it stands on its feet.
const LEGS: f64 = 32.0;
/// How high the wave lifts who it rides on.
const LIFT: f64 = 56.0;

/// Where the ride is after `u` (0 to 1) of its way over `pts`, and which way it goes there: round every corner, and with a
/// swing to both sides.
fn swings(pts: &[(f64, f64)], u: f64) -> ((f64, f64), (f64, f64)) {
    let on = |u: f64| {
        let parts = [-0.07, -0.035, 0.0, 0.035, 0.07]
            .map(|d| along_path(pts, (u + d * bump(u.clamp(0.0, 1.0))).clamp(0.0, 1.0)).0);
        let n = parts.len() as f64;
        let mid = (
            parts.iter().map(|p| p.0).sum::<f64>() / n,
            parts.iter().map(|p| p.1).sum::<f64>() / n,
        );
        let (_, ang) = along_path(pts, u.clamp(0.0, 1.0));
        polar(
            mid,
            ang + dmath::PI / 2.0,
            24.0 * wave(1.5 * u) * bump(u.clamp(0.0, 1.0)),
        )
    };
    let (p, q) = (on(u - 0.02), on(u + 0.02));
    let far = dist(p, q).max(1e-6);
    (on(u), ((q.0 - p.0) / far, (q.1 - p.1) / far))
}

/// The squares of the ride, from under its foe to where that one is parked.
fn way_over(s: &Scene, p: &Played) -> Option<Vec<(f64, f64)>> {
    let t = p.told("ride")?;
    let n = t.sq.len().checked_sub(1)?;
    Some(t.sq[..n].iter().map(|&q| s.at(q)).collect())
}

/// How its foe is at beat `b`: where its foot is, and how far it has turned (degrees).
fn foe_at(s: &Scene, pts: &[(f64, f64)], b: f64) -> (P3, f64) {
    let u = seg(b, FROM, UNTIL);
    let (at, way) = swings(pts, u);
    // (as high as it can without going behind the ribbon, the one on top of it too)
    let room = (headroom(s, up(at, 0.0)) - 3.4 * MID - LEGS - LIFT).clamp(0.0, 110.0);
    let lifted = LIFT * eo(seg(b, FROM, FROM + 0.35));
    let side = if pts.last().map_or(0.0, |z| z.0 - pts[0].0) < 0.0 {
        -1.0
    } else {
        1.0
    };
    if b < UNTIL {
        let lean = 13.0 * way.0 * bump(u) + 9.0 * wave(1.5 * u + 0.25) * bump(u);
        return (up(at, lifted + 6.0 * wave(2.0 * b) * bump(u)), lean);
    }
    let v = seg(b, UNTIL, 0.0);
    let h = lerp(LIFT, 0.0, v * v) + 4.0 * room * v * (1.0 - v);
    let back = seg(b, 0.95, 1.45);
    let h = if b > 0.0 { 34.0 * bump(back) } else { h };
    (up(at, h), side * (180.0 * ei(seg(v, 0.1, 1.0)) + 180.0 * eo(back)))
}

/// How flat its foe is at beat `b`, 0 to 1.
fn flat_at(b: f64) -> f64 {
    if b < 0.0 {
        0.0
    } else {
        (1.0 - 0.3 * eo(seg(b, 0.1, 0.5))) * (1.0 - eo(seg(b, 0.95, 1.2)))
    }
}

fn hang_ten(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(pts) = way_over(s, p) else { return };
    let Some(foe) = p.told("ride").and_then(|t| t.who.first().copied()) else {
        return;
    };
    // the sky goes orange, and the sun goes down behind the stage
    let dusk = there(b, -3.4, 1.9, 0.9);
    if dusk > 0.0 {
        let (x, y) = (0.5 * (s.geo.x0 + s.geo.x1()), 0.5 * (s.geo.y0 + s.geo.front()));
        fx.pool((x, y), 560.0, [255.0, 128.0, 40.0], 0.55 * dusk);
        fx.lit(up((x, y + 80.0), 120.0), [255.0, 140.0, 60.0], 0.9 * dusk, 520.0);
        let set = (x, s.geo.y0 + 60.0 * (1.0 - dusk));
        for (r, col) in [
            (196.0, [214.0, 40.0, 82.0]),
            (164.0, [240.0, 78.0, 54.0]),
            (130.0, [248.0, 130.0, 40.0]),
            (92.0, [255.0, 196.0, 64.0]),
        ] {
            fx.floor().ellipse(set, r * dusk, 0.74 * r * dusk, col, 0.9);
        }
        for i in 0..4 {
            // (its light on the water)
            let k = f64::from(i);
            let (y, half) = (
                s.geo.y0 + 72.0 + 26.0 * k,
                150.0 - 34.0 * k + 12.0 * wave(0.6 * b + 0.3 * k),
            );
            fx.floor()
                .line((x - half, y), (x + half, y), 7.0, [255.0, 96.0, 92.0], 0.85 * dusk);
        }
    }
    let (at, _) = foe_at(s, &pts, b);
    let u = seg(b, FROM, UNTIL);
    let (_, way) = swings(&pts, u);
    // the wave below them, and its foam all along the way
    let rises = eo(seg(b, FROM - 0.05, FROM + 0.35)) * (1.0 - eo(seg(b, UNTIL, 0.05)));
    let wet = there(b, FROM, 1.4, 0.5);
    if wet > 0.0 {
        let n = 14;
        let spots: Vec<(f64, f64)> = (0..=n)
            .map(|i| swings(&pts, u * f64::from(i) / f64::from(n)).0)
            .collect();
        for (w, col, a) in [(74.0, FOAM, 0.85), (58.0, SEA, 0.9), (20.0, CREST, 0.7)] {
            for q in spots.windows(2).filter(|q| s.geo.holds(q[0]) && s.geo.holds(q[1])) {
                fx.floor().line(q[0], q[1], w * wet, col, a * wet);
            }
        }
    }
    if rises > 0.0 {
        let face = if way.0.abs() > 0.4 {
            (way.0.signum(), 0.0)
        } else {
            (0.0, way.1)
        };
        let foot = on_by((at.0, at.1), way, 12.0);
        breaker(fx, behind(up(foot, 0.0), -26.0), face, 0.98, 0.92 * rises, b);
        if (FROM..0.0).contains(&b) {
            for i in 0..6u32 {
                let d = dice(p.sn, u64::from(i));
                let u = (2.2 * b + d).rem_euclid(1.0);
                let q = on_by((at.0, at.1), way, 30.0 - 120.0 * u);
                fx.puff(
                    up((q.0, q.1 + 70.0 * (d - 0.5)), 14.0 + 90.0 * u * (1.0 - u)),
                    19.0,
                    FOAM,
                    0.15 + 0.8 * u,
                    u64::from(i),
                );
            }
        }
    }
    // ten toes
    let shows = spring(seg(b, -2.05, -1.85)) * (1.0 - ei(seg(b, 0.3, 0.5)));
    if shows > 0.0 && s.there(foe) {
        let mid = s.mid(p.who);
        let walks = there(b, -0.7, 0.0, 0.1);
        let lift = (
            9.0 * walks * wave(3.0 * b).max(0.0),
            9.0 * walks * wave(3.0 * b + 0.5).max(0.0),
        );
        let slides = 16.0 * seg(b, -0.6, 0.0);
        let at = moved(mid, (0.0, 0.0, -MID - LEGS - 6.0 - slides));
        feet(fx, behind(at, -44.0), 0.08 * wave(1.5 * b), shows, lift);
    }
    for t in p.all("over") {
        let Some(&v) = t.who.first() else { continue };
        let mid = s.mid_at(v, p.one + t.b * s.beat);
        let age = (b - t.b) * s.beat;
        fx.blow(mid, None, CREST, 0.95, age, u64::from(p.sn) + v as u64);
        fx.splash(mid, age, 0.6, 16, 360.0, FOAM, u64::from(p.sn) + 31 * v as u64);
    }
    // nose first into the floor
    let Some(&end) = pts.last() else { return };
    let age = b * s.beat;
    let hits = up(end, 12.0);
    fx.blow(hits, None, PINK, 1.7, age, u64::from(p.sn) + 77);
    fx.splash(hits, age, 0.95, 40, 520.0, CREST, u64::from(p.sn) + 78);
    fx.splash(hits, age, 0.85, 22, 400.0, FOAM, u64::from(p.sn) + 79);
    fx.shock(end, 240.0, seg(b, 0.0, 0.9), CREST);
    fx.scorch(end, 62.0, 0.9 * there(b, 0.0, 2.6, 0.3), u64::from(p.sn));
    runs_off(fx, s, end, 210.0, seg(b, 0.02, 1.9));
}

/// The one it rides on, itself on top, and the others, who fall like pins.
fn ridden(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let (Some(t), Some(pts)) = (p.told("ride"), way_over(s, p)) else {
        return Body::SAME;
    };
    if let Some(hit) = p.all("over").find(|o| o.who.first() == Some(&who)) {
        let u = seg(b, hit.b, hit.b + 1.35);
        if u <= 0.0 || u >= 1.0 {
            return Body::SAME;
        }
        let side = if who.is_multiple_of(2) { 1.0 } else { -1.0 };
        return Body {
            by: (34.0 * side * bump(u), 0.0, 170.0 * u * (1.0 - u) * 2.6),
            roll: side * 720.0 * eo(u),
            ring: 1.0 - 0.7 * bump(u),
            ..Body::SAME
        };
    }
    let lands = p.told("lands").map(|l| (s.at(l.sq[0]), s.at(l.sq[1])));
    let started = b >= FROM;
    let (foe, roll) = foe_at(s, &pts, b);
    let base = |mine: (f64, f64), z: (f64, f64)| if started { z } else { mine };
    if t.who.first() == Some(&who) {
        let Some((z, _)) = lands else { return Body::SAME };
        if b < FROM {
            let k = hop(b, FROM - 0.1, FROM + 0.1);
            return Body {
                squash: (1.0 + 0.2 * k, 1.0 - 0.24 * k),
                ..Body::SAME
            };
        }
        if b > 1.5 {
            return Body::SAME;
        }
        let k = flat_at(b);
        return Body {
            by: from_to(base(pts[0], z), foe),
            roll,
            squash: (1.0 + 0.42 * k, 1.0 - 0.5 * k),
            ring: if b < 0.0 { 0.0 } else { 1.0 },
            ..Body::SAME
        };
    }
    if who != p.who {
        return Body::SAME;
    }
    let (Some((_, z)), Some(&jumps)) = (lands, t.sq.last()) else {
        return Body::SAME;
    };
    let start = s.at(jumps);
    let ball = 2.0 * MID;
    if b < -2.4 || b > 0.95 {
        return Body::SAME;
    }
    if b < FROM {
        let to = up(pts[0], ball - 4.0 + LEGS);
        let fly = Throw::new(up(start, 0.0), to, 90.0).at(seg(b, -2.4, FROM));
        return Body {
            by: from_to(start, fly),
            ring: 0.0,
            ..Body::SAME
        };
    }
    // (over the middle of its foe, however flat that one is)
    let on = up((foe.0, foe.1), foe.2 + (ball - 4.0) * (1.0 - 0.5 * flat_at(b)) + LEGS);
    let off = seg(b, 0.35, 0.85);
    let foot = if off > 0.0 {
        Throw::new(on, up(z, 0.0), 70.0).at(off)
    } else {
        on
    };
    Body {
        by: from_to(z, foot),
        roll: 11.0 * wave(1.3 * b) * there(b, FROM, -0.1, 0.2) + 360.0 * eo(off),
        ring: off,
        ..Body::SAME
    }
}
