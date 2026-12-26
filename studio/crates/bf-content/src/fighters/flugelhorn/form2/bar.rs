//! LAMP, the standard attack: what flies and bursts where the moth's head meets the glass, the dust it leaves in the air and on
//! the floor, the hug and the POP, the clap from below.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Scene, does, is};
use super::body::heading;
use super::draw::{dust_ring, puff};
use super::kit::{
    DUST, GLOW, INK, P2, Pix, SAGE, SPOT, Sheet, W2, WHITE, burst, deep, dist, lerp_p, line, mix, px, rnd, specks, ss,
};
use super::moth::{Paint, Wings, hug};

/// How long a print of dust stays on the floor (seconds).
const PRINT: f64 = 7.0;

#[derive(Clone, Copy, Debug)]
struct Bonk {
    t: f64,
    at: W2,
    u: W2,
    big: i64,
    rung: usize,
}

/// What happens in the bars.
#[derive(Clone, Debug, Default)]
pub(super) struct Bars {
    bonks: Vec<Bonk>,
    slaps: Vec<(f64, W2, i64)>,
    /// The hugs: from when to when.
    hugs: Vec<(f64, f64)>,
    pops: Vec<(f64, W2, W2)>,
    claps: Vec<(f64, W2, bool)>,
    slams: Vec<(f64, W2)>,
    posts: Vec<(f64, W2)>,
}

mod kind {
    pub(super) const PRINTS: u32 = 0;
    pub(super) const TRAIL: u32 = 1;
    pub(super) const HITS: u32 = 2;
    pub(super) const FLOOR: u32 = 3;
}

impl Bars {
    fn hugged(&self, t: f64) -> Option<(f64, f64)> {
        self.hugs.iter().copied().find(|q| (q.0..q.1).contains(&t))
    }
}

impl Act for Bars {
    fn read(&mut self, e: &Event) {
        let at = || [e.f(3), e.f(4)];
        match e.kind.as_str() {
            "fh_bonk" => self.bonks.push(Bonk {
                t: e.t,
                at: at(),
                u: [e.f(5), e.f(6)],
                big: e.i(7),
                rung: e.i(8).clamp(1, 3) as usize,
            }),
            "fh_slap" => self.slaps.push((e.t, at(), e.i(5))),
            "fh_hug" => self.hugs.push((e.t, e.f(3))),
            "fh_pop" => self.pops.push((e.t, at(), [e.f(5), e.f(6)])),
            "fh_off" => {
                if let Some(h) = self.hugs.last_mut().filter(|h| h.1 > e.t) {
                    h.1 = e.t;
                }
            }
            "fh_clap" => self.claps.push((e.t, at(), e.i(5) == 1)),
            "fh_slam" => self.slams.push((e.t, at())),
            "fh_post" => self.posts.push((e.t, at())),
            _ => {}
        }
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let t = s.t;
        let mut all = Vec::new();
        if self.bonks.iter().any(|b| b.big > 0 && t > b.t && t < b.t + PRINT) {
            all.push((f64::MAX, kind::PRINTS));
        }
        if self.slams.iter().any(|q| t > q.0 && t < q.0 + 0.5) {
            all.push((f64::MAX, kind::FLOOR));
        }
        if matches!(s.pose.does, does::FLIES | does::LAPS | does::POST) {
            all.push((deep(s.cam(), s.me, R + s.me_z) + 0.08, kind::TRAIL));
        }
        all.push((f64::MIN, kind::HITS));
        all
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Pix) {
        let t = s.t;
        match layer {
            kind::PRINTS => {
                for b in self.bonks.iter().filter(|b| b.big > 0) {
                    let age = t - b.t;
                    if (0.0..PRINT).contains(&age) {
                        print(s, arr, b, 0.85 * (1.0 - ss(0.5 * PRINT, PRINT, age)));
                    }
                }
            }
            kind::FLOOR => {
                for (i, &(t0, at)) in self.slams.iter().enumerate() {
                    dust_ring(arr, s.cam(), at, t - t0, 0.45, 8, 1.0, 40 + i as u64);
                }
            }
            kind::TRAIL => trail(s, arr),
            _ => self.hits(s, arr),
        }
    }

