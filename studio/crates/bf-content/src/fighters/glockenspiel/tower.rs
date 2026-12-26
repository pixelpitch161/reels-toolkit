//! RING THE BELL, the GLOCKENSPIEL's low special, in the picture: the strongman's tower of the fairground, which is a
//! glockenspiel on end. A steel see-saw slides under the enemy and clips it, the bars run up their two rails, the gold bell
//! drops onto its hook; the thump topples the Glockenspiel off its own planted stick onto the see-saw's other end: its ball is
//! the hammer. The enemy flies up past the bars, which light one by one, and hangs one note short of the bell: that bar glows
//! alone in the dark, the enemy's weapon stands still, only the clapper swings. One polite tap; the light climbs the bars; the
//! bell drops on its head and stands there five pictures long, while its gold rolls out over the floor in one wave of its own
//! shape; both come down into the canvas, the bell over it, and the tower falls apart into bars that ring where they land.
//! Light breaks out of the bell's cracks, and it bursts along them. The hole stays until the fight is over. When things happen
//! and where they are is [`super::tower_run`]; what they look like is [`super::tower_art`].

use std::any::Any;

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::bold::floor;
use bf_picture::bold::px::{self, Surface};
use bf_picture::camera::{Cam, V3};
use bf_picture::font;
use bf_picture::lighting::Lights;
use bf_picture::look::{CanvasCtx, DrawnBall, FrameCtx, Pic};
use bf_picture::raster::Frame;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::{CANVAS, R_BALL as R};

use super::scene::{Scene, StickAt};
use super::steel::{
    BRASS, BRASS_LIGHT, CREAM, INK, P2, PIN, Pen, SKY, STRIPE_BLUE, W2, WHITE, brightness, cast, floor_colour, mix,
    ramp, rnd, scale, ss, steps, to_ud, ud,
};
use super::stick::{HEAD, WIDE, head, stripes};
use super::tower_art::{HIGH, LOOP, Wave, go};
use super::tower_run::{
    AFTER_KO, BARS, BELL_IN, BLOW, BRONZE_AT, BURST, CLIP, CRATER, DING, FALL, FALLS, FOOT, FROM, HANG, HINGE, LIP,
    Laid, PIVOT, PLATE, RIBBON, Run, SLIP, SMASH, STAYS, Spin, TAP, swing,
};

/// The gold wave's front, and the light behind it.
const GLEAM: [V3; 2] = [[255.0, 232.0, 140.0], [255.0, 190.0, 56.0]];
/// How dark the floor gets in the silence.
const GLOOM: f64 = 0.76;
/// The gold wave: how many times the bell's size it grows to; its lines, the first in front: how far behind the front each lies
/// and how broad it is, in ring units, and how strong; and how far its light reaches back.
const WAVE: f64 = 8.0;
const LINES: [(f64, f64, f64); 3] = [(0.0, 0.17, 1.0), (0.62, 0.11, 0.75), (1.2, 0.08, 0.5)];
const WIDTH: f64 = 1.7;
/// Half the canvas between the ropes.
const FLOOR: f64 = 2.95;
/// The special's name on its title's ribbon.
const NAME: &str = "RING THE BELL";

/// Things of one run, as numbers for the painter's list.
const HOLE: u32 = 0;
const SEESAW: u32 = 1;
const TOWER: u32 = 2;
const TRAIL: u32 = 3;
const STICK: u32 = 4;
const BELL: u32 = 5;
const RIM: u32 = 6;
const CLAMP: u32 = 7;
const STREAKS: u32 = 8;
const CHIPS: u32 = 9;
const CHIPS_BACK: u32 = 10;
const BAR: u32 = 16;
const BIT: u32 = 32;
const RUN: u32 = 64;

/// All of them in a fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Tower {
    runs: Vec<Run>,
    beat: f64,
    /// Its fighter's side.
    k: usize,
}

impl Tower {
    /// Reads them off the fight's events.
    pub fn read(p: &PictureCtx, k: usize) -> Tower {
        let mut runs: Vec<Run> = Vec::new();
        for e in p.rec.events.iter().filter(|e| e.who() == Some(k)) {
            if e.kind == "gh_start" {
                runs.push(Run {
                    t0: e.f(3),
                    beat: e.f(4),
                    side: e.i(5) as f64,
                    me: to_ud([e.f(6), e.f(7)]),
                    foe: to_ud([e.f(8), e.f(9)]),
                    laid: Vec::new(),
                    stop: f64::INFINITY,
                    clear: f64::INFINITY,
                    shut: f64::INFINITY,
                    spin: spin(p, 1 - k, e.f(3), e.f(4)),
                });
                continue;
            }
            let Some(r) = runs.last_mut() else { continue };
            let b = r.beats(e.t);
            match e.kind.as_str() {
                "gr_lay" if b < BURST && r.stop.is_infinite() => r.laid.push(Laid {
                    b,
                    at: to_ud([e.f(4), e.f(5)]),
                    m: to_ud([e.f(6), e.f(7)]),
                    len: e.f(8),
                }),
                "gh_break" | "gh_end" if b < BURST + 0.4 => r.stops(b),
                _ => {}
            }
        }
        for r in &mut runs {
            let ko = r.beats(p.t_ko);
            if ko < BURST + 0.4 {
                r.stops(ko);
            }
            let over = ko + AFTER_KO / r.beat;
            r.clear = (r.burst().min(20.0) + STAYS).min(over);
            r.shut = if r.crashed() { over } else { r.clear };
        }
        Tower {
            beat: runs.first().map_or(1.0, |r| r.beat),
            k,
            runs,
        }
    }

