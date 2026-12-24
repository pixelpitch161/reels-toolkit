//! BARI SAX's show ([`Show`]): its four attacks as Bar Fight's page draws them. A building site: everything it owns is of
//! iron, hangs from something, and is on its way down.
//!
//! - Ordinary, Wrecking ball (curve, area): a crane swings its load over you, and you duck; back over you, and you duck; and
//!   into you on the one. It swings on, up toward the eye, down on the table beside you, so that your neighbours hop, and back
//!   over you. By turns there hangs on the hook the iron ball (you lie flat till it hangs still, get up, and knock your forehead on it),
//!   the site's blue privy (its door flies open, and there sits the iron guard dog with its newspaper; it shuts the door again;
//!   the paper lies across you), and a magnet (you stick to it, till it is switched off). (Boxing's wrecking ball, with Boxing's
//!   timing.)
//! - LV2, GROWL (big ring): an iron guard dog wants you, and its chain is just too short. It barks. You come nearer, and
//!   dance before its nose. Then the peg comes out of the ground: it has you, and shakes you left, right, left. (New.)
//! - LV3, SKANK (off the beat): a pile driver over you. You know how music goes and duck at every beat; on the beat it only
//!   taps. It comes when you have come up again. In the end somebody puts a traffic cone on you. (New.)
//! - LOW, CABLE SNAP (crash): the iron ball swings over you and misses; out there something goes crunch, and the front of
//!   a house comes down on all of you. Each stands in an open window, without a scratch. Then the ball comes back, and its cable
//!   goes ping. The dog of the house has a look at the front door, and shuts it. (New: the oldest stunt there is.)

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, along_path, angle, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd,
    rnd2, seg, sin,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, Hit, HitKind, INK, LOW, MID, P3, Place, Pose, SILVER, Show, Stand, Strike, Tool, WHITE,
    Wants, hex, land, mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(wrecking_ball),
    lv2: Act::new(guard_dog).marks(paws),
    lv3: Act::new(pile_driver).marks(driven).hit(Hit::NONE),
    low: Act::new(cable_snap)
        .marks(crater)
        .hit(Hit {
            star: 0.7,
            dust: 0.4,
            ..Hit::FULL
        })
        .camera(Wants::Foes(2.3), -2.6, 2.6),
    wears: None,
};

/// Iron, light and dark.
const IRON: Col = hex(0xa3acc4);
const IRON_LO: Col = hex(0x626b84);
/// The stripes of all that hangs: yellow and tar.
const HAZARD: Col = hex(0xf8c21e);
const TAR: Col = hex(0x2b2328);
/// Its own warm red.
const CORAL: Col = hex(0xff765c);
/// The stars one sees.
const CREAM: Col = hex(0xfff0b4);

/// Whom it hits, else where it lands.
fn target(s: &Strike) -> P {
    s.blows
        .first()
        .map_or_else(|| s.shots.first().map_or(s.spot(), |shot| shot.at(1.0).0), |b| b.at)
}

/// A steel cable from `p` to `q`, `w` to each side.
fn cable(fx: &mut Fx, h: f64, p: P, q: P, w: f64) {
    if dist(p, q) > 0.05 {
        fx.band(h, [(p, w), (q, w)], IRON_LO, 0.3, true, 1.0);
    }
}

/// An iron chain along `pts`, its links by turns flat and on edge.
fn chain(fx: &mut Fx, h: f64, pts: &[P]) {
    let long: f64 = pts.windows(2).map(|q| dist(q[0], q[1])).sum();
    let n = (long / 0.44) as u32;
    for i in 0..n {
        let (p, a) = along_path(pts, (f64::from(i) + 0.5) / f64::from(n));
        let (half, w, over) = if i % 2 == 0 {
            (0.24, 0.17, 0.0)
        } else {
            (0.27, 0.075, 0.002)
        };
        fx.band(
            h + over,
            [(polar(p, a, -half), w), (polar(p, a, half), w)],
            IRON,
            0.25,
            true,
            1.0,
        );
    }
}

/// The iron ball at `at`, `r` big, hanging by the eye on its top; `belt` its hazard stripes.
fn iron_ball(fx: &mut Fx, at: P3, r: f64, belt: bool) {
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.bar(-0.16 * r, 0.85 * r, 0.16 * r, 1.16 * r, IRON_LO);
    t.dot((0.0, 1.22 * r), 0.2 * r, IRON).metal();
    t.dot((0.0, 0.0), r, IRON);
    if belt {
        // painted stripes round its middle, bent as it is round
        let x = |u: f64, y: f64| u * (r * r - y * y).max(0.0).sqrt();
        let (y0, y1) = (-0.3 * r, 0.12 * r);
        let bow = |u: f64| -0.12 * r * (1.0 - u * u);
        let round = |u0: f64, u1: f64, skew: f64| -> Vec<P> {
            let q = |u: f64, y: f64| (x(u, y), y + bow(u));
            let low = (0..=6)
                .map(|i| lerp(u0, u1, f64::from(i) / 6.0))
                .map(|u| q(u.clamp(-1.0, 1.0), y0));
            let top = (0..=6)
                .rev()
                .map(|i| lerp(u0, u1, f64::from(i) / 6.0))
                .map(|u| q((u + skew).clamp(-1.0, 1.0), y1));
            low.chain(top).collect()
        };
        t.slab(&round(-1.0, 1.0, 0.0), HAZARD);
        for i in 0..5 {
            let u = -0.98 + 0.4 * f64::from(i);
            t.slab(&round(u, u + 0.19, 0.16), TAR).flat();
        }
    }
    // a gleam and two old dents
    t.oval((-0.42 * r, 0.5 * r), 0.2 * r, 0.11 * r, mix(IRON, WHITE, 0.6))
        .flat();
    t.oval((0.45 * r, 0.42 * r), 0.09 * r, 0.06 * r, IRON_LO).flat();
    t.oval((0.2 * r, -0.62 * r), 0.1 * r, 0.05 * r, IRON_LO).flat();
    fx.tool(t);
}

/// A little star with five points.
fn little_star(fx: &mut Fx, at: P3, r: f64, turn: f64) {
    let pts: Vec<P> = (0..10)
        .map(|i| {
            polar(
                (0.0, 0.0),
                turn + PI / 2.0 + f64::from(i) * TAU / 10.0,
                if i % 2 == 0 { r } else { 0.45 * r },
            )
        })
        .collect();
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.slab(&pts, CREAM);
    fx.tool(t);
}

/// Three stars going round a ball's head, `k` big, and the ball swaying under them.
fn sees_stars(fx: &mut Fx, s: &Strike, b: &Blow, k: f64) {
    if k <= 0.03 {
        return;
    }
    for i in 0..3 {
        let a = 5.2 * s.t + f64::from(i) * TAU / 3.0;
        let h = if sin(a) > 0.0 { MID + 0.8 } else { LOW };
        let p = (b.at.0 + 1.5 * cos(a), b.at.1 - 0.95 + 0.42 * sin(a));
        little_star(fx, up(p, h), 0.42 * k, 1.5 * a);
    }
}

/// A bark out of `p` toward `way`, `u` of its life gone: three thick wedges.
fn barks_at(fx: &mut Fx, p: P, way: f64, u: f64) {
    if u <= 0.0 || u >= 1.0 {
        return;
    }
    for j in -1..=1 {
        let a = way + 0.55 * f64::from(j);
        let q = |r: f64| polar(p, a, r + 1.1 * eo(u));
        let mut t = Tool::new(Place::page(MID + 1.5));
        t.taper(&[q(0.0), q(1.25)], 0.07, 0.34 * (1.0 - u) + 0.05, CREAM).flat();
        fx.tool(t);
    }
}

// ---- Wrecking ball: a crane, and what hangs on its hook by turns

/// How big the crane's ball is.
const BALL: f64 = 1.55;
/// How far to each side of its middle the privy goes, and how far up its eye is.
const WIDE: f64 = 1.3;
const EYE: f64 = 2.75;
/// When what holds you lets go of you.
const FREE: f64 = 2.0;
/// When the iron meets your forehead.
const TOK: f64 = 3.0;

/// What hangs on the hook.
#[derive(Clone, Copy, PartialEq)]
enum Load {
    /// The iron ball.
    Ball,
    /// The privy of the building site.
    Privy,
    /// A magnet.
    Magnet,
}

/// The crane's yellow arm: from over the page's edge to its tip.
fn boom(fx: &mut Fx, tip: P, lean: f64) {
    let root = (tip.0 + lean * 7.0, tip.1 - 7.0);
    let a = angle(root, tip);
    let long = dist(root, tip);
    let mut t = Tool::new(Place::page(HIGH + 0.5));
    let q = |u: f64, side: f64| off(root, a, u * long, side * lerp(0.75, 0.3, u));
    for i in 0..9 {
        let (u, v) = (f64::from(i) / 9.0, f64::from(i + 1) / 9.0);
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        t.rod(q(u, side), q(v, -side), 0.07, mix(HAZARD, INK, 0.25));
    }
    for side in [-1.0, 1.0] {
        t.rod(q(0.0, side), q(1.0, side), 0.14, HAZARD);
    }
    t.dot(tip, 0.42, IRON).metal().dot(tip, 0.16, TAR).flat();
    fx.tool(t);
}

/// Where the crane's load is at the beat `b`, and how high: over you, back over you, into you on the one, on and up toward
/// the eye, down on the table beside you, once more over you; then it hangs there. (The iron ball's middle, the dog's collar, the magnet's poles.)
fn swings(s: &Strike, load: Load, b: f64) -> (P, f64) {
    let on = |b0: f64, b1: f64| seg(b, b0, b1);
    let c = target(s);
    let touch = s.shots.first().map_or(c, |shot| shot.at(1.0).0);
    let way = angle(s.me, touch);
    // how far before the ball's rim it is as it hits
    let r = match load {
        Load::Ball => BALL,
        Load::Privy => WIDE,
        Load::Magnet => -0.2,
    };
    let hit = polar(c, angle(touch, c), -(1.0 + r));
    // (past the one that swings it, never over it)
    let clear = if load == Load::Privy { 3.2 } else { BALL + 1.2 };
    let from = (dist(s.me, touch) - clear - r).max(3.0);
    let again = from.min(4.9);
    let goes = ei(on(
        if load == Load::Ball { 3.4 } else { 2.75 },
        if load == Load::Ball { 3.95 } else { 3.6 },
    ));
    let sky = -14.0 * (1.0 - eo(on(-4.0, -3.3)) + goes);
    if b <= 0.0 {
        let x = if b < -2.5 {
            -from
        } else if b < -1.5 {
            lerp(-from, 4.3, eio(on(-2.5, -1.5)))
        } else if b < -0.5 {
            lerp(4.3, -again, eio(on(-1.5, -0.5)))
        } else {
            -again * cos(PI / 2.0 * on(-0.5, 0.0))
        };
        // (it turns the way it strikes as it comes: straight at your middle)
        let (at, end) = (off(touch, way, x - r, 0.0), eio(on(-0.5, 0.0)));
        let straight = (hit.0 - off(touch, way, -r, 0.0).0, hit.1 - off(touch, way, -r, 0.0).1);
        let at = (at.0 + end * straight.0, at.1 + end * straight.1 - 0.055 * x * x + sky);
        let at = polar(s.me, angle(s.me, at), dist(s.me, at).max(clear));
        return (at, MID + 0.4 + 2.2 * (1.0 - on(-0.35, 0.0)));
    }
    let bend = |p: P, q: P, z: P, u: f64| along(along(p, q, u), along(q, z, u), u);
    // where it comes down: beside you, where nobody stands
    let far = beside(s);
    let down = (c.0 + 3.1 * far, c.1 + if load == Load::Ball { 0.4 } else { -0.6 });
    let near = (c.0 - 3.0 * far, c.1 - 1.7);
    let hang = (c.0, c.1 - 1.0 - BALL - 0.12);
    // (the privy is taller: higher over you, so that one sees both)
    let (over, back) = if load == Load::Privy { (7.6, 6.2) } else { (6.2, 2.6) };
    let (at, h) = if b < 1.0 {
        let v = 2.0 * b - 1.0;
        let u = 0.5 + 0.5 * v * (0.5 + 0.5 * v * v);
        let rise = if load == Load::Privy { 2.4 } else { 5.5 };
        (bend(hit, (0.5 * (hit.0 + down.0), c.1 - over), down, u), rise * bump(b))
    } else if b < FREE {
        let u = eio(on(1.1, FREE));
        (
            bend(down, (c.0, c.1 - back), near, u),
            0.7 * bump(on(1.0, 1.2)) + 2.0 * bump(on(1.1, FREE)),
        )
    } else if load == Load::Ball {
        let sway = 0.3 * ring((b - 2.85).max(0.0), 1.6, 0.8);
        let p = along(near, hang, eio(on(FREE, 2.85)));
        ((p.0 + if b > 2.85 { sway * far } else { 0.0 }, p.1), 0.0)
    } else {
        (near, 0.0)
    };
    ((at.0, at.1 + sky), MID + 0.4 + h)
}

