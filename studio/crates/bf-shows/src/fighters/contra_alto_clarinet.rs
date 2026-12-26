//! CONTRA-ALTO CLARINET's show ([`Show`]): its four attacks as Bar Fight's page draws them. It is a tube bent like a paperclip,
//! and so that is what it has: a red paperclip, and an office to go with it.
//!
//! - Ordinary, See attached (bank): one red paperclip clips something on to the enemy. Three endings: a striped tie, which a
//!   little black shredder has by its end; a big round target on its back, and four pencils, each nearer the middle; its own
//!   mat, which comes along wherever it hops, and swats it.
//! - LV2, IN A MEETING (freeze): a table, a stapler and a mug in ties, and a chart whose red line climbs, and climbs. Then it
//!   falls off the chart, down the table, and has the enemy by the tie; and there it sits until its turn is over.
//! - LV3, PINK SLIP (giant): a pink sheet of paper floats down like a feather, touches the enemy, and weighs a ton. A box for
//!   its lamp and its plant; and on its mat already sits a small, shiny, new one.
//! - LOW, DESK TOY (chain): the toy with the clicking balls, its frame one giant silver paperclip. All enemies hang in it.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2,
    seg, sin, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, Kept, LOW, MID, P3, Place, Pose, SMOKE, Show, Strike, Tool, WHITE, Wants,
    Wear, Worn, colour, hex, jolt, land, mix, up,
};

use super::parts::{CREAM, CREAM_LO, Eyes, STEEL, STEEL_LO};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(see_attached).hit(CLIPPED),
    lv2: Act::new(in_a_meeting).marks(minutes).hit(HOOKED).keeps(on_the_rim),
    lv3: Act::new(pink_slip).marks(on_file).hit(SOFTLY),
    low: Act::new(desk_toy)
        .marks(rust)
        .hit(Hit::NONE)
        .camera(Wants::Foes(3.4), -4.0, 3.0),
    wears: Some(still_in_there),
};

/// How the ordinary attack hits: each ending has a star of its own, where the thing really strikes, and moves the ball itself.
const CLIPPED: Hit = Hit {
    star: 0.0,
    jolt: 0.0,
    ..Hit::FULL
};
const HOOKED: Hit = Hit {
    star: 0.0,
    jolt: 0.0,
    ..Hit::FULL
};
const SOFTLY: Hit = Hit {
    star: 0.0,
    jolt: 0.0,
    ..Hit::FULL
};

/// The red wire, the tie's two colours, and the black of office machines with its lit side.
const RED: Col = hex(0xf02a3c);
const BLUE: Col = hex(0x1f4fd8);
const BLACK: Col = hex(0x2c2836);
const BLACK_HI: Col = hex(0x5c566e);

// ---- what all of them need

/// Whom it is about: the ball that is struck first, and what becomes of it.
#[derive(Clone, Copy)]
struct Prey {
    /// The middle of the ball, or the place on the bare page where nobody is; and how far out what is clipped on to it sits.
    c: P,
    r: f64,
    ball: Option<usize>,
    glass: Col,
    domed: bool,
    /// The blow that lands on the one, and the beat from which the ball is gone.
    hit: Option<Blow>,
    gone: Option<f64>,
}

impl Prey {
    fn of(s: &Strike) -> Prey {
        let hit = s.blows.iter().find(|b| b.slot == 0).copied();
        let c = hit.map_or(s.shots.first().map_or(s.to, |q| q.at(1.0).0), |b| b.at);
        let ball = hit.map(|b| b.ball);
        Prey {
            c,
            r: if hit.is_some_and(|b| b.shielded) { 1.8 } else { 1.0 },
            ball,
            glass: hit.map_or(CREAM_LO, |b| b.glass),
            domed: hit.is_some_and(|b| b.shielded),
            hit,
            gone: (s.blows.iter())
                .filter(|b| Some(b.ball) == ball && b.popped)
                .map(|b| 0.5 * b.slot as f64)
                .reduce(f64::min),
        }
    }

    /// Whether the ball plays along at the beat `b`: not one under a dome, nor one that is gone.
    fn plays(&self, b: f64) -> bool {
        self.ball.is_some() && (b < 0.0 || !self.domed) && self.gone.is_none_or(|g| b < g)
    }

    /// Beats since there is nobody left to play with, if it has come to that.
    fn alone(&self, b: f64) -> Option<f64> {
        let from = if self.domed || self.ball.is_none() {
            0.0
        } else {
            self.gone?
        };
        (b >= from).then_some(b - from)
    }

    /// The ball as it acts in this frame, the shudder of the blow on top, and its eyes with it.
    fn act(&self, fx: &mut Fx, pose: Pose, eyes: Option<Eyes>) {
        let Some(ball) = self.ball else { return };
        let j = self.hit.map_or(Pose::REST, |b| jolt(&b, 0.8));
        let (squash, way) = if j.squash.abs() > pose.squash.abs() {
            (j.squash, j.way)
        } else {
            (pose.squash, pose.way)
        };
        let pose = Pose {
            off: (pose.off.0 + j.off.0, pose.off.1 + j.off.1),
            roll: pose.roll + j.roll,
            white: pose.white.max(j.white),
            squash,
            way,
            ..pose
        };
        fx.pose(ball, pose);
        if let Some(e) = eyes {
            let at = (self.c.0 + pose.off.0, self.c.1 + pose.off.1);
            e.draw(fx, up(at, MID + 0.3), pose.size, pose.roll.to_radians());
        }
    }

    /// Its eyes, looking to `look`, `open` far.
    fn eyes(&self, look: P, open: f64) -> Eyes {
        Eyes {
            open,
            ..Eyes::to(look, lid(self.glass))
        }
    }
}

/// The lids of a ball of the colour `glass`: its dark one.
fn lid(glass: Col) -> Col {
    mix(glass, INK, 0.42)
}

/// The way from `p` to `q` as eyes have it.
fn looks(p: P, q: P) -> P {
    let a = angle(p, q);
    (cos(a), -sin(a))
}

/// A plate with a thick line of ink round it.
fn plate(t: &mut Tool, pts: &[P], col: Col) {
    let around: Vec<P> = pts.iter().chain(&pts[..1]).copied().collect();
    t.taper(&around, INKED, INKED, INK).flat().slab(pts, col);
}

/// A rod with one.
fn rail(t: &mut Tool, pts: &[P], r: f64, col: Col) {
    t.taper(pts, r + INKED, r + INKED, INK).flat().taper(pts, r, r, col);
}

/// How thick a line of ink is drawn round what matters.
const INKED: f64 = 0.07;

// ---- the paperclip

/// Its three bends, the outer one first: how far each is round. And its four straight pieces.
const BENDS: [f64; 3] = [0.66, 0.44, 0.22];
const STRAIGHT: [f64; 4] = [1.6, 2.03, 1.9, 1.35];

/// The wire of a paperclip `bent` far: 0 is a straight wire, 1 has its first bend, 3 is a paperclip. It lies along x, its big
/// bend ahead, round its own middle, 3.4 long.
fn wire(bent: f64) -> Vec<P> {
    const N: i32 = 9;
    let (mut p, mut a) = ((0.0, 0.0), 0.0);
    let mut pts = vec![p];
    for (i, long) in STRAIGHT.into_iter().enumerate() {
        p = polar(p, a, long);
        pts.push(p);
        if let Some(&r) = BENDS.get(i) {
            let far = seg(bent, i as f64, i as f64 + 1.0);
            for _ in 0..N {
                let half = 0.5 * PI * far / f64::from(N);
                a += half;
                p = polar(p, a, PI * r / f64::from(N));
                a += half;
                pts.push(p);
            }
        }
    }
    let (lo, hi) = pts.iter().fold(((99.0, 99.0), (-99.0, -99.0)), |(lo, hi): (P, P), q| {
        ((lo.0.min(q.0), lo.1.min(q.1)), (hi.0.max(q.0), hi.1.max(q.1)))
    });
    let mid = along(lo, hi, 0.5);
    pts.iter().map(|q| (q.0 - mid.0, q.1 - mid.1)).collect()
}

/// The red paperclip at `at`, its big bend towards `way`, `k` of its size and `bent` far ([`wire`]).
fn clip(fx: &mut Fx, at: P3, way: f64, k: f64, bent: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way));
    let pts: Vec<P> = wire(bent).into_iter().map(|p| (p.0 * k, p.1 * k)).collect();
    let r = 0.14 * k.max(0.55);
    // (a small one has a thinner line round it, or its loops run together)
    let ink = INKED * seg(k, 0.4, 0.6);
    t.taper(&pts, r + ink, r + ink, INK).flat().taper(&pts, r, r, RED);
    // the light on it: along the outer wire, and a glint on its big bend
    let shine: Vec<P> = pts[11..].iter().take(2).map(|&(x, y)| (x, y - 0.25 * r)).collect();
    t.taper(
        &[along(shine[0], shine[1], 0.2), along(shine[0], shine[1], 0.7)],
        0.3 * r,
        0.3 * r,
        WHITE,
    )
    .flat()
    .dot(pts[4], 0.42 * r, WHITE)
    .flat();
    fx.tool(t);
}

/// The way the paperclip takes to `to`, between the beats `from` and `till`: along its shot's own way, which goes by the
/// page's edge, and at the end right to where it belongs. Where it is, and which way it looks.
fn flown(s: &Strike, to: P, from: f64, till: f64) -> (P, f64) {
    let u = s.on(from, till);
    let v = 0.5 * u + 0.5 * eio(u);
    let (at, way) = s.shots.first().map_or((along(s.me, to, v), s.way), |q| q.at(v));
    let k = eio(seg(v, 0.7, 1.0));
    let near = along(at, to, k);
    (
        near,
        if k < 1.0 {
            turn(way, angle(at, to), 0.6 * k)
        } else {
            way
        },
    )
}

/// The shooter's part, the same three times: it bends a straight wire, and bends it, and off it goes.
fn bends_it(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let b = s.b;
    let crank = fade(s.since(-3.9), 0.25).max(fade(s.since(-3.4), 0.25));
    let kick = fade(s.since(LEAVES), 0.3);
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), s.way, -0.28 * kick),
            squash: -0.17 * crank - 0.12 * kick,
            way: PI / 2.0,
            roll: s.dir() * (12.0 * crank - 14.0 * kick),
            ..Pose::REST
        },
    );
    if b < LEAVES {
        let bent = 1.4 * pop(s.on(-4.0, -3.7)) + 1.6 * pop(s.on(-3.5, -3.2));
        let k = lerp(0.42, 0.95, eio(s.on(-3.9, -3.2)));
        let at = (s.me.0 + 0.2 * s.dir(), s.me.1 - 1.9 - 0.3 * crank);
        clip(
            fx,
            up(at, MID + 1.5),
            turn(-0.25 * s.dir(), s.way, s.on(-3.4, LEAVES)),
            k,
            bent,
        );
    }
}

/// When the paperclip leaves, and when it is clipped on.
const LEAVES: f64 = -3.0;
const ON: f64 = -1.0;

/// It clips something on to you.
fn see_attached(fx: &mut Fx, s: &Strike) {
    let p = Prey::of(s);
    bends_it(fx, s);
    match s.nth % 3 {
        0 => the_tie(fx, s, &p),
        1 => the_target(fx, s, &p),
        _ => your_own_mat(fx, s, &p),
    }
}

/// A star where something really strikes, in the colour of whose blow it is.
fn struck(fx: &mut Fx, s: &Strike, p: &Prey, at: P, r: f64) {
    if let Some(b) = p.hit.filter(|b| b.landed()) {
        let k = if b.popped { 1.25 } else { 1.0 };
        fx.star(up(at, LOW), r * k, colour(s, &b, None), b.now, s.seed);
    }
}

// ---- the tie

