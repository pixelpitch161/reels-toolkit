//! MELLOPHONE's show ([`Show`]): the horn of the stadium, on game day. In Boxing it throws little arcs and arrows, and there
//! is not much to see; everything here is new, and nobody in it has a hand.
//!
//! - Ordinary, Stadium snacks (plain, off the page's edge): it sells snacks in the stand. It throws one over the edge, the front
//!   row heads it back, one, two, and the enemy is part of it: the sausage in a hot dog, whose mustard squirts across to its
//!   neighbour; the scoop in an ice cream cone, whose pink one slides off onto the neighbour's head; and a whole bucket of
//!   popcorn comes down over it, still popping, and a big one bonks the neighbour. By turns ([`Strike::nth`]).
//! - LV2, HORNS UP (3 shots): a T-shirt cannon. Every shirt it shoots is bigger than the last, and the enemy has to wear them
//!   all: its ball is the head that looks out of the collar.
//! - LV3, KISS CAM (fan): the big screen comes down on its cables and finds the enemy: who, me? Two red lips come into the
//!   picture, and out of it they fly, flapping, a pair for everybody: smack. Who was kissed blushes, and keeps the lipstick to
//!   the end of the match.
//! - LOW, STADIUM ECHO (wave): the lights go on, clunk by clunk, and there stands a football team. The fighter tosses its ball
//!   up and throws it to the enemy. Silence; and then they all dive on it, in a pile three high. Out of the pile, very slowly,
//!   rolls the ball, and off they are after it: they only wanted that.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, INK, Kept, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wants, hex,
    jagged, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(slapback)
        .cold()
        .hit(Hit {
            star: 0.8,
            jolt: 0.35,
            dust: 0.5,
            ..Hit::FULL
        })
        .keeps(kissed),
    lv2: Act::new(horns_up).marks(laundry).keeps(kissed),
    lv3: Act::new(kiss_cam).marks(kisses).keeps(kissed).hit(Hit {
        star: 0.0,
        jolt: 0.0,
        dust: 0.3,
        ..Hit::FULL.in_col(BLUSH)
    }),
    low: Act::new(stadium_echo)
        .marks(chalk)
        .keeps(kissed)
        .hit(Hit {
            star: 0.8,
            jolt: 0.4,
            dust: 1.4,
            ..Hit::FULL
        })
        .camera(Wants::Foes(5.0), -4.0, 0.0),
    wears: None,
};

const BLUE: Col = hex(0x3f3af5);
const BLUE_LO: Col = hex(0x1b1690);
const GOLD: Col = hex(0xffd23a);
const SNOW: Col = hex(0xf6f4ff);
const NIGHT: Col = hex(0x1c1a2e);
const STEEL: Col = hex(0xcfd6e4);

/// Paints a shape on what `t` is made of so far: as glass, for a solid part would break the light on the one under it; two
/// coats of it, for glass is clearer in its middle.
fn paint(t: &mut Tool, pts: &[P], col: Col) {
    for _ in 0..2 {
        t.slab(pts, col).flat().glass(0.99);
    }
}

/// An ellipse's points round `c`, turned by `turn`.
fn egg(c: P, rx: f64, ry: f64, turn: f64) -> Vec<P> {
    (0..14)
        .map(|i| f64::from(i) * TAU / 14.0)
        .map(|a| off(c, turn, rx * cos(a), ry * sin(a)))
        .collect()
}

// ---- What a snack is made of

const BUN: Col = hex(0xf4b555);
const CRUMB: Col = hex(0xffeebb);
const SAUSAGE: Col = hex(0xcf4a2a);
const MUSTARD: Col = hex(0xffdf22);
const WAFFLE: Col = hex(0xf3ae50);
const WAFFLE_LO: Col = hex(0xa8621e);
const BERRY: Col = hex(0xff8dba);
const CHERRY: Col = hex(0xe21d3c);
const CORN: Col = hex(0xfff6d8);
const BUTTER: Col = hex(0xf7c244);
const STRIPE: Col = hex(0xe8323c);
const PICKLE: Col = hex(0x7dbb3a);

/// The snacks of the stand, one after the other: each time the enemy is another part of its lunch.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Snack {
    /// It is the sausage.
    Dog,
    /// It is the scoop.
    Cone,
    /// It gets the whole bucket over its head.
    Corn,
}

/// A hot dog, the middle of its slit at `at`: its size, its turn, and how far its two halves are from its middle.
#[derive(Clone, Copy)]
struct Dog {
    at: P,
    roll: f64,
    k: f64,
    gap: f64,
}

/// How far the halves of a bun are apart with something in it.
const SHUT: f64 = 0.3;

impl Dog {
    fn place(&self, h: f64) -> Place {
        Place::facing(up(self.at, h), self.roll).scaled(self.k, self.k)
    }

    /// Half the bun: its cut edge along the slit, its back up (1) or down (-1).
    fn half(&self, t: &mut Tool, back: f64) {
        // (the near one lies a little lower: who is in it looks out)
        let gap = self.gap + if back < 0.0 { 0.26 } else { 0.0 };
        let at = |v: Vec<P>| -> Vec<P> { v.into_iter().map(|(x, y)| (x, back * (gap + y))).collect() };
        let line = [
            (-2.3, 0.0),
            (-2.68, 0.32),
            (-2.42, 0.78),
            (-1.6, 1.08),
            (0.0, 1.18),
            (1.6, 1.08),
            (2.42, 0.78),
            (2.68, 0.32),
            (2.3, 0.0),
        ];
        t.slab(&at(smooth(&line, 4)), BUN);
        // its white side, and the light on its back
        let cut = [
            (-2.3, 0.0),
            (-2.5, 0.2),
            (-2.2, 0.32),
            (2.2, 0.32),
            (2.5, 0.2),
            (2.3, 0.0),
        ];
        t.slab(&at(cut.to_vec()), CRUMB).flat();
        if back > 0.0 {
            let gleam = [(-1.7, 0.84), (-0.9, 0.98), (0.6, 1.0), (0.6, 0.88), (-0.9, 0.86)];
            t.slab(&at(gleam.to_vec()), CRUMB).flat();
        }
    }

    /// What lies behind the one in it: the far half, and the sausage.
    fn back(&self, fx: &mut Fx, h: f64, sausage: bool) {
        let mut t = Tool::new(self.place(h));
        self.half(&mut t, 1.0);
        if sausage {
            let line = curve((-2.85, 0.14), (0.0, -0.2), (2.85, 0.14), 6);
            t.taper(&line, 0.56 * self.k, 0.56 * self.k, SAUSAGE);
            t.taper(
                &[(-2.5, 0.38), (-1.4, 0.26)],
                0.09 * self.k,
                0.09 * self.k,
                mix(SAUSAGE, WHITE, 0.6),
            )
            .flat();
        }
        fx.tool(t);
    }

    /// What lies before it: the near half.
    fn front(&self, fx: &mut Fx, h: f64) {
        let mut t = Tool::new(self.place(h));
        self.half(&mut t, -1.0);
        fx.tool(t);
    }

    /// The mustard, a zigzag from end to end over all of it, the part of it from `from` to `to` (0 to 1).
    fn mustard(&self, fx: &mut Fx, h: f64, from: f64, to: f64) {
        if to <= from {
            return;
        }
        let place = self.place(h);
        let pts: Vec<(P, f64)> = (0..=40)
            .map(|i| lerp(from, to, f64::from(i) / 40.0))
            .map(|u| (lerp(-2.35, 2.35, u), 0.34 * zigzag(9.0 * u)))
            // (it hangs down a little over who bulges in the middle)
            .map(|(x, y)| (place.point((x, y - 0.34 * (1.0 - x * x / 1.4).max(0.0))), 0.16 * self.k))
            .collect();
        fx.pipe(h, &pts, MUSTARD, 0.0);
    }

    /// All of it, with its sausage in it.
    fn whole(&self, fx: &mut Fx, h: f64) {
        self.back(fx, h, true);
        self.front(fx, h);
        self.mustard(fx, h, 0.0, 1.0);
    }
}

/// Up and down in straight lines, from -1 to 1 and back in every 2.
fn zigzag(x: f64) -> f64 {
    let u = (0.5 * x).rem_euclid(1.0);
    4.0 * (u - 0.5).abs() - 1.0
}

/// A waffle cone, the middle of its mouth at `at`, its tip down.
fn cone(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let edge = |side: f64, u: f64| (side * lerp(1.2, 0.12, u), -3.0 * u);
    t.slab(
        &[edge(-1.0, 0.0), edge(1.0, 0.0), edge(1.0, 1.0), edge(-1.0, 1.0)],
        WAFFLE,
    );
    for i in 0..5 {
        let u = 0.02 + 0.19 * f64::from(i);
        for side in [-1.0, 1.0] {
            t.rod(edge(side, u), edge(-side, (u + 0.3).min(1.0)), 0.06 * k, WAFFLE_LO)
                .flat();
        }
    }
    // its rolled lip
    t.slab(
        &smooth(
            &[
                (-1.32, 0.16),
                (-1.24, -0.34),
                (0.0, -0.46),
                (1.24, -0.34),
                (1.32, 0.16),
                (0.0, 0.06),
                (-1.32, 0.16),
            ],
            3,
        ),
        mix(WAFFLE, WHITE, 0.3),
    );
    fx.tool(t);
}

/// A scoop of ice cream, `r` in radius, pressed `flat`, with a cherry on it.
fn scoop(fx: &mut Fx, at: P3, roll: f64, r: f64, flat: f64) {
    if r <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(r * (1.0 + 0.6 * flat), r * (1.0 - flat)));
    // the cherry on its stem
    t.taper(
        &[(0.06, 1.3), (0.2, 1.75), (0.5, 1.95)],
        0.05 * r,
        0.05 * r,
        hex(0x3d7a2a),
    );
    t.dot((0.02, 1.18), 0.36 * r, CHERRY);
    t.dot((-0.1, 1.3), 0.1 * r, WHITE).flat();
    for (x, y, d) in [
        (-0.86, -0.42, 0.3),
        (-0.34, -0.6, 0.34),
        (0.3, -0.58, 0.36),
        (0.86, -0.4, 0.3),
    ] {
        t.dot((x, y), d * r, BERRY);
    }
    t.dot((0.0, 0.0), r, BERRY);
    paint(&mut t, &egg((-0.4, 0.42), 0.26, 0.14, 0.5), mix(BERRY, WHITE, 0.85));
    for (i, (x, y)) in [
        (0.5, 0.36),
        (-0.52, -0.1),
        (0.1, -0.16),
        (0.62, -0.28),
        (0.04, 0.6),
        (-0.14, 0.2),
    ]
    .into_iter()
    .enumerate()
    {
        let bit = egg((x, y), 0.16, 0.065, 2.4 * i as f64 + 0.4);
        paint(&mut t, &bit, [MUSTARD, SNOW, hex(0x3fb8e8)][i % 3]);
    }
    fx.tool(t);
}

/// One popped corn on the page of `t`: three fat lobes, two small ones, butter in a fold and a bit of the hull.
fn corn(t: &mut Tool, c: P, r: f64, seed: u64) {
    let turned = TAU * rnd(seed, 1);
    let mut lobe = |a: f64, d: f64, k: f64, col: Col| {
        t.dot(polar(c, turned + a, d * r), k * r, col);
    };
    lobe(3.6, 0.72, 0.36, mix(CORN, BUTTER, 0.75));
    lobe(0.0, 0.5, 0.6, CORN);
    lobe(1.9, 0.56, 0.52, CORN);
    lobe(4.7, 0.5, 0.55, CORN);
    lobe(2.8, 0.34, 0.42, WHITE);
    t.dot(polar(c, turned + 3.3, 0.78 * r), 0.15 * r, hex(0xb8621a)).flat();
}

