//! PAPER DOLLS: out of its enemy it pulls a whole row of him, two white paper dolls, the real one, two more, hand in
//! hand, and one of them it wears from then on.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::raster::Frame;

use super::super::when::dolls as when;
use super::body::Body;
use super::kit::{P2, lerp, lerp_p, mix, px as place, ss};
use super::pose::Scene;
use super::px::{self, INK, Layer, WHITE, dimmed};

/// The paper, in the light and in the shade of a fold.
const PAPER: V3 = [255.0, 253.0, 244.0];

/// A doll as it is cut, in pixels.
const W: usize = 44;
const H: usize = 60;

/// One doll, flat: the paper, and he as he is printed on it; nothing where it was cut away.
type Cut = [[Option<V3>; W]; H];

/// The rows of one fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Dolls {
    /// When each began, and when it was over.
    rows: Vec<(f64, f64)>,
    /// Since when it wears one.
    kept: Option<f64>,
}

/// How far `(x, y)` is from the way from `a` to `b`.
fn off(x: f64, y: f64, a: P2, b: P2) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy + 1e-9)).clamp(0.0, 1.0);
    dmath::hypot(x - a.0 - t * dx, y - a.1 - t * dy)
}

/// Cuts one of somebody in `col`: `kick` 0 stands, 1 and -1 kick to one side.
fn cut(tool: &Img<u8>, col: V3, kick: i32) -> Cut {
    let mut m = [[None; W]; H];
    let (cx, cy) = (21.5, 17.0);
    let sgn = if kick < 0 { -1.0 } else { 1.0 };
    for (y, row) in m.iter_mut().enumerate() {
        for (x, q) in row.iter_mut().enumerate() {
            let (dx, y) = ((x as f64 - cx) * sgn, y as f64);
            let r = dmath::hypot(dx, y - cy);
            let mut v = 0;
            if r <= 17.4 {
                v = if r > 16.2 {
                    1
                } else if r > 12.6 {
                    2
                } else if r > 11.8 {
                    4
                } else {
                    3
                };
            }
            // the arms run on into the next doll's
            if dx.abs() > 13.0 && (y - cy - 5.0 - (dx.abs() - 14.0) * 0.35).abs() <= 3.0 {
                v = 1;
            }
            let (l, r) = if kick == 0 {
                ([(-5.0, 32.0), (-6.0, 54.0)], [(5.0, 32.0), (6.0, 54.0)])
            } else {
                ([(-4.0, 32.0), (-5.0, 54.0)], [(5.0, 32.0), (15.0, 46.0)])
            };
            for (i, leg) in [l, r].iter().enumerate() {
                if off(dx, y, leg[0], leg[1]) <= 2.9 {
                    v = 1;
                }
                let foot = leg[1];
                let out = if i == 0 { -1.0 } else { 1.0 };
                let shoe = if kick != 0 && i == 1 {
                    off(dx, y, foot, (foot.0 + 5.0, foot.1 - 4.0)) <= 2.6
                } else {
                    y >= foot.1 - 1.0 && y <= foot.1 + 3.0 && (-2.0..=7.0).contains(&((dx - foot.0) * out))
                };
                if shoe {
                    v = 1;
                }
            }
            *q = match v {
                1 => Some(PAPER),
                2 => Some(col),
                3 => Some(mix(col, [255.0; 3], 0.62)),
                4 => Some(dimmed(col, 0.3)),
                _ => None,
            };
        }
    }
    // (his instrument, as his ball shows it, as big as there is room for)
    let n = tool.w;
    let solid = |x: usize, y: usize| tool.data[(y * n + x) * tool.c + 3] > 90;
    let (mut x0, mut x1, mut y0, mut y1) = (n, 0, n, 0);
    for y in 0..tool.h {
        for x in 0..n {
            if solid(x, y) {
                (x0, x1) = (x0.min(x), x1.max(x));
                (y0, y1) = (y0.min(y), y1.max(y));
            }
        }
    }
    if x1 <= x0 || y1 <= y0 {
        return m;
    }
    let (px, py) = (0.5 * (x0 + x1) as f64, 0.5 * (y0 + y1) as f64);
    let k = (x1 - x0).max(y1 - y0) as f64 / 25.0;
    for (y, row) in m.iter_mut().enumerate().take(31).skip(4) {
        for (x, cell) in row.iter_mut().enumerate().take(36).skip(8) {
            let (dx, dy) = (x as f64 - cx, y as f64 - cy);
            let (u, v) = (px + k * dx, py + k * dy);
            if dmath::hypot(dx, dy) < 13.0
                && u >= 0.0
                && v >= 0.0
                && (u as usize) < n
                && (v as usize) < tool.h
                && solid(u as usize, v as usize)
            {
                let i = (v as usize * n + u as usize) * tool.c;
                *cell = Some([0, 1, 2].map(|j| f64::from(tool.data[i + j])));
            }
        }
    }
    m
}

