//! NO PAPERCLIPS (`bf_sim::brain::contralto::shredder`) in the picture. The canvas becomes one long ruled sheet, with
//! NO PAPERCLIPS in red all down it, that runs into a paper shredder as wide as the front right rope; its sign is a
//! paperclip crossed out. The enemy runs against the paper and loses: over the edge, into the teeth, and out in front
//! of the machine in six strips. The fighter comes down the paper after it and sticks halfway, sparks flying, a red
//! lamp: PAPER JAM! Silence. The machine coughs the strips back into the ring; they slap together, one of them upside
//! down, and stay so for a while.
//!
//! The paper is painted onto the canvas under the ring's own light, in every arena. The machine stands outside the ring
//! in front, drawn over the ropes; a ball that is in it is drawn here, cut off at its slot.

use std::sync::OnceLock;

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::config::BAYER;
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::clips::{Clips, Loose};
use super::draw::{
    Clip, INK, P2, PAPER_LIGHT, PAPER_SHADE, RED, RULE, STAMP, STEEL, Sheet, W2, WHITE, edge, fill, glint, lerp,
    lerp_p, line, mix, oval, puff, put, px, rnd, spat, ss, star, text_w, word,
};

// ------------------------------------------------------------------ the engine's numbers (keep in step)

const BELT0: f64 = 1.0;
const BELT1: f64 = 4.0;
const TEETH: f64 = 4.5;
const RIDE: f64 = 4.75;
const JAM: f64 = 6.0;
const COUGH: f64 = 7.5;
const SLAP: f64 = 8.5;
const END: f64 = 9.5;
const V0: f64 = 2.0;
const V1: f64 = 8.0;
pub(super) const STRIPS: usize = 6;

// ------------------------------------------------------------------ the picture's

/// The machine: from where to where outside the rope, half its length, its top, its foot; the slot's middle.
const X0: f64 = 3.02;
const X1: f64 = 4.2;
const HALF: f64 = 2.72;
const TOP: f64 = 1.3;
const FOOT: f64 = -1.0;
const SLOT: f64 = 3.5;
/// Beats it takes to come and, after the end, to go.
const COME: f64 = 0.9;
const GO: f64 = 0.8;
/// Beats the slapped-together enemy stays in strips, and turns right in.
const STAY: f64 = 2.1;
const TURN: f64 = 0.35;
/// How far along the enemy's middle is at the teeth.
const LIP: f64 = 2.4;
/// The strip that is upside down.
const WRONG: usize = 3;
/// How far apart the paper's rules are, in units.
const LINES: f64 = 0.8;
const CASE: [V3; 4] = [
    [168.0, 178.0, 204.0],
    [104.0, 112.0, 142.0],
    [66.0, 72.0, 98.0],
    [40.0, 44.0, 64.0],
];
const LAMP_GREEN: V3 = [96.0, 240.0, 130.0];
const LAMP_RED: V3 = [255.0, 58.0, 58.0];

/// One NO PAPERCLIPS.
#[derive(Clone, Debug)]
pub(super) struct Run {
    t0: f64,
    beat: f64,
    lip: Option<(f64, W2)>,
    inn: Option<(f64, f64)>,
    strips: Vec<f64>,
    ride: Option<(f64, W2, W2)>,
    jam: Option<(f64, W2)>,
    cough: Option<(f64, W2, W2)>,
    slap: Option<(f64, W2)>,
    end: Option<f64>,
    /// When the K.O. stopped it, if it did.
    ko: Option<f64>,
}

/// Reads one event of the fighter's.
pub(super) fn read(runs: &mut Vec<Run>, e: &Event) {
    let t = e.t;
    let w = |i: usize| [e.f(i), e.f(i + 1)];
    if e.kind == "cp_start" {
        runs.push(Run {
            t0: e.f(3),
            beat: e.f(4).max(0.1),
            lip: None,
            inn: None,
            strips: Vec::new(),
            ride: None,
            jam: None,
            cough: None,
            slap: None,
            end: None,
            ko: None,
        });
        return;
    }
    let Some(r) = runs.last_mut().filter(|r| r.end.is_none()) else {
        return;
    };
    match e.kind.as_str() {
        "cp_lip" => r.lip = Some((t, w(3))),
        "cp_in" => r.inn = Some((t, e.f(3))),
        "cp_strip" => r.strips.push(t),
        "cp_ride" => r.ride = Some((t, w(3), w(5))),
        "cp_jam" => r.jam = Some((t, w(3))),
        "cp_cough" => r.cough = Some((t, w(3), w(5))),
        "cp_slap" => r.slap = Some((t, w(3))),
        "cp_end" => r.end = Some(t),
        _ => {}
    }
}

/// The K.O. at `t_ko` stops the one under way: the machine stands still, and leaves when the hit-stop is over.
pub(super) fn finish(runs: &mut [Run], t_ko: f64, t_hs: f64) {
    if let Some(r) = runs.last_mut().filter(|r| r.end.is_none_or(|e| e >= t_ko)) {
        r.ko = Some(t_ko);
        r.end = Some(t_hs);
    }
}

fn at_t(runs: &[Run], t: f64) -> Option<&Run> {
    runs.iter().rev().find(|r| r.t0 <= t)
}

