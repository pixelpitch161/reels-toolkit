//! What stands and lies along the counter's front, before the page: where each thing has its place, and the drawing of
//! them, the nearest first. The places are always the same; who sits there tonight (whose skin and sleeve a hand has)
//! and what is in the glasses goes by the match's seed.

use super::super::lit::{World, hash2};
use super::hands::{Hand, Pose, Sleeve};
use super::life::Life;
use super::small::Small;
use super::spill::Spill;
use super::{Cam, Layer, Rgb, SMALL, glasses, hands, hx, small};
use bf_core::dmath;

/// The regulars' hands, from the middle of the counter outward.
pub(super) const HANDS: [Hand; 5] = [
    Hand {
        at: (420.0, 860.0),
        turn: 0.12,
        left: true,
        skin: 0,
        pose: Pose::Rest,
        sleeve: Sleeve::Plaid([hx(0xA8_1E_30), hx(0x4A_10_20), hx(0xFF_B0_50)]),
        ring: false,
        watch: false,
    },
    Hand {
        at: (712.0, 886.0),
        turn: -0.05,
        left: false,
        skin: 2,
        pose: Pose::Rest,
        sleeve: Sleeve::Plain(hx(0x2C_46_78), hx(0x3A_5A_94), Some(hx(0xE0_A0_40)), None),
        ring: true,
        watch: false,
    },
    Hand {
        at: (1028.0, 866.0),
        turn: -0.16,
        left: false,
        skin: 1,
        pose: Pose::Flat,
        sleeve: Sleeve::Plain(hx(0xE8_E0_E8), hx(0xFF_F6_E8), None, Some(hx(0xFF_C8_40))),
        ring: false,
        watch: true,
    },
    Hand {
        at: (84.0, 868.0),
        turn: 0.10,
        left: false,
        skin: 3,
        pose: Pose::Flat,
        sleeve: Sleeve::Striped(hx(0xF4_EA_D8), hx(0x24_38_6E)),
        ring: false,
        watch: false,
    },
    Hand {
        at: (1428.0, 872.0),
        turn: -0.10,
        left: true,
        skin: 0,
        pose: Pose::Rest,
        sleeve: Sleeve::Plain(hx(0x14_7A_6A), hx(0x1C_A0_8A), Some(hx(0xFF_E0_8A)), None),
        ring: false,
        watch: false,
    },
];
/// How far down its arm a hand's elbow lies: the arm darkens toward it as the light there does.
const ELBOW: f64 = 280.0;
/// The mugs: where each stands and how its handle is turned from the left.
const MUGS: [((f64, f64), f64); 2] = [((556.0, 852.0), 0.5), ((1312.0, 850.0), dmath::PI - 0.4)];
/// The short glasses: where each stands.
pub(super) const SHORTS: [(f64, f64); 3] = [(916.0, 844.0), (208.0, 846.0), (1142.0, 846.0)];
/// The light the lamp throws through a drink onto the wood beside it: where it lies from the glass, its half axes, how
/// strong it is, and its colour in a mug and in a short glass.
const THROUGH: ((f64, f64), (f64, f64), f64) = ((10.0, -19.0), (40.0, 26.0), 0.5);
const MUG_LIGHT: Rgb = [255.0, 150.0, 20.0];
/// The crown caps' colours.
const RED: Rgb = hx(0xD0_2A_34);
const GREEN: Rgb = hx(0x2A_8A_5A);
const BLUE: Rgb = hx(0x2C_5C_D0);
/// The small things: what each is, where it lies and how high it stands.
const SMALLS: [(Small, (f64, f64), f64); 15] = [
    (Small::Coin(0, 12.0), (628.0, 812.0), 4.0),
    (Small::Coin(1, 11.0), (644.0, 834.0), 4.0),
    (Small::Coin(2, 10.0), (622.0, 846.0), 4.0),
    (Small::Coin(0, 12.0), (812.0, 808.0), 4.0),
    (Small::Coin(0, 12.0), (836.0, 820.0), 4.0),
    (Small::Coin(1, 11.0), (484.0, 806.0), 4.0),
    (Small::Cap(RED, false), (798.0, 838.0), 6.0),
    (Small::Cap(GREEN, true), (826.0, 856.0), 6.0),
    (Small::Die, (860.0, 804.0), 24.0),
    (Small::Cap(BLUE, false), (286.0, 822.0), 6.0),
    (Small::Coin(2, 10.0), (308.0, 838.0), 4.0),
    (Small::Coin(0, 12.0), (128.0, 810.0), 4.0),
    (Small::Cap(RED, true), (1206.0, 818.0), 6.0),
    (Small::Coin(1, 11.0), (1226.0, 836.0), 4.0),
    (Small::Coin(0, 12.0), (1396.0, 812.0), 4.0),
];

