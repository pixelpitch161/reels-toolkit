//! ON POINTE, its standard attack: tiny steps on its toes, a hop and a plié in a chalk circle, then one of three figures (it
//! whirls round on its peg, it leaps, it bows) and the shoe. The leg stays out, and the enemy comes back off the ropes and
//! meets it with its face. When it misses it is dizzy, or its peg slides away until it sits in the split.
//!
//! What it leaves on the floor: chalk circles, the holes of its peg, roses, a torn layer of its skirt.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::img::Img;
use bf_picture::look::{CanvasCtx, Phase};
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{POST, R_BALL as R, S2};

use super::act::{Act, Ball, Pose, Scene, foe, mode};
use super::body::{self, Body, Leg, Tutu, rose};
use super::lay::{Board, Lay, P2};
use super::pen::{self, W2, deep, dirv, lerp, lerp_p, pop, ppu, rnd, spring, ss};

/// The peg going in.
#[derive(Clone, Copy, Debug)]
struct Hop {
    t: f64,
    lands: f64,
    at: W2,
    /// How far round it its chalk circle is.
    round: f64,
}

/// The figure it dances then.
#[derive(Clone, Copy, Debug)]
struct Figure {
    start: f64,
    hit: f64,
    sense: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum What {
    /// The shoe; a turn before the last; the rim of its skirt; the shoe that is still there; itself, on top of the enemy.
    Shoe,
    Early,
    Frill,
    Tock,
    Fall,
}

/// Something that meets the enemy.
#[derive(Clone, Copy, Debug)]
struct Blow {
    t: f64,
    what: What,
    /// Where the enemy is, and which way it flies then (ring frame, radians).
    at: W2,
    way: f64,
    /// Where it stands itself.
    me: W2,
    figure: i64,
    /// When the enemy is somewhere again: at the ropes, or (without them: `last`) at the end of its flight.
    next: f64,
    last: bool,
}

/// The enemy in the ropes.
#[derive(Clone, Copy, Debug)]
struct Bounce {
    t: f64,
    at: W2,
    side: usize,
    back: f64,
}

/// A layer torn off its skirt.
#[derive(Clone, Copy, Debug)]
struct Torn {
    t: f64,
    at: W2,
    way: W2,
    layers: i64,
}

/// A rose from the crowd.
#[derive(Clone, Copy, Debug)]
struct Thrown {
    t: f64,
    to: W2,
    from: P2,
    turn: f64,
    /// When it is gone.
    until: f64,
}

/// Its standard attacks in this fight.
#[derive(Default)]
pub(super) struct Toe {
    hops: Vec<Hop>,
    figures: Vec<Figure>,
    blows: Vec<Blow>,
    bounces: Vec<Bounce>,
    torn: Vec<Torn>,
    /// The layers it has from when on.
    sewn: Vec<(f64, f64)>,
    roses: Vec<Thrown>,
    /// When the leg comes down again; when it is wound up, and by how many turns; when it lands in the split.
    down: Vec<f64>,
    wound: Vec<(f64, f64)>,
    splits: Vec<(f64, W2)>,
}

/// How high the sole meets the enemy, and how far the toe goes into it (ring units).
const SOLE_H: f64 = 0.55;
const INTO: f64 = 0.16;
/// How long a rose flies and how long it lies there; how many lie there at most.
const ROSE_FLIES: f64 = 0.8;
const ROSE_LIES: f64 = 9.0;
const ROSES: usize = 9;
/// How long a torn layer flies and lies.
const TORN_FLIES: f64 = 0.75;
const TORN_LIES: f64 = 2.6;
/// How many of its chalk circles and peg holes stay on the floor.
const CIRCLES: usize = 3;
const HOLES: usize = 9;

const CHALK: V3 = [250.0, 250.0, 255.0];
const CHALK_EDGE: V3 = [92.0, 96.0, 132.0];
const PALE: V3 = [255.0, 244.0, 196.0];
const PINK: V3 = [255.0, 92.0, 150.0];
const PINK_PALE: V3 = [255.0, 188.0, 212.0];
const SHEEN: V3 = [236.0, 242.0, 255.0];
const GOLD: V3 = [255.0, 214.0, 72.0];

/// How it stands when no move says anything: on its way in tiny steps.
pub(super) fn walk(s: &Scene<'_>) -> Body {
    trot(s, s.pose.layers.max(1) as f64, s.t, 1.0)
}

/// In tiny steps on both toes, its axis a little towards where it goes. `quick`: how much quicker than four steps a beat.
pub(super) fn trot(s: &Scene<'_>, layers: f64, t: f64, quick: f64) -> Body {
    let mut b = Body::tiptoe(layers, 4.0 * quick * t / s.beat);
    let v = speed(s, t);
    b.lean = (0.055 * v).clamp(-0.17, 0.17);
    // the skirt and the arms come after
    b.tutu.roll = -0.6 * b.lean;
    b.arms = std::array::from_fn(|i| {
        let mut a = b.arms[i];
        a.hand = (a.hand.0 - 26.0 * b.lean, a.hand.1 - 10.0 * b.lean.abs());
        a
    });
    b
}

/// How fast it goes to the right of the picture (ring units a second).
fn speed(s: &Scene<'_>, t: f64) -> f64 {
    if s.phase != Phase::Fight {
        return 0.0;
    }
    let (a, b) = (s.was(s.k, t - 0.14), s.was(s.k, t));
    ((b[0] - a[0]) - (b[1] - a[1])) / 0.14 / S2
}

/// The ring-frame point `far` from `q` along `way`.
fn from(q: W2, way: f64, far: f64) -> W2 {
    Scene::from(q, way, far)
}

/// Which side of the picture `way` points to: 1 to the right.
fn side(way: f64) -> f64 {
    if dmath::cos(Scene::on_screen(way)) >= -0.02 {
        1.0
    } else {
        -1.0
    }
}

impl Toe {
    /// How many layers its skirt has at `t`: a new one unfolds for a moment, a torn one is gone at once.
    pub(super) fn layers(&self, s: &Scene<'_>, t: f64) -> f64 {
        let i = self.sewn.partition_point(|l| l.0 <= t);
        let Some(&(t0, n)) = i.checked_sub(1).and_then(|i| self.sewn.get(i)) else {
            return s.pose.layers.max(1) as f64;
        };
        let was = i.checked_sub(2).map_or(1.0, |i| self.sewn[i].1);
        if n > was {
            // (it comes with the applause, not with the blow)
            let u = ((t - t0 - 0.2) / 0.4).clamp(0.0, 1.0);
            return if u >= 1.0 { n } else { was + (n - was) * u.max(0.02) };
        }
        n
    }

