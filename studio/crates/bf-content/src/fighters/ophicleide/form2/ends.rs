//! How it wins and how it loses (the times are in [`super::super::ending`]). It wins: a silver cup drops in front of it; it looks
//! left and right and at us, swallows it whole, and the lump with its two handles goes down its body and stops at the ball; one
//! hiccup. It loses: it rears up with all its keys open and flops on its back, just as when it played dead. Everybody waits for the
//! eye. It stays shut.

use bf_core::dmath::{self as dm, PI};
use bf_picture::config::ease;
use bf_picture::ring::PictureCtx;

use super::super::ending::{self, lost, won};
use super::actor::{Actor, CALM, Face, Goal, Scene, Still};
use super::canvas::{Canvas, whole};
use super::head::{Head, Jaw, Lips, Pose};
use super::props;
use super::show::W2;
use super::spine::{Ball, P2, V, go, risen, round};

/// Where the cup stands, from the middle of its ball.
const CUP: P2 = (90.0, 46.0);
/// Where its ball lies when it has lost: this far to the side of the ring's middle and in front of it (ring units along the
/// picture), so that the winner, who comes to the middle, is behind it.
const LOST: (f64, f64) = (2.35, 0.62);
/// Beats until its ball has come to rest there.
const THROWN: f64 = 0.9;
const S: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// To which side its ball goes when it has lost: the one it is on.
fn side(p: &PictureCtx, k: usize) -> f64 {
    let q = p.p_ko[k];
    if q[0] - q[1] >= 0.0 { 1.0 } else { -1.0 }
}

/// Where the ball of `kk` is: in the fight, and after it. (`k` is the snake's.)
pub(super) fn ball(p: &PictureCtx, _still: &Still, k: usize, kk: usize, t: f64) -> W2 {
    let g = &p.show.grid;
    if t < p.t_hs {
        return p.run.p(p.sim_i(t.min(p.t_ko)), kk);
    }
    let from = p.p_ko[kk];
    let gl = ease((t - g.t_glide) / (g.t_rev - g.t_glide));
    let to = if kk == p.win {
        [0.0, 0.0]
    } else if kk == k {
        let (a, b) = (side(p, k) * LOST.0, LOST.1);
        [(a + b) * S, (b - a) * S]
    } else {
        from
    };
    let u = if kk == p.win {
        ease((t - p.t_hs) / 1.8)
    } else {
        let v = ending::loss(&p.show).beats(t) / THROWN;
        let v = 1.0 - v.clamp(0.0, 1.0);
        1.0 - v * v
    };
    let c = p.corner0[kk];
    std::array::from_fn(|i| {
        let q = from[i] + (to[i] - from[i]) * u;
        q + (c[i] - q) * gl
    })
}

/// How high its ball is: thrown back when it has lost, hopping with its hiccup when it has won (ring units).
pub(super) fn hop(p: &PictureCtx, k: usize, t: f64) -> f64 {
    if k == p.win {
        let v = (ending::win(&p.show).beats(t) - won::HICCUP) / 0.4;
        0.32 * dm::sin(PI * v.clamp(0.0, 1.0))
    } else {
        let v = ending::loss(&p.show).beats(t) / THROWN;
        0.8 * dm::sin(PI * v.clamp(0.0, 1.0))
    }
}

/// How dark its ball is when it has lost: 0 not at all, 1 out.
pub(super) fn dark(p: &PictureCtx, t: f64) -> f64 {
    let v = ending::loss(&p.show).beats(t);
    go(v, lost::LAST, lost::DARK) * (1.0 - go(t, p.show.grid.t_glide, p.show.grid.t_glide + 0.3))
}

/// How the snake is after the K.O.
pub(super) fn goal(a: &mut Actor, p: &PictureCtx, k: usize, s: &Scene<'_>) -> Option<Goal> {
    if s.t >= p.show.grid.t_glide {
        return Some(a.rests(s));
    }
    Some(if k == p.win { wins(a, p, s) } else { loses(a, p, k, s) })
}

