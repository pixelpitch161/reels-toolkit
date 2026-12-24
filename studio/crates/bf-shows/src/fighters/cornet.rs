//! CORNET's show ([`Show`]): the comedian of an old variety stage, and its props. All four come from its Boxing moves (the
//! plunger, the cup, the bowler, the time that stops), played out as gags.
//!
//! - Ordinary, Plunger mute (straight, sticky): it goes wah, wah on its own bell with a red sink plunger, then throws it on
//!   a cord. THWOCK: it sticks to the enemy's glass for a bar, until a tug at the cord: POP. The first time it pumps, as one
//!   does at a blocked sink, and out comes what sat in the pipe: an octopus, which sits down on the enemy with the plunger
//!   for a hat. The next time a whole set follows it, five, one after another. And the time after that it comes handle
//!   first, turns round before it strikes, stands on the page, and the enemy ticks to and fro on its handle, a metronome.
//! - LV2, WA-WA (shield): every ball of its side puts up a striped umbrella: open, shut, open. One is left over, and it
//!   holds it out to the enemy, crook first. How kind. FWUMP: up goes the enemy, hanging on it; the wind turns it inside
//!   out, and down it comes, the enemy sitting in it. It looks out over the edge. Nothing. SNAP: it shuts.
//! - LV3, DERBY HAT (trap): it tips its bowler politely and flicks it over the page, down over the enemy's eyes. More hats
//!   follow, a boater, a fez, a cowboy's, a party cone, until it sways under a whole tower. A bar later a circus mallet
//!   folds hats and ball flat: BONK.
//! - LOW, STOP-TIME (freeze): it clicks a pocket watch. The page goes grey, a clock's face lies round the enemy; its double
//!   strolls round and hangs four cream pies in the air, at the four quarters. Click: the clock runs again. The enemy
//!   ends as a cake with a cherry on it, and sits out its next turn.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, bump, cos, curve, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, HIGH, Hit, INK, LOW, MID, On, P3, Place, Pose, Shot, Show, Strike, Tool, WHITE, Wear, Worn,
    hex, jolt, land, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(plunger_mute).hit(Hit {
        star: 1.45,
        ..Hit::FULL
    }),
    lv2: Act::new(wa_wa).marks(left_lying).hit(FWUMP),
    lv3: Act::new(derby_hat).marks(flat_hat).hit(Hit { dust: 1.6, ..Hit::FULL }),
    low: Act::new(stop_time).marks(crumbs).hit(Hit::NONE),
    wears: Some(worn),
};

/// The umbrella's: it opens, and that is all the star there is.
const FWUMP: Hit = Hit {
    star: 0.0,
    dust: 0.4,
    ..Hit::FULL
};

const RUBBER: Col = hex(0xe03a3f);
const RUBBER_HI: Col = hex(0xff7f78);
const RUBBER_LO: Col = hex(0x7c1220);
const WOOD: Col = hex(0xd59a55);
const WOOD_LO: Col = hex(0x8a5528);
const CORD: Col = hex(0xf4e7c8);
const FELT: Col = hex(0x40354f);
const FELT_HI: Col = hex(0x7b6a92);
const ROSE: Col = hex(0xff7f9c);
const CREAM: Col = hex(0xfffaf2);
const PINK: Col = hex(0xffc4cf);
const CRUST: Col = hex(0xe09a3c);
const CHERRY: Col = hex(0xd9152f);
const TIN: Col = hex(0xb9c4d6);
const IVORY: Col = hex(0xfdf4dc);
/// What the paper's colour turns to while the time stands still.
const GREY: Col = hex(0x7d9be6);

// ---- The plunger

/// How long the plunger is from its cup's mouth to where it turns over in the air, and to its handle's end.
const HUB: f64 = 1.05;
const LONG: f64 = 2.95;

/// A sink plunger, its cup's mouth at `at` and pointing at `way`, `k` its size; `flat` how far its rubber is pressed (1
/// flat, below 0 pulled long), its handle's end bent `nod` to one side.
fn plunger(fx: &mut Fx, at: P3, way: f64, k: f64, flat: f64, nod: f64) {
    let (x, y) = (1.0 - 0.52 * flat, 1.0 + 0.24 * flat.max(-0.6));
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    let neck = -x;
    let stick = smooth(
        &[
            (neck + 0.2, 0.0),
            (neck - 0.25, 0.04 * nod),
            (neck - 1.1, 0.42 * nod),
            (neck - 1.95, 1.05 * nod),
        ],
        4,
    );
    t.taper(&stick, 0.17 * k, 0.2 * k, WOOD);
    t.dot(stick[stick.len() - 1], 0.25 * k, WOOD);
    let side = |s: f64| {
        [
            (0.02, 0.98),
            (-0.16, 1.0),
            (-0.3, 0.88),
            (-0.52, 0.74),
            (-0.76, 0.5),
            (-0.9, 0.3),
            (-1.12, 0.26),
        ]
        .map(|(a, b)| (a * x, s * b * y))
    };
    let mut cup = side(1.0).to_vec();
    cup.extend(side(-1.0).into_iter().rev());
    t.slab(&cup, RUBBER);
    // its rolled lip, the dark inside of it, the light on the rubber
    t.oval((0.0, 0.0), 0.17, 1.04 * y, RUBBER_HI);
    if flat < 0.3 {
        t.oval((0.05, 0.0), 0.1, 0.84 * y, RUBBER_LO).flat();
    }
    t.taper(
        &[(-0.3 * x, 0.56 * y), (-0.62 * x, 0.36 * y)],
        0.09 * k,
        0.05 * k,
        mix(RUBBER_HI, WHITE, 0.6),
    )
    .flat();
    fx.tool(t);
}

/// Where the end of the plunger's handle is, its cup's mouth at `at`.
fn grip(at: P, way: f64, k: f64, nod: f64) -> P {
    let up_ = if cos(way) >= 0.0 { -1.0 } else { 1.0 };
    off(at, way, -LONG * k, up_ * 1.05 * nod * k)
}

/// What comes of a plunger: another thing each time.
#[derive(Clone, Copy, PartialEq)]
enum Trick {
    /// It does what it was made for, and out comes the tenant of the pipe, which holds on to the enemy.
    Octopus,
    /// It has brought the whole set: five of them, all round, and the enemy rolls on their handles.
    Urchin,
    /// The enemy lands on the end of its handle, and has to keep its balance there.
    Perch,
}

fn trick(s: &Strike) -> Trick {
    match s.nth % 3 {
        0 => Trick::Octopus,
        1 => Trick::Urchin,
        _ => Trick::Perch,
    }
}

/// How big it is thrown.
fn big(s: &Strike) -> f64 {
    match trick(s) {
        Trick::Octopus => 1.35,
        Trick::Urchin => 0.78,
        Trick::Perch => 1.2,
    }
}

/// When a plunger that comes handle first nudges its enemy, of its way through the air: on the beat before the one.
const BOOP: f64 = 0.5;

/// Whether this turn's plunger comes handle first and has to turn round.
fn wrong_way(s: &Strike) -> bool {
    trick(s) == Trick::Perch
}

/// How many beats before it lands it leaves.
fn leaves(s: &Strike) -> f64 {
    if wrong_way(s) { 2.0 } else { 1.25 }
}

fn plunger_mute(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    mute(fx, s, shot, -4.0);
    thrown(fx, s, shot);
}

/// The wind-up: the plunger goes on its own bell, on the beat shut and on the eighth open: wah, wah. Then it is drawn back.
fn mute(fx: &mut Fx, s: &Strike, shot: &Shot, from: f64) {
    let gone = shot.age + leaves(s) * s.beat;
    let in_ = pop(s.on(from, from + 0.3));
    if gone < 0.0 && in_ > 0.05 {
        let b = s.b;
        let wahs = [from + 0.5, if wrong_way(s) { from + 1.0 } else { from + 1.5 }];
        let open = (wahs.iter())
            .map(|&w| eo(seg(b, w, w + 0.16)) * (1.0 - ei(seg(b, w + 0.22, w + 0.5))))
            .fold(0.0, f64::max);
        let shut = [from, wahs[0] + 0.5, wahs[1] + 0.5]
            .map(|w| fade(s.since(w), 0.2))
            .into_iter()
            .fold(0.0, f64::max);
        // it leans back with it before it lets fly, trembling
        let back = eio(seg(gone, -0.55 * s.beat, -0.1));
        let lean = -0.42 * back;
        let tremble = 0.04 * back * sin(s.t * 70.0);
        let d = lerp(0.98, 1.7, open) + 0.5 * (1.0 - in_) + lean;
        let mouth = off(s.me, s.way, d, tremble);
        for w in wahs {
            let u = s.since(w) / (0.8 * s.beat);
            fx.blast(up(polar(s.me, s.way, 1.0), MID + 0.1), s.way, 3.4, 0.85, ROSE, u, 3);
        }
        plunger(
            fx,
            up(mouth, MID + 0.5),
            s.way + PI + 0.16 * open * sin(s.t * 26.0),
            big(s) * in_,
            0.75 * shut + 0.35 * back - 0.25 * open,
            0.3 * open * sin(s.t * 26.0),
        );
        fx.pose(
            s.who,
            Pose {
                off: off((0.0, 0.0), s.way, lean, tremble),
                size: 1.0 + 0.10 * open,
                squash: -0.16 * shut - 0.1 * back,
                way: s.way,
                ..Pose::REST
            },
        );
    } else if gone >= 0.0 {
        // it goes after its throw, and back
        let swing = fade(gone, 0.4);
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), s.way, 0.4 * swing),
                squash: 0.16 * swing,
                way: s.way,
                ..Pose::REST
            },
        );
    }
}

/// The plunger in the air, on what it strikes, and home again on its cord.
fn thrown(fx: &mut Fx, s: &Strike, shot: &Shot) {
    let long = leaves(s) * s.beat;
    let v = seg(shot.age, -long, 0.0);
    if v <= 0.0 {
        return;
    }
    let (touch, end) = shot.at(1.0);
    if shot.age < 0.0 {
        let (mouth, way, h) = if wrong_way(s) {
            // handle first: it nudges the enemy with its stick, and nothing happens. It looks to both sides, turns
            // round, and goes again
            let from = HUB * big(s);
            let stop = (shot.len - (LONG - HUB) * big(s)).max(from);
            let come = ei(seg(v, 0.0, BOOP));
            let go = ei(seg(v, 0.86, 1.0));
            let bounce = 0.55 * eo(seg(v, BOOP, BOOP + 0.12));
            let on = lerp(lerp(from, stop, come) - bounce, shot.len - HUB * big(s), go);
            let (p, a) = shot.at(on / shot.len.max(0.1));
            let look = 0.55 * sin(TAU * seg(v, 0.5, 0.68)) * bump(seg(v, 0.48, 0.70));
            let turned = pop(seg(v, 0.68, 0.84));
            let way = a + PI * (1.0 - turned) + look;
            if let Some(b) = s.blows.first() {
                let nudge = ring(shot.age + long * (1.0 - BOOP), 4.0, 0.4);
                fx.pose(
                    b.ball,
                    Pose {
                        off: polar((0.0, 0.0), a, 0.24 * nudge),
                        roll: 16.0 * nudge,
                        ..Pose::REST
                    },
                );
            }
            (
                polar(p, way, HUB * big(s)),
                way,
                MID + 1.0 + 1.0 * bump(seg(v, 0.5, 0.95)),
            )
        } else {
            // end over end, to arrive cup first
            let (p, a) = shot.at(lerp(v, v * v, 0.3));
            let way = a + 3.0 * PI * (1.0 - v);
            let hub = off(p, a, lerp(1.0, -1.0, v) * HUB * big(s), 0.0);
            (polar(hub, way, HUB * big(s)), way, MID + 0.6 + 2.4 * bump(v))
        };
        cord(fx, s, shot, grip(mouth, way, big(s), 0.0), 1.0 - 0.6 * v);
        if !wrong_way(s) || v > 0.86 {
            let a = shot.at(v).1;
            fx.streaks(up(off(mouth, a, -2.2, 0.0), MID), a, 3.0, 0.9, WHITE, 0.9);
        }
        plunger(fx, up(mouth, h), way, big(s), -0.12, 0.0);
        fx.pool(mouth, 2.0, ROSE, 0.4);
        return;
    }
    let blow = s.blows.first();
    if let Some(b) = blow.filter(|b| b.popped && !b.shielded) {
        homeless(fx, s, shot, b, end);
        return;
    }
    let stays = shot.on == On::Ball && s.given.iter().any(|g| g.what == Wear::Left);
    if !stays {
        drop_off(fx, s, shot, touch, end);
        return;
    }
    match trick(s) {
        Trick::Octopus => unblocks(fx, s, shot, touch, end),
        Trick::Urchin => urchin(fx, s, shot, end),
        Trick::Perch => perch(fx, s, shot, touch, end),
    }
}

/// When the plungers of the set land, the thrown one first, and the beats on which the enemy falls from one handle on to
/// the next, there and back.
const SET: [f64; 5] = [0.0, 0.5, 0.25, 1.0, 0.75];
const FALLS: [(f64, f64); 4] = [(1.5, 1.0), (2.0, 1.0), (2.5, -1.0), (3.0, -1.0)];

