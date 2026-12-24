//! CATCH ME, its level 2 special. First it takes a run-up and leaps into the enemy's arms: the enemy, who suddenly has two
//! legs and two arms, holds it up in a perfect lift, sinks, straightens its knees once more, and is flat. The next time it
//! lifts the enemy over its head, until somebody throws it a bunch of flowers.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::img::Img;
use bf_picture::look::Phase;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Scene, foe, mode};
use super::body::{Arm, Body, Leg, UP_TOE, hoop, wide};
use super::lay::{Board, Lay, P2, Rgb, Tone};
use super::pen::{self, W2, deep, lerp, lerp_p, lerp2, pop, rnd, spring, ss};
use super::toe;

/// One of them.
#[derive(Clone, Debug, Default)]
struct Go {
    t0: f64,
    /// 0: it leaps; 1: it lifts.
    version: i64,
    me: W2,
    foe: W2,
    /// When it is caught (or has caught), and whether it worked.
    catch: Option<(f64, bool)>,
    /// The enemy's knees: when they give, and (the last) when they straighten.
    sinks: Vec<(f64, i64)>,
    splat: Option<f64>,
    /// When it lets go, and where the enemy lands; when that is.
    go: Option<(f64, W2)>,
    bonk: Option<(f64, W2)>,
    skid: Option<Skid>,
    end: f64,
}

/// A long slide on its face.
#[derive(Clone, Copy, Debug)]
struct Skid {
    t: f64,
    from: W2,
    to: W2,
    there: f64,
}

/// All of them in this fight.
#[derive(Default)]
pub(super) struct Catch(Vec<Go>);

/// How long the enemy's legs are when it stands straight, after each time they have given, and how long its arms are over
/// its ball (rig pixels).
const LEGS: [f64; 4] = [22.0, 15.0, 9.0, 3.5];
const HANDS: f64 = 17.0;
/// How much of a ball is under its middle when it stands on legs: the picture looks down on it.
const UNDER: f64 = 15.0;
/// Rig pixels to a ring unit of height.
const TALL: f64 = 19.0;
/// How far the middle of the enemy is over its own when it holds it up (rig pixels).
const OVER: f64 = 64.0;

/// How big the bunch of flowers is.
const BUNCH: f64 = 1.2;
/// How long it takes to stand up again before the move is over, or to throw the flowers away.
const UP: f64 = 0.32;
/// How long they lie there then.
const LIES: f64 = 3.0;
/// A ball that is flat is this much smaller: its round health ring would lie round nothing.
const FLAT: f64 = 0.94;

const SHOE: Tone = Tone::new([136, 78, 44], [82, 44, 26]).lit([186, 122, 76]);
const GLOVE: Tone = Tone::new([246, 246, 252], [176, 182, 206]);
const SWEAT: Tone = Tone::flat([120, 214, 255]);
const PAPER: Tone = Tone::new([244, 238, 226], [196, 184, 176]);

impl Go {
    /// The `b`th beat of it.
    fn at(&self, s: &Scene<'_>, b: f64) -> f64 {
        self.t0 + b * s.beat
    }

    fn caught(&self, s: &Scene<'_>) -> f64 {
        let beat = if self.version == 0 { 4.0 } else { 2.0 };
        self.catch.map_or(self.at(s, beat), |c| c.0)
    }

    /// Whether it does not work out.
    fn fails(&self) -> bool {
        self.catch.is_some_and(|c| !c.1) || self.skid.is_some()
    }

    fn splat(&self, s: &Scene<'_>) -> f64 {
        self.splat.unwrap_or_else(|| self.at(s, 8.0))
    }

    fn lets_go(&self, s: &Scene<'_>) -> f64 {
        self.go.map_or(self.at(s, 6.0), |g| g.0)
    }

    fn bonks(&self, s: &Scene<'_>) -> f64 {
        self.bonk.map_or(self.lets_go(s) + s.beat, |b| b.0)
    }

    /// How long the enemy's legs are at `t` while it carries (rig pixels).
    fn legs(&self, s: &Scene<'_>, t: f64) -> f64 {
        let caught = self.caught(s);
        if t < caught {
            // out they come, one spring; then on tiptoe with excitement
            let u = (t - self.at(s, 2.0)) / 0.28;
            let hop = 3.0 * dmath::sin(TAU * (t - self.t0) / (0.5 * s.beat)).max(0.0);
            return LEGS[0] * pop(u) + if u > 1.0 { hop } else { 0.0 };
        }
        let mut now = LEGS[0] - 9.0 * spring(t - caught, 2.6, 4.5) * ss(0.0, 0.06, t - caught);
        for &(at, i) in self.sinks.iter().filter(|k| k.0 <= t) {
            let age = t - at;
            now = if i >= 3 {
                // once more, with all it has
                lerp(LEGS[3], LEGS[0] + 2.0, ss(0.0, 0.92 * s.beat, age)) + 1.1 * dmath::sin(TAU * 11.0 * age)
            } else {
                let (a, b) = (LEGS[i.max(0) as usize], LEGS[i.max(0) as usize + 1]);
                lerp(a, b, ss(0.0, 0.07, age)) - 3.5 * spring(age - 0.07, 4.0, 7.0)
            };
        }
        // the last thing they do
        lerp(now, 0.0, ss(-0.09, 0.0, t - self.splat(s)))
    }

