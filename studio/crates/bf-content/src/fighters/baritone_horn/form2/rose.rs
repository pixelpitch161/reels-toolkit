//! THE ROSE (`bf_sim::brain::baritone::rose`) in the picture: the ring's own canvas pulled off its boards ([`super::canvas`]), a
//! lump with horns, a bud, and the bloom ([`super::bloom`]).
//!
//! From the yank on this has the floor to the end of the video: bare boards, or the canvas lying on its wrong side, wine with a
//! gold border. When the fight breaks it off, or ends in the middle of it, the canvas still comes down.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_world};

use super::act::{Act, Ball, Pose, Scene};
use super::bits::{Round, dust, hump, petal, rope_bump, rounds, shots, slot, slots, strokes};
use super::bloom::Flower;
use super::canvas::{Glow, HALF, Lump, Relief, Seen, Sheet, Top, Way, bare, boards, creases, lit, out, spun};
use super::cloth::glove;
use super::draw::{P2, W2, WHITE, WINE, along, lerp, lerp2, polar, pop, put, px, spring, ss};
use super::wear::{Costume, horn};

/// One of them: its places, and when what happened (nothing yet: `f64::MAX`).
#[derive(Clone, Debug)]
struct Run {
    t0: f64,
    beat: f64,
    corner: W2,
    heart: W2,
    post: W2,
    yank: f64,
    /// When it is in his hands and he throws it, and when it lies.
    toss: f64,
    down: f64,
    ram: f64,
    rammed: W2,
    spin: f64,
    bud: f64,
    bloom: f64,
    shut: f64,
    spit: f64,
    hit: f64,
    end: f64,
    /// When the canvas opens again and falls.
    drop: f64,
}

/// What the canvas is just now.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Now {
    /// As it always is.
    Whole,
    /// Pulled off, so far; thrown, so far.
    Pulled(f64),
    Thrown(f64),
    /// It lies.
    Lies,
    /// Spun up, so far; a bud; open; shutting, so far.
    Spins(f64),
    Bud,
    Open,
    Shuts(f64),
    /// It opens and falls, so far.
    Drops(f64),
}

/// The canvas of a frame: as the camera sees it, and what it makes of the floor.
pub(super) struct Cloth {
    seen: Seen,
    relief: Option<Relief>,
}

/// What the picture keeps of it.
#[derive(Default)]
pub(super) struct Rose {
    runs: Vec<Run>,
    top: Top,
    /// The canvas's creases while something runs under it, and as it lies after.
    first: Vec<f32>,
    last: Vec<f32>,
    still: Option<Relief>,
    /// Where the enemy goes while it is under it.
    ways: Ways,
}

/// Where somebody is at each thirtieth of a second.
#[derive(Default)]
struct Ways {
    t0: f64,
    at: Vec<W2>,
}

impl Ways {
    const FPS: f64 = 30.0;

    fn at(&self, t: f64) -> Option<W2> {
        let u = ((t - self.t0) * Self::FPS).max(0.0);
        let i = u as usize;
        let (a, b) = (self.at.get(i)?, self.at.get(i + 1).or(self.at.last())?);
        Some(lerp2(*a, *b, u - i as f64))
    }
}

// The layers: the canvas's own first (one more than there are balls).
const HORNS: u32 = 10;
const BACK: u32 = 11;
const FRONT: u32 = 12;
const AIR: u32 = 13;

/// How long it takes to fall open, in beats.
const DROP: f64 = 0.95;

impl Run {
    fn new(e: &Event) -> Run {
        let two = |i: usize| -> W2 { [e.f(i), e.f(i + 1)] };
        const NO: f64 = f64::MAX;
        Run {
            t0: e.f(3).min(e.t),
            beat: 0.5,
            corner: two(4),
            heart: two(10),
            post: two(14),
            yank: NO,
            toss: NO,
            down: NO,
            ram: NO,
            rammed: two(8),
            spin: NO,
            bud: NO,
            bloom: NO,
            shut: NO,
            spit: NO,
            hit: NO,
            end: NO,
            drop: NO,
        }
    }

    /// After its last event: what did not happen any more.
    fn finish(&mut self, p: &PictureCtx) {
        self.beat = p.show.grid.beat;
        self.end = self.end.min(p.t_ko);
        if self.yank < f64::MAX {
            self.toss = self.yank + 0.62 * self.beat;
            // (the canvas is in the air: it comes down all the same)
            self.down = self.down.min(self.yank + 2.0 * self.beat);
        }
        self.drop = if self.spit < f64::MAX {
            self.spit
        } else if self.spin < f64::MAX {
            self.end
        } else {
            f64::MAX
        };
    }

