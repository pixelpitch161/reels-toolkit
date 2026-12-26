//! The standard attack, NO PEEKING: it is spun round, staggers to where it thinks the piñata is, pokes about, winds up and
//! WHACKS. Whatever it finds is certain to be the piñata: the enemy, a corner post, the Dad, the ropes, or the floor.
//!
//! Here is what the bodies do ([`Act::ball`]) and what is on the floor and in the air; the blows themselves are in
//! `blows.rs`.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;

use super::act::{Act, Ball, Foe, Holder, IDLE, NO_PEEKING, Pose, Poses, Scene, was};
use super::blows::{self, BURST, Blow, FOUR, Hits, on_enemy};
use super::can::{On, Paper, Seen};
use super::gear::{Held, hop};
use super::kit::{P2, W2, dirv, lerp, lerp2, pop, spring, ss};
use super::marks;

/// How far the mallet's head reaches in the spin (ring units).
const REACH: f64 = 1.8;
/// Seconds the head falls (the engine's), and seconds of crouching before that at least.
const FALL: f64 = 0.1;
const CROUCH: f64 = 0.3;

/// A bar begins.
#[derive(Clone, Copy, Debug)]
struct Bar {
    /// 0 a spin, 1 tugs, 2 four mallets, 3 open eyes.
    kind: i64,
    t0: f64,
    way: f64,
    /// Where the mallet points when it begins.
    th: f64,
}

/// Where it means to hit: from when on, where, and when the head lands.
#[derive(Clone, Copy, Debug)]
struct Aim {
    t: f64,
    at: W2,
    lands: f64,
    locked: bool,
}

/// Somebody slides on a sweet.
#[derive(Clone, Copy, Debug)]
struct Slide {
    t: f64,
    own: bool,
    way: W2,
    until: f64,
}

/// The standard attack of one fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Standard {
    bars: Vec<Bar>,
    aims: Vec<Aim>,
    slides: Vec<Slide>,
    /// It has touched something with a poke: found!
    founds: Vec<f64>,
    feels: Vec<(f64, W2)>,
    tugs: Vec<(f64, i64, W2)>,
    /// It was hit in its spin, and spins on.
    wides: Vec<f64>,
    /// Something broke the bar off.
    offs: Vec<f64>,
    hits: Hits,
    flights: Flights,
    /// The enemy squashed from above: from, to.
    pressed: Vec<(f64, f64)>,
    beat: f64,
}

/// The enemy in the air: from, to, and which way it turns over.
#[derive(Clone, Debug, Default)]
pub(super) struct Flights(Vec<(f64, f64, f64)>);

impl Flights {
    pub(super) fn of(p: &PictureCtx, k: usize, poses: &Poses) -> Flights {
        let way = |(a, b): (f64, f64)| {
            let (p0, p1) = (was(p, 1 - k, a), was(p, 1 - k, a.max(b - 0.02).min(a + 0.3)));
            (a, b, right([p1[0] - p0[0], p1[1] - p0[1]]))
        };
        Flights(poses.spells(|f| f == Foe::Flies).into_iter().map(way).collect())
    }

    /// How far it has turned over at `t`, and how flat it is pressed.
    pub(super) fn at(&self, t: f64) -> (f64, f64) {
        let Some(&(from, to, way)) = last(&self.0, t, |x| x.0).filter(|x| t < x.1 + 0.3) else {
            return (0.0, 0.0);
        };
        let u = ((t - from) / (to - from).max(0.05)).clamp(0.0, 1.0);
        // once head over heels, fast at first
        let over = if to - from > 0.24 {
            1.0 - (1.0 - u) * (1.0 - u)
        } else {
            0.0
        };
        let press = if t < to {
            -0.13 * ss(0.05, 0.2, u) * (1.0 - ss(0.8, 1.0, u))
        } else {
            0.16 * spring(t - to, 4.5, 9.0)
        };
        (way * TAU * over, press)
    }
}

/// The last of `all` whose time is not after `t`.
pub(super) fn last<T>(all: &[T], t: f64, when: impl Fn(&T) -> f64) -> Option<&T> {
    let i = all.partition_point(|x| when(x) <= t + 1e-9);
    i.checked_sub(1).map(|i| &all[i])
}