    /// How long its arms are over its ball.
    fn arms(&self, s: &Scene<'_>, t: f64) -> f64 {
        let caught = self.caught(s);
        let mut a = HANDS - 6.0 * spring(t - caught, 2.6, 5.0);
        for &(at, i) in self.sinks.iter().filter(|k| k.0 <= t) {
            a = if i >= 3 {
                lerp(7.0, HANDS + 2.0, ss(0.0, 0.9 * s.beat, t - at))
            } else {
                HANDS - 3.4 * (i + 1) as f64
            };
        }
        lerp(a, -12.0, ss(-0.09, 0.0, t - self.splat(s)))
    }

    /// How high the enemy's ball is on its legs, and how high its hands are (ring units).
    fn stands(&self, s: &Scene<'_>, t: f64) -> f64 {
        let off = self.caught(s) + 0.7 * s.beat;
        let down = if self.fails() { ss(off, off + 0.15, t) } else { 0.0 };
        ((UNDER + self.legs(s, t)) / TALL * ss(self.at(s, 2.0), self.at(s, 2.0) + 0.1, t) * (1.0 - down)).max(0.0)
    }

    fn hands(&self, s: &Scene<'_>, t: f64) -> f64 {
        self.stands(s, t) + R + (29.0 + self.arms(s, t) - 5.0) / TALL
    }

    /// Whether the enemy has legs now, and how far they are out.
    fn limbs(&self, s: &Scene<'_>) -> f64 {
        if self.version == 0 {
            let on = pop((s.t - self.at(s, 2.0)) / 0.28);
            let off = if self.fails() {
                self.caught(s) + 0.7 * s.beat
            } else {
                self.splat(s) + 1.25 * s.beat
            };
            on * (1.0 - ss(off, off + 0.15, s.t))
        } else if self.fails() {
            0.0
        } else {
            let end = self.bonks(s) + 0.7 * s.beat;
            pop((s.t - self.caught(s) + 0.1) / 0.25) * (1.0 - ss(end, end + 0.15, s.t))
        }
    }
}

/// Both hands on its hips: it is offended.
fn akimbo() -> [Arm; 2] {
    [
        Arm::new((-21.0, -10.0), (-58.0, -6.0), (-27.0, 17.0)),
        Arm::new((21.0, -10.0), (58.0, -6.0), (27.0, 17.0)),
    ]
}

/// Both hands over its head, `up` pixels over the middle of its ball, to carry something.
fn carry(up: f64) -> [Arm; 2] {
    [
        Arm::new((-21.0, -10.0), (-47.0, -0.55 * up), (-20.0, -up)),
        Arm::new((21.0, -10.0), (47.0, -0.55 * up), (20.0, -up)),
    ]
}

fn arms_mix(a: &[Arm; 2], b: &[Arm; 2], u: f64) -> [Arm; 2] {
    std::array::from_fn(|i| {
        let (a, b) = (&a[i], &b[i]);
        Arm::new(
            lerp_p(a.from, b.from, u),
            lerp_p(a.by, b.by, u),
            lerp_p(a.hand, b.hand, u),
        )
    })
}

impl Catch {
    /// The one that is on now.
    fn now(&self, s: &Scene<'_>) -> Option<&Go> {
        if s.phase != Phase::Fight {
            return None;
        }
        self.0.iter().rev().find(|g| g.t0 <= s.t && s.t < g.end)
    }

    /// Which side of the picture the enemy is on for it.
    fn side(s: &Scene<'_>, g: &Go) -> f64 {
        let (a, b) = (s.px(g.me, 0.0), s.px(g.foe, 0.0));
        if g.version == 0 {
            // (it trots away first: what counts is the way it leaps)
            let (a, b) = (
                s.px(s.was(s.k, g.at(s, 3.0)), 0.0),
                s.px(s.was(1 - s.k, g.at(s, 3.0)), 0.0),
            );
            return if b.0 >= a.0 { 1.0 } else { -1.0 };
        }
        if b.0 >= a.0 { 1.0 } else { -1.0 }
    }

