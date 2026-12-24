//! Oboe, the duck: a mallard's head on a long neck, a mallard as big as four squares, an enemy that hatches and takes the
//! Oboe for its mother, and two health bars with a string between them.

use bf_picture::dive::tricks::*;

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => pecking_order(fx, s, p, b),
        Slot::Lv2 => out_of_the_sky(fx, s, p, b),
        Slot::Lv3 => lays_an_egg(fx, s, p, b),
        Slot::Low => tune_up(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if it.came.name == "duck" {
        sits_on_its_eggs(fx, s, it, b);
    } else {
        duckling(fx, s, it, b);
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => pecks_on(s, p, b, who),
        Slot::Lv3 if who == p.who => lays(b),
        Slot::Low => in_tune(p, b, who),
        Slot::Lv2 | Slot::Lv3 => Body::SAME,
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.name == "duck" {
        under_the_duck(s, it, b, who)
    } else {
        loves_its_mother(s, it, b, who)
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

// ---- MOTHER DUCK

/// An egg: its shell, the shell in the shade, and its speckles. A duckling: its fluff, the light of it, and its bill.
const SHELL: V3 = [252.0, 244.0, 222.0];
const DIM: V3 = [222.0, 200.0, 184.0];
const SPECK: V3 = [104.0, 164.0, 156.0];
const FLUFF: V3 = [255.0, 224.0, 84.0];
const DOWN: V3 = [255.0, 246.0, 178.0];
const BABY_BILL: V3 = [255.0, 142.0, 40.0];

/// When the egg comes out of the top of the Oboe, when it sets off, when its shell cracks, and when it bursts.
const LAID: f64 = -2.6;
const FLIES: f64 = -1.15;
const CRACKS: f64 = 0.2;
const HATCHES: f64 = 0.62;

/// The Oboe presses, and there it is.
fn lays(b: f64) -> Body {
    let k = 0.2 * hop(b, -3.3, LAID) - 0.14 * hop(b, LAID, LAID + 0.5) + 0.16 * hop(b, FLIES - 0.25, FLIES + 0.2);
    Body {
        squash: (1.0 + 0.8 * k, 1.0 - k),
        ..Body::SAME
    }
}

/// The line of an egg 124 high and 100 wide round its middle, from its right side over its top and round.
fn egg_line() -> Vec<(f64, f64)> {
    (0..28)
        .map(|i| {
            let a = f64::from(i) * dmath::TAU / 28.0;
            let (x, y) = (dmath::cos(a), dmath::sin(a));
            (50.0 * x * (1.0 - 0.17 * y), 62.0 * y)
        })
        .collect()
}

/// The zigzag of its crack, from left to right.
const ZIGZAG: [(f64, f64); 9] = [
    (-50.0, 6.0),
    (-37.0, 17.0),
    (-25.0, 3.0),
    (-12.0, 16.0),
    (0.0, 2.0),
    (13.0, 16.0),
    (25.0, 3.0),
    (37.0, 17.0),
    (50.0, 6.0),
];

/// Its upper half (`top`) or its lower one, along the crack, on the page of `t`.
fn half_a_shell(t: &mut Tool, top: bool) {
    let round = egg_line();
    let mut pts: Vec<(f64, f64)> = if top {
        round[1..14].to_vec()
    } else {
        round[15..].to_vec()
    };
    if top {
        pts.extend(ZIGZAG);
    } else {
        pts.extend(ZIGZAG.iter().rev());
    }
    let lit: Vec<(f64, f64)> = pts
        .iter()
        .map(|&(x, y)| (0.86 * x - 4.0, if top { y - 3.0 } else { 0.86 * y - 1.0 }))
        .collect();
    t.slab(&pts, DIM).slab(&pts, DIM).flat().slab(&lit, SHELL).flat();
    let specks: &[(f64, f64, f64)] = if top {
        &[
            (-22.0, 30.0, 6.5),
            (6.0, 44.0, 5.0),
            (24.0, 28.0, 7.0),
            (-2.0, 25.0, 4.5),
        ]
    } else {
        &[
            (-30.0, -10.0, 6.0),
            (-8.0, -24.0, 7.5),
            (20.0, -12.0, 6.0),
            (10.0, -42.0, 5.0),
            (-22.0, -40.0, 4.5),
            (36.0, -22.0, 4.5),
        ]
    };
    for &(x, y, r) in specks {
        t.oval((x, y), 1.15 * r, r, SPECK).flat();
    }
}

/// The whole egg with its middle at `at`, cracked `crack` of the way round.
fn egg(fx: &mut Fx, at: P3, size: f64, roll: f64, (wide, high): (f64, f64), crack: f64) {
    let place = Place::facing(at, roll);
    let mut t = Tool::sized(place, size);
    let to = |(x, y): (f64, f64)| (x * wide, (y + 62.0) * high - 62.0);
    // (its light comes from the upper left, whichever way it lies)
    let (lx, ly) = polar((0.0, 0.0), 2.3 + roll, 8.5);
    let line = |k: f64, x: f64, y: f64| -> Vec<(f64, f64)> {
        egg_line().into_iter().map(|q| to((k * q.0 + x, k * q.1 + y))).collect()
    };
    t.slab(&line(1.0, 0.0, 0.0), DIM)
        .slab(&line(1.0, 0.0, 0.0), DIM)
        .flat()
        .slab(&line(0.85, lx, ly), SHELL)
        .flat()
        .slab(&line(0.2, 3.4 * lx, 3.4 * ly), WHITE)
        .flat();
    for (x, y, r) in [
        (-22.0, 30.0, 6.5),
        (6.0, 44.0, 5.0),
        (24.0, 24.0, 7.0),
        (-34.0, -2.0, 6.0),
        (-6.0, -20.0, 7.5),
        (22.0, -10.0, 6.0),
        (12.0, -42.0, 5.0),
        (-22.0, -38.0, 4.5),
        (0.0, 14.0, 4.5),
    ] {
        t.oval(to((x, y)), 1.15 * r, r, SPECK).flat();
    }
    let n = crack * 8.0;
    for i in 0..8 {
        let u = (n - i as f64).clamp(0.0, 1.0);
        if u > 0.0 {
            let (p, q) = (to(ZIGZAG[i]), to(ZIGZAG[i + 1]));
            t.rod(p, along(p, q, u), 2.6, INK).flat();
        }
    }
    fx.tool(t);
}

/// It comes out of the top of the Oboe, rocks there, and flies over to the enemy, bigger and bigger, down over its ball.
fn lays_an_egg(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    const SMALL: f64 = 0.5;
    let Some(laid) = p.told("egg") else { return };
    let Some(&foe) = laid.who.first() else { return };
    if b < LAID {
        return;
    }
    if b < 0.0 {
        let nest = |at: f64| {
            let (x, y, h) = s.mid_at(p.who, p.one + at * s.beat);
            (x, y, h + MID + 62.0 * SMALL)
        };
        let out = spring(seg(b, LAID, LAID + 0.5));
        let u = seg(b, FLIES, 0.0);
        if u <= 0.0 {
            let (x, y, h) = nest(b);
            egg(
                fx,
                (x, y, h - 40.0 * (1.0 - out)),
                SMALL * out.max(0.2),
                0.16 * wave(b),
                (1.0, 1.0),
                0.0,
            );
        } else {
            let to = s.mid(foe);
            let fly = Throw::new(nest(FLIES), (to.0, to.1 + 6.0, to.2 + 14.0), 190.0).in_view(s, 60.0);
            let size = lerp(SMALL, 1.06, eo(1.3 * u));
            let turn = dmath::TAU * u * if to.0 < fly.from.0 { -1.0 } else { 1.0 };
            egg(
                fx,
                behind(fly.at(ei(u) * 0.5 + 0.5 * u), -44.0 * u),
                size,
                turn,
                (1.0, 1.0),
                0.0,
            );
        }
    }
    if b >= 0.0 {
        let (x, y, h) = s.mid(foe);
        fx.blow((x, y + 20.0, h + 40.0), None, SHELL, 1.05, b * s.beat, p.sn.into());
        if p.told("duckling").is_none() {
            // (nobody is left to hatch: the shell bursts)
            let q = s.at(laid.sq[0]);
            shards(fx, up(q, MID), b, p.sn);
        }
    }
}

/// Bits of the lower half of the shell fall away to all sides, `b` beats after it has burst.
fn shards(fx: &mut Fx, at: P3, b: f64, seed: u32) {
    let Some(u) = after(b, 0.0, 1.0) else { return };
    for i in 0..6 {
        let d = |k: u64| dice(seed, 300 + 10 * i + k);
        let way = (i as f64 + 0.6 * d(0)) * dmath::TAU / 6.0;
        let p = polar((at.0, at.1), way, 30.0 + 62.0 * eo(u) * (0.7 + 0.5 * d(1)));
        let h = 26.0 + 74.0 * u * (1.0 - u) * (0.7 + 0.8 * d(2)) - 20.0 * u;
        let size = (1.0 + 0.4 * d(3)) * (1.0 - seg(u, 0.75, 1.0));
        let mut t = Tool::sized(Place::facing(up(p, h), 5.0 * u * (d(4) - 0.5) + way), size);
        let bit = [
            (-16.0, -10.0),
            (-13.0, 7.0),
            (-4.0, 13.0),
            (4.0, 6.0),
            (13.0, 11.0),
            (17.0, -6.0),
            (2.0, -14.0),
        ];
        t.slab(&bit, SHELL)
            .slab(&bit, SHELL)
            .flat()
            .oval((-3.0, -1.0), 4.6, 4.0, SPECK)
            .flat();
        fx.tool(t);
    }
}

/// A red heart that rises from `at`, `u` through its life.
fn heart(fx: &mut Fx, at: P3, size: f64, u: f64) {
    let line: Vec<(f64, f64)> = (0..22)
        .map(|i| {
            let a = f64::from(i) * dmath::TAU / 22.0;
            let (x, y) = (dmath::sin(a), dmath::cos(a));
            (
                16.0 * x * x * x,
                13.0 * y - 5.0 * (2.0 * y * y - 1.0) - 2.0 * y * (4.0 * y * y - 3.0),
            )
        })
        .collect();
    let k = spring(seg(u, 0.0, 0.3)) * (1.0 - ei(seg(u, 0.75, 1.0)));
    let mut t = Tool::sized(
        Place::facing(
            up((at.0 + 6.0 * wave(1.2 * u), at.1), at.2 + 34.0 * u),
            0.15 * wave(1.2 * u),
        ),
        size * k,
    );
    t.slab(&line, [240.0, 48.0, 84.0])
        .oval((-7.0, 6.0), 3.6, 2.8, [255.0, 190.0, 206.0])
        .flat();
    if k > 0.05 {
        fx.tool(t);
    }
}

/// When it nestles up to its mother, in beats after it came, if it gets there.
fn cuddles(it: &Stay) -> Option<f64> {
    it.all("cuddles").next().map(|t| t.b)
}

/// When its fluff blows off: a little after it has gone, so that one sees it cuddle.
fn blows_off(it: &Stay) -> f64 {
    it.goes
        + if cuddles(it).is_some_and(|c| it.goes - c < 0.6) {
            0.65
        } else {
            0.05
        }
}

/// How far it is to its mother's side, 0 to 1.
fn nestles(it: &Stay, b: f64) -> f64 {
    let Some(at) = cuddles(it) else { return 0.0 };
    let off = blows_off(it);
    eo(seg(b, at - 0.2, at + 0.12)) * (1.0 - eo(seg(b, off + 0.05, off + 0.4)))
}

/// The enemy in its egg, and then in its fluff: it rocks as it walks, and on the beats while it waits; and it leans against
/// its mother, who gives a little.
fn loves_its_mother(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(&on) = it.came.who.first() else {
        return Body::SAME;
    };
    if who != on && who != it.by {
        return Body::SAME;
    }
    let near = nestles(it, b);
    let (p, q) = (s.foot(on), s.foot(it.by));
    let (far, way) = (dist(p, q), angle(p, q));
    if who == it.by {
        let k = near * 5.0;
        return Body {
            by: (k * dmath::cos(way), k * dmath::sin(way), 0.0),
            roll: 5.0 * near * (q.0 - p.0).signum(),
            ..Body::SAME
        };
    }
    if b < HATCHES {
        let press = 0.25 * hop(b, 0.0, 0.3);
        return Body {
            squash: (1.0 + 0.5 * press, 1.0 - press),
            roll: rocks(b).to_degrees(),
            ..Body::SAME
        };
    }
    let k = 1.0 - seg(b, blows_off(it), blows_off(it) + 0.3);
    // (it goes twice a square, left and right)
    let walk = waddles(it, b);
    let idle = 1.0 - walk;
    let sway = walk * 17.0 * wave(b) + idle * (1.0 - near) * 6.0 * wave(0.5 * b);
    let go = near * (far - 80.0).clamp(0.0, 64.0);
    let snug = near * 3.0 * wave(2.0 * b);
    let bar = seg(b, HATCHES, HATCHES + 0.01) * (1.0 - seg(b, blows_off(it) + 0.49, blows_off(it) + 0.5));
    Body {
        bar: 1.0 - bar,
        by: (
            go * dmath::cos(way),
            go * dmath::sin(way),
            k * idle * (1.0 - near) * 7.0 * wave(0.5 * b).abs(),
        ),
        roll: k * sway + near * 15.0 * (q.0 - p.0).signum() + snug,
        ..Body::SAME
    }
}

/// How it rocks in its egg before it hatches, radians.
fn rocks(b: f64) -> f64 {
    0.2 * wave(2.6 * b) * seg(b, 0.06, 0.2) * (1.0 - seg(b, HATCHES - 0.1, HATCHES))
}

/// Whether it is on its way now, 0 to 1.
fn waddles(it: &Stay, b: f64) -> f64 {
    let Some(at) = it.all("waddles").next().map(|t| t.b) else {
        return 0.0;
    };
    let to = cuddles(it)
        .or_else(|| it.all("peeps").next().map(|t| t.b))
        .unwrap_or(at + 3.0);
    seg(b, at - 0.8, at - 0.6) * (1.0 - seg(b, to - 0.4, to - 0.2))
}

/// The egg over the enemy, and what hatches out of it: yellow fluff round its ball, two orange feet, and a duckling's head
/// with half the shell on it, which looks at nobody but the Oboe.
fn duckling(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&who) = it.came.who.first() else { return };
    if !s.there(who) {
        return;
    }
    let (mid, foot, mum) = (s.mid(who), s.foot(who), s.mid(it.by));
    let seed = it.id * 7;
    if b < HATCHES {
        let flat = 0.2 * hop(b, 0.0, 0.3);
        let at = behind((mid.0, mid.1, mid.2 + 14.0), -44.0);
        egg(
            fx,
            at,
            1.06,
            rocks(b),
            (1.0 + 0.6 * flat, 1.0 - flat),
            eo(seg(b, CRACKS, HATCHES - 0.06)),
        );
        return;
    }
    let out = b - HATCHES;
    shards(fx, mid, out, seed);
    if let Some(u) = after(out, 0.0, 0.5) {
        fx.ring3((mid.0, mid.1, 40.0), 44.0 + 50.0 * eo(u), 8.0, FLUFF, 1.0 - u);
    }
    let off = b - blows_off(it);
    let grown = spring(seg(out, 0.0, 0.5));
    let k = grown * (1.0 - ei(seg(off, 0.0, 0.18)));
    if off > 0.0 {
        // the fluff is off, and the hat falls
        let age = off * s.beat;
        cloud(fx, mid, 78.0, 10, FLUFF, seg(off, 0.0, 1.0), seed + 1);
        feathers(fx, mid, 9, 84.0, seg(off, 0.0, 1.8), &[FLUFF, DOWN], seed + 2);
        fx.flash(mid, FLUFF, 0.8, 80.0, age);
    }
    // it looks at its mother, but never away from the viewer
    let to = angle(foot, (mum.0, mum.1));
    let way = if dmath::sin(to) < 0.42 {
        dmath::atan2(0.42, 0.9 * if dmath::cos(to) < 0.0 { -1.0 } else { 1.0 })
    } else {
        to
    };
    let (walk, near) = (waddles(it, b), nestles(it, b));
    let step = wave(b) * walk;
    let hop_up = 14.0 * hop(out, 0.0, 0.45);
    if k > 0.03 {
        // the fluff round the ball, its little tail, its wings
        let puff = |fx: &mut Fx, near: f64, pts: &[(f64, f64, f64)], col: V3| {
            let mut t = Tool::sized(Place::facing(behind(mid, near), 0.0), k);
            for &(a, far, r) in pts {
                t.dot(polar((0.0, 0.0), a, far), r, col);
            }
            fx.tool(t);
        };
        let ring: Vec<(f64, f64, f64)> = (0..13)
            .map(|i| {
                let a = f64::from(i) * dmath::TAU / 13.0;
                (
                    a,
                    43.0 + 2.0 * wave(b + 0.37 * f64::from(i)),
                    15.5 + 2.5 * wave(0.41 * f64::from(i)),
                )
            })
            .collect();
        puff(fx, 26.0, &ring, FLUFF);
        let (co, si) = (dmath::cos(way), dmath::sin(way));
        let wag = 9.0 * wave(2.0 * b) * (0.35 + 0.65 * walk.max(near));
        let tail = (mid.0 - 50.0 * co - wag * si, mid.1 - 30.0 * si + wag * co, mid.2 - 6.0);
        let mut t = Tool::sized(Place::facing(behind(tail, 30.0), 0.0), k);
        t.dot((0.0, 0.0), 12.0, FLUFF)
            .dot((-11.0 * co, 8.0), 9.0, FLUFF)
            .dot((-19.0 * co, 17.0), 6.0, DOWN);
        fx.tool(t);
        for side in [-1.0, 1.0] {
            let up_down =
                0.35 + 0.5 * wave(2.0 * b + 0.1 * side).max(0.0) * (0.3 + 0.7 * walk) + 0.7 * hop(out, 0.05, 0.9);
            let mut t = Tool::sized(
                Place::facing(
                    behind((mid.0 + side * 42.0, mid.1, mid.2 - 2.0), -16.0),
                    -side * (up_down - 0.9),
                ),
                k,
            );
            let wing = [
                (-8.0, 7.0),
                (3.0, 11.0),
                (17.0, 9.0),
                (30.0, 1.0),
                (33.0, -7.0),
                (24.0, -8.0),
                (24.0, -15.0),
                (14.0, -14.0),
                (11.0, -19.0),
                (0.0, -15.0),
                (-8.0, -6.0),
            ];
            t.slab(&wing.map(|(x, y)| (side * x, y)), FLUFF);
            fx.tool(t);
        }
        // its feet, left and right
        for (side, lift) in [(-1.0, step.max(0.0)), (1.0, (-step).max(0.0))] {
            let at = (
                foot.0 + side * 19.0,
                foot.1 + 30.0,
                3.0 + 15.0 * lift + 0.6 * (mid.2 - MID).max(0.0),
            );
            let mut t = Tool::sized(Place::facing(behind(at, -14.0), 0.35 * side * lift), k);
            t.slab(
                &[
                    (-6.0, 8.0),
                    (6.0, 8.0),
                    (11.0 + 5.0 * side, -7.0),
                    (4.0 + 4.0 * side, -3.0),
                    (1.0 + 3.0 * side, -10.0),
                    (-3.0 + 3.0 * side, -3.0),
                    (-11.0 + 5.0 * side, -7.0),
                ],
                BABY_BILL,
            );
            fx.tool(t);
        }
        // its head, on top of the ball a little before it
        let skull = (
            mid.0 + 10.0 * co,
            mid.1 + 14.0,
            mid.2 + 47.0 + hop_up + 2.5 * wave(b).abs(),
        );
        let mut c = Critter::new(behind(skull, -20.0), way, k);
        c.leaning(0.16 * step + 0.2 * near * (mum.0 - mid.0).signum(), 0.0)
            .ball((0.0, 0.0, 0.0), 25.0, FLUFF)
            .patch((12.0, 14.0, -9.0), 6.0, [255.0, 176.0, 110.0])
            .patch((12.0, -14.0, -9.0), 6.0, [255.0, 176.0, 110.0]);
        c.plate(
            &[
                (17.0, -8.0, -3.0),
                (32.0, -9.0, -5.0),
                (38.0, 0.0, -5.0),
                (32.0, 9.0, -5.0),
                (17.0, 8.0, -3.0),
            ],
            BABY_BILL,
        );
        let love = hop(b, 1.1, 2.4).max(near);
        if love > 0.75 && near > 0.0 {
            // (it shuts its eyes, it is so happy)
            for side in [-1.0, 1.0] {
                c.bend(
                    &[
                        (16.0, 18.0 * side, 1.0),
                        (20.0, 12.0 * side, 6.0),
                        (24.0, 7.0 * side, 1.0),
                    ],
                    1.4,
                    1.4,
                    INK,
                )
                .nearer(9.0);
            }
        } else {
            c.eyes((16.0, 11.5, 3.0), 7.6, mum, b);
        }
        c.draw(fx);
    }
    // the other half of the shell flies up as it hatches, and comes down on its head
    let up_there = 60.0 * hop(out, 0.0, 0.62);
    let size = lerp(1.06, 0.56, eo(seg(out, 0.0, 0.5)));
    let tilt = 0.18 + 1.5 * hop(out, 0.0, 0.62) + 0.12 * step + 0.2 * near * (mum.0 - mid.0).signum();
    let (fall, drop) = (seg(off, 0.0, 0.5), hop(off, 0.5, 0.8));
    let on_head = mid.2 + 60.0 + hop_up + 2.5 * wave(b).abs();
    let high = lerp(on_head - 20.0 * size, 2.0, ei(fall)) + up_there + 14.0 * drop;
    let gone = 1.0 - seg(off, 1.0, 1.25);
    if gone > 0.05 {
        let at = (
            mid.0 + 7.0 * dmath::cos(way) + 34.0 * fall,
            mid.1 + 16.0 + 14.0 * fall,
            high,
        );
        let mut t = Tool::sized(Place::facing(behind(at, -40.0), tilt + 1.2 * fall), size * gone);
        half_a_shell(&mut t, true);
        fx.tool(t);
    }
    // its health hangs over its hat
    let raised = eo(seg(out, 0.0, 0.3)) * (1.0 - eo(seg(off, 0.1, 0.5)));
    if raised > 0.0 {
        let y = mid.2 + MID + 13.0 + 36.0 * raised;
        fx.bar(Bar::of(s, who, (mid.0 - 30.0, mid.1, y), (mid.0 + 30.0, mid.1, y)));
    }
    // it has seen its mother; and it is with her
    let top = up((mid.0, mid.1), mid.2 + 112.0);
    if let Some(u) = after(b, 1.2, 1.3) {
        heart(fx, top, 1.15, u);
    }
    if let Some(at) = cuddles(it) {
        for i in 0..3 {
            if let Some(u) = after(b, at + 0.05 + 0.25 * f64::from(i), 1.1) {
                let p = between(top, up((mum.0, mum.1), mum.2 + 90.0), 0.25 + 0.3 * f64::from(i));
                heart(fx, p, [1.1, 0.8, 0.95][i as usize], u);
            }
        }
    }
}

// ---- TUNE UP

/// When the two health bars leave their balls and when they are up there; when they go home and when they are there.
const LEAVE: f64 = -3.3;
const UP: f64 = -2.45;
const HOME: (f64, f64) = (0.75, 1.35);

/// Whose bar comes down, and how much of a whole one slides over to the Oboe's.
fn tunes(p: &Played) -> Option<(usize, f64)> {
    let t = p.told("tunes")?;
    Some((*t.who.first()?, t.n / 1000.0))
}

/// How much of it has slid by beat `b`: a third with every beat, and it is level on the big one.
fn slid(b: f64) -> f64 {
    let third = |a: f64| ei(0.4 + 0.6 * seg(b, a, a + 0.86)).max(0.4) - 0.4;
    [-2.3, -1.6, -0.86]
        .iter()
        .map(|&a| third(a) / 0.6 / 3.0)
        .sum::<f64>()
        .clamp(0.0, 1.0)
}

/// How far the two bars are out, 0 to 1.
fn bars_out(b: f64) -> f64 {
    let u = seg(b, LEAVE, UP);
    (u * u * (3.0 - 2.0 * u)) * (1.0 - eo(seg(b, HOME.0, HOME.1)))
}

/// The one whose health goes down sinks into itself, the Oboe swells; both hum along, and on the big beat they ring.
fn in_tune(p: &Played, b: f64, who: usize) -> Body {
    let Some((foe, much)) = tunes(p) else { return Body::SAME };
    if who != foe && who != p.who {
        return Body::SAME;
    }
    let less = if who == foe { -0.13 } else { 0.13 };
    let k = if much > 0.0 {
        slid(b) * (1.0 - spring(seg(b, 0.0, 0.7)))
    } else {
        0.0
    };
    let sour = seg(b, UP, UP + 0.4) * (1.0 - seg(b, -0.05, 0.0));
    Body {
        scale: 1.0 + less * k,
        roll: 5.0 * sour * (1.0 - 0.6 * slid(b)) * wave(3.5 * b),
        glow: if who == p.who { 0.25 * sour } else { 0.0 },
        bar: if bars_out(b) > 0.0 { 0.0 } else { 1.0 },
        ..Body::SAME
    }
}

/// How long the two bars are, up there, and how far each of them is from the middle between them.
const LONG: f64 = 300.0;
const ROW: f64 = 56.0;

/// The page both bars hang on: over the middle of the stage, or up or down from it, where it hides neither of the two as they
/// stand on the big beat.
fn over_the_stage(s: &Scene, p: &Played, foe: usize) -> Place {
    const FLAT: f64 = std::f64::consts::FRAC_1_SQRT_2;
    let (x, y, _) = s.geo.whole();
    let page = Place::facing((x, y, 0.0), 0.0);
    let two = [p.who, foe].map(|v| {
        let q = s.mid_at(v, p.one);
        (q.0 - x, FLAT * (q.2 - (q.1 - y)))
    });
    // how much of the two balls the two bars would hide there
    let hides = |high: f64| -> f64 {
        let off = |&(x, y): &(f64, f64)| {
            let bar = |row: f64| (58.0 - (y - high - row).abs()).max(0.0);
            if x.abs() < 220.0 { bar(ROW) + bar(-ROW) } else { 0.0 }
        };
        two.iter().map(off).sum()
    };
    let far = (0.5 * FLAT * s.geo.depth() - 78.0).max(0.0);
    let price = |high: f64| hides(high) + 0.02 * (high - far).abs();
    let places = (-6..=6).map(|i| far * f64::from(i) / 6.0);
    let best = places.min_by(|&a, &b| price(a).total_cmp(&price(b))).unwrap_or(0.0);
    // (nearer to the viewer than everybody, and as big as it is there)
    let near = behind((x, y, 0.0), -260.0);
    let view = s.geo.view((x, y, 1.0), (0.0, 0.0));
    let k = view.px_per_unit(x, y, 0.0) / view.px_per_unit(near.0, near.1, near.2);
    let less = |v: P3| (k * v.0, k * v.1, k * v.2);
    let page = Place {
        at: near,
        x: less(page.x),
        y: less(page.y),
    };
    page.moved(page.point((0.0, best)))
}

fn tune_up(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((foe, much)) = tunes(p) else { return };
    let k = bars_out(b);
    let night = seg(b, -3.4, -2.6) * (1.0 - seg(b, 0.7, 1.5));
    fx.out.dark = fx.out.dark.max(0.8 * night);
    if night > 0.0 {
        fx.lit(up(s.foot(p.who), 150.0), GOLD, 1.5 * night, 95.0);
        fx.lit(up(s.foot(foe), 150.0), s.ring(foe), 1.3 * night, 95.0);
    }
    // the note it holds goes out from it in rings, crooked at first and rounder and rounder
    let me = s.mid(p.who);
    for i in 0..6 {
        let at = -3.0 + 0.5 * f64::from(i);
        if let Some(u) = after(b, at, 0.9) {
            fx.ring3((me.0, me.1, me.2), 46.0 + 52.0 * eo(u), 7.0, GOLD, 0.9 * (1.0 - u));
        }
    }
    if k > 0.0 {
        two_bars(fx, s, p, (foe, much), k, b);
    }
    if b >= 0.0 {
        let (age, seed) = (b * s.beat, u64::from(p.sn));
        let (x, y, _) = s.geo.whole();
        let hit = s.mid(foe);
        fx.blow((hit.0, hit.1 + 24.0, hit.2 + 10.0), None, GOLD, 1.0, age, seed);
        // a gold ring runs over the whole stage
        let far = 0.75 * (s.geo.side() + s.geo.depth()) / 2.0;
        let u = seg(b, 0.0, 1.3);
        fx.shock((x, y), far, u, GOLD);
        if u < 1.0 {
            fx.ring3((x, y, 16.0), far * eo(u), 13.0 * (1.0 - 0.6 * u), GOLD, 1.0 - u * u);
        }
        fx.sparks(up((me.0, me.1), me.2 + 30.0), GOLD, 26, age, seed);
        fx.glow(me, 70.0, GOLD, 0.8 * (1.0 - seg(b, 0.0, 0.8)));
    }
}

/// The two health bars, one over the other, as wide as three squares, and the gold string from the end of the one to the end
/// of the other: it hangs crooked and trembles until both are level; then it snaps straight and shines.
fn two_bars(fx: &mut Fx, s: &Scene, p: &Played, (foe, much): (usize, f64), k: f64, b: f64) {
    let page = over_the_stage(s, p, foe);
    let mut ends = [(0.0, 0.0); 2];
    for (i, (who, side)) in [(foe, 1.0), (p.who, -1.0)].into_iter().enumerate() {
        // from over its ball to its place on the page
        let (x, y, h) = s.top(who);
        let (a, z) = ((x - 30.0, y, h + 13.0), (x + 30.0, y, h + 13.0));
        let sag = 4.0 * wave(1.5 * b + 0.2 * side) * k * (1.0 - seg(b, -0.3, 0.0));
        let row = side * ROW;
        let (from, to) = (
            between(a, page.point((-0.5 * LONG + 26.0, row - 0.5 * sag)), k),
            between(z, page.point((0.5 * LONG + 26.0, row + 0.5 * sag)), k),
        );
        let (now, _) = s.health(who);
        let full = if b < 0.0 {
            (now - side * much * slid(b)).clamp(0.0, 1.0)
        } else {
            now
        };
        ends[i] = (-0.5 * LONG + 26.0 + LONG * full, row);
        let at = behind(page.at, -8.0);
        let bar = Bar::of(s, who, from, to).thick(lerp(1.0, 2.9, k));
        // (white is what has slid: off the end of the one, on to the end of the other)
        let was = if b < 0.0 {
            now
        } else {
            (now + side * much).clamp(0.0, 1.0)
        };
        let left = 1.0 - seg(b, 0.35, 0.7);
        if side > 0.0 {
            fx.bar_among(
                at,
                Bar {
                    full,
                    white: full + left * (was - full).max(0.0),
                    ..bar
                },
            );
        } else {
            fx.bar_among(
                at,
                Bar {
                    full,
                    white: full,
                    ..bar
                },
            );
            if full > was + 0.004 && left > 0.0 {
                let on = |u: f64| between(from, to, u);
                fx.bar_among(
                    behind(at, -4.0),
                    Bar {
                        col: mix(bar.col, WHITE, 0.75 * left),
                        full: 1.0,
                        from: on(was),
                        to: on(full),
                        ..bar
                    },
                );
            }
        }
        // whose it is: its ball at the left end
        if k > 0.1 {
            let mid = between(s.mid(who), page.point((-0.5 * LONG - 12.0, row)), k);
            fx.card(Card::new(who, Place::facing(mid, 0.0)).size(0.72 * k));
        }
    }
    if k < 0.98 {
        return;
    }
    // the string
    let place = page.moved(behind(page.at, -30.0));
    let [top, low] = ends;
    let (p0, p1) = ((top.0, top.1 - 8.0), (low.0, low.1 + 8.0));
    let grown = seg(b, UP, UP + 0.25);
    let sour = (1.0 - 0.75 * slid(b)) * (1.0 - seg(b, -0.04, 0.0));
    let rings = if b < 0.0 { 0.0 } else { dmath::exp(-5.0 * b) };
    let line: Vec<(f64, f64)> = (0..=16)
        .map(|i| {
            let u = f64::from(i) / 16.0;
            let (x, y) = along(p0, p1, u * grown);
            let sway = 15.0 * sour * wave(1.5 * u) * wave(4.0 * b) + 5.0 * sour * wave(3.5 * u + 0.3) * wave(7.0 * b);
            let ring = 9.0 * rings * wave(0.5 * u) * wave(9.0 * b);
            (x + sway + ring, y)
        })
        .collect();
    let shine = 1.0 - seg(b, 0.0, 0.55);
    let mut t = Tool::new(place);
    let thick = 4.4 + 5.0 * rings;
    t.taper(&line, thick, thick, GOLD);
    if b >= 0.0 {
        t.hot();
    } else {
        t.flat();
    }
    for q in [p0, p1] {
        t.dot(q, 11.0 + 4.0 * rings, GOLD).metal();
    }
    // the health runs down along it in drops
    if much > 0.0 && b < -0.1 && grown >= 1.0 {
        for i in 0..3 {
            let u = (1.5 * b + f64::from(i) / 3.0).rem_euclid(1.0);
            let at = line[(u * 16.0) as usize];
            t.dot(at, 9.0 * (4.0 * u.min(1.0 - u)).min(1.0), mix(s.ring(foe), WHITE, 0.25));
        }
    }
    fx.tool(t);
    if b >= 0.0 && shine > 0.0 {
        for i in 0..5 {
            fx.glow(place.point(along(p0, p1, f64::from(i) / 4.0)), 60.0, GOLD, 0.7 * shine);
        }
        fx.star(place.point(along(p0, p1, 0.5)), 46.0, GOLD, b * s.beat, p.sn.into());
    }
}