fn wins(a: &mut Actor, p: &PictureCtx, s: &Scene<'_>) -> Goal {
    let v = ending::win(&p.show).beats(s.t);
    a.turn = if v < -1.2 { a.turn } else { -1.0 };
    let us = |lid, lips| Face { lid, lips, ..CALM };
    let (mut pose, mut face) = (Pose::AT_US, us(2, Lips::Line));
    // its neck, and the place the head comes down to
    let mut at: P2 = (46.0, -74.0);
    let mut head = 0.05;
    if v < won::CUP - 0.05 {
        // it has done nothing
        face = Face {
            lid: 2,
            pupil: (0, -1),
            lips: Lips::Whistle,
            ..CALM
        };
        if v < -0.4 {
            return a.coils(s, pose, (0.0, 0.0), face);
        }
    } else if v < won::LOOKS[0] {
        pose = Pose::facing(0.25 * PI);
        face = us(0, Lips::Line);
    } else if v < won::LOOKS[1] {
        pose = Pose::LEFT;
        face = us(1, Lips::Line);
    } else if v < won::LOOKS[2] {
        pose = Pose::RIGHT;
        face = us(1, Lips::Line);
    } else if v < won::GULPS - 0.3 {
        face = us(1, Lips::Line);
    } else if v < won::GULPS + 0.42 {
        // up over it, and down
        pose = Pose::DOWN;
        let down = go(v, won::GULPS - 0.06, won::GULPS + 0.16);
        at = (CUP.0 + 12.0, -40.0 + 34.0 * down);
        face = Face {
            jaw: Jaw::Gaping,
            lid: 0,
            ..CALM
        };
        head = 0.03;
    } else if v < won::LUMP {
        at = (56.0, -70.0);
        face = us(0, Lips::Cheeks);
    } else if v < won::NOTHING_AGAIN {
        face = us(3, Lips::Smile);
        let u = (v - won::LUMP) / (won::STOPS - won::LUMP);
        a.body.cup = Some(u.clamp(0.0, 1.0));
        for i in 0..won::KEYS {
            if (0.0..0.7).contains(&(v - won::key(i))) {
                a.body.open |= 1 << (won::KEYS - 1 - i);
            }
        }
    } else if v < won::OVER {
        a.body.cup = Some(1.0);
        face = us(1, Lips::Line);
        if v >= won::HICCUP {
            face.lid = 0;
            face.jaw = if v < won::HICCUP + 0.15 { Jaw::Open } else { Jaw::Shut };
            a.body.open = u32::MAX;
        }
    } else {
        a.body.cup = Some(1.0);
        let still = v > won::ENDS;
        face = Face {
            lid: if v < won::OVER + 0.5 { 0 } else { 2 },
            pupil: if still { (0, 0) } else { (0, 1) },
            lips: if still { Lips::Smile } else { Lips::Line },
            tongue: still && (s.t * 1.3).rem_euclid(1.0) < 0.12,
            ..CALM
        };
        pose = Pose::AT_US;
    }
    // (up on the right of its ball, and so it comes over from the right)
    pose.mirror |= pose.view == Pose::AT_US.view;
    let mut c: Vec<P2> = vec![(47.0, -8.0)];
    let n = pose.neck();
    if pose == Pose::DOWN {
        c.extend([
            (46.0, -34.0),
            (62.0, -66.0 + 0.3 * (at.1 + 40.0)),
            (86.0, -72.0 + 0.6 * (at.1 + 40.0)),
        ]);
    } else if n.1 < -0.8 {
        // in an arch over its own head
        c.push((58.0, -34.0));
        c.extend([(27.0, 2.0), (28.0, -22.0), (17.0, -34.0), (6.0, -26.0)].map(|(x, y)| (at.0 + x, at.1 + y)));
    } else {
        c.push((58.0, -34.0));
        c.push((at.0 + n.0 * 26.0, at.1 + n.1 * 26.0));
    }
    c.push((at.0 + n.0 * 10.0, at.1 + n.1 * 10.0));
    c.push(at);
    Goal {
        path: risen(&s.me, &c, s.long, -1.0),
        pose,
        face,
        late: 0.06,
        head,
    }
}