/// The way `w` in the ring goes to the right (1) or to the left (-1) on the picture.
pub(super) fn right(w: W2) -> f64 {
    if w[0] - w[1] >= 0.0 { 1.0 } else { -1.0 }
}

impl Standard {
    /// When the blow that comes next lands, and how long it has been wound up for (0 to 1 when it falls). `None` when none
    /// is on its way.
    fn winding(&self, t: f64) -> Option<(f64, f64)> {
        let a = last(&self.aims, t, |a| a.t)?;
        if t >= a.lands || self.off_since(a.t, t) {
            return None;
        }
        let from = self
            .aims
            .iter()
            .find(|b| (b.lands - a.lands).abs() < 0.02)
            .map_or(a.t, |b| b.t)
            .min(a.lands - CROUCH);
        Some((a.lands, ss(from, a.lands - FALL, t)))
    }

    /// How big the little stars over its head are: from the end of the spin until it lifts the mallet.
    fn dizzy(&self, s: &Scene<'_>) -> f64 {
        if !matches!(s.pose.mode, IDLE | NO_PEEKING) || s.f.t >= s.p.t_hs || !s.seen(s.k) {
            return 0.0;
        }
        let bar = last(&self.bars, s.t, |b| b.t0).filter(|b| b.kind == 0 && !self.off_since(b.t0, s.t));
        bar.map_or(0.0, |b| {
            let u = (s.t - b.t0) / s.beat;
            pop(ss(0.85, 1.05, u)) * (1.0 - ss(2.0, 2.25, u))
        })
    }

    fn draw_dizzy(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let (c, r) = s.ball(s.k);
        super::your_turn::dizzy(on, c, 0.8 * r, self.dizzy(s), s.t);
    }

    /// Whether a bar was broken off after `from` and not after `t`.
    fn off_since(&self, from: f64, t: f64) -> bool {
        self.offs.iter().any(|&o| o > from && o <= t)
    }