/// On which side of you there is room for it to come down: 1 to the right, -1 to the left; the far one, if it can.
fn beside(s: &Strike) -> f64 {
    let c = target(s);
    let free = |x: f64| {
        let p = (c.0 + 3.1 * x, c.1);
        (2.4..s.page.0 - 2.4).contains(&p.0) && s.foes.iter().all(|o| dist(o.at, c) < 0.5 || dist(o.at, p) > 3.1)
    };
    if free(s.dir()) || !free(-s.dir()) {
        s.dir()
    } else {
        -s.dir()
    }
}

/// The privy's plastic, its door, its edges.
const PLASTIC: Col = hex(0x2f9fe6);
const DOOR_: Col = hex(0x9fe2ff);
const EDGE: Col = hex(0xfafdff);

/// The privy hanging by its eye, its middle at `at`, turned by `roll`; its door is on the side `d` of it, open by `open`, and
/// then one sees who sits in it: `peers` is where he looks (-1 to 1) over his paper, `startled` how high it has jumped.
fn privy(fx: &mut Fx, at: P3, roll: f64, d: f64, open: f64, peers: f64, startled: f64) {
    let mut t = Tool::new(Place::facing(at, roll));
    // the eye, the chimney of it, its feet
    t.taper(&[(-0.55, 2.1), (0.0, EYE - 0.1), (0.55, 2.1)], 0.09, 0.09, HAZARD);
    t.dot((0.0, EYE), 0.24, IRON).metal();
    t.bar(0.72, 1.7, 1.02, 2.62, IRON);
    t.bar(-WIDE - 0.12, -2.15, WIDE + 0.12, -1.85, TAR);
    t.bar(-WIDE, -1.95, WIDE, 1.75, PLASTIC);
    for side in [-1.0, 1.0] {
        t.bar(side * WIDE - 0.13, -1.95, side * WIDE + 0.13, 1.75, EDGE);
    }
    t.slab(&[(-1.62, 1.6), (1.62, 1.6), (1.3, 2.22), (-1.3, 2.22)], EDGE);
    let (x0, x1, y0, y1) = (-0.95, 0.95, -1.72, 1.42);
    if open > 0.02 {
        t.bar(x0, y0, x1, y1, hex(0x17324f)).flat();
        // the seat, and on it the dog of the site: two ears, two eyes, and a newspaper
        t.bar(-0.72, -1.7, 0.72, -1.0, EDGE);
        let y = 0.16 * startled;
        t.slab(&[(-0.62, 0.5 + y), (-0.56, 1.34 + y), (-0.12, 0.82 + y)], IRON);
        t.slab(&[(0.62, 0.5 + y), (0.56, 1.34 + y), (0.12, 0.82 + y)], IRON);
        t.slab(
            &[
                (-0.66, -0.2),
                (0.66, -0.2),
                (0.66, 0.72 + y),
                (0.4, 0.92 + y),
                (-0.4, 0.92 + y),
                (-0.66, 0.72 + y),
            ],
            IRON,
        );
        for side in [-1.0, 1.0] {
            t.dot((0.3 * side, 0.46 + y), 0.24 + 0.05 * startled, HAZARD).hot();
            t.dot((0.3 * side + 0.11 * peers, 0.46 + y), 0.1, TAR).flat();
        }
        let fold = 0.1 * startled;
        t.slab(
            &[(0.0, -1.32), (0.0, 0.1), (-0.9, 0.22 - fold), (-0.9, -1.2 - fold)],
            EDGE,
        );
        t.slab(
            &[(0.0, -1.32), (0.0, 0.1), (0.9, 0.22 - fold), (0.9, -1.2 - fold)],
            CREAM,
        );
        for side in [-1.0, 1.0] {
            for i in 0..4 {
                let y = -0.12 - 0.26 * f64::from(i);
                let long = if i == 3 { 0.45 } else { 0.74 };
                t.taper(&[(side * 0.14, y), (side * long, y)], 0.05, 0.05, IRON_LO)
                    .flat();
            }
        }
    }
    // the door, on its hinges at the side `d`: a moon cut out of it
    let hinge = d * x1;
    let turned = cos(PI * 0.8 * open);
    let far = hinge - d * 1.9 * turned;
    let skew = 0.22 * sin(PI * 0.8 * open);
    let door = [(hinge, y0), (far, y0 - skew), (far, y1 + skew), (hinge, y1)];
    t.slab(&door, DOOR_);
    let on = |u: f64, v: f64| (lerp(hinge, far, u), lerp(y0 - skew * u, y1 + skew * u, v));
    if turned.abs() > 0.15 {
        let moon: Vec<P> = (0..=10)
            .map(|i| PI * (0.5 + f64::from(i) / 10.0))
            .map(|a| (0.53 + 0.27 * cos(a), 0.7 + 0.16 * sin(a)))
            .chain((0..=8).map(|i| {
                let a = PI * (1.5 - f64::from(i) / 8.0);
                (0.53 + 0.08 * cos(a), 0.7 + 0.16 * sin(a))
            }))
            .map(|(u, v)| on(u, v))
            .collect();
        t.slab(&moon, INK).flat();
        t.dot(on(0.86, 0.42), 0.13, HAZARD).flat();
    }
    fx.tool(t);
}

/// What flies out of it: a roll of paper, over you and down on your other side, and its strip stays lying across you.
fn paper_roll(fx: &mut Fx, s: &Strike, from: P, c: P, d: f64) {
    let u = s.on(0.05, 1.0);
    let left = 1.0 - ei(s.on(3.2, 3.8));
    if u <= 0.0 || left <= 0.03 {
        return;
    }
    let to = (c.0 + 2.9 * d, c.1 + 1.5);
    let top = (c.0 + 0.2 * d, c.1 - 1.5);
    let start = (c.0 - 2.7 * d, c.1 + 1.0);
    let way = |v: f64| along(along(start, top, v), along(top, to, v), v);
    let start_now = along(from, start, eo(s.on(0.1, 0.8)));
    let bounce = 0.7 * bump(s.on(1.0, 1.25)) + 0.25 * bump(s.on(1.25, 1.45));
    let rolls = 1.7 * eo(s.on(1.0, 2.2));
    // it runs under the balls, turning over and over like a streamer, and lies there
    let n = 18;
    let mut mid: Vec<(P, f64)> = (0..=n)
        .map(|i| f64::from(i) / f64::from(n))
        .map(|v| {
            let p = way(u * v);
            let p = along(start_now, p, seg(v, 0.0, 0.25));
            let flutter = 0.16 * sin(9.0 * v - 9.0 * s.t) * (1.0 - s.on(0.9, 1.6));
            ((p.0, p.1 + flutter), 0.52 * (0.68 + 0.32 * cos(13.0 * v + 1.0)) * left)
        })
        .collect();
    let end = way(u);
    if rolls > 0.0 {
        mid.push(((end.0 + rolls * d, end.1 + 0.1 * rolls), 0.5 * left));
    }
    let edge = |side: f64| -> Vec<P> {
        (0..mid.len())
            .map(|i| {
                let (p, q) = (mid[i.max(1) - 1].0, mid[(i + 1).min(mid.len() - 1)].0);
                off(mid[i].0, angle(p, q), 0.0, side * mid[i].1)
            })
            .collect()
    };
    let (mut ribbon, back) = (edge(-1.0), edge(1.0));
    ribbon.extend(back.iter().rev());
    let mut t = Tool::new(Place::page(LOW + 0.5));
    t.slab(&ribbon, EDGE).flat();
    // (where one tears it off)
    for i in (2..mid.len() - 1).step_by(3) {
        let (p, a, w) = (mid[i].0, angle(mid[i - 1].0, mid[i + 1].0), mid[i].1);
        for v in [-0.62, 0.0, 0.62] {
            t.taper(
                &[off(p, a, 0.0, (v - 0.18) * w), off(p, a, 0.0, (v + 0.18) * w)],
                0.03,
                0.03,
                hex(0x9fb2c8),
            )
            .flat();
        }
    }
    fx.tool(t);
    let at = (end.0 + rolls * d, end.1 + 0.1 * rolls);
    let mut t = Tool::new(Place::facing(
        up(at, MID + 0.7 + 2.0 * bump(u) + bounce),
        d * (7.0 * u + 1.6 * rolls),
    ));
    let r = (0.95 - 0.13 * rolls) * left;
    t.dot((0.0, 0.0), r, EDGE);
    t.dot((0.0, 0.0), 0.62 * r, hex(0xd4e0ee)).flat();
    t.dot((0.0, 0.0), 0.34 * r, hex(0x9a6a44)).flat();
    t.taper(&[(0.0, 0.62 * r), (0.0, r)], 0.04, 0.04, hex(0x9fb2c8)).flat();
    fx.tool(t);
}

