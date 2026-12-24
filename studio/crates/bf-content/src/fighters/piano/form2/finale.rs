//! What happens after the K.O.: the four ways its last note gets played (`../ending.rs` has the times; every number of beats
//! here is counted from the A, so it is less than 0 before it).
//!
//! It won without ever having played it: a cat goes over its keys and does. It won and has played it before: the red key,
//! that has been in the air since then, comes down on its lid. It lost without having dared: its beaten ball rolls down the
//! row, and now it dares. It lost and has played it before: the red key comes down on the winner's head.

use bf_core::dmath;
use bf_picture::camera::Cam;
use bf_picture::img::Img;

use super::super::ending::{Kind, POP, PUFF};
use super::super::keys;
use super::board::*;
use super::body::{Flame, Look, Mouth, eye};
use super::boom;
use super::cat::{Pose, cat};
use super::read::Data;
use super::rows::{A, THICK, red_at, sole};

/// The row somebody goes down in the end, on the way from its far end to the red key.
pub(super) const ROW: usize = 0;
/// Where it stands while the cat is about, and where it plays its eight notes.
const BOWS: W2 = [0.55, 0.55];
/// Seconds its beaten ball flies to the far end of the row.
const FLIES: f64 = 0.62;
/// Beats the cat needs from the front row to the keys, and to get up beside the red key.
const DROPS: f64 = 0.9;
const CLIMBS: f64 = 0.6;

/// One moment after the K.O.
pub(super) struct Tail<'a> {
    pub(super) d: &'a Data,
    pub(super) cam: &'a Cam,
    /// The video's own clock.
    pub(super) t: f64,
    /// Beats from the A.
    pub(super) b: f64,
    /// How far everybody is on the way home (0 to 1).
    pub(super) home: f64,
    /// The middle of its ball; the winner's when it is not itself.
    pub(super) c: P2,
    pub(super) foe: P2,
}

/// Where its ball is, how high, how far it is turned.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ball {
    pub(super) q: W2,
    pub(super) up: f64,
    /// Degrees.
    pub(super) turn: f64,
}

/// Where a key's ball lies: on the free end of the key.
fn on(s: f64) -> W2 {
    keys::place(A, ROW, s, 0.55)
}

/// Its beaten ball at `t`: thrown to the far end of the row, and slowly down it.
pub(super) fn beaten(d: &Data, from: W2, t: f64) -> Ball {
    let e = &d.ending;
    let way = e.way();
    let first = way.first().map_or(5.5, |n| keys::along(n.1));
    let u = ((t - e.hs) / FLIES).clamp(0.0, 1.0);
    let far = on(first);
    if u < 1.0 {
        let q = lerp2((from[0], from[1]), (far[0], far[1]), u);
        return Ball {
            q: [q.0, q.1],
            up: lerp(0.3, THICK, u) + 1.7 * 4.0 * u * (1.0 - u),
            turn: -60.0 * (first - 0.5) - 360.0 * (1.0 - u),
        };
    }
    let b = e.b(t);
    let i = way.partition_point(|n| n.0 <= b);
    let (s, rocks) = match (i.checked_sub(1).map(|i| way[i]), way.get(i)) {
        (Some(p), Some(n)) => {
            // it sets off late, and arrives on the beat
            let go = (n.0 - 1.1).max(p.0 + 0.15);
            let u = ((b - go) / (n.0 - go)).clamp(0.0, 1.0);
            let s = lerp(keys::along(p.1), keys::along(n.1), u * u * (3.0 - 2.0 * u));
            (s, 7.0 * dmath::sin(7.0 * (b - p.0)) * dmath::exp(-(b - p.0) / 0.7))
        }
        (Some(p), None) => (
            keys::along(p.1),
            5.0 * dmath::sin(7.0 * (b - p.0)) * dmath::exp(-(b - p.0) / 0.5),
        ),
        (None, _) => (
            first,
            9.0 * dmath::sin(8.0 * (t - e.hs - FLIES)) * dmath::exp(-(t - e.hs - FLIES) / 0.3),
        ),
    };
    Ball {
        q: on(s),
        up: THICK,
        // it lies upright again on the last key
        turn: -60.0 * (s - 0.5) + rocks,
    }
}

