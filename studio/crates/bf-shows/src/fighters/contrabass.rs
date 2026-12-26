//! CONTRABASS's show ([`Show`]): its four attacks as Bar Fight's page draws them.
//!
//! - Ordinary, Walking bass (steps, plain hit): a walking line.
//! - LV2, SLAP BASS (big ring): a slap that rings out where it lands.
//! - LV3, DOUBLE TIME (2 shots): the big top: an elephant trots on the ball, a step on every eighth.
//! - LOW, THE ELEPHANT (wave): an elephant stampedes across the enemy side.
//!
//! There is an elephant in the room, and for most of the video nobody says so: it arrives piece by piece. What is drawn:
//! first only its legs, from above the picture (they sneak up in slippers with a rabbit's face, and one of these stays on
//! the enemy's head; or tread on him with a bare foot, and he sticks to the sole like chewing gum; or come on a roller skate
//! and cannot brake); then its trunk, with a red bat in it, on which the enemy bounces on a rubber band until the band snaps
//! and he comes down on its nose; then all of it, from the side, in a paper hat: it trots up, tries the ball with one foot,
//! leaps, and trots on the ball until the ball shoots out from under it like soap; and at last from above, with a blanket
//! on: it tramples the enemy's half and runs off the page, because behind it comes a mouse.

use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    smooth, turn,
};
use bf_picture::page::strike::{
    Act, Blow, Col, Fx, Hit, HitKind, INK, LOW, MID, Place, Pose, SCRAP, Shot, Show, Strike, Tool, WHITE, hex, mix, up,
};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(walking).marks(trodden).hit(STOMP),
    lv2: Act::new(slap).marks(crease).hit(SLAP),
    lv3: Act::new(big_top).marks(paper_hat).hit(TRODDEN_ON),
    low: Act::new(stampede).marks(trampled).hit(STOMP),
    wears: None,
};

/// A foot from above: dust, and no star. The ball is pressed flat by the show itself.
const STOMP: Hit = Hit {
    star: 0.0,
    chips: 0.5,
    jolt: 0.0,
    ..Hit::FULL
};

/// The slap of something wet and heavy.
const SLAP: Hit = Hit {
    chips: 0.6,
    ..Hit::FULL
};

/// All its weight from above: light, dust, and no star; the show presses the ball itself.
const TRODDEN_ON: Hit = Hit {
    star: 0.0,
    light: 0.7,
    chips: 0.5,
    dust: 0.6,
    jolt: 0.0,
    ..Hit::FULL
};

/// Its hide, where it lies in the shade and where the lamp falls on it; ivory; the inside of its ears.
const HIDE: Col = hex(0x9a96aa);
const SHADE: Col = hex(0x6c6880);
const PALE: Col = hex(0xbcb8cc);
const IVORY: Col = hex(0xf8f0d6);
const PINK: Col = hex(0xd8929e);
/// What it wears: the contrabass's steel blue, and gold.
const STEEL: Col = hex(0x3f66c0);
const STEEL_HI: Col = hex(0x5f8ae6);
const GOLD: Col = hex(0xecbe54);

// ---- footprints

/// The outline of a sole round `c`, `r` out, its toes towards `way`.
fn sole(c: P, r: f64, way: f64) -> Vec<P> {
    (0..22)
        .map(|i| TAU * f64::from(i) / 22.0)
        .map(|a| off(c, way, 1.04 * r * cos(a), 0.96 * r * sin(a)))
        .collect()
}

/// The outline of toenail `i` of 4 before that sole.
fn nail(c: P, r: f64, way: f64, i: u32) -> Vec<P> {
    let a = way + (f64::from(i) - 1.5) * 0.52;
    let p = polar(c, a, 1.2 * r);
    (0..12)
        .map(|j| TAU * f64::from(j) / 12.0)
        .map(|t| off(p, a, 0.2 * r * cos(t), 0.26 * r * sin(t)))
        .collect()
}

/// An elephant's footprint pressed into the paper at `c`, `k` deep: a round sole, four toenails, a few creases.
fn footprint(fx: &mut Fx, c: P, r: f64, way: f64, k: f64) {
    if k <= 0.03 {
        return;
    }
    fx.press(&sole(c, r, way), k);
    for i in 0..4 {
        let toe = nail(c, r, way, i);
        fx.press(&toe, k);
        fx.stain().poly(&toe, PRESSED, 0.75 * k);
    }
    // the paper stands up round it: a light edge, so that one sees whose foot it is
    let mut pen = fx.paper();
    let closed = |mut pts: Vec<P>| {
        pts.push(pts[0]);
        pts
    };
    pen.stroke(&closed(sole(c, 1.03 * r, way)), 0.08, 0.08, SCRAP, 0.75 * k);
    for i in 0..4 {
        pen.stroke(&closed(nail(c, r, way, i)), 0.07, 0.07, SCRAP, 0.75 * k);
    }
    let mut pen = fx.stain();
    for (at, long) in [(-0.45, 0.5), (0.0, 0.62), (0.4, 0.45)] {
        let p = off(c, way, at * r, 0.0);
        let line = [
            off(p, way, 0.1 * r, -long * r),
            off(p, way, -0.06 * r, 0.0),
            off(p, way, 0.1 * r, long * r),
        ];
        pen.stroke(&smooth(&line, 4), 0.07, 0.07, PRESSED, 0.8 * k);
    }
}

/// Paper where something hard has pressed it.
const PRESSED: Col = hex(0x9a8262);

/// The shadow of the foot that comes down on `c`: wide and faint first, then close and dark, and by its toes one sees
/// whose it is. It goes as the foot is lifted. `down` is how far it has come down, `lifted` how far it is up again.
fn looming(fx: &mut Fx, c: P, r: f64, way: f64, down: f64, lifted: f64) {
    let a = (0.08 + 0.4 * down) * (1.0 - lifted) * seg(down, 0.0, 0.2);
    let wide = r * lerp(1.6, 1.0, ei(down)) * (1.0 + 0.4 * lifted);
    let mut pen = fx.stain();
    for (k, a) in [(1.1, 0.45 * a), (1.0, a)] {
        pen.poly(&sole(c, wide * k, way), GLOOM, a);
        for i in 0..4 {
            pen.poly(&nail(c, wide * k, way, i), GLOOM, a);
        }
    }
}

/// A shadow on the paper.
const GLOOM: Col = hex(0x43384e);

/// The dust a foot of the size `r` throws up all round it, `age` seconds after it came down, and a few scraps.
fn pounded(fx: &mut Fx, c: P, r: f64, age: f64, seed: u64) {
    if !(0.0..0.8).contains(&age) {
        return;
    }
    let out = eo(seg(age, 0.0, 0.5));
    for i in 0..12u64 {
        let a = TAU * (i as f64 + 0.7 * rnd(seed, i)) / 12.0;
        let far = r * (1.18 + (0.5 + 0.3 * rnd(seed, 20 + i)) * out);
        let big = (0.42 + 0.3 * rnd(seed, 40 + i)) * (0.6 + 0.4 * r / 2.0);
        fx.puff(
            up(polar(c, a, far), LOW),
            big,
            DUSTY,
            seg(age, -0.03, 0.55 + 0.25 * rnd(seed, 60 + i)),
            seed + i,
        );
    }
    fx.scraps(up(c, 0.3), age, 0.7, 5, 6.0 + r, SCRAP, seed + 1);
}

/// Whoever stands within a few balls of the thump at `c` hops, `age` seconds after it.
fn hop(fx: &mut Fx, s: &Strike, c: P, age: f64, but: Option<usize>) {
    let u = seg(age, 0.0, 0.32);
    if age < 0.0 || u >= 1.0 {
        return;
    }
    for one in s.foes.iter().chain(&s.mates).filter(|one| Some(one.ball) != but) {
        let near = 1.0 - seg(dist(one.at, c), 1.5, 7.0);
        fx.pose(
            one.ball,
            Pose {
                lift: 0.9 * near * bump(u),
                roll: 7.0 * near * sin(TAU * u) * if one.at.0 > c.0 { 1.0 } else { -1.0 },
                ..Pose::REST
            },
        );
    }
}

/// One heavy step on `c` at the beat `on`: what comes before it, the thump, and the print it leaves for `stays` beats.
#[allow(clippy::too_many_arguments)] // a step's own numbers
fn step(fx: &mut Fx, s: &Strike, c: P, r: f64, way: f64, on: f64, stays: f64, seed: u64) {
    let age = s.since(on);
    let down = seg(s.b, on - 0.6, on);
    let lifted = eo(seg(s.b, on + 0.4, on + 0.75));
    let left = 1.0 - seg(s.b, on + stays, on + stays + 1.0);
    if s.b >= on {
        footprint(fx, c, r, way, left * eo(seg(age, -0.03, 0.03)));
    }
    if lifted < 1.0 {
        looming(fx, c, r, way, down, lifted);
    }
    if age >= 0.0 {
        pounded(fx, c, r, age, seed);
        fx.ripple(c, r + 11.0 * age, 1.5, 2.0, 0.42 * fade(age, 0.55));
        hop(fx, s, c, age, None);
    }
}

// ---- Walking bass: one sees its legs, and never whose they are

/// Its legs, and what it has on its feet.
const LEG: Col = hex(0xc0bad0);
const BUNNY: Col = hex(0xff9cc6);
const FLUFF: Col = hex(0xfff4fa);
const NOSE: Col = hex(0xe0457c);
const GUM: Col = hex(0xff7fb4);
const ROLLER: Col = hex(0xffd23a);
/// How far up a leg is out of the picture.
const OUT: f64 = 13.0;
/// How big its feet are, in the prints they leave.
const FOOT: f64 = 1.75;

/// One of its legs: where its sole's middle comes down on the page, how far over that it is (up the page), how far the leg
/// leans, and how it is pressed (0 as it is, 0.1 a tenth flatter).
#[derive(Clone, Copy)]
struct Leg {
    at: P,
    over: f64,
    lean: f64,
    press: f64,
}

impl Leg {
    /// Its own page: the sole's middle at 0, up along the leg.
    fn place(&self, more: f64) -> Place {
        let p = (
            self.at.0 + self.over * sin(self.lean),
            self.at.1 - self.over * cos(self.lean),
        );
        Place::facing(up(p, MID + 0.9 + more), self.lean).scaled(1.0 + 0.6 * self.press, 1.0 - self.press)
    }

    /// The leg itself, as thick as a tree, and its foot: a round sole and four toenails.
    fn draw(&self, fx: &mut Fx) {
        if self.over > OUT {
            return;
        }
        let mut t = Tool::new(self.place(0.0));
        shank(&mut t, 0.0, 0.7);
        let foot = [
            (-1.62, 0.0),
            (-1.78, 0.42),
            (-1.52, 1.10),
            (-1.22, 1.62),
            (1.22, 1.62),
            (1.52, 1.10),
            (1.78, 0.42),
            (1.62, 0.0),
        ];
        t.slab(&foot, LEG);
        t.taper(&[(-1.15, 1.42), (0.0, 1.24), (1.15, 1.42)], 0.05, 0.05, INK)
            .flat()
            .glass(0.34);
        for i in 0..4 {
            let x = -1.14 + 0.76 * f64::from(i);
            t.oval((x, 0.32), 0.36, 0.40, INK).flat();
            t.oval((x, 0.30), 0.28, 0.32, IVORY).flat();
        }
        fx.tool(t);
    }

    /// The same in a pink slipper with a rabbit's face, that looks to `look` with its eyes `wide` open, its ears `flop`
    /// to the side. `foot` in it, or nobody's foot any more.
    fn slippered(&self, fx: &mut Fx, foot: bool, look: P, wide: f64, flop: f64) {
        if self.over > OUT {
            return;
        }
        if foot {
            let mut t = Tool::new(self.place(0.0));
            shank(&mut t, 0.0, 0.9);
            fx.tool(t);
        }
        let mut t = Tool::new(self.place(0.05));
        // the fluff round the ankle, the slipper, its sole
        for x in [-1.12, -0.56, 0.0, 0.56, 1.12] {
            t.dot((x, 1.62 + 0.10 * (1.2 - x * x)), 0.44, FLUFF);
        }
        t.slab(
            &smooth(
                &[
                    (-1.75, 0.10),
                    (-1.98, 0.62),
                    (-1.62, 1.36),
                    (-0.80, 1.68),
                    (0.0, 1.72),
                    (0.80, 1.68),
                    (1.62, 1.36),
                    (1.98, 0.62),
                    (1.75, 0.10),
                ],
                3,
            ),
            BUNNY,
        );
        t.slab(&[(-1.78, -0.10), (1.78, -0.10), (1.84, 0.16), (-1.84, 0.16)], FLUFF);
        // its ears: long, and they do as they like
        for side in [-1.0, 1.0] {
            let bend = 0.22 * side + flop;
            let tip = |r: f64, w: f64| -> Vec<P> {
                let root = (0.62 * side, 1.42);
                let mid = (root.0 + 0.55 * bend, root.1 + 0.9);
                let end = (root.0 + 1.9 * bend, root.1 + 2.05 - 0.55 * bend * bend);
                let line = smooth(&[root, mid, end], 5);
                let n = line.len() - 1;
                let edge = |k: f64| -> Vec<P> {
                    (0..=n)
                        .map(|i| {
                            let a = angle(line[i.max(1) - 1], line[i.max(1)]);
                            let u = i as f64 / n as f64;
                            off(line[i], a, 0.0, k * w * (0.62 + 1.1 * u - 1.35 * u * u * u))
                        })
                        .collect()
                };
                let mut pts = edge(r);
                pts.extend(edge(-r).into_iter().rev());
                pts
            };
            t.slab(&tip(1.0, 0.56), INK).flat();
            t.slab(&tip(1.0, 0.47), BUNNY);
            t.slab(&tip(1.0, 0.24), FLUFF).flat();
        }
        // its face
        for side in [-1.0, 1.0] {
            let eye = (0.66 * side, 0.98);
            if wide < 0.2 {
                // screwed up: > <
                let pts = [
                    (eye.0 + 0.28 * side, eye.1 + 0.26),
                    (eye.0 - 0.22 * side, eye.1),
                    (eye.0 + 0.28 * side, eye.1 - 0.26),
                ];
                t.taper(&pts, 0.085, 0.085, INK).flat();
            } else {
                t.oval(eye, 0.38, 0.42 * wide.max(0.75), INK).flat();
                t.oval(eye, 0.30, 0.34 * wide.max(0.75), WHITE).flat();
                t.dot((eye.0 + 0.13 * look.0, eye.1 + 0.13 * look.1), 0.15, INK).flat();
            }
            for y in [-0.12, 0.10] {
                t.taper(
                    &[(0.42 * side, 0.50 + 0.5 * y), (1.35 * side, 0.52 + 1.6 * y)],
                    0.045,
                    0.03,
                    INK,
                )
                .flat();
            }
        }
        t.slab(&[(-0.24, 0.20), (0.24, 0.20), (0.22, 0.52), (-0.22, 0.52)], INK)
            .flat();
        t.slab(&[(-0.17, 0.25), (-0.02, 0.25), (-0.02, 0.5), (-0.17, 0.5)], WHITE)
            .flat();
        t.slab(&[(0.02, 0.25), (0.17, 0.25), (0.17, 0.5), (0.02, 0.5)], WHITE)
            .flat();
        t.slab(&[(-0.27, 0.72), (0.27, 0.72), (0.0, 0.46)], NOSE).flat();
        fx.tool(t);
    }

