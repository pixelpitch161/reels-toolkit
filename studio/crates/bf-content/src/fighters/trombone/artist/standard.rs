//! The Artist's standard attack, HMM.: it turns the wrong way, the bristles come round (SPLAT), it stands back and thinks
//! about it (HMM.), the hard end comes round (BONK), and the enemy flies, and paints. What it says about its work it says on
//! a plate.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::DrawnBall;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Pose, Scene};
use super::gear::Brush;
use super::kit::{
    P2, W2, clear_spot, dirv, dist, dust_ring, lerp, line, oval, polar, pop, px, rnd, round, ss, star, text_w,
};
use super::paint::{INK, Palette};

/// Seconds the brush takes for its swing, and for its turn before the BONK (the engine's).
const SWING: f64 = 0.27;
const TURN: f64 = 0.2;
/// Seconds a plate is read.
const PLATE: f64 = 0.95;

const WHITE: V3 = [255.0; 3];
const CREAM: V3 = [255.0, 250.0, 235.0];

/// A blow: when, where, which way, its paint.
#[derive(Clone, Copy, Debug)]
struct Blow {
    t: f64,
    at: W2,
    way: W2,
    paint: i64,
    /// The full brush; it landed.
    big: bool,
}

/// What it says, when, and about whom (true: its own head; else the enemy's).
#[derive(Clone, Debug)]
struct Says {
    t: f64,
    text: String,
}

/// The standard attack.
#[derive(Clone, Debug, Default)]
pub(super) struct Standard {
    /// When a swing began and lands, and which way round it goes.
    swings: Vec<(f64, f64, f64)>,
    splats: Vec<Blow>,
    bonks: Vec<Blow>,
    slams: Vec<Blow>,
    clips: Vec<Blow>,
    says: Vec<Says>,
    /// (what is still to be named by its paint)
    more: Vec<(usize, i64)>,
    pal: Palette,
    beat: f64,
}

/// The last of `all` not after `t`, and how long ago it was.
fn last(all: &[Blow], t: f64) -> Option<(&Blow, f64)> {
    let i = all.partition_point(|b| b.t <= t + 1e-9);
    i.checked_sub(1).map(|i| (&all[i], t - all[i].t))
}

/// How much of a blow at `t0` is on at `t`: up in `a` seconds before it, held, down in `b` after.
fn window(t: f64, t0: f64, a: f64, hold: f64, b: f64) -> f64 {
    if t < t0 {
        ss(t0 - a, t0, t)
    } else {
        1.0 - ss(t0 + hold, t0 + hold + b, t)
    }
}

impl Standard {
    /// How far the bristles are down on somebody (0 to 1), and the bend.
    fn down(&self, t: f64) -> (f64, f64) {
        let mut front = 0.0_f64;
        for &(_, t1, _) in self.swings.iter().filter(|s| t > s.0 - 0.1 && t < s.1 + 1.0) {
            front = front.max(window(t, t1, 0.16, 0.12, 0.3));
        }
        for b in self.clips.iter().filter(|b| (b.t - t).abs() < 1.0) {
            front = front.max(window(t, b.t, 0.1, 0.05, 0.2));
        }
        let mut back = 0.0_f64;
        for b in self.bonks.iter().filter(|b| (b.t - t).abs() < 1.0) {
            back = back.max(window(t, b.t, TURN, 0.06, 0.35));
        }
        (front, back)
    }

