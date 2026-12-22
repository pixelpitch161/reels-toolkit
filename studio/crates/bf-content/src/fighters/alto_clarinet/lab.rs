//! What is where on every frame: the fight's events (`bf_sim::brain::alto_clarinet` lists them) read once, and for a time
//! `t` the seats that are out ([`Stage`]: models and where they stand), what is drawn round them, and how the two balls are
//! held (up in a seat, squeezed, swallowed). Everything is worked out from the events and the time alone, so a frame can
//! be drawn on its own.
//!
//! This file does the standard attack, TAKE A SEAT; the specials are `lab/musical.rs`, `lab/reaction.rs` and
//! `lab/giant.rs`.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::ring::PictureCtx;
use bf_picture::ring::state::BallState;
use bf_picture::scene;

use super::mesh::{Mesh, Pose, Turn, add, cross, lerp, mul, sub, unit};
use super::scenes;
use super::seats::{self, Folding, MID, SEAT_H, Sofa};

pub mod giant;
pub mod musical;
pub mod reaction;

pub type W2 = [f64; 2];

// the engine's numbers (bf_sim::brain::alto_clarinet)
pub const FOLDING: usize = 0;
pub const OFFICE: usize = 1;
pub const RECLINER: usize = 2;
pub const SOFA: usize = 3;
const SOFA_HALF: f64 = 0.85;
/// Beats before the WHACK at which a thrown seat leaves.
pub const LET_GO: f64 = 0.35;

/// Straight up.
pub const UP: V3 = [0.0, 1.0, 0.0];
/// How high it holds a seat.
const HAND: f64 = 0.86;
/// How big each seat is while it is carried about, and while it is used.
const CARRY: [f64; 4] = [0.86, 0.80, 0.74, 0.66];
pub const FULL: [f64; 4] = [1.32, 1.28, 1.25, 1.14];
/// The swing: how far back over its head it takes the seat (degrees over the way to the enemy), and where it hits.
const BACK: f64 = 163.0;
const FRONT: f64 = 19.0;
/// Seconds a WHACK hangs in the air.
pub const HANG: f64 = 0.075;

// ------------------------------------------------------------------ small maths

pub fn ss(a: f64, b: f64, x: f64) -> f64 {
    let u = ((x - a) / (b - a)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// 0 at `a`, 1 at `b`, straight.
pub fn part(a: f64, b: f64, x: f64) -> f64 {
    ((x - a) / (b - a)).clamp(0.0, 1.0)
}

/// Up past 1 and back to it.
pub fn pop(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    let v = u - 1.0;
    1.0 + 2.2 * v * v * v + 1.2 * v * v
}

/// A hop's arc: 0, 1 in the middle, 0.
pub fn arc(u: f64) -> f64 {
    let u = u.clamp(0.0, 1.0);
    4.0 * u * (1.0 - u)
}

/// A point of the ring on the floor (or `y` over it) in the world.
pub fn world(p: W2, y: f64) -> V3 {
    scene::to_world(p[0], p[1], y)
}

/// A way of the ring in the world, one long.
pub fn dir(w: W2) -> V3 {
    unit(scene::to_world(w[0], w[1], 0.0))
}

/// A world way in the ring.
pub fn ring_of(w: V3) -> W2 {
    let (x, z) = scene::to_ring(w[0], w[2]);
    [x, z]
}

pub fn mix2(a: W2, b: W2, u: f64) -> W2 {
    [a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u]
}

pub fn dist(a: W2, b: W2) -> f64 {
    dmath::hypot(a[0] - b[0], a[1] - b[1])
}

/// Where fighter `j` is at `t`.
pub fn spot(p: &PictureCtx, j: usize, t: f64) -> W2 {
    p.run.p(p.sim_i(t.min(p.t_ko)), j)
}

/// A seed from an event's time.
pub fn seed(t: f64) -> u64 {
    (t.max(0.0) * 1000.0) as u64
}

// ------------------------------------------------------------------ what a frame shows

/// A model on the stage.
pub struct Piece {
    pub mesh: Mesh,
    pub pose: Pose,
    /// Its outline, pixels.
    pub line: u8,
    /// A colour mixed into it, and how much.
    pub tint: Option<(V3, f64)>,
    /// Whether it throws a shadow.
    pub shadow: bool,
}

/// Something drawn flat over (or under) the seats.
pub enum Mark {
    /// A nine-pointed star where something hits, `u` 0 to 1 of its life, `r` pixels; behind the balls.
    Star { at: V3, r: f64, u: f64, turn: f64 },
    /// Chips flying from a hit, `age` seconds old.
    Chips {
        at: V3,
        age: f64,
        n: u64,
        reach: f64,
        seed: u64,
        col: V3,
    },
    /// Dust along the floor.
    Dust { at: V3, u: f64, r: f64, seed: u64 },
    /// Lines of speed behind something, from `from` to `to`.
    Whip { from: V3, to: V3, a: f64, col: V3 },
    /// A tyre mark on the floor.
    Skid { pts: Vec<W2>, a: f64 },
    /// A chair drawn in dots where one stood.
    Ghost { at: V3, turn: Turn, scale: f64, a: f64 },
    /// A note in the air, `big` times the small one's size.
    Note { at: V3, col: V3, a: f64, big: f64 },
    /// The sign: ALTO! in a red octagon on a pole `tall` units high that stands at `at`, `u` of it up.
    Sign { at: V3, tall: f64, u: f64 },
    /// What sticks out of a ball that is shut in, `r` units wide and `tall` times as high; behind the seats.
    Cheek { at: V3, r: f64, tall: f64, col: V3 },
    /// Where a ball is that is under the covers: its outline in dashes of its own colour.
    Rim { at: V3, r: f64, col: V3, a: f64 },
}

/// A frame's stage.
#[derive(Default)]
pub struct Stage {
    pub pieces: Vec<Piece>,
    pub marks: Vec<Mark>,
}

impl Stage {
    pub fn put(&mut self, mesh: Mesh, pose: Pose, line: u8) {
        self.pieces.push(Piece {
            mesh,
            pose,
            line,
            tint: None,
            shadow: true,
        });
    }

    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty() && self.marks.is_empty()
    }

    /// Whether something stands in front of most of a ball whose middle is at `c`.
    pub fn covers(&self, c: V3) -> bool {
        // from the ring to the camera, and the screen's two axes
        let (eye, up) = ([0.0, 0.848, 0.530], [0.0, 0.530, -0.848]);
        let near = |q: &&Piece| {
            let m = sub(q.pose.at, c);
            m[0] * m[0] + m[1] * m[1] + m[2] * m[2] < 40.0
        };
        let near: Vec<&Piece> = self.pieces.iter().filter(near).collect();
        let hid = [(0.0, 0.0), (0.42, 0.0), (-0.42, 0.0), (0.0, 0.42), (0.0, -0.42)]
            .iter()
            .filter(|(x, y)| {
                let p = add(c, add([*x, 0.0, 0.0], mul(up, *y)));
                near.iter().any(|q| q.mesh.blocks(&q.pose, p, eye))
            })
            .count();
        hid >= 3
    }
}

/// How a ball is held at a time: what a look changes of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hold {
    pub lift: Option<f64>,
    pub sx: Option<f64>,
    pub sy: Option<f64>,
    pub hidden: bool,
    /// Drawn this much nearer than it is.
    pub bias: f64,
    pub scale: Option<f64>,
    /// Drawn here instead of where it is.
    pub at: Option<W2>,
    /// Drawn this much of the way to here (0 to 1).
    pub pull: Option<(W2, f64)>,
}

