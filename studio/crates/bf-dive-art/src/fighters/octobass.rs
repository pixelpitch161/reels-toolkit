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
const BEAM: V3 = [196.0, 112.0, 52.0];
const LINE: V3 = [38.0, 22.0, 24.0];
/// The red felt of its fist and its knobs.
const FELT: V3 = [226.0, 42.0, 54.0];
const ROSE: V3 = [255.0, 118.0, 116.0];
/// The toaster's steel, and its heat.
const CHROME: V3 = [124.0, 134.0, 170.0];
const HEAT: V3 = [255.0, 122.0, 26.0];
const GLOWS: V3 = [255.0, 168.0, 58.0];

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => lever_punch(fx, s, p, b),
        Slot::Lv2 => metronome_comes(fx, s, p, b),
        Slot::Lv3 => seven_levers(fx, s, p, b),
        Slot::Low => youre_toast(fx, s, p, b),
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => punched(s, p, b, who),
        Slot::Lv2 => Body::SAME,
        Slot::Lv3 => under_the_giant(s, p, b, who),
        Slot::Low => toasted(s, p, b, who),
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
    room.min(1.0 - 0.42 * someone(s, foot, 0.0))
}

/// How far its arm hangs over to its left and to its right at rest, degrees from upright: farther where there is little room
/// over it, and hardly at all where its weight would hide somebody.
fn rests(s: &Scene, foot: (f64, f64)) -> (f64, f64) {
    let room = headroom(s, up(foot, 0.0)) - 52.0;
    let over = dmath::acos((room / 171.0).clamp(0.43, 0.64)).to_degrees();
    let on = |x: f64| lerp(over, 15.0, someone(s, foot, x));
    (on(-1.05), on(1.05))
}

/// Where the arm is at beat `b` of swings that end at these beats on these sides (1 right, -1 left), if it hangs so far over
/// to its left and its right between them.
fn hangs(b: f64, swings: &[(f64, f64)], (left, right): (f64, f64)) -> f64 {
    let Some(&(at, side)) = swings.iter().rfind(|t| t.0 - SWING <= b).or(swings.first()) else {
        return 0.0;
    };
    let u = seg(b, at - SWING, at);
    let (from, to) = if side > 0.0 { (left, right) } else { (right, left) };
    if b < at {
        // it draws back a little, and falls over to the other side
        return side * (lerp(-from, DOWN, ei(u)) - 9.0 * bump(seg(u, 0.0, 0.5)));
    }
    side * lerp(DOWN, to, spring(seg(b, at + 0.05, at + 0.7)))
}

