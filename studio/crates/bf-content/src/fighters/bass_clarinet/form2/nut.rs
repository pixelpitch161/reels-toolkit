//! TOUGH NUT, its level 3 special: a wooden nutcracker soldier as big as a house comes up behind the top corner post. The
//! ballerina kicks the enemy between his teeth, a walnut's shell claps shut round it, and then it hops up and down on the
//! end of his lever until the nut is open. If the enemy cannot be held, he bites the corner post.
//!
//! The soldier himself is drawn in `soldier.rs`; here is what he does, and when.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::img::Img;
use bf_picture::look::Phase;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{AP, POST, R_BALL as R, ROPE_Y};

use super::act::{Act, Ball, LEVEL, Scene, mode};
use super::body::{Body, UP_PLIE, hoop, wide};
use super::lay::{Board, Lay, P2, Tone};
use super::pen::{self, W2, arc, deep, lerp, lerp_p, pop, spring, ss};
use super::soldier::{Soldier, WIDE, bang, glove, half_shell, shell, splinters, tooth};
use super::toe;

/// One of them.
#[derive(Clone, Debug, Default)]
struct Go {
    t0: f64,
    bites: i64,
    /// Which time this is in the fight (from 1).
    nth: i64,
    kick: Option<Kick>,
    /// When it is between his teeth.
    teeth: Option<f64>,
    /// Every bite, and whether it is the last.
    cracks: Vec<(f64, bool)>,
    /// When it flies up out of the picture, and when it is back.
    out: Option<(f64, f64)>,
    /// When he spits it out, where it lands, and when.
    spit: Option<(f64, W2, f64)>,
    miss: Option<f64>,
    end: f64,
}

#[derive(Clone, Copy, Debug)]
struct Kick {
    t: f64,
    /// Where the enemy is, and the ballerina.
    foe: W2,
    me: W2,
    there: f64,
}

/// All of them in this fight.
#[derive(Default)]
pub(super) struct Nut {
    all: Vec<Go>,
    /// Its side of the picture's top is taken by the move's name: his lever is on the other (1 the right one).
    side: f64,
}

/// The middle of his face when he leans over the ring, and how big he is then.
const FACE: P2 = (180.0, 140.0);
const BIG: f64 = 1.1;
/// How far down he is when nothing of him is seen, and when only his eyes look over the edge of the ring.
const GONE: f64 = 236.0;
const PEEK: f64 = 44.0;
/// How deep what is between his teeth lies: behind everybody in the ring, before the corner post.
const DEPTH: f64 = 28.6;
/// The end of his lever with his jaw open, and shut (his own pixels, on the right side).
const TIP: [P2; 2] = [(106.0, -14.0), (110.0, 40.0)];
/// His jaw shut on the nut, and holding it.
const SHUT: f64 = 24.0;
const HOLDS: f64 = 50.0;
/// How much bigger than back there a ball is between his teeth: he brings it nearer.
const FULL: f64 = 1.14;
/// How far up he has to be to have the top of the corner post in his mouth.
const OVER_POST: f64 = -23.0;
/// How long he takes to go, once the move is over.
const LEAVES: f64 = 0.75;
/// How long the shell's halves lie on the floor.
const LIES: f64 = 2.6;

impl Go {
    /// The `b`th beat of it.
    fn at(&self, s: &Scene<'_>, b: f64) -> f64 {
        self.t0 + b * s.beat
    }

    fn kicks(&self, s: &Scene<'_>) -> f64 {
        self.kick.map_or(self.at(s, 3.0), |k| k.t)
    }

    fn holds(&self, s: &Scene<'_>) -> f64 {
        self.teeth.or(self.kick.map(|k| k.there)).unwrap_or(self.at(s, 4.0))
    }

    /// The bites that belong to it: those it has, or those it will have.
    fn bites(&self, s: &Scene<'_>) -> Vec<(f64, bool)> {
        let beats: &[f64] = if self.bites == 2 { &[5.0, 6.0] } else { &[5.0, 6.0, 8.0] };
        (0..beats.len())
            .map(|i| {
                self.cracks
                    .get(i)
                    .copied()
                    .unwrap_or((self.at(s, beats[i]), i + 1 == beats.len()))
            })
            .collect()
    }

    /// The last bite.
    fn done(&self, s: &Scene<'_>) -> f64 {
        self.bites(s).last().map_or(self.at(s, 8.0), |c| c.0)
    }

    fn spits(&self, s: &Scene<'_>) -> f64 {
        self.spit.map_or(self.done(s) + 0.5 * s.beat, |x| x.0)
    }

    /// When he starts to go: it is over, or the fight is.
    fn goes(&self, s: &Scene<'_>) -> f64 {
        self.end.min(s.p.t_ko)
    }

    /// When his tooth falls out, and when it is on the floor.
    fn tooth(&self, s: &Scene<'_>) -> Option<(f64, f64)> {
        if let Some(t) = self.miss {
            let t = self.bitten(s, t);
            return Some((t + 0.42, t + 0.8));
        }
        let (a, b) = self.out?;
        let tink = a + 0.5 * (b - a);
        Some((tink - 0.36, tink))
    }

