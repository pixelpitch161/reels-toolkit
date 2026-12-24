//! The snake itself, moment by moment: how it lies, where its head is and what its face does. It is worked out once for the whole
//! fight, 60 times a second, because its body comes after its head: [`Actor::play`] goes through the fight with a [`Spine`] in hand,
//! and what it finds is a [`Body`] for every moment.
//!
//! Everything is in the still picture's pixels ([`Still`]); the drawing moves it to where the camera is.

use bf_core::dmath::{self as dm, PI, TAU};
use bf_picture::camera::Cam;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{A, R_BALL as R, to_world};

use super::head::{Head, Jaw, Lips, Pose, View};
use super::show::{Bar, Show, W2, What};
use super::spine::{Ball, N, P2, Spine, V, apart, coiled, go, kicked, lerp, lying, round, seen, waves, way, wrapped};
use super::{Second, ends, fruit, game, gorgon};

/// Moments a second.
const RATE: f64 = 60.0;
/// How long it is with the fewest keys and with all eleven (pixels), and how many those are.
const LONG: (f64, f64) = (222.0, 352.0);
const KEYS: (f64, f64) = (4.0, 11.0);
/// How much of the ball's ring the jaws reach over: the radius of what they hold.
const HELD: f64 = 28.0;
/// Seconds the middle of the body comes after the head: at rest, in a strike.
const LATE: f64 = 0.07;
const QUICK: f64 = 0.045;
/// Nearer than this (px of the middles) a ball behind its own is bitten from the side.
const CLOSE: f64 = 84.0;
/// The strike sets out this many beats before the bite.
const SHOOTS: f64 = 0.22;
/// The beats of a bar.
const LOCKS: f64 = 1.25;
const BITES: f64 = 2.0;
const RUNS: f64 = 2.25;
const CRACKS: f64 = 3.0;
const BACK: f64 = 3.5;

/// The picture while the camera holds still.
#[derive(Clone, Debug)]
pub(super) struct Still {
    cam: Cam,
    /// The middle of the ring, and how far its corners are from it.
    pub mid: P2,
    pub half: P2,
}

/// How big a ball is drawn at `q`: 1 is 21.6 px of glass.
pub(super) fn scale(cam: &Cam, q: W2) -> f64 {
    R * cam.f / cam.depth(&[to_world(q[0], q[1], R)])[0] / 21.6
}

/// Where a place of the ring, `h` units over the floor, is on the picture.
pub(super) fn px(cam: &Cam, q: W2, h: f64) -> P2 {
    cam.wp(&[to_world(q[0], q[1], h)])[0]
}

impl Still {
    pub fn new() -> Still {
        let cam = Cam::new([0.12, 0.25, 0.0], 27.5, 0.0, 58.0, 36.0, Some(288.0), 0.0, 0.1);
        let corner = |a: f64, b: f64| px(&cam, [a * A, b * A], 0.0);
        let (left, right, top, low) = (
            corner(-1.0, 1.0),
            corner(1.0, -1.0),
            corner(-1.0, -1.0),
            corner(1.0, 1.0),
        );
        Still {
            mid: (0.5 * (left.0 + right.0), 0.5 * (top.1 + low.1)),
            half: (0.5 * (right.0 - left.0), 0.5 * (low.1 - top.1)),
            cam,
        }
    }

    pub fn floor(&self, q: W2) -> P2 {
        px(&self.cam, q, 0.0)
    }

    /// Where a place `h` units over the floor is on it.
    pub fn at(&self, q: W2, h: f64) -> P2 {
        px(&self.cam, q, h)
    }

    pub fn ball(&self, q: W2, lift: f64) -> Ball {
        let (at, mid) = (px(&self.cam, q, 0.0), px(&self.cam, q, R + lift));
        Ball {
            x: at.0,
            y: at.1,
            up: at.1 - mid.1,
            s: scale(&self.cam, q),
        }
    }

    /// How far from the middle of the ring a place on the floor is: 1 at the ropes.
    pub fn out(&self, x: f64, y: f64) -> f64 {
        ((x - self.mid.0) / self.half.0).abs() + ((y - self.mid.1) / self.half.1).abs()
    }