/// A tie along `line` (page points, from under its knot to its tip), in stripes of two colours, `k` wide. With a `fringe` its
/// end is cut into strips so long, as a shredder leaves it.
fn tie(fx: &mut Fx, h: f64, line: &[P], k: f64, cols: [Col; 2], fringe: f64) {
    let long: f64 = line.windows(2).map(|w| dist(w[0], w[1])).sum();
    if long < 0.05 {
        return;
    }
    let tip = if fringe > 0.0 { 0.0 } else { 0.55 * k };
    let body = (long - tip - fringe).max(0.02);
    let half = |v: f64| {
        if v <= body {
            k * lerp(0.33, 0.6, seg(v, 0.0, 2.2 * k))
        } else if fringe > 0.0 {
            k * 0.6
        } else {
            k * 0.6 * (1.0 - (v - body) / tip.max(1e-6))
        }
    };
    let at = |v: f64, side: f64| {
        let v = v.clamp(0.0, long);
        let (p, a) = along_path(line, v / long);
        off(p, a, 0.0, side * half(v))
    };
    let mut t = Tool::new(Place::page(h));
    const N: i32 = 12;
    let edge = |side: f64, last: f64| (0..=N).map(move |i| (last * f64::from(i) / f64::from(N), side));
    let last = if fringe > 0.0 { body } else { long };
    let around: Vec<P> = (edge(1.0, last).chain(edge(-1.0, last).collect::<Vec<_>>().into_iter().rev()))
        .map(|(v, side)| at(v, side))
        .collect();
    if fringe > 0.0 {
        // five strips, each with its own mind
        for i in 0..5 {
            let side = (f64::from(i) - 2.0) / 2.5;
            let (p, a) = along_path(line, body / long);
            let from = off(p, a, -0.05, side * half(body));
            let a = a - 0.24 * side + 0.1 * rnd2(77, i as u64);
            let to = polar(from, a, fringe * (0.8 + 0.3 * rnd(78, i as u64)));
            rail(&mut t, &[from, to], 0.085 * k, cols[(i % 2) as usize]);
        }
    }
    plate(&mut t, &around, cols[1]);
    let step = 0.42 * k;
    for i in 0..((long / step) as i32 + 1) {
        let v = f64::from(2 * i) * step - 0.2 * k;
        if v >= last {
            break;
        }
        let end = |v: f64| v.min(last);
        let stripe = [
            at(end(v), -1.0),
            at(end(v + 0.5 * step), 0.0),
            at(end(v + step), 1.0),
            at(end(v + 2.0 * step), 1.0),
            at(end(v + 1.5 * step), 0.0),
            at(end(v + step), -1.0),
        ];
        t.slab(&stripe, cols[0]).flat();
    }
    fx.tool(t);
}

/// The knot of a tie, at `at`, `k` wide.
fn knot(fx: &mut Fx, at: P3, roll: f64, k: f64, col: Col) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    plate(
        &mut t,
        &[(-0.42, 0.26), (0.42, 0.26), (0.28, -0.24), (-0.28, -0.24)],
        col,
    );
    fx.tool(t);
}

/// A shredder on two little wheels, the middle of its lid's front edge at `at`: `buzz` is how hard it works (it trembles and
/// its lamp burns), `long` how long the strips are that hang out of it.
fn shredder(fx: &mut Fx, s: &Strike, at: P, buzz: f64, long: f64, flat: f64, roll: f64) {
    let shake = 0.06 * buzz * sin(90.0 * s.t);
    let at = (at.0 + shake, at.1);
    let place = Place::facing(up(at, LOW + 0.6), roll).scaled(1.0 + 0.3 * flat, 1.0 - flat);
    let mut t = Tool::new(place);
    for x in [-1.0, 1.0] {
        t.dot((1.15 * x, -2.3), 0.36, INK)
            .flat()
            .dot((1.15 * x, -2.3), 0.27, STEEL_LO);
    }
    plate(&mut t, &[(-1.7, 0.0), (1.7, 0.0), (1.5, -2.2), (-1.5, -2.2)], BLACK);
    // the lid, and in it the slot, with its teeth
    plate(
        &mut t,
        &[(-1.4, 0.62), (1.4, 0.62), (1.75, 0.0), (-1.75, 0.0)],
        BLACK_HI,
    );
    t.bar(-1.2, 0.12, 1.2, 0.42, CREAM)
        .flat()
        .bar(-1.08, 0.18, 1.08, 0.36, INK)
        .flat();
    // the strips come out below
    t.bar(-1.15, -1.0, 1.15, -0.72, CREAM)
        .flat()
        .bar(-1.06, -0.95, 1.06, -0.78, INK)
        .flat();
    if long > 0.05 {
        for i in 0..5 {
            let x = 0.42 * (f64::from(i) - 2.0);
            let n = i as u64;
            let l = long * (0.8 + 0.35 * rnd(31, n));
            let wag =
                0.12 * sin(14.0 * s.t + 2.0 * f64::from(i)) * (0.3 + buzz) + 0.12 * (f64::from(i) - 2.0) * l * 0.4;
            let pts = [(x, -0.86), (x + 0.3 * wag, -0.86 - 0.5 * l), (x + wag, -0.86 - l)];
            rail(&mut t, &pts, 0.13, if i % 2 == 0 { BLUE } else { WHITE });
        }
    }
    let lamp = mix(hex(0x7a1420), hex(0xff4a4a), 0.3 + 0.7 * buzz);
    t.dot((1.2, -0.4), 0.22, INK).flat().dot((1.2, -0.4), 0.16, lamp).flat();
    fx.tool(t);
    // the front edge of its lid, over what goes into it
    let mut t = Tool::new(Place {
        at: up(at, MID + 0.75),
        ..place
    });
    t.slab(&[(-1.71, 0.12), (1.71, 0.12), (1.75, -0.06), (-1.75, -0.06)], BLACK_HI);
    fx.tool(t);
}

/// Where the shredder's slot is, below the ball's middle, and where the tie is clipped on: under the chin.
const SLOT: f64 = 2.05;
const NECK: f64 = 0.8;

/// The first time: rather smart, until it goes by the shredder.
fn the_tie(fx: &mut Fx, s: &Strike, p: &Prey) {
    let (b, d) = (s.b, s.dir());
    let neck = (p.c.0, p.c.1 + p.r - 1.0 + NECK);
    let cols = [BLUE, WHITE];
    if b < ON {
        // it comes with the tie behind it, like a kite with its tail
        if b >= LEAVES {
            let (at, way) = flown(s, neck, LEAVES, ON);
            let tail: Vec<P> = (0..=8)
                .map(|i| f64::from(i) / 8.0)
                .map(|u| off(at, way, -1.2 - 2.9 * u, 0.35 * u * sin(15.0 * s.b - 5.0 * u)))
                .collect();
            tie(fx, MID + 1.8, &tail, 1.0, cols, 0.0);
            clip(fx, up(at, MID + 2.0), way, 0.95, 3.0);
        }
        return;
    }
    fx.no_ring();
    let alone = p.alone(b);
    // how far the ball is off its place: down on the lid; up, and down again; up, a little less far; and free
    let (pull, pulls) = tugged(b);
    let ping = s.on(FREE, FREE + 0.5);
    let heels = bump(ping);
    let strain = if b > 0.5 && b < FREE { 1.0 } else { 0.0 };
    let shake = 0.05 * strain * sin(80.0 * s.t);
    let body = Pose {
        off: (shake + 0.5 * d * heels, pull - 1.5 * heels),
        lift: 2.0 * heels,
        size: 1.0 + 0.15 * heels,
        roll: -360.0 * d * eio(ping) + if b < 0.0 { -5.0 * d * s.on(ON, ON + 0.3) } else { 0.0 },
        squash: if b < FREE {
            lerp(-0.16, 0.12, pulls) * s.on(-0.06, 0.0)
        } else {
            -0.15 * fade(s.since(FREE + 0.5), 0.3)
        },
        way: PI / 2.0,
        ..Pose::REST
    };
    if p.plays(b) {
        let e = if b < -0.12 {
            // rather smart
            p.eyes((0.0, -1.0), 0.72)
        } else if b < 0.5 {
            Eyes {
                wide: 1.25,
                ..p.eyes((0.0, -1.0), 1.0)
            }
        } else if b < FREE {
            p.eyes((0.0, -0.7), 0.12 + 0.88 * f64::from(pulls < 0.3))
        } else if b < FREE + 0.5 {
            Eyes {
                wide: 1.25,
                ..p.eyes((0.0, 0.0), 1.0)
            }
        } else {
            p.eyes((0.0, -1.0), 0.72)
        };
        p.act(fx, body, Some(e));
    }
    // the shredder: it rolls by, has the end of it, and keeps what it has
    let slot = (p.c.0, p.c.1 + p.r - 1.0 + SLOT);
    let chews = alone.map_or(0.0, |v| {
        bump(seg(v, 0.55, 0.8)) + bump(seg(v, 0.85, 1.1)) + bump(seg(v, 1.1, 1.35))
    });
    let burp = alone.map_or(0.0, |v| fade((v - 1.5) * s.beat, 0.35));
    let off_ = ei(s.on(
        if alone.is_some() { 2.4 } else { FREE + 0.05 },
        if alone.is_some() { 3.3 } else { 3.75 },
    ));
    let comes = 1.0 - eo(s.on(-0.95, -0.06));
    let x = slot.0 + 7.0 * d * comes - 9.0 * d * off_;
    struck(fx, s, p, (slot.0, slot.1 - 0.7), 1.7);
    if b > -0.95 && off_ < 1.0 {
        let buzz = if b < 0.0 || off_ > 0.0 {
            0.0
        } else if alone.is_some() {
            chews.max(0.25 * f64::from(b < 1.5))
        } else {
            0.35 + 0.65 * (1.0 - pulls)
        };
        let long = alone.map_or(1.5 * eaten(b), |v| 1.5 * eo(seg(v, 0.0, 1.35)));
        shredder(
            fx,
            s,
            (x, slot.1),
            buzz,
            long,
            0.1 * chews - 0.22 * burp + 0.1 * bump(s.on(0.0, 0.3)),
            -0.12 * d * off_.min(0.3),
        );
        if comes > 0.02 {
            fx.streaks(
                up((x + 1.9 * d, slot.1 + 1.0), LOW),
                if d > 0.0 { PI } else { 0.0 },
                2.4,
                1.2,
                WHITE,
                0.8 * comes,
            );
        }
    }
    if let Some(v) = alone {
        // the last of the tie goes in, the paperclip hops off its end; and then it all comes up again
        let goes = eio(seg(v, 0.5, 1.35));
        let top = (slot.0, slot.1 - 0.05 - 1.15 * (1.0 - goes));
        if goes < 1.0 {
            let sway = 0.25 * sin(6.0 * b);
            tie(
                fx,
                MID + 0.5,
                &[(top.0 + sway, top.1), (slot.0, slot.1)],
                1.0,
                cols,
                0.0,
            );
        }
        let hop = seg(v, 1.2, 1.9);
        if hop < 1.0 {
            let at = along((top.0, top.1 + 0.1), (slot.0 + 2.6 * d, slot.1 + 1.6), hop);
            clip(
                fx,
                up((at.0, at.1 - 2.2 * bump(hop)), MID + 1.0 + bump(hop)),
                PI / 2.0 + 7.0 * d * hop,
                0.62,
                3.0,
            );
        }
        let age = (v - 1.5) * s.beat;
        let mouth = up((slot.0, slot.1 - 0.3), MID + 1.5);
        if age > 0.0 {
            fx.puff(
                up((slot.0, slot.1 - 1.0), MID + 1.5),
                1.1,
                SMOKE,
                seg(age, 0.0, 0.5),
                s.seed + 1,
            );
        }
        for (i, col) in cols.into_iter().enumerate() {
            fx.scraps(mouth, age, 1.25, 16, 8.0, col, s.seed + 5 + i as u64);
        }
        return;
    }
    // the tie: hanging down; into the slot; and what is left of it
    let me = (p.c.0 + body.off.0, p.c.1 + body.off.1 + NECK);
    let a = body.roll.to_radians();
    // (the paperclip askew beside the knot, so that it is no nose and no mouth)
    let clipped = |fx: &mut Fx, at: P, a: f64| {
        let at = off(at, a, -0.45 * d, 0.5);
        clip(fx, up(at, MID + 0.8), a - 0.5 * PI + 0.42 * d, 0.48, 3.0);
    };
    let at = off((p.c.0 + body.off.0, p.c.1 + body.off.1), a + PI / 2.0, NECK, 0.0);
    if b < FREE {
        let takes = s.on(-0.1, 0.0);
        let sway = 0.22 * ring(s.since(ON), 2.2, 0.8) * (1.0 - takes);
        let tip = (me.0 + sway + 0.35 * d * bump(s.on(-0.5, 0.0)), me.1 + 2.7);
        let end = along(tip, (slot.0, slot.1 + 0.05), takes);
        let line = [me, ((me.0 + end.0) / 2.0 + 0.4 * sway, (me.1 + end.1) / 2.0), end];
        tie(fx, MID + 0.5, &line, 1.0, cols, 0.0);
        knot(fx, up(me, MID + 0.6), 0.0, 1.0, BLUE);
        clipped(fx, me, 0.12 * ring(s.since(ON), 3.0, 0.5));
    } else {
        let flaps = 0.5 * ring(s.since(FREE + 0.45), 2.6, 0.7);
        let end = polar(at, a + PI / 2.0 + flaps, 1.45);
        tie(fx, MID + 0.5, &[at, end], 1.0, cols, 0.5);
        knot(fx, up(at, MID + 0.6), a, 1.0, BLUE);
        clipped(fx, at, a);
    }
    fx.dust(p.c, 1.8, s.on(FREE + 0.5, FREE + 1.1), s.seed + 3);
}

