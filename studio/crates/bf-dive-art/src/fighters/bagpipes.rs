//! Bagpipes, the Highland games: a bag of tartan that flies off like a balloon or swells over nine squares until it bursts, three
//! sheep to count, and a tree trunk with somebody on its tip.

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => hot_air(fx, s, p, b),
        Slot::Lv2 => counting_sheep(fx, s, p, b),
        Slot::Lv3 => highland_fling(fx, s, p, b),
        Slot::Low => bag_swells(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "asleep" => asleep(fx, s, it, b),
        "log" => log_lies(fx, s, it, b),
        "bag" => giant_bag(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => in_the_air(s, p, b, who),
        Slot::Lv2 => under_the_sheep(p, b, who),
        Slot::Lv3 => flung(s, p, b, who),
        Slot::Low => pressed(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "asleep" => sleeping(s, it, b, who),
        "bag" => in_the_bag(s, it, b, who),
        _ => Body::SAME,
    }
}

// ---- the bag and its pipes

/// Its tartan: red with bands of green, darker where two of them cross, and yellow threads between.
const CLOTH: V3 = [216.0, 32.0, 46.0];
const GREEN: V3 = [16.0, 118.0, 72.0];
const CROSS: V3 = [10.0, 60.0, 48.0];
const THREAD: V3 = [255.0, 220.0, 92.0];
/// Its pipes.
const PIPE: V3 = [44.0, 36.0, 54.0];
const IVORY: V3 = [250.0, 242.0, 222.0];
/// The air it is full of.
const AIR: V3 = [246.0, 246.0, 252.0];

/// The bag, blown up.
struct Bag {
    /// Its middle.
    at: P3,
    /// How far it reaches from there to the side and up the screen.
    r: (f64, f64),
    /// How far it is turned on the screen.
    roll: f64,
    /// How far it has rolled over the floor: its pattern goes along, to the right and to the front.
    rolled: (f64, f64),
    /// How tight it is: 0 as it is woven, 1 stretched and a little paler.
    tight: f64,
    /// How long its three pipes are, and how far they lean apart.
    pipes: (f64, f64),
}

impl Bag {
    /// Its three pipes on its page, the middle one last: where each begins, which way it points, and how long it is.
    fn drones(&self) -> [((f64, f64), f64, f64); 3] {
        let ((rx, ry), (long, apart)) = (self.r, self.pipes);
        [-1.0, 1.0, 0.0].map(|i: f64| {
            let way = dmath::PI / 2.0 - i * apart;
            let foot = (0.62 * rx * dmath::cos(way), 0.62 * ry * dmath::sin(way));
            (foot, way, long * (1.0 - 0.12 * i * i) + 0.38 * ry)
        })
    }

    /// Air that shoots out of its three pipes, `k` (0 to 1) strong: plumes that get wider, and white puffs at their ends.
    fn jets(&self, fx: &mut Fx, k: f64, b: f64, seed: u32) {
        if k < 0.05 {
            return;
        }
        let place = Place::facing(behind(self.at, 6.0), self.roll);
        for (i, (foot, way, long)) in (0_u32..).zip(self.drones()) {
            let far = k * (78.0 + 16.0 * wave(5.0 * b + 0.37 * f64::from(i)));
            let on = |u: f64| place.point(polar(foot, way, long + u * far));
            fx.trail(&[on(-0.05), on(0.35), on(0.8)], 34.0 * k, AIR, 0.95);
            for n in 0..3u32 {
                let u = (4.0 * b + f64::from(n) / 3.0 + 0.2 * f64::from(i)).rem_euclid(1.0);
                fx.puff(
                    on(0.35 + 0.8 * u),
                    k * (13.0 + 12.0 * u),
                    AIR,
                    0.7 * u,
                    u64::from(seed + 7 * i + n),
                );
            }
        }
    }

    fn draw(&self, fx: &mut Fx) {
        let (rx, ry) = self.r;
        if rx < 6.0 || ry < 2.0 {
            return;
        }
        /// How far apart the green bands are, and how far round one can see.
        const STEP: f64 = dmath::PI / 3.0;
        const HALF: f64 = dmath::PI / 2.0 - 0.02;
        let pale = |col: V3| mix(col, WHITE, 0.07 * self.tight);
        let mut t = Tool::new(Place::facing(self.at, self.roll));
        let long = self.pipes.0;
        if long > 1.0 {
            for (foot, way, far) in self.drones() {
                drone(&mut t, foot, way, far, 0.07 * long + 1.6);
            }
            // the pipe with the holes, down at its side
            let foot = (-0.66 * rx, -0.5 * ry);
            let far = 0.62 * long * seg(long, 34.0, 50.0) + 0.2 * ry;
            drone(&mut t, foot, 1.22 * dmath::PI, far, 0.06 * long + 1.6);
        }
        t.oval((0.0, 0.0), rx, ry, pale(CLOTH));
        // (as on a ball that is looked at from a little above)
        let spot = |lon: f64, lat: f64| {
            let (c, up) = (dmath::cos(lat), dmath::sin(lat));
            (rx * c * dmath::sin(lon), ry * (up - 0.2 * c * dmath::cos(lon)))
        };
        let patch = |lon: (f64, f64), lat: (f64, f64)| -> Vec<(f64, f64)> {
            const N: usize = 7;
            let at = |i: usize, (a, z): (f64, f64)| lerp(a, z, i as f64 / N as f64);
            let round = [
                (0..N).map(|i| spot(at(i, lon), lat.0)).collect::<Vec<_>>(),
                (0..N).map(|i| spot(lon.1, at(i, lat))).collect(),
                (0..N).map(|i| spot(at(N - i, lon), lat.1)).collect(),
                (0..N).map(|i| spot(lon.0, at(N - i, lat))).collect(),
            ];
            round.concat()
        };
        let bands = |moved: f64, wide: f64| -> Vec<(f64, f64)> {
            let all = (-3..=3).map(|k| moved.rem_euclid(STEP) + STEP * f64::from(k));
            let seen = all.map(|c| ((c - wide).max(-HALF), (c + wide).min(HALF)));
            seen.filter(|(a, z)| z - a > 0.03).collect()
        };
        let (side, front) = (self.rolled.0 / rx, -self.rolled.1 / ry);
        let (up, across) = (bands(side, 0.16), bands(front - 0.5, 0.16));
        // (darker underneath)
        t.oval((0.0, 0.0), rx - 2.0, ry - 2.0, pale(CLOTH)).flat();
        t.slab(&patch((-HALF, HALF), (-HALF, -0.75)), mix(CLOTH, CROSS, 0.35))
            .flat();
        for &lon in &up {
            t.slab(&patch(lon, (-HALF, HALF)), pale(GREEN)).flat();
        }
        for &lat in &across {
            t.slab(&patch((-HALF, HALF), lat), pale(GREEN)).flat();
        }
        for &lon in &up {
            for &lat in &across {
                t.slab(&patch(lon, lat), pale(CROSS)).flat();
            }
        }
        for lon in bands(side + 0.5 * STEP, 0.04) {
            t.slab(&patch(lon, (-HALF, HALF)), THREAD).flat();
        }
        for lat in bands(front - 0.5 + 0.5 * STEP, 0.04) {
            t.slab(&patch((-HALF, HALF), lat), THREAD).flat();
        }
        t.oval((-0.44 * rx, 0.5 * ry), 0.17 * rx, 0.1 * ry, mix(CLOTH, WHITE, 0.72))
            .flat();
        fx.tool(t);
    }
}

/// One of its black pipes with their rings of ivory on the page of `t`: from `from` toward `way`, `long`.
fn drone(t: &mut Tool, from: (f64, f64), way: f64, long: f64, thick: f64) {
    let at = |u: f64| polar(from, way, long * u);
    t.rod(from, at(0.96), thick, PIPE)
        .rod(at(0.72), at(0.96), 1.4 * thick, PIPE);
    for (u, wide) in [(0.7, 1.25), (0.98, 1.5)] {
        let side = |k: f64| polar(at(u), way + dmath::PI / 2.0, k * wide * thick);
        t.rod(side(-1.0), side(1.0), 0.42 * thick, IVORY);
    }
}

/// A scrap of the tartan at `at`, `r` big, torn all round.
fn scrap(fx: &mut Fx, at: P3, r: f64, roll: f64, seed: u32) {
    let d = |k: u64| dice(seed, 700 + k);
    let mut t = Tool::sized(Place::facing(at, roll), r / 20.0);
    let rim: Vec<(f64, f64)> = (0..11u64)
        .map(|i| {
            let far = if i % 2 == 0 { 21.0 } else { 14.0 };
            let (x, y) = polar((0.0, 0.0), i as f64 * dmath::TAU / 11.0, far * (0.8 + 0.4 * d(i)));
            (1.2 * x, 0.72 * y)
        })
        .collect();
    let (cloth, band) = if d(20) < 0.72 { (CLOTH, GREEN) } else { (GREEN, CROSS) };
    // (its stripes run on over it, all in one direction)
    let across = |x: f64, w: f64| {
        [
            (x - w - 3.0, -9.0),
            (x - w + 3.0, 9.0),
            (x + w + 3.0, 9.0),
            (x + w - 3.0, -9.0),
        ]
    };
    t.slab(&rim, cloth)
        .slab(&across(-6.0, 4.5), band)
        .flat()
        .slab(&across(7.0, 1.4), THREAD)
        .flat();
    fx.tool(t);
}

/// How far it has pumped itself up by beat `b` with its three pumps: 0 to 3.
fn pumped(b: f64) -> f64 {
    let pump = |at: f64| spring(seg(b, at - 0.14, at + 0.46));
    pump(-3.0) + pump(-2.0) + pump(-1.0)
}

/// With every pump it is pressed, and goes up again.
fn pumps(b: f64, last: f64) -> Body {
    let k: f64 = [-3.0, -2.0, -1.0]
        .into_iter()
        .filter(|&at| at < last)
        .map(|at| hop(b, at - 0.22, at + 0.06) - 0.8 * hop(b, at + 0.02, at + 0.4))
        .sum();
    Body {
        squash: (1.0 + 0.14 * k, 1.0 - 0.18 * k),
        ..Body::SAME
    }
}

// ---- Hot air

/// How high the bag over its head has lifted it by beat `b`, with a sway like a balloon's.
fn lifted(b: f64) -> f64 {
    13.0 * pumped(b) + 3.0 * wave(0.5 * b) * seg(b, -2.6, -1.6)
}

/// The way it flies.
struct Flight {
    /// The points it gets to and when, the first and the last on the floor.
    pts: Vec<(f64, P3)>,
}

impl Flight {
    fn of(s: &Scene, p: &Played) -> Option<Flight> {
        let (go, flop) = (p.told("flight")?, p.told("flop")?);
        let &[from, lands] = go.sq.as_slice() else { return None };
        let n = go.n as u32;
        let (far, ways) = (n / 100, [(n / 10 % 10) as u8, (n % 10) as u8]);
        let bumps: Vec<(u32, f64)> = p.all("bump").map(|t| (t.n as u32, t.b)).collect();
        let &(first, hit) = bumps.first()?;
        let mut at = from;
        let mut pts = vec![(go.b, up(s.at(from), lifted(go.b)))];
        for i in 1..=far {
            at = at + Dir(ways[usize::from(i % 2 == 0)]);
            let k = f64::from(i) - f64::from(first);
            let b = if i <= first {
                go.b * (1.0 - f64::from(i) / f64::from(first))
            } else {
                hit + 0.25 * k
            };
            // over whoever it bumps, on its glass
            let on = bumps.iter().any(|t| t.0 == i);
            pts.push((b, up(s.at(at), if on { 76.0 } else { 58.0 })));
        }
        if at == lands {
            pts.pop();
        }
        pts.push((flop.b, up(s.at(lands), 0.0)));
        Some(Flight { pts })
    }

    fn goes(&self) -> f64 {
        self.pts[0].0
    }

    fn ends(&self) -> f64 {
        self.pts[self.pts.len() - 1].0
    }

    /// Where it is at beat `b`: the point under its ball, with its height.
    fn at(&self, b: f64) -> P3 {
        let b = b.clamp(self.goes(), self.ends());
        let i = self.pts.windows(2).position(|w| b <= w[1].0).unwrap_or(0);
        let ((a, p), (z, q)) = (self.pts[i], self.pts[i + 1]);
        let u = seg(b, a, z);
        // (a balloon doesn't fly straight, and the last bit is a drop)
        let last = i + 2 == self.pts.len();
        let (x, y, h) = between(p, q, u);
        let wob = 13.0 * wave(2.6 * b) * bump(u);
        let side = polar((x, y), angle((p.0, p.1), (q.0, q.1)) + dmath::PI / 2.0, wob);
        let h = if last { p.2 * (1.0 - u * u) } else { h };
        up(side, h + if last { 46.0 } else { 20.0 } * bump(u))
    }

    /// Where the bag is from the ball while it flies, in radians from the top of the screen on, clockwise: right behind it, and
    /// over it when it starts and when it drops.
    fn turned(&self, b: f64) -> f64 {
        const SOON: f64 = 0.12;
        let (goes, ends) = (self.goes(), self.ends());
        let (p, q) = (self.at(b - SOON), self.at(b + SOON));
        let up_now = std::f64::consts::FRAC_1_SQRT_2 * ((q.2 - p.2) - (q.1 - p.1));
        let back = dmath::atan2(p.0 - q.0, -up_now);
        let k = eo(seg(b, goes, goes + 0.2)) * (1.0 - seg(b, ends - 0.2, ends));
        k * (back + 0.24 * wave(3.4 * b))
    }
}

fn in_the_air(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(fly) = Flight::of(s, p) else { return Body::SAME };
    if who != p.who {
        // bonk, on its glass
        let Some(bump) = p.all("bump").find(|t| t.who.first() == Some(&who)) else {
            return Body::SAME;
        };
        let u = b - bump.b;
        let k = seg(u, 0.0, 0.06) * (1.0 - seg(u, 0.1, 1.3));
        return Body {
            roll: 34.0 * k * dmath::cos(9.5 * u),
            squash: (1.0 + 0.26 * hop(u, -0.01, 0.4), 1.0 - 0.34 * hop(u, -0.01, 0.4)),
            ..Body::SAME
        };
    }
    let (goes, ends) = (fly.goes(), fly.ends());
    if b < goes {
        // stretched tight, and drawn in for the start
        let k = seg(b, goes - 0.3, goes);
        return pumps(b, goes).and(Body {
            by: (2.6 * wave(11.0 * b) * k, 0.0, lifted(b)),
            roll: 5.0 * wave(0.5 * b) * seg(b, -2.6, -1.6),
            ..Body::SAME
        });
    }
    let (mid, at) = (s.mid(who), fly.at(b));
    // it lies there like a sock, and gets its breath back
    let flat = seg(b, ends - 0.05, ends + 0.02) * (1.0 - spring(seg(b, ends + 0.75, ends + 1.75)));
    let wobble = 0.05 * wave(3.0 * b) * flat;
    Body {
        by: (at.0 - mid.0, at.1 - mid.1, at.2 + MID - mid.2),
        // (a ball's roll goes against the clock, its bag's with it)
        roll: -fly.turned(b).to_degrees(),
        squash: (1.0 + 0.42 * flat + wobble, 1.0 - 0.56 * flat - wobble),
        ..Body::SAME
    }
}

fn hot_air(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(fly) = Flight::of(s, p) else { return };
    let (goes, ends) = (fly.goes(), fly.ends());
    let mid = s.mid(p.who);
    if b < goes {
        // over its head like a hot air balloon, and drawn in for the start
        let full = pumped(b);
        let r = (20.0 + 21.0 * full) * (1.0 - 0.1 * ei(seg(b, goes - 0.25, goes)));
        let shiver = 1.0 + 0.025 * wave(9.0 * b) * seg(full, 2.2, 3.0);
        if b > -3.4 {
            Bag {
                at: over_it(s, mid, r, 0.0),
                r: (r * shiver, 1.08 * r / shiver),
                roll: -0.06 * wave(0.5 * b),
                rolled: (0.0, 0.0),
                tight: full / 3.0,
                pipes: (12.0 + 9.0 * full, 0.42),
            }
            .draw(fx);
        }
        return;
    }
    lost_air(fx, &fly, b, p.sn);
    let start = fly.at(goes);
    cloud(
        fx,
        up((start.0, start.1), 40.0),
        62.0,
        8,
        AIR,
        seg(b, goes, goes + 0.9),
        p.sn,
    );
    if b < ends {
        // the ball ahead, the bag behind it, smaller and smaller, and the air shoots out of its pipes
        let u = seg(b, goes, ends);
        let r = lerp(80.0, 44.0, u);
        let (flaps, roll) = (0.1 * wave(5.0 * b), fly.turned(b));
        let bag = Bag {
            at: over_it(s, mid, r, roll),
            r: (r * (0.94 + flaps), r * (1.06 - flaps)),
            roll,
            // (and it spins)
            rolled: (r * 1.5 * dmath::TAU * u, 0.0),
            tight: 1.0 - u,
            pipes: (44.0, 0.42),
        };
        bag.jets(fx, seg(b, goes, goes + 0.1) * (1.0 - u * u * u), b, p.sn);
        bag.draw(fx);
    } else {
        // the empty sock
        let left = 1.0 - ei(seg(b, ends + 0.9, ends + 1.6));
        let foot = s.foot(p.who);
        let flat = spring(seg(b, ends, ends + 0.4));
        if left > 0.02 {
            Bag {
                at: behind(up(foot, 16.0), 30.0),
                r: (left * lerp(52.0, 92.0, flat), left * lerp(44.0, 24.0, flat)),
                roll: 0.04 * wave(b),
                rolled: (0.0, 0.0),
                tight: 0.0,
                pipes: (42.0 * left, lerp(0.42, 1.3, flat)),
            }
            .draw(fx);
        }
        fx.dust(foot, 74.0, seg(b, ends, ends + 0.9), u64::from(p.sn));
        cloud(fx, up(foot, 20.0), 54.0, 6, AIR, seg(b, ends, ends + 0.9), p.sn + 9);
    }
    for (i, t) in p.all("bump").enumerate() {
        let Some(&foe) = t.who.first() else { continue };
        let (x, y, _) = s.mid_at(foe, p.one + t.b * s.beat);
        let (at, age) = ((x, y + 4.0, 2.0 * MID - 4.0), (b - t.b) * s.beat);
        fx.blow(
            at,
            None,
            THREAD,
            if i == 0 { 1.2 } else { 0.9 },
            age,
            u64::from(p.sn) + i as u64,
        );
    }
}

/// The middle of its bag, `r` big, over the ball whose middle is `mid`, the two of them turned by `roll`; at the back of the stage
/// it stays under the edge of the picture.
fn over_it(s: &Scene, mid: P3, r: f64, roll: f64) -> P3 {
    let room = headroom(s, (mid.0, mid.1, 0.0)) - mid.2 - 1.5 * r;
    let far = (0.82 * r + 12.0).min(room.max(10.0));
    let (x, z) = (far * dmath::sin(roll), far * dmath::cos(roll));
    behind((mid.0 + x, mid.1, mid.2 + z), 34.0 + far)
}

/// The air it has lost on its way, seen where the bag has passed: a thin line of light, and white puffs that swell and fade.
fn lost_air(fx: &mut Fx, fly: &Flight, b: f64, seed: u32) {
    const EVERY: f64 = 0.055;
    const PASSES: f64 = 0.28;
    let (goes, ends) = (fly.goes(), fly.ends());
    let on = |at: f64| {
        let (x, y, h) = fly.at(at);
        behind((x, y, h + 34.0), 30.0)
    };
    let (from, to) = ((b - 1.0).max(goes), (b - PASSES).min(ends));
    if to - from > 0.03 {
        let line: Vec<P3> = (0..=24).map(|i| on(lerp(from, to, f64::from(i) / 24.0))).collect();
        fx.trail(&line, 13.0, AIR, 0.55 * (1.0 - seg(b, ends, ends + 0.7)));
    }
    let n = ((ends - goes) / EVERY).max(0.0) as u32;
    for i in 0..n {
        let at = goes + EVERY * f64::from(i);
        let Some(u) = after(b, at + PASSES, 0.95) else {
            continue;
        };
        let (x, y, h) = on(at);
        let side = |k: u64| 26.0 * (dice(seed, 40 * k + u64::from(i)) - 0.5);
        let r = lerp(27.0, 17.0, f64::from(i) / f64::from(n));
        fx.puff(
            (x + side(1), y, h + side(2)),
            r,
            AIR,
            0.75 * u + 0.05,
            u64::from(seed * 5 + i),
        );
    }
}

// ---- COUNTING SHEEP

/// When the three of them are over its head.
const OVER: [f64; 3] = [-2.0, -1.0, 0.0];
/// How long before that one pops out of the bag, and leaves the boards beside it.
const OUT: f64 = 1.2;
const LEAPS: f64 = 0.5;
/// How far beside it.
const BESIDE: f64 = 112.0;

/// A sheep: fat, white and woolly, with a black face.
struct Sheep {
    /// The point under its feet.
    at: P3,
    /// Its size: at 1 it is about as long as a fighter's ball.
    size: f64,
    /// How fat it is beside that.
    fat: f64,
    /// Whether it looks to the right (1) or to the left (-1).
    face: f64,
    /// Turned by this much, its nose down.
    roll: f64,
    /// Its legs go by this, in beats, and how far they are stretched out in a jump.
    trot: f64,
    leap: f64,
    /// Flat on its belly with its eyes shut.
    sleeps: bool,
}

const WOOL: V3 = [252.0, 250.0, 250.0];
const FACE: V3 = [48.0, 42.0, 58.0];

impl Sheep {
    fn draw(&self, fx: &mut Fx) {
        if self.size < 0.05 {
            return;
        }
        let (f, fat) = (self.face, self.fat);
        let mut t = Tool::sized(Place::facing(self.at, self.roll * f), self.size);
        let low = if self.sleeps { -14.0 } else { 0.0 };
        for (i, x) in [-19.0, -9.0, 11.0, 21.0].into_iter().enumerate() {
            let hip = (f * x * fat, 20.0 + low);
            let foot = if self.sleeps {
                // (spread out to both sides)
                (f * (x * fat + if x < 0.0 { -17.0 } else { 14.0 }), 8.0 + low)
            } else {
                let step = wave(2.0 * self.trot + [0.0, 0.5, 0.25, 0.75][i]);
                let run = (x * fat + 7.0 * step, 5.0 * step.max(0.0));
                let jump = (x * fat + if x < 0.0 { -17.0 } else { 17.0 }, 11.0);
                (f * lerp(run.0, jump.0, self.leap), lerp(run.1, jump.1, self.leap))
            };
            t.rod(hip, foot, 4.4, FACE);
        }
        // her wool: a cloud
        let c = (0.0, 32.0 + low);
        let (rx, ry) = (27.0 * fat, 16.0 * (0.5 + 0.5 * fat));
        t.dot((-f * (rx + 9.0), c.1 + 4.0), 8.0, WOOL);
        for i in 0..9 {
            let a = f64::from(i) * dmath::TAU / 9.0 + 0.3;
            let at = (c.0 + rx * dmath::cos(a), c.1 + ry * dmath::sin(a));
            let shade = seg(dmath::sin(a), 0.4, -1.0);
            t.dot(
                at,
                11.5 * (0.6 + 0.4 * fat),
                mix(WOOL, [196.0, 190.0, 214.0], 0.75 * shade),
            );
        }
        t.oval(c, rx + 3.0, ry + 3.0, WOOL);
        // her black face with an ear, a curl over it, and one big eye
        let head = (f * (rx + 9.0), c.1 + if self.sleeps { -4.0 } else { 9.0 });
        let nose = (head.0 + f * 13.0, head.1 - 8.0);
        t.taper(
            &[(head.0 - f * 8.0, head.1 + 5.0), (head.0 - f * 21.0, head.1 + 1.0)],
            5.0,
            3.0,
            FACE,
        )
        .taper(&[head, nose], 11.5, 8.0, FACE)
        .dot((head.0 - f * 4.0, head.1 + 11.0), 8.0, WOOL);
        let eye = (head.0 + f * 4.0, head.1 + 2.0);
        if self.sleeps {
            t.rod((eye.0 - 4.0, eye.1), (eye.0 + 4.0, eye.1 - f), 1.5, IVORY);
        } else {
            t.dot(eye, 4.8, WHITE)
                .dot((eye.0 + f * 1.6, eye.1 - 0.5), 2.5, [20.0, 16.0, 28.0]);
        }
        fx.tool(t);
    }
}

/// The way the sheep go: from beside whoever is at `foot` to its other side.
struct Leap {
    foot: (f64, f64),
    /// 1: from the left to the right.
    face: f64,
}

impl Leap {
    fn of(s: &Scene, from: (f64, f64), foot: (f64, f64)) -> Leap {
        let boards = |face: f64| s.geo.holds((foot.0 - face * BESIDE, foot.1));
        let face = if from.0 <= foot.0 { 1.0 } else { -1.0 };
        let face = if boards(face) || !boards(-face) { face } else { -face };
        Leap { foot, face }
    }

    /// Where it takes off (-1), and where it lands (1).
    fn side(&self, k: f64) -> P3 {
        (self.foot.0 + k * self.face * BESIDE, self.foot.1 + 8.0, 0.0)
    }

    /// Away over the boards, `beats` after it has landed at `from`: where it is then, and what is left of it. Past the edge of
    /// the stage it falls.
    fn away(&self, s: &Scene, from: P3, beats: f64) -> (P3, f64) {
        let x = from.0 + self.face * 130.0 * beats;
        let deep = if s.geo.holds((x, from.1)) {
            0.0
        } else {
            -260.0 * beats * beats
        };
        ((x, from.1, from.2 + deep), 1.0 - ei(seg(beats, 0.7, 1.0)))
    }
}

/// How big the three are.
const SHEEP: [(f64, f64); 3] = [(1.0, 1.0), (1.0, 1.05), (1.35, 1.3)];

fn counting_sheep(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some((&foe, &q)) = p.told("sheep").and_then(|t| Some((t.who.first()?, t.sq.first()?))) else {
        return;
    };
    let leap = Leap::of(s, s.at(p.at), s.at(q));
    let room = headroom(s, up(leap.foot, 0.0));
    for (i, over) in OVER.into_iter().enumerate() {
        let (size, fat) = SHEEP[i];
        let (third, at) = (i == 2, b - over);
        // out of its bag with a puff
        let from = s.mid_at(p.who, p.one + (over - OUT) * s.beat);
        let from = up((from.0, from.1), 2.0 * MID);
        cloud(
            fx,
            from,
            38.0,
            5,
            AIR,
            seg(b, over - OUT, over - OUT + 0.8),
            p.sn + i as u32,
        );
        if at < -OUT || (third && at >= 0.0) {
            continue;
        }
        let mut she = Sheep {
            at: from,
            size,
            fat,
            face: leap.face,
            roll: 0.0,
            trot: b,
            leap: 1.0,
            sleeps: false,
        };
        let takes_off = leap.side(-1.0);
        if at < -LEAPS {
            let u = seg(at, -OUT, -LEAPS - 0.08);
            she.at = Throw::new(from, takes_off, 46.0).at(u);
            she.size *= 0.35 + 0.65 * eo(1.4 * u);
            she.leap = 1.0 - seg(u, 0.85, 1.0);
        } else if at < if third { 0.0 } else { LEAPS } {
            // (the third one jumps too late, and comes down on top of it)
            let over = (room - 62.0 * size).clamp(96.0, 132.0);
            let fly = if third {
                Throw::new(takes_off, up((leap.foot.0, leap.foot.1 + 2.0), 72.0), over - 44.0)
            } else {
                Throw::new(takes_off, leap.side(1.0), over)
            };
            let u = seg(at, -LEAPS, if third { 0.0 } else { LEAPS });
            she.at = fly.at(u);
            she.leap = bump(0.12 + 0.76 * u).min(1.0);
            she.roll = 0.42 * (2.0 * u - 1.0) * if third { 0.4 } else { 1.0 };
        } else {
            let (at, left) = leap.away(s, leap.side(1.0), at - LEAPS);
            (she.at, she.leap) = (at, 0.0);
            she.size *= left;
        }
        she.draw(fx);
        for (land, k) in [(-LEAPS - 0.08, -1.0), (LEAPS, 1.0)] {
            let (x, y, _) = leap.side(k);
            if s.geo.holds((x, y)) && !(third && k > 0.0) {
                fx.dust((x, y), 34.0, seg(at, land, land + 0.6), u64::from(p.sn) + i as u64);
            }
        }
        let (gone, _) = leap.away(s, leap.side(1.0), 0.95);
        cloud(
            fx,
            up((gone.0, gone.1), 24.0),
            30.0,
            5,
            WOOL,
            seg(at, LEAPS + 0.85, LEAPS + 1.6),
            p.sn * 3 + i as u32,
        );
    }
    if b >= 0.0 {
        // whump
        let (foot, age) = (s.foot_at(foe, p.one), b * s.beat);
        fx.blow(up(foot, 2.0 * MID), None, WOOL, 1.15, age, p.sn.into());
        cloud(fx, up(foot, 74.0), 84.0, 11, WOOL, seg(b, 0.0, 1.3), p.sn * 7);
        fx.shock(foot, 130.0, seg(age, 0.0, 0.4), [190.0, 200.0, 255.0]);
        fx.dust(foot, 88.0, seg(b, 0.02, 1.1), u64::from(p.sn) * 3);
    }
}

fn under_the_sheep(p: &Played, b: f64, who: usize) -> Body {
    if who == p.who {
        // it pumps each of them out
        let k: f64 = OVER
            .iter()
            .map(|over| hop(b, over - OUT - 0.2, over - OUT + 0.35))
            .sum();
        return Body {
            squash: (1.0 + 0.16 * k, 1.0 - 0.2 * k),
            roll: 6.0 * there(b, -3.4, 0.4, 0.4) * wave(0.5 * b),
            ..Body::SAME
        };
    }
    if p.told("sheep").and_then(|t| t.who.first()) != Some(&who) {
        return Body::SAME;
    }
    // it ducks under the two, and is flattened by the third
    let ducks = hop(b, -2.4, -1.6) + hop(b, -1.4, -0.6);
    let flat = hop(b, -0.02, 0.6);
    Body {
        squash: (1.0 + 0.1 * ducks + 0.42 * flat, 1.0 - 0.16 * ducks - 0.52 * flat),
        ..Body::SAME
    }
}

/// How deep it sleeps, and how full of breath the two of them are.
fn dreams(it: &Stay, b: f64) -> (f64, f64) {
    let k = spring(seg(b, 0.15, 0.9)) * (1.0 - eo(seg(b, it.goes, it.goes + 0.3)));
    (k, 0.5 + 0.5 * wave(0.5 * b - 0.25))
}

fn sleeping(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        return Body::SAME;
    }
    let (k, breath) = dreams(it, b);
    Body {
        roll: 74.0 * k,
        squash: (1.0 + k * (0.13 - 0.05 * breath), 1.0 - k * (0.2 - 0.1 * breath)),
        tint: dyed(s.color(who), [104.0, 112.0, 196.0], 0.42 * k),
        by: (0.0, 0.0, 46.0 * hop(b, it.goes, it.goes + 0.5)),
        ..Body::SAME
    }
}

