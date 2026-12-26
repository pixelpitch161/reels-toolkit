//! FIRST CHAIR on the picture (`bf_sim::brain::alto_clarinet::first`): a folding chair as big as the ring comes down leg
//! by leg with the enemy scooped up in its seat; the clarinet hops up on top; SNAP, it folds up on the enemy, and
//! everything stops but the clarinet's solo; the enemy kicks at the steel from inside; it springs open and the enemy
//! hits the glass of the phone, slides down it and drops.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::bold::px::Surface;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::R_BALL as R;

use super::super::mesh::{Mesh, Pose, Turn, add, mul};
use super::super::paint::{self, PAPER};
use super::super::seats::{self, Folding};
use super::{Hold, Mark, Stage, UP, W2, arc, mix2, part, pop, ring_of, rnd, round, seed, spot, ss, two, world};

// the engine's beats
const LEGS: [f64; 4] = [1.0, 1.5, 2.0, 2.5];
const HOP: f64 = 3.0;
const SNAP: f64 = 4.0;
const SPRING: f64 = 7.0;
const GLASS: f64 = 7.5;
const THUD: f64 = 10.0;
const END: f64 = 11.0;
const SCALE: f64 = 2.25;
/// When it creaks, before the SNAP; when it folds itself up to leave, and how long that and the way up take.
const CREAK: f64 = SNAP - 0.62;
const LEAVES: f64 = THUD - 1.3;
const FOLDS: f64 = 0.22;
const RISES: f64 = 0.5;

/// The way it faces (degrees round from the camera).
const YAW: f64 = -17.0;
/// How far behind the seat's middle its own middle is when it is open, and where it stands when it is shut (world z).
const OPEN_Z: f64 = -0.30;
const SHUT_Z: f64 = 0.45;
/// The solo's five notes: beats, and how high up the staff each floats (the bar that is the whole band's silence).
const SOLO: [(f64, f64); 5] = [(4.35, 1.0), (4.9, 0.5), (5.4, 0.3), (5.9, 0.1), (6.4, -0.2)];
/// When the enemy kicks (beats), between the notes.
const KICKS: [f64; 4] = [4.65, 5.2, 5.75, 6.5];
/// How many of the crowd hold up a light at each note.
const PEOPLE: usize = 15;
/// The ball on the glass: how much bigger as it hits and as it slides, where it hits and where it lets go (screen rows).
const SPLAT: f64 = 4.3;
const NEAR: f64 = 3.3;
const HITS: f64 = 236.0;
const SLIDES: f64 = 392.0;

/// One FIRST CHAIR.
#[derive(Clone, Debug)]
pub struct Show {
    pub t0: f64,
    pub t_end: f64,
    beat: f64,
    at: W2,
    foe: W2,
    /// Whether it has the enemy.
    holds: bool,
    broken: bool,
    /// Whether the clarinet is up there (it can be somewhere else).
    snap: bool,
}

pub fn read(mine: &[&Event]) -> Vec<Show> {
    let mut out: Vec<Show> = Vec::new();
    for e in mine {
        if e.kind == "ac_giant" {
            let beat = e.f(4).max(0.05);
            out.push(Show {
                t0: e.f(3),
                t_end: e.f(3) + END * beat,
                beat,
                at: two(e, 2),
                foe: two(e, 4),
                holds: e.i(11) != 0,
                broken: false,
                snap: false,
            });
            continue;
        }
        let Some(s) = out.last_mut() else { continue };
        match e.kind.as_str() {
            "ac_snap" => s.snap = true,
            "ac_gend" => {
                s.t_end = e.t;
                s.broken = e.i(3) != 0;
            }
            _ => {}
        }
    }
    out
}

impl Show {
    fn b(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }

    /// Until when any of it is on the picture: the chair takes a moment to fold itself away.
    fn t_gone(&self) -> f64 {
        if self.holds && !self.broken {
            self.t_end
        } else {
            self.t_end + (0.25 + FOLDS + RISES) * self.beat
        }
    }

