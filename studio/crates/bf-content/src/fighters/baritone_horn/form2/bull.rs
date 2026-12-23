//! LOVE AT FIRST SIGHT (`bf_sim::brain::baritone::bull`) in the picture: a real bull, a wreath, two hearts and a long wet tongue.
//!
//! The fight says where the bull is (`bhl_pose`, 30 times a second) and when what happens; what it feels is here: where its eyes go,
//! what its ears, its tail and its jaw do ([`Run::acts`]). When the fight breaks the move off, or ends in the middle of it, the bull
//! still leaves the way a bull leaves. It comes back to lie down beside a Baritone who has won ([`super::finale::guest`]).

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::to_world;

use super::act::{Act, Ball, Pose, Scene, turn};
use super::beast::{Bull, SIZE};
use super::bits::{dust, heart, hump, mark, petal, rounds, shots, slot, slots, strokes, thud};
use super::cloth::glove;
use super::draw::{NEAR, P2, RIGHT, W2, WHITE, along, arc, dirv, lerp, lerp_p, lerp2, pop, px, rnd, spring, ss};
use super::temper::points;
use super::wear::{Costume, bell, daisy, ear, wreath};

/// Where the bull is at one moment (`bhl_pose`).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Where {
    t: f64,
    at: W2,
    z: f64,
    th: f64,
    /// 0 stands, 1 gallops, 2 in the air, 3 licks, 4 wiggles, 5 sits, 6 leaves.
    gait: i64,
    step: f64,
}

/// One LOVE AT FIRST SIGHT: its places, and when what happened (nothing yet: `f64::MAX`).
#[derive(Clone, Debug)]
struct Run {
    t0: f64,
    beat: f64,
    stop: W2,
    way: Vec<Where>,
    thumps: Vec<f64>,
    look: f64,
    clonk: f64,
    wreath: f64,
    hearts: Vec<f64>,
    bolt: f64,
    slurp: f64,
    turns: f64,
    wiggles: Vec<f64>,
    sit: f64,
    sat_at: W2,
    up: f64,
    moo: f64,
    /// When the fight let go of it: over, broken off, or the K.O.
    end: f64,
    /// The prints of its hooves: when, where, which way.
    prints: Vec<(f64, W2, f64)>,
}

/// What the picture keeps of it.
#[derive(Default)]
pub(super) struct Love {
    runs: Vec<Run>,
}

// The layers: the bull's own first (one more than there are balls).
const FLOOR: u32 = 10;
const UNDER: u32 = 11;
const AIR: u32 = 12;
const HIS: u32 = 13;

/// How long the tongue is out, in beats: it shoots out, licks up over the enemy, and takes the wreath home.
const OUT: f64 = 0.16;
const LICK: f64 = 0.20;
const HOME: f64 = 0.50;
/// How far its middle is from the one it sits on.
const SITS: f64 = 0.80;

impl Run {
    /// Whether it is on at `t`: as long as there is a bull to be seen.
    fn on(&self, t: f64) -> bool {
        t >= self.t0 && self.way.last().is_none_or(|w| t <= w.t + 0.02)
    }

    /// Where the bull is at `t`.
    fn at(&self, t: f64) -> Option<Where> {
        let i = self.way.partition_point(|w| w.t <= t + 1e-9);
        let a = *self.way.get(i.checked_sub(1)?)?;
        let Some(b) = self.way.get(i).copied().filter(|b| b.t - a.t < 0.2) else {
            return (t - a.t < 0.2).then_some(a);
        };
        let u = ((t - a.t) / (b.t - a.t).max(1e-6)).clamp(0.0, 1.0);
        Some(Where {
            t,
            at: lerp2(a.at, b.at, u),
            z: lerp(a.z, b.z, u),
            th: turn(a.th, b.th, u),
            step: lerp(a.step, b.step, u),
            ..a
        })
    }

    /// Whether it stands on the floor for the first time at `t` or has done so.
    fn landed(&self) -> f64 {
        self.thumps.get(2).copied().unwrap_or(f64::MAX)
    }

    /// How fast it goes, in units a second.
    fn speed(&self, t: f64) -> f64 {
        let (Some(a), Some(b)) = (self.at(t - 0.034), self.at(t + 0.034)) else {
            return 0.0;
        };
        dmath::hypot(b.at[0] - a.at[0], b.at[1] - a.at[1]) / 0.068
    }

    /// Where the enemy sat under it, and whether it does at `t`.
    fn sat(&self, t: f64) -> bool {
        t >= self.sit && t < self.rises()
    }

    /// When it gets up again.
    fn rises(&self) -> f64 {
        self.up.min(self.end.max(self.sit) + 0.35)
    }

    /// The way out when nobody tells it any more: over the nearest rope at the side, at a gallop.
    fn leaves(&mut self) {
        const FPS: f64 = 30.0;
        let Some(last) = self.way.last().copied() else { return };
        let side = {
            let x = last.at[0] * RIGHT[0] + last.at[1] * RIGHT[1];
            if x.abs() > 0.4 {
                x.signum()
            } else {
                let d = dirv(last.th);
                (d[0] * RIGHT[0] + d[1] * RIGHT[1]).signum()
            }
        };
        let to = [RIGHT[0] * side * 6.4 - 1.0, RIGHT[1] * side * 6.4 - 1.0];
        let wait = if self.sat(self.end) { 0.35 } else { 0.05 };
        let mut w = last;
        let mut v = self.speed(last.t - 0.05).min(4.0);
        for i in 1..=(FPS * 2.0) as i32 {
            let age = f64::from(i) / FPS;
            w.t = last.t.max(self.end) + age;
            if age < wait {
                self.way.push(w);
                continue;
            }
            v = (v + 14.0 / FPS).min(7.5);
            let d = [to[0] - w.at[0], to[1] - w.at[1]];
            let far = dmath::hypot(d[0], d[1]).max(1e-6);
            w.th = turn(w.th, dmath::atan2(d[1], d[0]), 0.30);
            let go = (v / FPS).min(far);
            w.at = [w.at[0] + d[0] / far * go, w.at[1] + d[1] / far * go];
            w.step += go * 3.0;
            let out = w.at[0].abs().max(w.at[1].abs()) - 1.9;
            w.z = (w.z - 0.05).max(1.75 * hump(out / 2.6));
            w.gait = 6;
            self.way.push(w);
            if far < 0.3 {
                break;
            }
        }
    }