/// A striped bucket, the middle of its bottom at `at`, open upward; `heap` of popcorn looks out of it (0 to 1).
fn bucket(fx: &mut Fx, at: P3, roll: f64, k: f64, heap: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    if heap > 0.0 {
        for i in 0..7u64 {
            let x = -1.15 + 0.38 * i as f64;
            corn(
                &mut t,
                (x, 2.3 + 0.42 * heap * (1.0 + (i % 2) as f64 - 0.4 * x * x)),
                0.46 * k,
                40 + i,
            );
        }
    }
    const N: i32 = 7;
    for i in 0..N {
        let u = |i: i32| f64::from(i) / f64::from(N) * 2.0 - 1.0;
        t.slab(
            &[
                (0.98 * u(i), 0.0),
                (0.98 * u(i + 1), 0.0),
                (1.46 * u(i + 1), 2.3),
                (1.46 * u(i), 2.3),
            ],
            if i % 2 == 0 { STRIPE } else { SNOW },
        );
    }
    t.bar(-1.56, 2.16, 1.56, 2.42, SNOW);
    fx.tool(t);
}

/// `n` popcorns thrown up from `at` `age` seconds ago, that come down round it, hop once and lie there; `left` of their size.
fn popping(fx: &mut Fx, at: P, age: f64, n: u64, far: (f64, f64), left: f64, seed: u64) {
    if age < 0.0 || left <= 0.03 {
        return;
    }
    for i in 0..n {
        let seed = seed + 7 * i;
        let an = (i as f64 + 0.8 * rnd(seed, 3)) * TAU / n as f64;
        let long = 0.36 + 0.2 * rnd(seed, 4);
        let (fly, hop) = (seg(age, 0.0, long), seg(age, long, long + 0.16));
        let to = lerp(far.0, far.1, rnd(seed, 5));
        let p = polar(at, an, to * eo(fly) + 0.3 * hop);
        let high = 3.2 * bump(fly) + 0.5 * bump(hop);
        let mut t = Tool::new(Place::facing(
            up(p, if high > 0.3 { MID + high } else { 0.3 }),
            8.0 * rnd2(seed, 6) * (fly + 0.3 * hop),
        ));
        corn(
            &mut t,
            (0.0, 0.0),
            (0.3 + 0.08 * rnd(seed, 7)) * left * pop(seg(age, 0.0, 0.08)),
            seed,
        );
        fx.tool(t);
    }
}

// ---- Stadium snacks: a snack from the stand

/// When the crowd heads the snack back, one and two, in beats; when it is open round the enemy, and claps shut.
const HEADS: [f64; 2] = [-1.5, -1.0];
const OPENS: f64 = -0.62;
const CLAPS: f64 = -0.2;
/// When the enemy is let go again, in beats.
const LET_GO: f64 = 2.0;

/// Where a shot ends: the middle of the ball it hits, or the place on the page.
fn end_of(shot: &Shot) -> (P, bool) {
    let (touch, end) = shot.at(1.0);
    let hits = matches!(shot.on, On::Ball | On::Dome);
    (if hits { off(touch, end, 1.0, 0.0) } else { touch }, hits)
}

/// Which way a thing goes that goes to `way`, as the side it goes to (1 right, -1 left) and how far it leans off the level.
fn lean(way: f64) -> (f64, f64) {
    let side = if cos(way) >= 0.0 { 1.0 } else { -1.0 };
    (side, angle((0.0, 0.0), (side * cos(way), side * sin(way))))
}

/// Where a shot is thrown back: the sharpest corner of its way (0 to 1 of it, up to where it lands), and the place.
fn corner(shot: &Shot) -> (f64, P) {
    let ways: Vec<(f64, f64)> = (1..40)
        .map(|i| f64::from(i) / 40.0)
        .map(|u| {
            (
                u,
                turn(shot.at(u - 0.025).1, shot.at(u + 0.025).1, 1.0) - shot.at(u - 0.025).1,
            )
        })
        .collect();
    let u = (ways.iter())
        .max_by(|a, b| a.1.abs().total_cmp(&b.1.abs()))
        .filter(|w| w.1.abs() > 0.3)
        .map_or(0.5, |w| w.0);
    (u, shot.at(u).0)
}

/// What the snack does to whom: everything a snack's end is drawn from.
struct Lunch<'a> {
    s: &'a Strike,
    /// The middle of what it lands on, and whether that is a ball, one under a dome, one that bursts.
    c: P,
    hits: bool,
    dome: bool,
    gone: bool,
    ball: Option<usize>,
    /// Whom the second helping gets, on the beat 1: the middle of the ball, its rim there, and whether it stays.
    next: Option<(P, P, Option<usize>)>,
    /// The side the neighbour is on (1 right, -1 left).
    side: f64,
}

impl Lunch<'_> {
    fn new<'a>(s: &'a Strike, shot: &Shot) -> Lunch<'a> {
        let (c, hits) = end_of(shot);
        let blow = (s.blows.iter()).find(|b| b.slot == 0 && dist(b.at, c) < 0.8);
        let next = s.shots.iter().find(|o| o.from_hit).map(|o| {
            let (q, hits) = end_of(o);
            let blow = (s.blows.iter()).find(|b| b.slot > 0 && dist(b.at, q) < 0.8);
            let stays = blow.filter(|b| hits && !b.popped && !b.shielded).map(|b| b.ball);
            (q, o.at(1.0).0, stays)
        });
        Lunch {
            s,
            c,
            hits,
            dome: blow.is_some_and(|b| b.shielded),
            gone: blow.is_some_and(|b| b.popped),
            ball: blow.filter(|b| !b.popped && !b.shielded).map(|b| b.ball),
            next,
            side: next.map_or(s.dir(), |(q, ..)| if q.0 >= c.0 { 1.0 } else { -1.0 }),
        }
    }
}

fn slapback(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.iter().find(|o| !o.from_hit) else {
        return;
    };
    let snack = [Snack::Dog, Snack::Cone, Snack::Corn][s.nth % 3];
    let l = Lunch::new(s, shot);
    let (bend, edge) = corner(shot);
    let tray = vendor(fx, s, snack);
    stand(fx, s, edge);
    if s.b >= -2.5 && s.b < OPENS {
        // from the tray over to the edge, up on one head, up on the next, and back
        let next = (edge.0 + 1.35 * s.dir(), edge.1);
        let into = if edge.1 < 0.5 * s.page.1 { 1.0 } else { -1.0 };
        let (p, u) = if s.b < HEADS[0] {
            let u = s.on(-2.5, HEADS[0]);
            let p = shot.at(bend * u).0;
            (along(tray, p, seg(u, 0.0, 0.4)), u)
        } else if s.b < HEADS[1] {
            let u = s.on(HEADS[0], HEADS[1]);
            let p = along(edge, next, u);
            ((p.0, p.1 + 1.1 * into * bump(u)), 1.0 + 0.5 * u)
        } else {
            let u = s.on(HEADS[1], OPENS);
            let p = shot.at(lerp(bend, 1.0, 0.5 * u)).0;
            ((p.0 + (next.0 - edge.0) * (1.0 - u), p.1), 1.5 + 0.5 * u)
        };
        let k = lerp(0.42, 0.72, seg(u, 0.0, 0.5));
        fx.streaks(up(p, MID), shot.at(bend * u.min(1.0)).1, 1.6, 1.2, WHITE, 0.5);
        whole(fx, snack, p, TAU * u * s.dir(), k, MID + 1.2 + bump(u.min(1.0)));
        return;
    }
    if s.b < OPENS {
        return;
    }
    // (the bun, the cone and the bucket say well enough whom they are for)
    fx.no_ring();
    // (from where it was on to the enemy, and there it is open)
    let from = shot.at(lerp(bend, 1.0, 0.5)).0;
    let p = along(from, l.c, eio(s.on(OPENS, CLAPS)));
    match snack {
        Snack::Dog => hot_dog(fx, &l, p, edge),
        Snack::Cone => ice_cream(fx, &l, p),
        Snack::Corn => popcorn(fx, &l, p),
    }
}

/// A snack in one piece, for the tray and the air.
fn whole(fx: &mut Fx, snack: Snack, at: P, roll: f64, k: f64, h: f64) {
    match snack {
        Snack::Dog => Dog { at, roll, k, gap: SHUT }.whole(fx, h),
        Snack::Cone => {
            let place = Place::facing(up(at, h), roll).scaled(k, k);
            let (mouth, ball) = (place.point((0.0, 0.5)), place.point((0.0, 1.2)));
            scoop(fx, up(ball, h), roll, 1.05 * k, 0.0);
            cone(fx, up(mouth, h), roll, k);
        }
        Snack::Corn => {
            let place = Place::facing(up(at, h), roll).scaled(k, k);
            bucket(fx, up(place.point((0.0, -1.3)), h), roll, k, 1.0);
        }
    }
}