/// Five plungers, all round: the enemy cannot stand any more, it is a wheel of five spokes. Clonk, clonk; and back.
fn urchin(fx: &mut Fx, s: &Strike, shot: &Shot, end: f64) {
    let Some(b) = s.blows.first() else { return };
    let home = ei(s.on(4.0, 4.42));
    if home >= 1.0 {
        return;
    }
    let turned: f64 = FALLS.iter().map(|&(at, by)| by * pop(s.on(at - 0.06, at + 0.24))).sum();
    let hop: f64 = FALLS.iter().map(|&(at, _)| bump(s.on(at - 0.06, at + 0.2))).sum();
    let side = if cos(end) >= 0.0 { 1.0 } else { -1.0 };
    let roll = side * turned * TAU / 5.0;
    let jolts = (SET[1..].iter().zip(1..)).fold((0.0, 0.0), |o, (&at, i)| {
        let a = end + TAU * f64::from(i) / 5.0;
        polar(o, a, 0.28 * ring(s.since(at), 5.0, 0.3))
    });
    let by = (side * 1.25 * turned + jolts.0, -0.4 * hop + jolts.1);
    let c = (b.at.0 + by.0, b.at.1 + by.1);
    let thuds: f64 = FALLS.iter().map(|&(at, _)| fade(s.since(at + 0.12), 0.18)).sum();
    if s.b > 0.05 && s.b < 4.4 {
        fx.pose(
            b.ball,
            Pose {
                off: (by.0 * (1.0 - home), by.1 * (1.0 - home)),
                roll: roll.to_degrees() * (1.0 - home),
                squash: -0.14 * thuds.min(1.0),
                way: 0.5 * PI,
                ..Pose::REST
            },
        );
    }
    let k = big(s);
    for (i, &lands) in SET.iter().enumerate() {
        let a = end + PI + TAU * i as f64 / 5.0 + roll;
        let age = s.since(lands);
        if age < 0.0 {
            let u = s.on(lands - 0.45, lands);
            if u > 0.0 {
                let at = polar(c, a, 1.12 + 8.0 * (1.0 - u));
                fx.streaks(up(polar(at, a, 2.6 * k), MID), a + PI, 3.0, 0.7, WHITE, 0.9);
                plunger(fx, up(at, MID + 0.5), a + PI, k, -0.12, 0.0);
            }
            continue;
        }
        if home > 0.0 {
            // POP, all of them
            let at = polar(c, a, 1.12 + 5.0 * eo(s.on(4.0, 4.42)));
            plunger(fx, up(at, MID + 0.5), a + PI + 3.0 * home, k * (1.0 - home), -0.3, 0.0);
            continue;
        }
        let nods: f64 = 0.25 * ring(s.since(s.b.floor()), 4.0, 0.4);
        let whip = 1.2 * ring(age, 6.0, 0.8) + nods + 0.5 * ring(s.since(FALLS[i.min(3)].0 + 0.12), 4.0, 0.4);
        let at = polar(c, a, 1.12);
        if i == 0 {
            cord(fx, s, shot, grip(at, a + PI, k, whip), 1.0 - eio(s.on(3.5, 3.95)));
        } else {
            fx.star(
                up(polar(c, a, 1.15), MID + 0.3),
                0.95,
                ROSE,
                age,
                s.seed + 60 + i as u64,
            );
        }
        let tug = eio(s.on(3.5, 3.95));
        plunger(
            fx,
            up(at, MID + 0.5),
            a + PI,
            k,
            0.35 + 0.65 * fade(age, 0.16) - 0.5 * tug,
            whip,
        );
    }
}

/// How far the plunger that carries the enemy leans, so that the enemy has room up there.
fn leans(s: &Strike, b: &Blow, high: f64) -> f64 {
    let room = |lean: f64| {
        let top = polar(b.at, 1.5 * PI + lean, high);
        (s.foes.iter().chain(&s.mates))
            .filter(|o| o.ball != b.ball)
            .map(|o| dist(o.at, top))
            .fold(9.0, f64::min)
    };
    [0.0, -0.5, 0.5]
        .into_iter()
        .fold((0.0, -1.0), |best, lean| {
            let r = room(lean).min(2.6);
            if r > best.1 + 0.05 { (lean, r) } else { best }
        })
        .0
}

/// THWOCK, and up it goes; the plunger slaps down on its mat, and the enemy comes down on the end of the handle: the weight of a
/// metronome. Tick, tock, on the beats, wider every time, until the cord is pulled.
fn perch(fx: &mut Fx, s: &Strike, shot: &Shot, touch: P, end: f64) {
    let Some(b) = s.blows.first() else { return };
    let k = big(s);
    let lean = leans(s, b, LONG * k + 0.4);
    let foot = (b.at.0, b.at.1 + 0.85);
    let stands = eio(s.on(0.10, 0.45));
    // (from side to side: at its widest on the beat)
    let wide = eo(s.on(0.7, 1.0)) * (0.30 + 0.16 * s.on(1.0, 3.4)) * (1.0 - eo(s.on(3.45, 3.8)));
    let sway = wide * cos(PI * s.b) + 0.02 * sin(s.t * 60.0) * s.on(3.5, 3.8);
    // (a hair to its own side: there it does not turn over)
    let side = if cos(end) >= 0.0 { -0.01 } else { 0.01 };
    let upright = 0.5 * PI + lean + side;
    let swings = |by: f64| turn(end, upright, stands) + by * stands;
    let way = swings(sway);
    let mouth = along(touch, foot, stands);
    // its handle bends as it goes over, and the ball looks where it is going
    let nod = 0.9 * wide * sin(PI * s.b) + 0.6 * ring(s.since(0.62), 3.0, 0.5);
    let end_at = grip(mouth, way, k, nod);
    let sits = off(grip(foot, upright + sway, k, nod), upright + sway + PI, 0.88, 0.0);
    let lands = eo(s.on(0.04, 0.62));
    let drops = ei(s.on(4.0, 4.3));
    let to = along(b.at, sits, lands * (1.0 - drops));
    let tilt = if cos(way) >= 0.0 { -1.0 } else { 1.0 };
    if s.b > 0.03 && s.b < 4.45 {
        fx.pose(
            b.ball,
            Pose {
                off: (to.0 - b.at.0, to.1 - b.at.1),
                lift: 2.6 * bump(s.on(0.04, 0.62)),
                roll: (sway.to_degrees() + 360.0 * tilt * lands) * (1.0 - drops),
                squash: -0.22 * fade(s.since(0.62), 0.25) - 0.3 * fade(s.since(4.3), 0.2),
                way: 0.5 * PI,
                ..Pose::REST
            },
        );
    }
    fx.dust(foot, 2.2, s.since(0.5) / 0.45, s.seed + 71);
    let pulled = ei(s.on(4.0, 4.42));
    if pulled >= 1.0 {
        return;
    }
    if pulled > 0.0 {
        let (p, a) = shot.at((1.0 - pulled) * 0.93);
        cord(fx, s, shot, p, 0.0);
        plunger(
            fx,
            up(along(foot, p, eo(pulled * 3.0)), MID + 0.6),
            a + TAU * 1.5 * pulled,
            k * (1.0 - 0.7 * pulled),
            -0.3,
            0.0,
        );
        return;
    }
    cord(fx, s, shot, end_at, 1.0 - eio(s.on(3.5, 3.95)));
    let flat = 0.35 + 0.65 * fade(s.age, 0.16) + 0.4 * fade(s.since(0.5), 0.2) + 0.35 * fade(s.since(0.62), 0.25);
    plunger(
        fx,
        up(mouth, MID - 0.2),
        way,
        k,
        flat.min(1.0),
        nod + 0.5 * ring(s.now, 6.5, 0.3),
    );
}

/// The ball's glass comes with the cup at `at` as it is pulled off by `tug`, as chewing gum does.
fn gum(fx: &mut Fx, s: &Strike, at: P, end: f64, tug: f64) {
    if tug <= 0.02 {
        return;
    }
    let glass = mix(s.blows.first().map_or(WHITE, |b| b.glass), WHITE, 0.3);
    let (long, waist) = (0.3 + 0.7 * tug, 0.74 - 0.36 * tug);
    let side = |k: f64| {
        [
            (-0.1, 0.84),
            (0.3 * long, 0.5 * (waist + 0.72)),
            (0.55 * long, waist),
            (0.9 * long, waist + 0.12),
            (long + 0.12, 0.72),
            (long + 0.34, 0.5),
            (long + 0.42, 0.0),
        ]
        .map(|(x, y)| (x, k * y))
    };
    let mut skin = smooth(&side(1.0), 4);
    skin.extend(smooth(&side(-1.0), 4).into_iter().rev());
    let mut t = Tool::new(Place::along(up(at, MID + 0.3), end));
    t.slab(&skin, glass);
    t.taper(&smooth(&side(0.5)[1..4], 4), 0.08, 0.08, WHITE).flat();
    fx.tool(t);
}

/// When it pumps, and when what sat in the pipe comes out.
const PUMPS: [f64; 1] = [0.5];
const OUT: f64 = 1.0;
const TAP: Col = hex(0x6fc3f2);

/// The enemy is blocked, it seems. Up and down, as one does; and out comes what sat in the pipe: an octopus. It climbs on top of
/// the glass, the plunger for a hat, and holds on with all it has, until the cord is pulled.
fn unblocks(fx: &mut Fx, s: &Strike, shot: &Shot, touch: P, end: f64) {
    let Some(b) = s.blows.first() else { return };
    let k = big(s);
    let knocked = jolt(b, 1.0).off;
    let press = fade(s.age, 0.16) + PUMPS.iter().map(|&p| fade(s.since(p), 0.16)).sum::<f64>();
    let rise = |to: f64| eio(s.on(to - 0.4, to - 0.18)) * (1.0 - ei(s.on(to - 0.12, to)));
    let last = eio(s.on(OUT - 0.36, OUT - 0.08));
    let out = s.since(OUT);
    for (i, &p) in PUMPS.iter().enumerate() {
        fx.splash(
            up(touch, MID + 0.6),
            Some(end + PI),
            s.since(p),
            0.42,
            7,
            6.0,
            TAP,
            s.seed ^ (31 + i as u64),
        );
    }
    if out < 0.0 {
        let tug = PUMPS.iter().map(|&p| 0.6 * rise(p)).fold(last, f64::max);
        let shake = 0.16 * last * sin(s.t * 60.0);
        let at = off(touch, end, -0.75 * tug, 0.4 * shake);
        let at = (at.0 + knocked.0, at.1 + knocked.1);
        cord(fx, s, shot, grip(at, end, k, 0.0), 1.0 - tug);
        gum(fx, s, at, end, tug);
        fx.pose(
            b.ball,
            Pose {
                off: off((0.0, 0.0), end, 0.2 * press - 0.3 * tug, 0.4 * shake),
                squash: 0.3 * tug - 0.3 * press.min(1.0),
                way: end,
                roll: 14.0 * shake,
                ..Pose::REST
            },
        );
        let whip = 1.0 * ring(s.now, 6.5, 0.4);
        plunger(fx, up(at, MID + 0.5), end, k, 0.95 * press.min(1.0) - 0.8 * tug, whip);
        return;
    }
    // PLOP
    fx.crown(up(touch, LOW + 0.3), 2.2, seg(out, 0.0, 0.4), TAP, s.seed ^ 76);
    fx.splash(up(touch, MID + 0.6), None, out, 0.7, 12, 7.0, TAP, s.seed ^ 77);
    let gone = ei(s.on(4.0, 4.45));
    if gone >= 1.0 {
        return;
    }
    if gone > 0.0 {
        fx.solid = 1.0;
        let (p, a) = shot.at((1.0 - gone) * 0.9);
        let at = along(polar(b.at, 1.5 * PI, 1.6), p, eo(gone * 2.5));
        let small = k * (1.0 - 0.7 * gone);
        cord(fx, s, shot, grip(at, a, small, 0.0), 0.0);
        octopus(fx, up(at, MID + 1.6), a, small, s.t);
        plunger(fx, up(at, MID + 1.6), a, small, -0.3, 0.0);
        arms(fx, up(at, MID + 2.0), a, small, s.t);
        return;
    }
    // from the hole it came out of up on to the enemy's head
    let climbs = eio(s.on(OUT, OUT + 0.4));
    let from = turn(0.0, end - 0.5 * PI, 1.0);
    let tug = eio(s.on(3.4, 3.9));
    let shakes = 0.30 * sin(TAU * 2.0 * s.b) * bump(s.on(2.0, 3.0));
    let pulls = if cos(end) >= 0.0 { -1.0 } else { 1.0 };
    let roll = from * (1.0 - climbs) + shakes + 0.35 * pulls * tug + 0.03 * tug * sin(s.t * 60.0);
    let squeeze = fade(s.since(1.5), 0.3) + fade(s.since(2.0), 0.3) + fade(s.since(3.0), 0.3);
    let shift = (0.35 * sin(TAU * 2.0 * s.b) * bump(s.on(2.0, 3.0)), 0.0);
    fx.pose(
        b.ball,
        Pose {
            off: (shift.0 + 0.2 * pulls * tug, 0.3 * ring(out, 3.2, 0.3)),
            squash: -0.13 * squeeze,
            way: 0.0,
            roll: roll.to_degrees() * climbs,
            ..Pose::REST
        },
    );
    let c = (b.at.0 + shift.0 + 0.2 * pulls * tug, b.at.1);
    tenant(fx, s, shot, c, roll, pop(seg(out, 0.0, 0.2)), 0.3 * tug, true);
}

