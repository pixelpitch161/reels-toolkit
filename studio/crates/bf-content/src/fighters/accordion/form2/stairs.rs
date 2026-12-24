//! DOWNSTAIRS: its bellows unfold into four stairs along the ring, they turn into an escalator, and they fold flat.

use bf_core::dmath::{self, PI, TAU};
use bf_core::event::Event;
use bf_picture::camera::V3;
use bf_picture::raster::Frame;

use super::super::when::stairs as when;
use super::kit::{P2, W2, deep, lerp, mix, px as place, ss};
use super::pose::{Scene, is};
use super::px::{CHROME, CREAM, DARK, DUSK, INK, LIT, Layer, VALLEY, WHITE, dimmed};

/// The edge of an escalator's stair.
const YELLOW: V3 = [255.0, 214.0, 70.0];
const RUBBER: V3 = [70.0, 62.0, 84.0];

/// When the stairs fold away, in beats.
const GONE: (f64, f64) = (when::POST + 0.25, when::POST + 0.95);

/// Stairs a beat that the escalator goes up.
const SPEED: f64 = 2.0;

/// The people who ride past him: which stair each stands on (4 is the first one that comes out of the floor), on his
/// near side or not, a colour.
const RIDERS: [(f64, bool, V3); 3] = [
    (4.0, true, [96.0, 150.0, 214.0]),
    (5.0, false, [226.0, 122.0, 84.0]),
    (7.0, true, [120.0, 178.0, 104.0]),
];

#[derive(Clone, Copy, Debug)]
struct Fall {
    t0: f64,
    side: f64,
    /// When something broke it off.
    off: f64,
}

/// The stairs of one fight.
#[derive(Clone, Debug, Default)]
pub(super) struct Stairs {
    falls: Vec<Fall>,
}

/// The stairs in one frame.
struct Now<'a, 'b> {
    s: &'a Scene<'b>,
    b: f64,
    side: f64,
    /// How far they are pulled out (0 to 1).
    out: f64,
    /// 0 stairs, 1 a slide.
    flat: f64,
    /// How many stairs the escalator has gone up.
    gone: f64,
}

/// The place `along` the stairs and `across` them (the engine's `on`).
fn on(side: f64, along: f64, across: f64) -> W2 {
    if side > 0.0 { [along, across] } else { [across, along] }
}

impl Now<'_, '_> {
    fn at(&self, x: f64, y: f64, z: f64) -> P2 {
        place(self.s.cam(), on(self.side, x, y), z.max(0.0))
    }

    /// Where the top one begins, and how deep one is.
    fn deep(&self) -> f64 {
        when::DEEP * self.out
    }

    fn head(&self) -> f64 {
        when::FOOT - when::STEPS as f64 * self.deep()
    }

    /// How high the slant through the stairs' back edges is at `x`.
    fn slant(&self, x: f64) -> f64 {
        when::RISE * self.out * ((when::FOOT - x) / self.deep().max(1e-6))
    }

    /// The two long edges.
    fn sides(&self) -> (f64, f64) {
        (when::LINE - 0.5 * when::WIDE, when::LINE + 0.5 * when::WIDE)
    }

