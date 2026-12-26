//! What the enemy does with its costume, all by itself: the puff of a raspberry hits its face, its ears shoot up, its horns follow
//! the cape like a cat, it scrapes, steams, crouches, gallops with its ears flapping and its bell a hop behind, and shakes its
//! head when it is over. Whoever covers the Baritone with a hand must still see a furious ball.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;

use super::act::{Ball, Pose, Poses, Scene};
use super::cape::place;
use super::draw::{
    BLACK_EDGE, INK, NEAR, P2, PINK, Patch, RIGHT, W2, WHITE, along, dim, dirv, lerp, lerp_p, polar, pop, put, px, rnd,
    round, spring, ss,
};
use super::ole::Pass;
use super::wear::Costume;

const FPS: f64 = 60.0;

/// What is new on it from `t` on.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Worn {
    t: f64,
    horns: f64,
    bent: f64,
    slip: f64,
    daisy: bool,
    lick: bool,
}

/// The enemy's temper over a whole fight.
#[derive(Default)]
pub(super) struct Temper {
    from: f64,
    worn: Vec<Worn>,
    /// Events of the other moves that change what it wears: `(t, what)`, 0 takes bends and slips off, 1 the bull's tongue.
    other: Vec<(f64, u8)>,
    /// How far the bell swings, 60 times a second (radians).
    bell: Vec<f32>,
}

/// Where a way on the floor points on the picture: 0 up, plus to the right.
pub(super) fn points(w: W2) -> f64 {
    let (x, y) = (
        w[0] * RIGHT[0] + w[1] * RIGHT[1],
        (w[0] * NEAR[0] + w[1] * NEAR[1]) * 0.8,
    );
    dmath::atan2(x, -y)
}

/// Where the horns stand when they are levelled along `a`: not quite upside down.
fn levelled(a: f64) -> f64 {
    a.clamp(-2.15, 2.15)
}

/// The way of the enemy's run at `u` (0 to 1) of its curve.
fn way(l: &super::ole::Lock, u: f64) -> W2 {
    let d = |i: usize| 2.0 * (1.0 - u) * (l.b[i] - l.from[i]) + 2.0 * u * (l.c[i] - l.b[i]);
    let (x, y) = (d(0), d(1));
    let n = dmath::hypot(x, y).max(1e-6);
    [x / n, y / n]
}

/// The moments of a call: when the puff leaves him, when it hits, when the two scrapes are.
#[derive(Clone, Copy, Debug)]
struct Beats {
    blow: f64,
    hit: f64,
    scrapes: [f64; 2],
}

fn beats(q: &Pass, beat: f64) -> Option<Beats> {
    let c = q.call?;
    let long = (c.beats.max(1)) as f64;
    let blow = c.t + if long >= 2.0 { 0.9 * beat } else { 0.0 };
    // (a long call: he blows it when he has whirled the cape once)
    Some(Beats {
        blow,
        hit: blow + (0.34 * beat).min(0.2),
        scrapes: if long >= 2.0 {
            [c.lock - 0.62 * beat, c.lock - 0.20 * beat]
        } else {
            [c.lock - 0.42 * beat, c.lock - 0.10 * beat]
        },
    })
}

/// How red it is with rage: a little when the puff hits it, more with each scrape, all red at the gallop; the ropes cool it down.
pub(super) fn rage(q: &Pass, t: f64, beat: f64) -> f64 {
    if q.off.is_some_and(|o| t >= o) {
        return 0.0;
    }
    let called = beats(q, beat).map_or(0.0, |b| {
        0.25 * ss(b.hit, b.hit + 0.10, t)
            + 0.25 * ss(b.scrapes[0], b.scrapes[0] + 0.08, t)
            + 0.25 * ss(b.scrapes[1], b.scrapes[1] + 0.08, t)
    });
    q.lock.map_or(called, |l| {
        called.max(ss(l.t - 0.05, l.go, t)) * (1.0 - ss(l.yank, l.yank + 0.3 * beat, t))
    })
}

/// How far along its run it is, 0 to 1, by where the fight has it.
fn run_u(q: &Pass, t: f64) -> f64 {
    q.lock
        .map_or(0.0, |l| ((t - l.go) / (l.cloth - l.go).max(1e-6)).clamp(0.0, 1.0))
}

