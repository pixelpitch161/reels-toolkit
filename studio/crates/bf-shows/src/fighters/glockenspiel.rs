//! GLOCKENSPIEL's show ([`Show`]): its four attacks as Bar Fight's page draws them. It has one little striped mallet
//! with a gold head, and that is a person: it taps, ting, waits, leans in to listen, and then it is far too much.
//!
//! - Ordinary, Just a tap (curve, area (small)): it flies out of its own ball in a wide curve and gives the enemy a
//!   tap. Three endings:
//!   (1) a ketchup bottle upside down over the enemy: a tap, nothing, a tap, one drop; the enemy looks up into its
//!   neck, and out comes all of it. Two eyes open in the heap, and the last drop is its clown's nose, which bursts.
//!   (2) the reflex: the enemy has one long leg, and this is the doctor's little hammer. A tap on the knee, nothing; a
//!   tap, nothing; and then the leg kicks the enemy in the face, and does it again, and kicks the mallet out of the
//!   picture.
//!   (3) the enemy is a nesting doll: its glass opens across the middle, and in it sits the enemy, smaller, and in that
//!   one a smaller one, and so on; the lids lie in a row below. They all jump back on, the last one upside down.
//! - LV2, ONE MORE TAP (giant): out of a block of glass it taps a splendid clear giraffe, whose belly is the enemy. It
//!   steps back, all admire it, and it gives it one more tap. It sets the top of the giraffe's head on the enemy's.
//! - LV3, TOWN HALL (3 shots): the enemy is the bell of a town clock; two painted wooden men come out of their doors
//!   and strike it, one from each side; one of them misses and hits the other. Then both swing with all they have, and
//!   fall over.
//! - LOW, HAIRLINE (every ball): it taps the page, and there is a small crack with two eyes at its front end. It
//!   thinks, goes hunting, runs round the enemy and gets it from behind, and then the others; it comes back and closes
//!   the circle, and the disc of page in it drops out, with whoever sits on it.
//!
//! From Boxing: only the mallet's two colours. New: the rest.

use super::parts::{CREAM, CREAM_LO, Eyes};
use bf_barfight::HitKind;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, Hit, INK, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, Wants, blob, hex, mix,
    thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(just_a_tap).hit(QUIET).camera(Wants::Foes(2.5), -2.25, -0.5),
    lv2: Act::new(one_more_tap)
        .marks(crumbs)
        .hit(QUIET)
        .cold()
        .camera(Wants::Foes(3.7), -2.25, -1.5),
    lv3: Act::new(town_hall).marks(flakes).hit(DONG).cold(),
    low: Act::new(hairline)
        .marks(crack_stays)
        .hit(QUIET)
        .cold()
        .camera(Wants::Foes(2.6), 1.5, 3.6),
    wears: None,
};

/// How its small taps hit: the ball's jolt, a little light, and no star, for the picture is another one.
const QUIET: Hit = Hit {
    star: 0.0,
    light: 0.35,
    chips: 0.5,
    dust: 0.0,
    jolt: 0.7,
    col: None,
};
/// How the clock men's mallets do.
const DONG: Hit = Hit {
    star: 0.7,
    light: 0.7,
    dust: 0.3,
    ..Hit::FULL
}
.in_col(hex(0xffd766));

/// The mallet's gold head and its glint, the two colours of its stick.
const GOLD: Col = hex(0xf2c14e);
const GOLD_HI: Col = hex(0xfff0b8);
const GOLD_LO: Col = hex(0xa86a18);
const CYAN: Col = hex(0x00a0c8);

// ---- whom it strikes

/// The ball struck on the one, or the place where nobody stands.
#[derive(Clone, Copy)]
struct You {
    c: P,
    ball: Option<usize>,
    /// The beat of the blow that bursts it, if one does.
    gone: Option<f64>,
    /// Its glass, and the dark one of its lids.
    glass: Col,
    lid: Col,
}

impl You {
    /// Whether it still stands there at the beat the turn `s` is at: a ball that bursts does so as the picture moves
    /// on.
    fn stands(&self, s: &Strike) -> bool {
        self.ball.is_some()
            && !(s.blows.iter()).any(|b| Some(b.ball) == self.ball && b.popped && b.landed() && b.now >= b.held)
    }
}

/// Whom the turn strikes on the one.
fn you(s: &Strike) -> You {
    let first = s.blows.iter().find(|b| b.slot == 0);
    let c = (first.map(|b| b.at))
        .or(s.shots.first().map(|q| q.at(1.0).0))
        .unwrap_or(s.to);
    let glass = first.map_or(s.col, |b| b.glass);
    You {
        c,
        ball: first.map(|b| b.ball),
        gone: first.and_then(|f| {
            let last = s.blows.iter().find(|b| b.ball == f.ball && b.popped);
            last.map(|b| 0.5 * b.slot as f64)
        }),
        glass,
        lid: mix(glass, INK, 0.4),
    }
}

/// The neighbours who get theirs later, once each.
fn neighbours<'a>(s: &'a Strike, you: &You) -> Vec<&'a Blow> {
    let mut out: Vec<&Blow> = Vec::new();
    for b in s.blows.iter().filter(|b| b.slot > 0 && Some(b.ball) != you.ball) {
        if out.iter().all(|o| o.ball != b.ball) {
            out.push(b);
        }
    }
    out
}

/// How much of the other balls a thing hides that reaches `r` round each of the points `on`, in balls.
fn hides(s: &Strike, you: &You, on: &[(P, f64)]) -> f64 {
    (s.foes.iter().chain(&s.mates))
        .filter(|o| Some(o.ball) != you.ball)
        .map(|o| on.iter().map(|&(p, r)| r + 1.0 - dist(o.at, p)).fold(0.0, f64::max))
        .sum()
}

/// A closed smooth outline through `pts`.
fn round(pts: &[P], n: u32) -> Vec<P> {
    let k = pts.len();
    if k < 3 {
        return pts.to_vec();
    }
    let mut on: Vec<P> = Vec::with_capacity(k + 3);
    on.push(pts[k - 1]);
    on.extend_from_slice(pts);
    on.extend([pts[0], pts[1]]);
    let line = smooth(&on, n);
    line[n as usize..n as usize * (k + 1)].to_vec()
}

// ---- the mallet

/// How far its head's middle is from its foot, and how big that head is.
const TALL: f64 = 2.9;
const HEAD: f64 = 0.52;

/// The little mallet, standing on the foot of its stick. Lengths are balls at `k` 1.
#[derive(Clone, Copy)]
struct Mallet {
    foot: P,
    h: f64,
    /// How far it leans, clockwise from upright, and how far its stick is bent the same way.
    lean: f64,
    bend: f64,
    k: f64,
}

impl Mallet {
    /// Standing at `foot`, leaning by `lean`.
    fn at(foot: P, lean: f64) -> Mallet {
        Mallet {
            foot,
            h: MID + 0.7,
            lean,
            bend: 0.0,
            k: 1.0,
        }
    }

    /// Where it has to stand to touch `p` with its head as it leans by `lean`.
    fn foot_for(p: P, lean: f64) -> P {
        let l = TALL + 0.75 * HEAD;
        (p.0 - l * sin(lean), p.1 + l * cos(lean))
    }

    fn place(&self) -> Place {
        Place::facing(up(self.foot, self.h), self.lean).scaled(self.k, self.k)
    }

    /// The point `u` of the way up its stick, on its own page.
    fn stick(&self, u: f64) -> P {
        (self.bend * u * u, TALL * u)
    }

    fn draw(&self, fx: &mut Fx) {
        if self.k < 0.05 {
            return;
        }
        const W: f64 = 0.17;
        let mut t = Tool::new(self.place());
        let line: Vec<P> = (0..=8).map(|i| self.stick(f64::from(i) / 8.0)).collect();
        t.taper(&line, W, W, WHITE);
        // the stripes run round it, like a barber's pole
        for i in 0..6 {
            let u = 0.03 + 0.145 * f64::from(i);
            let (a, b) = (self.stick(u), self.stick(u + 0.075));
            t.slab(
                &[
                    (a.0 - W, a.1),
                    (a.0 + W, a.1 + 0.16),
                    (b.0 + W, b.1 + 0.16),
                    (b.0 - W, b.1),
                ],
                CYAN,
            );
        }
        let c = self.stick(1.0);
        t.dot(c, HEAD, GOLD)
            .oval((c.0 + 0.08, c.1 - 0.3), 0.3, 0.12, GOLD_LO)
            .flat()
            .oval((c.0 - 0.17, c.1 + 0.18), 0.17, 0.13, WHITE)
            .flat();
        fx.tool(t);
    }
}

/// How far a mallet that taps on the beats `on` is bowed at the beat `b`: 0 at rest, below 0 as it takes its swing, 1
/// as it touches.
fn taps(b: f64, on: &[f64]) -> f64 {
    on.iter()
        .map(|&t| {
            if b >= t {
                1.0 - eo(seg(b, t, t + 0.3))
            } else {
                let goes = ei(seg(b, t - 0.15, t));
                -0.4 * eio(seg(b, t - 0.5, t - 0.15)) * (1.0 - goes) + goes
            }
        })
        .sum()
}

/// What one sees of a ting: three short strokes round `at`, on the side `way`.
fn ting(fx: &mut Fx, at: P, way: f64, age: f64) {
    let u = seg(age, 0.0, 0.32);
    if age < 0.0 || u >= 1.0 {
        return;
    }
    for lean in [-0.75, 0.0, 0.75] {
        let (r0, r1) = (0.3 + 0.55 * eo(u), 0.75 + 0.75 * eo(u));
        let w = 0.13 * (1.0 - u);
        let line = vec![(polar(at, way + lean, r0), w), (polar(at, way + lean, r1), 0.7 * w)];
        fx.band(MID + 1.2, line, WHITE, 0.0, true, 1.0);
    }
}

/// It flies out of its own ball, which rings, over to `foot` in a wide curve, head over heels, and stands there leaning
/// by `lean`: from the beat -4 to `lands`.
fn comes(fx: &mut Fx, s: &Strike, foot: P, lean: f64, lands: f64) -> Mallet {
    fx.no_launch();
    let since = s.since(-4.0);
    fx.pose(
        s.who,
        Pose {
            squash: -0.28 * fade(since, 0.22) + 0.14 * ring(since, 5.0, 0.4),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let u = s.on(-3.95, lands);
    let far = dist(s.me, foot);
    let mid = along(s.me, foot, 0.42);
    let way = curve(s.me, (mid.0, mid.1 - 0.6 * far), foot, 24);
    let u_ = 0.35 * u + 0.65 * eio(u);
    let (at, _) = along_path(&way, u_);
    let lands_ = fade(s.since(lands), 0.18);
    let m = Mallet {
        h: MID + 0.9 + 2.6 * bump(u),
        bend: 0.35 * ring(s.since(lands), 4.0, 0.35),
        k: lerp(0.15, 1.0, eo(s.on(-4.0, -3.7))) * f64::from(s.b >= -4.0) * (1.0 - 0.1 * lands_),
        ..Mallet::at(at, lerp(0.0, lean + s.dir() * TAU, u_))
    };
    if u > 0.0 && u < 1.0 {
        // the curve it flies hangs in the air behind it
        let from = (u_ - 0.3).max(0.0);
        let trail: Vec<(P, f64)> = (0..=12)
            .map(|i| f64::from(i) / 12.0)
            .map(|k| (along_path(&way, lerp(from, u_, k)).0, 0.13 * k * (1.0 - u)))
            .map(|(p, w)| ((p.0, p.1 - 1.2), w))
            .collect();
        fx.band(MID + 0.7, trail, WHITE, 0.0, false, 0.85);
    }
    ting(fx, (s.me.0, s.me.1 - 0.9), -PI / 2.0, since);
    m
}

/// And off it hops again at the beat `from`, over the page to `way`.
fn goes(s: &Strike, mut m: Mallet, from: f64, way: f64) -> Mallet {
    let u = s.on(from, from + 0.75);
    if u > 0.0 {
        m.foot = off(m.foot, way, 3.2 * u, 0.0);
        m.h += 1.4 * bump((3.0 * u).fract());
        m.lean = lerp(m.lean, 0.35 * cos(way).signum(), eo(3.0 * u));
        m.k *= 1.0 - ei(seg(u, 0.55, 1.0));
    }
    m
}

/// Where a shooter's mallet goes home to from `c`.
fn home(s: &Strike) -> f64 {
    if s.dir() > 0.0 { PI } else { 0.0 }
}

// ---- Just a tap

/// The ordinary attack: a tap, and then far too much, three ways by turns.
fn just_a_tap(fx: &mut Fx, s: &Strike) {
    match s.nth % 3 {
        0 => ketchup(fx, s),
        1 => reflex(fx, s),
        _ => dolls(fx, s),
    }
}

// ---- its first ending: the ketchup

/// Ketchup: orange-red, thick and shiny; its deep edge and the light on it.
const SAUCE: Col = hex(0xe8421a);
const SAUCE_LO: Col = hex(0x9c1c0c);
const SAUCE_HI: Col = hex(0xff8a52);
const GLOSS: Col = hex(0xfff0e2);
/// The tomato painted on the bottle.
const TOMATO: Col = hex(0xe02c1c);
const LEAF: Col = hex(0x2f8f3a);
/// The bottle's clear glass.
const CLEAR: Col = hex(0xe2f4ee);

/// Half the bottle's width at the height over its mouth: the lip, the long neck, the shoulder, the body with its flat
/// sides, its foot.
const BOTTLE: [(f64, f64); 9] = [
    (0.0, 0.5),
    (0.3, 0.5),
    (0.34, 0.38),
    (1.0, 0.42),
    (1.5, 0.62),
    (2.0, 0.94),
    (2.4, 1.02),
    (4.0, 1.02),
    (4.25, 0.86),
];

/// Its outline between the heights `y0` and `y1`, `thin` inside its glass.
fn bottle_cut(y0: f64, y1: f64, thin: f64) -> Vec<P> {
    let wide = |y: f64| {
        let i = BOTTLE.partition_point(|p| p.0 <= y).clamp(1, BOTTLE.len() - 1);
        let (p, q) = (BOTTLE[i - 1], BOTTLE[i]);
        lerp(p.1, q.1, seg(y, p.0, q.0)) - thin
    };
    let mut ys: Vec<f64> = vec![y0];
    ys.extend(BOTTLE.iter().map(|p| p.0).filter(|&y| y > y0 && y < y1));
    ys.push(y1);
    let mut pts: Vec<P> = ys.iter().map(|&y| (wide(y), y)).collect();
    pts.extend(ys.iter().rev().map(|&y| (-wide(y), y)));
    pts
}

/// A ketchup bottle upside down, the middle of its mouth at `at`, turned by `roll`; `full` 1 to 0 is what is in it.
fn bottle(fx: &mut Fx, at: P3, roll: f64, full: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(0.9, 0.88));
    t.slab(&bottle_cut(0.0, 4.25, 0.0), CLEAR);
    let level = lerp(0.12, 3.95, full.clamp(0.0, 1.0));
    t.slab(&bottle_cut(0.0, level, 0.1), SAUCE);
    if full < 0.9 {
        // what will not come out clings to its sides
        for (x, y, r) in [
            (-0.62, 2.9, 0.2),
            (0.5, 3.4, 0.26),
            (0.7, 2.3, 0.16),
            (-0.35, 2.15, 0.13),
        ] {
            t.oval((x, y), 0.8 * r, 1.5 * r, SAUCE).flat();
        }
    }
    // the edges of its flat sides, and the light down one of them
    for x in [-0.42, 0.42] {
        t.bar(
            x - 0.035,
            2.35,
            x + 0.035,
            4.0,
            mix(SAUCE_LO, CLEAR, 1.0 - full.clamp(0.0, 1.0)),
        )
        .flat();
    }
    t.bar(-0.82, 2.4, -0.58, 3.85, WHITE)
        .flat()
        .bar(-0.2, 0.55, -0.05, 1.35, WHITE)
        .flat();
    t.bar(-0.5, 0.0, 0.5, 0.3, CLEAR);
    // a tomato is painted on it, upside down as the bottle is
    let (x, y) = (0.12, 3.12);
    t.oval((x, y), 0.68, 0.74, CREAM)
        .flat()
        .oval((x, y + 0.06), 0.52, 0.48, TOMATO)
        .oval((x - 0.2, y + 0.22), 0.12, 0.1, GLOSS)
        .flat();
    for a in [-2.5, -2.0, -1.57, -1.14, -0.64] {
        let from = (x, y - 0.36);
        t.taper(&[from, (x + 0.36 * cos(a), y - 0.26 + 0.24 * sin(a))], 0.09, 0.03, LEAF)
            .flat();
    }
    fx.tool(t);
}

/// Something thick that lies over a thing and hangs down from it in fat drips: half its width, where its lower edge is
/// and how high its top, what stands up there, and its drips from the right to the left: where, half how wide, down to
/// where.
#[derive(Clone, Copy)]
struct Goo {
    wide: f64,
    foot: f64,
    top: f64,
    curl: f64,
    drips: [(f64, f64, f64); 5],
}

impl Goo {
    /// On its way from one form to the other.
    fn to(&self, o: &Goo, u: f64) -> Goo {
        let of = |a: f64, b: f64| lerp(a, b, u);
        Goo {
            wide: of(self.wide, o.wide),
            foot: of(self.foot, o.foot),
            top: of(self.top, o.top),
            curl: of(self.curl, o.curl),
            drips: std::array::from_fn(|i| {
                let (p, q) = (self.drips[i], o.drips[i]);
                (of(p.0, q.0), of(p.1, q.1), of(p.2, q.2))
            }),
        }
    }

    /// Its outline; its middle has sunk in by `sunk`.
    fn outline(&self, sunk: f64) -> Vec<P> {
        const N: i32 = 22;
        let high = self.top - self.foot;
        let mut pts: Vec<P> = (0..=N)
            .map(|i| {
                let a = PI * (1.0 - f64::from(i) / f64::from(N));
                let x = self.wide * cos(a);
                let near = 1.0 - seg(x.abs(), 0.25 * self.wide, 0.75 * self.wide);
                let tip = 1.0 - seg((x - 0.1).abs(), 0.0, 0.3 * self.wide);
                let y = high * sin(a) * (0.93 + 0.07 * cos(6.0 * a)) + self.curl * tip * tip;
                (x, self.foot + y - sunk * eio(near))
            })
            .collect();
        for (x, w, down) in self.drips {
            for j in 0..=6 {
                let a = PI * f64::from(j) / 6.0;
                pts.push((x + w * cos(a), (down + w).min(self.foot) - w * sin(a)));
            }
        }
        pts
    }
}

/// The ketchup in the frame it strikes in, over the ball's head and out to both sides; the heap it is a beat later; and
/// what of it hangs on a neighbour's glass.
const GUSH: Goo = Goo {
    wide: 1.95,
    foot: 0.8,
    top: 1.6,
    curl: 0.45,
    drips: [
        (1.62, 0.27, -1.15),
        (1.02, 0.2, 0.0),
        (0.05, 0.2, 0.55),
        (-0.98, 0.21, -0.3),
        (-1.6, 0.28, -0.85),
    ],
};
const HEAP: Goo = Goo {
    wide: 2.65,
    foot: -1.3,
    top: 1.3,
    curl: 0.6,
    drips: [
        (2.05, 0.42, -1.85),
        (1.0, 0.44, -2.2),
        (0.0, 0.4, -1.8),
        (-1.0, 0.44, -2.1),
        (-2.05, 0.44, -1.95),
    ],
};
const SPATTER: Goo = Goo {
    wide: 0.98,
    foot: 0.12,
    top: 0.92,
    curl: 0.1,
    drips: [
        (0.7, 0.27, -0.02),
        (0.25, 0.25, -0.12),
        (-0.12, 0.2, -0.16),
        (-0.42, 0.22, -0.62),
        (-0.76, 0.2, -0.05),
    ],
};

/// The ketchup on the ball at `c`: `u` 0 is the frame it strikes in, 1 the heap; its middle is `sunk` balls lower.
fn heap(fx: &mut Fx, c: P, u: f64, sunk: f64, k: f64) {
    let g = GUSH.to(&HEAP, u);
    let mut t = Tool::new(Place::facing(up(c, MID + 0.25), 0.0).scaled(k, k));
    t.slab(&g.outline(sunk), SAUCE);
    // how it shines: a fat light down its left shoulder, and one on a drip
    let on = |a: f64, r: f64| {
        let (x, y) = (r * g.wide * cos(a), r * (g.top - g.foot) * sin(a));
        (x, g.foot + y - 0.4 * sunk)
    };
    t.taper(
        &smooth(&[on(2.75, 0.8), on(2.4, 0.8), on(2.05, 0.8)], 5),
        0.09,
        0.15,
        GLOSS,
    )
    .flat()
    .dot(on(1.8, 0.78), 0.12, GLOSS)
    .flat();
    for i in [0, 3] {
        let (x, w, y) = g.drips[i];
        t.oval((x - 0.3 * w, y + 1.1 * w), 0.28 * w, 0.4 * w, SAUCE_HI).flat();
    }
    if sunk > 0.3 {
        // the hole in its middle
        t.oval((0.05, g.foot + 1.05), 0.95, 0.3 * seg(sunk, 0.3, 1.2), SAUCE_LO)
            .flat();
    }
    fx.tool(t);
}

/// A drop of it, `r` round, drawn out by `long`.
fn drop_of(fx: &mut Fx, at: P3, r: f64, long: f64) {
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.slab(
        &round(
            &[
                (0.0, r * (1.0 + 1.6 * long)),
                (0.72 * r, 0.35 * r),
                (0.85 * r, -0.35 * r),
                (0.0, -r),
                (-0.85 * r, -0.35 * r),
                (-0.72 * r, 0.35 * r),
            ],
            4,
        ),
        SAUCE,
    )
    .oval((-0.3 * r, 0.05 * r), 0.2 * r, 0.26 * r, GLOSS)
    .flat();
    fx.tool(t);
}

/// A clown's nose, `r` round.
fn nose(fx: &mut Fx, at: P3, r: f64) {
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.dot((0.0, 0.0), r, hex(0xff5236))
        .oval((-0.34 * r, 0.36 * r), 0.27 * r, 0.2 * r, WHITE)
        .flat();
    fx.tool(t);
}

/// A spatter of it that hangs on a glass at `at`, `k` big.
fn spatter(fx: &mut Fx, at: P3, k: f64, seed: u64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.35 * rnd2(seed, 3)).scaled(k, k));
    t.slab(&SPATTER.outline(0.0), SAUCE)
        .taper(&[(-0.5, 0.32), (-0.12, 0.52)], 0.08, 0.11, GLOSS)
        .flat();
    fx.tool(t);
}