    fn tops(&self, t: f64) -> bool {
        self.hugged(t).is_some() || self.claps.iter().any(|q| t > q.0 - 0.1 && t < q.0 + 0.26)
    }

    /// The wings that shut round the lamp lie over its health ring.
    fn top(&self, s: &Scene<'_>, arr: &mut Pix) {
        let t = s.t;
        let (c, r) = (s.foe_px(), 1.42 * s.ball_r(s.foe));
        if let Some((t0, t1)) = self.hugged(t) {
            let me = s.me_px();
            let from = dmath::atan2(me.1 - c.1, me.0 - c.0);
            let u = ((t - t0) / 0.1).min(1.0);
            let x = (t - t0) / (t1 - t0);
            // it squeezes, twice as fast every time
            let squeeze = (0.5 - 0.5 * dmath::cos(TAU * (1.0 + 2.0 * x) * 2.0 * x)) * x;
            if x > 0.15 {
                light_out(arr, c, r, x, t);
            }
            hug(arr, c, r, from, 1.0 - (1.0 - u) * (1.0 - u), GLOW[3], squeeze, s.pale);
        }
        for &(t0, ..) in &self.claps {
            let age = t - t0;
            if (-0.1..0.26).contains(&age) {
                let u = if age < 0.0 {
                    1.0 + age / 0.1
                } else {
                    1.0 - ss(0.1, 0.26, age)
                };
                // up from the floor, from both sides
                hug(
                    arr,
                    (c.0, c.1 + 0.9 * r * (1.0 - u)),
                    r,
                    dmath::PI / 2.0,
                    u * u,
                    SPOT,
                    0.0,
                    s.pale,
                );
            }
        }
    }

    fn hides_hp(&self, t: f64, own: bool) -> bool {
        !own && self.hugs.iter().any(|h| t > h.0 + 0.06 && t < h.1)
    }
}

impl Bars {
    fn hits(&self, s: &Scene<'_>, arr: &mut Pix) {
        let t = s.t;
        for (i, b) in self.bonks.iter().enumerate() {
            let age = t - b.t;
            if !(0.0..0.7).contains(&age) {
                continue;
            }
            let r = s.ball_r(b.at);
            let c = px(s.cam(), b.at, R);
            let q = px(s.cam(), [b.at[0] + 0.6 * b.u[0], b.at[1] + 0.6 * b.u[1]], R);
            let (dx, dy) = (q.0 - c.0, q.1 - c.1);
            let l = dist(q, c).max(1.0);
            // where the head is on the glass
            let hit = (c.0 - r * dx / l, c.1 - r * dy / l);
            let big = if b.big == 0 { 0.62 } else { 1.0 };
            if age < 0.1 {
                let k = 0.75 + 0.25 * (age / 0.05).min(1.0);
                burst(arr, hit, 21.0 * big * k, 8, 0.3 + i as f64, GLOW[b.rung]);
            }
            let n = if b.big == 0 { 12 } else { 30 };
            specks(
                arr,
                hit,
                age,
                0.7,
                n,
                72.0 * big,
                i as u64 + 3,
                &[DUST, SPOT, SAGE[1], WHITE],
            );
            if b.big > 0 && age < 0.24 {
                ring_of(arr, hit, 24.0 + 170.0 * age, 1.0 - age / 0.24, GLOW[b.rung]);
            }
        }
        for (i, &(t0, at, n)) in self.slaps.iter().enumerate() {
            let age = t - t0;
            if (0.0..0.45).contains(&age) {
                let c = px(s.cam(), at, R);
                let r = s.ball_r(at);
                let me = px(s.cam(), s.was(s.k, t0), R + 0.35);
                let l = dist(me, c).max(1.0);
                let p = (c.0 + r * (me.0 - c.0) / l, c.1 + r * (me.1 - c.1) / l);
                if age < 0.09 {
                    burst(arr, p, 11.0 + 2.0 * n as f64, 6, 0.7 * n as f64, SAGE[1]);
                }
                specks(arr, p, age, 0.45, 10, 38.0, 60 + i as u64, &[DUST, SAGE[1], WHITE]);
            }
        }
        for (i, &(t0, at, u)) in self.pops.iter().enumerate() {
            let age = t - t0;
            if (0.0..0.8).contains(&age) {
                pop(s, arr, at, u, age, i as u64);
            }
        }
        for (i, &(t0, at, hit)) in self.claps.iter().enumerate() {
            let age = t - t0;
            if hit && (0.0..0.5).contains(&age) {
                let c = px(s.cam(), at, R + 0.9);
                if age < 0.09 {
                    burst(arr, c, 19.0, 8, 0.2, SPOT);
                }
                specks(arr, c, age, 0.5, 16, 55.0, 90 + i as u64, &[DUST, SPOT, SAGE[1]]);
            }
        }
        for (i, &(t0, at)) in self.posts.iter().enumerate() {
            let age = t - t0;
            let c = px(s.cam(), at, 1.0);
            if (0.0..0.09).contains(&age) {
                burst(arr, c, 19.0, 8, 0.5, GLOW[2]);
            }
            specks(arr, c, age, 0.6, 20, 55.0, 120 + i as u64, &[DUST, SPOT, SAGE[1]]);
        }
        // whoever flies draws a line behind it
        if s.pose.foe_is == is::FLIES && s.f.fs[1 - s.k].vis {
            for i in 1..7 {
                let ago = 0.022 * f64::from(i);
                let q = px(s.cam(), s.was(1 - s.k, t - ago), R + s.foe_z);
                let c = s.foe_px();
                if dist(q, c) > 14.0 {
                    let w = 3 - i / 3;
                    for y in 0..i64::from(w) {
                        for x in 0..i64::from(w) {
                            super::kit::put(arr, q.0 as i64 + x, q.1 as i64 + y, WHITE, 0.8);
                        }
                    }
                }
            }
        }
    }
}

