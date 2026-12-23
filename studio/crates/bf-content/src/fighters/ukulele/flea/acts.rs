//! What the two do when: how the flea holds itself ([`hop`]) and how the enemy, as a dog, holds itself ([`mutt`]) at any
//! moment of the fight. Both are pure functions of the recording; a pose is the mean of the last few hundredths of a second,
//! so nothing snaps that should not.

use bf_core::dmath::{self, PI, TAU};
use bf_core::grid::Grid;
use bf_picture::ring::PictureCtx;

use super::hop::{self, Hop};
use super::ink::{W2, rnd, ss};
use super::mutt::{Ears, Grown, Hind, Lump, Mutt};
use super::scene::{D2, U2, dot, mul, sub, was};
use super::story::{Itch, Kick, Leap, Perch, Story, last};
use super::{circus, fetch, sneeze};

/// The recording, read.
pub(super) struct World<'a> {
    pub(super) p: &'a PictureCtx,
    pub(super) st: &'a Story,
    pub(super) k: usize,
    pub(super) beat: f64,
}

/// How long the paw stays where it hit; the enemy brakes after its flight; it looks at its own paw.
pub(super) const CONTACT: f64 = 0.1;
pub(super) const SKID: f64 = 0.32;
const LOOK: f64 = 0.62;

impl World<'_> {
    /// How fast ball `kk` goes on the picture at `t` (pixels a second).
    pub(super) fn speed(&self, kk: usize, t: f64) -> (f64, f64) {
        let v = mul(
            sub(was(self.p, kk, t + 0.02), was(self.p, kk, t - 0.05)),
            36.0 / 0.07,
        );
        (dot(v, U2), dot(v, D2))
    }

    /// Where on the picture the way from `a` to `b` leads: -1 to the left, 1 to the right.
    fn way(a: W2, b: W2) -> f64 {
        if dot(sub(b, a), U2) < 0.0 { -1.0 } else { 1.0 }
    }

    /// 0 on the beat, up to 1 before the next.
    pub(super) fn phase(&self, t: f64) -> f64 {
        ((t - self.p.show.grid.t_fight) / self.beat).rem_euclid(1.0)
    }
}

/// The mean of a pose over the last `span` seconds.
fn smooth<T>(t: f64, span: f64, f: impl Fn(f64) -> T, mean: impl Fn(&[T]) -> T) -> T {
    let all: Vec<T> = (0..5).map(|i| f(t - span * f64::from(4 - i) / 4.0)).collect();
    mean(&all)
}

// ------------------------------------------------------------------ the flea

pub(super) fn hop(w: &World<'_>, t: f64) -> Hop {
    smooth(t, 0.045, |t| hop_now(w, t), Hop::mean)
}

/// In the air.
fn air(w: &World<'_>, l: &Leap, t: f64) -> Hop {
    let u = ((t - l.t0) / (l.t1 - l.t0).max(1e-3)).clamp(0.0, 1.0);
    let s = World::way(l.from, was(w.p, w.k, l.t1));
    // a real leap turns over once; the small ones only stretch
    let big = if l.what == 0 { 1.0 } else { 0.6 };
    let mut h = if u < 0.12 {
        Hop::with(hop::PUSH).squash(1.0 - 0.16 * big, 1.0 + 0.2 * big)
    } else if u < 0.38 {
        Hop::with(hop::TRAIL).squash(1.0 - 0.18 * big, 1.0 + 0.22 * big)
    } else if u < 0.66 {
        Hop::with(hop::TUCK)
    } else {
        Hop::with(hop::REACH).squash(0.93, 1.1)
    };
    h.lean = if u < 0.38 {
        0.26 * s
    } else if u < 0.66 {
        0.0
    } else {
        -0.14 * s
    };
    if l.what == 0 {
        h.turn = -s * TAU * ss(0.30, 0.78, u);
    }
    h
}

