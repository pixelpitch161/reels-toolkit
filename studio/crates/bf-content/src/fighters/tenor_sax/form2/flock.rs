//! The goose's flock and its children: the necks that rise behind the ropes, whole geese running, the goslings, and a
//! loose feather.

use bf_core::dmath;

use super::goose::{Foot, Head, Neck, Wing, petal, tail, webbed};
use super::ink::{Ink, P2, add, dir, flat, hull, len, lerp, mul, rod, shape, smooth, sub, turned};
use crate::fighters::sarrusophone::canvas::{Canvas, Rgb};

/// The face of a goose behind the ropes, as in [`super::goose::Pose`]: how far its beak is open, its eyes are shut, and
/// how grim its brow is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Face {
    pub gape: f64,
    pub blink: f64,
    pub brow: f64,
}

/// A goose behind the ropes: neck and head only. The neck comes out of `base` and the skull's middle is at `head`;
/// `gaze` and `front` as in [`super::goose::Pose`]. The base has a flat end: whatever stands in front hides it.
pub(super) fn neck_only(cv: &mut Canvas, base: P2, head: P2, gaze: f64, front: f64, s: f64, face: Face) {
    let ink = Ink::new(0.0);
    let h = Head::new(head, gaze, front, s);
    let lean = dmath::cos(gaze) * (1.0 - front.clamp(0.0, 1.0));
    let n = Neck::new(base, (0.0, -1.0), h.nape(), (0.0, 0.0), 0.7, lean, s);
    n.draw(cv, &ink, s, false, 0.0);
    h.under(cv, &ink, face.gape, face.blink, face.brow);
}

/// What a goose of the flock is doing. Every value may move freely between its ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Small {
    /// How far its wings are open.
    pub wings: f64,
    /// 0 the neck up, 1 stabbing down in front of its feet.
    pub peck: f64,
    /// How far the beak is open.
    pub gape: f64,
    /// Turned over by this angle (`PI`: on its back, its feet in the air).
    pub over: f64,
    /// How far it is off the floor, px.
    pub lift: f64,
}

impl Default for Small {
    /// Running, its wings half up.
    fn default() -> Small {
        Small {
            wings: 0.55,
            peck: 0.0,
            gape: 0.35,
            over: 0.0,
            lift: 0.0,
        }
    }
}

