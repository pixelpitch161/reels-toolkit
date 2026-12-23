//! Who holds the cape, where, and when: it is worked out once for a whole fight ([`Cape::finish`]) from where the two balls were and
//! from what the engine says, 60 times a second, and only looked up when a frame is drawn. Between the passes the Baritone has it
//! over an arm; for a pass he holds it out in the shape of its rung ([`Style`]).

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{R_BALL as R, to_world};

use super::act::Poses;
use super::cloth::{Hold, NU, NV, Round, Shape, Sheet, Solid, casts, from_ring, glove, mix3};
use super::draw::{P2, W2, lerp, ss};
use super::ole::{Lock, Pass};

/// Moments a second, and steps of the cloth in each.
const FPS: f64 = 60.0;
const STEPS: usize = 4;
/// How long the cloth goes on after the K.O.
const AFTER: f64 = 5.0;

/// How he holds it for a pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
    /// Out in front of him, wide, its hem on the floor.
    Skirt,
    /// On the floor with its gold side up: the enemy runs onto it and is scooped up.
    Hammock,
    /// Whirled open round one hand.
    Fan,
    /// Dragged along the floor.
    Train,
    /// Hung on the rope.
    Line,
    /// He has none out.
    None,
}

impl Style {
    /// What rung `n` of the ladder has.
    pub(super) fn of(n: i64) -> Style {
        match n {
            2 | 5 | 9 => Style::Hammock,
            3 | 8 | 12 => Style::Fan,
            7 | 10 => Style::Train,
            11 => Style::Line,
            _ => Style::Skirt,
        }
    }
}

/// What other moves do with it: from when, till when.
#[derive(Clone, Copy, Debug)]
pub(super) enum Other {
    /// Hung over the fence whose middle is `.2`, across `.3`.
    Fence(f64, f64, W2, W2),
    /// It falls and lies there.
    Rag(f64, f64),
    /// A hugger is whirled off.
    Whirl(f64),
    /// He is thrown: he lets it go, and has it again at `.1`.
    Lost(f64, f64),
}

/// One moment of it.
#[derive(Clone)]
struct Moment {
    pts: Box<[[f32; 3]; NU * NV]>,
    hands: [[f32; 3]; 2],
    /// Whether his gloves are on it.
    gloves: bool,
    /// Whether it hangs on a rope, pegged; and whether on the outside of a front one.
    pegged: bool,
    outside: bool,
}

/// The cape of a whole fight.
#[derive(Default)]
pub(super) struct Cape {
    from: f64,
    moments: Vec<Moment>,
    /// From when till when the ring's canvas lies over it: nothing of it is to be seen.
    pub(super) under: Vec<(f64, f64)>,
}

/// It at one moment, between two of the worked-out ones.
pub(super) struct Now {
    pub(super) pts: Box<[[f32; 3]; NU * NV]>,
    pub(super) hands: [V3; 2],
    pub(super) gloves: bool,
    pub(super) pegged: bool,
    /// It hangs outside of a front rope: over everything in the ring.
    pub(super) outside: bool,
}

/// How he means to hold it.
#[derive(Clone, Copy)]
struct Want {
    a: V3,
    b: V3,
    open: f64,
    wide: f64,
    free: bool,
    /// How fast the hands get there (a share a second), and whether they are seen.
    rate: f64,
    gloves: bool,
    /// Whether it is pegged to a rope.
    pegged: bool,
    /// Whether the enemy pushes the cloth.
    pushed: bool,
    /// How the cloth is meant to fall ([`Hold`]).
    fall: V3,
    spread: f64,
    lead: f64,
    folds: f64,
    sling: Option<(V3, f64)>,
}

/// The run past him, seen from him: `d` the way the enemy runs, `n` from him to the cloth (both of length 1).
#[derive(Clone, Copy)]
struct Lane {
    d: P2,
    n: P2,
    /// +1 when the way round him goes from `n` to its left.
    side: f64,
}

fn unit(v: P2, or: P2) -> P2 {
    let l = dmath::hypot(v.0, v.1);
    if l > 1e-6 { (v.0 / l, v.1 / l) } else { or }
}