    fn leaper(&self, s: &Scene<'_>, g: &Go) -> Body {
        let n = s.pose.layers.max(1) as f64;
        let x = Catch::side(s, g);
        let (run, leap, caught, splat) = (g.at(s, 2.0), g.at(s, 3.0), g.caught(s), g.splat(s));
        let t = s.t;
        if let Some(k) = g.skid.filter(|k| t >= k.t) {
            // up again, with a hop, as if it had been meant
            let u = ((t - g.end) / UP + 1.0).clamp(0.0, 1.0);
            let mut b = Body::mix(&skid(s, n, &k), &toe::trot(s, n, t, 1.0), pop(u));
            b.up += 16.0 * dmath::sin(PI * u).max(0.0);
            return b;
        }
        if t < run {
            // it makes itself small before it runs
            let u = ss(run - 0.55 * s.beat, run - 0.05, t);
            let mut b = Body::mix(&toe::trot(s, n, t, 1.0), &Body::plie(n), 0.8 * u);
            b.lean = lerp(b.lean, -0.14 * x, u);
            return b;
        }
        if t < leap {
            let mut b = toe::trot(s, n, t, 1.9);
            b.lean = 0.2 * x * ss(run, run + 0.12, t);
            let back = |a: Arm| Arm {
                hand: (a.hand.0 - 18.0 * x, a.hand.1 - 8.0),
                ..a
            };
            b.arms = b.arms.map(back);
            b.up -= 6.0 * ss(leap - 0.1, leap, t);
            return b;
        }
        if t < caught {
            let u = ((t - leap) / (caught - leap).max(0.05)).clamp(0.0, 1.0);
            let mut b = Body::mix(&Body::plie(n), &Body::leap(n, x), pop(u / 0.35));
            b.lean = x * lerp(-0.24, 0.16, u);
            b.tutu.droop = lerp(-13.0, 10.0, ss(0.4, 1.0, u));
            return Body::mix(&b, &Body::split(n), ss(0.82, 1.0, u));
        }
        let age = t - caught;
        let mut b = Body::split(n);
        if t < splat {
            // in the hands: the arms bloom to a hoop, as if nothing were wrong
            let u = pop(ss(0.1, 0.7, age / s.beat));
            b.arms = arms_mix(&wide(-10.0), &hoop(), u);
            let j = 0.8 * spring(age, 3.0, 4.5);
            b.up += 1.0 + 5.0 * j;
            b.tutu.droop += 9.0 * j;
            // it lies on them with its toes a little up, like a bow
            let lift = 7.0 * ss(0.1, 0.8, age / s.beat);
            for leg in [&mut b.stand, &mut b.free] {
                leg.ankle.1 -= 0.5 * lift;
                leg.toe.1 -= 1.3 * lift;
            }
            for &(at, i) in g.sinks.iter().filter(|k| k.0 <= t && k.1 < 3) {
                // every time it sinks its skirt is a moment late, and its arms fly out
                let j = spring(t - at, 3.6, 6.0);
                b.tutu.droop -= 7.0 * j;
                b.arms = arms_mix(&b.arms, &wide(-14.0), (0.75 * (1.0 - ss(0.12, 0.34, t - at))).max(0.0));
                b.lean += 0.035 * j * if i % 2 == 0 { 1.0 } else { -1.0 };
            }
            // the moment before the end: it knows
            let fall = ss(splat - 0.09, splat, t);
            b.tutu.droop -= 16.0 * fall;
            b.arms = arms_mix(&b.arms, &wide(-34.0), fall);
            return b;
        }
        let age = t - splat;
        let off = 0.85 * s.beat;
        let j = spring(age, 3.0, 5.5);
        b.up += 4.0 * j;
        b.sy *= 1.0 - 0.15 * j;
        b.sx *= 1.0 + 0.12 * j;
        b.tutu.droop += 12.0 * j;
        b.arms = wide(lerp(-34.0, 12.0, ss(0.0, 0.25, age)));
        b.tiara.off = (4.0 * ss(0.0, 0.1, age), 0.0);
        b.tiara.turn = 0.3 * ss(0.0, 0.1, age);
        if age < off {
            return b;
        }
        // up, tiara straight, hands on its hips
        let u = (age - off) / 0.24;
        let mut up = toe::trot(s, n, t, 1.0);
        up.arms = akimbo();
        up.lean = -0.09 * x;
        let mut b = Body::mix(&b, &up, pop(u));
        b.up += 20.0 * (dmath::sin(PI * u.clamp(0.0, 1.0))).max(0.0);
        b
    }

    fn lifter(&self, s: &Scene<'_>, g: &Go) -> Body {
        let n = s.pose.layers.max(1) as f64;
        let t = s.t;
        let (caught, go, bonk) = (g.caught(s), g.lets_go(s), g.bonks(s));
        let x = Catch::side(s, g);
        if t < caught {
            // there it goes, and down to take hold of it
            let u = ss(caught - 0.42, caught - 0.08, t);
            let mut b = Body::mix(&toe::trot(s, n, t, 1.3), &Body::plie(n), u);
            b.up -= 4.0 * u;
            b.lean += 0.13 * x * u;
            let to = [
                Arm::new((-21.0, 0.0), (-34.0, 14.0), (-24.0 + 20.0 * x, 22.0)),
                Arm::new((21.0, 0.0), (34.0, 14.0), (24.0 + 20.0 * x, 22.0)),
            ];
            b.arms = arms_mix(&b.arms, &to, u);
            return b;
        }
        let up = pop((t - caught) / 0.3);
        let mut b = Body::mix(&Body::plie(n), &Body::stand(n), up);
        b.arms = arms_mix(&Body::plie(n).arms, &carry(OVER - 26.0), up);
        b.tutu.droop += 6.0 * spring(t - caught, 3.0, 5.0);
        if g.fails() {
            // it has lifted nothing at all, and it is proud of it, until it looks up
            let u = ss(caught + 1.1 * s.beat, caught + 1.25 * s.beat, t);
            b.bend = -0.2 * x * u;
            b.arms = arms_mix(&b.arms, &wide(12.0), pop((t - caught - 1.6 * s.beat) / 0.2));
            return b;
        }
        // the weight: a tremble that grows; on its toe all the same
        let w = ss(caught, go, t);
        b.lean += 0.012 * (0.4 + w) * dmath::sin(TAU * 7.0 * t);
        b.up -= 2.5 * w;
        let (flowers, enemy) = (g.at(s, 5.0), g.at(s, 5.5));
        // to the flowers, up to the enemy, to the flowers
        let to = 0.27 * x * pop((t - flowers) / 0.16);
        let back = -0.36 * x * pop((t - enemy) / 0.16);
        let once = 0.30 * x * pop((t - go + 0.12) / 0.16);
        b.bend = to + back + once;
        b.lean -= 0.35 * b.bend;
        if t >= go {
            // off with it: both arms to the flowers
            let u = pop((t - go) / 0.14);
            let hold = [
                Arm::new((-20.0 * x, 4.0), (-14.0 * x, 26.0), (25.0 * x, 21.0)),
                Arm::new((22.0 * x, -4.0), (55.0 * x, 2.0), (41.0 * x, 19.0)),
            ];
            let hold = if x > 0.0 { hold } else { [hold[1], hold[0]] };
            b.arms = arms_mix(&b.arms, &hold, u);
            b.bend = lerp(b.bend, 0.14 * x, u);
            // away with them, it has a fight to win
            let done = ss(g.end - UP, g.end - 0.12, t);
            b.arms = arms_mix(&b.arms, &wide(-12.0), done);
            b.bend = lerp(b.bend, 0.0, done);
            // it smells them, twice
            for sniff in [0.45, 0.95] {
                let v = (t - bonk - sniff * s.beat) / (0.36 * s.beat);
                if (0.0..1.0).contains(&v) {
                    let k = dmath::sin(PI * v);
                    b.bend += 0.12 * x * k;
                    b.up += 4.0 * k;
                    b.sy *= 1.0 + 0.05 * k;
                }
            }
        }
        b
    }

