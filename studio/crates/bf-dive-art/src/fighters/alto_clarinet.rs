//! Alto Clarinet, the chairs: four of them to sit down on and be sorry, an empty office chair that races along a row, the seats of
//! a plane that lean back into each other, and a golden throne that enemies have to carry.

use super::prelude::*;
use bf_picture::dive::tricks::Moved;

mod chairs;

use chairs::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => take_a_seat(fx, s, p, b),
        Slot::Lv2 => look_both_ways(fx, s, p, b),
        Slot::Lv3 => economy_class(fx, s, p, b),
        Slot::Low => first_chair(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if it.came.name == "sign" {
        crossing(fx, s, it, b);
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => is_seated(s, p, b, who),
        Slot::Lv2 => is_stopped(s, p, b, who),
        Slot::Lv3 => is_belted_in(s, p, b, who),
        Slot::Low => carries_it(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.name == "sign" {
        looks_again(s, it, b, who)
    } else {
        Body::SAME
    }
}

/// Turned up on its feet again after it was pressed flat until beat `at`: from `squash` back to its own shape with a wobble.
fn springs_back(b: f64, at: f64, squash: (f64, f64)) -> (f64, f64) {
    let k = 1.0 - spring(seg(b, at, at + 0.55));
    (1.0 + (squash.0 - 1.0) * k, 1.0 + (squash.1 - 1.0) * k)
}

// ---- Take a seat

const FOLDING: usize = 0;
const OFFICE: usize = 1;
const ARMCHAIR: usize = 2;
/// In beats of the move: the chair is there; whom it is for has hopped up over it; and has sunk into it.
const COMES: f64 = -2.0;
const HOPS: f64 = -1.75;
const SITS: f64 = -1.0;

/// A chair, whom it is for, and where it takes it.
struct Offer {
    chair: usize,
    foe: usize,
    from: (f64, f64),
    to: (f64, f64),
    /// Which way it goes with it, and which way it looks.
    dir: f64,
    way: f64,
}

fn offer(s: &Scene, p: &Played) -> Option<Offer> {
    let t = p.told("chair")?;
    let (from, to) = (s.at(*t.sq.first()?), s.at(*t.sq.last()?));
    let n = t.n as i32;
    let (chair, dir) = ((n / 10).clamp(0, 3) as usize, 0.25 * dmath::PI * f64::from(n % 10));
    let left = s.at(p.from).0 < from.0;
    let way = match chair {
        // (from the side, where it can be seen how it folds)
        FOLDING if left => dmath::PI - 0.5,
        FOLDING => 0.5,
        OFFICE => 0.5 * dmath::PI - 0.55 * dmath::cos(dir),
        // it throws over its back: that is where it goes to
        ARMCHAIR => dmath::atan2((-dmath::sin(dir)).max(0.6), -dmath::cos(dir)),
        _ => 0.5 * dmath::PI,
    };
    Some(Offer {
        chair,
        foe: *t.who.first()?,
        from,
        to,
        dir,
        way,
    })
}

impl Offer {
    /// Where the seated ball is over the middle of the chair: how far to the right, how far to the front, how high.
    fn sits(&self) -> P3 {
        let ahead = if self.chair == FOLDING { 10.0 } else { 2.0 };
        (
            ahead * dmath::cos(self.way),
            ahead * dmath::sin(self.way),
            HIGH[self.chair],
        )
    }

    /// How much lower than the rules have it somebody flies in the middle of its way, so that it stays under the ribbon.
    fn lower(&self, s: &Scene, high: f64) -> f64 {
        let mid = along(self.from, self.to, 0.5);
        (high + 2.0 * MID + 20.0 - headroom(s, up(mid, 0.0))).clamp(0.0, high)
    }

    /// To which side it goes on the screen: 1 right, -1 left.
    fn side(&self) -> f64 {
        if dmath::cos(self.dir) < -0.1 { -1.0 } else { 1.0 }
    }
}

fn is_seated(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(o) = offer(s, p).filter(|o| o.foe == who) else {
        return Body::SAME;
    };
    let (x, y, h) = o.sits();
    if b < COMES - 0.3 {
        return Body::SAME;
    }
    if b < 0.0 {
        // up with a start as the chair comes, and down into it with a long sigh
        let (up, down) = (eo(seg(b, COMES - 0.3, HOPS)), ei(seg(b, -1.35, SITS)));
        let sinks = hop(b, SITS - 0.02, -0.45);
        return Body {
            by: (x * down, y * down, lerp((h + 66.0) * up, h, down) - 7.0 * sinks),
            squash: (1.0 + 0.2 * sinks, 1.0 - 0.18 * sinks),
            roll: 5.0 * o.side() * sinks,
            ..Body::SAME
        };
    }
    let sits = Body {
        by: (x, y, h),
        ..Body::SAME
    };
    match o.chair {
        FOLDING => {
            // snap: it is as thin as the chair
            let lets_go = ei(seg(b, 0.62, 0.86));
            let thin = (0.36, 1.2);
            let squash = if b < 0.62 { thin } else { springs_back(b, 0.62, thin) };
            let shakes = 3.0 * wave(9.0 * b) * (1.0 - seg(b, 0.0, 0.35));
            Body {
                by: (
                    (0.2 * x + shakes) * (1.0 - lets_go),
                    0.4 * y * (1.0 - lets_go),
                    // (its head sticks out at the top)
                    (h + 40.0) * (1.0 - lets_go) + 16.0 * hop(b, 0.86, 1.15),
                ),
                roll: 5.0 * (1.0 - lets_go) * if dmath::cos(o.way) > 0.0 { -1.0 } else { 1.0 },
                squash,
                ..Body::SAME
            }
        }
        OFFICE => {
            // whee; and at the bump it goes off over the front
            let off = eo(seg(b, 0.5, 0.95));
            let whee = there(b, 0.0, 0.5, 0.1);
            Body {
                by: (
                    x * (1.0 - off),
                    lerp(y, 0.0, off),
                    h * (1.0 - off) + 34.0 * bump(off) + 4.0 * wave(5.0 * b).abs() * whee,
                ),
                roll: -14.0 * o.side() * whee + 360.0 * o.side() * off,
                squash: springs_back(b, 0.52, (0.72, 1.16)),
                ..Body::SAME
            }
        }
        ARMCHAIR => {
            // boing: over the back, head over heels
            let u = seg(b, 0.0, 1.0);
            let press = hop(b, 0.98, 1.4);
            Body {
                by: (
                    x * (1.0 - u),
                    y * (1.0 - u),
                    h * (1.0 - u) + (26.0 - o.lower(s, 156.0)) * bump(u),
                ),
                roll: 360.0 * o.side() * u,
                squash: if b < 1.0 {
                    (1.0 - 0.14 * bump(seg(b, 0.0, 0.5)), 1.0 + 0.2 * bump(seg(b, 0.0, 0.5)))
                } else {
                    (1.0 + 0.24 * press, 1.0 - 0.24 * press)
                },
                ..Body::SAME
            }
        }
        _ => {
            // gulp: down between the cushions, and out again
            let sinks = ei(seg(b, 0.0, 0.26));
            if b > 0.26 && b < 0.96 {
                return Body {
                    ring: 0.0,
                    ..Body::HIDDEN
                };
            }
            if b <= 0.26 {
                return Body {
                    by: (x, y, h - 118.0 * sinks),
                    squash: (1.0 - 0.3 * sinks, 1.0 + 0.1 * sinks),
                    ..sits
                };
            }
            let u = seg(b, 0.96, 1.5);
            let press = hop(b, 1.48, 1.9);
            Body {
                by: (0.0, 0.0, 30.0 * (1.0 - u) + (24.0 - o.lower(s, 154.0)) * bump(u)),
                roll: 360.0 * o.side() * eo(u),
                squash: (1.0 + 0.2 * press, 1.0 - 0.2 * press),
                ..Body::SAME
            }
        }
    }
}

fn take_a_seat(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(o) = offer(s, p) else { return };
    let age = b * s.beat;
    let seed = p.sn;
    let leaves = if o.chair > ARMCHAIR { 1.75 } else { 1.2 };
    let (comes, goes) = (eo(seg(b, COMES - 0.75, COMES)), ei(seg(b, leaves, leaves + 0.45)));
    if comes <= 0.0 || goes >= 1.0 {
        return;
    }
    // it slides in from the Alto, and later back to it
    let me = s.foot(p.who);
    let start = polar(me, angle(me, o.from), 0.35 * dist(me, o.from));
    // (the folding chair has nobody to throw off: it goes away from under it)
    let off = if o.chair == FOLDING { eo(seg(b, 0.72, 1.3)) } else { 0.0 };
    let here = along(start, o.from, comes - 0.75 * off);
    let stops = hop(b, COMES - 0.04, COMES + 0.35);
    let size = (0.35 + 0.65 * comes) * (1.0 - goes);
    let (x, y, high) = o.sits();
    // (whoever the folding chair lets go of stands before it again)
    let free = o.chair == FOLDING && b > 0.7 || o.chair == OFFICE && b > 0.6;
    let high = if free { 0.0 } else { high } + MID;
    // (the shiver before it does it)
    let holds = 1.4 * wave(9.0 * b) * there(b, -0.42, -0.02, 0.1);
    if b < COMES + 0.7 {
        fx.dust(here, 44.0, seg(b, COMES - 0.5, COMES + 0.3), seed.into());
    }
    // the sigh of its cushion
    if let Some(u) = after(b, SITS - 0.06, 0.8) {
        for side in [-1.0, 1.0] {
            let at = (
                o.from.0 + side * (44.0 + 40.0 * eo(u)),
                o.from.1 + 26.0,
                44.0 + 14.0 * u,
            );
            fx.puff(at, 17.0, [236.0, 232.0, 246.0], u, u64::from(seed) + 2);
        }
    }
    match o.chair {
        FOLDING => {
            let shut = if b < 0.62 {
                spring(seg(b, -0.05, 0.1))
            } else {
                1.0 - eo(seg(b, 0.62, 0.84))
            };
            folding(up((here.0 + holds, here.1), 7.0 * stops), o.way, size, shut).draw(fx, high);
            let at = (o.from.0 + x, o.from.1 + y + 46.0, high + 60.0);
            fx.blow(at, None, YELLOW, 1.3, age, seed.into());
            fx.shock(o.from, 120.0, seg(b, 0.0, 0.5), YELLOW);
            fx.sparks(at, [255.0, 240.0, 170.0], 14, age, seed.into());
            wipes(fx, here, HIGH[FOLDING] + MID, b, 0.95);
        }
        OFFICE => {
            let (mx, my, _) = s.mid(o.foe);
            // (it rolls with it, bumps, and rolls back empty)
            let back = 104.0 * eo(seg(b, 0.5, 0.95));
            let at = if b < 0.0 {
                here
            } else if b < 0.5 {
                (mx - x, my - y)
            } else {
                polar(o.to, o.dir, -back)
            };
            let tips = 0.34 * hop(b, 0.49, 0.85);
            let way = o.way + 0.25 * wave(1.5 * b) * there(b, 0.0, 0.5, 0.1);
            office(up((at.0 + holds, at.1), 7.0 * stops), way, size, tips).draw(fx, high);
            if (0.02..0.52).contains(&b) {
                let a = there(b, 0.0, 0.55, 0.1);
                fx.streaks(up(at, 60.0), o.dir, 120.0, 60.0, [190.0, 220.0, 255.0], 0.8 * a);
                fx.dust(polar(at, o.dir, -40.0), 40.0, seg(b, 0.0, 0.6), seed.into());
            }
            for t in p.all("bump") {
                let hit = up(polar(o.to, o.dir, 44.0), 74.0);
                fx.blow(
                    (hit.0, hit.1 + 20.0, hit.2 + 20.0),
                    Some(o.dir),
                    [150.0, 200.0, 255.0],
                    1.3,
                    (b - t.b) * s.beat,
                    seed.into(),
                );
                fx.dust(o.to, 90.0, seg(b, t.b, t.b + 0.8), seed.into());
            }
            wipes(fx, polar(o.to, o.dir, -back), HIGH[OFFICE] + MID, b, 0.98);
        }
        ARMCHAIR => {
            let boing = spring(seg(b, -0.04, 0.2)) * (1.0 - ei(seg(b, 0.75, 1.0)));
            let rocks = -0.3 * hop(b, -0.03, 0.55) + 0.06 * hop(b, 0.55, 0.85);
            armchair(up((here.0 + holds, here.1), 7.0 * stops), o.way, size, rocks, boing).draw(fx, high);
            fx.shock(o.from, 130.0, seg(b, 0.0, 0.5), [255.0, 214.0, 150.0]);
            fx.blow(
                (o.from.0, o.from.1 + 40.0, 110.0),
                Some(o.dir),
                [255.0, 206.0, 130.0],
                1.2,
                age,
                seed.into(),
            );
            wipes(fx, o.from, high, b, 0.98);
            comes_down(fx, s, p, b);
        }
        _ => {
            // gulp, it chews, and burps
            let full = there(b, 0.05, 1.02, 0.12);
            let chews = 0.5 + 0.5 * wave(3.0 * b);
            let open = (1.0 - seg(b, 0.2, 0.32)) * spring(seg(b, -0.06, 0.08)) + there(b, 0.9, 1.35, 0.1);
            let fat = full * (0.55 + 0.45 * chews) + 0.5 * hop(b, 0.98, 1.25);
            let eats = (0.0..1.12).contains(&b);
            sofa(up((here.0 + holds, here.1), 7.0 * stops), size, open, eats, fat).draw(fx, high);
            fx.shock(o.from, 170.0, seg(b, 0.02, 0.5), SOFA_RED);
            fx.dust(o.from, 130.0, seg(b, 0.04, 0.8), seed.into());
            fx.blow(
                (o.from.0, o.from.1 + 60.0, 130.0),
                None,
                [255.0, 150.0, 150.0],
                1.1,
                age,
                seed.into(),
            );
            for t in p.all("burp") {
                let u = seg(b, t.b - 0.04, t.b + 0.9);
                cloud(
                    fx,
                    (o.from.0, o.from.1 + 40.0, 130.0),
                    90.0,
                    9,
                    [206.0, 236.0, 160.0],
                    u,
                    seed,
                );
                if u > 0.0 && u < 1.0 {
                    fx.ring3(
                        (o.from.0, o.from.1 + 30.0, 120.0 + 40.0 * u),
                        30.0 + 80.0 * eo(u),
                        7.0,
                        WHITE,
                        0.8 * (1.0 - u),
                    );
                }
            }
            comes_down(fx, s, p, b);
        }
    }
}

/// Somebody lands, maybe on somebody else.
fn comes_down(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    for t in p.all("lands") {
        let Some(&q) = t.sq.first() else { continue };
        let (at, age) = (s.at(q), (b - t.b) * s.beat);
        fx.dust(at, 90.0, seg(b, t.b, t.b + 0.8), p.sn.into());
        fx.shock(at, 110.0, seg(b, t.b, t.b + 0.45), ORANGE);
        let big = if t.who.is_empty() { 0.9 } else { 1.3 };
        fx.blow((at.0, at.1 + 34.0, 40.0), None, ORANGE, big, age, u64::from(p.sn) + 5);
        for &v in &t.who {
            fx.blow(s.top(v), None, [255.0, 220.0, 150.0], 1.0, age, u64::from(p.sn) + 6);
        }
    }
}

/// The Alto dusts the empty seat at `at` with a feather duster, twice there and back, from beat `from`.
fn wipes(fx: &mut Fx, at: (f64, f64), high: f64, b: f64, from: f64) {
    let u = seg(b, from - 0.12, from + 0.36);
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    let side = wave(2.0 * u);
    let here = (at.0 + 30.0 * side, at.1 + 34.0, high + 8.0 * side.abs());
    let mut t = Tool::sized(Place::facing(here, -0.5 * side), 1.15 * dmath::pow(bump(u), 0.3));
    // a wooden stick, and a fat tuft of feathers that drags behind
    t.rod((0.0, 14.0), (0.0, 62.0), 5.0, POLE_WOOD)
        .dot((0.0, 64.0), 7.0, THRONE_GOLD);
    for (i, a) in [-1.15, 1.15, -0.6, 0.6, 0.0].into_iter().enumerate() {
        let a = a - 0.5 * side + 0.08 * wave(4.0 * u + 0.3 * i as f64);
        let tip = |r: f64| (r * dmath::sin(a), 14.0 - r * dmath::cos(a));
        t.taper(&[tip(0.0), tip(20.0), tip(34.0)], 4.0, 9.0, FEATHERS)
            .taper(&[tip(12.0), tip(32.0)], 1.8, 1.8, mix(FEATHERS, WHITE, 0.65))
            .flat();
    }
    fx.tool(t);
    fx.puff(
        (here.0 - 26.0 * side, here.1, here.2 + 8.0),
        15.0,
        [240.0, 236.0, 250.0],
        u,
        9,
    );
}

// ---- LOOK BOTH WAYS

/// The row beside the sign, on the floor.
struct Row {
    y: f64,
    x0: f64,
    x1: f64,
    /// Where the pole stands, and how big the sign is.
    pole: (f64, f64),
    size: f64,
}

fn row(s: &Scene, t: &Told) -> Option<Row> {
    let y = s.at(*t.sq.first()?).1;
    let xs = t.sq.iter().map(|&q| s.at(q).0);
    let (x0, x1) = xs.fold((f64::MAX, f64::MIN), |(a, z), x| (a.min(x), z.max(x)));
    let (x0, x1) = (x0 - 50.0, x1 + 50.0);
    // (behind the row; at the back there is no room for that under the ribbon)
    let x = if t.n > 0.5 { x0 + 12.0 } else { x1 - 12.0 };
    let pole = (
        x,
        if headroom(s, (x, y - 47.0, 0.0)) < 150.0 {
            y + 44.0
        } else {
            y - 47.0
        },
    );
    let size = (headroom(s, up(pole, 0.0)) / 200.0).clamp(0.62, 1.0);
    Some(Row { y, x0, x1, pole, size })
}

impl Row {
    /// The white stripes, as far as they are there: they come out of the middle of the row.
    fn stripes(&self, fx: &mut Fx, comes: f64, a: f64) {
        let mid = 0.5 * (self.x0 + self.x1);
        let n = ((self.x1 - self.x0) / 50.0).round() as i32;
        for i in 0..n {
            let x = self.x0 + 50.0 * (f64::from(i) + 0.5);
            let k = seg(comes, 0.7 * (x - mid).abs() / (mid - self.x0).max(1.0), 1.0);
            if k > 0.0 && fx.over_boards((x, self.y)) {
                let high = 43.0 * eo(k);
                fx.floor().rect(
                    x - 14.0,
                    self.y - high,
                    28.0,
                    2.0 * high,
                    [206.0, 210.0, 226.0],
                    0.92 * a,
                );
            }
        }
    }

    /// The empty chair, on its way from the left: it is at `x` on beat 0 of `b`.
    fn races(&self, fx: &mut Fx, x: f64, b: f64, seed: u64) {
        let speed = 2150.0;
        let at = x + speed * b;
        if at < self.x0 - 170.0 || at > self.x1 + 220.0 {
            return;
        }
        // (over a gap it flies)
        let (on, rattles) = (fx.over_boards((at, self.y)), 3.0 * wave(9.0 * b).abs());
        let h = if on { rattles } else { 22.0 };
        let way = 0.62 + 0.3 * wave(1.2 * b + 0.1);
        fx.streaks((at - 40.0, self.y, 66.0), 0.0, 230.0, 90.0, [170.0, 210.0, 255.0], 0.9);
        office((at, self.y + 4.0, h), way, 1.06, 0.13).draw(fx, 100.0);
        for i in 0..3u32 {
            let back = 60.0 + 46.0 * f64::from(i);
            fx.puff(
                (at - back, self.y + 20.0, 12.0),
                18.0 - 3.0 * f64::from(i),
                [226.0, 224.0, 240.0],
                0.3 + 0.2 * f64::from(i),
                seed,
            );
        }
    }

    /// How high somebody on `foot` hops so that a chair that is at `x` on beat 0 of `b` gets through under it.
    fn hops(&self, foot: (f64, f64), x: f64, b: f64) -> f64 {
        if (foot.1 - self.y).abs() > 48.0 {
            return 0.0;
        }
        let when = (foot.0 - x) / 2150.0;
        132.0 * bump(seg(b, when - 0.3, when + 0.3))
    }
}

/// How somebody who has to stop looks left from beat `l` on, right from beat `r` on, and then puts one foot forward until beat `z`.
fn looks(b: f64, l: f64, r: f64, z: f64) -> Body {
    let k = |a: f64, z: f64| eo(seg(b, a, a + 0.16)) * (1.0 - ei(seg(b, z - 0.12, z)));
    let half = 0.5 * (r - l).max(0.0);
    let (left, right) = (k(l, r - 0.02), k(r, r + 1.9 * half.min(0.3)));
    let steps = eo(seg(b, z - 0.42, z - 0.3));
    let to = right - left;
    Body {
        by: (
            30.0 * to,
            8.0 * steps,
            5.0 * hop(b, l, l + 0.18) + 5.0 * hop(b, r, r + 0.18),
        ),
        turn: 58.0 * to,
        roll: 30.0 * to,
        ..Body::SAME
    }
}

/// What it sees when it looks: a cone of light from its ball to the end of the row, and nothing in it.
fn sees(fx: &mut Fx, row: &Row, foot: (f64, f64), b: f64, l: f64, r: f64) {
    const LOOKS: V3 = [255.0, 186.0, 20.0];
    let long = 0.84 * (r - l);
    for (at, x) in [(l, row.x0), (r, row.x1)] {
        let k = there(b, at + 0.03, at + long, 0.1);
        if k <= 0.0 {
            continue;
        }
        let way = (x - foot.0).signum();
        let (from, to) = (foot.0 + 26.0 * way, lerp(foot.0, x, eo(seg(b, at, at + 0.18))));
        for (wide, a) in [(1.0, 0.6), (0.62, 0.45)] {
            let cone = [
                (from, row.y - 13.0 * wide),
                (to, row.y - 47.0 * wide),
                (to, row.y + 47.0 * wide),
                (from, row.y + 13.0 * wide),
            ];
            fx.floor().poly(&cone, LOOKS, a * k);
            fx.light().poly(&cone, LOOKS, 0.16 * a * k);
        }
    }
}

fn is_stopped(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some((t, row)) = p.told("sign").and_then(|t| Some((t, row(s, t)?))) else {
        return Body::SAME;
    };
    if t.who.contains(&who) {
        if b >= 0.0 {
            return Body::SAME;
        }
        let stops = hop(b, -3.0, -2.7);
        let body = looks(b, -2.0, -1.0, 0.0);
        return Body {
            squash: (1.0 + 0.1 * stops, 1.0 - 0.1 * stops),
            ..body
        };
    }
    let Some(x) = first_hit(s, p) else { return Body::SAME };
    Body::up(row.hops(s.foot(who), x, b))
}

/// Where the chair is on the big beat: at the first one it hits.
fn first_hit(s: &Scene, p: &Played) -> Option<f64> {
    Some(s.at(*p.told("chair")?.sq.first()?).0)
}

fn look_both_ways(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((t, row)) = p.told("sign").and_then(|t| Some((t, row(s, t)?))) else {
        return;
    };
    if b < 0.0 {
        let comes = seg(b, -3.15, -2.6);
        row.stripes(fx, comes, 1.0);
        planted(fx, s, p.who, &row, b, 0.0);
        for &v in &t.who {
            sees(fx, &row, s.foot(v), b, -2.0, -1.0);
        }
    }
    let Some(x) = first_hit(s, p) else { return };
    row.races(fx, x - 30.0, b, p.sn.into());
    // wham
    let age = b * s.beat;
    fx.blow(
        (x + 6.0, row.y + 40.0, 92.0),
        Some(0.0),
        [130.0, 186.0, 255.0],
        1.5,
        age,
        p.sn.into(),
    );
    fx.dust((x, row.y), 110.0, seg(b, 0.0, 0.9), p.sn.into());
}

/// The sign flies out of the hand of `me` and stands on beat -3.
fn planted(fx: &mut Fx, s: &Scene, me: usize, row: &Row, b: f64, lean: f64) {
    let u = seg(b, -3.6, -3.0);
    if u <= 0.0 {
        return;
    }
    if u < 1.0 {
        let (x, y, h) = Throw::new(s.top(me), up(row.pole, 0.0), 90.0).in_view(s, 170.0).at(u);
        let mut spin = 5.0 * (1.0 - u);
        if row.pole.0 < x {
            spin = -spin;
        }
        stop_sign(fx, (x, y - h), row.size * (0.3 + 0.7 * u), spin);
        return;
    }
    let sways = 0.16 * wave(2.0 * (b + 3.0)) * (1.0 - seg(b, -3.0, -2.0));
    fx.dust(row.pole, 50.0, seg(b, -3.0, -2.3), 3);
    stop_sign(fx, row.pole, row.size, lean + sways);
}

/// When the chair comes for somebody who `looks`, and where it is: the next one that is told.
fn chair_for<'a>(it: &'a Stay, look: &Told) -> Option<&'a Told> {
    it.all("chair").find(|c| c.b >= look.b)
}

