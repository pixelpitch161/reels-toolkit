//! Oboe, the duck: a mallard's head on a long neck, a mallard as big as four squares, an enemy that hatches and takes the
//! Oboe for its mother, and two health bars with a string between them.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => pecking_order(fx, s, p, b),
        Slot::Lv2 => out_of_the_sky(fx, s, p, b),
        Slot::Lv3 | Slot::Low => {}
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if it.came.name == "duck" {
        sits_on_its_eggs(fx, s, it, b);
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => pecks_on(s, p, b, who),
        Slot::Lv2 | Slot::Lv3 | Slot::Low => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.name == "duck" {
        under_the_duck(s, it, b, who)
    } else {
        Body::SAME
    }
}

/// A mallard: the light, the middle and the dark of its head, its collar, its breast, and its bill from above and below.
const GREEN: [V3; 3] = [[86.0, 224.0, 138.0], [20.0, 152.0, 86.0], [10.0, 96.0, 66.0]];
const COLLAR: V3 = [250.0, 250.0, 246.0];
const BREAST: V3 = [150.0, 82.0, 46.0];
const BILL: V3 = [255.0, 208.0, 44.0];
const UNDER: V3 = [240.0, 142.0, 30.0];

/// The mallard's head round where the points of `c` are counted from: its bill open by `open`, 0 to 1, its eyes by `awake`,
/// and on `look`.
fn head(c: &mut Critter, open: f64, awake: f64, look: P3, b: f64) {
    c.ball((0.0, 0.0, 0.0), 26.0, GREEN[1])
        .patch((-6.0, 0.0, 17.0), 10.5, GREEN[0]);
    bill(c, (18.0, 0.0, -2.0), 1.0, open);
    if awake < 0.3 {
        // its lids are shut
        for side in [-1.0, 1.0] {
            c.patch((13.0, 14.0 * side, 8.0), 8.5, GREEN[0])
                .nearer(3.0)
                .bend(
                    &[
                        (9.0, 20.0 * side, 6.0),
                        (17.0, 17.5 * side, 2.5),
                        (22.0, 11.0 * side, 5.0),
                    ],
                    1.2,
                    1.2,
                    INK,
                )
                .nearer(8.0);
        }
    } else if awake < 1.0 {
        c.eyes_open((13.0, 14.0, 8.0), 7.5, look, awake);
    } else {
        c.eyes((13.0, 14.0, 8.0), 7.5, look, b);
    }
}

/// A duck's bill from its root at `p` on, flat and wide and a little up at its tip, 42 long at size 1.
fn bill(c: &mut Critter, p: P3, k: f64, open: f64) {
    let at = |a: f64, r: f64, u: f64| (p.0 + k * a, p.1 + k * r, p.2 + k * u);
    let half = |u0: f64, u1: f64, u2: f64| {
        [
            at(0.0, -9.0, u0),
            at(20.0, -9.0, u1),
            at(33.0, -14.0, u2),
            at(42.0, -8.0, u2),
            at(42.0, 8.0, u2),
            at(33.0, 14.0, u2),
            at(20.0, 9.0, u1),
            at(0.0, 9.0, u0),
        ]
    };
    c.plate(&half(-7.0, -10.0 - 9.0 * open, -10.0 - 17.0 * open), UNDER)
        .nearer(-3.0)
        .plate(&half(4.0, -3.0 + 3.0 * open, -3.0 + 6.0 * open), BILL);
}

/// Six short strokes round `at`, `b` beats after something hard has knocked there: tock.
fn tock(fx: &mut Fx, at: P3, size: f64, b: f64, seed: u32) {
    let Some(u) = after(b, 0.0, 0.4) else { return };
    let mut t = Tool::sized(Place::facing(behind(at, -30.0), dice(seed, 1)), size);
    for i in 0..6 {
        let way = f64::from(i) * dmath::TAU / 6.0;
        let (p, q) = (lerp(16.0, 44.0, eo(u)), lerp(40.0, 54.0, eo(u)));
        t.rod(
            polar((0.0, 0.0), way, p),
            polar((0.0, 0.0), way, q),
            4.5 * (1.0 - 0.7 * u),
            BILL,
        )
        .flat();
    }
    fx.tool(t);
}

/// A feather, `long` from its quill to its tip.
fn feather(fx: &mut Fx, at: P3, long: f64, roll: f64, col: V3) {
    let mut t = Tool::sized(Place::facing(at, roll), long / 30.0);
    t.slab(
        &[
            (-15.0, 0.0),
            (-6.0, 6.0),
            (6.0, 6.5),
            (15.0, 1.0),
            (6.0, -5.5),
            (-6.0, -5.0),
        ],
        col,
    )
    .rod((-20.0, 0.0), (9.0, 0.5), 1.3, mix(col, WHITE, 0.6));
    fx.tool(t);
}

