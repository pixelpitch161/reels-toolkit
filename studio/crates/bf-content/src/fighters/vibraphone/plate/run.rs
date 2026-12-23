//! One VIBE CHECK as the picture sees it: when what happens, put together from the engine's events once, before the first
//! picture. The beats are the engine's (`bf-sim`: `brain/vibraphone/plate.rs`, `BOW`, `HEAVE`, `VERDICT`).

use bf_core::event::Event;
use bf_picture::camera::Cam;
use bf_picture::config::W;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_ring};

use super::super::draw::{P2, W2, letter, px, rnd, ss, text_w};
use super::figure::{FIGURES, Figure, SIDE, along};
use super::sand::{GRAINS, Makes, Sand, Way, stray};

/// One stroke of the bow: when it begins, when its lines show, when the plate heaves, and where the crash-test sheep stands
/// for it and stood before.
#[derive(Clone, Copy, Debug)]
pub(super) struct Stroke {
    pub(super) t: f64,
    pub(super) shows: f64,
    pub(super) heave: f64,
    pub(super) sheep: W2,
}

/// The plate has heaved: what became of the enemy (0 thrown up, 1 on a line, 2 off its feet anyway, 3 void), from where and
/// to where it flies.
#[derive(Clone, Copy, Debug)]
pub(super) struct Heave {
    pub(super) t: f64,
    pub(super) how: i64,
    pub(super) at: W2,
    pub(super) to: W2,
}

/// The verdict in the sand: its letters' cells (from the word's middle, in font pixels of three, and how far along the word
/// each lies, 0 to 1) and where its middle lies in the ring.
#[derive(Clone, Debug)]
pub(super) struct Word {
    pub(super) at: W2,
    pub(super) cells: Vec<(i64, i64, usize)>,
    pub(super) n: usize,
    /// How wide it is (pixels).
    pub(super) wide: i64,
    /// How many checks the enemy has passed.
    pub(super) passed: usize,
}

/// A font pixel of the verdict.
pub(super) const DOT: i64 = 3;

/// One of them.
#[derive(Clone, Debug)]
pub(super) struct Run {
    pub(super) t0: f64,
    pub(super) beat: f64,
    pub(super) bows: Vec<Stroke>,
    pub(super) heaves: Vec<Heave>,
    pub(super) slips: Vec<(usize, f64)>,
    pub(super) told: Option<f64>,
    over: Option<f64>,
    /// When the plate has hit the ropes, and when it slides out again.
    pub(super) here: f64,
    pub(super) out: f64,
    pub(super) sand: Sand,
    pub(super) word: Option<Word>,
    /// When the enemy came on to a line and left it again.
    lit: Vec<(f64, f64)>,
}

/// Beats the plate slides in and out, and from when on it does.
const IN: f64 = 0.74;
const OUT: f64 = 0.95;
const LEAVES: f64 = 11.35;
/// Beats from the start: the handful of sand is thrown; it is swept into the word, and for how long.
pub(super) const THROW: f64 = 0.76;
const SWEEP: f64 = 7.75;
const SWEEPS: f64 = 1.95;
/// Beats before a stroke that the sand is on the move already: the bow's first touch.
const EARLY: f64 = 0.12;
/// Seconds a figure takes to fall into the scribble.
const SCRATCH: f64 = 0.24;
/// Where the bow touches the plate's edge.
pub(super) const TOUCH: W2 = [-1.42, SIDE];

impl Run {
    pub(super) fn start(e: &Event) -> Run {
        Run {
            t0: e.f(3),
            beat: 0.5,
            bows: Vec::new(),
            heaves: Vec::new(),
            slips: Vec::new(),
            told: None,
            over: None,
            here: 0.0,
            out: f64::MAX,
            sand: Sand::default(),
            word: None,
            lit: Vec::new(),
        }
    }

    pub(super) fn read(&mut self, e: &Event) {
        if self.over.is_some() {
            return;
        }
        match e.kind.as_str() {
            "vb_bow" => self.bows.push(Stroke {
                t: e.f(4),
                shows: e.f(5),
                heave: e.f(6),
                sheep: [e.f(7), e.f(8)],
            }),
            "vp_heave" => self.heaves.push(Heave {
                t: e.t,
                how: e.i(4),
                at: [e.f(5), e.f(6)],
                to: [e.f(8), e.f(9)],
            }),
            "vp_slip" => self.slips.push((e.i(3).max(0) as usize, e.t)),
            "vp_verdict" => self.told = Some(e.t),
            "vp_end" => self.over = Some(e.t),
            _ => {}
        }
    }