/// `n` turned by `a` towards `d` (the two stand square on each other).
fn swing(l: &Lane, a: f64) -> P2 {
    let (co, si) = (dmath::cos(a), dmath::sin(a));
    (l.n.0 * co + l.d.0 * si, l.n.1 * co + l.d.1 * si)
}

fn lane(pass: &Pass, me: P2, foe: P2) -> Lane {
    let near = (0.0, -1.0);
    let (d, n) = match &pass.lock {
        Some(l) if l.how != 2 => {
            let (c, b, at) = (from_ring(l.c), from_ring(l.b), from_ring(l.me));
            let d = unit((c.0 - b.0, c.1 - b.1), (1.0, 0.0));
            // (square on the run, on the cloth's side of him)
            let side = if (c.0 - at.0) * -d.1 + (c.1 - at.1) * d.0 >= 0.0 {
                1.0
            } else {
                -1.0
            };
            (d, (-d.1 * side, d.0 * side))
        }
        _ => {
            let c = (me.0, me.1 - 1.45);
            let d = unit((c.0 - foe.0, c.1 - foe.1), (1.0, 0.0));
            let n = (-d.1, d.0);
            (
                d,
                if n.0 * near.0 + n.1 * near.1 >= 0.0 {
                    n
                } else {
                    (d.1, -d.0)
                },
            )
        }
    };
    Lane {
        d,
        n,
        side: if n.0 * d.1 - n.1 * d.0 >= 0.0 { 1.0 } else { -1.0 },
    }
}

/// What the cape is worked out from.
struct Fight<'a> {
    p: &'a PictureCtx,
    k: usize,
    poses: &'a Poses,
    passes: &'a [Pass],
    others: &'a [Other],
    beat: f64,
}

