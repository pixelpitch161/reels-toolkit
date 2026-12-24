//! The end of a fight. It has won: a red curtain closes behind it, it curtsies so deep that its ball bonks on the floor, and it is
//! buried in roses until only a leg pokes out for the very last one. Then it bursts out of the heap, which is its skirt from
//! now on. It has lost: the longest death in ballet. The layers of its skirt fall off one by one like plates, it sinks and is
//! dead; it gets up again, runs over to the other side and dies there once more, better, one leg goes up, the toes catch a
//! bunch of flowers, and then the glass breaks. That does not keep the leg from an encore or two.
//!
//! Every time in here is in seconds from the end of the K.O.'s freeze ([`Won`], [`Lost`]). A tail that is short is played
//! faster and leaves something out; a long one gives the heap of roses time for a curtsey of its own.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::img::Img;
use bf_picture::look::Phase;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Scene};
use super::body::{Arm, Body, Leg, Part, RIG_R, UNDER, UP_CURTSEY, hoop, wide};
use super::catch::bouquet;
use super::drapes::{self, Drapes};
use super::lay::{Board, Lay, P2, Rgb, Tone};
use super::pen::{self, W2, arc, deep, lerp, lerp_p, lerp2, polar, pop, ppu, rnd, spring, ss};
use super::soldier::bang;

/// How many roses it gets, how wide the heap is to each side and how high (rig pixels), how long one flies.
const ROSES: usize = 96;
const HEAP: P2 = (68.0, 82.0);
const FLIGHT: f64 = 0.62;
/// How far behind it the curtain hangs (ring units, down the picture).
const BEHIND: f64 = 0.62;
/// How long it takes from where the K.O. has caught it.
const DOWN: f64 = 0.42;
/// How long one curtsey of the heap is.
const DANCE: f64 = 3.6;
/// How far its feet lift it off the floor for that (rig pixels).
const LEGGY: f64 = 23.0;
/// How much lower and wider the heap is as a skirt, and how far the middle of its ball is over it then (rig pixels).
const SKIRT: P2 = (0.2, 0.36);
const OVER: f64 = 15.0;
/// How long an encore of the leg is, and from when to when they come.
const ENCORE: f64 = 1.7;
const ENCORES: (f64, f64) = (1.5, 2.9);
/// How deep in the picture whatever lies flat on the floor is: under everybody.
const FLOOR: f64 = 900.0;
/// Into how many pieces its ball breaks.
const PIECES: u64 = 20;

/// What it does when it has won.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in super::super) struct Won {
    /// The curtain begins to close, and is shut.
    pub shut: [f64; 2],
    /// It begins its curtsey; its ball hits the floor; it comes up again.
    pub bow: f64,
    pub bonk: f64,
    pub up: f64,
    /// The first rose lands, and the last: it is buried.
    pub roses: [f64; 2],
    /// The leg comes out of the heap, has the very last rose between its toes, and is in again.
    pub leg: Option<[f64; 3]>,
    /// It bursts out of the heap, gets up in it on two feet and curtsies: from when to when, each time.
    pub dances: Vec<[f64; 2]>,
    /// The curtain goes up, and it goes home.
    pub home: f64,
}

/// What it does when it has lost.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in super::super) struct Lost {
    /// The first layer of its skirt falls, and the last.
    pub plates: [f64; 2],
    /// It is dead for the first time; it gets up again; it is on the other side.
    pub first: Option<[f64; 3]>,
    /// It lies flat for good; the leg is up; it has the flowers between its toes; the leg has fallen.
    pub flat: f64,
    pub leg: f64,
    pub catch: f64,
    pub fallen: f64,
    /// The glass cracks, and breaks.
    pub crack: f64,
    pub breaks: f64,
    /// The leg goes up out of the wreck once more: from when to when, each time.
    pub encores: Vec<[f64; 2]>,
    /// The pieces fly together again, and it goes home.
    pub again: f64,
    pub home: f64,
}

/// Its last bow, if there are `home` seconds until it has to go.
pub(in super::super) fn won(home: f64) -> Won {
    const FROM: f64 = 1.2;
    let room = home - 0.15;
    let leg = room > 4.4;
    let wants = if leg { 7.1 } else { 4.8 };
    let q = ((room - FROM) / (wants - FROM)).clamp(0.3, 1.0);
    // (with hardly any time left it stays as it stands, and nothing of this comes)
    let never = if home < 1.75 { 1e4 } else { 0.0 };
    let at = |x: f64| never + FROM + (x - FROM) * q;
    let rest = at(7.3);
    let mut dances = Vec::new();
    if leg && room - rest > 2.4 {
        let n = ((room - rest) / DANCE).round().max(1.0);
        let long = (room - rest) / n;
        dances = (0..n as i32)
            .map(|i| rest + f64::from(i) * long)
            .map(|t| [t, t + long.min(1.25 * DANCE)])
            .collect();
    }
    Won {
        shut: [never + 0.35, never + 1.15],
        bow: at(1.72),
        bonk: at(2.25),
        up: at(2.8),
        roses: [at(1.5), at(4.75)],
        leg: leg.then(|| [at(5.25), at(6.2), at(6.85)]),
        dances,
        home,
    }
}

/// Its death, if there are `again` seconds until the ring puts broken balls together, and `home` until it has to go.
/// After a late K.O. it takes its time all the same, and its pieces have to hurry.
pub(in super::super) fn lost(again: f64, home: f64) -> Lost {
    let long = again > 5.0;
    let wants = if long { 7.2 } else { 4.6 };
    let room = again.max(home - 0.75).max(0.5 * home);
    let q = ((room - 0.1) / wants).clamp(0.05, 1.0);
    let at = |x: f64| x * q;
    let encores = |breaks: f64| -> Vec<[f64; 2]> {
        (0..6)
            .map(|i| breaks + ENCORES.0 + ENCORES.1 * f64::from(i))
            .map(|t| [t, t + ENCORE])
            .take_while(|e| e[1] < again.min(home) - 0.3)
            .collect()
    };
    if long {
        Lost {
            plates: [at(0.6), at(1.5)],
            first: Some([at(2.0), at(2.85), at(3.75)]),
            flat: at(4.45),
            leg: at(5.1),
            catch: at(5.5),
            fallen: at(6.2),
            crack: at(6.45),
            breaks: at(6.85),
            encores: encores(at(6.85)),
            again: again.max(at(6.85)),
            home,
        }
    } else {
        Lost {
            plates: [at(0.5), at(1.15)],
            first: None,
            flat: at(1.9),
            leg: at(2.45),
            catch: at(2.85),
            fallen: at(3.5),
            crack: at(3.7),
            breaks: at(4.05),
            encores: encores(at(4.05)),
            again: again.max(at(4.05) + 0.12 * home.min(2.0)),
            home,
        }
    }
}

/// The end of this fight.
#[derive(Default)]
pub(super) struct Finale {
    k: usize,
    /// Whether it has won, and whether there is an end at all.
    won: bool,
    on: bool,
    w: Won,
    l: Lost,
    /// Where it dies the first time, and where it dies for good.
    lies: [W2; 2],
    /// Which way its legs lie (1: to the right): out of the winner's way the first time, and for good at the winner's feet.
    legs: f64,
    /// Where the ring puts it together again.
    whole: W2,
}

/// The ring-frame point `a` to the right and `d` down the picture.
fn ad(a: f64, d: f64) -> W2 {
    let h = 0.5_f64.sqrt();
    [(a + d) * h, (d - a) * h]
}