    /// The colour of the canvas round each run's hole, looked at once a frame, when nothing yet lies on it.
    fn canvas_at(&self, f: &FrameCtx<'_>, fr: &Frame, id: u32) -> V3 {
        let look = || -> Box<dyn Any + Send + Sync> {
            Box::new(
                self.runs
                    .iter()
                    .map(|r| r.canvas_colour(f.cam, fr))
                    .collect::<Vec<V3>>(),
            )
        };
        let seen = f.memo[self.k].get_or_init(look).downcast_ref::<Vec<V3>>();
        seen.and_then(|s| s.get((id / RUN) as usize)).copied().unwrap_or(CANVAS)
    }

    /// The run a thing of the painter's list belongs to, and which of its things it is.
    fn thing(&self, id: u32) -> Option<(&Run, u32)> {
        self.runs.get((id / RUN) as usize).map(|r| (r, id % RUN))
    }
}

/// How the weapon of fighter `o` turns, from picture to picture, in a run that began at `t0`.
fn spin(p: &PictureCtx, o: usize, t0: f64, beat: f64) -> Spin {
    let (from, to) = (p.sim_i(t0), p.sim_i(t0 + (CRATER + 0.2) * beat));
    let step = 1.0 / p.rec_fps();
    Spin {
        from: p.show.grid.t_fight + from as f64 * step,
        step,
        th: (from..=to).filter_map(|i| p.run.f("TH", i, o)).collect(),
    }
}

// ------------------------------------------------------------------ drawing one run's things

/// The pen of one thing: `z` deep.
fn pen(fr: &mut Frame, z: f64) -> Pen<'_> {
    Pen { fr, clip: None, z }
}

impl Run {
    /// How deep each of its things is, for the painter's list.
    fn things(&self, cam: &Cam, b: f64) -> Vec<(f64, u32)> {
        let z = |q: V3| cam.depth(&[q])[0];
        let foe = z(self.w(PLATE, R));
        let high = z(self.w(PLATE, R + self.foe_lift(b)));
        let me = z({
            let q = self.mine(b);
            [q[0], R, q[1]]
        });
        let gone = self.apart();
        // the see-saw and the tower are behind both balls, also while those are still on their way to it
        let back = if b < CLIP {
            let q = self.foe_at(b);
            foe.max(me).max(z([q[0], R, q[1]]))
        } else {
            foe
        };
        let mut out = vec![];
        if b >= CRATER {
            // on the canvas: under everything that stands
            out.push((foe + 40.0, HOLE));
            if self.rimmed(b) {
                out.push((foe - 0.62, RIM));
            }
        }
        if b < gone + 1.4 {
            out.push((back + 0.35, SEESAW));
        }
        if b < gone + 0.8 {
            out.push((back + 0.8, TOWER));
        }
        if b < self.stop && b < SMASH + 0.2 {
            out.push((me + 0.24, TRAIL));
        }
        if self.stick(b).is_some() {
            out.push((me + 0.2, STICK));
        }
        if b >= BELL_IN && b < self.burst() {
            out.push((if b < SLIP { foe + 0.7 } else { high - 0.35 }, BELL));
        }
        if (0.7..SMASH + 0.4).contains(&b) {
            // (thrown up with the see-saw it stays behind the balls)
            out.push((if b > gone { foe + 0.34 } else { foe - 0.02 }, CLAMP));
        }
        if ((SMASH..HANG).contains(&b) || (FALLS..CRATER).contains(&b)) && b < self.stop {
            out.push((high + 0.04, STREAKS));
        }
        if b >= SMASH {
            out.push((foe + 0.3, CHIPS_BACK));
            out.push((foe - 1.0, CHIPS));
        }
        if b >= gone {
            for i in 0..BARS {
                if let Some(q) = self.loose(i, b) {
                    // (behind the bell, but for those that fly to the camera's side of it)
                    out.push((if q.mid[2] > PLATE[1] { z(q.mid) } else { foe + 0.75 }, BAR + i as u32));
                }
            }
        }
        if b >= self.burst() {
            for (i, rest) in BRONZE_AT.iter().enumerate() {
                if let Some(q) = self.bit(cam, i, b) {
                    // those that fly off behind the enemy never cross it; once they lie the balls roll over them
                    let deep = if rest.0[1] < PLATE[1] {
                        z(q.at).max(high + 0.3)
                    } else {
                        z(q.at)
                    };
                    out.push((deep + 2.6 * q.u, BIT + i as u32));
                }
            }
        }
        out
    }

