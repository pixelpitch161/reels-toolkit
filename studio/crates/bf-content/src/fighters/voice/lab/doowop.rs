//! DOO-WOP (`bf_sim::brain::voice::doowop`) in the picture: three backing singers, small Voices, slide in behind the
//! Voice from the left and fire their words at the enemy, DOO and WOP in turn, then the three beam SH-BOOM! onto it
//! together; they slide back off. It is karaoke neon: rims of cyan, gold and pink neon, words of neon tubes, a
//! pool of their light under each.
//!
//! The singers stand where the engine puts them ([`spots`], the same rule), following the Voice a moment late; the
//! words fly from where their singer stood to the enemy as it is, arriving when the engine says they hit.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::bold::{floor, light};
use bf_picture::camera::{Cam, V3};
use bf_picture::config::{BAYER, H, W};
use bf_picture::font;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, FrameCtx};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::{D, U, W2, WHITE, mix, ss, vfx};
use vfx::P2;

// ------------------------------------------------------------------ the engine's numbers

/// Where the singers stand round the Voice (across, toward the camera), as the engine's `SPOTS`.
const SPOTS: [(f64, f64); 3] = [(-1.35, -1.0), (0.0, -2.0), (1.35, -1.0)];
/// Beats from the singers in place to SH-BOOM!'s landing.
const BOOM_AT: f64 = 7.0;

// ------------------------------------------------------------------ the picture's

/// A singer's size against a ball's (the engine's `SINGER_R` over a ball's radius).
const SR: f64 = 0.7;
/// Seconds each singer follows the Voice behind.
const LAG: [f64; 3] = [0.1, 0.16, 0.22];
/// Beats from the singers in place to when they slide off, and to when they are gone.
const OFF0: f64 = 7.4;
const OFF1: f64 = 8.2;
/// How far to the left they slide in from (ring units across the screen).
const SLIDE: f64 = 3.2;
/// How high a word flies from its singer, and where it meets the enemy.
const H_FROM: f64 = 2.0 * R * SR + 0.12;
const H_TO: f64 = 0.85;
/// How much higher SH-BOOM! leaves from, and how high its arc goes.
const BOOM_RISE: f64 = 0.4;
const BOOM_ARC: f64 = 0.9;
/// Seconds a hit's burst lasts, and SH-BOOM!'s.
const HIT_LIFE: f64 = 0.28;
const BOOM_LIFE: f64 = 0.55;
/// The dark edge round a ball.
const INK: V3 = [22.0, 14.0, 30.0];
/// The words.
const WORDS: [&str; 3] = ["DOO", "WOP", "SH-BOOM!"];
/// The depth the words are drawn at: in front of everything, so no ball hides them.
const TOP: f64 = 0.0;
/// SH-BOOM!'s font size in flight (pixels a font pixel), and as it swells where it struck.
const BOOM_SC: i64 = 3;
const BOOM_SWELL: i64 = 4;

fn add(a: W2, b: W2) -> W2 {
    [a[0] + b[0], a[1] + b[1]]
}

fn mul(a: W2, s: f64) -> W2 {
    [a[0] * s, a[1] * s]
}

fn lerp2(a: W2, b: W2, u: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}

/// Where the three singers stand round the Voice at `p` (the engine's rule), inside `lim` of the middle.
fn spots(p: W2, lim: f64) -> [W2; 3] {
    SPOTS.map(|(ou, od)| {
        let q = add(p, add(mul(U, ou), mul(D, od)));
        [q[0].clamp(-lim, lim), q[1].clamp(-lim, lim)]
    })
}

// ------------------------------------------------------------------ the colours

/// The karaoke neon's colours.
struct Pal {
    /// The singers' rims (their neon, and the light under each), and their glass.
    rims: [V3; 3],
    glass: V3,
    /// A word's letters (top and bottom, by singer) and outline; SH-BOOM!'s letters top, middle, bottom, outline.
    ink: [[V3; 2]; 3],
    out: [V3; 3],
    boom_ink: [V3; 3],
    boom_out: V3,
    /// The strength of the light on the floor under each singer.
    pool_k: f64,
    /// What a hit gives off.
    spark: [V3; 3],
    boom_spark: V3,
}

