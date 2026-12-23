//! SNAKE in the picture: the floor of the ring becomes the board of the oldest game a snake was ever in. It fills one square after
//! another on the notes of the *Mountain King*, a cube for a head, and the enemy, which has grown a stalk and a leaf, is the fruit.
//! THE LOOK: at the enemy, at its own ball, at us. Then it bites one of the two, and the board drops away.

use super::actor::{Actor, Goal, Scene, Still};
use super::board::{self, CubeLips, Grid, SIDE, Sq};
use super::body::Key;
use super::canvas::{Canvas, Pt, whole};
use super::props;
use super::show::{Game, W2};
use super::spine::{N, P2, V, even, go};
use super::stage::{Set, Shot};

/// The ring's half side (ring units).
const HALF: f64 = bf_picture::scene::A;
/// Beats until its head is a cube.
const SQUARE: f64 = 0.3;
/// Seconds its head takes from one square to the next.
const HOP: f64 = 0.1;
/// The beats of the look (from its start): at its own ball, at us, nothing.
const AT_ITSELF: f64 = 0.75;
const AT_US: f64 = 1.5;
const NOTHING: f64 = 2.0;
/// The bite; the pop; the board drops; how long that takes.
const BITES: f64 = 12.0;
const POPS: f64 = 13.0;
const DROPS: f64 = 13.3;
const FALLS: f64 = 1.1;
/// How far a head stands over the middle of its square, and how far it rises for the look (pixels).
const STANDS: f64 = 4.0;
const RISES: f64 = 16.0;

/// The middle of a square, or of a place between two (ring units).
fn place(q: &Game, (u, v): (f64, f64)) -> W2 {
    let s = 2.0 * HALF / f64::from(SIDE);
    [q.corner[0] * (2.0 - u) * s, q.corner[1] * (2.0 - v) * s]
}

fn middle(q: &Game, (u, v): Sq) -> W2 {
    place(q, (f64::from(u), f64::from(v)))
}

/// How many beats after its start the board goes.
fn drops(q: &Game, beat: f64) -> f64 {
    DROPS.min((q.end - q.t0) / beat)
}

/// How many squares are full at `t`, and how far the head is on its way into the next (0 to 1).
fn full(q: &Game, t: f64) -> (usize, f64) {
    let n = q.steps.partition_point(|&s| s <= t).max(1);
    let u = q.steps.get(n).map_or(0.0, |&s| go(t, s - HOP, s));
    (n.min(q.route.len()), u)
}

/// Where the head is (ring units).
fn head(q: &Game, t: f64) -> W2 {
    let (n, u) = full(q, t);
    let here = middle(q, q.route[n - 1]);
    if let Some((tb, foe, _)) = q.bite {
        // it is on what it bites a moment before
        let to = middle(q, if foe { q.route[q.route.len() - 1] } else { q.route[0] });
        let v = go(t, tb - HOP, tb);
        return [0, 1].map(|i| here[i] + (to[i] - here[i]) * v);
    }
    let next = q.route.get(n).map_or(here, |&s| middle(q, s));
    [0, 1].map(|i| here[i] + (next[i] - here[i]) * u)
}

/// Its body as the squares it fills, for the moment it is a snake again.
fn squares(q: &Game, still: &Still, me: P2, t: f64) -> Vec<V> {
    let (n, _) = full(q, t);
    let at = |w: W2| {
        let (x, y) = still.floor(w);
        [x, y, 8.0]
    };
    let mut p = vec![[me.0, me.1, 14.0]];
    p.extend(q.route[1..n].iter().map(|&s| at(middle(q, s))));
    p.push(at(head(q, t)));
    p
}

pub(super) fn goal(a: &mut Actor, s: &Scene<'_>, q: &Game) -> Option<Goal> {
    let x = (s.t - q.t0) / s.show.beat;
    if x < SQUARE || x >= drops(q, s.show.beat) || q.route.len() < 25 {
        let mut g = a.rests(s);
        if x > POPS {
            // it looks after what it has shot
            g.face.lid = 2;
            g.head = 0.09;
            g.late = 0.12;
        }
        return Some(g);
    }
    a.body.hidden = true;
    let line = even(&squares(q, s.still, (s.me.x, s.me.y), s.t), N);
    a.spine.p.copy_from_slice(&line);
    None
}

/// The pupils of the cube from `from` towards `to`.
fn towards(from: P2, to: P2) -> Pt {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let d = (dx * dx + dy * dy).sqrt().max(1.0);
    (whole(4.4 * dx / d), whole(3.6 * dy / d))
}

