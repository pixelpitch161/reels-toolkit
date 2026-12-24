//! BAD HAIR DAY in the picture: a blue snake comes over the back ropes, takes ours by the scruff of its neck, and is gone with it.
//! Medusa rises behind the ring, asleep, and ours is one of her hairs, its ball the jewel on her brow. Her eyes open, two beams close
//! on the enemy and it is stone; her hair bites it, ours bursts it; the beams bounce off the clean glass into her own eyes, and she
//! falls to pieces behind ours, which hops out. One blue hair is left over the back rope: it copies ours half a beat late.
//!
//! In the engine its ball stands at the back corner of the ring meanwhile; [`place`] says where the picture has it.

use bf_core::dmath::{self as dm, PI, TAU};
use bf_picture::ring::PictureCtx;

use super::actor::{Actor, CALM, Face, Goal, Scene, Still, glance};
use super::canvas::{Canvas, Pt, whole};
use super::head::{Head, Jaw, Lips, Pose};
use super::medusa::{self, Eyes, Medusa, Mouth, Rope, Survivor};
use super::props;
use super::show::{Hair, Show};
use super::spine::{N, P2, V, coiled, even, go, lerp, round, way};
use super::stage::{Set, Shot};

/// The beats: the blue one looks over the rope; reaches; has it; it hangs; both go over the rope; are gone.
const PEEPS: f64 = 0.5;
const HAS: f64 = 0.95;
const HANGS: f64 = 1.45;
const YANKS: f64 = 1.85;
const OVER: f64 = 2.12;
const GONE: f64 = 2.5;
/// She rises; is there; her hair wakes; her eyes open.
const RISES: f64 = 3.0;
const THERE: f64 = 4.1;
const WAKES: f64 = 5.0;
const OPEN: f64 = 6.0;
/// The hair looks at ours; it shoots; bites; lets go; the beams bounce; she is all stone; it hops out; lands.
const LOOKS: f64 = 10.5;
const SHOOTS: f64 = 10.8;
const OURS: f64 = 11.0;
const LETS_GO: f64 = 11.35;
const GLANCE: f64 = 11.5;
const GREY: f64 = 13.0;
const HOPS: f64 = 13.0;
const LANDS: f64 = 13.5;
/// She falls to pieces from here on, for so many beats.
const FALLS: (f64, f64) = (13.25, 2.3);
/// The hair that got away shows itself.
const LEFT: f64 = 14.6;
/// The end of it.
pub(super) const ENDS: f64 = 14.0;
/// Beats she takes to sink when something breaks it off.
const SINKS: f64 = 1.1;

/// The middle of the ring's back corner on the picture, and how the top back ropes fall away from it.
const BACK: f64 = 177.0;
const ROPE: (f64, f64) = (160.4, 0.66);
/// Where the bridge of her nose is: before she rises, asleep, awake.
const NOSE: f64 = 180.0;
const HIGH: [f64; 3] = [336.0, 112.0, 88.0];
/// The jewel on her brow, and where ours hangs down from there to the joint of its neck.
const BROW: P2 = (0.0, -44.0);
const HUNG: [P2; 7] = [
    (18.0, -54.0),
    (42.0, -72.0),
    (76.0, -60.0),
    (98.0, -24.0),
    (96.0, 2.0),
    (92.0, 12.0),
    (92.0, 22.0),
];
/// The scruff of the neck over the ball, before; its place while it hangs from the blue one's jaws; the ball under that.
const SCRUFF: P2 = (0.0, -98.0);
const TAKEN: P2 = (36.0, 126.0);
const DANGLES: P2 = (24.0, 142.0);
/// The row its body has while it is not in the ring: behind everything there.
const ROW: f64 = 120.0;

/// The hairs that bite: side and number.
const BITERS: [(i32, usize); 5] = [(1, 4), (-1, 4), (1, 2), (-1, 2), (1, 4)];

/// The top back rope over `x` in the still picture.
fn rope_y(x: f64) -> f64 {
    ROPE.0 + ROPE.1 * (x - BACK).abs()
}

fn beats(show: &Show, q: &Hair, t: f64) -> f64 {
    (t - q.t0) / show.beat
}

/// Beats after its start that it is broken off, if it is.
fn broken(show: &Show, q: &Hair) -> Option<f64> {
    let end = beats(show, q, q.end);
    (end < ENDS - 0.05).then_some(end)
}