    /// The brush, as this attack holds it.
    pub(super) fn held(&self, s: &Scene<'_>, col: V3) -> Brush {
        let q = &s.pose;
        let (front, back) = self.down(s.t);
        // loaded, it is fatter; a blow makes it bulge
        let head = 1.0 + 0.3 * q.load + 0.12 * front;
        let h = 1.1 + s.me_z;
        let stroll = if q.mode == 0 {
            0.06 * dmath::sin(PI * s.t / s.beat)
        } else {
            0.0
        };
        // it touches the enemy, it does not go through it
        let free = |way: f64| {
            let d = dirv(q.th + way);
            let to = [s.foe[0] - s.me[0], s.foe[1] - s.me[1]];
            let (along, across) = (to[0] * d[0] + to[1] * d[1], (to[1] * d[0] - to[0] * d[1]).abs());
            if along <= 0.0 || across >= R + 0.3 || (s.foe_z - s.me_z).abs() > 0.8 {
                return f64::MAX;
            }
            let u = (across / (R + 0.3)).min(1.0);
            along - R * (1.0 - u * u).sqrt()
        };
        let tip = (q.len + lerp(0.62, -0.18, front)).min(free(0.0) + lerp(0.02, 0.16, front));
        let butt = (q.butt + lerp(0.12, -0.3, back))
            .min(free(PI) + lerp(0.02, 0.12, back))
            .max(0.7);
        let level = -0.13 + stroll;
        let to_front = (h - 0.62) / tip.max(0.8);
        let to_back = -(h - 0.62) / butt.max(0.8);
        let dip = lerp(lerp(level, to_front, front), to_back, back);
        Brush {
            at: s.me,
            h,
            th: q.th,
            tip,
            butt,
            dip,
            head,
            col,
        }
    }

    /// Where a plate goes: under its picture, as in a museum (the hits' numbers fly up from its head); else over its head.
    /// If it only thinks, on the side away from the enemy and the brush.
    fn spot(s: &Scene<'_>, w: f64, away: bool) -> P2 {
        let (c, foe) = (s.me_px(), s.foe_px());
        let under = (c.0, c.1 + 51.0);
        let over = (c.0, c.1 - 62.0);
        let (one, two) = if under.1 < 428.0 { (under, over) } else { (over, under) };
        let end = |a: f64, l: f64| {
            let d = dirv(a);
            px(s.cam(), [s.me[0] + d[0] * l, s.me[1] + d[1] * l], 0.8)
        };
        let balls = [foe, end(s.pose.th, s.pose.len + 0.4), end(s.pose.th + PI, s.pose.butt)];
        clear_spot(
            &[
                one,
                (c.0 - 0.5 * w - 28.0, c.1 + 30.0),
                (c.0 + 0.5 * w + 28.0, c.1 + 30.0),
                two,
            ],
            (0.5 * w, 12.0),
            if away { &balls } else { &balls[..1] },
        )
    }
}

/// A museum plate with a word on it, its middle at `c`, popped up by `k`, its point toward `to`.
pub(super) fn plate(arr: &mut Img<f32>, says: &str, c: P2, k: f64, to: Option<P2>) {
    use bf_picture::config::{H, W};
    if k <= 0.05 {
        return;
    }
    let sc = 2;
    let (w, h) = (f64::from(text_w(says, sc) as i32) + 14.0, 24.0);
    let keep = |v: f64, half: f64, most: f64| v.clamp(half + 3.0, most - half - 3.0);
    let c = (
        keep(c.0, 0.5 * w, W as f64).round(),
        keep(c.1, 0.5 * h, H as f64).round(),
    );
    let (hw, hh) = (0.5 * w * k, 0.5 * h * k);
    let boxed = |arr: &mut Img<f32>, g: f64, col: V3| {
        for y in (c.1 - hh - g).round() as i64..(c.1 + hh + g).round() as i64 {
            for x in (c.0 - hw - g).round() as i64..(c.0 + hw + g).round() as i64 {
                super::kit::put(arr, x, y, col, 1.0);
            }
        }
    };
    if let Some(to) = to.filter(|_| k > 0.8) {
        // its point
        let s = if to.1 > c.1 { 1.0 } else { -1.0 };
        let x = to.0.clamp(c.0 - hw + 8.0, c.0 + hw - 8.0);
        let y = c.1 + s * hh;
        super::kit::fill(arr, &[(x - 6.5, y), (x + 6.5, y), (x, y + s * 9.0)], INK, 1.0);
        boxed(arr, 2.0, INK);
        boxed(arr, 0.0, CREAM);
        super::kit::fill(
            arr,
            &[(x - 4.0, y - s * 2.0), (x + 4.0, y - s * 2.0), (x, y + s * 5.0)],
            CREAM,
            1.0,
        );
    } else {
        boxed(arr, 2.0, INK);
        boxed(arr, 0.0, CREAM);
    }
    let cell = sc as f64 * k;
    let (x0, y0) = (c.0 - 0.5 * text_w(says, sc) as f64 * k, c.1 - 3.5 * cell);
    for (i, ch) in says.chars().enumerate() {
        let Some(g) = super::kit::letter(ch) else { continue };
        for (gy, row) in g.iter().enumerate() {
            for (gx, &on) in row.iter().enumerate() {
                if on {
                    let (x, y) = (x0 + (i as f64 * 6.0 + gx as f64) * cell, y0 + gy as f64 * cell);
                    for yy in y.round() as i64..(y + cell).round() as i64 {
                        for xx in x.round() as i64..(x + cell).round() as i64 {
                            super::kit::put(arr, xx, yy, INK, 1.0);
                        }
                    }
                }
            }
        }
    }
}

