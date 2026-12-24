//! Helpers that go from square to square by the beat: the rules tell each step (`say("step").at(from).at(to)`), and
//! [`walks`] says where such a thing is at any time, which way it looks and what its legs do.

use bf_core::dmath;
use bf_picture::dive::air::P3;
use bf_picture::dive::cue::Sq;
use bf_picture::dive::fx::{Fx, MID, angle, dist, lerp, seg, up};
use bf_picture::dive::moves::{Scene, Told};

use super::Throw;

/// How something goes from square to square: [`STEPS`], [`HOPS`], [`GLIDES`], or one of them with something changed
/// (`Gait { takes: 1.0, ..HOPS }`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gait {
    /// A step from one square to the next takes so many beats; it is over on the beat that the rules tell.
    pub takes: f64,
    /// How high it goes in the middle of a step (0: it glides).
    pub lift: f64,
    /// How much higher for a jump up on a head or down from one: this part of the height between the two.
    pub jump: f64,
    /// Whether it climbs on whoever stands on its way, or stays down on the boards.
    pub heads: bool,
    /// It turns to its new way over this part of the step (0: at once).
    pub turns: f64,
    /// Which way it looks before its first step, and after one on the spot.
    pub looks: f64,
}

/// Quick little steps, and a jump up on every head in its way.
pub const STEPS: Gait = Gait {
    takes: 0.5,
    lift: 12.0,
    jump: 0.55,
    heads: true,
    turns: 0.3,
    looks: dmath::PI / 2.0,
};
/// One high hop for every square.
pub const HOPS: Gait = Gait { lift: 46.0, ..STEPS };
/// It rolls, slides or swims over the boards, a whole beat for a square.
pub const GLIDES: Gait = Gait {
    takes: 1.0,
    lift: 0.0,
    jump: 0.0,
    heads: false,
    ..STEPS
};

/// Something on its way from square to square: see [`walks`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walk {
    /// Its foot: a point of the floor and its height.
    pub at: P3,
    /// Which way it looks over the floor.
    pub way: f64,
    /// How far it is through its step, 0 to 1 (0: it stands).
    pub u: f64,
    /// How many squares it has made, this one by its part: wheels turn by it.
    pub steps: f64,
    /// The square it comes from and the one it goes to (the same one while it stands).
    pub from: Sq,
    pub to: Sq,
    /// On whose head it stands, if on somebody's.
    pub on: Option<usize>,
}

impl Walk {
    /// For its legs ([`Critter::legs`](super::Critter::legs)): where they are in their run, with `n` whole runs to a
    /// square, and how far they stride (0 while it stands).
    pub fn run(&self, n: f64) -> (f64, f64) {
        (n * self.steps, (6.0 * self.u.min(1.0 - self.u)).clamp(0.0, 1.0))
    }
}

/// Where something is at beat `b` that sets out from the square `start` and makes the steps that `told` tells of by
/// this `name`: `walks(s, &it.did, "step", it.came.sq[0], b, &STEPS)` for what stays on the stage, `&p.told` for a
/// move's own. A step that names more than two squares goes through all of them, one after the other. (The third in a
/// row of geese: `b - 0.5`.)
pub fn walks(s: &Scene, told: &[Told], name: &str, start: Sq, b: f64, gait: &Gait) -> Walk {
    let steps = || told.iter().filter(|t| t.name == name && !t.sq.is_empty());
    let last = steps().take_while(|t| t.b <= b + 1e-6).last();
    let (mut from, mut way) = last.map_or((start, gait.looks), |t| {
        let n = t.sq.len();
        let (p, q) = (t.sq[n.max(2) - 2], t.sq[n - 1]);
        (q, if p == q { gait.looks } else { angle(s.at(p), s.at(q)) })
    });
    let far = |t: &Told| t.sq.windows(2).filter(|l| l[0] != l[1]).count() as f64;
    let mut done: f64 = steps().take_while(|t| t.b <= b + 1e-6).map(far).sum();
    let high = |p: (f64, f64)| if gait.heads { footing(s, p) } else { 0.0 };
    let next = steps().find(|t| t.b > b + 1e-6 && t.sq[0] != t.sq[t.sq.len() - 1]);
    if let Some(next) = next {
        let legs = next.sq.len() - 1;
        let u = legs as f64 * seg(b, next.b - gait.takes * legs as f64, next.b);
        if u > 0.0 {
            let i = (u as usize).min(legs - 1);
            let u = u - i as f64;
            for k in 0..=i {
                let to = next.sq[k + 1];
                let goes = angle(s.at(from), s.at(to));
                let turn = if k < i || gait.turns <= 0.0 {
                    1.0
                } else {
                    seg(u, 0.0, gait.turns)
                };
                way = turned(way, goes, turn);
                if k < i {
                    from = to;
                }
            }
            done += i as f64 + u;
            let to = next.sq[i + 1];
            let (p, q) = (s.at(from), s.at(to));
            let (h0, h1) = (high(p), high(q));
            let lift = gait.lift + gait.jump * (h0 - h1).abs();
            let at = Throw::new(up(p, h0), up(q, h1), lift).at(u);
            return Walk {
                at,
                way,
                u,
                steps: done,
                from,
                to,
                on: None,
            };
        }
    }
    let p = s.at(from);
    let on = if gait.heads { under(s, p) } else { None };
    Walk {
        at: up(p, high(p)),
        way,
        u: 0.0,
        steps: done,
        from,
        to: from,
        on,
    }
}

/// The angle `k` of the way from `a` to `b`, the shorter way round.
pub fn turned(a: f64, b: f64, k: f64) -> f64 {
    if k >= 1.0 {
        return b;
    }
    let by = (b - a + dmath::PI).rem_euclid(dmath::TAU) - dmath::PI;
    a + k * by
}

/// Whose ball is under somebody who stands over the floor point `p`.
fn under(s: &Scene, p: (f64, f64)) -> Option<usize> {
    s.nearest(p, 0.8 * MID, |_| false)
}

/// How high somebody stands over the floor point `p`: on whoever is there, or on the boards.
pub fn footing(s: &Scene, p: (f64, f64)) -> f64 {
    let on = under(s, p).and_then(|f| s.ball(f));
    on.map_or(0.0, |((x, y, h), r)| {
        let d = dist((x, y), p);
        h + (r * r - d * d).max(0.0).sqrt() - 3.0
    })
}

/// A little dust under each of these steps as it is made: `steps_dust(fx, s, it.all("step"), b, it.id)`.
pub fn steps_dust<'t>(fx: &mut Fx, s: &Scene, steps: impl Iterator<Item = &'t Told>, b: f64, seed: u32) {
    for (i, on) in steps.enumerate() {
        let u = seg(b, on.b, on.b + 0.7);
        if let Some(&q) = on.sq.last().filter(|_| u > 0.0 && u < 1.0) {
            fx.puff(
                up(s.at(q), 5.0),
                17.0,
                [226.0, 214.0, 232.0],
                u,
                u64::from(seed) + i as u64,
            );
        }
    }
}

/// Up and down in the air by the beat, `much` far: for what flies or hangs there.
pub fn floats(b: f64, much: f64) -> f64 {
    lerp(-much, much, 0.5 + 0.5 * dmath::sin(dmath::PI * b))
}