fn wrecking_ball(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, _) = shot.at(1.0);
    let c = target(s);
    let way = angle(s.me, touch);
    let load = [Load::Ball, Load::Privy, Load::Magnet][s.nth % 3];
    let hit = s.blows.first().filter(|b| !b.shielded);
    let gone = hit.is_none_or(|b| s.blows.iter().any(|o| o.ball == b.ball && o.popped && o.landed()));
    let b = if s.age <= 0.0 { s.b.min(0.0) } else { s.b };
    let (at, high) = swings(s, load, b);
    // how the load is turned: the magnet hangs with its poles down, and turns them to you
    let toward = angle(touch, c) - PI / 2.0;
    let toward = if toward < -PI {
        toward + TAU
    } else if toward > PI {
        toward - TAU
    } else {
        toward
    };
    let roll = toward * eio(s.on(-0.45, -0.05)) * (1.0 - eio(s.on(0.1, 0.9))) - 0.3 * s.dir() * bump(s.on(-2.5, -1.5))
        + 0.3 * s.dir() * bump(s.on(-1.5, -0.5));
    // where a ball is that the magnet holds, seen from where it is itself
    let grip = |roll: f64| (-0.8 * sin(roll), 0.8 * cos(roll));
    let over = target(s);
    let sky = -14.0 * (1.0 - eo(s.on(-4.0, -3.3)));
    let tip = (over.0, over.1 - 9.5 + sky - 9.0 * ei(s.on(3.4, 4.0)));
    match load {
        Load::Ball => {
            cable(fx, high - 0.05, tip, (at.0, at.1 - 1.3 * BALL), 0.1);
            iron_ball(fx, up(at, high), BALL, true);
        }
        Load::Privy => {
            // it hangs aslant as it is swung; the bang tears its door open; the table shuts it, and opens it again; and in the
            // end it is shut from within
            let d = s.dir();
            let sways = -0.42 * d * bump(s.on(-2.5, -1.5)) + 0.42 * d * bump(s.on(-1.5, -0.5))
                - 0.3 * d * s.on(-0.35, 0.0) * (1.0 - s.on(0.0, 0.3))
                + 0.3 * d * bump(s.on(0.1, 1.0))
                - 0.3 * d * bump(s.on(1.05, FREE))
                + 0.16 * d * ring(s.since(FREE).max(0.0), 2.2, 0.9) * f64::from(s.b > FREE);
            let open = pop(seg(s.age, 0.0, 0.16)) * (1.0 - bump(s.on(0.88, 1.12))) * (1.0 - ei(s.on(2.45, 2.62)));
            let startled = 1.0 - s.on(0.6, 0.9) + 0.8 * bump(s.on(1.0, 1.4));
            let peers = if s.b < 1.2 { d } else { d * cos(TAU * 1.0 * (s.b - 1.5)) };
            let place = Place::facing(up(at, high), sways);
            cable(fx, high - 0.05, tip, place.point((0.0, EYE)), 0.1);
            // (its hinge is on the far side, so that one looks in)
            privy(fx, up(at, high), sways, d, open.clamp(0.0, 1.0), peers, startled);
            fx.star(
                up(place.point((-0.9 * d, 0.0)), high + 0.3),
                1.0,
                CREAM,
                s.since(2.62),
                s.seed + 7,
            );
        }
        Load::Magnet => {
            let eye = Place::facing(up(at, high), roll).point((0.0, 4.2));
            cable(fx, high - 0.05, tip, eye, 0.1);
            magnet(fx, up(at, high), roll);
            // what else is of iron comes along: a nut, a nail, a bolt
            let off_at = |i: u64| [FREE + 0.1, TOK - 0.42, FREE + 0.3][i as usize];
            for i in 0..3u64 {
                let on = eo(s.on(-2.25 + 0.5 * i as f64 * 0.5, -1.95 + 0.25 * i as f64));
                if on <= 0.0 || s.b > 3.9 {
                    continue;
                }
                let sits = |r: f64, at: P, h: f64| {
                    Place::facing(up(at, h), r).point([(-1.55, -0.32), (1.5, -0.38), (-1.75, 0.9)][i as usize])
                };
                let from = polar(c, 1.1 + 2.0 * i as f64, 3.2);
                let falls = s.on(off_at(i), off_at(i) + 0.42);
                let p = if falls > 0.0 {
                    let was = sits(0.0, swings(s, load, off_at(i)).0, MID);
                    // (the last of them on your head)
                    let to = if i == 1 {
                        (c.0 + 0.1, c.1 - 0.95)
                    } else {
                        (was.0 + 0.4 * (i as f64 - 1.0), c.1 + 1.6)
                    };
                    let p = along(was, to, falls);
                    let hop = if i == 1 { 1.0 * bump(s.on(TOK, TOK + 0.4)) } else { 0.0 };
                    (
                        p.0 + 1.6 * s.dir() * if i == 1 { eo(s.on(TOK, TOK + 0.5)) } else { 0.0 },
                        p.1 - hop,
                    )
                } else {
                    along(from, sits(roll, at, high), on)
                };
                scrap_iron(
                    fx,
                    up(p, high + 0.1),
                    i,
                    2.0 * i as f64 + 5.0 * (1.0 - on) + 9.0 * falls,
                    1.0 - s.on(3.6, 3.9),
                );
            }
        }
    }
    boom(fx, tip, if over.0 * 2.0 > s.page.0 { 1.0 } else { -1.0 });
    // the push it gets
    let shove = bump(s.on(-2.9, -2.3));
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), way, 0.7 * shove - 0.35 * bump(s.on(-3.4, -2.9))),
            squash: 0.2 * ring(s.since(-2.5), 3.0, 0.4),
            way,
            ..Pose::REST
        },
    );
    if s.b > -2.5 && s.age < 0.0 && load != Load::Magnet {
        // the wind of it
        let speed = bump(s.on(-2.5, -1.5)).max(bump(s.on(-1.5, -0.5))).max(s.on(-0.35, 0.0));
        let back = if s.b > -1.5 && s.b < -0.5 { way } else { way + PI };
        fx.streaks(
            up(polar(at, back, BALL), high),
            back,
            3.4 * speed,
            2.0,
            IRON,
            0.7 * speed,
        );
    }
    if s.age > 0.0 {
        // it has swung too low: boom, on the table
        let (p, _) = swings(s, load, 1.0);
        let p = (p.0, p.1 + 0.6);
        thud(fx, p, 4.6, s.since(1.0), s.seed + 9);
        fx.ripple(
            p,
            11.0 * eo(seg(s.since(1.0), 0.0, 0.8)),
            1.2,
            3.0,
            0.4 * fade(s.since(1.0), 0.8),
        );
        for b in s.blows.iter().filter(|b| b.i > 0 && b.landed() && !b.popped) {
            fx.pose(
                b.ball,
                Pose {
                    lift: 1.1 * bump(seg(b.age, 0.0, 0.42)),
                    ..Pose::REST
                },
            );
        }
    }
    if load == Load::Privy && s.age > 0.0 {
        paper_roll(fx, s, swings(s, load, 0.1).0, c, s.dir());
    }
    let Some(b) = hit else { return };
    if s.age <= 0.0 {
        let near = |b0: f64| bump(s.on(b0 - 0.4, b0 + 0.4));
        let (one, two) = (near(-2.0), near(-1.0));
        let looks = eo(s.on(-0.6, -0.35)) * (1.0 - s.on(-0.05, 0.0));
        let pose = if load == Load::Magnet {
            // it is pulled after it, there and back
            let pull = (0.55 * one).max(0.95 * two);
            let to = angle(c, at);
            Pose {
                off: polar((0.0, 0.0), to, pull),
                squash: 0.22 * pull,
                way: to,
                lift: 0.6 * pull,
                roll: 30.0 * two * s.dir(),
                ..Pose::REST
            }
        } else {
            let ducks = one + two;
            Pose {
                squash: -0.42 * ducks,
                way: PI / 2.0,
                off: (0.0, 0.42 * ducks - 0.3 * looks),
                size: 1.0 + 0.1 * looks,
                roll: 16.0 * looks * s.dir(),
                ..Pose::REST
            }
        };
        fx.pose(b.ball, pose);
        return;
    }
    if gone {
        return;
    }
    if load == Load::Ball {
        // off, and back; it hops as the table does; it lies down flat before it comes again; and it gets up too soon
        let flat = eo(s.on(1.25, 1.5)) * (1.0 - eio(s.on(2.65, TOK)));
        let ouch = s.since(TOK);
        let dizzy = pop(s.on(0.35, 0.6)) * (1.0 - s.on(1.0, 1.2));
        sees_stars(fx, s, b, dizzy);
        fx.pose(
            b.ball,
            Pose {
                off: off(
                    (0.05 * flat * sin(s.t * 70.0), 0.44 * flat + 0.16 * fade(ouch, 0.5)),
                    way,
                    1.6 * bump(seg(s.age, 0.0, 0.4)),
                    0.0,
                ),
                lift: 1.0 * bump(s.on(1.0, 1.35)),
                squash: -0.45 * flat - 0.3 * ring(ouch, 2.0, 0.5)
                    + 0.08 * s.on(TOK - 0.12, TOK) * (1.0 - s.on(TOK, TOK + 0.1)),
                way: PI / 2.0,
                roll: -300.0 * s.dir() * bump(seg(s.age, 0.0, 0.4)) * 0.5 - 20.0 * s.dir() * fade(ouch, 0.6),
                ..Pose::REST
            },
        );
        if s.b > TOK && s.b < 4.0 {
            fx.star(up((c.0, c.1 - 1.0), MID + 0.6), 1.0, CREAM, ouch, s.seed + 11);
        }
        return;
    }
    if load == Load::Privy {
        // off, head over heels, and back; it looks who that was; and at the paper it has on
        let off_ = bump(seg(s.age, 0.0, 0.45));
        fx.pose(
            b.ball,
            Pose {
                off: off((0.0, 0.0), way, 1.7 * off_, 0.0),
                lift: 1.0 * bump(s.on(1.0, 1.35)),
                roll: s.dir()
                    * (360.0 * eo(seg(s.age, 0.0, 0.5)) - 14.0 * bump(s.on(1.7, 2.5)) + 10.0 * bump(s.on(2.6, 3.2))),
                squash: 0.2 * ring(s.since(2.62), 3.0, 0.4) * f64::from(s.b > 2.62),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        return;
    }
    // it has you, and takes you along; then it lets go, and you are home again
    let held = |b: f64| {
        let r = toward * (1.0 - eio(seg(b, 0.1, 0.9)));
        let (p, h) = swings(s, load, b);
        let g = grip(r);
        ((p.0 + g.0, p.1 + g.1), h)
    };
    let zero = held(0.0).0;
    let (p, h) = held(s.b.min(FREE));
    let home = s.on(FREE, FREE + 0.45);
    let slack = 1.0 - eio(home);
    fx.pose(
        b.ball,
        Pose {
            off: ((p.0 - zero.0) * slack, (p.1 - zero.1) * slack),
            lift: if home < 1.0 {
                (h - MID - 0.4) + 1.6 * bump(home)
            } else {
                0.0
            },
            roll: 360.0 * home * s.dir(),
            squash: 0.3 * ring(s.since(FREE + 0.45), 3.0, 0.45) - 0.3 * ring(s.since(TOK), 2.0, 0.5),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    if s.b > FREE + 0.45 {
        fx.dust(c, 1.5, s.since(FREE + 0.45) / 0.5, s.seed + 13);
    }
    if s.b > TOK && s.b < 4.0 {
        fx.star(up((c.0, c.1 - 1.0), MID + 0.6), 0.9, CREAM, s.since(TOK), s.seed + 11);
    }
}

/// A piece of old iron: 0 a nut, 1 a big nut, 2 a bolt.
fn scrap_iron(fx: &mut Fx, at: P3, i: u64, turn: f64, k: f64) {
    if k <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, turn).scaled(k, k));
    if i == 2 {
        t.rod((-0.15, 0.0), (0.85, 0.0), 0.16 * k, SILVER);
        t.bar(-0.45, -0.38, -0.05, 0.38, HAZARD);
    } else {
        let r = if i == 1 { 0.5 } else { 0.42 };
        let six: Vec<P> = (0..6).map(|j| polar((0.0, 0.0), f64::from(j) * TAU / 6.0, r)).collect();
        t.slab(&six, if i == 1 { HAZARD } else { SILVER });
        t.dot((0.0, 0.0), 0.45 * r * k, TAR).flat();
    }
    fx.tool(t);
}

// ---- GROWL

/// How big the dog's head is, and how far before its neck the ball lies in its jaws.
const DOG: f64 = 1.28;
const BITE: f64 = 1.95 * DOG;
/// When the peg gives.
const GIVES: f64 = -0.4;

/// Its iron, polished: a dark page is all round it.
const COAT: Col = hex(0xd3dcf0);
const COAT_LO: Col = hex(0x8f9abb);

/// The dog's iron head, its neck at `at`, looking along `way`, its jaws `open`, `k` big; `long` is how long it looks (it
/// turns round by getting short, and long again the other way).
fn dog(fx: &mut Fx, at: P3, way: f64, open: f64, k: f64, long: f64) {
    if k <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::along(at, way).scaled(k * long, k));
    let spin = |p: P, a: f64| (p.0 * cos(a) - p.1 * sin(a), p.0 * sin(a) + p.1 * cos(a));
    let (upper, lower) = (0.52 * open, -0.6 * open);
    let jaw = |pts: &[P], a: f64| -> Vec<P> { pts.iter().map(|&p| spin(p, a)).collect() };
    // the ear behind, the tongue, the lower jaw with its teeth
    t.slab(&[(-0.5, 1.0), (-0.05, 1.95), (0.3, 1.0)], COAT_LO);
    t.slab(
        &jaw(
            &[(0.0, -0.28), (1.45, -0.2), (1.62, 0.0), (1.3, 0.08), (0.0, 0.05)],
            0.6 * lower,
        ),
        CORAL,
    );
    for i in 0..5 {
        let x = 0.55 + 0.3 * f64::from(i);
        t.slab(&jaw(&[(x, -0.2), (x + 0.28, -0.2), (x + 0.14, 0.2)], lower), WHITE);
    }
    t.slab(
        &jaw(
            &[
                (-0.35, 0.0),
                (0.4, -0.14),
                (2.0, -0.12),
                (2.08, -0.42),
                (1.6, -0.68),
                (-0.35, -0.85),
            ],
            lower,
        ),
        COAT_LO,
    );
    // the skull, and the upper jaw with its teeth
    t.slab(
        &[
            (-1.5, -0.8),
            (-1.5, 0.8),
            (-1.0, 1.15),
            (0.0, 1.22),
            (0.55, 0.95),
            (0.45, 0.0),
            (-0.2, -0.75),
        ],
        COAT,
    );
    for i in 0..5 {
        let x = 0.5 + 0.32 * f64::from(i);
        let long = if i == 4 { 0.5 } else { 0.3 };
        t.slab(
            &jaw(&[(x, 0.16), (x + 0.3, 0.16), (x + 0.15, 0.16 - long)], upper),
            WHITE,
        );
    }
    t.slab(
        &jaw(
            &[
                (-0.1, 0.1),
                (-0.1, 1.05),
                (0.85, 0.98),
                (2.0, 0.84),
                (2.3, 0.55),
                (2.24, 0.12),
            ],
            upper,
        ),
        COAT,
    );
    t.dot(spin((2.18, 0.7), upper), 0.26 * k, TAR);
    // its near ear, one angry eye, rivets
    t.slab(&[(-1.1, 0.95), (-0.95, 2.05), (-0.3, 1.1)], COAT);
    t.slab(
        &jaw(&[(0.12, 1.0), (0.8, 0.62), (0.72, 0.46), (0.22, 0.6)], upper),
        HAZARD,
    )
    .hot();
    t.slab(
        &jaw(&[(0.0, 1.18), (0.95, 0.72), (0.86, 0.58), (0.0, 0.98)], upper),
        TAR,
    );
    for (x, y) in [(-1.1, 0.4), (-1.1, -0.3), (-0.55, -0.45)] {
        t.dot((x, y), 0.11 * k, COAT_LO).metal();
    }
    // its collar
    for y in [-0.7, 0.0, 0.7] {
        t.slab(&[(-2.0, y - 0.2), (-2.45, y), (-2.0, y + 0.2)], SILVER).metal();
    }
    t.slab(&[(-2.05, -1.0), (-2.05, 1.0), (-1.45, 1.05), (-1.45, -1.0)], CORAL);
    for y in [-0.6, 0.0, 0.6] {
        t.dot((-1.75, y), 0.15 * k, SILVER).metal();
    }
    fx.tool(t);
}

