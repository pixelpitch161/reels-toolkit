//! GLOCKENSPIEL's show ([`Show`]): its four attacks as Bar Fight's page draws them. It has one little striped mallet
//! with a gold head, and that is a person: it taps, ting, waits, leans in to listen, and then it is far too much.
//!
//! - Ordinary, Just a tap (curve, area (small)): it hops off its own glass and gives the enemy a tap. Three endings:
//!   (1) a ketchup bottle upside down over the enemy: a tap, nothing, a tap, one drop; the enemy looks up into its
//!   neck, and out comes all of it. Two eyes open in the heap, and there is one more drop.
//!   (2) the enemy is on vibrate: like a phone on a table it buzzes along with its mat, sees the edge coming, and hangs
//!   over it.
//!   (3) the enemy opens like a locket, on a hinge, and there stands its instrument with nothing on. It pulls itself
//!   shut.
//! - LV2, ONE MORE TAP (giant): out of a block of glass it taps a splendid clear giraffe, whose belly is the enemy. It
//!   steps back, all admire it, and it gives it one more tap.
//! - LV3, TOWN HALL (3 shots): the enemy is the bell of a town clock; two painted wooden men come out of their doors
//!   and strike it, one from each side; one of them misses and hits the other. Then both swing with all they have.
//! - LOW, HAIRLINE (every ball): it taps the page, and there is a small crack. The crack thinks, goes hunting, gets
//!   every enemy from behind, and then takes a piece of the page with it.
//!
//! From Boxing: only the mallet's two colours. New: the rest.