    /// When he bites the post, if he sees at `miss` that there is nothing else to bite.
    fn bitten(&self, s: &Scene<'_>, miss: f64) -> f64 {
        miss + s.beat
    }
}

/// The soldier at one moment: his board, how he looks, whether he leans over the ring, how far his lever is down.
struct Shown {
    b: Board,
    s: Soldier,
    over: bool,
    down: f64,
}

impl Nut {
    /// The one that is on now, or he is just leaving.
    fn now(&self, s: &Scene<'_>) -> Option<&Go> {
        if s.phase == Phase::Rev {
            return None;
        }
        (self.all.iter().rev())
            .find(|g| g.t0 <= s.t)
            .filter(|g| s.t < g.goes(s) + LEAVES)
    }

    /// The same while the ballerina and the enemy are in it.
    fn on(&self, s: &Scene<'_>) -> Option<&Go> {
        self.now(s)
            .filter(|g| s.phase == Phase::Fight && s.t < g.end && s.pose.mode == mode::NUT)
    }

    /// How far his jaw is down at `t`, and how far his lever.
    fn jaw(g: &Go, s: &Scene<'_>, t: f64) -> (f64, f64) {
        let drop = g.at(s, 2.0);
        let mut jaw = if t < drop {
            // (he holds his breath before it)
            -2.0 * ss(drop - 0.2, drop, t)
        } else {
            let u = ((t - drop) / 0.12).min(1.0);
            WIDE * u * u + 9.0 * spring(t - drop - 0.12, 4.5, 7.0)
        };
        let mut down = 0.0;
        if let Some(miss) = g.miss.filter(|&m| t >= m) {
            let bite = g.bitten(s, miss);
            let on = ss(bite - 0.07, bite, t);
            jaw = lerp(jaw, 12.0, on);
            if t > bite {
                // his teeth ring with it
                jaw += 7.0 * (0.5 - 0.5 * dmath::cos(TAU * 9.0 * (t - bite))) * dmath::exp(-3.0 * (t - bite));
            }
            return (jaw.max(-2.0), on);
        }
        let holds = g.holds(s);
        if t >= holds {
            jaw = HOLDS - 12.0 * spring(t - holds, 5.0, 9.0);
        }
        for (i, &(at, last)) in g.bites(s).iter().enumerate() {
            let on = ss(at - 0.07, at, t);
            if on <= 0.0 {
                break;
            }
            if t <= at {
                (jaw, down) = (lerp(jaw, SHUT, on), on);
                break;
            }
            let age = t - at;
            // shut with all he has, and open again; after the last one only to spit it out
            let again = if last { g.spits(s) - at } else { 0.26 };
            let open = pop((age - again) / 0.16);
            let wide = if g.out.is_some_and(|o| i == 1 && o.0 <= t) || last {
                WIDE
            } else {
                HOLDS
            };
            jaw = lerp(SHUT + 3.0 * spring(age, 11.0, 9.0), wide, open);
            down = if last { 1.0 } else { 1.0 - pop((age - 0.1) / 0.3) };
        }
        (jaw, down)
    }