    /// The nearest place for a body that is not outside the ropes.
    pub fn inside(&self, v: V) -> V {
        let (x, y) = ((v[0] - self.mid.0) / self.half.0, (v[1] - self.mid.1) / self.half.1);
        // (along the two sides of the ring)
        let (a, b) = ((x + y).clamp(-0.99, 0.99), (y - x).clamp(-0.99, 0.99));
        [
            self.mid.0 + 0.5 * (a - b) * self.half.0,
            self.mid.1 + 0.5 * (a + b) * self.half.1,
            v[2],
        ]
    }
}

/// The face without the direction it looks in.
#[derive(Clone, Copy, Debug)]
pub(super) struct Face {
    pub jaw: Jaw,
    pub lid: u8,
    pub pupil: (i32, i32),
    pub lips: Lips,
    pub brow: bool,
    pub tongue: bool,
    pub terror: bool,
}

/// As it looks when nothing is the matter.
pub(super) const CALM: Face = Face {
    jaw: Jaw::Shut,
    lid: 1,
    pupil: (0, 0),
    lips: Lips::Line,
    brow: false,
    tongue: false,
    terror: false,
};

/// How it is drawn at one moment.
#[derive(Clone, Debug)]
pub(super) struct Body {
    pub p: [V; N],
    pub pose: Pose,
    pub face: Face,
    /// How many keys it has.
    pub keys: usize,
    /// How far the hump is on its way from the ball (0) to the head (1).
    pub hump: Option<f64>,
    /// How far the swallowed cup is on its way from the head (0) to the ball (1).
    pub cup: Option<f64>,
    /// The keys that have just clapped shut, and those that stand open, from the ball on: one bit each.
    pub lit: u32,
    pub open: u32,
    /// It lies on its back.
    pub belly: bool,
    /// Its head is squashed flat.
    pub flat: bool,
    /// It has the enemy in its jaws.
    pub holds: bool,
    /// The snake is not to be seen like this now: the board has its own, or it is behind the ropes.
    pub hidden: bool,
    /// It is not in the ring: no floor under it.
    pub aloft: bool,
}

/// Where the snake has to be, and how it gets there.
pub(super) struct Goal {
    pub path: Vec<V>,
    pub pose: Pose,
    pub face: Face,
    /// Seconds the middle comes later, and the head.
    pub late: f64,
    pub head: f64,
}

/// What there is at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Scene<'a> {
    pub still: &'a Still,
    pub show: &'a Show,
    pub t: f64,
    /// The fight's clock, which goes on after the K.O.
    pub clock: f64,
    pub me: Ball,
    pub foe: Ball,
    /// How long it is now.
    pub long: f64,
}

/// The snake at work.
pub(super) struct Actor {
    pub body: Body,
    pub spine: Spine,
    /// Where the joint is from the middle of its ball when it only looks about, on its way from one place to another.
    off: P2,
    /// Up on the ball's left to look right (1), or the other way round (-1), and since when.
    pub turn: f64,
    turned: f64,
    long: f64,
}

/// Which way a pose looks across the picture.
fn across(pose: Pose) -> f64 {
    if pose.mirror { -1.0 } else { 1.0 }
}

/// The pupils towards `to`.
pub(super) fn glance(to: P2) -> (i32, i32) {
    ((to.0 * 2.0).round() as i32, (to.1 * 1.6).round() as i32)
}

/// The key claps shut `u` of the way from the first to the last at this time after the hump has set out (0 to 1): each a little
/// sooner after the one before.
fn claps(u: f64) -> f64 {
    dm::pow(u, 2.0 / 3.0)
}

impl Actor {
    pub fn new(s: &Scene<'_>) -> Actor {
        let turn = if s.foe.x >= s.me.x { 1.0 } else { -1.0 };
        let pose = Pose::facing(if turn > 0.0 { 0.0 } else { PI });
        let off = (20.0 * turn, -50.0);
        let joint = s.me.over(off.0, off.1);
        let path = coiled(&s.me, joint, pose.neck(), s.long, turn);
        let spine = Spine::new(&path);
        Actor {
            body: Body {
                p: spine.p,
                pose,
                face: CALM,
                keys: 4,
                hump: None,
                cup: None,
                lit: 0,
                open: 0,
                belly: false,
                flat: false,
                holds: false,
                hidden: false,
                aloft: false,
            },
            spine,
            off,
            turn,
            turned: -9.0,
            long: s.long,
        }
    }

