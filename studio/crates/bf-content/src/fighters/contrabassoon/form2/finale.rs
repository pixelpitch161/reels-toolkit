//! The end of a fight. It won: a toilet pops up under it, it writes the bill, all gleams, it pulls the chain once more, and
//! flushes itself; the duck looks out; then it comes back the way everybody else did. It lost: its wrench comes down with a
//! CLANG, and one after the other every leak in the ring stops by itself. The wrench gleams.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;

use super::act::Scene;
use super::draw::{letter, shadow};
use super::flush::spout;
use super::kit::{
    self, CHINA, DUCK, FOAM, INK, P2, Pix, RED, STEEL, W2, WATER, WHITE, bar, crown, deep, drops, duck, edge, fill,
    gleam, lerp, lerp2, line, oval, pop, ppu, px, quack, slab, ss, star,
};
use super::works::Works;
use super::wrench;

/// Its shatter parts and how many of each.
pub(super) const PARTS: [(&str, usize); 4] = [("pipe", 4), ("bend", 2), ("nut", 5), ("wood", 4)];

/// How high it sits on its toilet (units).
const SIT: f64 = 1.22;
/// The green of a tick.
const TICK: V3 = [40.0, 168.0, 84.0];
/// Red-brown maple: the edge, the face, the light.
const WOOD: [V3; 3] = [[58.0, 18.0, 16.0], [122.0, 46.0, 36.0], [186.0, 92.0, 70.0]];

/// When what happens, if it won (seconds of the video).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Won {
    /// The toilet pops up; the bill's three lines.
    pub(crate) sits: f64,
    pub(crate) bill: [f64; 3],
    /// All gleams; the chain comes down; it is pulled.
    pub(crate) gleams: f64,
    pub(crate) chain: f64,
    pub(crate) pulls: f64,
    /// Down it goes; it is gone; it falls out of the pipe; it is back.
    pub(crate) glug: f64,
    pub(crate) gone: f64,
    pub(crate) falls: f64,
    pub(crate) splash: f64,
    pub(crate) quack: f64,
    /// Everything is cleared away from here on.
    pub(crate) end: f64,
}

/// The same if it lost: the wrench is down; the leaks stop, one after the other from the first on, a step apart; it
/// gleams.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Lost {
    pub(crate) clang: f64,
    pub(crate) stops: f64,
    pub(crate) step: f64,
    pub(crate) fixed: f64,
    pub(crate) quack: f64,
    pub(crate) end: f64,
}

/// Its win: between the K.O.'s freeze, which ends at `hs`, and `end`, where the loser is put together again.
pub(crate) fn won(hs: f64, end: f64) -> Won {
    // (faster if there is not much time left)
    let k = ((end - hs - 0.4) / 7.6).clamp(0.3, 1.0);
    let at = |x: f64| hs + x * k;
    Won {
        sits: at(1.45),
        bill: [at(2.1), at(2.5), at(2.9)],
        gleams: at(3.5),
        chain: at(4.0),
        pulls: at(4.4),
        glug: at(4.55),
        gone: at(5.35),
        falls: at(6.35),
        splash: at(6.65),
        quack: at(7.35),
        end,
    }
}

/// Its loss with `n` leaks open.
pub(crate) fn lost(hs: f64, end: f64, n: usize, beat: f64) -> Lost {
    let k = ((end - hs - 0.4) / 5.6).clamp(0.3, 1.0);
    let at = |x: f64| hs + x * k;
    let step = 0.5 * beat * k;
    let last = at(1.7) + step * (n.max(1) - 1) as f64;
    Lost {
        clang: at(0.95),
        stops: at(1.7),
        step,
        fixed: last + 0.65 * k,
        quack: last + 1.9 * k,
        end,
    }
}

/// The end as the picture needs it.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct End {
    k: usize,
    won: Option<Won>,
    lost: Option<Lost>,
    /// How many leaks it made, and whether one of them still has the duck.
    leaks: usize,
    duck: bool,
}

