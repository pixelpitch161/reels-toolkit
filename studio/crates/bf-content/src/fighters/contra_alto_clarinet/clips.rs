//! SEE ATTACHED (`bf_sim::brain::contralto`) in the picture: every paperclip of the fight. The open one the ball always
//! carries at its front, the flicked ones on their way, the chain that hangs on the enemy (three open runs of wire, so
//! its holes show, silver and red in turn), the ones that lie about, and the yank: the fighter squashed on the last
//! clip, the chain straight as a ruler, a glint running along it, the enemy stretched and running on the spot, and then
//! over its head and FILED!
//!
//! Where the clips are is the engine's (`ca_pose`, 30 times a second); in the yank the chain is drawn from the fighter to
//! the enemy as they are drawn.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::scene::R_BALL as R;

use super::draw::{
    CLIP_LEN, CLIP_WIDE, Clip, INK, P2, STAMP, W2, WHITE, clear_spot, dirv, dist, dust_ring, glint, lerp, lerp_p,
    lerp2, line, ppu, puff, px, rnd, shadow, ss, star, word,
};

// ------------------------------------------------------------------ the engine's numbers (keep in step)

/// A clip's length along the chain, its flight, how far in front of the ball it starts, how fast a loose one stops.
const LINK: f64 = 0.95;
const FLICK_V: f64 = 10.0;
const REACH: f64 = 3.6;
const FRONT: f64 = 0.75;
const SLIDE: f64 = 6.0;
/// The most clips on the enemy.
const CAP: usize = 4;
/// How many it takes to hunt.
const NEED: usize = 3;

/// Where the yanked enemy is at `u` (0 to 1) of its way over, and how high (`contralto::over_at`).
fn over_at(me: W2, u0: W2, len: f64, u2: W2, down: f64, u: f64) -> (W2, f64) {
    let u = u.clamp(0.0, 1.0);
    let w = u + 0.115 * dmath::sin(2.0 * PI * u);
    let a = PI * w;
    let c = dmath::cos(a);
    let (d, l) = if c >= 0.0 { (u0, len * c) } else { (u2, -down * c) };
    (
        [me[0] + d[0] * l, me[1] + d[1] * l],
        (len + (down - len) * w) * dmath::sin(a),
    )
}

// ------------------------------------------------------------------ the picture's

/// A chained clip's length and width in pixels: longer than its link, so each hangs in the next.
const CHAIN_LEN: f64 = 42.0;
const CHAIN_WIDE: f64 = 19.0;
/// Seconds: a bite's star; the loaded clip's return after a flick; the slam's word, dust and star.
const BITE_LIFE: f64 = 0.2;
const RELOAD: f64 = 0.26;
const WORD_LIFE: f64 = 0.95;
const DUST_LIFE: f64 = 0.6;
const STAR_LIFE: f64 = 0.24;
/// Seconds before the yank that the glint starts along the chain.
const GLINT: f64 = 0.22;

/// What the fighter was doing, 30 times a second.
#[derive(Clone, Debug)]
struct Pose {
    t: f64,
    mode: i64,
    th: f64,
    red: i64,
    q: Vec<W2>,
}

#[derive(Clone, Copy, Debug)]
struct Flick {
    t_aim: f64,
    t_go: f64,
    p: W2,
    u: W2,
    links: usize,
    red: bool,
    t_end: f64,
}

#[derive(Clone, Copy, Debug)]
struct Bite {
    t: f64,
    at: W2,
    first: usize,
    n: usize,
}

/// A clip that slides to a stop and lies there. `why` it went: 0 it bit, 1 swept up, 2 the magnet, 3 the shredder spat it
/// out, 4 it leapt at the enemy.
#[derive(Clone, Copy, Debug)]
pub(super) struct Loose {
    pub(super) t0: f64,
    pub(super) id: i64,
    p: W2,
    v: W2,
    pub(super) red: bool,
    pub(super) gone: Option<(f64, i64)>,
}

#[derive(Clone, Copy, Debug)]
struct Land {
    t: f64,
    p: W2,
    n: usize,
    hurt: bool,
}

/// The chain pulled tight, the yank and the slam.
#[derive(Clone, Copy, Debug)]
struct Yank {
    t0: f64,
    t1: f64,
    /// The way from the fighter to the enemy, and the chain's length.
    u: W2,
    len: f64,
    /// When it lands, the way over, how far, the clips.
    go: Option<(f64, W2, f64, usize)>,
    land: Option<Land>,
    broke: Option<f64>,
}

