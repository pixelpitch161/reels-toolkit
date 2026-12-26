//! BASS FLUTE's show ([`Show`]): its head joint is bent like the handle of an umbrella, and so it is one: a gentleman in
//! cobalt and white with a bowler, who means so well that nobody survives it dry.
//!
//! - Ordinary, Allow me (wave, area): three endings. Round you go: it opens under the enemy, seen from above, and that runs
//!   round on its rim, faster and faster, bowls over whoever stands beside it, and goes on when the umbrella stops dead.
//!   Shelter: rain on everybody; it opens over the enemy alone, bows to it, and empties its whole brim on it. The
//!   tablecloth: whipped out from under the enemy, and that has not moved; one tap with the tip, and over it goes.
//! - LV2, AFTER YOU (freeze): both step to the left, both to the right, both to the left: bump. After you; no, after you. It
//!   goes on through the enemy's whole lost turn, while a queue of notes grows behind each of them.
//! - LV3, RUSH HOUR (swarm): the city in the rain from straight above. Dark umbrellas all hurry one way, and the enemy is
//!   thrown from one cloth on to the next; one yellow one goes the other way, and has lost its briefcase.
//! - LOW, ONE DROP (wave): it rains until the printed notes melt. The enemy creeps under one of them as if that were an
//!   umbrella; it runs down over it, and takes its colour along. Then the sun; and one drop, on the gentleman.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, P3, Pen, Place, Pose, Show, Strike, Tool, WHITE, Wants, Wear,
    Worn, blob, hex, land, mix, up,
};

use super::parts::{CREAM, CREAM_LO, Eyes, STEEL, STEEL_LO};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(allow_me).hit(Hit::NONE).cold(),
    lv2: Act::new(after_you).cold().marks(treads),
    lv3: Act::new(rush_hour).cold().marks(wet_shoes),
    low: Act::new(one_drop)
        .cold()
        .marks(run_ink)
        .camera(Wants::Shooter((-0.4, -0.8), 2.4), 3.5, 3.95),
    wears: Some(worn),
};

// ---- the umbrella

/// Its cloth in turn, the blue one's lit fold; water and the light on it.
const COBALT: Col = hex(0x0a5cf0);
const COBALT_LO: Col = hex(0x0a3ab0);
const CLOTH: Col = hex(0xf6f9ff);
const WATER: Col = hex(0x7cc4ff);
/// The bowler's felt, the light on it and its ribbon.
const FELT: Col = hex(0x2a2542);
const FELT_HI: Col = hex(0x837ca8);

/// An open umbrella from straight above: eight panels round its tip.
#[derive(Clone, Copy)]
struct Canopy {
    at: P3,
    /// How long its ribs are, how far it is open (1) and how far it is turned.
    r: f64,
    open: f64,
    turn: f64,
    /// Its panels in turn, and the seam along its hem and its ribs, if it has one.
    cols: [Col; 2],
    seam: Option<Col>,
    /// Which way its tip leans over the page and how far (radians): the side we see of it then.
    tilt: (f64, f64),
    /// How far its panels have run into one colour as it spins, 0 to 1.
    blur: f64,
}

impl Canopy {
    /// The gentleman's own: cobalt and white.
    fn own(at: P3, r: f64) -> Canopy {
        Canopy {
            at,
            r,
            open: 1.0,
            turn: 0.0,
            cols: [COBALT, CLOTH],
            seam: None,
            tilt: (0.0, 0.0),
            blur: 0.0,
        }
    }

    fn draw(&self, fx: &mut Fx) {
        if self.r < 0.08 {
            return;
        }
        let r = self.r * lerp(0.34, 1.0, self.open);
        let (axis, lean) = self.tilt;
        // a point `d` out at the angle `a` and `h` over its hem, as it is seen with its tip leaning over
        let at = |a: f64, d: f64, h: f64| -> P {
            let (on, across) = (d * cos(a - axis), d * sin(a - axis));
            off((0.0, 0.0), axis, on * cos(lean) + h * sin(lean), across)
        };
        let tall = 0.55 * self.r;
        let hub = at(0.0, 0.0, tall);
        let dip = lerp(0.42, 0.86, self.open);
        // (its own page is the page: x to the right, y down)
        let place = Place {
            at: self.at,
            x: (1.0, 0.0),
            y: (0.0, 1.0),
        };
        let rib = |i: u32| self.turn + f64::from(i) * TAU / 8.0;
        let hem = |i: u32, r: f64| -> Vec<P> {
            let mid = rib(i) + TAU / 16.0;
            curve(at(rib(i), r, 0.0), at(mid, dip * r, 0.0), at(rib(i + 1), r, 0.0), 4)
        };
        let round = |more: f64| -> Vec<P> { (0..8).flat_map(|i| hem(i, r + more)).collect() };
        let mut t = Tool::new(place);
        t.slab(&round(0.07), INK).flat();
        if let Some(seam) = self.seam {
            t.slab(&round(0.0), seam).flat();
        }
        let inner = if self.seam.is_some() { r - 0.17 } else { r };
        for i in 0..8 {
            let mut panel = vec![hub];
            panel.extend(hem(i, inner));
            let own = self.cols[i as usize % 2];
            t.slab(&panel, mix(own, mix(self.cols[0], self.cols[1], 0.5), 0.85 * self.blur));
        }
        if let Some(seam) = self.seam {
            for i in 0..4 {
                t.taper(&[at(rib(2 * i), inner, 0.0), hub], 0.045, 0.045, seam).flat();
            }
        }
        t.dot(hub, 0.24 * lerp(1.0, 0.8, lean), INK)
            .flat()
            .dot(hub, 0.18, STEEL)
            .dot((hub.0 - 0.05, hub.1 - 0.06), 0.07, WHITE)
            .flat();
        fx.tool(t);
        if self.blur > 0.3 {
            // the streaks that a spin draws
            for (i, d) in [0.42, 0.68, 0.9].into_iter().enumerate() {
                let a = self.turn * 0.31 + 2.1 * i as f64;
                fx.arc3(
                    self.at,
                    d * r,
                    a,
                    a + 2.6,
                    0.2,
                    if i == 1 { COBALT } else { WHITE },
                    0.55 * self.blur,
                );
            }
        }
    }
}

/// A bowler, the middle of its brim at `place`.
fn bowler(fx: &mut Fx, place: Place, k: f64) {
    let mut t = Tool::new(place.scaled(k, k));
    let half = [(0.56, 0.0), (0.6, 0.24), (0.52, 0.52), (0.3, 0.7), (0.0, 0.76)];
    let mut crown: Vec<P> = half.to_vec();
    crown.extend(half.iter().rev().skip(1).map(|p| (-p.0, p.1)));
    t.slab(&smooth(&crown, 3), FELT)
        .bar(-0.585, 0.02, 0.585, 0.22, CREAM)
        .flat()
        .taper(
            &smooth(&[(-0.42, 0.34), (-0.32, 0.54), (-0.1, 0.65)], 3),
            0.055 * k,
            0.04 * k,
            FELT_HI,
        )
        .flat();
    let brim = smooth(
        &[
            (-0.94, 0.16),
            (-0.8, 0.0),
            (-0.4, -0.05),
            (0.4, -0.05),
            (0.8, 0.0),
            (0.94, 0.16),
        ],
        3,
    );
    t.taper(&brim, 0.1 * k, 0.1 * k, FELT);
    t.taper(&brim[2..11], 0.035 * k, 0.035 * k, FELT_HI).flat();
    fx.tool(t);
}

/// The umbrella from the side, its handle down: a dome of four panels on the flute that is its shaft, its bowler on its tip.
#[derive(Clone, Copy)]
struct Brolly {
    /// Where its ribs meet, and how far it leans to where it looks (radians).
    at: P3,
    lean: f64,
    dir: f64,
    k: f64,
    /// How far it is open, 0 to 1.
    open: f64,
    /// How far its bowler is lifted off its tip, and how far that is tilted forward; none without one.
    hat: Option<(f64, f64)>,
    /// How far down a white streak has run through its blue, 0 to 1.
    streak: f64,
}

/// How long its ribs reach to the side and how deep its dome is; how long its shaft is, down to the bend.
const SPAN: f64 = 2.75;
const DEEP: f64 = 1.45;
const SHAFT: f64 = 4.1;

impl Brolly {
    fn place(&self) -> Place {
        Place::facing(self.at, self.lean * self.dir).scaled(self.k * self.dir, self.k)
    }

    /// The end of its rib `j` (-2 to 2, 2 the one toward where it looks), on its own page.
    fn tip(&self, j: f64) -> P {
        let o = self.open.clamp(0.0, 1.1);
        let (wide, deep) = (lerp(0.5, SPAN, o), lerp(2.7, DEEP, o));
        let a = j * PI / 4.0;
        (wide * sin(a), -deep - 0.09 * wide * cos(a))
    }

    /// Where the water runs off it: the end of its foremost rib.
    fn brim(&self) -> P {
        self.place().point(self.tip(2.0))
    }

    fn draw(&self, fx: &mut Fx) {
        if self.k < 0.05 {
            return;
        }
        let (place, k) = (self.place(), self.k);
        let mut t = Tool::new(place);
        // the flute: its bent head for a handle, its keys
        let bend = smooth(
            &[
                (0.0, -SHAFT + 0.5),
                (0.0, -SHAFT),
                (0.14, -SHAFT - 0.42),
                (0.52, -SHAFT - 0.6),
                (0.9, -SHAFT - 0.42),
                (1.0, -SHAFT - 0.02),
            ],
            4,
        );
        t.rod((0.0, 0.0), (0.0, -SHAFT + 0.4), 0.13 * k, STEEL).metal();
        t.taper(&bend, 0.15 * k, 0.19 * k, STEEL);
        for y in [2.55, 2.95, 3.35] {
            t.dot((0.1, -y), 0.17 * k, STEEL_LO)
                .dot((0.1, -y + 0.03), 0.09 * k, WHITE)
                .flat();
        }
        let o = self.open.clamp(0.0, 1.0);
        let rib = |j: f64| -> Vec<P> {
            let e = self.tip(j);
            (0..=7)
                .map(|i| f64::from(i) / 7.0)
                .map(|u| {
                    // a dome as it stands open, straight folds as it is shut
                    let (dx, dy) = (sin(u * PI / 2.0), 1.0 - cos(u * PI / 2.0));
                    (e.0 * lerp(sin(PI * (0.06 + 0.8 * u)), dx, o), e.1 * lerp(u, dy, o))
                })
                .collect()
        };
        let panel = |j: f64| -> Vec<P> {
            let (mut pts, next) = (rib(j), rib(j + 1.0));
            let (p, q) = (pts[pts.len() - 1], next[next.len() - 1]);
            let sag = along(p, q, 0.5);
            pts.extend(curve(p, (sag.0, sag.1 + 0.42 * o), q, 5).into_iter().skip(1));
            pts.extend(next.into_iter().rev().skip(1));
            pts
        };
        t.taper(&[(0.0, 0.0), (0.0, 0.42)], 0.11 * k, 0.06 * k, STEEL);
        for (i, j) in [-2.0, -1.0, 0.0, 1.0].into_iter().enumerate() {
            // (shut, its white panels lie folded under the blue ones)
            let white = mix(COBALT_LO, CLOTH, seg(o, 0.1, 0.35));
            t.slab(&panel(j), if i % 2 == 0 { COBALT } else { white });
        }
        if self.streak > 0.02 {
            let end = lerp(-0.3, -2.75, self.streak);
            let run = smooth(&[(0.02, -0.05), (-0.14, 0.5 * end), (-0.04, end)], 4);
            t.taper(&run, 0.16 * k, 0.24 * k, WHITE).flat();
        }
        if o < 0.2 {
            t.bar(-0.5, -1.9, 0.5, -1.62, CREAM_LO);
        } else {
            for j in -2..=2 {
                t.dot(self.tip(f64::from(j)), 0.09 * k, STEEL);
            }
        }
        fx.tool(t);
        if let Some((lift, tip)) = self.hat {
            let p = place.point((0.1 + 0.35 * tip, 0.26 + lift));
            bowler(
                fx,
                Place::facing(up(p, self.at.2 + 0.1), (self.lean + tip) * self.dir).scaled(self.dir, 1.0),
                1.05 * k,
            );
        }
    }
}

