//! SMASH HIT on the picture: the next guitar over his head, its shadow, the blow, the guitar the enemy wears, what falls out of it, the
//! sling and the burst.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::act::{Act, Ball, Pose, Scene, floor_ang, turn};
use super::guitar::{Guitar, LEN, Lie, MID, PIECES, piece};
use super::kit::{
    CREAM, GREEN, Lay, OUT, P2, Stamp, W2, WHITE, YELLOW, arc, deep, dirv, lerp, lerp_p, line, mix, no, pointer, pop,
    puff, px, rnd, shadow, spring, sprite, ss, star, tag, word,
};

/// The price tags, by the engine's numbers.
const TAGS: [&str; 6] = ["$20", "$99", "$9,000", "NOT MINE", "MUSEUM", "$5"];
const GOLD: i64 = 2;
const MUSEUM: i64 = 4;
const TOY: i64 = 5;
/// What falls out, by the engine's numbers.
const THINGS: [&str; 8] = [
    "dust_bunny",
    "keys",
    "sock",
    "gnome",
    "toaster",
    "sandwich",
    "glasses",
    "plant",
];
const GNOME: usize = 3;
/// Beats before the blow its shadow shows; the blow's own swing; from the blow to the slam.
const SHADOW: f64 = 2.0;
/// Beats a thing lies about, and a guitar's pieces.
const LIES: f64 = 9.0;
/// It was not the pick: from when after the blow somebody shakes his head, and for how long (beats).
const NO: f64 = 1.1;
const NOING: f64 = 0.95;
/// How long the enemy points at it, with a broken string, and how often it jabs, a jab every so many beats.
const POINTS: f64 = 1.7;
const JABS: usize = 3;
const JAB: f64 = 0.5;

/// The swing's lock: where he leaps from and to, and the spot.
#[derive(Clone, Copy, Debug)]
struct Lock {
    t: f64,
    spot: W2,
    lob: bool,
}

#[derive(Clone, Copy, Debug)]
struct Blow {
    t: f64,
    at: W2,
    hit: bool,
    neck: f64,
}

/// One guitar, from the moment it comes out (or goes up again after a miss) until there is nothing left of it.
#[derive(Clone, Debug)]
struct Go {
    t0: f64,
    n: i64,
    tag: i64,
    long: bool,
    /// It has its price tag: until he has his pick again.
    priced: bool,
    misses: i64,
    t_hit: f64,
    lock: Option<Lock>,
    blow: Option<Blow>,
    /// What falls out: when, which, to, and whether it is the enemy who shakes its head.
    drop: Option<(f64, usize, W2, bool)>,
    strums: Vec<f64>,
    /// The enemy begins to point at the pick.
    points: Option<f64>,
    /// He slings it from then until he lets go.
    sling: Option<(f64, f64)>,
    burst: Option<(f64, W2, W2)>,
    off: Option<(f64, W2, i64)>,
    /// When the next one begins.
    next: f64,
}

impl Go {
    /// When the enemy stops wearing it.
    fn over(&self) -> f64 {
        self.burst
            .map(|b| b.0)
            .or(self.off.map(|o| o.0))
            .unwrap_or(if self.tag == TOY { self.next } else { f64::INFINITY })
            .min(self.next)
    }

    /// Whether the enemy wears it at `t`.
    fn worn(&self, t: f64) -> bool {
        self.blow.is_some_and(|b| b.hit && t >= b.t) && t < self.over()
    }

    /// Whether it is in his hands (or on its way down) at `t`.
    fn held(&self, t: f64) -> bool {
        t >= self.t0 && t < self.blow.map_or(f64::INFINITY, |b| b.t).min(self.over())
    }
}

/// What the picture knows of his standard attack.
#[derive(Clone, Debug, Default)]
pub(super) struct Smash {
    all: Vec<Go>,
    beat: f64,
    foe: V3,
    /// He has his pick again.
    found: bool,
}

impl Smash {
    fn last(&mut self) -> Option<&mut Go> {
        self.all.last_mut()
    }

    /// The one that is out at `t`.
    fn now(&self, t: f64) -> Option<&Go> {
        let i = self.all.partition_point(|g| g.t0 <= t + 1e-9);
        i.checked_sub(1).map(|i| &self.all[i])
    }

    /// Those of which something may still lie about.
    fn recent(&self, t: f64) -> impl Iterator<Item = (usize, &Go)> {
        let far = 60.0 * self.beat;
        self.all
            .iter()
            .enumerate()
            .filter(move |(_, g)| g.t0 <= t && t < g.next + far)
    }

