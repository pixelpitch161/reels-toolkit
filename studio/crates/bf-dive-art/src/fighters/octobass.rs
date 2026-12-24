//! Octobass, the machine: It hardly moves. It pulls a lever, and the stage does the fighting.

use super::prelude::*;

pub static ART: Art = Art {
    play,
    stay: ticks,
    body,
    held: knocked,
};

/// Its wood in three tones (a tube is darker than a page, so it gets a lighter one), and its dark lines.
const OAK: V3 = [178.0, 112.0, 58.0];
const PALE: V3 = [226.0, 168.0, 104.0];
const DARK: V3 = [112.0, 62.0, 34.0];
const POLE: V3 = [222.0, 146.0, 78.0];
const LINE: V3 = [38.0, 22.0, 24.0];
/// The red felt of its fist and its knobs.
const FELT: V3 = [226.0, 42.0, 54.0];
const ROSE: V3 = [255.0, 118.0, 116.0];
/// The toaster's steel, and its heat.
const CHROME: V3 = [206.0, 212.0, 232.0];
const HEAT: V3 = [255.0, 122.0, 26.0];

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => lever_punch(fx, s, p, b),
        Slot::Lv2 => metronome_comes(fx, s, p, b),
        Slot::Lv3 => {}
        Slot::Low => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => punched(s, p, b, who),
        _ => Body::SAME,
    }
}

/// Which way the line from `p` to `q` runs on the screen.
fn on_screen(p: P3, q: P3) -> f64 {
    dmath::atan2(0.88 * (q.2 - p.2) - 0.475 * (q.1 - p.1), q.0 - p.0)
}

/// A red knob, `r` big, on the end of a lever.
fn knob(fx: &mut Fx, at: P3, r: f64) {
    let mut t = Tool::new(Place::facing(behind(at, -0.7 * r), 0.0));
    t.dot((0.0, 0.0), r + 2.2, LINE)
        .flat()
        .dot((0.0, 0.0), r, FELT)
        .dot((-0.32 * r, 0.36 * r), 0.3 * r, ROSE)
        .flat();
    fx.tool(t);
}

/// The lever at the side of its ball, pulled `u` of the way down; it sits on the side `side`.
fn handle(fx: &mut Fx, s: &Scene, who: usize, (side, k): (f64, f64), u: f64) {
    if k <= 0.02 {
        return;
    }
    let (mid, r) = s.ball(who).unwrap_or((s.mid(who), MID));
    let hub = (mid.0 + side * 0.96 * r, mid.1 + 8.0, mid.2 - 4.0);
    let a = lerp(0.42, 1.95, u);
    let end = (
        hub.0 + side * 46.0 * k * dmath::sin(a),
        hub.1 + 4.0,
        hub.2 + 46.0 * k * dmath::cos(a),
    );
    fx.pipe(
        &[(hub, 5.6 * k), (between(hub, end, 0.5), 5.0 * k), (end, 4.6 * k)],
        POLE,
        0.2,
    );
    let mut t = Tool::sized(Place::facing(behind(hub, -4.0), 0.0), k);
    t.dot((0.0, 0.0), 13.0, LINE)
        .flat()
        .dot((0.0, 0.0), 10.8, BRASS)
        .dot((0.0, 0.0), 4.4, LINE)
        .flat();
    fx.tool(t);
    knob(fx, end, 10.5 * k);
}

// ---- Lever punch

/// Its arm: from its ball over its joints to the enemy's back.
struct Arm {
    pts: Vec<P3>,
    foe: usize,
}

/// How long a joint takes to unfold, and when all of it folds up again.
const CLACK: f64 = 0.34;
const FOLDS: (f64, f64) = (0.5, 1.5);

impl Arm {
    fn of(s: &Scene, p: &Played) -> Option<Arm> {
        let told = p.told("arm")?;
        let &foe = told.who.first()?;
        let n = told.sq.len();
        if n < 2 {
            return None;
        }
        let over = |&q: &Sq| {
            let at = s.at(q);
            // over the head of whoever stands there
            let taken = s.nearest(at, 45.0, |f| f == p.who || f == foe).is_some();
            up(at, if taken { 116.0 } else { 58.0 })
        };
        let mut pts: Vec<P3> = told.sq.iter().map(over).collect();
        let (hit, before) = (pts[n - 1], pts[n - 2]);
        let back = polar((hit.0, hit.1), angle((hit.0, hit.1), (before.0, before.1)), 56.0);
        pts[n - 1] = up(back, 50.0);
        Some(Arm { pts, foe })
    }