    /// How he looks now.
    fn shown(&self, g: &Go, s: &Scene<'_>) -> Shown {
        let t = s.t;
        let b = (t - g.t0) / s.beat;
        let mut low = Nut::risen(g, s, t.min(g.goes(s)));
        let over = b >= 1.5 && t < g.goes(s) + 0.2;
        let mut big = BIG * lerp(0.88, 1.0, pop((b - 1.5) / 0.5));
        let (jaw, down) = Nut::jaw(g, s, t);
        let mut x = Soldier {
            jaw,
            sore: g.nth > 1,
            brow: 0.6,
            ..Soldier::default()
        };
        let mut c = FACE;
        // his eyes: over the edge first to one side, then to the other; then wherever the enemy is
        let see = |p: P2| {
            let d = (p.0 - c.0, p.1 - (c.1 - 26.0));
            let l = dmath::hypot(d.0, d.1).max(40.0);
            (1.1 * d.0 / l, 1.1 * d.1 / l)
        };
        x.look = if b < 1.12 {
            (-0.9, 0.1)
        } else if b < 1.5 {
            (0.9, 0.1)
        } else {
            see(s.foe_px())
        };
        if b > 1.2 && b < 1.3 {
            x.shut = 0.45;
        }
        if b > 2.0 {
            x.brow = 1.0;
        }
        // a breath now and then
        c.1 += 1.2 * dmath::sin(TAU * 0.6 * t);
        if let Some(miss) = g.miss.filter(|&m| t >= m) {
            // where is it? then what he can get: the post
            let bite = g.bitten(s, miss);
            let back = ss(miss + 0.1, bite - 0.12, t);
            let on = ss(bite - 0.09, bite, t);
            c.1 += lerp(-36.0 * back, OVER_POST, on) + 3.0 * spring(t - bite, 9.0, 6.0);
            c.0 += 2.0 * spring(t - bite, 13.0, 5.0);
            x.look = (0.5 * dmath::sin(TAU * 1.3 * (t - miss)), 0.7);
            if t >= bite {
                (x.shut, x.brow, x.tash) = if t < bite + 0.5 * s.beat {
                    (1.0, -1.0, 1.0)
                } else {
                    (0.0, 1.0, 0.0)
                };
                x.look = (0.0, 1.0);
                x.hat = Nut::hat(t - bite, 22.0, 0.2);
            }
        }
        if g.miss.is_none() {
            c.1 -= 6.0 * spring(t - g.holds(s), 3.6, 6.0);
            for (i, &(at, last)) in g.bites(s).iter().enumerate() {
                let age = t - at;
                if age < 0.0 {
                    break;
                }
                let hold = if last { g.spits(s) - at } else { 0.28 };
                let k = if last { 1.5 } else { 1.0 };
                if age < hold {
                    (x.shut, x.brow, x.tash) = (1.0, -1.0, 1.0);
                    x.cheek = 0.8 + 0.3 * spring(age, 6.0, 8.0);
                }
                c.1 += 7.0 * k * spring(age, 5.0, 8.0);
                c.0 += 2.4 * k * spring(age, 12.0, 9.0) * if i % 2 == 0 { 1.0 } else { -1.0 };
                x.hat = Nut::hat(age, 20.0 * k, 0.12 * if i % 2 == 0 { 1.0 } else { -1.0 });
            }
            if let Some((up, back)) = g.out {
                let v = (t - up) / (back - up).max(0.1);
                if (0.14..1.0).contains(&v) {
                    // he looks after it; nothing; the tooth; nothing; there it comes
                    (x.shut, x.brow) = (0.0, 1.0);
                    x.look = if v < 0.26 {
                        (0.0, -1.0)
                    } else if v < 0.36 {
                        (-0.9, -0.6)
                    } else if v < 0.44 {
                        (0.9, -0.6)
                    } else if v < 0.66 {
                        (-0.5, 1.0)
                    } else {
                        (0.0, -1.0)
                    };
                    if (0.68..0.72).contains(&v) || (0.35..0.37).contains(&v) {
                        x.shut = 0.45;
                    }
                }
            }
            let spits = g.spits(s);
            if t >= spits - 0.16 {
                // back, and out with it
                let back = ss(spits - 0.16, spits - 0.03, t);
                let out = ss(spits - 0.03, spits + 0.05, t);
                c.1 += lerp(-15.0 * back, 13.0 * dmath::exp(-5.0 * (t - spits).max(0.0)), out);
                if t >= spits {
                    x.cheek = 0.0;
                    (x.shut, x.brow, x.tash) = (0.0, 0.8, 0.6 * (1.0 - ss(0.1, 0.4, t - spits)));
                }
                // his mouth goes shut again; or it does not go anywhere any more
                let shut = ss(spits + 0.3, spits + 0.42, t);
                x.jaw = lerp(x.jaw, 0.0, shut);
                if x.sore && t >= spits + 0.26 {
                    let u = (t - spits - 0.26) / 0.42;
                    let v = u.min(1.0);
                    let hop = 16.0 * dmath::sin(PI * ((u - 1.0) / 0.55).clamp(0.0, 1.0));
                    x.lost = Some(((34.0 * v, WIDE + (118.0 - WIDE) * v * v - hop), 0.5 * v));
                    x.look = (0.3, if u > 0.75 { 1.0 } else { 0.2 });
                    x.brow = 1.0;
                }
            }
        }
        x.gap = g.tooth(s).is_some_and(|k| t >= k.0);
        if t >= g.goes(s) {
            // he leans back, and is gone behind the ring
            let u = (t - g.goes(s)) / LEAVES;
            big *= 1.0 - 0.1 * ss(0.0, 0.2, u);
            let v = ((u - 0.16) / 0.84).clamp(0.0, 1.0);
            low = lerp(low, GONE, v * v) - 10.0 * dmath::sin(PI * (u / 0.3).clamp(0.0, 1.0));
        }
        Shown {
            b: Board::new((c.0, c.1 + low), big, 0.0, false),
            s: x,
            over,
            down,
        }
    }

    /// How his hat hops when he bites: up, down on his head, and it rocks.
    fn hat(age: f64, up: f64, turn: f64) -> (f64, f64) {
        let u = (age / 0.3).clamp(0.0, 1.0);
        (
            up * dmath::sin(PI * u) + 4.0 * spring(age - 0.3, 5.0, 12.0).min(0.0).abs(),
            turn * spring(age, 2.4, 5.0),
        )
    }

    /// How far down he still is at `t`.
    fn risen(g: &Go, s: &Scene<'_>, t: f64) -> f64 {
        let b = (t - g.t0) / s.beat;
        // two hands, one heave: his eyes; down once more, and up with him
        let one = lerp(GONE, PEEK, pop((b - 0.55) / 0.4));
        let two = lerp(one, PEEK + 18.0, ss(1.32, 1.46, b));
        lerp(two, 0.0, pop((b - 1.46) / 0.5))
    }

    /// The end of his lever on the picture.
    fn tip(&self, x: &Shown) -> P2 {
        let p = lerp_p(TIP[0], TIP[1], x.down);
        x.b.at((p.0 * self.side, p.1))
    }

    /// What is between his teeth: where its middle is, how much room it has (1: all it wants).
    fn mouth(x: &Shown) -> (P2, f64) {
        (
            x.b.at((0.0, 18.0 + 0.5 * x.s.jaw)),
            ((x.s.jaw - SHUT) / (HOLDS - SHUT)).clamp(0.0, 1.0),
        )
    }