    /// After the last event: how it leaves when it was broken off, and its prints.
    fn finish(&mut self, p: &PictureCtx) {
        if self.end > p.t_ko {
            self.end = p.t_ko;
        }
        if self
            .at(self.end)
            .is_some_and(|w| w.at[0].abs().max(w.at[1].abs()) < 3.6)
        {
            self.leaves();
        }
        let mut far = 0.0;
        for w in self.way.windows(2) {
            let (a, b) = (w[0], w[1]);
            if matches!(b.gait, 1 | 6) && b.z < 0.05 && b.at[0].abs().max(b.at[1].abs()) < 2.7 {
                far += dmath::hypot(b.at[0] - a.at[0], b.at[1] - a.at[1]);
                if far > 0.42 {
                    far = 0.0;
                    let side = if self.prints.len().is_multiple_of(2) { 0.3 } else { -0.3 };
                    let d = dirv(b.th);
                    self.prints
                        .push((b.t, [b.at[0] - d[1] * side, b.at[1] + d[0] * side], b.th));
                }
            }
        }
    }

    /// The place of the bull's middle as it fits its own size: nose to nose, a tongue away, or right on top.
    fn fits(&self, s: &Scene<'_>, w: &Where, round: f64) -> W2 {
        let (t, beat) = (s.t, self.beat);
        let foe = s.foe;
        let d = [w.at[0] - foe[0], w.at[1] - foe[1]];
        let far = dmath::hypot(d[0], d[1]).max(1e-6);
        let big = s.ball_r(foe) / 17.0 * 0.48;
        let (nose, tongue) = (1.78 + big, 2.25 + big);
        let (want, k) = if t < self.landed() {
            (far, 0.0)
        } else if t < self.bolt {
            (nose, ss(self.landed(), self.look.min(self.landed() + beat), t))
        } else if t < self.turns {
            let k = ss(self.slurp - 0.7 * beat, self.slurp - OUT * beat, t);
            (lerp(far.max(nose + 0.1), tongue, k), 1.0)
        } else if t < self.sit {
            let k = ss(0.0, 0.3, t - self.turns);
            (lerp(tongue, far.max(SITS), k), 1.0)
        } else {
            (SITS, 1.0 - ss(0.1, 0.4, t - self.rises()))
        };
        let to = lerp(far, want, k);
        along_way(foe, dirv(dmath::atan2(d[1], d[0]) + round), to)
    }

    /// How far it goes round the enemy before it sits down, so that whoever watches sees its face and not its back.
    fn faces(&self, s: &Scene<'_>, w: &Where) -> f64 {
        const MOST: f64 = 1.10;
        let k = ss(self.turns, self.turns + 0.5 * self.beat, s.t) * (1.0 - ss(0.1, 0.5, s.t - self.rises()));
        if k <= 0.0 {
            return 0.0;
        }
        let d = [w.at[0] - s.foe[0], w.at[1] - s.foe[1]];
        let off = turn(0.0, dmath::atan2(d[1], d[0]) - dmath::atan2(NEAR[1], NEAR[0]), 1.0);
        k * (off.clamp(-MOST, MOST) - off)
    }