impl Run {
    fn b(&self, t: f64) -> f64 {
        (self.ko.map_or(t, |k| t.min(k)) - self.t0) / self.beat
    }

    /// Whether the K.O. has stopped it.
    fn still(&self, t: f64) -> bool {
        self.ko.is_some_and(|k| t >= k)
    }

    fn over(&self) -> f64 {
        self.end.unwrap_or(self.t0 + END * self.beat)
    }

    /// How far the machine has come (0 away, 1 there).
    fn there(&self, t: f64) -> f64 {
        let u = (self.b(t) / COME).clamp(0.0, 1.0);
        let go = ((t - self.over()) / (GO * self.beat)).clamp(0.0, 1.0);
        (1.0 - (1.0 - u) * (1.0 - u) * (1.0 - u)) * (1.0 - go * go)
    }

    /// Whether the machine runs.
    fn runs(&self, t: f64) -> bool {
        let b = self.b(t);
        b >= BELT0 && t < self.over() && !self.still(t) && self.jam.is_none_or(|j| t < j.0)
    }

    /// From where to where along its way the paper lies.
    fn lies(&self, t: f64) -> (f64, f64) {
        let front = -3.0 + 6.1 * ss(0.0, BELT0, self.b(t));
        // when it is over the machine swallows the rest
        (-3.0 + 7.0 * ss(0.0, GO * self.beat, t - self.over()), front)
    }

    /// How far the paper has run, in units, and how fast it runs, in units a second.
    fn paper(&self, t: f64) -> (f64, f64) {
        let stop = self.jam.map_or(self.ko.unwrap_or(self.over()), |j| j.0);
        let u = self.b(t.min(stop)) - BELT0;
        if u <= 0.0 {
            return (0.0, 0.0);
        }
        let n = BELT1 - BELT0;
        let far = if u < n {
            V0 * u + (V1 - V0) * u * u / (2.0 * n)
        } else {
            V0 * n + (V1 - V0) * n / 2.0 + V1 * (u - n)
        } * self.beat;
        let v = if t >= stop { 0.0 } else { lerp(V0, V1, (u / n).min(1.0)) };
        // the jam jerks it back a little
        let jerk = if t >= stop && self.jam.is_some() {
            0.25 * ss(0.0, 0.08, t - stop)
        } else {
            0.0
        };
        (far - jerk, v)
    }
}

// ------------------------------------------------------------------ the paper

/// The sheet's colour at (`x` along it, `y` across it): cream, blue rules, a red margin, holes, typed lines, and the
/// heading in red again and again.
fn sheet_at(x: f64, y: f64, blur: f64) -> V3 {
    let mut c = PAPER_LIGHT;
    let row = (x / LINES).floor();
    let q = x / LINES - row;
    // y runs to the left on the picture: the writing starts there
    let left = HEAD_LEFT - y;
    let every = row.rem_euclid(5.0);
    if every == 0.0 || every == 1.0 {
        // the heading takes two rows
        let h = (q + every - 0.35) * LINES / HEAD;
        let (gx, gy) = ((left / HEAD).floor(), h.floor());
        if (0.0..7.0).contains(&gy) && gx >= 0.0 {
            let (i, col) = ((gx / 6.0) as usize, (gx as usize) % 6);
            if col < 5
                && let Some(g) = "NO PAPERCLIPS".chars().nth(i).and_then(font::glyph)
                && g[gy as usize][col]
            {
                c = mix(STAMP, PAPER_LIGHT, 0.35 * blur);
            }
        }
    } else {
        // a typed line: words of grey
        let word = (left / 0.13).floor();
        let on = rnd((row.rem_euclid(97.0) as u64) * 131 + 7, 2) * 24.0 + 8.0 > word
            && (0.0..34.0).contains(&word)
            && rnd((row.rem_euclid(97.0) as u64) * 977 + word.max(0.0) as u64, 4) > 0.24;
        if on && (0.42..0.68).contains(&q) {
            c = mix([120.0, 116.0, 136.0], PAPER_LIGHT, 0.3 + 0.5 * blur);
        }
    }
    let rule = 0.045 + 0.05 * blur;
    if q < rule || q > 1.0 - rule {
        c = mix(RULE, c, 0.15 + 0.4 * blur);
    }
    if (y - 2.32).abs() < 0.035 {
        c = mix([232.0, 92.0, 104.0], c, 0.1);
    }
    let hole = (x / 1.6).floor() * 1.6 + 0.8;
    if dmath::hypot(x - hole, (y - 2.62) * (1.0 + blur)) < 0.13 {
        c = INK;
    }
    c
}

/// Where the writing starts, and the size of the heading's font pixel.
const HEAD_LEFT: f64 = 2.1;
const HEAD: f64 = 0.058;

/// Whether the paper lies on the floor at `t`.
pub(super) fn covers(runs: &[Run], t: f64) -> bool {
    at_t(runs, t).is_some_and(|r| t < r.over() + GO * r.beat)
}

/// The paper's corners on the picture, while it lies there.
pub(super) fn corners(runs: &[Run], f: &FrameCtx<'_>) -> Option<[P2; 4]> {
    let (tail, front) = at_t(runs, f.t)?.lies(f.t);
    let (tail, front) = (tail.min(3.05), front.min(3.05));
    (tail < front)
        .then(|| [(tail, -2.93), (front, -2.93), (front, 2.93), (tail, 2.93)].map(|(x, y)| px(f.cam, [x, y], 0.0)))
}