const CYAN: V3 = [70.0, 190.0, 255.0];
const GOLD: V3 = [255.0, 210.0, 60.0];
const PINK: V3 = [255.0, 70.0, 200.0];

const PAL: Pal = Pal {
    rims: [CYAN, GOLD, PINK],
    glass: [226.0, 222.0, 240.0],
    ink: [
        [WHITE, [170.0, 226.0, 255.0]],
        [WHITE, [255.0, 236.0, 150.0]],
        [WHITE, [255.0, 170.0, 230.0]],
    ],
    out: [[40.0, 150.0, 255.0], [255.0, 170.0, 20.0], [255.0, 40.0, 170.0]],
    boom_ink: [WHITE, [255.0, 196.0, 238.0], [255.0, 96.0, 214.0]],
    boom_out: [24.0, 150.0, 255.0],
    pool_k: 0.35,
    spark: [CYAN, GOLD, PINK],
    boom_spark: PINK,
};

// ------------------------------------------------------------------ the fight's events

/// A word the singers fire.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shot {
    /// Which word (the last is SH-BOOM!), which singer, the word (0 DOO, 1 WOP, 2 SH-BOOM!).
    n: usize,
    i: usize,
    word: usize,
    /// When it flies and when it arrives.
    t: f64,
    arrive: f64,
    /// When and where it hit, and whether it hurt.
    hit: Option<(f64, W2, bool)>,
}

/// One DOO-WOP.
#[derive(Clone, Debug)]
pub(super) struct Run {
    /// When the singers start in, when they are in place, the beat, how far out they may stand, when it ended.
    t_go: f64,
    t0: f64,
    beat: f64,
    lim: f64,
    shots: Vec<Shot>,
}

/// Reads one of DOO-WOP's events into `runs`.
pub(super) fn read(runs: &mut Vec<Run>, e: &Event) {
    let t = e.t;
    match e.kind.as_str() {
        "vd_start" => runs.push(Run {
            t_go: e.f(3),
            t0: e.f(4),
            beat: e.f(5).max(0.1),
            lim: e.f(6),
            shots: Vec::new(),
        }),
        "vd_shot" => {
            if let Some(r) = runs.last_mut() {
                r.shots.push(Shot {
                    n: e.i(3).max(0) as usize,
                    i: e.i(4).clamp(0, 2) as usize,
                    word: e.i(5).clamp(0, 2) as usize,
                    t,
                    arrive: e.f(8),
                    hit: None,
                });
            }
        }
        "vd_hit" => {
            if let Some(r) = runs.last_mut() {
                let n = e.i(3).max(0) as usize;
                if let Some(s) = r.shots.iter_mut().find(|s| s.n == n) {
                    s.hit = Some((t, [e.f(4), e.f(5)], e.i(8) != 0));
                }
            }
        }
        _ => {}
    }
}

impl Run {
    /// The time of beat `b` of the special (0: the singers in place).
    fn tb(&self, b: f64) -> f64 {
        self.t0 + b * self.beat
    }

    /// How far in the singers are: 0 off, 1 in place.
    fn io(&self, t: f64) -> f64 {
        ss(self.t_go, self.t0, t) * (1.0 - ss(self.tb(OFF0), self.tb(OFF1), t))
    }

    /// Whether it shows at `t`.
    fn shown(&self, t: f64) -> bool {
        t >= self.t_go && t < self.tb(OFF1) + HIT_LIFE.max(BOOM_LIFE)
    }

    /// Singer `i`'s spot on the floor at `t` (following the Voice, `k`, a moment late; sliding in from the left).
    fn spot(&self, p: &PictureCtx, k: usize, i: usize, t: f64) -> W2 {
        let ta = (t - LAG[i]).max(self.t0).min(p.t_ko);
        let v = p.run.p(p.sim_i(ta), k);
        let base = spots(v, self.lim)[i];
        let io = self.io(t);
        let slid = 1.0 - io;
        add(base, mul(U, -SLIDE * slid * slid))
    }

    /// Singer `i`'s bob on the beat.
    fn bob(&self, i: usize, t: f64) -> f64 {
        let u = (t - self.t0) / self.beat + 0.34 * i as f64;
        0.1 * dmath::sin(dmath::PI * u).abs()
    }

