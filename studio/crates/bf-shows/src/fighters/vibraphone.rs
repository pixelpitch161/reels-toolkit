//! VIBRAPHONE's show ([`Show`]): its four attacks as Bar Fight's page draws them. It fights in its sleep, a striped
//! nightcap on, and it sends everybody else to bed.
//!
//! Bedtime has three endings. You walk in your sleep, and three times into its mallet, which then opens like a gate; or
//! your mat is a bed, and it tucks you in tighter and tighter until you pop out at the top; or there is something under
//! that bed, blue, all fur, and more frightened than you, and it jumps in with you. Counting sheep: you are what they
//! jump over, and the third one is a wolf. Contagious: the notes yawn, you hold it back, and then a mouth as wide as you
//! are draws in the lines of the page, the next ball and the ones after it. Sweet dreams: a sheep as big as the picture
//! cannot sleep; it counts you, over a little fence, until it can, and then it turns over.

use super::parts::{CREAM, CREAM_LO, Eyes, STEEL, STEEL_LO};
use bf_barfight::HitKind;
use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, INK, Kept, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, Wants, hex, jagged, jolt, mix,
    thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(bedtime).hit(PLUMP),
    lv2: Act::new(counting_sheep)
        .marks(tracks)
        .hit(SPRINGY)
        .cold()
        .keeps(souvenirs),
    lv3: Act::new(contagious)
        .marks(fast_asleep)
        .hit(PLUMP)
        .cold()
        .keeps(souvenirs)
        .camera(Wants::Shooter((0.0, 0.0), 2.0), -4.0, -3.0),
    low: Act::new(sweet_dreams)
        .marks(patches)
        .hit(PLUMP)
        .keeps(souvenirs)
        .camera(Wants::Foes(3.6), -4.0, 3.6),
    wears: None,
};

/// How a sheep does that lands on somebody.
const SPRINGY: Hit = Hit {
    star: 0.7,
    jolt: 0.0,
    ..Hit::FULL
}
.in_col(hex(0xffe9a8));

/// Dust rolling off round `at`, `r` out, `u` of the way through (nothing before it starts).
fn puffs(fx: &mut Fx, at: P, r: f64, u: f64, seed: u64) {
    if u > 0.0 && u < 1.0 {
        fx.dust(at, r, u, seed);
    }
}

/// How soft things hit: the stars and the ball's own start are drawn here, for it is not on its mat.
const PLUMP: Hit = Hit {
    star: 0.0,
    light: 0.6,
    dust: 0.4,
    jolt: 0.0,
    ..Hit::FULL
};

/// The fighter's own stripes: its nightcap, its blankets; and the gold of its sand.
const TEAL: Col = hex(0x1d7f8c);
const ROSE: Col = hex(0xffb9ae);
const SAND: Col = hex(0xffd23c);
/// A bed's wood, and its shaded side.
const WOOD: Col = hex(0x9a5426);
const WOOD_LO: Col = hex(0x5a2c18);
const SHEET: Col = hex(0xc9d3ec);
/// What lives under a bed.
const FUR: Col = hex(0x3f7dff);
const FUR_LO: Col = hex(0x2347b8);
const FUR_HI: Col = hex(0x9cc4ff);
/// One that is cold.
const COLD: Col = hex(0x7cc4ff);

// ---- time, places, balls

/// A number that stands at each of `keys` (a beat and its value) and goes softly from one to the next.
fn keyed(b: f64, keys: &[(f64, f64)]) -> f64 {
    for w in keys.windows(2) {
        if b < w[1].0 {
            return lerp(w[0].1, w[1].1, eio(seg(b, w[0].0, w[1].0)));
        }
    }
    keys.last().map_or(0.0, |k| k.1)
}

/// A point that does.
fn moved(b: f64, keys: &[(f64, P)]) -> P {
    for w in keys.windows(2) {
        if b < w[1].0 {
            return along(w[0].1, w[1].1, eio(seg(b, w[0].0, w[1].0)));
        }
    }
    keys.last().map_or((0.0, 0.0), |k| k.1)
}

/// The page round a ball as its story is told: x away from the shooter, y up, in balls from the ball's middle.
#[derive(Clone, Copy)]
struct Round {
    c: P,
    dir: f64,
}

impl Round {
    fn at(&self, x: f64, y: f64) -> P {
        (self.c.0 + self.dir * x, self.c.1 - y)
    }

    /// The page's angle of the way that climbs by `deg` degrees from straight away from the shooter.
    fn way(&self, deg: f64) -> f64 {
        let a = deg.to_radians();
        angle((0.0, 0.0), (self.dir * cos(a), -sin(a)))
    }

    /// A pose's way off the ball's place.
    fn by(&self, x: f64, y: f64) -> P {
        (self.dir * x, -y)
    }
}

/// A ball that something happens to.
#[derive(Clone, Copy)]
struct You {
    /// Which ball (none where nothing was hit: the bare page).
    ball: Option<usize>,
    at: P,
    /// The colour of its lids.
    lid: Col,
    /// The beat its first blow lands on.
    due: f64,
    /// The beat it is gone from, if this turn bursts it or knocks it away.
    gone: Option<f64>,
    /// How far its rim is from its middle as the first blow comes: a dome's, if it stands under one.
    rim: f64,
}

impl You {
    /// Whether there is still a ball at the beat `b` (on the one it bursts only as the picture moves on).
    fn here(&self, b: f64) -> bool {
        self.ball.is_some() && self.gone.is_none_or(|g| b < g + 1e-6)
    }
}

/// Everybody that the turn strikes itself, in the order it does; the bare page where it strikes nobody.
fn struck(s: &Strike) -> Vec<You> {
    let mut all: Vec<You> = Vec::new();
    for b in s
        .blows
        .iter()
        .filter(|b| matches!(b.kind, HitKind::Own | HitKind::Jump))
    {
        if all.iter().any(|y| y.ball == Some(b.ball)) {
            continue;
        }
        let ends = s.blows.iter().find(|o| o.ball == b.ball && o.popped);
        all.push(You {
            ball: Some(b.ball),
            at: b.at,
            lid: mix(b.glass, INK, 0.38),
            due: 0.5 * b.slot as f64,
            gone: ends.map(|o| 0.5 * o.slot as f64),
            rim: if b.shielded { 1.85 } else { 1.0 },
        });
    }
    if all.is_empty() {
        all.push(You {
            ball: None,
            at: s.shots.first().map_or(s.to, |shot| shot.at(1.0).0),
            lid: INK,
            due: 0.0,
            gone: None,
            rim: 1.0,
        });
    }
    all
}

/// Where a ball is drawn in this frame, for what it wears.
#[derive(Clone, Copy)]
struct Body {
    at: P3,
    r: f64,
    roll: f64,
}

/// Poses `y` as `pose` says, with the start its blows give it, `k` as hard as usual. Returns where that puts it; nothing
/// once it is gone.
fn plays(fx: &mut Fx, s: &Strike, y: &You, k: f64, pose: Pose) -> Option<Body> {
    let ball = y.ball.filter(|_| y.here(s.b))?;
    let mut p = pose;
    for b in s.blows.iter().filter(|b| b.ball == ball && !b.shielded && b.now < 0.6) {
        if matches!(b.kind, HitKind::Own | HitKind::Jump) {
            let j = jolt(b, k);
            p.off = (p.off.0 + j.off.0, p.off.1 + j.off.1);
            p.roll += j.roll;
            p.size *= j.size;
            p.white = p.white.max(j.white);
        }
    }
    fx.pose(ball, p);
    Some(Body {
        at: up((y.at.0 + p.off.0, y.at.1 + p.off.1), MID + 0.3 + p.lift),
        r: p.size,
        roll: p.roll.to_radians(),
    })
}

/// A sleeper's breath at the beat `b`: 0 out, 1 in, once in two beats.
fn breath(b: f64) -> f64 {
    0.5 - 0.5 * cos(PI * b)
}

// ---- the nightcap, the lids, the mallet

/// Something soft sewn of stripes along its `spine` (its points and how wide it is there to each side): `n` stripes of
/// `cols` by turns.
fn sewn(t: &mut Tool, spine: &[(P, f64)], n: usize, cols: [Col; 2]) {
    let last = spine.len() - 1;
    let edge = |i: usize, side: f64| {
        let (p, q) = (spine[i.saturating_sub(1)].0, spine[(i + 1).min(last)].0);
        off(spine[i].0, angle(p, q), 0.0, side * spine[i].1)
    };
    let piece = |a: usize, b: usize| -> Vec<P> {
        let mut pts: Vec<P> = (a..=b).map(|i| edge(i, -1.0)).collect();
        pts.extend((a..=b).rev().map(|i| edge(i, 1.0)));
        pts
    };
    t.slab(&piece(0, last), cols[0]);
    for j in (1..n).step_by(2) {
        let (a, b) = (j * last / n, ((j + 1) * last / n).min(last));
        if b > a {
            t.slab(&piece(a, b), cols[1]).flat();
        }
    }
}

/// How a nightcap sits: the side its tail falls to (1 right), how high its tassel is blown (0 to 1), how big it is, and
/// its stripes.
#[derive(Clone, Copy)]
struct Cap {
    side: f64,
    puff: f64,
    k: f64,
    cols: [Col; 2],
}

impl Cap {
    /// The fighter's, its tail to `side`, asleep at the beat `b`.
    fn on(side: f64, b: f64) -> Cap {
        Cap {
            side,
            puff: breath(b),
            k: 1.0,
            cols: [TEAL, ROSE],
        }
    }

    /// Draws it on a ball that is `body`.
    fn draw(&self, fx: &mut Fx, body: Body) {
        let k = body.r * self.k;
        if k < 0.05 {
            return;
        }
        let mut t = Tool::new(Place::facing(body.at, body.roll).scaled(self.side * k, k));
        self.sew(&mut t, (0.0, 0.0), 1.0);
        fx.tool(t);
    }

    /// Sews it to a head on `t`'s own page: the head's middle `c`, `r` in radius.
    fn sew(&self, t: &mut Tool, c: P, r: f64) {
        let to = |x: f64, y: f64| (c.0 + r * x, c.1 + r * y);
        let u = self.puff;
        let line = [
            to(0.0, 0.62),
            to(0.0, 1.05),
            to(0.2, 1.5),
            to(0.72, lerp(1.72, 1.95, u)),
            to(1.28, lerp(1.4, 2.12, u)),
            to(1.62, lerp(0.72, 2.3, u)),
        ];
        let pts = smooth(&line, 5);
        let n = pts.len() as f64 - 1.0;
        let spine: Vec<(P, f64)> = (pts.iter().enumerate())
            .map(|(i, &p)| (p, r * lerp(0.84, 0.13, eo(i as f64 / n) * 0.5 + 0.5 * i as f64 / n)))
            .collect();
        sewn(t, &spine, 9, self.cols);
        let tip = pts[pts.len() - 1];
        t.dot(tip, 0.33 * r, CREAM);
        t.taper(
            &[to(-0.84, 0.56), to(0.0, 0.8), to(0.84, 0.56)],
            0.2 * r,
            0.2 * r,
            CREAM,
        );
    }
}

/// Lids shut, on a ball that is `body`.
fn asleep(fx: &mut Fx, body: Body, lid: Col) {
    lids(fx, body, lid, 0.0, (0.0, 0.0), 1.0);
}

/// Eyes `open` so far, looking to `look` (right, up), `wide` with fright.
fn lids(fx: &mut Fx, body: Body, lid: Col, open: f64, look: P, wide: f64) {
    let eyes = Eyes {
        open,
        wide,
        ..Eyes::to(look, lid)
    };
    eyes.draw(fx, body.at, body.r, body.roll);
}

/// Its mallet: a head of cream wool at `head`, its steel stick behind it, pointing at `way`; `k` big, the wool pressed in
/// by `dent` where it touches.
fn mallet(fx: &mut Fx, head: P3, way: f64, k: f64, dent: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(head, way).scaled(k, k));
    t.rod((-3.5, 0.0), (-0.5, 0.0), 0.14, STEEL)
        .metal()
        .rod((-3.5, 0.0), (-3.1, 0.0), 0.2, STEEL_LO)
        .rod((-1.0, 0.0), (-0.7, 0.0), 0.24, STEEL_LO);
    let (rx, ry) = (0.92 * (1.0 - 0.3 * dent), 0.92 * (1.0 + 0.16 * dent));
    let c = (0.0, 0.0);
    t.oval(c, rx, ry, CREAM);
    let yarn = mix(CREAM_LO, hex(0x8a5a3c), 0.45);
    // wound one way, and over that the other
    for (a, d) in [(0.62, 0.5), (0.7, 0.05), (0.62, -0.4)] {
        let pts: Vec<P> = (0..=6)
            .map(|i| {
                let u = f64::from(i) / 6.0 * 2.0 - 1.0;
                (rx * (a * u + 0.1), ry * (d + 0.34 * (1.0 - u * u) - 0.45 * u))
            })
            .collect();
        t.taper(&pts, 0.055, 0.055, yarn).flat();
    }
    for d in [-0.12, -0.5] {
        let pts: Vec<P> = (0..=5)
            .map(|i| {
                let u = f64::from(i) / 5.0;
                (rx * (d + 0.35 * u - 0.2), ry * (-0.75 + 0.75 * u + 0.1 * d))
            })
            .collect();
        t.taper(&pts, 0.055, 0.055, yarn).flat();
    }
    fx.tool(t);
}

/// The shooter: it does all this in its sleep. Its cap comes on at -4, and it nods on each of `nods`.
fn sleeper(fx: &mut Fx, s: &Strike, nods: &[f64]) {
    let nod: f64 = nods.iter().map(|&n| fade(s.since(n), 0.3)).fold(0.0, f64::max);
    let away = 1.0 - s.on(3.6, 4.0);
    let deep = breath(s.b);
    let pose = Pose {
        off: (0.0, 0.16 * nod),
        size: 1.0 + 0.05 * deep * away,
        squash: -0.16 * nod,
        way: PI / 2.0,
        roll: 9.0 * s.dir() * nod,
        ..Pose::REST
    };
    fx.pose(s.who, pose);
    let body = Body {
        at: up((s.me.0 + pose.off.0, s.me.1 + pose.off.1), MID + 0.3),
        r: pose.size,
        roll: pose.roll.to_radians(),
    };
    if away > 0.05 {
        asleep(fx, body, mix(s.dark, INK, 0.2));
        let mut cap = Cap::on(-s.dir(), s.b);
        cap.k = pop(s.on(-4.0, -3.7)).max(0.0) * away;
        cap.draw(fx, body);
    }
}

