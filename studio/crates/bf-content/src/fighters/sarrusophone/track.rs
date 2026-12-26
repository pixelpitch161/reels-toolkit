//! The T. rex's whole performance, worked out once from the fight's events: at every sixtieth of a second its pose,
//! which way it faces, where its feet are planted, how long its tail is and what it is made of. A frame then only
//! looks up its moment, so frames can be drawn on their own and in any order.
//!
//! Feet are real: a foot stays where it was put on the floor until a stride of the fight moves it (landing on the beat)
//! or the body has moved too far from it and it takes a quick step of its own. The body only turns as far from side-on
//! as it can and still be read ([`CAP`]); it crosses that gap fast.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::ring::PictureCtx;

use super::poses as ps;
use super::rig::{IDLE, Pose, Skin, TAIL_MAX, rad};

/// A point on the floor, in ring units.
pub(crate) type W2 = [f64; 2];

/// Moments a second.
pub(super) const HZ: f64 = 60.0;
/// The ball's height over its usual place when the T. rex stands easy, and how much the ball rises when the rig does
/// (the rig is seen flatter than the ring is).
pub(super) const STAND: f64 = 1.2;
const RISE: f64 = 1.63;
/// The furthest from side-on it is drawn, and how fast it crosses to the other side (radians, radians a second).
const CAP: f64 = 0.87;
const CROSS: f64 = 17.0;
/// How far a foot may be from its place before it steps, how long such a step takes, how high feet are lifted.
const DRAG: f64 = 0.52;
const HASTE: f64 = 0.13;
const LIFT: f64 = 0.42;
/// Across the screen and toward the camera, on the floor.
const S2: f64 = std::f64::consts::FRAC_1_SQRT_2;
pub(crate) const U: W2 = [S2, -S2];
pub(crate) const D: W2 = [S2, S2];
/// Beats a stomp's shake of the body lasts, and how low it goes.
const DIP: f64 = 0.17;

/// A moment of it.
#[derive(Clone, Debug)]
pub(super) struct Sample {
    pub pose: Pose,
    /// Which way the body and the skull are drawn facing, and each tail bone (radians, as `rig::Stand`).
    pub yaw: f64,
    pub skull: f64,
    pub tail: [f64; TAIL_MAX],
    /// The feet on the floor and how high each is off it.
    pub feet: [(W2, f64); 2],
    /// How much higher the ball is than one that lies on the floor.
    pub lift: f64,
    pub bones: f64,
    pub head: bool,
    /// How hard its teeth are drawn to the enemy.
    pub bite: f64,
    pub skin: Skin,
    pub fire: [f64; 3],
    pub rock: f64,
    pub flash: f64,
    pub glare: f64,
}

/// How a pose is come to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ease {
    In,
    Out,
    Both,
    /// Past it and back.
    Snap,
}

impl Ease {
    fn at(self, u: f64) -> f64 {
        let u = u.clamp(0.0, 1.0);
        match self {
            Ease::In => u * u,
            Ease::Out => 1.0 - (1.0 - u) * (1.0 - u),
            Ease::Both => u * u * (3.0 - 2.0 * u),
            Ease::Snap => 1.0 - dmath::exp(-5.0 * u) * dmath::cos(7.0 * u) * (1.0 - u),
        }
    }
}

/// A pose it goes to.
#[derive(Clone, Debug)]
struct Key {
    t: f64,
    secs: f64,
    pose: Pose,
    ease: Ease,
}

/// A foot moved by a stride of the fight, to where the body will be.
#[derive(Clone, Copy, Debug)]
struct Swing {
    foot: usize,
    t0: f64,
    t1: f64,
    /// The body's place when it lands, and how far ahead of the hips the foot goes.
    body: W2,
    ahead: f64,
}

/// A stretch of time.
type Span = (f64, f64);

