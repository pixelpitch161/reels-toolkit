//! Before the bell and after the K.O. (their times: `drums/when.rs`). Until the count it is a toy that nobody has wound up; on 3, 2 and 1 its key turns by itself, one eye
//! opens, and FIGHT! is a clap at thin air. When it has won, what is left of the enemy is flat: that goes on a stand and is the ride cymbal, the tiny one claps
//! along on 2 and 4, and it runs down; and opens one eye. When it has lost, a spring jumps out of it and its key rolls off; the tiny one comes out from
//! under the hat, looks at us, claps once, and drags the key round behind it.

use bf_core::dmath::{self, PI, TAU};
use bf_core::show::HITSTOP;
use bf_picture::config::ease;
use bf_picture::look::{FrameCtx, Phase};
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene::R_BALL as R;

use super::act::{Body, Now, SLAMS, Scene, lerp, screen, taps};
use super::empty::{SEAT, UNDER};
use super::foe::{colour, disc, sprite};
use super::monkey::{self, BRASS, CYMBAL, Eyes, HAT_TOP, Hands, Mouth, Pen, Pose, RP, STEEL, Tail};
use super::show::{Flat, LATER, Show, W2, ramp, ss, ud};
use crate::fighters::drums::when::{self, JERK, Lost, Won};
use crate::fighters::shared::lay::{Board, Lay, P2, WHITE};

/// How big it is as it plays on the enemy.
const BIG: f64 = 1.42;
/// How far from the middle it sits at least when it has lost (the winner is there), and at most.
const CLEAR: f64 = 2.8;
const INSIDE: f64 = 2.4;
/// The stand on its board: where its foot is, where the cymbal is on it; and in the ring, so far to the side.
const STAND: P2 = (57.0, 27.0);
const RIDE: P2 = (57.0, -20.0);
const ASIDE: f64 = 2.2;
/// The ride: how long and how high its oval is, how it leans.
const OVAL: P2 = (35.0, 11.0);
const LEANS: f64 = -12.0;
/// How far the hat is up over the tiny one.
const LIFTS: f64 = 21.0;
/// Seconds a special that the K.O. fell into still has.
const LINGERS: f64 = 0.45;
/// Where the key comes to lie, on its board.
const LIES: P2 = (72.0, 24.0);

/// All in the effects' clock.
#[derive(Clone, Debug)]
pub(super) struct Ends {
    /// The count: 3, 2, 1, FIGHT!
    count: [f64; 4],
    ko: f64,
    /// From here on it does what is said here.
    from: f64,
    /// Both leave for their corners; and are there.
    home: f64,
    rev: f64,
    won: Option<Won>,
    lost: Option<Lost>,
    /// Where it was at the K.O., and where it sits when it has lost.
    last: W2,
    sits: W2,
    /// Which side its enemy is on, before the bell (1 right).
    side: f64,
    /// To which side its spring leans when it has lost: away from the winner (1 right); the key goes the other way.
    leans: f64,
    /// It lay in the corner, run down, as its giant did it.
    asleep: bool,
}

impl Default for Ends {
    fn default() -> Ends {
        Ends {
            count: [-9.0; 4],
            ko: LATER,
            from: LATER,
            home: LATER,
            rev: LATER,
            won: None,
            lost: None,
            last: [0.0; 2],
            sits: [0.0; 2],
            side: 1.0,
            leans: -1.0,
            asleep: false,
        }
    }
}

