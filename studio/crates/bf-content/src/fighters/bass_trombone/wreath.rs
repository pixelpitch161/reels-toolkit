//! CONDOLENCES. (`bf_sim::brain::btrombone::wreath`) in the picture: a funeral wreath of stone leaves and four pale lilies,
//! their hearts in the enemy's colour, thrown like a quoit. It sails over in a high arc, its ring of shadow under the enemy, comes
//! down round it, wobbles like a coin on a table, lower and faster, stops dead with one side still up, and claps flat.
//! The enemy drags it about until it bursts into its leaves. On a corner post it hangs like a hoop at a fair.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;
use bf_picture::scene::{self, R_BALL};

use super::row::LINE;
use super::stone::{self, BEVEL, Block, Face, INK, Pose, Solid, Spot, W2, block, mix, part, plate, round, ss, v3};
use super::vfx;

// ------------------------------------------------------------------ the engine's numbers (keep in step)

const RING: f64 = 1.22;
const LEAF: f64 = 0.38;
const CHASE_V: f64 = 4.0;
/// Beats from its start to the landing.
const LAND: f64 = 2.0;

// ------------------------------------------------------------------ the picture's

/// Leaves round the ring, in two rows, and flowers.
const LEAVES: usize = 12;
const FLOWERS: usize = 4;
/// How high it flies, and how far it leans over as it lands, and holds still before the clap (radians).
const HIGH: f64 = 3.1;
const LEAN: f64 = 0.72;
const HOLD: f64 = 0.32;
/// Seconds its pieces fly when it bursts.
const BURST: f64 = 0.75;

/// One wreath.
#[derive(Clone, Debug)]
pub struct Run {
    t0: f64,
    beat: f64,
    t_lock: f64,
    t_land: f64,
    from: W2,
    /// The shadow's way, sixty times a second from `t0`.
    slid: Vec<W2>,
    ring: Option<(f64, W2, bool)>,
    /// It came down: when, where, 0 missed 1 round the enemy 2 its rim 3 a post.
    clonk: Option<(f64, W2, i64)>,
    bumps: Vec<f64>,
    clap: Option<(f64, bool)>,
    done: Option<f64>,
    /// When it bursts if nothing stops it.
    t_end: f64,
    /// Which telling it is, and when another wreath came down on top of it.
    telling: usize,
    second: Option<f64>,
    seed: u64,
}

/// Reads one event into the wreaths.
pub fn read(runs: &mut Vec<Run>, e: &Event) {
    let t = e.t;
    if e.kind == "gs_wreath" {
        let (t_lock, t_land) = (e.f(4), e.f(5));
        runs.push(Run {
            t0: t,
            beat: ((t_land - t) / LAND).max(0.05),
            t_lock,
            t_land,
            from: [e.f(8), e.f(9)],
            slid: Vec::new(),
            ring: None,
            clonk: None,
            bumps: Vec::new(),
            clap: None,
            done: None,
            t_end: e.f(7),
            telling: e.i(3).max(0) as usize,
            second: None,
            seed: 11 + 31 * e.i(3).max(0) as u64,
        });
        return;
    }
    let Some(r) = runs.last_mut().filter(|r| r.done.is_none()) else {
        return;
    };
    match e.kind.as_str() {
        "gs_ring" => r.ring = Some((t, [e.f(3), e.f(4)], e.i(5) == 1)),
        "gs_clonk" => r.clonk = Some((t, [e.f(3), e.f(4)], e.i(5))),
        "gs_bump" => r.bumps.push(t),
        "gs_second" => r.second = Some(t),
        "gs_clap" => r.clap = Some((t, e.i(5) == 1)),
        "gs_wdone" => r.done = Some(t),
        _ => {}
    }
}

/// How it lies at a moment.
#[derive(Clone, Copy, Debug)]
struct Lie {
    at: W2,
    /// Its middle's height; how far it leans, toward which side; how far it has turned about itself.
    y: f64,
    lean: f64,
    to: f64,
    spin: f64,
    /// Its size, 1 whole.
    size: f64,
    /// Seconds since it burst.
    burst: Option<f64>,
}

/// A piece of the wreath in its own axes: where on the ring, and what.
struct Piece {
    faces: Vec<Face>,
    pose: Pose,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Leaf,
    Flower,
}

fn lerp(a: W2, b: W2, u: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}

