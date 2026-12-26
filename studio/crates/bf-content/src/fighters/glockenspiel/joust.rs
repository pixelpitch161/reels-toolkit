//! JOUST (`bf_sim::brain::glockenspiel::joust`) in the picture: the two knights of Munich's town hall clock. Two horses leap
//! in over the ropes and take the balls up, a striped rail rises out of the floor between their lanes, the lances swing down.
//! They cross once and graze each other; they turn as a clock's flat figures turn; the second time the blue and white lance
//! stands on the enemy, bends in a high arch over both horses' heads, and bursts. The enemy flies off its horse into the
//! corner, as every day since 1908; its horse trots on without it, slower and slower, run down like clockwork.
//!
//! This file is the timing: where each of the things is at a time, read off the engine's own places and events. The horses are
//! drawn in `joust_art.rs`, the lances and their splinters in `joust_lance.rs`, the rail, sparks, chips and words in
//! `joust_fx.rs`.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::lighting::Lights;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;

use super::joust_art::{Horse, turned};
use super::joust_fx as fx;
use super::joust_lance as lance;
use super::joust_sign::Sign;
use super::scene::{Scene, StickAt};
use super::steel::{self, P2, SKY, U, W2, WHITE, cast, lerp, mix, mul, on_screen, ramp, ss, to_ud, ud, world};

// ------------------------------------------------------------------ the engine's numbers (keep in step)

/// Beats: the horses are under them; both stand at their ends; they cross; the ends again; off again; the lance is on the
/// enemy; it bursts; the corner.
pub(super) const UP: f64 = 1.0;
pub(super) const READY: f64 = 2.0;
pub(super) const CROSS: f64 = 3.0;
pub(super) const TURN: f64 = 4.0;
pub(super) const AGAIN: f64 = 5.0;
pub(super) const BEND: f64 = 6.5;
pub(super) const SHATTER: f64 = 7.0;
pub(super) const SLAM: f64 = 8.0;
/// The lanes' distance from the middle, half the distance between them when the lance bursts, and where the fighter has
/// ridden to when the enemy is in the corner.
pub(super) const LANE: f64 = 0.7;
const HALF_BREAK: f64 = 1.32;
const RIDE_ON: f64 = 0.6;

// ------------------------------------------------------------------ the picture's

/// The ball with the ring of its HP round it, in pixels.
pub(super) const RIM: f64 = 29.5;
/// Out of the picture, across the screen.
const OUTSIDE: f64 = 7.3;
/// How high they leap over the ropes, in pixels, and where the ropes are.
const LEAP: f64 = 44.0;
const ROPES: f64 = 3.95;
/// Its own ball hops into the saddle from this beat on; the enemy is tossed into it from this one.
const HOP: f64 = 0.62;
const TOSS: f64 = 0.42;
/// It hops off its horse at this beat and lands as the enemy hits the corner; when the fight ended with the lance, at once.
const VAULT: f64 = 7.5;
const VAULT_KO: (f64, f64) = (7.28, 7.8);
/// Broken off, it has its stick back so many beats later.
const STICK_BACK: f64 = 0.6;
/// Its horse trots on alone: the beats its last steps begin at, when it stands still, and where (ring units from the middle).
const TICKS: [f64; 5] = [8.1, 8.45, 8.85, 9.3, 9.75];
const STOPS: f64 = 10.0;
const STANDS: f64 = 2.8;
/// How many strides it makes from the burst on: so many that it stops with a forefoot in the air.
const STRIDES: f64 = 4.0;
/// Its key ticks on twice while it stands. It sinks; it is gone.
const LAST_TICKS: [f64; 2] = [10.14, 10.34];
const SINKS: f64 = 10.5;
const SUNK: f64 = 11.0;
/// How far to the back the enemy's horse runs out of the ring.
const RUNS_TO: f64 = -0.35;
/// Beats everything stands still as the lance breaks, and how much of a second that is.
const HOLD: f64 = 0.28;
const HOLD_S: f64 = 0.12;
/// How far down the light goes.
const DIM: f64 = 0.62;
const DIM_BEND: f64 = 0.36;

/// Steps a second the balls' ways are kept at.
const RATE: f64 = 60.0;

/// One JOUST, from its events.
#[derive(Clone, Debug)]
pub(super) struct Tilt {
    pub t0: f64,
    pub beat: f64,
    /// 1: the fighter rides to the screen's right on the first pass.
    pub way: f64,
    /// Where the two stood, across the screen and toward the camera.
    me: W2,
    foe: W2,
    /// The beat it was broken off at.
    cut: Option<f64>,
    /// The beats of what has happened.
    pub crossed: Option<f64>,
    pub burst: Option<f64>,
    slam: bool,
    /// The sign that says it.
    sign: Option<Sign>,
    /// The lance ended the fight.
    ko: bool,
    /// Where the engine has the two balls (its own, the enemy's), [`RATE`] times a second from the start.
    paths: [Vec<W2>; 2],
    /// Pixels a ring unit up.
    up: f64,
}