    /// Where the flowers are on the picture, how they are turned, and how big; if there are any now.
    fn bouquet(&self, s: &Scene<'_>, g: &Go) -> Option<(P2, f64, f64)> {
        let (flies, hangs, go) = (g.at(s, 4.0), g.at(s, 5.0), g.lets_go(s));
        if g.version != 1 || g.fails() || s.t < flies || s.t >= g.end + LIES {
            return None;
        }
        let x = Catch::side(s, g);
        if s.t >= g.end - UP {
            // over its shoulder, and there they lie
            let at = s.was(s.k, g.end - UP);
            let to = [0.9, -0.9].map(|v| v * x);
            let q = [(at[0] + to[0]).clamp(-2.5, 2.5), (at[1] + to[1]).clamp(-2.5, 2.5)];
            let u = ((s.t - g.end + UP) / 0.55).clamp(0.0, 1.0);
            let from = s.px(at, 3.8);
            let p = pen::arc((from.0 + 35.0 * x, from.1), s.px(q, 0.1), 34.0, u);
            let k = BUNCH * (1.0 - ss(g.end + LIES - 0.25, g.end + LIES, s.t));
            return Some((p, x * (0.32 + 7.5 * u), k));
        }
        let b = self.lifter(s, g);
        let place = s.place(&b);
        let held = place.board.at((35.0 * x, 3.0));
        let foot = s.foot_px();
        let hang = (foot.0 + 76.0 * x, foot.1 - 0.95 * UP_TOE);
        if s.t < hangs {
            // over the heads of the crowd, in a high bow
            let u = (s.t - flies) / (hangs - flies).max(0.05);
            let from = (if x > 0.0 { 380.0 } else { -20.0 }, hang.1 - 40.0);
            let p = pen::arc(from, hang, 46.0, 1.0 - (1.0 - u) * (1.0 - u));
            return Some((p, x * (6.0 * (1.0 - u) + 0.3), BUNCH));
        }
        if s.t < go + 0.1 {
            // there it hangs: take me
            let u = ss(go - 0.16, go + 0.1, s.t);
            let sway = 4.0 * dmath::sin(TAU * (s.t - hangs) / s.beat);
            let p = (
                hang.0 + sway,
                hang.1 - 5.0 * dmath::sin(PI * ((s.t - hangs) / s.beat).min(1.0)),
            );
            return Some((lerp_p(p, held, u), 0.3 * x + 0.05 * sway, BUNCH));
        }
        Some((held, 0.32 * x + b.bend, BUNCH))
    }

    /// The flowers it has thrown away in the last one.
    fn thrown(&self, s: &Scene<'_>) -> Option<(P2, f64, f64)> {
        let g = self.0.iter().rev().find(|g| g.t0 <= s.t)?;
        (s.t >= g.end && s.phase == Phase::Fight)
            .then(|| self.bouquet(s, g))
            .flatten()
    }