/// What goes on in a move that takes from `a` to `b` (0 to 1).
fn part(a: f64, b: f64, t: f64) -> f64 {
    ((t - a) / (b - a).max(1e-3)).clamp(0.0, 1.0)
}

/// The back of one hand on its forehead (the side `x`), the other arm trailing: oh!
fn swoon(x: f64) -> [Arm; 2] {
    let head = Arm::new((22.0 * x, -8.0), (52.0 * x, -26.0), (13.0 * x, -25.0));
    let back = Arm::new((-22.0 * x, -4.0), (-44.0 * x, -2.0), (-58.0 * x, 14.0));
    if x > 0.0 { [back, head] } else { [head, back] }
}

fn arms_mix(a: [Arm; 2], b: [Arm; 2], u: f64) -> [Arm; 2] {
    std::array::from_fn(|i| {
        Arm::new(
            lerp_p(a[i].from, b[i].from, u),
            lerp_p(a[i].by, b[i].by, u),
            lerp_p(a[i].hand, b[i].hand, u),
        )
    })
}

/// A leg of one that lies on its back: `up` 0 flat on the floor, 1 straight up; `curl`: how far its toes are bent over.
fn raised(up: f64, curl: f64) -> Leg {
    let hip = (18.0, 4.0 - 8.0 * up);
    // (0: to the right; a quarter turn: up)
    let a = lerp(0.18, -0.5 * PI + 0.06, up);
    let bent = 0.5 * dmath::sin(PI * up.clamp(0.0, 1.0));
    let knee = polar(hip, a - 0.5 * bent, 27.0);
    let ankle = polar(knee, a + bent, 26.0);
    let toe = polar(ankle, a + bent - 1.1 * curl, 20.0);
    Leg::new(hip, knee, ankle, toe, 1.0).thick(1.05)
}

/// It lies on its back, its legs to the side `x`; `leg`: its free one; `arm`: how far it lifts an arm.
fn flat(n: f64, leg: Leg, arm: f64, x: f64) -> Body {
    let mut b = Body::lying(n);
    b.free = leg;
    let up = Arm::new((-18.0, -16.0), (-30.0, -44.0), (-14.0, -58.0));
    b.arms = arms_mix(b.arms, [up, b.arms[1]], arm);
    if x > 0.0 { b } else { mirrored(b) }
}

/// The same body seen from the other side.
fn mirrored(b: Body) -> Body {
    let p = |q: P2| (-q.0, q.1);
    let leg = |l: Leg| Leg {
        hip: p(l.hip),
        knee: p(l.knee),
        ankle: p(l.ankle),
        toe: p(l.toe),
        calf: -l.calf,
        ..l
    };
    let arm = |a: Arm| Arm::new(p(a.from), p(a.by), p(a.hand));
    let mut m = b;
    (m.lean, m.bend, m.tutu.roll, m.tutu.turn) = (-b.lean, -b.bend, -b.tutu.roll, -b.tutu.turn);
    m.tutu.at = p(b.tutu.at);
    (m.stand, m.free) = (leg(b.stand), leg(b.free));
    m.arms = [arm(b.arms[1]), arm(b.arms[0])];
    (m.tiara.off, m.tiara.turn) = (p(b.tiara.off), -b.tiara.turn);
    m
}

impl Finale {
    /// Seconds since the freeze was over, if it is and the end is ours.
    fn age(&self, s: &Scene<'_>) -> Option<f64> {
        let ours =
            self.on && s.phase == Phase::Tail && (self.won || !s.p.looks.get(s.p.win).is_some_and(|l| l.takes_ko()));
        ours.then_some(s.now - s.p.t_hs)
    }

    /// Whether its ball is in one piece although it has lost (`t`: the video's time).
    pub fn whole(&self, p: &PictureCtx, t: f64) -> bool {
        self.on && !self.won && t - p.t_hs < self.l.breaks
    }

    /// The first `DOWN` seconds: from where the K.O. has caught it to the spot `to`.
    fn come(s: &mut Scene<'_>, age: f64, to: W2) {
        let Some(from) = s.left else {
            s.me = to;
            return;
        };
        let u = part(0.0, DOWN, age);
        let far = dmath::hypot(to[0] - from.at[0], to[1] - from.at[1]).min(3.0);
        let hop = if far > 0.4 || from.z > 0.3 {
            0.35 + 0.3 * far
        } else {
            0.0
        };
        s.me = lerp2(from.at, to, u * (2.0 - u));
        s.pose.me_z = from.z * (1.0 - u * u) + 4.0 * hop * u * (1.0 - u);
        s.aloft = u < 1.0 && s.pose.me_z > 1.5;
    }

    /// Lets the pose of the K.O. go over into `b`.
    fn from_ko(s: &Scene<'_>, age: f64, b: Body) -> Body {
        match s.left.and_then(|l| l.body) {
            Some(was) if age < DOWN => Body::mix(&was, &b, ss(0.0, 0.8 * DOWN, age)),
            _ => b,
        }
    }

    // ------------------------------------------------------------------ it has won

    /// How it stands on the stage.
    fn bows(&self, s: &Scene<'_>, age: f64) -> Body {
        let n = s.pose.layers.max(1) as f64;
        let w = &self.w;
        // to the middle on tiptoe, and the arms go out for the house
        let mut b = Body::tiptoe(n, 4.6 * s.t / s.beat);
        let go = dmath::sin(PI * part(0.0, 1.7, age));
        let x = s.left.map_or(0.0, |l| l.at[0] - l.at[1]).clamp(-3.0, 3.0) / 3.0;
        b.lean = -0.16 * x * go;
        b.tutu.roll = 0.6 * 0.16 * x * go;
        let b = Finale::from_ko(s, age, b);
        if age < w.bow - 0.28 {
            return b;
        }
        // tall, on one toe, and then down, and down
        let u = part(w.bow - 0.28, w.bow, age);
        let mut b = Body::mix(&b, &Body::stand(n), pop(u));
        if age < w.bow {
            b.up += 5.0 * u;
            return b;
        }
        let mut low = Body::curtsey(n);
        let fall = part(w.bow, w.bonk, age);
        let up = pop(part(w.up, w.up + 0.3, age));
        // how far its ball is over the floor in the deepest of all curtsies
        let sunk = if age < w.up {
            ss(0.55, 1.0, fall) * ss(0.55, 1.0, fall)
        } else {
            1.0 - up
        };
        let hop = if age >= w.bonk && age < w.up {
            // it bounces on it, twice
            6.0 * dmath::exp(-7.0 * (age - w.bonk)) * dmath::sin(TAU * 2.6 * (age - w.bonk)).abs()
        } else {
            0.0
        };
        low.up = lerp(UP_CURTSEY - 16.0, 14.0, sunk) + hop;
        low.tutu.at.1 -= 13.0 * sunk;
        low.tutu.ry += 5.0 * sunk;
        low.stand = low.stand.moved((0.0, -16.0 * sunk));
        low.free = low.free.moved((0.0, -16.0 * sunk));
        let jolt = spring(age - w.bonk, 3.2, 6.0);
        if age >= w.bonk && age < w.up {
            low.sx *= 1.0 + 0.2 * jolt;
            low.sy *= 1.0 - 0.2 * jolt;
            low.tutu.droop = 9.0 * jolt;
            // it sees stars
            low.arms = wide(16.0 + 5.0 * dmath::sin(TAU * 3.0 * age));
        }
        // the tiara has slipped; a hand puts it straight, and then it bows to the left and to the right
        let slip = ss(0.0, 0.08, age - w.bonk) * (1.0 - ss(w.up + 0.42, w.up + 0.52, age));
        low.tiara.turn += 0.52 * slip;
        low.tiara.off.0 += 11.0 * slip;
        if age > w.up {
            let v = age - w.up;
            let hand = pop(part(0.12, 0.34, v)) * (1.0 - ss(0.6, 0.8, v));
            low.arms[1] = arms_mix(
                low.arms,
                [low.arms[0], Arm::new((21.0, -10.0), (52.0, -34.0), (17.0, -27.0))],
                hand,
            )[1];
            let nod = ss(0.75, 1.0, v) * dmath::sin(TAU * (v - 0.75) / 1.5);
            low.lean = 0.2 * nod;
            low.tutu.roll -= 0.1 * nod;
            low.up -= 5.0 * nod.abs();
        }
        let v = ss(0.0, 0.62, fall);
        Body::mix(&b, &low, v)
    }