/// How far the paper has taken a clip that lay on the floor before it ran.
pub(super) fn rides(runs: &[Run], l: &Loose, t: f64) -> f64 {
    runs.iter()
        .filter(|r| l.t0 < r.t0 + BELT0 * r.beat)
        .map(|r| r.paper(t).0)
        .sum()
}

/// The clips the teeth spit out: those of the floor as they reach them, and the enemy's chain as it goes in.
pub(super) fn spits(runs: &[Run], arr: &mut Img<f32>, f: &FrameCtx<'_>, clips: &Clips) {
    let t = f.t;
    let Some(r) = at_t(runs, t) else { return };
    for l in &clips.loose {
        if let Some((tg, 3)) = l.gone
            && t >= tg
        {
            let q = l.at(tg).0;
            spat(arr, px(f.cam, [3.1, q[1]], 0.7), t - tg, l.id as u64, l.red);
        }
    }
    if let Some((ti, y)) = r.inn.filter(|i| t >= i.0) {
        for (i, (q, red)) in clips.torn(ti).into_iter().enumerate() {
            let from = [q[0].min(3.1), 0.5 * (q[1] + y)];
            let a = t - ti - 0.05 * i as f64;
            spat(arr, px(f.cam, from, 0.9), a, 40 + i as u64, red);
        }
    }
}

/// The paper over the lit canvas (`col`), in the canvas's own light `ic`, with the balls' shadows on it.
pub(super) fn paint(runs: &[Run], col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>) {
    let t = c.t;
    let Some(r) = at_t(runs, t) else { return };
    let (far, v) = r.paper(t);
    let (tail, front) = r.lies(t);
    if tail >= front {
        return;
    }
    let shift = front.min(3.0) - 3.0 + far;
    let blur = (v / V1).clamp(0.0, 1.0);
    for (j, out) in col.iter_mut().enumerate() {
        let (x, y) = (c.sxp[j], c.szp[j]);
        if y.abs() > 2.93 || x > 3.05 {
            continue;
        }
        if x >= tail && x <= front {
            let dith = BAYER[c.ys[j] % 4][c.xs[j] % 4];
            // (speed smears its marks along the way: three looks, one a pixel, in turn)
            let s = sheet_at(x - shift + blur * 0.12 * (dith - 0.5), y, blur);
            // the light of the ring, but never too dark to read, never burnt out
            let l: V3 = std::array::from_fn(|ch| (0.28 + 0.56 * ic[j][ch]).clamp(0.34, 0.9));
            let rim = if 2.93 - y.abs() < 0.05 { 0.72 } else { 1.0 };
            *out = std::array::from_fn(|ch| s[ch] * l[ch] * rim);
        } else if x < tail && x > tail - 0.14 || x > front && x < front + 0.14 {
            // its edge's shadow
            for v in out.iter_mut() {
                *v *= 0.6;
            }
        }
    }
}

// ------------------------------------------------------------------ the two balls

/// What the machine does to a ball.
#[derive(Clone, Copy, Debug)]
pub(super) enum Ball {
    /// It is in the machine, or in strips: it is not drawn as a ball.
    Gone,
    /// Its lift, width and height, and whether its place is where the picture says instead (`x` of it).
    Moved(f64, f64, f64),
}

/// The enemy at `t`.
pub(super) fn foe(runs: &[Run], t: f64) -> Option<Ball> {
    let r = at_t(runs, t)?;
    if t >= r.over() && r.slap.is_none() {
        return None;
    }
    if let Some((ts, _)) = r.slap.filter(|s| t >= s.0) {
        let a = t - ts;
        if a < 0.3 {
            // slapped together: thin, then wide
            let k = (1.0 - a / 0.3) * dmath::cos(a / 0.3 * 4.6);
            return Some(Ball::Moved(0.0, 1.0 - 0.34 * k, 1.0 + 0.2 * k));
        }
        return None;
    }
    if r.inn.is_some_and(|i| t >= i.0) {
        return Some(Ball::Gone);
    }
    let b = r.b(t);
    if (BELT0..TEETH + 1.0).contains(&b) {
        // it runs against the paper, higher and faster as it loses
        let k = ((b - BELT0) / 2.0).clamp(0.25, 1.0);
        let s = dmath::sin((t - r.t0) * lerp(18.0, 34.0, k));
        return Some(Ball::Moved(0.13 * k * s.abs(), 1.0 + 0.07 * k * s, 1.0 - 0.07 * k * s));
    }
    None
}

/// The fighter at `t`.
pub(super) fn own(runs: &[Run], t: f64) -> Option<Ball> {
    let r = at_t(runs, t)?;
    if t >= r.over() {
        return None;
    }
    if let Some((tc, ..)) = r.cough.filter(|c| t >= c.0) {
        let u = (t - tc) / ((SLAP - COUGH) * r.beat);
        return (u < 1.0).then_some(Ball::Moved(0.85 * (1.0 - u) + 4.0 * u * (1.0 - u), 0.94, 1.08));
    }
    if r.jam.is_some_and(|j| t >= j.0) {
        return Some(Ball::Gone);
    }
    if let Some((tr, ..)) = r.ride.filter(|x| t >= x.0) {
        // it slides, then the last bit up over the machine's edge
        let u = ((t - tr) / ((JAM - RIDE) * r.beat)).clamp(0.0, 1.0);
        return Some(Ball::Moved(0.75 * ss(0.8, 1.0, u), 1.0 + 0.06 * u, 1.0 - 0.06 * u));
    }
    None
}