    /// The enemy's arms and legs, seen from its ball at `c`, `k` picture pixels to a rig pixel.
    fn limbs(&self, s: &Scene<'_>, g: &Go, l: &mut Lay, front: bool) {
        let grow = g.limbs(s);
        if grow < 0.05 {
            return;
        }
        let col = s.p.col[1 - s.k];
        let tone = Tone::new(col.map(|v| v as u8), col.map(|v| (0.58 * v) as u8));
        let c = s.foe_px();
        let b = Board::new(c, s.foe_r() / 22.0, s.foe_ball.turn, false);
        let t = s.t;
        let wag = |hz: f64, i: f64| dmath::sin(TAU * hz * t + 2.4 * i);
        let mut arms: [(P2, P2); 2] = [((0.0, 0.0), (0.0, 0.0)); 2];
        let mut legs: [(P2, P2); 2] = arms;
        let mut thumbs = false;
        let flat = s.pose.does == foe::FLAT || (g.version == 0 && t >= g.splat(s) && s.foe_ball.sy < 0.6);
        for i in 0..2 {
            let x = if i == 0 { -1.0 } else { 1.0 };
            let j = i as f64;
            (arms[i], legs[i]) = if flat {
                // a glove and a shoe sticking out on each side
                thumbs = true;
                let y = 22.0 * (1.0 - s.foe_ball.sy);
                (
                    ((x * 38.0, y - 4.0), (x * 50.0, y - 9.0 + 0.8 * wag(3.0, j))),
                    ((x * 20.0, y + 10.0), (x * 27.0, y + 15.0)),
                )
            } else if g.version == 0 {
                let stand = UNDER + g.legs(s, t) + 9.0;
                let shake = if t >= g.caught(s) { 1.6 * wag(9.0, j) } else { 0.0 };
                let bent = (LEGS[0] + 4.0 - g.legs(s, t)).max(0.0);
                let leg = (
                    (x * (16.0 + 0.95 * bent) + shake, 22.0 + 0.45 * (stand - 22.0)),
                    (x * 15.0, stand),
                );
                let arm = if t < g.caught(s) {
                    // here! no, here!
                    let w = 5.0 * wag(2.6, j);
                    ((x * 41.0, -8.0), (x * 40.0 + w, -36.0 - 2.0 * wag(5.2, j)))
                } else {
                    let a = g.arms(s, t);
                    ((x * (47.0 - 0.3 * a), -10.0 - 0.6 * a), (x * 25.0, -26.0 - a))
                };
                (arm, leg)
            } else if t < g.lets_go(s) {
                // held up, it dances too: one leg out behind, the arms like wings
                let sway = 2.0 * wag(1.1, 0.0);
                (
                    ((x * 40.0, -18.0 + sway), (x * 56.0, -14.0 - sway)),
                    ((x * 30.0, 22.0), (x * 50.0, 16.0 + sway * x)),
                )
            } else {
                // and now there is nothing under it
                (
                    (
                        (x * 38.0, -20.0 + 10.0 * wag(5.0, j)),
                        (x * 46.0, -34.0 + 14.0 * wag(5.0, j)),
                    ),
                    (
                        (x * 22.0 + 6.0 * wag(4.0, j), 34.0),
                        (x * 20.0 + 13.0 * wag(4.0, j), 48.0),
                    ),
                )
            };
        }
        for i in 0..2 {
            let x = if i == 0 { -1.0 } else { 1.0 };
            let (hip, arm) = ((x * 11.0, 20.0), (x * 23.0, -6.0));
            let out = |a: P2, p: P2| lerp_p(a, p, grow);
            let (knee, foot) = (out(hip, legs[i].0), out(hip, legs[i].1));
            let (elbow, hand) = (out(arm, arms[i].0), out(arm, arms[i].1));
            if !front {
                l.cut(&b, tone, |c| {
                    c.tube(&[(hip, 9.0), (knee, 8.0), (foot, 7.0)]);
                });
                l.cut(&b, SHOE, |c| {
                    c.oval((foot.0 + 4.0 * x, foot.1), 9.5 * grow, 5.0 * grow);
                });
                l.cut(&b, tone, |c| {
                    c.tube(&[(arm, 8.0), (elbow, 7.5), (hand, 6.5)]);
                });
            }
            // (its gloves lie over what it holds)
            l.cut(&b, GLOVE, |c| {
                c.disc(hand, 6.0 * grow);
                let thumb = if thumbs {
                    (hand.0, hand.1 - 9.0)
                } else {
                    (hand.0 - 6.0 * x, hand.1 - 3.0)
                };
                c.rod(hand, thumb, 5.0 * grow, 4.4 * grow);
            });
        }
        if !front && g.version == 0 && t >= g.caught(s) + 0.3 * s.beat && !flat {
            for i in 0..4 {
                let u = (2.1 * t + rnd(i, 1)).fract();
                let x = if i % 2 == 0 { -1.0 } else { 1.0 };
                let p = (
                    x * (36.0 + 24.0 * u),
                    -24.0 + 9.0 * (i / 2) as f64 - 26.0 * u + 44.0 * u * u,
                );
                let q = (p.0 - 4.0 * x, p.1 + 1.0 - 7.0 * (1.0 - 1.6 * u));
                l.cut(&b, SWEAT, |c| {
                    c.rod(p, q, 7.5 * (1.0 - 0.5 * u), 2.6);
                });
            }
        }
    }
}