/// The octopus on top of a ball at `c` (or, not `on` one, sitting on the bare mat), the plunger for a hat; `k` how much of it is
/// out, `long` how far the cord has it by the hat.
#[allow(clippy::too_many_arguments)] // where it is, and what it is up to
fn tenant(fx: &mut Fx, s: &Strike, shot: &Shot, c: P, roll: f64, k: f64, long: f64, on: bool) {
    let sway = 0.05 * sin(s.t * 6.0);
    let c = if on { polar(c, 1.5 * PI + roll, 0.12) } else { c };
    let place = Place::facing(up(c, MID + 0.6), roll).scaled(k * (1.0 - 0.3 * long), k * (1.0 + long));
    // its hat first: its cord goes up to it
    let hat = place.point((-0.42 + 6.0 * sway * 0.2, 2.18));
    let tilt = 0.5 * PI + roll + 0.42 + 2.0 * sway;
    let cap = 0.98 * k;
    cord(fx, s, shot, grip(hat, tilt, cap, 0.0), 1.0 - 3.0 * long.min(0.33));
    // the arms on the far side
    let mut t = Tool::new(Place::facing(up(c, LOW + 0.2), roll).scaled(k, k));
    if on {
        for x in [-1.0, 1.0] {
            let w = 0.10 * sin(s.t * 5.0 + x);
            t.taper(
                &smooth(
                    &[
                        (0.6 * x, 0.9),
                        (1.35 * x, 0.35),
                        (1.62 * x, -0.45),
                        (1.25 * x, -1.10),
                        (1.62 * x + w, -1.52),
                    ],
                    4,
                ),
                0.24,
                0.10,
                KRAKEN_LO,
            );
        }
        fx.tool(t);
    }
    let mut t = Tool::new(place);
    for (i, x) in [(0, -1.0), (0, 1.0), (1, -1.0), (1, 1.0)] {
        let w = 0.09 * sin(s.t * 7.0 + 2.0 * f64::from(i) + x);
        let arm = match (on, i) {
            (true, 0) => [
                (0.75 * x, 1.05),
                (1.32 * x, 0.65),
                (1.42 * x, 0.0),
                (1.08 * x, -0.50),
                (1.34 * x + w, -0.92),
            ],
            (true, _) => [
                (0.42 * x, 0.90),
                (0.80 * x, 0.66),
                (0.86 * x, 0.32),
                (0.62 * x, 0.18 + w),
                (0.44 * x, 0.34 + w),
            ],
            (false, 0) => [
                (0.70 * x, 0.95),
                (1.25 * x, 0.45),
                (1.75 * x, 0.15),
                (2.15 * x, 0.42),
                (2.05 * x + w, 0.85),
            ],
            (false, _) => [
                (0.40 * x, 0.85),
                (0.75 * x, 0.25),
                (1.15 * x, -0.12),
                (1.60 * x, -0.12),
                (1.72 * x, 0.18 + w),
            ],
        };
        let arm = smooth(&arm, 4);
        t.taper(&arm, 0.27, 0.11, KRAKEN);
        for u in [arm.len() * 2 / 5, arm.len() * 3 / 5, arm.len() * 4 / 5] {
            t.dot(arm[u], 0.075, mix(KRAKEN, WHITE, 0.6)).flat();
        }
    }
    let skull = [
        (-0.86, 0.72),
        (-1.12, 1.15),
        (-1.06, 1.75),
        (-0.62, 2.28),
        (0.0, 2.45),
        (0.62, 2.28),
        (1.06, 1.75),
        (1.12, 1.15),
        (0.86, 0.72),
    ]
    .map(|(x, y)| (x + sway * (y - 0.7), y));
    let mut head = smooth(&skull, 4);
    head.push((0.0, 0.55));
    t.slab(&head, KRAKEN);
    for (x, y, r) in [(0.70, 1.92, 0.12), (0.42, 2.12, 0.08), (0.86, 1.66, 0.07)] {
        t.dot((x + sway, y), r, mix(KRAKEN, WHITE, 0.4)).flat();
    }
    // it looks this way and that, on the beats, and up as the cord comes taut
    let look = 0.13 * sin(PI * s.b);
    let shut = bump(s.on(1.9, 2.05)) + bump(s.on(3.05, 3.2));
    for x in [-0.44, 0.44] {
        t.oval((x + sway, 1.36), 0.38, 0.38 * (1.0 - 0.85 * shut), WHITE).flat();
        if shut < 0.5 {
            t.oval((x + sway + look, 1.34 + 0.9 * long), 0.19, 0.21, INK).flat();
            t.dot((x + sway + look + 0.07, 1.43 + 0.9 * long), 0.065, WHITE).flat();
        }
    }
    t.oval((sway, 0.86), 0.13, 0.10 + 0.25 * long, KRAKEN_LO).flat();
    fx.tool(t);
    plunger(fx, up(hat, MID + 0.9), tilt, cap, 0.15 - long, 0.0);
}

/// The ball is gone, and somebody had lived in it: there it sits on the bare mat, its hat on, looks left and right, and goes home on
/// the cord.
fn homeless(fx: &mut Fx, s: &Strike, shot: &Shot, b: &Blow, end: f64) {
    if s.b < 0.45 {
        // the plunger goes on through where the glass was, turns round and drops
        let (touch, _) = shot.at(1.0);
        let u = s.on(0.0, 0.45);
        let at = along(touch, (b.at.0, b.at.1 - 1.4), eo(u));
        cord(fx, s, shot, grip(at, turn(end, 0.5 * PI, u), big(s), 0.0), 1.0);
        plunger(
            fx,
            up(at, MID + 0.6 + 2.0 * bump(u)),
            turn(end, 0.5 * PI, u),
            lerp(big(s), 0.98, u),
            0.4 * fade(s.age, 0.2),
            0.0,
        );
        return;
    }
    let gone = ei(s.on(2.6, 3.3));
    if gone >= 1.0 {
        return;
    }
    let sits = (b.at.0, b.at.1 + 1.0);
    if gone > 0.0 {
        let (p, a) = shot.at((1.0 - gone) * 0.9);
        let at = along(polar(sits, 1.5 * PI, 1.4), p, eo(gone * 2.5));
        let small = 1.0 - 0.7 * gone;
        cord(fx, s, shot, grip(at, a, small, 0.0), 0.0);
        octopus(fx, up(at, MID + 1.6), a, small, s.t);
        plunger(fx, up(at, MID + 1.6), a, small, -0.3, 0.0);
        arms(fx, up(at, MID + 2.0), a, small, s.t);
        return;
    }
    let tug = eio(s.on(2.2, 2.55));
    tenant(fx, s, shot, sits, 0.0, 1.1 * pop(s.on(0.45, 0.75)), 0.3 * tug, false);
}

const KRAKEN: Col = hex(0xa566e8);
const KRAKEN_LO: Col = hex(0x6e38b4);

/// A small octopus on a plunger's cup, its mouth at `at` and pointing at `way`: its head and its eyes, which look back at the
/// home it had.
fn octopus(fx: &mut Fx, at: P3, way: f64, k: f64, t: f64) {
    let mut o = Tool::new(Place::along(at, way).scaled(k, k));
    let sway = 0.1 * sin(t * 7.0);
    let head = |y: f64| {
        [
            (0.0, 0.62),
            (0.42, 0.6),
            (0.8, 0.86),
            (1.25, 0.94),
            (1.68, 0.62),
            (1.84, 0.0),
        ]
        .map(|(x, w)| (x, y * w + sway * x))
    };
    // (one arm it can spare: goodbye)
    let bye = 0.4 * sin(t * 16.0);
    let arm = smooth(
        &[
            (0.7, -0.5),
            (0.95, -1.05),
            (1.35, -1.4 - 0.4 * bye),
            (1.95, -1.45 - bye),
        ],
        4,
    );
    o.taper(&arm, 0.18 * k, 0.07 * k, KRAKEN);
    let mut skull = smooth(&head(1.0), 5);
    skull.extend(smooth(&head(-1.0), 5).into_iter().rev());
    o.slab(&skull, KRAKEN);
    for (x, y, r) in [(1.5, 0.34, 0.1), (1.62, 0.04, 0.07), (1.44, -0.4, 0.08)] {
        o.dot((x, y + sway * x), r * k, mix(KRAKEN, WHITE, 0.35)).flat();
    }
    for y in [0.36, -0.36] {
        o.oval((0.74, y + 0.74 * sway), 0.31, 0.3, WHITE).flat();
        o.oval((0.86, y * 0.94 + 0.8 * sway), 0.16, 0.16, INK).flat();
        o.dot((0.92, y * 0.94 + 0.09 + 0.8 * sway), 0.055 * k, WHITE).flat();
    }
    o.oval((0.3, 0.3 * sway), 0.1, 0.13, KRAKEN_LO).flat();
    fx.tool(o);
}

/// Its arms, round the rubber and over it.
fn arms(fx: &mut Fx, at: P3, way: f64, k: f64, t: f64) {
    let mut o = Tool::new(Place::along(at, way).scaled(k, k));
    for (n, side) in [(0, 1.0), (1, 1.0), (2, 1.0), (0, -1.0), (1, -1.0), (2, -1.0)] {
        let i = f64::from(n);
        let w = 0.07 * sin(t * 11.0 + 2.1 * i + side);
        let arm = smooth(
            &[
                (0.34, side * (0.16 + 0.2 * i)),
                (0.16 - 0.04 * i, side * (0.26 + 0.38 * i)),
                (-0.12 - 0.02 * i, side * (0.25 + 0.38 * i)),
                (-0.34 + 0.04 * i, side * (0.2 + 0.42 * i) + w),
                (-0.5 + 0.1 * i, side * (0.34 + 0.48 * i) + 1.6 * w),
            ],
            4,
        );
        o.taper(&arm, 0.17 * k, 0.06 * k, KRAKEN);
        for u in [arm.len() / 3, arm.len() / 2, 2 * arm.len() / 3] {
            o.dot(arm[u], 0.055 * k, mix(KRAKEN, WHITE, 0.55)).flat();
        }
    }
    fx.tool(o);
}

/// It could not stick (a dome, a note, a ball that burst, the bare page): it falls off and is reeled in over the page.
fn drop_off(fx: &mut Fx, s: &Strike, shot: &Shot, touch: P, end: f64) {
    let fall = seg(shot.age, 0.18, 0.5);
    let reel = eio(s.on(1.2, 2.9));
    if reel >= 1.0 {
        return;
    }
    let side = if rnd(s.seed, 5) > 0.5 { 1.0 } else { -1.0 };
    let lies = off(touch, end, -0.9 * eo(fall), 0.7 * side * fall);
    let (p, a) = shot.at((1.0 - reel) * 0.95);
    let at = if reel > 0.0 {
        along(lies, p, eo(reel * 4.0))
    } else {
        lies
    };
    let way = lerp(end, a, reel) + side * 0.7 * fall * (1.0 - reel) + 0.25 * sin(reel * 40.0) * bump(reel);
    let h = lerp(MID + 0.5, 0.5, fall) + 1.6 * bump(fall) + 0.35 * bump((reel * 5.0).fract()) * seg(reel, 0.0, 0.1);
    let flat = 0.9 * fade(shot.age, 0.2);
    let whip = 0.8 * ring(s.now, 6.5, 0.8);
    let k = big(s) * (1.0 - 0.6 * ei(seg(reel, 0.8, 1.0)));
    cord(
        fx,
        s,
        shot,
        grip(at, way, k, whip),
        (1.0 - reel) * (1.0 - s.on(0.8, 1.2)),
    );
    plunger(fx, up(at, h), way, k, flat, whip);
}

/// The cord from the shooter to the plunger's handle at `to`, hanging by `slack`: taut at 0.
fn cord(fx: &mut Fx, s: &Strike, shot: &Shot, to: P, slack: f64) {
    let from = polar(s.me, shot.at(0.0).1, 0.95);
    let (l, a) = (dist(from, to), bf_picture::page::strike::geom::angle(from, to));
    let n = (l / 0.45).ceil().clamp(4.0, 40.0) as u32;
    let wild = slack * (0.12 * l).min(0.9);
    let pts: Vec<(P, f64)> = (0..=n)
        .map(|i| {
            let u = f64::from(i) / f64::from(n);
            let bend = bump(u) * wild * (0.75 * sin(u * 7.0 + 0.8) + 0.45 * sin(u * 13.0 + 6.0 * s.t * slack));
            (off(from, a, l * u, bend), 0.085)
        })
        .collect();
    fx.pipe(LOW, &pts, CORD, 0.0);
}

// ---- WA-WA: an umbrella for everybody, and one too many

/// How long an umbrella's shaft is from its crook to where its cloth is fastened, and how long its ribs are.
const SHAFT: f64 = 2.55;
const RIB: f64 = 2.45;
/// Inside out.
const FLOP: f64 = 1.6;
const STRAP: Col = hex(0xffd34d);
const INSIDE: Col = hex(0xc9476c);

