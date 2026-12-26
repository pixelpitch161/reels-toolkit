//! Soprano Sax, the hornets: a swarm that turns into a fist, an arrow or a fly swatter, one sting that blows somebody up, the
//! stripes round the stage that take off, and a ball that is five hornets itself.

use bf_picture::dive::air::{Band, Finish, Form, Part, What};

use super::prelude::*;

pub static ART: Art = Art { play, stay, body, held };

fn play(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    match p.slot {
        Slot::Ability => hive_mind(fx, s, p, b),
        Slot::Lv2 => one_sting(fx, s, p, b),
        Slot::Lv3 => buzz_off(fx, s, p, b),
        Slot::Low => take_five(fx, s, p, b),
    }
}

fn stay(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    match it.came.name.as_str() {
        "swollen" => swollen(fx, s, it, b),
        "five" => five(fx, s, it, b),
        _ => {}
    }
}

fn body(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    match p.slot {
        Slot::Ability => whacked(s, p, b, who),
        Slot::Lv2 => waits_for_it(p, b, who),
        Slot::Lv3 => herded(p, b, who),
        Slot::Low => gets_stripes(s, p, b, who),
    }
}

fn held(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    match it.came.name.as_str() {
        "swollen" => blown_up(s, it, b, who),
        "five" => scattered(it, b, who),
        _ => Body::SAME,
    }
}

const YELLOW: V3 = [255.0, 206.0, 30.0];
const BLACK: V3 = [44.0, 36.0, 46.0];
const WING: V3 = [214.0, 236.0, 255.0];
const GREEN: V3 = [66.0, 200.0, 96.0];
const SORE: V3 = [238.0, 58.0, 62.0];

// ---- hornets

/// A leaf from `p` to `q`, `w` to each side: a wing.
fn leaf(p: (f64, f64), q: (f64, f64), w: f64) -> Vec<(f64, f64)> {
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let l = (dx * dx + dy * dy).sqrt().max(1e-6);
    [
        (0.0, 0.0),
        (0.3, 0.7),
        (0.65, 1.0),
        (0.9, 0.75),
        (1.0, 0.0),
        (0.9, -0.75),
        (0.65, -1.0),
        (0.3, -0.7),
    ]
    .map(|(u, k)| (p.0 + dx * u - dy / l * w * k, p.1 + dy * u + dx / l * w * k))
    .to_vec()
}

/// One hornet.
#[derive(Clone, Copy)]
struct Hornet {
    /// Where its middle is.
    at: P3,
    /// How big it is: 1 is about 56 units from its nose to its tail.
    size: f64,
    /// Which way it looks on the screen: 1 to the right, -1 to the left.
    way: f64,
    /// How far its nose is up, radians.
    nose: f64,
    /// How far its wings have beaten, in turns.
    wings: f64,
}

/// Draws it; with `sax` it has a little green one for a stinger.
fn hornet(fx: &mut Fx, h: Hornet, sax: bool) {
    if h.size < 0.1 {
        return;
    }
    fx.tool(hornet_at(Place::facing(h.at, -h.way * h.nose), h, sax));
}

fn hornet_at(place: Place, h: Hornet, sax: bool) -> Tool {
    let m = |x: f64, y: f64| (h.way * x, y);
    let mut t = Tool::sized(place, h.size);
    if sax {
        t.taper(&[m(-18.0, -2.0), m(-66.0, -15.0)], 11.0, 3.6, GREEN)
            .taper(&[m(-66.0, -15.0), m(-76.0, -18.0)], 3.0, 1.4, BLACK)
            .flat()
            .dot(m(-36.0, -5.0), 3.2, GOLD)
            .flat()
            .dot(m(-49.0, -9.0), 2.8, GOLD)
            .flat();
    } else {
        t.taper(&[m(-22.0, 0.0), m(-41.0, -5.0)], 5.5, 1.0, BLACK).flat();
    }
    let beat = wave(h.wings);
    for (root, tip) in [(-7.0, -26.0), (6.0, -4.0)] {
        t.slab(&leaf(m(root, 12.0), m(tip, 34.0 + 13.0 * beat), 8.5), WING)
            .flat();
    }
    let high = |x: f64| 19.0 * (1.0 - (x / 27.0) * (x / 27.0)).max(0.0).sqrt();
    t.oval((0.0, 0.0), 27.0, 19.0, YELLOW)
        .oval((0.0, 0.0), 27.0, 19.0, YELLOW)
        .flat();
    for (x0, x1) in [(-21.0, -12.0), (-4.0, 6.0)] {
        let xs = [x0, 0.5 * (x0 + x1), x1];
        let pts: Vec<(f64, f64)> = xs
            .iter()
            .map(|&x| m(x, high(x)))
            .chain(xs.iter().rev().map(|&x| m(x, -high(x))))
            .collect();
        t.slab(&pts, BLACK).flat();
    }
    // its head, with an angry eye
    t.dot(m(23.0, 4.0), 13.0, mix(YELLOW, [255.0, 120.0, 20.0], 0.45))
        .flat();
    t.dot(m(27.0, 6.0), 7.0, WHITE)
        .flat()
        .dot(m(29.5, 5.5), 3.6, INK)
        .flat();
    t.rod(m(19.5, 12.5), m(32.5, 8.0), 1.7, INK).flat();
    if h.size > 1.2 {
        for (x, y) in [(33.0, 31.0), (42.0, 25.0)] {
            t.taper(&[m(27.0, 15.0), m(x - 3.0, y - 4.0), m(x + 3.0, y)], 1.5, 1.2, BLACK)
                .flat()
                .dot(m(x + 3.0, y), 2.8, BLACK)
                .flat();
        }
    }
    t
}

/// How many there are in a swarm.
const SWARM: u32 = 12;

/// Hornet `i` of a swarm that flies round `mid`, `r` away from it.
fn circling(mid: P3, i: u32, b: f64, r: f64, size: f64) -> Hornet {
    let n = f64::from(i);
    let u = n / f64::from(SWARM) + 0.40 * b;
    Hornet {
        at: (
            mid.0 + r * wave(u + 0.25),
            mid.1 + 0.8 * r * wave(u),
            mid.2 + 8.0 + 24.0 * wave(0.6 * b + 0.39 * n),
        ),
        size,
        way: if wave(u) > 0.0 { -1.0 } else { 1.0 },
        nose: 0.3 * wave(0.6 * b + 0.39 * n + 0.25),
        wings: 4.3 * b + 0.31 * n,
    }
}

/// The same one `u` (0 to 1) of its way to `to`.
fn on_its_way(h: Hornet, to: P3, u: f64) -> Hornet {
    let way = if (to.0 - h.at.0).abs() < 8.0 {
        h.way
    } else {
        (to.0 - h.at.0).signum()
    };
    Hornet {
        at: between(h.at, to, u),
        way: if u > 0.02 { way } else { h.way },
        ..h
    }
}

