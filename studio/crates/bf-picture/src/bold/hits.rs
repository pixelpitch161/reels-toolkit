//! The bold hit effects (the owner's picks of 2026-12-05 from the hit impact idea sheets, design
//! `docs/studio/2026-12-05-hit-impact-design.md`). With the bold effects and `picture.hit_fx` not false
//! ([`bf_core::fightfile::FightFile::hit_fx`]):
//!
//! - D1 pop-up numbers: every hit's damage jumps off the ball that was hit, sized by the hit.
//! - D2 combo totals: one fighter's hits on the other less than [`RUN_GAP`] apart add up into one number that
//!   swells with each hit and slams gold with the hit count when the run ends.
//! - D8 the HP ring: a thin ring round each ball shows its HP; a hit tears its piece off and flings it away.
//! - D9 CRIT!: a hit of [`CRIT_TIMES`] the hitter's usual hit (its median of this fight) and at least
//!   [`CRIT_MIN`] HP.
//! - I2 the white flash: the ball that was hit turns white for a moment, then flickers in the hitter's colour.
//! - B2 the HUD jolt: the hit fighter's half of the HUD jolts, and a heavy hit cracks its bar.
//! - A1 camera flashes in the crowd on a heavy hit.
//! - K2 the K.O. blow: the finishing hit's number slams in big and red and the loser's HP bar shatters.
//!
//! Every hit shows at most one number: the K.O. blow, else a crit, else a run of two or more, else the plain
//! pop-up. All times are in seconds, so 60 fps shows the same effects. Picture only: nothing here touches the
//! fight.

use bf_core::dmath;

use super::px;
use super::{GOLD, INK, WHITE, ease_out, pale};
use crate::camera::{Cam, V3};
use crate::config::{SAFE, W};
use crate::font;
use crate::img::Rgb8;
use crate::look::{DrawnBall, Pic};
use crate::ring::state::BallState;
use crate::ring::{PictureCtx, owner};
use crate::scene::{self, R_BALL as R};
use crate::ui::hud::Hud;

use super::shared::HitSize;

/// Hits by one fighter on the other less than this many seconds apart add up into one number (D2).
pub const RUN_GAP: f64 = 0.4;
/// A crit is at least this many times the hitter's median hit (D9)...
pub const CRIT_TIMES: f64 = 3.0;
/// ...and at least this much damage.
pub const CRIT_MIN: f64 = 4.0;
/// A run closes once it has gone on this long, so a steady drain (the Oboe's sting lands every 0.2 s for
/// seconds) shows a total every so often instead of one number that grows and grows.
pub const RUN_MAX: f64 = 1.5;
/// At most one white flash per ball in this many seconds (I2), so a fast run flickers instead of strobing.
pub const FLASH_GAP: f64 = 0.1;
/// Hits closer together than this count as one when the hits of a run are counted (shells landing together).
const SAME: f64 = 1.0 / 60.0;

/// One frame of the series' 30 fps, the unit the timings below were drawn in.
const F: f64 = 1.0 / 30.0;
/// How long a plain number shows.
const PLAIN_S: f64 = 20.0 * F;
/// How long a run's number shows after its last hit.
const RUN_S: f64 = 26.0 * F;
/// How long a crit shows.
const CRIT_S: f64 = 32.0 * F;
/// How long the K.O. blow's number shows.
const KO_S: f64 = 40.0 * F;
/// How long a torn piece of the HP ring flies.
const TEAR_S: f64 = 20.0 * F;
/// How long the HUD jolts.
const JOLT_S: f64 = 8.0 * F;
/// How long a heavy hit's crack stays on the bar.
const CRACK_S: f64 = 1.0;
/// How long the crowd's camera flashes go on.
const CROWD_S: f64 = 16.0 * F;
/// How long the loser's bar takes to fall apart.
const SHATTER_S: f64 = 36.0 * F;
/// The top of the HUD's backing in the bold fight (the numbers stay above it).
const HUD_TOP: f64 = 446.0;

const RED: V3 = [255.0, 59.0, 48.0];
const DARK_RED: V3 = [122.0, 10.0, 6.0];
const WELL: V3 = [40.0, 30.0, 52.0];

/// One hit as the numbers see it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub t: f64,
    pub att: usize,
    pub vic: usize,
    pub dmg: f64,
}

/// What a number is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NumKind {
    /// One hit (or a few landing together): D1.
    Plain,
    /// Two or more hits, each less than [`RUN_GAP`] after the one before: D2.
    Run,
    /// A crit, with how many times the hitter's usual hit it is: D9.
    Crit(f64),
    /// The finishing hit: K2.
    Ko,
}

/// One number on the screen: one hit, or a run of hits added up.
#[derive(Clone, Debug, PartialEq)]
pub struct Num {
    pub kind: NumKind,
    pub att: usize,
    pub vic: usize,
    /// Each hit's time and damage, in time order.
    pub parts: Vec<(f64, f64)>,
}

