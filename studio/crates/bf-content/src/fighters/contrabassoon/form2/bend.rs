//! THERE'S YOUR PROBLEM in the picture: a folded pipe, the instrument's own shape, unfolds across the ring; the enemy goes in
//! at the mouth as a ball and round the bends as a bulge with its number on it; it sticks; the pipe behind it swells and
//! turns red, run by run; the plumber looks into the bell, a duck falls out, and BANG.
//!
//! The pipe's way is the engine's ([`PATH`]), across and down the screen, mirrored by `m`.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::ring::PictureCtx;

use super::act::{Act, Ball, Pose, Scene, is, was};
use super::kit::{
    self, FOAM, HOT, INK, P2, Pix, RED, STEEL, W2, WATER, WHITE, crown, deep, dist, drops, duck, edge, fill, lerp,
    lerp_p, line, mix, oval, polar, pop, px, rnd, screen, ss, star, step_from, word,
};

/// The pipe's corners as the engine has them (`bf_sim::brain::cfagott::bend::PATH`), for `m` = 1: the mouth, three runs, the
/// bell.
const PATH: [[f64; 2]; 8] = [
    [2.2, -1.15],
    [-2.0, -1.15],
    [-2.0, -0.4],
    [2.0, -0.4],
    [2.0, 0.35],
    [-2.0, 0.35],
    [-2.0, 1.1],
    [-0.9, 1.1],
];
/// How thick the pipe is, and how thick where it is about to burst (pixels).
const THICK: f64 = 18.0;
const FAT: f64 = 29.0;
/// How high its middle is over the floor (units).
const HIGH: f64 = 0.28;
/// Seconds it takes to fold up again.
const FOLDS: f64 = 0.5;
/// The corners it is drawn round, in pixels.
const TIGHT: f64 = 7.0;

/// One of them.
#[derive(Clone, Debug)]
struct One {
    t0: f64,
    m: f64,
    /// When the enemy is in the mouth.
    t_in: f64,
    /// When the bulge sticks, and when the pipe bursts.
    stuck: f64,
    bang: f64,
    with: bool,
    duck: f64,
    end: f64,
    bends: Vec<(f64, W2)>,
}

/// THERE'S YOUR PROBLEM's part of the picture.
#[derive(Default)]
pub(super) struct Pipe {
    k: usize,
    beat: f64,
    all: Vec<One>,
}

/// Its layers: the four runs, each with the bend before it, the mouth, the bell, what comes out of it.
mod kind {
    pub(super) const RUN: u32 = 0;
    pub(super) const MOUTH: u32 = 10;
    pub(super) const BELL: u32 = 11;
    pub(super) const BULGE: u32 = 12;
    pub(super) const BLAST: u32 = 13;
    pub(super) const DUCK: u32 = 14;
}

/// Corner `i` of the pipe in the ring.
fn corner(m: f64, i: usize) -> W2 {
    screen(m * PATH[i][0], PATH[i][1])
}

/// The runs: from which corner to which.
const RUNS: [(usize, usize); 4] = [(0, 1), (2, 3), (4, 5), (6, 7)];

impl One {
    /// Its length up to each corner (pixels on the picture).
    fn miles(&self, cam: &Cam) -> [f64; 8] {
        let mut out = [0.0; 8];
        for i in 1..8 {
            out[i] = out[i - 1] + dist(px(cam, corner(self.m, i - 1), HIGH), px(cam, corner(self.m, i), HIGH));
        }
        out
    }

    /// From where to where it is there at `t` (shares of its length): it unfolds from the mouth, and folds up into the bell.
    fn there(&self, t: f64, beat: f64) -> (f64, f64) {
        let on = ss(self.t0, self.t0 + 0.75 * beat, t);
        let off = ss(self.end - FOLDS, self.end, t);
        (off, on)
    }

    /// How far the red has come along it (a share of the way to the bulge), and how hard it shakes.
    fn heat(&self, t: f64) -> (f64, f64) {
        if t < self.stuck || !self.stuck.is_finite() {
            return (0.0, 0.0);
        }
        let u = ((t - self.stuck) / (self.bang - self.stuck).max(0.1)).clamp(0.0, 1.0);
        if t >= self.bang {
            return (1.0, 0.0);
        }
        (dmath::pow(u, 0.8), 0.25 + 0.75 * u * u)
    }
}

