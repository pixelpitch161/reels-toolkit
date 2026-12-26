//! ALTO CLARINET's show ([`Show`]): its four attacks as Bar Fight's page draws them. In every band it is the one nobody
//! has kept a seat for. So it brings chairs, and they are on its side. They have no eyes: a chair looks with its whole
//! back rest, and it runs, scrapes and sits like a dog.
//!
//! - Ordinary, Take a seat (homing): a seat in green leather with cream piping gallops up and turns its seat to the enemy.
//!   Three endings: the folding chair offers itself, is gone from under the enemy, laughs, and in the end sits down on it;
//!   the office chair screws the enemy up, turn by turn, till its seat comes off the top of the screw; the sofa swallows the
//!   enemy, and what comes out first is somebody who has been in there for years.
//! - LV2, FLAT PACK (trap): a long cardboard parcel lands on the enemy, who builds a chair out of it, beautifully, and sits
//!   down, proud. A leg gives way: still proud. One screw is left over. Then it all falls apart.
//! - LV3, MUSICAL CHAIRS (big ring): four chairs, and four who trot round them: three printed notes and the enemy. The music
//!   stops, there is a chair for everybody, and all three sit down on the enemy. One after another they notice. Then its own
//!   chair is free at last; a potted plant sits down there.
//! - LOW, WRONG ROW (every ball): the enemies sit in the cinema. It comes late, with popcorn, and squeezes past their knees
//!   to the end of the row. No seat. And all the way back.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
};
use bf_picture::page::strike::{
    Act, Col, Fx, Hit, HitKind, INK, Kept, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, Wants, Wear, Worn,
    hex, land, mix, up,
};

use super::parts::{CREAM, CREAM_LO, Eyes, STEEL, STEEL_LO};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(take_a_seat).hit(Hit { dust: 0.0, ..Hit::FULL }), /*CAM*/
    lv2: Act::new(flat_pack).marks(assembly).cold(),
    lv3: Act::new(musical_chairs)
        .marks(footprints)
        .cold()
        .camera(Wants::Foes(2.5), -3.5, -0.5),
    low: Act::new(wrong_row)
        .marks(spilt)
        .keeps(souvenir)
        .cold()
        .hit(Hit { star: 0.0, ..Hit::FULL }),
    wears: Some(falls_apart),
};

// ---- what all its chairs are made of

/// Bottle-green leather, the light along its upper edge and the shade along its foot; black rubber and plastic.
const LEATHER: Col = hex(0x1b7f52);
const LEATHER_HI: Col = hex(0x58c890);
const LEATHER_LO: Col = hex(0x0f5a3c);
const RUBBER: Col = hex(0x2c2838);
/// How wide the piping round a cushion is.
const PIPING: f64 = 0.15;

/// The place of a part that hangs on another one at that one's own point `p`, turned by `a` (radians, against the clock on
/// its page): a back rest on its seat.
fn joint(on: Place, p: P, a: f64) -> Place {
    let (c, s) = (cos(a), sin(a));
    let (x, y) = (on.x, on.y);
    Place {
        at: (
            on.at.0 + x.0 * p.0 + y.0 * p.1,
            on.at.1 + x.1 * p.0 + y.1 * p.1,
            on.at.2,
        ),
        x: (x.0 * c + y.0 * s, x.1 * c + y.1 * s),
        y: (y.0 * c - x.0 * s, y.1 * c - x.1 * s),
    }
}