/// A horse at one moment: where (ring units across and toward the camera), how high over the floor (pixels), which way.
#[derive(Clone, Copy, Debug)]
pub(super) struct Steed {
    pub u: f64,
    pub d: f64,
    pub y: f64,
    pub face: f64,
    pub wide: f64,
    /// How far it is down in its slot, 0 to 1.
    pub sunk: f64,
    pub horse: Horse,
}

/// Every JOUST of a fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Joust {
    k: usize,
    tilts: Vec<Tilt>,
}

impl Joust {
    /// The events of fighter `k`.
    pub fn read(p: &PictureCtx, k: usize) -> Joust {
        let mut tilts: Vec<Tilt> = Vec::new();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            let kind = e.kind.as_str();
            if kind == "gj_start" {
                tilts.push(Tilt {
                    t0: e.f(3),
                    beat: e.f(4).max(0.05),
                    way: if e.i(5) >= 0 { 1.0 } else { -1.0 },
                    me: to_ud([e.f(6), e.f(7)]),
                    foe: to_ud([e.f(8), e.f(9)]),
                    cut: None,
                    crossed: None,
                    burst: None,
                    slam: false,
                    sign: None,
                    ko: false,
                    paths: [Vec::new(), Vec::new()],
                    up: 19.0,
                });
                continue;
            }
            let Some(j) = tilts.last_mut() else {
                continue;
            };
            let b = j.beat_at(e.t);
            match kind {
                "gj_cross" => j.crossed = Some(CROSS),
                "gj_shatter" => j.burst = Some(SHATTER),
                "gj_slam" => j.slam = true,
                "gj_break" => j.cut = Some(b),
                "gj_end" if !j.slam => j.ko = true,
                _ => {}
            }
        }
        // the fight ended in the middle of one
        for j in &mut tilts {
            let end = j.beat_at(p.t_ko);
            if j.cut.is_none() && !j.ko && !j.slam {
                j.cut = Some(end.max(0.0));
            }
            if j.slam {
                j.sign = Sign::read(p, k, |t| j.beat_at(t));
            }
            let steps = (SLAM * j.beat * RATE).ceil() as usize + 1;
            j.paths = [k, 1 - k].map(|k| {
                (0..=steps)
                    .map(|i| to_ud(p.run.p(p.sim_i((j.t0 + i as f64 / RATE).min(p.t_ko)), k)))
                    .collect()
            });
            let cam = p.camera(j.t0);
            j.up = (on_screen(&cam, [0.0, 0.0], 0.0).1 - on_screen(&cam, [0.0, 0.0], 3.0).1) / 3.0;
        }
        Joust { k, tilts }
    }

    /// The ones that still show at `t`: their place in the list, and the beat they are at.
    fn shown(&self, t: f64) -> impl Iterator<Item = (usize, &Tilt, f64)> {
        self.tilts.iter().enumerate().filter_map(move |(i, j)| {
            let b = j.beat_at(t);
            (0.0..14.0).contains(&b).then_some((i, j, b))
        })
    }

    /// The one that has hold of ball `mine` at `t`.
    fn holds(&self, mine: bool, t: f64) -> Option<(&Tilt, f64)> {
        let (_, j, b) = self.shown(t).last()?;
        let until = match j.cut {
            Some(c) => c + 0.7,
            None if mine => j.vault().1 + 0.35,
            None => SLAM,
        };
        (b < until).then_some((j, b))
    }
}

impl Tilt {
    pub fn beat_at(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }

    /// The beat as the burst has it: held for a moment when the lance breaks.
    fn held(&self, b: f64) -> f64 {
        if b < SHATTER {
            return b;
        }
        let (age, hold) = ((b - SHATTER) * self.beat, HOLD_S);
        let on = if age < hold { 0.12 * age } else { age - 0.88 * hold };
        SHATTER + on / self.beat
    }

    /// The beat it was broken off at.
    pub fn stopped(&self) -> Option<f64> {
        self.cut
    }

    /// The beat at which the enemy lets go of its lance.
    pub fn lets_go(&self) -> f64 {
        self.cut.unwrap_or(SHATTER).min(SHATTER)
    }

    /// From when to when its own lance (or what is left of it) is drawn in, and the stick comes out again.
    pub fn put_away(&self) -> ([f64; 2], [f64; 2]) {
        if let Some(c) = self.cut {
            return ([c, c + 0.26], [c + 0.3, c + STICK_BACK]);
        }
        let (off, down) = self.vault();
        ([off, off + 0.12], [down - 0.32, down - 0.04])
    }

    /// When its own ball vaults off, and lands.
    pub fn vault(&self) -> (f64, f64) {
        if self.ko { VAULT_KO } else { (VAULT, SLAM) }
    }

    /// The way horse `mine` rides on the first pass.
    pub fn side(&self, mine: bool) -> f64 {
        if mine { self.way } else { -self.way }
    }