/// The long skid: its ball on the floor in front, its legs behind it, and then they come down one after the other.
fn skid(s: &Scene<'_>, n: f64, k: &Skid) -> Body {
    let (a, b) = (s.px(k.from, 0.0), s.px(k.to, 0.0));
    let x = if b.0 >= a.0 { 1.0 } else { -1.0 };
    let mut b = Body::stand(n);
    let age = s.t - k.there;
    let on = s.t < k.there;
    b.lean = 1.12 * x;
    b.up = 30.0;
    let kick = |i: f64| {
        if on {
            5.0 * dmath::sin(TAU * 6.0 * s.t + PI * i)
        } else {
            0.0
        }
    };
    // (`y` down is behind it now)
    let up = if on { 0.0 } else { spring(age, 3.0, 4.0) };
    let leg = |i: f64, side: f64| {
        let y = kick(i) + 6.0 * up;
        Leg::new(
            (6.0 * side, 36.0),
            (8.0 * side - y * x, 58.0),
            (7.0 * side - 1.6 * y * x, 78.0),
            (6.0 * side - 2.4 * y * x, 97.0),
            side,
        )
    };
    b.stand = leg(0.0, -1.0);
    b.free = leg(1.0, 1.0);
    b.arms = [
        Arm::new((-20.0, -12.0), (-34.0, -30.0), (-24.0, -52.0)),
        Arm::new((20.0, -12.0), (34.0, -30.0), (24.0, -52.0)),
    ];
    b.tutu.droop = -6.0;
    b.tutu.at.1 = 20.0;
    b.tiara.off = (0.0, -5.0);
    b.sx = 1.0 + 0.04 * up;
    b
}

/// A bunch of flowers in white paper with a pink bow, its middle at `c`.
pub(super) fn bouquet(l: &mut Lay, c: P2, turn: f64, k: f64) {
    let b = Board::new(c, k, turn, false);
    // the stems, a hand's breadth out of the paper
    l.cut(&b, Tone::new([64, 168, 96], [28, 104, 66]), |c| {
        for (x, y) in [(-9.0, 27.0), (-3.5, 30.0), (3.0, 29.0), (9.0, 26.0)] {
            c.rod((0.3 * x, 11.0), (x, y), 1.9, 1.7);
        }
    });
    l.cut(&b, Tone::flat([44, 140, 84]), |c| {
        c.poly(&[(-15.0, -6.0), (-10.0, -20.0), (0.0, -14.0), (10.0, -21.0), (15.0, -6.0)]);
    });
    l.cut(&b, PAPER, |c| {
        c.poly(&[
            (-14.0, -6.0),
            (-6.0, -9.0),
            (0.0, -5.0),
            (6.0, -9.0),
            (14.0, -6.0),
            (3.5, 17.0),
            (-3.5, 17.0),
        ]);
    });
    for (x, y) in [(-10.0, -11.0), (10.0, -11.0), (-4.5, -17.0), (5.0, -17.0), (0.0, -9.5)] {
        let at = b.at((x, y));
        l.cut(
            &Board::new(at, k, turn, false),
            Tone::new([226, 40, 72], [150, 16, 58]).lit([255, 128, 140]),
            |c| {
                c.disc((0.0, 0.0), 4.6);
            },
        );
        l.cut(&Board::new(at, k, turn, false), Tone::flat([150, 16, 58]).bare(), |c| {
            c.rod((-2.0, 0.2), (1.5, 0.9), 1.2, 1.2);
        });
    }
    l.cut(&b, Tone::new([255, 92, 150], [184, 44, 108]), |c| {
        c.poly(&[(0.0, 6.0), (-9.0, 2.0), (-9.0, 11.0)]);
        c.poly(&[(0.0, 6.0), (9.0, 2.0), (9.0, 11.0)]);
        c.disc((0.0, 6.5), 2.6);
    });
}

impl Act for Catch {
    fn read(&mut self, e: &Event) {
        if e.kind == "bcc_start" {
            self.0.push(Go {
                t0: if e.f(3) > 0.0 { e.f(3) } else { e.t },
                version: e.i(4),
                me: [e.f(5), e.f(6)],
                foe: [e.f(7), e.f(8)],
                end: f64::MAX,
                ..Go::default()
            });
            return;
        }
        let Some(g) = self.0.last_mut() else { return };
        match e.kind.as_str() {
            "bcc_catch" => g.catch = Some((e.t, e.i(3) == 1)),
            "bcc_sink" => g.sinks.push((e.t, e.i(3))),
            "bcc_splat" => g.splat = Some(e.t),
            "bcc_go" => g.go = Some((e.t, [e.f(5), e.f(6)])),
            "bcc_bonk" => g.bonk = Some((e.t, [e.f(3), e.f(4)])),
            "bcc_skid" => {
                g.skid = Some(Skid {
                    t: e.t,
                    from: [e.f(3), e.f(4)],
                    to: [e.f(5), e.f(6)],
                    there: e.f(7).max(e.t),
                });
            }
            "bcc_end" => g.end = e.t,
            _ => {}
        }
    }

    /// In the hands it is where the hands are.
    fn stage(&self, s: &mut Scene<'_>) {
        let Some(g) = self.now(s).filter(|g| g.version == 0 && !g.fails()) else {
            return;
        };
        let (leap, caught, splat) = (g.at(s, 3.0), g.caught(s), g.splat(s));
        let t = s.t;
        if t < leap || s.pose.mode != mode::CATCH {
            return;
        }
        let from = s.was(s.k, leap);
        if t < caught {
            let u = ((t - leap) / (caught - leap).max(0.05)).clamp(0.0, 1.0);
            s.me = lerp2(from, s.foe, u);
            // (over the hands and down into them)
            s.pose.me_z = g.hands(s, caught) * u + 7.0 * u * (1.0 - u);
        } else if t < splat {
            s.me = s.foe;
            s.pose.me_z = g.hands(s, t);
        } else {
            // it sits on what is left, then steps off to where the fight has it
            let off = ss(0.85 * s.beat, 0.85 * s.beat + 0.24, t - splat);
            s.me = lerp2(s.foe, s.me, off);
            s.pose.me_z = 0.45 * (1.0 - off);
        }
    }

