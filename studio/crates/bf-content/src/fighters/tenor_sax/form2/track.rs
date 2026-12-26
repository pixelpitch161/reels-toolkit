//! What the goose does, worked out once from the fight's events: at every sixtieth of a second its pose, which way it
//! faces, where its feet are planted and what it has in its beak. A frame then only looks up its moment, so frames can
//! be drawn alone and in any order.
//!
//! The events make a list of [`Act`]s, one after the other; each says where the head should be at a time ([`Goal`]). The
//! head hangs on a spring and goes there with its own swing, unless the act holds it (a blow lands exactly on its beat,
//! a beak shuts exactly on what it takes). What the ball does shakes the head too: that is most of its life.
//! Lengths of the pose are pixels from the ball's middle; targets in the ring or on the screen ([`Aim`]) are kept as such
//! and found with the camera of the frame.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::ring::PictureCtx;

use super::goose::Pose;
use super::ink::{P2, add, dir, lerp, mul, smooth, sub};
use super::loot::{Cut, Thing};
use super::scene::W2;
use crate::fighters::sarrusophone::canvas::Rgb;
use crate::fighters::sarrusophone::track::{D, U, drawn};

/// Moments a second.
const HZ: f64 = 60.0;
/// The shared speed of the balls, ring units a second.
const PACE: f64 = 2.6;
/// The furthest from side-on the body is drawn, and how long it takes to turn round.
const CAP: f64 = 0.80;
const TURN: f64 = 0.15;
/// Pixels a ring unit takes across and toward the viewer, for a ball of 27 px radius.
const ACROSS: f64 = 45.0;
const TOWARD: f64 = 23.0;
/// The colour of FIGHT! and of K.O.
pub(super) const GOLD: Rgb = [255, 214, 96];

/// Where the head goes that is not a place round its own ball.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Aim {
    /// A place on the floor, and how far this side of it (px).
    Floor(W2, f64),
    /// The enemy's near rim, so many pixels out of it.
    Rim(f64),
    /// The F of FIGHT!.
    Fight,
    /// The near end of the enemy's health bar.
    Bar,
    /// The O of K.O.
    Oh,
}

/// How it has what it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Way {
    /// Sticking out ahead, read from left to right.
    Beak,
    /// Turned this way on the drawing, whichever way it looks itself.
    Turned(f64),
    /// The enemy has the other end.
    Shared,
}

/// What it has in its beak.
#[derive(Clone, Copy, Debug)]
pub(super) struct Held {
    pub thing: Thing,
    /// Its size, and how it is pulled long (over 1) or pressed short.
    pub s: f64,
    pub squash: f64,
    pub way: Way,
}

/// The smear behind a swing, on the floor's circle round the ball (angles as drawn, before they are flattened).
#[derive(Clone, Copy, Debug)]
pub(super) struct Smear {
    pub from: f64,
    pub to: f64,
    pub a: f64,
    /// What it swings.
    pub thing: Thing,
}

/// Gum between its beak and the enemy: how worn, how far it hangs through (px).
#[derive(Clone, Copy, Debug)]
pub(super) struct Gum {
    pub thin: f64,
    pub sag: f64,
}

/// A foot: where it is on the floor, how far over it (px), just put down (0 to 1).
#[derive(Clone, Copy, Debug)]
pub(super) struct Step {
    pub at: W2,
    pub lift: f64,
    pub slap: f64,
}

/// A moment of it. The pose's place, size and feet are the frame's business.
#[derive(Clone, Debug)]
pub(super) struct Sample {
    pub pose: Pose,
    /// How far round to facing left it is, for the loot.
    pub side: f64,
    pub feet: [Step; 2],
    /// Sitting, the feet up: 0 to 1.
    pub sit: f64,
    /// Where the head is drawn to, and how far it is there.
    pub aim: Option<(Aim, f64)>,
    pub held: Option<Held>,
    pub smear: Option<Smear>,
    pub gum: Option<Gum>,
    /// The way on the drawing (not flattened) its head is out on the floor's circle in a swing.
    pub out: Option<f64>,
    /// The ball's own stretch across.
    pub sx: f64,
    /// The O round its neck: 0 none, 1 there.
    pub ring: f64,
}

/// What it is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Do {
    /// To the F of FIGHT!, which it has at `grab`, and back.
    Fetch {
        grab: f64,
    },
    Stare {
        you: bool,
    },
    Reach {
        at: W2,
    },
    /// `how` as the events say it: 0 slap, 1 spin, 2 throw, 3 the bar, 4 a hiccup.
    Wind {
        how: i64,
        side: f64,
    },
    Through {
        how: i64,
        side: f64,
    },
    Stuck {
        at: W2,
    },
    Bite,
    Down,
    Bang,
    Charge,
    Proud,
    /// The bread leaves its beak at `off`.
    Toss {
        off: f64,
    },
    Watch {
        t0: f64,
    },
    Honk,
    Flee,
    Work,
    Grip,
    LetGo,
    Won,
}

#[derive(Clone, Copy, Debug)]
struct Act {
    t0: f64,
    t1: f64,
    what: Do,
}

/// A number turned over: when, until when.
type Span = (f64, f64);

/// The fight as the goose lived it.
#[derive(Clone, Debug, Default)]
struct Script {
    acts: Vec<Act>,
    /// What it holds from each time on.
    held: Vec<(f64, Option<Thing>)>,
    /// Numbers it turns over; numbers it has swallowed, until they are out.
    flips: Vec<Span>,
    gulps: Vec<(f64, f64, Thing)>,
    looks: Vec<Span>,
    /// What comes out of the enemy at each pop; what it threw.
    pops: Vec<(f64, Thing)>,
    thrown: Vec<(f64, Thing)>,
    /// What it still held at the K.O.
    last: Option<Thing>,
}

/// A hit it took.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hurt {
    pub t: f64,
    pub hp: f64,
    pub at: W2,
}

/// The whole performance.
#[derive(Clone, Debug, Default)]
pub(super) struct Track {
    samples: Vec<Sample>,
    /// Its footprints: when, where, the way it faced, which foot.
    pub prints: Vec<(f64, W2, f64, usize)>,
    /// Hits it took.
    pub hurts: Vec<Hurt>,
    /// When it honks, and how loud.
    pub honks: Vec<(f64, f64)>,
    /// Skids: when, where, the way it slid.
    pub skids: Vec<(f64, W2, W2)>,
    thrown: Vec<(f64, Thing)>,
    /// What it still held when it won.
    pub last: Option<Thing>,
}

/// Where the head should be. Everything is for a goose that faces right; `Goal::all_round` says it is already as drawn.
#[derive(Clone, Copy, Debug)]
struct Goal {
    head: P2,
    /// The beak, up from level; or as drawn.
    gaze: f64,
    all_round: bool,
    bend: f64,
    root: P2,
    gape: f64,
    front: f64,
    blink: f64,
    brow: f64,
    wings: f64,
    sweep: f64,
    flap: f64,
    tail: f64,
    sit: f64,
    /// How far the body turns to the viewer whichever way it goes.
    facing: f64,
    /// How far the body is turned from where it faces (on the drawing).
    twist: f64,
    aim: Option<(Aim, f64)>,
    /// 0: the head comes along on its spring, 1: it is there.
    hold: f64,
    /// How quick the spring is (radians a second).
    quick: f64,
    /// How much what the ball does shakes the head.
    loose: f64,
    sx: f64,
}

impl Default for Goal {
    fn default() -> Goal {
        Goal {
            head: (13.0, -66.0),
            gaze: 0.04,
            all_round: false,
            bend: 1.0,
            root: (4.0, -20.0),
            gape: 0.0,
            front: 0.0,
            blink: 0.0,
            brow: 0.0,
            wings: 0.0,
            sweep: 0.0,
            flap: 0.0,
            tail: 0.0,
            sit: 0.0,
            facing: 0.0,
            twist: 0.0,
            aim: None,
            hold: 0.0,
            quick: 24.0,
            loose: 1.0,
            sx: 1.0,
        }
    }
}

/// `a` brought into half a turn either way.
fn wrap(a: f64) -> f64 {
    dmath::atan2(dmath::sin(a), dmath::cos(a))
}

