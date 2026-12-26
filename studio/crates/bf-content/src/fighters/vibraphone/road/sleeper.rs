//! Whoever wears the cap is asleep: the cap on its way, on a head and home again; the shut eyes, the z's; and how a ball
//! hops, is hit, is flat, and dozes.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::img::Img;

use super::super::act::{Ball, Pose, Scene};
use super::super::draw::{
    BLUSH, CREAM, INK, P2, RING, WOOL, WOOL_LINE, arc, lerp, line, mix, pop, put, px, round, spring, ss, zed,
};
use super::super::hands::Hands;
use super::LASTS;
use super::lane::{FLICK, HOP, Lane, NAP, SHUT, Swing};

/// Where the cap is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cap {
    pub(super) at: P2,
    pub(super) k: f64,
    pub(super) left: bool,
    pub(super) th: f64,
    pub(super) sq: f64,
    /// It lies on the floor, under whoever stands there.
    pub(super) lies: bool,
}

/// Where a cap sits on a ball: on top of its health ring, which stays round while the ball gives; on the glass itself when the
/// ball is so flat that the ring is not drawn.
fn crown(s: &Scene<'_>, own: bool) -> P2 {
    let (st, q, e) = if own {
        (&s.f.fs[s.k], s.me, s.me_px())
    } else {
        (&s.f.fs[1 - s.k], s.foe, s.foe_px())
    };
    let r = s.ball_r(q);
    let sy = st.sy.unwrap_or(1.0);
    let top = if st.scale < 0.95 {
        r * (1.0 - 2.0 * sy) - 4.0
    } else {
        r * (1.0 - sy) - r * st.scale - RING - 1.0
    };
    (e.0, e.1 + top)
}

impl Lane {
    /// When the enemy is let go of its sleep, and why the cap leaves it: at the ropes, by the last z, or cut off.
    fn wakes(&self) -> f64 {
        [self.slam, self.wake, self.off, self.ko]
            .into_iter()
            .flatten()
            .fold(f64::MAX, f64::min)
    }

    /// Whether the enemy sleeps at `t`; whether the Vibraphone does.
    pub(super) fn foe_sleeps(&self, t: f64) -> bool {
        self.caught.is_some_and(|c| t >= c.t && t < self.wakes())
    }

    fn me_sleeps(&self, t: f64) -> bool {
        self.bonk
            .is_some_and(|k| t >= k + 0.3 * self.beat && t < self.nap_over())
    }

    fn nap_over(&self) -> f64 {
        let k = self.bonk.unwrap_or(f64::MAX) + NAP * self.beat;
        [self.off, self.ko].into_iter().flatten().fold(k, f64::min)
    }

    /// When the cap starts for home, and the seconds it takes.
    fn homeward(&self) -> (f64, f64) {
        let b = self.beat;
        if self.caught.is_some() {
            if self.bonk.is_some() {
                return (self.nap_over(), 0.45 * b);
            }
            if self.wake.is_some() {
                return (self.off.or(self.ko).unwrap_or(f64::MAX), 0.6 * b);
            }
            return (self.wakes(), 0.95 * b);
        }
        let cut = [self.off, self.ko].into_iter().flatten().fold(f64::MAX, f64::min);
        match self.tips.last() {
            Some(&(at, _)) if at < cut && self.tips.len() >= self.n => (at, 0.4 * b),
            _ => (cut, 0.6 * b),
        }
    }

    /// When the cap is back on its mallet.
    pub(super) fn cap_home(&self) -> f64 {
        if let Some(ko) = self.ko.filter(|_| self.lost) {
            return ko + LASTS;
        }
        let (from, long) = self.homeward();
        from + long
    }