/// How low and how high an outline is at `x`: it is given as places along it, each with both.
fn rim(shape: &[(f64, f64, f64)], x: f64) -> (f64, f64) {
    let i = shape.iter().rposition(|p| p.0 <= x).unwrap_or(0).min(shape.len() - 2);
    let (p, q) = (shape[i], shape[i + 1]);
    let u = seg(x, p.0, q.0);
    (lerp(p.1, q.1, u), lerp(p.2, q.2, u))
}

/// One solid thing made of hornets: the outline `shape` in yellow and black stripes, each `wide`, and little wings all round it.
fn swarm_shape(t: &mut Tool, shape: &[(f64, f64, f64)], wide: f64, wings: usize, b: f64) {
    let (x0, x1) = (shape[0].0, shape[shape.len() - 1].0);
    for i in 0..wings {
        let x = lerp(x0, x1, (i as f64 + 0.5) / wings as f64);
        let (low, high) = rim(shape, x);
        for (y, k) in [(high, 1.0), (low, -1.0)] {
            let out = 17.0 + 8.0 * wave(4.0 * b + 0.37 * i as f64 + 0.2 * k);
            t.slab(&leaf((x, y - 6.0 * k), (x - 9.0, y + k * out), 7.5), WING)
                .flat();
        }
    }
    let all: Vec<(f64, f64)> = shape
        .iter()
        .map(|p| (p.0, p.2))
        .chain(shape.iter().rev().map(|p| (p.0, p.1)))
        .collect();
    t.slab(&all, YELLOW).slab(&all, YELLOW).flat();
    let mut x = x0 + wide;
    while x < x1 {
        let end = (x + wide).min(x1);
        let mut xs = vec![x];
        xs.extend(shape.iter().map(|p| p.0).filter(|&v| v > x && v < end));
        xs.push(end);
        let pts: Vec<(f64, f64)> = xs
            .iter()
            .map(|&x| (x, rim(shape, x).1))
            .chain(xs.iter().rev().map(|&x| (x, rim(shape, x).0)))
            .collect();
        t.slab(&pts, BLACK).flat();
        x += 2.0 * wide;
    }
}

// ---- Hive mind

/// When the swarm pulls together, and when it is one thing.
const GATHERS: f64 = -0.95;
const FORMS: f64 = -0.5;

/// Pointing to its right: a fist.
const HAND: [(f64, f64, f64); 6] = [
    (-86.0, -22.0, 22.0),
    (-44.0, -24.0, 24.0),
    (-40.0, -40.0, 42.0),
    (-10.0, -48.0, 48.0),
    (20.0, -48.0, 48.0),
    (30.0, -44.0, 44.0),
];
/// An arrow.
const ARROW: [(f64, f64, f64); 7] = [
    (-126.0, -18.0, 18.0),
    (-110.0, -25.0, 25.0),
    (-88.0, -11.0, 11.0),
    (0.0, -12.0, 12.0),
    (0.1, -62.0, 62.0),
    (12.0, -56.0, 56.0),
    (100.0, -2.0, 2.0),
];
/// The handle of a fly swatter.
const HANDLE: [(f64, f64, f64); 2] = [(-170.0, -9.0, 9.0), (-50.0, -9.0, 9.0)];

/// How long the swatter is from its end to the middle of its flap.
const SWATS: f64 = 165.0;

/// What the swarm has become: which of the three it is, where it starts from, whom it hits there, and where its way ends.
struct Thing<'a> {
    name: &'a str,
    from: (f64, f64),
    to: (f64, f64),
    /// How far away the first one is that it hits.
    first: f64,
    /// How high a swatter can be lifted there.
    high: f64,
}

impl Thing<'_> {
    fn of<'t>(s: &Scene, p: &'t Played) -> Option<Thing<'t>> {
        let told = ["fist", "arrow", "swatter"].iter().find_map(|name| p.told(name))?;
        let (from, to) = (s.at(*told.sq.first()?), s.at(*told.sq.last()?));
        let first = told
            .who
            .iter()
            .map(|&v| dist(from, s.foot_at(v, p.one)))
            .fold(dist(from, to), f64::min);
        Some(Thing {
            name: &told.name,
            from,
            to,
            first,
            high: (headroom(s, up(to, 0.0)) - 2.0 * MID - 110.0).clamp(30.0, 220.0),
        })
    }

    /// When it bursts back into hornets.
    fn bursts(&self) -> f64 {
        match self.name {
            "arrow" => ((dist(self.from, self.to) + 60.0 - self.first) / FAST).max(0.3),
            "fist" => 0.5,
            _ => 0.6,
        }
    }

    /// Where it is at beat `b`: it goes back a little first, and is there on the big beat.
    fn place(&self, b: f64) -> Place {
        let back = eo(seg(b, FORMS + 0.05, -0.2));
        let hits = ei(seg(b, -0.2, 0.0));
        let way = angle(self.from, self.to);
        let dir = (dmath::cos(way), dmath::sin(way), 0.0);
        match self.name {
            "swatter" => {
                // up in the air, a little further back, and down it comes, flat
                let turn = lerp(0.75 - 0.4 * back, dmath::PI / 2.0, hits) - 0.16 * hop(b, 0.0, 0.25);
                let x = (0.0, -dmath::sin(turn), dmath::cos(turn));
                let lifted = self.high * (0.5 + 0.5 * back) * (1.0 - hits);
                let end = (
                    self.to.0,
                    self.to.1 + SWATS,
                    2.0 * MID + lifted - 26.0 * seg(b, 0.0, 0.05),
                );
                Place {
                    at: moved(end, (x.0 * SWATS, x.1 * SWATS, x.2 * SWATS)),
                    x,
                    y: (-1.0, 0.0, 0.0),
                }
            }
            "arrow" => {
                let (rest, there) = (-26.0 * back, self.first - 96.0);
                let far = if b < 0.0 {
                    lerp(rest, there, hits)
                } else {
                    there + FAST * b
                };
                Place::axis(up(polar(self.from, way, far), 78.0 - 22.0 * hits), dir)
            }
            _ => {
                let there = self.first - 84.0;
                let far = lerp(-10.0 - 52.0 * back, there, hits) + 16.0 * eo(seg(b, 0.0, 0.12));
                Place::axis(up(polar(self.from, way, far), 84.0 - 34.0 * hits), dir)
            }
        }
    }
}

/// How fast the arrow is, units a beat.
const FAST: f64 = 1000.0;