/// The umbrella rolled up and on its feet, or rather its tip, handle up and its bowler on that: the gentleman himself.
#[derive(Clone, Copy)]
struct Gent {
    /// Where its tip stands, and how far it leans to where it looks (radians).
    at: P3,
    lean: f64,
    dir: f64,
    k: f64,
    /// How far its bowler is lifted off its handle, and how far that is tilted forward; none without one.
    hat: Option<(f64, f64)>,
    /// Whether it has a pale edge all round, for a dark page.
    edge: bool,
}

impl Gent {
    /// As it stands at `at`, looking to `dir`.
    fn at(at: P3, dir: f64) -> Gent {
        Gent {
            at,
            lean: 0.0,
            dir,
            k: 1.0,
            hat: Some((0.0, 0.0)),
            edge: false,
        }
    }

    fn place(&self) -> Place {
        Place::facing(self.at, self.lean * self.dir).scaled(self.k * self.dir, self.k)
    }

    fn draw(&self, fx: &mut Fx) {
        if self.k < 0.05 {
            return;
        }
        let (place, k) = (self.place(), self.k);
        let mut t = Tool::new(place);
        if self.edge {
            let round = [(0.0, 0.4), (0.0, 0.9), (0.0, 1.45), (0.0, 2.05), (0.0, 2.6)];
            for (p, r) in round.iter().zip([0.2, 0.44, 0.58, 0.55, 0.34]) {
                t.dot(*p, r * k, CREAM).flat();
            }
            t.taper(&round[1..4], 0.44 * k, 0.55 * k, CREAM).flat();
        }
        t.taper(&[(0.0, 0.0), (0.0, 0.7)], 0.07 * k, 0.12 * k, STEEL);
        // the flute's bent head
        let bend = smooth(
            &[
                (0.0, 2.5),
                (0.0, 3.1),
                (0.1, 3.55),
                (0.46, 3.8),
                (0.84, 3.62),
                (0.98, 3.16),
            ],
            4,
        );
        t.taper(&bend, 0.17 * k, 0.22 * k, STEEL).metal();
        // its cloth rolled tight round it, a white fold winding up between the blue
        let half = [
            (0.12, 0.45),
            (0.34, 0.85),
            (0.48, 1.45),
            (0.46, 2.0),
            (0.3, 2.5),
            (0.17, 2.75),
        ];
        let mut roll: Vec<P> = half.to_vec();
        roll.extend(half.iter().rev().map(|p| (-p.0, p.1)));
        t.slab(&smooth(&roll, 2), COBALT);
        let fold = |y: f64, w: f64| {
            [
                (-w, y),
                (0.0, y + 0.2),
                (w, y + 0.62),
                (w * 0.96, y + 0.92),
                (0.0, y + 0.5),
                (-w, y + 0.26),
            ]
        };
        t.slab(&fold(0.75, 0.33), CLOTH).slab(&fold(1.72, 0.44), CLOTH);
        t.slab(&[(-0.47, 1.42), (0.5, 1.56), (0.5, 1.84), (-0.47, 1.7)], CREAM_LO)
            .dot((0.2, 1.66), 0.1 * k, INK)
            .flat();
        fx.tool(t);
        if let Some((lift, tip)) = self.hat {
            let p = place.point((0.44 + 0.3 * tip, 3.96 + lift));
            bowler(
                fx,
                Place::facing(up(p, self.at.2 + 0.1), (self.lean + tip) * self.dir).scaled(self.dir, 1.0),
                1.1 * k,
            );
        }
    }
}

/// How far through its `life` a thing is that started `age` seconds ago: below 0, and so not there, before it does.
fn through(age: f64, life: f64) -> f64 {
    if age < 0.0 { -1.0 } else { age / life }
}

// ---- whom it strikes

/// Nothing one sees, in balls.
const HAIR: f64 = 1e-4;

/// The ball a blow of the turn strikes, and when (beats).
#[derive(Clone, Copy)]
struct Him {
    ball: usize,
    c: P,
    b: f64,
    glass: Col,
    /// The blow bursts it, or a dome takes it.
    popped: bool,
    domed: bool,
    /// When a later note of the turn takes it off the page, if one does.
    leaves: Option<f64>,
}

impl Him {
    fn of(s: &Strike, b: &Blow) -> Him {
        let leaves = (s.blows.iter())
            .filter(|o| o.ball == b.ball && o.popped)
            .map(|o| 0.5 * o.slot as f64);
        Him {
            ball: b.ball,
            c: b.at,
            b: 0.5 * b.slot as f64,
            glass: b.glass,
            popped: b.popped,
            domed: b.shielded,
            leaves: leaves.reduce(f64::min),
        }
    }

    /// Whether it is on the page at the beat `b`.
    fn here(&self, b: f64) -> bool {
        self.leaves.is_none_or(|t| b < t)
    }

    fn lid(&self) -> Col {
        mix(self.glass, INK, 0.4)
    }

    /// Its eyes, where the ball is moved by `off_`, rolled by `roll` (radians) and `k` big.
    fn eyes(&self, fx: &mut Fx, s: &Strike, (off_, roll, k): (P, f64, f64), look: P, open: f64, wide: f64) {
        if self.here(s.b) {
            let eyes = Eyes {
                look,
                open,
                wide,
                lid: self.lid(),
            };
            eyes.draw(fx, up((self.c.0 + off_.0, self.c.1 + off_.1), MID + 0.3), k, roll);
            // (a hair out of its place, by which [`jam`] knows that it is in another act and has its eyes there)
            let off = (HAIR, 0.0);
            fx.pose(self.ball, Pose { off, ..Pose::REST });
        }
    }
}

/// The ball the turn is about: what is struck on the one, if anything is.
fn first(s: &Strike) -> Option<Him> {
    s.blows.iter().find(|b| b.slot == 0).map(|b| Him::of(s, b))
}

/// Where the turn is about, whoever stands there.
fn spot(s: &Strike) -> P {
    first(s).map_or_else(|| s.spot(), |h| h.c)
}

/// The others that the blast reaches, each once.
fn others(s: &Strike) -> Vec<Him> {
    let mut out: Vec<Him> = Vec::new();
    for b in s.blows.iter().filter(|b| b.slot > 0 && b.kind == HitKind::Ring) {
        if out.iter().all(|o| o.ball != b.ball) {
            out.push(Him::of(s, b));
        }
    }
    out
}

/// The way from `c` with the most room round it.
fn free_way(s: &Strike, c: P, from: f64, long: f64) -> f64 {
    let room = |a: f64| -> f64 {
        let p = polar(c, a, long);
        let edge = (p.0 - 1.4)
            .min(s.page.0 - 1.4 - p.0)
            .min(p.1 - 1.4)
            .min(s.page.1 - 1.4 - p.1);
        let balls = (s.foes.iter().chain(&s.mates))
            .filter(|o| dist(o.at, c) > 0.5)
            .map(|o| dist(o.at, p) - 1.8);
        balls.fold(edge, f64::min).min(2.0)
    };
    (0..12)
        .map(|i| from + f64::from(i) * TAU / 12.0)
        .max_by(|a, b| room(*a).total_cmp(&room(*b)))
        .unwrap_or(from)
}

// ---- rain

/// Rain: every few balls of the page one thick drop at a time, that falls its whole way and lands. `a` is how many of them
/// fall (1 all), `lean` how far the wind drives them, `wet` where they do.
fn rain(fx: &mut Fx, s: &Strike, a: f64, lean: f64, wet: impl Fn(P) -> bool) {
    const CELL: f64 = 2.75;
    /// How long a drop takes to come round, how long it is in sight, how far it falls and how long its stroke is.
    const ROUND: f64 = 0.8;
    const FALLS: f64 = 0.36;
    const FAR: f64 = 6.0;
    const LONG: f64 = 0.95;
    if a <= 0.0 {
        return;
    }
    let (nx, ny) = ((s.page.0 / CELL) as u64, (s.page.1 / CELL) as u64);
    for i in 0..nx * ny {
        let at = s.t / ROUND + rnd(s.seed, i);
        let (n, age) = (at.floor(), ROUND * (at - at.floor()));
        let one = s.seed + 7919 * n as u64 + 131 * i;
        let land = (
            CELL * ((i % nx) as f64 + 0.15 + 0.7 * rnd(one, 1)),
            CELL * ((i / nx) as f64 + 0.15 + 0.7 * rnd(one, 2)),
        );
        if rnd(one, 3) > a || !fx.seen(land, 4.0) || !wet(land) {
            continue;
        }
        if age < FALLS {
            let on = FAR * (1.0 - age / FALLS);
            let p = |d: f64| (land.0 - lean * d, land.1 - d);
            fx.band(
                MID + 3.0,
                vec![(p(on + LONG), 0.05), (p(on), 0.13)],
                hex(0x4a6a9c),
                0.0,
                true,
                0.59,
            );
            fx.band(
                MID + 3.0,
                vec![(p(on + LONG), 0.02), (p(on), 0.095)],
                hex(0xeef7ff),
                0.0,
                false,
                1.0,
            );
        } else {
            let u = seg(age, FALLS, FALLS + 0.2);
            fx.light()
                .ring(land, 0.1 + 0.4 * u, 0.09, hex(0xe4f3ff), 0.85 * (1.0 - u));
        }
    }
}

// ---- Allow me

fn allow_me(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    match s.nth % 3 {
        0 => round_you_go(fx, s),
        1 => shelter(fx, s),
        _ => tablecloth(fx, s),
    }
}

/// How the brim strikes, and how the neighbours are struck in passing.
const UP: Hit = Hit {
    star: 0.0,
    light: 0.7,
    dust: 0.6,
    ..Hit::FULL
};

/// Its hits, all drawn as `on` (on the one) and `later` say.
fn hits(fx: &mut Fx, s: &Strike, on: Hit, later: Hit) {
    for b in &s.blows {
        land(fx, s, b, if b.slot == 0 { &on } else { &later });
    }
}

/// How big the canopy is under its rider, and how far out that rides.
const BRIM: f64 = 2.6;
const RIDES: f64 = 1.75;
/// When it stops dead, and when its rider notices.
const STOPS: f64 = 2.5;
const FLIES: f64 = 3.0;

/// How often it has gone round by the beat `b`, from the beat 1: faster and faster.
fn turns(b: f64) -> f64 {
    let w = |b: f64| 0.9 * b + 0.24 * b * b;
    w((b - 0.3).max(0.0)) - w(0.7)
}

/// The first time: it slides in open under the enemy, lifts it and spins, as a juggler's umbrella does with a ball.
fn round_you_go(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    let c = spot(s);
    let him = first(s);
    let near = others(s);
    // it goes round so that it comes by the neighbour on the beat that strikes that one
    let at_one = near.first().map_or(-0.4 * dir, |o| angle(c, o.c));
    let spin = |b: f64| at_one + dir * TAU * turns(b);
    let home = (s.me.0 + 2.4 * dir, s.me.1 + 1.3);
    if s.b < -3.0 {
        // a tap with the tip
        let k = pop(s.on(-4.0, -3.7));
        let tap = bump(s.on(-3.6, -3.2));
        let mut g = Gent::at(up((home.0, home.1 - 0.5 * tap), MID + 0.6), dir);
        g.k = 0.9 * k;
        g.lean = 0.18 * tap;
        g.draw(fx);
    } else {
        // ... and it is open, and slides over the page
        let go = eio(s.on(-2.5, -1.0));
        let from = (home.0, home.1 - 1.3);
        let at = along(from, c, go);
        let fwup = pop(s.on(-3.0, -2.7));
        let lift = pop(s.on(-0.04, 0.12)).max(0.0);
        let mut u = Canopy::own(up(at, LOW), lerp(1.95, BRIM, lift) * fwup);
        u.turn = if s.b < 0.3 {
            spin(0.3) - dir * 1.6 * (0.3 - s.b).min(2.5)
        } else {
            spin(s.b.min(STOPS))
        };
        u.blur = s.on(1.3, 2.0) * f64::from(s.b < STOPS);
        if s.b >= STOPS {
            u.turn += 0.14 * ring(s.since(STOPS), 5.0, 0.35);
        }
        // its top is empty: it looks there, and there
        let looks = eio(s.on(3.2, 3.4)) - 2.0 * eio(s.on(3.55, 3.75));
        u.tilt = (free_way(s, c, 0.5 * PI + 0.6 * dir, 4.3), 0.6 * looks);
        u.open = 1.0 - ei(s.on(4.0, 4.4));
        u.draw(fx);
    }
    hits(fx, s, UP, Hit { star: 0.6, ..UP });
    let away = free_way(s, c, 0.5 * PI + 0.6 * dir, 4.3);
    match him {
        Some(h) if h.popped => splinters(fx, s, &h, spin),
        Some(h) if !h.domed => rides(fx, s, &h, &near, spin, away),
        _ => {}
    }
}