fn mid(a: P2, b: P2, u: f64) -> P2 {
    (lerp(a.0, b.0, u), lerp(a.1, b.1, u))
}

fn gap(a: W2, b: W2) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    (d[0] * d[0] + d[1] * d[1]).sqrt()
}

/// An angle on the drawing's floor as it looks from where we sit: the floor is flatter than it is wide.
pub(super) fn flat(a: f64) -> f64 {
    dmath::atan2(0.62 * dmath::sin(a), dmath::cos(a))
}

/// Something that shows a face turned up by `up`, `side` of the way round to facing left, on the drawing. It turns
/// past us, never with its back.
fn faced(side: f64, up: f64) -> f64 {
    -PI * side + up * dmath::cos(PI * side)
}

/// There and back: a bump from 0 to 1 to 0 over `u` 0 to 1.
fn bump(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    4.0 * u * (1.0 - u)
}

/// How long before a blow the swing itself begins (seconds), and how long the blow stands still.
const SWING: f64 = 0.105;
pub(super) const HOLD: f64 = 0.05;

/// How far round the head still has to go (radians, up to 0 at the blow), `a` seconds into a wind-up of `long`.
fn arc(how: i64, a: f64, long: f64) -> f64 {
    if how == 1 {
        let u = (a / long).clamp(0.0, 1.0);
        return -2.0 * TAU * (1.0 - dmath::pow(u, 1.8));
    }
    let hit = SWING.min(0.45 * long);
    if a < long - hit {
        let u = (a / (long - hit)).clamp(0.0, 1.0);
        -2.2 * (1.0 - (1.0 - u) * (1.0 - u))
    } else {
        let u = ((a - long + hit) / hit).clamp(0.0, 1.0);
        -2.2 * (1.0 - u * u)
    }
}

/// How far past the blow it is, `a` seconds after it.
fn past(how: i64, a: f64) -> f64 {
    let u = ((a - HOLD) / 0.17).clamp(0.0, 1.0);
    let far = if how == 1 { 2.0 } else { 1.15 };
    far * (1.0 - (1.0 - u) * (1.0 - u) * (1.0 - u))
}

/// How long after a blow it honks (seconds).
const CROW: f64 = 0.27;

/// The number of a text like `-33`.
fn said(text: &str) -> i64 {
    text.trim_start_matches('-').parse().unwrap_or(0)
}

impl Script {
    /// Whatever goes on ends at `t`.
    fn cut(&mut self, t: f64) {
        for a in &mut self.acts {
            a.t1 = a.t1.min(t);
        }
    }

    fn act(&mut self, t0: f64, t1: f64, what: Do) {
        self.cut(t0);
        self.acts.push(Act { t0, t1, what });
    }

    fn hold(&mut self, t: f64, thing: Option<Thing>) {
        self.held.push((t, thing));
    }

    fn holds(&self, t: f64) -> Option<(f64, Thing)> {
        let (t0, thing) = self.held.iter().rev().find(|h| h.0 <= t + 1e-9)?;
        thing.map(|q| (*t0, q))
    }

    /// Reads fighter `k`'s events; `col` is the enemy's colour.
    fn read(p: &PictureCtx, k: usize, col: Rgb) -> Script {
        let mut s = Script::default();
        let beat = p.show.grid.beat;
        let bar = |cut: Cut| Thing::Bar {
            lit: 1.0,
            col,
            cut,
            bend: 0.0,
            stretch: 1.0,
        };
        let number = |value: i64| Thing::Number {
            value,
            rim: col,
            turn: 0.0,
        };
        // what it has when it has nothing else; what it swung last
        let (mut rest, mut last) = (None, None);
        for e in p
            .rec
            .events
            .iter()
            .filter(|e| e.who() == Some(k) && e.t <= p.t_ko + 1e-6)
        {
            let t = e.t;
            match e.kind.as_str() {
                "tn_f" => {
                    let (grab, back) = (e.f(3), e.f(4));
                    s.act(t, back, Do::Fetch { grab });
                    s.hold(grab, Some(Thing::Letter { ch: 'F', rim: GOLD }));
                }
                "tn_stare" => s.act(t, e.f(3), Do::Stare { you: e.i(4) != 0 }),
                "tn_reach" => s.act(t, e.f(6), Do::Reach { at: [e.f(4), e.f(5)] }),
                "tn_snap" => s.hold(t, Some(number(e.i(4)))),
                "tn_flip" => {
                    s.hold(t, Some(number(e.i(3))));
                    s.flips.push((t, e.f(5)));
                    s.hold(e.f(5), Some(number(e.i(4))));
                }
                "tn_gulp" => {
                    s.gulps.push((t, f64::INFINITY, number(e.i(3))));
                    s.hold(t + GULP, rest);
                }
                "tn_wind" => s.act(
                    t,
                    e.f(4),
                    Do::Wind {
                        how: e.i(3),
                        side: e.f(5),
                    },
                ),
                "tn_whack" => {
                    let (how, side) = (e.i(3), e.f(9));
                    if how != 2 {
                        s.act(t, t + 0.42 * beat, Do::Through { how, side });
                        last = s.holds(t).map(|h| h.1);
                        if e.i(7) != 2 {
                            s.hold(t + HOLD, rest);
                        }
                    }
                }
                "tn_fly" => {
                    let how = if s.gulps.last().is_some_and(|g| g.1 > t) { 4 } else { 2 };
                    let what = if how == 4 {
                        s.gulps.last().map(|g| g.2)
                    } else {
                        s.holds(t).map(|h| h.1)
                    };
                    if let Some(g) = s.gulps.last_mut() {
                        g.1 = g.1.min(t);
                    }
                    s.thrown.extend(what.map(|w| (t, w)));
                    s.act(t, t + 0.4 * beat, Do::Through { how, side: 1.0 });
                    s.hold(t, rest);
                }
                "tn_stuck" => {
                    s.hold(t, last);
                    s.act(t, e.f(5), Do::Stuck { at: [e.f(3), e.f(4)] });
                }
                "tn_lose" => s.hold(t, rest),
                "tn_heap" => {
                    let struck = s.acts.last().is_some_and(|a| a.t0 == t);
                    if !struck && matches!(s.holds(t), Some((_, Thing::Letter { .. }))) {
                        s.hold(t, rest);
                    }
                }
                "tn_bite" => s.act(t - 0.1, e.f(3), Do::Bite),
                "tn_pop" => {
                    let what = e.s(4);
                    let thing = match what.chars().next() {
                        Some(ch) if e.i(3) == 1 => Thing::Letter { ch, rim: col },
                        _ => number(said(what)),
                    };
                    s.pops.push((t, thing));
                    s.hold(t, Some(thing));
                    s.act(t, t + 0.45 * beat, Do::Down);
                }
                "tn_let" | "tn_break" => s.cut(t),
                "tn_bang" => s.act(t, e.f(3), Do::Bang),
                "tn_charge" => s.act(t, e.f(7), Do::Charge),
                "tn_ram" => s.act(t, t + 0.75 * beat, Do::Proud),
                "tn_home" => {
                    if !matches!(s.acts.last(), Some(a) if a.what == Do::Proud) {
                        s.act(t, t + 0.6 * beat, Do::Proud);
                    }
                }
                "tn_bread" => {
                    let t0 = e.f(7);
                    s.hold(t, Some(if e.i(6) == 0 { Thing::Bread } else { Thing::Baguette }));
                    s.hold(t0, rest);
                    s.act(t, t0 + 0.32, Do::Toss { off: t0 });
                    s.act(t0 + 0.32, t0 + 9.2 * beat, Do::Watch { t0 });
                }
                "tn_scatter" => s.act(t, t + 0.95 * beat, Do::Honk),
                "tn_mine" => s.act(t, e.f(5) + 0.1, Do::Flee),
                "tn_grab" => s.act(t, t + 3.4 * beat, Do::Work),
                "tn_rip" => s.hold(t, Some(bar(Cut::Whole))),
                "tn_grip" => s.act(t, e.f(3), Do::Grip),
                "tn_look" => s.looks.push((t, e.f(3))),
                "tn_letgo" => s.act(t, t + 1.0 * beat, Do::LetGo),
                "tn_half" => {
                    rest = Some(bar(Cut::Inner));
                    s.hold(t, rest);
                }
                _ => {}
            }
        }
        // whatever it was at, the K.O. stops it
        s.cut(p.t_ko + 1.5 / HZ);
        for g in &mut s.gulps {
            g.1 = g.1.min(p.t_ko);
        }
        s.last = s.holds(p.t_ko).map(|h| h.1).filter(|_| p.win == k);
        s.hold(p.t_hs, None);
        if p.win == k {
            s.act(p.t_hs, p.show.grid.t_glide, Do::Won);
        }
        s
    }
}