/// On which side of the ring the blue one comes.
fn side(still: &Still, q: &Hair) -> f64 {
    if still.ball(q.ball, 0.0).mid().0 >= BACK {
        1.0
    } else {
        -1.0
    }
}

/// Where the bridge of her nose is.
fn nose(show: &Show, q: &Hair, x: f64) -> P2 {
    let up = go(x, RISES, THERE);
    let awake = go(x, OPEN, OPEN + 0.3);
    let breath = if x < OPEN {
        1.6 * dm::sin(TAU * x / 4.0) * go(x, THERE, THERE + 0.5)
    } else {
        0.0
    };
    let shiver = if (GLANCE..GREY).contains(&x) && (x * 14.0) as i64 % 2 == 0 {
        2.0
    } else {
        0.0
    };
    let sinks = broken(show, q).map_or(0.0, |b| 270.0 * go(x, b, b + SINKS));
    let y = HIGH[0] + (HIGH[1] - HIGH[0]) * up + (HIGH[2] - HIGH[1]) * awake;
    (NOSE + shiver, y + breath + sinks)
}

/// The scruff of its neck while the blue one has it.
fn scruff(still: &Still, q: &Hair, x: f64) -> P2 {
    let (mid, s) = (still.ball(q.ball, 0.0).mid(), side(still, q));
    let from = (mid.0 + SCRUFF.0, mid.1 + SCRUFF.1);
    let hangs = (BACK + s * TAKEN.0, TAKEN.1);
    let mut n = lerp(from, hangs, go(x, HAS + 0.05, HANGS));
    let down = ((x - OVER) / (GONE - OVER)).max(0.0);
    n.0 += s * 22.0 * down.min(1.0);
    n.1 += 190.0 * down * down;
    n
}

/// Where the middle of its ball is, and whether it is to be seen; `real` is where the fight has it. `x` in beats.
fn own(still: &Still, show: &Show, q: &Hair, x: f64, real: P2) -> (P2, bool) {
    let (mid, s) = (still.ball(q.ball, 0.0).mid(), side(still, q));
    if x < HAS {
        return (mid, true);
    }
    if x < GONE {
        let n = scruff(still, q, x);
        let swing = 9.0 * dm::sin(TAU * (x - HANGS) / 0.8) * go(x, HANGS - 0.15, HANGS + 0.1);
        let low = (n.0 + s * DANGLES.0 + swing, n.1 + DANGLES.1);
        if x < YANKS {
            return (lerp(mid, low, go(x, HAS + 0.1, HANGS)), true);
        }
        // up over the rope, and down behind it
        let u = ((x - YANKS) / (OVER - YANKS)).min(1.0);
        let top = (n.0 + s * 46.0, n.1 - 14.0);
        let p = lerp(low, top, go(u, 0.0, 1.0));
        return (p, p.1 < rope_y(p.0) - 6.0 || x < OVER);
    }
    let at = nose(show, q, x.min(HOPS));
    let brow = (at.0 + BROW.0, at.1 + BROW.1);
    if x < HOPS {
        return (brow, at.1 < 190.0 && x > RISES);
    }
    let u = ((x - HOPS) / (LANDS - HOPS)).clamp(0.0, 1.0);
    let p = lerp(brow, real, u);
    ((p.0, p.1 - 190.0 * u * (1.0 - u)), true)
}

/// Where the picture has its ball at the fight's time `t`, if that is not where the fight has it (`real`): its middle in the still
/// picture, and whether it is to be seen.
pub(super) fn place(still: &Still, show: &Show, t: f64, real: P2) -> Option<(P2, bool)> {
    let q = show.hairs.iter().rfind(|q| t >= q.t0)?;
    let x = beats(show, q, t);
    let end = broken(show, q).unwrap_or(LANDS);
    if x < HAS || end < HAS {
        return None;
    }
    if x < end {
        return Some(own(still, show, q, x, real));
    }
    // broken off: it finds its way back
    let u = (x - end) / 0.6;
    if u >= 1.0 || end >= LANDS {
        return None;
    }
    let (from, seen) = own(still, show, q, end - 1e-3, real);
    let p = lerp(from, real, go(u, 0.0, 1.0));
    Some(((p.0, p.1 - 120.0 * u * (1.0 - u)), seen || u > 0.35))
}

