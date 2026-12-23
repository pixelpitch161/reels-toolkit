//! The festival's crowd, drawn person by person: we stand behind and above them, so each is a back, a head of hair (or a
//! hat) and what its arms do, lit from the front by the stage. A body is in three dark tones of its side's colour with
//! a crisp one pixel rim where the stage's light catches hair, shoulders and raised arms; the rim and the tones fall
//! off from the front rows to the foot of the frame, which goes nearly dark.
//!
//! Who stands where and how each looks never changes ([`People::new`]); what they do this moment comes from the crowd's
//! part in the match ([`super::crowd::Crowd`]) as an [`Act`] a person.

use bf_core::dmath;
use bf_core::rng::Generator;

use super::festival::{LIGHT, LINE};
use super::geo::Geo;
use super::pen::mix;
use crate::boxlook::{Frame, View, fill_poly};
use crate::camera::V3;
use crate::config::{H, W};
use crate::ring::bayer;

/// A head's radius, floor units; every size of a person is drawn in heads.
pub const HEAD: f64 = 14.0;
/// How high over the field a head's middle is.
pub const HEAD_H: f64 = 62.0;
/// How far past the stage's front edge the fence stands, and how high it is over the field.
pub const RAIL: f64 = 50.0;
const RAIL_H: f64 = 46.0;
/// How far past the stage's front edge the first row stands, and how far apart the rows are.
pub const FIRST_ROW: f64 = 70.0;
const ROW: f64 = 56.0;
/// How far apart people stand in the first row, and how much further in each row behind it.
const APART: (f64, f64) = (57.0, 1.1);
/// How far from the stage's edge the people beside it and in its gaps stay, floor units.
const CLEAR: f64 = 37.0;
/// How much higher someone sits who rides on another's shoulders.
const RIDE: f64 = 54.0;
/// How much further than the whole-stage view shows the crowd goes on to the sides and toward its foot, floor units: the
/// camera may look aside after a diver, and down at the hands that catch it.
const PAST: (f64, f64) = (135.0, 110.0);

/// What a person wears on its head, or its hair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hair {
    Short,
    Long,
    Bun,
    Curls,
    Tail,
    Cap,
    Hat,
    Beanie,
    Bald,
}

const HAIRS: [Hair; 14] = [
    Hair::Short,
    Hair::Long,
    Hair::Cap,
    Hair::Short,
    Hair::Bun,
    Hair::Curls,
    Hair::Long,
    Hair::Tail,
    Hair::Hat,
    Hair::Short,
    Hair::Beanie,
    Hair::Bald,
    Hair::Curls,
    Hair::Cap,
];

/// The three tones of a cloth, a head of hair or skin, dark to light.
type Tones = [V3; 3];

/// One of the crowd: what never changes about it.
#[derive(Clone, Debug, PartialEq)]
pub struct Person {
    /// The floor point it stands on.
    pub at: (f64, f64),
    /// How high its head is over where a head is ([`HEAD_H`]): some are taller, some ride on shoulders.
    pub up: f64,
    /// Its size, about 1.
    pub size: f64,
    /// Its own number, 0 to 1: who lifts its arms first, who has a phone out.
    pub ph: f64,
    /// Its other number: its pose, its sway's lag.
    pub ph2: f64,
    /// Its row, from the stage.
    pub row: usize,
    hair: Hair,
    mane: Tones,
    shirt: Tones,
    skin: Tones,
    /// The light along its edges.
    rim: V3,
    /// Which way the stage's light comes from, on the screen's pixels.
    light: (f64, f64),
}

/// What a person's arm does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Arm {
    /// Down, out of sight.
    #[default]
    Down,
    /// Up in the air, this far (0 to 1), its hand leaning out this far (heads).
    Up(f64, f64),
    /// Reaching this far (0 to 1) for a point on the screen, its hand open.
    Reach(f64, (f64, f64)),
    /// Holding up a lit phone, this far (0 to 1).
    Phone(f64),
    /// On the fence before it.
    Rail,
}

