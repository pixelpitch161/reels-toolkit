//! The people round the ring: each side in its fighter's colour, with what the evening gives them to hold up, and those
//! who asked for the fight with their names on boards.

use bf_core::dmath;

use super::super::entrance::letters::{Hang, small, small_w};
use super::super::entrance::people::{Group, Lit, People, Pose, Seat, Stir, sign_foot};
use super::super::entrance::px::{
    Area, Px, WI, glow, lerp, line, mixc, mul, outline, paint, paste, poly, put, rnd, sprite,
};
use super::hall::{Kit, ROW_H, ROW_W, SEAT_R0, TURN, round, row_light};
use super::letters::vivid;
use super::mood::Hold;
use super::{INK, Now, score};
use crate::img::{Img, Rgb8};
use crate::scene::FLOOR_Y;

/// How many rows of seats have people, and how far apart two sit.
const ROWS: usize = 8;
const APART: f64 = 0.555;
/// The sizes of the people behind the ring and before it.
const FAR: i32 = 5;
const NEAR: i32 = 8;

/// Someone who holds something up: what of the crowd's is in their hand.
struct Fan {
    seat: Seat,
    holds: bool,
    /// How much light falls on them.
    k: f64,
}

pub(super) struct Crowd {
    people: People,
    far: Vec<Fan>,
    near: Vec<Fan>,
    asked: Vec<Asked>,
}

/// One who asked for the fight, with their name on a board.
struct Asked {
    seat: Seat,
    board: Img<u8>,
    left: i32,
    top: i32,
}

/// The longest name on a board; a longer one ends in dots.
const NAME_MOST: usize = 16;
/// The angles at which those who asked sit in the first row, and which side that is.
const ASKED: [f64; 4] = [-0.77, 0.77, -0.38, 0.38];

impl Crowd {
    /// `asked`: the names of those who asked for the fight, `first` the side of the first one.
    pub(super) fn new(kit: &Kit, asked: &[String], first: usize) -> Crowd {
        let people = People::new(kit.look.outfit);
        let (mut far, mut near) = (Vec::new(), Vec::new());
        let folk = [FAR, NEAR].map(|r| {
            let group = if r == FAR { Group::Far } else { Group::Near };
            [true, false].map(|fan| people.pick(group, r, Some(fan)))
        });
        for row in 0..ROWS {
            let (rr, yy) = (SEAT_R0 + row as f64 * ROW_W + 0.42, FLOOR_Y + (row + 1) as f64 * ROW_H);
            let n = (2.0 * dmath::PI * rr / APART) as i64;
            for i in 0..n {
                let seed = row as i64 * 1009 + i;
                let any = |k: i64| rnd([seed, 50 + k, 9]);
                let a = 2.0 * dmath::PI * (i as f64 + 0.5 * (row % 2) as f64) / n as f64 + (any(0) - 0.5) * 0.044;
                let a = (a + dmath::PI).rem_euclid(2.0 * dmath::PI) - dmath::PI;
                let u = (a / (dmath::PI / 4.0)).rem_euclid(1.0);
                // some seats are empty, and the aisles are free
                if any(1) < 0.045 || u.min(1.0 - u) * (dmath::PI / 4.0) * rr < 0.42 {
                    continue;
                }
                let at = round(a, rr, yy + 0.56);
                let (x, y) = kit.cam.wp(&[at])[0];
                let back = a.abs() < TURN;
                let size = f64::from(if back { FAR } else { NEAR });
                if !(-14.0..374.0).contains(&x) || !(-14.0..656.0).contains(&y) || !back && y < score::FOOT + size {
                    continue;
                }
                let k = usize::from(x >= 180.0 + (any(2) - 0.5) * 26.0);
                let light = row_light(row, a);
                let light = if back {
                    light
                } else {
                    light * (1.12 - 0.14 * row as f64)
                };
                let light = light.clamp(0.16, 1.1);
                let fan = any(3) < 0.90;
                let shade = [0.62, 0.80, 0.95, 1.06][(any(4) * 4.0) as usize];
                let who = &folk[usize::from(!back)][usize::from(!fan)];
                let seat = Seat::new(
                    &people,
                    (x, y),
                    who[(any(5) * who.len() as f64) as usize],
                    seed,
                    fan.then(|| (k, mul(kit.col[k], shade))),
                    &lit(kit, k, light),
                )
                .sits(row, at);
                let holds = kit.look.hold != Hold::Nothing && any(6) < 0.11 && (back || row < 6);
                let seat = if holds { seat.posed(Pose::One(1)) } else { seat };
                let to = if back { &mut far } else { &mut near };
                to.push(Fan { seat, holds, k: light });
            }
        }
        // the ones who asked: the first one on the side of the fighter they back
        let asked = asked
            .iter()
            .zip(ASKED)
            .enumerate()
            .map(|(n, (name, a))| {
                let a = if first == 0 { a } else { -a };
                asks(kit, &people, name, n, a)
            })
            .collect::<Vec<_>>();
        far.retain(|f| {
            let s = &f.seat;
            asked
                .iter()
                .all(|a| (s.x - a.seat.x).abs() >= 15 || (s.y - a.seat.y).abs() >= 14)
        });
        for rows in [&mut far, &mut near] {
            rows.sort_by_key(|f| f.seat.y);
        }
        Crowd {
            people,
            far,
            near,
            asked,
        }
    }