/// The layers.
mod kind {
    pub(super) const BEHIND: u32 = 0;
    pub(super) const FRONT: u32 = 1;
    pub(super) const BACK: u32 = 2;
    pub(super) const DUCK: u32 = 3;
    pub(super) const OVER: u32 = 4;
}

impl End {
    pub(super) fn of(p: &PictureCtx, k: usize, works: &Works) -> End {
        let end = p.show.grid.t_reassemble;
        let mut e = End {
            k,
            leaks: works.made(),
            ..End::default()
        };
        if !p.t_ko.is_finite() {
            return e;
        }
        if k == p.win {
            e.won = Some(won(p.t_hs, end));
        } else {
            let n = works.open(p.t_ko);
            e.lost = Some(lost(p.t_hs, end, n, p.show.grid.beat));
            e.duck = works.keeps_duck();
        }
        e
    }

    /// Where the toilet stands on the picture (its foot), and how big it is.
    fn toilet(s: &Scene<'_>, w: &Won) -> (P2, f64) {
        let k = pop(ss(w.sits, w.sits + 0.24, s.f.t)) * (1.0 - ss(w.end, w.end + 0.35, s.f.t));
        (px(s.cam(), s.me, 0.0), k)
    }

    /// How the plumber sits, spins, falls: `(lift, sx, sy, scale, seen)`.
    fn seat(w: &Won, t: f64) -> (f64, f64, f64, f64, bool) {
        if t < w.sits {
            return (0.0, 1.0, 1.0, 1.0, true);
        }
        if t < w.glug {
            let u = ((t - w.sits) / 0.34).min(1.0);
            let rock = 0.03 * dmath::sin(7.0 * (t - w.sits));
            let pull = ss(w.chain + 0.2, w.pulls, t) * (1.0 - ss(w.pulls, w.glug, t));
            return (
                SIT * ss(0.0, 0.7, u) + 2.2 * u * (1.0 - u),
                1.0 + rock - 0.08 * pull,
                1.0 - rock + 0.12 * pull,
                1.0,
                true,
            );
        }
        if t < w.gone {
            let u = (t - w.glug) / (w.gone - w.glug);
            return (SIT - 0.85 * u * u, 1.0, 1.0, 1.0 - 0.8 * u * u, true);
        }
        if t < w.falls {
            return (0.0, 1.0, 1.0, 1.0, false);
        }
        if t < w.splash {
            let u = (t - w.falls) / (w.splash - w.falls);
            return (SIT + 13.0 * (1.0 - u), 0.88, 1.16, 1.0, true);
        }
        let age = t - w.splash;
        let q = dmath::exp(-6.0 * age) * dmath::cos(19.0 * age);
        let away = ss(w.end, w.end + 0.3, t);
        (SIT * (1.0 - away), 1.0 + 0.3 * q, 1.0 - 0.3 * q, 1.0, true)
    }

    /// The plumber's ball after the K.O.
    pub(super) fn state(&self, kk: usize, st: &mut BallState, t: f64) {
        let Some(w) = self.won.filter(|_| kk == self.k) else {
            return;
        };
        let (lift, sx, sy, scale, seen) = Self::seat(&w, t);
        if !seen {
            st.vis = false;
            return;
        }
        if t >= w.sits && t < w.end + 0.4 {
            st.lift = lift;
            st.sx = Some(sx);
            st.sy = Some(sy);
            st.scale *= scale;
        }
    }

    /// How far it has turned over.
    pub(super) fn turned(&self, kk: usize, t: f64) -> f64 {
        let Some(w) = self.won.filter(|_| kk == self.k) else {
            return 0.0;
        };
        if t >= w.glug && t < w.gone {
            let u = (t - w.glug) / (w.gone - w.glug);
            return TAU * 2.6 * u * u;
        }
        if t >= w.falls && t < w.splash {
            return TAU * (t - w.splash) * 2.0;
        }
        0.0
    }