/// Where it goes after its win, before it goes home: how far from the middle of the ring.
pub(super) fn goes(d: &Data, t: f64) -> W2 {
    let e = &d.ending;
    if e.kind == Kind::Falls {
        // to its keys
        let to = keys::place(A, ROW, 3.1, 2.75);
        let u = ss(
            e.hs + 0.5,
            (e.hs + 1.9).min(e.at(e.way().first().map_or(-4.0, |n| n.0))),
            t,
        );
        return [to[0] * u, to[1] * u];
    }
    let u = ss(e.hs + 0.3, e.hs + 1.5, t);
    // and one long step on tiptoe toward the cat
    let b = e.b(t);
    let step = ss(-6.6, -5.7, b);
    [BOWS[0] * u - 0.55 * step, BOWS[1] * u - 0.1 * step]
}

/// Where the cat is, and what it does; and which way it looks.
fn guest(n: &Tail<'_>) -> Option<(P2, Pose, bool)> {
    let e = &n.d.ending;
    let way = e.way();
    let first = way.first()?;
    let red = red_at(n.cam);
    let foot = |key: i64| sole(n.cam, ROW, key);
    let seat = (red.0 - 27.0, red.1 + 21.0);
    let b = n.b;
    if b < first.0 - DROPS {
        return None;
    }
    if b < first.0 {
        // down out of the front row
        let u = (b - first.0 + DROPS) / DROPS;
        let to = foot(first.1);
        let from = (to.0 - 34.0, to.1 - 96.0);
        let p = lerp2(from, to, u);
        return Some(((p.0, p.1 - 46.0 * 4.0 * u * (1.0 - u) + 0.0), Pose::Walk(0), false));
    }
    let wash = -9.0;
    if b >= -2.0 + 0.45 {
        let up = ss(-1.55, -1.55 + CLIMBS * 0.7, b);
        if up < 1.0 {
            let p = lerp2(foot(keys::B), seat, up);
            return Some(((p.0, p.1 - 12.0 * 4.0 * up * (1.0 - up)), Pose::Walk(1), false));
        }
        // twenty pixels over it, twelve, five
        let over = match b {
            b if b < -0.95 => 20.0,
            b if b < -0.45 => 12.0,
            b if b < -0.06 => 5.0,
            _ => -4.0,
        };
        return Some(match b {
            b if b < 1.9 => (seat, Pose::Paw(over, b > -0.95 && b < 1.4), false),
            // it looks at the paw, and licks it
            b if b < 2.9 => (seat, Pose::Wash((b * 4.0).rem_euclid(2.0) < 1.0), false),
            b if b < 3.6 => {
                let u = (b - 2.9) / 0.7;
                let p = lerp2(seat, (red.0, red.1 + 20.0), u);
                (p, Pose::Walk((b * 6.0) as usize), u > 0.6)
            }
            // it is warm there
            _ => ((red.0, red.1 + 22.0), Pose::Sleep, true),
        });
    }
    let i = way.partition_point(|n| n.0 <= b);
    let p = way[i.max(1) - 1];
    let Some(q) = way.get(i) else {
        return Some((foot(keys::B), Pose::Sit, false));
    };
    if q.0 - p.0 > 1.6 {
        // it sits down, and washes itself, and has all the time in the world
        let since = b - p.0;
        let left = q.0 - b;
        return Some(if left < 0.7 {
            let u = 1.0 - left / 0.7;
            (
                lerp2(foot(p.1), foot(q.1), u),
                Pose::Walk((b * 8.0).rem_euclid(4.0) as usize),
                false,
            )
        } else if since < 0.8 || left < 1.4 || (b - wash - 2.4).abs() < 0.6 {
            (foot(p.1), Pose::Sit, false)
        } else {
            (foot(p.1), Pose::Wash((b * 2.0).rem_euclid(2.0) < 1.0), false)
        });
    }
    // a paw a beat
    let u = ((b - p.0) / (q.0 - p.0)).clamp(0.0, 1.0);
    let go = ss(0.25, 1.0, u);
    let pose = if go > 0.0 {
        Pose::Walk((u * 5.0) as usize)
    } else {
        Pose::Walk(1)
    };
    Some((lerp2(foot(p.1), foot(q.1), go), pose, false))
}

/// Draws the cat of this ending at full light.
pub(super) fn cat_board(n: &Tail<'_>) -> Option<Board> {
    if n.d.ending.kind != Kind::Cat {
        return None;
    }
    guest(n).map(|(p, pose, flip)| cat(p, pose, flip))
}

