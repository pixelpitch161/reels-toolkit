//! Grandma: how she comes and goes, what she holds, her bag, her slipper, and the mallet on her shoulder.

use bf_core::dmath::{self, TAU};
use bf_picture::camera::V3;
use bf_picture::scene::{A, ROPE_Y};

use super::super::act::Scene;
use super::super::can::Paper;
use super::super::can::step;
use super::super::gear::DOWN;
use super::super::kit::{P2, W2, arc, deep, dist, lerp, lerp_p, lerp2, pop, spring, ss};
use super::super::marks;
use super::super::sprites::{Lay, sprite};
use super::super::standard::right;
use super::{GrandmasTurn, HANGS, SHOULDER, STEP, Visit};

/// How she is seen at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct She {
    pub(super) name: &'static str,
    pub(super) at: W2,
    pub(super) left: bool,
    /// How far she gives under a weight.
    pub(super) sinks: f64,
    /// She comes in or goes out under the lowest rope: only what is below it is to be seen.
    pub(super) under: Option<W2>,
    /// Her bag stands on the floor beside her.
    pub(super) bag: bool,
}

/// What stands over the lowest of the ropes at her door is not drawn.
struct Under<'a> {
    on: &'a mut dyn Paper,
    rope: (P2, P2),
}

impl Paper for Under<'_> {
    fn put(&mut self, x: i64, y: i64, col: V3, a: f64) {
        let (p, q) = self.rope;
        let u = (x as f64 + 0.5 - p.0) / (q.0 - p.0);
        if y as f64 + 0.5 > lerp(p.1, q.1, u) + 1.0 {
            self.on.put(x, y, col, a);
        }
    }
}

impl GrandmasTurn {
    /// Where she is on a way of so many seconds: she shuffles, step by step. Also which foot is in front.
    fn shuffles(s: &Scene<'_>, (t0, from, to, t1): (f64, W2, W2, f64)) -> (W2, &'static str) {
        let n = (dist(s.px(from, 0.0), s.px(to, 0.0)) / STEP).round().max(2.0);
        let u = ((s.t - t0) / (t1 - t0).max(0.1)).clamp(0.0, 1.0) * n;
        let i = u.floor().min(n - 1.0);
        let at = (i + ss(0.0, 0.6, u - i)) / n;
        let name = if i as i64 % 2 == 0 {
            "grandma_walk0"
        } else {
            "grandma_walk1"
        };
        (lerp2(from, to, at), name)
    }

    pub(super) fn she(&self, s: &Scene<'_>, v: &Visit) -> Option<She> {
        let (t, beat) = (s.t, s.beat);
        let (t_in, door, place, there) = v.way_in()?;
        if t < t_in {
            return None;
        }
        // (she looks at the enemy, or at the Marimba, which is right behind her)
        let (to_foe, to_it) = (v.side() < 0.0, v.side() > 0.0);
        let she = She {
            name: "grandma_walk0",
            at: place,
            left: to_foe,
            sinks: 0.0,
            under: None,
            bag: false,
        };
        let goes = match v.goes {
            Some(g) if t >= g.0 => Some((g.0, g.3)),
            _ => (s.f.t >= s.p.t_hs).then_some((self.t_ko, self.t_ko + 2.4 * beat)),
        };
        if let Some((t0, t1)) = goes {
            // (when the fight is over she goes too: whoever comes to the end comes by themselves)
            if t >= t1 {
                return None;
            }
            let (at, name) = Self::shuffles(s, (t0, place, door, t1));
            return Some(She {
                name,
                at,
                left: right([door[0] - place[0], door[1] - place[1]]) < 0.0,
                under: Some(door),
                ..she
            });
        }
        if t < there {
            let (at, name) = Self::shuffles(s, (t_in, door, place, there));
            return Some(She {
                name,
                at,
                under: Some(door),
                ..she
            });
        }
        if v.pull.is_some_and(|p| !p.1) {
            return Some(self.her_slipper(v, t, she));
        }
        let at = |name: &'static str, left: bool| She { name, left, ..she };
        Some(if v.one.is_some_and(|o| t >= o) {
            at("grandma_bend", to_foe)
        } else if v.snap.is_some_and(|x| t >= x.0) {
            // here is your mallet
            at("grandma_swing", to_it)
        } else if let Some((t1, _)) = v.bonk.filter(|b| t >= b.0 - 0.034) {
            if t < t1 + 0.7 * beat {
                at("grandma_swing", to_foe)
            } else {
                at("grandma_shoulder", to_foe)
            }
        } else if v.turns.is_some_and(|x| t >= x) {
            at("grandma_shoulder", to_foe)
        } else if let Some(t1) = v.take.filter(|x| t >= x + 0.45 * beat) {
            // it is heavier than she is: she goes down three pixels
            let age = t - t1 - 0.45 * beat;
            She {
                sinks: 0.1 * spring(age, 3.0, 7.0).max(-0.05),
                ..at("grandma_shoulder", to_it)
            }
        } else if v.bag.is_some_and(|x| t >= x + 0.45 * beat) {
            at("grandma_swing", to_it)
        } else {
            at("grandma_bag", to_it)
        })
    }