    /// The cap at `t`, unless it hangs on its mallet.
    pub(super) fn cap(&self, s: &Scene<'_>) -> Option<Cap> {
        let (t, b) = (s.t, self.beat);
        let flick = self.t0 + FLICK * b;
        if t < flick || t >= self.cap_home() {
            return None;
        }
        let left = self.aim_x() < 0.0;
        let side = if left { -1.0 } else { 1.0 };
        let stick = {
            let m = Hands::stroll(s).rest?;
            (m.head.0, m.head.1 + 3.0)
        };
        let far = self.bar(self.n - 1);
        let on_floor = || {
            let p = px(s.cam(), far, 0.16);
            Cap {
                at: (p.0, p.1 + 7.0),
                k: 1.0,
                left,
                th: 0.0,
                sq: 0.72,
                lies: true,
            }
        };
        let worn = |own: bool, age: f64| {
            let p = crown(s, own);
            let flop = 0.28 * spring(age, 3.0, 5.0);
            Cap {
                at: (p.0 + 2.0 * side, p.1 - 5.0 * spring(age - 0.05, 3.0, 9.0).max(0.0)),
                k: 1.0,
                left,
                th: side * (0.06 + flop),
                sq: 1.0 - 0.3 * spring(age, 4.0, 11.0),
                lies: false,
            }
        };
        let air = |at: P2, th: f64, k: f64| Cap {
            at,
            k,
            left,
            th,
            sq: 1.0,
            lies: false,
        };
        let (from, long) = self.homeward();
        let caught = self.caught.map_or(f64::MAX, |c| c.t);
        // where it is before it goes home
        let before = |t: f64| -> Cap {
            if t >= caught {
                if let (Some(w), Some(k)) = (self.wake, self.bonk) {
                    if t >= w {
                        // off the one that woke, high over, and down on the one that has just knocked itself out
                        let down = k + 0.3 * b;
                        if t >= down {
                            return worn(true, t - down);
                        }
                        let u = (t - w) / (down - w);
                        let p = arc(crown(s, false), crown(s, true), 62.0, u);
                        return air(p, -side * TAU * u, 1.0);
                    }
                } else if let Some(w) = self.wake.filter(|&w| t >= w) {
                    let u = ((t - w) / (0.6 * b)).min(1.0);
                    let p = arc(crown(s, false), crown(s, true), 62.0, u);
                    return air(p, -side * TAU * u, 1.0);
                }
                let mut c = worn(false, t - caught);
                // the wind of the flight lifts its tip
                if let Some(hit) = self.smack
                    && self.caught.is_some_and(|c| c.swing != Swing::Nail)
                {
                    let u = ((t - hit.t) / (hit.t1 - hit.t).max(1e-6)).clamp(0.0, 1.0);
                    c.th -= side * 0.4 * ss(0.0, 0.15, u) * ss(1.0, 0.7, u);
                    c.at.0 -= 3.0 * self.aim_x().signum() * ss(0.0, 0.15, u);
                }
                return c;
            }
            let land = self.land;
            if t < land || caught < f64::MAX {
                // flicked off: a high arc, over and over
                let u = ((t - flick) / (land.min(caught) - flick).max(1e-6)).clamp(0.0, 1.0);
                let to = if caught < f64::MAX {
                    crown(s, false)
                } else {
                    px(s.cam(), s.pose.cap_at, s.pose.cap_h)
                };
                let p = arc(stick, to, 34.0, u);
                return air(p, side * TAU * u, 1.0);
            }
            // nobody there: it sinks on to the road's last bar, this way and that
            let shut = self.t0 + SHUT * b;
            let lies = on_floor();
            let u = ((t - land) / (shut - land).max(1e-6)).clamp(0.0, 1.0);
            if u >= 1.0 {
                return lies;
            }
            let p = px(s.cam(), s.pose.cap_at, s.pose.cap_h);
            let w = ss(0.5, 1.0, u);
            let sway = 7.0 * dmath::sin(TAU * u) * (1.0 - u);
            Cap {
                at: (lerp(p.0, lies.at.0, w) + sway, lerp(p.1, lies.at.1, w)),
                th: 0.35 * dmath::sin(TAU * u) * (1.0 - u),
                sq: lerp(1.0, lies.sq, w),
                lies: false,
                ..lies
            }
        };
        if t < from {
            return Some(before(t));
        }
        let u = ((t - from) / long).min(1.0);
        let mut c = before(from.min(t));
        if self.lost {
            // down where its owner was, and there it lies
            let p = px(s.cam(), s.me, 0.0);
            let k = 1.0 - ss(self.cap_home() - 0.3, self.cap_home(), t);
            let sq = 1.0 - 0.28 * ss(0.9, 1.0, u) - 0.2 * spring(t - from - long, 4.0, 10.0);
            return Some(Cap {
                at: arc(c.at, (p.0, p.1 + 7.0), 40.0, u * u),
                k,
                th: (c.th - side * TAU * u) * if u < 1.0 { 1.0 } else { 0.0 },
                sq,
                lies: u >= 1.0,
                ..c
            });
        }
        let high = if self.caught.is_some() { 46.0 } else { 26.0 };
        let w = u * (1.6 - 0.6 * u);
        c.at = arc(c.at, stick, high, w);
        c.th = c.th * (1.0 - u) - side * TAU * w;
        c.sq = lerp(c.sq, 1.0, u);
        c.lies = false;
        if !s.f.fs[s.k].vis {
            // (its owner has been swallowed, say: no mallet to land on, it is gone by then)
            c.k *= 1.0 - ss(0.55, 1.0, u);
        }
        Some(c)
    }