impl Num {
    /// The first hit's time.
    pub fn t0(&self) -> f64 {
        self.parts.first().map_or(0.0, |p| p.0)
    }
    /// The last hit's time.
    pub fn t1(&self) -> f64 {
        self.parts.last().map_or(0.0, |p| p.0)
    }
    /// The damage of the hits up to `t`.
    pub fn sum_at(&self, t: f64) -> f64 {
        self.parts.iter().filter(|p| p.0 <= t + 1e-9).map(|p| p.1).sum()
    }
    /// The whole damage.
    pub fn sum(&self) -> f64 {
        self.parts.iter().map(|p| p.1).sum()
    }
    /// The hits up to `t`, counting hits that land together as one.
    pub fn hits_at(&self, t: f64) -> usize {
        let mut n = 0;
        let mut last = f64::NEG_INFINITY;
        for p in self.parts.iter().filter(|p| p.0 <= t + 1e-9) {
            if p.0 - last > SAME {
                n += 1;
            }
            last = p.0;
        }
        n
    }
    /// The time after which it is gone.
    pub fn end(&self) -> f64 {
        self.t1()
            + match self.kind {
                NumKind::Plain => PLAIN_S,
                NumKind::Run => RUN_S,
                NumKind::Crit(_) => CRIT_S,
                NumKind::Ko => KO_S,
            }
    }
}

/// The number a damage is shown as: times `x` (1, or 10 in a fight of the rework), rounded, never under 1.
pub fn shown(dmg: f64, x: f64) -> i64 {
    ((dmg * x).round() as i64).max(1)
}

/// The median of each fighter's hits (D9's "usual hit"); 0 for a fighter without hits.
pub fn medians(hits: &[Hit]) -> [f64; 2] {
    [0, 1].map(|k| {
        let mut d: Vec<f64> = hits.iter().filter(|h| h.att == k).map(|h| h.dmg).collect();
        if d.is_empty() {
            return 0.0;
        }
        d.sort_by(f64::total_cmp);
        let n = d.len();
        if n % 2 == 1 {
            d[n / 2]
        } else {
            (d[n / 2 - 1] + d[n / 2]) / 2.0
        }
    })
}

/// Every hit's number: `hits` in time order, `ko` the index of the finishing hit. A crit or the K.O. blow ends the
/// hitter's open run and stands alone; a run of hits that land together is one plain number.
pub fn numbers(hits: &[Hit], ko: Option<usize>) -> Vec<Num> {
    let med = medians(hits);
    let mut out: Vec<Num> = Vec::new();
    let mut open: [Option<Num>; 2] = [None, None];
    let close = |n: Num, out: &mut Vec<Num>| {
        let mut n = n;
        if n.hits_at(f64::INFINITY) >= 2 {
            n.kind = NumKind::Run;
        }
        out.push(n);
    };
    for (i, h) in hits.iter().enumerate() {
        if h.dmg <= 0.0 {
            continue;
        }
        // hits landing with the finishing hit are part of it
        if let Some(last) = out.last_mut()
            && last.kind == NumKind::Ko
            && last.att == h.att
            && last.vic == h.vic
            && h.t - last.t1() <= SAME
        {
            last.parts.push((h.t, h.dmg));
            continue;
        }
        let solo = if ko == Some(i) {
            Some(NumKind::Ko)
        } else if h.dmg >= CRIT_MIN && med[h.att] > 0.0 && h.dmg >= CRIT_TIMES * med[h.att] {
            Some(NumKind::Crit(h.dmg / med[h.att]))
        } else {
            None
        };
        if let Some(kind) = solo {
            if let Some(n) = open[h.att].take() {
                close(n, &mut out);
            }
            out.push(Num {
                kind,
                att: h.att,
                vic: h.vic,
                parts: vec![(h.t, h.dmg)],
            });
            continue;
        }
        match &mut open[h.att] {
            Some(n) if n.vic == h.vic && h.t - n.t1() < RUN_GAP && h.t - n.t0() < RUN_MAX => n.parts.push((h.t, h.dmg)),
            slot => {
                if let Some(n) = slot.take() {
                    close(n, &mut out);
                }
                *slot = Some(Num {
                    kind: NumKind::Plain,
                    att: h.att,
                    vic: h.vic,
                    parts: vec![(h.t, h.dmg)],
                });
            }
        }
    }
    for n in open.into_iter().flatten() {
        close(n, &mut out);
    }
    out.sort_by(|a, b| a.t0().total_cmp(&b.t0()));
    out
}