/// The pieces of a whole wreath, flat round the origin (y up).
fn pieces() -> Vec<Piece> {
    // a leaf: blunt and thick, as they are cut in stone
    let leaf = [
        [-0.36, -0.07],
        [-0.16, -0.2],
        [0.14, -0.2],
        [0.33, -0.06],
        [0.33, 0.06],
        [0.14, 0.2],
        [-0.16, 0.2],
        [-0.36, 0.07],
    ];
    let mut out = Vec::new();
    let flat = |a: f64, r: f64, turn: f64, tip: f64, y: f64| {
        // z up; x along the ring, turned out of it by `turn`, its outer tip a little up
        let out = [dmath::cos(a), 0.0, dmath::sin(a)];
        let along = [-dmath::sin(a), 0.0, dmath::cos(a)];
        let x = v3::add(v3::scale(along, dmath::cos(turn)), v3::scale(out, dmath::sin(turn)));
        let up = v3::unit(v3::add([0.0, 1.0, 0.0], v3::scale(x, -tip)));
        let x = v3::unit(v3::add(x, [0.0, tip, 0.0]));
        Pose {
            o: v3::add(v3::scale(out, r), [0.0, y, 0.0]),
            x,
            y: v3::cross(up, x),
            z: up,
        }
    };
    for i in 0..LEAVES {
        let a = TAU * i as f64 / LEAVES as f64;
        for (turn, r, y) in [(0.62, RING + 0.12, 0.2), (-0.62, RING - 0.12, 0.17)] {
            let b = a + if turn > 0.0 { 0.0 } else { 0.5 * TAU / LEAVES as f64 };
            out.push(Piece {
                faces: plate(&leaf, 0.27, 0.07),
                pose: flat(b, r, turn, 0.24, y),
                kind: Kind::Leaf,
            });
        }
    }
    for i in 0..FLOWERS {
        let a = TAU * (i as f64 + 0.35) / FLOWERS as f64 + 0.5 * PI;
        out.push(Piece {
            faces: plate(&round(0.3, 10, 0.0), 0.2, 0.08),
            pose: flat(a, RING, 0.0, 0.0, 0.4),
            kind: Kind::Flower,
        });
    }
    out
}

impl Run {
    /// Works out the shadow's way from where the balls were, by the engine's rule.
    pub fn slide(&mut self, p: &PictureCtx, k: usize) {
        const DT: f64 = 1.0 / 60.0;
        let end = self.ring.map_or(self.t_lock, |r| r.0).min(p.t_ko);
        let n = (((end - self.t0) / DT).ceil().max(0.0)) as usize + 1;
        let mut at = self.from;
        self.slid = (0..n)
            .map(|i| {
                let foe = p.run.p(p.sim_i(self.t0 + i as f64 * DT), 1 - k);
                let q = [foe[0] - at[0], foe[1] - at[1]];
                let d = (q[0] * q[0] + q[1] * q[1]).sqrt();
                if d > 1e-9 {
                    at = lerp(at, foe, (CHASE_V * DT / d).min(1.0));
                }
                at
            })
            .collect();
        if let (Some((_, to, _)), Some(&last)) = (self.ring, self.slid.last()) {
            let n = self.slid.len().max(2) as f64 - 1.0;
            for (i, q) in self.slid.iter_mut().enumerate() {
                let u = (i as f64 / n) * (i as f64 / n);
                *q = [q[0] + (to[0] - last[0]) * u, q[1] + (to[1] - last[1]) * u];
            }
        }
    }

    pub fn shows(&self, t: f64) -> bool {
        t >= self.t0 && t < self.gone() + BURST
    }

    /// When it bursts.
    fn gone(&self) -> f64 {
        self.done.unwrap_or(self.t_end)
    }

    /// Where its shadow is at `t`, before it lands.
    fn shadow_at(&self, t: f64) -> W2 {
        if let Some((_, at, _)) = self.ring.filter(|r| t >= r.0) {
            return at;
        }
        let i = ((t - self.t0) * 60.0).max(0.0) as usize;
        self.slid
            .get(i.min(self.slid.len().saturating_sub(1)))
            .copied()
            .unwrap_or(self.from)
    }

    /// When it came down round the enemy (or the second one did), where, and what its sender says.
    pub fn caught(&self) -> Option<(f64, W2, &'static str)> {
        let (t, at, _) = self.clonk.filter(|c| c.2 == 1)?;
        match self.telling {
            0 => Some((t, at, "SO SORRY.")),
            1 => Some((t, at, "STILL SORRY.")),
            _ => self.second.map(|t| (t, at, "SO, SO SORRY.")),
        }
    }

