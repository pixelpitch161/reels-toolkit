//! How MAGIC BELLS ([`super::bells`]) moves: where each shoe is at any moment, from the first bell until it has fallen to ash,
//! how the two balls ride, leap and tilt, and how hot, dim and bright it all is. In beats from the first bell, worked out from
//! the events alone.

use bf_core::dmath;
use bf_core::event::Event;
use bf_picture::scene::{POST, R_BALL as R};

use super::bells_art::{BELL_MID, HANGS, LONG};
use super::scene::StickAt;
use super::steel::{self, D, P2, U, W2, add, dot, lerp, mul, ramp, rnd, ss, sub, ud};

/// The beats of it: the bells, the first stamp, up on the rope, off it, the kick.
pub(super) const BELL: [f64; 3] = [0.0, 0.5, 1.0];
const FIRST: f64 = 2.0;
pub(super) const EDGE: f64 = 6.0;
pub(super) const FALL: f64 = 7.0;
pub(super) const KICK: f64 = 8.0;
/// Where in its beat a leap leaves the floor (it lands on the next), and how high it goes, in ring units.
pub(super) const LEAVE: f64 = 0.42;
const LEAP: f64 = 0.66;
/// When the enemy begins to slide off the rope.
pub(super) const TIP: f64 = 6.6;

/// A ring unit in a shoe's own pixels ([`size`]): across the screen, down it, and up it, in the middle of the ring.
pub(super) const ACROSS: f64 = 37.6;
const DOWN: f64 = 32.4;
pub(super) const UP: f64 = 20.2;
/// A ball's radius with the ring of its health, in the same pixels.
pub(super) const BALL: f64 = 31.0;
/// How far toward the camera from the ball's middle the shoes stand, so that it rides on them and not in them.
pub(super) const FRONT: f64 = 0.66;
/// The top rope.
pub(super) const ROPE: f64 = 1.18;
/// How far a shoe on the rope presses it down.
const PRESS: f64 = 0.15;

/// How long a print stays after the dance, and how long it takes to wear off, in seconds.
pub(super) const STAYS: f64 = 3.4;
/// How long the shoes lie, and how long one takes to fall to ash.
const LIES: f64 = 1.5;
const ASHES: f64 = 0.75;

/// One shoe's stand from the point they both stand on: how far out to its own side, how high, how far its toe is up.
#[derive(Clone, Copy, Debug)]
pub(super) struct Foot {
    pub out: f64,
    pub up: f64,
    pub toe: f64,
}

const fn foot(out: f64, up: f64, toe: f64) -> Foot {
    Foot { out, up, toe }
}

/// Flat beside the other one; flat alone, under the middle of the ball; kicked out to the side, as it arrives there, a little past it, and held; drawn up before a stamp; left behind in a leap.
const FLAT: Foot = foot(0.05, 0.0, 0.0);
pub(super) const ALONE: Foot = foot(-0.12, 0.0, 0.0);
const SWUNG: Foot = foot(0.6, 0.45, 16.0);
const FLUNG: Foot = foot(0.78, 1.05, 40.0);
const HELD: Foot = foot(0.66, 0.76, 28.0);
const KNEE: Foot = foot(0.7, 0.85, 32.0);
const TRAIL: Foot = foot(0.12, 0.2, -30.0);

fn blend(a: Foot, b: Foot, u: f64) -> Foot {
    let f = |a: f64, b: f64| a + (b - a) * u;
    foot(f(a.out, b.out), f(a.up, b.up), f(a.toe, b.toe))
}

/// Where a shoe is: the ring point under the bottom of its heel, how high, how it is turned ([`Shoe`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    pub q: W2,
    pub y: f64,
    pub toe: f64,
    pub face: f64,
    pub lie: f64,
}

/// A value between those at the times on either side, smoothly.
fn keys(x: f64, k: &[(f64, f64)]) -> f64 {
    let Some(i) = k.iter().rposition(|q| q.0 <= x) else {
        return k.first().map_or(0.0, |q| q.1);
    };
    match k.get(i + 1) {
        Some(b) => k[i].1 + (b.1 - k[i].1) * ss(k[i].0, b.0, x),
        None => k[i].1,
    }
}

/// The way over the floor the dance goes once it has begun.
#[derive(Clone, Copy, Debug)]
pub(super) struct Route {
    pub foe: [W2; 6],
    pub out: W2,
    pub fall: W2,
    /// How much nearer to the camera than usual the shoes come down at each spot ([`rows`]).
    pub rows: [f64; 6],
}

