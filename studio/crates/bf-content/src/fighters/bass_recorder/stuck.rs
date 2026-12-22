//! STUCK ON REPEAT, the BASS RECORDER's level 2 special, in the picture (`bf_sim::brain::recorder::stuck` fights it): the ring is a tape
//! deck. Two pearwood reels come up through the floor, a loop of tape snaps taut round them and runs as a belt; the enemy
//! stands on its front run, its double rides the belt into it, the belt jerks back (◀◀) and the same hit happens again, HOT, CROSS, HOT,
//! CROSS, HOT, CROSS, the counter ticking, until on BUNS! the belt tears and all the knocks go off at once.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::FrameCtx;
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_ring};

use super::playback::{Double, double, round_shadow, splash};
use super::tape::{
    self, CREAM, D, FACE, GLINT, INK, Made, Reel, SHADE, Shine, Sign, Sprites, U, W2, WHITE, back_out, floor_at, lerp,
    mix, ss,
};
use super::vfx::{self, P2};

// the engine's numbers (bf_sim::brain::recorder::stuck)
const REEL_U: f64 = 2.3;
const REEL_R: f64 = 1.08;
const RUN_D: f64 = 0.72;
const FOE_U: f64 = 0.35;
const THROWN: f64 = 0.62;
const FROM_U: f64 = -1.75;
const TAUT: f64 = 1.0;
const FIRST: f64 = 2.0;
const TIMES: usize = 4;
const SNAP: f64 = FIRST + TIMES as f64;
const BACK: f64 = 0.42;
const HOME: f64 = 0.62;

/// How high the deck stands, and half the belt's width.
const DECK: f64 = 0.30;
const HALF: f64 = 0.42;
/// Beats after the belt tears until the reels are gone.
const SINK: f64 = 1.6;
/// How far the belt runs in one beat.
const RUN: f64 = 2.4;
const YELLOW: V3 = [255.0, 206.0, 40.0];

/// One STUCK ON REPEAT.
#[derive(Clone, Debug)]
pub(super) struct Run {
    t0: f64,
    beat: f64,
    hits: Vec<(f64, W2)>,
    snap: Option<(f64, W2, W2, bool)>,
    broke: Option<f64>,
}

/// Reads one event into the runs.
pub(super) fn read(runs: &mut Vec<Run>, e: &Event) {
    if e.kind == "bs_start" {
        runs.push(Run {
            t0: e.f(3),
            beat: e.f(4).max(0.1),
            hits: Vec::new(),
            snap: None,
            broke: None,
        });
        return;
    }
    let Some(r) = runs.last_mut() else {
        return;
    };
    match e.kind.as_str() {
        "bs_hit" => r.hits.push((e.t, [e.f(4), e.f(5)])),
        "bs_snap" => r.snap = Some((e.t, [e.f(3), e.f(4)], [e.f(5), e.f(6)], e.i(7) != 0)),
        "bs_break" => r.broke = Some(e.t),
        _ => {}
    }
}

impl Run {
    fn b(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }

    /// When the belt gives, torn or let go.
    fn gives(&self) -> Option<f64> {
        self.snap.map(|s| s.0).or(self.broke)
    }

    /// Whether the deck shows at `t`.
    fn on(&self, t: f64) -> bool {
        t >= self.t0 && self.gives().is_none_or(|g| t < g + SINK * self.beat)
    }

    /// How far up the reels are (0 in the floor, 1 up).
    fn up(&self, t: f64) -> f64 {
        let rise = back_out(self.b(t) / 0.7);
        let sink = self.gives().map_or(0.0, |g| ss(0.7, SINK, (t - g) / self.beat));
        (rise * (1.0 - sink)).max(0.0)
    }

    /// How far the belt has run at beat `b`: forward, and back with a jerk every beat.
    fn belt(b: f64) -> f64 {
        if b < FIRST - 1.0 + HOME {
            return RUN * ss(TAUT, FIRST - 1.0 + HOME, b) * 0.2;
        }
        let u = (b - HOME).rem_euclid(1.0);
        let run = 1.0 - HOME + BACK;
        if u < run {
            RUN * (0.25 * u / run + 0.75 * (u / run) * (u / run))
        } else {
            RUN * (1.0 - ss(0.0, 1.0, (u - run) / (1.0 - run)))
        }
    }