/// The enemy on the rim: round and round; and when the umbrella stops, it does not. Then off it goes, to `away`.
fn rides(fx: &mut Fx, s: &Strike, h: &Him, near: &[Him], spin: impl Fn(f64) -> f64, away: f64) {
    if s.b < 0.0 {
        return;
    }
    // out to the rim, and out over it where it bowls its neighbour over
    let reach = near
        .first()
        .map_or(0.0, |o| (dist(h.c, o.c) - 1.9 - RIDES).clamp(0.0, 1.3));
    let out = |b: f64| RIDES * eio(seg(b, 0.3, 0.8)) + reach * bump(seg(b, 0.75, 1.25));
    let at = |b: f64| polar((0.0, 0.0), spin(b), out(b));
    let rolls = |b: f64| 360.0 * s.dir() * turns(b.max(0.3));
    let mut pose = Pose {
        off: at(s.b),
        lift: 0.7 * pop(s.on(0.0, 0.2)),
        roll: rolls(s.b),
        ..Pose::REST
    };
    if s.b < FLIES {
        if s.b > 0.8 {
            for i in 1..4 {
                let p = at(s.b - 0.05 * f64::from(i));
                let there = up((h.c.0 + p.0, h.c.1 + p.1), MID - 0.1);
                fx.ghost(1 - s.side, there, 0.95, 0.5 - 0.11 * f64::from(i));
            }
        }
        (pose.squash, pose.way) = (-0.1 * s.on(0.8, 1.4), spin(s.b));
    } else {
        // over the rim, down on the page, once more up, and home it rolls
        let (from, lies) = (at(FLIES), polar((0.0, 0.0), away, 4.3));
        let u = s.on(FLIES, FLIES + 0.4);
        let over = polar(from, spin(FLIES) + 0.5 * PI * s.dir(), 2.2);
        let back = eio(s.on(3.95, 4.42));
        let (p, _) = along_path(&curve(from, over, lies, 12), u);
        pose.off = along(p, (0.0, 0.0), back);
        pose.lift = 0.7 * (1.0 - u) + 2.4 * bump(u) + 0.8 * bump(s.on(3.4, 3.62));
        pose.roll = rolls(FLIES) + 400.0 * s.dir() * eo(s.on(FLIES, 3.7)) * (1.0 - back);
        let lands = s.since(FLIES + 0.4);
        (pose.squash, pose.way) = (-0.2 * fade(lands, 0.2), 0.5 * PI);
        fx.dust((h.c.0 + lies.0, h.c.1 + lies.1), 1.5, through(lands, 0.45), s.seed + 4);
    }
    fx.pose(h.ball, pose);
    for o in near.iter().filter(|o| !o.popped && !o.domed) {
        // bowled over: right round, and back
        let u = s.on(o.b, o.b + 1.1);
        let way = spin(1.0) + 0.5 * s.dir();
        fx.pose(
            o.ball,
            Pose {
                off: polar((0.0, 0.0), way, 0.8 * bump(eo(u))),
                roll: 360.0 * s.dir() * eio(u),
                ..Pose::REST
            },
        );
    }
}

/// Of one that burst only the splinters go round, all in their places, as if it were still there; and drop off.
fn splinters(fx: &mut Fx, s: &Strike, h: &Him, spin: impl Fn(f64) -> f64) {
    const N: u32 = 7;
    const DROP: f64 = 1.5;
    let there = eo(s.on(0.12, 0.45)) * (1.0 - s.on(3.0, 3.6));
    let slides = s.since(DROP);
    let (out, falls) = (
        2.0 + 1.5 * eo(seg(slides, 0.0, 0.35)),
        1.2 * bump(seg(slides, 0.0, 0.3)),
    );
    for i in 0..N {
        let a = spin(s.b.min(DROP)) + f64::from(i) * TAU / f64::from(N);
        let p = polar(h.c, a, out * there.max(0.3));
        let on_top = if s.b < DROP { 1.5 } else { 0.4 + falls };
        let lies = 0.9 * rnd2(s.seed, u64::from(i)) * eo(seg(slides, 0.0, 0.35));
        let mut t = Tool::new(Place::along(up(p, on_top), a + 0.5 * PI + lies).scaled(there, there));
        t.slab(
            &[(-0.5, -0.3), (0.62, -0.12), (0.2, 0.5), (-0.36, 0.34)],
            mix(h.glass, WHITE, 0.35),
        )
        .slab(&[(-0.26, -0.12), (0.28, 0.0), (0.02, 0.26)], WHITE)
        .flat();
        fx.tool(t);
    }
}

// ---- it shelters you

/// The second time: it rains on everybody, and it opens over the enemy alone. Then it tips to greet it.
fn shelter(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    let c = spot(s);
    let him = first(s);
    let gone = him.is_none_or(|h| h.popped);
    let q = |x: f64, y: f64| (c.0 + dir * x, c.1 + y);
    let opens = pop(s.on(-1.0, -0.75));
    rain(fx, s, 1.0 - s.on(-0.1, 0.5), 0.22 * dir, |p| {
        opens < 0.5 || (p.0 - c.0).abs() > 2.4 || (p.1 - c.1).abs() > 2.0
    });
    // it hops along on its handle, shut; then it stands beside the enemy, and its cloth over it
    let from = (s.me.0 + 2.2 * dir, s.me.1 - 2.2);
    let stands = q(-1.45, -3.35);
    let go = s.on(-3.0, -1.35);
    let hops = bump(4.0 * go - (4.0 * go).floor()) * f64::from(go < 1.0);
    let mut u = Brolly {
        at: up(along(from, stands, eio(go)), MID + 1.2),
        lean: lerp(0.0, 0.17, opens),
        dir,
        k: pop(s.on(-3.4, -3.1)),
        open: opens,
        hat: Some((0.12 * hops, 0.0)),
        streak: 0.0,
    };
    u.at.1 -= 0.7 * hops;
    u.lean += 0.12 * hops;
    // how far it tips: on the one, all at once; and where nobody is left to greet, once more, ever so carefully
    let mut tips = ei(s.on(-0.3, 0.0)) * (1.0 - eio(s.on(0.5, 0.75)));
    if gone {
        tips = tips.max((0.45 * eio(s.on(0.85, 1.2)) + 0.55 * ei(s.on(1.36, 1.5))) * (1.0 - eio(s.on(2.0, 2.4))));
    }
    u.lean += 0.62 * tips;
    let shakes = if gone { 0.0 } else { bump(s.on(0.72, 1.45)) };
    u.lean += 0.26 * shakes * sin(TAU * 4.5 * s.now);
    u.open -= 0.3 * shakes * (0.5 + 0.5 * cos(TAU * 4.5 * s.now));
    // (it stands back, so that its brim is over the enemy's nose)
    let back = eio(s.on(0.5, 0.8));
    u.at.0 -= dir * (0.75 * back + 0.1 * tips);
    let greets = eio(s.on(1.85, 2.05)) * (1.0 - eio(s.on(2.45, 2.65)));
    u.hat = Some((
        0.8 * greets + 0.5 * fade(s.since(0.0), 0.3) * f64::from(s.b >= 0.0),
        0.45 * greets,
    ));
    u.draw(fx);
    let brim = u.brim();
    if shakes > 0.02 {
        for (i, x) in [-1.0, 0.0, 1.0].into_iter().enumerate() {
            fx.arc3(
                u.at,
                3.2 + 0.25 * x,
                -2.7 + 0.9 * i as f64,
                -2.3 + 0.9 * i as f64,
                0.16,
                WHITE,
                0.59 * shakes,
            );
        }
    }
    // the whole brim
    for (b, on) in [(0.0, true), (1.5, gone)] {
        if on {
            pours(fx, s, brim, (c.0, c.1 + 1.15), b);
        }
    }
    let age = s.since(0.0);
    if !gone {
        for (i, o) in others(s).iter().enumerate() {
            // shaken off, over all the others
            for j in 0..5u32 {
                let left = 0.72 + 0.05 * f64::from(j);
                let v = s.on(left, 1.0 + 0.05 * f64::from(j));
                if v > 0.0 && v < 1.0 {
                    let to = off(o.c, angle(c, o.c), -0.4, 0.45 * (f64::from(j) - 2.0));
                    let p = along((u.at.0, u.at.1 + 1.0), to, v);
                    let way = angle(c, o.c);
                    drop(fx, up(p, MID + 2.0 + 2.0 * bump(v)), way + 0.5 * PI, 0.3);
                }
            }
            fx.crown(
                up(o.c, LOW),
                2.0,
                through(s.since(1.0), 0.5),
                WATER,
                s.seed + 9 + i as u64,
            );
        }
        // the last one
        let nose = (c.0, c.1 - 0.75);
        let hangs = s.on(2.55, 2.82);
        let falls = s.on(2.84, 3.0);
        if hangs > 0.0 && falls < 1.0 {
            drop(fx, up(along(brim, nose, ei(falls)), MID + 2.0), 0.0, 0.34 * hangs);
        }
        fx.crown(up(nose, MID + 0.9), 1.0, through(s.since(3.0), 0.5), WATER, s.seed + 31);
    }
    if let Some(h) = him.filter(|h| !h.popped) {
        let wet = fade(age, 0.5) * f64::from(s.b >= 0.0);
        let nod = fade(s.since(3.0), 0.3);
        fx.pose(
            h.ball,
            Pose {
                squash: -0.16 * wet - 0.12 * nod + 0.03 * s.on(-3.9, -3.7) * f64::from(s.b < -1.0) * sin(s.t * 60.0),
                way: 0.5 * PI,
                ..Pose::REST
            },
        );
        if !h.domed {
            let kind = if s.b < -1.0 {
                Some(((-0.3 * dir, 0.7), 0.6, 1.0))
            } else if s.b < -0.05 {
                Some(((-0.8 * dir, 0.7), 1.0, 1.0))
            } else if s.b < 0.9 {
                Some(((0.0, 0.0), 0.0, 1.0))
            } else if s.b < 1.9 {
                Some(((0.0, 0.0), 0.62, 1.0))
            } else if s.b < 2.6 {
                Some(((-0.9 * dir, 0.6), 0.62, 1.0))
            } else if s.b < 3.0 {
                Some(((0.0, 1.0), 1.0, 1.15))
            } else if s.b < 3.35 {
                Some(((0.0, 0.0), 0.0, 1.0))
            } else {
                Some(((0.0, 0.0), 0.55, 1.0))
            };
            if let Some((look, open, wide)) = kind.filter(|_| s.b > -3.5) {
                h.eyes(fx, s, ((0.0, 0.0), 0.0, 1.0), look, open, wide);
            }
        }
    }
    hits(fx, s, WET, WET);
}

/// How water hits: no star, no dust.
const WET: Hit = Hit {
    star: 0.0,
    dust: 0.0,
    light: 0.7,
    ..Hit::FULL
};

/// A fat drop, its middle at `at`, falling the way `lean` from straight down, `r` in radius.
fn drop(fx: &mut Fx, at: P3, lean: f64, r: f64) {
    if r < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, lean));
    t.taper(&[(0.0, 2.1 * r), (0.0, 0.0)], 0.12 * r, 0.9 * r, WATER)
        .dot((0.0, 0.0), r, WATER)
        .dot((-0.3 * r, 0.3 * r), 0.32 * r, WHITE)
        .flat();
    fx.tool(t);
}