/// Whether somebody stands in the two rows behind `foot`, `x` squares to the right: 0 to 1 as one comes there.
fn someone(s: &Scene, foot: (f64, f64), x: f64) -> f64 {
    let there = |row: f64| {
        let at = (foot.0 + x * Geo::SQ, foot.1 - row * Geo::SQ);
        let near = s.nearest(at, 90.0, |_| false).map_or(90.0, |f| dist(s.foot(f), at));
        1.0 - seg(near, 35.0, 90.0)
    };
    there(1.0).max(there(2.0))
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

// ---- SEVEN LEVERS

/// How long a lever takes to fall onto the next one: they go two a beat.
const KNOCK: f64 = 0.5;

/// One lever of the row.
struct Lever {
    foot: (f64, f64),
    /// Which way over the floor it falls, and how tall it is.
    way: f64,
    high: f64,
    /// The beat on which it starts to fall, how far it has tipped when it hits the next one, and how far it goes on then.
    falls: f64,
    hits: f64,
    lies: f64,
}

/// The points of a curve through `pts`, ten for each stretch.
fn curve(pts: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let at = |i: isize| pts[i.clamp(0, pts.len() as isize - 1) as usize];
    let mut all = vec![pts[0]];
    for i in 0..pts.len() as isize - 1 {
        let (p, q, r, t) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 1..=10 {
            let u = f64::from(k) / 10.0;
            let of = |a: f64, b: f64, c: f64, d: f64| {
                0.5 * (2.0 * b
                    + (c - a) * u
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * u * u
                    + (3.0 * b - a - 3.0 * c + d) * u * u * u)
            };
            all.push((of(p.0, q.0, r.0, t.0), of(p.1, q.1, r.1, t.1)));
        }
    }
    all
}

/// The point `far` along the line `pts`.
fn on_way(pts: &[(f64, f64)], far: f64) -> (f64, f64) {
    let mut left = far.max(0.0);
    for l in pts.windows(2) {
        let long = dist(l[0], l[1]);
        if left <= long {
            return along(l[0], l[1], left / long.max(0.01));
        }
        left -= long;
    }
    pts[pts.len() - 1]
}

/// The levers on their winding way, each a good bit taller than the one before, the last one before the enemy.
fn levers(s: &Scene, p: &Played) -> Vec<Lever> {
    let Some(told) = p.told("levers") else {
        return Vec::new();
    };
    let line = curve(&told.sq.iter().map(|&q| s.at(q)).collect::<Vec<_>>());
    let long: f64 = line.windows(2).map(|l| dist(l[0], l[1])).sum();
    let foe = line[line.len() - 1];
    let n = (told.n as usize).max(1);
    // As tall as the way is long. (On a long way they are more alike.)
    let most = (headroom(s, up(foe, 0.0)) + 30.0).clamp(152.0, 215.0);
    let (mut grows, mut tall) = (1.42, 0.0);
    let mut highs = Vec::new();
    while grows >= 1.0 {
        highs = vec![1.0];
        for _ in 1..n {
            highs.push(highs[highs.len() - 1] / grows);
        }
        tall = (long - 60.0) / (0.8 + 0.8 * highs[1..].iter().sum::<f64>());
        if tall <= most {
            break;
        }
        grows -= 0.03;
    }
    let near = (tall / 104.0).min(1.0);
    let tall = tall.clamp(104.0, most);
    // From the last one back to the first.
    let mut far = long;
    let mut to = foe;
    let mut all = Vec::new();
    for (i, k) in highs.iter().enumerate() {
        let high = tall * k;
        far -= 0.8 * high * near;
        let foot = on_way(&line, far);
        let hits = dmath::asin((dist(foot, to) / high).clamp(0.3, 0.86));
        let lies = if i == 0 {
            dmath::acos((46.0 / high).min(0.8))
        } else {
            1.47
        };
        all.push(Lever {
            foot,
            way: angle(foot, to),
            high,
            falls: -KNOCK * (i + 1) as f64,
            hits,
            lies,
        });
        to = foot;
    }
    all.reverse();
    all
}

impl Lever {
    /// How far it has tipped over at beat `b`, in radians.
    fn tips(&self, b: f64) -> f64 {
        let (u, hit) = (seg(b, self.falls, self.falls + KNOCK), self.falls + KNOCK);
        if b < hit {
            self.hits * u * u
        } else {
            let on = seg(b, hit, hit + 0.22);
            lerp(self.hits, self.lies, ei(on)) - 0.07 * hop(b, hit + 0.22, hit + 0.45)
        }
    }

    /// Where the knob on its end is when it has tipped `a` over, and `k` of it stands there.
    fn end(&self, a: f64, k: f64) -> P3 {
        let long = self.high * k;
        up(
            polar(self.foot, self.way, long * dmath::sin(a)),
            8.0 + long * dmath::cos(a),
        )
    }

    fn thick(&self) -> f64 {
        (0.062 * self.high).max(4.2)
    }

    fn draw(&self, fx: &mut Fx, a: f64, k: f64) {
        if k <= 0.03 {
            return;
        }
        let (foot, end, r) = (up(self.foot, 8.0), self.end(a, k), self.thick());
        // its box on the floor, with a brass wheel
        let big = (0.105 * self.high).max(8.0) * k.min(1.0);
        let mut t = Tool::new(Place::facing(up(self.foot, 0.0), 0.0));
        let slab = |x: f64, y0: f64, y1: f64| [(-x, y0), (x, y0), (0.86 * x, y1), (-0.86 * x, y1)];
        t.slab(&slab(1.75 * big + 2.4, -2.4, 0.95 * big + 2.4), LINE)
            .flat()
            .slab(&slab(1.75 * big, 0.0, 0.95 * big), OAK)
            .dot((0.0, 0.95 * big), big + 2.2, LINE)
            .flat()
            .dot((0.0, 0.95 * big), big, BRASS)
            .dot((0.0, 0.95 * big), 0.4 * big, LINE)
            .flat();
        fx.tool(t);
        let stick: Vec<(P3, f64)> = (0..=5)
            .map(|i| {
                let u = f64::from(i) / 5.0;
                (behind(between(foot, end, u), -6.0), r * lerp(1.15, 0.9, u))
            })
            .collect();
        fx.pipe(&stick, BEAM, 0.1);
        knob(fx, end, (0.125 * self.high).max(8.0) * k.min(1.0));
    }
}

fn seven_levers(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let all = levers(s, p);
    let Some(first) = all.first() else { return };
    let seed = u64::from(p.sn);
    // It pulls its own lever, and up they come one after the other.
    let side = if first.foot.0 > s.foot(p.who).0 + 5.0 {
        -1.0
    } else {
        1.0
    };
    let k = spring(seg(b, -4.0, -3.8)) * (1.0 - ei(seg(b, 0.6, 0.9)));
    handle(fx, s, p.who, (side, k), hop(b, -3.95, -3.45));
    for (i, l) in all.iter().enumerate() {
        let n = i as f64;
        let comes = -4.0 + 0.07 * n;
        // They go in the same order, only the giant first, off the enemy.
        let goes = if i + 1 == all.len() { 0.62 } else { 0.7 + 0.07 * n };
        let k = spring(seg(b, comes, comes + 0.36)) * (1.0 - ei(seg(b, goes, goes + 0.4)));
        let shakes = 0.05 * wave(2.6 * b + 0.21 * n) * (1.0 - seg(b, comes + 0.3, comes + 1.3));
        l.draw(fx, l.tips(b) + shakes, k);
        if let Some(u) = after(b, comes + 0.05, 0.6) {
            fx.dust(l.foot, 0.42 * l.high, u, seed + i as u64);
        }
        // Tock: onto the next one.
        let hit = l.falls + KNOCK;
        if let Some(u) = after(b, hit, 0.4).filter(|_| i + 1 < all.len()) {
            let at = l.end(l.hits, 1.0);
            fx.star(
                at,
                0.34 * l.high + 14.0,
                [255.0, 226.0, 150.0],
                u * 0.4 * s.beat,
                seed + 20 + i as u64,
            );
            fx.chips(
                at,
                Some(l.way),
                u * 0.4 * s.beat,
                0.4,
                4,
                150.0,
                POLE,
                seed + 40 + i as u64,
            );
        }
        if let Some(u) = after(b, hit + 0.2, 0.6).filter(|_| i + 1 < all.len()) {
            fx.dust(
                polar(l.foot, l.way, 0.8 * l.high),
                0.4 * l.high,
                u,
                seed + 60 + i as u64,
            );
        }
    }
    let Some(foe) = p.foe() else { return };
    // Its shadow, before it comes down.
    let dark = seg(b, -0.75, -0.05) * (1.0 - seg(b, 0.0, 0.3));
    let foot = s.foot_at(foe, p.one);
    if dark > 0.0 {
        fx.scorch(foot, lerp(40.0, 92.0, dark), 0.75 * dark, seed);
    }
    if b >= 0.0 {
        let age = b * s.beat;
        fx.blow(up(foot, 56.0), None, [255.0, 176.0, 92.0], 1.5, age, seed);
        if let Some(u) = after(b, 0.0, 0.7) {
            fx.shock(foot, 190.0, u, [255.0, 214.0, 150.0]);
            fx.dust(foot, 150.0, u, seed + 5);
        }
        for (i, col) in [POLE, PALE, FELT].into_iter().enumerate() {
            fx.chips(up(foot, 60.0), None, age, 0.8, 7, 330.0, col, seed + 80 + i as u64);
        }
        dizzy(fx, s.top(foe), 1.1 * b, there(b, 1.15, 2.2, 0.2), GOLD);
    }
}

/// Flat as a coin under the giant; up again when that is gone.
fn under_the_giant(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(told) = p.told("levers") else {
        return Body::SAME;
    };
    let n = told.n;
    if who == p.who {
        // it taps the first one
        let taps = hop(b, -KNOCK * n - 0.3, -KNOCK * n + 0.25);
        let (from, to) = (s.at(told.sq[0]), s.at(told.sq[1]));
        let by = polar((0.0, 0.0), angle(from, to), 20.0 * taps);
        return Body {
            by: (by.0, by.1, 8.0 * taps),
            ..Body::SAME
        };
    }
    if told.who.first() != Some(&who) {
        return Body::SAME;
    }
    if b < 0.0 {
        // small and dark in the shadow of it
        let k = eo(seg(b, -0.7, -0.1));
        let shakes = 2.6 * wave(5.0 * b) * k;
        return Body {
            by: (shakes, 0.0, 0.0),
            squash: (1.0 + 0.1 * k, 1.0 - 0.14 * k),
            tint: mix(WHITE_LIGHT, [0.5, 0.46, 0.62], k),
            ..Body::SAME
        };
    }
    let flat = eo(seg(b, 0.0, 0.1)) * (1.0 - spring(seg(b, 0.86, 1.4)));
    Body {
        by: (0.0, 0.0, 46.0 * hop(b, 0.86, 1.3)),
        squash: (lerp(1.0, 1.62, flat), lerp(1.0, 0.3, flat)),
        ..Body::SAME
    }
}

/// No tint.
const WHITE_LIGHT: V3 = [1.0, 1.0, 1.0];

// ---- YOU'RE TOAST

/// How far the slices go down, and when those on them come down again from their flight.
const DEEP: f64 = 66.0;
const LANDS: f64 = 1.05;
const COAL: V3 = [30.0, 25.0, 30.0];
const BUTTER: V3 = [255.0, 222.0, 92.0];

/// How far down the slices are at beat `b`, when the lever goes down at beat `at`.
fn down(b: f64, at: f64) -> f64 {
    DEEP * spring(seg(b, at - 0.05, at + 0.4)).min(1.06) * (1.0 - seg(b, 0.0, 0.07))
}

/// How hot it is in there: hotter on every beat.
fn heat(b: f64) -> f64 {
    let beats = [(-2.0, 0.4), (-1.0, 0.32), (-0.45, 0.28)];
    let up_: f64 = beats
        .iter()
        .map(|&(at, more)| more * eo(seg(b, at - 0.1, at + 0.25)))
        .sum();
    up_ * (1.0 - seg(b, 0.25, 0.95))
}

fn youre_toast(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(told) = p.told("toaster") else { return };
    let (sq, at, seed) = (&told.sq, told.n, u64::from(p.sn));
    let (deep, hot) = (down(b, at), heat(b));
    let corners: Vec<(f64, f64)> = sq.iter().map(|&q| s.at(q)).collect();
    let mid = along(corners[0], corners[corners.len() - 1], 0.5);
    // Its lever: down it goes, and stays there until it is done.
    let side = if mid.0 > s.foot(p.who).0 { -1.0 } else { 1.0 };
    let k = spring(seg(b, at - 0.75, at - 0.4)) * (1.0 - ei(seg(b, 1.0, 1.35)));
    let pulled = spring(seg(b, at - 0.15, at + 0.2)) * (1.0 - spring(seg(b, -0.02, 0.3)));
    handle(fx, s, p.who, (side, k), pulled);
    ding(fx, s, p.who, side, b);
    // The slots with the slices.
    if deep > 0.5 {
        Hole::of(s, sq).deep(deep.max(6.0)).glowing(GLOWS, 1.3 * hot).draw(fx);
        Plate::of(s, sq)
            .sunk(s, deep)
            .painted(HEAT, 0.7 * hot)
            .glowing(GLOWS, hot)
            .draw(fx);
        lip(fx, s, sq, deep);
    } else if b >= 0.0 && b < 0.5 {
        Plate::of(s, sq)
            .up(16.0 * hop(b, 0.05, 0.45))
            .glowing(HEAT, 0.5 * hot)
            .draw(fx);
    }
    frame(
        fx,
        sq,
        s,
        spring(seg(b, at - 0.5, at - 0.1)) * (1.0 - ei(seg(b, 0.9, 1.25))),
        hot,
    );
    if hot > 0.02 {
        for &c in &corners {
            fx.lit(up(c, 20.0), HEAT, 3.2 * hot, 190.0);
            fx.pool((c.0, c.1 + 20.0), 150.0, HEAT, 0.8 * hot);
            fx.glow(up((c.0, c.1 + 0.4 * Geo::SQ), 4.0), 90.0, HEAT, 0.9 * hot);
        }
    }
    // Smoke curls up out of them.
    for (j, &c) in corners.iter().enumerate() {
        for i in 0..11_u32 {
            let from = -2.1 + 0.2 * f64::from(i) + 0.07 * j as f64;
            let Some(u) = after(b, from, 1.15) else { continue };
            let n = u64::from(10 * i) + 100 * j as u64;
            let x = 64.0 * (dice(p.sn, n) - 0.5) + 20.0 * wave(1.1 * u + dice(p.sn, n + 1));
            let col = mix(SMOKE, SOOT, 0.2 + 0.7 * seg(b, -2.0, -0.2) * dice(p.sn, n + 2));
            let later = lerp(0.6, 1.0, seg(from, -2.0, -0.8));
            fx.puff(
                (c.0 + x, c.1 + 10.0, 46.0 + 130.0 * u),
                (26.0 + 18.0 * u) * later,
                col,
                u,
                seed + n,
            );
        }
    }
    if b < 0.0 {
        return;
    }
    // Pop.
    let age = b * s.beat;
    for (j, &c) in corners.iter().enumerate() {
        fx.chips(up(c, 16.0), None, age, 1.0, 9, 300.0, COAL, seed + j as u64);
        fx.embers(
            up(c, 10.0),
            -0.5 * dmath::PI,
            age,
            0.8,
            12,
            300.0,
            HEAT,
            seed + 7 + j as u64,
        );
        if let Some(u) = after(b, 0.0, 0.8) {
            cloud(fx, up(c, 14.0), 78.0, 8, SOOT, u, p.sn + 3 * j as u32);
        }
    }
    for (j, &foe) in told.who.iter().enumerate() {
        let foot = s.foot_at(foe, p.one);
        if b < 0.12 {
            fx.star(up(foot, 30.0), 96.0, [255.0, 196.0, 96.0], age, seed + 20 + j as u64);
        }
        // the black smoke that it draws after it
        if b < LANDS {
            let fly = pops(s, foot);
            for i in 0..5_u32 {
                let from = 0.1 + 0.15 * f64::from(i);
                if let Some(u) = after(b, from, 0.5) {
                    fx.puff(
                        fly.at(from / LANDS),
                        24.0,
                        SOOT,
                        u,
                        seed + 30 + u64::from(i) + 9 * j as u64,
                    );
                }
            }
        }
        if let Some(u) = after(b, LANDS, 0.6) {
            fx.dust(foot, 96.0, u, seed + 50 + j as u64);
            fx.chips(
                up(foot, 26.0),
                None,
                u * 0.6 * s.beat,
                0.5,
                8,
                170.0,
                COAL,
                seed + 60 + j as u64,
            );
        }
        // it still smokes a little
        for i in 0..5_u32 {
            if let Some(u) = after(b, LANDS + 0.1 + 0.22 * f64::from(i), 0.7) {
                let top = s.top(foe);
                let x = 30.0 * (dice(p.sn, 300 + u64::from(i)) - 0.5) + 9.0 * wave(u);
                fx.puff(
                    (top.0 + x, top.1 - 6.0, top.2 + 60.0 * u),
                    17.0,
                    SOOT,
                    u,
                    seed + 90 + u64::from(i),
                );
            }
        }
        if b > 0.07 {
            let black = 1.0 - ei(seg(b, LANDS + 0.6, LANDS + 1.7));
            charred(fx, s, foe, black, turns_over(b), p.sn + foe as u32);
        }
        butter(fx, s, foe, b);
    }
}

/// The flight of one that pops up from floor point `foot`, straight up and down again.
fn pops(s: &Scene, foot: (f64, f64)) -> Throw {
    Throw::new(up(foot, 0.0), up(foot, 0.0), 235.0).in_view(s, 2.0 * MID)
}

/// Burnt black all round its rim, `k` of it, as far as it has rolled (in degrees).
fn charred(fx: &mut Fx, s: &Scene, who: usize, k: f64, roll: f64, seed: u32) {
    let Some((mid, r)) = s.ball(who).filter(|_| k > 0.04) else {
        return;
    };
    let mut t = Tool::new(Place::facing(behind(mid, -24.0), 0.0));
    for i in 0..11_u32 {
        let d = |n: u64| dice(seed, 400 + 10 * u64::from(i) + n);
        let a = (f64::from(i) + 0.6 * d(1)) * dmath::TAU / 11.0 - roll.to_radians();
        let big = r * (0.2 + 0.13 * d(2)) * k;
        let at = polar((0.0, 0.0), a, r - 0.72 * big);
        t.dot(at, big, COAL).flat();
        if i % 3 == 0 {
            t.dot(polar((0.0, 0.0), a + 0.24, r * 0.55), 0.34 * big, COAL).flat();
        }
    }
    fx.tool(t);
}

/// How far it has turned over in the air at beat `b`, in degrees.
fn turns_over(b: f64) -> f64 {
    let u = seg(b, 0.07, LANDS);
    360.0 * lerp(u, ei(u), 0.3)
}

/// A pat of butter falls on its head, and melts.
fn butter(fx: &mut Fx, s: &Scene, who: usize, b: f64) {
    const EDGE: V3 = [116.0, 66.0, 22.0];
    const SHADE: V3 = [236.0, 180.0, 48.0];
    const LIGHT: V3 = [255.0, 246.0, 176.0];
    let (falls, melts) = (seg(b, LANDS + 0.05, LANDS + 0.4), seg(b, LANDS + 0.45, LANDS + 1.6));
    let goes = seg(b, LANDS + 1.6, LANDS + 1.9);
    if falls <= 0.0 || goes >= 1.0 {
        return;
    }
    // (it lies on the top of the ball as one sees it)
    let (mid, r) = s.ball(who).unwrap_or((s.mid(who), MID));
    let on = Place::facing(mid, 0.0).point((0.0, r - 10.0));
    let at = behind(up((on.0, on.1), on.2 + 130.0 * (1.0 - falls * falls)), -30.0);
    // The puddle, that runs down on both sides.
    let k = eo(seg(b, LANDS + 0.4, LANDS + 0.8)) * (1.0 - ei(goes));
    if k > 0.05 {
        let mut t = Tool::new(Place::facing(at, 0.0));
        let runs = [
            (-23.0, 8.0 + 12.0 * melts, 5.0),
            (-7.0, 12.0 + 22.0 * melts, 5.8),
            (13.0, 9.0 + 14.0 * melts, 5.2),
            (24.0, 5.0 + 9.0 * melts, 4.4),
        ];
        for (grow, col) in [(2.5, EDGE), (0.0, BUTTER)] {
            t.oval((0.0, -4.0), 30.0 * k + grow, 11.0 * k + grow, col).flat();
            for (x, long, r) in runs {
                t.taper(
                    &[(x * k, -6.0), (1.08 * x * k, -7.0 - long * k)],
                    r * 0.8 + grow,
                    r + grow,
                    col,
                )
                .flat();
            }
        }
        t.oval((-8.0, -2.5), 10.0 * k, 2.6 * k, LIGHT).flat();
        fx.tool(t);
    }
    // The pat itself, lower and lower.
    let (wide, high) = (18.0 * (1.0 - 0.35 * melts), 15.0 * (1.0 - melts));
    if high < 1.5 {
        return;
    }
    let mut t = Tool::new(Place::facing(behind(at, -4.0), lerp(-0.2, -0.05, melts)));
    let (dx, dy) = (9.0, 10.0);
    let whole = |g: f64| {
        [
            (-wide - g, -g),
            (wide + g, -g),
            (wide + dx + g, dy - g),
            (wide + dx + g, high + dy + g),
            (dx - wide - g, high + dy + g),
            (-wide - g, high + g),
        ]
    };
    t.slab(&whole(2.6), EDGE).flat();
    t.slab(&[(-wide, 0.0), (wide, 0.0), (wide, high), (-wide, high)], BUTTER)
        .slab(
            &[(wide, 0.0), (wide + dx, dy), (wide + dx, high + dy), (wide, high)],
            SHADE,
        )
        .slab(
            &[
                (-wide, high),
                (wide, high),
                (wide + dx, high + dy),
                (dx - wide, high + dy),
            ],
            LIGHT,
        )
        .flat();
    fx.tool(t);
}

/// The toaster's chrome frame round its slots, `k` of it out of the floor.
fn frame(fx: &mut Fx, sq: &[Sq], s: &Scene, k: f64, hot: f64) {
    if k <= 0.03 {
        return;
    }
    let (r, half) = (7.5 * k, 0.5 * Geo::SQ + 1.0);
    let mids: Vec<(f64, f64)> = sq.iter().map(|&q| s.at(q)).collect();
    let min = |f: fn(&(f64, f64)) -> f64| mids.iter().map(f).fold(f64::MAX, f64::min) - half;
    let max = |f: fn(&(f64, f64)) -> f64| mids.iter().map(f).fold(f64::MIN, f64::max) + half;
    let (x0, x1, y0, y1) = (min(|q| q.0), max(|q| q.0), min(|q| q.1), max(|q| q.1));
    let col = mix(CHROME, HEAT, 0.3 * hot);
    let mut bar = |p: (f64, f64), q: (f64, f64)| {
        let pts: Vec<(P3, f64)> = (0..=6)
            .map(|i| (up(along(p, q, f64::from(i) / 6.0), 1.1 * r), r))
            .collect();
        fx.pipe(&pts, col, 0.45);
    };
    bar((x0, y0), (x1, y0));
    bar((x0, y0), (x0, y1));
    bar((x1, y0), (x1, y1));
    if mids.len() > 1 {
        let across = (mids[0].0 - mids[1].0).abs() > 1.0;
        let m = along(mids[0], mids[1], 0.5);
        if across {
            bar((m.0, y0), (m.0, y1));
        } else {
            bar((x0, m.1), (x1, m.1));
        }
    }
    bar((x0, y1), (x1, y1));
}

/// The bell over its lever: ding.
fn ding(fx: &mut Fx, s: &Scene, who: usize, side: f64, b: f64) {
    let k = spring(seg(b, -0.08, 0.1)) * (1.0 - ei(seg(b, 0.85, 1.1)));
    if k <= 0.03 {
        return;
    }
    let (mid, r) = s.ball(who).unwrap_or((s.mid(who), MID));
    let rings = dmath::exp(-2.6 * b.max(0.0));
    let at = (mid.0 + side * 0.98 * r, mid.1 + 2.0, mid.2 + r + 34.0);
    let mut t = Tool::sized(Place::facing(behind(at, -10.0), 0.5 * rings * wave(4.0 * b)), k);
    let bell = |g: f64| {
        [
            (-24.0 - g, -12.0 - g),
            (24.0 + g, -12.0 - g),
            (18.0 + g, -3.0),
            (15.0 + g, 14.0),
            (7.0 + g, 22.0 + g),
            (-7.0 - g, 22.0 + g),
            (-15.0 - g, 14.0),
            (-18.0 - g, -3.0),
        ]
    };
    t.dot((0.0, -15.0), 8.4, LINE).flat().dot((0.0, -15.0), 6.0, BRASS);
    t.slab(&bell(2.8), LINE).flat().slab(&bell(0.0), GOLD);
    t.dot((0.0, 25.0), 7.0, LINE).flat().dot((0.0, 25.0), 4.6, BRASS);
    t.taper(&[(-9.0, -5.0), (-6.0, 14.0)], 2.6, 1.8, [255.0, 246.0, 200.0])
        .flat();
    fx.tool(t);
    if let Some(u) = after(b, 0.0, 0.8) {
        for i in 0..2 {
            let v = seg(u, 0.3 * f64::from(i), 0.7 + 0.3 * f64::from(i));
            if v > 0.0 && v < 1.0 {
                fx.ring3(
                    at,
                    26.0 + 40.0 * eo(v),
                    5.0 * (1.0 - v) + 1.5,
                    [255.0, 232.0, 140.0],
                    1.0 - v,
                );
            }
        }
    }
}

/// Down into the slot, and out of it black as coal.
fn toasted(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(told) = p.told("toaster") else {
        return Body::SAME;
    };
    if who == p.who {
        let pulls = hop(b, told.n - 0.2, told.n + 0.3);
        return Body {
            squash: (1.0 + 0.07 * pulls, 1.0 - 0.08 * pulls),
            ..Body::SAME
        };
    }
    if !told.who.contains(&who) {
        return Body::SAME;
    }
    let (deep, hot) = (down(b, told.n), heat(b));
    let own = s.color(who);
    if deep <= 0.0 && b < 0.0 {
        return Body::SAME;
    }
    if deep > 0.0 {
        // it gets hot, and hops from one foot to the other
        let shakes = seg(b, -2.0, -1.4) * wave(3.0 * b);
        let warm = dyed(own, HEAT, 0.8 * hot);
        return sinks(s, who, deep).and(Body {
            by: (3.0 * shakes, 0.0, 0.0),
            roll: 5.0 * shakes,
            tint: warm,
            ..Body::SAME
        });
    }
    let u = seg(b, 0.07, LANDS);
    let high = pops(s, s.foot_at(who, p.one)).at(u).2;
    let black = 1.0 - ei(seg(b, LANDS + 0.6, LANDS + 1.7));
    let (goes, lands) = (hop(b, 0.05, 0.4), hop(b, LANDS - 0.02, LANDS + 0.35));
    Body {
        by: (0.0, 0.0, high),
        roll: turns_over(b),
        squash: (1.0 - 0.14 * goes + 0.2 * lands, 1.0 + 0.2 * goes - 0.24 * lands),
        tint: dyed(own, COAL, black).map(|c| c * lerp(1.0, 0.3, black)),
        ..Body::SAME
    }
}