/// How far apart in depth two prints have to be not to run into each other, and how far apart across the screen.
const CLEAR: P2 = (0.56, 1.5);
/// How far a stamp may move for it.
const SHIFTS: [f64; 4] = [0.0, -0.16, -0.32, 0.12];

/// Sets the stamps on the way over `foe` a little nearer or further, so that their prints lie in two rows and never on each
/// other.
pub(super) fn rows(foe: &[W2; 6]) -> [f64; 6] {
    let mut best = (f64::INFINITY, [0.0; 6]);
    for n in 0..256_usize {
        let row: [f64; 6] = std::array::from_fn(|i| {
            if (1..5).contains(&i) {
                SHIFTS[(n >> (2 * (i - 1))) % 4]
            } else {
                0.0
            }
        });
        let mut cost: f64 = row.iter().map(|v| 0.05 * v.abs()).sum();
        for i in 1..5 {
            for j in 1..i {
                let way = sub(foe[i], foe[j]);
                let near = 1.0 - ramp(0.0, CLEAR.1, dot(way, U).abs());
                let miss = (CLEAR.0 - (dot(way, D) + row[i] - row[j]).abs()).max(0.0);
                cost += (0.3 + near) * miss * miss * if near > 0.0 { 1.0 } else { 0.0 };
            }
        }
        if cost < best.0 {
            best = (cost, row);
        }
    }
    best.1
}

/// One MAGIC BELLS.
#[derive(Clone, Debug)]
pub(super) struct Dance {
    pub t0: f64,
    pub beat: f64,
    /// Where the fighter and the enemy stood, and the bells.
    pub me: W2,
    pub foe: W2,
    pub rack: W2,
    pub route: Option<Route>,
    /// The stamps that came: when, and where the enemy was.
    pub stamps: Vec<(f64, W2)>,
    /// When it ended, and whether with the kick (or broken off, or by the K.O.).
    pub end: f64,
    pub kicked: bool,
    pub seed: u64,
}

impl Dance {
    pub fn start(e: &Event, k_o: f64) -> Dance {
        Dance {
            t0: e.f(3),
            beat: e.f(4).max(0.1),
            me: [e.f(5), e.f(6)],
            foe: [e.f(7), e.f(8)],
            rack: [e.f(9), e.f(10)],
            route: None,
            stamps: Vec::new(),
            end: k_o,
            kicked: false,
            seed: (e.f(3) * 1000.0) as u64,
        }
    }

    /// Beats since the first bell.
    pub fn b(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }

    /// The time of beat `b`.
    pub fn at(&self, b: f64) -> f64 {
        self.t0 + b * self.beat
    }

    /// Whether it has hold of the two balls.
    pub fn holds(&self, t: f64) -> bool {
        self.t0 <= t && t < self.end
    }

    /// When nothing of it is left.
    pub fn gone(&self) -> f64 {
        self.end + 2.0 * ASHES + LIES + STAYS + 2.0
    }

    /// Where the enemy is on the floor at beat `b`, as the rules have it.
    pub fn enemy(&self, b: f64) -> W2 {
        let Some(r) = &self.route else {
            return self.foe;
        };
        if b >= EDGE {
            return lerp(r.foe[5], r.fall, ss(TIP, FALL, b));
        }
        let i = (b - 1.0).floor();
        if i < 0.0 {
            return r.foe[0];
        }
        let n = (i as usize).min(4);
        lerp(r.foe[n], r.foe[n + 1], ss(LEAVE, 1.0, b - 1.0 - i))
    }

    /// The point of the top rope they stand on.
    pub fn perch(&self, r: &Route) -> W2 {
        let q = r.foe[5];
        let along = steel::perp(r.out);
        // a little along it, toward the middle of the ball as it is seen
        let much = if dot(r.out, D) > 0.0 { 0.6 } else { 0.35 };
        let shift = -much * dot(r.out, U) / dot(along, U);
        add(
            add(q, mul(r.out, POST - dot(q, r.out))),
            mul(along, shift * (POST - dot(q, r.out))),
        )
    }

    /// How far the top rope is pressed down under them.
    pub fn press(&self, b: f64) -> f64 {
        if b < EDGE {
            return 0.0;
        }
        let bob = |x: f64| dmath::exp(-x * 3.4) * dmath::cos(x * 15.0);
        // it dips as they land, jumps when the enemy goes, and when they go
        if b < 6.75 {
            PRESS * (1.0 + 0.9 * bob(b - EDGE)) * ss(EDGE - 0.02, EDGE + 0.08, b)
        } else if b < 7.28 {
            0.05 - 0.13 * bob(b - 6.75)
        } else {
            0.1 * bob(b - 7.28)
        }
    }

