//! TAKE A BOW, drawn: the Cello throws its bow up out of the picture, takes off its hat and tips over, and the whole house
//! with it. The bow comes down again as tall as the ring and sweeps it from corner to corner, and rolls the enemy before it,
//! until the enemy has learned: it takes the fruit off its head like a hat and bows, and the bow passes over it. Then it
//! stands up again, the only one in the house, in a little light. The bow comes back.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::DrawnBall;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Fruit, Hands, Pose, Scene};
use super::kit::{Bow, EDGE, GIANT, lerp_a, turn};
use super::pen::{
    P2, W2, arc, clear_spot, dim, dust_ring, lerp, lerp_p, oval, pop, put, px, rnd, round, spring, ss, star, text_w,
    word,
};
use super::shot::{SAID, Shots};

/// To the right and down on the picture, in the ring frame.
const U2: W2 = [std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2];
const D2: W2 = [std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2];
/// Beats from the start, as the fight has them: the first BOW!, the first stroke comes in.
const CALL: f64 = 2.0;
const STROKE: f64 = 3.0;
/// Where a stroke starts and ends across the picture, and how far before the bow's middle the enemy rolls (ring units).
const FROM: f64 = -5.2;
const TO: f64 = 2.75;
const FRONT: f64 = 0.62;
/// Only on the picture: where the bow waits beside the ring, how far its hair is before its stick (pixels), when it is on the
/// floor for the first time, how high it passes over a head that is bowed (pixels).
const WAITS: f64 = 3.85;
const HAIR: f64 = 21.0;
const DOWN: f64 = 2.66;
const OVER: f64 = 28.0;
/// The Cello lets go of its bow, and it has it again (beats, the second one from the last blow).
const THROW: f64 = 0.5;
const BACK: f64 = 0.95;
/// Rosin.
const ROSIN: V3 = [250.0, 232.0, 186.0];
const WHACKED: [V3; 2] = [[255.0, 246.0, 180.0], [255.0, 164.0, 62.0]];

/// One of them.
#[derive(Clone, Debug, Default)]
struct One {
    t0: f64,
    beat: f64,
    /// The strokes until the enemy has learned, and which way the first one goes (1 to the right).
    n: i64,
    dir: f64,
    calls: Vec<f64>,
    /// The strokes that have the enemy: which, when.
    touched: Vec<(i64, f64)>,
    ropes: Vec<(f64, W2)>,
    /// The last blow: whether it is the Cello's, when, where from and where to.
    whack: Option<(bool, f64, W2, W2)>,
    end: Option<f64>,
}

/// The giant bow: where across the picture (ring units), how high over the floor (pixels), how far it leans, and which way
/// its hair looks (-1 to 1).
#[derive(Clone, Copy, Debug)]
struct Giant {
    x: f64,
    z: f64,
    lean: f64,
    hair: f64,
}

impl One {
    fn s(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }

    fn at(&self, s: f64) -> f64 {
        self.t0 + s * self.beat
    }

    fn end(&self) -> f64 {
        self.end.unwrap_or(f64::MAX)
    }

    /// The enemy slipped the first stroke: the lesson is the Cello's.
    fn slipped(&self) -> bool {
        self.touched.is_empty() && self.s(self.end()) > STROKE + 1.0
    }

    fn strokes(&self) -> i64 {
        if self.slipped() { 1 } else { self.n.clamp(1, 3) }
    }

    /// Which way stroke `i` goes.
    fn way(&self, i: i64) -> f64 {
        if i % 2 == 0 { self.dir } else { -self.dir }
    }

    /// When the enemy bows, and when the last blow falls (beats from the start).
    fn obeys(&self) -> f64 {
        STROKE + 2.0 * self.strokes() as f64
    }

    fn blow(&self) -> f64 {
        self.obeys() + 2.0
    }

    /// The last way the bow goes before the last blow.
    fn last_way(&self) -> f64 {
        self.way(if self.slipped() { 0 } else { self.strokes() })
    }

    /// Where the giant bow is at `t`.
    fn giant(&self, t: f64) -> Option<Giant> {
        let s = self.s(t);
        let hit = self.whack.is_some_and(|w| w.1 <= t + 1e-9);
        // broken off: up and away with it
        let gone = if hit { 0.0 } else { ((t - self.end()) / 0.28).max(0.0) };
        if gone >= 1.0 {
            return None;
        }
        let mut g = self.path(s, hit)?;
        g.z += 560.0 * gone * gone;
        Some(g)
    }