/// What a person does this moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Act {
    /// Moved this far from its place, floor units.
    pub step: (f64, f64),
    /// Off the ground, floor units.
    pub hop: f64,
    /// Leaning this far to the right, heads.
    pub sway: f64,
    /// Its left and right arm.
    pub arms: [Arm; 2],
    /// A coloured light on it (0 to 255, already as strong as it is here).
    pub lit: V3,
    /// How much of the stage's light reaches it, 0 to 1 (less in a diver's shadow).
    pub shade: f64,
}

/// The crowd: everyone in it, the rows from the stage outward.
#[derive(Clone, Debug, PartialEq)]
pub struct People {
    pub all: Vec<Person>,
    /// The fence's ends, and where it stands.
    rail: (f64, f64, f64),
    /// From this one on they stand in the stage's gaps and beside it: what is nearer to the camera hides them.
    pub amid: usize,
}

fn smooth(e0: f64, e1: f64, x: f64) -> f64 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn times(a: V3, b: V3) -> V3 {
    std::array::from_fn(|i| a[i] * b[i])
}

/// The hair, skin and shirt colours, before any light.
const MANES: [V3; 7] = [
    [0.16, 0.12, 0.13],
    [0.28, 0.18, 0.13],
    [0.42, 0.27, 0.16],
    [0.12, 0.11, 0.16],
    [0.72, 0.56, 0.34],
    [0.50, 0.20, 0.14],
    [0.62, 0.30, 0.56],
];
const SKINS: [V3; 5] = [
    [0.86, 0.62, 0.50],
    [0.72, 0.48, 0.36],
    [0.52, 0.33, 0.25],
    [0.36, 0.23, 0.18],
    [0.92, 0.70, 0.58],
];
const SHIRTS: [V3; 9] = [
    [0.30, 0.29, 0.34],
    [0.86, 0.84, 0.86],
    [0.62, 0.30, 0.32],
    [0.34, 0.44, 0.64],
    [0.22, 0.21, 0.27],
    [0.70, 0.60, 0.40],
    [0.38, 0.54, 0.46],
    [0.56, 0.40, 0.66],
    [0.46, 0.45, 0.50],
];

impl People {
    /// The crowd before the stage `geo`: the left half in the light of the first of the `sides`' colours, the right half in
    /// the second's.
    pub fn new(geo: &Geo, sides: [[u8; 3]; 2]) -> People {
        let mut rng = Generator::new(3912);
        let w = geo.side();
        let (x0, y0, _) = geo.whole();
        let view = geo.view((x0, y0, 1.0), (0.0, 0.0));
        // the rows go on until their heads are under the foot of the whole-stage view, the widest there is, and on
        let head = |y: f64| view.to_screen(x0, y, Geo::FIELD_H + HEAD_H).1;
        let mut all = Vec::new();
        let (mut y, mut row) = (geo.front() + FIRST_ROW, 0usize);
        let foot = {
            let mut y = y;
            while head(y) < H as f64 {
                y += 10.0;
            }
            y
        };
        while head(y - PAST.1) < H as f64 && row < 40 {
            let half = (W as f64 / 2.0 + 24.0) / view.px_per_unit(x0, y, Geo::FIELD_H + HEAD_H) + PAST.0;
            let gap = APART.0 + APART.1 * row as f64;
            let mut x = x0 - half - gap * rng.random();
            while x < x0 + half {
                let at = (x + rng.uniform(-0.13, 0.13) * gap, y + rng.uniform(-11.0, 11.0));
                // the front row stands along the fence
                let at = (at.0, at.1.max(geo.front() + FIRST_ROW - 4.0));
                let one = one(&mut rng, at, row, (y - geo.front()) / (foot - geo.front()), w, sides);
                // a few ride on shoulders, well back so they stand before nobody's catch
                let rides = row >= 5 && rng.random() < 0.035;
                let rider = rides.then(|| {
                    let mut top = self::one(&mut rng, (at.0, at.1 + 5.0), row, 0.35, w, sides);
                    top.up += RIDE;
                    top
                });
                all.push(one);
                all.extend(rider);
                x += gap * rng.uniform(0.88, 1.14);
            }
            y += ROW;
            row += 1;
        }
        let amid = all.len();
        People::amid(geo, &view, sides, &mut rng, &mut all);
        // the fence stands before the stage's front: as far as one sees, or, where people stand beside it, just past it
        let rail = if geo.straight_front() {
            let reach = (W as f64 / 2.0 + 10.0) / view.px_per_unit(x0, geo.front(), Geo::FIELD_H) + PAST.0;
            (x0 - reach, x0 + reach, geo.front() + RAIL)
        } else {
            let fronts: Vec<_> = geo.lips().into_iter().filter(|l| l.2 >= geo.front()).collect();
            let a = fronts.iter().map(|l| l.0).fold(f64::INFINITY, f64::min);
            let b = fronts.iter().map(|l| l.1).fold(f64::NEG_INFINITY, f64::max);
            (a - 26.0, b + 26.0, geo.front() + RAIL)
        };
        People { all, rail, amid }
    }