/// The fighter is the one who sells snacks in the stand: a striped tray before it, a paper cap. Where on it the snack of
/// this turn waits.
fn vendor(fx: &mut Fx, s: &Strike, snack: Snack) -> P {
    let k = pop(s.on(-4.0, -3.75)) * (1.0 - ei(s.on(2.4, 2.8)));
    let kick = fade(s.since(-2.5), 0.3);
    let tray = (s.me.0, s.me.1 + 1.5 + 0.2 * kick);
    let spot = |i: usize| (tray.0 + s.dir() * (0.95 - 0.95 * i as f64), tray.1 - 0.62);
    let of = [Snack::Dog, Snack::Cone, Snack::Corn];
    let mine = spot(of.iter().position(|&o| o == snack).unwrap_or(0));
    if k <= 0.03 {
        return mine;
    }
    fx.pose(
        s.who,
        Pose {
            squash: 0.1 * ring(s.since(-4.0), 2.0, 0.4) - 0.14 * kick,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let hop = bump(s.on(-3.5, -3.0)) + 1.3 * bump(s.on(-3.0, -2.5));
    for (i, o) in of.into_iter().enumerate() {
        let next = o == snack;
        if next && s.b >= -2.5 {
            continue;
        }
        let p = spot(i);
        let p = if next { (p.0, p.1 - 0.9 * hop) } else { p };
        let (size, roll) = match o {
            Snack::Dog => (0.3, -PI / 2.0 + 0.3),
            Snack::Cone => (0.36, 0.0),
            Snack::Corn => (0.44, 0.0),
        };
        whole(
            fx,
            o,
            p,
            roll + if next { TAU * eio(s.on(-3.0, -2.5)) } else { 0.0 },
            size * k,
            MID + 0.5,
        );
    }
    // the tray, blue and white, on its strap; and the cap
    let mut t = Tool::new(Place::facing(up(tray, MID + 0.5), 0.0).scaled(k, k));
    for side in [-1.0, 1.0] {
        t.taper(
            &[(side * 1.45, 0.2), (side * 1.05, 1.5), (side * 0.7, 2.2)],
            0.1 * k,
            0.08 * k,
            SNOW,
        );
    }
    for i in 0..7 {
        let x = -1.68 + 0.48 * f64::from(i);
        t.bar(x, -0.5, x + 0.48, 0.24, if i % 2 == 0 { BLUE } else { SNOW });
    }
    t.bar(-1.78, 0.14, 1.78, 0.36, SNOW);
    fx.tool(t);
    let mut t = Tool::new(Place::facing(up((s.me.0, s.me.1 - 0.86), MID + 0.5), -0.16 * s.dir()).scaled(k, k));
    t.slab(
        &[(-0.86, 0.0), (0.86, 0.0), (0.7, 0.5), (0.1, 0.74), (-0.6, 0.56)],
        SNOW,
    )
    .slab(&[(-0.86, 0.0), (0.86, 0.0), (0.8, 0.2), (-0.8, 0.2)], BLUE)
    .flat();
    fx.tool(t);
    mine
}

/// The front row of the stand looks up over the page's edge at `edge`: caps, seen from above. What comes to them they head
/// back, one, two.
fn stand(fx: &mut Fx, s: &Strike, edge: P) {
    let into = if edge.1 < 0.5 * s.page.1 { 1.0 } else { -1.0 };
    for i in -2..=3i32 {
        let x = f64::from(i);
        let comes = 0.06 * f64::from(i + 2);
        let k = pop(s.on(-2.9 + comes, -2.6 + comes)) * (1.0 - ei(s.on(-0.4 + comes, -0.1 + comes)));
        if k <= 0.03 {
            continue;
        }
        // (all of them lean to it, and the one under it jumps)
        let jumps = |n: i32, b: f64| if i == n { bump(s.on(b - 0.2, b + 0.25)) } else { 0.0 };
        let by = 0.75 * (jumps(0, HEADS[0]) + jumps(1, HEADS[1])) + 0.16 * bump(s.on(HEADS[0], HEADS[1]));
        let p = (edge.0 + 1.35 * x * s.dir(), edge.1 + into * (by - 0.35));
        let mut t = Tool::new(Place::facing(up(p, LOW), 0.12 * sin(7.0 * x)).scaled(0.62 * k, -0.62 * k * into));
        let brim = [
            (-0.86, 0.3),
            (-0.8, 1.1),
            (-0.4, 1.56),
            (0.4, 1.56),
            (0.8, 1.1),
            (0.86, 0.3),
        ];
        let col = if i % 2 == 0 { BLUE } else { SNOW };
        let other = if i % 2 == 0 { SNOW } else { BLUE };
        t.slab(&smooth(&brim, 3), other);
        t.dot((0.0, 0.0), 0.62 * k, col);
        for a in [-0.9, 0.9] {
            t.taper(
                &[(0.0, 0.0), polar((0.0, 0.0), PI / 2.0 + a, 0.9)],
                0.05 * k,
                0.05 * k,
                mix(col, INK, 0.45),
            )
            .flat();
        }
        t.dot((0.0, 0.0), 0.13 * k, other).flat();
        fx.tool(t);
    }
}

/// You are the sausage: the bun claps shut on the ball, squeezes, and the neighbour has the mustard.
fn hot_dog(fx: &mut Fx, l: &Lunch, p: P, home: P) {
    let s = l.s;
    let roll = -0.13 * s.dir() + TAU * s.dir() * 0.35 * (1.0 - eo(s.on(OPENS, CLAPS)));
    let wide = if l.dome { 1.75 } else { SHUT };
    let k = lerp(0.72, 1.0, eo(s.on(OPENS, CLAPS)));
    // open, clap, squeeze, open: out with you; and off it goes
    let chews = 0.12 * fade(s.since(0.5), 0.2);
    let leaves = if l.dome {
        s.on(0.2, 1.2)
    } else {
        s.on(LET_GO + 0.45, 3.5)
    };
    let gap = if s.b < 0.0 {
        lerp(lerp(SHUT, 2.1, eo(s.on(OPENS, CLAPS))), wide, ei(s.on(CLAPS, 0.0)))
    } else {
        let opens = if l.gone { 0.95 } else { LET_GO };
        let open = eo(s.on(opens, opens + 0.25)) * (1.0 - ei(s.on(LET_GO + 0.3, LET_GO + 0.5)));
        // (thrown back by a dome it shuts on nothing)
        let wide = if l.dome {
            lerp(wide, SHUT, eo(s.on(0.2, 0.4)))
        } else {
            wide
        };
        lerp(wide - chews, 1.75, open)
    };
    let at = along(p, home, ei(leaves));
    let dog = Dog {
        at: (at.0, at.1 - 1.4 * bump(leaves)),
        roll: roll - TAU * 1.5 * s.dir() * ei(leaves),
        k: k * (1.0 - ei(leaves)),
        gap,
    };
    let held = s.b < LET_GO + 0.1 && l.hits && !l.gone && !l.dome;
    let sausage = !(l.gone && s.b > 0.95) || s.b > LET_GO + 0.45;
    if dog.k > 0.03 {
        dog.back(fx, if leaves <= 0.0 { LOW } else { MID + 0.6 }, sausage);
        if l.gone && s.b > 0.95 {
            pickle(fx, s, l.c, l.side);
        }
        let over = s.b > CLAPS + 0.05;
        dog.front(fx, if over { MID + 0.6 } else { LOW });
        if held || s.b < 0.0 || !l.hits || l.dome || (l.gone && s.b < 0.95) {
            // (it is on the sausage as it comes, and on the ball as it shuts)
            let (h, on) = if s.b < CLAPS {
                (LOW, 1.0)
            } else {
                (MID + 0.7, s.on(CLAPS, -0.05))
            };
            Dog { gap: SHUT, ..dog }.mustard(fx, h, 0.5 - 0.5 * on, 0.5 + 0.5 * on);
        }
    }
    let claps = seg(s.age, 0.0, 0.5);
    fx.chips(up(l.c, MID + 1.0), None, s.age, 0.6, 9, 6.0, CRUMB, s.seed + 3);
    if claps > 0.0 && claps < 1.0 && !l.dome {
        fx.shock(l.c, 3.4, claps, CRUMB);
    }
    if let Some(ball) = l.ball {
        // held tight, squeezed twice, and spat out
        let hop = seg(s.b, LET_GO + 0.05, LET_GO + 0.7);
        let tight = (1.0 - s.on(LET_GO, LET_GO + 0.1)) * s.on(-0.01, 0.0);
        fx.pose(
            ball,
            Pose {
                squash: -tight * (0.04 + 0.24 * fade(s.age, 0.25) + 0.18 * fade(s.since(0.5), 0.2)),
                way: PI / 2.0 + dog.roll * f64::from(u8::from(held)),
                lift: 1.5 * bump(hop),
                off: (0.0, -0.5 * bump(hop)),
                roll: 360.0 * eo(hop) * s.dir(),
                ..Pose::REST
            },
        );
        // the mustard is still on it
        let a = 1.0 - s.on(3.1, 3.5);
        if !held && s.b > 0.0 && a > 0.0 {
            let c = (l.c.0, l.c.1 - 0.5 * bump(hop));
            let turned = TAU * eo(hop) * s.dir() - 0.13 * s.dir();
            let line: Vec<(P, f64)> = (0..=24)
                .map(|i| -0.86 + 1.72 * f64::from(i) / 24.0)
                .map(|x| (off(c, turned, x, 0.3 * zigzag(4.6 * x) * (1.0 - 0.5 * x * x)), 0.15 * a))
                .collect();
            fx.pipe(MID + 0.4 + 1.5 * bump(hop), &line, MUSTARD, 0.0);
        }
    }
    // the squirt: out of the end that looks at the neighbour, in a zigzag, and on 1 it is there
    let end = dog.place(MID).point((2.75 * l.side, 0.0));
    squirt(fx, l, end);
}

/// The second helping of a hot dog: mustard, from `end` of it to the neighbour.
fn squirt(fx: &mut Fx, l: &Lunch, end: P) {
    let s = l.s;
    let (to, stays) = match l.next {
        Some((_, rim, ball)) => (rim, ball),
        None => (off(end, 0.0, 1.9 * l.side, 1.1), None),
    };
    let goes = ei(s.on(0.5, 1.0));
    if goes <= 0.0 || s.b > 3.5 {
        return;
    }
    let (way, far) = (angle(end, to), dist(end, to));
    let dries = s.on(2.5, 3.5);
    let from = 0.12 * eo(s.on(1.0, 1.4)) + 0.88 * dries;
    if goes > from + 0.02 {
        let line: Vec<(P, f64)> = (0..=36)
            .map(|i| lerp(from, goes, f64::from(i) / 36.0))
            .map(|u| {
                let side = 0.42 * zigzag(1.6 * u * far) * bump(0.08 + 0.84 * u);
                (off(end, way, u * far, side), 0.13 + 0.08 * u)
            })
            .collect();
        fx.pipe(if s.b < 1.0 { MID + 0.8 } else { 0.4 }, &line, MUSTARD, 0.0);
    }
    if s.b < 1.0 {
        return;
    }
    fx.crown(
        up(to, MID + 0.5),
        1.35,
        seg(s.since(1.0), 0.0, 0.42),
        MUSTARD,
        s.seed + 11,
    );
    if let (Some(_), Some((c, ..))) = (stays, l.next) {
        // it runs down its glass
        let u = s.on(1.0, 3.5);
        let p = along(c, to, 0.55);
        let r = pop(s.on(1.0, 1.15)) * (1.0 - ei(u));
        let mut t = Tool::new(Place::facing(up((p.0, p.1 + 0.3 * ei(u)), MID + 0.3), 0.0).scaled(r, r));
        for (x, long, w) in [(-0.42, 0.5, 0.15), (0.04, 0.95, 0.19), (0.44, 0.35, 0.14)] {
            t.taper(&[(x, 0.0), (x, -0.3 - long * eo(u))], 0.12 * r, w * r, MUSTARD);
        }
        t.slab(
            &smooth(&jagged((0.0, 0.0), 0.74, 9, 0.66, 0.2, 0.2, s.seed), 2),
            MUSTARD,
        );
        t.oval((-0.2, 0.24), 0.2, 0.1, WHITE).flat();
        fx.tool(t);
    }
}

/// Nobody in it: a pickle rolls out, and lies there.
fn pickle(fx: &mut Fx, s: &Strike, c: P, side: f64) {
    let u = eo(s.on(1.05, 2.1));
    let k = 1.0 - ei(s.on(3.0, 3.5));
    let p = (c.0 + side * 1.2 * u, c.1 + 1.9 * u);
    let mut t = Tool::new(Place::facing(up(p, LOW + 0.2), 0.3 * side + 5.0 * side * u).scaled(k, k));
    t.taper(
        &curve((-0.8, 0.1), (0.0, -0.24), (0.8, 0.1), 5),
        0.42 * k,
        0.4 * k,
        PICKLE,
    );
    for (x, y) in [(-0.6, 0.2), (-0.15, -0.2), (0.3, 0.16), (0.7, -0.05), (-0.85, -0.1)] {
        t.dot((x, y), 0.09 * k, mix(PICKLE, INK, 0.4)).flat();
    }
    fx.tool(t);
}

/// You are the scoop: the cone comes up under the ball, a pink scoop and a cherry land on its head.
fn ice_cream(fx: &mut Fx, l: &Lunch, p: P) {
    let s = l.s;
    let opens = eo(s.on(OPENS, CLAPS));
    let shuts = ei(s.on(CLAPS, 0.0));
    let rest = if l.dome { 1.9 } else { 1.0 };
    let turned = TAU * s.dir() * 0.35 * (1.0 - opens);
    let k = lerp(0.72, 1.0, opens);
    // the cone, till it breaks
    let breaks = s.since(if l.dome {
        0.25
    } else if l.hits {
        LET_GO
    } else {
        2.6
    });
    let falls = if l.gone { ei(s.on(2.2, 2.7)) } else { 0.0 };
    if breaks < 0.0 || l.gone {
        let low =
            lerp(lerp(0.4, 1.7, opens), 0.42 * rest, shuts) - 0.14 * fade(s.age, 0.2) * f64::from(u8::from(s.b >= 0.0));
        let at = (p.0 + 1.6 * falls * l.side, p.1 + low * k.max(0.8) + 0.9 * falls);
        cone(
            fx,
            up(at, if s.b < CLAPS { LOW } else { MID + 0.5 }),
            turned + 1.9 * falls * l.side,
            k * (1.0 - ei(s.on(3.0, 3.5))),
        );
    } else {
        for (i, way) in [0.3, 1.2, 1.9, 2.9].into_iter().enumerate() {
            fx.chips(
                up((l.c.0, l.c.1 + 1.0), MID),
                Some(way),
                breaks,
                1.1,
                5,
                4.5,
                WAFFLE,
                s.seed + i as u64,
            );
        }
        fx.dust(l.c, 2.0, seg(breaks, 0.0, 0.5), s.seed + 8);
    }
    // the pink one: on its head, it slips, and on 1 it is on the neighbour's
    let head = if l.gone { 0.5 } else { 1.42 * rest };
    let lands = (l.c.0, l.c.1 - head);
    let (to, stays) = match l.next {
        Some((c, _, ball)) => ((c.0, c.1 - 1.25), ball),
        None => ((l.c.0 + 2.6 * l.side, l.c.1 + 0.9), None),
    };
    let slips = ei(s.on(0.3, 0.6));
    let flies = s.on(0.55, 1.0);
    let melts = s.on(1.5, 3.4);
    let (at, roll, h, flat) = if s.b < 0.0 {
        let high = lerp(lerp(0.9, 3.0, opens), head, shuts);
        (
            (p.0, p.1 - high),
            turned,
            if s.b < CLAPS { LOW } else { MID + 0.6 },
            0.0,
        )
    } else if s.b < 0.55 {
        let q = (lands.0 + 0.8 * l.side * slips, lands.1 + 0.25 * slips);
        (q, 0.5 * l.side * slips, MID + 0.6, 0.3 * fade(s.age, 0.22))
    } else if s.b < 1.0 {
        let from = (lands.0 + 0.8 * l.side, lands.1 + 0.25);
        let q = along(from, to, flies);
        (
            (q.0, q.1 - 1.3 * bump(flies)),
            0.5 * l.side * (1.0 - flies),
            MID + 1.0,
            0.0,
        )
    } else {
        let q = (to.0, to.1 + 0.5 * melts);
        (
            q,
            0.1 * sin(s.b * PI),
            MID + 0.5,
            0.32 * fade(s.since(1.0), 0.22) + 0.45 * melts,
        )
    };
    let r = 0.98 * k * (1.0 - ei(s.on(2.95, 3.5)));
    scoop(fx, up(at, h), roll, r, flat);
    if s.b >= 1.0 {
        fx.crown(
            up((to.0, to.1 + 0.4), LOW),
            1.7,
            seg(s.since(1.0), 0.0, 0.42),
            BERRY,
            s.seed + 12,
        );
        if stays.is_some() {
            // it runs down over its face
            let u = eo(s.on(1.1, 2.8)) * (1.0 - s.on(2.95, 3.5));
            for (x, long) in [(-0.5, 0.7), (0.05, 1.15), (0.52, 0.55)] {
                let top = (to.0 + x, to.1 + 0.55);
                let tip = (top.0, top.1 + 0.2 + long * u);
                fx.pipe(MID + 0.4, &[(top, 0.17 * u), (tip, 0.21 * u)], BERRY, 0.0);
            }
        }
    }
    let drop = seg(breaks, 0.0, 0.3);
    if let Some(ball) = l.ball {
        fx.pose(
            ball,
            Pose {
                squash: -0.3 * fade(s.age, 0.22) - 0.2 * fade(breaks - 0.3, 0.2),
                way: PI / 2.0,
                lift: 0.5 * bump(drop),
                roll: 14.0 * ring(s.age, 2.0, 0.8),
                ..Pose::REST
            },
        );
    }
}

/// The whole bucket over its head: it goes on popping in there, and on 1 a big one hops over to the neighbour.
fn popcorn(fx: &mut Fx, l: &Lunch, p: P) {
    const POPS: [f64; 5] = [0.0, 0.5, 1.0, 1.5, 2.0];
    let s = l.s;
    let over = eo(s.on(OPENS, CLAPS));
    let drops = ei(s.on(CLAPS, 0.0));
    // (its open edge: over the ball's eyes, on a dome, on the bare mat)
    let edge = if l.dome {
        // (it breaks, and the bucket comes down on its head after all)
        lerp(-1.5, -0.42, ei(s.on(0.25, 0.5)))
    } else if l.hits && !l.gone {
        -0.42
    } else {
        0.9
    };
    let left = 1.0 - ei(s.on(2.95, 3.5));
    let rattles: f64 = POPS.iter().map(|&b| ring(s.since(b), 2.0, 0.3)).sum();
    let jumps: f64 = POPS.iter().skip(1).map(|&b| bump(seg(s.b, b, b + 0.3))).sum();
    let off_ = s.on(LET_GO, 3.0);
    let k = lerp(0.72, 1.0, over) * (1.0 - ei(off_));
    // upside down: its bottom is up
    let bottom = (
        p.0 - 2.6 * s.dir() * eo(off_),
        p.1 + lerp(-1.2 - 0.9 * over, edge, drops) - 2.3 * k - 0.4 * jumps - 3.4 * eo(off_),
    );
    let roll = PI + 0.12 * s.dir() + 0.1 * rattles - s.dir() * (2.2 * (1.0 - over) + 5.0 * off_);
    // what lies about already, the wig under it, the bucket, what flies
    let gone_up = s.b >= LET_GO;
    if let Some(ball) = l.ball {
        fx.pose(
            ball,
            Pose {
                squash: -0.28 * fade(s.age, 0.2) - 0.1 * jumps.min(1.0),
                way: PI / 2.0,
                roll: 10.0 * rattles + 12.0 * sin(s.t * 40.0) * bump(s.on(2.9, 3.3)),
                ..Pose::REST
            },
        );
    }
    if gone_up || s.b >= 0.0 {
        let wig = if l.gone || !l.hits { 0.35 } else { -0.78 };
        let shaken = eo(s.on(3.0, 3.3)) * f64::from(u8::from(l.hits && !l.gone));
        let mut t = Tool::new(Place::facing(
            up(l.c, if l.hits && !l.gone { MID + 0.3 } else { 0.5 }),
            0.0,
        ));
        for i in 0..7u64 {
            let x = -0.78 + 0.26 * i as f64;
            let y = -(wig + 0.5 * x * x) + 0.3 * (i % 2) as f64;
            let q = (x * (1.0 + 1.6 * shaken), y * (1.0 + 0.9 * shaken));
            corn(&mut t, q, 0.36 * left * (1.0 - shaken), s.seed + 50 + i);
        }
        if s.b > 1.9 && left > 0.03 {
            fx.tool(t);
        }
    }
    let from = (l.c.0, l.c.1 + edge.min(0.4));
    for (i, &b) in POPS.iter().enumerate() {
        let n = [11, 4, 4, 4, 9][i];
        popping(fx, from, s.since(b), n, (1.7, 3.3), left, s.seed + 100 * i as u64);
    }
    if k > 0.03 {
        bucket(
            fx,
            up(bottom, MID + 0.6 + 2.0 * off_),
            roll,
            k,
            if s.b < 0.0 { 1.0 - drops } else { 0.0 },
        );
    }
    // the big one
    let Some((c, _, _)) = l.next else { return };
    let to = (c.0, c.1 - 1.1);
    let at = if s.b < 0.5 {
        return;
    } else if s.b < 1.0 {
        let u = s.on(0.5, 1.0);
        let q = along(from, to, u);
        (q.0, q.1 - 1.5 * bump(u))
    } else {
        let u = s.on(1.0, 1.6);
        (to.0 + 1.5 * l.side * u, to.1 - 1.1 * bump(u) + 0.7 * u)
    };
    let mut t = Tool::new(Place::facing(up(at, MID + 1.2), 7.0 * s.b));
    corn(&mut t, (0.0, 0.0), 0.72 * left, s.seed + 77);
    fx.tool(t);
}

// ---- HORNS UP: free T-shirts

/// How big the three shirts are: too small, a size too big, a tent.
const SIZES: [f64; 3] = [0.66, 0.92, 1.36];
/// When the shirts are shot, in beats before each hits.
const SHOOTS: f64 = 1.0;
/// How far on its way a shirt comes open.
const UNROLLS: f64 = 0.24;
/// When the enemy gets rid of them, in beats.
const DROPS: f64 = 2.85;

/// The `i`th shirt's cloth and its print.
fn cloth(i: usize) -> (Col, Col) {
    [(BLUE, WHITE), (SNOW, BLUE), (GOLD, BLUE_LO)][i.min(2)]
}

/// Half the outline of a T-shirt hanging from its collar, the collar's middle at 0: `limp` lets its sleeves hang.
fn half_shirt(limp: f64) -> [P; 7] {
    [
        (0.5, 0.1),
        (0.95, 0.06),
        (1.95 - 0.35 * limp, -0.62 - 0.5 * limp),
        (1.62 - 0.4 * limp, -1.22 - 0.4 * limp),
        (1.12, -0.86),
        (1.16, -2.5),
        (0.0, -2.62),
    ]
}

/// A shirt on a tool's page, its collar's middle at 0.
fn shirt(t: &mut Tool, i: usize, limp: f64) {
    let (col, mark) = cloth(i);
    let half = half_shirt(limp);
    let mut pts: Vec<P> = half.to_vec();
    pts.extend(half.iter().rev().skip(1).map(|p| (-p.0, p.1)));
    t.slab(&pts, col);
    // the hole for a head, the seams of its sleeves, and a big star
    paint(t, &egg((0.0, -0.06), 0.46, 0.2, 0.0), mix(col, INK, 0.65));
    for side in [-1.0, 1.0] {
        t.slab(
            &[
                (side * 1.0, 0.0),
                (side * 1.07, -0.04),
                (side * 1.16, -0.84),
                (side * 1.08, -0.84),
            ],
            mix(col, INK, 0.35),
        )
        .flat();
    }
    let star: Vec<P> = (0..10)
        .map(|i| {
            polar(
                (0.0, -1.5),
                PI / 2.0 + f64::from(i) * TAU / 10.0,
                if i % 2 == 0 { 0.66 } else { 0.28 },
            )
        })
        .collect();
    // (two coats of it: glass is clearer in its middle)
    for _ in 0..2 {
        t.slab(&star, mark).flat().glass(0.99);
    }
}

/// A shirt rolled up tight, two rubber bands round it, lying along `ang`.
fn roll_up(fx: &mut Fx, at: P3, ang: f64, i: usize, k: f64) {
    if k <= 0.03 {
        return;
    }
    let (col, mark) = cloth(i);
    let r = 0.4 + 0.06 * i as f64;
    let mut t = Tool::new(Place::along(at, ang).scaled(k, k));
    t.rod((-0.62, 0.0), (0.62, 0.0), r * k, col);
    for x in [-0.36, 0.36] {
        t.bar(x - 0.09, -r, x + 0.09, r, mark).flat();
    }
    t.oval((0.72, 0.0), 0.18, 0.7 * r, mix(col, INK, 0.3)).flat();
    fx.tool(t);
}

fn horns_up(fx: &mut Fx, s: &Strike) {
    let aim = s.way;
    let lands: Vec<f64> = s.shots.iter().map(|shot| s.b - shot.age / s.beat).collect();
    let last = lands.last().copied().unwrap_or(0.0) - SHOOTS;
    cannon(fx, s, aim, &lands, last);
    for (i, shot) in s.shots.iter().enumerate() {
        let (c, hits) = end_of(shot);
        let shoots = lands[i] - SHOOTS;
        if s.b >= shoots && shot.age < 0.0 {
            let u = seg(s.b, shoots, lands[i]);
            let start = polar(s.me, aim, 2.6);
            let p = along(start, shot.at(u).0, seg(u, 0.0, 0.25));
            fx.streaks(up(p, MID), shot.at(u).1, 1.8 + 0.6 * i as f64, 1.2, WHITE, 0.7);
            if u < UNROLLS {
                roll_up(
                    fx,
                    up(p, MID + 0.8 + bump(u)),
                    aim + TAU * 2.0 * u,
                    i,
                    1.0 + 0.12 * i as f64,
                );
            } else {
                // it comes open in the air, and flies on, collar first and with both sleeves out
                let open = pop(seg(u, UNROLLS, UNROLLS + 0.22));
                let near = eio(seg(u, 0.72, 1.0));
                let flat = (aim + PI / 2.0 + PI).rem_euclid(TAU) - PI;
                let flaps = sin(TAU * 5.0 * u);
                let k = SIZES[i.min(2)] * (0.4 + 0.6 * open);
                let p = along(p, (c.0, c.1 + 0.62), near);
                let mut t = Tool::new(
                    Place::facing(up(p, MID + 0.8 + 0.6 * bump(u)), flat * (1.0 - near) + 0.05 * flaps)
                        .scaled(k * (1.0 + 0.05 * flaps), k * (1.0 - 0.10 * flaps)),
                );
                shirt(&mut t, i, 0.10 * flaps);
                fx.tool(t);
            }
        } else if shot.age >= 0.0 {
            let blow = s
                .blows
                .iter()
                .find(|b| (b.age - shot.age).abs() < 1e-3 && dist(b.at, c) < 0.7);
            put_on(fx, s, i, c, hits && blow.is_some_and(|b| !b.shielded), shot);
        }
    }
    dressed(fx, s, &lands);
}

/// The cannon in front of the fighter: three shirts hop into it, once an eighth, and out they go.
fn cannon(fx: &mut Fx, s: &Strike, aim: f64, lands: &[f64], last: f64) {
    let k = pop(s.on(-4.0, -3.75)) * (1.0 - ei(s.on(last + 1.0, last + 1.3)));
    if k <= 0.03 {
        return;
    }
    let fired = lands.iter().map(|b| fade(s.since(b - SHOOTS), 0.3)).fold(0.0, f64::max);
    let gulp = [-3.0, -2.5, -2.0]
        .map(|b| ring(s.since(b), 3.0, 0.3))
        .into_iter()
        .sum::<f64>();
    let grip = polar(s.me, aim, 1.95 - 0.7 * fired);
    let (side, _) = lean(aim);
    let mut t = Tool::new(Place::along(up(grip, MID + 0.4), aim).scaled(k, k * (1.0 + 0.16 * gulp + 0.12 * fired)));
    // its bottle of air under it, its handle, its fat barrel
    t.rod((-0.75, -0.86), (0.35, -0.86), 0.3 * k, GOLD).metal();
    t.dot((0.72, -0.86), 0.14 * k, STEEL).metal();
    t.taper(&[(-0.9, -0.3), (-1.2, -1.05)], 0.2 * k, 0.16 * k, NIGHT);
    t.slab(&[(-1.25, -0.52), (1.1, -0.62), (1.1, 0.62), (-1.25, 0.52)], BLUE);
    for x in [-0.75, -0.1, 0.55] {
        t.bar(x - 0.13, -0.55, x + 0.13, 0.55, WHITE).flat();
    }
    t.oval((1.12, 0.0), 0.3, 0.8, GOLD).metal();
    t.oval((1.18, 0.0), 0.19, 0.58, NIGHT).flat();
    fx.tool(t);
    let mouth = polar(s.me, aim, 3.2);
    for (i, b) in [-3.0, -2.5, -2.0].into_iter().enumerate() {
        // up out of nowhere, over, and in
        let u = s.on(b - 0.5, b);
        if u > 0.0 && u < 1.0 {
            let from = (s.me.0 - 0.6 * side, s.me.1 - 1.3);
            let p = along(from, mouth, u);
            let p = (p.0, p.1 - 2.6 * bump(u) * (1.0 - 0.3 * u));
            roll_up(
                fx,
                up(p, MID + 1.4),
                lerp(-PI / 2.0, aim + side * PI, u),
                i,
                pop(seg(u, 0.0, 0.3)) * (1.0 - 0.5 * ei(u)),
            );
        }
    }
    for (i, b) in lands.iter().enumerate() {
        let age = s.since(b - SHOOTS);
        if age < 0.0 {
            continue;
        }
        fx.puff(
            up(polar(mouth, aim, 0.7 * eo(seg(age, 0.0, 0.4))), MID + 0.5),
            1.0,
            WHITE,
            seg(age, 0.0, 0.45),
            s.seed + i as u64,
        );
        fx.star(up(mouth, MID + 0.6), 1.3, BLUE, age, s.seed + 9);
    }
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), aim, -0.3 * fired),
            squash: -0.12 * fired,
            way: aim,
            ..Pose::REST
        },
    );
}