/// The beats of its taps on the bottle, of the last drop, which is your nose, and of that one's end; and how far it is
/// under your middle.
const KNOCKS: [f64; 3] = [-3.0, -2.0, 2.5];
const LAST_DROP: f64 = 3.0;
const BURSTS: f64 = 3.32;
const NOSE: f64 = 0.62;

/// How high over the ball's middle the mouth of the bottle hangs.
const MOUTH: f64 = 1.7;

/// How the bottle hangs over the ball at `c`: which way the mallet at it looks, and how the bottle slants.
#[derive(Clone, Copy)]
struct Hang {
    c: P,
    d: f64,
    slant: f64,
}

impl Hang {
    /// Upright, with the mallet on the shooter's side; another way where that would hide other balls.
    fn over(s: &Strike, you: &You) -> Hang {
        let d = s.dir();
        let a = 0.65 * d;
        let mut best = (
            f64::MAX,
            Hang {
                c: you.c,
                d,
                slant: 0.0,
            },
        );
        for (i, (d, slant)) in [(d, 0.0), (-d, 0.0), (d, a), (-d, -a), (-d, a), (d, -a)]
            .into_iter()
            .enumerate()
        {
            let h = Hang { c: you.c, d, slant };
            let head = h.on(-d, 2.3);
            let foot = Mallet::foot_for(head, 0.62 * d);
            let on = [
                (h.on(0.0, 1.2), 0.5),
                (h.on(0.0, 2.6), 1.0),
                (h.on(0.0, 3.4), 1.0),
                (head, 0.5),
                (along(head, foot, 0.5), 0.2),
                (foot, 0.2),
                // (where its head is as it waits)
                ((foot.0, foot.1 - TALL), 0.5),
            ];
            let bad = hides(s, you, &on) + 0.15 * i as f64;
            if bad < best.0 {
                best = (bad, h);
            }
        }
        best.1
    }

    /// A point of the bottle: `x` beside its middle, `y` from its mouth to its foot.
    fn on(&self, x: f64, y: f64) -> P {
        let (sn, cs) = (sin(self.slant), cos(self.slant));
        (self.c.0 + x * cs + y * sn, self.c.1 - MOUTH + x * sn - y * cs)
    }
}