/// Every paperclip of the fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Clips {
    pose: Vec<Pose>,
    flicks: Vec<Flick>,
    bites: Vec<Bite>,
    pub(super) loose: Vec<Loose>,
    /// The jumps onto the chain's end: from when to when; where it came down.
    jumps: Vec<(f64, f64)>,
    stomps: Vec<(f64, W2)>,
    yanks: Vec<Yank>,
    pulls: Vec<Pull>,
}

/// The magnet: from when its pull grows to when it is whole, where it stands, when the chain points and when it hits.
#[derive(Clone, Copy, Debug)]
struct Pull {
    t0: f64,
    t1: f64,
    mag: W2,
    point: Option<f64>,
    clang: Option<f64>,
}

impl Clips {
    /// Reads one event of the fighter's.
    pub(super) fn read(&mut self, e: &Event) {
        let t = e.t;
        let w = |i: usize| [e.f(i), e.f(i + 1)];
        match e.kind.as_str() {
            "ca_pose" => {
                let n = e.i(6).max(0) as usize;
                self.pose.push(Pose {
                    t,
                    mode: e.i(3),
                    th: e.f(4),
                    red: e.i(5),
                    q: (0..n).map(|i| w(7 + 2 * i)).collect(),
                });
            }
            "ca_wind" => {
                let t_go = e.f(3);
                self.flicks.push(Flick {
                    t_aim: t,
                    t_go,
                    p: w(4),
                    u: w(6),
                    links: e.i(8).max(1) as usize,
                    red: e.i(9) != 0,
                    t_end: t_go + (REACH + 0.2) / FLICK_V,
                });
            }
            "ca_bite" => {
                let trap = e.i(7) != 0;
                if !trap {
                    self.land_flick(t);
                }
                self.bites.push(Bite {
                    t,
                    at: w(3),
                    first: e.i(5).max(0) as usize,
                    n: e.i(6).max(0) as usize,
                });
            }
            "ca_loose" => {
                self.land_flick(t);
                self.loose.push(Loose {
                    t0: t,
                    id: e.i(3),
                    p: w(4),
                    v: w(6),
                    red: e.i(8) != 0,
                    gone: None,
                });
            }
            "ca_pick" => {
                let id = e.i(3);
                if let Some(l) = self.loose.iter_mut().rev().find(|l| l.id == id && l.gone.is_none()) {
                    l.gone = Some((t, e.i(4)));
                }
            }
            "ca_jump" => self.jumps.push((t, e.f(3))),
            "ca_stomp" => self.stomps.push((t, w(3))),
            "ca_taut" => self.yanks.push(Yank {
                t0: t,
                t1: e.f(3),
                u: w(4),
                len: e.f(6),
                go: None,
                land: None,
                broke: None,
            }),
            "ca_yank" => {
                if let Some(y) = self.yanks.last_mut() {
                    y.t1 = t;
                    y.u = w(4);
                    y.len = e.f(6);
                    y.go = Some((e.f(3), w(7), e.f(9), e.i(10).max(1) as usize));
                }
            }
            "ca_land" => {
                if let Some(y) = self.yanks.last_mut() {
                    y.land = Some(Land {
                        t,
                        p: w(3),
                        n: e.i(5).max(1) as usize,
                        hurt: e.i(6) != 0,
                    });
                }
            }
            "cm_start" => {
                let (t0, beat) = (e.f(3), e.f(4));
                self.pulls.push(Pull {
                    t0: t0 + 2.0 * beat,
                    t1: t0 + 3.0 * beat,
                    mag: w(5),
                    point: None,
                    clang: None,
                });
            }
            "cm_point" | "cm_clang" | "cm_end" => {
                if let Some(p) = self.pulls.last_mut() {
                    match e.kind.as_str() {
                        "cm_point" => p.point = Some(t),
                        _ => p.clang = p.clang.or(Some(t)),
                    }
                }
            }
            "ca_break" => {
                if let Some(y) = self.yanks.last_mut().filter(|y| y.land.is_none()) {
                    y.broke = Some(t);
                }
            }
            _ => {}
        }
    }

    /// The flick under way has landed.
    fn land_flick(&mut self, t: f64) {
        if let Some(fl) = self.flicks.last_mut().filter(|fl| fl.t_go <= t && fl.t_end > t) {
            fl.t_end = t;
        }
    }