/// Drops of paint thrown up at `at`, `h` high, `age` seconds ago, most of them along `way`.
#[allow(clippy::too_many_arguments)]
pub(super) fn splash(
    arr: &mut Img<f32>,
    s: &Scene<'_>,
    at: W2,
    h: f64,
    way: W2,
    age: f64,
    col: V3,
    n: usize,
    seed: u64,
) {
    const G: f64 = 11.0;
    if !(0.0..1.1).contains(&age) {
        return;
    }
    let mut drops: Vec<(f64, P2, f64, f64)> = Vec::new();
    for i in 0..n {
        let sd = seed + 13 * i as u64;
        let a = dmath::atan2(way[1], way[0]) + (rnd(sd, 1) - 0.5) * 2.6;
        let v = 1.4 + 3.4 * rnd(sd, 2);
        let up = 1.6 + 3.2 * rnd(sd, 3);
        let r = 1.6 + 3.4 * rnd(sd, 4) * rnd(sd, 5);
        // when it is on the floor it lies there a moment
        let fall = (up + (up * up + 2.0 * G * h).sqrt()) / G;
        let u = age.min(fall);
        let d = dirv(a);
        let q = [at[0] + d[0] * v * u, at[1] + d[1] * v * u];
        let z = (h + up * u - 0.5 * G * u * u).max(0.0);
        let lies = age - fall;
        if lies > 0.35 {
            continue;
        }
        let shrink = if lies > 0.0 { 1.0 - lies / 0.35 } else { 1.0 };
        let c = px(s.cam(), q, z);
        let flat = if lies > 0.0 { 0.6 } else { 1.0 };
        drops.push((super::kit::deep(s.cam(), q, z), c, r * (0.4 + 0.6 * shrink), flat));
    }
    drops.sort_by(|a, b| b.0.total_cmp(&a.0));
    for &(_, c, r, flat) in &drops {
        oval(arr, c, r + 1.3, r * flat + 1.3, INK, 1.0);
        oval(arr, c, r, r * flat, col, 1.0);
        if r > 2.6 {
            oval(
                arr,
                (c.0 - 0.3 * r, c.1 - 0.35 * r),
                0.35 * r,
                0.3 * r,
                super::kit::mix(col, WHITE, 0.6),
                1.0,
            );
        }
    }
}