    /// How much nearer than usual the shoes are at beat `b`.
    fn row(&self, b: f64) -> f64 {
        let Some(r) = self.route.as_ref().filter(|_| (1.0..EDGE).contains(&b)) else {
            return 0.0;
        };
        let n = ((b - 1.0) as usize).min(4);
        r.rows[n] + (r.rows[n + 1] - r.rows[n]) * ss(LEAVE, 1.0, b - 1.0 - n as f64)
    }

    /// The point both shoes stand on at beat `b` of the dance: over the ring's floor, and how high.
    pub fn stand(&self, b: f64) -> (W2, f64) {
        let leap = |u: f64| 4.0 * u * (1.0 - u);
        let floor = |b: f64| add(self.enemy(b), mul(D, FRONT + self.row(b)));
        let x = (b - 1.0).rem_euclid(1.0);
        let u = ramp(LEAVE, 1.0, x);
        let Some(r) = self.route.as_ref().filter(|_| b >= EDGE - 1.0) else {
            return (floor(b), LEAP * leap(u));
        };
        let up = ROPE - 0.035;
        if b >= EDGE {
            return (self.perch(r), up - self.press(b));
        }
        let from = add(r.foe[4], mul(D, FRONT + r.rows[4]));
        (
            lerp(from, self.perch(r), ss(0.0, 1.0, u)),
            up * ss(0.0, 0.8, u) + 1.1 * leap(u),
        )
    }

    /// How high the enemy's ball rides when the shoes stand there: right over their insteps, as it is seen.
    pub fn ride(&self, b: f64) -> f64 {
        let (q, y) = self.stand(b);
        let toward = dot(sub(q, self.enemy(b)), D);
        SEAT + y + (FRONT - toward) * slant(q)
    }

    /// Shoe `s` (0 left, 1 right) while it dances with the enemy in it.
    pub fn step(&self, b: f64, s: usize) -> Foot {
        let n = (b - 1.0).floor().clamp(0.0, 5.0) as usize;
        let x = b - 1.0 - n as f64;
        if b >= EDGE {
            return self.teeter(b, s);
        }
        // the foot that stamped last; the one that stamps next
        let (last, next) = (n.checked_sub(1).map(|i| i % 2), n % 2);
        let rest = match last {
            Some(l) if l != s => {
                let u = ss(0.0, 0.16, x);
                blend(blend(SWUNG, FLUNG, u), HELD, ss(0.16, 0.32, x))
            }
            Some(_) => ALONE,
            // just clamped on: they try their toes, one and then the other
            None => foot(FLAT.out, 0.0, 22.0 * bump(0.12 + 0.13 * s as f64, 0.2, x)),
        };
        if x < LEAVE {
            return rest;
        }
        let u = (x - LEAVE) / (1.0 - LEAVE);
        if s == next {
            // drawn up, and down hard on the beat
            let slam = ramp(0.5, 1.0, u);
            blend(blend(rest, KNEE, ss(0.0, 0.5, u)), ALONE, slam * slam)
        } else {
            blend(blend(rest, TRAIL, ss(0.0, 0.4, u)), SWUNG, ss(0.35, 1.0, u))
        }
    }

    /// The feet on the rope: one stands, the other is thrown about for balance; they change once.
    pub fn teeter(&self, b: f64, s: usize) -> Foot {
        let sway = self.sway(b);
        let up = keys(
            b,
            &[
                (6.0, 0.5),
                (6.12, 1.1),
                (6.3, 0.7),
                (6.42, 0.35),
                (6.55, 1.2),
                (6.7, 0.8),
                (6.9, 0.3),
            ],
        );
        let toe = keys(
            b,
            &[
                (6.0, 16.0),
                (6.12, 44.0),
                (6.3, 18.0),
                (6.42, -20.0),
                (6.55, 52.0),
                (6.7, 20.0),
            ],
        );
        let other = foot(0.55, up, toe);
        let stands = foot(ALONE.out, 0.0, sway * if s == 0 { -0.7 } else { 0.7 });
        let swap = ss(6.36, 6.48, b);
        let hop = 0.35 * bump(6.34, 0.16, b);
        let mut q = if s == 0 {
            blend(stands, other, swap)
        } else {
            blend(other, stands, swap)
        };
        q.up += hop;
        q
    }

    /// How far the enemy sways on the rope, in degrees, over it and back.
    pub fn sway(&self, b: f64) -> f64 {
        let outward = self.route.map_or(1.0, |r| dot(r.out, U).signum());
        outward
            * keys(
                b,
                &[
                    (6.0, -8.0),
                    (6.16, 14.0),
                    (6.36, -12.0),
                    (6.52, 18.0),
                    (6.62, 2.0),
                    (6.74, -26.0),
                    (FALL, -76.0),
                ],
            )
    }