/// A striped umbrella: `at` its crook's hook, upright and turned by `roll`, `k` its size. `open` is how far its ribs are out: 0
/// shut, 1 open, [`FLOP`] inside out (then its far side lies at the height `back`, for what sits in it).
fn umbrella(fx: &mut Fx, at: P3, roll: f64, k: f64, open: f64, back: f64) {
    if k < 0.04 {
        return;
    }
    let place = Place::facing(at, roll).scaled(k, k);
    let (o, v) = (open.clamp(0.0, 1.0), seg(open, 1.0, FLOP));
    let ribs = lerp(lerp(0.17, 1.28, o), 2.28 + 0.4 * (open - FLOP).max(0.0), v);
    let (wide, drop) = (RIB * sin(ribs), RIB * cos(ribs));
    let round = 0.13 * wide * lerp(1.0, -1.0, v);
    // a rib's end, `j` of six across the side that is seen, and the way the cloth runs to it
    let tip = |j: f64, near: f64| -> P {
        let a = -PI / 2.0 + j * PI / 6.0;
        (wide * sin(a), SHAFT - drop - near * round.abs() * cos(a))
    };
    let rib = |j: f64, near: f64| -> Vec<P> {
        let end = tip(j, near);
        let dome = (end.0 * lerp(0.6, 0.86, o), lerp(SHAFT - 0.5 * drop, SHAFT + 0.12, o));
        let cup = (end.0 * 0.98, SHAFT + 0.12 * (end.1 - SHAFT));
        curve((0.0, SHAFT), along(dome, cup, v), end, 7)
    };
    let panel = |j: u32, near: f64| -> Vec<P> {
        let (a, b) = (f64::from(j), f64::from(j) + 1.0);
        let mut pts = rib(a, near);
        let (p, q) = (tip(a, near), tip(b, near));
        let sag = along(along(p, q, 0.5), (0.0, SHAFT), lerp(0.03, 0.17, o));
        pts.extend(curve(p, sag, q, 4).into_iter().skip(1));
        pts.extend(rib(b, near).into_iter().rev().skip(1));
        pts
    };
    if v > 0.0 {
        let mut far = Tool::new(Place::facing((at.0, at.1, back), roll).scaled(k, k));
        for j in 0..6 {
            far.slab(
                &panel(j, -1.0),
                if j % 2 == 0 { INSIDE } else { mix(INSIDE, CREAM, 0.55) },
            );
        }
        fx.tool(far);
    }
    let mut t = Tool::new(place);
    let crook = smooth(
        &[
            (0.0, 1.0),
            (0.0, 0.42),
            (0.1, 0.1),
            (0.4, -0.02),
            (0.68, 0.14),
            (0.72, 0.42),
        ],
        3,
    );
    t.rod((0.0, 0.8), (0.0, SHAFT + 0.1), 0.085 * k, TIN).metal();
    t.taper(&crook, 0.15 * k, 0.16 * k, WOOD);
    if v < 0.5 {
        t.taper(&[(0.0, SHAFT), (0.0, SHAFT + 0.42)], 0.1 * k, 0.07 * k, WOOD);
    }
    for j in 0..6 {
        t.slab(&panel(j, 1.0), if j % 2 == 0 { ROSE } else { CREAM });
    }
    for j in 0..=6 {
        t.dot(tip(f64::from(j), 1.0), 0.1 * k, STRAP);
    }
    if open < 0.12 {
        t.bar(-0.36, SHAFT - 1.75, 0.36, SHAFT - 1.45, STRAP);
    }
    fx.tool(t);
}

/// When all of them open: wa, shut, wa.
const WAS: [f64; 2] = [-4.0, -3.0];

/// How far the umbrellas of its side are open, `b` beats from the one.
fn wa(b: f64) -> f64 {
    pop(seg(b, WAS[0], WAS[0] + 0.22)) * (1.0 - ei(seg(b, -3.68, -3.5))) + pop(seg(b, WAS[1], WAS[1] + 0.22))
}

/// Where the one over a ball of its side stands: the hook of its crook from the ball's middle, how it leans, how big it is.
const KEPT: f64 = 0.76;
fn shelter(c: P, dir: f64) -> (P, f64) {
    ((c.0 - 0.2 * dir, c.1 + 0.15), 0.6 * dir)
}

/// How big the one too many is.
const GIFT: f64 = 1.25;
/// When it is over whom it was given to, and how far its hook is then from the middle of the ball that sits in it.
const CUP: f64 = SHAFT * GIFT + 1.45;