/// It stands there and waits for the beat.
pub(super) fn idle(g: &Grid, t: f64) -> Hop {
    let bob = 1.0 - ((t - g.t_fight) / g.beat).rem_euclid(1.0);
    Hop {
        sy: 1.0 - 0.05 * bob * bob,
        sx: 1.0 + 0.04 * bob * bob,
        // (as often as makes a whole number of times in a video, which begins again where it ends)
        head: 0.1 * dmath::sin(TAU * t * 36.0 / g.dur),
        ..Hop::REST
    }
}

fn hop_now(w: &World<'_>, t: f64) -> Hop {
    let st = w.st;
    let pose = st.pose(t);
    let leap = last(&st.leaps, t, |l| l.t0);
    if let Some(l) = leap.filter(|l| t < l.t1) {
        return air(w, l, t);
    }
    let mut h = match pose.mode {
        2 => ride(w, t),
        3 => perch(w, t),
        4 => st.fetch(t).map_or(Hop::REST, |d| fetch::hop(d, t)),
        5 => st.circus(t).map_or(Hop::REST, |d| circus::hop(d, t)),
        6 => st.sneeze.as_ref().map_or(Hop::REST, |d| sneeze::hop(d, t)),
        _ => idle(&w.p.show.grid, t),
    };
    if let Some(l) = leap {
        let age = t - l.t1;
        if age < 0.2 {
            let mut down = Hop::with(if pose.mode == 2 { hop::RIDE } else { hop::LAND }).squash(1.2, 0.78);
            down.off.1 = -5.0;
            h = Hop::between(&down, &h, ss(0.05, 0.2, age));
        }
    }
    let next = st.leaps.get(st.leaps.partition_point(|l| l.t0 <= t + 1e-9));
    if let Some(n) = next {
        let lead = match n.what {
            0 => 0.95 * w.beat,
            2 => 0.11,
            _ => 0.14,
        };
        let u = 1.0 - (n.t0 - t) / lead;
        if u > 0.0 {
            let mut fold = Hop::with(if pose.mode == 2 { hop::RIDE } else { hop::FOLD }).squash(1.16, 0.82);
            fold.off = (0.8 * dmath::sin(t * 95.0) * ss(0.3, 0.5, u), -4.0);
            fold.lean = 0.12 * World::way(was(w.p, w.k, t), was(w.p, 1 - w.k, t));
            fold.neck = 0.7;
            fold.arm = 0.0;
            h = Hop::between(&h, &fold, ss(0.0, 0.4, u));
        }
    }
    h
}

/// On the enemy's back.
fn ride(w: &World<'_>, t: f64) -> Hop {
    let mut h = Hop::with(hop::RIDE);
    let Some(i) = w.st.itch(t) else { return h };
    h.off.0 = -4.0 * i.side;
    let ph = w.phase(t);
    if t < i.cock {
        // it makes itself at home
        h.lean = 0.1 * dmath::sin(TAU * ph);
        h.head = 0.25 * dmath::sin(TAU * (t * 1.2));
    } else {
        // it has seen the leg
        let see = ss(i.cock + 0.1, i.cock + 0.2, t);
        h.head = 0.5 * i.side * see;
        h.lean = -0.1 * i.side * see;
        h.neck = 1.0 + 0.12 * see;
    }
    if i.body == 2 {
        // a belly rub: its feet run on the spot
        let s = 5.0 * dmath::sin(TAU * t * 5.0);
        h.legs[0][2].0 += s;
        h.legs[1][2].0 -= s;
    }
    h
}

/// Its hand on the strings: `-1` far up, `1` far down, by the strokes of the bar; and how much it is held away (the stop).
pub(super) fn strum(d: &Perch, t: f64) -> (f64, f64) {
    let to = |kind: i64| match kind {
        0 => (1.0, 0.0),
        1 => (-1.0, 0.0),
        2 => (0.1, 0.0),
        _ => (-1.0, 1.0),
    };
    let i = d.strokes.partition_point(|s| s.0 <= t + 0.02);
    let from = i.checked_sub(2).map_or((-0.6, 0.0), |j| to(d.strokes[j].1));
    let Some(s) = i.checked_sub(1).map(|j| d.strokes[j]) else {
        return (-0.8, 0.0);
    };
    let u = ss(-0.02, 0.05, t - s.0);
    let now = to(s.1);
    let mut y = from.0 + (now.0 - from.0) * u;
    if s.1 == 0 {
        // (it swings back up for the next)
        y -= 1.7 * ss(0.12, 0.2, t - s.0);
    }
    (y, from.1 + (now.1 - from.1) * u)
}