    /// Whether it is all under the roses at `age`.
    fn buried(&self, age: f64) -> bool {
        self.won && age >= self.w.roses[1] + 0.05
    }

    /// How far it has burst out of the heap (0: it is in there).
    fn risen(&self, age: f64) -> f64 {
        self.w.dances.first().map_or(0.0, |d| pop(part(d[0], d[0] + 0.3, age)))
    }

    /// How far it is to the side of where it stood (rig pixels), and which way it runs.
    fn runs(&self, age: f64) -> (f64, f64) {
        for (i, &[a, b]) in self.w.dances.iter().enumerate() {
            if age < a || age >= b {
                continue;
            }
            let u = (age - a) / (b - a).max(0.1);
            let x = if i % 2 == 0 { -1.0 } else { 1.0 };
            // there, back past the middle, and home, in tiny steps
            let go = lerp(0.0, 46.0, ss(0.12, 0.30, u)) - 92.0 * ss(0.33, 0.58, u) + 46.0 * ss(0.61, 0.74, u);
            let way = if (0.12..0.30).contains(&u) || (0.61..0.74).contains(&u) {
                1.0
            } else if (0.33..0.58).contains(&u) {
                -1.0
            } else {
                0.0
            };
            return (x * go, x * way);
        }
        (0.0, 0.0)
    }

    /// How it stands in the heap, which is its skirt now.
    fn blooms(&self, age: f64) -> Body {
        let ((_, dy), (_, sy), _) = self.stands(age);
        let out = self.risen(age);
        let mut b = Body::stand(1.0);
        b.tutu.open = 0.0;
        // (its legs are the heap's)
        b.stand = b.stand.moved((0.0, -30.0));
        b.free = b.stand;
        b.up = lerp(24.0, HEAP.1 * sy + dy + OVER, out);
        let first = self.w.dances.first().map_or(0.0, |d| age - d[0]);
        let j = spring(first - 0.12, 3.2, 6.0) * f64::from(u8::from(first > 0.12));
        (b.sx, b.sy) = (1.0 - 0.12 * j, 1.0 + 0.12 * j);
        let (_, way) = self.runs(age);
        // here I am! and then to every side of the house
        let hurry = way.abs();
        let open = wide(-8.0 + 5.0 * dmath::sin(TAU * 0.8 * age));
        b.arms = arms_mix(hoop(), open, ss(0.7, 1.0, first));
        let trail = if way > 0.0 { swoon(1.0) } else { swoon(-1.0) };
        b.arms = arms_mix(b.arms, trail, 0.8 * hurry);
        b.bend = 0.13 * way;
        for &[a, z] in &self.w.dances {
            let u = part(a, z, age);
            let bow = pop(part(0.77, 0.84, u)) * (1.0 - pop(part(0.90, 0.96, u)));
            b.arms = arms_mix(b.arms, wide(16.0), bow);
            b.bend += 0.2 * bow;
        }
        b
    }

    /// When rose `i` lands.
    fn lands(&self, i: usize) -> f64 {
        let v = i as f64 / (ROSES - 1) as f64;
        lerp(self.w.roses[0], self.w.roses[1], v.sqrt() * (0.75 + 0.25 * v))
    }

    /// How the heap stands: moved aside and up, wide and tall, and how far it is on its feet.
    fn stands(&self, age: f64) -> (P2, P2, f64) {
        let w = &self.w;
        let (mut off, mut size, mut feet) = ((0.0, 0.0), (1.0, 1.0), 0.0);
        if let Some([out, catch, back]) = w.leg {
            // something moves in there
            let stir = part(out - 0.4, out, age);
            if stir > 0.0 && stir < 1.0 {
                off.0 += 2.2 * dmath::sin(TAU * 9.0 * age) * stir;
            }
            let q = 0.10 * spring(age - out, 3.0, 6.0) + 0.05 * spring(age - catch, 3.0, 7.0)
                - 0.12 * spring(age - back, 3.0, 6.0);
            size = (1.0 - 0.6 * q, 1.0 + q);
        }
        let out = self.risen(age);
        size = (size.0 * (1.0 + SKIRT.0 * out), size.1 * (1.0 - SKIRT.1 * out));
        for &[a, b] in &w.dances {
            if age < a || age >= b {
                continue;
            }
            let u = (age - a) / (b - a).max(0.1);
            feet = pop(part(0.0, 0.09, u)) * (1.0 - ss(0.93, 0.99, u));
            let runs = f64::from(u8::from((0.12..0.74).contains(&u)));
            // (the lower roses swing after it)
            off.0 += 5.0 * dmath::sin(TAU * 3.5 * age) * runs;
            off.1 += LEGGY * feet + 1.6 * runs * dmath::sin(TAU * 7.0 * age).abs();
            // its curtsey
            let bow = pop(part(0.77, 0.84, u)) * (1.0 - pop(part(0.90, 0.96, u)));
            off.1 -= 0.7 * LEGGY * bow;
            size.0 *= 1.0 + 0.16 * bow - 0.06 * feet;
            size.1 *= 1.0 - 0.24 * bow + 0.06 * feet;
        }
        (off, size, feet)
    }

    /// Where rose `i` lies or flies: its place, its turn, its size; `None`: it is not there.
    fn rose(&self, s: &Scene<'_>, i: usize, age: f64) -> Option<(P2, f64, f64, bool)> {
        let r = drapes::heap(i, ROSES);
        let (at, k) = self.foot(s);
        let land = self.lands(i);
        let ((dx, dy), (sx, sy), _) = self.stands(age);
        let lies = (
            at.0 + k * (r.at.0 * HEAP.0 * sx + dx * (0.55 - 0.45 * r.at.1)),
            at.1 + k * (r.at.1 * HEAP.1 * sy - dy),
        );
        let big = 1.12 * k * r.k;
        let u = part(land - FLIGHT, land, age);
        if u <= 0.0 {
            return None;
        }
        if age >= self.w.home {
            // away with them all
            let v = (age - self.w.home) / 0.55;
            if v >= 1.0 {
                return None;
            }
            let out = (r.at.0 + 0.3 * (rnd(77 + i as u64, 1) - 0.5), r.at.1 - 0.35);
            let p = (lies.0 + 150.0 * out.0 * v, lies.1 + 120.0 * out.1 * v + 130.0 * v * v);
            return Some((p, r.turn + 7.0 * v * r.at.0.signum(), big * (1.0 - v * v), true));
        }
        if u >= 1.0 {
            let q = 0.35 * spring(age - land, 5.0, 14.0);
            return Some((lies, r.turn, big * (1.0 + q), r.near));
        }
        let x = if rnd(4000 + i as u64, 9) < 0.5 { -26.0 } else { 386.0 };
        let from = (x, 350.0 + 90.0 * rnd(4000 + i as u64, 10));
        let high = 110.0 + 60.0 * rnd(4000 + i as u64, 11);
        Some((
            arc(from, lies, high, u),
            r.turn + 9.0 * (1.0 - u),
            big * lerp(1.5, 1.0, u),
            true,
        ))
    }

