//! CONTRA-ALTO CLARINET's show ([`Show`]): its four attacks as Bar Fight's page draws them. It is a tube bent like a paperclip,
//! and so that is what it has: a red paperclip, and an office to go with it.
//!
//! - Ordinary, See attached (bank): one red paperclip clips something on to the enemy, or the enemy on to something. Three
//!   endings: a striped tie, which a little black shredder has by its end; a big round target on its back, and four pencils,
//!   each nearer the middle; and a washing line, where it hangs between somebody's drawers and a sock.
//! - LV2, IN A MEETING (freeze): a table, a stapler and a mug in ties, and a chart whose red arrow climbs, and climbs. Then it
//!   comes down, off the chart, on the enemy's head; and there it sits until its turn is over.
//! - LV3, PINK SLIP (giant): a pink sheet of paper floats down like a feather, lies down on the enemy, and weighs a ton. A box
//!   with its lamp and its plant comes up round it, and off it shuffles; on its mat already sits a small, shiny, new one.
//! - LOW, DESK TOY (chain): the toy with the clicking balls, its frame one giant silver paperclip. All enemies hang in it.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2,
    seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, P3, Place, Pose, SMOKE, Show, Strike, Tool, WHITE, Wants, Wear,
    Worn, colour, hex, jolt, land, mix, up,
};

use super::parts::{CREAM, CREAM_LO, Eyes, STEEL, STEEL_LO};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(see_attached).hit(OWN_STAR),
    lv2: Act::new(in_a_meeting).marks(minutes).hit(OWN_STAR),
    lv3: Act::new(pink_slip).marks(on_file).hit(OWN_STAR),
    low: Act::new(desk_toy)
        .marks(rust)
        .hit(Hit::NONE)
        .camera(Wants::Foes(3.4), -4.0, 3.0),
    wears: Some(still_in_there),
};