    /// How brightly singer `i` flashes as it sings (1 as a word leaves it).
    fn flash(&self, i: usize, t: f64) -> f64 {
        self.shots
            .iter()
            .filter(|s| (s.i == i || s.word == 2) && s.t <= t && t - s.t < 0.16)
            .map(|s| 1.0 - (t - s.t) / 0.16)
            .fold(0.0, f64::max)
    }
}

// ------------------------------------------------------------------ drawing

/// A singer's ball: glass of `glass` tinted by its rim's colour, the Voice's mic inside, its rim, a dark edge and a
/// highlight, as the fighters' balls are drawn; hidden behind what stands in front and in front of what is behind.
/// Returns its centre on the screen, radius in pixels and depth.
fn ball(
    arr: &mut Img<f32>,
    depth: &mut Img<f32>,
    p: &PictureCtx,
    cam: &Cam,
    k: usize,
    q: W2,
    lift: f64,
    rim: V3,
    glass: V3,
    a: f64,
    flash: f64,
) -> Option<(P2, f64, f64)> {
    let rr = R * SR;
    let c = vfx::at(cam, q[0], q[1], rr + lift);
    if a <= 0.01 || c.ppu <= 0.0 || !(c.s.0.is_finite() && c.s.1.is_finite()) {
        return None;
    }
    let rp = rr * c.ppu * (1.0 + 0.08 * flash);
    if rp < 2.0 {
        return None;
    }
    let tone: V3 = std::array::from_fn(|ch| rim[ch] * 0.3 + glass[ch] * 0.7);
    let rimc = rim.map(|v| (v * (0.95 + 0.45 * flash) + 70.0 * flash).clamp(0.0, 255.0));
    let rim_in = (1.0 - 1.7 / rp) * (1.0 - 1.7 / rp);
    let edge_out = (1.0 + 1.2 / rp) * (1.0 + 1.2 / rp);
    let spec_r = (1.6 / rp) * (1.6 / rp) + 0.014;
    // the mic: the Voice's own sprite, drawn at the size the cache holds and read smaller
    let (yc, sw, roll) = p.view[k];
    let yaw = yc + sw * dmath::sin(1.25 * q[0] + 0.45 * q[1]);
    let want = rp * 0.8;
    let held = want.round().clamp(12.0, 30.0);
    let spr = p.sprite(k, held, yaw, roll);
    let f = want / held;
    let sn = spr.h as f64;
    let ri = rp.ceil() as i64 + 2;
    let (cx, cy) = (c.s.0.round() as i64, c.s.1.round() as i64);
    for y in (cy - ri).max(0)..(cy + ri + 1).min(H as i64) {
        for x in (cx - ri).max(0)..(cx + ri + 1).min(W as i64) {
            let (fx, fy) = (x as f64 + 0.5 - c.s.0, y as f64 + 0.5 - c.s.1);
            let (dx, dy) = (fx / rp, fy / rp);
            let d2 = dx * dx + dy * dy;
            if d2 > edge_out {
                continue;
            }
            let (xu, yu) = (x as usize, y as usize);
            if !vfx::shows(depth, xu, yu, c.z) {
                continue;
            }
            let px = arr.px_mut(xu, yu);
            let was: V3 = [f64::from(px[0]), f64::from(px[1]), f64::from(px[2])];
            let col = if d2 > 1.0 {
                mix(was, INK, 0.8)
            } else if d2 > rim_in {
                rimc
            } else {
                let nz = (1.0 - d2).sqrt();
                let lam = (-0.25 * dx - 0.55 * dy + nz * 0.6).clamp(0.0, 1.0);
                let band = (lam * 4.0 + BAYER[yu % 4][xu % 4] * 0.9).floor() / 4.0;
                let mut col = mix(was, tone.map(|v| v * (0.7 + 0.36 * band)), 0.88);
                let (sx, sy) = (sn / 2.0 + fx / f, sn / 2.0 + fy / f);
                if sx >= 0.0 && sy >= 0.0 && sx < sn && sy < sn {
                    let s = spr.px(sx as usize, sy as usize);
                    if s[3] > 0 {
                        col = [s[0], s[1], s[2]].map(|v| (f64::from(v) * 1.06).min(255.0));
                    }
                }
                if (dx + 0.38) * (dx + 0.38) + (dy + 0.5) * (dy + 0.5) < spec_r {
                    col = [255.0, 252.0, 244.0];
                }
                col
            };
            for ch in 0..3 {
                px[ch] = (was[ch] + (col[ch] - was[ch]) * a) as f32;
            }
            if a > 0.5 {
                depth.px_mut(xu, yu)[0] = c.z as f32;
            }
        }
    }
    Some((c.s, rp, c.z))
}