/// `n` feathers that fly up out of `at`, `far` to the sides, and rock down, as `u` goes from 0 to 1.
fn feathers(fx: &mut Fx, at: P3, n: u32, far: f64, u: f64, cols: &[V3], seed: u32) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    for i in 0..n {
        let d = |k: u64| dice(seed, 100 + 10 * u64::from(i) + k);
        let way = (f64::from(i) + 0.7 * d(0)) * dmath::TAU / f64::from(n);
        let out = far * eo(1.4 * u) * (0.55 + 0.45 * d(1));
        let high = at.2 + far * (0.35 + 0.45 * d(2)) * eo(2.4 * u) - (at.2 + 0.8 * far) * ei(seg(u, 0.25, 1.0));
        let rock = wave(1.5 * u + d(3));
        let p = polar((at.0, at.1), way, out);
        let size = 24.0 + 9.0 * d(4);
        feather(
            fx,
            (p.0 + 12.0 * rock, p.1, high.max(4.0)),
            size * (1.0 - seg(u, 0.88, 1.0)),
            0.7 * rock + 3.0 * d(5),
            cols[i as usize % cols.len()],
        );
    }
}

// ---- Pecking order

/// When the head comes up out of the Oboe's ball, when it has seen whom it means, when it draws back, and when it is in again.
const OUT: f64 = -3.2;
const SEES: f64 = -1.3;
const DRAWS: f64 = -0.6;
const IN: f64 = 0.95;
/// When the bills fall off after the last one has pecked, and how long that takes.
const FALLS: f64 = 0.55;

/// Who pecks when, and whom: those who pass it on, and the last one who has nobody left.
fn pecks(p: &Played) -> impl Iterator<Item = (f64, usize, Option<usize>)> + '_ {
    let row = (p.told.iter()).filter(|t| t.name == "passes" || t.name == "itself");
    row.filter_map(|t| Some((t.b, *t.who.first()?, t.who.get(1).copied())))
}

fn pecking_order(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(&foe) = p.told("peck").and_then(|t| t.who.first()) else {
        return;
    };
    long_neck(fx, s, p, foe, b);
    // the bills that the others have got
    let last = pecks(p).map(|t| t.0).last().unwrap_or(0.0);
    let mut got = 0.0;
    for (i, (at, v, w)) in pecks(p).enumerate() {
        let (when, seed) = ((got, at, last + FALLS), p.sn + i as u32);
        match w {
            Some(w) => wears_a_bill(fx, s, (v, w), when, b, seed),
            None => pecks_itself(fx, s, v, when, b, seed),
        }
        got = at;
    }
}

/// The last one, `v`, has nobody left: the bill it gets at beat `from` comes out of its ball on a neck, with a whole duck's
/// head, looks round, and pecks its own ball at beat `at`, and once more. At beat `to` it is in again.
fn pecks_itself(fx: &mut Fx, s: &Scene, v: usize, (from, at, to): (f64, f64, f64), b: f64, seed: u32) {
    const SIZE: f64 = 0.84;
    if b < from + 0.04 || !s.there(v) {
        return;
    }
    let mid = s.mid(v);
    let side = inward(s, mid);
    let k = eo(seg(b, from + 0.04, at - 0.18)) * (1.0 - ei(seg(b, to, to + 0.35)));
    if k <= 0.02 {
        return;
    }
    let knock = |at: f64, much: f64| much * (ei(seg(b, at - 0.12, at)) - eo(seg(b, at + 0.04, at + 0.24)));
    let near = knock(at, 20.0) + knock(at + 0.42, 16.0) - 10.0 * hop(b, at - 0.3, at - 0.04);
    // its neck goes out over its head, and holds it from behind
    let root = (32.0, 24.0);
    let on = |q: (f64, f64)| along(root, q, k);
    let (skull, high) = (
        on((106.0 - near, 8.0 - 0.3 * near)),
        (headroom(s, mid) - mid.2 - 12.0).clamp(40.0, 92.0),
    );
    let (c1, c2, end) = (
        on((44.0, high)),
        on((166.0, high)),
        (skull.0 + 9.0 * k, skull.1 + 6.0 * k),
    );
    let world = |q: (f64, f64), near: f64| moved(mid, (side * q.0, near, q.1));
    let neck: Vec<(P3, f64)> = (0..=9)
        .map(|i| {
            let u = f64::from(i) / 9.0;
            let v = 1.0 - u;
            let f = |a: f64, b: f64, c: f64, d: f64| {
                v * v * v * a + 3.0 * v * v * u * b + 3.0 * v * u * u * c + u * u * u * d
            };
            let q = (f(root.0, c1.0, c2.0, end.0), f(root.1, c1.1, c2.1, end.1));
            (world(q, 14.0), 10.5)
        })
        .collect();
    fx.pipe(&neck[1..], GREEN[1], 0.3);
    fx.pipe(&[(neck[0].0, 14.5), (neck[1].0, 13.5)], COLLAR, 0.0);
    let head_at = world(skull, 14.0);
    // outward at first, then round past the viewer to its own ball
    let out = if side < 0.0 { dmath::PI } else { 0.0 };
    let round = eo(seg(b, from + 0.12, at - 0.2));
    let way = dmath::PI / 2.0 + (out - dmath::PI / 2.0) * lerp(1.0, -0.94, round);
    let mut c = Critter::new(behind(head_at, -20.0), way, SIZE * k.min(1.0));
    c.leaning(-0.3 * side * near / 20.0, 0.0);
    head(&mut c, 0.8 * hop(b, at - 0.34, at + 0.02), 1.0, mid, b);
    c.draw(fx);
    let hit = moved(mid, (side * 40.0, 16.0, 6.0));
    let over = dmath::PI - out;
    fx.blow(hit, Some(over), BILL, 0.6, (b - at) * s.beat, seed.into());
    tock(fx, hit, 0.95, b - at, seed + 9);
    tock(fx, hit, 0.7, b - at - 0.42, seed + 10);
}