fn asleep(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    let (size, fat) = SHEEP[2];
    let (out, (k, breath)) = (b - it.goes, dreams(it, b));
    let foot = s.foot(on);
    let leap = Leap::of(s, s.foot_at(it.by, it.from), foot);
    let lies = |lift: f64| (foot.0 - 4.0 * leap.face, foot.1 + 6.0, 60.0 + lift);
    if out < 0.0 {
        let she = Sheep {
            at: lies(8.0 * breath * k + 20.0 * hop(b, 0.05, 0.4)),
            size: size * (1.0 + 0.04 * breath),
            fat: fat * (1.0 + 0.2 * hop(b, -0.05, 0.4)),
            face: leap.face,
            roll: 0.0,
            trot: 0.0,
            leap: 0.0,
            sleeps: b > 0.25,
        };
        she.draw(fx);
        if b > 0.8 {
            // a bubble at her nose, bigger with every breath
            let r = 4.0 + 13.0 * breath;
            let nose = (
                foot.0 + leap.face * (72.0 + 0.6 * r),
                foot.1 + 16.0,
                70.0 + 8.0 * breath,
            );
            let mut t = Tool::new(Place::facing(nose, 0.0));
            t.dot((0.0, 0.0), r, [150.0, 214.0, 255.0])
                .dot((-0.3 * r, 0.34 * r), 0.3 * r, WHITE)
                .hot();
            fx.tool(t);
        }
        moon(fx, s, it, b);
        fx.lit(up(foot, 90.0), [120.0, 130.0, 255.0], 0.7 * k, 90.0);
        return;
    }
    // up she jumps, and trots off
    let from = lies(0.0);
    let (at, left, jumps) = if out < LEAPS {
        (
            Throw::new(from, leap.side(1.0), 70.0).at(seg(out, 0.0, LEAPS)),
            1.0,
            1.0,
        )
    } else {
        let (at, left) = leap.away(s, leap.side(1.0), out - LEAPS);
        (at, left, 0.0)
    };
    let she = Sheep {
        at,
        size: size * left,
        fat,
        face: leap.face,
        roll: 0.0,
        trot: b,
        leap: jumps,
        sleeps: false,
    };
    she.draw(fx);
    let (gone, _) = leap.away(s, leap.side(1.0), 0.95);
    cloud(
        fx,
        up((gone.0, gone.1), 24.0),
        38.0,
        6,
        WOOL,
        seg(out, LEAPS + 0.85, LEAPS + 1.45),
        it.id,
    );
}