/// How the slapped-together enemy's strips sit at `t`: how far each is off, in pixels, and whether the wrong one is
/// still upside down.
pub(super) fn striped(runs: &[Run], t: f64) -> Option<([f64; STRIPS], bool)> {
    let r = at_t(runs, t)?;
    let (ts, _) = r.slap.filter(|s| t >= s.0)?;
    let b = (t - ts) / r.beat;
    if b >= STAY + TURN {
        return None;
    }
    let k = 1.0 - ss(STAY, STAY + TURN, b);
    let jolt = 1.0 + 1.4 * (1.0 - (t - ts) / 0.12).max(0.0);
    Some((OFFS.map(|o| (o * k * jolt).round()), b < STAY + 0.5 * TURN))
}

const OFFS: [f64; STRIPS] = [4.0, -5.0, 3.0, -2.0, 5.0, -4.0];

/// Cuts the ball that is drawn at `s` into its strips: each slides up or down, one stands on its head, and white paper
/// shows at the cuts.
pub(super) fn slice(arr: &mut Img<f32>, s: P2, rp: f64, off: &[f64; STRIPS], wrong: bool) {
    let r = (rp - 1.5).floor();
    let (cx, cy) = (s.0.round(), s.1.round());
    let n = r as i64;
    let keep: Vec<V3> = (-n..=n)
        .flat_map(|dy| (-n..=n).map(move |dx| (dx, dy)))
        .map(|(dx, dy)| get(arr, cx as i64 + dx, cy as i64 + dy))
        .collect();
    let side = 2 * n + 1;
    let wide = side as f64 / STRIPS as f64;
    for dy in -n..=n {
        for dx in -n..=n {
            if ((dx * dx + dy * dy) as f64) > r * r {
                continue;
            }
            let i = (((dx + n) as f64 / wide) as usize).min(STRIPS - 1);
            let from = if wrong && i == WRONG { -dy } else { dy } - off[i] as i64;
            // (past the strip's end the paper it was printed on shows)
            let on = ((dx * dx + from * from) as f64) <= r * r;
            let cut = ((dx + n) as f64).rem_euclid(wide) < 1.0 && i > 0;
            let c = if cut || !on {
                PAPER_LIGHT
            } else {
                keep[((from + n) * side + dx + n) as usize]
            };
            put(arr, cx as i64 + dx, cy as i64 + dy, c, 1.0);
        }
    }
}

fn get(arr: &Img<f32>, x: i64, y: i64) -> V3 {
    let (x, y) = (
        x.clamp(0, arr.w as i64 - 1) as usize,
        y.clamp(0, arr.h as i64 - 1) as usize,
    );
    let p = arr.px(x, y);
    std::array::from_fn(|c| f64::from(p[c]))
}

/// A ball as the ring draws it, on its own: glass, instrument (as it looks at `q` in the ring), rim and health ring, `rp`
/// pixels to its rim.
fn portrait(p: &PictureCtx, f: &FrameCtx<'_>, kk: usize, rp: f64, q: W2) -> Sheet {
    let t = f.t;
    let ring = rp + 8.6;
    let n = 2 * ring.ceil() as i64 + 1;
    let mut s = Sheet::new(n as usize, n as usize, INK, 0.0);
    let (look, col) = (&p.looks[kk], p.col[kk]);
    let glass = look.glass();
    // (whatever tilts it in the ring, or tints its glass, does so here)
    let (yaw, swing, roll) = p.view[kk];
    let (glass, roll) = p
        .looks
        .iter()
        .fold((glass, roll), |(g, r), l| l.ball(p, kk, &f.fs[kk], t, g, r));
    let tone: V3 = std::array::from_fn(|c| col[c] * 0.3 + glass[c] * 0.7);
    let hp = (p.hp_at(kk, t) / 100.0).clamp(0.0, 1.0);
    let m = n as f64 / 2.0;
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = ((x as f64 + 0.5 - m) / rp, (y as f64 + 0.5 - m) / rp);
            let d = dmath::hypot(dx, dy);
            let r = d * rp;
            if d <= 1.0 {
                let nz = (1.0 - d * d).max(0.0).sqrt();
                let lam = (-0.25 * dx - 0.55 * dy + nz * 0.6).clamp(0.0, 1.0);
                let band = (lam * 4.0 + BAYER[y as usize % 4][x as usize % 4] * 0.9).floor() / 4.0;
                let c = if r > rp - 2.0 {
                    col
                } else {
                    tone.map(|v| v * (0.7 + 0.36 * band))
                };
                s.set(x, y, c, 1.0);
            } else if (rp + 1.7..=ring).contains(&r) {
                // the health ring, clockwise from the top
                let a = dmath::atan2(dx, -dy).rem_euclid(2.0 * PI) / (2.0 * PI);
                let c = if (rp + 2.8..rp + 7.2).contains(&r) {
                    if a <= hp { col } else { mix(col, INK, 0.62) }
                } else {
                    INK
                };
                s.set(x, y, c, 1.0);
            } else if r < rp + 1.7 {
                s.set(x, y, INK, 0.9);
            }
        }
    }
    let yaw = yaw + swing * dmath::sin(1.25 * q[0] + 0.45 * q[1]);
    let own = look.ball_sprite(p, kk, &f.fs[kk], t, rp, yaw).map(|o| o.sprite);
    let spr = own.unwrap_or_else(|| p.sprite(kk, rp * look.sprite_k(), yaw, roll));
    let o = (n - spr.w as i64) / 2;
    for y in 0..spr.h {
        for x in 0..spr.w {
            let q = spr.px(x, y);
            if q[3] > 0 {
                let c = std::array::from_fn(|ch| (f64::from(q[ch]) * 1.06).min(255.0));
                s.set(o + x as i64, o + y as i64, c, 1.0);
            }
        }
    }
    for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1), (-1, 0), (0, -1)] {
        let (x, y) = (m - 0.38 * rp, m - 0.5 * rp);
        s.set(x as i64 + dx, y as i64 + dy, [255.0, 252.0, 244.0], 1.0);
    }
    s
}