/// All the water of a canopy, that runs off its brim at `from` and down on `to` at the beat `b`.
fn pours(fx: &mut Fx, s: &Strike, from: P, to: P, b: f64) {
    let now = if b == 0.0 { s.now } else { s.since(b) };
    let head = eo(seg(now, -0.05, 0.05));
    let tail = ei(seg(now, 0.22, 0.5));
    if now < -0.05 {
        return;
    }
    if tail < 1.0 {
        // a sheet of it, one can see through
        let (y0, y1) = (lerp(from.1, to.1, tail), lerp(from.1, to.1, head));
        let n = 8;
        let side = |x: f64| -> Vec<P> {
            (0..=n)
                .map(|i| {
                    let u = f64::from(i) / f64::from(n);
                    let y = lerp(y0, y1, u);
                    let v = seg(y, from.1, to.1);
                    let w = lerp(0.35, 0.92, eo(v)) + 0.05 * sin(5.0 * y - 40.0 * now);
                    (lerp(from.0, to.0, eo(1.6 * v)) + x * w, y)
                })
                .collect()
        };
        let mut sheet = side(-1.0);
        sheet.extend(side(1.0).into_iter().rev());
        let mut t = Tool::new(Place::page(MID + 1.4));
        t.slab(&sheet, WATER).glass(0.72);
        fx.tool(t);
        let mut t = Tool::new(Place::page(MID + 1.5));
        for (x, r) in [(-0.62, 0.07), (0.05, 0.1), (0.66, 0.06)] {
            t.taper(&side(x), 0.5 * r, r, WHITE).flat();
        }
        fx.tool(t);
    }
    fx.crown(up(to, LOW), 2.3, through(now - 0.02, 0.8), WATER, s.seed + 17);
    fx.soak(
        (to.0, to.1 + 0.2),
        2.1 * eo(seg(now, 0.05, 0.4)),
        hex(0xa9cbe8),
        0.8 * (1.0 - s.on(3.2, 4.4)),
        s.seed + 2,
    );
}

// ---- the tablecloth

/// A red-and-white checked cloth laid by `lay`, that says where on the page its point (`u`, `v`) lies, each -1 to 1; `n` checks
/// to a side, at the height `h`.
fn checks(fx: &mut Fx, h: f64, n: u32, lay: impl Fn(f64, f64) -> P) {
    const RED: Col = hex(0xe03040);
    const PINK: Col = hex(0xff9aa2);
    let at = |i: u32| 2.0 * f64::from(i) / f64::from(n) - 1.0;
    let mut hem: Vec<P> = Vec::new();
    for i in 0..n {
        hem.push(lay(at(i), -1.04));
    }
    for i in 0..n {
        hem.push(lay(1.04, at(i)));
    }
    for i in 0..n {
        hem.push(lay(-at(i), 1.04));
    }
    for i in 0..n {
        hem.push(lay(-1.04, -at(i)));
    }
    let mut t = Tool::new(Place::page(h));
    t.slab(&hem, CREAM);
    for i in 0..n {
        for j in 0..n {
            let col = match (i % 2, j % 2) {
                (0, 0) => RED,
                (1, 1) => WHITE,
                _ => PINK,
            };
            let (u, v, w, x) = (at(i), at(j), at(i + 1), at(j + 1));
            t.slab(&[lay(u, v), lay(w, v), lay(w, x), lay(u, x)], col).flat();
        }
    }
    fx.tool(t);
}

/// Where the cloth is whipped away, and how big it is, half a side.
const WHIP: f64 = -1.0;
const HALF: f64 = 2.35;
/// How one tap hits.
const TOK: Hit = Hit {
    star: 0.5,
    light: 0.4,
    dust: 0.0,
    jolt: 0.45,
    ..Hit::FULL
};

/// The third time: everybody knows this one. It spreads a cloth under the enemy and whips it out again, and the enemy has not
/// moved. Then it gives it a tap.
fn tablecloth(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    let c = spot(s);
    let him = first(s);
    let gone = him.is_none_or(|h| h.popped);
    let q = |x: f64, y: f64| (c.0 + dir * x, c.1 + y);
    let stands = q(-5.1, 1.55);
    let heap = q(-3.35, 1.45);
    // the gentleman: there he comes; hooks it; whips; taps; and looks on
    let from = (s.me.0 + 2.4 * dir, s.me.1 + 1.3);
    let go = s.on(-3.9, -3.25);
    let hops = bump(3.0 * go - (3.0 * go).floor()) * f64::from(go < 1.0);
    let mut g = Gent::at(up(along(from, stands, eio(go)), MID + 0.9), dir);
    g.k = pop(s.on(-4.0, -3.8));
    g.at.1 -= 0.6 * hops;
    let hooks = eio(s.on(-2.6, -2.1));
    let whips = eo(s.on(WHIP - 0.05, WHIP + 0.12));
    g.lean = 0.16 * hops + 0.76 * hooks - 1.25 * whips + 0.49 * eio(s.on(-0.7, -0.45));
    let pokes = ei(s.on(-0.28, 0.0)) * (1.0 - eio(s.on(0.35, 0.7)));
    let poke = q(-1.02, 0.2);
    let at = along((g.at.0, g.at.1), poke, pokes);
    (g.at.0, g.at.1) = at;
    g.lean -= 1.05 * pokes;
    g.hat = Some((0.5 * bump(s.on(WHIP, WHIP + 0.4)), 0.0));

    let (spread, turn_) = if gone {
        // back it goes over the spot, and is put straight; and off he is
        let runs = ei(s.on(1.75, 2.15));
        g.at.0 -= 12.0 * dir * runs;
        g.lean -= 0.5 * bump(s.on(1.4, 1.6)) - 0.35 * runs;
        if runs > 0.0 && runs < 1.0 {
            fx.streaks(
                up((g.at.0 + 0.6 * dir, g.at.1 - 1.6), MID),
                PI * f64::from(dir > 0.0),
                4.0,
                1.4,
                WHITE,
                0.59,
            );
        }
        fx.dust(stands, 1.6, through(s.since(1.75), 0.5), s.seed + 8);
        (eo(s.on(0.55, 0.95)), 0.2 * dir * (1.0 - pop(s.on(1.4, 1.52))))
    } else {
        (0.0, 0.0)
    };
    // the cloth: spread, whipped into a streak, in a heap, folded
    let lays = pop(s.on(-3.2, -2.85));
    let away = ei(s.on(WHIP - 0.06, WHIP + 0.3));
    if s.b < WHIP + 0.3 {
        if lays > 0.02 {
            let from = q(-4.4, -1.2);
            let mid = along(from, c, lays.min(1.0));
            checks(fx, LOW, 7, |u, v| {
                // (its near hem goes first, its far one after it: a streak)
                let near = seg(away, 0.0, 0.6);
                let far = seg(away, 0.25, 1.0);
                let x = lerp(-HALF * lays, HALF * lays, 0.5 + 0.5 * u);
                let x = lerp(x, -6.2, lerp(near, far, 0.5 + 0.5 * u));
                let thin = 1.0 - 0.55 * bump(away * 0.8);
                let wave = 0.35 * bump(away) * sin(2.2 * x);
                (mid.0 + dir * x, mid.1 + HALF * lays * v * thin + wave - 0.4 * away * v)
            });
        }
        if away > 0.0 && away < 1.0 {
            fx.streaks(
                up(q(-2.0, 0.0), MID + 0.2),
                PI * f64::from(dir > 0.0),
                4.4,
                2.2,
                WHITE,
                0.59,
            );
        }
    } else if spread > 0.0 {
        let mid = along(heap, c, spread);
        checks(fx, LOW, 7, |u, v| {
            let k = lerp(0.9, HALF, pop(spread));
            let p = polar((0.0, 0.0), turn_, k * u);
            off((mid.0 + p.0, mid.1 + p.1), turn_, 0.0, k * v)
        });
    } else {
        // a heap; shaken out long; and folded over: a neat square
        let falls = eo(s.on(WHIP + 0.3, WHIP + 0.5));
        let long = eio(s.on(2.25, 2.45));
        let neat = eio(s.on(2.75, 3.0));
        let n = if neat > 0.5 { 3 } else { 5 };
        let mid = along(q(-5.6, -0.4), heap, falls);
        checks(fx, LOW, n, |u, v| {
            let r = 1.05;
            let mess = (
                r * u * (0.8 + 0.25 * sin(7.0 * v + 1.0)) + 0.3 * sin(5.0 * v),
                0.8 * r * v * (0.75 + 0.3 * cos(6.0 * u)) + 0.22 * sin(6.0 * u + 2.0),
            );
            let flat = (lerp(1.4, 0.78, neat) * u, lerp(0.62, 0.78, neat) * v);
            let p = along(mess, flat, long);
            (mid.0 + dir * p.0, mid.1 + p.1)
        });
        // ... with a pat
        let pat = bump(s.on(2.98, 3.2));
        g.at.0 += dir * 0.9 * eio(s.on(2.0, 2.3));
        g.lean += 0.24 * bump(s.on(2.1, 2.5)) + 0.24 * bump(s.on(2.65, 3.0));
        g.at.1 -= 0.4 * pat;
        g.hat = Some((
            0.5 * bump(s.on(WHIP, WHIP + 0.4)) + 0.7 * eio(s.on(3.2, 3.4)),
            0.4 * eio(s.on(3.2, 3.4)),
        ));
    }
    if s.b < 2.3 || !gone {
        g.draw(fx);
    }
    if let Some(h) = him.filter(|h| !h.popped && !h.domed) {
        let (pose, roll) = topples(s, dir, 0.55, 1.0);
        fx.pose(h.ball, pose);
        let (look, open, wide) = match s.b {
            b if b < -2.95 => ((-0.8 * dir, 0.2), 0.0, 1.0),
            b if b < -2.0 => ((0.0, -1.0), 1.0, 1.0),
            b if b < WHIP => ((-1.0 * dir, 0.0), 1.0, 1.0),
            b if b < WHIP + 0.4 => ((0.0, -0.6), 1.0, 1.3),
            b if b < -0.08 => ((-1.0 * dir, 0.1), 1.0, 1.15),
            b if b < 1.0 => ((0.2 * dir, 0.1), 1.0, 1.3),
            b if b < 3.0 => ((cos(14.0 * s.now), sin(14.0 * s.now)), 0.9, 1.0),
            _ => ((-1.0 * dir, -0.3), 0.6, 1.0),
        };
        if open > 0.0 {
            h.eyes(fx, s, (pose.off, roll, 1.0), look, open, wide);
        }
    }
    if !gone {
        for o in others(s).iter().filter(|o| !o.popped && !o.domed) {
            let (pose, _) = topples(s, dir, 1.0, 1.35);
            fx.pose(o.ball, pose);
        }
    }
    hits(fx, s, TOK, Hit { star: 0.3, ..TOK });
}

/// A ball that goes over like a vase: first back a little, then over, from the beat `from` to `lies`; then it rolls round on its
/// rim until it stands again. Its pose, and how far it is turned (radians).
fn topples(s: &Strike, dir: f64, from: f64, lies: f64) -> (Pose, f64) {
    let sways = bump(s.on(0.1, from + 0.1)) * f64::from(from < 0.9);
    let over = ei(s.on(from, lies));
    let clonk = bump(s.on(lies, lies + 0.25));
    let u = s.on(1.7, 2.95);
    let an = TAU * (0.6 * u + 1.9 * u * u);
    let left = (1.0 - u) * f64::from(u > 0.0);
    let deg = -10.0 * sways + 90.0 * over - 9.0 * clonk + 270.0 * eio(u);
    let lean = over * (1.0 - eio(u));
    let pose = Pose {
        off: (
            dir * (0.75 * lean) + 0.3 * left * cos(an),
            0.25 * lean + 0.3 * left * sin(an),
        ),
        squash: -0.2 * left * bump(s.on(1.7, 2.1).min(0.5)),
        way: an,
        roll: dir * deg,
        ..Pose::REST
    };
    (pose, dir * deg * PI / 180.0)
}

// ---- AFTER YOU

