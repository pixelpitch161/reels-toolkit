//! One COUNTING SHEEP from its start to the last tuft of wool, put together from its events: who jumps when and what
//! becomes of it, where the wolf hangs, where it sits, when everybody has gone.

use bf_core::event::Event;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::POST;

use super::super::act::Poses;
use super::super::draw::{W2, dirv, lerp2};

/// The picture's right, and towards its viewer, in the ring frame.
pub(super) const RIGHT: W2 = [std::f64::consts::FRAC_1_SQRT_2, -std::f64::consts::FRAC_1_SQRT_2];
pub(super) const DOWN: W2 = [std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2];
/// How many more sheep wait behind the wolf: the two that see its shadow.
pub(super) const WITNESSES: usize = 2;
/// How far apart they stand on the rope.
const GAP: f64 = 0.82;
/// Beats from the wolf's jump until it hangs still; until it is asked about; before its bite that the coat comes off, and
/// that it leaps.
const STILL: f64 = 0.6;
const ASKED: f64 = 1.1;
const COAT: f64 = 0.44;
const LEAP: f64 = 0.15;
/// How far beside the enemy it hangs (the engine's two units, a little less so that its shadow's nose is at the ball).
const BEFORE: f64 = 1.88;

pub(super) fn add(a: W2, b: W2, k: f64) -> W2 {
    [a[0] + b[0] * k, a[1] + b[1] * k]
}

pub(super) fn far(a: W2, b: W2) -> f64 {
    bf_core::dmath::hypot(a[0] - b[0], a[1] - b[1])
}

fn clamp2(q: W2, m: f64) -> W2 {
    q.map(|v| v.clamp(-m, m))
}

/// A place on the two back ropes, by how far it is from the back post: minus on the left rope, plus on the right one.
pub(super) fn rope_at(c: f64) -> W2 {
    if c < 0.0 {
        [-POST, -POST - c]
    } else {
        [-POST + c, -POST]
    }
}

fn rope_c(q: W2) -> f64 {
    if q[0] < q[1] { -(q[1] + POST) } else { q[0] + POST }
}

/// What became of a jumper.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Fate {
    /// It bounced off the enemy's head, the so-manieth that counted.
    Boing(usize),
    /// It landed on the floor.
    Dud,
    /// It was shorn in the air.
    Shorn,
    /// It was over before it landed (or it is the wolf).
    Open,
}

/// One jumper.
#[derive(Clone, Copy, Debug)]
pub(super) struct Jump {
    pub(super) wolf: bool,
    /// Its place on the rope.
    pub(super) c: f64,
    /// When it jumps, and when it lands.
    pub(super) t0: f64,
    pub(super) t1: f64,
    /// Where it comes down: the enemy, or the floor.
    pub(super) to: W2,
    pub(super) fate: Fate,
    /// When that was, and where.
    pub(super) t: f64,
    pub(super) at: W2,
}

/// Where the wolf hangs.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hang {
    /// The floor under it, and whether it looks to the right (+1) or to the left (-1), at the enemy.
    pub(super) at: W2,
    pub(super) face: f64,
    /// Still from here, asked about from here, its coat off from here, in the air from here, its teeth shut here.
    pub(super) still: f64,
    pub(super) asked: f64,
    pub(super) coat: f64,
    pub(super) leap: f64,
    pub(super) bite: f64,
    /// Its place on the rope, where the coat goes.
    pub(super) c: f64,
    /// What the number says.
    pub(super) count: usize,
    /// It was over before the bite.
    pub(super) cut: Option<f64>,
}

/// The wolf's way out: when it goes, from where, to the foot of the rope, and how long that takes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Leave {
    pub(super) t: f64,
    pub(super) from: W2,
    pub(super) to: W2,
    pub(super) run: f64,
}

/// Its leap over the rope takes this long; half way it is over it.
pub(super) const OVER: f64 = 0.56;

/// The nightcap's way: when it is thrown, which sheep carries it, when it lands on the enemy.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cap {
    pub(super) thrown: f64,
    pub(super) by: usize,
    pub(super) on: f64,
    /// When it leaves the enemy again.
    pub(super) off: f64,
}