    /// The second wreath at `t`, once the first lies as `l`: down out of the sky, and leaning on it the other way.
    fn over(&self, t: f64, l: &Lie) -> Option<Lie> {
        let t2 = self.second?;
        let from = t2 - 0.75 * self.beat;
        if t < from {
            return None;
        }
        let since = (t - t2) / self.beat;
        let clapped = self.clap.is_some_and(|c| t >= c.0);
        let fall = part(from, t2, t);
        Some(Lie {
            y: if since < 0.0 {
                HIGH + 1.2 - (HIGH + 1.2 - (l.y + 0.62)) * fall * fall
            } else if clapped {
                0.4
            } else {
                // it bounces on the first and settles
                l.y + 0.42 + 0.2 * dmath::exp(-2.2 * since)
            },
            lean: if clapped {
                0.0
            } else if since < 0.0 {
                0.25
            } else {
                0.75 * l.lean
            },
            to: l.to + PI + if since < 0.0 { 2.0 * since } else { 0.0 },
            spin: l.spin + 0.6,
            ..*l
        })
    }

    fn on_post(&self) -> bool {
        self.ring.is_some_and(|r| r.2)
    }

    /// Whether it hangs on the near corner's post, which is drawn after everything in the ring.
    pub fn on_front_post(&self, t: f64) -> bool {
        self.on_post() && t >= self.t_land - 0.1 && self.ring.is_some_and(|r| r.1[0] > 0.0 && r.1[1] > 0.0)
    }

    /// How it lies at `t`; `foe` is where the enemy is, `t_end` when everything goes at the fight's end.
    fn lie(&self, t: f64, foe: W2, t_end: f64) -> Option<Lie> {
        let gone = self.gone().min(t_end);
        if t < self.t0 || t > gone + BURST {
            return None;
        }
        let burst = (t >= gone).then_some(t - gone);
        let b = (t - self.t0) / self.beat;
        let seed = 0.7 * (self.seed % 7) as f64;
        if t < self.t_land {
            // out of the ball, up and over, turning flat like a quoit, and down with a rush
            let u = part(0.1, LAND - 0.35, b);
            let at = lerp(self.from, self.shadow_at(t), ss(0.0, 1.0, u));
            let up = 0.9 + (HIGH - 0.9) * dmath::sin(0.5 * PI * part(0.0, 1.2, b));
            let fall = part(1.45, LAND, b);
            let rest = if self.on_post() { 1.3 } else { 0.1 };
            return Some(Lie {
                at,
                y: up + (rest - up) * fall * fall,
                lean: 0.34 * (1.0 - fall * 0.6) * dmath::sin(1.1 * PI * u + 0.4),
                to: 2.6 + 1.3 * b,
                spin: -5.2 * b + seed,
                size: 0.25 + 0.75 * ss(0.0, 0.5, b),
                burst,
            });
        }
        let spin = -5.2 * LAND + seed;
        let since = (t - self.t_land) / self.beat;
        let (at0, how) = self.clonk.map_or((self.shadow_at(t), 0), |c| (c.1, c.2));
        let mut l = Lie {
            at: at0,
            y: 0.0,
            lean: 0.0,
            to: 2.6 + 1.3 * LAND,
            spin,
            size: 1.0,
            burst,
        };
        match how {
            3 => {
                // round the post: it spins down it, slower and slower, and hangs askew
                let u = part(0.0, 1.4, since);
                l.y = 1.3 - 0.75 * (1.0 - (1.0 - u) * (1.0 - u));
                l.lean = 0.42 - 0.1 * u + 0.16 * (1.0 - u) * dmath::sin(9.0 * since);
                l.to += 7.0 * (1.0 - (1.0 - u) * (1.0 - u));
                l.spin = spin - 4.0 * (1.0 - (1.0 - u) * (1.0 - u));
            }
            1 => {
                // the coin: each bump is the side that is down passing round, lower and faster
                let bumps = self.bumps.partition_point(|&x| x <= t);
                let (prev, next) = (
                    if bumps == 0 { self.t_land } else { self.bumps[bumps - 1] },
                    self.bumps.get(bumps).copied(),
                );
                let frac = next.map_or(0.0, |n| part(prev, n, t));
                let turns = bumps as f64 + frac;
                let last = self.bumps.last().map_or(2.3, |b| (b - self.t_land) / self.beat);
                let u = part(0.0, last, since);
                l.lean = LEAN + (HOLD - LEAN) * u;
                l.to += 2.5 * turns;
                l.spin = spin - 0.25 * turns;
                if let Some((tc, _)) = self.clap.filter(|c| t >= c.0 - 0.07) {
                    l.lean *= 1.0 - part(tc - 0.07, tc, t);
                    if t >= tc {
                        l.at = foe;
                        l.lean = 0.0;
                    }
                }
                l.y = RING * dmath::sin(l.lean);
            }
            _ => {
                // flat on the floor after a rattle
                let u = part(0.0, 0.9, since);
                l.lean = 0.3 * (1.0 - u) * dmath::sin(14.0 * since).abs();
                l.to += 5.0 * since.min(0.9);
                l.y = RING * dmath::sin(l.lean);
            }
        }
        Some(l)
    }