/// Golden grains, each at its place and with its size.
fn grains(fx: &mut Fx, h: f64, all: impl Iterator<Item = (P, f64)>) {
    let mut t = Tool::new(Place::page(h));
    for (p, r) in all.filter(|&(_, r)| r > 0.04) {
        t.dot(p, r, SAND);
    }
    fx.tool(t);
}

/// Its sand: it is thrown from the shooter at -3.5, it is over the ball at `c` on -3, and it trickles down on it.
fn sand(fx: &mut Fx, s: &Strike, c: P) {
    let from = (s.me.0, s.me.1 - 1.3);
    let over = (c.0, c.1 - 2.3);
    let mid = ((from.0 + over.0) / 2.0, from.1.min(over.1) - 2.0);
    let way = curve(from, mid, over, 18);
    let one = |i: u64| {
        let late = 0.42 * rnd(s.seed, i);
        let u = seg(s.b, -3.6 + late, -3.12 + late);
        let r = 0.13 + 0.1 * rnd(s.seed, 30 + i);
        if u <= 0.0 {
            return ((0.0, 0.0), 0.0);
        }
        let (p, _) = along_path(&way, u);
        let wide = 0.35 + 0.75 * u;
        let falls = seg(s.b, -3.12 + late, -2.62 + late);
        let p = (
            p.0 + wide * rnd2(s.seed, 60 + i),
            p.1 + 0.5 * wide * rnd2(s.seed, 90 + i) + 3.1 * falls * falls,
        );
        (p, r * (1.0 - seg(falls, 0.75, 1.0)))
    };
    grains(fx, MID + 1.0, (0..22).map(one));
}

// ---- the ordinary attack: bedtime

/// Bedtime: three ways to send somebody to sleep.
fn bedtime(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    fx.no_ring();
    let y = struck(s)[0];
    match s.nth % 3 {
        0 => sleepwalk(fx, s, &y),
        1 => tucked_in(fx, s, &y),
        _ => under_the_bed(fx, s, &y),
    }
}

/// A soft star where wool meets glass at `at`, at the beat `b`, `r` big.
fn plop(fx: &mut Fx, s: &Strike, at: P, b: f64, r: f64) {
    let age = if b == 0.0 { s.now } else { s.since(b) };
    fx.star(up(at, LOW), r, SAND, age, s.seed + (b * 8.0) as u64);
}

/// The mallet hopping on its stick from the shooter to its place `to` (its head there), where it stands from the beat
/// `there` on.
fn hops_over(s: &Strike, to: P, there: f64) -> (P, f64) {
    let from = (s.me.0 + 0.4 * s.dir(), s.me.1 - 2.6);
    let go = there - 2.0;
    if s.b >= there {
        return (to, 0.0);
    }
    let u = s.on(go, there);
    let hop = bump((4.0 * u).fract());
    let p = along(from, to, u);
    let rise = eo(s.on(-4.0, -3.7));
    (
        (p.0, p.1 - 1.3 * hop + 2.2 * (1.0 - rise)),
        if u > 0.0 { hop } else { 0.0 },
    )
}

/// The first ending. Asleep, you walk off your mat; the mallet stands in your way, and you walk into it three times. Then
/// it steps aside, and you lie down beside your mat.
fn sleepwalk(fx: &mut Fx, s: &Strike, y: &You) {
    let b = s.b;
    let r = Round { c: y.at, dir: s.dir() };
    sleeper(fx, s, &[-3.5]);
    // the mallet: a bollard. It bends as it is run into, and at 3 it opens like a gate
    let stop = -1.15;
    let head_x = stop - y.rim - 0.78;
    let bent = |at: f64, k: f64| {
        if b >= at {
            k * ring(s.since(at + 0.1), 1.5, 0.7).max(-1.0)
        } else {
            0.0
        }
    };
    let gone = y.gone;
    let aside = gone.map_or(3.0, |g| g + 0.9);
    let opens = s.on(aside, aside + 0.3);
    let (head, hop) = hops_over(s, r.at(head_x, 0.12), -0.8);
    let pressed = gone.is_none_or(|g| g > 2.0) && (2.0..3.0).contains(&b);
    let lean = bent(0.0, -9.0) + bent(1.0, -9.0) + if pressed { 0.0 } else { bent(2.0, 0.0) };
    let leans = if pressed {
        12.0 * (1.0 - fade(s.since(2.0), 0.15))
    } else {
        0.0
    };
    let gate = 66.0 * pop(opens);
    let dent = [0.0, 1.0, 2.0]
        .iter()
        .filter(|&&at| gone.is_none_or(|g| g >= at))
        .map(|&at| f64::from(b >= at) * fade(s.since(at + 0.1), 0.3))
        .fold(if pressed { 0.8 } else { 0.0 }, f64::max);
    if b < 4.5 {
        let way = r.way(90.0 + lean + leans + gate + 6.0 * hop);
        // (it turns about its foot, which makes room with a small hop)
        let foot = (head.0, head.1 + 3.5 + 0.7 * eio(opens) - 0.5 * bump(opens));
        let head = polar(foot, way, 3.5);
        mallet(fx, up(head, MID + 0.4), way, 1.0 - s.on(4.0, 4.4), dent);
        puffs(fx, (foot.0, foot.1), 0.9, s.on(-0.8, -0.1), s.seed + 4);
    }
    sand(fx, s, y.at);
    for (at, k) in [(0.0, 1.5), (1.0, 1.5), (2.0, 2.3)] {
        if gone.is_none_or(|g| g >= at) {
            plop(fx, s, r.at(stop - y.rim + 0.1, 0.1), at, k);
        }
    }
    // you: a step on every half beat, a run-up for the last one
    let run = -1.3 + 2.5 * (1.0 - ei(seg(b, 1.62, 2.0)));
    let x = if (1.62..2.0).contains(&b) {
        run
    } else {
        keyed(
            b,
            &[
                (-2.25, 0.0),
                (0.0, stop),
                (0.14, stop),
                (0.46, -0.15),
                (0.55, -0.15),
                (1.0, stop),
                (1.12, stop),
                (1.5, 1.2),
                (2.0, 1.2),
                (2.0, -1.3),
                (3.08, -1.3),
                (3.45, -3.9),
                (4.05, -3.9),
                (4.42, 0.0),
            ],
        )
    };
    let walks = (-2.25..0.0).contains(&b) || (0.55..1.0).contains(&b) || (3.08..3.4).contains(&b);
    let step = if walks { sin(TAU * b) } else { 0.0 };
    let nods = eio(s.on(-3.0, -2.6)) * (1.0 - s.on(-2.5, -2.2));
    let lies = eio(s.on(3.32, 3.52)) * (1.0 - s.on(4.0, 4.3));
    let hits = |at: f64| f64::from(b >= at) * fade(s.since(at + 0.12), 0.2);
    let flat = hits(0.0)
        .max(hits(1.0))
        .max(if (2.0..3.1).contains(&b) { 1.0 } else { 0.0 });
    let pose = Pose {
        off: r.by(x, 0.22 * step.abs() - 0.12 * nods - 0.35 * lies),
        roll: s.dir() * (8.0 * step - 14.0 * nods - 84.0 * lies - 10.0 * flat),
        squash: -0.2 * flat,
        way: 0.0,
        ..Pose::REST
    };
    if let Some(body) = plays(fx, s, y, 0.5, pose) {
        let shut = s.on(-3.0, -2.7);
        if shut > 0.0 && b < 4.3 {
            lids(fx, body, y.lid, 1.0 - shut, (0.0, -0.5), 1.0);
            let mut cap = Cap::on(s.dir(), b);
            cap.k = pop(s.on(-2.9, -2.6)) * (1.0 - s.on(4.05, 4.3));
            cap.puff = (cap.puff + 0.5 * flat).min(1.0);
            cap.draw(fx, body);
        }
    } else if let Some(g) = gone {
        // nobody in it: the cap falls, thinks, and walks on alone
        let x = stop - 4.6 * eio(s.on(g + 0.6, g + 2.6));
        let step = if (g + 0.6..g + 2.6).contains(&b) {
            sin(TAU * b)
        } else {
            0.0
        };
        let y0 = lerp(0.5, -0.9, ei(s.on(g + 0.1, g + 0.5)));
        let mut cap = Cap::on(s.dir(), b);
        cap.k = 1.0 - s.on(4.0, 4.4);
        cap.draw(
            fx,
            Body {
                at: up(r.at(x, y0 + 0.3 * step.abs() - 0.6), MID + 0.3),
                r: 1.0,
                roll: s.dir() * 0.16 * step,
            },
        );
    }
}

// ---- a bed, from above

/// A bed seen from above, the ball's place on its pillow.
#[derive(Clone, Copy)]
struct Bed {
    r: Round,
    /// How big it is (it unfolds out of the mat), how far to each side it reaches, how far it is thrown up and turned
    /// (radians), and how far its legs have gone (0 to 1).
    k: f64,
    half: f64,
    up: f64,
    roll: f64,
    broken: f64,
}

/// How far below the pillow's middle the bed ends.
const FOOT: f64 = -3.5;

impl Bed {
    fn place(&self, h: f64) -> Place {
        let k = self.k * (1.0 + 0.07 * self.up - 0.05 * self.broken);
        let at = (self.r.c.0, self.r.c.1 - 0.35 * self.up);
        Place::facing(up(at, h), self.roll).scaled(self.r.dir * k, k)
    }

    /// The wood, the sheet and the pillow: under the ball.
    fn draw(&self, fx: &mut Fx) {
        let w = self.half;
        let mut t = Tool::new(self.place(LOW));
        // its legs: knobs at the corners; and the four of them out from under it
        for (x, y) in [(-1.0, 1.5), (1.0, 1.5), (-1.0, FOOT), (1.0, FOOT)] {
            let out = self.broken;
            let c = (x * (w + 0.1), y);
            if out > 0.0 {
                let an = angle((0.0, -1.0), c);
                let p = polar(c, an, 0.9 * out);
                t.rod(p, polar(p, an, 0.75), 0.24, WOOD);
                t.dot(polar(p, an, 0.75), 0.24, hex(0xe0a868)).flat();
            } else {
                t.dot(c, 0.36, WOOD);
            }
        }
        t.bar(-w - 0.1, FOOT - 0.18, w + 0.1, 1.5, WOOD_LO)
            .bar(-w + 0.12, FOOT + 0.1, w - 0.12, 1.3, SHEET)
            .bar(-w - 0.2, 1.28, w + 0.2, 1.86, WOOD)
            .bar(-w - 0.2, FOOT - 0.36, w + 0.2, FOOT + 0.02, WOOD);
        let (a, b) = (w - 0.42, 0.95);
        let plump: Vec<P> = (0..24)
            .map(|i| {
                let an = f64::from(i) * TAU / 24.0;
                let q = |v: f64| v.signum() * v.abs().sqrt();
                (a * q(cos(an)), 0.24 + b * q(sin(an)))
            })
            .collect();
        fx.tool(t);
        // (its own line of ink goes round the pillow)
        let mut t = Tool::new(self.place(LOW));
        t.slab(&plump, WHITE);
        fx.tool(t);
    }
}

/// How a blanket lies on a bed: how far it reaches to the left and the right, how high up, whether a ball bulges it (its
/// radius there), and how far one corner is turned back for somebody to get in (0 to 1).
#[derive(Clone, Copy)]
struct Blanket {
    left: f64,
    right: f64,
    top: f64,
    bulge: f64,
    open: f64,
}

impl Blanket {
    fn draw(&self, fx: &mut Fx, bed: &Bed, h: f64) {
        let low = FOOT + 0.22;
        if self.top < low + 0.3 {
            return;
        }
        let mut t = Tool::new(bed.place(h));
        // (tight as it may be, whoever is in there needs room)
        let swell = |y: f64| {
            let in_ = 1.0 - (y / 1.35) * (y / 1.35);
            if self.bulge > 0.0 && in_ > 0.0 {
                self.bulge * in_.sqrt()
            } else {
                0.0
            }
        };
        let (l, r) = (|y: f64| -self.left.max(swell(y)), |y: f64| self.right.max(swell(y)));
        let rows = 18;
        let row = |i: i32| lerp(low, self.top, f64::from(i) / f64::from(rows));
        let piece = |a: i32, b: i32| -> Vec<P> {
            let mut pts: Vec<P> = (a..=b).map(|i| (l(row(i)), row(i))).collect();
            pts.extend((a..=b).rev().map(|i| (r(row(i)), row(i))));
            pts
        };
        t.slab(&piece(0, rows), TEAL);
        for i in (0..rows).step_by(6) {
            t.slab(&piece(i + 3, (i + 6).min(rows)), ROSE).flat();
        }
        // the creases of what is drawn too tight
        let tight = 1.0 - seg(self.left + self.right, 1.95, 2.8);
        if tight > 0.05 {
            for (i, y) in [-0.95, -1.55, -2.15, -2.75].iter().enumerate() {
                let (a, b) = (l(*y), r(*y));
                let (from, to) = if i % 2 == 0 {
                    (a, lerp(a, b, 0.62))
                } else {
                    (b, lerp(b, a, 0.62))
                };
                let mid = (0.5 * (from + to), y - 0.05);
                t.taper(
                    &[(from, y + 0.2), mid, (to, y - 0.16)],
                    0.085 * tight,
                    0.03,
                    hex(0x0d4650),
                )
                .flat();
            }
        }
        // the sheet folded over its edge
        let e = self.top;
        t.slab(
            &[
                (l(e) - 0.05, e - 0.3),
                (r(e) + 0.05, e - 0.3),
                (r(e) + 0.05, e + 0.18),
                (l(e) - 0.05, e + 0.18),
            ],
            WHITE,
        );
        if self.open > 0.02 {
            // turned back: the white underside, and the sheet where one may lie
            let (x, y) = (r(e) + 0.06, e + 0.2);
            let (dx, dy) = (2.4 * self.open, 2.2 * self.open);
            t.slab(&[(x, y), (x, y - dy), (x - dx, y)], WHITE).flat();
            t.slab(
                &[
                    (x, y - dy),
                    (x - dx, y),
                    (x - dx, y - 0.72 * dy),
                    (x - 0.6 * dx, y - dy),
                ],
                ROSE,
            );
        }
        fx.tool(t);
    }
}