    /// The sea of people round the stage and in the gaps it leaves open: rows from the LED wall down to the first row before
    /// the stage, everywhere but on the stage, close to its light, and in its pits, where nobody could get to.
    fn amid(geo: &Geo, view: &View, sides: [[u8; 3]; 2], rng: &mut Generator, all: &mut Vec<Person>) {
        let (w, x0) = (geo.side(), geo.whole().0);
        let gap = 0.92 * APART.0;
        let pits = geo.pits();
        let (mut y, mut row) = (22.0, 1usize);
        while y < geo.front() + FIRST_ROW - 0.55 * ROW {
            let half = (W as f64 / 2.0 + 24.0) / view.px_per_unit(x0, y, Geo::FIELD_H + HEAD_H) + PAST.0;
            let mut x = x0 - half - gap * rng.random();
            while x < x0 + half {
                let at = (x + rng.uniform(-0.13, 0.13) * gap, y + rng.uniform(-9.0, 9.0));
                // beside the set they leave the speakers' towers free, and don't stand on the stalls
                let beside = (-at.0).max(at.0 - w);
                let free = beside < 0.0 || beside < 210.0 && at.1 > 90.0;
                if free && geo.off(at) > CLEAR && !pits.contains(&geo.square_at(at)) {
                    let back = 0.10 + 0.10 * rng.random() + 0.0012 * beside.max(0.0);
                    let mut one = one(rng, at, row, back, w, sides);
                    one.up -= 3.0;
                    all.push(one);
                }
                x += gap * rng.uniform(0.9, 1.12);
            }
            y += 0.9 * ROW;
            row += 1;
        }
    }

    /// Where the fence is sorted: behind the front row, before the stage's front.
    pub fn rail_at(&self) -> (f64, f64, f64) {
        (
            (self.rail.0 + self.rail.1) / 2.0,
            self.rail.2,
            Geo::FIELD_H + 0.5 * RAIL_H,
        )
    }

    /// The fence between the stage and the crowd: low steel panels, a bright top rail in the light of the stage's edge.
    pub fn draw_rail(&self, fr: &mut Frame, view: &View, pulse: f64) {
        let (x0, x1, y) = self.rail;
        let foot = Geo::FIELD_H;
        let bar = |fr: &mut Frame, xa: f64, xb: f64, ha: f64, hb: f64, c: V3| {
            fill_poly(
                fr,
                view,
                &[
                    (xa, y, foot + ha),
                    (xb, y, foot + ha),
                    (xb, y, foot + hb),
                    (xa, y, foot + hb),
                ],
                c,
            );
        };
        let lit = mix([112.0, 132.0, 150.0], LINE, 0.35 + 0.15 * pulse);
        let (steel, dark) = ([50.0, 48.0, 66.0], [20.0, 17.0, 28.0]);
        let mut x = (x0 / 14.0).floor() * 14.0;
        while x < x1 {
            let post = (x / 14.0).round() as i64 % 8 == 0;
            let (half, c) = if post {
                (2.6, mix(steel, lit, 0.35))
            } else {
                (1.1, steel)
            };
            bar(fr, x - half, x + half, 0.0, RAIL_H - 4.0, c);
            x += 14.0;
        }
        bar(fr, x0, x1, 8.0, 11.0, steel);
        bar(fr, x0, x1, RAIL_H - 8.0, RAIL_H - 4.0, dark);
        bar(fr, x0, x1, RAIL_H - 4.0, RAIL_H, lit);
    }
}

