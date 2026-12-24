//! OCTOBASS's show ([`Show`]): its four attacks as Bar Fight's page draws them. It is three and a half metres tall, too
//! big for hands, so it is played with levers and pedals: a mad wooden machine with a hatch for everything, that always
//! goes click before it goes bang. Every attack is another lever.
//!
//! - Ordinary, Lever punch (straight, plain hit): a scissor arm opens click by click until it is right before the
//!   enemy's nose, waits, and lets go. What sits at its end takes turns: a boxing glove, and whoever it hits is a
//!   punching ball on a spring, comes back and boxes it all the way home; a feather duster, which tickles until the enemy draws breath, once,
//!   twice, and sneezes every feather off it; and a fly swatter, for the fly on the enemy's glass (which is quicker).
//! - LV2, FOOT PEDAL (freeze): a pedal bin. A long lever leg treads its pedal, the enemy bounces on the lid like a pea
//!   on a drum, goes up, comes down into the bin, and the lid claps on its head. It peeks out on every beat until its
//!   lost turn is over. Out of the bin came a fish bone, an apple core and a fly, and they stay.
//! - LV3, JACKPOT (fan): a one-armed bandit. Its own ball is thrown onto the lever's knob and pulls it down by its
//!   weight; three reels stop, one after the other, on the enemy's face; and then it pays, in coins as big as balls.
//! - LOW, BELOW HEARING (giant): a lever that opens a trapdoor under the enemy: it falls in, nothing happens for as long
//!   as one can bear it, and then the cellar goes off.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth,
};
use bf_picture::page::strike::{
    Act, BRASS, BRASS_HI, BRASS_LO, Blow, Col, Fx, HIGH, Hit, HitKind, INK, LOW, MID, On, P3, Place, Pose, SILVER,
    Show, Strike, Tool, WHITE, Wants, Wear, Worn, hex, luma, mix, thud, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(lever_punch).hit(PUNCH),
    lv2: Act::new(foot_pedal).marks(rubbish).hit(LID),
    // (the machine stands between the two sides: its reels are what one waits for, its coins what one gets)
    lv3: Act::new(jackpot)
        .marks(loose_change)
        .hit(COINS)
        .camera(Wants::Shooter((4.9, -0.9), 3.3), -4.0, 3.4),
    low: Act::new(below_hearing).marks(boarded_up).hit(CELLAR),
    wears: Some(binned),
};

/// A glove full of horsehair.
const PUNCH: Hit = Hit { dust: 0.6, ..Hit::FULL };

/// A coin as big as a ball: gold rings, and little dust.
const COINS: Hit = Hit { dust: 0.4, ..Hit::FULL }.in_col(hex(0xffe9a0));

/// A lid from above: the ball's own jolt is the bin's.
const LID: Hit = Hit {
    star: 0.8,
    jolt: 0.0,
    dust: 0.8,
    ..Hit::FULL
};

/// What comes up out of the cellar has its own fire, and the ball its own flight.
const CELLAR: Hit = Hit {
    star: 0.0,
    jolt: 0.0,
    light: 0.4,
    ..Hit::FULL
};

/// Its wood, from the deep to the light side; the petrol blue felt of its gloves (red is for danger); their cuffs.
const UMBER: Col = hex(0x64401f);
const OAK: Col = hex(0x8c5a2e);
const OAK_HI: Col = hex(0xc08a4e);
const FELT: Col = hex(0x1d7f8e);
const FELT_HI: Col = hex(0x7fd6d6);
const FELT_LO: Col = hex(0x114e5c);
const CUFF: Col = hex(0xfff0d0);
/// The dark under the page.
const PIT: Col = hex(0x140d18);
/// What burns down there, from its edge to its heart.
const FIRE: [Col; 3] = [hex(0x8a3a16), hex(0xff8a2a), hex(0xffe08a)];
const SMOKE_LO: Col = hex(0x6a5248);

// ---- Lever punch: a boxing glove on a scissor arm

/// How long the slats of the scissor arm are, and how far its crosses open at the most.
const SLAT: f64 = 1.66;
const CROSS: f64 = 1.2;

/// The value on the stairs `steps` (a beat and what it is from there on) at the beat `b`: each step is taken at once, with
/// a click.
fn stairs(b: f64, steps: &[(f64, f64)]) -> f64 {
    let mut v = steps[0].1;
    for q in steps.windows(2) {
        let u = seg(b, q[1].0, q[1].0 + 0.16);
        v = lerp(v, q[1].1, pop(u));
    }
    v
}

/// What it has on its arm this time.
#[derive(Clone, Copy, PartialEq)]
enum Head {
    /// A boxing glove.
    Glove,
    /// A feather duster.
    Duster,
    /// A fly swatter: there is a fly on your glass.
    Swatter,
}

/// The beat on which whoever is tickled sneezes.
const SNEEZE: f64 = 1.5;

/// The way home: the beats the arm clicks on, and how far out it is from there on, a share of the way to its enemy. A sneeze
/// blows it back as far as the first of `blown`, and once more it comes, as far as the second: to be seen as it is now.
fn home(head: Head, blown: Option<(f64, f64)>) -> [(f64, f64); 6] {
    match (head, blown) {
        (Head::Duster, Some((back, seen))) => [
            (0.0, 1.0),
            (SNEEZE, back),
            (2.0, seen),
            (2.8, 0.6 * back),
            (3.1, 0.3 * back),
            (3.4, 0.0),
        ],
        (Head::Glove, _) => [(0.0, 1.0), (0.5, 0.8), (2.5, 0.6), (2.8, 0.4), (3.1, 0.2), (3.4, 0.0)],
        (Head::Duster, None) => [(0.0, 1.0), (2.0, 0.8), (2.5, 0.6), (2.8, 0.4), (3.1, 0.2), (3.4, 0.0)],
        (Head::Swatter, _) => [
            (0.0, 1.0),
            (0.6, 0.84),
            (2.2, 0.62),
            (2.6, 0.42),
            (3.0, 0.2),
            (3.4, 0.0),
        ],
    }
}

/// How far the arm has come at the beat `b`: four clicks, two a beat, and home the same way.
fn reach(b: f64, head: Head, blown: Option<(f64, f64)>) -> f64 {
    if b < 0.0 {
        let clicks = stairs(b, &[(-4.0, 0.0), (-2.5, 0.24), (-2.0, 0.46), (-1.5, 0.68), (-1.0, 0.9)]);
        // right before its nose; back a little; and
        let back = 0.2 * eio(seg(b, -0.6, -0.25));
        return lerp(clicks - back, 1.0, ei(seg(b, -0.15, 0.0)));
    }
    stairs(b, &home(head, blown))
}

/// The beat on which whoever was boxed is back and boxes the glove.
const BUTTS: f64 = 1.0;
/// And the beat on which that is home, on its owner's own nose.
const OWN: f64 = 1.4;

/// How far a punching ball is over at the beat `b`: right over, back into the glove, and to and fro until it stands.
fn swings(b: f64) -> f64 {
    if b < 0.4 {
        return 2.5 * eo(seg(b, 0.0, 0.4));
    }
    if b < BUTTS {
        return lerp(2.5, -0.2, ei(seg(b, 0.4, BUTTS)));
    }
    let v = b - BUTTS;
    -0.2 * fade(v, 0.2) + 0.85 * ring(v, 1.15, 0.75)
}

/// The spring a punching ball stands on, from its mat at `from` to the ball at `to`.
fn coil(fx: &mut Fx, from: P, to: P) {
    let long = dist(from, to);
    if long < 0.3 {
        return;
    }
    let way = angle(from, to);
    let pts: Vec<P> = (0..=16)
        .map(|i| {
            let side = [0.0, 0.5, 0.0, -0.5][i % 4];
            off(from, way, long * i as f64 / 16.0, side)
        })
        .collect();
    let line: Vec<(P, f64)> = smooth(&pts, 3).into_iter().map(|p| (p, 0.12)).collect();
    fx.pipe(1.2, &line, SILVER, 0.3);
}

fn lever_punch(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, way) = shot.at(1.0);
    let far = dist(s.me, touch);
    let head = [Head::Glove, Head::Duster, Head::Swatter][s.nth % 3];
    // the hatch in its front
    let open = eio(s.on(-3.9, -3.6)) * (1.0 - eio(s.on(3.75, 3.9)));
    let shut = s.since(3.9);
    hatch(fx, s.me, way, open);
    let looks = pop(s.on(-3.5, -3.2)) * (1.0 - s.on(3.7, 3.85));
    if looks <= 0.0 {
        fx.pose(
            s.who,
            Pose {
                off: polar((0.0, 0.0), way, -0.12 * ring(shut, 6.0, 0.2) * f64::from(shut > 0.0)),
                ..Pose::REST
            },
        );
        return;
    }
    let hit = s.blows.first();
    let there = hit.is_some_and(|b| !b.popped);
    let only = |yes: bool, v: f64| if yes { v } else { 0.0 };
    // whoever is boxed turns out to be a punching ball: over it goes on its spring, back it comes, and boxes the glove
    let boxes = head == Head::Glove && there && hit.is_some_and(|b| !b.shielded);
    // there is nobody there any more: it pats the mat, left and right (and the duster dusts it)
    let pats = only(
        head != Head::Swatter && !there,
        eio(s.on(0.8, 1.0)) * (1.0 - eio(s.on(1.85, 2.0))),
    );
    // (one that nobody sneezes on goes home whole)
    let sneezed = head == Head::Duster && there;
    let short = |by: f64| (1.0 - by / (far - 2.15).max(0.5)).clamp(0.2, 1.0);
    let blown_to = sneezed.then(|| (short(2.4), short(0.55)));
    let r = if boxes && s.b >= 0.0 {
        1.0 - eo(s.on(BUTTS, OWN + 0.1))
    } else {
        reach(s.b, head, blown_to) + 0.24 * pats
    };
    let kick = 0.14 * ring(s.since(0.0), 7.0, 0.5) * f64::from(s.b >= 0.0);
    // where the front of its head is
    let tip = lerp(2.3, far + 0.15, r).max(1.2) - 1.1 * (1.0 - looks) + kick;
    let tip = tip - 0.5 * bump(s.on(-3.2, -2.8));
    let n = (far / CROSS).ceil().max(4.0) as usize;
    let end = match head {
        Head::Glove => 2.0,
        Head::Duster => 2.7,
        Head::Swatter => 2.4,
    };
    scissors(fx, s.me, way, (0.75, (tip - end).max(0.95)), n, s.since(0.0));
    let flat = fade(s.since(0.0), 0.55) * f64::from(s.b >= 0.0);
    let butted = s.since(BUTTS);
    match head {
        Head::Glove => {
            // (a pat to the left, one to the right)
            let side = 0.8 * pats * if s.b < 1.45 { 1.0 } else { -1.0 };
            let at = off(s.me, way, tip - 1.15 - 0.5 * pats * bump((2.0 * s.b).fract()), side);
            let hurt = f64::from(boxes && s.b >= BUTTS) * fade(butted, 0.3);
            glove(fx, up(at, MID + 0.8), way, 1.2, flat.max(hurt));
            if let Some(b) = hit.filter(|_| boxes) {
                fx.star(up(touch, MID + 1.4), 1.1, WHITE, butted, s.seed);
                let burst = (s.blows.iter()).any(|o| o.ball == b.ball && o.popped && o.landed());
                if !burst {
                    coil(fx, b.at, off(b.at, way, swings(s.b), 0.0));
                }
                fx.star(
                    up(polar(s.me, way, 1.0), MID + 1.4),
                    0.9,
                    WHITE,
                    s.since(OWN),
                    s.seed + 3,
                );
            } else if !there {
                for (i, b) in [1.0, 1.5].into_iter().enumerate() {
                    let q = off(touch, way, 0.8, if i == 0 { 0.8 } else { -0.8 });
                    fx.dust(q, 0.9, s.since(b) / 0.4, s.seed + i as u64);
                }
            }
        }
        Head::Duster => {
            // it dusts it, quick and light, from side to side; until the sneeze takes every feather off it
            let tickles = if there {
                s.on(0.08, 0.2) * (1.0 - s.on(SNEEZE - 0.1, SNEEZE))
            } else {
                s.on(0.2, 0.4) * (1.0 - s.on(1.7, 1.95))
            };
            let side = 0.55 * tickles * sin(TAU * 3.0 * s.b);
            let root = off(s.me, way, tip - 1.75, side);
            let at = up(root, MID + 0.8);
            let turned = way + 0.35 * tickles * cos(TAU * 3.0 * s.b);
            if sneezed && s.b >= SNEEZE {
                bald(fx, at, turned + 0.25 * ring(s.since(SNEEZE), 5.0, 0.7), s.on(2.45, 2.5));
                sneeze(fx, s, hit.map_or(touch, |b| b.at), touch, way);
            } else {
                duster(fx, at, turned, flat.max(0.45 * tickles));
            }
            down_feathers(fx, s, touch, way);
        }
        Head::Swatter => {
            // up it goes, and down on it from above
            let raised = eio(s.on(-1.0, -0.4)) * (1.0 - ei(s.on(-0.13, 0.0)));
            let lifts = eio(s.on(0.45, 0.8));
            let h = MID + 0.8 + 5.0 * raised + 1.2 * lifts;
            let root = off(s.me, way, tip - 2.2, 0.0);
            swatter(fx, up(root, h), way, flat);
            fly_on(fx, s, hit.map_or(touch, |b| b.at), way, root, h);
        }
    }
    // who has it before its nose leans back
    if let Some(b) = hit {
        let lean = eo(s.on(-0.95, -0.75)) * (1.0 - eio(s.on(-0.35, -0.1)));
        let shiver = 0.05 * sin(40.0 * s.t);
        let mut pose = Pose {
            off: polar((0.0, 0.0), way, (0.34 + shiver) * lean),
            roll: 14.0 * lean,
            ..Pose::REST
        };
        match head {
            // over, and back, and to and fro
            Head::Glove => {
                let out = if boxes { swings(s.b) } else { 0.0 };
                pose.off = off(pose.off, way, out, 0.0);
                pose.lift = 0.5 * out.abs();
                pose.roll += 24.0 * out * s.dir();
                pose.squash = -0.22 * fade(butted, 0.16) * f64::from(boxes && s.b >= BUTTS);
                pose.way = way;
            }
            // it giggles; then it draws breath, and again, bigger and bigger; and it all comes out at once; one last hiccup
            Head::Duster => {
                let laughs = s.on(0.08, 0.2) * (1.0 - s.on(0.45, 0.6));
                let shakes = sin(TAU * 4.0 * s.b);
                let blows = s.on(SNEEZE, SNEEZE + 0.07);
                let full = (0.16 * pop(s.on(0.5, 0.72)) + 0.26 * pop(s.on(1.0, 1.24))) * (1.0 - blows);
                // (back it leans to fetch the air, trembles, and forward it goes with it)
                let since = s.since(SNEEZE);
                let out = f64::from(s.b >= SNEEZE);
                let nods = -0.75 * bump(seg(since, 0.0, 0.2)) + 0.5 * ring((since - 0.2).max(0.0), 2.0, 0.6) * out;
                let shiver = 0.05 * sin(80.0 * s.t) * s.on(1.15, 1.4) * (1.0 - blows);
                pose.off = off(pose.off, way, 1.1 * full + nods, shiver);
                pose.off.0 += 0.17 * laughs * shakes;
                pose.off.1 -= 0.30 * laughs * shakes.abs();
                pose.lift = 0.6 * laughs * shakes.abs() + 1.0 * full + 1.1 * bump(s.on(3.0, 3.3));
                pose.size = 1.0 + full;
                pose.roll += 24.0 * laughs * cos(TAU * 2.0 * s.b) + 60.0 * full * s.dir()
                    - 40.0 * s.dir() * ring(since, 1.6, 0.9) * out;
                pose.squash = -0.25 * fade(since, 0.16) * out;
                pose.way = way;
            }
            Head::Swatter => {
                // it holds quite still: there is something on it
                pose.off = polar((0.0, 0.0), way, 0.0);
                pose.roll = 7.0 * sin(TAU * s.b) * f64::from(s.b > -1.2 && s.b < -0.3);
            }
        }
        fx.pose(b.ball, pose);
    }
    // each click shakes it, and the punch throws it back; as does its own glove, coming home
    let back = home(head, blown_to);
    let clicks = [-2.5, -2.0, -1.5, -1.0]
        .into_iter()
        .chain(back[2..].iter().map(|c| c.0).filter(|_| !boxes));
    let shakes: f64 = clicks.map(|b| fade(s.since(b), 0.12) * f64::from(s.b >= b)).sum();
    let blown = if sneezed && s.b >= SNEEZE {
        fade(s.since(SNEEZE), 0.6)
    } else if boxes && s.b >= OWN {
        fade(s.since(OWN), 0.6)
    } else {
        0.0
    };
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), way, -0.12 * shakes - 0.4 * flat - 0.7 * blown),
            roll: 9.0 * shakes - 30.0 * blown * s.dir(),
            ..Pose::REST
        },
    );
}