/// The `i`th shirt has hit: it bursts open, and the ball whose middle is `c` wears it (or it lies on the page there). It
/// is flung off in the end; and if its ball goes off inside it, the bang blows it up like a balloon, and it comes down
/// like a leaf, with nobody in it.
fn put_on(fx: &mut Fx, s: &Strike, i: usize, c: P, worn: bool, shot: &Shot) {
    // (from here on it is paint on the page)
    if s.b >= DROPS + 0.65 {
        return;
    }
    let size = SIZES[i.min(2)];
    let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
    let open = pop(seg(shot.age, 0.0, 0.16));
    let flap = ring(shot.age, 2.5, 0.8);
    let bang = goes_off(s, c).filter(|_| worn);
    let leaves = bang.unwrap_or(DROPS + 0.1 * (2 - i.min(2)) as f64);
    let long = if bang.is_some() {
        (DROPS + 0.6 - leaves).clamp(0.5, 2.0)
    } else {
        0.4
    };
    let u = s.on(leaves, leaves + long);
    // (the next one goes on over it; where the ball is gone already it is the mat that gets dressed)
    let (mat, by) = falls_on(s, shot);
    let from = if worn {
        (c.0, c.1 + 0.62)
    } else {
        let p = along(c, mat, eo(seg(shot.age, 0.0, 0.2)));
        (p.0, p.1 - 1.2 * size)
    };
    let (rests, small) = rest(s, i, mat, by);
    let to = off(rests, lie(s, i), 0.0, -1.2 * small);
    let sway = 0.1 * sin(s.b * PI + i as f64) * f64::from(u8::from(worn));
    let limp = if worn {
        0.55 + 0.45 * flap - 0.3 * bump(s.on(2.45, 2.8))
    } else {
        0.1
    };
    let low = LOW - 0.3 + 0.05 * i as f64;
    let (at, h, roll, k, limp) = if bang.is_some() {
        let rise = eo(seg(u, 0.0, 0.22));
        let falls = eio(seg(u, 0.24 + 0.05 * i as f64, 1.0));
        let swing = sin(falls * TAU * 1.25) * (1.0 - falls);
        let p = along(from, to, falls);
        (
            (p.0 + 1.2 * side * swing, p.1 - 1.8 * (rise - falls)),
            lerp(low, MID + 1.2, rise - falls),
            lie(s, i) * falls + side * (0.6 * swing - 0.12 * rise * (1.0 - falls)),
            lerp(size * (1.0 + 0.2 * rise), small, falls),
            lerp(limp * (1.0 - rise), 0.1, falls),
        )
    } else {
        let p = along(from, to, eo(u));
        let hop = if by { bump(u) } else { 0.0 };
        (
            (p.0, p.1 - 1.3 * hop),
            lerp(low, MID + 0.8, hop),
            if by {
                sway * (1.0 - u) + lerp(if worn { 0.0 } else { 0.2 * lie(s, i) }, lie(s, i) + side * TAU, eio(u))
            } else {
                lie(s, i)
            },
            lerp(size * lerp(0.8, 1.0, open), small, ei(u)),
            lerp(limp, 0.1, u),
        )
    };
    let mut t = Tool::new(Place::facing(up(at, h), roll).scaled(k * (1.0 + 0.2 * flap), k * (1.0 - 0.16 * flap)));
    shirt(&mut t, i, limp);
    fx.tool(t);
}