    /// The same on a red roller skate that looks to `dir`, its wheels turned by `rolled`; `foot` in it, or nobody's.
    fn skating(&self, fx: &mut Fx, foot: bool, dir: f64, rolled: f64) {
        if self.over > OUT {
            return;
        }
        let place = |more: f64| self.place(more).scaled(dir, 1.0);
        if foot {
            let mut t = Tool::new(place(0.0));
            shank(&mut t, -0.42, 2.1);
            fx.tool(t);
        }
        let mut t = Tool::new(place(0.05));
        // the wheels, the plate they hang on
        for x in [-1.02, 1.42] {
            t.dot((x, 0.46), 0.60, INK).flat();
            t.dot((x, 0.46), 0.52, ROLLER);
            t.dot((x, 0.46), 0.22, WHITE).flat();
            t.dot(polar((x, 0.46), -rolled, 0.34), 0.10, INK).flat();
        }
        t.bar(-1.60, 0.86, 2.05, 1.10, WHITE);
        // the boot, its cuff, its laces, a stripe
        t.slab(
            &smooth(
                &[
                    (-1.60, 1.10),
                    (-1.68, 1.80),
                    (-1.62, 2.75),
                    (0.78, 2.75),
                    (0.86, 2.10),
                    (1.70, 1.92),
                    (2.18, 1.50),
                    (2.10, 1.10),
                ],
                2,
            ),
            HAT,
        );
        t.slab(&[(-1.70, 2.55), (0.88, 2.55), (0.88, 2.95), (-1.70, 2.95)], FLUFF);
        t.slab(&[(-1.28, 1.10), (-0.70, 1.10), (-0.16, 2.55), (-0.74, 2.55)], WHITE)
            .flat();
        for i in 0..3 {
            let (x, y) = (0.42 + 0.34 * f64::from(i), 2.34 - 0.26 * f64::from(i));
            t.taper(&[(x - 0.22, y - 0.30), (x + 0.22, y + 0.04)], 0.075, 0.075, WHITE)
                .flat();
        }
        fx.tool(t);
    }
}

/// The leg of an elephant on `t`, its middle at `x`, from the height `y` up out of the picture: pale, with folds.
fn shank(t: &mut Tool, x: f64, y: f64) {
    t.taper(&[(x, y), (x, y + 3.0), (x, y + 17.0)], 1.24, 1.95, LEG);
    for (i, up_) in [2.1, 2.5, 3.9, 5.7, 6.1].into_iter().enumerate() {
        let r = 1.0 + 0.05 * up_;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        t.taper(
            &smooth(
                &[
                    (x - side * r, up_ + 0.14),
                    (x - side * 0.4 * r, up_ - 0.06),
                    (x + side * 0.15 * r, up_ - 0.04),
                ],
                3,
            ),
            0.05,
            0.03,
            INK,
        )
        .flat()
        .glass(0.34);
    }
}

/// How far its legs lean, so that they stand on `c` and stand before nobody else: toward the side it comes from.
fn leans(s: &Strike, c: P) -> f64 {
    let free = |lean: f64| {
        let axis = (sin(lean), -cos(lean));
        (s.foes.iter().chain(&s.mates))
            .filter(|b| dist(b.at, c) > 0.5)
            .map(|b| {
                let q = (b.at.0 - c.0, b.at.1 - c.1);
                let up_ = q.0 * axis.0 + q.1 * axis.1;
                if up_ < 0.5 {
                    9.0
                } else {
                    (q.0 * axis.1 - q.1 * axis.0).abs()
                }
            })
            .fold(9.0, f64::min)
    };
    let d = -s.dir();
    [0.22, 0.42, 0.06, 0.62, -0.18]
        .into_iter()
        .map(|a| a * d)
        .find(|&a| free(a) > 2.6)
        .unwrap_or(0.62 * d)
}

/// The turn, one of three: it sneaks up in slippers, and has lost one on the enemy's head; it treads on him and has him under
/// its sole like chewing gum; it comes on a roller skate and cannot brake.
fn walking(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let first = s.b - shot.gone / s.beat;
    let hit = s.blows.first();
    let c = hit.map_or(shot.at(1.0).0, |b| b.at);
    // it stands up beside its ball, which cannot see whose they are either
    let nerves = s.on(-4.0, -3.4) * (1.0 - s.on(-2.0, -1.0));
    fx.pose(
        s.who,
        Pose {
            off: (0.05 * nerves * sin(s.t * 60.0), 0.0),
            ..Pose::REST
        },
    );
    // the enemy feels it come
    if let Some(b) = hit.filter(|_| s.age < 0.0) {
        let fear = s.on(-2.0, 0.0);
        fx.pose(
            b.ball,
            Pose {
                off: (0.09 * fear * sin(s.t * 75.0), 0.0),
                size: 1.0 - 0.07 * fear,
                ..Pose::REST
            },
        );
    }
    let left = hit.filter(|b| !b.popped && !b.shielded);
    let walk = Walk {
        c,
        lean: leans(s, c),
        steps: goes_up(shot, c, first),
        left,
        gone: hit.is_some_and(|b| b.popped),
    };
    match s.nth % 3 {
        0 => in_slippers(fx, s, &walk),
        1 => barefoot(fx, s, &walk),
        _ => on_a_skate(fx, s, &walk),
    }
}

/// A walk over the page: whom it treads on (its middle), how the legs lean, the steps before, and the ball if it is still one.
struct Walk<'a> {
    c: P,
    lean: f64,
    steps: Vec<Step>,
    left: Option<&'a Blow>,
    gone: bool,
}

/// A step: the beat it comes down on, where, and which way its toes look.
type Step = (f64, P, f64);

/// Up to the enemy at `end`: a step a beat from the beat `first` on, left and right of the way.
fn goes_up(shot: &Shot, end: P, first: f64) -> Vec<Step> {
    let n = (-first).round().max(1.0) as u32;
    let near = (2.5 / shot.len.max(1.0)).min(0.6);
    (0..n)
        .map(|k| {
            let u = f64::from(k) / f64::from(n);
            let (p, way) = shot.at(lerp(near, 1.0, u));
            let side = if k.is_multiple_of(2) { 0.8 } else { -0.8 };
            // (the last one before him stands well clear of him)
            let p = off(p, way, 0.0, side);
            let far = dist(p, end);
            let p = if far < 3.9 {
                along(end, p, 3.9 / far.max(0.1))
            } else {
                p
            };
            (first + f64::from(k), p, way)
        })
        .collect()
}

/// Trodden on: the ball of the blow `b` flat under a sole, `k` of the way (1 flat), moved by `by`.
fn under_the_sole(fx: &mut Fx, b: &Blow, k: f64, by: P, roll: f64) {
    fx.pose(
        b.ball,
        Pose {
            off: (by.0, by.1 + 0.42 * k),
            size: 1.0 + 0.27 * k,
            squash: -0.48 * k,
            way: PI / 2.0,
            roll,
            white: 0.7 * fade(b.now, 0.12),
            ..Pose::REST
        },
    );
}

/// How high over the ball's middle a sole stands that presses it flat, and one that stands on it.
const ON_FLAT: f64 = 0.12;
const ON_ROUND: f64 = 0.78;

/// It sneaks up on tiptoe, in slippers with a rabbit's face, and on the one puts its foot down on him. It goes on, and has lost
/// the slipper: he has it on his head. The bare foot comes back and feels about for it with its toes; and finds it.
fn in_slippers(fx: &mut Fx, s: &Strike, w: &Walk) {
    const LIFTS: f64 = 0.85;
    const TAPS: [f64; 2] = [1.75, 2.15];
    const FINDS: f64 = 2.65;
    let d = s.dir();
    for (k, (on, p, _)) in w.steps.iter().enumerate() {
        let goes = ei(seg(s.b, on + 1.1, on + 1.55));
        if s.b < on - 1.0 || goes >= 1.0 {
            continue;
        }
        let comes = 1.0 - eo(seg(s.b, on - 1.0, on - 0.3));
        let hangs = 1.0 - eio(seg(s.b, on - 0.22, *on));
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        Leg {
            at: *p,
            over: OUT * (comes + goes) + 0.9 * hangs,
            lean: w.lean,
            press: 0.10 * ring(s.since(*on), 2.4, 0.4),
        }
        .slippered(
            fx,
            true,
            (d, -0.2),
            1.0,
            0.35 * side * bump(comes) + 0.25 * ring(s.since(*on), 2.0, 0.6),
        );
        for i in 0..4u64 {
            let x = if i % 2 == 0 { 1.0 } else { -1.0 } * (1.7 + 0.5 * (i / 2) as f64);
            fx.puff(
                up((p.0 + x, p.1 - 0.1), LOW),
                0.36,
                DUSTY,
                seg(s.b, *on, on + 0.6),
                s.seed + i + 9 * k as u64,
            );
        }
    }
    let c = w.c;
    let rounds = pop(seg(s.b, LIFTS, LIFTS + 0.3));
    let flat = eo(seg(s.now, 0.0, 0.05)) * (1.0 - rounds);
    let taken = eio(seg(s.b, FINDS + 0.2, FINDS + 0.7));
    // the foot that is on him; it goes, and comes back without its slipper
    if s.b < LIFTS {
        let comes = 1.0 - eo(seg(s.b, -0.75, -0.36));
        let hangs = 1.0 - ei(seg(s.b, -0.16, 0.0));
        let foot = Leg {
            at: (c.0, c.1 - ON_FLAT),
            over: OUT * comes + 1.5 * hangs,
            lean: w.lean,
            press: 0.16 * fade(s.now, 0.25) + 0.05 * ring(s.age, 3.0, 0.5),
        };
        if s.b > -0.75 {
            let shut = s.b >= 0.0 && s.now < 0.35;
            let looks = if s.b < 0.0 { (0.0, -1.0) } else { (0.5 * d, -0.9) };
            foot.slippered(
                fx,
                true,
                looks,
                if shut { 0.0 } else { 1.0 },
                0.5 * ring(s.age, 1.8, 0.8),
            );
            shaded(fx, c, 0.7 * seg(s.b, -0.6, -0.1) * (1.0 - s.on(-0.02, 0.0)));
        }
    } else {
        let head = c.1 - lerp(ON_FLAT, if w.gone { -0.9 } else { ON_ROUND }, rounds);
        // the slipper, which nobody is in
        let wobble = 0.16 * ring(s.since(LIFTS), 2.2, 0.8);
        let sees = if s.b < TAPS[0] - 0.2 { (0.0, 0.0) } else { (-d, 0.1) };
        Leg {
            at: (c.0, head),
            over: OUT * ei(seg(s.b, FINDS + 0.35, FINDS + 0.85)),
            lean: if taken > 0.0 { w.lean * taken } else { wobble },
            press: 0.10 * ring(s.since(LIFTS + 0.1), 2.5, 0.5) + 0.14 * bump(seg(s.b, FINDS, FINDS + 0.3)),
        }
        .slippered(fx, s.b >= FINDS, sees, 1.25, 0.6 * ring(s.since(LIFTS), 1.6, 1.0));
        // the bare foot: gone, back, a tap here, a tap there, and in
        let places = [(c.0 - 4.3 * d, c.1 + 1.6), (c.0 - 3.2 * d, c.1 + 0.2)];
        if s.b < LIFTS + 0.5 {
            Leg {
                at: (c.0, c.1 - ON_ROUND - 0.5),
                over: OUT * ei(seg(s.b, LIFTS, LIFTS + 0.45)) + 1.2 * eo(seg(s.b, LIFTS, LIFTS + 0.1)),
                lean: w.lean,
                press: 0.0,
            }
            .draw(fx);
        } else if s.b < FINDS {
            let comes = 1.0 - eo(seg(s.b, 1.4, TAPS[0]));
            let to = seg(s.b, TAPS[0] + 0.14, TAPS[1]);
            let last = eio(seg(s.b, TAPS[1] + 0.14, FINDS));
            let p = along(places[0], places[1], eio(to));
            let p = along(p, (c.0, head - 0.4), last);
            let since = if s.b < TAPS[1] { TAPS[0] } else { TAPS[1] };
            Leg {
                at: p,
                over: OUT * comes + 1.1 * bump(to) + 2.6 * bump(last),
                lean: w.lean + 0.14 * sin(TAU * 2.0 * s.b),
                press: 0.10 * ring(s.since(since), 2.6, 0.3).max(0.0),
            }
            .draw(fx);
            for (i, on) in TAPS.iter().enumerate() {
                fx.dust(places[i], 1.7, seg(s.b, *on, on + 0.5), s.seed + 70 + i as u64);
            }
        }
    }
    // the ball: flat, round again, and tapped on the head once more
    if let Some(b) = w.left.filter(|b| b.landed()) {
        let again = 0.5 * bump(seg(s.b, FINDS, FINDS + 0.3));
        under_the_sole(fx, b, flat + again, (0.0, 0.0), 0.0);
        let up_ = seg(s.b, LIFTS, LIFTS + 0.5);
        fx.pose(
            b.ball,
            Pose {
                squash: 0.2 * ring(s.since(LIFTS), 2.6, 0.5) * f64::from(u8::from(up_ > 0.0)),
                way: PI / 2.0,
                ..Pose::REST
            },
        );
        if s.b > FINDS + 0.6 {
            let hop = bump(seg(s.b, FINDS + 0.6, FINDS + 1.0));
            fx.pose(
                b.ball,
                Pose {
                    lift: 0.7 * hop,
                    ..Pose::REST
                },
            );
        }
    }
}

