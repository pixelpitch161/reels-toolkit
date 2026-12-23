//! The enemy's age. It is as old as what it has lost of its hundred, and it shows: a beard that grows from the first
//! stubble to the floor (`beard.rs`), glass that yellows, greys at the rim and cracks like old china, the years lying on
//! the canvas as sand (`dust.rs`). Every twenty years its age is called out. At a hundred it falls to ash (`ash.rs`).
//!
//! All of it is worked out once a fight, after the other parts have read theirs ([`Age::follow`]): the beard hangs from
//! the enemy as the recording has it and goes along with whatever the parts do to it ([`super::part::Tug`]).

use std::sync::Arc;

use bf_core::dmath;
use bf_picture::camera::V3;
use bf_picture::config::{W, ease};
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{R_BALL, to_world};

use super::ash::{Ash, Before};
use super::beard::{Chain, Drawn, Pull, Shape, grown};
use super::cel::{lamp, paint, word};
use super::dust::{Dust, Knock};
use super::kit::{Specials, mix, px, ring, ss, xz};
use super::part::{Mound, Part, Pose, Tug};
use super::vfx::rnd;

/// Seconds in which the beard comes near its new length.
const GROWS: f64 = 0.06;
/// After the bell the beard comes to rest: the air drags at it this much more.
const CALM: f64 = 5.0;
/// A new score of years: it shoots out this much too far, in and out in these times (seconds).
const SHOOTS: f64 = 0.45;
const SHOT: [f64; 2] = [0.10, 0.14];
/// The ball ducks under it, and how fast that dies.
const DUCK: f64 = 0.13;
const DUCKED: f64 = 0.125;
/// The word for it: when after the hit, how long.
const WORD: [f64; 2] = [0.40, 1.0];
const BESIDE: f64 = 68.0;
const CALLED: [V3; 2] = [[255.0, 248.0, 222.0], [222.0, 196.0, 140.0]];
/// Glass and rim of the very old, and the age from which they turn.
const YELLOW: V3 = [214.0, 190.0, 132.0];
const DULL: V3 = [150.0, 148.0, 152.0];
const TURNS: f64 = 20.0;
/// Two nets of cracks and the middle, each from an age on.
const CRACKS: [f64; 3] = [55.0, 75.0, 85.0];
const CRACK: [V3; 2] = [[112.0, 92.0, 78.0], [255.0, 250.0, 232.0]];
/// The part of the last bar before the video goes home in which the ash is a ball again.
const RISES: f64 = 0.5;

/// What the painter pass draws of it.
const BEHIND: u32 = 0;
const KEEP: u32 = 1;
const END: u32 = 2;
const FALLS: u32 = 3;

/// The enemy's age, read off the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Age {
    k: usize,
    t_fight: f64,
    /// When the video starts to go home, and when the balls are on their way.
    home: [f64; 2],
    fps: f64,
    /// Its age and its beard, frame by frame of the recording and on through the tail.
    ages: Vec<f64>,
    beard: Arc<Vec<Shape>>,
    dust: Arc<Dust>,
    /// The scores of years: when, how many. While a cake says its age (from the first time to the second) none is
    /// called out.
    scores: Vec<(f64, i64)>,
    cakes: Vec<[f64; 2]>,
    /// ... and one that stands there makes room for these.
    specials: Specials,
    ash: Option<Ash>,
}

/// What `parts` do to a ball together at `t`: `own` ours, else the enemy's.
fn pose(parts: &[&dyn Part], t: f64, own: bool) -> Pose {
    let all = parts.iter().filter_map(|q| if own { q.own(t) } else { q.foe(t) });
    all.fold(Pose::default(), |a, b| Pose {
        lift: a.lift.max(b.lift),
        sx: if b.sx != 1.0 { b.sx } else { a.sx },
        sy: if b.sy != 1.0 { b.sy } else { a.sy },
        bias: a.bias.max(b.bias),
        hidden: a.hidden || b.hidden,
    })
}

/// A pull told on the ring's own axes, on the screen's.
fn turned(tug: Tug) -> Tug {
    let on = |v: V3| {
        let q = xz([v[0], v[1]]);
        [q[0], q[1], v[2]]
    };
    Tug {
        pin: tug.pin.map(on),
        wind: on(tug.wind),
        mound: tug.mound.map(|m| Mound { at: xz(m.at), ..m }),
        ..tug
    }
}