/// The ball's radius on the picture at a place.
fn radius(cam: &Cam, q: W2, h: f64) -> f64 {
    R * super::draw::ppu(cam, q, h)
}

// ------------------------------------------------------------------ the machine

/// The label on its front: it takes PAPER ONLY.
fn label() -> &'static Sheet {
    static S: OnceLock<Sheet> = OnceLock::new();
    S.get_or_init(|| {
        let w = text_w("PAPER ONLY", 2) + 14;
        let mut s = Sheet::new(w as usize, 22, [232.0, 186.0, 60.0], 1.0);
        s.frame(0, 0, w, 22, 1, INK, 1.0);
        s.rect(1, 1, w - 1, 2, [255.0, 232.0, 150.0], 1.0);
        s.text_mid("PAPER ONLY", 4, 2, INK, 1.0);
        s
    })
}

/// A machine that shivers: how far off its place it is, in pixels.
fn shiver(r: &Run, t: f64) -> P2 {
    let k = match r.jam {
        Some((tj, _)) if t >= tj => {
            let a = t - tj;
            2.6 * (1.0 - a / 0.9).max(0.0)
        }
        _ if r.inn.is_some_and(|i| t >= i.0) => 1.3,
        _ if r.runs(t) => 0.5,
        _ => 0.0,
    };
    // it holds its breath before the cough
    let k = if (COUGH - 0.35..COUGH + 0.1).contains(&r.b(t)) {
        2.0
    } else {
        k
    };
    (
        (k * dmath::sin(t * 83.0)).round(),
        (k * dmath::sin(t * 61.0 + 1.0)).round(),
    )
}

/// The machine, what is in it, what comes out of it, its sign, its lamp, the scraps and the sparks. Drawn over the ropes.
#[allow(clippy::too_many_lines)]
pub(super) fn machine(runs: &[Run], p: &PictureCtx, arr: &mut Img<f32>, f: &FrameCtx<'_>, fr: &mut Frame, k: usize) {
    let t = f.t;
    let Some(r) = at_t(runs, t) else { return };
    let there = r.there(t);
    if there <= 0.01 {
        return;
    }
    let cam = f.cam;
    let away = 1.0 - there;
    let sh = shiver(r, t);
    let at = |x: f64, y: f64, h: f64| {
        let q = px(cam, [x, y], h);
        (q.0 + 150.0 * away + sh.0, q.1 + 130.0 * away + sh.1)
    };
    let quad = |a: (f64, f64, f64), b: (f64, f64, f64), c: (f64, f64, f64), d: (f64, f64, f64)| {
        [
            at(a.0, a.1, a.2),
            at(b.0, b.1, b.2),
            at(c.0, c.1, c.2),
            at(d.0, d.1, d.2),
        ]
    };
    let (l, rr) = (HALF, -HALF);
    // the case: its outline, its top, its long front (towards the camera on the right), its short side
    let top = quad((X0, l, TOP), (X0, rr, TOP), (X1, rr, TOP), (X1, l, TOP));
    let front = quad((X1, l, TOP), (X1, rr, TOP), (X1, rr, FOOT), (X1, l, FOOT));
    let short = quad((X0, l, TOP), (X1, l, TOP), (X1, l, FOOT), (X0, l, FOOT));
    for q in [&top, &front, &short] {
        edge(arr, q, 5.0, INK, 1.0);
    }
    fill(arr, &short, CASE[3], 1.0);
    fill(arr, &front, CASE[2], 1.0);
    fill(arr, &top, CASE[1], 1.0);
    line(arr, top[0], top[1], 1.6, CASE[0], 1.0);
    line(arr, front[0], front[1], 1.8, CASE[0], 1.0);
    line(arr, short[0], short[1], 1.6, CASE[1], 1.0);
    // the front: the label above, the slit the strips come out of below
    let on = |u: f64, v: f64| lerp_p(lerp_p(front[0], front[1], u), lerp_p(front[3], front[2], u), v);
    label().lay(arr, [on(0.16, 0.1), on(0.84, 0.1), on(0.84, 0.56), on(0.16, 0.56)], 1.0);
    let slit = [on(0.06, 0.66), on(0.94, 0.66), on(0.94, 0.8), on(0.06, 0.8)];
    fill(arr, &slit, INK, 1.0);
    line(arr, slit[3], slit[2], 1.4, CASE[1], 1.0);
    // the slot with its two rows of teeth, that run past each other
    let slot = quad(
        (3.28, l - 0.2, TOP),
        (3.28, rr + 0.2, TOP),
        (3.78, rr + 0.2, TOP),
        (3.78, l - 0.2, TOP),
    );
    fill(arr, &slot, [14.0, 10.0, 22.0], 1.0);
    let go = if r.runs(t) { t * 7.0 } else { 0.0 };
    let teeth = 26;
    for (side, way) in [(3.28, 1.0), (3.78, -1.0)] {
        for i in 0..teeth {
            let y = |v: f64| {
                let s = (i as f64 + v + (go * way).rem_euclid(1.0)) / teeth as f64;
                lerp(l - 0.2, rr + 0.2, s.min(1.0))
            };
            let tooth = [
                at(side, y(0.0), TOP),
                at(side + 0.2 * way, y(0.5), TOP),
                at(side, y(1.0), TOP),
            ];
            fill(arr, &tooth, if way > 0.0 { STEEL[1] } else { STEEL[2] }, 1.0);
        }
    }
    let lamp_at = at(3.1 + 0.55, l - 0.02, TOP + 0.02);
    let jammed = r.jam.is_some_and(|j| t >= j.0);
    let on_red = jammed && (t * 5.0).fract() < 0.6;
    lamp(
        arr,
        fr,
        lamp_at,
        if jammed { LAMP_RED } else { LAMP_GREEN },
        !jammed && r.runs(t) || on_red,
    );
    sign(arr, at(SLOT, rr + 0.3, TOP), t, r.runs(t));
    if !r.still(t) {
        inside(r, p, arr, f, k, &at);
        strips(r, p, arr, f, k, &on);
        scraps(r, p, arr, f, k, &at);
    }
}