/// The times the white flash starts on each ball (I2), from the hits that pop: at most one per [`FLASH_GAP`],
/// with whether it is a heavy hit's (a heavy hit flashes twice as long).
pub fn flashes(pops: &[(f64, usize, HitSize)]) -> [Vec<(f64, bool)>; 2] {
    let mut out: [Vec<(f64, bool)>; 2] = [Vec::new(), Vec::new()];
    for &(t, vic, size) in pops {
        let heavy = size == HitSize::Heavy;
        let list = &mut out[vic.min(1)];
        match list.last_mut() {
            Some(last) if t - last.0 < FLASH_GAP - 1e-9 => last.1 |= heavy,
            _ => list.push((t, heavy)),
        }
    }
    out
}

/// The hit effects of one picture, worked out once.
#[derive(Clone, Debug, Default)]
pub struct HitFx {
    /// Whether they are drawn (bold and `hit_fx`).
    pub on: bool,
    /// Every hit, in time order.
    pub hits: Vec<Hit>,
    /// The numbers, by their first hit.
    pub nums: Vec<Num>,
    /// The white flashes of each ball.
    pub flashes: [Vec<(f64, bool)>; 2],
    /// The hits that pop (the shared S4 list): `(time, hitter, victim, size)`.
    pub pops: Vec<(f64, usize, usize, HitSize)>,
    /// The finishing hit, if the recording has one.
    pub ko: Option<Hit>,
}

impl HitFx {
    /// From the recording and the shared bold effects (call after [`super::Shared::new`]).
    pub fn new(p: &PictureCtx) -> HitFx {
        let mut hits = Vec::new();
        for e in &p.rec.events {
            if e.t > p.t_ko + 1e-6 {
                break;
            }
            if e.kind != "hit" {
                continue;
            }
            let Some(att) = owner(e) else { continue };
            let vic = usize::try_from(e.i(3)).unwrap_or(1 - att).min(1);
            hits.push(Hit {
                t: e.t,
                att,
                vic,
                dmg: e.f(4),
            });
        }
        // the finishing hit: the first of the hits that land together last on the loser
        let mut ko = hits.iter().rposition(|h| h.vic == p.lose && h.dmg > 0.0);
        if let Some(mut i) = ko {
            let last = hits[i];
            while i > 0 {
                let h = hits[i - 1];
                if h.att == last.att && h.vic == last.vic && h.dmg > 0.0 && last.t - h.t <= SAME {
                    i -= 1;
                } else {
                    break;
                }
            }
            ko = Some(i);
        }
        let nums = numbers(&hits, ko);
        let pops: Vec<(f64, usize, usize, HitSize)> =
            p.bold_fx.pops.iter().map(|h| (h.t, h.att, h.vic, h.size)).collect();
        let fl: Vec<(f64, usize, HitSize)> = pops.iter().map(|&(t, _, v, s)| (t, v, s)).collect();
        HitFx {
            on: true,
            ko: ko.map(|i| hits[i]),
            flashes: flashes(&fl),
            hits,
            nums,
            pops,
        }
    }
}

/// Text in the game's 5 x 7 font, `scale` pixels to a font pixel, centred on `cx` with its top at `top`, with a
/// dark outline `o` pixels wide; returns its box with the outline.
#[allow(clippy::too_many_arguments)]
fn text(img: &mut Pic, s: &str, cx: f64, top: f64, scale: u32, col: V3, outline: V3, a: f64) -> (f64, f64, f64, f64) {
    let m = font::text_mask(s, scale);
    let o = (f64::from(scale) * 0.6).round().max(1.0) as u32;
    let big = font::dilate(&m, o);
    let x0 = (cx - m.w as f64 / 2.0).round() as i32 - o as i32;
    let y0 = top.round() as i32 - o as i32;
    if a > 0.0 {
        for y in 0..big.h {
            for x in 0..big.w {
                if big.row(y)[x] == 0 {
                    continue;
                }
                let (mx, my) = (x as i64 - i64::from(o), y as i64 - i64::from(o));
                let on = mx >= 0
                    && my >= 0
                    && (mx as usize) < m.w
                    && (my as usize) < m.h
                    && m.row(my as usize)[mx as usize] != 0;
                px::Surface::mix(
                    img,
                    x0 + x as i32,
                    y0 + y as i32,
                    if on { col } else { outline },
                    a.min(1.0),
                );
            }
        }
    }
    (
        f64::from(x0),
        f64::from(y0),
        f64::from(x0) + big.w as f64,
        f64::from(y0) + big.h as f64,
    )
}

/// A text's width and height with its outline, without drawing it.
fn text_size(s: &str, scale: u32) -> (f64, f64) {
    let m = font::text_mask(s, scale);
    let o = (f64::from(scale) * 0.6).round().max(1.0);
    (m.w as f64 + 2.0 * o, m.h as f64 + 2.0 * o)
}

fn overlaps(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
}

/// A fade in the last `tail` seconds of `life`.
fn tail_fade(u: f64, life: f64, tail: f64) -> f64 {
    ((life - u) / tail).clamp(0.0, 1.0)
}