/// How high a bare foot is, 1 to 0, that comes down on the beat `on`: into the picture, there it hangs, and STOMP.
fn raised(b: f64, on: f64) -> f64 {
    (1.0 - 0.6 * eo(seg(b, on - 1.0, on - 0.5))) * (1.0 - ei(seg(b, on - 0.4, on)))
}

/// Barefoot, and nobody could call it sneaking: STOMP. It lifts its foot, and he is stuck to the sole like chewing gum. It
/// shakes it, once, twice, and he comes off.
fn barefoot(fx: &mut Fx, s: &Strike, w: &Walk) {
    const LIFTS: f64 = 0.8;
    const HELD: f64 = 1.25;
    const FLIES: f64 = 2.3;
    const HOME: f64 = 2.7;
    for (k, (on, p, way)) in w.steps.iter().enumerate() {
        step(fx, s, *p, FOOT, *way, *on, 2.2, s.seed + 7 * k as u64);
        let goes = eio(seg(s.b, on + 0.8, on + 1.65));
        if s.b < on - 1.0 || goes >= 1.0 {
            continue;
        }
        Leg {
            at: *p,
            over: OUT * (raised(s.b, *on) + goes),
            lean: w.lean,
            press: 0.16 * ring(s.since(*on), 2.6, 0.35).max(0.0),
        }
        .draw(fx);
    }
    let c = w.c;
    // it goes up with him, and shakes
    let lifts = eio(seg(s.b, LIFTS, HELD));
    let shakes = seg(s.b, HELD, HELD + 0.1) * (1.0 - seg(s.b, FLIES + 0.05, FLIES + 0.2));
    let swing = sin(TAU * 1.9 * (s.b - HELD)) * shakes;
    let high = 2.1 * lifts;
    let sole = (c.0 + 0.95 * swing, c.1 - ON_FLAT - high);
    if s.b > -1.0 {
        shaded(fx, c, 0.7 * seg(s.b, -0.9, -0.1) * (1.0 - s.on(-0.02, 0.0)));
        Leg {
            at: sole,
            over: OUT * (raised(s.b, 0.0) + ei(seg(s.b, FLIES + 0.1, FLIES + 0.6))),
            lean: w.lean + 0.10 * swing,
            press: 0.18 * fade(s.now, 0.22) + 0.05 * ring(s.age, 3.0, 0.5),
        }
        .draw(fx);
    }
    if s.b >= 0.0 {
        fx.cracks(c, 4.4, 9, seg(s.now, 0.0, 0.12), 0.8 * (1.0 - s.on(2.6, 3.8)), s.seed);
        pounded(fx, (c.0, c.1 + 0.6), 1.9, s.age, s.seed + 91);
        fx.ripple(c, 1.8 + 11.0 * s.age, 1.7, 2.0, 0.55 * fade(s.age, 0.6));
        hop(fx, s, c, s.age, w.left.map(|b| b.ball));
    }
    let Some(b) = w.left.filter(|b| b.landed()) else {
        return;
    };
    if s.b < FLIES {
        // under the sole, and strings from the mat up to him, which get longer and thinner and snap
        let press = eo(seg(s.now, 0.0, 0.05));
        let by = (sole.0 - c.0, sole.1 - c.1 + ON_FLAT);
        under_the_sole(fx, b, press, by, 26.0 * swing);
        let long = seg(s.b, LIFTS, HELD + 0.15);
        if long > 0.0 && long < 1.0 {
            for (i, x) in [-1.15, -0.4, 0.45, 1.2].into_iter().enumerate() {
                let (p, q) = (
                    (c.0 + 0.85 * x, c.1 + 0.95),
                    (c.0 + by.0 + x, c.1 + by.1 + 0.85 - 0.12 * x * x),
                );
                let thin = (1.0 - long) * (0.10 + 0.03 * (i % 2) as f64) + 0.05;
                let line: Vec<(P, f64)> = (0..=8)
                    .map(|j| f64::from(j) / 8.0)
                    .map(|u| (along(p, q, u), thin * (0.55 + 1.8 * (u - 0.5) * (u - 0.5) * 2.0)))
                    .collect();
                fx.pipe(MID + 0.5, &line, GUM, 0.4);
            }
        }
        return;
    }
    // off he comes, over and over, and is round again
    let u = seg(s.b, FLIES, HOME);
    let from = (sole.0 - c.0, -2.1);
    let since = s.since(HOME);
    if u < 1.0 {
        let p = along(from, (0.0, 0.0), u);
        let high = 1.1 * bump(u);
        fx.pose(
            b.ball,
            Pose {
                off: (p.0, p.1 - high),
                size: 1.0 + 0.22 * (1.0 - u),
                squash: -0.42 * (1.0 - u),
                way: TAU * u,
                roll: 540.0 * u * s.dir(),
                ..Pose::REST
            },
        );
        return;
    }
    fx.pose(
        b.ball,
        Pose {
            squash: -0.24 * ring(since, 2.6, 0.5),
            way: PI / 2.0,
            ..Pose::REST
        },
    );
    fx.dust((c.0, c.1 + 0.5), 1.8, seg(since, 0.0, 0.4), s.seed + 5);
}

/// On one roller skate, faster than it can stand on it, straight into him. The foot shoots up; somewhere outside the picture
/// something very big sits down; and the skate comes down by itself, and he goes for a ride in it.
fn on_a_skate(fx: &mut Fx, s: &Strike, w: &Walk) {
    const SITS: f64 = 0.8;
    const FALLS: f64 = 1.0;
    const LANDS: f64 = 1.3;
    const STOPS: f64 = 3.0;
    let d = s.dir();
    let c = w.c;
    // its toe is at his rim on the one, the wheels a little under him
    let floor = c.1 + 1.05;
    let stops = c.0 - 3.05 * d;
    let slip = eo(seg(s.b, 0.06, 0.62));
    let runs = seg(s.b, -3.1, 0.0);
    let far = 7.6 * (1.0 - (0.35 * runs + 0.65 * runs * runs * runs));
    let x = stops - far * d;
    if s.b < 0.95 {
        // it sways, more and more, forward and back
        let sway = (0.10 + 0.24 * runs) * sin(TAU * 0.9 * s.b + 0.6) * (1.0 - s.on(-0.5, 0.0));
        let lean = -0.10 * d + sway - 0.95 * d * slip;
        Leg {
            at: (x + 2.0 * d * bump(0.5 * slip), floor - 4.6 * slip),
            over: 9.0 * eio(seg(s.b, 0.2, 0.95)) + 9.0 * (1.0 - eo(seg(s.b, -4.0, -3.3))),
            lean,
            press: 0.12 * fade(s.now, 0.2) * f64::from(u8::from(s.b >= 0.0)),
        }
        .skating(fx, true, d, 3.4 * (x + 30.0 * slip));
        if s.b < 0.0 {
            fx.streaks(
                up((x - 1.9 * d, floor - 0.8), LOW),
                if d > 0.0 { 0.0 } else { PI },
                1.2 + 3.4 * runs,
                1.6,
                WHITE,
                0.9 * runs,
            );
            for i in 0..4u64 {
                let own = (s.b * 2.0 + i as f64 / 4.0).rem_euclid(1.0);
                fx.puff(
                    up((x - d * (1.4 + 2.6 * own), floor - 0.1), LOW),
                    0.42 * runs,
                    DUSTY,
                    own,
                    s.seed + i,
                );
            }
        }
    }
    // it sits down, over there
    let fell = s.since(SITS);
    if fell >= 0.0 {
        let seat = (c.0 - 9.5 * d, c.1 + 0.5);
        fx.ripple(seat, 2.0 + 24.0 * fell, 2.4, 3.0, 0.9 * fade(fell, 0.8));
        for i in 0..7u64 {
            let u = seg(fell, 0.03 * i as f64, 0.55 + 0.05 * i as f64);
            let p = (
                seat.0 + d * (2.4 + 3.6 * eo(u) * (0.7 + 0.5 * rnd(s.seed, 30 + i))),
                seat.1 + 1.35 * (i as f64 - 3.0),
            );
            fx.puff(up(p, MID + 1.2), 1.15 - 0.4 * u, DUSTY, u, s.seed + 40 + i);
        }
        hop(fx, s, seat, fell - 0.05, w.left.map(|b| b.ball));
        hop(fx, s, (c.0 - 3.0 * d, c.1), fell - 0.05, w.left.map(|b| b.ball));
    }
    // the ride: there and back, once more a little, and out of it (first to the side where nobody stands)
    let crowd = |side: f64| {
        (s.foes.iter().chain(&s.mates))
            .filter(|b| {
                let (x, y) = (side * (b.at.0 - c.0), b.at.1 - c.1);
                (1.0..6.0).contains(&x) && (-1.5..4.5).contains(&y)
            })
            .count()
    };
    let there = if crowd(d) <= crowd(-d) { d } else { -d };
    let rides = |b: f64| {
        let u = seg(b, LANDS + 0.08, STOPS);
        2.7 * sin(PI * 2.0 * u) * (1.0 - 0.55 * u) * eio(seg(u, 0.0, 0.12))
    };
    let on_it = s.b >= LANDS && s.b < STOPS;
    if s.b >= FALLS && s.b < 3.95 {
        let falls = 1.0 - ei(seg(s.b, FALLS, LANDS));
        let away = 13.0 * ei(seg(s.b, STOPS + 0.05, 3.9));
        let x = c.0 + if w.left.is_some() { there * rides(s.b) } else { 0.0 } + there * away;
        let bumps = 0.12 * ring(s.since(LANDS), 3.0, 0.4);
        Leg {
            at: (x + 0.42 * d, c.1 + 3.15),
            over: OUT * falls,
            lean: 0.9 * falls * d + 0.05 * d * sin(TAU * 1.2 * s.b) * f64::from(u8::from(on_it)),
            press: bumps,
        }
        .skating(fx, false, d, 3.4 * x);
        fx.dust((c.0, c.1 + 3.1), 2.0, seg(s.b, LANDS, LANDS + 0.5), s.seed + 6);
    }
    let Some(b) = w.left.filter(|b| b.landed()) else {
        return;
    };
    // the ball: rammed, spun, up in the air, and into the boot
    let rammed = eo(seg(s.now, 0.0, 0.05)) * (1.0 - s.on(0.1, 0.35));
    let shoved = eo(s.on(0.02, 0.4)) * (1.0 - eio(s.on(0.5, 1.0)));
    let up_ = bump(seg(s.b, 0.85, LANDS));
    let out = bump(seg(s.b, STOPS, STOPS + 0.4));
    fx.pose(
        b.ball,
        Pose {
            off: (
                1.5 * d * shoved + if on_it { there * rides(s.b) } else { 0.0 },
                -0.5 * up_,
            ),
            lift: 2.0 * up_ + 1.0 * out,
            squash: -0.36 * rammed - 0.18 * ring(s.since(LANDS), 2.6, 0.4),
            way: if s.b < 0.6 { 0.0 } else { PI / 2.0 },
            roll: d
                * (720.0 * eo(s.on(0.05, 0.9))
                    + 360.0 * eo(s.on(STOPS, STOPS + 0.4))
                    + if on_it { 8.0 * sin(TAU * 1.2 * s.b) } else { 0.0 }),
            white: 0.7 * fade(b.now, 0.12),
            ..Pose::REST
        },
    );
}

/// The shadow on the ball at `c` of what is over it, `k` near.
fn shaded(fx: &mut Fx, c: P, k: f64) {
    if k <= 0.0 {
        return;
    }
    let mut t = Tool::new(Place::page(MID + 0.4));
    t.dot(c, 1.0, INK).flat().glass(0.4 * k);
    fx.tool(t);
}

/// The ball flat as a coin from the blow `b` until the beat `until`, when it pops up round again.
fn flattened(fx: &mut Fx, s: &Strike, b: &Blow, until: f64, way: f64) {
    if b.age < 0.0 {
        return;
    }
    let up_ = s.since(until);
    let press = eo(seg(b.now, -0.01, 0.05));
    if up_ < 0.0 {
        // it lies there and rings like a dropped coin
        let wobble = 0.05 * ring(b.age, 5.0, 0.6);
        let strain = 0.05 * s.on(until - 0.35, until) * sin(s.t * 80.0);
        fx.pose(
            b.ball,
            Pose {
                size: 1.0 + 0.42 * press + wobble + strain,
                white: 0.7 * fade(b.now, 0.12),
                ..Pose::REST
            },
        );
        coin(fx, b.at, 1.0 + 0.42 * press + wobble + strain, b.glass);
        return;
    }
    let u = seg(up_, 0.0, 0.42);
    fx.pose(
        b.ball,
        Pose {
            size: 1.0 + 0.2 * ring(up_, 3.2, 0.5) + 0.3 * fade(up_, 0.07),
            lift: 1.7 * bump(u),
            roll: 360.0 * eo(u) * cos(way).signum(),
            ..Pose::REST
        },
    );
    for i in 0..6 {
        let a = TAU * (f64::from(i) + 0.5) / 6.0;
        let far = 1.5 + 5.0 * up_;
        if up_ < 0.16 {
            let (p, q) = (polar(b.at, a, far), polar(b.at, a, far + 0.7));
            fx.band(LOW, vec![(p, 0.09), (q, 0.03)], WHITE, 0.5, true, 1.0);
        }
    }
}