/// One COUNTING SHEEP.
#[derive(Clone, Debug, Default)]
pub(super) struct Run {
    pub(super) k: usize,
    pub(super) t0: f64,
    pub(super) beat: f64,
    /// Which jumper is the wolf.
    pub(super) wolf: usize,
    /// The yarn balls that lay at the ropes.
    pub(super) yarn: Vec<W2>,
    pub(super) jumps: Vec<Jump>,
    /// The bite: when, where, whether it bit.
    pub(super) bite: Option<(f64, W2, bool)>,
    pub(super) shakes: Vec<f64>,
    pub(super) fetch: Option<(W2, W2, f64, f64)>,
    pub(super) drop: Option<(f64, W2)>,
    pub(super) pat: Option<(f64, W2)>,
    /// When it was over (never: the fight was).
    pub(super) end: Option<f64>,
    // worked out from them:
    /// Which way along the ropes the others stand behind the first.
    pub(super) line: f64,
    pub(super) hang: Option<Hang>,
    pub(super) cap: Option<Cap>,
    /// Where the wolf sits for its pat.
    pub(super) seat: Option<W2>,
    pub(super) leave: Option<Leave>,
    /// When the last of it has gone.
    pub(super) gone: f64,
}

impl Run {
    pub(super) fn start(e: &Event, yarn: Vec<W2>) -> Run {
        Run {
            t0: e.f(3),
            wolf: e.i(4).clamp(1, 8) as usize,
            yarn,
            ..Run::default()
        }
    }

    pub(super) fn read(&mut self, e: &Event) {
        if self.end.is_some() {
            return;
        }
        // (its first field says which jumper, where there is one)
        let who = |e: &Event| e.i(3).max(0) as usize;
        match e.kind.as_str() {
            "vs_jump" => self.jumps.push(Jump {
                wolf: e.i(4) == 1,
                c: rope_c([e.f(5), e.f(6)]),
                t0: e.f(7),
                t1: e.f(8),
                to: [e.f(5), e.f(6)],
                fate: Fate::Open,
                t: f64::MAX,
                at: [e.f(5), e.f(6)],
            }),
            "vs_lock" => {
                if let Some(j) = self.jumps.get_mut(who(e)) {
                    j.to = [e.f(4), e.f(5)];
                }
            }
            "vs_boing" | "vs_dud" | "vs_shorn" => {
                if let Some(j) = self.jumps.get_mut(who(e)) {
                    j.t = e.t;
                    j.at = [e.f(4), e.f(5)];
                    j.fate = match e.kind.as_str() {
                        "vs_boing" => Fate::Boing(e.i(6).max(1) as usize),
                        "vs_dud" => Fate::Dud,
                        _ => Fate::Shorn,
                    };
                }
            }
            "vs_bite" => self.bite = Some((e.t, [e.f(3), e.f(4)], e.i(5) == 1)),
            "vs_shake" => self.shakes.push(e.t),
            "vb_fetch" => self.fetch = Some(([e.f(3), e.f(4)], [e.f(5), e.f(6)], e.f(7), e.f(8))),
            "vs_drop" => self.drop = Some((e.t, [e.f(3), e.f(4)])),
            "vs_pat" => self.pat = Some((e.t, [e.f(3), e.f(4)])),
            "vs_end" => self.end = Some(e.t),
            _ => {}
        }
    }

    /// Where the recording has fighter `kk`.
    fn was(p: &PictureCtx, kk: usize, t: f64) -> W2 {
        p.run.p(p.sim_i(t.max(p.show.grid.t_fight).min(p.t_ko)), kk)
    }