    fn path(&self, s: f64, hit: bool) -> Option<Giant> {
        let d0 = self.dir;
        if s < CALL + 0.1 {
            return None;
        }
        if s < STROKE {
            // out of the air, and it stands
            let u = ((s - CALL - 0.1) / (DOWN - CALL - 0.1)).clamp(0.0, 1.0);
            let after = (s - DOWN) * self.beat;
            let pull = ss(DOWN + 0.1, STROKE, s);
            return Some(Giant {
                x: -d0 * (WAITS + 0.12 * pull),
                z: 470.0 * (1.0 - u * u) + 9.0 * spring(after, 5.0, 14.0).abs(),
                lean: d0 * (0.05 * spring(after, 4.0, 9.0) + 0.05 * pull),
                hair: d0,
            });
        }
        let passes = if self.slipped() { 0 } else { self.strokes() };
        let i = (((s - STROKE) / 2.0).floor() as i64).clamp(0, passes);
        let u = s - STROKE - 2.0 * i as f64;
        let dir = self.way(i);
        if u < 1.0 {
            let x = (FROM + (TO - FROM) * u).max(-WAITS);
            let on = ss(0.10, 0.24, u);
            return Some(Giant {
                x: dir * x,
                z: if i == passes { OVER * ss(0.02, 0.2, u) } else { 0.0 },
                // (it bends back against the way it goes)
                lean: -dir * 0.075 * on * (1.0 - ss(0.86, 1.0, u)),
                hair: dir,
            });
        }
        let w = u - 1.0;
        if i < passes {
            // it presses the enemy into the corner, steps over it, and turns round
            let press = 0.10 * spring(w * self.beat, 7.0, 12.0);
            let step = ss(0.30, 0.74, w);
            return Some(Giant {
                x: dir * (lerp(TO, WAITS, step) + press),
                z: 62.0 * dmath::sin(PI * ((w - 0.24) / 0.56).clamp(0.0, 1.0)),
                lean: dir * 0.05 * dmath::sin(PI * step),
                hair: dir * (1.0 - 2.0 * ss(0.40, 0.62, w)),
            });
        }
        let last = self.last_way();
        // where its hair is on whoever gets it
        let has = if self.slipped() { 0.0 } else { -last * 0.7 };
        let on = has + last * (FRONT - 0.04);
        if !hit && w < 1.02 {
            // it is quite still; then it draws back, and comes
            let rear = ss(0.50, 0.86, w);
            let come = ((w - 0.87) / 0.13).clamp(0.0, 1.0);
            let from = last * (lerp(TO, WAITS, ss(0.0, 0.4, w)) + 0.45 * rear);
            return Some(Giant {
                x: lerp(from, on, come * come),
                z: OVER * (1.0 - ss(0.0, 0.35, w)),
                lean: last * (0.09 * rear * (1.0 - come)) + last * 0.10 * come,
                hair: last * (1.0 - 2.0 * ss(0.1, 0.35, w)),
            });
        }
        let v = s - self.blow();
        if !hit || v >= 1.05 {
            return None;
        }
        let through = ss(0.09, 0.46, v);
        let up = ((v - 0.34) / 0.6).clamp(0.0, 1.0);
        Some(Giant {
            x: lerp(on, -last * 3.4, through),
            z: 620.0 * up * up,
            lean: last * 0.10 * (1.0 - 2.4 * through),
            hair: -last,
        })
    }

    /// How far the Cello is tipped over (0 to 1).
    fn tipped(&self, t: f64) -> f64 {
        let s = self.s(t);
        let up = if self.slipped() {
            STROKE + 1.15
        } else {
            self.blow() + 0.2
        };
        let down = pop((s - CALL + 0.12) / 0.34) * f64::from(u8::from(s >= CALL - 0.12));
        // (a move that is broken off gets it on its feet at once)
        down * (1.0 - ss(up, up + 0.4, s))
            * (1.0 - ss(self.end(), self.end() + 0.2, t) * f64::from(u8::from(self.whack.is_none())))
    }
}

/// All of them.
#[derive(Clone, Debug, Default)]
pub(super) struct Bows {
    all: Vec<One>,
    k: usize,
}

const FLOOR: u32 = 0;

/// The size of a ball whose health ring is drawn here, squashed with it (the picture draws none under 0.95).
const BARE: f64 = 0.949;

/// Whether the picture's own round ring fits this ball.
fn ringed(b: &Ball) -> bool {
    (b.sx - 1.0).abs().max((b.sy - 1.0).abs()) < 0.05
}

/// The health ring round a squashed ball: `hp` of it in its colour, clockwise from the top.
fn flat_ring(arr: &mut Img<f32>, c: P2, r: P2, col: V3, hp: f64) {
    let out = (r.0 + 8.4, r.1 + 8.4);
    let inside = |dx: f64, dy: f64, g: f64| {
        let (a, b) = (dx / (r.0 + g), dy / (r.1 + g));
        a * a + b * b <= 1.0
    };
    round(c, out.0, out.1, |x, y, _| {
        let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
        if inside(dx, dy, 1.4) {
            return;
        }
        let tone = if !inside(dx, dy, 7.4) || inside(dx, dy, 2.6) {
            EDGE
        } else {
            let turn = dmath::atan2(dx / r.0, -dy / r.1).rem_euclid(TAU) / TAU;
            if turn <= hp { col } else { col.map(|v| 0.42 * v + 18.0) }
        };
        put(arr, x, y, tone, 1.0);
    });
}

