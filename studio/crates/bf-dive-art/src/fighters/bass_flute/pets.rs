//! CATS AND DOGS: it rains one of each. The dog chases the cat from head to head, and in the end both sit under his umbrella.

use super::super::prelude::*;
use super::COBALT;
use super::animals::{
    CLINGS, DROPS, FALLS, GATHERED, LEAPS, RESTS, SITS, SKIDS, STANDS, STRETCHED, cat, cat_pose, dog, dog_pose,
};
use super::umbrella::{Umbrella, WATER, drop};

/// When they come down. (As the rules have it.)
const CAT: f64 = -3.0;
const DOG: f64 = -2.5;
/// How long they stare at each other, and when the dog starts.
const GO: f64 = -2.28;
/// How long before a crash the cat is off, and how long after it it's on the next head.
const LEAP: (f64, f64) = (0.16, 0.42);
/// When the umbrella stands on its own, when the dog shakes itself, and when they are gone.
const STANDS_BY: f64 = 1.75;
/// When the dog sits under it, and when the cat has come down on its back.
const SAT: f64 = 1.85;
const ON_IT: f64 = 2.05;
const SHAKE: f64 = 3.0;
const GONE: f64 = 3.9;

/// One of the four: when, whose head, and the way of the dog, from where it starts through there to where it can stop.
struct Crash {
    b: f64,
    on: usize,
    from: (f64, f64),
    at: (f64, f64),
    stop: (f64, f64),
    dir: f64,
}

struct Chase {
    first: (f64, f64),
    all: Vec<Crash>,
    /// Where the umbrella stands in the end, and how big all of it can be there.
    home: ((f64, f64), f64),
    /// On which side of it the cat sits: away from him.
    side: f64,
}

impl Chase {
    fn of(s: &Scene, p: &Played) -> Option<Chase> {
        let first = s.at(*p.told("dog")?.sq.first()?);
        let (left, right) = (s.geo.x0 + 40.0, s.geo.x1() - 40.0);
        let mut all: Vec<Crash> = Vec::new();
        let (mut from, mut dir) = (first, 0.0);
        for t in p.all("crash") {
            let (Some(&on), Some(&q)) = (t.who.first(), t.sq.get(1)) else {
                break;
            };
            let at = s.at(q);
            let (dx, dy) = (at.0 - from.0, at.1 - from.1);
            dir = if dx.abs() > 20.0 {
                dx.signum()
            } else if dir != 0.0 {
                -dir
            } else {
                1.0
            };
            let l = dmath::hypot(dx, dy).max(60.0);
            let past = (at.0 + dx / l * 120.0 + 10.0 * dir, at.1 + dy / l * 70.0);
            let mut stop = (
                past.0.clamp(left, right),
                past.1.clamp(
                    40.0,
                    s.at(Sq {
                        c: 0,
                        r: s.geo.rows as i8 - 1,
                    })
                    .1 + 30.0,
                ),
            );
            if (stop.0 - at.0).abs() < 70.0 && (stop.1 - at.1).abs() < 40.0 {
                // (no room behind it: it stops before it and shakes its head)
                stop.0 = (at.0 - 100.0 * dir).clamp(left, right);
            }
            all.push(Crash {
                b: t.b,
                on,
                from,
                at,
                stop,
                dir,
            });
            from = stop;
        }
        let foot = p
            .told("umbrella")
            .and_then(|t| t.sq.first())
            .map_or(s.foot(p.who), |&q| s.at(q));
        let size = (headroom(s, up(foot, 0.0)) * 0.68 / 232.0).clamp(0.62, 1.0);
        Some(Chase {
            first,
            all,
            home: (foot, size),
            side: if foot.0 > s.foot(p.who).0 + 20.0 { 1.0 } else { -1.0 },
        })
    }

    /// The crash the dog is at in beat `b`, and which one it is.
    fn now(&self, b: f64) -> Option<(usize, &Crash)> {
        let i = self.all.iter().rposition(|c| b >= c.b - 0.55).unwrap_or(0);
        Some((i, self.all.get(i)?))
    }