pub(super) fn read(show: &mut Show, p: &PictureCtx) {
    let g = &p.show.grid;
    let k = show.k;
    let fx = |t: f64| t - HITSTOP;
    let ko = p.t_ko;
    let mut e = Ends {
        count: g.count.map(|c| c.0),
        ko,
        from: ko + 0.02,
        home: fx(g.t_glide),
        rev: fx(g.t_rev),
        last: p.run.p(p.run.last(), k),
        side: if k == 0 { 1.0 } else { -1.0 },
        ..Ends::default()
    };
    if p.win != k {
        for q in &mut show.empties {
            q.end = q.end.min(ko + 0.02);
        }
        for q in &mut show.tricks {
            q.end = q.end.min(ko + 0.02);
        }
        for q in &mut show.rounds {
            q.end = q.end.min(ko + 0.02);
        }
        e.sits = sits_at(e.last, k);
        e.leans = if e.sits[0] > e.sits[1] { 1.0 } else { -1.0 };
        if !p.looks.get(p.win).is_some_and(|l| l.takes_ko()) {
            let l = when::lost(p.t_hs, g.beat, g.t_glide);
            e.lost = Some(Lost {
                spring: fx(l.spring),
                rolls: fx(l.rolls),
                falls: fx(l.falls),
                lifts: fx(l.lifts),
                clap: fx(l.clap),
                grabs: fx(l.grabs),
                gone: fx(l.gone),
            });
        }
        show.ends = e;
        return;
    }
    let w = when::won(p.t_hs, g.beat, g.t_glide);
    // whatever it was in the middle of goes on for a moment
    let under_way = |end: f64| end > ko;
    let mut lets_go = ko + 0.35;
    if let Some(q) = show.empties.last_mut().filter(|q| under_way(q.end)) {
        q.end = q.end.min(ko + LINGERS);
        e.from = ko + LINGERS;
    }
    if let Some(q) = show.tricks.last_mut().filter(|q| under_way(q.end)) {
        q.end = q.end.min(ko + LINGERS);
        e.from = ko + LINGERS;
    }
    if let Some(q) = show.rounds.last_mut().filter(|q| under_way(q.end)) {
        e.from = ko + LINGERS;
        if q.crash.is_some() {
            // the plates open; there it is in the brass; and the giant goes
            q.open = q.open.min(ko + 0.7);
            q.finger = (q.finger.0.min(q.open + 0.3 * g.beat), LATER);
            q.end = q.end.min(q.open + 1.9 * g.beat);
            e.from = q.open + 0.4;
            e.asleep = true;
            lets_go = q.open + 0.45;
        } else {
            q.end = q.end.min(ko + LINGERS);
        }
    }
    let flat = super::foe::flat(show, ko).is_some();
    let lies = if flat { lets_go } else { ko + 0.02 };
    if let Some(q) = show.flats.last_mut().filter(|_| flat) {
        q.until = lies;
    }
    show.flats.push(Flat {
        t: lies,
        floor: true,
        angle: 0.0,
        until: fx(w.flip),
    });
    e.won = Some(Won {
        there: fx(w.there),
        flip: fx(w.flip),
        on: fx(w.on),
        strokes: w.strokes.iter().map(|&(t, l)| (fx(t), l)).collect(),
        claps: w.claps.iter().map(|&t| fx(t)).collect(),
        slows: fx(w.slows),
        stops: fx(w.stops),
        eye: fx(w.eye),
    });
    show.ends = e;
}

/// Where it sits when it has lost: out of the winner's way, inside the ropes, with room to its right for the key.
fn sits_at(p: W2, k: usize) -> W2 {
    let n = dmath::hypot(p[0], p[1]);
    let way = if n > 0.3 {
        [p[0] / n, p[1] / n]
    } else {
        ud(if k == 0 { -0.8 } else { 0.8 }, 0.6)
    };
    let far = n.max(CLEAR);
    [
        (way[0] * far).clamp(-INSIDE, INSIDE),
        (way[1] * far).clamp(-INSIDE, INSIDE),
    ]
}

// ------------------------------------------------------------------ the balls

/// What the ends do to a ball: its own, or the enemy's.
pub(super) fn state(show: &Show, mine: bool, st: &mut BallState, t: f64, phase: Phase, gl: f64) {
    let e = &show.ends;
    if phase != Phase::Tail {
        return;
    }
    if !mine {
        if e.won.is_some() {
            // it goes home from the stand
            let q = ud(ASIDE, 0.0);
            let far = 1.0 - gl;
            st.p[0] += (q[0] - show.foe_last[0]) * far;
            st.p[1] += (q[1] - show.foe_last[1]) * far;
        }
        return;
    }
    if let Some(w) = &e.won {
        if gl <= 0.0 {
            let u = ease(ramp(e.from, w.there, t));
            st.p = [e.last[0] * (1.0 - u), e.last[1] * (1.0 - u)];
        }
        let k = 1.0 + (BIG - 1.0) * ss(w.there - 0.35, w.there, t) * (1.0 - ss(e.home, e.home + 0.45, t));
        st.scale = k;
        st.glow = 0.0;
    }
    if e.lost.is_some() {
        st.shattered = false;
        st.vis = true;
        st.glow = 0.0;
        st.scale = 1.0;
        // the blow throws it there; it slides the last bit
        let u = ramp(e.ko, e.ko + 0.5, t);
        let u = 1.0 - (1.0 - u) * (1.0 - u);
        for i in 0..2 {
            st.p[i] += (e.sits[i] - e.last[i]) * u * (1.0 - gl);
        }
    }
}