/// What makes a ball at `c` look flat: a milled rim and a flat shine right across it.
fn coin(fx: &mut Fx, c: P, size: f64, glass: Col) {
    let mut t = Tool::new(Place::facing(up(c, MID + 0.3), 0.0));
    let ring_: Vec<P> = (0..=30)
        .map(|i| polar((0.0, 0.0), TAU * f64::from(i) / 30.0, 0.84 * size))
        .collect();
    t.taper(&ring_, 0.055, 0.055, mix(glass, INK, 0.45)).flat();
    for (x, w) in [(-0.34, 0.16), (0.02, 0.07)] {
        let h = 0.62 * size;
        t.slab(
            &[(x - 0.3, -h), (x - 0.3 + w, -h), (x + 0.3 + w, h), (x + 0.3, h)],
            WHITE,
        )
        .flat()
        .glass(0.55);
    }
    fx.tool(t);
}

/// Dust.
const DUSTY: Col = hex(0xe8dcc0);

/// What the walk leaves: the last print, for good, where it had nothing on its foot.
fn trodden(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first().filter(|_| s.nth % 3 == 1) else {
        return;
    };
    let way = s.shots.first().map_or(s.way, |shot| shot.at(1.0).1);
    let c = s.blows.first().map_or(m.at, |b| b.at);
    footprint(fx, c, 2.2, way, 0.5 * s.on(2.6, 3.4));
}

// ---- SLAP BASS: the trunk

/// How thick it is where it comes out of the ball and at its tip.
const ROOT: f64 = 1.1;
const TIP: f64 = 0.7;

/// How far before its tip the middle of its bat is, and how big the bat.
const GRIP: f64 = 3.1;
const BAT: f64 = 1.78;
/// The beats of its slaps (the fourth sends the ball up for good), when the rubber band snaps, when the ball comes down on
/// its nose, and when it is on its mat again.
const SLAPS: [f64; 4] = [0.0, 1.0, 1.5, 2.0];
const SNAPS: f64 = 2.32;
const BONKS: f64 = 2.75;
const LIES: f64 = 3.3;

/// The turn: an elephant's trunk with a red bat in it. It measures, twice, and SLAP. Then the enemy hangs on the bat by a rubber
/// band, like the ball of the toy: slap, slap, slap; until the band snaps, and he comes down on its own nose.
fn slap(fx: &mut Fx, s: &Strike) {
    let Some(shot) = s.shots.first() else { return };
    let (touch, _) = shot.at(1.0);
    let hit = s.blows.iter().find(|b| dist(b.at, touch) < 1.6 && !b.shielded);
    let c = hit.map_or(touch, |b| b.at);
    let to = geom_angle(s.me, c);
    let far = (dist(s.me, c) - GRIP).max(1.6);
    // it swings through the page's middle, where it is seen
    let hand = if s.me.1 < s.page.1 / 2.0 { s.dir() } else { -s.dir() };
    let hurt = hit.is_some_and(|b| !b.popped);
    let (way, long, curl, tail) = pose_of(s, to, far, hand, hurt);
    // out of the ball's rim, so that the ball is seen all the while; with a pair of ears it is the head
    let root = polar(s.me, way, 1.15);
    let line = trunk_line(root, way, (long - 1.15).max(0.0), curl, tail);
    let ears = pop(s.on(-4.0, -3.7)) * (1.0 - ei(s.on(3.3, 3.8)));
    if ears > 0.05 {
        let flaps = 0.2 * sin(s.t * 11.0) + 0.5 * bump(s.on(-0.4, 0.5)) - 0.15;
        let mut t = Tool::new(Place::facing(up(s.me, LOW), turn(to, way, 0.35)));
        for side in [-1.0, 1.0] {
            ear(&mut t, (-0.1, 0.55), 0.42 * ears, side, flaps);
        }
        fx.tool(t);
    }
    let age = s.since(0.0);
    // the page answers with one round wave
    if s.b >= 0.0 {
        let flat = eo(seg(s.now, 0.0, 0.05));
        fx.ripple(c, 1.2 + 13.0 * age, 1.9, 1.0, 0.7 * fade(age, 0.7));
        pounded(fx, c, 1.9, age, s.seed + 3);
        hop(fx, s, c, age, hit.map(|b| b.ball));
        fx.lit(up(c, 2.2), PALE, 1.2 * flat * fade(s.now, 0.4), 4.0);
    }
    // the bat in its grip
    let n = line.len();
    let (nose, last) = (line[n - 1].0, geom_angle(line[n - 2].0, line[n - 1].0));
    let there = pop(s.on(-3.8, -3.4)) * (1.0 - ei(s.on(3.45, 3.85)));
    let bat = off(nose, last, GRIP * there.min(1.0), 0.0);
    let burst = hit.is_some_and(|b| b.popped && b.landed());
    paddle(fx, bat, last, there, burst);
    trunk(fx, s, MID + 0.7, &line);
    if let Some(b) = hit.filter(|b| !b.popped && b.landed()) {
        // where on it he comes down
        let sore = line[(n * 3) / 4];
        bounces(fx, s, b, bat, sore.0);
        let lump = pop(s.on(BONKS + 0.1, BONKS + 0.35));
        if lump > 0.05 && long > 2.0 {
            // a lump on its nose, that throbs, and what one sees round one
            let r = (0.62 + 0.07 * sin(s.t * 14.0)) * lump;
            let mut t = Tool::new(Place::page(MID + 0.9));
            t.dot(sore.0, r, SORE);
            t.dot((sore.0.0 - 0.18 * r, sore.0.1 - 0.3 * r), 0.3 * r, hex(0xffc3b4))
                .flat();
            fx.tool(t);
            for i in 0..3 {
                let a = TAU * (f64::from(i) / 3.0 + 0.9 * s.b);
                let q = (sore.0.0 + 1.25 * cos(a), sore.0.1 - 0.75 + 0.42 * sin(a));
                fx.star(up(q, MID + 1.6), 0.34, GOLD, 0.05, s.seed + 20 + i as u64);
            }
        }
        fx.star(
            up((sore.0.0, sore.0.1 + 0.3), MID + 0.8),
            1.05,
            WHITE,
            s.since(BONKS),
            s.seed + 4,
        );
    } else if hit.is_none_or(|b| b.popped) && s.b >= 0.0 && s.b < 3.4 {
        // nobody on it any more: the band dangles
        band_to(
            fx,
            bat,
            (bat.0 + 0.5 * sin(5.0 * s.b), bat.1 + 1.5 + 0.4 * ring(age, 3.0, 1.0)),
            0.6,
        );
    }
    // its ball holds on tight
    let swing = s.on(-1.0, 0.0) * (1.0 - s.on(0.0, 0.5));
    fx.pose(
        s.who,
        Pose {
            squash: 0.14 * swing,
            way,
            roll: 25.0 * hand * (s.on(-1.25, -0.55) - s.on(-0.4, 0.05)),
            ..Pose::REST
        },
    );
}

/// The bat's colours, its rubber band, and a nose that hurts.
const FACE_RED: Col = hex(0xee2f3a);
const LIMEWOOD: Col = hex(0xffe2a6);
const RUBBER: Col = hex(0xfff3b8);
const SORE: Col = hex(0xff6a5a);

/// The bat under the balls, its middle at `c`, its handle against `way`, `k` of its size; with a round hole in it where a ball
/// went right through it (`holed`).
fn paddle(fx: &mut Fx, c: P, way: f64, k: f64, holed: bool) {
    if k <= 0.04 {
        return;
    }
    let mut t = Tool::new(Place::along(up(c, LOW + 0.1), way).scaled(k, k));
    t.taper(&[(-1.4, 0.0), (-3.5, 0.0)], 0.36 * k, 0.30 * k, LIMEWOOD);
    t.taper(&[(-2.1, 0.0), (-3.1, 0.0)], 0.38 * k, 0.36 * k, STEEL_HI);
    let round = |r: f64| -> Vec<P> {
        (0..=26)
            .map(|i| polar((0.0, 0.0), TAU * f64::from(i) / 26.0, r))
            .collect()
    };
    if holed {
        t.taper(&round(1.42), 0.42 * k, 0.42 * k, LIMEWOOD);
        t.taper(&round(1.40), 0.27 * k, 0.27 * k, FACE_RED).flat();
        for i in 0..7 {
            let a = TAU * (f64::from(i) + 0.3) / 7.0;
            let tooth = [
                polar((0.0, 0.0), a - 0.22, 1.06),
                polar((0.0, 0.0), a + 0.22, 1.06),
                polar((0.0, 0.0), a + 0.05, 0.62),
            ];
            t.slab(&tooth, LIMEWOOD);
        }
    } else {
        t.dot((0.0, 0.0), BAT * k, LIMEWOOD);
        t.dot((0.0, 0.0), (BAT - 0.2) * k, FACE_RED).flat();
        t.taper(
            &(0..=8)
                .map(|i| polar((0.0, 0.0), 1.9 + 0.13 * f64::from(i), 1.26))
                .collect::<Vec<P>>(),
            0.09 * k,
            0.09 * k,
            hex(0xff9a92),
        )
        .flat();
    }
    fx.tool(t);
}

/// The rubber band from the bat's middle at `p` to `q`, `slack` (0 tight).
fn band_to(fx: &mut Fx, p: P, q: P, slack: f64) {
    let a = geom_angle(p, q);
    let line: Vec<(P, f64)> = (0..=12)
        .map(|i| f64::from(i) / 12.0)
        .map(|u| {
            (
                off(along(p, q, u), a, 0.0, 0.8 * slack * sin(TAU * u) * (1.0 - 0.4 * u)),
                0.10,
            )
        })
        .collect();
    fx.pipe(MID - 0.1, &line, RUBBER, 0.2);
}

/// The ball on its band: down on the bat at every slap, up between them; and after the last one the band snaps, and it comes
/// down on the trunk at `sore`, and hops home. The bat's middle is at `bat`.
fn bounces(fx: &mut Fx, s: &Strike, b: &Blow, bat: P, sore: P) {
    let from = (bat.0 - b.at.0, bat.1 - b.at.1);
    let press = eo(seg(s.now, 0.0, 0.05));
    let flat = |on: f64| {
        if on == 0.0 {
            press * (1.0 - s.on(0.08, 0.22))
        } else {
            fade(s.since(on), 0.13)
        }
    };
    let n = SLAPS.iter().filter(|on| s.b >= **on).count().max(1) - 1;
    let (t0, t1) = (
        SLAPS[n] + if n == 0 { 0.12 } else { 0.02 },
        SLAPS.get(n + 1).copied().unwrap_or(BONKS),
    );
    let mut pose = Pose {
        white: 0.7 * fade(b.now, 0.12),
        way: PI / 2.0,
        ..Pose::REST
    };
    if s.b < BONKS {
        let u = seg(s.b, t0, t1);
        let high = [2.7, 1.5, 1.5, 3.6][n] * bump(u);
        let side = if n == 3 {
            along(from, (sore.0 - b.at.0, sore.1 - b.at.1), eio(u))
        } else {
            from
        };
        pose.off = (side.0 * s.on(0.0, 0.1), side.1 * s.on(0.0, 0.1) - high);
        pose.lift = 0.9 * high;
        pose.size = 1.0 + 0.24 * flat(SLAPS[n]);
        pose.squash = 0.12 * bump(seg(u, 0.0, 0.4));
        pose.roll = s.dir() * 360.0 * (n as f64 + eo(u));
        fx.pose(b.ball, pose);
        let end = (b.at.0 + pose.off.0, b.at.1 + pose.off.1 + 0.8);
        if s.b < SNAPS {
            band_to(fx, bat, end, (1.0 - 0.8 * high).clamp(0.0, 0.7) * s.on(0.1, 0.2));
        } else {
            // twang: two ends of it, one on the bat and one on him
            let v = seg(s.b, SNAPS, SNAPS + 0.35);
            let curl = 1.0 - eo(v);
            band_to(fx, bat, (bat.0 + 0.6, bat.1 - 0.7 - 1.6 * curl), 0.5 + 0.5 * v);
            band_to(fx, end, (end.0 - 0.3, end.1 + 0.6 + 1.4 * curl), 0.5 + 0.5 * v);
            fx.star(
                up(along(bat, end, 0.5), MID + 1.0),
                1.0,
                WHITE,
                s.since(SNAPS),
                s.seed + 14,
            );
        }
        for (i, on) in SLAPS.iter().enumerate().skip(1) {
            let since = s.since(*on);
            if (0.0..0.4).contains(&since) {
                fx.shock(bat, 3.0, seg(since, 0.0, 0.4), WHITE);
                fx.dust(bat, 2.4, seg(since, 0.0, 0.4), s.seed + 30 + i as u64);
            }
        }
        return;
    }
    // bonk; off it rolls, and hops onto its mat
    let u = seg(s.b, BONKS + 0.06, LIES);
    let from = (sore.0 - b.at.0, sore.1 - b.at.1 - 0.7);
    let p = along(from, (0.0, 0.0), u);
    pose.off = (p.0, p.1 - 1.3 * bump(u));
    pose.lift = 1.4 * bump(u);
    pose.squash = -0.26 * fade(s.since(BONKS), 0.14) - 0.18 * ring(s.since(LIES), 2.6, 0.4);
    pose.roll = s.dir() * (1440.0 + 360.0 * u);
    fx.pose(b.ball, pose);
}

/// The angle from `p` to `q`.
fn geom_angle(p: P, q: P) -> f64 {
    bf_picture::page::strike::geom::angle(p, q)
}