/// How big a letter is in its beak.
const LETTER: f64 = 1.25;

/// How long it takes to swallow a number.
const GULP: f64 = 0.17;

/// When it takes the O of K.O., and when it has it round its neck (seconds after the caption).
pub(super) fn oh(p: &PictureCtx) -> Span {
    (p.t_hs + 0.45, p.t_hs + 1.0)
}

/// What a goal is worked out from.
struct Now {
    t: f64,
    beat: f64,
    bar: f64,
    /// Its speed as a share of the shared one, and how many strides it has gone.
    speed: f64,
    strides: f64,
    /// Whether it has something in its beak.
    loot: bool,
    /// The way to the enemy on the drawing, and how far they are.
    foe: f64,
    far: f64,
    /// Which way it faces: 1 right, -1 left.
    right: f64,
    /// When the bout is on.
    fight: bool,
    look: Option<Span>,
    oh: Span,
    /// Half the length of the thing it reaches for, px.
    half: f64,
}

/// Looking at YOU: 0 to 1 between `a` and `b`, quick, behind a blink. Gives (front, blink).
fn at_you(t: f64, a: f64, b: f64) -> (f64, f64) {
    let on = smooth(a, a + 0.10, t) * (1.0 - smooth(b - 0.10, b, t));
    let lid = bump((t - a) / 0.12).max(bump((t - b + 0.12) / 0.12));
    (on, lid.min(1.0))
}

/// Running, or walking up and down when there is nothing to do.
fn go(n: &Now) -> Goal {
    let fast = smooth(0.75, 1.4, n.speed);
    let w = dmath::sin(TAU * n.strides);
    let pump = dmath::cos(2.0 * TAU * n.strides);
    let easy = if n.loot { (16.0, -60.0) } else { (20.0, -55.0) };
    let run = if n.loot { (49.0, -20.0) } else { (52.0, -24.0) };
    let head = mid(easy, run, fast);
    Goal {
        head: add(head, (3.5 * pump, 2.2 * w)),
        gaze: lerp(0.0, if n.loot { 0.06 } else { -0.05 }, fast),
        bend: lerp(1.0, 0.45, fast),
        root: mid((4.0, -20.0), (15.0, -14.0), fast),
        gape: if n.loot {
            0.0
        } else {
            0.55 * smooth(3.4, 2.3, n.far) * fast
        },
        brow: lerp(0.2, 1.0, fast),
        wings: 0.0,
        tail: 0.6 * w,
        quick: 27.0,
        ..Goal::default()
    }
}

/// A blow: where the head is on the floor's circle, `s` radians before (below 0) or past it.
fn blow(n: &Now, how: i64, side: f64, s: f64) -> Goal {
    let a = n.foe - side * s;
    let rx = if how == 3 { 40.0 } else { 50.0 };
    let (c, sn) = (dmath::cos(a), dmath::sin(a));
    let head = (rx * c, -22.0 - 0.58 * rx * sn);
    Goal {
        head,
        gaze: flat(a),
        all_round: true,
        bend: -0.35 * side * c.signum() * smooth(2.4, 0.0, s.abs()),
        root: (15.0 * c, -16.0 - 5.0 * sn),
        brow: 1.0,
        twist: if how == 1 { -side * s } else { -0.38 * side * s },
        hold: 1.0,
        loose: 0.0,
        ..Goal::default()
    }
}

/// Over its head: `g` is the angle of the neck, up from level.
fn overhead(g: f64) -> Goal {
    Goal {
        head: add((5.0, -20.0), mul(dir(g), 47.0)),
        gaze: g,
        bend: 0.5,
        root: (6.0, -19.0),
        brow: 1.0,
        hold: 1.0,
        loose: 0.0,
        ..Goal::default()
    }
}

/// A goose that threatens: low and long, the wings up.
fn hiss(t: f64) -> Goal {
    Goal {
        head: (45.0 + 1.5 * dmath::sin(t * 60.0), -30.0),
        gaze: -0.08,
        bend: 0.8,
        root: (12.0, -17.0),
        gape: 1.0,
        brow: 1.0,
        wings: 1.0,
        sweep: 1.0,
        flap: 0.35 * dmath::sin(t * 24.0),
        quick: 30.0,
        ..Goal::default()
    }
}