    /// Where the engine has ball `mine` at beat `b` (across the screen, toward the camera).
    pub fn ball(&self, mine: bool, b: f64) -> W2 {
        let b = if self.ko { b.min(SHATTER) } else { b.min(SLAM) };
        let way = &self.paths[usize::from(!mine)];
        let x = (b * self.beat * RATE).max(0.0);
        let i = (x as usize).min(way.len().saturating_sub(2));
        match (way.get(i), way.get(i + 1)) {
            (Some(&a), Some(&z)) => lerp(a, z, (x - i as f64).min(1.0)),
            _ => {
                if mine {
                    self.me
                } else {
                    self.foe
                }
            }
        }
    }

    /// Horse `mine` at beat `b`.
    pub fn steed(&self, mine: bool, b: f64) -> Option<Steed> {
        match self.cut {
            Some(c) if b > c => self.bolt(mine, c, b - c),
            _ => self.act(mine, b),
        }
    }

    /// Broken off: it shies and gallops off the way it looks.
    fn bolt(&self, mine: bool, c: f64, age: f64) -> Option<Steed> {
        let mut s = self.act(mine, c)?;
        let turn = if s.wide < 0.98 { ramp(0.0, 0.3, age) } else { 1.0 };
        s.wide += (1.0 - s.wide) * turn;
        gallop_off(&mut s, age, 0.0);
        s.horse.rear += 0.3 * dmath::sin(PI * ramp(0.0, 0.5, age));
        s.horse.empty = true;
        (s.u.abs() < OUTSIDE).then_some(s)
    }

    /// Its part when nothing breaks it off.
    fn act(&self, mine: bool, b: f64) -> Option<Steed> {
        let s = self.side(mine);
        let mut h = Horse::new(!mine);
        let lane = if mine { -LANE } else { LANE };
        let mut out = Steed {
            u: 0.0,
            d: lane,
            y: 0.0,
            face: s,
            wide: 1.0,
            sunk: 0.0,
            horse: h,
        };
        // the pose of a gallop, taken on and off
        let run = |h: &mut Horse, g: f64| {
            h.gait = g;
            h.wind = g;
            let g = g.min(1.0);
            // the white one carries its head under the lance
            h.neck += (if mine { 0.08 } else { 0.5 } - h.neck) * g;
            h.nod += (if mine { 0.36 } else { 0.52 } - h.nod) * g;
        };
        if b < UP {
            // in over the ropes at its own end, and under its rider
            let to = if mine { self.me } else { self.foe };
            let from = -s * OUTSIDE;
            let f = 1.0 - dmath::pow(1.0 - b.max(0.0), 1.55);
            out.u = from + (to[0] - from) * f;
            out.d = -0.55 + (to[1] + 0.55) * ss(0.35, 1.0, b);
            out.y = leap(&out, &mut h, 1.0);
            run(&mut h, 1.0 - ss(0.72, 1.0, b));
            h.stride = 2.4 * b - 0.15;
            h.brace = ss(0.7, 0.95, b);
            if !mine {
                // it puts its head down to toss them up
                h.neck -= 0.7 * ramp(0.2, 0.42, b) * (1.0 - ramp(0.5, 0.75, b));
            }
            h.empty = b < if mine { 0.93 } else { 0.95 };
        } else if b < READY {
            // backwards to its end, as a toy is wound up: the key turns back
            let q = self.ball(mine, b);
            let from = if mine { self.me } else { self.foe };
            let gone = (q[0] - from[0]) * s;
            (out.u, out.d) = (q[0], q[1]);
            let busy = dmath::sin(PI * ramp(1.0, 2.0, b));
            h.stride = 2.25 + gone / 1.7;
            h.gait = 0.55 * busy;
            h.wind = 0.35 * busy * gone.signum();
            h.key = 1.4 * gone;
            h.brace = 1.0 - ss(1.0, 1.3, b);
            h.neck += 0.14 * busy;
            h.nod += 0.2 * busy;
        } else if b < TURN {
            let q = self.ball(mine, b);
            (out.u, out.d) = (q[0], q[1]);
            let g = ss(2.0, 2.4, b) * (1.0 - ss(3.5, 3.92, b));
            run(&mut h, g);
            h.stride = 0.5 + 2.0 * (b - READY);
            h.key = 1.5 * (b - READY);
            h.brace = ss(3.5, 3.8, b);
            h.rear = 0.09 * ss(3.55, 3.95, b) + self.jolt(b);
            h.neck += 0.5 * self.jolt(b) / 0.16;
        } else if b < AGAIN {
            // round, up on its hind legs, as the figures of the clock turn
            let q = self.ball(mine, b);
            (out.u, out.d) = (q[0], q[1]);
            let (wide, over) = turned(ramp(4.12, 4.72, b));
            out.wide = wide;
            out.face = if over { -s } else { s };
            let up = ss(4.0, 4.3, b) * (1.0 - ss(4.6, 4.86, b));
            h.rear = 0.09 * (1.0 - ss(4.0, 4.1, b)) + 0.42 * up;
            h.paws = ss(4.0, 4.15, b) * (1.0 - ss(4.6, 4.84, b));
            h.brace = 1.0 - ss(4.0, 4.2, b) + 0.7 * ss(4.72, 4.86, b) * (1.0 - ss(4.94, 5.0, b));
            h.stride = 0.5 + 1.6 * (b - 4.0);
            h.key = 3.0;
            h.eye = 1.3;
        } else if b < SHATTER {
            let q = self.ball(mine, b);
            (out.u, out.d) = (q[0], q[1]);
            out.face = -s;
            let hard = ss(BEND - 0.04, BEND + 0.12, b);
            run(&mut h, 1.15 * ss(5.0, 5.35, b) * (1.0 - 0.6 * hard));
            h.stride = 0.5 + 2.4 * (b - AGAIN).min(1.5) + 0.5 * (b - BEND).max(0.0);
            h.key = 3.0 + 2.2 * (b - AGAIN).min(1.5) + 0.6 * (b - BEND).max(0.0);
            h.eye = 1.0 + hard;
            if mine {
                // head down, it pushes
                h.brace = 0.55 * hard;
                h.neck += 0.35 * hard;
                h.nod += 0.75 * hard;
                h.rear = -0.05 * hard;
            } else {
                // pushed back on its haunches
                h.brace = 0.9 * hard;
                h.neck += 0.5 * hard;
                h.nod += 0.1 * hard;
                h.rear = 0.2 * hard * ramp(BEND, SHATTER, b);
            }
        } else if mine {
            return self.runs_down(b, out);
        } else {
            return self.runs_off(b, out);
        }
        out.horse = h;
        Some(out)
    }