/// A whole goose of the flock, about 40 px long at `s` 1, its body's middle at `at`, facing `yaw` on the drawing.
/// `step` counts its strides (each whole number both feet once).
pub(super) fn goose_small(cv: &mut Canvas, at: P2, yaw: f64, step: f64, s: f64, look: Small) {
    let ink = Ink::new(0.0);
    let swing = dmath::sin(step * dmath::TAU);
    let bob = dmath::cos(step * 2.0 * dmath::TAU).abs() * 1.5;
    let c = (at.0, at.1 - (bob + look.lift) * s);
    // turned over, everything is drawn round the body's middle
    let rot = |v: P2| add(c, mul(turned(v, look.over), s));
    let f = |a: f64, side: f64, up: f64| -> P2 {
        let (cy, sy) = (dmath::cos(yaw), dmath::sin(yaw));
        (a * cy - side * sy, -(up * 0.87 + (a * sy + side * cy) * 0.5))
    };
    let turn = yaw + look.over;
    let wing = Wing {
        open: look.wings,
        sweep: 0.5,
        flap: swing,
    };
    let feet = |cv: &mut Canvas| {
        for (side, k) in [(1.0, swing), (-1.0, -swing)] {
            let foot = Foot {
                at: (0.0, 0.0),
                lift: 0.0,
                slap: 0.0,
                yaw: turn,
            };
            let lift = k.max(0.0) * 4.0;
            let hip = rot(f(-1.0, 3.5 * side, -4.0));
            let heel = rot(f(-1.0 + 6.0 * k, 3.8 * side, -13.0 + lift));
            webbed(cv, &ink, hip, heel, &foot, 0.72 * s);
        }
    };
    let flipped = dmath::cos(look.over) < 0.0;
    if flipped {
        // on its back the feet come last
    } else {
        feet(cv);
    }
    if look.over == 0.0 {
        for side in [1.0, -1.0] {
            wing.draw(cv, &ink, c, 12.0, yaw, side, true, s);
        }
    }
    tail(cv, &ink, c, 13.5, turn, swing, 0.2, true, s * 1.15);
    let body: Vec<P2> = [-9.5, -5.0, 0.0, 5.0, 8.5]
        .iter()
        .map(|&a| rot(f(a, 0.0, 1.5)))
        .collect();
    let r = [6.0, 9.0, 10.2, 9.0, 6.6].map(|r| r * s);
    rod(cv, &body, &r, ink.white, ink.out);
    tail(cv, &ink, c, 13.5, turn, swing, 0.2, false, s * 1.15);
    if look.over == 0.0 {
        for side in [1.0, -1.0] {
            wing.draw(cv, &ink, c, 12.0, yaw, side, false, s);
        }
    }
    if flipped {
        feet(cv);
    }
    // the neck low and forward in a run, straight down in a peck
    let p = smooth(0.0, 1.0, look.peck);
    let root = f(8.0, 0.0, 5.0);
    let head = (
        lerp(f(23.0, 0.0, 17.0).0, f(21.0, 0.0, -9.0).0, p),
        lerp(f(23.0, 0.0, 17.0).1, f(21.0, 0.0, -9.0).1, p),
    );
    let down = f(1.0, 0.0, lerp(-0.12, -1.5, p));
    let gaze = dmath::atan2(-down.1, down.0) + look.over;
    let h = Head::new(rot(head), gaze, 0.0, 0.78 * s);
    let g = turned(f(0.6, 0.0, 0.8), look.over);
    let side = (1.5 * dmath::cos(yaw)).clamp(-1.0, 1.0);
    let n = Neck::new(rot(root), g, h.nape(), dir(gaze), 0.8 - 1.7 * p, side, 0.82 * s);
    n.draw(cv, &ink, 0.82 * s, false, 0.0);
    h.under(cv, &ink, look.gape, 0.0, 0.8);
}

/// What a gosling feels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mood {
    /// Head over heels: hearts for eyes, and one over its head.
    Love,
    /// Its own eyes open.
    Run,
    /// It has been bumped into: beak open, wings out.
    Peep,
    Sad,
    Sit,
}

/// How a gosling is drawn at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Chick {
    /// Counts its strides.
    pub step: f64,
    /// Whether it is on its feet and going (or flapping, in [`Mood::Peep`]).
    pub walks: bool,
    pub mood: Mood,
    /// How big the heart over its head is ([`Mood::Love`]): 0 none.
    pub heart: f64,
}

/// A gosling's yellow (lit, mid, shade), its beak, and the red of its heart.
const FLUFF: [Rgb; 3] = [[255, 240, 138], [250, 208, 66], [206, 144, 36]];
const HEART: [Rgb; 2] = [[255, 70, 96], [255, 190, 200]];

/// A small heart, `w` px wide, its middle at `c`.
pub(super) fn heart(cv: &mut Canvas, c: P2, w: f64, out: Option<Rgb>) {
    let k = w / 2.0;
    let p: Vec<P2> = [
        (0.0, 0.95),
        (-1.0, -0.05),
        (-0.95, -0.65),
        (-0.5, -0.9),
        (0.0, -0.45),
        (0.5, -0.9),
        (0.95, -0.65),
        (1.0, -0.05),
    ]
    .iter()
    .map(|&(x, y)| (c.0 + x * k, c.1 + y * k))
    .collect();
    flat(cv, &p, HEART[0], out);
    if w > 4.0 {
        cv.put(
            (c.0 - k * 0.5).floor() as i32,
            (c.1 - k * 0.45).floor() as i32,
            HEART[1],
        );
    }
}