impl Fight<'_> {
    /// Where ball `kk` was at `t`, in the cloth's frame.
    fn ball(&self, kk: usize, t: f64) -> P2 {
        from_ring(place(self.p, kk, t))
    }

    /// The two hands round `m`, `w` apart along `e`.
    fn both(m: P2, z: f64, e: P2, w: f64) -> (V3, V3) {
        let h = w / 2.0;
        ([m.0 - e.0 * h, m.1 - e.1 * h, z], [m.0 + e.0 * h, m.1 + e.1 * h, z])
    }

    /// Over an arm, the rest hanging down and trailing after him: which arm is `arm`'s to say (-1 the left one on the picture, 1
    /// the right one).
    fn carried(&self, me: P2, z: f64, arm: f64, t: f64) -> Want {
        let at = (me.0 + 0.66 * arm, me.1 - 0.06);
        let (a, b) = Self::both(at, 1.02 + z, (0.86, 0.50), 0.30);
        let (v, w) = (self.ball(self.k, t + 0.05), self.ball(self.k, t - 0.05));
        let drag = |a: f64, b: f64| (-(a - b) * 1.2).clamp(-0.5, 0.5);
        Want {
            a,
            b,
            open: 0.22,
            wide: 0.0,
            free: false,
            rate: 16.0,
            gloves: false,
            pegged: false,
            pushed: false,
            fall: [0.16 * arm + drag(v.0, w.0), 0.4 * drag(v.1, w.1) - 0.14, -0.90],
            spread: 0.45,
            lead: 8.0,
            folds: 1.0,
            sling: None,
        }
    }

    /// Whirled round him on one hand, `a` round from the near side; it trails `late` radians behind.
    fn whirled(me: P2, a: f64, z: f64, r: f64, late: f64) -> Want {
        let at = |a: f64| (me.0 + r * dmath::sin(a), me.1 - r * dmath::cos(a));
        // (square on his arm: that keeps the wine side up)
        let (p, q) = (at(a - 0.32), at(a + 0.32));
        Want {
            a: [p.0, p.1, z],
            b: [q.0, q.1, z],
            open: 1.0,
            wide: 0.0,
            free: false,
            rate: 60.0,
            gloves: true,
            pegged: false,
            pushed: true,
            fall: [0.86 * dmath::sin(a - late), -0.86 * dmath::cos(a - late), -0.38],
            spread: 1.5,
            lead: 26.0,
            folds: 1.0,
            sling: None,
        }
    }

    /// How he holds it out before the enemy comes (`one`: with one hand); `u` beats to the LOCK (less than 0 after it).
    fn held(&self, (style, one): (Style, bool), l: &Lane, me: P2, t: f64, u: f64, line: Option<&Lock>) -> Want {
        // two shakes a beat, none any more just before the enemy goes
        let shake = dmath::sin(TAU * 2.0 * (t - self.p.show.grid.t_fight) / self.beat) * ss(-0.1, 0.5, u);
        let across = l.d.0.abs();
        let at = |s: f64, n: f64| (me.0 + l.d.0 * s + l.n.0 * n, me.1 + l.d.1 * s + l.n.1 * n);
        let ((a, b), wide, fall, spread) = match style {
            Style::Hammock => {
                // gold side up: its top edge stands square on the run, the rest lies towards the enemy
                let e = (-l.d.1, l.d.0);
                let hands = Self::both(at(0.75 + 0.10 * shake, 1.42), 0.62 + 0.16 * shake.abs(), e, 1.15);
                (hands, 0.40, [-0.94 * l.d.0, -0.94 * l.d.1, -0.32], 0.9)
            }
            Style::Train => {
                // drawn along the floor in front of its nose
                let tease = dmath::sin(TAU * 0.5 * (t - self.p.show.grid.t_fight) / self.beat) * ss(0.0, 1.0, u);
                let s = lerp(0.0, -0.10, across) + 0.55 * tease;
                let hands = Self::both(at(s, 1.15), 0.52 + 0.08 * shake, (1.0, 0.0), 1.15);
                // (it lies behind the way it is drawn)
                let lag = -0.62 * dmath::cos(TAU * 0.5 * (t - self.p.show.grid.t_fight) / self.beat) * ss(0.0, 1.0, u);
                (hands, 0.12, [l.d.0 * lag, l.d.1 * lag - 0.66, -0.30], 1.2)
            }
            Style::Line => {
                let c = line.map_or(at(0.6, 1.4), |k| from_ring(rope_near(k.c)));
                let e = line.map_or((1.0, 0.0), |k| {
                    let along = if k.c[0].abs() > k.c[1].abs() {
                        [0.0, 1.0]
                    } else {
                        [1.0, 0.0]
                    };
                    let e = from_ring(along);
                    if e.0 < 0.0 { (-e.0, -e.1) } else { e }
                });
                (Self::both(c, 1.22, e, 1.9), 0.46, [0.0, -0.16, -0.98], 0.3)
            }
            _ => {
                // broad side to whoever looks, whichever way the enemy comes
                let m = at(lerp(-0.15, -0.45, across), lerp(1.35, 1.12, across));
                let z = 1.30 + 0.12 * shake;
                let hands = Self::both((m.0 + 0.10 * shake, m.1), z, (1.0, 0.0), if one { 0.34 } else { 0.95 });
                (hands, 0.0, [0.10 * shake, -0.62, -0.74], 1.7)
            }
        };
        Want {
            a,
            b,
            open: 1.0,
            wide,
            free: false,
            rate: 14.0,
            gloves: style != Style::Line,
            pegged: style == Style::Line && line.is_some(),
            pushed: style == Style::Line,
            fall,
            spread,
            lead: if style == Style::Line { 0.0 } else { 9.0 },
            folds: 1.0,
            sling: None,
        }
    }

    /// The pass that is on at `t`, from its call to when he has the cape over his arm again.
    fn pass(&self, t: f64) -> Option<&Pass> {
        let i = self.passes.partition_point(|q| q.from() <= t).checked_sub(1)?;
        self.passes.get(i).filter(|q| t < q.to(self.beat))
    }

    /// How he means to hold it at `t`; `arm` as [`Fight::carried`] has it.
    fn want(&self, t: f64, arm: f64) -> Want {
        let me = self.ball(self.k, t);
        let z = self.poses.at(t).me_z;
        for o in self.others {
            match *o {
                Other::Fence(from, to, c, e) if t >= from && t < to => {
                    let (c, e) = (from_ring(c), from_ring(e));
                    let e = unit(if e.0 < 0.0 { (-e.0, -e.1) } else { e }, (1.0, 0.0));
                    let (a, b) = Self::both(c, 1.56, e, 2.9);
                    let mut w = self.carried(me, z, arm, t);
                    (w.a, w.b, w.open, w.wide, w.rate) = (a, b, 1.0, 0.86, 12.0);
                    return w;
                }
                Other::Rag(from, to) | Other::Lost(from, to) if t >= from && t < to => {
                    let mut w = self.carried(me, z, arm, t);
                    (w.open, w.lead) = (1.0, 0.0);
                    if matches!(o, Other::Lost(..)) && t < from + 0.20 {
                        // (it is flung up beside him, and comes down by itself)
                        let c = self.ball(self.k, from);
                        (w.a, w.b) = Self::both((c.0 + 0.9 * arm, c.1 - 0.5), 2.7, (1.0, 0.0), 1.5);
                        (w.wide, w.rate) = (0.5, 16.0);
                    } else {
                        w.free = true;
                    }
                    return w;
                }
                Other::Whirl(from) if t >= from && t < from + 1.4 * self.beat => {
                    let u = (t - from) / (1.4 * self.beat);
                    let mut w = Self::whirled(me, TAU * 2.0 * u, lerp(1.45, 1.25, u), 0.66, 0.5);
                    w.pushed = false;
                    return w;
                }
                _ => {}
            }
        }
        let Some(q) = self.pass(t) else {
            return self.carried(me, z, arm, t);
        };
        let b = self.beat;
        let foe = self.ball(1 - self.k, t);
        let l = lane(q, me, foe);
        let (style, one) = (q.style(), q.one_hand());
        let lock_t = q.lock_t();
        let Some(k) = q.lock.as_ref().filter(|k| t >= k.t) else {
            // the call: a flourish first when there is time for one, then he holds it out
            let left = (lock_t - t) / b;
            if q.off.is_some_and(|off| t >= off) {
                return self.carried(me, z, arm, t);
            }
            let long = q.call.map_or(0.0, |c| c.beats as f64);
            if long >= 2.0 && left > long - 1.0 {
                // (it ends in front of him, where he holds it out)
                let u = long - left;
                let mut w = Self::whirled(me, l.side * TAU * (u - 1.0), 1.55, 0.62, 0.5 * l.side * (1.0 - u));
                w.pushed = false;
                return w;
            }
            if style == Style::Fan {
                let mut w = Self::whirled(me, l.side * TAU * 0.75 * (t - q.from()) / b, 1.5, 0.62, 0.45 * l.side);
                w.pushed = false;
                return w;
            }
            return self.held((style, one), &l, me, t, left, q.lock.as_ref());
        };
        if style == Style::None {
            return self.carried(me, z, arm, t);
        }
        if k.how == 2 || q.off.is_some_and(|off| t >= off) {
            // he forgot it, or the pass is off
            return self.carried(me, z, arm, t);
        }
        if style == Style::Line {
            // it stays on the rope until he fetches it
            return if t < k.crash + 1.2 * b {
                self.held((style, one), &l, me, t, 0.0, Some(k))
            } else {
                self.carried(me, z, arm, t)
            };
        }
        if k.how == 1 && t >= k.cloth - 0.2 * b {
            // out of reach: it runs past, and he stands there with it
            return if t < k.crash + 0.3 * b {
                self.held((Style::Skirt, one), &l, me, t, -1.0, None)
            } else {
                self.carried(me, z, arm, t)
            };
        }
        if t < k.cloth {
            // it waits; then the hands run ahead of the horns
            let lead = ss(lerp(k.go, k.cloth, 0.62), k.cloth, t);
            let mut w = if style == Style::Fan {
                self.held((Style::Skirt, one), &l, me, t, -1.0, None)
            } else {
                self.held((style, one), &l, me, t, -1.0, None)
            };
            if lead > 0.0 && style != Style::Hammock {
                let go = |p: V3| {
                    [
                        p[0] + l.d.0 * 0.75 * lead,
                        p[1] + l.d.1 * 0.75 * lead,
                        lerp(p[2], 1.62, lead),
                    ]
                };
                (w.a, w.b, w.rate) = (go(w.a), go(w.b), 24.0);
            }
            w.pushed = style == Style::Hammock && t > k.cloth - 0.12 * b;
            return w;
        }
        // the way it has gone round him since
        let round = k.turn.abs() * ((t - k.cloth) / (k.yank - k.cloth)).clamp(0.0, 1.0);
        if t < k.yank {
            let way = swing(&l, round + PI / 2.0);
            let (m, z, e, w, fall) = if style == Style::Hammock {
                let up = ss(k.cloth, lerp(k.cloth, k.yank, 0.7), t);
                (
                    (foe.0 + way.0 * 0.95, foe.1 + way.1 * 0.95),
                    lerp(0.62, 1.28, up),
                    (-way.1, way.0),
                    1.15,
                    [-0.80 * way.0, -0.80 * way.1, -1.0],
                )
            } else {
                // over its back: the far edge, so that it falls over the near side
                (
                    (foe.0 + way.0 * 0.26, foe.1 + way.1 * 0.26 + 0.34),
                    1.58,
                    (1.0, 0.0),
                    0.95,
                    [-0.26 * way.0, -0.26 * way.1 - 0.62, -0.74],
                )
            };
            let (a, b) = Self::both(m, z, e, w);
            // (first it is let through, over the enemy; then it lies on it)
            let over = t < k.cloth + 0.05 && style != Style::Hammock;
            return Want {
                a,
                b,
                open: if style == Style::Hammock { 2.1 } else { 1.0 },
                wide: if style == Style::Hammock { 0.8 } else { 0.0 },
                free: false,
                rate: if style == Style::Hammock { 60.0 } else { 34.0 },
                gloves: true,
                pegged: false,
                pushed: !over,
                fall,
                spread: 1.5,
                lead: if over || style == Style::Hammock { 55.0 } else { 22.0 },
                folds: 1.0,
                sling: (style == Style::Hammock).then_some(([foe.0, foe.1, R + self.poses.at(t).foe_z], R * 1.52)),
            };
        }
        // YANK: off it and round him, wide open, then over his arm
        // half round him till the ropes are hit; the fan then goes round once more
        let turns = if style == Style::Fan { 1.5 } else { 0.5 };
        let long = if style == Style::Fan { 1.9 } else { 1.0 } * b;
        let u = ((t - k.yank) / long).clamp(0.0, 1.0);
        if u >= 1.0 {
            return self.carried(me, z, arm, t);
        }
        let ease = if style == Style::Fan {
            let half = 0.5 * b / long;
            if u < half {
                u / half / 3.0
            } else {
                1.0 / 3.0 + ss(half, 1.0, u) * 2.0 / 3.0
            }
        } else {
            1.0 - (1.0 - u) * (1.0 - u)
        };
        let a0 = swing(&l, k.turn.abs() - 0.25);
        let from = dmath::atan2(a0.0, -a0.1);
        // (`whirled` counts from the near side to the right; `side` says which way the enemy went round: the cape goes back over
        // its back and round the other way, so that nothing hangs over the ropes when they are hit)
        let high = 1.75 + 0.75 * dmath::sin(PI * (u * 1.6).min(1.0)) - 0.45 * u;
        let late = -l.side * 0.7 * (1.0 - u);
        let mut w = Self::whirled(
            me,
            from - l.side * TAU * turns * ease,
            high,
            lerp(1.05, 0.64, ease),
            late,
        );
        w.rate = 40.0;
        // (the enemy is out of it)
        w.pushed = false;
        w
    }
}