    /// The fighter's last pose at `t`, and the chain then (between two poses, between their places).
    fn pose(&self, t: f64) -> Option<(&Pose, Vec<W2>)> {
        let i = self.pose.partition_point(|p| p.t <= t + 1e-9).checked_sub(1)?;
        let a = &self.pose[i];
        let q = match self.pose.get(i + 1) {
            Some(b) if b.q.len() == a.q.len() && b.t - a.t < 0.1 => {
                let u = ((t - a.t) / (b.t - a.t)).clamp(0.0, 1.0);
                a.q.iter().zip(&b.q).map(|(&p, &q)| lerp2(p, q, u)).collect()
            }
            _ => a.q.clone(),
        };
        Some((a, q))
    }

    /// The chain pulled tight at `t`, on its way over or just down.
    fn yank(&self, t: f64) -> Option<&Yank> {
        let y = self.yanks.iter().rev().find(|y| y.t0 <= t)?;
        (y.broke.is_none_or(|b| t < b)).then_some(y)
    }

    /// Whether the enemy is on its way over the fighter: how far (0 to 1).
    fn over(&self, t: f64) -> Option<(&Yank, f64)> {
        let y = self.yank(t)?;
        let (t2, ..) = y.go?;
        (t >= y.t1 && y.land.is_none_or(|l| t < l.t) && t < t2 + 0.05).then(|| (y, (t - y.t1) / (t2 - y.t1).max(1e-6)))
    }

    /// Whether the chain is tight and the enemy runs on the spot: how far to the yank (0 to 1).
    fn taut(&self, t: f64) -> Option<(&Yank, f64)> {
        let y = self.yank(t)?;
        (t < y.t1).then(|| (y, (t - y.t0) / (y.t1 - y.t0).max(1e-6)))
    }

    // -------------------------------------------------------------- the two balls

    /// The fighter's lift, its width and its height at `t`.
    pub(super) fn own(&self, t: f64) -> (f64, f64, f64) {
        if let Some(&(t0, t1)) = self.jumps.iter().rev().find(|j| j.0 <= t)
            && t < t1
        {
            let u = (t - t0) / (t1 - t0).max(1e-6);
            let up = 4.0 * u * (1.0 - u);
            return (0.75 * up, 1.0 - 0.08 * up, 1.0 + 0.12 * up);
        }
        let since = self
            .stomps
            .iter()
            .rev()
            .find(|s| s.0 <= t)
            .map_or(f64::MAX, |s| t - s.0);
        // the stamp on the last clip: flat, and up again
        let hit = (1.0 - since / 0.2).clamp(0.0, 1.0);
        let mode = self.pose(t).map_or(0, |(p, _)| p.mode);
        if (2..=4).contains(&mode) {
            // it sits: broad, heavy, a little heavier on every pull
            let pull = if self.taut(t).is_some() || self.over(t).is_some() {
                0.05
            } else {
                0.0
            };
            return (0.0, 1.08 + pull + 0.12 * hit, 0.9 - pull - 0.18 * hit);
        }
        // the little recoil of a flick
        let kick = self.flicks.iter().rev().find(|fl| fl.t_aim <= t).map_or(0.0, |fl| {
            if t < fl.t_go {
                -0.6 * (t - fl.t_aim) / (fl.t_go - fl.t_aim).max(1e-6)
            } else {
                (1.0 - (t - fl.t_go) / 0.16).max(0.0)
            }
        });
        (0.0, 1.0 + 0.07 * kick, 1.0 - 0.07 * kick)
    }

    /// The enemy's lift, its width and its height, and how far it is turned (degrees), if the chain has it at `t`.
    pub(super) fn foe(&self, t: f64, side: impl Fn(W2) -> f64) -> Option<(f64, f64, f64, f64)> {
        if let Some((y, q)) = self.taut(t) {
            // pulled long towards where it wants to go
            let across = side(y.u);
            let k = ss(0.0, 0.25, q) * (0.12 + 0.03 * dmath::sin(t * 70.0));
            return Some((
                0.0,
                1.0 + k * (2.0 * across - 1.0).max(-0.5),
                1.0 - k * (2.0 * across - 1.0).max(-0.5) * 0.9,
                0.0,
            ));
        }
        if let Some((y, u)) = self.over(t) {
            let (_, u2, down, _) = y.go?;
            let (_, h) = over_at([0.0; 2], y.u, y.len, u2, down, u);
            // long on the way up, turned once head over heels
            let k = dmath::sin(PI * u.clamp(0.0, 1.0));
            return Some((h, 1.0 - 0.08 * k, 1.0 + 0.1 * k, 360.0 * u * u * (3.0 - 2.0 * u)));
        }
        let l = self.yanks.iter().rev().find_map(|y| y.land.filter(|l| l.t <= t))?;
        let a = t - l.t;
        (a < 0.28).then(|| {
            let k = (1.0 - a / 0.28) * dmath::cos(a / 0.28 * 1.5 * PI);
            (0.0, 1.0 + 0.26 * k, 1.0 - 0.34 * k, 0.0)
        })
    }