/// Whether it has the snake at `t`, and is not over for it.
pub(super) fn holds(show: &Show, t: f64) -> Option<usize> {
    let i = show.hairs.iter().rposition(|q| t >= q.t0)?;
    let x = beats(show, &show.hairs[i], t);
    (x < broken(show, &show.hairs[i]).unwrap_or(LANDS)).then_some(i)
}

/// Whether what is under the back ropes hides the snake at `t`.
pub(super) fn behind(show: &Show, t: f64) -> bool {
    holds(show, t).is_some_and(|i| {
        let x = beats(show, &show.hairs[i], t);
        (OVER..THERE + 0.2).contains(&x)
    })
}

/// Whether a pixel of the still picture is under the back ropes.
pub(super) fn under(x: f64, y: f64) -> bool {
    y > rope_y(x)
}

/// How dark the hall is meanwhile (0 to 1).
pub(super) fn dark(show: &Show, t: f64) -> Option<f64> {
    let q = show.hairs.iter().rfind(|q| t >= q.t0)?;
    let x = beats(show, q, t);
    let last = FALLS.0 + FALLS.1;
    let (a, b) = broken(show, q).map_or((last - 0.8, last), |b| (b, b + SINKS));
    (x < b).then(|| go(x, 1.8, 2.8) * (1.0 - go(x, a, b)))
}

// ---- the snake ---------------------------------------------------------------------------------------------------------------

/// A place on the picture as a point of the body that is behind the ring.
fn aloft((x, y): P2, row: f64) -> V {
    [x, row, row - y]
}

/// As one of her hairs.
fn hangs(at: P2) -> Vec<V> {
    round(&HUNG.map(|(a, b)| aloft((at.0 + a, at.1 + b), ROW)))
}

/// All the way down to the enemy, the joint at `j`.
fn reaches(at: P2, j: V, neck: P2) -> Vec<V> {
    let jaws = (j[0], j[1] - j[2]);
    let mut c: Vec<V> = Vec::new();
    for (a, b) in [
        (18.0, -54.0),
        (44.0, -70.0),
        (78.0, -52.0),
        (96.0, -10.0),
        (88.0, 28.0),
        (98.0, 62.0),
    ] {
        c.push(aloft((at.0 + a, at.1 + b), ROW));
    }
    let last = (at.0 + 98.0, at.1 + 62.0);
    let nape = (jaws.0 + neck.0 * 44.0, jaws.1 + neck.1 * 44.0 - 16.0);
    let mid = lerp(last, nape, 0.55);
    c.push(aloft(
        (mid.0 + 0.24 * (nape.1 - last.1).abs().min(90.0), mid.1),
        0.5 * (ROW + j[1]),
    ));
    c.push(aloft(nape, j[1]));
    c.push(aloft((jaws.0 + neck.0 * 12.0, jaws.1 + neck.1 * 12.0), j[1]));
    c.push(j);
    round(&c)
}