    /// What there is to draw.
    pub(super) fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let t = s.f.t;
        let mut all = Vec::new();
        if let Some(w) = self.won
            && t >= w.sits
            && t < w.end + 0.4
        {
            let d = deep(s.cam(), s.me, R + s.me_z);
            all.push((d + 0.6, kind::BEHIND));
            all.push((d - 0.4, kind::FRONT));
            if s.f.fs[self.k].vis {
                all.push((d + 0.03, kind::BACK));
            }
            all.push((d - if t < w.splash { 0.2 } else { 0.5 }, kind::DUCK));
            all.push((f64::MIN, kind::OVER));
        }
        all
    }

    /// Over the finished ring, its own splinters too: what is left of a beaten plumber.
    pub(super) fn after(&self, s: &Scene<'_>, arr: &mut Pix) {
        if let Some(l) = self.lost
            && (s.p.t_hs..l.end + 0.9).contains(&s.f.t)
        {
            self.beaten(s, &l, arr);
        }
    }

    pub(super) fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Pix) {
        let Some(w) = self.won else { return };
        let t = s.f.t;
        let (c, k) = Self::toilet(s, &w);
        match layer {
            kind::BEHIND => {
                back(arr, c, k);
                water(
                    arr,
                    c,
                    k,
                    t,
                    ss(w.glug, w.glug + 0.2, t) * (1.0 - ss(w.gone, w.gone + 0.6, t)),
                );
            }
            kind::FRONT => front(arr, c, k),
            kind::BACK => {
                let (q, r) = (s.me_px(), s.ball_r(s.me) * s.f.fs[self.k].scale);
                if r > 12.0 {
                    let at = (q.0 + 0.6 * r, q.1 - 0.72 * r);
                    wrench::flat(arr, at, -0.8, 21.0, [RED, STEEL]);
                }
            }
            kind::DUCK => Self::looks_out(s, &w, c, arr),
            _ => self.over(s, &w, c, arr),
        }
    }

    /// The duck: up out of the bowl once the plumber is gone; on its head in the end.
    fn looks_out(s: &Scene<'_>, w: &Won, c: P2, arr: &mut Pix) {
        let t = s.f.t;
        if t < w.gone {
            return;
        }
        let q = s.me_px();
        let head = |s: &Scene<'_>| (q.0, q.1 - s.ball_r(s.me) - 5.0);
        if t < w.splash {
            let u = ss(w.gone + 0.1, w.gone + 0.35, t);
            let bob = 1.5 * dmath::sin(9.0 * t);
            // left, right
            let left = ((t - w.gone) / (w.falls - w.gone) * 3.0) as i64 % 2 == 0;
            if u > 0.02 {
                duck(arr, (c.0, c.1 - 34.0 + 16.0 * (1.0 - u) + bob), 1.15, left, 0.0);
            }
            return;
        }
        let u = ((t - w.splash) / (w.quack - w.splash)).clamp(0.0, 1.0);
        let k = 1.0 - ss(w.end - 0.1, w.end + 0.2, t);
        if k < 0.1 {
            return;
        }
        let to = head(s);
        let p = (to.0, lerp(c.1 - 34.0, to.1, u) - 300.0 * u * (1.0 - u));
        let lands = dmath::exp(-7.0 * (t - w.quack).max(0.0)) * dmath::sin(20.0 * (t - w.quack).max(0.0));
        duck(arr, (p.0, p.1 - 3.0 * lands.abs()), 1.15 * k, true, 2.0 * TAU * u);
    }

    /// The bill, the words, the splash.
    fn over(&self, s: &Scene<'_>, w: &Won, c: P2, arr: &mut Pix) {
        let t = s.f.t;
        bill(arr, (c.0 + 92.0, c.1 - 52.0), w, t, self.leaks);
        // a job well done
        gleam(arr, (c.0 - 33.0, c.1 - 84.0), 30.0, t - w.gleams, 0.8);
        if t > w.gone && t < w.splash + 0.45 {
            // the way back
            let u = ss(w.gone + 0.3, w.gone + 0.6, t) * (1.0 - ss(w.splash + 0.1, w.splash + 0.4, t));
            let comes =
                ((t - w.falls + 0.1) / 0.1).clamp(0.0, 1.0) * (1.0 - ((t - w.falls - 0.06) / 0.1).clamp(0.0, 1.0));
            spout(
                arr,
                c.0,
                u,
                comes,
                t,
                if t < w.falls {
                    ss(w.falls - 0.5, w.falls, t)
                } else {
                    0.0
                },
            );
        }
        let age = t - w.splash;
        if (0.0..0.45).contains(&age) {
            let u = age / 0.45;
            let g = 34.0 + 16.0 * (1.0 - (1.0 - u) * (1.0 - u));
            crown(
                arr,
                (c.0, c.1 - 24.0),
                g,
                0.5 * g,
                34.0 * (1.0 - u) * (0.4 + 2.0 * u).min(1.0),
                9,
                true,
                0.3,
            );
        }
        if (0.0..0.16).contains(&age) {
            star(arr, (c.0, c.1 - 24.0), 24.0, 70.0, 10, age / 0.16, 9, FOAM);
        }
        drops(arr, s.cam(), s.me, 1.4, age, 0.9, 20, 3.0, 2.4, None, 17);
        let head = s.me_px();
        quack(arr, (head.0, head.1 - s.ball_r(s.me) - 5.0), 1.15, true, t - w.quack);
    }

    /// The wrench of a beaten plumber, and what becomes of its work.
    fn beaten(&self, s: &Scene<'_>, l: &Lost, arr: &mut Pix) {
        let (p, t) = (s.p, s.f.t);
        let (from, to) = (p.p_ko[self.k], rest(p, self.k));
        let back = ss(l.end, l.end + 0.9, t);
        let u = ((t - p.t_hs) / (l.clang - p.t_hs)).clamp(0.0, 1.0);
        let age = t - l.clang;
        // one small hop after the CLANG
        let hop = (age / 0.22).clamp(0.0, 1.0);
        let z = R * (1.0 - u) + 15.0 * u * (1.0 - u) + 1.3 * hop * (1.0 - hop) + 3.6 * back * (1.0 - back);
        let at = lerp2(lerp2(from, to, u), from, back);
        let th = 0.35 + TAU * 2.5 * (u - 1.0) + 0.5 * dmath::sin(PI * hop) + 6.0 * back;
        let ground = px(s.cam(), at, 0.0);
        shadow(
            arr,
            (ground.0, ground.1 + 3.0),
            24.0,
            8.0,
            lerp(0.45, 0.15, (z / 3.0).min(1.0)),
        );
        let c = px(s.cam(), at, z);
        let k = 24.0 * (1.0 - 0.7 * back);
        if back < 1.0 {
            wrench::flat(arr, c, th, k, [RED, STEEL]);
        }
        if (0.0..0.2).contains(&age) {
            star(arr, c, 16.0, 52.0, 10, age / 0.2, 21, WHITE);
        }
        // nobody works here any more, and everything does
        gleam(arr, (c.0 - 14.0, c.1 - 12.0), 34.0, t - l.fixed, 0.9);
        // (on the side away from whoever has won)
        let beside = ground.0 + if ground.0 < 180.0 { -46.0 } else { 46.0 };
        if !self.duck {
            // it drops in beside it
            let v = ((t - l.fixed - 0.1) / 0.45).clamp(0.0, 1.0);
            if v > 0.0 && back < 0.9 {
                let hop = ((t - l.fixed - 0.55) / 0.2).clamp(0.0, 1.0);
                let y = ground.1 - 12.0 - 260.0 * (1.0 - v * v) - 20.0 * hop * (1.0 - hop);
                duck(arr, (beside, y), 1.0 - back, ground.0 > 180.0, 0.0);
                quack(arr, (beside, y), 1.0, ground.0 > 180.0, t - l.quack);
            }
        }
    }
}