/// At the ropes.
fn perch(w: &World<'_>, t: f64) -> Hop {
    let mut h = Hop::with(hop::HANG);
    let Some(d) = last(&w.st.perches, t, |d| d.t) else {
        return h;
    };
    let ph = w.phase(t);
    let kick = 4.0 * dmath::sin(TAU * (0.5 * ph + 0.1));
    h.legs[0][2].0 += kick;
    h.legs[1][2].0 -= kick;
    if d.how == 3 {
        // it tunes the peg that must have been to blame
        h.arm = 1.0;
        h.hand = (4.0 + 1.5 * dmath::sin(t * 30.0), -33.0);
        h.head = 0.35;
        h.lean = 0.08;
        return h;
    }
    let (y, held) = strum(d, t);
    h.arm = 1.0;
    h.hand = (11.0 + 12.0 * held, 3.0 + 12.0 * y - 12.0 * held);
    h.lean = 0.05 * y;
    h.sy = 1.0 - 0.05 * (1.0 - ph) * (1.0 - ph);
    match d.how {
        1 => {
            // its own leg goes along with the enemy's
            let up = thump(d, t);
            h.legs[1] = [(12.0, 10.0), (32.0, 6.0 - 12.0 * up), (33.0, 26.0 - 22.0 * up)];
        }
        2 => {
            h.lean = -0.38 + 0.05 * dmath::sin(TAU * t * 0.6);
            h.legs[1] = [(12.0, 6.0), (33.0, -8.0), (45.0, 10.0)];
            h.head = -0.2;
        }
        _ => {}
    }
    h
}

/// Where a lump grows, and the paw goes (on the right).
pub(super) const LUMP: (f64, f64) = (22.0, -19.0);

/// How high the enemy's hind leg is held while the strings play it: 0 on the floor, 1 up.
pub(super) fn thump(d: &Perch, t: f64) -> f64 {
    let i = d.strokes.partition_point(|s| s.0 <= t);
    let next = d.strokes.get(i);
    // it is down when a down stroke sounds
    let drop = next.map_or(1.0, |n| if n.1 == 0 { 1.0 - ss(-0.06, 0.0, t - n.0) } else { 1.0 });
    let Some(s) = i.checked_sub(1).map(|j| d.strokes[j]) else {
        return next.map_or(0.0, |n| ss(-0.35, -0.12, t - n.0)) * drop;
    };
    let age = t - s.0;
    let up = match s.1 {
        0 if next.is_some() => ss(0.07, 0.19, age),
        0 => 0.0,
        2 => 1.0 - ss(0.0, 0.08, age),
        _ => 1.0,
    };
    up * drop
}

// ------------------------------------------------------------------ the enemy, the dog

pub(super) fn mutt(w: &World<'_>, t: f64) -> Mutt {
    smooth(t, 0.04, |t| mutt_now(w, t), Mutt::mean)
}

/// Half a turn: its sole to the left; and to the floor.
const LEFT: f64 = PI;
const DOWN: f64 = 0.5 * PI;

/// The leg is up, its pads on the lump (leaning a little).
pub(super) const COCKED: Hind = Hind::new((9.0, 13.0), (46.0, 9.0), (55.0, -39.0), 2.7);
pub(super) const HIT: Hind = Hind::new((9.0, 15.0), (48.0, 0.0), (33.0, -25.0), 2.85);