/// When the tie gives.
const FREE: f64 = 2.8;

/// How far the tie pulls the ball down at the beat `b` (below 0: how far the ball pulls it up), and how hard it pulls, 0 to 1.
fn tugged(b: f64) -> (f64, f64) {
    let down = [0.36, 0.36, 0.32];
    let up_ = [-0.95, -0.6, -0.3];
    let at = |i: usize| {
        let from = [0.45, 1.3, 2.05][i];
        (eio(seg(b, from, from + 0.4)), ei(seg(b, from + 0.5, from + 0.68)))
    };
    let mut y = down[0] * ei(seg(b, -0.12, 0.0));
    let mut hard = 0.0;
    for i in 0..3 {
        let (u, v) = at(i);
        let v = if i == 2 { 0.0 } else { v };
        y = lerp(y, up_[i], u);
        hard = lerp(hard, 1.0, u);
        if i < 2 {
            y = lerp(y, down[i + 1], v);
            hard = lerp(hard, 0.0, v);
        }
    }
    let free = eio(seg(b, FREE, FREE + 0.4));
    (y * (1.0 - free), hard * (1.0 - free))
}

/// How much of the tie the shredder has had by the beat `b`, 0 to 1: a bite each time it wins.
fn eaten(b: f64) -> f64 {
    0.4 * eo(seg(b, -0.1, 0.0)) + 0.3 * eo(seg(b, 1.0, 1.25)) + 0.3 * eo(seg(b, 1.85, 2.1))
}

// ---- the target

/// A big round target, at `place`.
fn target(fx: &mut Fx, place: Place) {
    let mut t = Tool::new(place);
    t.oval((0.0, 0.0), BOARD + 0.09, BOARD + 0.09, INK).flat();
    for (r, col) in [(1.0, WHITE), (0.78, BULL), (0.55, WHITE), (0.31, BULL)] {
        let r = r * BOARD;
        t.oval((0.0, 0.0), r + 0.03, r + 0.03, INK)
            .flat()
            .oval((0.0, 0.0), r, r, col)
            .flat();
    }
    t.oval((-1.35, 1.4), 0.28, 0.16, WHITE).flat();
    fx.tool(t);
}

/// How big it is, and its red.
const BOARD: f64 = 2.25;
const BULL: Col = hex(0xe03040);

/// A yellow pencil, its point at `tip`, looking `way`.
fn pencil(fx: &mut Fx, tip: P3, way: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(tip, way).scaled(k, k));
    let all = [(0.0, 0.0), (-0.6, 0.24), (-2.8, 0.24), (-2.8, -0.24), (-0.6, -0.24)];
    let around: Vec<P> = all.iter().chain(&all[..1]).copied().collect();
    t.taper(&around, 0.08 * k, 0.08 * k, INK)
        .flat()
        .slab(&[(0.0, 0.0), (-0.6, 0.24), (-0.6, -0.24)], hex(0xffe2b0))
        .slab(&[(0.0, 0.0), (-0.22, 0.09), (-0.22, -0.09)], INK)
        .flat()
        .bar(-2.2, -0.24, -0.6, 0.24, hex(0xffd21e))
        .bar(-2.2, 0.02, -0.6, 0.12, hex(0xfff2a0))
        .flat()
        .bar(-2.4, -0.24, -2.2, 0.24, STEEL)
        .bar(-2.8, -0.24, -2.4, 0.24, hex(0xff7fa6));
    fx.tool(t);
}

/// The four pencils: when each lands, and how far from the middle.
const PENCILS: [(f64, f64); 4] = [(0.0, 1.95), (1.0, 1.52), (2.0, 1.1), (3.0, 0.0)];

/// The second time: it does not know what it has on its back.
fn the_target(fx: &mut Fx, s: &Strike, p: &Prey) {
    fx.no_ring();
    let (b, d) = (s.b, s.dir());
    let alone = p.alone(b);
    if b < ON {
        if b >= LEAVES {
            // it comes as a plate does, spinning flat, and swings round behind it
            let (at, _) = flown(s, p.c, LEAVES, ON);
            let u = s.on(LEAVES, ON);
            let tilt = lerp(0.45, 1.0, ei(u)) + 0.12 * sin(16.0 * b) * (1.0 - u);
            let h = lerp(MID + 2.0, LOW, ei(u));
            target(
                fx,
                Place::facing(up(at, h), 0.3 * sin(9.0 * b) * (1.0 - u)).scaled(1.0, tilt),
            );
            clip(fx, up((at.0, at.1 - BOARD * tilt + 0.3), h + 0.1), -PI / 2.0, 0.8, 3.0);
        }
        return;
    }
    // it hangs on its back; when the ball is gone it hangs there still
    let falls = if p.domed || p.ball.is_none() {
        ei(s.on(0.6, 1.3))
    } else {
        0.0
    };
    let lands = |i: usize| match alone {
        // (the last one comes at once when there is nobody left to look round)
        Some(v) if i > 0 => (i == 3).then_some(b - v + 1.5),
        _ => Some(PENCILS[i].0),
    };
    let mut shiver = 0.3 * ring(s.since(ON), 3.0, 0.5);
    for i in 0..4 {
        if let Some(at) = lands(i) {
            shiver += 0.16 * ring(s.since(at), 5.0, 0.4);
        }
    }
    let roll = 0.1 * d + shiver * d;
    let c = (p.c.0, p.c.1 + 6.0 * falls);
    if falls < 1.0 {
        target(
            fx,
            Place::facing(up(c, LOW + 0.2), roll).scaled(1.0 - 0.7 * falls, 1.0 - 0.7 * falls),
        );
        let hook = polar(c, roll - PI / 2.0, BOARD - 0.15);
        clip(fx, up(hook, LOW + 0.3), roll - PI / 2.0, 0.8 * (1.0 - falls), 3.0);
    }
    // the ball: proud; a tap on the back, another; it looks round; and there comes the last one
    if p.plays(b) {
        let taps = [1.0, 2.0].map(|at| fade(s.since(at), 0.22)).iter().sum::<f64>();
        let sees = eio(s.on(2.3, 2.55));
        let hit = fade(s.since(3.0), 0.4);
        let after = s.on(3.0, 3.05);
        let look = along((0.95 * d, 0.5), (-0.9 * d, -0.8), sees);
        let look = along(look, (0.0, 1.0), after);
        let e = Eyes {
            wide: 1.0 + 0.2 * sees + 0.15 * after,
            ..p.eyes(
                look,
                lerp(0.62, 1.0, sees.max(bump(s.on(0.0, 0.5)))) + 0.38 * taps.min(1.0) * (1.0 - sees),
            )
        };
        p.act(
            fx,
            Pose {
                off: (0.08 * d * taps, 0.05 * taps),
                size: 1.0 + 0.05 * s.on(-0.9, -0.6) * (1.0 - s.on(0.0, 0.1)),
                roll: d * (8.0 * eio(s.on(-0.9, -0.5)) - 8.0 * sees + 9.0 * taps + 20.0 * ring(s.since(3.0), 4.0, 0.5)),
                squash: -0.14 * hit,
                way: PI / 4.0,
                white: 0.7 * fade(s.since(3.0), 0.12),
                ..Pose::REST
            },
            Some(e),
        );
    }
    // the pencils, in a neat line
    let way = if d > 0.0 { 0.25 * PI } else { 0.75 * PI };
    for (i, &(_, r)) in PENCILS.iter().enumerate() {
        let Some(at) = lands(i) else { continue };
        let row = polar(c, way + d * PI / 2.0 + roll - 0.1 * d, r);
        // (the last one in the middle of its forehead)
        let tip = if i == 3 {
            (c.0 - 0.02 * d, c.1 - 0.4 * f64::from(alone.is_none()))
        } else {
            row
        };
        let u = s.on(at - 0.4, at);
        if u <= 0.0 || falls >= 1.0 {
            continue;
        }
        let wag = 0.3 * ring(s.since(at), 9.0, 0.35);
        let tip = polar(tip, way, -10.0 * (1.0 - u));
        let h = if i == 3 { MID + 1.5 } else { MID + 1.0 + 0.1 * i as f64 };
        pencil(fx, up(tip, h), way + wag, 1.0 - falls);
        if u < 1.0 {
            fx.streaks(up(polar(tip, way, -2.6), h), way, 3.4, 0.7, WHITE, 0.9);
        } else {
            let age = s.since(at);
            fx.embers(
                up(tip, h + 0.5),
                Some(way + PI),
                age,
                0.3,
                6,
                5.0,
                WHITE,
                s.seed + i as u64,
            );
            if i == 3 {
                fx.star(up(c, LOW + 0.4), 2.1, s.col, age, s.seed + 9);
            }
        }
    }
    struck(fx, s, p, polar(p.c, way + d * PI / 2.0, 1.95), 1.2);
}

// ---- your own mat

/// A ball's mat, as a card that can stand up and bend: it lies along `way` from its edge at `at`, in three stretches, each
/// `lean` steep (0 flat ahead, a quarter turn upright, half a turn back over itself). Its foot is on the side `foot` (1 or -1).
struct Mat {
    at: P,
    way: f64,
    foot: f64,
    lean: [f64; 3],
    h: f64,
    col: Col,
}

/// Half a mat's side.
const HALF: f64 = 1.38;

impl Mat {
    /// Its cross-lines from its first edge to its last: how far on, how high.
    fn line(&self) -> [P; 4] {
        let mut out = [(0.0, 0.0); 4];
        for i in 0..3 {
            let l = 2.0 * HALF / 3.0;
            out[i + 1] = (out[i].0 + l * cos(self.lean[i]), out[i].1 + l * sin(self.lean[i]));
        }
        out
    }

    /// The point `u` of the way from its first edge to its last, `side` (-1 to 1) across it.
    fn point(&self, u: f64, side: f64) -> P {
        let line = self.line();
        let i = ((3.0 * u) as usize).min(2);
        let p = along(line[i], line[i + 1], 3.0 * u - i as f64);
        off(self.at, self.way, p.0, self.foot * side * HALF * (1.0 + 0.09 * p.1))
    }