    /// Where the empty shoes stand to kick: the ring point of a heel, `back` units off the ball and `down` toward the camera.
    pub fn beside(&self, r: &Route, back: f64, down: f64) -> W2 {
        let side = dot(r.out, U).signum();
        add(r.fall, ud(side * (back + LONG / ACROSS), down))
    }

    /// Shoe `s` before the clamp: down from above onto its bell's beat, then a hop to the other one.
    pub fn arrive(&self, b: f64, s: usize) -> Option<Place> {
        let side = [-1.0, 1.0][s];
        let fall = (b - BELL[s]) * self.beat / DROP + 1.0;
        if fall <= 0.0 {
            return None;
        }
        let shut = ss(CLOSING, 1.0, b);
        let (out, near) = self.waits(s);
        let (out, near) = (out + (FLAT.out - out) * shut, near + (FRONT - near) * shut);
        let y = DROP_FROM * (1.0 - fall * fall).max(0.0) + 0.6 * bump(CLOSING, 0.32, b);
        // the heel first, then the toe slaps; it waits, tapping
        let age = (b - BELL[s]) * self.beat;
        let slap = 20.0 * (1.0 - ramp(0.0, 0.045, age));
        let taps = 20.0 * (bump(BELL[s] + 0.2, 0.16, b) + if s == 0 { bump(0.44, 0.14, b) } else { 0.0 });
        let droop = -16.0 * bump(CLOSING, 0.32, b);
        Some(Place {
            q: add(self.foe, ud(side * out, near)),
            y,
            toe: if age < 0.0 { 20.0 } else { slap + taps + droop },
            face: side,
            lie: 0.0,
        })
    }

    /// Where shoe `s` waits for the clamp, from the enemy: how far to its side, and how far toward the camera. In front of the
    /// fighter's own ball when that stands there.
    pub fn waits(&self, s: usize) -> (f64, f64) {
        let me = sub(self.me, self.foe);
        let (u, d) = (dot(me, U) * [-1.0, 1.0][s], dot(me, D));
        let hidden = (0.1..2.4).contains(&u) && d > -0.5;
        (0.74, if hidden { (d + 1.36).max(FRONT) } else { FRONT })
    }

    /// Shoe `s` from the clamp until the enemy is out of it.
    pub fn danced(&self, b: f64, s: usize) -> Place {
        let side = [-1.0, 1.0][s];
        let (q, y) = self.stand(b);
        let mut st = self.step(b, s);
        // on the rope the ball is not right over them: the foot in the air keeps clear of it
        let aside = dot(sub(self.enemy(b.min(TIP)), q), U) * side;
        st.out += aside.max(0.0) * ramp(0.0, 0.4, st.out) * ss(EDGE - 0.5, EDGE, b);
        Place {
            q: add(q, mul(U, side * st.out)),
            y: y + st.up,
            toe: st.toe,
            face: side,
            lie: 0.0,
        }
    }

    /// Shoe `s` after the enemy has tipped out of it: alone on the rope, down, the kick.
    pub fn alone(&self, r: &Route, b: f64, s: usize) -> Place {
        let side = [-1.0, 1.0][s];
        let (perch, y) = self.stand(b.min(7.3));
        let along = steel::perp(r.out);
        let along = mul(along, side * dot(along, U).signum() * 0.34);
        // thrown up as the weight goes, they come down side by side and turn to look after it
        let from = self.danced(LET_GO, s);
        let u = ss(LET_GO, 6.98, b);
        let way = -dot(r.out, U).signum();
        let turn = ss(7.02 + 0.06 * s as f64, 7.2 + 0.06 * s as f64, b);
        let on_rope = Place {
            q: lerp(from.q, add(perch, along), u),
            y: from.y + (y - from.y) * u + 0.45 * bump(LET_GO, 0.2, b),
            toe: from.toe * (1.0 - u) - 24.0 * bump(7.1 + 0.05 * s as f64, 0.2, b),
            face: side + (way - side) * turn,
            lie: 0.0,
        };
        let v = ramp(DOWN_FROM, DOWN_AT, b);
        if v <= 0.0 {
            return on_rope;
        }
        let (land, kicks) = (
            self.beside(r, 0.8 - 0.1 * dot(r.out, D).signum(), STANDS),
            self.kicker(r) == s,
        );
        let arc = 1.5 * v * (1.0 - v);
        if !kicks {
            return Place {
                q: lerp(on_rope.q, land, v),
                y: on_rope.y * (1.0 - v * v) + arc,
                toe: -22.0 * bump(DOWN_FROM, DOWN_AT - DOWN_FROM, b),
                face: way,
                lie: 0.0,
            };
        }
        let (hit, back) = (self.toe_on(r), self.wound(r));
        if b < SWING {
            let u = ss(0.0, 1.0, ramp(DOWN_FROM, SWING - 0.06, b));
            return Place {
                q: lerp(on_rope.q, back.q, u),
                y: on_rope.y + (back.y - on_rope.y) * u + 1.2 * u * (1.0 - u),
                toe: back.toe * u,
                face: way,
                lie: 0.0,
            };
        }
        let u = ramp(SWING, KICK, b);
        between(&back, &hit, u * u)
    }