    fn now(&self, t: f64) -> Now {
        let part = |a: f64, b: f64| ((t - a) / (b - a).max(1e-6)).clamp(0.0, 1.0);
        if t < self.yank {
            Now::Whole
        } else if t < self.toss {
            Now::Pulled(part(self.yank, self.toss))
        } else if t < self.down {
            Now::Thrown(part(self.toss, self.down))
        } else if t < self.spin {
            Now::Lies
        } else if t >= self.drop {
            let u = (t - self.drop) / (DROP * self.beat);
            if u < 1.0 { Now::Drops(u) } else { Now::Lies }
        } else if t < self.bud {
            Now::Spins(part(self.spin, self.spin + self.beat))
        } else if t < self.bloom {
            Now::Bud
        } else if t < self.shut {
            Now::Open
        } else {
            Now::Shuts(part(self.shut, self.shut + 0.16 * self.beat))
        }
    }

    /// Whether the enemy is under the cloth at `t`, and how far the lump has gone down when it no longer is.
    fn under(&self, t: f64) -> f64 {
        if t < self.down {
            return 0.0;
        }
        if t < self.end.min(self.spin) {
            return 1.0;
        }
        if self.spin < f64::MAX {
            0.0
        } else {
            1.0 - ss(0.0, 0.18, t - self.end)
        }
    }

    /// How far the cloth has turned while it is spun up.
    fn turned(&self, t: f64) -> f64 {
        let u = ((t - self.spin) / self.beat).clamp(0.0, 1.0);
        let on = (t - self.spin - self.beat).max(0.0);
        // (as fast as it was, and to a stop)
        let rate = 1.35 * TAU * 2.0 / self.beat;
        1.35 * TAU * u * u + rate * 0.09 * (1.0 - dmath::exp(-on / 0.09))
    }

    /// How far it was spun when it began to fall.
    fn wound(&self) -> f64 {
        ((self.drop - self.spin) / self.beat).clamp(0.0, 1.0)
    }
}

impl Rose {
    fn run(&self, t: f64) -> Option<&Run> {
        self.runs.iter().rev().find(|r| t >= r.t0)
    }

    /// The lump at `t`: where the fight has the enemy, and the way it goes.
    fn lump(&self, r: &Run, t: f64, at: W2, tall: f64) -> Lump {
        let was = |t: f64| self.ways.at(t).unwrap_or(at);
        let (a, b) = (was(t - 0.09), was(t + 0.05));
        let v = to_world(b[0] - a[0], b[1] - a[1], 0.0);
        let l = dmath::hypot(v[0], v[2]);
        let way = if l > 0.02 { (v[0] / l, -v[2] / l) } else { (1.0, 0.0) };
        let c = to_world(at[0], at[1], 0.0);
        // it hops as it runs, and is squeezed when it rams
        let hop = 0.05 * dmath::sin((t - r.down) / r.beat * TAU * 2.0).abs();
        let ram = 0.24 * spring(t - r.ram, 3.2, 6.0);
        Lump {
            c: (c[0], -c[2]),
            way,
            run: ss(0.4, 3.0, l / 0.14),
            tall: (tall * (1.0 + hop - ram)).max(0.0),
            r: 0.70 * (1.0 + 0.5 * ram),
        }
    }

    /// The lying canvas of this moment.
    fn relief(&self, r: &Run, t: f64, foe: W2) -> Relief {
        let u = r.under(t);
        let lump = (u > 0.0).then(|| self.lump(r, t, foe, u));
        let age = t - r.down;
        let c = to_world(foe[0], foe[1], 0.0);
        Relief::new(&self.first, 1.0, lump, (age < 0.5).then_some(((c[0], -c[2]), age)))
    }