/// The fight as the T. rex lived it, sorted into what the animation needs.
#[derive(Clone, Debug, Default)]
struct Script {
    keys: Vec<Key>,
    swings: Vec<Swing>,
    /// Its stomps: when, where, which foot.
    stomps: Vec<(f64, W2, usize)>,
    /// Tail bones it has from each time on.
    bones: Vec<(f64, f64)>,
    /// Its teeth in the enemy, on the ropes, running on the spot, off the floor (and how high).
    bites: Vec<Span>,
    runs: Vec<Span>,
    hops: Vec<(f64, f64, f64)>,
    spins: Vec<Span>,
    /// Without a skull; the skull on backwards.
    headless: Vec<Span>,
    backwards: Vec<Span>,
    /// Hits it took: when, how much of its HP.
    hurts: Vec<(f64, f64)>,
    /// It shakes what is in its teeth: when, which side it throws it to.
    shakes: Vec<(f64, f64, f64)>,
    /// When it came alive, part by part.
    alive: Option<[f64; 6]>,
    /// Pushed along with its feet planted; its teeth on a burning rock; the fire going down its neck; its new heart's
    /// beats; its eye out; tugging at what is in its teeth.
    slides: Vec<Span>,
    rocks: Vec<Span>,
    gulps: Vec<Span>,
    thumps: Vec<f64>,
    dark: Vec<Span>,
    tugs: Vec<Span>,
}

/// How big the burning rock in its teeth is, in ring units.
pub(super) const ROCK: f64 = 0.40;

/// The whole performance.
#[derive(Clone, Debug, Default)]
pub(super) struct Track {
    samples: Vec<Sample>,
    /// When its spins are.
    pub spins: Vec<(f64, f64)>,
    /// Its stomps (for the prints and the dust): when, where the foot came down, which way it pointed.
    pub stomps: Vec<(f64, W2, f64)>,
}

fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}

fn wrap(a: f64) -> f64 {
    dmath::atan2(dmath::sin(a), dmath::cos(a))
}

/// The angle on the drawing (0 to the right, a quarter turn away from the viewer) of a direction on the floor.
pub(crate) fn drawn(th: f64) -> f64 {
    let v = [dmath::cos(th), dmath::sin(th)];
    dmath::atan2(-(v[0] * D[0] + v[1] * D[1]), v[0] * U[0] + v[1] * U[1])
}

/// The way on the floor of an angle on the drawing.
pub(crate) fn way(yaw: f64) -> W2 {
    let (c, s) = (dmath::cos(yaw), dmath::sin(yaw));
    [U[0] * c - D[0] * s, U[1] * c - D[1] * s]
}

/// A facing that keeps side-on enough to be read.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Prof {
    pub at: f64,
    pub right: bool,
}

impl Prof {
    pub fn new(a: f64) -> Prof {
        let right = dmath::cos(a) >= 0.0;
        let mut p = Prof { at: a, right };
        p.at = p.aim(a);
        p
    }

    /// Where it is drawn when it really faces `a`.
    fn aim(&mut self, a: f64) -> f64 {
        let c = dmath::cos(a);
        // it changes sides only well past the middle
        if self.right && c < -0.12 {
            self.right = false;
        } else if !self.right && c > 0.12 {
            self.right = true;
        }
        if self.right {
            wrap(a).clamp(-CAP, CAP)
        } else {
            PI + wrap(a - PI).clamp(-CAP, CAP)
        }
    }

    pub fn step(&mut self, a: f64, dt: f64, rate: f64) {
        let to = self.aim(a);
        let mut d = wrap(to - self.at);
        // across the front rather than round the back, so its face is seen to turn
        if d.abs() > 2.6 {
            d = d.abs() * if self.right { 1.0 } else { -1.0 };
        }
        let most = rate * dt;
        self.at = wrap(self.at + (d * (dt * 24.0).min(1.0)).clamp(-most, most));
    }
}

fn within(spans: &[Span], t: f64) -> Option<Span> {
    spans.iter().rev().find(|s| t >= s.0 && t < s.1).copied()
}

impl Script {
    fn key(&mut self, t: f64, secs: f64, pose: Pose, ease: Ease) {
        self.keys.push(Key { t, secs, pose, ease });
    }