    fn body(&self, l: &mut Layer) {
        let (y0, y1) = self.sides();
        let (w, x0, xe) = (self.deep(), self.head(), when::FOOT);
        // its flank: one bellows on edge, pleat by pleat
        let n = 2 * when::STEPS;
        for i in 0..n {
            let xa = x0 + i as f64 * 0.5 * w;
            let xb = xa + 0.5 * w;
            let c = if i % 2 == 0 {
                dimmed(LIT, 0.62)
            } else {
                dimmed(DARK, 0.62)
            };
            l.fill(
                &[
                    self.at(xa, y1, self.slant(xa)),
                    self.at(xb, y1, self.slant(xb)),
                    self.at(xb, y1, 0.0),
                    self.at(xa, y1, 0.0),
                ],
                c,
            );
            l.line(self.at(xa, y1, self.slant(xa)), self.at(xa, y1, 0.0), 1.0, VALLEY);
        }
        let part = self.gone - self.gone.floor();
        let runs = self.gone > 0.0;
        for i in 0..=when::STEPS {
            let xa = x0 + (i as f64 - part) * w;
            let xb = xa + w;
            let (a, z) = (xa.max(x0), xb.min(xe));
            if z - a < 0.02 {
                continue;
            }
            let (high, next) = (self.slant(xa), self.slant(xb));
            let up = |x: f64| lerp(high, self.slant(x), self.flat);
            // over the slant, on the flank
            l.fill(
                &[
                    self.at(a, y1, up(a)),
                    self.at(z, y1, up(z)),
                    self.at(z, y1, self.slant(z)),
                    self.at(a, y1, self.slant(a)),
                ],
                dimmed(LIT, 0.5),
            );
            let tread = [
                self.at(a, y0, up(a)),
                self.at(z, y0, up(z)),
                self.at(z, y1, up(z)),
                self.at(a, y1, up(a)),
            ];
            l.fill(&tread, CREAM);
            if self.flat > 0.0 {
                // pulled flat, it is seen to be a bellows: every other pleat of it is pink, with a bright edge
                for g in [1, 3] {
                    let (p, q) = (xa + 0.25 * w * f64::from(g), xa + 0.25 * w * f64::from(g + 1));
                    let (p, q) = (p.max(a), q.min(z));
                    if q - p < 0.01 {
                        continue;
                    }
                    let c = [(p, y0), (q, y0), (q, y1), (p, y1)].map(|(x, y)| self.at(x, y, up(x)));
                    l.fill(&c, mix(CREAM, LIT, self.flat));
                    l.line(c[0], c[3], 1.0, mix(CREAM, DARK, self.flat));
                    l.line(c[1], c[2], 1.0, mix(CREAM, CHROME, self.flat));
                }
            }
            for g in 1..if self.flat > 0.5 { 1 } else { 6 } {
                let q = lerp(a, z, f64::from(g) / 6.0);
                l.line(
                    self.at(q, y0 + 0.08, up(q)),
                    self.at(q, y1 - 0.08, up(q)),
                    1.0,
                    mix(CREAM, [150.0, 110.0, 130.0], 0.35),
                );
            }
            if xb <= xe + 1e-6 {
                // its front: two pleats of cloth, and the edge
                let top = up(xb);
                l.fill(
                    &[
                        self.at(xb, y0, top),
                        self.at(xb, y1, top),
                        self.at(xb, y1, next),
                        self.at(xb, y0, next),
                    ],
                    DARK,
                );
                for (g, c) in [(0.33, VALLEY), (0.66, LIT)] {
                    let q = lerp(top, next, g);
                    l.line(self.at(xb, y0, q), self.at(xb, y1, q), 1.0, c);
                }
                let (p, q) = (self.at(xb, y0, top), self.at(xb, y1, top));
                let edge = if runs { YELLOW } else { CHROME };
                l.line(p, q, 2.0, mix(edge, DARK, self.flat));
                for e in [p, q] {
                    l.rect(e.0 - 2.0, e.1 - 1.0, e.0 + 2.0, e.1 + 3.0, CHROME);
                }
            }
        }
    }

    /// One of the escalator's rails, along `y`: it runs up with the stairs.
    fn rail(&self, l: &mut Layer, y: f64) {
        let up =
            ss(when::UP - 0.35, when::UP + 0.05, self.b) * (1.0 - ss(when::FLAT - 0.05, when::FLAT + 0.25, self.b));
        if up < 0.05 {
            return;
        }
        let h = 1.45 * up;
        let (x0, x1) = (self.head() - 0.1, when::FOOT);
        let q = |x: f64, more: f64| self.at(x, y, self.slant(x) + more);
        for x in [x0 + 0.15, 0.5 * (x0 + x1), x1 - 0.05] {
            l.line(q(x, 0.0), q(x, h), 2.0, CHROME);
        }
        l.line(q(x0, h), q(x1, h), 5.0, RUBBER);
        for i in 0..9 {
            let u = (f64::from(i) - self.gone).rem_euclid(9.0) / 9.0;
            let p = q(lerp(x0, x1, u), h);
            l.line((p.0 - 2.0, p.1 - 1.0), (p.0 + 2.0, p.1 + 1.0), 2.0, CHROME);
        }
    }