    fn draw(&self, fx: &mut Fx) {
        let mut t = Tool::new(Place::page(self.h));
        // the stretches that lie lowest first
        let line = self.line();
        let mut order = [0, 1, 2];
        order.sort_by(|&i, &j| (line[i].1 + line[i + 1].1).total_cmp(&(line[j].1 + line[j + 1].1)));
        let q = |u: f64, side: f64| self.point(u, side);
        // one stretch of it, `m` in from its edges, its outer corners cut off
        let part = |i: usize, m: f64| {
            let (u0, u1) = (i as f64 / 3.0, (i as f64 + 1.0) / 3.0);
            let (k, e, cut) = (1.0 - m, 0.5 * m, 0.16 * (1.0 - 1.5 * m));
            let mut pts = Vec::new();
            if i == 0 {
                pts.extend([q(e, cut - k), q(e + 0.5 * cut, -k)]);
            } else {
                pts.push(q(u0, -k));
            }
            if i == 2 {
                pts.extend([
                    q(1.0 - e - 0.5 * cut, -k),
                    q(1.0 - e, cut - k),
                    q(1.0 - e, k - cut),
                    q(1.0 - e - 0.5 * cut, k),
                ]);
            } else {
                pts.extend([q(u1, -k), q(u1, k)]);
            }
            if i == 0 {
                pts.extend([q(e + 0.5 * cut, k), q(e, k - cut)]);
            } else {
                pts.push(q(u0, k));
            }
            pts
        };
        // the gauge on its foot
        let foot = |u0: f64, u1: f64, a: f64, b: f64| [q(u0, a), q(u1, a), q(u1, b), q(u0, b)];
        for i in order {
            let (u0, u1) = ((i as f64 / 3.0).max(0.03), ((i as f64 + 1.0) / 3.0).min(0.97));
            plate(&mut t, &foot(u0, u1, 1.0, 1.24), INK);
        }
        for i in order {
            plate(&mut t, &part(i, 0.0), self.col);
        }
        for i in order {
            let (u0, u1) = ((i as f64 / 3.0).max(0.05), ((i as f64 + 1.0) / 3.0).min(0.7));
            if u1 > u0 {
                t.slab(&foot(u0, u1, 1.06, 1.22), self.col).flat();
            }
            let steep = sin(self.lean[i]);
            let back = cos(self.lean[i]) < 0.0;
            let card = mix(CREAM, hex(0xb09a70), if back { 0.75 } else { 0.8 * steep.abs() });
            t.slab(&part(i, if back { 0.0 } else { 0.17 }), card).flat();
        }
        fx.tool(t);
    }
}

/// When it lies there again as if nothing had been.
const DOWN: f64 = 3.95;

/// The third time: it is clipped to its own mat, and that comes along.
fn your_own_mat(fx: &mut Fx, s: &Strike, p: &Prey) {
    let (b, d) = (s.b, s.dir());
    let from = if d > 0.0 { PI } else { 0.0 };
    let edge = polar(p.c, from, 1.05);
    if b < ON {
        if b >= LEAVES {
            let corner = (p.c.0 - 0.64 * HALF * d, p.c.1 + 0.8 * HALF);
            let (at, way) = flown(s, corner, LEAVES, ON);
            clip(fx, up(at, MID + 2.0), way, lerp(1.0, 0.6, s.on(-1.3, ON)), 3.0);
        }
        return;
    }
    let alone = p.alone(b);
    // (one that goes to another place takes its mat with it: that lies down at once)
    let taken = p.hit.is_some_and(|q| q.knocked);
    let mine = p.ball.is_some() && !p.domed && !(taken && alone.is_some());
    // where the ball is: a hop, and another, and then round and round, faster and faster, and it sits down
    let hop = if p.gone == Some(0.0) { 0.45 } else { 1.5 };
    let turns = 0.5 * TAU * eio(s.on(0.5, 0.95)) + 2.5 * TAU * ei(s.on(1.35, 2.95)).sqrt() * s.on(1.35, 2.95).sqrt();
    let sits = eio(s.on(2.75, 3.05));
    let go = eo(s.on(-0.5, -0.12));
    let a = turns * d + if d > 0.0 { 0.0 } else { PI };
    let r = hop * go * (1.0 - sits);
    let at = polar(p.c, a, r);
    let jumps = bump(s.on(-0.5, -0.12)) + bump(s.on(0.5, 0.95));
    // the mat is behind it, and swats
    let swat = |at: f64| ei(s.on(at - 0.22, at)) * (1.0 - eo(s.on(at + 0.12, at + 0.42)));
    let slap = swat(0.0).max(swat(1.0));
    let whirls = s.on(1.35, 1.7) * (1.0 - s.on(2.75, 2.95));
    if let Some(v) = alone.filter(|_| mine) {
        // nobody there: it whirls round to swat, and swats itself
        if v < 2.6 {
            fx.no_mat(p.ball.unwrap_or(0));
            let rears = eo(seg(v, 0.35, 0.8)) * (1.0 - ei(seg(v, 1.38, 1.5)));
            let hits = ei(seg(v, 1.38, 1.5)) * (1.0 - eio(seg(v, 2.0, 2.4)));
            let spin = TAU * d * eio(seg(v, 0.5, 1.35));
            let lean = [
                1.1 * rears + 0.1 * hits,
                0.5 * rears + 1.5 * hits,
                -0.7 * rears + 3.0 * hits,
            ];
            let way = a + PI + spin;
            Mat {
                at: polar(p.c, way, -HALF + 0.4 * rears),
                way,
                foot: d,
                lean,
                h: MID + 0.2,
                col: p.glass,
            }
            .draw(fx);
            let age = (v - 1.5) * s.beat;
            fx.star(up(p.c, MID + 1.0), 1.3, s.col, age, s.seed + 4);
            fx.dust(p.c, 2.0, seg(age, 0.0, 0.6), s.seed + 6);
        }
        struck(fx, s, p, p.c, 1.4);
        return;
    }
    if mine && b < DOWN {
        fx.no_mat(p.ball.unwrap_or(0));
    }
    if p.plays(b) {
        let dizzy = s.on(2.95, 3.1);
        let hurt = fade(s.since(0.0), 0.4).max(fade(s.since(1.0), 0.4)) * f64::from(b >= 0.0);
        let look = if b < 0.0 {
            (d, 0.2)
        } else if b < 1.3 {
            (-0.8 * cos(a), 0.6 * sin(a))
        } else if dizzy > 0.0 {
            (0.9 * cos(9.0 * s.t), 0.9 * sin(9.0 * s.t))
        } else {
            looks(p.c, polar(p.c, a - 1.2 * d, 1.0))
        };
        let e = Eyes {
            wide: 1.0 + 0.25 * hurt,
            ..p.eyes(look, lerp(1.0, 0.75, dizzy))
        };
        p.act(
            fx,
            Pose {
                off: (at.0 - p.c.0, at.1 - p.c.1 - 0.5 * jumps),
                lift: 1.2 * jumps,
                size: 1.0 + 0.08 * jumps,
                squash: -0.2 * fade(s.since(1.0), 0.25) + 0.1 * whirls,
                way: a + PI / 2.0,
                roll: 14.0 * d * whirls + 10.0 * dizzy * sin(7.0 * s.t) * (1.0 - s.on(3.4, 3.8)),
                ..Pose::REST
            },
            Some(e),
        );
    }
    if !mine {
        // (of a dome it slides off)
        let u = s.on(0.0, 0.7);
        if u < 1.0 {
            clip(
                fx,
                up((edge.0 - 1.5 * d * u, edge.1 - 1.5 * bump(u)), MID + 1.0),
                from + 5.0 * u,
                0.9,
                3.0,
            );
        }
        struck(fx, s, p, polar(p.c, from, 1.0), 1.4);
        return;
    }
    let folds = eio(s.on(3.0, 3.4)) * (1.0 - eio(s.on(3.7, DOWN)));
    if sits < 1.0 {
        // it reaches for it from behind: reared up, and down on its back
        let trail = a - d * lerp(0.0, 1.9, whirls) + PI;
        let rear = lerp(s.on(-0.5, -0.25), s.on(0.45, 0.75), s.on(0.4, 0.5));
        let flat = [0.0, 0.0, 0.0];
        let cocked = [0.45, 0.85, 1.25];
        let down = [0.95, 0.25, -0.75];
        let runs = [0.5, 0.1, -0.5];
        let mut lean = [0.0; 3];
        for i in 0..3 {
            let v = lerp(flat[i], cocked[i], eo(rear));
            let v = lerp(v, down[i], slap);
            let v = lerp(v, runs[i], whirls);
            lean[i] = lerp(v, 0.0, sits);
        }
        // (it draws back before it does, and lunges)
        let back = 0.9 * rear * (1.0 - slap) * (1.0 - whirls) + 0.35 * whirls;
        let hold = lerp(0.0, 2.95 + back, go * (1.0 - sits));
        let mid = polar(p.c, trail, HALF);
        let from = polar(at, trail, hold);
        let start = along(mid, from, go * (1.0 - sits));
        let mat = Mat {
            at: start,
            way: trail + PI,
            foot: d,
            lean,
            // (under it as long as it stands on it)
            h: if go * (1.0 - sits) < 0.6 { LOW } else { MID + 0.25 },
            col: p.glass,
        };
        mat.draw(fx);
        // (the paperclip on its hind corner, out of the way of whoever it is after)
        clip(fx, up(mat.point(0.18, 0.8), MID + 0.9), mat.way, 0.6, 3.0);
        if whirls > 0.0 {
            fx.blade(up(p.c, LOW), 2.3, a - d * 3.6, a - d * 2.4, 0.5, WHITE, 0.7 * whirls);
            fx.dust(p.c, 2.6, (3.0 * s.on(1.6, 2.8)).fract(), s.seed + 8);
        }
    } else {
        // and it folds up over it: one half behind it, one over its knees
        if b < DOWN {
            let flat = Mat {
                at: polar(p.c, a + PI, HALF),
                way: a,
                foot: d,
                lean: [0.0; 3],
                h: LOW,
                col: p.glass,
            };
            flat.draw(fx);
        }
        if folds > 0.02 {
            let foot = p.c.1 + HALF;
            let top = lerp(foot, p.c.1 + 0.4, folds);
            let w = HALF * (1.0 + 0.1 * bump(folds));
            let mut t = Tool::new(Place::page(MID + 0.6));
            plate(
                &mut t,
                &[
                    (p.c.0 - w, top),
                    (p.c.0 + w, top),
                    (p.c.0 + HALF, foot),
                    (p.c.0 - HALF, foot),
                ],
                p.glass,
            );
            let m = 0.18;
            t.slab(
                &[
                    (p.c.0 - w + m, top + m),
                    (p.c.0 + w - m, top + m),
                    (p.c.0 + HALF - m, foot),
                    (p.c.0 - HALF + m, foot),
                ],
                CREAM_LO,
            );
            fx.tool(t);
        }
        clip(
            fx,
            up((p.c.0 - 1.05 * d, p.c.1 + lerp(1.1, 0.45, folds)), MID + 0.9),
            PI / 2.0,
            0.55,
            3.0,
        );
    }
    if b >= 0.0 {
        struck(fx, s, p, polar(at, a + PI, 0.5), 2.1);
        if b >= 1.0 {
            fx.star(up(polar(at, a + PI, 0.5), LOW), 1.8, s.col, s.since(1.0), s.seed + 2);
        }
    }
}

// ---- IN A MEETING

/// The table's top and its lit edge, the stapler, and the ties everybody wears there.
const TABLE: Col = hex(0x5c7a74);
const TABLE_HI: Col = hex(0xcfe4dc);
const STAPLER: Col = hex(0x2f5fe0);
const TIE: Col = hex(0xc01f30);
const TIE_HI: Col = hex(0xff8a80);

/// Where the red line goes on the chart, from the ball's middle: up, step by step; then off it, down the table, to the tie.
const CHART: P = (-4.35, -1.75);
const CLIMB: [P; 5] = [
    (-5.65, -0.95),
    (-5.1, -1.55),
    (-4.5, -1.85),
    (-3.9, -2.45),
    (-3.2, -3.2),
];

/// The meeting, as it is at one moment. All its places go from the middle of the ball at `c`.
struct Meeting {
    c: P,
    /// How far the table has slid in, how far the others have, the easel.
    table: f64,
    away: f64,
    /// Whether the easel stands there (1), or has been folded up (0).
    easel: f64,
    /// How far the red line has climbed (0 to 4 steps) and how far it has come down (0 to 1).
    climbs: f64,
    falls: f64,
    /// Where the hook at its end is.
    hook: P,
    /// The stapler's jaw (1 open, 0 shut) and its eyes; where the mug sits and looks.
    jaw: f64,
    awake: f64,
    mug: P,
    mug_looks: P,
    stapler_looks: P,
}