    /// How far the first pass's graze throws them back.
    fn jolt(&self, b: f64) -> f64 {
        if self.crossed.is_none() || b < CROSS {
            return 0.0;
        }
        0.16 * ramp(3.0, 3.06, b) * (1.0 - ss(3.1, 3.45, b))
    }

    /// How far along the lane the white horse is, the way it rode at first: with its rider as the engine has them, and on
    /// from there without it, step by step shorter, until its clockwork has run down.
    fn trots(b: f64) -> f64 {
        let ridden = |b: f64| {
            let u = ramp(SHATTER + HOLD, SLAM, b);
            HALF_BREAK - (HALF_BREAK + RIDE_ON) * (1.0 - (1.0 - u) * (1.0 - u))
        };
        // where its rider leaves it, and how fast it goes there (ring units a beat)
        let (from, dt) = (ridden(VAULT), 1e-3);
        if b < VAULT {
            return ridden(b);
        }
        let speed = (from - ridden(VAULT + dt)) / dt;
        let (far, long) = (from + STANDS, STOPS - VAULT);
        let slows = speed * long / far;
        let run = |b: f64| from - far * (1.0 - dmath::pow(1.0 - ramp(VAULT, STOPS, b), slows));
        // the longer it goes, the more each step is a jerk and a halt
        let i = TICKS.iter().rposition(|&at| b >= at);
        match i.map(|i| (i, TICKS.get(i + 1).copied().unwrap_or(STOPS))) {
            Some((i, next)) => {
                let v = ramp(TICKS[i], next, b);
                let halting = (0.3 * i as f64).min(1.0);
                let e = v + (ss(0.0, 1.0 - 0.45 * halting, v) - v) * halting;
                run(TICKS[i]) + (run(next) - run(TICKS[i])) * e
            }
            None => run(b),
        }
    }

    /// The white horse once its lance is gone: its rider hops off, it trots on alone, winds down, stops in the middle of a
    /// step, stands, and sinks.
    fn runs_down(&self, b: f64, mut out: Steed) -> Option<Steed> {
        if b > SUNK {
            return None;
        }
        let mut h = out.horse;
        let x = Tilt::trots(b);
        out.u = x * self.way;
        out.face = -self.way;
        // long strides as it is ridden, short ones as it runs down
        let strides = |gone: f64| gone * (1.0 + 0.4 * gone);
        let tired = ramp(VAULT, STOPS, b);
        h.stride = 1.25 + STRIDES * strides(HALF_BREAK - x) / strides(HALF_BREAK + STANDS);
        h.gait = 1.0 - 0.2 * ss(VAULT, 9.0, b);
        h.wind = 1.0 - ss(VAULT, 9.2, b);
        h.neck = 0.55 + 0.6 * ss(7.3, 8.1, b) - 0.3 * ss(8.8, STOPS, b);
        h.nod = 0.6 + 0.35 * ss(7.3, 8.1, b);
        h.eye = 1.0 - 0.45 * ss(9.0, 10.2, b);
        // the key in its flank: slower and slower, and two last ticks once it stands
        let [one, two] = LAST_TICKS.map(|at| b - at);
        let ticked = |late: f64| ss(late, late + 0.05, one) + ss(late, late + 0.05, two);
        h.key = 6.6 + 3.4 * (1.0 - (1.0 - tired) * (1.0 - tired)) + 0.16 * ticked(0.0);
        h.nod += 0.05 * (ticked(0.0) - ticked(0.1));
        h.empty = b > self.vault().0 + 0.06;
        out.sunk = dmath::pow(ramp(SINKS, SUNK, b), 1.6);
        out.horse = h;
        Some(out)
    }