    /// Where the dog sits in the end, and where on its back the cat does: both under the umbrella, and on the stage.
    fn sits(&self) -> ((f64, f64), P3) {
        let ((x, y), size) = self.home;
        let dog = (x - 12.0 * self.side * size, y + 30.0);
        (dog, up((dog.0 - 34.0 * self.side * size, y + 36.0), 56.0 * size))
    }

    /// When the dog starts for the crash `i`.
    fn starts(&self, i: usize) -> f64 {
        if i == 0 { GO } else { self.all[i].b - 0.55 }
    }
}

pub fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let mut own = Body::SAME;
    if who == p.who {
        // for the first time he is the one who gets wet
        let wet = there(b, STANDS_BY, 4.0, 0.3);
        own.squash = (1.0 + 0.05 * wet, 1.0 - 0.08 * wet);
        own.by.0 = 3.0 * wet * wave(7.0 * b);
        own.tint = dyed(s.color(who), WATER, 0.4 * wet);
        return own;
    }
    let Some(chase) = Chase::of(s, p) else { return own };
    for (i, c) in chase.all.iter().enumerate().filter(|(_, c)| c.on == who) {
        let long = 0.62;
        if let Some(u) = after(b, c.b, long) {
            // up in the air and once round while the dog goes through below
            own.by.2 += (70.0 + 12.0 * i as f64) * bump(u);
            own.by.0 += 20.0 * c.dir * bump(u);
            own.roll += 360.0 * c.dir * eo(u);
            let hit = 1.0 - seg(u, 0.0, 0.25);
            own.squash.0 *= 1.0 - 0.28 * hit;
            own.squash.1 *= 1.0 + 0.18 * hit;
        } else if let Some(u) = after(b, c.b + long, 0.35) {
            own.squash.0 *= 1.0 + 0.2 * (1.0 - spring(u));
            own.squash.1 *= 1.0 - 0.22 * (1.0 - spring(u));
        }
        // the cat on it: a bump when it lands, then its claws
        let lands = if i == 0 { CAT } else { chase.all[i - 1].b + LEAP.1 };
        if let Some(u) = after(b, lands, 0.3).filter(|_| i == 0 || chase.all[i - 1].on != who) {
            own.squash.0 *= 1.0 + 0.14 * (1.0 - u);
            own.squash.1 *= 1.0 - 0.2 * (1.0 - u);
        }
        if (lands..c.b - LEAP.0).contains(&b) {
            // (its bar would lie across the cat)
            own.roll += 5.0 * wave(3.0 * b);
            own.bar = 0.0;
        }
    }
    for t in p.all("bowls").filter(|t| t.who.contains(&who)) {
        if let Some(u) = after(b, t.b, 0.6) {
            let dir = chase.all.get(t.n as usize).map_or(1.0, |c| c.dir);
            own.by.2 += 34.0 * bump(u);
            own.by.1 -= 26.0 * bump(u);
            own.roll += 70.0 * dir * bump(u);
        }
    }
    own
}

pub fn cats_and_dogs(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(chase) = Chase::of(s, p) else { return };
    rain(fx, s, b, p.sn);
    lands(fx, s, p, &chase, b);
    for (i, c) in chase.all.iter().enumerate() {
        crash(fx, s, c, i, b, p.sn);
    }
    for t in p.all("bowls") {
        for &v in t.who.iter().filter(|&&v| s.there(v)) {
            let dir = chase.all.get(t.n as usize).map_or(1.0, |c| c.dir);
            let (at, _) = s.side(v, (s.foot(v).0 - 60.0 * dir, s.foot(v).1));
            fx.blow(at, None, COBALT, 0.7, (b - t.b) * s.beat, u64::from(p.sn) + v as u64);
        }
    }
    home(fx, s, p, &chase, b);
    the_dog(fx, s, &chase, b, p.sn);
    the_cat(fx, s, &chase, b);
}

