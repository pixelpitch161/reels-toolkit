//! MAGIC BELLS (`bf_sim::brain::glockenspiel::bells`) in the picture. A little frame with three bells comes up out of the
//! floor; its stick strikes them. With each of the first two a crimson shoe slaps down beside the enemy, with the third they
//! clamp shut under it and lift it off the floor. Then the shoes dance, and the enemy with them: they leap from foot to foot, a
//! stamp a beat, hotter each time, and burn their prints into the canvas. The Glockenspiel leaps along up the screen and
//! conducts with its stick. On the rope they teeter; the enemy tips off; the empty shoes stride up to it and kick it away, click
//! their heels and leap out of the picture.
//!
//! Everything is worked out from the events for the time that is asked, in beats from the first bell. The shapes are in
//! [`super::bells_art`] and [`super::bells_marks`], the motion in [`super::bells_dance`] and, of the kick, [`super::bells_kick`].

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::bold::light;
use bf_picture::camera::{Cam, V3};
use bf_picture::lighting::Lights;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{POST, R_BALL as R};

use super::bells_art::{GROW, HALF, LONG, Print, Rack, Shoe, flames, wisp};
use super::bells_dance::{
    ACROSS, ALONE, BALL, BELL, Dance, EDGE, FALL, FLIGHT_RATE, FRONT, KICK, LEAVE, Place, ROPE, Route, STAYS, TIP, UP,
    bump, keys, rows,
};
use super::bells_kick::{AWAY, CLICK, FLIES, HOLD, IN_AIR, Kick, PLANT, WOUND, kicked, turned};
use super::bells_marks::{HOT, burst, scuff, stamp, star, streaks, strokes, sweat, sweep};
use super::scene::{Scene, StickAt};
use super::steel::{
    self, D, P2, Pen, U, W2, add, brightness, cast, dot, floor_colour, lit, mix, mul, norm, on_screen, ramp, rnd, ss,
    sub, ud, unit, world,
};

/// Steam off a print: how long, and how high, in pixels.
const STEAM: f64 = 0.62;
const STEAM_HIGH: f64 = 26.0;

/// How long the strokes and sparks off a stamp show, in seconds.
const MARKS: f64 = 0.34;

/// The burning prints' light. (The hot soles' is [`HOT`].)
const RED: V3 = [236.0, 40.0, 66.0];

const WEARS: f64 = 1.0;
/// How long the scuffed canvas stays, in beats, and how long it takes to go, in seconds.
const SCUFFED: f64 = 2.2;
const UNSCUFFS: f64 = 0.5;
/// How much deeper than the balls it lies: under every bar that stands on it.
const UNDER: f64 = 3.0;
/// Smoke off the hot soles: the beats between which it comes, a wisp every so many seconds from each, and how long one lasts.
const SMOKES: (f64, f64) = (4.0, 7.3);
const PUFFS: f64 = 0.075;
const SMOKE: f64 = 0.5;
/// The beats at which sweat flies off the enemy, and how many drops.
const SWEATS: [(f64, u64); 5] = [(4.02, 4), (5.02, 7), (6.05, 6), (6.32, 5), (6.6, 6)];

/// Every MAGIC BELLS of a fight, read off its events.
#[derive(Clone, Debug, Default)]
pub(super) struct Bells {
    dances: Vec<Dance>,
    /// The enemy's side.
    foe: usize,
}

/// What it draws among the balls.
const SHOE: u32 = 0;
const RACK: u32 = 2;
const SPARKS: u32 = 3;
const STRUCK: u32 = 4;
const SCUFF: u32 = 5;
const SMOKY: u32 = 6;
const SMOKY_TOO: u32 = 7;
const SWEAT: u32 = 8;
const PRINTS: u32 = 10;
const WISPS: u32 = 20;
/// Numbers to each dance.
const EACH: u32 = 40;