    /// The colour of the canvas round the hole as it stands in the picture, lit and all: the middle one of a few spots.
    fn canvas_colour(&self, cam: &Cam, fr: &Frame) -> V3 {
        const SPOTS: [W2; 7] = [
            [0.35, 2.0],
            [0.6, 2.35],
            [1.0, 2.35],
            [0.15, 1.75],
            [2.25, 0.95],
            [2.3, 0.6],
            [0.2, 2.2],
        ];
        let mut seen: Vec<V3> = SPOTS
            .iter()
            .map(|&q| {
                let s = cam.wp(&[self.w(q, 0.0)])[0];
                let (x, y) = (
                    s.0.clamp(0.0, fr.pil.w as f64 - 1.0),
                    s.1.clamp(0.0, fr.pil.h as f64 - 1.0),
                );
                let c = fr.pil.px(x as usize, y as usize);
                [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]
            })
            .collect();
        seen.sort_by(|a, b| brightness(*a).total_cmp(&brightness(*b)));
        seen[SPOTS.len() / 2]
    }

    /// Only what is over the floor line at the tower's foot shows while something comes out of the floor there.
    fn floor_line(&self, cam: &Cam) -> Vec<P2> {
        let scr = |u: f64| cam.wp(&[self.w([FOOT[0] + u, FOOT[1] + 0.12], 0.0)])[0];
        let (a, b) = (scr(-2.2), scr(2.2));
        vec![a, b, (b.0, -900.0), (a.0, -900.0)]
    }

    /// The rails with their hook, the slot they stand in, and the bars on them.
    fn draw_tower(&self, p: &PictureCtx, f: &FrameCtx<'_>, pen: &mut Pen<'_>, b: f64) {
        let scr = |q: V3| -> P2 { f.cam.wp(&[q])[0] };
        let up = self.risen(b);
        if up <= 0.01 {
            return;
        }
        // the slot in the canvas
        let slot: Vec<P2> = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .iter()
            .map(|&(x, y)| scr(self.w([FOOT[0] + 1.5 * x * up.min(1.0), FOOT[1] + 0.1 * y], 0.0)))
            .collect();
        pen.path(&slot, true, 3.0, INK, 1.0);
        pen.poly(
            &slot,
            scale(floor_colour(p, ud(self.side * FOOT[0], FOOT[1]), f.t), 0.2),
            1.0,
        );
        pen.clip = Some(self.floor_line(f.cam));
        let light = 1.0 - 0.5 * self.dusk(b);
        let tall = (LIP + LOOP + 0.86) * up;
        // two rails that lean together, and the arm with the hook
        for x in [-1.0, 1.0] {
            let foot = scr(self.on_tower(0.62 * x, 0.0, b));
            let head = scr(self.on_tower(0.62 * x - 0.3 * x * up, tall, b));
            pen.line(foot, head, 7.0, INK, 1.0);
            pen.line(foot, head, 4.4, scale(PIN, 0.5 * light), 1.0);
            pen.line(
                (foot.0 - 1.0, foot.1),
                (head.0 - 1.0, head.1),
                1.6,
                scale(PIN, light),
                1.0,
            );
        }
        let (l, r) = (scr(self.on_tower(-0.42, tall, b)), scr(self.on_tower(0.42, tall, b)));
        pen.line(l, r, 8.0, INK, 1.0);
        pen.line(l, r, 5.0, scale(STRIPE_BLUE, light), 1.0);
        pen.line((l.0, l.1 - 1.2), (r.0, r.1 - 1.2), 1.4, scale(SKY, light), 1.0);
        let m = ((l.0 + r.0) / 2.0, (l.1 + r.1) / 2.0);
        let hook = [m, (m.0, m.1 + 5.0), (m.0 + 3.0, m.1 + 8.0), (m.0 + 5.0, m.1 + 5.0)];
        pen.path(&hook, false, 4.6, INK, 1.0);
        pen.path(&hook, false, 2.2, scale(PIN, light), 1.0);
        if b < self.apart() {
            for i in 0..BARS {
                let q = self.bar(i, b);
                if i == BARS - 1 {
                    // its own light round it: two hard steps
                    let q = q.corners().map(scr);
                    for (w, a) in [(13.0, 0.3), (7.0, 0.6)] {
                        pen.path(&q, true, w, SKY, a * self.lone(b));
                    }
                }
                q.draw(p, f, pen);
            }
        }
    }

    /// The see-saw and the wedge it tips on.
    fn draw_seesaw(&self, p: &PictureCtx, f: &FrameCtx<'_>, pen: &mut Pen<'_>, b: f64) {
        let scr = |q: V3| -> P2 { f.cam.wp(&[q])[0] };
        let gone = self.apart();
        let rise = ss(0.72, 0.92, b) * (1.0 - ss(gone + 0.05, gone + 0.35, b));
        if rise > 0.02 {
            let (x, z) = (HINGE * self.side, PLATE[1]);
            let y = (PIVOT - 0.13) * rise;
            let q = [
                [x - 0.42, 0.0, z + 0.3],
                [x + 0.42, 0.0, z + 0.3],
                [x + 0.1, y, z + 0.3],
                [x - 0.1, y, z + 0.3],
            ]
            .map(scr);
            pen.inked(&q, STRIPE_BLUE);
            pen.poly(
                &[
                    q[1],
                    q[2],
                    ((q[2].0 + q[3].0) / 2.0, q[2].1),
                    ((q[0].0 + q[1].0) / 2.0, q[0].1),
                ],
                scale(STRIPE_BLUE, 0.6),
                1.0,
            );
            pen.line(q[3], q[2], 1.4, SKY, 1.0);
        }
        if let Some(q) = self.seesaw(b) {
            q.draw(p, f, pen);
        }
    }