/// The beat on which the ball whose middle is `c` goes off, once it has.
fn goes_off(s: &Strike, c: P) -> Option<f64> {
    (s.blows.iter())
        .find(|b| b.popped && b.landed() && dist(b.at, c) < 0.7)
        .map(|b| s.b - b.age / s.beat)
}

/// The middle of the mat a shirt comes down on, and whether there is one: a ball's, or the one a ball has just gone from.
fn falls_on(s: &Strike, shot: &Shot) -> (P, bool) {
    let (c, hits) = end_of(shot);
    let left = (s.blows.iter()).find(|b| !hits && b.popped && dist(b.at, c) < 2.5);
    (left.map_or(c, |b| b.at), hits || left.is_some())
}

/// Where the `i`th shirt, which came down at `c`, lies on the page in the end, and how big: beside the mat there (`by`), or
/// right where it is.
fn rest(s: &Strike, i: usize, c: P, by: bool) -> (P, f64) {
    let at = if by {
        polar(c, 0.5 + 2.1 * i as f64 + rnd(s.seed, 70), 2.0)
    } else {
        c
    };
    (at, 0.42 * SIZES[i.min(2)].min(1.0))
}

/// How the `i`th shirt lies on the page in the end: its turn.
fn lie(s: &Strike, i: usize) -> f64 {
    0.9 * rnd2(s.seed, 60 + i as u64)
}

/// What the ball in the shirts does: each blow turns it, the last shirt is so big that it looks down at itself, left and
/// right, shakes, and is out of them.
fn dressed(fx: &mut Fx, s: &Strike, lands: &[f64]) {
    // (the shirts' own blows: nothing that joins in later)
    let shirts =
        |b: &&Blow| (s.shots.iter()).any(|shot| (b.age - shot.age).abs() < 1e-3 && dist(b.at, end_of(shot).0) < 0.7);
    let own = || s.blows.iter().filter(shirts);
    let Some(b) = own().rfind(|b| b.landed() && !b.popped && !b.shielded) else {
        return;
    };
    let n = own().filter(|o| o.landed() && o.ball == b.ball).count();
    let shocked = lands.iter().map(|&t| ring(s.since(t), 2.0, 0.5)).sum::<f64>();
    let looks = bump(s.on(2.25, 2.5)) - bump(s.on(2.5, 2.75));
    let shakes = if s.b > DROPS && s.b < DROPS + 0.4 {
        sin(s.t * 60.0)
    } else {
        0.0
    };
    let sinks = if n > 2 {
        0.16 * s.on(2.05, 2.2) * (1.0 - s.on(DROPS, DROPS + 0.1))
    } else {
        0.0
    };
    fx.pose(
        b.ball,
        Pose {
            off: (0.1 * shakes, sinks),
            roll: 16.0 * shocked + 26.0 * looks + 9.0 * shakes,
            ..Pose::REST
        },
    );
}

/// The shirts it threw off lie about, for good.
fn laundry(fx: &mut Fx, s: &Strike) {
    for (i, shot) in s.shots.iter().enumerate() {
        let (c, by) = falls_on(s, shot);
        let a = s.on(DROPS + 0.55, DROPS + 0.65);
        if a <= 0.0 || shot.age <= 0.0 || !fx.seen(c, 4.0) {
            continue;
        }
        let (at, k) = rest(s, i, c, by);
        let (col, mark) = cloth(i);
        let half = half_shirt(0.3);
        let shape = |g: f64| -> Vec<P> {
            let mut pts: Vec<P> = half.to_vec();
            pts.extend(half.iter().rev().skip(1).map(|p| (-p.0, p.1)));
            pts.iter()
                .map(|&(x, y)| {
                    off(
                        at,
                        lie(s, i),
                        x * k + g * x.signum(),
                        -(y + 1.2) * k - g * (y + 1.2).signum(),
                    )
                })
                .collect()
        };
        let mut pen = fx.paper();
        pen.poly(&shape(0.05), BLUE_LO, 0.8 * a)
            .poly(&shape(0.0), col, a)
            .disc(off(at, lie(s, i), 0.0, 0.2 * k), 0.4 * k, mark, a)
            .disc(off(at, lie(s, i), 0.0, -1.16 * k), 0.26 * k, mix(col, INK, 0.6), a);
    }
}

// ---- KISS CAM

const LIPS: Col = hex(0xf01832);
const LIPS_LO: Col = hex(0xb00d2a);
const MOUTH: Col = hex(0x4a0a1c);
const BLUSH: Col = hex(0xff3d7f);
const SCREEN: Col = hex(0xffb9d2);
/// How long a kiss flies, in beats, and when the first ones look out of the screen.
const BLOWN: f64 = 1.0;
const PUCKERS: f64 = -2.0;

/// A pair of lips, `k` big: how far they are open, how much they pucker (0 a smile, 1 a kiss), and how far their corners are
/// up: flapped, they fly.
#[derive(Clone, Copy)]
struct Lips {
    at: P3,
    roll: f64,
    k: f64,
    open: f64,
    pucker: f64,
    flap: f64,
}

/// The two halves of a mouth: the outlines of the upper and the lower lip, and between them what is open.
fn mouth(open: f64, flap: f64) -> [Vec<P>; 3] {
    const UPPER: [P; 9] = [
        (-1.36, 0.0),
        (-1.0, 0.24),
        (-0.62, 0.56),
        (-0.28, 0.7),
        (0.0, 0.52),
        (0.28, 0.7),
        (0.62, 0.56),
        (1.0, 0.24),
        (1.36, 0.0),
    ];
    const LOWER: [P; 7] = [
        (-1.36, 0.0),
        (-0.94, -0.42),
        (-0.46, -0.74),
        (0.0, -0.82),
        (0.46, -0.74),
        (0.94, -0.42),
        (1.36, 0.0),
    ];
    let bend = |(x, y): P| (x, y + 0.5 * flap * x * x);
    let gape = |x: f64| open * (1.0 - (x / 1.36) * (x / 1.36)).max(0.0);
    let up_ = |p: &P| bend((p.0, p.1 + 0.3 * gape(p.0)));
    let down = |p: &P| bend((p.0, p.1 - 0.42 * gape(p.0)));
    // (where they meet: a shallow bow)
    let line: Vec<P> = (0..=12)
        .map(|i| -1.36 + 2.72 * f64::from(i) / 12.0)
        .map(|x| (x, 0.07 * cos(x * 4.6) - 0.03))
        .collect();
    let top = smooth(&UPPER.map(|p| up_(&p)), 3);
    let low = smooth(&LOWER.map(|p| down(&p)), 3);
    let (inner, outer): (Vec<P>, Vec<P>) = (line.iter().map(up_).collect(), line.iter().map(down).collect());
    let ring = |a: &[P], b: &[P]| a.iter().chain(b.iter().rev()).copied().collect::<Vec<P>>();
    [ring(&top, &inner), ring(&low, &outer), ring(&inner, &outer)]
}