    /// The foot of the heap on the picture, and pixels to a rig pixel there.
    fn foot(&self, s: &Scene<'_>) -> (P2, f64) {
        let c = s.px(s.me, 0.0);
        ((c.0, c.1 + 7.0), R * ppu(&s.cam, s.me, R) / RIG_R)
    }

    /// The roses of one side of the heap (`near`: those before its ball, and those that still fly).
    fn heap(&self, s: &Scene<'_>, age: f64, near: bool) -> Lay {
        let mut l = Lay::new();
        let all: Vec<_> = (0..ROSES)
            .filter_map(|i| self.rose(s, i, age).map(|r| (i, r)))
            .filter(|(_, r)| r.3 == near)
            .collect();
        for &(_, (at, turn, k, _)) in &all {
            drapes::stalk(&mut l, at, turn, k);
        }
        for &(i, (at, turn, k, _)) in &all {
            drapes::bloom(&mut l, at, turn, k, drapes::heap(i, ROSES).pale);
        }
        l
    }

    /// The leg that comes out of the heap for one more rose, and that rose.
    fn encore(&self, s: &Scene<'_>, age: f64) -> Lay {
        let mut l = Lay::new();
        let Some([out, catch, back]) = self.w.leg else { return l };
        let (at, k) = self.foot(s);
        let gone = part(back - 0.13, back, age);
        let up = pop(part(out, out + 0.26, age)) * (1.0 - gone * gone);
        if age < catch && age > catch - 0.75 {
            // here it comes, slowly
            let u = part(catch - 0.75, catch, age);
            let toe = self.toes(at, k, age, up).toe;
            drapes::thrown(&mut l, (-24.0, 330.0), toe, 96.0, -0.9, u, 1.35 * k);
        }
        if up <= 0.02 || age < out {
            return l;
        }
        let leg = self.toes(at, k, age, up);
        leg.draw(&mut l, &Board::new((0.0, 0.0), 1.0, 0.0, false));
        if age >= catch {
            let c = leg.toe;
            drapes::stalk(&mut l, c, 0.7, 1.35 * k);
            drapes::bloom(&mut l, (c.0 - 3.0, c.1 - 3.0), 0.7, 1.45 * k, false);
        }
        l
    }

    /// That leg, on the picture's pixels: it looks round for the rose, first the wrong way.
    fn toes(&self, at: P2, k: f64, age: f64, up: f64) -> Leg {
        let [out, catch, _] = self.w.leg.unwrap_or_default();
        let ((dx, _), _, _) = self.stands(age);
        let look = {
            let u = part(out + 0.3, catch - 0.1, age);
            // right, left, right, and there it is
            let turn = if u < 0.25 {
                0.0
            } else if u < 0.6 {
                1.0
            } else {
                0.0
            };
            let from = if u < 0.6 { 0.25 } else { 0.6 };
            let v = pop((u - from) / 0.12);
            if u < 0.25 { 0.0 } else { lerp(1.0 - turn, turn, v) }
        };
        let joy = if age > catch {
            0.16 * dmath::sin(TAU * 3.0 * (age - catch))
        } else {
            0.0
        };
        let hip = (at.0 + k * (4.0 + dx), at.1 - 44.0 * k);
        let knee = (hip.0 + 10.0 * k, hip.1 - 36.0 * k * up);
        let ankle = polar(knee, -0.5 * PI - 0.10 + joy, 39.0 * k * up);
        let a = lerp(-0.35, -PI + 0.35, look) + 1.4 * joy;
        // (while it turns its foot points at us)
        let toe = polar(ankle, a, 22.0 * k * up);
        Leg::new(hip, knee, ankle, toe, 1.0).thick(1.22 * k)
    }

    fn drapes(&self, s: &Scene<'_>, age: f64) -> Drapes {
        let [a, b] = self.w.shut;
        let u = part(a, b, age);
        let shut = u * u * (3.0 - 2.0 * u);
        let speed = 4.0 * u * (1.0 - u);
        let bang = age - self.w.bonk;
        Drapes {
            shut,
            // the hem comes after, and swings on when the rail stands
            lag: -34.0 * speed
                + if u >= 1.0 {
                    9.0 * spring(age - b, 1.5, 3.4) * dmath::sin(TAU * 1.5 * (age - b)).abs()
                } else {
                    0.0
                },
            drop: pop(part(a - 0.2, a + 0.3, age)) + 0.05 * spring(bang, 5.0, 7.0),
            up: {
                let v = part(self.w.home - 0.08, self.w.home + 0.5, age);
                v * v * (2.0 - v)
            },
            hem: s.px(ad(0.0, -BEHIND), 0.0).1 - 3.0,
            t: age,
        }
    }

    fn drapes_on(&self, age: f64) -> bool {
        self.won && age > self.w.shut[0] - 0.2 && age < self.w.home + 0.5
    }

    // ------------------------------------------------------------------ it has lost

    /// How many layers its skirt has at the end (it has a few to lose, however short the fight was).
    fn layers_of(s: &Scene<'_>) -> usize {
        s.pose.layers.clamp(3, 6) as usize
    }

    /// When layer `i` of `n` comes off.
    fn drops(&self, i: usize, n: usize) -> f64 {
        let [a, b] = self.l.plates;
        lerp(a, b, i as f64 / (n - 1).max(1) as f64)
    }