/// Where its wrench comes to lie: on the near side of the ring, to the left or the right, wherever its splinters are not.
fn rest(p: &PictureCtx, k: usize) -> W2 {
    let q = p.p_ko[k];
    let x = if q[0] - q[1] > 0.0 { -1.75 } else { 1.75 };
    kit::screen(x, 0.95)
}

/// The cistern and what of the bowl is behind whoever sits on it: `c` its foot, `k` its size.
fn back(arr: &mut Pix, c: P2, k: f64) {
    if k < 0.05 {
        return;
    }
    let q = |x: f64, y: f64| (c.0 + k * x, c.1 + k * y);
    let rect = |x0: f64, y0: f64, x1: f64, y1: f64| [q(x0, y0), q(x1, y0), q(x1, y1), q(x0, y1)];
    shadow(arr, (c.0 + 6.0, c.1 + 6.0), 34.0 * k, 13.0 * k, 0.4);
    slab(arr, &rect(-38.0, -80.0, 38.0, -30.0), 0.0, CHINA);
    fill(arr, &rect(29.0, -78.0, 38.0, -30.0), CHINA[0], 1.0);
    slab(arr, &rect(-42.0, -90.0, 42.0, -80.0), 2.0, [CHINA[0], CHINA[1], WHITE]);
    // the bowl's rim, all round
    let m = q(0.0, -26.0);
    oval(arr, m, 35.0 * k + 2.0, 17.0 * k + 2.0, INK, 1.0);
    oval(arr, m, 35.0 * k, 17.0 * k, CHINA[2], 1.0);
    oval(arr, m, 24.0 * k + 1.6, 10.5 * k + 1.6, INK, 1.0);
}