    /// How straight he puts the pick on his head at `t`, 0 to 1: when he sees himself in the gold.
    pub(super) fn preens(&self, t: f64) -> f64 {
        self.now(t)
            .filter(|g| g.long && g.tag == GOLD && t < g.t_hit)
            .map_or(0.0, |g| {
                let b = (t - g.t0) / self.beat;
                ss(1.35, 1.6, b) * (1.0 - ss(3.6, 4.4, b))
            })
    }

    fn wood(&self, tag: i64) -> Guitar {
        Guitar::of(tag, self.foe)
    }

    /// How the guitar in his hands lies at `t`, and whether it is in front of him.
    fn lie(&self, s: &Scene<'_>, g: &Go) -> (Lie, bool) {
        let me = s.me_px();
        let k = s.size(s.me);
        let b = (s.t - g.t0) / s.beat;
        let side = if s.foe_px().0 >= me.0 { 1.0 } else { -1.0 };
        // over his head, neck down in his hands, leaning back a little from the enemy
        let lean = side * (0.16 + 0.05 * dmath::sin(PI * b));
        let mut ang = PI / 2.0 + lean;
        let grip = (me.0 - side * 3.0, me.1 - 4.0);
        let mut at = grip;
        let mut front = false;
        // it comes out from behind his back
        let mut out = pop((b / 0.55).clamp(0.0, 1.0));
        let mut size = lerp(0.55, 1.0, ss(0.0, 0.4, b));
        let mut u0 = LEN - 6.0;
        if g.misses > 0
            && let Some(was) = self.all.iter().rfind(|q| q.t0 < g.t0 - 1e-6).and_then(|q| q.blow)
        {
            // up again from where it bounced off the floor
            let u = ss(0.25, 0.9, b);
            let from = px(s.cam(), was.at, 0.35);
            let back = floor_ang(was.neck);
            let hop = 16.0 * dmath::sin(PI * (b / 0.3).clamp(0.0, 1.0));
            let l = Lie {
                at: lerp_p((from.0, from.1 - hop), grip, u),
                u0: lerp(MID, u0, u),
                ang: turn(back, ang, u) + 0.12 * spring(b * s.beat, 13.0, 7.0),
                k,
                sq: lerp(0.86, 1.0, u),
            };
            if u < 1.0 {
                return (l, true);
            }
            out = 1.0;
            size = 1.0;
        }
        if g.long && g.tag == GOLD {
            // he holds it before him first, head up, and sees somebody in it
            let look = ss(0.3, 0.7, b) * (1.0 - ss(2.9, 3.3, b));
            if look > 0.0 {
                let l = Lie {
                    at: (me.0 + side * 60.0 * k, me.1 - 2.0),
                    u0: MID,
                    ang: -PI / 2.0 + side * 0.1,
                    k: k * 1.06,
                    sq: 1.0,
                };
                return (
                    Lie {
                        at: lerp_p(grip, l.at, look),
                        u0: lerp(u0, MID, look),
                        ang: turn(ang, l.ang, look),
                        k: lerp(k * size, l.k, look),
                        sq: 1.0,
                    },
                    true,
                );
            }
        }
        if g.long && g.tag == MUSEUM {
            // he lowers it once more: it is very old
            let dip = ss(1.6, 2.1, b) * (1.0 - ss(2.7, 3.1, b));
            ang += side * 0.5 * dip;
            at.1 += 10.0 * dip;
        }
        u0 -= 40.0 * (1.0 - out);
        let mut l = Lie {
            at,
            u0,
            ang,
            k: k * size,
            sq: 1.0,
        };
        if let Some(q) = g.lock.filter(|q| s.t >= q.t) {
            // down
            let u = ((s.t - q.t) / (g.t_hit - q.t).max(1e-6)).clamp(0.0, 1.0);
            let w = u * u * (1.4 - 0.4 * u);
            front = true;
            let end = px(s.cam(), q.spot, R + 0.1);
            let hi = l.p(MID, 0.0);
            let to = floor_ang(dmath::atan2(s.me[1] - q.spot[1], s.me[0] - q.spot[0]));
            let whirl = if q.lob { side * 4.0 * PI } else { 0.0 };
            l = Lie {
                at: arc(hi, end, if q.lob { 34.0 } else { 10.0 }, w),
                u0: MID,
                ang: turn(ang, to, w) + whirl * w,
                k,
                sq: lerp(1.0, 0.86, w),
            };
        }
        (l, front)
    }