/// A whole number of 30 fps frames since `u`: the flicker and shake clock.
fn frames(u: f64) -> i64 {
    (u / F + 1e-6).floor() as i64
}

impl PictureCtx {
    /// The screen centre of ball `k` at time `t` (with the camera of this frame).
    fn ball_at(&self, cam: &Cam, k: usize, t: f64) -> (f64, f64) {
        let st: BallState = self.fighter(k, t);
        cam.wp(&[scene::to_world(st.p[0], st.p[1], R + st.lift)])[0]
    }

    /// The side banners' boxes at `t` (N4), which a number keeps clear of.
    fn banner_boxes(&self, t: f64) -> Vec<(f64, f64, f64, f64)> {
        let mut out = Vec::new();
        for b in &self.bold_fx.banners {
            let u = t - b.t_in;
            let hold = b.t1.min(self.t_ko) - b.t_in;
            if !(0.0..hold).contains(&u) {
                continue;
            }
            let scale: u32 = if b.low && b.name.chars().count() <= 14 { 3 } else { 2 };
            let m = font::text_mask(&b.name, scale);
            let tw = m.w as f64;
            let hgt = m.h as f64 + 14.0;
            let wd = (tw + 68.0).max(150.0);
            let y = if b.who == 0 { 100.0 } else { 140.0 };
            let (x0, x1) = if b.who == 0 {
                (0.0, wd)
            } else {
                (W as f64 - wd, W as f64)
            };
            out.push((x0, y - 2.0, x1, y + hgt + 2.0));
        }
        out
    }

    /// D8, I2 and A1, before the other bold marks: the HP rings and their torn pieces, the white flash on a ball
    /// that was hit, and the crowd's camera flashes.
    pub(crate) fn bold_hits_under(&self, img: &mut Pic, cam: &Cam, t: f64, fs: &[BallState; 2], drawn: &[DrawnBall]) {
        let hx = &self.hit_fx;
        if !hx.on {
            return;
        }
        let g = &self.show.grid;
        let tc = self.fx_clock(t);
        // A1: camera flashes all over the crowd on a heavy hit
        for (n, &(th, _, _, size)) in hx.pops.iter().enumerate() {
            let u = tc - th;
            if size != HitSize::Heavy || !(0.0..CROWD_S).contains(&u) {
                continue;
            }
            for i in 0..56u64 {
                let r = |j: u64| px::rnd(n as u64 * 977 + 13, i * 7 + j);
                let v = u - r(0) * 10.0 * F;
                if !(0.0..4.0 * F).contains(&v) {
                    continue;
                }
                let ang = r(1) * dmath::TAU;
                let rows = r(2) * scene::N_ROWS as f64;
                let rad = scene::STAND_R0 + rows * scene::ROW_W;
                let y = scene::FLOOR_Y + rows * scene::ROW_H + 0.5;
                let s = cam.wp(&[scene::to_world(dmath::cos(ang) * rad, dmath::sin(ang) * rad, y)])[0];
                if !(0.0..W as f64).contains(&s.0) || !(0.0..640.0).contains(&s.1) {
                    continue;
                }
                let k = 1.0 - v / (4.0 * F);
                px::disc(img, s, 12.0 * k, WHITE, 0.3 * k);
                px::disc(img, s, 4.0 * k, WHITE, k);
                px::ink_star(img, s, 9.0 * k + 2.0, 1.6, 4, 0.0, WHITE, k);
            }
        }
        if !(g.t_fight + 0.85 <= t && t < self.t_hs) {
            return;
        }
        for d in drawn {
            let (k, st) = (d.k, &fs[d.k]);
            if st.shattered || !st.vis || st.scale < 0.95 {
                continue;
            }
            // D8: the HP ring, clockwise from the top
            let hp = (self.hp_at(k, t) / 100.0).clamp(0.0, 1.0);
            let r = d.rp + 3.5;
            let a0 = -dmath::PI / 2.0;
            px::ring(img, d.s, r, 4.2, INK, 0.85);
            px::ring(img, d.s, r, 2.2, WELL, 1.0);
            if hp > 0.0 {
                px::arc(img, d.s, r, 2.2, a0, a0 + dmath::TAU * hp, self.col[k], 1.0);
            }
            // D8: each hit tears its piece of the ring off and flings it along the blow
            for h in hx.hits.iter().filter(|h| h.vic == k && h.dmg > 0.0) {
                let u = tc - h.t;
                if !(0.0..TEAR_S).contains(&u) {
                    continue;
                }
                let after = (self.hp_at(k, h.t + 0.04) / 100.0).clamp(0.0, 1.0);
                let before = (after + h.dmg / 100.0).min(1.0);
                let (b0, b1) = (a0 + dmath::TAU * after, a0 + dmath::TAU * before);
                let from = self.ball_at(cam, h.att, h.t);
                let to = self.ball_at(cam, h.vic, h.t);
                let len = dmath::hypot(to.0 - from.0, to.1 - from.1).max(1.0);
                let dir = ((to.0 - from.0) / len, (to.1 - from.1) / len);
                let mid = (b0 + b1) / 2.0;
                let fr = u / F;
                let c = (
                    d.s.0 + dir.0 * fr * 2.2 + dmath::cos(mid) * fr * 1.3,
                    d.s.1 + dir.1 * fr * 2.2 + dmath::sin(mid) * fr * 1.3 + 0.15 * fr * fr,
                );
                let col = if u < 3.0 * F { WHITE } else { self.col[k] };
                px::ink_arc(
                    img,
                    c,
                    r,
                    2.6,
                    b0,
                    b1.max(b0 + 0.08),
                    col,
                    tail_fade(u, TEAR_S, 6.0 * F),
                );
            }
            // I2: white for a frame (two for a heavy hit), then a flicker of the hitter's colour
            for &(tf, heavy) in &hx.flashes[k] {
                let u = tc - tf;
                let white = if heavy { 2.0 * F } else { F };
                if !(0.0..white + 3.0 * F).contains(&u) {
                    continue;
                }
                if u < white {
                    px::ink_disc(img, d.s, d.rp, WHITE, 1.0);
                } else {
                    let att = 1 - k;
                    let v = (u - white) / F;
                    px::disc(img, d.s, d.rp, pale(self.col[att]), (0.7 - 0.2 * v).max(0.0));
                }
            }
        }
    }

