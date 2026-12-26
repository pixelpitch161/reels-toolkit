//! LOOSE THREAD: a red Christmas jumper comes down over the enemy; the moth has the end of a loose thread and flies round with
//! it; row after row goes, the enemy spins, its empty sleeves fly; the last stitch holds, and then it does not. The moth wears
//! the wool from then on.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{POST_H, R_BALL as R};

use super::act::{Act, Scene, is};
use super::body::{Held, eyes, heading, speed};
use super::draw::{dust_ring, spring};
use super::kit::{
    CREAM, INK, P2, Pix, Sheet, W2, WHITE, WOOL, burst, deep, dist, lerp, line, mix, px, rnd, specks, spline, ss,
    turned,
};

/// Beats from the start (`bf_sim::brain::flugel::thread`).
const ON: f64 = 1.0;
const GRAB: f64 = 2.0;
const PULLS: f64 = 2.5;
const LAST: f64 = 5.5;
const PING: f64 = 6.0;
const ROWS: f64 = 12.0;
/// The green of the pattern.
const GREEN: [f64; 3] = [60.0, 156.0, 92.0];

/// One LOOSE THREAD.
#[derive(Clone, Copy, Debug, Default)]
struct Run {
    t0: f64,
    beat: f64,
    /// It is on; it fell on a post instead.
    on: Option<f64>,
    post: Option<(f64, W2)>,
    /// The moth has the end, on this side; the last stitch; it gave, here, that way.
    grab: Option<(f64, f64)>,
    last: Option<f64>,
    ping: Option<(f64, W2, W2)>,
    end: f64,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Thread {
    runs: Vec<Run>,
    sleeves: Vec<(f64, W2, i64)>,
}

mod kind {
    pub(super) const FALLS: u32 = 0;
    pub(super) const WORN: u32 = 1;
    pub(super) const BEHIND: u32 = 2;
    pub(super) const PILE: u32 = 3;
    pub(super) const WOOL: u32 = 4;
    pub(super) const POST: u32 = 5;
    pub(super) const HITS: u32 = 6;
}

impl Thread {
    fn run(&self, t: f64) -> Option<&Run> {
        self.runs.iter().rev().find(|r| t >= r.t0 - 0.2 && t < r.end + 1.4)
    }

    /// How many scarves long its scarf is.
    pub(super) fn scarves(&self, t: f64) -> usize {
        self.runs
            .iter()
            .filter(|r| r.ping.is_some_and(|q| t > q.0 + 0.9 * r.beat))
            .count()
    }
}

impl Run {
    fn b(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }

    /// How many rows are left.
    fn rows(&self, t: f64) -> f64 {
        if self.ping.is_some_and(|q| t >= q.0) {
            return 0.0;
        }
        (ROWS - 4.0 * (self.b(t) - PULLS)).clamp(1.0, ROWS)
    }

    /// How far down the ball it still reaches (pixels from the middle of a ball of 22).
    fn hem(&self, t: f64) -> f64 {
        lerp(-17.5, 6.5, self.rows(t) / ROWS)
    }