fn hive_mind(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(thing) = Thing::of(s, p) else { return };
    let (me, bursts) = (s.mid(p.who), thing.bursts());
    let is_one = b >= FORMS && b < bursts;
    for i in 0..SWARM {
        let n = f64::from(i);
        let a = dmath::TAU * n / f64::from(SWARM);
        // (its place on the rim of what they become)
        let on_it = |b: f64| thing.place(b).point((62.0 * dmath::cos(a), 40.0 * dmath::sin(a)));
        let out = eo(seg(b, -3.95 + 0.04 * n, -3.35 + 0.04 * n));
        let h = circling(me, i, b, 20.0 + 58.0 * out, 0.66 * out);
        let h = if b < FORMS + 0.12 {
            on_its_way(h, on_it(FORMS), ei(seg(b, GATHERS + 0.012 * n, FORMS)))
        } else if b < bursts {
            continue;
        } else {
            // out in all directions, and home
            let u = seg(b, bursts, bursts + 1.5);
            let from = on_it(bursts);
            let far = 110.0 * eo(seg(u, 0.0, 0.4));
            let away = moved(
                from,
                (
                    far * dmath::cos(a),
                    -0.6 * far * dmath::sin(a),
                    24.0 * eo(seg(u, 0.0, 0.4)),
                ),
            );
            let h = Hornet {
                at: away,
                size: 0.66 * (1.0 - ei(seg(u, 0.75, 1.0))),
                ..circling(me, i, b, 60.0, 0.66)
            };
            on_its_way(h, me, eo(seg(u, 0.35, 1.0)) * seg(u, 0.35, 0.6))
        };
        hornet(fx, h, false);
    }
    if (FORMS - 0.05..FORMS + 0.3).contains(&b) {
        fx.star(
            moved(thing.place(b).at, (0.0, -30.0, 0.0)),
            110.0,
            YELLOW,
            (b - FORMS + 0.05) * s.beat,
            u64::from(p.sn),
        );
    }
    if is_one {
        let size = (0.55 + 0.45 * spring(seg(b, FORMS, FORMS + 0.22))) * if thing.name == "fist" { 1.14 } else { 1.0 };
        let mut t = Tool::sized(thing.place(b), size);
        match thing.name {
            "arrow" => swarm_shape(&mut t, &ARROW, 18.0, 7, b),
            "fist" => fist(&mut t, b),
            _ => swatter(&mut t, b),
        }
        if thing.name == "arrow" && b > -0.2 {
            let tail = thing.place(b).point((-120.0, 0.0));
            let before = thing.place(b - 0.16).point((-120.0, 0.0));
            fx.trail(&[before, between(before, tail, 0.5), tail], 44.0, YELLOW, 0.8);
        }
        fx.tool(t);
    }
    if b < 0.0 {
        return;
    }
    let (age, way) = (b * s.beat, angle(thing.from, thing.to));
    let Some(told) = p.told(thing.name) else { return };
    for (k, &v) in told.who.iter().enumerate() {
        let foot = s.foot_at(v, p.one);
        let seed = u64::from(p.sn) * 5 + k as u64;
        match thing.name {
            "swatter" => {
                fx.shock(foot, 170.0, seg(age, 0.0, 0.42), YELLOW);
                fx.dust(foot, 96.0, seg(b, 0.0, 1.0), seed);
                fx.flash(up(foot, 60.0), YELLOW, 1.8, 170.0, age);
                for i in 0..6 {
                    let a = dmath::TAU * (f64::from(i) + 0.5) / 6.0;
                    fx.star(up(polar(foot, a, 74.0), 24.0), 30.0, WHITE, age, seed + 10 + i as u64);
                }
            }
            "arrow" => {
                let late = (dist(thing.from, foot) - thing.first).max(0.0) / FAST;
                // (somebody as big as four squares is hit twice: as it goes in, and as it comes out)
                let big = s.ball_at(v, p.one).is_some_and(|ball| ball.1 > 1.5 * MID);
                let hits: &[(f64, f64)] = if big {
                    &[(-66.0, 0.0), (66.0, 0.15)]
                } else {
                    &[(0.0, 0.0)]
                };
                for (i, &(far, then)) in hits.iter().enumerate() {
                    let at = up(polar(foot, way, far), MID + 10.0);
                    fx.blow(
                        at,
                        Some(way),
                        YELLOW,
                        1.0,
                        (b - late - then) * s.beat,
                        seed + 20 * i as u64,
                    );
                }
            }
            _ => fx.blow(
                up(polar(foot, way, -30.0), MID + 14.0),
                Some(way),
                YELLOW,
                1.5,
                age,
                seed,
            ),
        }
    }
}

fn fist(t: &mut Tool, b: f64) {
    swarm_shape(t, &HAND, 14.0, 6, b);
    // four fingers, each with its own dark rim, and the thumb across them
    for y in [36.0, 12.5, -11.0, -34.0] {
        t.rod((14.0, y), (50.0, y), 14.0, INK)
            .flat()
            .rod((14.0, y), (50.0, y), 11.4, YELLOW)
            .flat();
    }
    t.rod((-16.0, -22.0), (26.0, -2.0), 14.5, INK)
        .flat()
        .rod((-16.0, -22.0), (26.0, -2.0), 11.6, mix(YELLOW, WHITE, 0.45))
        .flat();
}

fn swatter(t: &mut Tool, b: f64) {
    swarm_shape(t, &HANDLE, 14.0, 5, b);
    let flap = [
        (-58.0, -50.0, 50.0),
        (-50.0, -58.0, 58.0),
        (50.0, -58.0, 58.0),
        (58.0, -50.0, 50.0),
    ];
    swarm_shape(t, &flap, 200.0, 6, b);
    for i in 0..5 {
        for j in 0..5 {
            let (x, y) = (21.0 * f64::from(i) - 42.0, 21.0 * f64::from(j) - 42.0);
            t.slab(
                &[
                    (x - 7.0, y - 7.0),
                    (x - 7.0, y + 7.0),
                    (x + 7.0, y + 7.0),
                    (x + 7.0, y - 7.0),
                ],
                BLACK,
            )
            .flat();
        }
    }
}