/// A crescent moon and two stars over the two of them, up and down with the beat.
fn moon(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let k = spring(seg(b, 0.7, 1.3)) * (1.0 - seg(b, it.goes - 0.25, it.goes));
    let Some(&on) = it.came.who.first() else { return };
    if k < 0.05 {
        return;
    }
    let (x, y) = s.foot(on);
    let high = (headroom(s, (x, y, 0.0)) - 24.0).clamp(130.0, 168.0) + 5.0 * wave(0.5 * b);
    let mut t = Tool::sized(Place::facing((x - 34.0, y, high), -0.35 + 0.08 * wave(0.25 * b)), k);
    let bow =
        |r: f64, c: f64, a0: f64, a1: f64| (0..=10).map(move |i| polar((c, 0.0), lerp(a0, a1, f64::from(i) / 10.0), r));
    let half = 0.62 * dmath::PI;
    let pts: Vec<(f64, f64)> = bow(19.0, 0.0, dmath::PI - half, dmath::PI + half)
        .chain(bow(16.5, 9.0, dmath::PI + 0.72 * half, dmath::PI - 0.72 * half))
        .collect();
    t.slab(&pts, [255.0, 232.0, 132.0]);
    fx.tool(t);
    for (dx, dh, r) in [(22.0, 8.0, 8.0), (4.0, 28.0, 6.0)] {
        little_star(
            fx,
            (x + dx, y, high + dh - 4.0 * wave(0.5 * b)),
            r * k,
            0.2 * wave(0.25 * b),
            [255.0, 246.0, 200.0],
        );
    }
}