fn looks_again(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let Some(row) = row(s, &it.came) else { return Body::SAME };
    let mut body = Body::SAME;
    for look in it.all("looks") {
        let Some(chair) = chair_for(it, look) else { continue };
        let x = chair.sq.first().map_or(row.x0, |&q| s.at(q).0);
        let own = look.who.contains(&who);
        if own && b >= look.b && b < chair.b {
            // (it waits longer if the chair has to)
            let foot = looks(b, look.b, look.b + 0.5, chair.b);
            body = body.and(foot);
        } else if !own || !chair.who.contains(&who) {
            body = body.and(Body::up(row.hops(s.foot(who), x, b - chair.b)));
        }
    }
    body
}

fn crossing(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(row) = row(s, &it.came) else { return };
    let gone = it.out(b, 0.8);
    if gone >= 1.0 {
        return;
    }
    row.stripes(fx, 1.0, 1.0 - gone);
    let mut lean = 0.0;
    for (i, look) in it.all("looks").enumerate() {
        if let Some(&v) = look.who.first().filter(|_| b >= look.b) {
            sees(fx, &row, s.foot(v), b, look.b, look.b + 0.5);
        }
        let Some(chair) = chair_for(it, look) else { continue };
        let x = chair.sq.first().map_or(row.x0, |&q| s.at(q).0);
        let since = b - chair.b;
        let seed = u64::from(it.id) * 5 + i as u64;
        row.races(fx, x - 30.0, since, seed);
        if !chair.who.is_empty() {
            let at = (x + 6.0, row.y + 40.0, 92.0);
            fx.blow(at, Some(0.0), [130.0, 186.0, 255.0], 1.2, since * s.beat, seed);
            fx.dust((x, row.y), 90.0, seg(since, 0.0, 0.8), seed);
        }
        // (each one leaves the sign a little more crooked)
        let side = if it.came.n > 0.5 { -1.0 } else { 1.0 };
        let hits = seg(since, 0.1, 0.35);
        lean += side * (0.13 * spring(hits) + 0.2 * wave(3.0 * since) * hits * (1.0 - seg(since, 0.35, 1.2)));
    }
    let side = if it.came.n > 0.5 { -1.0 } else { 1.0 };
    let falls = ei(seg(gone, 0.0, 0.6));
    stop_sign(
        fx,
        row.pole,
        row.size * (1.0 - ei(seg(gone, 0.65, 1.0))),
        lean + side * (1.35 - lean.abs()) * falls,
    );
    fx.dust(
        (row.pole.0 + side * 60.0, row.pole.1),
        60.0,
        seg(gone, 0.55, 1.0),
        it.id.into(),
    );
}