pub(super) fn goal(a: &mut Actor, s: &Scene<'_>, q: &Hair) -> Option<Goal> {
    let x = beats(s.show, q, s.t);
    let sd = side(s.still, q);
    if x >= LANDS {
        // it was not there at all
        let face = Face {
            lid: 2,
            pupil: if x < LANDS + 0.35 { (-2, -1) } else { (0, 0) },
            lips: Lips::Whistle,
            ..CALM
        };
        return Some(a.coils(s, Pose::AT_US, (0.0, 0.0), face));
    }
    if x < HAS {
        // it has not noticed
        let mut face = a.idle(s);
        if x < 0.2 {
            return Some(a.rests(s));
        }
        let j = s.me.over(0.0, -84.0);
        face.pupil = glance(way(s.me.mid(), s.foe.mid()).0);
        if x > PEEPS + 0.25 {
            face.tongue = false;
            face.lid = 1;
        }
        return Some(Goal {
            path: coiled(&s.me, j, Pose::AT_US.neck(), s.long, sd),
            pose: Pose::AT_US,
            face,
            late: 0.07,
            head: 0.05,
        });
    }
    a.body.aloft = true;
    if x < GONE {
        // like a kitten
        let (n, b) = (scruff(s.still, q, x), s.me.mid());
        let joint = (n.0 - sd * 4.0, n.1 + 15.0);
        let (to, _) = way(b, (n.0 + sd * 20.0, n.1 + 40.0));
        let rim = (b.0 + 26.0 * to.0, b.1 + 26.0 * to.1);
        let low = lerp(rim, n, 0.38);
        let high = lerp(rim, n, 0.72);
        let c = [
            rim,
            (rim.0 + 8.0 * to.0, rim.1 + 8.0 * to.1),
            (low.0 + sd * 8.0, low.1),
            (high.0 + sd * 13.0, high.1 - 6.0),
            (n.0 + sd * 7.0, n.1 + 2.0),
            (n.0 - sd * 1.0, n.1 + 3.0),
            joint,
        ];
        let face = Face {
            lid: 0,
            terror: x < HANGS,
            pupil: if x < HANGS { (0, 0) } else { (whole(-sd), 1) },
            ..CALM
        };
        return Some(Goal {
            path: round(&c.map(|p| aloft(p, ROW))),
            pose: Pose::AT_US,
            face,
            late: 0.03,
            head: 0.0,
        });
    }
    let at = nose(s.show, q, x);
    if at.1 > 290.0 || x < RISES {
        a.body.hidden = true;
        let line = even(&hangs(at), N);
        a.spine.p.copy_from_slice(&line);
        return None;
    }
    let foe = glance(way((at.0 + 92.0, at.1 + 40.0), s.foe.mid()).0);
    let still = |lid, pupil, lips| Face {
        lid,
        pupil,
        lips,
        ..CALM
    };
    let mut face = if x < THERE {
        still(
            0,
            if x < 3.55 {
                (-2, 0)
            } else if x < 3.85 {
                (2, 0)
            } else {
                (-2, 0)
            },
            Lips::Line,
        )
    } else if x < WAKES + 0.6 {
        still(3, (0, 0), Lips::Smile)
    } else if x < OPEN {
        still(if x < WAKES + 0.75 { 2 } else { 1 }, (-2, 0), Lips::Smile)
    } else if x < 8.0 {
        Face {
            tongue: (x * 4.0) as i64 % 4 == 1,
            ..still(1, foe, Lips::Smile)
        }
    } else if x < LOOKS {
        // to and fro, as at a tennis match
        let i = s.show_bites(q);
        still(1, if i % 2 == 1 { (2, 1) } else { (-2, 1) }, Lips::Line)
    } else {
        still(2, (0, 0), Lips::Line)
    };
    let mut path = hangs(at);
    let mut pose = Pose::AT_US;
    let left = s.foe.x < at.0 + 62.0;
    let bites = if left { Pose::LEFT } else { Pose::RIGHT };
    let mut late = 0.02;
    if (SHOOTS - 0.12..LETS_GO + 0.45).contains(&x) {
        let held = (OURS..LETS_GO).contains(&x);
        let j = Actor::jaws(bites, Jaw::Open, &s.foe);
        let far = even(&reaches(at, j, bites.neck()), N);
        let near = even(&path, N);
        let u = if x < SHOOTS {
            // it draws back
            -0.06 * go(x, SHOOTS - 0.12, SHOOTS)
        } else if x < OURS {
            let v = (x - SHOOTS) / (OURS - SHOOTS);
            -0.06 + 1.06 * v * v
        } else {
            1.0 - go(x, LETS_GO, LETS_GO + 0.4)
        };
        path = near
            .iter()
            .zip(&far)
            .map(|(a, b)| [0, 1, 2].map(|c| a[c] + (b[c] - a[c]) * u))
            .collect();
        if x > SHOOTS - 0.05 && x < LETS_GO + 0.2 {
            pose = bites;
        }
        face = Face {
            jaw: if x < OURS {
                Jaw::Gaping
            } else if x < LETS_GO + 0.1 {
                Jaw::Open
            } else {
                Jaw::Shut
            },
            lid: 0,
            brow: x < LETS_GO,
            ..CALM
        };
        a.body.holds = held || (OURS..LETS_GO + 0.05).contains(&x);
        if held {
            a.body.lit = u32::MAX;
        }
        late = 0.0;
    } else if x >= LETS_GO {
        face = if x < 12.5 {
            Face {
                jaw: if x < 12.2 { Jaw::Open } else { Jaw::Shut },
                ..still(0, (-2, -2), Lips::Line)
            }
        } else {
            still(0, (-2, -3), Lips::Line)
        };
        if x > 12.75 {
            face.pupil = (0, 2);
        }
    }
    if x >= HOPS {
        // out, ball and all
        let v = (x - HOPS) / (LANDS - HOPS);
        let j = s.me.over(24.0, -46.0 + 10.0 * v);
        pose = Pose::RIGHT;
        path = coiled(&s.me, j, pose.neck(), s.long, 1.0);
        face = Face {
            jaw: Jaw::Gaping,
            lid: 0,
            tongue: true,
            ..CALM
        };
        late = 0.05;
    }
    Some(Goal {
        path,
        pose,
        face,
        late,
        head: 0.0,
    })
}