/// How the trunk is held: the angle at its root, how long it is, how much it bends all along it and how much more its last
/// third curls up, in radians; `to` and `far` are the enemy's angle and distance, `hand` the side it swings from. Somebody
/// comes down on it, if it is `hurt`.
fn pose_of(s: &Strike, to: f64, far: f64, hand: f64, hurt: bool) -> (f64, f64, f64, f64) {
    if s.b < 0.0 {
        // out it comes, holds the bat to him and measures, once, twice; draws back; and round it comes like a whip, its tip
        // far behind
        let out = pop(s.on(-4.0, -3.65));
        let uncoils = eio(s.on(-3.6, -2.5));
        let pats = bump(seg(s.b, -2.3, -1.7)) + bump(seg(s.b, -1.8, -1.2));
        let back = eio(s.on(-1.25, -0.55));
        let whip = ei(s.on(-0.42, -0.04));
        let lag = bump(seg(s.b, -0.42, 0.0));
        let beside = 3.0 / (far + GRIP);
        let way = to + hand * (lerp(1.2, beside, uncoils) - 0.62 * beside * pats + 0.22 * back) * (1.0 - whip);
        let long = lerp(1.9 * out, far, uncoils) - 0.05 * far * back * (1.0 - whip);
        let curl = hand * (0.35 * (1.0 - uncoils) + 0.18 * back * (1.0 - whip) + 0.8 * lag);
        let tail = hand * (2.0 * (1.0 - uncoils) + 0.5 * back * (1.0 - whip));
        return (way, long, curl, tail);
    }
    // it nods at every slap; the ball comes down on it; and home it goes
    let home = eio(s.on(if hurt { BONKS + 0.35 } else { 2.3 }, 3.75));
    let nods =
        SLAPS.iter().map(|on| bump(seg(s.b, on - 0.16, on + 0.14))).sum::<f64>() * f64::from(u8::from(s.b > 0.2));
    let hit = if hurt { ring(s.since(BONKS), 3.0, 0.5) } else { 0.0 };
    let quiver = 0.05 * ring(s.since(0.0), 5.0, 0.5) + 0.05 * nods + 0.16 * hit;
    let curl = hand * (0.9 * bump(home) + quiver);
    (
        to - hand * (0.25 * bump(home) + 0.5 * quiver),
        lerp(far, 0.0, home),
        curl,
        hand * 1.8 * s.on(if hurt { BONKS + 0.1 } else { 2.0 }, 3.2),
    )
}

/// The trunk's line from `root`: `long` from there, setting out at `way`, bent by `curl` over its length and by `tail` more
/// in its last third; each point with how thick it is there.
fn trunk_line(root: P, way: f64, long: f64, curl: f64, tail: f64) -> Vec<(P, f64)> {
    const N: u32 = 34;
    let mut p = root;
    let mut pts = vec![(p, ROOT)];
    for i in 1..=N {
        let v = f64::from(i) / f64::from(N);
        let last = seg(v, 0.55, 1.0);
        let a = way + curl * v + tail * last * last;
        p = polar(p, a, long / f64::from(N));
        pts.push((p, lerp(ROOT, TIP, v)));
    }
    pts
}

/// The trunk along `line`: grey, creased every half ball, a cuff with a gold hem where it comes out of the ball, and at its
/// tip two nostrils and a finger.
fn trunk(fx: &mut Fx, s: &Strike, h: f64, line: &[(P, f64)]) {
    let long: f64 = line.windows(2).map(|q| dist(q[0].0, q[1].0)).sum();
    if long < 0.35 {
        return;
    }
    let grown = seg(long, 0.0, 1.5);
    let pts: Vec<P> = line.iter().map(|q| q.0).collect();
    let mut t = Tool::new(Place::page(h));
    t.taper(&pts, ROOT * grown, TIP * grown, HIDE);
    // where along it the point `x` balls from its root is
    let at = |x: f64| {
        let v = (x / long).clamp(0.0, 1.0) * (line.len() - 1) as f64;
        let i = (v as usize).min(line.len() - 2);
        let (p, q) = (line[i].0, line[i + 1].0);
        (
            along(p, q, v - i as f64),
            geom_angle(p, q),
            lerp(ROOT, TIP, x / long) * grown,
        )
    };
    // (the first fold comes after the cuff)
    let mut x = 1.5;
    while x < long - 0.5 {
        let (p, a, r) = at(x);
        fold(&mut t, p, a, r);
        x += 0.62;
    }
    let band = |t: &mut Tool, x0: f64, x1: f64, more: f64, col: Col| {
        if x1 < long {
            let ((p, a, r), (q, b, _)) = (at(x0), at(x1));
            let r = r + more;
            t.slab(
                &[
                    off(p, a, 0.0, -r),
                    off(q, b, 0.0, -r),
                    off(q, b, 0.0, r),
                    off(p, a, 0.0, r),
                ],
                col,
            );
        }
    };
    band(&mut t, 0.1, 0.8, 0.14, STEEL);
    band(&mut t, 0.72, 0.95, 0.2, GOLD);
    let (p, a, r) = at(long);
    tip(&mut t, p, a, r * (1.0 + 0.04 * sin(s.t * 20.0)));
    fx.tool(t);
}

/// One fold of its skin, right across the trunk at `p` where it runs at `a` and is `r` thick.
fn fold(t: &mut Tool, p: P, a: f64, r: f64) {
    let across = [
        off(p, a, -0.12, -0.8 * r),
        off(p, a, 0.08, 0.0),
        off(p, a, -0.12, 0.8 * r),
    ];
    t.taper(&smooth(&across, 3), 0.04, 0.04, INK).flat().glass(0.32);
}

/// The tip of the trunk at `p`, looking along `a`, `r` thick: the dark opening and round it the two blunt fingers it grips
/// with, the upper one longer.
fn tip(t: &mut Tool, p: P, a: f64, r: f64) {
    let at = |pts: &[P]| -> Vec<P> { pts.iter().map(|(x, y)| off(p, a, x * r, y * r)).collect() };
    let rim = mix(HIDE, PINK, 0.4);
    t.slab(
        &at(&[(-0.3, -0.8), (0.7, -0.6), (0.95, 0.0), (0.7, 0.6), (-0.3, 0.8)]),
        hex(0x4a3a50),
    )
    .flat();
    t.taper(
        &smooth(&at(&[(-0.35, -0.72), (0.35, -0.82), (0.95, -0.55), (1.25, -0.1)]), 4),
        0.34 * r,
        0.2 * r,
        rim,
    );
    t.taper(
        &smooth(&at(&[(-0.35, 0.72), (0.3, 0.8), (0.75, 0.5)]), 4),
        0.34 * r,
        0.24 * r,
        rim,
    );
}

/// What the slap leaves: the print of the bat, and the round fold where the wave stopped.
fn crease(fx: &mut Fx, s: &Strike) {
    let Some(m) = s.marks.first() else { return };
    let k = 0.55 * s.on(0.2, 0.8);
    if k <= 0.03 {
        return;
    }
    let way = geom_angle(s.me, m.at);
    let mut pen = fx.stain();
    for (r, col) in [(0.0, hex(0xa98f6c)), (0.09, hex(0xfffaf0))] {
        pen.ring(m.at, 0.97 * m.r.max(2.0) + r, 0.08, col, 0.7 * k);
    }
    let mut print: Vec<P> = (0..=22)
        .map(|i| way + PI - 0.22 - (TAU - 0.44) * f64::from(i) / 22.0)
        .map(|a| polar(m.at, a, BAT))
        .collect();
    print.extend([off(m.at, way, -3.5, 0.32), off(m.at, way, -3.5, -0.32)]);
    fx.press(&print, k);
    fx.stain().ring(m.at, BAT - 0.2, 0.09, hex(0x8a745c), 0.8 * k);
}

// ---- BIG TOP: the elephant on the ball

/// Its hide here, in the light, and where it is in the shade: paler than in THE ELEPHANT, for the page is dark. Its hat.
const CHALK: Col = hex(0xdcd8ea);
const CHALK_LO: Col = hex(0xa49ebc);
const HAT: Col = hex(0xe8343c);
/// How big it is.
const BIG: f64 = 0.84;
/// When it is there, when it leaps, when the ball shoots out from under it, when it comes down, when it bows, when it goes:
/// beats.
const THERE: f64 = -2.2;
const LEAPS: f64 = -0.62;
const SOAP: f64 = 2.0;
const DOWN: f64 = 2.5;
const BOWS: f64 = 2.85;
const GOES: f64 = 3.45;

/// How the elephant holds itself, seen from the side.
#[derive(Clone, Copy)]
struct Held {
    /// Its feet, how far ahead of its middle and how high each is: the far ones first, fore before hind.
    feet: [P; 4],
    /// How far its body has sunk down on its legs, how far it is reared up (radians).
    sinks: f64,
    rears: f64,
    /// How far its trunk is thrown up (1) or hangs down (0), its head is bowed, its ears are spread.
    trunk: f64,
    bows: f64,
    ears: f64,
    /// Where it looks, and how wide its eyes are.
    looks: P,
    wide: f64,
    /// How far its hat is off its head.
    hat: f64,
}

impl Held {
    /// As it stands.
    const STANDS: Held = Held {
        feet: [(1.15, 0.0), (-0.85, 0.0), (0.75, 0.0), (-1.25, 0.0)],
        sinks: 0.25,
        rears: 0.0,
        trunk: 0.0,
        bows: 0.0,
        ears: 0.2,
        looks: (0.4, 0.0),
        wide: 1.0,
        hat: 0.0,
    };

    /// Trotting, `step` its place in its gait (radians), `far` how far its feet go.
    fn trots(mut self, step: f64, far: f64) -> Held {
        for (i, foot) in self.feet.iter_mut().enumerate() {
            let a = step + if i == 0 || i == 3 { 0.0 } else { PI };
            *foot = (foot.0 + far * cos(a), foot.1 + 0.62 * far.max(0.5) * sin(a).max(0.0));
        }
        self
    }
}

/// A part of it with a dark edge of its own, so that one sees a leg before a belly.
fn edged(t: &mut Tool, k: f64, pts: &[P], r0: f64, r1: f64, col: Col) {
    t.taper(pts, (r0 + 0.08) * k, (r1 + 0.08) * k, INK).flat();
    t.taper(pts, r0 * k, r1 * k, col);
}