/// How many hops it has made: they get longer with its pace.
fn hops(u: f64) -> f64 {
    3.6 * (0.55 * u + 0.45 * u * u)
}

impl Temper {
    pub(super) fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "bhp_start" | "bhl_start" | "bhr_start" => self.other.push((e.t, 0)),
            "bhl_slurp" => self.other.push((e.t, 1)),
            _ => {}
        }
    }

    pub(super) fn finish(&mut self, p: &PictureCtx, k: usize, poses: &Poses, passes: &[Pass]) {
        self.from = p.show.grid.t_fight;
        self.dress(passes);
        // the bell: a weight on a string under a ball that is thrown about
        let n = ((p.t_ko - self.from) * FPS).ceil().clamp(1.0, FPS * 80.0) as usize + 1;
        let (mut th, mut w) = (0.0f64, 0.0f64);
        let x = |t: f64| {
            let q = place(p, 1 - k, t);
            q[0] * RIGHT[0] + q[1] * RIGHT[1]
        };
        let dt = 1.0 / (FPS * 4.0);
        for i in 0..n {
            for s in 0..4 {
                let t = self.from + i as f64 / FPS + f64::from(s) * dt;
                let h = 1.0 / 30.0;
                let a = (x(t + h) - 2.0 * x(t) + x(t - h)) / (h * h);
                let up = poses.at(t).foe_z;
                w += (-150.0 * dmath::sin(th) - 5.0 * w - 2.2 * a + 3.0 * up * dmath::sin(t * 31.0)) * dt;
                w = w.clamp(-26.0, 26.0);
                th += w * dt;
                if th.abs() > 1.25 {
                    // (it knocks on the ball)
                    th = th.clamp(-1.25, 1.25);
                    w *= -0.4;
                }
            }
            self.bell.push(th as f32);
        }
    }

    /// The ladder of its costume.
    fn dress(&mut self, passes: &[Pass]) {
        let mut now = Worn {
            t: self.from,
            horns: 18.0,
            bent: 0.0,
            slip: 0.0,
            daisy: false,
            lick: false,
        };
        let mut out = vec![now];
        let mut others = self.other.iter().copied().peekable();
        let mut step = |now: &mut Worn, t: f64, change: &dyn Fn(&mut Worn)| {
            let was = *now;
            change(now);
            if (Worn { t: was.t, ..*now }) != was {
                now.t = t.max(was.t);
                out.push(*now);
            }
        };
        for q in passes {
            while let Some((t, what)) = others.next_if(|o| o.0 <= q.from()) {
                step(&mut now, t, &|w| {
                    (w.bent, w.slip) = (0.0, 0.0);
                    (w.daisy, w.lick) = (w.daisy || what == 1, what == 1);
                });
            }
            let t = q.from() + 0.12;
            step(&mut now, t, &|w| {
                w.horns = w.horns.max(if q.rung >= 10 {
                    32.0
                } else if q.rung >= 4 {
                    26.0
                } else {
                    18.0
                });
                if q.rung == 6 {
                    w.bent = 1.0;
                }
                if q.rung == 7 {
                    w.slip = PI;
                }
                if q.rung == 10 {
                    (w.daisy, w.lick) = (true, true);
                }
            });
            if let Some(c) = q.crash {
                step(&mut now, c + 0.02, &|w| {
                    // a post bends them, the next ropes knock everything straight again
                    let post = q.rung == 5 && q.lock.is_some_and(|l| l.post);
                    w.bent = f64::from(u8::from(post));
                    if q.rung != 7 {
                        w.slip = 0.0;
                    }
                    w.lick = false;
                });
            }
        }
        for (t, what) in others {
            step(&mut now, t, &|w| {
                (w.bent, w.slip) = (0.0, 0.0);
                (w.daisy, w.lick) = (w.daisy || what == 1, what == 1);
            });
        }
        self.worn = out;
    }

    /// What it has on at `t`, before it does anything with it.
    fn base(&self, t: f64) -> Costume {
        let i = self.worn.partition_point(|w| w.t <= t).max(1) - 1;
        let Some(&w) = self.worn.get(i) else {
            return Costume::default();
        };
        let nothing = Worn {
            horns: 0.0,
            daisy: false,
            ..w
        };
        let was = i.checked_sub(1).map_or(nothing, |i| self.worn[i]);
        let age = t - w.t;
        let grown = pop(age / 0.28);
        // (a slipping costume goes on past where it stops, and comes back)
        let slid = 1.0 - spring(age, 2.2, 6.5);
        let slip = if w.slip < was.slip {
            lerp(was.slip, TAU, slid)
        } else {
            lerp(was.slip, w.slip, slid)
        };
        Costume {
            horns: lerp(was.horns, w.horns, grown),
            bent: lerp(was.bent, w.bent, 1.0 - spring(age, 5.0, 9.0)).clamp(-0.3, 1.2),
            slip: if (slip - TAU).abs() < 1e-3 { 0.0 } else { slip },
            daisy: w.daisy,
            lick: w.lick,
            ..Costume::default()
        }
    }

    fn swing(&self, t: f64) -> f64 {
        let x = ((t - self.from) * FPS).max(0.0);
        let i = (x.floor() as usize).min(self.bell.len().saturating_sub(1));
        let at = |i: usize| self.bell.get(i).copied().map_or(0.0, f64::from);
        lerp(at(i), at((i + 1).min(self.bell.len().saturating_sub(1))), x - x.floor())
    }

    /// Its costume at the scene's moment, `q` the pass that is on; `cape` where the cape is on the floor at a time (ring frame).
    pub(super) fn costume(&self, s: &Scene<'_>, q: Option<&Pass>, cape: impl Fn(f64) -> Option<W2>) -> Costume {
        let t = s.t;
        let base = self.base(t);
        let mut c = Costume {
            bell: s.pose.bell,
            swing: 16.0 * self.swing(t),
            // at ease: an ear flicks now and then, and it looks a little where it goes
            ears: 0.5 + 0.25 * flick(t),
            slide: 0.16 * dmath::sin(points(dirv(s.pose.foe_th))),
            ..base
        };
        if t >= s.p.t_ko {
            return c;
        }
        let Some(q) = q else { return c };
        let beat = s.beat;
        let slipped = base.slip.abs() > 0.4;
        let foe = s.foe;
        // where the cape is, some three frames ago: like a cat
        let stare = cape(t - 0.10).map_or(0.0, |w| {
            let a = points([w[0] - foe[0], w[1] - foe[1]]);
            if a.abs() < PI / 2.0 {
                0.75 * dmath::sin(a)
            } else {
                0.75 * a.signum()
            }
        });
        let lock = q.lock.filter(|l| t >= l.t);
        if lock.is_none() || q.off.is_some_and(|o| t >= o) {
            let Some(b) = beats(q, beat).filter(|_| q.off.is_none()) else {
                return c;
            };
            let on = pop((t - b.hit) / 0.13) * f64::from(u8::from(t >= b.hit));
            let near = ss(b.scrapes[0] - 0.1, b.scrapes[1] + 0.1, t);
            let laid = if q.rung == 2 {
                ss(b.scrapes[0] - 0.05, b.scrapes[0] + 0.05, t)
            } else {
                0.0
            };
            c.ears = lerp(lerp(c.ears, 1.06, on), 0.12, laid.max(0.5 * near));
            c.slide = lerp(c.slide, stare, ss(b.hit + 0.03, b.hit + 0.16, t));
            c.dip = 0.22 * near;
            if q.rung == 11 {
                // it sniffs first
                c.dip = 0.30 * (0.5 - 0.5 * dmath::cos(TAU * 2.0 * (t - b.hit).max(0.0) / beat));
            }
            // it shakes with rage, more and more
            c.slide += 0.05 * near * dmath::sin(t * 95.0);
            if slipped {
                // it cannot see a thing: ears that hang do not stand up
                (c.slide, c.dip, c.ears) = (0.2 * dmath::sin(t * 17.0), 0.0, 0.35);
            }
            return c;
        }
        let Some(l) = lock else { return c };
        let run = run_u(q, t);
        let head = levelled(points(way(&l, run)));
        if t < l.cloth {
            let down = ss(l.t, lerp(l.t, l.go, 0.7), t);
            c.slide = lerp(stare, head, down);
            c.dip = lerp(0.22, 0.42, down) * (1.0 - 0.4 * run);
            c.ears = lerp(0.6, 0.0, down);
            if t >= l.go {
                let h = hops(run) * PI;
                c.flap = 0.42 * dmath::sin(2.0 * h);
                c.swing += 9.0 * dmath::sin(2.0 * h - 1.4);
            }
            if slipped {
                (c.slide, c.dip, c.ears) = (0.25 * dmath::sin(t * 23.0), 0.0, 0.4);
            }
            return c;
        }
        let out = points([l.e[0] - l.a[0], l.e[1] - l.a[1]]);
        if t < l.yank && l.how == 0 {
            let u = ((t - l.cloth) / (l.yank - l.cloth)).clamp(0.0, 1.0);
            c.slide = super::act::turn(head, levelled(out), u) + 0.10 * dmath::sin(t * 70.0);
            c.dip = 0.0;
            c.under = l.how == 0;
            if slipped {
                c.slide = 0.0;
            }
            return c;
        }
        if t < l.crash && l.how == 1 {
            let h = 2.0 * PI * (hops(1.0) + on(&l, t));
            (c.slide, c.dip, c.ears) = (levelled(out), 0.25, 0.0);
            c.flap = 0.42 * dmath::sin(h);
            c.swing += 9.0 * dmath::sin(h - 1.4);
            return c;
        }
        if t < l.crash {
            // it goes head over heels and does not know where
            c.slide = if slipped { 0.0 } else { levelled(out) } + tumble(q, t);
            c.dip = 0.0;
            c.ears = 0.5;
            c.flap = 0.9 * dmath::sin(t * 60.0);
            return c;
        }
        let age = t - l.crash;
        let to = 0.75 * dmath::sin(out);
        let up = ss(0.02, 0.24, age);
        // its head first in the ropes; then it shakes it
        c.slide = lerp(if slipped { 0.0 } else { levelled(out) }, 0.0, up)
            + 0.55 * to.signum() * spring((age - 0.10).max(0.0), 6.0, 5.0) * up;
        c.ears = lerp(0.05, 0.5, ss(0.0, 0.5, age)) + 0.5 * spring(age, 5.0, 6.0);
        c.flap = 0.8 * spring(age, 7.0, 5.0);
        if l.post {
            // horns in a post: a ruler on the edge of a table
            c.twang = 0.55 * dmath::exp(-3.4 * age) * dmath::sin(TAU * 14.0 * age);
        }
        c
    }

    /// How the enemy's ball is drawn in pass `q`, beyond where the fight has it.
    pub(super) fn ball(&self, t: f64, beat: f64, pose: &Pose, q: Option<&Pass>) -> Ball {
        let mut b = Ball::up(pose.foe_z);
        let Some(q) = q.filter(|q| q.off.is_none_or(|o| t < o)) else {
            return b;
        };
        let Some(l) = q.lock.filter(|l| t >= l.t) else {
            let Some(m) = beats(q, beat) else { return b };
            // the puff in its face: up it jumps
            let a = (t - m.hit) / 0.20;
            if (0.0..1.0).contains(&a) {
                b.lift = b.lift.max(0.34 * 4.0 * a * (1.0 - a));
                b.near = 0.6;
                let long = 0.09 * dmath::sin(a * PI);
                b = b.squash(1.0 - long, 1.0 + long);
            }
            // two scrapes backward
            let d = q.lock.map_or_else(|| dirv(pose.foe_th), |l| way(&l, 0.0));
            for s in m.scrapes {
                let a = (t - s) / (0.30 * beat);
                if (0.0..1.0).contains(&a) {
                    let by = if a < 0.35 {
                        ss(0.0, 0.35, a)
                    } else {
                        1.0 - ss(0.35, 1.0, a)
                    };
                    b.shift = [b.shift[0] - d[0] * 0.24 * by, b.shift[1] - d[1] * 0.24 * by];
                    b = b.squash(1.0 + 0.07 * by, 1.0 - 0.07 * by);
                }
            }
            return b;
        };
        if t < l.go {
            // low, and back: the spring is wound
            let by = ss(l.t, lerp(l.t, l.go, 0.55), t);
            let d = way(&l, 0.0);
            b.shift = [-d[0] * 0.20 * by, -d[1] * 0.20 * by];
            return b.squash(1.0 + 0.13 * by, 1.0 - 0.13 * by);
        }
        if t < l.cloth {
            let u = run_u(q, t);
            let d = way(&l, 0.0);
            let left = (1.0 - u * 5.0).max(0.0);
            b.shift = [-d[0] * 0.20 * left, -d[1] * 0.20 * left];
            let h = dmath::sin(hops(u) * PI).abs();
            b.lift = b.lift.max(0.27 * h);
            let long = lerp(-0.07, 0.08, h);
            return b.squash(1.0 - long, 1.0 + long);
        }
        if t < l.yank && l.how == 0 {
            let u = (t - l.cloth) / (l.yank - l.cloth);
            if q.style() == super::cape::Style::Hammock {
                b.lift = b.lift.max(0.45 * ss(0.1, 1.0, u));
            }
            let k = 0.08 * dmath::sin(u * PI * 3.0);
            return b.squash(1.0 + k, 1.0 - k);
        }
        if t < l.crash && l.how == 1 {
            // nothing in its way: on and on
            let h = dmath::sin((hops(1.0) + on(&l, t)) * PI).abs();
            b.lift = b.lift.max(0.27 * h);
            return b.squash(1.0 - lerp(-0.07, 0.08, h), 1.0 + lerp(-0.07, 0.08, h));
        }
        if t < l.crash {
            b.turn = tumble(q, t);
            return b;
        }
        // into the ropes, as deep as they give
        let age = t - l.crash;
        if age < 0.7 {
            let out = [l.e[0] - l.a[0], l.e[1] - l.a[1]];
            let n = dmath::hypot(out[0], out[1]).max(1e-6);
            let by = if l.post { 0.16 } else { 0.40 } * give(age);
            b.shift = [out[0] / n * by, out[1] / n * by];
            let k = 0.17 * spring(age, 4.5, 8.0);
            // (flat against them: thin along its way)
            let across = (out[0] * RIGHT[0] + out[1] * RIGHT[1]).abs() / n;
            b = b.squash(1.0 - k * (2.0 * across - 1.0), 1.0 + k * (2.0 * across - 1.0));
        }
        b
    }
}