/// The outline of a box round `c`, `hx` and `hy` to its sides, its corners rounded by `r`.
fn rounded(c: P, hx: f64, hy: f64, r: f64) -> Vec<P> {
    let r = r.min(hx).min(hy).max(0.0);
    [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
        .into_iter()
        .zip(0..)
        .flat_map(|((sx, sy), i)| {
            (0..=4).map(move |j| {
                let a = PI / 2.0 * (f64::from(i) + f64::from(j) / 4.0);
                (c.0 + sx * (hx - r) + r * cos(a), c.1 + sy * (hy - r) + r * sin(a))
            })
        })
        .collect()
}

/// A cushion of green leather round `c`, cream piping all round it, lit along its top.
fn cushion(t: &mut Tool, c: P, hx: f64, hy: f64, r: f64) {
    let (ix, iy) = (hx - PIPING, hy - PIPING);
    t.slab(&rounded(c, hx, hy, r), CREAM)
        .slab(&rounded(c, ix, iy, r - PIPING), LEATHER)
        .flat();
    if hy > 0.28 {
        t.slab(&rounded((c.0, c.1 - iy + 0.1), ix - 0.05, 0.1, 0.1), LEATHER_LO)
            .flat()
            .slab(&rounded((c.0, c.1 + iy - 0.13), ix - 0.12, 0.08, 0.08), LEATHER_HI)
            .flat();
    }
}

/// The ball that is struck first: where it stands, till when a show can move it, and what it is.
struct You {
    ball: Option<usize>,
    c: P,
    /// The beat from which on it is gone from here.
    gone: f64,
    /// Whether a dome keeps the first blow off it.
    domed: bool,
    /// Its lids: its own colour, darker.
    lid: Col,
}

impl You {
    /// Of the turn `s`: with no blow it is nobody, at the place where the thing lands.
    fn of(s: &Strike) -> You {
        let own = s.blows.iter().find(|b| b.kind == HitKind::Own);
        let Some(b) = own else {
            return You {
                ball: None,
                c: s.shots.first().map_or(s.to, |shot| shot.at(1.0).0),
                gone: 0.0,
                domed: false,
                lid: s.dark,
            };
        };
        let gone = s.blows.iter().filter(|o| o.ball == b.ball && o.popped);
        You {
            ball: Some(b.ball),
            c: b.at,
            gone: gone.map(|o| 0.5 * o.slot as f64).fold(99.0, f64::min),
            domed: b.shielded,
            lid: mix(b.glass, INK, 0.45),
        }
    }

    /// Whether it is there at the beat `b`. (The picture stands still on the one: a glass that bursts there is whole till
    /// it goes on.)
    fn here(&self, b: f64) -> bool {
        self.ball.is_some() && b <= self.gone
    }

    /// Whether the first blow takes it away.
    fn pops(&self) -> bool {
        self.gone < 0.4
    }

    /// Moves it, as long as it is there.
    fn pose(&self, fx: &mut Fx, b: f64, pose: Pose) {
        if let Some(ball) = self.ball.filter(|_| self.here(b)) {
            fx.pose(ball, pose);
        }
    }

    /// Its eyes, on it as it stands by `pose`; upright, however it is rolled.
    fn eyes(&self, fx: &mut Fx, b: f64, pose: &Pose, eyes: Eyes) {
        self.eyes_at(fx, b, pose, eyes, 0.0);
    }

    /// The same, leaning over by `roll` (radians, clockwise).
    fn eyes_at(&self, fx: &mut Fx, b: f64, pose: &Pose, eyes: Eyes, roll: f64) {
        // (not on a glass that is bursting)
        if self.here(b) && (b < self.gone - 0.02 || self.pops()) && pose.size > 0.3 {
            let at = (self.c.0 + pose.off.0, self.c.1 + pose.off.1);
            let k = pose.size * (1.0 + 0.075 * pose.lift.max(0.0));
            eyes.draw(fx, up(at, MID + 0.3), k, roll);
        }
    }
}

/// A ball pressed flat on the ground by `k`: its foot stays where it is.
fn flat(k: f64) -> Pose {
    Pose {
        off: (0.0, 0.9 * k),
        squash: -k,
        way: PI / 2.0,
        ..Pose::REST
    }
}

/// The shooter claps its hands, as far as a ball has any: a hop and a squash on each of `beats`.
fn claps(fx: &mut Fx, s: &Strike, beats: &[f64]) {
    let up_ = (beats.iter())
        .map(|&b| bump(s.on(b - 0.18, b + 0.02)))
        .fold(0.0, f64::max);
    let down = beats.iter().map(|&b| fade(s.since(b), 0.25)).fold(0.0, f64::max);
    fx.pose(
        s.who,
        Pose {
            off: (0.0, -0.3 * up_ + 0.2 * down),
            squash: 0.14 * up_ - 0.24 * down,
            way: PI / 2.0,
            ..Pose::REST
        },
    );
}

// ---- TAKE A SEAT

/// It leaves the shooter, and it is there; the polite one earlier, for you are to sit a while.
const LEAVES: f64 = -2.5;
const COMES: f64 = -1.2;
const COMES_SOON: f64 = -1.6;

/// A seat runs up on its own legs and offers itself.
fn take_a_seat(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    claps(fx, s, &[-4.0, -3.5]);
    let you = You::of(s);
    match s.nth % 3 {
        0 => polite(fx, s, &you),
        1 => office(fx, s, &you),
        _ => sofa(fx, s, &you),
    }
}

/// Where a seat that is there at the beat `there` is on its way at the beat `b`: from beside the shooter to `to`, and how
/// far (0 to 1).
fn runs(s: &Strike, to: P, there: f64, b: f64) -> (P, f64) {
    let from = (s.me.0 + 2.7 * s.dir(), s.me.1 + 0.2);
    let u = seg(b, LEAVES, there);
    let Some(shot) = s.shots.first() else {
        return (along(from, to, eio(u)), u);
    };
    // (its flight's own way, bent so that it starts beside the shooter and ends beside the ball)
    let v = eio(u);
    let p = shot.at(v).0;
    let (a, z) = (shot.at(0.0).0, shot.at(1.0).0);
    (
        (
            p.0 + (from.0 - a.0) * (1.0 - v) + (to.0 - z.0) * v,
            p.1 + (from.1 - a.1) * (1.0 - v) + (to.1 - z.1) * v,
        ),
        u,
    )
}

/// The folding chair, seen from the side. On its own page the middle of its seat is 0, its front to the right, its feet
/// 1.75 down.
#[derive(Clone, Copy)]
struct Folding {
    at: P,
    h: f64,
    /// Which way its front looks: 1 right, -1 left, between them as it turns.
    faces: f64,
    /// How it leans (radians, clockwise on the screen).
    roll: f64,
    /// How far its back is bent forward over the seat, and how far its head, the back rest, nods on top of it.
    neck: f64,
    nod: f64,
    /// Its feet: the near front one, the near hind one, and the two behind them.
    feet: [P; 4],
    /// How far its hind legs are drawn to the front, as those of one who sits.
    sits: f64,
}

/// You sit on it.
const SITS: f64 = -1.0;
/// How far its feet are below its seat.
const LEGS: f64 = 1.75;
/// Where its feet are as it stands.
const STANDS: [P; 4] = [(0.95, -LEGS), (-1.05, -LEGS), (1.25, -1.55), (-0.75, -1.55)];
/// Where they are as it sits on something, its legs crossed.
const CROSSED: [P; 4] = [(2.65, -0.75), (1.75, -1.75), (1.9, -1.6), (1.55, -1.6)];
/// And where its knees are then: one over the other.
const KNEES: [P; 2] = [(1.95, 0.3), (1.85, -0.2)];

impl Folding {
    fn at(at: P, faces: f64) -> Folding {
        Folding {
            at,
            h: MID + 0.5,
            faces,
            roll: 0.0,
            neck: 0.0,
            nod: 0.0,
            feet: STANDS,
            sits: 0.0,
        }
    }

    fn draw(&self, fx: &mut Fx) {
        // (as it turns it is narrow, never nothing)
        let wide = if self.faces.abs() < 0.12 { 0.12 } else { self.faces };
        let on = Place::facing(up(self.at, self.h), self.roll).scaled(wide, 1.0);
        let front = (0.8, -0.05);
        let hind = along((-0.8, -0.05), (0.75, 0.1), self.sits);
        let far = |p: P| (p.0 + 0.25, p.1 + 0.15);
        let mut t = Tool::new(on);
        t.rod(far(hind), self.feet[2], 0.14, STEEL_LO)
            .rod(far(front), self.feet[3], 0.14, STEEL_LO)
            .dot(self.feet[2], 0.2, RUBBER)
            .dot(self.feet[3], 0.2, RUBBER);
        fx.tool(t);
        let mut t = Tool::new(on);
        // (its legs are straight till it sits: then they have knees)
        let knee = |i: usize, from: P| along(along(from, self.feet[i], 0.5), KNEES[i], self.sits);
        t.taper(&[front, knee(1, front), self.feet[1]], 0.17, 0.17, STEEL)
            .dot(self.feet[1], 0.25, RUBBER);
        fx.tool(t);
        let mut t = Tool::new(on);
        t.taper(&[hind, knee(0, hind), self.feet[0]], 0.17, 0.17, STEEL)
            .dot(self.feet[0], 0.25, RUBBER);
        fx.tool(t);
        let neck = joint(on, (-0.98, 0.0), 0.16 - self.neck);
        let mut t = Tool::new(neck);
        t.rod((0.0, 0.0), (0.0, 1.8), 0.17, STEEL);
        fx.tool(t);
        let mut t = Tool::new(joint(neck, (0.0, 1.35), -self.nod));
        cushion(&mut t, (0.06, 0.3), 0.37, 0.9, 0.34);
        fx.tool(t);
        let mut t = Tool::new(on);
        cushion(&mut t, (0.1, 0.1), 1.4, 0.36, 0.32);
        fx.tool(t);
    }
}

/// A dog's bound, `ph` bounds since it set off, for one that runs with its head, the back rest, first: where its feet
/// are, how high it is off the ground, how it rocks.
fn bounds(ph: f64) -> ([P; 4], f64, f64) {
    let long = |ph: f64| 0.5 - 0.5 * cos(TAU * ph);
    let foot = |side: f64, ph: f64| {
        let e = long(ph);
        (side * lerp(0.35, 1.75, e), -LEGS + 0.95 * e)
    };
    (
        [
            foot(1.0, ph),
            foot(-1.0, ph + 0.07),
            foot(1.0, ph - 0.08),
            foot(-1.0, ph),
        ],
        0.95 * long(ph),
        0.2 * sin(TAU * ph),
    )
}

/// It scrapes the ground with a forefoot on the beats -4 and -3.5: how far through the scrape it is, 0 as it does not.
fn scrapes(s: &Strike) -> f64 {
    [-4.0, -3.5]
        .iter()
        .map(|&b| bump(s.on(b - 0.05, b + 0.42)))
        .fold(0.0, f64::max)
}

/// THE POLITE CHAIR: you sit down, it is gone from under you, and laughs. You stay on the floor, on purpose; so it sits
/// down on you.
fn polite(fx: &mut Fx, s: &Strike, you: &You) {
    let (d, b, c) = (s.dir(), s.b, you.c);
    // where its seat is as it stands on the ground beside the ball, `x` toward the enemy from the ball's middle
    let stand = |x: f64| (c.0 + d * x, c.1 + 1.0 - LEGS);
    let aside = -2.95;
    let mut chair = Folding::at(stand(-2.9), d);
    if b < COMES_SOON {
        // it stands there, scrapes, and is off, its head first
        let (p, u) = runs(s, stand(-2.9), COMES_SOON, b);
        chair.at = p;
        chair.faces = -d;
        if u <= 0.0 {
            let up_ = pop(s.on(-4.35, -4.0));
            let k = scrapes(s);
            chair.at.1 += 1.2 * (1.0 - up_);
            chair.feet[1] = (-1.05 - 0.7 * k, -LEGS + 0.5 * k);
            (chair.neck, chair.nod) = (-0.45 * k, -0.35 * k);
            chair.roll = 0.12 * d * k;
            for b0 in [-4.0, -3.5] {
                let u = s.on(b0 + 0.3, b0 + 0.9);
                fx.puff(up((p.0 + 0.6 * d, p.1 + 1.7), LOW), 0.5, CREAM_LO, u, s.seed + 3);
            }
        } else {
            let (feet, hop, rock) = bounds(4.0 * u);
            chair.feet = feet;
            chair.at.1 -= hop;
            chair.roll = -d * rock;
            (chair.neck, chair.nod) = (-0.35 - 0.25 * rock, 0.3 + 0.8 * rock);
            for i in 0..4 {
                let b0 = lerp(LEAVES, COMES_SOON, f64::from(i) / 4.0);
                let (p, _) = runs(s, stand(-2.9), COMES_SOON, b0);
                fx.puff(
                    up((p.0, p.1 + 1.7), LOW),
                    0.55,
                    CREAM_LO,
                    s.on(b0, b0 + 0.7),
                    s.seed + 5 + i as u64,
                );
            }
        }
        chair.draw(fx);
        return;
    }
    let offered = you.here(0.4) && !you.domed || b < 0.0;
    if b < 0.0 {
        fx.no_ring();
        // round it turns, and in under you
        let turned = eio(s.on(COMES_SOON, -1.4));
        chair.faces = -d * cos(PI * turned);
        let x = lerp(-2.9, 0.0, eio(s.on(-1.5, -1.26)));
        let pulls = s.on(-0.25, -0.03);
        let x = lerp(x, aside, eo(pulls));
        if you.domed || you.ball.is_none() {
            // (nobody comes out of a dome: it runs into it)
            chair.at = stand(lerp(-3.4, -2.9, ei(s.on(-0.4, 0.0))));
        } else {
            chair.at = stand(x);
            // (it nods: please)
            chair.nod = 0.35 * bump(s.on(-0.85, -0.5));
            chair.roll = -0.22 * d * bump(pulls);
            let hop = s.on(-1.32, SITS);
            let high = -LEGS - 0.42;
            let falls = ei(s.on(-0.13, 0.0));
            let age = s.since(SITS);
            let mut pose = Pose {
                off: (0.0, high * eo(hop) * (1.0 - falls) - 0.8 * bump(hop)),
                squash: -0.2 * fade(age, 0.16) + 0.16 * s.on(-0.13, 0.0),
                way: PI / 2.0,
                // (it settles down on it, left and right)
                roll: 9.0 * sin(TAU * 1.5 * (b - SITS)) * s.on(SITS, SITS + 0.1) * (1.0 - s.on(-0.45, -0.3)),
                ..Pose::REST
            };
            pose.off.1 += 0.18 * fade(age, 0.16);
            you.pose(fx, b, pose);
            // a chair, for it! And then it hangs in the air a moment, as one does
            let blink = 1.0 - bump(s.on(-0.8, -0.68));
            let eyes = if b > -0.24 {
                Eyes {
                    wide: 1.3,
                    ..Eyes::to((0.0, -1.0), you.lid)
                }
            } else if b > SITS {
                Eyes {
                    open: blink,
                    wide: 1.1,
                    ..Eyes::to((0.0, 0.15), you.lid)
                }
            } else {
                Eyes::to((-d, -0.4), you.lid)
            };
            if b > COMES_SOON + 0.1 {
                you.eyes(fx, b, &pose, eyes);
            }
            if pulls > 0.0 {
                let from = stand(aside + 1.6);
                let way = if d > 0.0 { PI } else { 0.0 };
                fx.streaks(up((from.0, from.1 + 0.4), LOW), way, 2.6, 1.6, WHITE, 0.9);
            }
        }
        chair.draw(fx);
        return;
    }
    if you.domed {
        // off the dome, over on its back, its legs in the air; and up again
        let over = eo(s.on(0.0, 0.7)) * (1.0 - eio(s.on(1.9, 2.3)));
        chair.at = stand(-2.9 - 1.6 * eo(s.on(0.0, 0.7)));
        chair.at.1 += 0.95 * over - 1.3 * bump(s.on(0.0, 0.7));
        chair.roll = -1.75 * d * over;
        for (i, foot) in chair.feet.iter_mut().enumerate() {
            foot.0 += 0.3 * over * sin(9.0 * s.t + i as f64);
        }
    } else if !offered {
        // nobody there: its seat stays out for a while, then it sits down there itself
        chair.at = stand(aside);
        let look = eio(s.on(0.4, 0.8)) * (1.0 - s.on(1.0, 1.1));
        (chair.neck, chair.nod) = (0.35 * look, 0.7 * look);
        chair.nod += 0.12 * sin(TAU * 2.0 * b) * look;
    } else {
        chair.at = stand(aside);
        // it cannot help it: it holds its sides, and its back rest rattles
        let laughs = s.on(0.45, 0.55) * (1.0 - s.on(1.45, 1.7));
        let ha = sin(TAU * 3.0 * b + 1.1);
        chair.at.1 -= 0.16 * laughs * ha.abs();
        chair.roll = 0.07 * laughs * ha * d;
        (chair.neck, chair.nod) = (0.12 * laughs, laughs * (0.45 * ha - 0.1));
        if laughs > 0.3 {
            let head = (chair.at.0 - 0.85 * d, chair.at.1 - 1.75);
            for (far, a) in [(1.0, -0.75 * PI), (1.0, -0.2 * PI)] {
                let r = far + 0.12 * ha;
                fx.arc3(up(head, MID + 0.6), r, a - 0.35, a + 0.35, 0.09, WHITE, 1.0);
            }
        }
        chair.feet[1].1 += 0.3 * laughs * ha.max(0.0);
        chair.feet[0].1 += 0.3 * laughs * (-ha).max(0.0);
        // and then down at you
        let down = eio(s.on(1.8, 2.05)) * (1.0 - s.on(2.5, 2.6));
        (chair.neck, chair.nod) = (chair.neck + 0.45 * down, chair.nod + 0.75 * down);
    }
    // up, and it sits down: on you, or where you were
    let lands = if offered || you.domed { 3.0 } else { 1.5 };
    let soft = you.here(lands);
    let jump = s.on(lands - 0.45, lands);
    let sits = s.on(lands - 0.2, lands);
    if jump > 0.0 || b >= lands {
        let seat = if soft { 0.72 } else { 0.1 };
        let to = (c.0 - 0.15 * d, c.1 + 1.0 - 0.5 - 1.05 * seat);
        chair.at = along(chair.at, to, eio(jump));
        chair.at.1 -= 2.1 * bump(jump);
        let age = s.since(lands);
        let gives = 0.16 * ring(age, 3.0, 0.5);
        chair.at.1 += gives;
        chair.roll = lerp(chair.roll, -0.1 * d, sits) + 0.5 * d * bump(jump);
        chair.neck = lerp(chair.neck, -0.3, sits) + 0.3 * gives;
        chair.nod = lerp(chair.nod, -0.15, sits);
        chair.sits = sits;
        for (foot, &crossed) in chair.feet.iter_mut().zip(&CROSSED) {
            *foot = along(*foot, crossed, eio(sits));
        }
        // (the upper foot rocks, very content)
        chair.feet[0].1 += 0.2 * sin(TAU * b) * s.on(lands + 0.3, lands + 0.6);
        fx.dust((c.0, c.1 + 0.8), 2.0, seg(age, 0.0, 0.5), s.seed + 11);
    }
    chair.draw(fx);
    fx.dust((c.0, c.1 + 0.8), 2.0, seg(s.now, 0.05, 0.6), s.seed + 12);
    if !you.here(b) {
        return;
    }
    let mut pose;
    let mut eyes = Eyes::to((-d, 0.15), you.lid);
    if b < 2.9 {
        let hurt = if you.domed { 0.0 } else { 1.0 };
        // flat; up again; you glare; and you have had enough
        let k = hurt * (0.42 * (1.0 - eo(s.on(0.3, 0.7))) - 0.1 * bump(s.on(0.4, 0.8)));
        let stays = eio(s.on(1.5, 1.9));
        pose = flat(k + 0.16 * stays);
        pose.roll = 12.0 * d * stays;
        eyes.open = lerp(1.0, 0.55, s.on(0.9, 1.0)) * (1.0 - s.on(1.75, 1.95));
        let jumps = s.on(2.6, 2.8);
        if jumps > 0.0 {
            // (a shadow over it)
            eyes = Eyes {
                wide: 1.0 + 0.3 * jumps,
                ..Eyes::to((0.0, 1.0), you.lid)
            };
            pose.squash *= 1.0 - jumps;
            pose.off.1 *= 1.0 - jumps;
        }
        if you.domed {
            return;
        }
        if b > 0.7 {
            you.eyes(fx, b, &pose, eyes);
        }
    } else {
        pose = flat(0.46 + 0.08 * ring(s.since(3.0), 3.0, 0.5));
        let eyes = Eyes {
            wide: 1.25,
            ..Eyes::to((0.0, 0.8), you.lid)
        };
        you.eyes(fx, b, &pose, Eyes { wide: 1.15, ..eyes });
    }
    you.pose(fx, b, pose);
}

/// The office chair, seen from above: its foot, a star of five on castors, and its seat, which its screw carries up (on
/// the screen up the page, and toward us).
#[derive(Clone, Copy)]
struct Office {
    foot: P,
    /// How far its star is turned, and its seat (radians); the back rest is behind it: at 0 up the screen.
    star: f64,
    seat: f64,
    /// How far its screw is out, in balls.
    out: f64,
    /// How the screw leans over to the side.
    lean: f64,
}

/// How long the whole screw is, and how much bigger the seat is up there, near us.
const SCREW: f64 = 4.0;
const NEARER: f64 = 0.6;

impl Office {
    /// Where its seat is, and how big there.
    fn top(&self) -> (P, f64) {
        let (x, y) = (self.out * sin(self.lean), self.out * cos(self.lean));
        ((self.foot.0 + x, self.foot.1 - y), 1.0 + NEARER * self.out / SCREW)
    }

    /// The star on its castors, and the screw standing up out of it to `top`.
    fn foot(&self, fx: &mut Fx, top: P) {
        let mut t = Tool::new(Place::facing(up(self.foot, LOW - 0.2), self.star));
        let toe = |i: i32, far: f64| polar((0.0, 0.0), f64::from(i) * TAU / 5.0 + 0.3, far);
        for i in 0..5 {
            t.taper(&[(0.0, 0.0), toe(i, 2.0)], 0.32, 0.2, RUBBER);
        }
        for i in 0..5 {
            t.dot(toe(i, 2.05), 0.36, STEEL).dot(toe(i, 2.05), 0.15, RUBBER).flat();
        }
        t.dot((0.0, 0.0), 0.55, STEEL);
        fx.tool(t);
        let long = dist(self.foot, top);
        if long < 0.35 {
            return;
        }
        // its thread runs up as it turns
        let mut t = Tool::new(Place::along(up(self.foot, LOW), angle(self.foot, top)));
        t.rod((0.0, 0.0), (long, 0.0), 0.4, STEEL).metal();
        let n = (long / 0.42) as i32;
        let turned = (self.seat / TAU).rem_euclid(1.0);
        for i in 0..=n {
            let x = 0.42 * (f64::from(i) + turned);
            if x < long - 0.1 {
                t.rod((x - 0.1, -0.35), (x + 0.1, 0.35), 0.075, RUBBER).flat();
            }
        }
        fx.tool(t);
    }

    /// The shadow of its seat on the page: the higher that is, the farther off it lies, and the paler.
    fn shadow(&self, fx: &mut Fx, d: f64) {
        let u = (self.out / SCREW).clamp(0.0, 1.0);
        let at = (self.foot.0 + d * 3.0 * u, self.foot.1 + 0.35 * u);
        fx.paper()
            .oval(at, 1.5 + 0.5 * u, 1.45 + 0.1 * u, 0.0, INK, lerp(0.6, 0.22, u));
    }

    /// Its seat, round `at`, `k` big, at the height `h`: the cushion, two arms and the back rest bent round it.
    fn seat(&self, fx: &mut Fx, at: P, k: f64, h: f64) {
        let on = Place::facing(up(at, h), self.seat).scaled(k, k);
        let mut t = Tool::new(on);
        for x in [-1.0, 1.0] {
            t.taper(&[(1.5 * x, 0.7), (1.5 * x, -0.8)], 0.22, 0.22, RUBBER);
        }
        fx.tool(t);
        let mut t = Tool::new(on);
        cushion(&mut t, (0.0, -0.05), 1.42, 1.35, 0.85);
        fx.tool(t);
        let bow = |r0: f64, r1: f64| -> Vec<P> {
            let at = |i: i32, r: f64| {
                let a = PI * (0.2 + 0.06 * f64::from(i));
                (r * cos(a), r * sin(a) - 0.2)
            };
            (0..=10)
                .map(|i| at(i, r1))
                .chain((0..=10).rev().map(|i| at(i, r0)))
                .collect()
        };
        let mut t = Tool::new(on);
        t.slab(&bow(1.42, 2.25), CREAM)
            .slab(&bow(1.57, 2.1), LEATHER)
            .flat()
            .slab(&bow(1.9, 2.02), LEATHER_HI)
            .flat();
        fx.tool(t);
    }
}

/// THE OFFICE CHAIR: it rams you, and you sit. Every turn its screw carries you higher, till you look us in the eye; and
/// over you go.
fn office(fx: &mut Fx, s: &Strike, you: &You) {
    let (d, b, c) = (s.dir(), s.b, you.c);
    // its back is behind it as it faces the enemy
    let behind = -d * PI / 2.0;
    let gate = (c.0 - 4.2 * d, c.1);
    let mut chair = Office {
        foot: gate,
        star: 0.0,
        seat: behind,
        out: 0.0,
        lean: 0.0,
    };
    let falls = 3.0;
    let rides = !you.domed && you.ball.is_some();
    let stays = rides && !you.pops();
    if b < 0.0 {
        let (p, u) = runs(s, gate, COMES, b);
        // it scrapes with its castors, whirls over, and turns to you; a run-up, and
        let k = scrapes(s);
        chair.foot = (p.0 - 0.4 * d * k, p.1);
        chair.star = -0.7 * k * d + 1.6 * PI * eio(u);
        chair.seat = behind + 0.35 * k * d - d * 2.0 * TAU * eio(u) + d * 0.5 * bump(s.on(-1.15, -0.85));
        if b < -3.9 {
            chair.foot.1 += 1.2 * (1.0 - pop(s.on(-4.35, -4.0)));
        }
        let rams = s.on(-0.62, 0.0);
        let to = if you.domed { c.0 - 3.6 * d } else { c.0 + 0.42 * d };
        chair.foot.0 += (to - gate.0) * ei(rams) - 0.7 * d * bump(s.on(-0.95, -0.4));
        if rams > 0.3 {
            fx.streaks(
                up((chair.foot.0 - 2.2 * d, c.1), LOW),
                if d > 0.0 { 0.0 } else { PI },
                2.6,
                1.3,
                WHITE,
                0.9,
            );
        }
        for i in 0..4 {
            let b0 = lerp(LEAVES, COMES, f64::from(i) / 4.0);
            let (p, _) = runs(s, gate, COMES, b0);
            fx.puff(
                up((p.0, p.1 + 1.2), LOW - 0.2),
                0.55,
                CREAM_LO,
                s.on(b0, b0 + 0.7),
                s.seed + 5 + i as u64,
            );
        }
        let (at, k) = chair.top();
        chair.foot(fx, at);
        chair.seat(fx, at, k, LOW);
        return;
    }
    if you.domed {
        // off the dome it spins away; and it comes again
        let away = lerp(-3.6, -5.0, eo(s.on(0.0, 1.2)));
        chair.foot = (c.0 + d * lerp(away, 0.42, ei(s.on(2.3, 3.0))), c.1);
        chair.seat = behind + d * 2.0 * TAU * eo(s.on(0.0, 2.2));
        chair.star = 2.0 * eo(s.on(0.0, 1.4));
        let (at, k) = chair.top();
        chair.foot(fx, at);
        chair.seat(fx, at, k, LOW);
        return;
    }
    // round and round: a turn a beat, and every one a thread higher
    let ends = if stays { 2.45 } else { 1.1 };
    let u = s.on(0.12, ends);
    let turns = if stays { 3.0 } else { 2.0 };
    chair.seat = behind + d * turns * TAU * (0.35 * u + 0.65 * eio(u));
    chair.star = 1.6 * PI;
    // (its foot goes a little down the page, so that there is room above it)
    chair.foot = (c.0 + 0.42 * d * (1.0 - eo(s.on(0.1, 0.5))), c.1 + 2.45 * u);
    chair.out = SCREW * eio(u);
    if !stays {
        // nobody on it: round it goes and up all the same, a wobble, and off the top of its screw comes the seat, and flops
        // down beside it; the screw has noticed nothing and turns on
        let off_ = s.on(1.26, 1.5);
        let age = s.since(1.5);
        chair.foot.1 = c.1 + 1.6 * u;
        chair.out = 0.8 * SCREW * eio(u);
        chair.lean = 0.1 * d * sin(TAU * 2.0 * (b - 1.0)) * bump(s.on(1.0, 1.3)) + 0.06 * ring(s.since(1.26), 2.5, 0.8);
        let (top, big) = chair.top();
        let mut screw = chair;
        screw.seat += d * TAU * 1.5 * eo(s.on(1.26, 2.4));
        if off_ <= 0.0 {
            chair.shadow(fx, d);
        }
        screw.foot(fx, top);
        // (it lies there leaning on the foot, on the side it came from)
        let lies = (c.0 - 2.3 * d, c.1 + 0.9);
        let mut at = along(top, lies, 0.45 * off_ + 0.55 * off_ * off_);
        at.1 -= 0.9 * bump(off_) + 0.3 * bump(seg(age, 0.0, 0.2));
        chair.seat += -d * (0.9 * eo(off_) + 0.12 * ring(age, 3.0, 0.5));
        chair.seat(fx, at, lerp(big, 0.95, ei(off_)), LOW + 0.2);
        if age > 0.0 {
            fx.dust((lies.0, lies.1 + 0.8), 2.2, seg(age, 0.0, 0.5), s.seed + 21);
        }
        return;
    }
    // a wobble; and over: the foot shoots out from under it, and where it stood you come down
    let sways = s.on(2.45, 2.75);
    chair.lean = 0.12 * sin(TAU * 2.2 * (b - 2.45)) * sways * (1.0 - s.on(2.78, 2.8));
    // off the top of the screw comes the seat, with you: the foot shoots away one way, and for a moment you hang there
    let slides = eo(s.on(2.58, 2.76));
    let tips = ei(s.on(2.78, falls));
    let after = s.since(falls);
    let (mut at, mut k) = chair.top();
    if slides <= 0.0 {
        chair.shadow(fx, d);
        chair.foot(fx, at);
        chair.seat(fx, at, k, LOW + 0.2);
    } else {
        let rolls = eio(s.on(3.05, 3.9));
        chair.lean = lerp(lerp(chair.lean, 0.12 * d, slides), 0.62 * PI * d, tips);
        chair.foot = (
            c.0 - d * (lerp(2.35 * slides, 2.7, tips) + 1.5 * rolls),
            c.1 + lerp(lerp(2.45, 2.2, slides), 0.55, tips),
        );
        chair.star = 1.6 * PI - d * (0.6 * slides + 0.6 * tips + 2.4 * rolls);
        chair.out = SCREW * lerp(lerp(1.0, 0.95, slides), 0.45, tips);
        let screw = chair.top().0;
        // (what is up in the air has its shadow on the page)
        let under = (c.0 + d * lerp(2.6, 0.4, tips), c.1 + 0.8);
        fx.paper()
            .oval(under, 1.9, 1.5, 0.0, INK, 0.3 * slides * (1.0 - s.on(2.95, falls)));
        chair.foot(
            fx,
            along(screw, (chair.foot.0, chair.foot.1 - 1.35), eo(s.on(3.0, 3.3))),
        );
        // the seat hangs, falls, hops once and lies there on its back
        let hops = seg(after, 0.0, 0.32);
        let hangs = (c.0 + 1.1 * d, c.1 - 1.3 + 0.12 * s.on(2.7, 2.78));
        at = along(along(at, hangs, slides), (c.0 + 0.4 * d, c.1 - 0.2), tips);
        at = (at.0 + 2.5 * d * eo(hops), at.1 + 0.9 * eo(hops) - 1.1 * bump(hops));
        k = lerp(lerp(k, 1.42, slides), 0.92, tips);
        let mut seat = chair;
        seat.seat = chair.seat + d * (1.35 * slides - 0.3 * tips + 1.3 * eo(hops));
        seat.seat(fx, at, k, LOW + 0.2);
    }
    if !you.here(b) {
        return;
    }
    // on its seat, and as that falls down to your own place
    let top = along(at, c, tips);
    let mut pose = Pose {
        off: (top.0 - c.0, top.1 - c.1),
        size: lerp(k, 1.0, tips),
        roll: (chair.seat - behind).to_degrees(),
        ..Pose::REST
    };
    if slides > 0.0 {
        pose.roll = d * (30.0 * slides + 170.0 * tips) * (1.0 - s.on(falls, falls + 0.1));
        if b >= falls {
            pose = flat(0.4 * (1.0 - eo(seg(after, 0.1, 0.4))) + 0.12 * ring(after, 3.0, 0.6));
        }
    }
    you.pose(fx, b, pose);
    let on = up((c.0 + pose.off.0, c.1 + pose.off.1), MID + 0.3);
    if b > 0.95 && b < (falls + 0.25).min(you.gone - 0.02) {
        // it goes round in its eyes too
        dizzy(
            fx,
            on,
            pose.size,
            d * 2.2 * TAU * b.min(falls),
            pose.roll.to_radians() * f64::from(b < 2.4),
        );
    } else if b >= falls + 0.25 {
        // it looks after the foot, which goes home by itself
        you.eyes(
            fx,
            b,
            &pose,
            Eyes {
                open: 0.7,
                ..Eyes::to((-d, 0.0), you.lid)
            },
        );
    }
    if after > 0.0 {
        fx.dust((c.0, c.1 + 0.6), 2.2, seg(after, 0.0, 0.5), s.seed + 22);
    }
}

/// The eyes of a ball that has been turned too often, on the ball `r` in radius round `at`: two spirals, turned by `turned`
/// (radians); the ball is rolled by `roll`.
fn dizzy(fx: &mut Fx, at: P3, r: f64, turned: f64, roll: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(r, r));
    for x in [-0.42, 0.42] {
        let c = (x, 0.12);
        t.dot(c, 0.4, WHITE).flat();
        let coil: Vec<P> = (0..=18)
            .map(|i| f64::from(i) / 18.0)
            .map(|u| polar(c, turned + 1.7 * TAU * u, 0.04 + 0.27 * u))
            .collect();
        t.taper(&coil, 0.05, 0.06, INK).flat();
    }
    fx.tool(t);
}

