//! The hall: a round of steps, two entrances with a way down to the ring each, the ring's cloth, the round boards, the
//! crowd, and the light that says who is ahead.
//!
//! The camera stands still, so everything here is painted once for a fight and a frame lays it down, moves the crowd and
//! the lamps, and lights each half as brightly as its fighter's fight goes.

use bf_core::dmath;

use super::cloth::{self, Cloth, Dye, FLAG_PICS};
use super::gates::{self, GX, MW, Side, rise};
use super::letters::{Hang, Ink, level, small, small_w, tall, tall_w};
use super::mood::{Hold, Look, Print};
use super::people::{Group, Heat, Lit, People, Pose, Seat, Stir, sign_foot};
use super::px::{self, Area, HI, Layer, Px, Smoke, WI, bayer, bulb, change, clamp01, dither, dot, f3, flip, glow};
use super::px::{hold, lerp, mixc, mul, outline, paint, paste, poly, rnd, sprite, star, steps, tone, u3, warp_quad};
use crate::camera::{Cam, V3};
use crate::config::{H, W};
use crate::img::{Img, Rgb8};
use crate::scene::{A, AP, BLUE, CORNERS, FLOOR_Y, POST_H, RED, to_world};
use crate::v3;

/// The camera of the Main Event: it stands still. How it looks down, how far away it is, and the row it looks at.
pub(in crate::ring) const PITCH: f64 = 50.0;
pub(in crate::ring) const DIST: f64 = 27.5;
pub(in crate::ring) const SY: f64 = 312.0;
pub(in crate::ring) const TARGET: V3 = [0.0, 0.25, 0.0];

/// The camera at rest.
pub(super) fn home() -> Cam {
    Cam::new(TARGET, DIST, 0.0, PITCH, 36.0, Some(SY), 0.0, crate::camera::NEAR)
}

// the bowl
const ROWS: usize = 10;
const SEAT_R0: f64 = 6.2;
const ROW_W: f64 = 0.82;
const ROW_H: f64 = 0.40;
/// The round boards: their radius, their foot and their top.
const BOARD_R: f64 = 5.55;
const BOARD: (f64, f64) = (FLOOR_Y + 0.42, FLOOR_Y + 1.22);
/// The height of the picture that runs on them, one row for each step of a lamp.
const BOARD_H: usize = 19;
/// The board behind the ring ends at the inner edges of the two ways down ([`RAMP`]), which come to the ring through its
/// round: the first and the last column of it, and how wide the post at each end is.
const GAP: (i32, i32) = (111, WI - 1 - 111);
const END: i32 = 4;
/// Everything above this row stands behind the ring and is lit by its half's power; what is below is the front rows.
const FAR_ROWS: usize = 340;

/// Everything the two fighters' things are made from.
pub(super) struct Kit {
    pub look: &'static Look,
    pub cloth: [Cloth; 2],
    pub ramp: [[Px; 7]; 2],
    /// Each fighter's colour, as light, and never grey.
    pub col: [Px; 2],
    pub light: [Px; 2],
    pub tint: [Px; 2],
    pub win: usize,
    pub names: [String; 2],
    /// Drifting smoke, wide smoke, and flames.
    pub smoke: [Smoke; 3],
    pub cam: Cam,
}

impl Kit {
    pub(super) fn side(&self, k: usize) -> Side<'_> {
        Side {
            look: self.look,
            cloth: &self.cloth[k],
            ramp: &self.ramp[k],
            light: self.light[k],
            tint: self.tint[k],
            smoke: &self.smoke[0],
        }
    }

    pub(super) fn dye(&self, k: usize) -> Dye<'_> {
        Dye {
            cloth: &self.cloth[k],
            ramp: &self.ramp[k],
            look: self.look,
        }
    }

    /// `WINS!`, or `WIN!` after a name that is many.
    pub(super) fn wins(&self) -> &'static str {
        let n = &self.names[self.win];
        if n.ends_with('S') && !n.ends_with("SS") {
            "WIN!"
        } else {
            "WINS!"
        }
    }
}

/// What the hall shows at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Now {
    pub t: f64,
    /// The picture's number at 30 a second, for what flickers.
    pub f: i64,
    pub beat: f64,
    /// Seconds since the K.O., below 0 before it.
    pub ko: f64,
    /// Seconds since the ring is put back for the next round, below 0 before it.
    pub glide: f64,
    /// Before FIGHT!.
    pub early: bool,
    /// How far the first fighter is ahead, -1 to 1.
    pub lead: f64,
    /// How fresh the last blow each has taken is, 1 to 0, and the last special each has begun.
    pub hit: [f64; 2],
    pub flare: [f64; 2],
    /// How brightly each half burns: 1 is even.
    pub power: [f64; 2],
    pub heat: Heat,
    /// The whole hall is the winner's.
    pub won: bool,
}

/// One of the big things that are the same on both sides, drawn for each and laid together.
struct Sides {
    signs: Layer,
    gates: Layer,
    ramps: Layer,
}

/// One pixel of a round board: its place in the frame, its row on the board and how far along it is.
type Lamp = (u32, u8, i32);

pub(super) struct Hall {
    bowl: Rgb8,
    floor: Layer,
    own: Sides,
    /// The entrances and the ways down when both are the winner's.
    won: Sides,
    /// The board behind the ring and the one before it, and what runs on them: the names, the winner, each one's blow.
    boards: [Vec<Lamp>; 2],
    /// The posts at the ends of the board behind the ring.
    ends: Layer,
    strips: [Rgb8; 4],
    /// The left half's lamps along the way down: `(x, y, size)`.
    lamps: Vec<(f64, f64, f64)>,
    /// How much of a pixel's light is the left half's, and of the dimmed air the haze, for the rows behind the ring.
    left: Vec<f32>,
    haze: Vec<f32>,
    /// The light out of the left entrance, and the two beams over the left half.
    glow: Vec<f32>,
    beam: Vec<f32>,
    /// Where the smoke creeps down on the left half.
    fog: Vec<f32>,
    people: People,
    up: Vec<Seat>,
    mid: Vec<Seat>,
    fans: Vec<Seat>,
    near: Vec<Seat>,
    big: Vec<Seat>,
    /// The banners, big and small, of each fighter, and the flags, small and big, in all their pictures.
    banners: [[Img<u8>; 2]; 2],
    flags: [[Vec<Img<u8>>; 2]; 2],
    /// The corner posts with their cushions, in the order of [`CORNERS`].
    pub posts: [Layer; 4],
}

/// The rows the smoke creeps through.
const FOG: (i32, i32) = (176, 330);
/// Where the banners hang: which of the two, the place of its top, and its own time.
const BANNERS: [(usize, f64, f64, f64); 3] = [(1, 20.0, -12.0, 1.0), (0, 64.0, -14.0, 2.2), (1, 112.0, -14.0, 3.1)];

fn hyp(a: f64, b: f64) -> f64 {
    (a * a + b * b).sqrt()
}

/// A place on a circle round the ring: angle 0 is the far side, growing to the right.
fn round(a: f64, r: f64, y: f64) -> V3 {
    [r * dmath::sin(a), y, -r * dmath::cos(a)]
}

/// Straight lines through points with growing `x`; flat beyond the ends.
fn through(x: f64, pts: &[(f64, f64)]) -> f64 {
    let i = pts.partition_point(|p| p.0 <= x);
    if i == 0 {
        return pts[0].1;
    }
    let Some(b) = pts.get(i) else {
        return pts[i - 1].1;
    };
    let a = pts[i - 1];
    lerp(a.1, b.1, (x - a.0) / (b.0 - a.0))
}

/// The left half's part of a pixel's light, dithered where the halves meet.
pub(super) fn part(x: i32, y: i32) -> f64 {
    steps(clamp01((210.0 - f64::from(x)) / 60.0), 8.0, x, y)
}