/// The lamp at its end.
fn lamp(arr: &mut Img<f32>, fr: &mut Frame, c: P2, col: V3, on: bool) {
    oval(arr, (c.0, c.1 - 2.0), 9.0, 6.6, INK, 1.0);
    oval(arr, (c.0, c.1 - 2.0), 7.0, 4.6, CASE[2], 1.0);
    oval(arr, (c.0, c.1 - 7.0), 7.4, 8.4, INK, 1.0);
    let body = if on { col } else { mix(col, INK, 0.6) };
    oval(arr, (c.0, c.1 - 7.0), 5.6, 6.6, body, 1.0);
    oval(arr, (c.0 - 1.8, c.1 - 9.6), 1.8, 1.8, WHITE, if on { 1.0 } else { 0.5 });
    if on {
        fr.glow(c.0, c.1 - 7.0, 30.0, col, 0.7);
    }
}

/// Its sign: a paperclip crossed out, on a post.
fn sign(arr: &mut Img<f32>, foot: P2, t: f64, runs: bool) {
    let sway = if runs { 1.2 * dmath::sin(t * 23.0) } else { 0.0 };
    let c = (foot.0 + sway, foot.1 - 37.0);
    line(arr, foot, c, 5.0, INK, 1.0);
    line(arr, foot, c, 2.6, STEEL[2], 1.0);
    oval(arr, c, 21.0, 21.0, INK, 1.0);
    oval(arr, c, 19.4, 19.4, LAMP_RED, 1.0);
    oval(arr, c, 14.6, 14.6, WHITE, 1.0);
    let mut clip = Clip::new(c, -0.9, false);
    clip.len = 26.0;
    clip.wide = 13.0;
    clip.wire = 1.2;
    clip.draw(arr);
    let d = 11.6;
    line(arr, (c.0 - d, c.1 - d), (c.0 + d, c.1 + d), 5.0, LAMP_RED, 1.0);
}

/// Draws a sheet with its middle at `c`, only on the ring's side of the slot (the line from `a` to `b`).
fn cut_off(arr: &mut Img<f32>, s: &Sheet, c: P2, a: P2, b: P2) {
    let (w, h) = s.size();
    let mut tmp = s.clone();
    let (x0, y0) = (c.0.round() - w as f64 / 2.0, c.1.round() - h as f64 / 2.0);
    for y in 0..h as i64 {
        for x in 0..w as i64 {
            let q = (x0 + x as f64 + 0.5, y0 + y as f64 + 0.5);
            // which side of the line it is on (the ring lies up and to the left)
            if (b.0 - a.0) * (q.1 - a.1) - (b.1 - a.1) * (q.0 - a.0) > 0.0 {
                tmp.set(x, y, INK, 0.0);
            }
        }
    }
    tmp.draw(arr, (x0 + w as f64 / 2.0, y0 + h as f64 / 2.0), (1.0, 1.0), 0.0, 1.0);
}

