//! LAST LAUGH! (`bf_sim::brain::btrombone::laugh`) in the picture: the Stone Guest. A giant of marble grinds up behind the
//! TOP corner: a hood like a gravestone, a face that is a trombone's bell with two valves for eyes, and an arm that runs
//! out like a trombone's slide. The first row of dominoes rocks it, and it holds; the second wakes it. Its eyes light in
//! the enemy's colour, it nods, and its hand comes down.
//!
//! Its body is painted on the floor's picture, behind the far ropes; its arm and hand are a painter's item over them.
//! [`Giant`] is how it holds itself at a moment, so that the end of a won fight can use it too.

use bf_core::dmath::{self, PI};
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene;

use super::stone::{
    self, BEVEL, Block, CARVED, FLAT, INK, Pose, Solid, Spot, W2, block, drum, funnel, grave, mix, part, plate, spring,
    ss, v3,
};

// ------------------------------------------------------------------ the engine's numbers (keep in step)

const ROCK: f64 = 4.0;
const ROW2_END: f64 = 6.9;
const NOD: f64 = 7.5;
const SLAM: f64 = 8.0;
const END: f64 = 10.0;

// ------------------------------------------------------------------ the picture's

/// Where it stands, in the world: behind the TOP corner; and the ground it comes out of.
const BACK: f64 = -6.3;
pub const GROUND: f64 = -1.12;
/// How far it has to rise.
const DEEP: f64 = 5.4;
/// Where its arm leaves its shoulder, and where its hand rests, in the giant's own axes (x right, y up from the ground,
/// z toward us).
const SHOULDER: V3 = [1.62, 2.35, 0.75];
const REST: V3 = [2.35, 1.35, 1.3];
/// Beats after the slam that it holds, and that its arm takes to come home.
const HELD: f64 = 1.0;
const HOME: f64 = 0.8;

/// One LAST LAUGH!.
#[derive(Clone, Debug)]
pub struct Run {
    t0: f64,
    beat: f64,
    rock: Option<f64>,
    nod: Option<(f64, W2)>,
    slam: Option<(f64, W2, i64)>,
}

/// Reads one event into the runs (there is one at most).
pub fn read(runs: &mut Vec<Run>, e: &Event) {
    if e.kind == "gs_laugh" {
        runs.push(Run {
            t0: e.f(3),
            beat: e.f(4).max(0.05),
            rock: None,
            nod: None,
            slam: None,
        });
        return;
    }
    let Some(r) = runs.last_mut() else { return };
    match e.kind.as_str() {
        "gs_rock" => r.rock = Some(e.t),
        "gs_nod" => r.nod = Some((e.t, [e.f(3), e.f(4)])),
        "gs_slam" => r.slam = Some((e.t, [e.f(3), e.f(4)], e.i(5))),
        _ => {}
    }
}

/// How the giant holds itself.
#[derive(Clone, Copy, Debug)]
pub struct Giant {
    /// How far it has come up, 0 to 1.
    pub up: f64,
    /// How far it leans toward us (radians), and its head is bowed.
    pub lean: f64,
    pub bow: f64,
    /// How much its eyes are lit, 0 to 1, and which way they look (across, -1 to 1).
    pub eyes: f64,
    pub look: f64,
    /// Its hand: where its palm is in the world, and how flat it is (0 hanging, 1 palm down).
    pub hand: V3,
    pub flat: f64,
}

impl Giant {
    /// Its own axes in the world.
    fn pose(&self) -> Pose {
        let o = [0.0, GROUND - DEEP * (1.0 - self.up), BACK];
        Pose {
            o,
            x: [1.0, 0.0, 0.0],
            y: [0.0, 1.0, 0.0],
            z: [0.0, 0.0, 1.0],
        }
        .tipped(self.lean)
    }

    /// Where its hand hangs when it does nothing.
    pub fn rest(&self) -> V3 {
        self.pose().world(REST)
    }