/// A half of a doll between two folds: the columns `u` of `m`, from `a` to `b` on the floor, `k` its size.
fn panel(l: &mut Layer, m: &Cut, u: (f64, f64), a: P2, b: P2, k: f64, lit: bool) {
    let n = (b.0 - a.0).abs().round().max(1.0) as i64;
    let way = if b.0 < a.0 { -1 } else { 1 };
    let high = (H as f64 * k).round() as i64;
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let x = a.0.round() as i64 + way * i;
        let foot = lerp(a.1, b.1, t);
        let c = (lerp(u.0, u.1, t).round().max(0.0) as usize).min(W - 1);
        for j in 0..high {
            let Some(mut p) = m[((j as f64 + 0.5) / k) as usize % H][c] else {
                continue;
            };
            if !lit {
                p = mix(dimmed(p, 0.66), [70.0, 60.0, 120.0], 0.18);
            }
            if i == 0 || i == n {
                p = dimmed(p, 0.76);
            }
            l.put(x, foot.round() as i64 - high + j + 3, p);
        }
    }
}

/// A little one, as it hangs on a strap: its hand is at `p`.
pub(super) fn little(l: &mut Layer, p: P2, k: f64, swing: f64, col: V3) {
    let q = |x: f64, y: f64| {
        let (s, c) = (dmath::sin(swing), dmath::cos(swing));
        (p.0 + k * (x * c - y * s), p.1 + k * (x * s + y * c))
    };
    l.line(q(0.0, 0.0), q(0.0, 6.0), 2.4 * k, PAPER);
    l.line(q(-7.0, 7.0), q(7.0, 7.0), 2.6 * k, PAPER);
    l.line(q(-1.5, 9.0), q(-3.0, 17.0), 2.6 * k, PAPER);
    l.line(q(1.5, 9.0), q(3.0, 17.0), 2.6 * k, dimmed(PAPER, 0.72));
    l.oval(q(0.0, 6.5), 5.2 * k, 5.2 * k, PAPER);
    l.oval(q(0.0, 6.5), 3.4 * k, 3.4 * k, col);
    l.oval(q(0.0, 6.5), 1.7 * k, 1.7 * k, PAPER);
}

/// A drop of sweat at `p`.
pub(super) fn drop(l: &mut Layer, p: P2, k: f64) {
    l.oval((p.0, p.1 + 1.0 * k), 2.0 * k, 2.2 * k, [150.0, 214.0, 255.0]);
    l.line((p.0, p.1 - 3.0 * k), p, 1.6 * k, [150.0, 214.0, 255.0]);
    l.put(p.0.round() as i64 - 1, p.1.round() as i64, WHITE);
}