/// All that comes out of the ball at `ball` as it sneezes back along `way`: wind, spray, and every feather there was.
fn sneeze(fx: &mut Fx, s: &Strike, ball: P, touch: P, way: f64) {
    let age = s.since(SNEEZE);
    let back = way + PI;
    let mouth = polar(ball, back, 1.05);
    let u = seg(age, 0.0, 0.42);
    if u < 1.0 {
        fx.blast(up(mouth, MID + 1.4), back, 6.2, 0.62, WHITE, u, 3);
        for i in 0..3u64 {
            let a = back + 0.42 * (i as f64 - 1.0);
            fx.streaks(
                up(polar(mouth, a, 1.0 + 4.2 * eo(u)), MID + 1.5),
                a,
                2.6 * (1.0 - u),
                0.7,
                WHITE,
                0.9 * (1.0 - u),
            );
        }
    }
    fx.splash(
        up(mouth, MID + 1.0),
        Some(back),
        age,
        0.6,
        16,
        11.0,
        hex(0xc8ecff),
        s.seed + 70,
    );
    for i in 0..6u64 {
        let v = seg(age, 0.02 * i as f64, 0.36 + 0.02 * i as f64);
        let a = back + 0.5 * rnd2(s.seed, 71 + i);
        let p = polar(mouth, a, 0.4 + (1.6 + 2.6 * rnd(s.seed, 81 + i)) * eo(v));
        fx.puff(up(p, MID + 1.0), 0.7 + 0.5 * v, hex(0xfdf6ea), v, s.seed + 90 + i);
    }
    // the feathers: out with the wind, round and round, and down
    let gone = 1.0 - ei(s.on(3.5, 4.1));
    let from = polar(touch, back, 0.8);
    for i in 0..12u64 {
        let r = |n: u64| rnd(s.seed, 100 + 10 * i + n);
        let v = seg(age, 0.0, 0.9 + 0.5 * r(0));
        // (to both sides, so that one sees what they have left behind)
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let a = back + side * (0.55 + 0.85 * r(1));
        let far = (2.4 + 2.8 * r(2)) * eo(v);
        let p = polar(from, a, far);
        let sway = 0.5 * sin(TAU * (1.6 * v + r(3))) * bump(v).max(0.0);
        let h = lerp(MID + 2.4, 0.3, ei(v));
        feather(
            fx,
            up((p.0 + sway, p.1 - 1.3 * bump(eo(v))), h),
            TAU * r(4) + 5.0 * eo(v) * (2.0 * r(5) - 1.0) + 1.5 * sway,
            lerp(0.85, 1.15, r(6)) * gone,
        );
    }
}

/// What is left of the duster: a stick with a few bent quills, and one last feather that lets go too (`falls`).
fn bald(fx: &mut Fx, at: P3, way: f64, falls: f64) {
    let mut t = Tool::new(Place::along(at, way));
    t.taper(&[(-1.15, 0.0), (0.0, 0.0)], 0.15, 0.17, OAK);
    for (i, v) in [-0.8, -0.45, -0.1, 0.3, 0.75].into_iter().enumerate() {
        let a = 0.9 * v;
        let long = if i % 2 == 0 { 0.75 } else { 1.0 };
        let kink = (0.55 * long * cos(a), 0.55 * long * sin(a));
        let tip = (long * cos(a + 0.5), long * sin(a + 0.5));
        t.taper(&[(0.1, 0.05 * v), kink, tip], 0.07, 0.045, mix(PLUME_LO, PLUME, 0.4));
    }
    t.bar(-0.14, -0.26, 0.2, 0.26, BRASS).metal();
    fx.tool(t);
    if falls < 0.5 {
        let p = off((at.0, at.1), way, 1.1, 0.35);
        feather(fx, up(p, at.2 + 0.1), way + 0.5, 0.95);
    }
}

/// The feathers of the duster, and their shade.
const PLUME: Col = hex(0xfff2f6);
const PLUME_LO: Col = hex(0xff7fae);

/// A feather duster with the root of its feathers at `at`: a brass ring, and a plume that is pressed out to both sides as
/// it is pushed (`flat`) against something.
fn duster(fx: &mut Fx, at: P3, way: f64, flat: f64) {
    let mut t = Tool::new(Place::along(at, way));
    t.taper(&[(-1.15, 0.0), (0.0, 0.0)], 0.15, 0.17, OAK);
    // the feathers: the outer ones first, each a curved blade with a pink heart
    for i in [0, 8, 1, 7, 2, 6, 3, 5, 4] {
        let v = (f64::from(i) - 4.0) / 4.0;
        let a = v * lerp(0.62, 1.15, flat);
        let long = lerp(1.95, 1.55, v.abs()) * (1.0 - 0.18 * flat);
        let mid = (0.55 * long * cos(0.6 * a), 0.55 * long * sin(0.6 * a));
        let tip = (long * cos(a), long * sin(a));
        let col = if i % 2 == 0 { PLUME } else { mix(PLUME, PLUME_LO, 0.35) };
        t.taper(&smooth(&[(0.05, 0.05 * v), mid, tip], 3), 0.16, 0.34, col);
    }
    for v in [-0.75, -0.25, 0.25, 0.75] {
        let a = v * lerp(0.62, 1.15, flat);
        t.taper(&[(0.2, 0.04 * v), (1.15 * cos(a), 1.15 * sin(a))], 0.12, 0.04, PLUME_LO)
            .flat();
    }
    t.bar(-0.14, -0.26, 0.2, 0.26, BRASS).metal();
    fx.tool(t);
}

/// One small feather, pointing at `way`.
fn feather(fx: &mut Fx, at: P3, way: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, way).scaled(k, k));
    let half = [(-0.55, 0.0), (-0.3, 0.22), (0.1, 0.3), (0.5, 0.2), (0.8, 0.0)];
    let pts: Vec<P> = half
        .into_iter()
        .chain(half.into_iter().rev().map(|p| (p.0, -0.8 * p.1)))
        .collect();
    t.slab(&smooth(&pts, 2), PLUME);
    t.taper(&[(-0.95, -0.04), (0.55, 0.0)], 0.05, 0.03, PLUME_LO).flat();
    fx.tool(t);
}

/// The feathers it loses: they sink, swaying, and lie there. One comes down on the ball's own head.
fn down_feathers(fx: &mut Fx, s: &Strike, touch: P, way: f64) {
    if s.b < 0.0 {
        return;
    }
    let ball = s.blows.first().map_or(touch, |b| b.at);
    for i in 0..4u64 {
        let u = seg(s.age, 0.0, 1.15 + 0.35 * rnd(s.seed, i));
        let a = way + PI + 1.25 * rnd2(s.seed, 10 + i);
        let far = 1.3 + 1.7 * rnd(s.seed, 20 + i);
        let to = if i == 0 {
            (ball.0, ball.1 - 0.95)
        } else {
            polar(ball, a, 1.0 + far)
        };
        let from = polar(touch, way, 0.2);
        let sway = 0.55 * sin(TAU * (1.3 * u + rnd(s.seed, 30 + i))) * (1.0 - u) * bump(seg(u, 0.0, 1.0)).max(0.0);
        let p = along(from, to, eo(u));
        let rises = 1.5 * bump(eo(u));
        let hic = if i == 0 { 0.7 * bump(s.on(3.0, 3.3)) } else { 0.0 };
        let h = if i == 0 {
            MID + 0.9 + 2.0 * (1.0 - u)
        } else {
            lerp(MID + 2.0, 0.3, ei(u))
        };
        feather(
            fx,
            up((p.0 + sway, p.1 - rises - hic), h),
            6.0 * rnd(s.seed, 40 + i) + 2.2 * sway,
            lerp(0.6, 0.85, rnd(s.seed, 50 + i)),
        );
    }
}

/// The swatter's green.
const LIME: Col = hex(0xe2f45a);
const LIME_LO: Col = hex(0x86a51e);
/// Its mesh: from where to where on its stick, and half as wide.
const MESH: (f64, f64, f64) = (1.15, 3.55, 1.12);

