//! GUARD OF HONOR: a carpet down the whole length of the ring, six guards in bearskins who hop in two by two and make an arch of
//! their trumpets, and the enemy hauled up through it. The first pair bats it, the second pair bats it, the third stands to
//! attention. At the top waits the biggest glove of all. The last guard is a beat late.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Glove, Hands, Pose, Scene, Solids, doing, way, world};
use super::kit::{W2, dust_ring, lerp, lerp2, oval, pop, px, ss};
use super::mesh::{Mesh, lerp as lerp3, mul};
use super::rugs::{HALF, THICK, burst, notes};
use super::solid::{self, Guardsman};
use super::tints::*;
use super::weave::{Strip, tongue};

/// Beats (the engine's).
const KICK: f64 = 1.0;
const BOWLED: f64 = 2.0;
const PAIRS: [f64; 3] = [2.0, 2.5, 3.0];
const ARCH: f64 = 3.4;
const HAUL: f64 = 4.0;
const PASS: [f64; 3] = [4.5, 5.0, 5.5];
const TOP: f64 = 6.0;
const TAAA: f64 = 7.0;
const ROPES: f64 = 7.75;
const LATE: f64 = 8.5;
const END: f64 = 9.0;
/// How far in front of the herald the enemy comes to rest.
const FRONT: f64 = 1.5;
/// Beats a guard takes to hop in, and out.
const HOP: f64 = 0.5;
/// How big a guard is, and how far beside the avenue's middle it stands (nearer where the ring is narrow).
const TALL: f64 = 0.86;
const BESIDE: f64 = 1.42;
/// The big glove at its biggest.
const BIG: f64 = 0.62;

const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// The ring's place `x` to the right and `y` down as the picture has it.
fn seen(x: f64, y: f64) -> W2 {
    [S2 * (x + y), S2 * (y - x)]
}

/// One of them.
#[derive(Clone, Debug, Default)]
struct Parade {
    t0: f64,
    /// Where the avenue was at first, and where it lies; its ends up and down the picture.
    x0: f64,
    x: f64,
    top: f64,
    low: f64,
    bowl: Option<(f64, W2)>,
    pairs: Vec<(f64, bool, W2)>,
    taaa: Option<(f64, W2, bool)>,
    slam: Option<(f64, W2)>,
    late: Option<f64>,
    end: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Guard {
    all: Vec<Parade>,
    beat: f64,
}

impl Parade {
    fn across(&self, b: f64) -> f64 {
        lerp(self.x0, self.x, ss(0.0, KICK, b))
    }

    /// Where the pair `i` stands, up and down: where the enemy passes it on the beat.
    fn row(&self, i: usize) -> f64 {
        let up = self.top + FRONT;
        self.low + (up - self.low) * (PASS[i] - HAUL) / (TOP - HAUL)
    }

    /// Where the enemy is on its way up, up and down.
    fn rides(&self, b: f64) -> f64 {
        let up = self.top + FRONT;
        self.low + (up - self.low) * ((b - HAUL) / (TOP - HAUL)).clamp(0.0, 1.0)
    }

    /// The carpet on the floor: from the herald's feet to where its roll is.
    fn lies(&self, b: f64, out: f64) -> Option<Strip> {
        if b < KICK || (HAUL..TAAA + 0.5).contains(&b) && self.bowl.is_some() {
            return None;
        }
        let near = self.top + 0.72;
        let far = if b < HAUL || self.bowl.is_none() {
            lerp(near, self.low + 0.5, ((b - KICK) / (BOWLED - KICK)).clamp(0.0, 1.0))
        } else {
            self.rides(TOP) + 0.8
        };
        let s = Strip::new([seen(self.x, near), seen(self.x, far)], HALF);
        let l = s.len();
        (l * (1.0 - out) > 0.05).then(|| s.cut(0.0, l * (1.0 - out)))
    }
}

impl Guard {
    fn on(&self, t: f64) -> Option<(&Parade, f64, f64)> {
        let r = self.all.iter().rev().find(|r| t >= r.t0)?;
        let b = (t - r.t0) / self.beat;
        // how long it has been over, in beats
        let over = r.end.map_or((b - END).max(0.0), |e| ((t - e) / self.beat).max(0.0));
        (over < 1.2).then_some((r, b, over))
    }