/// What is in it; `spin` strong it goes round.
fn water(arr: &mut Pix, c: P2, k: f64, t: f64, spin: f64) {
    let m = (c.0, c.1 - 26.0 * k);
    kit::round(m, 24.0 * k, 10.5 * k, |x, y, d| {
        let a = dmath::atan2((y as f64 + 0.5 - m.1) / 0.44, x as f64 + 0.5 - m.0);
        let s = (2.0 * a / TAU + 1.2 * d + (0.15 + 2.6 * spin) * t).rem_euclid(1.0);
        let col = if (y as f64) < m.1 - 5.5 * k {
            CHINA[0]
        } else if s < 0.2 + 0.1 * spin {
            FOAM
        } else if s < 0.45 {
            WATER[2]
        } else {
            WATER[1]
        };
        kit::put(arr, x, y, col, 1.0);
    });
}

/// The near half of the rim, the bowl under it and its foot.
fn front(arr: &mut Pix, c: P2, k: f64) {
    if k < 0.05 {
        return;
    }
    let q = |x: f64, y: f64| (c.0 + k * x, c.1 + k * y);
    let half = |rx: f64, ry: f64, back: bool| -> Vec<P2> {
        (0..=16)
            .map(|i| {
                let a = PI * f64::from(if back { 16 - i } else { i }) / 16.0;
                q(rx * dmath::cos(a), -26.0 + ry * dmath::sin(a))
            })
            .collect()
    };
    // the bowl: from the rim down to its foot
    let mut body = half(33.0, 15.0, false);
    body.extend([q(-20.0, -2.0), q(-16.0, 7.0), q(16.0, 7.0), q(20.0, -2.0)]);
    edge(arr, &body, 3.6, INK, 1.0);
    fill(arr, &body, CHINA[1], 1.0);
    fill(
        arr,
        &[q(8.0, -12.0), q(28.0, -18.0), q(20.0, -2.0), q(16.0, 7.0), q(8.0, 7.0)],
        CHINA[0],
        1.0,
    );
    line(arr, q(-22.0, -12.0), q(-15.0, 0.0), 2.4 * k, WHITE, 1.0);
    // the seat on it
    let mut rim = half(35.0, 17.0, false);
    rim.extend(half(24.0, 10.5, true));
    edge(arr, &rim, 3.2, INK, 1.0);
    fill(arr, &rim, CHINA[2], 1.0);
    let mut low = half(35.0, 17.0, false);
    low.extend(half(32.0, 14.6, true));
    fill(arr, &low, CHINA[0], 1.0);
}