impl Bells {
    /// The events of fighter `k`.
    pub fn read(p: &PictureCtx, k: usize) -> Bells {
        let mut dances: Vec<Dance> = Vec::new();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            if e.kind == "gm_start" {
                dances.push(Dance::start(e, p.t_ko));
                continue;
            }
            let Some(d) = dances.last_mut().filter(|d| d.end >= p.t_ko || e.t <= d.end) else {
                continue;
            };
            match e.kind.as_str() {
                "gm_clamp" => {
                    let foe = std::array::from_fn(|i| [e.f(4 + 2 * i), e.f(5 + 2 * i)]);
                    d.route = Some(Route {
                        foe,
                        out: [e.f(16), e.f(17)],
                        fall: [e.f(18), e.f(19)],
                        watch: [e.f(34), e.f(35)],
                        rows: rows(&foe),
                    });
                }
                "gm_step" => d.stamps.push((e.t, [e.f(4), e.f(5)])),
                "gm_kick" => {
                    let at = |i: usize| p.run.p(p.sim_i((e.t + i as f64 / FLIGHT_RATE).min(p.t_ko)), 1 - k);
                    d.kicked = true;
                    d.flight = (0..=(FLIES * FLIGHT_RATE) as usize)
                        .map(|i| sub(at(i), at(0)))
                        .collect();
                }
                "gm_end" | "gm_break" => d.end = d.end.min(e.t),
                _ => {}
            }
        }
        Bells { dances, foe: 1 - k }
    }

    /// The one that has hold of the balls at `t`.
    fn now(&self, t: f64) -> Option<&Dance> {
        self.dances.iter().find(|d| d.holds(t))
    }

    /// Those of which there is something to see at `t`.
    fn seen(&self, t: f64) -> impl Iterator<Item = (usize, &Dance)> {
        self.dances
            .iter()
            .enumerate()
            .filter(move |(_, d)| d.t0 - 0.35 <= t && t < d.gone())
    }

    /// What there is of dance `d` behind the balls and on the floor besides its prints, numbered from `no`.
    fn behind(&self, f: &FrameCtx<'_>, d: &Dance, t: f64, no: u32, out: &mut Vec<(f64, u32)>) {
        let (age, b) = (t - d.end, d.b(t));
        if d.kicked && age >= 0.0 {
            if age < FLIES {
                out.push((depth(f.cam, f.fs[self.foe].p) + 0.5, no + STRUCK));
            }
            if age < SCUFFED * d.beat + UNSCUFFS {
                out.push((behind_all(f) + UNDER, no + SCUFF));
            }
        }
        if b >= SMOKES.0 && t < d.at(SMOKES.1).min(d.end) + SMOKE {
            out.extend([SMOKY, SMOKY_TOO].map(|i| (behind_all(f), no + i)));
        }
        if b >= SWEATS[0].0 && t < d.end {
            out.push((behind_all(f), no + SWEAT));
        }
    }

    /// A shoe as it is drawn: its place on the screen, its heat, its light.
    fn drawn(&self, p: &PictureCtx, f: &FrameCtx<'_>, d: &Dance, t: f64, s: usize) -> Option<(Place, Shoe)> {
        let at = d.shoe(t, s)?;
        let ash = d.ash(t, s);
        if ash >= 1.0 {
            return None;
        }
        let hit = d.struck(t, s).unwrap_or(1.0);
        let shoe = Shoe {
            at: on_screen(f.cam, at.q, at.y),
            k: size(f.cam, at.q),
            toe: at.toe,
            face: at.face,
            lie: at.lie,
            heat: d.heat(t),
            gleam: Some(hit / 0.3).filter(|u| *u < 1.0),
            glint: 1.0 - ramp(0.0, 0.2, hit),
            ash,
            lit: lit(p, f, [0.0, 1.0, 0.0], world(at.q, at.y + 0.5)),
            seed: d.seed + 90 * s as u64,
        };
        Some((at, shoe))
    }

    /// The prints there are at `t`: the stamp's number, where its heel was, and the way of its toe.
    fn prints<'a>(&self, d: &'a Dance, t: f64) -> impl Iterator<Item = (usize, W2, f64)> + 'a {
        d.stamps
            .iter()
            .enumerate()
            .filter(move |(_, q)| q.0 <= t)
            .map(|(i, q)| {
                let side = if i % 2 == 0 { -1.0 } else { 1.0 };
                let near = FRONT + d.route.map_or(0.0, |r| r.rows[(i + 1).min(5)]);
                (i, add(q.1, ud(side * ALONE.out, near)), side)
            })
    }

    fn worn(d: &Dance, t: f64, i: usize) -> f64 {
        ramp(0.0, WEARS, t - d.end - STAYS - 0.25 * i as f64)
    }

    fn draw_rack(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, d: &Dance, t: f64) {
        let mut rack = Rack {
            at: on_screen(f.cam, d.rack, 0.0),
            k: GROW * size(f.cam, d.rack),
            high: d.rack_high(),
            side: d.side(),
            up: d.rack_up(t),
            swing: [0.0; 3],
            shine: [0.0; 3],
            lit: lit(p, f, [0.0, 1.0, 0.0], world(d.rack, 0.6)),
        };
        for i in 0..3 {
            let (swing, shine) = d.bell(t, i);
            rack.swing[i] = swing * rack.side;
            rack.shine[i] = shine;
        }
        rack.draw(fr, depth(f.cam, d.rack));
    }

    /// What the shoes strike off the floor, and the marks of it.
    fn draw_marks(&self, f: &FrameCtx<'_>, fr: &mut Frame, d: &Dance, t: f64, z: f64) {
        let mut pen = Pen { fr, clip: None, z };
        for (i, q, side) in self.prints(d, t) {
            let age = t - d.stamps[i].0;
            if age < MARKS {
                let c = on_screen(f.cam, q, 0.0);
                stamp(&mut pen, c, side, age, d.heat(t), d.seed + 17 * i as u64);
            }
        }
        if let Some(k) = d.kick() {
            self.draw_steps(f, &mut pen, d, &k, t);
        }
        // the first two slaps, and the clamp
        for (s, side) in [-1.0, 1.0].into_iter().enumerate() {
            let age = t - d.at(BELL[s]);
            if (0.0..0.13).contains(&age) && d.at(BELL[s]) <= d.end {
                let (out, near) = d.waits(s);
                let q = add(d.foe, ud(side * out, near));
                stamp(&mut pen, on_screen(f.cam, q, 0.0), side, age, 0.0, d.seed + 5);
            }
        }
    }

    /// The marks of the last beats, before the balls: the enemy's fall, the stamp of the shoe that plants itself, the bright middle
    /// of the kick, the click of the heels.
    fn draw_steps(&self, f: &FrameCtx<'_>, pen: &mut Pen<'_>, d: &Dance, kick: &Kick<'_>, t: f64) {
        let fall = kick.fall;
        let (c, k) = (on_screen(f.cam, fall, 0.0), size(f.cam, fall));
        if d.end >= d.at(FALL) {
            burst(pen, (c.0, c.1 + 6.0 * k), BALL * k, (t - d.at(FALL)) / 0.2);
        }
        let planted = t - d.at(PLANT);
        if (0.0..0.34).contains(&planted) && d.at(PLANT) <= d.end {
            let heel = on_screen(f.cam, kick.skid(0.0), 0.0);
            stamp(pen, heel, -kick.side, planted, 0.5, d.seed + 71);
        }
        let age = t - d.end;
        if !d.kicked {
            return;
        }
        if (0.0..HOLD).contains(&age) {
            let (at, high) = kick.meets();
            let hit = on_screen(f.cam, add(at, d.flown(age)), high);
            let u = age / HOLD;
            star(
                pen,
                (hit.0 + 3.0 * kick.side * k, hit.1),
                (1.0, 0.0),
                (15.0 - 5.0 * u) * k,
                0.2 + 0.3 * u,
            );
        }
        let clicks = (age - CLICK) / 0.12;
        if (0.0..1.0).contains(&clicks) {
            let (at, high) = kick.heels();
            star(
                pen,
                on_screen(f.cam, at, high),
                (1.0, 0.0),
                12.0 * (1.0 - 0.5 * clicks) * k,
                0.4,
            );
        }
    }

    /// The marks of the kick behind the balls: the star, the strokes along its way, the streaks as the enemy flies.
    fn draw_struck(&self, f: &FrameCtx<'_>, pen: &mut Pen<'_>, d: &Dance, kick: &Kick<'_>, t: f64) {
        let (age, foe) = (t - d.end, &f.fs[self.foe]);
        if foe.shattered || !foe.vis {
            return;
        }
        let k = size(f.cam, foe.p);
        let c = on_screen(f.cam, foe.p, foe.paint_h.unwrap_or(R + foe.lift));
        let (a, b) = (
            on_screen(f.cam, kick.fall, R),
            on_screen(f.cam, add(kick.fall, kick.way), R),
        );
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let n = dmath::hypot(dx, dy).max(1e-6);
        let way = (dx / n, dy / n);
        if age < HOLD {
            let u = age / HOLD;
            let (at, high) = kick.meets();
            let hit = on_screen(f.cam, add(at, d.flown(age)), high);
            star(pen, hit, (1.0, 0.0), (50.0 - 12.0 * u) * k, 0.12 * (3.0 * u).floor());
            strokes(pen, c, way, BALL * k, u);
        } else {
            let was = add(kick.fall, d.flown((age - 0.2).max(HOLD - 0.1)));
            let (from, now) = (on_screen(f.cam, was, 0.0), on_screen(f.cam, foe.p, 0.0));
            let fades = 1.0 - ramp(0.38, FLIES, age);
            let tail = (c.0 + (from.0 - now.0) * fades, c.1 + (from.1 - now.1) * fades);
            streaks(pen, c, tail, BALL * k * 0.92);
        }
    }

    /// The canvas the enemy and the standing shoe have scuffed on their ways.
    fn draw_scuff(&self, p: &PictureCtx, f: &FrameCtx<'_>, pen: &mut Pen<'_>, d: &Dance, kick: &Kick<'_>, t: f64) {
        const PIECES: usize = 12;
        let age = t - d.end;
        let worn = ramp(0.0, UNSCUFFS, age - SCUFFED * d.beat);
        let k = size(f.cam, kick.fall);
        let dark = 1.0 - ss(0.12, 0.4, brightness(floor_colour(p, kick.fall, t)));
        let mut line = |from: f64, to: f64, at: &dyn Fn(f64) -> W2, fat: f64, seed: u64| {
            let way: Vec<P2> = (0..=PIECES)
                .map(|i| on_screen(f.cam, at(from + (to - from) * i as f64 / PIECES as f64), 0.0))
                .collect();
            // as far as it has come
            let so_far = (PIECES as f64 * ramp(from, to, age)) as usize;
            scuff(pen, &way, so_far, fat * k, (dark, worn), d.seed + seed);
        };
        let ball = |x: f64| add(kick.fall, d.flown(x));
        line(0.05, IN_AIR.0, &ball, 1.9, 200);
        line(IN_AIR.1, FLIES, &ball, 1.6, 230);
        let shoe = |x: f64| kick.skid(ramp(HOLD, 0.4, x));
        line(HOLD, 0.4, &shoe, 0.8, 260);
    }

    /// Smoke that hangs where the hot soles have just been.
    fn draw_smoke(&self, f: &FrameCtx<'_>, fr: &mut Frame, d: &Dance, t: f64, s: usize, z: f64) {
        let mut pen = Pen { fr, clip: None, z };
        let first = d.at(SMOKES.0) + 0.5 * PUFFS * s as f64;
        let last = ((t - first) / PUFFS).floor();
        for j in 0..(SMOKE / PUFFS) as i64 + 2 {
            let n = last as i64 - j;
            let at = first + n as f64 * PUFFS;
            // thin at first, thick after the fourth stamp
            if n < 0 || at > d.at(SMOKES.1).min(d.end) || (d.b(at) < 5.0 && n % 2 == 1) {
                continue;
            }
            let Some(q) = d.shoe(at, s) else { continue };
            let seed = d.seed + 401 + 2 * n as u64 + s as u64;
            let from = on_screen(f.cam, q.q, q.y);
            let x = q.face * (4.0 + 26.0 * rnd(seed, 3));
            wisp(
                &mut pen,
                (from.0 + x, from.1),
                (t - at) / SMOKE,
                28.0 + 14.0 * rnd(seed, 4),
                seed,
            );
        }
    }

    /// The enemy's sweat: more off it with each of the last stamps, and as it teeters.
    fn draw_sweat(&self, f: &FrameCtx<'_>, pen: &mut Pen<'_>, d: &Dance, t: f64) {
        let q = d.enemy(d.b(t));
        let c = on_screen(f.cam, q, R + d.carried(t).0);
        for (i, (b, n)) in SWEATS.into_iter().enumerate() {
            if d.at(b) <= d.end {
                sweat(
                    pen,
                    c,
                    (BALL + 3.0) * size(f.cam, q),
                    t - d.at(b),
                    n,
                    d.seed + 300 + 10 * i as u64,
                );
            }
        }
    }

    /// Steam where stamp `i`'s hot sole has left the canvas.
    fn draw_steam(&self, f: &FrameCtx<'_>, fr: &mut Frame, d: &Dance, t: f64, i: usize) {
        let Some((_, q, side)) = self.prints(d, t).nth(i) else {
            return;
        };
        let left = d.stamps[i].0 + LEAVE * d.beat;
        let (c, k) = (on_screen(f.cam, q, 0.0), size(f.cam, q));
        let mut pen = Pen {
            fr,
            clip: None,
            z: depth(f.cam, q),
        };
        for j in 0..[4, 4, 6, 8][i.min(3)] {
            let seed = d.seed + 31 * i as u64 + 7 * j;
            let u = (t - left - 0.05 * j as f64) / (STEAM * (0.8 + 0.4 * rnd(seed, 9)));
            let x = [5.0, 20.0, 33.0, 12.0, 27.0, 39.0, 1.0, 16.0][j as usize];
            wisp(
                &mut pen,
                (c.0 + side * k * x, c.1 - 3.0),
                u,
                STEAM_HIGH * (0.8 + 0.4 * rnd(seed, 8)),
                seed,
            );
        }
    }
}

