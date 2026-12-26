//! The chain with the sign DO NOT PULL: it hangs into the video over the ring's top corner from the first bell on, every
//! slam into the ropes sets it swinging, and ROYAL FLUSH pulls it: then the sign turns over, and has a duck on its back.

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::ring::PictureCtx;

use super::act::{Act, Scene};
use super::draw::letter;
use super::finale::{self, Won};
use super::kit::{CHINA, INK, P2, Pix, RED, STEEL, WHITE, duck, edge, fill, lerp, line, oval, put, px, screen, ss};

/// Where its handle hangs: its lower end's height over the floor of the ring's top corner (units), and how far to the side.
const UP: f64 = 2.8;
const CORNER: [f64; 2] = [0.0, -4.55];
const SIDE: f64 = 24.0;
/// Its sign, and how long that takes to turn over.
const SIGN: [&str; 3] = ["DO", "NOT", "PULL"];
const TURNS: f64 = 0.4;

/// The chain.
#[derive(Default)]
pub(super) struct Chain {
    slams: Vec<f64>,
    /// ROYAL FLUSH: from, the pulls, until.
    start: f64,
    pulls: Vec<f64>,
    seat: f64,
    /// The end, if it won: it pulls it once more.
    won: Option<Won>,
}

/// A word on the sign, in the font's own size, its middle at `c`.
fn small(arr: &mut Pix, s: &str, c: P2, col: bf_picture::camera::V3) {
    let x0 = (c.0 - (6.0 * s.len() as f64 - 1.0) / 2.0).round() as i64;
    let y0 = c.1.round() as i64 - 3;
    for (i, ch) in s.chars().enumerate() {
        let Some(g) = letter(ch) else { continue };
        for (y, row) in g.iter().enumerate() {
            for (x, &on) in row.iter().enumerate() {
                if on {
                    put(arr, x0 + 6 * i as i64 + x as i64, y0 + y as i64, col, 1.0);
                }
            }
        }
    }
}

impl Chain {
    /// How far it swings to the side at `t` (radians).
    fn swing(&self, t: f64) -> f64 {
        let mut a = 0.035 * dmath::sin(1.9 * t);
        for &t0 in &self.slams {
            let age = t - t0;
            if (0.0..5.0).contains(&age) {
                a += 0.2 * dmath::exp(-0.9 * age) * dmath::sin(5.2 * age);
            }
        }
        a.clamp(-0.4, 0.4)
    }

    /// Draws it from the top of the video to the handle whose lower end is at `end`; how far its sign
    /// has turned over (0 to 1).
    pub(super) fn hang(arr: &mut Pix, top: P2, end: P2, over: f64) {
        let l = super::kit::dist(top, end).max(1.0);
        let u = ((end.0 - top.0) / l, (end.1 - top.1) / l);
        let at = |d: f64| (top.0 + u.0 * d, top.1 + u.1 * d);
        // links
        let n = ((l - 30.0) / 7.0).max(1.0) as i64;
        for i in 0..=n {
            let c = at(7.0 * i as f64);
            let (rx, ry) = if i % 2 == 0 { (3.4, 4.6) } else { (1.8, 4.6) };
            oval(arr, c, rx + 1.4, ry + 1.2, INK, 1.0);
            oval(arr, c, rx, ry, STEEL[2], 1.0);
            if i % 2 == 0 {
                oval(arr, c, 1.4, 2.4, INK, 1.0);
            }
        }
        // the handle: a china pear
        for (r, col, dx) in [(1.7, INK, 0.0), (0.0, CHINA[1], 0.0)] {
            for i in 0..=12 {
                let v = f64::from(i) / 12.0;
                let w = 3.6 + 4.6 * dmath::sin(2.6 * dmath::pow(v, 1.3)).max(0.0);
                let c = at(l - 32.0 + 27.0 * v);
                oval(arr, (c.0 + dx, c.1), w + r, 4.0 + r, col, 1.0);
            }
        }
        let c = at(l - 14.0);
        oval(arr, (c.0 - 2.6, c.1 - 1.0), 2.0, 6.0, WHITE, 1.0);
        line(arr, (c.0 + 5.4, c.1 - 4.0), (c.0 + 5.0, c.1 + 5.0), 2.2, CHINA[0], 1.0);
        // the sign hangs on two of its links
        let c = at((l - 62.0).max(16.0));
        let flat = dmath::cos(dmath::PI * over);
        let half = (16.0 * flat.abs().max(0.12), 16.5);
        let a = 0.6 * (end.0 - top.0) / l;
        let q = |x: f64, y: f64| (c.0 + x + a * y, c.1 + y - a * x);
        let board = [
            q(-half.0, -half.1),
            q(half.0, -half.1),
            q(half.0, half.1),
            q(-half.0, half.1),
        ];
        edge(arr, &board, 4.4, INK, 1.0);
        fill(arr, &board, WHITE, 1.0);
        edge(arr, &board, 1.4, RED[1], 1.0);
        if flat > 0.9 {
            for (i, w) in SIGN.iter().enumerate() {
                small(arr, w, q(0.0, 9.0 * (i as f64 - 1.0)), RED[0]);
            }
        } else if flat < -0.9 {
            duck(arr, q(0.0, 8.0), 1.0, true, a);
        }
    }