impl Age {
    /// The recording's frame at `t`, held at both ends.
    fn frame(&self, t: f64) -> usize {
        let i = ((t - self.t_fight) * self.fps).round().max(0.0) as usize;
        i.min(self.beard.len().saturating_sub(1))
    }

    /// How much of its age it still has while the video goes home: it grows young again.
    fn young(&self, t: f64) -> f64 {
        let half = self.home[0] + RISES * (self.home[1] - self.home[0]);
        1.0 - ss(half, self.home[1], t)
    }

    /// How old it looks at `t`.
    fn age(&self, t: f64) -> f64 {
        if t < self.t_fight {
            return 0.0;
        }
        self.ages.get(self.frame(t)).copied().unwrap_or(0.0) * self.young(t)
    }

    /// The time whose dust lies on the canvas at `t`: at the end the fight's sand runs back.
    fn sands(&self, t: f64) -> f64 {
        if t < self.home[0] {
            return t;
        }
        let u = (t - self.home[0]) / (self.home[1] - self.home[0]);
        self.home[0] + (self.t_fight - self.home[0]) * u.clamp(0.0, 1.0)
    }

    /// Works it out from what the other `parts` do to the enemy.
    pub fn follow(&mut self, p: &PictureCtx, parts: &[&dyn Part]) {
        let foe = 1 - self.k;
        let (fps, t_ko) = (self.fps, p.t_ko);
        let last = p.sim_i(t_ko);
        let n = ((self.home[0] - self.t_fight) * fps).ceil().max(1.0) as usize;
        let place = |i: usize, k: usize| {
            let t = self.t_fight + i as f64 / fps;
            let q = xz(p.run.p(i.min(last), k));
            // after the bell the winner goes where it stands in the end
            let (to, u) = match self.ash {
                _ if k != p.win || t < p.t_hs => (q, 0.0),
                Some(a) => (a.leaves(xz(p.p_ko[k])), ease((t - p.t_hs) / 1.8)),
                None => ([0.0; 2], ease((t - p.t_hs) / 1.8)),
            };
            [0, 1].map(|i| q[i] + (to[i] - q[i]) * u)
        };
        let (mut ages, mut shapes, mut balls) = (Vec::new(), Vec::new(), Vec::new());
        let mut chain: Option<Chain> = None;
        let mut long = 0.0;
        for i in 0..n {
            let t = self.t_fight + i as f64 / fps;
            let hp = if t >= t_ko && foe == p.lose {
                0.0
            } else {
                p.run.f("HP", i.min(last), foe).unwrap_or(100.0)
            };
            let age = (100.0 - hp).clamp(0.0, 100.0);
            let [hers, ours] = [false, true].map(|own| if t < t_ko { pose(parts, t, own) } else { Pose::default() });
            let mut tug = parts.iter().filter_map(|q| q.beard(t)).fold(Tug::default(), Tug::and);
            if t >= t_ko {
                tug = self.ash.map_or(Tug::default(), |a| a.tug(t));
            }
            let kick = self.scores.iter().rev().find(|s| s.0 <= t).map_or(0.0, |s| {
                SHOOTS * ss(0.0, SHOT[0], t - s.0) * dmath::exp(-(t - s.0) / SHOT[1])
            });
            long += (grown(age) - long) * (1.0 - dmath::exp(-1.0 / (fps * GROWS)));
            let q = place(i, foe);
            let chin = self.ash.map_or([0.0; 2], |a| a.chin(t));
            let pull = Pull {
                at: [q[0], q[1] + chin[0], R_BALL + hers.lift + chin[1]],
                squash: [hers.sx, hers.sy],
                length: long * (1.0 + kick) * tug.length,
                calm: if t < t_ko { 0.0 } else { CALM },
                tug: turned(tug),
            };
            shapes.push(chain.get_or_insert_with(|| Chain::new(&pull)).run(&pull, 1.0 / fps));
            ages.push(age);
            let o = place(i, self.k);
            balls.push(if foe == 1 {
                [[o[0], o[1], ours.lift], [q[0], q[1], hers.lift]]
            } else {
                [[q[0], q[1], hers.lift], [o[0], o[1], ours.lift]]
            });
        }
        let knocks: Vec<Knock> = p
            .rec
            .events
            .iter()
            .filter(|e| e.kind == "hit" && e.i(3) == foe as i64 && e.f(4) > 0.0 && e.t <= t_ko + 1e-6)
            .map(|e| Knock {
                t: e.t,
                at: place(p.sim_i(e.t), foe),
                dmg: e.f(4),
            })
            .collect();
        let taken: Vec<f64> = parts.iter().flat_map(|q| q.takes_dust()).collect();
        let dust = Dust::laid(&knocks, &taken, &balls, (self.t_fight, fps), p.col[foe]);
        self.dust = Arc::new(dust);
        self.beard = Arc::new(shapes);
        self.ages = ages;
    }