/// The second ending. Your mat is a small bed, and the mallet tucks you in: left, right, a bit tighter, and out you pop.
/// It holds the blanket open for you again.
fn tucked_in(fx: &mut Fx, s: &Strike, y: &You) {
    let b = s.b;
    let r = Round { c: y.at, dir: s.dir() };
    sleeper(fx, s, &[-4.0]);
    if let Some(ball) = y.ball.filter(|_| b < 4.2) {
        fx.no_mat(ball);
    }
    let gone = y.gone;
    let here = y.here(b);
    let out = b >= 1.92 && here;
    let bed = Bed {
        r,
        k: pop(s.on(-3.9, -3.4)) * (1.0 - ei(s.on(4.0, 4.4))),
        half: 1.95,
        up: 0.0,
        roll: 0.0,
        broken: 0.0,
    };
    if bed.k < 0.05 {
        return;
    }
    bed.draw(fx);
    // you
    let peeps = s.on(1.4, 1.5);
    let flight = s.on(1.92, 2.7);
    let off = if out {
        let p = along_path(&curve((0.0, 0.3), (0.6, 6.6), (3.35, -0.5), 18), flight).0;
        let back = eio(s.on(4.0, 4.4));
        r.by(p.0 * (1.0 - back), (p.1 + 0.35 * bump(s.on(2.7, 2.95))) * (1.0 - back))
    } else {
        r.by(0.0, 0.12 * seg(b, 1.0, 1.5) + 0.22 * peeps)
    };
    let tremble = if (1.5..1.92).contains(&b) {
        0.05 * sin(s.t * 70.0)
    } else {
        0.0
    };
    let pose = Pose {
        off: (off.0 + tremble, off.1),
        lift: if out { 2.6 * bump(flight) } else { 0.0 },
        size: 1.0 + 0.1 * seg(b, 1.0, 1.5) * f64::from(!out),
        squash: if out {
            0.45 * (1.0 - s.on(2.0, 2.4)) - 0.2 * fade(s.since(2.7), 0.2)
        } else {
            0.16 * peeps + 0.05 * s.on(0.9, 1.1)
        },
        way: PI / 2.0,
        roll: if out { s.dir() * 360.0 * flight } else { 0.0 },
        ..Pose::REST
    };
    let cap = |fx: &mut Fx, body: Body, k: f64| {
        let mut cap = Cap::on(s.dir(), b);
        cap.k = k;
        cap.draw(fx, body);
    };
    if let Some(body) = plays(fx, s, y, 0.35, pose) {
        if b < -3.6 {
        } else if out {
            let calm = s.on(2.7, 2.9);
            let look = (-s.dir() * calm, 0.0);
            lids(fx, body, y.lid, lerp(1.0, 0.55, calm), look, lerp(1.3, 1.0, calm));
            cap(fx, body, 1.0 - s.on(4.0, 4.3));
        } else {
            let open = if b < 1.4 { 1.0 - s.on(-3.6, -3.2) } else { peeps };
            lids(fx, body, y.lid, open, (0.0, 0.2), 1.0 + 0.3 * peeps);
            cap(fx, body, pop(s.on(-3.6, -3.3)));
        }
    } else if let Some(g) = gone {
        // the cap is left: on the pillow, or up in the air alone if it was the squeeze that did it
        let u = if g < 1.9 { 1.0 } else { eio(s.on(2.0, 2.95)) };
        let p = along_path(&curve((0.0, 0.2), (0.5, 7.2), (0.0, -0.5), 18), u).0;
        cap(
            fx,
            Body {
                at: up(r.at(p.0, p.1), MID + 0.3 + 2.0 * bump(u)),
                r: 1.0,
                roll: s.dir() * TAU * u,
            },
            1.0 - s.on(4.0, 4.3),
        );
    }
    // the blanket: laid on from the foot, and tucked in under one side and the other
    let lies = eio(s.on(-2.1, -1.65));
    let tight = 0.22 * s.on(1.4, 1.5);
    let (wide, close) = (1.78, 1.08);
    // (and smooth again, as if nobody had ever lain there)
    let sprung = eio(s.on(2.0, 2.3)) * f64::from(gone.is_none());
    Blanket {
        left: lerp(lerp(wide, close, ei(s.on(-0.2, 0.0))) - tight, wide, sprung),
        right: lerp(lerp(wide, close, ei(s.on(0.8, 1.0))) - tight, wide, sprung),
        top: lerp(FOOT, -0.42, lies),
        bulge: if here && !out { 1.12 } else { 0.0 },
        open: 0.85 * pop(s.on(2.72, 3.0)) * f64::from(gone.is_none()),
    }
    .draw(fx, &bed, MID + 0.6);
    fx.scraps(
        up(r.at(0.0, 0.5), MID + 1.0),
        s.since(2.0),
        1.0,
        5,
        4.0,
        WHITE,
        s.seed + 7,
    );
    // the mallet, all care
    let from = (s.dir() * (s.me.0 - y.at.0), y.at.1 - s.me.1);
    let keys: [(f64, P); 19] = [
        (-4.0, (from.0, from.1 + 1.0)),
        (-3.7, (from.0, from.1 + 2.6)),
        (-3.0, (from.0, from.1 + 2.6)),
        (-2.3, (-2.3, -3.2)),
        (-2.1, (-2.3, -3.2)),
        (-1.65, (-2.3, -0.5)),
        (-1.4, (-2.3, -0.5)),
        (-0.8, (-3.5, -1.9)),
        (-0.25, (-3.8, -1.9)),
        (0.0, (-1.9, -1.9)),
        (0.2, (-1.9, -1.9)),
        (0.5, (-1.6, -4.7)),
        (0.7, (2.4, -4.7)),
        (0.85, (3.2, -1.9)),
        (1.0, (1.9, -1.9)),
        (1.2, (1.9, -1.9)),
        (1.4, (0.0, -4.75)),
        (1.5, (0.0, -4.3)),
        (1.85, (0.0, -4.5)),
    ];
    let mut p = moved(b, &keys);
    let mut deg = keyed(
        b,
        &[
            (-3.0, 90.0),
            (-2.3, 45.0),
            (-0.8, 10.0),
            (0.2, 5.0),
            (0.6, 90.0),
            (0.85, 175.0),
            (1.2, 175.0),
            (1.4, 90.0),
            (2.3, 90.0),
            (2.7, 100.0),
            (3.0, 78.0),
        ],
    );
    if b >= 1.85 {
        // the last push from below, and round to the side to lift the blanket's corner
        p = moved(
            b,
            &[
                (1.85, (0.0, -4.5)),
                (2.0, (0.0, -4.0)),
                (2.25, (0.0, -4.0)),
                (2.7, (1.7, -1.0)),
                (3.0, (0.25, -2.9)),
            ],
        );
    }
    if let Some(g) = gone.filter(|g| b > g + 1.1) {
        // nobody there: a pat on the blanket, and another
        let pat = bump(s.on(g + 1.4, g + 1.65)) + bump(s.on(g + 1.7, g + 1.95));
        p = moved(b, &[(g + 1.1, p), (g + 1.4, (0.9, -1.2))]);
        p.1 -= 0.7 * pat;
        deg = 145.0;
    }
    let dent = [0.0, 1.0, 1.5, 2.0]
        .iter()
        .map(|&at| f64::from(b >= at) * fade(s.since(at + 0.05), 0.3))
        .fold(0.0, f64::max);
    mallet(
        fx,
        up(r.at(p.0, p.1), MID + 1.2),
        r.way(deg),
        1.0 - s.on(4.0, 4.4),
        dent,
    );
    for (at, p, k) in [
        (0.0, (-1.2, -1.9), 1.5),
        (1.0, (1.2, -1.9), 1.5),
        (2.0, (0.0, 1.4), 2.4),
    ] {
        if gone.is_none_or(|g| g >= at) {
            plop(fx, s, r.at(p.0, p.1), at, k);
        }
    }
}

/// What lives under the bed: blue, all fur, two big eyes. It is the more frightened of the two.
#[derive(Clone, Copy)]
struct Beast {
    at: P3,
    k: f64,
    /// Where it looks (right, up), how far its eyes are open, how wide with fright, and how far its fur stands on end.
    look: P,
    open: f64,
    wide: f64,
    fright: f64,
    roll: f64,
}

impl Beast {
    fn draw(&self, fx: &mut Fx, t: f64) {
        if self.k < 0.05 {
            return;
        }
        let shiver = 0.05 * self.fright * sin(t * 75.0);
        let at = (self.at.0 + shiver, self.at.1, self.at.2);
        let k = self.k;
        let mut f = Tool::new(Place::facing(at, self.roll).scaled(k, k));
        let o = (0.0, 0.0);
        let on_end = self.fright;
        f.slab(
            &jagged(o, 1.22 + 0.34 * on_end, 17, lerp(0.8, 0.62, on_end), 0.16, 0.1, 5),
            FUR,
        );
        f.slab(&jagged((0.0, -0.1), 0.98, 14, 0.8, 0.14, 0.4, 6), FUR_LO).flat();
        f.slab(&jagged((0.0, 0.06), 0.9, 15, 0.8, 0.14, 0.2, 7), FUR).flat();
        // a tuft over its eyes, and some of its hairs
        for (x, d) in [(-0.34, -0.22), (0.0, 0.05), (0.34, 0.25)] {
            let tip = (x + d * (1.0 - 0.5 * on_end), 1.42 + 0.34 * on_end - 0.3 * x.abs());
            f.taper(&[(x * 0.6, 0.8), tip], 0.2, 0.03, FUR);
        }
        for (x, y) in [(-0.66, -0.3), (-0.3, -0.62), (0.3, -0.62), (0.68, -0.26), (0.0, -0.36)] {
            f.taper(&[(x, y + 0.16), (x * 1.1, y - 0.12)], 0.08, 0.02, FUR_HI)
                .flat();
        }
        fx.tool(f);
        lids(
            fx,
            Body {
                at: (at.0, at.1, self.at.2),
                r: 1.12 * k,
                roll: self.roll,
            },
            FUR_LO,
            self.open,
            self.look,
            self.wide,
        );
    }
}

/// Short strokes standing out round `c`, from `r` on: a start.
fn starts(fx: &mut Fx, c: P, r: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, MID + 2.0), 0.0));
    for i in 0..9 {
        let an = PI * (0.1 + 0.8 * f64::from(i) / 8.0);
        let (p, q) = (polar((0.0, 0.0), an, r), polar((0.0, 0.0), an, r + 0.75 * k));
        t.taper(&[p, q], 0.05, 0.13 * k, WHITE).flat();
    }
    fx.tool(t);
}