impl Act {
    /// What it wants of the head now.
    fn goal(&self, n: &Now) -> Goal {
        let (t, long) = (n.t, (self.t1 - self.t0).max(1e-3));
        let a = t - self.t0;
        let u = (a / long).clamp(0.0, 1.0);
        match self.what {
            Do::Fetch { grab } => {
                // a crouch, and out it shoots
                let up = grab - self.t0;
                let w = smooth(0.30 * up, up, a) * (1.0 - smooth(grab + 0.10, self.t1 - 0.12, t));
                let crouch = 1.0 - smooth(0.15 * up, 0.45 * up, a);
                Goal {
                    head: mid((22.0, -60.0), (6.0, -36.0), crouch),
                    // on the left it has the word right before it, and takes the F by its head
                    gaze: if n.right > 0.0 { lerp(0.25, -1.25, w) } else { 0.1 },
                    bend: lerp(0.7, 1.6, crouch),
                    gape: if t < grab { 1.1 * smooth(0.2, 0.9, a / up) } else { 0.0 },
                    brow: 0.7,
                    aim: Some((Aim::Fight, w)),
                    ..Goal::default()
                }
            }
            Do::Stare { you } => {
                let (front, blink) = if you {
                    at_you(t, self.t0 + 0.16 * long, self.t1 - 0.05)
                } else {
                    (0.0, bump((a - 0.45 * long) / 0.09))
                };
                Goal {
                    head: (13.0, -68.0),
                    gaze: 0.02,
                    front,
                    blink,
                    brow: if you { 0.9 } else { 0.45 },
                    quick: 30.0,
                    loose: 0.15,
                    ..Goal::default()
                }
            }
            Do::Reach { .. } => {
                // it runs up to it with its eye on it, lifts the head and comes down on the beat
                let dive = (0.62 * long).min(0.26);
                let w = smooth(0.0, 1.0, (t - self.t1 + dive) / dive);
                let w = w * w;
                let up = bump((t - self.t1 + 1.7 * dive) / (1.5 * dive));
                let run = go(n);
                Goal {
                    head: add(run.head, (-10.0 * up, -26.0 * up)),
                    gaze: lerp(-0.45, -0.95, w),
                    gape: 0.75 * smooth(0.1, 0.75, w) * (1.0 - smooth(0.93, 1.0, u)),
                    bend: lerp(0.8, 0.35, w),
                    brow: 0.4,
                    root: mid(run.root, (13.0, -8.0), w),
                    aim: match self.what {
                        Do::Reach { at } => Some((Aim::Floor(at, n.half), w)),
                        _ => None,
                    },
                    quick: 30.0,
                    ..run
                }
            }
            Do::Wind { how: how @ (2 | 4), .. } => {
                let hit = 0.09_f64.min(0.4 * long);
                let v = ((a - long + hit) / hit).clamp(0.0, 1.0);
                if how == 4 {
                    // it comes up: the head goes down, then out with it
                    return Goal {
                        head: mid((8.0, -44.0), (34.0, -52.0), v * v),
                        gaze: lerp(-0.3, 0.2, v),
                        bend: lerp(1.7, 0.2, v),
                        gape: smooth(0.75, 1.0, u),
                        brow: lerp(-0.9, 0.6, v),
                        blink: 1.0 - smooth(0.6, 0.8, u),
                        sx: 1.0 + 0.10 * dmath::sin(a * 50.0) * (1.0 - v),
                        quick: 34.0,
                        ..Goal::default()
                    };
                }
                let g = lerp(0.9, 2.35, smooth(0.0, 1.0 - hit / long, u));
                Goal {
                    hold: smooth(0.0, 0.07, a),
                    ..overhead(lerp(g, 0.45, v * v))
                }
            }
            Do::Wind { how, side } => Goal {
                hold: smooth(0.0, 0.07, a),
                ..blow(n, how, side, arc(how, a, long))
            },
            Do::Through { how: 2, .. } => {
                let v = smooth(HOLD, HOLD + 0.10, a);
                Goal {
                    hold: 1.0 - smooth(0.16, 0.22, a),
                    ..overhead(lerp(0.45, -0.25, v))
                }
            }
            Do::Through { how: 4, .. } => Goal {
                head: (40.0, -48.0),
                gaze: 0.05,
                bend: 0.1,
                gape: 1.0 - smooth(0.12, 0.2, a),
                brow: lerp(0.5, -0.8, u),
                blink: bump((a - 0.12) / 0.12),
                quick: 36.0,
                ..Goal::default()
            },
            Do::Through { how, side } => {
                let on = 1.0 - smooth(0.20, 0.27, a);
                let b = blow(n, how, side, past(how, a));
                Goal {
                    hold: on,
                    // it honks when it looks at them again
                    gape: if how == 3 || a < HOLD {
                        0.0
                    } else {
                        (0.5 * (1.0 - smooth(0.10, 0.2, a))).max(bump((a - CROW + 0.05) / 0.24))
                    },
                    twist: b.twist * on,
                    sx: 1.0 + 0.14 * dmath::exp(-a * 22.0) * dmath::cos(a * 40.0),
                    ..if on > 0.0 { b } else { go(n) }
                }
            }
            Do::Stuck { at } => {
                // it will not come out
                let out = smooth(self.t1 - 0.06, self.t1, t);
                let tug = dmath::sin(a * 34.0);
                Goal {
                    head: (30.0, -34.0),
                    gaze: -0.85 + 0.16 * tug,
                    bend: 0.4 + 0.3 * tug,
                    root: (12.0, -14.0),
                    brow: 0.9,
                    blink: smooth(0.3, 0.5, u) * (1.0 - out),
                    aim: Some((Aim::Floor(at, 0.0), 1.0 - out)),
                    tail: tug,
                    sx: 1.0 + 0.04 * tug,
                    ..Goal::default()
                }
            }
            Do::Bite => {
                // the beak shuts on their rim, and pulls
                let w = smooth(0.0, 0.10, a);
                let v = ((a - 0.10) / (long - 0.10).max(1e-3)).clamp(0.0, 1.0);
                let tug = dmath::sin(a * 38.0) * v;
                let out = 30.0 * smooth(0.12, 1.0, v) + 2.5 * tug;
                Goal {
                    head: (42.0, -20.0),
                    gaze: flat(n.foe) + 0.10 * tug,
                    all_round: true,
                    bend: 0.25 - 0.2 * v,
                    root: (15.0 * n.right, -15.0),
                    gape: 0.8 * (1.0 - smooth(0.05, 0.10, a)),
                    brow: 1.0,
                    blink: 0.75 * smooth(0.35, 0.6, v),
                    aim: Some((Aim::Rim(out), w)),
                    tail: tug,
                    sx: 1.0 - 0.07 * v,
                    loose: 0.0,
                    hold: 0.5,
                    ..Goal::default()
                }
            }
            Do::Down => {
                let on = smooth(0.0, 0.07, a) * (1.0 - smooth(0.80, 1.0, u));
                Goal {
                    head: mid((-14.0, -52.0), (10.0, -62.0), smooth(0.06, 0.16, a)),
                    gaze: lerp(0.9, 0.1, smooth(0.04, 0.16, a)),
                    bend: 1.3,
                    brow: -0.7,
                    blink: bump((a - 0.10) / 0.10),
                    sit: on,
                    wings: 0.45 * (1.0 - smooth(0.05, 0.22, a)),
                    sweep: 0.6,
                    quick: 34.0,
                    sx: 1.0 + 0.10 * dmath::exp(-a * 16.0) * dmath::cos(a * 38.0),
                    ..Goal::default()
                }
            }
            Do::Bang => {
                // "!": up like a spring; then down and forward, the wings up
                let up = 1.0 - smooth(0.20, 0.32, a);
                let h = hiss(t);
                Goal {
                    head: mid(h.head, (4.0, -96.0), up),
                    gape: lerp(h.gape, 0.35, up),
                    brow: lerp(1.0, -0.6, 1.0 - smooth(0.10, 0.2, a)),
                    bend: lerp(h.bend, 0.0, up),
                    root: mid(h.root, (3.0, -21.0), up),
                    wings: smooth(0.10, 0.28, a),
                    quick: 36.0,
                    ..h
                }
            }
            Do::Charge => {
                let h = hiss(t);
                let w = dmath::sin(TAU * n.strides);
                Goal {
                    head: (60.0, -15.0 + 2.0 * w),
                    gaze: -0.02,
                    bend: 0.25,
                    root: (17.0, -12.0),
                    sweep: -0.55,
                    flap: 0.8 * dmath::sin(t * 44.0),
                    tail: w,
                    quick: 32.0,
                    ..h
                }
            }
            Do::Proud => {
                let on = smooth(0.12, 0.26, a);
                Goal {
                    head: mid((30.0, -26.0), (9.0, -74.0), on),
                    gaze: lerp(0.0, 0.22, on),
                    gape: 1.0 - smooth(0.0, 0.06, a) + bump((a - 0.20) / 0.22),
                    brow: 0.8,
                    wings: 1.0 - smooth(0.10, 0.34, a),
                    sweep: lerp(-0.4, 0.4, on),
                    flap: dmath::sin(t * 30.0) * (1.0 - on),
                    tail: dmath::sin(a * 40.0) * on,
                    sx: 1.0 - 0.20 * dmath::exp(-a * 18.0) * dmath::cos(a * 42.0),
                    quick: 30.0,
                    ..Goal::default()
                }
            }
            Do::Toss { off } => {
                let (b, v) = (off - 0.07, t - off);
                if t < off {
                    let back = lerp(0.8, 2.3, smooth(self.t0, b, t));
                    return Goal {
                        hold: smooth(0.0, 0.06, a),
                        ..overhead(lerp(back, 0.7, smooth(b, off, t)))
                    };
                }
                Goal {
                    hold: 1.0 - smooth(0.12, 0.2, v),
                    ..overhead(lerp(0.7, 0.0, smooth(0.0, 0.12, v)))
                }
            }
            Do::Watch { t0 } => {
                // it cannot take its eyes off the bread; at the quiet beat it looks at YOU
                let x = (t - t0) / n.beat;
                let near = smooth(1.0, 4.2, x) * (1.0 - smooth(5.5, 5.8, x));
                let (front, blink) = at_you(t, t0 + 4.35 * n.beat, t0 + 5.5 * n.beat);
                let nod = 0.05 * dmath::sin(TAU * x / 2.0) * (1.0 - smooth(4.0, 4.3, x));
                Goal {
                    head: mid((13.0, -67.0), (27.0, -60.0), near),
                    gaze: 0.02 + nod,
                    front,
                    blink: blink.max(if x < 4.0 { bump((x - 2.3) / 0.2) } else { 0.0 }),
                    brow: lerp(0.1, -0.4, near),
                    gape: 0.22 * near * (1.0 - front),
                    quick: 18.0,
                    loose: 0.4,
                    ..Goal::default()
                }
            }
            Do::Honk => {
                let h = hiss(t);
                let on = 1.0 - smooth(0.7, 1.0, u);
                Goal {
                    head: mid((13.0, -67.0), (50.0, -46.0), on),
                    gaze: 0.12,
                    gape: on,
                    wings: on * smooth(0.0, 0.08, a),
                    quick: 38.0,
                    ..h
                }
            }
            Do::Flee => {
                let run = go(n);
                let w = smooth(self.t1 - 0.34, self.t1 - 0.12, t);
                Goal {
                    head: mid((56.0, -20.0), (10.0, 24.0), w),
                    gape: lerp(0.8, 0.5, w),
                    brow: 0.2,
                    wings: 0.55 * (1.0 - w),
                    sweep: -0.5,
                    flap: 0.8 * dmath::sin(t * 40.0),
                    root: mid(run.root, (8.0, 8.0), w),
                    gaze: lerp(0.0, -1.2, w),
                    bend: 0.4,
                    facing: w,
                    aim: Some((Aim::Bar, w)),
                    ..run
                }
            }
            Do::Work => work(a / n.beat, a, n),
            Do::Grip => {
                let you = n.look.map_or((0.0, 0.0), |l| at_you(t, l.0, l.1 + 0.1));
                let hard = (1.0 - you.0) * (0.4 + 0.6 * u);
                Goal {
                    head: (-6.0 - 10.0 * u + 1.2 * hard * dmath::sin(t * 70.0), -40.0),
                    gaze: 0.05,
                    bend: -0.5,
                    root: (2.0, -20.0),
                    front: you.0,
                    blink: you.1.max(0.8 * hard * smooth(0.1, 0.25, u)),
                    brow: lerp(1.0, 0.1, you.0),
                    // it opens the beak at the very end
                    gape: 0.9 * smooth(self.t1 - 0.06, self.t1, t),
                    tail: hard * dmath::sin(t * 40.0),
                    sx: 1.0 + 0.10 * u,
                    loose: 0.0,
                    quick: 26.0,
                    ..Goal::default()
                }
            }
            Do::LetGo => Goal {
                head: mid((-26.0, -48.0), (12.0, -70.0), smooth(0.05, 0.2, a)),
                gape: 1.0 - smooth(0.1, 0.18, a) + bump((a - 0.3) / 0.25),
                front: 1.0 - smooth(0.24, 0.32, a),
                brow: 0.7,
                tail: dmath::sin(a * 36.0),
                quick: 32.0,
                ..Goal::default()
            },
            Do::Won => won(t, a, n),
        }
    }
}