/// The sofa, seen from the front. On its own page the middle of its two seat cushions is a little below 0, its feet 1.85
/// down, its arms 3.6 to the sides.
#[derive(Clone, Copy)]
struct Sofa {
    at: P,
    k: f64,
    roll: f64,
    /// How far its two cushions gape, and which of them has a lump (-1 the left one, 1 the right one) and how big.
    gapes: f64,
    lump: (f64, f64),
    /// How far its little feet are apart as it runs, -1 to 1.
    trots: f64,
    /// How fat it is for a moment: it gulps.
    fat: f64,
}

impl Sofa {
    fn at(at: P) -> Sofa {
        Sofa {
            at,
            k: 1.0,
            roll: 0.0,
            gapes: 0.0,
            lump: (1.0, 0.0),
            trots: 0.0,
            fat: 0.0,
        }
    }

    fn place(&self, h: f64) -> Place {
        let foot = 1.85 * self.k * self.fat;
        Place::facing(up((self.at.0, self.at.1 + foot), h), self.roll)
            .scaled(self.k * (1.0 + 0.6 * self.fat), self.k * (1.0 - self.fat))
    }

    /// What of it is behind one who sits on it: its feet, its back and two cushions leaning on that.
    fn back(&self, fx: &mut Fx, h: f64) {
        let on = self.place(h);
        let mut t = Tool::new(on);
        for (i, x) in [-2.9, -1.9, 1.9, 2.9].into_iter().enumerate() {
            let step = 0.55 * self.trots * if i % 2 == 0 { 1.0 } else { -1.0 };
            t.taper(&[(x, -1.2), (x + step, -1.9 + 0.3 * step.abs())], 0.24, 0.17, STEEL);
        }
        fx.tool(t);
        let mut t = Tool::new(on);
        cushion(&mut t, (0.0, 0.7), 2.95, 1.35, 0.6);
        fx.tool(t);
        for x in [-1.0, 1.0] {
            let mut t = Tool::new(on);
            cushion(&mut t, (1.3 * x, 0.75), 1.3, 1.1, 0.5);
            fx.tool(t);
        }
    }

    /// What is before them: its front, the two seat cushions, between which one gets lost, and its arms.
    fn front(&self, fx: &mut Fx, h: f64) {
        let on = self.place(h);
        let mut t = Tool::new(on);
        cushion(&mut t, (0.0, -1.05), 2.75, 0.42, 0.2);
        fx.tool(t);
        for x in [-1.0, 1.0] {
            let seat = joint(on, ((1.28 + self.gapes) * x, -0.35), -0.3 * self.gapes * x);
            let mut t = Tool::new(seat);
            let bulge = if x == self.lump.0 { self.lump.1 } else { 0.0 };
            if bulge > 0.03 {
                // the cushion swells over what is under it
                let swollen = |g: f64| -> Vec<P> {
                    (0..=14)
                        .map(|i| -1.0 + f64::from(i) / 7.0)
                        .map(|v| {
                            let hill = 0.5 + 0.5 * cos(PI * v);
                            ((1.3 - g) * v, 0.48 - g + 1.15 * bulge * hill)
                        })
                        .chain([(1.3 - g, -0.48 + g), (-1.3 + g, -0.48 + g)])
                        .collect()
                };
                t.slab(&swollen(0.0), CREAM).slab(&swollen(PIPING), LEATHER).flat();
                let shine = |v: f64| (1.15 * v, 0.24 + 1.12 * bulge * (0.5 + 0.5 * cos(PI * v)));
                t.taper(&[shine(-0.5), shine(-0.3), shine(-0.05)], 0.09, 0.09, LEATHER_HI)
                    .flat();
            } else {
                cushion(&mut t, (0.0, 0.0), 1.3, 0.48, 0.35);
            }
            fx.tool(t);
        }
        for x in [-1.0, 1.0] {
            let mut t = Tool::new(on);
            cushion(&mut t, (3.0 * x, -0.55), 0.58, 1.0, 0.3);
            t.dot((3.0 * x, 0.55), 0.8, CREAM)
                .dot((3.0 * x, 0.55), 0.8 - PIPING, LEATHER)
                .flat()
                .dot((3.0 * x, 0.55), 0.17, CREAM)
                .flat();
            fx.tool(t);
        }
    }
}

/// The dust of years, and what is grey with it.
const FLUFF: Col = hex(0xcfcadb);
const FLUFF_LO: Col = hex(0x9a94ab);

/// A tuft of lint that hangs on at `foot` and grows toward `a`, `r` long: a few lumps, no two of a size, that bend over to
/// one side, and loose threads out of them. `odd` picks which side.
fn tuft(t: &mut Tool, foot: P, a: f64, r: f64, odd: usize, col: Col) {
    let bend: f64 = if odd.is_multiple_of(2) { 0.55 } else { -0.6 };
    for (at, far, long) in [(-0.7, 0.5, 0.95), (0.35, 0.75, 1.25)] {
        let at = a + at * bend.signum();
        t.taper(
            &[
                polar(foot, at, 0.3 * r),
                polar(foot, at + 0.1 * bend, far * r),
                polar(foot, at + 0.75 * bend, long * r),
            ],
            0.1,
            0.035,
            col,
        );
    }
    for (at, far, big) in [(-1.3, 0.42, 0.3), (0.0, 0.2, 0.5), (0.45, 0.6, 0.38), (1.3, 0.85, 0.24)] {
        t.dot(polar(foot, a + at * bend, far * r), big * r, col);
    }
}

/// Lint on a ball at `at`, `r` in radius: at its sides and its foot, or, `over` it, on its brow.
fn fluff(fx: &mut Fx, at: P3, r: f64, over: bool) {
    // the angle it grows at, how far out its foot is, how long it is
    const ROUND: [(f64, f64, f64); 4] = [(3.4, 0.75, 0.95), (4.3, 0.85, 0.6), (5.6, 0.8, 0.8), (0.1, 0.8, 0.6)];
    const BROW: [(f64, f64, f64); 2] = [(2.1, 0.75, 0.85), (0.95, 0.85, 0.55)];
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(r, r));
    for (i, &(a, far, long)) in if over { &BROW[..] } else { &ROUND[..] }.iter().enumerate() {
        let col = if i % 2 == 0 { FLUFF } else { FLUFF_LO };
        tuft(&mut t, polar((0.0, 0.0), a, far), a, long, i, col);
    }
    fx.tool(t);
}

/// The glass of the stranger, where it is clean; and the dust on the rest of it.
const GLASS: Col = hex(0xffc814);
const DUST: Col = hex(0xa7a2b5);

/// The stranger: a ball nobody knows any more that has been in the sofa for years. A third of its glass has been rubbed
/// clean between the cushions; on the rest is grey dust with a torn edge, and lint hangs on that side only.
fn stranger(fx: &mut Fx, at: P3, eyes: Eyes) {
    let mut t = Tool::new(Place::facing(at, 0.0));
    for (i, (a, far, long)) in [(3.0, 0.7, 0.75), (3.75, 0.72, 1.1), (4.75, 0.85, 0.6)]
        .into_iter()
        .enumerate()
    {
        let col = if i % 2 == 0 { FLUFF_LO } else { FLUFF };
        tuft(&mut t, polar((0.0, 0.0), a, far), a, long, i, col);
    }
    t.dot((0.0, 0.0), 1.0, GLASS);
    // the dust: round its left and its foot, and across the glass its torn edge
    let rim = (0..=14).map(|i| polar((0.0, 0.0), 1.75 + 3.4 * f64::from(i) / 14.0, 0.99));
    let torn = [
        (0.5, -0.62),
        (0.12, -0.6),
        (0.2, -0.32),
        (-0.08, -0.2),
        (0.06, 0.1),
        (-0.1, 0.34),
        (0.08, 0.56),
        (-0.16, 0.7),
    ];
    t.slab(&rim.chain(torn).collect::<Vec<_>>(), DUST).flat();
    for (x, y, r) in [(-0.66, -0.36, 0.22), (-0.12, -0.74, 0.18)] {
        t.dot((x, y), r, FLUFF).flat();
    }
    t.taper(&[(0.42, 0.78), (0.64, 0.6), (0.78, 0.36)], 0.07, 0.05, WHITE)
        .flat();
    // (and a lump of it lies askew on its head)
    tuft(&mut t, (-0.4, 0.72), 1.9, 0.72, 0, FLUFF);
    fx.tool(t);
    eyes.draw(fx, at, 1.0, 0.0);
}

/// A coin with nothing on it but a shine, `k` big, seen from its edge as it `spins` (1 to -1).
fn coin(fx: &mut Fx, at: P3, k: f64, spins: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0).scaled(k * spins.abs().max(0.2), k));
    // its edge, which is notched; its rim, and the ring on its face
    t.dot((0.09, -0.08), 0.62, hex(0x9a5c08)).flat();
    for i in 0..5 {
        let a = -1.35 + 0.42 * f64::from(i);
        t.rod(
            polar((0.0, 0.0), a, 0.56),
            polar((0.09, -0.08), a, 0.58),
            0.035,
            hex(0xffd84a),
        )
        .flat();
    }
    t.dot((0.0, 0.0), 0.6, hex(0xffc62e))
        .flat()
        .dot((0.0, 0.0), 0.46, hex(0xb87410))
        .flat()
        .dot((0.0, 0.0), 0.39, hex(0xffd95c))
        .flat()
        .taper(&[(-0.24, 0.0), (-0.14, 0.18), (0.04, 0.25)], 0.07, 0.05, WHITE)
        .flat();
    fx.tool(t);
}