fn mutt_now(w: &World<'_>, t: f64) -> Mutt {
    let st = w.st;
    let pose = st.pose(t);
    let v = w.speed(1 - w.k, t);
    let wind = |k: f64| {
        let c = |x: f64| (-x * 0.02 * k).clamp(-14.0, 14.0);
        (c(v.0), c(v.1).min(6.0))
    };
    let idle = Mutt::REST.blown(wind(1.0));
    if let Some(d) = st.circuses.iter().rev().find(|d| d.t0 <= t && t < d.end + 1.0)
        && pose.does != 1
        && let Some(m) = circus::mutt(d, t, &idle, wind(1.6))
    {
        return m;
    }
    if let Some(m) = match pose.does {
        0 | 4..=6 => st
            .fetches
            .iter()
            .rev()
            .find(|d| d.t0 <= t)
            .and_then(|d| fetch::mutt(d, t, &idle, pose.does, wind(1.6))),
        10 | 11 => st.sneeze.as_ref().map(|d| sneeze::mutt(d, w, t, &idle, wind(1.6))),
        _ => None,
    } {
        return m;
    }
    let (itch, kick) = (st.itch(t), st.kick(t));
    // whichever began last
    if let Some(k) = kick.filter(|k| itch.is_none_or(|i| k.t >= i.t))
        && let Some(m) = kicked(w, itch, k, t, &idle, wind(1.0))
    {
        return m;
    }
    if let Some(i) = itch
        && !i.landed_by(t)
        && i.off.is_none_or(|o| t < o)
        && t < i.paw + 0.05
    {
        return itches(w, i, t, &idle);
    }
    if let Some(d) = last(&st.perches, t + 0.35, |d| d.t.min(d.strokes.first().map_or(f64::MAX, |s| s.0)))
        && d.strokes.last().is_some_and(|s| t < s.0 + 0.2)
        && d.strokes.iter().any(|s| s.2)
    {
        // the ukulele plays its leg
        let up = thump(d, t);
        let s = itch.map_or(1.0, |i| i.side);
        let paw = (31.0 + 5.0 * up, 28.0 - 24.0 * up);
        let held = strum(d, t).1;
        let mut m = idle.leg(s, Hind::new((9.0, 12.0), (39.0, 12.0 - 10.0 * up), paw, DOWN));
        m.off.1 = 2.5 * (1.0 - up);
        m.over[usize::from(s > 0.0)] = true;
        if held > 0.5 {
            m = m.ears(Ears::Alert, Ears::Alert).leg(
                s,
                Hind::new((9.0, 12.0), (39.0, 2.0), (36.0 + dmath::sin(t * 70.0), 4.0), DOWN),
            );
        }
        return m;
    }
    idle
}

impl Itch {
    fn landed_by(&self, t: f64) -> bool {
        self.landed && t >= self.paw
    }
}

/// From the bite until the paw comes down.
fn itches(w: &World<'_>, i: &Itch, t: f64, idle: &Mutt) -> Mutt {
    let s = i.side;
    let wob = dmath::sin(TAU * t * 9.0);
    let cock = i.cock.min(i.paw);
    if i.body == 2 {
        return on_its_back(w, i, t, idle);
    }
    let mut m = idle.ears(Ears::Half, Ears::Half);
    if t < cock {
        let u = (t - i.t) / (cock - i.t).max(1e-3);
        m.wag = 0.0;
        if u < 0.25 {
            // the weight of it
            m.sx = 1.12;
            m.sy = 0.86;
            m.off.1 = -2.0;
            return m;
        }
        return if u < 0.62 {
            m.leg(
                s,
                Hind::new((10.0, 14.0), (30.0, 25.0), (22.0 + 2.0 * wob, 37.0), DOWN),
            )
        } else {
            m.leg(s, Hind::new((11.0, 13.0), (40.0, 20.0), (47.0, 2.0 + 5.0 * wob), LEFT))
        };
    }
    m = idle.ears(Ears::Alert, Ears::Alert);
    m.wag = 0.0;
    let mut up = COCKED;
    // it trembles, three frames a jolt
    let j = (t * 20.0).floor() as u64;
    let (jx, jy) = (2.4 * (rnd(j, 1) - 0.5), 2.4 * (rnd(j, 2) - 0.5));
    up.paw.0 += jx;
    up.paw.1 += jy;
    if i.n >= 5 {
        // it knows by now what that leg is going to do: in with it; no, out
        let u = (t - cock) / (i.paw - cock).max(1e-3);
        let away = ss(0.12, 0.3, u) * (1.0 - ss(0.62, 0.8, u));
        let fold = Hind::new((9.0, 13.0), (30.0, 16.0), (24.0 + 3.0 * jx, 6.0 + 2.0 * jy), 2.6);
        let l = |a: (f64, f64), b: (f64, f64)| (a.0 + (b.0 - a.0) * away, a.1 + (b.1 - a.1) * away);
        up.knee = l(up.knee, fold.knee);
        up.paw = l(up.paw, fold.paw);
        if (0.1..0.7).contains(&u) {
            m = m.ears(Ears::Half, Ears::Half);
        }
    }
    m.sx = 1.06;
    m.sy = 0.94;
    m.off = (-4.0 * s, 0.0);
    if i.body == 1 {
        m.off.0 = 0.0;
        m = m.leg(-s, up);
    }
    m.leg(s, up)
}