impl Meeting {
    fn draw(&self, fx: &mut Fx) {
        let c = (self.c.0 + self.away, self.c.1);
        let q = |p: P| (c.0 + p.0, c.1 + p.1);
        let rises = 7.0 * (1.0 - self.table);
        // the easel, and the sheet on it
        if self.table > 0.3 && self.easel > 0.05 {
            let k = pop(seg(self.table, 0.3, 1.0)) * self.easel;
            let mut t = Tool::new(Place::facing(up(q(CHART), LOW + 0.1), 0.0).scaled(k, k));
            for x in [-1.0, 1.0] {
                rail(&mut t, &[(0.55 * x, 1.3), (1.5 * x, -2.9)], 0.11, hex(0xa8683a));
            }
            plate(
                &mut t,
                &[(-1.75, 1.45), (1.75, 1.45), (1.75, -1.25), (-1.75, -1.25)],
                CREAM,
            );
            rail(&mut t, &[(-0.7, 1.52), (0.7, 1.52)], 0.12, STEEL);
            fx.tool(t);
        }
        // the table, seen a little from above
        let mut t = Tool::new(Place::facing(up(q((0.0, rises)), LOW + 0.5), 0.0));
        for x in [-1.0, 1.0] {
            rail(&mut t, &[(3.7 * x, -2.7), (3.7 * x, -3.45)], 0.16, STEEL_LO);
        }
        plate(
            &mut t,
            &[(-3.9, -0.62), (3.9, -0.62), (4.45, -2.5), (-4.45, -2.5)],
            TABLE,
        );
        plate(
            &mut t,
            &[(-4.45, -2.5), (4.45, -2.5), (4.45, -2.9), (-4.45, -2.9)],
            TABLE_HI,
        );
        fx.tool(t);
        self.mug(fx, q((self.mug.0, self.mug.1 + rises)));
        self.stapler(fx, q((3.0, 1.75 + rises)));
        self.line(fx, &q);
    }

    /// The mug, in a tie.
    fn mug(&self, fx: &mut Fx, at: P) {
        let mut t = Tool::new(Place::facing(up(at, MID + 0.4), 0.0));
        let handle: Vec<P> = (0..=8)
            .map(|i| polar((-0.68, 0.0), PI / 2.0 + PI * f64::from(i) / 8.0, 0.42))
            .collect();
        rail(&mut t, &handle, 0.12, WHITE);
        plate(
            &mut t,
            &[(-0.72, 0.8), (0.72, 0.8), (0.64, -0.85), (-0.64, -0.85)],
            WHITE,
        );
        t.oval((0.0, 0.8), 0.76, 0.24, INK)
            .flat()
            .oval((0.0, 0.8), 0.68, 0.18, hex(0x7a4426))
            .flat();
        fx.tool(t);
        Eyes::to(self.mug_looks, CREAM_LO).draw(fx, up((at.0, at.1 - 0.02), MID + 0.5), 0.95, 0.0);
        small_tie(fx, up((at.0, at.1 + 0.42), MID + 0.6), 0.0, 0.62);
    }

    /// The stapler, which looks towards the middle: its jaw is its head.
    fn stapler(&self, fx: &mut Fx, at: P) {
        let place = Place::facing(up(at, MID + 0.4), 0.0);
        let mut t = Tool::new(place);
        plate(
            &mut t,
            &[(-1.45, -0.02), (1.35, -0.02), (1.35, -0.36), (-1.45, -0.36)],
            BLACK_HI,
        );
        t.bar(-1.35, -0.02, -0.95, 0.1, STEEL).metal();
        fx.tool(t);
        // (it turns about its hinge)
        let a = 0.62 * self.jaw;
        let hinge = place.point((1.15, 0.12));
        let head = Place::facing(up(hinge, MID + 0.45), a);
        let mut t = Tool::new(head);
        plate(
            &mut t,
            &[
                (0.22, -0.06),
                (0.22, 0.38),
                (-0.4, 0.62),
                (-2.2, 0.62),
                (-2.55, 0.42),
                (-2.55, -0.06),
            ],
            STAPLER,
        );
        t.bar(-2.4, -0.16, -0.3, -0.02, STEEL)
            .metal()
            .dot((0.0, 0.12), 0.14, INK)
            .flat();
        fx.tool(t);
        let eyes = head.point((-1.85, 0.4));
        Eyes {
            open: self.awake,
            ..Eyes::to(self.stapler_looks, mix(STAPLER, INK, 0.4))
        }
        .draw(fx, up(eyes, MID + 0.6), 0.85, a);
        let neck = head.point((-1.0, 0.06));
        small_tie(fx, up(neck, MID + 0.62), 0.5 * a, 0.62);
    }

    /// The red line, which is the paperclip, bent straight: its last bend is still in it at the foot of the chart.
    fn line(&self, fx: &mut Fx, q: &impl Fn(P) -> P) {
        if self.climbs <= 0.0 || self.easel < 0.98 {
            return;
        }
        let mut pts: Vec<P> = vec![(-4.65, -0.62), (-5.4, -0.62)];
        pts.extend((0..=6).map(|i| polar((-5.4, -0.84), PI / 2.0 + PI * f64::from(i) / 6.0, 0.22)));
        for i in 0..4 {
            let u = seg(self.climbs, i as f64, i as f64 + 1.0);
            if u > 0.0 {
                pts.push(along(CLIMB[i], CLIMB[i + 1], u));
            }
        }
        if self.falls > 0.0 {
            // off the chart, down in front of the table, along it, and round the tie
            let h = self.hook;
            let down = [
                CLIMB[4],
                (-1.95, -1.6),
                (-1.55, 1.5),
                (-1.1, h.1 + 0.42),
                (h.0 - 0.1, h.1 + 0.42),
            ];
            for i in 1..=24 {
                let u = f64::from(i) / 24.0;
                if u <= self.falls {
                    pts.push(along_path(&down, u).0);
                }
            }
            if self.falls >= 1.0 {
                pts.extend(
                    (1..=8).map(|i| polar((h.0 - 0.1, h.1 + 0.1), PI / 2.0 - 1.15 * PI * f64::from(i) / 8.0, 0.36)),
                );
            }
        }
        let pts: Vec<P> = pts.into_iter().map(q).collect();
        let mut t = Tool::new(Place::page(MID + 0.9));
        rail(&mut t, &pts, 0.16, RED);
        let shine: Vec<P> = pts.iter().skip(9).map(|p| (p.0, p.1 - 0.05)).collect();
        if shine.len() > 1 {
            t.taper(&shine, 0.045, 0.045, hex(0xffb0a8)).flat();
        }
        fx.tool(t);
    }
}

/// A red tie, `k` big, hanging from `at`.
fn small_tie(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    plate(
        &mut t,
        &[(-0.26, 0.0), (0.26, 0.0), (0.46, -1.35), (0.0, -1.85), (-0.46, -1.35)],
        TIE,
    );
    t.slab(&[(-0.34, -0.55), (0.36, -0.8), (0.39, -1.05), (-0.38, -0.8)], TIE_HI)
        .flat();
    plate(
        &mut t,
        &[(-0.36, 0.42), (0.36, 0.42), (0.24, -0.04), (-0.24, -0.04)],
        TIE,
    );
    fx.tool(t);
}

/// Whether the ball is kept by it: then what it wears draws the meeting from the one on.
fn kept(s: &Strike, p: &Prey) -> bool {
    s.given.iter().any(|g| g.what == Wear::Frozen && Some(g.ball) == p.ball)
}

/// How the ball sits there: off its place, its roll, its eyes; `b` beats from the one.
struct Sits {
    off: P,
    roll: f64,
    look: P,
    open: f64,
    wide: f64,
}

/// `b` beats after the hook has it: nose on the table; up again; and then the lids sink, and up it jerks, and they sink.
fn sits(b: f64) -> Sits {
    let yank = eo(seg(b, -0.03, 0.0)) * (1.0 - eio(seg(b, 0.7, 1.1)));
    let n = seg(b, 3.6, 99.0) * 95.4;
    let v = (n / 4.0).fract();
    let nods = if b > 3.6 {
        ei(seg(v, 0.1, 0.8)) * (1.0 - eo(seg(v, 0.82, 0.88)))
    } else {
        0.0
    };
    let look = if b < 0.9 {
        (-0.5, -1.0)
    } else if b < 1.9 {
        (-0.6, 0.6)
    } else if b < 2.9 {
        (0.95, -0.2)
    } else {
        (0.0, 0.0)
    };
    Sits {
        off: (-0.22 * yank, 0.36 * yank + 0.22 * nods),
        roll: -10.0 * yank + 7.0 * nods,
        look,
        open: lerp(1.0, 0.1, nods)
            * if b < 0.7 {
                1.0
            } else {
                lerp(0.85, 0.7, seg(b, 2.0, 4.0))
            },
        wide: 1.0 + 0.3 * yank,
    }
}

/// The meeting `b` beats from the one, with the ball sitting so.
fn meeting(c: P, b: f64, body: &Sits) -> Meeting {
    let step = |at: f64| eo(seg(b, at, at + 0.3));
    let climbs = step(-2.5) + step(-2.0) + step(-1.5) + step(-1.0);
    let top = if climbs > 0.0 {
        let i = (climbs as usize).min(3);
        along(CLIMB[i], CLIMB[i + 1], climbs - i as f64)
    } else {
        CLIMB[0]
    };
    let rises = seg(b, -2.5, -2.3);
    let falls = ei(seg(b, -0.35, 0.0));
    let at_ball = seg(b, -0.2, 0.0);
    let mug = (-2.75, 0.75);
    let see = |from: P| {
        let up_ = looks(from, top);
        let up_ = along((0.6, 0.0), up_, rises);
        along(up_, looks(from, (0.0, 0.6)), at_ball)
    };
    let nods = ei(seg(b, 1.55, 2.0));
    let glance = |v: P| {
        if b < 3.0 {
            v
        } else {
            along((1.0, 0.15), (-1.0, 0.5), seg(b, 3.4, 3.5))
        }
    };
    let mug_looks = if b > 1.2 {
        along(see(mug), (0.0, -0.1), seg(b, 1.2, 1.3))
    } else {
        see(mug)
    };
    Meeting {
        c,
        table: eo(seg(b, -4.0, -3.45)),
        away: 0.0,
        // (when all that is over the wire lets go and the easel is folded up; the meeting goes on)
        easel: 1.0 - eio(seg(b, 4.0, 4.35)),
        climbs,
        falls: falls * (1.0 - eio(seg(b, 3.7, 4.0))),
        hook: (body.off.0, body.off.1 + 1.5),
        jaw: 1.0 - nods,
        awake: 1.0 - 0.92 * eio(seg(b, 1.2, 1.7)),
        mug,
        mug_looks: glance(mug_looks),
        stapler_looks: along(see((2.0, 0.6)), (-0.5, -0.4), seg(b, 1.0, 1.2)),
    }
}

/// LV2.
fn in_a_meeting(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let b = s.b;
    let p = Prey::of(s);
    let nod = fade(s.since(s.b.floor()), 0.2) * f64::from(b < 0.0);
    fx.pose(
        s.who,
        Pose {
            squash: -0.12 * nod,
            way: PI / 2.0,
            roll: 6.0 * s.dir() * nod,
            ..Pose::REST
        },
    );
    if b >= 0.0 && kept(s, &p) && p.gone.is_none_or(|g| b < g) {
        return;
    }
    let body = sits(b);
    let mut m = meeting(p.c, b, &body);
    if let Some(v) = p.alone(b) {
        // nobody there but the tie; the mug moves up one seat
        m.mug = along(m.mug, (0.0, 0.62), eio(seg(v, 1.4, 1.9)));
        m.mug.1 -= 0.5 * bump(seg(v, 1.4, 1.9));
        m.mug_looks = if v < 0.7 {
            (0.9, -0.2)
        } else if v < 1.35 {
            (0.9, 0.6)
        } else {
            along((1.0, 0.0), (0.0, 0.7), seg(v, 1.9, 2.1))
        };
        m.away = 14.0 * ei(s.on(3.1, 3.9));
        m.hook = (0.0, 1.5);
    }
    if b < -2.0 || p.alone(b).is_none() {
        // the ball: it watches the line climb as well
        let top = along(
            CLIMB[(m.climbs as usize).min(3)],
            CLIMB[(m.climbs as usize).min(3) + 1],
            m.climbs.fract(),
        );
        let look = if b < 0.0 {
            along((-0.2, 0.0), looks((0.0, 0.0), top), s.on(-2.5, -2.3))
        } else {
            body.look
        };
        if s.on(-3.0, -2.95) > 0.0 && p.plays(b) {
            sits_there(fx, &p, &Sits { look, ..body }, s.on(-3.0, -2.8));
        }
    }
    m.draw(fx);
    if b >= -3.0 && (p.plays(b) || p.alone(b).is_some()) {
        let k = pop(s.on(-3.0, -2.75));
        let at = if p.plays(b) {
            (p.c.0 + body.off.0, p.c.1 + body.off.1 + 0.98)
        } else {
            (p.c.0 + m.away, p.c.1 + 1.2)
        };
        small_tie(fx, up(at, MID + 0.7), 0.0, 0.95 * k);
    }
}

