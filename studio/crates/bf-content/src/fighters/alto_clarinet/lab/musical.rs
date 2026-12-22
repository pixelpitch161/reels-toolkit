//! MUSICAL CHAIRS on the picture (`bf_sim::brain::alto_clarinet::chairs`): the floor turns into a school gym's boards,
//! two chairs stand back to back in the middle and the notes go round with the runners; one chair folds and goes; the
//! ALTO! sign comes up and the notes fall; then the last chair is whipped away from under the enemy, or it is booted off
//! in front of it, and gets it in the face.

use bf_core::dmath::{self, TAU};
use bf_core::event::Event;
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::look::CanvasCtx;
use bf_picture::ring::PictureCtx;

use super::super::mesh::{Pose, Turn, add, cross, mul, sub, unit};
use super::super::paint::{self, PAPER, STOP as RED};
use super::super::seats::{self, Folding, MID, SEAT_H};
use super::{
    FOLDING, FULL, HANG, Hold, LET_GO, Mark, Stage, UP, W2, arc, dir, dist, fly, landing, part, pop, ring_of, rnd,
    seed, spot, ss, swing, swung, thrown, two, world,
};

// the engine's beats
const GONE: f64 = 2.5;
const STOP: f64 = 3.5;
const GRAB: f64 = 4.0;
const LAND: f64 = 5.0;
const CLANG: f64 = 6.0;
const LAP_R: f64 = 1.9;

/// How big the two chairs are.
const BIG: f64 = 1.25;
/// The boards: lit, dark; the seams; the tape.
const BOARD: [V3; 3] = [[226.0, 168.0, 96.0], [212.0, 152.0, 84.0], [236.0, 180.0, 108.0]];
const SEAM: V3 = [150.0, 96.0, 52.0];
const TAPE: V3 = [250.0, 248.0, 240.0];
const COURT: V3 = [52.0, 128.0, 104.0];

/// Who got to the chair.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Won {
    Enemy,
    Me,
    Nobody,
}

#[derive(Clone, Copy, Debug)]
struct Alto {
    won: Won,
    foe: W2,
}

#[derive(Clone, Copy, Debug)]
struct Clang {
    t: f64,
    at: W2,
    hurt: bool,
    thrown: bool,
}

/// One MUSICAL CHAIRS.
#[derive(Clone, Debug)]
pub struct Show {
    pub t0: f64,
    pub t_end: f64,
    beat: f64,
    /// The way from the middle to the chair that stays; which way round they run.
    axis: W2,
    way: f64,
    chair: W2,
    alto: Option<Alto>,
    whump: Option<f64>,
    boot: Option<(f64, W2, W2)>,
    clang: Option<Clang>,
    broken: bool,
}

pub fn read(mine: &[&Event]) -> Vec<Show> {
    let mut out: Vec<Show> = Vec::new();
    for e in mine {
        if e.kind == "ac_music" {
            let beat = e.f(4).max(0.05);
            out.push(Show {
                t0: e.f(3),
                t_end: e.f(3) + 7.0 * beat,
                beat,
                axis: two(e, 4),
                way: e.f(9),
                chair: [0.45 * e.f(7), 0.45 * e.f(8)],
                alto: None,
                whump: None,
                boot: None,
                clang: None,
                broken: false,
            });
            continue;
        }
        let Some(s) = out.last_mut() else { continue };
        match e.kind.as_str() {
            "ac_alto" => {
                s.chair = two(e, 1);
                s.alto = Some(Alto {
                    won: [Won::Enemy, Won::Me, Won::Nobody][e.i(3).clamp(0, 2) as usize],
                    foe: two(e, 3),
                });
            }
            "ac_whump" => s.whump = Some(e.t),
            "ac_boot" => s.boot = Some((e.t, two(e, 0), two(e, 2))),
            "ac_clang" => {
                s.clang = Some(Clang {
                    t: e.t,
                    at: two(e, 0),
                    hurt: e.i(7) != 0,
                    thrown: e.i(8) != 0,
                });
            }
            "ac_mend" => {
                s.t_end = e.t;
                s.broken = e.i(3) != 0;
            }
            _ => {}
        }
    }
    out
}

