//! The round boards about the ring. Their frame stands still; their lamps are looked up pixel by pixel in a strip of
//! fourteen rows: both names where they can be read whole, left and right of the far post, and arrows that run.

use bf_core::dmath;

use super::super::entrance::px::{Px, clamp01, f3, lerp, mixc, mul, put, tone, u3};
use super::Now;
use super::hall::Kit;
use super::letters::{Set, grown, mask, on};
use super::mood::Lamps;
use crate::camera::Cam;
use crate::config::{H, W};
use crate::img::{Img, Rgb8};
use crate::scene::FLOOR_Y;

/// How far from the middle of the ring they stand, and how high they are.
const R: f64 = 5.55;
const HIGH: f64 = 0.92;
/// The rows of a board, of which the first three and the last two are its frame, and the rows of lamps between them.
const ROWS: i32 = 19;
const LAMP_ROWS: i32 = 14;
/// The length of the strip, and its middle, which is at the far post and at the near one.
const LONG: i32 = 640;
const MID: i32 = LONG / 2;
/// Lamps a world unit on the near boards.
const DENSE: f64 = 32.2;
/// How wide a name may be.
const NAME_W: i32 = 134;

/// One pixel of a board.
struct Spot {
    x: i32,
    y: i32,
    row: i32,
    /// The way along the board, in world units from its middle to the right.
    s: f64,
}

/// The pixels of the half of the round behind the ring, seen from inside, or of the half before it.
fn spots(cam: &Cam, far: bool) -> Vec<Spot> {
    let (y0, y1) = (FLOOR_Y, FLOOR_Y + HIGH);
    let o = cam.pos;
    let xs: Vec<f64> = (0..W).map(|x| x as f64).collect();
    let mut out = Vec::new();
    for y in 0..H {
        for (x, d) in cam.pixel_rays(&xs, &vec![y as f64; W]).iter().enumerate() {
            let a = d[0] * d[0] + d[2] * d[2];
            let b = 2.0 * (o[0] * d[0] + o[2] * d[2]);
            let c = o[0] * o[0] + o[2] * o[2] - R * R;
            let q = b * b - 4.0 * a * c;
            if q <= 0.0 {
                continue;
            }
            let k = (-b + if far { q.sqrt() } else { -q.sqrt() }) / (2.0 * a);
            let p = [o[0] + k * d[0], o[1] + k * d[1], o[2] + k * d[2]];
            let an = dmath::atan2(p[0], -p[2]);
            if k <= 0.0 || p[1] < y0 || p[1] > y1 || (an.abs() < 1.575) != far {
                continue;
            }
            out.push(Spot {
                x: x as i32,
                y: y as i32,
                row: (((y1 - p[1]) / HIGH * f64::from(ROWS)) as i32).min(ROWS - 1),
                s: if far { an } else { (dmath::PI - an.abs()) * an.signum() } * R,
            });
        }
    }
    out
}

/// One lamp that is on the picture.
struct Lamp {
    at: usize,
    /// Its place in the strip.
    lamp: usize,
    /// On the joint of two boards, and one of those that show when they are off.
    joint: bool,
    dot: bool,
}

/// A word on the boards, and the same a pixel larger all round.
struct Word {
    m: Img<u8>,
    round: Img<u8>,
}

impl Word {
    fn new(s: &str, sx: f64) -> Word {
        let mut set = Set {
            gap: 2.0,
            ..Set::new(11, sx, 0.0)
        };
        let mut m = mask(s, set);
        while m.w as i32 > NAME_W {
            set.sx -= 0.04;
            m = mask(s, set);
        }
        Word { round: grown(&m, 1), m }
    }
}

pub(super) struct Boards {
    far: Vec<Lamp>,
    near: Vec<Lamp>,
    names: [Word; 2],
    /// How far from the middle each name stands.
    from: [i32; 2],
    v: Word,
    s: Word,
    ko: Word,
    wins: Word,
}