/// It pours before they come down, and a little on him in the end.
fn rain(fx: &mut Fx, s: &Scene, b: f64, seed: u32) {
    let k = there(b, -3.95, -2.2, 0.3);
    if k <= 0.0 {
        return;
    }
    let far = s
        .at(Sq {
            c: 0,
            r: s.geo.rows as i8 - 1,
        })
        .1;
    for i in 0..24u32 {
        let d = |n: u64| dice(seed + i, n);
        let u = (2.2 * b + d(1)).rem_euclid(1.0);
        let round = (2.2 * b + d(1)).floor() as i64 as u64;
        let foot = (
            lerp(s.geo.x0, s.geo.x1(), dice(seed + 7 * i, round.wrapping_mul(3))),
            lerp(20.0, far, d(3)),
        );
        let z = 330.0 * (1.0 - u);
        fx.beam(up(foot, z), up(foot, z + 60.0), 7.0, WATER, 0.75 * k);
    }
}

/// Two shadows, two splashes.
fn lands(fx: &mut Fx, s: &Scene, p: &Played, chase: &Chase, b: f64) {
    let cat_foot = chase.all.first().map_or(chase.first, |c| c.at);
    for (foot, when, r, seed) in [(cat_foot, CAT, 46.0, 1), (chase.first, DOG, 74.0, 2)] {
        let k = seg(b, when - 0.8, when);
        if k > 0.0 && b < when {
            fx.floor()
                .ellipse(foot, r * (0.4 + 0.6 * k), 0.6 * r * (0.4 + 0.6 * k), INK, 0.6 * k);
        }
        let age = (b - when) * s.beat;
        fx.splash(
            up(foot, if seed == 1 { 90.0 } else { 10.0 }),
            age,
            0.7,
            12,
            300.0,
            WATER,
            u64::from(p.sn + seed),
        );
        fx.shock(foot, 1.9 * r, seg(age, 0.0, 0.4), WATER);
    }
    let dries = eo(seg(b, DOG, DOG + 0.2)) * (1.0 - seg(b, -0.5, 0.5));
    if dries > 0.0 {
        fx.floor()
            .ellipse(chase.first, 70.0 * dries, 36.0 * dries, [24.0, 74.0, 206.0], 0.6);
        fx.light().ellipse(chase.first, 54.0 * dries, 24.0 * dries, WATER, 0.3);
    }
}

fn crash(fx: &mut Fx, s: &Scene, c: &Crash, i: usize, b: f64, seed: u32) {
    let age = (b - c.b) * s.beat;
    if !(0.0..1.2).contains(&age) {
        return;
    }
    let one = u64::from(seed) * 5 + i as u64;
    let loud = 1.0 + 0.22 * i as f64;
    let at = (c.at.0 - 34.0 * c.dir, c.at.1 + 14.0, 46.0);
    let way = if c.dir > 0.0 { 0.0 } else { dmath::PI };
    fx.blow(at, Some(way), COBALT, loud, age, one);
    fx.star(at, 52.0 * loud, [255.0, 214.0, 90.0], age, one);
    fx.shock(c.at, 120.0 * loud, seg(age, 0.0, 0.4), WHITE);
    fx.flash(at, WHITE, 1.4, 130.0 * loud, age);
}