    /// The bull at the scene's moment: where it is told to be, and all it does there.
    fn acts(&self, s: &Scene<'_>) -> Option<Bull> {
        let t = s.t;
        let w = self.at(t)?;
        let beat = self.beat;
        let round = self.faces(s, &w);
        let mut b = Bull {
            z: w.z,
            step: w.step + 2.5 * round,
            ..Bull::stands(self.fits(s, &w, round), w.th + round)
        };
        let v = self.speed(t);
        let runs = matches!(w.gait, 1 | 6);
        b.gallop = if runs { ss(0.4, 3.5, v) } else { 0.0 };
        // at ease: its tail swings, its ears turn, it blinks
        b.tail = 0.55 * dmath::sin(t * 4.2) + 0.2 * dmath::sin(t * 9.1);
        b.ears = (
            0.5 + 0.16 * dmath::sin(t * 3.1) * f64::from(u8::from(rnd(3, (t / 0.7) as u64) > 0.5)),
            0.5 - 0.16 * dmath::sin(t * 2.7) * f64::from(u8::from(rnd(5, (t / 0.6) as u64) > 0.5)),
        );
        let blink = |at: f64| hump((t - at) / 0.14);
        let mut shut = if rnd(11, (t / 0.8) as u64) > 0.7 && !runs {
            hump((t / 0.8).fract() * 0.8 / 0.14)
        } else {
            0.0
        };
        let foe = s.foe;
        let land = self.landed();
        if t < land {
            // over the ropes: all eyes
            b.pitch = lerp(0.30, -0.28, ss(self.t0, land.min(self.t0 + 0.5 * beat), t));
            b.ears = (0.95, 0.95);
            b.flag = 0.9;
            b.mouth = 0.4;
            stare(&mut b, foe, 0.6, 0.5);
            return Some(b);
        }
        let age = t - land;
        if t < self.bolt {
            // it lands, brakes with all four, and there it is
            b.flat = 1.1 * spring(age, 2.6, 6.0);
            b.brace = ss(0.4, 2.4, v);
            b.pitch = 0.10 * spring((age - 0.25).max(0.0), 2.4, 6.0) * ss(0.2, 0.3, age);
            b.flag = lerp(0.9, 0.15, ss(0.2, 0.6, age));
            stare(&mut b, foe, 0.6, 1.0);
            if t >= self.look {
                // nothing moves
                (b.tail, b.ears) = (0.0, (0.55, 0.55));
                shut = blink(self.look + 0.18 * beat) + blink(self.clonk + 0.12 * beat);
                let to_him =
                    ss(self.clonk + 0.05, self.clonk + 0.13, t) * (1.0 - ss(self.wreath - 0.16, self.wreath - 0.06, t));
                if to_him > 0.0 {
                    // the eyes only: at him, and back
                    let mut o = b;
                    stare(&mut o, s.me, 0.9, 0.25);
                    b.look = lerp_p(b.look, o.look, to_him);
                }
                let up = pop((t - self.wreath) / 0.16) * f64::from(u8::from(t >= self.wreath));
                b.ears = lerp_p(b.ears, (0.95, 0.95), up);
            }
            if let Some(&h) = self.hearts.first().filter(|&&h| t >= h) {
                // it cannot believe its luck
                let a = t - h;
                b.nod += 0.16 * pop(a / 0.18);
                b.turn += 0.12 * dmath::sin(a * 5.0);
                b.roll = 0.05 * dmath::sin(a * 9.0);
                b.tail = 1.0 * dmath::sin(a * 19.0);
                b.flag = 0.75;
                b.mouth = 0.45 * ss(0.0, 0.1, a);
                b.rump = 0.12 * dmath::sin(a * 19.0);
                shut = 0.0;
            }
            if let Some(&h) = self.hearts.get(1).filter(|&&h| t >= h) {
                b.flat = -0.35 * spring(t - h, 3.0, 5.0);
            }
            b.lid = lerp(-1.0, 1.0, shut.min(1.0));
            return Some(b);
        }
        if t < self.slurp - OUT * beat {
            // after it: its tongue flies, its ears flap
            stare(&mut b, foe, 0.5, 1.0);
            b.reach = 0.14;
            b.nod += 0.08;
            b.flag = 0.92;
            b.tail = 0.5 * dmath::sin(w.step * 1.1);
            let f = 0.34 * dmath::sin(w.step * 2.0);
            b.ears = (0.42 + f, 0.42 + 0.34 * dmath::sin(w.step * 2.0 + 0.8));
            b.mouth = 0.55 * ss(self.bolt, self.bolt + 0.3, t);
            if v > 1.0 {
                b.tongue = Some([
                    2.05,
                    (0.12 * dmath::sin(w.step * 2.0)) as f32,
                    (0.62 + 0.10 * dmath::sin(w.step * 2.0 + 1.0)) as f32,
                ]);
            } else {
                b.tail = dmath::sin(t * 19.0);
                b.flag = 0.75;
                b.ears = (0.95, 0.95);
            }
            return Some(b);
        }
        if t < self.turns {
            stare(&mut b, foe, 0.6, 1.0);
            let a = (t - self.slurp) / beat;
            if a < HOME {
                b.mouth = 1.0 - 0.6 * ss(LICK, HOME, a);
                b.reach = 0.22 * (1.0 - ss(LICK, HOME, a));
                b.nod += lerp(-0.12, 0.20, ss(0.0, LICK, a));
                b.ears = (0.9, 0.9);
                let (tip, _) = self.tip(s, &b);
                b.tongue = Some(tip);
            } else {
                chews(&mut b, t - self.slurp - HOME * beat);
            }
            return Some(b);
        }
        if t < self.sit {
            // round, and its behind goes left and right: every cat before it jumps
            stare(&mut b, foe, 0.6, 0.0);
            let look_back = ss(self.turns, self.turns + 0.35 * beat, t);
            let last = self.wiggles.iter().rev().find(|&&g| t >= g);
            let n = self.wiggles.iter().filter(|&&g| t >= g).count();
            let side = if n % 2 == 1 { 1.0 } else { -1.0 };
            let go = last.map_or(0.0, |&g| ss(0.0, 0.16, t - g));
            let was = if n > 1 { -side } else { 0.0 };
            b.rump = 0.55 * lerp(was, side, go);
            b.roll = 0.16 * lerp(was, side, go);
            b.tail = 1.1 * lerp(was, side, go);
            b.flag = lerp(0.3, 1.0, look_back);
            b.gallop = 0.25 * ss(0.3, 2.0, v);
            chews(&mut b, t - self.slurp);
            // (it looks over its shoulder where it will sit)
            stare(&mut b, foe, 0.7, 0.9);
            b.sit = 0.6 * ss(0.0, 0.4, w.z);
            return Some(b);
        }
        if self.sat(t) {
            let a = t - self.sit;
            b.sit = 1.0;
            b.flat = 1.3 * spring(a, 2.4, 5.0);
            // whoever is under it tries to get out, twice
            let kick = [1.6, 2.6]
                .iter()
                .map(|&k| hump((a / beat * 4.0 - k) / 0.55))
                .fold(0.0, f64::max);
            b.z += 0.10 * kick;
            b.roll = 0.09 * kick * if a / beat > 0.5 { 1.0 } else { -1.0 };
            chews(&mut b, a);
            // it looks at whoever looks at it, and is happy
            let you = along_way(b.at, NEAR, 6.0);
            stare(&mut b, you, 6.0, 1.0);
            b.lid = lerp(-1.0, 0.15, ss(0.10, 0.22, a)).max(b.lid);
            b.flag = 0.1;
            b.tail = 0.9 * dmath::sin(a * 7.0);
            b.ears = (0.35, 0.35);
            return Some(b);
        }
        // and off it goes
        let a = t - self.rises();
        if self.sit < f64::MAX {
            b.sit = 1.0 - ss(0.0, 0.16, a);
        }
        b.flag = 0.85;
        b.mouth = 0.2;
        b.ears = (
            0.6 + 0.3 * dmath::sin(w.step * 2.0),
            0.6 + 0.3 * dmath::sin(w.step * 2.0 + 1.0),
        );
        if t >= self.moo {
            // one more look back
            let u = t - self.moo;
            let back = ss(0.0, 0.12, u) * (1.0 - ss(0.55, 0.8, u));
            let mut o = b;
            stare(&mut o, foe, 0.6, 1.0);
            b.turn = lerp(b.turn, o.turn, back);
            b.look = lerp_p(b.look, o.look, back);
            b.nod = 0.35 * back;
            b.mouth = lerp(0.2, 1.0, back);
        }
        Some(b)
    }