/// The ball in its tie, its eyes; `on` is how far it has got used to it.
fn sits_there(fx: &mut Fx, p: &Prey, body: &Sits, on: f64) {
    let e = Eyes {
        wide: body.wide,
        ..p.eyes(body.look, body.open)
    };
    p.act(
        fx,
        Pose {
            off: body.off,
            roll: body.roll,
            squash: 0.12 * bump(on),
            way: PI / 2.0,
            ..Pose::REST
        },
        Some(e),
    );
}

/// What the ball wears until it has missed its turn: it is still in that meeting.
fn still_in_there(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Frozen {
        return;
    }
    let out = w.ended.unwrap_or(0.0);
    let body = sits(w.b);
    let mut m = meeting(w.at, w.b, &body);
    m.away = 15.0 * ei(seg(out, 0.0, 0.7));
    m.draw(fx);
    let drops = bump(seg(out, 0.1, 0.45));
    let e = Eyes {
        look: if out > 0.0 { (0.9, 0.0) } else { body.look },
        open: if out > 0.0 { 1.0 } else { body.open },
        wide: body.wide,
        lid: lid(w.glass),
    };
    let at = (w.at.0 + body.off.0, w.at.1 + body.off.1 + 0.35 * drops);
    // (ice thaws at a turn's end, four beats after its one; what ends sooner in a turn is the ball itself, and only its tie
    // is left of it)
    let burst = w.ended.is_some_and(|s| (w.b - s / w.beat).rem_euclid(8.0) < 3.8);
    if !burst {
        fx.pose(
            w.ball,
            Pose {
                off: (at.0 - w.at.0, at.1 - w.at.1),
                roll: body.roll,
                ..Pose::REST
            },
        );
    }
    let k = 1.0 - ei(seg(out, 0.8, 1.1));
    if k > 0.05 {
        if !burst {
            e.draw(fx, up(at, MID + 0.3), 1.0, body.roll.to_radians());
        }
        small_tie(fx, up((at.0, at.1 + 0.98), MID + 0.7), 0.0, 0.95 * k);
    }
}

/// What stays on the page: the red line, for the files.
fn minutes(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first().filter(|_| s.b >= 4.0) else {
        return;
    };
    let c = s.blows.first().map_or(m.at, |b| b.at);
    let q = |p: P| (c.0 + 0.8 * p.0 + 0.2, c.1 + 0.8 * p.1);
    let mut line: Vec<P> = CLIMB.into_iter().map(q).collect();
    line.extend([(-2.5, -1.3), (-2.0, 0.6), (-1.75, 1.7)].map(q));
    fx.stain().stroke(&line, 0.2, 0.2, hex(0xd01828), 0.7 * s.on(4.0, 4.6));
}

/// What a ball keeps of it: a small red paperclip on its rim.
fn on_the_rim(fx: &mut Fx, w: &Kept) {
    if w.gone.is_some() || w.size < 0.3 || w.had.first().is_none_or(|h| h.1 < 4.0 * w.beat) {
        return;
    }
    let d = if w.side == 0 { 1.0 } else { -1.0 };
    let a = w.roll - 0.5 * PI - 0.8 * d;
    let at = polar(w.at, a, 1.22 * w.size);
    clip(fx, up(at, MID + 0.45 + w.lift), a + PI, 0.47 * w.size, 3.0);
}

// ---- PINK SLIP

/// The sheet: hot pink, with a white edge.
const PINK: Col = hex(0xff3d9a);
const PINK_LO: Col = hex(0xc91f70);
const CARDBOARD: Col = hex(0xe0a860);
const CARDBOARD_LO: Col = hex(0xa8713a);
const LEAF: Col = hex(0x35b04a);

/// The sheet at `at`, `roll`ed, 4 wide and 5 high, drawn `sy` as high as it lies away from us; it bends by `bend` along its
/// height.
fn sheet(fx: &mut Fx, at: P3, roll: f64, k: f64, sy: f64, bend: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k * sy));
    const N: i32 = 8;
    let edge = |x: f64, y0: f64, y1: f64| -> Vec<P> {
        (0..=N)
            .map(|i| lerp(y0, y1, f64::from(i) / f64::from(N)))
            .map(|y| (x + bend * (1.0 - y * y / 6.25), y))
            .collect()
    };
    let around = |x: f64, y: f64| {
        let mut pts = edge(-x, -y, y);
        pts.extend(edge(x, y, -y));
        pts
    };
    plate(&mut t, &around(2.0, 2.5), WHITE);
    t.slab(&around(1.78, 2.28), PINK).flat();
    // where it is bent it lies in its own shade
    let mut fold = edge(1.78, -2.28, 2.28);
    fold.extend(edge(1.78 - 0.5 - 0.5 * bend.abs(), 2.28, -2.28));
    t.slab(&fold, PINK_LO).flat();
    let mut gloss = edge(-1.35, -1.9, 1.9);
    gloss.extend(edge(-1.1, 1.9, -1.9));
    t.slab(&gloss, hex(0xff9cce)).flat();
    fx.tool(t);
}

/// A desk lamp, its foot at `at`, bowing to `d`.
fn lamp(fx: &mut Fx, at: P3, d: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(d * k, k));
    rail(&mut t, &[(0.0, 0.0), (-0.45, 1.2), (0.35, 2.1)], 0.1, STEEL);
    t.dot((-0.45, 1.2), 0.2, INK).flat().dot((-0.45, 1.2), 0.13, STEEL);
    plate(
        &mut t,
        &[(0.15, 2.35), (0.55, 2.35), (1.3, 1.65), (0.35, 1.25)],
        hex(0x18a0a0),
    );
    t.oval((0.86, 1.42), 0.3, 0.2, hex(0xfff3a0)).hot();
    fx.tool(t);
}

/// A potted plant, its foot at `at`.
fn plant(fx: &mut Fx, at: P3, k: f64, sway: f64) {
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(k, k));
    for (i, (a, l)) in [(-1.0, 1.3), (1.0, 1.3), (-0.5, 1.75), (0.52, 1.75), (0.0, 2.05)]
        .into_iter()
        .enumerate()
    {
        let a: f64 = PI / 2.0 - a + sway * (1.0 + 0.2 * i as f64);
        let q = |on: f64, across: f64| (on * cos(a) - across * sin(a), 0.75 + on * sin(a) + across * cos(a));
        let leaf = [
            q(0.0, 0.0),
            q(0.45 * l, 0.36),
            q(0.8 * l, 0.26),
            q(l, 0.0),
            q(0.8 * l, -0.26),
            q(0.45 * l, -0.36),
        ];
        plate(&mut t, &leaf, if i % 2 == 0 { LEAF } else { hex(0x239040) });
        t.taper(&[q(0.1 * l, 0.0), q(0.85 * l, 0.0)], 0.035 * k, 0.02 * k, hex(0xb8f0a0))
            .flat();
    }
    plate(
        &mut t,
        &[(-0.6, 0.8), (0.6, 0.8), (0.42, -0.1), (-0.42, -0.1)],
        hex(0xd8623a),
    );
    plate(
        &mut t,
        &[(-0.7, 0.98), (0.7, 0.98), (0.7, 0.7), (-0.7, 0.7)],
        hex(0xf08050),
    );
    fx.tool(t);
}

/// The box for its things, the middle of its floor at `at`: its back and its flaps.
fn box_back(fx: &mut Fx, at: P, k: f64) {
    let mut t = Tool::new(Place::facing(up(at, LOW + 0.3), 0.0).scaled(k, k));
    plate(
        &mut t,
        &[(-1.75, 1.7), (1.75, 1.7), (1.75, 0.2), (-1.75, 0.2)],
        CARDBOARD_LO,
    );
    for x in [-1.0, 1.0] {
        plate(
            &mut t,
            &[(1.75 * x, 1.7), (2.4 * x, 1.95), (2.45 * x, 1.2), (1.75 * x, 1.0)],
            CARDBOARD,
        );
    }
    fx.tool(t);
}

/// And what is in it: the lamp on the shooter's side, the plant on the other.
fn its_things(fx: &mut Fx, at: P, k: f64, d: f64, sway: f64) {
    lamp(fx, up((at.0 - 1.35 * d * k, at.1 - 0.9 * k), LOW + 0.5), d, k);
    plant(fx, up((at.0 + 1.3 * d * k, at.1 - 0.95 * k), LOW + 0.6), 0.95 * k, sway);
}

/// And its front.
fn box_front(fx: &mut Fx, at: P, k: f64) {
    let mut t = Tool::new(Place::facing(up(at, MID + 0.6), 0.0).scaled(k, k));
    plate(
        &mut t,
        &[(-1.8, 1.15), (1.8, 1.15), (1.65, -0.5), (-1.65, -0.5)],
        CARDBOARD,
    );
    t.bar(-0.3, -0.5, 0.3, 1.15, CREAM).flat();
    fx.tool(t);
}

/// The new ball: small, shiny, wide awake.
fn new_one(fx: &mut Fx, s: &Strike, p: &Prey, at: P, h: f64, r: f64, look: P) {
    if r < 0.06 {
        return;
    }
    fx.ghost(1 - s.side, up(at, h), r, 1.0);
    Eyes {
        wide: 1.25,
        ..p.eyes(look, 1.0)
    }
    .draw(fx, up(at, MID + 0.85), r, 0.0);
}

/// A twinkle on something new.
fn twinkle(fx: &mut Fx, at: P3, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(k, k));
    let pts: Vec<P> = (0..8)
        .map(|i| {
            polar(
                (0.0, 0.0),
                f64::from(i) * PI / 4.0,
                if i % 2 == 0 { 0.75 } else { 0.16 },
            )
        })
        .collect();
    t.slab(&pts, WHITE).flat();
    fx.tool(t);
}

/// How the sheet lies on the page in the end, from the middle of the ball: where, how far turned, how big.
const LIES: (P, f64, f64) = ((3.1, 1.5), 0.42, 0.52);
/// When it has slid down there.
const SLID: f64 = 1.25;