    /// D1, D2, D9 and K2's number, over every other bold mark: the numbers of the hits.
    pub(crate) fn bold_hits_over(&self, img: &mut Pic, cam: &Cam, t: f64) {
        let hx = &self.hit_fx;
        if !hx.on || t < self.show.grid.t_fight {
            return;
        }
        let tc = self.fx_clock(t);
        let banners = self.banner_boxes(t);
        let mut placed: Vec<(f64, f64, f64, f64)> = Vec::new();
        let i0 = hx.nums.partition_point(|n| n.t0() < tc - 3.0);
        for n in &hx.nums[i0..] {
            // the K.O. blow runs on the real clock: it slams in while the picture is frozen
            let now = if n.kind == NumKind::Ko { t } else { tc };
            if n.t0() > now {
                break;
            }
            if now >= n.end() {
                continue;
            }
            if n.kind == NumKind::Ko && t >= self.t_ko + KO_S {
                continue;
            }
            let anchor_t = now;
            let v = self.ball_at(cam, n.vic, anchor_t);
            let a = self.ball_at(cam, n.att, anchor_t);
            let side = if (v.0 - a.0).abs() < 4.0 {
                if n.vic == 0 { -1.0 } else { 1.0 }
            } else {
                (v.0 - a.0).signum()
            };
            let u = now - n.t1();
            let since0 = now - n.t0();
            let sum = n.sum_at(now);
            let size = HitSize::of_damage(sum);
            let base: u32 = match size {
                HitSize::Tap => 2,
                HitSize::Solid => 3,
                HitSize::Heavy => 4,
            };
            let digits = format!("-{}", shown(sum, self.hp_x));
            // what to draw: (text, scale, colour, outline), stacked from the top
            let mut lines: Vec<(String, u32, V3, V3)> = Vec::new();
            let (life, mut rise, jx);
            match n.kind {
                NumKind::Plain => {
                    life = PLAIN_S;
                    let col = match size {
                        HitSize::Heavy => GOLD,
                        HitSize::Solid => pale(self.col[n.att]),
                        HitSize::Tap => WHITE,
                    };
                    let sc = base + u32::from(u < 2.0 * F);
                    lines.push((digits, sc, col, INK));
                    rise = 14.0 * ease_out(u / (7.0 * F)) + 0.4 * u / F;
                    jx = if size == HitSize::Heavy && u < 7.0 * F {
                        if frames(u) % 2 == 1 { 2.0 } else { -2.0 }
                    } else {
                        0.0
                    };
                }
                NumKind::Run => {
                    life = RUN_S;
                    let last_hit = n.parts.iter().rev().find(|p| p.0 <= now).map_or(n.t0(), |p| p.0);
                    let slam = u - 4.0 * F;
                    // (Aedan, 2026-12-06: the text does not grow when the run ends; it only turns gold)
                    let sc = base + u32::from(now - last_hit < 2.0 * F && u < 0.0 + 1e-9);
                    let col = if slam >= 0.0 { GOLD } else { pale(self.col[n.att]) };
                    lines.push((digits, sc, col, INK));
                    let count = n.hits_at(now);
                    if count >= 2 {
                        let c2 = if slam >= 0.0 { GOLD } else { WHITE };
                        lines.push((format!("{count} HITS"), 1, c2, INK));
                    }
                    rise = 8.0 * ease_out(since0 / (6.0 * F));
                    jx = 0.0;
                }
                NumKind::Crit(times) => {
                    life = CRIT_S;
                    let j = if u < 6.0 * F {
                        if frames(u) % 2 == 1 { 2.0 } else { -2.0 }
                    } else {
                        0.0
                    };
                    lines.push(("CRIT!".to_string(), 3, RED, INK));
                    lines.push((digits, base + 1 + u32::from(u < 2.0 * F), WHITE, DARK_RED));
                    if u > 5.0 * F {
                        lines.push((
                            format!("{}X USUAL", times.round() as i64),
                            1,
                            [255.0, 176.0, 168.0],
                            INK,
                        ));
                    }
                    rise = 10.0 * (1.0 - ease_out(u / (3.0 * F)));
                    rise = -rise;
                    jx = j;
                }
                NumKind::Ko => {
                    life = KO_S;
                    let sc = if u < 3.0 * F {
                        9 - frames(u).clamp(0, 3) as u32
                    } else {
                        6
                    };
                    lines.push((digits, sc, RED, INK));
                    rise = 0.0;
                    jx = if u < 8.0 * F {
                        if frames(u) % 2 == 1 { 3.0 } else { -3.0 }
                    } else {
                        0.0
                    };
                }
            }
            let a = tail_fade(u, life, if n.kind == NumKind::Ko { 8.0 * F } else { 6.0 * F });
            if a <= 0.0 {
                continue;
            }
            // the block of lines: beside the ball that was hit, away from the hitter, above it
            let sizes: Vec<(f64, f64)> = lines.iter().map(|l| text_size(&l.0, l.1)).collect();
            let bw = sizes.iter().map(|s| s.0).fold(0.0, f64::max);
            let bh: f64 = sizes.iter().map(|s| s.1 + 2.0).sum::<f64>() - 2.0;
            let off = if n.kind == NumKind::Ko { 0.0 } else { 22.0 };
            let mut cx = v.0 + side * off;
            let mut top = v.1 - 20.0 - bh - rise;
            if n.kind == NumKind::Ko {
                top = v.1 - 40.0 - bh;
            }
            // inside the safe zone, above the HUD, clear of the banners and of the numbers already placed
            let (lo, hi) = (f64::from(SAFE.0) + 2.0 + bw / 2.0, f64::from(SAFE.2) - 2.0 - bw / 2.0);
            cx = cx.clamp(lo, hi.max(lo));
            for _ in 0..4 {
                let bx = (cx - bw / 2.0, top, cx + bw / 2.0, top + bh);
                if let Some(b) = banners.iter().chain(placed.iter()).find(|b| overlaps(bx, **b)) {
                    // a banner pushes it below, a number already there pushes it above
                    if banners.contains(b) {
                        top = b.3 + 2.0
                    } else {
                        top = b.1 - bh - 3.0
                    };
                } else {
                    break;
                }
            }
            top = top.clamp(f64::from(SAFE.1) + 2.0, HUD_TOP - bh - 2.0);
            placed.push((cx - bw / 2.0, top, cx + bw / 2.0, top + bh));
            // K2 and D9: a burst behind the first moments
            if let NumKind::Crit(_) = n.kind
                && u < 8.0 * F
            {
                let c = (cx, top + bh * 0.55);
                px::ink_star(
                    img,
                    c,
                    34.0 - u / F * 2.0,
                    14.0,
                    10,
                    u / F * 0.1,
                    RED,
                    (8.0 * F - u) / (8.0 * F),
                );
            }
            let mut y = top;
            for (i, (s, sc, col, ol)) in lines.iter().enumerate() {
                let jj = if i % 2 == 0 { jx } else { -jx };
                text(
                    img,
                    s,
                    cx + jj,
                    y + (sizes[i].1 - 7.0 * f64::from(*sc)) / 2.0,
                    *sc,
                    *col,
                    *ol,
                    a,
                );
                y += sizes[i].1 + 2.0;
            }
        }
    }