impl Scene<'_> {
    /// How many of her hairs have set out for their bite.
    fn show_bites(&self, q: &Hair) -> usize {
        q.bites.iter().filter(|b| self.t > b.0 - 0.2 * self.show.beat).count()
    }
}

// ---- the rest ----------------------------------------------------------------------------------------------------------------

/// Her, as she is at beat `x`.
fn her(s: &Shot<'_>, q: &Hair, x: f64) -> Medusa {
    let (eyes, mouth) = if x < OPEN {
        (Eyes::Asleep, Mouth::Closed)
    } else if x < GLANCE + 0.05 {
        (Eyes::Open, Mouth::Snarl)
    } else {
        (Eyes::Horror, Mouth::Open)
    };
    let mut m = Medusa::new(eyes, mouth, if x < WAKES { 3 } else { 0 });
    let hiss = if x < OPEN {
        [9, 9]
    } else if x > GLANCE {
        [0, 4]
    } else {
        [[1, 4], [0, 3], [2, 4]][(x / 0.75) as usize % 3]
    };
    m = m.hissing(&hiss);
    m.each_hair(|sd, i, h| {
        let v = f64::from(sd) * 0.9 + i as f64 * 1.7;
        let wild = if x < OPEN { 2.0 } else { 4.0 };
        h.sway = whole(wild * dm::sin(TAU * x / if x < OPEN { 4.0 } else { 1.6 } + v));
        if x >= WAKES {
            // one after the other they wake
            let since = x - WAKES - 0.07 * (i as f64 + if sd > 0 { 5.0 } else { 0.0 });
            h.head.lid = if since < 0.0 { 3 } else { 0 };
            h.head.tongue = (x * 3.0 + v).rem_euclid(3.0) < 0.6;
        }
        if (LOOKS - 0.1..OURS).contains(&x) {
            // all of them look at ours
            h.head.open = false;
            h.head.tongue = false;
            h.head.pupil = (if sd < 0 || i == 3 { 2 } else { -2 }, if i == 4 { -2 } else { 0 });
        }
        h.gone = biting(s, q, s.t).any(|b| b.0 == sd && b.1 == i);
    });
    m
}

/// The hairs on their way at `t`: side, number, how far, the bite's own number.
fn biting(s: &Shot<'_>, q: &Hair, t: f64) -> impl Iterator<Item = (i32, usize, f64, bool)> {
    let beat = s.show.beat;
    let list: Vec<_> = q
        .bites
        .iter()
        .zip(BITERS)
        .filter_map(|(b, (sd, i))| {
            let v = (t - b.0) / beat;
            let u = if v < -0.45 || v > 0.55 {
                return None;
            } else if v < -0.22 {
                0.3 * (v + 0.45) / 0.23
            } else if v < 0.0 {
                0.3 + 0.7 * (v + 0.22) / 0.22
            } else if v < 0.14 {
                1.0
            } else {
                1.0 - (v - 0.14) / 0.41
            };
            Some((sd, i, u, (0.0..0.14).contains(&v)))
        })
        .collect();
    list.into_iter()
}