    /// Which shoe kicks: the one that is further off.
    pub fn kicker(&self, r: &Route) -> usize {
        usize::from(dot(r.out, U) > 0.0)
    }

    /// The kicking shoe with its toe on the ball, and swung back.
    pub fn toe_on(&self, r: &Route) -> Place {
        let side = dot(r.out, U).signum();
        // the toe on the ball's edge, on the side it kicks from: a little below its middle's height
        let down = 0.05;
        let high = 15.0 / rise(r.fall) + down * slant(r.fall);
        let toe = 6.0;
        let a = f64::to_radians(toe);
        let (dx, dy) = (
            LONG * dmath::cos(a) + 6.0 * dmath::sin(a),
            LONG * dmath::sin(a) - 6.0 * dmath::cos(a),
        );
        Place {
            q: add(r.fall, ud(side * (BALL - 0.5 + dx) / ACROSS, down)),
            y: high - dy / rise(r.fall),
            toe,
            face: -side,
            lie: 0.0,
        }
    }

    pub fn wound(&self, r: &Route) -> Place {
        let h = self.toe_on(r);
        let side = dot(r.out, U).signum();
        Place {
            q: add(h.q, ud(0.5 * side, 0.0)),
            y: h.y + 0.55,
            toe: h.toe - 46.0,
            ..h
        }
    }

    /// Shoe `s` once it is over: after the kick it comes down, waits, and topples; let go of too early it is thrown off.
    pub fn after(&self, t: f64, s: usize) -> Option<Place> {
        let age = t - self.end;
        match self.route.as_ref().filter(|_| self.kicked) {
            Some(r) => Some(self.empty(r, age, s)),
            None => self.dropped(age, s),
        }
    }

    pub fn empty(&self, r: &Route, age: f64, s: usize) -> Place {
        let near = dot(r.out, D).signum();
        let side = -dot(r.out, U).signum();
        if self.kicker(r) == s {
            let hit = self.toe_on(r);
            let past = Place {
                q: add(hit.q, ud(0.2 * side, 0.0)),
                y: hit.y + 0.7,
                toe: hit.toe + 34.0,
                ..hit
            };
            let land = Place {
                q: self.beside(r, 0.8, STANDS - 0.66 * near),
                y: 0.0,
                toe: 0.0,
                ..hit
            };
            let p = between(&between(&hit, &past, ss(0.1, 0.22, age)), &land, ss(0.24, 0.42, age));
            topple(p, age - TOPPLES[0])
        } else {
            let p = Place {
                q: self.beside(r, 0.8 - 0.1 * dot(r.out, D).signum(), STANDS),
                y: 0.0,
                toe: 0.0,
                face: side,
                lie: 0.0,
            };
            topple(p, age - TOPPLES[1])
        }
    }

    /// Shoe `s` thrown off when it is broken off, or left behind by a K.O.: it flies to its own side, turns over once and lies.
    pub fn dropped(&self, age: f64, s: usize) -> Option<Place> {
        const FLIES: f64 = 0.4;
        let from = self.held(self.b(self.end), s)?;
        let side = [-1.0, 1.0][s];
        let far = 0.85 + 0.35 * rnd(self.seed, 40 + s as u64);
        let to = add(from.q, ud(side * far, 0.3 * (rnd(self.seed, 50 + s as u64) - 0.3)));
        let u = ramp(0.0, FLIES, age);
        // back into the ring when it was over the rope
        let lim = POST - 0.35;
        let to = to.map(|v| v.clamp(-lim, lim));
        // it turns about its middle, not its heel
        let turned = (from.toe + (360.0 - from.toe) * u).to_radians();
        let half = LONG / 2.0;
        let (over, under) = (half * (1.0 - dmath::cos(turned)), half * dmath::sin(turned));
        Some(Place {
            q: add(lerp(from.q, to, u * (2.0 - u)), mul(U, from.face * over / ACROSS)),
            y: from.y * (1.0 - u * u) + 5.8 * u * (1.0 - u) - under / UP + 0.22 * bump(FLIES, 0.16, age),
            toe: from.toe + (360.0 - from.toe) * u,
            face: from.face,
            lie: ss(0.6, 1.0, u) - 0.25 * bump(FLIES, 0.16, age),
        })
    }