/// A fly swatter with its wrist at `at`: a stick, and a square net one sees the ball through; `flat` bends it.
fn swatter(fx: &mut Fx, at: P3, way: f64, flat: f64) {
    let (x0, x1, w) = MESH;
    let mut t = Tool::new(Place::along(at, way).scaled(1.0, 1.0 + 0.10 * flat));
    t.bar(-0.25, -0.3, 0.2, 0.3, BRASS).metal();
    t.taper(&[(0.1, 0.0), (x0, 0.0)], 0.12, 0.14, LIME_LO);
    for i in 1..5 {
        let v = lerp(-w, w, f64::from(i) / 5.0);
        t.taper(&[(x0, v), (x1, v)], 0.055, 0.055, LIME).flat();
        let x = lerp(x0, x1, f64::from(i) / 5.0);
        t.taper(&[(x, -w), (x, w)], 0.055, 0.055, LIME).flat();
    }
    let edge = [
        (x0, 0.0),
        (x0 + 0.1, w - 0.1),
        (x1 - 0.1, w),
        (x1, w - 0.15),
        (x1, 0.15 - w),
        (x1 - 0.1, -w),
        (x0 + 0.1, 0.1 - w),
        (x0, 0.0),
    ];
    t.taper(&edge, 0.15, 0.15, LIME);
    fx.tool(t);
}

/// The fly: it comes, sits down on the glass and cleans its legs; the swatter falls; and when it is lifted the fly sits on
/// top of that, and rides home. The net's print stays on the ball for a while.
fn fly_on(fx: &mut Fx, s: &Strike, ball: P, way: f64, root: P, h: f64) {
    let sits = (ball.0 - 0.28 * s.dir(), ball.1 - 0.42);
    if s.b < 0.0 {
        let comes = s.on(-3.3, -1.3);
        if comes <= 0.0 {
            return;
        }
        let a = 5.5 * comes * PI;
        let far = 3.4 * (1.0 - eo(comes));
        let at = (sits.0 + far * cos(a), sits.1 - 1.4 * (1.0 - comes) + 0.7 * far * sin(a));
        fly(fx, up(at, MID + 1.0), if comes < 1.0 { s.t } else { 0.4 }, 0.62);
        return;
    }
    let left = 1.0 - s.on(1.7, 2.3);
    let there = s.blows.first().is_some_and(|b| !b.popped);
    if there && s.b > 0.45 && left > 0.0 {
        let mut t = Tool::new(Place::along(up(ball, MID + 0.1), way));
        for i in 0..4 {
            let v = lerp(-0.66, 0.66, f64::from(i) / 3.0);
            let w = 0.82 * (1.0 - v * v).max(0.0).sqrt();
            for (p, q) in [((-w, v), (w, v)), ((v, -w), (v, w))] {
                t.taper(&[p, q], 0.055, 0.055, LIME_LO).flat().glass(0.75 * left);
            }
        }
        fx.tool(t);
    }
    // (it sits on the net's far corner)
    let on = off(root, way, 2.4, -0.45 * s.dir());
    let looks = pop(s.on(0.75, 0.95));
    if looks > 0.05 {
        let hop = 0.3 * bump(s.on(1.4, 1.6));
        fly(
            fx,
            up((on.0, on.1 - hop), h + 0.3),
            if s.b < 1.4 { 0.4 } else { s.t * 0.4 },
            0.62 * looks,
        );
    }
}

/// The brass hatch in the front of the ball at `c`, `open` of the way.
fn hatch(fx: &mut Fx, c: P, way: f64, open: f64) {
    if open <= 0.02 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(c, MID + 0.3), way));
    t.oval((0.62, 0.0), 0.34, 0.62, BRASS_LO)
        .oval((0.64, 0.0), 0.24, 0.5, PIT)
        .flat();
    let y = 0.62 + 0.95 * open;
    t.slab(&[(0.42, 0.6), (0.86, 0.6), (0.98, y), (0.5, y)], BRASS).metal();
    t.dot((0.66, 0.62), 0.12, BRASS_HI);
    fx.tool(t);
}

/// The scissor arm from the ball at `c` towards `way`, from `x.0` to `x.1` balls off it, with `n` crosses; `hit` seconds
/// after the blow, whose kick runs back through it.
fn scissors(fx: &mut Fx, c: P, way: f64, x: (f64, f64), n: usize, hit: f64) {
    let w = ((x.1 - x.0) / n as f64).max(0.1);
    let tall = (SLAT * SLAT - w * w).max(0.12).sqrt();
    let mut t = Tool::new(Place::facing(up(c, MID + 0.5), way));
    let half = |i: usize| {
        // the kick, from the glove back to the ball
        let v = 1.0 - i as f64 / n as f64;
        let k = if hit > 0.0 {
            0.5 * bump(seg(hit, 0.28 * v, 0.28 * v + 0.16))
        } else {
            0.0
        };
        0.5 * tall * (1.0 + k)
    };
    let at = |i: usize, side: f64| (x.0 + w * i as f64, side * half(i));
    for i in 0..n {
        t.taper(&[at(i, -1.0), at(i + 1, 1.0)], 0.15, 0.15, OAK);
    }
    for i in 0..n {
        t.taper(&[at(i, 1.0), at(i + 1, -1.0)], 0.15, 0.15, OAK_HI);
    }
    for i in 0..=n {
        t.dot(at(i, 1.0), 0.14, BRASS).dot(at(i, -1.0), 0.14, BRASS);
        if i < n {
            t.dot((x.0 + w * (i as f64 + 0.5), 0.0), 0.14, BRASS_HI);
        }
    }
    fx.tool(t);
}

/// A boxing glove of felt with its wrist at `at`, `k` times as big as a ball or so; `flat` is how hard it is pressed
/// against what it hits.
fn glove(fx: &mut Fx, at: P3, way: f64, k: f64, flat: f64) {
    let mut t = Tool::new(Place::along(at, way).scaled(k * (1.0 - 0.3 * flat), k * (1.0 + 0.32 * flat)));
    t.bar(-0.95, -0.5, -0.3, 0.5, CUFF)
        .bar(-0.78, -0.5, -0.6, 0.5, FELT)
        .flat();
    let fist = [
        (-0.42, 0.5),
        (0.1, 0.78),
        (0.7, 0.76),
        (1.05, 0.42),
        (1.14, -0.1),
        (0.98, -0.62),
        (0.5, -0.84),
        (-0.1, -0.76),
        (-0.42, -0.5),
        (-0.42, 0.5),
    ];
    t.slab(&smooth(&fist, 4), FELT);
    t.taper(
        &smooth(&[(0.72, 0.3), (0.86, -0.1), (0.72, -0.5)], 4),
        0.05,
        0.05,
        FELT_LO,
    )
    .flat();
    t.taper(&smooth(&[(-0.18, 0.5), (0.3, 0.98), (0.74, 0.8)], 4), 0.3, 0.27, FELT);
    t.oval((0.44, 0.42), 0.3, 0.13, FELT_HI).flat();
    fx.tool(t);
}

// ---- FOOT PEDAL: a pedal bin, and you are in it

/// The bin's enamel, the shade on it, its red band; its rubber foot.
const ENAMEL: Col = hex(0xfffaf0);
const ENAMEL_LO: Col = hex(0xb9c3cf);
const RUBBER: Col = hex(0x2a2230);
/// The bin on its own page, the middle of its mouth at the origin, its pedal to the left and its lid's hinge to the right:
/// half as wide as it is above and at its foot, how high it is, and how far under the ball's place its mouth is.
const BIN: (f64, f64, f64, f64) = (1.52, 1.22, 2.55, 0.55);
/// How far beside its foot the pedal is.
const PEDAL: f64 = 0.86;
/// How round its mouth looks from here; where its lid hangs.
const ROUND: f64 = 0.40;
const HINGE: P = (1.46, 0.04);
/// How far over its own place a ball sits that sits on the lid.
const ON_LID: f64 = -0.92;
/// The beats the pedal is trodden on, how far the lid opens each time (radians), how high the ball on it hops (balls).
const TREADS: [(f64, f64, f64); 3] = [(-3.0, 0.50, 1.2), (-2.0, 0.85, 2.3), (-1.0, 1.85, 4.6)];
/// How far the lid is open with a ball stuck under it, and with one that looks out.
const STUCK: f64 = 0.72;
const PEEKS: f64 = 0.62;
/// How far under its place a ball is that the lid has by the head.
const SUNK: f64 = 0.14;

/// How far the lid is open before the one, and where the ball on it is: how far off its place, how far off the page, how
/// far rolled (degrees).
fn on_the_lid(b: f64, dir: f64) -> (f64, P, f64, f64) {
    let mut lid = 0.0;
    let mut y = ON_LID * pop(seg(b, -3.56, -3.36));
    let (mut lift, mut roll) = (0.5 * bump(seg(b, -3.56, -3.2)), 0.0);
    for (i, (at, far, high)) in TREADS.into_iter().enumerate() {
        if b < at {
            break;
        }
        if i < 2 {
            let u = seg(b, at, at + 0.62 + 0.1 * i as f64);
            lid = far * eo(seg(b, at, at + 0.1)) * (1.0 - ei(seg(b, at + 0.24, at + 0.5)));
            y = ON_LID - high * bump(u);
            lift = 0.8 * high * bump(u);
            roll = [22.0, 180.0][i] * [bump(u), u][i];
        } else {
            // this time the lid stays open; and then it comes down on its head
            let u = seg(b, at, -0.03);
            lid = lerp(far * eo(seg(b, at, at + 0.12)), STUCK, ei(seg(b, -0.16, 0.0)));
            y = lerp(ON_LID, SUNK, u) - high * bump(u);
            lift = 0.7 * high * bump(u);
            roll = 180.0 + 540.0 * u;
        }
    }
    (lid, (0.0, y), lift, roll * dir)
}

/// The same from the one on, for a ball that is in the bin: it is clapped in, and on every beat (once its shooter's turn
/// is over on every second one) it lifts the lid and looks out, left and right, until the lid falls shut again: bonk.
fn in_the_bin(b: f64, dir: f64) -> (f64, P, f64) {
    let shut = ei(seg(b, 0.12, 0.42));
    if b < 0.5 {
        return (STUCK * (1.0 - shut), (0.0, lerp(SUNK, 1.68, shut)), 0.0);
    }
    let every = if b < 4.2 { 1.0 } else { 2.0 };
    let v = (b / every).rem_euclid(1.0) * every - (every - 1.0);
    let looks = eio(seg(v, 0.36, 0.60)) * (1.0 - ei(seg(v, 0.92, 1.0)));
    let left_right = sin(PI * 2.0 * seg(v, 0.5, 0.95));
    (PEEKS * looks, (0.0, lerp(1.68, 0.66, looks)), 26.0 * left_right * dir)
}

/// Where the bin's mouth is for a ball at `c`, `side` 1 with its pedal to the left.
fn mouth(c: P, side: f64, low: f64) -> Place {
    Place::facing(up((c.0, c.1 + BIN.3), MID), 0.0).scaled(side * (1.0 + 0.5 * low), 1.0 - low)
}

/// What of the bin lies behind the ball in it: its rim and the dark in it.
fn bin_back(fx: &mut Fx, place: Place) {
    let low = Place {
        at: (place.at.0, place.at.1, LOW),
        ..place
    };
    let mut t = Tool::new(low);
    t.oval((0.0, 0.0), BIN.0, ROUND, ENAMEL_LO);
    t.oval((0.0, 0.0), BIN.0 - 0.13, ROUND - 0.09, PIT).flat();
    fx.tool(t);
}

/// What of it is before the ball: the enamel with its red band, the rubber foot, the pedal, `trodden` (0 to 1) down.
fn bin_front(fx: &mut Fx, place: Place, trodden: f64) {
    let (w, v, high, _) = BIN;
    // a line round the front of it, `u` of the way down
    let round = |u: f64, k: f64| -> Vec<P> {
        (0..=12)
            .map(|i| PI * f64::from(i) / 12.0)
            .map(|a| {
                (
                    k * lerp(w, v, u) * cos(a),
                    -high * u - lerp(ROUND, 0.7 * ROUND, u) * sin(a),
                )
            })
            .collect()
    };
    let strip = |u0: f64, u1: f64| -> Vec<P> {
        let mut pts = round(u0, 1.0);
        pts.extend(round(u1, 1.0).into_iter().rev());
        pts
    };
    let mut t = Tool::new(place);
    // the pedal, under its foot
    let down = -high + 0.16 - 0.42 * trodden;
    let end = -v - PEDAL;
    t.taper(&[(-v + 0.3, -high + 0.02), (end, down)], 0.12, 0.12, SILVER)
        .metal();
    t.taper(
        &[(end - 0.32, down - 0.02), (end + 0.42, down + 0.05)],
        0.21,
        0.21,
        RUBBER,
    );
    t.slab(&strip(0.0, 1.0), ENAMEL).flat();
    // its round: a shade to the right, a gleam to the left
    let column = |x0: f64, x1: f64| {
        let at = |x: f64, u: f64| {
            let a = (x / 1.0).clamp(-1.0, 1.0);
            (
                a * lerp(w, v, u),
                -high * u - lerp(ROUND, 0.7 * ROUND, u) * (1.0 - a * a).max(0.0).sqrt(),
            )
        };
        [
            at(x0, 0.0),
            at(0.5 * (x0 + x1), 0.0),
            at(x1, 0.0),
            at(x1, 1.0),
            at(0.5 * (x0 + x1), 1.0),
            at(x0, 1.0),
        ]
    };
    t.slab(&column(0.52, 1.0), mix(ENAMEL, ENAMEL_LO, 0.55)).flat();
    t.slab(&column(0.80, 1.0), ENAMEL_LO).flat();
    t.slab(&column(-0.72, -0.5), WHITE).flat();
    t.slab(&strip(0.20, 0.36), CHERRY).flat();
    t.slab(&strip(0.90, 1.0), RUBBER).flat();
    // its rim
    t.taper(&round(0.0, 1.0), 0.09, 0.09, SILVER);
    fx.tool(t);
}