/// The colour of the pipe where it is `h` hot.
fn tone(h: f64) -> [V3; 3] {
    std::array::from_fn(|i| mix(RED[i], HOT[i], h))
}

impl Pipe {
    fn now(&self, t: f64) -> Option<&One> {
        self.all.iter().find(|o| t >= o.t0 && t < o.end)
    }

    /// The pipe from `a` to `b` pixels of its length, by its corners: small steps, so that it can swell and glow on the way.
    fn stretch(&self, s: &Scene<'_>, o: &One, a: f64, b: f64, arr: &mut Pix) {
        let cam = s.cam();
        let miles = o.miles(cam);
        let all = miles[7];
        let (from, to) = o.there(s.t, s.beat);
        let (a, b) = (a.max(from * all), b.min(to * all));
        if b - a < 0.5 {
            return;
        }
        let (heat, shiver) = o.heat(s.t);
        // the red goes as far as the third bend, where the bulge is
        let hot = heat * miles[6];
        let cool = 1.0 - ss(o.bang + 0.1, o.end - 0.3, s.t);
        let n = ((b - a) / 5.0).ceil().max(1.0) as i64;
        let shake = (
            2.0 * shiver * dmath::sin(67.0 * s.t),
            1.4 * shiver * dmath::sin(81.0 * s.t),
        );
        // rounded corners: a point near a corner is pulled to its inside
        let at = |d: f64| -> P2 {
            let i = (1..8).find(|&i| d <= miles[i]).unwrap_or(7);
            let (p, q) = (px(cam, corner(o.m, i - 1), HIGH), px(cam, corner(o.m, i), HIGH));
            let mut c = lerp_p(p, q, (d - miles[i - 1]) / (miles[i] - miles[i - 1]).max(1e-6));
            for (j, &mile) in miles.iter().enumerate().take(7).skip(1) {
                let e = (d - mile).abs();
                if e < TIGHT {
                    let (x, y, z) = (
                        px(cam, corner(o.m, j - 1), HIGH),
                        px(cam, corner(o.m, j), HIGH),
                        px(cam, corner(o.m, j + 1), HIGH),
                    );
                    let (l0, l1) = (dist(x, y).max(1e-6), dist(z, y).max(1e-6));
                    let k = 0.25 * (TIGHT - e) * (TIGHT - e) / TIGHT;
                    c.0 += k * ((x.0 - y.0) / l0 + (z.0 - y.0) / l1);
                    c.1 += k * ((x.1 - y.1) / l0 + (z.1 - y.1) / l1);
                }
            }
            (c.0 + shake.0, c.1 + shake.1)
        };
        let look = |d: f64| -> (f64, f64) {
            // (how hot, how thick)
            let h = if d < hot {
                cool * (0.55 + 0.45 * ss(hot, hot - 60.0, d))
            } else {
                0.0
            };
            let fat = if s.t < o.bang { h } else { 0.0 };
            let beat = 1.0 + 0.05 * fat * dmath::sin(40.0 * s.t - 0.05 * d);
            (h, lerp(THICK, FAT, fat) * beat)
        };
        let pts: Vec<(P2, f64, f64)> = (0..=n)
            .map(|i| {
                let d = lerp(a, b, i as f64 / n as f64);
                let (h, w) = look(d);
                (at(d), h, w)
            })
            .collect();
        for w in pts.windows(2) {
            line(arr, w[0].0, w[1].0, w[0].2 + 4.0, INK, 1.0);
        }
        for w in pts.windows(2) {
            kit::bar_in(arr, w[0].0, w[1].0, w[0].2, tone(w[0].1));
        }
    }