    /// Whether the enemy is over the fighter's head at `t`.
    pub(super) fn foe_flies(&self, t: f64) -> bool {
        self.over(t).is_some()
    }

    // -------------------------------------------------------------- on the floor

    /// Everything that lies on the floor at `f.t`: loose clips, the flying flick, the chain (all but the clip that
    /// bites, drawn over the enemy), and the tracks of its feet. `ride`: how far a paper that runs under a loose clip has
    /// taken it.
    pub(super) fn floor(&self, arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize, ride: impl Fn(&Loose) -> f64) {
        let t = f.t;
        for l in &self.loose {
            self.draw_loose(arr, f, l, ride(l), 1.0);
        }
        // the skid marks and the dust of an enemy that runs on the spot
        if let Some((y, q)) = self.taut(t) {
            self.spot(arr, f, k, y, q);
        }
        if let Some((y, _)) = self.over(t) {
            // its shadow under it, and the fighter's marks
            let foe = f.fs[1 - k].p;
            let c = px(f.cam, foe, 0.02);
            let z = ppu(f.cam, foe, 0.0);
            shadow(arr, c, 0.5 * z, 0.3 * z, 0.4);
            let _ = y;
        }
        if let Some((links, reds)) = self.chain(f, k)
            && self.over(t).is_none()
        {
            for (i, (a, b)) in links.iter().enumerate().skip(1) {
                self.link(arr, *a, *b, i, reds >> i & 1 != 0, t, true);
            }
        }
        self.flying(arr, f);
        if let Some(l) = self.yanks.iter().rev().find_map(|y| y.land.filter(|l| l.t <= t)) {
            let far = if l.n >= CAP { 1.5 } else { 1.2 };
            dust_ring(arr, f.cam, l.p, t - l.t, DUST_LIFE, 14, far, (l.t * 100.0) as u64);
        }
        if let Some(&(ts, p)) = self.stomps.iter().rev().find(|s| s.0 <= t) {
            dust_ring(arr, f.cam, p, t - ts, 0.35, 9, 0.8, (ts * 100.0) as u64);
        }
    }

    /// The loose clips when the fight is over: they stay where they are until the ring is swept (`a` 1 to 0).
    pub(super) fn left(&self, arr: &mut Img<f32>, f: &FrameCtx<'_>, ride: impl Fn(&Loose) -> f64, a: f64) {
        for l in &self.loose {
            self.draw_loose(arr, f, l, ride(l), a);
        }
    }

    /// A loose clip, `on` units along the shredder's paper: it slides and turns to a stop.
    fn draw_loose(&self, arr: &mut Img<f32>, f: &FrameCtx<'_>, l: &Loose, on: f64, alpha: f64) {
        let a = f.t - l.t0;
        if a < 0.0
            || l.gone
                .is_some_and(|(t, why)| f.t >= t + if why == 1 { 0.3 } else { 0.0 })
        {
            return;
        }
        let (q, th) = self.crawl(l, f.t);
        let q = [q[0] + on, q[1]];
        // (it hops on the paper that runs under it)
        let hop = if on > 0.0 {
            0.12 * dmath::sin(4.0 * on + l.id as f64).abs()
        } else {
            0.0
        };
        let speed = dmath::hypot(l.v[0], l.v[1]) * dmath::exp(-SLIDE * a);
        let mut c = Clip::new(px(f.cam, q, 0.03 + 0.04 * speed.min(6.0) * 0.5 + hop), th, l.red);
        c.a = alpha;
        if let Some((t, _)) = l.gone.filter(|g| f.t >= g.0) {
            // swept up
            c.a = alpha * (1.0 - (f.t - t) / 0.3);
        }
        c.shadow(arr, 3.0 + 0.8 * speed.min(5.0));
        c.draw(arr);
        // it can bite: a glint now and then, each clip at its own time
        let g = (f.t + 0.37 * l.id as f64).rem_euclid(1.6);
        if a > 0.4 && g < 0.2 && l.gone.is_none() && alpha >= 1.0 {
            let r = 6.0 * dmath::sin(PI * g / 0.2);
            glint(arr, (c.c.0 - 8.0, c.c.1 - 5.0), r, 0.95);
        }
    }

