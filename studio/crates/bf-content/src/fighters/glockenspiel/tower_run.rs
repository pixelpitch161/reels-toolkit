//! What happens when in RING THE BELL ([`super::tower`]): where the see-saw, the bars, the bell, its pieces, the stick and the
//! two balls are at each beat, all of it a plain function of the beat. The places on the floor and the beats are those of
//! `bf_sim`'s `brain/glockenspiel/tower.rs`; the heights are the picture's own.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::{Cam, V3};
use bf_picture::scene::R_BALL as R;

use super::scene::StickAt;
use super::steel::{THICK, W2, ramp, rnd, spring, ss, ud};
use super::stick::TO;
use super::tower_art::{Bell, Crater, LOOP, PIECES, Shard, Slab, between, go, piece_mid, turned};

/// Beats from the start, as the engine has them: it is clipped, the hammer, it hangs, the tap, the bell on its head, the
/// floor, the bell bursts, the end.
pub(super) const CLIP: f64 = 1.0;
pub(super) const SMASH: f64 = 2.0;
pub(super) const HANG: f64 = 4.0;
pub(super) const TAP: f64 = 5.0;
pub(super) const DING: f64 = 5.5;
pub(super) const CRATER: f64 = 6.0;
pub(super) const BURST: f64 = 7.0;
/// And the picture's own: the bell comes into the picture, lands on its hook (whose thump topples the Glockenspiel), slips off it.
pub(super) const BELL_IN: f64 = 1.22;
pub(super) const BELL_ON: f64 = 1.6;
pub(super) const SLIP: f64 = 5.36;
/// The title's ribbon makes room for it.
pub(super) const RIBBON: (f64, f64) = (1.2, 1.5);
/// Where things stand (across, toward the camera) for a tower on the right, as the engine has them.
pub(super) const FOOT: W2 = [1.45, 0.85];
pub(super) const PLATE: W2 = [1.45, 1.3];
pub(super) const BLOW: W2 = [-1.05, 1.3];
pub(super) const WAIT: W2 = [-2.2, 0.6];
pub(super) const FROM: W2 = [-1.95, 0.95];

/// How many bars it has, how high the lowest is, how far they stand apart, half a bar's height.
pub(super) const BARS: usize = 8;
pub(super) const LOW: f64 = 0.9;
pub(super) const STEP: f64 = 0.69;
pub(super) const HALF: f64 = 0.245;
/// The longest and the shortest.
pub(super) const LONG: (f64, f64) = (2.7, 1.7);
/// When the enemy flies past them, the lowest first. The eighth never rings.
pub(super) const PASS: [f64; BARS - 1] = [2.25, 2.4, 2.55, 2.75, 3.0, 3.3, 3.7];
/// Which bars end up on the floor, in the order the engine lays them.
pub(super) const STAY: [usize; 4] = [2, 3, 4, 5];
/// How high the enemy hangs, and how high the bell's lip.
pub(super) const TOP: f64 = 4.97;
pub(super) const LIP: f64 = 6.98;
/// How deep it sits in the hole.
const SUNK: f64 = 0.4;
/// The bell hangs a little before the bars.
pub(super) const BEFORE: f64 = 0.06;
/// How fast things fall: ring units a beat, every beat.
pub(super) const FALL: f64 = 44.0;
/// How long the hole and the bronze stay after the burst, and how long they take to go, in beats.
pub(super) const STAYS: f64 = 7.5;
pub(super) const GOES: f64 = 1.1;
/// Seconds after the K.O. they go at the latest.
pub(super) const AFTER_KO: f64 = 1.6;
/// The see-saw: its middle (across), half its length, how high it is hinged, how far it tilts.
pub(super) const HINGE: f64 = 0.2;
pub(super) const PLANK: f64 = 1.55;
pub(super) const PIVOT: f64 = 0.44;
pub(super) const TILT: f64 = 0.25;
/// How high the ball climbs on its stick.
pub(super) const PERCH: f64 = 3.1;
/// Where the pieces of the bell come to lie (across, toward the camera), and how high they fly.
pub(super) const BRONZE_AT: [(W2, f64); PIECES] = [
    ([-0.6, -0.15], 2.5),
    ([1.7, -1.5], 3.5),
    ([2.65, -0.45], 2.4),
    ([-0.75, 0.95], 1.7),
    ([0.45, -0.95], 2.9),
    ([2.85, 0.75], 1.6),
    ([-0.3, 1.95], 0.9),
    ([1.35, 2.75], 1.3),
    ([2.35, 1.75], 0.8),
];