/// Whether its number would be in the way.
pub(super) fn hides(show: &Show, t: f64) -> bool {
    let e = &show.ends;
    t < e.home + 0.1 && (e.lost.is_some() && t > e.ko + 1e-3 || e.won.as_ref().is_some_and(|w| t >= w.there - 0.35))
}

/// How its ball is, if the ends say so.
pub(super) fn body(show: &Show, t: f64, b: &mut Body) -> bool {
    let e = &show.ends;
    if t < e.count[3] {
        b.lift = 0.02;
        for c in &e.count[..3] {
            // the key jerks, and it with it
            let u = t - c;
            if (0.0..JERK).contains(&u) {
                b.lift += 0.05 * dmath::sin(40.0 * u).abs();
            }
        }
        b.lift += 0.5 * dmath::sin(PI * ramp(e.count[3] - 0.2, e.count[3] + 0.02, t));
        return true;
    }
    if t < e.from || e.won.is_none() && e.lost.is_none() {
        return false;
    }
    b.lift = 0.02;
    if let Some(w) = &e.won {
        if t < w.there {
            let n = (t - e.from) / (0.5 * show.beat);
            b.lift = 0.1 + 0.18 * dmath::sin(PI * n).abs();
        } else {
            let k = 1.0 + (BIG - 1.0) * ss(w.there - 0.35, w.there, t) * (1.0 - ss(e.home, e.home + 0.45, t));
            b.lift += 1.05 * R * (k - 1.0);
            // it nods with the beat
            if t > w.on && t < w.slows {
                let on = ((t - w.on) / show.beat).rem_euclid(1.0);
                b.sy -= 0.05 * dmath::exp(-on / 0.15);
                b.sx += 0.04 * dmath::exp(-on / 0.15);
            }
        }
    }
    if let Some(l) = &e.lost {
        if t < l.spring {
            b.lift += 0.7 * dmath::sin(PI * ramp(e.ko, e.ko + 0.4, t));
        } else {
            let u = t - l.spring;
            b.lift += 0.35 * dmath::sin(PI * ramp(0.0, 0.25, u));
            let k = 0.16 * dmath::exp(-u / 0.16) * dmath::cos(26.0 * u);
            b.sx -= k;
            b.sy += k;
        }
    }
    true
}

// ------------------------------------------------------------------ the toy

/// Nobody has wound it up: it sits there.
fn dead(e: &Ends, pose: &mut Pose) {
    pose.way = (0.3 * e.side, 0.954);
    pose.looks = Some((0.0, 1.0));
    pose.tilt = 13.0;
    pose.feet = [0.0; 2];
    pose.sits = 0.6;
    pose.eyes = Eyes::Shut;
    pose.mouth = Mouth::Flat;
    pose.hands = Hands::Down;
    pose.tail = Tail::Lies;
    pose.key = 1.0;
    pose.blur = false;
}

/// How open its key is to us after so many turns.
fn open(turns: f64) -> f64 {
    dmath::cos(TAU * turns).abs()
}

pub(super) fn pose(_p: &PictureCtx, q: &Scene<'_>, pose: &mut Pose) -> bool {
    let (show, t) = (q.show, q.t);
    let e = &show.ends;
    if t < e.count[3] + 0.26 {
        counts(e, t, pose);
        return true;
    }
    if t < e.from {
        return false;
    }
    if t >= e.home {
        dead(e, pose);
        if e.won.is_some() && t < e.rev {
            pose.eyes = Eyes::One;
        }
        if t >= e.rev {
            return true;
        }
        pose.hat = Some(10.0 * dmath::sin(PI * ramp(e.home, e.home + 0.3, t)));
        return true;
    }
    if let Some(w) = &e.won {
        wins(q, e, w, pose);
        return true;
    }
    if let Some(l) = &e.lost {
        loses(q, e, l, pose);
        return true;
    }
    false
}