    /// B2 and K2's bar, on the finished bytes after the HUD: a heavy hit's crack on the bar, the loser's bar
    /// breaking apart at the K.O., and the hit fighter's half of the HUD jolting.
    pub(crate) fn bold_hits_hud(&self, img: &mut Rgb8, hud: &Hud, t: f64) {
        let hx = &self.hit_fx;
        if !hx.on || t < self.show.grid.t_fight {
            return;
        }
        let tc = self.fx_clock(t);
        // B2: a heavy hit cracks the bar where its HP now ends
        for &(th, _, vic, size) in &hx.pops {
            let u = tc - th;
            if size != HitSize::Heavy || !(0.0..CRACK_S).contains(&u) || (vic == self.lose && t >= self.t_ko) {
                continue;
            }
            let (xa, xb, y0, y1) = hud.bars[vic];
            let w = f64::from(xb - xa);
            let hp = (self.hp_at(vic, t) / 100.0).clamp(0.0, 1.0);
            let x = if vic == 0 {
                f64::from(xa) + w * hp
            } else {
                f64::from(xb) - w * hp
            };
            let (y0, y1) = (f64::from(y0), f64::from(y1));
            let a = tail_fade(u, CRACK_S, 8.0 * F);
            let pts = [
                (x - 2.0, y0 - 3.0),
                (x + 2.0, y0 + 1.0),
                (x - 1.0, y1 - 2.0),
                (x + 3.0, y1 + 3.0),
            ];
            px::ink_polyline(img, &pts, 1.0, WHITE, a);
            px::ink_line(img, (x + 2.0, y0 + 1.0), (x + 9.0, y0 - 2.0), 1.0, WHITE, a);
        }
        // K2: the loser's bar breaks into pieces that fall away
        let u = t - self.t_ko;
        if hx.ko.is_some() && (0.0..SHATTER_S).contains(&u) {
            let (xa, xb, y0, y1) = hud.bars[self.lose];
            let n: u32 = 14;
            let w = f64::from(xb - xa) / f64::from(n);
            let hgt = f64::from(y1 - y0);
            let col = self.col[self.lose];
            let a = tail_fade(u, SHATTER_S, 8.0 * F);
            for i in 0..n {
                let r = |j: u64| px::rnd(9001, u64::from(i) * 5 + j);
                let fr = (u / F - 2.0).max(0.0);
                let x = f64::from(xa) + w * f64::from(i) + (r(0) - 0.5) * 3.0 * fr;
                let y = f64::from(y0) + (-2.0 - r(1) * 3.0) * fr + 0.4 * fr * fr;
                let piece = [(x, y), (x + w, y), (x + w, y + hgt), (x, y + hgt)];
                px::ink_poly(img, &piece, if u < 3.0 * F { WHITE } else { col }, a);
            }
        }
        // B2: the hit fighter's half of the HUD jolts down and back, a heavy hit sideways too
        let mut amp = [(0.0f64, 0.0f64); 2];
        for &(th, _, vic, size) in &hx.pops {
            let u = tc - th;
            if !(0.0..JOLT_S).contains(&u) {
                continue;
            }
            let big = match size {
                HitSize::Tap => 2.0,
                HitSize::Solid => 3.0,
                HitSize::Heavy => 6.0,
            };
            let k = 1.0 - u / JOLT_S;
            let dy = big * dmath::cos(u / F * 1.6) * k;
            let dx = if size == HitSize::Heavy {
                dmath::sin(u / F * 2.7) * 2.0 * k
            } else {
                0.0
            };
            if dy.abs() + dx.abs() > amp[vic].0.abs() + amp[vic].1.abs() {
                amp[vic] = (dx, dy);
            }
        }
        let mid = (hud.bars[0].1 + hud.bars[1].0) / 2;
        for (k, &(dx, dy)) in amp.iter().enumerate() {
            let (dx, dy) = (dx.round() as i32, dy.round() as i32);
            if dx == 0 && dy == 0 {
                continue;
            }
            let (x0, x1) = if k == 0 {
                (hud.bars[0].0 - 4, mid)
            } else {
                (mid, hud.bars[1].1 + 4)
            };
            shift(img, (x0, hud.top, x1, SAFE.3), dx, dy);
        }
    }
}