    /// How the guitar the enemy wears lies.
    fn on_foe(s: &Scene<'_>) -> Lie {
        let c = s.foe_px();
        Lie {
            at: (c.0, c.1 + 4.0),
            u0: MID,
            ang: floor_ang(s.pose.neck),
            k: s.size(s.foe),
            sq: 0.86,
        }
    }

    /// How the head is turned of who looks at what fell out: his (`own`) or the enemy's.
    fn shakes_head(&self, g: &Go, t: f64, own: bool) -> f64 {
        match (g.blow, g.drop) {
            (Some(b), Some((_, _, _, foe))) if own != foe => no(((t - b.t) / self.beat - NO) / NOING),
            _ => 0.0,
        }
    }

    /// How far the pick's gleam is (0 to 1): when it was not in this guitar either, and whenever the enemy points at it.
    pub(super) fn gleams(&self, t: f64) -> Option<f64> {
        let g = self.now(t)?;
        let since = |a: f64, len: f64| Some((t - a) / (len * self.beat)).filter(|u| (0.0..1.0).contains(u));
        if let Some(a) = g.points {
            return (0..JABS).find_map(|i| since(a + JAB * i as f64 * self.beat, JAB));
        }
        let b = g.blow.filter(|b| b.hit && g.drop.is_some())?;
        since(b.t + (NO + 0.7 * NOING) * self.beat, 0.8)
    }

    /// A broken string of the guitar the enemy wears gets up and points at the pick: there, there, there!
    fn point(&self, s: &Scene<'_>, g: &Go, arr: &mut Img<f32>) {
        let Some(a) = g.points else { return };
        let b = (s.t - a) / s.beat;
        // (when he slings it, the string lets go)
        let until = g.sling.map_or(POINTS, |q| ((q.0 - a) / s.beat + 0.2).min(POINTS));
        let there = ss(-0.4, -0.05, b) * (1.0 - ss(until - 0.25, until, b));
        let jab = (0..JABS)
            .map(|i| (b - JAB * i as f64) / JAB)
            .filter(|v| (0.0..1.0).contains(v))
            .map(|v| dmath::sin(PI * v.sqrt()))
            .sum();
        let (me, c) = (s.me_px(), s.foe_px());
        let pick = (me.0, me.1 - s.ball_r(s.me) - 8.0);
        let side = if c.0 >= pick.0 { 1.0 } else { -1.0 };
        pointer(
            arr,
            (c.0 + side * 4.0, c.1 - s.ball_r(s.foe) + 6.0),
            pick,
            side,
            there,
            jab,
        );
    }

    /// How far the worn guitar's strings swing.
    fn sounds(g: &Go, t: f64) -> f64 {
        let last = g.strums.iter().rfind(|q| **q <= t);
        let hit = g.blow.map_or(0.0, |b| 3.5 * spring(t - b.t, 16.0, 7.0));
        hit + last.map_or(0.0, |q| 4.5 * spring(t - q, 17.0, 6.0))
    }

    /// The pieces of a guitar, `age` seconds after it broke at `at` (ring frame), thrown along `u` with force `f`.
    #[allow(clippy::too_many_arguments)]
    fn pieces(
        &self,
        s: &Scene<'_>,
        g: &Go,
        i: usize,
        at: W2,
        u: W2,
        f: f64,
        age: f64,
    ) -> Option<(f64, P2, f64, f64, f64)> {
        let q = g.n as u64 * 97 + i as u64 * 13;
        let r = |n: u64| rnd(q, n);
        // off the ropes and up, then two bounces
        let v = [
            -u[0] * (0.7 + 1.3 * r(1)) * f + (r(2) - 0.5) * 2.6,
            -u[1] * (0.7 + 1.3 * r(1)) * f + (r(3) - 0.5) * 2.6,
        ];
        let up = 2.2 + 2.6 * r(4);
        const G: f64 = 11.0;
        let t1 = 2.0 * up / G + 0.08;
        let t2 = t1 * 0.45;
        let (h, go) = if age < t1 {
            (0.5 * (1.0 - age / t1) + up * age - 0.5 * G * age * age, age)
        } else if age < t1 + t2 {
            let a = age - t1;
            (0.45 * up * a - 0.5 * G * a * a, t1 + 0.5 * a)
        } else {
            (0.0, t1 + 0.5 * t2)
        };
        let lim = bf_picture::scene::A - 0.25;
        let w = [
            (at[0] + v[0] * go).clamp(-lim, lim),
            (at[1] + v[1] * go).clamp(-lim, lim),
        ];
        let fade = 1.0 - ss(LIES - 1.5, LIES, age / s.beat);
        if fade <= 0.0 {
            return None;
        }
        let th = 6.0 * r(5) + (4.0 + 7.0 * r(6)) * go * if r(7) < 0.5 { -1.0 } else { 1.0 };
        let c = px(s.cam(), w, 0.12 + h.max(0.0));
        Some((deep(s.cam(), w, 0.0), c, th, h.max(0.0), fade))
    }