/// The third ending. A bump from below, a harder one. You bend down and it looks out, and both of you get a terrible
/// fright: it jumps into your bed, and that is too much for its legs. Then it pulls the blanket over. All of it.
fn under_the_bed(fx: &mut Fx, s: &Strike, y: &You) {
    let b = s.b;
    let r = Round { c: y.at, dir: s.dir() };
    sleeper(fx, s, &[-4.0, -3.0]);
    if let Some(ball) = y.ball.filter(|_| b < 4.2) {
        fx.no_mat(ball);
    }
    let (gone, here) = (y.gone, y.here(b));
    // it comes under the paper, from under the shooter to under the bed
    if let Some(shot) = s.shots.first().filter(|_| (-3.0..-0.2).contains(&b)) {
        let (p, way) = shot.at(eio(s.on(-3.0, -0.4)));
        let high = 1.7 * bump(s.on(-3.2, -0.1)).sqrt();
        fx.ridge(&[off(p, way, -0.9, 0.0), off(p, way, 0.5, 0.0)], 1.35, high);
        puffs(fx, p, 1.2, s.on(-3.0, -2.4), s.seed + 2);
    }
    // the bumps, and the crack
    let bump_at = |at: f64| ei(seg(b, at - 0.13, at)) * (1.0 - eio(seg(b, at + 0.16, at + 0.5)));
    let bumps = gone.map_or(9.0, |g| g + 0.1);
    let first = 0.8 * bump_at(0.0);
    let second = if bumps > 1.0 { 1.5 * bump_at(1.0) } else { 0.0 };
    let crack = gone.is_none_or(|g| g >= 2.0) && b >= 2.0;
    let broken = if crack { pop(s.on(2.0, 2.16)) } else { 0.0 };
    let bed = Bed {
        r,
        k: pop(s.on(-3.9, -3.4)) * (1.0 - ei(s.on(4.0, 4.4))),
        half: 1.95 + 0.3 * broken,
        up: first + second,
        roll: 0.07 * first - 0.12 * second,
        broken,
    };
    if bed.k < 0.05 {
        return;
    }
    // where it is: under there, out at the side, in the bed
    let quiet = gone.filter(|&g| g < 2.0);
    let (looks_out, jumps) = quiet.map_or((1.32, 1.72), |g| (g + 0.45, g + 0.9));
    let lands = if quiet.is_some() { jumps + 0.45 } else { 2.0 };
    let peek = pop(seg(b, looks_out, looks_out + 0.18));
    let leap = seg(b, jumps, lands);
    let in_bed = b >= lands;
    let alone = gone.is_some();
    let fright = if alone {
        0.0
    } else {
        f64::from(b >= 1.5) * (1.0 - 0.6 * s.on(2.5, 2.9))
    };
    let side = if alone { 0.0 } else { -1.05 };
    let from = (lerp(-1.3, -3.2, peek), -1.15);
    let p = along_path(&curve(from, (-2.6, 4.4), (side, 0.1), 16), leap).0;
    let calm = if alone { seg(b, lands + 0.35, lands + 0.6) } else { 0.0 };
    let beast = Beast {
        at: up(
            r.at(p.0, p.1 + 0.2 * first),
            if leap > 0.0 { MID + 0.2 } else { LOW - 0.1 },
        ),
        k: lerp(1.0, 0.95, leap) * bed.k,
        look: if in_bed {
            (s.dir() * if alone { 0.0 } else { 0.8 }, 0.0)
        } else {
            (s.dir(), 0.5)
        },
        open: 1.0 - calm,
        wide: if alone { 1.05 } else { 1.05 + 0.25 * f64::from(b >= 1.5) },
        fright,
        roll: s.dir() * (0.3 * peek * (1.0 - leap) + TAU * leap * f64::from(!alone)),
    };
    if b < jumps && (b >= looks_out || first + second > 0.05) {
        if b < looks_out {
            // (as it bumps, some of it shows at the sides)
            for x in [-1.0, 1.0] {
                Beast {
                    at: up(r.at(1.3 * x, -1.5), LOW - 0.1),
                    open: 0.0,
                    ..beast
                }
                .draw(fx, s.t);
            }
        } else {
            beast.draw(fx, s.t);
        }
    }
    bed.draw(fx);
    // you: up to the nose; thrown up twice; over the edge; and down again on your own half
    let leans = eio(s.on(1.28, 1.48)) * (1.0 - s.on(2.0, 2.05));
    let start = f64::from(b >= 1.5) * fade(s.since(1.5), 0.22);
    let thrown = if b >= 2.0 {
        let u = s.on(2.0, 2.6);
        let (p, _) = along_path(&curve((-1.5, -0.3), (0.2, 5.6), (1.12, 0.05), 16), u);
        (lerp(p.0, 0.0, eio(s.on(4.0, 4.4))), p.1)
    } else {
        (
            -1.5 * leans + 0.3 * start,
            -0.3 * leans + 0.35 * start + 0.75 * first + 0.95 * second,
        )
    };
    let cold = s.on(3.05, 3.3) * (1.0 - s.on(4.0, 4.3));
    let shiver = 0.06 * sin(s.t * 60.0) * cold.max(if (1.5..2.0).contains(&b) { 0.8 } else { 0.0 });
    let pose = Pose {
        off: r.by(thrown.0 + shiver, thrown.1),
        lift: 0.8 * (first + second) + 2.0 * bump(s.on(2.0, 2.6)),
        squash: 0.18 * (first + second).min(1.2) - 0.22 * f64::from(b >= 2.6) * fade(s.since(2.6), 0.2),
        way: PI / 2.0,
        roll: s.dir() * (-26.0 * leans + 6.0 * first - 12.0 * second + 360.0 * s.on(2.0, 2.6)),
        ..Pose::REST
    };
    let mut cap = Cap::on(s.dir(), b);
    if let Some(body) = plays(fx, s, y, 0.25, pose) {
        if b > -3.6 {
            if cold > 0.0 {
                let mut t = Tool::new(Place::facing(body.at, 0.0));
                t.dot((0.0, 0.0), 1.02 * body.r, COLD).flat().glass(0.6 * cold);
                fx.tool(t);
            }
            let (look, open, wide) = match b {
                b if b < -1.5 => ((-0.9 * s.dir(), 0.0), 1.0, 1.0),
                b if b < -0.8 => ((0.9 * s.dir(), 0.0), 1.0, 1.0),
                b if b < 0.0 => ((0.0, -1.0), 1.0, 1.05),
                b if b < 1.2 => ((0.0, -1.0), 1.0, 1.2),
                b if b < 1.5 => ((-s.dir(), -0.8), 1.0, 1.0),
                b if b < 3.05 => ((-s.dir(), -0.2), 1.0, 1.3),
                _ => ((-s.dir(), 0.0), 0.55, 1.0),
            };
            lids(fx, body, mix(y.lid, hex(0x24508c), 0.6 * cold), open, look, wide);
            cap.k = pop(s.on(-3.6, -3.3)) * (1.0 - s.on(4.0, 4.3));
            cap.puff = if b < 1.5 {
                0.1
            } else if b < 2.6 {
                1.0
            } else {
                0.3
            };
            cap.draw(fx, body);
        }
    } else if alone && !in_bed {
        cap.puff = 0.0;
        let lies = Body {
            at: up(r.at(0.0, -0.45), MID + 0.3),
            r: 1.0,
            roll: 0.0,
        };
        cap.draw(fx, lies);
    }
    if b >= jumps {
        beast.draw(fx, s.t);
        if alone && in_bed {
            cap.k = 1.0 - s.on(4.0, 4.3);
            let head = Body {
                at: up((beast.at.0, beast.at.1 - 0.12), MID + 0.3),
                r: 1.08,
                roll: 0.0,
            };
            cap.draw(fx, head);
        }
    }
    // the blanket: up to your nose; over both; and all of it to one
    let all = if alone { 0.0 } else { eio(s.on(2.95, 3.15)) };
    let pulled = eio(s.on(-2.5, -2.0));
    let over = if leans > 0.0 || (b >= 2.0 && !alone) { 0.55 } else { 0.0 };
    let covers = Blanket {
        left: 1.78 + 0.35 * broken,
        right: lerp(1.78 + 0.3 * broken, -0.02, all),
        top: lerp(-1.6, -0.3, pulled) - over * (1.0 - s.on(2.5, 2.7)) + 0.1 * all,
        bulge: 0.0,
        open: 0.0,
    };
    covers.draw(fx, &bed, MID + 0.6);
    if all > 0.0 {
        // wound round it and round it: a fat roll with two eyes over its edge
        let mut t = Tool::new(bed.place(MID + 0.9));
        let k = pop(all);
        let roll: Vec<(P, f64)> = (0..=24)
            .map(|i| {
                let u = f64::from(i) / 24.0;
                let fat = bump(0.08 + 0.84 * u).sqrt();
                ((-1.1, lerp(-0.3, -3.35, u)), k * (0.5 + 0.98 * fat))
            })
            .collect();
        sewn(&mut t, &roll, 8, [ROSE, TEAL]);
        t.taper(&[(-2.05 * k, -0.36), (-1.1, -0.5), (-0.12, -0.36)], 0.24, 0.24, WHITE);
        fx.tool(t);
    }
    if (1.5..2.0).contains(&b) && here {
        let k = 1.0 - s.on(1.62, 1.9);
        starts(fx, r.at(-1.5, 0.0), 1.9, k);
        starts(fx, r.at(-3.3, -1.0), 1.75, k);
    }
    if crack {
        thud(fx, r.at(0.0, -1.0), 3.0, s.since(2.0), s.seed + 9);
        fx.chips(
            up(r.at(0.0, -2.6), MID),
            None,
            s.since(2.0),
            0.9,
            10,
            6.0,
            WOOD,
            s.seed + 11,
        );
    }
    // dust from under its feet each time
    for (i, x) in [-2.0, 2.0].into_iter().enumerate() {
        for (at, k) in [(0.0, 1.1), (1.0, 1.5)] {
            if gone.is_none_or(|g| g >= at) {
                puffs(fx, r.at(x, FOOT), k, seg(b, at, at + 0.7), s.seed + 20 + i as u64);
            }
        }
    }
}

// ---- LV2: counting sheep

/// A sheep's and a wolf's dark, and a wolf's coat.
const DARK: Col = hex(0x352c46);
const GREY: Col = hex(0x7f8aa8);
const GREY_LO: Col = hex(0x505a78);
const GREY_HI: Col = hex(0xc3cbe0);
const GOLD: Col = hex(0xffd21e);
const GUM: Col = hex(0x7a1838);

/// A cloud of wool on `t` round `c`, `rx` by `ry`, of `n` bumps `r` in radius.
fn wool(t: &mut Tool, c: P, rx: f64, ry: f64, n: i32, r: f64) {
    for i in 0..n {
        let an = TAU * (f64::from(i) + 0.5) / f64::from(n);
        t.dot((c.0 + rx * cos(an), c.1 + ry * sin(an)), r, CREAM);
    }
    t.oval((c.0, c.1 + 0.05), rx + 0.35 * r, ry + 0.35 * r, CREAM).flat();
}

/// A white fence of `n` pickets on its foot at `at`, `k` big, tipped over by `tilt`.
fn fence(fx: &mut Fx, at: P3, n: i32, k: f64, tilt: f64) {
    if k < 0.05 {
        return;
    }
    let half = 0.36 * f64::from(n);
    let mut t = Tool::new(Place::facing(at, tilt).scaled(k, k));
    for y in [0.36, 0.92] {
        t.bar(-half - 0.12, y - 0.1, half + 0.12, y + 0.1, WHITE);
    }
    for i in 0..n {
        let x = 0.72 * (f64::from(i) - 0.5 * f64::from(n - 1));
        t.slab(
            &[
                (x - 0.2, 0.0),
                (x - 0.2, 1.24),
                (x, 1.52),
                (x + 0.2, 1.24),
                (x + 0.2, 0.0),
            ],
            WHITE,
        );
    }
    fx.tool(t);
}

/// A whole sheep on its legs, from the side. Its own points: x the way it looks, y up from its middle; its feet are
/// [`SHEEP_FOOT`] below that.
#[derive(Clone, Copy)]
struct Sheep {
    at: P3,
    k: f64,
    /// Which way it looks on the page (1 right), how round it is, and how it leans (radians).
    face: f64,
    fat: f64,
    roll: f64,
    /// How far through a step it is (in steps), and how far its legs are flung out in a leap (0 to 1).
    gait: f64,
    leap: f64,
    /// Pressed flat (above 0) or drawn up tall.
    flat: f64,
    /// Where it looks (its own right, up) and how big its eyes are.
    look: P,
    wide: f64,
}

const SHEEP_FOOT: f64 = 1.45;

impl Sheep {
    fn at(at: P, k: f64, face: f64, fat: f64) -> Sheep {
        Sheep {
            at: up(at, MID + 1.0),
            k,
            face,
            fat,
            roll: 0.0,
            gait: 0.0,
            leap: 0.0,
            flat: 0.0,
            look: (1.0, 0.0),
            wide: 1.0,
        }
    }

    fn draw(&self, fx: &mut Fx) {
        let k = self.k;
        let place =
            Place::facing(self.at, self.roll).scaled(self.face * k * (1.0 + 0.4 * self.flat), k * (1.0 - self.flat));
        let mut t = Tool::new(place);
        let f = self.fat;
        for (i, x) in [-0.74, 0.44, -0.36, 0.8].into_iter().enumerate() {
            let swing = sin(TAU * (self.gait + 0.5 * f64::from(i as u32 % 3 == 0)));
            let steps = f64::from(self.gait != 0.0) * swing;
            let stands = (x * f + 0.3 * steps, -SHEEP_FOOT + 0.16 * steps.max(0.0));
            let flung = (x * f + 0.75 * x.signum(), -0.98 - 0.1 * f64::from(i as u32));
            let foot = along(stands, flung, self.leap);
            t.taper(&[(x * f, -0.4), foot], 0.17, 0.15, DARK);
        }
        t.dot((-1.32 * f, 0.22), 0.3, CREAM);
        wool(&mut t, (0.0, 0.05), 0.98 * f, 0.6 * f, 9, 0.44);
        // its face, its ears and the tuft between them
        let h = (1.3 * f, 0.5);
        t.taper(&[(h.0 - 0.1, h.1 + 0.1), (h.0 - 0.66, h.1 + 0.02)], 0.2, 0.14, DARK)
            .taper(&[h, (h.0 + 0.34, h.1 - 0.42)], 0.46, 0.33, DARK)
            .taper(&[(h.0 + 0.2, h.1 + 0.2), (h.0 + 0.72, h.1 + 0.24)], 0.18, 0.12, DARK);
        for (x, y, r) in [(-0.22, 0.42, 0.27), (0.12, 0.5, 0.28), (0.4, 0.36, 0.22)] {
            t.dot((h.0 + x, h.1 + y), r, CREAM);
        }
        for x in [-0.12, 0.3] {
            let r = 0.21 * self.wide;
            let c = (h.0 + x, h.1 + 0.02);
            t.dot(c, r, WHITE).flat();
            t.dot((c.0 + 0.09 * self.look.0, c.1 + 0.09 * self.look.1), 0.1, INK)
                .flat();
        }
        fx.tool(t);
    }
}

/// A wolf's head on `t`: the corner of its mouth at `c`, `k` big, its jaws open by `gape` degrees each. Whole, or only
/// what lies before whom it has in its mouth: `jaws`.
fn wolf_head(t: &mut Tool, c: P, k: f64, gape: f64, jaws: bool) {
    let a = gape.to_radians();
    let on = |p: P, a: f64| {
        (
            c.0 + k * (p.0 * cos(a) - p.1 * sin(a)),
            c.1 + k * (p.0 * sin(a) + p.1 * cos(a)),
        )
    };
    let top = |p: P| on(p, a);
    let low = |p: P| on(p, -a);
    let all = |f: &dyn Fn(P) -> P, pts: &[P]| -> Vec<P> { pts.iter().map(|&p| f(p)).collect() };
    // its ears: tall, pointed, wide apart
    let back = |p: P| on(p, 0.45 * a);
    if !jaws {
        t.slab(&all(&back, &[(-0.78, 0.62), (-1.02, 1.78), (-0.2, 1.0)]), GREY_LO);
        t.slab(&all(&back, &[(-0.3, 0.8), (-0.2, 1.98), (0.42, 0.86)]), GREY);
        t.slab(&all(&back, &[(-0.14, 0.95), (-0.12, 1.62), (0.2, 0.92)]), ROSE)
            .flat();
        // its ruff
        t.slab(
            &all(
                &|p| on(p, 0.0),
                &[
                    (0.0, 0.9),
                    (-0.9, 0.95),
                    (-0.8, 0.55),
                    (-1.2, 0.35),
                    (-0.9, 0.05),
                    (-1.15, -0.3),
                    (-0.7, -0.42),
                    (-0.7, -0.8),
                    (-0.1, -0.5),
                ],
            ),
            GREY,
        );
        if gape > 6.0 {
            t.slab(
                &[
                    on((-0.3, 0.0), 0.0),
                    top((1.25, 0.12)),
                    on((0.9, 0.0), 0.0),
                    low((1.25, -0.1)),
                ],
                GUM,
            )
            .flat();
        }
    }
    // the lower jaw and its teeth, the upper one and its
    t.slab(
        &all(
            &low,
            &[
                (-0.3, 0.1),
                (0.2, 0.02),
                (1.62, 0.03),
                (1.74, -0.12),
                (1.45, -0.34),
                (0.3, -0.48),
                (-0.35, -0.4),
            ],
        ),
        GREY_HI,
    );
    for x in [0.72, 1.06, 1.4] {
        t.slab(&all(&low, &[(x - 0.13, -0.02), (x, 0.3), (x + 0.13, -0.02)]), WHITE);
    }
    t.slab(
        &all(
            &top,
            &[
                (-0.42, 0.55),
                (-0.1, 0.98),
                (0.42, 0.92),
                (0.85, 0.58),
                (1.7, 0.44),
                (1.98, 0.3),
                (1.95, 0.04),
                (1.6, -0.03),
                (0.0, -0.03),
                (-0.4, 0.1),
            ],
        ),
        GREY,
    );
    t.slab(
        &all(
            &top,
            &[(0.55, 0.28), (1.9, 0.18), (1.9, 0.0), (1.6, -0.03), (0.2, -0.03)],
        ),
        GREY_HI,
    )
    .flat();
    for (x, l) in [(0.62, 0.26), (0.96, 0.24), (1.28, 0.24), (1.66, 0.42)] {
        t.slab(&all(&top, &[(x - 0.13, 0.03), (x, -l), (x + 0.13, 0.03)]), WHITE);
    }
    t.dot(top((1.92, 0.34)), 0.18 * k, DARK);
    // the eye, and the brow that makes it a wolf's
    let e = top((0.42, 0.62));
    t.oval(e, 0.24 * k, 0.2 * k, GOLD).flat();
    t.dot(top((0.5, 0.6)), 0.09 * k, INK).flat();
    t.taper(&[top((0.1, 0.92)), top((0.74, 0.68))], 0.08 * k, 0.05 * k, INK)
        .flat();
}