    /// Where somebody sits, `u` from 0 to 1 through all of them, and whether that is before the ring.
    pub(super) fn someone(&self, u: f64) -> ((f64, f64), bool) {
        let n = self.far.len() + self.near.len();
        let i = ((u * n as f64) as usize).min(n - 1);
        let before = i >= self.far.len();
        let f = if before {
            &self.near[i - self.far.len()]
        } else {
            &self.far[i]
        };
        ((f64::from(f.seat.x), f64::from(f.seat.y)), before)
    }

    /// Everyone behind the ring, or everyone before it.
    pub(super) fn draw(&self, img: &mut Rgb8, kit: &Kit, now: &Now, near: bool, stir: &dyn Fn(&Seat) -> Stir) {
        let rows = if near { &self.near } else { &self.far };
        for f in rows {
            f.seat.draw(img, &self.people, now.heat, stir(&f.seat));
        }
        for f in rows.iter().filter(|f| f.holds) {
            let Some(hand) = f.seat.hand(&self.people, now.heat, stir(&f.seat)) else {
                continue;
            };
            held(img, kit, now, f, hand);
        }
        if !near {
            for a in &self.asked {
                a.seat.draw(img, &self.people, now.heat, Stir::default());
            }
            // (nobody's head before another's board)
            for a in &self.asked {
                paste(img, &a.board, a.left, a.top);
            }
        }
    }
}

/// The light at a seat on fighter `k`'s side.
fn lit(kit: &Kit, k: usize, light: f64) -> Lit {
    let look = kit.look;
    let own = vivid(kit.col[k], 255.0).map(|v| f64::from(v) / 255.0);
    let edge = mixc(look.folk_rim, kit.light[k], 0.55);
    Lit {
        amb: std::array::from_fn(|i| look.folk_amb[i] * (0.66 + 0.50 * own[i]) * light),
        key: std::array::from_fn(|i| look.folk_key[i] * (0.60 + 0.60 * own[i]) * light),
        rim: edge.map(|v| f64::from(v) * (0.25 + 0.75 * light.min(1.0))),
    }
}

/// The `n`th one who asked, at the angle `a` of the first row.
fn asks(kit: &Kit, people: &People, name: &str, n: usize, a: f64) -> Asked {
    let k = usize::from(a > 0.0);
    let (x, y) = kit.cam.wp(&[round(a, SEAT_R0 + 0.42, FLOOR_Y + ROW_H + 0.56)])[0];
    let folk = people.pick(Group::Sign, 0, None);
    let who = folk[n % folk.len()];
    let light = Lit {
        amb: [0.88, 0.81, 0.95],
        key: [0.44, 0.40, 0.37],
        rim: mixc(kit.look.folk_rim, kit.light[k], 0.3).map(f64::from),
    };
    let seat = Seat::new(people, (x, y), who, 1003 + 10 * n as i64, Some((k, kit.col[k])), &light).posed(Pose::Sign);
    let name = crate::bold::opening::cut(name, NAME_MOST);
    let (w, h) = (small_w(&name, 1) + 9, 13);
    let mut b = sprite(w as usize, h as usize);
    paint(&mut b, Area::new(0, 0, w, h), |x, y| {
        let corner = y < 3 && !(3..w - 3).contains(&x);
        Some(match y {
            _ if corner => [196, 184, 160],
            0 => [255, 250, 236],
            y if y >= h - 2 => mul(kit.col[k], 0.9),
            _ => [236, 226, 206],
        })
    });
    small(&mut b, &name, (5, 3), Hang::Left, 1, [40, 26, 52], None);
    let board = outline(&b, INK);
    // each half has its own two boards
    let w = board.w as i32;
    let (from, to) = if k == 0 { (9, 178) } else { (182, WI - 9) };
    Asked {
        left: (seat.x - w / 2).clamp(from, (to - w).max(from)),
        top: seat.y + sign_foot(people.folk[who].r) - h,
        seat,
        board,
    }
}