/// Behind both balls.
fn behind_all(f: &FrameCtx<'_>) -> f64 {
    f.fs.iter().map(|st| depth(f.cam, st.p)).fold(0.0, f64::max) + 0.05
}

/// Where the back of the kicking shoe has just been, from the latest back: its sole, and its cuff.
fn blade(f: &FrameCtx<'_>, kick: &Kick<'_>, t: f64) -> Vec<(P2, P2)> {
    (kick.trail(t).iter())
        .map(|q| {
            let (at, k) = (on_screen(f.cam, q.q, q.y), size(f.cam, q.q));
            let on = |p: P2| {
                let (x, y) = turned(p, q.toe);
                (at.0 + q.face * k * x, at.1 - k * y)
            };
            (on((3.0, 0.0)), on((3.0, -23.0)))
        })
        .collect()
}

/// How many pixels one of the shoe's own is there: it grows with the balls as they come nearer.
fn size(cam: &Cam, q: W2) -> f64 {
    let z = cam.to_cam(&[world(q, R)])[0][2].max(0.1);
    R * cam.f / z / 23.0
}

/// How deep something at `q` is sorted, against the balls.
fn depth(cam: &Cam, q: W2) -> f64 {
    cam.depth(&[world(q, R)])[0]
}

/// How deep shoe `s` is: just before the ball that stands in it, and behind both while it is in the air, so that neither
/// ball's face is ever crossed.
fn shoe_depth(f: &FrameCtx<'_>, d: &Dance, t: f64, s: usize, at: &Place) -> f64 {
    if d.wears(t) {
        if d.tucked(t, s) {
            return behind_all(f) - 0.01;
        }
        return depth(f.cam, d.enemy(d.b(t))) - 0.04;
    }
    // coming down from above, and done with, they are under every ball, as the bars in the floor are
    let falls = d.b(t) < BELL[2] && at.y > 1.0;
    let under = if falls || d.spent(t) { 1.2 } else { 0.0 };
    depth(f.cam, at.q) + 0.06 - 0.02 * at.y.min(3.0) + under
}