/// The wolf from the side: thin, long legs, a tail like a brush. Its own points as [`Sheep`]'s.
#[derive(Clone, Copy)]
struct Wolf {
    at: P3,
    k: f64,
    face: f64,
    roll: f64,
    gait: f64,
    leap: f64,
    gape: f64,
    /// How much of the fleece it still has on: 1 the whole sheep, 0 it hangs off its back.
    fleece: f64,
    /// How high it lifts its feet, step by step (a polite one).
    lifts: f64,
}

const WOLF_FOOT: f64 = 1.75;
/// The corner of its mouth on its own points, and how big its head is.
const JAW: (P, f64) = ((1.75, 0.78), 0.92);

impl Wolf {
    fn draw(&self, fx: &mut Fx) {
        let k = self.k;
        let mut t = Tool::new(Place::facing(self.at, self.roll).scaled(self.face * k, k));
        // the brush, white at its end
        let tail = smooth(&[(-1.1, 0.2), (-1.75, 0.1), (-2.2, -0.35), (-2.75, -0.3)], 5);
        let n = tail.len() as f64 - 1.0;
        let brush: Vec<(P, f64)> = (tail.iter().enumerate())
            .map(|(i, &p)| (p, 0.1 + 0.32 * bump(0.12 + 0.8 * i as f64 / n)))
            .collect();
        t.slab(&ribbon(&brush), GREY_LO);
        t.slab(&ribbon(&brush[(0.72 * n) as usize..]), GREY_HI).flat();
        for (i, x) in [-1.0, 0.7, -0.72, 1.0].into_iter().enumerate() {
            let swing = sin(TAU * (self.gait + [0.0, 0.5, 0.5, 0.0][i]));
            let high = (0.28 + 0.75 * self.lifts) * swing.max(0.0);
            let stands = (x + 0.42 * swing, -WOLF_FOOT + high);
            let flung = (x + 1.15 * x.signum(), -0.75 - 0.12 * f64::from(i as u32));
            let foot = along(stands, flung, self.leap);
            let knee = along(along((x, -0.2), foot, 0.5), (x + 0.3, 0.3 * high - 0.6), 0.4);
            let col = if i < 2 { GREY_LO } else { GREY };
            t.taper(&[(x, -0.1), knee, foot], 0.27, 0.13, col);
            t.taper(&[foot, (foot.0 + 0.24, foot.1)], 0.13, 0.12, col);
        }
        t.taper(&[(-1.05, 0.1), (0.1, 0.05), (1.0, 0.25)], 0.42, 0.56, GREY);
        t.taper(&[(0.9, 0.35), (1.4, 0.75)], 0.52, 0.5, GREY);
        let on = self.fleece;
        if on > 0.5 {
            // the fleece, too short by far; under the sheep's face a longer one, and under its wool two points
            wool(&mut t, (-0.05, 0.3), 1.05, 0.36, 9, 0.36);
            wool(&mut t, (1.2, 0.75), 0.3, 0.35, 6, 0.3);
            let h = JAW.0;
            t.taper(&[(h.0 - 0.1, h.1 + 0.3), (h.0 - 0.75, h.1 + 0.12)], 0.2, 0.15, DARK)
                .taper(&[(h.0, h.1 + 0.22), (h.0 + 1.05, h.1 - 0.22)], 0.48, 0.26, DARK)
                .taper(&[(h.0 + 0.3, h.1 + 0.4), (h.0 + 0.85, h.1 + 0.62)], 0.17, 0.12, DARK);
            for (x, y, r) in [(-0.34, 0.58, 0.28), (0.02, 0.68, 0.3), (0.32, 0.52, 0.24)] {
                t.dot((h.0 + x, h.1 + y), r, CREAM);
            }
            for x in [0.02, 0.44] {
                let c = (h.0 + x, h.1 + 0.2);
                t.oval(c, 0.21, 0.16, GOLD).flat();
                t.dot((c.0 + 0.09, c.1), 0.09, INK).flat();
            }
        } else {
            // slipped: it hangs behind, by one leg
            let s = 1.0 - 2.0 * on;
            wool(&mut t, (-1.0 - 0.5 * s, 0.5 - 0.35 * s), 0.72, 0.42, 7, 0.34);
            t.taper(
                &[(-1.6 - 0.5 * s, 0.2 - 0.3 * s), (-1.85 - 0.5 * s, -0.5 - 0.3 * s)],
                0.2,
                0.15,
                DARK,
            );
            wolf_head(&mut t, JAW.0, JAW.1, self.gape, false);
        }
        fx.tool(t);
        if on <= 0.5 && self.at.2 < MID {
            let at = (self.at.0, self.at.1, MID + 1.2);
            let mut t = Tool::new(Place::facing(at, self.roll).scaled(self.face * k / grown(at.2), k / grown(at.2)));
            wolf_head(&mut t, JAW.0, JAW.1, self.gape, true);
            fx.tool(t);
        }
    }
}

/// How many times its size a thing is drawn at the height `h`.
fn grown(h: f64) -> f64 {
    1.0 + 0.075 * (h - MID).max(0.0)
}

/// The outline of a band along `spine`, each of its points with its half width.
fn ribbon(spine: &[(P, f64)]) -> Vec<P> {
    let last = spine.len() - 1;
    let edge = |i: usize, side: f64| {
        let (p, q) = (spine[i.saturating_sub(1)].0, spine[(i + 1).min(last)].0);
        off(spine[i].0, angle(p, q), 0.0, side * spine[i].1)
    };
    let mut pts: Vec<P> = (0..=last).map(|i| edge(i, -1.0)).collect();
    pts.extend((0..=last).rev().map(|i| edge(i, 1.0)));
    pts
}

/// Where somebody is on the page who comes from the shooter to the point `to`, `u` of the way, hopping `n` times.
fn comes(s: &Strike, to: P, u: f64, n: f64, high: f64) -> P {
    let p = along((s.me.0 + 1.6 * s.dir(), s.me.1), to, u);
    (p.0, p.1 - high * bump((n * u).fract()))
}

/// Counting sheep: you are what they jump over. One brushes you, a rounder one lands on you, and you nod off; and the
/// third one is no sheep.
fn counting_sheep(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    fx.no_ring();
    let b = s.b;
    let y = struck(s)[0];
    let r = Round { c: y.at, dir: s.dir() };
    let d = s.dir();
    sleeper(fx, s, &[-3.0, -2.0, -1.0]);
    let (gone, top) = (y.gone, y.rim);
    // (somebody is still there for him)
    let bites = gone.is_none_or(|g| g > 2.9);
    // the fence: a piece of it to each side, and you in the middle
    let stands = pop(s.on(-3.9, -3.5));
    let falls = if bites { eo(s.on(2.94, 3.2)) } else { 0.0 };
    fence(fx, up(r.at(-2.2, -1.2 - 0.6 * falls), LOW), 2, stands, -d * 1.5 * falls);
    fence(fx, up(r.at(2.2, -1.2), LOW), 2, stands, 0.0);
    // you: awake, drowsy, gone; and wide awake
    let brushed = f64::from(b >= 0.0) * fade(s.since(0.1), 0.25);
    let boing = f64::from(b >= 1.0) * fade(s.since(1.12), 0.22);
    let spring = f64::from(b >= 1.2) * ring(s.since(1.2), 2.0, 0.8);
    let bitten = b >= 2.97;
    let shakes = if bitten {
        0.07 * ring(s.since(3.0), 5.0, 0.8)
    } else {
        0.0
    };
    let nod = 0.12 * s.on(1.6, 2.0) * (1.0 - s.on(2.9, 3.0));
    let pose = Pose {
        off: r.by(shakes, -0.2 * brushed - 0.45 * boing + 0.12 * spring - nod),
        squash: -0.2 * brushed - 0.42 * boing + 0.14 * spring - if bitten { 0.14 } else { 0.0 },
        way: PI / 2.0,
        roll: d * (7.0 * brushed + 10.0 * nod / 0.12 * 0.8),
        ..Pose::REST
    };
    let slept = s.on(1.55, 1.9);
    if let Some(body) = plays(fx, s, &y, if bitten { 0.3 } else { 0.15 }, pose) {
        let (look, open, wide) = match b {
            b if b < -0.3 => ((-d, 0.1), 1.0, 1.0),
            b if b < 0.35 => ((0.2 * d, 1.0), 0.95, 1.0),
            b if b < 0.75 => ((-d, 0.2), 0.7, 1.0),
            b if b < 1.4 => ((0.0, 1.0), 0.55, 1.0),
            b if b < 3.0 => ((-d, 0.0), 0.5 * (1.0 - slept), 1.0),
            _ => ((-d, 0.0), 1.0, 1.35),
        };
        if b > -3.5 && b < 4.3 {
            lids(fx, body, y.lid, open, look, wide);
        }
        if slept > 0.0 && !bitten {
            let mut cap = Cap::on(d, b);
            cap.k = pop(slept);
            cap.draw(fx, body);
        }
    }
    // the first two, and where they stand to watch the third
    let sheep = |fx: &mut Fx, k: f64, fat: f64, leaves: f64, lands: f64, touch: f64, after: f64, seat: P| {
        if b < leaves {
            return;
        }
        let foot = -1.0;
        let run = r.at(-3.3, foot + SHEEP_FOOT * k);
        let off_ = lands - 0.42;
        let mut a = Sheep::at(run, k, d, fat);
        if b < off_ {
            let u = seg(b, leaves, off_);
            let p = comes(s, run, u, 2.0 * (off_ - leaves), 0.9);
            a.at = up(p, MID + 1.0);
            a.gait = 0.25 + 1.5 * (b - leaves);
            a.leap = 0.8 * bump((2.0 * (off_ - leaves) * u).fract());
        } else if b < lands {
            let u = seg(b, off_, lands);
            let p = along_path(&curve(run, r.at(-1.9, touch + 1.9), r.at(0.0, touch), 12), u).0;
            (a.at, a.leap, a.roll) = (up(p, MID + 1.0), 1.0 - 0.6 * u, -0.3 * d * (1.0 - 1.6 * u));
        } else if b < after {
            let u = seg(b, lands + if touch < 2.0 { 0.12 } else { 0.0 }, after);
            let to = r.at(3.2, foot + SHEEP_FOOT * k);
            let p = along_path(&curve(r.at(0.0, touch), r.at(1.9, touch + 2.6), to, 14), u).0;
            a.at = up(p, MID + 1.0);
            a.leap = bump(u).max(0.35);
            a.roll = 0.3 * d * u * (1.0 - u) * 4.0;
            a.flat = 0.24 * f64::from(touch < 2.0) * fade(s.since(lands + 0.1), 0.16);
        } else {
            // off to the side, and round to see
            let u = seg(b, after, after + 0.55);
            let from = r.at(3.2, foot + SHEEP_FOOT * k);
            let leaves_ = seg(b, 3.35, 4.3);
            // (they make room for him who steps over an empty mat)
            let room = gone
                .filter(|_| !bites)
                .map_or(0.0, |g| 1.7 * eio(seg(b, g + 1.6, g + 2.3)));
            let seat = r.at(seat.0 + 2.6 * leaves_ + room, seat.1);
            a.at = up(along(from, seat, eio(u)), MID + 1.0);
            a.gait = if u < 1.0 {
                0.1 + 1.6 * u
            } else if leaves_ > 0.0 && gone.is_none() {
                0.1 + 2.0 * leaves_
            } else {
                0.0
            };
            if u >= 0.75 {
                a.face = -d;
            }
            if bitten && gone.is_none() {
                a.wide = 1.5;
            }
        }
        a.draw(fx);
    };
    let one = if gone == Some(0.0) { 2.3 } else { top + 1.0 };
    sheep(fx, 0.88, 1.0, -2.6, 0.0, one, 0.42, (5.3, 1.3));
    let two = if gone.is_some_and(|g| g < 1.0) { 2.6 } else { top + 0.55 };
    sheep(fx, 1.0, 1.32, -1.5, 1.0, two, 1.55, (4.5, -1.5));
    if bites {
        shadow(fx, &r, s.on(2.3, 2.5), s.on(2.92, 3.0));
    }
    third(fx, s, &r, gone);
}

/// The shadow that comes before him, and falls over you as you sleep: ears, and teeth. `u` of the way in, `out` gone.
fn shadow(fx: &mut Fx, r: &Round, u: f64, out: f64) {
    if u <= 0.0 || out >= 1.0 {
        return;
    }
    const HEAD: [P; 32] = [
        (-3.0, -2.2),
        (-2.7, -0.5),
        (-2.1, 0.5),
        (-1.6, 0.9),
        (-1.8, 2.15),
        (-1.0, 1.25),
        (-0.7, 1.2),
        (-0.35, 2.3),
        (0.1, 1.0),
        (0.55, 0.78),
        (0.95, 0.48),
        (2.2, 0.32),
        (2.45, 0.5),
        (2.65, 0.3),
        (2.45, 0.0),
        (2.3, -0.4),
        (2.1, -0.05),
        (1.6, -0.12),
        (1.4, -0.52),
        (1.2, -0.18),
        (0.5, -0.32),
        (1.2, -0.78),
        (1.32, -0.45),
        (1.5, -0.88),
        (1.85, -1.02),
        (2.0, -0.7),
        (2.12, -1.2),
        (1.8, -1.36),
        (0.9, -1.2),
        (0.2, -1.08),
        (-0.4, -1.5),
        (-0.7, -2.2),
    ];
    let x = lerp(-7.0, -0.95, eo(u));
    let pts = HEAD.map(|(px, py)| r.at(x + 1.2 * px, 0.35 + 1.2 * py));
    // (dark on the paper, thinner on you, whom one must see through it)
    let k = u * (1.0 - out);
    fx.paper().poly(&pts, INK, 0.7 * k);
    let mut t = Tool::new(Place::page(MID + 0.2));
    t.slab(&pts, INK).flat().glass(0.6 * k);
    fx.tool(t);
}