    fn blow(&self, t: f64, what: &[What]) -> Option<&Blow> {
        self.blows.iter().rev().find(|b| b.t <= t && what.contains(&b.what))
    }

    /// How its skirt and its body still tremble at `t` from what it has met.
    fn jig(&self, t: f64) -> f64 {
        let hits = self.blows.iter().map(|b| {
            let k = match b.what {
                What::Shoe | What::Fall => 1.0,
                What::Tock | What::Early => 0.55,
                What::Frill => 0.35,
            };
            (b.t, k)
        });
        let lands = self.hops.iter().map(|h| (h.lands, 0.9));
        let splits = self.splits.iter().map(|x| (x.0, 1.6));
        hits.chain(lands)
            .chain(splits)
            .filter(|(t0, _)| (0.0..0.9).contains(&(t - t0)))
            .map(|(t0, k)| k * spring(t - t0, 5.0, 6.0))
            .sum()
    }

    /// How far the sole gives at `t` when the enemy runs into it (ring units).
    fn gives(&self, t: f64) -> f64 {
        self.blow(t, &[What::Tock])
            .map_or(0.0, |b| 0.14 * spring(t - b.t, 4.5, 9.0))
    }

    /// The body with its free leg out as `pose` says. `stop`: how much of a held pose it is (0 to 1).
    fn kick(&self, s: &Scene<'_>, mut b: Body, pose: &Pose, t: f64, stop: f64) -> Body {
        // up the picture the enemy is behind its own ball: it bows aside, and the leg goes up beside it
        let up = ss(0.35, 0.8, -dmath::sin(Scene::on_screen(pose.way))) * stop;
        let q = from(s.me, pose.way, pose.sole + INTO - self.gives(t));
        let h = SOLE_H + pose.me_z;
        if up < 0.5 {
            s.reach(&mut b, q, h, pose.out);
        }
        if up > 0.0 {
            let foot = s.px(s.me, pose.me_z);
            b.bow(foot, s.px(q, h), 1.0, side(pose.way), up, pose.out);
        }
        b
    }

    /// The bow: deep, its back to the enemy, `u` of the way down.
    fn bow(&self, s: &Scene<'_>, layers: f64, pose: &Pose, t: f64, u: f64) -> Body {
        let x = side(pose.way);
        let mut b = Body::mix(&Body::stand(layers), &Body::arabesque(layers, x), u);
        b.free = Body::stand(layers).free;
        let q = from(s.me, pose.way, pose.sole + INTO - self.gives(t));
        b.bow(s.px(s.me, pose.me_z), s.px(q, SOLE_H + pose.me_z), 1.0, x, u, pose.out);
        b
    }

    /// How it stands in `pose` at `t`, as if it had always done that; `since` when it began and `until` when it stops.
    fn posed(&self, s: &Scene<'_>, pose: &Pose, t: f64, since: f64, until: f64) -> Body {
        let n = self.layers(s, t);
        let age = t - since;
        let mut b = match pose.mode {
            mode::PLIE => self.plie(n, t),
            mode::WHIRL => {
                let fig = self.figures.iter().rev().find(|f| f.start <= t + 1e-6);
                let (hit, sense) = fig.map_or((until, 1.0), |f| (f.hit, f.sense));
                let mut b = Body::stand(n);
                // it rises with every whip; the arms close as it gets faster
                b.up += 3.0 * ss(0.0, 0.15, age);
                b.arms = body::fourth(side(pose.way));
                b.lean = 0.05 * sense * dmath::sin(pose.way);
                self.kick(s, b, pose, t, ss(hit - 0.07, hit, t))
            }
            mode::LEAP => self.leap(s, n, pose, t, since),
            mode::BOW => {
                let hit = (self.figures.iter().rev())
                    .find(|f| f.start <= t + 1e-6)
                    .map_or(until, |f| f.hit);
                let u = ((t - since) / (hit - since).max(0.05)).clamp(0.0, 1.0);
                self.bow(s, n, pose, t, ss(0.0, 0.72, u))
            }
            mode::HOLD => {
                // the photograph: only the arms go on, from open to a hoop, and it breathes
                let mut b = if pose.figure == 2 {
                    self.bow(s, n, pose, t, 1.0)
                } else {
                    let mut b = Body::stand(n);
                    let u = pop(ss(0.15, 0.55, age));
                    b.arms = std::array::from_fn(|i| {
                        let (a, c) = (body::fourth(side(pose.way))[i], body::hoop()[i]);
                        body::Arm::new(
                            lerp_p(a.from, c.from, u),
                            lerp_p(a.by, c.by, u),
                            lerp_p(a.hand, c.hand, u),
                        )
                    });
                    self.kick(s, b, pose, t, 1.0)
                };
                b.up += 0.9 * dmath::sin(TAU * age / (2.0 * s.beat));
                b
            }
            mode::DIZZY => Toe::dizzy(n, pose, t),
            mode::SPLIT => Toe::split(n, age),
            mode::SLIP => {
                // it slides, it stops, it slides: slowly, in three goes, and it does not give up
                let u = (age / (until - since).clamp(0.2, 20.0)).clamp(0.0, 1.0);
                let go = u + 0.045 * dmath::sin(3.0 * TAU * u);
                let v = go.clamp(0.0, 1.0);
                let mut b = Body::mix(&Body::stand(n), &Body::split(n), v * v * (1.6 - 0.6 * v));
                b.stand.peg = 7.0;
                b.free.peg = 0.0;
                let w = dmath::sin(TAU * 3.2 * age) * (1.0 - 0.6 * v);
                b.lean = 0.07 * w;
                b.tutu.roll = -0.1 * w;
                b.arms = rows(w, 20.0);
                b
            }
            mode::BLIND => Toe::blind(s, n, age),
            _ => {
                let mut b = trot(s, n, t, 1.0);
                if let Some(h) = self.hops.iter().find(|h| (h.t..h.lands).contains(&t)) {
                    b = hop(n, &b, (t - h.t) / (h.lands - h.t).max(0.05), pose.me_z);
                }
                b
            }
        };
        let j = self.jig(t);
        b.tutu.at.1 += 2.2 * j;
        b.tutu.droop += 5.0 * j;
        b.sy *= 1.0 - 0.05 * j;
        b.sx *= 1.0 + 0.04 * j;
        // its pleats run round with it (at their own pace: as fast as it is, they would seem to stand still)
        b.tutu.turn = 1.5 * pose.way;
        b
    }