/// A breath of rosin: a soft cloud, thicker in its middle.
fn powder(arr: &mut Img<f32>, c: P2, r: f64, a: f64) {
    oval(arr, c, r, 0.8 * r, ROSIN, 0.6 * a);
    oval(arr, (c.0 - 0.15 * r, c.1 - 0.15 * r), 0.55 * r, 0.45 * r, ROSIN, a);
}

/// A place in the ring frame, across the picture and down it.
fn across(q: W2) -> P2 {
    (q[0] * U2[0] + q[1] * U2[1], q[0] * D2[0] + q[1] * D2[1])
}

/// Where the fight has fighter `kk` at `t`.
fn was(p: &PictureCtx, kk: usize, t: f64) -> W2 {
    p.run.p(p.sim_i(t.clamp(p.show.grid.t_fight, p.t_ko)), kk)
}

impl Bows {
    fn last(&mut self) -> Option<&mut One> {
        self.all.last_mut()
    }

    /// The one that is on at `t`, or was until `more` seconds ago.
    fn one(&self, t: f64, more: f64) -> Option<&One> {
        let i = self.all.partition_point(|o| o.t0 <= t).checked_sub(1)?;
        self.all.get(i).filter(|o| t < o.end() + more)
    }

    /// The giant bow on the picture.
    fn bow(s: &Scene<'_>, g: &Giant) -> Bow {
        let c = px(s.cam(), [U2[0] * g.x, U2[1] * g.x], R);
        let mid = px(s.cam(), [0.0; 2], 0.55 * R);
        let grip = (c.0 - HAIR * g.hair, mid.1 - g.z);
        let mut b = Bow::laid(&GIANT, grip, -PI / 2.0 + g.lean, g.hair < 0.0);
        b.k = 1.0 + g.z.min(600.0) / 1400.0;
        b
    }

    /// The house: its lights go up when it bows, so that everybody can be seen at it, and out when the only one stands that has
    /// not understood.
    fn light_house(&self, s: &Scene<'_>, o: &One, arr: &mut Img<f32>) {
        let q = o.s(s.t);
        let alone = ss(o.obeys() + 1.3, o.obeys() + 1.45, q) * (1.0 - ss(o.blow(), o.blow() + 0.06, q));
        let alone = if o.touched.is_empty() || s.t >= o.end() {
            0.0
        } else {
            alone
        };
        let up = self.crowd_bow(s.t) * (1.0 - ss(o.blow() - 0.2, o.blow() + 0.3, q));
        if up <= 0.0 && alone <= 0.0 {
            return;
        }
        let far = |a: f64, b: f64| px(s.cam(), [U2[0] * a + D2[0] * b, U2[1] * a + D2[1] * b], 0.0);
        let (left, right, back, near) = (far(-5.9, 0.0).0, far(5.9, 0.0).0, far(0.0, -5.9).1, far(0.0, 5.9).1);
        let (cx, cy) = ((left + right) / 2.0, (back + near) / 2.0);
        let (rx, ry) = (((right - left) / 2.0).max(1.0), ((near - back) / 2.0).max(1.0));
        let c = px(s.cam(), o.whack.filter(|w| !w.0).map_or(s.foe, |w| w.2), 0.0);
        for y in 0..H.min(arr.h) {
            for x in 0..W.min(arr.w) {
                let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
                let (dx, dy) = ((fx - cx) / rx, (fy - cy) / ry);
                let out = dx * dx + dy * dy;
                let i = (y * arr.w + x) * 3;
                // (a house that is bright already needs less)
                let most = arr.data[i..i + 3].iter().fold(0.0_f32, |a, b| a.max(*b));
                let dark = (1.0 - f64::from(most) / 150.0).clamp(0.0, 1.0);
                let house = if out > 1.0 {
                    1.0 + 1.05 * dark * up * ((out - 1.0) / 0.25).min(1.0)
                } else {
                    1.0
                };
                // the beam, and the round of light at its foot
                let (gx, gy) = ((fx - c.0) / 46.0, (fy - c.1 + 1.0) / 22.0);
                let foot = gx * gx + gy * gy <= 1.0;
                let v = (c.1 - fy) / 250.0;
                let beam = (0.0..1.0).contains(&v) && (fx - c.0).abs() <= lerp(45.0, 9.0, v);
                let gain = if alone <= 0.0 {
                    house
                } else if foot || beam {
                    lerp(house, 1.16, alone)
                } else {
                    lerp(house, 0.40, alone)
                };
                if gain == 1.0 {
                    continue;
                }
                let warm = if beam && !foot { 13.0 * alone } else { 0.0 };
                for (d, w) in arr.data[i..i + 3].iter_mut().zip([1.0, 0.94, 0.72]) {
                    *d = (f64::from(*d) * gain + warm * w).min(255.0) as f32;
                }
            }
        }
    }