    /// Where the tip of its tongue is while it licks (its own frame), and where that is on the floor and how high.
    fn tip(&self, s: &Scene<'_>, b: &Bull) -> ([f32; 3], (W2, f64)) {
        let a = (s.t - self.slurp) / self.beat;
        // (the side of the enemy it is on)
        let d = [b.at[0] - s.foe[0], b.at[1] - s.foe[1]];
        let n = dmath::hypot(d[0], d[1]).max(1e-6);
        let on = |far: f64| [s.foe[0] + d[0] / n * far, s.foe[1] + d[1] / n * far];
        let head = lerp2(b.at, s.foe, 0.42);
        let (q, h) = if a < 0.0 {
            let u = ss(-OUT, 0.0, a);
            (lerp2(head, on(0.62), u), lerp(0.8, 0.35, u))
        } else if a < LICK {
            let u = a / LICK;
            (lerp2(on(0.62), on(-0.28), u), lerp(0.35, 1.55, u) + 0.25 * hump(u))
        } else {
            let u = ss(LICK, HOME, a);
            (lerp2(on(-0.28), head, u), lerp(1.55, 0.85, u) + 0.7 * hump(u))
        };
        (b.sees(q, h), (q, h))
    }
}

/// It turns its head to `q` on the floor, `h` high, and its eyes the rest of the way: `head` of it with its head (0 to 1).
fn stare(b: &mut Bull, q: W2, h: f64, head: f64) {
    let d = dirv(b.th);
    let e = [b.at[0] + d[0] * 0.9, b.at[1] + d[1] * 0.9];
    let to = [q[0] - e[0], q[1] - e[1]];
    let far = dmath::hypot(to[0], to[1]).max(0.3);
    let rel = turn(0.0, b.th - dmath::atan2(to[1], to[0]), 1.0);
    let up = dmath::atan2(h - 1.2, far);
    b.turn = (rel * 0.75 * head).clamp(-0.95, 0.95);
    b.nod = (up * 0.6 * head).clamp(-0.25, 0.45);
    // (its eyes stand on top of its head: whoever looks down on it must see them)
    b.look = ((rel - b.turn).clamp(-0.9, 0.9), (up - b.nod).clamp(0.12, 0.7));
}

/// The place `far` from `q` along `d`.
fn along_way(q: W2, d: W2, far: f64) -> W2 {
    [q[0] + d[0] * far, q[1] + d[1] * far]
}

/// It chews, blissfully.
fn chews(b: &mut Bull, age: f64) {
    let u = age * TAU * 2.4;
    b.chew = dmath::sin(u);
    b.mouth = 0.30 + 0.30 * dmath::cos(u);
    b.lid = 0.62;
    b.nod += 0.10 + 0.04 * dmath::sin(u);
    b.ears = (0.35 + 0.1 * dmath::sin(u), 0.35 - 0.1 * dmath::sin(u));
}

impl Love {
    fn now(&self, t: f64) -> Option<&Run> {
        self.runs.iter().rev().find(|r| t >= r.t0).filter(|r| r.on(t))
    }

    /// The bull of this moment: the one of its move, or the guest at the end.
    fn bull(&self, s: &Scene<'_>) -> Option<Bull> {
        if let Some(r) = self.now(s.t) {
            return r.acts(s);
        }
        let g = super::finale::guest(s)?;
        let mut b = Bull {
            step: g.step,
            gallop: 0.30 * hump(g.here.clamp(0.0, 0.999)),
            tail: 0.5 * dmath::sin(s.t * 3.0),
            lie: g.down,
            ..Bull::stands(g.at, g.th)
        };
        let calm = ss(0.8, 1.0, g.down);
        // (at him; then at whoever watches)
        stare(
            &mut b,
            lerp2(s.me, along_way(g.at, NEAR, 3.0), 0.75 * calm),
            0.8,
            0.6 + 0.4 * calm,
        );
        b.lid = lerp(-1.0, 0.62, calm).max(lerp(-1.0, 1.0, hump((s.t / 1.7).fract() * 1.7 / 0.16)));
        b.nod -= 0.10 * calm;
        b.ears = lerp_p((0.6, 0.6), (0.35, 0.35), calm);
        b.flag = 0.15;
        Some(b)
    }

    /// Whether his hand is to be seen: with the wreath, then on his heart.
    fn hand(r: &Run, t: f64) -> bool {
        t >= r.wreath_from() - 0.1 && t < r.up.min(r.end)
    }

    /// How deep the bull itself lies.
    fn depth(s: &Scene<'_>, b: &Bull) -> f64 {
        s.cam().depth(&[to_world(b.at[0], b.at[1], 0.8 + b.z)])[0]
    }

    /// Whether it is out of the ring in front: over the front ropes then.
    fn outside(b: &Bull) -> bool {
        b.at[0].max(b.at[1]) > 2.75
    }

    /// The marks on the floor: where it skidded, where it galloped.
    fn marks(r: &Run, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (t, dark) = (s.t, s.p.dark_floor());
        let land = r.landed();
        let gone = 1.0 - ss(3.0, 4.5, (t - land) / r.beat);
        if t > land && gone > 0.0 && land < f64::MAX {
            let to = t.min(r.bolt);
            let mut was: Option<Where> = None;
            for w in r.way.iter().filter(|w| w.t >= land - 0.02 && w.t <= to) {
                if let Some(a) = was {
                    let d = dirv(w.th);
                    for (x, y) in [(0.85, 0.32), (0.85, -0.32), (-0.75, 0.34), (-0.75, -0.34)] {
                        let at = |q: W2| px(s.cam(), [q[0] + d[0] * x - d[1] * y, q[1] + d[1] * x + d[0] * y], 0.0);
                        along(at(a.at), at(w.at), 4.2, |x, y, _, _| {
                            if (x * 7 + y * 13) % 5 != 0 {
                                mark(arr, dark, x, y, 0.5 * gone);
                            }
                        });
                    }
                }
                was = Some(*w);
            }
        }
        for &(at, q, th) in &r.prints {
            let a = t - at;
            if !(0.03..2.2).contains(&a) {
                continue;
            }
            let gone = 1.0 - ss(1.5, 2.2, a);
            let d = dirv(th);
            let c = px(s.cam(), q, 0.0);
            let f = px(s.cam(), [q[0] + d[0] * 0.2, q[1] + d[1] * 0.2], 0.0);
            let l = super::draw::dist(c, f).max(1e-6);
            let g = ((f.0 - c.0) / l, (f.1 - c.1) / l);
            for toe in [-1.0, 1.0] {
                let p = (c.0 - g.1 * 2.8 * toe, c.1 + g.0 * 2.3 * toe);
                super::draw::round(p, 2.2 + 1.4 * g.0.abs(), 2.0 + 1.0 * g.1.abs(), |x, y, _| {
                    mark(arr, dark, x, y, gone);
                });
            }
        }
    }