    fn dies(&self, s: &Scene<'_>, age: f64) -> Body {
        let l = &self.l;
        let all = Finale::layers_of(s);
        let x = self.legs;
        // the skirt it still has
        let off = (0..all - 1).filter(|&i| age >= self.drops(i, all - 1)).count();
        let skirt = |b: &mut Body, n: f64| b.tutu.layers = n;
        let left = (all - off) as f64;
        let reel = |age: f64| {
            let mut b = Body::stand(left);
            // round and round, slower and slower
            let u = part(0.0, l.plates[1], age);
            b.tutu.turn = 40.0 * (u - 0.5 * u * u);
            b.arms = swoon(-x);
            b.lean = 0.12 * dmath::sin(TAU * 1.1 * age) * (0.4 + u);
            b.up -= 4.0 * off as f64;
            b.tiara.turn = 0.1 * x * u;
            for i in 0..off {
                let j = spring(age - self.drops(i, all - 1), 3.6, 7.0);
                b.up += 3.0 * j;
                b.tutu.droop -= 5.0 * j;
            }
            b
        };
        let settle = |b: &mut Body, since: f64| {
            let j = spring(since, 3.0, 6.0);
            b.sx *= 1.0 + 0.16 * j;
            b.sy *= 1.0 - 0.16 * j;
            b.up += 9.0 * dmath::exp(-6.0 * since) * dmath::sin(TAU * 2.4 * since).abs();
        };
        // down it goes: to one side, to the other, and flat; `u` of the way
        let topple = |from: &Body, to: &Body, u: f64| {
            let mut b = Body::mix(from, to, ss(0.45, 1.0, u) * ss(0.45, 1.0, u));
            b.lean += 0.34 * dmath::sin(1.5 * PI * u) * (1.0 - u) * x;
            b.up += 13.0 * dmath::sin(PI * part(0.35, 1.0, u));
            b
        };
        if let Some([dead, up, there]) = l.first
            && age < there
        {
            if age < l.plates[1] + 0.1 {
                return Finale::from_ko(s, age, reel(age));
            }
            // the leg flies up as it lands, and comes down after it
            let v = age - dead;
            let kick = 0.8 * ss(-0.16, 0.05, v) * (1.0 - ss(0.12, 0.34, v))
                + 0.06 * spring(v - 0.34, 4.0, 8.0) * f64::from(u8::from(v > 0.34));
            // dead. An arm comes up. Well, no
            let doubt = pop(part(up - 0.42, up - 0.2, age));
            let mut lies = flat(left, raised(kick, 0.0), doubt, x);
            if age < dead {
                return topple(&reel(age), &lies, part(l.plates[1] + 0.1, dead, age));
            }
            settle(&mut lies, v);
            if age < up {
                return lies;
            }
            let u = part(up, up + 0.24, age);
            let mut run = Body::tiptoe(left, 9.0 * age / s.beat);
            run.arms = swoon(-x);
            run.lean = -0.2 * x * ss(up + 0.2, up + 0.36, age) * (1.0 - ss(there - 0.16, there, age));
            let mut b = Body::mix(&lies, &run, pop(u));
            b.up += 24.0 * dmath::sin(PI * u);
            return b;
        }
        // for good
        let x = if l.first.is_some() { -x } else { x };
        let v = age - l.flat;
        let rise = part(l.flat + 0.12, l.leg, age);
        let fall = part(l.fallen - 0.24, l.fallen, age);
        let tremble =
            0.035 * dmath::sin(TAU * 10.0 * age) * dmath::sin(PI * rise).max(if age < l.catch { 0.25 } else { 0.0 });
        let catch = spring(age - l.catch, 3.0, 5.0) * 0.08;
        let up = ss(0.0, 1.0, rise) + tremble - catch;
        let up = if fall > 0.0 { 1.0 - fall * fall } else { up };
        let after = spring(age - l.fallen, 4.0, 8.0) * f64::from(u8::from(age > l.fallen));
        let curl = pop(part(l.catch - 0.05, l.catch + 0.1, age));
        let mut lies = flat(1.0, raised(up + 0.05 * after.abs(), curl), 0.0, self.legs);
        lies.tiara.k = 0.0;
        if age < l.flat {
            let start = l.first.map_or(l.plates[1] + 0.05, |f| f[2]);
            let mut from = if l.first.is_some() {
                // one last time round, as fast as it can
                let mut b = Body::stand(1.0);
                b.arms = hoop();
                b.tutu.turn = 60.0 * (age - start);
                b.up += 6.0;
                b
            } else {
                reel(age)
            };
            skirt(&mut from, 1.0);
            let b = topple(&from, &lies, part(start, l.flat, age));
            let mut b = if l.first.is_some() {
                b
            } else {
                Finale::from_ko(s, age, b)
            };
            b.tiara.k = 1.0;
            b.lean *= x * self.legs;
            return b;
        }
        settle(&mut lies, v);
        if age > l.fallen {
            settle(&mut lies, age - l.fallen);
        }
        lies
    }

    /// How far the leg is up in one of its encores.
    fn encored(&self, age: f64) -> f64 {
        self.l
            .encores
            .iter()
            .map(|&[a, b]| {
                let u = part(a, b, age);
                let fall = part(0.74, 0.86, u);
                let held = part(0.0, 0.1, u) * (1.0 - part(0.74, 0.75, u));
                let shaky = 0.05 * dmath::sin(TAU * 8.0 * age) * held;
                let after = 0.10 * spring((u - 0.86) * (b - a), 4.0, 8.0) * f64::from(u8::from(u > 0.86 && u < 1.0));
                0.97 * ss(0.0, 0.42, u) * (1.0 - fall * fall) + shaky + after.abs()
            })
            .fold(0.0, f64::max)
    }

    /// What is left of it without its ball: it falls flat, and the leg still has something to say.
    fn remains(&self, s: &Scene<'_>, age: f64) -> Body {
        let mut b = self.dies(s, self.l.breaks - 1e-3);
        let since = age - self.l.breaks;
        let u = ss(0.0, 0.16, since);
        b.up = lerp(b.up, 15.0, u);
        b.reach = 0.0;
        b.tutu.at.1 = 8.0;
        b.tutu.ry = lerp(b.tutu.ry, 17.0, u);
        b.tutu.rx = 50.0;
        b.tutu.droop = 5.0 * spring(since - 0.16, 3.5, 7.0);
        let up = self.encored(age);
        if up > 0.0 {
            b.free = flat(1.0, raised(up, 1.0), 0.0, self.legs).free;
        }
        b
    }

    /// Where the toes are that have caught the flowers.
    fn flowers(&self, s: &Scene<'_>, age: f64) -> Option<(P2, f64, f64)> {
        let l = &self.l;
        let u = part(l.catch - 0.55, l.catch, age);
        if u <= 0.0 || age >= l.home - 0.1 {
            return None;
        }
        let (toe, k) = self.toe_px(s, age);
        if u < 1.0 {
            let from = (
                if self.lies[1][0] - self.lies[1][1] < 0.0 {
                    -30.0
                } else {
                    390.0
                },
                420.0,
            );
            return Some((arc(from, toe, 90.0, u), 7.0 * (1.0 - u), k));
        }
        let turn = 1.35 * self.legs * ss(l.fallen - 0.24, l.fallen, age) * (1.0 - self.encored(age));
        Some((toe, turn, k))
    }

    /// The tip of its raised toe on the picture (also when its ball is in pieces), and how big the flowers are.
    fn toe_px(&self, s: &Scene<'_>, age: f64) -> (P2, f64) {
        let b = if age < self.l.breaks {
            self.dies(s, age)
        } else {
            self.remains(s, age)
        };
        let q = s.place(&b);
        (q.board.at((b.free.toe.0, b.free.toe.1 - 4.0)), 1.15 * q.board.k)
    }

    /// Everything of it that is left without its ball, until it flies together again.
    fn wreck(&self, s: &Scene<'_>, age: f64) -> Lay {
        let mut l = Lay::new();
        let home = self.home(age);
        let b = self.remains(s, age);
        let k = s.place(&self.dies(s, self.l.breaks - 1e-3)).board.k * (1.0 - home).max(0.0);
        if k < 0.08 {
            return l;
        }
        let foot = s.foot_px();
        let foot = lerp_p(foot, self.goal(s), home);
        let board = b.board(foot, k);
        b.draw(&board, Part::Back).each(|x, y, c| l.put(x, y, c));
        l
    }

    /// How far its pieces are on their way back to each other, and the place where that is.
    fn home(&self, age: f64) -> f64 {
        let u = part(self.l.again, self.l.home - 0.1, age);
        u * u * (3.0 - 2.0 * u)
    }

    fn goal(&self, s: &Scene<'_>) -> P2 {
        s.px(self.whole, R)
    }