/// Whether the cat has left the front row at `b`.
pub(super) fn cat_gone(d: &Data, b: f64) -> bool {
    d.ending.kind == Kind::Cat && d.ending.way().first().is_some_and(|n| b >= n.0 - DROPS)
}

/// The red key on its way down again, on whoever's head: where its middle is, how it is turned.
fn falls(n: &Tail<'_>, head: P2) -> Option<(P2, f64)> {
    let u = (n.b + 0.75) / 0.75;
    if u < 0.0 {
        return None;
    }
    if u < 1.0 {
        return Some(((head.0, lerp(-60.0, head.1, u * u)), 0.0));
    }
    let shakes = 7.0 * dmath::sin(16.0 * n.b) * dmath::exp(-n.b / 0.35);
    Some((head, shakes))
}

/// The red key and its last stick, and what it does to the winner.
pub(super) fn red_again(n: &Tail<'_>) -> Board {
    let won = n.d.ending.kind == Kind::Falls;
    let c = if won { n.c } else { n.foe };
    let head = if won {
        (c.0 + 1.0, c.1 - 58.0)
    } else {
        (c.0, c.1 - 44.0)
    };
    let mut b = Board::all_over();
    if !won && n.b >= POP {
        let s = (n.b - POP) * n.d.beat;
        if s < 0.034 {
            b.poly(&star(head, 62.0, 30.0, 11, 0.2), WHITE);
            b.outline2(INK);
        } else if s < 0.2 {
            boom::billow(&mut b, head, 38.0 + 60.0 * s, 9, boom::FIRE, 0.4 + s);
        } else if s < 0.6 {
            let u = (s - 0.2) / 0.4;
            boom::billow(
                &mut b,
                (head.0, head.1 - 16.0 * u),
                46.0 * (1.0 - 0.6 * u),
                8,
                boom::PUFF,
                0.4 + s,
            );
        }
        return b;
    }
    let Some((p, deg)) = falls(n, head) else {
        return b;
    };
    // two pixels of fuse a beat; the winner's burns as fast as it has to
    let left = if won {
        (12.0 - 2.0 * n.b.max(0.0)).max(1.0)
    } else {
        12.0 * (1.0 - n.b.max(0.0) / POP)
    };
    boom::loose_key(&mut b, p, deg, Some((left, n.t)));
    if (0.0..0.22).contains(&n.b) {
        let c = (p.0, p.1 + 20.0);
        let mut s = b.sub();
        s.poly(&star(c, 34.0, 18.0, 9, 0.2), WHITE);
        s.outline(INK);
        s.poly(&star(c, 24.0, 14.0, 9, 0.2), [255, 214, 84]);
        b.stamp(&s);
    }
    b
}

/// The teeth it loses as it is beaten.
pub(super) fn teeth(arr: &mut Img<f32>, d: &Data, at: P2, t: f64) {
    let s = t - d.ending.hs;
    if !(0.0..1.4).contains(&s) {
        return;
    }
    let mut b = Board::all_over();
    for i in 0..12 {
        let a = 0.55 * f64::from(i) + 0.3;
        let v = 120.0 + 34.0 * f64::from(i * 7 % 5);
        let c = (
            at.0 + v * dmath::cos(a) * s,
            at.1 - 20.0 - (150.0 + 20.0 * f64::from(i * 3 % 4)) * s + 420.0 * s * s,
        );
        if c.1 < at.1 + 70.0 {
            boom::bit(
                &mut b,
                c,
                300.0 * s + 47.0 * f64::from(i),
                [1, 1, 2][i as usize % 3],
                0.62,
            );
        }
    }
    b.lay(arr);
}

/// How it looks.
pub(super) fn look(n: &Tail<'_>, was: Look) -> Look {
    match n.d.ending.kind {
        Kind::Cat => bows(n, was),
        Kind::Falls => plays(n, was),
        Kind::Dares | Kind::Hits => lies(n),
    }
}

fn toward(n: &Tail<'_>, p: P2) -> (i32, f64) {
    let dx = p.0 - n.c.0;
    (
        if dx.abs() < 14.0 { 0 } else { dx.signum() as i32 },
        (dx / 22.0).clamp(-4.0, 4.0),
    )
}