    /// Whether the belt is jerking back at `b`.
    fn rewinds(b: f64) -> bool {
        (FIRST..SNAP).contains(&b) && (BACK..HOME + 0.04).contains(&b.rem_euclid(1.0))
    }

    /// Where along the front run the double is at `b`: into the enemy on the beat, back with the belt.
    fn double_u(b: f64) -> f64 {
        let hit = FOE_U - 2.0 * R + 0.06;
        if b < FIRST {
            let from = FIRST - 1.0 + HOME;
            return lerp(
                FROM_U - 0.25 * (1.0 - ss(TAUT, from, b)),
                hit,
                ((b - from) / (1.0 - HOME)).clamp(0.0, 1.0).powi(2),
            );
        }
        let u = b.rem_euclid(1.0);
        if u < BACK {
            hit + 0.16 * (1.0 - (1.0 - u / BACK).powi(2))
        } else if u < HOME {
            lerp(hit + 0.16, FROM_U, ss(BACK, HOME, u))
        } else {
            lerp(FROM_U, hit, ((u - HOME) / (1.0 - HOME)).powi(2))
        }
    }
}

/// The run at `t`.
fn at_t(runs: &[Run], t: f64) -> Option<&Run> {
    runs.iter().rev().find(|r| r.t0 <= t).filter(|r| r.on(t))
}

/// How high the enemy stands (on the belt) at `t`.
pub(super) fn foe_lift(runs: &[Run], t: f64) -> f64 {
    at_t(runs, t).map_or(0.0, |r| {
        let up = DECK * ss(0.3, 0.9, r.b(t));
        r.gives()
            .filter(|g| t >= *g)
            .map_or(up, |g| up * (1.0 - ss(0.0, 0.35, t - g)))
    })
}

/// Whether the deck's belt runs at `t` (its own counter shows then).
pub(super) fn running(runs: &[Run], t: f64) -> bool {
    at_t(runs, t).is_some_and(|r| r.gives().is_none_or(|g| t < g))
}

// ------------------------------------------------------------------ on the canvas