fn lips(fx: &mut Fx, l: Lips) {
    if l.k <= 0.03 {
        return;
    }
    let (sx, sy) = (l.k * lerp(1.0, 0.72, l.pucker), l.k * lerp(0.95, 1.25, l.pucker));
    let mut t = Tool::new(Place::facing(l.at, l.roll).scaled(sx, sy));
    let [top, low, gap] = mouth(l.open, l.flap);
    // a sticker's white edge
    for half in [&top, &low] {
        let pts: Vec<P> = half.iter().map(|&(x, y)| (1.13 * x, 1.2 * y)).collect();
        t.slab(&pts, SNOW).flat();
    }
    t.slab(&gap, MOUTH).flat();
    t.slab(&low, LIPS).slab(&top, mix(LIPS, LIPS_LO, 0.35));
    let gape = 0.42 * l.open;
    paint(&mut t, &egg((-0.42, -0.42 - gape * 0.9), 0.3, 0.1, -0.2), WHITE);
    paint(
        &mut t,
        &egg((-0.32, 0.42 + 0.7 * gape), 0.14, 0.07, 0.4),
        mix(LIPS, WHITE, 0.7),
    );
    fx.tool(t);
}

/// The print of a kiss, `k` big: the same mouth, a little open, as flat shapes.
fn kissed_lips() -> Vec<Vec<P>> {
    let [top, low, _] = mouth(0.42, 0.0);
    vec![top, low]
}

/// Where the big screen hangs: before the fighter if there is room, `HALF` to each side of its middle, over no ball.
const HALF: P = (3.05, 2.05);

fn hangs(s: &Strike) -> P {
    let (w, h) = s.page;
    let free = |p: &P| {
        (s.foes.iter().chain(s.mates.iter()))
            .map(|b| {
                let (dx, dy) = ((b.at.0 - p.0).abs() - HALF.0, (b.at.1 - p.1).abs() - HALF.1);
                dist((dx.max(0.0), dy.max(0.0)), (0.0, 0.0))
            })
            .all(|d| d > 1.1)
    };
    // (as near as can be to the row between the fighter and the page's middle: the bars lie over the page's top)
    let row = lerp(s.me.1, 0.5 * h, 0.35).clamp(5.9, (h - 5.0).max(5.9));
    let x = |i: i32| (s.me.0 + s.dir() * (4.7 + 0.4 * f64::from(i))).clamp(HALF.0, w - HALF.0);
    (0..60)
        .map(|n| {
            let up_ = 0.45 * f64::from((n / 4 + 1) / 2) * if (n / 4) % 2 == 0 { 1.0 } else { -1.0 };
            (x(n % 4), row + up_)
        })
        .filter(|p| p.1 > 2.2 && p.1 < h - 2.4)
        .find(free)
        .unwrap_or((x(0), row))
}

fn kiss_cam(fx: &mut Fx, s: &Strike) {
    let hung = hangs(s);
    let last = (s.shots.iter()).map(|o| s.b - o.age / s.beat).fold(0.0, f64::max);
    let foe = s.aim.unwrap_or(s.to);
    big_screen(fx, s, hung, last);
    // it sees itself up there: who, me?
    let looks = bump(s.on(-3.25, -2.75)) - bump(s.on(-2.75, -2.25));
    if let Some(b) = s.foes.iter().find(|f| dist(f.at, foe) < 0.7).filter(|_| s.b < 0.0) {
        let flees = eio(s.on(PUCKERS + 0.5, -0.7)) - ei(s.on(-0.3, 0.0));
        fx.pose(
            b.ball,
            Pose {
                off: polar((0.0, 0.0), s.way, 0.3 * flees),
                roll: 26.0 * looks + 5.0 * flees * sin(s.t * 45.0),
                ..Pose::REST
            },
        );
    }
    if s.b > -0.25 {
        fx.no_ring();
    }
    // the fighter hops as the screen comes down, and with every kiss it blows
    let mut blows = 0.0_f64;
    for (i, shot) in s.shots.iter().enumerate() {
        let lands = s.b - shot.age / s.beat;
        blows = blows.max(fade(s.since(lands - BLOWN), 0.3));
        kiss(fx, s, shot, i, lands, hung);
    }
    let hops = bump(s.on(-3.9, -3.5)) + 0.7 * bump(s.on(PUCKERS - 0.1, PUCKERS + 0.3));
    fx.pose(
        s.who,
        Pose {
            off: (0.0, -0.35 * hops),
            lift: 0.5 * hops,
            squash: 0.2 * blows,
            way: s.way,
            ..Pose::REST
        },
    );
}

/// The big screen of the stadium, on its cables: the one it is looking for, live, and then two lips beside it.
fn big_screen(fx: &mut Fx, s: &Strike, hung: P, last: f64) {
    let comes = s.on(-4.35, -3.85);
    let goes = ei(s.on(last - 0.35, last + 0.45));
    if goes >= 1.0 {
        return;
    }
    let clank = ring(s.since(-3.85), 2.0, 0.5);
    let at = (
        hung.0,
        hung.1 - 11.0 * (1.0 - comes * (2.0 - comes)) - 13.0 * goes - 0.12 * clank,
    );
    let sway = 0.035 * clank + 0.012 * sin(s.t * 2.2);
    let h = MID + 1.4;
    let place = Place::facing(up(at, h), sway);
    // a picture: pink, and the paler rays that turn in it
    let mut t = Tool::new(place);
    for side in [-1.0, 1.0] {
        t.rod((side * 2.3, HALF.1), (side * 2.3, HALF.1 + 16.0), 0.13, STEEL);
    }
    t.bar(-HALF.0, -HALF.1, HALF.0, HALF.1, NIGHT);
    t.bar(-2.62, -1.62, 2.62, 1.62, SCREEN).flat();
    // (the picture goes after the one who tries to get out of it)
    let runs = s.on(PUCKERS + 0.5, last - BLOWN);
    let pan = 0.9 * sin(runs * TAU * 1.5) * bump(runs);
    for i in -3..=3i32 {
        let x = 1.5 * f64::from(i) - 0.9 * pan;
        let clip = |x: f64| x.clamp(-2.62, 2.62);
        let ray = [(x - 0.7, -1.62), (x - 0.1, -1.62), (x + 0.7, 1.62), (x + 0.1, 1.62)].map(|(x, y)| (clip(x), y));
        t.slab(&ray, mix(SCREEN, WHITE, 0.4)).flat();
    }
    fx.tool(t);
    // the one in it: looks left, looks right; and what comes to it
    let near = s.on(PUCKERS - 0.05, -1.0);
    let steps = [PUCKERS, -1.5].iter().map(|&b| eo(s.on(b, b + 0.15))).sum::<f64>();
    let looks = bump(s.on(-3.25, -2.75)) - bump(s.on(-2.75, -2.25));
    let alone = 1.0 - eo(s.on(PUCKERS - 0.1, PUCKERS + 0.1));
    let shown = pop(s.on(-3.75, -3.5));
    let side = if s.dir() > 0.0 { 1 } else { 0 };
    let x = 0.95 * (1.0 - alone) * s.dir() + 0.5 * looks + 0.25 * pan;
    let r = 1.18 * shown * (1.0 + 0.04 * sin(s.t * 40.0) * near);
    fx.ghost(side, up(place.point((x, 0.0)), h), r, 1.0);
    if steps > 0.0 && s.b < -BLOWN {
        let k = 0.5 + 0.36 * steps;
        lips(
            fx,
            Lips {
                at: up(place.point((-1.35 * s.dir() + 0.5 * s.dir() * (steps - 1.0), 0.0)), h),
                roll: -0.2 * s.dir(),
                k: k * 0.95,
                open: 0.0,
                pucker: 0.4 + 0.6 * bump(s.on(PUCKERS + 0.25, PUCKERS + 0.5)).max(eo(s.on(-1.5, -1.3))),
                flap: 0.0,
            },
        );
    }
    // the frame over it, its bulbs running round
    let mut t = Tool::new(place);
    for y in [-1.0, 1.0] {
        t.bar(-HALF.0, y * 1.8 - 0.25, HALF.0, y * 1.8 + 0.25, NIGHT);
    }
    for x in [-1.0, 1.0] {
        t.bar(x * 2.8 - 0.25, -HALF.1, x * 2.8 + 0.25, HALF.1, NIGHT);
    }
    let mut n = 0i32;
    let step = (2.0 * s.b).floor() as i32;
    let mut bulb = |t: &mut Tool, x: f64, y: f64| {
        let on = (n + step).rem_euclid(3) != 0;
        n += 1;
        t.dot((x, y), 0.17, if on { hex(0xfff0a0) } else { hex(0xd07a1e) })
            .flat();
    };
    for i in 0..9 {
        bulb(&mut t, -2.8 + 0.7 * f64::from(i), 1.8);
    }
    for i in 0..4 {
        bulb(&mut t, 2.8, 1.08 - 0.72 * f64::from(i));
    }
    for i in 0..9 {
        bulb(&mut t, 2.8 - 0.7 * f64::from(i), -1.8);
    }
    for i in 0..4 {
        bulb(&mut t, -2.8, -1.08 + 0.72 * f64::from(i));
    }
    fx.tool(t);
}