/// Puts it into the ring.
pub(super) fn dress(s: &Shot<'_>, q: &Game, set: &mut Set) {
    let beat = s.show.beat;
    let x = s.beats(q.t0);
    let gone = drops(q, beat);
    if x < 0.0 || x >= gone + FALLS || q.route.len() < 25 {
        return;
    }
    let s5 = 2.0 * HALF / f64::from(SIDE);
    let corner = |u: f64, v: f64| {
        let (x, y) = (q.corner[0] * u * s5, q.corner[1] * v * s5);
        s.floor([x, y])
    };
    let (o, u, v) = (corner(2.5, 2.5), corner(1.5, 2.5), corner(2.5, 1.5));
    let g = Grid {
        back: o,
        u: (u.0 - o.0, u.1 - o.1),
        v: (v.0 - o.0, v.1 - o.1),
    };
    let last = q.route[q.route.len() - 1];
    let (n, _) = full(q, s.t);
    let far = |a: Sq, b: Sq| f64::from((a.0 - b.0).abs() + (a.1 - b.1).abs());
    let hot = (n >= 22 && x < POPS && ((x * 4.0) as i64 % 2 == 0 || x > 9.4)).then_some(last);
    board::floor(&mut set.floor, &g, hot, |sq| {
        // it clicks in from the ball's corner, and drops from where the fruit was
        let come = (x - 0.035 * far(sq, q.route[0])) / 0.16;
        let fall = x - gone - 0.05 * far(sq, last);
        if come <= 0.0 {
            None
        } else if fall > 0.0 {
            let down = whole(150.0 * fall * fall);
            (down < 40).then_some(down)
        } else {
            Some(whole(9.0 * (1.0 - come.min(1.0))))
        }
    });
    if x < gone && x > 0.4 {
        let at = s.on_foe(0.0, -28.0);
        props::stalk(&mut set.worn, at);
    }
    if x < SQUARE || x >= gone {
        return;
    }
    let bitten = q.bite.filter(|b| s.t >= b.0);
    let wave = |t: f64| (s.t - t) / beat / 0.85;
    let key = |i: usize| match bitten {
        Some((t, true, _)) => {
            let v = wave(t) - i as f64 / 24.0;
            if (0.0..0.22).contains(&v) { Key::Lit } else { Key::Shut }
        }
        Some((t, false, _)) => {
            if wave(t) > (24 - i.min(24)) as f64 / 24.0 {
                Key::Open
            } else {
                Key::Shut
            }
        }
        None => {
            let new = q.steps.get(i).is_some_and(|&t| (0.0..0.13).contains(&(s.t - t)));
            if new { Key::Lit } else { Key::Shut }
        }
    };
    let blocks = if bitten.is_some_and(|b| b.1) { 25 } else { n };
    board::body(&mut set.floor, &g, &q.route, blocks, key);
    // (the lights go down for the look)
    let dark = q.look.map_or(0.0, |l| {
        let v = (s.t - l.0) / beat;
        let up = q.bite.map_or(1.0, |b| 1.0 - go(s.t, b.0 - HOP, b.0));
        go(v, 0.0, 0.4) * (0.6 + 0.4 * go(v, AT_US - 0.1, AT_US + 0.2)) * up * (1.0 - go(x, BITES, BITES + 0.3))
    });
    if dark > 0.0 {
        let num = whole(100.0 - 40.0 * dark) as u32;
        set.floor
            .recolour(|_, _, c| c.map(|v| (u32::from(v) * num / 100) as u8));
    }
    // ------------------------------------------------------------------ its head
    let at = s.floor(head(q, s.t));
    let mut c = Canvas::screen();
    let foot = |up: f64| (whole(at.0), whole(at.1 - up));
    let look = q.look.filter(|l| s.t >= l.0 - 0.06);
    let mut row = at.1;
    if let Some((t, _)) = look {
        let v = (s.t - t) / beat;
        let up = whole(RISES * go(v, -0.12, 0.1));
        let head_at = (at.0, at.1 - 40.0);
        let (mut lid, mut pupil, mut lips, mut tears) = (0, (0, 0), CubeLips::Line, false);
        if v < AT_ITSELF {
            lid = 1;
            pupil = towards(head_at, s.foe);
        } else if v < AT_US {
            pupil = towards(head_at, s.me);
        } else if v >= NOTHING {
            lid = 2;
            lips = CubeLips::Smirk;
        }
        if let Some((tb, foe, _)) = q.bite.filter(|b| s.t >= b.0 - HOP) {
            let w = (s.t - tb) / beat;
            row += 14.0;
            lips = if w < 0.0 { CubeLips::Open } else { CubeLips::Cheeks };
            if foe {
                (lid, pupil) = if w < 0.0 {
                    (0, (0, 2))
                } else if w < 0.5 {
                    (3, (0, 0))
                } else {
                    (0, (0, 0))
                };
                if q.pop.is_some_and(|p| s.t >= p.0) {
                    (lid, lips) = (2, CubeLips::Whistle);
                    pupil = towards(head_at, s.foe);
                }
            } else {
                // it has bitten itself
                (lid, pupil) = (0, (0, if w < 0.0 { 2 } else { 0 }));
                tears = w > 0.12;
            }
        } else if x > BITES + 0.1 {
            // there is nobody there
            (lid, lips) = (0, CubeLips::Line);
            pupil = (if (x * 3.0) as i64 % 2 == 0 { 3 } else { -3 }, 1);
        }
        board::cube_look(&mut c, foot(STANDS), lid, pupil, lips, up, tears);
    } else {
        let here = q.route[n - 1];
        let next = q.route.get(n).copied().unwrap_or(last);
        let way = (next.0 - here.0, next.1 - here.1);
        let turns = n >= 2 && {
            let was = q.route[n - 2];
            (here.0 - was.0, here.1 - was.1) != way
        };
        let since = q.steps.get(n - 1).map_or(1.0, |&t| s.t - t);
        let open = match n {
            0..=7 => 0,
            8..=15 => 1,
            _ => 1 + usize::from((s.t * 12.0) as i64 % 2 == 0),
        };
        // (a little jolt with every note)
        let jolt = 3.0 * (1.0 - since / 0.1).clamp(0.0, 1.0);
        board::cube_run(
            &mut c,
            &g,
            foot(STANDS - jolt + 3.0),
            way,
            open,
            u8::from(n < 15),
            turns || since < 0.1,
        );
    }
    set.tall = Some((row, c));
}