    // ------------------------------------------------------------------------------------------------ its shapes

    /// Where the joint is, from the middle of the ball, when it is coiled and looks about in the pose `pose`.
    fn perch(&self, s: &Scene<'_>, pose: Pose) -> P2 {
        let x = across(pose);
        let far = (apart(s.me.mid(), s.foe.mid()) - 125.0).clamp(0.0, 80.0) * 0.3;
        let (a, b) = match pose.view {
            View::Side => (x * (18.0 + far), -50.0),
            View::Toward => (x * (10.0 + 0.6 * far), -62.0),
            View::Front => (self.turn * 4.0, -84.0),
            View::Away => (-x * 24.0, -40.0),
            View::Back => (-self.turn * 46.0, -20.0),
        };
        (a * s.me.s, b * s.me.s)
    }

    /// Coiled round its ball, the head up and looking in the direction `angle`, `back` px further away from there.
    pub fn coils(&mut self, s: &Scene<'_>, pose: Pose, back: P2, face: Face) -> Goal {
        if !matches!(pose.view, View::Front | View::Back) && across(pose) != self.turn && s.t > self.turned + 0.5 {
            self.turn = across(pose);
            self.turned = s.t;
        }
        let to = self.perch(s, pose);
        let u = 1.0 - dm::exp(-1.0 / (RATE * 0.06));
        self.off = lerp(self.off, to, u);
        let breath = 1.6 * dm::sin(TAU * s.t / (4.0 * s.show.beat));
        let j = s.me.over(self.off.0 + back.0, self.off.1 + back.1 + breath);
        Goal {
            path: coiled(&s.me, j, pose.neck(), s.long, self.turn),
            pose,
            face,
            late: LATE,
            head: 0.035,
        }
    }

    /// The pose that looks from where the head is to `at`.
    fn eyes(&self, at: P2) -> Pose {
        let j = seen(self.spine.joint());
        self.body.pose.kept(dm::atan2(at.1 - j.1, at.0 - j.0))
    }

    /// Its face when nothing happens: it blinks, its tongue flicks.
    pub fn idle(&self, s: &Scene<'_>) -> Face {
        let (blink, lick) = (s.t.rem_euclid(3.1), (s.t + 0.7).rem_euclid(1.7));
        Face {
            lid: if blink < 0.1 { 3 } else { 1 },
            tongue: lick < 0.12 || (0.2..0.34).contains(&lick),
            ..CALM
        }
    }

    pub fn rests(&mut self, s: &Scene<'_>) -> Goal {
        let mut face = self.idle(s);
        let (since, hard) = s.show.hurt(s.t);
        let mut back = (0.0, 0.0);
        if since < 0.35 && hard > 8.0 {
            // that hurt
            let (from, _) = way(s.foe.mid(), s.me.mid());
            let much = (1.0 - since / 0.35) * (hard / 6.0).min(12.0);
            back = (from.0 * much, from.1 * much);
            face.lid = if hard > 40.0 { 0 } else { 2 };
            face.terror = hard > 40.0;
            face.tongue = false;
        }
        let pose = self.eyes(s.foe.mid());
        self.coils(s, pose, back, face)
    }

    // ------------------------------------------------------------------------------------------------ WHIPLASH

    fn whips(&mut self, s: &Scene<'_>, b: &Bar) -> Goal {
        let x = (s.t - b.t0) / s.show.beat;
        let shoots = BITES - SHOOTS;
        if x < shoots || b.lock.is_none() {
            return self.waits(s, b, x);
        }
        let Some((aim, ending)) = b.lock else {
            return self.rests(s);
        };
        let hit = b.bite.is_some_and(|q| q.0);
        // whom it goes for
        let aim = s.still.ball(aim, 0.0);
        let target = if hit || x < BITES && ending != 2 { s.foe } else { aim };
        if let Some(c) = b
            .cracks
            .last()
            .filter(|c| s.t >= c.t && !(c.how == 3 && s.show.told(s.t).foe == 1))
        {
            return self.cracked(s, b, x, c.t, c.way);
        }
        if x >= BITES && !hit {
            return self.misses(s, b, x, &aim);
        }
        self.strikes(s, b, x, &target, ending == 1)
    }