    /// The loop is empty: she looks at it, and then at her slipper.
    fn her_slipper(&self, v: &Visit, t: f64, she: She) -> She {
        let (Some(shoe), throws) = (v.shoe, v.throw.unwrap_or(f64::MAX)) else {
            return she;
        };
        let home = v.slap.map_or(f64::MAX, |x| x.0 + self.back());
        let name = if t < shoe || t >= home {
            return she;
        } else if t < throws - 0.02 {
            "grandma_slipper"
        } else if t < throws + 0.5 {
            "grandma_throw"
        } else {
            // she folds her arms
            "grandma_shoulder"
        };
        She { name, bag: true, ..she }
    }

    /// Seconds the slipper needs to fly home.
    pub(super) fn back(&self) -> f64 {
        0.7 * self.beat
    }

    pub(super) fn draw_her(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let Some(v) = self.visit(s.t) else { return };
        let Some(she) = self.she(s, v) else { return };
        let feet = s.px(she.at, 0.0);
        let lay = Lay {
            left: she.left,
            k: (1.0 + 0.7 * she.sinks, 1.0 - she.sinks),
            ..Lay::default()
        };
        if she.bag {
            let out = if she.left { 15.0 } else { -15.0 };
            sprite("handbag").draw(on, (feet.0 + out, feet.1 - 13.0), &Lay::default());
        }
        match she.under {
            None => {
                sprite(she.name).draw(on, feet, &lay);
            }
            Some(door) => {
                let ends = if door[0] < door[1] {
                    ([-A, A], [-A, -A])
                } else {
                    ([-A, -A], [A, -A])
                };
                let rope = (s.px(ends.0, ROPE_Y[0]), s.px(ends.1, ROPE_Y[0]));
                sprite(she.name).draw(&mut Under { on, rope }, feet, &lay);
            }
        }
    }

    pub(super) fn her_depth(&self, s: &Scene<'_>) -> Option<f64> {
        let v = self.visit(s.t)?;
        Some(deep(s.cam(), self.she(s, v)?.at, 0.5))
    }

    /// Her bag while the Marimba has it, and on its way there and back: where its handle is.
    pub(super) fn bag(&self, s: &Scene<'_>, v: &Visit) -> Option<P2> {
        let t1 = v.bag? + 0.45 * s.beat;
        let (_, _, place, _) = v.way_in()?;
        if s.t < t1 || s.f.t >= s.p.t_hs {
            return None;
        }
        let feet = s.px(place, 0.0);
        let side = v.side();
        let hers = (feet.0 - side * 15.0, feet.1 - 16.0);
        let (c, r) = s.ball(s.k);
        let swing = 2.0 * dmath::sin(TAU * s.t / (2.0 * s.beat));
        let its = (c.0 + side * (r + 7.0) + swing, c.1 + 0.05 * r);
        let there = arc(hers, its, 9.0, ss(t1, t1 + 0.27 * s.beat, s.t));
        let Some((t2, _)) = v.snap else {
            return (s.t < v.ends).then_some(there);
        };
        // (she takes it back before she bends down)
        let u = ss(t2 + 0.1 * s.beat, t2 + 0.45 * s.beat, s.t);
        let floor = (feet.0 - side * 14.0, feet.1 - 13.0);
        (s.t < v.goes.map_or(v.ends, |g| g.0)).then(|| arc(there, floor, 12.0, u))
    }

    pub(super) fn draw_bag(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        if let Some(c) = self.visit(s.t).and_then(|v| self.bag(s, v)) {
            sprite("handbag").draw(on, c, &Lay::default());
        }
    }

    // ------------------------------------------------------------ the slipper