    /// When it folds itself up to leave (beats).
    fn leaves(&self) -> f64 {
        if self.holds && !self.broken {
            LEAVES
        } else {
            (self.t_end - self.t0) / self.beat + 0.25
        }
    }

    /// How folded it is at beat `b`: open, a creak, SNAP, BOIOING, and shut for good when it leaves.
    fn shut(&self, b: f64) -> f64 {
        let off = self.leaves();
        if b >= off {
            let u = part(off, off + FOLDS, b);
            return self.shuts(off).max(u * u);
        }
        self.shuts(b)
    }

    fn shuts(&self, b: f64) -> f64 {
        if !self.snap || b < CREAK {
            return 0.0;
        }
        if b < SPRING {
            let creak = 0.13 * ss(CREAK, SNAP - 0.14, b);
            let u = part(SNAP - 0.14, SNAP, b);
            return creak + (1.0 - creak) * u * u;
        }
        let v = b - SPRING;
        // it flies open and does not stop there
        let u = part(0.0, 0.16, v);
        if u < 1.0 {
            return 1.0 - u;
        }
        (0.24 * dmath::exp(-1.7 * (v - 0.16)) * dmath::sin((v - 0.16) * 13.0)).max(0.0)
    }

    /// The last kick before beat `b`: how hard it still shows (1 to 0), and how many there have been.
    fn kick(b: f64) -> (f64, usize) {
        let n = KICKS.iter().filter(|k| b >= **k).count();
        if n == 0 || b >= SPRING {
            return (0.0, n);
        }
        (dmath::exp(-9.0 * (b - KICKS[n - 1])), n)
    }

    fn pose(&self, b: f64) -> Pose {
        let shut = self.shut(b);
        let face = Turn::about(UP, YAW);
        // it comes down on one foot after the other: tilted, less each time
        let lean = |i: usize| -> (f64, f64) { [(13.0, -11.0), (7.0, 8.0), (-4.5, 3.0), (0.0, 0.0)][i.min(3)] };
        let (mut a, mut c) = lean(0);
        let mut y = 0.0;
        if b < LEGS[0] {
            let u = part(0.35, LEGS[0], b);
            y = 15.0 * (1.0 - u * u);
        } else if self.holds {
            for (i, leg) in LEGS.into_iter().enumerate().skip(1) {
                let u = part(leg - 0.16, leg, b);
                let z = lean(i);
                a += (z.0 - a) * u * u;
                c += (z.1 - c) * u * u;
                y += 0.10 * arc(part(leg, leg + 0.18, b));
            }
        } else {
            let u = part(LEGS[0], LEGS[0] + 0.14, b);
            a *= 1.0 - u;
            c *= 1.0 - u;
        }
        let kick = Self::kick(b).0;
        let creak = if self.snap && b < SNAP {
            ss(CREAK, SNAP - 0.2, b)
        } else {
            0.0
        };
        let shake = 2.2 * kick * dmath::sin(b * 60.0) + 1.1 * creak * dmath::sin(b * 44.0);
        // the hop as it springs
        y += 1.1 * arc(part(SPRING, SPRING + 0.45, b));
        let mid = if self.holds {
            [0.0, OPEN_Z + (SHUT_Z - OPEN_Z) * shut]
        } else {
            [0.0, OPEN_Z]
        };
        // and straight up out of the light
        let off = self.leaves() + FOLDS;
        let up = part(off, off + RISES, b);
        y += 0.12 * arc(part(off - 0.12, off, b)) + 21.0 * up * up;
        let base = world(self.at, y);
        let q = Turn::about([1.0, 0.0, 0.0], a)
            .after(Turn::about([0.0, 0.0, 1.0], c + shake))
            .after(face);
        Pose::new(add(base, [mid[0], 0.0, mid[1]]), q, SCALE)
    }