// ---- ECONOMY CLASS

/// In beats of the move: the seats are there, everybody sits, it finds the button, and later they are gone again.
const SEATS: f64 = -3.0;
const ON_BOARD: f64 = -2.0;
const BUTTON: f64 = -1.0;
const LANDED: f64 = 2.1;

/// The row of seats: number 0 is that of the Alto itself.
struct Cabin {
    seats: Vec<(f64, f64)>,
    /// To which side the row goes: 1 right, -1 left.
    side: f64,
    /// The slams: into which seat, when, how loud.
    whumps: Vec<(usize, f64, f64)>,
    who: Vec<usize>,
    /// How far the whole cabin stands before its row, and how big it is: at the back there is not much room for it.
    before: f64,
    size: f64,
}

fn cabin(s: &Scene, p: &Played) -> Option<Cabin> {
    let t = p.told("seats")?;
    let first = s.at(p.at);
    let mut seats = vec![first];
    seats.extend(t.sq.iter().map(|&q| s.at(q)));
    let side = if t.n > 2.0 { -1.0 } else { 1.0 };
    let number = |t: &Told| {
        let at = s.at(*t.sq.first()?);
        seats.iter().position(|q| dist(*q, at) < 20.0)
    };
    let low = 1.0 - seg(headroom(s, up(first, 0.0)), 150.0, 220.0);
    let whumps = p.all("whump").filter_map(|t| Some((number(t)?, t.b, t.n))).collect();
    Some(Cabin {
        side,
        whumps,
        who: t.who.clone(),
        before: 34.0 * low,
        size: 1.0 - 0.18 * low,
        seats: seats.clone(),
    })
}