    /// How far letter `l` of the verdict has hopped up at `t`, once it is told (pixels). Good vibes dance on, a bit of a
    /// wave runs through any others, and the worse they are, the more crooked they come to lie.
    pub(super) fn letter_up(&self, l: usize, t: f64) -> i64 {
        let (Some(w), Some(told)) = (&self.word, self.told) else {
            return 0;
        };
        let age = (t - told) / self.beat - 0.09 * l as f64;
        if age < 0.0 {
            return 0;
        }
        let u = if w.passed == 3 { age.rem_euclid(1.0) } else { age };
        let hop = if u < 0.5 {
            4.0 * bf_core::dmath::sin(bf_core::dmath::PI * u / 0.5)
        } else {
            0.0
        };
        let sag = match w.passed {
            0 => [2, -1, 1, 3, 0, 2, -1, 3, 1, 2],
            1 => [1, 0, -1, 1, 0, 1, -1, 0, 1, 0],
            _ => [0; 10],
        }[l % 10];
        hop.round() as i64 - if age > 0.25 { sag } else { 0 }
    }

    pub(super) fn b(&self, beats: f64) -> f64 {
        self.t0 + beats * self.beat
    }

    /// Whether the plate, or anything of it, is still in the picture at `t`.
    pub(super) fn on(&self, t: f64) -> bool {
        (self.t0..self.out + 1.6 * self.beat).contains(&t)
    }

    /// Whether stroke `i`'s bow slipped, and when.
    pub(super) fn slip(&self, i: usize) -> Option<f64> {
        self.slips.iter().find(|s| s.0 == i).map(|s| s.1)
    }

    /// How far the plate still is from its place, along the ring frame's second axis: it comes in under the ropes at the back
    /// on the right, and leaves at the front on the left.
    pub(super) fn slide(&self, t: f64) -> f64 {
        let far = 2.0 * SIDE + 0.25;
        if t < self.here {
            let u = ((t - self.t0) / (self.here - self.t0).max(1e-6)).clamp(0.0, 1.0);
            return -far * (1.0 - u) * (1.0 - 0.45 * u);
        }
        if t >= self.out {
            let u = ((t - self.out) / (OUT * self.beat)).min(1.3);
            return far * u * u;
        }
        // (it knocks against the ropes and comes to rest)
        let age = t - self.here;
        -0.1 * bf_core::dmath::exp(-9.0 * age) * bf_core::dmath::sin(26.0 * age).max(0.0)
    }

    /// The sheet's edge that is under way over the floor at `t` (the ring frame's second axis).
    pub(super) fn edge(&self, t: f64) -> Option<f64> {
        if (self.t0..self.here).contains(&t) {
            Some(SIDE + self.slide(t))
        } else if (self.out..self.out + OUT * self.beat).contains(&t) {
            Some(self.slide(t) - SIDE)
        } else {
            None
        }
    }

    /// Puts it together after its last event. `k`: the Vibraphone's side.
    pub(super) fn finish(&mut self, p: &PictureCtx, k: usize) {
        self.beat = p.show.grid.beat;
        self.here = self.b(IN);
        // (a K.O. freezes the picture for a moment; the plate goes when it moves on)
        let over = self.over.filter(|&t| t < p.t_ko - 0.05).unwrap_or(p.t_ko + 1e-3);
        self.out = self.b(LEAVES).min(over).max(self.here);
        let me = |t: f64| p.run.p(p.sim_i(t), k);
        let foe = |t: f64| p.run.p(p.sim_i(t.min(p.t_ko)), 1 - k);
        // when the enemy stands on a line, thirty times a second
        for (i, b) in self.bows.iter().enumerate() {
            let map = FIGURES.get(i).copied().unwrap_or(Figure::Cross).map();
            let end = self
                .slip(i)
                .unwrap_or(f64::MAX)
                .min(
                    self.bows
                        .get(i + 1)
                        .map_or(b.heave + 0.45 * self.beat, |n| n.t - EARLY * self.beat),
                )
                .min(self.out);
            let thrown = self.heaves.get(i).filter(|h| h.how == 0).map(|h| h.t);
            let mut t = b.shows + 0.12 * self.beat;
            let mut since: Option<f64> = None;
            while t < end {
                let q = foe(t);
                let on = map.off(q[0], q[1]).abs() <= super::figure::SAFE && thrown.is_none_or(|h| t < h);
                match (on, since) {
                    (true, None) => since = Some(t),
                    (false, Some(a)) => {
                        self.lit.push((a, t));
                        since = None;
                    }
                    _ => {}
                }
                t += 1.0 / 30.0;
            }
            if let Some(a) = since {
                self.lit.push((a, end));
            }
        }
        if self.heaves.len() == 3 && self.b(SWEEP + SWEEPS) < self.out {
            self.word = Some(self.verdict(p, &foe));
        }
        self.strew(p, me(self.b(THROW)));
    }