    /// The chair, with whoever is in it bulging out.
    fn model(&self, b: f64) -> Mesh {
        let shut = self.shut(b);
        let (kick, n) = Self::kick(b);
        let inside = shut > 0.6 && b < SPRING + 0.1;
        let bulge = if inside {
            0.55 + 0.45 * kick + 0.08 * dmath::sin(b * 9.0)
        } else {
            0.0
        };
        let mut m = seats::folding(Folding {
            shut,
            trap: b >= SNAP - 0.2,
            dents: (1 + n.min(2)) as u8,
            bulge,
        });
        // its rank, on its back
        let (c, up, nz) = seats::back_of(shut);
        if !inside {
            seats::letters(
                &mut m,
                "1ST",
                add(c, add(mul(nz, 0.075), mul(up, 0.045))),
                [1.0, 0.0, 0.0],
                up,
                0.041,
                seats::CREAM,
            );
        }
        m
    }

    /// Where the clarinet sits: the top of the chair's back.
    fn top(&self, b: f64) -> V3 {
        let (c, up, _) = seats::back_of(self.shut(b));
        self.pose(b).of(add(c, mul(up, 0.47)))
    }

    /// The middle of its seat.
    fn seat(&self, b: f64) -> V3 {
        self.pose(b).of([0.0, 1.06, 0.40])
    }

    /// Where its four feet come down.
    fn feet(&self) -> [V3; 4] {
        let flat = Pose::new(
            add(world(self.at, 0.0), [0.0, 0.0, OPEN_Z]),
            Turn::about(UP, YAW),
            SCALE,
        );
        [
            [0.5, 0.0, 0.52],
            [-0.4, 0.0, -0.85],
            [-0.5, 0.0, 0.52],
            [0.4, 0.0, -0.85],
        ]
        .map(|f| flat.of(f))
    }