/// A person at floor point `at` in row `row`, `back` of the way from the stage to the foot of the frame (0 to 1), its
/// looks drawn from `rng`.
fn one(rng: &mut Generator, at: (f64, f64), row: usize, back: f64, w: f64, sides: [[u8; 3]; 2]) -> Person {
    let pick = |rng: &mut Generator, n: usize| rng.integers(n as u64) as usize;
    let u = at.0 / w;
    // the sides' lamps wash their own halves; between them the evening's violet
    let lamp = |c: [u8; 3]| -> V3 {
        let top = f64::from(c[0].max(c[1]).max(c[2]).max(1));
        c.map(|v| f64::from(v) / top)
    };
    let (l, r) = (lamp(sides[0]), lamp(sides[1]));
    let dusk = [0.62, 0.50, 0.80];
    let side = if u < 0.5 {
        mix(l, dusk, smooth(0.20, 0.56, u))
    } else {
        mix(r, dusk, smooth(0.80, 0.44, u))
    };
    let deep = 1.0 - 0.58 * smooth(0.0, 1.0, back);
    let light: V3 = std::array::from_fn(|i| ([0.15, 0.12, 0.23][i] + 0.44 * side[i]) * 255.0 * deep);
    let tones = |c: V3, k: f64| -> Tones {
        let lit = times(c, light).map(|v| v * k);
        [lit.map(|v| v * 0.42), lit.map(|v| v * 0.72), lit.map(|v| v * 1.12)]
    };
    let hair = HAIRS[pick(rng, HAIRS.len())];
    let skin = SKINS[pick(rng, SKINS.len())];
    let shirt = SHIRTS[pick(rng, SHIRTS.len())];
    let mane = match hair {
        Hair::Cap | Hair::Beanie | Hair::Hat => SHIRTS[(pick(rng, SHIRTS.len()) + 1) % SHIRTS.len()],
        Hair::Bald => skin,
        _ => MANES[pick(rng, MANES.len())],
    };
    // the light from the stage: its edge's cyan and the spot's warm white, in the side's colour
    let glare = mix(mix(LIGHT, LINE, 0.30), side.map(|c| c * 255.0), 0.42);
    let k = {
        let near = 1.0 - smooth(-0.05, 1.05, back);
        0.07 + 0.93 * near * near.sqrt()
    };
    Person {
        at,
        up: rng.uniform(-5.0, 6.0),
        size: rng.uniform(0.91, 1.09),
        ph: rng.random(),
        ph2: rng.random(),
        row,
        hair,
        mane: tones(mane, 0.95),
        shirt: tones(shirt, 0.86),
        skin: tones(skin, 0.80),
        rim: glare.map(|c| c * k),
        light: if u < 0.22 {
            (1.0, -1.0)
        } else if u > 0.78 {
            (-1.0, -1.0)
        } else {
            (0.0, -1.0)
        },
    }
}