    /// The pieces of its ball: they fall over each other where it lay.
    fn pieces(&self, s: &Scene<'_>, age: f64) -> Lay {
        let mut l = Lay::new();
        let since = age - self.l.breaks;
        let b = self.dies(s, self.l.breaks - 1e-3);
        let q = s.place(&b);
        let (c, k) = (q.board.c, q.board.k);
        let home = self.home(age);
        let col = s.p.col[self.k];
        let tint = |a: f64, b: f64| -> Rgb { col.map(|v| (v * a + b).clamp(0.0, 255.0) as u8) };
        for i in 0..PIECES {
            let r = |j: u64| rnd(9100 + 31 * i, j);
            let a = TAU * (i as f64 + r(1)) / PIECES as f64;
            let far = RIG_R * k * r(2).sqrt();
            let from = (c.0 + far * dmath::cos(a), c.1 + far * dmath::sin(a));
            // up a little, down on the floor, one hop
            let floor = c.1 + 21.0 * k + 13.0 * (r(3) - 0.35);
            let (vx, vy) = (58.0 * dmath::cos(a) + 20.0 * (r(4) - 0.5), -40.0 - 60.0 * r(5));
            let g = 620.0;
            let lands = (-vy + (vy * vy + 2.0 * g * (floor - from.1).max(0.0)).sqrt()) / g;
            let t = since.min(lands);
            let hop = part(lands, lands + 0.22, since);
            let slide = 1.0 + 0.25 * hop;
            let p = (
                from.0 + vx * t * slide,
                from.1 + vy * t + 0.5 * g * t * t - 7.0 * 4.0 * hop * (1.0 - hop),
            );
            let p = arc(p, self.goal(s), 40.0, home);
            let turn = TAU * r(6) + (6.0 * (r(7) - 0.5)) * since.min(lands + 0.2) + 6.0 * home;
            let big = k * (5.0 + 5.0 * r(8)) * (1.0 - 0.6 * home);
            if home >= 1.0 {
                continue;
            }
            let b = Board::new(p, big, turn, false);
            l.cut(
                &b,
                Tone::new(tint(0.35, 165.0), tint(0.5, 90.0)).lit([255, 255, 255]),
                |c| {
                    c.poly(&[(1.0, 0.0), (-0.6, 0.7 + 0.3 * r(9)), (-0.5, -0.6)]);
                },
            );
        }
        l
    }

    /// The layers of its skirt that have come off, on their way down and on the floor.
    fn plates(&self, s: &Scene<'_>, age: f64) -> Lay {
        let mut l = Lay::new();
        let n = Finale::layers_of(s) - 1;
        let home = self.home(age);
        let k0 = R * ppu(&s.cam, self.lies[0], R) / RIG_R;
        let floor = s.px(self.lies[0], 0.0);
        for i in 0..n {
            let since = age - self.drops(i, n);
            if since < 0.0 || home >= 1.0 {
                continue;
            }
            let j = i as f64;
            // from its waist down round its leg, and there it rattles like a plate
            let fall = (since / 0.24).min(1.0);
            let way = if i % 2 == 0 { 1.0 } else { -1.0 };
            let lies: P2 = [(-13.0, 5.0), (15.0, -5.0), (3.0, 9.0), (-8.0, -8.0), (10.0, 3.0)][i % 5];
            let rest = (floor.0 + lies.0 * k0, floor.1 + lies.1 * k0 - 2.0 * j);
            let from = (floor.0, floor.1 - 44.0 * k0);
            let at = lerp_p(from, rest, fall * fall);
            let v = (since - 0.24).max(0.0);
            let shiver = dmath::exp(-5.0 * v) * f64::from(u8::from(v > 0.0));
            let hz = 5.0 + 10.0 * v;
            let roll = 0.13 * way * shiver * dmath::cos(TAU * hz * v) + 0.07 * way * (1.0 - fall);
            let at = lerp_p(
                (at.0, at.1 - 5.0 * shiver * dmath::sin(TAU * hz * v).abs()),
                self.goal(s),
                home,
            );
            let b = Board::new(at, k0 * (1.0 - home).max(0.05), roll, false);
            frill(&mut l, &b, (49.0 - 1.5 * j, 14.5), (n - 1 - i) as i32);
        }
        l
    }

    /// Its tiara: it comes off as it falls down for good, runs away on its rim, and lies down.
    fn tiara(&self, s: &Scene<'_>, age: f64) -> Option<Lay> {
        let since = age - self.l.flat;
        let home = self.home(age);
        if since < 0.0 || home >= 1.0 {
            return None;
        }
        let at = s.px(self.lies[1], 0.0);
        let k = R * ppu(&s.cam, self.lies[1], R) / RIG_R;
        let from = (at.0 - 10.0 * self.legs * k, at.1 - 50.0 * k);
        // round the front of it, to the side its feet are on
        let x = self.legs;
        let rest = (at.0 + 50.0 * x * k, at.1 + 19.0 * k);
        let u = (since / 0.32).min(1.0);
        let v = part(0.32, 0.8, since);
        let hop = (at.0 + 20.0 * x * k, rest.1);
        let p = if v > 0.0 {
            arc(hop, rest, 6.0 * (1.0 - v), v)
        } else {
            arc(from, hop, 16.0, u)
        };
        let turn =
            x * TAU * (0.62 * u + 0.38 * v) + 0.2 * spring(since - 0.8, 4.0, 7.0) * f64::from(u8::from(since > 0.8));
        let mut l = Lay::new();
        let p = lerp_p(p, self.goal(s), home);
        let k = k * (1.0 - home);
        let b = Board::new(p, 1.0, turn, false);
        let t = super::body::Tiara {
            off: (0.0, 31.0 * k),
            turn: 0.0,
            k: k.max(0.05),
        };
        t.draw(&mut l, &b);
        Some(l)
    }
}

/// One sheet of its skirt, `i` layers from the top: a frilled ring of tulle.
fn frill(l: &mut Lay, b: &Board, (rx, ry): P2, i: i32) {
    let edge = |q: f64| -> Vec<P2> {
        (0..44)
            .map(|j| {
                let a = TAU * f64::from(j) / 44.0;
                let k = q * if j % 2 == 0 { 1.03 } else { 0.96 };
                (
                    rx * k * dmath::cos(a),
                    ry * k * dmath::sin(a) + if j % 2 == 0 { 1.0 } else { -1.0 },
                )
            })
            .collect()
    };
    let [col, dark] = if i % 2 == 0 {
        [[186, 204, 238], UNDER[0]]
    } else {
        [UNDER[0], UNDER[1]]
    };
    let light = col.map(|v: u8| v.saturating_add(44));
    let sheet = l.cut(b, Tone::new(col, dark).lit(light), |c| {
        c.poly(&edge(1.0));
    });
    for j in 0..14 {
        let a = TAU * (f64::from(j) + 0.5) / 14.0;
        let at = |q: f64| (rx * q * dmath::cos(a), ry * q * dmath::sin(a));
        l.cut_on(b, &sheet, Tone::flat(light), |c| {
            c.rod(at(0.5), at(0.84), 0.9, 1.3);
        });
    }
    // the hole its leg was in
    l.cut_on(b, &sheet, Tone::flat(UNDER[1]), |c| {
        c.oval((0.0, 0.0), 0.17 * rx, 0.17 * ry);
    });
}

/// The cracks in its glass, `u` of them, on a ball with the radius `r` round `c`.
fn cracks(l: &mut Lay, c: P2, r: f64, u: f64) {
    let from = (c.0 + 0.3 * r, c.1 + 0.42 * r);
    // (each goes on by an angle and a length, three times)
    let ways: [[P2; 3]; 5] = [
        [(-2.5, 0.5), (-2.2, 0.45), (-2.9, 0.4)],
        [(-1.2, 0.35), (-1.7, 0.4), (-1.1, 0.3)],
        [(2.9, 0.35), (2.4, 0.35), (3.1, 0.3)],
        [(-0.2, 0.3), (0.4, 0.25), (-0.1, 0.2)],
        [(-1.9, 0.6), (-1.4, 0.35), (-2.0, 0.4)],
    ];
    let n = (u * ways.len() as f64).ceil() as usize;
    let b = Board::new((0.0, 0.0), 1.0, 0.0, false);
    for w in ways.iter().take(n) {
        let mut p = from;
        for &(turn, long) in w {
            let to = polar(p, turn, long * r);
            if pen::dist(to, c) > 0.97 * r {
                break;
            }
            l.cut(&b, Tone::flat([48, 54, 84]).bare(), |c| {
                c.rod((p.0 + 1.0, p.1 + 1.0), (to.0 + 1.0, to.1 + 1.0), 1.0, 1.0);
            });
            l.cut(&b, Tone::flat([255, 255, 255]).bare(), |c| {
                c.rod(p, to, 1.0, 1.0);
            });
            p = to;
        }
    }
}

