//! GLOW UP: two laps with silk, and the enemy is a cocoon; it splits, and the enemy has wings and feelers of its own. A bug zapper
//! comes down, and now there are two who cannot look away. The enemy is there first: BZZT, one held picture in black and white. The
//! moth looks at it, looks at the zapper, and goes in too.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{POST_H, R_BALL as R};

use super::act::{Act, Ball, Pose, Scene, is};
use super::body::{Held, eyes};
use super::draw::{dust_ring, puff, spring};
use super::kit::{
    CAGE, INK, P2, Pix, SILK, Sheet, Tone, W2, WHITE, ZAP, burst, deep, lerp, line, mix, px, rnd, specks, spline, ss,
};

/// Beats from the start (`bf_sim::brain::flugel::glow`).
const TIED: f64 = 0.75;
const SHUT: f64 = 2.0;
const HATCH: f64 = 3.0;
const LAMP: f64 = 3.5;
const BZZT: f64 = 6.0;
const DROP: f64 = 6.75;
const THUD: f64 = 7.0;
const TOO: f64 = 7.75;
const HIGH: f64 = 0.95;

/// How long its fur stays on end (seconds), and how long the second black-and-white picture is held.
const FRIZZ: f64 = 5.0;
const TOO_HELD: f64 = 0.13;

/// One GLOW UP.
#[derive(Clone, Copy, Debug, Default)]
struct Run {
    t0: f64,
    beat: f64,
    from: f64,
    cocoon: Option<f64>,
    hatch: Option<(f64, W2)>,
    lamp: Option<(f64, W2)>,
    bzzt: Option<(f64, f64)>,
    thud: Option<(f64, W2)>,
    too: Option<f64>,
    post: Option<(f64, W2)>,
    end: f64,
}