/// A ball this much smaller has no health ring and no number (`bold::hits`), which would be drawn over whatever stands
/// in front of it.
pub const NO_RING: f64 = 0.945;

impl Hold {
    pub fn up(lift: f64) -> Hold {
        Hold {
            lift: Some(lift),
            ..Hold::default()
        }
    }

    pub fn shaped(mut self, sx: f64, sy: f64) -> Hold {
        self.sx = Some(sx);
        self.sy = Some(sy);
        self
    }

    pub fn put(&self, st: &mut BallState) {
        if let Some(l) = self.lift {
            st.lift = l;
            st.paint_h = None;
        }
        if self.sx.is_some() {
            st.sx = self.sx;
            st.sy = self.sy;
        }
        if self.hidden {
            st.vis = false;
        }
        if self.bias > 0.0 {
            st.air_bias = st.air_bias.max(self.bias);
        }
        if let Some(k) = self.scale {
            st.scale *= k;
        }
        if let Some(at) = self.at {
            st.p = at;
        }
        if let Some((to, u)) = self.pull {
            st.p = mix2(st.p, to, u);
        }
    }
}

/// How a seat is folded, turned, lying back at a moment.
#[derive(Clone, Copy, Debug, Default)]
struct Shape {
    fold: Folding,
    spin: f64,
    castors: f64,
    lie: f64,
    foot: f64,
    sofa: Sofa,
}

fn model(seat: usize, s: &Shape) -> Mesh {
    match seat {
        FOLDING => seats::folding(s.fold),
        OFFICE => seats::office(s.spin, s.castors),
        RECLINER => seats::recliner(s.lie, s.foot),
        _ => seats::sofa(s.sofa),
    }
}

/// The folding chair as it is carried: folded flat.
const FLAT: Folding = Folding {
    shut: 1.0,
    trap: false,
    dents: 0,
    bulge: 0.0,
};

// ------------------------------------------------------------------ the fight's events

/// One attack, as its events tell it.
#[derive(Clone, Debug)]
struct Shot {
    t_wind: f64,
    beat: f64,
    seat: usize,
    rank: usize,
    t_whack: f64,
    new: bool,
    /// The wind-up was called off.
    off: Option<f64>,
    /// Thrown: from, to.
    throw: Option<(f64, W2, W2)>,
    whack: Option<Whack>,
    ride: Option<Ride>,
    out: Option<f64>,
    /// It shut on nothing.
    shut: Option<f64>,
}

#[derive(Clone, Copy, Debug)]
struct Whack {
    t: f64,
    at: W2,
    hit: bool,
    t_plop: f64,
}

#[derive(Clone, Copy, Debug)]
struct Ride {
    t: f64,
    from: W2,
    way: W2,
    to: W2,
    t_out: f64,
}

impl Shot {
    /// When the seat has done with them and goes home.
    fn done(&self) -> Option<f64> {
        [self.off, self.out, self.shut]
            .into_iter()
            .flatten()
            .reduce(f64::min)
            .or_else(|| self.whack.filter(|w| !w.hit).map(|w| w.t + 0.45 * self.beat))
    }
}

/// Everything the look reads off the fight.
#[derive(Clone, Debug, Default)]
pub struct Lab {
    k: usize,
    t0: f64,
    t_ko: f64,
    beat: f64,
    shots: Vec<Shot>,
    pub musicals: Vec<musical::Show>,
    pub rows: Vec<reaction::Show>,
    pub giants: Vec<giant::Show>,
}

/// The two numbers of an event from its data's `i`th on.
pub fn two(e: &Event, i: usize) -> W2 {
    [e.f(3 + i), e.f(4 + i)]
}