    /// Landed on its peg: down with a squash, up again, and wound up against the way it will turn.
    fn plie(&self, n: f64, t: f64) -> Body {
        let t0 = self
            .hops
            .iter()
            .rev()
            .find(|h| h.lands <= t + 0.01)
            .map_or(t, |h| h.lands);
        let go = (self.figures.iter().find(|f| f.start > t0)).map_or(f64::MAX, |f| f.start);
        let age = t - t0;
        let deep = pop(age / 0.2) + 0.12 * dmath::sin(PI * (age / (go - t0).clamp(0.2, 4.0)).clamp(0.0, 1.0));
        let mut b = Body::mix(&Body::stand(n), &Body::plie(n), deep);
        let sense = (self.figures.iter().find(|f| f.start > t0)).map_or(1.0, |f| f.sense);
        // just before it goes it turns away once more
        let wind = ss(go - 0.16, go - 0.02, t);
        b.up -= 5.0 * wind;
        b.lean = -0.07 * sense * wind;
        // (hit while it is down there: every blow winds it up more, and it trembles)
        if let Some(w) = self.wound.iter().rev().find(|w| w.0 >= t0 && w.0 <= t) {
            let k = ss(0.0, 0.15, t - w.0) * w.1.min(4.0) / 4.0;
            b.lean += 0.05 * k * dmath::sin(TAU * 9.0 * t);
            b.tutu.droop -= 7.0 * k;
            b.up -= 3.0 * k;
        }
        b.arms = std::array::from_fn(|i| {
            let mut a = b.arms[i];
            let x = if i == 0 { -1.0 } else { 1.0 };
            // both arms swing to the side it will come from
            a.hand = (a.hand.0 - 16.0 * sense * wind, a.hand.1 + 8.0 * wind * x * sense);
            a
        });
        b
    }

    /// In the air: the legs open wide, the front one finds the enemy; down again on one toe.
    fn leap(&self, s: &Scene<'_>, n: f64, pose: &Pose, t: f64, since: f64) -> Body {
        let x = side(pose.way);
        let hit = (self.figures.iter().rev().find(|f| f.start <= t + 1e-6)).map_or(since + 0.5, |f| f.hit);
        let u = ((t - since) / (hit - since).max(0.05)).clamp(0.0, 1.0);
        let open = pop(ss(0.0, 0.55, u));
        let mut b = Body::mix(&Body::plie(n), &Body::leap(n, x), open);
        // nose up as it leaves the floor, and down again
        b.lean = x * lerp(-0.16, 0.12, u) * open;
        // up there everything hangs a little longer
        b.tutu.droop = lerp(-10.0, 9.0, ss(0.45, 1.0, u));
        let on = ss(0.62, 1.0, u) * pose.out.max(0.4);
        if on > 0.0 {
            let place = s.place_at(&b, s.me, pose.me_z);
            let toe = place
                .board
                .back(s.px(from(s.me, pose.way, pose.sole + INTO), SOLE_H.max(0.8 * pose.me_z)));
            let leg = Leg::to(b.free.hip, toe);
            let straight = b.free;
            b.free = Leg {
                g: 1.1,
                ..Leg::new(
                    lerp_p(straight.hip, leg.hip, on),
                    lerp_p(straight.knee, leg.knee, on),
                    lerp_p(straight.ankle, leg.ankle, on),
                    lerp_p(straight.toe, leg.toe, on),
                    leg.calf,
                )
            };
        }
        b
    }

    /// Its axis goes round like a top's before it falls, its arms go like windmills.
    fn dizzy(n: f64, pose: &Pose, t: f64) -> Body {
        let on = Scene::on_screen(pose.lean_way);
        let (c, d) = (dmath::cos(on), dmath::sin(on));
        let mut b = Body::stand(n);
        b.lean = 1.15 * pose.lean * c;
        // (towards us and away it only gets shorter, and shows its plate or its lining)
        b.up *= 1.0 - 0.35 * pose.lean * d.abs();
        b.tutu.ry += 16.0 * pose.lean * d;
        b.tutu.roll = -0.7 * pose.lean * c;
        let a = TAU * 1.9 * t;
        b.arms = std::array::from_fn(|i| {
            let x = if i == 0 { -1.0 } else { 1.0 };
            let g = a * x + 1.3 * i as f64;
            let hand = (x * 47.0 + 13.0 * dmath::cos(g), -16.0 + 22.0 * dmath::sin(g));
            body::Arm::new((22.0 * x, -8.0), (0.72 * hand.0, 0.5 * hand.1 - 14.0), hand)
        });
        let kick = 0.5 + 0.5 * dmath::sin(1.3 * a);
        let x = if c >= 0.0 { -1.0 } else { 1.0 };
        b.free = Leg::to((8.0 * x, 40.0), (x * (22.0 + 22.0 * kick), 66.0 - 10.0 * kick));
        b.tiara.off = (-5.0 * pose.lean * c, 0.0);
        b.tiara.turn = -0.5 * pose.lean * c;
        b
    }