    /// The fight's sand.
    pub fn dust(&self) -> &Arc<Dust> {
        &self.dust
    }

    /// The beard and how it is drawn at `t` with the enemy's ball as `st` has it.
    fn beard(&self, f: &FrameCtx<'_>, st: &BallState) -> Option<(&Shape, Drawn)> {
        let shape = self.beard.get(self.frame(f.t))?;
        let c = xz(st.p);
        let chin = self.ash.map_or([0.0; 2], |a| a.chin(f.t));
        let d = Drawn {
            age: self.age(f.t),
            light: lamp(f, [c[0], c[1] + 0.7, 0.2]),
            at: [c[0], c[1] + chin[0], R_BALL + st.lift + chin[1]],
            left: self.young(f.t),
            t: f.t,
        };
        Some((shape, d))
    }

    /// The enemy's ball on the screen: its middle, its radius, how deep it is sorted.
    pub fn ball(f: &FrameCtx<'_>, st: &BallState) -> ((f64, f64), f64, f64) {
        let w = to_world(st.p[0], st.p[1], R_BALL + st.lift);
        let pc = f.cam.to_cam(&[w])[0];
        let r = R_BALL * f.cam.f / pc[2] * st.scale;
        (f.cam.proj(&[pc])[0], r, pc[2] - st.air_bias)
    }
}

/// How far a point is from the seam between the two shards nearest to it, on a plane broken into one shard a unit.
fn seam(x: f64, y: f64) -> f64 {
    let (cx, cy) = (x.floor(), y.floor());
    let mut near = [f64::INFINITY; 2];
    for (i, j) in (-1..=1).flat_map(|j| (-1..=1).map(move |i| (f64::from(i), f64::from(j)))) {
        let cell = ((cx + i) as i64 as u64).wrapping_mul(7919) ^ (cy + j) as i64 as u64;
        let d = [cx + i + rnd(85, cell) - x, cy + j + rnd(86, cell) - y];
        let far = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if far < near[0] {
            near = [far, near[0]];
        } else if far < near[1] {
            near[1] = far;
        }
    }
    near[1] - near[0]
}

impl Part for Age {
    fn read(&mut self, p: &PictureCtx, k: usize) {
        let g = &p.show.grid;
        self.k = k;
        self.t_fight = g.t_fight;
        self.home = [g.t_reassemble, g.t_glide];
        self.fps = p.rec_fps();
        self.specials = Specials::read(p, k);
        let ours = |e: &&bf_core::event::Event| e.kind == "bo_age" && e.who() == Some(k) && e.t < p.t_ko;
        self.scores = p.rec.events.iter().filter(ours).map(|e| (e.t, e.i(3))).collect();
        let told = p
            .rec
            .events
            .iter()
            .filter(|e| e.kind == "bor_start" && e.who() == Some(k));
        self.cakes = told.map(|e| [e.t - 1.0, e.t + 3.0 * g.beat]).collect();
        self.ash = (p.win == k).then(|| {
            let up = g.t_reassemble + RISES * (g.t_glide - g.t_reassemble);
            Ash::new(p.t_ko, g.beat, xz(p.p_ko[1 - k]), p.col[1 - k], [g.t_reassemble, up])
        });
    }

