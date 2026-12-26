//! BASS FLUTE's show ([`Show`]): its head joint is bent like the handle of an umbrella, and so it is one: a gentleman in
//! cobalt and white with a bowler, who means so well that nobody survives it dry.
//!
//! - Ordinary, Allow me (wave, area): three endings. Round you go: it opens under the enemy, seen from above, and that runs
//!   round on its rim, faster and faster; it stops dead, and the enemy does not. Shelter: rain on everybody; it opens over
//!   the enemy alone, bows to it, and empties its whole brim on it. The tablecloth: whipped out from under cup, vase and
//!   enemy, and all of them still stand; one tiny tap, and the enemy goes over.
//! - LV2, AFTER YOU (freeze): both step up, both step down, both step up: bump. After you; no, after you; both go: bump; both
//!   bow: tock. It goes on like that through the enemy's whole lost turn.
//! - LV3, RUSH HOUR (swarm): the city in the rain from straight above. Dark umbrellas in two rows all hurry one way, and the
//!   enemy is thrown from one cloth on to the next. Then an empty street; and one more, in yellow, late, with its briefcase.
//! - LOW, ONE DROP (wave): it rains until the printed notes melt. The enemy creeps under one of them as if that were an
//!   umbrella; it runs, and so does the enemy's own colour, out of its glass into a puddle; and that looks back at it.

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
    lv2: Act::new(after_you)
        .cold()
        .marks(treads)
        .camera(Wants::Foes(2.5), -3.5, -0.5),
    lv3: Act::new(rush_hour).cold().marks(dripped),
    low: Act::new(one_drop).cold().marks(run_ink),
    wears: Some(worn),
};

// ---- the umbrella

/// Its cloth in turn, the blue one's folds in the shade and in the light; water.
const COBALT: Col = hex(0x0a5cf0);
const COBALT_LO: Col = hex(0x0a3ab0);
const COBALT_HI: Col = hex(0x4f8dff);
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
    /// Where its eyes look (ahead of it and up, -1 to 1) and how far they are open.
    look: P,
    wakes: f64,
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
        let eyes = Eyes {
            look: (self.look.0 * self.dir, self.look.1),
            open: self.wakes,
            wide: 1.0,
            lid: COBALT_LO,
        };
        let c = place.point((lerp(0.02, 0.1, o), lerp(-1.0, -0.86, o)));
        eyes.draw(
            fx,
            up(c, self.at.2 + 0.05),
            lerp(0.72, 1.0, o) * k,
            self.lean * self.dir,
        );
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
    /// Where its eyes look (ahead of it and up, -1 to 1) and how far they are open.
    look: P,
    open: f64,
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
            look: (0.9, 0.0),
            open: 1.0,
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
        // its cloth rolled tight round it: slim at the tip, the ends of its ribs standing off at the hem
        let half = [(0.1, 0.42), (0.24, 0.85), (0.38, 1.4), (0.47, 2.0), (0.6, 2.5)];
        let mut roll: Vec<P> = smooth(&half, 3);
        roll.extend([(0.2, 2.36), (-0.2, 2.36)]);
        roll.extend(smooth(&half, 3).iter().rev().map(|p| (-p.0, p.1)));
        let bend = smooth(
            &[
                (0.0, 2.2),
                (0.0, 2.85),
                (0.12, 3.18),
                (0.42, 3.34),
                (0.72, 3.18),
                (0.82, 2.78),
            ],
            4,
        );
        let mut t = Tool::new(place);
        if self.edge {
            const RIM: f64 = 0.1;
            t.taper(&bend, (0.14 + RIM) * k, (0.19 + RIM) * k, CREAM).flat();
            t.taper(&[(0.0, 0.0), (0.0, 0.6)], (0.07 + RIM) * k, (0.12 + RIM) * k, CREAM)
                .flat();
            let mut round: Vec<P> = half.iter().map(|p| (p.0 + 1.2 * RIM, p.1)).collect();
            round.push((0.6 + RIM, 2.5 + RIM));
            round.extend(round.clone().iter().rev().map(|p| (-p.0, p.1)));
            t.slab(&round, CREAM).flat();
        }
        t.taper(&[(0.0, 0.0), (0.0, 0.6)], 0.07 * k, 0.12 * k, STEEL);
        // the flute's bent head
        t.taper(&bend, 0.14 * k, 0.19 * k, STEEL).metal();
        t.slab(&roll, COBALT)
            .flat()
            .taper(
                &[(-0.05, 0.6), (-0.24, 1.5), (-0.36, 2.34)],
                0.03 * k,
                0.09 * k,
                COBALT_HI,
            )
            .flat()
            .taper(&[(0.08, 0.6), (0.26, 1.5), (0.42, 2.38)], 0.03 * k, 0.09 * k, COBALT_LO)
            .flat();
        t.slab(&[(-0.32, 1.0), (0.32, 1.0), (0.4, 1.3), (-0.4, 1.3)], CLOTH)
            .flat();
        fx.tool(t);
        let c = place.point((0.04, 1.85));
        let eyes = Eyes {
            look: (self.look.0 * self.dir, self.look.1),
            open: self.open,
            wide: 1.0,
            lid: COBALT_LO,
        };
        eyes.draw(fx, up(c, self.at.2 + 0.05), 0.72 * k, self.lean * self.dir);
        if let Some((lift, tip)) = self.hat {
            let p = place.point((0.4 + 0.3 * tip, 3.45 + lift));
            bowler(
                fx,
                Place::facing(up(p, self.at.2 + 0.1), (self.lean + tip) * self.dir).scaled(self.dir, 1.0),
                0.95 * k,
            );
        }
    }
}

/// How far through its `life` a thing is that started `age` seconds ago: below 0, and so not there, before it does.
fn through(age: f64, life: f64) -> f64 {
    if age < 0.0 { -1.0 } else { age / life }
}

// ---- whom it strikes

/// Nothing one sees, in balls: how far out of its place every enemy is as long as an attack of his plays, by which [`jam`]
/// knows that the gentleman is there, and not with it: there is only one of him.
const HAIR: f64 = 1e-4;

fn busy(fx: &mut Fx, s: &Strike) {
    let k = eio(s.on(-4.0, -3.6)) * (1.0 - eio(s.on(3.5, 3.9)));
    for f in &s.foes {
        let off = (HAIR * k, 0.0);
        fx.pose(f.ball, Pose { off, ..Pose::REST });
    }
}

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
        // (on the very beat it still stands: the picture does)
        self.leaves.is_none_or(|t| b < t + 0.01)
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
    busy(fx, s);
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
const BRIM: f64 = 2.45;
const RIDES: f64 = 1.6;
/// How far it all leans over to the neighbour that is struck in passing, so that this one is met.
const LEANS: f64 = 0.65;
/// When it stops dead, which its rider does not; and when that is back on its mat.
const STOPS: f64 = 2.0;
const BACK: f64 = 2.5;
/// When it stops with nothing but splinters on it, and they drop off.
const DROP: f64 = 1.5;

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
    let gone = him.is_none_or(|h| h.popped);
    let near = others(s);
    // it goes round so that it comes by the neighbour on the beat that strikes that one
    let at_one = near.first().map_or(-0.4 * dir, |o| angle(c, o.c));
    let spin = |b: f64| at_one + dir * TAU * turns(b);
    let over = |b: f64| match near.first() {
        Some(o) => polar((0.0, 0.0), angle(c, o.c), LEANS * eio(seg(b, 0.35, 0.95))),
        None => (0.0, 0.0),
    };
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
        // ... and it is open, and slides over the page; when all is over it slips out from under, and stands beside the mat
        let go = eio(s.on(-2.5, -1.0));
        let from = (home.0, home.1 - 1.3);
        let aside = eio(s.on(STOPS, BACK)) * f64::from(!gone);
        let beside = polar(c, free_way(s, c, if dir > 0.0 { PI } else { 0.0 }, 3.9), 3.9);
        let to = over(s.b);
        let at = along(along(from, (c.0 + to.0, c.1 + to.1), go), beside, aside);
        let stops = if gone { DROP } else { STOPS };
        let fwup = pop(s.on(-3.0, -2.7));
        let lift = pop(s.on(-0.04, 0.12)).max(0.0);
        let mut u = Canopy::own(up(at, LOW), lerp(lerp(1.95, BRIM, lift), 2.0, aside) * fwup);
        u.turn = if s.b < 0.3 {
            spin(0.3) - dir * 1.6 * (0.3 - s.b).min(2.5)
        } else {
            spin(s.b.min(stops)) + 0.14 * ring(s.since(stops), 5.0, 0.35)
        };
        u.blur = s.on(1.1, 1.7) * f64::from(s.b < stops);
        u.open = 1.0 - ei(s.on(4.0, 4.4));
        u.draw(fx);
        // its eyes go round with its rider; then its top is empty: it looks for it, there, and there; and there it is
        let opens = pop(s.on(0.55, 0.8)) * (1.0 - s.on(4.0, 4.2));
        let rider = if s.b < stops { spin(s.b) } else { angle(at, c) };
        let looks = stops + if gone { 0.0 } else { 0.75 };
        let look = match s.b {
            b if b < stops => (cos(rider), -sin(rider)),
            b if b < looks => (0.0, 0.0),
            b if b < looks + 0.25 => (-1.0, -0.2),
            b if b < looks + 0.5 && !gone => (1.0, -0.2),
            // (and once more, in case)
            b if gone && (2.5..3.0).contains(&b) => (1.0, -0.2),
            _ if gone => (0.0, 0.0),
            _ => (cos(rider), -sin(rider)),
        };
        let blinks = if gone { looks + 0.35 } else { looks + 0.5 };
        if opens > 0.1 {
            let eyes = Eyes {
                look,
                open: 1.0 - bump(s.on(blinks, blinks + 0.2)),
                wide: 1.0,
                lid: COBALT_LO,
            };
            eyes.draw(fx, up((at.0, at.1 + 0.05), LOW + 0.05), 1.25 * opens, 0.0);
        }
    }
    hits(fx, s, UP, Hit { star: 0.6, ..UP });
    if let Some(h) = him.filter(|h| !h.domed) {
        if h.popped {
            splinters(fx, s, &h, (&spin, &over));
        }
        rides(fx, s, &h, (&spin, &over));
    }
    for o in near.iter().filter(|o| !o.popped && !o.domed && !gone) {
        // knocked in passing
        let u = s.on(o.b, o.b + 0.9);
        let way = spin(1.0) + 0.5 * dir;
        fx.pose(
            o.ball,
            Pose {
                off: polar((0.0, 0.0), way, 0.45 * bump(eo(u))),
                roll: 38.0 * dir * ring(s.since(o.b), 2.5, 0.9 * s.beat),
                ..Pose::REST
            },
        );
    }
}