    /// The flick on its way: its clips one after the other, two thin lines of speed behind.
    fn flying(&self, arr: &mut Img<f32>, f: &FrameCtx<'_>) {
        let Some(fl) = self.flicks.iter().rev().find(|fl| fl.t_go <= f.t) else {
            return;
        };
        if f.t >= fl.t_end {
            return;
        }
        let run = FRONT + FLICK_V * (f.t - fl.t_go);
        let at = |d: f64| [fl.p[0] + fl.u[0] * d, fl.p[1] + fl.u[1] * d];
        let mut red = fl.red;
        for i in 0..fl.links {
            let far = run - i as f64 * LINK;
            if far > 0.2 {
                let (a, b) = (px(f.cam, at(far - LINK), 0.12), px(f.cam, at(far), 0.12));
                self.link(arr, b, a, i, red, f.t, true);
            }
            red = !red;
        }
        let back = run - fl.links as f64 * LINK;
        let side = [-fl.u[1], fl.u[0]];
        for s in [-0.2, 0.2] {
            let p = |d: f64| {
                let q = at(d);
                px(f.cam, [q[0] + side[0] * s, q[1] + side[1] * s], 0.12)
            };
            if back > 0.35 {
                line(arr, p((back - 0.75).max(0.3)), p(back), 1.4, WHITE, 0.75);
            }
        }
    }

    /// One clip of the chain from its near end to its far end, on the picture.
    #[allow(clippy::too_many_arguments)]
    fn link(&self, arr: &mut Img<f32>, near: P2, far: P2, i: usize, red: bool, t: f64, shade: bool) {
        let d = dist(near, far);
        let th = dmath::atan2(far.1 - near.1, far.0 - near.0);
        let mut c = Clip::new(lerp_p(near, far, 0.5), th, red);
        c.len = CHAIN_LEN.max(d + 8.0).min(d + 14.0).max(22.0);
        c.wide = CHAIN_WIDE;
        c.four = false;
        c.mirror = i % 2 == 1;
        c.flash = self.fresh(i, t);
        if shade {
            c.shadow(arr, 3.0);
        }
        c.draw(arr);
    }

    /// How white the chain's clip `i` still flashes from its bite.
    fn fresh(&self, i: usize, t: f64) -> f64 {
        self.bites
            .iter()
            .rev()
            .find(|b| b.t <= t && (b.first..b.first + b.n).contains(&i))
            .map_or(0.0, |b| (1.0 - (t - b.t) / 0.12).max(0.0))
    }

    /// The chain's clips on the picture (near end, far end), and which are red.
    fn chain(&self, f: &FrameCtx<'_>, k: usize) -> Option<(Vec<(P2, P2)>, i64)> {
        let t = f.t;
        let (pose, q) = self.pose(t)?;
        let n = q.len();
        if n == 0 {
            return None;
        }
        let st = &f.fs[1 - k];
        let foe = px(f.cam, st.p, R + st.lift);
        let rim = R * ppu(f.cam, st.p, R + st.lift);
        if (3..=4).contains(&pose.mode) && self.yank(t).is_some() {
            // straight from the fighter to the enemy, shivering
            let me = px(f.cam, f.fs[k].p, 0.1);
            let d = dist(foe, me).max(1.0);
            let u = ((me.0 - foe.0) / d, (me.1 - foe.1) / d);
            let start = (foe.0 + u.0 * (rim - 6.0), foe.1 + u.1 * (rim - 6.0));
            let buzz = if self.taut(t).is_some() && f.f.is_multiple_of(2) {
                1.0
            } else {
                0.0
            };
            let at = |i: usize| {
                let p = lerp_p(start, me, i as f64 / n as f64);
                let b = if i == 0 || i == n { 0.0 } else { buzz };
                (p.0 - u.1 * b, p.1 + u.0 * b)
            };
            return Some(((0..n).map(|i| (at(i), at(i + 1))).collect(), pose.red));
        }
        let up = 0.08 + self.lifted(t);
        let mut near = {
            let far = px(f.cam, q[0], up);
            let d = dist(foe, far).max(1.0);
            let u = ((far.0 - foe.0) / d, (far.1 - foe.1) / d);
            (foe.0 + u.0 * (rim - 6.0), foe.1 + u.1 * (rim - 6.0))
        };
        let mut out = Vec::with_capacity(n);
        for &p in &q {
            let far = px(f.cam, p, up);
            out.push((near, far));
            near = far;
        }
        Some((out, pose.red))
    }