    /// The canvas where it is more than a floor.
    fn sheet(&self, s: &Scene<'_>, r: &Run) -> Option<(Sheet, Option<Relief>)> {
        let t = s.t;
        let way = Way::new(r.corner);
        let sheet = match r.now(t) {
            Now::Pulled(u) => Sheet::new(64, false, |m| way.pulled(m, u)),
            Now::Thrown(u) => {
                // it hangs over whoever stands there
                let l = self.lump(r, t, s.foe, f64::from(u8::from(t < r.end)));
                let l = Lump { run: 0.0, ..l };
                Sheet::new(80, true, |m| {
                    way.thrown(m, u, |q| {
                        let w = to_world(q[0], q[1], 0.0);
                        l.over((w[0], -w[2]))
                    })
                })
            }
            Now::Lies if r.under(t) > 0.0 && t < r.end => {
                let f = self.relief(r, t, s.foe);
                let c = [
                    s.foe[0].clamp(0.9 - HALF, HALF - 0.9),
                    s.foe[1].clamp(0.9 - HALF, HALF - 0.9),
                ];
                let sheet = Sheet::piece(c, 1.15, 56, true, |m| to_world(m[0], m[1], f.high(m)));
                return Some((sheet, Some(f)));
            }
            Now::Spins(u) => {
                let v = u * u * (1.6 - 0.6 * u);
                let turn = r.turned(t);
                Sheet::new(97, true, |m| spun(m, r.heart, v, turn, 0.05 + 0.30 * u, 1.10))
            }
            Now::Drops(u) => {
                let from = r.wound();
                let v = from * (1.0 - out(u));
                let turn = r.turned(r.drop).rem_euclid(TAU) * (1.0 - out(u)) + 0.6 * dmath::sin(u * PI) * (1.0 - u);
                let air = 0.55 * hump(u / 0.9);
                let still = self.still.as_ref();
                Sheet::new(97, true, |m| {
                    let mut p = spun(
                        m,
                        r.heart,
                        v,
                        turn,
                        0.36 * (1.0 - ss(0.3, 1.0, u)),
                        1.0 * (1.0 - ss(0.0, 0.35, u)),
                    );
                    let far = dmath::hypot(m[0] - r.heart[0], m[1] - r.heart[1]) / HALF;
                    p[1] += air * far.min(1.2) * (0.7 + 0.3 * dmath::sin(far * 7.0 - u * 9.0))
                        + ss(0.55, 1.0, u) * still.map_or(0.0, |f| f.high(m));
                    p
                })
            }
            _ => return None,
        };
        Some((sheet, None))
    }

    /// The middle of the rose on the picture.
    fn middle(s: &Scene<'_>, r: &Run) -> P2 {
        let c = px(s.cam(), r.heart, R);
        (c.0, c.1 + 7.0)
    }

    /// The bud or the rose of this moment.
    fn flower(s: &Scene<'_>, r: &Run) -> Option<Flower> {
        let t = s.t;
        let mut c = Self::middle(s, r);
        let turn = r.turned(t);
        Some(match r.now(t) {
            // it comes together out of the spinning cloth
            Now::Spins(u) if u > 0.70 => Flower::bud(c, lerp(0.45, 1.06, ss(0.70, 1.0, u)), turn, 0.0),
            Now::Bud => {
                // nothing. Two horn tips tremble; now and then somebody in there kicks
                let a = (t - r.bud) / r.beat;
                let kick = hump(((a - 0.62) / 0.16).clamp(0.0, 1.0)) - 0.8 * hump(((a - 1.40) / 0.16).clamp(0.0, 1.0));
                c.0 += 1.6 * kick;
                let k = 1.0 + 0.07 * spring(t - r.bud, 3.2, 7.0) + 0.02 * kick.abs();
                // it draws itself together before it bursts
                let k = k - 0.10 * ss(1.72, 2.0, a);
                Flower::bud(c, k, turn, 15.0 * pop((a - 0.05) / 0.3))
            }
            Now::Open => {
                let him = s.me_px();
                let to = dmath::atan2(-(him.1 - c.1), him.0 - c.0);
                Flower::open(c, t - r.bloom, 0.0, to)
            }
            Now::Shuts(u) if u < 1.0 => {
                let him = s.me_px();
                let to = dmath::atan2(-(him.1 - c.1), him.0 - c.0);
                Flower::open(c, 9.0, ss(0.0, 1.0, u), to)
            }
            Now::Shuts(_) => {
                c.1 += 2.0;
                Flower::bud(c, 0.84, turn + 0.4, 3.0)
            }
            Now::Drops(_) if r.wound() > 0.7 => {
                // it opens its mouth and lets go
                let a = t - r.drop;
                if a > 0.16 {
                    return None;
                }
                let k = lerp(1.12, 0.45, ss(0.03, 0.16, a));
                Flower::bud(c, k, turn + 0.4 - 3.0 * a, 22.0 * k)
            }
            _ => return None,
        })
    }