/// Seconds since the K.O. let go; it laughs with its lid.
fn laughs(n: &Tail<'_>, s: &mut Look) -> bool {
    let since = n.t - n.d.ending.hs;
    if since > 1.25 {
        return false;
    }
    let flap = hill(0.0, 1.0, (since * 4.0).fract());
    s.eyes = [eye(if since < 0.35 { Flame::Wide } else { Flame::Tall }, 0.0, 0); 2];
    s.bend = 18.0;
    s.wide = 38.0;
    s.lid_lift = 9.0 * flap;
    s.lid_tilt = 5.0 * flap;
    true
}

/// The cat: it has won, it is so proud, and it does not see what is behind it.
fn bows(n: &Tail<'_>, was: Look) -> Look {
    let e = &n.d.ending;
    let mut s = was;
    if laughs(n, &mut s) {
        return s;
    }
    let first = e.way().first().map_or(-2.0, |n| n.0);
    let (b, guest) = (n.b, guest(n).map(|g| g.0));
    let (look, lean) = guest.map_or((0, 0.0), |p| toward(n, p));
    if b >= 0.0 {
        // that was the last note of its piece. Its candles are out; then, slowly, they burn higher than ever
        let open = ss(0.9, 1.1, b);
        s.shut = 2.0 * (1.0 - open);
        s.bend = lerp(2.0, 17.0, ss(1.8, 3.0, b));
        s.eyes = if b < 1.7 {
            [eye(Flame::Pin, lean, look); 2]
        } else {
            [eye(Flame::Tall, lean, look); 2]
        };
        s.lid_lift = 8.0 * hill(0.95, 1.4, b);
        return s;
    }
    let red = red_at(n.cam);
    if b >= -2.0 {
        s.eyes = [eye(Flame::Wide, lean, look); 2];
        s.bend = -4.0;
        s.mouth = Mouth::Lip;
        // no, no, no
        let no = ss(-1.9, -1.6, b) * (1.0 - ss(-0.6, -0.5, b));
        s.lid_tilt = 13.0 * no * dmath::sin(dmath::TAU * 1.6 * b);
        s.tilt = 0.4 * s.lid_tilt;
        if b > -0.5 {
            s.shut = 2.0 * ss(-0.5, -0.35, b);
            s.lid_tilt = if (60.0 * n.t).floor() as i64 % 2 == 0 {
                1.4
            } else {
                -1.4
            };
        }
        return s;
    }
    // the bow: down with the lid, over both flames; and there it stays
    let down = ss(e.hs + 1.4, e.hs + 1.8, n.t);
    let up = ss(-8.6, -8.2, b).max(if first > -8.0 { ss(-4.0, -3.6, b) } else { 0.0 });
    s.shut = 2.0 * down * (1.0 - up);
    s.tilt = 10.0 * down * (1.0 - up);
    s.lid_tilt = 4.0 * down * (1.0 - up);
    if b >= first && up < 0.5 {
        // somebody plays its piano: only the light in the slit goes there
        s.slit = Some(((guest.map_or(red.0, |p| p.0) - n.c.0) / 60.0).clamp(-1.0, 1.0));
    }
    if up >= 0.5 {
        s.mouth = Mouth::Lip;
        s.eyes = [eye(Flame::Wide, lean, look); 2];
        s.bend = 0.0;
        // grandmother's footsteps: one long step on tiptoe; and as the cat looks up, nothing, it looks at the ceiling
        if (-6.8..-5.7).contains(&b) {
            let u = (b + 6.8) / 1.1;
            s.feet[0] = (
                (-11.0 - 22.0 * hill(0.0, 1.0, u), 47.0 - 14.0 * hill(0.0, 1.0, u)),
                30.0,
            );
            s.eyes = [eye(Flame::Slit, lean, look); 2];
            s.bend = 12.0;
        } else if (-5.7..-3.9).contains(&b) {
            s.feet[0] = ((-24.0, 32.0), 34.0);
            s.eyes = [eye(Flame::Tall, 4.0 * dmath::cos(dmath::TAU * 0.8 * b), 1); 2];
            s.bend = 15.0;
        }
    }
    s
}