    /// Where a loose clip is at `t`, and which way it points on the picture: once the magnet pulls, it turns to it and
    /// crawls, a jerk at a time.
    pub(super) fn crawl(&self, l: &Loose, t: f64) -> (W2, f64) {
        let (q, th) = l.at(t);
        let Some(p) = self.pulls.iter().rev().find(|p| p.t0 <= t) else {
            return (q, th);
        };
        if p.clang.is_some_and(|c| l.t0 >= c || t > c + 2.0) {
            return (q, th);
        }
        let u = ((t - p.t0) / (p.t1 - p.t0)).clamp(0.0, 1.4);
        let to = [p.mag[0] - q[0], p.mag[1] - q[1]];
        let n = dmath::hypot(to[0], to[1]).max(1e-6);
        let jerk = (u * 5.0).floor() / 5.0 + 0.2 * ss(0.0, 0.5, (u * 5.0).fract());
        let far = 0.55 * jerk;
        let q = [q[0] + to[0] / n * far, q[1] + to[1] / n * far];
        // its heading on the picture
        let want = dmath::atan2(0.85 * (to[0] + to[1]), to[0] - to[1]);
        let turn = (want - th + PI).rem_euclid(TAU) - PI;
        let shiver = 0.08 * u * dmath::sin(t * 70.0 + l.id as f64);
        (q, th + turn * ss(0.0, 0.6, u) + shiver)
    }

    /// Where the chain's clips were just before `t`, and whether each is red: when something tears them off.
    pub(super) fn torn(&self, t: f64) -> Vec<(W2, bool)> {
        let Some((p, q)) = self.pose(t - 0.02) else {
            return Vec::new();
        };
        q.iter().enumerate().map(|(i, &q)| (q, p.red >> i & 1 != 0)).collect()
    }

    /// How high the chain is lifted by the magnet at `t`.
    fn lifted(&self, t: f64) -> f64 {
        self.pulls
            .iter()
            .rev()
            .find_map(|p| p.point.filter(|&a| a <= t && p.clang.is_none_or(|c| t < c)))
            .map_or(0.0, |a| 0.5 * ss(0.0, 0.25, t - a))
    }

    /// The enemy that runs on the spot: its skid marks, and the dust it throws back at the fighter.
    fn spot(&self, arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize, y: &Yank, q: f64) {
        let foe = f.fs[1 - k].p;
        let side = [-y.u[1], y.u[0]];
        for s in [-0.2, 0.2] {
            let p = |d: f64| {
                px(
                    f.cam,
                    [foe[0] - y.u[0] * d + side[0] * s, foe[1] - y.u[1] * d + side[1] * s],
                    0.01,
                )
            };
            line(arr, p(0.6), p(0.75 + 1.1 * q.min(1.0)), 2.4, INK, 0.5);
        }
        for i in 0..12u64 {
            // each puff on its own clock, thrown back and up
            let life = 0.3;
            let a = (f.t - y.t0 - 0.03 * i as f64).rem_euclid(life) / life;
            if f.t < y.t0 + 0.03 * i as f64 {
                continue;
            }
            let turn = ((f.t - y.t0 - 0.03 * i as f64) / life) as u64;
            let s = i * 31 + turn * 7;
            let d = 0.6 + 1.3 * a * (0.6 + 0.6 * rnd(s, 1));
            let w = 0.9 * (rnd(s, 2) - 0.5) * (1.0 + 1.2 * a);
            let c = px(
                f.cam,
                [foe[0] - y.u[0] * d + side[0] * w, foe[1] - y.u[1] * d + side[1] * w],
                0.1 + 0.8 * a * rnd(s, 3),
            );
            puff(
                arr,
                c,
                (4.0 + 4.0 * rnd(s, 4)) * (0.6 + 0.8 * a) * (1.0 - a * a),
                1.0 - 0.6 * a,
            );
        }
    }

    // -------------------------------------------------------------- among the balls

