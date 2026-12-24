//! The squeeze: the marks on the floor, what flies about when the boards meet, the notes of the tune.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::raster::Frame;

use super::kit::{P2, W2, lerp, mix, px as place, rnd, ss};
use super::pose::{Scene, doing};
use super::px::{INK, LIT, Layer, RIDGE, WHITE};

/// One thing that happened: when, where (ring frame), and a number that says more.
#[derive(Clone, Copy, Debug)]
struct Spot {
    t: f64,
    at: W2,
    what: i64,
    /// An angle on the picture, or a way in the ring.
    a: f64,
}

/// All the squeezes of a fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Squeezes {
    claps: Vec<Spot>,
    misses: Vec<Spot>,
    ropes: Vec<Spot>,
    pops: Vec<Spot>,
    snaps: Vec<Spot>,
    taps: Vec<Spot>,
    kinds: Vec<Spot>,
}

/// The last of `all` before `t`, and how long ago it was.
fn last(all: &[Spot], t: f64) -> Option<(&Spot, f64)> {
    let i = all.partition_point(|s| s.t <= t + 1e-9);
    i.checked_sub(1).map(|i| (&all[i], t - all[i].t))
}

impl Squeezes {
    pub(super) fn read(&mut self, e: &Event) {
        let spot = |x: usize, what: i64, a: f64| Spot {
            t: e.t,
            at: [e.f(x), e.f(x + 1)],
            what,
            a,
        };
        match e.kind.as_str() {
            "acc_open" => self.kinds.push(spot(7, e.i(4), 0.0)),
            "acc_clap" => self.claps.push(spot(3, e.i(5), e.f(6))),
            "accb_clap" if e.i(5) == 1 => self.claps.push(spot(3, 0, 0.0)),
            "accb_shut" => self.claps.push(spot(3, 3, 0.0)),
            "acc_miss" => self.misses.push(spot(3, e.i(5), 0.0)),
            "acc_rope" => self.ropes.push(spot(3, e.i(5), 0.0)),
            "acc_round" => self.pops.push(spot(3, e.i(5), 0.0)),
            "acc_snap" => self.snaps.push(spot(3, e.i(7), dmath::atan2(e.f(6), e.f(5)))),
            "acc_tap" => self.taps.push(spot(3, 0, 0.0)),
            _ => {}
        }
    }

    /// How its own ball is squashed: by the clap, and round itself when nobody was there.
    pub(super) fn squash(&self, t: f64, beat: f64) -> Option<(f64, f64)> {
        if let Some((_, age)) = last(&self.claps, t).filter(|q| q.1 < 0.3) {
            let k = dmath::exp(-age / 0.09) * dmath::cos(TAU * 5.0 * age);
            return Some((1.0 - 0.14 * k, 1.0 + 0.12 * k));
        }
        // round itself: as thin as it can hug itself
        self.alone(t, beat).map(|(k, _)| (1.0 - 0.15 * k, 1.0 + 0.08 * k))
    }

    /// Nobody was there, so it hugs itself: how much (0 to 1), and how far it rocks to one side as it does (-1 to 1).
    pub(super) fn alone(&self, t: f64, beat: f64) -> Option<(f64, f64)> {
        let long = 1.5 * beat;
        let (_, age) = last(&self.misses, t).filter(|q| q.1 < long)?;
        // (a special or the next squeeze may begin before it is done)
        let k = ss(0.02, 0.14, age) * (1.0 - ss(long - 0.14, long, age));
        Some((k, k * dmath::sin(TAU * age / (0.75 * beat))))
    }

    /// The marks on the floor beside him: there its hands will be.
    pub(super) fn marks(&self, s: &Scene<'_>, fr: &mut Frame) {
        if !matches!(s.pose.doing, doing::OPENS | doing::RUNS) {
            return;
        }
        let Some((open, age)) = last(&self.kinds, s.t) else {
            return;
        };
        if matches!(open.what, 3) || age > 2.2 * s.beat {
            return;
        }
        let to = [s.foe[0] - s.me[0], s.foe[1] - s.me[1]];
        let d = dmath::hypot(to[0], to[1]).max(1e-6);
        let u = [to[0] / d, to[1] / d];
        let n = [-u[1], u[0]];
        // they come in from the sides, and close in on the beat
        let far = lerp(1.7, 1.02, ss(0.0, 1.9 * s.beat, age));
        let a = 0.85 * ss(0.0, 0.18, age);
        let mut fill = Layer::new();
        let mut edge = Layer::new();
        for side in [1.0, -1.0] {
            let c = [s.foe[0] + side * far * n[0], s.foe[1] + side * far * n[1]];
            let q: Vec<P2> = [(-0.62, -0.2), (0.62, -0.2), (0.62, 0.2), (-0.62, 0.2)]
                .iter()
                .map(|&(x, y)| place(s.cam(), [c[0] + x * u[0] + y * n[0], c[1] + x * u[1] + y * n[1]], 0.02))
                .collect();
            fill.fill(&q, [66.0, 30.0, 96.0]);
            for i in 0..4 {
                edge.line(q[i], q[(i + 1) % 4], 1.8, RIDGE);
            }
        }
        fill.lay(&mut fr.pil, 0.55 * a);
        edge.lay(&mut fr.pil, a);
    }