    /// Its body and head.
    pub fn body<'a>(&self, foe: V3) -> Block<'a> {
        let mut out = Block::new();
        let p = self.pose();
        // the cloak: a great gravestone with folds cut down it
        let folds = |seed: u64, w: f64, deep: f64| {
            Box::new(move |s: &Spot| {
                let v = s.bright(seed);
                if s.part == FLAT || s.part == CARVED {
                    let u = s.q[0] / w * 4.5 * PI + 0.5 * dmath::sin(1.7 * s.q[1]);
                    return s.stone(v + deep * dmath::sin(u) - 0.05);
                }
                s.stone(v)
            })
        };
        out.add(Solid::new(
            plate(&grave(4.5, 3.05, 0.62), 1.5, 0.2),
            p.moved([0.0, 0.0, 0.75]),
            folds(801, 4.5, 0.13),
        ));
        // its other arm lies folded across it, a block of sleeve and a hand
        let sleeve = Pose {
            ..p.moved([-1.15, 1.25, 1.0]).rolled(-1.1)
        };
        out.add(Solid::new(block([0.36, 1.05, 0.34], 0.12), sleeve, folds(811, 0.9, 0.08)));
        out.add(Solid::marble(
            block([0.34, 0.3, 0.2], 0.1),
            p.moved([0.05, 0.82, 1.2]).rolled(-1.1),
            812,
        ));
        // the head turns down on its neck
        let neck = p.moved([0.0, 2.55, 0.35]);
        let (s, c) = (dmath::sin(self.bow), dmath::cos(self.bow));
        let head = Pose {
            y: v3::add(v3::scale(neck.y, c), v3::scale(neck.z, s)),
            z: v3::sub(v3::scale(neck.z, c), v3::scale(neck.y, s)),
            ..neck
        };
        // the hood
        out.add(Solid::new(
            plate(&grave(2.75, 2.55, 1.0), 0.9, 0.2),
            head.moved([0.0, -0.35, 0.1]),
            folds(803, 2.75, 0.05),
        ));
        // the bell: a funnel out of the hood, opening toward us, a little up
        let bell = Pose {
            o: head.world([0.0, 0.92, 0.0]),
            x: head.x,
            y: head.z,
            z: v3::scale(head.y, -1.0),
        };
        let (r0, r1, long) = (0.62, 1.16, 0.62);
        let (eyes, gaze) = (self.eyes, self.look);
        out.add(Solid::new(
            funnel(r0, r1, long, 20, 0.06),
            bell,
            Box::new(move |s: &Spot| {
                let v = s.bright(805);
                if s.part != FLAT {
                    return s.stone(if s.part == BEVEL { v + 0.1 } else { v });
                }
                // into its mouth: the rim, rings going down, the dark, and the two valves
                let (x, y) = (s.q[0], -s.q[2]);
                let r = (x * x + y * y).sqrt() / r1;
                if r > 0.86 {
                    return s.stone(v + 0.22);
                }
                for side in [-1.0, 1.0] {
                    let (ex, ey) = (x - side * 0.43 - 0.05 * gaze, y - 0.1);
                    let d = (ex * ex + ey * ey).sqrt();
                    if d < 0.33 {
                        return eye(s, ex, ey, d, eyes, foe, v);
                    }
                }
                let ring = 0.5 + 0.5 * dmath::cos(26.0 * r);
                let deep = 0.34 * dmath::pow(r, 2.2) + 0.07 * ring * r;
                mix(s.stone((0.06 + deep).min(0.5)), foe, 0.12 * eyes * (1.0 - r))
            }),
        ));
        out
    }