impl Lab {
    pub fn read(p: &PictureCtx, k: usize) -> Lab {
        let mine: Vec<&Event> = p
            .rec
            .events
            .iter()
            .filter(|e| e.kind.starts_with("ac_") && e.who() == Some(k))
            .collect();
        let mut shots: Vec<Shot> = Vec::new();
        for e in &mine {
            let t = e.t;
            if e.kind == "ac_wind" {
                let t_whack = e.f(5);
                shots.push(Shot {
                    t_wind: t,
                    beat: (t_whack - t).max(0.05),
                    seat: e.i(3).clamp(0, 3) as usize,
                    rank: e.i(4).max(0) as usize,
                    t_whack,
                    new: e.i(6) != 0,
                    off: None,
                    throw: None,
                    whack: None,
                    ride: None,
                    out: None,
                    shut: None,
                });
                continue;
            }
            let Some(s) = shots.last_mut() else { continue };
            match e.kind.as_str() {
                "ac_off" => s.off = Some(t),
                "ac_throw" => s.throw = Some((t, two(e, 0), two(e, 2))),
                "ac_whack" => {
                    s.whack = Some(Whack {
                        t,
                        at: two(e, 1),
                        hit: e.i(8) != 0,
                        t_plop: e.f(10),
                    });
                }
                "ac_plop" => {
                    s.ride = Some(Ride {
                        t,
                        from: two(e, 1),
                        way: two(e, 3),
                        to: two(e, 5),
                        t_out: e.f(10),
                    });
                }
                "ac_out" => s.out = Some(t),
                "ac_shut" => s.shut = Some(t),
                _ => {}
            }
        }
        // whatever was under way at the K.O. ends there
        let (mut musicals, mut rows, mut giants) = (musical::read(&mine), reaction::read(&mine), giant::read(&mine));
        for end in (musicals.iter_mut().map(|s| &mut s.t_end))
            .chain(rows.iter_mut().map(|s| &mut s.t_end))
            .chain(giants.iter_mut().map(|s| &mut s.t_end))
        {
            *end = end.min(p.t_ko);
        }
        Lab {
            k,
            t0: p.show.grid.t_fight,
            t_ko: p.t_ko,
            beat: p.show.grid.beat,
            shots,
            musicals,
            rows,
            giants,
        }
    }

    /// The attack under way at `t`, or the last one before it.
    fn shot(&self, t: f64) -> Option<(usize, &Shot)> {
        let i = self.shots.partition_point(|s| s.t_wind <= t);
        (i > 0).then(|| (i - 1, &self.shots[i - 1]))
    }