    fn foe(&self, t: f64) -> Option<Pose> {
        // (a special squashes it as it needs to)
        let s = self.scores.iter().rev().find(|s| s.0 <= t && t - s.0 < 5.0 * DUCKED)?;
        let sy = 1.0 - DUCK * ss(0.0, 0.04, t - s.0) * dmath::exp(-(t - s.0) / DUCKED);
        Some(Pose {
            sx: 2.0 - sy,
            sy,
            ..Pose::default()
        })
    }

    fn takes_ko(&self) -> bool {
        self.ash.is_some()
    }

    fn foe_end(&self, _p: &PictureCtx, st: &mut BallState, t: f64) {
        if self.ash.is_none() {
            return;
        }
        if t < self.home[1] {
            st.shattered = false;
            st.vis = true;
            st.scale = 1.0;
            st.glow = 0.0;
        } else {
            st.scale = 1.0;
            st.glow = st.glow.min(0.3);
        }
    }

    /// The ring sends the winner to its middle: beside the ash if that lies there.
    fn own_end(&self, p: &PictureCtx, st: &mut BallState, t: f64) {
        if let Some(a) = &self.ash {
            let to = a.leaves(xz(p.p_ko[self.k]));
            let to = ring(to[0], to[1]);
            let u = ease((t - p.t_hs) / 1.8) * (1.0 - ease((t - self.home[1]) / (p.show.grid.t_rev - self.home[1])));
            for (v, to) in st.p.iter_mut().zip(to) {
                *v += to * u;
            }
        }
    }

    fn hides_foe_hp(&self, t: f64) -> bool {
        self.ash.is_some_and(|a| t >= a.t0 && t < self.home[1])
    }

    fn lasts(&self, t: f64) -> bool {
        t < self.home[1]
    }

    fn glass(&self, t: f64, glass: V3, rim: V3) -> (V3, V3) {
        let k = ((self.age(t) - TURNS) / (100.0 - TURNS)).clamp(0.0, 1.0);
        (mix(glass, YELLOW, 0.75 * k), mix(rim, DULL, 0.55 * k))
    }

    /// Its glass is old china: a net of hairlines, each dark with its light edge.
    fn on_glass(&self, t: f64, arr: &mut Img<f32>, s: (f64, f64), r: f64) {
        let age = self.age(t);
        if age < CRACKS[0] {
            return;
        }
        let line = |x: f64, y: f64| {
            let (dx, dy) = ((x + 0.5 - s.0) / r, (y + 0.5 - s.1) / r);
            let far = dx * dx + dy * dy;
            if far > 0.90 || (far < 0.22 && age < CRACKS[2]) {
                return false;
            }
            seam(dx * 1.9 + 7.0, dy * 1.9 + 3.0) < 0.055
                || (age >= CRACKS[1] && seam(dx * 3.3 + 21.0, dy * 3.3 + 9.0) < 0.07)
        };
        let (x0, y0) = ((s.0 - r).floor().max(0.0), (s.1 - r).floor().max(0.0));
        let n = (2.0 * r).ceil() as usize + 1;
        for (y, x) in (0..n).flat_map(|y| (0..n).map(move |x| (y0 + y as f64, x0 + x as f64))) {
            if x as usize >= arr.w || y as usize >= arr.h {
                continue;
            }
            let c = if line(x, y) {
                CRACK[0]
            } else if line(x - 1.0, y - 1.0) {
                CRACK[1]
            } else {
                continue;
            };
            for (v, c) in arr.px_mut(x as usize, y as usize).iter_mut().zip(c) {
                *v = (0.45 * f64::from(*v) + 0.55 * c) as f32;
            }
        }
    }

    fn floor(&self, _p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
        self.dust.draw(f, self.sands(f.t), arr);
        let st = &f.fs[1 - self.k];
        if st.vis
            && let Some((shape, d)) = self.beard(f, st)
        {
            shape.shade(f.cam, &d, arr);
        }
    }