/// What of it is behind the ring: her, on a canvas of her own.
pub(super) fn behind_ring(s: &Shot<'_>, q: &Hair) -> Option<Canvas> {
    let x = s.beats(q.t0);
    let end = broken(s.show, q).map_or(FALLS.0 + FALLS.1, |b| b + SINKS);
    if x < RISES || x >= end {
        return None;
    }
    let at = nose_at(s, q, x);
    let m = her(s, q, x);
    let mut c = m.picture(at);
    greys(&mut c, at, x);
    if x > GLANCE + 0.1 {
        let n = medusa::CRACKS as f64 * go(x, 12.1, 13.1);
        medusa::cracks(&mut c, at, n as usize);
        if x > FALLS.0 && broken(s.show, q).is_none() {
            c = medusa::crumble(&c, at, ((x - FALLS.0) / FALLS.1).min(1.0));
        }
    }
    // (she comes out of the floor of the hall, and that is where she goes)
    let floor = whole(s.m.at(s.still.mid.0, s.still.mid.1).1);
    c.clear_where(|_, y, _| y > floor);
    Some(c)
}

/// Her own eyes turn her to stone, from there outwards.
fn greys(c: &mut Canvas, at: Pt, x: f64) {
    if x > GLANCE + 0.1 {
        let u = ((x - GLANCE - 0.1) / (GREY - GLANCE - 0.1)).min(1.0);
        medusa::petrify(c, at, whole(230.0 * u));
    }
}

fn nose_at(s: &Shot<'_>, q: &Hair, x: f64) -> Pt {
    let n = nose(s.show, q, x);
    let n = s.m.at(n.0, n.1);
    (whole(n.0), whole(n.1))
}

/// The top back rope on the side `sd`, as the camera sees it.
fn rope(s: &Shot<'_>, sd: f64) -> Rope {
    let end = |far: f64| {
        let x = BACK + sd * far;
        s.m.at(x, rope_y(x))
    };
    let (a, b) = (end(13.0), end(113.0));
    if sd > 0.0 { Rope { a, b } } else { Rope { a: b, b: a } }
}

/// The turning of the enemy to stone: how much of it (0 to 1), and how many cracks it has.
pub(super) fn stone(s: &Shot<'_>, q: &Hair) -> Option<(f64, usize)> {
    let beat = s.show.beat;
    let free = q.ours.map_or(q.end, |o| o.0);
    if s.t >= free {
        return None;
    }
    let half = q.half.filter(|&h| s.t >= h);
    let half = half.map_or(0.0, |h| 0.55 * go((s.t - h) / beat, 0.0, 0.35));
    let all = q.stone.map_or(0.0, |h| go((s.t - h) / beat, -0.3, 0.02));
    let level = half + (1.0 - half) * all;
    let n = q.bites.iter().filter(|b| s.t >= b.0).count();
    (level > 0.0).then_some((level, n))
}

/// Puts it into the ring; `her` is what is behind that.
pub(super) fn dress(s: &Shot<'_>, q: &Hair, hers: Option<&Canvas>, set: &mut Set) {
    let x = s.beats(q.t0);
    if x < 0.0 {
        return;
    }
    let sd = side(s.still, q);
    let cut = broken(s.show, q);
    if x < GONE + 0.05 && cut.is_none_or(|b| x < b) {
        blue(s, q, x, sd, set);
    }
    let on = cut.is_none_or(|b| x < b);
    if x < RISES {
        return;
    }
    let at = nose_at(s, q, x);
    if let Some(hers) = hers {
        let m = her(s, q, x);
        if (OPEN + 0.1..GLANCE).contains(&x) && on {
            let mid = |p: P2| (whole(p.0), whole(p.1 - 19.0));
            let spots = match q.beams.get(q.beams.partition_point(|b| b.0 <= s.t).max(1) - 1) {
                Some(b) if q.half.is_none_or(|h| s.t < h) => (mid(s.floor(b.1)), mid(s.floor(b.2))),
                _ => (mid(s.foe_floor), mid(s.foe_floor)),
            };
            medusa::beams(&mut set.floor, at, spots, |x, y| {
                y > at.1 + 74 || (x - at.0).abs() > 66 || hers.get(x, y).is_none()
            });
        }
        if x > THERE - 0.3 && x < FALLS.0 && cut.is_none() {
            let mut c = Canvas::screen();
            m.over_ropes(&mut c, at);
            greys(&mut c, at, x);
            set.floor.stamp(&c);
        }
        if on && (GLANCE..GLANCE + 0.75).contains(&x) {
            medusa::rebound(&mut set.floor, at, (whole(s.foe.0), whole(s.foe.1)));
        }
    }
    if on {
        for (sd, i, u, shut) in biting(s, q, s.t) {
            let to = s.on_foe(f64::from(sd) * 20.0, -18.0);
            let r = medusa::hair_bite(
                at,
                sd,
                i,
                to,
                u,
                if u < 0.2 {
                    Jaw::Shut
                } else if shut {
                    Jaw::Open
                } else {
                    Jaw::Gaping
                },
            );
            r.back(&mut set.front);
            r.front(&mut set.front);
        }
    }
    if let Some((t, p, hit)) = q.ours.filter(|o| s.t >= o.0) {
        let v = s.beats(t);
        let mid = s.floor(p);
        let mid = (whole(mid.0), whole(mid.1 - 21.0));
        if hit && v < 0.3 {
            props::star(&mut set.floor, mid, whole(66.0 - 40.0 * v), 0.1, 13);
        }
        if v < 1.0 {
            props::chips(&mut set.front, mid, whole(40.0 + 170.0 * go(v, -0.6, 1.0)));
        }
    }
}