impl Show {
    /// Beats since it began.
    fn b(&self, t: f64) -> f64 {
        (t - self.t0) / self.beat
    }

    fn on(&self, t: f64) -> bool {
        t >= self.t0 && t < self.t_end
    }

    /// How far round the music has turned at beat `b` (radians): faster and faster, and still when it stops.
    fn turned(b: f64) -> f64 {
        let u = b.clamp(0.0, STOP) / STOP;
        self::TAU * (0.55 * u + 1.05 * u * u)
    }

    /// Where the chair of `side` (1 the one that stays) stands at beat `b`, and which way it faces.
    fn stand(&self, side: f64, b: f64) -> Pose {
        let out = [self.axis[0] * side, self.axis[1] * side];
        // the last one shuffles into the middle when the other has gone
        let far = if side > 0.0 {
            0.92 - 0.39 * ss(GONE + 0.35, GONE + 0.75, b)
        } else {
            0.92
        };
        let hop = 0.18 * arc(part(GONE + 0.35, GONE + 0.75, b)) * f64::from(u8::from(side > 0.0));
        Pose::new(world([out[0] * far, out[1] * far], hop), Turn::facing(dir(out)), BIG)
    }

    /// The last chair: once the clarinet has it, it turns to whoever has not.
    fn last(&self, t: f64) -> Pose {
        let b = self.b(t);
        let mut q = self.stand(1.0, b);
        if self.alto.is_some_and(|a| a.won == Won::Me)
            && let Some(way) = self.loser()
        {
            q.turn = q.turn.toward(Turn::facing(dir(way)), ss(STOP + 0.1, GRAB, b));
        }
        q
    }

    /// Where the sign comes up, and how tall its pole is: in the empty corner in front of the circle, or behind the
    /// circle when somebody is there.
    fn sign(&self, p: &PictureCtx, k: usize) -> (W2, f64) {
        let seen = [2.05, 2.05];
        let free = |b: f64| (0..2).all(|j| dist(spot(p, (k + j) % 2, self.t0 + b * self.beat), seen) > 1.5);
        if free(STOP) && free(GRAB) {
            ([2.62, 2.62], 1.35)
        } else {
            ([-1.05, -1.05], 2.25)
        }
    }

    /// The way from the last chair to the enemy who came too late.
    fn loser(&self) -> Option<W2> {
        let a = self.alto?;
        let w = [a.foe[0] - self.chair[0], a.foe[1] - self.chair[1]];
        Some(if dist(a.foe, self.chair) > 0.3 {
            ring_of(dir(w))
        } else {
            ring_of([0.0, 0.0, 1.0])
        })
    }