/// The third one: thin, with a tail, and with ears that a sheep does not have.
fn third(fx: &mut Fx, s: &Strike, r: &Round, gone: Option<f64>) {
    let (b, d) = (s.b, s.dir());
    let k = 0.95;
    let stands = |x: f64| r.at(x, -1.0 + WOLF_FOOT * k);
    let mut w = Wolf {
        at: up(stands(-4.4), MID + 1.0),
        k,
        face: d,
        roll: 0.0,
        gait: 0.0,
        leap: 0.0,
        gape: 0.0,
        fleece: 1.0,
        lifts: 0.0,
    };
    if let Some(g) = gone.filter(|&g| g < 3.0) {
        // nobody there: he stops before the mat, and steps over it, foot by foot
        let stop = g + 1.4;
        if b < 0.55 {
            return;
        }
        let u = seg(b, 0.55, stop);
        let over = seg(b, stop + 0.4, stop + 2.0);
        let p = along(stands(-9.0), stands(-2.9), eo(u));
        w.at = up((p.0 + 5.0 * d * over, p.1), MID + 1.0);
        w.gait = if u < 1.0 { 2.2 * u } else { 1.6 * over };
        w.lifts = bump(over).sqrt();
        w.draw(fx);
        return;
    }
    if (0.6..2.5).contains(&b) {
        let in_ = eo(seg(b, 0.6, 1.45));
        let out = eio(seg(b, 1.92, 2.45));
        w.at = up(stands(lerp(lerp(-11.0, -4.85, in_), -11.0, out)), MID + 1.0);
        w.gait = if in_ < 1.0 { 2.0 * in_ } else { -1.6 * out };
        w.draw(fx);
    } else if b >= 2.8 {
        // SNAP: his jaws round you, the fleece off his back
        let empty = gone.is_some();
        let u = seg(b, 2.8, 2.96);
        let k = 1.6;
        // (the corner of his mouth stands so far before you that you are between his teeth)
        let jaw = (-1.55, 0.05);
        let at = (jaw.0 - k * JAW.0.0, jaw.1 - k * JAW.0.1);
        let p = along(r.at(at.0 - 5.5, at.1 + 1.2), r.at(at.0, at.1), ei(u));
        let worry = 0.05 * ring(s.since(3.0), 5.0, 0.8);
        w.at = up((p.0 + worry, p.1), MID - 0.2);
        w.k = k;
        w.leap = 1.0;
        w.fleece = 0.5 * (1.0 - s.on(2.9, 3.3));
        w.gape = if u < 1.0 {
            42.0
        } else if empty {
            lerp(30.0, 3.0, s.on(3.0, 3.06))
        } else {
            29.0
        };
        if empty && b > 3.45 {
            // the fleece goes back on, as if nothing had been
            w.fleece = 0.51 + 0.4 * s.on(3.45, 3.6);
            w.leap = 1.0 - s.on(3.45, 3.6);
        }
        w.draw(fx);
    }
}

// ---- LV3: contagious

/// The inside of a mouth, its tongue, and one that holds its breath.
const MOUTH: Col = hex(0x5a1020);
const TONGUE: Col = hex(0xff8ab0);
const PINK: Col = hex(0xff7aa6);
const NOTE: Col = hex(0x2c2140);

/// A yawn on `t`: a mouth round `c`, `r` wide to each side as it is all the way open, and open so far (0 to 1); its lips
/// in the colour `lip`.
fn yawn(t: &mut Tool, c: P, r: f64, open: f64, lip: Col) {
    let (rx, ry) = (r * lerp(0.55, 1.0, open), r * 1.12 * open);
    if open < 0.06 {
        return;
    }
    t.oval(c, rx + 0.15 * r, ry + 0.15 * r, lip);
    t.oval(c, rx, ry, MOUTH).flat();
    // the tongue lies in it, and at the back hangs what hangs there
    let low: Vec<P> = (0..=12)
        .map(|i| PI + PI * f64::from(i) / 12.0)
        .map(|a| (c.0 + 0.9 * rx * cos(a), c.1 - 0.1 * ry + 0.84 * ry * sin(a)))
        .collect();
    t.slab(&low, TONGUE);
    t.oval((c.0, c.1 - 0.1 * ry), 0.88 * rx, 0.2 * ry, mix(TONGUE, WHITE, 0.25))
        .flat();
    if r > 0.5 && open > 0.4 {
        t.taper(
            &[(c.0, c.1 + 0.92 * ry), (c.0, c.1 + 0.5 * ry)],
            0.08 * r,
            0.13 * r,
            TONGUE,
        )
        .flat();
    }
}

/// Two eyes squeezed shut over a yawn, on `t`: their middle `c`, `r` big, their colour `col`.
fn squeezed(t: &mut Tool, c: P, r: f64, col: Col) {
    for x in [-1.0, 1.0] {
        let e = (c.0 + 0.62 * r * x, c.1);
        t.taper(
            &[
                (e.0 - 0.36 * r, e.1 - 0.02 * r),
                (e.0, e.1 + 0.2 * r),
                (e.0 + 0.36 * r, e.1 - 0.02 * r),
            ],
            0.075 * r,
            0.075 * r,
            col,
        )
        .flat();
    }
}

/// Yawns with the ball `body`: its mouth as wide as itself, its eyes squeezed shut, a tear at each.
fn yawns(fx: &mut Fx, body: Body, open: f64, lip: Col) {
    let r = body.r;
    let mut t = Tool::new(Place::facing(body.at, body.roll).scaled(r, r));
    yawn(&mut t, (0.0, -0.16), 0.66, open, lip);
    squeezed(&mut t, (0.0, 0.7), 0.62, INK);
    if open > 0.6 {
        for x in [-1.0, 1.0] {
            t.taper(&[(0.72 * x, 0.66), (0.92 * x, 0.36)], 0.04, 0.13, hex(0xbfeaff));
        }
    }
    fx.tool(t);
}

/// A big note printed on the page, with a mouth: its head at `at`, `k` big, its stem to `side`, with a `flag` or without;
/// how far it yawns, and how it leans.
fn printed(fx: &mut Fx, at: P3, k: f64, side: f64, flag: bool, open: f64, roll: f64) {
    if k < 0.05 {
        return;
    }
    let place = Place::facing(at, roll).scaled(side * k, k);
    // paler than the page all round, or the night swallows it
    for (grow_, col) in [(0.15, CREAM), (0.0, NOTE)] {
        let mut t = Tool::new(place);
        let g = grow_;
        let tilt: Vec<P> = (0..24)
            .map(|i| f64::from(i) * TAU / 24.0)
            .map(|a| ((1.3 + g) * cos(a), (0.98 + 0.16 * open + g) * sin(a)))
            .map(|(x, y)| (0.95 * x - 0.3 * y, 0.95 * y + 0.3 * x))
            .collect();
        t.rod((1.18, 0.4), (1.18, 3.3), 0.15 + g, col);
        if flag {
            t.taper(&[(1.18, 3.2), (1.5, 2.55), (2.0, 2.1)], 0.26 + g, 0.14 + g, col)
                .taper(&[(2.0, 2.1), (2.15, 1.6), (2.0, 1.15)], 0.14 + g, 0.03 + g, col);
        }
        t.slab(&tilt, col);
        if g == 0.0 {
            yawn(&mut t, (0.0, -0.18), 0.56, open, CREAM);
            squeezed(&mut t, (0.0, lerp(0.16, 0.56, open)), 0.66, CREAM);
            if open < 0.06 {
                t.taper(&[(-0.2, -0.4), (0.0, -0.46), (0.2, -0.4)], 0.07, 0.07, CREAM)
                    .flat();
            }
        }
        fx.tool(t);
    }
}

/// A yawn over the beats: open from `from` on, wide by an eighth later, shut at `to`.
fn yawning(b: f64, from: f64, to: f64) -> f64 {
    pop(seg(b, from, from + 0.35)).max(0.0) * (1.0 - eio(seg(b, to - 0.4, to)))
}

/// Contagious: it yawns, the notes yawn, one after another, and you hold it in until you cannot. Your yawn draws in the
/// next one, off his mat and on to your rim, and he yawns too.
fn contagious(fx: &mut Fx, s: &Strike) {
    const YAWNS: f64 = 1.72;
    fx.no_launch();
    fx.no_ring();
    let (b, d) = (s.b, s.dir());
    let all = struck(s);
    let first = all[0];
    let c = first.at;
    // it, asleep, yawns
    sleeper(fx, s, &[]);
    let own = yawning(b, -4.0, -2.7);
    if own > 0.0 {
        let body = Body {
            at: up((s.me.0, s.me.1), MID + 0.5),
            r: 1.05,
            roll: 0.0,
        };
        yawns(fx, body, own, mix(s.dark, INK, 0.1));
        let mut cap = Cap::on(-d, b);
        cap.puff = 0.5 + 0.5 * own;
        cap.k = pop(s.on(-4.0, -3.7));
        cap.draw(fx, body);
    }
    // three big notes on the way to you, where there is room for them
    let balls: Vec<P> = s.foes.iter().chain(&s.mates).map(|f| f.at).collect();
    let line = angle(s.me, c);
    let far = dist(s.me, c);
    let mut seats: Vec<P> = Vec::new();
    for (i, u) in [0.3, 0.52, 0.75].into_iter().enumerate() {
        let spots = [0.8, -0.8, 1.7, -1.7, 2.6, -2.6, 3.4, -3.4];
        let turned = if i % 2 == 0 { 1.0 } else { -1.0 };
        let best = spots
            .iter()
            .map(|&v| off(s.me, line, u * far, turned * v))
            .map(|p| {
                let near = balls.iter().map(|&q| dist(p, q)).fold(9.0, f64::min);
                let next = seats.iter().map(|&q| dist(p, q)).fold(9.0, f64::min);
                (p, 3.0 * near.min(2.9) + next.min(4.2))
            })
            .fold(None::<(P, f64)>, |a, n| {
                if a.is_none_or(|a| n.1 > a.1 + 1e-6) { Some(n) } else { a }
            });
        seats.push(best.map_or(c, |a| a.0));
    }
    // the next ones; and where there is none, the nearest note comes instead
    let next: Vec<You> = all.iter().skip(1).filter(|y| y.due < 1.6).copied().collect();
    let lone = next.is_empty() && first.ball.is_some();
    let rim = 3.1;
    let angles = around(
        c,
        &next.iter().map(|y| y.at).collect::<Vec<_>>(),
        if lone { Some(seats[2]) } else { None },
    );
    let heap = eio(s.on(1.9, 2.4));
    let home = eio(s.on(4.0, 4.4));
    for (i, &p) in seats.iter().enumerate() {
        let from = -3.0 + 0.5 * i as f64;
        let mut open = yawning(b, from, from + 1.5);
        // (at 3 they smack their lips, one after another)
        for n in 0..2 {
            let at = 3.0 + 0.12 * i as f64 + 0.25 * f64::from(n);
            open = open.max(0.42 * bump(s.on(at, at + 0.22)));
        }
        let k = pop(s.on(-3.6 + 0.1 * i as f64, -3.2 + 0.1 * i as f64)) * (1.0 - ei(s.on(4.0, 4.3)));
        let side = if i % 2 == 0 { -d } else { d };
        let sways = 0.05 * sin(PI * b + i as f64);
        if lone && i == 2 && b > 0.05 {
            let u = ei(s.on(0.05, 0.5));
            let to = polar(c, angles[0], rim + 0.1 - 0.9 * heap);
            let p = along(p, to, u);
            let clonk = f64::from(b >= 0.5) * ring(s.since(0.5), 2.0, 0.5);
            let open = yawning(b, 0.5, 2.0).max(open);
            printed(
                fx,
                up(p, MID + 1.2),
                0.92 * k,
                side,
                i == 1,
                open,
                0.4 * clonk + 0.5 * bump(u),
            );
        } else {
            printed(fx, up(p, LOW - 0.4), 0.92 * k, side, i == 1, open, sways);
        }
    }
    // you: lips shut, pinker and bigger; and out it comes
    let swell = eio(s.on(-1.5, -0.8));
    let open = yawning(b, -0.22, 1.9);
    let asleep_ = pop(s.on(1.9, 2.15));
    let tears = if (-1.0..-0.1).contains(&b) {
        0.05 * sin(s.t * 60.0) * s.on(-1.2, -0.3)
    } else {
        0.0
    };
    let size = lerp(1.0 + 0.36 * swell, YAWNS, open.min(1.08));
    let size = lerp(size, 1.0, eio(s.on(1.6, 2.2)));
    let pose = Pose {
        off: (tears, 0.0),
        size,
        squash: 0.1 * open - 0.05 * swell * (1.0 - open),
        way: PI / 2.0,
        roll: -d * 12.0 * heap * (1.0 - home),
        ..Pose::REST
    };
    if let Some(body) = plays(fx, s, &first, 0.35, pose) {
        let pink = if b < 0.0 { swell * (1.0 - open) } else { 0.0 };
        if pink > 0.03 {
            let mut t = Tool::new(Place::facing(body.at, 0.0));
            t.dot((0.0, 0.0), 1.02 * body.r, PINK).flat().glass(0.62 * pink);
            fx.tool(t);
        }
        if open > 0.06 {
            yawns(fx, body, open, first.lid);
        } else if b < 1.5 {
            if b > -3.2 {
                lids(
                    fx,
                    body,
                    first.lid,
                    lerp(1.0, 0.72, bump(s.on(-1.8, -1.0))),
                    (-d, 0.15),
                    1.0 + 0.25 * swell,
                );
            }
            if swell > 0.05 {
                // the lips, pressed together with all it has
                let r = body.r;
                let mut t = Tool::new(Place::facing(body.at, 0.0).scaled(r, r));
                for x in [-1.0, 1.0] {
                    t.oval((0.56 * x, -0.42), 0.3 * swell, 0.27 * swell, mix(PINK, WHITE, 0.2))
                        .flat();
                }
                t.taper(&[(-0.17, -0.5), (0.17, -0.5)], 0.17, 0.17, hex(0xe0487c));
                t.taper(&[(-0.26, -0.48), (0.0, -0.53), (0.26, -0.48)], 0.05, 0.05, INK)
                    .flat();
                fx.tool(t);
            }
        }
        sleeps(fx, s, body, first.lid, asleep_, d);
    } else if let Some(g) = first.gone {
        hangs(fx, s, c, YAWNS, g, first.lid);
    }
    // it draws breath: the staves bend into it
    let draws = seg(b, -0.2, 0.0) * (1.0 - s.on(1.1, 1.6));
    if draws > 0.0 && (first.here(b) || b < 1.4) {
        let turn_ = (s.now + 1.0) * 1.7;
        for i in 0..3 {
            let u = (turn_ + f64::from(i) / 3.0).fract();
            fx.ripple(c, lerp(6.0, 1.2, u), 1.5, 1.0, 0.55 * draws * bump(u));
        }
        for i in 0..9u64 {
            let u = (1.1 * turn_ + 0.37 * i as f64).fract();
            let an = TAU * i as f64 / 9.0 + 0.25;
            let r1 = lerp(4.6, 1.5, u);
            let r0 = r1 + lerp(1.0, 2.2, u);
            let at = |r: f64| (polar(c, an + 0.2 * (r - 1.0), r), 0.0);
            let pts: Vec<(P, f64)> = (0..=6)
                .map(|j| {
                    let v = f64::from(j) / 6.0;
                    let (p, _) = at(lerp(r0, r1, v));
                    (p, 0.15 * draws * bump(0.06 + 0.8 * v) * bump(0.1 + 0.85 * u).sqrt())
                })
                .collect();
            fx.band(MID - 0.2, pts, WHITE, 0.0, true, 0.95);
        }
    }
    // the next ones are sucked off their mats, clonk, and yawn bigger still
    for (i, y) in next.iter().enumerate() {
        let to = polar(c, angles[i], rim - 1.2 * heap);
        let from = y.due - 0.45;
        // (one that bursts as it lands goes from its own mat)
        let stays = y.gone.is_some_and(|g| g <= y.due + 0.01);
        let u = if stays { 0.0 } else { ei(seg(b, from, y.due)) };
        let p = along(along(y.at, to, u), y.at, home);
        let size = lerp(1.0, 1.84 + 0.12 * i as f64, yawning(b, y.due, 2.3));
        let clonk = f64::from(b >= y.due) * ring(s.since(y.due), 3.0, 0.5);
        let way = angle(y.at, c);
        let pose = Pose {
            off: (p.0 - y.at.0, p.1 - y.at.1),
            lift: 0.5 * bump(u),
            size,
            squash: 0.4 * bump(u) - 0.2 * clonk.max(0.0),
            way,
            roll: d * (25.0 * bump(u) + 8.0 * clonk) + 14.0 * heap * (1.0 - home) * cos(angles[i]).signum(),
            ..Pose::REST
        };
        let open = yawning(b, y.due, 2.3);
        if let Some(body) = plays(fx, s, y, 0.3, pose) {
            if open > 0.06 {
                yawns(fx, body, open, y.lid);
            } else if b > -0.3 && b < 1.5 {
                let a = angle((body.at.0, body.at.1), c);
                lids(fx, body, y.lid, 1.0, (cos(a), -sin(a)), 1.3);
            }
            sleeps(
                fx,
                s,
                body,
                y.lid,
                pop(s.on(2.2, 2.45)),
                if cos(angles[i]) >= 0.0 { 1.0 } else { -1.0 },
            );
        } else if let Some(g) = y.gone {
            hangs(fx, s, if stays { y.at } else { to }, 1.8, g, y.lid);
        }
        if b >= y.due && !stays {
            plop(fx, s, along(c, to, 0.52), y.due, 1.5);
        }
    }
    // the desk lamp nods off too
    fx.dim(0.42 * eio(s.on(1.9, 2.9)) * (1.0 - eio(s.on(3.6, 4.4))));
}