    /// Where it is in the picture at `t` (its foot), while it hops on his lever; `None`: where the fight has it. The second: how
    /// far it is on the lever.
    fn perch(&self, g: &Go, s: &Scene<'_>, x: &Shown) -> Option<(P2, f64)> {
        if g.miss.is_some() {
            return None;
        }
        let bites = g.bites(s);
        let first = bites.first()?.0;
        let t = s.t;
        let up = first - 0.86 * s.beat;
        if t < up {
            return None;
        }
        let tip = self.tip(x);
        let foot = s.px(s.me, 0.0);
        if t < first {
            // up there in one leap, over its own height
            let u = (t - up) / (first - up).max(0.05);
            let from = s.px(s.was(s.k, up), 0.0);
            return Some((arc(from, tip, 62.0, u), 0.5));
        }
        let spits = g.spits(s);
        let leaves = (spits + 0.2 * s.beat).max(g.done(s) + 0.3);
        if t < leaves {
            let next = bites.iter().find(|c| c.0 > t);
            let was = bites.iter().rev().find(|c| c.0 <= t).map_or(first, |c| c.0);
            let hop = next.map_or(0.0, |n| {
                // off it goes when the lever comes up; the long one takes it out of the picture
                let from = was + 0.13;
                let long = n.0 - from;
                let u = ((t - from) / long.max(0.05)).clamp(0.0, 1.0);
                let high = if long > 1.4 * s.beat { 330.0 } else { 56.0 };
                4.0 * high * u * (1.0 - u)
            });
            return Some(((tip.0, tip.1 - hop), 1.0));
        }
        // down again, to where the fight has it
        let long = (g.end - leaves).clamp(0.2, 0.55);
        let u = (t - leaves) / long;
        (u < 1.0).then(|| (arc(tip, foot, 46.0, u), 1.0 - u))
    }

    fn dancer(&self, g: &Go, s: &Scene<'_>, x: &Shown) -> Body {
        let n = s.pose.layers.max(1) as f64;
        let t = s.t;
        let trot = toe::trot(s, n, t, 1.0);
        let kick = g.kicks(s);
        let bites = g.bites(s);
        let first = bites.first().map_or(g.at(s, 5.0), |c| c.0);
        if g.miss.is_some_and(|m| t >= m) {
            // it has kicked at nothing; it looks round for him, and shrugs
            let u = t - kick;
            let mut b = Body::mix(&Body::stand(n), &trot, pop((u - 0.5) / 0.3));
            b.arms = if u < 1.4 { wide(-12.0 * pop(u / 0.3)) } else { b.arms };
            return b;
        }
        if t < kick - 0.62 * s.beat {
            return trot;
        }
        if t < kick {
            let wind = ss(kick - 0.62 * s.beat, kick - 0.3 * s.beat, t);
            let mut b = Body::mix(&trot, &Body::plie(n), wind);
            if t > kick - 0.1 {
                b = Body::mix(&b, &Body::stand(n), ss(kick - 0.1, kick, t));
                self.boot(g, s, &mut b, ss(kick - 0.08, kick, t));
            }
            return b;
        }
        let up = first - 0.86 * s.beat;
        if t < up {
            // the leg stays where it has sent it
            let mut b = Body::stand(n);
            let off = ss(up - 0.16, up, t);
            b.arms = wide(-14.0);
            self.boot(g, s, &mut b, 1.0 - off);
            let mut b = Body::mix(&b, &Body::plie(n), off);
            b.up -= 5.0 * off;
            return b;
        }
        if t < first {
            let u = (t - up) / (first - up).max(0.05);
            let mut b = Body::mix(&Body::plie(n), &Body::stand(n), pop(u / 0.3));
            b.arms = hoop();
            b.lean = 0.16 * self.side * dmath::sin(PI * u);
            b.tutu.droop = lerp(9.0, -12.0, u);
            return b;
        }
        let was = bites.iter().rev().find(|c| c.0 <= t).copied().unwrap_or((first, false));
        let next = bites.iter().find(|c| c.0 > t);
        let age = t - was.0;
        // stamped down on it: a deep knee bend; then up like a shot, straight as a candle
        let mut low = Body::plie(n);
        low.up = UP_PLIE - 12.0;
        low.sx = 1.14;
        low.sy = 0.86;
        let mut b = Body::mix(&low, &Body::stand(n), pop((age - 0.06) / 0.24));
        b.tutu.droop += 15.0 * spring(age, 3.2, 6.0);
        if let Some(n) = next {
            let u = ((t - was.0) / (n.0 - was.0)).clamp(0.0, 1.0);
            b.tutu.droop += lerp(8.0, -13.0, ss(0.35, 0.8, u));
            b.arms = if u < 0.5 { hoop() } else { wide(-24.0 * u) };
        } else if let Some((_, on)) = self.perch(g, s, x) {
            b.arms = if on < 0.97 { wide(-16.0) } else { hoop() };
        } else {
            return Body::mix(&Body::plie(n), &trot, pop((t - g.end + 0.2) / 0.2));
        }
        b
    }