    /// Reads fighter `k`'s events.
    fn read(p: &PictureCtx, k: usize) -> Script {
        let mut s = Script::default();
        let beat = p.show.grid.beat;
        s.bones.push((0.0, 3.0));
        s.key(0.0, 0.01, ps::MUSEUM, Ease::Both);
        s.key(p.show.grid.t_fight - 0.5 * beat, 0.5 * beat, IDLE, Ease::Both);
        let mine: Vec<&Event> = p.rec.events.iter().filter(|e| e.t <= p.t_ko).collect();
        // which foot is in front (the one that landed last)
        let mut front = 1usize;
        let mut open: Option<f64> = None;
        for e in mine {
            if e.kind == "hit" && e.who() == Some(1 - k) && e.i(3) == k as i64 {
                s.hurts.push((e.t, e.f(4)));
            }
            if e.who() != Some(k) {
                continue;
            }
            let t = e.t;
            match e.kind.as_str() {
                "sx_step" => {
                    let foot = e.i(3).rem_euclid(2) as usize;
                    let (to, t1) = ([e.f(6), e.f(7)], e.f(8));
                    let pose = if foot == 0 { ps::STRIDE_L } else { ps::STRIDE_R };
                    s.key(t, (t1 - t).max(0.05), pose, Ease::Both);
                    s.swings.push(Swing {
                        foot,
                        t0: t,
                        t1,
                        body: to,
                        ahead: 0.62,
                    });
                }
                "sx_stomp" => {
                    front = e.i(3).rem_euclid(2) as usize;
                    s.stomps.push((t, [e.f(4), e.f(5)], front));
                    s.key(t + 0.02, 0.45 * beat, IDLE, Ease::Both);
                }
                "sx_wind" => s.key(t + 0.02, 0.5 * beat, ps::WIND, Ease::Out),
                "sx_lunge" => {
                    let (to, t1) = ([e.f(5), e.f(6)], e.f(7));
                    s.key(t, (t1 - t).max(0.03), ps::LEAP, Ease::In);
                    let foot = 1 - front;
                    s.swings.push(Swing {
                        foot,
                        t0: t,
                        t1,
                        body: to,
                        ahead: 0.72,
                    });
                    front = foot;
                    open = Some(t);
                }
                "sx_chomp" => {
                    let what = e.i(3);
                    s.key(t, 0.03, ps::CHOMP, Ease::Out);
                    let t0 = open.take().unwrap_or(t);
                    match what {
                        1 => s.bites.push((lerp(t0, t, 0.55), t + 0.33 * beat)),
                        2 => {}
                        3 => s.bites.push((lerp(t0, t, 0.55), t + 1.5 * beat)),
                        _ => s.key(t + 0.05, 0.10, ps::CLACK, Ease::Out),
                    }
                    match what {
                        1 => s.shakes.push((t, 0.33 * beat, e.f(8))),
                        3 => s.tugs.push((t, t + 1.5 * beat)),
                        _ => {}
                    }
                }
                "sx_let" => s.key(t, 0.09, ps::FLUNG, Ease::Out),
                "sx_spin" => {
                    let (t1, t2) = (e.f(4), e.f(5));
                    s.key(t + 0.07, 0.14, ps::SPIN, Ease::Both);
                    s.spins.push((t, t2));
                    s.key(t1 + 0.4 * (t2 - t1), 0.6 * (t2 - t1), IDLE, Ease::Both);
                }
                "sx_bones" => s.bones.push((t, e.i(3) as f64)),
                "sx_stumble" => {
                    let t1 = e.f(4);
                    if e.i(3) != 0 {
                        s.key(t + 0.08, 0.16, ps::CHIN, Ease::In);
                        s.key(t1 - 0.3, 0.3, IDLE, Ease::Both);
                    } else {
                        s.key(t + 0.08, 0.14, ps::TRIP, Ease::Out);
                        s.key(t1 - 0.1, 0.2, IDLE, Ease::Both);
                    }
                }
                "sx_rope" => {
                    let t1 = e.f(7);
                    s.key(t + 0.03, 0.12, ps::ROPE, Ease::Out);
                    s.runs.push((t + 0.1, t1));
                }
                "sx_twang" => {
                    let t1 = e.f(7);
                    s.key(t, 0.08, ps::FLY, Ease::Out);
                    s.hops.push((t, t1, 1.1));
                    s.key(t1, 0.3, IDLE, Ease::Snap);
                    s.stomps.push((t1, [e.f(5), e.f(6)], 0));
                }
                "sx_skull_off" => {
                    let (t1, t2) = (e.f(7), e.f(8));
                    s.key(t, 0.08, ps::REEL, Ease::Out);
                    s.key(t1 - 0.05, 0.3, ps::GROPE, Ease::Both);
                    s.key(t2 - 0.12, 0.12, ps::CHIN, Ease::Both);
                    s.headless.push((t, t2));
                }
                "sx_skull_on" => {
                    let t1 = e.f(3);
                    s.key(t, 0.2, IDLE, Ease::Snap);
                    s.backwards.push((t, t1));
                }
                // ---- BABY TEETH
                "sx_egg" => {
                    s.key(t + 0.02, 0.35 * beat, ps::SQUAT, Ease::Both);
                    s.key(t + 1.15 * beat, 0.3 * beat, IDLE, Ease::Snap);
                }
                "sx_pop" => {
                    s.key(t, 0.07, ps::FLUNG, Ease::Out);
                    s.key(t + 0.5 * beat, 0.4 * beat, IDLE, Ease::Both);
                }
                // ---- STUCK IN AMBER
                "sx_drool" => {
                    let t1 = e.f(3);
                    s.key(t + 0.02, 0.45 * beat, ps::GULP, Ease::Both);
                    s.key(t1 - 0.42 * beat, 0.38 * beat, ps::WIND, Ease::Out);
                }
                "sx_sling" => {
                    s.key(t, 0.08, ps::SPIT, Ease::Out);
                    s.key(t + 0.45 * beat, 0.3 * beat, IDLE, Ease::Both);
                }
                "sx_push" => match e.i(3) {
                    0 => {
                        s.key(t - 0.1, 0.12, ps::PUSH, Ease::Out);
                        s.key(t + 0.12, 0.3 * beat, ps::STRAIN, Ease::Both);
                    }
                    _ => {
                        s.key(t - 0.11, 0.09, ps::PAT, Ease::Out);
                        s.key(t, 0.06, ps::PUSH, Ease::In);
                    }
                },
                "sx_turn" => {
                    let t1 = e.f(3);
                    s.key(t + 0.03, 0.42 * beat, ps::SHOULDER, Ease::Both);
                    s.key(t1 - 0.42 * beat, 0.34 * beat, ps::COIL, Ease::Out);
                }
                "sx_whack" => {
                    s.key(t - 0.04, 0.09, ps::WHACK, Ease::Out);
                    if e.i(9) == 0 {
                        s.key(t + 0.45 * beat, 0.25 * beat, ps::SHOULDER, Ease::Both);
                    } else {
                        s.key(t + 0.8 * beat, 0.4 * beat, IDLE, Ease::Both);
                    }
                }
                "sx_rebound" => {
                    let t1 = e.f(7);
                    s.key(t + 0.04, 0.12, ps::AGHAST, Ease::Out);
                    s.key(t1 - 0.4 * beat, 0.3 * beat, ps::COIL, Ease::Out);
                }
                "sx_scoop" => {
                    let t1 = e.f(7);
                    s.key(t, 0.08, ps::FLY, Ease::Out);
                    s.hops.push((t, t1, 0.75));
                    s.key(t1, 0.12, ps::SIT, Ease::Out);
                    s.key(t1 + 0.7 * beat, 0.3 * beat, IDLE, Ease::Snap);
                }
                "sx_unstuck" => {
                    s.keys.retain(|q| q.t <= t);
                    s.key(t, 0.08, ps::REEL, Ease::Out);
                    s.key(t + 0.32, 0.25, IDLE, Ease::Both);
                }
                // ---- METEOR SNACK
                "sx_plant" => {
                    let t1 = e.f(3);
                    s.key(t + 0.5 * beat, 0.35 * beat, ps::BRACE, Ease::Both);
                    s.slides.push((t1 - 0.35 * beat, t1));
                }
                "sx_catch" => {
                    let t1 = e.f(7);
                    s.key(t, 0.04, ps::CAUGHT, Ease::Out);
                    s.slides.push((t, t1 + 0.1));
                    s.rocks.push((t, f64::INFINITY));
                }
                "sx_crunch" => {
                    if let Some(r) = s.rocks.last_mut() {
                        r.1 = t;
                    }
                    s.key(t - 0.03, 0.05, ps::CHEW, Ease::Out);
                    for i in 0..3 {
                        let a = t + (0.22 + 0.25 * f64::from(i)) * beat;
                        s.key(a, 0.10 * beat, ps::MUNCH, Ease::Out);
                        s.key(a + 0.11 * beat, 0.08 * beat, ps::CHEW, Ease::In);
                    }
                }
                "sx_gulp" => {
                    s.key(t, 0.25 * beat, ps::GULP, Ease::Out);
                    s.gulps.push((t, e.f(3)));
                    s.dark.push((t + 0.1, f64::INFINITY));
                }
                "sx_thump" => {
                    s.thumps.push(t);
                    let on = s.alive.get_or_insert([f64::INFINITY; 6]);
                    match e.i(3) {
                        0 => {
                            on[0] = t;
                            s.key(t, 0.5 * beat, ps::PANT, Ease::Both);
                        }
                        1 => (on[1], on[2]) = (t, t),
                        2 => {
                            (on[3], on[4]) = (t, t);
                            s.key(t, 0.4 * beat, IDLE, Ease::Both);
                        }
                        _ => {
                            on[5] = t;
                            s.key(t, 0.06, ps::ARMS, Ease::Out);
                        }
                    }
                }
                "sx_eye" => {
                    if let Some(d) = s.dark.last_mut() {
                        d.1 = t;
                    }
                    s.key(t + 0.02, 0.45 * beat, ps::WIND, Ease::Both);
                }
                "sx_roar" => {
                    s.key(t, 0.07, ps::ROAR, Ease::Out);
                    s.key(t + 1.15 * beat, 0.3 * beat, IDLE, Ease::Both);
                }
                "sx_break" => {
                    open = None;
                    // whatever was planned after this moment is off
                    s.keys.retain(|q| q.t <= t);
                    for q in s.swings.iter_mut().filter(|q| q.t1 > t) {
                        q.t1 = t;
                    }
                    for v in [
                        &mut s.bites,
                        &mut s.runs,
                        &mut s.spins,
                        &mut s.headless,
                        &mut s.backwards,
                    ] {
                        for q in v.iter_mut().filter(|q| q.1 > t) {
                            q.1 = t;
                        }
                    }
                    s.key(t, 0.08, ps::REEL, Ease::Out);
                    s.key(t + 0.32, 0.25, IDLE, Ease::Both);
                }
                _ => {}
            }
        }
        // a K.O. on the way there: it comes alive all the same
        if let Some(on) = s.alive.as_mut() {
            for (i, a) in on.iter_mut().enumerate().filter(|a| a.1.is_infinite()) {
                *a = p.t_hs + 0.25 * i as f64;
            }
        }
        for v in [&mut s.dark, &mut s.rocks] {
            for q in v.iter_mut() {
                q.1 = q.1.min(p.t_hs + 0.3);
            }
        }
        // after the K.O.: the winner roars, walks to the middle, and home; the loser is put together again
        let g = &p.show.grid;
        s.keys.retain(|q| q.t < p.t_ko);
        if k == p.win {
            s.key(p.t_ko + 0.02, 0.3, IDLE, Ease::Both);
            // it lays one more egg (`super::hatch`), and roars again when what is in it does
            let egg = p.t_hs + super::hatch::LAST[0];
            s.key(egg + 0.02, 0.18, ps::SQUAT, Ease::Both);
            s.key(egg + 0.55, 0.2, IDLE, Ease::Snap);
            let mut t = p.t_hs + 3.4;
            while t + 1.7 < g.t_glide {
                s.key(t, 0.25, ps::GULP, Ease::Out);
                s.key(t + 0.3, 0.16, ps::ROAR, Ease::Snap);
                s.key(t + 1.35, 0.35, IDLE, Ease::Both);
                t += 4.0 * g.bar;
            }
        }
        s.key(g.t_rev, 0.8, ps::MUSEUM, Ease::Both);
        s.keys.sort_by(|a, b| a.t.total_cmp(&b.t));
        s
    }
}