/// A bar the engine laid on the floor: when (in beats), its bounce spot, the way into it, its length.
#[derive(Clone, Copy, Debug)]
pub(super) struct Laid {
    pub b: f64,
    pub at: W2,
    pub m: W2,
    pub len: f64,
}

/// Where a piece of the broken bell is: in the world, how far off that on the screen, how far on its way (0 to 1), how long
/// it has lain (beats), and to which side it flew.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bit {
    pub at: V3,
    pub off: (f64, f64),
    pub u: f64,
    pub on: f64,
    pub way: f64,
}

/// One time it was played.
#[derive(Clone, Debug)]
pub(super) struct Run {
    pub t0: f64,
    pub beat: f64,
    /// 1 when the tower stands on the screen's right, -1 on its left.
    pub side: f64,
    /// Where the two were (across, toward the camera).
    pub me: W2,
    pub foe: W2,
    pub laid: Vec<Laid>,
    /// When it broke off, or ended early with the fight, in beats.
    pub stop: f64,
    /// When all that is left of it goes, in beats.
    pub clear: f64,
}

/// A swing that dies away: 0 until `b0`, then `turns` a beat, a third left after `tau` beats.
pub(super) fn swing(b: f64, b0: f64, turns: f64, tau: f64) -> f64 {
    if b <= b0 {
        return 0.0;
    }
    dmath::sin(TAU * turns * (b - b0)) * dmath::exp(-(b - b0) / tau)
}

/// The engine's ease.
pub(super) fn ease(u: f64) -> f64 {
    ss(0.0, 1.0, u)
}

pub(super) fn between2(a: W2, b: W2, u: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}

// ------------------------------------------------------------------ what happens when

impl Run {
    /// Notes that it broke off, or that the fight ended, at `b` beats: at one of its own blows when it is as good as there.
    pub fn stops(&mut self, b: f64) {
        let on = [SMASH, DING, CRATER, BURST].into_iter().find(|w| (b - w).abs() < 0.04);
        self.stop = self.stop.min(on.unwrap_or(b).max(0.0));
    }

    /// Beats since it began.
    pub fn beats(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }

    /// Whether anything of it is still there.
    pub fn alive(&self, b: f64) -> bool {
        b >= 0.0 && b < self.clear + GOES
    }

    /// The place `q` of a tower on the right, `y` high, on this one's side.
    pub fn w(&self, q: W2, y: f64) -> V3 {
        [q[0] * self.side, y, q[1]]
    }

    /// When the tower falls apart: with the crash, or when it breaks off.
    pub fn apart(&self) -> f64 {
        self.stop.min(CRATER)
    }

    /// Whether the enemy came down with the bell over it.
    pub fn crashed(&self) -> bool {
        self.stop >= CRATER
    }

    /// When the bell breaks: by itself, or broken off where it was, or as it hits the floor.
    pub fn burst(&self) -> f64 {
        if self.stop < BELL_IN {
            f64::INFINITY
        } else if self.stop < CRATER {
            self.stop + (self.lip_at(self.stop)[1].max(0.0) * 2.0 / FALL).sqrt()
        } else {
            self.stop.min(BURST)
        }
    }

    /// Where the enemy is (across, toward the camera), as the engine moves it onto the see-saw's end.
    pub fn foe_at(&self, b: f64) -> W2 {
        between2(self.foe, [PLATE[0] * self.side, PLATE[1]], ease(b / 0.85))
    }

    /// How high the enemy is.
    pub fn foe_lift(&self, b: f64) -> f64 {
        if b < self.stop || b >= BURST {
            return self.foe_script(b);
        }
        let from = self.foe_script(self.stop);
        self.dropped(from, b)
    }

    /// Let go `from` high when it broke off: it falls, and hops once.
    pub fn dropped(&self, from: f64, b: f64) -> f64 {
        let u = b - self.stop;
        let y = from - 0.5 * FALL * u * u;
        if y > 0.0 {
            return y;
        }
        let u = u - (2.0 * from / FALL).sqrt();
        (0.07 * from * 4.0 * (u / 0.3) * (1.0 - u / 0.3)).max(0.0)
    }

