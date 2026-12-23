//! OH BUOY's things: the jolly buoy, the cap that flies off it, the sea mine it was, the column of water it goes up in; and the
//! small splashes and stars of a hit.

use bf_core::dmath::{self as dm, PI, TAU};

use super::INK;
use super::canvas::{Canvas, P2, Rgb, mix};
use super::fog::{Puff, cloud};
use super::water::FOAM;

/// The mine's body and the buoy's: their radius at scale 1. With its horns the mine is [`REACH`] wide on each side.
pub(super) const RADIUS: f64 = 27.0;
pub(super) const REACH: f64 = 38.0;

const PAINT: [Rgb; 3] = [[142, 20, 34], [212, 44, 48], [246, 100, 80]];
const WHITE: [Rgb; 3] = [[170, 176, 190], [232, 234, 236], [255, 255, 255]];
const GOLD: [Rgb; 3] = [[156, 92, 22], [240, 176, 52], [255, 232, 140]];
const IRON: [Rgb; 4] = [[16, 20, 34], [34, 42, 62], [50, 62, 88], [78, 94, 126]];
const STEEL: [Rgb; 3] = [[74, 84, 104], [152, 166, 184], [234, 242, 248]];
const SHINE: Rgb = [214, 226, 238];

/// A thing that is turned: its middle, its scale, its angle.
#[derive(Clone, Copy)]
struct Turned {
    at: P2,
    s: f64,
    c: f64,
    n: f64,
}

impl Turned {
    fn new(at: P2, s: f64, a: f64) -> Turned {
        Turned {
            at,
            s,
            c: dm::cos(a),
            n: dm::sin(a),
        }
    }

    /// A point of the thing on the picture.
    fn p(&self, x: f64, y: f64) -> P2 {
        (
            self.at.0 + self.s * (x * self.c - y * self.n),
            self.at.1 + self.s * (x * self.n + y * self.c),
        )
    }

    /// Colours every pixel of the thing by its own coordinates.
    fn paint(&self, cv: &mut Canvas, reach: f64, hue: impl Fn(f64, f64) -> Option<Rgb>) {
        let r = reach * self.s;
        let b = [(self.at.0 - r, self.at.1 - r), (self.at.0 + r, self.at.1 + r)];
        cv.fill(&b, 0.0, |x, y| {
            let (dx, dy) = ((x - self.at.0) / self.s, (y - self.at.1) / self.s);
            hue(dx * self.c + dy * self.n, dy * self.c - dx * self.n)
        });
    }
}

/// One of three tones by how far a pixel is to the light (up and left), `v` about -1 to 1.
fn tone(ramp: [Rgb; 3], v: f64) -> Rgb {
    ramp[if v < -0.38 {
        0
    } else if v < 0.42 {
        1
    } else {
        2
    }]
}