    /// The people on it, on its near side or on its far one.
    fn riders(&self, l: &mut Layer, near: bool) {
        for (i, &(stair, side, coat)) in RIDERS.iter().enumerate() {
            if side != near || self.b < when::UP {
                continue;
            }
            let on = stair - self.gone;
            if !(-0.45..4.35).contains(&on) {
                continue;
            }
            let y = when::LINE + if near { 0.80 } else { -0.82 };
            let slides = ss(when::FLAT, when::FLAT + 0.9, self.b);
            let size = ss(4.35, 4.0, on) * (1.0 - ss(0.0, -0.45, on)) * (1.0 - ss(GONE.0 + 0.2, GONE.0 + 0.6, self.b));
            if size < 0.2 {
                continue;
            }
            let from = when::HEAD + (on + 0.5) * when::DEEP;
            let x = lerp(from, when::FOOT + 0.55, slides * slides);
            let z = if self.b < when::FLAT {
                self.slant(when::HEAD + on * when::DEEP)
            } else if x < when::FOOT {
                self.slant(x)
            } else {
                0.0
            };
            person(
                l,
                self.at(x, y, z),
                1.2 * size,
                coat,
                i,
                self.b >= when::FLAT,
                self.side,
            );
        }
    }
}

/// Somebody from the crowd, with his mind on something else: `p` is where he stands.
fn person(l: &mut Layer, p: P2, k: f64, coat: V3, who: usize, sits: bool, side: f64) {
    let q = |x: f64, y: f64| (p.0 - side * k * x, p.1 + k * y);
    let skin = [[238.0, 190.0, 150.0], [150.0, 98.0, 70.0], [214.0, 160.0, 120.0]][who % 3];
    let low = if sits { 4.0 } else { 0.0 };
    if sits {
        l.line(q(1.0, -2.0), q(-8.0, -1.0), 3.4 * k, [52.0, 44.0, 76.0]);
        l.line(q(-8.0, -1.0), q(-9.0, -4.0), 3.0 * k, INK);
    } else {
        l.line(q(-2.0, -7.0), q(-2.0, 0.0), 3.4 * k, [52.0, 44.0, 76.0]);
        l.line(q(2.4, -7.0), q(2.4, 0.0), 3.4 * k, [38.0, 32.0, 60.0]);
    }
    l.oval(q(0.0, -11.0 + low), 6.0 * k, 7.0 * k, coat);
    l.oval(q(2.5, -10.0 + low), 3.0 * k, 5.4 * k, dimmed(coat, 0.72));
    l.oval(q(0.0, -21.0 + low), 4.6 * k, 4.8 * k, skin);
    match who % 3 {
        0 | 2 => {
            // a hat, and a newspaper
            let hat = if who.is_multiple_of(3) {
                [66.0, 50.0, 92.0]
            } else {
                [140.0, 60.0, 60.0]
            };
            l.line(q(-6.0, -24.0 + low), q(6.0, -24.0 + low), 2.0 * k, hat);
            l.oval(q(0.0, -26.0 + low), 3.8 * k, 3.0 * k, hat);
            let (a, b) = (q(-11.5, -19.0 + low), q(-2.5, -8.0 + low));
            l.rect(a.0.min(b.0), a.1, a.0.max(b.0), b.1, WHITE);
            for i in 0..4 {
                let y = a.1 + 2.0 + 2.6 * k * f64::from(i);
                l.rect(a.0.min(b.0) + 1.0, y, a.0.max(b.0) - 2.0, y, [150.0, 146.0, 160.0]);
            }
        }
        _ => {
            // a bun, and a shopping bag
            l.oval(q(3.0, -25.5 + low), 2.8 * k, 2.8 * k, [70.0, 40.0, 36.0]);
            l.oval(q(1.4, -23.4 + low), 4.0 * k, 2.6 * k, [70.0, 40.0, 36.0]);
            let (a, b) = (q(-10.0, -7.0 + low), q(-4.0, 0.0 + low));
            l.rect(a.0.min(b.0), a.1, a.0.max(b.0), b.1, YELLOW);
            l.line(q(-5.0, -13.0 + low), q(-7.0, -7.0 + low), 1.6 * k, dimmed(YELLOW, 0.7));
        }
    }
}

impl Stairs {
    pub(super) fn read(&mut self, e: &Event) {
        match e.kind.as_str() {
            "accc_start" => self.falls.push(Fall {
                t0: e.f(3),
                side: e.f(4),
                off: f64::MAX,
            }),
            "accc_off" => {
                if let Some(f) = self.falls.last_mut() {
                    f.off = e.t;
                }
            }
            _ => {}
        }
    }