/// What [`Finale::layers`] draws.
mod what {
    pub const DRAPES: u32 = 0;
    pub const SHADE: u32 = 1;
    pub const FAR: u32 = 2;
    pub const LEG: u32 = 3;
    pub const NEAR: u32 = 4;
    pub const FEET: u32 = 5;
    pub const BANG: u32 = 6;
    pub const PLATES: u32 = 10;
    pub const PIECES: u32 = 11;
    pub const TIARA: u32 = 12;
    pub const FLOWERS: u32 = 13;
    pub const CRACKS: u32 = 14;
}

impl Act for Finale {
    fn read(&mut self, _e: &Event) {}

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.k = k;
        self.on = p.t_ko.is_finite() && p.t_hs.is_finite();
        if !self.on {
            return;
        }
        let g = &p.show.grid;
        self.won = p.win == k;
        let home = (g.t_glide - p.t_hs).max(0.3);
        self.w = won(home);
        self.l = lost((g.t_reassemble - p.t_hs).max(0.2), home);
        let at = p.p_ko[k];
        self.whole = at;
        let h = 0.5_f64.sqrt();
        let (across, down) = ((at[0] - at[1]) * h, (at[0] + at[1]) * h);
        // beside the winner, who has the middle of the ring
        let x = if across.abs() < 0.2 {
            if k == 0 { -1.0 } else { 1.0 }
        } else {
            across.signum()
        };
        let far = |x: f64| ad(1.55 * x, 1.85);
        let (first, last) = if self.l.first.is_some() {
            self.legs = x;
            (ad(x * across.abs().clamp(2.0, 2.3), down.clamp(-0.5, 0.35)), far(-x))
        } else {
            self.legs = -x;
            (far(x), far(x))
        };
        self.lies = [first, last];
    }

    fn stage(&self, s: &mut Scene<'_>) {
        let Some(age) = self.age(s) else { return };
        if self.won {
            if age < DOWN {
                Finale::come(s, age, s.me);
            }
            // (the heap has a shadow of its own)
            s.aloft |= self.buried(age);
            let run = ad(self.runs(age).0 * R / RIG_R, 0.0);
            s.me = [s.me[0] + run[0], s.me[1] + run[1]];
            return;
        }
        if age >= self.l.breaks {
            // (what is left of it has none)
            s.aloft = true;
        }
        if age >= self.l.home {
            return;
        }
        let [a, b] = self.lies;
        match self.l.first {
            Some([_, up, there]) if age >= up => {
                let u = part(up + 0.2, there - 0.05, age);
                s.me = lerp2(a, b, u * u * (3.0 - 2.0 * u));
                // (round the front of whoever stands in the middle)
                let front = ad(0.0, 1.1 * dmath::sin(PI * u));
                s.me = [s.me[0] + front[0], s.me[1] + front[1]];
            }
            _ if age < self.l.breaks => Finale::come(s, age, a),
            _ => s.me = a,
        }
    }

    fn body(&self, s: &Scene<'_>) -> Option<Option<Body>> {
        let age = self.age(s)?;
        if self.won {
            let out = self.risen(age) > 0.0;
            return Some((age < self.w.home).then(|| if out { self.blooms(age) } else { self.bows(s, age) }));
        }
        Some((age < self.l.breaks).then(|| self.dies(s, age)))
    }

    fn ball(&self, s: &Scene<'_>, own: bool) -> Option<Ball> {
        let age = self.age(s).filter(|_| own)?;
        let hidden = if self.won {
            self.buried(age) && age < self.w.home && self.risen(age) <= 0.0
        } else {
            age >= self.l.breaks && age < self.l.home - 0.12
        };
        Some(Ball {
            hidden,
            near: 0.0,
            ..Ball::up(0.0)
        })
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let Some(age) = self.age(s) else { return Vec::new() };
        let mut v = Vec::new();
        let me = deep(&s.cam, s.me, R);
        if self.won {
            if self.drapes_on(age) {
                v.push((deep(&s.cam, ad(0.0, -BEHIND), 0.0), what::DRAPES));
                v.push((f64::MAX, what::SHADE));
            }
            if age > self.w.roses[0] - FLIGHT && age < self.w.home + 0.55 {
                v.push((me + 0.3, what::FAR));
                v.push((me - 0.3, what::NEAR));
            }
            if self
                .w
                .leg
                .is_some_and(|l| (l[0]..l[2]).contains(&age) || (l[1] - 0.75..l[1]).contains(&age))
            {
                v.push((me - 0.2, what::LEG));
            }
            if self.stands(age).2 > 0.05 {
                v.push((me + 0.25, what::FEET));
            }
            if (0.0..0.4).contains(&(age - self.w.bonk)) {
                v.push((me + 0.28, what::BANG));
            }
            return v;
        }
        let l = &self.l;
        if age >= l.home {
            return v;
        }
        let there = deep(&s.cam, self.lies[1], R);
        // (a wreck lies on the floor: whoever comes along walks over it)
        let low = |z: f64| if age > l.breaks + 0.3 { FLOOR + 0.01 * z } else { z };
        if age >= l.plates[0] {
            v.push((FLOOR + 0.3, what::PLATES));
        }
        if age >= l.breaks {
            v.push((low(there), what::PIECES));
        }
        if (l.crack..l.breaks).contains(&age) {
            v.push((me - 0.05, what::CRACKS));
        }
        if age >= l.flat {
            v.push((low(there - 0.1), what::TIARA));
            // (the leg goes up before whoever stands behind the wreck)
            let up = self.encored(age) > 0.05;
            v.push((if up { there - 0.2 } else { low(me - 0.2) }, what::FLOWERS));
        }
        v
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        let Some(age) = self.age(s) else { return };
        let mut l = Lay::new();
        match layer {
            what::DRAPES => self.drapes(s, age).draw(&mut l),
            what::SHADE => {
                let d = self.drapes(s, age);
                for y in 0..arr.h as i64 {
                    let k = d.shade(y as f64);
                    if k < 1.0 {
                        for x in 0..arr.w as i64 {
                            pen::dim(arr, x, y, k);
                        }
                    }
                }
                return;
            }
            what::FAR => {
                let (at, _) = self.foot(s);
                let big = ss(self.w.roses[0], self.w.roses[1], age) * (1.0 - ss(0.0, 0.3, age - self.w.home));
                let ((dx, dy), _, _) = self.stands(age);
                pen::shadow(arr, (at.0 + 0.55 * dx, at.1), 80.0 * big, (20.0 - 0.3 * dy) * big, 0.5);
                l = self.heap(s, age, false);
            }
            what::NEAR => {
                l = self.heap(s, age, true);
                if self.risen(age) > 0.3 && age < self.w.home {
                    // one of them stays on its head
                    let q = s.place(&self.blooms(age)).board;
                    drapes::bloom(&mut l, q.at((-15.0, -17.0)), -0.5, 0.95 * q.k, false);
                }
                self.petals(s, age, &mut l);
            }
            what::LEG => l = self.encore(s, age),
            what::FEET => self.feet(s, age, &mut l),
            what::BANG => {
                let c = s.px(s.me, 0.0);
                let u = (age - self.w.bonk) / 0.32;
                pen::dust_ring(arr, &s.cam, s.me, age - self.w.bonk, 0.4, 10, 1.5, 8200);
                if u < 1.0 {
                    bang(&mut l, (c.0, c.1 - 34.0), 104.0, u, 8300);
                }
            }
            what::PLATES => l = self.plates(s, age),
            what::PIECES => {
                l = self.wreck(s, age);
                l.lay(&self.pieces(s, age));
            }
            what::TIARA => {
                if let Some(t) = self.tiara(s, age) {
                    l = t;
                }
                let at = s.px(self.lies[1], 0.0);
                pen::dust_ring(arr, &s.cam, self.lies[1], age - self.l.flat, 0.4, 9, 1.3, 8400);
                let u = (age - self.l.breaks) / 0.26;
                if (0.0..1.0).contains(&u) {
                    bang(&mut l, (at.0, at.1 - 26.0), 40.0, u, 8500);
                }
            }
            what::FLOWERS => {
                if age >= self.l.breaks && self.encored(age) > 0.05 {
                    let b = self.remains(s, age);
                    b.free.draw(&mut l, &s.place(&b).board);
                }
                if let Some((c, turn, k)) = self.flowers(s, age) {
                    let home = self.home(age);
                    let c = lerp_p(c, self.goal(s), home);
                    bouquet(&mut l, c, turn + 5.0 * home, k * (1.0 - home));
                }
            }
            what::CRACKS => {
                let b = self.dies(s, age);
                let q = s.place(&b);
                let u = part(self.l.crack, self.l.crack + 0.6 * (self.l.breaks - self.l.crack), age);
                cracks(&mut l, q.board.c, RIG_R * q.board.k, u.max(0.2));
            }
            _ => {}
        }
        l.on(arr, 1.0);
    }

    fn bright(&self, s: &Scene<'_>) -> Vec<Lay> {
        let Some(age) = self.age(s).filter(|&a| self.drapes_on(a)) else {
            return Vec::new();
        };
        let mut l = Lay::new();
        self.drapes(s, age).draw(&mut l);
        vec![l, self.encore(s, age)]
    }
}