/// How many hops more it makes on its way past somebody who is out of reach.
fn on(l: &super::ole::Lock, t: f64) -> f64 {
    2.0 * ((t - l.cloth) / (l.crash - l.cloth).max(1e-6)).clamp(0.0, 1.0)
}

/// How far the ropes are pushed out `age` seconds after the crash: 1 at once, back through 0 and a little beyond.
pub(super) fn give(age: f64) -> f64 {
    if age < 0.0 {
        0.0
    } else {
        dmath::exp(-age / 0.16) * dmath::cos(TAU * 2.6 * age)
    }
}

/// How far a thrown enemy has turned over at `t`: right round once on its way, a quarter of it at the start.
fn tumble(q: &Pass, t: f64) -> f64 {
    let Some(l) = q.lock.filter(|l| l.how == 0) else {
        return 0.0;
    };
    let u = ((t - l.yank) / (l.crash - l.yank).max(1e-6)).clamp(0.0, 1.0);
    let right = (l.e[0] - l.a[0]) * RIGHT[0] + (l.e[1] - l.a[1]) * RIGHT[1];
    let turns = if q.style() == super::cape::Style::Hammock {
        2.0
    } else {
        1.0
    };
    (if right >= 0.0 { 1.0 } else { -1.0 }) * TAU * turns * u
}