    /// The black horse when its rider is knocked off it: a start of fright, then flat out straight on, over the ropes and away.
    fn runs_off(&self, b: f64, mut out: Steed) -> Option<Steed> {
        let mut h = out.horse;
        let held = self.held(b);
        let age = (b - SHATTER - HOLD).max(0.0);
        let g = ss(0.0, 0.16, age);
        out.face = self.way;
        out.u = (-HALF_BREAK + 4.6 * age + 4.0 * age * age) * self.way;
        // a little to the back of the ring, so that no rope cuts it
        out.d = LANE + (RUNS_TO - LANE) * ss(0.1, 0.62, age);
        h.stride = 1.25 + 0.5 * (held - SHATTER) + 2.7 * age;
        h.gait = 0.46 + 0.7 * g;
        h.wind = 0.5 + 0.6 * g;
        h.rear = (0.2 + 0.06 * ss(SHATTER, SHATTER + 0.06, held)) * (1.0 - ss(0.0, 0.2, age));
        h.brace = 0.9 * (1.0 - g);
        h.neck = 1.3 - 0.85 * g;
        h.nod = 0.75 - 0.2 * g;
        h.key = 6.6 + 4.0 * age;
        h.eye = 2.0;
        h.empty = true;
        out.y = leap(&out, &mut h, -1.0);
        out.horse = h;
        (out.u.abs() < OUTSIDE).then_some(out)
    }

    /// The middle of ball `mine` on the screen at beat `b`.
    pub fn on_screen(&self, cam: &Cam, mine: bool, b: f64) -> P2 {
        let q = self.ball(mine, b);
        let c = on_screen(cam, ud(q[0], q[1]), 0.0);
        (c.0, c.1 - self.lift(mine, b) - RIM)
    }

    /// How high the ball's lowest point is over the floor, in pixels.
    fn lift(&self, mine: bool, b: f64) -> f64 {
        if let Some(c) = self.cut
            && b > c
        {
            // it drops where it was and bounces once
            let from = self.lift_act(mine, c);
            let t = (b - c) * self.beat;
            return drop_from(from, t);
        }
        self.lift_act(mine, b)
    }

    fn lift_act(&self, mine: bool, b: f64) -> f64 {
        let (hop, high) = if mine { (HOP, 30.0) } else { (TOSS, 62.0) };
        if b < UP {
            let v = ramp(hop, UP, b);
            let seat = self.act(mine, UP).map_or(28.0, |s| s.horse.seat());
            return seat * v + 4.0 * high * v * (1.0 - v);
        }
        let (off, down) = if mine { self.vault() } else { (SHATTER, SLAM) };
        let until = b.min(off - 1e-6);
        let seat = self.act(mine, until).map_or(28.0, |s| s.horse.seat() + s.y);
        if b < off {
            return seat;
        }
        let b = if mine { b } else { self.held(b) };
        let v = ramp(off, down, b);
        let high = if mine { 26.0 } else { 20.0 };
        seat * (1.0 - v) + 4.0 * high * v * (1.0 - v)
    }

    /// How far ball `mine` is tilted, in degrees (to its right as it grows).
    fn roll(&self, mine: bool, b: f64) -> f64 {
        if self.cut.is_some_and(|c| b > c) {
            return 0.0;
        }
        let s = self.side(mine);
        if b < UP {
            return if mine { 0.0 } else { 360.0 * s * ss(TOSS, UP, b) };
        }
        let rock = 4.0 * dmath::sin(TAU * 2.0 * b);
        if b < TURN {
            return s * (rock * ss(2.0, 2.4, b) * (1.0 - ss(3.5, 3.9, b)) - 60.0 * self.jolt(b));
        }
        if b < SHATTER {
            let hard = ss(BEND, SHATTER, b);
            let lean = if mine { 7.0 } else { -20.0 };
            return -s * (rock * ss(5.0, 5.3, b) * (1.0 - hard) + lean * hard);
        }
        if mine {
            return -s * 7.0 * (1.0 - ss(SHATTER + HOLD, VAULT, b));
        }
        // off its horse, head over heels
        s * (20.0 + 340.0 * ramp(SHATTER, SLAM, self.held(b)))
    }