/// What a fan holds up in the hand at `(x, y)`.
fn held(img: &mut Rgb8, kit: &Kit, now: &Now, f: &Fan, (x, y): (i32, i32)) {
    let y = y + 1;
    if !(6..WI - 14).contains(&x) || !(9..img.h as i32 - 2).contains(&y) {
        return;
    }
    let k = f.seat.side.unwrap_or(usize::from(f.seat.x >= 180));
    let c = kit.col[k];
    let swing = dmath::sin(dmath::PI * now.t / now.beat + (f.seat.seed % 7) as f64);
    let at = |dx: i32, dy: i32| (f64::from(x + dx), f64::from(y + dy));
    let dim = |c: Px, a: f64, b: f64| mul(c, a + b * f.k);
    match kit.look.hold {
        Hold::Nothing => {}
        Hold::Stick => {
            let end = (2.4 * swing).round() as i32;
            let lit = mixc(kit.light[k], [255, 255, 250], 0.3);
            let (gx, gy) = at(end / 2, -5);
            glow(img, gx, gy, 8.0, mul(lit, 0.5), 0.7, 4.0);
            for side in [-1, 1] {
                line(img, at(side, 0), at(end + side, -9), mul(c, 0.7));
            }
            line(img, at(0, 0), at(end, -9), mixc(lit, [255; 3], 0.5));
        }
        Hold::Flag => {
            line(img, at(0, 0), at(0, -14), dim([230, 210, 180], 0.4, 0.6));
            let tip = (1.5 * swing).round() as i32 - 11;
            poly(img, &[at(1, -13), at(11, tip + 1), at(1, -6)], INK);
            poly(img, &[at(1, -14), at(11, tip), at(1, -7)], dim(c, 0.45, 0.6));
            line(
                img,
                at(1, -14),
                at(10, tip),
                mixc(dim(c, 0.5, 0.6), [255, 250, 230], 0.35),
            );
        }
        // a short scarf held up, its end in the wind
        Hold::Scarf => {
            for i in 0..11 {
                let u = f64::from(i) / 10.0;
                let up = (-4.0 + 2.2 * dmath::sin(3.0 * u + 2.0 * swing) * u).round() as i32;
                let col = if i / 2 % 3 == 1 {
                    dim([236, 244, 255], 0.4, 0.6)
                } else {
                    dim(c, 0.45, 0.6)
                };
                put(img, x + i - 1, y + up - 1, INK);
                put(img, x + i - 1, y + up, mixc(col, [255; 3], 0.25));
                put(img, x + i - 1, y + up + 1, col);
                put(img, x + i - 1, y + up + 2, INK);
            }
        }
        Hold::Hat => {
            let y = y + swing.round() as i32 - 1;
            let light = |c: Px| dim(c, 0.35, 0.6);
            let row = |img: &mut Rgb8, x0: i32, x1: i32, dy: i32, c: Px| {
                for x in x0..=x1 {
                    put(img, x, y + dy, c);
                }
            };
            row(img, x - 6, x + 6, -1, INK);
            row(img, x - 5, x + 5, 0, INK);
            for dy in -6..-1 {
                row(img, x - 4, x + 4, dy, INK);
            }
            row(img, x - 5, x + 5, -1, light([176, 146, 108]));
            for dy in -5..-1 {
                row(img, x - 3, x + 3, dy, light([150, 120, 88]));
            }
            row(img, x - 3, x + 3, -2, dim(c, 0.3, 0.7));
            row(img, x - 2, x + 1, -5, light([226, 200, 160]));
        }
        Hold::Sparkler => {
            let (gx, gy) = at(0, -4);
            glow(img, gx, gy, 10.0, [255, 196, 96], 0.6, 5.0);
            for dy in -4..0 {
                put(img, x, y + dy, [150, 130, 110]);
            }
            let tick = (now.t * 15.0).floor() as i64;
            for i in 0..9 {
                let r = |q: i64| lerp(-5.0, 6.0, rnd([f.seat.seed + tick * 131, i, q])).floor() as i32;
                let (u, v) = (r(0), r(1));
                let c = if u.abs() + v.abs() < 5 {
                    [255, 240, 190]
                } else {
                    [240, 168, 70]
                };
                put(img, x + u, y - 5 + v, c);
            }
            for (u, v) in [(0, -6), (0, -5), (0, -4), (-1, -5), (1, -5)] {
                put(img, x + u, y + v, [255, 255, 240]);
            }
        }
    }
}