/// How far point `p` is from the line from `a` to `b`, and how far along it the nearest point is (0 to 1).
pub(super) fn from_line(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let (vx, vy) = (b.0 - a.0, b.1 - a.1);
    let long = vx * vx + vy * vy;
    let u = if long > 0.0 {
        (((p.0 - a.0) * vx + (p.1 - a.1) * vy) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (dx, dy) = (p.0 - a.0 - u * vx, p.1 - a.1 - u * vy);
    ((dx * dx + dy * dy).sqrt(), u)
}

/// Fills one part of a person: every pixel of the box (heads, about `c`, one head `r` pixels) that `cover` has (a
/// tone's shade from 0, dark, to 1, light, and which of the `cloths` it is), the pixels the light meets in `rim`.
#[allow(clippy::too_many_arguments)] // where, how big, in what light, of what
fn part(
    fr: &mut Frame,
    c: (f64, f64),
    r: f64,
    area: (f64, f64, f64, f64),
    light: (f64, f64),
    cloths: &[Tones],
    rim: V3,
    cover: impl Fn(f64, f64) -> Option<(f64, usize)>,
) {
    let span = |a: f64, b: f64, n: usize| (a.floor().max(0.0) as usize, (b.ceil().max(0.0) as usize).min(n));
    let (xa, xb) = span(c.0 + area.0 * r - 1.0, c.0 + area.2 * r + 2.0, W);
    let (ya, yb) = span(c.1 + area.1 * r - 1.0, c.1 + area.3 * r + 2.0, H);
    for y in ya..yb {
        for x in xa..xb {
            let (u, v) = ((x as f64 - c.0) / r, (y as f64 - c.1) / r);
            let Some((shade, cloth)) = cover(u, v) else { continue };
            let edge = cover(u + light.0 / r, v + light.1 / r).is_none();
            let col = if edge {
                let own = cloths[cloth][2];
                // the light keeps a little of what it falls on
                std::array::from_fn(|i| rim[i] * 0.82 + own[i] * 0.6)
            } else {
                let k = (shade * 2.0 + bayer(x, y)).floor().clamp(0.0, 2.0) as usize;
                cloths[cloth][k]
            };
            let i = (y * W + x) * 3;
            for (o, v) in fr.pil.data[i..i + 3].iter_mut().zip(col) {
                *o = v.clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// An arm in heads round the head's middle: its shoulder, elbow and hand.
#[derive(Clone, Copy)]
struct Limb {
    s: (f64, f64),
    e: (f64, f64),
    h: (f64, f64),
    /// The hand's fingers are spread.
    open: bool,
}

/// The longest an arm reaches, heads.
const LONG: f64 = 3.7;

fn lerp2(a: (f64, f64), b: (f64, f64), u: f64) -> (f64, f64) {
    (a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u)
}

/// Where the arm on side `lr` (-1 left, 1 right) is.
fn limb(arm: Arm, lr: f64, c: (f64, f64), r: f64) -> Option<Limb> {
    let s = (1.62 * lr, 1.45);
    // resting at its side, behind the body
    let (e0, h0) = ((1.75 * lr, 2.6), (1.5 * lr, 3.2));
    let up = |k: f64, e: (f64, f64), h: (f64, f64), open: bool| {
        (k > 0.02).then(|| Limb {
            s,
            e: lerp2(e0, e, k),
            h: lerp2(h0, h, k),
            open,
        })
    };
    match arm {
        Arm::Down => None,
        Arm::Up(k, out) => up(k, (2.15 * lr, 0.1), ((1.75 + out) * lr, -1.75), true),
        Arm::Phone(k) => up(k, (2.05 * lr, 0.35), (1.25 * lr, -1.35), false),
        Arm::Rail => Some(Limb {
            s,
            e: (2.45 * lr, 1.75),
            h: (1.3 * lr, 0.55),
            open: false,
        }),
        Arm::Reach(k, at) => {
            let to = ((at.0 - c.0) / r, (at.1 - c.1) / r);
            let d = (to.0 - s.0, to.1 - s.1);
            let far = (d.0 * d.0 + d.1 * d.1).sqrt().max(1e-6);
            let h = lerp2(s, to, (LONG / far).min(1.0));
            // the elbow bends out where the hand is near
            let bend = 0.9 * (1.0 - (far / LONG).min(1.0)) + 0.18;
            let e = ((s.0 + h.0) / 2.0 + bend * lr, (s.1 + h.1) / 2.0 + 0.1);
            up(k, e, h, true)
        }
    }
}

impl Person {
    /// The floor point and height its head's middle is at, doing `act`.
    pub fn head(&self, act: &Act) -> (f64, f64, f64) {
        (
            self.at.0 + act.step.0,
            self.at.1 + act.step.1,
            Geo::FIELD_H + HEAD_H * self.size + self.up + act.hop,
        )
    }

    /// The shirt's middle tone, for what it holds up.
    pub fn sleeve(&self) -> V3 {
        self.shirt[2]
    }

    /// The screen points of the hands it holds up, doing `act`, and a head's radius there.
    #[cfg(test)]
    pub fn hands(&self, view: &View, act: &Act) -> (Vec<(f64, f64)>, f64) {
        let (x, y, h) = self.head(act);
        let r = HEAD * self.size * view.px_per_unit(x, y, h);
        let s = view.to_screen(x, y, h);
        let c = (s.0 + act.sway * r, s.1);
        let hands = act
            .arms
            .iter()
            .zip([-1.0, 1.0])
            .filter_map(|(arm, lr)| limb(*arm, lr, c, r))
            .map(|l| (c.0 + l.h.0 * r, c.1 + l.h.1 * r))
            .collect();
        (hands, r)
    }

    /// Draws this person doing `act`.
    pub fn draw(&self, fr: &mut Frame, view: &View, act: &Act) {
        let (x, y, h) = self.head(act);
        let r = HEAD * self.size * view.px_per_unit(x, y, h);
        let s = view.to_screen(x, y, h);
        if !(r.is_finite() && r > 0.5) || s.0 < -5.0 * r || s.0 > W as f64 + 5.0 * r {
            return;
        }
        if s.1 < -5.0 * r || s.1 > H as f64 + 5.0 * r {
            return;
        }
        let c = (s.0 + act.sway * r, s.1);
        let k = act.shade;
        let tone = |t: &Tones| -> Tones {
            std::array::from_fn(|j| {
                std::array::from_fn(|i| t[j][i] * (0.45 + 0.55 * k) + act.lit[i] * [0.03, 0.08, 0.17][j])
            })
        };
        let (mane, shirt, skin) = (tone(&self.mane), tone(&self.shirt), tone(&self.skin));
        let rim: V3 = std::array::from_fn(|i| self.rim[i] * k + act.lit[i] * 0.55);
        let light = self.light;
        for (arm, lr) in act.arms.iter().zip([-1.0, 1.0]) {
            if let Some(l) = limb(*arm, lr, c, r) {
                draw_limb(fr, c, r, light, &[shirt, skin], rim, &l);
                if let Arm::Phone(k) = *arm
                    && k > 0.6
                {
                    phone(
                        fr,
                        (c.0 + l.h.0 * r, c.1 + (l.h.1 - 0.55) * r),
                        r,
                        0.6 + 0.4 * self.rim[1] / 255.0,
                    );
                }
            }
        }
        // the back and the shoulders, leaning less than the head
        let b = (s.0 + 0.35 * act.sway * r, s.1);
        part(fr, b, r, (-2.15, 0.6, 2.15, 7.0), light, &[shirt, skin], rim, |u, v| {
            let a = u.abs();
            if a < 0.42 && v > 0.6 && v < 1.15 {
                return Some((0.55 - 0.4 * (a / 0.42), 1));
            }
            let side = 2.12 - 0.10 * (v - 1.6).max(0.0);
            let top = 1.02 + 0.10 * a + 0.62 * (a / 2.12) * (a / 2.12) * (a / 2.12) * (a / 2.12);
            if a > side || v < top || v > 7.0 {
                return None;
            }
            // lit along the shoulders, the spine a little darker, dark toward the waist
            let round = 1.0 - (a / side) * (a / side);
            let down = (1.0 - (v - top) / 2.0).clamp(0.0, 1.0);
            Some((
                0.92 * down * (0.55 + 0.45 * round) - 0.12 * f64::from(u8::from(a < 0.14)),
                0,
            ))
        });
        self.draw_head(fr, c, r, &mane, &skin, rim);
    }

    /// The head from behind: its hair or hat, the ears, the neck's skin.
    fn draw_head(&self, fr: &mut Frame, c: (f64, f64), r: f64, mane: &Tones, skin: &Tones, rim: V3) {
        let disc = |u: f64, v: f64, cu: f64, cv: f64, ru: f64, rv: f64| {
            let (a, b) = ((u - cu) / ru, (v - cv) / rv);
            a * a + b * b
        };
        // lit from the front and above: light at the top, dark at the nape
        let glow = |v: f64, k: f64| (0.62 - 0.55 * v) * k;
        let skull = |u: f64, v: f64| {
            if disc(u, v, 0.0, 0.0, 0.94, 1.04) <= 1.0 {
                Some(0)
            } else {
                (disc(u.abs(), v, 0.98, 0.18, 0.22, 0.30) <= 1.0).then_some(1)
            }
        };
        let cloths = [*mane, *skin];
        let hair = self.hair;
        let area = (-1.8, -1.9, 1.8, 2.7);
        part(fr, c, r, area, self.light, &cloths, rim, |u, v| {
            let base = skull(u, v).map(|k| (glow(v, 1.0), k));
            match hair {
                Hair::Short => {
                    if v > 0.72 && base.is_some_and(|b| b.1 == 0) {
                        return Some((0.35, 1));
                    }
                    base
                }
                Hair::Bald => base.map(|b| (b.0 + 0.25, 1)),
                Hair::Long => {
                    let a = u.abs();
                    let wide = 1.02 + 0.10 * smooth(0.0, 1.6, v);
                    if v > 0.0 && v < 2.25 - 0.25 * a && a < wide {
                        // strands
                        let lock = if ((u * 3.1).floor() as i64) % 2 == 0 { 0.16 } else { 0.0 };
                        return Some((0.42 - 0.12 * v + lock, 0));
                    }
                    (disc(u, v, 0.0, 0.0, 1.02, 1.06) <= 1.0).then_some((glow(v, 1.0), 0))
                }
                Hair::Bun => {
                    if disc(u, v, 0.0, -0.95, 0.56, 0.52) <= 1.0 {
                        return Some((0.75 - 0.5 * (v + 0.95), 0));
                    }
                    if v > 0.80 && base.is_some_and(|b| b.1 == 0) {
                        return Some((0.35, 1));
                    }
                    base
                }
                Hair::Curls => {
                    let bump = 0.10 * dmath::sin(u * 7.0 + 1.0) * dmath::cos(v * 7.0);
                    (disc(u, v, 0.0, -0.10, 1.42, 1.34) <= 1.0 + 2.2 * bump).then(|| (glow(v, 0.95) + 2.0 * bump, 0))
                }
                Hair::Tail => {
                    let a = (u - 0.25 * smooth(0.4, 2.2, v)).abs();
                    if v > 0.1 && v < 2.3 && a < 0.36 - 0.08 * (v - 1.0) {
                        return Some((0.75 - 0.15 * v, 0));
                    }
                    if v > 0.75 && base.is_some_and(|b| b.1 == 0) {
                        return Some((0.35, 1));
                    }
                    base
                }
                Hair::Cap => {
                    // the cap's dome, its band, the hair and neck under it
                    if disc(u, v, 0.0, -0.12, 1.06, 1.05) <= 1.0 && v < 0.36 {
                        let seam = u.abs() < 0.09;
                        let k = if v > 0.18 { 0.1 } else { 0.95 - 0.7 * (v + 0.5) };
                        return Some((k - if seam { 0.35 } else { 0.0 }, 0));
                    }
                    base.map(|_| (0.05, 1))
                }
                Hair::Beanie => {
                    if disc(u, v, 0.0, -1.12, 0.36, 0.34) <= 1.0 {
                        return Some((0.95, 0));
                    }
                    if disc(u, v, 0.0, -0.10, 1.05, 1.08) <= 1.0 && v < 0.55 {
                        let k = if v > 0.22 { 0.95 } else { 0.55 - 0.35 * v };
                        return Some((k, 0));
                    }
                    base.map(|_| (0.1, 1))
                }
                Hair::Hat => {
                    if disc(u, v, 0.0, -0.38, 0.92, 0.80) <= 1.0 && v < 0.05 {
                        return Some((if v > -0.28 { 0.0 } else { 0.9 }, 0));
                    }
                    if disc(u, v, 0.0, 0.10, 1.72, 0.66) <= 1.0 {
                        return Some((0.75 - 0.6 * (v + 0.2), 0));
                    }
                    base.map(|_| (0.1, 1))
                }
            }
        });
    }
}

/// Draws an arm: the sleeve, the bare forearm, the hand with its fingers.
fn draw_limb(fr: &mut Frame, c: (f64, f64), r: f64, light: (f64, f64), cloths: &[Tones; 2], rim: V3, l: &Limb) {
    let xs = [l.s.0, l.e.0, l.h.0];
    let ys = [l.s.1, l.e.1, l.h.1];
    let lo = |v: [f64; 3]| v[0].min(v[1]).min(v[2]) - 0.9;
    let hi = |v: [f64; 3]| v[0].max(v[1]).max(v[2]) + 0.9;
    // the way the forearm points
    let (dx, dy) = (l.h.0 - l.e.0, l.h.1 - l.e.1);
    let long = (dx * dx + dy * dy).sqrt().max(1e-6);
    let (dx, dy) = (dx / long, dy / long);
    let fingers: [(f64, f64); 4] = [-0.62, -0.18, 0.22, 0.72].map(|a: f64| {
        let (sn, cs) = (dmath::sin(a), dmath::cos(a));
        let f = if a > 0.5 { 0.62 } else { 0.80 };
        (l.h.0 + (dx * cs - dy * sn) * f, l.h.1 + (dx * sn + dy * cs) * f)
    });
    part(
        fr,
        c,
        r,
        (lo(xs), lo(ys), hi(xs), hi(ys)),
        light,
        cloths,
        rim,
        |u, v| {
            let p = (u, v);
            let (hu, hv) = (u - l.h.0, v - l.h.1);
            if hu * hu + hv * hv < 0.36 * 0.36 {
                return Some((0.95, 1));
            }
            if l.open && fingers.iter().any(|&f| from_line(p, l.h, f).0 < 0.115) {
                return Some((0.95, 1));
            }
            let (d, k) = from_line(p, l.e, l.h);
            if d < 0.30 - 0.06 * k {
                return Some((0.55 + 0.35 * k, 1));
            }
            let (d, k) = from_line(p, l.s, l.e);
            (d < 0.40 - 0.08 * k).then_some((0.35 + 0.3 * k, usize::from(k > 0.75)))
        },
    );
}

/// A lit phone held up at screen point `at`, a head being `r` pixels: its dark case and a screen that shows the stage.
fn phone(fr: &mut Frame, at: (f64, f64), r: f64, k: f64) {
    let (w, h) = ((0.42 * r).max(1.4), (0.68 * r).max(2.2));
    let (x0, x1) = ((at.0 - w).round() as i64, (at.0 + w).round() as i64);
    let (y0, y1) = ((at.1 - h).round() as i64, (at.1 + h).round() as i64);
    for y in y0.max(0)..=y1.min(H as i64 - 1) {
        for x in x0.max(0)..=x1.min(W as i64 - 1) {
            let edge = x == x0 || x == x1 || y == y0 || y == y1;
            let v = (y - y0) as f64 / (y1 - y0).max(1) as f64;
            let col: V3 = if edge {
                [18.0, 16.0, 26.0]
            } else if v > 0.42 && v < 0.62 {
                [250.0, 250.0, 255.0]
            } else {
                mix([186.0, 170.0, 255.0], [150.0, 226.0, 240.0], v)
            };
            let i = (y as usize * W + x as usize) * 3;
            for (o, c) in fr.pil.data[i..i + 3].iter_mut().zip(col) {
                *o = (c * if edge { 1.0 } else { k }) as u8;
            }
        }
    }
    fr.glow(at.0, at.1, 2.1 * r, [190.0, 200.0, 255.0], 0.30 * k);
}

#[cfg(test)]
mod tests {
    use super::super::geo::tests::all;
    use super::*;

    /// Nobody stands on the stage or in one of its pits, where nobody could get to; in the gaps it leaves open they do.
    #[test]
    fn nobody_stands_where_nobody_gets_to() {
        let mut gaps = 0;
        for (name, geo) in all() {
            let (people, pits) = (People::new(&geo, [[255, 214, 60], [176, 98, 255]]), geo.pits());
            for p in &people.all {
                let (c, r) = geo.square_at(p.at);
                assert!(
                    !geo.on(c, r) && !pits.contains(&(c, r)),
                    "{name}: somebody at {:?}",
                    p.at
                );
                gaps += usize::from((0..i32::from(geo.cols)).contains(&c) && (0..i32::from(geo.rows)).contains(&r));
            }
        }
        assert!(gaps > 50, "{gaps} in the open gaps");
    }
}