    pub fn stage(&self, p: &PictureCtx, k: usize, t: f64, out: &mut Stage) {
        if t < self.t0 || t >= self.t_end + 0.3 {
            return;
        }
        let b = self.b(t);
        let me = spot(p, k, t);
        let foe = spot(p, 1 - k, t);
        // ---- cut short, or done: what is left goes home
        if t >= self.t_end {
            let u = part(self.t_end, self.t_end + 0.25, t);
            if u < 1.0 && self.broken {
                let from = self.last(self.t_end);
                let home = Pose::new(world(me, 0.6), from.turn, 0.1).pivot(MID[FOLDING]);
                out.put(
                    seats::folding(Folding {
                        shut: u,
                        ..Folding::default()
                    }),
                    fly(&from, &home, MID[FOLDING], u, 0.9, [1.0, 0.0, 0.0], 0.0),
                    2,
                );
            }
            return;
        }
        // ---- the chairs come out of it and land back to back
        let start = spot(p, k, self.t0);
        for (i, side) in [1.0, -1.0].into_iter().enumerate() {
            let v = part(0.10 * i as f64, 0.55 + 0.10 * i as f64, b);
            if side > 0.0 && b >= STOP {
                continue;
            }
            let stand = self.stand(side, b);
            let mut fold = Folding::default();
            if v < 1.0 {
                let from = Pose::new(world(start, 0.7), stand.turn, 0.15);
                fold.shut = 1.0 - ss(0.6, 0.95, v);
                let way = sub(stand.at, from.at);
                out.put(
                    seats::folding(fold),
                    fly(
                        &from,
                        &stand,
                        MID[FOLDING],
                        v,
                        1.5,
                        unit(cross(UP, add(way, [0.0, 0.0, 1e-6]))),
                        1.0,
                    ),
                    2,
                );
                continue;
            }
            let since = b - (0.55 + 0.10 * i as f64);
            if since < 0.5 {
                out.marks.push(Mark::Dust {
                    at: stand.at,
                    u: since / 0.5,
                    r: 30.0,
                    seed: seed(self.t0) + i as u64,
                });
            }
            // they tap their feet to the music
            let tap = 0.07 * arc((b * 2.0).rem_euclid(1.0)) * f64::from(u8::from(b < STOP));
            let mut pose = stand;
            pose.at[1] += tap;
            if side < 0.0 && b >= GONE {
                // folds up and is gone, straight up out of the light
                let w = part(GONE, GONE + 0.22, b);
                let up = part(GONE + 0.22, GONE + 0.75, b);
                if up >= 1.0 {
                    continue;
                }
                fold.shut = ss(0.0, 1.0, w);
                pose.at[1] += 0.25 * w + 11.0 * up * up;
                pose.turn = Turn::about(UP, 500.0 * up * up).after(pose.turn);
                if up > 0.05 {
                    let c = pose.of(MID[FOLDING]);
                    out.marks.push(Mark::Whip {
                        from: add(c, [0.0, -2.4, 0.0]),
                        to: c,
                        a: 0.8,
                        col: PAPER,
                    });
                }
            }
            out.put(seats::folding(fold), pose, 2);
        }
        self.notes(b, out);
        let Some(a) = self.alto else { return };
        // ---- ALTO!
        let up = pop(part(STOP, STOP + 0.16, b)) * (1.0 - ss(GRAB + 0.62, GRAB + 0.82, b));
        if up > 0.0 {
            let (at, tall) = self.sign(p, k);
            out.marks.push(Mark::Sign {
                at: world(at, 0.0),
                tall,
                u: up,
            });
        }
        let last = self.last(t);
        let c_at = self.clang.map_or(self.t0 + CLANG * self.beat, |c| c.t);
        let v = part(LAND, CLANG, b);
        if a.won == Won::Me {
            // ---- it sits; the shoe; then up with the chair and round
            if b < LAND + 0.10 {
                out.put(seats::folding(Folding::default()), last, 2);
                if let Some(way) = self.kick(b) {
                    let from = add(world(self.chair, SEAT_H[FOLDING] * BIG + 0.1), mul(dir(way.0), 0.45));
                    let at = add(from, mul(dir(way.0), 0.85 * way.1));
                    out.put(
                        seats::shoe(),
                        Pose::new(at, Turn::facing(dir(way.0)), 2.0 * (0.4 + 0.6 * way.1).min(1.0)),
                        2,
                    );
                }
                return;
            }
        } else if b < GRAB {
            out.put(seats::folding(Folding::default()), last, 2);
            return;
        } else {
            // whipped away from under it; where it stood there is only its outline
            if b < LAND + 0.35 {
                out.marks.push(Mark::Ghost {
                    at: last.at,
                    turn: last.turn,
                    scale: BIG,
                    a: 1.0 - part(LAND + 0.1, LAND + 0.35, b),
                });
            }
        }
        if let Some(w) = self.whump
            && t >= w
        {
            let u = (t - w) / 0.4;
            if u < 1.0 {
                for i in 0..2 {
                    out.marks.push(Mark::Dust {
                        at: world(self.chair, 0.0),
                        u,
                        r: 40.0 + 18.0 * f64::from(i),
                        seed: seed(w) + u64::from(i as u32),
                    });
                }
            }
            if t - w < 0.12 {
                out.marks.push(Mark::Star {
                    at: world(self.chair, 0.1),
                    r: 58.0,
                    u: (t - w) / 0.12,
                    turn: 0.2,
                });
            }
        }
        if let Some((tb, at, way)) = self.boot
            && t >= tb
            && t - tb < 0.42
        {
            let c = add(world(at, 0.7), mul(dir(way), -0.35));
            if t - tb < 0.12 {
                out.marks.push(Mark::Star {
                    at: c,
                    r: 52.0,
                    u: (t - tb) / 0.12,
                    turn: 0.5,
                });
            }
            out.marks.push(Mark::Chips {
                at: c,
                age: t - tb,
                n: 8,
                reach: 44.0,
                seed: seed(tb),
                col: [250.0, 248.0, 240.0],
            });
        }
        // ---- the chair in its hand
        let e = dir([foe[0] - me[0], foe[1] - me[1]]);
        let held = swung(FOLDING, me, e, 128.0, 1.0);
        if t < c_at {
            if a.won != Won::Me && b < LAND {
                // a tug, and it comes flying to the clarinet's hand, folding
                let u = part(GRAB, GRAB + 0.55, b);
                let mut pose = fly(&last, &held, MID[FOLDING], ss(0.0, 1.0, u), 0.7, UP, 1.0);
                if u >= 1.0 {
                    pose = held;
                    // it taps it in its hand while they hang there
                    pose.at[1] += 0.06 * arc((b * 3.0).rem_euclid(1.0));
                }
                if u < 0.6 {
                    let c = pose.of(MID[FOLDING]);
                    out.marks.push(Mark::Whip {
                        from: add(last.of(MID[FOLDING]), [0.0, 0.2, 0.0]),
                        to: c,
                        a: 0.8,
                        col: PAPER,
                    });
                }
                let shut = ss(0.2, 0.7, u);
                out.put(
                    seats::folding(Folding {
                        shut,
                        ..Folding::default()
                    }),
                    pose,
                    2,
                );
                return;
            }
            let from = if a.won == Won::Me {
                // up off it, folding it on the way
                let u = part(LAND + 0.10, LAND + 0.5, b);
                fly(&last, &held, MID[FOLDING], ss(0.0, 1.0, u), 0.6, UP, 0.0)
            } else {
                held
            };
            let shut = if a.won == Won::Me {
                ss(LAND + 0.1, LAND + 0.4, b)
            } else {
                1.0
            };
            let model = seats::folding(Folding {
                shut,
                ..Folding::default()
            });
            if self.clang.is_some_and(|c| c.thrown) && v >= 1.0 - LET_GO {
                let c = self.clang.expect("it is thrown");
                let t_off = c.t - LET_GO * self.beat;
                let u = part(t_off, c.t, t);
                out.put(model, thrown(FOLDING, spot(p, k, t_off), c.at, u, FULL[FOLDING]), 2);
                return;
            }
            out.put(model, swing(FOLDING, &from, me, e, v, FULL[FOLDING]), 2);
            return;
        }
        // ---- CLANG
        let Some(c) = self.clang else { return };
        let age = t - c.t;
        let (m0, f0) = (spot(p, k, c.t), c.at);
        let e = dir([f0[0] - m0[0], f0[1] - m0[1]]);
        let hit = if c.thrown {
            landing(FOLDING, m0, f0)
        } else {
            swung(
                FOLDING,
                m0,
                e,
                19.0 + 14.0 * part(0.02, HANG * 1.6, age),
                FULL[FOLDING] * 1.2,
            )
        };
        let at = add(world(f0, 0.75), mul(e, 0.3));
        if c.hurt {
            if age < 0.16 {
                out.marks.push(Mark::Star {
                    at,
                    r: 74.0,
                    u: age / 0.16,
                    turn: 0.1,
                });
            }
            out.marks.push(Mark::Chips {
                at,
                age,
                n: 14,
                reach: 66.0,
                seed: seed(c.t),
                col: [196.0, 214.0, 226.0],
            });
        }
        let dented = Folding {
            shut: 1.0,
            dents: if c.hurt { 2 } else { 0 },
            ..Folding::default()
        };
        let hang = HANG * 1.6;
        let pose = if age < hang {
            // it rings: a shiver
            let mut q = hit;
            q.at[0] += 0.05 * dmath::sin(age * 190.0) * (1.0 - age / hang);
            q
        } else {
            let u = part(hang, (self.t_end - c.t).max(hang + 0.1), age);
            let home = Pose::new(world(me, 0.6), hit.turn, 0.12).pivot(MID[FOLDING]);
            fly(&hit, &home, MID[FOLDING], u, 1.7, unit(cross(UP, e)), -1.5)
        };
        out.put(seats::folding(dented), pose, 2);
    }

