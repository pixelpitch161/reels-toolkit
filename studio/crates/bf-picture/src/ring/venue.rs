//! The arenas (2026-12-09, `docs/studio/2026-12-09-arenas-design.md`): the twelve venues a fight can be drawn in,
//! picked by the fight file's `picture.venue` (and the Main Event's `picture.venue_mood`). `original` is none of
//! these: the picture is then the one it always was. This module holds each arena's colours, lights and shapes;
//! `venue_draw` and `venue_main` draw them.

use bf_core::dmath;

use crate::camera::V3;
use crate::geometry::prism;
use crate::scene::{
    self, A, AP, BARRIER_R, CORNERS, ColFace, FLOOR_Y, N_ROWS, POST_H, ROPE_Y, ROW_H, ROW_W, STAND_R0, Scene, to_world,
};
use crate::v3;

/// The arenas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Main Event: today's arena upgraded, fighter corners, reacting boards, sparks and streamers; five moods.
    Main,
    /// AR2: concert hall (orchestral).
    Hall,
    /// AR3: open-air rock festival.
    Rock,
    /// AR4: neon grid (electronic).
    Neon,
    /// AR5: smoky jazz club.
    Jazz,
    /// AR6: fiesta plaza (Latin).
    Fiesta,
    /// AR7: barn dance (folk).
    Barn,
    /// AR8: Friday night lights (marching band stadium).
    Lights,
    /// AR9: colosseum at golden hour.
    Colosseum,
    /// AR10: warehouse cage.
    Cage,
    /// AR11: cathedral.
    Cathedral,
    /// AR12: ice rink.
    Rink,
}

impl Kind {
    /// The arena a fight file's `picture.venue` names; `None` for `original` (and any word that is not an arena).
    pub fn from_word(word: &str) -> Option<Kind> {
        Some(match word {
            "main_event" => Kind::Main,
            "concert_hall" => Kind::Hall,
            "rock_festival" => Kind::Rock,
            "neon_grid" => Kind::Neon,
            "jazz_club" => Kind::Jazz,
            "fiesta_plaza" => Kind::Fiesta,
            "barn_dance" => Kind::Barn,
            "friday_night_lights" => Kind::Lights,
            "colosseum" => Kind::Colosseum,
            "warehouse_cage" => Kind::Cage,
            "cathedral" => Kind::Cathedral,
            "ice_rink" => Kind::Rink,
            _ => return None,
        })
    }
}

/// The Main Event's moods (`picture.venue_mood`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    Purple,
    RedHot,
    IceBlue,
    BlackGold,
    Classic,
    WinterGala,
}

impl Mood {
    /// Every mood, in the order of [`bf_core::fightfile::VENUE_MOODS`].
    pub const ALL: [Mood; 6] = [
        Mood::Purple,
        Mood::RedHot,
        Mood::IceBlue,
        Mood::BlackGold,
        Mood::Classic,
        Mood::WinterGala,
    ];

    /// The mood a fight file's `picture.venue_mood` names; Purple for any other word.
    pub fn from_word(word: &str) -> Mood {
        match word {
            "red_hot" => Mood::RedHot,
            "ice_blue" => Mood::IceBlue,
            "black_gold" => Mood::BlackGold,
            "classic_boxing" => Mood::Classic,
            "winter_gala" => Mood::WinterGala,
            _ => Mood::Purple,
        }
    }
}

/// An arena's colours and lights.
#[derive(Clone, Debug)]
pub struct Pal {
    pub bg: V3,
    pub amb: V3,
    pub sky: V3,
    pub spot: V3,
    pub floor_amb: V3,
    pub floor_spill: f64,
    pub crowd: [V3; 8],
    pub spill: f64,
    pub rope: [V3; 3],
    pub rope_mid_fighter: bool,
    pub rope_emit: bool,
    pub rope_w: u32,
    pub beam: f64,
    pub beam_tint: V3,
    pub tint: V3,
    pub lights_k: f64,
}

/// A static prop drawn among the crowd (a table and its candle).
#[derive(Clone, Copy, Debug)]
pub struct Prop {
    pub p: V3,
    pub r: f64,
    pub ph: f64,
}

/// The arena of one picture.
#[derive(Clone, Debug)]
pub struct Venue {
    pub kind: Kind,
    pub pal: Pal,
    pub col: [V3; 2],
    pub props: Vec<Prop>,
    /// The Main Event's mood (Purple in every other arena).
    pub mood: Mood,
    /// How dark its floor is ([`Venue::darkness`]).
    pub dark: f64,
    /// Whether its floor is a pale one ([`Venue::paleness`]).
    pub pale: bool,
}

/// The brightness ([`Venue::paleness`]) from which a floor is a pale one.
const PALE: f64 = 122.0;

pub fn mix(a: V3, b: V3, k: f64) -> V3 {
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * k)
}
pub fn sc(a: V3, k: f64) -> V3 {
    a.map(|v| v * k)
}
pub fn add(a: V3, b: V3) -> V3 {
    std::array::from_fn(|c| a[c] + b[c])
}
pub fn smooth(e0: f64, e1: f64, x: f64) -> f64 {
    let u = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}
/// A hash of two integers in `[0, 1)`.
pub fn h2(a: i64, b: i64) -> f64 {
    let mut x = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 32;
    (x >> 11) as f64 / (1u64 << 53) as f64
}
/// Smooth value noise.
pub fn vnoise(x: f64, y: f64) -> f64 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let s = |v: f64| v * v * (3.0 - 2.0 * v);
    let (xi, yi) = (xi as i64, yi as i64);
    let a = h2(xi, yi);
    let b = h2(xi + 1, yi);
    let c = h2(xi, yi + 1);
    let d = h2(xi + 1, yi + 1);
    let (u, v) = (s(fx), s(fy));
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}
pub fn fbm(x: f64, y: f64) -> f64 {
    0.55 * vnoise(x, y) + 0.3 * vnoise(x * 2.1 + 7.3, y * 2.1 - 3.1) + 0.15 * vnoise(x * 4.3 - 1.7, y * 4.3 + 5.9)
}

/// Whether the font pixel under `(u, v)` is set for text `s` centred on 0, `cell` world units a font pixel
/// (`u` across the screen, `v` down it).
pub fn text_at(s: &str, u: f64, v: f64, cell: f64) -> bool {
    let n = s.chars().count() as f64;
    let (w, h) = (n * 6.0 - 1.0, 7.0);
    let gx = u / cell + w / 2.0;
    let gy = v / cell + h / 2.0;
    if gx < 0.0 || gy < 0.0 || gx >= w || gy >= h {
        return false;
    }
    let (gx, gy) = (gx as usize, gy as usize);
    let (ci, cx) = (gx / 6, gx % 6);
    if cx == 5 {
        return false;
    }
    s.chars()
        .nth(ci)
        .and_then(crate::font::glyph)
        .is_some_and(|g| g[gy][cx])
}

/// World `(X, Z)` of a ring-frame point.
pub fn wxz(sx: f64, sz: f64) -> (f64, f64) {
    let w = to_world(sx, sz, 0.0);
    (w[0], w[2])
}