    /// Before the strike: it slides to its place, coils, rattles, draws back.
    fn waits(&mut self, s: &Scene<'_>, b: &Bar, x: f64) -> Goal {
        let beat = s.show.beat;
        let (from, to) = (s.still.floor(b.from), s.still.floor(b.to));
        let (dir, far) = way(from, to);
        let mut face = self.idle(s);
        if x < 0.72 && far > 14.0 && b.x0 < 0.9 {
            // the ball is towed after it
            let look = lerp(dir, way(s.me.mid(), s.foe.mid()).0, 0.35);
            let pose = self.body.pose.kept(dm::atan2(look.1, look.0));
            let lead = (12.0 + 0.3 * far.min(70.0)) * go(x, b.x0, b.x0 + 0.25) * (1.0 - go(x, 0.55, 0.72));
            // a look at the stretch of rope it means to hit
            let rope = s.still.floor(b.rope);
            let (to, _) = way(seen(self.spine.joint()), (rope.0, rope.1 - 20.0));
            if (0.1..0.6).contains(&x) {
                face.pupil = glance(to);
            }
            face.tongue = false;
            let mut g = self.coils(s, pose, (dir.0 * lead, dir.1 * lead * 0.8 + 0.4 * lead), face);
            g.late = 0.12;
            return g;
        }
        let mut pose = self.eyes(s.foe.mid());
        let away = way(s.foe.mid(), s.me.mid()).0;
        let mut back = 16.0 * go(x, LOCKS, BITES - 0.4);
        let mut dip = 0.0;
        if x >= LOCKS {
            // its pupils stop
            face.lid = 1;
            face.tongue = false;
            face.brow = true;
            face.jaw = if x > BITES - 0.36 { Jaw::Open } else { Jaw::Shut };
        }
        match b.quirk {
            1 if (0.75..1.7).contains(&x) => {
                // it only seems to yawn
                face = Face {
                    jaw: Jaw::Gaping,
                    lid: 3,
                    ..CALM
                };
                back *= 0.4;
            }
            2 => {
                // it does not even look
                pose = Pose::AT_US;
                face = Face {
                    lid: 2,
                    pupil: (0, 0),
                    lips: Lips::Smile,
                    ..CALM
                };
                back = 0.0;
            }
            3 if (0.8..1.75).contains(&x) => face.tongue = (x * 8.0) as i64 % 2 == 0 || x > 1.3,
            4 if x < 1.0 => {
                // it sulks: it does not look at anybody
                pose = Pose::facing(dm::atan2(away.1, away.0));
                face.lid = 2;
                face.tongue = false;
            }
            5 if x < 1.05 => {
                dip = 26.0 * go(x, 0.15, 0.45) * (1.0 - go(x, 0.7, 1.0));
                face.lid = if dip > 6.0 { 3 } else { 1 };
                face.tongue = false;
            }
            _ => {}
        }
        // the rattle shakes it all a little
        let shiver = if rattles(b, x) { 1.4 * dm::sin(s.t * 120.0) } else { 0.0 };
        let mut g = self.coils(s, pose, (away.0 * back + shiver, away.1 * back + dip), face);
        if x < 1.0 {
            g.late = LATE.min(0.4 * beat);
        }
        g
    }

    /// The pose it bites the ball `at` in.
    fn bites(&self, s: &Scene<'_>, at: &Ball) -> Pose {
        let (to, far) = way(s.me.mid(), at.mid());
        let pose = self.body.pose.kept(dm::atan2(to.1, to.0));
        if at.y < s.me.y && far < CLOSE * s.me.s && matches!(pose.view, View::Away | View::Back) {
            // (from the side as well, or its own ball would hide its head)
            Pose {
                view: View::Side,
                mirror: self.turn < 0.0,
                ..pose
            }
        } else if pose.view == View::Front {
            // (from the side its neck is on, or it would hang over its own ball)
            Pose {
                view: View::Toward,
                mirror: self.turn < 0.0,
                ..pose
            }
        } else {
            pose
        }
    }

    /// Where the joint is when the jaws hold the ball `at`.
    pub fn jaws(pose: Pose, jaw: Jaw, at: &Ball) -> V {
        let (mid, g) = (at.mid(), pose.grip(jaw, HELD * at.s));
        let row = at.y + 1.0;
        [mid.0 - f64::from(g.0), row, row - (mid.1 - f64::from(g.1))]
    }