    /// The kick at beat `b`: which way, and how far out the shoe is (0 to 1).
    fn kick(&self, b: f64) -> Option<(W2, f64)> {
        let way = self.loser()?;
        if b < GRAB + 0.45 {
            return None;
        }
        // drawn back, and out
        let back = ss(GRAB + 0.45, LAND - 0.22, b);
        let out = part(LAND - 0.12, LAND, b);
        Some((way, 0.35 - 0.35 * back + 1.0 * out * out))
    }

    /// The music: notes that go round over the runners' heads, faster and faster; at ALTO! they stop dead, hang there,
    /// and drop on the floor.
    fn notes(&self, b: f64, out: &mut Stage) {
        if !(0.5..GRAB + 0.9).contains(&b) {
            return;
        }
        let a0 = Self::turned(b) * self.way;
        for i in 0..7u64 {
            let r = 1.05 + 0.5 * rnd(3, i);
            let a = a0 + TAU * i as f64 / 7.0;
            let high = 1.9 + 0.45 * dmath::sin(b * 2.6 + i as f64 * 1.7);
            let c = [r * dmath::cos(a), r * dmath::sin(a)];
            let grown = part(0.5 + 0.08 * i as f64, 0.8 + 0.08 * i as f64, b);
            if grown <= 0.0 {
                continue;
            }
            // they fall one after the other
            let fall = part(STOP + 0.30 + 0.05 * i as f64, STOP + 0.62 + 0.05 * i as f64, b);
            let y = high * (1.0 - fall * fall);
            let gone = part(STOP + 0.9, GRAB + 0.9, b);
            if gone >= 1.0 {
                continue;
            }
            out.marks.push(Mark::Note {
                at: world(c, y),
                col: if b >= STOP {
                    [150.0, 156.0, 170.0]
                } else {
                    [seats::BRASS, PAPER, [120.0, 226.0, 176.0]][(i % 3) as usize]
                },
                a: grown * (1.0 - gone),
                big: 1.0,
            });
        }
    }