    /// How many joints it has, the fist with the last.
    fn n(&self) -> f64 {
        (self.pts.len() - 1) as f64
    }

    /// The beat of its unfolding that `b` shows: it folds up as it came, only faster.
    fn when(&self, b: f64) -> f64 {
        if b < FOLDS.0 {
            b
        } else {
            lerp(0.0, -self.n() - 0.4, seg(b, FOLDS.0, FOLDS.1))
        }
    }

    /// The joints that are out at beat `b`, and the end of the one that is just unfolding.
    fn out(&self, b: f64) -> Vec<P3> {
        let v = self.when(b);
        let mut out = vec![self.pts[0]];
        for k in 1..self.pts.len() {
            let at = k as f64 - self.n();
            let u = seg(v, at - CLACK, at);
            if u <= 0.0 {
                break;
            }
            let (from, to) = (self.pts[k - 1], self.pts[k]);
            if k == 1 {
                out.push(between(from, to, ei(u)));
                continue;
            }
            // it was folded back along the one before
            let before = self.pts[k - 2];
            let flat = |p: P3| (p.0, p.1);
            let (a, z) = (angle(flat(from), flat(before)), angle(flat(from), flat(to)));
            let shakes =
                0.09 * dmath::sin(22.0 * (v - at)) * dmath::exp(-7.0 * (v - at).max(0.0)) * f64::from(u8::from(v > at));
            let long = lerp(dist(flat(from), flat(before)), dist(flat(from), flat(to)), u);
            let q = polar(flat(from), turned(a, z, ei(u)) + shakes, long);
            out.push(up(q, lerp(before.2, to.2, u) + 26.0 * bump(u)));
        }
        out
    }
}

fn punched(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(arm) = Arm::of(s, p) else { return Body::SAME };
    if who == p.who {
        // every joint shakes it
        let n = arm.n() as u32;
        let k: f64 = (0..n).map(|i| hop(b, -f64::from(i) - 0.06, -f64::from(i) + 0.26)).sum();
        return Body {
            squash: (1.0 + 0.09 * k, 1.0 - 0.1 * k),
            ..Body::SAME
        };
    }
    if who != arm.foe {
        return Body::SAME;
    }
    let foot = s.foot(who);
    if b < 0.0 {
        // it looks after the fist
        let out = arm.out(b);
        let to = out.last().map_or(0.0, |q| (q.0 - foot.0) / 80.0).clamp(-1.0, 1.0);
        return Body {
            roll: 13.0 * to * seg(b, 1.0 - arm.n(), 1.4 - arm.n()),
            ..Body::SAME
        };
    }
    // from behind
    let hit = arm.pts[arm.pts.len() - 1];
    let way = angle((hit.0, hit.1), s.foot_at(who, p.one - 0.02));
    let far = 40.0 * eo(seg(b, 0.0, 0.2)) * (1.0 - eo(seg(b, 0.7, 1.15)));
    let by = polar((0.0, 0.0), way, far);
    let spins = 360.0 * eo(seg(b, 0.0, 0.7)) * if by.0 < -1.0 { -1.0 } else { 1.0 };
    Body {
        by: (by.0, by.1, 34.0 * hop(b, 0.0, 0.5) + 14.0 * hop(b, 0.7, 1.15)),
        roll: if b < 0.7 { spins } else { 0.0 },
        squash: (1.0 - 0.2 * hop(b, -0.02, 0.2), 1.0 + 0.14 * hop(b, -0.02, 0.2)),
        ..Body::SAME
    }
}