    /// Everything small that flies about.
    pub(super) fn bits(&self, s: &Scene<'_>, fr: &mut Frame) {
        let t = s.t;
        let col = s.p.col[1 - s.k];
        let mut l = Layer::new();
        if let Some((c, age)) = last(&self.claps, t).filter(|q| q.1 < 0.26) {
            // two rows of little dashes, out of the gap between the boards
            let p = place(s.cam(), c.at, 0.85);
            burst(
                &mut l,
                p,
                34.0,
                1.0,
                age / 0.26,
                if c.what == 3 { 14 } else { 10 },
                WHITE,
                c.a,
            );
        }
        if let Some((m, age)) = last(&self.misses, t).filter(|q| q.1 < 0.5) {
            // a puff of air, that was all
            let p = place(s.cam(), m.at, 0.8);
            for i in 0..5 {
                let a = TAU * f64::from(i) / 5.0 + 0.4;
                let r = 8.0 + 22.0 * (1.0 - (1.0 - age / 0.5) * (1.0 - age / 0.5));
                let k = (4.0 * (1.0 - age / 0.5)).max(0.6);
                l.oval(
                    (p.0 + r * dmath::cos(a), p.1 + 0.8 * r * dmath::sin(a) - 8.0 * age),
                    k,
                    k,
                    WHITE,
                );
            }
        }
        if let Some((r, age)) = last(&self.ropes, t).filter(|q| q.1 < 0.3) {
            let p = place(s.cam(), r.at, 0.8);
            let k = if r.what == 1 { 1.0 } else { 0.7 };
            burst(&mut l, p, 20.0, k, age / 0.3, 9, super::px::readable(col), 0.3);
        }
        if let Some((q, age)) = last(&self.pops, t).filter(|q| q.1 < 0.34) {
            // he pops round: the pleats fly off as rings
            let p = place(s.cam(), q.at, 0.6);
            ring(
                &mut l,
                p,
                24.0 + 26.0 * ss(0.0, 0.34, age),
                2.6 * (1.0 - age / 0.34) + 0.4,
                RIDGE,
            );
        }
        if let Some((q, age)) = last(&self.taps, t).filter(|q| q.1 < 0.22) {
            let p = place(s.cam(), q.at, 1.1);
            burst(&mut l, p, 7.0, 0.5, age / 0.22, 5, WHITE, 0.9);
        }
        l.outline(INK);
        l.lay(&mut fr.pil, 1.0);
        self.wind(s, fr);
        self.speed(s, fr);
    }

    /// The air its bellows draw when they fly open: three strokes toward each.
    fn wind(&self, s: &Scene<'_>, fr: &mut Frame) {
        let Some((_, age)) = last(&self.kinds, s.t).filter(|q| q.1 < 0.24) else {
            return;
        };
        let u = age / 0.24;
        let mut l = Layer::new();
        let c = s.me_px();
        for i in 0..10 {
            let a = TAU * (f64::from(i) + 0.4 * rnd(31, i as u64)) / 10.0;
            let r = lerp(74.0, 34.0, u) + 10.0 * rnd(32, i as u64);
            let w = 12.0 * (1.0 - u);
            let q = |r: f64| (c.0 + r * dmath::cos(a), c.1 + 0.8 * r * dmath::sin(a));
            l.line(q(r), q(r + w), 1.8, mix(WHITE, LIT, 0.35));
        }
        l.lay(&mut fr.pil, 0.8 * (1.0 - 0.5 * u));
    }

    /// Behind him as he shoots off after the snap.
    fn speed(&self, s: &Scene<'_>, fr: &mut Frame) {
        let Some((_, age)) = last(&self.snaps, s.t).filter(|q| q.1 < 0.3) else {
            return;
        };
        let now = place(s.cam(), s.foe, 0.6 + s.his.z);
        let then = place(s.cam(), s.was(1 - s.k, s.t - 0.1), 0.6 + s.his.z);
        let mut l = Layer::new();
        for off in [-13.0, 0.0, 13.0] {
            l.line((then.0, then.1 + off), (now.0, now.1 + off), 2.2, WHITE);
        }
        l.lay(&mut fr.pil, 0.75 * (1.0 - age / 0.3));
    }
}

/// `n` thick strokes that fly out from `c`, from `r0` on, `k` times their size, at the moment `u` (0 to 1) of their
/// life.
#[allow(clippy::too_many_arguments)]
pub(super) fn burst(l: &mut Layer, c: P2, r0: f64, k: f64, u: f64, n: usize, col: V3, turn: f64) {
    let out = 1.0 - (1.0 - u) * (1.0 - u);
    for i in 0..n {
        let a = turn + TAU * i as f64 / n as f64;
        let long = if i % 2 == 0 { 1.0 } else { 0.62 };
        let (r1, r2) = (r0 + 26.0 * k * out, r0 + 26.0 * k * out + 15.0 * k * long * (1.0 - u));
        let q = |r: f64| (c.0 + r * dmath::cos(a), c.1 + 0.86 * r * dmath::sin(a));
        l.line(q(r1), q(r2), (4.2 * k * (1.0 - u) + 0.8).max(1.0), col);
    }
}

/// A flat ring round `c`.
pub(super) fn ring(l: &mut Layer, c: P2, r: f64, w: f64, col: V3) {
    let n = 40;
    let q = |i: usize| {
        let a = TAU * i as f64 / n as f64;
        (c.0 + r * dmath::cos(a), c.1 + 0.86 * r * dmath::sin(a))
    };
    for i in 0..n {
        l.line(q(i), q(i + 1), w, col);
    }
}