    /// The two jaws at the see-saw's end that hold the enemy, and spring open when it is flung.
    fn draw_clamp(&self, cam: &Cam, pen: &mut Pen<'_>, b: f64) {
        let Some(q) = self.seesaw(b) else { return };
        let shut = ss(0.8, CLIP - 0.04, b) + 0.12 * swing(b, CLIP - 0.04, 3.0, 0.1) - 1.5 * ss(SMASH, SMASH + 0.1, b);
        let end = go(q.mid, q.along, (PLATE[0] - HINGE) / 1.55);
        let px = cam.f / cam.depth(&[end])[0];
        for s in [-1.0, 1.0] {
            let root = cam.wp(&[go(end, [s * 0.5, 0.0, 0.24], 1.0)])[0];
            let a = s * (0.95 - 0.8 * shut);
            let on = |x: f64, y: f64| {
                let (c, n) = (dmath::cos(a), dmath::sin(a));
                (root.0 + px * (c * s * x + n * y), root.1 + px * (n * s * x - c * y))
            };
            let jaw = [
                on(-0.06, 0.0),
                on(0.1, 0.0),
                on(0.2, 0.3),
                on(0.1, 0.58),
                on(-0.05, 0.62),
                on(0.05, 0.3),
            ];
            pen.inked(&jaw, scale(PIN, 1.1));
            pen.path(&[jaw[1], jaw[2], jaw[3]], false, 1.4, WHITE, 1.0);
            pen.oval(root, 3.0, 2.6, INK, 1.0);
            pen.oval(root, 1.6, 1.3, BRASS, 1.0);
        }
    }

    /// Its mallet, from its ball to its head.
    fn draw_stick(&self, cam: &Cam, pen: &mut Pen<'_>, b: f64) {
        let Some([a, z]) = self.stick(b) else { return };
        let q = [a, z].map(|q| cam.wp(&[q])[0]);
        // the stripes wind as it pulls itself up
        let wound = 0.5 * b + 3.0 * ss(0.8, 1.24, b);
        pen.pole_by(&q, WIDE, WIDE * 0.8, true, |s, n, of| stripes(s, n, of, wound));
        head(q[1], HEAD, |x, y, col| pen.dot(x, y, col, 1.0));
        // one polite ting
        let u = (b - TAP) / 0.3;
        if (0.0..1.0).contains(&u) && b < self.stop {
            let at = cam.wp(&[self.tapped()])[0];
            let r = 11.0 * (1.0 - 0.6 * u);
            for (grow, col) in [(1.35, INK), (1.0, WHITE)] {
                pen.poly(&px::star_points(at, r * grow, 0.24 * r * grow, 4, 0.0), col, 1.0);
            }
        }
    }

    /// The way the hammer has come: a crescent whose tail catches up with it.
    fn draw_trail(&self, cam: &Cam, pen: &mut Pen<'_>, b: f64) {
        const N: usize = 12;
        let (from, to) = ((b - 0.17).max(1.68), b.min(SMASH) - 0.035);
        if to - from < 0.02 {
            return;
        }
        let row = |out: f64| -> Vec<P2> {
            (0..=N)
                .map(|i| {
                    let u = i as f64 / N as f64;
                    let at = from + (to - from) * u;
                    let c = self.ball(at);
                    let q = cam.wp(&[c])[0];
                    let far = cam.wp(&[self.ball(at + 0.01)])[0];
                    let (dx, dy) = (far.0 - q.0, far.1 - q.1);
                    let n = dmath::hypot(dx, dy).max(1e-6);
                    let w = 21.0 * u.sqrt() * out;
                    (q.0 + dy / n * w, q.1 - dx / n * w)
                })
                .collect()
        };
        let s = self.side;
        for (a, z, col) in [
            (1.08, -0.75, INK),
            (1.0, -0.62, STRIPE_BLUE),
            (1.0, 0.1, SKY),
            (1.0, 0.66, WHITE),
        ] {
            let q: Vec<P2> = row(a * s).into_iter().chain(row(z * s).into_iter().rev()).collect();
            pen.poly(&q, col, 1.0);
        }
    }