    /// The silver bend between runs, from corner `i` to the next, with its two collars.
    fn bend(&self, s: &Scene<'_>, o: &One, i: usize, arr: &mut Pix) {
        let cam = s.cam();
        let miles = o.miles(cam);
        let (from, to) = o.there(s.t, s.beat);
        if to * miles[7] < miles[i + 1] || from * miles[7] > miles[i] {
            return;
        }
        let (p, q) = (px(cam, corner(o.m, i), HIGH), px(cam, corner(o.m, i + 1), HIGH));
        let (heat, shiver) = o.heat(s.t);
        let past = heat * miles[6] > miles[i];
        let fat = if past && s.t < o.bang { 5.0 } else { 0.0 };
        let w = THICK + 5.0 + fat;
        let dx = 2.0 * shiver * dmath::sin(67.0 * s.t);
        let out = if q.0 > 180.0 { 1.0 } else { -1.0 };
        let (p, q) = ((p.0 + dx, p.1), (q.0 + dx, q.1));
        // round the outside
        let mid = (0.5 * (p.0 + q.0), 0.5 * (p.1 + q.1));
        let r = 0.5 * dist(p, q);
        let n = 8;
        let arc: Vec<P2> = (0..=n)
            .map(|j| {
                let a = -PI / 2.0 + PI * f64::from(j) / f64::from(n);
                (mid.0 + out * 0.72 * r * dmath::cos(a), mid.1 + r * dmath::sin(a))
            })
            .collect();
        for v in arc.windows(2) {
            line(arr, v[0], v[1], w + 4.0, INK, 1.0);
        }
        for v in arc.windows(2) {
            line(arr, v[0], v[1], w, STEEL[1], 1.0);
        }
        for v in arc.windows(2).take(4) {
            let up = |c: P2| (c.0 - 1.5 * out, c.1 - 0.22 * w);
            line(arr, up(v[0]), up(v[1]), 0.3 * w, STEEL[2], 1.0);
        }
        for v in arc.windows(2).skip(5) {
            let down = |c: P2| (c.0, c.1 + 0.3 * w);
            line(arr, down(v[0]), down(v[1]), 0.24 * w, STEEL[0], 1.0);
        }
        // collars with rivets
        for c in [p, q] {
            let x = c.0 - 2.0 * out;
            line(arr, (x, c.1 - 0.62 * w), (x, c.1 + 0.62 * w), 8.0, INK, 1.0);
            line(arr, (x, c.1 - 0.56 * w), (x, c.1 + 0.56 * w), 5.0, STEEL[2], 1.0);
            oval(arr, (x, c.1 - 0.36 * w), 1.4, 1.4, STEEL[0], 1.0);
            oval(arr, (x, c.1 + 0.36 * w), 1.4, 1.4, STEEL[0], 1.0);
        }
    }

    /// An open end: a silver funnel at `c` that opens to `way` (+1 right, -1 left), `wide` pixels tall. `burst`: how far it is
    /// torn open.
    fn funnel(arr: &mut Pix, c: P2, way: f64, wide: f64, k: f64, burst: f64) {
        if k < 0.05 {
            return;
        }
        let (h, l) = (0.5 * wide * k, 20.0 * k);
        let w = 0.5 * THICK * k;
        let q = |x: f64, y: f64| (c.0 + way * x, c.1 + y);
        let shape = [
            q(-3.0, -w - 1.0),
            q(0.45 * l, -0.62 * h - 1.0),
            q(l, -h),
            q(l, h),
            q(0.45 * l, 0.62 * h + 1.0),
            q(-3.0, w + 1.0),
        ];
        edge(arr, &shape, 4.0, INK, 1.0);
        fill(arr, &shape, STEEL[1], 1.0);
        fill(
            arr,
            &[
                q(-3.0, -w - 1.0),
                q(0.45 * l, -0.62 * h - 1.0),
                q(l, -h),
                q(l, -0.5 * h),
                q(-3.0, -0.35 * w),
            ],
            STEEL[2],
            1.0,
        );
        fill(
            arr,
            &[q(-3.0, 0.5 * w), q(l, 0.55 * h), q(l, h), q(0.45 * l, 0.62 * h + 1.0)],
            STEEL[0],
            1.0,
        );
        let m = q(l, 0.0);
        let rx = (9.0 + 4.0 * burst) * k;
        oval(arr, m, rx + 3.6, h + 3.6, INK, 1.0);
        oval(arr, m, rx + 2.0, h + 2.0, STEEL[2], 1.0);
        oval(arr, m, rx - 0.6, h - 1.0, INK, 1.0);
        if burst > 0.0 {
            // torn into tongues
            for i in 0..7 {
                let a = -PI / 2.0 + PI * (f64::from(i) + 0.5) / 7.0;
                let (y, x) = (h * dmath::sin(a), rx * 0.4);
                let tip = q(l + x + 22.0 * burst * dmath::cos(a), y * (1.0 + 0.7 * burst));
                let tri = [q(l + x, y - 0.16 * h), tip, q(l + x, y + 0.16 * h)];
                edge(arr, &tri, 3.0, INK, 1.0);
                fill(arr, &tri, if i % 2 == 0 { STEEL[2] } else { STEEL[1] }, 1.0);
            }
        }
    }