/// The place on the top rope next to the place `c` at the end of a ball's way: always on the side of the rope that is seen, inside
/// the back ropes and outside the front ones.
fn rope_near(c: W2) -> W2 {
    let a = |v: f64| bf_picture::scene::POST * v.signum() + 0.07;
    let most = bf_picture::scene::POST - 1.0;
    if c[0].abs() > c[1].abs() {
        [a(c[0]), c[1].clamp(-most, most)]
    } else {
        [c[0].clamp(-most, most), a(c[1])]
    }
}

/// Where ball `kk` was at `t`, between two frames of the recording.
pub(super) fn place(p: &PictureCtx, kk: usize, t: f64) -> W2 {
    let x = ((t.min(p.t_ko) - p.show.grid.t_fight) * p.rec_fps()).max(0.0);
    let i = x.floor() as usize;
    let (a, b) = (p.run.p(i, kk), p.run.p(i + 1, kk));
    super::draw::lerp2(a, b, x - x.floor())
}

impl Cape {
    /// Works the whole of it out.
    pub(super) fn finish(&mut self, p: &PictureCtx, k: usize, poses: &Poses, passes: &[Pass], others: &[Other]) {
        let f = Fight {
            p,
            k,
            poses,
            passes,
            others,
            beat: p.show.grid.beat,
        };
        self.from = p.show.grid.t_fight;
        for (_, to) in &mut self.under {
            *to = to.min(p.t_ko);
        }
        let dt = 1.0 / (FPS * STEPS as f64);
        let n = ((p.t_ko + AFTER - self.from) * FPS).ceil().clamp(1.0, 60.0 * 80.0) as usize;
        let mut arm = -1.0;
        let first = f.want(self.from, arm);
        let mut h = Hold {
            a: first.a,
            b: first.b,
            open: first.open,
            wide: 0.0,
            free: false,
            fall: [0.0; 3],
            spread: 0.0,
            lead: 0.0,
            folds: 1.0,
            sling: None,
        };
        let mut cloth = Sheet::new(&h);
        let body = |kk: usize, t: f64| -> V3 {
            let c = f.ball(kk, t);
            let pose = poses.at(t);
            [c.0, c.1, R + if kk == k { pose.me_z } else { pose.foe_z }]
        };
        let me0 = Solid {
            c: body(k, self.from),
            r: R + 0.02,
            by: [0.0; 3],
        };
        for _ in 0..90 {
            cloth.step(dt * 1.5, &h, &[me0], 6);
        }
        self.moments = Vec::with_capacity(n);
        let fallen = p.p_ko[p.lose];
        for i in 0..n {
            let (mut gloves, mut pegged) = (false, false);
            for s in 0..STEPS {
                let t = self.from + i as f64 / FPS + (s as f64 + 1.0) * dt;
                // the arm on the side he comes from: the cape trails, it is not in his way
                let vx = f.ball(k, t + 0.05).0 - f.ball(k, t - 0.05).0;
                if vx.abs() > 0.06 {
                    arm = -vx.signum();
                }
                if let Some(l) = f.pass(t).and_then(|q| q.lock).filter(|l| t >= l.t && l.how == 0) {
                    // (after a pass on the side the enemy did not go to)
                    arm = if from_ring(l.e).0 >= from_ring(l.a).0 {
                        -1.0
                    } else {
                        1.0
                    };
                }
                let w = if t < p.t_ko {
                    f.want(t, arm)
                } else {
                    last(&f, t, fallen)
                };
                let ease = 1.0 - dmath::exp(-w.rate * dt);
                let step = |from: V3, to: V3| -> V3 {
                    // (a hand is fast, not everywhere at once)
                    let next = mix3(from, to, ease);
                    let d = [next[0] - from[0], next[1] - from[1], next[2] - from[2]];
                    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                    let most = 24.0 * dt;
                    if l > most { mix3(from, next, most / l) } else { next }
                };
                h = Hold {
                    a: step(h.a, w.a),
                    b: step(h.b, w.b),
                    open: lerp(h.open, w.open, 1.0 - dmath::exp(-9.0 * dt)),
                    wide: lerp(h.wide, w.wide, 1.0 - dmath::exp(-9.0 * dt)),
                    free: w.free,
                    fall: w.fall,
                    spread: w.spread,
                    lead: w.lead,
                    folds: w.folds,
                    sling: w.sling,
                };
                (gloves, pegged) = (w.gloves, w.pegged);
                let mut solids = Vec::with_capacity(2);
                for (kk, r) in [(k, R + 0.02), (1 - k, R + 0.06)] {
                    if (kk != k && !w.pushed) || t >= p.t_ko {
                        continue;
                    }
                    let (c, was) = (body(kk, t), body(kk, t - dt));
                    let by = [c[0] - was[0], c[1] - was[1], c[2] - was[2]];
                    solids.push(Solid { c, r, by });
                }
                let busy = w.open > 0.5;
                cloth.step(dt, &h, &solids, if busy { 8 } else { 5 });
                if h.free {
                    // (whoever picks it up takes it by its corners)
                    (h.a, h.b) = (cloth.p[0], cloth.p[NU - 1]);
                }
            }
            let small = |v: V3| v.map(|x| x as f32);
            let mid = super::cloth::to_ring(((h.a[0] + h.b[0]) / 2.0, (h.a[1] + h.b[1]) / 2.0));
            self.moments.push(Moment {
                pts: Box::new(cloth.p.map(small)),
                hands: [small(h.a), small(h.b)],
                gloves,
                pegged,
                outside: pegged && mid[0].max(mid[1]) > bf_picture::scene::POST,
            });
        }
    }