/// The fist of red felt at `at`, that goes `way` over the screen, `k` of its size.
fn fist(fx: &mut Fx, at: P3, way: f64, k: f64) {
    let up_ = if dmath::cos(way) < -0.05 { -1.0 } else { 1.0 };
    let (co, si) = (dmath::cos(way), dmath::sin(way));
    let q = |x: f64, y: f64| (x * co - up_ * y * si, x * si + up_ * y * co);
    let mut t = Tool::sized(Place::facing(behind(at, -16.0), 0.0), k);
    let cuff = |x0: f64, x1: f64, y: f64| [q(x0, -y), q(x1, -y), q(x1, y), q(x0, y)];
    t.slab(&cuff(-46.0, -20.0, 19.0), LINE).flat();
    let fingers = [-15.0, -5.0, 5.0, 15.0];
    t.dot(q(0.0, 0.0), 27.0, LINE).flat();
    for y in fingers {
        t.dot(q(17.0, y), 11.0, LINE).flat();
    }
    t.taper(&[q(-12.0, 19.0), q(12.0, 22.0)], 11.5, 10.0, LINE).flat();
    t.slab(&cuff(-43.5, -22.0, 16.5), BRASS);
    t.rod(q(-33.0, -12.0), q(-33.0, 12.0), 2.4, [255.0, 226.0, 140.0])
        .flat();
    t.dot(q(0.0, 0.0), 24.6, FELT);
    for y in fingers {
        t.dot(q(17.0, y), 8.8, mix(FELT, WHITE, 0.08));
    }
    for y in [-10.0, 0.0, 10.0] {
        t.rod(q(8.0, y), q(22.0, y), 1.3, LINE).flat();
    }
    t.taper(&[q(-11.0, 19.0), q(12.0, 22.0)], 9.2, 7.8, mix(FELT, WHITE, 0.16));
    fx.tool(t);
}

fn lever_punch(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(arm) = Arm::of(s, p) else { return };
    let n = arm.n();
    let seed = p.sn;
    // The lever that it pulls for every joint.
    let first = arm.pts[1].0 - arm.pts[0].0;
    let side = if first > 5.0 { -1.0 } else { 1.0 };
    let pulls: f64 = (0..n as u32)
        .map(|i| hop(b, -f64::from(i) - CLACK, -f64::from(i) + 0.3))
        .sum();
    let k = spring(seg(b, -n - 0.7, -n - 0.3)) * (1.0 - ei(seg(b, 1.4, 1.7)));
    handle(fx, s, p.who, (side, k), pulls);
    let out = arm.out(b);
    if out.len() > 1 {
        for l in out.windows(2) {
            let bar: Vec<(P3, f64)> = (0..=4)
                .map(|i| (between(l[0], l[1], f64::from(i) / 4.0), 8.6))
                .collect();
            fx.pipe(&bar, POLE, 0.18);
        }
        for (i, q) in out.iter().enumerate().take(out.len() - 1).skip(1) {
            let mut t = Tool::new(Place::facing(behind(*q, -9.0), 0.0));
            t.dot((0.0, 0.0), 16.0, LINE)
                .flat()
                .dot((0.0, 0.0), 13.6, BRASS)
                .dot((0.0, 0.0), 5.6, LINE)
                .flat();
            let turns = dice(seed, i as u64) * 3.0;
            let (x, y) = (4.4 * dmath::cos(turns), 4.4 * dmath::sin(turns));
            t.rod((-x, -y), (x, y), 1.3, BRASS).flat();
            fx.tool(t);
        }
        let (from, end) = (out[out.len() - 2], out[out.len() - 1]);
        let way = on_screen(from, end);
        let k = spring(seg(arm.when(b), 1.0 - n - CLACK, 1.2 - n));
        fist(fx, end, way, k.min(1.12));
    }
    // Clack.
    for i in 1..n as u32 {
        let at = -f64::from(i);
        let q = arm.pts[arm.pts.len() - 1 - i as usize];
        if let Some(u) = after(b, at, 0.35) {
            fx.sparks(
                q,
                [255.0, 220.0, 130.0],
                9,
                u * 0.35 * s.beat,
                u64::from(seed) + u64::from(i),
            );
            fx.ring3(q, 20.0 + 26.0 * eo(u), 4.0, [255.0, 232.0, 170.0], 0.8 * (1.0 - u));
        }
    }
    if b >= 0.0 {
        let hit = arm.pts[arm.pts.len() - 1];
        let foe = s.at(p.told("arm").and_then(|t| t.sq.last().copied()).unwrap_or(p.at));
        let way = angle((hit.0, hit.1), foe);
        let at = along((hit.0, hit.1), foe, 0.45);
        fx.blow(
            up(at, 54.0),
            Some(way),
            [255.0, 92.0, 84.0],
            1.2,
            b * s.beat,
            u64::from(seed),
        );
    }
}

// ---- METRONOME