/// The mallard's head on its neck out of the Oboe's ball: it looks round, sees `foe`, draws back and pecks on the big beat.
fn long_neck(fx: &mut Fx, s: &Scene, p: &Played, foe: usize, b: f64) {
    let k = eo(seg(b, OUT, OUT + 0.6)) * (1.0 - ei(seg(b, 0.55, IN)));
    if k <= 0.0 {
        return;
    }
    let (me, it) = (s.mid(p.who), s.mid(foe));
    let root = moved(me, (0.0, 0.0, 30.0));
    let (dx, dy) = (it.0 - me.0, it.1 - me.1);
    let far = dmath::hypot(dx, dy).max(1.0);
    let (ux, uy) = (dx / far, dy / far);
    // up there it looks about (in the back row beside its ball, where there is room); before the peck it goes back; on the
    // big beat its bill is on the ball
    let high = (headroom(s, me) - 40.0 - me.2).clamp(46.0, 112.0);
    let aside = seg(112.0 - high, 8.0, 50.0) * inward(s, me);
    let rest = moved(me, (72.0 * aside, 0.0, high));
    let back = moved(rest, (-46.0 * ux, -14.0 * uy, 2.0));
    // (from above onto one who stands near, level at one who is far)
    let steep = lerp(0.95, 0.25, seg(far, 100.0, 280.0));
    let (co, si) = (dmath::cos(steep), dmath::sin(steep));
    let touch = moved(it, (-34.0 * ux * co, -34.0 * uy * co, 30.0 * si + 4.0));
    let hits = moved(touch, (-54.0 * ux * co, -54.0 * uy * co, 54.0 * si));
    let bob = 5.0 * wave(b).abs() * (1.0 - seg(b, DRAWS - 0.3, DRAWS));
    let at = if b < 0.0 {
        let u = ei(seg(b, -0.24, 0.0));
        between(between(rest, back, eo(seg(b, DRAWS, -0.24))), hits, u)
    } else {
        between(hits, rest, eo(seg(b, 0.14, 0.6)))
    };
    let at = between(root, moved(at, (0.0, 0.0, bob)), k);
    // its neck: out of the ball, up, and over to the head
    let bow = dist((root.0, root.1), (at.0, at.1));
    let (c1, c2) = (
        moved(root, (-0.1 * (at.0 - root.0), 0.0, 24.0 * k + 0.22 * bow)),
        moved(between(root, at, 0.62), (0.0, 0.0, 10.0 + 0.2 * bow)),
    );
    let spot = |u: f64| {
        let v = 1.0 - u;
        let f =
            |a: f64, b: f64, c: f64, d: f64| v * v * v * a + 3.0 * v * v * u * b + 3.0 * v * u * u * c + u * u * u * d;
        (
            f(root.0, c1.0, c2.0, at.0),
            f(root.1, c1.1, c2.1, at.1),
            f(root.2, c1.2, c2.2, at.2),
        )
    };
    let long = (dmath::hypot(bow, at.2 - root.2)).max(30.0);
    let (brown, white) = ((14.0 / long).min(0.3), (30.0 / long).min(0.55));
    let tube = |a: f64, z: f64, n: u32, r: f64| -> Vec<(P3, f64)> {
        (0..=n)
            .map(|i| {
                let u = lerp(a, z, f64::from(i) / f64::from(n));
                (spot(u), k.min(1.0) * lerp(r, 12.0, u))
            })
            .collect()
    };
    fx.pipe(&tube(0.0, brown + 0.02, 2, 17.0), BREAST, 0.0);
    fx.pipe(&tube(white, 1.0, 9, 14.5), GREEN[1], 0.3);
    fx.pipe(&tube(brown, white + 0.02, 2, 18.5), COLLAR, 0.0);
    // its head: it looks left and right, then where it means, and pecks along its way on the screen
    let about = dmath::PI / 2.0 + 1.25 * wave(0.5 * (b + 3.0)) * (1.0 - seg(b, SEES - 0.4, SEES));
    let left = dx < 0.0;
    let level = if left { dmath::PI } else { 0.0 };
    let side = turned(
        about,
        if left { dmath::PI - 0.25 } else { 0.25 },
        seg(b, SEES - 0.4, SEES),
    );
    let lunge = seg(b, -0.24, -0.1) * (1.0 - seg(b, 0.2, 0.5));
    let way = turned(side, level, lunge);
    // on the page it goes from its head to what it hits
    let (px, py) = (
        touch.0 - hits.0,
        std::f64::consts::FRAC_1_SQRT_2 * ((touch.2 - hits.2) - (touch.1 - hits.1)),
    );
    let roll = if left {
        dmath::atan2(py, -px)
    } else {
        -dmath::atan2(py, px)
    };
    let mut c = Critter::new(behind(at, -14.0), way, 1.12 * k);
    c.leaning(roll * lunge, 0.0);
    let open = 0.9 * hop(b, SEES - 0.1, SEES + 0.5) + 0.5 * hop(b, -0.3, 0.02);
    head(&mut c, open, 1.0, it, b);
    c.draw(fx);
    if b >= 0.0 {
        let age = b * s.beat;
        fx.blow(
            touch,
            Some(angle((me.0, me.1), (it.0, it.1))),
            BILL,
            0.95,
            age,
            p.sn.into(),
        );
        tock(fx, touch, 1.25, b, p.sn);
        feathers(
            fx,
            touch,
            5,
            62.0,
            seg(b, 0.0, 1.3),
            &[GREEN[1], GREEN[0], COLLAR],
            p.sn,
        );
    }
}