impl Dolls {
    pub(super) fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "accb_start" => self.rows.push((e.t, f64::MAX)),
            "accb_off" | "accb_throw" => {
                if let Some(r) = self.rows.last_mut() {
                    r.1 = r.1.min(e.t);
                }
            }
            "accb_clap" if e.i(5) == 0 => {
                if let Some(r) = self.rows.last_mut() {
                    r.1 = e.t;
                }
            }
            "accb_pack" if e.i(3) == 1 && self.kept.is_none() => self.kept = Some(e.t),
            _ => {}
        }
    }

    /// The row under way at `t`: its beats since it began.
    fn now(&self, s: &Scene<'_>) -> Option<f64> {
        let i = self.rows.partition_point(|r| r.0 <= s.t);
        let r = self.rows[..i].last()?;
        (s.t < r.1).then(|| (s.t - r.0) / s.beat)
    }

    /// Whether there are dolls to be drawn.
    pub(super) fn row(&self, s: &Scene<'_>) -> bool {
        self.now(s)
            .is_some_and(|b| (when::PULL..when::PACKS[1] + 0.4).contains(&b))
    }

    /// How far he is tilted as he dances, in degrees: with every step of theirs, half a beat late, to the other side;
    /// and he dances on for a step after they are gone.
    pub(super) fn tilts(&self, t: f64, beat: f64) -> f64 {
        let i = self.rows.partition_point(|r| r.0 <= t);
        let Some(r) = self.rows[..i].last().filter(|r| t < r.1) else {
            return 0.0;
        };
        let b = (t - r.0) / beat;
        when::HOPS
            .iter()
            .enumerate()
            .map(|(i, h)| {
                let u = b - h + 0.06;
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                24.0 * side * ss(0.0, 0.12, u) * (1.0 - ss(0.34, 0.5, u))
            })
            .sum()
    }

    /// He has noticed that he is alone: he looks to one side, to the other, and does not move (how far, ring units
    /// along the screen).
    pub(super) fn looks(&self, t: f64, beat: f64) -> f64 {
        let i = self.rows.partition_point(|r| r.0 <= t);
        let Some(r) = self.rows[..i].last().filter(|r| t < r.1) else {
            return 0.0;
        };
        let b = (t - r.0) / beat;
        0.10 * (2.0 * ss(when::STILL + 0.32, when::STILL + 0.4, b)
            - ss(when::STILL, when::STILL + 0.08, b)
            - ss(when::SHUT - 0.12, when::SHUT - 0.04, b))
    }

    /// The row on both sides of him, out to its boards.
    pub(super) fn draw(&self, s: &Scene<'_>, body: &Body, fr: &mut Frame) {
        let Some(b) = self.now(s) else { return };
        let o = 1 - s.k;
        let k = s.size(s.foe);
        let tool = s.p.sprite(o, 26.0, s.p.view[o].0, s.p.view[o].2);
        // which way they kick now, and how high they jump with it
        let kick = when::KICKS
            .iter()
            .enumerate()
            .find(|(_, x)| (**x..**x + 0.42).contains(&b))
            .map_or(0, |(i, _)| if i % 2 == 0 { 1 } else { -1 });
        let up = when::KICKS
            .iter()
            .map(|x| (b - x) / 0.42)
            .find(|u| (0.0..1.0).contains(u))
            .map_or(0.0, |u| 5.0 * dmath::sin(PI * u));
        let m = cut(&tool, px::readable(s.p.col[o]), kick);
        let floor = place(s.cam(), s.foe, 0.0);
        let hands = [body.at(s, 0), body.at(s, 1)];
        let packed = ss(when::PACKS[0], when::PACKS[0] + 0.35, b);
        let mut l = Layer::new();
        for sgn in [-1.0, 1.0] {
            let hand = if (hands[1].0 > hands[0].0) == (sgn > 0.0) {
                hands[1]
            } else {
                hands[0]
            };
            let (e, h) = (floor.0 + sgn * 25.0 * k, hand.0 - sgn * 10.0 * k);
            let gap = sgn * (h - e);
            if gap < 4.0 {
                continue;
            }
            // (the outer doll goes first)
            let outer = lerp(0.5 * gap, 3.0, packed).min(gap);
            let inner = gap - outer;
            let mut x = e;
            for w in [inner, outer] {
                if w >= 1.5 {
                    let bent = lerp(7.0, 3.0, ss(8.0, 34.0 * k, w));
                    let (y, z) = (floor.1 - up - bent, floor.1 - up + bent);
                    let mid = (x + sgn * 0.5 * w, z);
                    let (u, v) = if sgn > 0.0 {
                        ((0.0, 21.0), (22.0, 43.0))
                    } else {
                        ((43.0, 22.0), (21.0, 0.0))
                    };
                    let end = (x + sgn * w, y);
                    panel(&mut l, &m, u, (x, y), mid, k, sgn > 0.0);
                    panel(&mut l, &m, v, mid, end, k, sgn < 0.0);
                }
                x += sgn * w;
            }
        }
        l.outline(INK);
        l.shade(&mut fr.pil, 6, 8 + up.round() as i64, 0.3);
        l.lay(&mut fr.pil, 1.0);
    }

    /// He sweats, all alone.
    pub(super) fn sweat(&self, s: &Scene<'_>, l: &mut Layer) {
        let Some(b) = self.now(s).filter(|b| (when::STILL + 0.1..when::SHUT).contains(b)) else {
            return;
        };
        let c = place(s.cam(), s.foe, 0.6);
        for (i, x) in [-17.0, 15.0, 20.0].into_iter().enumerate() {
            let u = (b - when::STILL - 0.1 - 0.2 * i as f64) / 0.42;
            if (0.0..1.0).contains(&u) {
                drop(l, (c.0 + x * (1.0 + 0.4 * u), c.1 - 20.0 - 9.0 * u + 20.0 * u * u), 1.2);
            }
        }
    }

    /// Where the one that it wears hangs, and how it swings.
    fn hangs(&self, s: &Scene<'_>) -> Option<(P2, f64, f64)> {
        let age = s.f.t - self.kept?;
        if age < 0.0 {
            return None;
        }
        let limp = s.f.fs[s.k].extra.contains_key(super::body::LIMP);
        let k = s.size(s.me) * if limp { 1.0 } else { s.f.fs[s.k].scale };
        let c = s.me_px();
        let to = (c.0 - 20.0 * k, c.1 + 15.0 * k);
        // it comes over from the row
        let from = place(s.cam(), s.foe, 1.6);
        let u = ss(0.0, 0.3, age);
        if s.f.t >= s.p.t_hs {
            // it swings with the solo; or it comes off, and sails down last
            let t = s.f.t;
            if s.p.win == s.k || !super::end::own(s.p, s.k) {
                return Some((to, k, 0.3 * dmath::sin(TAU * t / (2.0 * s.beat))));
            }
            let v = ((t - s.p.t_hs - 2.7) / 2.6).clamp(0.0, 1.0);
            let sail = dmath::sin(TAU * 1.5 * v) * (1.0 - v);
            let p = (
                to.0 - 14.0 * v + 13.0 * sail,
                to.1 - 22.0 * dmath::sin(PI * v.min(0.5)) * (1.0 - v) + 22.0 * v * k,
            );
            return Some((p, k, 0.9 * sail + 1.35 * ss(0.8, 1.0, v)));
        }
        let was = place(s.cam(), s.was(s.k, s.f.t - 0.12), 0.6);
        let now = place(s.cam(), s.was(s.k, s.f.t), 0.6);
        let pull = ((was.0 - now.0) * 0.05).clamp(-0.9, 0.9);
        let swing = pull + 0.22 * dmath::sin(TAU * s.f.t / (2.0 * s.beat));
        Some((lerp_p(from, to, u), k, swing))
    }

    /// The one that it wears.
    pub(super) fn worn(&self, s: &Scene<'_>, l: &mut Layer) {
        if let Some((p, k, swing)) = self.hangs(s) {
            little(l, p, k, swing, px::readable(s.p.col[1 - s.k]));
        }
    }

    /// Whether it wears one at `t`; `away`: from then on everything is as it was at the bell.
    pub(super) fn wears(&self, t: f64, away: f64) -> bool {
        t < away && self.kept.is_some_and(|k| t >= k)
    }
}