/// The peg the chain is made fast to, its point `down`.
fn peg(fx: &mut Fx, at: P3, roll: f64) {
    let mut t = Tool::new(Place::facing(at, roll));
    t.slab(
        &[(-0.2, 0.6), (0.2, 0.6), (0.2, -0.5), (0.0, -1.1), (-0.2, -0.5)],
        HAZARD,
    );
    t.slab(&[(-0.2, 0.3), (0.2, 0.45), (0.2, 0.2), (-0.2, 0.05)], TAR)
        .flat();
    t.slab(&[(-0.2, -0.15), (0.2, 0.0), (0.2, -0.25), (-0.2, -0.4)], TAR)
        .flat();
    t.dot((0.0, 0.8), 0.34, IRON).metal().dot((0.0, 0.8), 0.15, TAR).flat();
    fx.tool(t);
}

fn guard_dog(fx: &mut Fx, s: &Strike) {
    let c = target(s);
    let hit = s.blows.first();
    let way = angle(s.me, c);
    let far = dist(s.me, c);
    let taut = (far - 6.0).max(2.0);
    // how much nearer you may come and still be out of its reach
    let room = (far - taut - 2.35 * DOG - 1.35).clamp(0.0, 2.1);
    let there = (far - BITE).max(taut);
    let lunge = |b0: f64| {
        // out as far as the chain lets it, and back with a jerk
        let out = ei(s.on(b0, b0 + 0.3));
        out - 0.4 * eo(s.on(b0 + 0.3, b0 + 0.45))
    };
    let peeps = 1.7 * pop(s.on(-3.5, -3.15));
    let x = if s.b < -1.5 {
        lerp(peeps, taut, lunge(-2.75))
    } else if s.b < GIVES {
        let back = lerp(peeps, taut, 0.6);
        lerp(back, taut, lunge(-1.5).max(0.0))
            + 0.1 * sin(s.t * 60.0) * s.on(-0.95, -0.7)
            + 0.4 * (taut - back) * s.on(-0.95, -0.75)
    } else if s.age <= 0.0 {
        lerp(taut, there, ei(s.on(GIVES, 0.0)))
    } else {
        lerp(there, 0.8, eio(s.on(2.35, 3.7)))
    };
    let barks = |b0: f64| bump(s.on(b0, b0 + 0.3));
    let bark = barks(-2.4).max(barks(-2.05)).max(barks(-1.12)).max(0.5 * barks(-0.8));
    // (when it has bitten right through you: the beat of it, and the crunches of what is left between its teeth)
    let through = (s.blows.iter())
        .find(|b| hit.is_some_and(|h| h.ball == b.ball) && b.popped && b.landed())
        .map(|b| 0.5 * b.slot as f64);
    let crunches: Vec<f64> = (through.iter())
        .flat_map(|p| [p + 0.5, p + 1.0, p + 1.5])
        .filter(|&b0| b0 < 2.1)
        .collect();
    // left, right, left, each on its beat
    let shaking = s.on(0.2, 0.45) * (1.0 - s.on(1.6, 1.85)) * (1.0 - through.map_or(0.0, |p| s.on(p, p + 0.2)));
    let shake = 0.66 * shaking * cos(TAU * (s.b - 0.5));
    let open = if s.b < GIVES {
        0.12 + 0.95
            * bark
                .max(0.7 * bump(s.on(-2.75, -2.45)))
                .max(0.7 * bump(s.on(-1.5, -1.2)))
    } else if s.age <= 0.0 {
        1.1
    } else if let Some(p) = through {
        // (it looks as if butter would not melt in its mouth, and chews)
        let chews = crunches.iter().map(|&b0| bump(s.on(b0 - 0.4, b0))).fold(0.0, f64::max);
        lerp(1.1, 0.04, s.on(p + 0.06, p + 0.18)) + 0.5 * chews
    } else {
        lerp(1.1, 0.74, s.on(0.05, 0.22)) * (1.0 - 0.9 * s.on(2.25, 2.5)) + 0.4 * bump(s.on(1.85, 2.3))
    };
    let turned = s.on(2.35, 2.6);
    let looks = if turned > 0.5 { way + PI } else { way } + shake;
    let k = DOG * pop(s.on(-3.5, -3.2)) * (1.0 - 0.85 * s.on(3.4, 3.8));
    let trot = 0.35 * bump((3.0 * s.on(2.35, 3.7)).fract()) * turned;
    let neck = polar(s.me, way, x);
    let nods: f64 = crunches.iter().map(|&b0| 0.16 * fade(s.since(b0), 0.18)).sum();
    let neck = (neck.0, neck.1 - trot + nods);
    // the peg: rammed in, tugged at, out, and dragged along
    let flip = if cos(way) < 0.0 { -1.0 } else { 1.0 };
    let foot = off(s.me, way, 0.5, 1.75 * flip);
    let tug = 0.3 * fade(s.since(-2.45), 0.5) + 0.35 * s.on(-2.45, -2.3) + 0.35 * s.on(-1.2, -1.05);
    let tail = polar(neck, looks + PI, 2.0 * DOG);
    let (stake, roll, height) = if s.b < GIVES {
        let down = ei(s.on(-4.0, -3.7));
        (
            foot,
            tug * s.dir() + 0.05 * sin(s.t * 70.0) * s.on(-0.9, -0.6),
            LOW + 5.0 * (1.0 - down),
        )
    } else {
        let u = s.on(GIVES, 0.35);
        let drag = polar(tail, looks + PI, 2.2);
        let p = along(foot, drag, eo(u));
        let hop = 2.6 * bump(u);
        (p, s.dir() * (0.7 + 9.0 * u + 5.0 * s.on(2.35, 3.7)), LOW + hop)
    };
    if s.b > -4.0 && k > 0.12 || s.b < -3.0 {
        peg(fx, up(stake, height), roll);
    }
    fx.dust(foot, 1.3, s.since(-3.7) / 0.45, s.seed);
    fx.dust(foot, 1.6, s.since(GIVES) / 0.5, s.seed + 1);
    if s.b > -3.4 && k > 0.2 {
        let eye = (stake.0, stake.1 - 0.8);
        let room = dist(eye, tail);
        let slack = (0.9 * (1.0 - room / (taut - 0.5).max(1.0))).clamp(0.0, 0.9);
        let mid = along(eye, tail, 0.5);
        chain(fx, LOW + 0.2, &curve(eye, (mid.0, mid.1 + 1.6 * slack), tail, 14));
    }
    // (while it has you its head is over you; else it runs under the others)
    let h = if s.b > GIVES && s.b < 2.3 { MID + 0.4 } else { LOW + 0.4 };
    dog(
        fx,
        up(neck, h),
        looks,
        open.clamp(0.0, 1.1),
        k,
        (1.0 - 2.0 * turned).abs().max(0.2),
    );
    for (i, &b0) in crunches.iter().enumerate() {
        let lips = up(polar(neck, looks, 2.1 * DOG), h + 0.3);
        fx.chips(
            lips,
            Some(PI / 2.0),
            s.since(b0),
            0.6,
            7,
            5.0,
            SILVER,
            s.seed + 30 + i as u64,
        );
    }
    for b0 in [-2.4, -2.05, -1.12] {
        barks_at(fx, polar(neck, way, 2.5 * DOG), way, s.on(b0 + 0.05, b0 + 0.5));
    }
    fx.pose(
        s.who,
        Pose {
            off: polar(
                (0.0, 0.0),
                way,
                0.12 * (fade(s.since(-2.45), 0.3) + fade(s.since(-1.2), 0.3)),
            ),
            lift: 0.5 * bump(s.on(-3.72, -3.4)),
            ..Pose::REST
        },
    );
    if s.age > 0.0 {
        // everybody near hears it
        for i in 0..3 {
            let u = seg(s.since(0.3 + 0.5 * f64::from(i)), 0.0, 0.45);
            if u > 0.0 && u < 1.0 {
                fx.ring3(up(c, LOW + 0.2), 1.6 + 2.6 * eo(u), 0.22 * (1.0 - u), CORAL, 1.0 - u);
            }
        }
        fx.ripple(c, 4.6, 0.8, 5.0, 0.16 * shaking);
    }
    if s.age <= 0.0 {
        // it flinches once; that chain holds, it finds: it comes nearer, hop, hop, and dances before its nose; and then the
        // peg gives, and home it runs
        if let Some(b) = hit {
            let shy = fade(s.since(-2.4), 0.4);
            let (one, two) = (s.on(-1.95, -1.65), s.on(-1.6, -1.3));
            let near = 0.5 * room * (eio(one) + eio(two)) * (1.0 - ei(s.on(GIVES + 0.1, -0.03)));
            let dances = s.on(-1.25, -1.15) * (1.0 - s.on(GIVES - 0.04, GIVES + 0.02)) * sin(TAU * 2.0 * (s.b + 1.25));
            let shakes = 0.06 * sin(s.t * 80.0) * s.on(GIVES, GIVES + 0.05);
            fx.pose(
                b.ball,
                Pose {
                    off: off((0.0, 0.0), way, 0.35 * shy - near, 0.32 * dances + shakes),
                    lift: 0.8 * (bump(one) + bump(two)) + 0.35 * dances.abs() + 0.9 * bump(s.on(GIVES, GIVES + 0.2)),
                    roll: 26.0 * dances,
                    ..Pose::REST
                },
            );
        }
        return;
    }
    for (i, b) in s.blows.iter().enumerate().filter(|(_, b)| b.landed()) {
        // (once for each ball, however often it is hit; one that is gone is not shaken)
        let same = |o: &&Blow| o.ball == b.ball;
        if s.blows.iter().take(i).any(|o| same(&o)) || s.blows.iter().filter(same).any(|o| o.popped && o.landed()) {
            continue;
        }
        let mine = hit.is_some_and(|first| first.ball == b.ball);
        let held = if mine {
            let p = polar(neck, way + shake, BITE);
            let k = 1.0 - s.on(2.0, 2.2);
            ((p.0 - b.at.0) * k, (p.1 - b.at.1) * k)
        } else {
            (0.12 * shaking * sin(s.t * 90.0), 0.0)
        };
        fx.pose(
            b.ball,
            Pose {
                off: if s.b < 2.2 { held } else { (0.0, 0.0) },
                roll: 75.0 * shake * if mine { 1.0 } else { 0.0 },
                squash: 0.3 * ring(s.since(2.1), 4.0, 0.45) - 0.24 * bump(seg(s.age, 0.0, 0.25)),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
}

/// What it leaves: its paws, there and back, and the furrow of its peg.
fn paws(fx: &mut Fx, s: &Strike) {
    if s.b < 2.3 {
        return;
    }
    let c = target(s);
    let (way, far) = (angle(s.me, c), dist(s.me, c));
    let mud = hex(0x4a2f33);
    let home = s.on(2.35, 3.7);
    let furrow: Vec<P> = (0..=12)
        .map(|i| f64::from(i) / 12.0 * home)
        .map(|u| off(c, way + PI, 2.2 + (far - 4.4).max(1.0) * u, 0.95 + 0.16 * sin(17.0 * u)))
        .collect();
    fx.stain().stroke(&furrow, 0.1, 0.14, mud, 0.5);
    let steps = ((far - 3.4) / 1.35).max(1.0) as u32;
    for i in 0..steps {
        let on = 2.0 + 1.35 * f64::from(i);
        if (on - 2.0) / (far - 3.4).max(1.0) > home {
            break;
        }
        let side = if i % 2 == 0 { 0.42 } else { -0.42 };
        let p = off(c, way + PI, on, side);
        let mut ink = fx.stain();
        ink.oval(p, 0.24, 0.3, way, mud, 0.55);
        for j in -1..=1 {
            ink.disc(
                off(p, way + PI, 0.42 - 0.07 * f64::from(j * j), 0.24 * f64::from(j)),
                0.115,
                mud,
                0.55,
            );
        }
    }
}

// ---- SKANK: a pile driver that does not keep the beat

/// How far up its ram goes, and how far to each side its two posts stand.
const DRAWN: f64 = 2.9;
const POST: f64 = 2.0;
/// When the frame stands, and when the cone comes.
const STANDS: f64 = -3.4;
const CONE: f64 = 3.0;

/// A traffic cone, its foot at `at`.
fn cone(fx: &mut Fx, at: P3, turn: f64, k: f64) {
    if k <= 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, turn).scaled(k, k));
    let q = |y: f64| 0.72 * (1.0 - y / 2.3);
    let part = |y0: f64, y1: f64| [(-q(y0), y0), (q(y0), y0), (q(y1), y1), (-q(y1), y1)];
    t.bar(-1.05, -0.2, 1.05, 0.16, TAR);
    t.slab(&part(0.1, 2.0), hex(0xff7a1e));
    t.slab(&part(0.62, 1.08), WHITE);
    t.slab(&part(1.42, 1.68), WHITE);
    fx.tool(t);
}

fn pile_driver(fx: &mut Fx, s: &Strike) {
    let own: Vec<&Blow> = s.blows.iter().filter(|b| b.kind == HitKind::Own).collect();
    // over whom it stands: where its next blow falls (it hops over to the next one if you are gone)
    let mut c = target(s);
    let mut hop = 0.0;
    for w in own.windows(2).filter(|w| dist(w[0].at, w[1].at) > 0.5) {
        let u = s.on(0.5 * w[0].slot as f64 + 0.15, 0.5 * w[1].slot as f64 - 0.25);
        if u > 0.0 {
            (c, hop) = (along(w[0].at, w[1].at, eio(u)), bump(u));
        }
    }
    // when it falls: on the one it only taps; then always when you do not expect it
    let falls: Vec<f64> = if own.is_empty() {
        vec![0.0, 0.5, 1.5]
    } else {
        own.iter().map(|b| 0.5 * b.slot as f64).collect()
    };
    let down = |d: f64| {
        let least = if d <= 0.0 { 1.0 } else { 1.12 };
        least * ei(s.on(d - 0.24, d)) * (1.0 - eo(s.on(d + 0.12, d + 0.42)))
    };
    let falling = falls.iter().map(|&d| down(d)).fold(0.0, f64::max);
    let winds = |b0: f64| eo(s.on(b0, b0 + 0.22));
    let drawn = (winds(-3.0) + winds(-2.0) + winds(-1.0)) / 3.0;
    // (on the beats on which nothing comes it only twitches)
    let twitch = [1.0, 2.0, 2.5]
        .into_iter()
        .map(|b0| 0.09 * bump(s.on(b0, b0 + 0.16)))
        .sum::<f64>();
    let up_by = 0.35 + (DRAWN - 0.35) * drawn;
    let high = up_by * (1.0 - falling - twitch);
    let comes = ei(s.on(-4.0, STANDS));
    let goes = ei(s.on(3.3, 3.9));
    let sky = -15.0 * (1.0 - comes + goes) - 2.2 * hop;
    let jolt = 0.14 * ring(s.since(STANDS), 4.0, 0.35);
    let o = (c.0, c.1 + sky + jolt);
    let deep = own.iter().filter(|b| b.landed() && b.slot > 0).count() as f64;
    let blow = own.iter().rev().find(|b| b.landed() && b.slot > 0);
    // the hole it is driven into, deeper with every blow
    if let Some(b) = blow {
        let k = (0.72 + 0.24 * deep) * (1.0 - s.on(3.75, 4.0));
        let grown = eo(seg(b.age, 0.0, 0.1));
        let k = if deep > 1.0 { lerp(0.96, k, grown) } else { k * grown };
        fx.cracks(
            b.at,
            2.6 + 0.9 * deep,
            9,
            eo(seg(b.age, 0.0, 0.12)),
            0.9 * (1.0 - s.on(3.4, 4.0)),
            s.seed,
        );
        if k > 0.1 {
            let mut t = Tool::new(Place::page(LOW));
            let rim: Vec<P> = (0..22)
                .map(|i| {
                    polar(
                        b.at,
                        f64::from(i) * TAU / 22.0,
                        k * (1.42 + 0.22 * rnd2(s.seed, 300 + i as u64)),
                    )
                })
                .collect();
            t.slab(&rim, hex(0xe9d9b8));
            t.slab(&rim.iter().map(|&p| along(b.at, p, 0.84)).collect::<Vec<P>>(), DARK)
                .flat();
            fx.tool(t);
        }
    }
    // the frame, seen from the side: two striped posts, a beam over them, a foot on each side
    let (y0, y1) = (o.1 + 1.55, o.1 - 7.4);
    let mut t = Tool::new(Place::page(LOW + 0.3));
    for x in [-POST, POST] {
        let (a, b) = (o.0 + x - 0.27, o.0 + x + 0.27);
        t.slab(&[(a, y1), (b, y1), (b, y0), (a, y0)], HAZARD);
        for i in 0..7 {
            let y = y1 + 0.35 + 1.25 * f64::from(i);
            t.slab(&[(a, y + 0.45), (b, y), (b, y + 0.6), (a, y + 1.05)], TAR)
                .flat();
        }
        t.slab(
            &[
                (a - 0.42, y0 - 0.1),
                (b + 0.42, y0 - 0.1),
                (b + 0.42, y0 + 0.35),
                (a - 0.42, y0 + 0.35),
            ],
            IRON_LO,
        );
    }
    t.slab(
        &[
            (o.0 - POST - 0.6, y1 - 0.45),
            (o.0 + POST + 0.6, y1 - 0.45),
            (o.0 + POST + 0.6, y1 + 0.2),
            (o.0 - POST - 0.6, y1 + 0.2),
        ],
        HAZARD,
    );
    fx.tool(t);
    // the ram on its cable
    let foot = o.1 - 1.0 - high;
    cable(fx, MID + 0.5, (o.0, y1), (o.0, foot - 2.4), 0.09);
    let mut t = Tool::new(Place::facing(up((o.0, foot), MID + 0.6), 0.0));
    for x in [-1.85, 1.85] {
        t.bar(x - 0.32, 1.1, x + 0.32, 2.0, IRON_LO);
    }
    t.dot((0.0, 2.75), 0.28, IRON).metal();
    t.slab(
        &[
            (-1.25, 0.5),
            (1.25, 0.5),
            (1.62, 1.0),
            (1.62, 2.3),
            (1.25, 2.65),
            (-1.25, 2.65),
            (-1.62, 2.3),
            (-1.62, 1.0),
        ],
        hex(0xd3dae8),
    );
    t.bar(-1.3, 0.0, 1.3, 0.55, hex(0xf6e6c4));
    t.bar(-1.62, 1.0, 1.62, 1.6, HAZARD);
    for i in 0..4 {
        let x = -1.5 + 0.82 * f64::from(i);
        t.slab(&[(x, 1.0), (x + 0.4, 1.0), (x + 0.72, 1.6), (x + 0.32, 1.6)], TAR)
            .flat();
    }
    for x in [-1.15, 1.15] {
        t.dot((x, 2.12), 0.17, IRON_LO).metal();
    }
    fx.tool(t);
    fx.dust((c.0 - POST, c.1 + 1.7), 1.2, s.since(STANDS) / 0.5, s.seed + 1);
    fx.dust((c.0 + POST, c.1 + 1.7), 1.2, s.since(STANDS) / 0.5, s.seed + 2);
    // tick; bam; bam
    for b in own.iter().filter(|b| b.landed()) {
        let hit = if b.slot == 0 {
            Hit {
                star: 0.0,
                light: 0.25,
                chips: 0.0,
                dust: 0.0,
                jolt: 0.15,
                col: None,
            }
        } else {
            Hit {
                star: 0.85,
                ..Hit::FULL
            }
        };
        // (from above, whatever way it came)
        land(fx, s, &Blow { way: PI / 2.0, ..**b }, &hit);
        if b.slot == 0 {
            fx.star(up((b.at.0, b.at.1 - 1.05), MID + 0.7), 0.7, CREAM, b.now, s.seed + 4);
        }
    }
    for b in s.blows.iter().filter(|b| b.landed() && b.kind != HitKind::Own) {
        land(fx, s, b, &Hit::FULL);
    }
    // the shooter pulls the ram up, a pull a beat
    fx.pose(
        s.who,
        Pose {
            off: polar(
                (0.0, 0.0),
                s.way + PI,
                0.35 * [-3.0, -2.0, -1.0]
                    .into_iter()
                    .map(|b0| bump(s.on(b0, b0 + 0.4)))
                    .sum::<f64>(),
            ),
            ..Pose::REST
        },
    );
    // the cone, last of all
    let puts = s.on(CONE - 0.45, CONE);
    let sits = own.last().map_or(c, |b| b.at);
    let last_gone = own.last().is_none_or(|b| b.popped);
    if puts > 0.0 {
        let p = if last_gone {
            (sits.0, sits.1 + 0.5)
        } else {
            (sits.0, sits.1 - 0.42)
        };
        let wobble = 0.22 * ring(s.since(CONE), 3.0, 0.6);
        cone(
            fx,
            up((p.0, p.1 - 9.0 * (1.0 - ei(puts))), MID + 0.5),
            wobble,
            if last_gone { 1.35 } else { 1.0 } * (1.0 - 0.9 * s.on(3.7, 4.0)),
        );
        fx.star(up((p.0 - 0.9, p.1), MID + 0.4), 0.6, CREAM, s.since(CONE), s.seed + 6);
    }
    // it knows how music goes: it ducks at every beat
    let Some(b) = own.first() else { return };
    if own.iter().any(|o| o.ball == b.ball && o.popped && o.landed()) {
        return;
    }
    let braces = |b0: f64, k: f64| k * bump(s.on(b0 - 0.2, b0 + 0.24));
    let ducks = braces(-3.0, 0.45)
        + braces(-2.0, 0.6)
        + braces(-1.0, 0.8)
        + braces(0.0, 1.0)
        + braces(1.0, 1.0)
        + braces(2.0, 0.9)
        + braces(2.5, 0.8)
        + braces(3.0, 0.4);
    let relief = bump(s.on(0.18, 0.42)) + bump(s.on(1.16, 1.4));
    let bams = own
        .iter()
        .filter(|o| o.slot > 0 && o.ball == b.ball)
        .map(|o| ring(o.age.max(-1.0), 3.0, 0.45) * if o.landed() { 1.0 } else { 0.0 })
        .sum::<f64>();
    let pressed = own
        .iter()
        .filter(|o| o.slot > 0 && o.ball == b.ball && o.landed())
        .count() as f64;
    let rises = s.on(3.6, 3.95);
    fx.pose(
        b.ball,
        Pose {
            off: (
                0.04 * sin(s.t * 75.0) * ducks,
                0.34 * ducks + 0.14 * pressed * (1.0 - rises),
            ),
            squash: -0.32 * ducks - 0.4 * bams + 0.1 * relief,
            way: PI / 2.0,
            size: (1.0 - 0.07 * pressed * (1.0 - rises)) * (1.0 + 0.05 * relief),
            ..Pose::REST
        },
    );
}

/// What it leaves: the prints of its two feet, and the cracks out of the hole.
fn driven(fx: &mut Fx, s: &Strike) {
    let own = |b: &&Blow| b.kind == HitKind::Own && b.slot > 0 && b.landed();
    let Some(b) = s.blows.iter().rfind(own) else { return };
    let (c, k) = (b.at, eo(seg(b.age, 0.0, 0.2)));
    for x in [-POST, POST] {
        let (x0, x1, y0, y1) = (c.0 + x - 0.69, c.0 + x + 0.69, c.1 + 1.45, c.1 + 1.9);
        fx.press(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)], 0.7 * k);
    }
    fx.cracks(c, 3.4, 10, k, 0.55, s.seed);
}