/// How far the umbrella has turned at a beat, and how far it has gone from where it opened.
type Rim<'a> = (&'a dyn Fn(f64) -> f64, &'a dyn Fn(f64) -> P);

/// The enemy on the rim: round and round; and when the umbrella stops, it does not. It comes down on its mat, and that turns.
fn rides(fx: &mut Fx, s: &Strike, h: &Him, (spin, over): Rim<'_>) {
    if s.b < 0.02 {
        // there it comes; and what does it want down there?
        let dir = s.dir();
        let (look, wide) = match s.b {
            b if b < -2.4 => return,
            b if b < -1.15 => ((-dir, 0.0), 1.0),
            b if b < -0.05 => ((0.0, -1.0), 1.0),
            _ => ((0.0, 0.0), 1.3),
        };
        h.eyes(fx, s, ((0.0, 0.0), 0.0, 1.0), look, 1.0, wide);
        return;
    }
    if h.popped {
        return;
    }
    let out = |b: f64| RIDES * eio(seg(b, 0.3, 0.8));
    let at = |b: f64| polar(over(b), spin(b), out(b));
    let dir = s.dir();
    // (its face leans out as it flies round)
    let mut pose = Pose {
        off: at(s.b),
        lift: 0.7 * pop(s.on(0.0, 0.2)),
        ..Pose::REST
    };
    if s.b < STOPS {
        if s.b > 0.8 {
            for i in 1..4 {
                let p = at(s.b - 0.05 * f64::from(i));
                let there = up((h.c.0 + p.0, h.c.1 + p.1), MID - 0.1);
                fx.ghost(1 - s.side, there, 0.95, 0.5 - 0.11 * f64::from(i));
            }
        }
        pose.roll = 24.0 * sin(spin(s.b)) * s.on(0.3, 0.8);
        (pose.squash, pose.way) = (-0.1 * s.on(0.8, 1.4), spin(s.b));
    } else {
        // on past the rim, and down; then round and round on its foot, less and less
        let from = at(STOPS);
        let past = polar(from, spin(STOPS) + 0.5 * PI * dir, 2.4);
        let u = s.on(STOPS, BACK);
        let (p, _) = along_path(&curve(from, past, (0.0, 0.0), 12), u);
        let left = (1.0 - s.on(BACK, 4.1)) * f64::from(s.b >= BACK);
        let an = dir * TAU * 1.6 * s.since(BACK).max(0.0) / s.beat;
        pose.off = (p.0 + 0.42 * left * cos(an), p.1 + 0.26 * left * sin(an));
        pose.lift = 0.7 * (1.0 - u) + 2.0 * bump(u);
        pose.roll = 24.0 * sin(spin(STOPS)) * (1.0 - u) + 22.0 * left * sin(an);
        let lands = s.since(BACK);
        (pose.squash, pose.way) = (-0.24 * fade(lands, 0.2), 0.5 * PI);
        fx.dust((h.c.0, h.c.1 + 0.4), 1.7, through(lands, 0.45), s.seed + 4);
    }
    fx.pose(h.ball, pose);
    let roll = pose.roll * PI / 180.0;
    if s.b < 0.5 {
        h.eyes(fx, s, (pose.off, roll, 1.0), (0.0, 0.0), 1.0, 1.3);
    } else if s.b < 4.2 && h.here(s.b) {
        let c = up((h.c.0 + pose.off.0, h.c.1 + pose.off.1), MID + 0.3 + 0.2 * pose.lift);
        let size = 1.0 - s.on(4.0, 4.2);
        dizzy(fx, c, size, roll, dir * 9.0 * s.now * lerp(1.0, 0.6, s.on(BACK, 4.0)));
    }
}

/// The eyes of one that has been round too often: two spirals that turn, `k` big, on a ball at `at` rolled by `roll`.
fn dizzy(fx: &mut Fx, at: P3, k: f64, roll: f64, turn: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    for x in [-0.42, 0.42] {
        t.dot((x, 0.1), 0.39, WHITE).flat();
        let coil: Vec<P> = (0..=22)
            .map(|i| f64::from(i) / 22.0)
            .map(|u| polar((x, 0.1), -turn + TAU * 1.7 * u, 0.02 + 0.3 * u))
            .collect();
        t.taper(&coil, 0.055, 0.06, INK).flat();
    }
    fx.tool(t);
}

/// Of one that burst only the splinters go round, all in their places, as if it were still there; and drop off.
fn splinters(fx: &mut Fx, s: &Strike, h: &Him, (spin, over): Rim<'_>) {
    const N: u32 = 7;
    let there = eo(s.on(0.12, 0.45)) * (1.0 - s.on(3.0, 3.6));
    let slides = s.since(DROP);
    let to = over(s.b);
    let (out, falls) = (
        2.0 + 1.5 * eo(seg(slides, 0.0, 0.35)),
        1.2 * bump(seg(slides, 0.0, 0.3)),
    );
    for i in 0..N {
        let a = spin(s.b.min(DROP)) + f64::from(i) * TAU / f64::from(N);
        let p = polar((h.c.0 + to.0, h.c.1 + to.1), a, out * there.max(0.3));
        let on_top = if s.b < DROP { 1.5 } else { 0.4 + falls };
        let lies = 0.9 * rnd2(s.seed, u64::from(i)) * eo(seg(slides, 0.0, 0.35));
        let mut t = Tool::new(Place::along(up(p, on_top), a + 0.5 * PI + lies).scaled(there, there));
        t.slab(
            &[(-0.5, -0.3), (0.62, -0.12), (0.2, 0.5), (-0.36, 0.34)],
            mix(h.glass, WHITE, 0.35),
        )
        .taper(&[(-0.24, -0.08), (0.2, 0.02)], 0.1 * there, 0.05 * there, WHITE)
        .flat();
        fx.tool(t);
    }
}

// ---- it shelters you

/// Light blue, as a sheet of water is.
const SHEET: Col = hex(0x9ad8ff);