    /// Shoe `s` at beat `b`, as long as it is on.
    pub fn held(&self, b: f64, s: usize) -> Option<Place> {
        match &self.route {
            Some(r) if b >= LET_GO => Some(self.alone(r, b, s)),
            Some(_) if b >= 1.0 => Some(self.danced(b, s)),
            _ => self.arrive(b, s),
        }
    }

    /// Shoe `s` at `t`.
    pub fn shoe(&self, t: f64, s: usize) -> Option<Place> {
        if t >= self.end {
            self.after(t, s)
        } else {
            self.held(self.b(t), s)
        }
    }

    /// How much of shoe `s` has fallen to ash.
    pub fn ash(&self, t: f64, s: usize) -> f64 {
        let down = if self.kicked { TOPPLES[1] + 0.3 } else { 0.5 };
        ramp(0.0, ASHES, t - self.end - down - LIES - 0.3 * s as f64)
    }

    /// How hot the shoes are: a little more with each stamp, at their hottest on the rope; then they cool.
    pub fn heat(&self, t: f64) -> f64 {
        let b = self.b(t.min(self.end));
        let mut h = 0.12 * ss(1.0, 1.2, b);
        for i in 0..4 {
            h += 0.19 * ss(FIRST + f64::from(i) - 0.02, FIRST + f64::from(i) + 0.14, b);
        }
        h += 0.12 * ss(5.4, EDGE, b);
        h * (1.0 - ss(0.1, 1.9, t - self.end)) * (1.0 - 0.25 * ss(FALL, KICK, b))
    }

    /// The last moments shoe `s` struck something, by `t`: seconds since.
    pub fn struck(&self, t: f64, s: usize) -> Option<f64> {
        let mut hits = vec![self.t0 + BELL[s] * self.beat, self.at(1.0)];
        hits.extend(
            self.stamps
                .iter()
                .enumerate()
                .filter(|(i, _)| i % 2 == s)
                .map(|(_, q)| q.0),
        );
        if self.kicked {
            hits.push(self.at(EDGE));
            hits.push(
                self.end
                    + if self.route.is_some_and(|r| self.kicker(&r) == s) {
                        0.0
                    } else {
                        -0.5 * self.beat
                    },
            );
        }
        hits.into_iter()
            .filter(|&h| h <= t && h <= self.end)
            .max_by(f64::total_cmp)
            .map(|h| t - h)
    }

    /// How bright the floor is.
    pub fn dim(&self, t: f64) -> f64 {
        let b = self.b(t);
        let k = keys(
            b,
            &[
                (-0.4, 1.0),
                (0.0, 0.65),
                (1.2, 0.65),
                (1.8, 0.78),
                (5.3, 0.74),
                (6.0, 0.55),
                (6.8, 0.55),
                (7.2, 0.9),
                (KICK, 1.0),
            ],
        );
        k + (1.0 - k) * ss(0.0, 0.35, t - self.end)
    }

    /// How far the frame of bells is out of the floor.
    pub fn rack_up(&self, t: f64) -> f64 {
        let up = steel::spring(ramp(-0.3, -0.03, t - self.t0), 0.12);
        let from = self.at(1.55).min(self.end + 0.1);
        let down = ss(0.0, 0.28, t - from);
        up * (1.0 - down * down)
    }

    /// How far bell `i` swings, in degrees, and how it shines.
    pub fn bell(&self, t: f64, i: usize) -> (f64, f64) {
        let age = t - self.at(BELL[i]);
        if age < 0.0 || self.at(BELL[i]) > self.end {
            return (0.0, 0.0);
        }
        let swing = 30.0 * dmath::exp(-age / 0.34) * dmath::cos(age * 17.0 + 0.5);
        (swing, 1.0 - ramp(0.03, 0.2, age))
    }

    /// Whether the shoes are out of it, thrown off or a moment after the kick: the balls pass over them.
    pub fn spent(&self, t: f64) -> bool {
        t >= self.end + if self.kicked { 0.2 } else { 0.0 }
    }