    /// Where its eyes are in the world, for their light.
    pub fn eye_spots(&self) -> [V3; 2] {
        let p = self.pose().moved([0.0, 2.55, 0.35]);
        let (s, c) = (dmath::sin(self.bow), dmath::cos(self.bow));
        let y = v3::add(v3::scale(p.y, c), v3::scale(p.z, s));
        let z = v3::sub(v3::scale(p.z, c), v3::scale(p.y, s));
        [-1.0, 1.0].map(|side: f64| {
            let x = side * 0.43 + 0.05 * self.look;
            let o = v3::add(p.o, v3::add(v3::scale(y, 1.02), v3::scale(z, 0.64)));
            v3::add(o, v3::scale(p.x, x))
        })
    }

    /// Its arm, a trombone's slide, and its hand.
    pub fn arm<'a>(&self) -> Block<'a> {
        let mut out = Block::new();
        if self.up < 0.5 {
            return out;
        }
        let from = self.pose().world(SHOULDER);
        let hand = self.hand;
        let gap = v3::sub(hand, from);
        let long = v3::norm(gap).max(0.3);
        let along = v3::unit(gap);
        // across the two tubes: level
        let across = v3::unit(v3::cross(along, [0.0, 1.0, 0.0]));
        let over = v3::cross(across, along);
        let tube = |r: f64, a: f64, b: f64, off: f64, seed: u64| {
            let o = v3::add(v3::add(from, v3::scale(along, a)), v3::scale(across, off));
            Solid::marble(
                drum(r, (b - a).max(0.05), 8, 0.4 * r),
                Pose {
                    o,
                    x: across,
                    y: along,
                    z: v3::cross(across, along),
                },
                seed,
            )
        };
        // the inner slide all the way, the outer over its far end, a brace across each
        const W: f64 = 0.36;
        let wrist = (long - 0.75).max(0.4);
        let outer = 2.5_f64.min(0.8 * wrist);
        for side in [-1.0, 1.0] {
            out.add(tube(0.13, -0.2, wrist, side * W, 820));
            out.add(tube(0.21, wrist - outer, wrist, side * W, 822));
        }
        for (at, r) in [(0.35, 0.09), (wrist - outer + 0.25, 0.12), (wrist - 0.1, 0.17)] {
            let o = v3::add(v3::add(from, v3::scale(along, at)), v3::scale(across, -W));
            out.add(Solid::marble(
                drum(r, 2.0 * W, 8, 0.4 * r),
                Pose {
                    o,
                    x: along,
                    y: across,
                    z: v3::cross(along, across),
                },
                824,
            ));
        }
        // the shoulder's knob
        out.add(Solid::marble(
            block([0.62, 0.42, 0.42], 0.18),
            Pose {
                o: from,
                x: across,
                y: along,
                z: v3::scale(over, 1.0),
            },
            826,
        ));
        // the hand: its axes from hanging along the arm to flat on the floor
        let ahead = v3::unit([along[0], 0.0, along[2]]);
        let side = v3::unit(v3::cross([0.0, 1.0, 0.0], ahead));
        let f = self.flat;
        let fingers = v3::unit(v3::add(v3::scale(along, 1.0 - f), v3::scale(ahead, f)));
        let x = v3::unit(v3::add(side, v3::scale(fingers, -v3::dot(side, fingers))));
        let palm = Pose {
            o: hand,
            x,
            y: fingers,
            z: v3::cross(x, fingers),
        };
        for (faces, at, turn, seed) in hand_parts() {
            out.add(Solid::new(
                faces,
                palm.moved(at).rolled(turn),
                Box::new(move |s: &Spot| {
                    let v = s.bright(seed);
                    s.stone(if s.part == BEVEL { v + 0.05 } else { v })
                }),
            ));
        }
        out
    }

    /// Where its arm is drawn among the balls: over all of them once the hand is out over the ring.
    pub fn arm_depth(&self, cam: &Cam) -> f64 {
        let d = cam.depth(&[self.hand])[0];
        if self.hand[2] > -4.4 { d - 3.0 } else { d + 0.4 }
    }
}

