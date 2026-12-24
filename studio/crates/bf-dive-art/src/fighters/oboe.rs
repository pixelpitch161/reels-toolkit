//! Oboe, the duck: a mallard's head on a long neck, a mallard as big as four squares, an enemy that hatches and takes the
//! Oboe for its mother, and two health bars with a string between them.

use super::prelude::*;

pub static ART: Art = Art {
    play,
    stay: Art::NONE.stay,
    body,
    held: Art::NONE.held,
};

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => pecking_order(fx, s, p, b),
        Slot::Lv2 | Slot::Lv3 | Slot::Low => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => pecks_on(s, p, b, who),
        Slot::Lv2 | Slot::Lv3 | Slot::Low => Body::SAME,
    }
}

/// A mallard: the light, the middle and the dark of its head, its collar, its breast, and its bill from above and below.
const GREEN: [V3; 3] = [[86.0, 224.0, 138.0], [20.0, 152.0, 86.0], [10.0, 96.0, 66.0]];
const COLLAR: V3 = [250.0, 250.0, 246.0];
const BREAST: V3 = [150.0, 82.0, 46.0];
const BILL: V3 = [255.0, 208.0, 44.0];
const UNDER: V3 = [240.0, 142.0, 30.0];

/// The mallard's head round the middle of its body `c`: its bill open by `open`, 0 to 1, its eyes on `look`.
fn head(c: &mut Critter, open: f64, look: P3, b: f64) {
    c.ball((0.0, 0.0, 0.0), 26.0, GREEN[1])
        .patch((-6.0, 0.0, 17.0), 10.5, GREEN[0]);
    bill(c, (18.0, 0.0, -2.0), 1.0, open);
    c.eyes((13.0, 14.0, 8.0), 7.5, look, b);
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
    head(&mut c, 0.8 * hop(b, at - 0.34, at + 0.02), mid, b);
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
    head(&mut c, open, it, b);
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