    /// Lines of speed: under the enemy as it flies up, shorter as it slows down, and over the bell as the two fall.
    fn draw_streaks(&self, cam: &Cam, pen: &mut Pen<'_>, b: f64) {
        let falls = b >= FALLS;
        let (from, off) = if falls {
            (FALLS, R + 1.25)
        } else {
            (SMASH + 0.1, 0.35 * R)
        };
        let at = |b: f64| cam.wp(&[self.w(PLATE, off + self.foe_lift(b))])[0];
        for (i, (x, late)) in [(-15.0, 0.13), (0.0, 0.2), (15.0, 0.15)].into_iter().enumerate() {
            let (head, tail) = (at(b), at((b - late).max(from)));
            let long = tail.1 - head.1;
            if long.abs() < 5.0 {
                continue;
            }
            let w = if i == 1 { 3.4 } else { 2.6 };
            let bright = if falls { BRASS_LIGHT } else { SKY };
            for (o, col) in [(1.4, INK), (0.0, if i == 1 { WHITE } else { bright })] {
                pen.poly(
                    &[
                        (head.0 + x - w - o, head.1),
                        (head.0 + x + w + o, head.1),
                        (tail.0 + x, tail.1 + 2.0 * o * long.signum()),
                    ],
                    col,
                    1.0,
                );
            }
        }
    }

    /// The bell, the light out of its cracks, and its outline running out from it when it rings.
    fn draw_bell(&self, cam: &Cam, pen: &mut Pen<'_>, b: f64) {
        let Some(q) = self.bell(cam, b) else { return };
        for (at, long, far) in [(DING, 0.62, 0.5), (CRATER, 0.3, 0.42)] {
            let u = ramp(at, at + long, b);
            if b < at || u >= 1.0 {
                continue;
            }
            for (late, w, col) in [(0.0, 4.4, INK), (0.0, 2.2, BRASS_LIGHT), (0.4, 1.2, WHITE)] {
                let v = u - late;
                if v >= 0.0 {
                    let out = 1.06 + far * (1.0 - (1.0 - v) * (1.0 - v));
                    // the line grows shorter from its ends as it runs out
                    let line = q.arch(out);
                    let n = line.len();
                    let cut = (n as f64 * 0.42 * v) as usize;
                    pen.path(&line[cut..n - cut], false, w * (1.0 - 0.6 * v), col, 1.0);
                }
            }
        }
        let shine = ss(BURST - 0.38, BURST - 0.02, b);
        if b < BURST && shine > 0.0 {
            q.draw_beams(pen, 0.7 + 1.1 * shine, (b * 7.0) as u64);
        }
        if let Some((a, up)) = self.clapper(b) {
            q.draw_clapper(pen, a, up);
        }
        q.draw(pen);
    }

    /// Bits of the canvas and of bronze: thrown up, they fall, hop and lie there a while.
    /// Those on the camera's side of the hole, or (not `near`) on the far side.
    fn draw_chips(&self, f: &FrameCtx<'_>, pen: &mut Pen<'_>, canvas: V3, near: bool, b: f64) {
        let here = self.w(PLATE, 0.0);
        let canvas = mix(canvas, WHITE, 0.2);
        let blow = self.w([BLOW[0] + 0.3, BLOW[1] + 0.15], 0.3);
        // when, where, how many, how wide and high they fly, their colours
        if near && (SMASH..SMASH + 0.2).contains(&b) && b < self.stop {
            self.draw_star(f.cam, pen, b);
        }
        let mut all = vec![(SMASH, blow, 7u64, 2.6, 5.0, [WHITE, SKY])];
        if self.crashed() {
            all.push((CRATER, here, 20, 4.2, 8.0, [canvas, scale(canvas, 0.62)]));
        }
        if self.burst() < 90.0 {
            let at = if self.crashed() { here } else { [here[0], 0.0, here[2]] };
            all.push((self.burst(), at, 16, 4.6, 8.5, [BRASS, BRASS_LIGHT]));
        }
        for (n, (b0, at, count, wide, high, cols)) in all.into_iter().enumerate() {
            if b < b0 || (n == 0 && b0 >= self.stop) {
                continue;
            }
            for i in 0..count {
                let r = |j: u64| rnd(401 + 57 * n as u64 + i, j);
                let a = TAU * (i as f64 + r(0)) / count as f64;
                if (dmath::sin(a) > 0.0) != near {
                    continue;
                }
                let (vx, vz) = (
                    wide * (0.3 + 0.7 * r(1)) * dmath::cos(a),
                    wide * (0.3 + 0.7 * r(1)) * dmath::sin(a),
                );
                let vy = high * (0.45 + 0.55 * r(2));
                let land = 2.0 * vy / (0.6 * FALL);
                let u = b - b0;
                let life = land + 0.5 + 1.4 * r(3);
                if u > life {
                    continue;
                }
                let v = u.min(land);
                let y = vy * v - 0.3 * FALL * v * v;
                let hop = if u > land {
                    0.12 * (dmath::sin(PI * ramp(0.0, 0.16, u - land))).abs()
                } else {
                    0.0
                };
                // (from the rim of the hole)
                let out = if n == 0 { 0.0 } else { 0.8 };
                let from = go(at, [out * dmath::cos(a), 0.0, out * dmath::sin(a)], 1.0);
                let q = f.cam.wp(&[go(from, [vx * v, (y + hop).max(0.0), vz * v], 1.0)])[0];
                // it sinks into the canvas at the end
                let s = (1.6 + 1.9 * r(4)) * (1.0 - ramp(life - 0.12, life, u));
                let turn = 9.0 * r(5) * v + 6.0 * r(6);
                let (c, d) = (s * dmath::cos(turn), s * dmath::sin(turn));
                let quad = [
                    (q.0 + c, q.1 + d),
                    (q.0 - d, q.1 + c),
                    (q.0 - c, q.1 - d),
                    (q.0 + d, q.1 - c),
                ];
                pen.path(&quad, true, 2.4, INK, 1.0);
                pen.poly(&quad, cols[(i % 2) as usize], 1.0);
            }
        }
    }