    pub fn foe_script(&self, b: f64) -> f64 {
        let ride = 0.16;
        if b < SMASH + 0.1 {
            // scooped onto the see-saw's end
            let hop = 0.22 * dmath::sin(PI * ramp(0.38, 0.62, b));
            ride * ss(0.36, 0.5, b) + hop
        } else if b < HANG {
            let u = 1.0 - ramp(SMASH + 0.1, HANG, b);
            ride + (TOP - ride) * (1.0 - dmath::pow(u, 2.2))
        } else if b < SLIP {
            TOP - 0.06 * ramp(HANG, TAP, b)
        } else if b < DING {
            TOP - 0.06
        } else if b < CRATER {
            // knocked down a little, held there a moment, then all the way
            let hit = 0.3 * ss(0.0, 0.06, b - DING);
            let u = ramp(DING + 0.17, CRATER, b);
            (TOP - 0.06 - hit) * (1.0 - u * u)
        } else if b < BURST {
            0.0
        } else {
            // blown up out of the hole
            1.1 * dmath::sin(PI * ramp(BURST, BURST + 0.55, b))
        }
    }

    /// Its squash: by the blow under it, long as it flies, by the bell, and as it is blown out.
    pub fn foe_squash(&self, b: f64) -> f64 {
        if b >= self.stop {
            return 0.0;
        }
        let blow =
            0.3 * dmath::sin(PI * ramp(SMASH, SMASH + 0.16, b)) - 0.2 * dmath::sin(PI * ramp(SMASH + 0.13, 2.8, b));
        let bell = 0.24 * dmath::sin(PI * ramp(DING, DING + 0.22, b));
        blow + bell - 0.16 * ramp(DING + 0.2, CRATER, b) * ss(0.0, 0.01, CRATER - b)
    }

    /// Its tilt, in turns: it dangles when it hangs there.
    pub fn foe_roll(&self, b: f64) -> f64 {
        let dangle = ss(HANG - 0.4, HANG, b) * (1.0 - ss(DING - 0.1, DING, b));
        -0.03 * dmath::sin(PI * ramp(SMASH, 3.6, b)) + 0.03 * dangle * dmath::sin(TAU * 1.0 * (b - HANG))
    }

    /// Whether the bell is over the enemy, all the way.
    pub fn covered(&self, b: f64) -> bool {
        b >= CRATER && b < self.stop.min(BURST)
    }

    /// Whether the bell sits on the enemy's head.
    pub fn hatted(&self, b: f64) -> bool {
        b >= SLIP + 0.06 && b < CRATER.min(self.stop)
    }

    /// Where the Glockenspiel is (across, toward the camera), as the engine moves it.
    pub fn mine(&self, b: f64) -> W2 {
        let on = |q: W2| [q[0] * self.side, q[1]];
        if b < SMASH - 0.35 {
            between2(self.me, on(WAIT), ease(b / 0.8))
        } else if b < SMASH {
            let u = (b - SMASH + 0.35) / 0.35;
            between2(on(WAIT), on(BLOW), u * u)
        } else {
            between2(on(BLOW), on(FROM), ease(b - SMASH - 0.4))
        }
    }

    /// How high it is.
    pub fn my_lift(&self, b: f64) -> f64 {
        if b < self.stop {
            self.my_script(b)
        } else {
            self.dropped(self.my_script(self.stop), b)
        }
    }

    pub fn my_script(&self, b: f64) -> f64 {
        // the end of the see-saw it hits, before and after
        let (up, down) = (0.86, 0.14);
        if b < 1.65 {
            // it vaults up on its stick, then pulls itself to the top, hand over hand
            let pull = |at: f64| ss(at, at + 0.12, b) / 3.0;
            let vault = 1.05 * ss(0.42, 0.78, b);
            vault + (PERCH - 1.05) * (pull(0.82) + pull(0.97) + pull(1.12))
        } else if b < SMASH {
            let u = (b - 1.65) / 0.35;
            PERCH - (PERCH - up) * dmath::pow(u, 2.6)
        } else if b < SMASH + 0.4 {
            down + (up - down) * (1.0 - ramp(0.0, 0.07, b - SMASH))
        } else {
            // two hops back
            let hop = (dmath::sin(TAU * ramp(2.4, 3.4, b))).abs();
            down * (1.0 - ramp(2.4, 2.8, b)) + 0.34 * hop
        }
    }

    /// Its squash: more than 0 flat, less than 0 long.
    pub fn my_squash(&self, b: f64) -> f64 {
        // it ducks before it vaults, trembles at the top, grows long as it falls
        let duck = 0.12 * (ss(0.3, 0.38, b) - ss(0.4, 0.5, b));
        let fear = 0.05 * swing(b, 1.25, 6.0, 0.4);
        if b < SMASH {
            return duck + fear - 0.1 * ramp(1.8, SMASH, b);
        }
        // held flat while the blow stands still, then it springs back; and it lands from its two hops
        let flat = 0.34 * (1.0 - ss(0.12, 0.36, b - SMASH)) - 0.16 * swing(b, SMASH + 0.3, 2.2, 0.25);
        let land = |at: f64| 0.12 * ss(at - 0.02, at, b) * (1.0 - ramp(at, at + 0.2, b));
        flat + land(2.9) + land(3.4)
    }