/// It plays the eight notes once more, black and calm, and waits for the last one.
fn plays(n: &Tail<'_>, was: Look) -> Look {
    let e = &n.d.ending;
    let mut s = was;
    if laughs(n, &mut s) {
        return s;
    }
    let way = e.way();
    let b = n.b;
    let first = way.first().map_or(-4.0, |n| n.0);
    let red = red_at(n.cam);
    if b < first - 1.0 || n.home > 0.4 {
        return s;
    }
    s.mouth = Mouth::Lip;
    s.bend = 15.0;
    s.eyes = [eye(Flame::Slit, 0.0, 0); 2];
    let foot = |p: P2, deg: f64, up: f64| -> (P2, f64) {
        let (x, y) = (p.0 - n.c.0, p.1 - n.c.1 - 6.0 - up);
        let far = (x * x + y * y).sqrt();
        let k = (118.0 / far.max(1.0)).min(1.0);
        ((x * k, y * k), deg)
    };
    // the near foot (to the red key) has D#, B and C
    let inn = |key: i64| matches!(key, keys::DS | keys::B | keys::C);
    for f in 0..2 {
        let own = |m: &&(f64, i64)| inn(m.1) == (f == 1);
        let last = way.iter().rfind(|m| m.0 <= b && own(m));
        let next = way.iter().find(|m| m.0 > b && own(m));
        let deg = if f == 0 { 12.0 } else { -12.0 };
        let at = |k: i64| sole(n.cam, ROW, k);
        s.feet[f] = match (last, next) {
            (None, Some(m)) => foot(at(m.1), deg, 14.0 * (1.0 - ss(m.0 - 0.4, m.0, b))),
            (Some(m), None) => foot(at(m.1), deg, 8.0 * ss(m.0 + 0.5, m.0 + 0.8, b)),
            (Some(m), Some(q)) => {
                let u = ss(q.0 - 0.45, q.0, b);
                foot(
                    lerp2(at(m.1), at(q.1), u),
                    deg,
                    9.0 * ss(m.0 + 0.4, m.0 + 0.6, b) * (1.0 - u),
                )
            }
            (None, None) => s.feet[f],
        };
    }
    s.tilt = 5.0 * dmath::sin(0.5 * dmath::PI * b);
    s.lid_tilt = -4.0 * dmath::sin(0.5 * dmath::PI * (b - 0.4));
    if b > PUFF - 0.6 && b < 0.0 {
        // a foot on the stump: a puff, and no note. It is burnt out
        let y = 34.0 * hill(PUFF - 0.6, PUFF, b);
        s.feet[1] = foot((red.0 - 2.0, red.1 + 14.0 - y), 14.0, 0.0);
        s.tilt = -8.0;
        s.eyes = [eye(Flame::Tall, 3.0, 1); 2];
        s.bend = 4.0;
    }
    if b > -1.4 && b < 0.0 {
        // what is that shadow? Both flames go up
        s.eyes = [eye(Flame::Wide, 0.0, 0); 2];
        s.bend = -5.0;
        s.tilt = 0.0;
        s.lid_tilt = 0.0;
        s.feet = [((-12.0, 47.0), 8.0), ((12.0, 47.0), -8.0)];
    }
    if b > -0.2 {
        s.shut = ss(-0.2, 0.0, b);
        s.lid_lift = 0.0;
        s.tilt = 0.0;
        s.feet = [((-12.0, 47.0), 8.0), ((12.0, 47.0), -8.0)];
        s.arms = [
            (-4.0, 5.0 * dmath::exp(-b.max(0.0) / 0.3)),
            (4.0, 5.0 * dmath::exp(-b.max(0.0) / 0.3)),
        ];
        // between its two candles there is a third one now, and both of them look at it
        s.eyes = [eye(Flame::Wide, 3.0, 1), eye(Flame::Wide, -3.0, -1)];
        s.bend = if b < 0.6 { -3.0 } else { 15.0 };
        s.zig = 2.0 * dmath::exp(-b.max(0.0) / 0.4);
        s.mouth = if b < 0.6 { Mouth::Lip } else { Mouth::Grin };
    }
    s
}