    /// The blow itself: a hard star where its ball meets the steel.
    fn draw_star(&self, cam: &Cam, pen: &mut Pen<'_>, b: f64) {
        let at = cam.wp(&[self.w([BLOW[0] + 0.62, BLOW[1] + 0.2], 0.45)])[0];
        let u = ramp(SMASH, SMASH + 0.2, b);
        let r = 19.0 * (1.0 - 0.55 * u);
        for (grow, col) in [(1.28, INK), (1.0, WHITE), (0.55, SKY)] {
            pen.poly(&px::star_points(at, r * grow, 0.36 * r * grow, 8, 0.2), col, 1.0);
        }
    }

    /// The enemy's HP on the bell that hides it, as the HUD writes it on a ball.
    fn draw_tag(&self, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Pic, k: usize, b: f64) {
        let Some(q) = self.bell(f.cam, b) else { return };
        let at = q.at((0.0, 0.3 * HIGH));
        let mask = font::text_mask(&format!("{}", (p.hp_at(k, f.t) * p.hp_x - 1e-6).ceil() as i64), 1);
        let (x, y) = ((at.0 - mask.w as f64 / 2.0).round() as i32, at.1.round() as i32);
        px::poly(
            img,
            &[
                (f64::from(x - 2), f64::from(y - 2)),
                (f64::from(x + mask.w as i32 + 2), f64::from(y - 2)),
                (f64::from(x + mask.w as i32 + 2), f64::from(y + mask.h as i32 + 1)),
                (f64::from(x - 2), f64::from(y + mask.h as i32 + 1)),
            ],
            INK,
            0.7,
        );
        for yy in 0..mask.h {
            for xx in 0..mask.w {
                if mask.px(xx, yy)[0] > 0 {
                    img.mix(x + xx as i32, y + yy as i32, CREAM, 1.0);
                }
            }
        }
    }
}

// ------------------------------------------------------------------ the scene

impl Scene for Tower {
    fn on(&self, t: f64) -> bool {
        self.runs.iter().any(|r| {
            let b = r.beats(t);
            b >= 0.0 && b < r.stop.min(BURST + 0.5)
        })
    }

    fn state(&self, mine: bool, st: &mut BallState, t: f64) {
        for r in &self.runs {
            let b = r.beats(t);
            if b < 0.0 || b > r.stop.min(BURST) + 2.0 {
                continue;
            }
            if mine {
                let lift = r.my_lift(b);
                if b < r.stop.min(BURST + 0.5) || lift > 0.0 {
                    let q = if b < r.stop { r.my_squash(b) } else { 0.0 };
                    st.lift = lift;
                    st.sx = Some(1.0 + 0.8 * q);
                    st.sy = Some(1.0 - q);
                    st.paint_h = Some(R);
                }
                continue;
            }
            st.lift += r.foe_lift(b);
            // its weapon hangs still in the silence
            let calm = r.calm(b);
            st.th += r.spun(b);
            st.om *= 1.0 - calm;
            if calm > 0.5 {
                st.haste = 0.0;
            }
            if r.covered(b) {
                st.vis = false;
            } else if r.hatted(b) {
                // (a hair smaller: the HP ring round it would be drawn over the bell on its head)
                st.scale = st.scale.min(0.949);
            }
            let hit = r.foe_squash(b);
            if hit.abs() > 1e-3 {
                st.sx = Some(1.0 + 0.7 * hit);
                st.sy = Some(1.0 - hit);
            }
        }
    }

    fn roll(&self, mine: bool, t: f64) -> f64 {
        let on = self
            .runs
            .iter()
            .map(|r| (r, r.beats(t)))
            .find(|(r, b)| *b >= 0.0 && *b < r.stop.min(BURST));
        on.map_or(0.0, |(r, b)| {
            let turns = if mine { r.my_roll(b) } else { r.foe_roll(b) };
            // (in steps, as each angle is a sprite of its own)
            (turns * 360.0 * r.side / 4.0).round() * 4.0
        })
    }

    fn stick(&self, t: f64) -> Option<StickAt> {
        self.runs.iter().find_map(|r| r.stick_at(r.beats(t)))
    }