/// On its back, all belly.
fn on_its_back(w: &World<'_>, i: &Itch, t: f64, idle: &Mutt) -> Mutt {
    let cock = i.cock.min(i.paw);
    let down = ss(i.t + 0.04, i.t + 0.24, t);
    let mut m = idle.ears(Ears::Floor, Ears::Floor);
    m.turn = PI * down * i.side;
    m.sx = 1.05;
    m.sy = 0.95;
    m.off.1 = -5.0 * down;
    m.tail = 0.1;
    m.wag = 1.6;
    m.over = [true, true];
    // how the legs go: loose while it is rubbed, up in the air, then round and round
    let done = w.st.pedals.partition_point(|p| p.0 <= t);
    let live = w.st.pedals[..done].last().filter(|p| p.0 >= i.paw - 0.01);
    let wob = |a: f64| dmath::sin(TAU * t * 4.0 + a);
    let (l, r) = if let Some(p) = live {
        let u = ss(0.0, 0.09, t - p.0);
        let one = if p.1 % 2 == 0 { u } else { 1.0 - u };
        (one, 1.0 - one)
    } else if t < cock {
        (0.2 + 0.12 * wob(0.0), 0.2 + 0.12 * wob(2.0))
    } else {
        (0.8 + 0.04 * wob(0.0), 0.7 + 0.04 * wob(1.5))
    };
    let leg = |u: f64| {
        Hind::new(
            (10.0, -6.0),
            (31.0 + 3.0 * u, -13.0 - 11.0 * u),
            (27.0 - 5.0 * u, -24.0 - 31.0 * u),
            -DOWN,
        )
    };
    m.leg(-1.0, leg(l)).leg(1.0, leg(r))
}