    /// Whether the enemy is in the shoes, or they are closing on it.
    pub fn wears(&self, t: f64) -> bool {
        t < self.end && (CLOSING..LET_GO).contains(&self.b(t))
    }

    /// Whether shoe `s` is up in the air beside the enemy's ball while the enemy wears it.
    pub fn tucked(&self, t: f64, s: usize) -> bool {
        let b = self.b(t);
        self.route.is_some() && b >= 1.0 && self.step(b, s).up > 0.3
    }

    /// The enemy's ball in it: how high, and its shape.
    pub fn carried(&self, t: f64) -> (f64, f64, f64) {
        let b = self.b(t);
        if b < 1.0 {
            // it starts at each shoe
            let jolt = bump(0.0, 0.3, b) + bump(0.5, 0.3, b);
            let press = ss(0.9, 1.0, b);
            return (0.2 * jolt + 0.3 * press, 1.0 - 0.05 * jolt, 1.0 + 0.06 * jolt);
        }
        if b >= FALL {
            // flat on the floor, and up a little, and down
            let x = b - FALL;
            let flat = 1.0 - ramp(0.0, 0.22, x);
            let up = 0.5 * bump(0.12, 0.36, x) + 0.12 * bump(0.48, 0.2, x);
            return (up, 1.0 + 0.24 * flat, 1.0 - 0.26 * flat);
        }
        if b >= TIP {
            let u = ramp(TIP, FALL, b);
            return (self.ride(TIP) * (1.0 - u * u * u) + 0.6 * u * (1.0 - u), 0.97, 1.05);
        }
        let x = (b - 1.0).rem_euclid(1.0);
        let (land, air) = (1.0 - ramp(0.0, 0.26, x), ramp(LEAVE, 1.0, x));
        let seat = if b < 2.0 {
            // the clamp shoots it up: 20, 13, 15 px
            keys(x, &[(0.0, -0.4), (0.13, 0.24), (0.27, -0.14), (0.4, 0.0)])
        } else {
            keys(x, &[(0.0, 0.0), (0.09, -0.3), (0.24, 0.12), (0.36, 0.0)])
        };
        let crouch = bump(0.26, 0.24, x);
        let stretch = bump(LEAVE, 0.5, x);
        let lag = -0.12 * stretch + 0.1 * bump(0.72, 0.28, x) * air;
        let hard = if b < 2.0 { 0.0 } else { land * land };
        (
            self.ride(b) + seat - 0.2 * crouch + lag,
            1.0 + 0.15 * hard + 0.07 * crouch - 0.05 * stretch,
            1.0 - 0.15 * hard - 0.08 * crouch + 0.06 * stretch,
        )
    }

    /// The fighter's own ball in it: it leaps along.
    pub fn partner(&self, t: f64) -> (f64, f64, f64) {
        let b = self.b(t);
        if b < 1.0 {
            let hit = BELL.iter().map(|&q| bump(q - 0.14, 0.3, b)).fold(0.0, f64::max);
            return (0.0, 1.0 + 0.04 * hit, 1.0 - 0.05 * hit);
        }
        if b >= EDGE {
            // it holds its breath; as the enemy goes down it takes its bow
            let bow = bump(FALL - 0.06, 0.6, b);
            let land = 1.0 - ramp(EDGE, EDGE + 0.2, b);
            return (0.0, 1.0 + 0.1 * bow + 0.1 * land, 1.0 - 0.13 * bow - 0.1 * land);
        }
        let x = (b - 1.0).rem_euclid(1.0);
        let u = ramp(LEAVE, 1.0, x);
        let land = if b < 2.0 { 0.0 } else { 1.0 - ramp(0.0, 0.2, x) };
        let crouch = bump(0.24, 0.26, x);
        let fly = bump(LEAVE, 0.55, x);
        (
            0.8 * 4.0 * u * (1.0 - u),
            1.0 + 0.1 * land + 0.06 * crouch - 0.05 * fly,
            1.0 - 0.11 * land - 0.08 * crouch + 0.06 * fly,
        )
    }

    /// How far the enemy is tilted, in degrees.
    pub fn tilt(&self, t: f64) -> f64 {
        if t >= self.end {
            // kicked it rolls on until it is upright, let go it rights itself
            let age = t - self.end;
            if self.kicked {
                let from = self.sway(FALL);
                return from + (360.0 * from.signum() - from) * ss(0.0, 0.5, age);
            }
            return self.tilt_on(self.b(self.end)) * (1.0 - ss(0.0, 0.25, age));
        }
        self.tilt_on(self.b(t))
    }