impl Cabin {
    /// How far seat number `i` leans back at beat `b`.
    fn leans(&self, i: usize, b: f64) -> f64 {
        let Some(next) = self.whumps.iter().map(|w| w.0).filter(|&n| n > i).min() else {
            return 0.0;
        };
        let alone = self.whumps.iter().filter(|w| w.0 == next).count() > 1;
        let back = 1.0 - ei(seg(b, LANDED - 0.3, LANDED));
        let mut lean = -0.06 * there(b, -0.6, -0.04, 0.12) * if i == 0 { 1.0 } else { 0.0 };
        for (k, w) in self.whumps.iter().enumerate().filter(|(_, w)| w.0 == next) {
            // (empty ones in between fall over one after the other)
            let at = w.1 - 0.07 * (next - 1 - i) as f64;
            let far = if alone {
                0.2 + 0.03 * k as f64
            } else {
                0.48 + 0.07 * k as f64
            };
            lean += far * (ei(seg(b, at - 0.12, at)) - 0.16 * hop(b, at, at + 0.3));
        }
        lean * back
    }

    /// How flat who sits on number `i` is: 0 not at all.
    fn flat(&self, i: usize, b: f64) -> f64 {
        let alone = self.whumps.iter().filter(|w| w.0 == i).count() > 1;
        let mut flat: f64 = 0.0;
        for (k, w) in self.whumps.iter().enumerate().filter(|(_, w)| w.0 == i) {
            let far = if alone {
                0.2 + 0.03 * k as f64
            } else {
                0.44 + 0.08 * k as f64
            };
            flat += far * ei(seg(b, w.1 - 0.05, w.1 + 0.03));
        }
        flat.min(0.7)
    }