impl Scene for Bells {
    fn on(&self, t: f64) -> bool {
        self.now(t).is_some()
    }

    fn state(&self, mine: bool, st: &mut BallState, t: f64) {
        if let Some(d) = self.now(t) {
            let (lift, sx, sy) = if mine { d.partner(t) } else { d.carried(t) };
            // a ball that is bigger than usual rides that much higher
            let b = d.b(t);
            let rides = if mine {
                0.0
            } else {
                ss(0.9, 1.0, b) * (1.0 - ss(TIP, FALL, b))
            };
            st.lift = lift + rides * (st.scale - 1.0) * BALL / UP;
            st.sx = Some(sx);
            st.sy = Some(sy);
            st.paint_h = Some(R);
            return;
        }
        // kicked, it is flat against the toe, and flies
        let sent = |d: &&Dance| d.kicked && (0.0..FLIES).contains(&(t - d.end));
        if let Some(d) = self.dances.iter().find(sent).filter(|_| !mine && !st.shattered) {
            let (lift, sx, sy) = kicked(t - d.end, norm(d.flown(FLIES)));
            st.lift = lift;
            st.sx = Some(sx);
            st.sy = Some(sy);
            return;
        }
        // let go of in the air, it drops
        let let_go = self
            .dances
            .iter()
            .find(|d| (0.0..0.3).contains(&(t - d.end)) && !d.kicked);
        if let Some(d) = let_go {
            let high = if mine { d.partner(d.end).0 } else { d.carried(d.end).0 };
            let u = (t - d.end) / 0.16;
            st.lift = high * (1.0 - u * u).max(0.0) + 0.15 * high.min(1.5) * bump(0.16, 0.14, t - d.end);
            st.paint_h = Some(R);
        }
    }