/// How far its arm comes down as it knocks, degrees from upright.
const DOWN: f64 = 85.0;
/// How long a swing takes.
const SWING: f64 = 0.42;

/// The metronome at one moment.
struct Clock {
    foot: (f64, f64),
    /// How much of it stands there, and how high it is (it ducks when somebody is behind it).
    k: f64,
    high: f64,
    /// Where its arm is, degrees from upright, to the right.
    hangs: f64,
}

/// How high it is, 1 for its whole height: lower in the back row, where there is little room over it, and it ducks when somebody
/// stands behind it.
fn height(s: &Scene, foot: (f64, f64)) -> f64 {
    let room = (headroom(s, up(foot, 0.0)) / 165.0).clamp(0.66, 1.0);
    room.min(1.0 - 0.42 * ducks(s, foot))
}

/// How far its arm hangs over to a side at rest, degrees from upright: farther where there is little room over it.
fn rests(s: &Scene, foot: (f64, f64)) -> f64 {
    let room = headroom(s, up(foot, 0.0)) - 52.0;
    dmath::acos((room / 171.0).clamp(0.43, 0.64)).to_degrees()
}

/// Where the arm is at beat `b` of swings that end at these beats on these sides (1 right, -1 left), if it hangs `rests` over
/// between them.
fn hangs(b: f64, swings: &[(f64, f64)], rests: f64) -> f64 {
    let Some(&(at, side)) = swings.iter().rfind(|t| t.0 - SWING <= b).or(swings.first()) else {
        return 0.0;
    };
    let u = seg(b, at - SWING, at);
    if b < at {
        // it draws back a little, and falls over to the other side
        return side * (lerp(-rests, DOWN, ei(u)) - 9.0 * bump(seg(u, 0.0, 0.5)));
    }
    side * lerp(DOWN, rests, spring(seg(b, at + 0.05, at + 0.7)))
}

/// How much it ducks, 0 to 1: somebody stands right behind it.
fn ducks(s: &Scene, foot: (f64, f64)) -> f64 {
    let behind = (foot.0, foot.1 - Geo::SQ);
    let near = s
        .nearest(behind, 90.0, |_| false)
        .map_or(90.0, |f| dist(s.foot(f), behind));
    1.0 - seg(near, 35.0, 90.0)
}

impl Clock {
    fn draw(&self, fx: &mut Fx) {
        if self.k <= 0.02 {
            return;
        }
        let at = up(self.foot, 0.0);
        let h = 172.0 * self.high;
        let mut t = Tool::sized(Place::facing(at, 0.0), self.k);
        // its case: a tall narrow pyramid with a dark side, on a plinth
        let front = |grow: f64| {
            [
                (-36.0 - grow, 10.0 - grow),
                (36.0 + grow, 10.0 - grow),
                (13.0 + grow, h + grow),
                (-13.0 - grow, h + grow),
            ]
        };
        t.slab(
            &[
                (-39.0, 0.0),
                (52.0, 0.0),
                (49.0, 24.0),
                (24.0, h + 9.0),
                (-15.0, h + 3.0),
            ],
            LINE,
        )
        .flat();
        t.slab(&[(36.0, 10.0), (47.0, 20.0), (22.0, h + 7.0), (13.0, h)], DARK)
            .slab(&[(-13.0, h), (13.0, h), (22.0, h + 7.0), (-4.0, h + 7.0)], PALE)
            .slab(&front(0.0), OAK);
        t.slab(&[(-27.0, 24.0), (27.0, 24.0), (9.5, h - 9.0), (-9.5, h - 9.0)], PALE)
            .slab(
                &[(-5.5, 40.0), (5.5, 40.0), (4.0, h - 16.0), (-4.0, h - 16.0)],
                [255.0, 244.0, 214.0],
            )
            .flat();
        let lines = (h / 21.0) as u32;
        for i in 2..lines.saturating_sub(1) {
            let y = 21.0 * f64::from(i) + 6.0;
            t.rod((-7.0, y), (7.0, y), 1.5, LINE).flat();
        }
        t.slab(&[(-46.0, -3.0), (55.0, -3.0), (55.0, 19.0), (-46.0, 19.0)], LINE)
            .flat()
            .slab(&[(-43.5, 0.0), (52.0, 0.0), (52.0, 16.0), (-43.5, 16.0)], DARK)
            .rod((-40.0, 13.0), (49.0, 13.0), 1.8, OAK)
            .flat();
        fx.tool(t);
        // its arm, before everything on its square
        let mut t = Tool::sized(Place::facing(behind(at, -34.0), 0.0), self.k);
        let a = self.hangs.to_radians();
        let hub = (0.0, 32.0);
        let on = |l: f64, w: f64| {
            (
                hub.0 + l * dmath::sin(a) + w * dmath::cos(a),
                hub.1 + l * dmath::cos(a) - w * dmath::sin(a),
            )
        };
        let long = 226.0;
        t.rod(on(-22.0, 0.0), on(long, 0.0), 6.4, LINE).flat().rod(
            on(-22.0, 0.0),
            on(long, 0.0),
            4.2,
            [255.0, 206.0, 96.0],
        );
        t.dot(on(long, 0.0), 9.4, LINE).flat().dot(on(long, 0.0), 7.2, BRASS);
        t.dot(on(-22.0, 0.0), 12.0, LINE).flat().dot(on(-22.0, 0.0), 9.6, BRASS);
        let weight = |g: f64| {
            [
                on(118.0 - g, -19.0 - g),
                on(118.0 - g, 19.0 + g),
                on(168.0 + g, 28.0 + g),
                on(168.0 + g, -28.0 - g),
            ]
        };
        t.slab(&weight(3.0), LINE).flat().slab(&weight(0.0), BRASS);
        t.slab(
            &[on(122.0, -15.0), on(122.0, -6.0), on(164.0, -10.0), on(164.0, -23.0)],
            [255.0, 228.0, 140.0],
        )
        .flat();
        t.rod(on(143.0, -23.0), on(143.0, 23.0), 2.6, FELT).flat();
        t.dot(hub, 12.0, LINE)
            .flat()
            .dot(hub, 9.6, BRASS)
            .dot(hub, 3.6, LINE)
            .flat();
        fx.tool(t);
    }