    /// The Marimba's own body.
    fn own(&self, t: f64, pose: &Pose, q: Ball) -> Ball {
        let beat = self.beat.max(0.1);
        let mut b = q;
        // it breathes with the beat
        let mut press = 0.028 * dmath::cos(TAU * t / beat);
        if let Some(bar) = last(&self.bars, t + 0.14, |b| b.t0)
            && bar.kind == 0
            && !self.off_since(bar.t0, t)
        {
            let u = (t - bar.t0) / beat;
            if u < 0.0 {
                press += 0.16 * ss(-0.14 / beat, 0.0, u);
                b.turn -= 0.14 * bar.way * ss(-0.14 / beat, 0.0, u);
            } else if u < 1.0 {
                // the spin pulls it wide, and it leans into it
                press += lerp(0.16, 0.06, ss(0.0, 0.2, u));
                b.turn += bar.way * 0.17 * dmath::sin(3.0 * TAU * u);
                b.lift += 0.07 * hop((3.0 * u).fract());
            } else {
                // dizzy: it reels, less and less, in little steps
                let left = 1.0 - ss(1.0, 2.2, u);
                b.turn += 0.4 * dmath::sin(TAU * (u - 1.0) * 1.5) * left;
                b.lift += 0.09 * hop(((u - 1.0) * 3.0).fract()) * left;
                press += 0.07 * dmath::cos(TAU * (u - 1.0) * 3.0) * left;
            }
        }
        for t0 in self.wides.iter().filter(|t0| (0.0..0.6).contains(&(t - *t0))) {
            press += 0.2 * spring(t - t0, 4.0, 5.0);
        }
        if let Some(t0) = last(&self.founds, t, |t| *t) {
            // found! It hops for joy
            let age = t - t0;
            b.lift += 0.34 * hop((age - 0.05) / 0.25);
            press += 0.14 * ss(0.0, 0.05, age) * (1.0 - ss(0.05, 0.1, age)) - 0.12 * hop((age - 0.05) / 0.25)
                + if age > 0.3 {
                    0.12 * spring(age - 0.3, 5.0, 9.0)
                } else {
                    0.0
                };
        }
        if let Some((lands, w)) = self.winding(t) {
            let falls = ss(lands - FALL - 0.02, lands, t);
            // it crouches under the raised mallet and trembles; then all of it goes up and over
            press += lerp(0.2 * w, -0.24, falls);
            b.turn += 0.035 * w * (1.0 - falls) * dmath::sin(TAU * 11.0 * t);
            b.lift += 0.26 * hop(0.5 * falls);
        }
        if let Some(x) = last(&self.hits.whacks, t, |x| x.t) {
            let age = t - x.t;
            if !matches!(x.what, blows::BACKSWING | FOUR) {
                b.lift += 0.26 * hop(0.5 + age / 0.16);
                press += 0.24 * spring(age - 0.08, 4.5, 8.0);
            }
        }
        for &(t0, i, _) in self.tugs.iter().filter(|x| (-0.16..0.6).contains(&(t - x.0))) {
            let age = t - t0;
            // it leans back and pulls; the second time the head comes out and it falls over itself
            if age < 0.0 {
                press += 0.14 * ss(-0.16, 0.0, age);
            } else {
                press -= 0.26 * spring(age, 3.0, if i > 0 { 5.0 } else { 9.0 });
                b.turn -= 0.2 * spring(age, 2.0, 6.0) * if i > 0 { 2.0 } else { 1.0 };
            }
        }
        if let Some(&(t0, _)) = last(&self.feels, t, |x| x.0) {
            // where are they? It bends down and feels about, to one side and to the other
            let u = (t - t0) / (0.62 * beat);
            if u < 1.0 {
                let k = ss(0.0, 0.18, u) * (1.0 - ss(0.75, 1.0, u));
                press += 0.17 * k;
                b.turn += 0.36 * dmath::sin(TAU * 1.5 * u) * k;
            }
        }
        if let Some(x) = last(&self.slides, t, |x| x.t).filter(|x| x.own) {
            self.sliding(x, t, &mut b, &mut press);
        }
        if pose.mode == IDLE && self.winding(t).is_none() {
            b.turn += 0.05 * dmath::sin(PI * t / beat);
        }
        b.press(press)
    }

    /// Whoever slides leans back and paddles, and goes on nodding when it is over.
    fn sliding(&self, x: &Slide, t: f64, b: &mut Ball, press: &mut f64) {
        let age = t - x.t;
        let k = ss(0.0, 0.08, age) * (1.0 - ss(x.until - 0.05, x.until + 0.12, t));
        let lean = -right(x.way);
        b.turn += k * (0.5 * lean + 0.12 * dmath::sin(TAU * 7.0 * age));
        *press -= 0.1 * k;
        b.lift += 0.12 * hop(age / 0.16);
        if t > x.until {
            *press += 0.2 * spring(t - x.until, 4.0, 7.0);
        }
    }

    /// The enemy's body.
    fn enemy(&self, t: f64, pose: &Pose, q: Ball) -> Ball {
        let mut b = q;
        let mut press = self.hits.dent(t);
        let (turn, flat) = self.flights.at(t);
        b.turn += turn;
        press += flat;
        if let Some(&(from, to)) = last(&self.pressed, t, |x| x.0) {
            if t < to {
                // flat as a cake, and it quivers
                press += 0.72 * ss(from, from + 0.04, t) + 0.05 * dmath::sin(TAU * 8.0 * (t - from));
            } else {
                press += 0.72 * spring(t - to, 2.6, 6.0);
            }
        }
        if let Some(x) = last(&self.slides, t, |x| x.t).filter(|x| !x.own) {
            self.sliding(x, t, &mut b, &mut press);
        }
        if pose.foe == Foe::Flies {
            b.near = b.near.max(0.6);
        }
        b.press(press)
    }