/// THE SOFA: it swallows you between its cushions. A lump left, a lump right; and out comes a ball, but it is not you.
fn sofa(fx: &mut Fx, s: &Strike, you: &You) {
    let (d, b, c) = (s.dir(), s.b, you.c);
    // so far below its middle the crack is in which you sit
    let home = (c.0, c.1 + 0.4);
    let gate = (c.0 - 4.4 * d, c.1 - 0.4);
    let mut it = Sofa::at(home);
    if b < 0.0 {
        let (p, u) = runs(s, gate, COMES, b);
        it.at = p;
        it.k = lerp(0.62, 1.0, eio(u));
        let k = scrapes(s);
        it.roll = 0.13 * k * d;
        it.at.1 -= 0.25 * k;
        it.trots = k;
        if b < -3.9 {
            it.at.1 += 1.0 * (1.0 - pop(s.on(-4.35, -4.0)));
        }
        if u > 0.0 && u < 1.0 {
            // like a fat dog, from side to side
            it.at.1 -= 1.0 * sin(PI * 5.0 * u).abs();
            it.roll = 0.16 * cos(PI * 5.0 * u);
            it.trots = sin(PI * 5.0 * u);
            it.fat = 0.14 * (1.0 - sin(PI * 5.0 * u).abs());
        }
        for i in 0..5 {
            let b0 = lerp(LEAVES, COMES, f64::from(i) / 5.0);
            let (p, _) = runs(s, gate, COMES, b0);
            for x in [-1.6, 1.6] {
                fx.puff(
                    up((p.0 + x, p.1 + 1.5), LOW - 0.2),
                    0.55,
                    CREAM_LO,
                    s.on(b0, b0 + 0.7),
                    s.seed + 5 + i as u64,
                );
            }
        }
        // it opens its mouth; and one leap
        it.gapes = 0.5 * eo(s.on(-1.0, -0.7));
        it.fat += 0.16 * bump(s.on(-0.85, -0.5));
        let leap = s.on(-0.55, 0.0);
        if leap > 0.0 {
            let to = if you.domed { (c.0, c.1 - 1.6) } else { home };
            it.at = along(it.at, to, eio(leap));
            it.at.1 -= 2.2 * bump(leap);
            it.roll = -0.16 * d * bump(leap);
        }
        let h = if leap > 0.0 { LOW } else { MID + 0.4 };
        it.back(fx, h);
        it.front(fx, if leap > 0.0 { MID + 0.4 } else { h });
        return;
    }
    fx.dust((c.0, c.1 + 1.2), 3.6, seg(s.now, 0.05, 0.6), s.seed + 31);
    if you.domed {
        // too big a mouthful: it slides off the dome, and tries again
        let off_ = eo(s.on(0.0, 0.6));
        let again = s.on(2.5, 3.0);
        it.at = along((c.0, c.1 - 1.6), gate, off_);
        it.at.1 -= 0.8 * bump(s.on(0.0, 0.6));
        it.at = along(it.at, home, eio(again));
        it.at.1 -= 2.0 * bump(again);
        it.roll = -0.3 * d * bump(s.on(0.0, 0.9));
        it.gapes = 0.55 * (1.0 - s.on(0.3, 0.6)) + 0.5 * s.on(2.2, 2.5);
        it.fat = 0.16 * fade(s.since(0.6), 0.3) + 0.18 * fade(s.since(3.0), 0.4);
        it.back(fx, LOW);
        it.front(fx, if again > 0.0 { MID + 0.4 } else { LOW });
        return;
    }
    // gulp
    let sinks = ei(s.on(0.12, 0.5));
    it.gapes = 0.55 * (1.0 - s.on(0.35, 0.5));
    it.fat = 0.2 * fade(s.age, 0.35) + 0.12 * fade(s.since(0.5), 0.3);
    let stays = !you.pops() && you.ball.is_some();
    // when the stranger comes out, and when it is gone again
    let (out, back) = if stays { (2.0, 2.55) } else { (0.9, 1.3) };
    if stays {
        let lump = |b0: f64| bump(s.on(b0 - 0.12, b0 + 0.5));
        it.lump = if b < 1.42 { (-1.0, lump(1.0)) } else { (1.0, lump(1.5)) };
        it.roll = 0.05 * (lump(1.5) - lump(1.0));
    }
    let rises = pop(s.on(out - 0.12, out + 0.1)) * (1.0 - ei(s.on(back, back + 0.2)));
    if rises > 0.0 {
        it.gapes = 0.35 * rises.min(1.0);
        it.fat += 0.1 * fade(s.since(out), 0.3) + 0.1 * fade(s.since(back + 0.2), 0.3);
    }
    // nobody else in there: a hiccup, and up comes a coin
    let burps = s.on(1.5, 2.0);
    if !stays && b > 1.4 {
        it.gapes = 0.3 * bump(s.on(1.4, 1.75));
        it.fat += 0.16 * bump(s.on(1.38, 1.62)) + 0.06 * fade(s.since(2.0), 0.25);
    }
    // it heaves, and coughs you up; it is thrown back itself
    let heaves = s.on(2.72, 2.9);
    let coughed = stays && b >= 2.88;
    if stays && heaves > 0.0 {
        it.fat -= 0.2 * bump(heaves);
        let kick = s.on(2.88, 3.2);
        it.at.1 -= 2.35 * eo(kick);
        it.gapes = 0.6 * bump(s.on(2.8, 3.25));
        it.fat += 0.14 * fade(s.since(3.2), 0.3);
        it.roll = 0.1 * d * ring(s.since(2.9), 2.5, 0.6);
    }
    it.back(fx, LOW);
    if rises > 0.0 {
        // it blinks in the light, looks about, and sees us
        let blink = 1.0 - bump(s.on(out + 0.18, out + 0.3));
        let sees = s.on(back - 0.22, back - 0.14);
        let look = if stays {
            (-d * (1.0 - sees), 0.0)
        } else {
            (-1.0 + sees, 0.0)
        };
        let eyes = Eyes {
            open: lerp(0.45 * blink, 1.0, sees),
            wide: 1.0 + 0.35 * sees,
            ..Eyes::to(look, FLUFF_LO)
        };
        stranger(fx, up((it.at.0, it.at.1 + 0.9 - 2.05 * rises), LOW + 0.2), eyes);
    }
    if coughed {
        it.front(fx, LOW + 0.3);
    } else {
        it.front(fx, MID + 0.4);
    }
    if !stays && burps > 0.0 {
        let rest = (it.at.0 - 1.3, it.at.1 - 0.02);
        let mut p = along((it.at.0, it.at.1 + 0.3), rest, burps);
        p.1 -= 2.3 * bump(burps);
        let spins = if burps < 1.0 { cos(TAU * 1.5 * burps) } else { 1.0 };
        let k = 1.0 - ei(s.on(3.95, 4.35));
        coin(fx, up(p, MID + 0.9), k, spins);
    }
    if !you.here(b) {
        return;
    }
    if b < 0.5 {
        // your eyes are the last of you
        let mut pose = flat(0.2 * (1.0 - sinks));
        pose.off.1 = lerp(-0.1, 1.5, sinks);
        pose.size = 1.0 - 0.55 * sinks;
        you.pose(fx, b, pose);
    } else if !coughed {
        you.pose(
            fx,
            b,
            // (behind its front board, where nothing of you is seen)
            Pose {
                off: (0.0, 1.45),
                size: 0.0,
                ..Pose::REST
            },
        );
    } else {
        let u = s.on(2.88, 3.0);
        let after = s.since(3.0);
        let mut pose = flat(0.35 * (1.0 - eo(seg(after, 0.1, 0.4))) * f64::from(b >= 3.0));
        if b < 3.0 {
            pose.off.1 = lerp(-1.2, 0.0, ei(u)) - 0.6 * bump(u);
            pose.size = lerp(0.7, 1.0, u);
        }
        you.pose(fx, b, pose);
        let at = (c.0 + pose.off.0, c.1 + pose.off.1);
        fluff(fx, up(at, LOW + 0.5), 1.0, false);
        fluff(fx, up(at, MID + 0.35), 1.0, true);
        let dazed = (0.8 * cos(TAU * 1.5 * b), 0.8 * sin(TAU * 1.5 * b));
        you.eyes(
            fx,
            b,
            &pose,
            Eyes {
                open: 0.8,
                ..Eyes::to(dazed, you.lid)
            },
        );
        fx.puff(
            up((c.0, c.1 - 0.6), MID + 1.0),
            1.1,
            FLUFF,
            seg(after, 0.0, 0.6),
            s.seed + 33,
        );
        fx.puff(
            up((c.0 + d, c.1), MID + 1.0),
            0.7,
            FLUFF_LO,
            seg(after, 0.05, 0.6),
            s.seed + 34,
        );
    }
}

// ---- FLAT PACK

/// Pale birch and its cut edges; the cardboard, its shade and its inside; the blue tape.
const BIRCH: Col = hex(0xffe9b4);
const BIRCH_LO: Col = hex(0xc8965a);
const BOX: Col = hex(0xd09a5c);
const BOX_LO: Col = hex(0x94602f);
const BOX_IN: Col = hex(0xb07a40);
const PRINT: Col = hex(0x3a2418);
const TAPE: Col = hex(0x2a5fe8);
/// The legs of its chair go in, its back; you sit down on it; its crooked leg slides away under you; and you see the screw.
const BACK: f64 = 2.0;
const SEATED: f64 = 2.5;
const SLIPS: f64 = 3.0;
const SEES: f64 = 3.35;
/// How far the chair leans over then (radians), and how far its seat sinks.
const TIPSY: (f64, f64) = (0.2, 0.22);
/// By when the screw lies there, and how big it is.
const LIES: f64 = 2.5;
const THICK: f64 = 1.33;
/// How high the seat of the wooden chair is, over the ground.
const TALL: f64 = 1.75;

/// A long flat parcel whose middle is at `at`, `k` big, turned by `roll`: stiff cardboard with a chair printed on it;
/// `tapes` strips of tape are round it (0 to 3).
fn parcel(fx: &mut Fx, at: P3, k: f64, roll: f64, tapes: f64) {
    let mut t = Tool::new(Place::facing(at, roll).scaled(k, k));
    t.bar(-2.8, -0.95, 2.8, -0.5, BOX_LO).bar(-2.8, -0.6, 2.8, 0.95, BOX);
    // what is in it: its back, its seat, four legs
    let mut line = |p: P, q: P, w: f64| {
        t.rod(p, q, w, PRINT).flat();
    };
    let c = (0.92, 0.12);
    let mut part = |x0: f64, y0: f64, x1: f64, y1: f64, w: f64| line((c.0 + x0, c.1 + y0), (c.0 + x1, c.1 + y1), w);
    part(-0.3, 0.0, -0.3, 0.62, 0.055);
    part(0.22, 0.0, 0.22, 0.62, 0.055);
    part(-0.3, 0.58, 0.22, 0.58, 0.085);
    part(-0.3, 0.32, 0.22, 0.32, 0.05);
    part(-0.4, -0.08, 0.3, -0.08, 0.1);
    part(-0.4, -0.08, -0.42, -0.56, 0.055);
    part(0.3, -0.08, 0.34, -0.56, 0.055);
    for (i, x) in [-1.95, 0.0, 1.95].into_iter().enumerate() {
        let far = seg(tapes, i as f64, i as f64 + 1.0);
        if far > 0.05 {
            t.bar(x - 0.24, lerp(0.95, -0.95, far), x + 0.24, 0.95, TAPE).flat();
        }
    }
    fx.tool(t);
}

/// The box lying open and flat on the page, its flaps out, `k` of it: what was in it is out.
fn emptied(fx: &mut Fx, at: P, k: f64, roll: f64) {
    if k < 0.05 {
        return;
    }
    let on = Place::facing(up(at, LOW - 0.4), roll).scaled(k, k);
    let mut t = Tool::new(on);
    for y in [-1.0, 1.0] {
        t.slab(
            &[(-1.9, 0.6 * y), (1.9, 0.6 * y), (1.75, 1.25 * y), (-1.75, 1.25 * y)],
            BOX_LO,
        );
    }
    t.bar(-2.0, -0.72, 2.0, 0.72, BOX)
        .bar(-1.75, -0.48, 1.75, 0.48, BOX_IN)
        .flat();
    // its tape, torn
    t.bar(1.1, 0.75, 1.5, 1.6, TAPE)
        .flat()
        .bar(-1.45, -1.55, -1.05, -0.75, TAPE)
        .flat();
    fx.tool(t);
}

/// A piece of birch, `hx` by `hy` to its sides, at `on`.
fn plank(fx: &mut Fx, on: Place, hx: f64, hy: f64) {
    let mut t = Tool::new(on);
    t.slab(&rounded((0.0, 0.0), hx, hy, 0.12), BIRCH);
    if hy > hx {
        t.bar(hx - 0.13, -hy + 0.1, hx, hy - 0.1, BIRCH_LO).flat();
    } else {
        t.bar(-hx + 0.1, -hy, hx - 0.1, -hy + 0.13, BIRCH_LO).flat();
    }
    fx.tool(t);
}

/// The back of the chair, at `on`, its foot at 0: two posts, a broad rail on top and a slat.
fn ladder(fx: &mut Fx, on: Place) {
    let mut t = Tool::new(on);
    for x in [-0.95, 0.95] {
        t.bar(x - 0.17, 0.0, x + 0.17, 2.5, BIRCH);
        t.bar(x + 0.05, 0.05, x + 0.17, 2.4, BIRCH_LO).flat();
    }
    t.slab(&rounded((0.0, 1.2), 0.95, 0.2, 0.08), BIRCH)
        .slab(&rounded((0.0, 2.4), 1.3, 0.38, 0.2), BIRCH);
    t.bar(-1.1, 2.04, 1.1, 2.16, BIRCH_LO).flat();
    fx.tool(t);
}

/// The screw, `k` big: its slotted head up, its thread down, its point at 0; `turned` shows on its thread.
fn screw(fx: &mut Fx, on: Place, turned: f64) {
    let mut t = Tool::new(on);
    t.taper(&[(0.0, 0.0), (0.0, 0.3)], 0.03, 0.17, STEEL)
        .taper(&[(0.0, 0.3), (0.0, 1.0)], 0.17, 0.19, STEEL);
    let u = (turned / TAU).rem_euclid(1.0);
    for i in 0..4 {
        let y = 0.22 * (f64::from(i) + u) + 0.1;
        t.rod((-0.19, y - 0.06), (0.19, y + 0.06), 0.045, INK).flat();
    }
    t.slab(&[(-0.42, 1.0), (0.42, 1.0), (0.36, 1.3), (-0.36, 1.3)], STEEL)
        .bar(-0.08, 1.12, 0.08, 1.34, INK)
        .flat();
    fx.tool(t);
}

/// Where the parts of the chair are: how far its seat is up, how far down its left side hangs, how many of its legs and
/// how much of its back it has (0 to 1 each).
struct Built {
    foot: P,
    seat: f64,
    legs: [f64; 2],
    back: f64,
    lean: f64,
    /// How far its crooked leg has slid away (0 to 1).
    slips: f64,
}

/// Where the seat's middle is and how it leans.
fn seat_of(it: &Built, d: f64) -> (P, f64) {
    let high = |leg: f64| 0.2 + (TALL - 0.2) * leg;
    let (l, r) = (high(it.legs[0]), high(it.legs[1]));
    let mid = 0.5 * (l + r) * it.seat - TIPSY.1 * it.slips;
    let lean = d * (slope((l - r) / 2.4) + TIPSY.0 * it.slips) + it.lean;
    ((it.foot.0, it.foot.1 - mid), lean)
}

/// The angle whose slope is `v`.
fn slope(v: f64) -> f64 {
    angle((0.0, 0.0), (1.0, v))
}

/// The chair as far as it is built: the back behind who sits on it, the legs and the seat under it. One leg is the
/// wrong way round.
fn wooden(fx: &mut Fx, it: &Built, d: f64) {
    let (mid, lean) = seat_of(it, d);
    let on = Place::facing(up(mid, LOW), lean).scaled(d, 1.0);
    if it.back > 0.05 {
        let high = 2.2 * (1.0 - it.back);
        ladder(fx, joint(on, (0.0, 0.1 + high), 0.25 * (1.0 - it.back)));
    }
    let long = 0.5 * TALL - 0.08;
    for (i, x) in [-0.95, 0.95].into_iter().enumerate() {
        let k = it.legs[i];
        if k > 0.05 {
            // (they hang from the seat, straight down however it leans; it swings in)
            let hip = joint(on, (x, -0.2), lean * d + 0.6 * (1.0 - k) * x);
            // the hind one, shorter, and the front one
            plank(fx, joint(hip, (-0.4 * x, -0.7 * k), 0.0), 0.15, 0.62 * k);
            let crooked = if i == 1 { 0.3 + 0.42 * it.slips } else { 0.0 };
            let front = joint(hip, (0.27 * x, 0.0), crooked);
            plank(fx, joint(front, (0.0, -long * k), 0.0), 0.22, long * k);
        }
    }
    let mut t = Tool::new(on);
    t.slab(&[(-1.45, -0.2), (1.45, -0.2), (1.15, 0.28), (-1.15, 0.28)], BIRCH)
        .bar(-1.45, -0.42, 1.45, -0.16, BIRCH_LO);
    fx.tool(t);
}

/// What it all looks like, fallen apart, `u` of the way (0 to 1): a star of boards round `foot`. It leant over by `tips`
/// before (radians).
fn boards(fx: &mut Fx, foot: P, d: f64, u: f64, k: f64, tips: f64) {
    let v = eo(u);
    let up_ = 1.3 * bump(u);
    // each: where from, where to, how it lies, how big
    let from = [(-1.0, -0.8), (1.0, -0.8), (-0.5, -0.8), (0.5, -0.8)];
    let to = [(-2.5, 0.75), (2.5, 0.3), (0.7, -2.1), (2.0, -1.4)];
    let turn = [1.25, -1.9, 0.3, 0.8];
    let at = |p: P| (foot.0 + d * p.0, foot.1 + p.1);
    let back = at((-v, lerp(-TALL, -0.9, v) - up_));
    let on = Place::facing(up(back, LOW - 0.1), d * lerp(tips, -1.0, v)).scaled(k, k);
    ladder(fx, on);
    let seat = at((lerp(0.0, -0.3, v), lerp(-TALL, 0.35, ei(u))));
    for i in 0..4 {
        let p = along(from[i], to[i], v);
        let p = at((p.0, p.1 - up_ * (1.0 + 0.3 * i as f64)));
        let on = Place::facing(up(p, LOW), d * turn[i] * v * (1.0 + 0.6 * u)).scaled(k, k);
        plank(fx, on, 0.2, 0.75);
    }
    let on = Place::facing(up(seat, LOW), d * lerp(tips, 0.1, v)).scaled(k, k);
    let mut t = Tool::new(on);
    t.slab(&[(-1.45, -0.2), (1.45, -0.2), (1.15, 0.28), (-1.15, 0.28)], BIRCH)
        .bar(-1.45, -0.42, 1.45, -0.16, BIRCH_LO);
    fx.tool(t);
}

/// Where the screw that is left over lies, for the ball at `c`.
fn screw_at(c: P, d: f64) -> P {
    (c.0 + 2.9 * d, c.1 + 1.2)
}