impl Venue {
    pub fn new(kind: Kind, mood: Mood, col: [V3; 2]) -> Venue {
        let dull = [
            [86.0, 70.0, 118.0],
            [118.0, 74.0, 104.0],
            [70.0, 92.0, 132.0],
            [124.0, 98.0, 84.0],
            [96.0, 70.0, 82.0],
            [74.0, 80.0, 108.0],
            [132.0, 112.0, 70.0],
            [64.0, 104.0, 98.0],
        ];
        let base = Pal {
            bg: [10.0, 8.0, 18.0],
            amb: [0.36, 0.33, 0.44],
            sky: [0.10, 0.08, 0.14],
            spot: [1.05, 1.0, 0.96],
            floor_amb: [0.20, 0.18, 0.26],
            floor_spill: 0.55,
            crowd: dull,
            spill: 0.48,
            rope: [[236.0, 230.0, 222.0], [228.0, 72.0, 78.0], [236.0, 230.0, 222.0]],
            rope_mid_fighter: true,
            rope_emit: false,
            rope_w: 2,
            beam: 1.0,
            beam_tint: [255.0, 246.0, 230.0],
            tint: [1.0, 1.0, 1.0],
            lights_k: 1.0,
        };
        let pal = match kind {
            Kind::Main => Pal { spill: 0.56, ..base },
            Kind::Hall => Pal {
                bg: [14.0, 8.0, 6.0],
                amb: [0.40, 0.32, 0.26],
                sky: [0.12, 0.08, 0.05],
                spot: [1.10, 0.98, 0.84],
                floor_amb: [0.26, 0.18, 0.14],
                crowd: [
                    [34.0, 32.0, 38.0],
                    [226.0, 220.0, 206.0],
                    [96.0, 28.0, 40.0],
                    [38.0, 44.0, 78.0],
                    [58.0, 54.0, 58.0],
                    [196.0, 184.0, 160.0],
                    [26.0, 26.0, 30.0],
                    [120.0, 96.0, 70.0],
                ],
                spill: 0.62,
                rope: [[232.0, 190.0, 104.0], [0.0; 3], [232.0, 190.0, 104.0]],
                beam_tint: [255.0, 226.0, 180.0],
                beam: 1.2,
                tint: [1.05, 0.99, 0.90],
                ..base
            },
            Kind::Rock => Pal {
                bg: [5.0, 5.0, 9.0],
                amb: [0.26, 0.25, 0.32],
                sky: [0.06, 0.06, 0.09],
                spot: [1.12, 1.06, 1.0],
                floor_amb: [0.12, 0.12, 0.15],
                crowd: [
                    [30.0, 30.0, 36.0],
                    [72.0, 24.0, 30.0],
                    [26.0, 32.0, 56.0],
                    [76.0, 76.0, 84.0],
                    [44.0, 40.0, 34.0],
                    [98.0, 24.0, 34.0],
                    [24.0, 44.0, 34.0],
                    [120.0, 120.0, 128.0],
                ],
                spill: 0.62,
                rope: [[60.0, 60.0, 66.0], [0.0; 3], [60.0, 60.0, 66.0]],
                beam: 1.4,
                tint: [1.0, 0.98, 1.02],
                ..base
            },
            Kind::Neon => Pal {
                bg: [4.0, 2.0, 12.0],
                amb: [0.22, 0.18, 0.34],
                sky: [0.06, 0.04, 0.12],
                spot: [0.80, 0.74, 0.96],
                floor_amb: [0.10, 0.08, 0.16],
                floor_spill: 0.3,
                crowd: [
                    [52.0, 40.0, 92.0],
                    [70.0, 34.0, 96.0],
                    [40.0, 50.0, 100.0],
                    [60.0, 44.0, 80.0],
                    [52.0, 40.0, 92.0],
                    [70.0, 34.0, 96.0],
                    [40.0, 50.0, 100.0],
                    [60.0, 44.0, 80.0],
                ],
                spill: 0.8,
                rope: [[60.0, 230.0, 255.0], [0.0; 3], [255.0, 60.0, 200.0]],
                rope_emit: true,
                beam: 0.5,
                beam_tint: [200.0, 160.0, 255.0],
                tint: [1.0, 0.96, 1.06],
                ..base
            },
            Kind::Jazz => Pal {
                bg: [8.0, 6.0, 8.0],
                amb: [0.26, 0.22, 0.24],
                sky: [0.07, 0.05, 0.05],
                spot: [1.10, 0.96, 0.80],
                floor_amb: [0.14, 0.10, 0.10],
                floor_spill: 0.45,
                crowd: [
                    [36.0, 34.0, 40.0],
                    [120.0, 40.0, 44.0],
                    [200.0, 186.0, 160.0],
                    [40.0, 56.0, 86.0],
                    [70.0, 60.0, 50.0],
                    [150.0, 120.0, 60.0],
                    [28.0, 28.0, 32.0],
                    [90.0, 40.0, 70.0],
                ],
                spill: 0.75,
                rope: [[226.0, 184.0, 100.0], [0.0; 3], [226.0, 184.0, 100.0]],
                beam: 1.3,
                beam_tint: [255.0, 220.0, 170.0],
                tint: [1.04, 0.98, 0.94],
                ..base
            },
            Kind::Fiesta => Pal {
                bg: [24.0, 10.0, 26.0],
                amb: [0.42, 0.32, 0.38],
                sky: [0.12, 0.08, 0.12],
                spot: [1.08, 0.98, 0.88],
                floor_amb: [0.26, 0.18, 0.22],
                crowd: [
                    [232.0, 70.0, 96.0],
                    [250.0, 190.0, 50.0],
                    [50.0, 170.0, 120.0],
                    [60.0, 120.0, 220.0],
                    [240.0, 120.0, 40.0],
                    [180.0, 60.0, 170.0],
                    [240.0, 236.0, 226.0],
                    [40.0, 180.0, 200.0],
                ],
                spill: 0.62,
                rope: [[244.0, 92.0, 150.0], [0.0; 3], [250.0, 200.0, 60.0]],
                beam: 0.9,
                beam_tint: [255.0, 220.0, 190.0],
                tint: [1.04, 0.98, 1.0],
                ..base
            },
            Kind::Barn => Pal {
                bg: [12.0, 7.0, 4.0],
                amb: [0.40, 0.30, 0.22],
                sky: [0.12, 0.08, 0.04],
                spot: [1.10, 0.96, 0.78],
                floor_amb: [0.24, 0.17, 0.11],
                crowd: [
                    [150.0, 42.0, 40.0],
                    [52.0, 72.0, 122.0],
                    [200.0, 180.0, 140.0],
                    [92.0, 110.0, 60.0],
                    [160.0, 110.0, 60.0],
                    [62.0, 62.0, 72.0],
                    [180.0, 62.0, 50.0],
                    [120.0, 150.0, 170.0],
                ],
                spill: 0.6,
                rope: [[206.0, 176.0, 116.0], [0.0; 3], [206.0, 176.0, 116.0]],
                beam: 1.1,
                beam_tint: [255.0, 220.0, 160.0],
                tint: [1.05, 0.99, 0.90],
                ..base
            },
            Kind::Lights => Pal {
                bg: [6.0, 10.0, 22.0],
                amb: [0.40, 0.42, 0.50],
                sky: [0.12, 0.13, 0.17],
                spot: [1.04, 1.04, 1.06],
                floor_amb: [0.30, 0.30, 0.36],
                floor_spill: 0.4,
                crowd: [[200.0, 200.0, 206.0]; 8],
                spill: 0.62,
                rope: [[240.0, 240.0, 240.0], [0.0; 3], [240.0, 240.0, 240.0]],
                beam: 0.6,
                beam_tint: [230.0, 240.0, 255.0],
                tint: [0.98, 1.0, 1.04],
                ..base
            },
            Kind::Colosseum => Pal {
                bg: [120.0, 96.0, 70.0],
                amb: [0.46, 0.40, 0.35],
                sky: [0.16, 0.16, 0.18],
                spot: [0.42, 0.36, 0.28],
                floor_amb: [0.62, 0.54, 0.44],
                floor_spill: 0.15,
                crowd: [
                    [236.0, 230.0, 214.0],
                    [220.0, 210.0, 190.0],
                    [176.0, 60.0, 50.0],
                    [120.0, 60.0, 120.0],
                    [200.0, 170.0, 120.0],
                    [230.0, 220.0, 200.0],
                    [140.0, 110.0, 80.0],
                    [210.0, 200.0, 180.0],
                ],
                spill: 0.82,
                rope: [[96.0, 86.0, 78.0], [0.0; 3], [96.0, 86.0, 78.0]],
                beam: 0.0,
                tint: [1.0, 0.97, 0.92],
                lights_k: 0.5,
                ..base
            },
            Kind::Cage => Pal {
                bg: [6.0, 8.0, 8.0],
                amb: [0.26, 0.29, 0.28],
                sky: [0.08, 0.09, 0.09],
                spot: [1.0, 0.96, 0.82],
                floor_amb: [0.16, 0.18, 0.17],
                crowd: [
                    [50.0, 50.0, 56.0],
                    [86.0, 32.0, 32.0],
                    [40.0, 50.0, 62.0],
                    [92.0, 92.0, 98.0],
                    [62.0, 58.0, 42.0],
                    [30.0, 30.0, 34.0],
                    [116.0, 44.0, 30.0],
                    [50.0, 72.0, 52.0],
                ],
                spill: 0.6,
                rope: [[150.0, 150.0, 156.0], [0.0; 3], [150.0, 150.0, 156.0]],
                beam: 0.4,
                beam_tint: [255.0, 230.0, 180.0],
                tint: [0.97, 1.02, 0.98],
                ..base
            },
            Kind::Cathedral => Pal {
                bg: [6.0, 6.0, 12.0],
                amb: [0.30, 0.30, 0.40],
                sky: [0.08, 0.08, 0.12],
                spot: [0.96, 0.96, 1.04],
                floor_amb: [0.20, 0.20, 0.26],
                crowd: [
                    [44.0, 42.0, 58.0],
                    [74.0, 52.0, 62.0],
                    [104.0, 94.0, 84.0],
                    [52.0, 62.0, 74.0],
                    [124.0, 114.0, 104.0],
                    [32.0, 32.0, 42.0],
                    [84.0, 74.0, 94.0],
                    [64.0, 52.0, 42.0],
                ],
                spill: 0.62,
                rope: [[226.0, 190.0, 110.0], [0.0; 3], [226.0, 190.0, 110.0]],
                beam: 0.5,
                beam_tint: [220.0, 230.0, 255.0],
                tint: [0.98, 0.99, 1.04],
                ..base
            },
            Kind::Rink => Pal {
                bg: [8.0, 12.0, 22.0],
                amb: [0.40, 0.44, 0.54],
                sky: [0.12, 0.14, 0.20],
                spot: [0.96, 1.0, 1.06],
                floor_amb: [0.22, 0.24, 0.30],
                crowd: [
                    [200.0, 44.0, 44.0],
                    [40.0, 62.0, 144.0],
                    [230.0, 230.0, 234.0],
                    [30.0, 30.0, 40.0],
                    [240.0, 200.0, 40.0],
                    [92.0, 92.0, 104.0],
                    [60.0, 140.0, 84.0],
                    [164.0, 60.0, 64.0],
                ],
                spill: 0.6,
                rope: [[236.0, 240.0, 246.0], [0.0; 3], [236.0, 240.0, 246.0]],
                beam: 0.8,
                beam_tint: [230.0, 240.0, 255.0],
                tint: [0.97, 1.0, 1.05],
                ..base
            },
        };
        let mut props = Vec::new();
        if kind == Kind::Jazz {
            // cabaret tables on the tiers, about every 2.2 units
            for row in (0..N_ROWS).step_by(2) {
                let rr = STAND_R0 + row as f64 * ROW_W + 0.42;
                let yy = FLOOR_Y + (row + 1) as f64 * ROW_H;
                let n = (2.0 * dmath::PI * rr / 2.3) as usize;
                for k in 0..n {
                    let a = 2.0 * dmath::PI * (k as f64 + 0.37 * row as f64) / n as f64;
                    props.push(Prop {
                        p: [rr * dmath::sin(a), yy, -rr * dmath::cos(a)],
                        r: 0.34,
                        ph: h2(row as i64, k as i64),
                    });
                }
            }
        }
        let mut v = Venue {
            kind,
            pal,
            col,
            props,
            mood: if kind == Kind::Main { mood } else { Mood::Purple },
            dark: 0.0,
            pale: false,
        };
        v.main_moods();
        v.dark = v.darkness();
        v.pale = v.paleness() >= PALE;
        v
    }