    /// Whoever it sits on: only the bell and the tips of the ears stick out, wherever its own outline ends.
    fn under(r: &Run, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some(shot) = shots(s).and_then(|x| x.bull.get()).and_then(Option::as_ref) else {
            return;
        };
        let a = s.t - r.sit;
        let c = px(s.cam(), r.sat_at, 0.35);
        // from the middle outwards, until there is no more bull
        let edge = |dx: f64, dy: f64| -> P2 {
            let mut last = 0.0;
            for i in 0..70 {
                let d = f64::from(i);
                if shot.depth((c.0 + dx * d) as i64, (c.1 + dy * d) as i64).is_some() {
                    last = d;
                }
            }
            let d = last.clamp(12.0, 62.0);
            (c.0 + dx * d, c.1 + dy * d)
        };
        let kick = dmath::sin(a * 31.0) * hump((a / r.beat).clamp(0.0, 0.999)).max(0.25);
        for side in [-1.0, 1.0] {
            let p = edge(side, 0.05);
            ear(arr, (p.0 - side * 5.0, p.1 + 1.0), side, 0.55 + 0.30 * kick * side, 1.0);
        }
        let p = edge(0.12, 1.0);
        if s.pose.bell {
            bell(
                arr,
                (p.0, p.1 + 6.0),
                8.0 * dmath::sin(a * 17.0) * (0.4 + 0.6 * spring(a, 0.2, 3.0).abs()),
                1.0,
            );
        }
    }

    /// Hearts, the wreath on its way, petals, dust.
    fn air(r: &Run, b: &Bull, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (t, beat) = (s.t, r.beat);
        let land = r.landed();
        if land < f64::MAX {
            dust(s, arr, r.at(land).map_or(r.stop, |w| w.at), t - land, 0.9, 8, None, 71);
            if t < r.bolt {
                // from under its hooves while it brakes
                for i in 0..4u64 {
                    let at = land + 0.04 + 0.05 * i as f64;
                    if let Some(w) = r.at(at).filter(|_| t >= at && r.speed(at) > 1.0) {
                        let d = dirv(w.th);
                        let side = if i % 2 == 0 { 0.35 } else { -0.35 };
                        let q = [w.at[0] + d[0] * 1.2 - d[1] * side, w.at[1] + d[1] * 1.2 + d[0] * side];
                        dust(s, arr, q, t - at, 0.6, 2, Some((w.th + side * 3.0, 0.7)), 90 + i);
                    }
                }
            }
        }
        for &(at, q, th) in &r.prints {
            dust(s, arr, q, t - at, 0.55, 2, Some((th + PI, 0.5)), (at * 1000.0) as u64);
        }
        let head = |q: [f32; 3]| -> P2 {
            let w = b.head_at(q);
            s.cam().wp(&[w])[0]
        };
        // the wreath: out of his hand, round the horns
        let from = r.wreath_from();
        if (from..r.wreath).contains(&t) {
            let u = (t - from) / (r.wreath - from);
            let f = s.foe_px();
            let c = arc(s.me_px(), (f.0, f.1 - s.ball_r(s.foe) - 6.0), 26.0, u);
            let wide = lerp(9.0, 17.0, u);
            wreath(arr, c, (wide, wide * lerp(0.9, 0.5, u)), (u * 5.0, u * 5.0 + TAU), 1.0);
        }
        // the hearts: a small one, a big one, and what is left of them flies behind it
        let top = {
            let p = head([0.0, 0.0, 1.0]);
            (p.0.clamp(34.0, 326.0), (p.1 - 26.0).max(150.0))
        };
        if let Some(&h) = r.hearts.first().filter(|&&h| t >= h) {
            let big = r.hearts.get(1).copied().unwrap_or(f64::MAX);
            let a = t - h;
            if t < big {
                heart(arr, (top.0, top.1 + 6.0 - 12.0 * a), 7.0 * pop(a / 0.16), 0.12);
            } else if t < r.slurp - 0.4 * beat {
                let a = t - big;
                let pulse = 1.0 + 0.10 * hump((a / beat * 2.0).fract() / 0.5);
                let small = 1.0 - ss(r.bolt + 0.6 * beat, r.bolt + 1.1 * beat, t);
                heart(
                    arr,
                    (top.0, top.1 - 8.0),
                    18.0 * pop(a / 0.2) * pulse * small,
                    0.10 * dmath::sin(a * 6.0),
                );
                strokes(arr, (top.0, top.1 - 8.0), a, 0.24, 24.0, 9, (-PI / 2.0, 1.9), WHITE);
            }
        }
        if t > r.bolt && r.bolt < f64::MAX {
            for (i, &(at, q, _)) in r.prints.iter().enumerate().filter(|(i, _)| i % 3 == 1) {
                let a = t - at;
                if (0.0..0.8).contains(&a) && at < r.slurp {
                    let p = px(s.cam(), q, 1.7 + 0.8 * a);
                    let sway = 4.0 * dmath::sin(a * 8.0 + i as f64);
                    heart(arr, (p.0 + sway, p.1), 5.5 * (1.0 - ss(0.4, 0.8, a)), 0.2);
                }
            }
        }
        // the lick: the wreath goes home on the tongue
        let a = (t - r.slurp) / beat;
        if (0.6 * LICK..HOME).contains(&a) {
            let (_, (q, h)) = r.tip(s, b);
            let c = px(s.cam(), q, h + 0.1);
            let small = 1.0 - 0.35 * ss(LICK, HOME, a);
            wreath(arr, c, (15.0 * small, 11.0 * small), (0.0, TAU), 1.0);
        }
        if a > 0.0 && a < 1.2 {
            let f = s.foe_px();
            for i in 0..7u64 {
                let th = -PI * (0.12 + 0.76 * rnd(17, i));
                let v = 60.0 + 70.0 * rnd(19, i);
                petal(
                    arr,
                    (f.0, f.1 - 24.0),
                    (v * dmath::cos(th), v * dmath::sin(th)),
                    t - r.slurp - 0.5 * LICK * beat,
                    i,
                    0.75,
                );
            }
        }
        // what it chews hangs out of its mouth, less and less
        if t > r.slurp + HOME * beat && t < r.rises().min(r.slurp + 3.2 * beat) {
            let a = t - r.slurp - HOME * beat;
            let left = 1.0 - ss(0.5 * beat, 2.6 * beat, a);
            let m = head([0.84, 0.05 * b.chew as f32, -0.38]);
            if left > 0.1 {
                daisy(arr, (m.0 - 4.0, m.1 + 2.0), 3.5 + 3.0 * left, 1.0);
                if left > 0.45 {
                    wreath(arr, (m.0 + 1.0, m.1 - 2.0), (8.0, 6.0), (0.1, 1.5), 1.0);
                }
            }
            for i in 0..6u64 {
                let at = 0.32 * beat * i as f64;
                let v = if i % 2 == 0 { -30.0 } else { 30.0 };
                petal(arr, m, (v, -14.0), a - at, i + 3, 0.6);
            }
        }
        // WHUMP
        if r.sit < f64::MAX {
            let a = t - r.sit;
            thud(s, arr, r.sat_at, a, 1.5);
            dust(s, arr, r.sat_at, a, 1.2, 12, None, 131);
            let c = px(s.cam(), r.sat_at, 0.6);
            strokes(arr, c, a, 0.22, 62.0, 7, (-PI / 2.0, 2.0), WHITE);
            let h = a - 0.45 * beat;
            if (0.0..0.55).contains(&h) {
                heart(
                    arr,
                    (top.0 + 5.0 * dmath::sin(h * 7.0), top.1 + 8.0 - 26.0 * h),
                    8.0 * pop(h / 0.15) * (1.0 - ss(0.35, 0.55, h)),
                    0.15,
                );
            }
        }
        if t >= r.moo {
            let a = t - r.moo;
            let m = head([0.9, 0.0, -0.3]);
            let out = head([1.6, 0.0, -0.1]);
            let th = dmath::atan2(out.1 - m.1, out.0 - m.0);
            strokes(arr, m, (a - 0.08).max(0.0) % 0.16, 0.16, 8.0, 3, (th, 0.5), WHITE);
            if a < 0.7 {
                heart(
                    arr,
                    (m.0 + 4.0, m.1 - 20.0 - 30.0 * a),
                    7.0 * pop(a / 0.15) * (1.0 - ss(0.45, 0.7, a)),
                    -0.15,
                );
            }
        }
    }

