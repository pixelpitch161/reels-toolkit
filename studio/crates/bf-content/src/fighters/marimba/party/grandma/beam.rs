//! The beam a piñata hangs from, its rope, and the loop that catches the enemy or comes up empty.

use bf_core::dmath::{self, PI, TAU};

use super::super::act::{Foe, Scene};
use super::super::can::{Can, PLAIN, Paper, step};
use super::super::gear::{self, DOWN};
use super::super::kit::{P2, W2, dist, lerp, lerp_p, lerp2, pop, spring, ss};
use super::super::pot;
use super::super::sprites;
use super::{GrandmasTurn, HANGS, HOLD, ROPE, Visit};

impl Visit {
    /// When the beam goes away.
    pub(super) fn clears(&self) -> f64 {
        let done = match (self.snap, self.throw) {
            (Some((_, lands)), _) => lands + 0.35,
            (_, Some(t)) => t + 0.2,
            _ => f64::MAX,
        };
        done.min(self.ends)
    }

    /// Where the beam is: the place the rope hangs from.
    pub(super) fn pivot(&self, s: &Scene<'_>) -> P2 {
        let c = s.px(self.hangs(), DOWN + HANGS);
        // (it comes in from the far side, a little too far; it gives when somebody pulls, and at the BONK)
        let way = self.side();
        let come = 1.0 - pop(((s.t - self.t0) / 0.34).clamp(0.0, 1.0));
        let go = ss(self.clears(), self.clears() + 0.3, s.t);
        let dip = self.whiff.map_or(0.0, |t| -4.0 * spring(s.t - t + 0.05, 4.0, 7.0))
            + self.pull.map_or(0.0, |p| 4.0 * spring(s.t - p.0, 4.0, 7.0))
            + self.bonk.map_or(0.0, |b| 5.0 * spring(s.t - b.0, 5.0, 4.0))
            + self.snap.map_or(0.0, |b| -4.0 * spring(s.t - b.0, 6.0, 7.0));
        (c.0 + way * 330.0 * (come + go * go), c.1 - ROPE + dip)
    }
}

impl GrandmasTurn {
    /// The beam is over everything, but for the enemy when that comes by over it.
    pub(super) fn beam_depth(&self, s: &Scene<'_>) -> f64 {
        let foe = s.depth(1 - s.k);
        let me = s.depth(s.k);
        if s.pose.foe == Foe::RoundTheBeam {
            foe + 0.02
        } else {
            foe.min(me) - 0.25
        }
    }

    /// The beam, and the rope down to whatever is in it.
    pub(super) fn draw_beam(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let Some(v) = self.visit(s.t).filter(|v| s.t < v.clears() + 0.32) else {
            return;
        };
        let p = v.pivot(s);
        let (near, far) = (p.0 - v.side() * 70.0, p.0 + v.side() * 330.0);
        let (x0, x1) = (near.min(far).max(-12.0), near.max(far).min(372.0));
        if x1 - x0 < 4.0 {
            return;
        }
        let y = p.1 - 5.0;
        let mut c = Can::over(&[(x0, y), (x1, y)], 12.0);
        let wood = c.rect((x0, y - 6.5), (x1, y + 6.5));
        c.part(&wood, b'w', PLAIN);
        // its grain, and three bands of party paper near its end
        for i in 0..14 {
            let from = near + v.side() * (30.0 + 27.0 * f64::from(i));
            let h = [-2.5, 1.5, -0.5][(i % 3) as usize];
            for j in 0..17 {
                c.dot(
                    b'd',
                    (from + v.side() * f64::from(j)).floor() as i64,
                    (y + h).floor() as i64,
                );
            }
        }
        for (i, col) in b"pyb".iter().enumerate() {
            let a = near + v.side() * (15.0 + 7.0 * i as f64);
            let (a, b) = (a.min(a + v.side() * 7.0), a.max(a + v.side() * 7.0));
            let band = c.rect((a.max(x0), y - 6.5), (b.min(x1), y + 6.5));
            c.part(&band, *col, PLAIN);
        }
        let end = c.ell((near, y), 3.0, 6.5);
        c.part(&end, b'd', PLAIN);
        c.outline();
        c.lay(on);
    }

