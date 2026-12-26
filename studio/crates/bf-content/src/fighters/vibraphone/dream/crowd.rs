//! Who watches in the dream: sheep in nightcaps, side by side on the two far ropes. They hop with the tune, and nobody moves
//! an ear in the pause. (One of them has pointed ears. Nobody says so.)

use bf_core::dmath::{self, PI};
use bf_picture::camera::{Cam, V3};
use bf_picture::img::Img;
use bf_picture::scene::{POST, ROPE_Y};

use super::super::act::Scene;
use super::super::draw::{P2, Put, arc, lerp, pop, px, spring, sprite, ss};
use super::run::Run;

/// Their places: how far from the far post each sits (below 0 on the left rope), and whose turn it is to come.
const SEATS: [(f64, usize); 9] = [
    (-0.95, 2),
    (-1.85, 0),
    (-2.75, 5),
    (-3.65, 3),
    (-4.55, 7),
    (0.95, 1),
    (1.85, 4),
    (2.75, 6),
    (3.65, 8),
];
/// The one that is no sheep.
const WOLF: usize = 6;

/// The rope's top at a place of [`SEATS`].
fn seat(cam: &Cam, c: f64) -> P2 {
    let q = if c < 0.0 {
        [-POST, -POST - c]
    } else {
        [-POST + c, -POST]
    };
    px(cam, q, ROPE_Y[2] - 0.03)
}

impl Run {
    pub(super) fn draw_crowd(&self, s: &Scene<'_>, arr: &mut Img<f32>) {
        // (the far ones first)
        for i in [0, 5, 1, 6, 2, 7, 3, 8, 4] {
            self.draw_sheep(s, arr, i);
        }
    }

    fn draw_sheep(&self, s: &Scene<'_>, arr: &mut Img<f32>, i: usize) {
        let (cam, t, b) = (s.cam(), s.t, self.beats(s.t));
        let (c, turn) = SEATS[i];
        let feet = seat(cam, c);
        // they look at the middle of the ring
        let left = c > 0.0;
        let out = if left { 1.0 } else { -1.0 };
        // in over the rope out of the dark, and off again when it gets light
        let come = (b - 1.05 - 0.2 * turn as f64) / 0.62;
        let away = (self.dawn(t) - 0.12 - 0.03 * turn as f64) / 0.4;
        if come <= 0.0 || away >= 1.0 {
            return;
        }
        let far = (feet.0 + 34.0 * out, feet.1 - 30.0);
        let (at, k) = if away > 0.0 {
            (arc(feet, far, 30.0, away), 1.0 - away * away)
        } else if come < 1.0 {
            (arc(far, feet, 34.0, come), lerp(0.35, 1.0, ss(0.0, 0.8, come)))
        } else {
            (feet, 1.0)
        };
        // a hop on every note, together; a nod on the beats between
        let (mut hop, mut flat) = (0.0, 0.0);
        if come >= 1.0 && away <= 0.0 {
            let late = 0.012 * turn as f64;
            if let Some(v) = self.struck(t - late) {
                let high = match v.note {
                    6 => 15.0,
                    5 => 9.0,
                    _ => 6.0,
                };
                let long = if v.note >= 5 { 0.34 } else { 0.19 };
                let u = (t - late - v.t) / long;
                if u < 1.0 {
                    hop = high * dmath::sin(PI * u);
                    flat = -0.12 * dmath::sin(PI * u);
                } else {
                    flat = 0.16 * spring(t - late - v.t - long, 4.0, 9.0);
                }
            } else {
                let u = (b - b.floor()) / 0.5;
                if u < 1.0 {
                    hop = 3.0 * dmath::sin(PI * u);
                }
            }
            flat += 0.2 * spring((come - 1.0) * 0.62 * self.beat, 4.0, 9.0);
        }
        let k = k.max(0.1);
        let size = (k * (1.0 + 0.6 * flat), k * (1.0 - flat));
        let at = (at.0, at.1 - hop);
        let name = if i == WOLF { "SHEEP_26W" } else { "SHEEP_26" };
        let body = (at.0, at.1 - 9.5 * size.1);
        sprite(name).draw(
            arr,
            body,
            &Put {
                k: size,
                left,
                pale: true,
                ..Put::default()
            },
        );
        // its cap: its brim on the crown of the head, its tip away from where it looks
        let hues: [Option<[V3; 4]>; 3] = [
            None,
            Some([
                [255.0, 236.0, 200.0],
                [214.0, 178.0, 130.0],
                [110.0, 60.0, 130.0],
                [74.0, 38.0, 96.0],
            ]),
            Some([
                [214.0, 230.0, 255.0],
                [150.0, 170.0, 214.0],
                [176.0, 62.0, 92.0],
                [120.0, 36.0, 66.0],
            ]),
        ];
        let hue = hues[(i * 2 + i / 3) % 3];
        let tone = |l: u8, col: V3| {
            Some(match (hue, l) {
                (Some(h), b'A') => h[0],
                (Some(h), b'a') => h[1],
                (Some(h), b'P') => h[2],
                (Some(h), b'p') => h[3],
                _ => col,
            })
        };
        let nod = 0.12 * flat;
        let f = if left { -1.0 } else { 1.0 };
        let wind = 5.0 * spring((come - 1.0).max(0.0) * 0.62 * self.beat, 3.0, 6.0) * f64::from(u8::from(come >= 1.0));
        let head = (at.0 + 7.5 * f * size.0, at.1 - 16.5 * size.1 - 0.12 * hop - 0.2 * wind);
        let small = (0.86 * pop(k), 0.86 * pop(k));
        sprite("NIGHTCAP_18").draw(
            arr,
            (head.0 - 1.0 * f, head.1 - 5.0 * size.1),
            &Put {
                k: small,
                left: !left,
                th: nod,
                tone: Some(&tone),
                ..Put::default()
            },
        );
        if i == WOLF {
            // the ears do not fit under it
            for e in [-6.0, 6.0] {
                let p = (head.0 + e * size.0 - 1.0 * f, head.1 - 2.0 * size.1);
                ear(arr, p, size.0);
            }
        }
    }
}

/// A pointed ear, its foot at `p`.
fn ear(arr: &mut Img<f32>, p: P2, k: f64) {
    use super::super::draw::{INK, fill};
    let grey = [120.0, 116.0, 134.0];
    let t = |r: f64| [(p.0 - r, p.1 + 1.0), (p.0 + r, p.1 + 1.0), (p.0, p.1 - 2.2 * r)];
    fill(arr, &t(4.6 * k), INK, 1.0);
    fill(arr, &t(2.8 * k), grey, 1.0);
}