    /// What there is of it this frame, once.
    fn seen<'a>(&self, s: &Scene<'a>) -> Option<&'a Cloth> {
        let r = self.run(s.t)?;
        shots(s)?
            .cloth
            .get_or_init(|| {
                let (sheet, relief) = self.sheet(s, r)?;
                Some(Cloth {
                    seen: sheet.seen(s.cam()),
                    relief,
                })
            })
            .as_ref()
    }

    fn rose<'a>(&self, s: &Scene<'a>) -> Option<&'a Flower> {
        let r = self.run(s.t)?;
        shots(s)?.rose.get_or_init(|| Self::flower(s, r)).as_ref()
    }

    /// The balls it lies among; the one under it is behind all of it.
    fn balls(s: &Scene<'_>, covers: bool) -> (Vec<Round>, usize) {
        let balls = rounds(s);
        let st = &s.f.fs[1 - s.k];
        if !covers || !st.vis {
            return (balls, 0);
        }
        let foe = super::Form2::depth(s.cam(), st);
        let least = balls.iter().take_while(|b| b.painted >= foe - 1e-9).count();
        (balls, least)
    }

    /// Whether the cloth lies over the enemy.
    fn covers(r: &Run, t: f64) -> bool {
        match r.now(t) {
            Now::Lies => r.under(t) > 0.0 && t < r.end,
            Now::Spins(_) => true,
            Now::Thrown(u) => u > 0.80 && t < r.end,
            _ => false,
        }
    }

    /// What flies about, his gloves, the lines of a thing that turns.
    fn air(r: &Run, s: &Scene<'_>, arr: &mut Img<f32>) {
        let (t, beat) = (s.t, r.beat);
        let way = Way::new(r.corner);
        let hand = |q: V3| s.cam().wp(&[q])[0];
        match r.now(t) {
            Now::Whole if t > r.t0 + 0.45 * beat && t < r.end => {
                // he bends down to the corner
                let a = px(s.cam(), s.me, R);
                let u = ss(r.t0 + 0.45 * beat, r.t0 + 0.75 * beat, t);
                let q = way.pulled([r.corner[0].clamp(-HALF, HALF), r.corner[1].clamp(-HALF, HALF)], 0.0);
                let b = hand(q);
                let d = super::draw::dist(a, b).max(1.0);
                let near = (36.0 / d).min(1.0);
                glove(
                    arr,
                    (lerp(a.0, lerp(a.0, b.0, near), u), lerp(a.1, lerp(a.1, b.1, near), u)),
                );
            }
            Now::Pulled(_) | Now::Thrown(_) if t < r.end => {
                let up = match r.now(t) {
                    Now::Pulled(u) => ss(0.0, 0.8, u),
                    Now::Thrown(u) => 1.0 - ss(0.35, 0.8, u),
                    _ => 0.0,
                };
                let c = s.me_px();
                for i in [-1.0, 1.0] {
                    glove(arr, (c.0 + i * 27.0, c.1 - 6.0 - 24.0 * up));
                }
            }
            Now::Spins(u) => {
                let c = Self::middle(s, r);
                let wide = lerp(150.0, 82.0, out(u));
                let a0 = r.turned(t);
                for i in 0..3 {
                    let a = a0 + f64::from(i) * TAU / 3.0;
                    let pts: Vec<P2> = (0..=9)
                        .map(|j| {
                            let a = a - f64::from(j) * 0.085;
                            let r = wide + 5.0 * f64::from(i);
                            (c.0 + r * dmath::cos(a), c.1 + 0.80 * r * dmath::sin(a))
                        })
                        .collect();
                    for (j, w) in pts.windows(2).enumerate() {
                        along(w[0], w[1], 2.6 - 0.22 * j as f64, |x, y, _, _| {
                            put(arr, x, y, WHITE, 1.0)
                        });
                    }
                }
                if t < r.spin + 0.35 * beat {
                    let p = hand(to_world(r.heart[0], r.heart[1], 1.25));
                    glove(arr, (p.0, p.1 - 3.0));
                }
            }
            _ => {}
        }
        // where he tore it off, and where it came down
        dust(s, arr, lerp2(r.corner, [0.0; 2], 0.25), t - r.yank, 0.8, 7, None, 201);
        for (i, q) in [
            [2.3, 2.3],
            [2.3, -2.3],
            [-2.3, 2.3],
            [-2.3, -2.3],
            [2.6, 0.0],
            [0.0, 2.6],
        ]
        .into_iter()
        .enumerate()
        {
            dust(s, arr, q, t - r.down, 0.5, 3, None, 221 + i as u64);
            dust(s, arr, q, t - r.drop - 0.82 * DROP * beat, 0.5, 3, None, 231 + i as u64);
        }
        if t >= r.ram && t < r.ram + 0.3 {
            let c = px(s.cam(), r.rammed, R);
            let a = dmath::atan2(c.1 - 320.0, c.0 - 180.0);
            strokes(arr, c, t - r.ram, 0.24, 34.0, 8, (a, 1.5), WHITE);
        }
        if t >= r.shut && t < r.spit {
            // the fist
            let c = Self::middle(s, r);
            for i in 0..8 {
                let a = TAU * f64::from(i) / 8.0 + 0.3;
                let far = lerp(104.0, 82.0, ss(0.0, 0.10, t - r.shut));
                let (p, q) = (polar(c, a, far), polar(c, a, far + 9.0));
                let y = |p: P2| (p.0, c.1 + (p.1 - c.1) * 0.8);
                along(y(p), y(q), 2.0, |x, y, _, _| put(arr, x, y, WHITE, 1.0));
            }
        }
        if t >= r.spit {
            let c = Self::middle(s, r);
            let e = px(s.cam(), r.post, R);
            let to = dmath::atan2(e.1 - c.1, e.0 - c.0);
            strokes(arr, (c.0, c.1 - 8.0), t - r.spit, 0.18, 28.0, 7, (to, 0.9), WHITE);
            for i in 0..14u64 {
                let a = to + 1.5 * (super::draw::rnd(61, i) - 0.5);
                let v = 70.0 + 130.0 * super::draw::rnd(63, i);
                petal(
                    arr,
                    (c.0, c.1 - 10.0),
                    (v * dmath::cos(a), v * dmath::sin(a) - 30.0),
                    t - r.spit,
                    i,
                    1.0,
                );
            }
        }
        if r.hit < f64::MAX {
            let c = px(s.cam(), s.foe, R);
            let back = dmath::atan2(320.0 - c.1, 180.0 - c.0);
            strokes(arr, c, t - r.hit, 0.26, 34.0, 9, (back, 1.7), WHITE);
        }
    }
}