/// 3, 2, 1: krrk, krrk, krrk; FIGHT!
fn counts(e: &Ends, t: f64, pose: &mut Pose) {
    dead(e, pose);
    let turns: f64 = e.count[..3].iter().map(|&c| 0.5 * ss(c, c + JERK, t)).sum();
    pose.key = open(turns);
    pose.tilt = 13.0 * (1.0 - turns / 1.5);
    let jump = |c: f64| dmath::sin(PI * ramp(c + JERK - 0.06, c + JERK + 0.12, t));
    pose.hat = Some(5.0 * e.count[..3].iter().map(|&c| jump(c)).fold(0.0, f64::max));
    if t >= e.count[1] {
        pose.eyes = Eyes::Half;
    }
    if t >= e.count[2] + JERK {
        pose.eyes = Eyes::One;
    }
    let up = e.count[3] - 0.24;
    if t < up {
        return;
    }
    // at thin air
    let hit = e.count[3];
    pose.sits = 0.0;
    pose.tail = Tail::Folded;
    pose.way = (0.97 * e.side, 0.24);
    pose.looks = Some((0.75 * e.side, 0.66));
    pose.eyes = Eyes::Big;
    pose.mouth = Mouth::Wide;
    let ahead = (pose.way.0 * 40.0, pose.way.1 * 40.0 - 4.0);
    pose.hands = if t < hit - 0.075 {
        let u = ss(up, hit - 0.1, t);
        Hands::Apart {
            spread: 34.0 + 18.0 * u,
            reach: 4.0 + 13.0 * u,
        }
    } else if t < hit {
        let v = ramp(hit - 0.075, hit, t);
        Hands::At {
            to: lerp((pose.way.0 * 17.0, -4.0), ahead, v),
            gap: 52.0 - 46.0 * v * v,
            r: CYMBAL + (SLAMS - CYMBAL) * v,
        }
    } else {
        let kick = dmath::exp(-(t - hit) / 0.05);
        let u = ramp(hit + 0.14, hit + 0.26, t);
        Hands::At {
            to: ahead,
            gap: 5.0 + 3.0 * kick + 27.0 * u,
            r: SLAMS + 5.0 * kick + (CYMBAL - SLAMS) * u,
        }
    };
}

/// Every eighth beat it throws its left stick up and catches it: how far that is on its way (0 to 1).
fn tossed(w: &Won, beat: f64, t: f64) -> Option<f64> {
    let hit = w
        .claps
        .iter()
        .enumerate()
        .filter(|(i, c)| i % 4 == 1 && **c + 1.8 * beat < w.slows)
        .map(|(_, c)| c + 0.15 * beat);
    let u = hit.map(|c| (t - c) / (1.5 * beat)).find(|u| (0.0..1.0).contains(u))?;
    Some(u)
}

/// Its stroke at `t` for strokes at `all`: 0 as it hits, 1 up.
fn stroke(all: impl Iterator<Item = f64>, t: f64) -> f64 {
    let (mut last, mut next) = (9.0_f64, 9.0_f64);
    for s in all {
        if s <= t {
            last = last.min(t - s);
        } else {
            next = next.min(s - t);
        }
    }
    ramp(0.03, 0.17, last) * ramp(0.0, 0.08, next)
}