    /// Guard `j` of the pair `i` (-1 left, 1 right).
    fn guard(r: &Parade, b: f64, over: f64, i: usize, side: f64) -> Option<Guardsman> {
        let come = PAIRS[i] - HOP;
        // (they go in the order they came)
        let leave = over - 0.12 * i as f64;
        if b < come || leave > HOP {
            return None;
        }
        let y = r.row(i);
        let room = 3.75 - y.abs() - 0.12;
        let x = (r.x + side * BESIDE).clamp(-room, room);
        let u = ((b - come) / HOP).clamp(0.0, 1.0);
        let v = (leave / HOP).clamp(0.0, 1.0);
        let away = 1.5 * (1.0 - u) + 1.5 * v;
        let mut hop = 1.1 * 4.0 * (u * (1.0 - u) + v * (1.0 - v));
        let k = TALL * lerp(0.4, 1.0, ss(0.0, 0.5, u)) * lerp(1.0, 0.4, ss(0.5, 1.0, v));
        // the trumpet: upright; the arch; down on whoever comes by; to attention
        let arch = ss(ARCH - 0.25, ARCH, b);
        let mut pitch = lerp(1.35, 0.92, arch);
        let mut hat = 0.0;
        let bat = |at: f64| -> f64 { ss(at - 0.16, at, b) * (1.0 - ss(at + 0.1, at + 0.4, b)) };
        if i < 2 {
            let wind = ss(PASS[i] - 0.4, PASS[i] - 0.18, b) * (1.0 - ss(PASS[i] - 0.16, PASS[i], b));
            pitch += 0.4 * wind;
            pitch = lerp(pitch, -0.12, bat(PASS[i]));
        } else {
            // the third pair stands up straight, and lifts its hats
            let still = ss(PASS[2] - 0.55, PASS[2] - 0.35, b) * (1.0 - ss(PASS[2] + 0.5, PASS[2] + 0.8, b));
            pitch = lerp(pitch, 1.52, still);
            hat += 0.34 * still;
        }
        // everybody looks up when the big one lands: the hats jump
        let age = b - TAAA - 0.12 * (2 - i) as f64;
        if (0.0..0.8).contains(&age) {
            hat += 0.85 * 4.0 * (age / 0.8) * (1.0 - age / 0.8);
            hop += 0.12 * dmath::sin(PI * age / 0.8);
        }
        // when they land in the ring, too
        let age = b - PAIRS[i];
        if (0.0..0.4).contains(&age) {
            hat += 0.24 * 4.0 * (age / 0.4) * (1.0 - age / 0.4);
        }
        if i == 2 && side > 0.0 {
            // the last one: at nothing, a beat late; its hat comes down over its eyes
            let wind = ss(LATE - 0.5, LATE - 0.2, b) * (1.0 - ss(LATE - 0.16, LATE, b));
            pitch = lerp(
                pitch + 0.5 * wind,
                -0.35,
                ss(LATE - 0.16, LATE, b) * (1.0 - ss(LATE + 0.3, LATE + 0.5, b)),
            );
            hat -= 0.16 * ss(LATE, LATE + 0.08, b);
        }
        Some(Guardsman {
            at: world(seen(x + side * away, y), 0.0),
            face: [-side, 0.0, 0.0],
            hop,
            pitch,
            hat,
            k,
        })
    }
}

impl Act for Guard {
    fn read(&mut self, e: &Event) {
        let at = |i: usize| [e.f(i), e.f(i + 1)];
        if e.kind == "tpb_start" {
            self.all.push(Parade {
                t0: e.f(3),
                x0: e.f(4),
                x: e.f(4),
                top: e.f(5),
                low: e.f(6),
                ..Parade::default()
            });
            return;
        }
        let Some(r) = self.all.last_mut() else { return };
        match e.kind.as_str() {
            "tpb_kick" => {
                // (its two ends go with where it lies)
                let d = r.x0.abs() - e.f(5).abs();
                r.x = e.f(5);
                r.top -= d;
                r.low += d;
            }
            "tpb_bowl" => r.bowl = Some((e.t, at(3))),
            "tpb_pair" => r.pairs.push((e.t, e.i(4) == 1, at(5))),
            "tpb_taaa" => r.taaa = Some((e.t, at(3), e.i(5) == 1)),
            "tpb_slam" => r.slam = Some((e.t, at(3))),
            "tpb_late" => r.late = Some(e.t),
            "tpb_end" => r.end = Some(e.t),
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        self.beat = p.show.grid.beat;
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, q: &Pose) -> Option<Ball> {
        let (r, b, _) = self.on(t)?;
        if own {
            if q.mode != doing::GUARD {
                return None;
            }
            let mut a = Ball::up(q.me_z);
            let land = b - 0.85 * KICK;
            if (0.0..0.6).contains(&land) {
                let w = dmath::exp(-7.0 * land) * dmath::cos(18.0 * land);
                a = a.squash(1.0 + 0.16 * w, 1.0 - 0.16 * w);
            }
            if (HAUL..TOP).contains(&b) {
                // hand over hand
                let w = dmath::sin(TAU * (b - HAUL)).abs();
                a = a.squash(1.0 + 0.06 * w, 1.0 - 0.1 * w);
                a.turn = -0.16 * dmath::sin(TAU * (b - HAUL));
            }
            let wind = ss(TOP + 0.1, TOP + 0.7, b) * (1.0 - ss(TAAA - 0.1, TAAA, b));
            a = a.squash(1.0 + 0.12 * wind, 1.0 - 0.16 * wind);
            let age = b - TAAA;
            if (0.0..0.8).contains(&age) {
                let w = dmath::exp(-5.0 * age) * dmath::cos(14.0 * age);
                a = a.squash(1.0 - 0.14 * w, 1.0 + 0.16 * w);
            }
            return Some(a);
        }
        let mut a = Ball::up(q.foe_z);
        match q.does {
            6 => {
                // the roll goes ahead with it on top
                let u = r.bowl.map_or(1.0, |w| ((t - w.0) / 0.24).clamp(0.0, 1.0));
                a.lift += 0.5 * u + 0.08 * dmath::sin(30.0 * t).abs();
                a.turn = 0.3 * dmath::sin(17.0 * t);
                if b > BOWLED {
                    let v = ((b - BOWLED) / 0.5).min(1.0);
                    a.lift *= 1.0 - v * v;
                    a.turn *= 1.0 - v;
                }
            }
            7 => {
                a.lift += 0.1;
                for (i, h) in r.pairs.iter().enumerate() {
                    let age = t - h.0;
                    if h.1 && (0.0..0.45).contains(&age) {
                        // from both sides at once
                        let w = dmath::exp(-8.0 * age) * dmath::cos(24.0 * age);
                        a = a.squash(1.0 - 0.3 * w, 1.0 + 0.26 * w);
                        a.lift += 0.34 * dmath::sin(PI * age / 0.45);
                        let way = if i % 2 == 0 { 1.0 } else { -1.0 };
                        a.turn += way * TAU * ss(0.0, 0.45, age);
                    }
                }
                if b > TOP {
                    // it knows
                    let k = ss(TOP + 0.2, TAAA, b);
                    a = a.squash(1.0 - 0.05 * k, 1.0 + 0.03 * k);
                    a.turn += 0.09 * k * dmath::sin(52.0 * t);
                }
            }
            2 if b >= TAAA => {
                let age = (b - TAAA) / (ROPES - TAAA);
                a = a.squash(1.0 - 0.14 * (1.0 - age), 1.0 + 0.2 * (1.0 - age));
                a.turn = 2.0 * TAU * age;
            }
            _ => {
                let (s, _) = r.slam?;
                let age = t - s;
                if !(0.0..0.5).contains(&age) {
                    return None;
                }
                let w = dmath::exp(-8.0 * age) * dmath::cos(TAU * 4.0 * age);
                a = a.squash(1.0 + 0.3 * w, 1.0 - 0.3 * w);
            }
        }
        a.near = if a.lift > 0.02 { 0.6 } else { 0.0 };
        Some(a)
    }

    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        let (r, b, over) = self.on(s.t)?;
        if over > 0.0 {
            return None;
        }
        let side = |a: f64, y: f64, h: f64| world([s.me[0] + S2 * (a + y), s.me[1] + S2 * (y - a)], h + s.me_z);
        if b < KICK + 0.6 {
            // the kick
            let out = ss(0.55, 0.8, b) * (1.0 - ss(KICK + 0.3, KICK + 0.6, b));
            if out <= 0.0 {
                return None;
            }
            let u = ss(KICK - 0.18, KICK, b) * (1.0 - ss(KICK + 0.15, KICK + 0.5, b));
            return Some(Hands {
                gloves: vec![Glove {
                    at: lerp3(side(0.5, 0.0, 0.8), side(0.1, 0.72, 0.5), u),
                    root: side(0.3, 0.2, 0.7),
                    r: 0.3 * out,
                    holds: None,
                }],
                away: 0.6 * out,
            });
        }
        r.bowl?;
        if (HAUL - 0.6..TOP).contains(&b) {
            let out = ss(HAUL - 0.6, HAUL - 0.3, b) * (1.0 - ss(TOP - 0.15, TOP, b));
            let gloves = [0.0, 1.0]
                .into_iter()
                .map(|i| {
                    // one draws while the other reaches
                    let ph = (2.0 * (b - HAUL).max(0.0) * 0.5 + 0.5 * i).fract();
                    let far = if ph < 0.35 {
                        ss(0.0, 0.35, ph)
                    } else {
                        1.0 - (ph - 0.35) / 0.65
                    };
                    let x = if i > 0.5 { 0.3 } else { -0.3 };
                    let far = if b < HAUL { 0.7 } else { far };
                    Glove {
                        at: side(x, 0.55 + 0.75 * far, 0.42),
                        root: side(1.2 * x, 0.25, 0.7),
                        r: 0.27 * out,
                        holds: Some([1.0, 0.0, 0.0]),
                    }
                })
                .collect();
            return Some(Hands { gloves, away: out });
        }
        if (TOP - 0.1..TAAA + 1.0).contains(&b) {
            // here it comes. It gets bigger, and bigger
            let grow = 0.5 * pop((b - TOP + 0.1) / 0.3)
                + 0.25 * pop((b - TOP - 0.3) / 0.25)
                + 0.25 * pop((b - TOP - 0.6) / 0.25);
            let home = 1.0 - ss(TAAA + 0.5, TAAA + 1.0, b);
            let wait = [0.02 * dmath::sin(61.0 * s.t), 0.02 * dmath::sin(47.0 * s.t)];
            let back = side(wait[0], -0.2 + wait[1], 2.35);
            let hit = side(0.0, FRONT - R - 0.32, 0.86);
            let after = side(0.0, FRONT + 0.25, 0.7);
            let u = ss(TAAA - 0.14, TAAA, b);
            let mut at = lerp3(back, hit, u * u);
            at = lerp3(at, after, ss(TAAA, TAAA + 0.16, b));
            let root = side(0.0, 0.1, 1.05);
            at = lerp3(root, at, home);
            return Some(Hands {
                gloves: vec![Glove {
                    at,
                    root,
                    r: BIG * grow * lerp(0.3, 1.0, home),
                    holds: None,
                }],
                away: 1.0 - ss(TAAA + 0.6, TAAA + 1.0, b),
            });
        }
        None
    }