/// An ear flicks now and then: 0 most of the time.
fn flick(t: f64) -> f64 {
    let n = (t / 0.9).floor();
    let u = t / 0.9 - n;
    if rnd(41, n as u64) > 0.55 && u < 0.2 {
        dmath::sin(u / 0.2 * TAU)
    } else {
        0.0
    }
}

// ------------------------------------------------------------------ what flies about it

/// A small cloud with ink round it, `r` pixels.
pub(super) fn cloud(arr: &mut Img<f32>, c: P2, r: f64, seed: u64, col: [V3; 2]) {
    if r < 0.8 {
        return;
    }
    let mut p = Patch::new(c, r * 1.7 + 1.0, r * 1.5 + 1.0);
    let at = |i: u64| {
        let a = (i as f64 + 0.6 * rnd(seed, i)) * TAU / 4.0;
        (c.0 + 0.62 * r * dmath::cos(a), c.1 + 0.42 * r * dmath::sin(a))
    };
    for i in 0..4 {
        let k = r * (0.62 + 0.22 * rnd(seed, 9 + i));
        p.oval(at(i), k, k, col[0]);
    }
    p.oval_on((c.0 + 0.5 * r, c.1 + 0.62 * r), r * 1.1, r * 0.55, col[1]);
    p.oval_on((c.0 - 0.3 * r, c.1 - 0.1 * r), r * 0.8, r * 0.62, col[0]);
    p.inked(arr, None, 1.0);
}