    /// Where its upper end and its handle's lower end are.
    pub(super) fn ends(&self, s: &Scene<'_>) -> (P2, P2) {
        let t = s.t;
        let rest = px(s.cam(), screen(CORNER[0], CORNER[1]), UP);
        // (in the Main Event it hangs between the two health signs: beside the corner it would hide a number)
        let side = if s.p.is_main_event() { 0.0 } else { SIDE };
        let rest = (rest.0 + side, rest.1);
        let top = (rest.0, -6.0);
        let a = self.swing(t);
        let l = rest.1 + 6.0;
        let free = (top.0 + l * dmath::sin(a), top.1 + l * dmath::cos(a));
        if let Some(w) = self.won.filter(|w| s.f.t >= w.chain) {
            // down to where it sits, and up again
            let t = s.f.t;
            let me = px(s.cam(), s.me, 0.0);
            let on = ss(w.chain, w.chain + 0.6 * (w.pulls - w.chain), t);
            let pull = 15.0 * ss(w.pulls - 0.08, w.pulls, t);
            let hold = (me.0 + 37.0, me.1 - 52.0 + pull);
            let off = (t - w.glug - 0.1) / 0.9;
            if off < 0.0 {
                return (top, (lerp(free.0, hold.0, on), lerp(free.1, hold.1, on)));
            }
            let jump = dmath::exp(-3.5 * off) * dmath::cos(11.0 * off);
            return (top, (free.0, free.1 + 34.0 * jump));
        }
        if self.start <= 0.0 || t < self.start || t > self.seat + 1.2 {
            return (top, free);
        }
        // the plumber has it
        let me = s.me_px();
        let hold = (me.0 + 2.0, me.1 - s.ball_r(s.me) + 6.0);
        let on = ss(self.start + 0.55 * s.beat, self.start + 0.8 * s.beat, t);
        let off = (t - self.seat - 0.12) / 0.9;
        if off < 0.0 {
            return (top, (free.0 + (hold.0 - free.0) * on, free.1 + (hold.1 - free.1) * on));
        }
        // and lets it go: it springs up
        let jump = dmath::exp(-3.5 * off) * dmath::cos(11.0 * off);
        (top, (free.0, free.1 + 34.0 * jump))
    }

    /// How far its sign has turned over at `t`: once it has been pulled.
    fn over(&self, t: f64) -> f64 {
        let pulled = self.pulls.get(1).copied().or(self.won.map(|w| w.pulls));
        pulled.map_or(0.0, |t0| ss(t0, t0 + TURNS, t))
    }
}

impl Act for Chain {
    fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "cfc_start" => self.start = e.t,
            "cfc_pull" => self.pulls.push(e.t),
            "cfc_seat" => self.seat = e.t,
            _ => {}
        }
    }

    fn finish(&mut self, p: &PictureCtx, k: usize) {
        if p.t_ko.is_finite() && k == p.win {
            self.won = Some(finale::won(p.t_hs, p.show.grid.t_reassemble));
        }
        self.slams = p
            .rec
            .events
            .iter()
            .filter(|e| matches!(e.kind.as_str(), "slam" | "rope_slam"))
            .map(|e| e.t)
            .collect();
        if self.start > 0.0 && self.seat <= 0.0 {
            self.seat = p.t_ko;
        }
    }

    fn layers(&self, _s: &Scene<'_>) -> Vec<(f64, u32)> {
        vec![(1e6, 0)]
    }

    fn draw(&self, s: &Scene<'_>, _layer: u32, arr: &mut Pix) {
        let (top, end) = self.ends(s);
        Self::hang(arr, top, end, self.over(s.f.t.max(s.t)));
    }

    fn lasts(&self) -> f64 {
        60.0
    }
}