    /// Where the weight on its arm is, `back` degrees before.
    fn weight(&self, back: f64) -> P3 {
        let a = (self.hangs - back).to_radians();
        let l = 143.0 * self.k;
        Place::facing(behind(up(self.foot, 0.0), -34.0), 0.0)
            .point((l * dmath::sin(a), 32.0 * self.k + l * dmath::cos(a)))
    }
}

/// The two squares on which it is going to come down: they glow up before the beat. And the wind of a swing.
fn swing(fx: &mut Fx, clock: &Clock, squares: &[Sq], (at, side): (f64, f64), b: f64) {
    let warns = seg(b, at - 1.7, at - 0.3) * (1.0 - seg(b, at, at + 0.3));
    for &q in squares {
        let k = 0.55 + 0.2 * wave(2.0 * b).max(0.0);
        fx.square(q, [255.0, 186.0, 60.0], k * warns);
    }
    let fast = hop(b, at - SWING, at + 0.12);
    if fast > 0.05 {
        let pts: Vec<P3> = (0..=8)
            .map(|i| clock.weight(side * 58.0 * (1.0 - f64::from(i) / 8.0) * fast))
            .collect();
        fx.trail(&pts, 46.0, [255.0, 226.0, 150.0], 0.75 * fast);
    }
}

fn metronome_comes(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(told) = p.told("metronome") else { return };
    let foot = s.at(told.sq[0]);
    // It pulls the lever, and it grows, a third on every beat.
    let k = spring(seg(b, -3.9, -3.5)) * (1.0 - ei(seg(b, 0.6, 0.9)));
    let side = if foot.0 > s.foot(p.who).0 { -1.0 } else { 1.0 };
    let pulls: f64 = [-3.0, -2.0, -1.0].iter().map(|&at| hop(b, at - 0.3, at + 0.3)).sum();
    handle(fx, s, p.who, (side, k), pulls);
    if b >= 0.0 {
        return;
    }
    let grows: f64 = [(-3.0, 0.42), (-2.0, 0.33), (-1.0, 0.25)]
        .iter()
        .map(|&(at, more)| more * spring(seg(b, at - 0.1, at + 0.45)))
        .sum();
    for at in [-3.0, -2.0, -1.0] {
        fx.dust(foot, 90.0, seg(b, at, at + 0.6), u64::from(p.sn) + (4.0 + at) as u64);
    }
    let swings = [(0.0, told.n)];
    let clock = Clock {
        foot,
        k: grows,
        high: height(s, foot),
        hangs: hangs(b, &swings, rests(s, foot)) + 3.0 * wave(3.0 * b) * (1.0 - seg(b, -1.0, -0.6)),
    };
    clock.draw(fx);
    swing(fx, &clock, &told.sq[1..], swings[0], b);
}