impl Finale {
    /// The heap's two feet when it gets up.
    fn feet(&self, s: &Scene<'_>, age: f64, l: &mut Lay) {
        let ((dx, dy), _, up) = self.stands(age);
        let (at, k) = self.foot(s);
        let step = TAU * 3.5 * age;
        for (x, lift) in [(-1.0, dmath::sin(step)), (1.0, -dmath::sin(step))] {
            let moves = if dy > LEGGY + 0.1 { 6.0 * lift.max(0.0) } else { 0.0 };
            let foot = (at.0 + k * (dx + 13.0 * x), at.1 + k * (2.0 - moves));
            let ankle = (foot.0 - 1.0 * k * x, foot.1 - 15.0 * k * up);
            let knee = (ankle.0, ankle.1 - 16.0 * k);
            let hip = (ankle.0, ankle.1 - 30.0 * k);
            Leg::new(hip, knee, ankle, foot, x)
                .thick(k)
                .draw(l, &Board::new((0.0, 0.0), 1.0, 0.0, false));
        }
    }

    /// Loose petals: a few that rock down all the time, a handful whenever something happens to the heap.
    fn petals(&self, s: &Scene<'_>, age: f64, l: &mut Lay) {
        let (at, k) = self.foot(s);
        let w = &self.w;
        let mut puffs = vec![(w.home, 26_u64, 1.0)];
        if let Some([out, _, back]) = w.leg {
            puffs.extend([(out, 11, 0.75), (back, 14, 0.7)]);
        }
        puffs.extend(w.dances.first().map(|d| (d[0] + 0.06, 30, 0.8)));
        for (j, &(t, n, high)) in puffs.iter().enumerate() {
            let u = age - t;
            if !(0.0..0.9).contains(&u) {
                continue;
            }
            for i in 0..n {
                let r = |q: u64| rnd(8800 + 101 * j as u64 + 7 * i, q);
                let a = -0.5 * PI + 2.2 * (r(1) - 0.5);
                let v = (90.0 + 90.0 * r(2)) * (1.0 - dmath::exp(-3.0 * u)) / 3.0 * 2.4;
                let p = (
                    at.0 + v * dmath::cos(a) + 5.0 * dmath::sin(9.0 * u + TAU * r(3)),
                    at.1 - high * HEAP.1 * k + v * dmath::sin(a) + 90.0 * u * u,
                );
                drapes::petal(l, p, TAU * r(4) + 6.0 * u, (1.0 - ss(0.6, 0.9, u)) * (0.8 + 0.5 * r(5)));
            }
        }
        // it snows a little
        if age < w.home {
            for i in 0..14_u64 {
                let r = |q: u64| rnd(8700 + 7 * i, q);
                let long = 2.6 + 1.4 * r(1);
                let begun = w.roses[0] + long * r(2);
                let u = (age - begun) / long;
                if u < 0.0 || (u.fract() * long) < 0.0 {
                    continue;
                }
                let v = u.fract();
                let x = 20.0 + 320.0 * rnd(8700 + 7 * i + 13 * u.floor() as u64, 3);
                let y = 96.0 + (at.1 - 96.0 + 20.0 * r(4)) * v;
                let rock = 9.0 * dmath::sin(TAU * (1.1 * v * long + r(5)));
                drapes::petal(
                    l,
                    (x + rock, y),
                    0.8 * dmath::sin(TAU * (1.1 * v * long + r(5))) + 1.2,
                    ss(0.0, 0.04, v) * (1.0 - ss(0.95, 1.0, v)),
                );
            }
        }
    }

    /// Whether a piece of the other's ball at the pixel `c`, `z` deep, is out of sight: behind the curtain or under the roses.
    pub fn hides(&self, s: &Scene<'_>, c: P2, z: f64) -> bool {
        let Some(age) = self.age(s).filter(|_| self.won) else {
            return false;
        };
        let (at, k) = self.foot(s);
        let grown = ss(self.w.roses[0], self.w.roses[1], age);
        let (x, y) = (
            (c.0 - at.0) / (HEAP.0 * k),
            (at.1 - c.1) / (HEAP.1 * k * grown.max(0.01)),
        );
        if age < self.w.home && grown > 0.2 && (0.0..1.0).contains(&y) && x * x + y * y < 1.0 {
            return true;
        }
        if !self.drapes_on(age) || z < deep(&s.cam, ad(0.0, -BEHIND), 0.0) {
            return false;
        }
        let d = self.drapes(s, age);
        let mid = 0.5 * bf_picture::config::W as f64;
        let q = mid - (c.0 - mid).abs();
        d.up < 0.05 && q < mid * d.shut && c.1 < d.hem
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever room there is, everything comes in its order and is over in time.
    #[test]
    fn the_end_fits_into_any_tail() {
        for i in 0..260 {
            let home = 0.3 + 0.05 * f64::from(i);
            let w = won(home);
            let mut t = vec![w.bow, w.bonk, w.up, w.roses[1]];
            t.extend(w.leg.iter().flatten());
            t.extend(w.dances.iter().flatten());
            assert!(t.windows(2).all(|q| q[0] <= q[1]), "{home}: {w:?}");
            assert!(home < 3.0 || t.last().is_some_and(|&t| t <= home), "{home}: {w:?}");
            let l = lost((home - 1.9).max(0.2), home);
            let mut t = vec![l.plates[0], l.plates[1]];
            t.extend(l.first.iter().flatten());
            t.extend([l.flat, l.leg, l.catch, l.fallen, l.crack, l.breaks, l.again, l.home]);
            assert!(t.windows(2).all(|q| q[0] <= q[1]), "{home}: {l:?}");
        }
    }
}