/// From the paw's landing until it has looked at it long enough.
fn kicked(w: &World<'_>, itch: Option<&Itch>, k: &Kick, t: f64, idle: &Mutt, wind: (f64, f64)) -> Option<Mutt> {
    let age = t - k.t;
    if k.body == 2 {
        let i = itch?;
        let over = t - k.t1;
        if over < 0.0 {
            let mut m = on_its_back(w, i, t, idle);
            // a turn of the pedals, a sixth of a turn of the ball
            let n = w.st.pedals.iter().filter(|p| p.0 >= k.t - 0.01 && p.0 <= t);
            let round: f64 = n.map(|p| ss(0.0, 0.18, t - p.0)).sum();
            m.turn = PI * i.side + round * PI / 5.0 * -i.side;
            return Some(m);
        }
        return (over < SKID).then(|| {
            let mut m = idle.ears(Ears::Over, Ears::Over);
            m.sx = 1.0 - 0.2 * (1.0 - over / SKID);
            m.sy = 1.0 + 0.2 * (1.0 - over / SKID);
            m
        });
    }
    let s = k.from_side();
    // the first of two paws goes in while the other is still up
    let other = |m: Mutt| {
        if k.half && k.body == 1 && k.foot == 0 {
            m.leg(-s, COCKED)
        } else {
            m
        }
    };
    let ix = usize::from(s > 0.0);
    if age < CONTACT {
        let mut m = idle.ears(Ears::Half, Ears::Half).blown((-8.0 * s, -4.0)).leg(s, HIT);
        (m.sx, m.sy) = (0.76, 1.2);
        m.over[ix] = true;
        return Some(other(m));
    }
    if t < k.t1 {
        let mut m = idle
            .ears(Ears::Half, Ears::Half)
            .blown(wind)
            .leg(s, Hind::new((2.0, 10.0), (24.0, 14.0), (46.0, 2.0), 0.3));
        (m.sx, m.sy) = (1.22, 0.83);
        return Some(other(m));
    }
    let past = t - k.t1;
    if k.body == 1 && k.foot == 0 {
        return Some(other(*idle));
    }
    if past < SKID {
        let mut m = idle
            .ears(Ears::Over, Ears::Over)
            .leg(s, Hind::new((4.0, 14.0), (22.0, 24.0), (28.0, 30.0), DOWN));
        let q = 1.0 - past / SKID;
        (m.sx, m.sy) = (1.0 - 0.18 * q, 1.0 + 0.16 * q);
        return Some(m);
    }
    if past < SKID + LOOK {
        // who did that?
        let wag = 2.5 * dmath::sin(TAU * t * 4.0) * ss(0.2, 0.3, past - SKID);
        let mut m = idle
            .ears(Ears::Half, Ears::Hang)
            .leg(s, Hind::new((9.0, 13.0), (42.0, 18.0), (45.0 + wag, -10.0), LEFT));
        m.off.0 = -2.0 * s;
        m.tail = 0.2;
        m.wag = 0.0;
        return Some(m);
    }
    None
}

/// How much of the dog has come out by `t`: the ears at the first bite, the tail after the second kick.
pub(super) fn grown(st: &Story, t: f64) -> Grown {
    let b = st.born();
    let tail = st
        .kicks
        .iter()
        .filter(|k| !(k.body == 1 && k.foot == 0))
        .nth(1)
        .map_or(f64::MAX, |k| k.t1 + SKID);
    let up = |t0: f64| ((t - t0) / 0.24).clamp(0.0, 1.0);
    Grown {
        ears: up(b + 0.06),
        tail: up(tail),
    }
}

/// The lumps on it at `t`.
pub(super) fn lumps(w: &World<'_>, t: f64) -> Vec<Lump> {
    let mut out: Vec<(f64, f64, Lump)> = Vec::new();
    for i in w.st.itches.iter().take_while(|i| i.t <= t) {
        if i.off.is_some_and(|o| o <= t) {
            continue;
        }
        let n = out.iter().filter(|l| l.0 == i.side).count();
        let at = [LUMP, (28.0, -6.0), (12.0, -27.0)][n.min(2)];
        let age = t - i.t;
        let mut k = super::ink::pop(((age - 0.03) / 0.16).clamp(0.0, 1.0));
        // it throbs until the paw has been there
        if !i.landed_by(t) {
            k *= 1.12 + 0.14 * (1.0 - w.phase(t));
        } else {
            k *= 0.95 + 0.6 * dmath::exp(-(t - i.paw) / 0.08);
        }
        out.push((
            i.side,
            i.t,
            Lump {
                at: (i.side * at.0, at.1),
                k,
            },
        ));
        if i.body == 2 && i.landed_by(t) {
            // all of them pop when it hits the ropes
            let left = 1.0 - ss(0.0, 0.12, t - i.slam);
            if left <= 0.0 {
                out.clear();
            } else {
                for l in &mut out {
                    l.2.k *= left;
                }
            }
        }
    }
    out.into_iter().map(|l| l.2).collect()
}