fn whacked(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    let Some(thing) = Thing::of(s, p) else {
        return Body::SAME;
    };
    if who == p.who {
        // it hums along, and goes with the blow
        return Body {
            roll: 8.0 * wave(b) * there(b, -3.6, -0.6, 0.4),
            squash: (1.0 + 0.12 * hop(b, FORMS, 0.1), 1.0 - 0.14 * hop(b, FORMS, 0.1)),
            ..Body::SAME
        };
    }
    if !p.told(thing.name).is_some_and(|t| t.who.contains(&who)) || b < 0.0 {
        return Body::SAME;
    }
    let way = angle(thing.from, thing.to);
    let u =
        b - (dist(thing.from, s.foot(who)) - thing.first).max(0.0) / FAST * f64::from(u8::from(thing.name == "arrow"));
    match thing.name {
        "swatter" => {
            // as flat as a fly
            let k = if b < 0.62 { 1.0 } else { 1.0 - spring(seg(b, 0.62, 1.3)) };
            Body {
                squash: (1.0 + 0.62 * k, 1.0 - 0.74 * k),
                ..Body::SAME
            }
        }
        "arrow" => Body {
            by: (0.0, 0.0, 46.0 * hop(u, 0.0, 0.7)),
            turn: 720.0 * eo(seg(u, 0.0, 1.1)),
            squash: (1.0 - 0.25 * hop(u, 0.0, 0.3), 1.0 + 0.25 * hop(u, 0.0, 0.3)),
            ..Body::SAME
        },
        _ => {
            let k = seg(u, 0.0, 0.08) * (1.0 - eo(seg(u, 0.3, 0.9)));
            Body {
                by: (
                    52.0 * k * dmath::cos(way),
                    52.0 * k * dmath::sin(way),
                    26.0 * hop(u, 0.0, 0.6),
                ),
                roll: 50.0 * k * if dmath::cos(way) < 0.0 { -1.0 } else { 1.0 },
                squash: (1.0 - 0.3 * hop(u, 0.0, 0.35), 1.0 + 0.22 * hop(u, 0.0, 0.35)),
                ..Body::SAME
            }
        }
    }
}

// ---- SWELL

/// When the hornet lands on it.
const LANDS: f64 = -1.45;

/// One hornet comes in loops, sits down on top of it, lifts its tail, and stings.
fn one_sting(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(&foe) = p.told("sting").and_then(|t| t.who.first()) else {
        return;
    };
    let sits = up(s.foot_at(foe, p.one), 2.0 * MID + 22.0);
    let from = s.top(p.who);
    let way = if sits.0 < from.0 { -1.0 } else { 1.0 };
    let wings = 4.0 * b;
    let h = if b < LANDS {
        let u = seg(b, -3.9, LANDS);
        let loops = 1.0 - seg(u, 0.75, 1.0);
        let at = Throw::new(from, sits, 60.0).in_view(s, 30.0).at(eo(u) * 0.5 + 0.5 * u);
        Hornet {
            at: moved(
                at,
                (
                    -34.0 * wave(2.0 * u) * loops,
                    0.0,
                    26.0 * (wave(2.0 * u + 0.25) - 1.0) * loops * seg(u, 0.0, 0.2),
                ),
            ),
            size: 1.45 * eo(seg(b, -3.9, -3.4)),
            way,
            nose: 0.4 * wave(2.0 * u + 0.25) * loops,
            wings,
        }
    } else if b < 0.12 {
        // its tail goes up, and up, and down it comes
        let lifts = spring(seg(b, -1.1, -0.7)) - 1.7 * ei(seg(b, -0.14, 0.0));
        Hornet {
            at: moved(
                sits,
                (
                    0.0,
                    0.0,
                    10.0 * lifts.max(0.0) - 8.0 * hop(b, -0.1, 0.12) + 5.0 * hop(b, LANDS, LANDS + 0.3),
                ),
            ),
            size: 1.45,
            way,
            nose: -0.75 * lifts,
            wings: if b < -0.9 { 0.4 } else { wings },
        }
    } else {
        let u = seg(b, 0.12, 1.3);
        Hornet {
            at: moved(sits, (-way * 150.0 * ei(u), 0.0, 170.0 * eo(u))),
            size: 1.45 * (1.0 - ei(seg(u, 0.6, 1.0))),
            way: -way,
            nose: 0.7,
            wings,
        }
    };
    hornet(fx, h, false);
    if b >= 0.0 {
        let age = b * s.beat;
        fx.star(moved(sits, (0.0, 14.0, -18.0)), 56.0, SORE, age, 3);
        fx.flash(sits, SORE, 1.6, 130.0, age);
        for k in 0..2 {
            if let Some(u) = after(b, 0.1 * f64::from(k), 0.6) {
                fx.ring3(
                    moved(sits, (0.0, 0.0, -20.0)),
                    30.0 + 80.0 * eo(u),
                    8.0 * (1.0 - u) + 2.0,
                    SORE,
                    1.0 - u,
                );
            }
        }
    }
}

fn waits_for_it(p: &Played, b: f64, who: usize) -> Body {
    let on = p.told("sting").is_some_and(|t| t.who.first() == Some(&who));
    if on && b < 0.0 {
        let afraid = there(b, LANDS, 0.0, 0.1);
        return Body {
            by: (3.6 * afraid * wave(7.0 * b), 0.0, 0.0),
            squash: (
                1.0 + 0.1 * hop(b, LANDS, LANDS + 0.4),
                1.0 - 0.14 * hop(b, LANDS, LANDS + 0.4),
            ),
            ..Body::SAME
        };
    }
    if who == p.who {
        return Body {
            squash: (1.0 - 0.1 * hop(b, -4.0, -3.4), 1.0 + 0.12 * hop(b, -4.0, -3.4)),
            ..Body::SAME
        };
    }
    Body::SAME
}

/// How big it is in the end: two squares across.
const BIG: f64 = 2.05;

/// How far it has blown up, 0 to 1, in three throbs.
fn puffed(it: &Stay, b: f64) -> f64 {
    let up = 0.2 * spring(seg(b, 0.05, 0.25)) + 0.25 * spring(seg(b, 0.3, 0.5)) + 0.55 * spring(seg(b, 0.55, 1.0));
    up * (1.0 - eo(seg(b, it.goes, it.goes + 1.4)))
}

/// The middle of the squares it fills at beat `b`, as far from its own one as the rules have it.
fn off_its_square(s: &Scene, it: &Stay, b: f64) -> (f64, f64) {
    let off = |t: &Told| {
        let n = t.sq.len().max(1) as f64;
        let mid =
            t.sq.iter()
                .map(|&q| s.at(q))
                .fold((0.0, 0.0), |m, q| (m.0 + q.0 / n, m.1 + q.1 / n));
        // (of the squares it fills its own one is not told first: it is where it stood just then)
        let own = it
            .came
            .who
            .first()
            .map_or(mid, |&v| s.foot_at(v, it.from + (t.b + 0.02) * s.beat));
        // (with three of the four the middle is that of all four)
        let k = |d: f64| if d.abs() < 6.0 { 0.0 } else { 50.0 * d.signum() };
        (k(mid.0 - own.0), k(mid.1 - own.1))
    };
    let mut now = off(&it.came);
    for t in it.all("fills").filter(|t| t.b - 0.45 <= b) {
        let (to, u) = (off(t), seg(b, t.b - 0.45, t.b));
        now = (lerp(now.0, to.0, u), lerp(now.1, to.1, u));
    }
    now
}