    /// Whether the seats are there, and how big.
    fn size(&self, i: usize, b: f64) -> f64 {
        let at = SEATS - 0.2 + 0.11 * i as f64;
        self.size
            * spring(seg(b, at, at + 0.4))
            * (1.0 - ei(seg(b, LANDED + 0.05 * i as f64, LANDED + 0.35 + 0.05 * i as f64)))
    }
}

fn is_belted_in(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(c) = cabin(s, p) else { return Body::SAME };
    let sits = seg(b, ON_BOARD - 0.3, ON_BOARD) * (1.0 - seg(b, LANDED - 0.1, LANDED + 0.2));
    if sits <= 0.0 {
        return Body::SAME;
    }
    let hops = 26.0 * (hop(b, ON_BOARD - 0.3, ON_BOARD) + hop(b, LANDED - 0.1, LANDED + 0.2));
    let high = IN_PLANE * c.size * eo(sits) + hops;
    let before = c.before * eo(sits);
    if who == p.who {
        let lean = c.leans(0, b);
        let looks = there(b, BUTTON - 0.3, BUTTON + 0.25, 0.12);
        return Body {
            by: (c.side * 46.0 * lean, before, high - 10.0 * lean),
            roll: c.side * 44.0 * lean - 10.0 * c.side * looks,
            ..Body::SAME
        };
    }
    let me = s.foot(who);
    let Some(i) = c
        .seats
        .iter()
        .position(|q| dist(*q, me) < 20.0)
        .filter(|_| c.who.contains(&who))
    else {
        return Body::SAME;
    };
    let (flat, lean) = (c.flat(i, b), c.leans(i, b));
    let back = eo(seg(b, LANDED - 0.1, LANDED + 0.2));
    let flat = flat * (1.0 - back) - 0.12 * hop(b, LANDED - 0.1, LANDED + 0.4);
    Body {
        by: (c.side * (30.0 * flat + 40.0 * lean) * sits, before, high),
        squash: (1.0 - flat, 1.0 + 0.3 * flat),
        roll: c.side * (24.0 * lean + 9.0 * flat) * sits,
        ..Body::SAME
    }
}