    pub fn stage(&self, p: &PictureCtx, k: usize, t: f64, out: &mut Stage) {
        if t < self.t0 || t >= self.t_gone() {
            return;
        }
        let b = self.b(t);
        let q = self.pose(b);
        out.put(self.model(b), q, 2);
        // ---- the way up
        let off = self.leaves() + FOLDS;
        if (off + 0.05..off + RISES).contains(&b) {
            let c = q.of([0.0, 0.2, 0.0]);
            for x in [-0.9, 0.9] {
                out.marks.push(Mark::Whip {
                    from: add(c, [x, -4.5, 0.0]),
                    to: add(c, [x, 0.0, 0.0]),
                    a: 0.9,
                    col: PAPER,
                });
            }
        }
        // ---- each foot as it lands
        for (i, at) in self.feet().into_iter().enumerate() {
            let tl = if self.holds { LEGS[i] } else { LEGS[0] };
            let since = b - tl;
            if (0.0..0.8).contains(&since) && (self.holds || self.t_end > self.t0 + 0.5 * self.beat) {
                out.marks.push(Mark::Dust {
                    at,
                    u: since / 0.8,
                    r: 44.0,
                    seed: seed(self.t0) + i as u64,
                });
                if since < 0.25 {
                    out.marks.push(Mark::Star {
                        at,
                        r: 34.0,
                        u: since / 0.25,
                        turn: i as f64,
                    });
                }
            }
        }
        if !self.holds || (self.broken && t >= self.t_end) {
            return;
        }
        // ---- SNAP: the clack, the sign, the silence
        if self.snap && (SNAP..SNAP + 0.3).contains(&b) {
            out.marks.push(Mark::Star {
                at: q.of([0.0, 1.55, 0.1]),
                r: 132.0,
                u: (b - SNAP) / 0.3,
                turn: 0.1,
            });
        }
        if self.snap {
            let up = pop(part(SNAP, SNAP + 0.16, b)) * (1.0 - ss(SNAP + 1.35, SNAP + 1.55, b));
            if up > 0.0 {
                out.marks.push(Mark::Sign {
                    at: world(if k == 0 { [-0.2, -3.4] } else { [-3.4, -0.2] }, -0.6),
                    tall: 2.25,
                    u: up,
                });
            }
        }
        // ---- whoever is in it bulges out at both sides
        let shut = self.shut(b);
        if self.snap && shut > 0.6 && b < SPRING + 0.1 {
            let (kick, _) = Self::kick(b);
            let (c, up, nz) = seats::back_of(shut);
            for sx in [-1.0, 1.0] {
                out.marks.push(Mark::Cheek {
                    at: q.of(add(
                        add(c, mul(up, -0.24)),
                        add([sx * (0.44 + 0.10 * kick), 0.0, 0.0], mul(nz, -0.1)),
                    )),
                    r: (0.31 + 0.11 * kick) * SCALE,
                    tall: 1.12 - 0.20 * kick,
                    col: p.col[1 - k],
                });
            }
        }
        // ---- the kicks from inside
        for (i, kb) in KICKS.iter().enumerate() {
            let since = b - kb;
            if self.snap && (0.0..0.34).contains(&since) {
                let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                out.marks.push(Mark::Chips {
                    at: q.of([side * 0.62, 1.5, 0.2]),
                    age: since * self.beat,
                    n: 5,
                    reach: 30.0,
                    seed: seed(self.t0) + 40 + i as u64,
                    col: [214.0, 226.0, 236.0],
                });
            }
        }
        // ---- the solo
        let top = self.top(b);
        for (i, (nb, high)) in SOLO.iter().enumerate() {
            let u = (b - nb) / 1.5;
            if self.snap && (0.0..1.0).contains(&u) && b < SPRING + 0.2 {
                let sway = 0.35 * dmath::sin(u * 5.0 + i as f64);
                let x = 0.75 + 1.7 * u + sway * 0.3;
                out.marks.push(Mark::Note {
                    at: add(top, [x, 0.9 + 0.7 * high + 1.3 * u + 0.25 * sway, 0.0]),
                    col: [seats::BRASS, PAPER][i % 2],
                    a: 1.0 - ss(0.75, 1.0, u),
                    big: 2.3 * pop(part(0.0, 0.12, u)),
                });
            }
        }
        // ---- it lets go: lines from the seat to the glass
        if (SPRING..GLASS).contains(&b) {
            let u = part(SPRING, GLASS, b);
            let c = self.seat(b);
            for i in 0..5 {
                let x = -1.6 + 0.8 * f64::from(i);
                out.marks.push(Mark::Whip {
                    from: add(c, [x * 0.4, 0.0, 0.0]),
                    to: add(c, [x, 5.0 * u, 2.0 * u]),
                    a: 0.9,
                    col: PAPER,
                });
            }
        }
        if (THUD..THUD + 0.9).contains(&b) {
            let c = world(spot(p, 1 - k, self.t0 + THUD * self.beat), 0.0);
            let since = b - THUD;
            out.marks.push(Mark::Dust {
                at: c,
                u: since / 0.9,
                r: 60.0,
                seed: seed(self.t0) + 77,
            });
            if since < 0.32 {
                out.marks.push(Mark::Star {
                    at: add(c, [0.0, 0.2, 0.0]),
                    r: 70.0,
                    u: since / 0.32,
                    turn: 0.6,
                });
            }
        }
    }