    /// Sitting in the split: down with a bounce, and then for a long time nothing.
    fn split(n: f64, age: f64) -> Body {
        let mut b = Body::split(n);
        let k = spring(age, 3.2, 5.0);
        b.up += 7.0 * k;
        b.sy *= 1.0 - 0.12 * k;
        b.sx *= 1.0 + 0.10 * k;
        b.tutu.droop += 6.0 * k;
        // the arms sink: how embarrassing
        let u = ss(0.25, 1.1, age);
        b.arms = body::wide(lerp(-26.0, 13.0, u) - 6.0 * k);
        b.tiara.off = (3.0 * u, 1.5 * u);
        b.tiara.turn = 0.2 * u;
        b
    }

    /// The skirt over its head: it stands there, feels about, and trots on the spot.
    fn blind(s: &Scene<'_>, n: f64, age: f64) -> Body {
        let step = 2.5 * age / s.beat;
        let mut b = Body::plie(n);
        b.up += 1.5 * dmath::cos(TAU * step).abs();
        let lift = |half: f64| 7.0 * dmath::sin(TAU * (0.5 * step + half)).max(0.0);
        (b.stand.ankle.1, b.stand.toe.1) = (b.stand.ankle.1 - lift(0.0), b.stand.toe.1 - lift(0.0));
        (b.free.ankle.1, b.free.toe.1) = (b.free.ankle.1 - lift(0.5), b.free.toe.1 - lift(0.5));
        b.tutu.over = pop(age / 0.22) + 0.05 * spring(age - 0.2, 5.0, 6.0);
        let w = dmath::sin(TAU * 1.4 * age);
        b.lean = 0.09 * w;
        b.arms = std::array::from_fn(|i| {
            let x = if i == 0 { -1.0 } else { 1.0 };
            let up = 15.0 * dmath::sin(TAU * 2.1 * age + 2.2 * i as f64);
            body::Arm::new((24.0 * x, 6.0), (40.0 * x, 2.0 + 0.6 * up), (57.0 * x, 8.0 + up))
        });
        b
    }

    /// Where its shoe is on the picture in `pose`, and where its leg comes from.
    fn shoe(s: &Scene<'_>, pose: &Pose) -> (P2, P2) {
        let toe = s.px(from(s.me, pose.way, pose.sole + INTO), SOLE_H + pose.me_z);
        let hip = s.px(s.me, 1.9 + pose.me_z);
        (
            hip,
            lerp_p(lerp_p(hip, s.px(s.me, 0.3), 0.6), toe, pose.out.clamp(0.0, 1.0)),
        )
    }

    /// The ribbon its shoe draws behind it when it whips round: from where it really was in the last two frames.
    fn smear(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        const N: usize = 48;
        let t0 = self
            .figures
            .iter()
            .rev()
            .find(|f| f.start <= s.t)
            .map_or(s.t, |f| f.start);
        let span = (2.4 / 30.0_f64).min(s.t - t0);
        if span <= 0.0 {
            return;
        }
        let trail: Vec<(P2, P2, f64)> = (0..=N)
            .map(|i| {
                let pose = s.poses.at(s.t - span * i as f64 / N as f64);
                let (hip, toe) = Toe::shoe(s, &pose);
                (
                    hip,
                    toe,
                    if matches!(pose.mode, mode::WHIRL | mode::HOLD) {
                        pose.out
                    } else {
                        0.0
                    },
                )
            })
            .collect();
        let run: f64 = trail.windows(2).map(|w| pen::dist(w[0].1, w[1].1)).sum();
        let out = trail.iter().map(|q| q.2).fold(0.0, f64::max);
        if run < 26.0 || out < 0.35 {
            return;
        }
        // three bands, each thinner towards its tail: the white tights, the pink shoe, its light edge
        for (a, b, col) in [(0.40, 0.66, SHEEN), (0.70, 1.02, PINK), (0.90, 1.02, PINK_PALE)] {
            let mut p = Vec::new();
            for (i, q) in trail.iter().enumerate() {
                let u = i as f64 / N as f64;
                p.push(lerp_p(q.0, q.1, lerp(b, lerp(a, b, 0.62), u * u)));
            }
            for (i, q) in trail.iter().enumerate().rev() {
                let u = i as f64 / N as f64;
                p.push(lerp_p(q.0, q.1, lerp(a, lerp(a, b, 0.55), u)));
            }
            pen::fill(arr, &p, col, 1.0);
        }
    }

    /// Everything that lies on the floor.
    fn floor(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let holes: Vec<&Hop> = self.hops.iter().filter(|h| s.t >= h.lands).collect();
        for (i, h) in holes.iter().rev().enumerate().rev() {
            if i < CIRCLES {
                self.circle(s, arr, h, i);
            }
            if i < HOLES {
                let c = s.px(h.at, 0.0);
                pen::oval(arr, (c.0, c.1 + 1.0), 3.4, 2.4, CHALK_EDGE.map(|v| 1.5 * v), 0.8);
                pen::oval(arr, c, 2.6, 1.8, [20.0, 14.0, 34.0], 1.0);
            }
        }
        for (i, h) in holes.iter().enumerate() {
            let age = s.t - h.lands;
            if (0.0..0.5).contains(&age) {
                let c = s.px(h.at, 0.05);
                pen::dust_ring(arr, &s.cam, h.at, age, 0.42, 9, 0.95, 40 + 31 * i as u64);
                chips(arr, c, age, 7, 90 + 17 * i as u64);
            }
        }
        for (i, x) in self.splits.iter().enumerate() {
            pen::dust_ring(arr, &s.cam, x.1, s.t - x.0, 0.6, 14, 2.0, 400 + 31 * i as u64);
        }
        for r in &self.torn {
            let age = s.t - r.t - TORN_FLIES;
            if (0.0..TORN_LIES).contains(&age) {
                let mut l = Lay::new();
                scrap(
                    &mut l,
                    s.px(landed(r), 0.0),
                    0.0,
                    9.0,
                    1.0 - ss(TORN_LIES - 0.3, TORN_LIES, age),
                    r.layers,
                );
                l.on(arr, 1.0);
            }
        }
        self.shadow(s, arr);
        let mut l = Lay::new();
        for r in &self.roses {
            let age = s.t - r.t - ROSE_FLIES;
            if age >= 0.0 && s.t < r.until {
                let k = 1.0 - ss(r.until - 0.25, r.until, s.t);
                let c = s.px(r.to, 0.0);
                let hop = 5.0 * (dmath::sin(PI * (age / 0.24).min(1.0))).max(0.0);
                pen::shadow(arr, (c.0 + 2.0, c.1 + 3.0), 7.0 * k, 3.0 * k, 0.3);
                rose(&mut l, (c.0, c.1 - hop), r.turn, k);
            }
        }
        l.on(arr, 1.0);
    }