fn blown_up(s: &Scene, it: &Stay, b: f64, who: usize) -> Body {
    if it.came.who.first() != Some(&who) {
        // squeezed aside
        let k = if it.came.who.contains(&who) {
            hop(b, 0.35, 1.0)
        } else {
            0.0
        };
        return Body {
            squash: (1.0 - 0.3 * k, 1.0 + 0.25 * k),
            ..Body::SAME
        };
    }
    let k = puffed(it, b);
    let off = off_its_square(s, it, b);
    let red = k.clamp(0.0, 1.0);
    // out goes the air, and round it whizzes
    let u = seg(b, it.goes, it.goes + 1.4);
    let r = 120.0 * bump(u);
    let round = 1.75 * u;
    let stuck = it.all("stuck").map(|t| hop(b, t.b - 0.12, t.b + 0.4)).sum::<f64>();
    let whizz = (
        r * wave(round),
        0.35 * r * (wave(round + 0.25) - 1.0),
        0.9 * r * (1.0 - wave(round + 0.25)) * 0.6,
    );
    Body {
        by: (off.0 * red + whizz.0, off.1 * red + whizz.1, whizz.2),
        scale: 1.0 + (BIG - 1.0) * k,
        roll: 900.0 * u * f64::from(u8::from(u < 1.0)),
        squash: (1.0 - 0.18 * stuck, 1.0 + 0.12 * stuck),
        tint: [lerp(1.0, 1.25, red), lerp(1.0, 0.30, red), lerp(1.0, 0.32, red)],
        glow: 0.08 * red,
        ..Body::SAME
    }
}

/// The bump on it, how it shines, and the air that goes out in the end.
fn swollen(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    let Some(&on) = it.came.who.first() else { return };
    let Some((mid, r)) = s.ball(on) else { return };
    let k = puffed(it, b).clamp(0.0, 1.2);
    // red all over: a pane of colour in front of it, as round as it is
    let before = |x: f64, y: f64| moved(mid, (x * r, (0.72 - 0.707 * y) * r, (0.79 + 0.707 * y) * r));
    if k > 0.02 {
        let pts: Vec<(P3, f64)> = (0..=16)
            .map(|i| {
                let y = -0.95 + 1.9 * f64::from(i) / 16.0;
                (before(0.0, 0.87 * y), 0.90 * r * (1.0 - y * y).sqrt())
            })
            .collect();
        let red = Band {
            pts: pts.into(),
            col: [255.0, 40.0, 48.0],
            core: 0.0,
            ink: false,
            a: 0.50 * k.min(1.0),
        };
        fx.band(red, 16);
    }
    if b < it.goes {
        let throbs = 0.5 + 0.5 * wave(if b < 1.0 { 3.0 * b } else { b });
        let size = (16.0 + 7.0 * throbs) * eo(seg(b, 0.0, 0.15));
        let top = moved(mid, (0.1 * r, 0.0, 0.93 * r));
        let mut bump = Tool::new(Place::facing(top, 0.0));
        bump.dot((0.0, 0.0), size, SORE)
            .dot((0.0, 0.0), size, SORE)
            .flat()
            .dot((-0.2 * size, 0.25 * size), 0.42 * size, mix(SORE, WHITE, 0.6))
            .flat();
        fx.tool(bump);
        if k > 0.5 {
            // (it shines like a balloon)
            fx.glow(before(-0.42, 0.42), 0.30 * r, WHITE, 0.9);
            fx.glow(before(-0.62, 0.10), 0.16 * r, WHITE, 0.8);
        }
        for (i, at) in [0.05, 0.3, 0.55].into_iter().enumerate() {
            fx.shock(s.foot(on), 90.0 + 50.0 * i as f64, seg(b, at, at + 0.4), SORE);
        }
        for t in it.all("stuck") {
            // boing, off the bridge
            let Some((&a, &c)) = t.sq.first().zip(t.sq.get(1)) else {
                continue;
            };
            let gate = between(up(s.at(a), 60.0), up(s.at(c), 60.0), 0.7);
            fx.star(gate, 60.0, WHITE, (b - t.b) * s.beat, u64::from(it.id));
        }
        return;
    }
    // pffft
    let u = b - it.goes;
    for i in 0..10u32 {
        let at = 0.13 * f64::from(i);
        if let Some(v) = after(u, at, 0.7) {
            let then = it.from + (it.goes + at) * s.beat;
            let (q, r) = s.ball_at(on, then).unwrap_or((mid, r));
            fx.puff(
                moved(q, (0.0, 10.0, -0.3 * r)),
                26.0 - 1.2 * f64::from(i),
                SMOKE,
                v,
                u64::from(it.id * 31 + i),
            );
        }
    }
}

// ---- BUZZ OFF

/// When the stripes lift off, and when they lie down again.
const LIFTS: f64 = -3.1;
const LIES: f64 = 1.75;
/// When the stripes turn into hornets.
const HATCH: f64 = -3.3;

/// How many squares they have closed in from every side.
fn closed_in(p: &Played, b: f64) -> f64 {
    let (mut k, mut last) = (0.0, 0.0);
    for t in p.all("close") {
        let u = seg(b, t.b - 0.45, t.b + 0.05);
        k += (t.n - last) * u * u * (3.0 - 2.0 * u);
        last = t.n;
    }
    // (and home again)
    k - last * eo(seg(b, 0.45, 1.35))
}

/// Where the hornet `u` (0 to 1) round the frame is, that one being `k` squares in, but leaving room for so many `foes` as the
/// rules do, and which way it looks.
fn on_the_frame(s: &Scene, u: f64, k: f64, foes: usize) -> ((f64, f64), f64) {
    let (w, h) = (f64::from(s.geo.cols) * Geo::SQ, f64::from(s.geo.rows) * Geo::SQ);
    let least = [1.0, 1.0, 2.0, 2.0, 2.0][foes.min(4)] + f64::from(u8::from(foes > 4));
    // (it goes round them, not over them)
    let inside = |n: f64| k.min(((n / Geo::SQ - least) / 2.0).floor().max(0.0)) * Geo::SQ - 26.0 * k.min(1.0);
    let (dx, dy) = (inside(w), inside(h));
    let (x0, y0) = (s.geo.x0 + 8.0 + dx, 8.0 + dy);
    let (w, h) = (w - 16.0 - 2.0 * dx, h - 16.0 - 2.0 * dy);
    let far = u.rem_euclid(1.0) * 2.0 * (w + h);
    if far < w {
        ((x0 + far, y0), 1.0)
    } else if far < w + h {
        ((x0 + w, y0 + far - w), -1.0)
    } else if far < 2.0 * w + h {
        ((x0 + 2.0 * w + h - far, y0 + h), -1.0)
    } else {
        ((x0, y0 + 2.0 * (w + h) - far), 1.0)
    }
}