    /// The chair's shadow, before it lands: it grows over the enemy.
    pub fn overlay(&self, arr: &mut Img<f32>, cam: &Cam, t: f64) {
        let b = self.b(t);
        // the dents its feet leave in the canvas
        if self.holds && b >= LEGS[0] && t < self.t_end + 1.5 * self.beat {
            let a = 1.0 - part(self.t_end, self.t_end + 1.5 * self.beat, t);
            for (i, c) in self.feet().iter().enumerate() {
                if b >= LEGS[i] {
                    let c = ring_of([c[0], 0.0, c[2]]);
                    paint::floor_poly(arr, cam, &round(c, 0.27, 6), [20.0, 14.0, 32.0], 0.75 * a);
                }
            }
        }
        if !(0.0..LEGS[0] + 0.05).contains(&b) {
            return;
        }
        let u = part(0.0, LEGS[0], b);
        let c = if self.holds {
            mix2(self.foe, self.at, ss(0.0, 1.0, u))
        } else {
            self.at
        };
        let r = 0.5 + 1.7 * u;
        let pts: Vec<W2> = round(c, r, 4).into_iter().collect();
        paint::floor_poly(arr, cam, &round(c, r + 0.10, 4), PAPER, 0.85);
        paint::floor_poly(arr, cam, &pts, [18.0, 12.0, 30.0], 0.8);
    }

    /// While everything is silent the floor is dark but for a pool of light round the soloist.
    pub fn dim(&self, ic: &mut [V3], xs: &[f64], zs: &[f64], t: f64) {
        let b = self.b(t);
        if !self.snap || !(SNAP..SPRING + 0.1).contains(&b) || t >= self.t_end {
            return;
        }
        let k = part(SNAP, SNAP + 0.12, b) * (1.0 - part(SPRING - 0.02, SPRING + 0.1, b));
        for (j, l) in ic.iter_mut().enumerate() {
            let w = world([xs[j], zs[j]], 0.0);
            let d = dmath::hypot(w[0], w[2] - 0.5);
            let g: V3 = if d < 1.95 {
                [1.18, 1.10, 0.94]
            } else if d < 2.12 {
                [0.80, 0.76, 0.72]
            } else {
                [0.30, 0.32, 0.42]
            };
            for q in 0..3 {
                l[q] *= 1.0 + (g[q] - 1.0) * k;
            }
        }
    }

    /// The row on the screen the ball on the glass is at, at beat `b`: it hits, sticks, and squeaks down by fits and starts.
    fn row(b: f64) -> f64 {
        let u = part(GLASS + 0.45, THUD - 0.45, b);
        // four squeaks
        let n = 4.0;
        let step = (u * n).floor();
        let v = u * n - step;
        let q = ((step + ss(0.25, 0.95, v)) / n).min(1.0);
        HITS + (SLIDES - HITS) * (0.35 * q + 0.65 * q * q)
    }

    /// Where on the floor a ball of `lift` must stand to be drawn at `row`.
    fn floor_at(row: f64, lift: f64) -> W2 {
        // the camera looks down at 58 degrees from 22 away; 985 pixels at one unit; the ring's middle is at row 288
        let y = R + lift;
        let (mut lo, mut hi) = (-9.0, 9.0);
        for _ in 0..30 {
            let z = 0.5 * (lo + hi);
            let deep = 22.0 - (0.848 * y + 0.530 * z);
            let up = 0.530 * y - 0.848 * z;
            if 288.0 - 985.0 * up / deep < row {
                lo = z
            } else {
                hi = z
            }
        }
        ring_of([0.0, 0.0, 0.5 * (lo + hi)])
    }