/// How far somebody who pecks at beat 0 has gone for it: back a little, there in no time, and home again.
fn goes_for_it(b: f64) -> f64 {
    if b < 0.0 {
        -0.22 * eo(seg(b, -0.3, -0.12)) * (1.0 - seg(b, -0.12, 0.0)) + ei(seg(b, -0.12, 0.0))
    } else {
        1.0 - eo(seg(b, 0.04, 0.34))
    }
}

/// How far `v` goes over the floor to peck `w`, so that its bill gets there.
fn reach(s: &Scene, v: usize, w: usize) -> P3 {
    let (p, q) = (s.foot(v), s.foot(w));
    let far = dist(p, q).max(1.0);
    let go = (far - 118.0).max(8.0);
    (go * (q.0 - p.0) / far, go * (q.1 - p.1) / far, 0.0)
}

/// What the pecking does to `who`: the one who is pecked is thrown back a little, turns to its neighbor, goes for it and
/// comes home; the last one looks round and knocks on itself.
fn pecks_on(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let mut all = Body::SAME;
    let Some(peck) = p.told("peck") else { return all };
    let pushed = |by: usize, at: f64| {
        let (q, r) = (s.foot(by), s.foot(who));
        let (way, k) = (angle(q, r), 15.0 * hop(b, at, at + 0.3));
        Body {
            by: (k * dmath::cos(way), k * dmath::sin(way), 0.0),
            ..Body::SAME
        }
    };
    if peck.who.first() == Some(&who) {
        all = all.and(pushed(p.who, 0.0));
    }
    if who == p.who {
        // its ball gives as the head comes out, and as it strikes
        let k = 0.10 * hop(b, OUT - 0.05, OUT + 0.4) + 0.12 * hop(b, -0.24, 0.3);
        all.squash = (1.0 + 0.8 * k, 1.0 - k);
    }
    for (at, v, w) in pecks(p) {
        if w == Some(who) {
            all = all.and(pushed(v, at));
        }
        if v != who {
            continue;
        }
        let u = goes_for_it(b - at);
        if let Some(w) = w {
            let (x, y, _) = reach(s, v, w);
            let far = dmath::hypot(x, y);
            let side = if x < 0.0 { -1.0 } else { 1.0 };
            all = all.and(Body {
                by: (u * x, u * y, (0.22 * far).min(26.0) * hop(b, at - 0.12, at + 0.34)),
                roll: 24.0 * side * u,
                ..Body::SAME
            });
        } else {
            // up on its toes, and down on itself
            let k = 0.05 * hop(b, at - 0.02, at + 0.3);
            all = all.and(Body {
                by: (0.0, 0.0, 16.0 * (-u).max(0.0) / 0.22),
                squash: (1.0 + 0.9 * k, 1.0 - k),
                roll: 7.0 * wave(2.0 * (b - at)) * seg(b, at, at + 0.1) * (1.0 - seg(b, at, at + 1.0)),
                ..Body::SAME
            });
        }
    }
    all
}