    /// The specials' stretches: when each began and ended.
    fn specials(&self) -> impl Iterator<Item = (f64, f64)> + '_ {
        self.musicals
            .iter()
            .map(|m| (m.t0, m.t_end))
            .chain(self.rows.iter().map(|r| (r.t0, r.t_end)))
            .chain(self.giants.iter().map(|g| (g.t0, g.t_end)))
    }

    /// How much of the seat it carries is out at `t`: it puts it away while a special is on.
    fn carried(&self, t: f64) -> f64 {
        let mut k = pop(part(self.t0 - 0.3, self.t0 + 0.1, t));
        for (a, b) in self.specials() {
            if t >= a && t < b + 0.35 {
                k = k.min((1.0 - part(a, a + 0.14, t)).max(pop(part(b, b + 0.35, t))));
            }
        }
        k
    }

    /// The rank tag to show at `t`: its text and how far in it is (0 to 1).
    pub fn tag(&self, t: f64) -> Option<(&'static str, f64)> {
        let (_, s) = self.shot(t)?;
        if !s.new || s.off.is_some_and(|o| t >= o) {
            return None;
        }
        // the first one waits until FIGHT! has gone (the count-in shows it for 0.85 s)
        let from = s.t_wind.max(self.t0 + 0.85);
        let gone = (s.t_whack + 0.5 * s.beat).max(from + 0.7);
        if t < from || t >= gone {
            return None;
        }
        let text = ["LAST CHAIR", "4TH CHAIR", "3RD CHAIR", "2ND CHAIR"].get(s.rank)?;
        let u = part(from, from + 0.12, t).min(1.0 - part(gone - 0.1, gone, t));
        Some((text, u))
    }

    /// The time to draw at `t`: at the K.O. everything stops until the hit-stop is over.
    fn held(&self, t: f64) -> f64 {
        t.min(self.t_ko - 1e-4)
    }

    /// The same for a floor, which goes on after the hit-stop until it is the ring's again.
    pub fn floor_time(&self, p: &PictureCtx, t: f64) -> f64 {
        if t < p.t_hs {
            self.held(t)
        } else {
            self.t_ko + (t - p.t_hs)
        }
    }

    /// Everything on the stage at `t`.
    pub fn stage(&self, p: &PictureCtx, t: f64) -> Stage {
        let mut out = Stage::default();
        if t >= p.t_hs {
            scenes::stage(p, self.k, t, &mut out);
            return out;
        }
        if t < self.t0 - 0.3 {
            return out;
        }
        let t = self.held(t);
        for m in &self.musicals {
            m.stage(p, self.k, t, &mut out);
        }
        for r in &self.rows {
            r.stage(p, self.k, t, &mut out);
        }
        for g in &self.giants {
            g.stage(p, self.k, t, &mut out);
        }
        self.seat(p, t, &mut out);
        out
    }

    /// Where the seat it carries is at `t` between two attacks: dragged along behind it, never between it and you.
    fn carry(&self, p: &PictureCtx, t: f64, seat: usize) -> Pose {
        let k = self.k;
        let (me, foe) = (spot(p, k, t), spot(p, 1 - k, t));
        let mut d = [0.0, 0.0];
        for i in 1..=5 {
            let q = spot(p, k, (t - 0.07 * f64::from(i)).max(self.t0));
            d[0] += (q[0] - me[0]) * 0.55;
            d[1] += (q[1] - me[1]) * 0.55;
        }
        let gap = dist(me, foe).max(1e-3);
        d[0] += (me[0] - foe[0]) / gap * 0.7;
        d[1] += (me[1] - foe[1]) / gap * 0.7;
        let mut w = dir(d);
        // toward the camera it would hide the ball: round to the side
        if w[2] > 0.05 {
            let side = if w[0].abs() > 0.05 { w[0].signum() } else { 1.0 };
            w = unit([side * (w[0].abs() + 0.8 * w[2]), 0.0, 0.05]);
        }
        let hand = world(me, 0.0);
        let sc = CARRY[seat];
        // not out over the ropes
        let reach = |far: f64| {
            let q = ring_of(add(hand, mul(w, far)));
            let q = q.map(|v| v.clamp(-2.75, 2.75));
            world(q, 0.0)
        };
        match seat {
            FOLDING => {
                // over the shoulder, its feet dragging
                let foot = reach(1.55);
                let y = unit(add(mul(w, -0.62), mul(UP, 0.80)));
                let x = unit(cross(y, w));
                let z = cross(x, y);
                Pose::new(foot, Turn::axes(x, y, z), sc)
            }
            OFFICE => {
                let q = add(reach(1.12), [0.0, 0.03, 0.0]);
                let side = unit(cross(UP, w));
                Pose::new(q, Turn::about(side, -9.0).after(Turn::facing(w)), sc)
            }
            RECLINER => {
                let q = add(reach(1.42), [0.0, 0.05, 0.0]);
                let side = unit(cross(UP, w));
                Pose::new(q, Turn::about(side, -10.0).after(Turn::facing(w)), sc)
            }
            _ => {
                // by one arm, the other one ploughing the floor
                let q = add(reach(1.62), [0.0, 0.22, 0.0]);
                let (x, z) = along(w);
                let side = unit(cross(UP, w));
                Pose::new(q, Turn::about(side, 9.0).after(Turn::axes(x, UP, z)), sc)
            }
        }
    }

    /// The seat of the standard attack at `t`: carried, wound up, swung or thrown, tumbling under them, holding them,
    /// going home.
    fn seat(&self, p: &PictureCtx, t: f64, out: &mut Stage) {
        let k = self.k;
        let on = self.carried(t);
        let shot = self.shot(t);
        let next = shot.map_or(0, |(i, _)| i + 1);
        let coming = self.shots.get(next).map(|s| s.seat);
        let Some((_, s)) = shot else {
            // before its first attack
            let seat = coming.unwrap_or(FOLDING);
            self.hold_out(p, t, seat, on, out);
            return;
        };
        let (seat, b) = (s.seat, s.beat);
        if let Some(done) = s.done()
            && t >= done
        {
            let same = coming.is_none_or(|c| c == seat);
            self.go_home(p, t, s, done, same, coming.unwrap_or(seat), on, out);
            return;
        }
        let (me, foe) = (spot(p, k, t), spot(p, 1 - k, t));
        let toward = |a: W2, z: W2| dir([z[0] - a[0], z[1] - a[1]]);
        let mut shape = Shape {
            fold: FLAT,
            ..Shape::default()
        };
        let t_hit = s.whack.map_or(s.t_whack, |w| w.t);
        if t < t_hit {
            // ---- the wind-up, the swing, the throw
            let v = (t - s.t_wind) / b;
            let e = toward(me, foe);
            if let Some((t_off, from, to)) = s.throw
                && t >= t_off
            {
                let u = part(t_off, s.t_whack, t);
                let pose = thrown(seat, from, to, u, FULL[seat]);
                let tail = pose.of(MID[seat]);
                let back = mul(toward(from, to), -1.1);
                out.marks.push(Mark::Whip {
                    from: add(tail, back),
                    to: tail,
                    a: 0.9,
                    col: [255.0, 252.0, 244.0],
                });
                out.put(model(seat, &shape), pose, 2);
                return;
            }
            let sw = part(0.72, 1.0, v);
            let size = FULL[seat];
            let pose = swing(seat, &self.carry(p, t, seat), me, e, v, size);
            // the swing leaves its track in the air
            if sw > 0.15 {
                let tip = [0.0, seats::TALL, 0.0];
                let at = |v: f64| swung(FOLDING, me, e, swing_deg(v), size).of(tip);
                out.marks.push(Mark::Whip {
                    from: at(v - 0.105),
                    to: at(v),
                    a: 0.8,
                    col: [255.0, 252.0, 244.0],
                });
            }
            shape.sofa.gape = 0.3 * sw;
            let mut pose = pose;
            pose.scale *= on.max(0.0);
            out.put(model(seat, &shape), pose, 2);
            return;
        }
        let Some(w) = s.whack else { return };
        // ---- WHACK
        let (m0, f0) = (spot(p, k, w.t), spot(p, 1 - k, w.t));
        let e = toward(m0, f0);
        let age = t - w.t;
        let hit_pose = match s.throw {
            Some((_, from, to)) => landing(seat, from, to),
            None => swung(seat, m0, e, FRONT + 9.0 * part(0.02, HANG, age), FULL[seat] * 1.1),
        };
        shape.fold.dents = u8::from(w.hit);
        if w.hit {
            let at = add(world(w.at, 0.75), mul(e, 0.35));
            if age < 0.13 {
                out.marks.push(Mark::Star {
                    at,
                    r: 54.0,
                    u: age / 0.13,
                    turn: 0.3 * rnd(seed(w.t), 1),
                });
            }
            if age < 0.45 {
                out.marks.push(Mark::Chips {
                    at,
                    age,
                    n: 9,
                    reach: 46.0,
                    seed: seed(w.t),
                    col: if seat == FOLDING {
                        [196.0, 214.0, 226.0]
                    } else {
                        seats::BRASS
                    },
                });
            }
        }
        if age < HANG || !w.hit {
            // it hangs there (or, on a miss, slaps the floor and lies there)
            let mut pose = hit_pose;
            if w.hit {
                pose.at[1] += 0.05 * (1.0 - age / HANG);
            } else {
                let u = part(0.0, 0.12, age);
                let on = ring_of(pose.of(MID[seat]));
                let floor = floored(seat, on, e);
                pose = pose.toward(&floor, u, MID[seat]);
                if age < 0.3 {
                    out.marks.push(Mark::Dust {
                        at: world(on, 0.0),
                        u: age / 0.3,
                        r: 34.0,
                        seed: seed(w.t),
                    });
                }
            }
            out.put(model(seat, &shape), pose, 2);
            return;
        }
        let ride = s.ride;
        let t_in = ride.map_or(w.t_plop, |r| r.t);
        if t < t_in {
            // ---- it tumbles after them, opens, lands on its feet and slides in under them
            let there = ride.map_or(foe, |r| r.from);
            let way = ride.map_or(ring_of(e), |r| r.way);
            let came = {
                let q = spot(p, 1 - k, t_in - 0.2 * b);
                let d = dist(q, there);
                if d > 0.05 {
                    [(there[0] - q[0]) / d, (there[1] - q[1]) / d]
                } else {
                    way
                }
            };
            let v = part(w.t + HANG, t_in, t);
            let short = [there[0] - came[0] * 1.15, there[1] - came[1] * 1.15];
            let short = short.map(|x| x.clamp(-2.6, 2.6));
            let land = 0.70;
            let u = part(0.0, land, v);
            shape.fold.shut = 1.0 - ss(0.45, 0.72, v);
            let stand = under(seat, short, way);
            let pose = if v < land {
                let side = unit(cross(UP, e));
                fly(&hit_pose, &stand, MID[seat], u, 1.7, side, 1.0)
            } else {
                let q = part(land, 1.0, v);
                let mut pose = under(seat, mix2(short, there, q * q * (3.0 - 2.0 * q)), way);
                // it lands with a bounce on its feet
                pose.at[1] += 0.10 * arc(q * 2.0);
                if q < 0.6 {
                    out.marks.push(Mark::Dust {
                        at: world(short, 0.0),
                        u: q / 0.6,
                        r: 26.0,
                        seed: seed(w.t) + 7,
                    });
                }
                pose
            };
            shape.fold.trap = false;
            out.put(model(seat, &shape), pose, 2);
            return;
        }
        let Some(r) = ride else { return };
        let mut pose = under(seat, r.from, r.way);
        shape.fold.shut = 0.0;
        let v = (t - r.t) / b;
        let end = (r.t_out - r.t) / b;
        // it gives as they drop into it
        let give = arc(part(0.0, 0.3, v)) * 0.06;
        match seat {
            FOLDING => {
                // a creak, and then it snaps up on them
                let creak = 0.10 * ss(0.35, 0.8, v) + 0.02 * dmath::sin(v * 40.0) * ss(0.4, 0.8, v);
                let snap = part(end - 0.16, end - 0.02, v);
                shape.fold.trap = true;
                shape.fold.shut = (creak + (1.0 - creak) * snap * snap).clamp(0.0, 1.0);
                shape.fold.bulge = snap;
                pose.at = world(spot(p, 1 - k, t), 0.0);
            }
            OFFICE => {
                let q = spot(p, 1 - k, t);
                pose.at = world(q, 0.0);
                // two turns on the way, easing out; the castors roll
                let gone = dist(q, r.from) / dist(r.to, r.from).max(0.05);
                shape.spin = 720.0 * (1.0 - (1.0 - gone.min(1.0)) * (1.0 - gone.min(1.0)));
                shape.castors = 260.0 * gone;
                out.marks.push(Mark::Skid {
                    pts: skid(r.from, q, r.way),
                    a: 0.75,
                });
            }
            RECLINER => {
                shape.lie = pop(part(0.35, 0.75, v)) * (1.0 - 0.75 * part(end - 0.08, end, v));
                let out_ = ss(0.55, 0.95, v);
                let coil = ss(end - 0.42, end - 0.16, v);
                shape.foot = (out_ - 0.85 * coil).max(1.25 * part(end - 0.07, end, v));
            }
            _ => {
                let (x, _) = along(dir(r.way));
                let c = [0.5 * (r.from[0] + r.to[0]), 0.5 * (r.from[1] + r.to[1])];
                pose.at = world(c, 0.0);
                let q = spot(p, 1 - k, t);
                let d = [q[0] - c[0], q[1] - c[1]];
                let side = ring_of(x);
                let at = (d[0] * side[0] + d[1] * side[1]) / SOFA_HALF;
                let down = ss(0.10, 0.32, v);
                if down > 0.7 {
                    out.marks.push(Mark::Rim {
                        at: add(world(q, 0.80 * FULL[SOFA]), [0.0, 0.0, 0.1]),
                        r: 0.46,
                        col: p.col[1 - k],
                        a: part(0.7, 1.0, down),
                    });
                }
                shape.sofa = Sofa {
                    lump: Some((at, down * (0.9 + 0.1 * dmath::sin(v * 24.0)))),
                    gape: arc(part(0.0, 0.42, v)),
                    jolt: 0.0,
                    out: if x[0] * dir(r.way)[0] + x[2] * dir(r.way)[2] > 0.0 {
                        1.0
                    } else {
                        -1.0
                    },
                };
            }
        }
        pose.at[1] -= give * 0.4;
        out.put(model(seat, &shape), pose, 2);
    }

    /// The seat it carries, `on` of it out.
    fn hold_out(&self, p: &PictureCtx, t: f64, seat: usize, on: f64, out: &mut Stage) {
        if on < 0.04 {
            return;
        }
        let mut pose = self.carry(p, t, seat);
        let c = pose.of(MID[seat]);
        let me = world(spot(p, self.k, t), 0.6);
        pose = Pose {
            at: lerp(me, c, on.min(1.0)),
            about: MID[seat],
            turn: pose.turn,
            scale: pose.scale * on,
        };
        let v = (t - self.t0) / self.beat;
        let shape = Shape {
            fold: FLAT,
            castors: 90.0 * v,
            spin: 14.0 * dmath::sin(v * 2.4),
            ..Shape::default()
        };
        out.put(model(seat, &shape), pose, 2);
    }

    /// The seat goes back to it: an arc through the air into its hand (or into the ball, when the next one is a
    /// different one, which then comes out).
    #[allow(clippy::too_many_arguments)]
    fn go_home(
        &self,
        p: &PictureCtx,
        t: f64,
        s: &Shot,
        done: f64,
        same: bool,
        coming: usize,
        on: f64,
        out: &mut Stage,
    ) {
        let (k, seat, b) = (self.k, s.seat, s.beat);
        let v = (t - done) / b;
        let after = s.out.is_some_and(|o| o <= done + 1e-9);
        // a beat's rest where it threw them out, so it is seen, then home
        let (stay, way_home) = if after { (0.30, 0.42) } else { (0.0, 0.40) };
        let u = part(stay, stay + way_home, v);
        if after
            && seat == OFFICE
            && let Some(r) = s.ride
            && v < 2.5
        {
            out.marks.push(Mark::Skid {
                pts: skid(r.from, r.to, r.way),
                a: 0.75 * (1.0 - v / 2.5),
            });
        }
        if u >= 1.0 {
            let grown = if same {
                1.0
            } else {
                pop(part(0.0, 0.3, v - stay - way_home))
            };
            self.hold_out(p, t, if same { seat } else { coming }, on.min(grown), out);
            return;
        }
        let mut shape = Shape {
            fold: Folding {
                dents: u8::from(s.whack.is_some_and(|w| w.hit)),
                ..FLAT
            },
            ..Shape::default()
        };
        let from = match (s.ride, s.whack) {
            (Some(r), _) => {
                let mut at = r.to;
                let recoil = dir(r.way);
                let mut pose = under(seat, at, r.way);
                match seat {
                    FOLDING => {
                        // it hops back from the kick, shivering shut
                        shape.fold.trap = true;
                        shape.fold.bulge = (1.0 - v * 8.0).max(0.0);
                        let q = ss(0.0, 0.25, v);
                        at = mix2(
                            r.from,
                            {
                                let w = ring_of(recoil);
                                [r.from[0] - 0.45 * w[0], r.from[1] - 0.45 * w[1]]
                            },
                            q,
                        );
                        pose.at = world(at, 0.22 * arc(q));
                        pose.turn = Turn::about(unit(cross(UP, recoil)), -14.0 * arc(q)).after(pose.turn);
                    }
                    OFFICE => {
                        // the castors have stopped, the chair has not: it pitches forward and rocks back
                        let a = 34.0 * dmath::exp(-7.0 * v) * dmath::cos(v * 14.0);
                        pose = pose.pivot([0.0, 0.0, 0.62]);
                        pose.at = add(pose.at, mul(recoil, 0.62 * FULL[seat]));
                        pose.turn = Turn::about(unit(cross(UP, recoil)), a.max(0.0)).after(pose.turn);
                        shape.spin = 160.0 * ss(0.0, 0.5, v);
                    }
                    RECLINER => {
                        shape.foot = 1.25 - 1.25 * ss(0.10, 0.3, v);
                        shape.lie = 0.25 * (1.0 - ss(0.0, 0.25, v));
                        pose.at = sub(pose.at, mul(recoil, 0.22 * arc(v * 2.4)));
                    }
                    _ => {
                        let c = [0.5 * (r.from[0] + r.to[0]), 0.5 * (r.from[1] + r.to[1])];
                        let (x, _) = along(recoil);
                        pose.at = world(c, 0.0);
                        shape.sofa.jolt = dmath::exp(-5.0 * v) * (0.6 + 0.4 * dmath::cos(v * 22.0));
                        shape.sofa.out = if x[0] * recoil[0] + x[2] * recoil[2] > 0.0 {
                            1.0
                        } else {
                            -1.0
                        };
                    }
                }
                pose
            }
            (None, Some(w)) => {
                let (m0, f0) = (spot(p, k, w.t), spot(p, 1 - k, w.t));
                let e = dir([f0[0] - m0[0], f0[1] - m0[1]]);
                match s.shut {
                    // it slid under nobody
                    Some(ts) => under(seat, spot(p, 1 - k, ts), ring_of(e)),
                    None => {
                        let hit = match s.throw {
                            Some((_, from, to)) => landing(seat, from, to),
                            None => swung(seat, m0, e, FRONT, FULL[seat]),
                        };
                        floored(seat, ring_of(hit.of(MID[seat])), e)
                    }
                }
            }
            _ => {
                // called off in the middle of the wind-up
                let me = spot(p, k, done);
                let foe = spot(p, 1 - k, done);
                swung(seat, me, dir([foe[0] - me[0], foe[1] - me[1]]), BACK, FULL[seat])
            }
        };
        if after && seat == SOFA {
            self.crumbs(s, t, out);
        }
        let mut pose = from;
        if u > 0.0 {
            shape.fold.trap = false;
            let home = if same {
                self.carry(p, t, seat)
            } else {
                Pose::new(world(spot(p, k, t), 0.6), from.turn, 0.12).pivot(MID[seat])
            };
            let me = spot(p, k, t);
            let e = sub(world(me, 0.0), from.of(MID[seat]));
            let axis = unit(cross(UP, [e[0], 0.0, e[2] + 1e-6]));
            let turns = if seat == SOFA { 0.0 } else { 1.0 };
            pose = fly(&from, &home, MID[seat], u, 1.1, axis, turns);
        }
        pose.scale *= on.max(0.02);
        out.put(model(seat, &shape), pose, 2);
    }

    /// What else was in the sofa: three coins and the TV remote, out with them.
    fn crumbs(&self, s: &Shot, t: f64, out: &mut Stage) {
        let (Some(r), Some(t0)) = (s.ride, s.out) else { return };
        let age = t - t0;
        let w = dir(r.way);
        let side = cross(UP, w);
        let from = world(r.to, 0.9);
        for i in 0..4u64 {
            let sd = seed(t0) + i * 13;
            let v = add(
                add(mul(w, 2.4 + 2.2 * rnd(sd, 1)), mul(side, 3.0 * (rnd(sd, 2) - 0.5))),
                mul(UP, 3.4 + 2.4 * rnd(sd, 3)),
            );
            let y = from[1] + v[1] * age - 7.5 * age * age;
            if y < 0.0 {
                continue;
            }
            let at = [from[0] + v[0] * age, y, from[2] + v[2] * age];
            let turn = Turn::about([rnd(sd, 4), 0.3, rnd(sd, 5)], age * (700.0 + 500.0 * rnd(sd, 6)));
            let m = if i == 3 { seats::remote() } else { seats::coin() };
            out.put(m, Pose::new(at, turn, if i == 3 { 1.2 } else { 1.0 }), 1);
        }
    }

    /// How the enemy is held at `t` (`None`: as it is).
    pub fn foe(&self, p: &PictureCtx, t: f64) -> Option<Hold> {
        if t < self.t0 || t >= p.t_hs {
            return None;
        }
        let t = self.held(t);
        let special = (self.musicals.iter().find_map(|m| m.foe(p, self.k, t)))
            .or_else(|| self.rows.iter().find_map(|r| r.foe(p, self.k, t)))
            .or_else(|| self.giants.iter().find_map(|g| g.foe(p, self.k, t)));
        if special.is_some() {
            return special;
        }
        let (_, s) = self.shot(t)?;
        let b = s.beat;
        // flattened under the WHACK, and it springs back
        if let Some(w) = s.whack.filter(|w| w.hit)
            && t >= w.t
            && t < w.t + 0.16
        {
            let q = 1.0 - (t - w.t) / 0.16;
            return Some(Hold::up(0.0).shaped(1.0 + 0.30 * q * q, 1.0 - 0.34 * q * q));
        }
        let r = s.ride?;
        let h = SEAT_H[s.seat] * FULL[s.seat];
        if t < r.t {
            // scooped up: off its feet as the seat comes in under it
            let v = (t - (r.t - 0.22 * b)) / (0.22 * b);
            return (v > 0.0).then(|| Hold::up((h + 0.35) * dmath::sin(v * 0.62 * PI) / dmath::sin(0.62 * PI)));
        }
        let end = s.out.or(s.shut).unwrap_or(self.t_ko);
        let v = (t - r.t) / b;
        if t < end {
            let sink = arc(part(0.0, 0.3, v));
            let mut hold = Hold::up(h + 0.22 * (1.0 - part(0.0, 0.08, v)) - 0.10 * sink)
                .shaped(1.0 + 0.16 * sink, 1.0 - 0.18 * sink);
            let left = (r.t_out - t) / b;
            match s.seat {
                FOLDING => {
                    let q = 1.0 - part(0.02, 0.16, left);
                    if q > 0.0 {
                        // squeezed between the seat and the back: thin across the way it faces
                        let x = dir(r.way)[0].abs();
                        hold = hold.shaped(1.0 + q * (0.30 - 0.80 * x), 1.0 + q * (0.10 - 0.02 * x));
                        hold.lift = Some(h + 0.30 * q);
                    }
                }
                RECLINER => {
                    // it leans back and makes itself at home; the coil presses it down
                    let easy = ss(0.35, 0.8, v);
                    let coil = 1.0 - part(0.08, 0.40, left);
                    hold.lift = Some(h + 0.10 * easy - 0.12 * coil);
                    if coil > 0.0 {
                        hold = hold.shaped(1.0 + 0.14 * coil, 1.0 - 0.14 * coil);
                    }
                }
                SOFA => {
                    let down = ss(0.02, 0.26, v);
                    hold.lift = Some(h * (1.0 - 0.9 * down));
                    hold.scale = Some(1.0 - 0.3 * down);
                    hold.hidden = down > 0.85;
                }
                _ => {}
            }
            return Some(hold);
        }
        // ---- thrown out
        s.out?;
        let age = (t - end) / b;
        let (tall, long) = match s.seat {
            RECLINER => (2.5, 0.95),
            SOFA => (0.9, 0.55),
            FOLDING => (0.55, 0.5),
            _ => (0.35, 0.45),
        };
        let u = age / long;
        (u < 1.0).then(|| {
            let lift = h * (1.0 - u) * (1.0 + 0.4 * u) + tall * arc(u);
            let x = dir(r.way)[0].abs();
            let k = 0.24 * (1.0 - u) * (1.0 - u);
            let mut hold = Hold::up(lift.max(0.0)).shaped(1.0 + k * (2.0 * x - 1.0), 1.0 - k * (2.0 * x - 1.0));
            hold.bias = 0.25;
            hold
        })
    }

    /// How it holds itself at `t`: it crouches as it winds up, jumps with the swing.
    pub fn me(&self, p: &PictureCtx, t: f64) -> Option<Hold> {
        if t < self.t0 {
            return None;
        }
        if t >= p.t_hs {
            return scenes::hold(p, self.k, t);
        }
        let t = self.held(t);
        let special = (self.musicals.iter().find_map(|m| m.me(p, self.k, t)))
            .or_else(|| self.rows.iter().find_map(|r| r.me(p, self.k, t)))
            .or_else(|| self.giants.iter().find_map(|g| g.me(p, self.k, t)));
        if special.is_some() {
            return special;
        }
        let (_, s) = self.shot(t)?;
        if s.off.is_some_and(|o| t >= o) {
            return None;
        }
        let v = (t - s.t_wind) / s.beat;
        let land = s.throw.map_or(1.0, |_| 1.0 - LET_GO);
        if v < 0.72 * land {
            let q = ss(0.1, 0.65 * land, v);
            return Some(Hold::up(0.0).shaped(1.0 + 0.12 * q, 1.0 - 0.15 * q));
        }
        if v < land {
            let u = part(0.72 * land, land, v);
            return Some(Hold::up(0.55 * arc(u)).shaped(1.0 - 0.08 * arc(u), 1.0 + 0.12 * arc(u)));
        }
        let q = part(land, land + 0.35, v);
        (q < 1.0).then(|| {
            let k = 0.16 * (1.0 - q) * dmath::cos(q * 5.0);
            Hold::up(0.0).shaped(1.0 + k, 1.0 - k)
        })
    }
}