/// FLAT PACK: a parcel lands on you. You build the chair, and it is beautiful; and there lies one more screw.
fn flat_pack(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let (d, b) = (s.dir(), s.b);
    let you = You::of(s);
    let c = you.c;
    let foot = (c.0, c.1 + 1.0);
    if b < 0.0 {
        packs(fx, s, &you);
        return;
    }
    let trap = s.given.iter().find(|g| g.what == Wear::Left);
    // from when on nobody is there to build
    let alone = if trap.is_none() { 0.0 } else { you.gone };
    // the parcel lies across your head; it slides off, and there it lies, open
    let slides = eo(s.on(0.35, 0.75));
    let lies = (c.0 - 3.5 * d, c.1 + 1.5);
    if slides < 1.0 {
        // (under it nobody may be left: it drops flat on the mat)
        let drops = if you.here(0.4) { 0.0 } else { ei(s.on(0.02, 0.2)) };
        let at = along((c.0, c.1 + lerp(lands_on(&you), -0.2, drops)), lies, slides);
        // (stiff as a board: it rocks on its edge, and tips)
        let rocks = if you.ball.is_none() {
            0.0
        } else {
            (1.0 - drops) * 0.09 * ring(s.age, 2.5, 0.5)
        };
        let h = if slides > 0.3 { LOW } else { MID + 0.6 };
        let roll = d * (0.12 * slides - 0.45 * bump(slides)) + rocks;
        parcel(fx, up((at.0, at.1 - 0.8 * bump(slides)), h), 1.0, roll, 3.0);
    } else {
        let opens = pop(s.on(0.72, 0.95));
        emptied(fx, lies, 0.6 + 0.4 * opens, 0.06 * d);
    }
    fx.dust((c.0, c.1 + 0.6), 2.6, seg(s.now, 0.05, 0.6), s.seed + 1);
    if alone < 3.9 {
        let done = Built {
            foot,
            seat: 1.0,
            legs: [f64::from(alone > 1.1), f64::from(alone > 1.6)],
            back: 0.0,
            lean: 0.0,
            slips: 0.0,
        };
        nobody_builds(fx, s, &done, alone.max(0.5), c);
        if b > alone {
            return;
        }
    }
    // a leg, a leg, the back: each hops into its place and is screwed tight, on the beat. The crooked one holds, for a
    // while
    let slips = ei(s.on(SLIPS - 0.16, SLIPS)) + 0.35 * ring(s.since(SLIPS), 3.0, 0.4);
    let it = Built {
        foot,
        seat: pop(s.on(0.55, 0.8)),
        legs: [eo(s.on(0.8, 1.0)), eo(s.on(1.3, 1.5))],
        back: ei(s.on(1.72, BACK)),
        lean: 0.03 * ring(s.since(SEATED), 2.5, 0.6),
        slips,
    };
    if b > 0.55 && b < 4.0 {
        wooden(fx, &it, d);
    }
    for (b0, at) in [
        (1.0, (c.0 - 1.1 * d, foot.1 - TALL)),
        (1.5, (c.0 + 1.1 * d, foot.1 - TALL)),
        (BACK, (c.0, foot.1 - TALL - 0.4)),
    ] {
        fx.star(up(at, MID + 0.6), 0.75, WHITE, s.since(b0), s.seed + 7);
    }
    if !you.here(b) {
        return;
    }
    // you: flat under it, up, and to work; each part gets a push of your own
    let aside = eio(s.on(0.45, 0.8));
    let works = [1.0, 1.5, BACK]
        .iter()
        .map(|&b0| bump(s.on(b0 - 0.22, b0 + 0.18)))
        .fold(0.0, f64::max);
    let beside = (2.75 * d * aside, 0.0);
    let seat = (0.0, 1.0 - TALL - 0.28 - 0.95);
    let mounts = s.on(SEATED - 0.32, SEATED);
    let mut pose = flat(0.38 * (1.0 - eo(s.on(0.3, 0.55))));
    pose.off = (
        pose.off.0 + beside.0 - 0.75 * d * works,
        pose.off.1 - 0.5 * works - 0.6 * bump(aside),
    );
    pose.roll = -16.0 * d * works;
    if mounts > 0.0 {
        pose.off = along(pose.off, seat, eio(mounts));
        pose.off.1 -= 1.3 * bump(mounts);
        let age = s.since(SEATED);
        pose.squash = -0.2 * fade(age, 0.25);
        pose.off.1 += 0.16 * fade(age, 0.25);
        pose.way = PI / 2.0;
    }
    // it tips with the seat, and slides a little to where that is lowest
    let tipped = (0.55 * d * slips, TIPSY.1 * slips + 0.08 * slips);
    pose.off = (pose.off.0 + tipped.0, pose.off.1 + tipped.1);
    pose.roll += 16.0 * d * slips;
    if b >= 4.0 {
        let falls = ei(s.on(4.0, 4.14));
        pose = Pose {
            off: (tipped.0 * (1.0 - falls), (seat.1 + tipped.1) * (1.0 - falls)),
            ..flat(0.4 * s.on(4.1, 4.15) * (1.0 - s.on(4.3, 4.5)))
        };
    }
    you.pose(fx, b, pose);
    let place = screw_at(c, d);
    let sheds = s.on(SEATED, SEATED + 0.5);
    if sheds > 0.0 && sheds < 1.0 {
        // (it shines all round: look what I made)
        for i in 0..6 {
            let a = -PI * (0.1 + 0.16 * f64::from(i));
            let from = (c.0, c.1 - 2.4);
            let (r0, r1) = (lerp(2.6, 3.0, sheds), lerp(2.8, 3.7, eo(sheds)));
            fx.band(
                LOW,
                vec![(polar(from, a, r0), 0.1), (polar(from, a, r1), 0.02)],
                WHITE,
                0.0,
                true,
                1.0 - sheds,
            );
        }
    }
    if b > 0.6 {
        let to = angle((c.0 + pose.off.0, c.1 + pose.off.1), place);
        // (and it stays as proud as it was; only its eyes go to the screw)
        let sees = eio(s.on(SEES, SEES + 0.15));
        let proud = s.on(SEATED, SEATED + 0.1);
        let look = if b < SEATED - 0.3 {
            (-d, 0.2 - 0.4 * works)
        } else {
            (0.0, 0.7 * proud)
        };
        let look = (lerp(look.0, 0.9 * cos(to), sees), lerp(look.1, -1.2 * sin(to), sees));
        let mut eyes = Eyes::to(look, you.lid);
        eyes.open = lerp(1.0, 0.3, proud) + 0.32 * sees * proud;
        you.eyes_at(fx, b, &pose, eyes, 0.28 * d * slips);
    }
    if b < 4.0 {
        // the screw: in it rolls and lies there
        let u = s.on(LIES - 0.35, LIES);
        if u > 0.0 {
            let from = (place.0 + 2.6 * d, place.1 - 1.2);
            let at = along(from, place, eo(u));
            lying(fx, (at.0, at.1 - 0.5 * bump(u)), d, 5.0 * (1.0 - u), THICK);
        }
    }
}

/// The screw lying on the page, its middle at `at`, rolled by `turned`.
fn lying(fx: &mut Fx, at: P, d: f64, turned: f64, k: f64) {
    let roll = -1.15 * d;
    let foot = (at.0 - 0.65 * k * sin(roll), at.1 + 0.65 * k * cos(roll));
    screw(fx, Place::facing(up(foot, LOW + 0.2), roll).scaled(k, k), turned);
}

/// How far below (above: less than 0) the ball's middle the parcel lies as it lands: on its head, on its dome, on the page.
fn lands_on(you: &You) -> f64 {
    match you.ball {
        None => -0.2,
        Some(_) if you.domed => -2.3,
        Some(_) => -1.15,
    }
}

/// The parcel at the shooter: taped up, once, twice, three times, and thrown.
fn packs(fx: &mut Fx, s: &Strike, you: &You) {
    let (d, b) = (s.dir(), s.b);
    let c = you.c;
    let from = (s.me.0 + 3.1 * d, s.me.1 + 0.3);
    let tapes = [-4.0, -3.0, -2.0]
        .iter()
        .map(|&b0| eo(s.on(b0, b0 + 0.35)))
        .sum::<f64>();
    // it rolls down over the box itself for each strip of tape, from left to right
    let beats = [-4.0, -3.0, -2.0];
    let last = beats.iter().rposition(|&b0| b >= b0 - 0.35);
    let mut rolls: P = (0.0, 0.0);
    if let Some(i) = last {
        let b0 = beats[i];
        let x = |i: usize| 3.1 + 1.7 * (i as f64 - 1.0);
        let was = if i == 0 { (0.0, 0.0) } else { (x(i - 1), 1.1) };
        let hop = s.on(b0 - 0.35, b0);
        rolls = along(was, (x(i), -1.0), eio(hop));
        rolls.1 -= 0.7 * bump(hop);
        rolls.1 += 2.1 * eo(s.on(b0, b0 + 0.35));
        // and home again
        let home = s.on(-1.6, -1.25);
        rolls = along(rolls, (0.0, 0.0), eio(home));
        rolls.1 -= 1.2 * bump(home);
    }
    let heaves = s.on(-1.3, -0.8);
    let throws = s.on(-0.8, -0.55);
    let lets_go = s.on(-0.55, -0.1);
    fx.pose(
        s.who,
        Pose {
            off: (
                d * (rolls.0 - 0.35 * bump(heaves) + 0.9 * throws * (1.0 - lets_go)),
                rolls.1,
            ),
            squash: -0.16 * bump(heaves),
            way: PI / 2.0,
            roll: d * (24.0 * rolls.1 - 14.0 * heaves * (1.0 - throws) + 20.0 * bump(throws)),
            ..Pose::REST
        },
    );
    let jolt = beats.iter().map(|&b0| fade(s.since(b0), 0.25)).fold(0.0, f64::max);
    let flies = s.on(-0.8, 0.0);
    if b < -3.95 {
        let k = pop(s.on(-4.4, -4.0));
        parcel(fx, up(from, LOW), k, 0.0, 0.0);
        return;
    }
    if flies <= 0.0 {
        let lift = eio(heaves);
        let at = (from.0 - 0.6 * d * lift, from.1 - 1.4 * lift + 0.1 * jolt);
        parcel(fx, up(at, LOW), 1.0 + 0.04 * jolt, -0.25 * d * lift, tapes);
        return;
    }
    let start = (from.0 - 0.6 * d, from.1 - 1.4);
    let to = (c.0, c.1 + lands_on(you));
    let u = 0.55 * flies + 0.45 * flies * flies;
    let p = along(start, to, u);
    // over and over, and flat down
    let roll = d * (-0.25 + (TAU + 0.25) * eio(seg(flies, 0.0, 0.92)));
    fx.streaks(
        up((p.0, p.1 - 1.5 * bump(u)), MID + 1.0),
        angle(start, to),
        3.0,
        1.1,
        WHITE,
        0.8,
    );
    parcel(
        fx,
        up((p.0, p.1 - 2.6 * bump(u)), MID + 2.5 * bump(u) + 0.6),
        1.0,
        roll,
        3.0,
    );
}

/// The parcel with nobody to build it: it opens by itself, what there was falls down again (`left`, the beat), and out
/// rolls the screw, right round, and lies down.
fn nobody_builds(fx: &mut Fx, s: &Strike, was: &Built, left: f64, c: P) {
    let (d, b) = (s.dir(), s.b);
    if b < left {
        return;
    }
    let done = left + 0.2;
    if was.legs[0] > 0.0 && b < done {
        return wooden(fx, was, d);
    }
    boards(fx, was.foot, d, seg(b, done - 0.2, done + 0.4), 1.0, 0.0);
    // round it rolls, slower and slower, and there it lies: the one that is always left over
    let rolls = done + 0.35;
    let ends = (rolls + 0.6).max(1.5);
    let u = seg(b, rolls, ends + 0.35);
    if u > 0.0 {
        let a = -0.4 + 1.15 * TAU * eo(u);
        let r = 1.0 + 1.2 * u;
        let at = (c.0 - d * r * cos(a), c.1 + 0.8 + 0.6 * r * sin(a));
        lying(fx, at, d, 9.0 * eo(u), THICK);
    }
}

/// On the beat the trap goes off: every board goes its own way. The screw stands up on its point, turns, and falls over.
fn falls_apart(fx: &mut Fx, w: &Worn) {
    let (Wear::Left, Some(age), Some(Level::Lv2)) = (w.what, w.ended, w.level) else {
        return;
    };
    let d = if w.side == 0 { 1.0 } else { -1.0 };
    let k = 1.0 - ei(seg(age, 0.9, 1.2));
    if w.b < 3.8 || k < 0.05 {
        return;
    }
    let c = w.at;
    let u = seg(age, 0.0, 0.42);
    boards(fx, (c.0, c.1 + 1.0), d, u, k, TIPSY.0);
    fx.dust((c.0, c.1 + 0.6), 3.0, seg(age, 0.05, 0.6), w.seed + 3);
    let place = screw_at(c, d);
    let stands = pop(seg(age, 0.05, 0.3));
    let over = ei(seg(age, 0.75, 0.95));
    let roll = d * (-1.15 * (1.0 - stands) + 1.3 * over + 0.12 * sin(20.0 * age) * stands);
    screw(
        fx,
        Place::facing(up((place.0, place.1 + 0.5), LOW + 0.2), roll).scaled(THICK * k, THICK * k),
        26.0 * age,
    );
}

/// What stays of FLAT PACK: the sheet of paper that was in the box, with the chair on it in blue, and where the screw
/// goes.
fn assembly(fx: &mut Fx, s: &Strike) {
    let k = eo(s.on(4.0, 4.4));
    let c = s.marks.first().map_or(s.to, |m| m.at);
    let d = s.dir();
    let mid = (c.0 - 2.9 * d, c.1 + 0.9);
    let turned = -0.16 * d;
    let p = |x: f64, y: f64| off(mid, turned, k * x, -k * y);
    let sheet = |g: f64| {
        [
            p(-1.3 - g, -1.6 - g),
            p(1.3 + g, -1.6 - g),
            p(1.3 + g, 1.6 + g),
            p(-1.3 - g, 1.6 + g),
        ]
    };
    if k <= 0.0 {
        return;
    }
    let mut pen = fx.paper();
    pen.poly(&sheet(0.08), INK, 0.8).poly(&sheet(0.0), hex(0xf4efe2), 1.0);
    let mut line = |q: P, r: P, w: f64| {
        pen.line(p(q.0, q.1), p(r.0, r.1), w, TAPE, 1.0);
    };
    // the chair, seen from its corner: its back, the legs, the seat over them
    for (x, y0, y1) in [
        (-0.5, 0.2, 1.3),
        (0.4, 0.2, 1.3),
        (0.34, 0.1, -0.7),
        (-0.44, -0.2, -0.7),
    ] {
        line((x, y0), (x, y1), 0.12);
    }
    line((-0.5, 1.22), (0.4, 1.22), 0.24);
    line((-0.5, 0.74), (0.4, 0.74), 0.13);
    let seat = |g: f64| {
        [
            p(-0.96 - g, -0.3 - g),
            p(0.1 + g, -0.3 - g),
            p(0.52 + g, 0.2 + g),
            p(-0.54 - g, 0.2 + g),
        ]
    };
    pen.poly(&seat(0.06), TAPE, 1.0).poly(&seat(-0.05), hex(0xa9c4ff), 1.0);
    for x in [-0.92, 0.06] {
        pen.line(p(x, -0.32), p(x, -1.2), 0.13 * k, TAPE, 1.0);
    }
    // the head of a screw, and the dotted way it goes
    let head = p(0.82, -1.12);
    pen.disc(head, 0.34 * k, TAPE, 1.0)
        .disc(head, 0.25 * k, hex(0xdfe8ff), 1.0);
    pen.line(p(0.66, -1.12), p(0.98, -1.12), 0.09, TAPE, 1.0)
        .line(p(0.82, -1.28), p(0.82, -0.96), 0.09, TAPE, 1.0);
    for u in [0.0, 0.36, 0.72] {
        let at = |u: f64| p(lerp(0.66, 0.3, u), lerp(-0.7, 0.0, u));
        pen.line(at(u), at(u + 0.2), 0.1, TAPE, 1.0);
    }
}

// ---- MUSICAL CHAIRS

/// The four chairs of the ring, from the struck ball's place: its own one right behind it, and the others round the clock.
const CHAIRS: [P; 4] = [(0.0, -1.0), (3.3, 0.55), (0.0, 3.3), (-3.3, 0.55)];
/// How big they are; the middle of the round they all trot from the struck ball's place, and how wide and high it is.
const SMALL: f64 = 0.8;
const ROUND: P = (0.0, 0.95);
const TRACK: P = (4.75, 3.6);
/// How small a ball makes itself that trots along.
const WALKER: f64 = 0.82;
/// The music stops; and from when on they are in the air.
const STOPS: f64 = -0.5;
const JUMPS: f64 = -0.32;
/// When the notes see that there are other chairs, the one of the right-hand chair first: each hops over on its beat.
const LEAVES_YOU: [f64; 3] = [1.5, 2.0, 1.0];
/// Your chair is free, you have seen it; and somebody sits down there.
const TAKEN: f64 = 2.5;
/// The shoes of the three notes.
const SHOES: [Col; 3] = [hex(0xf0392f), hex(0xffc21f), hex(0x3f8cff)];