    /// Whether the road runs to the left of the picture (below 0) or to the right.
    pub(super) fn aim_x(&self) -> f64 {
        let x = self.u[0] - self.u[1];
        if x.abs() < 1e-9 { 1e-9 } else { x }
    }

    // ------------------------------------------------------------------ the balls

    /// How the enemy's ball is drawn while the road has it.
    pub(super) fn foe_ball(&self, t: f64, pose: &Pose) -> Option<Ball> {
        let c = self.caught.filter(|c| t >= c.t)?;
        let b = self.beat;
        let way = self.aim_x().signum();
        let flat = 1.0 - (self.u[0] - self.u[1]).abs() * std::f64::consts::FRAC_1_SQRT_2;
        let hit = self.smack.map_or(f64::MAX, |h| h.t);
        let mut out = Ball::up(pose.foe_z);
        if t < hit {
            if t >= self.wakes() {
                // awake, and it shakes it off
                let age = t - self.wakes();
                if age > 0.45 {
                    return None;
                }
                let g = 0.22 * spring(age, 4.0, 7.0);
                return Some(Ball::up(0.0).squash(1.0 - 0.8 * g, 1.0 + g));
            }
            let mut g = 0.24 * spring(t - c.t, 3.6, 9.0);
            let hop = HOP * b;
            let mut lean = 0.0;
            for (j, &(at, _)) in self.steps.iter().enumerate() {
                g += 0.24 * spring(t - at, 3.8, 9.0);
                // down before it goes up, long while it flies, and it rolls from one foot to the other
                g += 0.12 * ss(at - hop - 0.08, at - hop, t) * ss(at - 0.8 * hop, at - hop, t);
                let u = ((t - at + hop) / hop).clamp(0.0, 1.0);
                g -= 0.17 * dmath::sin(PI * u);
                let side = if j.is_multiple_of(2) { 1.0 } else { -1.0 };
                lean += side * 0.16 * dmath::sin(PI * u);
            }
            // (nothing moves while the club is up: not even its breath)
            out.turn = lean;
            let g = g.clamp(-0.3, 0.4);
            return Some(out.squash(1.0 + 0.7 * g, 1.0 - g));
        }
        let h = self.smack?;
        let age = t - h.t;
        let over = self.slam.or(self.ko).unwrap_or(h.t1).min(h.t1 + 0.1);
        match c.swing {
            Swing::Nail => {
                if t < over {
                    // flat, and it stays flat
                    let g = 0.16 * spring(age, 5.0, 8.0);
                    let quake = 0.05 * ss(over - 0.5 * b, over, t) * dmath::sin(TAU * (t - over) / 0.09);
                    return Some(Ball {
                        scale: 0.94,
                        ..Ball::up(0.0).squash(1.48 + g, 0.29 - 0.5 * g.min(0.1) + quake)
                    });
                }
                // plop
                let age = t - over;
                if age > 0.6 {
                    return None;
                }
                let g = 0.5 * spring(age, 3.4, 6.0);
                let up = 0.55 * dmath::sin(PI * (age / 0.3).min(1.0));
                Some(Ball::up(up.max(0.0)).squash(1.0 - 0.55 * g, 1.0 + g.max(-0.4)))
            }
            swing => {
                if t >= over {
                    let age = t - over;
                    if age > 0.5 {
                        return None;
                    }
                    let g = 0.34 * spring(age, 3.8, 7.0);
                    return Some(Ball::up(0.0).squash(1.0 - 0.6 * g, 1.0 + 0.5 * g));
                }
                // squashed on the club, then long along its way
                let on = 1.0 - ss(0.04, 0.12, age);
                let u = (age / (h.t1 - h.t).max(1e-6)).clamp(0.0, 1.0);
                let long = 0.2 * (1.0 - on) * (1.0 - 0.7 * u);
                let (sx, sy) = if swing == Swing::Flat {
                    let e = lerp(1.0, -1.0, ss(0.25, 0.75, flat));
                    (1.0 + e * (long - 0.42 * on), 1.0 + e * (0.16 * on - 0.7 * long))
                } else {
                    (1.0 + 0.2 * on - 0.5 * long, 1.0 - 0.4 * on + 0.8 * long)
                };
                out.turn = if swing == Swing::Flat {
                    // it slides away on its back, fast asleep
                    way * 0.75 * ss(0.0, 0.16, age)
                } else {
                    way * TAU * 1.5 * u
                };
                Some(out.squash(sx, sy))
            }
        }
    }