pub(super) const DUST: [V3; 2] = [[236.0, 226.0, 208.0], [188.0, 170.0, 158.0]];
pub(super) const STEAM: [V3; 2] = [[252.0, 252.0, 255.0], [204.0, 206.0, 230.0]];

/// A puff that swells, drifts and shrinks to nothing: how big at `a` (0 to 1 of its life).
fn swell(a: f64) -> f64 {
    if a <= 0.0 || a >= 1.0 {
        0.0
    } else {
        ss(0.0, 0.22, a) * (1.0 - ss(0.45, 1.0, a))
    }
}

impl Temper {
    /// The raspberry: from his bell to its face, and what is left of it there.
    pub(super) fn raspberry(&self, s: &Scene<'_>, q: &Pass, arr: &mut Img<f32>) {
        let Some(b) = beats(q, s.beat) else { return };
        if q.off.is_some_and(|o| s.t >= o) {
            return;
        }
        let col = [PINK[2], PINK[1]];
        let (from, to) = (s.me_px(), s.foe_px());
        let from = (from.0, from.1 - 0.7 * s.ball_r(s.me));
        let u = (s.t - b.blow) / (b.hit - b.blow).max(1e-6);
        if (0.0..1.0).contains(&u) {
            // a fat puff and two drops behind it, on a wavy way
            for (i, late) in [0.0, 0.16, 0.30].into_iter().enumerate() {
                let v = u - late;
                if v > 0.0 {
                    let p = lerp_p(from, to, v);
                    let wave = 5.0 * dmath::sin(v * TAU * 1.5);
                    cloud(
                        arr,
                        (p.0, p.1 + wave),
                        [7.5, 4.5, 3.2][i] * ss(0.0, 0.3, v + 0.15),
                        3 + i as u64,
                        col,
                    );
                }
            }
        }
        let age = (s.t - b.hit) / 0.26;
        if (0.0..1.0).contains(&age) {
            let r = s.ball_r(s.foe);
            for i in 0..5 {
                let a = TAU * (f64::from(i) + 0.3) / 5.0;
                let p = polar(to, a, r * lerp(0.35, 1.45, 1.0 - (1.0 - age) * (1.0 - age)));
                cloud(arr, p, 5.5 * (1.0 - age), 11 + i as u64, col);
            }
        }
    }

