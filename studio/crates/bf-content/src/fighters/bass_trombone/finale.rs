//! How a fight with BASS TROMBONE ends. Won: a gravestone comes up where the enemy broke, HERE LIES and its name, and the
//! giant gets up behind the corner once more and bows its head. Lost: it has dug its own grave. It turns to marble,
//! drops into it, and its own gravestone tips over and shuts it. MINE.

use bf_core::dmath;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;

use super::laugh::{Giant, PROUD};
use super::row::{self, Grave, Stone};
use super::stone::{Pose, W2, part, spring, ss};
use super::vfx;
use super::words::{carve, lines, plaque};

/// Toward the camera, on the floor.
const NEAR: W2 = [std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2];
/// Seconds after the hit-stop that the loser hangs in the air, is in the hole, and that its stone comes up and lands (in
/// step with `sound::LID`).
const HOP: f64 = 0.34;
const GONE: f64 = 0.52;
const UP: f64 = 0.46;
const LID: f64 = 0.95;
/// How far to its side the big gravestone stands.
const ASIDE: f64 = 2.34;
/// How wide and tall it is, and how wide its words may be, in pixels.
const BIG: (f64, f64) = (3.3, 3.1);
const ROOM: f64 = 124.0;
/// Seconds the stones need to go before the balls glide home.
const AWAY: f64 = 0.55;

/// The end of one fight.
#[derive(Clone, Debug)]
pub struct End {
    won: bool,
    /// Where the loser broke, moved in from the ropes.
    at: W2,
    from: W2,
    t: f64,
    solo: f64,
    out: f64,
    beat: f64,
    /// The enemy's name, in the lines that fit the stone, and how big they are cut.
    name: Vec<String>,
    size: u32,
    /// Whether the giant is still up from LAST LAUGH!.
    stayed: bool,
}

impl End {
    pub fn of(p: &PictureCtx, k: usize) -> End {
        let g = &p.show.grid;
        let from = p.run.p(p.sim_i(p.t_ko), p.lose);
        // room for a gravestone on every side; the big one stands to the left or the right, as the winner is in the middle
        let mut at = from.map(|c| c.clamp(-1.75, 1.75));
        if p.win == k {
            let (u, d) = (
                from[0] * NEAR[0] - from[1] * NEAR[1],
                from[0] * NEAR[0] + from[1] * NEAR[1],
            );
            let (u, d) = (if u < 0.0 { -ASIDE } else { ASIDE }, d.clamp(0.1, 0.8));
            at = [(u + d) * NEAR[0], (d - u) * NEAR[1]];
        }
        let name = bf_core::roster::shown_name(&p.cfg[p.lose].name);
        let (big, fits) = lines(name, 2, ROOM);
        let (name, size) = if fits && big.len() < 3 {
            (big, 2)
        } else {
            (lines(name, 1, ROOM).0, 1)
        };
        End {
            won: p.win == k,
            at,
            from,
            t: p.t_hs,
            solo: p.t_solo,
            out: g.t_glide - AWAY,
            beat: g.beat,
            name,
            size,
            stayed: false,
        }
    }

    /// The giant of LAST LAUGH! is still up: when the victory's takes over from it, if there is time for one.
    pub fn stays(&mut self) -> Option<f64> {
        let at = self.solo + 0.4;
        self.stayed = self.giant(at).is_some();
        self.stayed.then_some(at)
    }

    /// Whether anything of it shows at `t`.
    fn on(&self, t: f64) -> bool {
        t >= self.t && t < self.out + 0.5
    }

    /// The gravestone.
    pub fn stone(&self, t: f64) -> Option<Stone> {
        if !self.on(t) {
            return None;
        }
        let gone = part(self.out, self.out + 0.38, t);
        let (w, h, th) = if self.won {
            (BIG.0, BIG.1, 0.5)
        } else {
            (1.75, 2.0, 0.4)
        };
        let base = Stone {
            pose: Pose::upright(self.at, 0.0, NEAR),
            w,
            h,
            th,
            seed: 61,
            big: true,
            flat: 0.0,
            words: self.won,
        };
        if self.won {
            let u = t - self.solo;
            if u < 0.0 {
                return None;
            }
            let y = -(h + 0.2) * (1.0 - spring(u / 0.16)).max(-0.06) - (h + 0.3) * gone * gone;
            // it faces us, leaning back a little as old ones do
            let pose = Pose::upright(self.at, y, [-NEAR[0], -NEAR[1]]).tipped(0.36);
            return Some(Stone { pose, ..base });
        }
        let u = t - self.t;
        if u < UP {
            return None;
        }
        let y = -(h + 0.2) * (1.0 - spring((u - UP) / 0.13)).max(-0.06);
        // it thinks about it, then it goes
        let think = 0.09 * dmath::sin(dmath::PI * part(UP + 0.1, UP + 0.3, u));
        let fall = part(UP + 0.24, LID, u);
        let bounce = 0.05 * dmath::sin(dmath::PI * part(LID, LID + 0.14, u));
        let lean = (0.5 * dmath::PI * dmath::pow(fall, 1.8) - think * (1.0 - fall) - bounce).max(-0.09);
        let foot = [0, 1].map(|c| self.at[c] - NEAR[c] * 0.5 * h);
        let sink = 0.62 * gone * gone;
        let flat = lean / (0.5 * dmath::PI);
        Some(Stone {
            pose: Pose::upright(foot, y + 0.1 * flat - sink, NEAR).tipped(lean),
            flat,
            ..base
        })
    }

    /// When and where its stone lands, for the dust.
    pub fn thump(&self) -> (f64, W2) {
        (if self.won { self.solo } else { self.t + LID }, self.at)
    }