/// A chair of the ring from the front, the middle of its seat at `at`, `k` big, sat flat by `sunk`.
fn ring_chair(fx: &mut Fx, at: P3, k: f64, roll: f64, sunk: f64) {
    if k < 0.05 {
        return;
    }
    let on = Place::facing(at, roll).scaled(k * (1.0 + 0.4 * sunk), k * (1.0 - sunk));
    let mut t = Tool::new(on);
    for x in [-1.0, 1.0] {
        t.rod((0.7 * x, -0.1), (0.76 * x, -1.0), 0.11, STEEL_LO)
            .rod((0.78 * x, 0.1), (0.74 * x, 1.2), 0.13, STEEL);
    }
    fx.tool(t);
    let mut t = Tool::new(on);
    cushion(&mut t, (0.0, 1.3), 1.05, 0.48, 0.36);
    fx.tool(t);
    let mut t = Tool::new(on);
    for x in [-1.0, 1.0] {
        t.rod((0.9 * x, -0.2), (1.0 * x, -1.4), 0.14, STEEL)
            .dot((1.0 * x, -1.42), 0.2, RUBBER);
    }
    let seat = |g: f64| {
        [
            (-1.15 + g, -0.36 + g),
            (1.15 - g, -0.36 + g),
            (0.92 - 0.8 * g, 0.36 - g),
            (-0.92 + 0.8 * g, 0.36 - g),
        ]
    };
    t.slab(&seat(0.0), CREAM)
        .slab(&seat(PIPING), LEATHER)
        .flat()
        .bar(-0.96, -0.22, 0.96, -0.12, LEATHER_LO)
        .flat()
        .bar(-0.72, 0.08, 0.72, 0.18, LEATHER_HI)
        .flat();
    fx.tool(t);
}

/// A printed note that has got up from its staff to play along: a head with two big eyes, and two legs in coloured shoes.
#[derive(Clone, Copy)]
struct Player {
    /// The middle of its head, and how big it is.
    at: P,
    h: f64,
    k: f64,
    /// How it leans, and which way it goes: its stem is on its right at 1, on its left at -1.
    roll: f64,
    faces: f64,
    /// Where it looks, on the screen, -1 to 1 to the right and up; how big its eyes are; and how blissful: they are shut
    /// then, two happy arcs.
    look: P,
    wide: f64,
    bliss: bool,
    /// The knee and the foot of each leg, on its own page.
    legs: [[P; 2]; 2],
    shoes: Col,
}

/// Its legs as it stands; as it runs, one far out, one drawn up; and crossed, as one sits who has a chair.
const STAND: [[P; 2]; 2] = [[(-0.3, -0.85), (-0.34, -1.2)], [(0.3, -0.85), (0.34, -1.2)]];
const RUN: [[P; 2]; 2] = [[(-0.62, -0.72), (-1.02, -0.62)], [(0.55, -0.72), (0.72, -1.15)]];
const CROSS: [[P; 2]; 2] = [[(-0.28, -0.85), (-0.24, -1.55)], [(-0.3, -0.72), (-1.05, -1.0)]];

impl Player {
    fn draw(&self, fx: &mut Fx) {
        if self.k < 0.05 {
            return;
        }
        let on = Place::facing(up(self.at, self.h), self.roll).scaled(self.k * self.faces, self.k);
        let head = |g: f64| -> Vec<P> {
            (0..20)
                .map(|i| polar((0.0, 0.0), TAU * f64::from(i) / 20.0, 1.0))
                .map(|p| ((0.86 + g) * p.0, (0.64 + g) * p.1))
                .map(|p| (p.0 - 0.2 * p.1, p.1 + 0.22 * p.0))
                .collect()
        };
        let mut t = Tool::new(on);
        for (g, col) in [(0.13, CREAM), (0.0, INK)] {
            for (i, [knee, foot]) in self.legs.into_iter().enumerate() {
                let hip = (0.55 * i as f64 - 0.28, -0.4);
                t.taper(&[hip, knee, foot], 0.1 + g, 0.09 + g, col).flat();
            }
            t.taper(&[(0.74, 0.2), (0.74, 2.05)], 0.11 + g, 0.11 + g, col).flat();
            t.taper(&[(0.74, 2.05), (1.28, 1.6), (1.34, 0.98)], 0.17 + g, 0.08 + g, col)
                .flat();
            t.slab(&head(g), col).flat();
        }
        for [_, foot] in self.legs {
            t.oval((foot.0 + 0.1, foot.1 - 0.06), 0.27, 0.17, self.shoes).flat();
        }
        for x in [-0.32, 0.3] {
            let c = (x, 0.13);
            if self.bliss {
                t.taper(
                    &[(x - 0.2, 0.05), (x - 0.1, 0.2), (x + 0.1, 0.2), (x + 0.2, 0.05)],
                    0.065,
                    0.065,
                    CREAM,
                )
                .flat();
                continue;
            }
            t.dot(c, 0.26 * self.wide, WHITE).flat();
            let far = 0.13 * self.wide;
            let to = (far * self.look.0 * self.faces, far * self.look.1);
            t.dot((c.0 + to.0, c.1 + to.1), 0.15, INK).flat();
        }
        t.taper(
            &[(-0.24, -0.27), (-0.1, -0.36), (0.1, -0.35), (0.24, -0.24)],
            0.045,
            0.045,
            CREAM,
        )
        .flat();
        fx.tool(t);
    }
}

/// The potted plant, sitting: its foot at `at`, its three leaves swinging by `sways`.
fn plant(fx: &mut Fx, at: P3, k: f64, sways: f64) {
    const LEAF: Col = hex(0x4fbf4a);
    const LEAF_LO: Col = hex(0x1f7a34);
    const POT: Col = hex(0xe0693a);
    if k < 0.05 {
        return;
    }
    let on = Place::facing(at, 0.0).scaled(k, k);
    for (a, long) in [(0.95_f64, 1.75), (-0.9, 1.7), (0.05, 1.9)] {
        let stem = joint(on, (0.0, 0.55), -a - sways * (1.0 + a.abs()));
        let mut t = Tool::new(stem);
        let side = |x: f64| {
            (0..=8).map(move |i| {
                let u = f64::from(i) / 8.0;
                (x * 0.5 * bump(0.08 + 0.92 * u) * (1.15 - 0.4 * u), long * u)
            })
        };
        let pts: Vec<P> = side(1.0).chain(side(-1.0).rev()).collect();
        t.slab(&pts, LEAF)
            .rod((0.0, 0.1), (0.0, 0.8 * long), 0.06, LEAF_LO)
            .flat();
        fx.tool(t);
    }
    let mut t = Tool::new(on);
    t.slab(&[(-0.5, -0.75), (0.5, -0.75), (0.72, 0.45), (-0.72, 0.45)], POT)
        .bar(-0.88, 0.32, 0.88, 0.75, mix(POT, WHITE, 0.2));
    fx.tool(t);
}

/// Where the middle of each chair's seat is round the ball at `c`: a chair keeps clear of the other balls.
fn places(s: &Strike, c: P) -> [P; 4] {
    let others = || s.foes.iter().filter(|f| dist(f.at, c) > 0.5);
    let room = |p: P| {
        let near = others().map(|f| dist(f.at, (p.0, p.1 + 0.4))).fold(9.0, f64::min);
        let inside = p.0 > 1.0 && p.0 < s.page.0 - 1.0;
        near.min(2.5) - if inside { 0.0 } else { 1.5 }
    };
    CHAIRS.map(|(x, y)| {
        let home = (c.0 + x, c.1 + y);
        if x == 0.0 && y < 0.0 {
            return home;
        }
        // (a little farther round, or farther out)
        let tries = [
            (0.0, 1.0),
            (0.4, 1.05),
            (-0.4, 1.05),
            (0.7, 1.15),
            (-0.7, 1.15),
            (0.0, 1.4),
        ];
        let to = |(a, far): (f64, f64)| {
            let p = polar(
                (0.0, 0.0),
                angle((0.0, 0.0), (x, y)) + a,
                far * dist((0.0, 0.0), (x, y)),
            );
            (c.0 + p.0, c.1 + p.1)
        };
        tries
            .map(to)
            .into_iter()
            .fold(home, |best, p| if room(p) > room(best) + 0.05 { p } else { best })
    })
}

/// Where the `j`th of those who trot is at the beat `b` (0 is you, who will be at your own chair as the music stops): once
/// all round by then, a step on each half beat; and the angle.
fn trot(c: P, j: usize, b: f64, d: f64) -> (P, f64) {
    let u = b.min(STOPS);
    let half = (2.0 * u).floor() / 2.0;
    let t = half + 0.5 * eio(seg(u - half, 0.02, 0.46));
    let a = -PI / 2.0 + d * (TAU * (t - STOPS) / 3.5 + PI / 2.0 * j as f64);
    ((c.0 + ROUND.0 + TRACK.0 * cos(a), c.1 + ROUND.1 + TRACK.1 * sin(a)), a)
}

/// Where the three of them lie on you, from your middle, how they lean, and which way their stems are: a fan.
const FAN: [(P, f64, f64); 3] = [
    ((1.5, -0.85), 0.62, 1.0),
    ((0.0, -1.35), 0.04, 1.0),
    ((-1.5, -0.85), -0.62, -1.0),
];

/// MUSICAL CHAIRS: four chairs, and four who trot round them: three notes and you. The music stops, and there is a chair for
/// everybody. They all want yours.
fn musical_chairs(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    claps(fx, s, &[-4.0, -3.0, -2.0, -1.5]);
    let (d, b) = (s.dir(), s.b);
    let you = You::of(s);
    let c = you.c;
    if b < 0.2 {
        fx.no_ring();
    }
    let there = you.ball.is_some() && !you.domed;
    // from when on nobody is under them
    let alone = there && you.pops() || you.ball.is_none();
    let seats = places(s, c);
    if alone && b > 0.0 {
        return nobody_under(fx, s, c, &seats);
    }
    let goes = ei(s.on(3.95, 4.35));
    // who is where: you, on your way round and into the heap
    if there {
        joins(fx, s, &you);
    }
    let mut drawn: Vec<(f64, usize)> = (0..4).map(|i| (seats[i].1 + 1.1, i)).collect();
    let players: Vec<Player> = (1..4).map(|j| plays(s, c, seats[j], j, d, you.domed)).collect();
    for (j, p) in players.iter().enumerate() {
        // (one who sits on a chair is before it)
        let on_it = if b > LEAVES_YOU[j] - 0.35 { 9.0 + j as f64 } else { 0.0 };
        drawn.push((p.at.1 + 0.9 + on_it, 4 + j));
    }
    drawn.sort_by(|a, b| a.0.total_cmp(&b.0));
    // the plant looks over the back of your chair, and is on it
    let peeks = eo(s.on(TAKEN - 0.37, TAKEN - 0.22));
    let over = s.on(TAKEN - 0.2, TAKEN);
    let green = |fx: &mut Fx| {
        let age = s.since(TAKEN);
        let from = (seats[0].0, seats[0].1 - lerp(0.0, 1.1, peeks));
        let mut p = along(from, (seats[0].0, seats[0].1 - 0.42), ei(over));
        p.1 -= 0.7 * bump(over);
        let sways = 0.2 * ring(age, 2.2, 0.8) + 0.1 * bump(peeks);
        plant(fx, up(p, LOW), 0.62 * (1.0 - goes), sways);
    };
    for (_, i) in drawn {
        if i < 4 {
            let late = 0.06 * i as f64;
            let k = SMALL * pop(s.on(-4.35 + late, -4.0 + late)) * (1.0 - goes);
            let sat = match i {
                0 => 0.16 * fade(s.age, 0.3) * f64::from(b >= 0.0) + 0.16 * fade(s.since(TAKEN), 0.3),
                _ => 0.2 * fade(s.since(LEAVES_YOU[i - 1]), 0.3),
            };
            if i == 0 && peeks > 0.0 && over <= 0.0 {
                green(fx);
            }
            ring_chair(fx, up(seats[i], LOW - 0.1), k, 0.0, sat);
            if i == 0 && over > 0.0 {
                green(fx);
            }
        } else {
            players[i - 4].draw(fx);
        }
    }
    for (j, &b0) in LEAVES_YOU.iter().enumerate() {
        let (p, age) = (seats[j + 1], s.since(b0));
        if age > 0.0 {
            fx.dust((p.0, p.1 + 0.9), 1.4, seg(age, 0.0, 0.4), s.seed + 51 + j as u64);
        }
    }
}

/// You: round with them, one hop to your chair, and under them all. When they are off you again you see that it is free.
fn joins(fx: &mut Fx, s: &Strike, you: &You) {
    let (d, b, c) = (s.dir(), s.b, you.c);
    if b < 0.0 {
        let out = eio(s.on(-4.0, -3.6));
        let (on, _) = trot(c, 0, b, d);
        let hop = bump(2.0 * b - (2.0 * b).floor()) * f64::from(b < STOPS);
        let home = s.on(JUMPS, -0.08);
        let mut p = along(c, on, out);
        p.1 -= 0.4 * hop;
        p = along(p, c, eio(home));
        p.1 -= 0.9 * bump(home);
        let pose = Pose {
            off: (p.0 - c.0, p.1 - c.1),
            size: lerp(lerp(1.0, WALKER, out), 1.0, home),
            roll: 12.0 * sin(PI * 2.0 * b) * f64::from(b < STOPS),
            squash: -0.2 * s.on(-0.08, 0.0),
            way: PI / 2.0,
            ..Pose::REST
        };
        you.pose(fx, b, pose);
        // (all the way round it has an eye on the chairs)
        let to = angle(p, (c.0, c.1 + ROUND.1));
        let mut eyes = Eyes::to((cos(to), -sin(to)), you.lid);
        if b > STOPS {
            eyes = Eyes {
                wide: 1.3,
                ..Eyes::to((0.0, -1.0), you.lid)
            };
        }
        you.eyes(fx, b, &pose, eyes);
        return;
    }
    // each one that leaves lets it up a little
    let off_ = LEAVES_YOU.iter().map(|&b0| eo(s.on(b0 - 0.28, b0))).sum::<f64>() / 3.0;
    let rings = LEAVES_YOU
        .iter()
        .map(|&b0| ring(s.since(b0 - 0.2), 3.0, 0.4))
        .sum::<f64>();
    let mut pose = flat(0.46 * (1.0 - off_) + 0.05 * rings);
    // (it has come down before its chair, not on it)
    pose.off.1 += 0.35 * off_;
    you.pose(fx, b, pose);
    if b < 0.25 {
        return;
    }
    // it looks at us, and after each of them; then there is its own chair, free. And then it isn't, and it looks at us; up
    // at the plant once more; and at us
    let blink = 1.0 - bump(s.on(0.55, 0.7)).max(bump(s.on(3.2, 3.36)));
    let look = match b {
        _ if b < 0.8 => (0.0, 0.0),
        _ if b < 1.3 => (-1.0, 0.1),
        _ if b < 1.8 => (1.0, 0.1),
        _ if b < 1.98 => (0.0, -1.0),
        _ if b < TAKEN + 0.2 => (0.0, 1.0),
        _ if b < 3.0 => (0.0, 0.0),
        _ if b < 3.28 => (0.0, 1.0),
        _ => (0.0, 0.0),
    };
    let hopes = s.on(1.98, 2.08) * (1.0 - s.on(TAKEN, TAKEN + 0.1));
    let eyes = Eyes {
        open: blink * lerp(1.0, 0.5, s.on(TAKEN + 0.18, TAKEN + 0.3)),
        wide: 1.12 + 0.2 * hopes,
        ..Eyes::to(look, you.lid)
    };
    you.eyes(fx, b, &pose, eyes);
}