/// The ketchup: a tap, nothing; a tap, one drop; it looks up into the neck, and out comes all of it.
fn ketchup(fx: &mut Fx, s: &Strike) {
    let (b, you) = (s.b, you(s));
    let c = you.c;
    let hang = Hang::over(s, &you);
    let d = hang.d;
    let at = |x: f64, y: f64| (c.0 + d * x, c.1 - y);
    fx.no_ring();
    // it runs out over the page
    let left = 1.0 - s.on(3.6, 4.2);
    let out = eo(s.on(0.0, 0.8));
    if b >= 0.0 && left > 0.0 {
        let mut pen = fx.paper();
        for i in 0..7u64 {
            let a = (i as f64 + 0.7 * rnd(s.seed, i)) * TAU / 7.0;
            let r = 2.3 + 1.3 * rnd(s.seed, 20 + i);
            let p = polar(c, a, r * eo(s.on(0.0, 0.35)));
            let q = 0.16 + 0.24 * rnd(s.seed, 40 + i);
            pen.poly(&blob(p, (q + 0.07) * left, 0.8, s.seed + i), SAUCE_LO, 1.0)
                .poly(&blob(p, q * left, 0.8, s.seed + i), SAUCE, 1.0);
        }
        let puddle = (0.4 + 2.3 * out) * left;
        let mid = (c.0, c.1 + 0.9);
        pen.oval(mid, puddle + 0.12, 0.5 * puddle + 0.12, 0.0, SAUCE_LO, 1.0)
            .oval(mid, puddle, 0.5 * puddle, 0.0, SAUCE, 1.0);
    }
    // the ball: a drop on its head, and it looks up where that came from
    let plip = s.since(-1.5);
    let looks = pop(s.on(-1.45, -1.2));
    if you.stands(s) {
        if let Some(ball) = you.ball {
            fx.pose(
                ball,
                Pose {
                    squash: -0.16 * fade(plip, 0.2) - 0.28 * fade(s.now, 0.5),
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        }
        if looks > 0.0 && b < 0.2 {
            let fright = 1.0 + 0.3 * s.on(-0.12, 0.0);
            let eyes = Eyes {
                open: looks,
                wide: fright,
                ..Eyes::to((0.0, 1.0), you.lid)
            };
            eyes.draw(fx, up((c.0, c.1 + 0.12), MID + 0.2), 1.0, 0.0);
        }
    }
    if b > -1.5 && b < 0.0 {
        spatter(
            fx,
            up((c.0 + 0.1 * d, c.1 - 0.95), MID + 0.25),
            0.5 * eo(s.on(-1.5, -1.35)),
            5,
        );
    }
    // all of it
    if b >= 0.0 {
        let u = eio(s.on(0.12, 0.85));
        let sunk = (you.gone).map_or(0.0, |t| 1.5 * eio(s.on(t + 1.05, t + 1.6)));
        let wobble = 0.05 * ring(s.since(0.8), 3.0, 0.7);
        if left > 0.0 {
            let thin = 1.0 - s.on(0.45, 0.8);
            if thin > 0.0 {
                let top = lerp(1.7, 1.75, u);
                let mut t = Tool::new(Place::facing(up(c, MID + 0.24), 0.0));
                t.taper(
                    &[(0.0, MOUTH + 0.3), (0.0, top - 0.2)],
                    0.34 * thin + 0.05,
                    0.42 * thin + 0.05,
                    SAUCE,
                );
                fx.tool(t);
            }
            heap(fx, c, u, sunk + wobble, left);
        }
        fx.splash(
            up(at(0.0, 1.2), MID + 1.0),
            None,
            s.age,
            0.7,
            14,
            7.0,
            SAUCE,
            s.seed + 9,
        );
        // two eyes in it: they open, look at what is left of it, to one side, to the other, up into the bottle
        if you.stands(s) && b > 0.85 && left > 0.4 {
            let blinks = bump(s.on(1.3, 1.42)) + bump(s.on(1.95, 2.07)) + bump(s.on(3.3, 3.44));
            let open = eo(s.on(0.9, 1.1)) * (1.0 - blinks) * (1.0 - s.on(3.6, 3.75));
            let look = if b < 1.36 {
                (0.0, 0.0)
            } else if b < 1.65 {
                (-1.0, -0.4)
            } else if b < 2.01 {
                (1.0, -0.4)
            } else if b < 2.5 {
                (0.0, 0.0)
            } else if b < 2.9 {
                (0.0, 1.0)
            } else if b < 3.37 {
                (0.0, -1.0)
            } else {
                (0.0, 0.0)
            };
            let eyes = Eyes {
                open,
                wide: 1.15 + 0.15 * s.on(LAST_DROP - 0.1, LAST_DROP),
                ..Eyes::to(look, SAUCE_LO)
            };
            eyes.draw(fx, up((c.0, c.1 - 0.1), MID + 0.3), 1.15, 0.0);
        }
    }
    for n in neighbours(s, &you) {
        // theirs flies over from the heap
        let lands = 0.5 * n.slot as f64;
        let u = s.on(lands - 0.55, lands);
        if u > 0.0 && u < 1.0 {
            let p = along(at(0.0, 1.0), n.at, u);
            drop_of(fx, up(p, MID + 1.0 + 2.5 * bump(u)), 0.42, 0.2);
        } else if u >= 1.0 && !s.blows.iter().any(|o| o.ball == n.ball && o.popped && o.landed()) {
            let slip = 0.5 * ei(s.on(3.0, 4.2));
            let k = pop(s.on(lands, lands + 0.2)) * (1.0 - s.on(3.6, 4.2));
            spatter(
                fx,
                up((n.at.0, n.at.1 - 0.25 + slip), MID + 0.25),
                k,
                s.seed + n.i as u64,
            );
        }
    }
    // the bottle comes down, upside down, and hangs there; what it gives it is lighter by
    let up_ = 1.0 - eo(s.on(-3.95, -3.3)) + ei(s.on(3.6, 4.2));
    if up_ < 1.0 {
        let knock: f64 = KNOCKS.iter().map(|&t| ring(s.since(t), 6.0, 0.35)).sum();
        let empties = eo(s.on(-0.03, 0.75));
        let kick = 0.45 * bump(s.on(0.0, 0.7));
        let p = hang.on(0.0, 7.0 * up_ + kick);
        bottle(
            fx,
            up(p, MID + 0.5),
            hang.slant + 0.07 * knock * d,
            1.0 - 0.97 * empties,
        );
        // one drop, and one more
        for (from, lands, y, r) in [(-2.0, -1.5, 1.0, 0.34), (2.5, LAST_DROP, -NOSE, 0.66)] {
            let grows = eo(s.on(from, from + 0.28));
            let falls = s.on(from + 0.28, lands);
            if grows > 0.0 && falls < 1.0 && up_ < 0.01 {
                let q = at(0.0, lerp(MOUTH - 0.45 * r * grows, y, falls * falls));
                drop_of(fx, up(q, MID + 0.45), r * grows, 0.6);
            }
        }
        if b > LAST_DROP && you.stands(s) {
            // a clown's nose: it swells, and bursts
            let swells = eio(s.on(LAST_DROP + 0.08, BURSTS));
            let k = 1.0 + 0.2 * ring(s.since(LAST_DROP), 4.0, 0.2) + 0.95 * swells;
            let on = up(at(0.0, -NOSE - 0.4 * swells), MID + 0.45);
            if b < BURSTS {
                nose(fx, on, 0.7 * k);
            }
            let bursts = s.on(BURSTS, BURSTS + 0.2);
            if bursts > 0.0 && bursts < 1.0 {
                fx.crown(on, 1.5, bursts, SAUCE_LO, s.seed + 11);
            }
        }
    }
    // the mallet
    let touch = hang.on(-d, 2.3);
    let lean = 0.62 * d;
    let foot = Mallet::foot_for(touch, lean);
    let mut m = comes(fx, s, foot, lean - 0.55 * d, -3.3);
    if b >= -3.3 {
        let bow = taps(b, &KNOCKS);
        // it looks into it with the other one, and leaps back when it comes
        let back = eo(s.on(0.02, 0.3)) * (1.0 - eio(s.on(1.9, 2.4)));
        m.lean = lean - 0.55 * d * (1.0 - bow) - 0.35 * d * back;
        m.foot = (foot.0 - 0.7 * d * back, foot.1);
        m.h += 1.2 * bump(s.on(0.02, 0.3));
        m.bend = 0.3 * d * ring(s.since(0.3), 3.0, 0.5);
        m = goes(s, m, 3.6, home(s));
    }
    for t in KNOCKS {
        ting(fx, touch, if d > 0.0 { PI + 0.5 } else { -0.5 }, s.since(t));
    }
    m.draw(fx);
}

// ---- its second ending: the reflex

/// A bare knee; the sock's stripes; the shoe and its pale sole.
const SKIN: Col = hex(0xffcf9e);
const SKIN_LO: Col = hex(0xd98f62);
const SOCK: Col = hex(0xe23c8c);
const SHOE: Col = hex(0x86451c);
const SHOE_HI: Col = hex(0xc98448);

/// How long the shin is, from the knee to the ankle.
const SHIN: f64 = 1.75;
/// Where the hip and the hanging knee are from the ball's middle: ahead, where its toes point, and up.
const HIP: P = (0.25, -0.55);
const KNEE: P = (1.95, -1.05);
/// The beats on which it kicks: in your face, once more all by itself, and the mallet.
const KICKS: [f64; 3] = [0.0, 1.0, 3.0];

/// One long leg seen from the side, on a page whose `x` runs to where its toes point: where its hip and its knee are,
/// and which way its shin hangs (radians: `-PI / 2` straight down, 0 straight ahead).
#[derive(Clone, Copy)]
struct Limb {
    hip: P,
    knee: P,
    shin: f64,
}

impl Limb {
    /// The leg of a ball: `up_` 0 it hangs, 1 its shoe is in the ball's own face.
    fn hangs(up_: f64) -> Limb {
        let u = up_.clamp(-0.2, 1.1);
        Limb {
            hip: HIP,
            knee: (
                lerp(KNEE.0, 2.3, u),
                lerp(KNEE.1, -0.95, u) + 0.35 * bump(u.clamp(0.0, 1.0)),
            ),
            shin: lerp(-PI / 2.0, PI / 2.0 + 0.5, u),
        }
    }

    /// The point `u` down the shin from its ankle, and `v` to where the toes point.
    fn foot(&self, u: f64, v: f64) -> P {
        let (c, s) = (cos(self.shin), sin(self.shin));
        (
            self.knee.0 + (SHIN + u) * c - v * s,
            self.knee.1 + (SHIN + u) * s + v * c,
        )
    }

    /// Draws it at `place`: the thigh at the height of the place, and the shin `over` higher.
    fn draw(&self, fx: &mut Fx, place: Place, over: f64) {
        let mut t = Tool::new(place);
        t.taper(&[self.hip, self.knee], 0.46, 0.4, SKIN);
        fx.tool(t);
        let mut t = Tool::new(Place {
            at: (place.at.0, place.at.1, place.at.2 + over),
            ..place
        });
        // the shoe: a heel, a tongue, a fat round toe on a pale sole
        let shoe = [
            (-0.34, -0.4),
            (-0.34, 0.36),
            (0.02, 0.62),
            (0.06, 1.0),
            (0.16, 1.42),
            (0.42, 1.62),
            (0.66, 1.56),
            (0.66, -0.5),
            (0.2, -0.54),
        ];
        let sole = [
            (0.62, -0.58),
            (0.62, 1.64),
            (0.88, 1.6),
            (0.88, 0.32),
            (0.8, 0.16),
            (0.88, 0.04),
            (0.88, -0.58),
        ];
        let on = |pts: &[P]| -> Vec<P> { pts.iter().map(|&(u, v)| self.foot(u, v)).collect() };
        t.slab(&on(&shoe), SHOE).slab(&on(&sole), CREAM);
        t.taper(&on(&[(0.3, 1.3), (0.28, 1.05)]), 0.09, 0.07, SHOE_HI).flat();
        for v in [0.12, 0.42] {
            t.taper(
                &on(&[(0.02 + 0.42 * v, v), (0.24 + 0.42 * v, v + 0.05)]),
                0.05,
                0.05,
                CREAM,
            )
            .flat();
        }
        // the knee, round as a ball; and the sock up to it, striped, with a fat cuff
        t.dot(self.knee, 0.52, SKIN)
            .taper(
                &[self.near_knee(-0.9), self.near_knee(-0.2), self.near_knee(0.5)],
                0.05,
                0.05,
                SKIN_LO,
            )
            .flat();
        let ring = |k: f64, w: f64, r: f64| -> [P; 4] {
            let (u, z) = (SHIN * (k - 1.0), SHIN * (k + w - 1.0));
            [self.foot(u, -r), self.foot(u, r), self.foot(z, r), self.foot(z, -r)]
        };
        t.slab(&ring(0.34, 0.72, 0.34), CREAM);
        for k in [0.56, 0.78] {
            t.slab(&ring(k, 0.11, 0.35), SOCK).flat();
        }
        t.slab(&ring(0.27, 0.18, 0.45), SOCK);
        fx.tool(t);
    }

    /// A point of the round of the kneecap.
    fn near_knee(&self, a: f64) -> P {
        polar(self.knee, self.shin + PI / 2.0 + a, 0.27)
    }
}

/// The print of a shoe's sole on a ball at `at`.
fn sole_print(fx: &mut Fx, at: P3, k: f64, roll: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.oval((0.0, 0.26), 0.36, 0.48, SHOE)
        .oval((0.0, -0.58), 0.27, 0.23, SHOE);
    for y in [0.46, 0.22, -0.02] {
        t.bar(-0.24, y - 0.05, 0.24, y + 0.05, SHOE_HI).flat();
    }
    fx.tool(t);
}

/// How far up the leg is at the beat `b`: 1 in the ball's own face. It swings out after each kick.
fn kicked(b: f64, beat: f64) -> f64 {
    let mut v = 0.0;
    for (i, t) in KICKS.into_iter().enumerate() {
        let far = if i == 2 { 0.62 } else { 1.0 };
        v += far * ei(seg(b, t - 0.17, t)) * (1.0 - eio(seg(b, t + 0.26, t + 0.55)));
        v += 0.07 * ring((b - t - 0.55) * beat, 2.2, 0.6);
    }
    // it twitches; and once more
    for t in [1.5, 2.0] {
        v += 0.16 * bump(seg(b, t, t + 0.2));
    }
    v
}

/// The reflex: the doctor's little hammer. A tap on the knee: nothing. A tap: nothing. And then the leg kicks you in
/// the face; and it has only just begun.
fn reflex(fx: &mut Fx, s: &Strike) {
    let (b, you) = (s.b, you(s));
    let c = you.c;
    fx.no_ring();
    // the toes point at the shooter; the other way where the leg would hang over another ball
    let d = {
        let bad = |d: f64| {
            let at = |x: f64, y: f64| (c.0 - d * x, c.1 - y);
            hides(
                s,
                &you,
                &[
                    (at(2.0, -1.2), 0.5),
                    (at(2.0, -2.4), 0.5),
                    (at(2.6, -3.5), 0.7),
                    (at(3.6, -1.0), 0.4),
                ],
            )
        };
        let d = s.dir();
        if bad(d) > bad(-d) + 0.6 { -d } else { d }
    };
    let there = you.stands(s) && you.ball.is_some();
    let grown = pop(s.on(-3.3, -2.8)) * (1.0 - ei(s.on(3.7, 4.2)));
    let up_ = kicked(b, s.beat);
    let sway = 0.05 * sin(b * PI) * (1.0 - s.on(-0.6, -0.3)) * f64::from(b < 0.0);
    let limb = Limb::hangs(up_ + sway);
    if there && grown > 0.05 {
        let press = [0.0, 1.0]
            .iter()
            .map(|&t| s.on(t - 0.05, t) * (1.0 - s.on(t + 0.26, t + 0.45)))
            .sum::<f64>();
        // it holds its breath
        let breath = eio(s.on(1.55, 1.9)) * (1.0 - eo(s.on(2.45, 2.7)));
        let wobble = 0.16 * ring(s.since(0.45), 1.7, 0.8) + 0.16 * ring(s.since(1.45), 1.7, 0.4);
        let by = (0.32 * d * press, 0.0);
        if let Some(ball) = you.ball {
            fx.pose(
                ball,
                Pose {
                    off: by,
                    size: 1.0 + 0.12 * breath,
                    squash: -0.26 * press,
                    way: 0.0,
                    roll: (0.18 * d * press + wobble) * 180.0 / PI,
                    ..Pose::REST
                },
            );
        }
        let p = (c.0 + by.0, c.1 + by.1);
        limb.draw(
            fx,
            Place::facing(up((c.0 + 0.6 * by.0, c.1), 1.1), 0.0).scaled(-d * grown, grown),
            MID - 0.4,
        );
        // the hammer; the knee; you; its own knee, and not a breath
        let f = -d;
        let (look, open, wide) = if b < -1.7 {
            ((0.9 * f, -0.7), 1.0, 1.0)
        } else if b < -1.2 {
            ((0.0, 0.0), 0.62, 1.0)
        } else if b < -0.8 {
            ((0.9 * f, -0.7), 1.0, 1.0)
        } else if b < -0.4 {
            ((0.0, 0.0), 0.62, 1.0)
        } else if b < 0.4 {
            ((f, -0.1), 1.0, 1.3)
        } else if b < 0.9 {
            ((0.8 * f, -1.0), 1.0, 1.1)
        } else if b < 1.45 {
            ((f, -0.1), if b < 1.3 { 1.0 } else { 0.6 }, 1.3)
        } else if b < 2.4 {
            ((0.8 * f, -1.0), 1.0, 1.3)
        } else if b < 3.0 {
            ((f, -0.4), 0.8, 1.0)
        } else if b < 3.35 {
            ((f, 1.0), 1.0, 1.2)
        } else {
            ((0.0, 0.0), 0.62, 1.0)
        };
        let blink = bump(s.on(0.55, 0.7)) + bump(s.on(2.45, 2.6));
        let eyes = Eyes {
            open: pop(s.on(-3.0, -2.7)) * open * (1.0 - blink) * (1.0 - s.on(3.7, 3.85)),
            wide,
            ..Eyes::to(look, you.lid)
        };
        eyes.draw(
            fx,
            up((p.0, p.1 - 0.05), MID + 0.25),
            1.0 + 0.12 * breath,
            0.18 * d * press + wobble,
        );
        // where the shoe lands
        for t in [0.0, 1.0] {
            let u = seg(s.now - t * s.beat, 0.0, 0.35);
            if b >= t && u < 1.0 {
                for i in 0..4 {
                    let a = -PI / 2.0 + d * (0.25 + 0.55 * f64::from(i));
                    let (r0, r1) = (1.3 + 0.4 * eo(u), 1.75 + 0.6 * eo(u));
                    let line = vec![(polar(p, a, r0), 0.12 * (1.0 - u)), (polar(p, a, r1), 0.17 * (1.0 - u))];
                    fx.band(MID + 0.4, line, WHITE, 0.0, true, 1.0);
                }
            }
        }
    } else if let Some(t) = you.gone.filter(|&t| b >= t) {
        stands_alone(fx, s, c, d, t);
    }
    // the neighbours get one too
    for n in neighbours(s, &you) {
        let lands = 0.5 * n.slot as f64;
        if b >= lands && !n.popped {
            let k = pop(s.on(lands, lands + 0.15)) * (1.0 - ei(s.on(3.6, 4.1)));
            sole_print(
                fx,
                up(n.at, MID + 0.25),
                0.95 * k,
                0.5 * rnd2(s.seed, n.i as u64) - 0.35 * d,
            );
        }
    }
    // the mallet: tap, nothing; tap, nothing, and it leans in to listen; one tiny tap
    let touch = (c.0 - d * (KNEE.0 + 0.42), c.1 - KNEE.1 + 0.2);
    let lean = 0.85 * d;
    let foot = Mallet::foot_for(touch, lean);
    let mut m = comes(fx, s, foot, lean - 0.6 * d, -2.45);
    const TAPS: [f64; 3] = [-2.0, -1.0, -0.2];
    if b >= -2.45 {
        let bow = taps(b, &TAPS[..2]).max(eio(s.on(-0.8, -0.5)) * (1.0 - 0.25 * bump(s.on(-0.42, -0.2))));
        let back = eo(s.on(-0.17, 0.15));
        let near = if there { eio(s.on(2.2, 2.85)) } else { 0.0 };
        m.lean = lean - 0.6 * d * (1.0 - bow);
        m.lean = lerp(m.lean, lerp(-0.12, 0.5, near) * d, back);
        m.foot = along(foot, (foot.0 - 0.1 * d + 0.75 * d * near, foot.1 - 0.6), back);
        // on tiptoe
        m.h += 0.9 * bump(s.on(-0.17, 0.15)) + 0.5 * near * bump((2.0 * near).fract());
        m.bend = 0.25 * d * eio(s.on(-0.8, -0.5)) * (1.0 - back) + 0.3 * d * ring(s.since(0.15), 3.0, 0.5);
        if there && b >= 2.98 {
            // and out it goes
            let t = s.since(2.98) / s.beat;
            m.foot = (m.foot.0 - d * 11.0 * t, m.foot.1 - 10.0 * t);
            m.lean -= d * 14.0 * t;
            m.k = 1.0 - s.on(3.75, 3.85);
        } else if !there {
            m = goes(s, m, 2.6, home(s));
        }
    }
    for t in TAPS {
        ting(fx, touch, if d > 0.0 { PI - 0.3 } else { 0.3 }, s.since(t));
    }
    if there {
        let p = (c.0 - 4.1 * d, c.1 - 0.7);
        fx.star(up(p, MID + 0.6), 0.9, GOLD_HI, s.since(3.0), s.seed + 11);
    }
    m.draw(fx);
}

/// Where nobody is left since the beat `gone` there stands the leg. It kicks, once, and falls over.
fn stands_alone(fx: &mut Fx, s: &Strike, c: P, d: f64, gone: f64) {
    let on = |a: f64, b: f64| s.on(gone + a, gone + b);
    let left = 1.0 - ei(s.on(3.5, 4.0));
    if left < 0.05 {
        return;
    }
    let kick = ei(on(1.32, 1.5)) * (1.0 - eio(on(1.62, 1.85)));
    let falls = ei(on(1.7, 2.15));
    let lands = on(0.0, 0.3);
    // its sole on the mat
    let sole = (c.0 + 0.4 * d, c.1 + 1.35);
    let hop = 0.7 * bump(on(1.35, 1.85)) + 0.9 * (1.0 - ei(lands));
    let tilt = 0.12 * ring(s.since(gone + 0.3), 1.6, 0.8);
    let limb = Limb {
        hip: (-0.35, SHIN + 0.9 + 1.55),
        knee: (0.0, SHIN + 0.9),
        shin: -PI / 2.0 + 1.75 * kick + 0.35 * (1.0 - lands),
    };
    let roll = (tilt + (PI / 2.0 - 0.1 * bump(on(2.15, 2.35))) * falls) * d;
    limb.draw(
        fx,
        Place::facing(up((sole.0, sole.1 - hop), MID), roll).scaled(-d * left, left),
        0.2,
    );
    fx.dust(
        (sole.0 + 1.8 * d, sole.1),
        2.0,
        seg(s.since(gone + 2.15), 0.0, 0.45),
        s.seed + 12,
    );
}

// ---- its third ending: smaller and smaller

/// How big each of the dolls is that sit in one another, the last one like an egg in its cup; and the beats on which
/// the one after the other opens.
const DOLLS: [f64; 5] = [1.0, 0.82, 0.67, 0.56, 0.5];
const OPENS: [f64; 4] = [0.0, 0.75, 1.25, 1.75];
/// Its last tap; and when each lid is on again, the smallest one last in this row but first to jump.
const ENOUGH: f64 = 3.0;
/// When the neighbours open, once each.
const THEY: f64 = 2.0;
const SHUTS: [f64; 4] = [3.5, 3.36, 3.24, 3.12];

/// How high over the ball's middle the cut edge of the doll `i` is, and the middle of the doll that sits in it: they
/// lie in one another like bowls, and one looks out.
fn rim(i: usize) -> f64 {
    0.05 * i as f64
}

fn sits(i: usize) -> f64 {
    if i == 0 {
        0.0
    } else {
        rim(i - 1) + 0.17 + 0.2 * DOLLS[i]
    }
}

/// Which side of half a glass is drawn: all of it, or what lies behind the one who sits in it, or before.
#[derive(Clone, Copy, PartialEq)]
enum Part {
    All,
    Behind,
    Before,
}

/// Half of a round glass, `r` big, its cut edge up, turned by `roll`: a bowl. `view` 1 one looks into it, -1 one sees
/// it from outside.
fn half(fx: &mut Fx, at: P3, r: f64, roll: f64, view: f64, glass: Col, part: Part) {
    if r < 0.05 {
        return;
    }
    const FLAT: f64 = 0.4;
    const N: i32 = 14;
    let e = FLAT * view.abs();
    let edge = mix(glass, WHITE, 0.72);
    let glass = mix(glass, INK, 0.16);
    let arc = |from: f64, to: f64, rx: f64, ry: f64| -> Vec<P> {
        (0..=N)
            .map(|i| lerp(from, to, f64::from(i) / f64::from(N)))
            .map(|a| (rx * cos(a), ry * sin(a)))
            .collect()
    };
    let into = view > 0.0;
    let mut t = Tool::new(Place::facing(at, roll).scaled(r, r));
    if part != Part::Before && into {
        t.oval((0.0, 0.0), 1.0, e, edge)
            .flat()
            .oval((0.0, -0.02), 0.87, 0.78 * e, mix(glass, INK, 0.72))
            .flat();
    }
    if part != Part::Behind {
        // its belly, and the cut edge that is nearer to us
        let near = if into { -e } else { e };
        let mut pts = arc(PI, TAU, 1.0, 1.0);
        pts.extend(arc(0.0, PI, 1.0, near));
        t.slab(&pts, glass);
        t.taper(&arc(3.62, 4.25, 0.76, 0.76), 0.06, 0.09, WHITE).flat();
        t.taper(&arc(0.0, PI, 0.96, near), 0.085, 0.085, edge).flat();
    }
    fx.tool(t);
}

/// Smaller and smaller: ting, ting, and the enemy opens like a nesting doll, and in it sits the enemy, smaller, and in
/// that one ... Nothing flies about here: that is what a ball does that is gone.
fn dolls(fx: &mut Fx, s: &Strike) {
    let (b, d, you) = (s.b, s.dir(), you(s));
    let c = you.c;
    fx.no_ring();
    let there = you.stands(s) && you.ball.is_some();
    let left = 1.0 - ei(s.on(3.8, 4.3));
    // the row the lids lie in, below, large to small, where it hides nobody; and the empty ones on the bare mat
    const K: f64 = 0.92;
    let place = |i: usize, x: f64, y: f64| -> P {
        let long = |n: usize| DOLLS[..n].iter().map(|r| 2.0 * K * r + 0.16).sum::<f64>();
        (c.0 + x + long(i) + K * DOLLS[i] - 0.5 * long(4), c.1 + y - K * DOLLS[i])
    };
    let costs = |(x, y): P| {
        let on: Vec<(P, f64)> = (0..4).map(|i| (place(i, x, y), DOLLS[i])).collect();
        hides(s, &you, &on) + 0.12 * x.abs() + 0.2 * (y - 2.5).abs()
    };
    let (x, y) = if there {
        let mut best = (0.0, 2.5);
        for x in [0.0, -0.8, 0.8, -1.6, 1.6, -2.4, 2.4] {
            for y in [2.5, 3.0] {
                if costs((x, y)) < costs(best) - 1e-9 {
                    best = (x, y);
                }
            }
        }
        best
    } else {
        (0.0, 1.75)
    };
    let row = |i: usize| place(i, x, y);
    let over = |i: usize| (c.0, c.1 - rim(i));
    let gone = you.gone.filter(|&t| !there && b >= t);
    if b >= 0.0 && (there || gone.is_some()) {
        // how many are open
        let open = OPENS.iter().filter(|&&t| b >= t).count();
        let shut = SHUTS[1..].iter().filter(|&&t| b >= t).count();
        let now = if there { open.min(4 - shut) } else { 0 };
        if there {
            for (i, size) in DOLLS.iter().enumerate().take(now) {
                let k = size * if i == 0 { left } else { 1.0 };
                half(
                    fx,
                    up(over(i), MID - 0.6 + 0.05 * i as f64),
                    k,
                    0.0,
                    1.0,
                    you.glass,
                    Part::Behind,
                );
            }
            for i in (0..now).rev() {
                let k = DOLLS[i] * if i == 0 { left } else { 1.0 };
                half(
                    fx,
                    up(over(i), MID + 0.45 - 0.05 * i as f64),
                    k,
                    0.0,
                    1.0,
                    you.glass,
                    Part::Before,
                );
            }
            // the one who sits in it: it is the ball itself
            let since = s.since(OPENS[open - 1]);
            let up_ = if b < ENOUGH { pop(seg(since, -0.02, 0.16)) } else { 1.0 };
            let r = lerp(DOLLS[now], 1.0, 1.0 - left);
            let home = lerp(sits(now), 0.0, 1.0 - left);
            let peeks = home - 0.3 * r * (1.0 - up_);
            let clack: f64 = SHUTS.iter().map(|&t| fade(s.since(t), 0.12)).sum();
            if let Some(ball) = you.ball {
                fx.pose(
                    ball,
                    Pose {
                        off: (0.0, -peeks),
                        size: r,
                        squash: -0.18 * clack.min(1.0),
                        way: PI / 2.0,
                        ..Pose::REST
                    },
                );
            }
            let f = -d;
            let (look, wide) = if b < 0.45 {
                ((0.0, 0.0), 1.3)
            } else if b < 1.75 {
                // after the lid
                let i = open - 1;
                if s.on(OPENS[i], OPENS[i] + 0.3) < 1.0 {
                    ((0.0, 0.0), 1.25)
                } else {
                    ((f, -1.0), 1.0)
                }
            } else if b < 2.2 {
                ((0.0, 0.6), 1.15)
            } else if b < 2.6 {
                ((f, -1.0), 1.1)
            } else if b < ENOUGH + 0.1 {
                ((f, 0.6), 1.2)
            } else if b < 3.65 {
                ((0.0, 1.0), 1.2)
            } else {
                ((0.0, 0.0), 1.1)
            };
            let blink = bump(s.on(2.15, 2.27)) + bump(s.on(3.62, 3.74));
            let eyes = Eyes {
                open: (1.0 - blink) * (1.0 - s.on(3.8, 3.9)),
                wide,
                ..Eyes::to(look, you.lid)
            };
            // (the smallest one's eyes are bigger than it is)
            let big = r.max(0.62);
            eyes.draw(fx, up((c.0, c.1 - peeks - 0.1 * r), MID + 0.2), big, 0.0);
        }
        // the lids: off, over and into the row; and at the end back on again, the last one upside down
        for i in 0..4 {
            let (from, to) = (OPENS[i], OPENS[i] + if i == 0 { 0.6 } else { 0.42 });
            let lid_on = over(i);
            // (each by the side it lies on, so that none goes past the face)
            let by = if row(i).0 < c.0 { -1.0 } else { 1.0 };
            if there && b >= from {
                let k = lerp(DOLLS[i], 0.92 * DOLLS[i], s.on(from, to));
                let back = s.on(SHUTS[i] - 0.3, SHUTS[i]);
                if back >= 1.0 && i > 0 {
                    continue;
                }
                let u = 0.16 + 0.84 * s.on(from, to);
                let lies = row(i);
                let (p, roll, view, high) = if back <= 0.0 {
                    let hop = 0.18 * bump(seg(s.since(to), 0.0, 0.16));
                    (
                        (
                            lerp(lid_on.0, lies.0, u * u) + 1.5 * by * bump(u),
                            lerp(lid_on.1, lies.1, ei(u)) - 2.6 * DOLLS[i] * bump(u) - hop,
                        ),
                        -by * PI * (1.0 - eio(u)),
                        2.0 * eio(u) - 1.0,
                        1.5 * bump(u),
                    )
                } else if i == 0 {
                    // (upside down: a bowl on its head)
                    let head = (c.0, c.1 - sits(1) - DOLLS[1] - 0.8);
                    let p = along(lies, head, eio(back));
                    let tips = 0.22 * ring(s.since(SHUTS[0]), 2.2, 0.7) + 0.1 * d;
                    let gone_ = 1.0 - left;
                    (
                        (p.0, p.1 - 1.2 * bump(back) - 0.5 * gone_),
                        d * TAU * eio(back) + tips,
                        1.0,
                        1.5 * bump(back),
                    )
                } else {
                    let p = along(lies, lid_on, eio(back));
                    (
                        (p.0 + 1.3 * by * bump(back), p.1 - 1.0 * bump(back)),
                        -by * PI * eio(back),
                        1.0 - 2.0 * eio(back),
                        1.0 * bump(back),
                    )
                };
                let k = lerp(k, DOLLS[i], back) * if i == 0 { left } else { 1.0 };
                half(fx, up(p, MID + 0.9 + high), k, roll, view, you.glass, Part::All);
            } else if let Some(gone) = gone {
                // four empty halves come down in a row; and the smallest hops into the next, and those into the next
                let lands = gone + 0.55 + 0.13 * i as f64;
                let u = s.on(lands - 0.45, lands);
                if u <= 0.0 {
                    continue;
                }
                let k = 0.92 * DOLLS[i] * (1.0 - ei(s.on(3.6, 4.1)));
                let hop = 0.2 * bump(seg(s.since(lands), 0.0, 0.16));
                let mut p = along(c, row(i), u);
                p.1 -= 2.2 * bump(u) + hop;
                let mut h = MID + 0.9 + bump(u);
                for (n, t) in [1.5, 2.0, 2.5].into_iter().enumerate() {
                    let into = 2 - n;
                    let v = s.on(gone + t - 0.3, gone + t);
                    if i > into && v > 0.0 {
                        let (was, to) = (row(into + 1), row(into));
                        p.0 += (to.0 - was.0) * eio(v);
                        p.1 += (to.1 - was.1 - 0.05) * eio(v) - 1.1 * bump(v);
                        h += 0.6 * bump(v);
                    }
                }
                let sunk = gone + [f64::MAX, 2.5, 2.0, 1.5][i];
                if b >= sunk {
                    half(
                        fx,
                        up(p, MID + 0.6 + 0.02 * i as f64),
                        k,
                        0.0,
                        1.0,
                        you.glass,
                        Part::Behind,
                    );
                    half(
                        fx,
                        up(p, MID + 1.8 - 0.05 * i as f64),
                        k,
                        0.0,
                        1.0,
                        you.glass,
                        Part::Before,
                    );
                } else {
                    half(fx, up(p, h), k, 0.0, 1.0, you.glass, Part::All);
                }
            }
        }
    }
    if there && b < 0.0 {
        // it looks up at the mallet; and there is a seam round its middle
        let seam = eo(s.on(-1.0, -0.85));
        let rattles = 0.05 * ring(s.since(-1.0), 9.0, 0.3);
        if let Some(ball) = you.ball {
            let tapped: f64 = [-3.0, -1.0].iter().map(|&t| fade(s.since(t), 0.2)).sum();
            fx.pose(
                ball,
                Pose {
                    off: (rattles, 0.0),
                    squash: -0.18 * tapped,
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        }
        if seam > 0.0 {
            let mut t = Tool::new(Place::facing(up((c.0 + rattles, c.1), MID + 0.1), 0.0));
            let n = 14;
            let pts: Vec<P> = (0..=n)
                .map(|i| PI + PI * f64::from(i) / f64::from(n) * seam)
                .map(|a| (0.97 * cos(a), 0.3 * sin(a)))
                .collect();
            t.taper(&pts, 0.06, 0.06, mix(you.glass, WHITE, 0.72)).flat();
            fx.tool(t);
        }
        let f = -d;
        let look = if b < -0.8 {
            (f, 0.7)
        } else if b < -0.45 {
            (0.0, -1.0)
        } else {
            (0.0, 0.0)
        };
        let eyes = Eyes {
            open: pop(s.on(-2.8, -2.5)) * (1.0 - bump(s.on(-1.9, -1.75))),
            wide: 1.0 + 0.2 * s.on(-0.8, -0.7),
            ..Eyes::to(look, you.lid)
        };
        eyes.draw(fx, up((c.0 + rattles, c.1 - 0.12), MID + 0.25), 1.0, 0.0);
    }
    // the neighbours look into themselves: their lids hop up, and there sits a smaller one; and shut they are
    for n in neighbours(s, &you) {
        let since = b - THEY;
        let stands = !s.blows.iter().any(|o| o.ball == n.ball && o.popped);
        if (0.0..0.7).contains(&since) && stands {
            let lifts = pop(seg(since, 0.0, 0.2)) * (1.0 - ei(seg(since, 0.45, 0.68)));
            let r = DOLLS[1];
            half(fx, up(n.at, MID - 0.6), 1.0, 0.0, 1.0, n.glass, Part::Behind);
            half(fx, up(n.at, MID + 0.4), 1.0, 0.0, 1.0, n.glass, Part::Before);
            fx.pose(
                n.ball,
                Pose {
                    off: (0.0, -sits(1) * lifts),
                    size: r,
                    ..Pose::REST
                },
            );
            let eyes = Eyes {
                wide: 1.25,
                ..Eyes::to((0.0, 0.0), mix(n.glass, INK, 0.4))
            };
            eyes.draw(fx, up((n.at.0, n.at.1 - sits(1) * lifts - 0.08), MID + 0.2), r, 0.0);
            let lid = (n.at.0 - 0.35 * d * lifts, n.at.1 - 1.25 * lifts);
            half(
                fx,
                up(lid, MID + 0.6),
                1.0,
                PI - 0.4 * d * lifts,
                -1.0,
                n.glass,
                Part::All,
            );
        }
    }
    // the mallet
    let touch = (c.0 - 0.72 * d, c.1 - 0.72);
    let lean = 0.75 * d;
    let foot = Mallet::foot_for(touch, lean);
    let mut m = comes(fx, s, foot, lean - 0.6 * d, -3.15);
    let on = [-3.0, -1.0];
    if b >= -3.15 {
        let last = Mallet::foot_for((c.0 - 0.3 * d, c.1 - sits(4) - 0.25), lean);
        let near = if there { eio(s.on(2.35, 2.8)) } else { 0.0 };
        // it leaps back, and cannot believe it
        let back = eo(s.on(0.02, 0.3)) * (1.0 - near);
        let bow = taps(b, &on).max(0.0) + taps(b, &on).min(0.0) + if there { taps(b, &[ENOUGH]) } else { 0.0 };
        m.foot = along(foot, last, near);
        m.foot.0 -= 1.0 * d * back + 0.9 * d * eo(s.on(3.02, 3.2)) * f64::from(there);
        m.h += 1.0 * bump(s.on(0.02, 0.3));
        m.lean = lean - 0.6 * d * (1.0 - bow) - 0.25 * d * back;
        for t in &OPENS[1..] {
            m.lean -= 0.14 * d * ring(s.since(*t), 2.5, 0.35);
        }
        m.bend = 0.3 * d * ring(s.since(0.3), 3.0, 0.5);
        m = goes(s, m, 3.65, home(s));
    }
    for t in on {
        ting(fx, touch, if d > 0.0 { PI + 0.7 } else { -0.7 }, s.since(t));
    }
    if there {
        let p = (c.0 - 0.3 * d, c.1 - sits(4) - 0.25);
        ting(fx, p, if d > 0.0 { PI + 0.7 } else { -0.7 }, s.since(ENOUGH));
    }
    m.draw(fx);
}

// ---- ONE MORE TAP: a glass giraffe

/// Clear glass, its shaded side, and what lies in its shade.
const ICE: Col = hex(0xd4f2ff);
const ICE_LO: Col = hex(0x8cc4e4);
const ICE_HI: Col = hex(0xf6fdff);

/// The foot it stands on.
const PLINTH: Col = hex(0x4a3a78);

/// How big the giraffe is next to its own numbers.
const GROWN: f64 = 0.86;

/// What the block of glass still is before the first tap, after it and after the second; the giraffe's own page, which
/// looks to the right, its belly in the middle.
const ROUGH: [&[P]; 3] = [
    &[
        (-1.8, -2.6),
        (-2.05, 0.6),
        (-1.6, 3.5),
        (-0.4, 4.35),
        (1.9, 4.45),
        (3.2, 3.6),
        (2.75, 0.8),
        (2.2, -2.6),
    ],
    &[
        (-1.6, -2.6),
        (-1.75, 0.6),
        (-0.7, 1.35),
        (0.1, 3.3),
        (0.9, 4.35),
        (2.3, 4.25),
        (3.2, 3.2),
        (2.5, 2.2),
        (1.95, 0.2),
        (1.7, -2.6),
    ],
    &[
        (-1.35, -2.6),
        (-1.5, 0.5),
        (-0.4, 1.05),
        (0.4, 1.5),
        (1.05, 3.7),
        (1.7, 4.3),
        (3.1, 3.3),
        (2.85, 2.6),
        (2.0, 2.55),
        (1.6, 0.2),
        (1.4, -2.6),
        (0.45, -2.6),
        (0.3, -1.05),
        (-0.45, -1.05),
        (-0.6, -2.6),
    ],
];

/// The four legs of the giraffe: where each leaves the body, and whether it is one of the two on the far side.
const LEGS: [(f64, bool); 4] = [(-0.5, true), (1.0, true), (-0.9, false), (0.62, false)];

/// Its neck leans forward, away from where the blow's number stands: what lies above its shoulders, moved.
fn neck(x: f64, y: f64) -> P {
    let above = (y - 0.9).max(0.0);
    (x + 0.42 * above, y - 0.16 * above)
}

/// A block of glass with the ball in it, as far as it is carved.
fn block(fx: &mut Fx, place: Place, shape: &[P], h: f64) {
    let mut t = Tool::new(Place {
        at: (place.at.0, place.at.1, h),
        ..place
    });
    let k = if shape.len() < 9 { 0.35 } else { 1.0 };
    let shape: Vec<P> = shape.iter().map(|p| along(*p, neck(p.0, p.1), k)).collect();
    t.slab(&shape, ICE).glass(0.62);
    // its facets: the light falls through it aslant
    let n = shape.len();
    let mid = shape
        .iter()
        .fold((0.0, 0.0), |m, p| (m.0 + p.0 / n as f64, m.1 + p.1 / n as f64));
    for i in 0..n {
        let (a, b) = (shape[i], shape[(i + 1) % n]);
        if i % 2 == 0 {
            t.slab(
                &[
                    along(mid, a, 0.96),
                    along(mid, b, 0.96),
                    along(mid, b, 0.62),
                    along(mid, a, 0.7),
                ],
                ICE_HI,
            )
            .flat()
            .glass(0.7);
        }
    }
    t.taper(
        &[along(mid, shape[2], 0.8), along(mid, shape[1], 0.75)],
        0.12,
        0.08,
        WHITE,
    )
    .flat();
    fx.tool(t);
}

/// One leg of the giraffe on its own page, its foot moved by `step`.
fn leg(t: &mut Tool, i: usize, step: f64, lifted: f64) {
    let (x, far) = LEGS[i];
    let col = if far { ICE_LO } else { ICE };
    let foot = (x + step, -2.35 + lifted);
    let knee = (x + 0.55 * step + 0.08, -1.45 + 0.5 * lifted);
    t.taper(&[(x, -0.45), knee, foot], 0.21, 0.13, col).bar(
        foot.0 - 0.17,
        foot.1 - 0.24,
        foot.0 + 0.2,
        foot.1 + 0.04,
        ICE_LO,
    );
    if !far {
        t.taper(&[(x - 0.06, -0.8), (knee.0 - 0.06, knee.1)], 0.05, 0.04, WHITE)
            .flat();
    }
}

/// The giraffe at `place`: clear glass, its spots in the colour of the ball that is its belly. `look` is where its eye
/// looks (forward, up), `wide` how wide it is.
fn giraffe(fx: &mut Fx, place: Place, spots: Col, look: P, wide: f64) {
    let mut t = Tool::new(place);
    // the tail
    t.taper(&[(-1.05, 0.4), (-1.5, 0.15), (-1.62, -0.55)], 0.1, 0.07, ICE)
        .oval((-1.64, -0.78), 0.16, 0.26, spots);
    for i in 0..4 {
        leg(&mut t, i, 0.0, 0.0);
    }
    // the horns and the far ear, then the neck up out of the shoulders
    for (x, y) in [(1.62, 4.12), (1.98, 4.16)] {
        t.rod(neck(x + 0.05, 3.6), neck(x, y), 0.08, ICE)
            .dot(neck(x, y), 0.15, spots);
    }
    for i in 0..6 {
        let u = f64::from(i) / 5.0;
        t.dot(neck(lerp(0.3, 1.25, u), lerp(1.15, 3.35, u)), 0.17, spots);
    }
    let on_neck = |pts: &[P]| -> Vec<P> { pts.iter().map(|p| neck(p.0, p.1)).collect() };
    t.slab(
        &round(
            &on_neck(&[
                (-1.3, -0.3),
                (-1.2, 0.45),
                (-0.5, 0.85),
                (0.3, 1.25),
                (0.75, 1.95),
                (1.1, 2.9),
                (1.35, 3.55),
                (1.8, 3.72),
                (1.95, 3.1),
                (1.72, 2.2),
                (1.55, 1.2),
                (1.45, 0.2),
                (1.05, -0.75),
                (0.0, -1.02),
                (-1.0, -0.85),
            ]),
            4,
        ),
        ICE,
    );
    t.slab(&on_neck(&[(1.4, 3.55), (0.72, 3.95), (0.95, 3.45)]), ICE);
    t.slab(
        &round(
            &on_neck(&[
                (1.35, 3.25),
                (1.5, 3.7),
                (2.0, 3.8),
                (2.55, 3.45),
                (3.05, 3.12),
                (3.08, 2.78),
                (2.65, 2.68),
                (2.1, 2.9),
            ]),
            4,
        ),
        ICE,
    );
    // its spots, as only a giraffe has them
    let spot = |t: &mut Tool, x: f64, y: f64, r: f64, n: u64| {
        let pts: Vec<P> = (0..5u64)
            .map(|i| {
                polar(
                    neck(x, y),
                    (i as f64 + 0.4 * rnd(77, 5 * n + i)) * TAU / 5.0,
                    r * (0.8 + 0.4 * rnd(78, 5 * n + i)),
                )
            })
            .collect();
        t.slab(&pts, spots).flat();
    };
    for (n, (x, y, r)) in [
        (0.62, 1.42, 0.21),
        (1.12, 1.5, 0.24),
        (0.98, 2.05, 0.2),
        (1.42, 2.15, 0.19),
        (1.24, 2.7, 0.2),
        (1.62, 2.82, 0.17),
        (1.5, 3.25, 0.14),
        (-1.02, 0.1, 0.2),
        (1.22, 0.55, 0.19),
        (-0.8, -0.62, 0.16),
        (0.9, -0.62, 0.17),
    ]
    .into_iter()
    .enumerate()
    {
        spot(&mut t, x, y, r, n as u64);
    }
    // the light down its neck and its back, its nostril and its smile
    t.taper(&on_neck(&[(0.98, 2.65), (0.72, 1.98)]), 0.06, 0.08, WHITE)
        .flat()
        .dot(neck(2.88, 3.05), 0.06, INK)
        .flat()
        .taper(
            &smooth(&on_neck(&[(2.95, 2.86), (2.6, 2.84), (2.3, 3.0)]), 3),
            0.045,
            0.045,
            INK,
        )
        .flat();
    // one big eye with its lashes
    let e = neck(1.92, 3.4);
    let r = 0.27 * wide;
    t.oval(e, r, 1.1 * r, WHITE)
        .dot((e.0 + 0.11 * look.0, e.1 + 0.13 * look.1), 0.13, INK)
        .flat()
        .taper(
            &[
                (e.0 - 0.3, e.1 + 0.2),
                (e.0 - 0.05, e.1 + 0.33),
                (e.0 + 0.22, e.1 + 0.28),
            ],
            0.06,
            0.05,
            INK,
        )
        .flat();
    fx.tool(t);
}

/// The top of its head, broken off over the eyes: two little horns with a knob in the colour `spots`, and an ear at
/// each side. `at` is where its broken edge is.
fn head_top(fx: &mut Fx, at: P3, roll: f64, k: f64, spots: Col) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    for side in [-1.0, 1.0] {
        let on = |pts: &[P]| -> Vec<P> { pts.iter().map(|&(x, y)| (side * x, y)).collect() };
        // an ear, a leaf that hangs a little; and a horn
        t.slab(
            &round(
                &on(&[
                    (0.55, 0.3),
                    (1.05, 0.62),
                    (1.65, 0.3),
                    (1.8, -0.08),
                    (1.3, -0.08),
                    (0.75, 0.0),
                ]),
                3,
            ),
            ICE,
        )
        .slab(
            &round(&on(&[(0.95, 0.27), (1.2, 0.38), (1.52, 0.12), (1.2, 0.08)]), 3),
            ICE_LO,
        )
        .flat()
        .taper(&on(&[(0.3, 0.45), (0.4, 1.3)]), 0.21, 0.16, ICE)
        .dot((side * 0.42, 1.5), 0.32, spots);
    }
    t.slab(
        &[
            (-0.82, -0.02),
            (-0.76, 0.42),
            (-0.4, 0.78),
            (0.4, 0.78),
            (0.76, 0.42),
            (0.82, -0.02),
            (0.45, 0.1),
            (0.1, -0.08),
            (-0.3, 0.1),
        ],
        ICE,
    )
    .slab(&[(-0.3, 0.3), (-0.12, 0.6), (0.2, 0.52), (0.16, 0.24)], spots)
    .flat()
    .slab(&[(0.38, 0.3), (0.42, 0.55), (0.64, 0.38)], spots)
    .flat()
    .slab(&[(-0.68, 0.22), (-0.56, 0.44), (-0.42, 0.26)], spots)
    .flat();
    fx.tool(t);
}

/// A splinter of glass, about `r` round, no two alike.
fn splinter(fx: &mut Fx, at: P3, roll: f64, r: f64, col: Col, n: u64) {
    if r < 0.04 {
        return;
    }
    let pts: Vec<P> = (0..4u64)
        .map(|i| {
            let a = (i as f64 + 0.5 * rnd(n, i)) * TAU / 4.0;
            polar((0.0, 0.0), a, r * (0.6 + 0.8 * rnd(n, 9 + i)))
        })
        .collect();
    let mut t = Tool::new(Place::facing(at, roll));
    t.slab(&pts, col)
        .taper(
            &[along(pts[0], pts[1], 0.3), along(pts[0], pts[2], 0.4)],
            0.05,
            0.03,
            WHITE,
        )
        .flat();
    fx.tool(t);
}

/// A glint on something splendid: four points of light.
fn glint(fx: &mut Fx, at: P, r: f64, age: f64) {
    let u = seg(age, 0.0, 0.55);
    let k = r * bump(u);
    if k < 0.08 {
        return;
    }
    let pts: Vec<P> = (0..8)
        .map(|i| {
            polar(
                (0.0, 0.0),
                f64::from(i) * PI / 4.0,
                if i % 2 == 0 { k } else { 0.24 * k },
            )
        })
        .collect();
    let mut t = Tool::new(Place::facing(up(at, MID + 1.4), 0.6 * u));
    t.slab(&pts, WHITE).flat();
    fx.tool(t);
}

/// A crack through the points `pts` of a thing at the height `h`, `w` wide: black, with a white lip.
fn split(fx: &mut Fx, h: f64, pts: &[P], w: f64) {
    let n = (pts.len().max(2) - 1) as f64;
    let at = |k: f64, by: f64| -> Vec<(P, f64)> {
        (pts.iter().enumerate())
            .map(|(i, p)| ((p.0 + by, p.1 + by), k * (1.0 - 0.6 * i as f64 / n)))
            .collect()
    };
    fx.band(h, at(1.7 * w, 0.0), WHITE, 0.0, false, 1.0);
    fx.band(h, at(w, 0.0), INK, 0.0, false, 1.0);
}

/// The beats of its taps on the block; it falls down at [`FALLS`].
const CARVES: [f64; 3] = [-3.0, -2.5, -2.0];
const FALLS: f64 = 0.5;

/// Which way the mallet looks that carves, and the giraffe looks back: from the shooter's side, for on the other one
/// the blow's number stands over its neck; but not where its head would be right behind another ball.
fn faces(s: &Strike, you: &You) -> f64 {
    let hidden = |d: f64| {
        let on = |x: f64, y: f64| {
            let p = neck(x, y);
            (you.c.0 - d * (0.3 + GROWN * p.0), you.c.1 - GROWN * p.1)
        };
        hides(
            s,
            you,
            &[(on(2.3, 3.2), 0.8), (on(1.5, 2.5), 0.45), (on(1.1, 1.8), 0.5)],
        )
    };
    let d = s.dir();
    if hidden(d) > hidden(-d) + 1.0 { -d } else { d }
}

/// ONE MORE TAP: it carves a giraffe out of a block of glass, and cannot leave it alone.
fn one_more_tap(fx: &mut Fx, s: &Strike) {
    let (b, you) = (s.b, you(s));
    let d = faces(s, &you);
    let c = you.c;
    fx.no_ring();
    // the giraffe looks at the mallet; its own points on the page
    let shakes = 0.05 * ring(s.since(-2.0), 7.0, 0.3);
    let place = Place::facing(up((c.0 - 0.3 * d, c.1 + 0.05), LOW), 0.0).scaled(-d * GROWN, GROWN);
    let on = |x: f64, y: f64| place.point(neck(x, y));
    let whole = b < FALLS;
    if (-3.0..FALLS + 0.06).contains(&b) {
        // (clear glass is not seen on a cream card: it stands on a dark foot of its own, as such things do)
        if let Some(ball) = you.ball.filter(|_| b < 0.0 || you.gone != Some(0.0) || you.stands(s)) {
            fx.no_mat(ball);
        }
        let mut t = Tool::new(Place {
            at: (place.at.0, place.at.1, 0.3),
            ..place
        });
        t.bar(-1.75, -2.75, 1.95, -2.3, PLINTH)
            .bar(-1.55, -2.42, 1.75, -2.3, mix(PLINTH, WHITE, 0.45))
            .flat();
        fx.tool(t);
    }
    let ball = you.ball.filter(|_| you.stands(s));
    if b >= -3.95 && whole {
        if b < -2.0 {
            // down comes the block, and at every tap there is less of it
            let falls = s.on(-3.95, -3.4);
            let i = CARVES.iter().filter(|&&t| b >= t).count().min(2);
            let h = MID + 0.2 + 0.6 * HIGH * (1.0 - ei(falls));
            // (it grows as it comes: a pane this pale, all at once, would be a flash)
            let k = lerp(0.12, 1.0, eio(seg(falls, 0.0, 0.8)));
            block(fx, place.scaled(k, k), ROUGH[i], h);
            thud(fx, (c.0, c.1 + 2.0), 2.4, s.since(-3.4), s.seed);
        } else {
            let look = if b < -1.6 {
                (0.8, 0.0)
            } else if b < 0.0 {
                (-0.9, -0.9)
            } else {
                (-0.3, -1.0)
            };
            let wide = if b >= 0.0 { 1.35 } else { 1.0 };
            giraffe(
                fx,
                Place {
                    at: (place.at.0 + shakes, place.at.1, LOW),
                    ..place
                },
                you.glass,
                look,
                wide,
            );
            for (x, y, t) in [(-1.0, 0.75, -1.8), (1.2, 0.5, -1.3)] {
                glint(fx, on(x, y), 0.8, s.since(t));
            }
        }
    }
    // the ball: the belly of it; and then small, in the middle of the crumbs
    if let Some(ball) = ball {
        let small = 0.7;
        let inside = pop(s.on(-3.4, -3.2));
        let out = s.on(3.6, 4.2);
        let sits = fade(s.since(FALLS + 0.35), 0.3);
        fx.pose(
            ball,
            Pose {
                size: lerp(1.0, small, inside * (1.0 - out)),
                squash: -0.2 * sits,
                way: PI / 2.0,
                off: (
                    0.05 * sin(s.t * 60.0) * f64::from((0.0..FALLS).contains(&b)),
                    0.05 * inside * (1.0 - out),
                ),
                ..Pose::REST
            },
        );
    }
    if (-2.0..FALLS).contains(&b) && ball.is_some() {
        // the glass over it
        let mut t = Tool::new(Place::facing(up((c.0, c.1 + 0.1), MID + 0.1), 0.0));
        t.oval((0.0, 0.05), 0.72, 0.72, ICE).flat().glass(0.2);
        fx.tool(t);
    }
    // the chips that fly at every tap
    let hits = [(2.45, 0.9), (2.2, 1.9), (1.75, 2.6)];
    for (i, &t) in CARVES.iter().enumerate() {
        let p = on(hits[i].0, hits[i].1);
        let (life, n) = if i == 2 { (0.4, 6) } else { (0.7, 9) };
        fx.chips(
            up(p, MID + 1.0),
            Some(home(s)),
            s.since(t),
            life,
            n,
            8.0,
            ICE,
            s.seed + i as u64,
        );
    }
    // ting: the crack, right down the neck
    if b >= 0.0 && whole {
        let line: Vec<P> = [
            (1.78, 2.75),
            (1.25, 2.5),
            (1.6, 2.1),
            (0.95, 1.75),
            (1.4, 1.3),
            (0.55, 0.95),
            (0.85, 0.35),
            (0.1, 0.2),
            (0.35, -0.4),
        ]
        .into_iter()
        .map(|(x, y)| on(x, y))
        .collect();
        split(fx, MID + 0.4, &line, 0.13);
        for (p, q) in [
            ((1.6, 2.1), (2.0, 1.75)),
            ((0.95, 1.75), (0.5, 1.85)),
            ((0.55, 0.95), (0.0, 1.0)),
        ] {
            split(fx, MID + 0.4, &[on(p.0, p.1), on(q.0, q.1)], 0.09);
        }
    }
    if b >= FALLS {
        comes_down(fx, s, &you, place);
    }
    // what it puts back, on the wrong head: the top of the giraffe's, with both its little horns and its ears
    let done = 1.0 - ei(s.on(3.7, 4.2));
    let (low, brow) = ((c.0 - 2.0 * d, c.1 + 0.7), (c.0, c.1 - 0.78));
    let lifts = eio(s.on(1.45, 1.95));
    // (and it slips a little)
    let slips = pop(s.on(3.0, 3.25));
    let way_up = curve(low, (c.0 - 2.1 * d, c.1 - 1.8), brow, 12);
    let at = along_path(&way_up, lifts).0;
    if b > 1.1 && ball.is_some() {
        let at = (at.0 + 0.16 * d * slips, at.1 + 0.12 * slips);
        head_top(
            fx,
            up(at, MID + 0.6),
            d * (0.3 * slips - 0.7 * (1.0 - lifts)),
            pop(s.on(1.1, 1.3)) * done,
            you.glass,
        );
    }
    if let (Some(_), true) = (ball, b > 0.95) {
        let blinks = bump(s.on(1.3, 1.42)) + bump(s.on(2.55, 2.67)) + bump(s.on(2.72, 2.84));
        let open = pop(s.on(0.95, 1.15)) * (1.0 - blinks);
        let look = if b < 1.6 {
            (-0.8 * d, 0.0)
        } else if b < 2.25 {
            (-0.1 * d, 1.0)
        } else if b < 2.6 {
            // is that all?
            (-0.95 * d, 0.1)
        } else if b < 3.05 {
            (0.0, 0.0)
        } else if b < 3.4 {
            (0.3 * d, 1.0)
        } else {
            (0.0, 0.0)
        };
        let eyes = Eyes {
            open: if b < 3.4 { open } else { 0.55 } * done,
            ..Eyes::to(look, you.lid)
        };
        eyes.draw(fx, up((c.0, c.1 + 0.05), MID + 0.3), 0.8, 0.0);
    }
    // the mallet
    let touch = |i: usize| on(hits[i].0 - 0.35, hits[i].1);
    let neck = on(2.2, 1.7);
    let lean = 0.62 * d;
    let foot = |p: P| Mallet::foot_for(p, lean);
    let mut m = comes(fx, s, foot(touch(0)), lean - 0.6 * d, -3.3);
    if b >= -3.3 {
        let i = CARVES.iter().filter(|&&t| b > t + 0.12).count();
        let before = foot(if i == 0 { touch(0) } else { touch(i - 1) });
        let next = if i < 3 { foot(touch(i)) } else { foot(neck) };
        let step = if i == 0 || i > 2 {
            1.0
        } else {
            eio(s.on(CARVES[i - 1] + 0.12, CARVES[i] - 0.1))
        };
        let tap = taps(b, &[-3.0, -2.5, -2.0, 0.0]);
        // it steps back to look at it: a little to one side, a little to the other
        let steps = eio(s.on(-1.8, -1.5)) * (1.0 - eio(s.on(-0.75, -0.35)));
        let tilts = 0.2 * sin(TAU * s.on(-1.5, -0.8)) * steps;
        m.foot = along(before, next, step);
        m.foot.0 -= 1.3 * d * steps;
        m.lean = lean - 0.6 * d * (1.0 - tap) - 0.35 * d * steps + tilts;
        m.bend = 0.2 * d * eio(s.on(-0.5, -0.2)) * (1.0 - s.on(0.0, 0.2));
        if b > 0.0 {
            // well, that was that; and it brings a splinter back
            let away = eo(s.on(0.45, 0.75)) * (1.0 - eio(s.on(1.0, 1.4)));
            m.foot.0 -= 0.9 * d * away;
            if b > 1.0 && ball.is_some() {
                let push = Mallet::foot_for((at.0 - 0.55 * d, at.1 + 0.15), 0.5 * d);
                let with = eio(s.on(1.0, 1.4));
                let lets = eio(s.on(2.05, 2.4));
                m.lean = lerp(m.lean, 0.5 * d, with);
                m.foot = along(m.foot, push, with);
                if b > 1.95 {
                    m.foot = Mallet::foot_for((brow.0 - 0.55 * d, brow.1 + 0.15), 0.5 * d);
                    m.foot.0 -= 1.5 * d * lets;
                    m.lean = lerp(0.5, -0.05, lets) * d;
                }
            }
        }
        m = goes(s, m, 3.6, home(s));
    }
    for (i, &t) in CARVES.iter().enumerate() {
        ting(fx, touch(i), if d > 0.0 { PI + 0.6 } else { -0.6 }, s.since(t));
    }
    ting(fx, neck, if d > 0.0 { PI + 0.6 } else { -0.6 }, s.now);
    m.draw(fx);
}

/// All of it comes down: crumbs, straight down, and there they lie round the ball. Where the ball is gone the four legs
/// still stand; and then they walk off.
fn comes_down(fx: &mut Fx, s: &Strike, you: &You, place: Place) {
    let c = you.c;
    let left = 1.0 - ei(s.on(3.6, 4.2));
    let since = s.since(FALLS);
    // where the glass was: up the neck, the head, the body, the tail
    const N: u64 = 34;
    for i in 0..N {
        let r = |k: u64| rnd(s.seed + 40, 10 * i + k);
        let was = if i < 11 {
            (
                lerp(0.7, 1.7, i as f64 / 10.0) + 0.3 * (r(1) - 0.5),
                lerp(1.2, 3.5, i as f64 / 10.0),
            )
        } else if i < 16 {
            (1.6 + 1.3 * r(1), 2.9 + 0.8 * r(2))
        } else {
            (2.6 * r(1) - 1.3, 2.0 * r(2) - 1.0)
        };
        let p = place.point(neck(was.0, was.1));
        let pile = 2.1 * (2.0 * r(3) - 1.0);
        let to = (c.0 + pile, c.1 + 0.9 + 0.75 * r(4));
        let t = seg(since, 0.04 * r(5), 0.18 + 0.025 * (was.1 + 1.0).max(0.0));
        let hop = 0.3 * bump(seg(since, 0.22 + 0.03 * was.1, 0.4 + 0.03 * was.1));
        let at = (lerp(p.0, to.0, t), lerp(p.1, to.1, t * t) - hop);
        let front = to.1 > c.1 + 0.95;
        let h = if t < 1.0 || front { MID + 0.25 + 0.4 * hop } else { LOW };
        let col = if i % 4 == 0 {
            you.glass
        } else if i % 3 == 0 {
            ICE_LO
        } else {
            ICE
        };
        splinter(
            fx,
            up(at, h),
            5.0 * r(6) * t + TAU * r(7),
            (0.2 + 0.2 * r(8)) * left,
            col,
            s.seed + i,
        );
    }
    fx.dust((c.0, c.1 + 1.2), 2.3, seg(since, 0.1, 0.5), s.seed + 60);
    if you.gone != Some(0.0) {
        return;
    }
    // four legs, and nobody on them
    let goes = s.on(1.5, 3.4);
    let left = 1.0 - ei(s.on(3.0, 3.5));
    if left < 0.05 {
        return;
    }
    let at = (c.0 + 4.2 * faces(s, you) * goes, c.1, MID + 0.3);
    // (they turn round first: away from the mallet)
    let turned = if s.b < 1.5 { 1.0 } else { -1.0 };
    let place = Place { at, ..place }.scaled(turned * left, left);
    let mut t = Tool::new(place);
    for (i, &(x, _)) in LEGS.iter().enumerate() {
        let a = TAU * (3.5 * goes) + if i == 0 || i == 3 { 0.0 } else { PI };
        let walks = f64::from(goes > 0.0 && goes < 1.0);
        leg(&mut t, i, 0.4 * sin(a) * walks, 0.3 * cos(a).max(0.0) * walks);
        // where they broke off
        t.slab(
            &[
                (x - 0.24, -0.75),
                (x - 0.2, -0.2),
                (x - 0.05, -0.4),
                (x + 0.1, -0.05),
                (x + 0.24, -0.75),
            ],
            ICE,
        );
    }
    fx.tool(t);
}

/// What it leaves: crumbs of glass trodden into the page, and hoof prints where legs have walked off.
fn crumbs(fx: &mut Fx, s: &Strike) {
    let you = you(s);
    if s.b < 1.0 || !fx.seen(you.c, 8.0) {
        return;
    }
    let mut pen = fx.paper();
    for i in 0..11u64 {
        let r = |k: u64| rnd(s.seed + 90, 7 * i + k);
        let p = (you.c.0 + 4.4 * (r(0) - 0.5), you.c.1 + 1.75 + 0.8 * r(1));
        let turn = TAU * r(2);
        let tri = |k: f64| {
            [
                polar(p, turn, k),
                polar(p, turn + 2.0, 0.8 * k),
                polar(p, turn + 4.0, 0.6 * k),
            ]
        };
        let k = 0.2 + 0.16 * r(3);
        pen.poly(&tri(k + 0.08), INK, 0.9)
            .poly(&tri(k), if i % 4 == 0 { you.glass } else { ICE }, 1.0);
    }
    if you.gone == Some(0.0) {
        for i in 0..6 {
            let u = f64::from(i);
            if s.b < 1.6 + 0.3 * u {
                break;
            }
            let p = (
                you.c.0 + faces(s, &you) * (1.4 + 0.75 * u),
                you.c.1 + if i % 2 == 0 { 2.05 } else { 1.7 },
            );
            fx.paper().oval((p.0, p.1 - 0.07), 0.2, 0.08, 0.0, ICE_LO, 0.9).oval(
                (p.0, p.1 + 0.07),
                0.2,
                0.08,
                0.0,
                ICE_LO,
                0.9,
            );
        }
    }
}

// ---- TOWN HALL: the enemy is the bell between two wooden clock men

const NAVY: Col = hex(0x2a2450);
const RED: Col = hex(0xe23a3a);
const FACE: Col = hex(0xffdfba);
const CHEEK: Col = hex(0xf2564e);
const WOOD: Col = hex(0xf0cf96);

/// How far from the bell the two stand, how far out their doors are, how far under its middle the rail runs, and how
/// long the arm with the mallet is.
const STANDS: f64 = 3.25;
const DOORS: f64 = 4.95;
const RAIL: f64 = 2.0;
const ARM: f64 = 1.8;

/// A painted wooden man on his peg, `at` his feet. Lengths are balls; he looks to the right, or to the left with
/// `flip`.
#[derive(Clone, Copy)]
struct Man {
    at: P3,
    flip: bool,
    /// How wide he is seen as he turns out of his door: 0 edge-on to 1.
    turned: f64,
    /// How far he has fallen over backwards, radians.
    fallen: f64,
    /// Where his mallet points: 0 straight at the bell, above 0 up (radians); and how long its stick is run out.
    arm: f64,
    reach: f64,
    /// His head: tipped back (radians), and where it looks: -1 away from the bell, 0 at us, 1 at the bell.
    nod: f64,
    look: f64,
    /// How far his eyes are open.
    open: f64,
    coat: Col,
}

impl Man {
    fn place(&self) -> Place {
        let f = if self.flip { -1.0 } else { 1.0 };
        Place::facing(self.at, -f * self.fallen).scaled(f * self.turned.max(0.08), 1.0)
    }

    /// The middle of his mallet's head, on his own page.
    fn mallet(&self) -> P {
        (0.3 + self.reach * cos(self.arm), 1.85 + self.reach * sin(self.arm))
    }

    fn draw(&self, fx: &mut Fx) {
        let mut t = Tool::new(self.place());
        t.oval((0.0, 0.02), 0.8, 0.22, WOOD);
        for x in [-0.27, 0.27] {
            t.bar(x - 0.2, 0.1, x + 0.2, 0.9, NAVY);
        }
        // his coat: a skirt that stands off, a belt, gold buttons
        t.slab(&[(-0.82, 0.72), (0.82, 0.72), (0.56, 2.05), (-0.56, 2.05)], self.coat)
            .bar(-0.72, 1.12, 0.72, 1.32, CREAM)
            .flat()
            .bar(-0.14, 1.06, 0.14, 1.38, GOLD)
            .flat()
            .dot((0.0, 1.62), 0.1, GOLD)
            .flat()
            .dot((0.0, 1.88), 0.1, GOLD)
            .flat();
        // his head: round, two red cheeks, a moustache, a tall black hat
        let (c, a) = ((0.0, 2.45), self.nod);
        let on = |x: f64, y: f64| {
            (
                c.0 + x * cos(a) - y * sin(a),
                c.1 - 0.4 + x * sin(a) + (y + 0.4) * cos(a),
            )
        };
        t.dot(on(0.0, 0.0), 0.62, FACE);
        let to = 0.2 * self.look;
        for x in [-0.36, 0.36] {
            t.dot(on(x + to, -0.16), 0.17, CHEEK).flat();
        }
        t.taper(
            &[on(to - 0.24, -0.26), on(to, -0.17), on(to + 0.24, -0.26)],
            0.075,
            0.075,
            NAVY,
        )
        .flat();
        for x in [-0.2, 0.2] {
            let e = on(x + to, 0.12);
            t.oval(e, 0.16, 0.19 * self.open.max(0.12), WHITE).flat();
            t.dot((e.0 + 0.06 * self.look, e.1), 0.085 * (0.4 + 0.6 * self.open), INK)
                .flat();
        }
        t.slab(&[on(-0.52, 0.42), on(0.52, 0.42), on(0.6, 1.35), on(-0.6, 1.35)], NAVY)
            .slab(
                &[on(-0.72, 0.32), on(0.72, 0.32), on(0.72, 0.47), on(-0.72, 0.47)],
                NAVY,
            )
            .slab(&[on(-0.53, 0.52), on(0.53, 0.52), on(0.55, 0.7), on(-0.55, 0.7)], GOLD)
            .flat();
        // no hands: the mallet grows out of his sleeve
        let (m, sh) = (self.mallet(), (0.3, 1.85));
        let (ca, sa) = (cos(self.arm), sin(self.arm));
        let out = |u: f64| (sh.0 + u * ca, sh.1 + u * sa);
        t.taper(&[out(0.4), out(self.reach)], 0.12, 0.12, WOOD)
            .taper(&[sh, out(0.85)], 0.3, 0.26, self.coat)
            .taper(&[out(0.78), out(0.92)], 0.29, 0.29, GOLD);
        let head = |x: f64, y: f64| (m.0 + x * ca - y * sa, m.1 + x * sa + y * ca);
        t.slab(
            &[head(-0.4, -0.62), head(0.4, -0.62), head(0.4, 0.62), head(-0.4, 0.62)],
            CREAM,
        );
        for y in [-0.42, 0.42] {
            t.slab(
                &[
                    head(-0.4, y - 0.1),
                    head(0.4, y - 0.1),
                    head(0.4, y + 0.1),
                    head(-0.4, y + 0.1),
                ],
                self.coat,
            )
            .flat();
        }
        fx.tool(t);
    }
}

/// One of the two doors, `up_` how far it has risen out of the page, `open` how far its two leaves stand open.
fn door(fx: &mut Fx, at: P, up_: f64, open: f64, col: Col) {
    if up_ < 0.05 {
        return;
    }
    let arch = |r: f64, foot: f64, high: f64| -> Vec<P> {
        let mut pts: Vec<P> = vec![(-r, foot)];
        pts.extend((0..=10).map(|i| {
            let a = PI * (1.0 - f64::from(i) / 10.0);
            (r * cos(a), high + r * sin(a))
        }));
        pts.push((r, foot));
        pts
    };
    let mut t = Tool::new(Place::facing(up(at, 0.35), 0.0).scaled(1.0, up_));
    t.slab(&arch(1.25, -0.1, 2.35), GOLD)
        .slab(&arch(0.98, 0.0, 2.35), hex(0x1c1430))
        .flat();
    // its two leaves
    let w = 0.98 * (1.0 - 0.82 * open);
    for x in [-1.0, 1.0] {
        let edge = x * 0.98;
        let to = x * (0.98 - w);
        t.slab(&[(edge, 0.0), (to, 0.0), (to, 3.25 - 0.55 * open), (edge, 2.45)], col);
        if open < 0.5 {
            t.dot((to + 0.18 * x, 1.4), 0.1, GOLD).flat();
        }
    }
    fx.tool(t);
}

/// The skirt of a bell that the ball wears, its rim's swing `roll`; and its clapper.
fn bell_skirt(fx: &mut Fx, at: P, roll: f64, k: f64, squeezed: f64) {
    if k < 0.05 {
        return;
    }
    let lay = |h: f64| Place::facing(up(at, h), roll).scaled(k * (1.0 - squeezed), k);
    let mut t = Tool::new(lay(MID - 0.2));
    t.dot((-1.1 * roll, -1.95), 0.34, GOLD_LO);
    fx.tool(t);
    let mut t = Tool::new(lay(MID + 0.15));
    let side = [(1.04, 0.25), (1.08, -0.35), (1.22, -0.85), (1.5, -1.2), (1.9, -1.42)];
    let mut pts: Vec<P> = side.iter().map(|&(x, y)| (-x, y)).collect();
    pts.extend([(-1.9, -1.72), (1.9, -1.72)]);
    pts.extend(side.iter().rev());
    pts.extend([(0.6, -0.12), (0.0, -0.26), (-0.6, -0.12)]);
    t.slab(&pts, GOLD)
        .metal()
        .taper(&[(-1.05, -0.62), (0.0, -0.78), (1.05, -0.62)], 0.07, 0.07, GOLD_LO)
        .flat()
        .bar(-1.9, -1.72, 1.9, -1.45, GOLD_HI)
        .taper(&[(-0.82, -0.05), (-0.9, -0.5), (-1.12, -1.05)], 0.07, 0.1, WHITE)
        .flat();
    fx.tool(t);
}

/// How far a man's mallet is swung at the beat `b` who strikes on the beats `on`: 0 raised to 1 on the bell. He is a
/// machine: he goes back by jerks, a tick each.
fn strokes(b: f64, on: &[f64]) -> f64 {
    let mut v: f64 = 0.0;
    for &t in on {
        v = v.max(if b < t {
            ei(seg(b, t - 0.22, t))
        } else {
            let ticks = [0.35, 0.55, 0.75];
            1.0 - ticks.iter().map(|&k| eo(seg(b, t + k, t + k + 0.1))).sum::<f64>() / 3.0
        });
    }
    v
}

/// TOWN HALL: dong, dong, the wrong one, and then both.
fn town_hall(fx: &mut Fx, s: &Strike) {
    let (b, d, you) = (s.b, s.dir(), you(s));
    let c = you.c;
    fx.no_ring();
    fx.no_launch();
    // when it is gone, if it goes
    let mine = |q: &&Blow| Some(q.ball) == you.ball;
    let gone = (s.blows.iter().filter(mine).find(|q| q.popped)).map_or(99.0, |q| 0.5 * q.slot as f64);
    let there = you.stands(s) && you.ball.is_some();
    // the shooter keeps the time
    let tick: f64 = [-3.0, -2.0, -1.0].iter().map(|&t| fade(s.since(t), 0.2)).sum();
    fx.pose(
        s.who,
        Pose {
            squash: -0.18 * tick,
            way: PI / 2.0,
            roll: 9.0 * tick * if (-2.5..-1.5).contains(&b) { -1.0 } else { 1.0 },
            ..Pose::REST
        },
    );
    for t in [-3.0, -2.0, -1.0] {
        ting(fx, (s.me.0, s.me.1 - 0.9), -PI / 2.0, s.since(t));
    }
    // the rail and the two doors
    let up_ = pop(s.on(-3.9, -3.4)) * (1.0 - ei(s.on(3.9, 4.3)));
    let y = c.1 + RAIL;
    let coats = [CYAN, RED];
    if up_ > 0.05 {
        let mut t = Tool::new(Place::facing(up((c.0, y), 0.2), 0.0).scaled(up_, up_));
        t.bar(-DOORS - 1.3, -0.42, DOORS + 1.3, 0.0, CREAM)
            .bar(-DOORS - 1.3, -0.42, DOORS + 1.3, -0.28, CREAM_LO)
            .flat();
        fx.tool(t);
        for (i, x) in [-d, d].into_iter().enumerate() {
            let open = pop(s.on(-3.0, -2.6));
            door(fx, (c.0 + x * DOORS, y), up_, open, coats[i]);
        }
    }
    // the bell: it hangs, it is struck, it swings; it ducks from under the third blow
    let dongs = [(0.0, d), (1.0, -d)];
    let mut swing: f64 = 0.0;
    for (t, way) in dongs {
        if t <= gone {
            swing += way * 0.42 * ring(s.since(t), 1.0 / (1.6 * s.beat), 1.7 * s.beat);
        }
    }
    let ducks = eio(s.on(1.65, 1.88)) * (1.0 - eio(s.on(2.3, 2.5)));
    let both = fade(s.since(3.0), 0.5);
    let worn = pop(s.on(-3.35, -3.1));
    let off_ = ei(s.on(3.6, 4.1));
    let hang = (c.0 + 1.5 * sin(swing), c.1 + 0.85 * ducks + 0.25 * swing.abs());
    if there {
        if let Some(ball) = you.ball {
            fx.pose(
                ball,
                Pose {
                    off: (hang.0 - c.0, hang.1 - c.1),
                    roll: -swing * 40.0,
                    squash: if both > 0.01 { -0.4 * both } else { -0.24 * ducks },
                    way: if both > 0.01 { 0.0 } else { PI / 2.0 },
                    ..Pose::REST
                },
            );
            bell_skirt(fx, hang, -0.8 * swing, worn * (1.0 - off_), 0.3 * both);
            // it looks where the next one comes from
            let look = if b < -2.0 {
                (0.0, 0.3)
            } else if b < 0.0 {
                (-d, 0.2)
            } else if b < 1.0 {
                (d, 0.2)
            } else if b < 2.0 {
                (-d, 0.4)
            } else if b < 2.45 {
                (0.4 * d, 1.0)
            } else if b < 3.0 {
                (d * sin(TAU * s.on(2.45, 2.95)), 0.2)
            } else {
                (0.0, 0.0)
            };
            let hurt: f64 = [0.0, 1.0].iter().map(|&t| fade(s.since(t) - 0.08, 0.3)).sum();
            let eyes = Eyes {
                open: (worn * (1.0 - s.on(3.6, 3.8)) - 1.2 * hurt.min(1.0)).max(0.0),
                wide: if b >= 3.0 { 1.35 } else { 1.05 + 0.2 * s.on(-0.3, 0.0) },
                ..Eyes::to(look, you.lid)
            };
            eyes.draw(fx, up((hang.0, hang.1 - 0.16), MID + 0.3), 0.95, -0.8 * swing);
        }
    } else if b >= gone && gone < 99.0 {
        // the empty bell drops, rocks and lies
        let t = s.since(gone);
        let falls = ei(seg(t, 0.0, 0.25));
        bell_skirt(
            fx,
            (c.0, c.1 + 0.25 * falls),
            0.3 * ring(t - 0.2, 2.5, 0.9),
            1.0 - ei(s.on(3.4, 3.9)),
            0.0,
        );
    }
    // what each of the two does
    let misses = 2.0;
    let felled = if gone < 0.5 {
        Some((0, 1.0))
    } else if gone < 1.5 {
        Some((1, misses))
    } else {
        None
    };
    // when the last one goes over, who has nobody left to strike
    let alone = if felled.is_some_and(|f| f.1 < misses) { 2.0 } else { 3.5 };
    // (he who strikes his colleague stands before him)
    let order = if felled.is_some_and(|f| f.0 == 0) {
        [0, 1]
    } else {
        [1, 0usize]
    };
    for i in order {
        let near = i == 0;
        let x = if near { -d } else { d };
        let from = lerp(DOORS, STANDS, eio(s.on(-2.0, -1.55)));
        if b < -2.05 {
            continue;
        }
        // on the bell; and past it, for which his mallet's stick runs out right through the gap
        let mut on: Vec<f64> = if near { vec![0.0] } else { vec![1.0] };
        let mut runs_out = 0.0;
        let mut hit = f64::MAX;
        match felled {
            Some((who, t)) if who == i => hit = t,
            Some((_, t)) => {
                on.push(t);
                runs_out = ei(s.on(t - 0.25, t)) * (1.0 - eio(s.on(t + 0.35, t + 0.8)));
            }
            None => {
                on.push(3.0);
                if near {
                    on.push(misses);
                    runs_out = ei(s.on(misses - 0.25, misses)) * (1.0 - eio(s.on(2.3, 2.6)));
                } else {
                    hit = misses;
                }
            }
        }
        let since = s.since(hit);
        let struck = fade(since, 0.4);
        // how far the arm is down
        let swung = strokes(b, &on);
        let mut arm = lerp(1.95, 0.02, swung);
        // up it goes the first time, by two ticks
        arm = arm.min(lerp(0.6, 1.95, 0.5 * (eo(s.on(-1.5, -1.4)) + eo(s.on(-1.0, -0.9)))));
        let miss = near && felled.is_none() && (1.5..2.4).contains(&b)
            || felled.is_some_and(|f| f.0 != i && b > f.1 - 0.5 && b < f.1 + 0.9);
        if miss {
            // over its head, and at his colleague's
            arm = lerp(arm, 0.1, swung);
        }
        // and he who is left falls over by himself
        let falls = match felled {
            Some((who, t)) if who == i => s.on(t + 0.08, t + 0.6),
            Some(_) => s.on(alone - 0.45, alone),
            None => s.on(3.12, 3.5),
        };
        let fell = PI / 2.0 * (ei(falls) - 0.09 * bump(seg(b, 3.5, 3.72)) * f64::from(felled.is_none()));
        // the look he gives him
        let turns = eio(s.on(2.35, 2.6)) * (1.0 - s.on(2.75, 2.9));
        let (look, open) = if felled.is_none() && !near && b >= misses {
            (
                lerp(-0.5, 1.0, turns.max(s.on(2.75, 2.9))),
                if b < 2.3 { 0.1 } else { 1.0 - 0.45 * turns },
            )
        } else if near && felled.is_none() && (2.1..2.9).contains(&b)
            || felled.is_some_and(|f| f.0 != i && b > f.1 + 0.3)
        {
            (0.0, 1.25)
        } else if falls > 0.0 {
            (0.0, 1.2)
        } else {
            (0.8, 1.0)
        };
        // (his feet slide forward as he goes over)
        let at = (c.0 + x * (from - 0.6 * ei(falls)), y - 0.02);
        // (he stands behind a ball that is in his way)
        let others = s.foes.iter().chain(&s.mates).filter(|o| Some(o.ball) != you.ball);
        let blocked = others.into_iter().any(|o| dist(o.at, (at.0, at.1 - 1.4)) < 2.4);
        let man = Man {
            at: up(
                at,
                if blocked && runs_out < 0.1 {
                    LOW
                } else {
                    MID + if near { 0.55 } else { 0.4 }
                },
            ),
            flip: x > 0.0,
            turned: s.on(-2.05, -1.65),
            fallen: fell,
            arm,
            reach: lerp(ARM, 2.0 * STANDS - 1.25, runs_out),
            nod: 0.5 * struck + 0.05 * ring(since - 0.2, 5.0, 0.5),
            look,
            open,
            coat: coats[i],
        };
        man.draw(fx);
        if falls >= 1.0 {
            let lies = (at.0 + x * 1.8, at.1 - 0.2);
            let t = match felled {
                Some((who, t)) => {
                    if who == i {
                        t + 0.6
                    } else {
                        alone
                    }
                }
                None => 3.5,
            };
            fx.dust(lies, 2.2, seg(s.since(t), 0.0, 0.4), s.seed + i as u64);
        }
    }
    // his nose
    let (x, t) = match felled {
        Some((0, t)) => (-d, t),
        Some((_, t)) => (d, t),
        None => (d, misses),
    };
    let nose = (c.0 + x * (STANDS - 0.7), y - 2.4);
    fx.star(up(nose, MID + 0.9), 1.3, GOLD_HI, s.since(t), s.seed + 21);
}

/// What it leaves: flakes of the two men's paint, where they have come down.
fn flakes(fx: &mut Fx, s: &Strike) {
    let c = you(s).c;
    if s.b < 3.5 || !fx.seen(c, 8.0) {
        return;
    }
    let mut pen = fx.paper();
    for i in 0..10u64 {
        let r = |k: u64| rnd(s.seed + 95, 5 * i + k);
        let (x, col) = if i % 2 == 0 { (-s.dir(), CYAN) } else { (s.dir(), RED) };
        let p = (c.0 + x * (STANDS + 0.4 + 2.6 * r(0)), c.1 + RAIL - 0.5 + 1.1 * r(1));
        let turn = TAU * r(2);
        let flake = |k: f64| {
            [
                polar(p, turn, k),
                polar(p, turn + 1.9, 0.8 * k),
                polar(p, turn + 3.6, 0.9 * k),
            ]
        };
        let k = 0.16 + 0.12 * r(3);
        pen.poly(&flake(k + 0.07), INK, 0.9)
            .poly(&flake(k), if i % 5 == 0 { GOLD } else { col }, 1.0);
    }
}

// ---- HAIRLINE: the crack that hunts

/// The circle it cuts round the first one's mat: how big, how far under the ball's middle its own one is (a mat has its
/// gauge at its foot), and how many corners it has.
const CUT: f64 = 2.3;
const UNDER: f64 = 0.16;
const CORNERS: usize = 26;
/// How many beats the disc in it takes to drop out.
const FALLS_FOR: f64 = 0.36;

/// The crack's way over the page: its points, how far along it each is, whether it breaks new paper on its way there or
/// runs along itself, and how far it has got at which beat.
struct Hunt {
    pts: Vec<P>,
    long: Vec<f64>,
    new: Vec<bool>,
    keys: Vec<(f64, f64)>,
    way: f64,
    seed: u64,
    /// Where it stops in front of the first one, which looks there for it.
    front: P,
    /// Whom it gets: the beat, and the place at the glass.
    bites: Vec<(f64, P)>,
    /// The circle: its middle and its line; and the beat on which the disc in it drops out of the page.
    c: P,
    rim: Vec<P>,
    drops: f64,
}

impl Hunt {
    /// It goes on to `p`, straight there; through `new` paper, or along itself.
    fn add(&mut self, p: P, new: bool) {
        let far = self.pts.last().map_or(0.0, |&q| dist(q, p));
        self.long.push(self.long.last().copied().unwrap_or(0.0) + far);
        self.pts.push(p);
        self.new.push(new);
    }

    /// It is where it has got to at the beat `b`.
    fn by(&mut self, b: f64) {
        self.keys.push((b, self.long.last().copied().unwrap_or(0.0)));
    }

    /// It tears the page open as far as `p`, and is there at the beat `b`: now a long piece, now a short one, now this
    /// way, now that.
    fn tears(&mut self, p: P, b: f64) {
        let q = self.pts.last().copied().unwrap_or(p);
        let (far, a) = (dist(q, p), angle(q, p));
        let mut on = 0.0;
        loop {
            let i = self.pts.len() as u64;
            on += 0.45 + 0.6 * rnd(self.seed, 2 * i);
            if on > far - 0.4 {
                break;
            }
            let side = if i.is_multiple_of(3) { -1.0 } else { 1.0 } * if i.is_multiple_of(2) { 1.0 } else { -1.0 };
            self.add(off(q, a, on, side * (0.06 + 0.2 * rnd(self.seed, 2 * i + 1))), true);
        }
        self.add(p, true);
        self.by(b);
    }

    /// It runs round the circle from the corner `from` to the corner `to`; `cut` is how far that is open already.
    fn round(&mut self, from: usize, to: usize, cut: &mut usize) {
        let mut k = from;
        while k != to {
            k = if to > k { k + 1 } else { k - 1 };
            self.add(self.rim[k % CORNERS], k > *cut);
            *cut = (*cut).max(k);
        }
    }

    /// How far it has got at the beat `b`: it dashes and it stops.
    fn got(&self, b: f64) -> f64 {
        let i = self.keys.partition_point(|k| k.0 <= b);
        match (i.checked_sub(1).map(|i| self.keys[i]), self.keys.get(i)) {
            (Some(p), Some(q)) => lerp(p.1, q.1, eio(seg(b, p.0, q.0))),
            (Some(p), None) => p.1,
            (None, Some(q)) => q.1 * seg(b, q.0 - 0.1, q.0),
            (None, None) => 0.0,
        }
    }

    /// The point `far` along its way.
    fn at(&self, far: f64) -> P {
        let i = self.long.partition_point(|&l| l <= far).clamp(1, self.pts.len() - 1);
        let (la, lb) = (self.long[i - 1], self.long[i]);
        along(self.pts[i - 1], self.pts[i], seg(far, la, lb.max(la + 1e-9)))
    }

    /// Which way it runs there, but for its corners.
    fn runs(&self, far: f64) -> f64 {
        let end = self.long.last().copied().unwrap_or(0.0);
        let to = (far + 0.5).min(end);
        angle(self.at((to - 1.3).max(0.0)), self.at(to))
    }
}

/// Whom it gets, and when: every ball that the turn strikes itself, once.
fn prey(s: &Strike) -> Vec<&Blow> {
    let mut out: Vec<&Blow> = Vec::new();
    for b in s.blows.iter().filter(|b| b.kind == HitKind::Own) {
        if out.iter().all(|o| o.ball != b.ball) {
            out.push(b);
        }
    }
    out
}

/// The beat on which the ball that `q` strikes is gone, if it is in this turn.
fn ends(s: &Strike, q: &Blow) -> Option<f64> {
    let last = s.blows.iter().find(|o| o.ball == q.ball && o.popped);
    last.map(|o| 0.5 * o.slot as f64)
}

/// Its whole way: from the mallet's tap to the first one, half round it and at its back; to the next, and the next;
/// home the same way, and round the other half. Then the circle is shut. Where the first one is gone at once it shuts
/// it at once.
fn hunt(s: &Strike) -> Hunt {
    let all = prey(s);
    let c1 = all.first().map_or(s.to, |b| b.at);
    let gone = all.first().is_none_or(|b| ends(s, b).is_some_and(|t| t < 1.25));
    let way = angle(s.me, c1);
    let p0 = polar(s.me, way, 2.2);
    let c = (c1.0, c1.1 + UNDER);
    // round it on the side with more of the page
    let turns = if c1.1 > 0.5 * s.page.1 { 1.0 } else { -1.0 } * if cos(way) >= 0.0 { 1.0 } else { -1.0 };
    let rim: Vec<P> = (0..CORNERS)
        .map(|k| {
            let r = CUT + 0.13 * rnd2(s.seed + 3, k as u64) * f64::from(k > 0);
            polar(c, way + PI + turns * TAU * k as f64 / CORNERS as f64, r)
        })
        .collect();
    let front = polar(c, way, -CUT - 0.6);
    let mut h = Hunt {
        pts: vec![p0],
        long: vec![0.0],
        new: vec![true],
        keys: Vec::new(),
        way,
        seed: s.seed,
        front,
        bites: vec![(0.0, polar(c1, way, 1.1))],
        c,
        rim,
        drops: if gone { 1.25 } else { 2.5 },
    };
    let room = dist(p0, front);
    h.tears(polar(p0, way, (0.22 * room).min(1.4)), -3.9);
    h.by(-3.05);
    h.tears(polar(p0, way, (0.42 * room).min(2.6)), -2.75);
    h.by(-2.0);
    h.tears(front, -1.45);
    h.by(-1.2);
    let half = CORNERS / 2;
    let mut cut = 0;
    h.add(h.rim[0], true);
    h.round(0, half, &mut cut);
    h.by(-0.4);
    h.by(0.1);
    let mut k = half;
    if gone {
        h.round(half, CORNERS, &mut cut);
        h.by(0.32);
        k = CORNERS;
    }
    let mut last: f64 = 0.0;
    if let Some(next) = all.get(1) {
        // it leaves the circle where that is nearest to the next one
        let far = |k: usize| dist(h.rim[k % CORNERS], next.at);
        let most = if gone { CORNERS } else { CORNERS - 4 };
        let out = (0..=most).fold(k, |best, k| if far(k) < far(best) - 1e-9 { k } else { best });
        if gone && out < half {
            k = 0;
        }
        h.round(k, out, &mut cut);
        k = out;
        let from = h.pts.len() - 1;
        for q in &all[1..] {
            let p = h.pts.last().copied().unwrap_or(c1);
            let (a, beat) = (angle(q.at, p), 0.5 * q.slot as f64);
            h.tears(polar(q.at, a, (0.6 * dist(q.at, p)).min(2.0)), beat - 0.06);
            h.bites.push((beat, polar(q.at, a, 1.1)));
            h.by(beat + 0.14);
            last = beat;
        }
        // and home along itself
        for i in (from..h.pts.len() - 1).rev() {
            h.add(h.pts[i], false);
        }
        h.by(if gone { last + 0.5 } else { (last + 0.4).max(1.5) });
    }
    if gone {
        h.round(k, if k < half { 0 } else { CORNERS }, &mut cut);
    } else {
        h.by(1.5);
        h.round(k, CORNERS, &mut cut);
        h.by((last + 0.75).max(1.97));
    }
    // out of the circle, and there it stops
    h.add(front, false);
    h.by(h.keys.last().map_or(0.5, |k| k.0) + 0.15);
    h
}

/// The crack in the page, as far as `far` along its way: a thin dark gap, open wider where it has just been (`fresh`)
/// and pointed at both ends, with the torn paper's pale edge on its lower side, and here and there a short one beside
/// it.
fn crack(fx: &mut Fx, h: &Hunt, far: f64, fresh: f64) {
    const LIP: P = (0.05, 0.1);
    let head = h.at(far);
    let wide = |p: P, l: f64| {
        let w = lerp(0.12, 0.22, fresh * (1.0 - seg(dist(p, head), 1.0, 4.5)));
        w * (0.25 + 0.75 * seg(l, 0.0, 0.9)) * (0.3 + 0.7 * seg(far - l, 0.0, 0.5))
    };
    let mut parts: Vec<(P, P, f64, f64)> = Vec::new();
    for i in 1..h.pts.len() {
        if !h.new[i] || h.long[i - 1] >= far {
            continue;
        }
        let (p, l) = (h.pts[i - 1], h.long[i - 1]);
        let (q, m) = if h.long[i] <= far {
            (h.pts[i], h.long[i])
        } else {
            (head, far)
        };
        parts.push((p, q, wide(p, l), wide(q, m)));
        // (a short one, away from the ball)
        let runs = 0.7 * eo(seg(far - h.long[i], 0.0, 1.2));
        if rnd(h.seed + 5, i as u64) < 0.2 && runs > 0.0 {
            let a = angle(p, q);
            let turn = if dist(polar(q, a + 0.8, 0.5), h.c) > dist(polar(q, a - 0.8, 0.5), h.c) {
                0.8
            } else {
                -0.8
            };
            parts.push((q, polar(q, a + turn, runs), 0.1, 0.02));
        }
    }
    let mut pen = fx.paper();
    for (by, col) in [(LIP, WHITE), ((0.0, 0.0), INK)] {
        for &(p, q, v, w) in &parts {
            pen.stroke(&[(p.0 + by.0, p.1 + by.1), (q.0 + by.0, q.1 + by.1)], v, w, col, 1.0);
        }
    }
}

/// Its front end, the one who runs: the crack's tip with two eyes on it, at `at`, on its way to `way`. `look` is where
/// it looks: ahead and to the left.
fn tip(fx: &mut Fx, at: P3, way: f64, k: f64, look: P, open: f64) {
    if k < 0.05 {
        return;
    }
    let place = Place::along(at, way).scaled(k, k);
    let mut t = Tool::new(place);
    t.slab(&[(-0.8, 0.0), (-0.2, 0.2), (1.15, 0.0), (-0.2, -0.2)], INK)
        .flat();
    fx.tool(t);
    // (the eyes stand upright, whichever way it runs)
    let look = polar(
        (0.0, 0.0),
        way + angle((0.0, 0.0), (look.0, -look.1)),
        0.15 * dist(look, (0.0, 0.0)),
    );
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(k, k));
    for x in [-0.33, 0.33] {
        t.oval((x, 0.12), 0.34, 0.38, WHITE).flat();
        if open > 0.3 {
            t.dot((x + look.0, 0.12 - look.1), 0.17, INK).flat();
        } else {
            t.taper(&[(x - 0.3, 0.12), (x + 0.3, 0.12)], 0.06, 0.06, INK).flat();
        }
    }
    fx.tool(t);
}

/// The cracks in the glass of a ball at `at`, `r` across the middle, where it was bitten, `way` from its middle: a few
/// short ones, at its rim, `k` of their length.
fn bitten(fx: &mut Fx, at: P, r: f64, way: f64, k: f64, a: f64) {
    for (turn, long) in [(-0.5, 0.2), (-0.1, 0.42), (0.38, 0.27)] {
        let from = polar(at, way + turn, 0.95 * r);
        let mid = off(from, way + turn + PI, 0.5 * long * r * k, 0.07 * r);
        let to = off(from, way + turn + PI, long * r * k, -0.02 * r);
        fx.band(
            MID + 0.15,
            vec![(from, 0.055), (mid, 0.045), (to, 0.015)],
            INK,
            0.0,
            false,
            a,
        );
    }
}

/// How far the disc of page has dropped at the turn's beat: 0 in its place, 1 one ball deep, in the dark. It gives a
/// little first; and at the end it comes up again, like a lift.
fn dropped(h: &Hunt, s: &Strike) -> f64 {
    let gives = 0.12 * eo(s.on(h.drops, h.drops + 0.07));
    let falls = 0.88 * ei(s.on(h.drops + 0.07, h.drops + FALLS_FOR));
    (gives + falls) * (1.0 - eio(s.on(3.62, 3.95)))
}

/// Where the middle of what stands on the disc is when that has dropped by `u`, seen from where it stood, and how big
/// it is from there; and how dark.
fn deep(u: f64) -> (P, f64, f64) {
    ((0.0, 0.42 * u), 1.0 - 0.25 * u, ei(seg(u, 0.05, 0.95)))
}

/// The dark under the page.
const DARK: Col = hex(0x120a0c);

/// The disc the crack has cut out drops out of the page, `u` of its way, with the mat on it, if there is one: in the
/// frame colour `mat`, or, where nobody stands on it, with a rest on it and `old` 0 pale to 1 dark.
fn disc(fx: &mut Fx, h: &Hunt, u: f64, mat: Option<(Col, bool)>, old: f64) {
    if u <= 0.0 {
        return;
    }
    if u >= 0.99 {
        fx.hole(&h.rim, h.seed);
        return;
    }
    let (by, k, dark) = deep(u);
    let grown = |g: f64| -> Vec<P> {
        (h.rim.iter())
            .map(|&p| polar(h.c, angle(h.c, p), (dist(h.c, p) + g).max(0.0)))
            .collect()
    };
    let low: Vec<P> = h.rim.iter().map(|&p| along(h.c, p, 0.97 * k)).collect();
    let mut pen = fx.paper();
    let (edge, n) = (grown(0.13), h.rim.len());
    for i in 0..n {
        let j = (i + 1) % n;
        pen.poly(&[h.rim[i], h.rim[j], edge[j], edge[i]], CREAM, 1.0).poly(
            &[low[i], low[j], h.rim[j], h.rim[i]],
            DARK,
            1.0,
        );
    }
    pen.poly(&low, DARK, dark);
    fx.slide(&low, 0.0, by);
    let Some((frame, there)) = mat else { return };
    let col = |c: Col| mix(c, DARK, dark);
    let (card, sign) = if there {
        (CREAM, None)
    } else {
        (mix(CREAM_LO, hex(0x463c42), old), Some(mix(INK, hex(0x92847a), old)))
    };
    let mut t = Tool::new(Place::facing((h.c.0 + by.0, h.c.1 - UNDER + by.1, 0.25), 0.0).scaled(k, k));
    let square = |r: f64, cut: f64| -> Vec<P> {
        [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .into_iter()
            .flat_map(|(x, y): P| {
                let (a, b) = ((x * r, y * (r - cut)), (x * (r - cut), y * r));
                if x * y > 0.0 { [a, b] } else { [b, a] }
            })
            .collect()
    };
    t.bar(-1.25, -1.72, 1.25, -1.2, col(INK))
        .slab(&square(1.34, 0.2), col(if there { frame } else { card }))
        .slab(&square(1.13, 0.12), col(card))
        .flat();
    if let Some(sign) = sign {
        let rest = [
            (-0.2, 0.85),
            (0.2, 0.43),
            (-0.1, 0.1),
            (0.22, -0.2),
            (-0.18, -0.5),
            (0.1, -0.82),
        ];
        t.taper(&rest, 0.12, 0.12, col(sign)).flat();
    }
    fx.tool(t);
}

/// Out of the hole somebody looks over its edge, on the side `side` of its middle: the top of a ball in the colour
/// `glass`, `u` of the way up, its eyes on the paper's edge.
fn looks_out(fx: &mut Fx, h: &Hunt, side: f64, u: f64, glass: Col, eyes: Eyes) {
    if u <= 0.0 {
        return;
    }
    let c = polar(h.c, side, CUT + 1.0 - 1.5 * u);
    let within: Vec<P> = (0..40)
        .map(|i| polar(c, TAU * f64::from(i) / 40.0, 1.0))
        .map(|p| polar(h.c, angle(h.c, p), dist(h.c, p).min(CUT - 0.08)))
        .collect();
    let mut t = Tool::new(Place::page(MID + 0.3));
    t.slab(&within, glass);
    if u > 0.6 {
        t.oval((c.0 - 0.45, c.1 - 0.68), 0.2, 0.11, WHITE).flat();
    }
    fx.tool(t);
    let lip = polar(h.c, side, CUT);
    if u > 0.6 {
        eyes.draw(fx, up((c.0, lip.1 - 0.42 * u), MID + 0.5), 1.05, 0.0);
    }
}

/// HAIRLINE: ting, a crack as long as a finger; and it has got a taste for it.
fn hairline(fx: &mut Fx, s: &Strike) {
    let b = s.b;
    fx.no_launch();
    let h = hunt(s);
    let far = h.got(b);
    crack(fx, &h, far, 1.0 - s.on(3.0, 3.6));
    // (it leaps at the glass, and back)
    let (head, way) = (h.at(far), h.runs(far));
    let leap = |t: f64| ei(seg(b, t - 0.12, t)) * (1.0 - eo(seg(b, t + 0.05, t + 0.14)));
    let bite = h.bites.iter().map(|&(t, p)| (leap(t), p)).find(|l| l.0 > 0.0);
    let nose = bite.map_or(head, |(u, p)| along(head, p, u));
    if bite.is_some() {
        fx.band(0.15, vec![(head, 0.11), (nose, 0.06)], INK, 0.0, false, 1.0);
    }
    // the disc drops out, with whoever is on it
    let struck = prey(s);
    let first = struck.first();
    let u = dropped(&h, s);
    let gone = first.is_none_or(|q| ends(s, q).is_some_and(|t| b >= t));
    let mat = first.filter(|q| !s.blows.iter().any(|o| o.ball == q.ball && o.knocked));
    if let Some(q) = mat.filter(|_| u > 0.0) {
        fx.no_mat(q.ball);
    }
    disc(fx, &h, u, mat.map(|q| (q.glass, !gone)), s.on(2.5, 3.6));
    let lies = seg(s.since(h.drops + FALLS_FOR - 0.04), 0.0, 0.3);
    if lies > 0.0 && lies < 1.0 {
        fx.dust(h.c, 2.4, lies, s.seed + 8);
    }
    // (where it will look out: beside the middle, for there the page says who is next, and on the side with more room)
    let room = |a: f64| {
        let p = polar(h.c, a, CUT + 0.4);
        let near = (s.foes.iter().chain(&s.mates)).filter(|o| first.is_none_or(|q| o.ball != q.ball));
        near.map(|o| dist(o.at, p)).fold(3.2, f64::min)
    };
    let (near, beyond) = (PI / 2.0 + 0.8 * s.dir(), PI / 2.0 - 0.8 * s.dir());
    let side = if room(near) > room(beyond) + 0.3 { near } else { beyond };
    let within = polar((0.0, UNDER), side, CUT - 0.5);
    // the two whose story it is: the first one, who looks where it was; and the next one, who sees it come
    let shy = 1.0 - s.on(3.5, 3.6);
    for (i, q) in struck.iter().enumerate() {
        if s.blows.iter().any(|o| o.ball == q.ball && o.popped && o.landed()) {
            continue;
        }
        let u = if i == 0 { u } else { 0.0 };
        let (by, k, dark) = deep(u);
        let at = (q.at.0 + by.0, q.at.1 + by.1);
        if u > 0.0 {
            let (off, size) = if u < 0.99 { (by, k) } else { (within, 0.0) };
            fx.pose(
                q.ball,
                Pose {
                    off,
                    size,
                    ..Pose::REST
                },
            );
        }
        let since = q.age;
        if since >= 0.0 && u < 0.99 {
            let bite = h.bites.get(i).map_or(q.at, |l| l.1);
            let runs = eo(seg(since, 0.0, 0.2));
            bitten(
                fx,
                at,
                0.97 * k,
                angle(q.at, bite),
                runs,
                if i == 0 { 1.0 } else { shy },
            );
        }
        if i > 1 {
            continue;
        }
        let a = angle(
            q.at,
            if i == 0 && (-1.2..0.0).contains(&b) {
                h.front
            } else {
                nose
            },
        );
        // (one who sees it come, wide awake; one who has it, with a start)
        let near = 1.0 - seg(dist(q.at, head), 1.5, 5.0);
        let blink = bump(s.on(-3.0, -2.85)) + bump(s.on(1.2, 1.35)) + bump(s.on(2.2, 2.3));
        let (look, wide) = if i > 0 || b < 1.97 {
            (
                (cos(a), -sin(a)),
                if i == 0 && b < 0.0 { 0.95 } else { 0.95 + 0.35 * near },
            )
        } else if b < 2.25 {
            ((0.0, -1.0), 1.1)
        } else if b < h.drops {
            ((0.0, 0.0), 1.2)
        } else {
            ((0.0, 1.0), 1.3)
        };
        let from = if i == 0 { -3.6 } else { -1.6 };
        let eyes = Eyes {
            open: pop(s.on(from, from + 0.25)) * shy * (1.0 - fade(since - 0.05, 0.45)).max(0.0) * (1.0 - blink),
            wide,
            ..Eyes::to(look, mix(q.glass, INK, 0.4))
        };
        if u < 0.99 {
            eyes.draw(fx, up(at, MID + 0.3), 0.95 * k, 0.0);
            if dark > 0.0 {
                let mid = (at.0 + 0.01, at.1);
                fx.band(MID + 0.9, vec![(at, 1.06 * k), (mid, 1.06 * k)], DARK, 0.0, false, dark);
            }
        }
    }
    // and up it comes, as far as its eyes
    if let Some(q) = first.filter(|_| !gone && u >= 0.99) {
        let a = angle(polar(h.c, side, CUT - 0.5), h.front);
        let look = if b < 3.2 {
            (0.0, 0.3)
        } else if b < 3.45 {
            (cos(a), -sin(a))
        } else {
            (0.0, 0.0)
        };
        let blinks = bump(s.on(3.38, 3.47));
        let eyes = Eyes {
            open: 1.0 - blinks,
            wide: 1.15,
            ..Eyes::to(look, mix(q.glass, INK, 0.4))
        };
        let out = pop(s.on(2.95, 3.12)) * (1.0 - ei(s.on(3.55, 3.65)));
        looks_out(fx, &h, side, out, q.glass, eyes);
    }
    for (q, &(_, p)) in struck.iter().zip(&h.bites) {
        if q.landed() {
            ting(fx, p, angle(q.at, p), q.now);
        }
    }
    // the one who runs: it is born blinking; it thinks; it stops, and looks; and at the end it looks into the hole
    let k = pop(s.on(-3.95, -3.65)) * (1.0 - ei(s.on(3.65, 3.9)));
    let blinks = bump(s.on(-3.35, -3.2)) + bump(s.on(-2.35, -2.2)) + bump(s.on(0.2, 0.3)) + bump(s.on(2.7, 2.8));
    let ends = h.keys.last().map_or(0.0, |k| k.0);
    let back = eo(s.on(ends - 0.05, ends + 0.12));
    let look = if (-3.05..-2.0).contains(&b) {
        (0.2, 0.9 * sin(TAU * s.on(-2.9, -2.1)))
    } else {
        (0.8, 0.0)
    };
    let faces = turn(way, angle(h.front, h.c), back) + 0.12 * sin(b * TAU);
    tip(fx, up(nose, 0.6), faces, 0.95 * k, look, 1.0 - blinks);
    // the mallet beside its own ball: one tap on the page. It has nothing to do with this; and at the end it leaves on
    // tiptoe
    let p0 = h.pts[0];
    let lean = 0.5 * cos(h.way).signum();
    let foot = Mallet::foot_for(p0, lean);
    let tap = taps(b, &[-4.0]);
    let mut m = Mallet {
        k: pop(s.on(-4.3, -3.95)),
        ..Mallet::at(foot, lean - 0.85 * lean * (1.0 - tap))
    };
    // it bends down to see what that is
    let bends = eio(s.on(-3.6, -3.2)) * (1.0 - eio(s.on(-2.0, -1.7)));
    m.lean += 0.35 * lean * bends;
    m.bend = 0.5 * lean * bends;
    m = goes(s, m, 3.3, home(s));
    ting(fx, p0, -PI / 2.0 - 0.6 * s.dir(), s.since(-4.0));
    m.draw(fx);
}

/// What it leaves: the crack from end to end, and the circle.
fn crack_stays(fx: &mut Fx, s: &Strike) {
    if s.b >= 3.7 {
        crack(fx, &hunt(s), f64::MAX, 0.0);
    }
}