    /// The clip at the ball's front, where it is drawn (its middle in the ring), or `None` while there is none.
    /// `turned`: the magnet turns it this way, this far (0 to 1).
    pub(super) fn loaded(&self, f: &FrameCtx<'_>, k: usize, turned: Option<(W2, f64)>) -> Option<(W2, Clip)> {
        let t = f.t;
        let (pose, _) = self.pose(t)?;
        if !(pose.mode == 0 || pose.mode == 5) {
            return None;
        }
        let me = f.fs[k].p;
        let (mut th, mut out, mut size) = (pose.th, 0.0, 1.0);
        let mut red = false;
        if let Some((i, fl)) = self.flicks.iter().enumerate().rev().find(|(_, fl)| fl.t_aim <= t) {
            if t < fl.t_go {
                // drawn back, then let go
                out = -0.22 * ss(0.0, 0.8, (t - fl.t_aim) / (fl.t_go - fl.t_aim).max(1e-6));
                th = dmath::atan2(fl.u[1], fl.u[0]);
                red = fl.red;
            } else if t < fl.t_go + RELOAD {
                let u = (t - fl.t_go) / RELOAD;
                if u < 0.45 {
                    return None;
                }
                // the next one slides out from under it
                size = ss(0.45, 1.0, u);
                out = -0.5 * (1.0 - size);
                red = self.flicks.get(i + 1).is_some_and(|n| n.red);
            } else {
                red = self.flicks.get(i + 1).is_some_and(|n| n.red);
            }
        } else if let Some(first) = self.flicks.first() {
            red = first.red;
        }
        if let Some((to, u)) = turned {
            // the magnet has turned it round
            let want = dmath::atan2(to[1], to[0]);
            th += ((want - th + PI).rem_euclid(TAU) - PI) * u;
        }
        let d = dirv(th);
        let c = R + 0.52 + out;
        let at = [me[0] + d[0] * c, me[1] + d[1] * c];
        let (a, b) = (
            px(f.cam, [at[0] - 0.3 * d[0], at[1] - 0.3 * d[1]], 0.25),
            px(f.cam, [at[0] + 0.3 * d[0], at[1] + 0.3 * d[1]], 0.25),
        );
        let mut clip = Clip::new(lerp_p(a, b, 0.5), dmath::atan2(b.1 - a.1, b.0 - a.0), red);
        clip.len = CLIP_LEN * 0.9 * size.max(0.4);
        clip.wide = CLIP_WIDE * 0.95;
        Some((at, clip))
    }

    /// The clip that bites the enemy, over its rim.
    pub(super) fn bite(&self, arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize) {
        if let Some((links, reds)) = self.chain(f, k)
            && let Some(&(a, b)) = links.first()
        {
            let air = self.over(f.t).is_some();
            if air {
                for (i, &(a, b)) in links.iter().enumerate().skip(1).rev() {
                    self.link(arr, a, b, i, reds >> i & 1 != 0, f.t, false);
                }
            }
            self.link(arr, a, b, 0, reds & 1 != 0, f.t, !air);
        }
    }

    // -------------------------------------------------------------- over everything

    /// The stars and the words: a bite's, the stamp on the chain's end, the glint before the yank, the slam.
    pub(super) fn over_all(&self, arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize) {
        let t = f.t;
        for b in self.bites.iter().filter(|b| (0.0..BITE_LIFE).contains(&(t - b.t))) {
            let u = (t - b.t) / BITE_LIFE;
            let c = px(f.cam, b.at, 0.35);
            star(arr, c, 6.0, 15.0 + 3.0 * b.n as f64, 6, u, (b.t * 60.0) as u64, WHITE);
        }
        if let Some(&(ts, p)) = self.stomps.iter().rev().find(|s| (0.0..0.2).contains(&(t - s.0))) {
            let c = px(f.cam, p, 0.1);
            star(arr, c, 20.0, 40.0, 9, (t - ts) / 0.2, (ts * 60.0) as u64, WHITE);
        }
        // a hunted chain's end twinkles
        if let Some((links, _)) = self.chain(f, k)
            && links.len() >= NEED
            && self.pose(t).is_some_and(|(p, _)| p.mode == 0)
            && let Some(&(_, far)) = links.last()
        {
            let g = t.rem_euclid(0.5);
            if g < 0.2 {
                glint(arr, far, 8.0 * dmath::sin(PI * g / 0.2), 1.0);
            }
        }
        if let Some((y, _)) = self.taut(t)
            && let Some((links, _)) = self.chain(f, k)
        {
            // a glint runs along the tight chain, from the fighter to the enemy
            let u = 1.0 - (y.t1 - t) / GLINT;
            if (0.0..=1.0).contains(&u)
                && let (Some(a), Some(b)) = (links.last(), links.first())
            {
                glint(arr, lerp_p(a.1, b.0, u), 13.0, 1.0);
            }
        }
        if let Some((y, u)) = self.over(t) {
            self.trail(arr, f, k, y, u);
            // the snatch itself
            let c = px(f.cam, [f.fs[k].p[0] + y.u[0] * y.len, f.fs[k].p[1] + y.u[1] * y.len], R);
            let a = t - y.t1;
            if a < STAR_LIFE {
                star(arr, c, 16.0, 44.0, 9, a / STAR_LIFE, (y.t1 * 60.0) as u64, WHITE);
            }
        }
        if let Some(l) = self.yanks.iter().rev().find_map(|y| y.land.filter(|l| l.t <= t)) {
            let a = t - l.t;
            let c = px(f.cam, l.p, 0.2);
            if a < STAR_LIFE {
                let far = if l.n >= CAP { 66.0 } else { 54.0 };
                star(arr, c, 24.0, far, 12, a / STAR_LIFE, (l.t * 60.0) as u64, WHITE);
            }
        }
    }