/// Where the dog is, which way it looks, how it stands, and how steep it runs.
fn the_dog(fx: &mut Fx, s: &Scene, chase: &Chase, b: f64, seed: u32) {
    if !(DOG - 0.7..GONE).contains(&b) || chase.all.is_empty() {
        return;
    }
    let toward = chase.all[0].dir;
    if b < GO {
        // out of the clouds
        let z = 620.0 * (1.0 - ei(seg(b, DOG - 0.7, DOG))).max(0.0) * if b < DOG { 1.0 } else { 0.0 };
        let up_now = spring(seg(b, DOG, DOG + 0.2));
        let pose = dog_pose(&DROPS, &STANDS, if b < DOG { 0.0 } else { up_now });
        dog(
            fx,
            up((chase.first.0, chase.first.1 + 10.0), z),
            toward,
            0.0,
            1.0,
            &pose,
        );
        return;
    }
    let last = chase.all.len() - 1;
    let rests = chase.all[last].b + 0.45;
    if b >= rests {
        // to the umbrella, and it sits down with its back to nobody
        let from = chase.all[last].stop;
        let size = chase.home.1;
        let to = chase.sits().0;
        let there_at = SAT.max(rests + 0.2);
        let u = seg(b, rests, there_at);
        let dir = if u < 1.0 && (to.0 - from.0).abs() > 20.0 {
            (to.0 - from.0).signum()
        } else {
            chase.side
        };
        let at = along(from, to, u);
        if u < 1.0 {
            gallop(fx, at, over(fx, s, at, chase, None), dir, 0.0, b, lerp(1.0, size, u));
            return;
        }
        let shakes = there(b, SHAKE, SHAKE + 0.55, 0.08);
        let mut pose = dog_pose(
            &dog_pose(&STRETCHED, &RESTS, spring(seg(b, there_at, there_at + 0.25))),
            &STANDS,
            0.35 * shakes,
        );
        pose[7].0 += 12.0 * wave(2.0 * b);
        pose[7].1 += 10.0 * wave(2.0 * b + 0.25);
        pose[8].0 += 40.0 * shakes * wave(6.0 * b);
        pose[8].1 += 26.0 * shakes;
        pose[9].0 += 10.0 * shakes * wave(6.0 * b + 0.3);
        let gone = size * (1.0 - ei(seg(b, GONE - 0.35, GONE - 0.05)));
        dog(
            fx,
            up((to.0 + 5.0 * shakes * wave(6.0 * b), to.1), 0.0),
            chase.side,
            0.1 * shakes * wave(6.0 * b),
            gone,
            &pose,
        );
        if (SHAKE..SHAKE + 0.8).contains(&b) {
            for i in 0..12u32 {
                let d = |n: u64| dice(seed + 31 * i, n);
                if let Some(u) = after(b, SHAKE + 0.04 * f64::from(i % 6), 0.42) {
                    let way = dmath::TAU * (f64::from(i) + 0.5 * d(1)) / 12.0;
                    let far = polar(to, way, 110.0 + 60.0 * d(2));
                    let fly = Throw::new(up(to, 70.0), up(far, 6.0), 60.0 + 30.0 * d(3));
                    drop(fx, fly.at(u), fly.way(u), 7.0);
                }
            }
        }
        return;
    }
    let Some((i, c)) = chase.now(b) else { return };
    let start = chase.starts(i);
    let (at, dir, pace) = if b < start {
        (chase.first, c.dir, 0.0)
    } else if b < c.b {
        let u = seg(b, start, c.b);
        let before = (c.at.0 - 44.0 * c.dir, c.at.1);
        (along(c.from, before, u * u * 0.4 + u * 0.6), c.dir, 1.0)
    } else {
        let before = (c.at.0 - 44.0 * c.dir, c.at.1);
        (
            along(before, c.stop, eo(seg(b, c.b, c.b + 0.3))),
            c.dir,
            1.0 - seg(b, c.b + 0.05, c.b + 0.2),
        )
    };
    let at = (at.0, at.1 + 26.0);
    let next = chase
        .all
        .get(i + 1)
        .map_or((chase.home.0.0 - c.stop.0).signum(), |n| n.dir);
    let turns = seg(b, c.b + 0.32, c.b + 0.43);
    let dir = lerp(dir, next, if b > c.b { turns } else { 0.0 });
    let steep = {
        let (dx, dy) = (c.at.0 - c.from.0, c.at.1 - c.from.1);
        let a = dmath::atan2(0.7 * dy, dx.abs().max(40.0)).clamp(-0.5, 0.5);
        a * c.dir * there(b, start, c.b + 0.2, 0.12)
    };
    let lift = over(fx, s, at, chase, Some(c.on));
    if pace > 0.5 {
        gallop(fx, at, lift, dir, steep, b, 1.0);
        fx.dust(
            (at.0 - 80.0 * c.dir, at.1),
            30.0,
            (4.0 * b).rem_euclid(1.0),
            u64::from(seed) + i as u64,
        );
    } else {
        let mut pose = dog_pose(&SKIDS, &STANDS, turns);
        pose[7].1 += 10.0 * wave(3.0 * b);
        dog(fx, up(at, lift), dir, steep, 1.0, &pose);
        if turns < 0.5 {
            for k in 0..2u32 {
                let u = (4.0 * b + 0.5 * f64::from(k)).rem_euclid(1.0);
                fx.puff(
                    (at.0 + (70.0 + 20.0 * f64::from(k)) * c.dir, at.1 + 6.0, 8.0 + 16.0 * u),
                    17.0,
                    SMOKE,
                    0.1 + 0.85 * u,
                    u64::from(seed + k),
                );
            }
        }
    }
}