/// Paint on the ball with its middle at `c`, `r` pixels: `much` of it (0 to 1) from the side `from` (a way on the
/// picture), with drops hanging off it.
#[allow(clippy::too_many_arguments)]
pub(super) fn coat(arr: &mut Img<f32>, c: P2, r: f64, from: P2, much: f64, col: V3, t: f64, seed: u64) {
    if much <= 0.02 {
        return;
    }
    let l = dist((0.0, 0.0), from).max(1e-6);
    let (ux, uy) = (from.0 / l, from.1 / l);
    let r = r - 0.5;
    // its edge is a few round lobes
    let level = 1.0 - 1.35 * much;
    let ph = 6.0 * rnd(seed, 1);
    let on = |dx: f64, dy: f64| -> bool {
        let (along, across) = ((dx * ux + dy * uy) / r, (-dx * uy + dy * ux) / r);
        along > level + 0.13 * dmath::sin(6.5 * across + ph) + 0.07 * dmath::sin(13.0 * across + 2.0 * ph)
    };
    round(c, r, r, |x, y, d| {
        let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
        if !on(dx, dy) {
            return;
        }
        let edge = [(1.6, 0.0), (-1.6, 0.0), (0.0, 1.6), (0.0, -1.6)]
            .iter()
            .any(|&(a, b)| !on(dx + a, dy + b));
        let col = if edge {
            super::kit::mix(col, INK, 0.55)
        } else if (dx + dy) / r > 0.75 {
            col.map(|v| 0.74 * v)
        } else if d > 0.35 && d < 0.55 && dx + dy < -0.75 * r {
            super::kit::mix(col, WHITE, 0.7)
        } else {
            col
        };
        super::kit::put(arr, x, y, col, 1.0);
    });
    // it drips
    for i in 0..3u64 {
        let a = 0.5 * PI + (i as f64 - 1.0) * 0.62 + 0.2 * (rnd(seed, 20 + i) - 0.5);
        let q = polar(c, a, r - 1.0);
        if !on(q.0 - c.0, q.1 - c.1) {
            continue;
        }
        let u = (t * 1.7 + rnd(seed, 30 + i)).rem_euclid(1.0);
        let long = 3.0 + 7.0 * u;
        line(arr, q, (q.0, q.1 + long), 5.0, INK, 1.0);
        oval(arr, (q.0, q.1 + long), 3.4, 3.8, INK, 1.0);
        line(arr, q, (q.0, q.1 + long), 2.8, col, 1.0);
        oval(arr, (q.0, q.1 + long), 2.2, 2.7, col, 1.0);
    }
}

/// The marks of a fast swing, behind the head at `tip` pixels from the hand: three thinning lines in the paint's colour.
fn swish(arr: &mut Img<f32>, s: &Scene<'_>, b: &Brush, side: f64, k: f64) {
    if k <= 0.05 {
        return;
    }
    for (i, back) in [0.12, 0.42, 0.74].iter().enumerate() {
        let r = b.tip - back * b.head;
        let long = (1.15 - 0.2 * i as f64) * k;
        let n = 12;
        let at = |j: usize| {
            let a = dirv(b.th - side * (0.24 + long * j as f64 / f64::from(n)));
            px(
                s.cam(),
                [b.at[0] + a[0] * r, b.at[1] + a[1] * r],
                (b.h - b.dip * r).max(0.05),
            )
        };
        for j in 0..n as usize {
            let w = 4.6 * (1.0 - j as f64 / f64::from(n));
            line(arr, at(j), at(j + 1), w + 1.6, INK, 0.7);
        }
        for j in 0..n as usize {
            let w = 4.6 * (1.0 - j as f64 / f64::from(n));
            line(arr, at(j), at(j + 1), w, b.col, 1.0);
        }
    }
}

/// The layers of it: the marks behind the brush, the paint on the enemy, the drops, the stars.
const MARKS: u32 = 0;
const COAT: u32 = 1;
const DROPS: u32 = 2;
const STARS: u32 = 3;
const DUST: u32 = 4;