impl Boards {
    /// Paints the frames into the floor `o`.
    pub(super) fn new(kit: &Kit, o: &mut Img<u8>) -> Boards {
        let m = &kit.look.metal;
        let [far, near] = [true, false].map(|far| {
            let mut out = Vec::new();
            for Spot { x, y, row, s } in spots(&kit.cam, far) {
                let joint = (s * DENSE / 34.0 + 0.5).rem_euclid(1.0) < 0.045;
                let v = match row {
                    0 | 1 => 0.85,
                    r if r >= ROWS - 2 => 0.45,
                    _ => 0.1,
                };
                let c = match row {
                    _ if joint => m[0],
                    0 => m[4],
                    2 => m[0],
                    _ => tone(v, &m[..4], 0.5, x, y),
                };
                put(o, x, y, c);
                if (3..3 + LAMP_ROWS).contains(&row) {
                    let k = if far { x - 180 } else { (s * DENSE).floor() as i32 } + MID;
                    out.push(Lamp {
                        at: y as usize * W + x as usize,
                        lamp: ((row - 3) * LONG + k.rem_euclid(LONG)) as usize,
                        joint,
                        dot: x % 2 == 1 && y % 2 == 1,
                    });
                }
            }
            out
        });
        let names = [0, 1].map(|k| Word::new(&kit.names[k], 1.1));
        Boards {
            far,
            near,
            from: [0, 1].map(|k| if names[k].m.w < 112 { 88 } else { 97 }),
            names,
            v: Word::new("V", 1.1),
            s: Word::new("S", 1.1),
            ko: Word::new("K.O.", 1.35),
            wins: Word::new(kit.wins(), 1.3),
        }
    }

    /// Nothing shows of a board where the cloth round the ring hangs before it.
    pub(super) fn behind(&mut self, cloth: &[bool]) {
        for side in [&mut self.far, &mut self.near] {
            side.retain(|l| !cloth[l.at]);
        }
    }

    /// Lights the lamps.
    pub(super) fn draw(&self, img: &mut Rgb8, kit: &Kit, now: &Now) {
        for (lamps, strip) in [(&self.far, self.strip(kit, now)), (&self.near, near_strip(kit, now))] {
            for l in lamps {
                let c = strip.data.as_chunks::<3>().0[l.lamp];
                let mut c = c.map(u16::from);
                if l.dot && c.iter().all(|v| *v < 110) {
                    c = [c[0] + 14, c[1] + 11, c[2] + 20];
                }
                if l.joint {
                    c = c.map(|v| v / 2);
                }
                img.data[3 * l.at..][..3].copy_from_slice(&c.map(|v| v.min(255) as u8));
            }
        }
    }