/// The painted shell: the tub below (`top` false) or the cap above it, with the float round it and the bell on top.
fn shell(cv: &mut Canvas, f: Turned, top: bool, bell: f64) {
    if !top {
        f.paint(cv, RADIUS + 1.0, |x, y| {
            let r = dm::hypot(x, y);
            (r <= RADIUS && y > -3.0).then(|| {
                let v = (-0.75 * x - 0.55 * y) / RADIUS + 0.12;
                tone(PAINT, v)
            })
        });
        return;
    }
    // the little frame, with the bell swinging in it
    let post = |a: P2, b: P2, cv: &mut Canvas| {
        cv.line(f.p(a.0, a.1), f.p(b.0, b.1), 3.4 * f.s, PAINT[1]);
        cv.line(f.p(a.0 - 0.7, a.1), f.p(b.0 - 0.7, b.1), 1.3 * f.s, PAINT[2]);
    };
    for x in [-1.0, 1.0] {
        post((13.0 * x, -20.0), (6.5 * x, -47.0), cv);
    }
    post((-7.0, -47.0), (7.0, -47.0), cv);
    let b = Turned::new(f.p(0.0, -46.0), f.s, dm::atan2(f.n, f.c) + 0.7 * bell);
    b.paint(cv, 22.0, |x, y| {
        let w = 2.6 + 4.6 * dm::pow((y / 14.0).clamp(0.0, 1.0), 1.4) + if y > 12.0 { 1.6 } else { 0.0 };
        ((0.0..=15.0).contains(&y) && x.abs() <= w).then(|| tone(GOLD, -x / w))
    });
    cv.disc(b.p(-1.4 * bell, 16.4), 2.2 * f.s, GOLD[0]);
    // a lamp on the very top
    let lamp = f.p(0.0, -51.0);
    cv.disc(lamp, 3.4 * f.s, GOLD[1]);
    cv.disc((lamp.0 - 0.8 * f.s, lamp.1 - 0.8 * f.s), 1.6 * f.s, [255, 255, 240]);
    f.paint(cv, 44.0, |x, y| {
        // the float: a fat white ring, with its own dark line
        let (u, v) = (x / 35.0, (y + 1.0) / 7.5);
        let edge = u * u * u * u + v * v;
        if edge <= 1.0 {
            return Some(if edge > 0.76 && x.abs() < 27.0 {
                INK
            } else {
                tone(WHITE, -0.6 * u - 0.55 * v + 0.05)
            });
        }
        // the cone with one white band
        let up = (-y - 5.0) / 20.0;
        let w = 24.0 - 9.0 * dm::pow(up.clamp(0.0, 1.0), 0.8);
        ((0.0..=1.0).contains(&up) && x.abs() <= w).then(|| {
            let row = up + 0.12 * (x / w) * (x / w);
            tone(if (0.42..0.80).contains(&row) { WHITE } else { PAINT }, -x / w)
        })
    });
}

/// The jolly red and white buoy with its middle at `at`, rocked by `roll` (radians), its bell swung out by `bell` (-1 to 1).
pub(super) fn buoy(cv: &mut Canvas, at: P2, s: f64, roll: f64, bell: f64) {
    let f = Turned::new(at, s, roll);
    let mut own = Canvas::round(at, (62.0 * s) as i32, (62.0 * s) as i32);
    shell(&mut own, f, false, 0.0);
    shell(&mut own, f, true, bell);
    own.outline(INK);
    cv.stamp(&own);
}

/// A half of its shell flying off, turned by `rot`: the striped cap with the bell (`top`) or the tub.
pub(super) fn cap(cv: &mut Canvas, at: P2, s: f64, rot: f64, top: bool) {
    // it turns round its own middle
    let f = Turned::new(at, s, rot);
    let f = Turned {
        at: f.p(0.0, if top { 22.0 } else { -12.0 }),
        ..f
    };
    let mut own = Canvas::round(at, (52.0 * s) as i32, (52.0 * s) as i32);
    shell(&mut own, f, top, 0.8 * dm::sin(3.0 * rot));
    own.outline(INK);
    cv.stamp(&own);
}

/// The mine at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Mine {
    /// 1 its size in the ring.
    pub s: f64,
    /// How far it has turned (radians).
    pub spin: f64,
    /// How many quarters of its lamp are red (of 4), and how white the lamp blinks (0 to 1).
    pub lit: u8,
    pub blink: f64,
    /// How many of its eight horns are bent, and how far out they all are (0 to 1, a little more as they spring).
    pub bent: u8,
    pub horns: f64,
}

impl Default for Mine {
    fn default() -> Mine {
        Mine {
            s: 1.0,
            spin: 0.0,
            lit: 0,
            blink: 0.0,
            bent: 0,
            horns: 1.0,
        }
    }
}