fn wa_wa(fx: &mut Fx, s: &Strike) {
    let d = s.dir();
    let open = wa(s.b);
    for (j, g) in s.given.iter().filter(|g| g.what == Wear::Shield).enumerate() {
        if g.age >= 0.0 {
            continue;
        }
        let from = -4.12 + 0.06 * (j % 4) as f64;
        let (hook, lean) = shelter(g.at, d);
        let grown = pop(s.on(from, from + 0.2));
        let kick = ring(s.since(WAS[0]), 4.0, 0.3) + ring(s.since(WAS[1]), 4.0, 0.3);
        umbrella(fx, up(hook, MID + 0.6), lean + 0.1 * kick, KEPT * grown, open, LOW);
        fx.pose(
            g.ball,
            Pose {
                squash: -0.16 * fade(s.since(-3.5), 0.2)
                    + 0.12 * (fade(s.since(WAS[0]), 0.25) + fade(s.since(WAS[1]), 0.25)),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        // the sound comes off its cloth
        for b in WAS {
            let u = s.since(b) / 0.4;
            if (0.0..1.0).contains(&u) {
                let a = -PI / 2.0 + lean;
                let from = polar(g.at, a, 1.5);
                for r in [1.4, 2.1] {
                    fx.arc3(
                        up(from, MID + 0.3),
                        r * (0.7 + 0.8 * eo(u)),
                        a - 0.6,
                        a + 0.6,
                        0.2 * (1.0 - 0.6 * u),
                        CREAM,
                        1.4 * (1.0 - u),
                    );
                }
            }
        }
    }
    let Some(shot) = s.shots.first() else { return };
    let (touch, end) = shot.at(1.0);
    let blow = s.blows.first();
    let c = blow.map_or(off(touch, end, 1.0, 0.0), |b| b.at);
    if s.b < -2.35 {
        return;
    }
    // one is left over. It is held out over the lane, shut, crook first: how kind
    let hangs = |ball: P| (ball.0 - 0.36 * GIFT, ball.1 - 1.02);
    if s.age < 0.0 {
        let out = eio(s.on(-2.3, -1.2));
        let (p, a) = shot.at(lerp(0.02, 1.0, out));
        let nod = 0.13 * bump(s.on(-1.7, -1.45)) + 0.13 * bump(s.on(-1.45, -1.2));
        let swings = eio(s.on(-0.5, -0.06));
        let hook = along(off(p, a, 0.25 * out - 0.3, 0.0), hangs(c), swings);
        let roll = turn(a - PI / 2.0, 0.0, swings) + nod;
        let k = GIFT * pop(s.on(-2.35, -2.05));
        umbrella(fx, up(hook, MID + 0.7), roll, k, 0.7 * ei(seg(s.age, -0.08, 0.0)), LOW);
        let gives = eo(s.on(-2.35, -1.9)) * (1.0 - eio(s.on(-0.5, 0.0)));
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), s.way, 0.4 * gives),
                ..Pose::REST
            },
        );
        if let Some(b) = blow {
            // it takes hold of it, and looks forward to it
            let takes = eo(s.on(-1.0, -0.8)) * (1.0 - swings);
            let glad = s.on(-0.9, -0.7) * (1.0 - s.on(-0.3, -0.1));
            fx.pose(
                b.ball,
                Pose {
                    off: off((0.0, 0.0), a, -0.42 * takes, -0.25 * bump(s.on(-1.0, -0.8))),
                    roll: 11.0 * glad * sin(TAU * 2.0 * s.b),
                    ..Pose::REST
                },
            );
        }
        return;
    }
    // FWUMP: with its whole spring; and up it goes, with whom it was given to, like the seed of a dandelion
    let bare = alone(s);
    let hung = blow.is_some_and(|b| !b.popped && !b.shielded);
    let up_ = eo(s.on(0.0, 0.5)) * (1.0 - ei(s.on(0.66, 1.0)));
    let sways = sin(TAU * 0.9 * s.b) * bump(s.on(0.0, 1.0));
    // (it hangs a little below its place: so all of the umbrella is in the picture)
    let ball = (c.0 + 0.5 * sways, c.1 + 1.0 * up_);
    if s.b < 1.0 {
        let flops = s.on(0.56, 0.66);
        let falls = eio(s.on(0.62, 0.94));
        let spring = pop(seg(s.now, 0.0, 0.12));
        let rest = (c.0, c.1 + CUP);
        let hook = along(hangs(ball), rest, falls);
        umbrella(
            fx,
            up(hook, MID + 0.7 + 3.4 * up_),
            0.28 * sways * (1.0 - falls),
            GIFT,
            0.85 + 0.15 * spring + (FLOP - 1.0) * pop(flops),
            if falls > 0.6 { LOW + 0.2 } else { MID + 0.4 },
        );
        if let Some(b) = blow.filter(|_| hung) {
            fx.pose(
                b.ball,
                Pose {
                    off: (ball.0 - c.0, ball.1 - c.1 - 0.9 * bump(s.on(0.6, 1.0))),
                    lift: 3.4 * up_ + 0.6 * bump(s.on(0.6, 1.0)),
                    roll: 26.0 * sways + 200.0 * s.on(0.62, 1.0) * d,
                    squash: 0.14 * bump(s.on(0.02, 0.3)),
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        }
        // what its cloth threw off: the wet of an old rain
        fx.splash(
            up((ball.0, ball.1 - 2.8), MID + 3.0),
            None,
            s.now,
            0.6,
            12,
            9.0,
            hex(0xbfe4ff),
            s.seed,
        );
        return;
    }
    if bare.is_none() {
        if s.b < 4.0 {
            cup(fx, c, s.b, s.beat, s.t);
        }
        if let Some(b) = blow {
            sits(fx, b.ball, s.b, s.beat);
        }
        return;
    }
    // nobody in it: it stands on the bare mat, inside out, and shuts on nothing
    let snap = 2.0;
    let shut = eo(s.on(snap - 0.04, snap + 0.05));
    let topples = ei(s.on(snap + 0.75, snap + 1.2));
    let goes = 1.0 - ei(s.on(3.7, 4.2));
    let wob = ring(s.since(1.0), 4.0, 0.4) + 0.8 * ring(s.since(snap), 6.0, 0.4);
    let foot = (c.0, c.1 + lerp(CUP, 2.0, shut));
    umbrella(
        fx,
        up(foot, MID + 0.5),
        0.12 * wob - 1.45 * d * topples,
        GIFT * goes,
        FLOP * (1.0 - shut) + 0.08 * ring(s.since(1.0), 6.0, 0.4),
        LOW + 0.2,
    );
    fx.dust((foot.0, foot.1), 1.1, seg(s.since(1.0), 0.0, 0.4), s.seed + 2);
    if topples >= 1.0 {
        fx.dust(
            (foot.0 - 2.4 * d, foot.1),
            1.4,
            seg(s.since(snap + 1.2), 0.0, 0.4),
            s.seed + 3,
        );
    }
}

/// From where on nobody is in it: whom it was for is gone, or a dome let nothing of it in.
fn alone(s: &Strike) -> Option<f64> {
    if !s.given.iter().any(|g| g.what == Wear::Left) {
        return Some(0.0);
    }
    (s.blows.iter())
        .find(|b| b.popped && s.given.iter().any(|g| g.what == Wear::Left && g.ball == b.ball))
        .filter(|b| 0.5 * b.slot as f64 <= s.b)
        .map(|b| 0.5 * b.slot as f64)
}

/// The umbrella inside out round the ball at `c` that sits in it, `b` beats after the one.
fn cup(fx: &mut Fx, c: P, b: f64, beat: f64, t: f64) {
    let since = (b - 1.0) * beat;
    let bonk = ring(since, 5.5, 0.45);
    // (shortly before it goes its ribs tremble)
    let soon = seg(b, 3.3, 3.9);
    umbrella(
        fx,
        up((c.0, c.1 + CUP), MID + 0.6),
        0.08 * bonk + 0.03 * soon * sin(60.0 * t),
        GIFT,
        FLOP + 0.16 * bonk - 0.12 * soon,
        LOW + 0.2,
    );
}

/// What the ball in it does: it lands on its seat; looks out over the edge, to one side, to the other; nothing. It sinks back.
fn sits(fx: &mut Fx, ball: usize, b: f64, beat: f64) {
    let since = (b - 1.0) * beat;
    let bonk = fade(since, 0.18);
    let peeps = eio(seg(b, 1.9, 2.1)) * (1.0 - eio(seg(b, 2.9, 3.1)));
    let looks = seg(b, 2.1, 2.2) - 2.0 * eio(seg(b, 2.4, 2.55)) + seg(b, 2.8, 2.9);
    let sighs = bump(seg(b, 3.0, 3.6));
    fx.pose(
        ball,
        Pose {
            off: (0.16 * looks * peeps, 0.22 * bonk - 0.42 * peeps + 0.12 * sighs),
            squash: -0.2 * bonk - 0.1 * sighs,
            way: PI / 2.0,
            roll: 17.0 * looks * peeps,
            ..Pose::REST
        },
    );
}

/// The umbrella shut with somebody in it: a striped parcel, tied at the top, its crook below; whoever is in it at `c`.
fn parcel(fx: &mut Fx, c: P, h: f64, roll: f64, k: f64, kicks: f64) {
    let mut t = Tool::new(Place::facing(up(c, h), roll).scaled(k, k));
    let crook = smooth(
        &[
            (0.0, -2.2),
            (0.0, -2.8),
            (0.1, -3.12),
            (0.4, -3.24),
            (0.68, -3.08),
            (0.72, -2.8),
        ],
        3,
    );
    t.rod((0.0, -1.3), (0.0, -2.5), 0.1 * k, TIN).metal();
    t.taper(&crook, 0.17 * k, 0.18 * k, WOOD);
    // its outline from the foot to the frill, half as wide as it is there
    let half = smooth(
        &[
            (0.12, -1.6),
            (0.62, -1.2),
            (1.22 + 0.16 * kicks, -0.4),
            (1.28 - 0.1 * kicks, 0.35),
            (0.82, 1.05),
            (0.36, 1.42),
            (0.62, 1.8),
            (0.98, 2.3),
        ],
        3,
    );
    for j in 0..6 {
        let (a, b) = (f64::from(j) / 3.0 - 1.0, f64::from(j + 1) / 3.0 - 1.0);
        // (round, not flat: its stripes are narrower at its sides)
        let (a, b) = (sin(a * PI / 2.0), sin(b * PI / 2.0));
        let mut pts: Vec<P> = half.iter().map(|p| (a * p.0, p.1)).collect();
        pts.push((0.5 * (a + b) * 0.98, 2.02));
        pts.extend(half.iter().rev().map(|p| (b * p.0, p.1)));
        t.slab(&pts, if j % 2 == 0 { ROSE } else { CREAM });
    }
    for j in 0..=6 {
        let a = sin((f64::from(j) / 3.0 - 1.0) * PI / 2.0);
        t.dot((0.98 * a, 2.32), 0.11 * k, STRAP);
    }
    t.bar(-0.52, 1.26, 0.52, 1.6, STRAP);
    fx.tool(t);
}

/// The umbrella over a ball of its side for as long as it shelters it; what strikes it turns it inside out and takes it away.
fn worn_umbrella(fx: &mut Fx, w: &Worn) {
    let d = if w.side == 0 { 1.0 } else { -1.0 };
    let (hook, lean) = shelter(w.at, d);
    let Some(gone) = w.ended else {
        let since = (w.b - w.b.floor()) * w.beat;
        umbrella(
            fx,
            up(hook, MID + 0.6),
            lean + 0.05 * sin(2.2 * w.t + w.ball as f64),
            KEPT,
            1.0 - 0.07 * bump(seg(since, 0.0, 0.25)),
            LOW,
        );
        return;
    };
    let way = w.blow.unwrap_or(if d > 0.0 { PI } else { 0.0 });
    let fly = eo(seg(gone, 0.1, 1.1));
    let left = 1.0 - ei(seg(gone, 0.95, 1.2));
    let side = if cos(way) >= 0.0 { 1.0 } else { -1.0 };
    let at = (
        hook.0 + 4.6 * fly * cos(way),
        hook.1 + 4.6 * fly * sin(way) - 2.4 * bump(0.8 * fly) + 0.6 * fly,
    );
    umbrella(
        fx,
        up(at, MID + 0.8 + 2.6 * bump(fly)),
        lean + side * 1.6 * PI * fly,
        KEPT * left,
        1.0 + (FLOP - 1.0) * pop(seg(gone, 0.0, 0.1)),
        MID + 0.5,
    );
    fx.splash(up(w.at, MID), Some(way), gone, 0.6, 7, 7.0, hex(0xbfe4ff), w.seed);
}

/// The one too many, when its charge goes off: SNAP, shut, with whom it was given to in it; it hops about, and lets go.
fn worn_cup(fx: &mut Fx, w: &Worn) {
    let Some(gone) = w.ended else {
        if w.b >= 4.0 {
            cup(fx, w.at, 3.9, w.beat, w.t);
        }
        return;
    };
    if w.b - gone / w.beat < 3.7 {
        // (it popped before: its turn has the rest)
        return;
    }
    let c = w.at;
    let frees = seg(gone, 0.66, 0.74);
    if frees < 1.0 {
        let n = (gone / 0.2).floor();
        let hop = if gone < 0.16 { 0.0 } else { bump((gone / 0.2).fract()) };
        let lean = if n as i64 % 2 == 0 { 0.2 } else { -0.2 };
        let snap = 1.0 + 0.16 * ring(gone, 7.0, 0.2);
        let at = (c.0 + 0.3 * lean * hop, c.1 - 0.75 * hop);
        parcel(
            fx,
            at,
            MID + 0.6 + 0.8 * hop,
            lean * hop + 0.12 * ring(gone, 6.0, 0.3),
            1.12 * snap * (1.0 + 0.25 * frees),
            sin(24.0 * gone),
        );
        fx.pose(
            w.ball,
            Pose {
                off: (at.0 - c.0, at.1 - c.1),
                lift: 0.6 * hop,
                size: 0.92,
                ..Pose::REST
            },
        );
        if gone < 0.3 {
            for a in [-2.5, -2.0, -1.1, -0.6, 0.4, 2.7] {
                let r = 1.9 + 3.0 * gone;
                let (p, q) = (polar(c, a, r), polar(c, a, r + 0.9 - 2.4 * gone));
                fx.band(MID + 0.4, vec![(p, 0.1), (q, 0.06)], WHITE, 0.0, true, 1.0);
            }
        }
        return;
    }
    // it springs open again, and is off
    let fly = seg(gone, 0.7, 1.2);
    let left = 1.0 - ei(seg(gone, 1.02, 1.2));
    let side = if c.0 > 0.5 * w.page.0 { -1.0 } else { 1.0 };
    umbrella(
        fx,
        up(
            (c.0 + side * 3.6 * fly, c.1 + 1.4 - 3.8 * eo(fly)),
            MID + 1.0 + 4.0 * fly,
        ),
        side * 2.6 * fly,
        GIFT * left,
        pop(seg(gone, 0.66, 0.8)),
        LOW,
    );
    fx.pose(
        w.ball,
        Pose {
            lift: 1.4 * bump(seg(gone, 0.7, 1.0)),
            roll: 360.0 * eio(seg(gone, 0.7, 1.0)),
            ..Pose::REST
        },
    );
}

/// What stays of it: the one too many, left lying open beside whom it was for, seen from above.
fn left_lying(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    let a = s.on(6.4, 6.9);
    let c = (b.at.0 - 2.7, b.at.1 + 1.5);
    if a <= 0.0 || !fx.seen(c, 2.0) {
        return;
    }
    let tip = |i: u32, r: f64| polar(c, 0.35 + f64::from(i) * TAU / 8.0, r);
    let mut pen = fx.paper();
    let rim = |r: f64| -> Vec<P> {
        (0..8)
            .flat_map(|i| [tip(i, r), along(along(tip(i, r), tip(i + 1, r), 0.5), c, 0.1)])
            .collect()
    };
    pen.poly(
        &rim(1.52).iter().map(|p| (p.0 + 0.16, p.1 + 0.22)).collect::<Vec<_>>(),
        hex(0x3a2030),
        0.4 * a,
    )
    .poly(&rim(1.55), INK, a);
    for i in 0..8 {
        let r = 1.42;
        let mid = along(along(tip(i, r), tip(i + 1, r), 0.5), c, 0.1);
        pen.poly(
            &[c, tip(i, r), mid, tip(i + 1, r)],
            if i % 2 == 0 { ROSE } else { CREAM },
            a,
        );
        pen.line(c, tip(i, r), 0.06, INK, 0.8 * a);
    }
    pen.disc(c, 0.16, INK, a).disc(c, 0.09, STRAP, a);
}

// ---- DERBY HAT: a bowler over the eyes, and a bar later a mallet

/// How big the bowler is on the enemy, and how far over the ball's middle its brim sits there.
const WIDE: f64 = 1.16;
const SEAT: f64 = 0.52;

/// A bowler hat, the middle of its brim at `at`, turned by `roll`, `k` its size, `tall` its crown's height (1 whole), its
/// ribbon's bow turned `round` to where it is seen.
fn bowler(fx: &mut Fx, at: P3, roll: f64, k: f64, tall: f64, round: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    let brim = smooth(
        &[
            (-1.55, 0.3),
            (-1.42, 0.06),
            (-0.9, -0.1),
            (0.0, -0.18),
            (0.9, -0.1),
            (1.42, 0.06),
            (1.55, 0.3),
        ],
        4,
    );
    let half = [
        (0.95, -0.06),
        (1.0, 0.3),
        (0.96, 0.66),
        (0.8, 1.0),
        (0.5, 1.24),
        (0.0, 1.32),
    ];
    let mut crown: Vec<P> = half.iter().map(|p| (p.0, p.1 * tall)).collect();
    crown.extend(half.iter().rev().skip(1).map(|p| (-p.0, p.1 * tall)));
    t.slab(&smooth(&crown, 3), FELT);
    // the ribbon with its bow, the light on the felt
    let band = |y: f64| (y * tall.max(0.55), 0.985);
    let ((y0, w), (y1, _)) = (band(0.06), band(0.44));
    t.slab(
        &[
            (-w, y0),
            (-0.5, y0 - 0.1),
            (0.5, y0 - 0.1),
            (w, y0),
            (w, y1),
            (0.5, y1 - 0.08),
            (-0.5, y1 - 0.08),
            (-w, y1),
        ],
        ROSE,
    );
    let (bx, near) = (0.86 * sin(round), cos(round));
    if near > 0.0 {
        let y = 0.5 * (y0 + y1) - 0.06;
        let n = 0.45 + 0.55 * near;
        t.slab(
            &[(bx, y), (bx - 0.36 * n, y + 0.3), (bx - 0.36 * n, y - 0.24)],
            mix(ROSE, WHITE, 0.45),
        );
        t.slab(
            &[(bx, y), (bx + 0.36 * n, y + 0.3), (bx + 0.36 * n, y - 0.24)],
            mix(ROSE, WHITE, 0.45),
        );
        t.dot((bx, y), 0.13 * k, ROSE);
    }
    if tall > 0.7 {
        t.taper(
            &smooth(&[(-0.72, 0.66), (-0.56, 0.94), (-0.24, 1.12)], 3),
            0.09 * k,
            0.05 * k,
            FELT_HI,
        )
        .flat();
    }
    t.taper(&brim, 0.17 * k, 0.17 * k, FELT);
    t.taper(&brim[3..13], 0.05 * k, 0.04 * k, FELT_HI).flat();
    fx.tool(t);
}

/// The other hats, and when each comes down on the ones before it: a boater, a fez, a cowboy's, a party hat; how high the brim of
/// each sits over the ball's middle, and their colours as they lie flat.
const MORE: [(f64, f64); 4] = [(1.0, 1.66), (1.5, 2.14), (2.0, 2.78), (2.5, 3.36)];
const STRAW: Col = hex(0xffedb0);
const STETSON: Col = hex(0xe8b068);
const PARTY: Col = hex(0x52d6e4);
const SUN: Col = hex(0xffd84a);

/// One of them, the middle of its brim at `at`, turned by `roll`, `k` its size, `flat` how far it is pressed.
fn another(fx: &mut Fx, at: P3, roll: f64, k: f64, flat: f64, which: usize) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k * (1.0 - flat)));
    match which {
        0 => {
            t.bar(-0.80, 0.0, 0.80, 0.62, STRAW);
            t.bar(-0.81, 0.10, 0.81, 0.34, RUBBER);
            t.oval((0.0, 0.62), 0.80, 0.12, mix(STRAW, WHITE, 0.5));
            t.oval((0.0, 0.0), 1.46, 0.19, STRAW);
        }
        1 => {
            t.slab(&[(-0.70, -0.06), (0.70, -0.06), (0.50, 0.86), (-0.50, 0.86)], RUBBER);
            t.oval((0.0, 0.86), 0.50, 0.11, RUBBER_HI);
            t.taper(
                &smooth(&[(0.0, 0.92), (0.44, 0.90), (0.72, 0.62), (0.74, 0.34)], 3),
                0.06 * k,
                0.06 * k,
                SUN,
            );
            t.taper(&[(0.74, 0.36), (0.76, 0.06)], 0.10 * k, 0.17 * k, SUN);
        }
        2 => {
            let crown = [
                (-0.76, 0.0),
                (-0.74, 0.52),
                (-0.48, 0.94),
                (0.0, 0.74),
                (0.48, 0.94),
                (0.74, 0.52),
                (0.76, 0.0),
            ];
            t.slab(&smooth(&crown, 3), STETSON);
            t.bar(-0.77, 0.04, 0.77, 0.24, WOOD_LO);
            let brim = [(-1.56, 0.44), (-1.22, 0.06), (0.0, -0.08), (1.22, 0.06), (1.56, 0.44)];
            t.taper(&smooth(&brim, 4), 0.17 * k, 0.17 * k, STETSON);
        }
        _ => {
            t.slab(&[(-0.66, 0.0), (0.66, 0.0), (0.0, 1.44)], PARTY);
            t.slab(&[(-0.55, 0.24), (0.42, 0.52), (0.31, 0.76), (-0.44, 0.48)], SUN)
                .flat();
            t.slab(&[(-0.29, 0.80), (0.22, 0.96), (0.11, 1.20), (-0.18, 1.06)], ROSE)
                .flat();
            for i in 0..5 {
                t.dot((-0.6 + 0.3 * f64::from(i), 0.0), 0.17 * k, WHITE);
            }
            t.dot((0.0, 1.46), 0.24 * k, WHITE);
        }
    }
    t.shrink(1.0);
    fx.tool(t);
}

/// How far the tower of hats bends to one side at its top, in balls: to where nobody stands.
fn bends(c: P, balls: &[P]) -> f64 {
    let room = |by: f64| {
        (balls.iter())
            .flat_map(|b| [2.4, 3.4, 4.4].map(|y| dist(*b, (c.0 + by * (y / 4.4) * (y / 4.4), c.1 - y))))
            .fold(9.0, f64::min)
    };
    [0.25, -1.5, 1.5]
        .into_iter()
        .fold((0.25, -1.0), |best, by| {
            let r = room(by).min(2.5);
            if r > best.1 + 0.05 { (by, r) } else { best }
        })
        .0
}