    /// How the Vibraphone's own ball leans into its swing, takes its own club, dozes and tiptoes.
    pub(super) fn me_ball(&self, t: f64, pose: &Pose) -> Option<Ball> {
        let b = self.beat;
        let way = self.aim_x().signum();
        let mut out = Ball::up(pose.me_z);
        let (mut g, mut lean) = (0.0, 0.0);
        if let Some(k) = self.bonk {
            // its own medicine
            if t >= k {
                g += 0.42 * spring(t - k, 3.6, 7.0);
                let doze =
                    ss(k + 0.25 * b, k + 0.5 * b, t) * (1.0 - ss(self.nap_over() - 0.05, self.nap_over() + 0.1, t));
                lean += 0.2 * dmath::sin(TAU * (t - k) / (0.9 * b)) * doze;
                g += 0.04 * dmath::sin(TAU * (t - k) / (0.9 * b)) * doze;
            } else if let Some(w) = self.wake.filter(|&w| t >= w) {
                // it looks up, and gets small
                g += 0.13 * ss(w + 0.25 * b, k, t);
                lean -= way * 0.35 * ss(w, w + 0.25 * b, t);
            }
        }
        if let Some(h) = self.smack {
            let twist = ss(h.t - 0.09, h.t + 0.05, t) - ss(h.t + 0.5 * b, h.t + 1.2 * b, t);
            lean += way * 0.42 * twist;
            g += 0.12 * spring(t - h.t, 3.5, 8.0);
        }
        if self.caught.is_some() && t < self.wakes() {
            let end = self.smack.map_or(f64::MAX, |h| h.t);
            lean -= way * 0.3 * self.wound(t) * (1.0 - ss(end - 0.09, end, t));
        }
        if !self.tips.is_empty() {
            for &(at, _) in &self.tips {
                let u = ((t - at + 0.42 * b) / (0.42 * b)).clamp(0.0, 1.0);
                g -= 0.16 * dmath::sin(PI * u);
                g += 0.16 * spring(t - at, 4.0, 11.0);
            }
        }
        if let Some((at, _)) = self.jab {
            let poke = ss(at - 0.3 * b, at - 0.06, t) * (1.0 - ss(at - 0.06, at, t));
            lean -= way * 0.3 * poke;
            lean += way * 0.4 * spring(t - at, 1.5, 7.0).max(0.0);
        }
        if g.abs() < 0.004 && lean.abs() < 0.004 && out.lift < 0.004 {
            return None;
        }
        out.turn = lean;
        let g = g.clamp(-0.3, 0.45);
        Some(out.squash(1.0 + 0.7 * g, 1.0 - g))
    }

    // ------------------------------------------------------------------ what shows that it sleeps