    fn paint(&self, _p: &PictureCtx, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let t = c.t;
        let Some((r, b, over)) = self.on(t) else { return };
        if b < KICK + 0.4 {
            // the avenue to come
            let k = ss(0.0, 0.25, b) * (1.0 - ss(KICK, KICK + 0.4, b));
            let at = seen(r.across(b), r.top + 0.8);
            tongue(
                at,
                [S2, S2],
                HALF,
                (r.low - r.top - 0.6) * ss(0.0, 0.8, b),
                k,
                t,
                col,
                ic,
                c,
            );
        }
        if let Some(s) = r.lies(b, ss(0.1, 1.0, over)) {
            s.paint(col, ic, c);
        }
    }

    fn under(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (s.cam(), s.t);
        let Some((r, b, over)) = self.on(t) else { return };
        if over <= 0.0 {
            for (i, pair) in PAIRS.into_iter().enumerate() {
                let age = (b - pair) * self.beat;
                if (0.0..0.4).contains(&age) {
                    for side in [-1.0, 1.0] {
                        if let Some(g) = Self::guard(r, pair, 0.0, i, side) {
                            let q = [S2 * (g.at[0] + g.at[2]), S2 * (g.at[2] - g.at[0])];
                            dust_ring(arr, cam, q, age, 0.4, 7, 0.7, 60 + i as u64);
                        }
                    }
                }
            }
        }
        let age = (b - 0.7) * self.beat;
        if (0.0..0.45).contains(&age) {
            dust_ring(arr, cam, seen(r.x, r.top + 1.0), age, 0.45, 12, 1.0, 51);
        }
        if let Some((h, at)) = r.slam {
            dust_ring(arr, cam, at, t - h, 0.5, 14, 1.4, 52);
        }
        if let Some((h, at, true)) = r.taaa {
            dust_ring(arr, cam, at, t - h, 0.5, 14, 1.5, 53);
        }
        // (a guard has a shadow)
        for i in 0..3 {
            for side in [-1.0, 1.0] {
                if let Some(g) = Self::guard(r, b, over, i, side) {
                    let (c, _) = s.see([g.at[0] + 0.1, 0.0, g.at[2]]);
                    let k = g.k * s.unit(g.at);
                    super::kit::shadow(arr, (c.0 + 2.0, c.1 + 1.0), 0.42 * k, 0.26 * k, 0.55);
                }
            }
        }
    }