    fn roll(&self, mine: bool, t: f64) -> f64 {
        let Some(d) = self.dances.iter().find(|d| d.t0 <= t && t < d.end + 0.6) else {
            return 0.0;
        };
        let deg = if !mine {
            d.tilt(t)
        } else if d.holds(t) && d.b(t) >= 1.0 && d.b(t) < EDGE + 0.3 {
            // it leans into each leap
            let x = (d.b(t) - 1.0).rem_euclid(2.0);
            12.0 * dmath::sin(PI * x) * (1.0 - ss(EDGE, EDGE + 0.3, d.b(t)))
        } else {
            0.0
        };
        // in steps, as everything here turns
        (deg / 4.0).round() * 4.0
    }

    fn press(&self, y: f64, t: f64, pts: &[W2], yy: &mut [f64]) {
        let on = |d: &&Dance| d.holds(t) && t >= d.at(EDGE);
        let Some((d, r)) = self.dances.iter().find(on).and_then(|d| Some((d, d.route?))) else {
            return;
        };
        let here = pts.iter().all(|q| dot(*q, r.out) > POST - 0.1);
        if y < ROPE - 0.01 || !here {
            return;
        }
        let (c, k) = (d.perch(&r), d.press(d.b(t)));
        for (q, h) in pts.iter().zip(yy) {
            let u = norm(sub(*q, c)) / 1.3;
            *h -= k * (1.0 - u).max(0.0);
        }
    }