fn economy_class(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    if !(SEATS - 0.2..LANDED + 0.8).contains(&b) {
        return;
    }
    let Some(c) = cabin(s, p) else { return };
    let way = if c.side > 0.0 { dmath::PI } else { 0.0 };
    let mate = |q: (f64, f64)| {
        (0..8).any(|v| v != p.who && s.ring(v) == s.ring(p.who) && s.there(v) && dist(s.foot(v), q) < 30.0)
    };
    let age = |t: f64| (b - t) * s.beat;
    for (i, &(x, y)) in c.seats.iter().enumerate() {
        let q = (x, y + c.before);
        let size = c.size(i, b);
        if size <= 0.03 || i > 0 && mate((x, y)) {
            continue;
        }
        let taken = i == 0 || c.whumps.iter().any(|w| w.0 == i);
        let shakes: f64 = c
            .whumps
            .iter()
            .filter(|w| w.0 == i)
            .map(|w| hop(b, w.1, w.1 + 0.3))
            .sum();
        let at = (q.0 + 9.0 * c.side * shakes, q.1, 0.0);
        plane_seat(at, way, size, c.leans(i, b)).draw(fx, IN_PLANE * c.size + MID);
        // the window behind it, and the strip of light along the ceiling of the cabin
        let opens = there(b, ON_BOARD - 0.5 + 0.06 * i as f64, LANDED, 0.25);
        // (not at the back: they would cover the name on the wall)
        let shows = if c.before > 12.0 { 0.0 } else { opens };
        window(fx, (q.0 + 4.0 * c.side, q.1 - 52.0, 176.0 * c.size), 0.95 * shows);
        fx.light()
            .rect(q.0 - 46.0, q.1 - 40.0, 92.0, 80.0, [120.0, 170.0, 255.0], 0.14 * opens);
        fx.dust(
            q,
            44.0,
            seg(b, SEATS + 0.11 * i as f64, SEATS + 0.7 + 0.11 * i as f64),
            i as u64,
        );
        if taken && i > 0 {
            belt(fx, s, &c, i, b);
        }
    }
    // the button in its arm
    let me = c.seats[0];
    if let Some(u) = after(b, BUTTON - 0.1, 0.9) {
        let at = (me.0 - 20.0 * c.side, me.1 + c.before + 50.0, 74.0 * c.size);
        fx.glow(at, 40.0, ORANGE, 0.9 * bump(u));
        let mut t = Tool::new(Place::facing(at, 0.0));
        t.dot((0.0, 0.0), 8.0, mix(ORANGE, WHITE, 0.3 * bump(u)));
        fx.tool(t);
        fx.ring3(at, 14.0 + 34.0 * eo(u), 4.0, ORANGE, 1.0 - u);
    }
    for (k, w) in c.whumps.iter().enumerate() {
        let Some(&q) = c.seats.get(w.0) else { continue };
        let at = (q.0 - 26.0 * c.side, q.1 + c.before + 40.0, 130.0 * c.size);
        let way = if c.side > 0.0 { 0.0 } else { dmath::PI };
        let loud = if k < 3 { w.2 } else { 0.6 };
        fx.blow(
            at,
            Some(way),
            [170.0, 206.0, 255.0],
            0.7 + 0.5 * loud,
            age(w.1),
            u64::from(p.sn) + k as u64,
        );
        fx.dust(q, 80.0, seg(b, w.1, w.1 + 0.7), u64::from(p.sn) + k as u64);
    }
    pillow(fx, s, &c, p, b);
}

/// The belt across who sits on number `i`, with its buckle.
fn belt(fx: &mut Fx, s: &Scene, c: &Cabin, i: usize, b: f64) {
    let on = there(b, ON_BOARD + 0.05, LANDED - 0.05, 0.12);
    let who = c.who.iter().find(|&&v| dist(s.foot(v), c.seats[i]) < 75.0);
    let Some(&who) = who.filter(|_| on > 0.0) else { return };
    let (x, y, h) = s.mid(who);
    let wide = (1.0 - c.flat(i, b)) * MID;
    let mut t = Tool::new(Place::facing((x, y + 8.0, h + 8.0), 0.0));
    let line: Vec<(f64, f64)> = (0..=8)
        .map(|i| {
            let u = f64::from(i) / 4.0 - 1.0;
            (on * wide * 0.97 * u, -13.0 - 9.0 * (1.0 - u * u))
        })
        .collect();
    t.taper(&line, 6.0, 6.0, [206.0, 212.0, 228.0])
        .slab(
            &[(-9.0, -29.0), (9.0, -29.0), (9.0, -15.0), (-9.0, -15.0)].map(|(x, y)| (x * wide / MID, y)),
            [226.0, 230.0, 240.0],
        )
        .slab(
            &[(-4.0, -25.0), (4.0, -25.0), (4.0, -19.0), (-4.0, -19.0)].map(|(x, y)| (x * wide / MID, y)),
            ORANGE,
        )
        .flat();
    fx.tool(t);
}

/// A tiny pillow comes after it, and lands on the last one's head.
fn pillow(fx: &mut Fx, s: &Scene, c: &Cabin, p: &Played, b: f64) {
    let Some(&(last, at, _)) = c.whumps.last() else { return };
    let Some(who) = c.who.iter().find(|&&v| dist(s.foot(v), c.seats[last]) < 75.0) else {
        return;
    };
    let lands = (at + 0.55).max(1.0);
    let u = seg(b, lands - 0.6, lands);
    if u <= 0.0 || b > lands + 0.75 {
        return;
    }
    let (x, y, h) = s.top(*who);
    let to = (x, y + 4.0, h + 12.0);
    let here = Throw::new(s.top(p.who), to, 60.0).in_view(s, 30.0).at(u);
    let gone = seg(b, lands + 0.45, lands + 0.75);
    let here = if u < 1.0 { here } else { to };
    cushion(
        fx,
        here,
        6.0 * (1.0 - u) * c.side,
        0.8 * (0.4 + 0.6 * u) * (1.0 - ei(gone)),
        [240.0, 244.0, 255.0],
    );
    if let Some(u) = after(b, lands, 0.5) {
        fx.puff((to.0, to.1 + 10.0, to.2), 26.0, WHITE, u, 4);
    }
}