    fn canvas(&self, p: &PictureCtx, ic: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        for r in &self.runs {
            let b = r.beats(t);
            if !r.alive(b) {
                continue;
            }
            let here = r.w(PLATE, 0.0);
            // a lifted ball's own small shadow, straight under it
            let lift = r.foe_lift(b);
            if lift > 0.3 && b < BURST {
                let q = ud(here[0], here[2]);
                floor::shade(ic, c, q[0], q[1], 0.95 - 0.07 * lift, 0.62);
            }
            let wave = r.wave(b);
            let gloom = GLOOM * r.gloom(b);
            if gloom > 0.01 {
                r.dim(ic, c, &p.camera(c.t), wave.as_ref(), (gloom, b));
            }
            let q = ud(here[0], here[2]);
            // the light out of its cracks
            let hot = r.hot(b);
            let flare = if b >= r.burst() {
                1.0 - ramp(r.burst(), r.burst() + 0.35, b)
            } else {
                0.0
            };
            floor::disc(
                ic,
                c,
                q[0],
                q[1],
                1.5 + 0.7 * hot + 0.9 * flare,
                gold(),
                0.7 * hot + 1.1 * flare,
            );
        }
    }

    /// The gold wave on the canvas: three thin lines in the bell's shape, and light that thins out behind them.
    fn paint(&self, _p: &PictureCtx, col: &mut [V3], c: &CanvasCtx<'_>, t: f64) {
        for w in self.runs.iter().filter_map(|r| r.wave(r.beats(t))) {
            let fade = 1.0 - 0.4 * ramp(1.0, WAVE, w.far);
            for (j, px) in col.iter_mut().enumerate() {
                if c.sxp[j].abs().max(c.szp[j].abs()) > FLOOR {
                    continue;
                }
                let q = to_ud([c.sxp[j], c.szp[j]]);
                let far = w.behind((q[0], q[1]));
                if !(0.0..WIDTH).contains(&far) {
                    continue;
                }
                *px = mix(*px, GLEAM[1], 0.42 * fade * steps(c, j, 1.0 - far / WIDTH));
                if let Some(&(_, _, k)) = LINES.iter().find(|&&(at, wide, _)| (at..at + wide).contains(&far)) {
                    *px = mix(*px, GLEAM[0], k * fade);
                }
            }
        }
    }

    fn shadows(&self, _p: &PictureCtx, f: &FrameCtx<'_>, spot: V3, t: f64) -> Vec<Vec<(f64, f64)>> {
        let _ = f;
        let mut out = Vec::new();
        for r in &self.runs {
            let b = r.beats(t);
            if !r.alive(b) {
                continue;
            }
            // (only what is low: the shadow of anything near the lamp would fall over the whole ring)
            if b < r.apart() {
                let up = r.risen(b).min(1.0);
                let half = |y: f64| 1.35 - 0.07 * y;
                let q = [
                    (-half(0.4), 0.4),
                    (half(0.4), 0.4),
                    (half(3.2), 3.2 * up),
                    (-half(3.2), 3.2 * up),
                ];
                out.push(cast(&q.map(|(x, y)| r.on_tower(x, y, b)), spot));
            }
            if let Some(q) = r.seesaw(b).filter(|q| q.mid[1] < 3.0) {
                out.push(cast(&q.corners(), spot));
            }
            if b < SMASH + 0.4
                && let Some([a, z]) = r.stick(b)
            {
                let w = [0.07, 0.0, 0.0];
                out.push(cast(
                    &[go(a, w, 1.0), go(z, w, 1.0), go(z, w, -1.0), go(a, w, -1.0)],
                    spot,
                ));
            }
            if r.covered(b) {
                let c = r.lip_at(b);
                let ring = |i: i32| TAU * f64::from(i) / 14.0;
                let round = |r: f64, y: f64| {
                    (0..14).map(move |i| [c[0] + r * dmath::cos(ring(i)), c[1] + y, c[2] + r * dmath::sin(ring(i))])
                };
                out.push(cast(&round(0.95, 0.05).collect::<Vec<V3>>(), spot));
                out.push(cast(&round(0.6, 1.1).collect::<Vec<V3>>(), spot));
            }
        }
        out
    }

    fn items(&self, _p: &PictureCtx, f: &FrameCtx<'_>, t: f64) -> Vec<(f64, u32)> {
        let mut out = Vec::new();
        for (n, r) in self.runs.iter().enumerate() {
            let b = r.beats(t);
            if r.alive(b) {
                out.extend(r.things(f.cam, b).into_iter().map(|(z, id)| (z, id + RUN * n as u32)));
            }
        }
        out
    }