    /// How dark the floor is: 0 a mid-toned or bright one, 1 a near-black one (the Neon Grid's, the Rock
    /// Festival's, the Main Event's in black and gold), by the mean of the canvas.
    fn darkness(&self) -> f64 {
        let mean = self.mean(|c| c.iter().sum::<f64>() / 3.0);
        // 27, 37 and 51 are the three; the next is the Jazz Club's 70, then 95 and over
        ((75.0 - mean) / 20.0).clamp(0.0, 1.0)
    }

    /// How bright the floor looks: the mean of the canvas, green counting most.
    fn paleness(&self) -> f64 {
        self.mean(|c| 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2])
    }

    /// The mean of `of` over the canvas.
    fn mean(&self, of: impl Fn(V3) -> f64) -> f64 {
        const SIDE: i32 = 10;
        let mut sum = 0.0;
        for i in -SIDE..=SIDE {
            for j in -SIDE..=SIDE {
                let at = |v: i32| A * f64::from(v) / f64::from(SIDE);
                sum += of(self.canvas(at(i), at(j), 0.0));
            }
        }
        sum / f64::from((2 * SIDE + 1) * (2 * SIDE + 1))
    }

    /// Whether this is the Main Event (its picks MR1 MB1 MK1 MK2 MM1 MM2 are always on there).
    pub fn main(&self) -> bool {
        self.kind == Kind::Main
    }

    /// The Main Event mood's colour ramp, dark end and light end; `None` is the purple.
    pub fn tone(&self) -> Option<(V3, V3)> {
        match self.mood {
            Mood::Purple => None,
            Mood::RedHot => Some(([40.0, 4.0, 8.0], [255.0, 150.0, 130.0])),
            Mood::IceBlue => Some(([4.0, 18.0, 40.0], [190.0, 236.0, 255.0])),
            Mood::BlackGold => Some(([12.0, 10.0, 6.0], [250.0, 214.0, 140.0])),
            Mood::Classic => Some(([20.0, 12.0, 8.0], [236.0, 214.0, 180.0])),
            Mood::WinterGala => Some(([10.0, 16.0, 44.0], [232.0, 242.0, 255.0])),
        }
    }

    /// Recolours `c` along the mood's ramp, keeping its brightness.
    pub fn rc(&self, c: V3) -> V3 {
        match self.tone() {
            Some((d, l)) => {
                let lum = (0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]) / 255.0;
                let k = (lum * 1.6).min(1.0);
                std::array::from_fn(|i| (d[i] + (l[i] - d[i]) * k) * (0.35 + 0.65 * lum / k.max(0.05)).min(1.0))
            }
            None => c,
        }
    }

    /// The Main Event mood's light and colours (the ropes stay the fighters' colours in every mood: MR1).
    fn main_moods(&mut self) {
        if self.mood == Mood::RedHot {
            self.pal.bg = [16.0, 4.0, 6.0];
            self.pal.amb = [0.46, 0.26, 0.26];
            self.pal.sky = [0.14, 0.05, 0.05];
            self.pal.spot = [1.10, 0.96, 0.90];
            self.pal.floor_amb = [0.26, 0.12, 0.12];
            self.pal.beam_tint = [255.0, 220.0, 200.0];
            self.pal.tint = [1.05, 0.97, 0.95];
        }
        if self.mood == Mood::IceBlue {
            self.pal.bg = [4.0, 8.0, 18.0];
            self.pal.amb = [0.28, 0.36, 0.48];
            self.pal.sky = [0.06, 0.10, 0.16];
            self.pal.spot = [0.96, 1.02, 1.10];
            self.pal.floor_amb = [0.14, 0.20, 0.28];
            self.pal.beam_tint = [220.0, 240.0, 255.0];
            self.pal.tint = [0.96, 1.0, 1.05];
        }
        if self.mood == Mood::BlackGold {
            self.pal.bg = [8.0, 6.0, 4.0];
            self.pal.amb = [0.36, 0.32, 0.26];
            self.pal.sky = [0.10, 0.08, 0.05];
            self.pal.spot = [1.10, 1.02, 0.88];
            self.pal.floor_amb = [0.18, 0.15, 0.10];
            self.pal.beam_tint = [255.0, 232.0, 180.0];
            self.pal.tint = [1.04, 1.0, 0.93];
            self.pal.crowd = self.pal.crowd.map(|c| sc(c, 0.8));
        }
        if self.mood == Mood::Classic {
            self.pal.bg = [12.0, 8.0, 6.0];
            self.pal.amb = [0.42, 0.36, 0.30];
            self.pal.sky = [0.12, 0.09, 0.06];
            self.pal.spot = [1.14, 1.02, 0.84];
            self.pal.floor_amb = [0.22, 0.17, 0.12];
            self.pal.beam_tint = [255.0, 226.0, 170.0];
            self.pal.tint = [1.06, 1.0, 0.90];
        }
    }

    /// Restyles the scene: the skirt, the posts, the stands and the crowd.
    pub fn restyle(&self, s: &mut Scene) {
        s.skirt_faces = self.skirt_faces();
        let corner_col = s.corner_col;
        s.posts = std::array::from_fn(|c| self.post_faces(c, corner_col[c]));
        for st in &mut s.stands {
            let r = v3::norm([st.q[0][0], 0.0, st.q[0][2]]);
            let row = (((r - STAND_R0) / ROW_W).round().max(0.0) as usize).min(N_ROWS - 1);
            let top = st.n[1] > 0.5;
            let k = (st.am / (2.0 * dmath::PI) * 56.0).floor() as i64;
            st.col = self.stand_col(row, k, st.am, top);
        }
        match self.kind {
            Kind::Jazz => {
                let props = &self.props;
                s.crowd.retain(|q| {
                    props
                        .iter()
                        .any(|t| (t.p[1] - q.p[1]).abs() < 0.05 && v3::norm(v3::sub(t.p, q.p)) < 0.75)
                        && v3::norm(v3::sub(q.p, [0.0, q.p[1], 0.0])) > 0.0
                });
            }
            Kind::Cathedral => {
                // pews: an aisle every 45 degrees
                s.crowd.retain(|q| {
                    let a = dmath::atan2(q.p[0], -q.p[2]);
                    let u = (a / (dmath::PI / 4.0)).rem_euclid(1.0);
                    (0.08..0.92).contains(&u)
                });
            }
            Kind::Main | Kind::Lights | Kind::Hall => {
                // aisles
                let n = if self.kind == Kind::Hall { 6.0 } else { 8.0 };
                s.crowd.retain(|q| {
                    let a = dmath::atan2(q.p[0], -q.p[2]);
                    let u = (a / (2.0 * dmath::PI / n)).rem_euclid(1.0);
                    !(u < 0.035 || u > 0.965)
                });
            }
            _ => {}
        }
    }

    fn stand_col(&self, row: usize, k: i64, am: f64, top: bool) -> V3 {
        let aisle = |n: f64| {
            let u = (am / (2.0 * dmath::PI / n)).rem_euclid(1.0);
            u < 0.04 || u > 0.96
        };
        match self.kind {
            Kind::Main => self.rc(if aisle(8.0) {
                if top { [92.0, 84.0, 112.0] } else { [60.0, 52.0, 80.0] }
            } else if top {
                [54.0, 46.0, 74.0]
            } else {
                [40.0, 34.0, 58.0]
            }),
            Kind::Hall => {
                if aisle(6.0) {
                    return if top { [110.0, 30.0, 34.0] } else { [70.0, 44.0, 30.0] };
                }
                if !top && row % 3 == 2 {
                    [186.0, 146.0, 74.0]
                } else if top {
                    [124.0, 26.0, 38.0]
                } else {
                    [64.0, 38.0, 28.0]
                }
            }
            Kind::Rock => {
                if top {
                    [30.0, 30.0, 36.0]
                } else {
                    [18.0, 18.0, 22.0]
                }
            }
            Kind::Neon => {
                if top {
                    [16.0, 12.0, 30.0]
                } else if row.is_multiple_of(2) {
                    [70.0, 20.0, 110.0]
                } else {
                    [12.0, 10.0, 24.0]
                }
            }
            Kind::Jazz => {
                if top {
                    [70.0, 26.0, 34.0]
                } else {
                    [30.0, 22.0, 20.0]
                }
            }
            Kind::Fiesta => {
                let pal = [
                    [214.0, 96.0, 80.0],
                    [228.0, 176.0, 80.0],
                    [70.0, 160.0, 150.0],
                    [200.0, 110.0, 150.0],
                ];
                let c = pal[(k.div_euclid(7) as usize + row / 3) % 4];
                if top { sc(c, 0.62) } else { sc(c, 0.42) }
            }
            Kind::Barn => {
                let g = 0.85 + 0.3 * h2(k, row as i64);
                if top {
                    sc([120.0, 84.0, 52.0], g)
                } else {
                    sc([70.0, 46.0, 28.0], g)
                }
            }
            Kind::Lights => {
                if top {
                    [150.0, 156.0, 168.0]
                } else {
                    [64.0, 70.0, 82.0]
                }
            }
            Kind::Colosseum => {
                let g = 0.92 + 0.14 * h2(k, row as i64);
                if top {
                    sc([170.0, 150.0, 120.0], g)
                } else {
                    sc([112.0, 92.0, 70.0], g)
                }
            }
            Kind::Cage => {
                if top {
                    [62.0, 64.0, 68.0]
                } else {
                    [36.0, 38.0, 42.0]
                }
            }
            Kind::Cathedral => {
                if aisle(8.0) {
                    if top { [120.0, 116.0, 110.0] } else { [70.0, 66.0, 62.0] }
                } else if top {
                    [82.0, 52.0, 36.0]
                } else {
                    [46.0, 28.0, 20.0]
                }
            }
            Kind::Rink => {
                let c = if row < 4 {
                    [40.0, 70.0, 150.0]
                } else if row < 7 {
                    [150.0, 40.0, 50.0]
                } else {
                    [40.0, 70.0, 150.0]
                };
                if top { c } else { sc(c, 0.55) }
            }
        }
    }

    /// The platform's skirt in strips (folds, boards), three bands high.
    fn skirt_faces(&self) -> Vec<ColFace> {
        let c = [(AP, AP), (AP, -AP), (-AP, -AP), (-AP, AP)];
        let strips = 14usize;
        let mut out = Vec::new();
        for k in 0..4 {
            let (a, b) = (c[k], c[(k + 1) % 4]);
            let mid = to_world((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, 0.0);
            let mut n = v3::div(mid, v3::norm(mid) + 1e-9);
            n[1] = 0.0;
            let n = v3::div(n, v3::norm(n));
            for j in 0..strips {
                let (u0, u1) = (j as f64 / strips as f64, (j + 1) as f64 / strips as f64);
                let pa = (a.0 + (b.0 - a.0) * u0, a.1 + (b.1 - a.1) * u0);
                let pb = (a.0 + (b.0 - a.0) * u1, a.1 + (b.1 - a.1) * u1);
                for (band, (y0, y1)) in [(FLOOR_Y, -0.32), (-0.32, -0.18), (-0.18, 0.0)].into_iter().enumerate() {
                    let col = self.skirt_col(band, j, k);
                    out.push(ColFace {
                        q: vec![
                            to_world(pa.0, pa.1, y0),
                            to_world(pb.0, pb.1, y0),
                            to_world(pb.0, pb.1, y1),
                            to_world(pa.0, pa.1, y1),
                        ],
                        n,
                        col,
                    });
                }
            }
        }
        out
    }

    fn skirt_col(&self, band: usize, j: usize, side: usize) -> V3 {
        let odd = j % 2 == 1;
        let g = |a: V3, k: f64| if odd { sc(a, k) } else { a };
        match self.kind {
            Kind::Main => {
                let c = [[34.0, 30.0, 58.0], [150.0, 140.0, 184.0], [34.0, 30.0, 58.0]][band];
                if band == 1 {
                    // MR1: the apron stripe in each fighter's colour on their half
                    let side = if side == 0 || side == 3 {
                        self.col[0]
                    } else {
                        self.col[1]
                    };
                    sc(side, 0.85)
                } else {
                    self.rc(c)
                }
            }
            Kind::Hall => match band {
                1 => [214.0, 170.0, 84.0],
                _ => g([128.0, 22.0, 34.0], 0.7),
            },
            Kind::Rock => match band {
                1 => {
                    if j % 4 < 2 {
                        [230.0, 190.0, 30.0]
                    } else {
                        [26.0, 26.0, 28.0]
                    }
                }
                _ => g([26.0, 26.0, 30.0], 0.8),
            },
            Kind::Neon => match band {
                1 => {
                    if side.is_multiple_of(2) {
                        [255.0, 70.0, 210.0]
                    } else {
                        [70.0, 230.0, 255.0]
                    }
                }
                _ => [14.0, 10.0, 24.0],
            },
            Kind::Jazz => match band {
                1 => [206.0, 164.0, 80.0],
                _ => [24.0, 20.0, 24.0],
            },
            Kind::Fiesta => match band {
                1 => [[236.0, 76.0, 140.0], [250.0, 200.0, 60.0], [60.0, 180.0, 150.0]][j % 3],
                _ => g([44.0, 150.0, 156.0], 0.85),
            },
            Kind::Barn => match band {
                1 => [226.0, 216.0, 196.0],
                _ => g([146.0, 42.0, 32.0], 0.8),
            },
            Kind::Lights => match band {
                1 => [232.0, 186.0, 50.0],
                _ => g([30.0, 42.0, 96.0], 0.9),
            },
            Kind::Colosseum => match band {
                1 => [222.0, 204.0, 168.0],
                0 => {
                    if j % 3 == 1 {
                        [60.0, 44.0, 32.0]
                    } else {
                        [184.0, 160.0, 124.0]
                    }
                }
                _ => [196.0, 172.0, 134.0],
            },
            Kind::Cage => match band {
                1 => {
                    if j.is_multiple_of(2) {
                        [220.0, 190.0, 40.0]
                    } else {
                        [30.0, 30.0, 30.0]
                    }
                }
                _ => [70.0, 72.0, 76.0],
            },
            Kind::Cathedral => match band {
                1 => [210.0, 176.0, 96.0],
                _ => g([88.0, 84.0, 90.0], 0.82),
            },
            Kind::Rink => match band {
                0 => [236.0, 200.0, 40.0],
                1 => [40.0, 70.0, 170.0],
                _ => [232.0, 236.0, 242.0],
            },
        }
    }

    fn post_faces(&self, corner: usize, corner_col: V3) -> Vec<ColFace> {
        let w = to_world(CORNERS[corner][0], CORNERS[corner][1], 0.0);
        let mut out = Vec::new();
        let mut add = |r: f64, y0: f64, y1: f64, col: V3, sides: usize| {
            for (q, n) in prism(w[0], w[2], r, y0, y1, sides, None, 0.0, (0.0, 0.0)) {
                out.push(ColFace { q, n, col });
            }
        };
        let pads = |add: &mut dyn FnMut(f64, f64, f64, V3, usize), r: f64, col: V3| {
            for y in ROPE_Y {
                add(r, y - 0.11, y + 0.11, col, 6);
            }
        };
        match self.kind {
            Kind::Main => {
                let gold = self.mood == Mood::BlackGold;
                let cc = CORNERS[corner];
                let wx = to_world(cc[0], cc[1], 0.0)[0];
                let side = if wx < 0.0 { self.col[0] } else { self.col[1] };
                let post = if gold {
                    [214.0, 170.0, 70.0]
                } else {
                    self.rc([190.0, 190.0, 204.0])
                };
                // MR1: the corner pads in the fighter's colour on their half
                let pad = side;
                add(0.085, 0.0, POST_H, post, 6);
                pads(&mut add, 0.16, pad);
                add(
                    0.11,
                    POST_H,
                    POST_H + 0.06,
                    if gold {
                        [250.0, 220.0, 130.0]
                    } else {
                        self.rc([220.0, 220.0, 230.0])
                    },
                    6,
                );
            }
            Kind::Hall | Kind::Jazz => {
                add(0.07, 0.0, POST_H, [214.0, 172.0, 92.0], 8);
                add(0.12, 0.0, 0.08, [190.0, 150.0, 76.0], 8);
                pads(&mut add, 0.14, corner_col);
                add(0.12, POST_H, POST_H + 0.14, [236.0, 196.0, 110.0], 8);
                if self.kind == Kind::Jazz {
                    add(0.16, POST_H + 0.14, POST_H + 0.42, [250.0, 236.0, 200.0], 8);
                }
            }
            Kind::Rock => {
                add(0.15, 0.0, POST_H + 0.3, [178.0, 182.0, 190.0], 4);
                pads(&mut add, 0.19, corner_col);
                add(0.2, POST_H + 0.3, POST_H + 0.45, [40.0, 40.0, 44.0], 4);
            }
            Kind::Neon => {
                add(0.09, 0.0, POST_H, [26.0, 22.0, 40.0], 6);
                pads(&mut add, 0.15, sc(corner_col, 1.15));
                add(0.12, POST_H, POST_H + 0.1, [255.0, 255.0, 255.0], 6);
            }
            Kind::Fiesta => {
                add(0.09, 0.0, POST_H, [44.0, 156.0, 160.0], 6);
                pads(&mut add, 0.16, corner_col);
                add(0.17, POST_H, POST_H + 0.12, [250.0, 140.0, 40.0], 8);
            }
            Kind::Barn => {
                add(0.13, 0.0, POST_H + 0.1, [122.0, 86.0, 52.0], 5);
                pads(&mut add, 0.17, corner_col);
                add(0.08, POST_H + 0.1, POST_H + 0.36, [60.0, 50.0, 40.0], 6);
            }
            Kind::Lights => {
                add(0.08, 0.0, POST_H, [246.0, 206.0, 40.0], 6);
                pads(&mut add, 0.16, corner_col);
                add(0.1, POST_H, POST_H + 0.05, [250.0, 230.0, 120.0], 6);
            }
            Kind::Colosseum => {
                add(0.18, 0.0, POST_H, [212.0, 196.0, 160.0], 8);
                add(0.22, 0.0, 0.12, [190.0, 172.0, 136.0], 8);
                pads(&mut add, 0.21, corner_col);
                add(0.24, POST_H, POST_H + 0.18, [150.0, 96.0, 44.0], 8);
            }
            Kind::Cage => {
                add(0.1, 0.0, POST_H + 0.25, [30.0, 30.0, 34.0], 6);
                add(0.16, POST_H - 0.1, POST_H + 0.12, corner_col, 6);
            }
            Kind::Cathedral => {
                add(0.06, 0.0, POST_H + 0.3, [50.0, 46.0, 44.0], 6);
                pads(&mut add, 0.14, corner_col);
                add(0.16, POST_H + 0.3, POST_H + 0.36, [60.0, 56.0, 52.0], 6);
                for off in [-0.12, 0.0, 0.12] {
                    for (q, n) in prism(
                        w[0] + off,
                        w[2],
                        0.035,
                        POST_H + 0.36,
                        POST_H + 0.56,
                        5,
                        None,
                        0.0,
                        (0.0, 0.0),
                    ) {
                        out.push(ColFace {
                            q,
                            n,
                            col: [240.0, 232.0, 210.0],
                        });
                    }
                }
            }
            Kind::Rink => {
                add(0.085, 0.0, POST_H, [236.0, 238.0, 244.0], 6);
                pads(&mut add, 0.16, corner_col);
                add(0.11, POST_H, POST_H + 0.06, [40.0, 70.0, 170.0], 6);
            }
        }
        out
    }

    /// The top of a post (for its lamp, flame or candles).
    pub fn post_top(&self, corner: usize) -> V3 {
        let w = to_world(CORNERS[corner][0], CORNERS[corner][1], 0.0);
        let h = match self.kind {
            Kind::Jazz => POST_H + 0.3,
            Kind::Colosseum => POST_H + 0.3,
            Kind::Cathedral => POST_H + 0.6,
            Kind::Rock => POST_H + 0.5,
            Kind::Barn => POST_H + 0.3,
            _ => POST_H + 0.1,
        };
        [w[0], h, w[2]]
    }

    // ------------------------------------------------------------------ the floor around the ring
    /// The arena floor's albedo and glow at world `(x, z)`.
    pub fn floor(&self, x: f64, z: f64, t: f64, beat: f64) -> (V3, V3) {
        let r = (x * x + z * z).sqrt();
        let none = [0.0; 3];
        match self.kind {
            Kind::Main => {
                let check = 1.0 + 0.06 * (((x * 1.2).floor() + (z * 1.2).floor()).rem_euclid(2.0));
                (self.rc(sc([46.0, 40.0, 62.0], check)), none)
            }
            Kind::Hall => {
                // red carpet with a gold border near the pit wall
                let mut c = sc([120.0, 22.0, 34.0], 0.9 + 0.1 * vnoise(x * 6.0, z * 6.0));
                if (r - (BARRIER_R - 0.35)).abs() < 0.08 {
                    c = [196.0, 150.0, 70.0];
                }
                (c, none)
            }
            Kind::Rock => {
                let c = sc([34.0, 34.0, 38.0], 0.85 + 0.3 * fbm(x * 2.0, z * 2.0));
                (c, none)
            }
            Kind::Neon => {
                let gx = (x / 0.7).rem_euclid(1.0);
                let gz = (z / 0.7).rem_euclid(1.0);
                let line = (gx < 0.06 || gz < 0.06) as i32 as f64;
                let pulse = 0.55 + 0.45 * dmath::exp(-(t.rem_euclid(beat)) / 0.2);
                let wave = 0.5 + 0.5 * dmath::sin(r * 3.0 - t * 4.0);
                (
                    [12.0, 10.0, 20.0],
                    sc(
                        mix([255.0, 50.0, 200.0], [60.0, 220.0, 255.0], wave),
                        line * 0.45 * pulse,
                    ),
                )
            }
            Kind::Jazz => {
                let u = ((x + z) * 2.2).rem_euclid(1.0);
                let v = ((x - z) * 2.2).rem_euclid(1.0);
                let diamond = ((u - 0.5).abs() + (v - 0.5).abs() < 0.18) as i32 as f64;
                (mix([66.0, 20.0, 30.0], [150.0, 110.0, 60.0], diamond * 0.35), none)
            }
            Kind::Fiesta => {
                // cobbles
                let (cx, cz) = (x * 3.2, z * 3.2 + 0.5 * (x * 3.2).floor());
                let fx = cx.rem_euclid(1.0) - 0.5;
                let fz = cz.rem_euclid(1.0) - 0.5;
                let d = (fx * fx + fz * fz).sqrt();
                let g = 0.85 + 0.3 * h2(cx.floor() as i64, cz.floor() as i64);
                let c = if d > 0.44 {
                    [70.0, 56.0, 52.0]
                } else {
                    sc([150.0, 118.0, 100.0], g)
                };
                (c, none)
            }
            Kind::Barn => {
                let s = fbm(x * 3.0, z * 3.0);
                let straw = (vnoise(x * 18.0, z * 3.0) > 0.78) as i32 as f64;
                (
                    mix(
                        sc([118.0, 90.0, 56.0], 0.8 + 0.4 * s),
                        [214.0, 186.0, 110.0],
                        straw * 0.6,
                    ),
                    none,
                )
            }
            Kind::Lights => {
                // running track with lane lines
                if r > 4.55 {
                    let lane = ((r - 4.55) / 0.22).rem_euclid(1.0);
                    let c = if lane < 0.1 {
                        [236.0, 236.0, 236.0]
                    } else {
                        [176.0, 72.0, 52.0]
                    };
                    (c, none)
                } else {
                    ([52.0, 110.0, 56.0], none)
                }
            }
            Kind::Colosseum => {
                let s = fbm(x * 1.5, z * 1.5);
                let rake = 0.97 + 0.03 * dmath::sin(r * 22.0);
                (sc([180.0, 150.0, 108.0], (0.86 + 0.24 * s) * rake), none)
            }
            Kind::Cage => {
                let s = fbm(x * 1.2, z * 1.2);
                let stain = smooth(0.62, 0.75, fbm(x * 0.7 + 3.0, z * 0.7));
                let mut c = mix(
                    sc([110.0, 110.0, 106.0], 0.8 + 0.3 * s),
                    [40.0, 40.0, 38.0],
                    stain * 0.7,
                );
                // painted hazard line
                if (r - 5.0).abs() < 0.09 {
                    let a = dmath::atan2(x, z);
                    c = if (a * 12.0).rem_euclid(1.0) < 0.5 {
                        [220.0, 190.0, 40.0]
                    } else {
                        [30.0, 30.0, 30.0]
                    };
                }
                (c, none)
            }
            Kind::Cathedral => {
                let (u, v) = ((x / 0.9).floor() as i64, (z / 0.9).floor() as i64);
                let c = if (u + v).rem_euclid(2) == 0 {
                    [200.0, 196.0, 190.0]
                } else {
                    [36.0, 34.0, 40.0]
                };
                (sc(c, 0.92 + 0.12 * vnoise(x * 4.0, z * 4.0)), none)
            }
            Kind::Rink => ([30.0, 32.0, 40.0], none),
        }
    }

    // ------------------------------------------------------------------ the canvas
    /// The canvas's albedo at ring-frame `(sx, sz)`.
    pub fn canvas(&self, sx: f64, sz: f64, _t: f64) -> V3 {
        let r = (sx * sx + sz * sz).sqrt();
        let (x, z) = wxz(sx, sz);
        let m = sx.abs().max(sz.abs());
        let inside = m <= A;
        let edge = m > AP - 0.08;
        match self.kind {
            Kind::Main => {
                let mut c = scene::canvas_albedo(sx, sz);
                if self.mood == Mood::Classic {
                    // classic: an off-white canvas, worn
                    // (0.85 of the first off-white: room for the fighters' light to show on it)
                    c = if inside {
                        sc([167.0, 160.0, 146.0], 0.92 + 0.08 * fbm(x * 3.0, z * 3.0))
                    } else {
                        [150.0, 30.0, 34.0]
                    };
                } else if self.mood == Mood::BlackGold {
                    // black and gold: a near-black canvas with a gold border
                    c = if inside {
                        sc([44.0, 40.0, 34.0], 0.9 + 0.1 * fbm(x * 3.0, z * 3.0))
                    } else {
                        [200.0, 160.0, 70.0]
                    };
                } else {
                    c = self.rc(c);
                }
                c
            }
            Kind::Hall => {
                if edge {
                    return [214.0, 170.0, 84.0];
                }
                if !inside {
                    let inlay = (m - 3.32).abs() < 0.035;
                    return if inlay {
                        [220.0, 178.0, 90.0]
                    } else {
                        [70.0, 40.0, 26.0]
                    };
                }
                // planks along sx
                let pw = 0.34;
                let row = (sz / pw).floor();
                let off = h2(row as i64, 3) * 2.4;
                let seg = ((sx + off) / 2.4).floor();
                let tone = 0.86 + 0.24 * h2(row as i64, seg as i64);
                let grain = 0.92 + 0.08 * dmath::sin(sx * 9.0 + 3.0 * vnoise(sx * 1.5, row * 3.1) * 4.0 + row);
                let mut c = sc([178.0, 122.0, 72.0], tone * grain);
                let fz = (sz / pw).rem_euclid(1.0);
                let fx = ((sx + off) / 2.4).rem_euclid(1.0);
                if fz < 0.06 || fx < 0.012 {
                    c = sc(c, 0.62);
                }
                // stage marks: a gold centre medallion ring
                if (r - 1.45).abs() < 0.04 {
                    c = mix(c, [236.0, 190.0, 96.0], 0.6);
                }
                c
            }
            Kind::Rock => {
                if edge || (!inside && m > AP - 0.3) {
                    // hazard stripes
                    let s = ((sx + sz) * 2.2).rem_euclid(1.0) < 0.5;
                    return if s { [232.0, 192.0, 30.0] } else { [24.0, 24.0, 24.0] };
                }
                if !inside {
                    let d = (dmath::sin(sx * 14.0) * dmath::sin(sz * 14.0)).abs() > 0.8;
                    return if d {
                        [150.0, 154.0, 160.0]
                    } else {
                        [104.0, 108.0, 114.0]
                    };
                }
                let fx = ((sx + A) / 1.5).rem_euclid(1.0);
                let fz = ((sz + A) / 1.5).rem_euclid(1.0);
                let mut c = sc([44.0, 44.0, 50.0], 0.85 + 0.3 * fbm(sx * 2.0, sz * 2.0));
                if fx < 0.015 || fz < 0.015 {
                    c = [22.0, 22.0, 26.0];
                }
                // tape marks
                for (k, (cx, cz)) in [(-1.6, -1.6), (1.6, 1.6), (1.7, -1.5), (-1.5, 1.7)].iter().enumerate() {
                    let (dx, dz) = (sx - cx, sz - cz);
                    let on = (dx.abs() < 0.32 && dz.abs() < 0.32) && ((dx - dz).abs() < 0.06 || (dx + dz).abs() < 0.06);
                    if on {
                        c = if k < 2 {
                            [236.0, 236.0, 230.0]
                        } else {
                            [240.0, 200.0, 40.0]
                        };
                    }
                }
                // a big stencilled star in the middle
                let ang = dmath::atan2(sz, sx);
                let star = r < 0.55 + 0.55 * dmath::pow((dmath::cos(2.5 * (ang + 0.3))).abs(), 3.0);
                if star && r < 1.15 && r > 0.0 {
                    c = mix(c, [200.0, 200.0, 210.0], 0.16);
                }
                c
            }
            Kind::Neon => {
                if edge {
                    return [255.0, 120.0, 230.0];
                }
                if !inside {
                    return [20.0, 14.0, 36.0];
                }
                [22.0, 18.0, 40.0]
            }
            Kind::Jazz => {
                if edge {
                    return [210.0, 168.0, 84.0];
                }
                if !inside {
                    return [26.0, 22.0, 26.0];
                }
                // herringbone parquet
                let (u, v) = (x / 0.18, z / 0.18);
                let col_i = (u / 2.0).floor();
                let up = (col_i as i64).rem_euclid(2) == 0;
                let w = if up { v + u } else { v - u };
                let blk = (w / 4.0).floor();
                let fw = (w / 4.0).rem_euclid(1.0);
                let fu = (u / 2.0).rem_euclid(1.0);
                let tone = 0.8 + 0.3 * h2(col_i as i64, blk as i64);
                let mut c = sc([112.0, 70.0, 42.0], tone);
                if fw < 0.04 || fu < 0.04 {
                    c = sc(c, 0.6);
                }
                if (r - 1.5).abs() < 0.03 || (r - 1.4).abs() < 0.015 {
                    c = mix(c, [220.0, 176.0, 90.0], 0.7);
                }
                c
            }
            Kind::Fiesta => {
                if edge {
                    return [240.0, 236.0, 226.0];
                }
                if !inside {
                    let i = (((sx + sz) / 0.45).floor() as i64 + ((sx - sz) / 0.45).floor() as i64).rem_euclid(2);
                    return if i == 0 {
                        [40.0, 80.0, 176.0]
                    } else {
                        [244.0, 196.0, 60.0]
                    };
                }
                let (u, v) = (sx / 0.75, sz / 0.75);
                let (fu, fv) = (u.rem_euclid(1.0), v.rem_euclid(1.0));
                if fu < 0.05 || fv < 0.05 {
                    return [214.0, 196.0, 170.0];
                }
                let g = 0.9 + 0.16 * h2(u.floor() as i64, v.floor() as i64);
                let mut c = sc([190.0, 100.0, 64.0], g);
                // talavera medallion
                if r < 1.5 {
                    let ang = dmath::atan2(sz, sx);
                    let petal = (dmath::cos(8.0 * ang)).abs();
                    let ring = (r - 1.38).abs() < 0.07 || (r - 0.55).abs() < 0.05;
                    let blue = ring || (r > 0.62 && r < 1.25 && r < 0.75 + 0.5 * petal && r > 0.7);
                    c = if blue {
                        [40.0, 70.0, 170.0]
                    } else if r < 0.5 && petal > 0.6 {
                        [246.0, 196.0, 50.0]
                    } else {
                        [236.0, 230.0, 214.0]
                    };
                }
                c
            }
            Kind::Barn => {
                if edge {
                    return [140.0, 100.0, 62.0];
                }
                if !inside {
                    return sc([106.0, 74.0, 46.0], 0.9 + 0.2 * vnoise(sx * 3.0, sz * 9.0));
                }
                let pw = 0.5;
                let col = (sx / pw).floor();
                let off = h2(col as i64, 9) * 3.0;
                let seg = ((sz + off) / 3.0).floor();
                let tone = 0.82 + 0.3 * h2(col as i64, seg as i64);
                let grain = 0.9 + 0.1 * dmath::sin(sz * 6.0 + 5.0 * vnoise(col * 2.0, sz * 0.8));
                let mut c = sc([176.0, 136.0, 90.0], tone * grain);
                let fx = (sx / pw).rem_euclid(1.0);
                let fz = ((sz + off) / 3.0).rem_euclid(1.0);
                if fx < 0.05 || fz < 0.008 {
                    c = sc(c, 0.55);
                }
                // nails
                if (fx - 0.5).abs() < 0.06 && (fz < 0.03 || fz > 0.97) {
                    c = [60.0, 56.0, 50.0];
                }
                // knots
                let kn = vnoise(sx * 5.0 + 11.0, sz * 5.0);
                if kn > 0.86 {
                    c = sc(c, 0.7);
                }
                // straw
                if vnoise(sx * 24.0, sz * 4.0 + col) > 0.9 && vnoise(sx * 3.0, sz * 3.0) > 0.62 {
                    c = [222.0, 196.0, 120.0];
                }
                c
            }
            Kind::Lights => {
                if edge {
                    return [240.0, 240.0, 240.0];
                }
                if !inside {
                    return [40.0, 92.0, 48.0];
                }
                // mowing stripes across the screen, yard lines down it
                let stripe = ((z / 0.75).floor() as i64).rem_euclid(2) == 0;
                let mut c = if stripe {
                    [74.0, 146.0, 72.0]
                } else {
                    [62.0, 128.0, 62.0]
                };
                c = sc(c, 0.95 + 0.1 * vnoise(x * 9.0, z * 9.0));
                let yl = (x / 1.0).rem_euclid(1.0);
                if yl < 0.035 || yl > 0.965 {
                    c = [236.0, 236.0, 236.0];
                }
                let hash = (x / 0.2).rem_euclid(1.0) < 0.2 && ((z - 1.4).abs() < 0.08 || (z + 1.4).abs() < 0.08);
                if hash {
                    c = [236.0, 236.0, 236.0];
                }
                // yard numbers
                for (k, n) in [(-2i32, "20"), (-1, "30"), (1, "30"), (2, "20")] {
                    if text_at(n, x - k as f64 * 1.0 - 0.0, z - 2.2, 0.06) || text_at(n, x - k as f64, z + 2.2, 0.06) {
                        c = [236.0, 236.0, 236.0];
                    }
                }
                // midfield logo: a circle split in the fighters' colours
                if r < 0.95 {
                    let left = x < 0.0;
                    let fc = if left { self.col[0] } else { self.col[1] };
                    if r > 0.82 {
                        c = [236.0, 236.0, 236.0];
                    } else {
                        c = mix(c, fc, 0.55);
                    }
                }
                c
            }
            Kind::Colosseum => {
                if edge {
                    return [210.0, 190.0, 156.0];
                }
                if !inside {
                    let (u, v) = (((sx + sz) / 0.6).floor() as i64, ((sx - sz) / 0.6).floor() as i64);
                    let g = 0.88 + 0.16 * h2(u, v);
                    let fu = ((sx + sz) / 0.6).rem_euclid(1.0);
                    return if fu < 0.06 {
                        [120.0, 104.0, 80.0]
                    } else {
                        sc([186.0, 166.0, 130.0], g)
                    };
                }
                let s = fbm(sx * 1.6, sz * 1.6);
                let rake = 0.97 + 0.03 * dmath::sin((sx - sz) * 16.0 + 1.5 * vnoise(sx, sz));
                let mut c = sc([172.0, 142.0, 104.0], (0.86 + 0.22 * s) * rake);
                // footprints
                let (fu, fv) = ((sx * 2.0).rem_euclid(1.0), (sz * 2.0).rem_euclid(1.0));
                if h2((sx * 2.0).floor() as i64, (sz * 2.0).floor() as i64) > 0.86
                    && (dmath::pow(fu - 0.5, 2.0) + dmath::pow(fv - 0.5, 2.0) * 0.4) < 0.02
                {
                    c = sc(c, 0.82);
                }
                c
            }
            Kind::Cage => {
                if edge {
                    return [140.0, 80.0, 50.0];
                }
                if !inside {
                    return [80.0, 84.0, 88.0];
                }
                let s = fbm(sx * 1.4, sz * 1.4);
                let stain = smooth(0.6, 0.72, fbm(sx * 0.9 + 5.0, sz * 0.9 - 2.0));
                let mut c = mix(
                    sc([112.0, 108.0, 102.0], 0.88 + 0.18 * s),
                    [80.0, 70.0, 64.0],
                    stain * 0.25,
                );
                if (r - 2.1).abs() < 0.06 {
                    c = mix(c, [200.0, 40.0, 40.0], 0.45);
                }
                c
            }
            Kind::Cathedral => {
                if edge {
                    return [30.0, 28.0, 34.0];
                }
                if !inside {
                    return sc([168.0, 164.0, 158.0], 0.9 + 0.12 * fbm(sx * 3.0, sz * 3.0));
                }
                let row = (sz / 0.8).floor();
                let off = h2(row as i64, 1) * 0.8;
                let (fu, fv) = (((sx + off) / 0.8).rem_euclid(1.0), (sz / 0.8).rem_euclid(1.0));
                let g = 0.82 + 0.22 * h2(((sx + off) / 0.8).floor() as i64, row as i64);
                let mut c = sc([112.0, 108.0, 104.0], g * (0.9 + 0.15 * fbm(sx * 3.0, sz * 3.0)));
                if fu < 0.04 || fv < 0.04 {
                    c = sc(c, 0.55);
                }
                // inlaid compass rose
                let ang = dmath::atan2(sz, sx);
                if r < 1.3 && r > 0.0 {
                    let star = r < 0.25 + 1.0 * dmath::pow((dmath::cos(2.0 * ang)).abs(), 8.0);
                    if star {
                        c = mix(c, [210.0, 176.0, 100.0], 0.35);
                    }
                    if (r - 1.25).abs() < 0.03 {
                        c = mix(c, [210.0, 176.0, 100.0], 0.4);
                    }
                }
                c
            }
            Kind::Rink => {
                if edge {
                    return [240.0, 200.0, 40.0];
                }
                if !inside {
                    return [190.0, 196.0, 206.0];
                }
                // (0.85 of the first ice: room for the fighters' light to show on it)
                let mut c = sc([124.0, 139.0, 158.0], 0.94 + 0.08 * fbm(sx * 2.0, sz * 2.0));
                // skate scratches
                let sx2 = vnoise(sx * 0.7, sz * 0.7) * 20.0;
                if ((sx * 1.3 + sz * 2.1 + sx2).rem_euclid(1.0)) < 0.03 {
                    c = add(c, [16.0, 16.0, 16.0]);
                }
                // blue lines and the red centre line (across the screen)
                if (x - 1.6).abs() < 0.07 || (x + 1.6).abs() < 0.07 {
                    c = [60.0, 92.0, 200.0];
                }
                if x.abs() < 0.05 {
                    c = [200.0, 44.0, 56.0];
                }
                if (r - 1.2).abs() < 0.035 {
                    c = [60.0, 92.0, 200.0];
                }
                if r < 0.12 {
                    c = [60.0, 92.0, 200.0];
                }
                c
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_core::fightfile::{VENUE_MOODS, VENUES};

    /// Every arena word a fight file may hold names an arena here (`original` none), every mood word a mood.
    #[test]
    fn every_venue_and_mood_word_is_drawn() {
        assert_eq!(Kind::from_word(VENUES[0]), None);
        let kinds: Vec<Kind> = VENUES[1..]
            .iter()
            .map(|w| Kind::from_word(w).unwrap_or_else(|| panic!("{w} has no arena")))
            .collect();
        for (i, k) in kinds.iter().enumerate() {
            assert!(!kinds[..i].contains(k), "{k:?} twice");
        }
        let moods: Vec<Mood> = VENUE_MOODS.iter().map(|w| Mood::from_word(w)).collect();
        assert_eq!(
            moods,
            [
                Mood::Purple,
                Mood::RedHot,
                Mood::IceBlue,
                Mood::BlackGold,
                Mood::Classic
            ]
        );
        // a mood only means something in the Main Event
        let col = [[200.0, 80.0, 40.0], [40.0, 80.0, 200.0]];
        assert_eq!(Venue::new(Kind::Neon, Mood::RedHot, col).mood, Mood::Purple);
        assert_eq!(Venue::new(Kind::Main, Mood::RedHot, col).mood, Mood::RedHot);
    }

    /// The floors a dark effect is lost on are the three near-black ones; on every mid-toned or bright one it
    /// reads as it is.
    #[test]
    fn the_dark_floors_are_the_near_black_ones() {
        let col = [[200.0, 80.0, 40.0], [40.0, 80.0, 200.0]];
        let dark = |kind: Kind, mood: Mood| Venue::new(kind, mood, col).dark;
        for w in &VENUES[1..] {
            let d = dark(Kind::from_word(w).expect("an arena"), Mood::Purple);
            match *w {
                "neon_grid" | "rock_festival" => assert_eq!(d, 1.0, "{w}"),
                "jazz_club" => assert!((0.0..0.5).contains(&d), "{w}: {d}"),
                _ => assert_eq!(d, 0.0, "{w}"),
            }
        }
        for w in &VENUE_MOODS {
            let d = dark(Kind::Main, Mood::from_word(w));
            assert_eq!(d, if *w == "black_gold" { 1.0 } else { 0.0 }, "{w}");
        }
    }

    /// The floors a pale effect is lost on.
    #[test]
    fn the_pale_floors_are_the_bright_ones() {
        let col = [[200.0, 80.0, 40.0], [40.0, 80.0, 200.0]];
        let pale = |kind: Kind, mood: Mood| Venue::new(kind, mood, col).pale;
        let bright = ["fiesta_plaza", "friday_night_lights", "colosseum", "ice_rink"];
        for w in &VENUES[1..] {
            let kind = Kind::from_word(w).expect("an arena");
            assert_eq!(pale(kind, Mood::Purple), bright.contains(w), "{w}");
        }
        for w in &VENUE_MOODS {
            assert_eq!(pale(Kind::Main, Mood::from_word(w)), *w == "classic_boxing", "{w}");
        }
    }
}