/// One of its eyes, a trombone's valve: a round cap, four spokes, and the light in the middle.
fn eye(s: &Spot, x: f64, y: f64, d: f64, lit: f64, foe: V3, v: f64) -> V3 {
    if d > 0.25 {
        return s.stone(v + 0.12);
    }
    let core = 0.13 + 0.05 * lit;
    if d < core {
        let glow = mix(foe, [255.0; 3], 0.55 * (1.0 - d / core));
        return mix(s.stone(0.3), glow, lit);
    }
    let spoke = x.abs() < 0.032 || y.abs() < 0.032;
    let base = s.stone(if spoke { v - 0.05 } else { 0.16 });
    mix(base, foe, 0.55 * lit * (1.0 - (d - core) / (0.25 - core)).max(0.0))
}

/// The hand's blocks, its palm round the origin, fingers toward y, its back toward z: each where, how turned, its seed.
fn hand_parts() -> Vec<(Vec<stone::Face>, V3, f64, u64)> {
    let palm = [
        [-0.62, -0.72],
        [0.62, -0.72],
        [0.84, -0.35],
        [0.86, 0.42],
        [0.62, 0.68],
        [-0.62, 0.68],
        [-0.86, 0.42],
        [-0.84, -0.35],
    ];
    let mut out = vec![(plate(&palm, 0.46, 0.1), [0.0, 0.0, 0.46], 0.0, 830)];
    for i in 0..4 {
        let u = f64::from(i) - 1.5;
        let turn = 0.13 * u;
        let long = 0.5 - 0.05 * u * u;
        let (s, c) = (dmath::sin(turn), dmath::cos(turn));
        let root = [0.43 * u, 0.6, 0.2];
        for (part_, far, thick) in [(0, long, 0.2), (1, 2.55 * long, 0.16)] {
            out.push((
                block([0.185 - 0.015 * f64::from(part_), long * 0.82, thick], 0.07),
                [root[0] + s * far, root[1] + c * far, root[2] - 0.05 * f64::from(part_)],
                turn,
                831 + (2 * i + part_) as u64,
            ));
        }
    }
    // the thumb
    for (at, turn, long) in [([-1.0, 0.0, 0.18], -0.85, 0.42), ([-1.42, 0.42, 0.14], -0.5, 0.34)] {
        out.push((block([0.21, long, 0.18], 0.07), at, turn, 845));
    }
    out
}