/// The mine with its middle at `at`: a black iron ball with eight steel horns and its lamp.
pub(super) fn mine(cv: &mut Canvas, at: P2, o: &Mine) {
    let Mine {
        s,
        spin,
        lit,
        blink,
        bent,
        horns,
    } = *o;
    let out = horns.clamp(0.0, 1.2);
    let mut own = Canvas::round(at, (48.0 * s) as i32, (48.0 * s) as i32);
    for i in 0..8_u8 {
        let a = spin + TAU * f64::from(i) / 8.0;
        let h = Turned::new(at, s, a);
        // a touched horn is bent to the side (they are bent one here, one there)
        let hurt = [0, 3, 6, 1, 4, 7, 2, 5][usize::from(i)] < bent;
        let x = 24.0 + 6.0 * out;
        let quad = |x0: f64, w0: f64, x1: f64, w1: f64, dy: f64| {
            [h.p(x0, -w0), h.p(x0, w0), h.p(x1, w1 + dy), h.p(x1, dy - w1)]
        };
        own.poly(&quad(20.0, 7.5, x, 6.0, 0.0), STEEL[0]);
        if out > 0.05 {
            let (end, dy, w) = if hurt {
                (x + 5.0 * out, 6.0, 3.4)
            } else {
                (x + 8.0 * out, 0.0, 3.4)
            };
            own.poly(&quad(x - 1.0, 4.4, end, w, dy), STEEL[1]);
            // the side toward the light
            let up = if h.p(0.0, 1.0).1 + 0.4 * h.p(0.0, 1.0).0 < at.1 + 0.4 * at.0 {
                1.0
            } else {
                -1.0
            };
            let q = [
                h.p(x - 1.0, 4.0 * up),
                h.p(x - 1.0, 1.2 * up),
                h.p(end, dy + 0.9 * up),
                h.p(end, dy + (w - 0.3) * up),
            ];
            own.poly(&q, if hurt { STEEL[0] } else { STEEL[2] });
        }
    }
    own.outline(INK);
    let r = RADIUS * s;
    for (k, dx, col) in [(1.0, 0.0, IRON[0]), (0.92, 1.4, IRON[1]), (0.66, 5.6, IRON[2])] {
        own.disc((at.0 - dx * s, at.1 - dx * s), k * r, col);
    }
    // the weld round it, with its rivets
    let weld = |a: f64| (at.0 + 0.95 * r * dm::cos(a), at.1 + 0.10 * r + 0.52 * r * dm::sin(a));
    for i in 0..18 {
        let a = 0.14 + (PI - 0.28) * f64::from(i) / 18.0;
        own.line(weld(a), weld(a + (PI - 0.28) / 18.0), 3.2 * s, IRON[3]);
    }
    for i in 0..7 {
        let c = weld(0.32 + (PI - 0.64) * f64::from(i) / 6.0);
        own.disc(c, 1.1 * s, SHINE);
    }
    own.ellipse((at.0 - 0.42 * r, at.1 - 0.62 * r), 0.24 * r, 0.15 * r, SHINE);
    lamp(&mut own, (at.0 + 1.5 * s, at.1 - 0.12 * r), 12.5 * s, lit, blink);
    own.outline(INK);
    cv.stamp(&own);
}

/// The round lamp: four quarters, lit clockwise from the top right.
fn lamp(cv: &mut Canvas, c: P2, r: f64, lit: u8, blink: f64) {
    cv.disc(c, r, [9, 11, 20]);
    let hot = mix([255, 58, 44], [255, 240, 200], blink);
    let core = mix([255, 150, 116], [255, 255, 240], blink);
    cv.fill(&[(c.0 - r, c.1 - r), (c.0 + r, c.1 + r)], 0.0, |x, y| {
        let (dx, dy) = (x - c.0, y - c.1);
        let d = dm::hypot(dx, dy);
        if d > 0.84 * r || dx.abs() < 0.075 * r || dy.abs() < 0.075 * r {
            return None;
        }
        let quarter = match (dx > 0.0, dy > 0.0) {
            (true, false) => 0,
            (true, true) => 1,
            (false, true) => 2,
            (false, false) => 3,
        };
        Some(if quarter >= lit {
            if d < 0.45 * r { [92, 32, 42] } else { [68, 22, 34] }
        } else if d < 0.48 * r {
            core
        } else {
            hot
        })
    });
    cv.ellipse((c.0 - 0.36 * r, c.1 - 0.44 * r), 0.20 * r, 0.13 * r, [255, 236, 226]);
}

fn cube(x: f64) -> f64 {
    x * x * x
}

/// How high the column stands at `u` of its life, at scale 1.
fn height(u: f64) -> f64 {
    let up = 1.0 - cube(1.0 - (u / 0.16).clamp(0.0, 1.0));
    let down = ((u - 0.60) / 0.34).clamp(0.0, 1.0);
    150.0 * up * (1.0 - down * down) + if u < 0.6 { 3.0 * dm::sin(40.0 * u) * up } else { 0.0 }
}