    pub fn foe(&self, p: &PictureCtx, k: usize, t: f64) -> Option<Hold> {
        if !self.holds || t < self.t0 || t >= self.t_end {
            return None;
        }
        let b = self.b(t);
        let base = R;
        // held in the seat, wherever that is
        let sat = |b: f64| {
            let c = self.seat(b);
            (ring_of([c[0], 0.0, c[2]]), c[1])
        };
        if b < LEGS[0] {
            // it looks up
            let q = ss(0.3, 0.9, b);
            return Some(Hold::up(0.0).shaped(1.0 + 0.10 * q, 1.0 - 0.14 * q));
        }
        if b < SNAP && self.shut(b) < 0.6 {
            let (at, h) = sat(b);
            let u = part(LEGS[0], LEGS[1], b);
            let from = spot(p, 1 - k, self.t0 + LEGS[0] * self.beat);
            let mut lift = h * ss(0.0, 0.7, u) + 1.3 * arc(u);
            // every leg that lands bounces it
            for l in &LEGS[1..] {
                lift += 0.42 * arc(part(*l, *l + 0.3, b));
            }
            let sq = LEGS[1..]
                .iter()
                .map(|l| arc(part(l - 0.05, l + 0.12, b)))
                .fold(0.0, f64::max);
            // it creaks: the enemy looks up at it, and shrinks
            let looks = if self.snap { ss(CREAK, SNAP - 0.3, b) } else { 0.0 };
            let thin = if self.snap {
                part(SNAP - 0.14, SNAP - 0.04, b)
            } else {
                0.0
            };
            let mut hold = Hold::up(lift).shaped(
                1.0 + 0.12 * sq + 0.10 * looks + 0.15 * thin,
                1.0 - 0.14 * sq - 0.14 * looks - 0.25 * thin,
            );
            hold.at = Some(mix2(from, at, ss(0.0, 0.7, u)));
            // the seat comes up behind it, not over it
            hold.bias = if thin > 0.0 { 1.5 } else { 0.0 };
            return Some(hold);
        }
        if b < SPRING {
            let mut hold = Hold::up(0.0);
            hold.hidden = self.snap;
            return Some(hold);
        }
        let near = 0.6;
        if b < GLASS {
            // straight at you
            let u = part(SPRING, GLASS, b);
            let c = self.seat(SPRING - 0.1);
            let grown = 1.0 + (SPLAT - 1.0) * u * u;
            let row0 = 250.0;
            let mut hold = Hold::up(c[1] * (1.0 - u) + near * u).shaped(1.0 - 0.10 * arc(u), 1.0 + 0.16 * arc(u));
            let z = Self::floor_at(row0 + (HITS - row0) * u, c[1] * (1.0 - u) + near * u);
            hold.at = Some(z);
            hold.scale = Some(grown);
            hold.bias = 9.0;
            return Some(hold);
        }
        let last = THUD - 0.45;
        if b < last {
            let q = dmath::exp(-7.0 * (b - GLASS));
            let squeak = 0.03 * dmath::sin(b * 40.0) * part(GLASS + 0.4, GLASS + 0.6, b);
            let mut hold = Hold::up(near).shaped(1.10 + 0.26 * q - squeak, 1.02 + 0.10 * q + squeak);
            hold.at = Some(Self::floor_at(Self::row(b), near));
            hold.scale = Some(NEAR + (SPLAT - NEAR) * q);
            hold.bias = 9.0;
            return Some(hold);
        }
        if b < THUD {
            // it peels off, and drops
            let u = part(last, THUD, b);
            let to = spot(p, 1 - k, self.t0 + THUD * self.beat);
            let from = Self::floor_at(SLIDES, near);
            let mut hold = Hold::up(near * (1.0 - u) + 0.9 * arc(u)).shaped(1.10 - 0.10 * u, 1.02);
            hold.at = Some(mix2(from, to, u));
            hold.scale = Some(NEAR + (1.0 - NEAR) * ss(0.0, 1.0, u));
            hold.bias = 9.0 * (1.0 - u);
            return Some(hold);
        }
        let q = 1.0 - part(THUD, THUD + 0.6, b);
        let _ = base;
        Some(Hold::up(0.0).shaped(1.0 + 0.46 * q * q, 1.0 - 0.46 * q * q))
    }