/// Where round `c` the next ones land: on the side they come from (`at`), not on top of each other. For a lone one it is
/// where the note at `note` comes from.
fn around(c: P, at: &[P], note: Option<P>) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    for &p in at.iter().chain(note.iter()) {
        let mut a = angle(c, p);
        for _ in 0..4 {
            if let Some(o) = out.iter().find(|&&o| cos(a - o) > cos(1.35)) {
                a = o + if sin(a - o) >= 0.0 { 1.4 } else { -1.4 };
            }
        }
        out.push(a);
    }
    out
}

/// Asleep: lids and cap on the ball `body`, coming on by `k`.
fn sleeps(fx: &mut Fx, s: &Strike, body: Body, lid: Col, k: f64, side: f64) {
    let away = 1.0 - s.on(4.0, 4.3);
    if k > 0.0 && away > 0.05 {
        asleep(fx, body, lid);
        let mut cap = Cap::on(side, s.b);
        cap.k = k * away;
        cap.draw(fx, body);
    }
}

/// A mouth with nobody round it, from the beat `g` on that its ball is gone: it hangs there, open, and an eighth after
/// the first beat it shuts.
fn hangs(fx: &mut Fx, s: &Strike, at: P, r: f64, g: f64, lip: Col) {
    let shuts = g + 1.5;
    let open = (1.0 + 0.05 * sin(6.0 * s.t)) * (1.0 - ei(seg(s.b, shuts - 0.12, shuts)));
    let goes = 1.0 - ei(seg(s.b, shuts + 0.35, shuts + 0.7));
    if goes < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, MID + 0.5), 0.0).scaled(r * goes, r * goes));
    if open > 0.06 {
        yawn(&mut t, (0.0, -0.16), 0.66, open.min(1.05), mix(lip, WHITE, 0.25));
    } else {
        t.taper(
            &[(-0.4, -0.1), (0.0, -0.24), (0.4, -0.1)],
            0.13,
            0.13,
            mix(lip, WHITE, 0.25),
        );
    }
    fx.tool(t);
}

// ---- LOW: sweet dreams

const RED: Col = hex(0xe03040);

/// The huge head of the sheep that cannot sleep. Its own points: x to the right, y up from between its eyes.
#[derive(Clone, Copy)]
struct Head {
    at: P3,
    k: f64,
    roll: f64,
    /// How far each eye is open (left and right on the page), where they look (right, up), how red they are.
    open: [f64; 2],
    look: P,
    red: f64,
    /// How high its tassel is blown, and which side its cap falls to.
    puff: f64,
    side: f64,
    flat: f64,
}

impl Head {
    fn draw(&self, fx: &mut Fx) {
        let k = self.k;
        if k < 0.05 {
            return;
        }
        let place = Place::facing(self.at, self.roll).scaled(k * (1.0 + 0.35 * self.flat), k * (1.0 - self.flat));
        let mut t = Tool::new(place);
        for x in [-1.0, 1.0] {
            t.taper(&[(1.5 * x, 0.35), (2.3 * x, 0.15), (2.85 * x, -0.35)], 0.5, 0.34, DARK)
                .taper(
                    &[(1.8 * x, 0.2), (2.3 * x, 0.05), (2.68 * x, -0.28)],
                    0.2,
                    0.16,
                    hex(0xd98a9c),
                )
                .flat();
        }
        wool(&mut t, (0.0, 0.2), 1.62, 1.35, 11, 0.62);
        // the long dark face
        t.slab(
            &smooth(
                &[
                    (-1.32, 0.75),
                    (0.0, 1.1),
                    (1.32, 0.75),
                    (1.12, -0.6),
                    (0.72, -1.72),
                    (0.0, -2.0),
                    (-0.72, -1.72),
                    (-1.12, -0.6),
                    (-1.32, 0.75),
                ],
                5,
            ),
            DARK,
        );
        t.slab(&[(-0.3, -1.12), (0.3, -1.12), (0.0, -1.44)], hex(0xff9ab0))
            .flat();
        let smile = if self.open[0] + self.open[1] < 0.2 { 0.16 } else { -0.05 };
        t.taper(
            &[(-0.42, -1.62), (0.0, -1.62 - smile), (0.42, -1.62)],
            0.07,
            0.07,
            mix(DARK, WHITE, 0.55),
        )
        .flat();
        for (x, y, r) in [(-0.7, 0.98, 0.46), (0.0, 1.12, 0.52), (0.7, 0.98, 0.46)] {
            t.dot((x, y), r, CREAM);
        }
        for (i, x) in [-1.0, 1.0].into_iter().enumerate() {
            self.eye(&mut t, (0.6 * x, 0.02), x, self.open[i]);
        }
        fx.tool(t);
        // its nightcap: broad, and its tail over to one side
        let cap = Cap {
            side: self.side,
            puff: self.puff,
            k: 1.0,
            cols: [RED, WHITE],
        };
        let mut t = Tool::new(place.scaled(self.side, 0.74));
        cap.sew(&mut t, (0.0, 0.85), 1.72);
        fx.tool(t);
    }

    /// An eye as big as you: pink with being awake, little red veins, the lid sinking over it.
    fn eye(&self, t: &mut Tool, c: P, x: f64, open: f64) {
        let r = 0.58;
        if open > 0.06 {
            t.dot(c, r, mix(WHITE, hex(0xffb4b4), self.red)).flat();
            for (a, l) in [(0.5, 0.62), (-0.35, 0.55), (2.6, 0.55), (-2.4, 0.5)] {
                let a = if x > 0.0 { a } else { PI - a };
                let from = polar(c, a, 0.96 * r);
                t.taper(
                    &[
                        from,
                        polar(c, a + 0.25, r * (1.0 - 0.5 * l)),
                        polar(c, a, r * (1.0 - l)),
                    ],
                    0.05,
                    0.03,
                    RED,
                )
                .flat();
            }
            t.dot((c.0 + 0.24 * self.look.0, c.1 + 0.24 * self.look.1), 0.22, INK)
                .flat();
        }
        // the lid, as Eyes has it, only heavier
        if open < 0.98 {
            let edge = 2.0 * open - 1.0;
            let lid: Vec<P> = (0..=20)
                .map(|i| f64::from(i) * TAU / 20.0)
                .map(|a| (c.0 + 1.06 * r * cos(a), (c.1 + 1.06 * r * sin(a)).max(c.1 + r * edge)))
                .collect();
            t.slab(&lid, hex(0x6d5a86)).flat();
            let y = c.1 + r * edge.max(-0.55);
            let half = r * (1.0 - edge.max(-0.55) * edge.max(-0.55)).max(0.0).sqrt();
            let sag = 0.2 * (1.0 - open);
            t.taper(&[(c.0 - half, y), (c.0, y - sag), (c.0 + half, y)], 0.075, 0.075, INK)
                .flat();
        }
        // and what a night without sleep hangs under it
        let bag = 0.5 + 0.5 * open;
        t.taper(
            &[(c.0 - 0.42, c.1 - 0.68), (c.0, c.1 - 0.84), (c.0 + 0.42, c.1 - 0.68)],
            0.06 * bag,
            0.06 * bag,
            hex(0x8d7aa6),
        )
        .flat();
    }
}

/// Where the sheep's head lies so that all of `at` lie on its quilt: over them, and beside those it would lie on.
fn pillow(at: &[P], dir: f64) -> P {
    let low = |f: fn(&P) -> f64| at.iter().map(f).fold(f64::MAX, f64::min);
    let high = |f: fn(&P) -> f64| at.iter().map(f).fold(f64::MIN, f64::max);
    let (x0, x1, y0, y1) = (low(|p| p.0), high(|p| p.0), low(|p| p.1), high(|p| p.1));
    let y = (y0 - 3.0).max((y0 + y1) / 2.0 - 3.2);
    let x = (x0 + x1) / 2.0;
    (0..12)
        .map(|i| (x - dir * (0.7 + 0.4 * f64::from(i)), y))
        .find(|&p| at.iter().all(|&q| dist(p, q) > 3.05))
        .unwrap_or((x - dir * 4.8, y))
}

/// The bed as wide as the picture: board, pillow and quilt, its head at `head`, all of `at` on it, unfolded by `k`.
fn great_bed(fx: &mut Fx, head: P, at: &[P], k: f64) {
    let x = at.iter().map(|p| p.0).sum::<f64>() / at.len().max(1) as f64;
    let foot = at.iter().map(|p| p.1).fold(head.1, f64::max) + 3.3;
    let (x0, x1) = (x.min(head.0 + 4.0) - 7.0, x.max(head.0 - 4.0) + 7.0);
    let top = head.1 + 1.0;
    let end = lerp(top, foot, eo(k));
    let h = LOW - 0.45;
    let mut t = Tool::new(Place::page(h));
    t.bar(x0 - 0.2, head.1 - 2.7, x1 + 0.2, head.1 - 1.6, WOOD);
    t.bar(x0, head.1 - 1.7, x1, top + 0.4, SHEET);
    if k > 0.6 {
        t.bar(x0 - 0.2, end - 0.2, x1 + 0.2, end + 0.7, WOOD);
    }
    // the quilt: squares of two blues, one in five of another colour
    t.bar(x0, top, x1, end, TEAL).flat();
    let side = 2.3;
    let (nx, ny) = (((x1 - x0) / side).ceil() as i32, ((end - top) / side).ceil() as i32);
    for j in 0..ny {
        for i in 0..nx {
            let col = match (i + 3 * j).rem_euclid(4) {
                0 => hex(0x2b9aa6),
                2 => hex(0x155f6c),
                3 => ROSE,
                _ => continue,
            };
            let (a, b) = (x0 + side * f64::from(i), top + side * f64::from(j));
            let (c, d) = ((a + side).min(x1), (b + side).min(end));
            if d - b > 0.2 && c - a > 0.2 {
                t.bar(a, b, c, d, mix(col, TEAL, 0.15)).flat();
            }
        }
    }
    // its seams
    for j in 1..ny {
        let y = top + side * f64::from(j);
        if y < end - 0.2 {
            t.rod((x0, y), (x1, y), 0.05, hex(0x0f4a56)).flat();
        }
    }
    for i in 1..nx {
        let x = x0 + side * f64::from(i);
        t.rod((x, top), (x, end), 0.05, hex(0x0f4a56)).flat();
    }
    // the sheet turned down over it
    t.bar(x0, top - 0.35, x1, top + 0.3, WHITE);
    fx.tool(t);
    let mut t = Tool::new(Place::facing(up(head, h), 0.0).scaled(k, k));
    let plump: Vec<P> = (0..28)
        .map(|i| {
            let an = f64::from(i) * TAU / 28.0;
            let q = |v: f64| v.signum() * v.abs().sqrt();
            (3.5 * q(cos(an)), 0.25 + 1.75 * q(sin(an)))
        })
        .collect();
    t.slab(&plump, hex(0x9fb2ee));
    fx.tool(t);
}