/// The deck, before the balls: the reels, the belt round them, the playhead.
pub(super) fn overlay(runs: &[Run], p: &PictureCtx, f: &FrameCtx<'_>, arr: &mut Img<f32>) {
    let t = f.t.min(p.t_ko);
    let Some(r) = at_t(runs, t) else {
        return;
    };
    let b = r.b(t);
    let up = r.up(t);
    let gone = r.gives().filter(|g| t >= *g);
    let roll = match gone {
        // let go, the reels race on and run down
        Some(g) => {
            let a = (t - g) / r.beat;
            RUN * 0.2 + 9.0 * a * (1.0 - 0.3 * a)
        }
        None => Run::belt(b),
    };
    // the holes they come up through, and their shadows
    for side in [-1.0, 1.0] {
        let c = floor_at(side * REEL_U, 0.0);
        let open = ss(0.0, 0.22, b) * gone.map_or(1.0, |g| 1.0 - ss(SINK - 0.25, SINK, (t - g) / r.beat));
        ellipse(arr, f, c, 0.0, REEL_R * 1.10 * open, INK, 0.95);
        if up > 0.2 {
            round_shadow(arr, f, c, DECK * up, REEL_R * up.min(1.0), 0.40);
        }
    }
    let taut = ss(0.62, TAUT, b);
    if gone.is_none() && taut > 0.0 {
        belt(arr, f, roll, taut, r.since_hit(t).map_or(0.0, |a| dmath::exp(-9.0 * a)));
        playhead(arr, f, r, t);
    }
    for side in [-1.0, 1.0] {
        let c = floor_at(side * REEL_U, 0.0);
        let s = up.min(1.12);
        if s < 0.05 {
            continue;
        }
        let y = DECK * up + 0.14;
        let lo = vfx::at(f.cam, c[0], c[1], (y - 0.30 * s).max(0.0));
        let hi = vfx::at(f.cam, c[0], c[1], y);
        let (rx, ry) = (REEL_R * s * hi.ppu, REEL_R * s * hi.ppu * 0.86);
        // the flange's edge under it
        let steps = (lo.s.1 - hi.s.1).ceil().max(1.0) as i32;
        for j in (1..=steps).rev() {
            let col = if j == steps {
                INK
            } else {
                mix(tape::PEAR_DARK, INK, 0.25)
            };
            disc(
                arr,
                (hi.s.0, hi.s.1 + f64::from(j)),
                rx + if j == steps { 1.5 } else { 0.0 },
                ry + 0.5,
                col,
            );
        }
        let fill = match gone {
            Some(_) => 0.75,
            None => 0.62 + side * 0.2 * (b / SNAP).min(1.0),
        };
        tape::reel(
            arr,
            &Reel {
                c: hi.s,
                rx,
                ry,
                rot: roll / 0.62 + if side > 0.0 { 0.6 } else { 0.0 },
                tape: fill,
                a: 1.0,
            },
            &|_, _| true,
        );
    }
    // torn, the two ends whip about and are pulled in
    if let Some(g) = gone
        && r.snap.is_some()
    {
        let a = (t - g) / (0.9 * r.beat);
        if a < 1.0 {
            let far = Img {
                w: arr.w,
                h: arr.h,
                c: 1,
                data: vec![f32::MAX; arr.w * arr.h],
            };
            for (side, seed) in [(-1.0, 0.0), (1.0, 2.0)] {
                let long = 2.6 * (1.0 - a);
                let n = 26;
                let pts: Vec<W2> = (0..=n)
                    .map(|j| {
                        let u = f64::from(j) / f64::from(n);
                        let whip = 0.9 * u * dmath::sin(5.0 * u - 16.0 * (t - g) + seed);
                        floor_at(side * (REEL_U - 0.4 - long * u), RUN_D + whip)
                    })
                    .collect();
                let mut ribs = tape::ribs(&pts, DECK, 0.0, 1.0);
                for (j, q) in ribs.iter_mut().enumerate() {
                    q.y += 0.5 * (j as f64 / f64::from(n)) * tape::arc(a);
                }
                tape::ribbon_shadow(arr, f.cam, &ribs, 0.35);
                tape::ribbon(
                    arr,
                    &far,
                    f.cam,
                    &ribs,
                    t,
                    &Shine {
                        speed: 6.0,
                        ..Shine::default()
                    },
                    0.0,
                );
            }
        }
    }
}

impl Run {
    fn since_hit(&self, t: f64) -> Option<f64> {
        self.hits.iter().rev().find(|h| h.0 <= t).map(|h| t - h.0)
    }
}

/// A filled ellipse on the floor at height `y`.
fn ellipse(arr: &mut Img<f32>, f: &FrameCtx<'_>, c: W2, y: f64, r: f64, col: V3, a: f64) {
    let q = vfx::at(f.cam, c[0], c[1], y);
    if r * q.ppu < 1.0 {
        return;
    }
    let pts: Vec<P2> = (0..36)
        .map(|j| {
            let a = 2.0 * PI * f64::from(j) / 36.0;
            (
                q.s.0 + r * q.ppu * dmath::cos(a),
                q.s.1 + 0.86 * r * q.ppu * dmath::sin(a),
            )
        })
        .collect();
    bf_picture::ring::layer_blend(arr, &[pts], col, a, None);
}

fn disc(arr: &mut Img<f32>, c: P2, rx: f64, ry: f64, col: V3) {
    use bf_picture::bold::px::Surface;
    for y in (c.1 - ry).floor() as i32..=(c.1 + ry).ceil() as i32 {
        let dy = (f64::from(y) + 0.5 - c.1) / ry;
        if dy.abs() >= 1.0 {
            continue;
        }
        let w = rx * (1.0 - dy * dy).sqrt();
        for x in (c.0 - w).round() as i32..(c.0 + w).round() as i32 {
            arr.mix(x, y, col, 1.0);
        }
    }
}