    /// A chalk circle: its peg scratches it while it bends its knees, and the next ones fade it.
    fn circle(&self, s: &Scene<'_>, arr: &mut Img<f32>, h: &Hop, older: usize) {
        let u = ((s.t - h.lands) / (0.8 * s.beat)).clamp(0.0, 1.0);
        let u = 1.0 - (1.0 - u) * (1.0 - u);
        let n = 72;
        let a = 1.0 - 0.33 * older as f64;
        let at = |i: usize| {
            let g = TAU * i as f64 / n as f64;
            s.px(from(h.at, g, h.round * (1.0 + 0.008 * dmath::sin(5.0 * g))), 0.0)
        };
        let far = (u * n as f64).round() as usize;
        for (dy, w, col, a) in [(1.2, 2.6, CHALK_EDGE, 0.5 * a), (0.0, 1.8, CHALK, 0.92 * a)] {
            for i in 0..far {
                // chalk skips
                if rnd(i as u64 + 977 * (h.lands * 30.0) as u64, 5) < 0.10 + 0.22 * older as f64 {
                    continue;
                }
                let (p, q) = (at(i), at(i + 1));
                pen::line(arr, (p.0, p.1 + dy), (q.0, q.1 + dy), w, col, a);
            }
        }
        if u > 0.02 && u < 0.995 {
            pen::puff(arr, at(far), 3.2, CHALK, 1.0);
        }
    }

    /// Its own shadow: its skirt's, right under it.
    fn shadow(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let wide = match s.pose.mode {
            mode::SPLIT => 44.0,
            mode::SLIP => 34.0,
            _ => 25.0 + 2.0 * s.pose.layers as f64,
        };
        let c = s.px(s.me, 0.0);
        let k = ppu(&s.cam, s.me, 0.0) / 36.0;
        let less = 1.0 / (1.0 + 0.12 * s.pose.me_z.max(0.0));
        pen::shadow(
            arr,
            (c.0, c.1 + 1.0),
            wide * k * less,
            0.42 * wide * k * less,
            0.42 * less,
        );
    }

    /// What flies: roses, a torn layer.
    fn air(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        let mut l = Lay::new();
        for r in &self.roses {
            let u = (s.t - r.t) / ROSE_FLIES;
            if (0.0..1.0).contains(&u) {
                let p = pen::arc(r.from, s.px(r.to, 0.0), 70.0, u);
                rose(
                    &mut l,
                    p,
                    r.turn + 9.0 * (1.0 - u) * if r.from.0 < 180.0 { 1.0 } else { -1.0 },
                    1.0,
                );
            }
        }
        for r in &self.torn {
            let u = (s.t - r.t) / TORN_FLIES;
            if (0.0..1.0).contains(&u) {
                let p = pen::arc(s.px(r.at, 2.4), s.px(landed(r), 0.0), 60.0, 1.0 - (1.0 - u) * (1.0 - u));
                // it turns over like a hat
                scrap(
                    &mut l,
                    p,
                    7.0 * u,
                    9.0 + 12.0 * dmath::cos(8.0 * u).abs(),
                    1.0,
                    r.layers,
                );
            }
        }
        l.on(arr, 1.0);
    }

    /// The flash where the shoe meets the enemy.
    fn flash(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        for (i, b) in self.blows.iter().enumerate() {
            let age = s.t - b.t;
            let (life, r, n) = match b.what {
                What::Shoe => (0.24, 46.0, 11),
                What::Tock => (0.2, 34.0, 8),
                What::Fall => (0.22, 44.0, 10),
                What::Early => (0.16, 28.0, 7),
                What::Frill => (0.14, 20.0, 6),
            };
            if !(0.0..life).contains(&age) {
                continue;
            }
            // between the sole and the ball
            let c = s.px(from(b.at, b.way, -0.62 * R), SOLE_H + s.pose.me_z.min(0.4));
            let u = age / life;
            let seed = 70 + 13 * i as u64;
            let col = if b.what == What::Tock { GOLD } else { PALE };
            burst(arr, c, 0.62 * r, age / (0.45 * life), seed, col);
            pen::star(arr, c, 0.6 * r, 1.1 * r, n, u, seed, col);
        }
    }
}

/// A jagged flash round `c`, out in one frame and gone when `u` is 1.
pub(super) fn burst(arr: &mut Img<f32>, c: P2, r: f64, u: f64, seed: u64, col: V3) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let r = r * (0.8 + 0.35 * u);
    let ring = |r: f64, inner: f64| -> Vec<P2> {
        (0..18)
            .map(|i| {
                let far = if i % 2 == 0 {
                    0.85 + 0.4 * rnd(seed + i, 7)
                } else {
                    inner
                };
                pen::polar(c, TAU * (i as f64 + 0.4 * rnd(seed + i, 8)) / 18.0, r * far)
            })
            .collect()
    };
    let p = ring(r, lerp(0.52, 0.3, u));
    pen::edge(arr, &p, 3.0, pen::INK, 1.0);
    pen::fill(arr, &p, col, 1.0);
    pen::fill(arr, &ring(0.6 * r, 0.5), [255.0; 3], 1.0);
}