    fn stick(&self, t: f64) -> Option<StickAt> {
        let d = (self.dances.iter()).find(|d| d.t0 - 0.15 <= t && t < d.end + if d.kicked { HOLD } else { 0.0 })?;
        let b = d.b(t);
        if b < 1.2 {
            // it swings at the bells: over the next one, and down on its beat
            let i = BELL.iter().position(|&q| b < q + 0.14).unwrap_or(2);
            let down = b > BELL[i] - 0.2 || i == 0;
            return Some(d.aim(i, if down { 0.0 } else { 0.9 }));
        }
        if b >= FALL - 0.1 {
            // it holds it out, clear of the enemy; it lifts it as the shoe swings back, and brings it down
            let away = (d.route).map_or(1.0, |r| if dot(sub(r.watch, r.fall), U) < 0.0 { -1.0 } else { 1.0 });
            let up = keys(b, &[(PLANT, 0.0), (WOUND, 1.0), (KICK - 0.16, 1.0), (KICK, 0.0)]);
            return Some(StickAt::Points(unit(ud(away, 0.5 - 0.5 * up)), 0.4 + 1.1 * up));
        }
        if b >= EDGE - 0.4 {
            let shiver = 0.12 * dmath::sin(b * 40.0);
            return Some(StickAt::Points(ud(shiver, -1.0), 1.5));
        }
        // it beats time: up left, up right, a swing a stamp
        let way = if (b - 0.62).floor() as i64 % 2 == 0 { 1.0 } else { -1.0 };
        let x = (b - 0.62).rem_euclid(1.0);
        Some(StickAt::Points(ud(0.72 * way, -0.69), 0.5 + 0.9 * bump(0.0, 0.5, x)))
    }

    fn canvas(&self, _p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        for (_, d) in self.seen(t) {
            let dim = d.dim(t);
            if dim < 0.995 {
                // what light there is stays on the enemy on its rope
                let (spot, shows) = (d.enemy(d.b(t)), ss(5.4, EDGE, d.b(t)));
                for (j, l) in ic.iter_mut().enumerate() {
                    let q = sub([c.sxp[j], c.szp[j]], spot);
                    let lit = shows * steel::steps(c, j, 2.2 - dot(q, q));
                    let k = dim + (1.0 - dim) * lit;
                    *l = l.map(|v| v * k);
                }
            }
            for (q, k) in d.glows(t) {
                pool(ic, c, q, 1.35, light(HOT), (0.62 - 0.27 * ss(0.8, 1.0, dim)) * k);
            }
            for (i, q, side) in self.prints(d, t) {
                let k = 0.6 * (1.0 - ramp(0.0, 1.1, t - d.stamps[i].0));
                let mid = add(q, mul(U, side * 0.5));
                pool(ic, c, mid, 0.85, light(RED), k);
            }
        }
    }