    /// The head shoots out, and has it.
    fn strikes(&mut self, s: &Scene<'_>, b: &Bar, x: f64, at: &Ball, round_it: bool) -> Goal {
        let held = s.show.told(s.t).foe == 1;
        let pose = if x < BITES + 0.02 {
            self.bites(s, at)
        } else {
            self.body.pose
        };
        let jaw = if x < BITES { Jaw::Gaping } else { Jaw::Open };
        let bite = Actor::jaws(pose, Jaw::Open, at);
        let face = Face {
            jaw,
            lid: if x < RUNS { 0 } else { 1 },
            brow: true,
            ..CALM
        };
        if x < BITES {
            let u = ((x - BITES + SHOOTS) / SHOOTS).clamp(0.0, 1.0);
            let from = seen(self.spine.joint());
            // (what is left of the way, more and more of it)
            let part = (0.08 + u * u * u).min(1.0);
            let to = lerp(from, seen(bite), part);
            let row = s.me.y + (bite[1] - s.me.y) * u;
            let j = [to.0, row, row - to.1];
            return Goal {
                path: self.reaches(s, b, j, pose),
                pose,
                face,
                late: QUICK,
                head: 0.0,
            };
        }
        if !held && x > BITES + 0.2 {
            // it bit something it cannot hold: the head comes back a little, and lashes out again for the crack
            let u = go(x, BITES + 0.2, BITES + 0.6) * (1.0 - go(x, CRACKS - 0.15, CRACKS));
            let home = s.me.over(self.perch(s, pose).0, self.perch(s, pose).1);
            let j = lerp(seen(bite), seen(home), 0.7 * u);
            let row = bite[1] + (home[1] - bite[1]) * u;
            return Goal {
                path: self.reaches(s, b, [j.0, row, row - j.1], pose),
                pose,
                face,
                late: QUICK,
                head: 0.02,
            };
        }
        let path = if round_it && x > BITES + 0.1 {
            wrapped(&s.me, at, bite, pose.neck(), self.turn)
        } else {
            self.reaches(s, b, bite, pose)
        };
        Goal {
            path,
            pose,
            face,
            late: QUICK,
            head: 0.0,
        }
    }

    /// From the ball to the joint `j`: out of its coil, or stretched if that is too far for it; the hump throws the body to the
    /// side as it runs along it.
    fn reaches(&self, s: &Scene<'_>, b: &Bar, j: V, pose: Pose) -> Vec<V> {
        let mut p = self.out(s, j, pose.neck());
        let x = (s.t - b.t0) / s.show.beat;
        if (RUNS..CRACKS).contains(&x) && b.bite.is_some_and(|q| q.0) {
            let u = dm::pow((x - RUNS) / (CRACKS - RUNS), 1.5);
            let much = 15.0 * go(u, 0.0, 0.1) * (1.0 - go(u, 0.8, 1.0));
            kicked(&mut p, u, self.turn * much);
        }
        p
    }

    /// Its body when its head is out there at `j`.
    fn out(&self, s: &Scene<'_>, j: V, neck: P2) -> Vec<V> {
        if apart(s.me.mid(), seen(j)) > 0.62 * s.long {
            waves(&s.me, j, neck, s.long, 1.0, 0.0, self.turn)
        } else {
            coiled(&s.me, j, neck, s.long, self.turn)
        }
    }

    /// The whip has cracked: the head goes on a little the way it threw, then home, and it has done nothing at all.
    fn cracked(&mut self, s: &Scene<'_>, b: &Bar, x: f64, t: f64, thrown: W2) -> Goal {
        let v = (s.t - t) / s.show.beat;
        let ((a, o), _) = way(s.still.floor([0.0, 0.0]), s.still.floor(thrown));
        if v < 0.24 {
            let pose = self.body.pose.kept(dm::atan2(o, a));
            let from = self.spine.joint();
            let push = 7.5 * (1.0 - v / 0.24);
            let j = s.still.inside([from[0] + a * push, from[1] + 0.8 * o * push, from[2]]);
            return Goal {
                path: self.reaches(s, b, j, pose),
                pose,
                face: Face {
                    jaw: Jaw::Gaping,
                    lid: 0,
                    ..CALM
                },
                late: QUICK,
                head: 0.0,
            };
        }
        if v < 0.62 {
            // home
            let pose = self.eyes(s.foe.mid());
            let mut g = self.coils(s, pose, (0.0, 0.0), CALM);
            g.head = 0.05;
            return g;
        }
        // a look at us; and away
        let u = v - 0.62;
        let face = Face {
            lid: if u < 0.08 { 3 } else { 2 },
            pupil: if x > 3.88 { (0, -1) } else { (0, 1) },
            lips: if x > 3.88 { Lips::Whistle } else { Lips::Line },
            ..CALM
        };
        self.coils(s, Pose::AT_US, (0.0, 0.0), face)
    }