fn derby_hat(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let brow = |c: P| (c.0, c.1 - SEAT);
    let (touch, end) = shot.at(1.0);
    let on_ball = matches!(shot.on, On::Ball | On::Dome);
    let to = if on_ball { off(touch, end, 1.0, 0.0) } else { touch };
    let long = 1.5 * s.beat;
    let v = seg(shot.age, -long, 0.0);
    if v <= 0.0 {
        // it drops on its own head, is tipped with a bow, and taken off
        let u = s.on(-4.0, -3.6);
        let since = s.since(-3.6);
        let tip = bump(s.on(-3.0, -2.2));
        let off_ = eio(s.on(-2.0, -1.55));
        let me = brow(s.me);
        let at = (
            me.0 + s.dir() * (0.55 * tip - 0.5 * off_),
            me.1 - 2.0 * (1.0 - ei(u)) - 0.95 * tip - 0.5 * off_,
        );
        let roll = s.dir() * (0.55 * tip - 0.6 * off_) + 0.10 * ring(since, 4.0, 0.5);
        let h = MID + 0.7 + HIGH * (1.0 - ei(u));
        bowler(
            fx,
            up(at, h),
            roll,
            1.0,
            1.0 - 0.22 * fade(since, 0.16),
            0.4 * s.dir() + 7.0 * off_,
        );
        fx.dust(s.me, 1.4, seg(since, 0.0, 0.4), s.seed);
        fx.pose(
            s.who,
            Pose {
                off: (-0.2 * s.dir() * off_, 0.14 * fade(since, 0.16)),
                squash: -0.2 * fade(since, 0.16) - 0.10 * tip,
                way: PI / 2.0,
                roll: s.dir() * (16.0 * tip - 14.0 * off_),
                ..Pose::REST
            },
        );
        return;
    }
    if shot.age < 0.0 {
        // spinning flat, on a bow over the page; over the enemy's head it stops for a moment, and drops
        let fly = eio(seg(v, 0.0, 0.8));
        let from = (s.me.0 - 0.5 * s.dir(), s.me.1 - SEAT - 0.5);
        let over = (to.0, to.1 - 2.7);
        let mid = along(from, over, 0.5);
        let path = curve(from, (mid.0, mid.1 - 2.6), over, 24);
        let i = (fly * 24.0).min(23.999);
        let p = along(path[i as usize], path[i as usize + 1], i.fract());
        let fall = ei(seg(v, 0.82, 1.0));
        let at = (p.0, lerp(p.1, to.1 - if on_ball { SEAT } else { 0.0 }, fall));
        let spin = 26.0 * v * (1.0 - 0.3 * v);
        let tail: Vec<P> = path[..=i as usize].iter().rev().take(9).rev().copied().collect();
        if fall <= 0.0 {
            fx.trail(MID, &tail, 1.1, ROSE, 0.6);
        }
        bowler(
            fx,
            up(at, MID + 0.8 + 3.0 * bump(v) + 1.2 * (1.0 - fall) * v),
            -0.3 * s.dir() * bump(fly) + 0.1 * sin(spin),
            lerp(1.0, WIDE, v),
            1.0,
            spin,
        );
        if on_ball {
            fx.paper().oval(to, 1.9 * v, 1.9 * v, 0.0, INK, 0.16 * v);
        }
        return;
    }
    fx.pose(
        s.who,
        Pose {
            squash: 0.1 * fade(shot.age, 0.3),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let stays = s.given.iter().any(|g| g.what == Wear::Left);
    if stays {
        // (what is worn draws it from now on)
        return;
    }
    if s.blows.iter().any(|b| b.popped && b.slot == 0) {
        nobody_home(fx, s, to);
        return;
    }
    // nobody under it: it bounces once, and lies there rocking on its brim
    let age = shot.age;
    let side = if rnd(s.seed, 6) > 0.5 { 1.0 } else { -1.0 };
    let fly = seg(age, 0.05, 0.6);
    let far = if on_ball { 2.7 } else { 0.9 };
    let at = off(
        (to.0, to.1 - if on_ball { SEAT } else { 0.0 }),
        end,
        far * eo(fly) * 0.5,
        side * far * fly,
    );
    let rock = ring(age - 0.6, 2.4, 1.4);
    bowler(
        fx,
        up(at, 0.6 + 3.2 * bump(fly) + 1.4 * (1.0 - fly)),
        side * TAU * fly + 0.35 * rock,
        WIDE,
        1.0 - 0.2 * fade(age, 0.14),
        0.6,
    );
    fx.dust(at, 1.4, seg(age, 0.6, 1.0), s.seed + 4);
}

/// Whom it was put on is gone: the hat drops on the bare mat; the mallet has not heard of it, comes at once, and folds it. Then
/// it bends over what it hit, to one side and to the other: nobody.
fn nobody_home(fx: &mut Fx, s: &Strike, c: P) {
    const BONK: f64 = 1.5;
    let falls = ei(seg(s.now, 0.05, 0.3));
    let bounce = 0.6 * bump(seg(s.now, 0.3, 0.52));
    let hit = s.since(BONK);
    let lies = 1.0 - ei(s.on(3.5, 4.0));
    let mat = (c.0, c.1 + lerp(-SEAT, 0.62, falls) - bounce);
    if hit < 0.0 {
        bowler(
            fx,
            up(mat, MID + 0.6 * (1.0 - falls) + bounce),
            0.2 * ring(s.now - 0.5, 3.0, 0.5),
            WIDE,
            1.0 - 0.2 * fade(s.now - 0.3, 0.14),
            0.5,
        );
        fx.dust((c.0, c.1 + 0.6), 1.7, seg(s.now, 0.3, 0.7), s.seed + 4);
    } else {
        let spring = ring(hit - 0.05, 3.4, 0.5);
        folded(
            fx,
            up((c.0, c.1 + 0.62), MID),
            0.0,
            WIDE,
            0.12 + 0.4 * spring.max(0.0),
            lies,
        );
        fx.shock(c, 4.2, seg(hit, 0.0, 0.4), CREAM);
        fx.star(up((c.0, c.1 - 0.1), LOW - 0.2), 2.7, hex(0xffb03a), hit, s.seed);
        fx.dust((c.0, c.1 + 0.6), 2.2, seg(hit, 0.0, 0.5), s.seed + 5);
    }
    let stands: Vec<P> = s.foes.iter().map(|f| f.at).collect();
    let side = free_side(c, &stands);
    // (it looks)
    let looks = eo(s.on(1.7, 1.9)) * (0.42 + 0.22 * sin(TAU * 1.6 * (s.b - 1.7)) * (1.0 - s.on(2.5, 2.7)));
    let in_ = pop(s.on(0.55, 0.9)) * (1.0 - ei(s.on(2.6, 3.0)));
    let back = 0.35 * eo(s.on(1.0, 1.2));
    swung(fx, (c.0, c.1 + 0.95), side, in_, back, ei(s.on(1.3, BONK)), looks);
}

/// The mallet, its handle's end at `at` and pointing at `an`, its head `LEVER` away.
const LEVER: f64 = 3.0;
/// Its head: pale wood, for one must see it on a page as bright as this.
const PALE: Col = hex(0xfbe3b4);

fn mallet(fx: &mut Fx, at: P3, an: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, an).scaled(k, k));
    t.rod((0.0, 0.0), (LEVER, 0.0), 0.2 * k, WOOD_LO);
    t.bar(LEVER - 0.86, -1.18, LEVER + 0.86, 1.18, PALE);
    for y in [-0.78, 0.78] {
        t.bar(LEVER - 0.9, y - 0.17, LEVER + 0.9, y + 0.17, ROSE);
    }
    for (x, w) in [(-0.4, 0.05), (0.1, 0.04), (0.5, 0.05)] {
        t.bar(LEVER + x - w, -0.55, LEVER + x + w, 0.5, WOOD_LO).flat();
    }
    fx.tool(t);
}

/// The mallet swung at what lies at `c`, from its left or, where somebody stands there, from its right (`side` -1 or 1): `in_` of
/// it there, drawn `back` beyond its first raise, `swing` of the way down (1 as it strikes), and lifted again by `leaves`.
fn swung(fx: &mut Fx, c: P, side: f64, in_: f64, back: f64, swing: f64, leaves: f64) {
    if in_ < 0.02 {
        return;
    }
    let hinge = (c.0 + 3.0 * side, c.1 + 0.95);
    let head = (c.0 + 0.1 * side, c.1 - 1.5);
    let (a0, k) = (
        bf_picture::page::strike::geom::angle(hinge, head),
        dist(hinge, head) / LEVER,
    );
    let an = a0 + side * (lerp(1.0 + back, 0.0, swing) + 0.75 * leaves);
    let h = MID + 1.0 + 2.6 * (1.0 - swing) + 2.0 * leaves;
    mallet(fx, up(hinge, h), an, k * in_);
    if swing > 0.0 && leaves < 0.5 {
        for (r, w) in [(k * (LEVER + 0.5), 0.42), (k * (LEVER - 0.5), 0.3)] {
            let far = an + side * lerp(0.3, 1.1, swing);
            fx.blade(
                up(hinge, MID + 0.6),
                r,
                far,
                an + side * 0.05,
                w,
                WHITE,
                0.95 * (1.0 - 2.0 * leaves),
            );
        }
    }
}

/// The side it is swung from: where nobody stands beside `c`, the left one first.
fn free_side(c: P, balls: &[P]) -> f64 {
    let taken = |side: f64| {
        (balls.iter()).any(|b| {
            let (x, y) = ((b.0 - c.0) * side, b.1 - c.1);
            (1.2..5.4).contains(&x) && (-4.6..2.2).contains(&y)
        })
    };
    if taken(-1.0) && !taken(1.0) { 1.0 } else { -1.0 }
}

