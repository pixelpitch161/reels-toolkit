//! Its enemy, folded: whatever becomes of him is the same body ([`px::folded`]) along another curve.

use bf_core::dmath::{self, PI, TAU};
use bf_picture::camera::V3;
use bf_picture::raster::Frame;
use bf_picture::scene::R_BALL as R;

use super::kit::{P2, deep, lerp, px as place, ss};
use super::pose::{At, Poses, Scene, is, was};
use super::px::{self, INK, Layer, Who, bezier, straight};

/// How far off he is, as the painter sorts.
pub(super) fn depth(s: &Scene<'_>) -> f64 {
    match s.his.is {
        is::LINE | is::ARCH | is::WHEEL => {
            let [a, b] = s.his.ends;
            let mid = [0.5 * (a.p[0] + b.p[0]), 0.5 * (a.p[1] + b.p[1])];
            let up = if s.his.is == is::ARCH || s.his.z > 0.1 { 0.6 } else { 0.0 };
            deep(s.cam(), mid, R) - up
        }
        _ => deep(s.cam(), s.foe, R),
    }
}

/// He himself, laid along `way`, `h` pixels to either side.
struct Shape {
    way: Vec<P2>,
    n: usize,
    h: f64,
    /// How far below him his shadow is.
    drop: f64,
}

/// From left to right, so that nobody's instrument is on its head.
fn rightward(a: P2, b: P2) -> (P2, P2) {
    if b.0 < a.0 - 0.5 || (b.0 - a.0).abs() <= 0.5 && b.1 < a.1 { (b, a) } else { (a, b) }
}

/// Which way he walks, as a slant on the picture: never steep, so that he can be read.
fn slant(s: &Scene<'_>) -> f64 {
    let o = 1 - s.k;
    let now = was(s.p, o, s.t);
    let then = was(s.p, o, s.t - 0.22);
    let (a, b) = (place(s.cam(), then, R), place(s.cam(), now, R));
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let d = dmath::hypot(dx, dy);
    if d < 1.5 {
        return 0.0;
    }
    let up = if dx < 0.0 { -dy } else { dy };
    0.6 * (up / d) * ss(1.5, 8.0, d)
}

fn shape(s: &Scene<'_>, poses: &Poses) -> Shape {
    let k = s.size(s.foe);
    let his = &s.his;
    let base = |a: At| -> P2 { place(s.cam(), a.p, a.z) };
    match his.is {
        is::LINE => {
            let (a, b) = rightward(base(his.ends[0]), base(his.ends[1]));
            let up = 12.0 * k;
            let (a, b) = ((a.0, a.1 - up), (b.0, b.1 - up));
            let long = super::kit::dist(a, b);
            let h = lerp(26.0, 19.0, ss(30.0, 110.0, long)) * k;
            // pulled out, he hangs through a little
            let sag = 0.05 * long * ss(50.0, 100.0, long);
            let way = if sag > 0.5 && (b.0 - a.0).abs() > 0.5 * long {
                let u = |x: f64| (lerp(a.0, b.0, x), lerp(a.1, b.1, x) + 1.33 * sag);
                bezier(a, u(0.3), u(0.7), b)
            } else {
                straight(a, b)
            };
            Shape {
                way,
                n: his.pleats.max(3),
                h,
                drop: 11.0 + 18.5 * k * his.z,
            }
        }
        is::ARCH => {
            let (a, b) = rightward(base(his.ends[0]), base(his.ends[1]));
            let (a, b) = ((a.0 - 3.0, a.1 - 3.0), (b.0 + 3.0, b.1 - 3.0));
            let up = 18.5 * his.arch * 1.34 * k;
            let lean = 0.12 * (b.0 - a.0);
            Shape {
                way: bezier(a, (a.0 + lean, a.1 - up - 10.0), (b.0 - lean, b.1 - up - 10.0), b),
                n: his.pleats.max(5),
                h: 17.0 * k,
                drop: 10.0 + 12.0 * his.arch,
            }
        }
        is::WHEEL => {
            let c = base(his.ends[0]);
            let r = 36.0 * his.arch * k * 0.88;
            let way = (0..=60)
                .map(|i| {
                    let a = his.turned + 5.35 * f64::from(i) / 60.0;
                    (c.0 + r * dmath::cos(a), c.1 + 0.92 * r * dmath::sin(a))
                })
                .collect();
            Shape {
                way,
                n: his.pleats.max(9),
                h: 11.5 * k,
                drop: 16.0,
            }
        }
        loose => {
            // on his own feet: long on the beat, short after it, like something that crawls on a branch
            let b = s.t / s.beat;
            let long = 0.5 + 0.5 * dmath::cos(TAU * b);
            let wobbles = loose == is::WOBBLES;
            let c = place(s.cam(), s.foe, R + s.his.z);
            let l = k * if wobbles { 60.0 + 14.0 * long } else { 44.0 + 18.0 * long };
            let hump = k * (4.0 + 13.0 * (1.0 - long));
            let th = slant(s);
            let (dx, dy) = (0.5 * l * dmath::cos(th), 0.5 * l * dmath::sin(th));
            let foot = c.1 + 5.0 * k;
            let (a, z) = ((c.0 - dx, foot - dy), (c.0 + dx, foot + dy));
            // sprung, he goes on shaking for a while
            let age = s.t - poses.since(s.t);
            let shiver = if wobbles {
                5.0 * k * dmath::sin(TAU * 5.0 * age) * dmath::exp(-2.2 * age)
            } else {
                0.0
            };
            let u = |x: f64, w: f64| (lerp(a.0, z.0, x) + w, lerp(a.1, z.1, x) - 1.33 * hump);
            Shape {
                way: bezier(a, u(0.25, shiver), u(0.75, -shiver), z),
                n: his.pleats.max(4),
                h: k * if wobbles { 18.0 } else { 21.0 },
                drop: 9.0,
            }
        }
    }
}

