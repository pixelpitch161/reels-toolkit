//! ALTO CLARINET's show ([`Show`]): its four attacks as Bar Fight's page draws them. In every band it is the one nobody
//! has kept a seat for. So it brings chairs, and they are on its side. They have no eyes: a chair looks with its whole
//! back rest, and it runs, scrapes and sits like a dog.
//!
//! - Ordinary, Take a seat (homing): a seat in green leather with cream piping gallops up and turns its seat to the enemy.
//!   Three endings: the folding chair is so polite that it takes one step back, and in the end it sits down on the enemy;
//!   the office chair screws the enemy up, turn by turn, till it falls over; the sofa swallows the enemy, and what comes
//!   out first is somebody who has been in there for years.
//! - LV2, FLAT PACK (trap): a long parcel lands on the enemy, who builds a chair out of it, beautifully, and sits down,
//!   proud. One screw is left over. Then it all falls apart.
//! - LV3, MUSICAL CHAIRS (big ring): they all trot round the ring of chairs. The enemy sits down first, in triumph; but the
//!   music has not stopped. Then it does, and they all sit down: on the enemy. At last there are chairs enough, and the
//!   alto clarinet tiptoes up to one; a potted plant sits there.
//! - LOW, WRONG ROW (every ball): the enemies sit in the cinema. It comes late, with popcorn, and squeezes past their knees
//!   to the end of the row. No seat. And all the way back.

use bf_barfight::kit::Level;
use bf_picture::page::strike::geom::{
    P, PI, TAU, along, angle, bump, cos, dist, ei, eio, eo, fade, lerp, off, polar, pop, ring, rnd, rnd2, seg, sin,
    turn,
};
use bf_picture::page::strike::{
    Act, Col, Fx, HitKind, INK, Kept, LOW, MID, P3, Place, Pose, Show, Strike, Tool, WHITE, Wear, Worn, hex, mix, up,
};

use super::parts::{CREAM, CREAM_LO, Eyes, STEEL, STEEL_LO};