/// The yellow bill on the ball of `v`, which gets it at beat `from`, pecks `w` with it at beat `at`, and loses it at beat `to`.
fn wears_a_bill(fx: &mut Fx, s: &Scene, (v, w): (usize, usize), (from, at, to): (f64, f64, f64), b: f64, seed: u32) {
    /// How big it is, and how far from the ball's middle it sits.
    const SIZE: f64 = 1.15;
    const ROOT: f64 = 33.0;
    if b < from + 0.05 || !s.there(v) {
        return;
    }
    let (mid, foot) = (s.mid(v), s.foot(v));
    let way = on_screen(foot, s.foot(w));
    let up = if dmath::cos(way) < -1e-6 { -1.0 } else { 1.0 };
    let open = hop(b, at - 0.24, at + 0.03);
    let off = b - to;
    if off > 0.0 {
        // it comes off, falls on the boards, bounces, and is gone
        let k = 1.0 - seg(off, 0.75, 0.95);
        let (x, y) = polar((0.0, 0.0), way, ROOT + 26.0 * k + 34.0 * seg(off, 0.0, 0.45));
        let high = lerp(mid.2 + y.max(-30.0), 8.0, ei(seg(off, 0.0, 0.42))) + 20.0 * hop(off, 0.42, 0.75);
        let mut t = Tool::sized(
            Place::facing((mid.0 + x, mid.1 + 20.0, high), up * 4.4 * seg(off, 0.0, 0.75)),
            SIZE * k,
        );
        side_bill(&mut t, (-24.0, 0.0), 0.0, up, 0.0);
        if k > 0.05 {
            fx.tool(t);
        }
    } else {
        let grown = spring(seg(b, from + 0.05, from + 0.32));
        let mut t = Tool::sized(Place::facing(behind(mid, -46.0), 0.0), grown);
        side_bill(&mut t, polar((0.0, 0.0), way, ROOT), way, up, open);
        fx.tool(t);
    }
    // what it knocks on
    let age = b - at;
    if age >= 0.0 {
        let (hit, over) = s.side(w, foot);
        fx.blow(hit, Some(over), BILL, 0.8, age * s.beat, seed.into());
        tock(fx, hit, 1.1, age, seed + 9);
    }
}

/// On which side of point `p` there is more of the stage: 1 on its right, -1 on its left.
fn inward(s: &Scene, p: P3) -> f64 {
    if p.0 > s.geo.whole().0 + 1.0 { -1.0 } else { 1.0 }
}

/// Which way it goes on the screen from floor point `p` to `q`: 0 to the right, a quarter turn up.
fn on_screen(p: (f64, f64), q: (f64, f64)) -> f64 {
    dmath::atan2(std::f64::consts::FRAC_1_SQRT_2 * (p.1 - q.1), q.0 - p.0)
}