    /// The far boards' lamps now.
    fn strip(&self, kit: &Kit, now: &Now) -> Rgb8 {
        let look = kit.look;
        let paint = look.lamps == Lamps::Paint;
        let mut o = Img::new(LONG as usize, LAMP_ROWS as usize, 3);
        let ground = [0, 1].map(|k| {
            let own = mul(kit.col[k], 0.07);
            if paint {
                look.led
            } else {
                std::array::from_fn(|i| own[i].max(look.led[i]))
            }
        });
        let fill = |o: &mut Rgb8, f: &dyn Fn(i32, i32) -> Px| {
            for y in 0..LAMP_ROWS {
                for x in 0..LONG {
                    o.px_mut(x as usize, y as usize).copy_from_slice(&f(x, y));
                }
            }
        };
        let half = |x: i32| usize::from(x >= MID);
        let lit = &kit.lit;
        let white = [255, 246, 224];
        let bright = [255, 250, 236];
        if now.ko >= 0.0 {
            let win = kit.col[kit.win];
            if now.ko < 1.5 {
                // the whole round blinks slowly
                let c = mul(win, if (now.ko * 7.0) as i64 % 2 == 0 { 0.5 } else { 0.14 });
                fill(&mut o, &|_, _| c);
                for x in [-126, -56, 56, 126] {
                    say(kit, &mut o, &self.ko, MID + x, bright);
                }
            } else {
                let c = mul(win, 0.18);
                fill(&mut o, &|_, _| c);
                say(kit, &mut o, &self.names[kit.win], MID - 90, lit[kit.win]);
                say(kit, &mut o, &self.wins, MID + 90, bright);
            }
        } else {
            // the hitter's colour flashes round the hall
            let by = usize::from(now.hit[0] > now.hit[1]);
            let hit = now.hit[1 - by];
            let flash = f3(kit.col[by]).map(|v| v * 0.42 * hit * hit);
            fill(&mut o, &|x, _| {
                let c = f3(ground[half(x)]);
                u3(std::array::from_fn(|i| c[i] + flash[i]))
            });
            // the final stretch: the weaker one's name burns red on the beat
            let weak = usize::from(now.hp[1] < now.hp[0]);
            let red = now.low > 0.5 && (now.t / now.beat).rem_euclid(1.0) < 0.5;
            let ends = [0, 1].map(|k| {
                let c = if red && k == weak { [255, 70, 58] } else { lit[k] };
                let x = if k == 0 { -self.from[0] } else { self.from[1] };
                say(kit, &mut o, &self.names[k], MID + x, c)
            });
            say(kit, &mut o, &self.v, MID - 19, white);
            say(kit, &mut o, &self.s, MID + 20, white);
            // arrows that run towards the ring's corners
            for (k, lit) in lit.iter().enumerate() {
                let (sg, e) = if k == 0 {
                    (-1, ends[0].0 - 7)
                } else {
                    (1, ends[1].1 + 6)
                };
                for i in 0..9 {
                    let p = e + sg * i * 9;
                    let bright = (now.t / now.beat * 2.0 - f64::from(i)).rem_euclid(4.0) < 1.0;
                    let c = mul(*lit, if bright { 1.0 } else { 0.30 });
                    for r in 0..9 {
                        let q = p + sg * (4 - i32::abs(r - 4));
                        for x in q.min(q + sg * 3)..q.max(q + sg * 3) {
                            if (p - MID).abs() < 180 {
                                put(&mut o, x, 3 + r, c);
                            }
                        }
                    }
                }
            }
            // every four bars a light runs through both names from the far post outwards
            let u = now.fought.rem_euclid(now.beat * 16.0);
            if now.fought > 0.0 && u < 1.0 {
                for x in 0..LONG {
                    let d = f64::from((x - MID).abs()) - 300.0 * u / 0.8;
                    let g = if d > 0.0 { 0.72 } else { 1.0 };
                    let w = clamp01(1.0 - (d + 9.0).abs() / 15.0);
                    for y in 0..LAMP_ROWS {
                        let p = o.px_mut(x as usize, y as usize);
                        let c = [p[0], p[1], p[2]];
                        let k = if c.iter().any(|v| *v > 90) { 0.9 } else { 0.28 };
                        p.copy_from_slice(&u3(f3(c).map(|v| v * g + (255.0 - v * g) * w * k)));
                    }
                }
            }
        }
        // lamps along both edges
        let step = (now.t / now.beat * 2.0).floor() as i32;
        for x in 0..LONG {
            for (row, way) in [(0, 1), (LAMP_ROWS - 1, -1)] {
                match look.lamps {
                    // two rows that chase each other
                    Lamps::Rails => {
                        let on = (x - (now.t * 46.0) as i32 * way).rem_euclid(12) < 7;
                        let c = if on {
                            mixc(look.trim[2], [255; 3], 0.3)
                        } else {
                            mul(look.trim[1], 0.4)
                        };
                        put(&mut o, x, row, c);
                    }
                    Lamps::Paint | Lamps::Bulb if x % 6 < 2 => {
                        let on = (x / 6 + step).rem_euclid(3) != 0;
                        put(&mut o, x, row, if on { look.lamp } else { mul(look.lamp, 0.45) });
                    }
                    _ => {}
                }
            }
        }
        o
    }
}

