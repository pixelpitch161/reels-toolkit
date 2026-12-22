//! BAD EDIT, the BASS RECORDER's level 3 special, in the picture (`bf_sim::brain::recorder::edit` fights it): the picture itself is the
//! tape. A dashed line is drawn over the enemy, giant shears with two recorders for handles close on it, and the floor, the ropes
//! and the enemy are cut in two along it. The two halves hop about on the lips of the cut, reach for each other and miss, until
//! white splicing tape slaps them together, crooked, and for a bar the enemy skips.
//!
//! It is cut after the post, out of the finished picture, so whatever the enemy wears is cut with it.

use std::cell::RefCell;

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::bold::px::Surface;
use bf_picture::camera::V3;
use bf_picture::config::{H, W};
use bf_picture::img::Img;
use bf_picture::look::{DrawnBall, FrameCtx};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::tape::{
    self, BRASS, CREAM, INK, Made, PEAR, PEAR_DARK, Sign, Sprites, W2, WHITE, back_out, lerp, mix, sq, ss, stamp,
};
use super::vfx::{self, P2};

// the engine's numbers (bf_sim::brain::recorder::edit)
const SNIP: f64 = 2.0;
const BONKS: [f64; 2] = [3.0, 4.5];
const TAPE: f64 = 6.0;

const YELLOW: V3 = [255.0, 214.0, 40.0];
const STEEL: V3 = [196.0, 210.0, 226.0];
const STEEL_DARK: V3 = [98.0, 114.0, 140.0];
/// How wide the cut opens in the middle, in pixels; where it ends (past the ropes); how far the loose half slips along it.
const GAP: f64 = 26.0;
const LONG: f64 = 212.0;
const SLIP: f64 = 9.0;
/// How far from the cut the picture moves as one piece, and where it stands still again.
const STIFF: f64 = 100.0;
const STILL: f64 = 205.0;
/// How far off the halves are glued, in pixels.
const CROOKED: f64 = 5.0;
/// Beats after the tape until the enemy is whole again.
const HEALS: f64 = 4.4;

/// One BAD EDIT.
#[derive(Clone, Debug)]
pub(super) struct Run {
    t0: f64,
    beat: f64,
    at: W2,
    /// Which side of the enemy the recorder stands on: 1 right, -1 left. That half of the picture keeps still.
    side: f64,
    snip: Option<f64>,
    bonks: Vec<f64>,
    tape: Option<f64>,
    skips: Vec<(f64, W2, W2)>,
    broke: Option<f64>,
}

/// Reads one event into the runs.
pub(super) fn read(runs: &mut Vec<Run>, p: &PictureCtx, k: usize, e: &Event) {
    if e.kind == "be_start" {
        let (t0, beat, at) = (e.f(3), e.f(4).max(0.1), [e.f(5), e.f(6)]);
        // where it will stand when it cuts
        let me = p.run.p(p.sim_i(t0 + SNIP * beat), k);
        let across = (me[0] - at[0]) * tape::U[0] + (me[1] - at[1]) * tape::U[1];
        runs.push(Run {
            t0,
            beat,
            at,
            side: if across >= 0.0 { 1.0 } else { -1.0 },
            snip: None,
            bonks: Vec::new(),
            tape: None,
            skips: Vec::new(),
            broke: None,
        });
        return;
    }
    let Some(r) = runs.last_mut() else {
        return;
    };
    match e.kind.as_str() {
        "be_snip" => r.snip = Some(e.t),
        "be_bonk" => r.bonks.push(e.t),
        "be_tape" => r.tape = Some(e.t),
        "be_skip" => r.skips.push((e.t, [e.f(3), e.f(4)], [e.f(5), e.f(6)])),
        "be_break" => r.broke = Some(e.t),
        _ => {}
    }
}

impl Run {
    fn b(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }

    /// When the cut closes: taped, let go, or the fight over.
    fn closes(&self, p: &PictureCtx) -> f64 {
        self.tape.or(self.broke).unwrap_or(f64::MAX).min(p.t_ko)
    }

    /// How far open the cut is at `t`, 0 to 1 and a little more.
    fn open(&self, p: &PictureCtx, t: f64) -> f64 {
        let Some(ts) = self.snip.filter(|&ts| t >= ts) else {
            return 0.0;
        };
        let shut = self.closes(p);
        let o = back_out((t - ts) / 0.30);
        // the bumps close it a little
        let bump: f64 = self
            .bonks
            .iter()
            .filter(|&&tb| t >= tb)
            .map(|&tb| 0.22 * dmath::exp(-9.0 * (t - tb)) * dmath::sin(26.0 * (t - tb)))
            .sum();
        (o + bump) * (1.0 - ss(0.0, 0.10, t - shut))
    }