/// The show.
pub const SHOW: Show = Show {
    ordinary: Act::new(take_a_seat),
    lv2: Act::new(flat_pack).marks(assembly).cold(),
    lv3: Act::new(musical_chairs).marks(footprints).cold(),
    low: Act::new(wrong_row).marks(spilt).keeps(souvenir).cold(),
    wears: Some(falls_apart),
    ..Show::STUB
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

    /// Its eyes, on it as it stands by `pose`.
    fn eyes(&self, fx: &mut Fx, b: f64, pose: &Pose, eyes: Eyes) {
        if self.here(b) && pose.size > 0.3 {
            let at = (self.c.0 + pose.off.0, self.c.1 + pose.off.1);
            let k = pose.size * (1.0 + 0.075 * pose.lift.max(0.0));
            eyes.draw(fx, up(at, MID + 0.3), k, 0.0);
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

/// It leaves the shooter, it is there, it turns its seat to you.
const LEAVES: f64 = -2.5;
const COMES: f64 = -1.2;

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

/// Where a seat is on its way at the beat `b`: from beside the shooter to `to`, and how far (0 to 1).
fn runs(s: &Strike, to: P, b: f64) -> (P, f64) {
    let from = (s.me.0 + 2.7 * s.dir(), s.me.1 + 0.2);
    let u = seg(b, LEAVES, COMES);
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

/// THE POLITE CHAIR: you sit down, it takes one step back. You stay on the floor, on purpose; so it sits down on you.
fn polite(fx: &mut Fx, s: &Strike, you: &You) {
    let (d, b, c) = (s.dir(), s.b, you.c);
    // where its seat is as it stands on the ground beside the ball, `x` toward the enemy from the ball's middle
    let stand = |x: f64| (c.0 + d * x, c.1 + 1.0 - LEGS);
    let side_step = -2.35;
    let mut chair = Folding::at(stand(-2.9), d);
    if b < -1.0 {
        // it stands there, scrapes, and is off, its head first
        let (p, u) = runs(s, stand(-2.9), b);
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
                let b0 = lerp(LEAVES, COMES, f64::from(i) / 4.0);
                let (p, _) = runs(s, stand(-2.9), b0);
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
        let turned = eio(s.on(-1.0, -0.8));
        chair.faces = -d * cos(PI * turned);
        let x = lerp(-2.9, 0.0, eio(s.on(-0.95, -0.72)));
        let x = lerp(x, side_step, eo(s.on(-0.24, -0.05)));
        if you.domed || you.ball.is_none() {
            // (nobody comes out of a dome: it runs into it)
            chair.at = stand(lerp(-3.4, -2.9, ei(s.on(-0.4, 0.0))));
        } else {
            chair.at = stand(x);
            chair.nod = 0.35 * bump(s.on(-0.75, -0.4));
            let hop = seg(b, -1.0, -0.74);
            let sat = (0.0, -LEGS - 0.42);
            let falls = ei(s.on(-0.13, 0.0));
            let mut pose = Pose {
                off: (0.0, sat.1 * eo(hop) * (1.0 - falls) - 0.9 * bump(hop)),
                squash: -0.2 * fade(s.since(-0.74), 0.16) + 0.16 * s.on(-0.13, 0.0),
                way: PI / 2.0,
                ..Pose::REST
            };
            pose.off.1 += 0.18 * fade(s.since(-0.74), 0.16);
            you.pose(fx, b, pose);
            // (it hangs in the air a moment, as one does)
            if b > -0.3 {
                let eyes = Eyes {
                    wide: 1.3,
                    ..Eyes::to((0.0, -1.0), you.lid)
                };
                you.eyes(fx, b, &pose, eyes);
            } else if b > -0.7 {
                let eyes = Eyes {
                    open: 0.0,
                    ..Eyes::to((0.0, 0.0), you.lid)
                };
                you.eyes(fx, b, &pose, eyes);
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
        chair.at = stand(side_step);
        let look = eio(s.on(0.4, 0.8)) * (1.0 - s.on(1.0, 1.1));
        (chair.neck, chair.nod) = (0.35 * look, 0.7 * look);
        chair.nod += 0.12 * sin(TAU * 2.0 * b) * look;
    } else {
        chair.at = stand(side_step - 0.45 * eo(s.on(0.5, 0.75)));
        // who, me? it looks at the sky, one foot drawing rings on the floor
        let away = eio(s.on(0.75, 1.0)) * (1.0 - eio(s.on(1.75, 2.0)));
        (chair.neck, chair.nod) = (-0.42 * away, -0.7 * away);
        chair.roll = 0.05 * away * d * sin(TAU * b);
        chair.feet[0].0 += 0.35 * away * (0.6 + 0.4 * sin(TAU * b));
        chair.feet[0].1 += 0.12 * away * (1.0 + cos(TAU * b));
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
        for i in 0..4 {
            chair.feet[i] = along(chair.feet[i], CROSSED[i], eio(sits));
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

/// How long the whole screw is.
const SCREW: f64 = 2.9;

impl Office {
    /// Where its seat is, and how big there.
    fn top(&self) -> (P, f64) {
        let (x, y) = (self.out * sin(self.lean), self.out * cos(self.lean));
        ((self.foot.0 + x, self.foot.1 - y), 1.0 + 0.3 * self.out / SCREW)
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
        t.rod((0.0, 0.0), (long, 0.0), 0.32, STEEL).metal();
        let n = (long / 0.42) as i32;
        let turned = (self.seat / TAU).rem_euclid(1.0);
        for i in 0..=n {
            let x = 0.42 * (f64::from(i) + turned);
            if x < long - 0.1 {
                t.rod((x - 0.1, -0.27), (x + 0.1, 0.27), 0.07, RUBBER).flat();
            }
        }
        fx.tool(t);
    }

    /// Its seat, round `at`, `k` big, at the height `h`: the cushion, two arms and the back rest bent round it.
    fn seat(&self, fx: &mut Fx, at: P, k: f64, h: f64) {
        let on = Place::facing(up(at, h), self.seat).scaled(k, k);
        let mut t = Tool::new(on);
        for x in [-1.0, 1.0] {
            t.rod((1.25 * x, 0.2), (1.66 * x, 0.2), 0.14, STEEL).taper(
                &[(1.66 * x, 0.7), (1.66 * x, -0.8)],
                0.25,
                0.25,
                RUBBER,
            );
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
        let (p, u) = runs(s, gate, b);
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
            let (p, _) = runs(s, gate, b0);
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
    chair.foot = (c.0 + 0.42 * d * (1.0 - eo(s.on(0.1, 0.5))), c.1 + 0.8 * u);
    chair.out = SCREW * eio(u);
    if !stays {
        // nobody on it: it goes up all the same, looks round, and comes down again, pfff
        let sinks = ei(s.on(1.22, 1.5));
        let age = s.since(1.5);
        chair.out = SCREW * (1.0 - sinks) * eio(u) + 0.25 * ring(age, 3.0, 0.4).max(0.0);
        chair.lean = 0.1 * bump(s.on(0.95, 1.3)) * d;
        let (at, k) = chair.top();
        chair.foot(fx, at);
        chair.seat(fx, at, k * (1.0 - 0.08 * fade(age, 0.3)), LOW + 0.2);
        fx.dust(c, 2.6, seg(age, 0.0, 0.5), s.seed + 21);
        return;
    }
    // a wobble; and over: the foot shoots out from under it, and where it stood you come down
    let sways = s.on(2.45, 2.75);
    chair.lean = 0.12 * sin(TAU * 2.2 * (b - 2.45)) * sways * (1.0 - s.on(2.78, 2.8));
    let tips = ei(s.on(2.72, falls));
    let after = s.since(falls);
    let (mut at, mut k) = chair.top();
    if tips <= 0.0 {
        chair.foot(fx, at);
        chair.seat(fx, at, k, LOW + 0.2);
    } else {
        chair.lean = lerp(chair.lean, d * 0.62 * PI, tips);
        let rolls = eio(s.on(3.05, 3.9));
        chair.foot = (c.0 - d * (2.7 * tips + 1.5 * rolls), c.1 + lerp(0.8, 0.55, tips));
        chair.star = 1.6 * PI - d * (1.2 * tips + 2.4 * rolls);
        // (the seat has come off its screw: it hops once and lies there on its back)
        let hops = seg(after, 0.0, 0.32);
        chair.out = SCREW * lerp(1.0, 0.45, tips);
        let screw = chair.top().0;
        chair.foot(
            fx,
            along(screw, (chair.foot.0, chair.foot.1 - 1.35), eo(s.on(3.0, 3.3))),
        );
        at = along(at, (c.0 + 0.4 * d, c.1 - 0.2), tips);
        at = (at.0 + 2.5 * d * eo(hops), at.1 + 0.9 * eo(hops) - 1.1 * bump(hops));
        k = lerp(k, 0.92, tips);
        let mut seat = chair;
        seat.seat = chair.seat + d * (1.0 * tips + 1.3 * eo(hops));
        seat.seat(fx, at, k, LOW);
    }
    if !you.here(b) {
        return;
    }
    let (top, big) = chair_ride(&chair, c, k, tips, at);
    let mut pose = Pose {
        off: (top.0 - c.0, top.1 - c.1),
        size: big,
        roll: (chair.seat - behind).to_degrees(),
        ..Pose::REST
    };
    if tips > 0.0 {
        pose.roll = 200.0 * d * tips * (1.0 - s.on(falls, falls + 0.1));
        if b >= falls {
            pose = flat(0.4 * (1.0 - eo(seg(after, 0.1, 0.4))) + 0.12 * ring(after, 3.0, 0.6));
        }
    }
    you.pose(fx, b, pose);
    if b > 2.35 && b < 2.95 {
        // eye to eye with whoever is watching
        let look = (0.5 * sin(TAU * 1.1 * (b - 2.45)) * sways, 0.0);
        let eyes = Eyes {
            wide: 1.2,
            ..Eyes::to(look, you.lid)
        };
        you.eyes(fx, b, &pose, eyes);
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
    fx.dust((c.0, c.1 + 0.6), 2.2, seg(after, 0.0, 0.5), s.seed + 22);
}

/// Where who sits on the chair is, and how big: on its seat, and as it tips (`tips`) down to its own place.
fn chair_ride(chair: &Office, c: P, k: f64, tips: f64, at: P) -> (P, f64) {
    if tips <= 0.0 {
        let (top, _) = chair.top();
        (top, k)
    } else {
        (along(at, c, tips), lerp(1.3, 1.0, tips))
    }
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

/// Tufts of fluff round a ball at `at`, `r` in radius: all round it and, `over` it, some on its brow.
fn fluff(fx: &mut Fx, at: P3, r: f64, turned: f64, over: bool) {
    let mut t = Tool::new(Place::facing(at, turned).scaled(r, r));
    let n = if over { 5 } else { 12 };
    for i in 0..n {
        let i_ = i as f64;
        let (a, far) = if over {
            (PI * (0.22 + 0.14 * i_), 0.92)
        } else {
            (TAU * i_ / 12.0, 1.0)
        };
        let size = [0.34, 0.24, 0.3, 0.22][i % 4];
        t.dot(
            polar((0.0, 0.0), a, far),
            size,
            if i % 2 == 0 { FLUFF } else { FLUFF_LO },
        );
    }
    fx.tool(t);
}

/// The stranger: a ball nobody knows any more, grey all over, that has been in the sofa for years.
fn stranger(fx: &mut Fx, at: P3, eyes: Eyes) {
    fluff(fx, at, 1.0, 0.0, false);
    let mut t = Tool::new(Place::facing(at, 0.0));
    t.dot((0.0, 0.0), 1.0, hex(0xa7a2b5));
    for (x, y, r) in [
        (-0.6, -0.45, 0.26),
        (0.55, -0.5, 0.32),
        (0.05, -0.72, 0.24),
        (0.7, 0.35, 0.2),
    ] {
        t.dot((x, y), r, FLUFF).flat();
    }
    // a cobweb of one thread, and a tuft that stands up
    t.taper(&[(-0.1, 0.95), (0.05, 1.4), (0.4, 1.55)], 0.12, 0.08, FLUFF)
        .taper(&[(-0.15, 0.95), (-0.4, 1.35)], 0.12, 0.07, FLUFF_LO);
    fx.tool(t);
    eyes.draw(fx, at, 1.0, 0.0);
}

/// THE SOFA: it swallows you between its cushions. A lump left, a lump right; and out comes a ball, but it is not you.
fn sofa(fx: &mut Fx, s: &Strike, you: &You) {
    let (d, b, c) = (s.dir(), s.b, you.c);
    // so far below its middle the crack is in which you sit
    let home = (c.0, c.1 + 0.4);
    let gate = (c.0 - 4.4 * d, c.1 - 0.4);
    let mut it = Sofa::at(home);
    if b < 0.0 {
        let (p, u) = runs(s, gate, b);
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
            let (p, _) = runs(s, gate, b0);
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
    let (out, back) = if stays { (2.0, 2.55) } else { (1.0, 1.75) };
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
            (if b < out + 0.45 { -1.0 } else { 1.0 } * (1.0 - sees), 0.0)
        };
        let eyes = Eyes {
            open: lerp(0.45 * blink, 1.0, sees),
            wide: 1.0 + 0.35 * sees,
            ..Eyes::to(look, FLUFF_LO)
        };
        stranger(fx, up((it.at.0, it.at.1 + 0.9 - 1.75 * rises), LOW + 0.2), eyes);
    }
    if coughed {
        it.front(fx, LOW + 0.3);
    } else {
        it.front(fx, MID + 0.4);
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
            Pose {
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
        fluff(fx, up(at, LOW + 0.5), 1.0, 0.3, false);
        fluff(fx, up(at, MID + 0.35), 1.0, 0.0, true);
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

/// Pale birch and its cut edges, the white box and its shade, the blue tape.
const BIRCH: Col = hex(0xffe9b4);
const BIRCH_LO: Col = hex(0xc8965a);
const BOX: Col = hex(0xfdfdff);
const BOX_LO: Col = hex(0xb4bcd4);
const TAPE: Col = hex(0x2a5fe8);
/// The legs of its chair go in on these beats, its back, you sit down on it, and you see the screw.
const BACK: f64 = 2.0;
const SEATED: f64 = 2.5;
const SEES: f64 = 3.0;
/// How high the seat of the wooden chair is, over the ground.
const TALL: f64 = 1.75;

/// A long flat parcel whose middle is at `at`, `k` big, turned by `roll`, its two halves bent down by `bent` where it
/// lies on something round; `tapes` strips of tape are round it (0 to 3).
fn parcel(fx: &mut Fx, at: P3, k: f64, roll: f64, bent: f64, tapes: f64) {
    let on = Place::facing(at, roll).scaled(k, k);
    let halves = [-1.0, 1.0].map(|x: f64| (x, joint(on, (0.0, 0.0), -x * bent)));
    let mut t = Tool::new(on);
    // (a part at a time, both halves: one box, not two)
    for &(x, half) in &halves {
        let p = |q: P| own(on, half.point(q));
        t.slab(
            &[p((0.0, -0.75)), p((2.7 * x, -0.75)), p((2.7 * x, -0.3)), p((0.0, -0.3))],
            BOX_LO,
        );
    }
    for &(x, half) in &halves {
        let p = |q: P| own(on, half.point(q));
        t.slab(
            &[p((0.0, -0.35)), p((2.7 * x, -0.35)), p((2.7 * x, 0.75)), p((0.0, 0.75))],
            BOX,
        );
    }
    for (i, x) in [-1.7, 0.0, 1.7].into_iter().enumerate() {
        let far = seg(tapes, i as f64, i as f64 + 1.0);
        if far > 0.05 {
            let half = if x < 0.0 { halves[0].1 } else { halves[1].1 };
            let p = |q: P| own(on, half.point(q));
            let y = lerp(0.75, -0.75, far);
            t.slab(
                &[
                    p((x - 0.24, y)),
                    p((x + 0.24, y)),
                    p((x + 0.24, 0.75)),
                    p((x - 0.24, 0.75)),
                ],
                TAPE,
            )
            .flat();
        }
    }
    fx.tool(t);
}

/// The point of its own page at which `on` has the page point `p` (its two sides are square to each other).
fn own(on: Place, p: P) -> P {
    let g = 1.0 + 0.075 * (on.at.2 - MID).max(0.0);
    let (x, y) = ((p.0 - on.at.0) / g, (p.1 - on.at.1) / g);
    let along = |a: P| (x * a.0 + y * a.1) / (a.0 * a.0 + a.1 * a.1).max(1e-9);
    (along(on.x), along(on.y))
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
        .bar(-1.75, -0.48, 1.75, 0.48, hex(0xd4daea))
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
}

/// Where the seat's middle is and how it leans.
fn seat_of(it: &Built, d: f64) -> (P, f64) {
    let high = |leg: f64| 0.2 + (TALL - 0.2) * leg;
    let (l, r) = (high(it.legs[0]), high(it.legs[1]));
    let mid = 0.5 * (l + r) * it.seat;
    ((it.foot.0, it.foot.1 - mid), d * slope((l - r) / 2.4) + it.lean)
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
            let front = joint(hip, (0.27 * x, 0.0), if i == 1 { 0.3 } else { 0.0 });
            plank(fx, joint(front, (0.0, -long * k), 0.0), 0.22, long * k);
        }
    }
    let mut t = Tool::new(on);
    t.slab(&[(-1.45, -0.2), (1.45, -0.2), (1.15, 0.28), (-1.15, 0.28)], BIRCH)
        .bar(-1.45, -0.42, 1.45, -0.16, BIRCH_LO);
    fx.tool(t);
}

/// What it all looks like, fallen apart, `u` of the way (0 to 1): a star of boards round `foot`.
fn boards(fx: &mut Fx, foot: P, d: f64, u: f64, k: f64) {
    let v = eo(u);
    let up_ = 1.3 * bump(u);
    // each: where from, where to, how it lies, how big
    let from = [(-1.0, -0.8), (1.0, -0.8), (-0.5, -0.8), (0.5, -0.8)];
    let to = [(-2.5, 0.75), (2.5, 0.3), (0.7, -2.1), (2.0, -1.4)];
    let turn = [1.25, -1.9, 0.3, 0.8];
    let at = |p: P| (foot.0 + d * p.0, foot.1 + p.1);
    let back = at((-1.0 * v, lerp(-TALL, -0.9, v) - up_));
    let on = Place::facing(up(back, LOW - 0.1), -1.0 * d * v).scaled(k, k);
    ladder(fx, on);
    let seat = at((lerp(0.0, -0.3, v), lerp(-TALL, 0.35, ei(u))));
    for i in 0..4 {
        let p = along(from[i], to[i], v);
        let p = at((p.0, p.1 - up_ * (1.0 + 0.3 * i as f64)));
        let on = Place::facing(up(p, LOW), d * turn[i] * v * (1.0 + 0.6 * u)).scaled(k, k);
        plank(fx, on, 0.2, 0.75);
    }
    let on = Place::facing(up(seat, LOW), 0.1 * d * v).scaled(k, k);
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
        let soft = if you.ball.is_none() || you.domed {
            0.0
        } else {
            1.0 - drops
        };
        let bent = soft * (0.2 + 0.1 * ring(s.now, 5.0, 0.5)) * (1.0 - slides);
        let h = if slides > 0.3 { LOW } else { MID + 0.6 };
        parcel(
            fx,
            up((at.0, at.1 - 0.8 * bump(slides)), h),
            1.0,
            0.12 * d * slides,
            bent,
            3.0,
        );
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
        };
        nobody_builds(fx, s, &done, alone.max(0.5), c);
        if b > alone {
            return;
        }
    }
    // a leg, a leg, the back: each hops into its place and is screwed tight, on the beat
    let it = Built {
        foot,
        seat: pop(s.on(0.55, 0.8)),
        legs: [eo(s.on(0.8, 1.0)), eo(s.on(1.3, 1.5))],
        back: ei(s.on(1.72, BACK)),
        lean: 0.03 * ring(s.since(SEATED), 2.5, 0.6),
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
    if b >= 4.0 {
        let falls = ei(s.on(4.0, 4.14));
        pose = Pose {
            off: (0.0, seat.1 * (1.0 - falls)),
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
        let sees = eio(s.on(SEES - 0.02, SEES + 0.15));
        let proud = s.on(SEATED, SEATED + 0.1);
        let look = if b < SEATED - 0.3 {
            (-d, 0.2 - 0.4 * works)
        } else {
            (0.0, 0.7 * proud)
        };
        let look = (lerp(look.0, 0.9 * cos(to), sees), lerp(look.1, -1.2 * sin(to), sees));
        let mut eyes = Eyes::to(look, you.lid);
        eyes.open = lerp(1.0, 0.3, proud) + 0.7 * sees * proud;
        eyes.wide = 1.0 + 0.25 * s.on(SEES + 0.15, SEES + 0.3);
        you.eyes(fx, b, &pose, eyes);
    }
    if b < 4.0 {
        // the screw: in it rolls, ting, and lies in a light of its own
        let u = s.on(SEES - 0.35, SEES);
        if u > 0.0 {
            let from = (place.0 + 2.6 * d, place.1 - 1.2);
            let at = along(from, place, eo(u));
            if u >= 1.0 {
                fx.light()
                    .disc(place, 1.15, WHITE, 0.35)
                    .ring(place, 1.15, 0.1, WHITE, 0.8);
            }
            lying(fx, (at.0, at.1 - 0.5 * bump(u)), d, 5.0 * (1.0 - u), 1.0);
            fx.star(
                up((place.0 - 0.3 * d, place.1 - 0.4), MID + 0.6),
                0.6,
                WHITE,
                s.since(SEES),
                s.seed + 9,
            );
        }
    }
}

/// The screw lying on the page, its middle at `at`, rolled by `turned`.
fn lying(fx: &mut Fx, at: P, d: f64, turned: f64, k: f64) {
    let roll = -1.15 * d;
    let foot = (at.0 - 0.65 * sin(roll), at.1 + 0.65 * cos(roll));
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
        parcel(fx, up(from, LOW), k, 0.0, 0.0, 0.0);
        return;
    }
    if flies <= 0.0 {
        let lift = eio(heaves);
        let at = (from.0 - 0.6 * d * lift, from.1 - 1.4 * lift + 0.1 * jolt);
        parcel(fx, up(at, LOW), 1.0 + 0.04 * jolt, -0.25 * d * lift, 0.05 * jolt, tapes);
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
        0.0,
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
    boards(fx, was.foot, d, seg(b, done - 0.2, done + 0.4), 1.0);
    // round it rolls, slower and slower, and there it lies: the one that is always left over
    let rolls = done + 0.35;
    let ends = (rolls + 0.6).max(1.5);
    let u = seg(b, rolls, ends + 0.35);
    if u > 0.0 {
        let a = -0.4 + 1.15 * TAU * eo(u);
        let r = 1.0 + 1.2 * u;
        let at = (c.0 - d * r * cos(a), c.1 + 0.8 + 0.6 * r * sin(a));
        lying(fx, at, d, 9.0 * eo(u), 1.0);
        fx.star(
            up((at.0, at.1 - 0.4), MID + 0.6),
            0.6,
            WHITE,
            s.since(ends + 0.3),
            s.seed + 9,
        );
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
    boards(fx, (c.0, c.1 + 1.0), d, u, k);
    fx.dust((c.0, c.1 + 0.6), 3.0, seg(age, 0.05, 0.6), w.seed + 3);
    let place = screw_at(c, d);
    let stands = pop(seg(age, 0.05, 0.3));
    let over = ei(seg(age, 0.75, 0.95));
    let roll = d * (-1.15 * (1.0 - stands) + 1.3 * over + 0.12 * sin(20.0 * age) * stands);
    screw(
        fx,
        Place::facing(up((place.0, place.1 + 0.5), LOW + 0.2), roll).scaled(k, k),
        26.0 * age,
    );
}

/// What stays of FLAT PACK: the sheet of paper that was in the box, with the chair on it in blue, all its parts apart,
/// and one screw.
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
    // the back, the seat and the legs, and the dotted ways they go together
    for x in [-0.45, 0.45] {
        line((x, 0.55), (x, 1.35), 0.12);
        line((x, -0.75), (x, -1.3), 0.12);
        line((x, 0.2), (x, 0.32), 0.08);
        line((x, -0.42), (x, -0.54), 0.08);
    }
    line((-0.55, 1.3), (0.55, 1.3), 0.2);
    line((-0.45, 0.9), (0.45, 0.9), 0.1);
    line((-0.7, -0.1), (0.7, -0.1), 0.24);
    line((0.95, -1.35), (0.95, -0.95), 0.12);
    line((0.8, -0.95), (1.1, -0.95), 0.14);
}

// ---- MUSICAL CHAIRS

/// How many chairs stand in the ring, how far out, and how far out they trot round it. There is one walker more.
const CHAIRS: usize = 6;
const RING: f64 = 2.75;
const TRACK: f64 = 4.55;
/// How big a chair of the ring is, and how small a ball makes itself that trots along.
const SMALL: f64 = 0.86;
const WALKER: f64 = 0.8;
/// You sit; the music stops; they are off their feet; the chairs clap in; and out again.
const SAT: f64 = -1.5;
const STOPS: f64 = -0.9;
const CLAPS: f64 = 0.5;
const FREE: f64 = 1.75;

/// A chair seen from above, its back rest turned out along `out` from the ring's middle, `k` big.
fn ring_chair(fx: &mut Fx, at: P, out: f64, k: f64, h: f64) {
    if k < 0.05 {
        return;
    }
    // (on its own page its back is up)
    let on = Place::facing(up(at, h), out + PI / 2.0).scaled(k, k);
    let mut t = Tool::new(on);
    for x in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            t.dot((0.88 * x, 0.88 * y), 0.24, STEEL);
        }
    }
    fx.tool(t);
    let mut t = Tool::new(on);
    cushion(&mut t, (0.0, 0.0), 1.02, 1.0, 0.35);
    fx.tool(t);
    let y = 1.18;
    let mut t = Tool::new(on);
    for x in [-0.8, 0.8] {
        t.rod((x, 0.8), (x, y), 0.13, STEEL);
    }
    let bow = |g: f64| -> Vec<P> {
        let edge = |y0: f64, x: f64| (x * (1.25 - g), y0 - 0.22 * x * x);
        let xs = || (0..=8).map(|i| -1.0 + f64::from(i) / 4.0);
        (xs().map(|x| edge(y + 0.5 - g, x)))
            .chain(xs().map(|x| edge(y - 0.06 + g, -x)))
            .collect()
    };
    t.slab(&bow(0.0), CREAM).slab(&bow(PIPING), LEATHER).flat();
    t.taper(
        &[(-0.7, y + 0.18), (0.0, y + 0.3), (0.7, y + 0.18)],
        0.05,
        0.05,
        LEATHER_HI,
    )
    .flat();
    fx.tool(t);
}

/// A printed note that has got up from its staff, seen from the side: `k` high, leaning by `roll`, its feet together at
/// `at`. A pale line round it, for the page may be dark. With `eyes` it looks: to the right at 1, left at -1.
fn walker(fx: &mut Fx, at: P3, k: f64, roll: f64, faces: f64, eyes: Option<f64>) {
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
    if let Some(look) = eyes {
        for x in [-0.22, 0.2] {
            t.dot((x, -0.05), 0.19, WHITE)
                .flat()
                .dot((x + 0.08 * look * faces, -0.05), 0.1, INK)
                .flat();
        }
    }
    fx.tool(t);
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
    for (a, long) in [(0.85_f64, 1.75), (-0.8, 1.7), (0.05, 2.1)] {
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

/// The ring: its middle, and the angle at which your chair stands in it, which is where you stood.
struct Round {
    mid: P,
    a0: f64,
}

impl Round {
    /// It lies toward the middle of the page from the ball at `c`.
    fn at(s: &Strike, c: P) -> Round {
        let a = angle(c, (0.5 * s.page.0, 0.5 * s.page.1));
        Round {
            mid: polar(c, a, RING),
            a0: a + PI,
        }
    }

    /// The angle of the chair `i`: 0 is yours.
    fn angle(&self, i: usize) -> f64 {
        self.a0 + TAU * i as f64 / CHAIRS as f64
    }

    /// Which way from you the chair `i` stands when they have clapped in on you, its back out.
    fn near(&self, i: usize) -> f64 {
        self.a0 + PI + TAU * (i as f64 - 3.0) / 6.4
    }

    /// Where it stands then: as close as it can, and when they have slid back (`wide` 1) with room for one to come up.
    fn stands(&self, c: P, i: usize, wide: f64) -> P {
        polar(c, self.near(i), lerp(2.15, 3.4, wide))
    }

    /// The angle at which the walker `j` is at the beat `b` (0 is you): round and round, a hop on each half beat, till
    /// the music stops.
    fn trot(&self, j: usize, b: f64, d: f64) -> f64 {
        let u = b.min(STOPS);
        // (they go from beat to beat as in a dance: a step, and a breath)
        let half = (2.0 * u).floor() / 2.0;
        let t = half + 0.5 * eio(seg(u - half, 0.08, 0.5));
        self.a0 + d * (TAU * 0.4 * (t - SAT) + TAU * j as f64 / (CHAIRS + 1) as f64)
    }
}

/// Where in the heap on your head the `j`th of them lies, from your middle, and how it lies there.
const HEAP: [(f64, f64, f64); 6] = [
    (-0.95, -1.25, -0.5),
    (0.95, -1.3, 0.45),
    (0.0, -1.6, 0.15),
    (-0.85, -2.35, 0.7),
    (0.75, -2.45, -0.35),
    (0.0, -3.1, 0.1),
];

/// MUSICAL CHAIRS: you are the first to sit; but the music plays on. When it does stop, they all sit down on you.
fn musical_chairs(fx: &mut Fx, s: &Strike) {
    fx.no_launch();
    let (d, b) = (s.dir(), s.b);
    let you = You::of(s);
    let c = you.c;
    let round = Round::at(s, c);
    let stays = you.ball.is_some() && !you.domed && (b <= 0.0 || !you.pops());
    if b < 0.2 {
        fx.no_ring();
    }
    let lone = !stays && b > 0.0;
    chairs(fx, s, &round, c, lone || you.domed);
    // you, trotting along as the first of them; and you sit
    let sits = s.on(SAT - 0.3, SAT);
    if b < 0.0 {
        let u = eio(s.on(-4.0, -3.55));
        let a = round.trot(0, b, d);
        let hop = bump(2.0 * b - (2.0 * b).floor());
        let on = polar(round.mid, a, TRACK);
        let mut p = along(c, on, u);
        p.1 -= 0.35 * hop * (1.0 - sits);
        p = along(p, c, eio(sits));
        p.1 -= 1.2 * bump(sits);
        let age = s.since(SAT);
        let pose = Pose {
            off: (p.0 - c.0, p.1 - c.1),
            size: lerp(lerp(1.0, WALKER, u), 1.0, sits),
            roll: 10.0 * sin(PI * 2.0 * b) * (1.0 - sits),
            squash: -0.25 * fade(age, 0.25),
            way: PI / 2.0,
            ..Pose::REST
        };
        // so proud; but why are they all still walking?
        if b > SAT {
            let doubts = s.on(-1.2, -1.1);
            let look = (0.9 * sin(TAU * 1.3 * (b + 1.1)) * doubts, 0.5 * (1.0 - doubts));
            let mut eyes = Eyes::to(look, you.lid);
            eyes.open = lerp(0.35, 1.0, doubts);
            eyes.wide = 1.0 + 0.3 * s.on(-0.6, -0.5);
            if b > -0.6 {
                eyes.look = (0.0, 1.0);
            }
            you.pose(fx, b, pose);
            you.eyes(fx, b, &pose, eyes);
        } else {
            you.pose(fx, b, pose);
        }
    } else if stays {
        // at the bottom of the heap
        let out = eo(s.on(3.3, 3.8));
        let pose = flat(0.42 * (1.0 - out) + 0.06 * ring(s.since(CLAPS), 4.0, 0.5));
        you.pose(fx, b, pose);
        if b > 0.45 {
            let look = if b < 1.4 {
                (0.0, 0.9)
            } else {
                (cos(angle(c, round.mid)), 0.2)
            };
            let eyes = Eyes {
                wide: 1.12,
                ..Eyes::to(look, you.lid)
            };
            you.eyes(fx, b, &pose, eyes);
        }
    }
    walkers(fx, s, &round, &you, stays);
    // the clap
    let clap = s.since(CLAPS);
    if stays {
        fx.dust(c, 3.2, seg(clap, 0.0, 0.5), s.seed + 51);
    }
    if lone && !you.domed {
        return;
    }
    creeps(fx, s, &round, c, you.domed);
}

/// The chairs of the ring: they pop up out of the page, they clap in on you, and slide back out, all free.
fn chairs(fx: &mut Fx, s: &Strike, round: &Round, c: P, lone: bool) {
    let b = s.b;
    let goes = ei(s.on(3.95, 4.35));
    for i in (0..CHAIRS).rev() {
        let a = round.angle(i);
        let late = 0.05 * i as f64;
        let k = pop(s.on(-4.3 + late, -4.0 + late)) * (1.0 - goes);
        let home = polar(round.mid, a, RING);
        // round you they stand as close as they can, their backs out: you and yours in the middle
        let near = round.near(i);
        let (mut at, mut out) = (home, a);
        if i > 0 && !lone && b > 0.1 {
            let u = ei(s.on(0.12, CLAPS));
            let wide = eio(s.on(FREE - 0.25, FREE + 0.1));
            at = along(home, round.stands(c, i, wide), u);
            out = turn(a, near, u);
        }
        let jolt = if i == 0 { 0.1 * fade(s.age, 0.3) } else { 0.0 };
        // (a hop on the beat they all sit down)
        let hop = 0.12 * bump(seg(s.since(0.0), 0.0, 0.25));
        ring_chair(fx, at, out, SMALL * k * (1.0 + hop - jolt), LOW - 0.2);
    }
}

/// The others: the balls that stand with you, and printed notes, as many as there are places for in the round. They trot
/// on after you have sat down; they stop; and all of them sit down on you.
fn walkers(fx: &mut Fx, s: &Strike, round: &Round, you: &You, stays: bool) {
    let (d, b, c) = (s.dir(), s.b, you.c);
    let others: Vec<_> = s
        .foes
        .iter()
        .filter(|f| Some(f.ball) != you.ball)
        .take(CHAIRS)
        .collect();
    let n = others.len();
    let hop = bump(2.0 * b - (2.0 * b).floor()) * f64::from(b < STOPS);
    let leaps = s.on(-0.42, 0.0);
    for j in 1..=CHAIRS {
        let a = round.trot(j, b, d);
        let on = polar(round.mid, a, TRACK);
        let (hx, hy, lies) = HEAP[j - 1];
        // (where nobody is left under them they do not lie so high)
        let low = if you.domed {
            -1.2
        } else if stays {
            0.0
        } else {
            0.9
        };
        let heap = (c.0 + d * hx, c.1 + hy + low);
        let seated = s.since(0.0);
        let shakes = 0.12 * ring(s.since(CLAPS), 4.0, 0.6) * (1.0 + hy.abs());
        let mut p = along(on, heap, eio(leaps));
        p.1 -= 0.4 * hop + 1.6 * bump(leaps);
        if let Some(foe) = others.get(j - 1) {
            // a ball: it is thrown off again, back on its own mat
            let u = eio(s.on(-4.0, -3.55));
            let back = s.on(0.18, CLAPS);
            let hit = s.blows.iter().find(|o| o.ball == foe.ball && o.kind == HitKind::Ring);
            if b >= CLAPS && (hit.is_some() || b >= 1.0) {
                continue;
            }
            let p = along(along(foe.at, p, u), foe.at, eio(back));
            fx.pose(
                foe.ball,
                Pose {
                    off: (p.0 - foe.at.0, p.1 - foe.at.1 - 1.6 * bump(back)),
                    size: lerp(lerp(1.0, WALKER, u), 1.0, back),
                    roll: 10.0 * sin(PI * 2.0 * b + j as f64) * f64::from(b < STOPS) + 300.0 * d * back * (1.0 - back),
                    squash: -0.25 * fade(seated, 0.2) * f64::from(b < 0.2),
                    way: PI / 2.0,
                    ..Pose::REST
                },
            );
            continue;
        }
        let k = 0.95 * pop(s.on(-4.2 + 0.05 * j as f64, -3.9 + 0.05 * j as f64)) * (1.0 - ei(s.on(3.9, 4.3)));
        if k < 0.05 {
            continue;
        }
        let ahead = if -sin(a) * d >= 0.0 { 1.0 } else { -1.0 };
        let turns = lerp(0.18 * sin(PI * 2.0 * b + j as f64) * hop, d * lies, leaps);
        if b < 0.0 || stays || you.domed {
            let h = MID + 0.6 + 0.1 * j as f64;
            // (when it is over they climb down)
            let down = eio(s.on(3.4, 3.8)) * (1.0 - 0.3 * j as f64 / 6.0);
            let p = (p.0 + shakes + 1.4 * hx.signum() * down, p.1 + 0.4 * hy.abs() * down);
            walker(fx, up((p.0, p.1 + 0.25), h), k, turns + 0.3 * shakes, ahead, None);
            continue;
        }
        // nobody under them any more: they get up and look for a chair; all find one but the last two
        let spread = eio(s.on(0.3, 0.75));
        let last = j + 2 > CHAIRS;
        let to = if last {
            let side = if j == CHAIRS { 1.0 } else { -1.0 };
            (c.0 + 2.3 * side, c.1 + 0.2)
        } else {
            polar(round.mid, round.angle(j - n), RING)
        };
        let mut p = along(p, to, spread);
        p.1 -= 1.1 * bump(spread);
        let mut roll = turns * (1.0 - spread);
        let mut eyes = None;
        let mut faces = ahead;
        if last && spread > 0.5 {
            // one chair, and two of them: they look at each other. Both jump
            let side = if j == CHAIRS { 1.0 } else { -1.0 };
            faces = -side;
            eyes = Some(-side * s.on(0.9, 1.0));
            let jump = s.on(1.22, 1.5);
            let off_ = eo(s.on(1.5, 1.9));
            let meet = (c.0 + 0.6 * side, c.1 - 0.9);
            p = along(p, meet, ei(jump));
            p.1 -= 1.0 * bump(jump);
            p = along(p, (c.0 + 2.1 * side, c.1 + 0.7), off_);
            p.1 -= 0.8 * bump(off_);
            roll = -0.4 * side * bump(jump) + side * 1.7 * off_;
        }
        walker(fx, up((p.0, p.1 + 0.25), MID + 0.5), k, roll, faces, eyes);
    }
    if !stays && !you.domed && b >= 0.0 {
        let age = s.since(1.5);
        fx.star(up((c.0, c.1 - 1.0), MID + 1.5), 1.5, WHITE, age, s.seed + 55);
        fx.dust(c, 2.2, seg(age, 0.0, 0.5), s.seed + 56);
    }
}

/// Now there are chairs enough: the alto clarinet tiptoes up to one. A potted plant sits down there first.
fn creeps(fx: &mut Fx, s: &Strike, round: &Round, c: P, domed: bool) {
    let d = s.dir();
    // the free chair that stands nearest its side, and clear of the heap
    let side = (c.0 - 3.2 * d, c.1 + 1.0);
    let seats = (1..CHAIRS).map(|i| {
        if domed {
            polar(round.mid, round.angle(i), RING)
        } else {
            round.stands(c, i, 1.0)
        }
    });
    // (nor on somebody who sits there already)
    let taken = |p: P| s.foes.iter().any(|f| f.at != c && dist(f.at, p) < 2.3);
    let far = |p: P| dist(p, side) + if taken(p) { 6.0 } else { 0.0 };
    let seat = seats.min_by(|&p, &q| far(p).total_cmp(&far(q))).unwrap_or(side);
    let comes = s.on(2.0, 2.95);
    let goes = s.on(3.7, 4.35);
    if comes > 0.0 && goes < 1.0 {
        let near = (seat.0 - 2.15 * d, seat.1 + 0.3);
        // three steps on tiptoe, a stop after each
        let step = (3.0 * comes).floor() / 3.0;
        let u = (step + eio(seg(comes - step, 0.0, 0.24)) / 3.0).min(1.0);
        let p = along(along(s.me, near, u), s.me, eio(goes));
        let tall = bump(seg(comes - step, 0.0, 0.24)) * f64::from(comes < 1.0);
        let drop = s.on(3.05, 3.2) * (1.0 - s.on(3.6, 3.7));
        let pose = Pose {
            off: (p.0 - s.me.0, p.1 - s.me.1 - 0.35 * tall - 0.8 * bump(goes)),
            squash: 0.2 * tall - 0.16 * drop,
            way: PI / 2.0,
            ..Pose::REST
        };
        fx.pose(s.who, pose);
        if goes <= 0.0 {
            let sad = s.on(3.2, 3.35);
            let eyes = Eyes {
                open: lerp(1.0, 0.55, sad),
                wide: 1.0 + 0.3 * drop * (1.0 - sad),
                ..Eyes::to((0.9 * d, 0.1 - 0.5 * sad), mix(s.dark, INK, 0.2))
            };
            eyes.draw(fx, up((p.0, p.1 - 0.35 * tall), MID + 0.3), 1.0, 0.0);
        }
    }
    let hops = s.on(2.66, 3.0);
    if hops > 0.0 {
        let from = (seat.0 + 1.6 * d, seat.1 + 2.0);
        let p = along(from, (seat.0, seat.1 - 0.2), eio(hops));
        let age = s.since(3.0);
        let k = 0.95 * pop(seg(hops, 0.0, 0.5)) * (1.0 - ei(s.on(3.95, 4.35)));
        let sways = 0.22 * ring(age, 2.2, 0.8) - 0.2 * bump(hops);
        plant(fx, up((p.0, p.1 - 1.7 * bump(hops)), MID + 0.5), k, sways);
        fx.dust(seat, 1.6, seg(age, 0.0, 0.45), s.seed + 57);
    }
}

/// What stays of MUSICAL CHAIRS: where the chairs stood, four feet each pressed into the paper, a ring of them, and a
/// little earth and a leaf where the plant sat.
fn footprints(fx: &mut Fx, s: &Strike) {
    let k = s.on(3.6, 4.2);
    if k <= 0.0 {
        return;
    }
    let c = You::of(s).c;
    let round = Round::at(s, c);
    for i in 0..CHAIRS {
        let a = round.angle(i);
        let at = polar(round.mid, a, RING);
        let corner = |x: f64, y: f64| off(at, a, 0.8 * x, 0.8 * y);
        let mut pen = fx.paper();
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            pen.disc(corner(x, y), 0.2, hex(0x3a2418), 0.75 * k).disc(
                off(corner(x, y), PI / 4.0, 0.07, 0.0),
                0.13,
                hex(0x7a5a44),
                0.8 * k,
            );
        }
        // (where its back was: a bar, scraped)
        pen.line(
            off(at, a, 1.1, -0.95),
            off(at, a, 1.1, 0.95),
            0.16,
            hex(0x1f6a48),
            0.6 * k,
        );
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
            way.push((p.b + 0.2, (p.at.0 + 1.7 * p.way, p.at.1 + 0.6)));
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
                walker(
                    fx,
                    up(p, LOW + 0.3),
                    1.05 * k * (1.0 - 0.2 * push),
                    lean + sways,
                    d,
                    None,
                );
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
    }
    comes_by(fx, s, &cinema, &way, me, first);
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
    let lid = mix(s.dark, INK, 0.2);
    if looks > 0.0 && !seated && (cinema.freed().is_none() || cinema.turns().1 > first) {
        let blink = 1.0 - bump(s.on(first + 0.85, first + 0.97));
        Eyes {
            open: blink,
            ..Eyes::to((0.0, 0.0), lid)
        }
        .draw(fx, up(me, MID + 0.6), 1.0, 0.0);
    } else if seated && b < 3.9 {
        let sleepy = 1.0 - s.on(cinema.sits() + 0.2, cinema.sits() + 0.45);
        Eyes {
            open: sleepy,
            ..Eyes::to((0.0, 0.0), lid)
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
        let gone = cinema.past.iter().any(|q| q.ball == p.ball && q.popped && b >= q.b);
        if since > 0.12 && !gone && !again {
            let bounce = 0.35 * bump(seg(since, 0.12, 0.32));
            crumbs(
                fx,
                up((p.at.0, p.at.1 - bounce), MID + 0.5),
                1.0,
                0.0,
                1.0 - goes_home(s),
            );
        }
    }
}

/// How far the whole cinema is gone at the end of the turn.
fn goes_home(s: &Strike) -> f64 {
    s.on(4.3, 4.5)
}

/// Popcorn on somebody's head: three flakes on the rim of the ball round `at`.
fn crumbs(fx: &mut Fx, at: P3, r: f64, roll: f64, k: f64) {
    if k < 0.05 {
        return;
    }
    let mut t = Tool::new(Place::facing(at, roll).scaled(r, r));
    for (i, (a, far)) in [(1.95, 0.95), (1.5, 0.92), (1.1, 1.0), (1.62, 1.25)]
        .into_iter()
        .enumerate()
    {
        flake(&mut t, polar((0.0, 0.0), a, far), 0.3 * k, 2.0 * i as f64);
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