/// The seat in its hand, `deg` degrees over the way `e` to the enemy, held out from `me`.
pub fn swung(seat: usize, me: W2, e: V3, deg: f64, scale: f64) -> Pose {
    let a = deg * PI / 180.0;
    let (s, c) = (dmath::sin(a), dmath::cos(a));
    let out = add(mul(e, c), mul(UP, s));
    let hit = sub(mul(e, s), mul(UP, c));
    let hand = add(world(me, HAND), mul(out, 0.42));
    match seat {
        FOLDING => {
            let x = cross(out, hit);
            Pose::new(hand, Turn::axes(x, out, hit), scale).pivot([0.0, 0.1, 0.0])
        }
        SOFA => {
            let y = mul(hit, -1.0);
            let z = cross(out, y);
            if cross(e, UP)[2] >= 0.0 {
                Pose::new(hand, Turn::axes(out, y, z), scale).pivot([-seats::SOFA_HW + 0.1, 0.9, 0.2])
            } else {
                let x = mul(out, -1.0);
                Pose::new(hand, Turn::axes(x, y, cross(x, y)), scale).pivot([seats::SOFA_HW - 0.1, 0.9, 0.2])
            }
        }
        _ => {
            let y = mul(hit, -1.0);
            Pose::new(hand, Turn::axes(cross(y, out), y, out), scale).pivot([0.0, 0.95, -0.62])
        }
    }
}