/// The second time: it rains on everybody, and it opens over the enemy alone. Then it bows to it.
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
    let stands = q(-1.3, -2.75);
    let go = s.on(-3.0, -1.35);
    let hops = bump(4.0 * go - (4.0 * go).floor()) * f64::from(go < 1.0);
    let mut u = Brolly {
        at: up(along(from, stands, eio(go)), MID + 1.2),
        lean: lerp(0.0, 0.17, opens),
        dir,
        k: 0.84 * pop(s.on(-3.4, -3.1)),
        open: opens,
        hat: Some((0.12 * hops, 0.0)),
        streak: 0.0,
        look: (0.8, -0.5),
        wakes: 1.0,
    };
    u.at.1 -= 0.7 * hops;
    u.lean += 0.12 * hops;
    // how far it bows: on the one, all at once; and where nobody is left to greet, once more, ever so carefully
    let mut tips = ei(s.on(-0.3, 0.0)) * (1.0 - eio(s.on(0.45, 0.7)));
    if gone {
        tips = tips.max((0.45 * eio(s.on(0.85, 1.2)) + 0.55 * ei(s.on(1.36, 1.5))) * (1.0 - eio(s.on(2.0, 2.4))));
    }
    u.lean += 0.62 * tips;
    // it stands back, and shakes itself like a dog
    let back = eio(s.on(0.45, 0.75));
    let shakes = if gone { 0.0 } else { bump(s.on(0.75, 1.4)) };
    u.lean += 0.26 * shakes * sin(TAU * 4.5 * s.now);
    u.open -= 0.3 * shakes * (0.5 + 0.5 * cos(TAU * 4.5 * s.now));
    u.at.0 -= dir * (1.55 * back + 0.1 * tips);
    let greets = eio(s.on(1.8, 2.0)) * (1.0 - eio(s.on(2.45, 2.65)));
    u.hat = Some((
        0.85 * greets + 0.4 * fade(s.since(0.0), 0.3) * f64::from(s.b >= 0.0),
        0.65 * greets,
    ));
    u.wakes = (1.0 - s.on(-0.3, -0.1) * (1.0 - s.on(0.4, 0.5))) * (1.0 - f64::from(shakes > 0.05));
    if gone && s.b > 0.8 {
        u.wakes = 1.0 - bump(s.on(1.75, 1.95));
    }
    if s.b > 1.7 {
        u.look = (0.9, -0.7);
    }
    u.draw(fx);
    let brim = u.brim();
    if shakes > 0.02 {
        for (i, x) in [-1.0, 0.0, 1.0].into_iter().enumerate() {
            fx.arc3(
                u.at,
                2.9 + 0.25 * x,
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
    if !gone {
        for (i, o) in others(s).iter().enumerate() {
            // shaken off, over all the others
            for j in 0..5u32 {
                let left = 0.76 + 0.05 * f64::from(j);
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
                1.6,
                through(s.since(1.0), 0.5),
                WATER,
                s.seed + 9 + i as u64,
            );
        }
        // the last one: it has been hanging at the brim all the time, right over its nose
        let nose = (c.0, c.1 - 0.7);
        let hangs = s.on(2.5, 2.8);
        let falls = s.on(2.8, 3.0);
        if hangs > 0.0 && falls < 1.0 {
            let from = along(brim, (c.0, brim.1), 0.9);
            drop(fx, up(along(from, nose, ei(falls)), MID + 2.0), 0.0, 0.36 * hangs);
        }
        fx.crown(up(nose, MID + 0.9), 1.0, through(s.since(3.0), 0.5), WATER, s.seed + 31);
    }
    if let Some(h) = him.filter(|h| !h.domed) {
        let wet = fade(s.since(0.0), 0.5) * f64::from(s.b >= 0.0);
        let nod = fade(s.since(3.0), 0.3);
        // it shivers in the rain; and it does so again
        let shivers = 0.03 * s.on(-3.9, -3.7) * f64::from(s.b < -1.0) + 0.025 * s.on(1.9, 2.1) * f64::from(s.b < 2.8);
        fx.pose(
            h.ball,
            Pose {
                squash: -0.16 * wet - 0.12 * nod + shivers * sin(s.t * 60.0),
                way: 0.5 * PI,
                ..Pose::REST
            },
        );
        if h.here(s.b) && s.b >= 0.35 {
            soaked(fx, s, h.c);
        }
        let blinks = 1.0 - bump(s.on(1.35, 1.55));
        let (look, open, wide) = match s.b {
            b if b < -3.5 => return hits(fx, s, WET, WET),
            b if b < -1.0 => ((-0.3 * dir, 0.7), 0.6, 1.0),
            // (how kind)
            b if b < -0.05 => ((-0.8 * dir, 0.7), 1.0, 1.0),
            b if b < 0.55 => ((0.0, 0.0), 0.0, 1.0),
            // (soaked; it looks at us)
            b if b < 2.0 => ((0.0, 0.0), 0.6 * blinks, 1.0),
            b if b < 2.6 => ((-0.9 * dir, 0.4), 0.62, 1.0),
            b if b < 3.0 => ((0.0, 1.0), 1.0, 1.15),
            b if b < 3.35 => ((0.0, 0.0), 0.0, 1.0),
            _ => ((0.0, 0.0), 0.55, 1.0),
        };
        h.eyes(fx, s, ((0.0, 0.0), 0.0, 1.0), look, open, wide);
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

/// What a ball at `c` looks like after that: water over its head like wet hair, that runs down at its cheeks and drips off it, one
/// drop at a time.
fn soaked(fx: &mut Fx, s: &Strike, c: P) {
    let dries = 1.0 - s.on(3.6, 4.3);
    let a = eo(s.on(0.35, 0.6)) * dries;
    let mut t = Tool::new(Place::facing(up(c, MID + 0.22), 0.0));
    let mut hair: Vec<P> = (0..=14)
        .map(|i| polar((0.0, 0.0), PI * (0.06 + 0.88 * f64::from(i) / 14.0), 0.98))
        .collect();
    // (its lower edge hangs in points, and they creep down)
    let creeps = 0.5 * s.on(0.5, 2.0) + 0.5 * s.on(2.0, 3.6);
    for (x, y) in [
        (-0.93, 0.1 - 0.35 * creeps),
        (-0.74, 0.5),
        (-0.42, 0.52 - 0.1 * creeps),
        (-0.14, 0.72),
        (0.12, 0.44 - 0.12 * creeps),
        (0.42, 0.7),
        (0.7, 0.5),
        (0.93, 0.05 - 0.4 * creeps),
    ] {
        hair.push((x, y));
    }
    t.slab(&hair, SHEET).flat().glass(0.85 * a);
    t.taper(
        &smooth(&[(-0.62, 0.66), (-0.3, 0.86), (0.1, 0.9)], 3),
        0.05 * a,
        0.04 * a,
        WHITE,
    )
    .flat();
    fx.tool(t);
    // drip; drip
    for i in 0..6u32 {
        let from = 0.62 + 0.5 * f64::from(i);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let (swells, falls) = (s.on(from - 0.3, from), s.on(from, from + 0.3));
        if swells <= 0.0 || falls >= 1.0 || s.b > 3.7 {
            continue;
        }
        let p = (c.0 + 0.78 * side, c.1 + 0.82 + 1.3 * ei(falls));
        drop(fx, up(p, MID + 0.6), 0.0, 0.21 * swells);
    }
    for i in 0..5u32 {
        let lands = 0.92 + 0.5 * f64::from(i);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let u = through(s.since(lands), 0.3);
        if (0.0..1.0).contains(&u) {
            fx.light().ring(
                (c.0 + 0.78 * side, c.1 + 2.1),
                0.15 + 0.4 * u,
                0.09,
                WHITE,
                0.85 * (1.0 - u),
            );
        }
    }
}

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

/// All the water of a canopy, that runs off its brim at `from` and down on `to` at the beat `b`: one sheet with a white edge.
fn pours(fx: &mut Fx, s: &Strike, from: P, to: P, b: f64) {
    let now = if b == 0.0 { s.now } else { s.since(b) };
    let head = eo(seg(now, -0.05, 0.05));
    let tail = ei(seg(now, 0.16, 0.36));
    if now < -0.05 {
        return;
    }
    if tail < 1.0 {
        let (y0, y1) = (lerp(from.1, to.1, tail), lerp(from.1, to.1, head));
        let n = 10;
        let side = |x: f64, more: f64| -> Vec<P> {
            (0..=n)
                .map(|i| {
                    let u = f64::from(i) / f64::from(n);
                    let y = lerp(y0, y1 + more, u);
                    let v = seg(y, from.1, to.1);
                    let w = lerp(0.42, 1.0, eo(v)) + 0.05 * sin(5.0 * y - 40.0 * now) + more;
                    (lerp(from.0, to.0, eo(1.6 * v)) + x * w, y)
                })
                .collect()
        };
        let sheet = |more: f64| {
            let mut all = side(-1.0, more);
            all.extend(side(1.0, more).into_iter().rev());
            all
        };
        let mut t = Tool::new(Place::page(MID + 1.4));
        t.slab(&sheet(0.0), SHEET).flat().glass(0.62);
        for x in [-1.0, 1.0] {
            t.taper(&side(x, 0.0), 0.1, 0.13, WHITE).flat();
        }
        fx.tool(t);
    }
    fx.crown(up(to, LOW), 2.3, through(now - 0.02, 0.8), SHEET, s.seed + 17);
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

/// How big the cloth is, half a side; and from where the enemy's middle is he pulls.
const HALF: f64 = 2.5;
const PULLS: P = (-3.7, 2.45);
/// What stands on it: where a cup stands and where a vase, their feet.
const CUP: P = (-1.6, 1.62);
const VASE: P = (1.95, 1.8);
/// How it hits as the cloth goes, and the wind of it.
const YANK: Hit = Hit {
    star: 0.0,
    light: 0.6,
    dust: 0.3,
    jolt: 0.0,
    ..Hit::FULL
};
const WIND: Hit = Hit {
    star: 0.3,
    light: 0.4,
    dust: 0.0,
    jolt: 0.45,
    ..Hit::FULL
};

/// A cup on its saucer, its foot at `at`, tilted by `roll`.
fn cup(fx: &mut Fx, at: P3, k: f64, roll: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.oval((0.0, 0.1), 0.86, 0.2, WHITE)
        .oval((0.0, 0.15), 0.5, 0.09, hex(0x9fc4ff))
        .flat()
        .taper(
            &smooth(&[(0.42, 0.78), (0.78, 0.82), (0.8, 0.5), (0.4, 0.36)], 4),
            0.09 * k,
            0.09 * k,
            WHITE,
        );
    let half = [(0.2, 0.14), (0.42, 0.34), (0.5, 0.64), (0.54, 0.96)];
    let mut bowl: Vec<P> = smooth(&half, 3);
    bowl.extend(smooth(&half, 3).iter().rev().map(|p| (-p.0, p.1)));
    t.slab(&bowl, WHITE)
        .bar(-0.5, 0.6, 0.5, 0.76, COBALT)
        .flat()
        .oval((0.0, 0.96), 0.52, 0.12, hex(0x8a4a1e))
        .flat();
    fx.tool(t);
}

/// A slim vase with one flower in it, its foot at `at`: `petals` of its five are left; tilted by `roll`.
fn vase(fx: &mut Fx, at: P3, k: f64, roll: f64, petals: usize) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.taper(
        &smooth(&[(0.0, 0.9), (0.03, 1.5), (0.0, 2.0)], 4),
        0.07 * k,
        0.07 * k,
        LEAF,
    )
    .flat()
    .slab(&smooth(&[(0.02, 1.36), (0.3, 1.72), (0.52, 1.72), (0.3, 1.4)], 3), LEAF);
    let half = [(0.26, 0.0), (0.42, 0.32), (0.34, 0.66), (0.16, 0.94), (0.24, 1.2)];
    let mut body: Vec<P> = smooth(&half, 3);
    body.extend(smooth(&half, 3).iter().rev().map(|p| (-p.0, p.1)));
    t.slab(&body, hex(0x14a89c)).metal();
    for i in 0..petals {
        let a = 0.5 * PI - TAU * i as f64 / 5.0;
        t.dot((0.31 * cos(a), 2.12 + 0.31 * sin(a)), 0.23 * k, PETAL).flat();
    }
    t.dot((0.0, 2.12), 0.17 * k, hex(0xffd21e)).flat();
    fx.tool(t);
}

/// The flower's leaf and its petals.
const LEAF: Col = hex(0x2f9e3a);
const PETAL: Col = hex(0xff4fa0);

/// The third time: everybody knows this one. A cloth laid for tea, and the enemy in the middle of it; he hooks it, and pulls. All
/// that stood on it stands. He tips his hat; and gives the enemy one tiny tap.
fn tablecloth(fx: &mut Fx, s: &Strike) {
    let dir = s.dir();
    let c = spot(s);
    let him = first(s);
    // (it may be gone at once, or a little later)
    let gone = him.is_none_or(|h| h.leaves.is_some());
    let since = him.and_then(|h| h.leaves).unwrap_or(0.0);
    let q = |x: f64, y: f64| (c.0 + dir * x, c.1 + y);
    // he comes hopping from the ball that sends him
    let from = (s.me.0 + 2.2 * dir, s.me.1 + 1.3);
    let stands = q(PULLS.0, PULLS.1);
    let go = s.on(-3.9, -3.2);
    let hops = bump(3.0 * go - (3.0 * go).floor()) * f64::from(go < 1.0);
    let mut g = Gent::at(up(along(from, stands, eio(go)), MID + 0.9), dir);
    g.k = pop(s.on(-4.0, -3.8));
    g.at.1 -= 0.6 * hops;
    g.edge = true;
    // back a step, and down he dips, from under his hat: his handle is in the hem; and up again, the cloth with him, and under his
    // hat
    let backs = eio(s.on(-1.9, -1.5)) * (1.0 - eio(s.on(0.5, 0.9)));
    let dips = eio(s.on(-1.4, -1.0));
    let pulls = eo(s.on(-0.14, 0.1));
    let bent = dips * (1.0 - pulls);
    let swings = bump(s.on(0.0, 0.5));
    g.at.0 -= dir * (1.55 * backs + 0.3 * eio(s.on(-0.6, -0.15)) * (1.0 - pulls));
    g.at.1 -= 0.3 * bump(s.on(0.5, 0.9));
    let hangs = g.place().point((0.4, 3.45));
    g.lean = 0.14 * hops + 1.44 * bent - 0.3 * swings;
    let off_him = eio(s.on(-1.45, -1.3)) * (1.0 - eio(s.on(0.1, 0.4)));
    // the tap: with his tip, ever so lightly
    let taps = eio(s.on(2.72, 3.0)) * (1.0 - eio(s.on(3.12, 3.4))) * f64::from(!gone);
    let poke = q(-1.05, 0.35);
    (g.at.0, g.at.1) = along((g.at.0, g.at.1), poke, taps);
    g.lean -= 0.95 * taps;
    // he looks at it; at us, and tips his hat
    let hello = if gone { since + 0.9 } else { 2.0 };
    let greets = eio(s.on(hello - 0.25, hello)) * (1.0 - eio(s.on(hello + 0.45, hello + 0.65)));
    let to_us = s.b > hello - 0.3 && s.b < hello + 0.6 || s.b > 3.5 && !gone;
    g.look = if to_us { (0.0, 0.0) } else { (1.0, -0.2 * dips) };
    g.open = 1.0 - bump(s.on(hello, hello + 0.3));
    g.hat = (off_him <= 0.0).then_some((0.95 * greets, 0.5 * greets));

    // the cloth, laid; and away with it
    let lays = pop(s.on(-3.3, -2.95));
    let away = s.on(-0.25, 0.3);
    if lays > 0.02 && away < 1.0 {
        checks(fx, LOW, 7, |u, v| {
            // (its near hem goes first, its far one after it, and all of it behind him in a heap)
            let v_ = v * HALF * lays;
            let near = seg(away, 0.0, 0.6);
            let far = seg(away, 0.18, 1.0);
            let x = lerp(-HALF * lays, HALF * lays, 0.5 + 0.5 * u);
            let x = lerp(x, -9.0 + 0.6 * u, lerp(eio(near), eio(far), 0.5 + 0.5 * u));
            let thin = 1.0 - 0.5 * bump(away.min(0.75)) - 0.2 * away;
            let wave = 0.3 * bump(away) * sin(2.0 * x + 1.0);
            // (hooked, the hem stands up a little where he has it)
            let pinch = 0.38 * bent * bump(0.5 + 0.7 * (v - 0.42)) * f64::from(u < -0.7);
            q(x - pinch, v_ * thin + wave + 0.7 * bump(away))
        });
    }
    if away > 0.0 && away < 1.0 {
        for y in [-1.5, 0.4, 2.2] {
            let at = up(q(-1.2 - 3.0 * away, y), MID + 0.2);
            fx.streaks(at, if dir > 0.0 { 0.0 } else { PI }, 3.4, 0.5, WHITE, 0.59);
        }
    }
    // what stands on it: set down, and it stands. It rings, ever so softly
    let rings = 0.05 * ring(s.since(0.0), 7.0, 0.35);
    let clears = 1.0 - ei(s.on(3.98, 4.4));
    let lets_go = since + 1.5;
    for (i, foot) in [CUP, VASE].into_iter().enumerate() {
        let at = -2.75 + 0.25 * i as f64;
        let falls = 1.0 - ei(s.on(at - 0.25, at));
        let k = eo(s.on(at - 0.25, at - 0.1)) * clears;
        let p = q(foot.0, foot.1 - 2.6 * falls);
        let p = up(p, if i == 0 { MID + 0.6 } else { MID + 0.5 });
        if i == 0 {
            cup(fx, p, k, -dir * rings);
        } else {
            let left = if gone && s.b >= lets_go { 4 } else { 5 };
            vase(fx, p, k, dir * rings, left);
        }
    }
    if gone && s.b >= lets_go {
        // it lets go of one petal: down that sails, to and fro
        let u = s.on(lets_go, lets_go + 1.1);
        let top = q(VASE.0, VASE.1 - 2.43);
        let p = (top.0 + 0.55 * sin(2.5 * PI * u) * (1.0 - 0.4 * u), top.1 + 2.65 * u);
        let mut t = Tool::new(Place::facing(up(p, MID + 0.7), 0.9 * cos(2.5 * PI * u)));
        t.oval((0.0, 0.0), 0.29 * clears, 0.2 * clears, PETAL).flat();
        fx.tool(t);
    }
    if off_him > 0.0 {
        // (it stays where he has left it: in the air)
        let bob = 0.1 * bump(s.on(-1.4, -0.9)) + 0.06 * sin(TAU * s.now);
        let p = along(g.place().point((0.4, 3.45)), (hangs.0, hangs.1 - bob), off_him);
        let tip = g.lean * dir * (1.0 - off_him);
        bowler(fx, Place::facing(up(p, g.at.2 + 0.1), tip).scaled(dir, 1.0), 0.95);
    }
    g.k *= clears;
    g.draw(fx);
    if let Some(h) = him.filter(|h| !h.domed) {
        let (pose, roll) = like_a_coin(s, dir);
        fx.pose(h.ball, pose);
        let (look, open, wide) = match s.b {
            b if b < -2.95 => ((-0.9 * dir, 0.0), 0.0, 1.0),
            b if b < -2.4 => ((-0.6 * dir, -0.9), 1.0, 1.0),
            b if b < -1.9 => ((0.7 * dir, -0.9), 1.0, 1.0),
            b if b < -1.45 => ((0.0, 0.0), 0.8, 1.0),
            b if b < 0.0 => ((-1.0 * dir, -0.5), 1.0, 1.2),
            b if b < 0.9 => ((0.0, 0.0), 1.0, 1.3),
            b if b < 1.25 => ((0.0, -1.0), 1.0, 1.0),
            b if b < 1.6 => ((0.0, 1.0), 1.0, 1.0),
            b if b < 2.7 => ((0.0, 0.3), 0.62, 1.0),
            b if b < 3.02 => ((-1.0 * dir, -0.2), 1.0, 1.0),
            b => ((0.0, 0.0), 1.0 - s.on(4.1, 4.2) * f64::from(b > 4.0), 1.25),
        };
        whirl(
            fx,
            s,
            h.c,
            (1.0 - s.on(0.5, 0.95)) * f64::from(s.b >= 0.0 && h.here(s.b)),
        );
        // (as it spins, one sees them go by)
        let (front, by) = spun(s);
        if open > 0.0 && front > 0.25 {
            let at = (pose.off.0 + dir * 0.62 * by, pose.off.1);
            h.eyes(fx, s, (at, roll, 1.0 - 0.2 * by.abs()), look, open, wide);
        }
    }
    if !gone {
        for o in others(s).iter().filter(|o| !o.popped && !o.domed) {
            // they feel the wind of it
            let u = s.on(o.b, o.b + 0.9);
            let roll = 360.0 * dir * eo(u);
            fx.pose(o.ball, Pose { roll, ..Pose::REST });
        }
    }
    hits(fx, s, YANK, WIND);
}
/// How it spins on the spot after the cloth has gone, slower and slower, until it is at rest on the one after: how far its face is
/// turned to us (1 all the way, -1 its back), and how far to the side it is.
fn spun(s: &Strike) -> (f64, f64) {
    let a = 5.0 * TAU * (1.0 - (1.0 - s.on(0.0, 1.0)) * (1.0 - s.on(0.0, 1.0)));
    (cos(a), sin(a))
}

/// The air that goes round with it, `k` how much of it.
fn whirl(fx: &mut Fx, s: &Strike, c: P, k: f64) {
    if k <= 0.0 {
        return;
    }
    for (i, y) in [-0.55, 0.1, 0.75].into_iter().enumerate() {
        let a = 26.0 * s.now + 2.1 * i as f64;
        let line = (0..=9).map(|j| a + 0.24 * f64::from(j)).map(|a| {
            let thin = 0.10 * bump(0.5 + 0.5 * cos(a + 0.4 - 26.0 * s.now)) + 0.03;
            ((c.0 + 1.45 * cos(a), c.1 + y + 0.3 * sin(a)), thin)
        });
        fx.band(MID + 0.5, line.collect::<Vec<_>>(), WHITE, 0.0, true, 0.9 * k);
    }
}

/// The enemy: it spins on the spot like a coin, and has not moved one bit. Then a tap: slowly, slowly, over it goes like a vase.
/// Its pose, and how far it is rolled (radians).
fn like_a_coin(s: &Strike, dir: f64) -> (Pose, f64) {
    let (front, _) = spun(s);
    let fast = 1.0 - s.on(0.55, 1.0);
    let spins = f64::from(s.b > 0.0) * fast;
    // (it holds its breath as he pulls; it draws itself up, so proud)
    let proud = eio(s.on(1.55, 1.75)) * (1.0 - eio(s.on(2.5, 2.7)));
    let holds = eio(s.on(-1.0, -0.8)) * (1.0 - s.on(-0.05, 0.0));
    let over = ei(s.on(3.05, 3.42));
    let clonk = bump(s.on(3.42, 3.62));
    let back = eio(s.on(4.0, 4.4));
    let sways = bump(s.on(3.0, 3.2));
    let deg = -7.0 * sways + (92.0 * over - 8.0 * clonk) * (1.0 - back);
    let lies = over * (1.0 - back);
    let pose = Pose {
        off: (dir * 0.4 * lies, 0.3 * lies),
        squash: if spins > 0.0 {
            -0.42 * spins * (1.0 - front.abs())
        } else {
            0.09 * proud - 0.1 * holds * (0.7 + 0.3 * sin(s.t * 60.0))
        },
        way: if spins > 0.0 { 0.0 } else { 0.5 * PI },
        size: 1.0 + 0.06 * proud,
        roll: dir * deg,
        ..Pose::REST
    };
    (pose, dir * deg * PI / 180.0)
}

// ---- AFTER YOU

/// Where the gentleman's tip stands before the enemy, from its middle toward him and down; and how near he is as his handle
/// meets its brow.
const FACES: P = (4.0, 2.05);
const BUMPS: f64 = 2.65;
/// How far a step goes up and how far down from the way that both of them want to go (the picture has more room below).
const STEP: P = (0.95, 1.3);
/// How long a step takes, beats.
const STRIDE: f64 = 0.25;
/// How long the whole courtesy lasts before each of them has had enough: a turn and a turn, beats.
const COURTESY: f64 = 12.0;

/// How far down the page both have stepped at the beat `b`, and how far they are in the hop there: `steps` each land on their
/// beat, the first at `first`, each `each` after the one before, up, down, up: a quarter of a beat, and they stand.
fn sidesteps(b: f64, first: f64, each: f64, steps: usize) -> (f64, f64) {
    let (mut at, mut hop) = (0.0, 0.0);
    for i in 0..steps {
        let lands = first + each * i as f64;
        let u = seg(b, lands - STRIDE, lands);
        at = lerp(at, if i % 2 == 0 { -STEP.0 } else { STEP.1 }, eio(u));
        hop += bump(u);
    }
    (at, hop)
}

/// The two of them at one moment, he on the enemy's left: how far each is from where it belongs, and what it does.
#[derive(Clone, Copy)]
struct Two {
    /// His tip from the enemy's middle; his lean; his hat; his eyes.
    his: P,
    lean: f64,
    hat: (f64, f64),
    his_look: P,
    his_open: f64,
    /// How far the enemy is off its mat, off the page and rolled (degrees, forward to him); its eyes.
    its: P,
    lift: f64,
    nods: f64,
    look: P,
    open: f64,
    wide: f64,
}

/// Both want past each other: up; down; up, faster; and both straight on.
fn dance(b: f64) -> Two {
    let (side, hop) = sidesteps(b, -3.0, 1.0, 3);
    let y = side * (1.0 - eio(seg(b, -0.42, -0.08)));
    let goes = ei(seg(b, -0.32, 0.0));
    let nearer = 0.35 * eio(seg(b, -2.0 - STRIDE, -2.0)) + 0.3 * eio(seg(b, -1.0 - STRIDE, -1.0));
    let draws_back = 0.25 * bump(seg(b, -0.6, -0.1));
    // both look where they step; and there is the other again, straight ahead
    let steps = [(-3.0, 1.0), (-2.0, -1.0), (-1.0, 1.0)];
    let aside = (steps.iter())
        .find(|(lands, _)| (lands - STRIDE - 0.1..lands - 0.02).contains(&b))
        .map_or(0.0, |(_, way)| *way);
    let ahead = if aside == 0.0 { 1.0 } else { 0.35 };
    let blink = |at: f64| 1.0 - bump(seg(b, at, at + 0.22));
    Two {
        his: (-lerp(FACES.0 - nearer + draws_back, BUMPS, goes), FACES.1 + y),
        lean: 0.07 * hop - 0.12 * draws_back + 0.3 * goes,
        hat: (0.28 * hop, 0.0),
        his_look: (ahead, aside),
        his_open: blink(-2.62),
        its: (draws_back - 0.15 * goes, y),
        lift: 0.7 * hop,
        nods: 8.0 * goes - 5.0 * y * (1.0 - goes),
        look: (-ahead, aside),
        open: blink(-1.62),
        wide: 1.0 + 0.2 * seg(b, -0.7, -0.5),
    }
}

/// After you. No, after you. Both go: bump. Both step back, both bow: tock. And from the beginning; `b` from the first bump.
fn courtesy(b: f64) -> Two {
    let round = (b / 4.0).floor();
    let q = b - 4.0 * round;
    // (later on the page has other things to look at: they do it more quietly)
    let wide_ = if round > 0.0 { 0.5 } else { 1.0 };
    let held = |from: f64, to: f64, back: f64| eio(seg(q, from, to)) * (1.0 - eio(seg(q, back, back + 0.3)));
    // the bumps, and how both fly back from the first
    let knocked = eo(seg(q, 0.0, 0.35));
    let second = ei(seg(q, 1.72, 2.0));
    let steps_back = eio(seg(q, 2.25, 2.5));
    let next = ei(seg(q, 3.7, 4.0));
    let bows = held(2.75, 3.0, 3.2);
    let his_side = held(1.0 - STRIDE, 1.0, 1.62);
    let its_side = held(1.5 - STRIDE, 1.5, 1.64);
    let x = lerp(-BUMPS, -FACES.0, knocked);
    let x = lerp(x, -BUMPS - 0.05, second);
    let x = lerp(x, -FACES.0, steps_back) + 0.42 * bows;
    let hello = held(0.75, 1.0, 1.5);
    let bang = 0.8 * bump(seg(q, 0.0, 0.6)) + 0.4 * bump(seg(q, 2.0, 2.4));
    let blinks = 1.0 - bump(seg(q, 2.0, 2.25));
    let (look, its_open) = match q {
        q if q < 0.6 => ((0.0, 0.0), 1.0),
        q if q < 1.2 => ((-0.9, -0.7), 1.0),
        q if q < 1.7 => ((-0.9, -0.9), 0.75),
        q if q < 2.7 => ((-1.0, 0.1), blinks),
        q if q < 3.0 => ((-1.0, 0.0), 0.0),
        q if q < 3.4 => ((-1.0, 0.0), 1.0),
        q if q < 3.75 => ((0.0, 0.0), 0.62),
        _ => ((-1.0, 0.0), 1.0),
    };
    let (his_look, his_open) = match q {
        q if q < 0.6 => ((0.0, 0.0), 1.0),
        q if q < 1.7 => ((0.9, 0.8), 1.0),
        q if q < 2.7 => ((1.0, 0.0), blinks),
        q if q < 3.0 => ((1.0, 0.0), 0.0),
        q if q < 3.4 => ((1.0, 0.0), 1.0),
        q if q < 3.75 => ((0.0, 0.0), 0.62),
        _ => ((1.0, 0.0), 1.0),
    };
    Two {
        his: (x, FACES.1 + STEP.1 * wide_ * his_side),
        lean: 0.3 * (1.0 - knocked) - 0.3 * bump(seg(q, 0.0, 0.7)) - 0.16 * hello
            + 0.3 * second * (1.0 - steps_back)
            + 0.62 * bows
            + 0.3 * next,
        hat: (bang + 1.25 * hello + 0.95 * bows, 0.35 * hello + 0.2 * bows),
        his_look,
        his_open,
        its: (
            0.5 * bump(seg(q, 0.0, 0.7)) * wide_ - 0.3 * second * (1.0 - steps_back)
                + 0.45 * wide_ * steps_back * (1.0 - eio(seg(q, 3.6, 4.0)))
                - 0.5 * wide_ * bows
                - 0.15 * next,
            -STEP.0 * wide_ * its_side,
        ),
        lift: 0.4 * bump(seg(q, 1.5 - STRIDE, 1.5)) + 0.4 * bump(seg(q, 2.25, 2.5)),
        nods: 16.0 * bump(seg(q, 1.05, 1.4)) + 8.0 * second * (1.0 - steps_back) + 34.0 * bows + 8.0 * next,
        look,
        open: its_open,
        wide: if q < 0.6 { 1.25 } else { 1.0 },
    }
}

impl Two {
    /// How he stands before the ball whose middle is at `c`, seen from the side `dir`.
    fn gent(&self, c: P, dir: f64) -> Gent {
        let mut g = Gent::at(up((c.0 + dir * self.his.0, c.1 + self.his.1), MID + 0.8), dir);
        (g.lean, g.hat, g.edge) = (self.lean, Some(self.hat), true);
        (g.look, g.open) = (self.his_look, self.his_open);
        g
    }

    /// How the ball stands; and how far it is rolled (radians).
    fn pose(&self, dir: f64) -> (Pose, f64) {
        let roll = -dir * self.nods;
        let pose = Pose {
            off: (dir * self.its.0, self.its.1),
            lift: self.lift,
            roll,
            ..Pose::REST
        };
        (pose, roll * PI / 180.0)
    }

    fn looks(&self, dir: f64) -> P {
        (dir * self.look.0, self.look.1)
    }
}

/// The gentleman wants past, and so does the enemy: both step up, both step down, both step up. Bump.
fn after_you(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    busy(fx, s);
    let dir = s.dir();
    let c = spot(s);
    let him = first(s);
    let kept = s.given.iter().any(|g| g.what == Wear::Frozen);
    if s.age >= 0.0 && kept {
        // (from the bump on it is what the enemy wears: it goes on all through its lost turn)
        return;
    }
    if s.b < 0.0 {
        let two = dance(s.b);
        let mut g = two.gent(c, dir);
        // he comes hopping from the ball that sends him
        let hurry = s.on(-4.0, -3.45);
        let hops = bump(3.0 * hurry - (3.0 * hurry).floor()) * f64::from(hurry < 1.0);
        let from = (s.me.0 + 1.8 * dir, s.me.1 + 1.2);
        let at = along(from, (g.at.0, g.at.1), eio(hurry));
        (g.at.0, g.at.1) = (at.0, at.1 - 0.5 * hops);
        g.lean += 0.22 * (1.0 - eio(hurry));
        g.k = pop(s.on(-4.0, -3.8));
        g.draw(fx);
        for h in him.iter().filter(|h| !h.domed) {
            let (pose, roll) = two.pose(dir);
            fx.pose(h.ball, pose);
            if s.b > -3.75 {
                h.eyes(fx, s, (pose.off, roll, 1.0), two.looks(dir), two.open, two.wide);
            }
        }
        return;
    }
    if let Some(h) = him.filter(|h| !h.domed) {
        h.eyes(fx, s, ((0.0, 0.0), 0.0, 1.0), (0.0, 0.0), 1.0, 1.25);
    }
    // nobody there any more: he steps up, and down, all the same; lifts his hat to nobody, and goes on his way
    let (side, hop) = sidesteps(s.b, 0.75, 0.5, 2);
    let on = eio(s.on(2.5, 3.8));
    let x = lerp(lerp(-BUMPS, -FACES.0 + 0.4, eo(s.on(0.0, 0.4))), 6.5, on);
    let hops = bump(4.0 * on - (4.0 * on).floor()) * f64::from(on < 1.0);
    let y = side * (1.0 - eio(s.on(2.3, 2.6)));
    let mut g = Gent::at(
        up((c.0 + dir * x, c.1 + FACES.1 + y - 0.3 * hop - 0.4 * hops), MID + 0.8),
        dir,
    );
    let lifts = eio(s.on(1.5, 1.75)) * (1.0 - eio(s.on(2.2, 2.45)));
    g.edge = true;
    g.lean = 0.3 * (1.0 - eo(s.on(0.0, 0.4))) + 0.07 * hop + 0.1 * hops + 0.16 * lifts;
    g.hat = Some((1.1 * lifts + 0.8 * bump(s.on(0.0, 0.45)) + 0.25 * hop, 0.35 * lifts));
    g.open = 1.0 - bump(s.on(1.3, 1.5));
    g.k = 1.0 - s.on(3.7, 4.0);
    g.draw(fx);
}

/// What an attack left on a ball.
fn worn(fx: &mut Fx, w: &Worn) {
    if w.what == Wear::Frozen {
        jam(fx, w);
    }
}

/// After you; no, after you: the way between them is free all the time. Until both have had enough.
fn jam(fx: &mut Fx, w: &Worn) {
    let dir = if w.side == 0 { 1.0 } else { -1.0 };
    let ends = w.ended.map(|t| t / w.beat);
    let popped = ends.is_some_and(|e| w.b - e < COURTESY - 0.1);
    // (while another attack of his plays he is there, not here)
    let away = (w.balls.iter())
        .map(|p| dist(*p, w.at))
        .fold(f64::INFINITY, f64::min)
        .min(HAIR)
        / HAIR;
    let here = 1.0 - away * f64::from(w.b > 3.95);
    let mut two = courtesy(w.b.max(0.0));
    let mut leaves = 0.0;
    let q = |x: f64, y: f64| (w.at.0 + dir * x, w.at.1 + y);
    if let Some(e) = ends {
        // both have had enough. Both go
        let goes = ei(seg(e, 0.0, 0.3));
        let back = eo(seg(e, 0.3, 0.7));
        leaves = eio(seg(e, 1.0, 2.1));
        let hops = bump(4.0 * leaves - (4.0 * leaves).floor()) * f64::from(leaves < 1.0);
        two = Two {
            his: (
                lerp(lerp(-FACES.0, -BUMPS, goes), -FACES.0 - 0.6, back) - 9.0 * leaves,
                FACES.1 - 0.4 * hops,
            ),
            lean: 0.3 * goes * (1.0 - back) - 0.3 * bump(seg(e, 0.3, 1.0)),
            hat: (1.3 * bump(seg(e, 0.3, 0.95)), 0.0),
            his_look: if leaves > 0.0 { (-1.0, 0.0) } else { (1.0, 0.0) },
            his_open: 1.0,
            its: (0.0, 0.0),
            lift: 0.5 * bump(seg(e, 0.3, 0.6)),
            nods: 24.0 * ring((e - 0.3) * w.beat, 3.0, 0.5),
            look: if e < 0.3 { (-1.0, 0.0) } else { (0.0, 0.0) },
            open: seg(1.6 - e, 0.0, 0.2),
            wide: if e < 0.3 { 1.0 } else { 1.2 },
        };
        fx.star(up(q(-1.0, -0.5), LOW), 1.3, w.col, (e - 0.3) * w.beat, w.seed);
        fx.dust(w.at, 2.0, through(e - 0.3, 0.9), w.seed + 1);
    } else if w.b < 4.0 {
        // tock
        fx.star(
            up(q(-1.3, -0.6), MID + 1.2),
            0.7,
            WHITE,
            (w.b - 3.0) * w.beat,
            w.seed + 2,
        );
    }
    let mut g = two.gent(w.at, dir);
    g.k = here * (1.0 - seg(leaves, 0.75, 1.0));
    if !(popped && ends.is_some_and(|e| e > 2.0)) {
        g.draw(fx);
    }
    if popped || here < 0.05 {
        return;
    }
    let mut now = two;
    (now.its, now.lift, now.nods) = ((here * two.its.0, here * two.its.1), here * two.lift, here * two.nods);
    let (pose, roll) = now.pose(dir);
    if ends.is_none_or(|e| e < 1.8) {
        fx.pose(w.ball, pose);
    }
    if (two.open > 0.05 || ends.is_none()) && here > 0.6 {
        let eyes = Eyes {
            look: two.looks(dir),
            open: two.open,
            wide: two.wide,
            lid: mix(w.glass, INK, 0.4),
        };
        eyes.draw(fx, up((w.at.0 + pose.off.0, w.at.1 + pose.off.1), MID + 0.3), 1.0, roll);
    }
}

/// What it leaves: the dents of his tip, up and down, up and down.
fn treads(fx: &mut Fx, s: &Strike) {
    let c = spot(s);
    let a = eo(s.on(0.0, 0.3));
    for (x, y) in [(0.0, 0.0), (0.1, -STEP.0), (0.4, STEP.1), (0.7, -STEP.0), (1.35, 0.05)] {
        let p = (c.0 + s.dir() * (x - FACES.0), c.1 + FACES.1 + y);
        let dent: Vec<P> = (0..12).map(|i| polar(p, f64::from(i) * TAU / 12.0, 0.26)).collect();
        fx.press(&dent, 0.8 * a);
        fx.paper().disc(p, 0.12, hex(0x4a3428), 0.7 * a);
    }
}

// ---- RUSH HOUR

/// The cloth of everybody's umbrella in the city, and of the one that is late; the leather of a briefcase.
const CITY: [Col; 2] = [hex(0x20285c), hex(0x141a44)];
const YELLOW: [Col; 2] = [hex(0xffd21e), hex(0xffe88a)];
const LEATHER: Col = hex(0x9a4e22);
/// How fast they all hurry, balls a beat, how close one is behind the other, and how big their umbrellas are.
const HURRY: f64 = 5.8;
const GAP: f64 = 2.9;
const CLOTHS: f64 = 1.28;
/// How far from a ball's middle to its side the row of the one that catches it runs, and that of the one it is bumped on to; and
/// how many beats each of the two throws lasts.
const ROWS: P = (0.9, -2.15);
const THROW: f64 = 0.42;

/// Whom the crowd catches, and when: a place a beat, somebody there or not.
#[derive(Clone, Copy)]
struct Catch {
    c: P,
    b: f64,
    him: Option<Him>,
    /// The side its row is on: 1 below it, -1 above.
    side: f64,
    /// Whether it is the last of the three.
    last: bool,
}

fn catches(s: &Strike) -> Vec<Catch> {
    (0..3)
        .map(|i| {
            let own = s.blows.iter().find(|b| b.kind == HitKind::Own && b.slot == 2 * i);
            let c = own
                .map(|b| b.at)
                .or_else(|| s.shots.get(i).map(|shot| shot.at(1.0).0))
                .unwrap_or(s.to);
            Catch {
                c,
                b: i as f64,
                him: own.map(|b| Him::of(s, b)),
                side: if c.1 + 3.4 > s.page.1 { -1.0 } else { 1.0 },
                last: i == 2,
            }
        })
        .collect()
}

/// The way they take past everybody who stands about, and politely round every mat that has been left bare: nobody walks over that.
/// The one that is on its way to catch the ball at `but` does not see it.
fn past(s: &Strike, p: P, but: Option<P>) -> P {
    let mut y = p.1;
    for (at, bare) in (s.foes.iter().map(|f| (f.at, 0.0)))
        .chain(s.mates.iter().map(|m| (m.at, 0.0)))
        .chain((s.blows.iter()).filter(|b| b.popped).map(|b| {
            let t = 0.5 * b.slot as f64;
            (b.at, eio(s.on(t + 0.05, t + 0.5)))
        }))
    {
        if bare <= 0.0 && but.is_some_and(|c| dist(c, at) < 0.5) {
            continue;
        }
        let room = 2.4 + 0.6 * bare;
        let near = eio(1.0 - seg((p.0 - at.0).abs(), 0.9 + 0.5 * bare, 3.4));
        let dy = y - at.1;
        if dy.abs() < room {
            y = lerp(y, at.1 + room * if dy < 0.0 { -1.0 } else { 1.0 }, near);
        }
    }
    (p.0, y)
}

/// Somebody hurrying to `way` under an umbrella, from straight above: of him one sees nothing else.
#[derive(Clone, Copy)]
struct Walker {
    at: P,
    way: f64,
    r: f64,
    cols: [Col; 2],
    /// How many steps he has taken; how far his umbrella tips forward.
    step: f64,
    tilt: f64,
}

impl Walker {
    fn draw(&self, fx: &mut Fx, s: &Strike) {
        let Walker { at, way, r, .. } = *self;
        // (he comes in over the page's edge, and goes out over it)
        let k = seg(at.0, -0.6, 0.8).min(seg(s.page.0 - at.0, -0.6, 0.8));
        if k <= 0.02 || !fx.seen(at, r + 1.4) {
            return;
        }
        let swing = sin(PI * self.step);
        // (its shadow on the wet street)
        let under = (at.0 + 0.3 * r * cos(way), at.1 + 0.3 * r);
        for (k, a) in [(1.05 * k, 0.16), (0.85 * k, 0.2)] {
            fx.paper().disc(under, r * k, INK, a);
        }
        let bobs = (at.0, at.1 + 0.07 * cos(PI * self.step));
        let mut u = Canopy::own(up(bobs, 0.95), r * k);
        u.turn = way + TAU / 16.0 + 0.1 * swing;
        u.cols = self.cols;
        u.seam = (self.cols == CITY).then_some(CREAM);
        u.tilt = (way, 0.2 + self.tilt);
        u.draw(fx);
    }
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

/// How big the late one's umbrella is.
const LATE: f64 = 1.45;

/// Where the late one runs into the last of them that the crowd caught, from that one's middle (toward where it hurries, and
/// down): under it, over it or behind it, where nobody else stands, and rather toward the middle of them all.
fn runs_into(s: &Strike, last: &Catch) -> P {
    let n = s.foes.len().max(1) as f64;
    let sum = (s.foes.iter()).fold((0.0, 0.0), |m, f| (m.0 + f.at.0 / n, m.1 + f.at.1 / n));
    let good = |p: P| -> f64 {
        let at = (last.c.0 + s.dir() * p.0, last.c.1 + p.1);
        let edge = (at.1 - 2.4).min(s.page.1 - 2.2 - at.1);
        let room = (s.foes.iter().filter(|f| dist(f.at, last.c) > 0.5))
            .map(|f| dist(f.at, at) - LATE - 1.5)
            .fold(edge, f64::min);
        2.0 * room.min(0.0) - 0.25 * dist(sum, at)
    };
    let mut best = (-1.1, 2.05);
    for next in [(-1.1, -2.05), (-2.25, 0.75)] {
        if good(next) > good(best) + 0.01 {
            best = next;
        }
    }
    best
}

/// The late one, from the last of them that the crowd caught, which it runs into at `hits`: there it comes running, and into that
/// one, on an empty street; stands there; and round it, and off after the others.
fn late(b: f64, hits: P) -> P {
    let out = if hits.1 < 0.0 { -1.0 } else { 1.0 };
    let far = dist((0.0, 0.0), hits);
    let back = 0.45 * eo(seg(b, 3.0, 3.2)) / far;
    let on = lerp(-12.0, hits.0, seg(b, 2.3, 3.0));
    let row = hits.1 + 0.7 * out * (1.0 - eio(seg(b, 2.7, 3.0)));
    let off = ei(seg(b, 3.45, 4.3));
    (
        on + back * hits.0 + 16.0 * off,
        row + back * hits.1 + (2.75 - hits.1.abs()).max(0.0) * out * eio(seg(b, 3.4, 3.75)),
    )
}

/// The city in the rain, from straight above. Everybody hurries one way under a dark umbrella, and the enemy has none. Then the
/// street is empty; and here comes one more.
fn rush_hour(fx: &mut Fx, s: &Strike) {
    fx.no_ring();
    fx.no_launch();
    busy(fx, s);
    let dir = s.dir();
    let way = if dir > 0.0 { 0.0 } else { PI };
    let all = catches(s);
    rain(fx, s, 1.0 - s.on(3.0, 3.8), 0.12 * dir, |_| true);
    // (when it is over they are gone in no time)
    let off_ = 13.0 * ei(s.on(2.0, 2.75));
    for (i, k) in all.iter().enumerate() {
        let q = s.b - k.b;
        // the one that catches it, and in the other row the one it is bumped on to; and those before them
        for j in 0..if i == 0 { 5 } else { 2 } {
            let n = f64::from(j);
            for (row, x) in [-1.95 + HURRY * q, 1.9 + HURRY * (q - THROW)].into_iter().enumerate() {
                if k.last && row == 1 {
                    continue;
                }
                let y = if row == 0 { ROWS.0 } else { ROWS.1 };
                let p = (k.c.0 + dir * (x + GAP * n + off_), k.c.1 + k.side * y);
                let but = (j == 0 && k.him.is_some()).then_some(k.c);
                let bumped = s.since(k.b + THROW * row as f64);
                Walker {
                    at: past(s, p, but),
                    way,
                    r: CLOTHS,
                    cols: CITY,
                    step: 2.0 * s.b + 0.5 * n + 0.6 * row as f64,
                    tilt: 0.5 * fade(bumped, 0.25) * f64::from(j == 0),
                }
                .draw(fx, s);
            }
        }
    }
    let last = all[all.len() - 1];
    if s.b > 2.25 && s.b < 4.45 {
        let hits = runs_into(s, &last);
        let y = late(s.b, hits);
        let gone = last.him.is_none_or(|h| !h.here(3.0));
        let there = (last.c.0 + dir * y.0, last.c.1 + y.1);
        let there = if gone { past(s, there, None) } else { there };
        let stands = s.on(3.0, 3.05) * (1.0 - s.on(3.45, 3.5));
        let sorry = bump(s.on(3.05, 3.45));
        Walker {
            at: there,
            way,
            r: LATE,
            cols: YELLOW,
            step: 4.0 * s.b.min(3.0) + 4.0 * (s.b - 3.45).max(0.0),
            tilt: 0.45 * sorry + 0.1 * (1.0 - stands),
        }
        .draw(fx, s);
        // its case, beside it, where it covers nobody
        let beside = match hits.1 {
            y if y < 0.0 => -0.3,
            y if y < 1.0 => 1.1,
            _ => 0.6,
        };
        let jolts = bump(s.on(3.0, 3.25));
        let swings = 0.16 * sin(2.0 * TAU * s.b) * (1.0 - stands);
        briefcase(
            fx,
            up((there.0 + 1.4 * dir, there.1 + beside - 0.5 * jolts), MID + 0.2 + jolts),
            1.0,
            swings + 0.3 * jolts,
        );
    }
    caught(fx, s, &all);
}

/// The enemy, thrown from the first cloth on to the next and back on its mat, once for each time it is caught; and once more it is
/// run into, on an empty street.
fn caught(fx: &mut Fx, s: &Strike, all: &[Catch]) {
    let dir = s.dir();
    for (i, k) in all.iter().enumerate() {
        let Some(h) = k.him.filter(|h| !h.domed) else {
            continue;
        };
        // (one that is caught more than once is drawn once: from the catch before to the next)
        let same = |o: &Catch| o.him.is_some_and(|o| o.ball == h.ball);
        let from = if all[..i].iter().any(same) { k.b } else { -9.0 };
        let to = all[i + 1..].iter().find(|o| same(o)).map_or(9.0, |o| o.b);
        if s.b < from || s.b >= to {
            continue;
        }
        let q = s.b - k.b;
        let (mut off_, mut turn) = ((0.0, 0.0), 0.0);
        if q >= 0.0 {
            let (lift, squash);
            if k.last {
                // up, right over, and down again
                let u = seg(q, 0.05, 0.5);
                let run = s.since(3.0);
                off_ = (
                    dir * (0.7 * bump(u) + 0.5 * ring(run, 2.0, 0.6)),
                    -0.8 * k.side * bump(u),
                );
                turn = 360.0 * dir * u * f64::from(u < 1.0) + 26.0 * dir * ring(run, 2.0, 0.6);
                lift = 3.0 * bump(u);
                squash = -0.24 * fade(s.since(2.5), 0.2) - 0.16 * fade(run, 0.2);
                fx.dust(h.c, 1.5, through(s.since(2.5), 0.4), s.seed + 3);
            } else {
                let over = (1.9 * dir, ROWS.1 * k.side);
                let (on, home) = (eo(seg(q, 0.05, THROW)), eo(seg(q, THROW, 2.0 * THROW)));
                let lands = [fade(s.since(k.b + THROW), 0.14), fade(s.since(k.b + 2.0 * THROW), 0.2)];
                off_ = along(along(off_, over, on), off_, home);
                lift = 2.6 * bump(seg(q, 0.05, THROW)) + 2.6 * bump(seg(q, THROW, 2.0 * THROW));
                squash = -0.24 * lands[0].max(lands[1]);
                turn = 360.0 * dir * (seg(q, 0.05, THROW) - seg(q, THROW, 2.0 * THROW));
            }
            if !h.popped {
                fx.pose(
                    h.ball,
                    Pose {
                        off: off_,
                        lift,
                        squash,
                        way: 0.5 * PI,
                        roll: turn,
                        ..Pose::REST
                    },
                );
            }
        }
        let (look, open, wide) = match s.b {
            b if b < -3.4 => continue,
            b if b < -2.0 => ((-dir, 0.0), 1.0, 1.0),
            // it looks after one, and after one more
            b if q < -0.4 => {
                let turns = 0.5 * b - (0.5 * b).floor();
                ((if turns < 0.5 { dir } else { -dir }, -0.3 * k.side), 1.0, 1.0)
            }
            _ if q < 0.0 => ((-dir, -0.6 * k.side), 1.0, 1.2),
            _ if q < 0.9 && !k.last => ((0.0, 0.0), 1.0, 1.3),
            _ if q < 0.5 => ((0.0, 0.0), 1.0, 1.3),
            // the others: it is over for them
            b if !k.last => ((dir, 0.0), 0.62 * (1.0 - seg(b, 3.9, 4.1)), 1.0),
            b if b < 2.72 => ((dir, 0.0), 0.62, 1.0),
            b if b < 3.0 => ((-dir, -0.4 * k.side), 1.0, 1.2),
            b if b < 3.1 => ((0.0, 0.0), 0.0, 1.0),
            b if b < 3.45 => ((-dir, -0.4 * k.side), 1.0, 1.2),
            b => ((0.0, 0.0), 0.6 * (1.0 - seg(b, 4.1, 4.3)), 1.0),
        };
        if open > 0.0 || s.b < 3.8 {
            h.eyes(fx, s, (off_, turn * PI / 180.0, 1.0), look, open, wide);
        }
    }
}

/// What it leaves: what has dripped from the ribs of their umbrellas, eight drops round a dry place each, past each ball in two
/// rows, and politely round one that has been left bare.
fn dripped(fx: &mut Fx, s: &Strike) {
    const WETTER: Col = hex(0x6f7ea6);
    let dir = s.dir();
    for (i, k) in catches(s).iter().enumerate() {
        let a = 0.5 * eo(s.on(k.b, k.b + 0.6));
        if a <= 0.0 {
            continue;
        }
        for (row, y) in [ROWS.0 + 1.2, ROWS.1 - 0.2].into_iter().enumerate() {
            for n in 0..3u32 {
                let x = 3.9 * (f64::from(n) - 1.0) + 1.7 * row as f64;
                let p = past(s, (k.c.0 + dir * x, k.c.1 + k.side * y), None);
                if p.0 < 1.6 || p.0 > s.page.0 - 1.6 || !fx.seen(p, 1.6) {
                    continue;
                }
                let seed = s.seed + 100 * i as u64 + 10 * row as u64 + u64::from(n);
                for (j, d) in octagon(p, 1.2).into_iter().enumerate() {
                    let r = 0.13 + 0.07 * rnd(seed, j as u64);
                    fx.stain().disc(d, r, WETTER, a);
                }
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
    pen.oval(
        head,
        0.68 * K,
        0.46 * K * (1.0 - 0.3 * sag),
        -0.35 * (1.0 - 0.6 * m),
        INK,
        a,
    );
    // each run with a fat drop at its end: a long one, and a short one on one side of that or the other
    let side = if rnd(seed, 9) < 0.5 { 1.0 } else { -1.0 };
    let long = [(-0.12 * side, 4.6, 0.0), (0.5 * side, 1.5, 0.2)];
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
    pen.poly(&edge, WETS, 0.2 * a);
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
            // it runs down past its face on both sides, in fat drips, one longer than the other
            for (x, late, r) in [(-1.3, 0.08, 0.32), (1.3, 0.0, 0.36), (1.95, 0.2, 0.24)] {
                let end = lerp(1.0, FOOT + 0.1, ei(seg(m, late, late + 0.6)));
                let from = lerp(1.35, FOOT + 0.1, ei(seg(m, 0.3 + late, 0.78 + late)));
                if from > end + 0.02 {
                    t.taper(&[(x, from), (1.04 * x, end)], 0.24 * r, 0.62 * r, col).flat();
                    t.dot((1.04 * x, end + 0.1), r, col).flat();
                    t.dot((1.04 * x - 0.4 * r, end + 0.2), 0.26 * r, WHITE).flat();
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
    busy(fx, s);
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
        // (and none before the face of one whose colour runs out)
        let face = |f: P| (p.0 - f.0).abs() < 1.7 && p.1 > f.1 - 2.0 && p.1 < f.1 + 7.5;
        holes.iter().all(|(c, r)| dist(*c, p) > *r) && (s.b < 0.0 || !s.foes.iter().any(|f| face(f.at)))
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
            look: (0.8, -0.3),
            wakes: 1.0,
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
            puddle(fx, up((b.at.0, b.at.1 + 1.9), FLAT), 1.5 * runs, INK, None);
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
    fx.crown(
        up(foot, LOW),
        2.2,
        through(s.since(t + 0.25), 0.7 * s.beat),
        hex(0x2a2440),
        seed,
    );
    let Some(h) = him.filter(|_| !domed) else {
        return;
    };
    if popped && s.b > t + 0.05 {
        left_over(fx, s, &h, seed);
        return;
    }
    // its own colour runs out of it, from the top to the bottom, into a puddle at its feet
    let from = (t + 0.6).max(1.0);
    let runs = eio(s.on(from, (from + 0.5).max(2.0)));
    let back = eio(s.on(4.0, 4.4));
    let shivers = 0.05 * s.on(2.0, 2.1) * (1.0 - s.on(2.35, 2.5));
    let shakes = shivers * sin(s.t * 62.0);
    let left = h.here(s.b);
    let to = lies_at(s, c);
    let dries = s.on(1.8, 2.0);
    if runs > 0.0 {
        let out = lerp(0.65, 1.0, eo(runs)) * eo(s.on(from + 0.04, from + 0.2)) * (1.0 - back);
        let mouth = along(c, to, 0.5 / dist(c, to));
        let stream = [mouth, along(mouth, to, eo(s.on(from, from + 0.12)))];
        let broad = 0.85 * (1.0 - dries);
        puddle(
            fx,
            up(to, FLAT),
            LIES * out,
            h.glass,
            (broad > 0.05 && left).then_some((stream, broad)),
        );
        // and that has eyes too: they look back up at it (or at where it was, if a later note has taken it)
        let opens = s.on(2.85, 3.0) * (1.0 - s.on(3.95, 4.1));
        if opens > 0.0 {
            let far = dist(c, to);
            let eyes = Eyes {
                look: ((c.0 - to.0) / far, (to.1 - c.1) / far),
                open: opens * (1.0 - bump(s.on(3.15, 3.4))),
                wide: 1.0,
                lid: h.lid(),
            };
            eyes.draw(fx, up(to, FLAT + 0.05), 1.2 * out, 0.0);
        }
    }
    if runs > 0.0 && left && back < 1.0 {
        empties(fx, s, &h, (c.0 + shakes, c.1), runs, back);
    }
    if s.b > 2.0 && s.b < 2.5 && left {
        // it is cold like that
        for side in [-1.0, 1.0] {
            for y in [-0.35, 0.35] {
                let x = c.0 + side * (1.32 + 0.06 * sin(s.t * 40.0 + y));
                let line = [(x, c.1 + y - 0.2), (x + 0.14 * side, c.1 + y), (x, c.1 + y + 0.2)];
                fx.band(MID + 0.4, line.map(|p| (p, 0.055)).to_vec(), WHITE, 0.0, true, 0.9);
            }
        }
    }
    let cowers = eio(s.on(-2.4, -2.05)) * (1.0 - eo(s.on(t, t + 0.15)));
    fx.pose(
        h.ball,
        Pose {
            off: (shakes, 0.18 * cowers),
            squash: -0.12 * cowers - 0.14 * bump(s.on(t, t + 0.9)),
            way: 0.5 * PI,
            ..Pose::REST
        },
    );
    let down = (0.9 * (to.0 - c.0) / dist(c, to), -0.9 * (to.1 - c.1) / dist(c, to));
    let (look, open, wide) = match s.b {
        b if b < -3.6 => return,
        b if b < -2.75 => ((0.0, 1.0), 0.8, 1.0),
        b if b < -2.4 => ((dir, 0.1), 1.0, 1.0),
        b if b < -1.85 => ((0.0, 0.0), 0.0, 1.0),
        b if b < -1.45 => ((-1.0, 0.0), 1.0, 1.0),
        b if b < -1.05 => ((1.0, 0.0), 1.0, 1.0),
        b if b < t - 0.02 => ((0.0, 0.0), 0.62, 1.0),
        b if b < t + 0.45 => ((0.0, 0.0), 0.0, 1.0),
        // (oh?)
        b if b < from => ((0.0, 1.0), 1.0, 1.1),
        b if b < 2.0 => ((0.0, -1.0), 1.0, 1.1),
        b if b < 2.45 => ((0.0, 0.0), 1.0, 1.0),
        b if b < 2.95 => (down, 0.9, 1.0),
        b if b < 3.9 => (down, 1.0 - bump(seg(b, 3.55, 3.75)), 1.2),
        b => ((0.0, 0.0), 0.6 * (1.0 - seg(b, 4.0, 4.2)), 1.0),
    };
    let pale = Him {
        glass: mix(h.glass, WETS, runs * (1.0 - back)),
        ..h
    };
    pale.eyes(fx, s, ((shakes, 0.2 * cowers), 0.0, 1.0), look, open, wide);
}

/// The glass of the ball `h` at `c` as its colour runs out of it, `runs` from 0, full, to 1: clear above, its colour below, and its
/// instrument sinks with that to the bottom. `back` is how far it has all come back.
fn empties(fx: &mut Fx, s: &Strike, h: &Him, c: P, runs: f64, back: f64) {
    // the glass above the level `a`, or below it: the round between two angles
    let part = |a: f64, over: bool| -> Vec<P> {
        let half = (1.0 - a * a).max(0.0).sqrt();
        let from = angle((0.0, 0.0), (half, a));
        let (from, long) = if over {
            (from, PI - 2.0 * from)
        } else {
            (from, -PI - 2.0 * from)
        };
        (0..=28)
            .map(|i| polar((0.0, 0.0), from + long * f64::from(i) / 28.0, 0.96))
            .collect()
    };
    let level = lerp(0.62, -0.98, runs);
    let there = seg(runs, 0.0, 0.08) * (1.0 - back);
    let mut w = Tool::new(Place::facing(up(c, MID + 0.15), 0.0));
    w.slab(&part(level, true), CLEAR).flat().glass(0.95 * there);
    if level > -0.9 {
        w.slab(&part(level, false), h.glass).flat().glass(0.95 * there);
        // (the top of what is left of it, as one sees it in a glass)
        let half = (1.0 - level * level).max(0.0).sqrt();
        w.oval(
            (0.0, 0.96 * level),
            0.94 * half,
            0.13 * half.sqrt(),
            mix(h.glass, WHITE, 0.5),
        )
        .flat()
        .glass(there);
    }
    fx.tool(w);
    if there > 0.5 {
        let sinks = 0.5 * runs * (1.0 - back);
        fx.instrument(
            1 - s.side,
            up((c.0, c.1 + sinks), MID + 0.2),
            lerp(1.0, 0.86, runs),
            0.0,
        );
        // (pale, behind the glass; and the light on that)
        let mut w = Tool::new(Place::facing(up(c, MID + 0.22), 0.0));
        w.slab(&part(0.98, false), CLEAR)
            .flat()
            .glass(0.42 * runs * (1.0 - back));
        w.oval((-0.45, 0.68), 0.22, 0.1, WHITE).flat();
        fx.tool(w);
    }
}

/// How far the puddle of a ball's colour reaches to its sides; and how far down on its mat that of a burst one lies.
const LIES: f64 = 1.75;
const FLOWS: f64 = 0.5;
/// How high it lies: it throws hardly a shadow.
const FLAT: f64 = 0.1;

/// Of the ball `h` that burst only its colour is there, a puddle on its mat. Two eyes open in it; it looks round, and sinks away.
fn left_over(fx: &mut Fx, s: &Strike, h: &Him, seed: u64) {
    let at = (h.c.0, h.c.1 + FLOWS);
    let sinks = ei(s.on(2.6, 3.4));
    let k = pop(s.on(h.b + 0.15, h.b + 0.6)) * (1.0 - sinks);
    if k <= 0.02 {
        return;
    }
    puddle(fx, up(at, FLAT), 1.15 * LIES * k, h.glass, None);
    let wakes = (h.b + 0.85).max(0.85);
    let turns = (wakes + 0.65).max(1.5);
    let (look, open) = match s.b {
        b if b < wakes + 0.15 => ((0.0, 0.0), seg(b, wakes, wakes + 0.15)),
        b if b < turns - 0.3 => ((0.0, 0.0), 1.0),
        b if b < turns - 0.12 => ((0.0, 0.0), 0.0),
        b if b < turns + 0.2 => ((-1.0, 0.0), 1.0),
        b if b < turns + 0.5 => ((1.0, 0.0), 1.0),
        b if b < 2.6 => ((0.0, 0.6), 1.0),
        b => ((0.0, 0.0), 0.6 * (1.0 - seg(b, 2.7, 3.1))),
    };
    if s.b > wakes {
        let eyes = Eyes {
            look,
            open,
            wide: 1.0,
            lid: h.lid(),
        };
        eyes.draw(fx, up(at, FLAT + 0.05), 1.25 * k, 0.0);
    }
    fx.crown(up(at, LOW), 2.3, through(s.since(h.b + 0.15), 0.4), h.glass, seed + 5);
}

/// Where the colour of a ball at `c` lies: at its feet; beside it where the page ends there, or another one stands.
fn lies_at(s: &Strike, c: P) -> P {
    let room = |(x, y): P| -> f64 {
        let p = (c.0 + x, c.1 + y);
        let edge = (p.0 - LIES).min(s.page.0 - LIES - p.0).min(s.page.1 - 1.4 - p.1);
        (s.foes.iter().filter(|f| dist(f.at, c) > 0.5))
            .map(|f| dist(f.at, p) - 2.3)
            .fold(edge, f64::min)
            .min(0.0)
    };
    let mut best = (0.0, 2.3);
    for next in [(-2.75 * s.dir(), 1.0), (2.75 * s.dir(), 1.0)] {
        if room(next) > room(best) + 0.2 {
            best = next;
        }
    }
    (c.0 + best.0, c.1 + best.1)
}

/// A plain round puddle that lies at `at`, `r` out to its sides, with the light on it, and the stream that runs into it: its
/// way, and how broad it is.
fn puddle(fx: &mut Fx, at: P3, r: f64, col: Col, stream: Option<([P; 2], f64)>) {
    if r < 0.1 {
        return;
    }
    // (its edge swings in and out a little; it is as flat as paper, a dark line all round it and paler toward its middle)
    let shape = |k: f64| -> Vec<P> {
        (0..56)
            .map(|i| f64::from(i) * TAU / 56.0)
            .map(|a| (a, r * (k + 0.02 * sin(5.0 * a + 1.0) + 0.012 * sin(7.0 * a))))
            .map(|(a, r)| (at.0 + r * cos(a), at.1 + 0.64 * r * sin(a)))
            .collect()
    };
    let shine = mix(col, WHITE, 0.75);
    let mut t = Tool::new(Place::page(at.2));
    for (x, y, k) in [(-1.13, 0.34, 0.1), (1.12, 0.36, 0.13), (1.25, 0.04, 0.07)] {
        t.oval((at.0 + x * r, at.1 + y * r), k * r, 0.7 * k * r, col).flat();
    }
    t.slab(&shape(1.0), mix(col, INK, 0.28)).flat();
    if let Some((way, broad)) = stream {
        t.taper(&way, 0.8 * broad, broad, col).flat();
    }
    t.slab(&shape(0.92), col).flat();
    t.slab(&shape(0.68), mix(col, WHITE, if col == INK { 0.12 } else { 0.4 }))
        .flat();
    if let Some((way, broad)) = stream {
        // (light on the stream)
        let q = |u: f64| {
            let p = along(way[0], way[1], u);
            (p.0 - 0.5 * broad, p.1)
        };
        t.taper(&[q(0.3), q(0.7)], 0.09 * broad, 0.09 * broad, shine).flat();
    }
    // and on the puddle, along its edge
    let line: Vec<P> = (0..=6)
        .map(|i| PI * 1.05 + 0.6 * f64::from(i) / 6.0)
        .map(|a| (at.0 + 0.8 * r * cos(a), at.1 + 0.47 * r * sin(a)))
        .collect();
    t.taper(&line, 0.04 * r, 0.04 * r, WHITE).flat();
    fx.tool(t);
}

/// What it leaves: the notes that have run, dry now, and what ran out of the enemy.
fn run_ink(fx: &mut Fx, s: &Strike) {
    let a = eio(s.on(1.5, 3.5));
    if a <= 0.0 {
        return;
    }
    for (i, (p, row)) in printed(s).into_iter().enumerate() {
        if fx.seen(p, 5.5) {
            melts(&mut fx.paper(), p, melted(s.b, row), 0.2 * a, s.seed + i as u64);
        }
    }
    for b in s.blows.iter().filter(|b| b.kind == HitKind::Own && !b.shielded) {
        let seed = s.seed + 11 * b.ball as u64;
        let at = if b.popped {
            (b.at.0, b.at.1 + FLOWS)
        } else {
            lies_at(s, b.at)
        };
        fx.soak(at, 1.5, b.glass, 0.7 * a, seed + 1);
    }
}