    /// Its tilt, in turns: it goes over with the topple, and rolls upright on its way back.
    pub fn my_roll(&self, b: f64) -> f64 {
        let over = ramp(1.65, SMASH, b);
        let wobble = 0.035 * dmath::sin(TAU * 2.5 * (b - 1.25)) * ramp(1.25, 1.4, b) * (1.0 - ramp(1.6, 1.7, b));
        wobble + 0.24 * over * over - 0.24 * ss(2.4, 3.4, b)
    }

    // -------------------------------------------------------------- its stick

    /// How its stick lies when it has it back: pointing away from the tower after the blow, at the lowest bar before the tap.
    pub fn rest_way(&self, b: f64) -> (W2, f64) {
        if b < 3.3 {
            ([-0.97 * self.side, -0.24], 0.0)
        } else {
            ([self.side, -0.04], 0.5)
        }
    }

    /// What the stick does, for its own swing.
    pub fn stick_at(&self, b: f64) -> Option<StickAt> {
        let end = self.stop.min(BURST);
        let (way, high) = self.rest_way(b);
        let way = ud(way[0], way[1]);
        if b < 0.0 || b >= end + 0.35 {
            None
        } else if self.stick(b).is_some() {
            Some(StickAt::Lent(way, high))
        } else {
            (b < end).then_some(StickAt::Points(way, high))
        }
    }

    /// The two ends of the stick while this move draws it: the one in the ball first.
    pub fn stick(&self, b: f64) -> Option<[V3; 2]> {
        if b >= self.stop {
            // it finds its way back to the ball
            let u = (b - self.stop) / 0.35;
            let s = self.stick_script(self.stop - 1e-6)?;
            let (from, rest) = (self.ball(self.stop - 1e-6), self.resting(self.stop));
            let now = [self.mine(b)[0], 0.92 * R + self.my_lift(b), self.mine(b)[1]];
            return (u < 1.0).then(|| {
                std::array::from_fn(|i| {
                    let off = |a: V3| [a[0] - from[0], a[1] - from[1], a[2] - from[2]];
                    go(now, between(off(s[i]), off(rest[i]), ease(u)), 1.0)
                })
            });
        }
        self.stick_script(b)
    }

    /// The middle of the ball, where the stick comes out.
    pub fn ball(&self, b: f64) -> V3 {
        let q = self.mine(b);
        [q[0], 0.92 * R + self.my_script(b), q[1]]
    }

    /// The stick at rest behind the ball ([`super::stick`]'s own line).
    pub fn resting(&self, b: f64) -> [V3; 2] {
        let c = self.ball(b);
        let (way, high) = self.rest_way(b);
        let on = |r: f64, y: f64| [c[0] + way[0] * r, c[1] + y, c[2] + way[1] * r];
        [c, on(TO, high - 0.42)]
    }

    pub fn stick_script(&self, b: f64) -> Option<[V3; 2]> {
        let c = self.ball(b);
        let wait = self.w(WAIT, 0.0);
        if (0.3..SMASH + 0.4).contains(&b) {
            let rest = self.resting(b);
            // planted ahead of it, it stands; then its foot hops to keep under the ball
            let foot = if b < 1.65 {
                between(rest[1], self.hopping(b), ss(0.3, 0.46, b))
            } else if b < SMASH + 0.06 {
                self.hopping(b)
            } else {
                between(wait, rest[1], ease((b - SMASH - 0.06) / 0.34))
            };
            return Some([c, foot]);
        }
        if (4.5..5.4).contains(&b) {
            let rest = self.resting(b);
            // drawn back, then one polite touch of the lowest bar, held a moment
            let bar = [self.side * (FOOT[0] - 0.5 * LONG.0 + 0.12), LOW, FOOT[1] + 0.05];
            let back = go(rest[1], [-self.side, 0.35, 0.0], 0.36);
            let q = if b < TAP {
                let q = between(rest[1], back, ss(4.5, 4.8, b));
                between(q, bar, dmath::pow(ramp(4.86, TAP, b), 2.0))
            } else {
                between(bar, rest[1], ss(5.08, 5.4, b))
            };
            return Some([c, q]);
        }
        None
    }