    /// Nothing there.
    fn misses(&mut self, s: &Scene<'_>, b: &Bar, x: f64, aim: &Ball) -> Goal {
        let v = x - BITES;
        let snap = Face {
            jaw: if v < 0.08 { Jaw::Open } else { Jaw::Shut },
            lid: 0,
            ..CALM
        };
        let Some((end, ropes, _)) = b.miss else {
            // too far: the jaws snap at the air
            if v < 0.35 {
                let pose = self.body.pose;
                return Goal {
                    path: self.reaches(s, b, Actor::jaws(pose, Jaw::Open, aim), pose),
                    pose,
                    face: snap,
                    late: QUICK,
                    head: 0.0,
                };
            }
            let pose = self.eyes(s.foe.mid());
            let face = Face {
                lid: if (0.9..1.1).contains(&v) { 3 } else { 0 },
                ..CALM
            };
            return self.coils(s, pose, (0.0, 0.0), face);
        };
        let at = s.still.floor(end);
        let (to, _) = way(s.me.mid(), (at.0, at.1 - 16.0));
        let pose = self.body.pose;
        if v < 1.0 || !ropes && v < 1.4 {
            // it flies on: into the ropes, or onto its nose
            let u = (v / 0.2).clamp(0.0, 1.0);
            let from = self.spine.joint();
            let stop = if ropes { [at.0, at.1, 22.0] } else { [at.0, at.1, 8.0] };
            let part = if u >= 1.0 { 1.0 } else { 0.35 + 0.4 * u };
            let j = [0, 1, 2].map(|i| from[i] + (stop[i] - from[i]) * part);
            let flat = ropes && u >= 0.8;
            let neck = if flat { (-to.0, -to.1) } else { pose.neck() };
            return Goal {
                path: self.out(s, j, neck),
                pose,
                face: Face {
                    lid: 0,
                    terror: true,
                    jaw: if flat { Jaw::Shut } else { Jaw::Gaping },
                    ..CALM
                },
                late: QUICK,
                head: 0.0,
            };
        }
        if !ropes {
            // it lies there a moment, and pulls itself back
            let pose = self.eyes(s.foe.mid());
            let mut g = self.coils(s, pose, (0.0, 0.0), Face { lid: 2, ..CALM });
            g.head = 0.09;
            return g;
        }
        // fired back, the other way round
        let back = b.back.map_or(*aim, |q| s.still.ball(q.1, 0.0));
        let landed = b.back.is_some_and(|q| q.2);
        let target = if landed { s.foe } else { back };
        let u = ((x - CRACKS) / (BACK - CRACKS)).clamp(0.0, 1.0);
        if x < BACK + 0.14 {
            let (home, _) = way(at, target.mid());
            let pose = self.body.pose.kept(dm::atan2(home.1, home.0));
            let bite = Actor::jaws(pose, Jaw::Open, &target);
            let from = [at.0, at.1, 20.0];
            let w = u * u;
            let j = [0, 1, 2].map(|i| from[i] + (bite[i] - from[i]) * w);
            let nape = pose.neck();
            let path = round(&[
                s.me.over(to.0 * 26.0, to.1 * 26.0),
                [
                    0.55 * s.me.x + 0.45 * at.0 - 34.0 * self.turn * to.1,
                    0.55 * s.me.y + 0.45 * at.1 + 26.0 * self.turn * to.0,
                    0.0,
                ],
                [
                    j[0] + nape.0 * 58.0 - 16.0 * self.turn * to.1,
                    j[1] + 6.0 + 14.0 * self.turn * to.0,
                    j[2] - nape.1 * 58.0,
                ],
                [j[0] + nape.0 * 26.0, j[1], j[2] - nape.1 * 26.0],
                [j[0] + nape.0 * 10.0, j[1], j[2] - nape.1 * 10.0],
                j,
            ]);
            return Goal {
                path,
                pose,
                face: Face {
                    jaw: if x < BACK { Jaw::Gaping } else { Jaw::Open },
                    lid: 0,
                    brow: true,
                    ..CALM
                },
                late: QUICK,
                head: 0.0,
            };
        }
        let pose = self.eyes(s.foe.mid());
        let face = Face { lid: 2, ..CALM };
        let mut g = self.coils(s, pose, (0.0, 0.0), face);
        g.head = 0.05;
        g
    }

