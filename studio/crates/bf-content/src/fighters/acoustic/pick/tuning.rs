//! JUST TUNING on the picture: a chrome peg in the enemy's side like a wind-up key. One crank and it is a needle (SHARP), one back and it is a
//! pancake (FLAT), a hair up and it is OK; he walks off, it tiptoes away, he stops dead, the peg gleams, and he comes back for one more.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Pose, Scene};
use super::kit::{
    GREEN, Lay, OUT, P2, RING, W2, YELLOW, gleam, hp_number, hp_ring, lerp, line, polar, pop, ppu, px, rnd, spring,
    sprite, ss, star, startle, word,
};

/// A needle's and a pancake's glass, against a round one's: across and down.
const NEEDLE: (f64, f64) = (0.47, 2.05);
const PANCAKE: (f64, f64) = (1.95, 0.42);
/// How thin the health ring gets round one (pixels).
const THIN: f64 = 3.0;
/// From the PLING until it is in the ropes, and how long the peg is still in his hand (beats).
const FLIES: f64 = 1.0;
const LOOKS: f64 = 1.4;

/// One go at it.
#[derive(Clone, Debug)]
struct Go {
    t0: f64,
    /// The peg: when it went in (or did not), and which side of it he stands on, +1 on the picture's right.
    peg: Option<(f64, f64, bool)>,
    /// Which crank, when, and where the enemy stood.
    cranks: Vec<(f64, i64)>,
    more: Option<f64>,
    back: Option<f64>,
    pling: Option<(f64, W2, W2)>,
    end: f64,
}

impl Go {
    fn side(&self) -> f64 {
        self.peg.map_or(1.0, |p| p.1)
    }

    /// 1 a needle, 0 round, -1 a pancake.
    fn shape(&self, t: f64) -> f64 {
        let mut was = 0.0;
        let mut now = 0.0;
        let mut at = f64::NEG_INFINITY;
        for &(tc, i) in self.cranks.iter().filter(|c| c.0 <= t) {
            was = now;
            now = [1.0, -1.0, 0.0, 0.9][i.clamp(0, 3) as usize];
            at = tc;
        }
        let age = t - at;
        let v = if at.is_finite() {
            now + (was - now) * dmath::exp(-15.0 * age) * dmath::cos(24.0 * age)
        } else {
            0.0
        };
        match self.pling {
            // it snaps: round again, and it goes on ringing
            Some((tp, ..)) if t >= tp => 0.9 * dmath::exp(-5.0 * (t - tp)) * dmath::cos(26.0 * (t - tp)),
            // the last one is too much for it
            _ if self.cranks.last().is_some_and(|c| c.1 == 3 && c.0 <= t) => {
                v + (0.1 + 0.25 * age.min(1.0)) * dmath::sin(95.0 * t)
            }
            _ => v,
        }
    }

    /// How far the peg has been turned (radians).
    fn turned(&self, t: f64, beat: f64) -> f64 {
        const BY: [f64; 4] = [PI, -2.0 * PI, 0.75 * PI, 3.0 * PI];
        self.cranks
            .iter()
            .map(|&(tc, i)| {
                let i = i.clamp(0, 3) as usize;
                // the hand is ahead of the string; the last crank goes on until it snaps
                let (a, z) = if i == 3 {
                    (tc - 0.1, tc + 0.9 * beat)
                } else {
                    (tc - 0.16, tc + 0.06)
                };
                BY[i] * ss(a, z, t)
            })
            .sum()
    }

    fn on(&self, t: f64) -> bool {
        t >= self.t0 && t < self.end
    }
}

/// What the picture knows of JUST TUNING.
#[derive(Clone, Debug, Default)]
pub(super) struct Tuning {
    all: Vec<Go>,
    beat: f64,
}

impl Tuning {
    fn now(&self, t: f64) -> Option<&Go> {
        let i = self.all.partition_point(|g| g.t0 <= t + 1e-9);
        i.checked_sub(1).map(|i| &self.all[i])
    }
}