    /// Hearts in its eyes.
    fn eyes(r: &Run, b: &Bull, s: &Scene<'_>, arr: &mut Img<f32>, which: impl Fn(f32) -> bool) {
        let Some(&big) = r.hearts.get(1) else { return };
        if s.t < big || s.t >= r.slurp - OUT * r.beat || b.lid > -0.8 {
            return;
        }
        let Some(shot) = shots(s).and_then(|x| x.bull.get()).and_then(Option::as_ref) else {
            return;
        };
        for side in [-1.0f32, 1.0] {
            let w: V3 = b.eye_at(side);
            let p = s.cam().wp(&[w])[0];
            let z = s.cam().depth(&[w])[0];
            let Some(seen) = shot.depth(p.0 as i64, p.1 as i64).filter(|z| which(*z)) else {
                continue;
            };
            // (what is in front of an eye hides it)
            if f64::from(seen) > z - 0.19 * SIZE - 0.12 {
                heart(
                    arr,
                    (p.0, p.1 + 0.5),
                    4.6 + 0.8 * hump(((s.t - big) / r.beat * 2.0).fract() / 0.5),
                    0.0,
                );
            }
        }
    }
}

impl Run {
    /// When he lets go of the wreath.
    fn wreath_from(&self) -> f64 {
        if self.wreath < f64::MAX {
            self.wreath - 0.5 * self.beat
        } else {
            f64::MAX
        }
    }
}