    /// The stick's foot while it stands.
    pub fn hopping(&self, b: f64) -> V3 {
        // each hop: when it lands, and how far across from under the ball
        const HOPS: [(f64, f64); 5] = [(1.24, 0.0), (1.33, 0.3), (1.43, -0.34), (1.52, 0.38), (1.62, -0.42)];
        let wait = self.w(WAIT, 0.0);
        let i = HOPS.iter().rposition(|h| b >= h.0).unwrap_or(0);
        let (from, to) = (HOPS[i], HOPS[(i + 1).min(HOPS.len() - 1)]);
        let u = if to.0 > from.0 { ramp(from.0, to.0, b) } else { 0.0 };
        let x = from.1 + (to.1 - from.1) * u;
        go(wait, [x * self.side, 0.16 * dmath::sin(PI * u), 0.0], 1.0)
    }

    // -------------------------------------------------------------- the see-saw

    /// The see-saw while it is there. Its lit long edge is the one away from the camera.
    pub fn seesaw(&self, b: f64) -> Option<Slab> {
        let s = self.side;
        let half = [PLANK * s, 0.0, 0.0];
        let flat = |mid: V3| Slab::new(mid, half, [0.0, 0.0, -0.34], [0.0, 1.0, 0.0]);
        let at = self.w([HINGE, PLATE[1]], PIVOT);
        let gone = self.apart();
        if b < 0.0 || b > gone + 1.4 {
            return None;
        }
        if b > gone {
            // the enemy crashes down on one end of it: it is thrown up, turning over, and away
            let u = b - gone;
            let a = self.plank(gone);
            let hard = if self.crashed() { 1.0 } else { 0.55 };
            let mid = go(at, [-5.2 * s * u, 13.0 * hard * u - 4.0 * u * u, -2.0 * u], 1.0);
            let q = flat(mid);
            let turn = -(a + 5.2 * hard * u) * s;
            return Some(Slab {
                along: turned(q.along, [0.0, 0.0, 1.0], turn),
                face: turned(q.face, [0.0, 0.0, 1.0], turn),
                ..q
            });
        }
        // it slides in from its side of the ring, its end under the enemy, and takes it along to its place
        let foe = self.foe_at(b);
        let slide = 5.2 * s * (1.0 - ramp(0.0, 0.36, b));
        let shut = ss(0.78, 0.95, b);
        let ride = [foe[0] - (PLATE[0] - HINGE) * s + slide, THICK + 0.02, foe[1]];
        let q = flat(between(ride, at, shut));
        let a = -self.plank(b) * s;
        Some(Slab {
            along: turned(q.along, [0.0, 0.0, 1.0], a),
            face: turned(q.face, [0.0, 0.0, 1.0], a),
            flash: 0.8 * (1.0 - ramp(0.0, 0.16, (b - SMASH).abs())) * ss(SMASH - 0.01, SMASH, b),
            glint: (0.95..1.3).contains(&b).then(|| ramp(0.95, 1.3, b)),
            ..q
        })
    }

    /// How far it is tilted: more than 0 with the hammered end up.
    pub fn plank(&self, b: f64) -> f64 {
        let up = TILT * (ss(0.8, 0.95, b) + 0.5 * swing(b, 0.95, 3.0, 0.16));
        let hit = ramp(SMASH, SMASH + 0.07, b);
        up * (1.0 - hit) - TILT * hit + 0.24 * TILT * swing(b, SMASH + 0.07, 3.2, 0.3).abs()
    }

    // -------------------------------------------------------------- the tower

    /// How far its top leans from its place, in ring units: the blow and the bell shake it.
    pub fn sway(&self, b: f64) -> f64 {
        let s = self.side;
        s * (0.12 * swing(b, SMASH, 2.6, 0.35) + 0.05 * swing(b, BELL_ON, 3.0, 0.2) - 0.14 * swing(b, DING, 3.0, 0.3))
    }

    /// A place on the tower, `x` across it and `y` up.
    pub fn on_tower(&self, x: f64, y: f64, b: f64) -> V3 {
        [FOOT[0] * self.side + x + self.sway(b) * y / LIP, y, FOOT[1]]
    }

    /// How far its rails have come out of the floor, 0 to 1.
    pub fn risen(&self, b: f64) -> f64 {
        let gone = self.apart();
        let down = ss(gone + 0.12, gone + 0.75, b);
        spring(ramp(0.0, 0.42, b), 0.05) * (1.0 - down * down)
    }