fn wins(q: &Scene<'_>, e: &Ends, w: &Won, pose: &mut Pose) {
    let (t, beat) = (q.t, q.show.beat);
    pose.looks = None;
    pose.tilt = 0.0;
    pose.feet = [0.0; 2];
    pose.deg = 0.0;
    pose.blur = false;
    // its key: slower and slower, as it plays
    let to = t.min(w.stops);
    let slow = (to - w.slows).max(0.0);
    let long = (w.stops - w.slows).max(0.1);
    pose.key = open(1.1 * (to.min(w.slows) - e.from) + 1.1 * (slow - 0.5 * slow * slow / long));
    if t < w.there {
        // it waddles to the middle
        let n = (t - e.from) / (0.5 * beat);
        let left = n.floor().rem_euclid(2.0) < 1.0;
        let step = dmath::sin(PI * n.rem_euclid(1.0));
        let u = ss(0.5, 1.0, ramp(e.from, w.there, t));
        let me = q.toward([0.0, 0.0]);
        let v = lerp(me, (0.0, 1.0), u);
        let n = dmath::hypot(v.0, v.1).max(1e-6);
        pose.way = if n < 0.1 { (0.0, 1.0) } else { (v.0 / n, v.1 / n) };
        pose.feet[usize::from(left)] = 9.0 * step;
        pose.tilt = if left { 9.0 } else { -9.0 } * step;
        pose.tail = taps((t - e.from) / beat);
        (pose.eyes, pose.mouth) = (Eyes::Open, Mouth::Grin);
        if e.asleep {
            pose.hat = Some(16.0 * dmath::sin(PI * ramp(e.from, e.from + 0.3, t)));
        }
        return;
    }
    pose.way = (0.0, 1.0);
    pose.sits = 1.0;
    (pose.eyes, pose.mouth) = (Eyes::Open, Mouth::Grin);
    if t < w.flip - 0.12 {
        // down with the cymbals
        pose.hands = Hands::Down;
        pose.tail = Tail::Plays(ss(w.there, w.flip - 0.3, t));
        pose.looks = Some((0.0, 1.0));
        return;
    }
    let out = t >= w.stops;
    let ride = if out {
        0.5
    } else {
        stroke(w.strokes.iter().map(|s| s.0).chain([w.on]), t)
    };
    let belly = if out { 0.35 } else { stroke(w.claps.iter().copied(), t) };
    let hand = |x: f64, y: f64, k: f64| (x, y - 12.0 * k);
    let toss = tossed(w, beat, t).is_some();
    pose.hands = Hands::Sticks([
        if toss {
            // (the stick is in the air)
            ((-36.0, -4.0), (-36.0, -4.0))
        } else {
            (hand(-36.0, 8.0, belly), (-13.0 - 12.0 * belly, 1.0 - 34.0 * belly))
        },
        (hand(31.0, 2.0, ride), (43.0 - 6.0 * ride, -24.0 - 30.0 * ride)),
    ]);
    if t < w.on {
        // tok; and up it goes
        let u = t - w.flip;
        pose.tail = Tail::Plays(if u < 0.0 { ramp(0.0, 0.12, -u) } else { ss(0.08, 0.3, u) });
        pose.looks = Some((0.5, 0.86));
        pose.eyes = Eyes::Big;
        return;
    }
    if out {
        dead(e, pose);
        pose.way = (0.0, 1.0);
        pose.sits = 1.0;
        pose.key = open(1.1 * (w.slows - e.from) + 0.55 * long);
        pose.hands = Hands::Sticks([((-37.0, 17.0), (-24.0, -8.0)), ((35.0, 12.0), (47.0, -10.0))]);
        if t >= w.eye {
            pose.eyes = Eyes::One;
        }
        return;
    }
    // the tiny one is under the hat, and claps on 2 and 4
    let up = ss(w.on + 0.5 * beat, w.on + 0.9 * beat, t) * (1.0 - ss(w.stops - 0.5 * beat, w.stops - 0.2 * beat, t));
    pose.hat = Some(LIFTS * up);
    pose.tail = if up > 0.0 {
        Tail::Swings((-9.0, -HAT_TOP + 16.0 - LIFTS * up))
    } else {
        Tail::Plays(1.0)
    };
    if up > 0.4 {
        let near = w.claps.iter().map(|c| (t - c).abs()).fold(9.0, f64::min);
        pose.tiny = Some((SEAT, UNDER, near > 0.07));
    }
    // it looks at what it plays on, and its foot goes with it
    let bar = ((t - w.on) / (4.0 * beat)).rem_euclid(2.0);
    pose.looks = Some(if toss {
        (-0.6, 0.8)
    } else if bar < 1.0 {
        (0.55, 0.83)
    } else {
        (0.1, 0.99)
    });
    let on = ((t - w.on) / beat).rem_euclid(1.0);
    pose.feet[1] = 6.0 * ramp(0.35, 0.8, on) * (1.0 - ramp(0.92, 1.0, on));
    pose.tilt = 5.0 * dmath::sin(PI * (t - w.on) / beat);
    if t > w.slows {
        let u = ramp(w.slows, w.stops, t);
        pose.tilt = 13.0 * u;
        pose.eyes = Eyes::Half;
        pose.mouth = Mouth::Flat;
        pose.looks = Some((0.3, 0.95));
    }
}