/// At the health bar: the grab, two screws, off it comes, twice against the ropes, then sideways.
fn work(x: f64, a: f64, n: &Now) -> Goal {
    let t = n.t;
    let down = Goal {
        head: (10.0, 26.0),
        gaze: -1.25,
        all_round: true,
        bend: 0.5,
        root: (7.0, 12.0),
        facing: 1.0,
        brow: 0.8,
        loose: 0.0,
        ..Goal::default()
    };
    if x < 2.0 {
        // each screw: the head winds back and rolls over
        let roll = |x0: f64| {
            let u = (x - x0) / 0.42;
            if (0.0..1.0).contains(&u) {
                1.5 * smooth(0.0, 0.35, u) - 3.0 * smooth(0.45, 0.9, u) + 1.5 * smooth(0.9, 1.0, u)
            } else {
                0.0
            }
        };
        let turn = roll(0.6) + roll(1.1);
        let tug = dmath::sin(t * 46.0) * (smooth(0.0, 0.1, x) * (1.0 - smooth(0.4, 0.5, x)) + smooth(1.55, 1.7, x));
        return Goal {
            gaze: -1.25 + 0.55 * turn + 0.10 * tug,
            bend: 0.5 + 0.5 * tug,
            blink: smooth(1.6, 1.7, x),
            tail: tug,
            sx: 1.0 + 0.05 * tug,
            aim: Some((Aim::Bar, 1.0)),
            ..down
        };
    }
    // off it comes
    let v = a - 2.0 * n.beat;
    let fly = 1.0 - smooth(2.28, 2.42, x);
    let shiver = dmath::exp(-v * 7.0) * dmath::sin(v * 52.0);
    let knock = |x0: f64| {
        let q = (x - x0) * n.beat;
        // it pulls, and stops dead on the ropes
        smooth(-0.10, 0.0, q) * (1.0 - smooth(0.10, 0.20, q))
    };
    let in_ = knock(2.5) + knock(3.0);
    let round = smooth(3.12, 3.34, x);
    let wit = smooth(3.05, 3.12, x) * (1.0 - round);
    let head = mid((6.0, 14.0), (4.0, 1.0), in_);
    let head = mid(head, (4.0, -70.0), fly);
    Goal {
        head: mid(head, (13.0, -58.0), round),
        gaze: lerp(lerp(-1.1, 0.4, fly) + 0.5 * shiver, 0.2, round),
        all_round: round < 0.5,
        bend: lerp(0.4, 0.8, round) + 1.6 * shiver,
        root: mid(mid((7.0, 10.0), (5.0, -14.0), fly), (4.0, -20.0), round),
        facing: 1.0 - round,
        front: 0.6 * wit,
        aim: Some((Aim::Bar, 1.0 - smooth(0.0, 0.10, v))),
        blink: bump((x - 2.5) * n.beat / 0.12 + 0.2).max(bump((x - 3.0) * n.beat / 0.12 + 0.2)),
        brow: lerp(0.9, -0.6, wit),
        loose: 0.0,
        quick: 40.0,
        ..Goal::default()
    }
}

/// It has won: the O of K.O. round its neck, then it struts, honks and looks at YOU.
fn won(t: f64, a: f64, n: &Now) -> Goal {
    let (grab, back) = n.oh;
    if t < back + 0.1 {
        let up = grab - 0.30;
        let w = smooth(up, grab, t) * (1.0 - smooth(grab + 0.05, back, t));
        return Goal {
            head: (13.0, -64.0),
            gaze: 0.35 * smooth(up - 0.3, up, t),
            bend: 1.2,
            gape: 0.9 * smooth(up, grab - 0.03, t) * (1.0 - smooth(grab - 0.03, grab, t)),
            brow: 0.3,
            aim: Some((Aim::Oh, w)),
            ..Goal::default()
        };
    }
    let x = (t - back) / n.bar;
    let q = x.rem_euclid(4.0);
    // a bar of strutting, a honk, two bars of looking at YOU
    let t0 = t - q * n.bar;
    let (front, blink) = at_you(t, t0 + 1.55 * n.bar, t0 + 3.4 * n.bar);
    let honk = bump((q - 1.0) * n.bar / 0.34) + bump(((q - 1.25) * n.bar) / 0.34);
    let beat = a / n.beat;
    let pump = dmath::cos(TAU * beat) * (1.0 - front);
    Goal {
        head: (12.0 + 5.0 * pump + 16.0 * honk, -66.0 + 3.0 * pump + 8.0 * honk),
        gaze: 0.05 + 0.15 * honk,
        gape: honk.min(1.0),
        front,
        blink: blink.max(bump((q - 2.6) * n.bar / 0.12)),
        brow: lerp(0.3, 0.9, front.max(honk.min(1.0))),
        wings: 0.8 * smooth(0.0, 0.3, honk),
        sweep: 0.9,
        flap: dmath::sin(t * 26.0) * honk.min(1.0),
        tail: dmath::sin(TAU * beat),
        ..Goal::default()
    }
}

/// A foot on its way.
#[derive(Clone, Copy, Debug)]
struct Swing {
    from: W2,
    t0: f64,
    dt: f64,
}

/// The feet: each stays where it was put until the body has gone too far from it.
#[derive(Clone, Copy, Debug)]
struct Feet {
    at: [W2; 2],
    on: [Option<Swing>; 2],
    down: [f64; 2],
}

/// Where a foot stands when the ball is at `p`: toward us, so that it shows below the glass.
fn stance(p: W2, foot: usize) -> W2 {
    let (x, y) = [(-0.23, 0.36), (0.19, 0.47)][foot];
    [p[0] + U[0] * x + D[0] * y, p[1] + U[1] * x + D[1] * y]
}

impl Feet {
    fn new(p: W2) -> Feet {
        Feet {
            at: [stance(p, 0), stance(p, 1)],
            on: [None; 2],
            down: [f64::NEG_INFINITY; 2],
        }
    }