    pub(super) fn finish(&mut self, p: &PictureCtx, k: usize, poses: &Poses) {
        self.k = k;
        self.beat = p.show.grid.beat;
        let (b, o) = (self.beat, 1 - k);
        // (the K.O. ends it too, a moment later: its freeze holds what was)
        if self.end.is_none() && p.t_ko.is_finite() {
            self.end = Some(p.t_ko + 1e-3);
        }
        let end = self.end.unwrap_or(f64::MAX);
        // a sheep comes down where the enemy is by then
        for j in &mut self.jumps {
            match j.fate {
                Fate::Boing(_) => j.to = j.at,
                Fate::Dud => {
                    // on its nose beside the enemy, not on it (when it was only that nothing could be done to it)
                    let foe = Self::was(p, o, j.t);
                    let d = far(foe, j.at);
                    if d < 1.25 {
                        let home = rope_at(j.c);
                        let way = far(home, foe).max(1e-3);
                        j.at = lerp2(foe, home, (1.25 / way).min(0.8));
                    }
                    j.to = j.at;
                }
                _ => {}
            }
        }
        let count = self.jumps.iter().filter(|j| matches!(j.fate, Fate::Boing(_))).count();
        if let Some(w) = self.jumps.iter().find(|j| j.wolf).copied() {
            let bite = self.bite.map_or(w.t1, |v| v.0);
            let bit = self.bite.is_some_and(|v| v.2);
            // the enemy it looks at: where it stands while the wolf hangs
            let foe = if bit {
                lerp2(Self::was(p, o, bite - 0.5 * b), Self::was(p, o, bite), 0.6)
            } else {
                w.to
            };
            let me = Self::was(p, k, bite - 0.5 * b);
            // Beside the enemy, a little lower if need be: where neither ball stands on the shadow, rather at the side it
            // comes from. (In pixels, about: the picture shows the floor 40 a unit across and 31 deep.)
            let flat = |q: W2| {
                (
                    40.0 * (q[0] * RIGHT[0] + q[1] * RIGHT[1]),
                    31.0 * (q[0] * DOWN[0] + q[1] * DOWN[1]),
                )
            };
            let clear = |q: W2, ball: W2| {
                let (a, b) = (flat(q), flat(ball));
                let (dx, dy) = ((a.0 - b.0).abs(), (a.1 - b.1 + 24.0).abs());
                (dx / 66.0).max(dy / 48.0).min(1.0)
            };
            // (and the sheep over it, its middle 79 pixels up, not before a ball's number)
            let hides = |q: W2, ball: W2| {
                let (a, b) = (flat(q), flat(ball));
                let (dx, dy) = ((a.0 - b.0).abs(), (a.1 - 79.0 - b.1 + 24.0).abs());
                (1.0 - (dx / 64.0).max(dy / 58.0)).max(0.0)
            };
            let mut best = (f64::MIN, foe);
            for side in [-1.0, 1.0] {
                for low in [0.0, 0.5, 1.0, -0.5] {
                    let q = clamp2(add(add(foe, RIGHT, side * BEFORE), DOWN, low), 2.45);
                    let score = 3.0 * clear(q, foe) + 2.2 * clear(q, me)
                        - 2.0 * hides(q, foe)
                        - 1.6 * hides(q, me)
                        - 0.35 * f64::abs(low)
                        + if side * w.c > 0.0 { 0.0 } else { 0.25 };
                    if score > best.0 {
                        best = (score, q);
                    }
                }
            }
            let at = best.1;
            let face = if (foe[0] - at[0]) - (foe[1] - at[1]) >= 0.0 {
                1.0
            } else {
                -1.0
            };
            self.hang = Some(Hang {
                at,
                face,
                still: w.t0 + STILL * b,
                asked: w.t0 + ASKED * b,
                coat: bite - COAT * b,
                leap: bite - LEAP * b,
                bite,
                c: w.c,
                count: count + 1,
                cut: (self.bite.is_none() && end < bite).then_some(end),
            });
        }
        self.line = self.queue_way(p, end);
        self.cap(poses, end);
        self.way_out(p, end);
        let last = self.jumps.iter().map(|j| j.t1.min(end)).fold(self.t0, f64::max);
        let marks = self.bite.map_or(0.0, |v| v.0 + 4.6 * b);
        let out = self.leave.map_or(0.0, |l| l.t + l.run + OVER);
        self.gone = (last + 3.0 * b)
            .max(self.end.unwrap_or(0.0) + 1.5 * b)
            .max(marks)
            .max(out);
    }

    /// Which way the queue stands: where the two that wait are best seen while the wolf hangs.
    fn queue_way(&self, p: &PictureCtx, end: f64) -> f64 {
        let Some(last) = self.jumps.last() else {
            return 1.0;
        };
        let t = self.hang.map_or(last.t1, |h| h.asked).min(end);
        let mut clear = vec![Self::was(p, self.k, t), Self::was(p, 1 - self.k, t)];
        clear.extend(self.hang.map(|h| h.at));
        let score = |way: f64| {
            (1..=WITNESSES)
                .map(|i| {
                    let c = last.c + way * GAP * (i as f64 + 0.6);
                    let q = rope_at(c);
                    // (not past a side post; and not behind anybody)
                    let near = clear.iter().map(|&o| far(o, q)).fold(4.0, f64::min);
                    near - 3.0 * (c.abs() - 5.9).max(0.0)
                })
                .sum::<f64>()
        };
        if score(1.0) >= score(-1.0) { 1.0 } else { -1.0 }
    }