/// Where somebody on top of the column has the middle of the ball.
pub(super) fn column_top(at: P2, u: f64, s: f64) -> P2 {
    (at.0 + 2.0 * s * dm::sin(23.0 * u), at.1 - s * (height(u) + 24.0))
}

/// The column of water the mine goes up in, on the floor point `at`, `u` of its life (0 to 1): fire at its foot, up in a moment, it
/// stands and wobbles, falls back, and its rings run out.
pub(super) fn column(cv: &mut Canvas, at: P2, u: f64, s: f64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let h = height(u);
    let fall = ((u - 0.60) / 0.34).clamp(0.0, 1.0);
    let late = 1.0 - (u / 0.3).min(1.0);
    let ring = 0.40 + 0.60 * (1.0 - late * late) + 0.18 * u;
    let late = ((u - 0.80) / 0.20).clamp(0.0, 1.0);
    let mut own = Canvas::new(cv.x0, cv.y0, cv.w, cv.h);
    for (rx, ry, col) in [
        (90.0, 51.0, [50, 120, 144]),
        (80.0, 43.5, [130, 214, 226]),
        (62.0, 33.0, [24, 62, 88]),
    ] {
        own.ellipse(at, s * ring * rx, s * ring * ry, col);
    }
    if late > 0.0 {
        // the pool closes from the middle: only its ring is left, thinner and thinner
        let (rx, ry) = (s * ring * (50.0 + 41.0 * late), s * ring * (26.0 + 26.0 * late));
        let mut left = Canvas::new(cv.x0, cv.y0, cv.w, cv.h);
        own.each(|x, y, c| {
            let (dx, dy) = ((f64::from(x) + 0.5 - at.0) / rx, (f64::from(y) + 0.5 - at.1) / ry);
            if dx * dx + dy * dy > 1.0 {
                left.put(x, y, c);
            }
        });
        own = left;
    }
    own.outline(INK);
    if h > 6.0 {
        let thin = 1.0 - 0.45 * fall;
        let mut col = |w0: f64, w1: f64, c: Rgb, shift: f64| {
            let edge = |side: f64| -> Vec<P2> {
                (0..=12)
                    .map(|i| {
                        let v = f64::from(i) / 12.0;
                        let w = thin * (w0 * dm::pow(1.0 - v, 1.6) + w1 * (0.35 + 0.65 * v));
                        let rough = 2.4 * dm::sin(9.0 * v + side * 2.0 - 55.0 * u) * v;
                        (at.0 + s * (side * w + rough + shift), at.1 - s * h * v)
                    })
                    .collect()
            };
            let mut p = edge(-1.0);
            p.extend(edge(1.0).into_iter().rev());
            own.poly(&p, c);
        };
        col(43.0, 23.0, FOAM[0], 0.0);
        col(36.0, 19.5, [150, 218, 228], -2.0);
        col(15.0, 9.0, FOAM[2], -7.0);
        own.outline(INK);
    }
    cv.stamp(&own);
    // its head, its foot, its drops
    let mut puffs: Vec<Puff> = vec![];
    if h > 14.0 {
        for (dx, dy, r) in [
            (-26.0, 0.0, 14.0),
            (26.0, 2.0, 14.0),
            (0.0, 9.0, 19.0),
            (-37.0, -13.0, 9.0),
            (39.0, -11.0, 9.0),
            (-14.0, 14.0, 12.0),
            (15.0, 14.0, 12.0),
        ] {
            let k = 1.0 - 0.3 * fall;
            puffs.push(((at.0 + s * k * dx, at.1 - s * (h + dy)), s * k * r));
        }
    }
    let foot = (1.0 - late) * (0.6 + 0.4 * (u / 0.1).min(1.0)) * (1.0 + 0.5 * fall);
    for (dx, dy, r) in [
        (-43.0, 2.0, 12.0),
        (43.0, 2.0, 12.0),
        (-25.0, 9.0, 13.0),
        (25.0, 9.0, 13.0),
        (0.0, 12.0, 14.0),
    ] {
        puffs.push((
            (at.0 + s * dx * (1.0 + 0.3 * fall), at.1 + s * dy),
            s * r * foot.min(1.25),
        ));
    }
    for i in 0..8 {
        // drops that fly up with it and fall
        let f = f64::from(i);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let v = u * 1.35 - 0.05 * f;
        if (0.0..1.0).contains(&v) {
            let x = side * (30.0 + 7.0 * f) * (0.4 + v);
            let y = (120.0 + 18.0 * dm::sin(5.0 * f)) * 4.0 * v * (1.0 - v) - 6.0;
            puffs.push(((at.0 + s * x, at.1 - s * y), s * (5.8 - 0.35 * f) * (1.0 - 0.5 * v)));
        }
    }
    cloud(cv, &puffs, FOAM, [2.0 * s, 6.0 * s], INK);
    if u < 0.24 {
        star(cv, (at.0, at.1 - 6.0 * s), u / 0.24, 1.05 * s, &FIRE);
    }
}