    pub fn tilt_on(&self, b: f64) -> f64 {
        if b < 1.0 || self.route.is_none() {
            return 7.0 * (bump(0.0, 0.3, b) - bump(0.5, 0.3, b));
        }
        if b >= EDGE {
            return self.sway(b);
        }
        let n = (b - 1.0).floor();
        let x = b - 1.0 - n;
        if n < 1.0 {
            return keys(x, &[(0.0, 0.0), (0.14, -9.0), (0.28, 7.0), (0.4, 0.0), (1.0, 6.0)]);
        }
        // away from the foot that stamps, too far, and back
        let way = if n as usize % 2 == 1 { 1.0 } else { -1.0 };
        way * keys(x, &[(0.0, 6.0), (0.12, 16.0), (0.3, 26.0), (0.5, 20.0), (1.0, -6.0)])
    }

    /// 1 when the bells are to the right of the fighter, -1 to its left.
    pub fn side(&self) -> f64 {
        if dot(sub(self.me, self.foe), U) >= 0.0 {
            1.0
        } else {
            -1.0
        }
    }

    /// Where the stick has to point to touch bell `i`, `over` ring units higher: its way and how high its end is.
    pub fn aim(&self, i: usize, over: f64) -> StickAt {
        const LONG: f64 = 1.72;
        let to = sub(self.rack, self.me);
        let u = dot(to, U) - self.side() * HANGS[i] / ACROSS;
        let y = dot(to, D) * DOWN - BELL_MID + 9.0;
        let u = (u / LONG).clamp(-0.95, 0.95);
        let d = -(1.0 - u * u).sqrt();
        StickAt::Points(ud(u, d), (LONG * d * DOWN - y) / UP - 0.92 * R + 0.42 + over)
    }

    /// The hot shoes' light on what is round them: where, and how strong.
    pub fn glows(&self, t: f64) -> Vec<(W2, f64)> {
        let heat = ss(0.15, 1.0, self.heat(t));
        (0..2)
            .filter_map(|s| {
                let q = self.shoe(t, s)?;
                let k = heat * (1.0 - self.ash(t, s)) * (1.0 - 0.22 * q.y).clamp(0.25, 1.0);
                (k > 0.02).then(|| (add(q.q, mul(U, 0.5 * q.face)), k))
            })
            .collect()
    }
}

/// How high the ball rides over shoes on the floor, in ring units.
const SEAT: f64 = 0.96;
/// How a shoe comes down on its bell: from this high, in this many seconds.
const DROP_FROM: f64 = 13.0;
const DROP: f64 = 0.2;
/// When the waiting shoes hop to the enemy, and when it is out of them.
const CLOSING: f64 = 0.68;
const LET_GO: f64 = 6.78;
/// The empty shoes: when they jump down and land, when the kick swings; how far toward the
/// camera from the ball the one stands that does not kick.
const DOWN_FROM: f64 = 7.28;
const DOWN_AT: f64 = 7.5;
const SWING: f64 = 7.84;
const STANDS: f64 = 0.35;
/// When each of them topples (the kicking one first), in seconds after the kick.
const TOPPLES: [f64; 2] = [0.66, 1.08];

/// 0 at `from`, 1 half way through `long`, and 0 again.
pub(super) fn bump(from: f64, long: f64, x: f64) -> f64 {
    let u = ((x - from) / long).clamp(0.0, 1.0);
    4.0 * u * (1.0 - u)
}

fn between(a: &Place, b: &Place, u: f64) -> Place {
    let f = |a: f64, b: f64| a + (b - a) * u;
    Place {
        q: lerp(a.q, b.q, u),
        y: f(a.y, b.y),
        toe: f(a.toe, b.toe),
        face: f(a.face, b.face),
        lie: f(a.lie, b.lie),
    }
}

/// A shoe that has stood long enough: it rocks on its sole, further each time, and goes over at `age` 0.26.
fn topple(p: Place, age: f64) -> Place {
    let rock = keys(age, &[(0.0, 0.0), (0.06, 9.0), (0.14, -7.0), (0.24, 11.0), (0.34, 0.0)]);
    let over = ramp(0.22, 0.38, age);
    Place {
        toe: p.toe + rock,
        lie: over * over - 0.18 * bump(0.38, 0.14, age),
        ..p
    }
}

/// How many of a shoe's pixels a ring unit is up from `q`: fewer near the camera, which looks down at it more steeply.
fn rise(q: W2) -> f64 {
    UP - dot(q, D)
}

/// How high something at `q` has to be to be seen where the floor is a ring unit further up the screen.
fn slant(q: W2) -> f64 {
    (DOWN + 0.6 * dot(q, D)) / rise(q)
}