/// A duck's bill in profile on a page, from its `root` toward `way`, 46 long: its upper side is up (`up` 1) or down (-1).
fn side_bill(t: &mut Tool, root: (f64, f64), way: f64, up: f64, open: f64) {
    const ABOVE: [(f64, f64); 8] = [
        (-6.0, 11.0),
        (8.0, 9.0),
        (21.0, 4.0),
        (34.0, 6.5),
        (44.0, 4.5),
        (47.0, 0.0),
        (40.0, -3.0),
        (-6.0, -4.0),
    ];
    const BELOW: [(f64, f64); 5] = [(-6.0, -2.0), (38.0, -3.0), (42.0, -7.0), (32.0, -10.0), (-6.0, -10.0)];
    const SHINE: [(f64, f64); 4] = [(2.0, 7.0), (18.0, 2.5), (18.0, -0.5), (2.0, 3.0)];
    let mut half = |pts: &[(f64, f64)], turn: f64, col: V3| {
        let (co, si) = (dmath::cos(way + up * turn), dmath::sin(way + up * turn));
        let on = |&(x, y): &(f64, f64)| (root.0 + x * co - up * y * si, root.1 + x * si + up * y * co);
        t.slab(&pts.iter().map(on).collect::<Vec<_>>(), col).flat();
    };
    half(&BELOW, -0.5 * open, UNDER);
    half(&ABOVE, 0.35 * open, BILL);
    half(&SHINE, 0.35 * open, mix(BILL, WHITE, 0.6));
}

// ---- DUCK!

/// What else it is made of: its sides, its wings, the band of blue in them, its rump, and its feet.
const FLANK: V3 = [226.0, 214.0, 200.0];
const WING: V3 = [168.0, 136.0, 112.0];
const BLUE: V3 = [58.0, 96.0, 232.0];
const RUMP: V3 = [58.0, 46.0, 56.0];
const FEET: V3 = [255.0, 126.0, 34.0];

/// The giant mallard, and how it holds itself.
struct Duck {
    /// The middle between its feet, and which way it looks.
    at: P3,
    way: f64,
    /// Its size against the usual one, and how far it is pressed flat.
    size: f64,
    flat: f64,
    /// How far its neck is out: at 0 its head lies on its breast.
    neck: f64,
    /// Its bill and its eyes, how far they are open.
    quack: f64,
    awake: f64,
    /// Its tail swings, and all of it rocks.
    wag: f64,
    rock: f64,
    /// Its wings: how far they are spread, and up or down.
    wings: (f64, f64),
    /// How far its feet hang down, and how they paddle.
    feet: f64,
    b: f64,
}

impl Duck {
    fn draw(&self, fx: &mut Fx, look: P3) {
        let (wide, high) = (1.0 + 0.2 * self.flat, 1.0 - 0.36 * self.flat);
        let p = |a: f64, r: f64, u: f64| (wide * a, wide * r, high * u);
        let mut c = Critter::new(self.at, self.way, self.size);
        c.leaning(self.rock, 0.0);
        if self.feet > 0.0 {
            for side in [-1.0, 1.0] {
                let kick = 14.0 * wave(2.0 * self.b + 0.25 * side);
                let (knee, foot) = (
                    p(2.0, 17.0 * side, 4.0),
                    p(12.0 + kick, 20.0 * side, 6.0 - 30.0 * self.feet),
                );
                c.limb(knee, foot, 4.6, 4.6, FEET).plate(
                    &[
                        (foot.0 - 4.0, foot.1 - 3.0, foot.2),
                        (foot.0 + 20.0, foot.1 - 13.0, foot.2 + 4.0),
                        (foot.0 + 24.0, foot.1, foot.2 + 4.0),
                        (foot.0 + 20.0, foot.1 + 13.0, foot.2 + 4.0),
                        (foot.0 - 4.0, foot.1 + 3.0, foot.2),
                    ],
                    FEET,
                );
            }
        }
        // its tail: a white fan with a black curl, on its dark rump
        let wag = 14.0 * self.wag;
        c.ball(p(-44.0, 0.0, 42.0), 27.0, RUMP);
        for side in [-1.0, 0.0, 1.0] {
            c.plate(
                &[
                    p(-58.0, 7.0 * side - 7.0, 46.0),
                    p(-88.0, 20.0 * side - 9.0 + wag, 66.0),
                    p(-96.0, 20.0 * side + wag, 74.0),
                    p(-88.0, 20.0 * side + 9.0 + wag, 66.0),
                    p(-58.0, 7.0 * side + 7.0, 46.0),
                ],
                COLLAR,
            );
        }
        c.bend(
            &[
                p(-62.0, 0.0, 60.0),
                p(-78.0, 0.5 * wag, 78.0),
                p(-70.0, 0.8 * wag, 90.0),
                p(-60.0, 0.8 * wag, 84.0),
            ],
            5.0,
            3.0,
            RUMP,
        );
        c.limb(p(-28.0, 0.0, 38.0), p(20.0, 0.0, 38.0), 36.0 * wide, 40.0 * wide, FLANK)
            .ball(p(31.0, 0.0, 40.0), 35.0 * wide, BREAST)
            .patch(p(50.0, 0.0, 52.0), 13.0, mix(BREAST, WHITE, 0.22));
        let (open, flap) = self.wings;
        c.wings(p(16.0, 31.0, 58.0), (80.0, 50.0), open, flap, WING);
        if open < 0.5 {
            for side in [-1.0, 1.0] {
                c.plate(
                    &[
                        p(-14.0, 40.0 * side, 44.0),
                        p(-44.0, 38.0 * side, 36.0),
                        p(-46.0, 38.0 * side, 27.0),
                        p(-16.0, 41.0 * side, 33.0),
                    ],
                    BLUE,
                )
                .nearer(9.0);
            }
        }
        // its collar, its neck and its head
        let skull = p(50.0, 0.0, lerp(86.0, 118.0, self.neck));
        c.ball(p(38.0, 0.0, 68.0), 22.0, COLLAR);
        c.bend(&[p(41.0, 0.0, 76.0), skull], 19.0, 19.0, GREEN[1]).nearer(6.0);
        c.from(skull, 0.0, lerp(0.28, 0.0, self.awake.min(1.0)));
        head(&mut c, self.quack, self.awake, look, self.b);
        c.draw(fx);
    }
}