/// A word in the font's own shapes, `sc` pixels a dot, its upper left corner at `(x, y)`.
fn write(arr: &mut Pix, word: &str, x: i64, y: i64, sc: i64, col: V3) {
    for (i, ch) in word.chars().enumerate() {
        let Some(g) = letter(ch) else { continue };
        for (r, row) in g.iter().enumerate() {
            for (j, _) in row.iter().enumerate().filter(|q| *q.1) {
                for (a, b) in (0..sc).flat_map(|a| (0..sc).map(move |b| (a, b))) {
                    let q = (x + sc * (6 * i as i64 + j as i64) + a, y + sc * r as i64 + b);
                    kit::put(arr, q.0, q.1, col, 1.0);
                }
            }
        }
    }
}

/// The bill, on what was at hand: a strip off the roll, its middle at `c` once it is all there.
fn bill(arr: &mut Pix, c: P2, w: &Won, t: f64, leaks: usize) {
    let on = ss(w.bill[0] - 0.3, w.bill[0], t) * (1.0 - ss(w.end, w.end + 0.3, t));
    if on < 0.02 {
        return;
    }
    let half = 45.0;
    let (x0, x1, y0) = (c.0 - half, c.0 + half, c.1 - 34.0);
    // it runs out line by line
    let mut l = 8.0;
    for b in w.bill {
        l += 19.0 * ss(b - 0.14, b, t);
    }
    let l = l * on;
    let wave = |y: f64| 1.4 * dmath::sin(0.09 * y + 3.0 * t) * (y / 60.0);
    let mut strip: Vec<P2> = (0..=6)
        .map(|i| l * f64::from(i) / 6.0)
        .map(|y| (x1 + wave(y), y0 + y))
        .collect();
    // its torn end
    for i in 0..=12 {
        let v = f64::from(i) / 12.0;
        strip.push((lerp(x1, x0, v) + wave(l), y0 + l + if i % 2 == 0 { 0.0 } else { 3.6 }));
    }
    strip.extend(
        (0..=6)
            .rev()
            .map(|i| l * f64::from(i) / 6.0)
            .map(|y| (x0 + wave(y), y0 + y)),
    );
    edge(arr, &strip, 4.0, INK, 1.0);
    fill(arr, &strip, CHINA[2], 1.0);
    // the roll it comes off
    bar(arr, (x0 - 3.0, y0 - 5.0), (x1 + 3.0, y0 - 5.0), 19.0, CHINA);
    for x in [x0 - 5.0, x1 + 5.0] {
        oval(arr, (x, y0 - 5.0), 4.4, 9.4, INK, 1.0);
        oval(arr, (x, y0 - 5.0), 2.8, 7.4, [176.0, 128.0, 80.0], 1.0);
        oval(arr, (x, y0 - 5.0), 1.4, 3.6, INK, 1.0);
    }
    // its leaks, what is done, what that costs
    for (i, n) in [leaks, 0, 1000].into_iter().enumerate() {
        if t < w.bill[i] || l < 19.0 * (i as f64 + 1.0) {
            continue;
        }
        let n = n.to_string();
        let y = (y0 + 9.0 + 19.0 * i as f64).round() as i64;
        let dx = wave(9.0 + 19.0 * i as f64);
        let col = if i == 2 { RED[1] } else { INK };
        let at = (x0 + 13.0 + dx, y as f64 + 6.5);
        match i {
            0 => {
                let tip = [(at.0, at.1 - 9.0), (at.0 + 4.6, at.1 + 0.5), (at.0 - 4.6, at.1 + 0.5)];
                edge(arr, &tip, 2.6, INK, 1.0);
                oval(arr, (at.0, at.1 + 2.0), 6.6, 6.0, INK, 1.0);
                fill(arr, &tip, WATER[1], 1.0);
                oval(arr, (at.0, at.1 + 2.0), 5.2, 4.6, WATER[1], 1.0);
                oval(arr, (at.0 - 1.8, at.1 + 1.6), 1.6, 1.8, FOAM, 1.0);
            }
            1 => {
                let tick = [(at.0 - 6.0, at.1), (at.0 - 1.5, at.1 + 5.0), (at.0 + 6.5, at.1 - 6.0)];
                for (w, col) in [(6.4, INK), (3.4, TICK)] {
                    line(arr, tick[0], tick[1], w, col, 1.0);
                    line(arr, tick[1], tick[2], w, col, 1.0);
                }
            }
            _ => {
                oval(arr, at, 7.6, 7.6, INK, 1.0);
                oval(arr, at, 6.0, 6.0, DUCK[1], 1.0);
                oval(arr, at, 3.6, 3.6, DUCK[0], 1.0);
                oval(arr, (at.0 - 0.6, at.1 - 0.6), 2.6, 2.6, DUCK[2], 1.0);
            }
        }
        let right = x1 - 3.0 + dx - (12.0 * n.len() as f64 - 2.0);
        write(arr, &n, right.round() as i64, y, 2, col);
    }
}

