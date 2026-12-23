//! The end of MAGIC BELLS ([`super::bells`]), when the enemy has fallen out of the shoes: they hop down off the rope and stride
//! up to it, one after the other. One plants itself, the other swings back as on a leg that is not there, waits, and kicks. The
//! two stand still for four frames, the enemy flat against the toe. Then the shoe swings on up, the other skids, the enemy
//! flies; they click their heels and leap out of the picture, up, where they came from. In beats from the first bell up to the
//! kick, in seconds after it.

use bf_core::dmath;
use bf_picture::scene::POST;

use super::bells_art::LONG;
use super::bells_dance::{ACROSS, BALL, Dance, KICK, LET_GO, Place, Route, between, bump, keys, rise};
use super::steel::{D, P2, U, W2, add, dot, lerp, mul, perp, ramp, ss, sub, to_ud, ud};

/// Which part a shoe has: it kicks, or it stands.
const KICKS: usize = 0;
const STANDS: usize = 1;

/// When each comes down off the rope, and when each takes its stride, the last with a stamp ([`PLANT`]).
const LANDS: [f64; 2] = [7.05, 7.12];
const STRIDES: [(f64, f64); 2] = [(7.09, 7.28), (7.2, PLANT)];
pub(super) const PLANT: f64 = 7.42;
/// When the kicking shoe leaves the floor, when it is all the way back, and when it comes: two frames.
const BACK: f64 = 7.38;
pub(super) const WOUND: f64 = 7.6;
const WHIP: f64 = KICK - 0.16;

/// How much further back the leg creeps as it waits, in degrees.
const CREEP: f64 = 8.0;

/// How long they stand still when it has met the enemy: four frames.
pub(super) const HOLD: f64 = 0.1325;
/// After it: the shoe comes down again and stands; they hop and click their heels, and land; each leaps away.
const COMES_DOWN: [f64; 2] = [0.34, 0.5];
const HOP: [f64; 2] = [0.62, 0.98];
pub(super) const CLICK: f64 = 0.8;
const LEAPS: [f64; 2] = [1.16, 1.23];
/// How long the leap out of the picture takes, and how high it goes.
const OUT_IN: f64 = 0.24;
const OUT_AT: f64 = 14.0;
/// When nothing of them is left.
pub(super) const AWAY: f64 = LEAPS[1] + OUT_IN;

/// How flat the enemy is against the toe, across and up.
const FLAT: P2 = (0.66, 1.16);

/// The leg that is not there, in a shoe's pixels: how long it is from the hip to the cuff, and its way in degrees, 0 straight
/// down and more toward the enemy: at the enemy, and all the way up past it.
const LEG: f64 = 62.0;
const AT_IT: f64 = 16.0;
const FAR_UP: f64 = 92.0;
const FAR_BACK: f64 = -64.0;
/// Where the picture ends close behind it, it draws its knee up instead: how far back (at the least and at the most) and up the
/// heel goes from where it meets the enemy, and how the foot is turned. How far across the ring from its middle the shoe can
/// still be seen.
const DRAWN_BACK: P2 = (8.0, 31.0);
const DRAWN_UP: f64 = 54.0;
const DRAWN_TOE: f64 = -84.0;
const SEEN: f64 = 4.42;
/// The middle of the cuff, and the tip of the toe, on a shoe.
const CUFF: P2 = (6.0, -24.0);
const TOE: P2 = (LONG + 0.5, -9.0);
/// How high over the floor the toe meets the enemy, in the same pixels.
const HIGH: f64 = 15.0;

/// How far toward the camera from the enemy the kick goes, and how far the shoe that stands is from it: across, and down.
const LINE: f64 = 0.05;
const STAND: P2 = (2.36, 0.42);
/// How far they come from, how close to the ropes a heel may be, and how far the standing shoe skids.
const COME: f64 = 0.95;
const ROPES: f64 = 0.2;
const SKID: f64 = 0.52;

/// The kick of one dance.
#[derive(Clone, Copy, Debug)]
pub(super) struct Kick<'a> {
    d: &'a Dance,
    /// Where the enemy lies, and the way it is kicked.
    pub fall: W2,
    pub way: W2,
    /// The side of the enemy they stand on: 1 to the right.
    pub side: f64,
    /// Where each of them stands before the kick, and the way they come.
    spots: [W2; 2],
    come: W2,
    /// How much of its swing is only the knee drawn up, 0 to 1, and how far back that is.
    drawn: f64,
    knee: f64,
}