    /// Its free leg at the enemy.
    fn boot(&self, g: &Go, s: &Scene<'_>, b: &mut Body, out: f64) {
        if let Some(k) = g.kick {
            s.reach(b, k.foe, 0.75, out);
        }
    }

    /// The enemy from the kick to the floor.
    fn cracked(&self, g: &Go, s: &Scene<'_>, x: &Shown) -> Option<Ball> {
        let k = g.kick?;
        let t = s.t;
        if g.miss.is_some() || t < k.t {
            return None;
        }
        let (mouth, room) = Nut::mouth(x);
        let from = s.px(k.foe, R);
        let holds = g.holds(s);
        let z0 = deep(&s.cam, k.foe, R) - 0.6;
        if t < holds {
            // head over heels into his mouth
            let u = ((t - k.t) / (holds - k.t).max(0.05)).clamp(0.0, 1.0);
            let v = 1.0 - (1.0 - u) * (1.0 - 0.6 * u);
            let c = arc(from, mouth, 44.0, v);
            let long = 0.18 * (1.0 - u);
            // (it is before everybody until it is in there)
            let z = if u < 0.86 { z0.min(DEPTH - 1.0) } else { DEPTH };
            let mut b = s.foe_at(c, z, lerp(1.0, FULL, u) - long, lerp(1.0, FULL, u) + long);
            b.turn = TAU * v * if mouth.0 >= from.0 { 1.0 } else { -1.0 };
            return Some(b);
        }
        if let Some((up, back)) = g.out
            && t >= up + 0.1
            && t < back
        {
            // out at the top, and in again from there
            let rise = (t - up - 0.1) / 0.32;
            let fall = (t - back + 0.3) / 0.3;
            let top = -70.0;
            if rise < 1.0 {
                let c = (mouth.0, lerp(mouth.1, top, rise * (2.0 - rise)));
                let mut b = s.foe_at(c, lerp(DEPTH - 1.0, 24.0, rise), 0.95, 1.22);
                b.turn = 9.0 * rise;
                return Some(b);
            }
            let mut b = Ball::up(0.0);
            if fall < 0.0 {
                b.hidden = true;
                return Some(b);
            }
            let c = (mouth.0, lerp(top, mouth.1, fall * fall));
            let z = if fall < 0.86 {
                lerp(24.0, DEPTH - 1.0, fall)
            } else {
                DEPTH
            };
            b = s.foe_at(c, z, 0.95, 1.22);
            b.turn = -9.0 * (1.0 - fall);
            return Some(b);
        }
        let spits = g.spits(s);
        if t < spits {
            // what has no room up and down goes out at the sides
            let j = 0.05 * spring(t - holds, 5.0, 8.0);
            return Some(s.foe_at(mouth, DEPTH, lerp(2.5, FULL, room) + j, lerp(0.5, FULL, room) - j));
        }
        let (_, land, there) = g.spit?;
        let u = ((t - spits) / (there - spits).max(0.05)).clamp(0.0, 1.0);
        if u < 1.0 {
            let to = s.px(land, R);
            let c = arc(mouth, to, 26.0, u);
            let long = 0.2 * (1.0 - u);
            let z = lerp(DEPTH - 1.0, deep(&s.cam, land, R) - 0.6, u);
            let mut b = s.foe_at(c, z, lerp(FULL, 1.0, u) - long, lerp(FULL, 1.0, u) + long);
            b.turn = TAU * u * if to.0 >= mouth.0 { 1.0 } else { -1.0 };
            return Some(b);
        }
        let age = t - there;
        (age < 0.7).then(|| {
            let j = spring(age, 3.4, 6.0);
            let mut b = Ball::up((0.9 * dmath::sin(PI * (age / 0.34)).max(0.0)) * f64::from(u8::from(age < 0.34)));
            b.near = 0.0;
            b.squash(1.0 + 0.4 * j, 1.0 - 0.4 * j)
        })
    }

    /// The two halves of the shell while they are round the enemy: how far each is off, how many cracks are in it.
    fn shells(g: &Go, s: &Scene<'_>) -> Option<(f64, i32)> {
        let t = s.t;
        let k = g.kick?;
        let holds = g.holds(s);
        let clap = lerp(k.t, holds, 0.72);
        if g.miss.is_some() || t < lerp(k.t, holds, 0.3) || t >= g.done(s) {
            return None;
        }
        // from both sides, and clap
        let u = (t - lerp(k.t, holds, 0.3)) / (clap - lerp(k.t, holds, 0.3)).max(0.02);
        let far = 96.0 * (1.0 - u.min(1.0) * u.min(1.0));
        let cracks = g.bites(s).iter().filter(|c| c.0 <= t).count() as i32;
        let j = 3.0 * spring(t - clap, 7.0, 10.0);
        Some((6.0 + far + 5.0 * f64::from(cracks) + j.max(-4.0), cracks))
    }

    /// How deep the enemy's ball is painted.
    fn foe_deep(s: &Scene<'_>) -> f64 {
        let b = &s.foe_ball;
        let q = [s.foe[0] + b.off[0], s.foe[1] + b.off[1]];
        deep(&s.cam, q, R + b.lift) - b.near
    }

    /// His hands on the two ropes: where each has hold of its rope.
    fn hands() -> [W2; 2] {
        [[-POST, 0.55], [0.55, -POST]]
    }