/// Writes a word with its middle at `x`, in the way of the mood's lamps. Gives its ends.
fn say(kit: &Kit, o: &mut Rgb8, w: &Word, x: i32, c: Px) -> (i32, i32) {
    let look = kit.look;
    let x0 = x - w.m.w as i32 / 2;
    let around = if look.lamps == Lamps::Paint {
        mul(look.led, 0.45)
    } else {
        mul(c, 0.34)
    };
    let half = 11 / 2;
    for y in 0..w.round.h as i32 {
        for i in 0..w.round.w as i32 {
            let (j, v) = (i - 1, y - 1);
            if !on(&w.round, i, y) {
                continue;
            }
            let at = |dx: i32, dy: i32| on(&w.m, j + dx, v + dy);
            let col = if !at(0, 0) {
                around
            } else {
                match look.lamps {
                    Lamps::Plain | Lamps::Rails => {
                        if v < half {
                            mixc(c, [255, 252, 240], 0.5)
                        } else {
                            c
                        }
                    }
                    // a tube of light: white hot inside, the pure colour round it
                    Lamps::Neon => {
                        if at(1, 0) && at(-1, 0) || at(0, 1) && at(0, -1) {
                            [255, 250, 232]
                        } else {
                            mixc(mul(c, 0.95), look.gold[3], 0.35)
                        }
                    }
                    // single bulbs: the dark between them shows
                    Lamps::Bulb => match (v + 2) % 3 {
                        1 => mul(c, 0.52),
                        2 => mixc(c, [255, 252, 236], 0.75),
                        _ => mixc(c, [255, 236, 180], 0.35),
                    },
                    // pale letters with a rim of ice on top
                    Lamps::Frost => {
                        if v >= half - 1 {
                            mixc(mul(c, 0.82), [120, 180, 240], 0.35)
                        } else if !at(0, -1) {
                            [255; 3]
                        } else {
                            mixc(c, [190, 226, 255], 0.30)
                        }
                    }
                    // painted by hand: cream with a dark edge
                    Lamps::Paint => {
                        if at(0, 1) {
                            mixc(c, [252, 240, 214], 0.72)
                        } else {
                            mixc(c, [214, 186, 140], 0.5)
                        }
                    }
                }
            };
            put(o, x0 + j, 2 + v, col);
        }
    }
    (x0, x0 + w.m.w as i32)
}

/// The near boards' lamps: mostly behind the scoreboard, so here only arrows run, away from the near post.
fn near_strip(kit: &Kit, now: &Now) -> Rgb8 {
    let mut o = Img::filled(LONG as usize, LAMP_ROWS as usize, &kit.look.led);
    for y in 0..LAMP_ROWS {
        let r = (f64::from(y) - 6.5).abs();
        for x in 0..LONG {
            let side = usize::from(x >= MID);
            let own = kit.col[if now.ko < 0.0 { side } else { kit.win }];
            let u = (f64::from((x - MID).abs()) + r - now.t * 30.0).rem_euclid(22.0);
            let mut c = if u < 4.0 && r < 5.0 {
                mixc(own, [255, 252, 240], 0.35)
            } else if u < 6.0 && r < 6.0 {
                mul(own, 0.5)
            } else {
                kit.look.led
            };
            let hit = if now.ko < 0.0 { now.hit[1 - side] } else { 0.0 };
            if hit > 0.0 {
                let (a, b) = (f3(c), f3(own));
                c = u3(std::array::from_fn(|i| lerp(a[i], a[i] + b[i], 0.5 * hit * hit)));
            }
            o.px_mut(x as usize, y as usize).copy_from_slice(&c);
        }
    }
    o
}