/// One kiss: out of the screen on flapping lips, smack, a pull, and off with it; the kissed one goes pink all over.
fn kiss(fx: &mut Fx, s: &Strike, shot: &Shot, i: usize, lands: f64, hung: P) {
    let (c, hits) = end_of(shot);
    let blow = (s.blows.iter()).find(|b| (b.age - shot.age).abs() < 1e-3 && dist(b.at, c) < 0.8);
    let gone = !hits || blow.is_some_and(|b| b.popped);
    let dome = blow.is_some_and(|b| b.shielded);
    let from = (hung.0 + 0.8 * s.dir(), hung.1);
    let way = angle(from, c);
    let b = s.b - lands;
    let side = if cos(way) >= 0.0 { 1.0 } else { -1.0 };
    // (on the bare page it lands with its whole mouth, on a ball it stays at its near side)
    let far = if gone {
        0.0
    } else if dome {
        2.6
    } else {
        1.66
    };
    let spot = polar(c, way + PI, far);
    let tilt = 0.16 * side * rnd2(s.seed, 30 + i as u64) - 0.12 * side;
    if (-BLOWN..0.0).contains(&b) {
        let u = seg(b, -BLOWN, 0.0);
        let bow = off(along(from, spot, 0.5), way, 0.0, -side * (1.6 + 0.5 * (i % 2) as f64));
        let path = curve(from, bow, spot, 16);
        let (p, _) = along_path(&path, 0.35 * u + 0.65 * ei(u));
        // (flap, flap, flap; and at the end a kiss)
        let shut = eo(seg(u, 0.78, 1.0));
        let flaps = sin(b * TAU * 4.0) * (1.0 - shut);
        fx.streaks(up(p, MID), way, 1.8, 1.6, WHITE, 0.7 * seg(u, 0.2, 0.5));
        lips(
            fx,
            Lips {
                at: up(p, MID + 1.0 + 1.5 * bump(u)),
                roll: tilt - 0.14 * flaps,
                k: lerp(0.8, 1.2, eo(u)),
                open: 0.45 * (1.0 - shut) * (0.6 + 0.4 * flaps),
                pucker: shut,
                flap: 0.75 * flaps,
            },
        );
        return;
    }
    if b < 0.0 || b > 4.2 {
        return;
    }
    // pressed on it, pulled off it, gone up and away
    let pulls = eio(seg(b, 0.25, 0.55));
    let free = seg(b, 0.55, 1.25);
    let looks = if gone {
        bump(seg(b, 0.6, 0.85)) - bump(seg(b, 0.85, 1.1))
    } else {
        0.0
    };
    let away = if gone { seg(b, 1.15, 1.9) } else { free };
    let at = polar(
        spot,
        way + PI,
        0.75 * pulls + 0.9 * eo(away) - 0.25 * bump(seg(b, 0.0, 0.25)),
    );
    let flaps = sin(b * TAU * 3.0) * seg(away, 0.0, 0.1);
    let k = 1.2 * (1.0 + 0.14 * fade(s.since(lands), 0.16)) * (1.0 - away * away * 0.7 - 0.3 * ei(away));
    if k > 0.03 {
        lips(
            fx,
            Lips {
                at: up((at.0, at.1 - 2.6 * ei(away)), MID + 0.8 + 2.0 * away),
                roll: tilt + 0.34 * looks,
                k,
                open: if gone {
                    0.95 * seg(b, 0.55, 0.65)
                } else {
                    0.4 * bump(seg(b, 0.5, 0.95))
                },
                pucker: 1.0 - eo(seg(b, 0.5, 0.65)),
                flap: 0.7 * flaps,
            },
        );
    }
    let touch = polar(c, way + PI, if gone { 0.0 } else { 0.95 });
    fx.star(up(touch, LOW), 2.3, BLUSH, s.since(lands), s.seed + i as u64);
    if gone || dome {
        return;
    }
    let Some(b_) = blow else { return };
    // it goes pink, and swells, and does not know where to look
    let pink = eo(seg(b, 0.35, 0.8)) * (1.0 - eio(seg(b, 2.6, 3.2)));
    let pressed = 1.0 - seg(b, 0.2, 0.34);
    let stretched = bump(seg(b, 0.28, 0.62));
    let shy = sin((b - 0.8) * PI) * seg(b, 0.8, 1.0) * (1.0 - seg(b, 2.6, 3.0));
    let size = 1.0 + 0.16 * pink * (1.0 + 0.25 * sin(b * TAU));
    let off_ = polar((0.0, 0.0), way, 0.26 * pressed - 0.2 * stretched);
    fx.pose(
        b_.ball,
        Pose {
            off: off_,
            squash: -0.3 * pressed + 0.22 * stretched,
            way,
            size,
            roll: 16.0 * shy * side,
            ..Pose::REST
        },
    );
    if pink > 0.02 {
        let mut t = Tool::new(Place::facing(up((c.0 + off_.0, c.1 + off_.1), MID + 0.05), 0.0));
        t.dot((0.0, 0.0), 1.0 * size, BLUSH).flat().glass(0.5 * pink);
        fx.tool(t);
    }
}

/// Every ball that was kissed keeps the lipstick: all over its face at first, then a small one on its cheek.
fn kissed(fx: &mut Fx, k: &Kept) {
    if k.gone.is_some() {
        return;
    }
    let Some(&(_, age)) = k.had.iter().find(|(level, _)| *level == Some(Level::Lv3)) else {
        return;
    };
    let small = eio(seg(age, 2.4 * k.beat, 3.2 * k.beat));
    let shown = seg(age, 0.12, 0.2);
    // (under a heap of helmets nobody sees it)
    let under = (k.had.iter()).any(|(level, age)| *level == Some(Level::Low) && *age < 3.3 * k.beat);
    if shown <= 0.0 || under {
        return;
    }
    let size = k.size * lerp(0.62, 0.36, small);
    let at = polar(k.at, k.roll + 0.62, 0.56 * k.size * small);
    let squash = |along: f64| 1.0 + k.squash * along;
    let mut t = Tool::new(
        Place::facing(up(at, MID + k.lift + 0.1), k.roll - 0.22)
            .scaled(size * squash(cos(k.way).abs()), size * squash(sin(k.way).abs())),
    );
    for half in kissed_lips() {
        t.slab(&half, LIPS_LO).flat().glass(0.92 * shown);
    }
    fx.tool(t);
}

/// Where a kiss met nobody, it stays on the page.
fn kisses(fx: &mut Fx, s: &Strike) {
    for (i, shot) in s.shots.iter().enumerate() {
        let (c, hits) = end_of(shot);
        let blow = (s.blows.iter()).find(|b| (b.age - shot.age).abs() < 1e-3 && dist(b.at, c) < 0.8);
        let gone = !hits || blow.is_some_and(|b| b.popped);
        let a = seg(shot.age, 0.12, 0.2);
        if !gone || a <= 0.0 || !fx.seen(c, 2.0) {
            continue;
        }
        let tilt = -0.2 + 0.4 * rnd(s.seed, 30 + i as u64);
        let mut pen = fx.paper();
        for half in kissed_lips() {
            let pts: Vec<P> = half.iter().map(|&(x, y)| off(c, tilt, 0.95 * x, -1.25 * y)).collect();
            pen.poly(&pts, LIPS_LO, 0.85 * a);
        }
    }
}

// ---- STADIUM ECHO: they wanted the ball

/// The leather of the ball they want.
const LEATHER: Col = hex(0xa85424);
/// When the fighter throws it, when the enemy has it, when it rolls out of the pile, when they see it, and when they are off
/// after it, in beats.
const THROWN: f64 = -2.0;
const CAUGHT: f64 = -1.1;
const ROLLS_OUT: f64 = 2.0;
const SEEN: f64 = 2.3;
const OFF: f64 = 2.5;
/// Where the helmets of a small heap lie on a ball, and those of the last, big one; and how long after the first each of
/// them comes, in beats.
const HEAP: [(P, f64); 3] = [((0.95, 0.0), 0.0), ((-0.95, 0.05), 0.42), ((0.05, -1.42), 0.62)];
const PILE: [(P, f64); 6] = [
    ((1.78, 0.05), 0.0),
    ((0.0, 0.0), 0.34),
    ((-1.78, 0.1), 0.54),
    ((0.9, -1.4), 0.66),
    ((-0.9, -1.36), 0.82),
    ((0.05, -2.8), 1.06),
];

/// The blows of the wave itself, each ball's first: no dome's answer, no note that joins in, nothing that flew on.
fn rolls(s: &Strike) -> Vec<&Blow> {
    let mut out: Vec<&Blow> = Vec::new();
    for b in s.blows.iter().filter(|b| !b.friendly) {
        if out.iter().all(|o| o.ball != b.ball) {
            out.push(b);
        }
    }
    out
}

/// A football helmet from the side with somebody in it, looking right (`look` 1) or left (-1), tipped forward by `tip`;
/// `eye` is where the eye in it looks (its own right and up, up to 1).
struct Helmet {
    at: P3,
    look: f64,
    tip: f64,
    k: f64,
    eye: P,
}

impl Helmet {
    fn draw(&self, fx: &mut Fx) {
        let k = self.k;
        if k <= 0.03 {
            return;
        }
        let mut t = Tool::new(Place::facing(self.at, self.tip * self.look).scaled(k * self.look, k));
        // the dark inside, and an eye in it
        t.slab(
            &[(0.1, 0.42), (0.86, 0.36), (0.98, 0.0), (0.82, -0.62), (0.1, -0.72)],
            NIGHT,
        );
        t.dot((0.58, 0.02), 0.24 * k, WHITE).flat();
        t.dot((0.58 + 0.12 * self.eye.0, 0.02 + 0.12 * self.eye.1), 0.12 * k, INK)
            .flat();
        // the shell: round behind, a peak over the face, a flap over the ear
        let shell = [
            (0.98, 0.34),
            (0.94, 0.62),
            (0.6, 0.98),
            (0.0, 1.16),
            (-0.62, 1.0),
            (-1.04, 0.52),
            (-1.12, -0.06),
            (-0.92, -0.6),
            (-0.5, -0.92),
            (0.02, -0.98),
            (0.3, -0.8),
            (0.26, -0.34),
            (0.16, 0.1),
            (0.44, 0.34),
            (0.98, 0.34),
        ];
        t.slab(&smooth(&shell, 3), WHITE);
        // the stripe over its crown, and a star on its side: whose team it is
        let crown = [
            (0.72, 0.68),
            (0.36, 0.9),
            (-0.1, 0.96),
            (-0.56, 0.78),
            (-0.86, 0.38),
            (-0.92, -0.08),
        ];
        for _ in 0..2 {
            t.taper(&smooth(&crown, 3), 0.15 * k, 0.15 * k, BLUE).flat().glass(0.99);
        }
        let star: Vec<P> = (0..10)
            .map(|i| {
                polar(
                    (-0.36, -0.14),
                    PI / 2.0 + f64::from(i) * TAU / 10.0,
                    if i % 2 == 0 { 0.42 } else { 0.18 },
                )
            })
            .collect();
        paint(&mut t, &star, BLUE);
        // the face guard: two bars round before the face, one that joins them
        t.taper(
            &smooth(&[(0.2, -0.24), (0.9, -0.2), (1.34, -0.28)], 3),
            0.1 * k,
            0.1 * k,
            GOLD,
        );
        t.taper(
            &smooth(&[(0.2, -0.74), (0.86, -0.8), (1.2, -0.68)], 3),
            0.1 * k,
            0.1 * k,
            GOLD,
        );
        t.taper(
            &smooth(&[(0.92, 0.36), (1.3, 0.16), (1.36, -0.28), (1.2, -0.7)], 3),
            0.1 * k,
            0.1 * k,
            GOLD,
        );
        fx.tool(t);
    }
}

/// The ball they want: brown, pointed at both ends, laced.
fn football(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let line = [
        (-1.2, 0.0),
        (-0.8, 0.42),
        (0.0, 0.66),
        (0.8, 0.42),
        (1.2, 0.0),
        (0.8, -0.42),
        (0.0, -0.66),
        (-0.8, -0.42),
        (-1.2, 0.0),
    ];
    t.slab(&smooth(&line, 3), LEATHER);
    for side in [-1.0, 1.0] {
        t.taper(
            &[(side * 0.72, 0.42), (side * 0.8, 0.0), (side * 0.72, -0.42)],
            0.09 * k,
            0.09 * k,
            WHITE,
        )
        .flat();
    }
    t.rod((-0.36, 0.16), (0.36, 0.16), 0.06 * k, WHITE).flat();
    for i in 0..4 {
        let x = -0.3 + 0.2 * f64::from(i);
        t.rod((x, 0.0), (x, 0.32), 0.05 * k, WHITE).flat();
    }
    fx.tool(t);
}

/// One of the team: where it stands before, whom it goes for and where it lies on it, and when.
struct Player {
    from: P,
    /// The middle of the ball it dives on, and where on the heap it comes to lie.
    on: P,
    lies: P,
    lands: f64,
    /// Whether it is the first on its heap, and whether there is nobody left under it.
    first: bool,
    gone: bool,
    n: usize,
}