    // ------------------------------------------------------------------------------------------------ the rest

    /// On its back.
    pub fn flops(&mut self, s: &Scene<'_>, lid: u8, side: f64) -> Goal {
        let head = Head::dead(lid);
        let pose = Pose {
            mirror: side < 0.0,
            ..head.pose
        };
        Goal {
            path: lying(&s.me, s.long, side),
            pose,
            face: Face {
                jaw: head.jaw,
                lid,
                pupil: (0, 0),
                lips: head.lips,
                brow: false,
                tongue: true,
                terror: false,
            },
            late: 0.05,
            head: 0.05,
        }
    }

    /// To which side of its ball there is room to lie.
    pub fn room(s: &Scene<'_>) -> f64 {
        let free = |side: f64| {
            let (x, y) = (s.me.x + side * 80.0, s.me.y + 14.0);
            1.0 - s.still.out(x, y) + 0.006 * (apart((x, y), (s.foe.x, s.foe.y)) - 90.0).min(0.0)
        };
        if free(1.0) >= free(-1.0) { 1.0 } else { -1.0 }
    }

    fn plays_dead(&mut self, s: &Scene<'_>, q: &[f64; 3], since: f64) -> Goal {
        if s.t >= q[2] {
            let face = Face {
                lid: if s.t < q[2] + 0.5 * s.show.beat { 0 } else { 2 },
                ..CALM
            };
            let pose = self.eyes(s.foe.mid());
            return self.coils(s, pose, (0.0, 0.0), face);
        }
        if s.t - since < 1.5 / RATE {
            self.turned = s.t;
            self.turn = Actor::room(s);
        }
        let lid = if s.t >= q[1] { 0 } else { 3 };
        self.body.belly = true;
        self.flops(s, lid, self.turn)
    }

    /// Somebody else has its ball: it is dragged along.
    fn dragged(&mut self, s: &Scene<'_>) {
        self.spine.dragged(&s.me, s.long, 1.0 / RATE);
        let (a, b) = (seen(self.spine.p[N - 4]), seen(self.spine.joint()));
        let to = way(a, b).0;
        self.body.pose = self.body.pose.kept(dm::atan2(to.1, to.0));
        self.body.face = Face {
            lid: 0,
            terror: true,
            ..CALM
        };
        self.off = (b.0 - s.me.mid().0, b.1 - s.me.mid().1);
    }