/// The ball that is in the slot: the enemy on its way through, the fighter that sticks.
fn inside(r: &Run, p: &PictureCtx, arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize, at: &impl Fn(f64, f64, f64) -> P2) {
    let t = f.t;
    let (a, b) = (at(SLOT, HALF, TOP), at(SLOT, -HALF, TOP));
    if let Some((ti, y)) = r.inn.filter(|i| t >= i.0)
        && r.cough.is_none_or(|c| t < c.0)
    {
        let u = (t - ti) / (1.5 * r.beat);
        if u < 1.0 {
            // up over the edge, and down through the teeth, rattling
            let over = ss(0.0, 0.3, u);
            let h = lerp(R, TOP + 0.75, over) - 2.3 * ss(0.25, 1.0, u);
            let q = at(lerp(2.4, SLOT, over), y, h);
            let q = (q.0 + 1.6 * dmath::sin(t * 97.0), q.1);
            let pic = portrait(p, f, 1 - k, radius(f.cam, [SLOT, y], TOP), [LIP, y]);
            cut_off(arr, &pic, q, a, b);
        }
    }
    if let Some((tj, q)) = r.jam.filter(|j| t >= j.0)
        && r.cough.is_none_or(|c| t < c.0)
        && t < r.over()
    {
        // stuck halfway: it shakes, then it gives up, then once more
        let s = t - tj;
        let k2 = if s < 0.55 {
            3.0
        } else if r.b(t) > COUGH - 0.35 {
            2.2
        } else {
            0.0
        };
        let c = at(SLOT, q[1], TOP + 0.12);
        let c = (c.0 + k2 * dmath::sin(t * 90.0), c.1 + 0.5 * k2 * dmath::sin(t * 71.0));
        let pic = portrait(p, f, k, radius(f.cam, [SLOT, q[1]], TOP), q);
        cut_off(arr, &pic, c, a, b);
    }
}

/// One strip of a ball's picture: from which column, how wide.
fn strip_of(s: &Sheet, i: usize) -> Sheet {
    let (w, h) = s.size();
    let wide = w as f64 / STRIPS as f64;
    let (x0, x1) = ((i as f64 * wide).round() as i64, ((i + 1) as f64 * wide).round() as i64);
    let mut out = Sheet::new((x1 - x0 + 2) as usize, h, INK, 0.0);
    // the paper it comes out on: rounded like the ball
    for y in 0..h as i64 {
        let (mut any, mut row) = (false, Vec::new());
        for x in x0..x1 {
            let q = s.get(x, y);
            any |= q.1 > 0.0;
            row.push(q);
        }
        if !any {
            continue;
        }
        out.set(0, y, PAPER_LIGHT, 1.0);
        out.set(x1 - x0 + 1, y, PAPER_SHADE, 1.0);
        for (x, q) in row.into_iter().enumerate() {
            out.set(x as i64 + 1, y, if q.1 > 0.0 { q.0 } else { PAPER_LIGHT }, 1.0);
        }
    }
    out
}

/// The enemy's strips that hang out of the front, until the machine sucks them back; and on their way back into the
/// ring.
fn strips(r: &Run, p: &PictureCtx, arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize, on: &impl Fn(f64, f64) -> P2) {
    let t = f.t;
    let Some((_, y)) = r.inn else { return };
    if r.slap.is_some_and(|s| t >= s.0) || t >= r.over() {
        return;
    }
    let to = r.cough.filter(|c| t >= c.0).map_or([LIP, y], |c| c.2);
    let pic = portrait(p, f, 1 - k, radius(f.cam, [SLOT, y], TOP), to);
    let (_, h) = pic.size();
    if let Some((tc, _, to)) = r.cough.filter(|c| t >= c.0) {
        let u = ((t - tc) / ((SLAP - COUGH) * r.beat)).clamp(0.0, 1.0);
        for (i, off) in OFFS.into_iter().enumerate() {
            // each on its own way, together at the end
            let v = (u * 1.12 - 0.02 * i as f64).clamp(0.0, 1.0);
            let q = [lerp(SLOT, to[0], v), lerp(y, to[1], v)];
            let hh = lerp(TOP, R, v) + 5.6 * v * (1.0 - v);
            let c = px(f.cam, q, hh);
            let wide = pic.size().0 as f64 / STRIPS as f64;
            let apart = 1.0 + 2.3 * dmath::sin(PI * v);
            let dx = (i as f64 - 2.5) * wide * apart;
            let dy = off * (1.0 + 5.0 * dmath::sin(PI * v))
                + 7.0 * dmath::sin(PI * v) * dmath::sin(t * 13.0 + 1.7 * i as f64);
            let th = (1.0 - v) * 5.0 * (rnd(i as u64, 3) - 0.5) + if i == WRONG { PI } else { 0.0 };
            strip_of(&pic, i).draw(arr, (c.0 + dx, c.1 + dy), (1.0, 1.0), th, 1.0);
        }
        return;
    }
    let slot = r.strips.len();
    for (i, &ts) in r.strips.iter().enumerate().take(slot.min(STRIPS)) {
        if t < ts {
            continue;
        }
        // it slides out, sways, and hangs there; the cough sucks it back
        let out = ss(0.0, 0.2, t - ts);
        let back = ss(COUGH - 0.12 / r.beat, COUGH, r.b(t));
        let len = (h as f64 * out * (1.0 - back)).round();
        if len < 2.0 {
            continue;
        }
        // (never so near the front corner that the strips fall behind the health bars)
        let u = (0.5 - y / (2.0 * HALF)).clamp(0.5, 0.74) + (i as f64 - 2.5) * 0.066;
        let c = on(u, 0.74);
        let sway = 0.1 * dmath::sin(t * 5.0 + i as f64) * (0.4 + (1.0 - (t - ts) / 0.8).max(0.0));
        let s = strip_of(&pic, i);
        let (w, _) = s.size();
        // the end that came out first is at the bottom
        for row in 0..len as i64 {
            let src = if i == WRONG {
                len as i64 - 1 - row
            } else {
                h as i64 - len as i64 + row
            };
            let dx = (sway * row as f64).round() as i64;
            for x in 0..w as i64 {
                let q = s.get(x, src);
                put(arr, c.0 as i64 - w as i64 / 2 + x + dx, c.1 as i64 + row, q.0, q.1);
            }
        }
    }
}