    /// The bar of shadow under it: wide and faint while it is high, narrow and dark when it stands on the floor.
    fn draw_shadow(s: &Scene<'_>, g: &Giant, arr: &mut Img<f32>) {
        let c = px(s.cam(), [U2[0] * g.x, U2[1] * g.x], R);
        let mid = px(s.cam(), [0.0; 2], 0.0);
        let near = 1.0 - (g.z / 470.0).clamp(0.0, 1.0);
        let half = lerp(26.0, 11.0, near);
        let dark = lerp(0.12, 0.46, near * near);
        // (the light comes from the top left)
        let x = c.0 - 0.6 * HAIR * g.hair + 7.0 + 0.05 * g.z;
        let tall = 158.0;
        for y in (mid.1 - tall) as i64..(mid.1 + tall) as i64 {
            let v = (y as f64 - mid.1) / tall;
            let bend = x - tall * v * dmath::sin(g.lean);
            let h = half * (1.0 - v * v * v * v * v * v).max(0.0).sqrt();
            for xx in (bend - h).round() as i64..(bend + h).round() as i64 {
                let edge = (xx as f64 + 0.5 - bend).abs() / h.max(1.0) > 0.72;
                dim(arr, xx, y, 1.0 - if edge { 0.55 * dark } else { dark });
            }
        }
    }

    /// The enemy at `t`.
    fn foe_ball(&self, p: &PictureCtx, o: &One, t: f64, pose: &Pose) -> Option<Ball> {
        let first = o.touched.first().filter(|f| t >= f.1)?;
        let s = o.s(t);
        let foe = 1 - self.k;
        let x = |t: f64| across(was(p, foe, t)).0;
        let mut b = Ball::up(pose.foe_z);
        let rolled = (x(t) - x(first.1)) / R;
        if s < o.obeys() - 0.1 {
            // rolled like dough, and pressed into the corner
            b.turn = rolled;
            let on = o
                .touched
                .iter()
                .any(|q| t >= q.1 && s < STROKE + 2.0 * q.0 as f64 + 1.0);
            if on {
                let wave = 0.07 * dmath::sin(2.0 * rolled);
                b = b.squash(0.84 + wave, 1.14 - wave);
            }
            if let Some(r) = o.ropes.iter().rev().find(|r| t >= r.0) {
                let q = spring(t - r.0, 3.6, 6.5);
                b = b.squash(1.0 - 0.40 * q, 1.0 + 0.26 * q);
            }
            // it comes out of the corner on its feet
            let out = ss(o.obeys() - 0.9, o.obeys() - 0.1, s);
            if out > 0.0 {
                let from = (x(o.at(o.obeys() - 0.9)) - x(first.1)) / R;
                b.turn = from + (((rolled / TAU).round() * TAU) - from) * out;
            }
            return Some(b);
        }
        let blow = o.whack.map_or(f64::MAX, |w| w.1);
        if t < blow {
            let down = pop((s - o.obeys() + 0.1) / 0.3);
            let up = s - o.obeys() - 1.45;
            if up < 0.0 {
                // it bows: as low as it goes, and it shivers as the bow passes over it
                let fear =
                    0.03 * dmath::sin(46.0 * t) * ss(0.1, 0.3, s - o.obeys()) * (1.0 - ss(1.0, 1.1, s - o.obeys()));
                b = b.squash(1.0 + (0.34 + fear) * down, 1.0 - (0.46 + fear) * down);
                let sunk = 0.34 * down;
                b.off = [D2[0] * sunk, D2[1] * sunk];
                return Some(b);
            }
            // up it pops, and stands very straight
            let age = up * o.beat;
            let sprung = (age / 0.07).min(1.0);
            let q = spring((age - 0.07).max(0.0), 3.6, 8.0);
            b = b.squash(lerp(1.34, 1.0 - 0.17 * q, sprung), lerp(0.54, 1.0 + 0.26 * q, sprung));
            b.lift = 0.42 * dmath::sin(PI * (age / 0.2).clamp(0.0, 1.0));
            return Some(b);
        }
        // flung: flat on the hair for two frames, then long and head over heels
        let age = t - blow;
        let last = o.last_way();
        let hold = 1.0 - ss(0.035, 0.09, age);
        let u = ((s - o.blow()) / 0.6).clamp(0.0, 1.0);
        b = b.squash(
            lerp(lerp(1.26, 1.0, u), 0.56, hold),
            lerp(lerp(0.80, 1.0, u), 1.30, hold),
        );
        b.turn = -last * TAU * 1.5 * u * (1.0 - hold);
        b.near = 1.2;
        if let Some((_, _, from, _)) = o.whack {
            let now = was(p, foe, t);
            b.off = [(from[0] - now[0]) * hold, (from[1] - now[1]) * hold];
        }
        Some(b)
    }