fn buzz_off(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    if !(-4.0..LIES + 0.3).contains(&b) {
        return;
    }
    // where they were the edge is bare
    let bare = seg(b, LIFTS - 0.15, LIFTS + 0.1) * (1.0 - seg(b, LIES - 0.1, LIES + 0.15));
    for e in s.geo.edges() {
        let (x, y, w, h) = e.band(5.0, 14.0);
        fx.floor().poly(
            &[(x, y), (x + w, y), (x + w, y + h), (x, y + h)],
            [34.0, 28.0, 48.0],
            bare,
        );
    }
    let foes: Vec<usize> = p.told("sting").map(|t| t.who.clone()).unwrap_or_default();
    let round = 2.0 * f64::from(s.geo.cols + s.geo.rows) * Geo::SQ;
    let n = (round / 58.0).clamp(28.0, 60.0) as u32;
    let k = closed_in(p, b);
    if b < HATCH + 0.25 {
        // at first they are only stripes, and tremble
        let k = there(b, -3.98, HATCH + 0.25, 0.12);
        let mut stripes: Vec<Part> = Vec::new();
        for i in 0..2 * n {
            let at = |u: f64| on_the_frame(s, (f64::from(i) + u) / f64::from(2 * n), 0.0, foes.len()).0;
            let (p, q) = (at(0.0), at(1.0));
            let way = angle(p, q);
            let up_and_down = 9.0 * k * wave(5.0 * b + 0.37 * f64::from(i)).abs() + 8.0;
            let side = |p: (f64, f64), to: f64| up(polar(p, way + dmath::PI / 2.0, 14.0 * to * k), up_and_down);
            let col = if i % 2 == 0 { YELLOW } else { BLACK };
            for finish in [Finish::Plain, Finish::Flat] {
                stripes.push(Part {
                    form: Form::Poly(vec![side(p, -1.0), side(q, -1.0), side(q, 1.0), side(p, 1.0)]),
                    col,
                    finish,
                });
            }
        }
        for part in stripes.chunks(8) {
            let Some(Form::Poly(pts)) = part.first().map(|p| &p.form) else {
                continue;
            };
            fx.air(pts[0], What::Body(part.to_vec()));
        }
    }
    let high = 46.0 * spring(seg(b, LIFTS, LIFTS + 0.5)) * (1.0 - ei(seg(b, LIES - 0.45, LIES)));
    let grown = spring(seg(b, HATCH, HATCH + 0.4)) * (1.0 - ei(seg(b, LIES, LIES + 0.25))) * (1.0 - 0.09 * k);
    for i in 0..n {
        let j = f64::from(i);
        let (q, way) = on_the_frame(s, j / f64::from(n) + 0.012 * b, k, foes.len());
        let at = up(q, 12.0 + high + 7.0 * wave(0.9 * b + 0.37 * j) * seg(high, 0.0, 40.0));
        let mut h = Hornet {
            at,
            size: 1.12 * grown,
            way,
            nose: 0.0,
            wings: 4.0 * b + 0.29 * j,
        };
        if let Some(&foe) = foes.get(i as usize % foes.len().max(1)) {
            // in they dart, all of them at once, and out again
            let foot = s.foot_at(foe, p.one);
            let a = angle(foot, q);
            let ball = up(polar(foot, a, 40.0), MID + 26.0 * wave(0.17 * j));
            let dart = ei(seg(b, -0.22, 0.0)) * (1.0 - eo(seg(b, 0.12, 0.6)));
            if dart > 0.0 {
                h = on_its_way(h, ball, dart);
                h.nose = -0.5 * dart;
            }
        }
        hornet(fx, h, false);
    }
    if b < 0.0 {
        return;
    }
    let age = b * s.beat;
    for &v in &foes {
        let foot = s.foot_at(v, p.one);
        fx.star(up((foot.0, foot.1 + 30.0), MID), 104.0, YELLOW, age, v as u64);
        fx.shock(foot, 150.0, seg(age, 0.0, 0.42), YELLOW);
        fx.flash(up(foot, 50.0), YELLOW, 1.8, 150.0, age);
        for i in 0..8u32 {
            let d = |k: u64| dice(p.sn, 100 * v as u64 + 10 * u64::from(i) + k);
            let u = 0.09 * f64::from(i);
            let q = up(
                polar((foot.0, foot.1 + 26.0), dmath::TAU * d(0), 20.0 + 34.0 * d(1)),
                20.0 + 70.0 * d(2),
            );
            fx.star(q, 26.0, WHITE, (b - u) * s.beat, u64::from(i) + 40);
        }
    }
}

fn herded(p: &Played, b: f64, who: usize) -> Body {
    if !p.told("sting").is_some_and(|t| t.who.contains(&who)) {
        return Body::SAME;
    }
    let afraid = there(b, -3.0, 0.0, 0.3);
    let k = hop(b, 0.0, 0.9);
    let sore = seg(b, 0.0, 0.05) * (1.0 - seg(b, 0.7, 1.4));
    Body {
        by: (
            3.4 * afraid * wave(6.0 * b + 0.3 * who as f64) + 5.0 * sore * wave(8.0 * b),
            0.0,
            74.0 * k,
        ),
        roll: 24.0 * sore * wave(3.0 * b),
        squash: (1.0 - 0.16 * k, 1.0 + 0.2 * k),
        tint: [1.0, 1.0 - 0.45 * sore, 1.0 - 0.45 * sore],
        ..Body::SAME
    }
}

// ---- TAKE FIVE

/// When it bursts, and how many beats lie between two stings.
const POP: f64 = -0.45;
const RATTLE: f64 = 0.125;
/// How big one of the five is.
const FAT: f64 = 1.32;
/// From when on [`five`] draws them.
const SETTLED: f64 = 0.95;

/// It shakes, and with every beat it gets one more stripe; then wings.
fn gets_stripes(s: &Scene, p: &Played, b: f64, who: usize) -> Body {
    if who != p.who {
        let stung = p.told("bursts").map_or(0.0, |t| {
            let its = t.who.iter().enumerate().filter(|(_, v)| **v == who);
            its.map(|(i, _)| hop(b, RATTLE * i as f64, RATTLE * i as f64 + 0.3))
                .fold(0.0, f64::max)
        });
        return Body {
            by: (7.0 * stung * wave(5.0 * b), 0.0, 14.0 * stung),
            roll: 14.0 * stung * wave(2.3 * b),
            tint: [1.0, 1.0 - 0.4 * stung, 1.0 - 0.4 * stung],
            ..Body::SAME
        };
    }
    if b >= POP {
        return if b < 0.0 { Body::HIDDEN } else { Body::SAME };
    }
    let shakes = seg(b, -3.9, -3.0) + seg(b, -1.6, POP);
    let swells = ei(seg(b, -1.0, POP));
    Body {
        by: (4.0 * shakes * wave(6.0 * b), 0.0, 16.0 * swells),
        scale: 1.0 + 0.28 * swells,
        tint: dyed(s.color(who), YELLOW, 0.85 * seg(b, -3.6, -2.0)),
        ..Body::SAME
    }
}