/// The text `s` centred at `c` in the font at `sc` pixels a font pixel, hidden behind what stands in front (depth
/// `z`): an outline a pixel wide first, then the letters, coloured from `ink` top to bottom.
pub(super) fn word(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    s: &str,
    c: P2,
    z: f64,
    sc: i64,
    ink: [V3; 3],
    out: V3,
    a: f64,
) {
    if a <= 0.01 {
        return;
    }
    let n = s.chars().count() as i64;
    let (w, h) = (6 * sc * n - sc, 7 * sc);
    let (x0, y0) = ((c.0 - w as f64 / 2.0).round(), (c.1 - h as f64 / 2.0).round());
    let cells: Vec<(i64, i64, usize)> = s
        .chars()
        .enumerate()
        .flat_map(|(ci, ch)| {
            let g = font::glyph(ch);
            (0..7).flat_map(move |gy| {
                (0..5).filter_map(move |gx| {
                    g.filter(|g| g[gy][gx])
                        .map(|_| ((ci as i64 * 6 + gx as i64) * sc, gy as i64 * sc, gy))
                })
            })
        })
        .collect();
    for &(x, y, _) in &cells {
        for dy in -1..=sc {
            for dx in -1..=sc {
                let q = (x0 + (x + dx) as f64, y0 + (y + dy) as f64);
                vfx::pix(arr, depth, q, z, out, a * 0.9);
            }
        }
    }
    for &(x, y, row) in &cells {
        let u = row as f64 / 6.0;
        let col = if u < 0.5 {
            mix(ink[0], ink[1], u * 2.0)
        } else {
            mix(ink[1], ink[2], u * 2.0 - 1.0)
        };
        for dy in 0..sc {
            for dx in 0..sc {
                let q = (x0 + (x + dx) as f64, y0 + (y + dy) as f64);
                vfx::pix(arr, depth, q, z, col, a);
            }
        }
    }
}

/// Where to centre the text `s` at `sc` pixels a font pixel, near `c`, so that all of it is on the screen.
pub(super) fn fit(c: P2, s: &str, sc: i64) -> P2 {
    let n = s.chars().count() as f64;
    let (hw, hh) = ((6.0 * n - 1.0) * sc as f64 / 2.0 + 3.0, 3.5 * sc as f64 + 3.0);
    (c.0.clamp(hw, W as f64 - hw), c.1.clamp(hh, H as f64 - hh))
}

/// A burst of `n` rays at `c` (`u` 0 to 1 of its life), each `len` pixels at most, in `col` with a white heart.
pub(super) fn burst(
    arr: &mut Img<f32>,
    depth: &Img<f32>,
    c: P2,
    z: f64,
    u: f64,
    n: usize,
    len: f64,
    col: V3,
    turn: f64,
) {
    let reach = len * (0.35 + 0.65 * (1.0 - (1.0 - u) * (1.0 - u)));
    let a = 1.0 - u;
    for r in 0..n {
        let ang = TAU * r as f64 / n as f64 + turn;
        let (dx, dy) = (dmath::cos(ang), dmath::sin(ang) * 0.8);
        let r0 = reach * 0.35;
        let p0 = (c.0 + dx * r0, c.1 + dy * r0);
        let p1 = (c.0 + dx * reach, c.1 + dy * reach);
        vfx::streak(arr, depth, p0, p1, z, col, 1.2 * a);
    }
    if u < 0.4 {
        vfx::dot(arr, depth, c, z, WHITE, 1.0 - u / 0.4);
    }
}