fn loses(q: &Scene<'_>, e: &Ends, l: &Lost, pose: &mut Pose) {
    let (t, beat) = (q.t, q.show.beat);
    pose.deg = 0.0;
    if t < l.spring {
        // something in it is loose
        pose.looks = None;
        pose.eyes = Eyes::Out;
        pose.mouth = Mouth::Oh;
        pose.tail = Tail::Folded;
        pose.blur = true;
        pose.hands = Hands::Apart {
            spread: 40.0,
            reach: 6.0 + 4.0 * dmath::sin(60.0 * t),
        };
        return;
    }
    dead(e, pose);
    pose.way = (0.0, 1.0);
    pose.sits = 1.0;
    pose.tilt = -14.0;
    let winds = e.home - 1.5 * beat;
    pose.keyed = t < l.rolls || t >= winds;
    if t < l.falls {
        (pose.eyes, pose.mouth) = (Eyes::Out, Mouth::Oh);
    }
    let bang = 26.0 * dmath::sin(PI * ramp(l.spring, l.spring + 0.32, t));
    let runs = l.clap + 0.45 * (l.grabs - l.clap);
    let up = ss(l.lifts, l.lifts + 0.14, t) * (1.0 - ss(runs + 0.1, runs + 0.2, t));
    pose.hat = Some(bang.max(LIFTS * up));
    if up > 0.5 && t < runs {
        pose.tiny = Some((SEAT, UNDER, (t - l.clap).abs() > 0.09));
        pose.tilt = 0.0;
    }
    if t >= winds {
        // wound up again: krrrrk
        let n = (12.0 * ramp(winds, e.home, t)).floor();
        pose.key = open(n / 8.0 + 0.06);
        pose.tilt = -14.0 + 27.0 * ramp(winds, e.home, t);
    }
}

// ------------------------------------------------------------------ what belongs to it

/// Its key round its own middle at `c`.
fn loose(l: &mut Lay, b: Board, s: f64, c: P2, deg: f64, open: f64) {
    let a = deg.to_radians();
    let from = (c.0 - 11.0 * dmath::cos(a), c.1 - 11.0 * dmath::sin(a));
    monkey::part(l, b, s, |g| monkey::key(g, from, deg, open, false, 1.0));
}

/// The stand with the enemy on it, or what came out of it: on the layers behind and before its ball.
pub(super) fn things(p: &PictureCtx, show: &Show, f: &FrameCtx<'_>, t: f64, now: &Now, [back, front]: [&mut Lay; 2]) {
    let e = &show.ends;
    if t < e.from || t >= e.home + 0.12 {
        return;
    }
    let b = monkey::board(now.c, now.s, 0.0);
    let s = now.s;
    if let Some(w) = e.won.as_ref().filter(|w| t >= w.flip - 0.12) {
        let up = ss(w.flip, w.on - 0.1, t) * (1.0 - ss(e.home - 0.02, e.home + 0.12, t));
        if let Some(u) = tossed(w, show.beat, t) {
            let c = (-36.0 + 3.0 * dmath::sin(PI * u), -12.0 - 62.0 * dmath::sin(PI * u));
            let a = -0.9 - TAU * 3.0 * u;
            let (dx, dy) = (16.0 * dmath::cos(a), 16.0 * dmath::sin(a));
            monkey::part(front, b, s, |g| {
                monkey::stick(g, (c.0 - dx, c.1 - dy), (c.0 + dx, c.1 + dy), 4.5);
            });
        }
        // its cymbals lie beside it
        for (x, y) in [(-47.0, 25.0), (-38.0, 29.0)] {
            monkey::part(back, b, s, |g| monkey::brass(g, (x, y), 15.0, 6.0, 0.0));
        }
        if up > 0.0 {
            stand(front, b, s, up);
        }
        if t >= w.on && t < e.home {
            let (at, deg) = ride(w, t);
            let foe = 1 - show.k;
            let spr = sprite(p, foe, &f.fs[foe], t, RP);
            let c = b.at(at.0, at.1);
            disc(front, c, OVAL.0 * s, OVAL.1 * s, deg, colour(p, foe), &spr, 0.0);
            monkey::part(front, b, s, |g| {
                g.oval(at.0, at.1 - 4.0, 3.4, 2.6, 0.0, BRASS[0]);
                g.line(&[(at.0, at.1 - 4.0), (at.0, at.1 - 10.0)], 2.0, STEEL[0]);
            });
            // ting
            let near = w
                .strokes
                .iter()
                .map(|q| t - q.0)
                .filter(|u| *u >= 0.0)
                .fold(9.0, f64::min)
                .min(t - w.on);
            if near < 0.1 {
                let c = b.at(at.0 + 4.0, at.1 - 16.0);
                monkey::rays(front, c, 9.0 * s, 16.0 * s, 7, 0.2, 2.0, WHITE);
            }
        }
    }
    if let Some(l) = e.lost.as_ref() {
        let winds = e.home - 1.5 * show.beat;
        if t >= l.spring && t < winds + 0.12 {
            coil(front, b, s, e.leans, t - l.spring, 1.0 - ramp(winds, winds + 0.12, t));
        }
        if t >= l.rolls && t < l.gone {
            key_goes(back, front, b, s, -e.leans, l, t);
        }
        // now and then the tiny one looks out from behind it, on one side and on the other
        let n = (t - l.gone) / (4.0 * show.beat);
        if n >= 0.5 && t < winds - 0.2 {
            let v = (n - 0.5).rem_euclid(1.0) * 4.0;
            let out = ss(0.0, 0.3, v) * (1.0 - ss(2.0, 2.3, v));
            let sg = if (n - 0.5).rem_euclid(2.0) < 1.0 {
                -e.leans
            } else {
                e.leans
            };
            if out > 0.0 {
                let c = b.at(sg * (12.0 + 20.0 * out), 3.0);
                monkey::tiny(
                    back,
                    c,
                    0.9 * s,
                    true,
                    if v % 1.0 > 0.85 { Eyes::Shut } else { Eyes::Open },
                );
            }
        }
    }
}