/// The whole team, for the balls the wave hits: three for each, eight for the last.
fn team(s: &Strike) -> Vec<Player> {
    let hits: Vec<(P, f64, bool)> = rolls(s).iter().map(|b| (b.at, 0.5 * b.slot as f64, b.popped)).collect();
    let hits = if hits.is_empty() { vec![(s.to, 0.0, true)] } else { hits };
    let last = hits.len() - 1;
    let mut out = Vec::new();
    for (j, &(on, at, gone)) in hits.iter().enumerate() {
        let heap: &[(P, f64)] = if j == last { &PILE } else { &HEAP };
        // (the later it begins, the quicker: they all lie when the ball rolls out)
        let quick = ((ROLLS_OUT - 0.05 - at) / 1.06).clamp(0.2, 1.0);
        for &((x, y), late) in heap {
            out.push(Player {
                from: (0.0, 0.0),
                on,
                lies: (on.0 + x * s.dir(), on.1 + y),
                lands: at + late * quick,
                first: late <= 0.0,
                gone,
                n: out.len(),
            });
        }
    }
    // the line they stand in, shoulder to shoulder behind the last of the enemies: each opposite the one it is after
    let back = (s.foes.iter())
        .map(|f| f.at.0 * s.dir())
        .fold(s.to.0 * s.dir(), f64::max)
        + 3.6;
    let back = (back * s.dir()).clamp(1.0, s.page.0 - 1.0);
    let mut rows: Vec<usize> = (0..out.len()).collect();
    rows.sort_by(|&a, &b| {
        (out[a].lies.1, a)
            .partial_cmp(&(out[b].lies.1, b))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mid = hits.iter().map(|h| h.0.1).sum::<f64>() / hits.len() as f64;
    let n = out.len() as f64;
    let gap = 1.9_f64.min((s.page.1 - 1.6) / n);
    let half = 0.5 * gap * (n - 1.0);
    let mid = mid.clamp(
        (half + 0.8).min(0.5 * s.page.1),
        (s.page.1 - half - 0.8).max(0.5 * s.page.1),
    );
    for (row, &i) in rows.iter().enumerate() {
        let y = mid + gap * (row as f64 - 0.5 * (n - 1.0));
        out[i].from = (back + 0.4 * s.dir() * (row % 2) as f64, y);
    }
    out
}

fn stadium_echo(fx: &mut Fx, s: &Strike) {
    let team = team(s);
    let look = -s.dir();
    let hits = rolls(s);
    let last = team.last().map_or(s.to, |p| p.on);
    let done = team.iter().map(|p| p.lands).fold(0.0, f64::max);
    // the way the ball gets away: down and back over the page, past everybody
    let leaves = (last.0 - 1.4 * s.dir(), last.1 + 1.9);
    let far = (
        last.0 - 9.0 * s.dir(),
        last.1 + if last.1 > 0.6 * s.page.1 { -5.0 } else { 7.0 },
    );
    // the fighter has it, and tosses it up, and up; and throws it to the enemy, which never asked for it
    let has = (s.me.0 + 0.9 * s.dir(), s.me.1 - 1.15);
    let given = (last.0 - 1.25 * s.dir(), last.1 + 0.85);
    let tossed = bump(s.on(-3.5, -3.0)) + bump(s.on(-3.0, -2.5)) + 1.5 * bump(s.on(-2.5, THROWN));
    let ball_at = |b: f64| -> P {
        if b < THROWN {
            return (has.0, has.1 - 1.2 * tossed);
        }
        let there = along(has, given, seg(b, THROWN, CAUGHT));
        let out = along(there, leaves, eo(seg(b, ROLLS_OUT, OFF - 0.1)));
        along(out, far, ei(seg(b, OFF - 0.1, OFF + 0.9)))
    };
    floodlights(fx, s, &team);
    flattened(fx, s, &hits, last);
    if s.b < OFF + 1.0 {
        let p = ball_at(s.b);
        let flies = s.on(THROWN, CAUGHT);
        let bounces = bump(s.on(CAUGHT, CAUGHT + 0.35));
        let (h, roll) = if s.b < THROWN {
            (MID + 0.6 + tossed, TAU * s.on(-3.5, THROWN) * 3.0 * s.dir())
        } else if flies < 1.0 {
            (
                MID + 0.8 + 2.4 * bump(flies),
                angle(has, given) - 0.5 * s.dir() * bump(flies) * (1.0 - 2.0 * flies),
            )
        } else {
            let run = dist(given, p);
            let over = if s.b < OFF { LOW + 0.2 + bounces } else { MID + 0.4 };
            (over, angle(has, given) + 0.5 * bounces - 0.9 * run * s.dir())
        };
        if flies > 0.0 && flies < 1.0 {
            fx.streaks(up(p, MID), angle(has, given), 2.6, 1.0, WHITE, 0.7);
        }
        let p = (p.0, p.1 - 0.5 * bounces);
        football(fx, up(p, h), roll, 0.95 * pop(s.on(-4.0, -3.75)));
    }
    let throws = fade(s.since(THROWN), 0.3);
    fx.pose(
        s.who,
        Pose {
            off: polar(
                (0.0, 0.0),
                angle(has, given),
                0.45 * throws - 0.25 * bump(s.on(-2.4, THROWN)),
            ),
            squash: 0.12 * throws,
            way: angle(has, given),
            ..Pose::REST
        },
    );
    // what is this? it looks at it, it looks at them
    if let Some(f) = s.foes.iter().find(|f| dist(f.at, last) < 0.1).filter(|_| s.b < 0.0) {
        let looks = bump(s.on(CAUGHT, -0.55));
        let shakes = s.on(-0.6, -0.4);
        fx.pose(
            f.ball,
            Pose {
                off: (0.05 * shakes * sin(s.t * 70.0) - 0.1 * looks * s.dir(), 0.0),
                roll: -30.0 * looks * s.dir(),
                ..Pose::REST
            },
        );
    }
    for p in &team {
        let stands = -4.0 + 0.5 * (p.n % 4) as f64;
        let shown = pop(s.on(stands, stands + 0.2));
        // on the grass: they paw it on -2 and -1.5, and then nobody moves
        let paws = bump(s.on(THROWN, -1.75)) + bump(s.on(-1.5, -1.25));
        let goes = p.lands - 0.85 - 0.02 * (p.n % 3) as f64;
        let run = seg(s.b, goes, p.lands);
        let dives = seg(run, 0.62, 1.0);
        let wobble = 0.09
            * sin(s.b * TAU * 1.5 + p.lies.1)
            * seg(s.b, done, done + 0.2)
            * (1.0 - s.on(ROLLS_OUT, ROLLS_OUT + 0.2));
        let hop = fade(s.since(p.lands), 0.2);
        // off again, after the ball, one after the other
        let off_at = OFF + 0.04 * (p.n % 8) as f64;
        let gone = seg(s.b, off_at, off_at + 0.7);
        // the first one strikes the ball at its rim, and sinks onto it as it gives
        let rim = if p.first {
            (p.on.0 + 1.86 * s.dir(), p.on.1)
        } else {
            p.lies
        };
        let lies = along(rim, p.lies, eo(seg(s.b, p.lands + 0.1, p.lands + 0.45)));
        // nobody under it: the heap goes down, and they look at each other
        let sinks = if p.gone {
            eio(seg(s.b, done + 0.1, done + 0.45))
        } else {
            0.0
        };
        let asks = if p.gone {
            s.on(done + 0.45, done + 0.5) * (1.0 - s.on(SEEN - 0.12, SEEN))
        } else {
            0.0
        };
        let lies = (lies.0, lies.1 + 0.75 * sinks);
        let mut at = along(p.from, lies, lerp(run, run * run, 0.6));
        at.1 += -0.5 * (sin(run * PI * 4.0)).abs() * (1.0 - dives) * f64::from(u8::from(run > 0.0)) - 1.3 * bump(dives);
        at.0 += wobble * (p.on.1 + 1.0 - p.lies.1);
        let ball = ball_at(if s.b < 0.0 { s.b } else { s.b.max(ROLLS_OUT) });
        if gone > 0.0 {
            let q = ball_at(s.b);
            let to = (
                q.0 + 1.3 * s.dir() * (1.0 + (p.n % 3) as f64),
                q.1 + 0.9 * rnd2(s.seed, p.n as u64),
            );
            at = along(lies, to, ei(gone));
            at.1 -= 0.6 * (sin(gone * PI * 3.0)).abs();
        }
        // (its head goes down as it runs, more as it dives; on the heap each lies as it fell)
        let fell = 0.26 * rnd2(s.seed, 60 + p.n as u64);
        let tip = if s.b < p.lands {
            0.16 * paws + 0.2 * seg(run, 0.0, 0.2) + 0.45 * bump(0.7 * dives)
        } else if gone > 0.0 {
            0.22
        } else {
            fell - 0.2 * hop
        };
        let sees = eo(s.on(SEEN - 0.12, SEEN));
        let turned = if asks > 0.0 && p.n % 2 == 1 { -look } else { look };
        // (their eyes are on the ball from the moment it is thrown)
        let eye = if sees > 0.0 || (s.b > THROWN && s.b < 0.0) {
            let a = angle(at, ball);
            (cos(a) * look, -sin(a))
        } else if asks > 0.0 {
            (0.9, 0.0)
        } else {
            (0.7, if s.b < 0.0 { 0.0 } else { -0.5 })
        };
        let k = 0.94 * shown * (1.0 + 0.1 * hop) * (1.0 - ei(seg(gone, 0.8, 1.0)));
        if paws > 0.05 && p.n % 2 == 0 {
            let u = 0.3 + 0.6 * (1.0 - paws.min(1.0));
            fx.puff(
                up((p.from.0 + 0.9 * s.dir(), p.from.1 + 0.8), LOW),
                0.5,
                SNOW,
                u,
                5 + p.n as u64,
            );
        }
        if run > 0.05 && run < 1.0 {
            for i in 1..=2 {
                let u = (run - 0.14 * f64::from(i)).max(0.0);
                let q = along(p.from, p.lies, lerp(u, u * u, 0.6));
                fx.puff(
                    up((q.0, q.1 + 0.8), LOW),
                    0.55,
                    SNOW,
                    0.35 * f64::from(i),
                    3 * p.n as u64 + i as u64,
                );
            }
        }
        Helmet {
            at: up(at, MID + 0.5 + 0.04 * p.n as f64 + 1.4 * bump(dives)),
            look: turned,
            tip,
            k,
            eye,
        }
        .draw(fx);
    }
}

/// The lamps of the ground, a bank on every eighth: clunk, clunk, clunk, clunk, and there they stand.
fn floodlights(fx: &mut Fx, s: &Strike, team: &[Player]) {
    let (top, foot) = (team.iter()).fold((99.0_f64, -99.0_f64), |m, p| (m.0.min(p.from.1), m.1.max(p.from.1)));
    let x = team.first().map_or(s.to.0, |p| p.from.0) + 0.3 * s.dir();
    let out = 1.0 - s.on(-0.4, 0.4);
    for i in 0..4 {
        let on = -4.0 + 0.5 * f64::from(i);
        let y = lerp(top, foot, (f64::from(i) + 0.5) / 4.0);
        let lit = eo(s.on(on, on + 0.22)) * out;
        if lit <= 0.0 {
            continue;
        }
        fx.light()
            .oval((x, y), 2.1, 0.2 + 0.16 * (foot - top), 0.0, SNOW, 0.3 * lit);
        fx.pool((x, y), 3.2, SNOW, 0.6 * lit);
    }
}

/// What is left of the ones under the heaps: as flat as a pancake, till they get their breath back.
fn flattened(fx: &mut Fx, s: &Strike, hits: &[&Blow], last: P) {
    for b in hits.iter().filter(|b| b.landed() && !b.popped && !b.shielded) {
        let t0 = 0.5 * b.slot as f64;
        let deep = if dist(b.at, last) < 0.1 { 0.52 } else { 0.46 };
        let sinks = eo(seg(s.b, t0 + 0.1, t0 + 0.7));
        let up_ = seg(s.b, OFF + 0.6, OFF + 0.75);
        let flat = deep * sinks * (1.0 - up_);
        let boing = ring(s.since(OFF + 0.7), 2.5, 0.6);
        fx.pose(
            b.ball,
            Pose {
                off: (0.0, 0.78 * flat / deep),
                squash: if s.b < t0 + 0.1 { -0.2 } else { -flat + 0.24 * boing },
                way: if s.b < t0 + 0.1 { b.way } else { PI / 2.0 },
                ..Pose::REST
            },
        );
    }
}

/// The line they stood on: chalk, and its hash marks.
fn chalk(fx: &mut Fx, s: &Strike) {
    let a = seg(s.age, 0.0, 0.3);
    for b in rolls(s) {
        if a <= 0.0 || !fx.seen(b.at, 5.0) {
            continue;
        }
        let mut pen = fx.paper();
        let x = b.at.0 + 1.9 * s.dir();
        pen.line((x, b.at.1 - 2.6), (x, b.at.1 + 2.6), 0.13, WHITE, 0.6 * a);
        for i in -2..=2 {
            let y = b.at.1 + 1.1 * f64::from(i);
            pen.line((x + 0.35, y), (x + 0.95, y), 0.1, WHITE, 0.6 * a);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_goes_left_leans_like_what_goes_right() {
        assert_eq!(lean(0.0), (1.0, 0.0));
        let (side, tilt) = lean(PI);
        assert!(side < 0.0 && tilt.abs() < 1e-9);
        let (side, tilt) = lean(PI - 0.4);
        assert!(side < 0.0 && (tilt + 0.4).abs() < 1e-9);
    }
}