/// The dog runs: three bounds a beat.
fn gallop(fx: &mut Fx, at: (f64, f64), lift: f64, dir: f64, steep: f64, b: f64, size: f64) {
    let u = 0.5 + 0.5 * wave(3.0 * b);
    let mut pose = dog_pose(&GATHERED, &STRETCHED, u);
    pose[8].1 += 14.0 * wave(3.0 * b + 0.25);
    dog(fx, up(at, lift + 16.0 * u), dir, steep, size, &pose);
}

/// How high the dog has to be at floor point `at` to get over its own side; the enemies it bowls over jump by themselves.
fn over(fx: &Fx, s: &Scene, at: (f64, f64), chase: &Chase, on: Option<usize>) -> f64 {
    let mut high = 0.0_f64;
    for v in 0..8 {
        if !s.there(v) || Some(v) == on || chase.all.iter().any(|c| c.on == v) {
            continue;
        }
        let f = s.foot(v);
        let u = (1.0 - dmath::hypot(f.0 - at.0, 1.6 * (f.1 - at.1)) / 150.0).clamp(0.0, 1.0);
        high = high.max(105.0 * u * u * (3.0 - 2.0 * u));
    }
    if fx.over_boards(at) { high } else { high.max(14.0) }
}

fn the_cat(fx: &mut Fx, s: &Scene, chase: &Chase, b: f64) {
    if !(CAT - 0.7..GONE).contains(&b) {
        return;
    }
    let Some(first) = chase.all.first() else { return };
    let size = chase.home.1;
    let sits = chase.sits().1;
    // on whose head it is, or between which two
    let gone = chase.all.iter().rposition(|c| b >= c.b - LEAP.0);
    let head = |v: usize| -> P3 {
        let (tx, ty, th) = s.top(v);
        (tx, ty + 12.0, th - 6.0)
    };
    // (in the back row there is less room above it)
    let fits = |at: P3| ((headroom(s, at) - at.2) / 150.0).clamp(0.62, 1.0);
    let Some(i) = gone else {
        let to = head(first.on);
        let falls = ei(seg(b, CAT - 0.7, CAT));
        let at = (to.0, to.1, to.2 + 600.0 * (1.0 - falls));
        let down = spring(seg(b, CAT, CAT + 0.3));
        // (it has seen the dog)
        let scared = eo(seg(b, DOG + 0.02, DOG + 0.15));
        let mut pose = cat_pose(&FALLS, &CLINGS, if b < CAT { 0.0 } else { down });
        pose[1].1 += 12.0 * scared;
        pose[9].1 += 10.0 * scared;
        cat(
            fx,
            at,
            -first.dir,
            0.12 * wave(1.5 * b) * (1.0 - down),
            fits(to),
            &pose,
            0.4 + 0.6 * scared,
            0.0,
        );
        return;
    };
    let c = &chase.all[i];
    let (off, lands) = (c.b - LEAP.0, if i + 1 < chase.all.len() { c.b + LEAP.1 } else { ON_IT });
    let next = chase.all.get(i + 1);
    let from = if s.there(c.on) { head(c.on) } else { up(c.at, 84.0) };
    // (the ball it leaves is on its way up right after; it isn't)
    let from = (c.at.0, c.at.1 + 12.0, if b < c.b { from.2 } else { 80.0 });
    let to = match next {
        Some(n) if s.there(n.on) => head(n.on),
        Some(n) => up(n.at, 84.0),
        None => sits,
    };
    let dir = if (to.0 - from.0).abs() > 20.0 {
        (to.0 - from.0).signum()
    } else {
        c.dir
    };
    if b < lands {
        let u = seg(b, off, lands);
        let same = next.is_some_and(|n| n.on == c.on);
        let room = headroom(s, from) - from.2 - 60.0;
        let high = (if same { 150.0_f64 } else { 84.0 }).min(room.max(30.0));
        let fly = Throw::new(from, to, high);
        let steep = -0.45 * dir * dmath::cos(dmath::PI * u) * if same { 1.6 } else { 1.0 };
        let pose = cat_pose(&LEAPS, &FALLS, seg(u, 0.75, 1.0));
        let grown = lerp(fits(from), if next.is_none() { size } else { fits(to) }, u);
        cat(fx, fly.at(u), dir, steep, grown, &pose, 1.0, 0.0);
        let mid = fly.at(u);
        fx.streaks(
            (mid.0 - 50.0 * dir, mid.1, mid.2 + 30.0),
            if dir > 0.0 { 0.0 } else { dmath::PI },
            60.0,
            30.0,
            WHITE,
            0.5 * bump(u),
        );
        return;
    }
    if let Some(n) = next {
        let down = spring(seg(b, lands, lands + 0.12));
        let mut pose = cat_pose(&FALLS, &CLINGS, down);
        pose[1].1 += 10.0;
        cat(fx, to, -n.dir, 0.0, fits(to), &pose, 1.0, 0.0);
        return;
    }
    // home and dry: it licks nothing and looks at nobody
    let down = spring(seg(b, lands, lands + 0.25));
    let wet = there(b, SHAKE + 0.1, SHAKE + 0.8, 0.1);
    let mut pose = cat_pose(&cat_pose(&FALLS, &SITS, down), &CLINGS, 0.25 * wet);
    pose[9].0 += 8.0 * wave(0.5 * b);
    let sits = moved(sits, (5.0 * wet * wave(6.0 * b), 0.0, 8.0 * wet));
    let gone = size * (1.0 - ei(seg(b, GONE - 0.35, GONE - 0.05)));
    let lids = if (lands + 0.5..SHAKE).contains(&b) { 1.0 } else { 0.0 };
    cat(fx, sits, -chase.side, 0.0, 0.92 * gone, &pose, 0.25 + 0.75 * wet, lids);
}