    /// How far ball `mine` is squashed: across, up.
    fn squash(&self, mine: bool, b: f64) -> (f64, f64) {
        let land = |at: f64| {
            let v = (b - at) * self.beat / 0.16;
            if (0.0..1.0).contains(&v) {
                0.13 * (1.0 - v) * dmath::cos(4.0 * v)
            } else {
                0.0
            }
        };
        let mut k = land(UP);
        if mine {
            k += 0.1 * ss(HOP - 0.14, HOP - 0.05, b) * (1.0 - ss(HOP, HOP + 0.08, b));
            k += land(self.vault().1);
        } else if (BEND..SLAM).contains(&b) {
            // pressed by the lance, then the blow
            let hard = 0.12 * ss(BEND, SHATTER, b) * (1.0 - ss(SHATTER, SHATTER + 0.02, b));
            let hit = 0.2 * (1.0 - ss(SHATTER + 0.2, SHATTER + 0.5, b)) * ss(SHATTER - 0.01, SHATTER, b);
            k -= hard + hit;
        }
        (1.0 + k, 1.0 - 0.9 * k)
    }

    /// How bright the floor is, and how much of it the lit place round the lance takes back.
    fn light(&self, b: f64) -> (f64, f64) {
        let cut = self.cut.map_or(1.0, |c| 1.0 - ss(c, c + 0.8, b));
        let end = 1.0 - ss(7.3, 8.3, b);
        let down = DIM * ss(0.0, 0.5, b);
        let pass = 0.55 * ss(2.0, 2.4, b) * (1.0 - ss(3.8, 4.4, b));
        let mut k = 1.0 - (1.0 - DIM) * down / DIM * (1.0 - pass);
        let hard = ss(5.9, BEND, b);
        k += (DIM_BEND - k) * hard;
        k = 1.0 - (1.0 - k) * end * cut;
        (k, hard * end * cut)
    }
}

/// Over the ropes: how high a horse is where it is, and how it holds itself. `way`: 1 as it comes in, -1 as it leaves.
fn leap(s: &Steed, h: &mut Horse, way: f64) -> f64 {
    let v = (s.u.abs() - ROPES) / 1.75;
    if v.abs() >= 1.0 {
        return 0.0;
    }
    h.rear += 0.34 * v * way;
    LEAP * (1.0 - v * v)
}

/// A horse nobody rides gallops off the way it faces, `age` beats after it set off, and leaps the ropes.
fn gallop_off(s: &mut Steed, age: f64, start: f64) {
    let go = 1.2 * age * start + 5.6 * age * age / (0.45 + age);
    s.u += s.face * go;
    s.d += (-0.75 - s.d) * ss(0.0, 0.9, age);
    let g = ss(0.0, 0.25, age);
    let h = &mut s.horse;
    h.gait += (1.1 - h.gait) * g;
    h.wind += (1.0 - h.wind) * g;
    h.neck += (0.5 - h.neck) * g;
    h.nod += (0.5 - h.nod) * g;
    h.brace *= 1.0 - g;
    h.paws *= 1.0 - g;
    h.stride += 2.4 * age;
    h.key += 3.0 * age;
    let mut h = s.horse;
    s.y = leap(s, &mut h, -1.0).max(s.y * (1.0 - ramp(0.0, 0.3, age)));
    s.horse = h;
}

/// How high something let go `from` pixels up is after `t` seconds: it falls, and bounces once.
fn drop_from(from: f64, t: f64) -> f64 {
    const G: f64 = 900.0;
    let down = (2.0 * from.max(0.0) / G).sqrt();
    if t < down {
        return from - G * t * t / 2.0;
    }
    let (t, v) = (t - down, 0.32 * G * down);
    (v * t - G * t * t / 2.0).max(0.0)
}

// ------------------------------------------------------------------ in the picture

/// What one of its things among the balls is ([`Scene::items`]); the number of its JOUST times [`EACH`] is added.
mod thing {
    pub const RAIL: u32 = 0;
    pub const MY_HORSE: u32 = 1;
    pub const FOE_HORSE: u32 = 2;
    pub const MY_LANCE: u32 = 3;
    pub const FOE_LANCE: u32 = 4;
    pub const BENT: u32 = 5;
    pub const BURST: u32 = 6;
    pub const CHIPS: u32 = 7;
    pub const CLASH: u32 = 8;
    pub const CORNER: u32 = 9;
    pub const LANDING: u32 = 10;
    pub const EACH: u32 = 32;
    /// The splinters in the air, one after another from here.
    pub const PIECE: u32 = 16;
}

/// Where the balls are on the screen, with the horses' ways: what lances are aimed by.
pub(super) struct Riders {
    /// The two balls' middles, its own and the enemy's.
    pub me: P2,
    pub foe: P2,
}

impl Joust {
    fn riders(&self, f: &FrameCtx<'_>) -> Riders {
        let at = |k: usize| {
            let st = &f.fs[k];
            on_screen(f.cam, st.p, R + st.lift)
        };
        Riders {
            me: at(self.k),
            foe: at(1 - self.k),
        }
    }