/// How a seat stands under them.
pub fn under(seat: usize, at: W2, way: W2) -> Pose {
    let turn = if seat == SOFA {
        let (x, z) = along(dir(way));
        Turn::axes(x, UP, z)
    } else {
        Turn::facing(dir(way))
    };
    Pose::new(world(at, 0.0), turn, FULL[seat])
}

/// A thrown seat where it hits.
pub fn landing(seat: usize, from: W2, to: W2) -> Pose {
    let e = dir([to[0] - from[0], to[1] - from[1]]);
    // as if swung from a chair's length short of it
    let back = ring_of(mul(e, -1.35));
    swung(seat, [to[0] + back[0], to[1] + back[1]], e, FRONT, FULL[seat] * 1.05)
}

/// A seat lying on the floor after a miss: the folding chair flat, the others on their feet.
pub fn floored(seat: usize, at: W2, e: V3) -> Pose {
    if seat == FOLDING {
        let x = cross(e, mul(UP, -1.0));
        Pose::new(world(at, 0.1), Turn::axes(x, e, mul(UP, -1.0)), FULL[seat]).pivot(MID[seat])
    } else {
        under(seat, at, ring_of(e))
    }
}

/// How far over its head the seat is (degrees) at `v` of the way from the start of a wind-up (0) to the hit (1).
fn swing_deg(v: f64) -> f64 {
    let back = BACK + 8.0 * ss(0.5, 0.72, v);
    let q = part(0.72, 1.0, v);
    back - (back - FRONT) * q * q * (1.6 - 0.6 * q)
}