/// The belt: a loop of tape lying round the two reels, seen from above, its top at the deck's height, its edge under it. `roll` is how
/// far it has run, `taut` how much of it is there, `hum` how hard it shakes.
fn belt(arr: &mut Img<f32>, f: &FrameCtx<'_>, roll: f64, taut: f64, hum: f64) {
    use bf_picture::bold::px::Surface;
    // the box it lies in
    let (mut xa, mut ya, mut xb, mut yb) = (W as i64, H as i64, 0i64, 0i64);
    for (u, d) in [(-3.5, -1.2), (3.5, -1.2), (3.5, 1.3), (-3.5, 1.3)] {
        let q = floor_at(u, d);
        let s = vfx::at(f.cam, q[0], q[1], DECK).s;
        xa = xa.min(s.0.floor() as i64);
        xb = xb.max(s.0.ceil() as i64);
        ya = ya.min(s.1.floor() as i64);
        yb = yb.max(s.1.ceil() as i64 + 8);
    }
    let (xa, xb) = (xa.max(0), xb.min(W as i64 - 1));
    let (ya, yb) = (ya.max(0), yb.min(H as i64 - 1));
    if xb < xa || yb < ya {
        return;
    }
    let xs: Vec<f64> = (xa..=xb).map(|x| x as f64 + 0.5).collect();
    // how far over the belt's middle line a floor point is, and how far along the loop
    let place = |x: f64, z: f64| -> (f64, f64) {
        let (u, d) = (x * U[0] + z * U[1], x * D[0] + z * D[1]);
        let c = u.clamp(-REEL_U, REEL_U);
        let rr = dmath::hypot(u - c, d);
        let s = if u.abs() < REEL_U {
            if d > 0.0 { u } else { -u }
        } else {
            let a = dmath::atan2(u - c, d);
            c.signum() * REEL_U + RUN_D * a
        };
        (rr, s)
    };
    let edge = |y: i64, depth: usize, arr: &mut Img<f32>| {
        // (one row at a time)
        let ys = vec![y as f64 + 0.5 - depth as f64; xs.len()];
        let (gx, gz, _) = f.cam.ground_hit(&xs, &ys, DECK);
        for (j, (&wx, &wz)) in gx.iter().zip(&gz).enumerate() {
            let (rx, rz) = to_ring(wx, wz);
            let u = rx * U[0] + rz * U[1];
            if u > lerp(-REEL_U - 1.3, REEL_U + 1.3, taut) {
                continue;
            }
            let (rr, s) = place(rx, rz);
            let shake = 0.05 * hum * dmath::sin(9.0 * u);
            let over = rr - RUN_D + shake;
            if over.abs() > HALF {
                continue;
            }
            let v = over / HALF;
            let x = (xa + j as i64) as i32;
            if depth > 0 {
                arr.mix(x, y as i32, if depth == 1 { SHADE } else { INK }, 1.0);
                continue;
            }
            // gloss along it, a cream edge, a yellow pencil's ticks, the light that runs on it
            let along = s - roll;
            let tick = (along + 0.16 * v).rem_euclid(0.8) < 0.085;
            let glint = ((s - 1.35 * roll - 0.25 * v) / 1.9).rem_euclid(1.0);
            let col = if v.abs() > 0.93 {
                INK
            } else if v.abs() > 0.80 {
                CREAM
            } else if tick {
                YELLOW
            } else if glint < 0.07 {
                GLINT
            } else if glint < 0.12 {
                mix(FACE, GLINT, 0.4)
            } else if (v + 0.35).abs() < 0.16 {
                mix(FACE, GLINT, 0.28)
            } else {
                mix(FACE, SHADE, 0.35 + 0.4 * v.max(0.0))
            };
            arr.mix(x, y as i32, col, 1.0);
        }
    };
    for depth in [5usize, 3, 1] {
        for y in ya..=yb {
            edge(y, depth, arr);
        }
    }
    for y in ya..=yb {
        edge(y, 0, arr);
    }
}