    /// Its ring of shadow on the floor, painted onto the lit canvas.
    pub fn paint(&self, col: &mut [V3], c: &CanvasCtx<'_>, foe: V3, t_end: f64) {
        let t = c.t;
        let to = self.clonk.map_or(self.t_land, |c| c.0).min(t_end) + 0.05;
        if t < self.t0 || t > to {
            return;
        }
        let at = self.shadow_at(t);
        let near = part(self.t0, self.t_land, t);
        let locked = self.ring.is_some_and(|r| t >= r.0);
        let k = part(self.t0, self.t0 + 0.15, t) * (1.0 - part(to - 0.05, to, t));
        let wide = LEAF * (1.35 - 0.35 * near);
        for (j, px) in col.iter_mut().enumerate() {
            let q = [c.sxp[j] - at[0], c.szp[j] - at[1]];
            let r = (q[0] * q[0] + q[1] * q[1]).sqrt();
            let d = (r - RING).abs() - wide;
            if d > 0.12 {
                continue;
            }
            if d < 0.0 {
                let dark = (0.35 + 0.4 * near) * (1.0 - part(-0.1, 0.0, d) * 0.6);
                *px = mix(*px, INK, dark * k);
            }
            // scalloped with leaves; the edge in the enemy's colour once it has locked
            let line = if d.abs() < LINE { 1.0 } else { 0.0 };
            let ang = dmath::atan2(q[1], q[0]);
            let dash = if locked {
                1.0
            } else {
                0.45 + 0.35 * dmath::cos(13.0 * ang - 9.0 * t).signum()
            };
            *px = mix(*px, foe, line * dash * k);
        }
    }