impl Run {
    fn b(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Glow {
    runs: Vec<Run>,
}

mod kind {
    pub(super) const SILK: u32 = 0;
    pub(super) const COCOON: u32 = 1;
    pub(super) const HUSK: u32 = 2;
    pub(super) const WINGS: u32 = 3;
    pub(super) const FEELERS: u32 = 4;
    pub(super) const ZAPPER: u32 = 5;
    pub(super) const BOLTS: u32 = 6;
    pub(super) const POST: u32 = 7;
}

impl Glow {
    fn run(&self, t: f64) -> Option<&Run> {
        self.runs
            .iter()
            .rev()
            .find(|r| t >= r.t0 + r.from * r.beat - 0.05 && t < r.end + 0.6)
    }

    /// How far its fur stands on end.
    pub(super) fn frizz(&self, t: f64) -> f64 {
        self.runs
            .iter()
            .filter_map(|r| r.too)
            .filter(|&q| t >= q)
            .map(|q| 1.0 - ss(0.75 * FRIZZ, FRIZZ, t - q))
            .fold(0.0, f64::max)
    }

    /// Whether the picture of ball `own` is a black-and-white one.
    fn shines_through(&self, t: f64, own: bool) -> bool {
        self.runs.iter().any(|r| {
            if own {
                r.too.is_some_and(|q| (q..q + TOO_HELD).contains(&t))
            } else {
                r.bzzt.is_some_and(|q| t >= q.0 && t < q.1.min(r.end))
            }
        })
    }

    /// The violet light in the ring (0..1).
    fn violet(&self, t: f64) -> f64 {
        self.run(t)
            .and_then(|r| r.lamp.map(|q| ss(0.0, 0.3, t - q.0) * (1.0 - ss(0.0, 0.3, t - r.end))))
            .unwrap_or(0.0)
    }
}

/// Where the middle of the zapper hangs on the picture; it comes down on its chain and goes up again.
fn hangs(s: &Scene<'_>, r: &Run, at: W2, t1: f64) -> P2 {
    let c = px(s.cam(), at, R + HIGH);
    let age = s.t - t1;
    let down = (age / 0.28).clamp(0.0, 1.0);
    let up = ss(0.05, 0.45, s.t - r.end);
    (
        c.0 + 2.5 * dmath::sin(3.2 * age) * (1.0 - up),
        c.1 - 20.0 - 330.0 * (1.0 - down * down) - 330.0 * up
            + 9.0 * spring((age - 0.28).max(0.0), 3.0, 6.0) * ss(0.27, 0.28, age),
    )
}

/// A little wing of the enemy's own: `f` how open, `k` how big, on the side `s`.
fn winglet(sh: &mut Sheet, c: P2, s: f64, f: f64, k: f64, tone: Tone) {
    let to = |pts: &[P2]| -> Vec<P2> {
        spline(pts, true, 4)
            .iter()
            .map(|q| {
                (
                    c.0 + k * s * (18.0 + (q.0 - 18.0) * f),
                    c.1 + k * (q.1 - 0.35 * (1.0 - f) * (q.0 - 18.0)),
                )
            })
            .collect()
    };
    sh.solid(
        &to(&[
            (18.0, 4.0),
            (40.0, 1.0),
            (50.0, 8.0),
            (46.0, 20.0),
            (34.0, 23.0),
            (20.0, 13.0),
        ]),
        [mix(tone[0], tone[2], 0.3), tone[0], tone[2]],
        1,
    );
    sh.solid(
        &to(&[
            (17.0, -6.0),
            (32.0, -25.0),
            (52.0, -29.0),
            (59.0, -14.0),
            (44.0, 2.0),
            (20.0, 3.0),
        ]),
        tone,
        2,
    );
    for (x, y, r) in [(47.0, -16.0, 4.0), (39.0, 12.0, 3.0)] {
        let q = (
            c.0 + k * s * (18.0 + (x - 18.0) * f),
            c.1 + k * (y - 0.35 * (1.0 - f) * (x - 18.0)),
        );
        sh.oval(q, k * r * f.max(0.4), k * r, [255.0, 242.0, 160.0]);
    }
}

/// The zapper with its lower middle at `c`.
fn zapper(sh: &mut Sheet, c: P2, bright: f64) {
    let q = |x: f64, y: f64| (c.0 + x, c.1 + y);
    sh.solid(
        &[q(-26.0, -34.0), q(-14.0, -46.0), q(14.0, -46.0), q(26.0, -34.0)],
        CAGE,
        2,
    );
    sh.rect(c.0 - 22.0, c.1 - 34.0, 45, 58, [34.0, 26.0, 78.0]);
    // three fat tubes, and the fine wire before them
    for i in -1..=1 {
        let x = 14.0 * f64::from(i);
        sh.rect(c.0 + x - 4.0, c.1 - 32.0, 9, 54, mix(ZAP[0], WHITE, 0.25 * bright));
        sh.rect(c.0 + x - 2.0, c.1 - 32.0, 5, 54, mix(ZAP[1], WHITE, bright));
    }
    for i in 0..7 {
        sh.rect(c.0 - 23.0, c.1 - 29.0 + 8.0 * f64::from(i), 47, 1, CAGE[0]);
    }
    sh.solid(&[q(-26.0, 24.0), q(26.0, 24.0), q(20.0, 32.0), q(-20.0, 32.0)], CAGE, 2);
}

/// A crooked spark from `a` to `b`.
pub(super) fn spark(arr: &mut Pix, a: P2, b: P2, seed: u64, col: V3) {
    let n = 5;
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let pts: Vec<P2> = (0..=n)
        .map(|i| {
            let u = f64::from(i) / f64::from(n);
            let w = if i == 0 || i == n {
                0.0
            } else {
                0.34 * (rnd(seed, i as u64) - 0.5)
            };
            (a.0 + dx * u - dy * w, a.1 + dy * u + dx * w)
        })
        .collect();
    for (w, c) in [(5.0, INK), (3.0, col), (1.2, WHITE)] {
        for s in pts.windows(2) {
            line(arr, s[0], s[1], w, c, 1.0);
        }
    }
}

/// A ball's inside as an X-ray: what was light is dark, what was dark shines.
fn negative(arr: &mut Pix, c: P2, rp: f64) {
    let r = rp - 1.0;
    for y in (c.1 - r).floor() as i64..=(c.1 + r).ceil() as i64 {
        for x in (c.0 - r).floor() as i64..=(c.0 + r).ceil() as i64 {
            let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
            if dx * dx + dy * dy > r * r || x < 0 || y < 0 || x >= arr.w as i64 || y >= arr.h as i64 {
                continue;
            }
            let i = (y as usize * arr.w + x as usize) * 3;
            let l = (f64::from(arr.data[i]) + f64::from(arr.data[i + 1]) + f64::from(arr.data[i + 2])) / 765.0;
            // hard: bone or no bone
            let u = ss(0.42, 0.72, 1.0 - l);
            let col = mix([16.0, 14.0, 44.0], [236.0, 246.0, 255.0], u);
            for (to, c) in arr.data[i..i + 3].iter_mut().zip(col) {
                *to = c as f32;
            }
        }
    }
}

impl Act for Glow {
    fn read(&mut self, e: &Event) {
        if e.kind == "fhb_start" {
            self.runs.push(Run {
                t0: e.f(3),
                beat: e.f(4),
                from: e.f(6),
                end: f64::INFINITY,
                ..Run::default()
            });
            return;
        }
        let Some(r) = self.runs.last_mut() else { return };
        let at = || [e.f(3), e.f(4)];
        match e.kind.as_str() {
            "fhb_cocoon" => r.cocoon = Some(e.t),
            "fhb_hatch" => r.hatch = Some((e.t, at())),
            "fhb_lamp" => r.lamp = Some((e.t, at())),
            "fhb_bzzt" => r.bzzt = Some((e.t, e.f(5))),
            "fhb_thud" => r.thud = Some((e.t, at())),
            "fhb_too" => r.too = Some(e.t),
            "fhb_post" => r.post = Some((e.t, at())),
            "fhb_end" => r.end = e.t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        for r in &mut self.runs {
            r.end = r.end.min(if p.t_ko.is_finite() { p.t_ko + 0.1 } else { 1e9 });
        }
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let r = self.run(t).filter(|r| t < r.end)?;
        let b = r.b(t);
        if own || pose.foe_is == 0 {
            return None;
        }
        let mut q = Ball::of_foe(pose);
        match pose.foe_is {
            is::COCOON => {
                // something moves in there
                let w = ss(SHUT, HATCH, b);
                let x = dmath::sin(TAU * (2.0 + 3.0 * w) * (b - SHUT)) * (0.03 + 0.07 * w);
                q = q.squash(1.0 - x, 1.0 + x);
            }
            is::HANGS => q.near = 0.4,
            is::BZZT => q.near = 1.4,
            is::DROPS if b >= THUD => {
                let v = spring((b - THUD) * r.beat, 5.0, 8.0);
                q = q.squash(1.0 + 0.2 * v, 1.0 - 0.24 * v);
            }
            _ => {}
        }
        Some(q)
    }

    fn hold(&self, s: &Scene<'_>, h: &mut Held) {
        let Some(r) = self.run(s.t).filter(|r| s.t < r.end) else {
            return;
        };
        let b = r.b(s.t);
        let (me, foe) = (s.me_px(), s.foe_px());
        let d = (foe.0 - me.0, foe.1 - me.1);
        let flap = |hz: f64, deep: f64| 1.0 - deep * (0.5 - 0.5 * dmath::cos(TAU * hz * b));
        if b < SHUT && r.post.is_none() {
            // (round and round: as round the lamp)
            let v = super::body::speed(s, s.k, s.t);
            let way = super::body::heading(v);
            *h = Held {
                feel: 0.3,
                look: eyes(d),
                head: way,
                rot: way,
                open: [flap(4.0, 0.4); 2],
                ..Held::default()
            };
        } else if b < LAMP || r.post.is_some() {
            *h = Held {
                feel: 0.6,
                look: eyes(d),
                open: [flap(1.0, 0.3); 2],
                ..Held::default()
            };
        } else if b < BZZT {
            // the light
            let at = r.lamp.map_or(me, |q| hangs(s, r, q.1, q.0));
            *h = Held {
                feel: 1.0,
                look: eyes((at.0 - me.0, at.1 - me.1)),
                head: 0.18 * (at.0 - me.0).signum(),
                open: [flap(2.0, 0.5); 2],
                ..Held::default()
            };
        } else if b < TOO - 0.35 {
            // down at what was its friend; up at the light
            let up = ss(THUD + 0.1, THUD + 0.2, b);
            let at = r.lamp.map_or(me, |q| hangs(s, r, q.1, q.0));
            let (l0, l1) = (eyes(d), eyes((at.0 - me.0, at.1 - me.1)));
            *h = Held {
                feel: if b < DROP { -1.0 } else { lerp(-2.0, 1.0, up) },
                look: (lerp(1.3 * l0.0, l1.0, up), lerp(1.4 * l0.1, l1.1, up)),
                open: [flap(2.0, 0.45); 2],
                ..Held::default()
            };
        } else {
            let at = r.lamp.map_or(me, |q| hangs(s, r, q.1, q.0));
            let to = eyes((at.0 - me.0, at.1 - me.1));
            let hit = r.too.is_some_and(|q| s.t >= q);
            *h = Held {
                feel: if hit { 0.0 } else { -1.0 },
                look: to,
                head: if hit { 0.0 } else { 0.5 * (at.0 - me.0).signum() },
                daze: hit,
                open: [if hit { 1.1 } else { flap(5.0, 0.5) }; 2],
                ..Held::default()
            };
        }
    }

    fn glass(&self, _p: &PictureCtx, t: f64, own: bool, was: V3) -> Option<V3> {
        let r = self.run(t).filter(|r| t < r.end)?;
        if own {
            return None;
        }
        // singed for a moment
        let hit = r.bzzt?.0;
        (t > hit).then(|| {
            mix(
                was,
                [92.0, 84.0, 104.0],
                0.75 * (1.0 - ss(0.7, 1.0, (t - hit) / (3.0 * r.beat))),
            )
        })
    }

    fn inside(&self, _p: &PictureCtx, t: f64, own: bool, arr: &mut Pix, s: P2, rp: f64) {
        if self.shines_through(t, own) {
            negative(arr, s, rp);
        }
    }

    fn paint(&self, p: &PictureCtx, _k: usize, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let u = self.violet(c.t);
        let Some(at) = self.run(c.t).and_then(|r| r.lamp).filter(|_| u > 0.0) else {
            return;
        };
        let k = if p.dark_floor() > 0.5 { 0.6 } else { 1.0 };
        for (i, q) in col.iter_mut().enumerate() {
            let (dx, dz) = (c.sxp[i] - at.1[0], c.szp[i] - at.1[1]);
            let d = (dx * dx + dz * dz).sqrt();
            let l = (ic[i][0] + ic[i][1] + ic[i][2]) / 3.0;
            *q = if d < 2.35 {
                let a = if d < 1.45 { 0.58 } else { 0.36 };
                mix(*q, [112.0, 128.0, 255.0].map(|x| x * l.clamp(0.75, 1.1)), a * u * k)
            } else {
                mix(*q, [30.0, 18.0, 74.0].map(|x| x * l.clamp(0.6, 1.0)), 0.46 * u)
            };
        }
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let t = s.t;
        let mut all = Vec::new();
        let foe = &s.f.fs[1 - s.k];
        let d = deep(s.cam(), s.foe, foe.paint_h.unwrap_or(R + s.foe_z)) - foe.air_bias;
        // (its feelers it keeps)
        if foe.vis && self.runs.iter().any(|r| r.hatch.is_some_and(|q| t >= q.0)) {
            all.push((d + 0.015, kind::FEELERS));
        }
        let Some(r) = self.run(t) else { return all };
        let b = r.b(t);
        if let Some((_, at)) = r.post {
            all.push((deep(s.cam(), at, POST_H) - 0.4, kind::POST));
            return all;
        }
        if r.from == 0.0 && b < SHUT + 0.2 && t < r.end {
            all.push((d - 0.75, kind::SILK));
        }
        if r.from == 0.0 && b >= TIED && r.hatch.is_none_or(|q| t < q.0) && t < r.end {
            all.push((d - 0.05, kind::COCOON));
        }
        if let Some((t1, at)) = r.hatch {
            if t < t1 + 0.8 {
                all.push((deep(s.cam(), at, R) - 0.4, kind::HUSK));
            }
            if r.thud.is_none_or(|q| t < q.0 + 0.1) && foe.vis && t < r.end {
                all.push((d + 0.02, kind::WINGS));
            }
        }
        if let Some((_, at)) = r.lamp {
            all.push((deep(s.cam(), at, R + HIGH) + 0.3, kind::ZAPPER));
            all.push((f64::MIN, kind::BOLTS));
        }
        all
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Pix) {
        let t = s.t;
        let (c, rp) = (s.foe_px(), s.ball_r(s.foe));
        let k = rp / 22.0;
        if layer == kind::FEELERS {
            // on whatever it wears
            let singed = self.runs.iter().any(|r| r.bzzt.is_some_and(|q| t >= q.0));
            let col = if singed {
                [96.0, 62.0, 74.0]
            } else {
                [226.0, 96.0, 160.0]
            };
            let grown = self.runs[0].hatch.map_or(1.0, |q| ((t - q.0) / 0.18).min(1.0));
            let v = super::body::speed(s, 1 - s.k, t - 0.05);
            let (lx, ly) = ((-0.03 * v.0).clamp(-9.0, 9.0), (-0.02 * v.1).clamp(-5.0, 7.0));
            let mut sh = Sheet::new((c.0, c.1 - 46.0 * k), 34.0 * k);
            for w in [-1.0, 1.0] {
                let q = |x: f64, y: f64, l: f64| {
                    (
                        c.0 + k * (w * x * grown + lx * l),
                        c.1 - k * (36.0 + y * grown - ly * l),
                    )
                };
                let crooked = if singed && w > 0.0 { 0.55 } else { 1.0 };
                let pts = spline(
                    &[
                        q(5.0, 0.0, 0.0),
                        q(9.0, 15.0 * crooked, 0.5),
                        q(18.0, 21.0 * crooked, 1.0),
                    ],
                    false,
                    5,
                );
                sh.path(&pts, 1.8, col);
                sh.oval(pts[pts.len() - 1], 3.0, 3.0, mix(col, WHITE, 0.3));
            }
            sh.stamp(arr, s.pale);
            return;
        }
        let Some(r) = self.run(t) else { return };
        let b = r.b(t);
        match layer {
            kind::SILK => {
                // from its behind to the enemy, and the last laps in the air
                let me = s.me_px();
                let n = 22;
                let mut last = me;
                for i in 1..n {
                    let ago = 0.016 * f64::from(i);
                    if r.b(t - ago) < 0.0 {
                        break;
                    }
                    let q = px(s.cam(), s.was(s.k, t - ago), R + 0.35);
                    let u = f64::from(i) / f64::from(n);
                    // it is pulled tight round the enemy
                    let q = (lerp(q.0, c.0, 0.5 * u * u), lerp(q.1, c.1, 0.5 * u * u));
                    line(arr, last, q, 4.0 - 1.4 * u, INK, 1.0);
                    line(arr, last, q, 2.0 - 0.8 * u, SILK[if i % 4 == 0 { 2 } else { 1 }], 1.0);
                    last = q;
                }
            }
            kind::COCOON => {
                let u = ss(TIED, SHUT, b);
                let w = ss(SHUT, HATCH, b);
                let sq = dmath::sin(TAU * (2.0 + 3.0 * w) * (b - SHUT)) * (0.03 + 0.07 * w) * ss(SHUT, SHUT + 0.1, b);
                let mut sh = Sheet::new(c, 50.0 * k);
                let (rx, ry) = (29.0 * k * (1.0 - sq), 35.0 * k * (1.0 + sq));
                if u > 0.98 {
                    let pts: Vec<P2> = (0..28)
                        .map(|i| {
                            let a = TAU * f64::from(i) / 28.0;
                            // an egg, a little pointed at the top
                            let y = dmath::sin(a);
                            (c.0 + rx * dmath::cos(a) * (1.0 + 0.1 * y), c.1 - 3.0 * k + ry * y)
                        })
                        .collect();
                    sh.solid(&pts, SILK, 3);
                }
                // band after band
                let n = 11;
                for i in 0..n {
                    if f64::from(i) > u * f64::from(n) {
                        break;
                    }
                    let h = -0.9 + 1.8 * ((f64::from(i) * 0.618).fract());
                    let x = rx * (1.0 - h * h).max(0.05).sqrt();
                    let y = c.1 - 3.0 * k + ry * h;
                    let tilt = 5.0 * k * if i % 2 == 0 { 1.0 } else { -1.0 };
                    let pts = spline(
                        &[(c.0 - x, y - tilt), (c.0, y + 5.0 * k), (c.0 + x, y + tilt)],
                        false,
                        6,
                    );
                    sh.path(&pts, 4.4 * k, SILK[2]);
                    let up: Vec<P2> = pts.iter().map(|q| (q.0, q.1 - 1.0)).collect();
                    sh.path(&up, 2.8 * k, SILK[usize::from(i % 3 == 0)]);
                }
                sh.stamp(arr, s.pale);
                if w > 0.35 {
                    // light through the cracks
                    let q = |x: f64, y: f64| (c.0 + k * x, c.1 + k * y);
                    let pts = [
                        q(-3.0, -36.0),
                        q(4.0, -24.0),
                        q(-4.0, -12.0),
                        q(5.0, 0.0),
                        q(-2.0, 12.0),
                    ];
                    let m = 1 + (4.0 * ss(0.35, 0.95, w)) as usize;
                    for w in pts[..m.min(5)].windows(2) {
                        line(arr, w[0], w[1], 4.4, INK, 1.0);
                        line(arr, w[0], w[1], 2.4, [255.0, 206.0, 234.0], 1.0);
                    }
                }
            }
            kind::HUSK => {
                let Some((t1, at)) = r.hatch else { return };
                let age = t - t1;
                let q = px(s.cam(), at, R);
                if r.from == 0.0 {
                    let mut sh = Sheet::new(q, 110.0 * k);
                    let u = (age / 0.8).min(1.0);
                    for w in [-1.0, 1.0] {
                        // two halves of an egg
                        let far = w * 62.0 * (1.0 - (1.0 - u) * (1.0 - u));
                        let y = -70.0 * u * (1.0 - u) + 24.0 * u;
                        let th = w * 1.9 * u;
                        let m = k * (1.0 - ss(0.75, 1.0, u));
                        let pts: Vec<P2> = [
                            (3.0, -35.0),
                            (18.0, -27.0),
                            (28.0, -4.0),
                            (24.0, 18.0),
                            (8.0, 31.0),
                            (3.0, 22.0),
                            (9.0, 12.0),
                            (1.0, 0.0),
                            (8.0, -12.0),
                            (0.0, -22.0),
                        ]
                        .iter()
                        .map(|p| {
                            let g = super::kit::turned((w * p.0, p.1), th);
                            (q.0 + far + m * g.0, q.1 + y + m * g.1)
                        })
                        .collect();
                        sh.solid(&pts, SILK, 2);
                    }
                    sh.stamp(arr, s.pale);
                }
                if age < 0.11 {
                    burst(arr, q, 40.0 * (0.7 + 2.7 * age), 10, 0.2, [255.0, 206.0, 234.0]);
                }
                specks(
                    arr,
                    q,
                    age,
                    0.7,
                    22,
                    76.0,
                    300,
                    &[SILK[0], WHITE, [255.0, 170.0, 214.0]],
                );
            }
            kind::WINGS => {
                let Some((t1, _)) = r.hatch else { return };
                let grown = 1.0 + 0.4 * spring((t - t1).max(0.0), 3.0, 6.0) - (1.0 - ((t - t1) / 0.12).min(1.0));
                let singed = r.bzzt.is_some_and(|q| t >= q.0);
                let col = s.p.col[1 - s.k];
                // in its own colour, with a blush
                let base = mix(mix(col, WHITE, 0.35), [255.0, 150.0, 200.0], 0.35);
                let tone = if singed {
                    [[92.0, 70.0, 78.0], [140.0, 116.0, 120.0], [52.0, 38.0, 50.0]]
                } else {
                    [base, mix(base, WHITE, 0.5), mix(base, INK, 0.35)]
                };
                let f = if singed {
                    0.85
                } else {
                    0.78 + 0.22 * dmath::cos(TAU * 3.0 * b)
                };
                let mut sh = Sheet::new(c, 78.0 * k);
                for w in [-1.0, 1.0] {
                    winglet(&mut sh, c, w, f, k * 1.12 * grown.max(0.05), tone);
                }
                sh.stamp(arr, s.pale);
            }
            kind::ZAPPER => {
                let Some((t1, at)) = r.lamp else { return };
                let q = hangs(s, r, at, t1);
                line(arr, (q.0, -4.0), (q.0, q.1 - 46.0), 4.0, INK, 1.0);
                line(arr, (q.0, -4.0), (q.0, q.1 - 46.0), 1.4, [150.0, 150.0, 172.0], 1.0);
                let busy = self.shines_through(t, false) || self.shines_through(t, true);
                let mut sh = Sheet::new((q.0, q.1 - 6.0), 46.0);
                zapper(&mut sh, q, if busy { 1.0 } else { 0.0 });
                sh.stamp(arr, s.pale);
                // it hums: violet dashes round it
                for i in 0..10 {
                    let a = TAU * (f64::from(i) + 0.5 * f64::from((t * 5.0) as i64 as i32 % 2)) / 10.0;
                    let d = (dmath::cos(a), dmath::sin(a));
                    let (p, z) = (40.0, 48.0);
                    let (p, z) = (
                        (q.0 + p * d.0, q.1 - 6.0 + 1.1 * p * d.1),
                        (q.0 + z * d.0, q.1 - 6.0 + 1.1 * z * d.1),
                    );
                    if d.1 > -0.75 {
                        line(arr, p, z, 4.4, INK, 1.0);
                        line(arr, p, z, 2.4, ZAP[usize::from(busy)], 1.0);
                    }
                }
            }
            kind::BOLTS => self.bolts(s, r, arr),
            _ => {
                if let Some((t1, at)) = r.post {
                    // the post has wings now
                    let q = px(s.cam(), at, POST_H - 0.2);
                    let age = t - t1;
                    let grown = ((age / 0.14).min(1.0) + 0.3 * spring((age - 0.14).max(0.0), 3.0, 6.0))
                        * (1.0 - ss(0.0, 0.3, t - r.end));
                    if grown > 0.05 {
                        let mut sh = Sheet::new(q, 60.0);
                        let base = [255.0, 176.0, 214.0];
                        for w in [-1.0, 1.0] {
                            let f = 0.75 + 0.25 * dmath::cos(TAU * 3.0 * b);
                            let tone = [base, mix(base, WHITE, 0.5), mix(base, INK, 0.35)];
                            winglet(&mut sh, (q.0 - w * 12.0, q.1), w, f, 0.9 * grown, tone);
                        }
                        sh.stamp(arr, s.pale);
                    }
                }
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "fhb_hatch" => Some(0.6),
            "fhb_bzzt" => Some(1.0),
            "fhb_thud" => Some(0.8),
            "fhb_too" => Some(0.3),
            _ => None,
        }
    }
}

impl Glow {
    /// Sparks, smoke, dust.
    fn bolts(&self, s: &Scene<'_>, r: &Run, arr: &mut Pix) {
        let t = s.t;
        let Some((t1, at)) = r.lamp else { return };
        let q = hangs(s, r, at, t1);
        for own in [false, true] {
            let c = if own { s.me_px() } else { s.foe_px() };
            let rp = s.ball_r(s.foe) * 1.5;
            if self.shines_through(t, own) {
                // eight crooked sparks, new ones four times a beat; the picture itself stands still
                let n = if own { 3 } else { 8 };
                let j = (t / (0.25 * r.beat)).floor() as u64;
                for i in 0..n {
                    let a = TAU * i as f64 / n as f64 + 0.5 * rnd(j, i);
                    let d = (dmath::cos(a), dmath::sin(a));
                    let l = 1.0 + 0.55 * rnd(j + 7, i);
                    let (p, w) = (
                        (c.0 + rp * d.0, c.1 + rp * d.1),
                        (c.0 + rp * (1.0 + 0.6 * l) * d.0, c.1 + rp * (1.0 + 0.6 * l) * d.1),
                    );
                    spark(arr, p, w, 31 * j + i, [170.0, 190.0, 255.0]);
                }
                for (i, x) in [-14.0, 0.0, 14.0].into_iter().enumerate() {
                    spark(
                        arr,
                        (q.0 + x, q.1 + 6.0),
                        (c.0 + 0.7 * x, c.1 - 0.6 * rp),
                        17 * j + i as u64,
                        [255.0, 250.0, 190.0],
                    );
                }
            }
        }
        if let Some((_, t3)) = r.bzzt {
            // it smokes all the way down
            if t > t3 - 0.05 {
                for i in 0..6 {
                    let v = (t - t3 + 0.13 * f64::from(i)) / 0.8;
                    if (0.0..1.0).contains(&v) {
                        let g = px(s.cam(), s.was(1 - s.k, t - 0.5 * v), R + s.foe_z);
                        let x = 6.0 * dmath::sin(TAU * (v + 0.3 * f64::from(i)));
                        puff(
                            arr,
                            (g.0 + x, g.1 - 26.0 - 40.0 * v),
                            7.0 * (1.0 - v),
                            [120.0, 112.0, 134.0],
                            1.0,
                        );
                    }
                }
            }
        }
        if let Some((t2, g)) = r.thud {
            dust_ring(arr, s.cam(), g, t - t2, 0.5, 10, 1.4, 340);
            let c = px(s.cam(), g, 0.6);
            // what is left of its wings
            specks(
                arr,
                c,
                t - t2,
                0.9,
                18,
                60.0,
                341,
                &[[92.0, 70.0, 78.0], [140.0, 116.0, 120.0], [255.0, 170.0, 214.0]],
            );
        }
    }
}