    /// Whether the enemy is in two at `t`.
    fn apart(&self, p: &PictureCtx, t: f64) -> bool {
        self.snip.is_some_and(|ts| t >= ts) && t < self.closes(p)
    }

    /// How crooked it is glued at `t`, in pixels.
    fn crooked(&self, t: f64) -> f64 {
        let Some(ts) = self.tape.filter(|&ts| t >= ts) else {
            return 0.0;
        };
        if (t - ts) / self.beat > HEALS { 0.0 } else { CROOKED }
    }
}

/// The run at `t`, from its first beat until the enemy is whole again.
fn at_t(runs: &[Run], t: f64) -> Option<&Run> {
    runs.iter()
        .rev()
        .find(|r| r.t0 <= t)
        .filter(|r| r.tape.or(r.broke).is_none_or(|g| t < g + (HEALS + 0.6) * r.beat))
}

/// Whether the enemy's HP number is put away: it is in two.
pub(super) fn hides_hp(runs: &[Run], p: &PictureCtx, t: f64) -> bool {
    at_t(runs, t).is_some_and(|r| r.apart(p, t))
}

/// The cut's place on the screen: a point it goes through, the way it runs (up the screen), the way the loose half goes.
struct Line {
    c: P2,
    l: P2,
    n: P2,
}

impl Line {
    fn new(r: &Run, c: P2) -> Line {
        let k = std::f64::consts::FRAC_1_SQRT_2;
        Line {
            c,
            l: (r.side * k, -k),
            n: (-r.side * k, -k),
        }
    }

    /// Along the cut and across it.
    fn sn(&self, x: f64, y: f64) -> (f64, f64) {
        let (dx, dy) = (x - self.c.0, y - self.c.1);
        (dx * self.l.0 + dy * self.l.1, dx * self.n.0 + dy * self.n.1)
    }

    fn at(&self, s: f64, n: f64) -> P2 {
        (
            self.c.0 + s * self.l.0 + n * self.n.0,
            self.c.1 + s * self.l.1 + n * self.n.1,
        )
    }
}

// ------------------------------------------------------------------ the floor behind the enemy

/// The canvas round the enemy, as it was before the ball stood on it: the frame it is of, its corner, its pixels.
struct Behind {
    t: f64,
    x: i64,
    y: i64,
    img: Img<f32>,
}

thread_local! {
    static BEHIND: RefCell<Option<Behind>> = const { RefCell::new(None) };
    /// Where the ropes cross the cut in the frame of a time.
    static ROPES: RefCell<(f64, Vec<f64>)> = const { RefCell::new((-1.0, Vec::new())) };
}

/// Keeps the floor under the enemy while it is in two: the hops show it.
pub(super) fn overlay(runs: &[Run], p: &PictureCtx, f: &FrameCtx<'_>, arr: &Img<f32>) {
    let Some(r) = at_t(runs, f.t).filter(|r| r.apart(p, f.t)) else {
        return;
    };
    let c = vfx::at(f.cam, r.at[0], r.at[1], R).s;
    let half = 64i64;
    let (x, y) = (c.0.round() as i64 - half, c.1.round() as i64 - half);
    let n = (2 * half) as usize;
    let mut img = Img::new(n, n, 3);
    for yy in 0..n {
        for xx in 0..n {
            let (sx, sy) = (x + xx as i64, y + yy as i64);
            if sx >= 0 && sy >= 0 && sx < W as i64 && sy < H as i64 {
                img.px_mut(xx, yy).copy_from_slice(arr.px(sx as usize, sy as usize));
            }
        }
    }
    BEHIND.with(|b| *b.borrow_mut() = Some(Behind { t: f.t, x, y, img }));
}