/// Bits of paper out of the slot while it shreds; sparks and smoke when it jams.
fn scraps(r: &Run, p: &PictureCtx, arr: &mut Img<f32>, f: &FrameCtx<'_>, k: usize, at: &impl Fn(f64, f64, f64) -> P2) {
    let t = f.t;
    if let Some((ti, y)) = r.inn.filter(|i| t >= i.0) {
        let stop = 1.6 * r.beat;
        for i in 0..26u64 {
            let born = stop * i as f64 / 26.0;
            let a = t - ti - born;
            if !(0.0..0.55).contains(&a) {
                continue;
            }
            let c = at(SLOT, y + 1.1 * (rnd(i, 1) - 0.5), TOP);
            let q = (
                c.0 + (rnd(i, 2) - 0.6) * 170.0 * a,
                c.1 - (90.0 + 110.0 * rnd(i, 3)) * a + 330.0 * a * a,
            );
            let col = [PAPER_LIGHT, p.col[1 - k], WHITE][i as usize % 3];
            let turn = t * 14.0 + i as f64;
            let (dx, dy) = (3.6 * dmath::cos(turn), 2.0 * dmath::sin(turn));
            line(arr, (q.0 - dx, q.1 - dy), (q.0 + dx, q.1 + dy), 4.2, INK, 0.7);
            line(arr, (q.0 - dx, q.1 - dy), (q.0 + dx, q.1 + dy), 2.6, col, 1.0);
        }
    }
    let Some((tj, q)) = r.jam.filter(|j| t >= j.0) else {
        return;
    };
    let c = at(SLOT, q[1], TOP + 0.1);
    let s = t - tj;
    for i in 0..30u64 {
        let born = 0.55 * rnd(i, 1) * rnd(i, 2);
        let a = s - born;
        if !(0.0..0.34).contains(&a) {
            continue;
        }
        let g = PI * (0.95 + 1.1 * rnd(i, 3));
        let v = 150.0 + 190.0 * rnd(i, 4);
        let pos = |a: f64| {
            (
                c.0 + 18.0 * dmath::cos(g) + v * a * dmath::cos(g),
                c.1 + v * a * dmath::sin(g) + 300.0 * a * a,
            )
        };
        let col = mix([255.0, 246.0, 190.0], [255.0, 168.0, 50.0], a / 0.34);
        line(arr, pos((a - 0.035).max(0.0)), pos(a), 2.4, col, 1.0 - 0.6 * a / 0.34);
    }
    if r.cough.is_none_or(|c| t < c.0) && t < r.over() {
        for i in 0..5u64 {
            let a = ((s / 0.9) + i as f64 / 5.0).rem_euclid(1.0);
            if s < 0.9 * i as f64 / 5.0 {
                continue;
            }
            let q = (
                c.0 + 16.0 * (rnd(i, 7) - 0.5) + 6.0 * dmath::sin(a * 5.0 + i as f64),
                c.1 - 26.0 - 44.0 * a,
            );
            puff(arr, q, 3.0 + 6.0 * a, 0.85 * (1.0 - a));
        }
    }
}

/// Over everything: PAPER JAM!, and the slap.
pub(super) fn over(runs: &[Run], arr: &mut Img<f32>, f: &FrameCtx<'_>) {
    let t = f.t;
    let Some(r) = at_t(runs, t) else { return };
    if let Some((tj, _)) = r.jam.filter(|j| t >= j.0) {
        let a = t - tj;
        let life = 1.35 * r.beat;
        if a < life && t < r.over() {
            let big = if a < 0.1 { lerp(1.6, 1.0, a / 0.1) } else { 1.0 };
            let c = px(f.cam, [-0.85, -0.75], 0.0);
            // it blinks with the lamp
            let col = if (t * 5.0).fract() < 0.6 {
                [[255.0, 110.0, 104.0], STAMP]
            } else {
                [RED[2], RED[3]]
            };
            word(arr, "PAPER JAM!", c, 4, -0.07, big, col, 1.0 - ss(0.88, 1.0, a / life));
        }
    }
    if let Some((ts, q)) = r.slap.filter(|s| t >= s.0) {
        let a = t - ts;
        let c = px(f.cam, q, R);
        if a < 0.26 {
            star(arr, c, 30.0, 88.0, 16, a / 0.26, (ts * 60.0) as u64, WHITE);
        }
        let b = a / r.beat - STAY;
        if (0.0..TURN + 0.3).contains(&b) {
            glint(
                arr,
                (c.0 + 14.0, c.1 - 16.0),
                12.0 * dmath::sin(PI * b / (TURN + 0.3)),
                1.0,
            );
        }
    }
}