impl Hall {
    pub(super) fn new(kit: &Kit) -> Hall {
        let look = kit.look;
        let cam = &kit.cam;
        let row = first_row(cam);
        let sides = |of: [usize; 2]| {
            let mut all = [(); 3].map(|()| sprite(W, H));
            for (k, of) in of.into_iter().enumerate() {
                let s = kit.side(of);
                let (gate, sign) = gates::gate(&s, &row);
                for (a, q) in all.iter_mut().zip([sign, gate, way_down(&s)]) {
                    paste(a, &if k == 1 { flip(&q) } else { q }, 0, 0);
                }
            }
            let [signs, gates, ramps] = all.map(|a| Layer::new(&a));
            Sides { signs, gates, ramps }
        };
        let people = People::new(look.outfit);
        let seats = Seats::new(kit, &people);
        let flag = |big: bool| {
            let (w, h) = if big { (42, 26) } else { (22, 13) };
            [0, 1].map(|k| {
                (0..FLAG_PICS)
                    .map(|p| match look.hold {
                        Hold::Pennant => cloth::pennant(kit.dye(k), w, h, p),
                        _ => cloth::flag(kit.dye(k), w, h, p),
                    })
                    .collect()
            })
        };
        let (glow, beam) = lights(cam);
        let mut left = Vec::with_capacity(W * FAR_ROWS);
        let mut haze = Vec::with_capacity(W * FAR_ROWS);
        for y in 0..FAR_ROWS as i32 {
            for x in 0..WI {
                let (fx, fy) = (f64::from(x), f64::from(y));
                let g = dmath::pow(clamp01(1.0 - hyp((fx - 180.0) / 210.0, (fy - 100.0) / 150.0)), 1.2) * 0.24
                    + clamp01(1.0 - (fy + 6.0) / 110.0) * 0.10;
                left.push(part(x, y) as f32);
                haze.push(steps(g, 8.0, x, y) as f32);
            }
        }
        let boards = [true, false].map(|far| lamps_of(cam, far));
        Hall {
            bowl: bowl(kit),
            floor: Layer::new(&floor(kit)),
            own: sides([0, 1]),
            won: sides([kit.win; 2]),
            ends: Layer::new(&ends(kit, &boards[0])),
            boards,
            strips: strips(kit),
            lamps: edge_lamps(),
            left,
            haze,
            glow,
            beam,
            fog: fog(),
            up: seats.up,
            mid: seats.mid,
            fans: seats.fans,
            near: seats.near,
            big: seats.big,
            people,
            banners: [0, 1].map(|k| {
                [
                    cloth::banner(kit.dye(k), k, 36, 92, 1.5),
                    cloth::banner(kit.dye(k), k, 28, 70, 1.7),
                ]
            }),
            flags: [flag(false), flag(true)],
            posts: posts(kit),
        }
    }

    /// Everyone before the ring.
    pub(super) fn front(&self) -> impl Iterator<Item = &Seat> {
        self.near.iter().chain(&self.big)
    }

    pub(super) fn people(&self) -> &People {
        &self.people
    }

    /// The still layer of the two signs.
    pub(super) fn signs(&self) -> &Layer {
        &self.own.signs
    }

    /// Everything behind, beside and before the ring. `stir`: what the fight does to a seat; `held`: who has a sign
    /// and how far up it is; `fires`: draws the fountains over the entrances.
    pub(super) fn draw(
        &self,
        kit: &Kit,
        now: &Now,
        stir: &dyn Fn(&Seat) -> Stir,
        held: &[(&Held, f64)],
        fires: &dyn Fn(&mut Rgb8),
    ) -> Rgb8 {
        let mut a = self.bowl.clone();
        let img = &mut a;
        let still = (0, 0);
        let crowd = |img: &mut Rgb8, seats: &[Seat], heat: Heat| {
            for s in seats {
                s.draw(img, &self.people, heat, stir(s));
            }
        };
        let sides = if now.won { &self.won } else { &self.own };
        crowd(img, &self.up, now.heat);
        self.pools(img, kit, now, true);
        self.hang(img, kit, now);
        if kit.look.gate == super::mood::Gate::Gala {
            gates::garlands(img, now.t, still);
        }
        sides.gates.lay(img, still);
        crowd(img, &self.mid, now.heat);
        self.floor.lay(img, still);
        let boards = |img: &mut Rgb8, near: bool| {
            for (h, up) in held.iter().filter(|h| h.0.near == near) {
                h.draw(img, &self.people, now, *up);
            }
        };
        boards(img, false);
        self.board(img, kit, now, 0);
        boards(img, true);
        self.wave(img, kit, now, false);
        crowd(img, &self.fans, now.heat);
        sides.ramps.lay(img, still);
        self.run(img, kit, now);
        // (for the light they throw: what stands on them comes at the very end, crisp)
        sides.signs.lay(img, still);
        self.light(img, kit, now);
        fires(img);
        self.board(img, kit, now, 1);
        self.wave(img, kit, now, true);
        crowd(img, &self.near, now.heat);
        let calm = Heat {
            energy: now.heat.energy * 0.5,
            ..now.heat
        };
        crowd(img, &self.big, calm);
        self.pools(img, kit, now, false);
        // the front rows are lit by their half too, but less
        let k = now.power.map(|p| dmath::pow(p, 0.48));
        let own = now.won.then(|| f3(kit.tint[kit.win]).map(|v| v / 190.0));
        change(img, Area::new(0, FAR_ROWS as i32, WI, HI), |x, y, c| {
            let l = part(x, y);
            let g = lerp(k[1], k[0], l);
            let lost = if kit.win == 0 { 1.0 - l } else { l } * 0.5;
            u3(std::array::from_fn(|i| {
                f64::from(c[i]) * g * own.map_or(1.0, |o| lerp(1.0, o[i], lost))
            }))
        });
        a
    }

    /// The beams over the two halves, added to the picture before it blooms.
    pub(super) fn beams(&self, img: &mut Img<f64>, kit: &Kit, power: [f64; 2], (dx, dy): (i32, i32)) {
        let col = [0, 1].map(|k| f3(kit.tint[k]).map(|v| v * power[k].min(1.5) * kit.look.beams));
        for y in 0..HI {
            let sy = (y - dy).clamp(0, HI - 1) as usize;
            for x in 0..WI {
                let sx = (x - dx).clamp(0, WI - 1) as usize;
                let (l, r) = (self.beam[sy * W + sx], self.beam[sy * W + W - 1 - sx]);
                if l + r > 0.0 {
                    let p = img.px_mut(x as usize, y as usize);
                    for i in 0..3 {
                        p[i] += f64::from(l) * col[0][i] + f64::from(r) * col[1][i];
                    }
                }
            }
        }
    }

    /// Two soft pools of light that wander over the people, and the cameras that go off when something happens.
    fn pools(&self, img: &mut Rgb8, kit: &Kit, now: &Now, far: bool) {
        let t = now.t;
        for k in 0..2 {
            let q = k as f64;
            let x = [84.0, 276.0][k] + 62.0 * dmath::sin(t * (0.55 + 0.1 * q) + 2.0 * q);
            let (y, r) = if far {
                (46.0 + 22.0 * dmath::sin(t * 0.8 + q), 46.0)
            } else {
                (574.0 + 26.0 * dmath::cos(t * 0.7 + 2.4 * q), 62.0)
            };
            let own = f3(kit.tint[k]);
            change(img, Area::round(x, y, r, r * 0.6), |i, j, c| {
                let d = hyp((f64::from(i) - x) / r, (f64::from(j) - y) / (r * 0.6));
                let g = (clamp01((1.0 - d) * 3.0) * 4.0 + bayer(i, j) * 0.95).floor() / 4.0;
                if g <= 0.0 {
                    return c;
                }
                u3(std::array::from_fn(|e| {
                    f64::from(c[e]) * (1.0 + 0.55 * g) + g * own[e] * 0.08
                }))
            });
        }
        let n = if (0.0..4.0).contains(&now.ko) && now.glide < 0.0 {
            5
        } else if now.flare[0].max(now.flare[1]) > 0.3 {
            2
        } else {
            i64::from(now.early)
        };
        let seats = if far { &self.up } else { &self.near };
        for j in 0..n {
            let at = now.f + j * 5;
            let (c, u) = (at.div_euclid(9), at.rem_euclid(9));
            if u < 3 && rnd([c, j, i64::from(far)]) < 0.75 {
                let s = &seats[(rnd([c, j, 7 + i64::from(far)]) * seats.len() as f64) as usize];
                let r = if far { 6 } else { 9 } - 2 * u as i32;
                star(img, f64::from(s.x), f64::from(s.y - 3), r, [255, 252, 246], 0.8);
            }
        }
    }