/// LV3.
fn pink_slip(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let (b, d) = (s.b, s.dir());
    let p = Prey::of(s);
    let c = p.c;
    let sigh = fade(s.since(-4.0), 0.5);
    fx.pose(
        s.who,
        Pose {
            squash: -0.16 * sigh,
            way: PI / 2.0,
            roll: 9.0 * d * sigh,
            ..Pose::REST
        },
    );
    let weight = eo(s.on(-0.03, 0.0));
    if b >= 0.0 && p.hit.is_some() {
        // under a sheet of paper the page breaks
        let life = 1.0 - s.on(3.0, 3.9);
        fx.cracks(c, 4.2, 11, eo(seg(s.now, 0.0, 0.1)), life, s.seed);
        fx.dust((c.0, c.1 + 0.4), 2.9, seg(s.now, 0.0, 0.8), s.seed + 1);
    }
    falling_sheet(fx, s, c);
    // where the box is: it slides in under it, off it goes with all that is in it, and back it comes
    let floor = 1.0;
    if p.plays(b) {
        // (it is not worth the box if it bursts so soon)
        let packs = p.gone.is_none_or(|g| g > 1.6);
        let up_ = if packs { eio(s.on(0.85, 1.1)) } else { 0.0 };
        let flat = weight * (1.0 - up_);
        let comes = eo(s.on(0.72, 1.05));
        let walks = eio(s.on(1.75, 2.35)) * (1.0 - eio(s.on(3.0, 3.35)));
        let steps = bump((4.0 * s.on(1.75, 2.35)).fract()) + bump((3.0 * s.on(3.0, 3.35)).fract());
        let x = c.0 - 3.7 * d * walks - 7.0 * d * (1.0 - comes);
        let y = c.1 + floor + 0.4 * walks - 0.22 * steps;
        let hop = bump(s.on(0.8, 1.15)) * f64::from(packs);
        let tremble = 0.04 * flat * sin(70.0 * s.t);
        let mut body = Pose {
            squash: -0.5 * flat,
            off: (tremble, 0.45 * flat - 1.2 * hop),
            size: 1.0 + 0.14 * flat,
            lift: hop,
            way: PI / 2.0,
            ..Pose::REST
        };
        if packs && b > 0.7 {
            if b > 1.15 {
                body.off = (x - c.0, y - c.1 - floor - 0.5);
            }
            box_back(fx, (x, y), 1.0);
            its_things(fx, (x, y), 1.0, d, 0.08 * sin(5.0 * s.t) + 0.25 * d * steps);
        }
        let (look, open, wide) = if b < 0.8 {
            ((0.0, 0.9), 1.0, 1.3)
        } else if b < 1.7 {
            ((0.0, 0.4), 0.8, 1.0)
        } else if b < 2.45 {
            ((-0.9 * d, -0.6), 0.55, 1.0)
        } else if b < 3.4 {
            ((d, 0.0), 1.0, 1.15)
        } else {
            ((0.0, 0.0), 0.7, 1.0)
        };
        p.act(
            fx,
            body,
            Some(Eyes {
                wide,
                ..p.eyes(look, open)
            })
            .filter(|_| b >= -0.03),
        );
        if packs && b > 0.7 {
            box_front(fx, (x, y), 1.0);
        }
        // the new one on its mat; and out it goes
        if packs && b > 2.4 && b < 3.95 {
            let shoved = s.on(3.22, 3.8);
            let r = 0.72 * pop(s.on(2.4, 2.6)) * (1.0 - ei(s.on(3.6, 3.9)));
            let at = (c.0 + 4.6 * d * eo(shoved), c.1 + 0.2 - 1.2 * bump(shoved));
            new_one(fx, s, &p, at, MID + 0.4, r, (-0.9 * d, 0.1));
            twinkle(
                fx,
                up((at.0 + 0.45, at.1 - 0.5), MID + 0.6),
                0.9 * bump(s.on(2.55, 3.0)),
            );
        }
    } else if let Some(v) = p.alone(b).filter(|_| p.hit.is_some() && !p.domed) {
        // the new one sits there already. It sees the box, and what is in it: and hides behind the plant
        let comes = eo(seg(v, 0.85, 1.2));
        let floor_ = (c.0 - 3.3 * d - 6.0 * d * (1.0 - comes), c.1 + 1.2);
        let hides = eio(seg(v, 1.45, 1.75));
        let behind = (floor_.0 + 1.3 * d, floor_.1 - 1.75);
        let at = along((c.0, c.1 + 0.2), behind, hides);
        let at = (at.0, at.1 - 1.3 * bump(hides));
        let r = 0.72 * pop(seg(v, 0.4, 0.6)) * (1.0 - ei(s.on(3.9, 4.1)));
        let look = if v < 0.85 {
            (0.0, 0.2)
        } else if v < 1.75 {
            (-0.9 * d, -0.1)
        } else {
            (0.9 * d * sin(PI * (v - 1.75)).clamp(-1.0, 1.0), 0.0)
        };
        if v > 0.85 {
            box_back(fx, floor_, 1.0);
        }
        new_one(fx, s, &p, at, if hides > 0.6 { LOW + 0.4 } else { MID + 0.8 }, r, look);
        twinkle(
            fx,
            up((at.0 + 0.45, at.1 - 0.5), MID + 0.9),
            0.9 * bump(seg(v, 0.6, 1.0)),
        );
        if v > 0.85 {
            its_things(fx, floor_, 1.0, d, 0.09 * sin(40.0 * s.t) * seg(hides, 0.8, 1.0));
            box_front(fx, floor_, 1.0);
        }
    }
}

/// The sheet: left, right, left, right, slower than anything ever fell; it lies on the ball a moment; and slides off it.
fn falling_sheet(fx: &mut Fx, s: &Strike, c: P) {
    let (b, d) = (s.b, s.dir());
    let rest = (c.0 - 0.3 * d, c.1 - 1.75);
    if b >= SLID {
        return;
    }
    if b < 0.0 {
        let u = s.on(-4.0, 0.0);
        // (at each beat it is at the end of a swing, and highest there)
        let swing = -cos(PI * b);
        let wide = 2.5 * (1.0 - ei(u));
        let dips = 0.75 * bump((b + 4.0).fract()) * (1.0 - ei(u));
        let at = (
            lerp(c.0, rest.0, u) + d * wide * swing,
            rest.1 - 3.2 * (1.0 - eio(u)) + dips - 0.35,
        );
        let at = along(at, rest, s.on(-0.5, 0.0));
        let tilt = 0.34 * d * sin(PI * (b + 4.0)) * (1.0 - ei(u));
        let bend = 0.42 * swing * d * (1.0 - ei(u)) + 0.08 * sin(3.0 * s.t);
        let h = MID + 0.8 + 3.0 * (1.0 - u);
        sheet(fx, up(at, h), tilt - 0.1 * d * u, 0.86, 0.8, bend);
        return;
    }
    let sinks = eo(s.on(0.25, 0.5));
    let u = eio(s.on(0.7, SLID));
    let to = (c.0 + d * LIES.0.0, c.1 + LIES.0.1);
    let at = along((rest.0, rest.1 + 0.25 * sinks), to, u);
    let at = (at.0, at.1 - 1.1 * bump(u));
    let bend = 0.12 * sin(3.0 * s.t) * (1.0 - u) + 0.4 * d * bump(u);
    sheet(
        fx,
        up(at, lerp(MID + 0.8, 0.1, ei(u))),
        d * lerp(-0.1, LIES.1, u),
        lerp(0.86, LIES.2, u),
        lerp(0.8, 1.0, u),
        bend,
    );
}

/// What stays of it: the sheet, trodden into the page, and the crack it made.
fn on_file(fx: &mut Fx, s: &Strike) {
    if s.b < SLID {
        return;
    }
    let Some(m) = s.marks.first() else { return };
    let p = Prey::of(s);
    let c = if p.hit.is_some() { p.c } else { m.at };
    let d = s.dir();
    let mid = (c.0 + d * LIES.0.0, c.1 + LIES.0.1);
    let corners =
        |x: f64, y: f64| [(-x, -y), (x, -y), (x, y), (-x, y)].map(|q| off(mid, d * LIES.1, q.0 * LIES.2, q.1 * LIES.2));
    fx.paper()
        .poly(&corners(2.13, 2.63), INK, 1.0)
        .poly(&corners(2.0, 2.5), WHITE, 1.0)
        .poly(&corners(1.78, 2.28), PINK, 1.0)
        .poly(
            &[
                corners(1.78, 2.28)[1],
                corners(1.78, 2.28)[2],
                corners(1.2, 2.28)[2],
                corners(1.2, 2.28)[1],
            ],
            PINK_LO,
            1.0,
        );
    fx.cracks(c, 2.4, 6, 1.0, 0.45 * s.on(3.0, 3.9), s.seed);
}

// ---- DESK TOY

/// One that hangs in the toy: a ball of the match, or one of steel.
#[derive(Clone, Copy)]
struct Hangs {
    ball: Option<Prey>,
    /// The beat it is struck on, if a blow of the rules does that.
    struck: Option<f64>,
}

/// The toy: who hangs in it from the shooter's side on, where, and how long the strings are.
struct Toy {
    d: f64,
    row: Vec<Hangs>,
    /// Where the first one hangs, and how far it is to the next.
    from: P,
}

const STEP: f64 = 1.9;
const STRING: f64 = 3.7;

impl Toy {
    fn of(s: &Strike) -> Toy {
        let d = s.dir();
        let mut order: Vec<(usize, P, Option<f64>)> = Vec::new();
        for b in s
            .blows
            .iter()
            .filter(|b| matches!(b.kind, HitKind::Own | HitKind::Jump))
        {
            if order.iter().all(|o| o.0 != b.ball) {
                order.push((b.ball, b.at, Some(0.5 * b.slot as f64)));
            }
        }
        // (whoever the knock goes by hangs there too, between the first and the last)
        for f in s.foes.iter().filter(|f| !f.domed) {
            if order.iter().all(|o| o.0 != f.ball) {
                let i = usize::from(order.len() > 1);
                order.insert(i.min(order.len()), (f.ball, f.at, None));
            }
        }
        let steel = Hangs {
            ball: None,
            struck: None,
        };
        let mut row = vec![steel];
        let n = order.len();
        if n < 2 {
            row.extend([steel, steel]);
        }
        for (i, &(ball, at, struck)) in order.iter().enumerate() {
            if i > 0 && n < 4 {
                row.push(steel);
            }
            let hit = s.blows.iter().find(|b| b.ball == ball).copied();
            row.push(Hangs {
                ball: Some(Prey {
                    c: at,
                    r: 1.0,
                    ball: Some(ball),
                    glass: hit.map_or(lifted(s), |b| b.glass),
                    domed: hit.is_some_and(|b| b.shielded),
                    hit,
                    gone: (s.blows.iter())
                        .filter(|b| b.ball == ball && b.popped)
                        .map(|b| 0.5 * b.slot as f64)
                        .reduce(f64::min),
                }),
                struck,
            });
        }
        // it hangs where the first one that bursts is at home, or round the middle of them all
        let wide = STEP * (row.len() - 1) as f64;
        let burst = (row.iter().enumerate())
            .filter_map(|(i, h)| Some((i, h.ball?)))
            .filter(|(_, p)| p.gone.is_some() || n < 2)
            .min_by(|a, b| a.1.gone.unwrap_or(99.0).total_cmp(&b.1.gone.unwrap_or(99.0)));
        let from = match burst {
            Some((i, p)) => (p.c.0 - d * STEP * i as f64, p.c.1),
            None => {
                let k = 1.0 / n.max(1) as f64;
                let c = (order.iter()).fold((0.0, 0.0), |c, o| (c.0 + k * o.1.0, c.1 + k * o.1.1));
                let c = if n == 0 { s.to } else { c };
                (c.0 - 0.5 * d * wide, c.1)
            }
        };
        Toy { d, row, from }
    }

    /// Where the `i`th hangs at rest, and where its strings are fixed.
    fn rest(&self, i: usize) -> P {
        (self.from.0 + self.d * STEP * i as f64, self.from.1)
    }

    fn hook(&self, i: usize) -> P {
        let p = self.rest(i);
        (p.0, p.1 - STRING)
    }

    /// The frame: one paperclip lying on its side, its two loops nearly as big as each other. `u` of its wire is there.
    fn frame(&self, fx: &mut Fx, u: f64) {
        let (x0, x1) = (-1.55, STEP * (self.row.len() - 1) as f64 + 2.0);
        let (top, foot) = (-STRING, 1.75);
        let g = 0.72;
        let r = 2.0;
        let mut pts: Vec<P> = Vec::new();
        let arc = |c: P, a0: f64, r: f64| (0..=6).map(move |i| polar(c, a0 + 0.5 * PI * f64::from(i) / 6.0, r));
        pts.push((lerp(x0, x1, 0.52), top - g));
        pts.extend(arc((x1 - r, top - g + r), -0.5 * PI, r));
        pts.extend(arc((x1 - r, foot + g - r), 0.0, r));
        pts.extend(arc((x0 + r, foot + g - r), 0.5 * PI, r));
        let r1 = r - 0.5 * g;
        pts.extend(arc((x0 + r1, top + r1), PI, r1));
        let r2 = r - g;
        pts.extend(arc((x1 - g - r2, top + r2), -0.5 * PI, r2));
        pts.extend(arc((x1 - g - r2, foot - r2), 0.0, r2));
        pts.push((lerp(x0, x1, 0.4), foot));
        const N: i32 = 90;
        let pts: Vec<P> = (0..=N)
            .map(|i| along_path(&pts, u * f64::from(i) / f64::from(N)).0)
            .map(|p| (self.from.0 + self.d * p.0, self.from.1 + p.1))
            .collect();
        let mut t = Tool::new(Place::page(LOW));
        t.taper(&pts, 0.32, 0.32, INK)
            .flat()
            .taper(&pts, 0.23, 0.23, STEEL)
            .metal();
        fx.tool(t);
    }
}