// ---- CABLE SNAP: a house front, and whoever stands in its windows

/// How big the iron ball is that comes for the house.
const LOAD: f64 = 1.75;
/// When it goes over you, when it is heard to hit something, when the house begins to tip, and when it lies.
const OVER: f64 = -3.5;
const CRUNCH: f64 = -3.0;
const TIPS: f64 = -2.65;
const LIES: f64 = -1.5;
/// When the cable goes.
const SNAPS: f64 = -0.5;
/// When the door opens, and when the house gets up again.
const DOOR: f64 = 2.0;
const RISES: f64 = 3.0;

const BRICK: Col = hex(0xb8402e);
const JOINT: Col = hex(0x7d2a24);
const STONE: Col = hex(0xf6e6c4);
const SHUTTER: Col = hex(0x2f9e62);
const SLAT: Col = hex(0x1d6f46);
const SLATE: Col = hex(0x5d72a6);
const CLAY: Col = hex(0xe07a3a);
const DOORS: Col = hex(0x2f6fc4);
const DARK: Col = hex(0x1d1220);
const LEAF: Col = hex(0x4db05a);

/// An open window: whose it is, its middle, and half its opening.
struct Window {
    ball: usize,
    at: P,
    half: P,
}

/// The front of a house as it lies on the page, its foot at the page's lower edge.
struct Front {
    /// Its left side, its right side, its eaves and its foot.
    x0: f64,
    x1: f64,
    top: f64,
    foot: f64,
    /// Where an enemy stands there is an open window; the others are shut (their middles).
    open: Vec<Window>,
    shut: Vec<P>,
    /// The front door's middle, across.
    door: f64,
}