    /// The banners. The loser's fall at the K.O., and the winner's come down in their place.
    fn hang(&self, img: &mut Rgb8, kit: &Kit, now: &Now) {
        for k in 0..2 {
            for (z, x, y, ph) in BANNERS {
                let ph = ph + 1.3 * k as f64;
                let x = if k == 0 { x } else { f64::from(WI) - x };
                let (mut own, mut y) = (k, y);
                if k != kit.win && now.ko >= 0.0 && now.glide < 0.35 {
                    let late = ph.rem_euclid(1.0);
                    if now.ko < 1.45 {
                        let d = (now.ko - 0.25 - 0.12 * late).max(0.0);
                        y += d * d * 420.0;
                    } else {
                        own = kit.win;
                        let down = px::back_out((now.ko - 1.45 - 0.1 * late) / 0.3, 1.3).min(1.0);
                        y -= 100.0 * (1.0 - down) + now.glide.max(0.0) / 0.35 * 110.0;
                    }
                }
                if y < 330.0 {
                    cloth::hang(img, &self.banners[own][z], x, y, now.t, ph);
                }
            }
        }
    }

    /// One of the round boards: the names run on it, and its upper edge is the line of who is ahead.
    fn board(&self, img: &mut Rgb8, kit: &Kit, now: &Now, n: usize) {
        let strip = &self.strips[if now.ko >= 0.0 && now.glide < 0.0 {
            1
        } else if now.hit[0].max(now.hit[1]) > 0.35 {
            // the boards burn in the colour of who has struck
            2 + usize::from(now.hit[0] >= now.hit[1])
        } else {
            0
        }];
        let (w, run) = (strip.w as i32, (now.t * 16.0) as i32);
        let edge = 180.0 + now.lead * 130.0;
        let dark = kit.look.hall[0];
        for &(at, r, u) in &self.boards[n] {
            let c = match r {
                0 => kit.tint[usize::from(f64::from(at % W as u32) >= edge)],
                1 => dark,
                18 => kit.look.hall[4],
                _ => {
                    let p = strip.px((u - run + w / 2).rem_euclid(w) as usize, usize::from(r));
                    [p[0], p[1], p[2]]
                }
            };
            let i = at as usize * 3;
            img.data[i..i + 3].copy_from_slice(&c);
        }
        if n == 0 {
            self.ends.lay(img, (0, 0));
        }
    }

    /// The fans' flags, small ones along the way down and big ones over the front rows; or light sticks that swing.
    fn wave(&self, img: &mut Rgb8, kit: &Kit, now: &Now, near: bool) {
        let (t, beat) = (now.t, now.beat);
        match kit.look.hold {
            Hold::Nothing => {}
            Hold::Stick => {
                if near {
                    self.sticks(img, kit, now);
                }
            }
            Hold::Flag | Hold::Pennant => {
                const AT: [[(f64, i32, f64); 2]; 2] =
                    [[(30.0, 200, 0.0), (4.0, 224, 2.1)], [(3.0, 468, 1.0), (44.0, 566, 3.0)]];
                for (x, y, ph) in AT[usize::from(near)] {
                    for k in 0..2 {
                        let z = ph + 1.7 * k as f64;
                        let own = if near && now.ko > 1.2 && now.glide < 0.0 {
                            kit.win
                        } else {
                            k
                        };
                        let pic = (t * if near { 1.1 } else { 1.4 } + z).rem_euclid(1.0) * FLAG_PICS as f64;
                        let sp = &self.flags[usize::from(near)][own][pic as usize % FLAG_PICS];
                        let x = x + 3.0 * dmath::sin(t * dmath::PI / beat / 2.0 + z);
                        if k == 0 {
                            paste(img, sp, x.round() as i32, y - sp.h as i32);
                        } else {
                            let x = f64::from(WI) - x - sp.w as f64;
                            paste(img, &flip(sp), x.round() as i32, y - sp.h as i32);
                        }
                    }
                }
            }
        }
    }

    fn sticks(&self, img: &mut Rgb8, kit: &Kit, now: &Now) {
        for (j, s) in self.near.iter().enumerate() {
            let Some(k) = s.side.filter(|_| j % 3 == 0) else {
                continue;
            };
            let a = 0.55 * dmath::sin(now.t * dmath::PI / now.beat + j as f64 * 0.02) + ((j % 3) as f64 - 1.0) * 0.15;
            let (x, y) = (f64::from(s.x + if j % 2 == 1 { 9 } else { -9 }), f64::from(s.y - 15));
            let at = |n: i32| (x + dmath::sin(a) * f64::from(n), y - dmath::cos(a) * f64::from(n));
            let (gx, gy) = at(8);
            glow(img, gx, gy, 15.0, mul(kit.tint[k], 0.5), 0.9, 5.0);
            for n in 0..17 {
                let (x, y) = at(n);
                dot(img, x - 1.0, y, kit.tint[k], false);
                dot(img, x + 1.0, y, kit.tint[k], false);
                dot(img, x, y, [250, 254, 255], false);
            }
            for n in 0..3 {
                let (x, y) = at(n);
                dot(img, x - 0.5, y + 3.0, [20, 30, 50], false);
            }
        }
    }

    /// The lamps along the ways down; at a special they run to the ring.
    fn run(&self, img: &mut Rgb8, kit: &Kit, now: &Now) {
        for k in 0..2 {
            for (i, &(x, y, z)) in self.lamps.iter().enumerate() {
                let n = (i / 2) as i64;
                let on = if now.flare[k] > 0.0 {
                    if (n - (now.t * 22.0) as i64).rem_euclid(5) < 2 {
                        1.0
                    } else {
                        0.3
                    }
                } else if (n - (now.t * 5.0) as i64).rem_euclid(6) == 0 {
                    1.0
                } else {
                    0.55
                };
                let x = if k == 0 { x } else { f64::from(WI - 1) - x };
                bulb(img, x.round() as i32, y.round() as i32, z, kit.light[k], on);
            }
        }
    }

    /// The light of the hall behind the ring: each half by its power, the haze, what the entrances throw, the smoke.
    fn light(&self, img: &mut Rgb8, kit: &Kit, now: &Now) {
        let look = kit.look;
        // a pixel is lit by one of nine mixtures of the two halves
        let g: [f64; 9] = std::array::from_fn(|i| {
            let l = i as f64 / 8.0;
            dmath::pow(l * now.power[0] + (1.0 - l) * now.power[1], 0.8)
        });
        let haze = f3(look.haze);
        let lit = [0, 1].map(|k| {
            let own = if now.won { kit.win } else { k };
            f3(kit.tint[own]).map(|v| v * now.power[k] * 0.85 * look.glow)
        });
        let own = now.won.then(|| f3(kit.tint[kit.win]).map(|v| v / 190.0));
        let creep = [0, 1].map(|k| {
            let c = f3(mixc(kit.tint[k], look.fog, 0.45));
            c.map(|v| v * (0.35 + 0.6 * now.power[k]).min(1.2))
        });
        let (o1, o2) = (
            (now.t * 12.0) as i32 % Smoke::SPAN,
            (now.t * 7.0 + 200.0) as i32 % Smoke::SPAN,
        );
        for y in 0..FAR_ROWS {
            for x in 0..W {
                let i = y * W + x;
                let l = f64::from(self.left[i]);
                let k = g[(l * 8.0) as usize];
                let hz = f64::from(self.haze[i]);
                let gl = [f64::from(self.glow[i]), f64::from(self.glow[y * W + W - 1 - x])];
                let p = img.px_mut(x, y);
                let mut c: [f64; 3] =
                    std::array::from_fn(|e| f64::from(p[e]) * k + haze[e] * hz + gl[0] * lit[0][e] + gl[1] * lit[1][e]);
                if let Some(o) = own {
                    let lost = if kit.win == 0 { 1.0 - l } else { l } * 0.34;
                    for e in 0..3 {
                        c[e] *= lerp(1.0, o[e], lost);
                    }
                }
                let (xi, yi) = (x as i32, y as i32);
                if yi >= FOG.0 && yi < FOG.1 {
                    for (k, col) in creep.iter().enumerate() {
                        let fx = if k == 0 { x } else { W - 1 - x };
                        let m = f64::from(self.fog[(yi - FOG.0) as usize * W + fx]);
                        if m <= 0.0 {
                            continue;
                        }
                        let s = if k == 0 { 1 } else { -1 };
                        let n = kit.smoke[0].at(xi + s * o1, yi) * 0.75 + kit.smoke[1].at(xi + s * o2, yi) * 0.6;
                        let f = steps((n * m).min(1.0) * 0.62, 7.0, xi, yi);
                        for e in 0..3 {
                            c[e] += f * col[e];
                        }
                    }
                }
                p.copy_from_slice(&hold(c));
            }
        }
    }
}