fn loses(a: &mut Actor, p: &PictureCtx, k: usize, s: &Scene<'_>) -> Goal {
    let v = ending::loss(&p.show).beats(s.t);
    let to = -side(p, k);
    a.turn = to;
    if v < lost::FLOPS {
        // up it goes, every key open
        a.body.open = u32::MAX;
        let sway = 7.0 * dm::sin(5.0 * v);
        let face = Face {
            lid: 0,
            terror: true,
            jaw: Jaw::Gaping,
            ..CALM
        };
        let j = s.me.over(sway, -98.0);
        return Goal {
            path: super::spine::coiled(&s.me, j, Pose::AT_US.neck(), s.long, to),
            pose: Pose::AT_US,
            face,
            late: 0.06,
            head: 0.05,
        };
    }
    a.body.belly = true;
    if (lost::LIFTS..lost::SHUTS).contains(&v) {
        a.body.open = 1 << (a.body.keys / 2);
    }
    let h = Head::dead(3);
    Goal {
        path: sprawled(&s.me, s.long, to),
        pose: Pose {
            mirror: to < 0.0,
            ..h.pose
        },
        face: Face {
            lid: 3,
            tongue: true,
            jaw: h.jaw,
            lips: h.lips,
            ..CALM
        },
        late: 0.06,
        head: 0.05,
    }
}

/// On its back all along the front of the ring, `total` px of it, away from the ball to the side `to`.
fn sprawled(b: &Ball, total: f64, to: f64) -> Vec<V> {
    let line = |k: f64| {
        let c: Vec<V> = [
            (6.0, 27.0, 0.0),
            (14.0, 40.0, 0.2),
            (38.0, 48.0, 1.0),
            (54.0, 34.0, -1.0),
            (78.0, 46.0, 1.0),
            (96.0, 58.0, -1.0),
            (118.0, 48.0, 1.0),
            (134.0, 40.0, -0.3),
            (148.0, 38.0, 0.0),
        ]
        .iter()
        .map(|&(x, y, w)| [b.x + to * x, b.y - 19.0 + y + w * k, 0.0])
        .collect();
        round(&c)
    };
    let (mut lo, mut hi) = (0.0, 22.0);
    for _ in 0..8 {
        let k = 0.5 * (lo + hi);
        if super::spine::long(&line(k)) < total {
            lo = k;
        } else {
            hi = k;
        }
    }
    line(lo)
}

/// The cup: it drops, bounces once, and stands there until it is swallowed. `mid` is the middle of its ball.
pub(super) fn cup(c: &mut Canvas, p: &PictureCtx, mid: P2, t: f64) {
    let v = ending::win(&p.show).beats(t);
    if !(won::CUP - 0.5..won::GULPS + 0.2).contains(&v) {
        return;
    }
    let up = if v < won::CUP {
        let u = (won::CUP - v) / 0.5;
        260.0 * (1.0 - (1.0 - u) * (1.0 - u))
    } else {
        let u = ((v - won::CUP) / 0.35).clamp(0.0, 1.0);
        36.0 * u * (1.0 - u)
    };
    let (x, y) = (mid.0 + CUP.0, mid.1 + CUP.1);
    for j in -6..=6_i32 {
        for i in -20..=20_i32 {
            if i * i * 36 + j * j * 400 <= 36 * 400 {
                c.dim(whole(x) + i + 4, whole(y) + j, 58, 100);
            }
        }
    }
    props::cup(c, (whole(x), whole(y - up)));
}