    /// The enemy in the pipe: a bulge in its band of colour, with its number.
    fn bulge(&self, s: &Scene<'_>, o: &One, arr: &mut Pix) {
        let c = px(s.cam(), s.foe, HIGH);
        let (heat, shiver) = o.heat(s.t);
        let hurry = s.t < o.stuck;
        let throb = if hurry {
            0.0
        } else {
            dmath::sin(7.0 * PI * (s.t - o.stuck) / s.beat / 2.0)
        };
        let (rx, ry) = (
            26.0 + 2.0 * throb + if hurry { 4.0 } else { 0.0 } + 5.0 * heat,
            21.0 - 1.5 * throb + 5.0 * heat,
        );
        let c = (
            c.0 + 2.2 * shiver * dmath::sin(67.0 * s.t),
            c.1 - 2.0 + 1.6 * shiver * dmath::sin(81.0 * s.t),
        );
        let col = tone(0.75 * heat);
        oval(arr, (c.0, c.1 + 1.0), rx + 2.4, ry + 2.8, INK, 1.0);
        oval(arr, c, rx, ry, col[1], 1.0);
        kit::round(c, rx, ry, |x, y, d| {
            let (u, v) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
            if d > 0.5 && 0.4 * u + 0.9 * v < -0.55 {
                kit::put(arr, x, y, col[2], 1.0);
            } else if d > 0.62 && 0.3 * u + 0.9 * v > 0.6 {
                kit::put(arr, x, y, col[0], 1.0);
            }
        });
        // its band
        let band = s.p.col[1 - s.k];
        for i in 0..40 {
            let a = f64::from(i) / 40.0 * 2.0 * PI;
            let q = |a: f64| (c.0 + (rx - 5.0) * dmath::cos(a), c.1 + (ry - 4.5) * dmath::sin(a));
            line(arr, q(a), q(a + 2.0 * PI / 40.0), 3.4, band, 1.0);
        }
        let hp = s.p.hp_at(1 - s.k, s.t.min(s.p.t_ko));
        let hp = (hp * 10.0).ceil().max(0.0) as i64;
        word(arr, &hp.to_string(), c, 1, 1.0, [WHITE, WHITE], 0.95);
        // two eyes would be too many: a pair of cracks where it presses
        if heat > 0.55 {
            for i in 0..4 {
                let a = 0.5 + 1.6 * f64::from(i);
                let from = (c.0 + 0.8 * rx * dmath::cos(a), c.1 + 0.8 * ry * dmath::sin(a));
                let far = 10.0 * (heat - 0.45);
                line(arr, from, polar(from, a + 0.4, far), 2.0, INK, 1.0);
                let spray = polar(
                    from,
                    a,
                    6.0 + 16.0 * (heat - 0.5) * (1.0 + dmath::sin(50.0 * s.t + f64::from(i))),
                );
                line(arr, from, spray, 4.4, INK, 1.0);
                line(arr, from, spray, 2.2, FOAM, 1.0);
            }
        }
    }