    fn draw(&self, p: &PictureCtx, f: &FrameCtx<'_>, fr: &mut Frame, id: u32, t: f64) {
        let Some((r, what)) = self.thing(id) else { return };
        let b = r.beats(t);
        let z = f
            .cam
            .depth(&[r.w(PLATE, if b < CRATER { R + r.foe_lift(b) } else { R })])[0];
        let canvas = self.canvas_at(f, fr, id);
        let mut pen = pen(fr, z);
        match what {
            HOLE => {
                if let Some(q) = r.crater(canvas, b) {
                    q.draw_back(f.cam, &mut pen);
                    if !r.rimmed(b) && q.open > 0.03 {
                        q.draw_slabs(&|w| f.cam.wp(&[w])[0], &mut pen, true);
                    }
                }
            }
            RIM => {
                if let Some(q) = r.crater(canvas, b).filter(|q| q.open > 0.03) {
                    q.draw_slabs(&|w| f.cam.wp(&[w])[0], &mut pen, true);
                }
            }
            SEESAW => r.draw_seesaw(p, f, &mut pen, b),
            TOWER => r.draw_tower(p, f, &mut pen, b),
            TRAIL => r.draw_trail(f.cam, &mut pen, b),
            STICK => r.draw_stick(f.cam, &mut pen, b),
            BELL => r.draw_bell(f.cam, &mut pen, b),
            CLAMP => r.draw_clamp(f.cam, &mut pen, b),
            STREAKS => r.draw_streaks(f.cam, &mut pen, b),
            CHIPS | CHIPS_BACK => r.draw_chips(f, &mut pen, canvas, what == CHIPS, b),
            BIT.. => {
                if let Some(q) = r.shard(f.cam, (what - BIT) as usize, b) {
                    q.draw(&mut pen);
                }
            }
            _ => {
                if let Some(q) = r.loose((what - BAR) as usize, b) {
                    q.draw(p, f, &mut pen);
                }
            }
        }
    }

    fn after(&self, p: &PictureCtx, f: &FrameCtx<'_>, img: &mut Pic, _drawn: &[DrawnBall], t: f64) {
        for r in &self.runs {
            let b = r.beats(t);
            if r.covered(b) || r.hatted(b) {
                r.draw_tag(p, f, img, 1 - self.k, b);
            }
        }
    }

    fn light(&self, _p: &PictureCtx, l: &mut Lights, t: f64) {
        for r in &self.runs {
            let b = r.beats(t);
            let warm = |k: f64| gold().map(|c| c * k);
            if (DING..CRATER).contains(&b) && b < r.stop {
                l.point(r.lip_at(b), warm(1.6 * (1.0 - ramp(DING + 0.2, CRATER, b))), 2.0);
            }
            let flare = if b >= r.burst() {
                1.0 - ramp(r.burst(), r.burst() + 0.3, b)
            } else {
                0.0
            };
            let hot = r.hot(b);
            if hot + flare > 0.01 {
                l.point(r.w(PLATE, 0.8), warm(1.2 * hot + 2.0 * flare), 1.6);
            }
        }
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "gh_smash" => Some(0.8),
            "gh_ding" => Some(0.35),
            "gh_crater" => Some(1.3),
            "gh_burst" => Some(0.9),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "gh_smash" => Some(0.5),
            "gh_crater" => Some(1.3),
            "gh_burst" => Some(0.7),
            _ => None,
        }
    }

    fn hides_hp(&self, mine: bool, t: f64) -> bool {
        !mine && self.runs.iter().any(|r| r.covered(r.beats(t)))
    }

    fn ribbon(&self, name: &str, u: f64) -> f64 {
        let b = u / self.beat.max(1e-6);
        let u = if name == NAME { ramp(RIBBON.0, RIBBON.1, b) } else { 0.0 };
        330.0 * u * u
    }
}

/// The bell's gold, as light.
fn gold() -> V3 {
    BRASS.map(|c| c / 255.0)
}

impl Run {
    /// The gold wave that rolls out from under the bell, in the bell's shape.
    fn wave(&self, b: f64) -> Option<Wave> {
        self.rolled(b)
            .map(|u| Wave::new((PLATE[0] * self.side, PLATE[1]), 1.0 + WAVE * u))
    }

    /// Takes the light off the floor, but for an oval under the enemy, and from the tap on another at the Glockenspiel;
    /// the gold wave brings it back. (`cam`: where the camera is; how much, at which beat.)
    fn dim(&self, ic: &mut [V3], c: &CanvasCtx<'_>, cam: &Cam, wave: Option<&Wave>, (k, b): (f64, f64)) {
        // the lamp follows the enemy; behind it its oval falls on the canvas
        let foe = cam.wp(&[self.w(PLATE, R + self.foe_lift(b))])[0];
        let me = cam.wp(&[self.w([FROM[0] + 0.7, FROM[1]], 0.0)])[0];
        let second = ss(TAP - 0.12, TAP, b);
        let oval = |j: usize, at: P2, rx: f64, ry: f64| -> f64 {
            4.0 * (1.0 - dmath::hypot((c.xs[j] as f64 - at.0) / rx, (c.ys[j] as f64 - at.1) / ry))
        };
        for (j, light) in ic.iter_mut().enumerate() {
            let q = to_ud([c.sxp[j], c.szp[j]]);
            if wave.is_some_and(|w| w.behind((q[0], q[1])) >= 0.0) {
                continue;
            }
            let a = oval(j, foe, 90.0, 104.0);
            let z = if second > 0.0 {
                oval(j, me, 62.0 * second, 36.0 * second)
            } else {
                0.0
            };
            let on = steps(c, j, a.max(z).clamp(0.0, 1.0));
            let m = 1.0 - k * (1.0 - on);
            for ch in light.iter_mut() {
                *ch *= m;
            }
        }
    }
}