/// A gosling, a yellow ball of fluff about 15 px high at `s` 1, its feet at `at`, facing `yaw` on the drawing.
pub(super) fn gosling(cv: &mut Canvas, at: P2, yaw: f64, look: Chick, s: f64) {
    let ink = Ink::new(0.0);
    let mood = look.mood;
    let (cy, sy) = (dmath::cos(yaw), dmath::sin(yaw));
    let moving = look.walks && matches!(mood, Mood::Love | Mood::Run | Mood::Peep);
    let swing = if moving {
        dmath::sin(look.step * dmath::TAU)
    } else {
        0.0
    };
    let hop = if moving { swing.abs() * 1.6 } else { 0.0 };
    let low = match mood {
        Mood::Sit => 2.6,
        Mood::Sad => 1.0,
        _ => 0.0,
    };
    let tilt = if moving { swing * 0.10 } else { 0.0 };
    let q = |v: P2| add(at, mul(turned((v.0, v.1 + low - hop), tilt), s));
    // the feet: two orange dabs
    if mood != Mood::Sit {
        for (x, k) in [(-2.4, swing), (2.4, -swing)] {
            let k = if moving { k } else { 0.0 };
            let p = add(
                at,
                mul((x * (0.55 + 0.45 * sy.abs()) + 1.6 * k * cy, -k.max(0.0) * 2.0), s),
            );
            let toe = add(p, mul((2.6 * cy, 0.8 - 0.6 * sy), s));
            rod(cv, &[p, toe], &[1.15 * s, 1.5 * s], ink.orange, ink.out);
        }
    }
    let line = ink.out;
    // the tail's tuft and the stubs of its wings
    let stub = |cv: &mut Canvas, x: f64, a: f64, l: f64| {
        flat(cv, &petal(q((x, -5.8)), dir(a), l * s, 5.0 * s), FLUFF[1], Some(line));
    };
    if cy.abs() > 0.15 {
        let back = if cy > 0.0 { dmath::PI - 0.5 } else { 0.5 };
        stub(cv, -4.0 * cy, back, 5.0);
    }
    let droop = if mood == Mood::Sad { 1.6 } else { 0.0 };
    let head = (2.6 * cy, -12.0 + droop + 0.8 * sy.min(0.0));
    // one hair on its head
    let top = q((head.0 - 0.4 * cy, head.1 - 3.6));
    let hair = q((head.0 - 2.2 * cy, head.1 - 6.9));
    rod(cv, &[top, hair], &[0.9 * s, 0.6 * s], FLUFF, line);
    // body and head are one piece with a hint of a waist
    rod(
        cv,
        &[
            q((-1.4 * cy, -5.5)),
            q((0.8 * cy, -6.0)),
            q((head.0 * 0.62, lerp(-6.0, head.1, 0.52))),
            q(head),
            q((head.0 + 0.4 * cy, head.1 - 0.2)),
        ],
        &[4.9 * s, 4.8 * s, 3.7 * s, 4.6 * s, 4.5 * s],
        FLUFF,
        line,
    );
    if mood == Mood::Peep {
        stub(cv, -4.2, dmath::PI - 0.25 - 0.35 * swing, 7.0);
        stub(cv, 4.2, 0.25 + 0.35 * swing, 7.0);
    }
    // the face turns from one side to the other; from behind there is none
    let open = if mood == Mood::Peep { 1.0 } else { 0.0 };
    if sy < 0.75 {
        // how far the face is turned to us, and the beak: no line where it grows out of the fluff
        let full = (-sy).max(0.0);
        let bx = head.0 + 3.6 * cy;
        let by = head.1 + 0.6 + 1.3 * full;
        let w = 1.9 * (1.0 - cy.abs());
        let tip = (bx + 4.0 * cy, by + 1.3 * full);
        let face = q(head);
        let edge = |p: P2| len(sub(p, face)) > 4.3 * s;
        if open > 0.0 {
            let low = [
                q((bx - w, by)),
                q((bx + w, by)),
                q((tip.0 + 0.5 * w - 0.8 * cy, tip.1 + 2.6)),
                q((tip.0 - 0.5 * w - 0.8 * cy, tip.1 + 2.6)),
            ];
            shape(cv, &low, |_| ink.orange[2], Some(line), edge);
        }
        let beak = [
            q((bx - w - 0.6 * cy, by - 1.4)),
            q((bx + w - 0.6 * cy, by - 1.4)),
            q((tip.0 + 0.6 * w, tip.1 - 0.1)),
            q((tip.0, tip.1 + 0.9)),
            q((tip.0 - 0.6 * w, tip.1 - 0.1)),
            q((bx - 0.6 * cy, by + 1.3)),
        ];
        shape(cv, &hull(&beak), |_| ink.orange[1], Some(line), edge);
        for side in [1.0, -1.0] {
            // the eyes sit on both sides of the beak
            let ex = head.0 + 0.4 * cy + side * 2.9 * sy;
            let see = -side * cy * 0.95 - sy * 0.75;
            if see < 0.10 {
                continue;
            }
            let e = q((ex, head.1 - 0.9));
            let (x, y) = ((e.0 - 0.5).floor() as i32, (e.1 - 0.5).floor() as i32);
            match mood {
                Mood::Love => heart(cv, e, 3.8 * s.max(0.8), None),
                Mood::Sad => {
                    // shut, its outer end hanging
                    for i in 0..3 {
                        let low = if cy > 0.3 {
                            i == 0
                        } else if cy < -0.3 {
                            i == 2
                        } else {
                            (i == 0) == (ex < head.0) && i != 1
                        };
                        cv.put(x - 1 + i, y + i32::from(low), line);
                    }
                }
                _ => {
                    let n = if s > 0.75 { 2 } else { 1 };
                    for i in 0..n {
                        for j in 0..n {
                            cv.put(x + i, y + j, line);
                        }
                    }
                }
            }
        }
    }
    if mood == Mood::Love && look.heart > 0.05 {
        heart(
            cv,
            q((head.0, head.1 - 11.0 - look.heart)),
            8.0 * look.heart * s,
            Some(line),
        );
    }
    if mood == Mood::Sad && sy < 0.5 {
        let p = q((head.0 + 3.2 * cy.signum(), head.1 + 1.2));
        cv.put(p.0.floor() as i32, p.1.floor() as i32, [150, 214, 255]);
        cv.put(p.0.floor() as i32, p.1.floor() as i32 + 1, [150, 214, 255]);
    }
}

/// One loose feather, its middle at `at`, its tip toward `rot`, about 13 px long at `s` 1, in `tone`.
pub(super) fn feather(cv: &mut Canvas, at: P2, rot: f64, s: f64, tone: Rgb) {
    let d = dir(rot);
    let n = (-d.1, d.0);
    let ink = Ink::new(0.0);
    // it curls a little to one side
    let p = |u: f64, v: f64| {
        let b = v + 1.5 * (1.0 - u * u / 42.0);
        (at.0 + (d.0 * u + n.0 * b) * s, at.1 + (d.1 * u + n.1 * b) * s)
    };
    let edge = [
        p(-6.5, -0.4),
        p(-3.0, -2.2),
        p(2.0, -2.8),
        p(5.6, -1.4),
        p(6.8, 0.6),
        p(4.4, 2.4),
        p(0.0, 2.6),
        p(-4.0, 1.7),
    ];
    flat(cv, &edge, tone, Some(ink.out));
    for i in 0..=14 {
        let u = lerp(-8.6, 3.4, f64::from(i) / 14.0);
        let q = p(u, 0.0);
        cv.put(q.0.floor() as i32, q.1.floor() as i32, ink.white[2]);
    }
}