// ---- FIRST CHAIR

/// In beats of the move: the throne is there; the two steps they take with it; the one who is late is there; the cushion lies.
const THRONE: f64 = -3.0;
const STEPS: [f64; 2] = [-2.5, -2.0];
const LATE: f64 = -1.5;
const CUSHION: f64 = -1.0;
/// Until when it sits up there, when it is all over.
const ENOUGH: f64 = 1.7;

/// The throne and its way.
struct Throned {
    from: (f64, f64),
    to: (f64, f64),
    carry: Vec<usize>,
    /// How far to the right each of them ends.
    ends: Vec<f64>,
    size: f64,
    /// How high over the boards it is on their heads.
    high: f64,
}

fn throned(s: &Scene, p: &Played) -> Option<Throned> {
    let t = p.told("throne")?;
    let (from, to) = (s.at(*t.sq.first()?), s.at(*t.sq.get(1)?));
    let ends: Vec<f64> = t.sq.iter().skip(2).map(|&q| s.at(q).0).collect();
    // (so high that the ribbon with its name does not hide it)
    let room = headroom(s, up(from, 0.0)).min(headroom(s, up(to, 0.0)));
    Some(Throned {
        from,
        to,
        carry: t.who.clone(),
        ends,
        size: (room / 340.0).clamp(0.7, 1.0),
        high: lerp(72.0, 98.0, seg(room, 210.0, 330.0)),
    })
}

impl Throned {
    /// How much of its way it has made.
    fn way(&self, b: f64) -> f64 {
        STEPS.iter().map(|&t| 0.5 * eo(seg(b, t - 0.3, t))).sum()
    }

    /// Where its foot is.
    fn at(&self, b: f64) -> P3 {
        let (x, y) = along(self.from, self.to, self.way(b));
        let steps: f64 = STEPS.iter().map(|&t| hop(b, t - 0.3, t + 0.02)).sum();
        let up = eo(seg(b, THRONE - 0.05, THRONE + 0.25));
        // it sags under the cushion, and then it comes down
        let sags = 13.0 * eo(seg(b, CUSHION, CUSHION + 0.12));
        let falls = ei(seg(b, -0.13, 0.0));
        let h = (self.high * up + 10.0 * steps - sags) * (1.0 - falls);
        (x, y, h)
    }

    /// How it leans over while they walk; most before the late one is there.
    fn tilt(&self, b: f64) -> f64 {
        let quiet = 1.0 - seg(b, CUSHION, CUSHION + 0.3);
        let late = if self.carry.len() > 1 {
            0.07 * there(b, THRONE + 0.3, LATE + 0.1, 0.2)
        } else {
            0.0
        };
        late + 0.035 * wave(1.1 * b) * quiet * seg(b, THRONE, THRONE + 0.3)
    }

    /// Where under the poles number `i` of them goes, right of the middle.
    fn place(&self, i: usize) -> f64 {
        let all: &[f64] = match self.carry.len() {
            0 | 1 => &[0.0],
            2 => &[-108.0, 108.0],
            3 => &[-120.0, 0.0, 120.0],
            _ => &[-134.0, -46.0, 46.0, 134.0],
        };
        // (each on the side where it ends under the throne)
        let mine = self.ends.get(i).copied().unwrap_or(0.0);
        let lefter = |&(k, &x): &(usize, &f64)| x < mine - 1.0 || (x - mine).abs() <= 1.0 && k < i;
        let rank = self.ends.iter().enumerate().filter(lefter).count();
        self.size * all.get(rank).copied().unwrap_or(0.0)
    }
}

fn carries_it(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = throned(s, p) else { return Body::SAME };
    let own = s.foot(who);
    let (x, y, h) = t.at(b);
    let to = |p: P3| (p.0 - own.0, p.1 - own.1, p.2);
    if who == p.who {
        let up = eo(seg(b, THRONE - 0.35, THRONE)) * (1.0 - ei(seg(b, ENOUGH, ENOUGH + 0.35)));
        if up <= 0.0 {
            return Body::SAME;
        }
        let tilt = t.tilt(b);
        let high = (h + ON_THRONE * t.size) * up;
        let lands = hop(b, -0.01, 0.4);
        // it leans back; and at the end it sits there as if nothing had happened
        let leans = there(b, STEPS[0], CUSHION - 0.3, 0.2);
        let proud = there(b, 0.45, ENOUGH, 0.25);
        let (dx, dy, dh) = to((x + high * dmath::sin(tilt), y + 2.0, high));
        return Body {
            by: (dx, dy, dh + 24.0 * hop(b, THRONE - 0.35, THRONE)),
            roll: 57.0 * tilt - 9.0 * leans + 10.0 * proud,
            squash: (1.0 + 0.14 * lands, 1.0 - 0.16 * lands),
            // (the cushion lies where its bar would be)
            bar: 1.0 - there(b, CUSHION - 0.4, ENOUGH, 0.2),
            ..Body::SAME
        };
    }
    if b >= 0.0 {
        // flat, out at the sides
        let under = p.told("crash").is_some_and(|c| c.who.contains(&who));
        if !under {
            return Body::SAME;
        }
        let flat = (1.42, 0.3);
        let (shoots, gets_up) = (eo(seg(b, 0.0, 0.16)), 1.05);
        let (dx, dy, _) = to((
            lerp(x, own.0, 0.55 + 0.45 * shoots),
            lerp(y, own.1, 0.55 + 0.45 * shoots),
            0.0,
        ));
        return Body {
            by: (dx, dy, 0.0),
            squash: if b < gets_up {
                flat
            } else {
                springs_back(b, gets_up, flat)
            },
            ..Body::SAME
        };
    }
    let Some(i) = t.carry.iter().position(|&v| v == who) else {
        return Body::SAME;
    };
    // it runs, and gets under it: the last one a step too late
    let late = i > 0 && i + 1 == t.carry.len();
    let (from, by) = if late {
        (THRONE - 0.1, LATE)
    } else {
        (THRONE - 0.3, STEPS[0] - 0.3)
    };
    let runs = seg(b, from, by);
    if runs <= 0.0 {
        return Body::SAME;
    }
    let place = (
        x + t.place(i),
        // (one alone stands further out, or one would see nothing of it under the poles)
        y + match t.carry.len() {
            1 => 26.0,
            n if n > 2 && i % 2 == 1 => 22.0,
            _ => 8.0,
        },
    );
    let there_now = along(own, place, eo(runs));
    let hops = 20.0 * wave(2.0 * b).abs() * (1.0 - seg(runs, 0.85, 1.0));
    let steps: f64 = STEPS.iter().map(|&t| hop(b, t - 0.3, t + 0.02)).sum();
    let loaded = seg(runs, 0.9, 1.0);
    let heavy = eo(seg(b, CUSHION, CUSHION + 0.12));
    let shakes = 3.0 * wave(7.0 * b + 0.3 * i as f64) * heavy * (1.0 - seg(b, -0.55, -0.45));
    let foot = (there_now.0 + shakes, there_now.1, hops + 10.0 * steps * loaded);
    let press = loaded * (0.13 + 0.17 * heavy);
    Body {
        by: to(foot),
        squash: (1.0 + 0.9 * press, 1.0 - press),
        roll: 6.0 * wave(b + 0.25 * i as f64) * loaded * (1.0 - heavy),
        // (its bar would lie across the poles)
        bar: 1.0 - seg(runs, 0.6, 0.9) * (1.0 - seg(b, -0.12, 0.0)),
        ..Body::SAME
    }
}