/// A thin hard ring, `a` strong.
fn ring_of(arr: &mut Pix, c: P2, r: f64, a: f64, col: V3) {
    let n = 40;
    for i in 0..n {
        let q = |i: i32| {
            let g = TAU * f64::from(i) / f64::from(n);
            (c.0 + r * dmath::cos(g), c.1 + 0.82 * r * dmath::sin(g))
        };
        // (it breaks up as it goes)
        if rnd(i as u64, 9) < a + 0.2 {
            line(arr, q(i), q(i + 1), 1.0 + 2.6 * a, mix(col, WHITE, 0.4), 1.0);
        }
    }
}

/// Light that comes out between the wings: hard beams, more of them the longer it holds on.
fn light_out(arr: &mut Pix, c: P2, r: f64, x: f64, t: f64) {
    let n = 4 + (6.0 * x) as i32;
    for i in 0..n {
        let a = TAU * f64::from(i) / f64::from(n) + 0.4 * t;
        let w = 0.05 + 0.07 * x;
        let far = r * (1.7 + 1.0 * x + 0.3 * rnd(i as u64, 4));
        let p = |q: f64, a: f64| (c.0 + q * dmath::cos(a), c.1 + q * dmath::sin(a));
        let tri = [
            p(0.8 * r, a - 0.5 * w),
            p(far, a - w),
            p(far, a + w),
            p(0.8 * r, a + 0.5 * w),
        ];
        super::kit::edge(arr, &tri, 2.0, INK, 1.0);
        super::kit::fill(arr, &tri, GLOW[3], 1.0);
    }
}