// ---- HIGHLAND FLING

const BARK: V3 = [142.0, 88.0, 50.0];
const SPLIT: V3 = [244.0, 206.0, 146.0];
const DEEP: V3 = [92.0, 54.0, 34.0];

/// When the trunk gets under it, when it stands, and when it starts to fall.
const UNDER: f64 = -2.45;
const STANDS: f64 = -1.8;
const FALLS: f64 = -0.45;
/// How far past the tip the middle of the one on it is.
const SITS: f64 = 40.0;

/// The trunk while it is in the Bagpipes' arms.
struct Caber {
    /// Its foot.
    foot: (f64, f64),
    /// Which way it points, one unit long.
    way: P3,
    /// How long it is.
    long: f64,
}

impl Caber {
    fn of(s: &Scene, p: &Played, b: f64) -> Option<Caber> {
        let t = p.told("trunk")?;
        let (&[foot, tip], &foe) = (t.sq.as_slice(), t.who.first()?) else {
            return None;
        };
        let (foot, tip) = (s.at(foot), s.at(tip));
        let its = s.foot_at(foe, p.one + (UNDER - 0.05) * s.beat);
        let (near, far) = (dist(foot, its), dist(foot, tip));
        // upright it is as long as there is room under the ribbon with the move's name; at the back of the stage it leans over
        // to the side instead
        const SHORT: f64 = 190.0;
        let room = headroom(s, up(foot, 0.0)) - 2.0 * SITS - 20.0;
        let tall = room.clamp(SHORT, 330.0);
        let right = foot.0 + SHORT < s.geo.x1() + 30.0;
        let leans = dmath::acos((room / SHORT).clamp(0.45, 1.0)) * if right { 1.0 } else { -1.0 };
        let (rises, falls) = (eo(seg(b, UNDER, STANDS)), ei(seg(b, FALLS, 0.0)));
        let one = |q: (f64, f64)| {
            (
                (q.0 - foot.0) / dist(foot, q).max(1.0),
                (q.1 - foot.1) / dist(foot, q).max(1.0),
            )
        };
        let (from, to) = (one(its), one(tip));
        let a = rises * dmath::PI / 2.0;
        let leans = leans * eo(seg(b, UNDER + 0.2, STANDS));
        // it sways to the left, to the right, a little back, and falls (beside the edge of the stage it can't sway far)
        let room = |x: f64| ((x - 70.0) / (tall + SITS)).clamp(0.02, 0.27);
        let (left, right) = (room(foot.0 - s.geo.x0), room(s.geo.x1() - foot.0));
        let sways = right * hop(b, -1.1, -0.4) - left * hop(b, -1.75, -1.0);
        let back = -0.12 * hop(b, FALLS - 0.2, FALLS + 0.3);
        let flat = (
            dmath::cos(a) * from.0 + dmath::sin(leans) + sways + back * to.0,
            dmath::cos(a) * from.1 + back * to.1,
        );
        let f = falls * dmath::PI / 2.0;
        let way = (
            flat.0 * dmath::cos(f) + to.0 * dmath::sin(f),
            flat.1 * dmath::cos(f) + to.1 * dmath::sin(f),
            dmath::sin(a) * dmath::cos(leans) * dmath::cos(f),
        );
        let l = (way.0 * way.0 + way.1 * way.1 + way.2 * way.2).sqrt().max(1e-6);
        let long = lerp(lerp(near - SITS, tall, eo(seg(b, UNDER, STANDS))), far - SITS, falls);
        Some(Caber {
            foot,
            way: (way.0 / l, way.1 / l, way.2 / l),
            long,
        })
    }