impl Act for Love {
    fn read(&mut self, e: &Event) {
        let two = |i: usize| -> W2 { [e.f(i), e.f(i + 1)] };
        if e.kind == "bhl_start" {
            self.runs.push(Run {
                t0: e.f(3).min(e.t),
                beat: 0.5,
                stop: two(6),
                way: Vec::new(),
                thumps: Vec::new(),
                look: f64::MAX,
                clonk: f64::MAX,
                wreath: f64::MAX,
                hearts: Vec::new(),
                bolt: f64::MAX,
                slurp: f64::MAX,
                turns: f64::MAX,
                wiggles: Vec::new(),
                sit: f64::MAX,
                sat_at: two(8),
                up: f64::MAX,
                moo: f64::MAX,
                end: f64::MAX,
                prints: Vec::new(),
            });
            return;
        }
        let Some(r) = self.runs.last_mut().filter(|r| r.end == f64::MAX) else {
            return;
        };
        let t = e.t;
        match e.kind.as_str() {
            "bhl_pose" => r.way.push(Where {
                t,
                at: two(3),
                z: e.f(5),
                th: e.f(6),
                gait: e.i(7),
                step: e.f(8),
            }),
            "bhl_thump" => r.thumps.push(t),
            "bhl_look" => r.look = t,
            "bhl_clonk" => r.clonk = t,
            "bhl_wreath" => r.wreath = t,
            "bhl_heart" => r.hearts.push(t),
            "bhl_bolt" => r.bolt = t,
            "bhl_slurp" => r.slurp = t,
            "bhl_turn" => r.turns = t,
            "bhl_wiggle" => r.wiggles.push(t),
            "bhl_sit" => {
                r.sit = t;
                r.sat_at = two(3);
            }
            "bhl_up" => r.up = t,
            "bhl_moo" => r.moo = t,
            "bhl_end" | "bhl_off" => r.end = t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        for r in &mut self.runs {
            r.beat = p.show.grid.beat;
            r.finish(p);
        }
    }

    fn lasts(&self) -> f64 {
        // (the guest at the end)
        1e4
    }

    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let r = self.now(t).filter(|r| t < r.end && pose.mode == 7)?;
        let beat = p.show.grid.beat;
        if own {
            return None;
        }
        let mut b = Ball::up(pose.foe_z);
        let land = r.landed();
        if t < r.bolt {
            // the ground shakes; later its knees do
            for (i, &h) in r.thumps.iter().enumerate() {
                let up = [0.12, 0.2, 0.45][i.min(2)];
                b.lift = b.lift.max(up * hump((t - h) / 0.24));
            }
            let k = 0.08 * spring(t - land - 0.24, 4.0, 7.0) + 0.05 * spring(t - r.clonk, 5.0, 8.0);
            let scared = r.hearts.first().map_or(0.0, |&h| ss(h, h + beat, t));
            let small = 0.07 * scared + 0.10 * ss(r.hearts.get(1).map_or(f64::MAX, |h| h + 0.25 * beat), f64::MAX, t);
            b.shift = [
                0.035 * scared * dmath::sin(t * 88.0),
                -0.035 * scared * dmath::sin(t * 88.0),
            ];
            b.near = if b.lift > 0.02 { 0.6 } else { 0.0 };
            return Some(b.squash(1.0 + k + small, 1.0 - k - small));
        }
        if t < r.slurp {
            // run
            let u = (t - r.bolt) / beat;
            let h = dmath::sin(u * PI * 3.0).abs();
            b.lift = b.lift.max(0.24 * h);
            b.near = 0.0;
            let long = lerp(-0.08, 0.08, h) + 0.16 * hump(u / 0.3);
            return Some(b.squash(1.0 - long, 1.0 + long));
        }
        if t < r.sit {
            // up goes the tongue, and it with it; then it shudders
            let a = (t - r.slurp) / beat;
            let long = 0.20 * hump(a / (LICK + 0.1))
                - 0.07 * spring((t - r.slurp - LICK * beat).max(0.0), 4.0, 5.0) * ss(LICK, LICK + 0.05, a);
            let shake = 0.05 * ss(LICK, 0.4, a) * (1.0 - ss(0.8, 1.2, a)) * dmath::sin(t * 80.0);
            b.lift = b.lift.max(0.22 * hump(a / (LICK + 0.15)));
            b.shift = [RIGHT[0] * shake, RIGHT[1] * shake];
            return Some(b.squash(1.0 - long, 1.0 + long));
        }
        if r.sat(t) {
            return Some(Ball { hidden: true, ..b });
        }
        // flat as a plate, and round again
        let a = t - r.rises();
        let k = if a < 0.16 {
            0.62
        } else {
            0.62 * spring(a - 0.16, 2.6, 5.0)
        };
        Some(b.squash(1.0 + 0.7 * k, (1.0 - k).max(0.3)))
    }

    fn costume(&self, s: &Scene<'_>, base: &Costume) -> Option<Costume> {
        let t = s.t;
        let r = self.now(t).filter(|r| t < r.end && s.pose.mode == 7)?;
        let mut c = *base;
        let bull = r.at(t)?;
        let to = points([bull.at[0] - s.foe[0], bull.at[1] - s.foe[1]]);
        let toward = 0.7
            * if to.abs() < PI / 2.0 {
                dmath::sin(to)
            } else {
                to.signum()
            };
        if t < r.bolt {
            // ears up; then, slowly, it understands
            let scared = r.hearts.first().map_or(0.0, |&h| ss(h, h + 0.5 * r.beat, t));
            c.ears = lerp(0.55 + 0.5 * pop((t - r.t0) / 0.2), 0.10, scared);
            c.slide = lerp(toward, -0.35 * toward, scared) * ss(0.1, 0.3, t - r.t0);
            c.swing += 13.0 * spring(t - r.clonk, 2.6, 3.0) * f64::from(u8::from(t >= r.clonk));
            c.slide += 0.05 * scared * dmath::sin(t * 70.0);
        } else if t < r.slurp {
            let u = (t - r.bolt) / r.beat;
            c.slide = points(dirv(s.pose.foe_th)).clamp(-2.15, 2.15);
            c.dip = 0.2;
            c.ears = 0.05;
            c.flap = 0.45 * dmath::sin(u * TAU * 3.0);
            c.swing = 15.0 * dmath::sin(u * PI * 3.0 - 1.2);
        } else {
            let a = t - r.slurp;
            c.slide = 0.5 * spring(a, 3.0, 4.0) - 0.22 * ss(0.3, 0.6, a);
            c.ears = 0.15 + 0.8 * hump(a / 0.3);
            c.flap = 0.6 * spring(a, 6.0, 4.0);
        }
        c.wreath = t >= r.wreath && t < r.slurp + 0.6 * LICK * r.beat;
        if c.wreath {
            c.daisy = false;
        }
        Some(c)
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let Some(b) = self.bull(s) else {
            return Vec::new();
        };
        if let Some(x) = shots(s) {
            x.bull.get_or_init(|| b.shoot(s.cam()));
        }
        let own = Self::depth(s, &b);
        let balls = rounds(s);
        let r = self.now(s.t);
        let mut out = Vec::new();
        if r.is_some_and(|r| s.t < r.slurp + 3.0) {
            out.push((f64::MAX, FLOOR));
        }
        if !Self::outside(&b) {
            let zs = slots(&balls, own);
            if r.is_some_and(|r| r.sat(s.t)) {
                out.push((zs[0] + 0.01, UNDER));
            }
            let shot = shots(s).and_then(|x| x.bull.get()).and_then(Option::as_ref);
            let there = |i: usize| shot.is_some_and(|q| q.has(|z| slot(&balls, z) == i));
            let zs = zs.into_iter().enumerate().filter(|&(i, _)| there(i));
            out.extend(zs.map(|(i, z)| (z, i as u32)));
        }
        if r.is_some_and(|r| Self::hand(r, s.t)) {
            out.push((super::Form2::depth(s.cam(), &s.f.fs[s.k]) - 0.022, HIS));
        }
        if r.is_none() {
            return out;
        }
        out.push((f64::MIN, AIR));
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        let r = self.now(s.t);
        match layer {
            FLOOR => {
                if let Some(r) = r {
                    Self::marks(r, s, arr);
                }
            }
            UNDER => {
                if let Some(r) = r.filter(|r| r.sat(s.t)) {
                    Self::under(r, s, arr);
                }
            }
            HIS => {
                // his hand on his heart: he brought them together
                if let Some(r) = r {
                    let (c, q) = (s.me_px(), s.ball_r(s.me));
                    let f = s.foe_px();
                    let side = if f.0 > c.0 { 1.0 } else { -1.0 };
                    let up =
                        ss(r.wreath_from() - 0.1, r.wreath_from(), s.t) * (1.0 - ss(r.wreath, r.wreath + 0.2, s.t));
                    glove(
                        arr,
                        lerp_p((c.0 - 3.0, c.1 + 0.12 * q), (c.0 + side * (q + 8.0), c.1 - 8.0), up),
                    );
                }
            }
            AIR => {
                if let (Some(r), Some(b)) = (r, self.bull(s)) {
                    Self::air(r, &b, s, arr);
                }
            }
            i => {
                let balls = rounds(s);
                self.part(s, arr, |z| slot(&balls, z) == i as usize);
            }
        }
    }