fn take_five(fx: &mut Fx, s: &Scene, p: &Played, b: f64) {
    let Some(told) = p.told("bursts") else { return };
    let Some(&start) = told.sq.first() else { return };
    if b < POP {
        let Some((mid, r)) = s.ball(p.who) else { return };
        // it is a fat hornet itself soon: stripes round the ball, wings on top, and its sax for a stinger
        let mut wings = Tool::new(Place::facing(behind(mid, 0.6 * r), 0.0));
        let out = spring(seg(b, -1.3, -0.9));
        if out > 0.0 {
            for k in [-1.0, 1.0] {
                let beat = 12.0 * wave(4.0 * b);
                for (x, y) in [(66.0, 58.0), (72.0, 22.0)] {
                    wings
                        .slab(
                            &leaf(
                                (k * 0.5 * r, 0.5 * r),
                                (k * (x * out + 10.0), (y + beat) * out + 20.0),
                                15.0 * out,
                            ),
                            WING,
                        )
                        .flat();
                }
            }
            let tail = |u: f64| (-(0.7 + 1.0 * u * out) * r, -(0.35 + 0.3 * u * out) * r);
            wings
                .taper(&[tail(0.0), tail(1.0)], 13.0, 4.0, GREEN)
                .dot(tail(0.5), 3.6, GOLD)
                .flat()
                .dot(tail(0.72), 3.0, GOLD)
                .flat();
            fx.tool(wings);
        }
        let mut t = Tool::new(Place::facing(behind(mid, -1.1 * r), 0.0));
        let wide = |y: f64| (1.0 - (y / r) * (y / r)).max(0.0).sqrt() * 0.91 * r;
        const STRIPES: [(f64, f64, V3); 7] = [
            (0.0, -3.0, BLACK),
            (0.26, -2.1, YELLOW),
            (0.52, -2.0, BLACK),
            (-0.26, -1.1, YELLOW),
            (-0.52, -1.0, BLACK),
            (0.78, -0.95, YELLOW),
            (-0.78, -0.9, YELLOW),
        ];
        for (y, at, col) in STRIPES {
            let on = eo(seg(b, at - 0.2, at + 0.15));
            if on <= 0.0 {
                continue;
            }
            let ys = [(y - 0.14) * r, y * r, (y + 0.14) * r];
            let left: Vec<(f64, f64)> = ys.iter().map(|&y| (-wide(y), y)).collect();
            let right = ys.iter().rev().map(|&y| (-wide(y) + 2.0 * wide(y) * on, y));
            let pts: Vec<(f64, f64)> = left.into_iter().chain(right).collect();
            t.slab(&pts, col).flat();
        }
        if b > -3.1 {
            fx.tool(t);
        }
        return;
    }
    let from = up(s.at(start), MID + 14.0);
    let age = (b - POP) * s.beat;
    fx.star(from, 120.0, YELLOW, age, u64::from(p.sn));
    fx.flash(from, YELLOW, 1.8, 170.0, age);
    cloud(fx, from, 70.0, 9, [255.0, 238.0, 170.0], seg(b, POP, POP + 0.8), p.sn);
    for (i, (&q, &foe)) in told.sq.iter().skip(1).zip(&told.who).enumerate() {
        let sting = RATTLE * i as f64;
        let home = up(s.at(q), MID + 12.0);
        if b < SETTLED {
            let there = stinging(s, home, foe, b - sting, i, b);
            let u = seg(b, POP, sting - 0.12);
            let h = if u < 1.0 {
                let to = Throw::new(from, there.at, 46.0).in_view(s, 40.0);
                let fly = on_its_way(Hornet { at: from, ..there }, there.at, 0.5);
                Hornet {
                    at: to.at(u),
                    size: FAT * (0.4 + 0.6 * eo(seg(u, 0.0, 0.5))),
                    ..fly
                }
            } else {
                there
            };
            marked(fx, s, p.who, (h.at.0, h.at.1), seg(b, POP, 0.0));
            hornet(fx, h, true);
        }
        pricked(fx, s, foe, home, (b - sting) * s.beat, i);
    }
}

/// One of the five, `u` beats after its sting on `foe` (before it: below 0): it turns its tail on that one, jabs, and looks at it
/// again. `home` is where it hovers.
fn stinging(s: &Scene, home: P3, foe: usize, u: f64, i: usize, b: f64) -> Hornet {
    let to = s.mid(foe);
    let looks = if (to.0 - home.0).abs() > 20.0 {
        (to.0 - home.0).signum()
    } else if i.is_multiple_of(2) {
        1.0
    } else {
        -1.0
    };
    let jab = hop(u, -0.16, 0.3);
    let tail = (-0.3..0.35).contains(&u);
    let k = 34.0 * jab / dist((home.0, home.1), (to.0, to.1)).max(1.0);
    let n = i as f64;
    Hornet {
        at: moved(
            home,
            (
                (to.0 - home.0) * k,
                (to.1 - home.1) * k,
                6.0 * wave(0.5 * b + 0.23 * n) * (1.0 - jab),
            ),
        ),
        size: FAT,
        way: if tail { -looks } else { looks },
        nose: if tail {
            0.35 * jab
        } else {
            0.08 * wave(0.5 * b + 0.23 * n)
        },
        wings: 4.0 * b + 0.31 * n,
    }
}

/// The spot a hornet has left on `foe`.
fn pricked(fx: &mut Fx, s: &Scene, foe: usize, home: P3, age: f64, i: usize) {
    let foot = s.foot(foe);
    let way = angle(foot, (home.0, home.1));
    fx.star(
        up(polar((foot.0, foot.1 + 12.0), way, 34.0), MID + 8.0),
        46.0,
        GOLD,
        age,
        i as u64 + 60,
    );
}

/// A ring on the boards under each of them, in the colour of their side.
fn marked(fx: &mut Fx, s: &Scene, who: usize, at: (f64, f64), k: f64) {
    fx.floor().disc(at, 26.0 * k, [12.0, 8.0, 20.0], 0.4 * k);
    fx.floor().ring(at, 33.0 * k, 6.0, s.ring(who), k);
}

/// One of the five as time goes by: where it flies from and to, from when until when, one flight after the other, and when it is
/// swatted.
struct Flight {
    legs: Vec<(f64, f64, Sq, Sq, Option<usize>)>,
    first: Sq,
    ends: f64,
}