    /// It at `t` on the moves' clock.
    pub(super) fn at(&self, t: f64) -> Option<Now> {
        if self.under.iter().any(|&(from, to)| t >= from && t < to) {
            return None;
        }
        let x = ((t - self.from) * FPS - 1.0).max(0.0);
        let i = (x.floor() as usize).min(self.moments.len().checked_sub(1)?);
        let a = &self.moments[i];
        let b = self.moments.get(i + 1).unwrap_or(a);
        let u = (x - i as f64).clamp(0.0, 1.0) as f32;
        let mut pts = a.pts.clone();
        for (p, q) in pts.iter_mut().zip(b.pts.iter()) {
            for c in 0..3 {
                p[c] += (q[c] - p[c]) * u;
            }
        }
        let hand = |k: usize| std::array::from_fn(|c| f64::from(a.hands[k][c] + (b.hands[k][c] - a.hands[k][c]) * u));
        Some(Now {
            pts,
            hands: [hand(0), hand(1)],
            gloves: a.gloves,
            pegged: a.pegged,
            outside: a.outside,
        })
    }
}

/// After the last hit it floats down, spread out: when he won, over the place where the enemy was; when he lost, over his own.
fn last(f: &Fight<'_>, t: f64, fallen: W2) -> Want {
    let age = t - f.p.t_ko;
    let won = f.p.win == f.k;
    // (all of it inside the ropes: it is some 3 units wide)
    let c = from_ring(fallen);
    let most = 2.9 - c.1.abs();
    let c = (c.0.clamp(-most.max(0.0), most.max(0.0)), c.1.clamp(-2.4, 1.9));
    let (up, high) = if won { (0.45, 2.3) } else { (0.25, 1.7) };
    // up first, wide open; then down in one long breath, from side to side
    let down = ((age - up) / 1.5).clamp(0.0, 1.0);
    let z = lerp(high, 0.04, down * down * (1.6 - 0.6 * down));
    let sway = 0.22 * dmath::sin(TAU * 1.4 * down) * (1.0 - down);
    let (a, b) = Fight::both((c.0 + sway, c.1 + 0.85), z + 0.12 * (1.0 - down), (1.0, 0.0), 1.05);
    let lies = down >= 1.0;
    Want {
        a,
        b,
        open: 0.9,
        wide: 0.0,
        free: lies,
        rate: if age < up { 9.0 } else { 30.0 },
        gloves: false,
        pegged: false,
        pushed: false,
        fall: [0.0, -0.97, 0.0],
        spread: 1.6,
        lead: 9.0,
        folds: 2.4,
        sling: None,
    }
}

impl Now {
    /// The cloth as `cam` sees it, `worn` as [`Shape::new`] has it.
    pub(super) fn shape(&self, cam: &Cam, worn: u32) -> Shape {
        Shape::new(&self.pts, cam, worn)
    }

    /// Whatever throws its shadow.
    pub(super) fn casts(&self) -> Vec<[V3; 4]> {
        casts(&self.pts)
    }

    /// His gloves in part `slot` (`one`: he does it with one hand), or the pegs it hangs by.
    pub(super) fn gloves(&self, arr: &mut Img<f32>, cam: &Cam, slot: usize, rounds: &[Round], one: bool) {
        if !self.gloves && !self.pegged {
            return;
        }
        for h in &self.hands[..if one { 1 } else { 2 }] {
            let r = super::cloth::to_ring((h[0], h[1]));
            let c = cam.to_cam(&[to_world(r[0], r[1], h[2])]);
            if rounds.iter().filter(|b| c[0][2] < b.z).count() != slot {
                continue;
            }
            let at = cam.proj(&c)[0];
            if self.pegged {
                super::cloth::peg(arr, at);
            } else {
                glove(arr, at);
            }
        }
    }
}