/// Its lid, `open` (radians): a dome of enamel, dark inside.
fn bin_lid(fx: &mut Fx, place: Place, open: f64) {
    let turn = |p: P| {
        let (x, y) = (p.0 - HINGE.0, p.1 - HINGE.1);
        (
            HINGE.0 + x * cos(open) + y * sin(open),
            HINGE.1 - x * sin(open) + y * cos(open),
        )
    };
    let w = BIN.0 + 0.10;
    let dome = |k: f64, high: f64, low: f64| -> Vec<P> {
        let over = (0..=14)
            .map(|i| PI * f64::from(i) / 14.0)
            .map(|a| (k * w * cos(a), high * sin(a)));
        let under = (0..=14)
            .map(|i| PI * f64::from(i) / 14.0)
            .map(|a| (-k * w * cos(a), -low * sin(a)));
        over.chain(under).map(turn).collect()
    };
    let mut t = Tool::new(place);
    let gapes = ROUND * (1.0 - 0.45 * seg(open, 0.0, 1.6));
    t.slab(&dome(1.0, 0.72, gapes), ENAMEL);
    if open > 0.03 {
        t.slab(&dome(0.90, -0.02, 0.86 * gapes), PIT).flat();
    }
    let gleam: Vec<P> = [(-0.85, 0.42), (-0.35, 0.6), (-0.3, 0.5), (-0.8, 0.32)]
        .map(turn)
        .to_vec();
    t.slab(&gleam, WHITE).flat();
    t.dot(turn(HINGE), 0.19, SILVER).metal();
    fx.tool(t);
}

/// The fly that lives in it, its middle at `at`.
fn fly(fx: &mut Fx, at: P3, t: f64, k: f64) {
    let beats = 0.5 + 0.5 * sin(t * 90.0);
    let mut f = Tool::new(Place::facing(at, 0.25 * sin(t * 9.0)).scaled(k, k));
    for side in [-1.0, 1.0] {
        f.slab(
            &[
                (0.0, 0.1),
                (side * 0.52, 0.52 + 0.24 * beats),
                (side * 0.86, 0.26 + 0.3 * beats),
                (side * 0.5, 0.0),
            ],
            WHITE,
        )
        .flat();
    }
    f.oval((0.0, -0.1), 0.24, 0.36, hex(0x3a3050));
    f.dot((-0.1, 0.24), 0.13, CHERRY).dot((0.1, 0.24), 0.13, CHERRY);
    fx.tool(f);
}

/// Where the fly is round the mouth at `c`.
fn fly_round(c: P, t: f64) -> P3 {
    let a = 3.4 * t + 0.8 * sin(1.7 * t);
    (
        c.0 + 1.9 * cos(a) + 0.35 * sin(5.0 * t),
        c.1 - 2.0 + 0.6 * sin(a) + 0.25 * sin(7.3 * t),
        MID + 1.0,
    )
}

/// The bones of a fish: where its ribs are along its spine and how long they are; its tail; its head.
const RIBS: [(f64, f64); 4] = [(-0.55, 0.27), (-0.2, 0.4), (0.15, 0.46), (0.48, 0.42)];
const TAIL: [P; 4] = [(-0.85, 0.0), (-1.4, 0.46), (-1.24, 0.0), (-1.4, -0.46)];
const SKULL: [P; 7] = [
    (0.62, 0.46),
    (1.1, 0.4),
    (1.52, 0.0),
    (1.1, -0.4),
    (0.62, -0.46),
    (0.76, 0.0),
    (0.62, 0.46),
];

/// A fish that somebody has eaten: its head, its spine and ribs, its tail.
fn fish_bone(fx: &mut Fx, at: P3, way: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, way).scaled(k, k));
    t.taper(&[(-0.95, 0.0), (0.7, 0.0)], 0.09, 0.09, ENAMEL).flat();
    for (x, r) in RIBS {
        t.taper(&[(x - 0.12, r), (x + 0.05, 0.0), (x - 0.12, -r)], 0.075, 0.075, ENAMEL)
            .flat();
    }
    t.slab(&TAIL, ENAMEL);
    t.slab(&smooth(&SKULL, 3), ENAMEL);
    t.dot((1.08, 0.12), 0.11, INK).flat();
    fx.tool(t);
}

/// What is left of an apple.
fn apple_core(fx: &mut Fx, at: P3, way: f64, k: f64) {
    let mut t = Tool::new(Place::facing(at, way).scaled(k, k));
    t.taper(&[(0.0, 0.6), (0.16, 1.0)], 0.06, 0.06, UMBER);
    let half = [
        (0.5, 0.62),
        (0.44, 0.4),
        (0.2, 0.12),
        (0.2, -0.12),
        (0.42, -0.4),
        (0.46, -0.62),
    ];
    let pts: Vec<P> = half
        .into_iter()
        .chain(half.into_iter().rev().map(|p| (-p.0, p.1)))
        .collect();
    t.slab(&pts, hex(0xfff0c4));
    t.bar(-0.5, 0.46, 0.5, 0.7, CHERRY)
        .bar(-0.46, -0.7, 0.46, -0.46, CHERRY);
    t.oval((0.0, 0.0), 0.06, 0.1, UMBER).flat();
    fx.tool(t);
}

/// Where the two pieces of rubbish come to lie, from the ball's place, for a bin whose pedal is to the left.
const RUBBISH: [P; 2] = [(-3.35, 1.0), (-2.75, -1.35)];