    /// Dust behind its feet, steam out of both sides of its head.
    pub(super) fn dust(&self, s: &Scene<'_>, q: &Pass, arr: &mut Img<f32>) {
        let t = s.t;
        if q.off.is_some_and(|o| t >= o + 0.3) {
            return;
        }
        let d = q.lock.map_or_else(|| dirv(s.pose.foe_th), |l| way(&l, 0.0));
        let feet = |w: W2, h: f64| px(s.cam(), w, h);
        if let Some(b) = beats(q, s.beat) {
            for (j, at) in b.scrapes.into_iter().enumerate() {
                let was = s.was(1 - s.k, at);
                for i in 0..3u64 {
                    let a = (t - at - 0.03 * i as f64) / 0.36;
                    let go = 0.45 + (0.75 + 0.3 * i as f64) * (1.0 - (1.0 - a.max(0.0)) * (1.0 - a.max(0.0)));
                    let side = (i as f64 - 1.0) * 0.22;
                    let w = [was[0] - d[0] * go - d[1] * side, was[1] - d[1] * go + d[0] * side];
                    cloud(
                        arr,
                        feet(w, 0.08 + 0.30 * a.max(0.0)),
                        5.6 * swell(a),
                        20 + 5 * j as u64 + i,
                        DUST,
                    );
                }
            }
            self.steam(s, b.scrapes[0] + 0.02, arr);
        }
        if let Some(l) = q.lock {
            if l.how != 1 || t < l.cloth {
                self.steam(s, l.t + 0.01, arr);
            }
            // a tuft at every landing of the gallop, where it was
            for i in 0..4u64 {
                let u = (0..60).map(|k| f64::from(k) / 60.0).find(|&u| hops(u) >= i as f64);
                let Some(u) = u else { continue };
                let at = lerp(l.go, l.cloth, u);
                let a = (t - at) / 0.30;
                if (0.0..1.0).contains(&a) {
                    let (w, d) = (s.was(1 - s.k, at), way(&l, u));
                    let w = [w[0] - d[0] * (0.35 + 0.5 * a), w[1] - d[1] * (0.35 + 0.5 * a)];
                    cloud(arr, feet(w, 0.08 + 0.2 * a), 5.0 * swell(a), 40 + i, DUST);
                }
            }
        }
    }