    /// His hands, how far each is on its rope now.
    fn grip(g: &Go, s: &Scene<'_>, i: usize) -> f64 {
        let t = s.t;
        let on = pop((t - g.at(s, 0.1 + 0.3 * i as f64)) / 0.16);
        on * (1.0 - ss(0.5 + 0.12 * i as f64, 0.72 + 0.12 * i as f64, (t - g.goes(s)) / LEAVES))
    }

    /// The row of the picture where the ring's platform begins in column `x`: what is behind it is not seen under that.
    fn edge(s: &Scene<'_>) -> impl Fn(f64) -> f64 + use<> {
        let (a, l, r) = (s.px([-AP, -AP], 0.0), s.px([-AP, AP], 0.0), s.px([AP, -AP], 0.0));
        move |x| {
            let (p, q) = if x < a.0 { (l, a) } else { (a, r) };
            lerp(p.1, q.1, ((x - p.0) / (q.0 - p.0).max(1.0)).clamp(0.0, 1.0))
        }
    }

    /// How a bite's star stands now: its age from 0 to 1, how big, which.
    fn star(g: &Go, s: &Scene<'_>) -> Option<(f64, f64, u64)> {
        let mut all: Vec<(f64, f64)> = (g.bites(s).iter())
            .filter(|_| g.miss.is_none() && g.kick.is_some())
            .map(|c| (c.0, if c.1 { 178.0 } else { 146.0 }))
            .collect();
        if let Some(m) = g.miss {
            all.push((g.bitten(s, m), 128.0));
        }
        (all.iter().enumerate().rev())
            .find(|(_, c)| c.0 <= s.t)
            .and_then(|(i, c)| {
                let long = if c.1 > 170.0 { 0.32 } else { 0.24 };
                let u = (s.t - c.0) / long;
                (u < 1.0).then_some((u, c.1, 7 + 13 * i as u64))
            })
    }

    /// Over everything: splinters, the shell's halves on their way, the tooth, the one word.
    fn top_things(&self, g: &Go, s: &Scene<'_>, x: &Shown, arr: &mut Img<f32>) {
        let mut l = Lay::new();
        let (mouth, _) = Nut::mouth(x);
        if let Some((u, r, seed)) = Nut::star(g, s)
            && x.over
        {
            splinters(&mut l, mouth, (62.0, 22.0), 0.36 * r, u, seed);
        }
        l.on(arr, 1.0);
        let done = g.done(s);
        let age = s.t - done;
        if g.miss.is_none() && g.kick.is_some() && age >= 0.0 && s.t < g.goes(s) + LEAVES {
            let gone = (g.spits(s) - done).max(0.3);
            let k = pop(0.4 + age / 0.12) * (1.0 - ss(gone, gone + 0.1, age));
            pen::word(
                arr,
                "CRACK!",
                (180.0 + 2.0 * spring(age, 11.0, 6.0), 306.0),
                5,
                k,
                [[255.0, 246.0, 190.0], [255.0, 184.0, 48.0]],
                1.0,
            );
        }
    }

    /// Draws one of the soldier's layers.
    fn paint_layer(&self, g: &Go, s: &Scene<'_>, x: &Shown, layer: u32, l: &mut Lay) {
        let edge = Nut::edge(s);
        let behind = |x: i32, y: i32| f64::from(y) + 0.5 < edge(f64::from(x) + 0.5);
        match layer {
            2 => {
                x.s.body(l, &x.b);
                l.keep(behind);
            }
            3 => {
                if let Some((u, r, seed)) = Nut::star(g, s) {
                    bang(l, x.b.at((0.0, -8.0)), r, u, seed);
                }
                if x.over {
                    let k = pop((s.t - g.at(s, 1.7)) / 0.2);
                    if k > 0.1 {
                        let p = lerp_p(TIP[0], TIP[1], x.down);
                        Soldier::lever(l, &x.b, (lerp(44.0, p.0, k) * self.side, p.1));
                    }
                }
                x.s.back(l, &x.b);
                if !x.over {
                    l.keep(behind);
                }
            }
            4 => {
                if let Some((open, cracks)) = Nut::shells(g, s) {
                    let (c, r) = (s.foe_px(), s.foe_r());
                    let (sx, sy) = (s.foe_ball.sx, s.foe_ball.sy);
                    let b = Board::new((c.0, c.1 + r * (1.0 - sy)), r * FULL / 20.5, 0.0, false);
                    let wide = 13.0 * (sx - 1.3).max(0.0);
                    for x in [-1.0, 1.0] {
                        shell(l, &b, x, open + wide, sy.min(1.0), cracks);
                    }
                }
            }
            5 => {
                x.s.front(l, &x.b);
                if g.miss.is_some_and(|m| s.t >= g.bitten(s, m) - 0.04) && s.t < g.goes(s) {
                    // the corner post, its top between his teeth
                    let (top, foot) = (x.b.at((0.0, 20.0)), s.px([-POST, -POST], 0.0));
                    l.cut(
                        &Board::new((foot.0, 0.0), 1.0, 0.0, false),
                        Tone::new([236, 234, 232], [164, 164, 186]).deep(4),
                        |c| {
                            c.poly(&[(-6.0, top.1), (6.0, top.1), (6.0, foot.1 + 2.0), (-6.0, foot.1 + 2.0)]);
                        },
                    );
                    for i in 0..2 {
                        let y = lerp(top.1, foot.1, 0.35 + 0.35 * f64::from(i));
                        l.cut(
                            &Board::new((foot.0, y), 1.0, 0.0, false),
                            Tone::flat([120, 120, 146]).bare(),
                            |c| {
                                c.rod((-5.0, 0.0), (5.0, 0.0), 1.6, 1.6);
                            },
                        );
                    }
                }
                if !x.over {
                    l.keep(behind);
                }
            }
            _ => {
                for (i, q) in Nut::hands().into_iter().enumerate() {
                    let k = Nut::grip(g, s, i);
                    if k < 0.1 {
                        continue;
                    }
                    let side = if i == 0 { -1.0 } else { 1.0 };
                    let c = s.px(q, ROPE_Y[2]);
                    let c = (c.0, c.1 - 26.0 * (1.0 - k));
                    // up to his shoulder, as far as that is seen
                    let to = x.b.at((92.0 * side, 26.0));
                    let far = (to.0 - c.0, (to.1 - c.1).min(-8.0));
                    let mut hand = Lay::new();
                    glove(&mut hand, &Board::new(c, k.min(1.12), 0.0, false), side, far);
                    // (what of his sleeve is under the edge of the ring he has behind it)
                    hand.keep(|x, y| behind(x, y) || (f64::from(x) - c.0).abs() < 24.0 && f64::from(y) > c.1 - 17.0);
                    l.lay(&hand);
                }
            }
        }
    }