fn foot_pedal(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let caught = s.given.iter().find(|g| g.what == Wear::Frozen);
    let hit = s.blows.first();
    let c = hit.map_or_else(|| shot.at(1.0).0, |b| b.at);
    let popped = hit.is_some_and(|b| b.popped);
    let d = s.dir();
    // the bin stands ready beside its owner, and is shoved over, right under the enemy
    let starts = polar(s.me, angle(s.me, c), 3.0);
    let shoved = ei(s.on(-3.86, -3.5));
    let at = along(starts, c, shoved);
    let grown = pop(s.on(-4.0, -3.85));
    let mut low = 0.10 * ring(s.since(-3.5), 5.0, 0.35) * f64::from(s.b >= -3.5);
    for (b, ..) in TREADS {
        low += 0.07 * ring(s.since(b), 5.0, 0.3) * f64::from(s.b >= b);
    }
    low += 0.17 * ring(s.since(0.0), 4.0, 0.5) * f64::from(s.b >= 0.0);
    // who does not stay in it: a ball that is gone, or one whose dome took the lid
    let leaves = if popped { s.on(3.3, 3.8) } else { s.on(0.75, 1.15) };
    let place = mouth(at, d * grown, low).scaled(1.0, grown);
    let (mut lid, off_, lift, mut roll) = on_the_lid(s.b, d);
    if s.b >= 0.0 && caught.is_none() {
        lid = if popped {
            // it blows the lid up, which claps to; nobody looks out; then the fly does
            let up_ = STUCK + 0.9 * bump(s.on(0.0, 0.5)) - STUCK * ei(s.on(0.3, 0.6));
            up_ + PEEKS * (window(s.b, 1.36, 2.0) + window(s.b, 2.36, 3.0))
        } else {
            STUCK * (1.0 - eo(s.on(0.1, 0.3))) + 1.5 * bump(s.on(0.1, 0.9))
        };
        roll = 0.0;
    }
    // the ball on its lid
    if let Some(b) = hit
        && (s.b < 0.0 || caught.is_none())
    {
        let (off_, lift) = if s.b < 0.0 {
            (off_, lift)
        } else {
            // out again, and home on its mat
            let u = s.on(0.1, 1.15);
            ((0.0, SUNK * (1.0 - u) - 2.6 * bump(u)), 2.4 * bump(u))
        };
        let hops = fade(s.since(-2.38), 0.12) + fade(s.since(-1.28), 0.14);
        fx.pose(
            b.ball,
            Pose {
                off: off_,
                lift,
                roll,
                squash: -0.16 * hops * f64::from(s.b >= -2.38),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
    }
    let trodden = TREADS
        .into_iter()
        .map(|(b, ..)| eo(s.on(b - 0.06, b)) * (1.0 - eio(s.on(b + 0.22, b + 0.5))))
        .fold(0.0, f64::max);
    lever_leg(fx, s, at, trodden, shoved);
    if caught.is_none() || s.b < 0.0 {
        let place = place.scaled(1.0 - ei(leaves), 1.0 - ei(leaves));
        bin_back(fx, place);
        bin_front(fx, place, trodden);
        bin_lid(fx, place, lid);
        if popped && s.b > 2.3 && leaves < 0.9 {
            let out = eo(s.on(2.4, 2.7));
            fly(
                fx,
                (c.0 - 0.5 * d, c.1 + BIN.3 - 0.75 * out, MID + 0.4),
                s.t,
                0.74 * (1.0 - leaves),
            );
        }
    }
    // the clang
    let foot = (c.0, c.1 + BIN.3 + BIN.2);
    thud(fx, foot, 1.9, s.since(-3.5), s.seed);
    thud(fx, foot, 2.3, s.since(0.0), s.seed + 1);
    // what was in it before: out of the gap on the first two beats
    for (i, (b, ..)) in TREADS.into_iter().take(2).enumerate() {
        let t = s.since(b + 0.04);
        if t < 0.0 {
            continue;
        }
        let q = RUBBISH[i];
        let to = (c.0 + q.0 * d, c.1 + q.1);
        let u = seg(t, 0.0, 0.42);
        let from = (c.0 - 0.9 * d, c.1 + 0.2);
        let p = along(from, to, u);
        let p = (p.0, p.1 - 1.5 * bump(u) - 0.25 * bump(seg(t, 0.42, 0.56)));
        let h = if u < 1.0 { MID + 0.6 } else { LOW };
        let turn = 7.0 * (1.0 - eo(u)) * d + lie_way(i, d);
        if i == 0 {
            fish_bone(fx, up(p, h), turn, 0.92);
        } else {
            apple_core(fx, up(p, h), turn, 0.80);
        }
    }
    // and who lives in it
    if s.b > -2.95 && s.b < 0.05 {
        let k = pop(s.on(-2.95, -2.7)) * (1.0 - s.on(-0.1, 0.05));
        fly(fx, fly_round((c.0, c.1 - 0.9), s.t), s.t, 0.66 * k);
    }
}

/// How the rubbish lies.
fn lie_way(i: usize, d: f64) -> f64 {
    [0.42, -1.1][i] * d
}

/// 1 while something is open between two beats: up over the first third, shut at the end.
fn window(b: f64, from: f64, to: f64) -> f64 {
    eio(seg(b, from, lerp(from, to, 0.35))) * (1.0 - ei(seg(b, to - 0.08, to)))
}

/// The machine's long leg: from its ball over a brass knee to the pedal of the bin at the ball place `at`, its red toe
/// on it (`trodden` 1) or just over it; it shoves the bin before it, and goes home once the enemy is in.
fn lever_leg(fx: &mut Fx, s: &Strike, at: P, trodden: f64, shoved: f64) {
    let d = s.dir();
    let k = pop(s.on(-4.0, -3.8)) * (1.0 - eio(s.on(0.35, 1.3)));
    if k <= 0.03 {
        return;
    }
    // (down on the pedal, or a good step over it)
    let over = lerp(1.15, 0.0, trodden) * shoved;
    let pedal = (
        at.0 - (BIN.1 + PEDAL + 0.02) * d,
        at.1 + BIN.3 + BIN.2 - 0.72 + 0.42 * trodden - over,
    );
    let toe = along(s.me, pedal, lerp(0.12, 1.0, k));
    let line = angle(s.me, toe);
    let hip = polar(s.me, line, 0.7);
    let far = dist(hip, toe);
    // its knee is near the bin and high: a shin that comes down on the pedal
    let knee = along(hip, toe, 0.74);
    let knee = (knee.0, knee.1 - (0.42 * far).min(3.4) + 0.5 * trodden);
    let mut t = Tool::new(Place::page(LOW));
    t.taper(&[hip, knee], 0.3, 0.24, OAK);
    t.taper(&[knee, toe], 0.25, 0.18, OAK_HI);
    t.dot(knee, 0.44, BRASS).metal();
    t.dot(knee, 0.17, BRASS_HI).flat();
    fx.tool(t);
    // its red toe: a cuff of brass, a cap, a sole
    let mut t = Tool::new(Place::facing(up(toe, MID), 0.0).scaled(d, 1.0));
    t.bar(-0.24, 0.12, 0.24, 0.5, BRASS).metal();
    t.slab(
        &smooth(
            &[
                (-0.42, -0.28),
                (-0.44, 0.1),
                (-0.1, 0.34),
                (0.34, 0.2),
                (0.74, -0.06),
                (0.78, -0.28),
            ],
            3,
        ),
        CHERRY,
    );
    t.bar(-0.46, -0.42, 0.82, -0.24, CUFF).flat();
    fx.tool(t);
    let pushes = 0.35 * trodden + 0.5 * bump(s.on(-3.9, -3.4));
    fx.pose(
        s.who,
        Pose {
            off: polar((0.0, 0.0), line, pushes),
            roll: 16.0 * pushes * d,
            ..Pose::REST
        },
    );
}

/// What holds the enemy until its turn is over: it is in the bin. Then the lid flies open, and it is out and home.
fn binned(fx: &mut Fx, w: &Worn) {
    if w.what != Wear::Frozen {
        return;
    }
    let d = if w.side == 0 { 1.0 } else { -1.0 };
    if let Some(gone) = w.ended {
        // up and out; the bin is gone before it lands
        let u = seg(gone, 0.0, 0.62);
        let k = 1.0 - ei(seg(gone, 0.26, 0.5));
        fx.pose(
            w.ball,
            Pose {
                off: (0.0, 1.2 * (1.0 - eo(seg(gone, 0.0, 0.2))) - 2.6 * bump(u)),
                lift: 2.6 * bump(u),
                roll: 360.0 * eo(u) * d,
                squash: -0.2 * fade(gone - 0.62, 0.2) * f64::from(gone > 0.62),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        if k > 0.03 {
            let place = mouth(w.at, d * k, 0.0).scaled(1.0, k);
            bin_back(fx, place);
            bin_front(fx, place, 0.0);
            bin_lid(fx, place, 1.9 * eo(seg(gone, 0.0, 0.12)));
        }
        fx.dust(w.at, 1.5, seg(gone, 0.62, 1.1), w.seed);
        fly(fx, fly_round(w.at, w.t), w.t, 0.66 * (1.0 - seg(gone, 0.7, 1.1)));
        return;
    }
    let (lid, off_, roll) = in_the_bin(w.b, d);
    // every time the lid falls shut the whole bin jumps
    let every = if w.b < 4.2 { 1.0 } else { 2.0 };
    let since = (w.b / every).rem_euclid(1.0) * every * w.beat;
    let mut low = 0.07 * ring(since, 6.0, 0.25) * f64::from(w.b >= 0.9);
    low += 0.17 * ring(w.b * w.beat, 4.0, 0.5) * f64::from(w.b < 1.0);
    fx.pose(
        w.ball,
        Pose {
            off: off_,
            roll,
            squash: if w.b < 0.3 {
                -0.30 * (1.0 - seg(w.b, 0.0, 0.3))
            } else {
                0.0
            },
            way: PI / 2.0,
            size: 0.97,
            ..Pose::REST
        },
    );
    let place = mouth(w.at, d, low);
    bin_back(fx, place);
    bin_front(fx, place, 0.0);
    bin_lid(
        fx,
        place,
        lid + 0.10 * bump(seg(since, 0.0, 0.12)) * f64::from(w.b >= 0.9),
    );
    fly(fx, fly_round(w.at, w.t), w.t, 0.66 * seg(w.b, 0.6, 1.0));
}

/// What stays: the ring its foot left, and what it was full of.
fn rubbish(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first() else { return };
    let c = s.blows.first().map_or(m.at, |b| b.at);
    let d = s.dir();
    let ring_ = s.on(0.4, 1.0);
    let foot = (c.0, c.1 + BIN.3 + BIN.2 - 0.1);
    fx.stain()
        .oval(foot, BIN.1 + 0.12, 0.42, 0.0, hex(0x8a6a54), 0.45 * ring_);
    let k = s.on(3.8, 4.1);
    if k <= 0.02 {
        return;
    }
    let (q, a) = (RUBBISH[0], lie_way(0, d));
    let o = (c.0 + q.0 * d, c.1 + q.1);
    let at = |p: P| off(o, a, 0.92 * p.0, -0.92 * p.1);
    let mut pen = fx.paper();
    for (grown, col) in [(0.09, INK), (0.0, WHITE)] {
        pen.line(at((-0.95, 0.0)), at((0.75, 0.0)), 0.17 + 2.0 * grown, col, k);
        for (x, r) in RIBS {
            for r in [r, -r] {
                pen.line(at((x - 0.12, r)), at((x + 0.05, 0.0)), 0.14 + 2.0 * grown, col, k);
            }
        }
        for (part, mid) in [(TAIL.to_vec(), (-1.18, 0.0)), (smooth(&SKULL, 3), (1.02, 0.0))] {
            let pts: Vec<P> = part
                .into_iter()
                .map(|p| {
                    (
                        p.0 + (p.0 - mid.0).signum() * grown,
                        p.1 + (p.1 - mid.1).signum() * grown,
                    )
                })
                .map(at)
                .collect();
            pen.poly(&pts, col, k);
        }
    }
    pen.disc(at((1.08, 0.12)), 0.1, INK, k);
}

// ---- JACKPOT: a one-armed bandit, and you are what is on its reels

/// Its cherries, its gold, and their leaves.
const CHERRY: Col = hex(0xe5303c);
const GOLD: Col = hex(0xffce3a);
const GOLD_HI: Col = hex(0xfff4b8);
const GOLD_LO: Col = hex(0xb06a16);
const LEAF: Col = hex(0x3da34c);

/// The machine on its own page, its foot's middle at the origin, its arm to the left: half as wide as it is and as tall;
/// its three windows (how high their middles are, how far apart, half as wide and half as high as they are); the mouth
/// its coins come out of, its tray, the hub of its arm and how long that is.
const BANDIT: (f64, f64) = (2.4, 6.9);
const PANE: (f64, f64, f64, f64) = (4.05, 1.33, 0.58, 0.80);
const MOUTH: P = (0.0, 2.22);
const TRAY: P = (0.0, 0.95);
const HUB: P = (-2.5, 3.1);
const ARM: f64 = 2.8;
/// The beats it comes down on, its arm is pulled by, and its reels stop on: the third one takes its time.
const THUMPS: f64 = -3.5;
const PULLED: f64 = -3.0;
const STOPS: [f64; 3] = [-2.0, -1.5, -0.5];
/// How long a coin flies, in beats, and how big it is.
const FLIES: f64 = 0.42;
const COIN: f64 = 0.92;

/// Where the machine's foot stands: between the two sides, on the enemy's side of the middle, where it hides nobody.
fn stands(s: &Strike) -> P {
    let far = s.foes.iter().map(|b| b.at.1).sum::<f64>() / s.foes.len().max(1) as f64;
    let far = if s.foes.is_empty() { s.to.1 } else { far };
    let best = (s.me.0 + 5.1 * s.dir(), lerp(s.me.1, far, 0.4) + 0.5 * BANDIT.1);
    let mut found = (f64::INFINITY, best);
    for i in 0..=24 {
        for j in 0..=20 {
            let foot = (
                s.page.0 * (0.33 + 0.34 * f64::from(i) / 24.0),
                lerp(BANDIT.1 + 0.4, s.page.1 - 0.5, f64::from(j) / 20.0),
            );
            let mut costs = dist(foot, best);
            for (n, b) in s.mates.iter().chain(&s.foes).enumerate() {
                let (dx, dy) = (b.at.0 - foot.0, b.at.1 - (foot.1 - 0.5 * BANDIT.1));
                // (the arm is on the shooter's side, and it may brush the shooter)
                let wide = BANDIT.0 + if dx * s.dir() < 0.0 { 0.9 } else { 0.1 };
                let out = (dx.abs() - wide).max(dy.abs() - 0.5 * BANDIT.1 - 0.1);
                costs += 60.0 * (1.5 - out).max(0.0) * if n < s.mates.len() { 1.0 } else { 2.0 };
            }
            if costs < found.0 {
                found = (costs, foot);
            }
        }
    }
    found.1
}

/// The blows its coins strike: all that did not come from above.
fn paid(s: &Strike) -> Vec<Blow> {
    (s.blows.iter())
        .filter(|b| b.kind == HitKind::Own && !b.above)
        .copied()
        .collect()
}

/// The machine's own page in this frame: it falls, thumps down, jumps at every reel that stops and every coin it spits.
fn bandit(s: &Strike, coins: &[Blow]) -> Place {
    let falls = ei(s.on(-4.0, THUMPS));
    let after = |t: f64, k: f64| k * ring(t, 5.0, 0.4) * f64::from(t >= 0.0);
    let mut low = after(s.since(THUMPS), 0.16);
    for stop in STOPS {
        low += after(s.since(stop), 0.06);
    }
    let mut kick = 0.0;
    for b in coins {
        let out = b.age + FLIES * s.beat;
        low += after(out, 0.09);
        kick += 0.05 * fade(out, 0.16) * f64::from(out >= 0.0);
    }
    // it trembles with the third reel, and coughs up the last one
    let shiver = 0.012 * sin(s.t * 70.0) * bump(s.on(-1.3, -0.3)) + 0.03 * sin(s.t * 60.0) * bump(s.on(3.25, 3.55));
    let h = LOW + HIGH * (1.0 - falls);
    Place::facing(up(stands(s), h), -s.dir() * kick.min(0.09) + shiver).scaled(s.dir() * (1.0 + 0.6 * low), 1.0 - low)
}

fn jackpot(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let coins = paid(s);
    let place = bandit(s, &coins);
    let foot = (place.at.0, place.at.1);
    // what comes down there?
    let falls = s.on(-4.0, THUMPS);
    if falls < 1.0 {
        fx.stain()
            .oval(foot, 2.6 * (0.5 + 0.5 * falls), 0.8, 0.0, hex(0x5a3a30), 0.5 * falls);
    }
    thud(fx, foot, 3.0, s.since(THUMPS), s.seed);
    machine(fx, s, &place, &coins);
    gambler(fx, s, &place, &coins);
    // whose face is that?
    for (i, b) in s.foes.iter().enumerate() {
        let starts: f64 = STOPS.iter().map(|stop| bump(s.on(*stop, stop + 0.42))).sum();
        let fear = s.on(-1.4, -0.5) * f64::from(s.b < 0.0);
        fx.pose(
            b.ball,
            Pose {
                lift: 0.9 * starts * f64::from(s.b < 0.0),
                off: (0.06 * fear * sin(s.t * 52.0 + i as f64), 0.0),
                ..Pose::REST
            },
        );
    }
    let rests = lie(s, &coins);
    for (i, b) in coins.iter().enumerate() {
        pays(fx, s, &place, b, rests[i], i);
    }
    // a coin for nobody
    for shot in s.shots.iter().filter(|shot| !matches!(shot.on, On::Ball | On::Dome)) {
        let to = shot.at(1.0).0;
        let u = 1.0 + shot.age / (FLIES * s.beat);
        if u > 0.0 {
            let at = along(place.point(MOUTH), to, u.min(1.0));
            let face = if shot.age < 0.0 {
                cos(17.0 * shot.gone)
            } else {
                1.0 - 0.6 * fade(shot.age, 0.6)
            };
            coin(
                fx,
                up(at, MID * f64::from(u8::from(shot.age < 0.0)) + 0.3),
                9.0 * fade(shot.age, 0.6),
                COIN,
                face,
            );
            thud(fx, to, 1.3, shot.age, s.seed + shot.i as u64);
        }
    }
    if let Some(b) = coins.last() {
        if b.popped {
            spins(fx, s, b);
        } else if coins.len() > 2 {
            heap(fx, s, &place, b);
        }
    }
    // and one more, a tiny one
    let last = s.since(3.5);
    if last >= 0.0 {
        let u = seg(last, 0.0, 0.3);
        let from = place.point(MOUTH);
        let to = place.point((1.2, -0.5));
        let at = along(from, to, u);
        let hops = 0.9 * bump(u) + 0.25 * bump(seg(last, 0.3, 0.42));
        coin(
            fx,
            up((at.0, at.1 - hops), MID + 0.4),
            0.0,
            0.34,
            cos(20.0 * last * (1.0 - u)),
        );
    }
}

/// What is on its reels, one above the other: a mat is what is left of you.
#[derive(Clone, Copy, PartialEq)]
enum Fruit {
    You,
    Cherry,
    Bell,
    Lemon,
    Mat,
}

/// How far the reel `i` has run at the beat `b`, in pictures, and whether it is a blur: it comes to rest on 0, which is
/// you.
fn reel(b: f64, i: usize) -> (f64, bool) {
    // (all the pictures that go by, for each: what stands in its window before is a cherry, a bell, a lemon)
    const RUNS: [f64; 3] = [7.0, 10.0, 10.0];
    let stop = STOPS[i];
    let clack = |b: f64| 0.14 * sin(TAU * 2.2 * b.max(0.0)) * fade(b.max(0.0), 0.7);
    if b >= stop {
        return (clack(b - stop), false);
    }
    if i < 2 {
        return (-RUNS[i] * (1.0 - seg(b, PULLED, stop)), b > PULLED);
    }
    // the third: it slows down, a cherry, a bell, a lemon, and hangs between the lemon and you
    let slow = -1.5;
    if b < slow {
        return (-3.0 - RUNS[2] * (1.0 - seg(b, PULLED, slow)), b > PULLED);
    }
    let hangs = lerp(-3.0, -0.72, eo(seg(b, slow, -1.12)));
    let trembles = 0.07 * sin(TAU * 5.0 * b) * seg(b, -1.15, -1.0) + 0.20 * seg(b, -1.1, -0.62);
    (lerp(hangs + trembles, 0.0, ei(seg(b, -0.62, stop))), false)
}

/// The machine: its reels, its face over them, its lamps, its arm.
fn machine(fx: &mut Fx, s: &Strike, place: &Place, coins: &[Blow]) {
    let (high, apart, wide, half) = PANE;
    let roll = if s.dir() > 0.0 {
        place.angle()
    } else {
        place.angle() + PI
    };
    let small = dist((0.0, 0.0), place.y);
    let on_page = |p: P| place.point(p);
    let h = place.at.2;
    // the reels run behind its face
    let gone = coins.iter().filter(|b| b.popped).map(|b| b.age).fold(-1.0, f64::max);
    let mut back = Tool::new(*place);
    let won = s.b >= STOPS[2];
    let you = (s.blows.iter()).find(|b| !b.friendly).map_or(GOLD, |b| b.glass);
    let behind = if luma(you) > 105.0 {
        hex(0x9c1830)
    } else {
        hex(0xffd23c)
    };
    for (i, stop) in STOPS.iter().enumerate() {
        let x = apart * (i as f64 - 1.0) * s.dir();
        // (a window that shows you is lit in the colour you stand out from)
        let flash = fade(s.since(*stop), 0.35) * f64::from(s.b >= *stop);
        let col = if s.b < *stop {
            hex(0xfff8ea)
        } else {
            mix(behind, WHITE, if won { 0.0 } else { 0.8 * flash })
        };
        back.bar(
            x - wide - 0.1,
            high - half - 0.1,
            x + wide + 0.1,
            high + half + 0.1,
            col,
        )
        .flat();
    }
    fx.tool(back);
    for (i, stop) in STOPS.iter().enumerate() {
        let x = apart * (i as f64 - 1.0) * s.dir();
        let (mut at, blurred) = reel(s.b, i);
        // you are gone: what there was of you is a mat
        at += 1.0 * pop(seg(gone, 0.12 + 0.07 * i as f64, 0.34 + 0.07 * i as f64));
        let leaps = 0.24 * bump(s.on(*stop, stop + 0.4));
        for n in (at - 1.04).ceil() as i64..=(at + 1.04).floor() as i64 {
            let what = match n.rem_euclid(4) {
                0 => Fruit::You,
                1 if n == 1 && gone > 0.0 => Fruit::Mat,
                1 => Fruit::Cherry,
                2 => Fruit::Bell,
                _ => Fruit::Lemon,
            };
            let y = high + 1.28 * (n as f64 - at);
            let q = on_page((x, y));
            let k = small * (1.0 + if n == 0 { leaps } else { 0.0 });
            fruit(fx, s, up(q, h), roll, k, (what, blurred, you));
        }
    }
    // the face, its windows left open
    let (w, top) = (BANDIT.0, 5.55);
    let mut t = Tool::new(*place);
    t.bar(-w - 0.28, -0.05, w + 0.28, 0.42, OAK);
    t.bar(-w, 0.36, w, high - half - 0.14, FELT);
    t.bar(-w, high + half + 0.14, w, top + 0.2, FELT);
    for side in [-1.0, 1.0] {
        let x = side * 0.5 * (w + apart + wide + 0.14);
        let r = 0.5 * (w - apart - wide - 0.14);
        t.bar(x - r, high - half - 0.2, x + r, high + half + 0.2, FELT);
    }
    // its gilt frame round them
    let edge = apart + wide;
    for y in [high - half - 0.16, high + half] {
        t.bar(-edge - 0.16, y, edge + 0.16, y + 0.16, GOLD).flat();
    }
    for x in [-edge - 0.16, -0.5 * apart - 0.085, 0.5 * apart - 0.085, edge] {
        t.bar(x, high - half - 0.16, x + 0.17, high + half + 0.16, GOLD).flat();
    }
    // its crown
    let arch = |k: f64| -> Vec<P> {
        let n = 18;
        (0..=n)
            .map(|i| PI * f64::from(i) / f64::from(n))
            .map(|a| (k * w * cos(a), top + (BANDIT.1 - top) * k * sin(a)))
            .collect()
    };
    t.slab(&arch(1.0), GOLD).metal();
    t.slab(&arch(0.62), hex(0xfff0cc)).flat();
    // the mouth: brass lips round the dark
    t.oval(MOUTH, 1.12, 0.52, BRASS).metal();
    t.oval(MOUTH, 0.9, 0.33, PIT).flat();
    // the tray, which drops open for the heap
    let drops = coins.last().map_or(0.0, |b| pop(seg(b.age, -0.05, 0.08)));
    t.bar(-1.75, TRAY.1 - 0.4, 1.75, TRAY.1 + 0.42, PIT).flat();
    let lip = lerp(0.42, -0.3, drops);
    t.slab(
        &[
            (-1.75, TRAY.1 - 0.42),
            (1.75, TRAY.1 - 0.42),
            (1.75 + 0.16 * drops, TRAY.1 + lip),
            (-1.75 - 0.16 * drops, TRAY.1 + lip),
        ],
        CHERRY,
    );
    t.oval((0.0, TRAY.1 + 0.5 * (lip - 0.42) + 0.04), 0.42, 0.13, GOLD)
        .flat();
    fx.tool(t);
    // whose it is: its own ball in the crown
    fx.ghost(s.side, up(on_page((0.0, top + 0.42)), h), 0.52 * small, 1.0);
    // the lamps race round the crown, and all go off at once
    let mut lamps = Tool::new(*place);
    for i in 0..9 {
        let a = PI * (f64::from(i) + 0.5) / 9.0;
        let p = (0.82 * w * cos(a), top + 0.82 * (BANDIT.1 - top) * sin(a) + 0.02);
        let on = if s.b < PULLED {
            false
        } else if s.b < STOPS[2] {
            (f64::from(i) + (s.b * 12.0).floor()).rem_euclid(3.0) < 1.0
        } else if s.b < 3.4 {
            (f64::from(i) + (s.b * 4.0).floor()).rem_euclid(2.0) < 1.0
        } else {
            false
        };
        lamps.dot(p, 0.2, if on { hex(0xff5a4a) } else { hex(0x9c4a20) });
        if on {
            lamps.hot();
        } else {
            lamps.flat();
        }
    }
    fx.tool(lamps);
    if won {
        let k = 0.6 * (1.0 - s.on(3.0, 3.6));
        fx.lit(up(on_page((0.0, 6.0)), 2.0), GOLD, k, 5.0);
    }
    lever_arm(fx, place, pulls(s.b));
}

/// How far the machine's arm is pulled at the beat `b`: its owner hangs on it; at the end it gives itself one more.
fn pulls(b: f64) -> f64 {
    if b < 3.0 {
        let back = seg(b, -2.72, -2.4);
        return ei(seg(b, -3.25, PULLED)) * (1.0 - eo(back)) + 0.10 * ring(b + 2.5, 3.0, 0.9) * f64::from(b > -2.5);
    }
    ei(seg(b, 3.2, 3.45)) * (1.0 - eio(seg(b, 3.55, 3.85)))
}

/// The knob of its arm on the machine's own page, pulled `u` of the way.
fn knob(u: f64) -> P {
    let a = lerp(1.74, 3.95, u);
    (HUB.0 + ARM * cos(a), HUB.1 + ARM * sin(a))
}

/// The arm: a brass elbow on its side, a rod, a red knob.
fn lever_arm(fx: &mut Fx, place: &Place, u: f64) {
    let q = knob(u);
    let mut t = Tool::new(*place);
    t.bar(-2.72, HUB.1 - 0.5, -2.2, HUB.1 + 0.5, BRASS).metal();
    t.taper(&[HUB, q], 0.22, 0.16, SILVER).metal();
    t.dot(HUB, 0.36, BRASS).metal();
    t.dot(q, 0.56, CHERRY).metal();
    t.oval((q.0 - 0.18, q.1 + 0.2), 0.16, 0.12, WHITE).flat();
    fx.tool(t);
}

/// The shooter plays: the thump throws it up onto the knob, its weight pulls that down; and it is glad of every coin.
fn gambler(fx: &mut Fx, s: &Strike, place: &Place, coins: &[Blow]) {
    let sits = |u: f64| {
        let q = place.point(knob(u));
        (q.0 - s.me.0, q.1 - 1.25 - s.me.1)
    };
    let jumps = s.on(THUMPS, -3.25);
    let home = s.on(-2.85, -2.5);
    let (mut off_, mut lift, mut roll) = ((0.0, 0.0), 0.0, 0.0);
    if jumps > 0.0 && home < 1.0 {
        if s.b < -3.25 {
            off_ = along((0.0, 0.0), sits(0.0), eo(jumps));
            lift = 1.2 * jumps;
        } else if home <= 0.0 {
            off_ = sits(pulls(s.b));
            lift = 1.2;
            roll = 40.0 * pulls(s.b) * s.dir();
        } else {
            off_ = along(sits(1.0), (0.0, 0.0), eio(home));
            off_.1 -= 0.9 * bump(home);
            lift = 1.2 * (1.0 - home);
            roll = 40.0 * (1.0 - home) * s.dir();
        }
    }
    // it cannot look, it has to look
    let waits = s.on(-1.5, -0.9) * f64::from(s.b < STOPS[2]);
    off_.0 += 0.07 * waits * sin(s.t * 46.0);
    let joy: f64 = (coins.iter())
        .map(|b| bump(seg(b.age, 0.0, 0.42 * s.beat)))
        .sum::<f64>()
        + bump(s.on(STOPS[2], -0.1)) * f64::from(s.b < 0.0);
    fx.pose(
        s.who,
        Pose {
            off: (off_.0, off_.1 - 0.35 * joy),
            lift: lift + 1.6 * joy,
            roll: roll + 24.0 * joy * if (s.b * 1.0).floor() as i64 % 2 == 0 { 1.0 } else { -1.0 },
            squash: -0.16 * fade(s.since(-2.5), 0.25) * f64::from(s.b >= -2.5),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

/// One picture of a reel, its middle at `at`, `k` times its size; `blurred` as it goes by; `you` is the enemy's colour.
fn fruit(fx: &mut Fx, s: &Strike, at: P3, roll: f64, k: f64, (what, blurred, you): (Fruit, bool, Col)) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k * if blurred { 1.5 } else { 1.0 }));
    match what {
        Fruit::You => {
            t.dot((0.0, 0.0), 0.56, you).flat();
            fx.tool(t);
            fx.ghost(1 - s.side, at, 0.55 * k, 1.0);
            return;
        }
        Fruit::Cherry => {
            t.taper(
                &smooth(&[(-0.24, -0.1), (-0.12, 0.3), (0.12, 0.5)], 3),
                0.05,
                0.05,
                LEAF,
            )
            .flat();
            t.taper(&smooth(&[(0.24, -0.16), (0.22, 0.2), (0.12, 0.5)], 3), 0.05, 0.05, LEAF)
                .flat();
            t.oval((0.32, 0.42), 0.2, 0.1, LEAF);
            t.dot((-0.24, -0.2), 0.25, CHERRY).dot((0.25, -0.26), 0.25, CHERRY);
        }
        Fruit::Bell => {
            t.dot((0.0, -0.42), 0.12, GOLD_LO);
            let half = [(0.0, 0.5), (0.2, 0.42), (0.28, 0.1), (0.32, -0.18), (0.48, -0.36)];
            let pts: Vec<P> = half
                .into_iter()
                .chain(half.into_iter().rev().map(|p| (-p.0, p.1)))
                .collect();
            t.slab(&pts, GOLD).metal();
        }
        Fruit::Lemon => {
            t.oval((0.0, 0.0), 0.44, 0.31, hex(0xffe23c));
            t.dot((0.44, 0.0), 0.11, hex(0xffe23c))
                .dot((-0.44, 0.0), 0.11, hex(0xffe23c));
            t.oval((-0.12, 0.12), 0.14, 0.06, WHITE).flat();
        }
        Fruit::Mat => {
            t.slab(
                &[(-0.42, -0.36), (0.36, -0.44), (0.44, 0.36), (-0.36, 0.44)],
                hex(0x8f8a80),
            );
            t.slab(
                &[(-0.31, -0.26), (0.26, -0.33), (0.33, 0.26), (-0.26, 0.33)],
                hex(0xfff8ea),
            )
            .flat();
        }
    }
    fx.tool(t);
}

/// A gold coin of the radius `r` at `at`, tilted by `face` round a line at the angle `way` (1 flat towards us, 0 on its
/// edge): a star on it, and nothing else.
fn coin(fx: &mut Fx, at: P3, way: f64, r: f64, face: f64) {
    let thin = face.abs().clamp(0.14, 1.0);
    let mut t = Tool::new(Place::facing(at, way).scaled(r, r * thin));
    t.oval((0.0, -0.16 * (1.0 - thin * thin) / thin.max(0.3)), 1.0, 1.0, GOLD_LO);
    t.oval((0.0, 0.0), 1.0, 1.0, GOLD_HI);
    t.oval((0.0, 0.0), 0.86, 0.86, GOLD_LO).flat();
    t.oval((0.0, 0.0), 0.78, 0.78, GOLD).metal();
    if thin > 0.3 && r > 0.5 {
        let star: Vec<P> = (0..10)
            .map(|i| {
                let a = PI / 2.0 + PI * f64::from(i) / 5.0;
                let q = if i % 2 == 0 { 0.56 } else { 0.25 };
                (q * cos(a), q * sin(a))
            })
            .collect();
        t.slab(&star, GOLD_HI).flat();
    }
    fx.tool(t);
}

/// Where each coin comes to lie: beside the ball it struck, on nobody.
fn lie(s: &Strike, coins: &[Blow]) -> Vec<P> {
    let all: Vec<P> = s.mates.iter().chain(&s.foes).map(|b| b.at).collect();
    let mut out: Vec<P> = Vec::new();
    for (i, b) in coins.iter().enumerate() {
        let n = i as u64;
        let mut best = (f64::INFINITY, b.at);
        for j in 0..14u64 {
            let a = b.way + PI + 0.45 * (j.div_ceil(2) as f64) * if j % 2 == 0 { 1.0 } else { -1.0 };
            let p = polar(
                b.at,
                a + 0.3 * rnd2(s.seed, 40 + n),
                2.5 + 0.7 * rnd(s.seed, 60 + n + 7 * j),
            );
            let near = |q: &P, room: f64| (room - dist(p, *q)).max(0.0);
            let mut costs = 0.1 * j as f64;
            costs += 9.0 * all.iter().map(|q| near(q, 2.2)).sum::<f64>();
            costs += 6.0 * out.iter().map(|q| near(q, 2.0)).sum::<f64>();
            if p.0 < 1.0 || p.0 > s.page.0 - 1.0 || p.1 < 1.0 || p.1 > s.page.1 - 1.0 {
                costs += 40.0;
            }
            if costs < best.0 {
                best = (costs, p);
            }
        }
        out.push(best.1);
    }
    out
}

/// One coin: out of the mouth, onto the ball, and off it to `rest`, where it wobbles and lies down.
fn pays(fx: &mut Fx, s: &Strike, place: &Place, b: &Blow, rest: P, i: usize) {
    let u = 1.0 + b.age / (FLIES * s.beat);
    if u <= 0.0 {
        return;
    }
    let from = place.point(MOUTH);
    let touch = polar(b.at, b.way + PI, if b.shielded { 1.8 } else { 1.0 } + 0.72 * COIN);
    if b.age < 0.0 {
        let at = along(from, touch, u);
        let way = angle(from, touch);
        fx.streaks(up(polar(at, way, -1.0), MID), way, 2.6, 0.8, GOLD_HI, 0.9);
        coin(
            fx,
            up(at, MID + 0.8),
            way + PI / 2.0,
            COIN * lerp(0.6, 1.0, u),
            cos(TAU * 1.25 * (1.0 - u)),
        );
        return;
    }
    let v = seg(b.age, 0.0, 0.42);
    let at = along(touch, rest, eo(v));
    let wobble = fade(b.age - 0.3, 0.75);
    let (way, face) = if v < 1.0 {
        (b.way + PI / 2.0 + 3.0 * v, cos(TAU * 1.5 * v))
    } else {
        (
            b.way + 26.0 * (1.0 - wobble),
            1.0 - 0.62 * wobble * (0.6 + 0.4 * cos(b.age * 30.0)),
        )
    };
    let h = if v < 1.0 { MID + 0.8 + 2.4 * bump(v) } else { 0.25 };
    coin(fx, up(at, h), way, COIN, face);
    fx.dust(rest, 0.9, seg(b.age, 0.42, 0.8), s.seed + i as u64);
}

/// The small coins of the heap: where each lies, from the ball's middle.
fn small_change() -> Vec<P> {
    let mut all = Vec::new();
    for (row, n) in [7, 6, 5, 3].into_iter().enumerate() {
        for i in 0..n {
            let x = 0.62 * (i as f64 - 0.5 * (n - 1) as f64);
            all.push((x, 1.42 - 0.44 * row as f64 + 0.05 * x.abs()));
        }
    }
    all
}

/// The last one pays it all out: the tray drops open, and a heap of small coins buries the ball up to the top of its glass.
fn heap(fx: &mut Fx, s: &Strike, place: &Place, b: &Blow) {
    if b.age < 0.0 {
        return;
    }
    let from = place.point(TRAY);
    for (i, p) in small_change().into_iter().enumerate() {
        let n = i as u64;
        let out = b.age - 0.010 * i as f64;
        if out < 0.0 {
            continue;
        }
        let u = seg(out, 0.0, 0.17);
        let to = (
            b.at.0 + p.0 + 0.08 * rnd2(s.seed, n),
            b.at.1 + p.1 + 0.06 * rnd2(s.seed, 30 + n),
        );
        let at = along(from, to, u);
        let hop = 0.12 * bump(seg(out, 0.17, 0.27));
        let face = if u < 1.0 { cos(14.0 * out + i as f64) } else { 0.86 };
        coin(
            fx,
            up((at.0, at.1 - 1.3 * bump(u) - hop), MID + 0.6 + 0.01 * i as f64),
            0.25 * rnd2(s.seed, 60 + n),
            0.44,
            face,
        );
    }
    fx.pose(
        b.ball,
        Pose {
            off: (0.04 * sin(s.t * 40.0) * fade(b.age, 0.6), 0.0),
            ..Pose::REST
        },
    );
}

/// There is nobody left to pay: the last coin spins on the bare mat until it falls over.
fn spins(fx: &mut Fx, s: &Strike, b: &Blow) {
    let t = b.age - 0.3;
    if t < 0.0 {
        return;
    }
    let u = seg(t, 0.0, 1.9 * s.beat);
    let mut k = cos(26.0 * t * (1.0 - 0.45 * u));
    let falls = ei(seg(u, 0.72, 1.0));
    if k.abs() < 0.14 {
        k = 0.14;
    }
    let at = up((b.at.0, b.at.1 - 0.8 * COIN * (1.0 - falls)), MID + 0.4);
    // (upright it turns about its own height, lying it shows its face)
    if falls < 0.5 {
        let mut t = Tool::new(Place::facing(at, 0.0).scaled(COIN * k, COIN * (1.0 - 0.5 * falls)));
        t.oval((0.0, 0.0), 1.0, 1.0, GOLD_HI);
        t.oval((0.0, 0.0), 0.86, 0.86, GOLD_LO).flat();
        t.oval((0.0, 0.0), 0.78, 0.78, GOLD).metal();
        fx.tool(t);
    } else {
        coin(fx, at, 0.0, COIN, 0.5 + 0.5 * falls);
    }
}

/// What stays: nobody gets to keep the money, but every coin has left its print, as when one rubs a coin through paper.
fn loose_change(fx: &mut Fx, s: &Strike) {
    let k = 0.62 * s.on(3.6, 3.9);
    if k <= 0.02 {
        return;
    }
    let lead = hex(0x6a4a2c);
    let mut pen = fx.stain();
    for (n, c) in lie(s, &paid(s)).into_iter().enumerate() {
        let turned = 1.3 * rnd2(s.seed, 90 + n as u64);
        let at = |a: f64, r: f64| polar(c, turned + a, r * COIN);
        pen.ring(c, 0.96 * COIN, 0.10, lead, k)
            .ring(c, 0.76 * COIN, 0.05, lead, k);
        for i in 0..20 {
            let a = TAU * f64::from(i) / 20.0;
            pen.line(at(a, 0.84), at(a, 0.93), 0.06, lead, k);
        }
        let point = |i: i32| at(PI * f64::from(i) / 5.0, if i % 2 == 0 { 0.56 } else { 0.25 });
        for i in 0..10 {
            pen.line(point(i), point(i + 1), 0.08, lead, k);
        }
    }
}

// ---- BELOW HEARING: there is a cellar under the page

/// Half as wide as the trapdoor is.
const HATCH: f64 = 2.35;
/// The beats the lever is thrown, the doors open, the ball falls, the doors are shut again and it comes down on them.
const CLUNK: f64 = -3.0;
const OPENS: f64 = -1.5;
const FALLS: f64 = -1.0;
const SHUTS: f64 = 1.3;
const LANDS: f64 = 2.0;

fn below_hearing(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let hit = s.blows.first();
    let c = hit.map_or_else(|| shot.at(1.0).0, |b| b.at);
    let line = angle(s.me, c);
    // the lever beside it
    let side = if s.me.1 < s.page.1 / 2.0 { 1.0 } else { -1.0 } * s.dir();
    let foot = off(s.me, line, 0.6, 2.3 * side);
    slot(fx, foot, c, eo(s.on(CLUNK, CLUNK + 0.7)), 1.0);
    lever(fx, s, foot, line);
    // the square draws itself round the enemy; it hops
    let drawn = s.on(CLUNK + 0.6, OPENS - 0.15);
    let open = if s.b < SHUTS {
        eo(s.on(OPENS, OPENS + 0.22))
    } else {
        1.0 - ei(s.on(SHUTS, SHUTS + 0.2))
    };
    trapdoor(fx, s, c, drawn, open);
    if let Some(b) = hit {
        falls(fx, s, b.ball, c);
    }
    let gone = s.since(0.0);
    if gone >= 0.0 {
        cellar(fx, s, c, gone);
    }
}

/// The floor lever: it comes up out of the page beside its ball, and is thrown over.
fn lever(fx: &mut Fx, s: &Strike, foot: P, line: f64) {
    let k = pop(s.on(-4.0, -3.65)) * (1.0 - ei(s.on(3.4, 3.9)));
    if k <= 0.05 {
        return;
    }
    let thrown = ei(s.on(CLUNK - 0.32, CLUNK)) - 0.08 * ring(s.since(CLUNK), 7.0, 0.35) * f64::from(s.b > CLUNK);
    let d = if cos(line) >= 0.0 { 1.0 } else { -1.0 };
    let lean = d * lerp(-0.75, 0.95, thrown);
    let mut t = Tool::new(Place::facing(up(foot, LOW), 0.0).scaled(k, k));
    t.bar(-0.95, -0.42, 0.95, 0.42, BRASS_LO)
        .metal()
        .bar(-0.6, -0.14, 0.6, 0.14, PIT)
        .flat();
    fx.tool(t);
    let mut t = Tool::new(Place::facing(up(foot, MID + 1.0), lean).scaled(k, k));
    t.taper(&[(0.0, 0.0), (0.0, 3.3)], 0.24, 0.18, OAK);
    t.bar(-0.3, 0.7, 0.3, 0.98, BRASS).metal();
    t.taper(&[(0.0, 3.1), (0.0, 4.1)], 0.3, 0.3, FELT)
        .dot((0.0, 4.2), 0.3, FELT);
    t.oval((-0.1, 3.7), 0.08, 0.3, FELT_HI).flat();
    fx.tool(t);
    let clunk = s.since(CLUNK);
    thud(fx, (foot.0 + 1.2 * d, foot.1), 1.2, clunk, s.seed + 2);
    fx.pose(
        s.who,
        Pose {
            off: (0.0, 0.0),
            roll: 14.0 * d * ring(clunk, 5.0, 0.4) * f64::from(clunk > 0.0),
            ..Pose::REST
        },
    );
}

/// The slot its rod runs along under the page, `u` of the way from the lever's `foot` to the ball at `c`.
fn slot(fx: &mut Fx, foot: P, c: P, u: f64, k: f64) {
    if u <= 0.02 {
        return;
    }
    let way = angle(foot, c);
    let far = (dist(foot, c) - HATCH).max(0.5);
    let to = polar(foot, way, far * u);
    let mut pen = fx.paper();
    pen.line(foot, to, 0.3, hex(0x8f7a5e), 0.8 * k)
        .line(foot, to, 0.17, PIT, 0.95 * k);
    if u < 1.0 {
        // the rod's brass end, rattling along
        let mut t = Tool::new(Place::facing(up(to, LOW), way));
        t.bar(-0.7, -0.15, 0.25, 0.15, BRASS)
            .metal()
            .dot((0.25, 0.0), 0.2, BRASS_HI);
        fx.tool(t);
        fx.puff(
            up(polar(foot, way, far * (u - 0.1).max(0.0)), 0.4),
            0.5,
            hex(0xefe4cc),
            0.4,
            7,
        );
    }
}

/// The trapdoor round the ball at `c`: its outline `drawn` of the way round, its two doors `open` of theirs, and what one
/// sees between them. It takes the ball's mat with it, so it lies over it; at the end it lets the mat be seen again.
fn trapdoor(fx: &mut Fx, s: &Strike, c: P, drawn: f64, open: f64) {
    if drawn <= 0.0 {
        return;
    }
    let left = 1.0 - eio(s.on(3.6, 4.3));
    if s.b < OPENS {
        let corners = [
            (-HATCH, -HATCH),
            (HATCH, -HATCH),
            (HATCH, HATCH),
            (-HATCH, HATCH),
            (-HATCH, -HATCH),
        ];
        let corner = |i: usize| (c.0 + corners[i].0, c.1 + corners[i].1);
        let mut pen = fx.paper();
        for i in 0..4 {
            let u = seg(drawn * 4.0, i as f64, i as f64 + 1.0);
            if u > 0.0 {
                pen.line(corner(i), along(corner(i), corner(i + 1), u), 0.2, PIT, 0.95);
            }
        }
        if drawn >= 1.0 {
            pen.line((c.0, c.1 - HATCH), (c.0, c.1 + HATCH), 0.16, PIT, 0.95);
        }
        return;
    }
    if open > 0.0 {
        // the shaft: beams at its edge, black below
        let square = |r: f64, y: f64| {
            [
                (c.0 - r, c.1 - r + y),
                (c.0 + r, c.1 - r + y),
                (c.0 + r, c.1 + r),
                (c.0 - r, c.1 + r),
            ]
        };
        let mut t = Tool::new(Place::page(LOW));
        t.slab(&square(HATCH, 0.0), UMBER).flat();
        t.slab(&square(HATCH - 0.28, 0.2), mix(UMBER, PIT, 0.6)).flat();
        t.slab(&square(HATCH - 0.5, 0.5), PIT).flat();
        let glow = fade(s.since(0.0), 1.1) * f64::from(s.b >= 0.0);
        if glow > 0.0 {
            t.slab(&square(HATCH - 0.28, 0.2), FIRE[1]).flat().glass(glow);
            t.slab(&square(HATCH - 0.9, 0.6), FIRE[2]).flat().glass(glow);
        }
        fx.tool(t);
    }
    for side in [-1.0, 1.0] {
        door(fx, c, side, open, s.on(0.0, 0.2), left);
    }
}

/// One of its doors (`side` -1 the left one), hinged at the outer edge, `open` of the way: four boards and two brass
/// straps, `burnt` along the middle, and `left` of it to be seen.
fn door(fx: &mut Fx, c: P, side: f64, open: f64, burnt: f64, left: f64) {
    if left <= 0.02 {
        return;
    }
    let wide = HATCH * cos(open * PI * 0.94);
    let h = if open > 0.05 && open < 0.95 { MID + 0.4 } else { LOW };
    let mut t = Tool::new(Place::page(h));
    let x = |v: f64| c.0 + side * (HATCH - wide * v);
    let y = |v: f64| c.1 - HATCH + 2.0 * HATCH * v;
    t.slab(
        &[(x(0.0), y(0.0)), (x(1.0), y(0.0)), (x(1.0), y(1.0)), (x(0.0), y(1.0))],
        OAK,
    )
    .glass(left);
    for i in 1..4 {
        let v = f64::from(i) / 4.0;
        t.taper(&[(x(v), y(0.02)), (x(v), y(0.98))], 0.035, 0.035, UMBER)
            .flat()
            .glass(left);
    }
    if burnt > 0.0 {
        t.slab(
            &[(x(0.72), y(0.0)), (x(1.0), y(0.0)), (x(1.0), y(1.0)), (x(0.8), y(1.0))],
            mix(OAK, INK, 0.75),
        )
        .flat()
        .glass(0.8 * burnt * left);
    }
    for v in [0.2, 0.8] {
        t.taper(&[(x(-0.02), y(v)), (x(0.62), y(v))], 0.17, 0.12, BRASS)
            .metal()
            .glass(left);
        t.dot((x(0.0), y(v)), 0.24, BRASS_HI).glass(left);
    }
    fx.tool(t);
}

/// What the enemy does: it hops as the line runs round it, hangs in the air for a moment, looks down, is gone; comes up
/// again bigger than it ever was, turns over twice, and lands on the doors.
fn falls(fx: &mut Fx, s: &Strike, ball: usize, c: P) {
    if s.b < OPENS {
        fx.pose(
            ball,
            Pose {
                lift: 0.5 * bump(s.on(CLUNK + 0.7, CLUNK + 1.0)),
                ..Pose::REST
            },
        );
        return;
    }
    if s.b < 0.0 {
        let u = ei(s.on(FALLS, FALLS + 0.55));
        let looks = sin(TAU * 1.5 * s.on(OPENS + 0.15, FALLS)) * f64::from(s.b < FALLS);
        fx.pose(
            ball,
            Pose {
                size: lerp(1.0, 0.1, u),
                roll: 22.0 * looks + 200.0 * u,
                ..Pose::REST
            },
        );
        // the dark closes over it
        if u > 0.05 {
            let mut t = Tool::new(Place::page(MID + 0.1));
            t.dot(c, lerp(1.0, 0.3, u), PIT).flat().glass((1.3 * u).min(1.0));
            fx.tool(t);
        }
        fx.puff(up(c, 0.6), 1.4, hex(0xb9a48c), s.on(FALLS + 0.55, FALLS + 1.3), s.seed);
        return;
    }
    let u = s.on(0.0, LANDS);
    let after = s.since(LANDS);
    let bounce = 0.6 * bump(seg(after, 0.0, 0.2)) + 0.2 * bump(seg(after, 0.2, 0.32));
    fx.pose(
        ball,
        Pose {
            size: 1.0 - 0.12 * fade(after, 0.12) * f64::from(after >= 0.0),
            lift: 7.5 * bump(u) + bounce,
            roll: 720.0 * u,
            ..Pose::REST
        },
    );
    thud(fx, c, 2.0, after, s.seed + 9);
    // and it smokes
    for i in 0..5 {
        let i_ = f64::from(i);
        let v = (0.55 * s.age + 0.2 * i_).rem_euclid(1.0);
        if (0.1..3.9).contains(&s.b) {
            let at = (c.0 + 0.4 * sin(5.0 * i_ + 2.0 * s.age) + 0.3 * v, c.1 - 0.5 - 1.7 * v);
            fx.puff(
                up(at, MID + 0.6 + 7.0 * bump(u)),
                0.42 + 0.3 * v,
                SMOKE_LO,
                v,
                s.seed + 50 + i as u64,
            );
        }
    }
}

/// The cellar going off, `gone` seconds after: the page is lit from below, fire and brown smoke and boards come up out of
/// the hole.
fn cellar(fx: &mut Fx, s: &Strike, c: P, gone: f64) {
    // (it grows for some frames: all at once it would make the whole picture flash)
    let glow = eio(seg(gone, -0.02, 0.17)) * fade(gone, 1.2);
    fx.pool(c, 6.0, FIRE[1], 0.75 * glow);
    fx.lit(up(c, 1.2), FIRE[1], 1.1 * glow, 5.0);
    fx.ripple(c, 2.0 + 15.0 * gone, 2.0, 3.0, 1.1 * fade(gone, 0.8));
    // light through the cracks round the hole
    for i in 0..12u64 {
        let a = TAU * (i as f64 + 0.6 * rnd(s.seed, i)) / 12.0;
        let long = (2.0 + 3.4 * rnd(s.seed, 20 + i)) * eo(seg(gone, 0.0, 0.18));
        let p = polar(c, a, HATCH + 0.2);
        fx.light()
            .stroke(&[p, polar(p, a, long)], 0.5, 0.04, FIRE[1], 0.75 * glow);
    }
    // it goes off in the middle, and then in its four corners, one after the other: the fire rolls through the cellar (and
    // all of it at once would make the whole picture flash)
    let fire = [SMOKE_LO, FIRE[1], FIRE[2]];
    fx.boom(up(c, LOW), 2.4, gone, fire, s.seed);
    for (i, (x, y)) in [(-1.8, 1.6), (1.8, -1.6), (1.7, 1.7), (-1.7, -1.7)]
        .into_iter()
        .enumerate()
    {
        let late = gone - 0.08 * (i + 1) as f64;
        fx.boom(up((c.0 + x, c.1 + y), LOW), 2.1, late, fire, s.seed + 5 + i as u64);
    }
    for i in 0..6u64 {
        let v = seg(gone, 0.05 * i as f64, 0.62 + 0.05 * i as f64);
        let at = polar(c, TAU * (i as f64 + rnd(s.seed, 30 + i)) / 6.0, 1.4 + 2.4 * eo(v));
        fx.puff(
            up((at.0, at.1 - 0.8 * v), LOW + 1.0 + 2.0 * v),
            0.8 + 0.7 * v,
            SMOKE_LO,
            v,
            s.seed + 60 + i,
        );
    }
    // boards
    for i in 0..7u64 {
        let u = seg(gone, 0.0, 0.9 + 0.35 * rnd(s.seed, 70 + i));
        let left = 1.0 - ei(seg(s.b, 3.4, 4.2));
        let a = TAU * (i as f64 + 0.5 * rnd(s.seed, 80 + i)) / 7.0;
        let at = polar(c, a, 1.0 + (2.6 + 2.6 * rnd(s.seed, 90 + i)) * eo(u));
        let h = LOW + 6.0 * bump(u);
        let mut t = Tool::new(Place::facing(up(at, h), a + 9.0 * rnd2(s.seed, 100 + i) * u).scaled(left, left));
        t.bar(-0.95, -0.2, 0.95, 0.2, if i % 2 == 0 { OAK } else { OAK_HI });
        t.dot((0.7, 0.0), 0.06, INK).flat().dot((-0.7, 0.0), 0.06, INK).flat();
        if left > 0.05 {
            fx.tool(t);
        }
    }
    fx.embers(up(c, 1.5), None, gone, 0.9, 14, 9.0, FIRE[1], s.seed);
}

/// What stays: the trapdoor, shut, burnt along its middle, and the slot that leads back to where the lever stood.
fn boarded_up(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first() else { return };
    let k = eio(s.on(3.6, 4.2));
    if k <= 0.02 {
        return;
    }
    let c = s.blows.first().map_or(m.at, |b| b.at);
    let side = if s.me.1 < s.page.1 / 2.0 { 1.0 } else { -1.0 } * s.dir();
    let foot = off(s.me, angle(s.me, c), 0.6, 2.3 * side);
    slot(fx, foot, c, 1.0, 0.55 * k);
    let mut pen = fx.paper();
    let r = HATCH;
    let square = |r: f64| {
        [
            (c.0 - r, c.1 - r),
            (c.0 + r, c.1 - r),
            (c.0 + r, c.1 + r),
            (c.0 - r, c.1 + r),
        ]
    };
    pen.poly(&square(r + 0.1), mix(UMBER, INK, 0.4), 0.9 * k)
        .poly(&square(r), hex(0x9a7a58), 0.95 * k);
    for i in 1..8 {
        let x = c.0 - r + 2.0 * r * f64::from(i) / 8.0;
        let w = if i == 4 { 0.16 } else { 0.07 };
        pen.line((x, c.1 - r), (x, c.1 + r), w, UMBER, 0.85 * k);
    }
    pen.oval(c, 0.85, 1.05 * r, 0.0, mix(UMBER, INK, 0.5), 0.5 * k);
    for (x, d) in [(-r, 1.0), (r, -1.0)] {
        for y in [-0.6 * r, 0.6 * r] {
            pen.line(
                (c.0 + x, c.1 + y),
                (c.0 + x + 1.2 * d, c.1 + y),
                0.26,
                hex(0xa8843c),
                0.9 * k,
            );
        }
    }
}