impl Flight {
    fn all(it: &Stay) -> Vec<Flight> {
        let mut all: Vec<Flight> = it
            .came
            .sq
            .iter()
            .map(|&q| Flight {
                legs: Vec::new(),
                first: q,
                ends: f64::INFINITY,
            })
            .collect();
        let last = |f: &Flight| f.legs.last().map_or(f.first, |l| l.3);
        for t in &it.did {
            if t.name == "swatted" {
                let its = |f: &&mut Flight| f.ends.is_infinite() && t.sq.first() == Some(&last(f));
                if let Some(f) = all.iter_mut().find(its) {
                    f.ends = t.b;
                }
                continue;
            }
            // (all of them at once: nobody takes the leg of another one)
            let (a, z) = if t.name == "fly" {
                (t.b + 0.4, t.b + 2.7)
            } else {
                (t.b - 0.3, t.b)
            };
            let before: Vec<Sq> = all.iter().map(last).collect();
            for (i, &[from, to]) in t.sq.as_chunks().0.iter().enumerate() {
                let its = |(k, f): &(usize, &mut Flight)| f.ends.is_infinite() && before[*k] == from;
                if let Some((_, f)) = all.iter_mut().enumerate().find(its) {
                    f.legs.push((a, z, from, to, t.who.get(i).copied()));
                }
            }
        }
        all
    }

    /// Where it hovers at beat `b`.
    fn at(&self, s: &Scene, b: f64) -> P3 {
        let mut at = up(s.at(self.first), MID + 12.0);
        for &(a, z, _, to, _) in self.legs.iter().filter(|l| b >= l.0) {
            let u = seg(b, a, z);
            at = Throw::new(at, up(s.at(to), MID + 12.0), 34.0).at(0.5 * u + 0.5 * eo(u));
        }
        at
    }
}

fn five(fx: &mut Fx, s: &Scene, it: &Stay, b: f64) {
    if !s.there(it.by) || b < SETTLED {
        return;
    }
    let me = s.mid(it.by);
    for (i, f) in Flight::all(it).iter().enumerate() {
        let n = i as f64;
        if b >= f.ends {
            flat(fx, s, f, b - f.ends, b < it.goes + 1.0, i);
            continue;
        }
        if b >= it.goes {
            continue;
        }
        let home = f.at(s, b);
        // (whoever is nearest is who it looks at)
        let near = s.nearest((home.0, home.1), 400.0, |v| v == it.by || s.ring(v) == s.ring(it.by));
        let turns = f.legs.iter().rev().find(|l| l.4.is_some() && b >= l.0);
        let foe = turns.and_then(|l| l.4).or(near);
        let mut h = match foe {
            Some(foe) => {
                let sting = turns.map_or(f64::INFINITY, |l| l.0 + 2.6 + RATTLE * n);
                if b >= sting {
                    pricked(fx, s, foe, home, (b - sting) * s.beat, i);
                }
                stinging(s, home, foe, b - sting, i, b)
            }
            None => Hornet {
                at: home,
                size: FAT,
                way: 1.0,
                nose: 0.0,
                wings: 4.0 * b,
            },
        };
        // in the end they swirl together
        let u = ei(seg(b, it.goes - 0.9, it.goes));
        if u > 0.0 {
            let a = angle((me.0, me.1), (h.at.0, h.at.1)) + 5.0 * u;
            let r = dist((me.0, me.1), (h.at.0, h.at.1)) * (1.0 - u);
            h.at = up(polar((me.0, me.1), a, r), lerp(h.at.2, me.2 + 20.0, u));
            h.size = FAT * (1.0 - 0.6 * u);
        }
        marked(fx, s, it.by, (h.at.0, h.at.1), 1.0 - u);
        hornet(fx, h, true);
    }
    let age = (b - it.goes) * s.beat;
    fx.star(me, 90.0, GREEN, age, u64::from(it.id));
    fx.flash(me, GREEN, 1.4, 150.0, age);
}

/// A hornet that has been swatted: flat on the boards, its wings out to both sides.
fn flat(fx: &mut Fx, s: &Scene, f: &Flight, u: f64, shown: bool, i: usize) {
    let at = f.at(s, f.ends);
    let age = u * s.beat;
    let foot = (at.0, at.1);
    fx.star(up((foot.0, foot.1 + 20.0), 40.0), 92.0, WHITE, age, i as u64 + 80);
    fx.shock(foot, 110.0, seg(age, 0.0, 0.4), YELLOW);
    fx.dust(foot, 70.0, seg(u, 0.0, 0.9), i as u64 + 81);
    let left = 1.0 - ei(seg(u, 2.2, 2.7));
    if !shown || left <= 0.0 {
        return;
    }
    let size = FAT * left * (1.0 + 0.3 * hop(u, 0.0, 0.3));
    let mut t = Tool::sized(Place::level(up(foot, 5.0), 0.35), size);
    for (x, y) in [(-22.0, 1.0), (10.0, 1.0), (-22.0, -1.0), (10.0, -1.0)] {
        t.slab(&leaf((0.3 * x, 10.0 * y), (x, 50.0 * y), 11.0), WING).flat();
    }
    // (its little sax is bent)
    t.taper(&[(-26.0, 0.0), (-50.0, 9.0), (-68.0, -10.0)], 10.0, 4.0, GREEN)
        .dot((-46.0, 6.0), 3.0, GOLD)
        .flat();
    let high = |x: f64| 25.0 * (1.0 - (x / 36.0) * (x / 36.0)).max(0.0).sqrt();
    t.oval((0.0, 0.0), 36.0, 25.0, YELLOW).flat();
    for (x0, x1) in [(-26.0, -14.0), (-4.0, 9.0)] {
        t.slab(
            &[(x0, high(x0)), (x1, high(x1)), (x1, -high(x1)), (x0, -high(x0))],
            BLACK,
        )
        .flat();
    }
    t.dot((33.0, 0.0), 15.0, mix(YELLOW, [255.0, 120.0, 20.0], 0.45)).flat();
    for k in [-1.0, 1.0] {
        t.rod((28.0, -6.0 * k), (40.0, 6.0 * k), 2.4, INK).flat();
    }
    fx.tool(t);
}

/// While it is five of them there is no ball; then there is one again.
fn scattered(it: &Stay, b: f64, who: usize) -> Body {
    if who != it.by {
        return Body::SAME;
    }
    if b < it.goes {
        return Body::HIDDEN;
    }
    let u = b - it.goes;
    Body {
        scale: 0.3 + 0.7 * spring(seg(u, 0.0, 0.5)),
        turn: 540.0 * eo(seg(u, 0.0, 0.8)),
        ..Body::SAME
    }
}