    /// The point `far` along it.
    fn at(&self, far: f64) -> P3 {
        (
            self.foot.0 + self.way.0 * far,
            self.foot.1 + self.way.1 * far,
            16.0 + self.way.2 * far,
        )
    }

    /// The middle of the ball that sits on its tip.
    fn sits(&self) -> P3 {
        let (x, y, h) = self.at(self.long + SITS);
        (x, y, (h - 16.0).max(MID))
    }
}

fn flung(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(caber) = Caber::of(s, p, b) else {
        return Body::SAME;
    };
    if who == p.who {
        // down under it, up with it, and it leans as the trunk does
        let ducks = hop(b, UNDER - 0.35, UNDER + 0.3) + 0.5 * hop(b, FALLS - 0.15, FALLS + 0.45);
        let up = there(b, UNDER, 0.1, 0.25);
        return Body {
            squash: (1.0 + 0.16 * ducks, 1.0 - 0.22 * ducks),
            roll: -42.0 * caber.way.0 * up * (1.0 - seg(b, FALLS + 0.25, 0.0)),
            by: (1.6 * wave(7.0 * b) * up, 0.0, 0.0),
            ..Body::SAME
        };
    }
    let foe = p.told("trunk").and_then(|t| t.who.first());
    let hit = p.blows.iter().any(|h| h.who == who);
    if foe != Some(&who) {
        // under the trunk
        let flat = if hit { hop(b, -0.02, 0.9) } else { 0.0 };
        return Body {
            squash: (1.0 + 0.45 * flat, 1.0 - 0.6 * flat),
            ..Body::SAME
        };
    }
    if b < UNDER {
        return Body::SAME;
    }
    if b < 0.0 {
        let (at, mid) = (caber.sits(), s.mid(who));
        return Body {
            by: (at.0 - mid.0, at.1 - mid.1, at.2 - mid.2),
            // (it clings to the tip, and shakes)
            roll: -60.0 * caber.way.0 * caber.way.2 + 5.0 * wave(6.0 * b) * there(b, STANDS, FALLS, 0.2),
            ..Body::SAME
        };
    }
    // off the end, twice up in the air
    let side = if caber.way.0 < 0.0 { -1.0 } else { 1.0 };
    let flat = hop(b, -0.05, 0.22) + 0.6 * hop(b, 0.62, 0.86);
    Body {
        by: (0.0, 0.0, 78.0 * hop(b, 0.08, 0.7) + 24.0 * hop(b, 0.74, 1.1)),
        roll: -side * 360.0 * seg(b, 0.08, 0.7),
        squash: (1.0 + 0.34 * flat, 1.0 - 0.4 * flat),
        ..Body::SAME
    }
}