/// Its arms rowing: `w` from -1 to 1, one up while the other is down.
fn rows(w: f64, far: f64) -> [body::Arm; 2] {
    let (a, b) = (body::wide(-6.0 + far * w), body::wide(-6.0 - far * w));
    [a[0], b[1]]
}

/// The hop on to its peg, `u` of the way: a crouch, up, and straight down on its toe. (`up`: how high the fight has it
/// itself.)
fn hop(n: f64, walk: &Body, u: f64, up: f64) -> Body {
    if u < 0.38 {
        let mut b = Body::mix(walk, &Body::plie(n), 0.75 * ss(0.0, 0.3, u));
        b.up -= 4.0 * ss(0.0, 0.3, u);
        return b;
    }
    let v = (u - 0.38) / 0.62;
    let mut low = Body::plie(n);
    low.up -= 6.0;
    let mut b = Body::mix(&low, &Body::stand(n), pop(v / 0.45));
    if up < 0.05 {
        // (faster down than up)
        b.up += 62.0 * v * (1.0 - v).max(0.0).sqrt() * if v < 0.95 { 1.0 } else { 0.5 };
    }
    b.tutu.droop = lerp(8.0, -11.0, v);
    b
}

/// Splinters of the floor thrown up from `c`, `age` seconds ago.
fn chips(arr: &mut Img<f32>, c: P2, age: f64, n: usize, seed: u64) {
    if !(0.0..0.45).contains(&age) {
        return;
    }
    for i in 0..n {
        let sd = seed + 5 * i as u64;
        let g = -PI * (0.12 + 0.76 * rnd(sd, 1));
        let v = 60.0 + 80.0 * rnd(sd, 2);
        let p = (
            c.0 + v * age * dmath::cos(g),
            c.1 + v * age * dmath::sin(g) + 260.0 * age * age,
        );
        let q = (
            p.0 + 3.0 * dmath::cos(9.0 * age + i as f64),
            p.1 + 3.0 * dmath::sin(9.0 * age + i as f64),
        );
        pen::line(arr, p, q, 4.0, [24.0, 18.0, 40.0], 1.0);
        pen::line(arr, p, q, 2.0, [236.0, 226.0, 210.0], 1.0);
    }
}

/// Where a torn layer comes down.
fn landed(r: &Torn) -> W2 {
    [
        (r.at[0] + 1.5 * r.way[0]).clamp(-2.6, 2.6),
        (r.at[1] + 1.5 * r.way[1]).clamp(-2.6, 2.6),
    ]
}

/// A torn layer of its skirt: one frilled ring, seen `ry` flat.
fn scrap(l: &mut Lay, c: P2, turn: f64, ry: f64, k: f64, was: i64) {
    let t = Tutu {
        at: (0.0, 0.0),
        rx: 32.0 + 2.0 * was as f64,
        ry,
        turn: 3.0 * turn,
        ..Tutu::plate(1.0)
    };
    if k > 0.1 {
        t.draw(l, &Board::new(c, 0.9 * k, 0.35 * dmath::sin(turn), false));
    }
}

impl Act for Toe {
    fn read(&mut self, e: &Event) {
        let way = |x: f64, y: f64| dmath::atan2(y, x);
        match e.kind.as_str() {
            "bc_tok" => self.hops.push(Hop {
                t: e.t,
                lands: e.f(3).max(e.t),
                at: [e.f(4), e.f(5)],
                round: 0.0,
            }),
            "bc_figure" => {
                let (me, foe) = ([e.f(8), e.f(9)], [e.f(10), e.f(11)]);
                if let Some(h) = self.hops.last_mut() {
                    // the whirl's circle is as far as its shoe goes; the others' is just round its peg
                    let far = dmath::hypot(foe[0] - me[0], foe[1] - me[1]) - R;
                    h.round = if e.i(3) == 0 { far.clamp(1.1, 2.2) } else { 0.95 };
                }
                self.figures.push(Figure {
                    start: e.f(6),
                    hit: e.f(7),
                    sense: if e.f(5) < 0.0 { -1.0 } else { 1.0 },
                });
            }
            "bc_early" | "bc_frill" => {
                let i = if e.kind == "bc_early" { 4 } else { 3 };
                self.blows.push(Blow {
                    t: e.t,
                    what: if e.kind == "bc_early" { What::Early } else { What::Frill },
                    at: [e.f(i), e.f(i + 1)],
                    way: way(e.f(i + 2), e.f(i + 3)),
                    me: [e.f(i), e.f(i + 1)],
                    figure: 0,
                    next: e.t + 0.5,
                    last: true,
                });
            }
            "bc_hit" => {
                let next = if e.f(13) >= e.t { e.f(13) } else { e.t + 0.7 };
                self.blows.push(Blow {
                    t: e.t,
                    what: What::Shoe,
                    at: [e.f(4), e.f(5)],
                    way: way(e.f(6), e.f(7)),
                    me: [e.f(8), e.f(9)],
                    figure: e.i(3),
                    next,
                    last: e.f(13) < e.t,
                });
                self.sewn.push((e.t, e.f(10).max(1.0)));
            }
            "bc_rope" => self.bounces.push(Bounce {
                t: e.t,
                at: [e.f(3), e.f(4)],
                side: e.i(5).clamp(0, 3) as usize,
                back: e.f(6),
            }),
            "bc_tock" => self.blows.push(Blow {
                t: e.t,
                what: What::Tock,
                at: [e.f(4), e.f(5)],
                way: way(e.f(6), e.f(7)),
                me: [e.f(4), e.f(5)],
                figure: 0,
                next: if e.f(8) >= e.t { e.f(8) } else { e.t + 0.7 },
                last: e.f(8) < e.t,
            }),
            "bc_fall" if e.i(3) == 0 => self.blows.push(Blow {
                t: e.t,
                what: What::Fall,
                at: [e.f(4), e.f(5)],
                way: 0.25 * PI,
                me: [e.f(4), e.f(5)],
                figure: 0,
                next: e.t + 0.5,
                last: true,
            }),
            "bc_fall" => self.splits.push((e.t, [e.f(4), e.f(5)])),
            "bc_layer" => {
                let n = e.f(3).max(1.0);
                self.torn.push(Torn {
                    t: e.t,
                    at: [e.f(4), e.f(5)],
                    way: [e.f(6), e.f(7)],
                    layers: e.i(3),
                });
                self.sewn.push((e.t, n));
            }
            "bc_down" | "bc_off" => self.down.push(e.t),
            "bc_wound" => self.wound.push((e.t, e.f(3))),
            _ => {}
        }
    }