/// A foot now.
#[derive(Clone, Copy, Debug)]
struct Foot {
    at: W2,
    /// A step under way: from, to, when, how high.
    step: Option<(W2, W2, f64, f64, f64)>,
}

impl Track {
    /// Works out fighter `k`'s performance.
    pub fn new(p: &PictureCtx, k: usize) -> Track {
        let s = Script::read(p, k);
        let g = &p.show.grid;
        let n = (g.dur * HZ).ceil() as usize + 2;
        let dt = 1.0 / HZ;
        let beat = g.beat;
        let o = 1 - k;
        let mut samples: Vec<Sample> = Vec::with_capacity(n);
        let mut stomps = Vec::new();
        // where the bodies are and which way it faces
        let body = |t: f64| p.fighter(k, t.min(g.dur)).p;
        let foe = |t: f64| p.fighter(o, t.min(g.dur)).p;
        let facing = |t: f64| -> f64 {
            let me = body(t);
            if t < g.t_fight || t >= p.t_hs {
                // out of the fight: to the middle in its corner; the winner to the viewer's side it last looked to
                let q = foe(t);
                let to = if t < g.t_fight || t >= g.t_glide {
                    [-me[0], -me[1]]
                } else {
                    [q[0] - me[0], q[1] - me[1]]
                };
                return dmath::atan2(to[1], to[0]);
            }
            p.run.f("TH", p.sim_i(t.min(p.t_ko)), k).unwrap_or(0.0)
        };
        let mut prof = Prof::new(drawn(facing(0.0)));
        let mut head = prof;
        let mut tail_w = 0.0;
        let mut yaws: Vec<f64> = Vec::with_capacity(n);
        let (mut key, mut from) = (0usize, s.keys[0].pose);
        let mut pose = from;
        let home = |b: W2, yaw: f64, j: usize, ahead: f64| -> W2 {
            let f = way(yaw);
            let side = way(yaw + 0.5 * PI);
            let sd = if j == 0 { 0.17 } else { -0.17 };
            let x = -0.62 + ahead;
            [b[0] + f[0] * x + side[0] * sd, b[1] + f[1] * x + side[1] * sd]
        };
        let rest = |j: usize| if j == 0 { 0.52 } else { 0.10 };
        let b0 = body(0.0);
        let mut feet = [0, 1].map(|j| Foot {
            at: home(b0, prof.at, j, rest(j)),
            step: None,
        });
        let mut next = 0usize;
        let mut look = 0.0f64;
        let mut p_was = b0;
        for i in 0..n {
            let t = i as f64 * dt;
            let me = body(t);
            let vel = [(me[0] - p_was[0]) / dt, (me[1] - p_was[1]) / dt];
            p_was = me;
            let in_fight = t >= g.t_fight && t < p.t_hs;
            // ---- the pose
            while key + 1 < s.keys.len() && t >= s.keys[key + 1].t {
                key += 1;
                from = pose;
            }
            let kk = &s.keys[key];
            pose = from.to(&kk.pose, kk.ease.at((t - kk.t) / kk.secs.max(1e-3)));
            let mut q = pose;
            // ---- facing
            let spin = in_fight && within(&s.spins, t).is_some();
            let back = within(&s.backwards, t);
            let real = drawn(facing(t));
            let rate = if spin { 40.0 } else { CROSS };
            if spin {
                // it really goes round: every side of it is seen
                let d = wrap(real - prof.at);
                prof.at = wrap(prof.at + d.clamp(-rate * dt, rate * dt));
                prof.right = dmath::cos(prof.at) >= 0.0;
            } else {
                prof.step(real, dt, rate);
            }
            tail_w = lerp(tail_w, if spin { 1.0 } else { 0.0 }, (dt * 14.0).min(1.0));
            yaws.push(prof.at + wrap(real - prof.at) * tail_w);
            // the skull looks at the enemy a little, and keeps side-on while the body spins under it
            let to = foe(t);
            let gap = [to[0] - me[0], to[1] - me[1]];
            let want = if in_fight && !spin && back.is_none() {
                wrap(drawn(dmath::atan2(gap[1], gap[0])) - prof.at).clamp(-0.45, 0.45)
            } else {
                0.0
            };
            look = lerp(look, want, (dt * 10.0).min(1.0));
            let mut sk = prof.at + look + rad(pose.skull[1]);
            if spin {
                head.step(sk, dt, 30.0);
                sk = head.at;
            } else {
                head = Prof {
                    at: sk,
                    right: dmath::cos(sk) >= 0.0,
                };
            }
            if let Some((t0, t1)) = back {
                // on the wrong way round; then it spins home
                sk += PI;
                let _ = (t0, t1);
            } else if let Some(&(_, t1)) = s.backwards.iter().rev().find(|b| t >= b.1 && t < b.1 + 0.3) {
                let u = (t - t1) / 0.3;
                sk += PI * (1.0 - Ease::Both.at(u)) + TAU * Ease::Both.at(u);
            }
            // ---- life: breath, the tail's sway, the arms' twitch, the weight of a stomp
            let ph = t / beat;
            q.dz += 0.022 * dmath::sin(ph * PI);
            q.tail[0] += 2.0 * dmath::sin(ph * PI + 0.7);
            q.tail[3] += 2.2 * dmath::sin(ph * PI * 0.5);
            let eighth = (ph * 2.0).fract();
            q.arm[1] += 14.0 * dmath::exp(-eighth * 6.0);
            for &(ts, ..) in s.stomps.iter().rev().filter(|x| x.0 <= t).take(2) {
                let a = (t - ts) / beat;
                if a < 1.0 {
                    let w = dmath::exp(-a / DIP) * dmath::cos(a * 9.0);
                    q.dz -= 0.15 * w;
                    q.jaw += 9.0 * w.max(0.0);
                    q.tail[0] += 12.0 * dmath::exp(-a / 0.22) * dmath::sin(a * 11.0);
                }
            }
            if let Some(&(th, d)) = s.hurts.iter().rev().find(|h| h.0 <= t) {
                let a = (t - th) / 0.26;
                if a < 1.0 {
                    let w = (d / 6.0).clamp(0.15, 0.8) * (1.0 - a) * (1.0 - a);
                    q = q.to(&ps::REEL, w);
                }
            }
            for &tb in s.thumps.iter().rev().filter(|x| **x <= t).take(1) {
                // the heart: twice, as hearts do
                let a = (t - tb) / beat;
                let one = |a: f64| if a < 0.0 { 0.0 } else { dmath::exp(-a / 0.12) };
                q.dz += 0.13 * one(a) + 0.08 * one(a - 0.28);
                q.tail[0] += 9.0 * one(a);
            }
            if let Some((t0, _)) = within(&s.tugs, t) {
                // it heaves its way, then is heaved back
                let u = (t - t0) / beat;
                q.dx -= 0.24 * dmath::sin(u * TAU);
                q.pitch += 9.0 * dmath::sin(u * TAU);
                q.tail[2] += 22.0 * dmath::sin(u * TAU);
            }
            let pushed = within(&s.slides, t);
            if let Some(&(ts, secs, side)) = s.shakes.iter().find(|x| t >= x.0 && t < x.0 + x.1) {
                // it shakes what it has caught
                let u = (t - ts) / secs;
                sk += -0.35 * side * dmath::sin(u * PI);
                q.nyaw += -14.0 * side * dmath::sin(u * PI);
            }
            // ---- the ball's height
            let mut lift = STAND + RISE * q.ball().1;
            let mut air = 0.0;
            if let Some(&(t0, t1, h)) = s.hops.iter().find(|h| t >= h.0 && t < h.1) {
                let u = (t - t0) / (t1 - t0);
                air = h * 4.0 * u * (1.0 - u);
                lift += air;
            }
            // ---- the feet
            while next < s.swings.len() && t >= s.swings[next].t0 {
                let w = s.swings[next];
                next += 1;
                if w.t1 > t {
                    let mut pr = prof;
                    let yaw = pr.aim(drawn(facing(w.t1)));
                    let to = home(w.body, yaw, w.foot, w.ahead);
                    let f = &mut feet[w.foot];
                    f.step = Some((f.at, to, t, w.t1, LIFT));
                    f.at = to;
                }
            }
            let run = within(&s.runs, t);
            let mut out = [([0.0; 2], 0.0); 2];
            for j in 0..2 {
                let there = home(me, prof.at, j, rest(j));
                if let Some((.., t1, _)) = feet[j].step
                    && t >= t1
                {
                    let f = way(prof.at);
                    stomps.push((t1, feet[j].at, dmath::atan2(f[1], f[0])));
                    feet[j].step = None;
                }
                let gone = {
                    let q = feet[j].at;
                    let v = [there[0] - q[0], there[1] - q[1]];
                    (v[0] * v[0] + v[1] * v[1]).sqrt()
                };
                let other = feet[1 - j].step.is_some();
                if pushed.is_some() {
                    // feet planted wide, pushed along with the body
                    let to = home(me, prof.at, j, if j == 0 { 0.95 } else { -0.02 });
                    let q = feet[j].at;
                    let u = (dt * 22.0).min(1.0);
                    feet[j].at = [lerp(q[0], to[0], u), lerp(q[1], to[1], u)];
                    feet[j].step = None;
                }
                if pushed.is_none() && feet[j].step.is_none() && air == 0.0 && gone > if other { 1.0 } else { DRAG } {
                    // a quick step of its own, a little ahead of where the body is going
                    let to = [there[0] + vel[0] * 0.10, there[1] + vel[1] * 0.10];
                    let slow = !in_fight && t > p.t_hs;
                    let secs = if slow { 0.26 } else { HASTE };
                    feet[j].step = Some((feet[j].at, to, t, t + secs, 0.24));
                    feet[j].at = to;
                }
                out[j] = match feet[j].step {
                    Some((a, b, t0, t1, h)) => {
                        let u = ((t - t0) / (t1 - t0).max(1e-3)).clamp(0.0, 1.0);
                        let e = u * u * (3.0 - 2.0 * u);
                        // up early, down hard
                        let up = dmath::sin(PI * u.sqrt().min(1.0)).max(0.0);
                        ([lerp(a[0], b[0], e), lerp(a[1], b[1], e)], h * up)
                    }
                    None => (feet[j].at, 0.0),
                };
                if let Some((t0, _)) = run {
                    // legs going, body staying
                    let a = (t - t0) / beat * 2.0 * TAU + if j == 0 { 0.0 } else { PI };
                    let x = 0.38 + 0.48 * dmath::cos(a);
                    out[j] = (home(me, prof.at, j, x), (0.34 * dmath::sin(a)).max(0.0));
                    feet[j].at = home(me, prof.at, j, 0.4);
                }
                if air > 0.0 {
                    let kick = 0.25 * dmath::sin(t * 26.0 + if j == 0 { 0.0 } else { PI });
                    out[j] = (home(me, prof.at, j, 0.35 + kick), air + 0.12);
                    feet[j].at = home(me, prof.at, j, rest(j));
                    feet[j].step = None;
                }
            }
            // ---- tail bones: they come on and off one at a time
            let want = s.bones.iter().rev().find(|b| b.0 <= t).map_or(3.0, |b| b.1);
            let had = samples.last().map_or(want, |x| x.bones);
            let bones = if t >= g.t_glide {
                lerp(want, 3.0, ((t - g.t_glide) / 0.8).clamp(0.0, 1.0))
            } else if want > had {
                (had + dt / 0.12).min(want)
            } else {
                want
            };
            let tail = std::array::from_fn(|j| {
                // each bone follows the one before it, a moment later
                let ago = (j as f64 * 0.022 * HZ).round() as usize;
                yaws[i.saturating_sub(ago)] + PI
            });
            let bite = within(&s.bites, t).map_or(0.0, |(t0, _)| Ease::Both.at((t - t0) / 0.07));
            let hurt = s.hurts.iter().rev().find(|h| h.0 <= t).map_or(0.0, |h| {
                let a = t - h.0;
                if a < 0.05 { 0.75 } else { 0.0 }
            });
            samples.push(Sample {
                pose: q,
                yaw: prof.at,
                skull: sk,
                tail,
                feet: out,
                lift,
                bones,
                head: within(&s.headless, t).is_none(),
                bite,
                skin: skin(&s, g.t_glide, t),
                fire: within(&s.gulps, t).map_or([0.0; 3], |(t0, t1)| {
                    // a glowing lump goes down, from the skull to the ribs
                    let u = 3.6 * (t - t0) / (t1 - t0) - 0.3;
                    std::array::from_fn(|i| (1.0 - (u - (2 - i) as f64).abs() * 0.9).clamp(0.0, 1.0))
                }),
                rock: if within(&s.rocks, t).is_some() { ROCK } else { 0.0 },
                flash: hurt,
                glare: if within(&s.dark, t).is_some() {
                    0.0
                } else {
                    // it lights up when it opens again
                    s.dark.last().map_or(1.0, |d| {
                        let a = t - d.1;
                        if a < 0.0 {
                            1.0
                        } else {
                            1.15 + 1.6 * dmath::exp(-a / 0.5)
                        }
                    })
                },
            });
        }
        Track {
            samples,
            spins: s.spins,
            stomps,
        }
    }

    /// The moment `t`.
    pub fn at(&self, t: f64) -> Option<&Sample> {
        let i = (t.max(0.0) * HZ).round() as usize;
        self.samples.get(i.min(self.samples.len().saturating_sub(1)))
    }
}

/// How much of it is alive at `t`: part by part from METEOR SNACK on, and bones again for the last bar, so the video
/// ends as it began.
fn skin(s: &Script, t_glide: f64, t: f64) -> Skin {
    let Some(on) = s.alive else {
        return [0.0; 6];
    };
    let off = ((t - t_glide) / 0.7).clamp(0.0, 1.0);
    std::array::from_fn(|i| ((t - on[i]) / 0.22).clamp(0.0, 1.0) * (1.0 - off))
}