/// The note `j` (1 to 3) of those who play, whose own chair's seat is at `seat`: it trots, it stands still, it sits on you, it
/// notices, and sits on its own.
fn plays(s: &Strike, c: P, seat: P, j: usize, d: f64, domed: bool) -> Player {
    let b = s.b;
    let k = 0.86 * pop(s.on(-4.2, -3.9)) * (1.0 - ei(s.on(3.95, 4.35)));
    let (on, a) = trot(c, j, b, d);
    let hop = bump(2.0 * b - (2.0 * b).floor()) * f64::from(b < STOPS);
    let ahead = if -sin(a) * d >= 0.0 { 1.0 } else { -1.0 };
    let to = angle(on, (c.0, c.1 + ROUND.1));
    let mut it = Player {
        at: (on.0, on.1 - 0.4 * hop),
        h: LOW,
        k,
        roll: 0.16 * ahead + 0.1 * sin(PI * 2.0 * b),
        faces: ahead,
        look: (cos(to), -sin(to)),
        wide: 1.0,
        bliss: false,
        legs: RUN,
        shoes: SHOES[j - 1],
    };
    if ((2.0 * b).floor() as i64).rem_euclid(2) == 0 {
        it.legs = RUN.map(|leg| leg.map(|p| (-p.0, p.1)));
    }
    if b >= STOPS {
        // not a sound: every eye goes to the same chair
        it.roll = 0.16 * ahead;
        let to = angle(on, (c.0, c.1 - 1.0));
        it.look = (cos(to), -sin(to));
        it.wide = 1.25;
    }
    // which of the fan it is: the one of the right-hand chair on the right, mirrored with the side
    let i = if d > 0.0 || j == 2 { j - 1 } else { 3 - j };
    let (lies, roll, faces) = FAN[i];
    let jump = s.on(JUMPS, 0.0);
    if jump <= 0.0 {
        return it;
    }
    let settles = 0.07 * ring(s.age, 3.0, 0.5);
    let high = if domed { -0.85 } else { settles };
    let heap = (c.0 + lies.0, c.1 + lies.1 + high);
    it.h = MID + 0.6 + if j == 2 { 0.0 } else { 0.1 };
    it.at = along(on, heap, eio(jump));
    it.at.1 -= 1.5 * bump(jump);
    if jump > 0.5 {
        it.faces = faces;
        it.legs = [[(-0.5, -0.55), (-0.9, -0.5)], [(0.6, -0.55), (1.0, -0.45)]];
    }
    it.roll = lerp(it.roll, roll, jump);
    if b < 0.0 {
        return it;
    }
    // on you: they swing on the beat, so pleased with themselves, each till it sees
    let rocks = s.on(0.3, 0.5);
    it.roll = roll + 0.07 * rocks * sin(TAU * b);
    it.look = (0.0, 0.0);
    it.wide = 1.12;
    it.bliss = b > 0.3;
    // it sees: there is a chair free; and hop
    let hops_at = LEAVES_YOU[j - 1];
    let sees = hops_at - 0.42;
    if b >= sees {
        let to = angle(heap, seat);
        it.look = (cos(to), -sin(to));
        it.wide = 1.2;
        it.bliss = false;
    }
    let u = s.on(hops_at - 0.27, hops_at);
    if u > 0.0 {
        let sits = (seat.0, seat.1 - 0.62 * k + 0.05);
        it.at = along(heap, sits, eio(u));
        it.at.1 -= 1.0 * bump(u);
        it.roll = lerp(roll, 0.0, u) + 0.3 * bump(u) * (seat.0 - heap.0).signum();
        it.legs = if u < 1.0 { STAND } else { CROSS };
        it.h = if u < 1.0 { MID + 0.8 } else { LOW };
    }
    if b >= hops_at {
        // (its upper foot rocks)
        let rock = 0.14 * sin(TAU * b);
        it.legs[1][1].1 += rock;
        it.at.1 += 0.1 * ring(s.since(hops_at), 3.0, 0.35);
        it.look = (0.0, 0.0);
        it.wide = 1.0;
        it.bliss = b > hops_at + 0.25;
        // the plant is there: that they have not seen coming either
        if b > TAKEN + 0.1 && b < TAKEN + 1.15 {
            let to = angle(sits_at(seat), (c.0, c.1 - 1.6));
            it.look = (cos(to), -sin(to));
            it.wide = 1.2;
            it.bliss = false;
        }
    }
    it
}

/// Where the head of a note is that sits on the seat at `seat`.
fn sits_at(seat: P) -> P {
    (seat.0, seat.1 - 0.5)
}

/// Nobody under them any more, and two chairs have been taken away, as the game goes: one of the notes has got the third;
/// the other two look at each other across the last. Both jump: crash.
fn nobody_under(fx: &mut Fx, s: &Strike, c: P, seats: &[P; 4]) {
    let b = s.b;
    let goes = ei(s.on(3.95, 4.35));
    let k = 0.86 * (1.0 - goes);
    let crash = 1.5;
    let age = s.since(crash);
    let away = ei(s.on(0.3, 0.6));
    for i in [1, 3] {
        ring_chair(fx, up(seats[i], LOW - 0.1), SMALL * (1.0 - away), 0.0, 0.0);
    }
    // yours comes forward, on to the bare mat
    let mine = along(seats[0], (c.0, c.1 + 0.35), eio(s.on(0.35, 0.7)));
    let jolt = 0.3 * fade(age, 0.35) * f64::from(b >= crash);
    ring_chair(
        fx,
        up(mine, LOW - 0.1),
        SMALL * (1.0 - goes),
        0.12 * ring(age, 3.0, 0.7) * f64::from(b >= crash),
        jolt,
    );
    ring_chair(
        fx,
        up(seats[2], LOW - 0.1),
        SMALL * (1.0 - goes),
        0.0,
        0.2 * fade(s.since(0.75), 0.3),
    );
    for j in 1..4 {
        let (lies, roll, faces) = FAN[j - 1];
        let heap = (c.0 + lies.0, c.1 + lies.1);
        let mut it = Player {
            at: heap,
            h: MID + 0.6,
            k,
            roll,
            faces,
            look: (0.0, 0.0),
            wide: 1.2,
            bliss: false,
            legs: STAND,
            shoes: SHOES[j - 1],
        };
        let u = s.on(0.35, 0.75);
        if j == 2 {
            let sits = (seats[2].0, seats[2].1 - 0.62 * k + 0.05);
            it.at = along(heap, sits, eio(u));
            it.at.1 -= 0.6 * bump(u);
            it.roll = lerp(roll, 0.0, u);
            if u >= 1.0 {
                it.legs = CROSS;
                it.legs[1][1].1 += 0.14 * sin(TAU * b);
                it.h = LOW;
                it.bliss = b < crash;
                it.look = (0.0, 1.0);
            }
            it.draw(fx);
            continue;
        }
        let side = lies.0.signum();
        let stands = (c.0 + 2.55 * side, c.1 + 0.1);
        it.at = along(heap, stands, eio(u));
        it.at.1 -= 0.8 * bump(u);
        it.roll = lerp(roll, 0.0, u);
        // at the chair; at each other
        it.look = if b < 0.98 { (-0.8 * side, -0.7) } else { (-side, 0.1) };
        it.wide = if b < 0.98 { 1.0 } else { 1.2 };
        let jump = s.on(crash - 0.26, crash);
        let off_ = eo(s.on(crash, crash + 0.35));
        let meet = (c.0 + 0.75 * side, c.1 - 0.75);
        it.at = along(it.at, meet, ei(jump));
        it.at.1 -= 0.8 * bump(jump);
        it.at = along(it.at, (c.0 + 2.5 * side, c.1 + 0.95), off_);
        it.at.1 -= 0.7 * bump(off_);
        it.roll += -0.4 * side * bump(jump) + side * 1.5 * off_;
        if jump > 0.0 {
            it.legs = RUN;
        }
        if off_ > 0.0 {
            let a = TAU * 1.6 * b;
            it.look = (0.9 * cos(a), 0.9 * sin(a));
        }
        it.draw(fx);
    }
    fx.star(up((c.0, c.1 - 0.9), MID + 1.5), 1.1, WHITE, age, s.seed + 55);
    fx.dust(c, 2.2, seg(age, 0.0, 0.5), s.seed + 56);
}

/// What stays of MUSICAL CHAIRS: the feet of the four chairs, pressed into the paper, and the steps all round them.
fn footprints(fx: &mut Fx, s: &Strike) {
    let k = s.on(3.6, 4.2);
    if k <= 0.0 {
        return;
    }
    let c = You::of(s).c;
    let mut pen = fx.paper();
    for seat in places(s, c) {
        for (x, y) in [(-0.8, 1.1), (0.8, 1.1), (-0.6, 0.7), (0.6, 0.7)] {
            let p = (seat.0 + x, seat.1 + y);
            pen.disc(p, 0.2, hex(0x3a2418), 0.75 * k)
                .disc((p.0 + 0.05, p.1 + 0.05), 0.13, hex(0x7a5a44), 0.8 * k);
        }
    }
    let mid = (c.0 + ROUND.0, c.1 + ROUND.1);
    for i in 0..22 {
        let a = TAU * f64::from(i) / 22.0;
        let far = if i % 2 == 0 { 0.93 } else { 1.04 };
        let p = (mid.0 + far * TRACK.0 * cos(a), mid.1 + 0.6 + far * TRACK.1 * sin(a));
        let way = angle((0.0, 0.0), (-TRACK.0 * sin(a), TRACK.1 * cos(a)));
        pen.oval(p, 0.27, 0.13, way, hex(0x3a2418), 0.5 * k);
        pen.disc(off(p, way, -0.36, 0.0), 0.1, hex(0x3a2418), 0.5 * k);
    }
}

// ---- WRONG ROW

/// From the middle of one cinema seat to the next.
const PITCH: f64 = 2.75;
/// The stripes of the bucket, and popcorn.
const STRIPE: Col = hex(0xe8323c);
const CORN: Col = hex(0xfff0b8);
/// The leather of the cinema: lighter, for the page is dark then.
const PLUSH: Col = hex(0x2f9a6c);
/// It sets out with its bucket: the film is on, and it is late.
const LATE: f64 = -2.0;

/// A seat of the cinema from the front; `at` is the middle of whoever sits in it. A high back with a round top, an arm
/// on its left and on its right where it is the `last` of its row there, and the seat before it, which tips up (`tips`
/// 1) when it is empty. `k` of it has come up out of the page.
fn stall(fx: &mut Fx, at: P, k: f64, tips: f64, last: [bool; 2]) {
    if k < 0.05 {
        return;
    }
    let foot = (at.0, at.1 + 1.6);
    let on = Place::facing(up(foot, LOW - 0.2), 0.0).scaled(1.0, k);
    let mut t = Tool::new(on);
    t.bar(-0.9, -0.35, 0.9, 0.3, RUBBER);
    fx.tool(t);
    let mut t = Tool::new(on);
    let back = |g: f64| -> Vec<P> {
        let (hx, top) = (1.32 - g, 3.75 - g);
        let arch = (0..=10).map(|i| PI * f64::from(i) / 10.0);
        arch.map(|a| (hx * cos(a), top - 0.95 + 0.95 * sin(a)))
            .chain([(-hx, 0.3 + g), (hx, 0.3 + g)])
            .collect()
    };
    t.slab(&back(0.0), CREAM).slab(&back(0.17), PLUSH).flat();
    t.slab(&rounded((0.0, 3.3), 0.75, 0.09, 0.09), LEATHER_HI).flat();
    for x in [-0.45, 0.45] {
        t.bar(x - 0.05, 0.7, x + 0.05, 2.9, LEATHER_LO).flat();
    }
    fx.tool(t);
    // the seat: down it is a lip before him, up it stands before the back
    let mut t = Tool::new(on);
    let (y, hy) = (lerp(0.42, 1.15, tips), lerp(0.36, 0.95, bump(0.5 * tips)));
    let pts = |g: f64| rounded((0.0, y), 1.08 - g, hy - g, 0.3);
    t.slab(&pts(0.0), CREAM)
        .slab(&pts(PIPING), if tips > 0.5 { LEATHER } else { PLUSH })
        .flat();
    fx.tool(t);
    for (x, ends) in [(-1.0, last[0]), (1.0, last[1])] {
        // (one arm between two; at the end of the row a whole side)
        if x < 0.0 || ends {
            let mut t = Tool::new(on);
            t.bar(0.5 * PITCH * x - 0.16, -0.3, 0.5 * PITCH * x + 0.16, 1.4, RUBBER)
                .slab(&rounded((0.5 * PITCH * x, 1.5), 0.27, 0.2, 0.18), STEEL);
            fx.tool(t);
        }
    }
}

/// A printed note as one of the audience, seen from the side: `k` high, leaning by `roll`, its feet together at `at`. A pale
/// line round it, for the page may be dark.
fn seated(fx: &mut Fx, at: P3, k: f64, roll: f64, faces: f64) {
    let on = Place::facing(at, roll).scaled(k * faces, k);
    let body = |t: &mut Tool, g: f64, col: Col| {
        t.taper(&[(0.42, -0.1), (0.42, 1.6)], 0.11 + g, 0.11 + g, col).flat();
        t.taper(&[(0.42, 1.6), (0.95, 1.2), (1.0, 0.65)], 0.17 + g, 0.08 + g, col)
            .flat();
        t.oval((0.0, -0.15), 0.62 + g, 0.47 + g, col).flat();
    };
    let mut t = Tool::new(on);
    body(&mut t, 0.13, CREAM);
    body(&mut t, 0.0, INK);
    t.oval((-0.2, 0.05), 0.16, 0.09, hex(0x6a6484)).flat();
    fx.tool(t);
}

/// One flake of popcorn, `r` big: three lumps and a brown heart.
fn flake(t: &mut Tool, at: P, r: f64, turned: f64) {
    for i in 0..3 {
        let p = polar(at, turned + TAU * f64::from(i) / 3.0, 0.55 * r);
        t.dot(p, 0.62 * r, if i == 1 { CREAM } else { CORN });
    }
    t.dot(at, 0.3 * r, hex(0xd99a3c)).flat();
}

/// The bucket, its foot at `at`, leaning by `roll`: red and white stripes, and popcorn heaped over its rim.
fn bucket(fx: &mut Fx, at: P3, roll: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let on = Place::facing(at, roll).scaled(k, k);
    let mut t = Tool::new(on);
    for (i, (x, y)) in [
        (-0.55, 1.25),
        (0.0, 1.3),
        (0.55, 1.25),
        (-0.28, 1.6),
        (0.3, 1.62),
        (0.0, 1.9),
    ]
    .into_iter()
    .enumerate()
    {
        flake(&mut t, (x, y), 0.36, i as f64);
    }
    fx.tool(t);
    let mut t = Tool::new(on);
    let x = |u: f64, y: f64| lerp(0.52, 0.82, y / 1.2) * u;
    for i in 0..5 {
        let (u, v) = (-1.0 + 0.4 * f64::from(i), -0.6 + 0.4 * f64::from(i));
        t.slab(
            &[(x(u, 0.0), 0.0), (x(v, 0.0), 0.0), (x(v, 1.2), 1.2), (x(u, 1.2), 1.2)],
            if i % 2 == 0 { STRIPE } else { WHITE },
        );
    }
    t.bar(-0.9, 1.1, 0.9, 1.3, WHITE);
    fx.tool(t);
}

/// Where somebody sits in the cinema: one of the enemies (`ball`) or a printed note.
#[derive(Clone, Copy)]
struct Seat {
    at: P,
    ball: Option<usize>,
    /// Whether nobody sits beside it, on its left and on its right.
    last: [bool; 2],
}

/// When it squeezes past whom: the beat, the place, which way it goes there (1 to the right), and whether the ball is gone
/// with it.
#[derive(Clone, Copy)]
struct Past {
    b: f64,
    at: P,
    ball: usize,
    way: f64,
    popped: bool,
}

/// The cinema: its rows, one for every enemy, and the way through it.
struct Cinema {
    seats: Vec<Seat>,
    past: Vec<Past>,
}

impl Cinema {
    fn of(s: &Strike) -> Cinema {
        let d = s.dir();
        let mut past: Vec<Past> = Vec::new();
        for o in s.blows.iter().filter(|o| o.kind == HitKind::Own) {
            // through the first row toward the far side, over its backs, through the next one the other way; and on
            // the way back everywhere the other way round
            let before = past.iter().find(|p| p.ball == o.ball);
            let n = past.len() as f64;
            let way = before.map_or(d * cos(PI * n).signum(), |p| -p.way);
            past.push(Past {
                b: 0.5 * o.slot as f64,
                at: o.at,
                ball: o.ball,
                way,
                popped: o.popped,
            });
        }
        // every enemy sits where it stood, and notes beside them, where there is room
        let mut seats: Vec<Seat> = Vec::new();
        for foe in &s.foes {
            seats.push(Seat {
                at: foe.at,
                ball: Some(foe.ball),
                last: [true, true],
            });
        }
        if seats.is_empty() {
            seats.push(Seat {
                at: s.to,
                ball: None,
                last: [true, true],
            });
        }
        let wide: &[f64] = if s.foes.len() < 2 {
            &[-1.0, 1.0, -2.0]
        } else {
            &[-1.0, 1.0]
        };
        for i in 0..s.foes.len().max(1) {
            let c = seats[i].at;
            for &k in wide {
                let at = (c.0 + k * PITCH * d, c.1);
                let free = seats
                    .iter()
                    .all(|o| (o.at.0 - at.0).abs() > 2.6 || (o.at.1 - at.1).abs() > 2.9);
                if free && at.0 > 1.3 && at.0 < s.page.0 - 1.3 {
                    seats.push(Seat {
                        at,
                        ball: None,
                        last: [true, true],
                    });
                }
            }
        }
        for i in 0..seats.len() {
            let beside = |x: f64| {
                let p = (seats[i].at.0 + x * PITCH, seats[i].at.1);
                !seats.iter().any(|o| dist(o.at, p) < 0.3)
            };
            seats[i].last = [beside(-1.0), beside(1.0)];
        }
        // (the row farthest up the page is the farthest back)
        seats.sort_by(|a, b| a.at.1.total_cmp(&b.at.1).then(a.at.0.total_cmp(&b.at.0)));
        Cinema { seats, past }
    }