    /// Its stones at `t`, or none.
    pub fn block<'a>(&self, t: f64, foe_at: W2, foe: V3, t_end: f64) -> Option<(Block<'a>, W2, f64)> {
        let l = self.lie(t, foe_at, t_end)?;
        let mut out = Block::new();
        self.ring_of(&mut out, &l, foe, self.seed);
        if let Some(l2) = self.over(t, &l) {
            self.ring_of(&mut out, &l2, foe, self.seed + 400);
        }
        Some((out, l.at, l.y))
    }

    /// One whole wreath that lies as `l`.
    fn ring_of(&self, out: &mut Block<'_>, l: &Lie, foe: V3, of: u64) {
        // the whole ring's own axes: turned, then leaning over toward `to`
        let axis = [dmath::cos(l.to), 0.0, dmath::sin(l.to)];
        let turn = |v: V3| {
            let s = v3::add(
                v3::scale([v[0], 0.0, v[2]], dmath::cos(l.spin)),
                v3::scale([-v[2], 0.0, v[0]], dmath::sin(l.spin)),
            );
            let v = [s[0], v[1], s[2]];
            // about `axis` by `lean`
            let (c, sn) = (dmath::cos(l.lean), dmath::sin(l.lean));
            let dot = v3::dot(v, axis) * (1.0 - c);
            let cross = v3::cross(axis, v);
            v3::add(v3::add(v3::scale(v, c), v3::scale(cross, sn)), v3::scale(axis, dot))
        };
        let mid = scene::to_world(l.at[0], l.at[1], l.y);
        for (i, p) in pieces().into_iter().enumerate() {
            let mut o = v3::add(mid, v3::scale(turn(p.pose.o), l.size));
            let (mut x, mut y, mut z) = (turn(p.pose.x), turn(p.pose.y), turn(p.pose.z));
            let seed = of + i as u64;
            if let Some(s) = l.burst {
                // every piece for itself: out, up, over, and into the floor
                let way = v3::unit(v3::sub(o, mid));
                let v = 2.2 + 2.0 * vfx::rnd(seed, 1);
                let up = 2.4 + 2.2 * vfx::rnd(seed, 2);
                let s2 = s * (1.0 - 0.25 * s);
                o = v3::add(o, v3::scale(way, v * s2));
                o[1] += up * s - 0.5 * 11.0 * s * s;
                let a = (6.0 + 6.0 * vfx::rnd(seed, 3)) * s;
                let pose = Pose { o, x, y, z }.tipped(a);
                (x, y, z) = (pose.x, pose.y, pose.z);
            }
            let k = l.size;
            let pose = Pose {
                o,
                x: v3::scale(x, k),
                y: v3::scale(y, k),
                z: v3::scale(z, k),
            };
            let kind = p.kind;
            out.add(Solid::new(
                p.faces,
                pose,
                Box::new(move |s: &Spot| {
                    let v = s.bright(seed);
                    match kind {
                        Kind::Leaf => {
                            // its rib
                            let rib = if s.part != BEVEL && s.q[1].abs() < 0.03 {
                                0.2
                            } else {
                                0.0
                            };
                            s.stone(0.74 * v - rib)
                        }
                        Kind::Flower => {
                            // five petals round a heart
                            let r = (s.q[0] * s.q[0] + s.q[1] * s.q[1]).sqrt();
                            if r < 0.1 {
                                return s.painted(foe, v + 0.1);
                            }
                            let gap = dmath::cos(5.0 * dmath::atan2(s.q[1], s.q[0])) < -0.72;
                            s.stone(if gap { 0.3 } else { (v + 0.2).max(0.8) })
                        }
                    }
                }),
            ));
        }
    }

    /// Where it is drawn among the balls: just before the one it goes round, so that the balls hide its far side and
    /// its near side hides them.
    pub fn depth(&self, cam: &Cam, at: W2, y: f64) -> f64 {
        cam.depth(&[scene::to_world(at[0], at[1], R_BALL.max(y))])[0] - 0.05 - if y > 0.9 { 0.8 } else { 0.0 }
    }

    /// The moments it throws up dust: its landing, its bumps, its clap and its burst, with how hard and where it lies
    /// on the floor (an angle, or all round).
    pub fn thumps(&self) -> Vec<(f64, W2, f64, Option<f64>)> {
        let mut out = Vec::new();
        let Some((t, at, how)) = self.clonk else { return out };
        if how != 3 {
            out.push((t, at, 1.0, None));
        }
        for (i, &tb) in self.bumps.iter().enumerate() {
            out.push((tb, at, 0.35, Some(2.6 + 1.3 * LAND + 2.5 * (i + 1) as f64)));
        }
        if let Some(t2) = self.second {
            out.push((t2, at, 1.0, None));
        }
        if let Some((tc, _)) = self.clap {
            out.push((tc, at, 1.4, None));
        }
        out
    }
}

/// How far the wreath's stones lie from its middle, for the dust.
pub const OUT: f64 = RING + LEAF;

/// The stones of a burst monument and the like: `n` rough blocks round `at`, flying since `s` seconds.
pub fn rubble<'a>(b: &mut Block<'a>, at: V3, way: V3, n: usize, size: f64, s: f64, seed: u64) {
    for i in 0..n {
        let r = |j: u64| vfx::rnd(seed + i as u64 * 17, j);
        let a = TAU * (i as f64 + r(0)) / n as f64;
        let side = [dmath::cos(a), 0.0, dmath::sin(a)];
        let v = v3::add(v3::scale(side, 1.0 + 1.8 * r(1)), v3::scale(way, 1.2 + 2.6 * r(2)));
        let drag = s * (1.0 - 0.22 * s);
        let mut o = v3::add(at, v3::add(v3::scale(side, 0.35), v3::scale(v, drag)));
        o[1] += (1.6 + 3.0 * r(3)) * s - 0.5 * 11.0 * s * s;
        let k = size * (0.6 + 0.7 * r(4));
        let faces = block([k, 0.7 * k, 0.8 * k], 0.25 * k);
        let pose = Pose {
            o,
            x: [1.0, 0.0, 0.0],
            y: [0.0, 1.0, 0.0],
            z: [0.0, 0.0, 1.0],
        }
        .spun(6.0 * r(5) + 5.0 * s)
        .tipped(5.0 * r(6) + (4.0 + 7.0 * r(7)) * s);
        b.add(Solid::marble(faces, pose, stone::seed(seed, i)));
    }
}