    /// Where it is, how far it has turned, and how high it flies.
    pub(super) fn shoe(&self, s: &Scene<'_>, v: &Visit) -> Option<(P2, usize, Option<W2>)> {
        let t1 = v.throw?;
        if s.t < t1 || s.f.t >= s.p.t_hs {
            return None;
        }
        let turn = ((s.t - t1) * 15.0) as usize % 4;
        if let Some((t2, at)) = v.slap.filter(|x| s.t >= x.0) {
            // it goes home by itself
            let u = (s.t - t2) / self.back();
            let (_, _, place, _) = v.way_in()?;
            let to = s.px(place, 0.15);
            return (u < 1.0).then(|| (arc(s.px(at, 1.0), to, 22.0, ss(0.0, 1.0, u)), turn, None));
        }
        let i = self.slipper.partition_point(|x| x.0 <= s.t + 1e-9);
        let a = *self.slipper.get(i.checked_sub(1)?)?;
        if a.0 < t1 - 1e-6 || s.t - a.0 > 0.2 {
            return None;
        }
        let b = self.slipper.get(i).copied().filter(|b| b.0 - a.0 < 0.1).unwrap_or(a);
        let u = ((s.t - a.0) / (b.0 - a.0).max(1e-6)).clamp(0.0, 1.0);
        let q = lerp2(a.1, b.1, u);
        // (out of her hand)
        let (_, _, place, _) = v.way_in()?;
        let hers = sprite("grandma_throw").hand_at(s.px(place, 0.0), v.side() < 0.0);
        let c = lerp_p(hers, s.px(q, lerp(a.2, b.2, u)), ss(t1, t1 + 0.2, s.t));
        Some((c, turn, Some(q)))
    }

    pub(super) fn draw_shoe(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let Some(v) = self.visit(s.t) else { return };
        let Some((c, turn, _)) = self.shoe(s, v) else { return };
        // the way it has come, in dots: nobody would think of it otherwise
        if v.slap.is_none_or(|x| s.t < x.0) {
            for i in (1..9).rev() {
                let t = ((s.t / 0.06).floor() - f64::from(i)) * 0.06;
                let n = self.slipper.partition_point(|x| x.0 <= t + 1e-9);
                if let Some(x) = n.checked_sub(1).and_then(|n| self.slipper.get(n))
                    && v.throw.is_some_and(|t1| t >= t1)
                {
                    marks::blob(
                        on,
                        s.px(x.1, x.2),
                        2.6 - 0.2 * f64::from(i),
                        2.6 - 0.2 * f64::from(i),
                        b'f',
                        b'W',
                    );
                }
            }
        }
        let name = ["slipper_0", "slipper_1", "slipper_2", "slipper_3"][turn];
        // (a slipper has never been so big)
        let lay = Lay {
            k: (2.0, 2.0),
            ..Lay::default()
        };
        sprite(name).draw(on, c, &lay);
    }

    // ------------------------------------------------------------ the mallet in her hands

    /// How she holds it at `t`: the end of its stick and its head.
    pub(super) fn holds(&self, s: &Scene<'_>, v: &Visit) -> Option<(P2, P2, bool)> {
        let she = self.she(s, v)?;
        let feet = s.px(she.at, 0.0);
        let hand = sprite("grandma_shoulder").hand_at(feet, she.left);
        let hand = (hand.0, hand.1 + 30.0 * she.sinks);
        // (its head is always on the side where the enemy is not)
        let way = v.side();
        let rest = (hand.0 + way * SHOULDER.0, hand.1 + SHOULDER.1);
        let Some((t1, at)) = v.bonk.filter(|b| s.t >= b.0 - 0.07) else {
            return Some((hand, rest, false));
        };
        // over her head and down on it, in two frames
        let c = s.px(at, DOWN + HANGS);
        let hit = (c.0 - way * 15.0, c.1 + 3.0);
        let hers = sprite("grandma_swing").hand_at(feet, she.left);
        let down = ss(t1 - 0.07, t1, s.t);
        let up = pop(((s.t - t1 - 0.62 * s.beat) / 0.24).clamp(0.0, 1.0));
        let k = down * (1.0 - up);
        let hand = lerp_p(hand, hers, k);
        let (a, b) = (
            dmath::atan2(rest.1 - hand.1, rest.0 - hand.0),
            dmath::atan2(hit.1 - hers.1, hit.0 - hers.0),
        );
        // (over the top, whichever side she stands on)
        let turn = if way > 0.0 {
            (b - a).rem_euclid(TAU)
        } else {
            -(a - b).rem_euclid(TAU)
        };
        let far = lerp(dist(hand, rest), dist(hers, hit), k);
        Some((hand, step(hand, a + turn * k, far), k > 0.5))
    }
}