    /// The verdict: what it says, and where there is room for it.
    fn verdict(&self, p: &PictureCtx, foe: &dyn Fn(f64) -> W2) -> Word {
        let passed = self.heaves.iter().filter(|h| matches!(h.how, 1 | 2)).count();
        let cam = p.camera(self.b(10.0));
        let text = ["NO VIBES", "BAD VIBES", "OK VIBES", "GOOD VIBES"][passed.min(3)];
        // the side of the middle that the enemy is not on, while it is to be read
        let mid = px(&cam, [0.0, 0.0], 0.0);
        let balls: Vec<P2> = (0..14)
            .map(|i| px(&cam, foe(self.b(9.3 + 0.16 * f64::from(i))), R))
            .collect();
        let half = (text_w(text, DOT) as f64 / 2.0 + 9.0, 18.0);
        let covered = |c: P2| -> f64 {
            balls
                .iter()
                .map(|b| {
                    let gap = ((b.0 - c.0).abs() - half.0).max((b.1 - c.1).abs() - half.1);
                    (30.0 - gap).clamp(0.0, 45.0)
                })
                .sum()
        };
        let mut best = (f64::MAX, mid);
        // (as far to the side as the ropes leave room)
        let room = (96.0 - half.0).max(0.0);
        for y in [35.0, -35.0] {
            for x in [0.0, room, -room] {
                let c = (W as f64 / 2.0 + x, mid.1 + y);
                let cost = covered(c);
                if cost < best.0 - 1.0 {
                    best = (cost, c);
                }
            }
        }
        let at = ground(&cam, best.1);
        let mut cells = Vec::new();
        for (i, ch) in text.chars().enumerate() {
            let Some(g) = letter(ch) else { continue };
            for (gy, row) in g.iter().enumerate() {
                for (gx, _) in row.iter().enumerate().filter(|c| *c.1) {
                    let x = (i as i64 * 6 + gx as i64) * DOT - text_w(text, DOT) / 2;
                    cells.push((x, gy as i64 * DOT - 7 * DOT / 2, i));
                }
            }
        }
        Word {
            at,
            cells,
            n: text.chars().count(),
            wide: text_w(text, DOT),
            passed,
        }
    }