    fn finish(&mut self, _p: &PictureCtx, _k: usize) {
        for h in &mut self.hops {
            if h.round <= 0.0 {
                h.round = 0.95;
            }
        }
        self.sewn.sort_by(|a, b| a.0.total_cmp(&b.0));
        // the crowd throws a rose for the shoe and one for every tock, to where it stands, clear of its own feet
        let mut me = [0.0; 2];
        for (i, b) in self.blows.iter().enumerate() {
            let n = match b.what {
                What::Shoe => {
                    me = b.me;
                    if b.figure == 1 { 2 } else { 1 }
                }
                What::Tock => 1,
                _ => continue,
            };
            for j in 0..n {
                let sd = 7 + 101 * i as u64 + 13 * j;
                let d = dirv(TAU * rnd(sd, 1));
                let far = 1.0 + 0.8 * rnd(sd, 2);
                let left = rnd(sd, 3) < 0.5;
                self.roses.push(Thrown {
                    t: b.t + 0.22 + 0.25 * rnd(sd, 4),
                    to: [0, 1].map(|c| (me[c] + far * d[c]).clamp(-2.5, 2.5)),
                    from: (if left { -10.0 } else { 370.0 }, 120.0 + 90.0 * rnd(sd, 5)),
                    turn: TAU * rnd(sd, 6),
                    until: 0.0,
                });
            }
        }
        self.roses.sort_by(|a, b| a.t.total_cmp(&b.t));
        for i in 0..self.roses.len() {
            let more = self.roses.get(i + ROSES).map_or(f64::MAX, |r| r.t + ROSE_FLIES);
            self.roses[i].until = more.min(self.roses[i].t + ROSE_FLIES + ROSE_LIES);
        }
    }

    fn body(&self, s: &Scene<'_>) -> Option<Option<Body>> {
        if s.phase != Phase::Fight || s.pose.mode > mode::BLIND {
            return None;
        }
        let (since, until, was) = s.poses.since(s.t);
        let now = self.posed(s, &s.pose, s.t, since, until);
        // from one thing to the next: quick, and a little past it
        let soft = match (was, s.pose.mode) {
            _ if was > mode::BLIND => 0.0,
            (mode::WHIRL | mode::BOW, mode::HOLD) => 0.0,
            (mode::PLIE, mode::WHIRL | mode::BOW) => 0.12,
            (mode::PLIE, mode::LEAP) => 0.08,
            (mode::LEAP, mode::HOLD) => 0.13,
            (mode::LEAP | mode::SLIP, mode::SPLIT) => 0.07,
            (_, mode::PLIE) => 0.0,
            (mode::SPLIT, _) => 0.3,
            _ => 0.18,
        };
        let age = s.t - since;
        if age >= soft || since <= 0.0 {
            return Some(Some(now));
        }
        let t0 = since - 1e-4;
        let (since, _, _) = s.poses.since(t0);
        let old = self.posed(s, &s.poses.at(t0), t0, since, t0);
        Some(Some(Body::mix(&old, &now, pop(age / soft))))
    }

    /// The enemy: flat on the sole while it is there, long in flight, flat again in the ropes; it turns over on its way.
    fn ball(&self, s: &Scene<'_>, own: bool) -> Option<Ball> {
        if own || s.phase != Phase::Fight || s.pose.mode > mode::BLIND {
            return None;
        }
        let mut b = Ball::up(s.pose.foe_z);
        let hit = self.blow(s.t, &[What::Shoe, What::Tock, What::Early, What::Frill, What::Fall])?;
        let age = s.t - hit.t;
        let rope = (self.bounces.iter().rev()).find(|r| r.t <= s.t && r.t >= hit.t);
        // how much of the blow goes across the picture
        let c = dmath::cos(Scene::on_screen(hit.way)).abs();
        let flat = |b: Ball, k: f64| b.squash(1.0 + k * lerp(0.7, -1.0, c), 1.0 + k * lerp(-1.0, 0.7, c));
        if hit.what == What::Fall {
            // sat on
            let k = spring(age, 2.6, 5.0).max(-0.2);
            return Some(b.squash(1.0 + 0.4 * k, 1.0 - 0.5 * k));
        }
        if s.pose.does == foe::OWN && age > 0.75 {
            return None;
        }
        let k = match hit.what {
            What::Shoe | What::Tock => 0.3,
            _ => 0.14,
        };
        let stuck = if s.pose.does == foe::TOCK {
            1.0
        } else {
            1.0 - ss(0.03, 0.10, age)
        };
        b = flat(b, k * stuck);
        if matches!(hit.what, What::Shoe | What::Tock) {
            let sign = side(hit.way);
            let first = rope.is_none();
            let (from, to) = rope.map_or((hit.t, hit.next), |r| (r.t, r.back.max(r.t + 0.1)));
            let u = ((s.t - from) / (to - from).max(0.1)).clamp(0.0, 1.0);
            // half a turn to the ropes, half a turn back, so that it meets the shoe with its face
            let u = if first { ss(0.0, 1.0, u).max(0.0) } else { u };
            b.turn = PI * sign * if first { u } else { 1.0 + u };
            if hit.last && first {
                b.turn *= 2.0;
            }
            if let Some(r) = rope {
                let k = 0.24 * (1.0 - ss(0.0, 0.11, s.t - r.t));
                b.sx *= 1.0 - 0.5 * k;
                b.sy *= 1.0 + 0.3 * k;
            }
        }
        Some(b)
    }