    /// Where and how it broke, if it has.
    fn broke(g: &Go) -> Option<(f64, W2, W2, f64)> {
        if g.tag == TOY {
            return None;
        }
        g.burst
            .map(|(t, at, u)| (t, at, u, if u == [0.0, 0.0] { 0.0 } else { 1.3 }))
            .or(g.off.filter(|o| o.2 > 0).map(|(t, at, _)| (t, at, [0.0, 0.0], 0.0)))
    }
}

/// The layers of a guitar: `n * 32` and one of these, or a piece's number.
const WORN: u32 = 8;
const HELD: u32 = 9;
const SHADE: u32 = 10;
const THING: u32 = 11;
const HAT: u32 = 12;

impl Act for Smash {
    fn read(&mut self, e: &Event) {
        let v = |i: usize| [e.f(i), e.f(i + 1)];
        match e.kind.as_str() {
            "ag_guitar" => {
                if let Some(g) = self.last() {
                    g.next = e.t;
                }
                self.all.push(Go {
                    t0: e.t,
                    n: e.i(3),
                    tag: e.i(4).clamp(0, 5),
                    t_hit: e.f(5),
                    long: e.i(6) != 0,
                    priced: !self.found,
                    misses: e.i(8),
                    lock: None,
                    blow: None,
                    drop: None,
                    strums: Vec::new(),
                    points: None,
                    sling: None,
                    burst: None,
                    off: None,
                    next: f64::INFINITY,
                });
            }
            "agl_strum" => self.found = true,
            "ag_wait" => {
                if let Some(g) = self.last() {
                    g.t_hit = e.f(3);
                }
            }
            "ag_lock" => {
                let q = Lock {
                    t: e.t,
                    spot: v(7),
                    lob: e.i(10) != 0,
                };
                if let Some(g) = self.last() {
                    g.t_hit = e.f(9);
                    g.lock = Some(q);
                }
            }
            "ag_smash" => {
                let b = Blow {
                    t: e.t,
                    at: v(4),
                    hit: e.i(6) != 0,
                    neck: e.f(8),
                };
                if let Some(g) = self.last() {
                    g.blow = Some(b);
                }
            }
            "ag_drop" => {
                if let (Ok(what), at, who) = (usize::try_from(e.i(3)), v(6), e.i(8) != 0)
                    && let Some(g) = self.last()
                {
                    g.drop = Some((e.t, what.min(THINGS.len() - 1), at, who));
                }
            }
            "ag_strum" => {
                if let Some(g) = self.last() {
                    g.strums.push(e.t);
                }
            }
            "ag_say" => {
                if let Some(g) = self.last() {
                    g.points = Some(e.t);
                }
            }
            "ag_sling" => {
                let q = (e.t, e.f(7));
                if let Some(g) = self.last() {
                    g.sling = Some(q);
                }
            }
            "ag_burst" => {
                let q = (e.t, v(3), v(5));
                if let Some(g) = self.last() {
                    g.burst = Some(q);
                }
            }
            "ag_off" => {
                let q = (e.t, v(3), e.i(5));
                if let Some(g) = self.last() {
                    g.off = Some(q);
                }
            }
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.beat = p.show.grid.beat;
        self.foe = p.col[1 - k];
        // the last one does not outlive the fight: it goes to pieces with whoever is beaten, or he puts it away
        let t = p.fx_clock(p.t_hs);
        let lost = k == p.lose;
        if let Some(g) = self.all.last_mut().filter(|g| g.over() > t) {
            if g.worn(t) {
                g.burst = Some((t, p.p_ko[1 - k], [0.0, 0.0]));
            } else if g.held(t) && lost {
                g.burst = Some((t, p.p_ko[k], [0.0, 0.0]));
            }
            g.next = g.next.min(t);
        }
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose) -> Option<Ball> {
        let g = self.now(t)?;
        if own {
            if g.held(t)
                && let Some(q) = g.lock.filter(|q| t >= q.t)
            {
                // he stretches into the blow
                let u = ((t - q.t) / (g.t_hit - q.t).max(1e-6)).clamp(0.0, 1.0);
                return Some(
                    Ball::up(pose.me_z).squash(1.0 - 0.1 * dmath::sin(PI * u), 1.0 + 0.12 * dmath::sin(PI * u)),
                );
            }
            if let Some(&q) = g.strums.iter().rfind(|q| **q <= t)
                && t - q < 0.3
            {
                let w = spring(t - q, 4.0, 12.0);
                return Some(Ball::up(pose.me_z).squash(1.0 + 0.09 * w, 1.0 - 0.1 * w));
            }
            let way = self.shakes_head(g, t, true);
            return (way != 0.0).then(|| Ball::up(pose.me_z).head(way));
        }
        if !g.worn(t) {
            return None;
        }
        let mut b = Ball::up(pose.foe_z);
        if let Some(q) = g.blow {
            let w = spring(t - q.t, 5.0, 11.0);
            b = b.squash(1.0 + 0.1 * w, 1.0 - 0.14 * w);
        }
        Some(b.head(self.shakes_head(g, t, false)))
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut out = Vec::new();
        for (i, g) in self.recent(s.t) {
            let id = i as u32 * 32;
            if g.held(s.t) {
                let (_, front) = self.lie(s, g);
                let d = deep(s.cam(), s.me, R);
                out.push((if front { f64::MIN } else { d + 0.03 }, id + HELD));
                if (g.t_hit - s.t) / s.beat < SHADOW {
                    out.push((f64::MAX, id + SHADE));
                }
            }
            if g.worn(s.t) {
                let near = if s.foe_z > 0.02 { 0.6 } else { 0.0 };
                // (a ball that is over everything is painted where it would be on the floor)
                out.push((
                    deep(s.cam(), s.foe, R) - near + 0.02,
                    id + if g.tag == TOY { HAT } else { WORN },
                ));
            }
            if let Some((t, _, at, _)) = g.drop
                && s.t >= t
            {
                out.push((deep(s.cam(), at, 0.2), id + THING));
            }
            if let Some((t, at, u, f)) = Self::broke(g)
                && s.t >= t
            {
                for j in 0..PIECES {
                    if let Some((d, ..)) = self.pieces(s, g, j, at, u, f, s.t - t) {
                        out.push((d, id + j as u32));
                    }
                }
            }
        }
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        let Some(g) = self.all.get(layer as usize / 32) else {
            return;
        };
        let wood = self.wood(g.tag);
        match layer % 32 {
            HELD => self.held(s, g, &wood, arr),
            SHADE => {
                let left = (g.t_hit - s.t) / s.beat;
                let near = 1.0 - (left / SHADOW).clamp(0.0, 1.0);
                let at = g.lock.map_or(s.pose.spot, |q| q.spot);
                let c = px(s.cam(), at, 0.0);
                let to = floor_ang(dmath::atan2(s.me[1] - at[1], s.me[0] - at[0]));
                let k = s.size(at) * (0.62 + 0.38 * near) * if g.tag == TOY { 0.32 } else { 1.0 };
                let l = Lie {
                    at: c,
                    u0: MID,
                    ang: to,
                    k,
                    sq: 0.86,
                };
                let (st, m) = Guitar::shape(&l);
                let locked = g.lock.is_some_and(|q| s.t >= q.t);
                let blink = if left < 1.0 && ((s.t * 14.0) as i64) % 2 == 0 || locked {
                    1.0
                } else {
                    0.7
                };
                Stamp::shadow_of(
                    &m,
                    &st,
                    arr,
                    lerp(0.8, 0.5, near),
                    Some((CREAM, blink * ss(0.0, 0.15, near))),
                );
            }
            WORN => {
                let l = Self::on_foe(s);
                let c = px(s.cam(), s.foe, 0.0);
                if s.foe_z < 1.2 {
                    let d = dirv(l.ang);
                    shadow(
                        arr,
                        (c.0 + 20.0 * d[0], c.1 + 16.0 * d[1] + 3.0),
                        58.0 * l.k,
                        26.0 * l.k,
                        0.34,
                    );
                }
                let (back, _) = wood.worn(&l, s.ball_r(s.foe), Self::sounds(g, s.t), g.n as u64 * 7);
                back.lay(arr, 1.0);
                wood.curls(arr, &l, 0.5 * dmath::sin(5.0 * s.t) + 0.12 * Self::sounds(g, s.t));
            }
            THING => {
                let Some((t, what, to, _)) = g.drop else { return };
                self.thing(s, arr, t, what, to);
            }
            HAT => {}
            j => {
                let Some((t, at, u, f)) = Self::broke(g) else { return };
                if let Some((_, c, th, h, a)) = self.pieces(s, g, j as usize, at, u, f, s.t - t) {
                    if a < 0.999 && rnd(j as u64 + g.n as u64, 3) > a {
                        return;
                    }
                    let k = s.size(at);
                    shadow(arr, (c.0, c.1 + 3.0 + 22.0 * h), 10.0 * k, 4.0 * k, 0.35);
                    piece(arr, &wood, j as usize, c, th, k);
                }
            }
        }
    }

    fn tops(&self, t: f64) -> bool {
        self.now(t).is_some()
    }

    fn top(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let Some(g) = self.now(s.t) else { return };
        let wood = self.wood(g.tag);
        let k = s.size(s.me);
        if g.held(s.t) {
            self.price(s, g, arr);
        }
        if g.worn(s.t) {
            if g.tag == TOY {
                self.hat(s, g, arr);
            } else {
                let l = Self::on_foe(s);
                let shake = Self::sounds(g, s.t);
                let (_, front) = wood.worn(&l, s.ball_r(s.foe), shake, g.n as u64 * 7);
                front.lay(arr, 1.0);
                let head = l.p(LEN - 4.0, 0.0);
                if g.priced && s.t < g.sling.map_or(f64::INFINITY, |q| q.0) {
                    let price = TAGS[g.tag as usize];
                    tag(arr, price, head, 0.35 * dmath::sin(6.0 * s.t), 1.0);
                }
                for &q in g.strums.iter().filter(|q| (0.0..0.32).contains(&(s.t - **q))) {
                    let u = (s.t - q) / 0.32;
                    let c = l.p(72.0, 0.0);
                    for j in 0..3 {
                        let r = (12.0 + 9.0 * f64::from(j)) * (0.7 + 0.9 * u);
                        for side in [-1.0, 1.0] {
                            let base = l.ang + side * PI / 2.0;
                            let mut was: Option<P2> = None;
                            for i in -4..=4 {
                                let a = base + 0.13 * f64::from(i);
                                let q = (c.0 + r * dmath::cos(a), c.1 + 0.86 * r * dmath::sin(a));
                                if let Some(p) = was {
                                    line(arr, p, q, 3.6, OUT, 0.55 * (1.0 - u));
                                    line(arr, p, q, 1.8, CREAM, 1.0 - u);
                                }
                                was = Some(q);
                            }
                        }
                    }
                }
                if let Some((a, b)) = g.sling
                    && (a..b).contains(&s.t)
                {
                    // the wind of it
                    let me = s.me_px();
                    let foe = s.foe_px();
                    let dir = turn(0.0, dmath::atan2(foe.1 - me.1, foe.0 - me.0), 1.0);
                    let was = s.p.run.p(s.p.sim_i(s.t - 0.03), 1 - s.k);
                    let wp = px(s.cam(), was, R);
                    let back = turn(dir, dmath::atan2(wp.1 - me.1, wp.0 - me.0), 1.0);
                    let sg = if back - dir >= 0.0 { 1.0 } else { -1.0 };
                    let r = super::kit::dist(me, foe);
                    for j in 0..3 {
                        let rr = r + 12.0 * f64::from(j - 1);
                        for i in 3..12 {
                            let a = dir + sg * 0.09 * f64::from(i);
                            let p = |a: f64| (me.0 + rr * dmath::cos(a), me.1 + rr * dmath::sin(a) * 0.95);
                            line(
                                arr,
                                p(a),
                                p(a + sg * 0.09),
                                2.0,
                                WHITE,
                                0.55 * (1.0 - f64::from(i) / 12.0),
                            );
                        }
                    }
                }
            }
        }
        if let Some(b) = g.blow {
            let age = s.t - b.t;
            let c = px(s.cam(), b.at, R);
            if b.hit && (0.0..0.28).contains(&age) {
                let u = age / 0.28;
                let n = if g.tag == TOY { 5 } else { 9 };
                let far = if g.tag == TOY { 40.0 } else { 78.0 };
                star(arr, c, 34.0 * k, far * k, n, u, g.n as u64 * 31, [255.0, 244.0, 200.0]);
            }
        }
        self.point(s, g, arr);
        // what bounced: the word, below the spot
        let was = self.all.iter().rfind(|q| q.t0 < g.t0 - 1e-6);
        for q in was.into_iter().chain([g]) {
            let Some(b) = q.blow else { continue };
            let age = s.t - b.t;
            if !(0.0..0.75).contains(&age) {
                continue;
            }
            let c = px(s.cam(), b.at, 0.0);
            let kk = pop(age / 0.16) * 2.0;
            let a = 1.0 - ss(0.6, 0.75, age);
            if !b.hit {
                let wob = 3.0 * spring(age, 9.0, 5.0);
                word(arr, "BOING", (c.0, c.1 + 30.0 + wob), kk, kk, YELLOW, a);
            } else if q.tag == TOY {
                word(arr, "TINK", (c.0, c.1 + 34.0), kk, kk, GREEN, a);
            }
        }
    }

    fn lasts(&self) -> f64 {
        2.5
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "ag_smash" => Some(if e.i(6) != 0 && e.i(3) != TOY { 5.0 } else { 0.0 }),
            "ag_burst" => Some(3.0),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "ag_burst").then_some(1.0)
    }
}