    /// Where the head will land, as the shadow on the floor shows it; since when it is locked there.
    fn aim(&self, t: f64) -> Option<(W2, f64, f64, Option<f64>)> {
        let a = last(&self.aims, t, |a| a.t)?;
        if t > a.lands + 0.05 || self.off_since(a.t, t) {
            return None;
        }
        let same = |b: &&Aim| (b.lands - a.lands).abs() < 0.02;
        let first = self.aims.iter().find(same).map_or(a.t, |b| b.t);
        // it glides to every new guess
        let before = self.aims.iter().rev().filter(same).find(|b| b.t < a.t - 1e-9);
        let at = before.map_or(a.at, |b| lerp2(b.at, a.at, ss(0.0, 0.12, t - a.t)));
        Some((at, first, a.lands, a.locked.then_some(a.t)))
    }

    fn marks(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        let cam = s.cam();
        // (what was still to come does not come any more once the fight is over)
        let on_it = s.f.t < s.p.t_hs;
        if let Some(bar) = last(&self.bars, s.t + 0.12, |b| b.t0)
            && on_it
            && bar.kind == 0
            && s.t < bar.t0 + s.beat + 0.1
            && !self.off_since(bar.t0, s.t)
        {
            // how far it reaches: a dashed ring that turns with it
            let u = (s.t - bar.t0) / s.beat;
            let k = pop(ss(-0.12 / s.beat, 0.12, u)) * (1.0 - ss(0.9, 1.0 + 0.1 / s.beat, u));
            let wide = last(&self.wides, s.t, |t| *t).is_some_and(|t| *t >= bar.t0);
            let r = REACH * if wide { 1.35 } else { 1.0 };
            let th = bar.th + bar.way * 1.5 * TAU * u.clamp(0.0, 1.0);
            marks::dashes(on, cam, s.me, r * k, 14, 0.52 * k.min(1.0), 2.0, th, b'c');
        }
        if let Some((at, from, lands, locked)) = self.aim(s.t).filter(|_| on_it) {
            // its shadow: wide and pale as long as the head is high, small and dark when it falls
            let u = ss(from, lands, s.t);
            let come = pop(((s.t - from) / 0.16).clamp(0.0, 1.0));
            marks::shade(on, cam, at, lerp(0.95, 0.56, u) * come, lerp(0.3, 0.62, u));
            match locked {
                None => {
                    let r = lerp(0.98, 0.8, u) * come * (1.0 + 0.05 * dmath::sin(TAU * 3.0 * s.t));
                    marks::dashes(on, cam, at, r, 9, 0.55, 2.0, 2.4 * s.t, b'c');
                }
                Some(t1) => {
                    // locked: the ring snaps shut
                    let v = ((s.t - t1) / 0.14).clamp(0.0, 1.0);
                    let r = lerp(0.95, 0.66, pop(v)) - 0.06 * ss(lands - FALL, lands, s.t);
                    marks::dashes(on, cam, at, r, 9, lerp(0.55, 1.0, v), 3.0, 2.4 * t1, b'y');
                }
            }
        }
        self.hits.floor(s, on);
        for &(t0, i, at) in self.tugs.iter().filter(|x| (0.0..0.5).contains(&(s.t - x.0))) {
            let n = if i > 0 { 9 } else { 4 };
            marks::dust(on, cam, at, s.t - t0, 0.45, n, 0.6 + 0.4 * i as f64, 51 + i as u64);
        }
        for &(t0, at) in self.feels.iter().filter(|x| (0.0..1.2).contains(&(s.t - x.0))) {
            // it pats the floor to the left and to the right of itself
            for i in 0..3 {
                let t1 = t0 + 0.62 * s.beat * (0.17 + 0.33 * f64::from(i));
                let d = if i % 2 == 0 { 0.75 } else { -0.75 };
                let q = [at[0] + d * 0.7, at[1] - d * 0.7];
                marks::dust(on, cam, q, s.t - t1, 0.26, 3, 0.35, 61 + i as u64);
            }
        }
        if let Some(x) = last(&self.slides, s.t, |x| x.t).filter(|x| s.t < x.until + 0.25) {
            // it leaves a track
            let kk = if x.own { s.k } else { 1 - s.k };
            let to = s.was(kk, s.t.min(x.until));
            let from = s.was(kk, x.t);
            let gone = ss(x.until - 0.1, x.until + 0.25, s.t);
            let mut pts = Vec::new();
            for side in [-0.2, 0.2] {
                let off = [-x.way[1] * side, x.way[0] * side];
                for i in 0..60 {
                    let u = lerp(gone, 1.0, f64::from(i) / 59.0);
                    let q = lerp2(from, to, u);
                    let c = s.px([q[0] + off[0], q[1] + off[1]], 0.0);
                    pts.push((c.0.round() as i64, c.1.round() as i64));
                }
            }
            marks::trace(on, &mut pts, b'c');
        }
    }
}