    /// What lies about after it: the shell's halves, the tooth.
    fn litter(&self, s: &Scene<'_>, arr: &mut Img<f32>, up: bool) {
        for g in &self.all {
            let mut l = Lay::new();
            let done = g.done(s);
            let age = s.t - done;
            if g.miss.is_none() && g.cracks.iter().any(|c| c.1) && (0.0..LIES).contains(&age) {
                let k = 1.0 - ss(LIES - 0.25, LIES, age);
                for x in [-1.0, 1.0] {
                    let u = age / 0.62;
                    if (u < 1.0) != up {
                        continue;
                    }
                    let from = (FACE.0 + 46.0 * x, FACE.1 + 38.0);
                    let to = (FACE.0 + 96.0 * x, 318.0 + 7.0 * x);
                    let v = u.min(1.0);
                    let hop = 9.0 * dmath::sin(PI * ((age - 0.62) / 0.26).clamp(0.0, 1.0));
                    let c = arc(from, to, 34.0, v);
                    if u >= 1.0 {
                        pen::shadow(arr, (to.0, to.1 + 7.0), 27.0 * k, 9.0 * k, 0.4);
                    }
                    // (they end up as two little bowls, rocking)
                    let turn = x * (5.0 * (1.0 - v) + 0.24 * spring(age - 0.62, 2.0, 2.4));
                    half_shell(&mut l, (c.0, c.1 - hop), turn, 1.0 + 2.0 * (1.0 - v), 0.95 * k);
                }
            }
            if let Some((loose, down)) = g.tooth(s)
                && s.t >= loose
                && s.t < down + LIES
                && s.t < s.p.t_ko + 0.3
            {
                let u = (s.t - loose) / (down - loose);
                if (u < 1.0) == up {
                    let from = (FACE.0 - 19.0, FACE.1 + 16.0);
                    let to = (FACE.0 - 34.0, 306.0);
                    let v = u.min(1.0);
                    let hop = 13.0 * dmath::sin(PI * ((s.t - down) / 0.2).clamp(0.0, 1.0))
                        + 5.0 * dmath::sin(PI * ((s.t - down - 0.2) / 0.14).clamp(0.0, 1.0));
                    let c = (lerp(from.0, to.0, v), lerp(from.1, to.1, v * v) - hop);
                    let k = 1.15 * (1.0 - ss(down + LIES - 0.2, down + LIES, s.t));
                    tooth(&mut l, c, 0.9 + 6.0 * (1.0 - v) + 0.05 * hop, k);
                    // tink
                    let v = (s.t - down) / 0.24;
                    if (0.0..1.0).contains(&v) {
                        for i in 0..4 {
                            let a = PI * (0.25 + 0.5 * f64::from(i));
                            let (p, q) = (pen::polar(c, a, 9.0 + 10.0 * v), pen::polar(c, a, 15.0 + 15.0 * v));
                            l.cut(
                                &Board::new((0.0, 0.0), 1.0, 0.0, false),
                                Tone::flat([255, 250, 214]),
                                |c| {
                                    c.rod(p, q, 3.0 * (1.0 - v), 1.0);
                                },
                            );
                        }
                    }
                }
            }
            l.on(arr, 1.0);
        }
    }
}