    fn now<'a, 'b>(&self, s: &'a Scene<'b>) -> Option<Now<'a, 'b>> {
        let i = self.falls.partition_point(|f| f.t0 <= s.t);
        let f = self.falls[..i].last()?;
        let b = (s.t - f.t0) / s.beat;
        // (it lies in the ring as a flat stack first, and is pulled out from the foot to the head)
        let u = ((b - 0.12) / 0.7).clamp(0.0, 1.0);
        let mut out = ss(0.0, 1.0, u) + 0.06 * dmath::sin(PI * ((b - 0.6) / 0.4).clamp(0.0, 1.0));
        out *= 1.0 - ss(GONE.0, GONE.1, b);
        if s.t > f.off {
            out *= 1.0 - ss(0.0, 0.3, s.t - f.off);
        }
        if out < 0.03 {
            return None;
        }
        let run = (b.min(when::FLAT) - when::UP).max(0.0);
        // (it starts with a jerk, and stops with one)
        let gone = SPEED * (run - 0.12 * (1.0 - dmath::exp(-run / 0.12)));
        Some(Now {
            s,
            b,
            side: f.side,
            out,
            flat: ss(when::FLAT - 0.34, when::FLAT + 0.14, b),
            gone,
        })
    }

    /// How far off the stairs' back is, and their front, if they are there.
    pub(super) fn depths(&self, s: &Scene<'_>) -> Option<(f64, f64)> {
        let n = self.now(s)?;
        let (y0, y1) = n.sides();
        let d = |x: f64, y: f64| deep(s.cam(), on(n.side, x, y), 0.6);
        Some((d(n.head() - 0.2, y0), d(when::FOOT - 1.0, y1)))
    }

    pub(super) fn back(&self, s: &Scene<'_>, fr: &mut Frame) {
        let Some(n) = self.now(s) else { return };
        let (y0, y1) = n.sides();
        let mut dark = Layer::new();
        dark.fill(
            &[
                n.at(n.head(), y0, 0.0),
                n.at(when::FOOT + 0.35, y0, 0.0),
                n.at(when::FOOT + 0.35, y1 + 0.55, 0.0),
                n.at(n.head(), y1 + 0.55, 0.0),
            ],
            DUSK,
        );
        dark.lay(&mut fr.pil, 0.38);
        let mut l = Layer::new();
        n.rail(&mut l, y0 - 0.1);
        n.body(&mut l);
        n.riders(&mut l, false);
        l.outline(INK);
        l.lay(&mut fr.pil, 1.0);
        if (when::FLAT..when::THROUGH + 0.1).contains(&n.b) {
            // he goes down it like nothing
            let mut l = Layer::new();
            let u = (n.b - when::FLAT) / (when::THROUGH + 0.1 - when::FLAT);
            for (i, y) in [-0.55, -0.1, 0.35].into_iter().enumerate() {
                let x = lerp(-1.9, 0.5, u) - 0.2 * i as f64;
                let q = |x: f64| n.at(x, y, n.slant(x) + 0.05);
                l.line(q(x), q((x + 1.3).min(when::FOOT)), 2.0, WHITE);
            }
            l.lay(&mut fr.pil, 0.8 * (1.0 - u * u));
        }
    }

    pub(super) fn front(&self, s: &Scene<'_>, fr: &mut Frame) {
        let Some(n) = self.now(s) else { return };
        let mut l = Layer::new();
        if s.his.is == is::WHEEL {
            self.whirl(&n, &mut l);
        }
        n.riders(&mut l, true);
        n.rail(&mut l, n.sides().1 + 0.1);
        l.outline(INK);
        l.lay(&mut fr.pil, 1.0);
    }

    /// Round him, as he turns and turns.
    fn whirl(&self, n: &Now<'_, '_>, l: &mut Layer) {
        let s = n.s;
        let c = place(s.cam(), s.his.ends[0].p, s.his.ends[0].z);
        let r = 33.0 * s.size(s.foe);
        for i in 0..3 {
            let a0 = s.his.turned * 1.3 + TAU * f64::from(i) / 3.0;
            let mut last = None;
            for j in 0..=8 {
                let a = a0 - n.side * 0.09 * f64::from(j);
                let p = (c.0 + r * dmath::cos(a), c.1 + 0.9 * r * dmath::sin(a));
                if let Some(q) = last {
                    l.line(q, p, 2.4 - 0.2 * f64::from(j), WHITE);
                }
                last = Some(p);
            }
        }
    }
}