/// How far a point of the floor, seen from the palm (x to its side, y along its fingers), is from the hand's outline.
fn print(x: f64, y: f64) -> f64 {
    let bar = |ax: f64, ay: f64, bx: f64, by: f64, r: f64| {
        let (dx, dy) = (bx - ax, by - ay);
        let u = (((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        let (ex, ey) = (x - ax - dx * u, y - ay - dy * u);
        (ex * ex + ey * ey).sqrt() - r
    };
    let mut d = ((x.abs() - 0.62).max(0.0).powi(2) + (y.abs() - 0.5).max(0.0).powi(2)).sqrt() - 0.24;
    for i in 0..4 {
        let u = f64::from(i) - 1.5;
        let (s, c) = (dmath::sin(0.13 * u), dmath::cos(0.13 * u));
        let far = 1.65 * (1.0 - 0.1 * u * u);
        d = d.min(bar(0.43 * u, 0.5, 0.43 * u + s * far, 0.5 + c * far, 0.2));
    }
    d.min(bar(-0.75, -0.2, -1.6, 0.68, 0.22))
}

impl Run {
    fn beat_at(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }

    pub fn shows(&self, t: f64, t_end: f64) -> bool {
        t >= self.t0 && t < (self.t0 + (END + 0.6) * self.beat).min(t_end + 0.8)
    }

    /// Whether the fighter is marble for it.
    pub fn marble(&self, t: f64) -> f64 {
        let b = self.beat_at(t);
        part(0.0, 0.3, b) * (1.0 - part(SLAM + 0.3, SLAM + 0.7, b))
    }

    /// How far the arena's light on the ring is down for it, 0 to 1.
    pub fn dim(&self, t: f64, t_end: f64) -> f64 {
        let b = self.beat_at(t);
        part(0.0, 1.5, b) * (1.0 - part(SLAM - 0.05, SLAM + 0.05, b)) * (1.0 - part(t_end - 0.3, t_end, t))
    }

    /// When the enemy laughs at it: 0 to 1 through HA HA, else nothing.
    pub fn laughs(&self, t: f64) -> Option<f64> {
        let b = self.beat_at(t);
        (self.rock.is_some() && (4.55..5.6).contains(&b)).then_some((b - 4.55) / 1.05)
    }

    /// Where its hand will come down.
    fn spot(&self, foe: W2) -> W2 {
        self.slam.map(|s| s.1).or(self.nod.map(|n| n.1)).unwrap_or(foe)
    }

    /// How the giant holds itself at `t`; `foe` is where the enemy is.
    pub fn giant(&self, t: f64, foe: W2, t_end: f64) -> Giant {
        let b = self.beat_at(t);
        // up in four steps, on its four footfalls
        let mut up = 0.0;
        for i in 0..4 {
            let at = 0.5 * f64::from(i);
            up += 0.25 * spring(part(at, at + 0.3, b));
        }
        let leave = (self.t0 + (SLAM + HELD + 0.55) * self.beat).min(t_end);
        let away = part(leave, leave + 0.6, t);
        up *= 1.0 - away * away;
        // the first row: forward, back, still; the second wakes it
        let since = b - ROCK;
        let mut lean = 0.0;
        if self.rock.is_some() && since >= 0.0 {
            lean += 0.2 * dmath::exp(-2.4 * since) * dmath::sin(5.2 * since);
        }
        let woke = part(ROW2_END - 0.15, ROW2_END + 0.2, b);
        lean += 0.09 * spring(woke);
        let to = scene::to_world(foe[0], foe[1], 0.0);
        let look = (to[0] / 2.5).clamp(-1.0, 1.0);
        // one nod
        let nod = part(NOD - 0.12, NOD + 0.08, b) - part(NOD + 0.14, NOD + 0.36, b);
        let hit = part(SLAM - 0.28, SLAM, b);
        let home = ss(SLAM + HELD, SLAM + HELD + HOME, b);
        lean += 0.13 * hit * (1.0 - home);
        let bow = 0.1 + 0.5 * nod + 0.04 * hit * (1.0 - home) + 0.7 * part(SLAM + HELD + 0.2, SLAM + HELD + 0.6, b);
        let mut g = Giant {
            up,
            lean,
            bow,
            eyes: woke * (1.0 - 0.8 * part(SLAM + HELD, SLAM + HELD + 0.6, b)),
            look: look * woke,
            hand: [0.0; 3],
            flat: 0.0,
        };
        let rest = g.rest();
        let spot = self.spot(foe);
        let over = scene::to_world(spot[0], spot[1], 0.0);
        // up beside its head, out over the spot, and down
        let ready = [rest[0] + 0.5, rest[1] + 2.1, rest[2] + 0.4];
        let lift = ss(ROW2_END, NOD, b);
        let reach = ss(NOD, SLAM - 0.2, b);
        let fall = part(SLAM - 0.2, SLAM, b);
        let mut h = v3::add(rest, v3::scale(v3::sub(ready, rest), lift));
        let above = [over[0], 3.4, over[2] - 0.3];
        h = v3::add(h, v3::scale(v3::sub(above, h), reach));
        h[1] += (0.02 - h[1]) * fall * fall;
        h[2] += 0.3 * fall;
        if b >= SLAM {
            let knock = 0.12 * (1.0 - part(SLAM, SLAM + 0.3, b)) * dmath::sin(PI * part(SLAM, SLAM + 0.3, b));
            h = [over[0], 0.02 + knock, over[2]];
            let mid = [0.5 * (h[0] + rest[0]), 2.4, 0.5 * (h[2] + rest[2])];
            // home over the ropes
            let (p, q) = (
                v3::add(h, v3::scale(v3::sub(mid, h), home)),
                v3::add(mid, v3::scale(v3::sub(rest, mid), home)),
            );
            h = v3::add(p, v3::scale(v3::sub(q, p), home));
        }
        g.hand = h;
        g.flat = reach * (1.0 - home);
        g
    }

    /// The hand's shadow on the floor, hunting the enemy until the nod; and the print it leaves.
    pub fn paint(&self, col: &mut [V3], c: &CanvasCtx<'_>, foe_at: W2, foe: V3, t_end: f64) {
        let b = self.beat_at(c.t);
        let end = part(t_end, t_end + 0.3, c.t);
        if !(ROW2_END - 0.1..END + 0.8).contains(&b) || end >= 1.0 {
            return;
        }
        let spot = self.spot(foe_at);
        let at = if self.nod.is_some_and(|n| c.t >= n.0) { spot } else { foe_at };
        let down = b >= SLAM;
        let k = if down {
            1.0 - part(END, END + 0.8, b)
        } else {
            part(ROW2_END - 0.1, NOD, b)
        } * (1.0 - end);
        let locked = b >= NOD;
        // its axes on the floor: fingers away from the giant
        let from = [0.0, BACK + 1.2];
        let w = scene::to_world(at[0], at[1], 0.0);
        let d = [w[0] - from[0], w[2] - from[1]];
        let n = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-6);
        let (fy, fx) = ([d[0] / n, d[1] / n], [d[1] / n, -d[0] / n]);
        let grow = if down { 1.0 } else { 1.25 - 0.25 * part(NOD, SLAM, b) };
        for j in 0..c.sxp.len() {
            let q = scene::to_world(c.sxp[j] - at[0], c.szp[j] - at[1], 0.0);
            let (x, y) = ((q[0] * fx[0] + q[2] * fx[1]) / grow, (q[0] * fy[0] + q[2] * fy[1]) / grow);
            if x.abs() > 2.4 || y.abs() > 2.9 {
                continue;
            }
            let d = print(x, y);
            if d > 0.2 {
                continue;
            }
            if d < 0.0 {
                let dark = if down {
                    // pressed into the floor: its far wall in shadow
                    let wall = print(x, y - 0.12);
                    if wall > 0.0 { 0.8 } else { 0.55 }
                } else {
                    0.35 + 0.35 * part(ROW2_END, SLAM, b)
                };
                col[j] = mix(col[j], INK, dark * k);
            }
            let line = 1.0 - part(0.03, 0.075, d.abs());
            let a = if locked && !down {
                line.max(0.3 * (1.0 - part(0.0, 0.2, d.abs())))
            } else if down {
                0.6 * line * (1.0 - part(SLAM, SLAM + 0.8, b))
            } else {
                0.35 * line
            };
            col[j] = mix(col[j], foe, a * k);
        }
    }

    /// The slam: when, where, how it hit; and the rock.
    pub fn slammed(&self) -> Option<(f64, W2, i64)> {
        self.slam
    }

    /// Seconds from its start to the slam.
    pub fn wait(&self) -> f64 {
        SLAM * self.beat
    }

    /// How brightly its eyes flare at `t`: at the nod.
    pub fn flare(&self, t: f64) -> f64 {
        let b = self.beat_at(t);
        part(NOD - 0.1, NOD + 0.1, b) * (1.0 - 0.6 * part(SLAM, SLAM + 0.8, b)) * (1.0 - part(SLAM + 0.8, SLAM + 1.4, b))
    }
}

/// What the victory uses: whether a run ended before its hand came down.
pub fn never_came(runs: &[Run], p: &PictureCtx) -> bool {
    runs.iter().all(|r| r.slam.is_none_or(|s| s.0 > p.t_ko))
}