/// How wide and how tall for a [`Go::shape`].
fn squash(s: f64) -> (f64, f64) {
    let (to, u) = if s >= 0.0 { (NEEDLE, s) } else { (PANCAKE, -s) };
    let u = u.min(1.15);
    (lerp(1.0, to.0, u), lerp(1.0, to.1, u))
}

/// The peg, its collar at `at` (the skin of what it is in), its thumb-piece to the `side`; `ext` pixels more shaft; `turned` as it is.
fn peg(arr: &mut Img<f32>, at: P2, side: f64, ext: f64, turned: f64, th: f64) {
    let face = dmath::cos(turned).abs();
    let sp = sprite(if face > 0.8 {
        "peg_face"
    } else if face > 0.35 {
        "peg_half"
    } else {
        "peg_edge"
    });
    let left = side < 0.0;
    let ext = ext.max(0.0).round();
    // (column 9 of 40 is the collar's)
    let mid = |more: f64| (at.0 + side * (11.0 + more), at.1);
    let lay = |cols: (usize, usize)| Lay {
        left,
        th,
        cols,
        ..Lay::default()
    };
    let n = ext as usize;
    for i in 0..n {
        sp.draw(arr, mid(i as f64), &lay((18, 19)));
    }
    sp.draw(arr, mid(0.0), &lay((9, 19)));
    sp.draw(arr, mid(ext), &lay((17, 40)));
}

/// A curl of wire from `a` towards `b`, `u` of it unrolled.
fn wire(arr: &mut Img<f32>, a: P2, b: P2, turns: f64, r: f64, al: f64) {
    let n = (10.0 * turns) as i64;
    for (w, col) in [(3.4, OUT), (1.6, [232.0, 176.0, 92.0])] {
        let mut was: Option<P2> = None;
        for i in 0..=n {
            let u = i as f64 / n as f64;
            let th = TAU * turns * u;
            let q = (
                lerp(a.0, b.0, u) + r * dmath::sin(th),
                lerp(a.1, b.1, u) + 0.7 * r * dmath::cos(th),
            );
            if let Some(p) = was {
                line(arr, p, q, w, col, al);
            }
            was = Some(q);
        }
    }
}