/// A fat printed note on its feet, or rather its stem: its foot at `at`, `k` its size (1 is 2.4 high), leaning to `dir` by `lean`
/// (radians) and squashed by `squat`. It has a pale edge, so that it is seen in the dark.
fn crotchet(fx: &mut Fx, at: P3, k: f64, dir: f64, lean: f64, squat: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, lean * dir).scaled(k * dir * (1.0 + 0.5 * squat), k * (1.0 - squat)));
    for (more, col) in [(0.1, CREAM), (0.0, INK)] {
        t.taper(&[(0.42, 0.45), (0.42, 2.3)], (0.1 + more) * k, (0.1 + more) * k, col)
            .flat();
        t.taper(
            &[(0.42, 2.3), (0.98, 1.72), (0.9, 1.2)],
            (0.17 + more) * k,
            (0.08 + more) * k,
            col,
        )
        .flat();
        let head: Vec<P> = (0..20)
            .map(|i| f64::from(i) * TAU / 20.0)
            .map(|a| ((0.58 + more) * cos(a), (0.42 + more) * sin(a)))
            .map(|(x, y)| (0.94 * x - 0.34 * y, 0.45 + 0.34 * x + 0.94 * y))
            .collect();
        t.slab(&head, col).flat();
    }
    t.oval((-0.2, 0.6), 0.16, 0.08, hex(0x6a6488)).flat();
    fx.tool(t);
}

/// Where the gentleman stands before the enemy, from its middle toward him and down, and where his handle meets its brow.
const FACES: P = (3.6, 1.75);
const BUMPS: f64 = 2.6;
const POLITE: f64 = 0.86;
/// How far a step goes to the side.
const STEP: f64 = 1.2;
/// How long the whole courtesy lasts before each of them has had enough: a turn and a turn, beats.
const COURTESY: f64 = 12.0;

/// How far to the side both have stepped at the beat `b`: left, right, left, each step landing on its beat.
fn sidesteps(b: f64, first: f64, each: f64) -> (f64, f64) {
    let mut at = 0.0;
    let mut hop = 0.0;
    for (i, to) in [-STEP, STEP, -STEP].into_iter().enumerate() {
        let lands = first + each * i as f64;
        let u = seg(b, lands - 0.36 * each, lands);
        at = lerp(at, to, eio(u));
        hop += bump(u);
    }
    (at, hop)
}

/// The gentleman wants past, and so does the enemy: both step left, both step right, both step left. Bump.
fn after_you(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let dir = s.dir();
    let c = spot(s);
    let him = first(s);
    let kept = s.given.iter().any(|g| g.what == Wear::Frozen);
    let q = |x: f64, y: f64| (c.0 + dir * x, c.1 + y);
    if s.age >= 0.0 && kept {
        // (from the bump on it is what the enemy wears: it goes on all through its lost turn)
        return;
    }
    let mut g = Gent::at(up(q(-FACES.0, FACES.1), MID + 0.8), dir);
    (g.k, g.edge) = (POLITE, true);
    if s.b < 0.0 {
        let (side, hop) = sidesteps(s.b, -3.0, 1.0);
        let hurry = s.on(-4.0, -3.4);
        let from = (s.me.0 + 1.8 * dir, s.me.1 + 1.2);
        let hops = bump(4.0 * hurry - (4.0 * hurry).floor()) * f64::from(hurry < 1.0);
        let goes = ei(s.on(-0.3, 0.0));
        let y = side * (1.0 - eio(s.on(-0.5, -0.1)));
        let at = q(-lerp(FACES.0, BUMPS, goes), FACES.1 + y);
        let at = along(from, at, eo(hurry));
        g.at = up((at.0, at.1 - 0.45 * hops - 0.3 * hop), MID + 0.8);
        g.lean = 0.22 * (1.0 - eo(hurry)) + 0.3 * goes + 0.06 * hop;
        g.k = POLITE * pop(s.on(-4.0, -3.8));
        g.draw(fx);
        for h in him.iter().filter(|h| !h.domed) {
            let pose = Pose {
                off: (0.0, y),
                lift: 0.6 * hop,
                roll: 9.0 * y,
                ..Pose::REST
            };
            fx.pose(h.ball, pose);
            // (it looks at him; then, for one beat, at us)
            let look = if s.b > -0.75 && s.b < -0.3 {
                (0.0, 0.0)
            } else {
                (-dir, 0.25)
            };
            h.eyes(fx, s, ((0.0, y), 0.157 * y, 1.0), look, 1.0, 1.0);
        }
        return;
    }
    // nobody there any more: he steps left, right, left all the same; lifts his hat to nobody, and goes on his way
    let (side, hop) = sidesteps(s.b, 0.75, 0.5);
    let on = eio(s.on(2.5, 3.8));
    let x = lerp(lerp(-BUMPS, -FACES.0, eo(s.on(0.0, 0.4))), 6.5, on);
    let hops = bump(4.0 * on - (4.0 * on).floor()) * f64::from(on < 1.0);
    let y = side * (1.0 - eio(s.on(2.0, 2.3)));
    let at = q(x, FACES.1 + y);
    g.at = up((at.0, at.1 - 0.3 * hop - 0.4 * hops), MID + 0.8);
    g.lean = 0.3 * (1.0 - eo(s.on(0.0, 0.4))) + 0.06 * hop + 0.1 * hops;
    let lifts = bump(s.on(2.0, 2.6));
    g.hat = Some((0.9 * lifts + 1.1 * bump(s.on(0.0, 0.45)), 0.5 * lifts));
    g.draw(fx);
}

/// What an attack left on a ball.
fn worn(fx: &mut Fx, w: &Worn) {
    if w.what == Wear::Frozen {
        jam(fx, w);
    }
}

/// After you. No, after you. The way between them is free all the time, and behind each of them a queue gets longer.
fn jam(fx: &mut Fx, w: &Worn) {
    let dir = if w.side == 0 { 1.0 } else { -1.0 };
    let q = |x: f64, y: f64| (w.at.0 + dir * x, w.at.1 + y);
    let ends = w.ended.map(|t| t / w.beat);
    let popped = ends.is_some_and(|e| w.b - e < COURTESY - 0.1);
    let b = w.b;
    // whose turn it is to be polite: his on every other beat, its on those between
    let bow = |at: f64, long: f64| eio(seg(b, at - 0.22, at)) * (1.0 - eio(seg(b, at + long - 0.3, at + long)));
    let (mut his, mut its) = (bow(1.0, 1.55), bow(2.0, 1.0));
    his = his.max(bow(3.0, 1.9));
    for i in 0..2 {
        let from = 5.0 + 4.0 * f64::from(i);
        its = its.max(bow(from, 1.6));
        his = his.max(bow(from + 2.0, 1.6));
    }
    if ends.is_some() {
        (his, its) = (0.0, 0.0);
    }
    let aside = eio(seg(b, 0.7, 1.0));
    let mut g = Gent::at(up(q(-FACES.0, FACES.1), MID + 0.8), dir);
    g.edge = true;
    let knocked = eo(seg(b, 0.0, 0.35));
    let deeper = 1.0 + 0.35 * bow(3.0, 1.9);
    let mut x = lerp(-BUMPS, -FACES.0 - 0.1, knocked) - 0.2 * his;
    let mut y = -0.75 * aside;
    g.lean = lerp(0.3, -0.25 * bump(seg(b, 0.0, 0.7)), knocked) + 0.42 * his * deeper;
    g.hat = Some((1.2 * bump(seg(b, 0.0, 0.6)) + 0.85 * his, 0.75 * his));
    let (mut off_, mut roll) = (
        (-0.2 * dir * its, 0.7 * aside * (1.0 - eio(seg(b, 3.9, 4.6)))),
        -30.0 * its * dir,
    );
    let mut lift = 0.0;
    let mut wide = 1.0 + 0.3 * f64::from(b < 0.6);
    let mut open = if b < 4.4 { 1.0 } else { 0.72 };
    let mut look = if its > 0.5 { (-0.5 * dir, -0.7) } else { (-dir, 0.2) };
    let mut leaves = 0.0;
    if let Some(e) = ends {
        // both have had enough. Both go
        let goes = ei(seg(e, 0.0, 0.3));
        let back = eo(seg(e, 0.3, 0.7));
        leaves = eio(seg(e, 1.0, 2.1));
        x = lerp(lerp(x, -BUMPS, goes), -FACES.0 - 0.6, back) - 9.0 * leaves;
        y = lerp(y, 0.0, goes);
        let hops = bump(4.0 * leaves - (4.0 * leaves).floor()) * f64::from(leaves < 1.0);
        g.lean = 0.3 * goes * (1.0 - back) - 0.3 * bump(seg(e, 0.3, 1.0));
        g.at.1 -= 0.4 * hops;
        g.hat = Some((1.3 * bump(seg(e, 0.3, 0.95)), 0.0));
        off_ = (0.0, 0.0);
        roll = 24.0 * dir * ring((e - 0.3) * w.beat, 3.0, 0.5);
        lift = 0.5 * bump(seg(e, 0.3, 0.6));
        (wide, open, look) = if e < 0.3 {
            (1.0, 1.0, (-dir, 0.0))
        } else {
            (1.2, seg(1.6 - e, 0.0, 0.2), (0.0, 0.0))
        };
        fx.star(up(q(-1.0, -0.5), LOW), 1.3, w.col, (e - 0.3) * w.beat, w.seed);
        fx.dust(w.at, 2.0, through(e - 0.3, 0.9), w.seed + 1);
    }
    let foot = q(x, FACES.1 + y);
    (g.at.0, g.at.1) = (foot.0, g.at.1 - FACES.1 - w.at.1 + foot.1);
    g.k = POLITE * (1.0 - seg(leaves, 0.75, 1.0));
    if !(popped && ends.is_some_and(|e| e > 2.0)) {
        g.draw(fx);
    }
    // the queues: printed notes, that have to get by here
    for i in 0..3 {
        let n = f64::from(i);
        for (side, comes) in [(1.0, 4.4 + 2.5 * n), (-1.0, 5.4 + 2.5 * n)] {
            let u = seg(b, comes - 0.7, comes);
            if u <= 0.0 {
                continue;
            }
            let far = if side > 0.0 { 2.5 } else { -FACES.0 - 1.35 };
            let gone = ends.map_or(0.0, |e| eio(seg(e, 0.7 + 0.15 * n, 1.7 + 0.15 * n)));
            let hop = bump(3.0 * u - (3.0 * u).floor()) * f64::from(u < 1.0);
            // they tap their foot; one looks past the one before it
            let taps = 0.1 * bump(2.0 * (b + 0.31 * n) - (2.0 * (b + 0.31 * n)).floor()) * f64::from(u >= 1.0);
            let jolt = ends.map_or(0.0, |e| bump(seg(e, 0.3 + 0.1 * n, 0.7 + 0.1 * n)));
            let p = q(
                far + side * (1.25 * n + 3.5 * (1.0 - eo(u)) + 4.0 * gone + 0.35 * jolt),
                1.35 + 0.3 * f64::from(i % 2) - 0.35 * hop - 0.6 * jolt,
            );
            let k = 0.82 * eo(3.0 * u) * (1.0 - seg(gone, 0.6, 1.0));
            crotchet(
                fx,
                up(p, MID + 0.5 - 0.1 * n),
                k,
                -side * dir,
                0.05 + taps + 0.12 * bump(seg(b, comes + 0.8, comes + 1.6)),
                0.0,
            );
        }
    }
    let elsewhere = b > 3.9 && w.balls.iter().all(|p| dist(*p, w.at) > 0.5 * HAIR);
    if !popped && !elsewhere {
        if ends.is_none_or(|e| e < 1.8) {
            fx.pose(
                w.ball,
                Pose {
                    off: off_,
                    lift,
                    roll,
                    ..Pose::REST
                },
            );
        }
        if open > 0.05 {
            let eyes = Eyes {
                look,
                open,
                wide,
                lid: mix(w.glass, INK, 0.4),
            };
            eyes.draw(
                fx,
                up((w.at.0 + off_.0, w.at.1 + off_.1), MID + 0.3),
                1.0,
                roll * PI / 180.0,
            );
        }
    }
}