/// The whole elephant from the side, its feet on the page point `at` at the height `h`, facing `dir`, `k` of its size, turned
/// by `roll` round its feet.
fn sideways(fx: &mut Fx, at: P, h: f64, dir: f64, k: f64, roll: f64, held: &Held) {
    if k < 0.05 || dir.abs() < 0.04 {
        return;
    }
    let mut t = Tool::new(Place::facing(up(at, h), roll).scaled(dir * k, k));
    let lean = held.rears;
    // a point of its body: it rears up round its hind feet
    let body = |x: f64, y: f64| {
        let (x, y) = (x + 1.1, y - 1.6 - held.sinks);
        (x * cos(lean) - y * sin(lean) - 1.1, x * sin(lean) + y * cos(lean) + 1.6)
    };
    // its tail
    t.taper(
        &smooth(
            &[
                body(-1.7, 2.7),
                body(-2.2, 2.9 + 0.5 * held.trunk),
                body(-2.5, 2.3 + 1.5 * held.trunk),
            ],
            4,
        ),
        0.12 * k,
        0.08 * k,
        CHALK_LO,
    );
    t.dot(body(-2.52, 2.2 + 1.6 * held.trunk), 0.2 * k, INK);
    // the legs on the far side, then the belly, then those on the near one
    let hips = [body(1.05, 1.75), body(-0.75, 1.75), body(0.72, 1.65), body(-1.12, 1.65)];
    let leg = |t: &mut Tool, i: usize, col: Col| {
        let (x, y) = held.feet[i];
        let foot = (x, y + 0.40);
        edged(t, k, &[hips[i], foot], 0.50, 0.42, col);
        for n in 0..3 {
            t.oval((x + 0.36 - 0.24 * f64::from(n), y + 0.17), 0.12, 0.13, IVORY);
        }
    };
    leg(&mut t, 0, CHALK_LO);
    leg(&mut t, 1, CHALK_LO);
    let hull = |k: f64| -> Vec<P> {
        (0..26)
            .map(|i| TAU * f64::from(i) / 26.0)
            .map(|a| body(-0.15 + 1.78 * k * cos(a), 2.32 + 1.2 * k * sin(a)))
            .collect()
    };
    t.slab(&hull(1.05), INK).flat();
    t.slab(&hull(1.0), CHALK);
    // the blanket: steel blue, a gold hem
    let cloth = |a: f64, b: f64| -> Vec<P> {
        let mut pts: Vec<P> = (0..=8)
            .map(|i| lerp(1.95, 1.0, f64::from(i) / 8.0))
            .map(|a| body(-0.15 + 1.86 * cos(a * 1.05), 2.32 + 1.28 * sin(a * 1.05)))
            .collect();
        pts.extend([body(b, 1.62), body(a, 1.62)]);
        pts
    };
    t.slab(&cloth(-1.1, 0.75), GOLD);
    let mut inner = cloth(-1.1, 0.75);
    let n = inner.len();
    inner[n - 2] = body(0.68, 1.86);
    inner[n - 1] = body(-1.04, 1.86);
    t.slab(&inner, STEEL_HI).flat();
    t.dot(body(-0.2, 2.5), 0.3 * k, GOLD).flat();
    leg(&mut t, 2, CHALK);
    leg(&mut t, 3, CHALK);
    // the head
    let c = body(1.72, 3.12);
    let c = (c.0 + 0.25 * held.bows, c.1 - 1.05 * held.bows);
    let nods = -0.55 * held.bows + 0.35 * held.trunk;
    let head = |x: f64, y: f64| (c.0 + x * cos(nods) - y * sin(nods), c.1 + x * sin(nods) + y * cos(nods));
    // its trunk: up in an S like a trumpet's bell, or down with a curl
    let raised = [
        (0.62, -0.18),
        (1.25, -0.42),
        (1.80, 0.02),
        (1.88, 0.78),
        (1.62, 1.40),
        (2.00, 1.80),
    ];
    let hangs = [
        (0.62, -0.22),
        (1.10, -0.62),
        (1.22, -1.25),
        (1.12, -1.85),
        (1.38, -2.25),
        (1.80, -2.05),
    ];
    let line: Vec<P> = (raised.iter().zip(&hangs))
        .map(|(p, q)| along(*q, *p, held.trunk))
        .map(|p| head(p.0, p.1))
        .collect();
    let line = smooth(&line, 4);
    edged(&mut t, k, &line, 0.46, 0.24, CHALK);
    let n = line.len();
    for i in (4..n - 3).step_by(4) {
        let a = geom_angle(line[i - 1], line[i + 1]);
        let r = lerp(0.30, 0.15, i as f64 / n as f64);
        t.taper(
            &[off(line[i], a, 0.0, -r), off(line[i], a, 0.05, r)],
            0.03 * k,
            0.03 * k,
            CHALK_LO,
        )
        .flat();
    }
    let end = geom_angle(line[n - 2], line[n - 1]);
    t.dot(off(line[n - 1], end, 0.12, 0.0), 0.15 * k, hex(0x5a4660)).flat();
    t.slab(
        &(0..24)
            .map(|i| TAU * f64::from(i) / 24.0)
            .map(|a| head(1.03 * cos(a), 1.0 * sin(a)))
            .collect::<Vec<P>>(),
        INK,
    )
    .flat();
    t.slab(
        &(0..24)
            .map(|i| TAU * f64::from(i) / 24.0)
            .map(|a| head(0.95 * cos(a), 0.92 * sin(a)))
            .collect::<Vec<P>>(),
        CHALK,
    );
    // a tusk, an eye, a cheek
    let tusk = smooth(&[head(0.52, -0.52), head(0.95, -0.86), head(1.42, -0.66)], 4);
    edged(&mut t, k, &tusk, 0.13, 0.05, IVORY);
    let wide = held.wide;
    t.oval(head(0.42, 0.16), 0.25 * wide, 0.30 * wide, INK).flat();
    t.oval(head(0.42, 0.16), 0.19 * wide, 0.24 * wide, WHITE).flat();
    t.dot(
        head(0.42 + 0.14 * held.looks.0, 0.16 + 0.14 * held.looks.1),
        0.10 * k,
        INK,
    )
    .flat();
    // the ear
    let flap = 0.75 + 0.45 * held.ears;
    let ear = |k: f64| -> Vec<P> {
        let round = [
            (0.0, 0.62),
            (-0.55, 0.85),
            (-1.15, 0.55),
            (-1.35, -0.15),
            (-1.02, -0.92),
            (-0.45, -1.02),
            (-0.02, -0.45),
        ];
        let c = (-0.62, -0.05);
        let pts: Vec<P> = round
            .iter()
            .map(|p| (c.0 + k * (p.0 - c.0), c.1 + k * (p.1 - c.1)))
            .map(|p| head(0.05 + p.0 * flap, p.1))
            .collect();
        let mut pts = pts;
        pts.push(pts[0]);
        smooth(&pts, 3)
    };
    t.slab(&ear(1.13), INK).flat();
    t.slab(&ear(1.0), CHALK_LO);
    t.slab(&ear(0.74), PINK).flat();
    // the hat, a cone with a gold brim and a gold ball, a little askew
    let c = head(0.0, 0.90 + held.hat);
    let tilt = nods + 0.12 - 0.5 * held.hat;
    let own = |x: f64, y: f64| (c.0 + x * cos(tilt) - y * sin(tilt), c.1 + x * sin(tilt) + y * cos(tilt));
    t.slab(&[own(-0.62, -0.08), own(0.62, -0.08), own(0.05, 1.42)], INK)
        .flat();
    t.slab(&[own(-0.50, 0.0), own(0.50, 0.0), own(0.04, 1.24)], HAT);
    t.slab(
        &[own(-0.34, 0.38), own(0.35, 0.38), own(0.25, 0.64), own(-0.24, 0.64)],
        IVORY,
    )
    .flat();
    edged(&mut t, k, &[own(-0.46, 0.0), own(0.46, 0.0)], 0.11, 0.11, GOLD);
    t.dot(own(0.04, 1.32), 0.24 * k, INK).flat();
    t.dot(own(0.04, 1.32), 0.17 * k, GOLD);
    fx.tool(t);
}

/// What becomes of the ball it stands on: which one, its middle, the beats of the blows on it, and the beat it is gone at, if
/// it goes.
struct Under {
    ball: Option<usize>,
    c: P,
    steps: Vec<f64>,
    gone: Option<f64>,
}

impl Under {
    fn new(s: &Strike) -> Option<Under> {
        let shot = s.shots.first()?;
        let first = s.blows.iter().find(|b| b.kind == HitKind::Own && !b.shielded);
        let ball = first.map(|b| b.ball);
        Some(Under {
            ball,
            c: first.map_or(shot.at(1.0).0, |b| b.at),
            steps: s.shots.iter().map(|shot| s.b - shot.age / s.beat).collect(),
            gone: (s.blows.iter())
                .filter(|b| b.popped && Some(b.ball) == ball && 0.5 * (b.slot as f64) < SOAP)
                .map(|b| 0.5 * b.slot as f64)
                .reduce(f64::min),
        })
    }
}

/// The turn: an elephant in a blanket and a paper hat trots up to the enemy, tries it with a foot, and leaps on it: an
/// elephant on a ball. It trots on it, twice a beat; the ball shoots out from under it like a piece of soap, it hangs in the
/// air, looks at us, comes down, and bows as if it had been planned.
fn big_top(fx: &mut Fx, s: &Strike) {
    let Some(under) = Under::new(s) else { return };
    let c = under.c;
    if s.b < 0.0 {
        comes_and_tries(fx, s, &under);
    } else if let Some(gone) = under.gone.filter(|gone| s.b >= *gone) {
        nobody_there(fx, s, c, gone);
    } else if under.ball.is_none() {
        nobody_there(fx, s, c, 0.0);
    } else {
        rides(fx, s, &under);
    }
    // every step on it thumps
    for (i, on) in under.steps.iter().enumerate() {
        let now = if *on == 0.0 { s.now } else { s.since(*on) };
        if under.gone.is_some_and(|gone| *on > gone) || now < 0.0 {
            continue;
        }
        let big = if i == 0 { 1.0 } else { 0.55 };
        fx.star(up(c, LOW - 0.3), 2.5 * big, WHITE, now, s.seed + i as u64);
        fx.ripple(c, 1.5 + 12.0 * now.max(0.0), 1.7, 2.0, 0.55 * big * fade(now, 0.6));
        if i == 0 {
            pounded(fx, (c.0, c.1 + 0.4), 1.5, s.age, s.seed + 3);
            hop(fx, s, c, s.age, under.ball);
        }
    }
    // its bass keeps time
    let beat = (s.b * 2.0).rem_euclid(1.0);
    fx.pose(
        s.who,
        Pose {
            lift: 0.25 * bump(beat) * s.on(-3.6, -3.4) * (1.0 - s.on(1.5, 1.9)),
            ..Pose::REST
        },
    );
}