    /// Two jets of steam from its ears, at `at`.
    fn steam(&self, s: &Scene<'_>, at: f64, arr: &mut Img<f32>) {
        let r = s.ball_r(s.foe);
        let c = s.foe_px();
        for i in 0..3u64 {
            let a = (s.t - at - 0.035 * i as f64) / 0.30;
            if !(0.0..1.0).contains(&a) {
                continue;
            }
            for side in [-1.0, 1.0] {
                let far = r + 6.0 + (9.0 + 5.0 * i as f64) * (1.0 - (1.0 - a) * (1.0 - a));
                let p = (c.0 + side * far, c.1 - r * 0.42 - 7.0 * a - 2.0 * i as f64);
                cloud(arr, p, (4.8 - 0.7 * i as f64) * swell(a), 60 + i, STEAM);
            }
        }
    }

    /// The prints of its hooves behind it, and where it scraped.
    pub(super) fn prints(&self, s: &Scene<'_>, passes: &[Pass], arr: &mut Img<f32>) {
        let dark = s.p.dark_floor();
        let mut mark = |x: i64, y: i64, a: f64| {
            if dark > 0.0 {
                put(arr, x, y, BLACK_EDGE, 0.75 * a * dark);
            }
            if dark < 1.0 {
                dim(arr, x, y, 1.0 - 0.42 * a * (1.0 - dark));
            }
        };
        let i = passes.partition_point(|q| q.from() <= s.t);
        for q in &passes[i.saturating_sub(2)..i] {
            let d = q.lock.map_or([1.0, 0.0], |l| way(&l, 0.0));
            let gone = |at: f64| 1.0 - ss(1.0, 1.7, s.t - at);
            if let Some(b) = beats(q, s.beat).filter(|_| q.lock.is_some()) {
                for at in b.scrapes.into_iter().filter(|&at| s.t > at + 0.04) {
                    let was = s.was(1 - s.k, at);
                    let long = ss(0.0, 0.12, s.t - at);
                    for side in [-0.18, 0.18] {
                        let w = |go: f64| {
                            let q = [was[0] - d[0] * go - d[1] * side, was[1] - d[1] * go + d[0] * side];
                            px(s.cam(), q, 0.0)
                        };
                        along(w(0.30), w(0.30 + 0.32 * long), 2.2, |x, y, _, _| mark(x, y, gone(at)));
                    }
                }
            }
            let Some(l) = q.lock else { continue };
            let n = 7;
            for i in 0..n {
                let u = f64::from(i) / f64::from(n);
                let at = lerp(l.go, l.cloth, 0.30 * u + 0.70 * u.sqrt());
                if s.t < at + 0.03 || s.t > at + 1.7 {
                    continue;
                }
                let (was, d) = (s.was(1 - s.k, at), way(&l, run_u(q, at)));
                let side = if i % 2 == 0 { 0.16 } else { -0.16 };
                let w = [was[0] - d[1] * side, was[1] + d[0] * side];
                // two toes, side by side across the way
                let c = px(s.cam(), w, 0.0);
                let f = px(s.cam(), [w[0] + d[0] * 0.1, w[1] + d[1] * 0.1], 0.0);
                let l = super::draw::dist(c, f).max(1e-6);
                let g = ((f.0 - c.0) / l, (f.1 - c.1) / l);
                for toe in [-1.0, 1.0] {
                    let p = (c.0 - g.1 * 2.0 * toe, c.1 + g.0 * 1.6 * toe);
                    round(p, 1.5 + 0.9 * g.0.abs(), 1.4 + 0.7 * g.1.abs(), |x, y, _| {
                        mark(x, y, gone(at))
                    });
                }
            }
        }
    }
}