impl Act for Rose {
    fn read(&mut self, e: &Event) {
        if e.kind == "bhr_start" {
            self.runs.push(Run::new(e));
            return;
        }
        let Some(r) = self.runs.last_mut().filter(|r| r.end == f64::MAX) else {
            return;
        };
        let t = e.t;
        match e.kind.as_str() {
            "bhr_yank" => {
                r.yank = t;
                r.corner = [e.f(3), e.f(4)];
            }
            "bhr_down" => r.down = t,
            "bhr_ram" => {
                r.ram = t;
                r.rammed = [e.f(3), e.f(4)];
            }
            "bhr_spin" => {
                r.spin = t;
                r.heart = [e.f(3), e.f(4)];
            }
            "bhr_bud" => r.bud = t,
            "bhr_bloom" => r.bloom = t,
            "bhr_shut" => r.shut = t,
            "bhr_spit" => r.spit = t,
            "bhr_post" => {
                r.hit = t;
                r.post = [e.f(3), e.f(4)];
            }
            "bhr_end" | "bhr_off" => r.end = t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        for r in &mut self.runs {
            r.finish(p);
        }
        // (once in a fight: after it there is no canvas to pull off any more)
        self.runs.truncate(1);
        let Some(r) = self.runs.first().filter(|r| r.yank < f64::MAX) else {
            return;
        };
        let last = (if r.end < f64::MAX { r.end } else { p.t_ko }) + 0.2;
        self.ways = Ways {
            t0: r.t0,
            at: (0..=((last - r.t0) * Ways::FPS) as usize)
                .map(|i| super::cape::place(p, 1 - k, (r.t0 + i as f64 / Ways::FPS).min(p.t_ko)))
                .collect(),
        };
        self.top = Top::of(p);
        self.first = creases(r.heart, 0.0);
        self.last = creases(r.heart, if r.spin < f64::MAX { 1.0 } else { 0.0 });
        self.still = Some(Relief::new(&self.last, 1.0, None, None));
    }

    fn lasts(&self) -> f64 {
        // (it lies there to the end)
        1e4
    }

    fn ball(&self, p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let r = self.run(t).filter(|r| t < r.end && pose.mode == 8)?;
        let beat = p.show.grid.beat;
        if own {
            let mut b = Ball::up(pose.me_z);
            if t < r.yank {
                // he bends down, and pulls
                let k = 0.10 * ss(r.t0 + 0.5 * beat, r.t0 + 0.9 * beat, t);
                return Some(b.squash(1.0 + k, 1.0 - k));
            }
            let k = 0.16 * spring(t - r.yank, 3.0, 5.0) + 0.10 * spring(t - r.toss, 3.0, 6.0);
            if (r.spin..r.bud).contains(&t) {
                // round with it
                b.turn = 2.0 * TAU * ss(r.spin, r.spin + 1.0 * beat, t);
                b.lift = b.lift.max(0.35 * hump((t - r.spin) / beat));
                b.near = 0.6;
            }
            return Some(b.squash(1.0 - k, 1.0 + k));
        }
        let mut b = Ball::up(pose.foe_z);
        if t < r.yank {
            return Some(b);
        }
        let over = r.yank + beat;
        if t < over {
            // it turns over once, long and thin on the way up
            let u = (t - r.yank) / beat;
            b.turn = TAU * ss(0.05, 0.95, u) * if r.corner[0] - r.corner[1] < 0.0 { 1.0 } else { -1.0 };
            b.lift = b.lift.max(0.5 * hump(u));
            b.near = 0.6;
            let k = 0.16 * (1.0 - ss(0.0, 0.5, u));
            return Some(b.squash(1.0 - k, 1.0 + k));
        }
        match r.now(t) {
            Now::Thrown(_) | Now::Pulled(_) => {
                let k = 0.24 * spring(t - over, 3.0, 5.5);
                Some(b.squash(1.0 + k, 1.0 - k))
            }
            Now::Shuts(u) if u < 0.45 => {
                b.near = 0.3;
                b.scale = 1.0 - 0.5 * u;
                Some(b)
            }
            Now::Bud | Now::Shuts(_) => Some(Ball { hidden: true, ..b }),
            Now::Open => {
                // up it comes with the petals
                let a = t - r.bloom;
                if a < 0.05 {
                    return Some(Ball { hidden: true, ..b });
                }
                b.near = 0.3;
                b.scale = pop(a / 0.24).clamp(0.3, 1.1);
                Some(b)
            }
            Now::Drops(_) | Now::Lies if t >= r.spit => {
                let k = if t < r.hit {
                    0.22
                } else {
                    -0.34 * spring(t - r.hit, 3.0, 6.0)
                };
                b.turn = if t < r.hit {
                    TAU * 1.5 * ss(r.spit, r.spit + 0.35 * beat, t)
                } else {
                    TAU
                };
                b.near = 0.6;
                Some(b.squash(1.0 + k, 1.0 - k))
            }
            // (under the cloth there is no health ring to be seen)
            Now::Lies | Now::Spins(_) => Some(Ball { scale: 0.94, ..b }),
            _ => Some(b),
        }
    }

    fn costume(&self, s: &Scene<'_>, base: &Costume) -> Option<Costume> {
        let t = s.t;
        let r = self.run(t).filter(|r| t < r.end && s.pose.mode == 8)?;
        let mut c = *base;
        if t < r.yank {
            c.ears = 0.95;
            c.slide += 0.05 * dmath::sin(t * 60.0);
            return Some(c);
        }
        let over = r.yank + r.beat;
        if t < over {
            let u = (t - r.yank) / r.beat;
            c.slip = TAU * ss(0.05, 0.95, u) * if r.corner[0] - r.corner[1] < 0.0 { 1.0 } else { -1.0 };
            c.ears = 0.15 + 0.8 * u;
            c.flap = 0.5 * dmath::sin(t * 40.0);
            c.swing = 14.0 * dmath::sin(t * 17.0);
            return Some(c);
        }
        match r.now(t) {
            Now::Thrown(_) | Now::Pulled(_) => {
                // it looks up: what is that
                c.ears = 1.0;
                c.swing = 10.0 * spring(t - over, 2.4, 3.0);
            }
            Now::Lies if r.under(t) > 0.0 => c.a = 0.0,
            Now::Spins(_) | Now::Bud => c.a = 0.0,
            Now::Open | Now::Shuts(_) => {
                c.horns = c.horns.max(26.0);
                c.ears = 0.62;
                c.swing = 0.0;
                c.bell = false;
                if t < r.bloom + 0.05 {
                    c.a = 0.0;
                }
            }
            _ => {
                c.ears = 0.1;
                c.flap = 0.5 * dmath::sin(t * 44.0) * (1.0 - ss(r.hit, r.hit + 0.4, t));
                c.swing = 14.0 * spring(t - r.spit, 2.4, 2.0);
            }
        }
        Some(c)
    }

    fn paint(&self, p: &PictureCtx, k: usize, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
        let Some(r) = self.run(c.t).filter(|r| c.t >= r.yank) else {
            return;
        };
        let lies = r.now(c.t) == Now::Lies;
        // (what lies quite still is worked out once)
        let moves = lies && c.t < r.spin.min(r.end + 0.4);
        let own = moves.then(|| self.relief(r, c.t, c.fs[1 - k].p));
        let relief = if moves { own.as_ref() } else { self.still.as_ref() };
        let wood = bare(p, c.t);
        for (j, v) in col.iter_mut().enumerate() {
            let m = [c.sxp[j], c.szp[j]];
            let far = m[0].abs().max(m[1].abs());
            if far >= HALF + 0.05 {
                continue;
            }
            *v = if far >= HALF {
                lit(WINE[0], ic[j])
            } else {
                match relief.filter(|_| lies) {
                    Some(f) => lit(f.wine(m), ic[j]),
                    None => lit(boards(m).map(|v| v * wood), ic[j]),
                }
            };
        }
    }

    fn hides_floor(&self, t: f64) -> bool {
        self.run(t).is_some_and(|r| t >= r.yank)
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let Some(r) = self
            .run(s.t)
            .filter(|r| s.t >= r.t0 && s.t < r.end.max(r.drop.min(r.end + 9.0)) + 3.0)
        else {
            return Vec::new();
        };
        let mut out = vec![(f64::MIN, AIR)];
        let covers = Self::covers(r, s.t);
        if let Some(c) = self.seen(s) {
            let (balls, least) = Self::balls(s, covers);
            let own = s.cam().depth(&[to_world(0.0, 0.0, 0.0)])[0];
            let zs = slots(&balls, own);
            if r.now(s.t) == Now::Lies {
                out.push((zs[zs.len() - 1] - 0.005, HORNS));
            }
            let there = |i: usize| c.seen.has(|z| slot(&balls, z).max(least) == i);
            let zs = zs.into_iter().enumerate().filter(|&(i, _)| there(i));
            out.extend(zs.map(|(i, z)| (z, i as u32)));
        }
        if self.rose(s).is_some() {
            // behind both balls, whoever stands where; the small petals before the one in it
            let d = |k: usize| super::Form2::depth(s.cam(), &s.f.fs[k]);
            let (me, foe) = (d(s.k), d(1 - s.k));
            let back = if s.f.fs[1 - s.k].vis { me.max(foe) } else { me };
            let heart = s.cam().depth(&[to_world(r.heart[0], r.heart[1], R)])[0];
            let spins = matches!(r.now(s.t), Now::Spins(_));
            let near = if s.f.fs[1 - s.k].vis { foe } else { heart };
            out.push(if spins { (near - 0.2, BACK) } else { (back + 0.06, BACK) });
            out.push((near - if spins { 0.21 } else { 0.05 }, FRONT));
        }
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        let Some(r) = self.run(s.t) else { return };
        match layer {
            AIR => Self::air(r, s, arr),
            BACK => {
                if let Some(f) = self.rose(s) {
                    f.draw(arr, false);
                    if r.now(s.t) == Now::Bud {
                        // two horn tips out of its mouth
                        let a = s.t - r.bud;
                        let shake = dmath::sin(s.t * 74.0) * if (a / 0.31).fract() < 0.6 { 0.9 } else { 0.0 };
                        let up = pop((a - 0.06) / 0.2);
                        for side in [-1.0, 1.0] {
                            horn(
                                arr,
                                (f.c.0 + side * 7.0 + shake, f.c.1 - 5.0 + side * shake * 0.5),
                                side,
                                22.0 * up,
                                1.0,
                            );
                        }
                    }
                }
            }
            FRONT => {
                if let Some(f) = self.rose(s) {
                    f.draw(arr, true);
                }
            }
            HORNS => {
                // through the cloth, each out of a hole of its own
                let up = pop((s.t - r.down - 0.02) / 0.18);
                let l = self.lump(r, s.t, s.foe, 1.0);
                let c = to_world(s.foe[0], s.foe[1], 1.02 * l.tall);
                let p = s.cam().wp(&[c])[0];
                let lean = 3.0 * l.way.0 * l.run;
                for side in [-1.0, 1.0] {
                    let q = (p.0 + side * 13.0 + lean, p.1 + 2.0);
                    super::draw::oval(arr, q, 7.5, 4.5, super::draw::INK, 1.0);
                    super::draw::oval(arr, q, 6.5, 3.5, WINE[0], 1.0);
                    horn(arr, (q.0, q.1 - 0.5), side, 27.0 * up, 1.0);
                }
            }
            i => {
                let Some(c) = self.seen(s) else { return };
                let (balls, least) = Self::balls(s, Self::covers(r, s.t));
                let glow = Glow::new(s.p, s.f.l, s.f.spot, s.f.t);
                let here = |z: f32| slot(&balls, z).max(least) == i as usize;
                let dark = s.p.dark_floor();
                match &c.relief {
                    Some(f) => {
                        let tone = |m: W2| (f.high(m) > 0.10).then(|| f.tone(m));
                        c.seen.draw(arr, &self.top, &glow, dark, Some(&tone), here);
                    }
                    None => c.seen.draw(arr, &self.top, &glow, dark, None, here),
                }
            }
        }
    }

    fn over(&self, s: &Scene<'_>) -> Option<f64> {
        let r = self.run(s.t)?;
        if !matches!(r.now(s.t), Now::Open | Now::Shuts(_)) {
            return None;
        }
        Some(s.cam().depth(&[to_world(r.heart[0], r.heart[1], 0.5)])[0])
    }

    fn draw_over(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        // it is too large for the ring: its petals lie over the ropes
        let Some(f) = self.rose(s) else { return };
        let me = s.me_px();
        let k = s.ball_r(s.me) / 24.0;
        // (not over him, as he is dressed, nor over the one in its heart)
        let free = [
            ((f.c.0, f.c.1 - 7.0), 62.0, 62.0),
            (me, 33.0 * k, 33.0 * k),
            ((me.0 - 27.0 * k, me.1 - 14.0 * k), 13.0 * k, 11.0 * k),
            ((me.0 + 27.0 * k, me.1 - 14.0 * k), 13.0 * k, 11.0 * k),
            ((me.0 + 9.0 * k, me.1 - 31.0 * k), 10.0 * k, 11.0 * k),
        ];
        f.draw_on(arr, |x, y| {
            free.iter().all(|&(c, rx, ry)| {
                let (dx, dy) = ((x as f64 + 0.5 - c.0) / rx, (y as f64 + 0.5 - c.1) / ry);
                dx * dx + dy * dy > 1.0
            })
        });
    }

    fn shadows(&self, s: &Scene<'_>) -> Vec<[V3; 4]> {
        let Some(r) = self.run(s.t) else {
            return Vec::new();
        };
        let round = |far: f64, h: f64| -> Vec<[V3; 4]> {
            let at = |i: i32, q: f64| {
                let a = TAU * f64::from(i) / 12.0;
                let c = to_world(r.heart[0], r.heart[1], h);
                [c[0] + q * dmath::cos(a), h, c[2] + q * dmath::sin(a)]
            };
            (0..12)
                .map(|i| [at(i, 0.0), at(i, far), at(i + 1, far), at(i + 1, 0.0)])
                .collect()
        };
        match r.now(s.t) {
            Now::Pulled(_) | Now::Thrown(_) | Now::Spins(_) | Now::Drops(_) => {
                self.sheet(s, r).map_or_else(Vec::new, |q| q.0.casts())
            }
            Now::Bud | Now::Shuts(_) => round(1.55, 0.55),
            Now::Open => round(lerp(1.55, 3.1, pop((s.t - r.bloom) / 0.24)), 0.45),
            _ => Vec::new(),
        }
    }

    fn hides_hp(&self, t: f64, own: bool) -> bool {
        !own && self
            .run(t)
            .is_some_and(|r| t >= r.spin + 0.3 * r.beat && t < r.drop.min(r.end) + 0.02)
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bhr_yank" => Some(1.5),
            "bhr_down" => Some(0.6),
            "bhr_ram" => Some(1.3),
            "bhr_spin" => Some(0.8),
            "bhr_bloom" => Some(1.6),
            "bhr_shut" => Some(1.0),
            "bhr_post" => Some(2.2),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bhr_yank" => Some(0.7),
            "bhr_ram" => Some(0.9),
            "bhr_bloom" => Some(0.6),
            "bhr_post" => Some(1.0),
            _ => None,
        }
    }

    fn rope_give(&self, _p: &PictureCtx, side: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        if let Some(r) = self.run(t).filter(|r| r.ram < f64::MAX) {
            rope_bump(r.rammed, t - r.ram, 0.5, side, y, u, disp);
        }
    }
}