fn first_chair(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(t) = throned(s, p) else { return };
    let (comes, goes) = (
        spring(seg(b, THRONE - 0.35, THRONE + 0.05)),
        ei(seg(b, ENOUGH, ENOUGH + 0.45)),
    );
    if b < THRONE - 0.35 || goes >= 1.0 {
        return;
    }
    let seed = u64::from(p.sn);
    let age = b * s.beat;
    let (x, y, h) = t.at(b);
    let tilt = t.tilt(b) + 0.05 * wave(6.0 * b) * (1.0 - seg(b, 0.0, 0.3)) * seg(b, 0.0, 0.02);
    let size = t.size * comes * (1.0 - goes);
    // the light on it
    let shines = there(b, THRONE, ENOUGH + 0.3, 0.3);
    fx.pool((x, y), 170.0, [255.0, 214.0, 120.0], 0.35 * shines);
    let high = ON_THRONE * t.size * (1.0 - ei(seg(b, ENOUGH, ENOUGH + 0.35))) + MID;
    throne((x, y, h), size, tilt, b < 0.0).draw(fx, high);
    if (THRONE..CUSHION).contains(&b) {
        // it glitters
        for k in 0..3u32 {
            let u = (0.8 * b + f64::from(k) / 3.0).rem_euclid(1.0);
            let (dx, dh) = ([-62.0, 30.0, 66.0][k as usize], [210.0, 150.0, 90.0][k as usize]);
            fx.glow(
                (x + size * dx, y + 20.0, h + size * dh),
                24.0 * bump(u),
                [255.0, 246.0, 200.0],
                bump(u),
            );
        }
    }
    for (i, at) in STEPS.into_iter().enumerate() {
        let (sx, sy, _) = t.at(at);
        fx.dust((sx, sy), 100.0, 0.8 * seg(b, at, at + 0.6), seed + i as u64);
    }
    // one small cushion on top
    let (mx, my, mh) = s.mid(p.who);
    let on = (mx, my + 4.0, mh + MID + 9.0);
    let u = seg(b, CUSHION - 0.55, CUSHION);
    if u > 0.0 && b < ENOUGH {
        let far = (headroom(s, up((on.0, on.1), 0.0)) - on.2 - 20.0).clamp(16.0, 80.0);
        let floats = 0.25 * wave(1.5 * u) * (1.0 - u);
        let bounces = 26.0 * hop(b, 0.02, 0.45);
        let here = (on.0 + 60.0 * floats, on.1, on.2 + far * (1.0 - u) + bounces);
        cushion(
            fx,
            here,
            floats,
            (0.6 + 0.6 * u) * (1.0 - ei(seg(b, ENOUGH - 0.3, ENOUGH))),
            CRIMSON,
        );
        if let Some(u) = after(b, CUSHION, 0.5) {
            fx.ring3((on.0, on.1 + 6.0, on.2), 24.0 + 26.0 * u, 3.5, WHITE, 0.8 * (1.0 - u));
        }
    }
    if b < 0.0 {
        return;
    }
    // crash
    let at = t.to;
    fx.stage(Moved::up(-16.0 * hop(b, -0.01, 0.35) * (1.0 - seg(b, 0.0, 0.5))));
    fx.blow((at.0, at.1 + 74.0, 60.0), None, [255.0, 214.0, 110.0], 1.7, age, seed);
    fx.shock(at, 260.0, seg(b, 0.0, 0.6), THRONE_GOLD);
    fx.shock(at, 180.0, seg(b, 0.06, 0.6), WHITE);
    for side in [-1.0, 1.0] {
        fx.dust((at.0 + 90.0 * side, at.1 + 10.0), 110.0, seg(b, 0.0, 1.1), seed + 3);
    }
    fx.chips(up(at, 60.0), None, age, 0.7, 14, 420.0, THRONE_GOLD, seed);
    // its poles break, and the pieces fly off
    if let Some(u) = after(b, 0.0, 1.1) {
        for (i, (x, deep)) in [(-130.0, -30.0), (130.0, -30.0), (-112.0, 44.0), (112.0, 44.0)]
            .into_iter()
            .enumerate()
        {
            let k = i as u64;
            let from = (at.0 + t.size * x, at.1 + deep, 10.0);
            let far = x.signum() * (70.0 + 60.0 * dice(p.sn, k));
            let to = (from.0 + far, from.1 + 50.0 * dice(p.sn, k + 9) - 10.0, 8.0);
            let here = Throw::new(from, to, 90.0 + 50.0 * dice(p.sn, k + 5)).at(u);
            let mut piece = Tool::sized(
                Place::facing(here, x.signum() * (2.0 + 4.0 * dice(p.sn, k + 3)) * u),
                t.size * (1.0 - ei(seg(u, 0.6, 1.0))),
            );
            piece.rod((-34.0, 0.0), (34.0, 0.0), 8.0, POLE_WOOD).dot(
                (36.0 * x.signum(), 0.0),
                11.0,
                mix(THRONE_GOLD, WHITE, 0.45),
            );
            fx.tool(piece);
        }
    }
}