impl Act for Tuning {
    fn read(&mut self, e: &Event) {
        let v = |i: usize| [e.f(i), e.f(i + 1)];
        if e.kind == "agt_go" {
            if let Some(g) = self.all.last_mut() {
                g.end = g.end.min(e.t);
            }
            self.all.push(Go {
                t0: e.t,
                peg: None,
                cranks: Vec::new(),
                more: None,
                back: None,
                pling: None,
                end: f64::INFINITY,
            });
            return;
        }
        let Some(g) = self.all.last_mut() else { return };
        match e.kind.as_str() {
            "agt_peg" => g.peg = Some((e.t, e.f(5), e.i(8) != 0)),
            "agt_crank" => g.cranks.push((e.t, e.i(3))),
            "agt_more" => g.more = Some(e.t),
            "agt_back" => {
                g.back = Some(e.t);
                if let Some(p) = &mut g.peg {
                    p.1 = e.f(5);
                }
            }
            "agt_pling" => g.pling = Some((e.t, v(3), v(5))),
            "agt_end" => g.end = e.t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        self.beat = p.show.grid.beat;
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let g = self.now(t).filter(|g| g.on(t))?;
        if own {
            let mut b = Ball::up(pose.me_z);
            // he leans into every crank
            b.turn = -g.side() * 0.25 * g.turned(t, self.beat);
            if let Some(tm) = g.more.filter(|m| t >= *m && g.back.is_none_or(|q| t < q)) {
                // he stops dead, and looks over his shoulder
                let w = spring(t - tm, 4.0, 8.0);
                b = b.squash(1.0 + 0.14 * w, 1.0 - 0.14 * w);
                b = b.head(-g.side() * ss(0.15, 0.35, (t - tm) / self.beat));
            }
            return Some(b);
        }
        let (tp, _, hit) = g.peg?;
        if t < tp || !hit {
            return None;
        }
        let s = g.shape(t);
        let (mut sx, mut sy) = squash(s);
        let age = t - tp;
        if g.cranks.is_empty() || age < 0.5 {
            let w = spring(age, 7.0, 9.0);
            sx *= 1.0 - 0.16 * w;
            sy *= 1.0 + 0.14 * w;
        }
        // on tiptoe
        let tip = g.cranks.iter().any(|c| c.1 == 2) && g.back.is_none() && g.more.is_none();
        if tip && t - g.cranks[2].0 > 0.4 * self.beat {
            let w = dmath::sin(TAU * t / self.beat).max(0.0);
            sx *= 1.0 - 0.07 * w;
            sy *= 1.0 + 0.1 * w;
        }
        let mut b = Ball::up(pose.foe_z);
        b.near = if pose.foe_z > 0.02 { 0.6 } else { 0.0 };
        b = b.squash(sx, sy);
        if s.abs() > 0.06 {
            // (its health ring is round whatever becomes of the ball: this move draws one that fits)
            b.scale = 0.94;
        }
        if let Some((tl, ..)) = g.pling
            && t >= tl
        {
            b.turn = -g.side() * TAU * 2.0 * ((t - tl) / (FLIES * self.beat)).min(1.0);
        }
        Some(b)
    }

    fn tops(&self, t: f64) -> bool {
        self.now(t).is_some_and(|g| t < g.end + 1.5)
    }

    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some(g) = self.now(s.t) else { return };
        let t = s.t;
        let foe = 1 - s.k;
        let (c, me) = (s.foe_px(), s.me_px());
        let r = R * ppu(s.cam(), s.foe, R);
        let side = if g.peg.is_some() {
            g.side()
        } else if me.0 >= c.0 {
            1.0
        } else {
            -1.0
        };
        let inside = g.peg.is_some_and(|p| p.2 && t >= p.0) && g.pling.is_none_or(|q| t < q.0) && t < g.end;
        let turned = g.turned(t, self.beat);
        let st = &s.f.fs[foe];
        let (sx, sy) = (st.sx.unwrap_or(1.0), st.sy.unwrap_or(1.0));
        let shape = g.shape(t);
        // the ring that fits it
        if g.on(t) && st.scale < 0.95 && st.vis && g.peg.is_some_and(|p| p.2 && t >= p.0) {
            let w = lerp(RING - 2.0, THIN, shape.abs().min(1.0));
            let rr = r * st.scale;
            hp_ring(
                arr,
                c,
                (rr * sx + 0.5, rr * sy + 0.5),
                w,
                s.p.col[foe],
                s.p.hp_at(foe, s.f.t) / 100.0,
            );
            hp_number(arr, s.p, foe, s.f.t, (c.0, c.1 + rr * sy + 12.0));
        }
        if inside {
            let edge = r * st.scale * sx + if shape.abs() > 0.06 { THIN } else { RING };
            let ext = 38.0 - (edge + 14.0);
            let jig = if g.back.is_none() && g.cranks.len() == 3 {
                dmath::sin(TAU * t / self.beat)
            } else {
                0.0
            };
            peg(arr, (c.0 + side * edge, c.1 + jig), side, ext, turned, 0.0);
        } else if t < g.end && g.peg.is_none() {
            // in his hand, over his head and at it
            let u = ((t - g.t0) / self.beat).clamp(0.0, 1.0);
            let rr = s.ball_r(s.me);
            peg(
                arr,
                (me.0 - side * (rr + 14.0 + 6.0 * u), me.1 - 4.0),
                side,
                0.0,
                0.0,
                side * 0.5 * (1.0 - u),
            );
        } else if let Some((tl, ..)) = g.pling
            && t < tl + LOOKS * self.beat
        {
            // it is still in his hand, with nobody on it
            let u = (t - tl) / (LOOKS * self.beat);
            let drop = 40.0 * ss(0.75, 1.0, u) * ss(0.75, 1.0, u);
            let rr = s.ball_r(s.me);
            peg(
                arr,
                (me.0 - side * (rr + 14.0), me.1 + drop),
                side,
                0.0,
                6.0 * TAU * u * (1.0 - u),
                0.0,
            );
        } else if let Some((tp, _, false)) = g.peg
            && t < tp + 0.6
        {
            // it missed: the peg sticks in the floor and shivers
            let rr = s.ball_r(s.me);
            let th = 0.5 * spring(t - tp, 11.0, 7.0);
            peg(
                arr,
                (me.0 - side * (rr + 16.0), me.1 + 12.0),
                side,
                0.0,
                0.0,
                th - side * 0.5,
            );
        }
        if let Some((tp, _, true)) = g.peg {
            let age = t - tp;
            if (0.0..0.25).contains(&age) {
                star(
                    arr,
                    (c.0 + side * 28.0, c.1),
                    12.0,
                    34.0,
                    6,
                    age / 0.25,
                    77,
                    [240.0, 246.0, 255.0],
                );
            }
        }
        // the words, under it
        let foot = px(s.cam(), s.foe, 0.0);
        for &(tc, i) in &g.cranks {
            let age = t - tc;
            if !(0.0..0.8).contains(&age) || i > 2 || g.cranks.iter().any(|c| c.0 > tc && c.0 <= t) {
                continue;
            }
            let k = pop(age / 0.14);
            let a = 1.0 - ss(0.66, 0.8, age);
            let (txt, kx, ky, col) = [
                ("SHARP", 2.0, 4.0, YELLOW),
                ("FLAT", 5.0, 2.0, YELLOW),
                ("OK", 3.0, 3.0, GREEN),
            ][i as usize];
            word(arr, txt, (foot.0, foot.1 + 40.0), kx * k, ky * k, col, a);
        }
        if let Some(tm) = g.more
            && inside
        {
            // what he looks at, and what the enemy thinks of it
            let age = (t - tm) / self.beat;
            let edge = r * st.scale * sx + RING;
            gleam(arr, (c.0 + side * (edge + 34.0), c.1 - 8.0), 30.0, (age - 0.25) / 0.7);
            startle(arr, c, r * sy + RING, (age - 0.5) / 0.9);
        }
        if let Some((tl, from, _)) = g.pling {
            let age = t - tl;
            let at = px(s.cam(), from, R);
            if (0.0..0.7).contains(&age) {
                let u = age / 0.7;
                let a = 1.0 - ss(0.75, 1.0, u);
                for i in 0..3 {
                    let far = 26.0 + 34.0 * u + 10.0 * f64::from(i);
                    let th = -PI / 2.0 + (f64::from(i) - 1.0) * 1.1 + 0.5 * rnd(3, i as u64);
                    wire(
                        arr,
                        at,
                        polar(at, th, far),
                        2.0 + f64::from(i),
                        9.0 * (1.0 - 0.6 * u),
                        a,
                    );
                }
                let k = pop(age / 0.14);
                word(
                    arr,
                    "PLING",
                    (at.0, px(s.cam(), from, 0.0).1 + 34.0),
                    2.0 * k,
                    3.0 * k,
                    YELLOW,
                    a,
                );
            }
            if (0.0..FLIES * self.beat).contains(&age) {
                // what is left of the string goes with it
                let was = s.p.run.p(s.p.sim_i(t - 0.09), foe);
                let q = px(s.cam(), was, R + s.foe_z);
                wire(arr, c, (2.2 * q.0 - 1.2 * c.0, 2.2 * q.1 - 1.2 * c.1), 3.0, 5.0, 0.95);
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "agt_peg" if e.i(8) != 0 => Some(2.0),
            "agt_pling" => Some(5.0),
            _ => None,
        }
    }
}