/// The playhead on the back run: a bass recorder's head joint lying across the belt, its window over the tape; it coughs on every hit.
fn playhead(arr: &mut Img<f32>, f: &FrameCtx<'_>, r: &Run, t: f64) {
    let q = floor_at(0.0, -RUN_D);
    let c = vfx::at(f.cam, q[0], q[1], DECK).s;
    let since = r.since_hit(t).unwrap_or(9.0);
    let drop = 18.0 * (1.0 - ss(0.8, 1.05, r.b(t))) + 3.0 * (1.0 - since / 0.12).max(0.0);
    let c = (c.0, c.1 - drop - 4.0);
    // (its shadow on the belt)
    tape::stamp(
        arr,
        (c.0 + 3.0, c.1 + 9.0 + 0.5 * drop),
        0.0,
        (-46.0, 40.0),
        (-7.0, 7.0),
        &|x, y| (dmath::hypot((x + 3.0) / 43.0, y / 7.0) < 1.0).then_some([34.0, 16.0, 16.0]),
    );
    tape::stamp(arr, c, 0.0, (-50.0, 42.0), (-13.0, 13.0), &|x, y| {
        // the beak on the left, a ring at each joint, the window in the middle
        let ring = (-20.0..-16.0).contains(&x) || (33.0..38.0).contains(&x);
        let u = ((x + 48.0) / 28.0).clamp(0.0, 1.0);
        let (top, bot) = if ring {
            (-11.0, 11.0)
        } else {
            (-9.5 + 12.0 * (1.0 - u) * (1.0 - u), 9.5 - 3.0 * (1.0 - u) * (1.0 - u))
        };
        if !(-49.4..=39.4).contains(&x) || y < top - 1.4 || y > bot + 1.4 {
            return None;
        }
        if !(-48.0..=38.0).contains(&x) || y < top || y > bot {
            return Some(INK);
        }
        let v = (y - top) / (bot - top);
        Some(if ring {
            if v < 0.35 { WHITE } else { CREAM }
        } else if (-6.0..14.0).contains(&x) && (0.16..0.66).contains(&v) {
            if x < -3.0 {
                // the lip, sloping down to the edge the breath splits on
                mix(tape::PEAR, WHITE, 0.7)
            } else {
                [30.0, 12.0, 14.0]
            }
        } else if v < 0.16 {
            mix(tape::PEAR, WHITE, 0.6)
        } else if v > 0.80 {
            tape::PEAR_DARK
        } else if dmath::sin(0.5 * x + 3.0 * dmath::sin(0.6 * y)) > 0.86 {
            mix(tape::PEAR, tape::PEAR_DARK, 0.35)
        } else {
            tape::PEAR
        })
    });
    tape::puff(arr, (c.0 + 4.0, c.1 - 5.0), 9.0, since / 0.36);
}

// ------------------------------------------------------------------ the double, over the ring

/// The double's depth at `t`, while the belt runs.
pub(super) fn item(runs: &[Run], p: &PictureCtx, f: &FrameCtx<'_>) -> Option<f64> {
    let t = f.t;
    let r = at_t(runs, t).filter(|r| t < p.t_ko && r.b(t) >= 0.7 && r.gives().is_none_or(|g| t < g))?;
    let q = floor_at(Run::double_u(r.b(t)), RUN_D);
    Some(vfx::at(f.cam, q[0], q[1], R + DECK).z - 0.12)
}

/// Draws the double on the belt.
pub(super) fn draw(runs: &[Run], p: &PictureCtx, k: usize, cache: &Sprites, f: &FrameCtx<'_>, fr: &mut Frame) {
    let t = f.t;
    let Some(r) = at_t(runs, t) else {
        return;
    };
    let b = r.b(t);
    let (mut arr, mut depth) = (fr.array(), fr.depth());
    let since = r.since_hit(t).unwrap_or(9.0);
    let at = |b: f64| floor_at(Run::double_u(b), RUN_D);
    let one = Double {
        at: at(b),
        y: DECK,
        size: 1.0,
        grown: 0.3 + 0.7 * ss(0.7, 1.3, b),
        far: 1.4 * Run::double_u(b) + 8.0 * (1.3 - b).max(0.0),
        way: U,
        a: 1.0,
        squash: (1.0 - since / 0.12).max(0.0),
        lit: if since < 0.05 { 0.8 } else { 0.0 },
        sign: !Run::rewinds(b) && b > 1.3 && since > 0.12,
        who: 1 - k,
        bias: -0.12,
    };
    if b > FIRST - 1.0 + HOME {
        for (lag, a) in [(0.20, 0.25), (0.10, 0.45)] {
            double(
                p,
                cache,
                f,
                &mut arr,
                &mut depth,
                &Double {
                    at: at(b - lag),
                    a,
                    sign: false,
                    ..one
                },
            );
        }
    }
    double(p, cache, f, &mut arr, &mut depth, &one);
    fr.set_array(&arr, Some(&depth));
}