/// What it draws, by number.
const STREAKS: u32 = 0;
const POSTS: u32 = 1;
const STARS: u32 = 2;
const HANDS: u32 = 3;
const PAPER: u32 = 4;
const TWANGS: u32 = 5;
const DIZZY: u32 = 6;

impl Act for Standard {
    fn read(&mut self, e: &Event) {
        self.hits.read(e);
        match e.kind.as_str() {
            "mb_bar" => self.bars.push(Bar {
                kind: e.i(4),
                t0: e.f(5),
                way: if e.f(7) < 0.0 { -1.0 } else { 1.0 },
                th: e.f(8),
            }),
            "mb_wind" | "mb_lock" => self.aims.push(Aim {
                t: e.t,
                at: [e.f(3), e.f(4)],
                lands: e.f(5),
                locked: e.kind == "mb_lock",
            }),
            "mb_poke" if e.i(6) != 0 => self.founds.push(e.t),
            "mb_slide" => self.slides.push(Slide {
                t: e.t,
                own: e.i(3) == 0,
                way: [e.f(6), e.f(7)],
                until: e.f(8),
            }),
            "mb_feel" => self.feels.push((e.t, [e.f(3), e.f(4)])),
            "mb_tug" => self.tugs.push((e.t, e.i(3), [e.f(4), e.f(5)])),
            "mb_wide" => self.wides.push(e.t),
            "mb_off" => self.offs.push(e.t),
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize, poses: &Poses) {
        self.beat = p.show.grid.beat;
        // (a bar is written when it is made, and may begin a little later)
        self.bars.sort_by(|a, b| a.t0.total_cmp(&b.t0));
        self.flights = Flights::of(p, k, poses);
        self.pressed = poses.spells(|f| f == Foe::Pancake);
        self.hits.finish();
    }

    fn ball(&self, _p: &PictureCtx, t: f64, own: bool, pose: &Pose, q: Ball) -> Option<Ball> {
        if !matches!(pose.mode, IDLE | NO_PEEKING) {
            return None;
        }
        Some(if own {
            self.own(t, pose, q)
        } else {
            self.enemy(t, pose, q)
        })
    }

    fn mallet(&self, s: &Scene<'_>, q: Held) -> Option<Option<Held>> {
        if !matches!(s.pose.mode, IDLE | NO_PEEKING) {
            return None;
        }
        if self.hits.four(s.t).is_some() {
            return Some(None);
        }
        let mut q = q;
        // pressed where it lands
        q.m.flat = 1.0 + self.hits.flat(s.t);
        // after a burst it is bigger, and shows it
        q.m.r *= self.hits.proud(s.t);
        if let Some((lands, w)) = self.winding(s.t).filter(|_| s.f.t < s.p.t_hs) {
            // it trembles up there; the wool drags behind when it falls
            let k = w * (1.0 - ss(lands - FALL, lands - 0.5 * FALL, s.t));
            let x = 1.6 * k * dmath::sin(TAU * 11.0 * s.t + 1.0);
            q.m.head.0 += x;
            let falls = ss(lands - FALL, lands - 0.4 * FALL, s.t);
            q.m.flat *= 1.0 - 0.14 * falls;
        }
        if s.pose.holder == Holder::Stuck
            && let Some(&(t0, _, _)) = self.tugs.iter().find(|x| (-0.16..0.5).contains(&(s.t - x.0)))
        {
            let age = s.t - t0;
            let pull = if age < 0.0 {
                0.3 * ss(-0.16, 0.0, age)
            } else {
                spring(age, 3.0, 7.0)
            };
            let d = (q.m.head.0 - q.m.hand.0, q.m.head.1 - q.m.hand.1);
            let l = dmath::hypot(d.0, d.1).max(1.0);
            q.m.hand = (q.m.hand.0 - 7.0 * pull * d.0 / l, q.m.hand.1 - 7.0 * pull * d.1 / l);
        }
        Some(Some(q))
    }

    fn floor(&self, s: &Scene<'_>, on: &mut dyn Paper) {
        self.marks(s, on);
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let foe = s.depth(1 - s.k);
        let mut out = Vec::new();
        if s.pose.foe == Foe::Flies || s.pose.foe == Foe::Slides {
            out.push((foe + 0.02, STREAKS));
        }
        if self.hits.star(s.t) {
            out.push((self.hits.star_depth(s), STARS));
        }
        if self.dizzy(s) > 0.0 {
            out.push((s.depth(s.k) - 0.04, DIZZY));
        }
        if self.hits.four(s.t).is_some() {
            out.push((foe.min(s.depth(s.k)) - 0.07, HANDS));
        }
        if self.hits.paper(s.t) {
            out.push((f64::MIN, PAPER));
        }
        if self.hits.boing(s.t) {
            out.push((self.hits.star_depth(s) + 0.001, POSTS));
            out.push((f64::MIN, TWANGS));
        }
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, fr: &mut Frame) {
        let foe = 1 - s.k;
        let mut on = On { fr, z: f64::MAX };
        match layer {
            STREAKS => {
                let (c, r) = s.ball(foe);
                marks::streaks(&mut on, c, r, s.speed(foe), 5, 7);
            }
            STARS => {
                on.z = self.hits.star_depth(s);
                self.hits.draw_stars(s, &mut on);
            }
            HANDS => {
                on.z = s.depth(foe).min(s.depth(s.k)) - 0.07;
                self.hits.draw_four(s, &mut on);
            }
            PAPER => self.hits.draw_paper(s, &mut on),
            POSTS => {
                on.z = self.hits.star_depth(s) + 0.001;
                self.hits.draw_boings(s, &mut on);
            }
            TWANGS => self.hits.draw_twangs(s, &mut on),
            DIZZY => {
                on.z = s.depth(s.k) - 0.04;
                self.draw_dizzy(s, &mut on);
            }
            _ => {}
        }
    }

    /// The last blow's paper comes down on the floor, and its dust settles.
    fn lasts(&self) -> f64 {
        3.4
    }

    fn front(&self, s: &Scene<'_>, on: &mut Seen<'_>) {
        on.z = self.hits.star_depth(s);
        self.hits.draw_stars(s, on);
        on.z = s.depth(0).min(s.depth(1)) - 0.07;
        self.hits.draw_four(s, on);
        on.z = s.depth(s.k) - 0.04;
        self.draw_dizzy(s, on);
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "mb_whack" => Some(match e.i(5) {
                BURST => 4.6,
                w if on_enemy(w) => 2.8,
                blows::ABOVE => 2.4,
                blows::POST => 2.4,
                blows::DAD => 1.6,
                blows::FLOOR => 1.7,
                blows::ROPE => 0.9,
                _ => 1.4,
            }),
            "mb_clip" => Some(0.8),
            "mb_pat" => Some(0.4),
            "mb_slam" => Some(2.2),
            "mb_tug" if e.i(3) > 0 => Some(0.6),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "mb_slam" => Some(1.1),
            "mb_whack" if e.i(5) == BURST => Some(0.9),
            _ => None,
        }
    }

    fn give(&self, side: usize, y: f64, t: f64, u: f64) -> f64 {
        self.hits.give(side, y, t, u)
    }
}

/// How far a whack's blow lies from the ball it hits, on the picture: a little toward the mallet.
pub(super) fn between(a: P2, b: P2, u: f64) -> P2 {
    (lerp(a.0, b.0, u), lerp(a.1, b.1, u))
}

/// Where a blow that came along `way` was struck from.
pub(super) fn toward(b: &Blow) -> W2 {
    let l = dmath::hypot(b.way[0], b.way[1]);
    if l < 1e-6 {
        dirv(0.0)
    } else {
        [b.way[0] / l, b.way[1] / l]
    }
}