    pub(super) fn draw_rope(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let Some(v) = self.visit(s.t).filter(|v| s.t < v.clears() + 0.32) else {
            return;
        };
        let p = v.pivot(s);
        let foot = |end: P2, sag: f64, on: &mut dyn Paper| {
            let mut c = Can::over(&[p, end], 8.0 + sag.abs());
            pot::rope(&mut c, p, end, 3.4, sag);
            let knot = c.ell((p.0, p.1 - 1.0), 3.2, 3.2);
            c.part(&knot, b'w', PLAIN);
            c.outline();
            c.lay(on);
        };
        let one = |q: W2| dist(s.px(q, 0.0), s.px([q[0] + 0.5, q[1] - 0.5], 0.0)) * std::f64::consts::SQRT_2;
        let pull = v.pull.map_or(v.t0 + s.beat, |x| x.0);
        if s.t < pull {
            // the loop is let down round the enemy's feet, and opens there
            let at = self.loop_at(s, v);
            let u = ss(v.t0 + 0.05, v.t0 + 0.4 * s.beat, s.t);
            let shut = v.lock.map_or(0.0, |l| ss(l.0 + 0.25 * s.beat, l.2, s.t));
            let r = one(at) * lerp(0.35, 0.9, u) * (1.0 - 0.45 * shut);
            let c = lerp_p((p.0, p.1 + 14.0), s.px(at, 0.06), u);
            draw_loop(on, c, r, 0.8 * r * lerp(0.6, 1.0, u));
            foot(
                (c.0, c.1 - 0.78 * r * lerp(0.6, 1.0, u)),
                2.0 + 5.0 * (1.0 - shut) * u,
                on,
            );
            return;
        }
        if let Some((t2, _)) = v.snap.filter(|x| s.t >= x.0) {
            // only its frayed end is left, and swings
            let age = s.t - t2;
            let a = PI / 2.0 - v.side() * 1.2 * spring(age, 1.6, 2.2);
            let end = step(p, a, 27.0);
            foot(end, 0.0, on);
            let mut c = Can::round(end, 9.0, 9.0);
            for i in [-1.0, 0.0, 1.0] {
                let m = c.cap(end, step(end, a + 0.6 * i, 5.0), 1.6);
                c.fill(&m, b'w');
            }
            c.outline();
            c.lay(on);
            return;
        }
        if v.pull.is_some_and(|x| x.1) {
            if s.seen(1 - s.k) && s.pose.foe != Foe::Free && s.f.t < s.p.t_hs {
                let (c, r) = s.ball(1 - s.k);
                let d = dist(c, p).max(1.0);
                let on_it = (c.0 + (p.0 - c.0) / d * (r + 3.0), c.1 + (p.1 - c.1) / d * (r + 3.0));
                foot(on_it, 0.0, on);
            }
            return;
        }
        // it has come up with nothing in it, and turns there
        let (at, closed) = v.pull.map_or((v.hangs(), v.hangs()), |x| (x.2, x.3));
        let u = pop(((s.t - pull) / 0.4).clamp(0.0, 1.0));
        let c = lerp_p(s.px(closed, 0.1), s.px(at, HANGS + 0.8), u);
        let swing = 9.0 * dmath::sin(TAU * (s.t - pull) / (2.0 * s.beat)) * dmath::exp(-0.35 * (s.t - pull));
        // (and goes when the beam goes)
        let gone = p.0 - s.px(v.hangs(), DOWN + HANGS).0;
        let c = (c.0 + swing + gone, c.1);
        let wide = 11.0 * (0.45 + 0.55 * dmath::cos(PI * (s.t - pull) / (1.6 * s.beat)).abs());
        draw_loop(on, c, wide, 13.0);
        foot((c.0, c.1 - 13.0), 0.0, on);
    }

    /// Where the open loop lies.
    pub(super) fn loop_at(&self, s: &Scene<'_>, v: &Visit) -> W2 {
        let from = s.was(1 - s.k, v.t0);
        match v.lock {
            Some((t1, at, _)) => lerp2([0.3 * from[0], 0.3 * from[1]], at, ss(v.t0, t1, s.t)),
            None => s.foe,
        }
    }

    /// The way of the enemy round the beam, behind it.
    pub(super) fn draw_way(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let Some(v) = self.visit(s.t) else { return };
        let Some((t1, _)) = v.bonk else { return };
        if s.t < t1 + HOLD + 0.03 {
            return;
        }
        let (p, (c, r)) = (v.pivot(s), s.ball(1 - s.k));
        let (a, far) = (dmath::atan2(c.1 - p.1, c.0 - p.0), dist(c, p));
        let long = (s.t - t1 - HOLD).min(0.09) / 0.09 * 1.9;
        let way: Vec<P2> = (0..=14)
            .map(|i| step(p, a + v.side() * long * (1.0 - f64::from(i) / 14.0), far))
            .collect();
        if let Some(c) = gear::ribbon(&way, 0.9 * r) {
            // (turquoise is only the mallet)
            let mut inks = *sprites::inks();
            inks[usize::from(b'u')] = inks[usize::from(b'l')];
            c.lay_in(on, &inks, false);
        }
    }
}

/// A loop of rope round `c`.
fn draw_loop(on: &mut dyn Paper, c: P2, rx: f64, ry: f64) {
    if rx < 2.0 || ry < 2.0 {
        return;
    }
    let mut s = Can::round(c, rx + 6.0, ry + 6.0);
    const N: usize = 30;
    let at = |i: usize| {
        let a = TAU * i as f64 / N as f64;
        (c.0 + rx * dmath::cos(a), c.1 + ry * dmath::sin(a))
    };
    for i in 0..N {
        let m = s.cap(at(i), at(i + 1), 3.2);
        s.fill(&m, if i % 3 == 0 { b'd' } else { b'w' });
    }
    s.outline();
    s.lay(on);
}