/// The floor under DOO-WOP at `c.t`: the singers' shadows, their light, the hits' rings and SH-BOOM!'s shock.
pub(super) fn canvas(runs: &[Run], p: &PictureCtx, k: usize, ic: &mut [V3], c: &CanvasCtx<'_>) {
    let t = c.t.min(p.t_ko);
    for r in runs.iter().filter(|r| r.shown(t)) {
        let pl = &PAL;
        let io = r.io(t);
        let at: [W2; 3] = std::array::from_fn(|i| r.spot(p, k, i, t));
        if io > 0.01 {
            for (i, q) in at.iter().enumerate() {
                floor::disc(ic, c, q[0], q[1], 0.6, light(pl.rims[i]), pl.pool_k * io);
                floor::shade(ic, c, q[0], q[1], R * SR * 1.1, 0.4 * io);
            }
        }
        for s in &r.shots {
            let Some((th, hq, _)) = s.hit else {
                continue;
            };
            let age = t - th;
            if s.word == 2 {
                if (0.0..BOOM_LIFE).contains(&age) {
                    let u = age / BOOM_LIFE;
                    let rad = 0.3 + 1.9 * (1.0 - (1.0 - u) * (1.0 - u));
                    floor::ring(ic, c, hq[0], hq[1], rad, 0.13, light(pl.boom_spark), 1.1 * (1.0 - u));
                    if u < 0.35 {
                        floor::disc(ic, c, hq[0], hq[1], 0.8, light(pl.boom_spark), 0.8 * (1.0 - u / 0.35));
                    }
                }
            } else if (0.0..HIT_LIFE).contains(&age) {
                let u = age / HIT_LIFE;
                floor::ring(
                    ic,
                    c,
                    hq[0],
                    hq[1],
                    0.2 + 0.45 * u,
                    0.06,
                    light(pl.spark[s.i]),
                    0.6 * (1.0 - u),
                );
            }
        }
    }
}