/// The iron ball's way over the page: over you at [`OVER`], and out below.
fn misses(s: &Strike, f: &Front, u: f64) -> P {
    let c = target(s);
    let a = (s.me.0 + 1.5 * s.dir(), s.me.1.min(c.1) - 13.0);
    let z = (f.middle(), f.foot + 7.0);
    // (a bend that goes through the enemy half way)
    let b = (2.0 * c.0 - 0.5 * (a.0 + z.0), 2.0 * c.1 - 0.5 * (a.1 + z.1));
    along(along(a, b, u), along(b, z, u), u)
}

impl Front {
    fn of(s: &Strike) -> Front {
        let c = target(s);
        let at: Vec<(usize, P)> = if s.foes.is_empty() {
            vec![(usize::MAX, c)]
        } else {
            s.foes.iter().map(|f| (f.ball, f.at)).collect()
        };
        let open: Vec<Window> = at
            .iter()
            .map(|&(ball, p)| {
                // as big as its mat, but where two stand close no window goes into the next
                let mut half = (1.66, 1.7);
                for &(_, q) in at.iter().filter(|o| o.0 != ball) {
                    let (dx, dy) = ((q.0 - p.0).abs(), (q.1 - p.1).abs());
                    if dy >= dx {
                        half.1 = f64::min(half.1, 0.5 * dy - 0.4);
                    } else {
                        half.0 = f64::min(half.0, 0.5 * dx - 0.35);
                    }
                }
                Window {
                    ball,
                    at: p,
                    half: (half.0.max(1.0), half.1.max(1.0)),
                }
            })
            .collect();
        let most = |f: &dyn Fn(P) -> f64| at.iter().map(|a| f(a.1)).fold(f64::NEG_INFINITY, f64::max);
        let (left, right) = (-most(&|p| -p.0), most(&|p| p.0));
        let wide = (right - left + 7.0).max(10.0);
        let mid = 0.5 * (left + right);
        let (x0, x1) = (mid - 0.5 * wide, mid + 0.5 * wide);
        let foot = (s.page.1 + 0.9).max(most(&|p| p.1) + 3.2);
        let top = (-most(&|p| -p.1) - 2.9).min(foot - 11.0);
        let free = |q: P, w: f64, h: f64| at.iter().all(|&(_, p)| (p.0 - q.0).abs() > w || (p.1 - q.1).abs() > h);
        // the door is where there is most room for it
        let room = |x: f64| {
            at.iter()
                .map(|&(_, p)| (p.0 - x).abs() + 2.0 * (foot - 3.8 - p.1).max(0.0))
                .fold(f64::INFINITY, f64::min)
        };
        let door = [x1 - 2.5, x0 + 2.5]
            .into_iter()
            .fold(mid, |best, x| if room(x) > room(best) + 0.2 { x } else { best });
        let mut shut: Vec<P> = Vec::new();
        for i in 0..5 {
            let y = top + 2.3 + 3.9 * f64::from(i);
            for x in [x0 + 2.3, x1 - 2.3, mid] {
                let beside = shut.iter().all(|q| (q.0 - x).abs() > 3.6 || (q.1 - y).abs() > 3.0);
                if y < foot - 1.8 && free((x, y), 4.3, 3.35) && beside && ((x - door).abs() > 2.9 || y < foot - 5.6) {
                    shut.push((x, y));
                }
            }
        }
        Front {
            x0,
            x1,
            top,
            foot,
            open,
            shut,
            door,
        }
    }

    fn middle(&self) -> f64 {
        0.5 * (self.x0 + self.x1)
    }

    /// Where its own point `p` is while it is down by `lies` (0 it stands on its foot, seen from above, 1 it lies): what is
    /// up in the air is nearer to the eye, and wider.
    fn at(&self, p: P, lies: f64) -> P {
        let (up, flat) = (cos(PI / 2.0 * lies), sin(PI / 2.0 * lies));
        let high = self.foot - p.1;
        let near = 1.0 + 0.03 * high * up;
        (
            self.middle() + (p.0 - self.middle()) * near,
            self.foot - high * flat * (0.75 + 0.25 * near),
        )
    }
}

/// The front of the house, down by `lies`: `opens` says how far each open window's two shutters stand open (1 flat to the wall, -1
/// shut), `door` how far the door does, `pot` whether the chimney still has its pot.
fn front(fx: &mut Fx, f: &Front, lies: f64, h: f64, opens: impl Fn(&Window) -> P, door: f64, pot: bool) {
    let mut t = Tool::new(Place::page(h));
    let q = |x: f64, y: f64| f.at((x, y), lies);
    let rect = |x0: f64, y0: f64, x1: f64, y1: f64| vec![q(x0, y0), q(x1, y0), q(x1, y1), q(x0, y1)];
    // a plate with holes in it: out to each hole, round it, and back the same way
    let holed = |out: Vec<P>, holes: &[Vec<P>]| -> Vec<P> {
        let mut pts = out.clone();
        pts.push(out[0]);
        for hole in holes {
            pts.extend(hole.iter().copied());
            pts.push(hole[0]);
            pts.push(out[0]);
        }
        pts
    };
    let hole = |w: &Window, by: f64| {
        rect(
            w.at.0 - w.half.0 - by,
            w.at.1 - w.half.1 - by,
            w.at.0 + w.half.0 + by,
            w.at.1 + w.half.1 + by,
        )
    };
    // its thickness, seen from above as long as it stands
    let thick = 0.55 * cos(PI / 2.0 * lies);
    if thick > 0.05 {
        let (a, b) = (q(f.x0 - 0.3, f.top), q(f.x1 + 0.3, f.top));
        t.slab(&[a, b, (b.0, b.1 - thick), (a.0, a.1 - thick)], mix(BRICK, INK, 0.4));
    }
    // the roof and its chimney
    let c = f.x1 - 3.0;
    if pot {
        t.slab(&rect(c - 0.42, f.top - 4.1, c + 0.42, f.top - 3.0), CLAY);
        t.slab(&rect(c - 0.55, f.top - 4.25, c + 0.55, f.top - 3.9), CLAY);
    }
    t.slab(&rect(c - 0.75, f.top - 3.1, c + 0.75, f.top - 0.6), BRICK);
    t.slab(&rect(c - 0.95, f.top - 3.3, c + 0.95, f.top - 2.8), STONE);
    t.slab(
        &[
            q(f.x0 - 0.55, f.top),
            q(f.x0 + 1.3, f.top - 2.3),
            q(f.x1 - 1.3, f.top - 2.3),
            q(f.x1 + 0.55, f.top),
        ],
        SLATE,
    );
    for i in 1..3 {
        let (u, y) = (0.6 * f64::from(i), f.top - 0.77 * f64::from(i));
        t.slab(&rect(f.x0 + u, y - 0.05, f.x1 - u, y + 0.05), mix(SLATE, INK, 0.45))
            .flat();
    }
    // the wall
    let holes: Vec<Vec<P>> = f.open.iter().map(|w| hole(w, 0.0)).collect();
    let wall = holed(rect(f.x0, f.top, f.x1, f.foot), &holes);
    t.slab(&wall, BRICK);
    t.slab(&wall, BRICK).flat();
    let through = |x0: f64, x1: f64, y: f64| {
        f.open
            .iter()
            .any(|w| (w.at.1 - y).abs() < w.half.1 + 0.1 && x1 > w.at.0 - w.half.0 && x0 < w.at.0 + w.half.0)
    };
    let rows = ((f.foot - f.top) / 0.92) as i32;
    for i in 1..rows {
        let y = f.foot - 0.92 * f64::from(i);
        // a course of bricks, broken off where a window is
        let mut cuts: Vec<f64> = vec![f.x0];
        let mut by: Vec<&Window> = f.open.iter().filter(|w| (w.at.1 - y).abs() < w.half.1 + 0.05).collect();
        by.sort_by(|a, b| a.at.0.total_cmp(&b.at.0));
        for w in by {
            cuts.extend([w.at.0 - w.half.0, w.at.0 + w.half.0]);
        }
        cuts.push(f.x1);
        for c in cuts.as_chunks::<2>().0.iter().filter(|c| c[1] > c[0]) {
            t.slab(&rect(c[0], y - 0.03, c[1], y + 0.03), JOINT).flat();
        }
        for j in 0..5 {
            let x = f.x0 + 1.6 + 2.0 * f64::from(j) + if i % 2 == 0 { 1.0 } else { 0.0 };
            if x < f.x1 - 1.0 && !through(x - 0.1, x + 0.1, y + 0.46) {
                t.slab(&rect(x - 0.03, y, x + 0.03, y + 0.92), JOINT).flat();
            }
        }
    }
    // the corner stones, long and short by turns
    for i in 0..(rows / 2) {
        let y = f.foot - 1.84 * f64::from(i);
        for (x, way) in [(f.x0, 1.0), (f.x1, -1.0)] {
            let (a, b) = (x - 0.12 * way, x + 0.8 * way);
            t.slab(&rect(a.min(b), y - 0.92, a.max(b), y - 0.08), STONE);
        }
    }
    // the shut windows
    let leaf = |t: &mut Tool, x0: f64, x1: f64, y0: f64, y1: f64| {
        if (x1 - x0).abs() < 0.08 {
            return;
        }
        t.slab(&rect(x0.min(x1), y0, x0.max(x1), y1), SHUTTER);
        for i in 0..4 {
            let y = lerp(y0, y1, (f64::from(i) + 0.75) / 4.4);
            t.slab(
                &rect(
                    lerp(x0, x1, 0.16).min(lerp(x0, x1, 0.84)),
                    y - 0.09,
                    lerp(x0, x1, 0.16).max(lerp(x0, x1, 0.84)),
                    y + 0.09,
                ),
                SLAT,
            )
            .flat();
        }
    };
    for &(x, y) in &f.shut {
        t.slab(&rect(x - 1.25, y - 1.5, x + 1.25, y + 1.5), STONE);
        for way in [-1.0, 1.0] {
            leaf(&mut t, x + 0.05 * way, x + 1.0 * way, y - 1.25, y + 1.25);
        }
    }
    // the door
    let (x, y) = (f.door, f.foot);
    t.slab(&rect(x - 1.5, y - 4.3, x + 1.5, y), STONE);
    t.slab(&rect(x - 1.15, y - 3.95, x + 1.15, y), DARK).flat();
    let swing = 1.0 - 1.35 * door;
    let (a, b) = (x - 1.15, x - 1.15 + 2.3 * swing);
    if swing.abs() > 0.08 {
        t.slab(
            &rect(a.min(b), y - 3.95, a.max(b), y),
            if swing > 0.0 { DOORS } else { mix(DOORS, INK, 0.4) },
        );
        if swing > 0.3 {
            for (y0, y1) in [(-3.55, -2.2), (-1.8, -0.4)] {
                t.slab(
                    &rect(lerp(a, b, 0.2), y + y0, lerp(a, b, 0.8), y + y1),
                    mix(DOORS, WHITE, 0.35),
                );
            }
            t.dot(q(lerp(a, b, 0.88), y - 1.95), 0.17, HAZARD);
        }
    }
    // the open ones: frame, sill, flowers, shutters
    for w in &f.open {
        let (l, r) = (w.at.0 - w.half.0, w.at.0 + w.half.0);
        let (o, u) = (w.at.1 - w.half.1, w.at.1 + w.half.1);
        t.slab(&holed(hole(w, 0.26), &[hole(w, 0.0)]), WHITE);
        let (v0, v1) = opens(w);
        for (x, way, v) in [(l, -1.0, v0), (r, 1.0, v1)] {
            if v >= 0.0 {
                leaf(&mut t, x + 0.24 * way, x + way * (0.24 + 1.05 * v), o - 0.1, u + 0.1);
            } else {
                leaf(&mut t, x, x + way * v * (w.half.0 - 0.04), o, u);
            }
        }
        t.slab(&rect(l - 0.1, u + 0.05, r + 0.1, u + 0.62), hex(0x9a5228));
        for i in 0..5 {
            let p = q(lerp(l + 0.2, r - 0.2, f64::from(i) / 4.0), u + 0.02);
            t.dot(p, 0.27, [hex(0xff7fb0), WHITE, HAZARD][i as usize % 3]);
        }
    }
    fx.tool(t);
}