/// The middle of the four squares it comes down on, whichever of them have boards.
fn four(s: &Scene, duck: &Told) -> Option<(f64, f64)> {
    let (q, dir) = (s.at(*duck.sq.first()?), Dir(duck.n as u8));
    let half = 0.5 * Geo::SQ;
    Some((q.0 + half * f64::from(dir.dc()), q.1 + half * f64::from(dir.dr())))
}

/// The duck, `b` beats after it has come down on `at`: it falls on the one before that, is flat, shakes itself into its place,
/// and shuts its eyes.
fn the_duck(s: &Scene, duck: &Told, at: (f64, f64), one: f64, b: f64) -> Duck {
    // (its head is on the side where it hides nobody who is under its back)
    let hides = |side: f64| {
        let foot = |&v: &usize| s.foot_at(v, one);
        let behind = |q: (f64, f64)| q.1 < at.1 && (q.0 - at.0) * side > 0.0;
        duck.who.iter().map(foot).any(behind)
    };
    let side = inward(s, up(at, 0.0));
    let side = if hides(side) && !hides(-side) { -side } else { side };
    let high = if b < 0.0 {
        let u = seg(b, -0.95, 0.0);
        560.0 * (1.0 - 0.6 * u - 0.4 * u * u)
    } else {
        0.0
    };
    let flat = if b < 0.0 {
        -0.35 * seg(b, -0.6, 0.0)
    } else {
        1.0 - spring(seg(b, 0.08, 0.8))
    };
    // wiggles its tail, twice a beat, for a beat and a half
    let shakes = wave(2.0 * b) * seg(b, 0.35, 0.6) * (1.0 - seg(b, 1.5, 1.9));
    let breath = 0.035 * wave(0.5 * b) * seg(b, 1.6, 2.2);
    Duck {
        // (nearer to the viewer than those under it, farther than those before it)
        at: behind(up((at.0 - 8.0 * side, at.1 + 40.0), high), -72.0),
        way: dmath::PI / 2.0 - 0.62 * side,
        size: 1.5,
        flat: flat - breath,
        neck: lerp(1.0, 0.0, eo(seg(b, 1.0, 1.7))),
        quack: hop(b, -0.9, 0.1) * 0.9 + 0.7 * hop(b, 0.1, 0.6),
        awake: 1.0 - seg(b, 1.3, 1.6),
        wag: shakes + 0.25 * wave(0.5 * b) * seg(b, 2.0, 2.5),
        rock: 0.07 * shakes,
        wings: if b < 0.1 {
            (1.0 - seg(b, -0.05, 0.1), flaps(b, 3.0))
        } else {
            (0.0, 0.0)
        },
        feet: 1.0 - seg(b, -0.06, 0.02),
        b,
    }
}