    /// The nightcap comes with the last sheep. (The engine has it on the enemy from the last but one on: what it does there
    /// is only this picture's, so it waits.)
    fn cap(&mut self, poses: &Poses, end: f64) {
        let b = self.beat;
        let by = self
            .jumps
            .iter()
            .rposition(|j| matches!(j.fate, Fate::Boing(_)))
            .filter(|&i| poses.at(self.jumps[i].t + 0.08).cap == 2);
        self.cap = by.map(|by| Cap {
            thrown: self.jumps[by].t0 - 0.62 * b,
            by,
            on: self.jumps[by].t,
            off: self.drop.map_or(f64::MAX, |d| d.0).min(match self.bite {
                Some((t, _, false)) => t,
                _ => end,
            }),
        });
    }

    /// Where the wolf sits, and how it leaves.
    fn way_out(&mut self, p: &PictureCtx, end: f64) {
        let b = self.beat;
        let Some(h) = self.hang else {
            return;
        };
        let (t, from) = match (self.bite, self.drop) {
            (Some((_, _, true)), Some((td, at))) => {
                let me = self.pat.map_or_else(|| Self::was(p, self.k, td + b), |v| v.1);
                let mut best = (f64::MIN, at);
                for i in 0..24 {
                    let d = dirv(f64::from(i) * bf_core::dmath::TAU / 24.0);
                    for r in [1.75, 1.95] {
                        let q = add(me, d, r);
                        let out = q.iter().map(|v| (v.abs() - 2.7).max(0.0)).sum::<f64>();
                        let beside = (d[0] * RIGHT[0] + d[1] * RIGHT[1]).abs();
                        let front = d[0] * DOWN[0] + d[1] * DOWN[1];
                        let score = 1.6 * beside + 1.5 * far(q, at).min(2.0) + 0.3 * front - 9.0 * out;
                        if score > best.0 {
                            best = (score, q);
                        }
                    }
                }
                self.seat = Some(best.1);
                let t = self.pat.map_or(td + 1.6 * b, |v| v.0 + 0.62 * b);
                (if self.pat.is_none() { t.min(end.max(td)) } else { t }, best.1)
            }
            // (it was over with the enemy still in its jaws: it lets go)
            (Some((_, _, true)), None) if end < f64::MAX => {
                (end, add(Self::was(p, 1 - self.k, end), RIGHT, -0.95 * h.face))
            }
            (Some((tb, at, false)), _) => (tb + 1.55 * b, at),
            (None, _) if h.cut.is_some_and(|c| c > h.coat) => (h.cut.unwrap_or(end) + 0.3, h.at),
            _ => return,
        };
        let to = {
            let q = rope_at(h.c);
            clamp2(q, 2.55)
        };
        self.leave = Some(Leave {
            t,
            from,
            to,
            run: (far(from, to) / 6.0).clamp(0.18, 0.75),
        });
    }

    /// Whether any of it is to be seen at `t`.
    pub(super) fn on(&self, t: f64) -> bool {
        t >= self.t0 && t < self.gone
    }

    /// When it breaks up: the snap, or the end that came before it.
    pub(super) fn broken(&self) -> f64 {
        let bite = self.bite.map_or(f64::MAX, |v| v.0);
        bite.min(self.end.unwrap_or(f64::MAX))
    }

    /// Where jumper or waiting sheep `j` stands on the rope at `t` ([`rope_at`]), and how high it hops there (0 to 1).
    pub(super) fn queue(&self, j: usize, t: f64) -> (f64, f64) {
        let first = self.jumps.first().map_or(-3.0, |v| v.c);
        // its place while jumper `m` is the next one
        let place = |m: usize| {
            let m = m.min(self.wolf);
            let c = self.jumps.get(m).or(self.jumps.last()).map_or(first, |v| v.c);
            c + self.line * GAP * (j as f64 - m as f64)
        };
        let m = self.jumps.iter().take_while(|v| v.t0 <= t).count();
        if m == 0 || m > self.wolf {
            return (place(m), 0.0);
        }
        // everybody moves up, one after the other
        let t0 = self.jumps[m - 1].t0 + 0.07 * self.beat * (j as f64 - m as f64);
        let u = ((t - t0) / (0.5 * self.beat)).clamp(0.0, 1.0);
        let (a, b) = (place(m - 1), place(m));
        (a + (b - a) * u, 4.0 * u * (1.0 - u))
    }
}