// ---------------------------------------------------------------- painted once

/// How low the hall can be seen at each column before the first people.
fn first_row(cam: &Cam) -> Vec<f64> {
    let pts: Vec<V3> = (0..400)
        .map(|i| round(-1.5 + 3.0 * f64::from(i) / 399.0, 7.9, FLOOR_Y + 0.95))
        .collect();
    let line = cam.wp(&pts);
    (0..W).map(|x| through(x as f64, &line)).collect()
}

/// The round steps, darker at the top, each half with a breath of its fighter's colour.
fn bowl(kit: &Kit) -> Rgb8 {
    const SEGMENTS: usize = 112;
    let (hall, cam) = (&kit.look.hall, &kit.cam);
    let mut img = Img::filled(W, H, &hall[0]);
    /// How far away, the corners and the colour.
    type Piece = (f64, [(f64, f64); 4], Px);
    let mut all: Vec<Piece> = Vec::new();
    for row in 0..ROWS {
        let (ra, y) = (SEAT_R0 + row as f64 * ROW_W, FLOOR_Y + row as f64 * ROW_H);
        let rb = ra + ROW_W;
        for i in 0..SEGMENTS {
            let step = 2.0 * dmath::PI / SEGMENTS as f64;
            let (a, b) = (step * i as f64, step * (i + 1) as f64);
            let m = (a + b) / 2.0;
            let u = (m / (dmath::PI / 4.0)).rem_euclid(1.0);
            let aisle = !(0.04..=0.96).contains(&u);
            let top = [
                round(a, ra, y + ROW_H),
                round(b, ra, y + ROW_H),
                round(b, rb, y + ROW_H),
                round(a, rb, y + ROW_H),
            ];
            let riser = [
                round(a, ra, y),
                round(b, ra, y),
                round(b, ra, y + ROW_H),
                round(a, ra, y + ROW_H),
            ];
            for (quad, col, k) in [
                (top, if aisle { hall[4] } else { hall[2] }, 1.0),
                (riser, if aisle { mul(hall[4], 0.65) } else { hall[1] }, 0.8),
            ] {
                let c = v3::mean(&quad);
                if k < 1.0 && v3::dot(v3::sub(cam.pos, c), [-dmath::sin(m), 0.0, dmath::cos(m)]) <= 0.0 {
                    continue;
                }
                let s = cam.wp(&quad);
                let col = mul(col, (0.95 - 0.07 * row as f64) * k);
                all.push((cam.depth(&[c])[0], [s[0], s[1], s[2], s[3]], col));
            }
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, q, c) in &all {
        poly(&mut img, q, *c);
    }
    change(&mut img, Area::FRAME, |x, y, c| {
        let g = (1.0 - (f64::from(y) - 215.0).abs() / 260.0).clamp(0.25, 1.0);
        let l = part(x, y);
        let mut v = f3(c).map(|v| v * g);
        for (k, w) in [(0, l), (1, 1.0 - l)] {
            let grey = (v[0] + v[1] + v[2]) / 3.0;
            let own = f3(kit.tint[k]);
            v = std::array::from_fn(|i| v[i] * (1.0 - 0.30 * w) + grey * own[i] / 190.0 * 0.30 * w);
        }
        dither(v, 4.0, x, y)
    });
    img
}

/// The floor round the ring with the shine of the canvas on it, and the cloth round the ring.
fn floor(kit: &Kit) -> Img<u8> {
    let (cam, hall) = (&kit.cam, &kit.look.hall);
    let mut o = sprite(W, H);
    let (mut xs, mut ys) = (Vec::with_capacity(W * H), Vec::with_capacity(W * H));
    for y in 0..H {
        for x in 0..W {
            xs.push(x as f64);
            ys.push(y as f64);
        }
    }
    let (gx, gz, _) = cam.ground_hit(&xs, &ys, FLOOR_Y);
    paint(&mut o, Area::FRAME, |i, j| {
        let n = j as usize * W + i as usize;
        let (x, z) = (gx[n], gz[n]);
        if x * x + z * z >= 6.2 * 6.2 {
            return None;
        }
        let e = (x + z).abs().max((z - x).abs()) * std::f64::consts::FRAC_1_SQRT_2 - AP;
        let g = clamp01(1.0 - e / 1.7);
        let g = g * g.sqrt();
        let check = ((x * 1.4).floor() + (z * 1.4).floor()).rem_euclid(2.0);
        let c = f3(tone(clamp01(0.16 + 0.32 * g - 0.05 * check), hall, 0.7, i, j));
        let own = f3(kit.tint[usize::from(x >= 0.0)]);
        let f = steps((g - 0.15).max(0.0) * clamp01(x.abs() / 3.0) * 0.34, 6.0, i, j);
        Some(u3(std::array::from_fn(|q| c[q] + f * own[q])))
    });
    let at = |sx: f64, sz: f64, y: f64| cam.wp(&[to_world(sx, sz, y)])[0];
    for (k, (p, q)) in [((-AP, AP), (AP, AP)), ((AP, AP), (AP, -AP))].into_iter().enumerate() {
        let quad = [
            at(p.0, p.1, 0.0),
            at(q.0, q.1, 0.0),
            at(q.0, q.1, FLOOR_Y),
            at(p.0, p.1, FLOOR_Y),
        ];
        warp_quad(&mut o, &ring_cloth(kit, k), quad);
    }
    o
}

/// The cloth round the ring on fighter `k`'s side: a strip of light, then the pattern in folds, and a fringe.
fn ring_cloth(kit: &Kit, k: usize) -> Img<u8> {
    const SIZE: (i32, i32) = (236, 26);
    let (w, h) = SIZE;
    let look = kit.look;
    let own = &kit.ramp[k];
    let dyed: Vec<Px> = look.skirt.map_or_else(|| look.cloth_ramp(own).to_vec(), <[Px]>::to_vec);
    let house = look.skirt.is_some() || look.gold_cloth;
    let piece = kit.cloth[k].cut(w, h, 1.0).every_x(58.0);
    let (lo, hi) = look.cloth;
    let mut a = sprite(w as usize, h as usize);
    paint(&mut a, Area::new(0, 0, w, h), |x, y| {
        let fx = f64::from(x);
        if y >= h - 4 {
            let v = if x % 3 == 0 {
                0.2
            } else {
                0.62 - 0.1 * f64::from(y - h + 4)
            };
            return Some(tone(v, look.metal, 0.4, x, y));
        }
        let fold = 0.10 * dmath::sin(fx * 0.55) + 0.05 * dmath::sin(fx * 0.23 + 1.0);
        let f = match y {
            0 | 1 => 0.92,
            2 => 0.5,
            3 => 0.06,
            _ => lo * 0.7 + (hi - lo) * 0.8 * piece.at(x, y) + fold - 0.010 * f64::from(y),
        };
        Some(if house && (3..6).contains(&y) {
            tone(clamp01(f + 0.3), own, 0.6, x, y)
        } else {
            tone(clamp01(f), &dyed, 0.6, x, y)
        })
    });
    a
}

/// The left way down on the picture: its top left, top right, bottom right and bottom left.
const RAMP: [(f64, f64); 4] = [(50.0, 207.0), (110.0, 204.0), (60.0, 322.0), (-34.0, 326.0)];

/// The way down to the ring: a carpet in the fighter's pattern, metal edges, its inner side.
fn way_down(s: &Side<'_>) -> Img<u8> {
    let (hall, rt) = (&s.look.hall, s.ramp);
    let mut a = sprite(W, H);
    let [tl, tr, br, bl] = RAMP;
    let edge = |y: f64, p: (f64, f64), q: (f64, f64)| lerp(p.0, q.0, (y - p.1) / (q.1 - p.1));
    // its side toward the ring
    let top_at = |x: f64| through(x, &[(br.0, br.1), (tr.0, tr.1)]);
    paint(&mut a, Area::new(58, 200, 113, 350), |x, y| {
        let (fx, fy) = (f64::from(x), f64::from(y));
        let d = fy - top_at(fx);
        let deep = lerp(25.0, 24.0, (fx - br.0) / (tr.0 - br.0));
        if fx < br.0 || fx > tr.0 || d < 0.0 || d > deep {
            return None;
        }
        if (d - 9.0).abs() < 1.2 && y % 12 > 3 {
            return Some(tone(0.72, rt, 0.5, x, y));
        }
        let v = if d < 2.0 {
            0.55
        } else {
            0.26 - d * 0.006 - if y % 12 < 1 { 0.12 } else { 0.0 }
        };
        Some(tone(clamp01(v), hall, 0.7, x, y))
    });
    // the carpet, flat
    const LONG: i32 = 160;
    const WIDE: i32 = 96;
    let piece = s.cloth.cut(60, LONG, 1.15).every_y(62.0);
    let mut flat = sprite(WIDE as usize, LONG as usize);
    paint(&mut flat, Area::new(0, 0, WIDE, LONG), |x, y| {
        let e = x.min(WIDE - 1 - x);
        Some(match e {
            0 | 1 => tone(if e < 1 { 0.60 } else { 0.34 }, hall, 0.5, x, y),
            2 => rt[4],
            3 | 4 => rt[6],
            5 => rt[4],
            6..14 => {
                let v = match y % 20 {
                    0 | 1 => 0.44,
                    2 => 0.24,
                    _ => 0.34,
                };
                tone(v, hall, 0.5, x, y)
            }
            14 => hall[0],
            15..18 => tone(0.74, rt, 0.4, x, y),
            _ => tone(0.16 + 0.48 * piece.at(x - 18, y), rt, 0.6, x, y),
        })
    });
    warp_quad(&mut a, &flat, RAMP);
    // the outer rail
    paint(&mut a, Area::new(-40, 195, 52, 328), |x, y| {
        let (fx, fy) = (f64::from(x), f64::from(y));
        let foot = edge(fy.max(tl.1), tl, bl);
        let d = foot - fx;
        (fy >= tl.1 - 10.0 && fy <= bl.1 && (0.0..=4.0).contains(&d))
            .then(|| tone((0.42 - 0.03 * (d + 2.0)).clamp(0.1, 1.0), hall, 0.6, x, y))
    });
    a
}

/// The places of the lamps along both edges of the left way down, from the entrance to the ring.
fn edge_lamps() -> Vec<(f64, f64, f64)> {
    let [tl, tr, br, bl] = RAMP;
    let mut out = Vec::new();
    for i in 0..15 {
        let u = 0.02 + 0.96 * f64::from(i) / 14.0;
        let v = dmath::pow(u, 1.15);
        let w = lerp(tr.0 - tl.0, br.0 - bl.0, v);
        for (p, q, o) in [(tl, bl, 0.07), (tr, br, -0.07)] {
            out.push((
                lerp(p.0, q.0, v) + o * w,
                lerp(p.1, q.1, v),
                if u < 0.45 { 1.0 } else { 2.0 },
            ));
        }
    }
    out
}

/// The pixels of a round board: the half of the round behind the ring, seen from inside, as far as the ways down leave
/// room for it, or the half before the ring.
fn lamps_of(cam: &Cam, far: bool) -> Vec<Lamp> {
    let mut out = Vec::new();
    let (y0, y1) = BOARD;
    let scale = 17.0 / (y1 - y0);
    let o = cam.pos;
    for y in 0..H {
        let xs: Vec<f64> = (0..W).map(|x| x as f64).collect();
        let rays = cam.pixel_rays(&xs, &vec![y as f64; W]);
        for (x, d) in rays.iter().enumerate() {
            if far && !(GAP.0..=GAP.1).contains(&(x as i32)) {
                continue;
            }
            let a = d[0] * d[0] + d[2] * d[2];
            let b = 2.0 * (o[0] * d[0] + o[2] * d[2]);
            let c = o[0] * o[0] + o[2] * o[2] - BOARD_R * BOARD_R;
            let q = b * b - 4.0 * a * c;
            if q <= 0.0 {
                continue;
            }
            let k = (-b + if far { q.sqrt() } else { -q.sqrt() }) / (2.0 * a);
            let p = [o[0] + k * d[0], o[1] + k * d[1], o[2] + k * d[2]];
            if k <= 0.0 || p[1] < y0 || p[1] > y1 {
                continue;
            }
            let an = dmath::atan2(p[0], -p[2]);
            let s = if far { an } else { (dmath::PI - an.abs()) * an.signum() } * BOARD_R;
            let r = ((y1 - p[1]) / (y1 - y0) * BOARD_H as f64) as u8;
            out.push(((y * W + x) as u32, r.min(18), (s * scale).floor() as i32));
        }
    }
    out
}

/// The two posts that end the board behind the ring, in the metal of the ring's own.
fn ends(kit: &Kit, board: &[Lamp]) -> Img<u8> {
    let white = &kit.look.post;
    let mut a = sprite(W, H);
    for x0 in [GAP.0, GAP.1 + 1 - END] {
        let rows = (board.iter())
            .map(|l| (l.0 as i32 % WI, l.0 as i32 / WI))
            .filter(|p| (x0..x0 + END).contains(&p.0));
        let (top, foot) = rows.fold((HI, 0), |(a, b), p| (a.min(p.1), b.max(p.1)));
        paint(&mut a, Area::new(x0 - 1, top - 3, x0 + END + 1, foot + 2), |x, y| {
            let (u, cap) = (x - x0, y <= top - 1);
            Some(if !(0..END).contains(&u) || y == top - 3 || y == foot + 1 {
                kit.look.hall[0]
            } else if cap {
                white[3]
            } else {
                tone(0.50 - 0.13 * f64::from(u), white, 0.4, x, y)
            })
        });
    }
    a
}

/// What runs on the boards: the two names, who has won, and the names again over the colour of who has struck.
fn strips(kit: &Kit) -> [Rgb8; 4] {
    let look = kit.look;
    let names = &kit.names;
    let both = [
        (names[0].clone(), 0),
        ("VS".to_string(), 2),
        (names[1].clone(), 1),
        ("VS".to_string(), 2),
    ];
    let won = vec![
        ("K.O.".to_string(), 2),
        (format!("{} {}", names[kit.win], kit.wins()), kit.win),
    ];
    std::array::from_fn(|n| {
        let parts: &[(String, usize)] = if n == 1 { &won } else { &both };
        let w: i32 = parts.iter().map(|p| tall_w(&p.0, 1) + 22).sum();
        let hit = n.checked_sub(2);
        let ground = |x: i32, y: i32| match hit {
            Some(k) => mul(kit.tint[k], if (x + y) % 2 == 0 { 0.5 } else { 0.62 }),
            None => look.board.unwrap_or(look.hall[0]),
        };
        let mut a = Img::new(w as usize, BOARD_H, 3);
        paint(&mut a, Area::new(0, 0, w, BOARD_H as i32), |x, y| Some(ground(x, y)));
        let mut x = 11;
        for (txt, k) in parts {
            let own = (*k < 2).then_some(*k);
            let (top, foot) = match own {
                _ if hit.is_some() => ([255, 252, 240], mul([255, 252, 240], 0.8)),
                Some(k) if look.board.is_some() => (mul(kit.tint[k], 0.56), mul(kit.tint[k], 0.38)),
                Some(k) => (kit.light[k], kit.tint[k]),
                None if look.board.is_some() => (look.vs, look.vs),
                None => (look.vs, mul(look.vs, 0.8)),
            };
            tall(&mut a, txt, (x, 4), Hang::Left, Ink::shaded(top, foot), &level);
            x += tall_w(txt, 1) + 22;
        }
        a
    })
}

/// What the left entrance throws on its surroundings, for the rows behind the ring; and its two beams from above.
fn lights(cam: &Cam) -> (Vec<f32>, Vec<f32>) {
    let mut glow = Vec::with_capacity(W * FAR_ROWS);
    for y in 0..FAR_ROWS as i32 {
        for x in 0..WI {
            let (fx, fy) = (f64::from(x), f64::from(y));
            let g = clamp01(1.0 - hyp((fx - 78.0) / 100.0, (fy - 196.0) / 74.0));
            let mut g = g * g.sqrt() * 0.42;
            if fy > 200.0 && fy < 324.0 {
                let u = clamp01((fy - 200.0) / 120.0);
                let cx = 80.0 - 63.0 * u;
                g = g.max(clamp01(1.0 - (fx - cx).abs() / (46.0 + 10.0 * u)) * (1.0 - 0.55 * u) * 0.14);
            }
            g = g.max(0.13 * clamp01(1.0 - hyp((fx - 86.0) / 150.0, (fy - 60.0) / 90.0)));
            glow.push(steps(g, 9.0, x, y) as f32);
        }
    }
    let mut beam = vec![0.0f32; W * H];
    for (x0, x1, w1, k) in [(-8.0, 214.0, 60.0, 0.13), (62.0, 130.0, 44.0, 0.10)] {
        let (dx, dy) = (x1 - x0, 466.0);
        let l2 = dx * dx + dy * dy;
        for y in 0..HI {
            for x in 0..WI {
                let (px, py) = (f64::from(x) - x0, f64::from(y) + 26.0);
                let u = (px * dx + py * dy) / l2;
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                let s = (px * dy - py * dx).abs() / l2.sqrt();
                let q = s / (7.0 + (w1 - 7.0) * u);
                let g = (1.0 - q * q).max(0.0) * (1.0 - 0.85 * u) * k;
                // (smooth: it falls over the ring and the fighters, where the steps of a dither were a screen of dots)
                beam[y as usize * W + x as usize] += g as f32;
            }
        }
    }
    // a beam is fainter over the canvas, which has its own light
    for y in 0..H {
        let xs: Vec<f64> = (0..W).map(|x| x as f64).collect();
        let (gx, gz, _) = cam.ground_hit(&xs, &vec![y as f64; W], 0.0);
        for x in 0..W {
            if (gx[x] + gz[x]).abs().max((gz[x] - gx[x]).abs()) * std::f64::consts::FRAC_1_SQRT_2 < AP {
                beam[y * W + x] *= 0.55;
            }
        }
    }
    (glow, beam)
}

/// Where the smoke comes out of the left entrance and creeps down, 0 to 1.
fn fog() -> Vec<f32> {
    let mut out = Vec::new();
    for y in FOG.0..FOG.1 {
        let fy = f64::from(y);
        let u = clamp01((fy - 200.0) / 120.0);
        let cx = 80.0 - 63.0 * u;
        for x in 0..WI {
            let side = clamp01(1.15 - (f64::from(x) - cx).abs() / (52.0 + 14.0 * u));
            out.push((side * clamp01((fy - 180.0) / 26.0) * clamp01((334.0 - fy) / 40.0)) as f32);
        }
    }
    out
}

/// The four white posts with a cushion in the colours of the fighter whose corner it is; the near and the far one
/// have both. In the order of [`CORNERS`].
fn posts(kit: &Kit) -> [Layer; 4] {
    let white = &kit.look.post;
    std::array::from_fn(|corner| {
        let [sx, sz] = CORNERS[corner];
        let own = match corner {
            RED => Some(0),
            BLUE => Some(1),
            _ => None,
        };
        let foot = kit.cam.wp(&[to_world(sx, sz, 0.0)])[0];
        let top = kit.cam.wp(&[to_world(sx, sz, POST_H)])[0];
        let h = (foot.1 - top.1).round() as i32 + 3;
        let mut a = sprite(11, h as usize);
        paint(&mut a, Area::new(0, 0, 11, h), |x, y| {
            let d = (x - 5).abs();
            let shade = 0.86 - 0.13 * f64::from((x - 3).abs());
            if d <= 5 && y >= h - 4 {
                return Some(tone(clamp01(shade - 0.2), white, 0.4, x, y));
            }
            if d <= 2 && y < 2 {
                return Some(white[4]);
            }
            if d <= 4 && y < 4 {
                return Some(tone(clamp01(shade + 0.1), white, 0.4, x, y));
            }
            if (10..h - 5).contains(&y) && d <= 5 {
                let k = own.unwrap_or(usize::from(x >= 6));
                let v = 0.62 - 0.09 * f64::from((x - 3).abs()) - if (y - 10) % 8 == 7 { 0.16 } else { 0.0 };
                return Some(kit.ramp[k][(v * 7.0 + 0.6).clamp(0.0, 6.0) as usize]);
            }
            (d <= 3).then(|| {
                if y % 9 == 3 {
                    white[1]
                } else {
                    tone(clamp01(shade), white, 0.4, x, y)
                }
            })
        });
        Layer {
            x: foot.0.round() as i32 - 6,
            y: top.1.round() as i32 - 3,
            art: outline(&a, [14, 9, 24]),
        }
    })
}

// ---------------------------------------------------------------- the canvas

/// The canvas as this mood prints it, at `(sx, sz)` of the ring: two rings and a star, and the mood's own print.
pub(in crate::ring) fn print(look: &Look, sx: f64, sz: f64) -> V3 {
    let r = hyp(sx, sz);
    let m = sx.abs().max(sz.abs());
    let hi = f3(look.mark);
    let base = f3(look.canvas);
    let toward = |c: V3, k: f64| std::array::from_fn(|i| lerp(c[i], hi[i], k));
    let mut c = base.map(|v| v * (1.06 - 0.05 * r.min(4.0)));
    if (r - 1.62).abs() < 0.07 {
        c = toward(c, 0.34);
    } else if (r - 1.36).abs() < 0.03 {
        c = toward(c, 0.26);
    }
    let an = dmath::atan2(sz, sx);
    if r < 0.46 + 0.34 * dmath::cos(2.5 * (an + 0.3)).abs() {
        c = toward(c, 0.24);
    }
    if r < 0.24 {
        c = std::array::from_fn(|i| lerp(c[i], base[i], 0.7));
    }
    let out = r > 1.75;
    match look.print {
        Print::Plain => {}
        // rays of a sun, tone on tone
        Print::Rays => {
            if out && m < 2.9 && (an / dmath::PI * 12.0).floor().rem_euclid(2.0) < 0.5 {
                c = c.map(|v| v * 0.90);
            }
        }
        // cuts in the ice
        Print::Facets => {
            let cut = ((sx + sz * 0.35).rem_euclid(1.9) - 0.95).abs() < 0.016
                || ((sz - sx * 0.5).rem_euclid(2.3) - 1.1).abs() < 0.016;
            if out && cut {
                c = c.map(|v| v * 1.13);
            }
            let f = (sx * 1.05 + sz * 0.37).floor() + (sz * 0.87 - sx * 0.43).floor();
            if out && f.rem_euclid(2.0) < 0.5 {
                c = c.map(|v| v * 0.955);
            }
        }
        // a thin golden frame and a fan
        Print::Fan => {
            if (m - 2.62).abs() < 0.022 {
                c = toward(c, 0.8);
            } else if (m - 2.50).abs() < 0.010 {
                c = toward(c, 0.5);
            }
            if ((an / dmath::PI * 16.0).rem_euclid(1.0) - 0.5).abs() < 0.06 && r > 1.72 && r < 2.1 {
                c = toward(c, 0.4);
            }
        }
        // sheets laced together, worn in the middle
        Print::Laced => {
            c = c.map(|v| v * (1.0 + 0.035 * dmath::sin(sx * 23.0) * dmath::sin(sz * 23.0)));
            if out && (sx.abs() - 1.0).abs() < 0.05 && (sz * 9.0).floor().rem_euclid(2.0) < 0.5 {
                c = c.map(|v| v * 0.86);
            }
            if (m - 2.55).abs() < 0.035 {
                let red = [170.0, 44.0, 40.0];
                c = std::array::from_fn(|i| lerp(c[i], red[i], 0.75));
            }
        }
        // one great snowflake
        Print::Flake => {
            let a = (an - dmath::PI / 4.0 + dmath::PI / 6.0).rem_euclid(dmath::PI / 3.0) - dmath::PI / 6.0;
            let (u, v) = (r * dmath::cos(a), (r * dmath::sin(a)).abs());
            let twig = [(2.0, 0.30), (2.28, 0.22), (2.54, 0.14)]
                .iter()
                .any(|&(at, long)| (u - at - v * 0.8).abs() < 0.035 && v < long);
            if v < 0.035 && u > 1.75 && u < 2.75 || twig {
                c = toward(c, 0.5);
            }
        }
    }
    if r > 1.8 && ((sx.abs() - 1.5).abs() < 0.014 || (sz.abs() - 1.5).abs() < 0.014) {
        c = c.map(|v| v * 0.92);
    }
    if m > AP - 0.09 { f3(look.edge) } else { c }
}

/// The whole canvas for two fighters: the print, each one's corner, and a strip of its cloth outside the ropes.
pub(super) fn canvas(kit: &Kit, sx: f64, sz: f64) -> V3 {
    let look = kit.look;
    let m = sx.abs().max(sz.abs());
    if m > AP - 0.09 {
        return f3(look.edge);
    }
    let k = usize::from(sx >= sz);
    if m <= A {
        let c = print(look, sx, sz);
        let to = (sx - sz).abs();
        return if to > 4.84 {
            let own = f3(kit.tint[k]);
            std::array::from_fn(|i| lerp(c[i], own[i], 0.34))
        } else if to > 4.72 {
            let hi = f3(look.mark);
            std::array::from_fn(|i| lerp(c[i], hi[i], 0.5))
        } else {
            c
        };
    }
    let along = if k == 0 {
        if sz.abs() > A { sx } else { sz }
    } else if sx.abs() > A {
        sz
    } else {
        sx
    } * 36.0;
    let across = (m - (A + AP) / 2.0) * 36.0;
    let u = ((along + 29.0).rem_euclid(116.0) - 58.0).abs() - 29.0;
    let (cx, cy) = kit.cloth[k].heart;
    let p = kit.cloth[k].look_up(cx + u, cy + across, false);
    if let Some(c) = look.rim_cloth {
        return f3(c).map(|v| v * (0.78 + 0.36 * p));
    }
    if look.gold_cloth {
        let ramp = look.cloth_ramp(&kit.ramp[k]);
        let i = ((0.16 + 0.52 * p) * 7.0).clamp(0.0, 6.0);
        return f3(ramp[i as usize]);
    }
    f3(kit.tint[k]).map(|v| v * (0.24 + 0.30 * p))
}

// ---------------------------------------------------------------- who sits where

struct Seats {
    up: Vec<Seat>,
    mid: Vec<Seat>,
    fans: Vec<Seat>,
    near: Vec<Seat>,
    big: Vec<Seat>,
}

/// The light on a place: more of its fighter's colour the further out it is.
fn lit(kit: &Kit, x: f64, amb: [f64; 3], key: [f64; 3], rim: f64) -> Lit {
    let light = f3(kit.light[usize::from(x >= 180.0)]);
    let e = ((x - 180.0).abs() / 70.0 + 0.25).min(1.0);
    let air = kit.look.air;
    let q: [f64; 3] = std::array::from_fn(|i| lerp(1.0, light[i] / 215.0, 0.34 * e) * air[i]);
    let edge = f3(kit.look.rim);
    Lit {
        amb: std::array::from_fn(|i| amb[i] * q[i]),
        key: std::array::from_fn(|i| key[i] * q[i]),
        rim: std::array::from_fn(|i| lerp(edge[i], light[i], rim * e)),
    }
}

/// The people of the mood of `kit` and those before the ring, for a card without a hall behind it.
pub(super) fn front_rows(kit: &Kit) -> (People, Vec<Seat>) {
    let people = People::new(kit.look.outfit);
    let Seats { near, big, .. } = Seats::new(kit, &people);
    (people, near.into_iter().chain(big).collect())
}

impl Seats {
    fn new(kit: &Kit, people: &People) -> Seats {
        let cam = &kit.cam;
        let any = |who: &[usize], seed: i64| who[(rnd([seed, 1, 0]) * who.len() as f64) as usize];
        // which fighter someone at `x` is for; about one in eight is for neither
        let side = |x: f64, seed: i64| {
            let k = usize::from(x + rnd([seed, 2, 5]) * 24.0 - 12.0 >= 180.0);
            (rnd([seed, 1, 5]) < 0.88).then_some((k, kit.col[k]))
        };
        let dim = |c: [f64; 3], k: f64| c.map(|v| v * k);
        let (mut up, mut mid, mut near) = (Vec::new(), Vec::new(), Vec::new());
        let far = [true, false].map(|f| people.pick(Group::Far, 5, Some(f)));
        for row in 0..ROWS {
            let (rr, yy) = (SEAT_R0 + row as f64 * ROW_W + 0.42, FLOOR_Y + (row + 1) as f64 * ROW_H);
            let n = (2.0 * dmath::PI * rr / 0.41) as i64;
            for i in 0..n {
                let seed = row as i64 * 1009 + i;
                let a =
                    2.0 * dmath::PI * (i as f64 + 0.5 * (row % 2) as f64) / n as f64 + (rnd([seed, 7, 1]) - 0.5) * 0.07;
                let a = (a + dmath::PI).rem_euclid(2.0 * dmath::PI) - dmath::PI;
                let u = (a / (dmath::PI / 4.0)).rem_euclid(1.0);
                if rnd([seed, 8, 1]) < 0.05 || !(0.035..=0.965).contains(&u) || a.abs() > 1.75 {
                    continue;
                }
                let p = round(a, rr, yy + 0.55);
                let (x, y) = cam.wp(&[p])[0];
                if x <= -14.0 || x >= 374.0 || y <= -14.0 || y >= 420.0 {
                    continue;
                }
                // nobody sits where an entrance, its sign or its way down is
                let xl = if x < 180.0 { x } else { 359.0 - x };
                let v = y - rise(xl);
                let front = row <= 1;
                if front {
                    let l = through(y, &[(207.0, 50.0), (324.0, -34.0)]);
                    let r = through(y, &[(205.0, 110.0), (322.0, 60.0)]);
                    if y > 196.0 && xl > l - 8.0 && xl < r + 6.0 || xl > GX - MW - 24.0 && xl < GX + MW + 23.0 {
                        continue;
                    }
                } else if xl > 8.0 && xl < 164.0 && v > 108.0 && v < 172.0 {
                    continue;
                }
                let k = (1.0 - 0.095 * row as f64).max(0.30);
                let own = side(x, seed);
                let light = lit(kit, x, dim([0.62, 0.56, 0.74], k), dim([0.34, 0.30, 0.38], k), 0.8);
                let who = any(&far[usize::from(own.is_none())], seed);
                let s = Seat::new(people, (x, y), who, seed, own, &light).sits(row, p);
                if front { mid.push(s) } else { up.push(s) }
            }
        }
        for i in 0..6_i64 {
            let q = i as f64;
            let (rr, r, yy) = (6.75 + q * 0.78, 7.6 + q * 1.15, FLOOR_Y + 0.35 + q * 0.16);
            let size = (r.round() as i32).min(12);
            let folk = [true, false].map(|f| people.pick(Group::Near, size, Some(f)));
            let scale = cam.f / cam.depth(&[round(dmath::PI, rr, yy)])[0];
            let n = (2.0 * dmath::PI * rr / (3.75 * r / scale)) as i64;
            for j in 0..n {
                let a = 2.0 * dmath::PI * (j as f64 + 0.5 * (i % 2) as f64) / n as f64;
                let p = round(a, rr, yy + 0.5);
                let (x, y) = cam.wp(&[p])[0];
                if dmath::cos(a) > -0.30 || x <= -20.0 || x >= 380.0 || y < 380.0 || y > 640.0 {
                    continue;
                }
                let seed = 7000 + i * 211 + j;
                let k = (1.0 - 0.13 * q).max(0.30);
                let own = side(x, seed);
                let light = lit(kit, x, dim([0.60, 0.52, 0.70], k), dim([0.42, 0.36, 0.44], k), 0.7);
                let y = y + (rnd([seed, 4, 0]) - 0.5) * 3.0;
                let who = any(&folk[usize::from(own.is_none())], seed);
                near.push(Seat::new(people, (x, y), who, seed, own, &light).sits(i as usize, p));
            }
        }
        let aside = people.pick(Group::Side, 0, None);
        const ALONG: [(f64, f64); 4] = [(26.0, 214.0), (12.0, 232.0), (2.0, 250.0), (14.0, 204.0)];
        let fans = (0..2)
            .flat_map(|k| ALONG.iter().enumerate().map(move |(j, &at)| (k, j, at)))
            .map(|(k, j, (x, y))| {
                let x = if k == 0 { x } else { f64::from(WI - 1) - x };
                let light = lit(kit, x, [0.80, 0.72, 0.82], [0.44, 0.38, 0.42], 0.8);
                let pose = [Pose::Wave(0), Pose::Arms(1), Pose::One(1), Pose::Phone(1)][j];
                let seed = 300 + 17 * j as i64 + 7 * k as i64;
                Seat::new(people, (x, y), aside[j], seed, Some((k, kit.col[k])), &light).posed(pose)
            })
            .collect();
        const LAST: [(f64, f64); 5] = [
            (20.0, 604.0),
            (98.0, 622.0),
            (180.0, 628.0),
            (262.0, 622.0),
            (342.0, 604.0),
        ];
        let big = (people.pick(Group::Big, 0, None).into_iter().zip(LAST).enumerate())
            .map(|(j, (who, (x, y)))| {
                let k = usize::from(x >= 180.0);
                let light = lit(kit, x, [0.17, 0.14, 0.24], [0.13, 0.11, 0.16], 0.85);
                let own = people.folk[who].fan.then_some((k, kit.col[k]));
                Seat::new(people, (x, y), who, 900 + j as i64, own, &light)
                    .posed(Pose::Idle)
                    .sits(9, [0.0; 3])
            })
            .collect();
        for rows in [&mut up, &mut mid, &mut near] {
            rows.sort_by_key(|s| s.y);
        }
        Seats {
            up,
            mid,
            fans,
            near,
            big,
        }
    }
}

// ---------------------------------------------------------------- the ones who asked for the fight

/// Someone who holds a name up beside a way down.
pub(super) struct Held {
    who: Seat,
    board: Img<u8>,
    /// The left end of the board, and its foot under the seat's row.
    left: i32,
    foot: i32,
    /// They stand before the ring's far boards, not behind them.
    near: bool,
}

/// The longest name on a board; a longer one ends in dots.
const HELD_MOST: usize = 16;

impl Hall {
    /// The holder of `name`, on fighter `k`'s side; `n`: the first or the second one there.
    pub(super) fn holder(&self, kit: &Kit, name: &str, k: usize, n: usize) -> Held {
        let look = kit.look;
        let name = &crate::bold::opening::cut(name, HELD_MOST);
        let folk = self.people.pick(Group::Sign, 0, None);
        let who = folk[n % folk.len()];
        let w = small_w(name, 1) + 8;
        let mut a = sprite(w as usize, 13);
        paint(&mut a, Area::new(0, 0, w, 13), |_, y| {
            Some(if y >= 11 { kit.ramp[k][3] } else { look.paper })
        });
        small(&mut a, name, (4, 2), Hang::Left, 1, [34, 20, 48], None);
        let board = outline(&a, [14, 9, 24]);
        // beside the inner edge of the way down; the board never reaches over the middle of the hall
        let (x, y) = (140.0 - 24.0 * n as f64, 187.0 + 17.0 * n as f64);
        let w = board.w as i32;
        let left = (x as i32 - w / 2).min(178 - w);
        let (x, left) = if k == 0 {
            (x, left)
        } else {
            (f64::from(WI) - x, WI - left - w)
        };
        let light = lit(kit, x, [0.86, 0.78, 0.92], [0.50, 0.44, 0.50], 0.8);
        let seat = Seat::new(
            &self.people,
            (x, y),
            who,
            71 + 3 * n as i64,
            Some((k, kit.col[k])),
            &light,
        );
        Held {
            who: seat.posed(Pose::Sign),
            board,
            left,
            foot: sign_foot(self.people.folk[who].r),
            near: n > 0,
        }
    }
}

impl Held {
    /// The middle of the board when it is up.
    pub(super) fn middle(&self) -> (f64, f64) {
        let (w, h) = (self.board.w as f64, self.board.h as f64);
        (
            f64::from(self.left) + w / 2.0,
            f64::from(self.who.y + self.foot - 13) + h / 2.0,
        )
    }

    fn draw(&self, img: &mut Rgb8, people: &People, now: &Now, up: f64) {
        let mut s = self.who.clone();
        let hop = i32::from((now.t / now.beat).rem_euclid(2.0) < 1.0);
        s.y -= hop;
        s.draw(img, people, now.heat, Stir::default());
        if up > 0.0 {
            // it comes up from behind the head
            let low = ((1.0 - up) * 14.0).round() as i32;
            paste(img, &self.board, self.left, self.who.y - hop + self.foot - 13 + low);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The board behind the ring once ran over the top of both ways down.
    #[test]
    fn the_board_behind_the_ring_ends_at_the_ways_down() {
        let inner = RAMP[1].0;
        let board = lamps_of(&home(), true);
        let xs: Vec<f64> = board.iter().map(|l| f64::from(l.0 as i32 % WI)).collect();
        assert!(xs.iter().all(|x| *x > inner && *x < f64::from(WI - 1) - inner));
        // and it reaches as far as they do, with no hole in the middle
        for x in GAP.0..=GAP.1 {
            assert!(xs.contains(&f64::from(x)), "{x}");
        }
        // the one before the ring goes from side to side
        let near = lamps_of(&home(), false);
        assert!([0, WI - 1].iter().all(|x| near.iter().any(|l| l.0 as i32 % WI == *x)));
    }

    /// Weak light in the steps of a dither is a screen of dots over the ring and the fighters.
    #[test]
    fn the_beams_have_no_dots() {
        let beam = lights(&home()).1;
        // (rows of the canvas, away from its edges, where the beam is made fainter)
        for y in 300..340 {
            for x in 60..299 {
                let i = y * W + x;
                assert!((beam[i] - beam[i + 1]).abs() < 0.012, "{x} {y}");
            }
        }
    }
}