/// The stand of a cymbal, so far up.
fn stand(l: &mut Lay, b: Board, s: f64, up: f64) {
    let (x, y) = STAND;
    let top = y + (RIDE.1 - y) * up;
    monkey::part(l, b, s, |g: &mut Pen<'_>| {
        let hub = (x, y - 11.0 * up);
        for dx in [-13.0, 13.0] {
            g.line(&[hub, (x + dx * up, y + 1.0)], 3.0, STEEL[1]);
        }
        g.line(&[(x, y + 3.0), (x, top)], 4.0, STEEL[1]);
        g.line(&[(x - 0.8, y + 2.0), (x - 0.8, top)], 1.6, STEEL[0]);
        g.oval(x, y - 20.0 * up, 3.4, 3.0, 0.0, STEEL[0]);
    });
}

/// Where the ride is on its stand at `t`, and how it leans: it swings from every stroke.
fn ride(w: &Won, t: f64) -> (P2, f64) {
    let near = w
        .strokes
        .iter()
        .filter(|q| q.0 <= t)
        .map(|q| (t - q.0, q.1))
        .next_back();
    let (u, loud) = near.unwrap_or((t - w.on, 1.4));
    let k = loud * dmath::exp(-u / 0.22);
    (RIDE, LEANS + 11.0 * k * dmath::cos(21.0 * u))
}

/// The spring that has jumped out of it.
fn coil(l: &mut Lay, b: Board, s: f64, side: f64, u: f64, left: f64) {
    let long = 42.0 * left * ramp(0.0, 0.06, u) * (1.0 + 0.55 * dmath::exp(-u / 0.45) * dmath::cos(17.0 * u));
    let sway = 0.5 * dmath::exp(-u / 0.8) * dmath::sin(9.0 * u) + 0.05 * dmath::sin(3.0 * u);
    let a = -0.5 * PI + side * 0.72 + sway;
    let (ux, uy) = (dmath::cos(a), dmath::sin(a));
    let from = (13.0 * side, -10.0);
    let at = |v: f64, w: f64| (from.0 + ux * v - uy * w, from.1 + uy * v + ux * w);
    let turns: Vec<P2> = (0..=64)
        .map(|i| {
            let v = f64::from(i) / 64.0;
            let w = TAU * 7.0 * v;
            at(long * v + 2.6 * dmath::cos(w), 7.0 * dmath::sin(w))
        })
        .collect();
    monkey::part(l, b, s, |g| {
        g.line(&turns, 2.6, STEEL[1]);
        let lit: Vec<P2> = turns.iter().map(|q| (q.0 - 0.6, q.1 - 0.6)).collect();
        g.line(&lit, 1.0, STEEL[0]);
    });
    // a little wheel hangs on its end
    let c = at(long + 4.0, 0.0);
    monkey::part(l, b, s, |g| {
        for i in 0..8 {
            let a = PI * f64::from(i) / 4.0 + 4.0 * sway;
            g.line(
                &[c, (c.0 + 8.0 * dmath::cos(a), c.1 + 8.0 * dmath::sin(a))],
                3.0,
                BRASS[1],
            );
        }
        g.oval(c.0, c.1, 6.0, 6.0, 0.0, BRASS[0]);
        g.oval(c.0, c.1, 2.0, 2.0, 0.0, BRASS[1]);
    });
}