impl Smash {
    /// The guitar in his hands, with its price.
    fn held(&self, s: &Scene<'_>, g: &Go, wood: &Guitar, arr: &mut Img<f32>) {
        let (l, front) = self.lie(s, g);
        let b = (s.t - g.t0) / s.beat;
        if g.tag == TOY {
            // the plastic one is hardly bigger than the pick
            let me = s.me_px();
            let c = (me.0 - 4.0, me.1 - s.ball_r(s.me) - 34.0);
            sprite("toy_guitar").draw(
                arr,
                if front {
                    lerp_p(c, l.at, ss(0.0, 0.2, s.t - g.lock.map_or(s.t, |q| q.t)))
                } else {
                    c
                },
                &Lay {
                    k: (1.4 * l.k, 1.4 * l.k),
                    th: l.ang,
                    ..Lay::default()
                },
            );
        } else {
            let quiver = if g.misses > 0 {
                4.0 * spring(b * s.beat, 15.0, 5.0)
            } else {
                0.0
            };
            wood.whole(&l, if l.sq < 0.95 { (8.0 * l.k) as usize } else { 3 }, quiver)
                .lay(arr, 1.0);
            if g.long && g.tag == GOLD && (0.6..3.0).contains(&b) {
                // himself, in gold: the ring, the glass and something red on top
                let c = l.p(MID, 0.0);
                let a = 0.8 * ss(0.6, 0.9, b) * (1.0 - ss(2.8, 3.0, b));
                let r = 21.0 * l.k;
                super::kit::round(c, r, r, |x, y, d| {
                    let col = if d > 0.68 {
                        s.p.col[s.k]
                    } else {
                        mix([206.0, 214.0, 196.0], [255.0, 226.0, 120.0], 0.35)
                    };
                    super::kit::put(arr, x, y, col, a);
                });
                let th = -0.28 * (1.0 - self.preens(s.t));
                sprite("pick_up").draw(
                    arr,
                    (c.0 - 5.0 * (1.0 - self.preens(s.t)), c.1 - r - 3.0),
                    &Lay {
                        k: (0.75 * l.k, 0.75 * l.k),
                        th,
                        a,
                        ..Lay::default()
                    },
                );
                for (o, w) in [(-9.0, 3.0), (-2.0, 1.5)] {
                    line(
                        arr,
                        l.p(MID + 30.0 + o, -30.0),
                        l.p(MID - 30.0 + o, 26.0),
                        w,
                        WHITE,
                        0.5 * a,
                    );
                }
            }
        }
    }