    /// The bang: flash, foam out of the bell after the enemy.
    fn blast(&self, s: &Scene<'_>, o: &One, arr: &mut Pix) {
        let cam = s.cam();
        let age = s.t - o.bang;
        let bell = px(cam, corner(o.m, 7), HIGH);
        let mouth = (bell.0 + 22.0 * o.m, bell.1);
        if age < 0.55 {
            // a trunk of water, torn off behind the enemy
            let u = (age / 0.55).clamp(0.0, 1.0);
            let far = if o.with {
                (o.m * (s.foe_px().0 - mouth.0)).clamp(0.0, 230.0)
            } else {
                230.0 * (age / 0.12).min(1.0)
            };
            let head = (mouth.0 + o.m * far, if o.with { s.foe_px().1 } else { mouth.1 + 6.0 });
            let tail = lerp_p(mouth, head, ss(0.25, 1.0, u));
            let w = 40.0 * (1.0 - 0.6 * u);
            if dist(tail, head) > 6.0 {
                line(arr, tail, head, w + 5.0, INK, 1.0);
                kit::bar_in(arr, tail, head, w, WATER);
                line(arr, tail, head, 0.34 * w, FOAM, 1.0);
                for i in 0..9 {
                    let v = (f64::from(i) + 0.5) / 9.0;
                    let q = lerp_p(tail, head, v);
                    let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                    let r = (0.2 * w + 3.0) * (0.7 + 0.5 * rnd(i as u64, 6));
                    let c = (q.0, q.1 + side * 0.48 * w);
                    oval(arr, c, r + 1.8, r + 1.8, INK, 1.0);
                }
                for i in 0..9 {
                    let v = (f64::from(i) + 0.5) / 9.0;
                    let q = lerp_p(tail, head, v);
                    let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                    let r = (0.2 * w + 3.0) * (0.7 + 0.5 * rnd(i as u64, 6));
                    oval(arr, (q.0, q.1 + side * 0.48 * w), r, r, FOAM, 1.0);
                }
            }
        }
        if age < 0.2 {
            star(arr, mouth, 16.0, 78.0, 11, age / 0.2, 31, WHITE);
            let c = 30.0 * (1.0 - age / 0.2);
            oval(arr, mouth, c, c, WHITE, 1.0);
        }
        let at = step_from(corner(o.m, 7), if o.m > 0.0 { -PI / 4.0 } else { 0.75 * PI }, 0.8, 0.0);
        let way = if o.m > 0.0 { -PI / 4.0 } else { 0.75 * PI };
        drops(arr, cam, at, 0.4, age, 0.75, 22, 3.6, 1.3, Some(way), 13);
        if age < 0.3 {
            let c = px(cam, at, 0.0);
            crown(
                arr,
                c,
                30.0 + 40.0 * age,
                20.0 + 26.0 * age,
                26.0 * (1.0 - age / 0.3),
                9,
                true,
                0.1,
            );
        }
    }

    /// The duck: out of the bell, on the floor, and there it stays.
    fn duck(s: &Scene<'_>, o: &One) -> Option<(P2, f64, f64, f64)> {
        let t = s.t;
        if t < o.duck {
            return None;
        }
        let bell = corner(o.m, 7);
        let way = if o.m > 0.0 { -PI / 4.0 } else { 0.75 * PI };
        let land = step_from(step_from(bell, way, 1.1, 0.0), PI / 4.0, 0.62, 0.0);
        let from = step_from(bell, way, 0.6, 0.0);
        let u = ((t - o.duck) / 0.36).min(1.0);
        let q = kit::lerp2(from, land, u);
        let mut z = HIGH * (1.0 - u) + 2.6 * u * (1.0 - u);
        let mut th = dmath::TAU * u * o.m;
        if u >= 1.0 {
            th = 0.0;
            // the bang lifts it off the floor, and it comes down again as it was
            let age = t - o.bang;
            if (0.0..0.5).contains(&age) {
                z = 5.0 * age * (0.5 - age) * 4.0;
            }
        }
        let k = pop(((t - o.duck) / 0.12).min(1.0)) * (1.0 - ss(o.end - 0.15, o.end, t));
        Some((px(s.cam(), q, z), deep(s.cam(), q, 0.3 + z), th, k))
    }
}