/// The blue one over the rope, and what it does with ours.
fn blue(s: &Shot<'_>, q: &Hair, x: f64, sd: f64, set: &mut Set) {
    let rope = rope(s, sd);
    let foot = s.m.at(BACK + sd * 85.0, 0.0).0;
    let u = if x < PEEPS {
        medusa::PEEP * (x / (PEEPS - 0.08)).min(1.0)
    } else {
        medusa::PEEP + (1.0 - medusa::PEEP) * go(x, PEEPS + 0.05, HAS)
    };
    let n = scruff(s.still, q, x.min(OVER));
    let n = s.m.at(n.0, n.1);
    let jaw = if x < HAS - 0.03 { Jaw::Gaping } else { Jaw::Open };
    let r = medusa::scruff(rope, foot, (whole(n.0), whole(n.1)), u, jaw);
    let (mut back, mut front) = (Canvas::screen(), Canvas::screen());
    r.back(&mut back);
    r.front(&mut front);
    let down = ((x - OVER) / (GONE - OVER)).max(0.0);
    if down > 0.0 {
        let (dx, dy) = (whole(sd * 22.0 * down), whole(190.0 * down * down));
        for c in [&mut back, &mut front] {
            let mut moved = Canvas::screen();
            moved.stamp_at(c, dx, dy);
            moved.clear_where(|x, y, _| f64::from(y) > rope.y(f64::from(x)));
            *c = moved;
        }
    }
    set.floor.stamp(&back);
    set.front.stamp(&front);
}

/// The hair that got away: it does what our snake's head (`then`) did half a beat ago.
pub(super) fn left_over(s: &Shot<'_>, p: &PictureCtx, q: &Hair, then: &Head, belly: bool, c: &mut Canvas, t: f64) {
    let x = s.beats(q.t0);
    if x < LEFT || broken(s.show, q).is_some() {
        return;
    }
    let sd = -side(s.still, q);
    let gone = go(t, p.show.grid.t_glide, p.show.grid.t_glide + 0.4);
    let v = Survivor {
        up: go(x, LEFT, LEFT + 0.5) * (1.0 - gone),
        sway: 3.0 * dm::sin(PI * x / 2.0),
        belly_up: belly,
        ..Survivor::copying(then)
    };
    if v.up > 0.02 {
        medusa::survivor(c, rope(s, sd), s.m.at(BACK + sd * 81.0, 0.0).0, whole(-sd), &v);
    }
}

/// Now and then, before any of it, a pair of yellow eyes in the dark behind the back post.
pub(super) fn night(s: &Shot<'_>, c: &mut Canvas) {
    let Some(from) = s.show.games.first().map(|g| g.t0) else {
        return;
    };
    if s.show.hairs.iter().any(|q| s.t >= q.t0 - 0.2) {
        return;
    }
    let v = (s.t - from).rem_euclid(5.7) - 2.1;
    let open = if (0.0..0.08).contains(&v) || (1.5..1.6).contains(&v) || (0.72..0.86).contains(&v) {
        1
    } else if (0.08..1.5).contains(&v) {
        2
    } else {
        return;
    };
    let i = ((s.t - from) / 5.7) as i64;
    let at = s.m.at(if i % 2 == 0 { 224.0 } else { 132.0 }, 132.0);
    props::night_eyes(c, (whole(at.0), whole(at.1)), open);
}