fn highland_fling(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(caber) = Caber::of(s, p, b) else { return };
    let foot = caber.foot;
    if (UNDER - 0.5..0.0).contains(&b) {
        // it comes out from under the Bagpipes, foot behind its ball as long as it stands
        let grows = eo(seg(b, UNDER - 0.5, UNDER));
        let z = caber.way.2;
        let start = caber.at(lerp(46.0, 30.0, z));
        let end = caber.at(lerp(48.0, caber.long, grows));
        trunk(fx, behind(start, 14.0 * z), end, 1.0, caber.way);
        if b > FALLS {
            // the tip goes down with a whoosh
            let trail: Vec<P3> = (0..=8)
                .filter_map(|i| Caber::of(s, p, (b - 0.03 * (8.0 - f64::from(i))).max(FALLS)))
                .map(|c| c.at(c.long + 0.5 * SITS))
                .collect();
            fx.trail(&trail, 46.0, WHITE, 0.6);
        }
    }
    fx.dust(foot, 60.0, seg(b, UNDER, UNDER + 0.9), p.sn.into());
    let Some(age) = Some(b * s.beat).filter(|&a| a >= 0.0) else {
        return;
    };
    let tip = p.told("trunk").and_then(|t| t.sq.get(1)).map_or(foot, |&q| s.at(q));
    // whump, all along
    let far = dist(foot, tip);
    let many = (far / 90.0).round().max(1.0) as u32;
    for i in 1..=many {
        let at = along(foot, tip, f64::from(i) / f64::from(many));
        if fx.over_boards(at) {
            let seed = u64::from(p.sn * 3 + i);
            fx.dust(at, 70.0, seg(b, 0.0, 1.1), seed);
            fx.shock(at, 96.0, seg(age, 0.0, 0.36), SPLIT);
            fx.chips(up(at, 16.0), None, age, 0.8, 5, 300.0, BARK, seed);
        }
    }
    let way = angle(foot, tip);
    fx.blow(up(polar(tip, way, -30.0), 26.0), Some(way), GOLD, 1.4, age, p.sn.into());
    fx.shock(tip, 190.0, seg(age, 0.0, 0.5), GOLD);
    fx.flash(up(tip, 60.0), GOLD, 2.0, 170.0, age);
}