/// A point of a shoe with its toe `toe` degrees up, from its heel: forward and up, in its pixels.
pub(super) fn turned(p: P2, toe: f64) -> P2 {
    let a = toe.to_radians();
    let (c, s) = (dmath::cos(a), dmath::sin(a));
    (c * p.0 + s * p.1, s * p.0 - c * p.1)
}

/// How far the foot is turned up when its leg stands `leg` degrees forward.
fn foot(leg: f64) -> f64 {
    0.9 * (leg - AT_IT) + 6.0
}

/// The heel of the kicking shoe when its leg stands `leg` degrees forward, in a shoe's pixels from the enemy's place: toward its
/// far side, and up. Its toe meets the enemy at [`AT_IT`].
fn heel(leg: f64) -> P2 {
    let (toe, meets) = (turned(TOE, foot(AT_IT)), turned(CUFF, foot(AT_IT)));
    let (a, b, cuff) = (AT_IT.to_radians(), leg.to_radians(), turned(CUFF, foot(leg)));
    (
        meets.0 - BALL * FLAT.0 - toe.0 + LEG * (dmath::sin(b) - dmath::sin(a)) - cuff.0,
        meets.1 + HIGH - toe.1 + LEG * (dmath::cos(a) - dmath::cos(b)) - cuff.1,
    )
}