/// The umbrella stands there for the two of them, and he beside it in the rain.
fn home(fx: &mut Fx, s: &Scene, p: &Played, chase: &Chase, b: f64) {
    let from = 1.15;
    if b < from {
        return;
    }
    let ((x, y), size) = chase.home;
    const LONG: f64 = 26.0;
    let stands = 1.55 * (62.0 + LONG);
    let foot = (x - 6.0, y + 2.0);
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let plant = |k: f64| (foot.0, foot.1 - h * stands * k, h * stands * k);
    let mine = s.mid(p.who);
    let u = eo(seg(b, from, STANDS_BY - 0.1));
    let goes = 1.0 - ei(seg(b, GONE - 0.4, GONE));
    let open = spring(seg(b, STANDS_BY - 0.1, STANDS_BY + 0.25)) * (1.0 - ei(seg(b, GONE - 0.5, GONE - 0.2)));
    let k = size * goes;
    let to = plant(k);
    let at = (
        lerp(mine.0, to.0, u),
        lerp(mine.1 + 30.0, to.1, u),
        lerp(mine.2, to.2, u) + 50.0 * bump(u),
    );
    let mut umbrella = Umbrella::upright(at, (1.0 - u) * 0.8, lerp(0.8, 1.55 * k, u), open);
    umbrella.long = LONG;
    umbrella.draw(fx);
    if u >= 1.0 {
        fx.floor().ellipse(foot, 14.0 * k, 8.0 * k, INK, 0.7);
    }
    // it drips off him
    let wet = there(b, STANDS_BY, GONE, 0.2);
    if wet > 0.0 {
        let (tx, ty, th) = s.top(p.who);
        for i in 0..8u32 {
            let v = (1.7 * b + f64::from(i) / 8.0 + 0.3 * dice(9, u64::from(i))).rem_euclid(1.0);
            let dx = 74.0 * (f64::from(i) / 7.0 - 0.5);
            // half of it falls on him, half of it off him
            let (a, z) = if i % 2 == 0 {
                (th + 130.0, th - 4.0)
            } else {
                (40.0, 3.0)
            };
            drop(fx, (tx + dx, ty + 40.0, lerp(a, z, v)), (0.0, 0.0, -1.0), 5.5 * wet);
        }
        let pool = seg(b, STANDS_BY, STANDS_BY + 0.8) * (1.0 - seg(b, GONE - 0.4, GONE));
        fx.light()
            .ellipse((tx, s.foot(p.who).1 + 14.0), 58.0 * pool, 28.0 * pool, WATER, 0.35);
    }
}