/// The trunk from `foot` to `tip`, `k` of its thickness, pointing toward `way`: bark with its cracks, two stubs of branches, and
/// where it is sawn off.
fn trunk(fx: &mut Fx, foot: P3, tip: P3, k: f64, way: P3) {
    const R: (f64, f64) = (24.0, 17.0);
    const N: usize = 9;
    let r = |u: f64| k * lerp(R.0, R.1, u);
    let spot = |u: f64| between(foot, tip, u);
    let pts: Vec<(P3, f64)> = (0..=N).map(|i| i as f64 / N as f64).map(|u| (spot(u), r(u))).collect();
    fx.pipe(&pts, BARK, 0.0);
    let page = |u: f64| Place::axis(behind(spot(u), -R.0 * 1.2), way);
    for (i, (u, side, long)) in [
        (0.12, 0.35, 0.10),
        (0.30, -0.30, 0.13),
        (0.47, 0.42, 0.09),
        (0.62, -0.1, 0.12),
        (0.80, 0.30, 0.09),
    ]
    .into_iter()
    .enumerate()
    {
        let l = dist((foot.0, foot.1 + foot.2), (tip.0, tip.1 + tip.2)) * long;
        let mut t = Tool::new(page(u));
        t.rod((-0.5 * l, side * r(u)), (0.5 * l, side * r(u) + 1.5), 2.2 * k, DEEP)
            .flat();
        if i == 1 || i == 3 {
            // a stub, with its pale end
            let from = (10.0, 0.75 * r(u));
            t.rod(from, (18.0, 1.5 * r(u)), 5.5 * k, BARK)
                .dot((19.0, 1.56 * r(u)), 4.6 * k, SPLIT);
        }
        fx.tool(t);
    }
    for (u, out) in [(0.0, -1.0), (1.0, 1.0)] {
        // (the more it points at the camera, the rounder the cut; the far one can't be seen)
        let seen = out * (way.2 - way.1) * std::f64::consts::FRAC_1_SQRT_2;
        if seen < -0.2 {
            continue;
        }
        let open = seen.clamp(0.3, 1.0);
        let mut t = Tool::new(Place::axis(behind(spot(u), -3.0), way));
        t.oval((0.0, 0.0), open * 0.92 * r(u), 0.92 * r(u), SPLIT)
            .oval((0.0, 0.0), open * 0.5 * r(u), 0.5 * r(u), mix(SPLIT, BARK, 0.45))
            .flat()
            .oval((0.0, 0.0), open * 0.22 * r(u), 0.22 * r(u), SPLIT)
            .flat();
        fx.tool(t);
    }
}

fn log_lies(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let &[foot, tip, ..] = it.came.sq.as_slice() else {
        return;
    };
    let (foot, tip) = (s.at(foot), s.at(tip));
    let (way, far, out) = (angle(foot, tip), dist(foot, tip), b - it.goes);
    let along_it = (dmath::cos(way), dmath::sin(way), 0.0);
    let (a, z) = (polar(foot, way, 46.0), polar(foot, way, far - SITS));
    if out < 0.0 {
        // it jumps once as it lands, and a little on every beat
        let h = 20.0 + 22.0 * hop(b, 0.0, 0.42) + 3.0 * hop(b.rem_euclid(1.0), 0.0, 0.3);
        trunk(fx, up(a, h), up(z, h + 5.0 * hop(b, 0.42, 0.7)), 1.0, along_it);
        return;
    }
    // it breaks in three, and they hop off
    let gone = ei(seg(out, 0.45, 1.0));
    for i in 0..3u32 {
        let u = (f64::from(i) + 0.5) / 3.0;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let mid = polar(along(a, z, u), way + dmath::PI / 2.0, side * 34.0 * eo(out / 0.9));
        let turned = way + side * 0.9 * eo(out / 0.9);
        let l = 0.5 * dist(a, z) / 3.4;
        let h = 20.0 + 58.0 * hop(out, 0.0, 0.7);
        if gone < 1.0 {
            let ends = [-l, l].map(|l| up(polar(mid, turned, l), h));
            trunk(
                fx,
                ends[0],
                ends[1],
                0.92 * (1.0 - gone),
                (dmath::cos(turned), dmath::sin(turned), 0.0),
            );
        }
        cloud(fx, up(mid, 26.0), 44.0, 6, SPLIT, seg(out, 0.75, 1.7), it.id * 5 + i);
        fx.chips(
            up(along(a, z, u), 24.0),
            None,
            out * s.beat,
            0.7,
            6,
            260.0,
            BARK,
            u64::from(it.id * 3 + i),
        );
    }
}

// ---- BAG BURST

/// How far the bag reaches when it fills nine squares: to the side and up the screen.
const GIANT: (f64, f64) = (150.0, 112.0);

/// How wide it is before the big beat.
fn swollen(b: f64) -> f64 {
    let k = pumped(b);
    30.0 + 27.0 * k - 12.0 * ei(seg(b, -0.3, 0.0))
}

/// The bag of the one whose ball is at `mid`: behind it, from `r` to the side.
fn bag_of(mid: P3, r: (f64, f64)) -> Bag {
    // (its foot stays on the floor)
    let grown = seg(r.0, 50.0, GIANT.0);
    Bag {
        at: behind((mid.0, mid.1, MID + lerp(14.0, 34.0, grown)), 40.0),
        r,
        roll: 0.0,
        rolled: (0.0, 0.0),
        tight: grown,
        pipes: (lerp(22.0, 62.0, grown), 0.4),
    }
}

fn bag_swells(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    if !(-3.5..0.0).contains(&b) {
        return;
    }
    let (mid, r) = (s.mid(p.who), swollen(b));
    bag_of(mid, (r, 0.86 * r)).draw(fx);
    let foot = (mid.0, mid.1);
    for (i, at) in [-3.0, -2.0, -1.0].into_iter().enumerate() {
        fx.shock(foot, 80.0 + 26.0 * i as f64, seg(b, at, at + 0.7), CLOTH);
        // air goes in at its side
        if let Some(u) = after(b, at - 0.25, 0.6) {
            fx.puff(
                (foot.0 - 0.8 * r, foot.1 + 20.0, 40.0 + 20.0 * u),
                24.0,
                AIR,
                u,
                u64::from(p.sn) + i as u64,
            );
        }
    }
}

/// Whoever stands beside it is pressed thinner with every pump.
fn pressed(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(t) = p.told("swells") else { return Body::SAME };
    if who == p.who {
        let grown = 1.0 + 0.1 * pumped(b) * f64::from(u8::from(b < 0.0));
        return pumps(b, 0.0).and(Body {
            scale: grown,
            ..Body::SAME
        });
    }
    if !t.who.contains(&who) {
        return Body::SAME;
    }
    let me = s.at(t.sq[0]);
    let far = (0.55 * (swollen(b) - 56.0)).max(0.0) * (1.0 - seg(b, 0.0, 0.25));
    let foot = s.foot(who);
    let (x, y) = polar((0.0, 0.0), angle(me, foot), far);
    let k = far / 30.0;
    let flat = 0.5 * hop(b, 0.5, 0.85);
    Body {
        by: (x, y, 0.0),
        squash: (1.0 - 0.26 * k + 0.5 * flat, 1.0 + 0.14 * k - 0.6 * flat),
        ..Body::SAME
    }
}

/// When it bursts, and in whose face.
fn bang(it: &Stay) -> Option<(f64, &Told)> {
    it.all("bursts").next().map(|t| (t.b, t))
}