    /// The grave: `mine` its own colour, `foe` the enemy's.
    pub fn paint(&self, col: &mut [V3], c: &CanvasCtx<'_>, mine: V3, foe: V3) {
        let u = c.t - self.t;
        if u < 0.0 || c.t > self.out + 0.4 {
            return;
        }
        let k = part(0.0, 0.12, u) * (1.0 - part(self.out, self.out + 0.38, c.t));
        let grave = |w: f64, h: f64, at: W2, sunk: f64, k: f64, flash: f64| Grave {
            at,
            way: NEAR,
            w,
            h,
            sunk,
            snap: 0.1 * (1.0 - sunk),
            flash,
            k,
        };
        if self.won {
            // the plot in front of the stone, the enemy's
            let k = k * part(self.solo, self.solo + 0.2, c.t);
            if k > 0.0 {
                let at = [0, 1].map(|i| self.at[i] + 0.85 * NEAR[i]);
                let _ = grave(1.8, 1.2, at, 0.0, 0.8 * k, 0.0).paint(col, c, foe);
            }
            return;
        }
        let sunk = part(0.06, 0.16, u);
        let sdf = grave(1.75, 2.0, self.at, sunk, k, 1.0 - part(0.06, 0.3, u)).paint(col, c, mine);
        if u >= LID {
            let a = 0.75 * k;
            row::cracks(col, c, self.at, &sdf, 0.8 * part(LID, LID + 0.06, u), a, 977);
        }
    }

    /// The loser itself: it hops off its spot, over the hole, and in.
    pub fn falls(&self, st: &mut BallState, t: f64) {
        let u = t - self.t;
        if self.won || !(0.0..GONE).contains(&u) {
            return;
        }
        let over = ss(0.0, HOP, u);
        st.p = [0, 1].map(|c| self.from[c] + (self.at[c] - self.from[c]) * over);
        st.shattered = false;
        st.vis = true;
        st.glow = 0.0;
        let drop = part(HOP, GONE, u);
        st.lift = 1.1 * dmath::sin(0.5 * dmath::PI * part(0.0, HOP, u)) * (1.0 - drop * drop);
        st.scale = 1.0 - 0.55 * drop * drop;
    }

    /// How much of it is marble, once it has lost.
    pub fn marble(&self, t: f64) -> f64 {
        if self.won || t > self.out {
            return 0.0;
        }
        part(self.t - 0.25, self.t - 0.05, t)
    }

    /// Whether the loser is out of sight: in its grave.
    pub fn buried(&self, t: f64) -> bool {
        !self.won && self.on(t)
    }

    /// The giant, once more: it gets up as the stone does, bows its head and goes.
    pub fn giant(&self, t: f64) -> Option<Giant> {
        let room = self.out - self.solo;
        if !self.won || t < self.solo + 0.4 || t > self.out + 0.4 || room < 5.0 * self.beat {
            return None;
        }
        let b = (t - self.solo - 0.4) / self.beat;
        let last = (self.out - self.solo - 0.4) / self.beat;
        let down = part(last - 1.4, last, b);
        let up = (if self.stayed { 1.0 } else { ss(0.0, 1.4, b) }) * (1.0 - down * down);
        let was = if self.stayed { 1.0 - ss(0.0, 1.0, b) } else { 0.0 };
        let nod = ss(2.2, 3.0, b) * (1.0 - ss(4.4, 5.4, b));
        let mut g = Giant {
            up,
            lean: 0.1 * nod + 0.09 * was,
            bow: PROUD + 0.95 * nod,
            eyes: part(1.2, 1.8, b).max(was) * (1.0 - down),
            look: 0.5 * (self.at[0] - self.at[1]).clamp(-1.0, 1.0),
            hand: [0.0; 3],
            flat: 0.0,
            presses: false,
            dusk: 1.0,
        };
        g.hand = g.rest();
        Some(g)
    }

    /// Its words.
    pub fn words(&self, arr: &mut Img<f32>, cam: &Cam, t: f64) {
        let a = 1.0 - part(self.out - 0.1, self.out + 0.1, t);
        if a <= 0.0 {
            return;
        }
        if self.won {
            let u = t - self.solo;
            if u < 0.05 {
                return;
            }
            let Some(st) = self.stone(t) else { return };
            // on its face, from the top down: the words, its picture, its name a letter at a time
            let on = |v: f64| {
                let c = cam.wp(&[st.pose.world([0.0, v * st.h, -st.th])])[0];
                (c.0, c.1)
            };
            let k = a * part(0.05, 0.12, u);
            carve(arr, "HERE LIES", on(0.76), 2, k);
            let foot = on(0.15);
            let step = 8.0 * f64::from(self.size) + 1.0;
            let mut left = ((u - 0.25) / 0.045).max(0.0) as usize;
            let first = foot.1 - 0.5 * step * (self.name.len() as f64 - 1.0);
            for (i, line) in self.name.iter().enumerate() {
                let n = left.min(line.chars().count());
                left -= n;
                // (the letters keep their places while the rest of them are typed)
                let shown: String = line
                    .chars()
                    .enumerate()
                    .map(|(j, c)| if j < n { c } else { ' ' })
                    .collect();
                carve(arr, &shown, (foot.0, first + step * i as f64), self.size, a);
            }
            return;
        }
        let u = t - self.t - LID - 0.34;
        if u >= 0.0 {
            let s = vfx::at(cam, self.at[0], self.at[1], 1.0 + 0.2 * part(0.0, 0.2, u)).s;
            plaque(arr, "MINE.", (s.0, s.1 - 44.0), 3, part(0.0, 0.1, u).min(a * 1.2));
        }
    }
}