    pub fn foe(&self, p: &PictureCtx, k: usize, t: f64) -> Option<Hold> {
        if !self.on(t) {
            return None;
        }
        let b = self.b(t);
        let _ = k;
        let Some(a) = self.alto else {
            return Some(run(b, 0.5));
        };
        let h = SEAT_H[FOLDING] * BIG;
        if a.won == Won::Enemy {
            let end = self.whump.unwrap_or(self.t0 + LAND * self.beat);
            if b < GRAB {
                let u = part(STOP, GRAB, b);
                return Some(Hold::up((h + 0.1) * ss(0.2, 1.0, u) + 0.7 * arc(u)));
            }
            if t < end {
                // it hangs there and has not noticed yet; then it has
                let u = part(GRAB, LAND, b);
                let drop = part(0.82, 1.0, u);
                let shake = 0.05 * dmath::sin(u * 60.0) * ss(0.45, 0.6, u);
                let long = 0.16 * ss(0.5, 0.8, u);
                return Some(Hold::up((h + 0.1) * (1.0 - drop * drop)).shaped(1.0 - long + shake, 1.0 + long));
            }
        }
        if a.won == Won::Me
            && let Some((tb, _, way)) = self.boot
            && t >= tb
            && t < tb + 0.4
        {
            let u = (t - tb) / 0.4;
            let x = dir(way)[0].abs();
            let q = 0.34 * (1.0 - u) * (1.0 - u);
            // in on the side the shoe hit
            return Some(Hold::up(0.9 * arc(u)).shaped(1.0 - q * (2.0 * x - 1.0), 1.0 + q * (2.0 * x - 1.0)));
        }
        let flat = |from: f64, len: f64, k: f64| {
            let q = 1.0 - part(from, from + len, t);
            Hold::up(0.0).shaped(1.0 + k * q * q, 1.0 - k * q * q)
        };
        if let Some(c) = self.clang.filter(|c| c.hurt && t >= c.t && t < c.t + 0.2) {
            return Some(flat(c.t, 0.2, 0.36));
        }
        if let Some(w) = self.whump.filter(|w| t >= *w && t < *w + 0.34) {
            return Some(flat(w, 0.34, 0.42));
        }
        let _ = p;
        None
    }