    /// Bar `i` (0 the lowest) on its rails.
    pub fn bar(&self, i: usize, b: f64) -> Slab {
        // the top one is the first to run up
        let start = 0.16 + 0.085 * (BARS - 1 - i) as f64;
        let y = LOW + STEP * i as f64;
        let up = -0.7 + (y + 0.7) * spring(ramp(start, start + 0.24, b), 0.09);
        let long = LONG.0 + (LONG.1 - LONG.0) * i as f64 / (BARS - 1) as f64;
        let mut q = Slab::new(
            self.on_tower(0.0, up, b),
            [long / 2.0, 0.0, 0.0],
            [0.0, HALF, 0.0],
            [0.0, 0.0, 1.0],
        );
        let shiver = TAP + 0.03 + 0.042 * i as f64;
        q.light = 1.0 - 0.42 * self.dusk(b);
        q.glint = (start + 0.2..start + 0.55)
            .contains(&b)
            .then(|| ramp(start + 0.2, start + 0.55, b));
        if let Some(&at) = PASS.get(i)
            && b >= at
        {
            let on = 1.0 - ss(3.75, HANG, b);
            q.ring = on;
            q.flash = 1.0 - ramp(at, at + 0.16, b);
            q.bend = 0.12 * swing(b, at, 5.0, 0.18);
            q.light = q.light.max(on);
        }
        q.dead = 0.55 * self.dusk(b);
        if b >= shiver {
            let left = 1.0 - ramp(shiver, shiver + 0.5, b);
            q.ring = q.ring.max(0.85 * left);
            q.dead *= 1.0 - left;
            q.light = q.light.max(left);
            q.bend = 0.09 * swing(b, shiver, 6.5, 0.3);
            q.glint = (left > 0.5).then_some(2.0 * (1.0 - left));
        }
        if b >= DING {
            let left = 1.0 - ramp(DING, CRATER, b);
            q.ring = q.ring.max(left);
            q.flash = q.flash.max(1.0 - ramp(DING, DING + 0.14, b));
        }
        q
    }

    /// Bar `i` once the tower has fallen apart: it lands where the engine lays it, or flies out of the ring.
    pub fn loose(&self, i: usize, b: f64) -> Option<Slab> {
        // the shock runs up the rails
        let off = self.apart() + 0.018 * i as f64;
        let on = self.bar(i, self.apart() - 1e-6);
        if b < off {
            return Some(on);
        }
        let s = self.side;
        let from = Slab {
            mid: self.bar(i, off).mid,
            glint: None,
            flash: 0.0,
            bend: 0.0,
            dead: 0.0,
            light: 1.0,
            ..on
        };
        if let Some(l) = STAY.iter().position(|&n| n == i).and_then(|j| self.laid.get(j)) {
            if b >= l.b {
                return None;
            }
            let u = (b - off) / (l.b - off).max(1e-6);
            let back = 1.0 + 0.14 * (-l.m[1]).max(0.0);
            let mid = [l.at[0] + l.m[0] * back, THICK + 0.22, l.at[1] + l.m[1] * back];
            let into = [l.m[0], 0.0, l.m[1]];
            let along = [-l.m[1] * l.len / 2.0, 0.0, l.m[0] * l.len / 2.0];
            let to = Slab::new(mid, along, into.map(|c| c * 0.35), [0.0, 1.0, 0.0]);
            let spins = if i < 4 { 0.0 } else { 1.0 };
            let q = Slab::tumbling(&from, &to, u, spins, 0.35 + 0.25 * (i - 2) as f64);
            return Some(Slab { ring: 0.35 * u, ..q });
        }
        // over the ropes and out
        let u = b - off;
        let r = |n: u64| rnd(211 + i as u64, n);
        let out = [s * (5.6 + 2.2 * r(0)), 5.0 + 4.5 * r(1), -1.6 + 1.5 * r(2)];
        let mid = [
            from.mid[0] + out[0] * u,
            from.mid[1] + out[1] * u - 0.3 * FALL * u * u,
            from.mid[2] + out[2] * u,
        ];
        let turn = (1.5 + 3.0 * r(3)) * TAU * 0.5 * u;
        let axis = [0.35, 0.0, 0.94];
        (u < 1.6 && mid[1] > -9.0).then(|| Slab {
            mid,
            along: turned(from.along, axis, -s * turn),
            across: turned(from.across, axis, -s * turn),
            face: turned(from.face, axis, -s * turn),
            ..from
        })
    }

    /// How dark it has become while the enemy hangs there, 0 to 1.
    pub fn dusk(&self, b: f64) -> f64 {
        let end = DING.min(self.stop);
        ss(3.45, HANG, b) * (1.0 - ss(end, end + 0.12, b)) * ss(0.0, 0.01, self.stop - 3.45)
    }

    // -------------------------------------------------------------- the bell