/// His instrument, as his ball shows it.
fn tool(s: &Scene<'_>, r: f64) -> std::sync::Arc<bf_picture::img::Img<u8>> {
    let o = 1 - s.k;
    let (yaw, _, roll) = s.p.view[o];
    s.p.sprite(o, r * s.p.looks[o].sprite_k(), yaw, roll)
}

/// A dark one on a dark floor gets a pale line round him.
const PALE: V3 = [120.0, 100.0, 130.0];

/// He as he is drawn, and how far below him his shadow is.
pub(super) fn layer(s: &Scene<'_>, poses: &Poses) -> (Layer, i64) {
    let o = 1 - s.k;
    let q = shape(s, poses);
    let k = s.size(s.foe);
    let tool = tool(s, if s.his.is == is::WHEEL { 12.0 * k } else { 22.0 * k });
    let who = Who {
        col: s.p.col[o],
        tool: &tool,
        hp: s.p.hp_at(o, s.f.t) / 100.0,
    };
    let mut l = Layer::new();
    px::folded(&mut l, &q.way, &who, q.n, q.h);
    l.outline(INK);
    let c = s.p.col[o];
    if 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2] < 60.0 {
        l.outline(PALE);
    }
    (l, q.drop.round() as i64)
}

pub(super) fn draw(s: &Scene<'_>, poses: &Poses, fr: &mut Frame) {
    let (l, drop) = layer(s, poses);
    l.shade(&mut fr.pil, 5, drop, 0.37);
    l.lay(&mut fr.pil, 1.0);
}

/// Where his number goes: under him.
pub(super) fn number_at(s: &Scene<'_>, poses: &Poses) -> P2 {
    let q = shape(s, poses);
    let (mut x, mut y) = (0.0, f64::MIN);
    for p in &q.way {
        x += p.0 / q.way.len() as f64;
        y = y.max(p.1);
    }
    if s.his.is == is::ARCH {
        // (over his feet there is room for it only under the arch)
        return (x, y + 8.0);
    }
    (x, y + q.h * 0.9 + 7.0)
}

/// How far he is turned over when he is a ball in the air.
#[allow(dead_code)]
pub(super) fn tumble(age: f64) -> f64 {
    PI * age
}