    /// The price, as it comes out and until it comes down.
    fn price(&self, s: &Scene<'_>, g: &Go, arr: &mut Img<f32>) {
        let (l, front) = self.lie(s, g);
        let b = (s.t - g.t0) / s.beat;
        let show = if g.long && g.tag == GOLD { b < 2.9 } else { !front };
        if !g.priced || g.misses > 0 || b < 0.25 || !show {
            return;
        }
        let swing = 0.6 * spring((b - 0.25) * s.beat, 1.6, 1.3) + 0.08 * dmath::sin(4.0 * s.t);
        let side = if dmath::cos(l.ang) > 0.0 { -1.0 } else { 1.0 };
        let from = if g.tag == TOY {
            (l.at.0 + 26.0, l.at.1 - 62.0)
        } else {
            l.p(30.0, side * 38.0)
        };
        tag(
            arr,
            TAGS[g.tag as usize],
            from,
            swing,
            2.0 * pop(((b - 0.25) / 0.4).clamp(0.0, 1.0)).max(0.5),
        );
    }

    /// The toy sits on the enemy like a hat.
    fn hat(&self, s: &Scene<'_>, g: &Go, arr: &mut Img<f32>) {
        let c = s.foe_px();
        let r = s.ball_r(s.foe);
        let t0 = g.blow.map_or(s.t, |b| b.t);
        let age = s.t - t0;
        let left = g.next.min(t0 + 3.0 * s.beat) - s.t;
        let wob = 0.25 * spring(age, 6.0, 4.0) + 0.05 * dmath::sin(7.0 * s.t);
        // it slips off by itself
        let fall = ss(0.25, 0.0, left);
        let at = (c.0 + 26.0 * fall, c.1 - r - 2.0 + 60.0 * fall * fall);
        sprite("toy_guitar").draw(
            arr,
            at,
            &Lay {
                th: -0.12 + wob + 2.2 * fall,
                a: 1.0 - fall * fall,
                ..Lay::default()
            },
        );
    }