    fn solids(&self, s: &Scene<'_>, out: &mut Solids<'_>) {
        let t = s.t;
        let Some((r, b, over)) = self.on(t) else { return };
        for i in 0..3 {
            for side in [-1.0, 1.0] {
                if let Some(g) = Self::guard(r, b, over, i, side) {
                    let mut m = Mesh::new();
                    solid::guardsman(&mut m, &g);
                    out.put(&m);
                }
            }
        }
        let axis = way([S2, -S2]);
        if b < BOWLED + 0.3 && over <= 0.0 {
            // the roll: it falls at the herald's feet, is kicked, and runs
            let x = r.across(b);
            let fall = ((b - 0.4) / 0.3).clamp(0.0, 1.0);
            if fall > 0.0 {
                let y0 = r.top + 1.0;
                let u = ((b - KICK) / (BOWLED - KICK)).clamp(0.0, 1.0);
                let y = lerp(y0, r.low + 0.5, u);
                let r0 = THICK * 1.25 * (1.0 - 0.7 * u) * (1.0 - ss(BOWLED, BOWLED + 0.3, b));
                let h = 2.4 * (1.0 - fall * fall)
                    + 0.12 * dmath::exp(-6.0 * (b - 0.7).max(0.0)) * dmath::sin(12.0 * (b - 0.7).max(0.0)).abs();
                if r0 > 0.04 {
                    let mut m = Mesh::new();
                    solid::roll(&mut m, world(seen(x, y), r0 + h), axis, r0, HALF, -(y - y0) / 0.4);
                    out.put(&m);
                }
            }
        }
        if over > 0.1 && over < 1.0 {
            // it winds itself up again
            if let Some(q) = r.lies(b, ss(0.1, 1.0, over)) {
                let (at, _) = q.at(q.len());
                let r0 = 0.1 + 0.2 * over;
                let mut m = Mesh::new();
                solid::roll(&mut m, world(at, r0), axis, r0, HALF, 9.0 * over);
                out.put(&m);
            }
        }
        if (HAUL..TAAA + 0.5).contains(&b) && r.bowl.is_some() {
            // pulled in: flat under the enemy, and in folds at the herald's feet
            let end = r.rides(b) + 0.85;
            let near = r.top + 0.72;
            let l = end - near;
            let u = ((b - HAUL) / (TOP - HAUL)).clamp(0.0, 1.0);
            let ph = lerp(0.0, 3.0, u);
            let flat = 1.0 - ss(TAAA, TAAA + 0.5, b);
            let mut m = Mesh::new();
            solid::runner(&mut m, 0.0, l, -ph, 0.13, |a, v| {
                // `a` from the herald on
                let near_k = 1.0 - ss(0.35, 1.15, a);
                let folds = 0.42 * ss(0.0, 0.5, u) * near_k * flat * dmath::sin(10.5 * a + 9.0 * u).abs();
                // a wave that runs ahead of the enemy
                let x = (a - (r.rides(b) - near) + 0.62) / 0.3;
                let bump = 0.18 * dmath::exp(-x * x) * dmath::sin(PI * u) * flat;
                world(seen(r.x + v * HALF, near + a), 0.03 + folds + bump)
            });
            out.put(&m);
        }
    }