fn ticks(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&at) = it.came.sq.first() else { return };
    let foot = s.at(at);
    let mut all = vec![(0.0, it.came.n, it.came.sq[1..].to_vec())];
    for t in it.all("swings") {
        let side = -all[all.len() - 1].1;
        all.push((t.b, side, t.sq[1..].to_vec()));
    }
    let swings: Vec<(f64, f64)> = all.iter().map(|t| (t.0, t.1)).collect();
    let gone = it.goes + 1.1;
    let last = swings[swings.len() - 1].1;
    // After the last swing its arm drops, and back into the floor it goes.
    let drops = spring(seg(b, it.goes + 0.5, it.goes + 0.95));
    let k = 1.0 - ei(seg(b, gone, gone + 0.55));
    let clock = Clock {
        foot,
        k,
        high: height(s, foot),
        hangs: lerp(hangs(b, &swings, rests(s, foot)), 97.0 * last, drops) + 1.6 * wave(0.5 * b) * (1.0 - drops),
    };
    clock.draw(fx);
    if let Some(u) = after(b, gone + 0.1, 0.7) {
        fx.dust(foot, 100.0, u, u64::from(it.id));
    }
    for (at, side, squares) in &all {
        if b > at - 2.0 && b < at + 0.5 {
            swing(fx, &clock, squares, (*at, *side), b);
        }
        // tock
        if let Some(u) = after(b, *at, 0.4) {
            fx.ring3(
                clock.weight(0.0),
                26.0 + 34.0 * eo(u),
                5.0,
                [255.0, 226.0, 150.0],
                0.9 * (1.0 - u),
            );
        }
    }
    for (i, t) in it.all("knocks").enumerate() {
        let Some(&foe) = t.who.first() else { continue };
        let age = (b - t.b) * s.beat;
        if (0.0..1.0).contains(&age) {
            let side = side_at(&swings, t.b);
            let q = s.at(t.sq[0]);
            let on = (q.0 - 30.0 * side, q.1 + 10.0, 62.0);
            let size = if t.b < 0.1 { 1.15 } else { 0.85 };
            let way = if side > 0.0 { 0.0 } else { dmath::PI };
            fx.blow(
                on,
                Some(way),
                [255.0, 214.0, 110.0],
                size,
                age,
                u64::from(it.id) + 10 * i as u64,
            );
            dizzy(
                fx,
                s.top(foe),
                1.2 * (b - t.b),
                there(b, t.b + 0.1, t.b + 1.1, 0.2),
                GOLD,
            );
        }
    }
}

/// On which side it came down last at beat `b`.
fn side_at(swings: &[(f64, f64)], b: f64) -> f64 {
    swings.iter().rfind(|t| t.0 <= b + 0.01).map_or(1.0, |t| t.1)
}

/// Knocked off its feet: over the floor with the arm, once round, and up again.
fn knocked(_: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(t) = it
        .all("knocks")
        .filter(|t| t.who.first() == Some(&who) && t.b <= b + 0.02)
        .last()
    else {
        return Body::SAME;
    };
    let mut swings = vec![(0.0, it.came.n)];
    for t in it.all("swings") {
        swings.push((t.b, -swings[swings.len() - 1].1));
    }
    let (side, u) = (side_at(&swings, t.b), b - t.b);
    let far = 44.0 * eo(seg(u, 0.0, 0.22)) * (1.0 - eo(seg(u, 0.62, 1.1)));
    Body {
        by: (side * far, 0.0, 30.0 * hop(u, 0.0, 0.42) + 16.0 * hop(u, 0.62, 1.1)),
        roll: side * 96.0 * eo(seg(u, 0.0, 0.3)) * (1.0 - eo(seg(u, 0.62, 1.05))),
        squash: (1.0 - 0.2 * hop(u, -0.02, 0.2), 1.0 + 0.12 * hop(u, -0.02, 0.2)),
        ..Body::SAME
    }
}