    /// Something out of a guitar: out, up, a bounce, and there it lies.
    fn thing(&self, s: &Scene<'_>, arr: &mut Img<f32>, t: f64, what: usize, to: W2) {
        let age = s.t - t;
        let b = age / s.beat;
        // the gnome is on nobody's side, and stays to the end
        let life = if what == GNOME { f64::INFINITY } else { LIES + 4.0 };
        if b > life {
            return;
        }
        let from = s.p.run.p(s.p.sim_i(t), 1 - s.k);
        let fly = 0.9;
        let u = (b / fly).clamp(0.0, 1.0);
        let q = [lerp(from[0], to[0], u), lerp(from[1], to[1], u)];
        let hop = if u < 1.0 {
            2.0 * dmath::sin(PI * u)
        } else {
            let v = (b - fly) / 0.4;
            if v < 1.0 { 0.35 * dmath::sin(PI * v) } else { 0.0 }
        };
        let sp = sprite(THINGS[what]);
        let gone = if life.is_finite() {
            1.0 - ss(life - 1.0, life, b)
        } else {
            1.0
        };
        let foot = px(s.cam(), q, 0.0);
        let c = px(s.cam(), q, hop);
        let th = if u < 1.0 {
            4.0 * PI * u * if rnd(what as u64, 1) < 0.5 { 1.0 } else { -1.0 }
        } else {
            0.0
        };
        shadow(arr, (foot.0, foot.1 + 1.0), sp.w as f64 * 0.42, 4.0, 0.4 * gone);
        // the bunny breathes
        let puffed = if what == 0 {
            1.0 + 0.05 * dmath::sin(6.0 * s.t)
        } else {
            1.0
        };
        let k = ss(0.0, 0.15, u).max(0.4);
        sp.draw(
            arr,
            (c.0, c.1 - 0.5 * sp.h as f64 * puffed + 2.0),
            &Lay {
                k: (k, k * puffed),
                th,
                a: gone,
                left: to[0] - to[1] > 0.0,
                ..Lay::default()
            },
        );
        if what == 0 && (fly..fly + 0.6).contains(&b) {
            let v = (b - fly) / 0.6;
            for i in 0..5 {
                let a = PI * (1.0 + f64::from(i) / 4.0);
                puff(
                    arr,
                    (
                        foot.0 + 20.0 * v * dmath::cos(a) * 1.3,
                        foot.1 - 3.0 + 8.0 * v * dmath::sin(a),
                    ),
                    3.5 * (1.0 - v),
                    [196.0, 200.0, 214.0],
                    0.9,
                );
            }
        }
    }

    /// How far down his hand is in a stroke at `t`, 0 to 1.
    pub(super) fn stroke(&self, t: f64) -> f64 {
        self.now(t)
            .and_then(|g| g.strums.iter().rfind(|q| **q <= t))
            .map_or(0.0, |q| 1.0 - ss(0.0, 0.25, t - q))
    }
}