    /// Where the middle of the bell's lip is.
    pub fn lip_at(&self, b: f64) -> V3 {
        let hook = go(self.on_tower(0.0, LIP, b), [0.0, 0.0, BEFORE], 1.0);
        let down = self.w(PLATE, 0.0);
        if b < BELL_ON {
            let u = ramp(BELL_IN, BELL_ON, b);
            go(hook, [0.0, 5.0 * (1.0 - u * u), 0.0], 1.0)
        } else if b < SLIP {
            // it hops on its hook, and works itself loose when the shiver gets there
            let hop = 0.26 * swing(b, BELL_ON, 2.2, 0.16).abs() + 0.05 * swing(b, SMASH, 4.0, 0.3).abs();
            let loose = 0.1 * swing(b, 5.18, 9.0, 9.0).abs() + 0.14 * ss(5.3, SLIP, b);
            go(hook, [0.0, hop + loose, 0.0], 1.0)
        } else if b < CRATER {
            // onto its head, and down with it; at the bottom it slides on over it
            let head = go(down, [0.0, R + self.foe_script(b) + 0.12, 0.0], 1.0);
            let hop = 0.2 * dmath::sin(PI * ramp(DING, DING + 0.2, b));
            let on = go(head, [0.0, hop, 0.0], 1.0);
            let q = between(
                go(hook, [0.0, 0.14, 0.0], 1.0),
                on,
                dmath::pow(ramp(SLIP, DING - 0.01, b), 1.6),
            );
            between(
                q,
                go(down, [0.0, -SUNK, 0.0], 1.0),
                dmath::pow(ramp(CRATER - 0.14, CRATER, b), 2.0),
            )
        } else {
            // the enemy knocks from inside, harder and harder
            const KNOCKS: [(f64, f64); 4] = [(6.42, 0.12), (6.6, 0.16), (6.75, 0.2), (6.87, 0.24)];
            let hop: f64 = (KNOCKS.iter())
                .map(|k| k.1 * dmath::sin(PI * ramp(k.0, k.0 + 0.12, b)))
                .sum();
            go(down, [0.0, hop - SUNK, 0.0], 1.0)
        }
    }

    /// How the bell is turned, about its loop while it hangs and about its lip later.
    pub fn bell_turn(&self, b: f64) -> f64 {
        let s = self.side;
        if b < SLIP {
            0.16 * swing(b, BELL_ON, 1.1, 0.45) * s
                + 0.06 * swing(b, SMASH, 1.6, 0.5)
                + 0.13 * ss(5.12, 5.34, b) * dmath::sin(TAU * 7.0 * b)
        } else if b < CRATER {
            // askew on its head
            0.24 * s * ss(DING, DING + 0.1, b) * (1.0 - ss(5.85, CRATER, b))
        } else {
            -0.2 * s * swing(b, CRATER + 0.02, 2.4, 0.22)
                + 0.14 * swing(b, 6.42, 3.1, 0.3)
                + 0.12 * ss(6.5, 6.9, b) * dmath::sin(TAU * 8.0 * b)
        }
    }

    /// The bell while it is whole.
    pub fn bell(&self, cam: &Cam, b: f64) -> Option<Bell> {
        if b < BELL_IN || b >= self.burst() || self.stop < BELL_IN {
            return None;
        }
        let was = b.min(self.stop);
        let mut at = self.lip_at(was);
        let u = b - was;
        if u > 0.0 {
            at[1] = (at[1] - 0.5 * FALL * u * u).max(0.0);
        }
        let px = cam.f / cam.depth(&[at])[0];
        let mut lip = cam.wp(&[at])[0];
        let turn = self.bell_turn(was) + 0.5 * self.side * u;
        if was < SLIP {
            // it swings about its loop
            let (c, s) = (dmath::cos(turn), dmath::sin(turn));
            let long = LOOP * px;
            lip = (lip.0 - s * long, lip.1 - long + c * long);
        }
        let on_floor = b >= CRATER;
        let hit = 0.26 * swing(b, BELL_ON, 2.6, 0.12)
            + 0.24 * swing(b, DING, 2.8, 0.1)
            + if on_floor {
                0.34 * (1.0 - ss(0.1, 0.24, b - CRATER)) - 0.2 * swing(b, CRATER + 0.16, 2.6, 0.14)
            } else {
                0.0
            };
        let swell = 0.07 * ss(6.55, BURST, b) * (1.0 + 0.8 * dmath::sin(TAU * 6.0 * b));
        Some(Bell {
            lip,
            px,
            turn,
            sx: 1.0 + 0.6 * hit + swell,
            sy: 1.0 - hit + swell,
            slide: 0.9 * turn + 0.06 * dmath::sin(TAU * b / 4.0),
            glint: [(BELL_ON, 0.6), (4.15, 0.9), (DING, 0.3), (CRATER + 0.1, 0.4)]
                .iter()
                .find(|g| (g.0..g.0 + g.1).contains(&b))
                .map(|g| (b - g.0) / g.1),
            light: 1.0,
            crack: ramp(6.4, 6.92, b),
            hot: ss(6.55, 6.95, b),
        })
    }