/// The bowler on its enemy: too big, down over the eyes, and somebody is in there. That is not all: another hat comes down on that,
/// and another, a whole tower. Then the mallet.
fn worn_hat(fx: &mut Fx, w: &Worn) {
    let c = w.at;
    let side = free_side(c, &w.balls);
    let Some(gone) = w.ended else {
        let plops: f64 = MORE.iter().map(|&(at, _)| fade((w.b - at) * w.beat, 0.16)).sum();
        let pressed = ei(seg(w.b, 3.86, 4.0));
        let clap = fade(w.age, 0.16);
        let since = (w.b - w.b.floor()) * w.beat;
        // it hops on every beat, the hat a little later than who wears it
        let calm = seg(w.b, 0.6, 1.0) * (1.0 - seg(w.b, 3.4, 3.8));
        let (hop, late) = (
            0.42 * calm * bump(seg(since, 0.0, 0.22)),
            0.52 * calm * bump(seg(since, 0.05, 0.32)),
        );
        let peek = 0.22 * bump(seg(w.b, 2.4, 3.3));
        bowler(
            fx,
            up((c.0, c.1 - SEAT - late - peek + 0.24 * clap + 0.16 * plops), MID + 0.8),
            0.06 * sin(w.t * 5.0) * calm + 0.16 * ring(w.age, 3.0, 0.8),
            WIDE,
            1.0 - 0.3 * clap + 0.06 * ring(w.age, 6.0, 0.5) - 0.16 * plops,
            0.5,
        );
        // the tower sways, the more the higher it is
        let high = seg(w.b, 1.0, 2.7);
        let bend = bends(c, &w.balls) + 0.45 * high * sin(PI * w.b);
        for (i, &(at, y)) in MORE.iter().enumerate() {
            let falls = ei(seg(w.b, at - 0.4, at));
            if falls <= 0.0 {
                continue;
            }
            let since_it = (w.b - at) * w.beat;
            // (it gives under every one that comes down on it)
            let later: f64 = MORE[i + 1..].iter().map(|&(b, _)| fade((w.b - b) * w.beat, 0.16)).sum();
            let y = lerp(y, SEAT + 0.35 + 0.10 * i as f64, pressed) - 0.10 * later - 0.14 * plops + late;
            let u = y / 4.4;
            let p = (c.0 + bend * u * u, c.1 - y - 5.5 * (1.0 - falls));
            another(
                fx,
                up(p, MID + 0.9 + 0.1 * i as f64 + 2.0 * (1.0 - falls)),
                0.9 * bend * u * 0.45 + 0.8 * (1.0 - falls) + 0.10 * ring(since_it, 4.0, 0.5),
                1.0,
                (0.35 * fade(since_it, 0.14)).max(0.55 * pressed),
                i,
            );
        }
        fx.pose(
            w.ball,
            Pose {
                off: (0.0, -hop),
                lift: hop,
                squash: -0.12 * fade(since - 0.22, 0.12) * calm - 0.16 * plops.min(1.0),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        // the mallet comes up behind it, a little back on every eighth, and holds its breath
        let in_ = pop(seg(w.b, 2.5, 2.9));
        let back = 0.3 * eo(seg(w.b, 3.0, 3.2)) + 0.35 * eo(seg(w.b, 3.5, 3.7));
        swung(fx, c, side, in_, back, ei(seg(w.b, 3.8, 4.0)), 0.0);
        return;
    };
    // BONK: both flat, the hat in folds like an accordion; it springs up, jumps off and lies there
    let press = 1.0 - eo(seg(gone, 0.06, 0.2));
    let spring = ring(gone - 0.08, 3.6, 0.6);
    let up_ = seg(gone, 0.3, 0.86);
    let lies = 1.0 - ei(seg(gone, 1.05, 1.2));
    fx.pose(
        w.ball,
        Pose {
            off: (0.0, 0.34 * press),
            squash: -0.42 * press + 0.24 * spring,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    let at = (
        c.0 - 2.6 * eo(up_),
        c.1 - SEAT + 0.42 * press - 0.4 * spring.max(0.0) - 2.2 * bump(up_) + 1.5 * up_,
    );
    folded(
        fx,
        up(at, MID + 0.8 - 1.6 * up_ + 2.4 * bump(up_)),
        -0.35 * up_ - 0.2 * ring(gone - 0.86, 3.0, 0.4),
        WIDE,
        0.25 + 0.75 * (1.0 - press) + 0.4 * spring * (1.0 - up_),
        lies,
    );
    // (and what is left of the others: four pancakes on top, that fly off one by one)
    for (i, col) in [STRAW, RUBBER, STETSON, PARTY].into_iter().enumerate() {
        if w.b < MORE[i].0 {
            continue;
        }
        let n = i as f64;
        let off_ = seg(gone, 0.24 + 0.05 * n, 0.95);
        let way = [-0.7, 0.5, -0.25, 0.9][i];
        let p = (
            at.0 * (1.0 - off_) + (c.0 + 4.2 * way) * off_,
            (c.1 - 0.75 - 0.24 * n + 0.42 * press) * (1.0 - off_) + (c.1 + 1.3) * off_ - 3.4 * bump(off_),
        );
        let mut t = Tool::new(
            Place::facing(up(p, MID + 1.0 + 0.1 * n + 2.0 * bump(off_)), 7.0 * way * off_).scaled(
                (1.0 - ei(seg(gone, 0.85, 1.15))).max(0.01),
                (1.0 - ei(seg(gone, 0.85, 1.15))).max(0.01),
            ),
        );
        t.oval((0.0, 0.0), 1.45, 0.20, col);
        t.oval((0.0, 0.07), 0.80, 0.11, mix(col, WHITE, 0.4)).flat();
        fx.tool(t);
    }
    let leave = seg(gone, 0.22, 0.6);
    swung(fx, c, side, 1.0 - ei(seg(gone, 0.4, 0.62)), 0.0, 1.0, eo(leave));
    fx.star(up((c.0, c.1 - 0.6), LOW), 3.0, hex(0xffb03a), gone, w.seed);
    // the stars it sees
    for i in 0..5 {
        let u = seg(gone, 0.1, 1.15);
        if u > 0.0 && u < 1.0 {
            let a = f64::from(i) * TAU / 5.0 + 5.0 * gone;
            let p = (c.0 + 1.5 * cos(a), c.1 - 1.2 + 0.45 * sin(a));
            star5(
                fx,
                up(p, MID + if sin(a) > 0.0 { 1.0 } else { 0.1 }),
                0.36 * bump(0.12 + 0.88 * u).sqrt(),
                a,
            );
        }
    }
}

/// A little five-pointed star.
fn star5(fx: &mut Fx, at: P3, r: f64, roll: f64) {
    let pts: Vec<P> = (0..10)
        .map(|i| {
            let k = if i % 2 == 0 { 1.0 } else { 0.48 };
            polar((0.0, 0.0), f64::from(i) * TAU / 10.0, r * k)
        })
        .collect();
    let mut t = Tool::new(Place::facing(at, roll));
    t.slab(&pts, hex(0xffe169));
    fx.tool(t);
}

/// The bowler folded like an accordion, `open` how far it has sprung up again.
fn folded(fx: &mut Fx, at: P3, roll: f64, k: f64, open: f64, left: f64) {
    if left <= 0.02 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(k * left, k * left));
    let step = 0.1 + 0.16 * open;
    for i in 0..4 {
        let y = 0.06 + step * f64::from(i);
        let w = if i % 2 == 0 { 1.12 } else { 0.86 };
        t.slab(
            &[(-w, y), (-w + 0.16, y + step), (w - 0.16, y + step), (w, y)],
            if i == 1 {
                ROSE
            } else {
                mix(FELT, FELT_HI, if i == 2 { 0.35 } else { 0.0 })
            },
        );
    }
    let y = 0.06 + 4.0 * step;
    t.oval((0.0, y), 0.72, 0.14, FELT);
    let brim = smooth(
        &[(-1.7, 0.02), (-1.2, -0.12), (0.0, -0.16), (1.2, -0.1), (1.72, 0.12)],
        4,
    );
    t.taper(&brim, 0.17 * k * left, 0.17 * k * left, FELT);
    fx.tool(t);
}

/// What the hat leaves: trodden flat beside whom it sat on, for the rest of the match.
fn flat_hat(fx: &mut Fx, s: &Strike) {
    let Some(b) = s.blows.first() else { return };
    let a = seg(s.b, 6.0, 6.4);
    let c = (b.at.0 - 2.6, b.at.1 + 1.15);
    if a <= 0.0 || !fx.seen(c, 2.5) {
        return;
    }
    // (its brim, and on it the crown in its folds, the ribbon and its bow to the front)
    let t = -0.22;
    let at = |dy: f64| (c.0 + 0.05 * dy, c.1 + dy);
    let mut pen = fx.paper();
    pen.oval((c.0 + 0.16, c.1 + 0.24), 1.9, 0.78, t, hex(0x4a3526), 0.45 * a)
        .oval(c, 1.9, 0.78, t, INK, a)
        .oval(c, 1.8, 0.68, t, FELT, a)
        .oval(at(-0.05), 1.55, 0.5, t, FELT_HI, a)
        .oval(at(-0.02), 1.5, 0.48, t, FELT, a);
    for (i, (r, col)) in [(1.16, ROSE), (1.0, FELT), (1.1, mix(FELT, FELT_HI, 0.3)), (0.94, FELT)]
        .into_iter()
        .enumerate()
    {
        let p = at(-0.2 - 0.21 * i as f64);
        pen.oval(p, r + 0.1, 0.44, t, INK, a).oval(p, r, 0.35, t, col, a);
    }
    pen.line(at(-0.98), (c.0 + 0.5, c.1 - 0.84), 0.1, INK, a);
    let bow = (c.0 + 0.45, c.1 + 0.02);
    for side in [-1.0, 1.0] {
        let wing = |k: f64| {
            [
                bow,
                (bow.0 + side * 0.44 * k, bow.1 - 0.3 * k),
                (bow.0 + side * 0.44 * k, bow.1 + 0.2 * k),
            ]
        };
        pen.poly(&wing(1.3), INK, a).poly(&wing(1.0), mix(ROSE, WHITE, 0.45), a);
    }
    pen.disc(bow, 0.2, INK, a).disc(bow, 0.13, ROSE, a);
}

// ---- STOP-TIME: it stops the clock, hangs four pies in the air, and starts it again

/// When the watch is clicked to stop the time, and to let it go on.
const STOP: f64 = -3.5;
const GOES: f64 = -0.5;
/// Where each pie hangs: at the clock's four quarters, and when it is hung there.
const HOURS: [f64; 4] = [-PI / 2.0, 0.0, PI / 2.0, PI];
const HUNG: [f64; 4] = [-3.0, -2.5, -2.0, -1.5];
/// How far out the pies hang, and how big the clock's face is.
const HANGS: f64 = 2.15;
const FACE: f64 = 3.9;

/// Where the clock's face lies: round whom the turn hits, else where its shot ends.
fn centre(s: &Strike) -> P {
    s.blows
        .first()
        .map(|b| b.at)
        .or_else(|| {
            s.shots
                .first()
                .map(|shot| off(shot.at(1.0).0, shot.at(1.0).1, 1.0, 0.0))
        })
        .unwrap_or(s.to)
}

fn stop_time(fx: &mut Fx, s: &Strike) {
    let c = centre(s);
    let (since, on) = (s.since(STOP), s.since(GOES));
    // the grey runs out over the page from the watch, and fades as the time goes on (slowly: nothing may flash)
    let grey = seg(since, 0.0, 0.7) * (1.0 - seg(on, 0.0, 0.8));
    let watch_at = (s.me.0 + 1.15 * s.dir(), s.me.1 - 1.5);
    if grey > 0.0 {
        fx.stain()
            .disc(watch_at, 2.0 + 32.0 * seg(since, 0.0, 0.7), GREY, 0.8 * grey);
    }
    fx.dim(0.22 * grey);
    for t in [since, on] {
        fx.shock(watch_at, 5.0, seg(t, 0.0, 0.4), WHITE);
    }
    let face = pop(seg(since, 0.05, 0.4)) * (1.0 - ei(s.on(2.7, 3.5)));
    if face > 0.02 {
        clock(fx, s, c, face);
    }
    stopped(fx, s, c, since, on);
    stroll(fx, s, c);
    for i in 0..4 {
        the_pie(fx, s, c, i);
    }
    for b in s.blows.iter().filter(|b| !pied(b, c)) {
        // (a dome's answer, a note that joins in, what flew on: no pie's)
        land(fx, s, b, &Hit { star: 0.0, ..Hit::FULL });
    }
    pocket_watch(fx, s, watch_at);
}

/// Whether the blow `b` is one of the four pies': they all go for the ball in the clock's middle `c`.
fn pied(b: &Blow, c: P) -> bool {
    !b.friendly && b.slot < 4 && dist(b.at, c) < 0.7
}

/// The clock's face printed round `c`, `k` of its size, its hands standing still while the time does.
fn clock(fx: &mut Fx, s: &Strike, c: P, k: f64) {
    let r = FACE * k;
    let mut pen = fx.paper();
    pen.disc((c.0 + 0.16, c.1 + 0.24), 1.06 * r, hex(0x2b1c1c), 0.35)
        .disc(c, 1.06 * r, INK, 1.0)
        .disc(c, 1.035 * r, mix(BRASSY, INK, 0.25), 1.0)
        .disc(c, 1.0 * r, BRASSY, 1.0)
        .disc(c, 0.945 * r, INK, 1.0)
        .disc(c, 0.93 * r, IVORY, 1.0);
    for i in 0..60 {
        let a = f64::from(i) * TAU / 60.0;
        let hour = i % 5 == 0;
        if i % 15 == 0 {
            continue;
        }
        let (r0, w) = if hour { (0.76, 0.17) } else { (0.86, 0.06) };
        pen.line(
            polar(c, a, r0 * r),
            polar(c, a, 0.9 * r),
            w * k,
            if hour { INK } else { hex(0x8a7a78) },
            1.0,
        );
    }
    // the four quarters come as their pies are hung
    for (i, a) in HOURS.into_iter().enumerate() {
        let lit = pop(s.on(HUNG[i], HUNG[i] + 0.2));
        if lit > 0.05 {
            quarter(&mut pen, c, a, r, k * lit, INK);
        }
    }
    // its hands: a moment to twelve, until the time runs again; then a quarter an eighth
    let run = (s.b - GOES).max(0.0) / 0.5;
    let quarter = if run <= 0.0 {
        -0.12
    } else if run < 1.0 {
        -0.12 * (1.0 - ei(run))
    } else {
        let q = (run - 1.0).min(4.0);
        q.floor() + ei(q.fract())
    };
    let big = -PI / 2.0 + quarter * PI / 2.0;
    let small = -PI / 2.0 - 0.32 + 0.1 * quarter;
    for (a, long, w) in [(small, 0.56 * r, 0.34), (big, 0.84 * r, 0.26)] {
        let mut t = Tool::new(Place::facing(up(c, 0.35), a));
        t.slab(
            &[
                (-0.5, -0.5 * w),
                (long * 0.62, -0.42 * w),
                (long * 0.72, -1.15 * w),
                (long, 0.0),
                (long * 0.72, 1.15 * w),
                (long * 0.62, 0.42 * w),
                (-0.5, 0.5 * w),
            ],
            hex(0x3a3350),
        );
        fx.tool(t);
    }
}

/// The clock's rim.
const BRASSY: Col = hex(0xd7a13a);

/// The stroke of a full quarter on the clock round `c`, `r` big, at the angle `a`: thick, `k` of its width.
fn quarter(pen: &mut bf_picture::page::strike::Pen<'_>, c: P, a: f64, r: f64, k: f64, col: Col) {
    let at = |on: f64, across: f64| off(c, a, on * r, across * k);
    pen.poly(
        &[at(0.62, -0.2), at(0.9, -0.34), at(0.9, 0.34), at(0.62, 0.2)],
        col,
        1.0,
    );
}

/// What hangs in the air while the time stands still: the enemy in the middle of a hop, scraps of paper round it.
fn stopped(fx: &mut Fx, s: &Strike, c: P, since: f64, on: f64) {
    if since < 0.0 {
        return;
    }
    // (their own time: it runs for a moment, stands, and runs on)
    let own = since.min(0.17) + on.max(0.0);
    fx.scraps(up(c, 0.4), own, 0.9, 12, 9.0, hex(0xfaf1da), s.seed + 7);
    let hop = if on < 0.0 {
        eo(seg(since, 0.0, 0.17))
    } else {
        1.0 - ei(seg(on, 0.0, 0.2))
    };
    if let Some(b) = s.blows.first().filter(|b| b.age < 0.0) {
        fx.pose(
            b.ball,
            Pose {
                lift: 1.6 * hop,
                roll: 14.0 * hop * s.dir(),
                ..Pose::REST
            },
        );
    }
}

/// Its double strolls round the enemy with its hands behind its back, so to say, and hangs a pie at each quarter.
fn stroll(fx: &mut Fx, s: &Strike, c: P) {
    let out = HANGS + 2.35;
    let stop = |i: usize| polar(c, HOURS[i], out);
    // from its place to the first, round to the last, and home
    let legs: [(f64, f64); 5] = [
        (-3.4, -3.05),
        (-2.9, -2.55),
        (-2.4, -2.05),
        (-1.9, -1.55),
        (-1.35, -0.85),
    ];
    if s.b < legs[0].0 || s.b > legs[4].1 {
        return;
    }
    let i = legs.iter().rposition(|l| s.b >= l.0).unwrap_or(0);
    let u = eio(s.on(legs[i].0, legs[i].1));
    let p = match i {
        0 => along(s.me, stop(0), u),
        4 => along(stop(3), s.me, u),
        _ => polar(c, lerp(HOURS[i - 1], HOURS[i], u), out),
    };
    let hop = bump((2.0 * u).fract()) * if u > 0.0 && u < 1.0 { 1.0 } else { 0.0 };
    for (back, a) in [(0.10, 0.25), (0.05, 0.4)] {
        // (after-images of where it was)
        let w = eio(seg(s.b - back, legs[i].0, legs[i].1));
        let q = match i {
            0 => along(s.me, stop(0), w),
            4 => along(stop(3), s.me, w),
            _ => polar(c, lerp(HOURS[i - 1], HOURS[i], w), out),
        };
        if u < 1.0 && dist(p, q) > 0.2 {
            fx.ghost(s.side, up(q, MID + 0.6), 0.94, a);
        }
    }
    fx.ghost(s.side, up((p.0, p.1 - 0.45 * hop), MID + 0.7 + hop), 1.0, 0.92);
}

/// A cream pie in its tin, its cherry's tip at `at` and pointing at `way`, `k` its size.
fn pie(fx: &mut Fx, at: P3, way: f64, k: f64) {
    let mut t = Tool::new(Place::along(at, way).scaled(k, k));
    t.slab(&[(-1.62, -0.66), (-1.1, -1.12), (-1.1, 1.12), (-1.62, 0.66)], TIN)
        .metal();
    for y in [-1.0, -0.6, -0.2, 0.2, 0.6, 1.0] {
        t.dot((-1.02, y), 0.27 * k, CRUST);
    }
    for (x, y, r) in [
        (-0.84, -0.72, 0.36),
        (-0.84, 0.72, 0.36),
        (-0.8, 0.0, 0.46),
        (-0.56, -0.36, 0.38),
        (-0.56, 0.36, 0.38),
    ] {
        t.dot((x, y), r * k, CREAM);
    }
    t.dot((-0.4, 0.0), 0.36 * k, CREAM);
    t.taper(&[(-0.18, 0.1), (-0.06, 0.42)], 0.04 * k, 0.03 * k, hex(0x4d7a2f));
    t.dot((-0.2, 0.0), 0.21 * k, CHERRY);
    t.dot((-0.14, 0.09), 0.07 * k, WHITE).flat();
    fx.tool(t);
}

/// The pie that hangs at the quarter `i`: it pops up there, hangs still, and as the clock's hand comes round it goes.
fn the_pie(fx: &mut Fx, s: &Strike, c: P, i: usize) {
    let a = HOURS[i];
    let hung = s.since(HUNG[i]);
    if hung < 0.0 {
        return;
    }
    let slot = i as f64 / 2.0;
    let age = s.since(slot);
    let way = a + PI;
    let seed = s.seed + 11 * i as u64;
    if age < 0.0 {
        // (it draws back a little before it goes)
        let go = seg(age, -0.16, 0.0);
        let back = bump(seg(age, -0.34, -0.1)) * 0.35;
        let d = lerp(HANGS, 1.0, ei(go)) + back;
        let k = pop(seg(hung, 0.0, 0.16)) * 0.98;
        let still = s.b < GOES;
        let nod = if still {
            0.12 * ring(hung, 4.0, 0.5)
        } else {
            0.04 * sin(s.t * 60.0)
        };
        let p = polar(c, a, d);
        if go > 0.0 {
            fx.streaks(up(polar(c, a, d + 1.4), MID), way, 1.8, 0.9, WHITE, 0.9);
        }
        pie(fx, up(p, MID + 1.6 - 0.8 * go), way + nod, k);
        return;
    }
    // SPLAT
    let blow = s.blows.iter().find(|b| b.slot == i && pied(b, c));
    if let Some(b) = blow {
        let from = Blow {
            way,
            rim: polar(b.at, a, 1.0),
            ..*b
        };
        land(
            fx,
            s,
            &from,
            &Hit {
                star: 0.0,
                dust: 0.0,
                chips: 0.7,
                light: 0.6,
                ..Hit::FULL
            },
        );
    }
    let gone = !s.blows.iter().any(|b| b.landed() && !b.popped);
    let hits = if gone && blow.is_none() { 0.2 } else { 1.0 };
    let p = polar(c, a, hits);
    let u = seg(age, -0.03, 0.62);
    fx.crown(up(p, LOW + 0.1 * i as f64), 2.5, u, PINK, seed + 1);
    fx.crown(up(p, LOW + 0.1 * i as f64 + 0.05), 1.9, u, CREAM, seed + 2);
    if age > 0.012 {
        fx.splash(up(p, 1.4), Some(a), age, 0.8, 8, 8.0, CREAM, seed + 3);
        fx.chips(up(p, 1.6), Some(a), age, 0.9, 5, 6.5, CRUST, seed + 4);
    }
    // the tin sticks for a moment, slides off and rolls to rest
    let slide = seg(age, 0.28, 0.85);
    let q = polar(p, a + 0.5 * eo(slide), 0.16 + 1.9 * eo(slide));
    let mut t = Tool::new(Place::along(
        up(q, lerp(MID + 0.6, 0.4, slide) + 1.2 * bump(slide)),
        way + 2.2 * eo(slide),
    ));
    let wide = 1.12;
    t.slab(&[(-0.42, -0.66), (0.06, -wide), (0.06, wide), (-0.42, 0.66)], TIN)
        .metal();
    for y in [-0.92, -0.3, 0.35, 0.95] {
        t.dot((0.12, y), 0.22, CRUST);
    }
    for (y, r) in [(-0.6, 0.26), (0.05, 0.32), (0.66, 0.24)] {
        t.dot((0.16, y), r, CREAM);
    }
    fx.tool(t);
}

/// The pocket watch in its hand, over its shoulder on a chain: it is held up, clicked, and clicked again.
fn pocket_watch(fx: &mut Fx, s: &Strike, at: P) {
    let out = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(0.3, 0.8)));
    if out <= 0.03 {
        return;
    }
    let press = [STOP, GOES]
        .map(|b| fade(s.since(b), 0.22))
        .into_iter()
        .fold(0.0, f64::max);
    let k = out * (1.0 + 0.16 * press);
    let from = polar(s.me, -PI / 2.0 + 0.5 * s.dir(), 0.9);
    let chain: Vec<(P, f64)> = curve(from, (from.0 + 0.2 * s.dir(), at.1 - 0.6), (at.0, at.1 - 0.95 * k), 8)
        .into_iter()
        .map(|p| (p, 0.07))
        .collect();
    fx.pipe(MID + 0.8, &chain, BRASSY, 0.3);
    let mut t = Tool::new(Place::facing(up(at, MID + 1.0), 0.08 * sin(s.t * 3.0)).scaled(k, k));
    t.rod((0.0, 0.7), (0.0, 1.08 - 0.16 * press), 0.13 * k, BRASSY).metal();
    t.dot((0.0, 1.12 - 0.16 * press), 0.17 * k, hex(0xffe08a));
    t.oval((0.0, 0.0), 0.86, 0.86, BRASSY).metal();
    t.oval((0.0, 0.0), 0.68, 0.68, IVORY);
    for i in 0..4 {
        let p = polar((0.0, 0.0), f64::from(i) * PI / 2.0, 0.53);
        t.dot(p, 0.07 * k, INK).flat();
    }
    // its hand runs, but for the time that stands
    let run = if s.b < STOP {
        s.since(-4.0) * 9.0
    } else if s.b < GOES {
        (STOP + 4.0) * s.beat * 9.0
    } else {
        (STOP + 4.0) * s.beat * 9.0 + s.since(GOES) * 14.0
    };
    t.taper(
        &[(0.0, 0.0), polar((0.0, 0.0), PI / 2.0 - run, 0.5)],
        0.08 * k,
        0.05 * k,
        INK,
    )
    .flat();
    fx.tool(t);
    fx.pose(
        s.who,
        Pose {
            squash: -0.12 * press,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// The enemy as a cake: cream all round it and dripping over its glass, a cherry on top, until it has missed its turn;
/// then it shakes it all off.
fn worn_cream(fx: &mut Fx, w: &Worn) {
    let grown = 0.35 + 0.65 * eo(seg(w.age, 0.0, 1.6 * w.beat));
    let k = match w.ended {
        None => grown,
        Some(gone) => grown * (1.0 - eo(seg(gone, 0.0, 0.1))),
    };
    if let Some(gone) = w.ended {
        fx.crown(up(w.at, LOW), 2.9, seg(gone, 0.0, 0.6), CREAM, w.seed);
        fx.splash(up(w.at, 1.6), None, gone, 0.9, 14, 9.0, CREAM, w.seed + 1);
        let fly = seg(gone, 0.0, 0.75);
        if fly < 1.0 {
            let p = (w.at.0 + 2.6 * fly, w.at.1 - 1.3 - 2.2 * bump(fly) + 2.6 * fly);
            cherry(fx, up(p, MID + 2.0 * bump(fly)), 1.0 - 0.6 * ei(fly), 6.0 * fly);
        }
        let shake = ring(gone, 8.0, 0.5);
        fx.pose(
            w.ball,
            Pose {
                off: (0.22 * shake, 0.0),
                roll: 14.0 * shake,
                ..Pose::REST
            },
        );
    }
    if k <= 0.03 {
        return;
    }
    let mut back = Tool::new(Place::facing(up(w.at, MID - 0.2), 0.0));
    let mut front = Tool::new(Place::facing(up(w.at, MID + 0.5), 0.0));
    const N: u64 = 11;
    for i in 0..N {
        let a = (i as f64 + 0.3 * rnd(w.seed, i)) * TAU / N as f64;
        let r = (0.42 + 0.12 * rnd(w.seed, 20 + i)) * k;
        back.dot(
            polar((0.0, 0.0), a, 1.02 + 0.06 * rnd2(w.seed, 40 + i)),
            r,
            if i % 3 == 0 { PINK } else { CREAM },
        );
    }
    fx.tool(back);
    // the icing on its head, running down in tongues
    let drips = [
        (-1.02, 0.1),
        (-0.78, -0.18),
        (-0.52, 0.34),
        (-0.26, 0.06),
        (0.02, 0.42),
        (0.3, 0.0),
        (0.56, 0.3),
        (0.8, -0.24),
        (1.02, 0.12),
    ];
    let mut icing: Vec<P> = drips
        .iter()
        .map(|&(x, y)| (x * (0.7 + 0.3 * k), 1.0 - (1.0 - y) * k))
        .collect();
    icing.extend([(0.86, 0.72), (0.5, 1.06), (0.0, 1.2), (-0.5, 1.06), (-0.86, 0.72)]);
    icing.push(icing[0]);
    front.slab(&smooth(&icing, 3), CREAM);
    for (x, y, r) in [(-0.46, 1.0, 0.36), (0.44, 1.02, 0.36), (0.0, 1.24, 0.42)] {
        front.dot((x, y), r * k, CREAM);
    }
    front.dot((-0.62, 0.62), 0.1 * k, PINK).flat();
    front.dot((0.5, 0.56), 0.12 * k, PINK).flat();
    fx.tool(front);
    if w.ended.is_none() {
        let sits = pop(seg(w.age, 1.5 * w.beat, 1.5 * w.beat + 0.2));
        let fall = 2.6 * (1.0 - ei(seg(w.age, 1.2 * w.beat, 1.5 * w.beat)));
        if w.age > 1.2 * w.beat {
            let p = (
                w.at.0,
                w.at.1 - 1.72 - fall - 0.06 * ring(w.age - 1.5 * w.beat, 5.0, 0.5),
            );
            cherry(fx, up(p, MID + 1.0), 0.6 + 0.4 * sits, 0.0);
        }
    }
}

/// A cherry on its stem.
fn cherry(fx: &mut Fx, at: P3, k: f64, roll: f64) {
    let mut t = Tool::new(Place::facing(at, roll));
    t.taper(
        &smooth(&[(0.04 * k, 0.2 * k), (0.12 * k, 0.5 * k), (0.36 * k, 0.74 * k)], 3),
        0.06 * k,
        0.045 * k,
        hex(0x4d7a2f),
    );
    t.dot((0.0, 0.0), 0.33 * k, CHERRY);
    t.dot((-0.11 * k, 0.12 * k), 0.09 * k, WHITE).flat();
    fx.tool(t);
}

/// What the pies leave: the clock's four quarters in the paper, cream and crumbs between them.
fn crumbs(fx: &mut Fx, s: &Strike) {
    let c = centre(s);
    let a = seg(s.b, 2.9, 3.6);
    if !fx.seen(c, 4.5) {
        return;
    }
    if a > 0.0 {
        let mut pen = fx.stain();
        let col = mix(hex(0xb49c88), WHITE, 1.0 - 0.75 * a);
        for a in HOURS {
            quarter(&mut pen, c, a, FACE, 1.0, col);
        }
    }
    let mut pen = fx.paper();
    for i in 0..4u64 {
        let age = s.since(i as f64 / 2.0);
        let out = eo(seg(age, 0.1, 0.4));
        if out <= 0.0 {
            continue;
        }
        let seed = s.seed + 11 * i;
        let p = polar(c, HOURS[i as usize], 1.55);
        let shape = |k: f64| bf_picture::page::strike::blob(p, 1.0 * out * k, 1.6, seed);
        pen.poly(&shape(1.12), hex(0xb79a92), 0.8).poly(&shape(1.0), CREAM, 1.0);
        for j in 0..4 {
            let q = polar(p, TAU * rnd(seed, j), 1.1 + 0.6 * rnd(seed, 10 + j));
            pen.disc(q, 0.13, hex(0xb79a92), 0.8)
                .disc(q, 0.1, if j % 2 == 0 { CRUST } else { CREAM }, 1.0);
        }
    }
}

/// What its attacks leave on a ball.
fn worn(fx: &mut Fx, w: &Worn) {
    match (w.what, w.level) {
        (Wear::Shield, _) => worn_umbrella(fx, w),
        (Wear::Left, Some(Level::Lv2)) => worn_cup(fx, w),
        (Wear::Left, Some(Level::Lv3)) => worn_hat(fx, w),
        (Wear::Frozen, _) => worn_cream(fx, w),
        // (the plunger is drawn by its own turn, to the end of its cord)
        _ => {}
    }
}