    /// The Cello at `t`.
    fn own_ball(&self, p: &PictureCtx, o: &One, t: f64, pose: &Pose) -> Ball {
        let mut b = Ball::up(pose.me_z);
        if let Some((true, blow, from, _)) = o.whack
            && t >= blow
        {
            let age = t - blow;
            let hold = 1.0 - ss(0.035, 0.09, age);
            let u = ((o.s(t) - o.blow()) / 0.6).clamp(0.0, 1.0);
            b = b.squash(lerp(lerp(1.2, 1.0, u), 0.6, hold), lerp(lerp(0.84, 1.0, u), 1.26, hold));
            b.turn = -o.last_way() * TAU * u * (1.0 - hold);
            let now = was(p, self.k, t);
            b.off = [(from[0] - now[0]) * hold, (from[1] - now[1]) * hold];
            return b;
        }
        let s = o.s(t);
        // it lands from its hop
        let land = (s - 1.5) * o.beat;
        if land >= 0.0 {
            let q = 0.2 * spring(land, 4.0, 10.0) * (1.0 - ss(CALL - 0.3, CALL - 0.1, s));
            b = b.squash(1.0 + q, 1.0 - q);
        }
        // the swing with which it throws the bow
        let duck = ss(0.0, 0.34, s) * (1.0 - ss(0.4, THROW, s));
        b = b.squash(b.sx + 0.12 * duck, b.sy - 0.16 * duck);
        let low = o.tipped(t);
        // every BOW! goes through it
        let nod: f64 = o.calls.iter().map(|c| 0.05 * spring(t - c, 3.4, 7.0)).sum();
        b.turn = Bows::SIDE * 0.62 * low;
        b = b.squash(b.sx + (0.13 + nod) * low, b.sy - (0.20 + nod) * low);
        b.off = [D2[0] * 0.12 * low, D2[1] * 0.12 * low];
        b
    }

    /// Which side of its ball the Cello holds its hat out on, and the enemy its fruit.
    const SIDE: f64 = 1.0;
}

impl Act for Bows {
    fn read(&mut self, e: &Event) {
        let t = e.t;
        match e.kind.as_str() {
            "ceb_start" => self.all.push(One {
                t0: e.f(3),
                n: e.i(4),
                dir: if e.f(5) > 0.0 { -1.0 } else { 1.0 },
                ..One::default()
            }),
            "ceb_call" => {
                if let Some(o) = self.last() {
                    o.calls.push(t);
                }
            }
            "ceb_touch" => {
                let i = e.i(3);
                if let Some(o) = self.last() {
                    o.touched.push((i, t));
                }
            }
            "ceb_rope" => {
                let at = [e.f(4), e.f(5)];
                if let Some(o) = self.last() {
                    o.ropes.push((t, at));
                }
            }
            "ceb_whack" => {
                let w = (e.i(3) == 1, t, [e.f(4), e.f(5)], [e.f(6), e.f(7)]);
                if let Some(o) = self.last() {
                    o.whack.get_or_insert(w);
                }
            }
            "ceb_end" => {
                if let Some(o) = self.last() {
                    o.end = Some(t);
                }
            }
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.k = k;
        for o in &mut self.all {
            o.beat = p.show.grid.beat.max(1e-3);
            // (a K.O. in the middle of it is its end)
            o.end.get_or_insert(p.t_ko);
        }
    }

    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let o = self.one(t, if own { 0.4 } else { 0.0 })?;
        let b = if own {
            self.own_ball(p, o, t, pose)
        } else {
            self.foe_ball(p, o, t, pose)?
        };
        Some(if ringed(&b) { b } else { Ball { scale: BARE, ..b } })
    }