/// The key: it rolls off, falls over, and the tiny one drags it round behind the big one.
fn key_goes(back: &mut Lay, front: &mut Lay, b: Board, s: f64, side: f64, l: &Lost, t: f64) {
    let from = (24.0, 12.0);
    let on = |p: P2| (side * p.0, p.1);
    if t < l.falls {
        // on the rim of its blades, slower and slower; and it wobbles down
        let u = ramp(l.rolls, l.falls, t);
        let far = 1.0 - (1.0 - u) * (1.0 - u);
        let c = lerp(from, (LIES.0, LIES.1 - 9.0), far);
        let hop = 9.0 * dmath::sin(PI * ramp(0.0, 0.2, u));
        let down = ss(0.72, 1.0, u);
        let open = 1.0 - 0.62 * down + 0.2 * down * dmath::sin(40.0 * u);
        loose(
            front,
            b,
            s,
            on((c.0, c.1 - hop + 9.0 * down)),
            90.0 + side * 420.0 * far,
            open,
        );
        return;
    }
    let u = ramp(l.grabs, l.gone, t);
    // four tugs
    let n = (4.0 * u).floor();
    let tug = (n + ss(0.0, 0.5, 4.0 * u - n)) / 4.0;
    let key = lerp(LIES, (4.0, 14.0), tug);
    let deg = 90.0 + side * 420.0;
    let layer = if key.0 > 34.0 { &mut *front } else { &mut *back };
    loose(layer, b, s, on(key), deg, 0.38);
    let runs = l.clap + 0.45 * (l.grabs - l.clap);
    if t < runs {
        return;
    }
    let (at, open) = if t < l.grabs {
        // out from under the hat: a leap, and it is there
        let v = ramp(runs, l.grabs, t);
        let to = (LIES.0 - 17.0, LIES.1 - 6.0);
        let q = lerp(SEAT, to, v);
        ((q.0, q.1 - 34.0 * dmath::sin(PI * v)), true)
    } else {
        let lean = 3.0 * dmath::sin(PI * (4.0 * u - n));
        ((key.0 - 17.0 - lean, key.1 - 6.0 - 0.6 * lean), false)
    };
    let c = b.at(side * at.0, at.1);
    monkey::tiny(layer, c, 0.9 * s, open, Eyes::Open);
}

/// The flat enemy on its way up and over to the stand: tok, and it flies.
pub(super) fn flies(p: &PictureCtx, show: &Show, f: &FrameCtx<'_>, t: f64) -> Option<Lay> {
    let w = show.ends.won.as_ref().filter(|w| t >= w.flip && t < w.on)?;
    let (me, foe) = (&f.fs[show.k], 1 - show.k);
    let u = ramp(w.flip, w.on, t);
    let from = screen(f.cam, show.foe_last, 0.2);
    let s = super::act::scale(f.cam, me);
    let b = monkey::board(screen(f.cam, me.p, R + me.lift), s, 0.0);
    let q = lerp(from, b.at(RIDE.0, RIDE.1), u);
    let c = (q.0, q.1 - 105.0 * dmath::sin(PI * u));
    let k = 1.0 + (s - 1.0) * u;
    let spr = sprite(p, foe, &f.fs[foe], t, RP);
    let mut l = Lay::round(c, 60.0 * k, 60.0 * k);
    // over and over, as a coin that is tossed
    let turn = dmath::cos(TAU * 2.0 * u).abs();
    disc(
        &mut l,
        c,
        OVAL.0 * k,
        (OVAL.0 * turn).max(OVAL.1) * k,
        LEANS * u,
        colour(p, foe),
        &spr,
        0.0,
    );
    Some(l)
}

/// The clap at the bell: the lines round it.
pub(super) fn over(show: &Show, f: &FrameCtx<'_>, t: f64) -> Option<Lay> {
    let e = &show.ends;
    let u = t - e.count[3];
    if !(0.0..0.2).contains(&u) {
        return None;
    }
    let me = &f.fs[show.k];
    let s = super::act::scale(f.cam, me);
    let c = screen(f.cam, me.p, R + me.lift);
    let at = (c.0 + 0.97 * e.side * 40.0 * s, c.1 + 5.0 * s);
    let mut l = Lay::round(at, 100.0, 100.0);
    monkey::rays(
        &mut l,
        at,
        (36.0 + 120.0 * u) * s,
        (54.0 + 90.0 * u) * s,
        12,
        0.26,
        3.0,
        WHITE,
    );
    Some(l)
}