/// A flower: `k` big, its stalk down from it along `turn`.
fn daisy(fx: &mut Fx, at: P3, turn: f64, k: f64, pot: bool) {
    let mut t = Tool::new(Place::facing(at, turn).scaled(k, k));
    t.rod((0.0, -0.2), (0.1, 0.95), 0.09 * k, LEAF);
    t.slab(&[(0.05, 0.3), (0.55, 0.62), (0.5, 0.25)], LEAF);
    for i in 0..6 {
        t.dot(polar((0.1, 1.25), f64::from(i) * TAU / 6.0, 0.3), 0.25 * k, WHITE);
    }
    t.dot((0.1, 1.25), 0.2 * k, HAZARD);
    if pot {
        t.slab(&[(-0.5, 0.0), (0.5, 0.0), (0.34, -0.95), (-0.34, -0.95)], CLAY);
        t.bar(-0.62, -0.12, 0.62, 0.22, mix(CLAY, WHITE, 0.25));
    }
    fx.tool(t);
}

/// The chimney's pot, upside down or not.
fn chimney_pot(fx: &mut Fx, at: P3, turn: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, turn).scaled(k, k));
    t.slab(&[(-0.62, -0.7), (0.62, -0.7), (0.5, 0.75), (-0.5, 0.75)], CLAY);
    t.bar(-0.78, -0.95, 0.78, -0.55, mix(CLAY, WHITE, 0.3));
    t.bar(-0.66, 0.62, 0.66, 0.95, mix(CLAY, WHITE, 0.3));
    t.bar(-0.55, -0.1, 0.55, 0.12, mix(CLAY, INK, 0.35)).flat();
    fx.tool(t);
}

/// Whether a piece of the house hits it with the blow `b`: the splash of the crash, and the note that rings after it.
fn flies_off(b: &Blow) -> bool {
    b.i > 0
        && matches!(
            b.kind,
            HitKind::Splash | HitKind::Ring | HitKind::Own | HitKind::Chord(_)
        )
}

/// Where the iron ball comes down: on the window's upper edge, so that one sees whom it hits.
fn lands(s: &Strike) -> P {
    let c = target(s);
    (c.0, c.1 - LOAD - 0.7)
}