    pub fn me(&self, p: &PictureCtx, k: usize, t: f64) -> Option<Hold> {
        if !self.on(t) {
            return None;
        }
        let _ = (p, k);
        let b = self.b(t);
        let Some(a) = self.alto else {
            return Some(run(b, 0.0));
        };
        let h = SEAT_H[FOLDING] * BIG;
        if a.won == Won::Me {
            if b < GRAB {
                let u = part(STOP, GRAB, b);
                return Some(Hold::up((h + 0.1) * ss(0.2, 1.0, u) + 0.8 * arc(u)));
            }
            if b < LAND {
                let q = 1.0 - part(GRAB, GRAB + 0.3, b);
                let lean = ss(LAND - 0.3, LAND, b);
                return Some(Hold::up(h - 0.06 * q).shaped(1.0 + 0.16 * q + 0.05 * lean, 1.0 - 0.18 * q - 0.05 * lean));
            }
            if b < LAND + 0.4 {
                let u = part(LAND, LAND + 0.4, b);
                return Some(Hold::up(h * (1.0 - u) + 0.5 * arc(u)));
            }
        }
        let v = part(LAND, CLANG, b);
        if (0.72..1.0).contains(&v) {
            let u = part(0.72, 1.0, v);
            return Some(Hold::up(0.75 * arc(u)).shaped(1.0 - 0.08 * arc(u), 1.0 + 0.12 * arc(u)));
        }
        None
    }

    /// How far the boards are down at a place `across` the planks and `along` them, at beat `b`: 0 not yet, 1 there; the
    /// planks fall in from the middle out and are pulled up the same way.
    fn planks(&self, t: f64, across: f64, plank: i64) -> f64 {
        let late = across.abs() * 0.075 + 0.11 * rnd(plank.unsigned_abs() * 2 + u64::from(plank < 0), 5);
        let on = part(late, late + 0.16, (t - self.t0) / self.beat);
        let off = part(late * 0.8, late * 0.8 + 0.12, (t - self.t_end) / self.beat);
        on * (1.0 - off)
    }