/// Draws what stands before the page as the camera of the world `w` sees it, moving as `life` has it; one of the short
/// glasses has gone over as `spill` says.
pub(super) fn draw(layer: &mut Layer, cam: &Cam, w: &World, life: &Life, spill: Option<&Spill>) {
    let seed = w.d.m().seed;
    let tint = |at: (f64, f64)| w.tint(at.0 / SMALL, at.1 / SMALL);
    for (i, place) in HANDS.iter().enumerate() {
        let guest = &HANDS[tonight(seed, i, HANDS.len())];
        let hand = Hand {
            skin: guest.skin,
            sleeve: guest.sleeve,
            ..*place
        };
        let (does, up) = life.hand(i);
        let on = (&tint(hand.at), &tint((hand.at.0, hand.at.1 + ELBOW)));
        hands::draw(layer, cam, &hand, does, up, on);
    }
    for (at, turn) in MUGS {
        glasses::mug(layer, cam, at, 0.0, turn, &tint(at), life.drift());
    }
    for (i, at) in SHORTS.into_iter().enumerate() {
        match spill.filter(|s| s.glass == i) {
            Some(over) => over.draw(layer, cam, &tint(at)),
            None => glasses::short(layer, cam, at, 0.0, fizz(seed, i), &tint(at), life.rings()),
        }
    }
    for (i, (what, at, tall)) in SMALLS.into_iter().enumerate().rev() {
        let (lift, turns) = life.hop(hash2(i as i64, 5, 0x50));
        small::draw(layer, cam, what, at, &tint(at), (lift, turns));
        layer.casts(at, tall + lift);
    }
}

/// Which of `n` things has the place `i` in the match with the seed `seed`: each has one.
pub(super) fn tonight(seed: u64, i: usize, n: usize) -> usize {
    (i + (hash2(seed as i64, 0, 0x5EA7) * n as f64) as usize) % n
}

/// The drink in the short glass `i` of the match with the seed `seed`.
pub(super) fn fizz(seed: u64, i: usize) -> &'static [Rgb; 4] {
    &glasses::FIZZ[tonight(seed, i, glasses::FIZZ.len())]
}

/// The light through the drinks of the match with the seed `seed` on the wood at the point (`x`, `y`).
pub(super) fn through(seed: u64, x: f64, y: f64) -> Rgb {
    let ((dx, dy), (rx, ry), strong) = THROUGH;
    let mugs = MUGS.iter().map(|&(at, _)| (at, MUG_LIGHT));
    let shorts = (SHORTS.iter().enumerate()).map(|(i, &at)| (at, fizz(seed, i)[2]));
    let mut sum = [0.0; 3];
    for ((ax, ay), col) in mugs.chain(shorts) {
        let (u, v) = ((x - ax - dx) / rx, (y - ay - dy) / ry);
        let q = u * u + v * v;
        if q < 4.0 {
            let k = strong * dmath::exp(-1.6 * q);
            for (s, c) in sum.iter_mut().zip(col) {
                *s += k * c;
            }
        }
    }
    sum
}