    /// All that a drawing of `j` at beat `b` needs.
    fn stage<'a>(&self, p: &'a PictureCtx, f: &'a FrameCtx<'a>, j: &'a Tilt, b: f64) -> fx::Stage<'a> {
        fx::Stage {
            p,
            f,
            j,
            k: self.k,
            b,
            riders: self.riders(f),
        }
    }

    /// How deep a thing at (`u`, `d`) is, among the balls.
    fn depth(cam: &Cam, u: f64, d: f64) -> f64 {
        cam.depth(&[world(ud(u, d), R)])[0]
    }
}

impl Scene for Joust {
    fn on(&self, t: f64) -> bool {
        self.holds(true, t).is_some()
    }

    fn state(&self, mine: bool, st: &mut BallState, t: f64) {
        let Some((j, b)) = self.holds(mine, t) else {
            return;
        };
        // on the floor it stands as it always does; in the saddle its rim's lowest point is on the seat
        let px = j.lift(mine, b);
        st.lift = ((px + RIM) / j.up - R).max(0.0) * ramp(0.0, 8.0, px);
        let (sx, sy) = j.squash(mine, b);
        st.sx = Some(sx);
        st.sy = Some(sy);
        st.paint_h = Some(R);
    }

    fn roll(&self, mine: bool, t: f64) -> f64 {
        self.holds(mine, t).map_or(0.0, |(j, b)| j.roll(mine, b))
    }

    fn stick(&self, t: f64) -> Option<StickAt> {
        let (j, b) = self.holds(true, t)?;
        // broken off: the lance is put away first, if it was out
        let back = j
            .cut
            .map_or(j.vault().1, |c| if c < lance::DRAWN { c } else { c + STICK_BACK });
        if b >= back {
            return None;
        }
        if b < lance::DRAWN {
            return Some(StickAt::Points(mul(U, -j.way), lance::DRAWN_HIGH));
        }
        Some(StickAt::Gone)
    }

    fn canvas(&self, _p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        for (_, j, b) in self.shown(t) {
            let (k, lit) = j.light(b);
            if k > 0.995 {
                continue;
            }
            // the lit place is round where the lance stands on the enemy
            let foe = j.ball(false, b.min(SHATTER));
            let at = [foe[0] * 0.55, -0.15];
            for (i, light) in ic.iter_mut().enumerate() {
                let q = to_ud([c.sxp[i], c.szp[i]]);
                let (x, y) = ((q[0] - at[0]) / 2.7, (q[1] - at[1]) / 1.75);
                let r = (x * x + y * y).sqrt();
                let v = if lit > 0.0 {
                    steel::steps(c, i, (1.0 - r) / 0.22) * lit
                } else {
                    0.0
                };
                let m = k + (1.12 - k) * v;
                for ch in light.iter_mut() {
                    *ch *= m;
                }
            }
        }
    }

    fn paint(&self, _p: &PictureCtx, col: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        for (_, j, b) in self.shown(t) {
            let mut marks = Vec::new();
            for mine in [true, false] {
                marks.extend(fx::footfalls(j, mine, b, 2.6));
            }
            fx::prints(col, c, &marks, b);
        }
    }

    fn shadows(&self, _p: &PictureCtx, f: &FrameCtx<'_>, spot: V3, t: f64) -> Vec<Vec<(f64, f64)>> {
        let mut out = Vec::new();
        for (_, j, b) in self.shown(t) {
            for mine in [true, false] {
                if let Some(s) = j.steed(mine, b)
                    && s.sunk < 0.6
                {
                    out.extend(horse_shadow(&s, spot));
                }
            }
            out.extend(fx::rail_shadow(j, b, spot));
            out.extend(lance::lance_shadows(j, &self.riders(f), f, self.k, b, spot));
        }
        out
    }