impl Act for Nut {
    fn read(&mut self, e: &Event) {
        if e.kind == "bcn_start" {
            self.all.push(Go {
                t0: if e.f(3) > 0.0 { e.f(3) } else { e.t },
                bites: e.i(4),
                nth: e.i(7),
                end: f64::MAX,
                ..Go::default()
            });
            return;
        }
        let Some(g) = self.all.last_mut() else { return };
        match e.kind.as_str() {
            "bcn_kick" => {
                g.kick = Some(Kick {
                    t: e.t,
                    foe: [e.f(3), e.f(4)],
                    me: [e.f(7), e.f(8)],
                    there: e.f(9).max(e.t + 0.1),
                });
            }
            "bcn_teeth" => g.teeth = Some(e.t),
            "bcn_crack" => g.cracks.push((e.t, e.i(4) == 1)),
            "bcn_out" => g.out = Some((e.t, e.f(3).max(e.t + 0.4))),
            "bcn_spit" => g.spit = Some((e.t, [e.f(3), e.f(4)], e.f(5).max(e.t + 0.1))),
            "bcn_miss" => g.miss = Some(e.t),
            "bcn_end" => g.end = e.t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.side = if k == 0 { 1.0 } else { -1.0 };
        // (one that never ended is over with the fight, or when the next begins)
        let next: Vec<f64> = self.all.iter().skip(1).map(|g| g.t0).chain([f64::MAX]).collect();
        for (g, n) in self.all.iter_mut().zip(next) {
            g.end = g.end.min(n).min(g.t0 + 16.0 * p.show.grid.beat);
        }
    }

    fn stage(&self, s: &mut Scene<'_>) {
        let Some(g) = self.on(s) else { return };
        let x = self.shown(g, s);
        if let Some((c, on)) = self.perch(g, s, &x) {
            let z = deep(&s.cam, s.me, 0.0);
            s.toe_at(c, lerp(z.min(LEVEL + 0.6), LEVEL, on));
            s.aloft = true;
        }
    }

    fn body(&self, s: &Scene<'_>) -> Option<Option<Body>> {
        let g = self.on(s)?;
        Some(Some(self.dancer(g, s, &self.shown(g, s))))
    }

    fn ball(&self, s: &Scene<'_>, own: bool) -> Option<Ball> {
        let g = self.on(s)?;
        if own {
            return s.aloft.then(|| Ball {
                near: 0.8,
                ..Ball::up(s.pose.me_z)
            });
        }
        self.cracked(g, s, &self.shown(g, s))
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut out = Vec::new();
        if s.phase != Phase::Rev && self.all.iter().any(|g| g.t0 <= s.t) {
            out.push((f64::MAX, 0));
            out.push((f64::MIN, 1));
        }
        let Some(g) = self.now(s) else { return out };
        // (his shoulders are behind the ropes, his face is before them once he leans over)
        let far = deep(&s.cam, [-AP, -AP], 0.0) + 0.6;
        out.push((far, 2));
        if s.t < g.at(s, 1.5) || s.t >= g.goes(s) + 0.2 {
            out.extend([(far - 0.05, 3), (far - 0.1, 5)]);
        } else {
            out.extend([(DEPTH + 0.3, 3), (DEPTH - 0.4, 5)]);
        }
        if Nut::shells(g, s).is_some() && s.phase == Phase::Fight && !s.foe_ball.hidden {
            out.push((Nut::foe_deep(s) - 0.2, 4));
        }
        out.push((deep(&s.cam, [-POST, -POST], 1.4) - 0.3, 6));
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        if layer == 0 {
            return self.litter(s, arr, false);
        }
        if layer == 1 {
            self.litter(s, arr, true);
        }
        let Some(g) = self.now(s) else { return };
        let x = self.shown(g, s);
        if layer == 1 {
            return self.top_things(g, s, &x, arr);
        }
        let mut l = Lay::new();
        self.paint_layer(g, s, &x, layer, &mut l);
        l.on(arr, 1.0);
    }

    fn bright(&self, s: &Scene<'_>) -> Vec<Lay> {
        let Some(g) = self.now(s) else { return Vec::new() };
        let x = self.shown(g, s);
        let mut l = Lay::new();
        for layer in [2, 3, 4, 5] {
            if layer != 4 || Nut::shells(g, s).is_some() && s.phase == Phase::Fight && !s.foe_ball.hidden {
                self.paint_layer(g, s, &x, layer, &mut l);
            }
        }
        vec![l]
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bcn_kick" => Some(1.0),
            "bcn_teeth" => Some(0.6),
            "bcn_crack" => Some(if e.i(4) == 1 { 2.8 } else { 1.9 }),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bcn_start" => Some(0.6),
            "bcn_crack" => Some(1.0),
            _ => None,
        }
    }

    fn crowd_up(&self, t: f64) -> f64 {
        (self.all.iter())
            .flat_map(|g| &g.cracks)
            .map(|c| if c.1 { (c.0, 1.0) } else { (c.0, 0.5) })
            .map(|(at, k)| k * ss(at, at + 0.1, t) * (1.0 - ss(at + 0.5, at + 1.1, t)))
            .fold(0.0, f64::max)
    }

    /// The two ropes he holds on to.
    fn rope_give(&self, p: &PictureCtx, side: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        for g in &self.all {
            for (i, q) in Nut::hands().into_iter().enumerate() {
                let at = g.t0 + (0.1 + 0.3 * i as f64) * p.show.grid.beat;
                toe::bump(q, t - at, -0.22, side, y, u, disp);
            }
        }
    }
}
