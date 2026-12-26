//! The Artist's standard attack: it turns the wrong way, the bristles come round (SPLAT), it stands back and tilts its head at
//! that, the hard end comes round (BONK), and the enemy flies, and paints. It never says a word (the owner's rule for every
//! fighter): a nod, a shake of the head or a lifted beret is what it thinks of its work.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Pose, Scene};
use super::gear::Brush;
use super::kit::{P2, W2, dirv, dist, dust_ring, lerp, line, oval, polar, pop, px, rnd, round, ss, star};
use super::paint::{INK, Palette};

/// Seconds the brush takes for its swing, and for its turn before the BONK (the engine's).
const SWING: f64 = 0.27;
const TURN: f64 = 0.2;
/// Seconds it nods (twice), shakes its head, has its beret off.
const NODS: f64 = 0.56;
const SHAKES: f64 = 0.74;
const LIFTS: f64 = 0.82;

const WHITE: V3 = [255.0; 3];
const SWEAT: V3 = [150.0, 222.0, 255.0];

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

/// The standard attack.
#[derive(Clone, Debug, Default)]
pub(super) struct Standard {
    /// When a swing began and lands, and which way round it goes.
    swings: Vec<(f64, f64, f64)>,
    splats: Vec<Blow>,
    bonks: Vec<Blow>,
    slams: Vec<Blow>,
    clips: Vec<Blow>,
    /// When it looks at the splat, and whether it thinks twice about it.
    looks: Vec<(f64, bool)>,
    /// When a stroke is done, and what it thinks of it: 0 good, 1 not enough, 2 a great one.
    verdicts: Vec<(f64, i64)>,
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

    /// How far its head leans to one side at `t` (radians): at its look at the splat, and when it shakes it.
    pub(super) fn tilt(&self, t: f64) -> f64 {
        let i = self.looks.partition_point(|q| q.0 <= t + 1e-9);
        if let Some((n, &(t0, twice))) = i.checked_sub(1).map(|i| (i, &self.looks[i])) {
            // (it is over before the BONK)
            let k = tilts((t - t0) / self.beat.max(1e-6));
            if k > 0.0 {
                return k * if twice { 0.46 } else { 0.24 } * if n % 2 == 0 { 1.0 } else { -1.0 };
            }
        }
        match self.verdict(t) {
            Some((1, age)) if age < SHAKES => {
                0.5 * dmath::sin(TAU * age / 0.33) * (1.0 - ss(0.62 * SHAKES, SHAKES, age))
            }
            Some((2, age)) => 0.2 * lifts(age),
            _ => 0.0,
        }
    }

    /// How deep it nods.
    fn nod(&self, t: f64) -> f64 {
        match self.verdict(t) {
            Some((0, age)) => nods(age),
            _ => 0.0,
        }
    }

    /// The last verdict and its age.
    fn verdict(&self, t: f64) -> Option<(i64, f64)> {
        let i = self.verdicts.partition_point(|q| q.0 <= t + 1e-9);
        i.checked_sub(1).map(|i| (self.verdicts[i].1, t - self.verdicts[i].0))
    }
}

/// A head that tilts, holds and comes back, `u` beats after it began: how far (0 to 1).
pub(super) fn tilts(u: f64) -> f64 {
    ss(0.0, 0.22, u) * (1.0 - ss(0.62, 0.8, u))
}

/// Two nods, `age` seconds after they began: how deep (0 to 1).
pub(super) fn nods(age: f64) -> f64 {
    if !(0.0..NODS).contains(&age) {
        return 0.0;
    }
    let v = dmath::sin(TAU * age / NODS);
    v * v
}

/// A beret that is lifted and put back: how high (0 to 1).
pub(super) fn lifts(age: f64) -> f64 {
    ss(0.0, 0.14, age) * (1.0 - ss(LIFTS - 0.18, LIFTS, age))
}

/// Pixels a beret is lifted.
pub(super) const DOFF: f64 = 23.0;

/// Somebody is in trouble: drops of sweat off the head of the ball at `c`, `r` big, `age` seconds in; `k` fades them.
pub(super) fn sweat(arr: &mut Img<f32>, c: P2, r: f64, age: f64, k: f64) {
    if k <= 0.05 {
        return;
    }
    const EACH: f64 = 0.4;
    for (i, a) in [-1.2, 0.72, -0.3, 1.2, -0.76, 0.26].into_iter().enumerate() {
        // (three at once, then the other three)
        let n = age / EACH - 0.5 * (i % 2) as f64;
        if n < 0.0 {
            continue;
        }
        let u = n.fract();
        let d = (dmath::sin(a), -dmath::cos(a));
        // up and out, and it begins to fall; its tail points back at the head
        let far = r + 13.0 + 26.0 * u;
        let at = (c.0 + d.0 * far, c.1 + d.1 * far + 13.0 * u * u);
        let size = 6.6 * k * (1.0 - 0.45 * u) * pop(u / 0.15);
        let tail = (at.0 - d.0 * 2.3 * size, at.1 - (d.1 - 0.9 * u) * 2.3 * size);
        for (g, col) in [(1.7, INK), (0.0, SWEAT)] {
            for j in 0..=5 {
                let v = f64::from(j) / 5.0;
                let w = size * (1.0 - 0.85 * v) + g;
                oval(arr, (lerp(at.0, tail.0, v), lerp(at.1, tail.1, v)), w, w, col, 1.0);
            }
        }
        oval(
            arr,
            (at.0 - 0.3 * size, at.1 - 0.3 * size),
            0.32 * size,
            0.32 * size,
            WHITE,
            1.0,
        );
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
            "tb_look" => self.looks.push((e.t, e.i(5) == 1)),
            "tb_bonk" => self
                .bonks
                .push(blow([e.f(3), e.f(4)], [e.f(5), e.f(6)], e.i(8), e.i(7) == 1)),
            "tb_slam" => self.slams.push(blow([e.f(3), e.f(4)], [0.0; 2], 0, e.i(6) == 1)),
            "tb_clip" => self.clips.push(blow([e.f(3), e.f(4)], [0.0; 2], 0, e.i(5) == 1)),
            "tb_verdict" => self.verdicts.push((e.t, e.i(3))),
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.beat = p.show.grid.beat;
        self.pal = Palette::new(p, k);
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
            if matches!(q.mode, 0..=3) {
                let k = self.nod(t);
                b.sx += 0.09 * k;
                b.sy -= 0.2 * k;
                b.turn = self.tilt(t);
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

    fn hat(&self, t: f64) -> (f64, f64) {
        match self.verdict(t) {
            Some((2, age)) => (0.0, DOFF * lifts(age)),
            _ => (0.0, -4.0 * self.nod(t)),
        }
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