    fn items(&self, _p: &PictureCtx, f: &FrameCtx<'_>) -> Vec<(f64, u32)> {
        let st = &f.fs[1 - self.k];
        let (_, _, z) = Self::ball(f, st);
        let mut out = Vec::new();
        if self.dust.falls(f.t) {
            out.push((z - 0.3, FALLS));
        }
        if !st.vis {
            return out;
        }
        let ends = self.ash.is_some_and(|a| f.t >= a.t0);
        let front = !ends && self.beard(f, st).is_some_and(|(shape, d)| shape.slaps(&d));
        if ends {
            out.push((z + 2e-3, KEEP));
            out.push((z - 1e-3, END));
        }
        let over = ends && self.ash.is_some_and(|a| a.fallen(f.t) > 0.5);
        out.push((if over || front { z - 2e-3 } else { z + 3e-3 }, BEHIND));
        out
    }

    fn draw(&self, _p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, which: u32) {
        let st = &f.fs[1 - self.k];
        let (s, r, z) = Self::ball(f, st);
        let c = xz(st.p);
        match which {
            FALLS => self.dust.fall(f.cam, lamp(f, [c[0], c[1], 0.6]), f.t, fr, z - 0.3),
            BEHIND => {
                if let Some((shape, d)) = self.beard(f, st) {
                    shape.draw(f.cam, &d, (s, r), fr, z);
                }
            }
            KEEP => {
                if let Some(a) = &self.ash {
                    let _ = f.memo[self.k].set(Box::new(a.before(fr, s, r)));
                }
            }
            _ => {
                if let Some(a) = &self.ash
                    && let Some(before) = f.memo[self.k].get().and_then(|m| m.downcast_ref::<Before>())
                {
                    a.draw(f.cam, f.t, lamp(f, [c[0], c[1], 0.2]), before, fr, z);
                }
            }
        }
    }

    /// A new score of years is called out beside the enemy, on the side away from us, under the numbers; so are its
    /// last years.
    fn over(&self, p: &PictureCtx, f: &FrameCtx<'_>, _fr: &mut Frame, arr: &mut Img<f32>, _depth: &mut Img<f32>) {
        let foe = 1 - self.k;
        let on = |q: [f64; 2]| px(f.cam, q[0], q[1], 0.6).0;
        // where there is no room as it comes up, under it (a little away from us, whose own word may stand there), and
        // there it stays
        let beside = |t: f64, s: &str, sc: i64| {
            let [c, o] = [foe, self.k].map(|k| on(xz(p.fighter(k, t).p)));
            let left = if c.0 < o.0 { -1.0 } else { 1.0 };
            let at = on(xz(f.fs[foe].p));
            if (76.0..W as f64 - 76.0).contains(&(c.0 + left * BESIDE)) {
                // (a long word is further out, so that it stays clear of the ball)
                let out = BESIDE.max(3.0 * (sc * s.len() as i64) as f64 + 28.0);
                (at.0 + left * out, at.1 + 10.0)
            } else {
                (at.0 + 0.4 * left * BESIDE, at.1 + BESIDE)
            }
        };
        if let Some((year, sc, gone)) = self.ash.and_then(|a| a.year(f.t)) {
            let mut put = |x: i64, y: i64, c: V3| {
                if rnd(87, (y * 640 + x) as u64) >= 1.3 * gone {
                    paint(arr, x, y, c);
                }
            };
            word(&mut put, year, beside(p.t_ko, year, sc), sc, CALLED);
            return;
        }
        let Some(&(t0, score)) = self.scores.iter().rev().find(|s| s.0 + WORD[0] <= f.t) else {
            return;
        };
        let u = f.t - t0 - WORD[0];
        let told = self
            .cakes
            .iter()
            .any(|c| (c[0]..c[1]).contains(&t0) && f.t >= c[0] + 1.0);
        if u > WORD[1] || f.t >= p.t_ko || told || self.specials.leave(t0, f.t) < 0.5 {
            return;
        }
        let sc = if u < 4.0 / 30.0 { 3 } else { 2 };
        let mut put = |x: i64, y: i64, c: V3| paint(arr, x, y, c);
        // (a score that fell in a special is called after it, when the enemy is older than that)
        let age = format!("AGE {}", score.max(self.age(t0 + WORD[0]).round().min(99.0) as i64));
        word(&mut put, &age, beside(f.t - u, &age, sc), sc, CALLED);
    }
}