    /// One hard-edged spot of light under the photograph, from the blow until the leg comes down.
    fn paint(&self, s: &Scene<'_>, col: &mut [V3], _ic: &[V3], c: &CanvasCtx<'_>) {
        let Some(b) = self.blow(s.t, &[What::Shoe]) else { return };
        if s.phase != Phase::Fight {
            return;
        }
        let end = (self.down.iter().copied().find(|d| *d > b.t)).unwrap_or(f64::MAX);
        let r = 1.62 * pop((s.t - b.t) / 0.13) * (1.0 - ss(end, end + 0.14, s.t));
        if r < 0.05 {
            return;
        }
        for (j, v) in col.iter_mut().enumerate() {
            let (x, z) = (c.sxp[j] - b.me[0], c.szp[j] - b.me[1]);
            let d = (x * x + z * z).sqrt();
            if d < r {
                let k = if d > r - 0.07 { 0.8 } else { 0.42 };
                *v = std::array::from_fn(|i| lerp(v[i], PALE[i], k));
            }
        }
    }

    fn layers(&self, s: &Scene<'_>) -> Vec<(f64, u32)> {
        let mut out = vec![(f64::MAX, 0), (f64::MIN, 3)];
        if s.phase == Phase::Fight {
            let me = deep(&s.cam, s.me, R + s.pose.me_z);
            if matches!(s.pose.mode, mode::WHIRL | mode::HOLD) {
                out.push((me + 0.03, 1));
            }
            out.push((me.min(deep(&s.cam, s.foe, R)) - 0.025, 2));
        }
        if s.pose.mode == mode::DIZZY && s.phase == Phase::Fight {
            out.push((f64::MIN, 4));
        }
        out
    }

    fn draw(&self, s: &Scene<'_>, layer: u32, arr: &mut Img<f32>) {
        match layer {
            0 => self.floor(s, arr),
            1 => self.smear(s, arr),
            2 => self.flash(s, arr),
            3 => self.air(s, arr),
            _ => {
                // three small stars go round over its tiara
                let Some(Some(b)) = self.body(s) else { return };
                let board = s.place(&b).board;
                for i in 0..3 {
                    let g = TAU * (1.1 * s.t + f64::from(i) / 3.0);
                    let c = board.at((27.0 * dmath::cos(g), -48.0 + 8.0 * dmath::sin(g)));
                    let r = 5.0 + 1.6 * dmath::sin(g);
                    let p: Vec<P2> = (0..10)
                        .map(|j| {
                            pen::polar(
                                c,
                                PI * (f64::from(j) / 5.0 - 0.5),
                                if j % 2 == 0 { r } else { 0.45 * r },
                            )
                        })
                        .collect();
                    pen::edge(arr, &p, 2.0, pen::INK, 1.0);
                    pen::fill(arr, &p, GOLD, 1.0);
                }
            }
        }
    }

    /// With the skirt over its head there is no number to read.
    fn hides_hp(&self, s: &Scene<'_>, own: bool) -> bool {
        own && self.body(s).flatten().is_some_and(|b| b.tutu.over > 0.25)
    }

    fn shake(&self, e: &Event) -> Option<f64> {
        match e.kind.as_str() {
            "bc_hit" => Some(if e.i(3) == 1 { 1.8 } else { 1.5 }),
            "bc_tock" => Some(0.8),
            "bc_early" => Some(0.6),
            "bc_fall" => Some(if e.i(3) == 0 { 1.7 } else { 1.0 }),
            _ => None,
        }
    }

    fn rope(&self, e: &Event) -> Option<f64> {
        (e.kind == "bc_rope").then_some(0.8)
    }

    /// The whole hall bows back.
    fn crowd_bow(&self, t: f64) -> f64 {
        (self.blows.iter().filter(|b| b.what == What::Shoe && b.figure == 2))
            .map(|b| ss(b.t - 0.35, b.t, t) * (1.0 - ss(b.t + 0.7, b.t + 1.1, t)))
            .fold(0.0, f64::max)
    }

    fn crowd_up(&self, t: f64) -> f64 {
        (self.blows.iter())
            .filter(|b| matches!(b.what, What::Shoe | What::Tock) && b.figure != 2)
            .map(|b| 0.8 * ss(b.t, b.t + 0.12, t) * (1.0 - ss(b.t + 0.35, b.t + 0.8, t)))
            .fold(0.0, f64::max)
    }

    fn rope_give(&self, _p: &PictureCtx, side: usize, y: f64, t: f64, u: &[f64], disp: &mut [f64]) {
        for b in &self.bounces {
            bump(b.at, t - b.t, 0.55, side, y, u, disp);
        }
    }
}

/// The ropes on the side `side` where a ball has run into them at `at`, `age` seconds ago and `far` units deep: out, and
/// trembling back.
pub(super) fn bump(at: W2, age: f64, far: f64, side: usize, y: f64, u: &[f64], disp: &mut [f64]) {
    if !(-0.10..1.4).contains(&age) {
        return;
    }
    const REACH: f64 = 1.9;
    let (on, along) = match side {
        0 => (at[1] > REACH, (at[0] + POST) / (2.0 * POST)),
        1 => (at[0] > REACH, (POST - at[1]) / (2.0 * POST)),
        2 => (at[1] < -REACH, (POST - at[0]) / (2.0 * POST)),
        _ => (at[0] < -REACH, (at[1] + POST) / (2.0 * POST)),
    };
    if !on {
        return;
    }
    let k = if age < 0.0 {
        1.0 + age / 0.10
    } else {
        spring(age, 3.4, 4.5)
    };
    let far = far * k * (1.0 - (y - 0.8).abs() * 0.35);
    for (d, &v) in disp.iter_mut().zip(u) {
        let k = (v - along) / 0.17;
        *d += far * dmath::exp(-k * k);
    }
}