fn in_the_bag(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    let pop = bang(it);
    let over = pop.map_or(it.goes, |t| t.0);
    let u = b - over;
    if who == it.by {
        if u < 0.0 {
            // tight as a drum
            let grown = 1.3 + 0.24 * spring(seg(b, 0.0, 0.6));
            return Body {
                scale: grown,
                by: (1.5 * wave(8.0 * b), 0.0, 0.0),
                ..Body::SAME
            };
        }
        // limp, and up again
        let flat = 1.0 - spring(seg(u, 0.9, 1.9));
        return Body {
            scale: lerp(1.54, 1.0, eo(seg(u, 0.0, 0.25))),
            squash: (1.0 + 0.36 * flat, 1.0 - 0.5 * flat),
            by: (0.0, 0.0, 34.0 * hop(u, 0.0, 0.35)),
            ..Body::SAME
        };
    }
    let Some((at, t)) = pop else { return Body::SAME };
    let (first, near) = (
        t.who.first() == Some(&who),
        dist(s.at(t.sq[0]), s.foot(who)) < 2.9 * Geo::SQ,
    );
    if !(first || near && s.ring(who) != s.ring(it.by)) {
        return Body::SAME;
    }
    // it is spun round and round, with soot on its glass
    let u = b - at - if first { t.n } else { 0.0 };
    let k = seg(u, 0.0, 0.05) * (1.0 - seg(u, 1.1, 1.9));
    let turns = if first { 720.0 } else { 360.0 };
    let side = if s.foot(who).0 < s.at(t.sq[0]).0 { -1.0 } else { 1.0 };
    Body {
        roll: -side * turns * eo(seg(u, 0.0, 1.2)),
        by: (0.0, 0.0, if first { 58.0 } else { 30.0 } * hop(u, 0.0, 0.6)),
        tint: if first {
            dyed(s.color(who), SOOT, 0.72 * k)
        } else {
            [1.0; 3]
        },
        ..Body::SAME
    }
}

fn giant_bag(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let pop = bang(it);
    let over = pop.map_or(it.goes, |t| t.0);
    let mid = s.mid(it.by);
    let foot = (mid.0, mid.1);
    if let Some(u) = after(b, 0.0, 0.9) {
        // whoomp: everybody out
        let start = it.came.sq.first().map_or(foot, |&q| s.at(q));
        fx.shock(start, 260.0, u, CLOTH);
        fx.shock(start, 330.0, seg(u, 0.0, 0.7), WHITE);
        fx.flash(up(start, 90.0), [255.0, 150.0, 140.0], 2.0, 220.0, b * s.beat);
        for i in 0..8u32 {
            let at = polar(start, f64::from(i) * dmath::TAU / 8.0, 160.0);
            fx.puff(up(at, 14.0 + 20.0 * u), 30.0, AIR, u, u64::from(it.id * 9 + i));
        }
    }
    if b < over {
        // it trembles, and swells a little on every beat
        let grows = spring(seg(b, 0.0, 0.55));
        let beat = b.rem_euclid(1.0);
        let tremble = 0.012 * wave(7.0 * b) + 0.035 * hop(beat, 0.0, 0.45);
        let before = swollen(-1e-3);
        let r = (lerp(before, GIANT.0, grows), lerp(0.86 * before, GIANT.1, grows));
        let came = it.came.sq.first().map_or(foot, |&q| s.at(q));
        let mut bag = bag_of(mid, (r.0 * (1.0 + tremble), r.1 * (1.0 - tremble)));
        bag.rolled = (foot.0 - came.0, foot.1 - came.1);
        bag.roll = 0.02 * wave(0.5 * b);
        bag.draw(fx);
        return;
    }
    // the limp little bag in the middle
    let u = b - over;
    let left = 1.0 - ei(seg(u, 1.1, 1.8));
    if left > 0.03 {
        let flat = spring(seg(u, 0.05, 0.5));
        Bag {
            at: behind(up(foot, 14.0), 30.0),
            r: (left * lerp(110.0, 86.0, flat), left * lerp(60.0, 20.0, flat)),
            roll: 0.05 * wave(0.8 * b),
            rolled: (0.0, 0.0),
            tight: 0.0,
            pipes: (40.0 * left, 1.35),
        }
        .draw(fx);
    }
    let Some((at, t)) = pop else { return };
    let (here, age, seed) = (s.at(t.sq[0]), (b - at) * s.beat, it.id * 13);
    let heart = up(here, 74.0);
    // the bang: a white star, rays, and a ring of scraps
    fx.star(heart, 175.0, WHITE, age, seed.into());
    fx.star(heart, 120.0, THREAD, age - 0.03, u64::from(seed) + 1);
    fx.flash(heart, WHITE, 3.2, 300.0, age);
    fx.shock(here, 330.0, seg(age, 0.0, 0.55), WHITE);
    fx.shock(here, 230.0, seg(age, 0.05, 0.6), CLOTH);
    if let Some(u) = after(age, 0.0, 0.3) {
        for i in 0..14u32 {
            let way = (f64::from(i) + 0.6 * dice(seed, u64::from(i))) * dmath::TAU / 14.0;
            let ray = |far: f64| {
                let (x, y) = polar((0.0, 0.0), way, far);
                (here.0 + x, here.1 + 0.2 * y, 74.0 - 0.95 * y)
            };
            let (a, z) = (lerp(60.0, 230.0, eo(u)), lerp(150.0, 262.0, eo(u)));
            fx.trail(&[ray(a), ray(0.5 * (a + z)), ray(z)], 15.0 * (1.0 - u), WHITE, 1.0 - u);
        }
    }
    cloud(fx, heart, 150.0, 12, AIR, seg(age, 0.0, 0.7), seed);
    for i in 0..24u32 {
        let d = |k: u64| dice(seed + i, k);
        let life = 0.75 + 0.45 * d(1);
        let Some(u) = after(age, 0.0, life) else { continue };
        let way = (f64::from(i) + 0.8 * d(2)) * dmath::TAU / 24.0;
        let far = lerp(70.0, 165.0 + 120.0 * d(3), eo(1.35 * u));
        // (out in a ring, and down again like leaves)
        let h = 74.0 + (60.0 + 90.0 * d(4)) * bump(0.62 * u + 0.12) - 150.0 * u * u;
        let (x, y) = polar(here, way, far);
        let sails = 13.0 * wave(1.6 * u + d(5));
        let at = (x + sails, y, h.max(8.0));
        scrap(
            fx,
            at,
            (17.0 + 9.0 * d(6)) * (1.0 - ei(seg(u, 0.75, 1.0))),
            7.0 * u * (d(7) - 0.5) * 2.0 + sails / 20.0,
            seed + i,
        );
    }
    // whoever stands too far off gets one of the pipes
    let Some(&foe) = t.who.first() else { return };
    let its = s.mid_at(foe, it.from + (at + t.n) * s.beat);
    if t.n > 0.0 && (at..at + t.n).contains(&b) {
        let u = seg(b, at, at + t.n);
        let fly = Throw::new(heart, its, 40.0);
        let mut pipe = Tool::new(Place::axis(fly.at(u), fly.way(u)));
        drone(&mut pipe, (-44.0, 0.0), 0.0, 88.0, 7.5);
        fx.tool(pipe);
        fx.trail(&fly.trail(u, 0.4), 22.0, WHITE, 0.7);
    }
    let hit = (b - at - t.n) * s.beat;
    let (x, y, h) = its;
    fx.blow((x, y + 8.0, h + 14.0), None, CLOTH, 1.4, hit, u64::from(seed) + 5);
    dizzy(
        fx,
        s.top(foe),
        0.6 * b,
        there(b, at + t.n + 0.9, at + t.n + 2.0, 0.2),
        THREAD,
    );
}