/// Before the one: out of its bass and over the page at a trot, a foot on the ball (it gives), both forefeet, and up.
fn comes_and_tries(fx: &mut Fx, s: &Strike, under: &Under) {
    let d = s.dir();
    let c = under.c;
    let floor = |x: f64| (x, c.1 + 1.25);
    let beside = floor(c.0 - 3.15 * d);
    let from = (s.me.0 + 1.6 * d, s.me.1 + 1.25);
    let k = BIG * (0.25 + 0.75 * pop(seg(s.b, -4.0, -3.7)));
    let h = MID + 0.9;
    if s.b < THERE {
        let u = eio(seg(s.b, -3.95, THERE));
        let p = along(from, beside, u);
        let step = TAU * 1.5 * s.b;
        let held = Held {
            trunk: 0.35 + 0.25 * sin(step),
            ears: 0.3 + 0.4 * sin(2.0 * step),
            looks: (1.0, -0.1),
            hat: 0.10 * sin(2.0 * step).abs(),
            ..Held::STANDS
        }
        .trots(step, 0.62);
        let bob = 0.16 * sin(step).abs();
        sideways(fx, (p.0, p.1 - bob), h, d, k, -0.04 * d * sin(step), &held);
        for i in 0..3u64 {
            let own = (s.b * 3.0 + i as f64 / 3.0).rem_euclid(1.0);
            fx.puff(
                up((p.0 - d * (1.6 + 1.6 * own), p.1 - 0.2), LOW),
                0.5,
                DUSTY,
                own,
                s.seed + i,
            );
        }
        return;
    }
    if s.b < LEAPS {
        // one foot, and the ball gives; back; then both, and it goes up on them
        let tries = bump(seg(s.b, THERE + 0.05, THERE + 0.75));
        let both = eio(seg(s.b, -1.4, -1.05));
        let sinks = 0.25 + 0.35 * ei(seg(s.b, LEAPS - 0.25, LEAPS));
        let on = (2.35, 1.95);
        let mut held = Held {
            rears: 0.30 * both + 0.10 * tries,
            trunk: 0.25 * tries,
            ears: 0.2 + 0.8 * tries + 0.3 * sin(9.0 * s.b),
            looks: (0.9, -0.7 + 0.7 * both),
            sinks,
            ..Held::STANDS
        };
        held.feet[2] = along(along(held.feet[2], on, tries), on, both);
        held.feet[0] = along(held.feet[0], (on.0 + 0.45, on.1 + 0.05), both);
        sideways(fx, beside, h, d, k, 0.0, &held);
        if let Some(ball) = under.ball {
            let shivers = 0.04 * s.on(THERE, LEAPS) * sin(s.t * 70.0);
            let down = 0.16 * tries + 0.14 * both + 0.10 * (sinks - 0.25);
            fx.pose(
                ball,
                Pose {
                    off: (shivers, 0.7 * down),
                    squash: -down,
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
        }
        return;
    }
    // up it goes, half a turn on the way
    fx.no_ring();
    let u = seg(s.b, LEAPS, 0.0);
    let p = along(beside, (c.0, c.1 - 1.0), eo(u));
    let high = 1.0 * 4.0 * u * (1.0 - u);
    // (in the end it looks to the left, whoever sent it: on the right is the number)
    let turned = if d > 0.0 { cos(PI * eio(seg(u, 0.1, 0.7))) } else { -1.0 };
    let gathers = seg(u, 0.4, 0.95);
    let mut held = Held {
        trunk: eo(u),
        ears: 1.0,
        looks: (0.4, -1.0),
        wide: 1.25,
        hat: 0.55 * bump(seg(u, 0.3, 1.0)),
        ..Held::STANDS
    };
    for (foot, on) in held.feet.iter_mut().zip(ON_BALL) {
        *foot = along((foot.0 * 1.35, foot.1 + 0.25), on, gathers);
    }
    // (never thinner than that: a leaf of paper is no elephant)
    let turned = if turned >= 0.0 {
        turned.max(0.4)
    } else {
        turned.min(-0.4)
    };
    sideways(fx, (p.0, p.1 - high), h + 0.4 * high, turned, k, 0.0, &held);
    if let Some(ball) = under.ball {
        shaded(fx, c, 0.5 * seg(u, 0.4, 1.0));
        fx.pose(
            ball,
            Pose {
                off: (0.06 * sin(s.t * 80.0), 0.0),
                ..Pose::REST
            },
        );
    }
}

/// Where its feet are when all four stand on the ball.
const ON_BALL: [P; 4] = [(0.72, -0.05), (-0.42, 0.02), (0.38, 0.0), (-0.78, -0.08)];

/// It rides: on every eighth a step, the ball goes round under it; on two it is out from under it.
fn rides(fx: &mut Fx, s: &Strike, under: &Under) {
    let c = under.c;
    let h = MID + 0.9;
    // how flat the ball is: half at the landing, less at every step
    let press = if s.b < 0.5 {
        let flat = eo(seg(s.now, 0.0, 0.05));
        0.36 * flat * (1.0 - 0.75 * eo(seg(s.b, 0.24, 0.48)))
    } else {
        let since = (under.steps.iter())
            .map(|on| s.b - on)
            .filter(|x| *x >= 0.0)
            .fold(9.0, f64::min);
        0.09 + 0.20 * fade(since * s.beat, 0.2)
    };
    let feet = (c.0, c.1 - 1.0 + 1.9 * press);
    if s.b < SOAP {
        let runs = seg(s.b, 0.3, 0.5);
        let step = TAU * 1.0 * s.b;
        let mut held = Held {
            feet: ON_BALL,
            sinks: 0.25 + 0.30 * fade(s.now, 0.22),
            trunk: 1.0,
            ears: 0.6 + 0.4 * sin(4.0 * step) * runs + 0.4 * fade(s.now, 0.3),
            looks: (0.5, 0.3 * sin(step)),
            wide: 1.1,
            hat: 0.30 * bump((2.0 * s.b).rem_euclid(1.0)) * runs,
            ..Held::STANDS
        }
        .trots(2.0 * step, 0.50 * runs);
        held.trunk = 1.0 - 0.12 * bump((2.0 * s.b).rem_euclid(1.0)) * runs;
        let bob = 0.20 * bump((2.0 * s.b).rem_euclid(1.0)) * runs;
        let sways = 0.07 * sin(TAU * 0.5 * s.b) * runs;
        sideways(fx, (feet.0, feet.1 - bob), h, -1.0, BIG, sways, &held);
        if let Some(ball) = under.ball {
            fx.pose(
                ball,
                Pose {
                    off: (0.0, 0.95 * press),
                    squash: -press,
                    way: PI / 2.0,
                    roll: 400.0 * (s.b - 0.3).max(0.0),
                    white: 0.8 * fade(s.now, 0.12),
                    ..Pose::REST
                },
            );
        }
        // how fast it turns: strokes at its rim
        if runs > 0.0 {
            for a in [0.35, 0.95, PI - 0.95, PI - 0.35] {
                let a = a + 0.25 * sin(8.0 * s.b);
                fx.arc3(
                    up((c.0, c.1 + 0.95 * press), MID + 0.5),
                    1.35,
                    a - 0.18,
                    a + 0.18,
                    0.09,
                    WHITE,
                    0.9 * runs,
                );
            }
        }
        return;
    }
    // soap: out it shoots, and rolls home in a wavy line, dizzy
    let out = eo(seg(s.b, SOAP, SOAP + 0.45));
    let back = eio(seg(s.b, SOAP + 0.75, 3.85));
    let away = out * (1.0 - back);
    let side = 1.0;
    if let Some(ball) = under.ball {
        fx.pose(
            ball,
            Pose {
                off: (
                    side * 4.2 * away,
                    1.0 * away + 0.75 * sin(TAU * 1.5 * back) * bump(back),
                ),
                roll: 700.0 + side * (420.0 * out - 780.0 * back) + 14.0 * sin(s.t * 9.0) * (1.0 - back),
                squash: 0.22 * bump(seg(s.b, SOAP, SOAP + 0.4)),
                way: 0.0,
                ..Pose::REST
            },
        );
        if out < 1.0 {
            fx.streaks(
                up((c.0 + 4.2 * side * out - 1.2 * side, c.1 + out), MID),
                0.0,
                2.6,
                0.9,
                WHITE,
                0.9,
            );
        }
    }
    comes_down(fx, s, c, SOAP, DOWN, feet);
    if s.b >= DOWN {
        takes_a_bow(fx, s, (c.0, c.1 + 1.0));
    }
}

/// It hangs in the air for a moment where the ball was, looks at us, and comes down on `c` at the beat `lands`.
fn comes_down(fx: &mut Fx, s: &Strike, c: P, from: f64, lands: f64, feet: P) {
    if s.b < from || s.b >= lands {
        return;
    }
    let u = seg(s.b, from, lands);
    let falls = ei(seg(u, 0.45, 1.0));
    let p = along(feet, (c.0, c.1 + 1.0), falls);
    let kicks = 0.35 * (1.0 - seg(u, 0.0, 0.45));
    let held = Held {
        trunk: 1.0 - 0.75 * eo(seg(u, 0.0, 0.3)) + 0.7 * falls,
        ears: 1.0,
        looks: (0.0, 0.0),
        wide: 1.55,
        hat: 0.75 * falls + 0.15,
        ..Held::STANDS
    }
    .trots(TAU * 3.0 * u, kicks);
    sideways(fx, p, MID + 0.9, -1.0, BIG, 0.0, &held);
}

/// Down on all fours: the page jumps. Then a bow, one foreleg stretched out, and off it trots.
fn takes_a_bow(fx: &mut Fx, s: &Strike, floor: P) {
    let since = s.since(DOWN);
    pounded(fx, floor, 2.2, since, s.seed + 9);
    fx.ripple(floor, 1.6 + 13.0 * since, 1.9, 2.0, 0.75 * fade(since, 0.7));
    hop(fx, s, floor, since, None);
    let bow = eio(seg(s.b, BOWS, BOWS + 0.22)) * (1.0 - eio(seg(s.b, GOES - 0.15, GOES)));
    let off_ = ei(seg(s.b, GOES, 4.35));
    if off_ >= 1.0 {
        return;
    }
    let runs = seg(s.b, GOES, GOES + 0.1);
    let step = TAU * 2.0 * s.b;
    let mut held = Held {
        sinks: 0.25 + 0.55 * ring(since, 2.2, 0.5).max(0.0) * fade(since, 0.4),
        rears: -0.16 * bow,
        trunk: 0.25 + 0.55 * runs - 0.2 * bow,
        bows: 0.85 * bow,
        ears: 0.3 + 0.5 * bow,
        looks: (0.6, -0.2),
        wide: 1.0 - 0.45 * bow,
        hat: 0.55 * fade(since, 0.18),
        ..Held::STANDS
    }
    .trots(step, 0.6 * runs);
    held.feet[2] = along(held.feet[2], (2.05, 0.0), bow);
    sideways(
        fx,
        (floor.0 - 13.0 * off_, floor.1 - 0.15 * runs * sin(step).abs()),
        MID + 0.9,
        -1.0,
        BIG,
        0.0,
        &held,
    );
}

/// The ball is gone under it: down it comes on the bare mat, and looks for it under one foot after the other.
fn nobody_there(fx: &mut Fx, s: &Strike, c: P, gone: f64) {
    let (from, lands) = (gone + 0.25, gone + 0.70);
    let feet = (c.0, c.1 - 1.0 + 1.9 * 0.30);
    if s.b < from {
        let held = Held {
            feet: ON_BALL,
            sinks: 0.25 + 0.30 * fade(s.now, 0.22),
            trunk: 1.0,
            ears: 1.0,
            wide: 1.1,
            ..Held::STANDS
        };
        sideways(fx, feet, MID + 0.9, -1.0, BIG, 0.0, &held);
        return;
    }
    comes_down(fx, s, c, from, lands, feet);
    if s.b < lands {
        return;
    }
    let floor = (c.0, c.1 + 1.0);
    let since = s.since(lands);
    pounded(fx, floor, 2.0, since, s.seed + 9);
    fx.ripple(floor, 1.6 + 13.0 * since, 1.9, 2.0, 0.6 * fade(since, 0.7));
    hop(fx, s, floor, since, None);
    let off_ = ei(seg(s.b, GOES, 4.35));
    let runs = seg(s.b, GOES, GOES + 0.1);
    // a foot up, the head down to it; the next foot; then it looks at us
    let t = (s.b - lands - 0.12) / 0.62;
    let which = t.max(0.0) as usize;
    let last = seg(s.b, 2.80, 2.95) * (1.0 - runs);
    let lifts = if t >= 0.0 && s.b < GOES {
        pop(seg(t.fract(), 0.0, 0.25)) * (1.0 - eio(seg(t.fract(), 0.80, 1.0))) * (1.0 - last)
    } else {
        0.0
    };
    let step = TAU * 2.0 * s.b;
    let fore = which.is_multiple_of(2);
    let mut held = Held {
        sinks: 0.25 + 0.55 * ring(since, 2.2, 0.5).max(0.0) * fade(since, 0.4),
        trunk: 0.20 + 0.5 * runs + 0.15 * last,
        bows: if fore { 0.95 } else { 1.25 } * lifts,
        ears: 0.2 + 0.8 * lifts.max(last),
        looks: if last > 0.0 {
            (0.0, 0.0)
        } else {
            (if fore { 0.1 } else { -0.9 }, -1.0)
        },
        wide: 1.20 + 0.45 * last,
        ..Held::STANDS
    }
    .trots(step, 0.6 * runs);
    let foot = [2, 3, 0, 1][which % 4];
    held.feet[foot] = (
        held.feet[foot].0 + if fore { 0.55 } else { -0.35 } * lifts,
        held.feet[foot].1 + 1.15 * lifts,
    );
    sideways(
        fx,
        (floor.0 - 13.0 * off_, floor.1 - 0.15 * runs * sin(step).abs()),
        MID + 0.9,
        -1.0,
        BIG,
        0.0,
        &held,
    );
}

/// What it leaves: four footprints side by side, where it took its bow, and the paper hat, which has fallen off.
fn paper_hat(fx: &mut Fx, s: &Strike) {
    let Some(under) = Under::new(s) else { return };
    let k = s.on(3.4, 3.8);
    if k <= 0.03 {
        return;
    }
    let c = under.c;
    for (x, y) in [(-1.9, 1.7), (-0.75, 1.95), (0.75, 1.95), (1.9, 1.7)] {
        footprint(fx, (c.0 + x, c.1 + y), 0.52, PI, 0.6 * k);
    }
    // a cone that lies on its side, its point towards where it came from
    let at = (c.0 + 0.1, c.1 + 3.1);
    let way = -0.35;
    let mut cone = vec![off(at, way, 0.95, 0.0)];
    for i in 0..=8 {
        let a = PI / 2.0 + PI * f64::from(i) / 8.0;
        cone.push(off(at, way, -0.35 + 0.18 * cos(a), 0.46 * sin(a)));
    }
    let mut pen = fx.paper();
    let round: Vec<P> = cone.iter().copied().chain([cone[0], cone[1]]).collect();
    pen.stroke(&round, 0.24, 0.24, INK, k);
    pen.poly(&cone, HAT, k);
    for x in [-0.12, 0.32] {
        let w = 0.40 - 0.36 * (x + 0.35);
        pen.stroke(&[off(at, way, x, -w), off(at, way, x + 0.02, w)], 0.13, 0.13, SCRAP, k);
    }
    pen.disc(off(at, way, 1.0, 0.0), 0.2, SCRAP, k);
}

// ---- THE ELEPHANT

fn stampede(fx: &mut Fx, s: &Strike) {
    far_off(fx, s);
    let run = Run::new(s);
    for (j, b) in s.blows.iter().enumerate() {
        if !b.popped && !b.shielded {
            flattened(fx, s, b, 3.0 + 0.28 * j as f64, 0.0);
        }
    }
    if s.b > run.enters && run.x < s.page.0 + 14.0 && run.x > -14.0 {
        run.draw(fx, s);
    }
    mouse(fx, s, &run);
}

/// It is heard before it is seen: three thumps, nearer every time, and everybody hops.
fn far_off(fx: &mut Fx, s: &Strike) {
    let edge = if s.dir() > 0.0 { 0.0 } else { s.page.0 };
    for (on, k) in [(-4.0, 0.35), (-3.0, 0.65), (-2.0, 1.0)] {
        let age = s.since(on);
        if !(0.0..0.8).contains(&age) {
            continue;
        }
        let c = (edge, s.page.1 / 2.0);
        fx.ripple(c, 26.0 * age, 2.2, 2.0, 0.75 * k * fade(age, 0.8));
        let u = seg(age, 0.02, 0.34);
        for one in s.mates.iter().chain(&s.foes) {
            fx.pose(
                one.ball,
                Pose {
                    lift: 1.7 * k * bump(u),
                    roll: 8.0 * k * sin(TAU * u) * if one.ball % 2 == 0 { 1.0 } else { -1.0 },
                    ..Pose::REST
                },
            );
        }
        for i in 0..7u64 {
            let p = (s.page.0 * rnd(s.seed, 60 + i), s.page.1 * rnd(s.seed, 80 + i));
            fx.dust(p, 0.9 * k, seg(age, 0.0, 0.6), s.seed + i);
        }
    }
}

/// How the elephant runs: in over the shooter's side, to a stand before the enemy, on whom it treads one by one, and off
/// over all of them.
struct Run {
    /// The beat it comes in on.
    enters: f64,
    /// Its middle, and which way it runs.
    x: f64,
    y: f64,
    /// How fast its legs go, 0 to 1.
    pace: f64,
}

impl Run {
    fn new(s: &Strike) -> Run {
        let d = s.dir();
        let (mut top, mut foot, mut near) = (f64::MAX, f64::MIN, f64::MAX);
        for b in &s.blows {
            (top, foot, near) = (top.min(b.at.1), foot.max(b.at.1), near.min(b.at.0 * d));
        }
        if s.blows.is_empty() {
            (top, foot, near) = (s.to.1, s.to.1, s.to.0 * d);
        }
        let last = s.blows.iter().map(|b| 0.5 * b.slot as f64).fold(0.0, f64::max);
        let mid = s.page.1 / 2.0;
        let y = (0.5 * (top + foot)).clamp(mid - 1.2, mid + 1.2);
        // it stands so that a forefoot stretched out before its head comes down on the first of them
        let stands = near - 10.4;
        let enters = -1.9;
        let comes = eo(seg(s.b, enters, -0.3));
        let treads = 1.4 * s.on(0.0, last.max(0.1));
        // (off with a start, and not faster than this: it fills the picture, and what comes from under it is dark)
        let off_ = seg(s.b, last + 0.35, (last + 1.3).clamp(3.3, 3.97));
        let x = stands - 30.0 * (1.0 - comes) + treads + 40.0 * off_ * (0.35 + 0.65 * off_);
        let pace = (1.0 - seg(s.b, -0.8, -0.35)) + seg(s.b, last + 0.35, last + 0.7);
        Run {
            enters,
            x: x * d,
            y,
            pace: pace.clamp(0.0, 1.0),
        }
    }

    fn draw(&self, fx: &mut Fx, s: &Strike) {
        let d = s.dir();
        let way = if d > 0.0 { 0.0 } else { PI };
        let c = (self.x, self.y);
        let stride = sin(s.t * TAU * 2.9) * self.pace;
        let bob = 0.12 * f64::abs(stride);
        let h = MID + 1.1 + bob;
        let place = Place::facing(up(c, h), way);
        // the feet under it, each pair in turn; a forefoot that treads on somebody is drawn by itself
        let mut under = Tool::new(place);
        for (x, y, on) in [(4.0, 4.9, 1.0), (4.0, -4.9, -1.0), (-4.6, 4.5, -1.0), (-4.6, -4.5, 1.0)] {
            foot_from_above(&mut under, (x + 1.9 * stride * on, y), 1.5);
        }
        fx.tool(under);
        let mut nose = None;
        for b in &s.blows {
            let side = (b.at.1 - c.1) * d;
            if side.abs() < 2.6 {
                nose = nose.or(self.nose(s, b, place));
            } else {
                self.tread(fx, s, b, c, way);
            }
        }
        body(fx, s, place, nose, self.swung(s), self.pace);
        // dust in two walls beside it
        let puffs = (11.0 * self.pace) as u64;
        for i in 0..puffs {
            let own = (s.t * 1.9 + i as f64 / 11.0).fract();
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let p = (
                c.0 - d * (1.0 + 11.0 * own),
                c.1 + side * (6.4 + 1.2 * rnd2(s.seed, i) + own),
            );
            fx.puff(
                up(p, MID + 1.4),
                1.5 + 0.7 * rnd(s.seed, 30 + i),
                DUSTY,
                own,
                s.seed + i,
            );
        }
    }

    /// To which side its trunk is thrown, 1 (its left) to -1: away from the foot that treads next.
    fn swung(&self, s: &Strike) -> f64 {
        let mut side = 1.0;
        for b in &s.blows {
            let on = 0.5 * b.slot as f64;
            let from = if (b.at.1 - self.y) * s.dir() < 0.0 { -1.0 } else { 1.0 };
            side = lerp(
                side,
                from,
                if b.slot == 0 {
                    1.0
                } else {
                    eio(seg(s.b, on - 0.45, on - 0.1))
                },
            );
        }
        side
    }

    /// A forefoot on the ball of the blow `b`: lifted before it, its toes down on it on its beat (the ball looks out in
    /// front), drawn back when the body goes over.
    fn tread(&self, fx: &mut Fx, s: &Strike, b: &Blow, c: P, way: f64) {
        let on = 0.5 * b.slot as f64;
        let lifts = eio(seg(s.b, on - 0.62, on - 0.12));
        let back = eio(seg(s.b, on + 0.5, on + 0.9));
        let k = lifts * (1.0 - back);
        let side = if (b.at.1 - c.1) * s.dir() < 0.0 { -1.0 } else { 1.0 };
        let rest = off(c, way, 4.0, side * 4.9);
        if k > 0.0 {
            let falls = ei(seg(s.b, on - 0.14, on));
            let at = along(rest, off(b.at, way, -0.85, 0.0), k);
            let h = MID + 0.5 + 3.2 * lifts * (1.0 - falls);
            let mut t = Tool::new(Place::page(MID + 0.7));
            t.taper(&[off(c, way, 3.4, side * 2.6), at], 1.5, 1.25, SHADE);
            fx.tool(t);
            let mut t = Tool::new(Place::facing(up(at, h), way));
            foot_from_above(&mut t, (0.0, 0.0), 1.35);
            fx.tool(t);
        }
        if s.b < on {
            shaded(fx, b.at, seg(s.b, on - 0.5, on));
        }
        let age = b.age;
        if age >= 0.0 {
            pounded(fx, b.at, 1.9, age, s.seed + b.ball as u64);
            fx.ripple(b.at, 1.6 + 13.0 * age, 1.7, 2.0, 0.6 * fade(age, 0.6));
        }
    }

    /// The ball the trunk goes for, when it lies right before the head: its place seen from the elephant, and how far the
    /// trunk is stretched out to it.
    fn nose(&self, s: &Strike, b: &Blow, place: Place) -> Option<(P, f64)> {
        let on = 0.5 * b.slot as f64;
        let k = eio(seg(s.b, on - 0.5, on)) * (1.0 - eio(seg(s.b, on + 0.45, on + 0.95)));
        let d = s.dir();
        // (its own page has y up)
        let to = (
            (b.at.0 - place.point((0.0, 0.0)).0) * d,
            -(b.at.1 - place.point((0.0, 0.0)).1) * d,
        );
        (k > 0.0).then_some((to, k))
    }
}

/// A foot seen from above on the elephant's own page: the round of it and four ivory nails.
fn foot_from_above(t: &mut Tool, c: P, r: f64) {
    t.oval(c, r, 0.94 * r, SHADE);
    t.oval((c.0 - 0.06 * r, c.1 + 0.08 * r), 0.8 * r, 0.72 * r, HIDE).flat();
    for i in 0..4 {
        let a = (f64::from(i) - 1.5) * 0.46;
        t.oval(
            (c.0 + 0.88 * r * cos(a), c.1 + 0.84 * r * sin(a)),
            0.2 * r,
            0.17 * r,
            IVORY,
        );
    }
}

/// All of it from above on its own page (its head to the right): tail, back, blanket, ears, head, tusks and trunk, which is
/// thrown to the side `swung` or goes for `nose` if that is given.
fn body(fx: &mut Fx, s: &Strike, place: Place, nose: Option<(P, f64)>, swung: f64, pace: f64) {
    let mut t = Tool::new(place);
    let swish = sin(s.t * 9.0);
    t.taper(
        &smooth(&[(-7.6, 0.0), (-8.9, 0.5 * swish), (-10.1, 1.1 * swish)], 4),
        0.34,
        0.16,
        SHADE,
    );
    t.dot((-10.3, 1.2 * swish), 0.34, INK);
    // the back, like a hill
    t.oval((-0.6, 0.0), 7.5, 4.9, SHADE);
    t.oval((-0.5, 0.15), 7.1, 4.5, HIDE).flat();
    t.oval((-0.2, 0.9), 5.6, 2.7, mix(HIDE, PALE, 0.5)).flat();
    for x in [-6.3, -5.7, 4.9, 5.5] {
        let fold: Vec<P> = (0..=6)
            .map(|i| -2.4 + 0.8 * f64::from(i))
            .map(|y| (x + 0.05 * y * y, y))
            .collect();
        t.taper(&fold, 0.07, 0.07, SHADE).flat();
    }
    blanket(&mut t);
    // the neck and the ears, which beat
    t.oval((5.8, 0.0), 2.3, 3.0, HIDE);
    let beat = 0.14 * sin(s.t * 13.0) * (0.4 + 0.6 * pace) + 0.1;
    for side in [-1.0, 1.0] {
        ear(&mut t, (5.9, 1.7), 1.0, side, beat);
    }
    head(&mut t, s, nose, swung);
    fx.tool(t);
}

/// Its blanket: steel blue with a gold hem, a fringe down both sides and a bass clef in the middle.
fn blanket(t: &mut Tool) {
    let cloth = |k: f64| {
        smooth(
            &[
                (3.0 * k, -4.9 * k),
                (3.35 * k, 0.0),
                (3.0 * k, 4.9 * k),
                (-4.3 * k, 4.9 * k),
                (-4.7 * k, 0.0),
                (-4.3 * k, -4.9 * k),
                (3.0 * k, -4.9 * k),
            ],
            2,
        )
    };
    for i in 0..15 {
        let x = -4.2 + 0.5 * f64::from(i);
        for side in [-1.0, 1.0] {
            t.slab(&[(x, side * 4.7), (x + 0.44, side * 4.7), (x + 0.22, side * 5.7)], GOLD);
        }
    }
    let shift = |pts: Vec<P>| -> Vec<P> { pts.into_iter().map(|p| (p.0 - 0.02, p.1)).collect() };
    t.slab(&cloth(1.0), GOLD);
    t.slab(&shift(cloth(0.93)), STEEL).flat();
    // (not as light as it could be: it fills the picture, and is gone from it in two frames)
    t.slab(&shift(cloth(0.76)), mix(STEEL, STEEL_HI, 0.3)).flat();
    // the clef: a dot, its bow, and two points
    let bow = smooth(
        &[
            (-1.5, 0.55),
            (-1.3, 1.35),
            (-0.45, 1.75),
            (0.55, 1.35),
            (0.85, 0.35),
            (0.3, -0.95),
            (-1.5, -2.2),
        ],
        6,
    );
    t.taper(&bow, 0.27, 0.1, GOLD);
    t.dot((-1.25, 0.55), 0.46, GOLD);
    for y in [1.15, 0.0] {
        t.dot((1.75, y), 0.27, GOLD);
    }
}

/// An ear on the side `side`, hung up by its root at `root` (that of the left one), `k` of its size, opened by `beat` more
/// or less.
fn ear(t: &mut Tool, root: P, k: f64, side: f64, beat: f64) {
    let (c, n) = (cos(beat), sin(beat));
    // `far` of its outline out from its middle
    let turned = |far: f64| -> Vec<P> {
        [
            (-0.3, -0.1),
            (-1.5, 1.4),
            (-2.5, 3.7),
            (-1.6, 5.6),
            (0.1, 6.1),
            (1.5, 5.1),
            (2.2, 3.1),
            (1.9, 1.0),
        ]
        .into_iter()
        .map(|(x, y)| (k * far * x, k * lerp(3.0, y, far)))
        .map(|(x, y)| (root.0 + x * c - y * n, side * (root.1 + x * n + y * c)))
        .collect()
    };
    let closed = |mut pts: Vec<P>| {
        pts.push(pts[0]);
        smooth(&pts, 3)
    };
    t.slab(&closed(turned(1.0)), SHADE);
    t.slab(&closed(turned(0.8)), PINK).flat();
    for x in [0.85, 0.15] {
        let vein: Vec<P> = turned(0.55).into_iter().take(4).map(|p| (p.0 + k * x, p.1)).collect();
        t.taper(&vein, 0.07 * k, 0.05 * k, hex(0xb4747f)).flat();
    }
}

/// The head: a grey dome, two small eyes that look at whom it treads on, tusks and the trunk.
fn head(t: &mut Tool, s: &Strike, nose: Option<(P, f64)>, swung: f64) {
    t.oval((7.1, 0.0), 2.7, 2.45, HIDE);
    t.oval((7.2, 0.65), 1.7, 1.15, PALE).flat();
    for side in [-1.0, 1.0] {
        let tusk = smooth(
            &[
                (8.9, 1.2 * side),
                (10.1, 1.95 * side),
                (11.2, 1.8 * side),
                (12.0, 1.1 * side),
            ],
            4,
        );
        t.taper(&tusk, 0.33, 0.16, IVORY);
        t.oval((8.5, 1.72 * side), 0.36, 0.3, WHITE);
        t.dot((8.62, 1.76 * side), 0.17, INK).flat();
    }
    // the trunk, thrown up and to the side, or stretched out to whom it goes for
    let wave = 0.35 * sin(s.t * 7.0);
    let up_ = [
        (8.9, 0.0),
        (10.3, 0.2),
        (11.4, 1.3),
        (11.5, 2.9),
        (10.4, 3.9 + wave),
        (9.3, 3.5 + wave),
    ]
    .map(|(x, y)| (x, y * swung));
    let pts: Vec<P> = match nose {
        // (it lays itself round the ball and pulls tight on the beat)
        Some((to, k)) => (0..6)
            .map(|i| {
                let side = if to.1 < 0.0 { 1.0 } else { -1.0 };
                let round = PI + side * (0.2 - 0.95 * f64::from(i));
                let out = if i == 0 {
                    up_[0]
                } else {
                    polar(to, round, lerp(2.6, 1.42, k * k))
                };
                along(up_[i as usize], out, k)
            })
            .collect(),
        None => up_.to_vec(),
    };
    let line = smooth(&pts, 5);
    t.taper(&line, 0.82, 0.55, HIDE);
    let n = line.len();
    let mut gone = 0.0;
    for (i, q) in line.windows(2).enumerate().skip(1) {
        gone += dist(q[0], q[1]);
        if gone > 0.6 && i + 2 < n {
            gone = 0.0;
            fold(t, q[0], geom_angle(q[0], q[1]), lerp(0.82, 0.55, i as f64 / n as f64));
        }
    }
    tip(t, line[n - 1], geom_angle(line[n - 2], line[n - 1]), 0.56);
}

/// And that is what it ran from: a mouse comes after it, stops, sits up, looks about, and runs on.
fn mouse(fx: &mut Fx, s: &Strike, run: &Run) {
    let d = s.dir();
    let (from, to) = (2.35, 4.4);
    if s.b < from {
        return;
    }
    let mean = s.foes.iter().map(|f| f.at.0).sum::<f64>() / s.foes.len().max(1) as f64;
    let stop = mean - 3.0 * d;
    // it keeps to the row with the most room between the balls
    let y = (0..9)
        .map(|i| run.y - 4.0 + f64::from(i))
        .max_by(|a, b| {
            let room = |y: f64| s.foes.iter().map(|f| (f.at.1 - y).abs()).fold(9.0, f64::min);
            room(*a).total_cmp(&room(*b))
        })
        .unwrap_or(run.y);
    let comes = eo(seg(s.b, from, 2.95));
    let goes = ei(seg(s.b, 3.6, to));
    let x = stop - 9.0 * d * (1.0 - comes) + 14.0 * d * goes;
    let runs = if s.b < 2.95 || s.b > 3.6 { 1.0 } else { 0.0 };
    let looks = (1.0 - runs) * 0.7 * sin(TAU * 1.6 * (s.b - 2.95));
    let way = if d > 0.0 { looks } else { PI + looks };
    let trot = runs * sin(s.t * 60.0);
    let mut t = Tool::new(Place::facing(up((x, y + 0.08 * trot), MID + 0.6), way).scaled(1.35, 1.35));
    let tail = smooth(
        &[
            (-0.5, 0.0),
            (-0.85, 0.16 * trot),
            (-1.2, -0.14),
            (-1.5, 0.1 + 0.1 * trot),
        ],
        4,
    );
    t.taper(&tail, 0.06, 0.04, PINK);
    t.oval((-0.05, 0.0), 0.56, 0.38, hex(0x8a8494));
    t.oval((0.48, 0.0), 0.3, 0.25, hex(0x9c96a6));
    for side in [-1.0, 1.0] {
        t.dot((0.36, 0.28 * side), 0.18, hex(0x8a8494));
        t.dot((0.38, 0.28 * side), 0.1, PINK).flat();
        t.dot((0.6, 0.12 * side), 0.05, INK).flat();
    }
    t.dot((0.78, 0.0), 0.07, PINK);
    fx.tool(t);
    if runs > 0.0 {
        for i in 0..3u64 {
            let own = (s.t * 4.0 + i as f64 / 3.0).fract();
            fx.puff(
                up((x - d * (0.8 + own), y + 0.2 * rnd2(s.seed, i)), LOW),
                0.4,
                DUSTY,
                own,
                s.seed + i,
            );
        }
    }
}

/// What the stampede leaves: a footprint under everybody it trod on.
fn trampled(fx: &mut Fx, s: &Strike) {
    let way = if s.dir() > 0.0 { 0.0 } else { PI };
    for b in s.blows.iter().filter(|b| b.age >= 0.0) {
        footprint(fx, b.at, 1.9, way, 0.6 * eo(seg(b.age, 0.0, 0.05)));
    }
}