    /// Shut eyes on the glass, while somebody sleeps.
    pub(super) fn draw_eyes(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        for own in [false, true] {
            let st = &s.f.fs[if own { s.k } else { 1 - s.k }];
            let on = if own { self.me_sleeps(s.t) } else { self.foe_sleeps(s.t) };
            if !on || !st.vis {
                continue;
            }
            let (e, q) = if own { (s.me_px(), s.me) } else { (s.foe_px(), s.foe) };
            let r = s.ball_r(q) * st.scale;
            let (sx, sy) = (st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0));
            let base = (e.0, e.1 + r * (1.0 - sy));
            let from = if own {
                self.bonk.unwrap_or(0.0) + 0.3 * self.beat
            } else {
                self.caught.map_or(0.0, |c| c.t)
            };
            let shut = ss(from, from + 0.1, s.t);
            for x in [-9.5, 9.5] {
                let c = (base.0 + x * sx, base.1 - 7.0 * sy);
                lid(arr, c, 6.5 * sx, (4.5 * sy).max(1.2) * shut);
            }
        }
    }

    /// How many z's are over the sleeper at `t`, each with its age, and when it burst.
    fn zs(&self) -> Vec<(f64, f64)> {
        let Some(c) = self.caught else { return Vec::new() };
        let end = self.wakes();
        // (the blow knocks all but one of them off)
        let hit = self.smack.map_or(f64::MAX, |h| h.t);
        // one as the cap lands (more, if the last sleeper woke), and one more for each of the first hops
        let mut up: Vec<f64> = (0..c.zs - 2).map(|j| c.t + 0.04 + 0.07 * j as f64).collect();
        up.extend(self.steps.iter().take(2).map(|v| v.0 + 0.02));
        while up.len() < c.zs {
            up.push(up[up.len() - 1] + 0.5 * self.beat);
        }
        up.iter()
            .enumerate()
            .map(|(i, &from)| {
                // the biggest goes first
                let off = self
                    .pops
                    .iter()
                    .find(|v| v.1 <= i as i64)
                    .map_or(f64::MAX, |v| v.0)
                    .min(if i > 0 { end.min(hit) } else { end });
                (from, off)
            })
            .collect()
    }

    /// The z's: how fast asleep it is, and the fuse. Each comes with a hop; one that bursts leaves four sparks.
    pub(super) fn draw_zs(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        if self.caught.is_some_and(|c| s.t >= c.t) && s.f.fs[1 - s.k].vis {
            let top = crown(s, false);
            // they rise away from the Vibraphone and its club, over the cap's tip
            let side = self.aim_x().signum();
            // nothing moves before the blow, not even they
            let still = self.caught.map_or(f64::MAX, |c| c.ts) - 0.45 * self.beat;
            let now = if self.smack.is_none_or(|h| s.t < h.t) {
                s.t.min(still)
            } else {
                s.t
            };
            let blown = self.smack.map_or(0.0, |h| {
                ss(h.t, h.t + 0.2, s.t) * f64::from(self.caught.is_none_or(|c| c.swing != Swing::Nail))
            });
            for (i, &(from, off)) in self.zs().iter().enumerate() {
                if from >= off || s.t < from {
                    continue;
                }
                let i = i as f64;
                let bob = 1.8 * dmath::sin(PI * now / self.beat + 1.4 * i);
                let u = pop((s.t - from) / 0.18);
                let home = (
                    top.0 + side * (17.0 + 9.0 * i) + bob - side * blown * (26.0 + 10.0 * i),
                    top.1 - 13.0 - 14.0 * i,
                );
                let at = (lerp(top.0, home.0, u), lerp(top.1 - 6.0, home.1, u));
                let size = 10.0 + 3.0 * i;
                let gone = (s.t - off) / 0.22;
                if gone < 0.0 {
                    zed(arr, at, size * u, 1.0);
                } else if gone < 1.0 {
                    zed(arr, at, size * (1.0 + 0.7 * gone), (1.0 - gone) * (1.0 - gone));
                    for a in 0..4 {
                        let a = PI * (0.25 + 0.5 * f64::from(a));
                        let (r0, r1) = (size * (0.5 + 0.7 * gone), size * (0.9 + 0.8 * gone));
                        let p = |r: f64| (at.0 + r * dmath::cos(a), at.1 + r * dmath::sin(a));
                        line(arr, p(r0), p(r1), 4.0 * (1.0 - gone), INK, 1.0);
                        line(arr, p(r0), p(r1), 2.2 * (1.0 - gone), CREAM, 1.0);
                    }
                }
            }
        }
        if self.me_sleeps(s.t) && s.f.fs[s.k].vis {
            let top = crown(s, true);
            let from = self.bonk.unwrap_or(0.0) + 0.3 * self.beat;
            let side = -self.aim_x().signum();
            for i in 0..2 {
                let i = f64::from(i);
                let u = pop((s.t - from - 0.12 * i) / 0.18);
                let bob = 1.8 * dmath::sin(TAU * s.t / self.beat + 1.4 * i);
                let at = (
                    top.0 + side * (17.0 + 10.0 * i) * u + bob,
                    top.1 - 6.0 - (8.0 + 14.0 * i) * u,
                );
                zed(arr, at, (10.0 + 4.0 * i) * u, 1.0);
            }
        }
    }

    /// The health ring of a pancake: as flat as the pancake.
    pub(super) fn draw_flat_ring(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let st = &s.f.fs[1 - s.k];
        let (Some(sx), Some(sy)) = (st.sx, st.sy) else { return };
        if st.scale >= 0.95 || sy > 0.6 || !st.vis {
            return;
        }
        let r = s.ball_r(s.foe);
        let e = s.foe_px();
        let c = (e.0, e.1 + r * (1.0 - sy) + 1.0);
        let at = |a: f64, more: f64| {
            (
                c.0 + (r * sx + 3.0 + more) * dmath::sin(a),
                c.1 - (r * sy + 2.5 + more) * dmath::cos(a),
            )
        };
        let col = s.p.col[1 - s.k];
        let hp = (s.p.hp_at(1 - s.k, s.f.t) / 100.0).clamp(0.0, 1.0);
        const N: i32 = 44;
        for (w, ink) in [(6.4, true), (4.0, false)] {
            for i in 0..N {
                let (a, b) = (f64::from(i) / f64::from(N), f64::from(i + 1) / f64::from(N));
                let shown = if ink {
                    INK
                } else if a < hp {
                    col
                } else {
                    mix(col, INK, 0.62)
                };
                line(arr, at(TAU * a, 0.0), at(TAU * b, 0.0), w, shown, 1.0);
            }
        }
    }

    /// The club's yarn, printed on the enemy where it hit: five slanted lines, for a bar.
    pub(super) fn draw_print(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some(h) = self.smack else { return };
        let life = 4.0 * self.beat;
        let age = s.t - h.t - 0.05;
        if !(0.0..life).contains(&age) {
            return;
        }
        let st = &s.f.fs[1 - s.k];
        let (sx, sy) = (st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0));
        let r = s.ball_r(s.foe) * st.scale - 2.0;
        let e = s.foe_px();
        let c = (e.0, e.1 + (r + 2.0) * (1.0 - sy));
        let a = 0.85 * (1.0 - ss(0.75, 1.0, age / life));
        // the lines run in from the side that was hit, fewer and fewer of them
        let way = self.aim_x().signum();
        let reach = lerp(1.5, 0.7, ss(0.5, 1.0, age / life));
        round(c, r * sx, r * sy, |x, y, d| {
            let (dx, dy) = ((x as f64 + 0.5 - c.0) / (r * sx), (y as f64 + 0.5 - c.1) / (r * sy));
            let u = (dx * way + 1.0) + 0.25 * dy * dy;
            if u > reach || d > 0.92 {
                return;
            }
            let v = (0.62 * dx * way + dy + 0.12 * dx * dx) * 2.6 + 0.35;
            let f = v - v.floor();
            if f < 0.34 {
                put(arr, x, y, if f < 0.13 { WOOL_LINE } else { WOOL }, a);
            }
        });
    }
}

/// A shut eye: a lid's curve with its lashes, its middle at `c`, `rx` half wide and `ry` deep.
fn lid(arr: &mut Img<f32>, c: P2, rx: f64, ry: f64) {
    const N: i32 = 8;
    let at = |i: i32, more: f64| {
        let v = -1.0 + 2.0 * f64::from(i) / f64::from(N);
        (c.0 + (rx + more) * v, c.1 + (ry + more) * (1.0 - v * v))
    };
    let mut stroke = |w: f64, col: V3, a: f64| {
        for i in 0..N {
            line(arr, at(i, 0.0), at(i + 1, 0.0), w, col, a);
        }
        for i in [1, 4, 7] {
            line(arr, at(i, 0.0), at(i, 3.2), w * 0.8, col, a);
        }
    };
    // (a pale edge, so that it shows on any instrument)
    stroke(4.6, BLUSH, 0.75);
    stroke(2.2, INK, 1.0);
}