    /// The next moment.
    pub fn step(&mut self, p: &PictureCtx, k: usize, s: &mut Scene<'_>) {
        let told = s.show.told(s.t);
        let grown = LONG.0 + (LONG.1 - LONG.0) * ((told.keys as f64 - KEYS.0) / (KEYS.1 - KEYS.0)).clamp(0.0, 1.0);
        self.long += (grown - self.long) * (1.0 - dm::exp(-1.0 / (RATE * 0.15)));
        s.long = self.long;
        let b = &mut self.body;
        b.keys = told.keys.clamp(0, 11) as usize;
        (b.hump, b.cup, b.lit, b.open) = (None, None, 0, 0);
        (b.belly, b.flat, b.holds, b.hidden) = (false, false, told.foe == 1, false);
        b.aloft = false;
        // out of the old skin: it shoots out of its mouth
        if s.show.skins.iter().any(|q| (0.0..1.0 / RATE).contains(&(s.t - q.t))) {
            let mouth = self.spine.joint();
            self.spine.p = [mouth; N];
        }
        let show = s.show;
        let (what, since) = show.what(s.t);
        let goal = if let Some(i) = gorgon::holds(show, s.clock) {
            // (that goes on after the K.O. it was)
            s.t = s.clock;
            gorgon::goal(self, s, &show.hairs[i])
        } else if s.t >= p.t_hs {
            ends::goal(self, p, k, s)
        } else {
            match what {
                What::Held => {
                    self.dragged(s);
                    None
                }
                What::Whips(i) => {
                    let bar = &show.bars[i];
                    let x = (s.t - bar.t0) / show.beat;
                    if x < 4.0 {
                        self.keyed(bar, x);
                        self.body.flat = bar.miss.is_some_and(|m| m.1) && (BITES + 0.17..CRACKS).contains(&x);
                        Some(self.whips(s, bar))
                    } else {
                        Some(self.rests(s))
                    }
                }
                What::PlaysDead(i) => Some(self.plays_dead(s, &show.deads[i], since)),
                What::Fruit(i) => fruit::goal(self, s, &show.apples[i]),
                What::Game(i) => game::goal(self, s, &show.games[i]),
                What::Hair(i) => gorgon::goal(self, s, &show.hairs[i]),
                What::Rests => Some(self.rests(s)),
            }
        };
        if let Some(g) = goal {
            self.spine.follow(&g.path, 1.0 / RATE, g.late, g.head);
            self.body.pose = g.pose;
            self.body.face = g.face;
        }
        for (i, q) in self.spine.p.iter_mut().enumerate() {
            if i > 1 && q[2] < 14.0 && !self.body.flat && !self.body.aloft {
                *q = s.still.inside(*q);
            }
        }
        self.body.p = self.spine.p;
    }

    /// The keys that clap shut one after the other as the hump passes them.
    fn keyed(&mut self, b: &Bar, x: f64) {
        let Some((true, keys)) = b.bite else { return };
        if !(RUNS..CRACKS + 0.4).contains(&x) {
            return;
        }
        let v = (x - RUNS) / (CRACKS - RUNS);
        let n = keys.max(1);
        for i in 1..=n {
            let since = v - claps(i as f64 / n as f64);
            if (0.0..0.4).contains(&since) {
                self.body.lit |= 1 << (i - 1);
            }
        }
        self.body.hump = (v < 1.0).then(|| dm::pow(v, 1.5));
    }
}

/// Whether the ball rattles on beat `x` of the bar.
pub(super) fn rattles(b: &Bar, x: f64) -> bool {
    let stops = if b.quirk == 6 { 1.5 } else { 1.85 };
    (1.0..stops).contains(&x)
}

/// The whole of it.
#[derive(Clone, Debug)]
pub(super) struct Play {
    t0: f64,
    bodies: Vec<Body>,
}

impl Play {
    /// Goes through the fight, and what comes after it.
    pub fn new(p: &PictureCtx, k: usize, still: &Still, show: &Show) -> Play {
        let g = &p.show.grid;
        let t0 = g.t_fight;
        let n = ((g.t_rev + 6.0 - t0) * RATE).ceil().max(1.0) as usize;
        let mut bodies = Vec::with_capacity(n);
        let mut actor: Option<Actor> = None;
        for i in 0..n {
            let t = t0 + i as f64 / RATE;
            // (the picture holds its breath at the K.O.)
            let at = if t < p.t_hs { t.min(p.t_ko) } else { t };
            let told = show.told(at);
            let clock = Second::clock(p, t);
            let real = still.ball(ends::ball(p, still, k, k, at), 0.0);
            let mut s = Scene {
                still,
                show,
                t: at,
                clock,
                me: gorgon::place(still, show, clock, real.mid()).map_or(real, |(mid, _)| Ball {
                    x: mid.0,
                    y: mid.1 + real.up,
                    ..real
                }),
                foe: still.ball(ends::ball(p, still, k, 1 - k, at), told.foe_z),
                long: LONG.0,
            };
            let a = actor.get_or_insert_with(|| Actor::new(&s));
            if t < p.t_ko || t >= p.t_hs {
                a.step(p, k, &mut s);
            }
            bodies.push(a.body.clone());
        }
        Play { t0, bodies }
    }

    /// The snake at `t`.
    pub fn at(&self, t: f64) -> &Body {
        let i = ((t - self.t0) * RATE + 0.01).max(0.0) as usize;
        &self.bodies[i.min(self.bodies.len() - 1)]
    }
}