    fn hands(&self, s: &Scene<'_>) -> Option<Hands> {
        let o = self.one(s.t, 0.6)?;
        let q = o.s(s.t);
        let c = s.me_px();
        let mut h = Shots::walk(s);
        let (home, _) = h.bow?;
        let side = Bows::SIDE;
        // up out of the picture with it
        let blow = o.whack.map(|w| w.1);
        let since = blow.map_or(-1.0, |b| (s.t - b) / o.beat);
        // (after a move that was broken off it has its bow at once)
        let broken = blow.is_none() && s.t >= o.end();
        if q < THROW {
            // down to its hip, and up with it
            let wind = ss(0.0, 0.30, q);
            let swing = ((q - 0.36) / (THROW - 0.36)).clamp(0.0, 1.0);
            let swing = swing * swing;
            let a = PI / 2.0 + side * (2.3 - 2.0 * wind) + side * 2.6 * swing;
            let r = lerp(20.0, 40.0, wind);
            let at = (c.0 + r * dmath::cos(a), c.1 + r * dmath::sin(a));
            let mut b = home;
            b.grip = lerp_p(home.grip, at, wind);
            b.alpha = lerp_a(home.alpha, a + PI, wind);
            b.k = lerp(home.k, 0.72, wind);
            h.bow = Some((b, true));
        } else if q < THROW + 1.0 {
            // it turns over and over and comes nearer, and is gone
            let u = q - THROW;
            let from = px(s.cam(), s.was(s.k, o.at(THROW)), R + 0.4);
            let a = PI / 2.0 + side * 2.9 + side * TAU * 1.7 * u;
            let mut b = home;
            b.grip = (
                from.0 + side * 30.0 + (W as f64 / 2.0 - from.0) * u,
                from.1 - 24.0 - 640.0 * u * (1.0 - 0.26 * u),
            );
            b.alpha = a + PI;
            b.k = 0.72 + 1.0 * u;
            h.bow = Some((b, true));
        } else if broken {
            let u = ss(o.end(), o.end() + 0.25, s.t);
            let mut b = home;
            b.k = home.k * pop(u);
            h.bow = Some((b, false));
        } else if (BACK - 0.55..BACK).contains(&since) {
            // it falls out of the sky, and is caught without looking
            let u = (since - BACK + 0.55) / 0.55;
            let mut b = home;
            b.grip = lerp_p((home.grip.0 + 26.0 * side * (1.0 - u), -110.0), home.grip, u * u);
            b.alpha = home.alpha - side * TAU * 1.5 * (1.0 - u);
            b.k = lerp(1.3, home.k, ss(0.3, 1.0, u));
            h.bow = Some((b, false));
        } else if since < BACK {
            h.bow = None;
        }
        // the hat: off, round, and held out low
        if let Some(hat) = &mut h.hat {
            let off = o.tipped(s.t).clamp(0.0, 1.0);
            let nod: f64 = o.calls.iter().skip(1).map(|c| 5.0 * spring(s.t - c, 3.0, 7.0)).sum();
            let out = (c.0 + side * 41.0, c.1 + 12.0 + nod);
            hat.at = arc(hat.at, out, 20.0, off);
            hat.th += side * 2.15 * off;
            hat.left = side < 0.0;
        }
        if let Some((a, _)) = &mut h.arrow {
            // on its back, that is the highest place of it now
            let low = o.tipped(s.t).clamp(0.0, 1.0);
            a.alpha += turn(a.alpha, a.alpha + side * 0.62) * low;
        }
        Some(h)
    }

    fn fruit(&self, s: &Scene<'_>) -> Option<Option<Fruit>> {
        let o = self.one(s.t, 0.0)?;
        o.touched.first().filter(|f| s.t >= f.1)?;
        let b = self.foe_ball(s.p, o, s.t, &s.pose)?;
        let q = o.s(s.t);
        let r = s.ball_r(s.foe);
        let head = Shots::head(s);
        let mut f = Fruit {
            kind: s.kind,
            at: (head.0, head.1 + r * (1.0 - b.sy)),
            th: 0.0,
            k: (1.0, 1.0),
            over: None,
        };
        let low = o.obeys();
        if q < low - 0.1 {
            // it keeps on top of the rolling ball
            f.at.1 -= 7.0 * dmath::sin(1.5 * b.turn).abs();
            f.th = 0.22 * dmath::sin(1.5 * b.turn + 0.6);
            if let Some(t) = o.ropes.iter().rev().map(|r| r.0).find(|t| s.t >= *t) {
                let u = (s.t - t) / (0.75 * o.beat);
                if u < 1.0 {
                    f.at.1 = head.1 - 40.0 * dmath::sin(PI * u);
                    f.th = TAU * u * -o.way(o.touched.iter().rev().find(|q| s.t >= q.1).map_or(0, |q| q.0));
                }
            }
            return Some(Some(f));
        }
        let blown = o.whack.is_some_and(|w| s.t >= w.1);
        if blown {
            // it goes with it, a little behind
            let u = ((q - o.blow()) / 0.6).clamp(0.0, 1.0);
            f.at.1 -= 26.0 * dmath::sin(PI * u);
            f.th = -o.last_way() * TAU * u;
            return Some(Some(f));
        }
        // off its head, on to the floor beside it, and back up
        let side = -o.last_way();
        let wide = if s.kind == 2 { 58.0 } else { 44.0 };
        let c = s.foe_px();
        let floor = px(s.cam(), s.foe, 0.0);
        let put = (c.0 + side * wide, floor.1 + 1.0);
        let down = ss(low - 0.1, low + 0.12, q);
        let up = ss(low + 1.42, low + 1.72, q);
        let u = down * (1.0 - up);
        f.at = arc(f.at, put, 16.0, u);
        f.th = side * 0.16 * u;
        let soft = if q < low + 1.42 {
            spring((q - low - 0.12) * o.beat, 4.0, 11.0)
        } else {
            0.0
        };
        f.k = (1.0 + 0.12 * soft, 1.0 - 0.14 * soft);
        if u > 0.5 {
            f.over = Some((put.1 - f.at.1).max(0.0));
        }
        Some(Some(f))
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        if self.one(s.t, 1.0).is_some() {
            vec![(f64::MAX, FLOOR)]
        } else {
            Vec::new()
        }
    }