impl Act for Standard {
    fn read(&mut self, e: &Event) {
        let blow = |at: W2, way: W2, paint: i64, big: bool| Blow {
            t: e.t,
            at,
            way,
            paint,
            big,
        };
        match e.kind.as_str() {
            "tb_wind" => self.swings.push((e.f(3), e.f(8), e.f(4))),
            "tb_splat" => self.splats.push(blow([e.f(3), e.f(4)], [e.f(5), 0.0], e.i(6), true)),
            "tb_look" if e.i(5) == 1 => self.says.push(Says {
                t: e.t,
                text: "HMM.".into(),
            }),
            "tb_bonk" => self
                .bonks
                .push(blow([e.f(3), e.f(4)], [e.f(5), e.f(6)], e.i(8), e.i(7) == 1)),
            "tb_slam" => self.slams.push(blow([e.f(3), e.f(4)], [0.0; 2], 0, e.i(6) == 1)),
            "tb_clip" => self.clips.push(blow([e.f(3), e.f(4)], [0.0; 2], 0, e.i(5) == 1)),
            "tb_says" => {
                let text = match e.i(3) {
                    0 => "YES.".to_string(),
                    2 => "VOILA.".to_string(),
                    _ => {
                        self.more.push((self.says.len(), e.i(6)));
                        String::new()
                    }
                };
                self.says.push(Says { t: e.t, text });
            }
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.beat = p.show.grid.beat;
        self.pal = Palette::new(p, k);
        for &(i, paint) in &self.more {
            self.says[i].text = format!("MORE {}.", self.pal.at(paint).name);
        }
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, q: &Pose) -> Option<Ball> {
        if own {
            let mut b = Ball::up(q.me_z);
            // it leans into its blows, and stands dead still when it thinks
            let (front, back) = self.down(t);
            let k = front.max(back);
            if k > 0.02 {
                b = b.squash(1.0 + 0.1 * k, 1.0 - 0.1 * k);
            }
            return Some(b);
        }
        let mut b = Ball::up(q.foe_z);
        // struck by the bristles: flattened, then it wobbles on the spot
        if let Some((_, age)) = last(&self.splats, t).filter(|(_, a)| *a < 0.7) {
            let w = dmath::exp(-5.5 * age) * dmath::cos(TAU * 4.0 * age);
            b = b.squash(1.0 - 0.24 * w, 1.0 + 0.2 * w);
            b.turn = 4.5 * (1.0 - dmath::exp(-4.0 * age)) * if age < 0.7 { 1.0 - ss(0.4, 0.7, age) } else { 0.0 };
        }
        if let Some((g, age)) = last(&self.bonks, t).filter(|(_, a)| *a < 3.0) {
            if q.does == 2 {
                // it flies, long and thin, and turns over
                let way = if g.way[0] - g.way[1] > 0.0 { 1.0 } else { -1.0 };
                let k = 1.0 - ss(0.0, 0.5, age);
                b = b.squash(1.0 + 0.2 * k, 1.0 - 0.14 * k);
                b.turn = way * 9.0 * age;
                b.lift = b.lift.max(0.35 * dmath::sin(PI * (age / 0.62).min(1.0)));
            } else if age < 0.5 {
                let w = dmath::exp(-6.0 * age);
                b = b.squash(1.0 + 0.2 * w, 1.0 - 0.16 * w);
            }
        }
        if let Some((g, age)) = last(&self.slams, t).filter(|(_, a)| *a < 0.45) {
            let w = dmath::exp(-9.0 * age) * dmath::cos(TAU * 4.5 * age);
            let k = if g.big { 0.32 } else { 0.24 };
            // flat against the ropes
            b = b.squash(1.0 - k * w, 1.0 + 0.8 * k * w);
        }
        (b != Ball::up(0.0)).then_some(b)
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut out = Vec::new();
        let d = |q: W2, h: f64| super::kit::deep(s.cam(), q, h);
        let foe = d(s.foe, R + s.foe_z);
        let me = d(s.me, R + s.me_z);
        out.push((f64::MAX, DUST));
        out.push((me.min(foe) + 0.0, MARKS));
        if matches!(s.pose.does, 1 | 2) {
            out.push((foe - 0.65, COAT));
        }
        out.push((me.min(foe) - 0.7, DROPS));
        out.push((me.min(foe) - 0.8, STARS));
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, fr: &mut Frame) {
        let t = s.t;
        let mut arr = fr.array();
        match layer {
            DUST => {
                if let Some((g, age)) = last(&self.slams, t) {
                    dust_ring(&mut arr, s.cam(), g.at, age, 0.45, if g.big { 11 } else { 7 }, 0.9, 77);
                }
            }
            MARKS => {
                if s.pose.mode == 1 {
                    let near = self.swings.iter().rev().find(|w| t >= w.0);
                    if let Some(&(_, t1, side)) = near {
                        let b = self.held(s, self.pal.at(s.pose.paint).wet);
                        if t < t1 + 0.12 {
                            let k = ss(t1 - 0.6 * SWING, t1 - 0.02, t) * (1.0 - ss(t1 + 0.02, t1 + 0.12, t));
                            swish(&mut arr, s, &b, side, k);
                        }
                    }
                }
            }
            COAT => {
                let (c, r) = (s.foe_px(), s.ball_r(s.foe));
                let hit = last(&self.splats, t);
                let bonk = last(&self.bonks, t);
                let (paint, from, much, seed) = match (hit, bonk) {
                    (h, Some((g, age))) if s.pose.does == 2 && h.is_none_or(|(h, _)| h.t < g.t) => {
                        // it lays its paint down as it flies: it has less and less
                        let d = (g.way[0] - g.way[1], g.way[0] + g.way[1]);
                        (g.paint, (-d.0, 0.6 - d.1), 0.8 - 0.35 * (age / 0.62).min(1.0), g.t)
                    }
                    (Some((h, age)), _) => {
                        let d = [s.was(s.k, h.t)[0] - h.at[0], s.was(s.k, h.t)[1] - h.at[1]];
                        let left = 1.0 - ss(1.4 * self.beat, 2.0 * self.beat, age);
                        let left = if s.pose.does == 1 { left.max(0.25) } else { left };
                        (
                            h.paint,
                            (d[0] - d[1], d[0] + d[1]),
                            0.72 * ss(0.0, 0.05, age) * left,
                            h.t,
                        )
                    }
                    _ => return,
                };
                coat(
                    &mut arr,
                    c,
                    r,
                    from,
                    much,
                    self.pal.at(paint).wet,
                    t,
                    (seed * 100.0) as u64,
                );
            }
            DROPS => {
                if let Some((g, age)) = last(&self.splats, t) {
                    let me = s.was(s.k, g.t);
                    let way = [g.at[0] - me[0], g.at[1] - me[1]];
                    splash(
                        &mut arr,
                        s,
                        g.at,
                        0.7,
                        way,
                        age,
                        self.pal.at(g.paint).wet,
                        16,
                        (g.t * 50.0) as u64,
                    );
                }
                if let Some((g, age)) = last(&self.bonks, t) {
                    splash(
                        &mut arr,
                        s,
                        g.at,
                        0.7,
                        g.way,
                        age,
                        self.pal.at(g.paint).wet,
                        if g.big { 18 } else { 9 },
                        (g.t * 60.0) as u64,
                    );
                }
            }
            _ => {
                for (all, big) in [(&self.bonks, 1.0), (&self.clips, 0.6)] {
                    if let Some((g, age)) = last(all, t).filter(|(g, a)| *a < 0.2 && (g.big || big > 0.9)) {
                        let me = s.was(s.k, g.t);
                        let c = px(s.cam(), [lerp(g.at[0], me[0], 0.38), lerp(g.at[1], me[1], 0.38)], 0.75);
                        let u = age / 0.2;
                        star(
                            &mut arr,
                            c,
                            8.0 * big,
                            if g.big { 46.0 } else { 36.0 } * big,
                            9,
                            u,
                            (g.t * 40.0) as u64,
                            WHITE,
                        );
                        if age < 0.07 {
                            oval(&mut arr, c, 13.0 * big, 12.0 * big, WHITE, 1.0);
                        }
                    }
                }
            }
        }
        write_back(&arr, fr);
    }

    fn after(&self, s: &Scene<'_>, arr: &mut Img<f32>, _drawn: &[DrawnBall]) {
        let i = self.says.partition_point(|q| q.t <= s.t + 1e-9);
        let Some(q) = i.checked_sub(1).map(|i| &self.says[i]) else {
            return;
        };
        let age = s.t - q.t;
        // (what it thinks is over before the BONK)
        let hmm = q.text == "HMM.";
        let long = if hmm { 0.8 * s.beat } else { PLATE };
        if age >= long || !matches!(s.pose.mode, 0..=3) {
            return;
        }
        let k = pop(age / 0.14) * (1.0 - ss(long - 0.08, long, age));
        let w = text_w(&q.text, 2) as f64 + 14.0;
        let c = Self::spot(s, w, hmm);
        plate(arr, &q.text, c, k, Some(s.me_px()));
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "tb_splat" => Some(1.4),
            "tb_bonk" => Some(if e.i(7) == 1 { 3.2 } else { 2.2 }),
            "tb_slam" => Some(if e.i(6) == 1 { 3.0 } else { 1.8 }),
            "tb_clip" if e.i(5) == 1 => Some(0.8),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "tb_slam").then(|| if e.i(6) == 1 { 1.3 } else { 0.9 })
    }
}

/// `Frame::set_array` without its way through `f64`: there are up to a dozen of these a frame.
pub(super) fn write_back(arr: &Img<f32>, fr: &mut Frame) {
    for (a, b) in arr.data.iter().zip(&mut fr.pil.data) {
        *b = *a as u8;
    }
}