    fn worn(&self, t: f64) -> bool {
        self.on.is_some_and(|q| t >= q) && self.ping.is_none_or(|q| t < q.0) && t < self.end
    }
}

/// A sleeve from the shoulder `p` outward along `a` (radians, 0 to the right), `len` pixels long, `droop` how it hangs.
fn sleeve(sh: &mut Sheet, p: P2, a: f64, len: f64, droop: f64, k: f64) {
    let d = (dmath::cos(a), dmath::sin(a));
    let at = |u: f64| (p.0 + k * len * u * d.0, p.1 + k * (len * u * d.1 + droop * u * u));
    let pts: Vec<P2> = (0..=6).map(|i| at(f64::from(i) / 6.0)).collect();
    let w = 11.0 * k;
    sh.path(&pts, w, WOOL[2]);
    let up: Vec<P2> = pts.iter().map(|q| (q.0 - 0.6, q.1 - 1.0)).collect();
    sh.path(&up, w - 2.0, WOOL[0]);
    let up: Vec<P2> = pts.iter().map(|q| (q.0 - 1.0, q.1 - 0.32 * w)).collect();
    sh.path(&up, 1.4, WOOL[1]);
    // its cuff
    let (q, e) = (at(0.86), at(1.0));
    sh.line(q, e, w + 1.0, CREAM);
}

/// The pattern of the jumper at `(x, y)` (`y` from the collar down).
fn knit(x: f64, y: f64) -> [f64; 3] {
    let z = ((x.rem_euclid(8.0)) - 4.0).abs();
    let r = y - 0.5 * z;
    if (3.0..5.2).contains(&r) || (13.0..15.2).contains(&r) {
        CREAM
    } else if (8.6..10.6).contains(&y) && x.rem_euclid(6.0) < 3.0 {
        GREEN
    } else if (17.6..19.2).contains(&y) && x.rem_euclid(4.0) < 2.0 {
        WOOL[1]
    } else {
        WOOL[0]
    }
}

/// The whole jumper with nobody in it, `c` its middle.
fn empty(sh: &mut Sheet, c: P2, k: f64, flap: f64, th: f64) {
    let on = |x: f64, y: f64| {
        let q = turned((x, y), th);
        (c.0 + k * q.0, c.1 + k * q.1)
    };
    for s in [-1.0, 1.0] {
        let a = if s > 0.0 { 0.0 } else { dmath::PI } + th;
        sleeve(sh, on(15.0 * s, -11.0), a - s * flap, 27.0, 6.0, k);
    }
    let body = [
        (-18.0, -17.0),
        (-7.0, -19.0),
        (7.0, -19.0),
        (18.0, -17.0),
        (19.0, 17.0),
        (-19.0, 17.0),
    ];
    let pts: Vec<P2> = body.iter().map(|q| on(q.0, q.1)).collect();
    sh.solid(&pts, WOOL, 2);
    for y in -16..16_i32 {
        for x in -17..=17_i32 {
            let c = knit(f64::from(x), f64::from(y) + 17.0);
            if c != WOOL[0] {
                let q = on(f64::from(x), f64::from(y));
                sh.rect(q.0, q.1, 1, 1, c);
            }
        }
    }
    sh.line(on(-19.0, 16.0), on(19.0, 16.0), 3.0 * k, CREAM);
    sh.oval(on(0.0, -18.0), 9.0 * k, 3.6 * k, CREAM);
    sh.oval(on(0.0, -18.4), 6.0 * k, 1.8 * k, WOOL[2]);
}

/// A tangle of wool: `n` pixels of it round `c`.
fn tangle(arr: &mut Pix, c: P2, rx: f64, ry: f64, u: f64, seed: u64) {
    let n = (40.0 * u) as usize;
    if n < 3 {
        return;
    }
    let pts: Vec<P2> = (0..n)
        .map(|i| {
            let a = 2.1 * i as f64 + 1.3 * rnd(seed, i as u64);
            let r = 0.35 + 0.65 * rnd(seed + 5, i as u64);
            (c.0 + rx * r * dmath::cos(a), c.1 + ry * r * dmath::sin(1.27 * a))
        })
        .collect();
    let pts = spline(&pts, false, 6);
    for (w, dy, col) in [(4.6, 1.0, INK), (2.8, 0.0, WOOL[2]), (1.6, -0.6, WOOL[0])] {
        for s in pts.windows(2) {
            line(arr, (s[0].0, s[0].1 + dy), (s[1].0, s[1].1 + dy), w, col, 1.0);
        }
    }
}

impl Act for Thread {
    fn read(&mut self, e: &Event) {
        if e.kind == "fha_start" {
            self.runs.push(Run {
                t0: e.f(3),
                beat: e.f(4),
                end: f64::INFINITY,
                ..Run::default()
            });
            return;
        }
        if e.kind == "fha_sleeve" {
            self.sleeves.push((e.t, [e.f(3), e.f(4)], e.i(5)));
            return;
        }
        let Some(r) = self.runs.last_mut() else { return };
        match e.kind.as_str() {
            "fha_on" => r.on = Some(e.t),
            "fha_post" => r.post = Some((e.t, [e.f(3), e.f(4)])),
            "fha_thread" => r.grab = Some((e.t, e.f(4))),
            "fha_last" => r.last = Some(e.t),
            "fha_ping" => r.ping = Some((e.t, [e.f(3), e.f(4)], [e.f(5), e.f(6)])),
            "fha_end" => r.end = e.t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, _k: usize) {
        for r in &mut self.runs {
            // (a fight can end in the middle of it)
            r.end = r.end.min(if p.t_ko.is_finite() { p.t_ko + 0.2 } else { 1e9 });
        }
    }

    fn hold(&self, s: &Scene<'_>, h: &mut Held) {
        let Some(r) = self.run(s.t) else { return };
        let b = r.b(s.t);
        let (me, foe) = (s.me_px(), s.foe_px());
        let d = (foe.0 - me.0, foe.1 - me.1);
        let look = eyes(d);
        let flap = |hz: f64, deep: f64| 1.0 - deep * (0.5 - 0.5 * dmath::cos(TAU * hz * b));
        *h = if b < ON {
            // what is that up there
            Held {
                feel: 0.8,
                look: (0.6 * look.0, -3.0),
                open: [flap(2.0, 0.3); 2],
                ..Held::default()
            }
        } else if r.post.is_some() {
            Held {
                feel: -2.0,
                look,
                open: [flap(2.0, 0.4); 2],
                ..Held::default()
            }
        } else if b < GRAB {
            // a thread! it cannot look away
            let u = ss(ON, ON + 0.3, b);
            Held {
                feel: 1.0,
                look: (1.4 * look.0, 1.4 * look.1),
                head: 0.45 * u * heading(d),
                rot: 0.15 * u * heading(d),
                open: [flap(4.0, 0.35); 2],
                ..Held::default()
            }
        } else if b < PING {
            let v = speed(s, s.k, s.t);
            let away = heading((-d.0, -d.1));
            let going = if (v.0 * v.0 + v.1 * v.1).sqrt() > 25.0 {
                heading(v)
            } else {
                away
            };
            // at the last stitch it only pulls, with all it has
            let u = ss(LAST - 0.25, LAST + 0.05, b);
            let mut w = (going - away).rem_euclid(TAU);
            if w > dmath::PI {
                w -= TAU;
            }
            let way = away + w * (1.0 - u);
            Held {
                feel: lerp(0.4, -1.0, u),
                look: (-1.2 * look.0, -1.2 * look.1),
                shut: if b > LAST + 0.05 { 1.0 } else { 0.0 },
                head: 0.8 * way,
                rot: way,
                open: [flap(if b > LAST { 8.0 } else { 4.0 }, 0.55); 2],
                ..Held::default()
            }
        } else {
            let x = b - PING;
            let tumble = -0.9 * dmath::exp(-3.0 * x) * dmath::cos(9.0 * x);
            Held {
                feel: 0.4,
                look: (0.0, 2.2),
                daze: x < 0.5,
                // its arms full of wool
                shut: if (0.7..1.6).contains(&x) { 1.0 } else { 0.0 },
                rot: tumble,
                head: 0.6 * tumble,
                open: [flap(1.0, 0.3); 2],
                ..Held::default()
            }
        };
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let t = s.t;
        let mut all = Vec::new();
        let Some(r) = self.run(t) else { return all };
        let d = deep(s.cam(), s.foe, s.f.fs[1 - s.k].paint_h.unwrap_or(R + s.foe_z)) - s.f.fs[1 - s.k].air_bias;
        let b = r.b(t);
        if b < ON && r.on.is_none_or(|q| t < q) && t < r.end {
            all.push((d - 0.6, kind::FALLS));
        }
        if r.worn(t) {
            all.push((d + 0.01, kind::BEHIND));
            all.push((d - 0.01, kind::WORN));
        }
        if r.grab.is_some_and(|q| t >= q.0) && t < r.end + 1.4 {
            all.push((f64::MAX, kind::PILE));
        }
        if r.grab.is_some_and(|q| t >= q.0) && r.ping.is_none_or(|q| t < q.0 + 0.45) && t < r.end {
            // in front of both
            let me = deep(s.cam(), s.me, R + s.me_z);
            all.push((d.min(me) - 0.03, kind::WOOL));
        }
        if let Some((_, at)) = r.post {
            all.push((deep(s.cam(), at, POST_H) - 0.4, kind::POST));
        }
        all.push((f64::MIN, kind::HITS));
        all
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Pix) {
        let t = s.t;
        let Some(r) = self.run(t) else { return };
        let (c, rp) = (s.foe_px(), s.ball_r(s.foe));
        let k = rp / 22.0;
        let b = r.b(t);
        match layer {
            kind::FALLS => {
                let u = b.clamp(0.0, 1.0);
                let y = c.1 - 330.0 * (1.0 - u * u) - 4.0;
                let sway = (1.0 - u) * 9.0 * dmath::sin(9.0 * u);
                let mut sh = Sheet::new((c.0 + sway, y), 52.0 * k);
                empty(
                    &mut sh,
                    (c.0 + sway, y),
                    k,
                    0.9 * (1.0 - 0.6 * u) + 0.25 * dmath::sin(26.0 * u),
                    0.02 * sway,
                );
                sh.stamp(arr, s.pale);
            }
            kind::BEHIND | kind::WORN => self.worn(s, r, arr, layer == kind::BEHIND),
            kind::PILE => {
                // what is off already lies about
                let off = 1.0 - r.rows(t) / ROWS;
                let at = r.ping.map_or(s.foe, |q| q.1);
                let q = px(s.cam(), at, 0.0);
                // (then the moth has all of it)
                let left = r.ping.map_or(1.0, |q| 1.0 - ss(0.5, 0.9, (t - q.0) / r.beat));
                tangle(arr, (q.0, q.1 + 11.0), 46.0, 14.0, off * left, 5);
            }
            kind::WOOL => {
                // from the row that is going to the moth's feet
                let side = r.grab.map_or(1.0, |q| q.1);
                let me = s.me_px();
                let v = (c.0 - me.0, c.1 - me.1);
                let l = dist(me, c).max(1.0);
                let to = (me.0 + 24.0 * v.0 / l, me.1 + 24.0 * v.1 / l);
                if let Some((t1, at, _)) = r.ping.filter(|q| t >= q.0) {
                    // it is off: the end whips home
                    let u = ((t - t1) / 0.32).min(1.0);
                    let from = px(s.cam(), at, R);
                    let from = (lerp(from.0, to.0, u), lerp(from.1, to.1, u));
                    wool(arr, from, to, 9.0 * (1.0 - u), 5.0, t);
                    return;
                }
                let taut = r.last.map_or(0.0, |q| ss(0.0, 0.1, t - q));
                let y = r.hem(t);
                let spin = s.pose.spin * TAU;
                let x = 21.0 * (0.4 + 0.6 * dmath::cos(spin).abs()) * -side.signum();
                let from = if taut > 0.0 {
                    (c.0 + k * 20.0 * -v.0 / l, c.1 + k * -10.0)
                } else {
                    (c.0 - k * x, c.1 + k * y)
                };
                let hum = if taut > 0.9 {
                    1.6 * dmath::sin(TAU * 14.0 * t)
                } else {
                    0.0
                };
                wool(arr, from, to, 5.0 * (1.0 - taut) + hum, 6.0 - 5.0 * taut, t);
                // its feet hold it
                super::kit::round(to, 3.6, 3.0, |x, y, _| super::kit::put(arr, x, y, CREAM, 1.0));
            }
            kind::POST => {
                if let Some((t1, at)) = r.post {
                    let q = px(s.cam(), at, POST_H - 0.3);
                    let age = t - t1;
                    let k = 0.8 * (1.0 - ss(1.5, 1.9, age));
                    if k > 0.05 {
                        let mut sh = Sheet::new(q, 50.0);
                        let sq = 0.2 * spring(age, 4.0, 5.0);
                        empty(&mut sh, (q.0, q.1 + 6.0 * sq), k, -0.7 + sq, 0.0);
                        sh.stamp(arr, s.pale);
                    }
                }
            }
            _ => {
                for (i, &(t1, at, n)) in self.sleeves.iter().enumerate() {
                    let age = t - t1;
                    if (0.0..0.35).contains(&age) {
                        let q = px(s.cam(), at, R);
                        let side = if n % 2 == 0 { -1.0 } else { 1.0 };
                        let q = (q.0 + side * 20.0, q.1 - 9.0);
                        if age < 0.08 {
                            burst(arr, q, 13.0, 7, 0.4 * n as f64, WOOL[1]);
                        }
                        specks(arr, q, age, 0.35, 7, 30.0, 200 + i as u64, &[WOOL[0], WOOL[1], CREAM]);
                    }
                }
                if let Some((t1, at, _)) = r.ping {
                    let age = t - t1;
                    let q = px(s.cam(), at, R);
                    if (0.0..0.1).contains(&age) {
                        burst(arr, q, 44.0 * (0.7 + 3.0 * age), 11, 0.3, WOOL[1]);
                    }
                    specks(arr, q, age, 0.8, 34, 90.0, 230, &[WOOL[0], WOOL[1], CREAM, GREEN]);
                    dust_ring(arr, s.cam(), at, age, 0.5, 9, 1.5, 231);
                }
                if s.pose.foe_is == is::TOP && s.f.fs[1 - s.k].vis {
                    // a spinning top: lines round it
                    for (i, (q, col)) in [(1.5, WHITE), (1.8, WOOL[1])].into_iter().enumerate() {
                        let a0 = TAU * s.pose.spin * 1.7 + 2.1 * i as f64;
                        for h in [0.0, dmath::PI] {
                            let pts: Vec<P2> = (0..=9)
                                .map(|j| {
                                    let a = a0 + h + 0.15 * f64::from(j);
                                    (
                                        c.0 + q * rp * dmath::cos(a),
                                        c.1 + 0.3 * rp + 0.5 * q * rp * dmath::sin(a),
                                    )
                                })
                                .collect();
                            for w in pts.windows(2) {
                                line(arr, w[0], w[1], 4.0, INK, 1.0);
                            }
                            for w in pts.windows(2) {
                                line(arr, w[0], w[1], 2.0, col, 1.0);
                            }
                        }
                    }
                }
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "fha_on" => Some(0.25),
            "fha_sleeve" => Some(0.2),
            "fha_ping" => Some(1.1),
            _ => None,
        }
    }
}

/// A thread of wool from `a` to `b`: `wave` pixels of kinks, `n` of them, dying out toward `b`.
fn wool(arr: &mut Pix, a: P2, b: P2, wave: f64, n: f64, t: f64) {
    let l = dist(a, b).max(1.0);
    let d = ((b.0 - a.0) / l, (b.1 - a.1) / l);
    let pts: Vec<P2> = (0..=44)
        .map(|i| {
            let u = f64::from(i) / 44.0;
            let w = wave * dmath::sin(TAU * (n * u - 1.4 * t)) * (1.0 - 0.8 * u) * ss(0.0, 0.08, u);
            (a.0 + l * u * d.0 - w * d.1, a.1 + l * u * d.1 + w * d.0)
        })
        .collect();
    for (w, dy, col) in [(5.0, 0.0, INK), (3.0, 0.0, WOOL[0]), (1.0, -1.0, WOOL[1])] {
        for s in pts.windows(2) {
            line(arr, (s[0].0, s[0].1 + dy), (s[1].0, s[1].1 + dy), w, col, 1.0);
        }
    }
}

impl Thread {
    /// The jumper on the enemy: the sleeve that is behind it, or all the rest.
    fn worn(&self, s: &Scene<'_>, r: &Run, arr: &mut Pix, behind: bool) {
        let t = s.t;
        let (c, rp) = (s.foe_px(), s.ball_r(s.foe));
        let k = rp / 22.0;
        let turn = TAU * s.pose.spin;
        let whirl = ss(PULLS, PULLS + 0.8, r.b(t));
        let mut sh = Sheet::new(c, 84.0 * k);
        let land = r.on.map_or(0.0, |q| spring((t - q).max(0.0), 4.0, 6.0));
        // the sleeves: too long; they hang, and then they fly
        for (i, s1) in [-1.0, 1.0].into_iter().enumerate() {
            let a = turn + if i == 0 { dmath::PI } else { 0.0 };
            let (x, z) = (dmath::cos(a), dmath::sin(a));
            let x = lerp(s1, x, whirl);
            let z = lerp(0.2, z, whirl);
            if (z < 0.0) != behind {
                continue;
            }
            let slap = self
                .sleeves
                .iter()
                .find(|q| (q.0 - 0.1..q.0 + 0.12).contains(&t))
                .map_or(0.0, |q| 1.0 - (t - q.0).abs() / 0.12);
            let len = (lerp(36.0, 46.0, whirl) + 8.0 * slap) * x.abs().max(0.25);
            let waddle = 0.25 * dmath::sin(TAU * 1.0 * s.beats() + 1.5 * s1) * (1.0 - whirl);
            let a = if x >= 0.0 { 0.0 } else { dmath::PI };
            let lift = lerp(0.35, -0.12, whirl) + waddle + 0.3 * land;
            sleeve(
                &mut sh,
                (c.0 + lerp(18.0, 14.0, whirl) * k * x, c.1 - 9.0 * k),
                a + if x >= 0.0 { lift } else { -lift },
                len,
                lerp(17.0, 5.0 * z, whirl),
                k,
            );
        }
        if !behind {
            // the rest of it, on the glass
            let hem = r.hem(t);
            let (x0, y0) = (c.0.round() as i64, c.1.round() as i64);
            let rr = 23.5 * k;
            let n = rr.ceil() as i64;
            for y in -n..=(hem * k).round() as i64 {
                for x in -n..=n {
                    let q = ((x * x + y * y) as f64).sqrt();
                    if q > rr {
                        continue;
                    }
                    // (the pattern goes round with the enemy)
                    let a = dmath::atan2(x as f64, (rr * rr - (x * x + y * y) as f64).max(0.0).sqrt());
                    let u = 23.0 * a + 4.0 * turn;
                    let row = y as f64 / k + 23.0;
                    let mut col = knit(u, row);
                    if q > rr - 2.0 {
                        col = if x + y < 0 {
                            mix(col, WHITE, 0.35)
                        } else {
                            mix(col, WOOL[2], 0.6)
                        };
                    }
                    // the row that is going
                    if y as f64 > hem * k - 2.2 {
                        col = if r.rows(t) >= ROWS - 0.1 {
                            CREAM
                        } else if (x + (t * 60.0) as i64).rem_euclid(4) < 2 {
                            WOOL[1]
                        } else {
                            WOOL[2]
                        };
                    }
                    sh.put(x0 + x, y0 + y, col);
                }
            }
        }
        sh.stamp(arr, s.pale);
    }
}