    fn body(&self, s: &Scene<'_>) -> Option<Option<Body>> {
        if s.pose.mode != mode::CATCH {
            return None;
        }
        let g = self.now(s)?;
        Some(Some(if g.version == 0 {
            self.leaper(s, g)
        } else {
            self.lifter(s, g)
        }))
    }

    fn ball(&self, s: &Scene<'_>, own: bool) -> Option<Ball> {
        let g = self.now(s)?;
        if own {
            // (what it lies on is behind it)
            return (s.pose.me_z > 0.02).then(|| Ball {
                near: 0.8,
                ..Ball::up(s.pose.me_z)
            });
        }
        let t = s.t;
        if g.version == 0 {
            if t < g.at(s, 2.0) || (g.fails() && t >= g.caught(s) + 0.7 * s.beat + 0.15) {
                return None;
            }
            let splat = g.splat(s);
            if t < splat || g.fails() {
                let mut b = Ball::up(g.stands(s, t));
                (b.near, b.shadeless) = (0.0, true);
                // proud of itself, then afraid
                let j = spring(t - g.caught(s), 3.0, 5.0);
                return Some(if t >= g.caught(s) {
                    b.squash(1.0 + 0.1 * j, 1.0 - 0.12 * j)
                } else {
                    b
                });
            }
            let up = splat + 1.0 * s.beat;
            let mut b = Ball::up(0.0);
            if t < up {
                let j = spring(t - splat, 5.0, 9.0);
                (b.scale, b.shadeless) = (FLAT, true);
                return Some(b.squash(1.85 + 0.2 * j, 0.34 - 0.08 * j));
            }
            // like a cushion that nobody sits on any more
            let j = spring(t - up, 3.2, 5.0);
            if t - up > 1.2 {
                return None;
            }
            b.lift = 0.5 * (dmath::sin(PI * ((t - up) / 0.3).min(1.0))).max(0.0);
            b.scale = if j > 0.4 { FLAT } else { 1.0 };
            return Some(b.squash(1.0 + 0.85 * j.max(-0.3), 1.0 - 0.66 * j));
        }
        let (caught, go, bonk) = (g.caught(s), g.lets_go(s), g.bonks(s));
        if g.fails() {
            return None;
        }
        if t < caught - 0.02 {
            // it takes hold of it from behind: who stood before it stays before it
            let was = caught - 0.6;
            let before = s.px(s.was(1 - s.k, was), 0.0).1 >= s.px(s.was(s.k, was), 0.0).1;
            return (t >= was && before).then(|| Ball {
                near: 1.2,
                ..Ball::up(0.0)
            });
        }
        if t < go {
            // up over its head in one swing
            let body = self.lifter(s, g);
            let over = s.place(&body).board.at((0.0, -OVER));
            let u = pop((t - caught) / 0.3);
            let q = lerp2(s.foe, s.me, u.clamp(0.0, 1.0));
            let mut b = Ball::up((s.lift_to(q, over.1) * u).max(0.0));
            let aside = (over.0 - s.px(q, R + b.lift).0) / pen::ppu(&s.cam, q, R + b.lift).max(1.0) * u.clamp(0.0, 1.0);
            let d = aside / bf_picture::scene::S2;
            b.off = [q[0] - s.foe[0] + d, q[1] - s.foe[1] - d];
            b.turn = 0.07 * dmath::sin(TAU * 0.8 * (t - caught));
            (b.near, b.scale, b.shadeless) = (1.2, 0.96, true);
            return Some(b);
        }
        if t < bonk {
            // for a moment nothing happens to it
            let u = ((t - go) / (bonk - go).max(0.05)).clamp(0.0, 1.0);
            let from = s.lift_to(s.me, s.foot_px().1 - UP_TOE - OVER);
            let v = ss(0.0, 1.0, (u - 0.22) / 0.78) * ((u - 0.22) / 0.78).clamp(0.0, 1.0);
            let to = g.go.map_or(s.foe, |x| x.1);
            let q = lerp2(s.me, to, ss(0.15, 1.0, u));
            let mut b = Ball::up(from * (1.0 - v));
            b.off = [q[0] - s.foe[0], q[1] - s.foe[1]];
            b.turn = -(PI * v * Catch::side(s, g));
            (b.near, b.shadeless) = (1.2 * (1.0 - v), true);
            return Some(b.squash(1.0 - 0.1 * v, 1.0 + 0.14 * v));
        }
        let age = t - bonk;
        if age > 1.3 {
            return None;
        }
        let j = spring(age, 2.8, 4.2);
        let mut b = Ball::up(0.0);
        // it stays on its head for a while
        b.turn = -PI * Catch::side(s, g) * (1.0 + pop((age - 0.6 * s.beat) / 0.25));
        b.scale = if j > 0.6 { FLAT } else { 1.0 };
        Some(b.squash(1.0 + 0.6 * j, 1.0 - 0.6 * j))
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let Some(g) = self.now(s) else {
            return if self.thrown(s).is_some() {
                vec![(f64::MAX, 4)]
            } else {
                Vec::new()
            };
        };
        let b = s.foe_ball;
        let q = [s.foe[0] + b.off[0], s.foe[1] + b.off[1]];
        let z = deep(&s.cam, q, R + b.lift) - b.near;
        let mut out = vec![(f64::MAX, 0), (z + 0.01, 1)];
        if g.version == 0 && s.t >= g.caught(s) && s.t < g.splat(s) && !g.fails() {
            // the hands, over its legs
            out.push((deep(&s.cam, s.me, R + s.pose.me_z) - 1.0, 2));
        }
        out.push((f64::MIN, 3));
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        let mut l = Lay::new();
        if let (4, Some((c, turn, k))) = (layer, self.thrown(s)) {
            bouquet(&mut l, c, turn, k);
            return l.on(arr, 1.0);
        }
        let Some(g) = self.now(s) else { return };
        match layer {
            0 => {
                // the enemy's own shadow, under its feet
                if s.foe_ball.shadeless && s.foe_ball.sy > 0.6 {
                    let b = s.foe_ball;
                    let q = [s.foe[0] + b.off[0], s.foe[1] + b.off[1]];
                    let c = s.px(q, 0.0);
                    let less = 1.0 / (1.0 + 0.10 * b.lift);
                    pen::shadow(arr, (c.0, c.1 + 6.0), 27.0 * less, 11.0 * less, 0.42 * less);
                }
                let marks = [(g.splat, 0.55, 18, 2.6), (g.bonk.map(|b| b.0), 0.45, 11, 1.8)];
                for (i, (t0, life, n, far)) in marks.into_iter().enumerate() {
                    if let Some(t0) = t0 {
                        let at = g.bonk.map_or(s.foe, |b| b.1);
                        pen::dust_ring(arr, &s.cam, at, s.t - t0, life, n, far, 900 + 50 * i as u64);
                    }
                }
                if let Some(k) = g.skid.filter(|k| s.t >= k.t) {
                    // two lines in the floor, and dust all along
                    let u = ((s.t - k.t) / (k.there - k.t).max(0.05)).clamp(0.0, 1.0);
                    for i in 0..12 {
                        let v = f64::from(i) / 12.0;
                        let age = s.t - (k.t + v * (k.there - k.t));
                        if u >= v && age < 0.6 {
                            let q = lerp2(k.from, k.to, v);
                            pen::dust_ring(arr, &s.cam, q, age, 0.55, 4, 0.7, 300 + 9 * i as u64);
                        }
                    }
                }
            }
            1 => self.limbs(s, g, &mut l, false),
            2 => {
                self.limbs(s, g, &mut l, true);
            }
            _ => {
                if let Some((c, turn, k)) = self.bouquet(s, g) {
                    bouquet(&mut l, c, turn, k);
                    let age = s.t - g.lets_go(s) - 0.1;
                    for i in 0..4 {
                        // a few petals come off
                        let u = (age - 0.12 * f64::from(i)) / 0.9;
                        if (0.0..1.0).contains(&u) {
                            let x = c.0 + (f64::from(i) - 1.5) * 13.0 + 6.0 * dmath::sin(7.0 * u + f64::from(i));
                            rose_leaf(&mut l, (x, c.1 - 14.0 + 52.0 * u), 1.0 - 0.5 * u);
                        }
                    }
                }
                for (t0, at, r) in [
                    (g.splat, s.foe, 58.0),
                    (g.bonk.map(|b| b.0), g.bonk.map_or(s.foe, |b| b.1), 48.0),
                ] {
                    let age = t0.map_or(-1.0, |t0| s.t - t0);
                    if (0.0..0.24).contains(&age) {
                        let c = s.px(at, 0.3);
                        toe::burst(arr, c, 0.7 * r, age / 0.1, 62, [255.0, 244.0, 196.0]);
                        pen::star(arr, c, 0.5 * r, r, 12, age / 0.24, 61, [255.0, 246.0, 218.0]);
                    }
                }
            }
        }
        l.on(arr, 1.0);
    }