/// How all but the toy hit: each has a star of its own, where the thing really strikes, and moves the ball itself.
const OWN_STAR: Hit = Hit {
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

/// How much of the other balls and their mats lies in the box round `mid` (from the ball's middle), `half` its width and its
/// height, in square balls: where something big is put, so that it neither covers them nor is covered.
fn elsewhere(s: &Strike, p: &Prey, mid: P, half: P) -> f64 {
    const MAT: f64 = 1.45;
    let mid = (p.c.0 + mid.0, p.c.1 + mid.1);
    let over = |a: f64, b: f64, half: f64| (half + MAT - (a - b).abs()).clamp(0.0, 2.0 * MAT);
    (s.foes.iter().chain(&s.mates))
        .filter(|f| Some(f.ball) != p.ball)
        .map(|f| over(f.at.0, mid.0, half.0) * over(f.at.1, mid.1, half.1))
        .sum()
}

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
        _ => the_washing(fx, s, &p),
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

/// How far below the ball's middle the shredder's slot is; where the tie is clipped on: under the chin; and how far to the side
/// the shredder may stand, the best place first.
const SLOT: f64 = 2.05;
const NECK: f64 = 0.8;
const BESIDE: [f64; 6] = [1.9, -1.9, 2.4, -2.4, 1.3, -1.3];

/// The first time: rather smart, until it goes by the shredder.
fn the_tie(fx: &mut Fx, s: &Strike, p: &Prey) {
    let (b, d) = (s.b, s.dir());
    let neck = (p.c.0, p.c.1 + p.r - 1.0 + NECK);
    let cols = [BLUE, WHITE];
    // the shredder stands below, beside the ball, where nobody covers it
    let deep = p.r - 1.0 + SLOT;
    let costs = |x: f64| elsewhere(s, p, (d * x, deep + 0.9), (1.8, 1.7));
    let x = (BESIDE.into_iter()).fold(BESIDE[0], |a, x| if costs(x) < costs(a) - 0.2 { x } else { a });
    let (beside, from) = (d * x, d * x.signum());
    let slot = (p.c.0 + beside, p.c.1 + deep);
    // (one that bursts when it is free already leaves its tie, and the shredder has gone)
    let alone = p.alone(b).filter(|_| p.gone.is_none_or(|g| g < FREE));
    // how far the ball is off its place: down on the lid; up, and down again; up, a little less far; and free
    let (pull, pulls) = tugged(b);
    let aside = beside * if pull > 0.0 { 0.68 * pull / 0.36 } else { 0.14 * pull };
    // the shredder: it rolls up and waits; rolls by, has the end of it, and keeps what it has
    let chews = alone.map_or(0.0, |v| {
        bump(seg(v, 0.55, 0.8)) + bump(seg(v, 0.85, 1.1)) + bump(seg(v, 1.1, 1.35))
    });
    let burp = alone.map_or(0.0, |v| fade((v - 1.5) * s.beat, 0.35));
    let off_ = ei(s.on(
        if alone.is_some() { 2.4 } else { FREE + 0.05 },
        if alone.is_some() { 3.3 } else { 3.75 },
    ));
    let rolls_up = 1.0 - eo(s.on(-1.9, -1.1));
    let by = 1.0 - eio(s.on(-0.5, -0.08));
    let x = slot.0 + from * (6.0 * rolls_up + 1.5 * by + 9.0 * off_);
    if b >= 0.0 {
        struck(fx, s, p, (slot.0, slot.1 - 0.7), 1.7);
    }
    if b > -1.9 && off_ < 1.0 {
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
            0.12 * from * off_.min(0.3) - 0.05 * from * bump(s.on(-1.2, -0.9)),
        );
        if rolls_up > 0.02 {
            fx.streaks(
                up((x + 1.9 * from, slot.1 + 1.0), LOW),
                if from > 0.0 { PI } else { 0.0 },
                2.4,
                1.2,
                WHITE,
                0.8 * rolls_up,
            );
        }
    }
    if b < ON {
        // the paperclip comes with the tie behind it, like a kite with its tail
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
    let ping = s.on(FREE, FREE + 0.5);
    let heels = bump(ping);
    let strain = if b > 0.5 && b < FREE { 1.0 } else { 0.0 };
    let shake = 0.05 * strain * sin(80.0 * s.t);
    let body = Pose {
        off: (shake + aside - 0.5 * from * heels, pull - 1.5 * heels),
        lift: 2.0 * heels,
        size: 1.0 + 0.15 * heels,
        roll: 360.0 * from * eio(ping) + 9.0 * aside + if b < 0.0 { -5.0 * d * s.on(ON, ON + 0.3) } else { 0.0 },
        squash: if b < FREE {
            lerp(-0.16, 0.12, pulls) * s.on(-0.06, 0.0)
        } else {
            -0.15 * fade(s.since(FREE + 0.5), 0.3)
        },
        way: PI / 2.0,
        ..Pose::REST
    };
    if p.plays(b) {
        let e = if b < -0.5 {
            // rather smart
            p.eyes((0.0, -1.0), 0.72)
        } else if b < 0.5 {
            // (what is that?)
            Eyes {
                wide: 1.0 + 0.25 * s.on(-0.1, 0.0),
                ..p.eyes((0.8 * beside.signum(), -0.9), 1.0)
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
    if let Some(v) = alone {
        // the tie hangs out of the slot over the lid's edge; it goes in, bite by bite, the paperclip hops off its end; and then
        // it all comes up again
        let goes = eio(seg(v, 0.5, 1.35));
        let lies = [
            (slot.0 - 2.0 * from, slot.1 + 0.35),
            (slot.0 - 1.75 * from, slot.1 - 0.75),
            (slot.0 - 0.95 * from, slot.1 - 1.2),
            (slot.0 - 0.2 * from, slot.1 - 0.75),
            (slot.0, slot.1 - 0.05),
        ];
        let lies = smooth(&lies, 6);
        let rest: Vec<P> = (0..=10)
            .map(|i| lerp(goes, 1.0, f64::from(i) / 10.0))
            .map(|u| along_path(&lies, u).0)
            .collect();
        let end = rest[0];
        if goes < 0.97 {
            tie(fx, MID + 0.9, &rest, 1.0, cols, 0.0);
            let way = angle(rest[1], rest[0]);
            knot(fx, up(end, MID + 1.0), way + PI / 2.0, 1.0, BLUE);
        }
        let hop = seg(v, 1.2, 1.9);
        if hop < 1.0 {
            let at = along(end, (slot.0 - 2.9 * from, slot.1 + 1.7), hop);
            clip(
                fx,
                up((at.0, at.1 - 2.0 * bump(hop)), MID + 1.2 + bump(hop)),
                PI / 2.0 - 7.0 * from * hop,
                0.5,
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
    // (the paperclip askew beside the knot, away from the shredder, so that it is no nose and no mouth)
    let clipped = |fx: &mut Fx, at: P, a: f64| {
        let at = off(at, a, -0.5 * from, 0.35);
        clip(fx, up(at, MID + 0.8), a - 0.5 * PI + 0.5 * from, 0.45, 3.0);
    };
    let at = off((p.c.0 + body.off.0, p.c.1 + body.off.1), a + PI / 2.0, NECK, 0.0);
    if b < FREE {
        let takes = s.on(-0.1, 0.0);
        let sway = 0.22 * ring(s.since(ON), 2.2, 0.8) * (1.0 - takes);
        let tip = (me.0 + sway + 0.6 * from * bump(s.on(-0.5, 0.0)), me.1 + 2.7);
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
    for (r, col) in [(1.0, WHITE), (0.8, BULL), (0.6, WHITE), (0.4, BULL)] {
        let r = r * BOARD;
        t.oval((0.0, 0.0), r + 0.03, r + 0.03, INK)
            .flat()
            .oval((0.0, 0.0), r, r, col)
            .flat();
    }
    fx.tool(t);
}

/// How big it is, and its red.
const BOARD: f64 = 2.65;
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

/// The four pencils: when each lands; how far from the middle, on the rim, the middle ring, the inner ring and on the spot; and
/// how far round from the way it comes, so that all four are seen next to each other.
const PENCILS: [(f64, f64, f64); 4] = [(0.0, 2.4, 1.85), (1.0, 1.85, 0.95), (2.0, 1.36, -2.0), (3.0, 0.0, 0.0)];
/// Where the target is clipped on, from straight above away from where the pencils come from.
const CLIP: f64 = 0.95;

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
        // (once there is nobody left to look round the last one comes at once)
        Some(v) if i > 0 && PENCILS[i].0 >= b - v => (i == 3).then_some(b - v + 1.5),
        _ => Some(PENCILS[i].0),
    };
    // (the first one hits the middle, if that is the end of it)
    let bull = p.gone == Some(0.0);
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
        let hook = polar(c, roll - PI / 2.0 + CLIP * d, BOARD - 0.1);
        clip(
            fx,
            up(hook, LOW + 0.3),
            roll - PI / 2.0 + CLIP * d,
            0.7 * (1.0 - falls),
            3.0,
        );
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
                (lerp(0.62, 1.0, sees.max(bump(s.on(0.0, 0.5)))) + 0.38 * taps.min(1.0) * (1.0 - sees))
                    * (1.0 - bump(s.on(1.45, 1.65))),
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
    for (i, &(_, r, round)) in PENCILS.iter().enumerate() {
        let Some(at) = lands(i) else { continue };
        let row = polar(c, way + d * round + roll - 0.1 * d, r);
        // (the last one in the middle of its forehead)
        let tip = match i {
            0 if bull => c,
            // (and the last one, neatly, sticks beside it)
            3 if bull => off(c, way, 0.1, -0.62 * d),
            3 => (c.0 - 0.02 * d, c.1 - 0.4 * f64::from(alone.is_none())),
            _ => row,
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
    if bull {
        struck(fx, s, p, p.c, 1.7);
    } else {
        struck(fx, s, p, polar(p.c, way + d * PENCILS[0].2, PENCILS[0].1), 1.2);
    }
}

// ---- the washing line

/// Its two posts, from the ball's middle; how high the line is tied to them; and how far below it a ball hangs that is pegged
/// to it.
const POST: f64 = 5.35;
const TIED: f64 = -3.2;
const HANGS: f64 = 2.2;
/// What is on it, and where: the towel, the drawers, the sock. The paperclip is the peg in the middle.
const TOWEL: f64 = -4.25;
const DRAWERS: f64 = -2.4;
const SOCK: f64 = 2.2;

const LINEN: Col = hex(0xfffaf0);
const DOTS: Col = hex(0xe8203c);
const VIOLET: Col = hex(0x7b3fe0);
const YELLOW: Col = hex(0xffd02e);
const CHECK: Col = hex(0x7fc4f4);
const CHECK_LO: Col = hex(0x2f7fd0);
const POLE: Col = hex(0xb9783f);
const WATER: Col = hex(0x8fd8ff);

/// The line, from the ball's middle at `c`: slack it hangs in a bow, pulled down in the middle in a corner; and it whips, most
/// of all in the middle. `m` is 1 if the drawers hang on the picture's left.
#[derive(Clone, Copy)]
struct Rope {
    c: P,
    m: f64,
    slack: f64,
    pulled: f64,
    whips: f64,
}

impl Rope {
    /// Its point `x` balls from the middle.
    fn at(&self, x: f64) -> P {
        let u = x / POST;
        let near = 1.0 - u.abs();
        let y = TIED + self.slack * (1.0 - u * u) + self.pulled * near + self.whips * near * near * near;
        (self.c.0 + self.m * x, self.c.1 + y)
    }

    fn line(&self) -> Vec<P> {
        (-16..=16).map(|i| self.at(POST * f64::from(i) / 16.0)).collect()
    }
}

/// A piece of washing: where it is pegged, and how far the wind has it.
#[derive(Clone, Copy)]
struct Hung {
    at: P,
    m: f64,
    swing: f64,
}

impl Hung {
    /// The point of the page that is `x` across it and `y` below the line: the further down, the further out.
    fn point(&self, x: f64, y: f64) -> P {
        let a = self.m * self.swing * (0.6 + 0.16 * y);
        let b = 0.16 * y * self.m * self.swing;
        let x = x * self.m;
        (self.at.0 + x * cos(b) + y * sin(a), self.at.1 - x * sin(b) + y * cos(a))
    }

    fn all(&self, pts: &[P]) -> Vec<P> {
        pts.iter().map(|p| self.point(p.0, p.1)).collect()
    }
}

/// A wooden peg on the line at `at`.
fn peg(t: &mut Tool, h: &Hung, x: f64) {
    rail(t, &h.all(&[(x, -0.18), (x, 0.3)]), 0.075, hex(0xf0c080));
}

/// A tea towel, white and blue checks.
fn towel(fx: &mut Fx, h: &Hung) {
    let mut t = Tool::new(Place::page(MID + 0.5));
    let (w, l) = (0.85, 2.1);
    let part = |x0: f64, y0: f64, x1: f64, y1: f64| {
        let ym = 0.5 * (y0 + y1);
        h.all(&[(x0, y0), (x1, y0), (x1, ym), (x1, y1), (x0, y1), (x0, ym)])
    };
    plate(&mut t, &part(-w, 0.0, w, l), LINEN);
    let across = [-0.62, 0.0, 0.62];
    let down = [0.4, 1.05, 1.7];
    for x in across {
        t.slab(&part(x - 0.15, 0.0, x + 0.15, l), CHECK).flat();
    }
    for y in down {
        t.slab(&part(-w, y - 0.15, w, y + 0.15), CHECK).flat();
    }
    for x in across {
        for y in down {
            t.slab(&part(x - 0.15, y - 0.15, x + 0.15, y + 0.15), CHECK_LO).flat();
        }
    }
    peg(&mut t, h, -0.7);
    peg(&mut t, h, 0.7);
    fx.tool(t);
}

/// The sock as it falls off the line on to somebody's head and lies across it, `u` of the way: the points of the page for its
/// own. It turns over once by a quarter, and hangs down on both sides.
fn falling_sock(line: P, head: P, m: f64, u: f64) -> impl Fn(P) -> P {
    // (that much of its leg lies on the near side)
    const HALF: f64 = 0.95;
    let on = along((line.0, line.1 + HALF), (head.0 - 0.15 * m, head.1 - 1.12), u);
    let on = (on.0, on.1 - 0.5 * bump(u));
    let a = 0.5 * PI * m * eio(u);
    move |p: P| {
        let q = off((0.0, 0.0), a, m * p.0, p.1 - HALF);
        (on.0 + q.0, on.1 + q.1 + 0.2 * u * q.0 * q.0)
    }
}

/// A long sock, violet and yellow, its toe away from the drawers: `q` says where its points are. On the line it has a peg.
fn sock(fx: &mut Fx, q: &dyn Fn(P) -> P, pegged: Option<&Hung>) {
    let all = |pts: &[P]| -> Vec<P> { pts.iter().map(|&p| q(p)).collect() };
    let mut t = Tool::new(Place::page(MID + 0.5));
    let around = [
        (-0.45, 0.0),
        (0.45, 0.0),
        (0.45, 0.8),
        (0.45, 1.55),
        (0.95, 1.75),
        (1.35, 1.95),
        (1.5, 2.25),
        (1.35, 2.55),
        (0.9, 2.62),
        (0.1, 2.6),
        (-0.35, 2.4),
        (-0.5, 1.95),
        (-0.45, 1.3),
        (-0.45, 0.7),
    ];
    plate(&mut t, &all(&around), YELLOW);
    for i in 0..3 {
        let y = 0.36 + 0.52 * f64::from(i);
        t.slab(
            &all(&[(-0.45, y), (0.45, y), (0.45, y + 0.26), (-0.45, y + 0.26)]),
            VIOLET,
        )
        .flat();
    }
    // its heel and its toe
    t.slab(
        &all(&[(-0.47, 1.75), (0.0, 2.05), (0.0, 2.58), (-0.35, 2.4), (-0.5, 1.98)]),
        VIOLET,
    )
    .flat()
    .slab(
        &all(&[(0.85, 1.72), (1.35, 1.95), (1.5, 2.25), (1.35, 2.55), (0.85, 2.62)]),
        VIOLET,
    )
    .flat();
    if let Some(h) = pegged {
        peg(&mut t, h, 0.0);
    }
    fx.tool(t);
}

/// Long white drawers with red dots, wherever they are: on the line, over somebody's face, on somebody's head.
#[derive(Clone, Copy)]
struct Drawers {
    /// The two ends of the waistband, where the legs part, and each leg from the hip down to its frill.
    waist: [P; 2],
    crotch: P,
    legs: [[P; 3]; 2],
}

impl Drawers {
    fn hung(h: &Hung) -> Drawers {
        let leg = |x: f64| [(0.52 * x, 0.95), (0.58 * x, 1.9), (0.62 * x, 2.75)].map(|p| h.point(p.0, p.1));
        Drawers {
            waist: [h.point(-0.88, 0.05), h.point(0.88, 0.05)],
            crotch: h.point(0.0, 1.45),
            legs: [leg(-1.0), leg(1.0)],
        }
    }

    /// On the head of a ball at `at`: the waistband on its brow, and the legs stand up like a rabbit's ears, the one straight,
    /// the other bent over.
    fn hood(at: P, m: f64, flap: f64) -> Drawers {
        let q = |x: f64, y: f64| (at.0 + m * x, at.1 + y);
        Drawers {
            waist: [q(-0.95, -0.62), q(0.95, -0.62)],
            crotch: q(0.0, -1.0),
            legs: [
                [
                    q(-0.52, -1.0),
                    q(-1.1 - 0.1 * flap, -2.45 + 0.2 * flap),
                    q(-2.15 - 0.15 * flap, -1.75 + 0.6 * flap),
                ],
                [
                    q(0.52, -1.0),
                    q(0.66 + 0.1 * flap, -1.95),
                    q(0.72 + 0.6 * flap, -2.95 + 0.35 * flap),
                ],
            ],
        }
    }

    /// In a heap on an empty mat at `at`.
    fn heap(at: P, m: f64) -> Drawers {
        let q = |x: f64, y: f64| (at.0 + m * x, at.1 + y);
        Drawers {
            waist: [q(-0.9, 0.55), q(0.9, 0.7)],
            crotch: q(0.0, -0.3),
            legs: [
                [q(-0.52, 0.0), q(-1.1, -0.75), q(-1.7, 0.2)],
                [q(0.52, 0.0), q(1.15, -0.7), q(1.6, 0.35)],
            ],
        }
    }

    fn towards(&self, to: &Drawers, u: f64) -> Drawers {
        let k = |i: usize| [0, 1, 2].map(|j| along(self.legs[i][j], to.legs[i][j], u));
        Drawers {
            waist: [0, 1].map(|i| along(self.waist[i], to.waist[i], u)),
            crotch: along(self.crotch, to.crotch, u),
            legs: [k(0), k(1)],
        }
    }

    fn draw(&self, fx: &mut Fx, h: f64) {
        let mut t = Tool::new(Place::page(h));
        let (w, hem) = (0.44, 0.52);
        let legs = self.legs.map(|[a, b, c]| curve_through(a, b, c));
        // the seat, from the waistband to where the legs part
        let side = |i: usize| {
            let (hip, other) = (self.legs[i][0], self.legs[1 - i][0]);
            polar(hip, angle(other, hip), w)
        };
        let seat = [self.waist[0], self.waist[1], side(1), self.crotch, side(0)];
        let around: Vec<P> = seat.iter().chain(&seat[..1]).copied().collect();
        for leg in &legs {
            t.taper(leg, w + INKED, hem + INKED, INK).flat();
        }
        t.taper(&around, INKED, INKED, INK).flat();
        for leg in &legs {
            t.taper(leg, w, hem, LINEN).flat();
        }
        t.slab(&seat, LINEN).flat();
        // the fold between the legs
        let mid = along(self.waist[0], self.waist[1], 0.5);
        t.taper(&[self.crotch, along(self.crotch, mid, 0.35)], 0.05, 0.03, INK)
            .flat();
        // dots: along the legs, by turns left and right, and on the seat
        for leg in &legs {
            for (u, x) in [(0.3, -0.18), (0.55, 0.2), (0.8, -0.2)] {
                let (p, a) = along_path(leg, u);
                t.dot(off(p, a, 0.0, x), 0.13, DOTS).flat();
            }
        }
        for (u, v) in [(0.28, 0.45), (0.72, 0.45), (0.5, 0.75)] {
            let on = along(self.waist[0], self.waist[1], u);
            t.dot(along(on, self.crotch, v), 0.13, DOTS).flat();
        }
        // a frill at the end of each leg
        for leg in &legs {
            let (p, a) = along_path(leg, 1.0);
            for (r, col) in [(0.19 + INKED, INK), (0.19, LINEN)] {
                for i in 0..4 {
                    t.dot(off(p, a, 0.12, 0.34 * (f64::from(i) - 1.5)), r, col).flat();
                }
            }
            t.taper(&[off(p, a, -0.14, -0.46), off(p, a, -0.14, 0.46)], 0.07, 0.07, DOTS)
                .flat();
        }
        // and the waistband
        rail(&mut t, &self.waist, 0.17, LINEN);
        t.taper(&self.waist, 0.05, 0.05, DOTS).flat();
        fx.tool(t);
    }
}

/// A bent line from `a` over `b` to `c`.
fn curve_through(a: P, b: P, c: P) -> Vec<P> {
    let mid = along(a, c, 0.5);
    let over = (2.0 * b.0 - mid.0, 2.0 * b.1 - mid.1);
    (0..=8)
        .map(|i| f64::from(i) / 8.0)
        .map(|u| along(along(a, over, u), along(over, c, u), u))
        .collect()
}

/// When the paperclip lets go of it; when it is down on its mat; when it has the drawers on its head; and when the sock is there
/// too, with the rule's second blow.
const LETS_GO: f64 = 2.25;
const DOWN: f64 = 2.42;
const HOODED: f64 = 2.5;
const SOCKED: f64 = 3.0;

/// The third time: it is pegged on the line, with the washing.
fn the_washing(fx: &mut Fx, s: &Strike, p: &Prey) {
    let (b, d) = (s.b, s.dir());
    if b < RISES {
        return;
    }
    fx.no_ring();
    // the drawers hang on the side where they cover the least
    let m = if elsewhere(s, p, (d * DRAWERS, -1.9), (1.2, 1.6)) + elsewhere(s, p, (d * SOCK, -2.0), (1.4, 1.4))
        <= elsewhere(s, p, (-d * DRAWERS, -1.9), (1.2, 1.6)) + elsewhere(s, p, (-d * SOCK, -2.0), (1.4, 1.4)) + 0.4
    {
        d
    } else {
        -d
    };
    let alone = p.alone(b);
    let pegged = p.plays(b) && (ON..LETS_GO).contains(&b);
    // the line: slack; pulled down to its scruff; and up it snaps
    let twang = s.since(0.0) / s.beat;
    let snaps = ei(s.on(-0.07, 0.0));
    let holds = p.ball.is_some() && !p.domed;
    let down = if holds {
        0.9 * eo(s.on(ON - 0.05, ON + 0.12)) * (1.0 - snaps)
    } else {
        0.0
    };
    let weight = f64::from(pegged && b >= 0.0) * 0.28;
    let free = s.since(LETS_GO) / s.beat;
    // (what it breaks it goes right through, up and down and up again)
    let breaks = p.gone == Some(0.0);
    let whips = |v: f64| {
        if !breaks || b < -0.07 {
            0.0
        } else if v <= 0.0 {
            THROUGH * snaps
        } else {
            THROUGH * cos(TAU * 2.6 * v) * fade(v, 1.1)
        }
    };
    let rope = Rope {
        c: p.c,
        m,
        slack: lerp(0.5, 0.12, snaps) + 0.2 * s.on(LETS_GO, HOODED),
        pulled: down + weight
            - 0.4 * ring(twang, 3.0, 0.9) * f64::from(b >= 0.0 && !breaks)
            - 0.35 * ring(free, 2.5, 0.8)
            + 1.1 * alone.map_or(0.0, |v| ei(seg(v, 1.25, 1.5)) * (1.0 - eo(seg(v, 1.55, 1.9)))),
        whips: whips(twang),
    };
    // the wind: from the one side, and from the other
    let gusts = |v: f64| {
        let left = eio(seg(v, 0.6, 0.95)) * (1.0 - eio(seg(v, 1.18, 1.42)));
        let right = eio(seg(v, 1.2, 1.5)) * (1.0 - eio(seg(v, LETS_GO, 2.6)));
        (left, right)
    };
    let (left, right) = if alone.is_some() { (0.0, 0.0) } else { gusts(b) };
    let idle = 0.06 * sin(2.4 * s.t) + 0.25 * ring(twang, 1.5, 1.0) * f64::from(b >= 0.0);
    // (with nobody there the drawers swing over to look for it)
    let looks_for = alone.map_or(0.0, |v| bump(seg(v, 0.6, 1.4)));
    let blow = idle - 0.65 * left;
    let grown = pop(s.on(RISES + 0.35, RISES + 0.8));
    let hung = |x: f64, swing: f64| Hung {
        at: rope.at(x),
        m,
        swing,
    };
    // the ball: where it hangs
    let hook = rope.at(0.0);
    let a = m * (0.9 * idle - 0.5 * left + 0.12 * right);
    let hangs = (hook.0 + HANGS * sin(a), hook.1 + HANGS * cos(a));
    let at = if b < 0.0 || !holds {
        p.c
    } else {
        along(hangs, p.c, ei(s.on(LETS_GO, DOWN)))
    };
    // whether it takes the drawers along as it falls
    let dressed = holds && p.gone.is_none_or(|g| g > LETS_GO);
    let in_leg = eio(s.on(1.32, 1.5)) * right * f64::from(p.plays(b)) * (1.0 - s.on(LETS_GO, LETS_GO + 0.1));
    if p.plays(b) {
        let lands = fade(s.since(DOWN), 0.3) + 1.2 * fade(s.since(SOCKED), 0.4);
        let (look, open, wide) = if b < ON {
            ((-0.5 * m, 1.0), 1.0, 1.0)
        } else if b < 0.0 {
            ((0.0, 1.0), 1.0, 1.15)
        } else if b < 0.7 {
            ((0.0, 0.0), 1.0, 1.4)
        } else if b < 1.2 {
            ((-0.9 * m, 0.0), 1.0, 1.25)
        } else if b < LETS_GO {
            ((-0.9 * m, 0.5), 1.0, 1.35)
        } else if b < HOODED {
            ((0.0, -0.2), 1.0, 1.3)
        } else if b < SOCKED - 0.27 {
            ((0.0, 0.0), 1.0 - 0.4 * s.on(HOODED + 0.05, HOODED + 0.15), 1.1)
        } else if b < SOCKED {
            ((0.6 * m, 0.9), 1.0, 1.25)
        } else {
            ((0.0, 0.0), 0.08 + 0.5 * eo(s.on(SOCKED + 0.25, SOCKED + 0.4)), 1.05)
        };
        let eyes = Eyes {
            wide,
            ..p.eyes(look, open)
        };
        let pose = Pose {
            off: (at.0 - p.c.0, at.1 - p.c.1),
            lift: 0.5 * f64::from(pegged && b >= 0.0),
            roll: if pegged { -0.7 * a.to_degrees() } else { 0.0 },
            squash: if b >= 0.0 && pegged {
                0.08 + 0.12 * fade(s.since(0.0), 0.3)
            } else {
                -0.24 * lands
            },
            way: PI / 2.0,
            ..Pose::REST
        };
        p.act(fx, pose, (in_leg < 0.5 && b > RISES + 0.6).then_some(eyes));
        if pegged {
            // a corner of its skin in the paperclip
            let tip = along(hook, at, 0.5);
            let mut t = Tool::new(Place::page(LOW + 0.9));
            let r = |x: f64| off(at, angle(at, hook), 0.75, x);
            plate(
                &mut t,
                &[
                    r(-0.5),
                    off(tip, angle(at, hook), 0.0, -0.13),
                    off(tip, angle(at, hook), 0.0, 0.13),
                    r(0.5),
                ],
                p.glass,
            );
            fx.tool(t);
        }
    }
    if breaks {
        struck(fx, s, p, p.c, 1.8);
    } else if p.hit.is_some() {
        struck(fx, s, p, (hook.0, hook.1 + 0.6), 1.7);
    }
    // the posts, the line
    let mut t = Tool::new(Place::page(MID + 0.35));
    let up_ = eo(s.on(RISES, RISES + 0.45));
    for x in [-1.0, 1.0] {
        let foot = p.c.1 + 1.7;
        let top = lerp(foot, p.c.1 + TIED - 0.3, up_);
        let x = p.c.0 + x * (POST + 0.1);
        rail(&mut t, &[(x, foot), (x, top)], 0.17, POLE);
        t.dot((x, top), 0.3 + INKED, INK)
            .flat()
            .dot((x, top), 0.3, hex(0xd99a58));
    }
    if up_ >= 1.0 {
        // (so fast that one sees it twice)
        if breaks && (0.0..0.9).contains(&twang) {
            for (ago, a) in [(0.14, 0.3), (0.07, 0.55)] {
                let was = Rope {
                    whips: whips(twang - ago) * if twang < ago { 1.0 - 4.0 * (ago - twang) } else { 1.0 },
                    ..rope
                };
                let pts: Vec<(P, f64)> = was.line().into_iter().map(|q| (q, 0.07)).collect();
                fx.band(MID + 0.34, pts, WHITE, 0.0, false, a);
            }
        }
        rail(
            &mut t,
            &rope.line(),
            if breaks && b >= 0.0 { 0.08 } else { 0.05 },
            WHITE,
        );
    }
    fx.tool(t);
    if grown < 0.05 {
        return;
    }
    towel(fx, &hung(TOWEL, blow + 0.35 * right));
    // the drawers: on the line, over its face, and on its head
    let on_line = Drawers::hung(&hung(DRAWERS, blow + 0.95 * right + 0.8 * looks_for));
    let loose = Drawers::hung(&hung(DRAWERS, 0.4 + 0.12 * sin(9.0 * b)));
    let mut wears = on_line;
    wears.legs[1][2] = along(on_line.legs[1][2], at, in_leg);
    // (the other leg only flutters)
    wears.legs[0] = [0, 1, 2].map(|i| along(on_line.legs[0][i], loose.legs[0][i], in_leg));
    let drops = if dressed { ei(s.on(LETS_GO, HOODED)) } else { 0.0 };
    if drops > 0.0 {
        let flap = 0.8 * ring(s.since(HOODED) / s.beat, 2.0, 0.5)
            + 1.3 * ring(s.since(SOCKED) / s.beat, 1.6, 0.7)
            + 0.08 * sin(3.0 * s.t);
        wears = wears.towards(&Drawers::hood(p.c, m, flap), drops);
        wears = wears.towards(&Drawers::heap(p.c, m), alone.map_or(0.0, |v| ei(seg(v, 0.0, 0.3))));
    }
    let falls = if dressed { ei(s.on(SOCKED - 0.27, SOCKED)) } else { 0.0 };
    if falls <= 0.0 {
        let h = hung(SOCK, blow + 0.55 * right);
        sock(fx, &|q| h.point(q.0, q.1), Some(&h));
    }
    wears.draw(fx, MID + 0.55);
    if falls > 0.0 {
        // (with nobody under it it goes on down to the drawers on the mat)
        let sinks = alone.map_or(0.0, |v| 1.1 * ei(seg(v, 0.0, 0.3)));
        sock(fx, &falling_sock(rope.at(SOCK), (p.c.0, p.c.1 + sinks), m, falls), None);
    }
    if in_leg > 0.5 {
        let seat = along(along(wears.waist[0], wears.waist[1], 0.6), wears.crotch, 0.55);
        face_in(fx, s, p, (seat, on_line.legs[1][0]), at, m);
    }
    // the paperclip, one of the pegs
    let opens = alone.map_or(s.on(LETS_GO - 0.1, LETS_GO), |v| {
        eo(seg(v, 1.1, 1.35)) * (1.0 - ei(seg(v, 1.42, 1.5)))
    });
    if b >= ON {
        // (the line that whips throws it right over)
        let a = if breaks && b >= 0.0 {
            m * PI * (1.0 - eio(s.on(0.2, 0.7)))
        } else if holds {
            a
        } else {
            0.0
        };
        let far = if breaks && b >= 0.0 {
            lerp(1.9, 0.62, eio(s.on(0.2, 0.7)))
        } else {
            0.62
        };
        let mid = (hook.0 + far * sin(a), hook.1 + far * cos(a));
        if dressed && b >= LETS_GO {
            // ping: it springs off the line, head over heels, and away
            let u = s.on(LETS_GO, LETS_GO + 0.75);
            let at = (mid.0 + 7.0 * m * u, mid.1 - 3.4 * bump(0.62 * u));
            clip(
                fx,
                up(at, MID + 0.9 + 3.0 * u),
                -PI / 2.0 + 9.0 * m * u,
                0.55 * (1.0 - s.on(LETS_GO + 0.6, LETS_GO + 0.75)),
                2.1,
            );
        } else {
            clip(fx, up(mid, MID + 0.9), -PI / 2.0 - a, 0.55, 3.0 - 0.9 * opens);
        }
    } else if b >= LEAVES {
        let (at, way) = flown(s, (p.c.0, p.c.1 - 1.5), LEAVES, ON);
        clip(
            fx,
            up(at, MID + 2.0),
            turn(way, -PI / 2.0, s.on(-1.4, ON)),
            lerp(1.0, 0.55, s.on(-1.6, ON)),
            3.0,
        );
    }
    // (wet: a drop, and another; and one from the toe of the sock)
    if p.plays(b) {
        let toe = (p.c.0 - 1.3 * m, p.c.1 - 0.6);
        for (from, at) in [(0.95, at), (1.75, at), (3.35, toe)] {
            let u = s.on(from, from + 0.45);
            if u > 0.0 && u < 1.0 {
                let at = (at.0 - 0.15 * m, lerp(at.1 + 1.0, p.c.1 + 1.3, ei(u)));
                let mut t = Tool::new(Place::page(MID + 0.2));
                for (more, col) in [(INKED, INK), (0.0, WATER)] {
                    t.taper(&[(at.0, at.1 - 0.3), at], 0.03 + more, 0.15 + more, col).flat();
                }
                fx.tool(t);
            }
        }
        // wet linen slaps
        fx.splash(
            up((p.c.0, p.c.1 - 0.9), MID + 0.7),
            None,
            s.since(SOCKED),
            0.45,
            9,
            5.5,
            WATER,
            s.seed + 5,
        );
    }
    if b >= 0.0 {
        fx.splash(
            up((p.c.0, p.c.1 - 1.2), LOW + 0.6),
            None,
            s.age,
            0.6,
            12,
            6.5,
            WATER,
            s.seed + 3,
        );
    }
}

/// How far down the line whips through the place of one that it breaks.
const THROUGH: f64 = 3.25;

/// When the posts of the line come up.
const RISES: f64 = -2.9;

/// One leg pulled over a ball at `at`, all the way from its hip at `hip`: and its eyes in the opening.
fn face_in(fx: &mut Fx, s: &Strike, p: &Prey, (seat, hip): (P, P), at: P, m: f64) {
    let c = (at.0 + 0.1 * m, at.1 + 0.2);
    let way = angle(hip, at);
    let mut t = Tool::new(Place::page(MID + 0.6));
    let over = [polar(hip, way, 0.2), along(hip, at, 0.55), at];
    let k = |i: usize| [0.46, 0.8, 1.16][i];
    for (more, col) in [(INKED, INK), (0.0, LINEN)] {
        // the frill at its end, and the leg
        for i in 0..7 {
            let a = way + 0.34 * (f64::from(i) - 3.0);
            t.dot(polar(at, a, 1.16), 0.2 + more, col).flat();
        }
        for i in 0..2 {
            t.taper(&[over[i], over[i + 1]], k(i) + more, k(i + 1) + more, col)
                .flat();
        }
    }
    let round = |rx: f64, ry: f64| -> Vec<P> {
        (0..24)
            .map(|i| TAU * f64::from(i) / 24.0)
            .map(|a| (c.0 + rx * cos(a), c.1 + ry * sin(a)))
            .collect()
    };
    // dots on it, the red ribbon, a narrow frill, and in it the ball
    for (u, x) in [(0.12, 0.1), (0.4, -0.3), (0.45, 0.32), (0.72, 0.68), (0.72, -0.7)] {
        t.dot(off(along(hip, at, u), way, 0.0, x), 0.13, DOTS).flat();
    }
    t.slab(&round(0.98, 0.84), DOTS).flat();
    t.slab(&round(0.9, 0.76), LINEN).flat();
    t.slab(&round(0.8, 0.66), INK).flat();
    t.slab(&round(0.74, 0.6), mix(p.glass, INK, 0.2)).flat();
    fx.tool(t);
    // (it goes on into the seat without a seam)
    let sewn = [(seat, 0.3), (polar(hip, way, -0.1), 0.4), (polar(hip, way, 0.45), 0.4)];
    fx.band(MID + 0.65, sewn.to_vec(), LINEN, 0.0, false, 1.0);
    let blink = 1.0 - bump(s.on(1.75, 1.95));
    p.eyes((0.7 * m * s.on(1.88, 1.93), 0.0), blink)
        .draw(fx, up((c.0, c.1 + 0.1), MID + 0.7), 0.95, 0.0);
}

// ---- IN A MEETING

/// The table's top and its lit edge, the stapler, and the ties everybody wears there.
const TABLE: Col = hex(0x5c7a74);
const TABLE_HI: Col = hex(0xcfe4dc);
const STAPLER: Col = hex(0x2f5fe0);
const TIE: Col = hex(0xc01f30);
const TIE_HI: Col = hex(0xff8a80);

const CHAIR: Col = hex(0x8a6fc0);

/// The chart, from the ball's middle, and half its size; where the red line goes on it, up, step by step; and where it kinks on
/// its way down.
const CHART: P = (-2.75, -2.55);
const SHEET: P = (1.65, 1.25);
const CLIMB: [P; 5] = [(-3.95, -1.8), (-3.4, -2.3), (-2.85, -2.45), (-2.3, -3.0), (-1.75, -3.4)];
const KINK: [P; 2] = [(-1.5, -2.45), (-1.2, -2.6)];
/// Where the arrow has the ball: on its brow, towards the chart.
const BROW: f64 = -2.1;
/// The seats at the table, from the ball's: the mug's, the empty one next to it, the stapler's.
const SEATS: [f64; 3] = [-2.1, -3.75, 2.9];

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
    /// What its arrow comes down on.
    brow: P,
    /// The stapler's jaw (1 open, 0 shut) and its eyes; where the mug sits and looks.
    jaw: f64,
    awake: f64,
    mug: P,
    mug_rolls: f64,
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
                rail(&mut t, &[(0.55 * x, 1.2), (1.35 * x, -3.2)], 0.11, hex(0xa8683a));
            }
            let (w, h) = SHEET;
            plate(&mut t, &[(-w, h), (w, h), (w, -h), (-w, -h)], CREAM);
            t.taper(
                &[(0.3 - w, h - 0.3), (0.3 - w, 0.26 - h), (w - 0.3, 0.26 - h)],
                0.05,
                0.05,
                INK,
            )
            .flat();
            rail(&mut t, &[(-0.7, h + 0.07), (0.7, h + 0.07)], 0.12, STEEL);
            fx.tool(t);
        }
        // the chairs, one of them empty
        for x in SEATS {
            let mut t = Tool::new(Place::facing(up(q((x, rises)), LOW + 0.3), 0.0));
            for k in [-1.0, 1.0] {
                rail(&mut t, &[(0.5 * k, 0.1), (0.5 * k, -0.9)], 0.09, STEEL_LO);
            }
            plate(
                &mut t,
                &[
                    (-0.62, 0.78),
                    (0.62, 0.78),
                    (0.8, 0.6),
                    (0.74, -0.2),
                    (-0.74, -0.2),
                    (-0.8, 0.6),
                ],
                CHAIR,
            );
            t.bar(-0.5, 0.42, 0.5, 0.56, hex(0xc9b4f0)).flat();
            fx.tool(t);
        }
        // the table, seen a little from above
        let mut t = Tool::new(Place::facing(up(q((0.0, rises)), LOW + 0.5), 0.0));
        for x in [-1.0, 1.0] {
            rail(&mut t, &[(3.9 * x, -2.7), (3.9 * x, -3.45)], 0.16, STEEL_LO);
        }
        plate(&mut t, &[(-4.3, -0.62), (4.1, -0.62), (4.6, -2.5), (-4.8, -2.5)], TABLE);
        plate(
            &mut t,
            &[(-4.8, -2.5), (4.6, -2.5), (4.6, -2.9), (-4.8, -2.9)],
            TABLE_HI,
        );
        fx.tool(t);
        self.mug(fx, q((self.mug.0, self.mug.1 + rises)));
        self.stapler(fx, q((SEATS[2], 1.75 + rises)));
        self.line(fx, &q);
    }

    /// The mug, in a tie.
    fn mug(&self, fx: &mut Fx, at: P) {
        let place = Place::facing(up(at, MID + 0.4), self.mug_rolls);
        let mut t = Tool::new(place);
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
        Eyes::to(self.mug_looks, CREAM_LO).draw(fx, up(place.point((0.0, 0.02)), MID + 0.5), 0.95, self.mug_rolls);
        small_tie(fx, up(place.point((0.0, -0.42)), MID + 0.6), self.mug_rolls, 0.62);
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

    /// The red line with its arrow head: it climbs; and it comes down, off the chart, on somebody's brow.
    fn line(&self, fx: &mut Fx, q: &impl Fn(P) -> P) {
        if self.climbs <= 0.0 || self.easel < 0.98 {
            return;
        }
        let mut pts: Vec<P> = vec![CLIMB[0]];
        for i in 0..4 {
            let u = seg(self.climbs, i as f64, i as f64 + 1.0);
            if u > 0.0 {
                pts.push(along(CLIMB[i], CLIMB[i + 1], u));
            }
        }
        if self.falls > 0.0 {
            let down = [CLIMB[4], KINK[0], KINK[1], self.brow];
            let far = [0.0, 0.4, 0.5, 1.0];
            for i in 0..3 {
                let u = seg(self.falls, far[i], far[i + 1]);
                if u > 0.0 {
                    pts.push(along(down[i], down[i + 1], u));
                }
            }
        }
        let tip = pts.pop().unwrap_or(CLIMB[0]);
        let last = pts.last().copied().unwrap_or(CLIMB[0]);
        let way = angle(last, tip);
        // (the head is as long as this; the line ends in it)
        const HEAD: f64 = 0.78;
        pts.push(polar(tip, way, -(HEAD - 0.1).min(dist(last, tip))));
        let pts: Vec<P> = pts.into_iter().map(q).collect();
        let head = [off(tip, way, -HEAD, -0.46), tip, off(tip, way, -HEAD, 0.46)].map(q);
        let mut t = Tool::new(Place::page(MID + 0.9));
        for (more, col) in [(INKED, INK), (0.0, RED)] {
            t.taper(&pts, 0.16 + more, 0.16 + more, col)
                .flat()
                .slab(&head, col)
                .flat()
                .taper(&[head[0], head[1], head[2], head[0]], 0.03 + more, 0.03 + more, col)
                .flat();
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

/// How the ball sits there: off its place, its roll, how hard it is poked, its eyes; `b` beats from the one.
struct Sits {
    off: P,
    roll: f64,
    poked: f64,
    look: P,
    open: f64,
    wide: f64,
}

/// Its second poke, for good measure.
const AGAIN: f64 = 1.0;

/// `b` beats after the arrow has come down on it: poked, and poked again; and then the lids sink, and up it jerks, and they sink.
fn sits(b: f64) -> Sits {
    let poke = |at: f64| eo(seg(b, at - 0.03, at)) * (1.0 - eio(seg(b, at + 0.3, at + 0.6)));
    let poked = poke(0.0).max(0.7 * poke(AGAIN));
    let n = seg(b, 3.6, 99.0) * 95.4;
    let v = (n / 4.0).fract();
    let nods = if b > 3.6 {
        ei(seg(v, 0.1, 0.8)) * (1.0 - eo(seg(v, 0.82, 0.88)))
    } else {
        0.0
    };
    // (up at the arrow; at us; after the mug that moves away; and nowhere)
    let look = if b < 1.6 {
        (-0.55, 1.0)
    } else if b < 2.4 {
        (0.0, 0.0)
    } else if b < 3.5 {
        (-0.95, -0.3)
    } else {
        (0.0, -0.1)
    };
    let blink = 1.0 - bump(seg(b, 1.5, 1.7));
    Sits {
        off: (0.2 * poked, 0.32 * poked + 0.22 * nods),
        roll: 7.0 * poked + 7.0 * nods,
        poked,
        look,
        open: lerp(1.0, 0.1, nods) * lerp(1.0, 0.68, seg(b, 1.6, 2.0)) * blink,
        wide: 1.0 + 0.3 * poked,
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
    // it draws back a little before it pokes again
    let back = 0.22 * eio(seg(b, 0.5, 0.85)) * (1.0 - ei(seg(b, AGAIN - 0.12, AGAIN)));
    let falls = ei(seg(b, -0.35, 0.0)) - back;
    let at_ball = seg(b, -0.2, 0.0);
    // the mug: it sees the empty seat next to it; hop, and it sits there, and has seen nothing
    let hops = eio(seg(b, 2.7, 3.0));
    let mug = (lerp(SEATS[0], SEATS[1], hops), 0.75 - 0.55 * bump(seg(b, 2.7, 3.0)));
    let see = |from: P| {
        let up_ = looks(from, top);
        let up_ = along((0.6, 0.0), up_, rises);
        along(up_, looks(from, (0.0, 0.4)), at_ball)
    };
    let nods = ei(seg(b, 1.55, 2.0));
    let mug_looks = if b < 1.6 {
        see(mug)
    } else if b < 2.05 {
        (0.0, 0.0)
    } else if b < 2.4 {
        (-0.95, 0.2)
    } else if b < 2.65 {
        (0.95, 0.1)
    } else if b < 3.3 {
        (-0.7, 0.0)
    } else {
        // (now and then it looks whether you are still there)
        (if (b / 4.0).fract() < 0.6 { -0.5 } else { 0.95 }, 0.1)
    };
    Meeting {
        c,
        table: eo(seg(b, -4.0, -3.45)),
        away: 0.0,
        // (when all that is over the line goes back and the easel is folded up; the meeting goes on)
        easel: 1.0 - eio(seg(b, 4.0, 4.35)),
        climbs,
        falls: falls * (1.0 - eio(seg(b, 3.7, 4.0))),
        brow: polar(body.off, BROW, 0.92),
        jaw: 1.0 - nods,
        awake: 1.0 - 0.92 * eio(seg(b, 1.2, 1.7)),
        mug,
        mug_rolls: 0.22 * bump(seg(b, 2.7, 3.0)),
        mug_looks,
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
    let alone = p.alone(b);
    if let Some(v) = alone {
        // nobody there but the tie, and it sits up straight; the mug leans over and looks in at its collar
        let leans = eio(seg(v, 0.75, 1.15)) * (1.0 - eo(seg(v, TIE_FALLS, TIE_FALLS + 0.15)));
        m.mug = (lerp(SEATS[0], -1.3, leans), lerp(0.75, 0.3, leans));
        m.mug_rolls = 0.42 * leans;
        m.mug_looks = if v < 0.7 {
            (0.95, 0.0)
        } else if v < 1.3 {
            (0.8, -0.7)
        } else if v < 1.5 {
            (0.0, 0.0)
        } else if v < TIE_FALLS {
            (0.8, -0.8)
        } else {
            (0.2, 0.0)
        };
        m.falls = 1.0 - eio(seg(v, 0.3, 0.7));
        m.away = 14.0 * ei(s.on(3.1, 3.9));
    } else if s.on(-3.0, -2.95) > 0.0 && p.plays(b) {
        // the ball: it watches the line climb as well
        let i = (m.climbs as usize).min(3);
        let top = along(CLIMB[i], CLIMB[i + 1], m.climbs - i as f64);
        let look = if b < 0.0 {
            along((-0.2, 0.0), looks((0.0, 0.0), top), s.on(-2.5, -2.3))
        } else {
            body.look
        };
        sits_there(fx, &p, &Sits { look, ..body }, s.on(-3.0, -2.8));
    }
    m.draw(fx);
    if let Some(v) = alone.filter(|_| p.ball.is_some() && !p.domed) {
        let falls = ei(seg(v, TIE_FALLS, TIE_FALLS + 0.3));
        empty_tie(fx, (p.c.0 + m.away, p.c.1 + 0.9 + 0.5 * falls), falls);
    } else if b >= -3.0 && p.plays(b) {
        let k = pop(s.on(-3.0, -2.75));
        let at = (p.c.0 + body.off.0, p.c.1 + body.off.1 + 0.98);
        small_tie(fx, up(at, MID + 0.7), 0.0, 0.95 * k);
    }
}

/// When a tie with nobody in it finds out.
const TIE_FALLS: f64 = 1.95;

/// A tie with its collar and nobody in it: it stands there, until it `falls`.
fn empty_tie(fx: &mut Fx, at: P, falls: f64) {
    let place = Place::facing(up(at, MID + 0.55), 0.0).scaled(1.0 + 0.25 * falls, 1.0 - 0.55 * falls);
    let mut t = Tool::new(place);
    // the back of the collar, the hole, and its two points
    plate(
        &mut t,
        &[(-0.66, 0.1), (-0.6, 0.62), (0.6, 0.62), (0.66, 0.1), (0.0, -0.25)],
        CREAM_LO,
    );
    t.oval((0.0, 0.3), 0.5, 0.2, INK).flat();
    plate(
        &mut t,
        &[(-0.7, 0.42), (0.0, -0.02), (-0.28, -0.55), (-0.85, -0.18)],
        WHITE,
    );
    plate(
        &mut t,
        &[(0.7, 0.42), (0.0, -0.02), (0.28, -0.55), (0.85, -0.18)],
        WHITE,
    );
    fx.tool(t);
    small_tie(
        fx,
        up((at.0, at.1 + 0.3), MID + 0.7),
        0.35 * falls,
        0.95 * (1.0 - 0.15 * falls),
    );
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
            squash: 0.12 * bump(on) - 0.2 * body.poked,
            way: if body.poked > 0.0 { BROW } else { PI / 2.0 },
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
                squash: -0.2 * body.poked,
                way: BROW,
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
    let tip = polar((0.0, 0.0), BROW, 0.92);
    let line: Vec<P> = CLIMB.into_iter().chain(KINK).chain([tip]).map(q).collect();
    let way = angle(KINK[1], tip);
    let head = [off(tip, way, -0.7, -0.5), tip, off(tip, way, -0.7, 0.5)].map(q);
    let (red, a) = (hex(0xd01828), 0.7 * s.on(4.0, 4.6));
    fx.stain().stroke(&line, 0.2, 0.2, red, a).poly(&head, red, a);
}

// ---- PINK SLIP

/// The sheet: a dull pink, the back of it, and the grey of what somebody has written on it.
const PINK: Col = hex(0xf88cb6);
const PINK_HI: Col = hex(0xffd3e2);
const PENCILLED: Col = hex(0x75697f);
const CARDBOARD: Col = hex(0xe0a860);
const CARDBOARD_LO: Col = hex(0xa8713a);
const LEAF: Col = hex(0x35b04a);

/// Half its width and half its height, and how much of its lower right corner is folded over.
const SLIP: P = (1.75, 2.2);
const FOLD: f64 = 0.8;

/// The points of the sheet: its edge, without the corner that is folded; the corner; and what is written on it: six wavy lines,
/// the last one shorter. y goes down.
fn slip() -> (Vec<P>, [P; 3], Vec<Vec<P>>) {
    let (w, h) = SLIP;
    let side = |p: P, q: P| (0..8).map(move |i| along(p, q, f64::from(i) / 8.0));
    let (from, to) = ((w, h - FOLD), (w - FOLD, h));
    let edge = side((-w, -h), (w, -h))
        .chain(side((w, -h), from))
        .chain(side(from, to))
        .chain(side(to, (-w, h)))
        .chain(side((-w, h), (-w, -h)))
        .collect();
    let lines = (0..6)
        .map(|i| {
            let y = -1.6 + 0.58 * f64::from(i);
            let long = if i == 5 { 12 } else { 26 };
            (0..=long)
                .map(|j| f64::from(j) / 26.0)
                .map(|u| (lerp(-1.32, 1.32, u), y + 0.13 * sin(TAU * 5.5 * u + 1.3 * f64::from(i))))
                .collect()
        })
        .collect();
    (edge, [from, to, (w - FOLD - 0.05, h - FOLD - 0.05)], lines)
}

/// The sheet at `at`, `roll`ed, `k` of its size: thin, and a little wavy; it bends by `bend` along its height.
fn sheet(fx: &mut Fx, at: P3, roll: f64, k: f64, bend: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let waved = |pts: &[P]| -> Vec<P> {
        (pts.iter())
            .map(|&(x, y)| {
                let v = y / SLIP.1;
                (
                    x + bend * (1.0 - v * v) + 0.07 * sin(2.1 * y),
                    -y + 0.09 * sin(1.9 * x + 0.6) + 0.12 * bend * x,
                )
            })
            .collect()
    };
    let (edge, corner, lines) = slip();
    plate(&mut t, &waved(&edge), PINK);
    for line in lines {
        t.taper(&waved(&line), 0.045, 0.045, PENCILLED).flat();
    }
    plate(&mut t, &waved(&corner), PINK_HI);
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

/// The new ball: small, shiny, and at home at once: it leans back.
#[allow(clippy::too_many_arguments)] // where it is, how big, and how it looks
fn new_one(fx: &mut Fx, s: &Strike, p: &Prey, at: P, h: f64, r: f64, look: P, open: f64) {
    if r < 0.06 {
        return;
    }
    fx.ghost(1 - s.side, up(at, h), r, 1.0);
    p.eyes(look, open)
        .draw(fx, up(at, MID + 0.85), 1.1 * r, -0.16 * s.dir());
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

/// How big the sheet is; how it lies on the ball, with its upper edge under its eyes; and on the page in the end: where, how far
/// turned, how big.
const PAPER: f64 = 0.62;
const ON_YOU: P = (0.0, 1.78);
const LIES: (P, f64, f64) = ((-1.6, 3.7), 0.3, 0.5);
/// When it has slid down there; when the box stands round the ball; and when the ball hops home out of it.
const SLID: f64 = 1.3;
const BOXED: f64 = 1.5;
const HOME: f64 = 3.7;

/// How far the box has got: it shuffles off, a step on every half beat.
fn shuffled(b: f64) -> (f64, f64) {
    let steps = [(1.8, 1.6), (2.28, 1.5), (2.85, 0.4)];
    let mut out = (0.0, 0.0);
    for (from, far) in steps {
        let u = seg(b, from, from + 0.24);
        out.0 += far * eio(u);
        out.1 += bump(u);
    }
    out
}

/// LV3.
fn pink_slip(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    fx.no_ring();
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
    if b >= 0.0 && p.hit.is_some() {
        // under a sheet of paper the page breaks
        let life = 1.0 - s.on(3.0, 3.9);
        fx.cracks(c, 4.2, 11, eo(seg(s.now, 0.0, 0.1)), life, s.seed);
        fx.dust((c.0, c.1 + 0.4), 2.9, seg(s.now, 0.0, 0.8), s.seed + 1);
    }
    let sheet_at = falling_sheet(fx, s, c);
    if p.plays(b) {
        // (it is not worth the box if it bursts so soon)
        let packs = p.gone.is_none_or(|g| g > 1.6);
        let flat = eo(s.on(-0.05, 0.0)) * (1.0 - pop(s.on(SLID - 0.2, SLID)));
        let boxed = packs && b > BOXED - 0.3;
        let (gone, step) = shuffled(b);
        let home = eio(s.on(HOME, 3.98));
        let rises = eo(s.on(BOXED - 0.3, BOXED));
        let floor = (c.0 + d * gone, c.1 + 1.25 + 5.0 * (1.0 - rises) - 0.25 * step);
        let mut body = Pose {
            squash: -0.42 * flat,
            off: (0.04 * flat * sin(70.0 * s.t), 0.22 * flat),
            size: 1.0 + 0.16 * flat,
            way: PI / 2.0,
            ..Pose::REST
        };
        if boxed {
            let in_it = (d * gone, -0.2 * rises - 0.25 * step);
            body.off = along(in_it, (0.0, 0.0), home);
            body.off.1 -= 1.8 * bump(home) + 0.35 * bump(s.on(BOXED - 0.15, BOXED + 0.2));
            body.lift = 1.5 * bump(home);
            box_back(fx, floor, BOX);
            its_things(fx, floor, BOX, d, 0.06 * sin(5.0 * s.t) - 0.22 * d * step);
        }
        let blink = 1.0 - bump(s.on(0.6, 0.75));
        let (look, open, wide) = if b < -0.4 {
            (looks(c, sheet_at), 1.0, 1.05)
        } else if b < 0.5 {
            ((0.0, 0.0), 1.0, 1.3)
        } else if b < SLID {
            ((0.0, -0.9), blink, 1.2)
        } else if b < BOXED {
            ((-0.3 * d, -0.8), 0.9, 1.0)
        } else if b < 1.8 {
            ((0.0, 0.0), 0.65, 1.0)
        } else if b < 2.5 {
            ((0.6 * d, 0.1), 0.6, 1.0)
        } else if b < 3.3 {
            ((-0.95 * d, 0.0), 1.0, 1.2)
        } else {
            ((0.0, -0.1), 0.6, 1.0)
        };
        p.act(
            fx,
            body,
            (b > -3.0).then(|| Eyes {
                wide,
                ..p.eyes(look, open)
            }),
        );
        if boxed {
            box_front(fx, floor, BOX);
        }
        // the new one on its mat, until it comes home
        if packs && b > NEW - 0.1 && b < 3.98 {
            let r = 0.74 * pop(s.on(NEW - 0.1, NEW + 0.1)) * (1.0 - ei(s.on(HOME + 0.08, 3.95)));
            let at = (c.0, c.1 + 0.15 - 0.12 * bump(s.on(3.0, 3.2)));
            let (look, open) = if b < 3.35 {
                ((0.0, 0.0), 0.75)
            } else {
                ((0.95 * d, 0.0), 0.9)
            };
            new_one(fx, s, &p, at, MID + 0.4, r, look, open);
            twinkle(
                fx,
                up((at.0 - 0.5, at.1 - 0.55), MID + 1.0),
                bump(s.on(NEW, NEW + 0.45)) + 0.8 * bump(s.on(3.0, 3.3)),
            );
        }
    } else if let Some(v) = p.alone(b).filter(|_| p.hit.is_some() && !p.domed) {
        // the new one sits there already; and has the plant (one that bursts late leaves less time for that)
        let v = if p.gone.is_some_and(|g| g > 0.6) { 1.35 * v } else { v };
        let r = 0.74 * pop(seg(v, 0.62, 0.8)) * (1.0 - ei(s.on(3.7, 4.0)));
        let at = (c.0, c.1 + 0.15 - 0.2 * bump(seg(v, 1.48, 1.7)));
        let comes = seg(v, 1.1, 1.5);
        let foot = along((c.0 - 5.0 * d, c.1 + 2.4), (c.0 - 1.95 * d, c.1 + 1.2), comes);
        let foot = (foot.0, foot.1 - 1.6 * bump(comes));
        let look = if v < 1.1 {
            (0.0, 0.0)
        } else if v < 1.9 {
            (-0.95 * d, 0.1)
        } else {
            (0.0, 0.0)
        };
        let open = if v < 1.1 {
            0.75
        } else if v < 1.9 {
            1.0
        } else {
            0.6
        };
        new_one(fx, s, &p, at, MID + 0.8, r, look, open);
        twinkle(
            fx,
            up((at.0 + 0.5 * d, at.1 - 0.55), MID + 1.0),
            bump(seg(v, 0.75, 1.15)),
        );
        if comes > 0.0 && b < 4.0 {
            let k = 1.0 - ei(s.on(3.7, 4.0));
            plant(
                fx,
                up(foot, MID + 0.9),
                0.95 * k,
                0.5 * d * (1.0 - comes) + 0.25 * d * ring((v - 1.5) * s.beat, 3.0, 0.7) * f64::from(v > 1.5),
            );
        }
    }
}

/// How big the box is, and when the new one sits on the mat.
const BOX: f64 = 0.88;
const NEW: f64 = 2.5;

/// The sheet: left, right, left, right, slower than anything ever fell; over the ball it lies down on it, up to its eyes; and
/// slides off it. Says where it is.
fn falling_sheet(fx: &mut Fx, s: &Strike, c: P) -> P {
    let (b, d) = (s.b, s.dir());
    let rest = (c.0 + d * ON_YOU.0, c.1 + ON_YOU.1);
    if b < 0.0 {
        let u = s.on(-4.0, -0.25);
        // (at each beat it is at the end of a swing, and highest there)
        let swing = -cos(PI * b);
        let wide = lerp(2.4, 1.0, u);
        let at = (
            c.0 + d * wide * swing,
            lerp(c.1 - 4.7, c.1 - 2.55, u) + 0.6 * bump((b + 4.0).fract()),
        );
        let lands = ei(s.on(-0.35, 0.0));
        let at = along(at, rest, lands);
        let tilt = 0.4 * d * cos(PI * b) * (1.0 - lands);
        let bend = (0.45 * swing * d + 0.08 * sin(3.0 * s.t)) * (1.0 - lands);
        let h = MID + 0.8 + 3.0 * (1.0 - u);
        sheet(fx, up(at, h), tilt, PAPER, bend);
        return at;
    }
    let u = eio(s.on(0.85, SLID));
    let to = (c.0 + d * LIES.0.0, c.1 + LIES.0.1);
    let at = along(rest, to, u);
    if b < SLID {
        sheet(
            fx,
            up(at, lerp(MID + 0.8, 0.1, ei(u))),
            -d * LIES.1 * u,
            lerp(PAPER, LIES.2, u),
            0.4 * d * bump(u) + 0.05 * sin(3.0 * s.t) * (1.0 - u),
        );
    }
    at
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
    let on = |pts: &[P], k: f64| -> Vec<P> {
        (pts.iter())
            .map(|q| off(mid, -d * LIES.1, k * LIES.2 * q.0, k * LIES.2 * q.1))
            .collect()
    };
    let (edge, corner, lines) = slip();
    let mut paper = fx.paper();
    paper.poly(&on(&edge, 1.07), INK, 1.0).poly(&on(&edge, 1.0), PINK, 1.0);
    for line in &lines {
        paper.stroke(&on(line, 1.0), 0.07, 0.07, PENCILLED, 1.0);
    }
    paper.poly(&on(&corner, 1.0), PINK_HI, 1.0).stroke(
        &on(&[corner[0], corner[2], corner[1], corner[0]], 1.0),
        0.06,
        0.06,
        INK,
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

/// How big those are that hang in it, how far they are from each other, and how long their strings are.
const BEAD: f64 = 0.69;
const STEP: f64 = 1.35;
const STRING: f64 = 2.4;
/// How far from its mat a ball hangs that is alone in it, so that the whole toy hangs round the mat.
const ASIDE: f64 = 1.2;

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
        // (at least four hang in it)
        let mut row = vec![steel];
        let n = order.len();
        if n < 2 {
            row.push(steel);
        }
        // one that is alone in it hangs at the end, and flies; but one that is struck again soon, or is not to leave its place,
        // has one more behind it, that flies, and comes back
        let stays = |b: &Blow| b.shielded || (b.slot == 0 && b.popped) || (1..8).contains(&b.slot);
        let stays = n == 1 && s.blows.iter().any(|b| b.ball == order[0].0 && stays(b));
        if n < 2 && !stays {
            row.push(steel);
        }
        for (i, &(ball, at, struck)) in order.iter().enumerate() {
            if i > 0 && n < 3 {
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
        if n == 0 || stays {
            row.push(steel);
        }
        // it hangs where the first one that bursts is at home, or round the middle of them all
        let wide = STEP * (row.len() - 1) as f64;
        let burst = (row.iter().enumerate())
            .filter_map(|(i, h)| Some((i, h.ball?)))
            .filter(|(_, p)| p.gone.is_some() || n == 1)
            .min_by(|a, b| a.1.gone.unwrap_or(99.0).total_cmp(&b.1.gone.unwrap_or(99.0)));
        let from = match burst {
            Some((i, p)) => {
                let aside = if n == 1 && !stays { ASIDE } else { 0.0 };
                (p.c.0 + d * (aside - STEP * i as f64), p.c.1)
            }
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

    /// The last one of steel.
    fn last_steel(&self) -> Option<usize> {
        (0..self.row.len()).rev().find(|&i| self.row[i].ball.is_none())
    }

    /// The frame: one paperclip lying on its side, its two loops nearly as big as each other. `u` of its wire is there.
    fn frame(&self, fx: &mut Fx, u: f64) {
        let (x0, x1) = (-1.05, STEP * (self.row.len() - 1) as f64 + 1.5);
        let (top, foot) = (-STRING, 1.15);
        let g = 0.58;
        let r = 1.5;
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
        t.taper(&pts, 0.25, 0.25, INK)
            .flat()
            .taper(&pts, 0.17, 0.17, STEEL)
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
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(BEAD, BEAD));
    t.dot((0.0, 0.0), 1.0, INK)
        .flat()
        .dot((0.0, 0.0), 0.9, hex(0x6a7490))
        .flat()
        .dot((-0.06, 0.08), 0.8, STEEL)
        .flat()
        .oval((-0.05, -0.12), 0.66, 0.52, hex(0xa4aec6))
        .flat()
        .oval((-0.32, 0.42), 0.27, 0.17, WHITE)
        .flat();
    fx.tool(t);
}

/// The two strings from the frame at `hook` to what hangs at `at`.
fn strings(fx: &mut Fx, hook: P, at: P) {
    for x in [-0.32, 0.32] {
        fx.pipe(LOW + 0.3, &[((hook.0 + x, hook.1), 0.05), (at, 0.05)], WHITE, 0.0);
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
                .find(|&at| at > hit && at < 3.9)
        };
        let alone = toy.row.iter().find_map(|h| h.ball);
        let fate = match toy.row[last].ball {
            Some(p) if p.gone.is_some_and(|g| g <= hit) => Fate::Bursts,
            Some(p) => match again(&p) {
                Some(z) if dist(p.c, toy.rest(last)) > 0.5 => Fate::Home(z),
                Some(z) => Fate::Back(z),
                None => Fate::Back(BACK),
            },
            // (the one behind a ball that is struck again is what strikes it)
            None => Fate::Back(alone.as_ref().and_then(again).unwrap_or(BACK)),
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
            // drawn back, as far as the picture goes; held, and a little further; and let go
            a -= (DRAWN + 0.05 * eio(on(-1.2, -0.95))) * eio(on(-2.45, -1.95)) * (1.0 - ei(on(-0.42, 0.0)));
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

    /// From which beat on the last steel ball flies into the gap, and winds itself round the frame; one at the end of the row
    /// does it at once, from the knock.
    fn winds(&self, toy: &Toy) -> Option<f64> {
        self.empty.map(|g| {
            if toy.last_steel() == Some(toy.row.len() - 1) && g <= self.hit {
                g
            } else if matches!(self.fate, Fate::Back(_)) {
                g + 0.5
            } else {
                g + 0.2
            }
        })
    }
}

/// How far the first ball is drawn back.
const DRAWN: f64 = 0.6;

/// When the last one is back, if nothing else calls it.
const BACK: f64 = 2.5;

/// A steel ball flies into the gap where the last one hung and winds itself round the frame, `u` of the way: where it is, and
/// how often its strings go round.
fn winding(toy: &Toy, i: usize, u: f64) -> (P, P, f64) {
    let hook = toy.hook(i);
    let aside = if i + 1 == toy.row.len() { 0.0 } else { 1.7 };
    let bar = (hook.0 + toy.d * aside, hook.1 - 0.1);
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
                rim: polar(at, way, -BEAD),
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
            let next = toy.last_steel() == Some(i);
            if let Some(from) = swings.winds(&toy).filter(|&w| next && b >= w) {
                let w = s.on(from, from + 1.35);
                let (at, bar, round) = winding(&toy, i, w);
                let dizzy = 0.25 * ring(s.since(from + 1.35), 1.6, 1.2);
                let at = (at.0 + dizzy, at.1);
                fx.pipe(LOW + 0.3, &[(hook, 0.08), (bar, 0.08)], WHITE, 0.0);
                strings(fx, bar, at);
                let mut t = Tool::new(Place::facing(up(bar, LOW + 0.35), 0.0));
                for j in 0..4 {
                    let x = 0.15 * (f64::from(j) - 1.5);
                    if round > 0.5 * f64::from(j) + 0.2 {
                        t.taper(&[(x - 0.05, -0.27), (x + 0.05, 0.27)], 0.06, 0.06, WHITE);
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
                let l = 1.1 + 0.15 * ring(v * s.beat, 3.0, 0.8);
                let a = 0.5 * PI - 0.5 * d * ring(v * s.beat, 1.4, 1.5);
                for (x, more) in [(-0.32, 0.0), (0.32, 0.15)] {
                    let from = (hook.0 + x, hook.1);
                    let end = polar(from, a + 0.25 * x, l + more);
                    fx.pipe(LOW + 0.3, &[(from, 0.05), (end, 0.05)], WHITE, 0.0);
                }
            }
            continue;
        }
        // up into the toy with a hop; and home again, by itself or because it is let go
        let mut off_ = (at.0 - p.c.0, at.1 - p.c.1);
        let mut tied = true;
        let u = s.on(-3.4, -3.0);
        let mut size = lerp(1.0, BEAD, u);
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
            size = lerp(BEAD, 1.0, eio(home));
            // (its strings stretch that far, until the toy itself goes)
            tied = b < 4.0;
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
        let e = (b > -2.6 && b < 3.95).then_some(e);
        p.act(
            fx,
            Pose {
                off: off_,
                size,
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
    star: 0.75,
    jolt: 0.0,
    ..Hit::FULL
};