/// Sweet dreams: a huge sheep cannot sleep, so it counts you, over its fence. You get tired first, and trip; that does
/// it: it sleeps, and turns over.
fn sweet_dreams(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    fx.no_ring();
    let (b, d) = (s.b, s.dir());
    let all = struck(s);
    let homes: Vec<P> = all.iter().map(|y| y.at).collect();
    sleeper(fx, s, &[-4.0]);
    let bed = seg(b, -3.95, -3.3);
    if bed <= 0.0 {
        return;
    }
    let head = pillow(&homes, d);
    great_bed(fx, head, &homes, bed);
    // who is still there as it turns over, and whether it was woken up again
    let left: Vec<You> = all.iter().filter(|y| y.here(2.99)).copied().collect();
    let last = all.iter().filter_map(|y| y.gone).fold(0.0, f64::max);
    let awake = if left.is_empty() && all[0].ball.is_some() {
        Some(last + 0.75)
    } else {
        None
    };
    // the jumps: over on -3, back on -2, over on -1; and on their own beat they catch it
    let mut looks: f64 = 0.0;
    for y in &all {
        let r = Round { c: y.at, dir: d };
        let trip = y.due;
        let over = |at: f64| seg(b, at - 0.36, at + 0.3);
        let (away, u, high) = match b {
            b if b < -2.6 => (over(-3.0), over(-3.0), 2.5),
            b if b < -1.6 => (1.0 - over(-2.0), over(-2.0), 2.1),
            b if b < -0.6 => (over(-1.0), over(-1.0), 1.75),
            _ => {
                let u = seg(b, trip - 0.42, trip);
                (1.0 - u, u, 1.5)
            }
        };
        let down = b >= trip;
        let x = lerp(0.0, 3.8, away);
        let hop = if down { 0.0 } else { high * bump(u) };
        looks += x / 3.8;
        let tired = seg(b, -3.4, -0.4);
        // on your face: flat, legs in the air if you had any
        let flat = f64::from(down) * (1.0 - eo(seg(b, trip + 0.05, trip + 0.3)) * 0.45);
        let whumped = b >= 2.98;
        let crushed = f64::from(whumped) * (0.75 + 0.25 * fade(s.since(3.0), 0.3)) * (1.0 - eio(s.on(3.95, 4.3)));
        let rolled = f64::from(down) * (1.0 - eio(s.on(3.95, 4.3)));
        let pose = Pose {
            off: r.by(x, hop - 0.3 * rolled - 0.2 * crushed),
            lift: 0.5 * hop,
            squash: -0.36 * (flat.max(1.05 * crushed)) + 0.16 * bump(u) * f64::from(!down),
            way: PI / 2.0,
            roll: -d
                * (if down {
                    104.0 * rolled
                } else {
                    24.0 * (u - 0.5) * f64::from(u > 0.0 && u < 1.0)
                }),
            ..Pose::REST
        };
        // the fence: it stands, it is caught, it lies
        let hit = f64::from(b >= trip - 0.1) * eo(seg(b, trip - 0.1, trip + 0.2));
        let stuck = f64::from(y.ball.is_some());
        fence(
            fx,
            up(r.at(1.95 - 0.3 * hit * stuck, -1.15), LOW),
            3,
            pop(seg(b, -3.5, -3.15)),
            -d * stuck * (0.9 * hit + 0.12 * ring(s.since(trip), 2.0, 0.6) * f64::from(down)),
        );
        if let Some(body) = plays(fx, s, y, 0.4, pose) {
            let (open, wide) = if whumped {
                (1.0, 1.3)
            } else if down {
                (0.0, 1.0)
            } else {
                (lerp(1.0, 0.35, tired), 1.0)
            };
            if b > -3.6 && b < 4.2 {
                let look = if whumped {
                    (0.0, 1.0)
                } else {
                    (if away > 0.5 { -d } else { d }, 0.0)
                };
                lids(fx, body, y.lid, open, look, wide);
            }
        }
        if y.gone.is_none_or(|g| g >= trip) && y.ball.is_some() {
            plop(fx, s, r.at(0.7, -0.5), trip, 2.1);
            puffs(fx, r.at(-0.2, -0.8), 1.9, s.on(trip, trip + 0.8), s.seed + 3);
        }
    }
    looks /= all.len() as f64;
    // the sheep: red-eyed; its lids sink with every fall; at 2 it sleeps; at 3 it turns over
    let sinks = [0.0, 0.5, 1.0]
        .iter()
        .map(|&at| eio(seg(b, at + 0.05, at + 0.3)) / 3.0)
        .sum::<f64>();
    let sleeps_ = eio(s.on(1.4, 1.8));
    let mut open = [(1.0 - 0.72 * sinks) * (1.0 - sleeps_); 2];
    let burst = !left.is_empty() && left.iter().all(|y| y.gone.is_some_and(|g| g < 3.3));
    if burst {
        // (what was in its arms is gone)
        open = [open[0].max(pop(s.on(3.42, 3.52))), open[1].max(pop(s.on(3.66, 3.76)))];
    }
    let mut turn_ = 0.0;
    if let Some(w) = awake {
        let was = (1.0 - 0.25 * seg(b, 0.0, 0.4)).max(0.0);
        let shut = if w > 2.0 {
            open[0]
        } else {
            was * (1.0 - seg(b, 0.2, 0.5))
        };
        open = [
            shut.max(pop(seg(b, w, w + 0.15))),
            shut.max(pop(seg(b, w + 0.5, w + 0.65))),
        ];
    }
    let mut at = head;
    let mut flat = 0.0;
    let mut h = LOW;
    if let Some(y) = left.first() {
        // it rolls over: up on its side, and down with all it has, its cheek on you
        turn_ = eio(s.on(2.45, 2.75)) * -0.28 + ei(s.on(2.75, 3.0)) * 1.1;
        let to = (y.at.0 - 1.0 * d, y.at.1 - 2.15);
        let lifts = bump(s.on(2.45, 3.0));
        at = along(head, to, ei(s.on(2.6, 3.0)));
        at.1 -= 0.7 * lifts;
        flat = 0.13 * f64::from(b >= 3.0) * fade(s.since(3.05), 0.25);
        if b > 2.6 {
            h = MID + 1.4;
        }
    }
    let dozes = open[0] + open[1] < 0.15;
    let lost = awake.filter(|&w| b >= w);
    let look = if lost.is_some() {
        let a = angle(head, homes[0]);
        (cos(a), -sin(a))
    } else {
        (d * lerp(-0.1, 1.0, looks), lerp(-0.9, -0.5, looks))
    };
    let sheep = Head {
        at: up(at, h),
        k: 0.86 * pop(seg(b, -3.8, -3.4)).max(0.0),
        roll: d * turn_ * 0.75,
        open,
        look,
        red: 1.0,
        puff: if dozes {
            breath(b)
        } else if lost.is_some() {
            1.0
        } else {
            0.15
        },
        side: -d,
        flat,
    };
    // its legs come over with it: round the first, and on every other one
    let over = ei(s.on(2.72, 3.0));
    let goes = 1.0 - ei(s.on(4.0, 4.3));
    if over > 0.0 && goes > 0.05 {
        for (i, y) in left.iter().enumerate() {
            let r = Round { c: y.at, dir: d };
            let (from, mid, to) = if i == 0 {
                (r.at(-2.9, 1.2), r.at(-3.0, -2.3), r.at(-0.25, -1.45))
            } else {
                let a = angle(y.at, at);
                (
                    polar(y.at, a, dist(y.at, at) - 1.2),
                    polar(y.at, a, 2.6),
                    polar(y.at, a, 1.45),
                )
            };
            let lifted = 3.0 * (1.0 - over);
            leg(
                fx,
                (from.0, from.1 - lifted),
                (mid.0, mid.1 - lifted),
                (to.0, to.1 - lifted),
                goes,
            );
        }
    }
    sheep.draw(fx);
    if !left.is_empty() && b >= 3.0 {
        for (i, y) in left.iter().enumerate() {
            thud(fx, y.at, 3.4, s.since(3.0), s.seed + 40 + i as u64);
        }
        fx.scraps(up(left[0].at, MID + 2.0), s.since(3.0), 1.2, 9, 6.0, WHITE, s.seed + 50);
    }
}

/// A sheep's foreleg as thick as you are: wool from `p` over `q`, and the hoof at `r`.
fn leg(fx: &mut Fx, p: P, q: P, r: P, k: f64) {
    let line = curve(p, q, r, 10);
    let mut t = Tool::new(Place::page(MID + 1.3));
    let (end, way) = along_path(&line, 1.0);
    t.taper(
        &[off(end, way, -0.2, 0.0), off(end, way, 0.85, 0.0)],
        0.4 * k,
        0.5 * k,
        DARK,
    );
    t.taper(&[off(end, way, 0.8, 0.0), off(end, way, 1.4, 0.0)], 0.08, 0.08, GREY_HI)
        .flat();
    for i in 0..=7 {
        let (c, way) = along_path(&line, f64::from(i) / 7.0);
        for side in [-0.27, 0.27] {
            t.dot(off(c, way, 0.0, side * k), 0.33 * k, CREAM);
        }
    }
    t.taper(&line, 0.42 * k, 0.42 * k, CREAM).flat();
    fx.tool(t);
}

// ---- what stays

/// COUNTING SHEEP on the paper: hoofprints up to where you stood and on beyond it; and beside them, coming and going, the
/// prints of paws.
fn tracks(fx: &mut Fx, s: &Strike) {
    let Some(y) = struck(s).first().copied() else { return };
    let r = Round { c: y.at, dir: s.dir() };
    let mud = hex(0x4a2f3c);
    for (i, x) in [-4.6, -3.7, -2.8, 2.6, 3.5, 4.4].into_iter().enumerate() {
        let k = seg(s.b, 0.1 * i as f64, 0.1 * i as f64 + 0.3);
        let p = r.at(x, -1.75 + 0.22 * f64::from(i as u32 % 2));
        for side in [-0.12, 0.12] {
            fx.stain()
                .oval((p.0, p.1 + side), 0.24, 0.09, 0.35 * side.signum(), mud, 0.75 * k);
        }
    }
    let k = seg(s.b, 1.5, 2.2);
    for (i, x) in [-4.3, -3.2, -2.1].into_iter().enumerate() {
        let p = r.at(x, -2.75 + 0.3 * f64::from(i as u32 % 2));
        fx.stain().oval(p, 0.2, 0.24, 0.0, mud, 0.75 * k);
        for a in [-0.9, -0.3, 0.3, 0.9] {
            let toe = polar(p, r.way(0.0) + a, 0.38);
            fx.stain().disc(toe, 0.09, mud, 0.75 * k);
        }
    }
}

/// CONTAGIOUS on the paper: one of the notes has not woken up. It is printed there with its lids shut and a nightcap on.
fn fast_asleep(fx: &mut Fx, s: &Strike) {
    let Some(y) = struck(s).first().copied() else { return };
    let r = Round { c: y.at, dir: s.dir() };
    let a = s.on(3.7, 4.3);
    let c = r.at(-2.7, -1.5);
    let d = s.dir();
    let to = |x: f64, y: f64| (c.0 + d * x, c.1 - y);
    let all = |pts: &[P]| -> Vec<P> { pts.iter().map(|&(x, y)| to(x, y)).collect() };
    let mut pen = fx.paper();
    pen.line(to(-0.84, 0.1), to(-0.84, 2.3), 0.24, NOTE, a)
        .oval(c, 1.0, 0.74, -0.25 * d, NOTE, a);
    for x in [-0.42, 0.36] {
        let lash = [
            (x - 0.26, 0.06),
            (x - 0.15, -0.08),
            (x, -0.13),
            (x + 0.15, -0.08),
            (x + 0.26, 0.06),
        ];
        pen.stroke(&all(&lash), 0.13, 0.13, WHITE, a);
    }
    pen.poly(
        &all(&[
            (-0.8, 0.5),
            (0.95, 0.72),
            (1.3, 1.1),
            (1.62, 0.5),
            (1.9, 0.62),
            (1.5, 1.66),
            (0.6, 1.62),
        ]),
        INK,
        a,
    )
    .poly(
        &all(&[
            (-0.6, 0.55),
            (0.85, 0.72),
            (1.28, 1.24),
            (1.7, 0.7),
            (1.42, 1.54),
            (0.62, 1.5),
        ]),
        TEAL,
        a,
    )
    .poly(&all(&[(-0.08, 0.6), (0.4, 0.66), (0.95, 1.5), (0.62, 1.5)]), ROSE, a)
    .stroke(&all(&[(-0.82, 0.42), (0.1, 0.62), (0.98, 0.64)]), 0.42, 0.42, INK, a)
    .stroke(&all(&[(-0.78, 0.43), (0.1, 0.62), (0.94, 0.64)]), 0.27, 0.27, WHITE, a)
    .disc(to(1.76, 0.5), 0.3, INK, a)
    .disc(to(1.76, 0.5), 0.21, WHITE, a);
}

/// SWEET DREAMS on the paper: a patch of the quilt under each that fell, and the fence it fell over.
fn patches(fx: &mut Fx, s: &Strike) {
    let a = 0.9 * s.on(3.4, 4.2);
    if a <= 0.0 {
        return;
    }
    for (i, y) in struck(s).iter().enumerate() {
        let r = Round { c: y.at, dir: s.dir() };
        let turn_ = 0.35 * rnd2(s.seed, i as u64);
        let c = r.at(-2.3, -1.35);
        let square = |k: f64| -> Vec<P> {
            (0..4)
                .map(|q| polar(c, turn_ + PI * (0.25 + 0.5 * f64::from(q)), k))
                .collect()
        };
        let col = if i % 2 == 0 { ROSE } else { TEAL };
        fx.paper()
            .poly(&square(1.25), hex(0x0f4a56), a)
            .poly(&square(1.12), col, a);
        let hem = square(0.9);
        for q in 0..4 {
            for v in [0.2, 0.5, 0.8] {
                let (p, to) = (hem[q], hem[(q + 1) % 4]);
                fx.paper()
                    .line(along(p, to, v - 0.08), along(p, to, v + 0.08), 0.07, CREAM, a);
            }
        }
        // two pickets of the fence, flat
        for (x, y, an) in [(2.3, -1.55, 0.5), (2.9, -0.9, 0.2)] {
            let (p, an) = (r.at(x, y), r.way(0.0) + s.dir() * (an + turn_));
            let plank = |w: f64, l: f64| -> Vec<P> {
                [(-l, -w), (0.6 * l, -w), (l, 0.0), (0.6 * l, w), (-l, w)]
                    .iter()
                    .map(|&(on, across)| off(p, an, on, across))
                    .collect()
            };
            fx.paper()
                .poly(&plank(0.26, 0.84), INK, a)
                .poly(&plank(0.18, 0.74), WHITE, a);
        }
    }
}

/// What a ball keeps: a tuft of the fleece that hung over it, and the nightcap, too small and askew.
fn souvenirs(fx: &mut Fx, w: &Kept) {
    if w.gone.is_some() {
        return;
    }
    for &(level, age) in &w.had {
        let k = pop(seg(age / w.beat, 4.3, 4.6)).max(0.0) * w.size;
        let h = MID + 0.4 + w.lift;
        if k < 0.05 {
            continue;
        }
        if level == Some(Level::Lv2) {
            let mut t = Tool::new(Place::facing(up(w.at, h), w.roll + 0.75).scaled(k, k));
            t.dot((-0.24, 0.96), 0.24, CREAM)
                .dot((0.24, 0.96), 0.24, CREAM)
                .dot((0.0, 1.12), 0.28, CREAM);
            fx.tool(t);
        } else {
            let tilt = w.roll - 0.3;
            let mut cap = Cap::on(1.0, 0.0);
            (cap.k, cap.puff) = (0.62, 0.05);
            let at = polar(w.at, tilt - PI / 2.0, 0.5 * k);
            cap.draw(
                fx,
                Body {
                    at: up(at, h),
                    r: k,
                    roll: tilt,
                },
            );
        }
    }
}