/// POP: the bulb goes. Shards of thin glass, sparks, soot.
fn pop(s: &Scene<'_>, arr: &mut Pix, at: W2, _u: W2, age: f64, seed: u64) {
    let c = px(s.cam(), at, R);
    if age < 0.13 {
        let k = 0.7 + 0.3 * (age / 0.05).min(1.0);
        burst(arr, c, 62.0 * k, 12, 0.2, GLOW[2]);
        burst(arr, c, 40.0 * k, 12, 0.46, GLOW[3]);
    }
    if age < 0.3 {
        ring_of(arr, c, 40.0 + 300.0 * age, 1.0 - age / 0.3, GLOW[2]);
    }
    // soot
    for i in 0..7 {
        let a = TAU * f64::from(i) / 7.0 + 0.4;
        let v = (age / 0.8).min(1.0);
        let far = 20.0 + 44.0 * (1.0 - (1.0 - v) * (1.0 - v));
        let q = (c.0 + far * dmath::cos(a), c.1 + 0.8 * far * dmath::sin(a) - 16.0 * v);
        if age > 0.08 {
            puff(arr, q, 9.0 * (1.0 - v), [150.0, 142.0, 168.0], 1.0);
        }
    }
    // glass
    for i in 0..14_u64 {
        let a = TAU * (i as f64 + rnd(seed + i, 1)) / 14.0;
        let v = 120.0 + 150.0 * rnd(seed + i, 2);
        let q = (
            c.0 + v * age * dmath::cos(a),
            c.1 + 0.8 * v * age * dmath::sin(a) - 60.0 * age + 240.0 * age * age,
        );
        let g = 14.0 * age * (rnd(seed + i, 3) - 0.5) + a;
        let m = 6.0 * (1.0 - age / 0.8) + 1.5;
        let tri: Vec<P2> = [(0.0, 1.0), (2.2, 0.8), (4.0, 0.7)]
            .iter()
            .map(|&(d, l)| (q.0 + m * l * dmath::cos(g + d), q.1 + m * l * dmath::sin(g + d)))
            .collect();
        super::kit::edge(arr, &tri, 2.0, INK, 1.0);
        super::kit::fill(arr, &tri, if i % 3 == 0 { WHITE } else { [214.0, 236.0, 250.0] }, 1.0);
    }
}

/// The dust it leaves in the air behind it.
fn trail(s: &Scene<'_>, arr: &mut Pix) {
    let n = if s.pose.does == does::LAPS { 26 } else { 14 };
    for i in 1..n {
        let ago = 0.02 * f64::from(i);
        let t = s.t - ago;
        if t < s.pose.since - 0.05 {
            break;
        }
        let q = px(s.cam(), s.was(s.k, t), R + s.me_z);
        let j = (t * 50.0).floor() as i64 as u64;
        let q = (
            q.0 + 9.0 * (rnd(j, 5) - 0.5),
            q.1 + 9.0 * (rnd(j, 6) - 0.5) + 10.0 * ago,
        );
        let k = if i < n / 3 {
            3
        } else if i < 2 * n / 3 {
            2
        } else {
            1
        };
        let (x, y) = (q.0.round() as i64, q.1.round() as i64);
        for yy in y - 1..=y + k {
            for xx in x - 1..=x + k {
                super::kit::put(arr, xx, yy, INK, 1.0);
            }
        }
        for yy in y..y + k {
            for xx in x..x + k {
                super::kit::put(arr, xx, yy, if j.is_multiple_of(3) { SPOT } else { DUST }, 1.0);
            }
        }
    }
}

/// What a moth leaves on whatever it hits: its own print in dust, here on the floor under the blow.
fn print(s: &Scene<'_>, arr: &mut Pix, b: &Bonk, a: f64) {
    let c = px(s.cam(), b.at, 0.0);
    let q = px(s.cam(), [b.at[0] + b.u[0], b.at[1] + b.u[1]], 0.0);
    let pale = s.p.pale_floor();
    let c = lerp_p(c, q, -0.35);
    let col = if pale {
        mix(SAGE[2], INK, 0.12)
    } else {
        [226.0, 236.0, 164.0]
    };
    let paint = Paint {
        wing: [col, mix(col, WHITE, 0.2), mix(col, INK, 0.14)],
        edge: mix(col, INK, 0.24),
        spot: mix(col, WHITE, 0.45),
        pupil: mix(col, INK, 0.3),
    };
    let k = if b.big == 2 { 0.36 } else { 0.46 };
    let mut sh = Sheet::new(c, 44.0);
    let w = Wings {
        c,
        k,
        rot: heading((q.0 - c.0, q.1 - c.1)),
        open: [1.0; 2],
        fwd: 0.0,
        lag: (0.0, 0.0),
    };
    for side in 0..2 {
        w.draw(&mut sh, side, &paint, 0);
    }

    sh.oval(c, 5.0, 8.0, col);
    sh.lay(arr, 0.7 * a);
}