impl<'a> Kick<'a> {
    pub fn new(d: &'a Dance, r: &Route) -> Kick<'a> {
        let side = dot(r.out, U).signum();
        // the fighter may watch from right behind them: then they stand further up the screen, clear of its ball
        let [u, down] = to_ud(sub(r.watch, r.fall));
        let crowded = side * u > 0.9 && (0.0..1.9).contains(&down);
        let toward = dot(r.out, D).signum();
        let mut near = if crowded { (down - 1.35).min(STAND.1) } else { STAND.1 };
        if toward > 0.0 {
            near = near.min(0.0);
        }
        // as wide a swing as the picture has room for
        let room = (SEEN - side * dot(r.fall, U)) * ACROSS;
        let (wide, narrow) = (-heel(FAR_BACK - CREEP).0, -heel(AT_IT).0 + DRAWN_BACK.1);
        let drawn = ramp(0.0, wide - narrow, wide - room);
        let ropes = (POST - ROPES - dot(r.fall, r.out)) / dot(r.out, U).abs();
        let stands = add(
            r.fall,
            ud(side * (STAND.0 - 0.5 * drawn).min(ropes - toward * near), near),
        );
        // along the rope, as far as there is room
        let along = perp(r.out);
        let along = mul(along, side * dot(along, U).signum());
        let far = (POST - 0.3 - dot(stands, along)).clamp(0.0, if crowded { 0.35 } else { COME });
        Kick {
            d,
            fall: r.fall,
            way: mul(r.out, -1.0),
            side,
            spots: [add(r.fall, ud(side * (0.25 - heel(AT_IT).0 / ACROSS), LINE)), stands],
            come: mul(along, far),
            drawn,
            knee: (room + heel(AT_IT).0).clamp(DRAWN_BACK.0, DRAWN_BACK.1),
        }
    }

    /// The part of shoe `s`: the one that is further off kicks.
    pub fn part(&self, s: usize) -> usize {
        if s == usize::from(self.side > 0.0) {
            KICKS
        } else {
            STANDS
        }
    }

    /// The beat at which a light runs over shoe `s`: all the way back, or as it plants itself.
    pub fn shines(&self, s: usize) -> f64 {
        [WOUND, PLANT][self.part(s)]
    }

    /// The kicking shoe with its heel at `at` ([`heel`]) and its toe `toe` degrees up.
    fn with(&self, at: P2, toe: f64) -> Place {
        Place {
            q: add(self.fall, ud(-self.side * at.0 / ACROSS, LINE)),
            y: at.1 / rise(self.fall),
            toe,
            face: -self.side,
            lie: 0.0,
        }
    }

    /// The kicking shoe when its leg stands `leg` degrees forward.
    fn on_leg(&self, leg: f64) -> Place {
        self.with(heel(leg), foot(leg))
    }

    /// The kicking shoe swung back, `u` (0 to 1) of the way to the enemy again.
    fn back(&self, far: f64, u: f64) -> Place {
        let (at, wide) = (heel(AT_IT), self.on_leg(far + (AT_IT - far) * u));
        let left = 1.0 - u;
        let drawn = self.with(
            (at.0 - self.knee * left, at.1 + DRAWN_UP * left),
            foot(AT_IT) + (DRAWN_TOE - foot(AT_IT)) * left,
        );
        between(&wide, &drawn, self.drawn)
    }

    /// Shoe `s` at beat `b`, from when the enemy is out of it until the kick.
    pub fn before(&self, b: f64, s: usize) -> Place {
        let part = self.part(s);
        if part == KICKS && b >= BACK {
            return self.swing(b);
        }
        let first = add(self.spots[part], self.come);
        // the rope throws them up; they turn to the enemy on their way down, and land on the heel
        let v = ramp(LET_GO, LANDS[part], b);
        if v < 1.0 {
            let from = self.d.danced(LET_GO, s);
            return Place {
                q: lerp(from.q, first, v),
                y: from.y * (1.0 - v) + 3.4 * v * (1.0 - v),
                toe: from.toe * (1.0 - v) + 26.0 * v,
                face: from.face + (-self.side - from.face) * ss(0.1, 0.6, v),
                lie: 0.0,
            };
        }
        let (go, to) = STRIDES[part];
        let w = ramp(go, to, b);
        let slaps = 1.0 - ramp(LANDS[part], LANDS[part] + 0.06, b);
        // up on the heel through the stride, and down with a slap
        let tips = if w < 1.0 {
            40.0 * ss(0.0, 0.5, w)
        } else {
            40.0 * (1.0 - ramp(to, to + 0.08, b))
        };
        let rolls = if part == STANDS {
            -14.0 * ramp(WHIP, KICK, b)
        } else {
            0.0
        };
        Place {
            q: lerp(first, self.spots[part], w * (2.0 - w)),
            y: 0.62 * bump(0.0, 1.0, w),
            toe: 26.0 * slaps + tips + rolls,
            face: -self.side,
            lie: 0.0,
        }
    }

    /// The kicking shoe as it swings back, waits there, creeping a little further back, and comes.
    fn swing(&self, b: f64) -> Place {
        if b < WOUND {
            let here = Place {
                q: self.spots[KICKS],
                y: 0.0,
                toe: 0.0,
                face: -self.side,
                lie: 0.0,
            };
            return between(&here, &self.back(FAR_BACK, 0.0), ss(BACK, WOUND, b));
        }
        let u = ramp(WHIP, KICK, b);
        self.back(FAR_BACK - CREEP * ramp(WOUND, WHIP, b), u * u)
    }

    /// Shoe `s`, `age` seconds after the kick, until it is away.
    pub fn after(&self, age: f64, s: usize) -> Option<Place> {
        let part = self.part(s);
        if age >= LEAPS[part] + OUT_IN {
            return None;
        }
        if age < COMES_DOWN[1] {
            return Some(if part == KICKS {
                self.follows(age)
            } else {
                self.skids(age)
            });
        }
        Some(self.struts(age, part))
    }

    /// The kicking shoe: at the enemy, on up past it, and down beside the other, its back to it.
    fn follows(&self, age: f64) -> Place {
        if age < HOLD {
            let at = self.on_leg(AT_IT);
            return Place {
                q: add(at.q, self.d.flown(age)),
                ..at
            };
        }
        let u = 1.0 - ramp(HOLD, HOLD + 0.12, age);
        let sinks = 20.0 * ss(0.25, COMES_DOWN[0], age);
        let up = self.on_leg(AT_IT + (FAR_UP - AT_IT) * (1.0 - u * u * u) - sinks);
        let v = ramp(COMES_DOWN[0], COMES_DOWN[1], age);
        let mut p = between(&up, &self.stands(KICKS), v);
        p.y = up.y * (1.0 - v * v);
        p
    }

    /// The other one: still, then dragged along on its heel, then down flat.
    fn skids(&self, age: f64) -> Place {
        let u = ramp(HOLD, 0.4, age);
        Place {
            q: self.skid(u),
            y: 0.0,
            toe: if age < HOLD {
                -14.0
            } else {
                22.0 * (1.0 - ramp(0.4, 0.46, age))
            },
            face: -self.side,
            lie: 0.0,
        }
    }

    /// Where the standing shoe's heel is, `u` of its skid done.
    pub fn skid(&self, u: f64) -> W2 {
        add(self.spots[STANDS], ud(-self.side * SKID * u * (2.0 - u), 0.0))
    }

    /// The two side by side again, heel to heel.
    fn stands(&self, part: usize) -> Place {
        let way = if part == KICKS { self.side } else { -self.side };
        Place {
            q: add(self.skid(1.0), ud(0.05 * way, 0.0)),
            y: 0.0,
            toe: 0.0,
            face: way,
            lie: 0.0,
        }
    }

    /// Pleased with themselves: a hop, a click of the heels in the air, and up and away.
    fn struts(&self, age: f64, part: usize) -> Place {
        let mut p = self.stands(part);
        let u = ramp(HOP[0], HOP[1], age);
        let apart = keys(u, &[(0.0, 0.0), (0.3, 0.42), (0.5, -0.1), (0.66, 0.26), (1.0, 0.0)]);
        p.q = add(p.q, ud(p.face * apart, 0.0));
        p.y = 1.25 * bump(0.0, 1.0, u);
        // on their toes before they leap, hanging in the air, down with a slap
        let tip = bump(HOP[0] - 0.1, 0.12, age) + bump(LEAPS[part] - 0.14, 0.15, age);
        let slap = 1.0 - ramp(HOP[1], HOP[1] + 0.05, age);
        p.toe = 24.0 * tip - 38.0 * bump(0.0, 1.0, u) + if u >= 1.0 { 20.0 * slap } else { 0.0 };
        let v = ramp(LEAPS[part], LEAPS[part] + OUT_IN, age);
        p.y += OUT_AT * v * v;
        p.toe -= 50.0 * ramp(0.0, 0.3, v);
        p
    }

    /// Where their heels meet in the air.
    pub fn heels(&self) -> (W2, f64) {
        (self.skid(1.0), self.stands(KICKS).y + 1.25 + 0.2)
    }

    /// The way of the kick on the screen, and where the toe meets the enemy, in ring units from its place: across, and up.
    pub fn meets(&self) -> (W2, f64) {
        (
            add(self.fall, ud(self.side * BALL * FLAT.0 / ACROSS, LINE)),
            HIGH / rise(self.fall),
        )
    }

    /// The path of the kicking shoe over the last frame or so before `t`, for what the eye sees of it: from the latest back.
    pub fn trail(&self, t: f64) -> Vec<Place> {
        const N: usize = 9;
        const LASTS: f64 = 0.05;
        const FRAME: f64 = 1.0 / 30.0;
        let end = self.d.end;
        let begins = self.d.at(WHIP);
        if !(begins..end + HOLD + 0.16).contains(&t) || (end + FRAME..end + HOLD).contains(&t) {
            return Vec::new();
        }
        (0..N)
            .map(|i| t - LASTS * i as f64 / (N - 1) as f64)
            .filter(|&q| q >= begins && (q < end || t < end + HOLD || q >= end + HOLD))
            .map(|q| {
                if q < end {
                    self.swing(self.d.b(q))
                } else {
                    self.follows(q - end)
                }
            })
            .collect()
    }
}

/// The enemy `age` seconds after the kick, which sends it `far` ring units: how high its ball is, and its shape. Flat against
/// the toe; then drawn out as it goes, a skid, a hop, a skid.
pub(super) fn kicked(age: f64, far: f64) -> (f64, f64, f64) {
    if age < HOLD {
        // a tremble a frame
        let more = if ((age * 30.0) as usize).is_multiple_of(2) {
            0.0
        } else {
            0.05
        };
        return (0.0, FLAT.0 - more, FLAT.1 + more);
    }
    let k = ramp(0.2, 1.4, far);
    let long = 0.2 * k * (1.0 - ramp(HOLD, 0.34, age));
    let lands = 0.12 * k * bump(IN_AIR.1, 0.14, age);
    (
        0.5 * k * bump(IN_AIR.0, IN_AIR.1 - IN_AIR.0, age),
        1.0 + long + lands,
        1.0 - 0.8 * long - lands,
    )
}

/// When the enemy is off the floor on its way, in seconds after the kick: before and after that it scuffs the canvas.
pub(super) const IN_AIR: (f64, f64) = (0.28, 0.43);
/// How long its way is followed.
pub(super) const FLIES: f64 = 0.6;