/// What it leaves: the dents of his tip, to and fro, and a skid between each and the next.
fn treads(fx: &mut Fx, s: &Strike) {
    let c = spot(s);
    let a = eo(s.on(0.0, 0.3));
    let steps = [(0.0, 0.1), (-0.55, -1.25), (0.1, 1.15), (0.95, 0.0)]
        .map(|(x, y)| (c.0 + s.dir() * (x - FACES.0), c.1 + FACES.1 + y));
    for two in steps.windows(2) {
        let (from, to) = (along(two[0], two[1], 0.22), along(two[0], two[1], 0.78));
        let mid = along(from, to, 0.5);
        let bent = smooth(&[from, (mid.0 - 0.3 * s.dir(), mid.1), to], 4);
        fx.paper().stroke(&bent, 0.05, 0.2, hex(0x6b4a34), 0.5 * a);
    }
    for p in steps {
        let dent: Vec<P> = (0..12).map(|i| polar(p, f64::from(i) * TAU / 12.0, 0.34)).collect();
        fx.press(&dent, 0.9 * a);
        fx.paper().disc(p, 0.13, INK, 0.7 * a);
    }
}

// ---- RUSH HOUR

/// The cloth of everybody's umbrella in the city, and of the one that goes the other way; the leather of a briefcase.
const CITY: [Col; 2] = [hex(0x20285c), hex(0x141a44)];
const YELLOW: [Col; 2] = [hex(0xffd21e), hex(0xffe88a)];
const LEATHER: Col = hex(0x9a4e22);
/// How fast they all hurry, balls a beat, and how big their umbrellas are.
const HURRY: f64 = 4.3;
const CLOTHS: f64 = 1.35;
/// How far from a ball's middle to its side the lane of the one that catches it runs, and that of the one it is bumped on to; and
/// how many beats each of the two throws lasts.
const LANES: P = (0.85, -2.1);
const THROW: f64 = 0.42;

/// Whom the crowd catches, and when: a place a beat, somebody there or not.
#[derive(Clone, Copy)]
struct Catch {
    c: P,
    b: f64,
    him: Option<Him>,
    /// The side its lane is on: 1 below it, -1 above.
    side: f64,
}

fn catches(s: &Strike) -> Vec<Catch> {
    (0..3)
        .map(|i| {
            let own = s.blows.iter().find(|b| b.kind == HitKind::Own && b.slot == 2 * i);
            let c = own
                .map(|b| b.at)
                .or_else(|| s.shots.get(i).map(|shot| shot.at(1.0).0))
                .unwrap_or(s.to);
            let low = c.1 + 3.4 > s.page.1;
            Catch {
                c,
                b: i as f64,
                him: own.map(|b| Him::of(s, b)),
                side: if low || (i == 1 && c.1 > 4.6) { -1.0 } else { 1.0 },
            }
        })
        .collect()
}

/// The way round every mat that has been left bare: nobody walks over it.
fn politely(s: &Strike, p: P) -> P {
    const ROUND: f64 = 3.0;
    let mut y = p.1;
    for h in s.blows.iter().filter(|b| b.popped).map(|b| Him::of(s, b)) {
        let there = eio(s.on(h.b - 0.05, h.b + 0.45));
        let dx = p.0 - h.c.0;
        if dx.abs() < ROUND && there > 0.0 {
            let need = ROUND * bump(0.5 + 0.5 * dx / ROUND);
            let dy = y - h.c.1;
            if dy.abs() < need {
                y = lerp(y, h.c.1 + need * if dy < 0.0 { -1.0 } else { 1.0 }, there);
            }
        }
    }
    (p.0, y)
}

/// Somebody hurrying to `way` under an umbrella, from straight above: of him one sees his shoes, one after the other.
fn walker(fx: &mut Fx, s: &Strike, at: P, way: f64, r: f64, cols: [Col; 2], step: f64, tilt: f64) {
    // (it comes in over the page's edge, and goes out over it)
    let k = seg(at.0, -0.6, 0.8).min(seg(s.page.0 - at.0, -0.6, 0.8));
    if k <= 0.02 || !fx.seen(at, r + 1.0) {
        return;
    }
    let swing = sin(PI * step);
    let mut t = Tool::new(Place::along(up(at, 0.25), way));
    for y in [-1.0, 1.0] {
        let x = 1.12 * r * k * swing * y;
        t.oval((x, 0.36 * y), 0.42, 0.21, CREAM)
            .oval((x + 0.17, 0.36 * y), 0.25, 0.19, INK)
            .flat();
    }
    fx.tool(t);
    let bobs = (at.0, at.1 + 0.07 * cos(PI * step));
    let mut u = Canopy::own(up(bobs, 0.95), r * k);
    u.turn = way + TAU / 16.0 + 0.1 * swing;
    u.cols = cols;
    u.seam = (cols == CITY).then_some(CREAM);
    u.tilt = (way, 0.24 + tilt);
    u.draw(fx);
}

/// A briefcase, standing, its middle at `at`.
fn briefcase(fx: &mut Fx, at: P3, k: f64, roll: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.slab(&[(-0.84, -0.6), (0.84, -0.6), (0.84, 0.5), (-0.84, 0.5)], CREAM)
        .flat();
    t.taper(
        &smooth(&[(-0.3, 0.45), (-0.26, 0.74), (0.26, 0.74), (0.3, 0.45)], 3),
        0.1 * k,
        0.1 * k,
        CREAM,
    );
    t.bar(-0.75, -0.51, 0.75, 0.42, LEATHER)
        .bar(-0.75, 0.0, 0.75, 0.1, hex(0x5a2810))
        .flat()
        .bar(-0.14, -0.12, 0.14, 0.18, STEEL);
    fx.tool(t);
}

/// Where the yellow one is at the beat `b`, from the last one it meets (to where the others hurry, and down): against the stream;
/// off; back for its case; and off again.
fn yellow_at(b: f64, side: f64) -> P {
    let lane = 2.75 * side;
    if b < 2.1 {
        (1.9 + 2.1 * (2.1 - b), lane + 0.55 * sin(2.3 * b))
    } else if b < 2.65 {
        let u = seg(b, 2.1, 2.65);
        (lerp(1.9, -6.4, u), lerp(lane, 1.7 * side, u) + 0.4 * bump(u))
    } else if b < 3.2 {
        (lerp(-6.4, -3.3, eo(seg(b, 2.7, 3.0))), 1.3 * side)
    } else {
        (lerp(-3.3, -12.0, ei(seg(b, 3.2, 3.6))), 1.3 * side)
    }
}

/// The city in the rain, from straight above. Everybody hurries one way under a dark umbrella, one goes the other way under a
/// yellow one, and the enemy has none.
fn rush_hour(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let dir = s.dir();
    let way = if dir > 0.0 { 0.0 } else { PI };
    let all = catches(s);
    // its own side is under its own
    for (i, m) in s.mates.iter().enumerate() {
        let k = pop(s.on(-4.0 + 0.2 * i as f64, -3.7 + 0.2 * i as f64)) * (1.0 - ei(s.on(3.0, 3.4)));
        let mut u = Canopy::own(up(m.at, 0.5), 2.0);
        (u.open, u.r) = (k, 2.0 * k.min(1.0));
        u.turn = 0.2 + 0.5 * i as f64;
        u.draw(fx);
    }
    rain(fx, s, 1.0 - s.on(2.4, 3.0), 0.12 * dir, |p| {
        s.mates.iter().all(|m| dist(m.at, p) > 2.1)
    });
    for (i, k) in all.iter().enumerate() {
        let q = s.b - k.b;
        let n = i as f64;
        // the one that catches it, and the one ahead of that in the other lane
        let lead = [-1.95 + HURRY * q, 1.9 + HURRY * (q - THROW)];
        for (j, (x, y)) in lead.into_iter().zip([LANES.0, LANES.1]).enumerate() {
            let at = politely(s, (k.c.0 + dir * x, k.c.1 + k.side * y));
            let gives = 0.5 * fade(s.since(k.b + THROW * j as f64), 0.25);
            walker(
                fx,
                s,
                at,
                way,
                CLOTHS,
                CITY,
                2.0 * s.b + 0.37 * n + 0.6 * j as f64,
                gives,
            );
        }
    }
    let last = all[all.len() - 1];
    let y = yellow_at(s.b, last.side);
    let there = (last.c.0 + dir * y.0, last.c.1 + y.1);
    let back = if s.b < 2.65 || s.b >= 3.2 { PI - way } else { way };
    if s.b < 3.62 {
        walker(
            fx,
            s,
            politely(s, there),
            back,
            1.6,
            YELLOW,
            2.0 * s.b + 0.2,
            0.3 * bump(s.on(2.95, 3.25)),
        );
    }
    // its case: under its arm; left behind as they bump into each other; and taken back
    let stood = (last.c.0 - 1.75 * dir, last.c.1 + 1.0 * last.side);
    let arm = (there.0 + 0.3 * dir, there.1 + 1.45);
    let (lost, got) = (s.on(2.1, 2.45), s.on(3.0, 3.18));
    if s.b < 3.62 {
        let at = if s.b < 2.1 {
            arm
        } else if s.b < 3.0 {
            let from = (last.c.0 + 2.2 * dir, last.c.1 + 2.75 * last.side + 1.45);
            along(from, stood, eo(lost))
        } else {
            along(stood, arm, eio(got))
        };
        let up_ = 2.4 * bump(lost) + 1.2 * bump(got);
        briefcase(
            fx,
            up((at.0, at.1 - 0.35 * up_), MID + 0.2 + up_),
            1.0,
            0.1 * sin(TAU * s.b) * f64::from(s.b < 2.1) + 6.28 * lost,
        );
        fx.dust(stood, 1.0, through(s.since(2.45), 0.35), s.seed + 3);
    }
    caught(fx, s, &all);
}

/// The enemy, thrown from the first cloth on to the next and back on its mat, once for each time it is caught; the last one is
/// left with a stranger's briefcase.
fn caught(fx: &mut Fx, s: &Strike, all: &[Catch]) {
    let dir = s.dir();
    for (i, k) in all.iter().enumerate() {
        let Some(h) = k.him.filter(|h| !h.popped && !h.domed) else {
            continue;
        };
        let q = s.b - k.b;
        if (0.0..1.0).contains(&q) {
            let over = (1.9 * dir, LANES.1 * k.side);
            let (on, home) = (eo(seg(q, 0.05, THROW)), eo(seg(q, THROW, 2.0 * THROW)));
            let lands = [fade(s.since(k.b + THROW), 0.14), fade(s.since(k.b + 2.0 * THROW), 0.2)];
            let off_ = along(along((0.0, 0.0), over, on), (0.0, 0.0), home);
            fx.pose(
                h.ball,
                Pose {
                    off: off_,
                    lift: 2.6 * bump(seg(q, 0.05, THROW)) + 2.6 * bump(seg(q, THROW, 2.0 * THROW)),
                    squash: -0.24 * lands[0].max(lands[1]),
                    way: 0.5 * PI,
                    roll: 360.0 * dir * seg(q, 0.05, THROW) - 360.0 * dir * seg(q, THROW, 2.0 * THROW),
                    ..Pose::REST
                },
            );
        }
        if i + 1 == all.len() && q > 2.0 * THROW {
            let case = (-0.9 * dir, -0.7 * k.side);
            let (look, open) = match s.b {
                b if b < 2.9 => (case, seg(q, 2.0 * THROW, 0.9)),
                b if b < 3.0 => (case, 1.0),
                b if b < 3.3 => ((-dir, 0.0), 1.0),
                b if b < 3.6 => (case, 1.0),
                b => ((0.0, 0.0), 0.65 * (1.0 - seg(b, 4.1, 4.3))),
            };
            h.eyes(fx, s, ((0.0, 0.0), 0.0, 1.0), look, open, 1.0);
        }
    }
}