    /// The beat of its last squeeze in the first round, and of the last one of all.
    fn turns(&self) -> (f64, f64) {
        let first = self.past.iter().map(|p| p.b).filter(|&b| b < 2.2).fold(0.0, f64::max);
        let last = self.past.iter().map(|p| p.b).fold(0.0, f64::max);
        (first, last)
    }

    /// The place that has become free for good, and when: the one whose ball went last.
    fn freed(&self) -> Option<(f64, P)> {
        self.past.iter().filter(|p| p.popped).map(|p| (p.b, p.at)).next_back()
    }

    /// Where the end of the row is at which it stops: nobody has kept it a seat.
    fn end(&self) -> P {
        let (first, _) = self.turns();
        let Some(p) = self.past.iter().rfind(|p| p.b <= first + 0.01) else {
            return (0.0, 0.0);
        };
        let row = self.seats.iter().filter(|o| (o.at.1 - p.at.1).abs() < 0.1);
        let far = row.map(|o| (o.at.0 - p.at.0) * p.way).fold(0.0, f64::max);
        (p.at.0 + p.way * (far + 0.5 * PITCH + 1.0), p.at.1 + 0.6)
    }

    /// Its whole way: the beats and where it is on them, from its own mat and back to it.
    fn way(&self, s: &Strike) -> Vec<(f64, P)> {
        let mut way = vec![(LATE, s.me)];
        let (first, last) = self.turns();
        if let Some(p) = self.past.first() {
            way.push((-0.5, (p.at.0 - p.way * 3.6, p.at.1 + 0.8)));
        }
        let mut turned = false;
        for (i, p) in self.past.iter().enumerate() {
            if p.b > first + 0.01 && !turned {
                turned = true;
                way.push(((first + 0.6).min(2.1), self.end()));
                way.push((p.b - 0.3, self.end()));
            }
            // on the beat its rim is on the rim of the one it passes, a moment later it is past
            way.push((p.b, (p.at.0 - 1.6 * p.way, p.at.1 + 0.35)));
            way.push((p.b + 0.2, (p.at.0 + 2.1 * p.way, p.at.1 + 0.6)));
            if let Some(q) = self.past.get(i + 1).filter(|q| q.b < p.b + 0.7) {
                way.push((
                    0.5 * (p.b + 0.2 + q.b),
                    (0.5 * (p.at.0 + q.at.0) + 2.0 * p.way, 0.5 * (p.at.1 + q.at.1) + 0.5),
                ));
            }
        }
        if !turned {
            way.push((first + 0.6, self.end()));
        }
        if let Some((_, seat)) = self.freed() {
            let sits = self.sits();
            way.push((sits - 0.35, way.last().map_or(seat, |w| w.1)));
            way.push((sits, seat));
            way.push((3.9_f64.max(sits + 0.2), seat));
        } else if !turned {
            way.push((3.4, self.end()));
        } else {
            let p = self.past.last().map_or(s.to, |p| (p.at.0 + 3.8 * p.way, p.at.1 + 0.8));
            way.push((last + 0.42, p));
        }
        way.push((4.4, s.me));
        way
    }

    /// When it sits down in the free seat.
    fn sits(&self) -> f64 {
        let (_, last) = self.turns();
        (last + 0.55).max(1.5)
    }
}

/// Where it is at the beat `b` on the way `way`: even through the rows, soft where it stops.
fn walks(way: &[(f64, P)], b: f64) -> P {
    let i = way.partition_point(|w| w.0 <= b);
    match (i.checked_sub(1).map(|i| way[i]), way.get(i)) {
        (Some(p), Some(q)) => along(p.1, q.1, seg(b, p.0, q.0)),
        (Some(p), None) => p.1,
        (None, Some(q)) => q.1,
        (None, None) => (0.0, 0.0),
    }
}

/// The same with its corners rounded.
fn strolls(way: &[(f64, P)], b: f64) -> P {
    along(
        walks(way, b),
        along(walks(way, b - 0.07), walks(way, b + 0.07), 0.5),
        0.6,
    )
}

/// WRONG ROW: they sit so comfortably. It is late, and has popcorn; past all their knees, to the end. No seat. And back.
fn wrong_row(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    if s.b < 0.3 {
        fx.no_ring();
    }
    let (d, b) = (s.dir(), s.b);
    let cinema = Cinema::of(s);
    let way = cinema.way(s);
    let me = strolls(&way, b);
    let goes = ei(s.on(4.0, 4.4));
    let (first, _) = cinema.turns();
    for (i, seat) in cinema.seats.iter().enumerate() {
        let late = 0.06 * i as f64;
        let k = pop(s.on(-4.35 + late, -4.0 + late)) * (1.0 - goes);
        let gone = cinema
            .past
            .iter()
            .find(|p| p.popped && Some(p.ball) == seat.ball)
            .map(|p| p.b);
        // free: the seat tips up, clack
        let tips = gone.map_or(0.0, |g| {
            let taken = if g + 0.1 < cinema.sits() && cinema.freed().is_some_and(|f| dist(f.1, seat.at) < 0.1) {
                s.on(cinema.sits() - 0.2, cinema.sits())
            } else {
                0.0
            };
            (pop(s.on(g + 0.3, g + 0.5)) - taken).max(0.0)
        });
        stall(fx, seat.at, k, tips, seat.last);
        // who sits there leans back, comfortably; and is squeezed as it goes past
        let near = if (me.1 - seat.at.1 - 0.5).abs() < 1.6 && b > -1.6 {
            me.0 - seat.at.0
        } else {
            9.0
        };
        let Some(ball) = seat.ball else {
            let k = 0.95 * k;
            let push = 1.0 - seg(near.abs(), 0.9, 2.3);
            let lean = -0.12 * d - 0.5 * push * near.signum();
            let sways = 0.05 * sin(PI * b + i as f64);
            if k > 0.05 && s.foes.len() + i > 0 {
                let p = (seat.at.0 - 0.1 - 0.35 * push * near.signum(), seat.at.1 + 0.55);
                seated(fx, up(p, LOW + 0.3), 1.05 * k * (1.0 - 0.2 * push), lean + sways, d);
            }
            continue;
        };
        if gone.is_some_and(|g| b > g) {
            continue;
        }
        let mut pose = Pose {
            off: (0.0, 0.05),
            roll: -10.0 * d * s.on(-4.0, -3.7) * (1.0 - s.on(3.9, 4.3)),
            ..Pose::REST
        };
        for p in cinema.past.iter().filter(|p| p.ball == ball) {
            // flat into the back rest, narrow and tall; then it springs back
            let since = s.since(p.b);
            let press = s.on(p.b - 0.12, p.b) * (1.0 - eo(seg(since, 0.16 * s.beat, 0.42 * s.beat)));
            let rings = ring(since - 0.3 * s.beat, 3.5, 0.5);
            if press > 0.01 || (since > 0.0 && since < 0.7) {
                pose.squash = -0.5 * press + 0.12 * rings;
                pose.way = 0.0;
                pose.off.0 += p.way * (0.55 * press);
                pose.roll += 14.0 * p.way * press;
            }
        }
        fx.pose(ball, pose);
        watches(fx, s, &cinema, ball, seat.at, me, &pose);
    }
    comes_by(fx, s, &cinema, &way, me, first);
    // (a glass that bursts has a star of its own)
    let star = Hit { star: 1.0, ..Hit::NONE };
    for o in s.blows.iter().filter(|o| o.landed() && o.kind == HitKind::Own) {
        if !o.bursts() && !o.friendly && !o.shielded {
            land(fx, s, o, &star);
        }
    }
}

/// Whether the glass of the `ball` has burst, whatever burst it. (The picture stands still on the one: there it is whole a
/// moment longer.)
fn burst(s: &Strike, ball: usize) -> bool {
    let pops = s.blows.iter().filter(|o| o.ball == ball && o.popped);
    pops.map(|o| 0.5 * o.slot as f64).any(|b| s.b > 0.1 && s.b > b - 0.02)
}

/// The eyes of the `ball` that sits at `at`, as `pose` has it: it watches the film; it sees who comes there (`me`); squeezed,
/// its eyes stand out of it on both sides; and then it has had enough.
fn watches(fx: &mut Fx, s: &Strike, cinema: &Cinema, ball: usize, at: P, me: P, pose: &Pose) {
    let b = s.b;
    let own = || cinema.past.iter().filter(|p| p.ball == ball);
    let Some(glass) = s.blows.iter().find(|o| o.ball == ball).map(|o| o.glass) else {
        return;
    };
    if b < -3.8 || b > 4.1 || burst(s, ball) {
        return;
    }
    let lid = mix(glass, INK, 0.45);
    let press = (pose.squash / -0.5).clamp(0.0, 1.0);
    let past = own().filter(|p| b > p.b + 0.2).count();
    let near = own().any(|p| b > p.b - 0.9 && b < p.b + 0.2);
    let to = angle(at, me);
    let mut eyes = Eyes::to((0.0, 0.1), lid);
    eyes.open = if past == 0 { 0.62 } else { 0.5 };
    if near || (0.05..0.5).contains(&(b + 1.5)) {
        eyes = Eyes::to((cos(to), -sin(to)), lid);
    }
    eyes.wide = 1.0 + 0.45 * press;
    let blink = bump(s.on(3.45, 3.6));
    eyes.open *= 1.0 - blink;
    eyes.draw(fx, up((at.0 + pose.off.0, at.1 + pose.off.1), MID + 0.3), 1.0, 0.0);
}

/// The alto clarinet with its bucket, on its way; what falls out of it, and who gets it on the head.
fn comes_by(fx: &mut Fx, s: &Strike, cinema: &Cinema, way: &[(f64, P)], me: P, first: f64) {
    let (d, b) = (s.dir(), s.b);
    let was = strolls(way, b - 0.12);
    let goes = (me.0 - was.0) / 0.12;
    let fast = (goes / 12.0).clamp(-1.0, 1.0);
    let seated = cinema.freed().is_some() && b > cinema.sits();
    // small steps, two a beat; it says excuse me with a bow on -1.5 and -1
    let steps = sin(TAU * b).abs() * f64::from(dist(me, was) > 0.02);
    let bows = [-1.5, -1.0]
        .iter()
        .map(|&b0| fade(s.since(b0), 0.2))
        .fold(0.0, f64::max);
    let squeezed = (cinema.past.iter())
        .map(|p| 1.0 - seg((b - p.b - 0.06).abs(), 0.05, 0.2))
        .fold(0.0, f64::max);
    let lands = if seated { fade(s.since(cinema.sits()), 0.3) } else { 0.0 };
    if b > LATE - 0.1 {
        fx.pose(
            s.who,
            Pose {
                off: (me.0 - s.me.0, me.1 - s.me.1 - 0.3 * steps + 0.15 * lands),
                roll: 14.0 * fast + 12.0 * d * bows,
                squash: -0.24 * squeezed - 0.2 * lands,
                way: if lands > 0.0 { PI / 2.0 } else { 0.0 },
                ..Pose::REST
            },
        );
    }
    // the bucket: it pops up on its head as it sets out
    let k = pop(s.on(LATE - 0.4, LATE)) * (1.0 - ei(s.on(4.05, 4.4)));
    let head = if b > LATE { (me.0, me.1 - 0.3 * steps) } else { s.me };
    let tilt = 0.2 * fast + 0.12 * sin(TAU * b) * f64::from(dist(me, was) > 0.02);
    bucket(fx, up((head.0 + 0.1 * d, head.1 - 0.72), MID + 1.0), tilt, k);
    // no seat: it looks at us; and seated, at last, it shuts its eyes
    let looks = s.on(first + 0.5, first + 0.62) * f64::from(first < 1.6) * (1.0 - s.on(2.25, 2.3));
    let lid = mix(s.col, INK, 0.35);
    if looks > 0.0 && !seated && (cinema.freed().is_none() || cinema.turns().1 > first) {
        let blink = 1.0 - bump(s.on(first + 0.85, first + 0.97));
        Eyes {
            open: blink,
            ..Eyes::to((0.0, 0.0), lid)
        }
        .draw(fx, up(me, MID + 0.6), 1.0, 0.0);
    } else if seated && b < 3.9 {
        // (at last! One look at us; and one more, whether nobody minds)
        let shuts = |b0: f64| s.on(b0, b0 + 0.2) * (1.0 - s.on(b0 + 0.65, b0 + 0.8));
        let sat = cinema.sits();
        let look = if b < sat + 0.9 { (0.0, 0.0) } else { (-d, 0.0) };
        Eyes {
            open: 1.0 - shuts(sat + 0.35).max(s.on(sat + 1.7, sat + 1.9)),
            ..Eyes::to(look, lid)
        }
        .draw(fx, up(me, MID + 0.6), 1.0, 0.0);
    }
    for (i, p) in cinema.past.iter().enumerate() {
        let since = s.since(p.b);
        if since < 0.0 {
            continue;
        }
        // a gust of popcorn out of the bucket
        let u = since / 0.62;
        let mut t = Tool::new(Place::page(MID + 1.4));
        if u < 1.0 {
            for j in 0..7u64 {
                let r = |n: u64| rnd2(s.seed + 90 + 7 * i as u64 + j, n);
                let x = p.at.0 - 0.9 * p.way + (2.2 * r(0) + 1.6 * p.way) * u;
                let y = p.at.1 - 1.6 - (2.6 + 1.2 * r(1)) * u * (1.0 - u) * 2.0 + 2.6 * u * u;
                flake(&mut t, (x, y), 0.3, 6.0 * u + j as f64);
            }
            fx.tool(t);
        }
        // what lies on the head of that one from now on
        let again = cinema.past.iter().any(|q| q.ball == p.ball && q.b < p.b);
        let gone = burst(s, p.ball);
        if since > 0.12 && !gone && !again {
            let bounce = 0.35 * bump(seg(since, 0.12, 0.32));
            // (as it comes back it leaves the rest)
            let more = cinema
                .past
                .iter()
                .any(|q| q.ball == p.ball && b > q.b + 0.12 && q.b > p.b);
            let n = if more { HEAPED.len() } else { 4 };
            crumbs(
                fx,
                up((p.at.0, p.at.1 - bounce), MID + 0.5),
                &HEAPED[..n],
                1.0 - goes_home(s),
            );
        }
    }
}

/// How far the whole cinema is gone at the end of the turn.
fn goes_home(s: &Strike) -> f64 {
    s.on(4.3, 4.5)
}

/// Where popcorn lies on somebody who has been passed: the first four flakes on its head; and after the second time, all
/// over it.
const HEAPED: [P; 13] = [
    (-0.36, 0.9),
    (0.08, 0.98),
    (0.5, 0.86),
    (0.0, 1.32),
    (-0.78, 0.68),
    (0.88, 0.6),
    (-0.4, 1.36),
    (0.42, 1.34),
    (0.04, 1.72),
    (-0.98, -0.62),
    (-0.52, -1.02),
    (0.22, -1.1),
    (0.96, -0.72),
];

/// Popcorn on the ball round `at`, its flakes where `lies` says, `k` big.
fn crumbs(fx: &mut Fx, at: P3, lies: &[P], k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, 0.0));
    for (i, &p) in lies.iter().enumerate() {
        flake(&mut t, p, 0.32 * k, 2.0 * i as f64);
    }
    fx.tool(t);
}

/// What stays of WRONG ROW: popcorn all along the way it went.
fn spilt(fx: &mut Fx, s: &Strike) {
    let cinema = Cinema::of(s);
    let way = cinema.way(s);
    let mut pen = fx.paper();
    for i in 0..34u64 {
        let b0 = lerp(-0.6, 3.6, i as f64 / 33.0);
        if s.b < b0 + 0.5 {
            break;
        }
        let p = walks(&way, b0);
        let at = (
            p.0 + 0.9 * rnd2(s.seed, 300 + i),
            p.1 + 0.9 + 0.5 * rnd2(s.seed, 340 + i),
        );
        let r = 0.13 + 0.05 * rnd(s.seed, 380 + i);
        for (col, g) in [(INK, 0.07), (CORN, 0.0)] {
            for j in 0..3 {
                pen.disc(polar(at, i as f64 + TAU * f64::from(j) / 3.0, 0.8 * r), r + g, col, 1.0);
            }
        }
    }
}

/// What a ball keeps of it all: a flake of popcorn on its rim.
fn souvenir(fx: &mut Fx, kept: &Kept) {
    let Some(&(_, age)) = kept.had.iter().rfind(|h| h.0 == Some(Level::Low)) else {
        return;
    };
    if kept.gone.is_some() || age < 4.2 * kept.beat {
        return;
    }
    let mut t = Tool::new(Place::facing(up(kept.at, MID + 0.4 + kept.lift), kept.roll).scaled(kept.size, kept.size));
    flake(&mut t, polar((0.0, 0.0), 2.0, 0.98), 0.27, 0.6);
    flake(&mut t, polar((0.0, 0.0), 1.6, 1.0), 0.24, 2.0);
    fx.tool(t);
}