    /// A moment further: the ball at `p` with speed `v`, sliding (no steps) or not. Gives the foot that came down.
    fn step(&mut self, t: f64, p: W2, v: W2, slides: bool) -> Option<usize> {
        let speed = gap([0.0; 2], v);
        let mut landed = None;
        if slides {
            // both feet in front of it, scraping along
            let d = [v[0] / speed.max(0.3), v[1] / speed.max(0.3)];
            for i in 0..2 {
                let h = stance(p, i);
                let to = [h[0] + 0.26 * d[0], h[1] + 0.26 * d[1]];
                self.on[i] = None;
                self.at[i] = [lerp(self.at[i][0], to[0], 0.45), lerp(self.at[i][1], to[1], 0.45)];
            }
            return None;
        }
        for i in 0..2 {
            let home = stance(p, i);
            if let Some(s) = self.on[i] {
                let u = ((t - s.t0) / s.dt).clamp(0.0, 1.0);
                // to where it will be half a stance from now
                let on = 0.3 * s.dt;
                let to = [home[0] + v[0] * on, home[1] + v[1] * on];
                self.at[i] = [lerp(s.from[0], to[0], u), lerp(s.from[1], to[1], u)];
                if u >= 1.0 {
                    self.on[i] = None;
                    self.down[i] = t;
                    landed = Some(i);
                }
            }
        }
        for i in 0..2 {
            let home = stance(p, i);
            let far = gap(self.at[i], home);
            let free = self.on[1 - i].is_none_or(|s| t - s.t0 > 0.75 * s.dt);
            // the one that is further off goes first
            let first = self.on[1 - i].is_some() || far >= gap(self.at[1 - i], stance(p, 1 - i));
            if self.on[i].is_none() && far > 0.17 && ((free && first) || far > 0.6) {
                self.on[i] = Some(Swing {
                    from: self.at[i],
                    t0: t,
                    dt: (0.36 / speed.max(0.5)).clamp(0.066, 0.17),
                });
            }
        }
        landed
    }

    fn now(&self, t: f64, high: f64) -> [Step; 2] {
        std::array::from_fn(|i| Step {
            at: self.at[i],
            lift: self.on[i].map_or(0.0, |s| high * bump((t - s.t0) / s.dt)),
            slap: (1.0 - (t - self.down[i]) / 0.10).clamp(0.0, 1.0),
        })
    }
}

impl Track {
    /// Works out the performance of the goose of side `k`; `col` is the enemy's colour.
    pub fn new(p: &PictureCtx, k: usize, col: Rgb) -> Track {
        let g = &p.show.grid;
        let script = Script::read(p, k, col);
        let mut track = Track::default();
        for e in &p.rec.events {
            if e.kind == "hit" && e.who() == Some(1 - k) && e.i(3) == k as i64 && e.t <= p.t_ko + 1e-6 {
                track.hurts.push(Hurt {
                    t: e.t,
                    hp: e.f(4),
                    at: [e.f(5), e.f(6)],
                });
            }
        }
        for a in &script.acts {
            match a.what {
                Do::Through { how: 0 | 1, .. } => track.honks.push((a.t0 + CROW, 0.5)),
                Do::Proud => track.honks.push((a.t0 + 0.22, 0.8)),
                Do::Honk => track.honks.push((a.t0, 1.5)),
                Do::Bang => track.honks.push((a.t0 + 0.30, 1.0)),
                Do::LetGo => track.honks.push((a.t0 + 0.32, 0.8)),
                _ => {}
            }
        }
        let n = (g.dur * HZ).ceil() as usize + 2;
        let dt = 1.0 / HZ;
        let mut w = Walk::new(p, k);
        track.samples.reserve(n);
        for i in 0..n {
            let t = i as f64 * dt;
            // the K.O. stands still
            let still = (t > p.t_ko + dt && t < p.t_hs)
                .then(|| track.samples.last().cloned())
                .flatten();
            let s = still.unwrap_or_else(|| w.step(p, k, &script, &mut track, t, dt));
            track.samples.push(s);
        }
        (track.thrown, track.last) = (script.thrown, script.last);
        track
    }

    /// What it threw at `t`.
    pub fn threw(&self, t: f64) -> Option<Thing> {
        self.thrown.iter().find(|q| (q.0 - t).abs() < 1e-6).map(|q| q.1)
    }

    /// Its moment at `t`.
    pub fn at(&self, t: f64) -> Option<&Sample> {
        let i = (t * HZ).round().max(0.0) as usize;
        self.samples.get(i).or(self.samples.last())
    }
}

/// The state that goes from one moment to the next.
struct Walk {
    /// Its place, and how fast it goes.
    p: W2,
    v: W2,
    speed: f64,
    strides: f64,
    /// Whether it faces right; how far round to the left it is (0 to 1); how far up the drawing it faces.
    right: bool,
    round: f64,
    lean: f64,
    head: P2,
    pull: P2,
    /// The last goal (as drawn), for the speed of a head that is held.
    was: P2,
    gaze: f64,
    bend: f64,
    root: P2,
    front: f64,
    brow: f64,
    wings: f64,
    sweep: f64,
    tail: f64,
    facing: f64,
    twist: f64,
    feet: Feet,
    slides: f64,
    /// What it swung last.
    swung: Option<Thing>,
}

impl Walk {
    fn new(p: &PictureCtx, k: usize) -> Walk {
        let at = p.fighter(k, 0.0).p;
        let right = k == 0;
        let g = Goal::default();
        let c = if right { 1.0 } else { -1.0 };
        Walk {
            p: at,
            v: [0.0; 2],
            speed: 0.0,
            strides: 0.0,
            right,
            round: if right { 0.0 } else { 1.0 },
            lean: 0.0,
            head: (g.head.0 * c, g.head.1),
            pull: (0.0, 0.0),
            was: (g.head.0 * c, g.head.1),
            gaze: faced(if right { 0.0 } else { 1.0 }, g.gaze),
            bend: g.bend,
            root: (g.root.0 * c, g.root.1),
            front: 0.0,
            brow: 0.0,
            wings: 0.0,
            sweep: 0.0,
            tail: 0.0,
            facing: 0.0,
            twist: 0.0,
            feet: Feet::new(at),
            slides: f64::NEG_INFINITY,
            swung: None,
        }
    }