    /// The flowers in its arms lie over its ball's ring.
    fn covers(&self, s: &Scene<'_>) -> Vec<Lay> {
        let held = (self.now(s).filter(|g| s.t < g.end - UP)).and_then(|g| self.bouquet(s, g));
        held.map_or_else(Vec::new, |(c, turn, k)| {
            let mut l = Lay::new();
            bouquet(&mut l, c, turn, k);
            vec![l]
        })
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bcc_catch" if e.i(3) == 1 => Some(0.5),
            "bcc_splat" => Some(2.2),
            "bcc_bonk" => Some(1.9),
            "bcc_sink" if e.i(3) < 3 => Some(0.4),
            _ => None,
        }
    }

    fn crowd_up(&self, t: f64) -> f64 {
        (self.0.iter())
            .filter_map(|g| g.catch.filter(|c| c.1))
            .map(|c| ss(c.0, c.0 + 0.12, t) * (1.0 - ss(c.0 + 0.5, c.0 + 1.0, t)))
            .fold(0.0, f64::max)
    }
}

/// One petal.
fn rose_leaf(l: &mut Lay, c: P2, k: f64) {
    let col: Rgb = [226, 40, 72];
    l.cut(&Board::new(c, k, 0.0, false), Tone::flat(col), |c| {
        c.oval((0.0, 0.0), 3.0, 2.0);
    });
}