    fn items(&self, p: &PictureCtx, f: &FrameCtx<'_>, t: f64) -> Vec<(f64, u32)> {
        let mut out = Vec::new();
        let cam = f.cam;
        for (i, j, b) in self.shown(t) {
            let mut put = |z: f64, id: u32| out.push((z, i as u32 * thing::EACH + id));
            let near = |k: usize| cam.depth(&[world(f.fs[k].p, R)])[0];
            let behind = near(0).max(near(1));
            if fx::rail_up(j, b) {
                let z = Joust::depth(cam, 0.0, 0.0);
                put(if b < SHATTER { z } else { z.max(behind) + 0.09 }, thing::RAIL);
            }
            for (mine, id) in [(true, thing::MY_HORSE), (false, thing::FOE_HORSE)] {
                if let Some(s) = j.steed(mine, b) {
                    // before a ball is up, and once it is off, no horse covers it
                    let free = !(UP..SHATTER).contains(&b) || j.cut.is_some_and(|c| b > c);
                    let z = Joust::depth(cam, s.u, s.d);
                    put(if free { z.max(behind) } else { z } + 0.07, id);
                }
            }
            if self.holds(true, t).is_some() && matches!(self.stick(t), Some(StickAt::Gone)) {
                if (BEND..SHATTER).contains(&b) && j.cut.is_none_or(|c| b < c) {
                    put(near(1 - self.k) + 0.01, thing::BENT);
                } else {
                    put(near(self.k) + 0.03, thing::MY_LANCE);
                }
            }
            if lance::foe_lance_shown(j, b) {
                let go = j.lets_go();
                let z = if b >= go && go == SHATTER {
                    Joust::depth(cam, 0.0, 0.45)
                } else if b < UP || b >= go {
                    behind + 0.06
                } else {
                    near(1 - self.k) + 0.03
                };
                put(z, thing::FOE_LANCE);
            }
            if j.crossed.is_some() && (CROSS - 0.36..CROSS + 0.6).contains(&b) {
                put(behind + 0.04, thing::CLASH);
            }
            if j.burst.is_some() && b >= SHATTER {
                if b < SHATTER + 1.3 {
                    put(behind + 0.03, thing::BURST);
                }
                for (n, q) in self.stage(p, f, j, b).pieces().iter().enumerate() {
                    let z = Joust::depth(cam, q.at[0], q.at[1]);
                    // in the air over all but the balls, on the floor under everything
                    put(if q.lies { z + 2.2 } else { behind + 0.05 }, thing::PIECE + n as u32);
                }
            }
            if j.slam && (SLAM..SLAM + 0.6).contains(&b) {
                put(behind + 0.06, thing::CORNER);
            }
            let down = j.vault().1;
            if j.burst.is_some() && j.cut.is_none() && (down..down + 1.0).contains(&b) {
                put(near(self.k) + 0.04, thing::LANDING);
            }
            put(Joust::depth(cam, 0.0, 0.9), thing::CHIPS);
        }
        out
    }

    fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, id: u32, t: f64) {
        let (i, what) = ((id / thing::EACH) as usize, id % thing::EACH);
        let Some(j) = self.tilts.get(i) else {
            return;
        };
        let b = j.beat_at(t);
        let go = self.stage(p, f, j, b);
        match what {
            thing::RAIL => go.rail(fr),
            thing::MY_HORSE => go.horse(fr, true),
            thing::FOE_HORSE => go.horse(fr, false),
            thing::MY_LANCE => go.my_lance(fr),
            thing::BENT => go.bent_lance(fr),
            thing::FOE_LANCE => go.foe_lance(fr),
            thing::CLASH => go.clash(fr),
            thing::BURST => go.burst(fr),
            thing::CORNER => go.corner(fr),
            thing::LANDING => go.landing(fr),
            thing::CHIPS => go.chips(fr),
            _ => go.piece(fr, (what - thing::PIECE) as usize),
        }
    }

    fn after(&self, _p: &PictureCtx, _f: &FrameCtx<'_>, img: &mut Pic, drawn: &[DrawnBall], t: f64) {
        for (_, j, b) in self.shown(t) {
            if let Some(s) = j.sign.filter(|s| s.shows(b)) {
                let balls: Vec<P2> = drawn.iter().map(|b| b.s).collect();
                s.draw(img, &balls, b, j.beat);
            }
        }
    }

    fn light(&self, _p: &PictureCtx, l: &mut Lights, t: f64) {
        for (_, j, b) in self.shown(t) {
            for (on, at, big) in [(j.crossed, CROSS, 0.8), (j.burst, SHATTER, 1.7)] {
                let u = (b - at) * j.beat / 0.2;
                if on.is_some() && (0.0..1.0).contains(&u) {
                    let foe = j.ball(false, at);
                    let me = j.ball(true, at);
                    let q = lerp(foe, me, if at < 4.0 { 0.5 } else { 0.25 });
                    let tint = mix(SKY, WHITE, 0.6).map(|c| c / 255.0 * big * (1.0 - u));
                    l.point(world(ud(q[0], q[1]), 2.6), tint, 1.6);
                }
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "gj_cross" => Some(0.45),
            "gj_shatter" => Some(1.6),
            "gj_slam" => Some(1.0),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "gj_shatter" => Some(0.35),
            "gj_slam" => Some(1.0),
            _ => None,
        }
    }
}

/// A horse's shadow: its body, its neck and head, and its legs under it.
fn horse_shadow(s: &Steed, spot: V3) -> Vec<Vec<(f64, f64)>> {
    let up = s.y / 19.0;
    let k = s.wide.max(0.25) * s.face;
    let blob = |u: f64, long: f64, half: f64, y: f64| -> Vec<(f64, f64)> {
        let pts: Vec<V3> = (0..12)
            .map(|i| {
                let a = TAU * f64::from(i) / 12.0;
                world(
                    ud(s.u + k * u + k.abs() * long * dmath::cos(a), s.d + half * dmath::sin(a)),
                    y + up,
                )
            })
            .collect();
        cast(&pts, spot)
    };
    vec![
        blob(0.0, 1.35, 0.42, 0.55),
        blob(1.6, 0.55, 0.16, 1.0),
        blob(0.0, 1.3, 0.3, 0.05),
    ]
}