/// The hits' stars, the tear's six at once.
pub(super) fn over(runs: &[Run], f: &FrameCtx<'_>, fr: &mut Frame, arr: &mut Img<f32>, depth: &Img<f32>) {
    let t = f.t;
    for r in runs {
        for (i, &(th, at)) in r.hits.iter().enumerate() {
            let age = t - th;
            if (0.0..0.26).contains(&age) {
                splash(arr, depth, f, fr, at, U, age / 0.26, 0.75, 7 + i as i64 % 2);
            }
        }
        if let Some((ts, at, way, _)) = r.snap {
            // the six knocks it stored, one behind the other, each bigger
            for i in 0..TIMES {
                let age = t - ts - 0.035 * i as f64;
                if (0.0..0.34).contains(&age) {
                    let q = tape::add(at, way, 0.42 * i as f64);
                    splash(
                        arr,
                        depth,
                        f,
                        fr,
                        q,
                        way,
                        age / 0.34,
                        0.7 + 0.14 * i as f64,
                        40 + i as i64,
                    );
                }
            }
        }
    }
}

/// The words, stuck on HOT CROSS, and the REWIND sign: after the post, under the numbers.
pub(super) fn after(runs: &[Run], p: &PictureCtx, img: &mut Img<u8>, f: &FrameCtx<'_>) {
    let t = f.t.min(p.t_ko);
    let Some(r) = at_t(runs, t) else {
        return;
    };
    let b = r.b(t);
    let front = |u: f64, dn: f64| {
        let q = floor_at(u, RUN_D);
        let s = vfx::at(f.cam, q[0], q[1], 0.0).s;
        (s.0, s.1 + dn)
    };
    if let Some((i, age)) = r
        .hits
        .iter()
        .enumerate()
        .rev()
        .find(|(_, h)| h.0 <= t)
        .map(|(i, h)| (i, t - h.0))
        && r.gives().is_none_or(|g| t < g)
        && b.rem_euclid(1.0) < 0.9
    {
        let hot = i % 2 == 0;
        let pop = back_out((age / 0.10).min(1.0));
        let c = front(FOE_U + 0.2, 52.0 - 8.0 * pop);
        tape::sign(
            img,
            &Sign {
                text: if hot { "HOT" } else { "CROSS" },
                c,
                scale: 2,
                rock: if hot { -3.0 } else { 3.0 },
                made: Made::Pear,
                holes: Some(if hot { 1 } else { 2 }),
                a: 1.0,
            },
        );
        if i > 0 {
            // the same again: how many times now
            let size = if age < 0.10 { 4 } else { 3 };
            tape::letters(img, &format!("X{}", i + 1), (c.0 + 88.0, c.1 - 2.0), size, YELLOW, 1.0);
        }
    }
    if Run::rewinds(b) {
        let c = front(-0.35, -6.0);
        tape::play_sign(img, c, 11.0, 2, true, YELLOW, 1.0);
        // the picture tears a little round the belt, as a tape does when it is pulled back
        let q = floor_at(0.0, RUN_D);
        let c = vfx::at(f.cam, q[0], q[1], DECK + 0.4).s;
        tape::tear(img, c, 32, 128, t);
    }
    if let Some((ts, at, way, _)) = r.snap {
        let age = t - ts;
        if (0.0..0.95).contains(&age) {
            let c = vfx::at(f.cam, at[0] + 0.7 * way[0], at[1] + 0.7 * way[1], 0.0).s;
            let pop = back_out((age / 0.14).min(1.0));
            let a = 1.0 - ss(0.75, 0.95, age);
            tape::sign(
                img,
                &Sign {
                    text: "BUNS!",
                    c: (c.0, c.1 + 56.0 - 14.0 * pop),
                    scale: 3,
                    rock: 4.0,
                    made: Made::Pear,
                    holes: Some(3),
                    a,
                },
            );
        }
    }
}

/// Where the enemy is thrown to on the belt (the engine's; here for the test that they agree).
#[cfg(test)]
pub(super) const REACH: f64 = FOE_U + THROWN;