    /// The moment `t`.
    fn step(&mut self, p: &PictureCtx, k: usize, script: &Script, track: &mut Track, t: f64, dt: f64) -> Sample {
        let g = &p.show.grid;
        let (me, foe) = (p.fighter(k, t).p, p.fighter(1 - k, t).p);
        let fight = t >= g.t_fight && t < p.t_ko;
        let act = script.acts.iter().rev().find(|a| t + 1e-9 >= a.t0 && t < a.t1 - 1e-9);
        let own = act.map(|a| a.what);
        // ---- how it moves
        let v = [(me[0] - self.p[0]) / dt, (me[1] - self.p[1]) / dt];
        let jump = gap(v, self.v) > 30.0;
        let v = if jump || t == 0.0 { [0.0; 2] } else { v };
        let kick = [v[0] - self.v[0], v[1] - self.v[1]];
        (self.p, self.v) = (me, v);
        let speed = gap([0.0; 2], v);
        self.speed = lerp(self.speed, speed / PACE, 0.22);
        self.strides += speed * dt / 0.80;
        let self_made = matches!(
            own,
            Some(Do::Charge | Do::Flee | Do::Bang | Do::Bite | Do::Down | Do::Grip | Do::Work)
        );
        let struck = track.hurts.iter().any(|h| t >= h.t - 1e-9 && t - h.t < 0.12);
        if fight && !self_made && struck && gap([0.0; 2], kick) > 1.5 && speed > 3.0 {
            self.slides = t;
            track.skids.push((t, me, v));
        }
        let slides = fight && speed > 2.4 && t - self.slides < 0.55
            || matches!(own, Some(Do::Grip | Do::Bite | Do::Down)) && speed > 0.4;
        // ---- which way it faces
        let to = match own {
            Some(Do::Reach { at }) => [at[0] - me[0], at[1] - me[1]],
            Some(Do::Flee | Do::Charge) if speed > 0.5 => v,
            _ if fight => [foe[0] - me[0], foe[1] - me[1]],
            _ if t < p.t_ko || t >= g.t_glide => {
                let c = p.corner0[1 - k];
                let m = p.corner0[k];
                [c[0] - m[0], c[1] - m[1]]
            }
            Some(Do::Won) => U.map(|x| if self.right { x } else { -x }),
            _ => [foe[0] - me[0], foe[1] - me[1]],
        };
        let near = gap([0.0; 2], to) < 0.05;
        let a = if near {
            if self.right { 0.0 } else { PI }
        } else {
            drawn(dmath::atan2(to[1], to[0]))
        };
        let swings = matches!(
            own,
            Some(Do::Wind { how: 0 | 1 | 3, .. } | Do::Through { how: 0 | 1 | 3, .. })
        );
        let c = dmath::cos(a);
        // it changes sides only well past the middle, and never in the middle of a swing
        if !swings && self.right != (c >= 0.0) && c.abs() > 0.12 {
            self.right = c >= 0.0;
        }
        let end = if self.right { 0.0 } else { 1.0 };
        self.round += (end - self.round).clamp(-dt / TURN, dt / TURN);
        let up = if self.right { wrap(a) } else { wrap(PI - a) };
        self.lean = lerp(self.lean, up.clamp(-CAP, CAP), 0.25);
        let side = smooth(0.0, 1.0, self.round);
        // ---- what it wants
        let now = Now {
            t,
            beat: g.beat,
            bar: g.bar,
            speed: self.speed,
            strides: self.strides,
            loot: script.holds(t).is_some(),
            foe: {
                let d = [foe[0] - me[0], foe[1] - me[1]];
                drawn(dmath::atan2(d[1], d[0]))
            },
            far: gap(me, foe),
            right: if self.right { 1.0 } else { -1.0 },
            fight,
            look: script.looks.iter().find(|l| t >= l.0 && t < l.1 + 0.2).copied(),
            oh: oh(p),
            half: {
                let next = script.held.iter().find(|h| h.0 >= t - 1e-9).and_then(|h| h.1);
                next.map_or(0.0, |q| 0.5 * q.size().0)
            },
        };
        let mut w = match act {
            Some(a) => a.goal(&now),
            None if now.fight => go(&now),
            None => {
                // in its corner: it breathes, blinks, and gets ready on "1"
                let on = smooth(g.t_fight - 0.45, g.t_fight - 0.1, t) * (1.0 - smooth(p.t_ko, p.t_ko + 0.1, t));
                Goal {
                    head: mid((13.0, -66.0), (16.0, -50.0), on),
                    bend: lerp(1.0, 1.4, on),
                    brow: 0.6 * on,
                    ..Goal::default()
                }
            }
        };
        // a hit: the eyes shut, the head flies
        let hurt = track
            .hurts
            .iter()
            .rev()
            .find(|h| h.t <= t + 1e-9 && t - h.t < 0.3)
            .copied();
        let mut flash = 0.0;
        if let Some(h) = hurt {
            let a = t - h.t;
            let hard = smooth(0.8, 6.0, h.hp);
            flash = 1.0 - smooth(0.02, 0.09, a);
            if w.hold < 0.5 && w.front < 0.5 {
                w.blink = w.blink.max(hard * (1.0 - smooth(0.10, 0.16, a)));
                w.brow = lerp(w.brow, -1.0, hard * (1.0 - smooth(0.16, 0.3, a)));
            }
            if a < dt {
                let d = [me[0] - h.at[0], me[1] - h.at[1]];
                let x = d[0] * U[0] + d[1] * U[1];
                self.pull.0 += (1.0 - w.hold) * w.loose.max(0.4) * hard * 300.0 * x.signum();
                self.pull.1 += (1.0 - w.hold) * hard * 160.0;
            }
        }
        // ---- the head on its spring
        let c = dmath::cos(PI * side);
        let goal = if w.all_round { w.head } else { (w.head.0 * c, w.head.1) };
        let flung = (
            -(kick[0] * U[0] + kick[1] * U[1]) * ACROSS,
            -(kick[0] * D[0] + kick[1] * D[1]) * TOWARD,
        );
        if !jump {
            self.pull = add(self.pull, mul(flung, 0.55 * w.loose));
        }
        const PARTS: i32 = 4;
        let h = dt / f64::from(PARTS);
        for _ in 0..PARTS {
            let f = sub(
                mul(sub(goal, self.head), w.quick * w.quick),
                mul(self.pull, 1.15 * w.quick),
            );
            self.pull = add(self.pull, mul(f, h));
            self.head = add(self.head, mul(self.pull, h));
        }
        if w.hold > 0.0 {
            let speed = mul(sub(goal, self.was), HZ);
            self.head = mid(self.head, goal, w.hold);
            self.pull = mid(self.pull, mul(speed, 0.6), w.hold);
        }
        self.was = goal;
        let gaze = if w.all_round { w.gaze } else { faced(side, w.gaze) };
        let ease = |r: f64| 1.0 - dmath::exp(-r * dt);
        let k1 = ease(34.0).max(w.hold);
        self.gaze = wrap(self.gaze + wrap(gaze - self.gaze) * k1);
        let root = if w.all_round { w.root } else { (w.root.0 * c, w.root.1) };
        self.root = mid(self.root, root, k1);
        self.bend = lerp(self.bend, w.bend, k1);
        self.front = lerp(self.front, w.front, ease(60.0));
        self.brow = lerp(self.brow, w.brow, ease(40.0));
        self.wings = lerp(self.wings, w.wings, ease(34.0));
        self.sweep = lerp(self.sweep, w.sweep, ease(30.0));
        self.tail = lerp(self.tail, w.tail, ease(40.0));
        self.facing = lerp(self.facing, w.facing, ease(22.0));
        self.twist = wrap(self.twist + wrap(w.twist - self.twist) * ease(24.0).max(w.hold));
        // ---- the feet
        let landed = self.feet.step(t, me, v, slides);
        if jump {
            self.feet = Feet::new(me);
        }
        let yaw = lerp(faced(side, self.lean), -0.5 * PI, self.facing) + self.twist;
        if let Some(i) = landed
            && fight
        {
            track.prints.push((t, self.feet.at[i], yaw, i));
        }
        // ---- what it holds
        let (held, neck_fat) = self.held(p, k, script, own, act, &now);
        let hp = p.hp_at(k, t) / 100.0;
        let pose = Pose {
            yaw,
            head: self.head,
            gaze: self.gaze,
            bend: self.bend,
            root: self.root,
            gape: w.gape.clamp(0.0, 1.0),
            front: self.front.clamp(0.0, 1.0),
            blink: w.blink.clamp(0.0, 1.0),
            brow: self.brow.clamp(-1.0, 1.0),
            wings: self.wings.clamp(0.0, 1.0),
            sweep: self.sweep,
            flap: w.flap,
            tail: self.tail,
            neck_fat,
            flash,
            dirt: if t < p.t_ko {
                smooth(0.85, 0.12, hp)
            } else {
                smooth(0.85, 0.12, hp) * (1.0 - smooth(g.t_glide, g.t_glide + 0.4, t))
            },
            ..Pose::default()
        };
        let gum = match act {
            Some(a) if a.what == Do::Bite && t > a.t0 + 0.1 => {
                let u = (t - a.t0 - 0.1) / (a.t1 - a.t0 - 0.1).max(1e-3);
                Some(Gum {
                    thin: smooth(0.2, 1.0, u),
                    sag: 7.0 * bump(u) + 2.0,
                })
            }
            _ => None,
        };
        if let (Some(Do::Wind { .. }), Some(h)) = (own, &held) {
            self.swung = Some(h.thing);
        }
        let (smear, out) = smear(act, &now, self.swung);
        Sample {
            pose,
            side,
            feet: self.feet.now(t, 5.0 + 3.0 * self.speed.min(2.0)),
            sit: w.sit,
            aim: w.aim.filter(|a| a.1 > 0.0),
            held,
            smear,
            gum,
            out,
            sx: w.sx,
            ring: if p.win == k {
                smooth(now.oh.0, now.oh.0 + 0.02, t) * (1.0 - smooth(g.t_glide - 0.35, g.t_glide - 0.05, t))
            } else {
                0.0
            },
        }
    }