/// The Oboe calls it, a round shadow grows on four squares, and there it falls.
fn out_of_the_sky(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    for i in 0..3 {
        // three quacks go up to the sky
        let at = f64::from(i) - 3.1;
        if let Some(u) = after(b, at, 0.8) {
            let mut t = Tool::new(Place::facing(behind(s.mid(p.who), -20.0), 0.0));
            for k in 0..3 {
                let r = 64.0 + 24.0 * f64::from(k) + 34.0 * eo(u);
                let half = 0.36 + 0.05 * f64::from(k);
                let bow: Vec<(f64, f64)> = (0..=6)
                    .map(|j| polar((0.0, 0.0), dmath::PI * 0.5 + half * (f64::from(j) / 3.0 - 1.0), r))
                    .collect();
                if u > 0.14 * f64::from(k) && u < 0.7 + 0.12 * f64::from(k) {
                    t.taper(&bow, 4.6, 4.6, BILL).flat();
                }
            }
            fx.tool(t);
        }
    }
    let Some(duck) = p.told("duck") else { return };
    let Some(at) = four(s, duck) else { return };
    if b < 0.0 {
        let k = [-3.0, -2.0, -1.0]
            .iter()
            .map(|&t| 0.28 * eo(seg(b, t, t + 0.4)))
            .sum::<f64>()
            + 0.16 * seg(b, -0.6, 0.0);
        for (r, a) in [(1.0, 0.22), (0.88, 0.24), (0.74, 0.26)] {
            fx.floor().disc(at, 112.0 * k * r, INK, a * seg(b, -3.0, -2.6));
        }
        if b > -0.95 {
            the_duck(s, duck, at, p.one, b).draw(fx, up(at, 0.0));
        }
    }
}

/// It sits there with whoever is under it until the Oboe plays again: then it spreads its wings and is off.
fn sits_on_its_eggs(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(at) = four(s, &it.came) else { return };
    let (gone, age) = (b - it.goes, b * s.beat);
    let mut duck = the_duck(s, &it.came, at, it.from, b);
    if gone > -0.05 {
        // up: it wakes, stretches, and flaps away over the wall
        let fly = seg(gone, 0.45, 1.7);
        duck.awake = seg(gone, -0.05, 0.1);
        duck.neck = eo(seg(gone, 0.0, 0.3));
        duck.quack = 0.8 * hop(gone, 0.1, 0.6);
        duck.wings = (eo(seg(gone, 0.1, 0.45)), flaps(gone, 2.0));
        duck.feet = seg(gone, 0.45, 0.6);
        duck.flat = 0.35 * hop(gone, 0.2, 0.55);
        duck.wag = 0.0;
        let (x, y, h) = duck.at;
        duck.at = (
            x + 160.0 * fly * fly * dmath::cos(duck.way),
            y - 60.0 * fly,
            h + 700.0 * ei(fly) + 30.0 * seg(gone, 0.4, 0.6),
        );
        feathers(
            fx,
            up(at, 60.0),
            7,
            110.0,
            seg(gone, 0.4, 2.0),
            &[WING, COLLAR, FLANK],
            it.id + 3,
        );
        fx.dust(at, 120.0, seg(gone, 0.45, 1.1), it.id.into());
    }
    if gone < 1.7 {
        duck.draw(fx, up(at, 0.0));
    }
    // FLOMP
    if age < 1.0 {
        fx.blow(up(at, 24.0), None, FLANK, 1.1, age, it.id.into());
    }
    fx.shock(at, 190.0, seg(b, 0.0, 0.8), COLLAR);
    fx.dust(at, 165.0, seg(b, 0.0, 1.1), it.id.into());
    feathers(
        fx,
        up(at, 70.0),
        15,
        185.0,
        seg(b, 0.0, 2.1),
        &[WING, BREAST, COLLAR, WING, GREEN[1]],
        it.id,
    );
}

/// Whoever is under it is pressed down and sticks out at the edge; it tugs on every beat, and doesn't get out.
fn under_the_duck(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(at) = four(s, &it.came) else { return Body::SAME };
    let foot = s.foot(who);
    let (dx, dy) = (foot.0 - at.0, foot.1 - at.1);
    // (somebody who gets out or in goes the last of the way)
    let there = ((112.0 - dx.abs().max(dy.abs())) / 40.0).clamp(0.0, 1.0);
    let free = b - it.goes;
    let k = there
        * seg(b, 0.0, 0.06)
        * if free > 0.4 {
            1.0 - spring(seg(free, 0.4, 0.9))
        } else {
            1.0
        };
    if k == 0.0 {
        return Body::SAME;
    }
    let (sx, sy) = (dx.signum(), dy.signum());
    let tug = hop(b.rem_euclid(1.0), 0.0, 0.4) * seg(b, 1.0, 1.4) * (1.0 - seg(free, -0.2, 0.0));
    let by = if sy > 0.0 { (14.0, 20.0) } else { (30.0, -4.0) };
    Body {
        by: (
            (by.0 + 6.0 * tug) * sx * k,
            (by.1 * sy + 4.0 * tug * sy.max(0.0)) * k,
            0.0,
        ),
        squash: (1.0 + 0.12 * k, 1.0 - (0.24 - 0.06 * tug) * k),
        roll: 9.0 * sx * k + 5.0 * tug * sx,
        ..Body::SAME
    }
}