    /// The slam's word under the enemy (the hit's numbers stand over it), over the ropes too. `ball`: where a ball is on
    /// the picture at a time.
    pub(super) fn words(&self, arr: &mut Img<f32>, f: &FrameCtx<'_>, ball: impl Fn(usize, f64) -> P2) {
        let Some(l) = self.yanks.iter().rev().find_map(|y| y.land.filter(|l| l.t <= f.t)) else {
            return;
        };
        let a = f.t - l.t;
        if a < WORD_LIFE && l.hurt {
            // it comes down big and settles, like something stamped on
            let c = px(f.cam, l.p, 0.0);
            let big = if a < 0.1 { lerp(1.7, 1.0, a / 0.1) } else { 1.0 };
            let gone = 1.0 - ss(0.8, 1.0, a / WORD_LIFE);
            let tilt = if (l.t * 7.0) as i64 % 2 == 0 { -0.1 } else { 0.09 };
            // under the enemy, or beside it, where that stays clear of both for as long as it stands there
            let spots = [
                (0.0, 42.0),
                (96.0, 6.0),
                (-96.0, 6.0),
                (62.0, 46.0),
                (-62.0, 46.0),
                (0.0, 74.0),
                (112.0, 40.0),
                (-112.0, 40.0),
            ]
            .map(|(x, y)| (c.0 + x, c.1 + y));
            let balls = [0.0, 0.2, 0.4, 0.6, 0.75].map(|d| [ball(0, l.t + d), ball(1, l.t + d)]);
            let at = clear_spot(&spots, (60.0, 14.0), balls.as_flattened());
            word(arr, "FILED!", at, 3, tilt, big, [[255.0, 92.0, 96.0], STAMP], gone);
        }
    }

    /// The lines the enemy leaves in the air on its way over.
    fn trail(&self, arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize, y: &Yank, u: f64) {
        let Some((t2, u2, down, _)) = y.go else { return };
        let me = f.fs[k].p;
        let secs = t2 - y.t1;
        for (j, off) in [-0.32, 0.0, 0.32].into_iter().enumerate() {
            let mut last: Option<P2> = None;
            let steps = 9;
            for i in 0..=steps {
                // from 0.16 s ago to a ball's radius behind it
                let ago = 0.05 + (0.13 + 0.03 * j as f64) * f64::from(i) / f64::from(steps);
                let v = u - ago / secs;
                if v < 0.0 {
                    break;
                }
                let (p, h) = over_at(me, y.u, y.len, u2, down, v);
                let c = px(f.cam, p, h + R + off);
                if let Some(b) = last {
                    let a = 0.8 * (1.0 - f64::from(i) / f64::from(steps + 1));
                    line(arr, b, c, 2.0, WHITE, a);
                }
                last = Some(c);
            }
        }
    }
}

impl Loose {
    /// Where it is at `t`, and which way it points on the picture.
    pub(super) fn at(&self, t: f64) -> (W2, f64) {
        let e = 1.0 - dmath::exp(-SLIDE * (t - self.t0).max(0.0));
        let q = [self.p[0] + self.v[0] * e / SLIDE, self.p[1] + self.v[1] * e / SLIDE];
        let s = self.id as u64;
        let spin = (1.5 + 2.0 * rnd(s, 1)) * if s.is_multiple_of(2) { PI } else { -PI };
        (q, TAU * rnd(s, 2) + spin * e)
    }
}