fn cable_snap(fx: &mut Fx, s: &Strike) {
    let f = Front::of(s);
    let rest = lands(s);
    let c = target(s);
    let hit = s.blows.first();
    let gone = hit.is_some_and(|b| b.popped && b.landed());
    // the house: a line at the page's edge, floor after floor over the page, flat; and up again at the end
    let falls = s.on(TIPS, LIES);
    let lies = if s.b < LIES {
        0.015 + 0.985 * ei(falls)
    } else {
        // (slower and slower: the page's lower edge is dark, and a red wall gone from it at once is a flash)
        let u = s.on(RISES, 3.95);
        let u = u * (1.6 - 0.6 * u);
        1.0 - 0.985 * u * u * (3.0 - 2.0 * u)
    };
    let there = s.b >= TIPS - 0.15 && s.b < 4.05;
    let flat = s.b >= LIES && s.b < RISES;
    let above = s.blows.iter().find(|b| b.above && flies_off(b));
    if there {
        let peeps = eo(s.on(TIPS - 0.15, TIPS + 0.1)) * (1.0 - s.on(3.88, 4.05));
        let mut g = Front::of(s);
        g.foot += 1.2 * (1.0 - peeps);
        let h = if flat {
            LOW
        } else {
            MID + 0.5 + 3.0 * cos(PI / 2.0 * lies)
        };
        let mine = hit.map(|b| b.ball);
        let opens = |w: &Window| {
            let shivers = 0.12 * ring(s.since(LIES), 5.0, 0.6);
            if mine == Some(w.ball) && gone {
                // nobody looks out any more: clack, clack
                let shut = |b0: f64| 1.0 - 2.0 * ei(s.on(b0 - 0.3, b0)) + 0.14 * ring(s.since(b0), 3.0, 0.25);
                (shut(1.0), shut(1.5))
            } else if mine == Some(w.ball) {
                // one of them squeaks
                (
                    0.95 - shivers,
                    0.92 + shivers - 0.5 * bump(s.on(-1.25, -0.7)) - 0.35 * eo(s.on(0.0, 0.2)),
                )
            } else {
                (0.95 - shivers, 0.95 + shivers)
            }
        };
        let door = eo(s.on(DOOR, DOOR + 0.15)) * (1.0 - ei(s.on(2.85, 3.0)));
        let pot = above.is_none_or(|b| s.b < 0.5 * b.slot as f64 - 0.6);
        front(fx, &g, lies, h, opens, door, pot);
        // the dog of the house has a look at it
        let looks = pop(s.on(DOOR + 0.1, DOOR + 0.3)) * (1.0 - ei(s.on(2.68, 2.88)));
        if looks > 0.05 && flat {
            let neck = (f.door, f.foot - 2.0);
            let to = angle(neck, c);
            dog(
                fx,
                up(neck, LOW + 0.2),
                to,
                0.15 + 0.75 * bump(s.on(DOOR + 0.3, DOOR + 0.65)),
                0.7 * looks,
                1.0,
            );
        }
    }
    // crunch: something there has been hit
    for (i, x) in [-3.6, -1.2, 1.2, 3.6].into_iter().enumerate() {
        let u = s.since(CRUNCH + 0.05 * i as f64) / 0.6;
        fx.dust((f.middle() + x, f.foot - 0.6), 2.0, u, s.seed + 70 + i as u64);
    }
    if s.b < TIPS + 0.3 {
        fx.star(
            up((f.middle(), f.foot - 0.3), MID),
            2.6,
            SILVER,
            s.since(CRUNCH),
            s.seed + 74,
        );
        fx.chips(
            up((f.middle(), f.foot - 0.5), MID),
            Some(-PI / 2.0),
            s.since(CRUNCH),
            0.9,
            12,
            9.0,
            BRICK,
            s.seed + 75,
        );
    }
    if flat {
        // it is dark inside
        for w in &f.open {
            let (a, b) = (
                (w.at.0 - w.half.0, w.at.1 - w.half.1),
                (w.at.0 + w.half.0, w.at.1 + w.half.1),
            );
            fx.paper().poly(&[a, (b.0, a.1), b, (a.0, b.1)], DARK, 0.92);
        }
    }
    if s.b < LIES {
        fx.ripple(
            (f.middle(), f.foot),
            12.0 * eo(seg(s.since(CRUNCH), 0.0, 0.7)),
            1.2,
            3.0,
            0.35 * fade(s.since(CRUNCH), 0.7),
        );
    }
    // and down: the dust of it all round
    let slaps = s.since(LIES);
    if slaps > 0.0 && slaps < 1.0 {
        let (w, hh) = (0.5 * (f.x1 - f.x0), 0.5 * (f.foot - f.top));
        let mid = (f.middle(), 0.5 * (f.top + f.foot));
        for i in 0..14u64 {
            let a = i as f64 * TAU / 14.0;
            let (ca, sa) = (cos(a), sin(a));
            let k = 1.0 / (ca.abs() / w).max(sa.abs() / hh);
            let p = (
                mid.0 + ca * k + 1.2 * ca * eo(seg(slaps, 0.0, 0.6)),
                mid.1 + sa * k + 1.2 * sa * eo(seg(slaps, 0.0, 0.6)),
            );
            fx.dust(p, 1.7, (slaps - 0.02 * rnd(s.seed, i)) / 0.5, s.seed + 80 + i);
        }
        fx.ripple(
            mid,
            6.0 + 12.0 * eo(seg(slaps, 0.0, 0.7)),
            1.6,
            2.0,
            0.4 * fade(slaps, 0.7),
        );
    }
    // the iron ball: over you and away; then back, on what is left of its cable
    let side = |x: f64| {
        let p = (c.0 + x, c.1 - 3.6);
        let near = |o: &Stand| if dist(o.at, c) < 0.5 { 99.0 } else { dist(o.at, p) };
        s.foes.iter().map(near).fold(3.4, f64::min)
    };
    let hangs = (
        c.0 + if side(3.7 * s.dir()) >= side(-3.7 * s.dir()) {
            3.7
        } else {
            -3.7
        } * s.dir(),
        c.1 - 3.6,
    );
    let swing = eo(s.on(-1.15, -0.72));
    let drops = ei(s.on(SNAPS + 0.05, 0.0));
    let (at, h) = if s.b < -2.6 {
        let u = s.on(-4.0, -3.0);
        (misses(s, &f, u), MID + 1.4 + 4.0 * (2.0 * u - 1.0).abs())
    } else if s.age < 0.0 {
        let from = (hangs.0 + 9.0 * (hangs.0 - c.0).signum(), hangs.1 + 7.0);
        let sway = 0.35 * sin(PI * 1.6 * (s.b + 0.72)) * s.on(-0.8, -0.7);
        let hang = (lerp(from.0, hangs.0, swing) + sway, lerp(from.1, hangs.1, swing));
        (along(hang, rest, drops), lerp(HIGH - 1.0, MID, drops))
    } else {
        let lifts = ei(s.on(2.7, 3.3));
        (
            (rest.0, rest.1 + 0.12 * eo(seg(s.age, 0.0, 0.1)) - 20.0 * lifts),
            LOW + 0.1,
        )
    };
    let eye = (
        at.0,
        at.1 - 1.3 * LOAD * if s.age < 0.0 { 1.0 + 0.075 * (h - MID) } else { 1.0 },
    );
    let shows = s.b < -2.9 || s.b > -1.15;
    if shows {
        if s.b < SNAPS {
            cable(fx, h - 0.02, (eye.0 + 0.25 * (c.0 - eye.0), eye.1 - 24.0), eye, 0.13);
        } else if s.age <= 0.0 {
            // what is left on the ball whips after it
            let tail: Vec<(P, f64)> = (0..=10)
                .map(|i| f64::from(i) / 10.0)
                .map(|u| ((eye.0 + 0.9 * u * sin(8.0 * u + 24.0 * s.b), eye.1 - 3.6 * u), 0.11))
                .collect();
            fx.band(h - 0.02, tail, IRON_LO, 0.3, true, 1.0);
            let k = s.on(SNAPS, 0.0);
            fx.streaks(
                up((at.0, at.1 - LOAD), h),
                angle(at, hangs),
                5.0 * k,
                2.6,
                IRON,
                0.8 * k,
            );
        } else if s.b > 2.55 {
            // somebody has thrown a new cable down for it
            let down = eo(s.on(2.55, 2.7));
            cable(
                fx,
                LOW + 0.08,
                (eye.0, eye.1 - 26.0),
                (eye.0, eye.1 - 14.0 * (1.0 - down)),
                0.13,
            );
        }
        iron_ball(fx, up(at, h), LOAD, true);
    }
    // ping: its two ends curl away
    let since = s.since(SNAPS);
    let u = seg(since, 0.0, 0.5);
    if u > 0.0 && u < 1.0 {
        let p = (hangs.0, hangs.1 - 1.9 * LOAD);
        for x in [-1.0, 1.0] {
            let curl: Vec<(P, f64)> = (0..=8)
                .map(|j| f64::from(j) / 8.0)
                .map(|v| {
                    (
                        polar(
                            (p.0 + x * 0.3, p.1 + x * 0.4),
                            -x * PI / 2.0 + x * 3.6 * v * eo(u),
                            1.8 * v,
                        ),
                        0.11 * (1.0 - 0.5 * v),
                    )
                })
                .collect();
            fx.band(HIGH, curl, IRON, 0.4, true, 1.0);
        }
        fx.star(up(p, HIGH), 1.6, SILVER, since, s.seed + 3);
    }
    if s.age <= 0.0 {
        let push = bump(s.on(-4.0, -3.6));
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), s.way, 0.6 * push),
                lift: 0.6 * bump(s.on(CRUNCH, CRUNCH + 0.4)),
                ..Pose::REST
            },
        );
        for w in &f.open {
            let mine = hit.is_some_and(|b| b.ball == w.ball);
            // it ducks, as it has learnt; it hears something; something grows over it; and nothing has happened to it
            let ducks = if mine {
                bump(s.on(OVER - 0.35, OVER + 0.35))
            } else {
                0.0
            };
            let hears = bump(s.on(CRUNCH, CRUNCH + 0.4));
            let fear = s.on(-2.3, -1.9) * (1.0 - s.on(LIES, LIES + 0.1));
            let left = bump(s.on(-1.25, -0.9));
            let right = bump(s.on(-0.92, -0.58));
            let up = if mine {
                eo(s.on(SNAPS, SNAPS + 0.12)) * (1.0 - s.on(-0.03, 0.0))
            } else {
                0.0
            };
            fx.pose(
                w.ball,
                Pose {
                    off: (
                        0.3 * (right - left) + 0.05 * sin(s.t * 80.0) * (fear + up),
                        0.4 * ducks - 0.18 * up,
                    ),
                    lift: 0.5 * hears + 0.8 * bump(s.on(LIES, LIES + 0.32)),
                    squash: -0.42 * ducks - 0.14 * fear,
                    way: PI / 2.0,
                    roll: 26.0 * (right - left) + 10.0 * hears,
                    size: 1.0 + 0.07 * up,
                    ..Pose::REST
                },
            );
        }
        return;
    }
    // what flies off the house on its own: a flower pot from the sill, and last of all the pot of the chimney
    for b in s.blows.iter().filter(|b| flies_off(b)) {
        let on = b.landed();
        let whole = 0.5 * b.slot as f64 * s.beat;
        let keeps = 1.0 - ei(s.on(3.1, 3.4));
        if b.above {
            let long = (0.6 * s.beat).min(whole);
            let u = seg(b.age, -long, 0.0);
            if u <= 0.0 {
                continue;
            }
            let from = (f.x1 - 3.0, f.top - 3.6);
            let head = (b.at.0 - 0.3, b.at.1 - 1.15);
            if !on {
                chimney_pot(
                    fx,
                    up(along(from, head, eio(u)), MID + 5.0 * bump(0.5 + 0.5 * u) + 1.0),
                    6.0 * u,
                    1.0,
                );
            } else {
                let rocks = 0.3 * ring(b.age, 3.0, 0.7);
                let p = if b.popped { (b.at.0, b.at.1 + 0.2) } else { head };
                chimney_pot(
                    fx,
                    up(p, MID + 0.5),
                    if b.popped { rocks } else { -0.28 + rocks },
                    0.95 * keeps,
                );
                for i in 0..3u64 {
                    let v = b.now / 0.8 - 0.25 * i as f64;
                    if v > 0.0 && v < 1.0 {
                        fx.puff(
                            up((p.0 + 0.3 * i as f64 - 0.3, p.1 - 1.2 - 1.8 * v), MID + 0.6),
                            0.5 + 0.5 * v,
                            hex(0x6a5a66),
                            v,
                            s.seed + 40 + i,
                        );
                    }
                }
            }
        } else {
            let sill = (c.0, c.1 + 1.9);
            let long = whole - 0.05;
            let u = seg(b.age, -long, 0.0);
            let way = angle(sill, b.at);
            let to = polar(b.at, way, -1.35);
            if !on {
                daisy(
                    fx,
                    up(along(sill, to, u), MID + 0.8 + 2.4 * bump(u)),
                    7.0 * u,
                    1.0,
                    true,
                );
            } else {
                fx.chips(
                    up(b.rim, MID),
                    Some(way + PI),
                    b.age,
                    0.8,
                    7,
                    6.0,
                    CLAY,
                    s.seed + 50 + b.i as u64,
                );
                fx.chips(
                    up(b.rim, MID),
                    None,
                    b.age,
                    0.7,
                    6,
                    4.0,
                    hex(0x5a3322),
                    s.seed + 60 + b.i as u64,
                );
                // the flower stays, on its head or where it was
                let p = if b.popped {
                    (b.at.0, b.at.1 + 0.4)
                } else {
                    (b.at.0 - 0.25, b.at.1 - 0.85)
                };
                daisy(
                    fx,
                    up(
                        (
                            p.0,
                            p.1 - if above.is_some_and(|o| o.ball == b.ball && o.landed()) {
                                0.7
                            } else {
                                0.0
                            },
                        ),
                        MID + 0.4,
                    ),
                    -0.25 + 0.35 * ring(b.age, 3.0, 0.8) + 0.12 * sin(5.0 * s.t),
                    0.95 * keeps,
                    false,
                );
            }
        }
    }
    // crash: the wall round it cracks, dust, and bricks
    if s.b < RISES {
        fx.chips(
            up((rest.0, rest.1 + LOAD), MID),
            None,
            s.age,
            0.9,
            10,
            7.0,
            BRICK,
            s.seed + 5,
        );
    }
    for i in 0..7u64 {
        let a = PI + i as f64 * PI / 6.0;
        let since = s.now - 0.06 * (1.0 - (-sin(a)));
        fx.dust(
            polar(rest, a, LOAD + 0.3 + 1.2 * eo(seg(since, 0.0, 0.5))),
            1.3,
            since / 0.8,
            s.seed + 20 + i,
        );
    }
    // its cable comes down after it, coil by coil
    let off_with = 20.0 * ei(s.on(2.7, 3.3));
    let lying = (at.0, rest.1 - 0.35 * LOAD - off_with);
    for i in 0..4 {
        let b0 = 0.75 + 0.33 * f64::from(i);
        let u = ei(s.on(b0 - 0.35, b0));
        if u <= 0.0 {
            continue;
        }
        let o = (
            lying.0 + 0.3 * rnd(s.seed, 40 + i as u64) - 0.15,
            lying.1 - 0.22 * f64::from(i) - 9.0 * (1.0 - u),
        );
        let r = 1.0 - 0.1 * f64::from(i);
        let sag = 1.0 + 0.15 * ring(s.since(b0), 4.0, 0.3);
        let coil: Vec<(P, f64)> = (0..=20)
            .map(|j| f64::from(j) * TAU / 20.0)
            .map(|a| ((o.0 + r * sag * cos(a), o.1 + 0.42 * r * sin(a)), 0.12))
            .collect();
        fx.band(LOW + 0.12 + 0.02 * f64::from(i), coil, IRON_LO, 0.3, true, 1.0);
    }
    if let Some(b) = hit.filter(|b| b.landed() && !b.popped) {
        // wedged in under it, till it is gone
        let flat = 0.36 * (1.0 - pop(s.on(2.85, 3.2)));
        fx.pose(
            b.ball,
            Pose {
                squash: -flat + 0.12 * ring(s.age, 5.0, 0.4) + 0.25 * ring(s.since(3.2), 4.0, 0.4),
                way: PI / 2.0,
                off: (0.0, 0.2 * (1.0 - s.on(2.85, 3.1))),
                lift: 0.9 * bump(s.on(2.9, 3.3)),
                ..Pose::REST
            },
        );
    }
}

/// What it leaves: the dent, the cracks out of it, and the red dust of the bricks, but not where there was a window.
fn crater(fx: &mut Fx, s: &Strike) {
    if s.b < 0.0 {
        return;
    }
    if s.b > RISES {
        let f = Front::of(s);
        let mut dust = vec![
            (f.x0, f.top),
            (f.x1, f.top),
            (f.x1, s.page.1),
            (f.x0, s.page.1),
            (f.x0, f.top),
        ];
        let door = (f.door, f.foot - 1.9);
        for (at, half) in f.open.iter().map(|w| (w.at, w.half)).chain([(door, (1.15, 2.0))]) {
            let (l, r, o, u) = (
                at.0 - half.0,
                at.0 + half.0,
                at.1 - half.1,
                (at.1 + half.1).min(s.page.1),
            );
            dust.extend([(l, o), (r, o), (r, u), (l, u), (l, o), (f.x0, f.top)]);
        }
        fx.stain().poly(&dust, BRICK, 0.2);
    }
    let rest = lands(s);
    let round: Vec<P> = (0..18).map(|i| polar(rest, f64::from(i) * TAU / 18.0, 1.2)).collect();
    fx.press(&round, 0.8 * s.on(0.0, 0.3));
    fx.cracks(rest, 3.6, 9, eo(seg(s.now, 0.0, 0.12)), 0.5, s.seed + 5);
}

/// The giant magnet that fetches it, its poles at `at`.
fn magnet(fx: &mut Fx, at: P3, swing: f64) {
    let mut t = Tool::new(Place::facing(at, swing));
    let arc = |r: f64, rev: bool| {
        (0..=12)
            .map(move |i| f64::from(if rev { 12 - i } else { i }) / 12.0)
            .map(move |u| {
                let a = PI * u;
                (r * cos(a), 1.5 + r * sin(a))
            })
    };
    let mut shoe: Vec<P> = vec![(2.0, 0.0)];
    shoe.extend(arc(2.0, false));
    shoe.extend([(-2.0, 0.0), (-1.0, 0.0)]);
    shoe.extend(arc(1.0, true));
    shoe.push((1.0, 0.0));
    t.slab(&shoe, CORAL);
    for x in [-1.5, 1.5] {
        t.bar(x - 0.52, -0.1, x + 0.52, 0.75, SILVER).metal();
    }
    t.bar(-0.45, 3.35, 0.45, 3.85, HAZARD)
        .dot((0.0, 4.0), 0.3, IRON)
        .metal();
    fx.tool(t);
}