/// The seat on its way to a hit at `v` = 1: from where it was `held`, back over its head, round and down.
pub fn swing(seat: usize, held: &Pose, me: W2, e: V3, v: f64, big: f64) -> Pose {
    let ready = swung(seat, me, e, swing_deg(v), big * (1.0 + 0.10 * ss(0.8, 1.0, v)));
    let up = ss(0.0, 0.5, v);
    if up < 1.0 {
        held.toward(&ready, up, MID[seat])
    } else {
        ready
    }
}

/// A thrown seat, `u` of its way from `from` to the hit at `to`: a folding chair spins flat, the others go end over end.
pub fn thrown(seat: usize, from: W2, to: W2, u: f64, big: f64) -> Pose {
    let e = dir([to[0] - from[0], to[1] - from[1]]);
    let a = swung(seat, from, e, 60.0, big);
    let z = landing(seat, from, to);
    let (axis, turns) = if seat == FOLDING {
        (UP, 2.25)
    } else {
        (cross(UP, e), 1.0)
    };
    fly(&a, &z, MID[seat], u, 0.5, axis, turns)
}

/// A sofa's way along and its front for somebody who leaves along `w`: it always faces the camera's side.
pub fn along(w: V3) -> (V3, V3) {
    let z = cross(w, UP);
    if z[2] >= 0.0 {
        (w, z)
    } else {
        (mul(w, -1.0), mul(z, -1.0))
    }
}