// ------------------------------------------------------------------ what is left of it

/// A corner of a part: `l` along it and `a` across it from its middle `pos`, as it lies turned by `rot` and tipped over by
/// `tip` (0: flat).
fn corner(cam: &Cam, pos: V3, rot: f64, tip: f64, l: f64, a: f64) -> P2 {
    let (c, s) = (dmath::cos(rot), dmath::sin(rot));
    let (flat, up) = (a * dmath::cos(tip), a * dmath::sin(tip));
    px(
        cam,
        [pos[0] + l * c - flat * s, pos[2] + l * s + flat * c],
        (pos[1] + up).max(0.0),
    )
}

/// One of its shatter parts, flying or lying.
pub(super) fn part(arr: &mut Pix, cam: &Cam, kind: &str, pos: V3, rot: f64, size: f64) {
    let high = pos[1] > 0.06;
    // it tumbles as it flies and lies flat in the end
    let tip = if high { 1.7 * rot } else { 0.0 };
    let at: W2 = [pos[0], pos[2]];
    if high {
        shadow(arr, px(cam, at, 0.0), 8.0, 3.5, 0.25);
    }
    let end = |l: f64| corner(cam, pos, rot, tip, l, 0.0);
    match kind {
        "pipe" => {
            let l = 0.2 + 0.7 * size;
            bar(arr, end(-l), end(l), 8.0, STEEL);
            // the flange at its end
            let (a, b) = (corner(cam, pos, rot, tip, l, -0.2), corner(cam, pos, rot, tip, l, 0.2));
            line(arr, a, b, 6.4, INK, 1.0);
            line(arr, a, b, 3.6, STEEL[2], 1.0);
        }
        "bend" => {
            let l = 0.16 + 0.5 * size;
            let ps = [end(-l), end(0.0), corner(cam, pos, rot, tip, 0.12, l)];
            kit::tube(arr, &ps, 8.0, STEEL);
        }
        "nut" => {
            let c = px(cam, at, pos[1] + 0.05);
            let r = ppu(cam, at, pos[1]) * (0.1 + 0.25 * size);
            let hex: Vec<P2> = (0..6)
                .map(|i| rot + TAU * f64::from(i) / 6.0)
                .map(|a| (c.0 + r * dmath::cos(a), c.1 + 0.8 * r * dmath::sin(a)))
                .collect();
            slab(arr, &hex, 2.0, STEEL);
            oval(arr, c, 0.42 * r, 0.34 * r, INK, 1.0);
        }
        _ => {
            let (l, w) = (0.2 + 0.7 * size, 0.07);
            let ps =
                [(-l, -w), (l, -0.4 * w), (l - 0.1, w), (-l + 0.08, w)].map(|(a, b)| corner(cam, pos, rot, tip, a, b));
            slab(arr, &ps, 2.4, WOOD);
        }
    }
}