/// Beaten: it lies in its lid, rolls down its own keys, and there is one light left in it.
fn lies(n: &Tail<'_>) -> Look {
    let e = &n.d.ending;
    let b = n.b;
    let dares = e.kind == Kind::Dares;
    let ball = beaten(n.d, [0.0; 2], n.t.max(e.hs + FLIES + 0.01));
    // (the fight's bang, or its own at last: this clock is the video's, not the fight's)
    let sooty = e.kind == Kind::Hits || dares && b >= 0.2;
    let mut s = Look {
        tilt: if n.t < e.hs + FLIES {
            -720.0 * (n.t - e.hs) / FLIES
        } else {
            ball.turn
        },
        shut: 1.75,
        eyes: [eye(Flame::Gone, 0.0, 0); 2],
        wax: 3.0,
        mouth: Mouth::Lip,
        bend: -4.0,
        wide: 24.0,
        chip: true,
        soot: f64::from(u8::from(sooty)),
        ..Look::default()
    };
    s.feet = [-1.0, 1.0].map(|side| (turn((side * 10.0, 34.0), s.tilt, (0.0, 0.0)), s.tilt - side * 14.0));
    let red = red_at(n.cam);
    if n.t < e.hs + FLIES {
        s.eyes = [eye(Flame::Out, 0.0, 0); 2];
        s.shut = 1.0;
        return s;
    }
    let lit = -4.0;
    if b < lit {
        return s;
    }
    let (kind, lean, look) = match b {
        b if b < -3.0 => (Flame::Pin, toward(n, red).1, toward(n, red).0),
        b if b < -2.0 => (Flame::Pin, toward(n, n.foe).1, toward(n, n.foe).0),
        b if b < -1.0 => (Flame::Tall, toward(n, red).1, toward(n, red).0),
        // at you
        _ => (Flame::Tall, 0.0, 0),
    };
    s.shut = 0.9;
    s.size = 0.8;
    // the flame nearer the red key
    s.eyes[1] = eye(kind, lean, look);
    if (-1.2..0.0).contains(&b) {
        // three keys of a grin
        s.mouth = Mouth::Grin;
        s.bend = 13.0;
        s.gaps = [2, 9];
    }
    if dares {
        let reach = |up: f64| ((red.0 - 2.0 - n.c.0, red.1 + 4.0 - up - n.c.1), 20.0);
        if (-0.55..0.6).contains(&b) {
            // it leans over. It never dared; now it does
            s.tilt += 14.0 * ss(-0.55, -0.2, b);
            s.feet[1] = reach(16.0 * (1.0 - ss(-0.14, 0.0, b)));
        }
    } else if b >= -2.0 {
        // only the hole is left: it looks in, and looks up
        s.tilt += if b < -1.0 { 14.0 } else { 0.0 };
        s.eyes[1] = if b < -1.0 {
            eye(Flame::Pin, 3.0, 1)
        } else {
            eye(Flame::Wide, 0.0, 0)
        };
        s.mouth = Mouth::Lip;
        if b > 0.1 {
            let (look, lean) = toward(n, n.foe);
            s.eyes[1] = eye(Flame::Tall, lean, look);
            s.mouth = Mouth::Grin;
            s.bend = 15.0;
        }
    }
    if b >= 0.0 {
        s.gaps = [4, 8];
        s.mouth = Mouth::Grin;
        if dares {
            s.eyes[1] = eye(if b < 1.0 { Flame::Out } else { Flame::Tall }, 0.0, 0);
            s.bend = 15.0;
        }
        // its lid laughs
        let laugh = hill(0.0, 1.0, (2.0 * b).fract());
        if (1.6..3.6).contains(&b) {
            s.lid_lift = 7.0 * laugh;
            s.lid_tilt = 5.0 * laugh;
        }
        if (3.6..4.4).contains(&b) {
            // poff
            s.eyes[1] = eye(Flame::Out, 0.0, 0);
        }
    }
    if n.home > 0.0 {
        // and for the next fight it is all there again
        s.tilt *= 1.0 - n.home;
        if b > 4.4 {
            s.shut = 0.9 * (1.0 - ss(4.4, 4.7, b));
            s.eyes = [eye(Flame::Tall, 0.0, 0); 2];
            s.size = 1.0;
            s.bend = 13.0;
            s.wax = lerp(3.0, 12.0, ss(4.4, 5.6, b));
        }
        let stand = Look::default().feet;
        for (f, g) in s.feet.iter_mut().zip(stand) {
            *f = (lerp2(f.0, g.0, n.home), lerp(f.1, g.1, n.home));
        }
    }
    s
}