/// Puts the floor back where the enemy's disc is. The canvas has not been through the post, so it is brought to the picture's
/// light by what the post did to the floor just round the disc.
fn wipe(img: &mut Img<u8>, t: f64, c: P2, rr: f64) {
    BEHIND.with(|b| {
        let b = b.borrow();
        let Some(b) = b.as_ref().filter(|b| (b.t - t).abs() < 1e-9) else {
            return;
        };
        let raw = |x: i64, y: i64| -> Option<&[f32]> {
            let (xx, yy) = (x - b.x, y - b.y);
            (xx >= 0 && yy >= 0 && xx < b.img.w as i64 && yy < b.img.h as i64)
                .then(|| b.img.px(xx as usize, yy as usize))
        };
        let reach = rr.ceil() as i64 + 7;
        let (cx, cy) = (c.0.round() as i64, c.1.round() as i64);
        let mut gains: [Vec<f64>; 3] = Default::default();
        for y in (cy - reach).max(0)..=(cy + reach).min(H as i64 - 1) {
            for x in (cx - reach).max(0)..=(cx + reach).min(W as i64 - 1) {
                let d = dmath::hypot(x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
                if d < rr + 1.0 || d > rr + 7.0 {
                    continue;
                }
                let Some(was) = raw(x, y) else { continue };
                let now = img.px(x as usize, y as usize);
                for ch in 0..3 {
                    if was[ch] > 6.0 {
                        gains[ch].push(f64::from(now[ch]) / f64::from(was[ch]));
                    }
                }
            }
        }
        let gain: [f64; 3] = std::array::from_fn(|ch| {
            let g = &mut gains[ch];
            if g.is_empty() {
                return 1.0;
            }
            g.sort_by(f64::total_cmp);
            g[g.len() / 2]
        });
        for y in (cy - reach).max(0)..=(cy + reach).min(H as i64 - 1) {
            for x in (cx - reach).max(0)..=(cx + reach).min(W as i64 - 1) {
                if dmath::hypot(x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1) > rr {
                    continue;
                }
                let Some(was) = raw(x, y) else { continue };
                let px = img.px_mut(x as usize, y as usize);
                for ch in 0..3 {
                    px[ch] = (f64::from(was[ch]) * gain[ch]).clamp(0.0, 255.0) as u8;
                }
            }
        }
    });
}

// ------------------------------------------------------------------ the cut

/// How wide the cut is `s` along it, as a share of its middle: a slit in paper, pulled open.
fn slit(s: f64) -> f64 {
    (1.0 - sq(s.abs() / LONG) * (s.abs() / LONG)).max(0.0)
}

/// Pulls the picture apart along the line, `gap` pixels wide in the middle. The loose half's edge shows what it was cut out of: its
/// own floor, the boards under it; under that it is deep and dark, and the cut ropes at `ropes` hang into it.
fn part(img: &mut Img<u8>, ln: &Line, gap: f64, slide: f64, ropes: &[f64], t: f64) {
    if gap < 0.6 {
        return;
    }
    let from = img.clone();
    let get = |q: P2| -> V3 {
        let (x, y) = (
            q.0.floor().clamp(0.0, W as f64 - 1.0) as usize,
            q.1.floor().clamp(0.0, H as f64 - 1.0) as usize,
        );
        let c = from.px(x, y);
        [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]
    };
    // the floor's colour along the loose edge, the ropes and lines on it smoothed away
    let lip: Vec<V3> = (-(LONG as i64)..=LONG as i64)
        .map(|s| {
            let mut near: Vec<V3> = (-4..=4).map(|j| get(ln.at((s + 3 * j) as f64, 5.0))).collect();
            near.sort_by(|a, b| (a[0] + a[1] + a[2]).total_cmp(&(b[0] + b[1] + b[2])));
            near[near.len() / 2]
        })
        .collect();
    let stiff = |n: f64| 1.0 - ss(STIFF, STILL, n);
    let put = |px: &mut [u8], c: V3| {
        for ch in 0..3 {
            px[ch] = c[ch].clamp(0.0, 255.0) as u8;
        }
    };
    for y in 0..H {
        for x in 0..W {
            let (s, n) = ln.sn(x as f64 + 0.5, y as f64 + 0.5);
            if n < -2.0 || s.abs() > LONG {
                continue;
            }
            let k = slit(s);
            let g = gap * k;
            let px = img.px_mut(x, y);
            // the still half's lip
            if n < 0.0 {
                if g > 2.0 {
                    put(px, WHITE);
                }
                continue;
            }
            if n < g {
                // how far under the loose edge, on the scale of the cut full open
                let up = (g - n) / (g / GAP).clamp(0.35, 1.0);
                let floor = lip[((s + slide * k).round() as i64 + LONG as i64).clamp(0, 2 * LONG as i64) as usize];
                let board = (s / 23.0).rem_euclid(1.0);
                put(
                    px,
                    if up < 1.6 {
                        WHITE
                    } else if up < 6.4 {
                        // the canvas and its padding, lit
                        mix(mix(floor, WHITE, 0.30), floor, ((up - 1.6) / 3.0).min(1.0))
                    } else if up < 7.6 {
                        INK
                    } else if up < 12.6 {
                        if board < 0.07 {
                            INK
                        } else {
                            mix(
                                [214.0, 146.0, 92.0],
                                [112.0, 62.0, 48.0],
                                ((up - 7.6) / 5.0 + 0.25 * (board - 0.5)).clamp(0.0, 1.0),
                            )
                        }
                    } else if up < 13.8 {
                        INK
                    } else {
                        // the dark under the ring, a little light on its near wall
                        mix([58.0, 34.0, 62.0], [9.0, 4.0, 12.0], ((up - 13.8) / 7.0).min(1.0))
                    },
                );
                continue;
            }
            if n > STILL + 1.0 {
                continue;
            }
            let mut was = n - g;
            for _ in 0..5 {
                was = n - g * stiff(was);
            }
            let q = ln.at(s - slide * k * stiff(was), was);
            put(px, get(q));
        }
    }
    // the cut ropes hang from the loose edge, swinging out
    for (i, &s) in ropes.iter().enumerate() {
        let k = slit(s);
        let g = gap * k;
        if g < 6.0 {
            continue;
        }
        let col = get(ln.at(s, 2.5));
        let top = ln.at(s + slide * k, g);
        let sway = 4.0 * dmath::sin(7.0 * t + 1.7 * i as f64);
        let long = (1.05 * g).min(24.0);
        let m = long.ceil() as i32;
        for (w, c) in [(2, INK), (1, col)] {
            for j in 0..=m {
                let u = f64::from(j) / f64::from(m);
                let q = (top.0 + sway * u * u, top.1 + long * u);
                for d in -(w - 1)..=w {
                    img.mix(q.0.floor() as i32 + d, q.1.floor() as i32, c, 1.0);
                }
            }
        }
        // its frayed end
        for d in [-2, 0, 3] {
            img.mix(
                (top.0 + sway).floor() as i32 + d,
                (top.1 + long).floor() as i32 + 2 - d.abs() / 2,
                col,
                1.0,
            );
        }
    }
}

/// Where the ropes cross the cut: the thin bright things on the loose edge of the ring's picture, before the numbers are on it.
fn ropes(arr: &Img<f32>, ln: &Line) -> Vec<f64> {
    let long = LONG as i64;
    let lum = |s: i64| -> f64 {
        let q = ln.at(s as f64, 2.5);
        if !(q.0 >= 0.0 && q.1 >= 0.0 && q.0 < W as f64 && q.1 < H as f64) {
            return -1.0;
        }
        let c = arr.px(q.0 as usize, q.1 as usize);
        f64::from(c[0] + c[1] + c[2]) / 3.0
    };
    let all: Vec<f64> = (-long..=long).map(lum).collect();
    let mut out: Vec<f64> = Vec::new();
    let mut from: Option<i64> = None;
    for (i, &l) in all.iter().enumerate() {
        let s = i as i64 - long;
        let mut near: Vec<f64> = all[i.saturating_sub(12)..(i + 13).min(all.len())].to_vec();
        near.sort_by(f64::total_cmp);
        // (what stands on the floor near the enemy is not a rope)
        let bright = s.abs() > 44 && l > near[near.len() / 3] + 45.0;
        match (bright, from) {
            (true, None) => from = Some(s),
            (false, Some(a)) => {
                let m = (a + s - 1) as f64 / 2.0;
                if s - a <= 7 && out.last().is_none_or(|q| m - q > 6.0) {
                    out.push(m);
                }
                from = None;
            }
            _ => {}
        }
    }
    out
}

/// One half of the enemy: which (1 the loose one, -1 the still one), how far it is moved, and how it is turned.
struct Half {
    which: f64,
    by: P2,
    rot: f64,
    lit: f64,
}

/// Draws a half of the disc in `snap` (the picture before it was cut).
fn half(img: &mut Img<u8>, snap: &Img<u8>, ln: &Line, rr: f64, h: &Half) {
    // it turns about its own middle
    let pivot = ln.at(0.0, h.which * 0.42 * rr);
    let (sn, cs) = (dmath::sin(h.rot), dmath::cos(h.rot));
    let m = (pivot.0 + h.by.0, pivot.1 + h.by.1);
    let reach = rr as i64 + 14;
    for y in (m.1 as i64 - reach).max(0)..=(m.1 as i64 + reach).min(H as i64 - 1) {
        for x in (m.0 as i64 - reach).max(0)..=(m.0 as i64 + reach).min(W as i64 - 1) {
            let (dx, dy) = (x as f64 + 0.5 - m.0, y as f64 + 0.5 - m.1);
            let q = (pivot.0 + dx * cs + dy * sn, pivot.1 - dx * sn + dy * cs);
            let d = dmath::hypot(q.0 - ln.c.0, q.1 - ln.c.1);
            let n = ln.sn(q.0, q.1).1 * h.which;
            if d > rr + 1.2 || n < -1.0 {
                continue;
            }
            let col = if d > rr || n < 0.0 {
                INK
            } else if n < 2.4 {
                WHITE
            } else if n < 3.6 {
                STEEL
            } else {
                let (qx, qy) = (q.0.floor() as i64, q.1.floor() as i64);
                if qx < 0 || qy < 0 || qx >= W as i64 || qy >= H as i64 {
                    continue;
                }
                let s = snap.px(qx as usize, qy as usize);
                mix([f64::from(s[0]), f64::from(s[1]), f64::from(s[2])], WHITE, h.lit)
            };
            img.mix(x as i32, y as i32, col, 1.0);
        }
    }
}

/// How the two halves stand at beat `b` (after the cut): each one's way off its place along the line, across it (toward the other is
/// positive), up the screen, and its turn.
fn dance(b: f64, which: f64) -> (f64, f64, f64, f64) {
    let a = b - SNIP;
    // knocked back by the cut
    let kick = dmath::exp(-4.2 * a);
    let (mut along, mut across, mut up, mut rot) = (0.0, -9.0 * kick, 0.0, 0.34 * which * kick * dmath::cos(9.0 * a));
    // hopping, out of step
    let calm = ss(0.35, 0.8, a);
    let ph = b + if which > 0.0 { 0.0 } else { 0.5 };
    let hop = dmath::sin(PI * ph.rem_euclid(1.0));
    let turn = if ph.rem_euclid(2.0) < 1.0 { 1.0 } else { -1.0 };
    up += 13.0 * hop * calm;
    rot += 0.13 * turn * hop * calm;
    along += 5.0 * turn * calm * (1.0 - hop);
    // the two bumps: a run-up, together (each at the wrong height), and off again
    for (i, &at) in BONKS.iter().enumerate() {
        let way = if i == 0 { which } else { -which };
        let run = ss(at - 0.65, at - 0.40, b) * (1.0 - ss(at - 0.30, at, b));
        let near = sq(((b - at + 0.30) / 0.30).clamp(0.0, 1.0)) * (1.0 - ss(at + 0.04, at + 0.45, b));
        let off = ss(at, at + 0.12, b) * (1.0 - ss(at + 0.12, at + 0.8, b));
        across += -8.0 * run + (GAP * 0.5 + 1.0) * near - 6.0 * off;
        along += 17.0 * way * (near + 0.8 * run);
        rot += 0.5 * way * off;
        up *= 1.0 - near;
    }
    // worn out, before the tape
    let tired = ss(TAPE - 0.8, TAPE - 0.3, b);
    (
        along,
        across,
        up * (1.0 - tired),
        rot * (1.0 - tired) + 0.10 * which * tired,
    )
}

// ------------------------------------------------------------------ the shears

/// The shears: two steel blades on a brass screw, two bass recorders for handles. `screw` is where the screw is, `ang` the way they point,
/// `open` how far each arm is turned from it.
fn shears(img: &mut Img<u8>, screw: P2, ang: f64, open: f64) {
    const LONG: f64 = 140.0;
    for arm in [-1.0, 1.0] {
        let turn = ang + arm * open;
        // the handle, past the screw on the other side
        stamp(img, screw, turn, (-112.0, 2.0), (-24.0, 24.0), &|x, y| {
            let far = -x;
            let mid = -arm * (3.0 + 0.055 * far);
            recorder(far - 6.0, (y - mid) * arm)
        });
        stamp(img, screw, turn, (-10.0, LONG + 2.0), (-24.0, 24.0), &|x, y| {
            // `v` from the cutting edge outward
            let v = y * arm;
            let u = ((x + 8.0) / (LONG + 8.0)).clamp(0.0, 1.0);
            let wide = 20.0 * (1.0 - u * u * u) * (0.80 + 0.20 * ss(0.0, 0.2, u));
            if x > LONG || v < -3.6 || v > wide + 1.4 {
                return None;
            }
            if v < -2.2 || v > wide {
                return Some(INK);
            }
            let k = v / wide.max(1.0);
            Some(if v < 0.6 {
                WHITE
            } else if v < 2.6 {
                mix(STEEL, WHITE, 0.55)
            } else if k > 0.86 {
                STEEL_DARK
            } else if ((x - 0.9 * v) / 46.0).rem_euclid(1.0) < 0.14 {
                WHITE
            } else {
                mix(STEEL, STEEL_DARK, 0.55 * k)
            })
        });
    }
    stamp(img, screw, ang, (-9.0, 9.0), (-9.0, 9.0), &|x, y| {
        let d = dmath::hypot(x, y);
        if d > 8.0 {
            None
        } else if d > 6.6 {
            Some(INK)
        } else if y.abs() < 1.2 {
            Some(mix(BRASS, INK, 0.65))
        } else {
            Some(if x + y < -2.0 { mix(BRASS, WHITE, 0.5) } else { BRASS })
        }
    });
}

/// A recorder seen from the front, `x` from its foot (0) to the tip of its beak (100), `y` across it.
fn recorder(x: f64, y: f64) -> Option<V3> {
    if !(-1.4..=101.4).contains(&x) {
        return None;
    }
    // the bulges at the joints; the beak narrows, its back cut away
    let ring = |c: f64, w: f64| (1.0 - ((x - c) / w).abs()).max(0.0);
    let wide = 5.8 + 3.4 * ring(6.0, 8.0) + 2.4 * ring(24.0, 6.0) + 3.0 * ring(66.0, 7.0);
    let u = ((x - 84.0) / 16.0).clamp(0.0, 1.0);
    let (lo, hi) = (-wide * (1.0 - 0.35 * u * u), wide * (1.0 - 1.15 * u * u));
    if y < lo - 1.4 || y > hi + 1.4 {
        return None;
    }
    if y < lo || y > hi || !(0.0..=100.0).contains(&x) {
        return Some(INK);
    }
    // the window it speaks through, its pale lip toward the foot
    if (72.0..82.0).contains(&x) && y.abs() < 3.4 {
        return Some(if x < 74.6 { mix(PEAR, WHITE, 0.75) } else { INK });
    }
    // the cream rings of the joints
    if [6.0, 24.0, 66.0].iter().any(|c| (x - c).abs() < 1.5) {
        return Some(if y < 0.0 { WHITE } else { CREAM });
    }
    // a brass key on its way down, and the finger holes
    if (11.0..20.0).contains(&x) && (1.0..4.8).contains(&y) {
        return Some(if y < 2.6 { mix(BRASS, WHITE, 0.4) } else { BRASS });
    }
    for j in 0..4 {
        let d = dmath::hypot(x - 32.0 - 9.0 * f64::from(j), y);
        if d < 2.1 {
            return Some(INK);
        }
        if d < 3.1 {
            return Some(PEAR_DARK);
        }
    }
    let lit = (-y / wide).clamp(-1.0, 1.0);
    Some(if lit > 0.45 {
        mix(PEAR, WHITE, 0.45)
    } else if lit < -0.45 {
        PEAR_DARK
    } else {
        PEAR
    })
}

/// White splicing tape: `long` by `wide` pixels, its ends cut in teeth.
fn splice(img: &mut Img<u8>, c: P2, ang: f64, long: f64, wide: f64, a: f64) {
    if a < 0.02 {
        return;
    }
    let (hx, hy) = (long / 2.0, wide / 2.0);
    let mut out: Vec<(i32, i32, V3)> = Vec::new();
    tape::stamp_px(
        c,
        ang,
        (-hx - 4.0, hx + 4.0),
        (-hy - 2.0, hy + 2.0),
        &mut |px, py, x, y| {
            let tooth = 2.4 * ((y / 4.4).rem_euclid(1.0) - 0.5).abs() * 2.0;
            let e = hx - tooth;
            if x.abs() > e + 1.4 || y.abs() > hy + 1.2 {
                return;
            }
            let col = if x.abs() > e || y.abs() > hy {
                INK
            } else if y < -hy + 1.6 {
                WHITE
            } else if y > hy - 2.0 {
                [172.0, 184.0, 206.0]
            } else if ((x + 0.7 * y) / 9.0).rem_euclid(1.0) < 0.10 {
                [214.0, 222.0, 236.0]
            } else {
                [240.0, 244.0, 252.0]
            };
            out.push((px, py, col));
        },
    );
    for (x, y, col) in out {
        img.mix(x, y, col, a);
    }
}

// ------------------------------------------------------------------ all of it

/// Where the skips leave the enemy's print behind, over the ring.
pub(super) fn over(
    runs: &[Run],
    p: &PictureCtx,
    k: usize,
    cache: &Sprites,
    f: &FrameCtx<'_>,
    arr: &mut Img<f32>,
    depth: &Img<f32>,
) {
    let t = f.t;
    if let Some(r) = at_t(runs, t).filter(|r| r.open(p, t) > 0.0) {
        let ln = Line::new(r, vfx::at(f.cam, r.at[0], r.at[1], R).s);
        ROPES.with(|q| *q.borrow_mut() = (t, ropes(arr, &ln)));
    }
    for &(ts, from, _) in runs.iter().flat_map(|r| &r.skips) {
        let age = t - ts;
        if !(0.0..0.30).contains(&age) || t > p.t_ko {
            continue;
        }
        let q = vfx::at(f.cam, from[0], from[1], R);
        let spr = tape::model(p, cache, 1 - k, R * q.ppu, 0.0, 0.0);
        tape::sepia(arr, depth, &spr, q.s, q.z, 0.75 * (1.0 - age / 0.30));
    }
}

/// The cut, its halves, the shears and the tape, on the finished picture.
pub(super) fn after(runs: &[Run], p: &PictureCtx, k: usize, img: &mut Img<u8>, f: &FrameCtx<'_>, drawn: &[DrawnBall]) {
    let t = f.t;
    let Some(r) = at_t(runs, t) else {
        return;
    };
    let foe = drawn.iter().find(|d| d.k != k && d.rp > 6.0);
    let b = r.b(t);
    let c = vfx::at(f.cam, r.at[0], r.at[1], R).s;
    let ln = Line::new(r, c);
    let open = r.open(p, t);
    if r.snip.is_some() && open > 0.0 {
        // the enemy is taken out, the picture is pulled apart, and its halves are put on the lips
        let whole = foe
            .filter(|_| t < r.closes(p))
            .map(|d| (Line::new(r, d.s), d.rp + 9.0, img.clone()));
        if let Some((l2, rr, _)) = &whole {
            wipe(img, t, l2.c, rr + 1.0);
        }
        let gap = GAP * open;
        ROPES.with(|q| {
            let q = q.borrow();
            let at: &[f64] = if (q.0 - t).abs() < 1e-9 { &q.1 } else { &[] };
            part(img, &ln, gap, SLIP * open.min(1.0), at, t);
        });
        if let Some((l2, rr, snap)) = &whole {
            for which in [1.0, -1.0] {
                let (along, across, up, rot) = dance(b, which);
                let along = along + if which > 0.0 { SLIP * open.min(1.0) } else { 0.0 };
                let n = if which > 0.0 { gap } else { 0.0 } - which * across;
                let lit = r.snip.map_or(0.0, |ts| 0.8 * (1.0 - (t - ts) / 0.10).clamp(0.0, 1.0));
                half(
                    img,
                    snap,
                    l2,
                    *rr,
                    &Half {
                        which,
                        by: (along * ln.l.0 + n * ln.n.0, along * ln.l.1 + n * ln.n.1 - up),
                        rot,
                        lit,
                    },
                );
            }
            for &tb in &r.bonks {
                let age = t - tb;
                if (0.0..0.28).contains(&age) {
                    let m = ln.at(0.0, 0.5 * gap);
                    bonk(img, m, age / 0.28);
                }
            }
        }
    }
    if t >= p.t_ko {
        return;
    }
    pencil(img, &ln, b);
    // the shears come in along the line, try themselves twice, and close on it
    if (0.05..3.2).contains(&b) {
        let far = 260.0 * (1.0 - ss(0.05, 0.85, b)) + 320.0 * ss(2.35, 3.2, b);
        let snap = |at: f64| (1.0 - ((b - at) / 0.13).abs()).max(0.0);
        let wide = 0.50 + 0.12 * ss(1.45, 1.75, b);
        let bite = 1.0 - sq(((b - SNIP + 0.16) / 0.16).clamp(0.0, 1.0));
        let open = if b < SNIP {
            wide * (1.0 - 0.85 * snap(0.95).max(snap(1.3))) * bite
        } else {
            0.0
        };
        // from the end of the line where its handles have room on the picture
        let off = |s: f64| {
            let q = ln.at(s, 0.0);
            (8.0 - q.0).max(q.0 - W as f64 + 8.0).max(0.0)
        };
        let end = if off(-150.0) > off(150.0) + 12.0 { -1.0 } else { 1.0 };
        let at = ln.at(-end * (62.0 + far - 14.0 * ss(1.84, 2.0, b)), 0.0);
        shears(img, at, dmath::atan2(end * ln.l.1, end * ln.l.0), open);
    }
    let word = |img: &mut Img<u8>, text: &str, since: f64, long: f64, scale: u32, made: Made| {
        if (0.0..long).contains(&since) {
            let pop = back_out((since / 0.12).min(1.0));
            tape::sign(
                img,
                &Sign {
                    text,
                    c: (c.0 + r.side * 26.0, c.1 + 78.0 - 12.0 * pop),
                    scale,
                    rock: 4.0 * r.side,
                    made,
                    holes: None,
                    a: 1.0 - ss(long - 0.15, long, since),
                },
            );
        }
    };
    if let Some(ts) = r.snip {
        word(img, "SNIP!", t - ts, 0.62, 3, Made::Pear);
    }
    for (i, &tb) in r.bonks.iter().enumerate() {
        word(img, if i == 0 { "BONK" } else { "BONK!" }, t - tb, 0.42, 2, Made::Pear);
    }
    let Some(ts) = r.tape.filter(|&ts| ts <= t) else {
        // about to be taped: the strip comes down
        if r.broke.is_none() && b > TAPE - 0.45 {
            let u = ((b - TAPE + 0.45) / 0.45).clamp(0.0, 1.0);
            let q = ln.at(0.0, 0.5 * GAP);
            let k = 1.0 - u * u;
            splice(
                img,
                (q.0, q.1 - 70.0 * k),
                angle(&ln) + 0.9 * k,
                104.0,
                32.0,
                u.min(1.0),
            );
        }
        return;
    };
    let since = t - ts;
    if let Some(d) = foe {
        let off = r.crooked(t);
        let l2 = Line::new(r, d.s);
        if off > 0.0 {
            shift(img, &l2, d.rp + 9.0, off);
        }
        // the big strip slaps down, then only a plaster is left
        let big = 1.0 - ss(0.45, 0.62, since);
        if big > 0.02 {
            let slap = 1.0 + 0.25 * dmath::exp(-18.0 * since);
            splice(
                img,
                d.s,
                angle(&l2),
                104.0 * slap * lerp(0.36, 1.0, big),
                32.0 * slap * lerp(0.40, 1.0, big),
                1.0,
            );
        } else if off > 0.0 {
            splice(img, (d.s.0, d.s.1 - 0.42 * d.rp), angle(&l2), 38.0, 12.0, 1.0);
        }
        if let Some(&(tk, ..)) = r.skips.iter().rev().find(|s| (0.0..0.24).contains(&(t - s.0))) {
            tape::tear(img, (d.s.0, d.s.1), 34, 60, tk + t);
            tape::play_sign(img, (d.s.0, d.s.1 - d.rp - 22.0), 8.0, 2, true, WHITE, 1.0);
        }
    }
    word(img, "FIXED IT!", since, 1.05, 2, Made::White);
}

/// How the splicing tape lies: across the cut, a little off.
fn angle(ln: &Line) -> f64 {
    let a = dmath::atan2(ln.n.1, ln.n.0);
    // (read from the left)
    (if a.abs() > PI / 2.0 { a - PI * a.signum() } else { a }) + 0.10
}

/// Cut here: white dashes along the line.
fn pencil(img: &mut Img<u8>, ln: &Line, b: f64) {
    if !(0.15..SNIP + 0.1).contains(&b) {
        return;
    }
    let drawn = lerp(-150.0, 150.0, ss(0.15, 1.0, b));
    for j in 0..13 {
        let s = -150.0 + 25.0 * f64::from(j);
        if s > drawn {
            break;
        }
        let long = (drawn - s).min(14.0);
        stamp(
            img,
            ln.at(s, 0.0),
            dmath::atan2(ln.l.1, ln.l.0),
            (-1.6, long + 1.6),
            (-3.2, 3.2),
            &|x, y| {
                Some(if y.abs() > 1.7 || x < 0.0 || x > long {
                    INK
                } else {
                    WHITE
                })
            },
        );
    }
}

/// The halves' bump: a small white star with knock lines.
fn bonk(img: &mut Img<u8>, c: P2, u: f64) {
    let out = 18.0 + 27.0 * ss(0.0, 0.6, u);
    stamp(img, c, 0.3, (-48.0, 48.0), (-48.0, 48.0), &|x, y| {
        let d = dmath::hypot(x, y);
        let a = dmath::atan2(y, x);
        let spike = (dmath::cos(4.0 * a)).abs();
        let r = out * (0.30 + 0.70 * spike * spike * spike);
        let hole = out * 1.1 * ss(0.45, 1.0, u);
        if d > r + 1.5 || d < hole {
            None
        } else if d > r {
            Some(INK)
        } else if d > 0.62 * r {
            Some(YELLOW)
        } else {
            Some(WHITE)
        }
    });
}

/// The enemy glued crooked: its loose half `off` pixels up the cut.
fn shift(img: &mut Img<u8>, ln: &Line, rr: f64, off: f64) {
    let snap = img.clone();
    let reach = rr as i64 + 8;
    let (cx, cy) = (ln.c.0 as i64, ln.c.1 as i64);
    for y in (cy - reach).max(0)..=(cy + reach).min(H as i64 - 1) {
        for x in (cx - reach).max(0)..=(cx + reach).min(W as i64 - 1) {
            let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
            let (s, n) = ln.sn(px, py);
            if n < -1.0 {
                continue;
            }
            let was = dmath::hypot(s, n);
            let d = dmath::hypot(s - off, n);
            let from = if d <= rr {
                if n < 0.6 {
                    img.mix(x as i32, y as i32, INK, 1.0);
                    continue;
                }
                ln.at(s - off, n)
            } else if was <= rr + 0.5 {
                // what it has left bare: the floor from just outside
                let k = (rr + 3.0 + (rr - was)) / was.max(1.0);
                ln.at(s * k, n * k)
            } else {
                continue;
            };
            let (fx, fy) = (
                from.0.floor().clamp(0.0, W as f64 - 1.0),
                from.1.floor().clamp(0.0, H as f64 - 1.0),
            );
            img.px_mut(x as usize, y as usize)
                .copy_from_slice(snap.px(fx as usize, fy as usize));
        }
    }
}