    /// The gym floor over the lit canvas.
    pub fn paint(&self, col: &mut [V3], ic: &[V3], c: &CanvasCtx<'_>, t: f64) {
        if t < self.t0 || t > self.t_end + 0.6 {
            return;
        }
        // the boards jump where somebody lands on them
        let bump = self.whump.map(|w| (t - w) / 0.45).filter(|u| (0.0..1.0).contains(u));
        for (j, out) in col.iter_mut().enumerate() {
            let (sx, sz) = (c.sxp[j], c.szp[j]);
            let w = world([sx, sz], 0.0);
            let row = (w[2] / 0.40).floor();
            let k = row as i64;
            let down = self.planks(t, w[2], k);
            if down <= 0.0 {
                continue;
            }
            // a plank flips over: it comes in from its near edge
            let in_row = w[2] / 0.40 - row;
            if in_row > down {
                continue;
            }
            let len = 2.2;
            let off = 0.8 * rnd(k.unsigned_abs() + 40, 1) * len;
            let at = (w[0] + off + 40.0) / len;
            let n = at.floor() as i64;
            let shade = (rnd((n * 7 + k * 31).unsigned_abs(), 2) * 3.0) as usize;
            let mut a = BOARD[shade.min(2)];
            // grain
            let g = (w[0] * 5.0 + 3.0 * rnd((k * 13 + n).unsigned_abs(), 4)).floor() as i64;
            if rnd((g * 3 + k * 101).unsigned_abs(), 6) > 0.86 {
                a = a.map(|v| v * 0.93);
            }
            if in_row < 0.09 || at.fract() < 0.016 {
                a = SEAM;
            }
            let r = dmath::hypot(sx, sz);
            // the court's own lines, worn
            if (w[2] - 0.0).abs() < 0.05 && r > LAP_R + 0.1 || (w[0].abs() - 3.1).abs() < 0.045 {
                a = COURT;
            }
            // the tape they run round
            if (r - LAP_R).abs() < 0.075 {
                a = TAPE;
            }
            // varnish: a hard shine across the lamps' side
            let shine = w[0] * 0.55 + w[2];
            if (shine + 1.35).abs() < 0.16 || (shine + 0.98).abs() < 0.06 {
                a = a.map(|v| v + (255.0 - v) * 0.30);
            }
            // lit by the ring's lamps, never dark
            let l = [0, 1, 2].map(|q| ic[j][q].max(0.42).min(1.25));
            let l = [0, 1, 2].map(|q| 0.35 * l[q] + 0.65 * (l[0] + l[1] + l[2]) / 3.0);
            let mut v = [0, 1, 2].map(|q| a[q] * l[q] * 0.80);
            if let Some(u) = bump {
                let d = dist([sx, sz], self.chair);
                let ring = 0.4 + 2.6 * u;
                if (d - ring).abs() < 0.16 {
                    let up = if d > ring { 1.35 } else { 0.62 };
                    let k = 1.0 - u;
                    v = v.map(|x| x * (1.0 + (up - 1.0) * k));
                }
            }
            if down < 1.0 && in_row > down - 0.22 {
                v = PAPER;
            }
            *out = v;
        }
    }

    /// What is painted on the boards: the chevrons that run round the tape, red when the music has stopped.
    pub fn overlay(&self, arr: &mut Img<f32>, cam: &Cam, t: f64) {
        if !self.on(t) {
            return;
        }
        let b = self.b(t);
        if (0.6..STOP + 0.5).contains(&b) {
            let a = part(0.6, 0.9, b) * (1.0 - part(STOP + 0.2, STOP + 0.5, b));
            let turn = Self::turned(b) * self.way;
            for i in 0..12 {
                let q = turn + TAU * f64::from(i) / 12.0;
                let at = |r: f64, back: f64| {
                    let x = q - self.way * back;
                    [r * dmath::cos(x), r * dmath::sin(x)]
                };
                let col = if b >= STOP { RED } else { [38.0, 120.0, 92.0] };
                for (r0, r1) in [(LAP_R - 0.17, LAP_R), (LAP_R + 0.17, LAP_R)] {
                    paint::floor_line(arr, cam, at(r0, 0.13), at(r1, 0.0), 0.085, col, a);
                }
            }
        }
    }
}

/// How a runner bounces along at beat `b` of the music.
fn run(b: f64, off: f64) -> Hold {
    let u = ((b * 2.0 + off).rem_euclid(1.0), part(0.2, 0.8, b));
    let up = arc(u.0) * u.1;
    Hold::up(0.32 * up).shaped(
        1.0 + 0.07 * (1.0 - up) * u.1 - 0.05 * up,
        1.0 - 0.09 * (1.0 - up) * u.1 + 0.07 * up,
    )
}