/// The colours of a blast, and of a plain hit.
pub(super) const FIRE: [Rgb; 3] = [[255, 120, 40], [255, 206, 70], [255, 250, 214]];
pub(super) const HIT: [Rgb; 3] = [[255, 214, 96], [255, 244, 190], [255, 255, 246]];

/// A jagged star, 40 pixels from its middle to its points at scale 1: it jumps out and closes from its middle, `u` 0 to 1.
pub(super) fn star(cv: &mut Canvas, at: P2, u: f64, s: f64, cols: &[Rgb]) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let grow = 0.55 + 0.45 * (u / 0.22).min(1.0);
    let mut own = Canvas::round(at, (52.0 * s) as i32, (52.0 * s) as i32);
    let n = cols.len().max(2) as f64;
    for (i, col) in cols.iter().enumerate() {
        let inner = i as f64 / (n - 1.0);
        let size = (1.0 - 0.60 * inner) * (1.0 - ((u - 0.45) / 0.55).clamp(0.0, 1.0) * (0.55 + 0.45 * inner));
        let r = 40.0 * s * grow * size;
        let p: Vec<P2> = (0..18)
            .map(|j| {
                let a = PI * f64::from(j) / 9.0 + 0.17;
                let q = r * if j % 2 == 1 {
                    0.93 + 0.10 * dm::sin(5.0 * f64::from(j))
                } else {
                    0.64
                };
                (at.0 + q * dm::cos(a), at.1 + 0.94 * q * dm::sin(a))
            })
            .collect();
        if r > 1.5 {
            own.poly(&p, *col);
        }
    }
    own.outline(INK);
    cv.stamp(&own);
}

/// A crown of water where something hits the floor, `u` of its life (0 to 1).
pub(super) fn crown(cv: &mut Canvas, at: P2, u: f64, s: f64) {
    if !(0.0..1.0).contains(&u) {
        return;
    }
    let up = dm::sin(PI * u.sqrt());
    let wide = 0.62 + 0.55 * u;
    let mut own = Canvas::round(at, (46.0 * s) as i32, (52.0 * s) as i32);
    for (rx, ry, col) in [
        (24.0, 12.0, [70, 152, 176]),
        (19.0, 9.0, [178, 232, 238]),
        (11.0, 5.0, [44, 104, 130]),
    ] {
        own.ellipse(at, s * wide * rx, s * wide * ry, col);
    }
    for t in [-1.0, -0.5, 0.0, 0.5, 1.0_f64] {
        let b = (at.0 + t * 21.0 * s * wide, at.1 - s * (2.0 + 3.0 * (1.0 - t.abs())));
        let h = s * (22.0 - 7.0 * t.abs()) * up;
        let tip = (b.0 + t * 8.0 * s, b.1 - h);
        own.poly(
            &[(b.0 - 5.0 * s, b.1 + 4.0 * s), (b.0 + 5.0 * s, b.1 + 4.0 * s), tip],
            FOAM[2],
        );
        own.disc(
            (tip.0 + t * 7.0 * s * u, tip.1 - s * (4.0 + 5.0 * up)),
            2.4 * s * (1.0 - 0.6 * u),
            FOAM[2],
        );
    }
    own.outline([16, 60, 80]);
    cv.stamp(&own);
}