    fn over(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (cam, t) = (s.cam(), s.t);
        let Some((r, ..)) = self.on(t) else { return };
        for (i, &(h, bats, at)) in r.pairs.iter().enumerate() {
            let age = t - h;
            if !bats || !(0.0..0.9).contains(&age) {
                continue;
            }
            for side in [-1.0, 1.0] {
                let c = px(cam, [at[0] + 0.62 * side * S2, at[1] - 0.62 * side * S2], 0.75);
                burst(arr, c, 6.0, 26.0, 8, age / 0.22, 100 + i as u64, WHITE);
                notes(arr, c, age, 1, 1.1, 400 + 2 * i as u64 + u64::from(side > 0.0));
            }
        }
        if let Some((h, at, true)) = r.taaa {
            let age = t - h;
            let c = px(cam, lerp2(s.me, at, 0.66), 0.8);
            if (0.0..0.3).contains(&age) {
                burst(arr, c, 14.0, 80.0, 13, age / 0.3, 111, WHITE);
                burst(arr, c, 10.0, 52.0, 10, age / 0.3, 112, GOLD);
                if age < 0.07 {
                    oval(arr, c, 24.0, 20.0, WHITE, 1.0);
                }
            }
            notes(arr, c, age, 6, 1.5, 113);
        }
        if let Some((h, at)) = r.slam {
            let age = t - h;
            if (0.0..0.26).contains(&age) {
                burst(arr, px(cam, at, 0.6), 10.0, 46.0, 10, age / 0.26, 114, WHITE);
            }
        }
        if let Some(h) = r.late {
            // one small note, all by itself
            if let Some(g) = Self::guard(r, LATE, 0.0, 2, 1.0) {
                let (c, _) = s.see(super::mesh::add(g.at, mul([-1.0, 0.62, 0.0], 0.95)));
                notes(arr, c, t - h, 1, 1.0, 115);
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "tpb_bowl" => Some(1.4),
            "tpb_pair" if e.i(4) == 1 => Some(1.3),
            "tpb_taaa" => Some(4.0),
            "tpb_slam" => Some(2.4),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "tpb_slam").then_some(1.5)
    }
}