    /// What it has in its beak now, and the lump in its neck.
    fn held(
        &self,
        p: &PictureCtx,
        k: usize,
        script: &Script,
        own: Option<Do>,
        act: Option<&Act>,
        n: &Now,
    ) -> (Option<Held>, Option<f64>) {
        let t = n.t;
        let mut fat = None;
        let gulp = script.gulps.iter().rev().find(|g| t >= g.0 && t < g.1);
        let mut one = script.holds(t).map(|(t0, thing)| {
            let a = t - t0;
            Held {
                thing,
                s: if matches!(thing, Thing::Letter { .. }) {
                    LETTER
                } else {
                    1.0
                },
                squash: 1.0 + 0.40 * dmath::exp(-a * 16.0) * dmath::cos(a * 48.0),
                way: Way::Beak,
            }
        });
        if let Some(&(t0, _, thing)) = gulp {
            let a = t - t0;
            if a < GULP {
                // down it goes
                one = Some(Held {
                    thing,
                    s: 1.0 - 0.75 * smooth(0.3 * GULP, GULP, a),
                    squash: 1.0,
                    way: Way::Beak,
                });
            } else {
                fat = Some(smooth(GULP, GULP + 0.38, a) * 1.15).filter(|u| *u < 1.0);
            }
            if let Some(act) = act
                && matches!(act.what, Do::Wind { how: 4, .. })
            {
                let u = (t - act.t0) / (act.t1 - act.t0);
                fat = Some(1.0 - smooth(0.25, 1.0, u));
            }
        }
        if let Some(a) = act
            && a.what == Do::Bite
            && let Some(pop) = script.pops.iter().find(|q| q.0 >= t && q.0 < a.t1 + 0.1)
        {
            // it comes out of them bit by bit
            let u = (t - a.t0 - 0.1) / (a.t1 - a.t0 - 0.1).max(1e-3);
            one = (u > 0.3).then(|| Held {
                thing: pop.1,
                s: lerp(0.45, 0.95, smooth(0.3, 1.0, u)),
                squash: 1.0 + 0.25 * smooth(0.5, 1.0, u),
                way: Way::Beak,
            });
        }
        let Some(h) = &mut one else {
            return (None, fat);
        };
        if let Some(f) = script.flips.iter().find(|f| t >= f.0 && t < f.1)
            && let Thing::Number { turn, .. } = &mut h.thing
        {
            let u = (t - f.0) / (f.1 - f.0);
            // it is seen as it is first, then it goes over with a flick
            *turn = smooth(0.35, 0.85, u);
        }
        if let Some(Do::Fetch { grab }) = own {
            h.s = lerp(2.1, LETTER, smooth(grab, grab + 0.4, t));
            h.squash = 1.0;
        }
        if let Some(Do::Through { how: 0 | 1, .. }) = own {
            // flat against them
            h.squash = 0.72;
        }
        if let Thing::Bar { lit, cut, bend, .. } = &mut h.thing {
            *lit = p.hp_at(1 - k, t) / 100.0;
            let x = act.map_or(0.0, |a| t - a.t0);
            match own {
                Some(Do::Work) => {
                    let x = x / n.beat;
                    let v = (x - 2.0) * n.beat;
                    let flat = if k == 0 { 0.0 } else { PI };
                    let up = smooth(3.12, 3.34, x);
                    let wild = 0.55 * dmath::exp(-v * 5.0) * dmath::sin(v * 34.0);
                    let hit = |x0: f64| {
                        let q = (x - x0) * n.beat;
                        if q >= 0.0 {
                            dmath::exp(-q * 14.0) * dmath::cos(q * 60.0)
                        } else {
                            0.0
                        }
                    };
                    *bend = -0.55 * (hit(2.5) + hit(3.0)) + 0.9 * wild;
                    let c = if k == 0 { 1.0 } else { -1.0 };
                    h.way = Way::Turned(flat + c * (0.10 + wild + 1.45 * up));
                    h.squash = 1.0;
                }
                Some(Do::Grip) => h.way = Way::Shared,
                Some(Do::Wind { side, .. } | Do::Through { side, .. }) if *cut == Cut::Whole => {
                    // so long that its end comes late
                    *bend = 0.40 * side * smooth(0.0, 0.05, x);
                }
                _ => {}
            }
        }
        (one, fat)
    }
}

/// The smear of a swing at this moment, and the way its head is out.
fn smear(act: Option<&Act>, n: &Now, thing: Option<Thing>) -> (Option<Smear>, Option<f64>) {
    let (Some(a), Some(thing)) = (act, thing) else {
        return (None, None);
    };
    let (x, long) = (n.t - a.t0, a.t1 - a.t0);
    match a.what {
        Do::Wind {
            how: how @ (0 | 1 | 3),
            side,
        } => {
            let s = arc(how, x, long);
            let was = arc(how, (x - 0.055).max(0.0), long);
            let fast = (s - was) / 0.055;
            let on = smooth(9.0, 20.0, fast);
            let one = (on > 0.0).then_some(Smear {
                from: n.foe - side * was.max(s - 2.6),
                to: n.foe - side * s,
                a: on,
                thing,
            });
            (one, Some(n.foe - side * s))
        }
        Do::Through {
            how: how @ (0 | 1 | 3),
            side,
        } => {
            let s = past(how, x);
            let from = lerp(-1.7, s, smooth(0.03, 0.19, x));
            let one = (x < 0.19).then_some(Smear {
                from: n.foe - side * from,
                to: n.foe - side * s,
                a: 1.0 - smooth(0.08, 0.19, x),
                thing,
            });
            (one, (x < 0.24).then_some(n.foe - side * s))
        }
        _ => (None, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every blow of every kind is drawn back first and lands exactly on its time.
    #[test]
    fn blows_land_on_their_time() {
        for how in [0, 1, 3] {
            for long in [0.18, 0.24, 0.45, 0.6] {
                assert!(arc(how, long, long).abs() < 1e-9, "{how} {long}");
                assert!(arc(how, 0.5 * long, long) < -1.0, "{how} {long}: drawn back");
                // it never swings back before the blow lands once the swing has begun
                let hit = long - SWING.min(0.45 * long);
                let mut was = arc(how, hit, long);
                for i in 1..=20 {
                    let s = arc(how, hit + (long - hit) * f64::from(i) / 20.0, long);
                    assert!(s >= was - 1e-9);
                    was = s;
                }
            }
            assert!(past(how, 0.0).abs() < 1e-9, "the blow stands still for a moment");
            assert!(past(how, HOLD).abs() < 1e-9);
            assert!(past(how, 0.3) > 1.0);
        }
    }

    /// Turning round goes past us and never jumps, and the beak stays as far up on both sides.
    #[test]
    fn it_turns_past_the_viewer() {
        let mut was = faced(0.0, 0.3);
        for i in 1..=100 {
            let a = faced(f64::from(i) / 100.0, 0.3);
            assert!(wrap(a - was).abs() < 0.1);
            was = a;
        }
        assert!((dmath::sin(faced(0.5, 0.3)) + 1.0).abs() < 1e-9, "toward us half way");
        assert!((dmath::sin(faced(1.0, 0.3)) - dmath::sin(0.3)).abs() < 1e-9);
        assert!((dmath::cos(faced(1.0, 0.3)) + dmath::cos(0.3)).abs() < 1e-9);
    }

    /// Feet stay on the floor where they were put, keep up with a run, and stand still with the ball.
    #[test]
    fn feet_are_planted() {
        let mut f = Feet::new([0.0, 0.0]);
        let (dt, v) = (1.0 / HZ, [3.6, -3.6]);
        let mut p = [0.0, 0.0];
        let mut steps = 0;
        for i in 0..60 {
            let was = f;
            p = [p[0] + v[0] * dt, p[1] + v[1] * dt];
            let t = f64::from(i) * dt;
            if f.step(t, p, v, false).is_some() {
                steps += 1;
            }
            for j in 0..2 {
                assert!(gap(f.at[j], stance(p, j)) < 0.75, "foot {j} is left behind");
                if was.on[j].is_none() && f.on[j].is_none() {
                    assert_eq!(was.at[j], f.at[j], "foot {j} slips");
                }
            }
        }
        assert!(steps >= 8, "{steps} steps");
        for i in 60..120 {
            f.step(f64::from(i) * dt, p, [0.0; 2], false);
        }
        let was = f.at;
        f.step(2.1, p, [0.0; 2], false);
        assert_eq!(was, f.at, "it stands");
    }

    #[test]
    fn a_number_is_read_with_its_sign() {
        assert_eq!(said("-33"), 33);
        assert_eq!(said("7"), 7);
        assert_eq!(said(""), 0);
    }
}