    fn draw(&self, s: &Scene<'_>, _layer: u32, arr: &mut Img<f32>) {
        let Some(o) = self.one(s.t, 1.0) else {
            return;
        };
        let q = o.s(s.t);
        if let Some(g) = o.giant(s.t) {
            Bows::draw_shadow(s, &g, arr);
        }
        let seed = (o.t0 * 60.0) as u64;
        // the light finds the only one that stands
        let lit = ss(o.obeys() + 1.38, o.obeys() + 1.5, q) * (1.0 - ss(o.blow() + 0.02, o.blow() + 0.12, q));
        if lit > 0.0 && !o.touched.is_empty() && s.t < o.end() {
            let at = o.whack.map_or(s.foe, |w| w.2);
            let c = px(s.cam(), at, 0.0);
            oval(arr, c, 44.0, 21.0, [255.0, 244.0, 206.0], 0.34 * lit);
            oval(arr, c, 36.0, 16.5, [255.0, 250.0, 228.0], 0.34 * lit);
        }
        for (i, r) in o.ropes.iter().enumerate() {
            dust_ring(arr, s.cam(), r.1, s.t - r.0, 0.42, 9, 1.1, seed + i as u64);
        }
        if q >= 1.5 {
            dust_ring(
                arr,
                s.cam(),
                s.was(s.k, o.at(1.5)),
                s.t - o.at(1.5),
                0.36,
                8,
                0.9,
                seed + 7,
            );
        }
    }

    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, drawn: &[DrawnBall]) {
        let Some(o) = self.one(s.t, 1.0) else {
            return;
        };
        for b in drawn {
            let own = b.k == s.k;
            let Some(q) = self.ball(s.p, s.t, own, &s.pose).filter(|q| !ringed(q)) else {
                continue;
            };
            if s.t >= s.p.t_ko && b.k == s.p.lose {
                continue;
            }
            let col = if s.t >= s.p.t_ko {
                [255.0, 214.0, 92.0]
            } else {
                s.p.col[b.k]
            };
            let hp = (s.p.hp_at(b.k, s.t) / 100.0).clamp(0.0, 1.0);
            flat_ring(arr, b.s, (b.rp * q.sx, b.rp * q.sy), col, hp);
        }
        self.light_house(s, o, arr);
        // rosin: the hair leaves it standing in the air
        let seed = (o.t0 * 60.0) as u64;
        for j in 0..18_u32 {
            let t = s.t - 0.018 * f64::from(j);
            let slot = (t / 0.018).floor();
            let t = 0.018 * slot;
            let (Some(a), Some(b)) = (o.giant(t - 0.02), o.giant(t)) else {
                continue;
            };
            if (b.x - a.x).abs() < 0.12 || b.z > 60.0 {
                continue;
            }
            let age = s.t - t;
            let u = age / 0.34;
            if u >= 1.0 {
                continue;
            }
            for k in 0..5_u64 {
                let id = seed + slot as u64 * 5 + k * 131;
                let mid = px(s.cam(), [0.0; 2], 0.0);
                let c = px(s.cam(), [U2[0] * b.x, U2[1] * b.x], R);
                let at = (
                    c.0 + 10.0 * (rnd(id, 1) - 0.5) + (b.x - a.x).signum() * 16.0 * u,
                    mid.1 - b.z + 270.0 * (rnd(id, 2) - 0.5) - 12.0 * u,
                );
                // powder: a breath of it, and a grain
                let r = 3.0 + 9.0 * u * (0.5 + rnd(id, 3));
                powder(arr, at, r, 0.36 * (1.0 - u) * (1.0 - u));
                let g = (at.0.round() as i64, at.1.round() as i64);
                for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    put(arr, g.0 + i, g.1 + j, ROSIN, if u < 0.7 { 0.9 } else { 0.4 });
                }
            }
        }
    }

    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some(o) = self.one(s.t, 1.0) else {
            return;
        };
        let seed = (o.t0 * 71.0) as u64;
        if let Some(g) = o.giant(s.t)
            && g.z < H as f64
        {
            Bows::bow(s, &g).draw(arr);
        }
        // it stands on the floor: dust along all of it
        for (i, at) in std::iter::once(DOWN).enumerate() {
            let age = s.t - o.at(at);
            let u = age / 0.3;
            if (0.0..1.0).contains(&u) {
                let c = px(s.cam(), [-U2[0] * o.dir * WAITS, -U2[1] * o.dir * WAITS], R);
                let mid = px(s.cam(), [0.0; 2], 0.0);
                for k in 0..18_u64 {
                    let id = seed + 17 * k + i as u64;
                    let p = (
                        c.0 + o.dir * (6.0 + 26.0 * u * (0.5 + rnd(id, 1))),
                        mid.1 - 150.0 + 17.0 * k as f64 + 14.0 * rnd(id, 2),
                    );
                    powder(arr, p, (4.0 + 7.0 * rnd(id, 3)) * (0.6 + u), 0.62 * (1.0 - u));
                }
            }
        }
        let foe = 1 - s.k;
        for &(_, t) in &o.touched {
            let age = (s.t - t) / 0.16;
            if (0.0..1.0).contains(&age) {
                let c = px(s.cam(), s.was(foe, t), R);
                star(arr, c, 14.0, 38.0, 7, age, seed + 3, ROSIN);
            }
        }
        if let Some((mine, t, from, _)) = o.whack.filter(|w| s.t >= w.1) {
            let c = px(s.cam(), from, R);
            let age = (s.t - t) / 0.26;
            if (0.0..1.0).contains(&age) {
                star(
                    arr,
                    (c.0 + 14.0 * o.last_way(), c.1),
                    32.0,
                    92.0,
                    12,
                    age,
                    seed + 5,
                    [255.0, 240.0, 150.0],
                );
            }
            let age = s.t - t - 0.02;
            let life = 1.15 * o.beat;
            if (0.0..life).contains(&age) {
                let k = pop(age / 0.12) * (1.0 - ss(life - 0.12, life, age));
                let jolt = 4.0 * dmath::exp(-9.0 * age) * dmath::sin(58.0 * age);
                // (over the hat of the Cello, if that is right under it)
                let me = px(s.cam(), s.was(s.k, t), R);
                let low = if (me.0 - c.0).abs() < 84.0 {
                    me.1 - 62.0
                } else {
                    f64::MAX
                };
                let at = (c.0 + jolt, if mine { c.1 - 66.0 } else { low.min(c.1 + 52.0) });
                word(arr, "WHACK!", at, 3, k, WHACKED, 1.0);
            }
            return;
        }
        // BOW!
        let Some(&t) = o.calls.iter().rev().find(|c| s.t >= **c) else {
            return;
        };
        let age = s.t - t;
        let life = 1.0 * o.beat;
        if age >= life || s.t >= o.end() {
            return;
        }
        let half = (text_w("BOW!", 3) as f64 / 2.0 + 4.0, 14.0);
        let c = px(s.cam(), s.was(s.k, o.at(CALL)), R);
        let spots =
            [(-half.0 - 36.0, 2.0), (-half.0 - 36.0, -26.0), (half.0 + 70.0, 2.0)].map(|w| (c.0 + w.0, c.1 + w.1));
        let e = [0.0, 0.5, 1.0].map(|u| px(s.cam(), s.was(foe, t + u * life), R));
        let at = clear_spot(&spots, half, &[c, e[0], e[1], e[2]]);
        let k = pop(age / 0.13) * (1.0 - ss(life - 0.1, life, age));
        let nod = 4.0 * spring(age, 3.4, 8.0);
        word(arr, "BOW!", (at.0, at.1 + nod), 3, k, SAID, 1.0);
    }

    fn hides_hp(&self, t: f64, own: bool) -> bool {
        // while the bow passes over it
        let Some((o, g)) = self.one(t, 0.0).and_then(|o| Some((o, o.giant(t)?))) else {
            return false;
        };
        let at = if own { 0.0 } else { -o.last_way() * 0.7 };
        g.z < 90.0
            && (own || o.s(t) >= o.obeys() && o.whack.is_none_or(|w| t < w.1))
            && (g.x - 0.25 * g.hair - at).abs() < 0.55
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "ceb_touch" => Some(0.8),
            "ceb_rope" => Some(1.5),
            "ceb_whack" => Some(2.3),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "ceb_rope").then_some(1.0)
    }

    fn crowd_bow(&self, t: f64) -> f64 {
        let Some(o) = self.one(t, 0.4) else {
            return 0.0;
        };
        let Some(&t0) = o.calls.first() else {
            return 0.0;
        };
        ss(t0, t0 + 0.12, t) * (1.0 - ss(o.end() + 0.05, o.end() + 0.4, t))
    }
}