impl Act for Pipe {
    fn read(&mut self, e: &Event) {
        let at = |i: usize| [e.f(i), e.f(i + 1)];
        if e.kind == "cfb_start" {
            self.all.push(One {
                t0: e.t,
                m: e.f(3),
                t_in: f64::INFINITY,
                stuck: f64::INFINITY,
                bang: f64::INFINITY,
                with: false,
                duck: f64::INFINITY,
                end: f64::INFINITY,
                bends: Vec::new(),
            });
            return;
        }
        let Some(o) = self.all.last_mut() else { return };
        match e.kind.as_str() {
            "cfb_in" => {
                o.t_in = e.f(3);
                o.bang = e.f(4);
            }
            "cfb_bend" => o.bends.push((e.t, at(4))),
            "cfb_stuck" => {
                o.stuck = e.t;
                o.bang = e.f(5);
            }
            "cfb_duck" => o.duck = e.t,
            "cfb_bang" => {
                o.bang = e.t;
                o.with = e.i(7) == 1;
            }
            "cfb_end" => o.end = e.t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.k = k;
        self.beat = p.show.grid.beat;
        for o in &mut self.all {
            if o.end.is_infinite() {
                o.end = p.t_ko + 30.0;
            }
        }
    }

    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let o = self.now(t)?;
        if own {
            // it looks in: longer and longer
            if pose.does == super::act::does::PEERS {
                let u = ss(o.duck - 0.8, o.duck, t);
                return Some(Ball::up(pose.up).squash(1.0 - 0.12 * u, 1.0 + 0.16 * u));
            }
            return None;
        }
        let mut b = Ball::of_foe(pose);
        if pose.foe_is == is::PIPED {
            b.hidden = true;
            return Some(b);
        }
        if t >= o.t_in - 0.12 && t < o.t_in + 0.05 {
            // in it goes, thin and long
            let u = ss(o.t_in - 0.12, o.t_in, t);
            return Some(b.squash(1.0 + 0.3 * u, 1.0 - 0.4 * u));
        }
        if o.with && t >= o.bang && t < o.bang + 0.15 {
            // (it is not to be seen before it is out of the bell)
            let q = was(p, 1 - self.k, t);
            let past = o.m * (q[0] - q[1]) * std::f64::consts::FRAC_1_SQRT_2 - PATH[7][0];
            b.hidden = past < 0.1;
        }
        if o.with && t >= o.bang && t < o.bang + 0.35 {
            let u = 1.0 - (t - o.bang) / 0.35;
            return Some(b.squash(1.0 + 0.4 * u, 1.0 - 0.25 * u));
        }
        None
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let (cam, t) = (s.cam(), s.t);
        let Some(o) = self.now(t) else {
            return Vec::new();
        };
        let mut all = Vec::new();
        for (i, r) in RUNS.iter().enumerate() {
            let a = PATH[r.0];
            all.push((deep(cam, screen(0.0, a[1] + 0.25), HIGH), kind::RUN + i as u32));
        }
        all.push((deep(cam, corner(o.m, 0), HIGH) - 0.12, kind::MOUTH));
        all.push((deep(cam, corner(o.m, 7), HIGH) - 0.12, kind::BELL));
        if s.pose.foe_is == is::PIPED && t < o.bang {
            all.push((deep(cam, s.foe, HIGH) - 0.3, kind::BULGE));
        }
        if t >= o.bang && t < o.bang + 0.8 {
            all.push((deep(cam, corner(o.m, 7), HIGH) - 0.4, kind::BLAST));
        }
        if let Some((_, d, ..)) = Self::duck(s, o) {
            all.push((d - 0.1, kind::DUCK));
        }
        all
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Pix) {
        let t = s.t;
        let Some(o) = self.now(t) else { return };
        let cam = s.cam();
        let miles = o.miles(cam);
        let (from, to) = o.there(t, s.beat);
        match layer {
            kind::MOUTH => {
                let k = pop(ss(o.t0, o.t0 + 0.2, t)) * (1.0 - ss(0.0, 0.15, from));
                // it gulps when the enemy goes in
                let gulp = 1.0 + 0.3 * (1.0 - ((t - o.t_in).abs() / 0.14).min(1.0));
                Self::funnel(arr, px(cam, corner(o.m, 0), HIGH), o.m, 50.0 * gulp, k, 0.0);
            }
            kind::BELL => {
                let k = pop(ss(0.93, 1.0, to)) * (1.0 - ss(o.end - 0.12, o.end, t));
                let (heat, shiver) = o.heat(t);
                let mut c = px(cam, corner(o.m, 7), HIGH);
                c.0 += 2.0 * shiver * dmath::sin(67.0 * t);
                let swell = if t < o.bang { 1.0 + 0.12 * heat } else { 1.0 };
                let burst = if t >= o.bang { 1.0 } else { 0.0 };
                Self::funnel(arr, c, o.m, 56.0 * swell, k, burst);
            }
            kind::BULGE => self.bulge(s, o, arr),
            kind::BLAST => self.blast(s, o, arr),
            kind::DUCK => {
                if let Some((c, _, th, k)) = Self::duck(s, o) {
                    duck(arr, c, k, o.m > 0.0, th);
                }
            }
            i => {
                let (a, b) = RUNS[i as usize];
                self.stretch(s, o, miles[a], miles[b], arr);
                if a > 0 {
                    // the bend before it lies over both
                    self.bend(s, o, a - 1, arr);
                }
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "cfb_swing" if e.i(3) == 1 => Some(0.5),
            "cfb_bend" => Some(0.35),
            "cfb_bang" => Some(1.5),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "cfb_bang").then_some(0.7)
    }
}
