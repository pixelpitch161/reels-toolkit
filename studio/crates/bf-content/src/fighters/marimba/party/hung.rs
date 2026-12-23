//! The little star: a real piñata, 48 pixels, over the top corner post from the first frame to the last. Everybody sees it
//! but the Marimba.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::Cam;
use bf_picture::scene::POST_H;

use super::can::{Can, Paper};
use super::gear::corner;
use super::kit::{P2, px, spring, ss};
use super::pot;
use super::sprites::{Lay, sprite};

/// How high over the floor its middle hangs, and how long the string is that is seen of it (pixels).
const HIGH: f64 = POST_H + 1.0;
const STRING: f64 = 74.0;
/// Pixels it is hoisted while one of its fighter's banners is up, and when the fight is over: the words come in right under
/// it.
const HOIST: f64 = 44.0;

/// It has been touched: when, how hard (radians it swings out).
#[derive(Clone, Copy, Debug)]
struct Push {
    t: f64,
    k: f64,
}

/// The little star of one fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Hung {
    pushes: Vec<Push>,
    /// When the Marimba hits it with all its might.
    tiks: Vec<f64>,
    /// When its fighter's banners come in and go: it is pulled up out of their way.
    names: Vec<(f64, f64)>,
}

impl Hung {
    pub(super) fn read(&mut self, e: &Event) {
        let k = match e.kind.as_str() {
            "mb_boing" if e.i(3) == 0 => 0.42,
            "mb_boing" | "mb_burst" | "mbb_bonk" => 0.16,
            "mb_slam" | "mbb_crash" => 0.12,
            "mbc_tik" => {
                self.tiks.push(e.t);
                0.95
            }
            _ => return,
        };
        self.pushes.push(Push { t: e.t, k });
    }

    /// A banner of its fighter is up from `t0` to `t1`.
    pub(super) fn makes_way(&mut self, t0: f64, t1: f64) {
        self.names.push((t0, t1));
    }

    /// Seconds from `t0`, when the last turn began, until the Marimba has hit it: nobody pulls it up before.
    pub(super) fn waits(&self, t0: f64) -> f64 {
        let hit = self.tiks.iter().find(|&&t| t >= t0 - 1e-6);
        hit.map_or(0.0, |t| t - t0 + 0.2)
    }

    /// How far the banners have it pulled up at `t` (0 to 1).
    pub(super) fn aside(&self, t: f64) -> f64 {
        let up = |&(t0, t1): &(f64, f64)| ss(t0 - 0.04, t0 + 0.14, t) * (1.0 - ss(t1 - 0.05, t1 + 0.45, t));
        self.names.iter().map(up).fold(0.0, f64::max)
    }

    /// How far it hangs to the right at `t` (radians).
    pub(super) fn swing(&self, t: f64, beat: f64) -> f64 {
        let mut th = 0.05 * dmath::sin(PI * t / beat);
        for (i, p) in self.pushes.iter().enumerate() {
            let age = t - p.t;
            if !(0.0..5.0).contains(&age) {
                continue;
            }
            let way = if i % 2 == 0 || p.k > 0.9 { 1.0 } else { -1.0 };
            th += way * p.k * dmath::exp(-1.0 * age) * dmath::sin(TAU * age / 1.05);
        }
        th.clamp(-1.25, 1.25)
    }

    /// Where its middle is on the picture at `t`, `up` pixels hoisted.
    pub(super) fn middle(&self, cam: &Cam, t: f64, beat: f64, up: f64) -> P2 {
        let c = px(cam, corner(0), HIGH);
        let th = self.swing(t, beat);
        let long = STRING - up;
        (c.0 + long * dmath::sin(th), c.1 - STRING + long * dmath::cos(th))
    }

    /// `up`: how far somebody has hoisted it (0 to 1), out of everybody's reach.
    pub(super) fn draw(&self, on: &mut dyn Paper, cam: &Cam, t: f64, beat: f64, up: f64) {
        let c = px(cam, corner(0), HIGH);
        let nail = (c.0, c.1 - STRING);
        let at = self.middle(cam, t, beat, HOIST * up);
        let mut s = Can::over(&[nail, at], 6.0);
        pot::rope(&mut s, nail, at, 2.4, 0.0);
        s.outline();
        s.lay(on);
        // (a hair's turn would only make its pixels crawl)
        let th = -self.swing(t, beat);
        let th = if th.abs() < 0.13 {
            0.0
        } else {
            (th / 0.08).round() * 0.08
        };
        // *tik*: it is pressed for a moment, and otherwise as whole as it was
        let hit = self
            .tiks
            .iter()
            .map(|t0| t - t0)
            .find(|a| (0.0..0.6).contains(a))
            .map_or(0.0, |a| 0.22 * spring(a, 7.0, 6.0) * (1.0 - ss(0.4, 0.6, a)));
        sprite("little_star").draw(
            on,
            at,
            &Lay {
                th,
                k: (1.0 - hit, 1.0 + hit),
                ..Lay::default()
            },
        );
    }
}