/// DOO-WOP over the ring at `f.t`: the singers, the words on their way, SH-BOOM!'s beams, the bursts where they hit.
pub(super) fn over(
    runs: &[Run],
    p: &PictureCtx,
    k: usize,
    f: &FrameCtx<'_>,
    fr: &mut Frame,
    arr: &mut Img<f32>,
    depth: &mut Img<f32>,
) {
    let t = f.t.min(p.t_ko);
    let cam = f.cam;
    let o = 1 - k;
    for r in runs.iter().filter(|r| r.shown(t)) {
        let pl = &PAL;
        let io = r.io(t);
        let at: [W2; 3] = std::array::from_fn(|i| r.spot(p, k, i, t));
        // the singers, the far ones first
        let mut order: Vec<usize> = (0..3).collect();
        order.sort_by(|&a, &b| (at[a][0] + at[a][1]).total_cmp(&(at[b][0] + at[b][1])));
        let mut tops: [Option<(P2, f64, f64)>; 3] = [None; 3];
        for i in order {
            let fl = r.flash(i, t);
            let lift = r.bob(i, t);
            let drawn = ball(arr, depth, p, cam, k, at[i], lift, pl.rims[i], pl.glass, io, fl);
            if let Some((s, rp, z)) = drawn {
                tops[i] = Some(((s.0, s.1 - rp), rp, z));
                fr.glow(s.0, s.1, rp * 2.3, pl.rims[i], (0.32 + 0.4 * fl) * io);
            }
        }
        // the words on their way
        for s in &r.shots {
            if !(s.t <= t && t < s.arrive) {
                continue;
            }
            let q = ((t - s.t) / (s.arrive - s.t).max(1e-6)).clamp(0.0, 1.0);
            let from = r.spot(p, k, s.i, s.t);
            let foe = p.run.p(p.sim_i(t), o);
            let way = [foe[0] - from[0], foe[1] - from[1]];
            let len = dmath::hypot(way[0], way[1]).max(1e-6);
            let to = add(foe, mul(way, -R * 0.75 / len));
            let big = s.word == 2;
            let pos = |q: f64| {
                let e = 1.0 - (1.0 - q) * (1.0 - q) * 0.35;
                let g = lerp2(from, to, q * e);
                // SH-BOOM! leaves from above the middle singer and arcs high before it dives at the enemy
                let (h0, arc) = if big {
                    (H_FROM + BOOM_RISE, BOOM_ARC)
                } else {
                    (H_FROM, 0.25)
                };
                let h = h0 + (H_TO - h0) * q + arc * dmath::sin(dmath::PI * q);
                (g, h)
            };
            let (g, h) = pos(q);
            let c = vfx::at(cam, g[0], g[1], h);
            if c.ppu <= 0.0 {
                continue;
            }
            if big {
                let at = fit(c.s, WORDS[2], BOOM_SC);
                // the three beams meet on the word
                for (i, top) in tops.iter().enumerate() {
                    if let Some((st, _, z)) = top {
                        let (w, core) = (4.0, 1.0);
                        vfx::seg(arr, depth, *st, at, z.min(c.z), w, pl.rims[i], 0.35 * io);
                        vfx::seg(
                            arr,
                            depth,
                            *st,
                            at,
                            z.min(c.z),
                            core,
                            mix(pl.rims[i], WHITE, 0.6),
                            0.9 * io,
                        );
                    }
                }
                fr.glow(at.0, at.1, 48.0, pl.boom_spark, 0.7);
                word(arr, depth, WORDS[2], at, TOP, BOOM_SC, pl.boom_ink, pl.boom_out, 1.0);
            } else {
                let ink = [pl.ink[s.i][0], pl.ink[s.i][0], pl.ink[s.i][1]];
                // a trail behind it
                for (j, back) in [0.16, 0.08].iter().enumerate() {
                    if q > *back {
                        let (gb, hb) = pos(q - back);
                        let cb = vfx::at(cam, gb[0], gb[1], hb);
                        let a = if j == 0 { 0.18 } else { 0.35 };
                        let wb = fit(cb.s, WORDS[s.word], 2);
                        word(arr, depth, WORDS[s.word], wb, TOP, 2, [pl.out[s.i]; 3], pl.out[s.i], a);
                    }
                }
                fr.glow(c.s.0, c.s.1, 16.0, pl.rims[s.i], 0.45);
                let at = fit(c.s, WORDS[s.word], 2);
                word(arr, depth, WORDS[s.word], at, TOP, 2, ink, pl.out[s.i], 1.0);
            }
        }
        // where they hit
        for s in &r.shots {
            let Some((th, hq, _)) = s.hit else {
                continue;
            };
            let age = t - th;
            let big = s.word == 2;
            let life = if big { BOOM_LIFE } else { HIT_LIFE };
            if !(0.0..life).contains(&age) {
                continue;
            }
            let u = age / life;
            let c = vfx::at(cam, hq[0], hq[1], if big { 0.75 } else { H_TO });
            if c.ppu <= 0.0 {
                continue;
            }
            if big {
                burst(arr, depth, c.s, c.z - 0.3, u, 14, 34.0, pl.boom_spark, 0.2);
                fr.glow(c.s.0, c.s.1, 30.0 + 30.0 * u, pl.boom_spark, 0.9 * (1.0 - u));
                // the word stays a moment where it struck, swelling as it fades, and springs back a little toward
                // the singers: the hit numbers stand on the enemy's other side
                let sw = if u < 0.5 { BOOM_SC } else { BOOM_SWELL };
                let me = p.run.p(p.sim_i(t), k);
                let toward = if vfx::at(cam, me[0], me[1], R).s.0 < c.s.0 {
                    -1.0
                } else {
                    1.0
                };
                let half = (6.0 * 8.0 - 1.0) * sw as f64 / 2.0;
                let cx = c.s.0 + toward * (half + 0.9 * R * c.ppu) * ss(0.0, 0.3, u);
                let at = fit((cx, c.s.1 - 14.0 - 12.0 * u), WORDS[2], sw);
                word(
                    arr,
                    depth,
                    WORDS[2],
                    at,
                    TOP,
                    sw,
                    pl.boom_ink,
                    pl.boom_out,
                    (1.0 - u) * 1.2,
                );
            } else {
                burst(arr, depth, c.s, c.z - 0.3, u, 6, 11.0, pl.spark[s.i], s.n as f64 * 0.7);
                fr.glow(c.s.0, c.s.1, 12.0, pl.rims[s.i], 0.5 * (1.0 - u));
            }
        }
    }
}

/// How the Voice bobs on the beat while its singers sing, at `t` (0 when no DOO-WOP is under way).
pub(super) fn lead_bob(runs: &[Run], t: f64) -> f64 {
    runs.iter()
        .find(|r| r.t0 <= t && t < r.tb(BOOM_AT + 0.5))
        .map_or(0.0, |r| 0.06 * dmath::sin(dmath::PI * (t - r.t0) / r.beat).abs())
}