/// What it leaves: wet shoes, past each place in two lanes, and politely round one that has been left bare.
fn wet_shoes(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    for k in catches(s) {
        let a = 0.6 * eo(s.on(k.b, k.b + 0.6));
        if a <= 0.0 {
            continue;
        }
        for (lane, y) in [LANES.0 + 0.75, LANES.1].into_iter().enumerate() {
            for i in 0..11u64 {
                let foot = if i % 2 == 0 { 0.32 } else { -0.32 };
                let x = 1.15 * (i as f64 - 5.0) + 0.5 * lane as f64;
                let p = politely(s, (k.c.0 + dir * x, k.c.1 + k.side * y));
                if p.0 < 1.0 || p.0 > s.page.0 - 1.0 || !fx.seen(p, 1.0) {
                    continue;
                }
                let p = (p.0, p.1 + foot);
                let a = a * (1.0 - 0.06 * (i as f64 - 5.0).abs());
                (fx.stain()).oval(p, 0.4, 0.23, 0.0, hex(0x6f7ea6), a).oval(
                    (p.0 - 0.55 * dir, p.1),
                    0.18,
                    0.18,
                    0.0,
                    hex(0x6f7ea6),
                    a,
                );
            }
        }
    }
}

// ---- ONE DROP

/// A wet page's shine, and what is clear as water.
const WETS: Col = hex(0xcfdcea);
const CLEAR: Col = hex(0xd4e8f8);
/// The rows of the four staves that are printed on the page, their middles, balls down it.
const STAVES: [f64; 4] = [2.55, 6.73, 10.91, 15.09];

/// A printed note as it melts, its head at `p`: `m` from 0, sharp as printed, to 1, when all of it has run down the page.
fn melts(pen: &mut Pen<'_>, p: P, m: f64, a: f64, seed: u64) {
    const K: f64 = 1.3;
    if a <= 0.0 {
        return;
    }
    let sag = ei(m);
    // its stem runs down into its head, and that down the page
    let tall = 2.2 * K * (1.0 - eio(1.25 * m));
    let foot = (p.0 + 0.56 * K, p.1 - 0.1);
    if tall > 0.1 {
        let top = (foot.0, foot.1 - tall);
        pen.stroke(&[foot, top], 0.3, 0.24, INK, a);
        if m > 0.02 {
            pen.disc(top, 0.2, INK, a);
        }
    }
    let head = (p.0, p.1 + 0.25 * sag);
    pen.oval(head, 0.68 * K, 0.46 * K * (1.0 - 0.62 * sag), -0.35 * (1.0 - m), INK, a);
    // each run with a fat drop at its end: a long one, a short one, and one more
    let long = [(0.1, 5.0, 0.0), (-0.52, 2.0, 0.12), (0.62, 3.2, 0.3)];
    for (i, (x, long, late)) in long.into_iter().enumerate() {
        let run = seg(m, late, 1.0) * long * (0.75 + 0.5 * rnd(seed, i as u64));
        if run < 0.1 {
            continue;
        }
        let from = (head.0 + x * K, head.1 + 0.1);
        let end = (from.0 + 0.1 * rnd2(seed, 5 + i as u64), from.1 + 0.3 * K + run);
        pen.stroke(&[from, along(from, end, 0.3), end], 0.42, 0.18, INK, a);
        pen.oval((end.0, end.1 - 0.08), 0.24, 0.34, 0.0, INK, a);
        pen.disc((end.0 - 0.08, end.1 - 0.02), 0.08, WHITE, 0.9 * a);
    }
    if m < 0.75 {
        pen.oval((head.0 - 0.26, head.1 - 0.18), 0.24, 0.08, -0.35, WHITE, 0.8 * a);
    }
}

/// The printed notes of the page that nobody stands on, each with the row it is in: where one sees it melt.
fn printed(s: &Strike) -> Vec<(P, usize)> {
    let mut out = Vec::new();
    for (row, y) in STAVES.into_iter().enumerate() {
        for i in 0..6u64 {
            let one = 8 * row as u64 + i;
            let x = 6.0 + 4.0 * i as f64 + if row % 2 == 0 { 0.0 } else { 2.0 } + 0.5 * rnd2(s.seed, one);
            let p = (x, y + 0.6 * rnd2(s.seed, 60 + one));
            let foes = s
                .foes
                .iter()
                .all(|f| (p.0 - f.at.0).abs() > 3.0 || (p.1 - f.at.1).abs() > 3.6);
            if foes && s.mates.iter().all(|m| dist(m.at, p) > 3.9) && x < s.page.0 - 5.0 {
                out.push((p, row));
            }
        }
    }
    out
}

/// How far the notes of the row `row` have melted at the beat `b`: the upper rows first.
fn melted(b: f64, row: usize) -> f64 {
    let from = -3.0 + 0.5 * row as f64;
    0.4 * eio(seg(b, from, from + 1.6)) + 0.6 * eio(seg(b, 0.5 * row as f64 - 0.4, 0.5 * row as f64 + 1.2))
}

/// The page that stays dry round each of its own balls: an eight-sided piece.
fn dry(s: &Strike) -> Vec<(P, f64)> {
    (s.mates.iter())
        .map(|m| {
            let next = (s.mates.iter())
                .filter(|o| o.ball != m.ball)
                .map(|o| 0.5 * dist(o.at, m.at) / 0.98);
            (m.at, next.fold(3.1, f64::min))
        })
        .collect()
}

fn octagon(c: P, r: f64) -> Vec<P> {
    (0..8).map(|i| polar(c, (f64::from(i) + 0.5) * TAU / 8.0, r)).collect()
}

/// The wet shine all over the page but for the dry pieces.
fn wet_page(fx: &mut Fx, s: &Strike, a: f64) {
    if a <= 0.0 {
        return;
    }
    let (w, h) = s.page;
    let (left, right) = (0.5, w - 0.5);
    let mut holes = dry(s);
    holes.sort_by(|p, q| p.0.1.total_cmp(&q.0.1));
    // its edge goes round the page, and from the side its own balls are on in to each dry piece, round that, and out again
    let mut edge = vec![(if s.side == 0 { right } else { left }, 0.5)];
    let near = if s.side == 0 { left } else { right };
    edge.push((near, 0.5));
    for (c, r) in &holes {
        edge.push((near, c.1));
        let ring = octagon(*c, *r);
        let from = (0..8)
            .min_by(|&i, &j| dist(ring[i], (near, c.1)).total_cmp(&dist(ring[j], (near, c.1))))
            .unwrap_or(0);
        // (from the corner nearest to the edge right round to that corner again)
        edge.extend((0..=8).map(|i| ring[(from + i) % 8]));
        edge.push((near, c.1));
    }
    edge.push((near, h - 0.5));
    edge.push((if s.side == 0 { right } else { left }, h - 0.5));
    let mut pen = fx.light();
    pen.poly(&edge, WETS, 0.5 * a);
    for (c, r) in &holes {
        let mut ring = octagon(*c, *r);
        ring.push(ring[0]);
        pen.stroke(&ring, 0.16, 0.16, WHITE, 0.8 * a);
    }
}

/// The note the enemy holds over itself as if it were an umbrella: its head for a roof, its stem for a shaft. `at` is the middle of
/// the ball under it; `m` how far it has melted and run down over that, 0 to 1.
fn roof(fx: &mut Fx, at: P, h: f64, dir: f64, m: f64) {
    if m >= 1.0 {
        return;
    }
    const FOOT: f64 = -1.75;
    let mut t = Tool::new(Place::facing(up(at, h), 0.0).scaled(dir, 1.0));
    let sinks = ei(seg(m, 0.0, 0.55));
    let thin = 1.0 - eio(seg(m, 0.1, 0.6));
    for (more, col) in [(0.11, CREAM), (0.0, INK)] {
        if thin > 0.05 {
            let head: Vec<P> = (0..26)
                .map(|i| f64::from(i) * TAU / 26.0)
                .map(|a| ((1.85 + more) * cos(a), (0.92 * thin + more) * sin(a)))
                .map(|(x, y)| {
                    (
                        0.1 + 0.96 * x - 0.27 * y,
                        1.6 - 0.9 * sinks + 0.27 * x * thin + 0.96 * y,
                    )
                })
                .collect();
            t.slab(&head, col).flat();
        }
        let top = lerp(1.2, FOOT + 0.3, ei(seg(m, 0.1, 0.7)));
        if top > FOOT + 0.32 {
            let bends = 0.3 * m;
            t.taper(
                &[(-1.62, top), (-1.62 - bends, 0.5 * (top + FOOT)), (-1.62, FOOT)],
                0.13 + more,
                0.13 + more,
                col,
            )
            .flat();
        }
        if m > 0.0 && more == 0.0 {
            // it runs down over it; then the runs dry up from the top
            for (x, late, r) in [
                (-1.15, 0.12, 0.17),
                (-0.5, 0.0, 0.3),
                (0.42, 0.18, 0.15),
                (0.95, 0.05, 0.25),
            ] {
                let end = lerp(1.0, FOOT + 0.2, eo(seg(m, late, late + 0.4)));
                let from = lerp(1.3, FOOT + 0.2, ei(seg(m, 0.45 + late, 0.85 + late)));
                if from > end + 0.02 {
                    t.taper(&[(x, from), (1.04 * x, end)], 0.7 * r, r, col).flat();
                    t.oval((1.04 * x, end), 1.15 * r, 1.4 * r, col).flat();
                }
            }
        }
    }
    if thin > 0.4 {
        t.taper(
            &smooth(&[(-0.9, 1.75), (-0.35, 2.1), (0.3, 2.24)], 3),
            0.09,
            0.05,
            hex(0x8a84b0),
        )
        .flat();
    }
    fx.tool(t);
}

/// It rains so hard that the print runs. Whoever is under a printed note thinks that it is dry there.
fn one_drop(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    let dir = s.dir();
    let wet = eio(s.on(-4.0, -2.4)) * (1.0 - eio(s.on(2.8, 4.0)));
    wet_page(fx, s, wet);
    for (i, (p, row)) in printed(s).into_iter().enumerate() {
        if fx.seen(p, 4.5) {
            melts(
                &mut fx.light(),
                p,
                melted(s.b, row),
                eio(s.on(-4.0, -3.4)) * (1.0 - eio(s.on(3.0, 4.2))),
                s.seed + i as u64,
            );
        }
    }
    // the sun
    let sun = eio(s.on(2.7, 3.3)) * (1.0 - eio(s.on(3.9, 4.45)));
    if sun > 0.0 {
        const GOLD: Col = hex(0xffe9a8);
        for i in 0..3 {
            let x = s.me.0 + dir * (-3.2 + 2.9 * f64::from(i));
            let (top, foot) = (s.me.1 - 7.0, s.page.1 - 0.4);
            let ray = [
                (x - 2.0 * dir, top),
                (x - 0.8 * dir, top),
                (x + 3.0 * dir, foot),
                (x + 1.0 * dir, foot),
            ];
            fx.light().poly(&ray, GOLD, 0.2 * sun);
        }
        fx.lit(up((s.me.0 - 1.5 * dir, s.me.1 - 3.0), 5.0), GOLD, 1.1 * sun, 6.0);
    }
    let holes = dry(s);
    rain(fx, s, 1.0 - s.on(2.2, 2.9), 0.2 * dir, |p| {
        holes.iter().all(|(c, r)| dist(*c, p) > *r)
    });
    // its own side: under umbrellas, naturally
    for (i, m) in s.mates.iter().enumerate() {
        let me = m.ball == s.who;
        let first = -3.1 + 0.14 * i as f64;
        let shut = eio(s.on(2.9, 3.1));
        let hat = eio(s.on(3.15, 3.35));
        let mut u = Brolly {
            at: up((m.at.0 - 1.55 * dir, m.at.1 - 2.75), MID + 1.0),
            lean: 0.17 * (1.0 - shut),
            dir,
            k: 0.84 * pop(s.on(first - 0.5, first - 0.2)),
            open: pop(s.on(first - 0.15, first + 0.1)) * (1.0 - shut),
            hat: Some((0.0, 0.0)),
            streak: 0.0,
        };
        if me {
            u.hat = Some((0.75 * hat, 0.5 * hat));
            u.streak = eo(s.on(3.52, 3.85));
        }
        u.draw(fx);
        if me {
            // the sun is out, he lifts his hat to it; and one drop was left
            let tip = u.place().point((0.0, 0.2));
            let falls = s.on(3.2, 3.5);
            if falls > 0.0 && falls < 1.0 {
                drop(fx, up((tip.0, tip.1 - 4.0 * (1.0 - ei(falls))), MID + 2.0), 0.0, 0.3);
            }
            fx.crown(up(tip, MID + 1.6), 0.7, through(s.since(3.5), 0.22), WATER, s.seed + 3);
            let foot = u.place().point((0.3, -SHAFT - 0.7));
            let runs = eo(s.on(3.7, 4.0));
            if runs > 0.0 {
                let mut t = Tool::new(Place::page(LOW));
                t.slab(&blob(foot, 0.75 * runs, 0.8, s.seed + 5), COBALT);
                fx.tool(t);
            }
        }
    }
    for f in &s.foes {
        let b = s.blows.iter().find(|b| b.ball == f.ball && b.kind == HitKind::Own);
        let him = b.map(|b| Him::of(s, b));
        under_a_note(fx, s, f.at, him, f.ball);
    }
    // one that the first pour drove into its next glass gets what drips after, wherever that stands
    for (i, b) in s.blows.iter().enumerate() {
        if s.blows[..i].iter().any(|o| o.ball == b.ball && dist(o.at, b.at) > 1.0) {
            let t = 0.5 * b.slot as f64;
            let falls = s.on(t - 0.6, t);
            if falls > 0.0 && falls < 1.0 {
                blot(fx, up((b.at.0, b.at.1 - 5.0 * (1.0 - ei(falls))), MID + 1.0), 0.6);
            }
            fx.crown(
                up(b.at, MID + 0.5),
                1.5,
                through(s.since(t), 0.45),
                hex(0x2a2440),
                s.seed + i as u64,
            );
            let runs = eo(s.on(t, t + 0.6)) * (1.0 - ei(s.on(4.0, 4.4)));
            puddle(fx, up((b.at.0, b.at.1 + 1.9), LOW), 2.2 * runs, INK, s.seed + 9, &[]);
        }
    }
}