    fn paint(&self, p: &PictureCtx, col: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        for (_, d) in self.seen(t) {
            for (q, k) in d.glows(t) {
                let bright = ss(0.4, 0.7, brightness(floor_colour(p, q, t)));
                stain(col, c, q, 0.95, (0.26 + 0.32 * bright) * k);
            }
        }
    }

    fn shadows(&self, _p: &PictureCtx, _f: &FrameCtx<'_>, spot: V3, t: f64) -> Vec<Vec<(f64, f64)>> {
        let mut out = Vec::new();
        for (_, d) in self.seen(t) {
            for s in 0..2 {
                let Some(q) = d.shoe(t, s).filter(|_| d.ash(t, s) < 0.6) else {
                    continue;
                };
                let toe = q.face * LONG / ACROSS;
                let pts = [
                    (0.0, -0.22),
                    (0.3, -0.26),
                    (0.9, -0.24),
                    (1.0, 0.0),
                    (0.9, 0.24),
                    (0.3, 0.26),
                    (0.0, 0.22),
                ]
                .map(|(x, w)| world(add(q.q, ud(x * toe, w - 0.1)), q.y + 0.2));
                out.push(cast(&pts, spot));
            }
            let up = d.rack_up(t).min(1.0);
            if up > 0.3 {
                let (x, y) = (HALF * GROW / ACROSS, d.rack_high() * GROW / UP * 0.55);
                let pts =
                    [(-x, 0.2), (x, 0.2), (x, y * up), (-x, y * up)].map(|(x, y)| world(add(d.rack, mul(U, x)), y));
                out.push(cast(&pts, spot));
            }
        }
        out
    }

    fn items(&self, _p: &PictureCtx, f: &FrameCtx<'_>, t: f64) -> Vec<(f64, u32)> {
        let mut out = Vec::new();
        for (j, d) in self.seen(t) {
            let no = EACH * j as u32;
            for s in 0..2 {
                if let Some(q) = d.shoe(t, s).filter(|_| d.ash(t, s) < 1.0) {
                    out.push((shoe_depth(f, d, t, s, &q), no + SHOE + s as u32));
                }
            }
            if d.rack_up(t) > 0.0 {
                out.push((depth(f.cam, d.rack), no + RACK));
            }
            for (i, q, _) in self.prints(d, t) {
                let z = depth(f.cam, q);
                if Self::worn(d, t, i) < 1.0 {
                    // over the bars in the floor, under every ball
                    out.push((z + 1.3, no + PRINTS + i as u32));
                }
                let left = t - d.stamps[i].0 - LEAVE * d.beat;
                if (0.0..STEAM * 1.5).contains(&left) {
                    out.push((z, no + WISPS + i as u32));
                }
            }
            let new = d.stamps.iter().any(|q| (0.0..MARKS).contains(&(t - q.0)));
            let ends = d.route.is_some() && t >= d.at(FALL) && t < d.end + AWAY;
            if new || ends || (0.0..0.8).contains(&d.b(t)) {
                out.push((
                    depth(f.cam, add(d.enemy(d.b(t).min(EDGE)), mul(D, FRONT))) - 0.4,
                    no + SPARKS,
                ));
            }
            self.behind(f, d, t, no, &mut out);
        }
        out
    }

    fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, id: u32, t: f64) {
        let Some(d) = self.dances.get((id / EACH) as usize) else {
            return;
        };
        match id % EACH {
            s @ (0 | 1) => {
                if let Some((at, shoe)) = self.drawn(p, f, d, t, s as usize) {
                    let z = shoe_depth(f, d, t, s as usize, &at);
                    let b = d.b(t);
                    let burns = (0.5 * ss(4.0, 4.2, b) + 0.5 * ss(4.95, 5.2, b)) * (1.0 - ss(7.0, 7.4, b));
                    let burns = burns * (1.0 - ramp(0.0, 0.2, t - d.end));
                    if let Some(kick) = d.kick().filter(|q| q.part(s as usize) == 0) {
                        sweep(&mut Pen { fr, clip: None, z }, &blade(f, &kick, t));
                    }
                    flames(&mut Pen { fr, clip: None, z }, &shoe, burns, f.f);
                    shoe.draw(fr, z, f.f);
                }
            }
            RACK => self.draw_rack(p, f, fr, d, t),
            SPARKS => {
                let z = depth(f.cam, add(d.enemy(d.b(t).min(EDGE)), mul(D, FRONT))) - 0.4;
                self.draw_marks(f, fr, d, t, z);
            }
            STRUCK | SCUFF => {
                let Some(kick) = d.kick() else { return };
                let z = depth(f.cam, kick.fall) + if id % EACH == SCUFF { UNDER } else { 0.5 };
                let mut pen = Pen { fr, clip: None, z };
                if id % EACH == SCUFF {
                    self.draw_scuff(p, f, &mut pen, d, &kick, t);
                } else {
                    self.draw_struck(f, &mut pen, d, &kick, t);
                }
            }
            s @ (SMOKY | SMOKY_TOO) => self.draw_smoke(f, fr, d, t, (s - SMOKY) as usize, behind_all(f)),
            SWEAT => {
                let z = behind_all(f);
                self.draw_sweat(f, &mut Pen { fr, clip: None, z }, d, t);
            }
            n if n >= WISPS => self.draw_steam(f, fr, d, t, (n - WISPS) as usize),
            n => {
                let i = (n - PRINTS) as usize;
                if let Some((_, q, side)) = self.prints(d, t).nth(i) {
                    let floor = brightness(floor_colour(p, q, t));
                    let print = Print {
                        at: on_screen(f.cam, q, 0.0),
                        k: size(f.cam, q),
                        face: side,
                        age: t - d.stamps[i].0,
                        worn: Self::worn(d, t, i),
                        dark: 1.0 - ss(0.12, 0.4, floor),
                    };
                    print.draw(fr, depth(f.cam, q) + 1.3);
                }
            }
        }
    }

    fn light(&self, _p: &PictureCtx, l: &mut Lights, t: f64) {
        for (_, d) in self.seen(t) {
            for (q, k) in d.glows(t) {
                l.point(world(q, 0.6), light(HOT).map(|v| 0.55 * v * k), 1.1);
            }
            for i in 0..3 {
                let shine = d.bell(t, i).1;
                if shine > 0.05 {
                    l.point(
                        world(d.rack, 0.8),
                        light(super::steel::BRASS_LIGHT).map(|v| 0.7 * v * shine),
                        1.0,
                    );
                }
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "gm_start" => Some(0.3),
            "gm_clamp" => Some(0.5),
            "gm_step" => Some(0.4),
            "gm_edge" => Some(0.25),
            "gm_fall" => Some(0.9),
            "gm_kick" => Some(0.9),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "gm_fall").then_some(0.7)
    }
}

/// A pool of light on the canvas in three hard steps.
fn pool(ic: &mut [V3], c: &CanvasCtx<'_>, at: W2, r: f64, tint: V3, k: f64) {
    if k <= 0.02 {
        return;
    }
    for (j, l) in ic.iter_mut().enumerate() {
        let (x, y) = (c.sxp[j] - at[0], c.szp[j] - at[1]);
        let d2 = (x * x + y * y) / (r * r);
        if d2 < 1.0 {
            let v = steel::steps(c, j, 1.0 - d2) * k;
            for ch in 0..3 {
                l[ch] += v * tint[ch];
            }
        }
    }
}

/// The same in the canvas's own colour, which is what makes it orange on a floor of another colour, or on a bright one.
fn stain(col: &mut [V3], c: &CanvasCtx<'_>, at: W2, r: f64, k: f64) {
    if k <= 0.02 {
        return;
    }
    for (j, px) in col.iter_mut().enumerate() {
        let (x, y) = (c.sxp[j] - at[0], c.szp[j] - at[1]);
        let d2 = (x * x + y * y) / (r * r);
        if d2 < 1.0 {
            *px = mix(*px, HOT, k * steel::steps(c, j, 1.0 - d2));
        }
    }
}