use super::parts::{CREAM, CREAM_LO, Eyes, STEEL, STEEL_LO};
use bf_barfight::HitKind;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin, smooth,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, Hit, INK, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, Wants, blob, hex, mix,
    thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(just_a_tap).hit(QUIET),
    lv2: Act::new(one_more_tap).marks(crumbs).hit(QUIET).cold(),
    lv3: Act::new(town_hall).marks(dial).hit(DONG).cold(),
    low: Act::new(hairline)
        .marks(crack_stays)
        .hit(QUIET)
        .cold()
        .camera(Wants::Foot(9.0), 2.2, 3.6),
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
    /// Whether it is gone with the blow on the one, and whether a dome took that.
    gone: bool,
    domed: bool,
    side: usize,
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
        gone: first.is_some_and(|b| b.popped),
        domed: first.is_some_and(|b| b.shielded),
        side: if first.is_some_and(|b| b.friendly) {
            s.side
        } else {
            1 - s.side
        },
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

    /// Its head's middle, on the page.
    fn head(&self) -> P {
        self.place().point(self.stick(1.0))
    }

    fn draw(&self, fx: &mut Fx) {
        self.tinted(fx, 0.0);
    }

    /// The same, `pale` toward white: an after-image.
    fn tinted(&self, fx: &mut Fx, pale: f64) {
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
        if pale > 0.0 {
            t.tint(WHITE, pale);
        }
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

/// It hops off its own glass, which rings, over to `foot`, head over heels, and stands there leaning by `lean`: from
/// the beat -4 to -3.3.
fn comes(fx: &mut Fx, s: &Strike, foot: P, lean: f64) -> Mallet {
    fx.no_launch();
    let since = s.since(-4.0);
    fx.pose(
        s.who,
        Pose {
            squash: -0.22 * fade(since, 0.22) + 0.1 * ring(since, 5.0, 0.4),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    ting(fx, (s.me.0, s.me.1 - 0.9), -PI / 2.0, since);
    let from = (s.me.0, s.me.1 - 0.8);
    let u = s.on(-3.92, -3.3);
    let lands = fade(s.since(-3.3), 0.18);
    Mallet {
        h: MID + 0.7 + 3.0 * bump(u),
        bend: 0.35 * ring(s.since(-3.3), 4.0, 0.35),
        k: pop(s.on(-4.25, -3.85)) * (1.0 - 0.1 * lands),
        ..Mallet::at(along(from, foot, eio(u)), (lean + s.dir() * TAU) * eio(u))
    }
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
        1 => on_vibrate(fx, s),
        _ => all_apart(fx, s),
    }
}

// ---- its first ending: the ketchup

/// Ketchup: orange-red, thick and shiny; its deep edge and the light on it.
const SAUCE: Col = hex(0xe8421a);
const SAUCE_LO: Col = hex(0x9c1c0c);
const SAUCE_HI: Col = hex(0xff8a52);
const GLOSS: Col = hex(0xfff0e2);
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
    wide: 0.95,
    foot: 0.1,
    top: 0.85,
    curl: 0.0,
    drips: [
        (0.72, 0.18, -0.35),
        (0.33, 0.17, -0.1),
        (-0.02, 0.16, -0.85),
        (-0.38, 0.17, -0.2),
        (-0.74, 0.17, -0.55),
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

/// The beats of its taps on the bottle, and of the last drop on your nose.
const KNOCKS: [f64; 3] = [-3.0, -2.0, 3.0];
const LAST_DROP: f64 = 3.45;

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
    let gone = you.gone && b >= 0.0;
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
        let sunk = if gone { 1.5 * eio(s.on(1.05, 1.6)) } else { 0.0 };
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
        // two eyes in it
        if you.stands(s) && b > 1.75 && left > 0.4 {
            let open = eo(s.on(1.85, 2.05)) * (1.0 - bump(s.on(2.35, 2.55))) * (1.0 - s.on(3.6, 3.75));
            let nose = s.on(3.1, 3.3);
            let eyes = Eyes {
                open,
                wide: 1.1,
                ..Eyes::to((0.0, nose * (1.0 - 1.6 * s.on(LAST_DROP, LAST_DROP + 0.1))), you.glass)
            };
            eyes.draw(fx, up((c.0, c.1 - 0.05), MID + 0.3), 1.05, 0.0);
        }
    }
    for n in neighbours(s, &you) {
        // theirs flies over from the heap
        let lands = 0.5 * n.slot as f64;
        let u = s.on(lands - 0.55, lands);
        if u > 0.0 && u < 1.0 {
            let p = along(at(0.0, 1.0), n.at, u);
            drop_of(fx, up(p, MID + 1.0 + 2.5 * bump(u)), 0.42, 0.2);
        } else if u >= 1.0 && !n.popped {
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
        for (from, lands, y) in [(-2.0, -1.5, 1.0), (3.05, LAST_DROP, 0.1)] {
            let grows = eo(s.on(from, from + 0.25));
            let falls = s.on(from + 0.25, lands);
            if grows > 0.0 && falls < 1.0 && up_ < 0.01 {
                let q = at(0.0, lerp(MOUTH - 0.15 * grows, y, falls * falls));
                drop_of(fx, up(q, MID + 0.45), 0.34 * grows, 0.6);
            }
        }
        if b > LAST_DROP && left > 0.4 {
            // on its nose
            let k = pop(s.on(LAST_DROP, LAST_DROP + 0.15));
            drop_of(fx, up(at(0.0, 0.05), MID + 0.45), 0.36 * k * left, 0.0);
        }
    }
    // the mallet
    let touch = hang.on(-d, 2.3);
    let lean = 0.62 * d;
    let foot = Mallet::foot_for(touch, lean);
    let mut m = comes(fx, s, foot, lean - 0.55 * d);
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

// ---- its second ending: on vibrate

/// Where the enemy walks to on its mat, like a phone on a table: which way and how far, till half of it hangs over;
/// and, where the page's own edge is too far, the hole the mallet knocks into the page for it.
struct Walk {
    way: f64,
    far: f64,
    hole: Option<P>,
}

/// How big that hole is, and the farthest the page's edge may be to be walked to.
const PIT: f64 = 1.6;
const EDGE: f64 = 5.4;

fn walk(s: &Strike, c: P) -> Walk {
    let (over, under) = (c.1, s.page.1 - c.1);
    if over.min(under) <= EDGE {
        let up_ = over < under;
        return Walk {
            way: if up_ { -PI / 2.0 } else { PI / 2.0 },
            far: over.min(under) + 0.15,
            hole: None,
        };
    }
    // to where there is most room, rather down or to the shooter's side than to where the numbers stand
    let far = 3.7;
    let room = |a: f64| {
        let p = polar(c, a, far + PIT);
        (s.foes.iter().chain(&s.mates))
            .map(|o| dist(o.at, p))
            .fold(4.0, f64::min)
            .min(s.page.1 - p.1 + 1.0)
            .min(p.1 + 1.0)
            - 0.6 * cos(a) * s.dir()
            + 0.5 * sin(a)
    };
    let mut way = PI / 2.0;
    for i in 0..16 {
        let a = f64::from(i) * TAU / 16.0;
        if room(a) > room(way) + 1e-9 {
            way = a;
        }
    }
    Walk {
        way,
        far,
        hole: Some(polar(c, way, far + PIT - 0.2)),
    }
}

/// Whether it buzzes at the beat `b`: twice a beat, short and long, as those things do; quiet at 3, and once more.
fn buzzes(b: f64) -> f64 {
    let on = if b < 2.8 {
        (0.0..0.78).contains(&b.fract()) && b >= 0.0
    } else {
        (3.45..3.72).contains(&b)
    };
    f64::from(on)
}

/// How much of its way it has gone at the beat `b`.
fn walked(b: f64) -> f64 {
    0.14 * seg(b, 0.35, 0.78) + 0.4 * seg(b, 1.0, 1.78) + 0.46 * seg(b, 2.0, 2.78) + 0.09 * seg(b, 3.45, 3.72)
}

/// The mat of a ball, carried along with it: a cream card in its side's colour.
fn card(fx: &mut Fx, at: P3, roll: f64, col: Col) {
    let r = 1.35;
    let q = 0.3;
    let corners = |r: f64| {
        let mut pts: Vec<P> = Vec::new();
        for (i, (x, y)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .into_iter()
            .enumerate()
        {
            for j in 0..=3 {
                let a = (i as f64 + f64::from(j) / 3.0) * PI / 2.0;
                pts.push((x * (r - q) + q * cos(a), y * (r - q) + q * sin(a)));
            }
        }
        pts
    };
    let mut t = Tool::new(Place::facing(at, roll));
    t.bar(-1.25, -1.75, 1.25, -1.0, col)
        .slab(&corners(r), col)
        .slab(&corners(r - 0.2), CREAM)
        .flat();
    fx.tool(t);
}

/// The strokes a thing gives off to both sides of `at` as it buzzes.
fn hum(fx: &mut Fx, at: P, r: f64, k: f64, t: f64) {
    if k <= 0.0 {
        return;
    }
    let out = 0.12 * sin(t * 40.0);
    for side in [0.0, PI] {
        for (i, w) in [0.13, 0.1].into_iter().enumerate() {
            let q = r + 0.5 * i as f64 + out;
            let half = 0.5 - 0.06 * i as f64;
            let line: Vec<(P, f64)> = (0..=6)
                .map(|j| {
                    let a = side + half * (f64::from(j) / 3.0 - 1.0);
                    (polar(at, a, q), w)
                })
                .collect();
            fx.band(MID + 0.9, line, WHITE, 0.0, true, k);
        }
    }
}

/// The ball `ball` of the side `side` on vibrate at `at`: itself, trembling, and itself again to both sides.
fn vibrates(fx: &mut Fx, side: usize, at: P, k: f64, t: f64) {
    for x in [-0.55, 0.55] {
        let x = x * (1.0 + 0.2 * sin(t * 47.0 + x));
        fx.ghost(side, up((at.0 + x, at.1), MID - 0.1), 1.0, 0.6 * k);
    }
    hum(fx, at, 1.85, k, t);
}

/// On vibrate: a tap, it leans in to listen, and the enemy buzzes off along the page.
fn on_vibrate(fx: &mut Fx, s: &Strike) {
    let (b, d, you) = (s.b, s.dir(), you(s));
    let c = you.c;
    let go = walk(s, c);
    fx.no_ring();
    if let Some(p) = go.hole {
        // the mallet's first tap went through the page
        let k = pop(s.on(-3.0, -2.85)) * (1.0 - ei(s.on(3.95, 4.4)));
        if k > 0.05 {
            fx.hole(&blob(p, PIT * k, 0.5, s.seed), s.seed);
        }
        fx.scraps(up(p, 1.0), s.since(-3.0), 0.8, 7, 4.0, CREAM, s.seed + 3);
    }
    let bz = buzzes(b);
    let shake = 0.13 * bz * sin(s.t * 61.0);
    // off it goes, and hops home at the end
    let back = eio(s.on(3.85, 4.3));
    let along_ = go.far * walked(b) * (1.0 - back);
    let walks = you.stands(s) && b >= 0.0 && !you.domed;
    let sway = 0.05 * sin(b * 9.0) * bz;
    let at = off(c, go.way, along_, 0.35 * sin(2.6 * walked(b) * TAU) * (1.0 - walked(b)));
    if walks {
        if let Some(ball) = you.ball {
            let hop = 1.6 * bump(back);
            let tips = s.on(3.45, 3.6) * (1.0 - back);
            let hangs = eio(s.on(2.3, 2.8)) * (1.0 - back);
            let roll = 0.12 * d * hangs + sway + 0.16 * d * tips;
            let p = (at.0 + shake, at.1);
            fx.no_mat(ball);
            // where it came from: its mat's trace, buzzed into the paper
            let n = 14;
            for i in 0..n {
                let u = f64::from(i) / f64::from(n) * walked(b);
                let q = off(c, go.way, go.far * u, 0.35 * sin(2.6 * u * TAU) * (1.0 - u));
                let side = if i % 2 == 0 { 0.5 } else { -0.5 };
                let a = 0.4 * (1.0 - back);
                let across = go.way + PI / 2.0;
                fx.paper()
                    .line(polar(q, across, 1.2 + side * 0.4), polar(q, across, 0.9), 0.1, INK, a);
                fx.paper()
                    .line(polar(q, across, -1.2 - side * 0.4), polar(q, across, -0.9), 0.1, INK, a);
            }
            for x in [-0.4, 0.4] {
                if bz > 0.0 {
                    let q = up((at.0 + x * (1.0 + 0.3 * sin(s.t * 43.0)), at.1), 0.3);
                    let mut t = Tool::new(Place::facing(q, roll));
                    t.bar(-1.32, -1.32, 1.32, 1.32, mix(you.glass, CREAM, 0.6)).flat();
                    fx.tool(t);
                }
            }
            card(fx, up(p, 0.35 + hop), roll, you.glass);
            fx.pose(
                ball,
                Pose {
                    off: (p.0 - c.0, p.1 - c.1),
                    lift: hop,
                    roll: roll * 180.0 / PI,
                    ..Pose::REST
                },
            );
            if bz > 0.0 {
                vibrates(fx, you.side, at, 1.0, s.t);
            }
            // it notices; it sees what comes; it looks down there
            let open = pop(s.on(0.85, 1.05)) * (1.0 - s.on(3.75, 3.85));
            if open > 0.0 {
                let to = if b < 1.4 {
                    (0.0, 0.0)
                } else {
                    (0.9 * cos(go.way), -0.9 * sin(go.way))
                };
                let eyes = Eyes {
                    open,
                    wide: 1.05 + 0.2 * s.on(2.0, 2.2) + 0.12 * tips,
                    ..Eyes::to(to, you.lid)
                };
                eyes.draw(fx, up(p, MID + 0.3), 1.0, roll);
            }
        }
    }
    // the neighbours have it too, for a beat
    for n in neighbours(s, &you) {
        let since = b - 0.5 * n.slot as f64;
        if (0.0..1.8).contains(&since) && !n.popped && buzzes(since) > 0.0 {
            vibrates(fx, you.side, n.at, 1.0, s.t);
            fx.pose(
                n.ball,
                Pose {
                    off: (0.1 * sin(s.t * 61.0), 0.0),
                    ..Pose::REST
                },
            );
        }
    }
    // the mallet: a tap (or the first one through the page), and it lays its head on the glass
    let touch = (c.0 - 0.72 * d, c.1 - 0.72);
    let lean = 0.75 * d;
    let foot = Mallet::foot_for(touch, lean);
    let mut m = comes(fx, s, foot, lean - 0.6 * d);
    let mut on: &[f64] = &[-3.0, -2.0];
    if let (Some(p), true) = (go.hole, b < -2.6) {
        on = &[-3.0];
        let away = Mallet::foot_for(p, lean);
        m.foot = off(m.foot, 0.0, away.0 - foot.0, away.1 - foot.1);
    }
    if b >= -3.3 {
        let tap = taps(b, on);
        let listens = eio(s.on(-1.35, -1.0)) * (1.0 - eo(s.on(0.0, 0.2)));
        m.lean = lean - 0.6 * d * (1.0 - tap.max(listens));
        m.bend = 0.25 * d * listens;
        if go.hole.is_some() {
            let over = s.on(-2.8, -2.35);
            let away = Mallet::foot_for(go.hole.unwrap_or(c), lean);
            m.foot = along(away, foot, eio(over));
            m.h += 1.2 * bump(over);
        }
        if you.gone && b >= 0.0 {
            // nobody there to have it: it has it itself
            // and off it goes, to where the ball would have gone
            let bz = buzzes(b) * f64::from(b < 2.0);
            let to = go.hole.unwrap_or(off(c, go.way, go.far + 1.0, 0.0));
            let u = 0.25 * seg(b, 0.4, 0.78) + 0.75 * seg(b, 1.0, 1.78);
            let falls = s.on(1.78, 2.15);
            m.lean = lerp(lean, 0.0, eo(s.on(0.3, 0.7))) + 0.9 * cos(go.way) * ei(falls);
            m.foot = along(foot, (to.0, to.1 + 0.5), u);
            m.k = 1.0 - ei(falls);
            if bz > 0.0 && m.k > 0.3 {
                for x in [-0.45, 0.45] {
                    let mut o = m;
                    o.h = MID + 0.1;
                    o.foot.0 += x * (1.0 + 0.3 * sin(s.t * 47.0));
                    o.tinted(fx, 0.55);
                }
                m.foot.0 += 0.13 * sin(s.t * 61.0);
                hum(fx, m.head(), 1.1, 1.0, s.t);
            }
        } else if b >= 0.0 {
            // it goes along beside it, and looks
            m.foot.0 -= 1.0 * d * eo(s.on(0.0, 0.3));
            m = goes(s, m, 3.6, home(s));
        }
    }
    for &t in on {
        let p = if t < -2.5 { go.hole.unwrap_or(touch) } else { touch };
        ting(fx, p, if d > 0.0 { PI + 0.7 } else { -0.7 }, s.since(t));
    }
    m.draw(fx);
}

// ---- its third ending: all apart

/// The satin inside a locket, and its steel.
const SATIN: Col = hex(0xffe3d8);
const SATIN_LO: Col = hex(0xd88f9c);
const RIM: Col = hex(0xb4bed6);

/// A ball that opens: its back half with its steel rim, and its lid on a hinge at the side `side` (1 right, -1 left),
/// `open` 0 shut to 1 as far as it goes.
#[derive(Clone, Copy)]
struct Locket {
    at: P3,
    k: f64,
    side: f64,
    open: f64,
    glass: Col,
}

impl Locket {
    /// The point of its lid `u` from the hinge (0 to 2, across it) and `v` up, on the locket's own page.
    fn lid(&self, u: f64, v: f64) -> P {
        let a = self.open * 2.55;
        let near = 1.0 + 0.13 * u * sin(a);
        (self.side * (1.08 - u * cos(a)), v * near + 0.1 * u * sin(a))
    }

    /// A round on its lid, `r` of it.
    fn rim(&self, r: f64) -> Vec<P> {
        (0..32)
            .map(|i| f64::from(i) * TAU / 32.0)
            .map(|a| self.lid(1.08 + r * cos(a), r * sin(a)))
            .collect()
    }

    /// The half that lies on the mat.
    fn back(&self, fx: &mut Fx) {
        let mut t = Tool::new(Place::facing(self.at, 0.0).scaled(self.k, self.k));
        t.bar(
            1.0 * self.side - 0.16,
            -0.42,
            1.34 * self.side + 0.16 * self.side,
            0.42,
            STEEL_LO,
        )
        .oval((0.0, 0.0), 1.22, 1.22, RIM)
        .metal()
        .oval((0.0, 0.0), 1.02, 1.02, INK)
        .flat()
        .oval((0.0, 0.0), 0.95, 0.95, SATIN_LO)
        .flat()
        .oval((0.0, -0.1), 0.84, 0.8, SATIN)
        .flat();
        // the catch, opposite the hinge
        t.dot((-1.25 * self.side, 0.0), 0.17, STEEL);
        fx.tool(t);
    }

    /// The half that swings: a steel rim with the ball's own glass in it.
    fn front(&self, fx: &mut Fx) {
        let at = (self.at.0, self.at.1, self.at.2 + 0.3);
        let mut t = Tool::new(Place::facing(at, 0.0).scaled(self.k, self.k));
        let mut hoop = self.rim(1.14);
        hoop.push(hoop[0]);
        let mut inner = self.rim(0.93);
        inner.push(inner[0]);
        hoop.extend(inner.into_iter().rev());
        t.slab(&self.rim(0.97), mix(self.glass, WHITE, 0.25)).glass(0.62);
        t.slab(&hoop, RIM);
        // the light on its glass
        let shine: Vec<P> = [2.0, 2.35, 2.7]
            .into_iter()
            .map(|a| self.lid(1.08 + 0.62 * cos(a), 0.62 * sin(a)))
            .collect();
        t.taper(&shine, 0.07, 0.11, WHITE).flat();
        fx.tool(t);
    }
}

/// How far its lid is open at the beat `b`: a creak and it gives, wide; it is pulled shut at 3, and swings open again.
fn ajar(b: f64) -> f64 {
    let opens = 0.13 + 0.12 * eio(seg(b, 0.25, 0.5)) + 0.75 * eio(seg(b, 0.5, 1.0));
    let shut = ei(seg(b, 2.72, 3.0));
    let again = 0.8 * pop(seg(b, 3.4, 3.75));
    if b < 3.2 {
        opens * (1.0 - shut)
    } else {
        again * (1.0 - ei(seg(b, 4.0, 4.3)))
    }
}

/// All apart: a tap, it listens, and the enemy opens like a locket. Nothing flies: that is what a ball does that is
/// gone.
fn all_apart(fx: &mut Fx, s: &Strike) {
    let (b, d, you) = (s.b, s.dir(), you(s));
    let c = you.c;
    fx.no_ring();
    let there = you.stands(s) && !you.domed;
    if b >= 0.0 && (there || you.gone) {
        let k = if you.gone { 1.0 - ei(s.on(3.3, 3.8)) } else { 1.0 };
        // (the empty one stays open)
        let open = ajar(if you.gone { b.min(1.0) } else { b });
        let shuts = f64::from(there);
        let clack = shuts * fade(s.since(3.0), 0.3);
        let shake = shuts * 0.09 * ring(s.since(3.0), 9.0, 0.35);
        let creak = 0.02 * sin(b * 40.0) * (1.0 - s.on(0.9, 1.0));
        let l = Locket {
            at: up((c.0 + shake, c.1), MID - 0.05),
            k: k * (1.0 + 0.05 * clack),
            side: d,
            open: (open + creak).max(0.0),
            glass: you.glass,
        };
        if k > 0.05 {
            l.back(fx);
        }
        if there {
            if let Some(ball) = you.ball {
                fx.pose(
                    ball,
                    Pose {
                        size: if b < 4.28 { 0.02 } else { 1.0 },
                        ..Pose::REST
                    },
                );
            }
            // it, with nothing on
            let stands = eio(s.on(0.6, 1.0)) * (1.0 - eio(s.on(2.6, 2.85))) + 0.35 * s.on(3.5, 3.8);
            let sees =
                pop(s.on(1.85, 2.0)) * (1.0 - s.on(2.75, 2.85)) + pop(s.on(3.5, 3.65)) * (1.0 - s.on(3.95, 4.05));
            let duck = eio(s.on(2.55, 2.8)) * (1.0 - s.on(3.0, 3.1));
            let look = 0.12 * sin(b * 5.0) * bump(s.on(0.9, 1.9));
            let p = up((c.0 + shake, c.1 - 0.12 * stands), MID + 0.1 + 0.9 * stands);
            fx.pool(c, 2.6, WHITE, 0.4 * stands);
            fx.instrument(you.side, p, lerp(0.95, 1.75, stands), look - 0.1 * d * duck);
            if sees > 0.0 {
                let shy = b > 3.2;
                let eyes = Eyes {
                    open: if shy { 0.62 * sees } else { sees },
                    wide: if shy { 0.85 } else { 1.15 },
                    ..Eyes::to(if shy { (-0.9 * d, -0.3) } else { (0.0, 0.0) }, you.lid)
                };
                let brow = (c.0 + shake, c.1 - 0.52);
                eyes.draw(fx, up(brow, MID + 1.1), 0.95, 0.0);
                // it blushes
                let red = s.on(2.1, 2.3).max(f64::from(shy)) * sees;
                if red > 0.3 {
                    let mut t = Tool::new(Place::facing(up(brow, MID + 1.1), 0.0));
                    for x in [-0.78, 0.78] {
                        t.oval((x, -0.32), 0.2 * red, 0.13 * red, hex(0xff6a7a)).flat();
                    }
                    fx.tool(t);
                }
            }
        }
        if k > 0.05 {
            l.front(fx);
        }
        if you.gone {
            // a tiny picture of the mallet in the lid
            let u = pop(s.on(1.4, 1.6)) * k;
            if u > 0.05 {
                let p = l.lid(1.08, 0.0);
                let mut t = Tool::new(Place::facing(up((c.0 + p.0, c.1 - p.1), MID + 0.6), 0.12 * d).scaled(u, u));
                t.oval((0.0, 0.0), 0.62, 0.74, GOLD)
                    .oval((0.0, 0.0), 0.48, 0.6, CREAM)
                    .flat()
                    .rod((0.0, -0.45), (0.0, 0.1), 0.09, CYAN)
                    .flat()
                    .dot((0.0, 0.2), 0.2, GOLD);
                fx.tool(t);
            }
        }
        // the clack as it shuts
        if there && b > 3.0 {
            ting(fx, (c.0 - 1.1 * d, c.1), if d > 0.0 { PI } else { 0.0 }, s.since(3.0));
            fx.dust(c, 1.8, seg(s.since(3.0), 0.0, 0.35), s.seed + 4);
        }
    }
    // the neighbours' glass springs open a crack, and shuts
    for n in neighbours(s, &you) {
        let since = b - 0.5 * n.slot as f64;
        if (0.0..1.3).contains(&since) && !n.popped {
            let open = 0.42 * pop(seg(since, 0.0, 0.25)) * (1.0 - ei(seg(since, 0.9, 1.2)));
            let l = Locket {
                at: up(n.at, MID - 0.05),
                k: 1.0,
                side: d,
                open: open.max(0.0),
                glass: n.glass,
            };
            l.back(fx);
            fx.pose(
                n.ball,
                Pose {
                    size: 0.02,
                    ..Pose::REST
                },
            );
            fx.instrument(you.side, up(n.at, MID + 0.1), 0.95, 0.0);
            l.front(fx);
        }
    }
    // the mallet
    let touch = (c.0 - 0.85 * d, c.1 - 0.6);
    let lean = 0.8 * d;
    let foot = Mallet::foot_for(touch, lean);
    let mut m = comes(fx, s, foot, lean - 0.6 * d);
    if b >= -3.3 {
        let tap = taps(b, &[-3.0, -2.0]);
        let listens = eio(s.on(-1.35, -1.0)) * (1.0 - eo(s.on(0.15, 0.6)));
        m.lean = lean - 0.6 * d * (1.0 - tap.max(listens));
        m.bend = 0.25 * d * listens;
        // it takes a step back; and looks away, for that is only decent
        m.foot.0 -= 1.0 * d * eio(s.on(0.5, 1.0));
        m.lean -= 0.35 * d * eio(s.on(2.0, 2.3)) * (1.0 - s.on(3.0, 3.2));
        m = goes(s, m, 3.6, home(s));
    }
    for t in [-3.0, -2.0] {
        ting(fx, touch, if d > 0.0 { PI + 0.7 } else { -0.7 }, s.since(t));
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
const GROWN: f64 = 0.92;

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
    (x + 0.24 * (y - 0.9).max(0.0), y)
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
        if let Some(ball) = you.ball.filter(|_| b < 0.0 || !you.gone || you.stands(s)) {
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
            for (x, y, t) in [(0.75, 2.6, -1.9), (-1.0, 0.75, -1.5), (2.5, 3.5, -1.15)] {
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
    // the splinter it puts back
    let done = 1.0 - ei(s.on(3.7, 4.2));
    let (low, brow) = ((c.0 - 1.75 * d, c.1 + 0.85), (c.0 - 0.12 * d, c.1 - 0.95));
    let lifts = eio(s.on(1.45, 1.95));
    let drops = s.on(3.0, 3.35);
    let fell = (c.0 + 1.5 * d, c.1 + 1.0);
    let way_up = curve(low, (c.0 - 2.1 * d, c.1 - 1.3), brow, 12);
    let at = if drops > 0.0 {
        let p = along(brow, fell, drops);
        (p.0, p.1 - 0.9 * bump(drops))
    } else {
        along_path(&way_up, lifts).0
    };
    if b > 1.1 && ball.is_some() {
        let mut t = Tool::new(
            Place::facing(up(at, MID + 0.6), d * (0.25 - 1.0 * (1.0 - lifts) + 2.3 * drops)).scaled(done, done),
        );
        t.slab(
            &[(-0.34, -0.3), (0.3, -0.36), (0.42, 0.1), (0.08, 1.05), (-0.25, 0.35)],
            ICE,
        )
        .taper(&[(-0.12, 0.2), (0.04, 0.7)], 0.07, 0.04, WHITE)
        .flat();
        fx.tool(t);
    }
    if let (Some(_), true) = (ball, b > 0.95) {
        let open = pop(s.on(0.95, 1.15)) * (1.0 - bump(s.on(1.3, 1.42)));
        let look = if b < 1.6 {
            (-0.8 * d, 0.0)
        } else if b < 3.05 {
            (-0.1 * d, 1.0)
        } else if b < 3.4 {
            (0.8 * d, -0.8)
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
    let mut m = comes(fx, s, foot(touch(0)), lean - 0.6 * d);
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
    if !you.gone {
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
    for i in 0..4 {
        let a = TAU * (3.5 * goes) + if i == 0 || i == 3 { 0.0 } else { PI };
        let walks = f64::from(goes > 0.0 && goes < 1.0);
        leg(&mut t, i, 0.4 * sin(a) * walks, 0.3 * cos(a).max(0.0) * walks);
        // where they broke off
        let x = LEGS[i].0;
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
    if you.gone {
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
const STANDS: f64 = 3.7;
const DOORS: f64 = 5.25;
const RAIL: f64 = 2.0;
const ARM: f64 = 2.15;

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
    /// Where his mallet points: 0 straight at the bell, above 0 up (radians).
    arm: f64,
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
        (0.3 + ARM * cos(self.arm), 1.85 + ARM * sin(self.arm))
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
        t.taper(&[out(0.4), out(ARM)], 0.12, 0.12, WOOD)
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
    let ducks = eio(s.on(1.72, 1.95)) * (1.0 - eio(s.on(2.3, 2.5)));
    let both = fade(s.since(3.0), 0.5);
    let worn = pop(s.on(-3.35, -3.1));
    let off_ = ei(s.on(3.6, 4.1));
    let hang = (c.0 + 1.5 * sin(swing), c.1 + 0.62 * ducks + 0.25 * swing.abs());
    if there {
        if let Some(ball) = you.ball {
            fx.pose(
                ball,
                Pose {
                    off: (hang.0 - c.0, hang.1 - c.1),
                    roll: -swing * 40.0,
                    squash: if both > 0.01 { -0.4 * both } else { -0.16 * ducks },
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
    for i in 0..2usize {
        let near = i == 0;
        let x = if near { -d } else { d };
        let from = lerp(DOORS, STANDS, eio(s.on(-2.0, -1.55)));
        if b < -2.05 {
            continue;
        }
        // on the bell; and beside it
        let mut on: Vec<f64> = if near { vec![0.0] } else { vec![1.0] };
        let mut lunge = 0.0;
        let mut hit = f64::MAX;
        match felled {
            Some((who, t)) => {
                if who == i {
                    hit = t;
                } else {
                    // through the gap
                    on.push(t);
                    lunge = 3.55 * eio(s.on(t - 0.5, t)) * (1.0 - eio(s.on(t + 0.5, t + 1.0)));
                }
            }
            None => {
                on.push(3.0);
                if near {
                    on.push(misses);
                    lunge = 2.15 * eio(s.on(1.55, misses)) * (1.0 - eio(s.on(2.3, 2.6)));
                } else {
                    hit = misses;
                    // he was just coming for his own next one
                    lunge = 1.45 * eio(s.on(1.55, 1.9)) * (1.0 - eio(s.on(2.45, 2.75)));
                }
                lunge += 0.15 * s.on(2.8, 3.0);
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
            arm = lerp(arm, 0.16, swung);
        }
        let falls = match felled {
            Some((who, t)) if who == i => s.on(t + 0.08, t + 0.6),
            Some(_) => 0.0,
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
        } else if near && felled.is_none() && (2.1..2.9).contains(&b) {
            (0.0, 1.25)
        } else if falls > 0.0 {
            (0.0, 1.2)
        } else {
            (0.8, 1.0)
        };
        let at = (c.0 + x * (from - lunge), y - 0.02);
        // (he stands behind a ball that is in his way)
        let others = s.foes.iter().chain(&s.mates).filter(|o| Some(o.ball) != you.ball);
        let blocked = others.into_iter().any(|o| dist(o.at, (at.0, at.1 - 1.4)) < 2.4);
        let man = Man {
            at: up(
                at,
                if blocked && lunge < 0.1 {
                    LOW
                } else {
                    MID + if near { 0.55 } else { 0.4 }
                },
            ),
            flip: x > 0.0,
            turned: s.on(-2.05, -1.65),
            fallen: fell,
            arm,
            nod: 0.5 * struck + 0.05 * ring(since - 0.2, 5.0, 0.5),
            look,
            open,
            coat: coats[i],
        };
        man.draw(fx);
        if falls >= 1.0 {
            let lies = (at.0 + x * 1.8, at.1 - 0.2);
            let t = if felled.is_some() { hit + 0.6 } else { 3.5 };
            fx.dust(lies, 2.2, seg(s.since(t), 0.0, 0.4), s.seed + i as u64);
        }
        if since >= 0.0 {
            let nose = (at.0 - x * 0.6, at.1 - 2.4);
            fx.star(up(nose, MID + 0.9), 1.3, GOLD_HI, since, s.seed + 21);
        }
    }
}

/// What it leaves: the twelve strokes of a clock's face, worn into the page round the place.
fn dial(fx: &mut Fx, s: &Strike) {
    let c = you(s).c;
    if s.b < 3.0 || !fx.seen(c, 4.0) {
        return;
    }
    let a = 0.75 * s.on(3.0, 3.6);
    let mut pen = fx.paper();
    for i in 0..12 {
        let an = f64::from(i) * TAU / 12.0;
        let long = if i % 3 == 0 { 0.6 } else { 0.32 };
        pen.line(polar(c, an, 2.75), polar(c, an, 2.75 + long), 0.2, hex(0x4a2c1c), a);
    }
}

// ---- HAIRLINE: the crack that hunts

/// The crack's way over the page: its points, how far along it each is, and how far it has got at which beat.
struct Hunt {
    pts: Vec<P>,
    long: Vec<f64>,
    keys: Vec<(f64, f64)>,
    /// Where it stops in front of the first one, which looks there for it.
    front: P,
    /// The ball whose mat it goes under at the end, and the piece of the page it breaks off.
    first: Option<(usize, P)>,
    /// Which of its points lie under that mat.
    under: (usize, usize),
    piece: Vec<P>,
    /// Its other side, which cracks by itself as it goes, and where it lies on the page's edge.
    side: Vec<P>,
    bay: (f64, f64),
    way: f64,
}

/// The beats it is at the mat again, and at the page's edge.
const UNDER: (f64, f64) = (1.75, 2.2);
const SNAP: f64 = 3.0;

impl Hunt {
    /// It goes on to `p`, straight, and is there at the beat `b`.
    fn to(&mut self, p: P, b: f64) {
        let (q, l) = (
            self.pts.last().copied().unwrap_or(p),
            self.long.last().copied().unwrap_or(0.0),
        );
        let far = dist(q, p);
        let n = (far / 0.55).ceil().max(1.0);
        for i in 1..=n as u32 {
            let u = f64::from(i) / n;
            self.pts.push(along(q, p, u));
            self.long.push(l + far * u);
        }
        self.keys.push((b, l + far));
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

    /// The jagged line of it from its start to `far` along.
    fn line(&self, far: f64, seed: u64) -> Vec<P> {
        let mut out = Vec::new();
        for i in 0..self.pts.len() {
            if self.long[i] > far {
                break;
            }
            let (p, q) = (self.pts[i.saturating_sub(1)], self.pts[(i + 1).min(self.pts.len() - 1)]);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let by = side * (0.13 + 0.17 * rnd(seed, i as u64)) * f64::from(i > 0);
            out.push(off(self.pts[i], angle(p, q), 0.12 * rnd2(seed + 1, i as u64), by));
        }
        if let Some(head) = self.head(far) {
            out.push(head.0);
        }
        out
    }

    /// The point `far` along its way, and which way it goes there.
    fn head(&self, far: f64) -> Option<(P, f64)> {
        let i = self.long.partition_point(|&l| l <= far);
        let (a, b) = (self.pts.get(i.checked_sub(1)?)?, self.pts.get(i));
        let Some(b) = b else {
            let before = self.pts.get(i.checked_sub(2)?)?;
            return Some((*a, angle(*before, *a)));
        };
        let (la, lb) = (self.long[i - 1], self.long[i]);
        Some((along(*a, *b, (far - la) / (lb - la).max(1e-9)), angle(*a, *b)))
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

/// Its whole way: from the mallet's tap to the first one's mat, round it and at its back; to the next, and the next;
/// back under the first one's mat, and along the page's lower edge, a piece of which comes off.
fn hunt(s: &Strike) -> Hunt {
    let all = prey(s);
    let c1 = all.first().map_or(s.to, |b| b.at);
    let way = angle(s.me, c1);
    let p0 = polar(s.me, way, 2.2);
    let mut h = Hunt {
        pts: vec![p0],
        long: vec![0.0],
        keys: Vec::new(),
        front: polar(c1, way, -2.25),
        first: all.first().filter(|b| !b.popped).map(|b| (b.ball, b.at)),
        under: (0, 0),
        piece: Vec::new(),
        side: Vec::new(),
        bay: (0.0, 0.0),
        way,
    };
    let room = dist(p0, h.front);
    h.to(polar(p0, way, (0.22 * room).min(1.3)), -3.97);
    h.keys.push((-3.05, (0.22 * room).min(1.3)));
    h.to(polar(p0, way, (0.42 * room).min(2.5)), -2.75);
    h.keys.push((-2.0, (0.42 * room).min(2.5)));
    let front = h.front;
    h.to(front, -1.45);
    h.keys.push((-1.2, h.long[h.long.len() - 1]));
    // round the mat, on the side with more of the page
    let turns = if c1.1 > 0.5 * s.page.1 { 1.0 } else { -1.0 } * if cos(way) >= 0.0 { 1.0 } else { -1.0 };
    for i in 1..=6 {
        let u = f64::from(i) / 6.0;
        h.to(polar(c1, way + PI + turns * PI * u, 2.25), lerp(-1.2, -0.45, u));
    }
    h.keys.push((-0.14, h.long[h.long.len() - 1]));
    h.to(polar(c1, way, 1.0), 0.0);
    let mut last = 0.0;
    for b in all.iter().skip(1) {
        let from = h.pts.last().copied().unwrap_or(c1);
        let at = 0.5 * b.slot as f64;
        h.keys.push((last + 0.08, h.long[h.long.len() - 1]));
        h.to(polar(b.at, angle(b.at, from), 1.0), at);
        last = at;
    }
    // home by way of the first one, under whose mat it goes, from behind again
    h.keys.push(((last + 0.4).min(1.3), h.long[h.long.len() - 1]));
    let enters = polar(c1, way + 0.45 * turns, 2.1);
    let from = h.pts.last().copied().unwrap_or(c1);
    if last < 0.1 {
        h.to(polar(c1, way + 0.2 * turns, 3.6), 1.15);
    } else {
        let (mid, a) = (along(from, enters, 0.45), angle(from, enters));
        let out = if dist(polar(mid, a + PI / 2.0, 1.0), c1) > dist(polar(mid, a - PI / 2.0, 1.0), c1) {
            1.0
        } else {
            -1.0
        };
        h.to(
            polar(mid, a + out * PI / 2.0, 1.3),
            lerp(last + 0.4, UNDER.0, 0.5).max(1.45),
        );
    }
    h.to(enters, UNDER.0);
    h.under.0 = h.pts.len();
    h.to((c1.0 - 0.7 * cos(way).signum(), c1.1 + 1.85), UNDER.1);
    h.under.1 = h.pts.len();
    // the page's edge: where nobody stands
    let foot = s.page.1;
    let balls = || s.foes.iter().chain(&s.mates).map(|o| o.at);
    let depth = |g: f64| -> f64 {
        balls()
            .filter(|p| (p.0 - c1.0) * g > -1.6 && (p.0 - c1.0) * g < 6.8)
            .map(|p| p.1 + 1.85)
            .fold(foot - 2.7, f64::max)
    };
    let to_foes = s.dir();
    let g = if depth(-to_foes) + 0.3 < depth(to_foes) {
        -to_foes
    } else {
        to_foes
    };
    let top = depth(g).min(foot - 0.9);
    let turn_at = (c1.0 - 0.7 * cos(way).signum(), top);
    h.to(turn_at, 2.5);
    let cut = h.pts.len() - 1;
    h.to((c1.0 + 5.2 * g, top + 0.25), 2.85);
    h.to((c1.0 + 6.0 * g, foot + 0.2), SNAP);
    let line = h.line(f64::MAX, s.seed);
    h.bay = (c1.0 - 0.9 * g, c1.0 + 6.0 * g);
    let start = line[cut];
    for i in 0..=5 {
        let p = along(start, (h.bay.0, foot + 0.2), f64::from(i) / 5.0);
        let side = if i % 2 == 0 { 0.17 } else { -0.17 };
        h.side.push((p.0 + side * f64::from(i > 0), p.1));
    }
    h.piece = line[cut..line.len() - 1].to_vec();
    h.piece.extend([(h.bay.1, foot + 1.2), (h.bay.0, foot + 1.2)]);
    h.piece.extend(h.side.iter().rev());
    h
}

/// The crack itself, as far as `far`: black, with a white lip, thin where it is old. `sniffs` is how far it moves its
/// two feelers as it stops and thinks (none below 0).
struct Crack {
    /// The one that opens by itself as the piece breaks off.
    side: Vec<P>,
    /// Where a mat lies on it.
    under: (usize, usize),
    line: Vec<P>,
    twigs: Vec<[P; 2]>,
}

/// Half as wide as the crack is where it is old and at its head, and how far its white lip stands out.
const WIDE: (f64, f64) = (0.08, 0.2);
const LIP: f64 = 0.12;

/// Half as wide as it is at its point `i` of `n`: it is thick where it is awake.
fn wide(i: usize, n: usize) -> f64 {
    lerp(WIDE.0, WIDE.1, 1.0 - seg((n - i) as f64, 5.0, 30.0))
}

impl Crack {
    fn of(h: &Hunt, s: &Strike, far: f64, sniffs: f64) -> Crack {
        let line = h.line(far, s.seed);
        let mut twigs: Vec<[P; 2]> = Vec::new();
        for (i, p) in line.iter().enumerate().skip(2) {
            if i + 2 < line.len() && !(h.under.0..h.under.1).contains(&i) && rnd(s.seed + 2, i as u64) < 0.3 {
                let a = angle(line[i - 1], *p) + if i % 2 == 0 { 0.9 } else { -0.9 };
                twigs.push([*p, polar(*p, a, 0.45 + 0.4 * rnd(s.seed + 3, i as u64))]);
            }
        }
        if let (Some((tip, way)), true) = (h.head(far), sniffs >= 0.0) {
            for side in [-1.0, 1.0] {
                let a = way + side * (0.55 + 0.35 * sin(s.t * 9.0 + side) * sniffs);
                twigs.push([tip, polar(tip, a, 0.6)]);
            }
        }
        Crack {
            side: if far >= h.long[h.long.len() - 1] - 0.01 {
                h.side.clone()
            } else {
                Vec::new()
            },
            under: h.under,
            line,
            twigs,
        }
    }

    /// On the run: it is seen in every light, and it goes over a mat to get at a ball.
    fn runs(&self, fx: &mut Fx, lip: f64, lies_on_it: bool) {
        let n = self.line.len();
        let line: Vec<(P, f64)> = (self.line.iter().enumerate()).map(|(i, &p)| (p, wide(i, n))).collect();
        let (a, z) = if lies_on_it {
            self.under
        } else {
            (line.len(), line.len())
        };
        let (a, z) = (a.min(line.len()), z.min(line.len()));
        for (out, col) in [(lip, WHITE), (0.0, INK)] {
            for part in [&line[..a], &line[z..]] {
                let part: Vec<(P, f64)> = part.iter().map(|q| (q.0, q.1 + out)).collect();
                fx.band(0.15, part, col, 0.0, false, 1.0);
            }
            let side: Vec<(P, f64)> = self.side.iter().map(|&p| (p, 0.12 + out)).collect();
            fx.band(0.15, side, col, 0.0, false, 1.0);
            for t in &self.twigs {
                fx.band(
                    0.15,
                    vec![(t[0], 0.1 + out), (t[1], 0.04 + 0.7 * out)],
                    col,
                    0.0,
                    false,
                    1.0,
                );
            }
        }
    }

    /// And as it lies in the paper to the end of the match.
    fn lies(&self, fx: &mut Fx) {
        let mut pen = fx.paper();
        for (out, col) in [(LIP, WHITE), (0.0, INK)] {
            for (i, q) in self.line.windows(2).enumerate() {
                pen.line(q[0], q[1], 2.0 * (wide(i, self.line.len()) + out), col, 1.0);
            }
            pen.stroke(&self.side, 0.24 + 2.0 * out, 0.24 + 2.0 * out, col, 1.0);
            for t in &self.twigs {
                pen.stroke(t, 0.2 + 2.0 * out, 0.08 + 1.4 * out, col, 1.0);
            }
        }
    }
}

/// The lines of a spider's web round `at`, `r` out, its middle moved by `by`: spokes, and two rounds.
fn web(at: P, r: f64, by: P, seed: u64) -> Vec<Vec<P>> {
    const N: u64 = 9;
    let mid = (at.0 + by.0, at.1 + by.1);
    let spoke = |i: u64| {
        let a = (i as f64 + 0.5 * rnd2(seed, i % N)) * TAU / N as f64;
        polar(at, a, r)
    };
    let mut out: Vec<Vec<P>> = (0..N).map(|i| vec![mid, spoke(i)]).collect();
    for k in [0.36, 0.7] {
        out.push(
            (0..=N)
                .map(|i| along(mid, spoke(i), k + 0.08 * rnd2(seed + 1, i % N)))
                .collect(),
        );
    }
    out
}

/// HAIRLINE: ting, a crack as long as a finger; and it has got a taste for it.
fn hairline(fx: &mut Fx, s: &Strike) {
    let (b, d) = (s.b, s.dir());
    fx.no_launch();
    let h = hunt(s);
    let far = h.got(b);
    let head = h.head(far).map_or(s.to, |q| q.0);
    let thinks = (bump(s.on(-3.0, -2.0)) + bump(s.on(-1.45, -1.2)) + bump(s.on(-0.5, -0.12))).min(1.0);
    let sniffs = if b < SNAP { 0.25 + thinks } else { -1.0 };
    if b >= SNAP {
        breaks_off(fx, &h, s);
    }
    Crack::of(&h, s, far, sniffs).runs(fx, LIP * (1.0 - s.on(3.8, 4.4)), b > UNDER.1 + 0.2 && h.first.is_some());
    // every ball looks where it is; but the first one, who looks where it was
    let struck = prey(s);
    let shy = 1.0 - s.on(3.6, 3.9);
    let first = struck.first().map(|q| q.ball);
    for o in s.foes.iter().chain(&s.mates) {
        let hit = struck.iter().find(|q| q.ball == o.ball).copied();
        if hit.is_some_and(|q| q.popped && q.landed())
            || s.blows.iter().any(|q| q.ball == o.ball && q.popped && q.landed())
        {
            continue;
        }
        let mine = first == Some(o.ball);
        if o.ball == s.who && b < -3.5 {
            continue;
        }
        let to = if mine && (-1.2..0.0).contains(&b) {
            h.front
        } else {
            head
        };
        let a = angle(o.at, to);
        let bends = 0.28 * pop(s.on(-3.95, -3.6)) * (1.0 - s.on(-2.0, -1.6));
        let since = hit.map_or(-1.0, |q| q.age);
        // it lifts its mat for it
        let lifts = if mine && !h.pts.is_empty() {
            eio(s.on(UNDER.0 - 0.3, UNDER.0 - 0.05)) * (1.0 - eio(s.on(UNDER.1, UNDER.1 + 0.25)))
        } else {
            0.0
        };
        let mut by = polar((0.0, 0.0), a, bends);
        by.1 -= 0.75 * lifts;
        if by != (0.0, 0.0) {
            fx.pose(
                o.ball,
                Pose {
                    off: by,
                    lift: 0.7 * lifts,
                    ..Pose::REST
                },
            );
        }
        if lifts > 0.02 {
            fx.no_mat(o.ball);
            let glass = hit.map_or(s.col, |q| q.glass);
            card(fx, up((o.at.0 + by.0, o.at.1 + by.1), 0.3 + 0.9 * lifts), 0.0, glass);
        }
        let open = pop(s.on(-3.85, -3.6)) * shy * (1.0 - fade(since - 0.05, 0.45)).max(0.0);
        let near = 1.0 - seg(dist(o.at, head), 1.5, 5.0);
        let glass = if s.foes.iter().any(|f| f.ball == o.ball) {
            hit.map_or(CREAM_LO, |q| q.glass)
        } else {
            s.col
        };
        let eyes = Eyes {
            open,
            wide: 0.95 + if mine && b < 0.0 { 0.0 } else { 0.3 * near },
            ..Eyes::to((cos(a), -sin(a)), mix(glass, INK, 0.4))
        };
        let p = (o.at.0 + by.0, o.at.1 + by.1);
        if hit.is_some() && since >= 0.0 {
            // its glass is a spider's web
            let from = off(
                (0.0, 0.0),
                angle(o.at, hit.map_or(o.at, |_| head_at(&h, hit))),
                0.4,
                0.0,
            );
            for line in web(p, 0.97, from, s.seed + o.ball as u64) {
                let pts: Vec<(P, f64)> = line.into_iter().map(|q| (q, 0.055)).collect();
                fx.band(
                    MID + 0.12,
                    pts.iter().map(|q| (q.0, 0.1)).collect::<Vec<_>>(),
                    WHITE,
                    0.0,
                    false,
                    0.9 * shy,
                );
                fx.band(MID + 0.15, pts, INK, 0.0, false, shy);
            }
        }
        if b > -3.8 {
            eyes.draw(fx, up(p, MID + 0.3), 0.9, 0.0);
        }
    }
    for q in &struck {
        if q.landed() {
            ting(fx, head_at(&h, Some(q)), angle(q.at, head_at(&h, Some(q))), q.now);
        }
    }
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
    ting(fx, p0, -PI / 2.0 - 0.6 * d, s.since(-4.0));
    m.draw(fx);
}

/// The dark under the page, and the page's paper as it is lit when a match is nearly over.
const DESK: Col = hex(0x1c0f12);
const PAGE: Col = hex(0xc4552c);

/// The piece of the page comes off, staves and all, and slides away over the desk; where it was the page has a bay.
fn breaks_off(fx: &mut Fx, h: &Hunt, s: &Strike) {
    let (from, to) = h.bay;
    let foot = s.page.1;
    let g = (to - from).signum();
    // the bay goes through the page's own edge
    let shuts = 1.0 - ei(s.on(4.0, 4.45));
    let bay = |x: f64| lerp(0.5 * (from + to), x, shuts);
    let mut t = Tool::new(Place::page(0.05));
    t.slab(
        &[
            (bay(from), foot - 0.3),
            (bay(to), foot - 0.3),
            (bay(to + 0.1 * g), foot + 0.42),
            (bay(from - 0.1 * g), foot + 0.42),
        ],
        DESK,
    )
    .flat();
    fx.tool(t);
    let u = s.on(SNAP, SNAP + 0.9);
    if u >= 1.0 {
        return;
    }
    let mid = (0.5 * (from + to), foot - 0.9);
    let (a, by) = (0.32 * g * eo(u) * u, (0.9 * g * u, 0.3 * eo(5.0 * u) + 5.5 * ei(u)));
    let k = 1.0 - 0.15 * u;
    let put = |p: P| {
        let (x, y) = ((p.0 - mid.0) * k, (p.1.min(foot + 0.25) - mid.1) * k);
        (
            mid.0 + by.0 + x * cos(a) - y * sin(a),
            mid.1 + by.1 + x * sin(a) + y * cos(a),
        )
    };
    let edge: Vec<P> = h.piece.iter().map(|&p| put(p)).collect();
    let mut t = Tool::new(Place::page(0.2));
    t.slab(&edge, PAGE).flat();
    // its staves, and its torn white edges
    for i in 0..4 {
        let y = foot - 0.45 - 0.33 * f64::from(i);
        t.taper(
            &[put((from + 0.6 * g, y)), put((to - 0.7 * g, y))],
            0.04,
            0.04,
            mix(PAGE, INK, 0.55),
        )
        .flat();
    }
    let top = h.piece.len() - h.side.len() - 2;
    t.taper(&edge[..top], 0.1, 0.1, CREAM).flat();
    t.taper(&edge[top + 2..], 0.1, 0.1, CREAM).flat();
    t.taper(&[put((from, foot + 0.1)), put((to, foot + 0.1))], 0.13, 0.13, CREAM)
        .flat();
    fx.tool(t);
    fx.dust((mid.0, foot - 1.2), 2.6, seg(s.since(SNAP), 0.0, 0.4), s.seed + 8);
    fx.scraps(
        up((mid.0, foot - 1.5), 0.5),
        s.since(SNAP),
        0.7,
        8,
        4.0,
        mix(PAGE, CREAM, 0.5),
        s.seed + 9,
    );
}

/// The place on the rim of the ball that `hit` strikes where the crack gets it.
fn head_at(h: &Hunt, hit: Option<&Blow>) -> P {
    let Some(q) = hit else { return h.front };
    h.head(h.got(0.5 * q.slot as f64)).map_or(q.at, |p| p.0)
}

/// What it leaves: the crack from end to end, the piece of the page that is gone, and the web of glass dust where a
/// ball was.
fn crack_stays(fx: &mut Fx, s: &Strike) {
    let h = hunt(s);
    if s.b >= SNAP && fx.seen(h.piece[0], 9.0) {
        fx.paper().poly(&h.piece, DESK, 1.0);
    }
    if s.b >= 3.7 {
        Crack::of(&h, s, f64::MAX, -1.0).lies(fx);
    }
    for q in prey(s).into_iter().filter(|q| q.popped && q.landed()) {
        for line in web(
            q.at,
            2.5 * eo(seg(q.age, 0.0, 0.25)),
            (0.0, 0.0),
            s.seed + q.ball as u64,
        ) {
            fx.paper()
                .stroke(&line, 0.2, 0.2, INK, 0.45)
                .stroke(&line, 0.12, 0.12, WHITE, 1.0);
        }
    }
}