/// A four-pointed star of `r` pixels with ink round it.
pub(super) fn star(arr: &mut Img<f32>, c: P2, r: f64, th: f64, col: V3) {
    if r < 1.0 {
        return;
    }
    let mut p = Patch::new(c, r + 1.0, r + 1.0);
    let pts: Vec<P2> = (0..8)
        .map(|i| polar(c, th + f64::from(i) * PI / 4.0, if i % 2 == 0 { r } else { r * 0.36 }))
        .collect();
    p.fill(&pts, col);
    p.oval(c, r * 0.3, r * 0.3, WHITE);
    p.inked(arr, None, 1.0);
}

/// The feet of the enemy when the ink of a mark round it is wanted: a short stroke from `p` along `th`.
pub(super) fn stroke(arr: &mut Img<f32>, p: P2, th: f64, l: f64, col: V3) {
    let q = polar(p, th, l);
    along(p, q, 4.0, |x, y, _, _| put(arr, x, y, INK, 1.0));
    along(p, q, 2.0, |x, y, _, _| put(arr, x, y, col, 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fighters::baritone_horn::look::form2::ole::{Call, Lock};

    fn pass(rung: i64, t: f64) -> Pass {
        Pass {
            rung,
            call: Some(Call {
                t,
                lock: t + 1.0,
                beats: 2,
                at: [0.0; 2],
            }),
            lock: Some(Lock {
                t: t + 1.0,
                kind: 0,
                from: [-1.0, 0.0],
                b: [0.0, 0.0],
                c: [1.0, 0.0],
                me: [1.0, -1.45],
                a: [1.0, 0.0],
                e: [2.4, 0.0],
                post: false,
                turn: 0.0,
                go: t + 1.125,
                cloth: t + 1.5,
                yank: t + 1.75,
                crash: t + 2.0,
                how: 0,
            }),
            off: None,
            crash: Some(t + 2.0),
        }
    }

    fn after(rungs: &[i64]) -> Temper {
        let mut m = Temper::default();
        let passes: Vec<Pass> = rungs
            .iter()
            .enumerate()
            .map(|(i, &r)| pass(r, 5.0 * i as f64))
            .collect();
        m.dress(&passes);
        m
    }

    #[test]
    fn the_ladder_dresses_it() {
        let m = after(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        let at = |i: usize, dt: f64| m.base(5.0 * i as f64 + dt);
        assert_eq!(at(0, 4.0).horns, 18.0);
        assert_eq!(at(3, 4.0).horns, 26.0);
        // bent for the run of rung 6, straight after its crash; upside down for rung 7, straight after rung 8
        assert!(at(5, 1.5).bent > 0.9 && at(5, 4.5).bent < 0.1);
        assert!((at(6, 3.5).slip - PI).abs() < 0.05 && at(7, 4.5).slip.abs() < 0.05);
        assert!(at(9, 1.9).lick && at(9, 1.9).daisy && !at(9, 4.0).lick && at(9, 4.0).daisy);
        assert!((at(9, 4.0).horns - 32.0).abs() < 1e-9);
    }

    #[test]
    fn it_scrapes_backward_crouches_and_hops() {
        let m = after(&[1]);
        let q = pass(1, 0.0);
        let at = |t: f64| m.ball(t, 0.5, &Pose::default(), Some(&q));
        let back = (0..100)
            .map(|i| at(0.6 + f64::from(i) * 0.004).shift[0])
            .fold(0.0, f64::min);
        assert!(back < -0.2, "{back}");
        assert!(at(1.12).sy < 0.9 && at(1.12).lift == 0.0);
        let top = (0..100)
            .map(|i| at(1.13 + f64::from(i) * 0.0037).lift)
            .fold(0.0, f64::max);
        assert!(top > 0.2, "{top}");
        // thrown, it is the right way up again when it hits the ropes
        assert!(at(1.76).turn > 0.0 && (at(1.9999).turn - TAU).abs() < 0.02);
    }
}