/// A big drop of ink in the air at `at`.
fn blot(fx: &mut Fx, at: P3, r: f64) {
    let mut t = Tool::new(Place::page(at.2));
    t.taper(&[(at.0, at.1 - 2.6 * r), (at.0, at.1)], 0.1 * r, 0.8 * r, INK)
        .flat();
    t.dot((at.0, at.1), r, INK).flat();
    t.oval((at.0 - 0.35 * r, at.1 - 0.1 * r), 0.16 * r, 0.3 * r, WHITE)
        .flat();
    fx.tool(t);
}

/// One of the enemies at `c`: it pulls a note over its head, and that holds, and holds, until the beat of its row.
fn under_a_note(fx: &mut Fx, s: &Strike, c: P, him: Option<Him>, ball: usize) {
    let dir = s.dir();
    let t = him.map_or(1.0, |h| h.b);
    let popped = him.is_some_and(|h| h.popped);
    let domed = him.is_some_and(|h| h.domed);
    let m = s.on(t, t + 0.95);
    // it stands printed beside it; and then over it
    let hop = eio(s.on(-2.5, -2.05));
    let at = (c.0 + 2.9 * dir * (1.0 - hop), c.1 - 0.25 - 1.5 * bump(hop));
    if s.b < t + 0.95 {
        let k = 0.09 * ring(s.since(-2.05), 4.0, 0.4);
        roof(fx, (at.0, at.1 + k), MID + 0.9, dir, m);
    }
    let foot = (c.0, c.1 + 1.25);
    let seed = s.seed + 11 * ball as u64;
    fx.crown(up(foot, LOW), 2.4, through(s.since(t + 0.25), 0.7), hex(0x2a2440), seed);
    let floods = eo(s.on(t + 0.2, t + 0.7)) * (1.0 - ei(s.on(4.0, 4.4)));
    if floods > 0.02 && !popped {
        puddle(fx, up((c.0, c.1 + 1.9), LOW), 2.7 * floods, INK, seed, &[]);
    }
    let Some(h) = him.filter(|_| !domed) else {
        return;
    };
    if popped {
        // the ink runs all round it: where it stood the page is dry and clean, a ball in size
        if floods > 0.02 {
            clean_round(fx, c, floods, seed);
        }
        return;
    }
    // its own colour runs out of it after the ink
    let runs = eo(s.on(t + 0.45, t + 1.15));
    let back = eio(s.on(4.0, 4.4));
    if runs > 0.0 {
        // (down over its mat, and into the puddle)
        let down = [(-0.52, 2.0), (0.1, 2.35), (0.62, 1.9)]
            .map(|(x, y)| [(c.0 + 0.85 * x, c.1 + 0.4), (c.0 + x, c.1 + lerp(0.5, y, runs))]);
        let left = 1.0 - back;
        puddle(
            fx,
            up((c.0, c.1 + 2.05), LOW + 0.05),
            2.2 * runs * left,
            h.glass,
            seed + 1,
            if s.b < t + 1.3 { &down } else { &[] },
        );

        // (what a later note of the turn has burst is not there any more)
        let clear = runs * (1.0 - back) * f64::from(h.here(s.b));
        let mut w = Tool::new(Place::facing(up(c, MID + 0.2), 0.0));
        w.dot((0.0, 0.0), 0.96, CLEAR).flat().glass(0.86 * clear);
        fx.tool(w);
        let mut w = Tool::new(Place::facing(up(c, MID + 0.25), 0.0));
        for (i, x) in [-0.5, 0.08, 0.55].into_iter().enumerate() {
            let (a, z) = (seg(runs, 0.1 * i as f64, 0.6), seg(s.b, t + 0.8, t + 1.3));
            let (y0, y1) = (lerp(0.1, -0.85, ei(z)), lerp(0.1, -0.88, a));
            if y0 > y1 + 0.1 && clear > 0.0 {
                w.taper(&[(x, y0), (1.1 * x, y1)], 0.13, 0.19, h.glass);
            }
        }
        w.oval((-0.4, 0.5), 0.24 * clear, 0.14 * clear, WHITE).flat();
        fx.tool(w);
    }
    let cowers = eio(s.on(-2.4, -2.05)) * (1.0 - eo(s.on(t, t + 0.15)));
    fx.pose(
        h.ball,
        Pose {
            off: (0.0, 0.18 * cowers),
            squash: -0.12 * cowers - 0.14 * bump(s.on(t, t + 0.9)),
            way: 0.5 * PI,
            ..Pose::REST
        },
    );
    let (look, open) = match s.b {
        b if b < -3.6 => return,
        b if b < -2.75 => ((0.0, 1.0), 0.8),
        b if b < -2.4 => ((dir, 0.1), 1.0),
        b if b < -1.85 => ((0.0, 0.0), 0.0),
        b if b < -1.45 => ((-1.0, 0.0), 1.0),
        b if b < -1.05 => ((1.0, 0.0), 1.0),
        b if b < t - 0.02 => ((0.0, 0.0), 0.62),
        b if b < t + 0.9 => ((0.0, 0.0), 0.0),
        b if b < t + 1.1 => ((0.0, 0.0), 1.0),
        b => ((0.0, -1.0), 0.72 * (1.0 - seg(b, 4.0, 4.2))),
    };
    let pale = Him {
        glass: mix(h.glass, WETS, runs * (1.0 - back)),
        ..h
    };
    pale.eyes(fx, s, ((0.0, 0.2 * cowers), 0.0, 1.0), look, open, 1.0);
}

/// A flat puddle that lies at `at`, `r` out to its sides, with the light on it, and what still runs into it.
fn puddle(fx: &mut Fx, at: P3, r: f64, col: Col, seed: u64, runs: &[[P; 2]]) {
    if r < 0.1 {
        return;
    }
    let shape = |k: f64, by: P| -> Vec<P> {
        (blob((0.0, 0.0), k * r, 0.8, seed).into_iter())
            .map(|p| (at.0 + p.0 + by.0, at.1 + 0.52 * p.1 + by.1))
            .collect()
    };
    let mut t = Tool::new(Place::page(at.2));
    for (x, y, k) in [(-1.12, 0.3, 0.11), (1.02, 0.42, 0.15), (1.2, -0.02, 0.08)] {
        t.oval((at.0 + x * r, at.1 + y * r), k * r, 0.7 * k * r, col).flat();
    }
    t.slab(&shape(1.0, (0.0, 0.0)), mix(col, INK, 0.3)).flat();
    for run in runs {
        t.taper(run, 0.15, 0.21, col).flat();
    }
    t.slab(&shape(0.9, (0.0, -0.05)), col).flat();
    t.slab(
        &shape(0.34, (-0.3 * r, 0.16 * r)),
        mix(col, WHITE, if col == INK { 0.4 } else { 0.7 }),
    )
    .flat();
    fx.tool(t);
}

/// Clean dry paper; and how the ink round it runs down: to where from its middle, and how thick.
const DRY: Col = hex(0xf2dcb4);
const RUNS: [(f64, f64, f64); 3] = [(-1.3, 3.0, 0.17), (0.15, 3.9, 0.24), (1.2, 3.3, 0.15)];

/// Ink all over the place at `c`; and where the ball stood, a round of the page that is dry and clean, a sharp note on it.
fn clean_round(fx: &mut Fx, c: P, k: f64, seed: u64) {
    let mut t = Tool::new(Place::page(LOW));
    t.slab(&blob(c, 2.15 * k, 1.0, seed), INK).flat();
    // it has splashed out to all sides, and runs on down
    for i in 0..9u64 {
        let turn = (i as f64 + 1.1 * rnd(seed, i)) * TAU / 9.0;
        let far = lerp(2.3, 3.3, rnd(seed, 20 + i)) * k;
        let r = lerp(0.14, 0.3, rnd(seed, 40 + i));
        t.taper(&[polar(c, turn, 1.5 * k), polar(c, turn, far)], 0.42, 0.7 * r, INK)
            .flat();
        t.dot(polar(c, turn, far), r, INK).flat();
    }
    for (x, y, r) in RUNS {
        let end = (c.0 + x, c.1 + y * k);
        t.taper(&[(c.0 + x, c.1 + 1.0), end], 1.2 * r, 0.8 * r, INK).flat();
        t.oval(end, r, 1.4 * r, INK).flat();
    }
    fx.tool(t);
    let mut t = Tool::new(Place::facing(up(c, LOW + 0.05), 0.0));
    t.dot((0.0, 0.0), 1.12, DRY).flat();
    for i in -2..=2 {
        let y = 0.4 * f64::from(i);
        let x = (1.2 - y * y).max(0.0).sqrt();
        t.rod((-x, y), (x, y), 0.035, hex(0x8a6a54)).flat();
    }
    t.rod((0.2, -0.4), (0.2, 0.62), 0.07, INK).flat();
    t.oval((-0.08, -0.42), 0.33, 0.24, INK).flat();
    fx.tool(t);
}

/// What it leaves: the notes that have run, dry now, and what ran off the enemy; of one that is gone the clean round.
fn run_ink(fx: &mut Fx, s: &Strike) {
    let a = eio(s.on(1.5, 3.5));
    if a <= 0.0 {
        return;
    }
    for (i, (p, row)) in printed(s).into_iter().enumerate() {
        if fx.seen(p, 5.5) {
            melts(&mut fx.paper(), p, melted(s.b, row), 0.3 * a, s.seed + i as u64);
        }
    }
    for b in s.blows.iter().filter(|b| b.kind == HitKind::Own && !b.shielded) {
        let (seed, foot) = (s.seed + 11 * b.ball as u64, (b.at.0, b.at.1 + 1.9));
        if b.popped {
            let mut pen = fx.paper();
            pen.poly(&blob(b.at, 2.15, 1.0, seed), INK, 0.62 * a);
            for (x, y, r) in RUNS {
                let end = (b.at.0 + x, b.at.1 + y);
                pen.stroke(&[(end.0, b.at.1 + 1.0), end], 2.4 * r, 1.6 * r, INK, 0.62 * a);
                pen.disc(end, 1.2 * r, INK, 0.62 * a);
            }
            pen.disc(b.at, 1.12, DRY, a);
        } else {
            fx.stain().poly(&blob(foot, 2.1, 1.3, seed), hex(0x5a5470), 0.6 * a);
            fx.soak((foot.0, foot.1 + 0.1), 1.7, b.glass, 0.8 * a, seed + 1);
        }
    }
}