/// The colour of a side's ball that no blow tells about.
fn lifted(s: &Strike) -> Col {
    s.blows.first().map_or(CREAM_LO, |b| b.glass)
}

/// A steel ball.
fn steel(fx: &mut Fx, at: P3) {
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.dot((0.0, 0.0), 1.0, INK)
        .flat()
        .dot((0.0, 0.0), 0.92, hex(0x6a7490))
        .flat()
        .dot((-0.06, 0.08), 0.82, STEEL)
        .flat()
        .oval((-0.05, -0.12), 0.66, 0.52, hex(0xa4aec6))
        .flat()
        .oval((-0.32, 0.42), 0.27, 0.17, WHITE)
        .flat();
    fx.tool(t);
}

/// The two strings from the frame at `hook` to what hangs at `at`.
fn strings(fx: &mut Fx, hook: P, at: P) {
    for x in [-0.42, 0.42] {
        fx.pipe(LOW + 0.3, &[((hook.0 + x, hook.1), 0.06), (at, 0.06)], WHITE, 0.0);
    }
}

/// What becomes of the last one in the row: when it is struck, when it comes back, or that it does not.
#[derive(Clone, Copy, PartialEq)]
enum Fate {
    /// It swings out, and back on this beat.
    Back(f64),
    /// It is let go, and is at home on this beat, to burst there.
    Home(f64),
    /// It bursts where it hangs.
    Bursts,
}

/// How the toy goes: all its swings follow from the blows.
struct Swings {
    /// When the last one is struck.
    hit: f64,
    fate: Fate,
    /// The beat from which nobody but steel hangs in it, if that comes.
    empty: Option<f64>,
}

impl Swings {
    fn of(s: &Strike, toy: &Toy) -> Swings {
        let hit = toy.row.iter().filter_map(|h| h.struck).fold(0.0, f64::max);
        let last = toy.row.len() - 1;
        // (if anything else strikes it in this bar it is there where that strikes: in its place again, or at home)
        let again = |p: &Prey| {
            (s.blows.iter())
                .filter(|q| Some(q.ball) == p.ball)
                .map(|q| 0.5 * q.slot as f64)
                .find(|&at| at > hit && at < 3.0)
        };
        let fate = match toy.row[last].ball {
            Some(p) if p.gone.is_some_and(|g| g <= hit) => Fate::Bursts,
            Some(p) => match again(&p) {
                Some(z) if dist(p.c, toy.rest(last)) > 0.5 => Fate::Home(z),
                Some(z) => Fate::Back(z),
                None => Fate::Back(BACK),
            },
            None => Fate::Back(BACK),
        };
        let alive = |h: &&Hangs| h.ball.is_some_and(|p| p.gone.is_none());
        let empty = if toy.row.iter().any(|h| h.ball.is_some()) && !toy.row.iter().any(|h| alive(&h)) {
            (toy.row.iter()).filter_map(|h| h.ball?.gone).reduce(f64::max)
        } else {
            None
        };
        Swings { hit, fate, empty }
    }

    /// How far the `i`th of the toy's `n` has swung out at the beat `b`, away from the shooter.
    fn angle(&self, toy: &Toy, i: usize, b: f64, t: f64) -> f64 {
        let n = toy.row.len();
        let on = |a: f64, z: f64| seg(b, a, z);
        let mut a = 0.0;
        if self.empty.is_none() {
            // all at once
            let chaos = on(2.95, 3.05) * (1.0 - on(3.3, 3.48));
            a += 0.62 * chaos * sin(12.0 * b + 2.3 * i as f64);
        }
        if i == 0 {
            // drawn back, out of the picture; held; and let go
            a -= 1.15 * eio(on(-2.45, -1.95)) * (1.0 - ei(on(-0.42, 0.0)));
            // where the first one has burst it swings on, through the gap, to the next
            if n > 3 && toy.row[1].ball.is_some_and(|p| p.gone == Some(0.0)) {
                a += 0.54 * bump(on(0.0, 1.0));
            }
            // then the two ends fly by turns, an eighth each
            if let Fate::Back(z) = self.fate {
                let more = if self.empty.is_some() { 1 } else { 2 };
                for k in 0..more {
                    let at = z + f64::from(k);
                    if at < 2.9 {
                        a -= (0.85 - 0.2 * f64::from(k)) * bump(on(at, at + 0.5));
                    }
                }
            }
            if self.empty.is_none() {
                // one ticks on
                a -= 0.34 * on(3.45, 3.5) * bump((b - 3.5).max(0.0).fract()) * f64::from(b >= 3.5);
            }
        } else if i == n - 1 {
            let up_ = 1.05;
            a += match self.fate {
                Fate::Back(z) => {
                    let more = if self.empty.is_none() && z < 2.0 { 0.75 } else { 0.0 };
                    up_ * bump(on(self.hit, z)) + more * bump(on(z + 0.5, z + 1.0))
                }
                Fate::Home(_) => up_ * eo(on(self.hit, self.hit + 0.6)),
                Fate::Bursts => 0.0,
            };
        }
        let struck = toy.row[i].struck.unwrap_or(0.0);
        a + 0.04 * ring((b - struck) * 0.5, 9.0, 0.35) + 0.012 * sin(2.0 * t + i as f64)
    }

    /// From which beat on the last steel ball flies into the gap, and winds itself round the frame.
    fn winds(&self) -> Option<f64> {
        self.empty.map(|g| {
            if matches!(self.fate, Fate::Back(_)) {
                g + 0.5
            } else {
                g + 0.2
            }
        })
    }
}

/// When the last one is back, if nothing else calls it.
const BACK: f64 = 2.5;

/// A steel ball flies into the gap where the last one hung and winds itself round the frame, `u` of the way: where it is, and
/// how often its strings go round.
fn winding(toy: &Toy, i: usize, u: f64) -> (P, P, f64) {
    let hook = toy.hook(i);
    let bar = (hook.0 + toy.d * 2.3, hook.1 - 0.1);
    let from = toy.rest(i);
    let (a0, r0) = (angle(bar, from), dist(bar, from));
    let v = u * (0.55 + 0.45 * u);
    let a = a0 - toy.d * (2.0 * TAU + (a0 - 0.5 * PI) * toy.d) * v;
    let r = lerp(r0, 1.55, eo(v));
    (polar(bar, a, r), bar, 2.0 * v)
}

/// LOW.
fn desk_toy(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let b = s.b;
    let toy = Toy::of(s);
    let (d, n) = (toy.d, toy.row.len());
    let swings = Swings::of(s, &toy);
    let beat = fade(s.since(s.b.floor()), 0.25) * f64::from(b < -1.0);
    fx.pose(
        s.who,
        Pose {
            squash: -0.15 * beat,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    toy.frame(fx, eio(s.on(-4.0, -3.3)));
    // the clacks: at the first one, where the knock comes out, and when the other end is struck
    for q in s
        .blows
        .iter()
        .filter(|q| matches!(q.kind, HitKind::Own | HitKind::Jump))
    {
        if let Some(i) = toy
            .row
            .iter()
            .position(|h| h.ball.is_some_and(|p| p.ball == Some(q.ball)))
        {
            let at = toy.rest(i);
            let way = if d > 0.0 { 0.0 } else { PI };
            let here = Blow {
                at,
                rim: polar(at, way, -1.0),
                way,
                ..*q
            };
            land(fx, s, &here, &CLACKS);
        }
    }
    let first = polar(toy.hook(0), 0.5 * PI + d * swings.angle(&toy, 0, b, s.t).abs(), STRING);
    for (i, h) in toy.row.iter().enumerate() {
        let hook = toy.hook(i);
        let a = swings.angle(&toy, i, b, s.t);
        let at = polar(hook, 0.5 * PI - d * a, STRING);
        let Some(p) = h.ball else {
            let u = s.on(-3.3, -3.0);
            if u <= 0.0 {
                continue;
            }
            // (the one next to the gap)
            let next = (0..n).rev().find(|&j| toy.row[j].ball.is_none()) == Some(i);
            if let Some(from) = swings.winds().filter(|&w| next && b >= w) {
                let w = s.on(from, from + 1.35);
                let (at, bar, round) = winding(&toy, i, w);
                let dizzy = 0.25 * ring(s.since(from + 1.35), 1.6, 1.2);
                let at = (at.0 + dizzy, at.1);
                fx.pipe(LOW + 0.3, &[(hook, 0.08), (bar, 0.08)], WHITE, 0.0);
                strings(fx, bar, at);
                let mut t = Tool::new(Place::facing(up(bar, LOW + 0.35), 0.0));
                for j in 0..4 {
                    let x = 0.17 * (f64::from(j) - 1.5);
                    if round > 0.5 * f64::from(j) + 0.2 {
                        t.taper(&[(x - 0.05, -0.34), (x + 0.05, 0.34)], 0.07, 0.07, WHITE);
                    }
                }
                fx.tool(t);
                steel(fx, up(at, MID + 0.1));
                continue;
            }
            let at = (at.0, at.1 - 6.0 * (1.0 - eo(u)));
            strings(fx, hook, at);
            steel(fx, up(at, MID + 0.1));
            continue;
        };
        if !p.plays(b) {
            // its two strings hang there empty
            if b < 4.2 {
                let v = b - p.gone.unwrap_or(0.0);
                let l = 1.5 + 0.2 * ring(v * s.beat, 3.0, 0.8);
                let end = polar(hook, 0.5 * PI - 0.5 * d * ring(v * s.beat, 1.4, 1.5), l);
                strings(fx, hook, end);
            }
            continue;
        }
        // up into the toy with a hop; and home again, by itself or because it is let go
        let mut off_ = (at.0 - p.c.0, at.1 - p.c.1);
        let mut tied = true;
        let u = s.on(-3.4, -3.0);
        if u < 1.0 {
            off_ = along((0.0, 0.0), off_, eio(u));
            off_.1 -= 1.6 * bump(u);
            tied = false;
        }
        let home = match swings.fate {
            Fate::Home(z) if i == n - 1 => seg(b, swings.hit + 0.65, z),
            _ => s.on(4.0, 4.4),
        };
        if home > 0.0 {
            off_ = along(off_, (0.0, 0.0), if b < 4.0 { ei(home) } else { eio(home) });
            off_.1 -= 0.8 * bump(home);
            tied = false;
        }
        let at = (p.c.0 + off_.0, p.c.1 + off_.1);
        if tied {
            strings(fx, hook, at);
        }
        let flies = i == n - 1 && b > swings.hit && a > 0.15;
        let look = if flies { (-d, -0.3) } else { looks(at, first) };
        let e = Eyes {
            wide: if flies || (b > -0.5 && b < 0.2) { 1.3 } else { 1.1 },
            ..p.eyes(look, 1.0)
        };
        let e = Some(e).filter(|_| b > -2.6 && b < 3.95);
        p.act(
            fx,
            Pose {
                off: off_,
                lift: 0.5 * f64::from(tied),
                roll: -d * a.to_degrees(),
                ..Pose::REST
            },
            e,
        );
    }
}

/// What stays of it: the frame has stood on the page so long that its rust is on it, a paperclip for ever.
fn rust(fx: &mut Fx, s: &Strike) {
    if s.b < 4.0 {
        return;
    }
    let Some(m) = s.marks.first() else { return };
    let mid = (m.at.0 - 2.2 * s.dir(), m.at.1 + 0.6);
    let a = 0.16 * s.dir();
    let line: Vec<P> = wire(3.0)
        .into_iter()
        .map(|p| off(mid, a, 1.7 * p.0, 1.7 * p.1))
        .collect();
    let k = s.on(4.0, 4.6);
    fx.stain()
        .stroke(&line, 0.36, 0.36, hex(0x8a3a1c), 0.4 * k)
        .stroke(&line, 0.2, 0.2, hex(0x5a2412), 0.5 * k);
}

/// How the clicking balls hit, there where they hang.
const CLACKS: Hit = Hit {
    star: 0.9,
    jolt: 0.0,
    ..Hit::FULL
};