/// From one pose to another through the air: `peak` high in the middle, `turns` whole turns about `axis` on the way.
pub fn fly(a: &Pose, z: &Pose, mid: V3, u: f64, peak: f64, axis: V3, turns: f64) -> Pose {
    let mut q = a.toward(z, u, mid);
    q.at[1] += peak * arc(u);
    if turns != 0.0 {
        q.turn = Turn::about(axis, 360.0 * turns * u).after(q.turn);
    }
    q
}

/// The track two castors leave from `a` to `b`: a wavy line as the chair turns.
fn skid(a: W2, b: W2, way: W2) -> Vec<W2> {
    let n = 14;
    let len = dist(a, b);
    let side = [-way[1], way[0]];
    (0..=n)
        .map(|i| {
            let u = f64::from(i) / f64::from(n);
            let s = 0.16 * dmath::sin(u * len * 3.6) * (1.0 - 0.3 * u);
            let q = mix2(a, b, u);
            [q[0] + side[0] * s, q[1] + side[1] * s]
        })
        .collect()
}

/// A number from 0 to 1, always the same for the same two.
pub fn rnd(s: u64, n: u64) -> f64 {
    bf_picture::bold::px::rnd(s, n)
}

/// The points of a ring of `r` round `c` on the floor.
pub fn round(c: W2, r: f64, n: usize) -> Vec<W2> {
    (0..n)
        .map(|i| {
            let a = TAU * i as f64 / n as f64;
            [c[0] + r * dmath::cos(a), c[1] + r * dmath::sin(a)]
        })
        .collect()
}