    /// The way of piece `i` of the broken bell.
    pub fn bit(&self, cam: &Cam, i: usize, b: f64) -> Option<Bit> {
        let b0 = self.burst();
        if b < b0 || b >= self.clear + GOES {
            return None;
        }
        let whole = self.bell(cam, b0 - 1e-6)?;
        let start = whole.at(piece_mid(i));
        let foot = if self.crashed() {
            self.w(PLATE, 0.0)
        } else {
            let q = self.lip_at(self.stop);
            [q[0], 0.0, q[2]]
        };
        // its place in the bell as a place in the world: that far across, and up as the camera sees it
        let up = (whole.lip.1 - start.1) / whole.px / 0.72;
        let from = go(foot, [(start.0 - whole.lip.0) / whole.px, up, 0.0], 1.0);
        let (q, high) = BRONZE_AT[i];
        let hard = if self.crashed() { 1.0 } else { 0.4 };
        let to = go(foot, self.w([(q[0] - PLATE[0]) * hard, q[1] - PLATE[1]], 0.0), 1.0);
        let fly = (0.34 + 0.16 * high) * (0.4 + 0.6 * hard);
        let (u, on) = (ramp(b0, b0 + fly, b), (b - b0 - fly).max(0.0));
        let mut at = between(from, to, u);
        at[1] += 4.0 * high * hard * u * (1.0 - u) + 0.1 * u;
        // it hops once where it lands
        at[1] += 0.16 * dmath::sin(PI * ramp(0.0, 0.26, on));
        // (it leaves the bell from exactly where the crack left it)
        let join = 1.0 - ramp(0.0, 0.12, b - b0);
        let first = cam.wp(&[from])[0];
        Some(Bit {
            at,
            off: (join * (start.0 - first.0), join * (start.1 - first.1)),
            u,
            on,
            way: if start.0 < whole.lip.0 { -1.0 } else { 1.0 },
        })
    }

    /// Piece `i` of the broken bell.
    pub fn shard(&self, cam: &Cam, i: usize, b: f64) -> Option<Shard> {
        let q = self.bit(cam, i, b)?;
        let r = |n: u64| rnd(311 + i as u64, n);
        let scr = cam.wp(&[q.at])[0];
        // it turns over a few times, and lies on its front or on its back
        let turns = if r(0) < 0.36 { 0.5 } else { 1.0 };
        let rock = 0.3 * swing(q.on, 0.0, 1.7, 0.45);
        Some(Shard {
            i,
            at: (scr.0 + q.off.0, scr.1 + q.off.1),
            px: cam.f / cam.depth(&[q.at])[0] * (1.0 + 0.3 * ramp(0.0, 0.3, q.u)),
            turn: q.way * (1.0 + 4.0 * r(2)) * q.u + rock,
            flip: dmath::cos(TAU * turns * ss(0.1, 1.0, q.u)) * (1.0 - 0.2 * rock.abs()),
            flat: 1.0 - 0.34 * q.u,
            light: 1.0 - 0.12 * q.u,
            sunk: ramp(self.clear + 0.06 * i as f64, self.clear + 0.06 * i as f64 + 0.5, b),
        })
    }

    // -------------------------------------------------------------- the hole

    /// The hole, in a canvas of the colour `canvas`.
    pub fn crater(&self, canvas: V3, b: f64) -> Option<Crater> {
        if b < CRATER || !self.crashed() || b > self.clear + GOES {
            return None;
        }
        let u = b - CRATER;
        // the slabs jump up, sink back a little and stand; the burst lifts them again; then they lie down and the hole shuts
        let jump = ramp(0.0, 0.07, u) + 0.8 * dmath::sin(PI * ramp(0.02, 0.34, u));
        let again = 0.7 * dmath::sin(PI * ramp(0.0, 0.3, b - self.burst()));
        let shut = ss(self.clear, self.clear + 0.8, b);
        let at = self.w(PLATE, 0.0);
        Some(Crater {
            at: (at[0], at[2]),
            up: (jump + again) * (1.0 - shut),
            open: ramp(0.0, 0.05, u) * (1.0 - shut),
            split: (0.75 * ramp(0.0, 0.14, u) + 0.25 * ramp(0.0, 0.12, b - self.burst()))
                * (1.0 - ss(self.clear + 0.3, self.clear + GOES, b)),
            canvas,
        })
    }
}