    fn over(&self, s: &Scene<'_>) -> Option<f64> {
        let b = self.bull(s)?;
        Self::outside(&b).then(|| Self::depth(s, &b))
    }

    fn draw_over(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        self.part(s, arr, |_| true);
    }

    fn shadows(&self, s: &Scene<'_>) -> Vec<[V3; 4]> {
        self.bull(s).map_or_else(Vec::new, |b| b.body().casts())
    }

    fn hides_hp(&self, t: f64, own: bool) -> bool {
        !own && self.now(t).is_some_and(|r| r.sat(t))
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bhl_thump" => Some([0.35, 0.6, 1.3][e.i(3).clamp(0, 2) as usize]),
            "bhl_hoof" => Some(0.22),
            "bhl_sit" => Some(1.9),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bhl_thump" => Some([0.2, 0.35, 0.8][e.i(3).clamp(0, 2) as usize]),
            "bhl_sit" => Some(0.8),
            _ => None,
        }
    }
}

impl Love {
    /// Those pixels of the bull that are as deep as `which` says, and its eyes.
    fn part(&self, s: &Scene<'_>, arr: &mut Img<f32>, which: impl Fn(f32) -> bool) {
        let Some(shot) = shots(s).and_then(|x| x.bull.get()).and_then(Option::as_ref) else {
            return;
        };
        shot.draw(arr, Bull::edge(s.p.dark_floor()), |_, _, z| which(z));
        if let (Some(r), Some(b)) = (self.now(s.t), self.bull(s)) {
            Self::eyes(r, &b, s, arr, which);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_core::event::Value;

    /// A move with its first event, then a stand at `at`, 30 times a second for `sec` seconds, looking along `th`.
    fn stands(at: W2, th: f64, sec: f64) -> Run {
        let two = |q: W2| [Value::Float(q[0]), Value::Float(q[1])];
        let fields = [Value::Int(0), Value::Float(1.0)]
            .into_iter()
            .chain([at, at, [0.0; 2], [0.0; 2]].into_iter().flat_map(two))
            .collect();
        let mut m = Love::default();
        m.read(&Event {
            t: 1.0,
            kind: "bhl_start".into(),
            fields,
        });
        let mut r = m.runs.remove(0);
        r.way = (0..=(sec * 30.0) as i32)
            .map(|i| Where {
                t: 1.0 + f64::from(i) / 30.0,
                at,
                z: 0.0,
                th,
                gait: 0,
                step: 0.0,
            })
            .collect();
        r
    }

    #[test]
    fn a_bull_nobody_leads_any_more_leaves_the_ring_by_itself() {
        for at in [[0.0, 0.0], [2.2, -2.0], [-2.3, 0.4], [1.9, 1.9], [-2.4, -2.4]] {
            for th in [0.0, 1.5, 3.1, -1.2] {
                let mut r = stands(at, th, 1.0);
                r.end = 2.0;
                r.leaves();
                let last = r.way[r.way.len() - 1];
                assert!(last.at[0].abs().max(last.at[1].abs()) > 4.0, "{at:?} {th}: {last:?}");
                assert!(last.t < 4.1);
                for w in r.way.windows(2) {
                    let d = dmath::hypot(w[1].at[0] - w[0].at[0], w[1].at[1] - w[0].at[1]);
                    assert!(d < 0.27 && w[1].t > w[0].t, "it jumps {d}");
                    // (it does not go through the ropes)
                    let out = w[1].at[0].abs().max(w[1].at[1].abs());
                    assert!(!(2.95..3.2).contains(&out) || w[1].z > 0.8, "{at:?} {th}: {:?}", w[1]);
                }
            }
        }
    }

    #[test]
    fn between_two_poses_it_moves_smoothly_and_after_the_last_it_is_gone() {
        let mut r = stands([1.0, 0.0], 3.1, 0.5);
        r.way[3].at = [2.0, 0.0];
        r.way[3].th = -3.1;
        let t = (r.way[2].t + r.way[3].t) / 2.0;
        let w = r.at(t).unwrap();
        assert!((w.at[0] - 1.5).abs() < 1e-6);
        // (the short way round)
        assert!(dmath::cos(w.th) < -0.99, "{}", w.th);
        assert!(r.at(0.9).is_none() && r.at(2.0).is_none() && !r.on(2.0));
    }

    #[test]
    fn it_looks_at_whom_it_loves() {
        // it looks along the ring's x; its left is where `turn` grows
        for (q, left) in [([4.0, 2.0], -1.0), ([4.0, -2.0], 1.0)] {
            let mut b = Bull::stands([0.0; 2], 0.0);
            stare(&mut b, q, 0.6, 1.0);
            assert!(b.turn * left > 0.1, "{q:?}: {}", b.turn);
        }
        let mut b = Bull::stands([0.0; 2], 0.0);
        stare(&mut b, [-3.0, 0.1], 0.6, 1.0);
        assert!(b.turn.abs() <= 0.95 && b.look.0.abs() <= 0.9);
    }
}