/// Moves the pixels of the box `(x0, y0, x1, y1)` (ends exclusive) by `(dx, dy)` inside it; what is uncovered
/// repeats the box's own edge.
fn shift(img: &mut Rgb8, (x0, y0, x1, y1): (i32, i32, i32, i32), dx: i32, dy: i32) {
    let (x0, y0) = (x0.max(0), y0.max(0));
    let (x1, y1) = (x1.min(img.w as i32), y1.min(img.h as i32));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let old = img.clone();
    for y in y0..y1 {
        let sy = (y - dy).clamp(y0, y1 - 1);
        for x in x0..x1 {
            let sx = (x - dx).clamp(x0, x1 - 1);
            let src = old.px(sx as usize, sy as usize).to_vec();
            img.px_mut(x as usize, y as usize).copy_from_slice(&src);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(t: f64, att: usize, dmg: f64) -> Hit {
        Hit {
            t,
            att,
            vic: 1 - att,
            dmg,
        }
    }

    #[test]
    fn fast_hits_add_up_and_a_lone_hit_is_plain() {
        // eight 1.7 HP drum-roll hits under 0.4 s apart, then one hit back, then a lone hit later
        let mut hits: Vec<Hit> = (0..8).map(|i| h(10.0 + 0.15 * f64::from(i), 0, 1.7)).collect();
        hits.push(h(11.3, 1, 2.0));
        hits.push(h(13.0, 0, 1.7));
        let nums = numbers(&hits, None);
        assert_eq!(nums.len(), 3);
        assert_eq!(nums[0].kind, NumKind::Run);
        assert_eq!(nums[0].hits_at(f64::INFINITY), 8);
        assert_eq!(shown(nums[0].sum(), 1.0), 14);
        assert_eq!(nums[1].kind, NumKind::Plain);
        assert_eq!(nums[2].kind, NumKind::Plain);
        // part-way through the run the number shows only the hits so far
        assert_eq!(shown(nums[0].sum_at(10.31), 1.0), 5);
    }

    #[test]
    fn a_steady_drain_shows_a_total_every_run_max() {
        // the Oboe's sting: a 0.3 HP hit every 0.21 s for 6 s; no number may stay open past RUN_MAX
        let hits: Vec<Hit> = (0..29).map(|i| h(10.0 + 0.21 * f64::from(i), 1, 0.3)).collect();
        let nums = numbers(&hits, None);
        assert!(nums.len() >= 4, "{} numbers", nums.len());
        for n in &nums {
            assert!(n.t1() - n.t0() < RUN_MAX);
            assert_eq!(n.kind, NumKind::Run);
        }
        let total: f64 = nums.iter().map(Num::sum).sum();
        assert!((total - 8.7).abs() < 1e-9);
    }

    #[test]
    fn hits_that_land_together_are_one_plain_number() {
        let hits: Vec<Hit> = (0..5).map(|_| h(20.0, 0, 1.1)).collect();
        let nums = numbers(&hits, None);
        assert_eq!(nums.len(), 1);
        assert_eq!(nums[0].kind, NumKind::Plain);
        assert_eq!(shown(nums[0].sum(), 1.0), 6);
    }

    #[test]
    fn a_crit_is_three_times_the_usual_hit_and_stands_alone() {
        // the usual hit is 0.85; a 9.35 hit is 11 times that; a 2.6 hit is 3 times but under 4 HP
        let mut hits: Vec<Hit> = (0..9).map(|i| h(f64::from(i), 0, 0.85)).collect();
        hits.push(h(9.1, 0, 9.35));
        hits.push(h(9.3, 0, 0.85));
        hits.push(h(20.0, 0, 2.6));
        let nums = numbers(&hits, None);
        let crit = nums
            .iter()
            .find(|n| matches!(n.kind, NumKind::Crit(_)))
            .expect("a crit");
        assert_eq!(crit.parts, vec![(9.1, 9.35)]);
        assert!(matches!(crit.kind, NumKind::Crit(x) if (x - 11.0).abs() < 0.01));
        assert_eq!(nums.iter().filter(|n| matches!(n.kind, NumKind::Crit(_))).count(), 1);
        // the hit just after the crit starts a number of its own
        assert!(nums.iter().any(|n| n.parts == vec![(9.3, 0.85)]));
    }

    #[test]
    fn the_ko_blow_wins_over_everything() {
        let hits = vec![h(50.0, 1, 2.7), h(50.2, 1, 2.7)];
        let nums = numbers(&hits, Some(1));
        assert_eq!(nums.len(), 2);
        assert_eq!(nums[0].kind, NumKind::Plain);
        assert_eq!(nums[1].kind, NumKind::Ko);
    }

    #[test]
    fn hits_landing_with_the_finishing_hit_join_it() {
        let hits = vec![h(50.0, 1, 1.5), h(50.0, 1, 1.5)];
        let nums = numbers(&hits, Some(0));
        assert_eq!(nums.len(), 1);
        assert_eq!(nums[0].kind, NumKind::Ko);
        assert_eq!(shown(nums[0].sum(), 1.0), 3);
    }

    #[test]
    fn a_ball_flashes_at_most_once_a_tenth_of_a_second() {
        let pops: Vec<(f64, usize, HitSize)> = (0..8)
            .map(|i| (10.0 + 0.05 * f64::from(i), 1, HitSize::Solid))
            .collect();
        let f = flashes(&pops);
        assert_eq!(f[1].len(), 4);
        assert!(f[0].is_empty());
        let f = flashes(&[(1.0, 0, HitSize::Tap), (1.05, 0, HitSize::Heavy)]);
        assert_eq!(f[0], vec![(1.0, true)]);
    }

    #[test]
    fn shown_damage_is_rounded_and_never_zero() {
        assert_eq!(shown(0.4, 1.0), 1);
        assert_eq!(shown(1.5, 1.0), 2);
        assert_eq!(shown(14.63, 1.0), 15);
        // the rework's 1000 HP: the same hits, times ten
        assert_eq!(shown(0.7, 10.0), 7);
        assert_eq!(shown(0.04, 10.0), 1);
        assert_eq!(shown(14.63, 10.0), 146);
    }
}