    /// Where every grain goes, all the way.
    fn strew(&mut self, p: &PictureCtx, me: W2) {
        let mut sand = Sand::default();
        if self.b(THROW) >= self.out {
            return;
        }
        let hand = [me[0], me[1]];
        sand.leg(self.b(THROW), Way::Thrown(1.7), Makes::Mess, hand, |i, _| {
            super::sand::anywhere(i, 0)
        });
        let lines = |f: Figure| {
            let (path, half) = (along(f), f.half());
            move |i: usize, via: W2| {
                let s = 700_000 + i as u64;
                if stray(i) {
                    // (it stops short of the line, anywhere along it)
                    let q = path[(i * 7919) % path.len().max(1)];
                    let a = bf_core::dmath::TAU * rnd(s, 1);
                    let r = half + 0.34 * rnd(s, 2) * rnd(s, 4);
                    return [q[0] + r * bf_core::dmath::cos(a), q[1] + r * bf_core::dmath::sin(a)];
                }
                let near = path
                    .iter()
                    .map(|q| ((q[0] - via[0]) * (q[0] - via[0]) + (q[1] - via[1]) * (q[1] - via[1]), q))
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                let Some((d2, q)) = near else { return via };
                let d = d2.sqrt().max(1e-6);
                let u = [(via[0] - q[0]) / d, (via[1] - q[1]) / d];
                let r = half * 0.9 * (2.0 * rnd(s, 3) - 1.0);
                [q[0] + u[0] * r, q[1] + u[1] * r]
            }
        };
        for (i, b) in self.bows.iter().enumerate().filter(|b| b.1.t < self.out) {
            let Some(&f) = FIGURES.get(i) else { break };
            // half a beat it hops about, then it runs together; never before the engine shows the lines
            let t0 = b.t - EARLY * self.beat;
            let mess = (0.48 * self.beat).max(b.shows - t0);
            sand.leg(t0, Way::Hops(mess, 0.27 * self.beat), Makes::Lines(f), TOUCH, lines(f));
            if let Some(t) = self.slip(i) {
                let f = Figure::Scribble(i.min(2) as u8);
                sand.leg(
                    t,
                    Way::Hops(0.4 * SCRATCH, 0.6 * SCRATCH),
                    Makes::Lines(f),
                    TOUCH,
                    lines(f),
                );
            }
        }
        if let Some(w) = &self.word {
            let cam = p.camera(self.b(10.0));
            let c = px(&cam, w.at, 0.0);
            let n = w.cells.len().max(1);
            let cell = |i: usize| w.cells[(i * 7919) % n];
            sand.leg(
                self.b(SWEEP),
                Way::Swept(SWEEPS * self.beat),
                Makes::Word,
                TOUCH,
                |i, _| {
                    let (x, y, _) = cell(i);
                    let s = 800_000 + i as u64;
                    let dot = DOT as f64;
                    let (x, y) = (c.0 + x as f64 + dot * rnd(s, 1), c.1 + y as f64 + dot * rnd(s, 2));
                    ground(&cam, (x, y))
                },
            );
            if let Some(l) = sand.legs.last_mut() {
                l.take_turns(|i| cell(i).2 as f64 / w.n.max(1) as f64);
            }
        }
        debug_assert!(sand.legs.iter().all(|l| l.at(GRAINS - 1, l.t0).p[0].is_finite()));
        self.sand = sand;
    }

    /// The figure at `t`: whose lines are lit up as safe, how wide its dark band is (0 to 1), and its stroke.
    pub(super) fn band(&self, t: f64) -> Option<(Figure, f64, usize)> {
        let i = self.bows.partition_point(|b| b.shows <= t).checked_sub(1)?;
        let b = &self.bows[i];
        let f = *FIGURES.get(i)?;
        let grown = ss(0.0, 0.3 * self.beat, t - b.shows);
        // it closes when the next stroke begins, or the word is swept together; a slip shuts it at once
        let close = self
            .bows
            .get(i + 1)
            .map_or(self.b(SWEEP) + 0.1, |n| n.t - EARLY * self.beat);
        let shut = ss(close, close + 0.25 * self.beat, t);
        let slipped = self.slip(i).map_or(0.0, |s| ss(s, s + 0.14, t));
        let w = grown * (1.0 - shut) * (1.0 - slipped);
        (w > 0.001).then_some((f, w, i))
    }

    /// How far the line glows round the enemy (0 to 1): it stands on it.
    pub(super) fn glow(&self, t: f64) -> f64 {
        self.lit
            .iter()
            .map(|&(a, b)| ss(a - 0.02, a + 0.12, t) * (1.0 - ss(b, b + 0.12, t)))
            .fold(0.0, f64::max)
    }

    /// The last heave before `t`: its stroke, how long ago, and whether it was one (a slipped bow moves nothing).
    pub(super) fn heaved(&self, t: f64) -> Option<(usize, f64, bool)> {
        let i = self.heaves.partition_point(|h| h.t <= t).checked_sub(1)?;
        Some((i, t - self.heaves[i].t, self.heaves[i].how != 3))
    }

    /// The stroke that is being bowed at `t`: which, how far through it is (0 to 1).
    pub(super) fn bowing(&self, t: f64) -> Option<(usize, f64)> {
        let i = self.bows.partition_point(|b| b.t <= t).checked_sub(1)?;
        let b = &self.bows[i];
        let u = (t - b.t) / (b.heave - b.t).max(1e-6);
        (u < 1.0 && t < self.out && self.slip(i).is_none_or(|s| t < s)).then_some((i, u))
    }
}

/// The floor under a place on the picture, in the ring frame.
fn ground(cam: &Cam, c: P2) -> W2 {
    let (x, z, _) = cam.ground_hit(&[c.0], &[c.1], 0.0);
    let q = to_ring(x[0], z[0]);
    [q.0, q.1]
}