    pub fn me(&self, p: &PictureCtx, k: usize, t: f64) -> Option<Hold> {
        if !self.holds || t < self.t0 || t >= self.t_end {
            return None;
        }
        let b = self.b(t);
        // only when it did get up there
        let up_there = spot(p, k, self.t0 + (HOP + 0.4) * self.beat);
        let there = super::dist(up_there, [-0.5 * dmath::cos(PI / 4.0), -0.5 * dmath::cos(PI / 4.0)]) < 0.15;
        if !there || !(LEGS[3]..SPRING + 0.9).contains(&b) {
            return None;
        }
        let top = |b: f64| {
            let c = self.top(b);
            (ring_of([c[0], 0.0, c[2]]), c[1] - 0.06)
        };
        if b < SPRING {
            let (at, h) = top(b);
            let u = part(LEGS[3], HOP + 0.25, b);
            let from = spot(p, k, self.t0 + LEGS[3] * self.beat);
            let mut hold = Hold::up(h * ss(0.0, 0.85, u) + 1.6 * arc(u));
            // it breathes and swells with every note
            let mut swell = 0.0;
            for (nb, _) in SOLO {
                swell += arc(part(nb - 0.06, nb + 0.34, b));
            }
            let land = arc(part(HOP + 0.25, HOP + 0.55, b)) + 1.4 * arc(part(SNAP, SNAP + 0.3, b));
            hold = hold.shaped(1.0 + 0.10 * swell + 0.09 * land, 1.0 + 0.10 * swell - 0.13 * land);
            hold.at = Some(mix2(from, at, ss(0.0, 0.85, u)));
            hold.bias = 0.3;
            return Some(hold);
        }
        // off it when it springs: up, and down behind
        let u = part(SPRING, SPRING + 0.9, b);
        let (at, h) = top(SPRING - 0.01);
        let to = spot(p, k, self.t0 + (SPRING + 0.9) * self.beat);
        let mut hold = Hold::up(h * (1.0 - u) + 1.5 * arc(u));
        hold.at = Some(mix2(at, to, u));
        Some(hold)
    }

    /// Somebody listens at last: with every note of the solo more of the crowd hold up a light, and they sway to it; it
    /// springs, and they are out.
    pub fn lights<S: Surface + ?Sized>(&self, img: &mut S, t: f64) {
        let b = self.b(t);
        if !self.snap || t >= self.t_end || !(SOLO[0].0..SPRING + 0.12).contains(&b) {
            return;
        }
        let sd = seed(self.t0);
        let sway = 2.4 * dmath::sin((b - SOLO[0].0) * PI);
        for (n, (nb, _)) in SOLO.iter().enumerate() {
            for i in 0..PEOPLE {
                let id = (n * PEOPLE + i) as u64;
                // they do not all find it at once
                let on = nb + 0.10 + 0.35 * rnd(sd + 5, id);
                if b < on {
                    continue;
                }
                let up = part(on, on + 0.15, b) * (1.0 - part(SPRING - 0.02, SPRING + 0.12, b));
                // two in three behind the ring, the others in front of it
                let (y0, y1) = if i % 3 < 2 { (14.0, 96.0) } else { (520.0, 626.0) };
                let y = y0 + (y1 - y0) * rnd(sd + 6, id) - 3.0 * up;
                let x = 8.0 + 344.0 * rnd(sd + 7, id) + sway * (0.7 + 0.6 * rnd(sd + 8, id));
                paint::light(img, (x, y), up, [PAPER, seats::BRASS][(id % 2) as usize]);
            }
        }
    }

    /// The glass of the phone, cracked where the enemy hit it.
    pub fn glass<S: Surface + ?Sized>(&self, img: &mut S, t: f64) {
        let b = self.b(t);
        if !self.holds || t >= self.t_end || !(GLASS..THUD + 0.35).contains(&b) {
            return;
        }
        let a = 1.0 - part(THUD - 0.1, THUD + 0.35, b);
        paint::glare(img, a);
        paint::cracks(
            img,
            (180.0, HITS),
            118.0,
            ss(0.0, 1.0, part(GLASS - 0.06, GLASS + 0.10, b)),
            seed(self.t0),
            a,
        );
        let _ = rnd;
    }
}
